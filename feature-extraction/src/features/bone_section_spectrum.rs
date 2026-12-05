use super::{
  bone_profile_near_gap::{BANDS, section_center, section_gaps},
  shared::{band_range, bone_cross_section, surface_grid::median},
};
use crate::{FeatureSet, Slice};
use std::f64::consts::PI;

pub struct BoneSectionSpectrum;

pub(super) const DEPTHS: [i32; 4] = [12, 26, 43, 60];
pub(super) const CHANNELS: usize = 2 * DEPTHS.len() * 2;
const FREQUENCIES: [usize; 3] = [0, 1, 2];
const GAP_COLUMNS: [&str; 10] = [
  "normal_width_p05",
  "normal_width_p25",
  "normal_width_p50",
  "normal_width_p90",
  "normal_width_le_4",
  "normal_width_le_6",
  "normal_width_le_8",
  "normal_width_le_10",
  "vertical_minus_normal_width",
  "left_minus_right_normal_width",
];
const GAP_POINTS: usize = 19;

impl FeatureSet for BoneSectionSpectrum {
  fn name(&self) -> &str {
    "bone_section_spectrum"
  }

  fn feature_names(&self) -> Vec<String> {
    let mut names = Vec::new();
    for frequency in FREQUENCIES.map(|f| f + 1) {
      for bone in ["femur", "tibia"] {
        for depth in DEPTHS {
          let prefix = format!("section_dct{frequency}_{bone}_{depth}px");
          names.extend([format!("{prefix}_width"), format!("{prefix}_center")]);
        }
      }
    }
    for frequency in FREQUENCIES.map(|f| f + 1) {
      for column in GAP_COLUMNS {
        names.push(format!("gap_dct{frequency}_{column}"));
      }
    }
    for depth in DEPTHS {
      for bone in ["tibia", "femur"] {
        names.push(format!("section_{bone}_{depth}px_width_asymmetry"));
      }
    }
    names
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    let sections = sample_sections(slices);
    if sections.len() < BANDS + 2 {
      return vec![None; FREQUENCIES.len() * (CHANNELS + GAP_COLUMNS.len()) + 2 * DEPTHS.len()];
    }

    // Skip the outermost measurable slices, where the bone can be only partly visible.
    let sections = &sections[1..sections.len() - 1];
    let profiles = bone_profiles(sections);
    let mut gap_profiles = [[0.0; GAP_COLUMNS.len()]; BANDS];
    for band in 0..BANDS {
      let rows = &sections[band_range(sections.len(), BANDS, band)];
      gap_profiles[band] = gap_summary(rows);
    }

    let mut values = Vec::new();
    for rows in [
      profiles.each_ref().map(|row| row.as_slice()),
      gap_profiles.each_ref().map(|row| row.as_slice()),
    ] {
      for frequency in FREQUENCIES {
        for channel in 0..rows[0].len() {
          let mut coefficient = 0.0;
          for (band, row) in rows.iter().enumerate() {
            let phase = PI * frequency as f64 * (band as f64 + 0.5) / BANDS as f64;
            coefficient += row[channel] * phase.cos();
          }
          values.push(Some(coefficient as f32));
        }
      }
    }
    let widths = profiles.iter().flat_map(|band| band.iter().step_by(2));
    let scale = (widths.sum::<f64>() / (BANDS * CHANNELS / 2) as f64).max(10.0);
    for depth in 0..DEPTHS.len() {
      for bone in [2 * DEPTHS.len(), 0] {
        let i = bone + 2 * depth;
        let asymmetry = (profiles[0][i] + profiles[1][i] - profiles[4][i] - profiles[5][i]).abs();
        values.push(Some((asymmetry / scale) as f32));
      }
    }
    values
  }
}

pub(super) struct Section {
  bones: [f64; CHANNELS],
  normal: [f64; GAP_POINTS],
  vertical: f64,
}

