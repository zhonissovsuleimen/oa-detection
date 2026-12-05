use super::shared::surface_grid::{
  COMPARTMENTS, SURFACE_COLUMN_STEP, SurfaceGrid, median, surface_slices,
};
use crate::{FeatureSet, Slice, consts::MASK_WIDTH};
use std::ops::{Range, RangeInclusive};

pub struct JointMaskStrips;

impl FeatureSet for JointMaskStrips {
  fn name(&self) -> &str {
    "joint_mask_strips"
  }

  fn feature_names(&self) -> Vec<String> {
    let mut names = Vec::new();
    for (band, _, _) in COMPARTMENTS {
      for frequency in SPECTRUM_FREQUENCIES {
        for layer in STRIP_LAYERS {
          names.push(format!("raw_strip_dct_{band}_frequency{frequency}_{layer}"));
        }
      }
    }
    names
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    let grid = SurfaceGrid::new(slices, false);
    const SAMPLE_COUNT: usize = 12;
    const COLUMNS_PER_BAND: usize = SPECTRUM_FREQUENCIES.len() * STRIP_LAYERS.len();
    let Some((center_x, joint_rows)) = joint_centers(&grid) else {
      return vec![None; COMPARTMENTS.len() * COLUMNS_PER_BAND];
    };
    let columns = center_x - STRIP_HALF_WIDTH..center_x + STRIP_HALF_WIDTH;
    let frames: Vec<_> = surface_slices(slices).collect();
    let mut values = Vec::new();

    for (_, first, last) in COMPARTMENTS {
      let mut profile = Vec::new();
      for (index, &position) in grid.slice_positions.iter().enumerate() {
        if !(first..=last).contains(&position) {
          continue;
        }
        let Some(joint_row) = joint_rows[index] else {
          continue;
        };
        let mut strips = [0.0; SPECTRUM_OFFSETS.len()];
        for (strip, offset) in SPECTRUM_OFFSETS.into_iter().enumerate() {
          let y = (joint_row as i32 + offset) as usize;
          strips[strip] = strip_mean(frames[index], y - 2..y + 3, columns.clone());
        }
        let above = strips[..3].iter().sum::<f64>() / 3.0;
        let below = strips[4..].iter().sum::<f64>() / 3.0;
        profile.push((position, [above, strips[3], below, strips[2] - strips[4]]));
      }
      if profile.is_empty() {
        values.extend([None; COLUMNS_PER_BAND]);
        continue;
      }

      let mut sampled = Vec::new();
      for index in 0..SAMPLE_COUNT {
        let position = first + index as f64 * (last - first) / (SAMPLE_COUNT - 1) as f64;
        sampled.push(interpolate_strip_layers(&profile, position));
      }
      for frequency in SPECTRUM_FREQUENCIES {
        for layer in 0..STRIP_LAYERS.len() {
          let mut coefficient = 0.0;
          for (index, sample) in sampled.iter().enumerate() {
            let phase =
              std::f64::consts::PI * frequency as f64 * (index as f64 + 0.5) / SAMPLE_COUNT as f64;
            coefficient += sample[layer] * phase.cos();
          }
          values.push(Some(coefficient as f32));
        }
      }
    }
    values
  }
}

const SPECTRUM_OFFSETS: [i32; 7] = [-18, -10, -5, 0, 5, 10, 18];
const STRIP_HALF_WIDTH: usize = 64;
const STRIP_LAYERS: [&str; 4] = ["above", "center", "below", "contrast"];
const SPECTRUM_FREQUENCIES: [usize; 2] = [1, 2];

pub(super) fn joint_centers(grid: &SurfaceGrid) -> Option<(usize, Vec<Option<f64>>)> {
  const CENTER_REGION: RangeInclusive<f64> = 0.15..=0.85;
  let center_slice_count = grid
    .slice_positions
    .iter()
    .filter(|position| CENTER_REGION.contains(*position))
    .count();
  if center_slice_count < 8 {
    return None;
  }

  let mut center_columns = Vec::new();
  let mut joint_rows = Vec::new();
  for (row, &position) in grid.rows.iter().zip(&grid.slice_positions) {
    let mut gaps: Vec<_> = row.iter().filter_map(|point| point.gap_width_px).collect();
    if gaps.len() < 10 {
      joint_rows.push(None);
      continue;
    }
    gaps.sort();
    let cutoff = gaps[(gaps.len() - 1) * 45 / 100];
    let mut columns = Vec::new();
    let mut midpoints = Vec::new();
    for (x, point) in row.iter().enumerate() {
      if let Some(gap) = point.gap_width_px
        && gap <= cutoff
      {
        columns.push((x * SURFACE_COLUMN_STEP) as f64);
        midpoints.push(point.tibial_top_row.unwrap() as f64 - gap as f64 / 2.0);
      }
    }
    joint_rows.push(median(&mut midpoints));
    if CENTER_REGION.contains(&position)
      && let Some(center) = median(&mut columns)
    {
      center_columns.push(center);
    }
  }
  let center_x = (median(&mut center_columns)? as usize).clamp(92, 292);
  Some((center_x, joint_rows))
}

pub(super) fn strip_mean(frame: &Slice, rows: Range<usize>, columns: Range<usize>) -> f64 {
  let width = MASK_WIDTH as usize;
  let raw = frame.image.as_raw();
  let pixel_count = rows.len() * columns.len();
  let mut sum = 0u64;
  for i in rows {
    let start = i * width;
    sum += raw[start + columns.start..start + columns.end]
      .iter()
      .map(|&value| u64::from(value))
      .sum::<u64>();
  }
  sum as f64 / (255 * pixel_count) as f64
}

fn interpolate_strip_layers(profile: &[(f64, [f64; 4])], position: f64) -> [f64; 4] {
  let mut right = 0;
  while right < profile.len() && profile[right].0 <= position {
    right += 1;
  }
  if right == 0 {
    return profile[0].1;
  }
  if right == profile.len() {
    return profile[right - 1].1;
  }
  let (left_position, left_values) = profile[right - 1];
  let (right_position, right_values) = profile[right];
  let fraction = (position - left_position) / (right_position - left_position);
  let mut values = [0.0; 4];
  for layer in 0..values.len() {
    values[layer] = left_values[layer] + fraction * (right_values[layer] - left_values[layer]);
  }
  values
}