fn normal_gaps(gaps: &[(usize, usize, usize)]) -> ([f64; GAP_POINTS], f64) {
  let left = gaps[0].0 as f64;
  let step = (gaps[gaps.len() - 1].0 as f64 - left) / (GAP_POINTS - 1) as f64;
  let mut limit = 1;
  let points: [(f64, f64); GAP_POINTS] = std::array::from_fn(|i| {
    let x = (left + i as f64 * step).round_ties_even() as usize;
    while gaps[limit].0 < x {
      limit += 1;
    }
    let (before, top_before, bottom_before) = gaps[limit - 1];
    let (after, top_after, bottom_after) = gaps[limit];
    let fraction = (x - before) as f64 / (after - before) as f64;
    let lerp = |a, b| a as f64 + fraction * (b as f64 - a as f64);
    let midpoint = (lerp(top_before, top_after) + lerp(bottom_before, bottom_after)) * 0.5;
    (
      midpoint,
      lerp(bottom_before - top_before, bottom_after - top_after),
    )
  });
  let normal = std::array::from_fn(|i| {
    let left = i.saturating_sub(1);
    let right = (i + 1).min(GAP_POINTS - 1);
    let slope = (points[right].0 - points[left].0) / ((right - left) as f64 * step.max(1.0));
    points[i].1 / slope.hypot(1.0)
  });
  (
    normal,
    points.iter().map(|point| point.1).sum::<f64>() / GAP_POINTS as f64,
  )
}

fn gap_summary(rows: &[Section]) -> [f64; GAP_COLUMNS.len()] {
  let mut widths: Vec<_> = rows
    .iter()
    .flat_map(|row| row.normal[3..16].iter().copied())
    .collect();
  widths.sort_unstable_by(f64::total_cmp);
  let quantile = |p: f64| {
    let index = (widths.len() - 1) as f64 * p;
    let lower = widths[index.floor() as usize];
    let upper = widths[index.ceil() as usize];
    lower + index.fract() * (upper - lower)
  };
  let fraction =
    |threshold| widths.partition_point(|&width| width <= threshold) as f64 / widths.len() as f64;
  let mean = |values: &[f64]| values.iter().sum::<f64>() / values.len() as f64;
  let correction = rows
    .iter()
    .map(|row| row.vertical - mean(&row.normal[3..16]))
    .sum::<f64>();
  let asymmetry = rows
    .iter()
    .map(|row| mean(&row.normal[3..7]) - mean(&row.normal[12..16]))
    .sum::<f64>();
  [
    quantile(0.05),
    quantile(0.25),
    quantile(0.50),
    quantile(0.90),
    fraction(4.0),
    fraction(6.0),
    fraction(8.0),
    fraction(10.0),
    correction / rows.len() as f64,
    asymmetry / rows.len() as f64,
  ]
}

pub(super) fn sample_sections(slices: &[Slice]) -> Vec<Section> {
  let mut sections = Vec::new();
  for slice in slices.iter().skip(10).take(140).step_by(3) {
    let pixels = slice.image.as_raw();
    let gaps = section_gaps(pixels);
    let Some((center_x, center_y)) = section_center(&gaps) else {
      continue;
    };
    let mut bones = [0.0; CHANNELS];
    let depths = [-1, 1]
      .into_iter()
      .flat_map(|direction| DEPTHS.map(|depth| direction * depth));
    for (section, depth) in bones.as_chunks_mut::<2>().0.iter_mut().zip(depths) {
      let (width, x_sum) = bone_cross_section(pixels, (center_y + depth) as usize);
      if width > 0 {
        *section = [
          width as f64,
          x_sum as f64 / width as f64 - f64::from(center_x),
        ];
      }
    }
    let (normal, vertical) = normal_gaps(&gaps);
    sections.push(Section {
      bones,
      normal,
      vertical,
    });
  }
  sections
}

pub(super) fn bone_profiles(sections: &[Section]) -> [[f64; CHANNELS]; BANDS] {
  std::array::from_fn(|band| {
    let rows = &sections[band_range(sections.len(), BANDS, band)];
    std::array::from_fn(|channel| {
      let mut values: Vec<_> = rows.iter().map(|row| row.bones[channel]).collect();
      median(&mut values).unwrap()
    })
  })
}
