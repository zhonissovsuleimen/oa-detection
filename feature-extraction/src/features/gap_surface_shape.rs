use super::{
  nearest_gap_patches::nearest_distances,
  shared::surface_grid::{
    COMPARTMENTS, JOINT_WINDOW_COLUMNS, SurfaceGrid, SurfacePoint, interpolated_percentile, median,
  },
};
use crate::{FeatureSet, Slice};

pub struct GapSurfaceShape;

const CORRECTION_COLUMNS: [&str; 5] = ["p50", "p75", "p90", "above_2_fraction", "above_5_fraction"];
const CURVATURE_COLUMNS: [&str; 4] = [
  "femur_p80",
  "tibia_p80",
  "difference_p90",
  "same_direction_fraction",
];
const NORMAL_COLS: [&str; 5] = [
  "normal_cosine_p10",
  "normal_cosine_median",
  "gradient_difference_p90",
  "normal_cosine_below_0_8",
  "gradient_difference_above_0_6",
];
const SPECTRUM_BANDS: [(&str, std::ops::Range<usize>, std::ops::Range<usize>); 6] = [
  ("slice_low", 1..3, 0..1),
  ("slice_high", 3..7, 0..1),
  ("column_low", 0..1, 1..3),
  ("column_high", 0..1, 3..9),
  ("joint_low", 1..3, 1..3),
  ("joint_high", 3..7, 3..9),
];

impl FeatureSet for GapSurfaceShape {
  fn name(&self) -> &str {
    "gap_surface_shape"
  }

  fn feature_names(&self) -> Vec<String> {
    let mut names = Vec::new();
    for (band, _, _) in COMPARTMENTS {
      names
        .extend(CORRECTION_COLUMNS.map(|column| format!("nearest_gap_correction_{band}_{column}")));
    }
    for (band, _, _) in COMPARTMENTS {
      for axis in ["slice", "column"] {
        names.extend(
          CURVATURE_COLUMNS.map(|column| format!("facing_curvature_{band}_{axis}_{column}")),
        );
      }
    }
    for (band, _, _) in COMPARTMENTS {
      for stride in [1, 3] {
        names.extend(
          NORMAL_COLS.map(|column| format!("gap_normals_{band}_column_stride{stride}_{column}")),
        );
      }
    }
    for (band, _, _) in COMPARTMENTS {
      names.extend(
        SPECTRUM_BANDS
          .map(|(orientation, _, _)| format!("gap_spectral_amplitude_{band}_{orientation}")),
      );
    }
    names
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    let grid = SurfaceGrid::new(slices, false);
    let nearest = nearest_distances(&grid);
    let mut values = Vec::new();
    let mut curvature = Vec::new();
    let mut alignment = Vec::new();
    let mut spectrum = Vec::new();
    for (_, first, last) in COMPARTMENTS {
      let mut region = Vec::new();
      let mut corrections = Vec::new();
      for (index, row) in grid.rows_in_band(first, last) {
        region.push(row);
        for (point, distance) in row.iter().zip(nearest[index]) {
          if let (Some(vertical), Some(distance)) = (point.gap_width_px, distance) {
            corrections.push(vertical as f64 - distance);
          }
        }
      }
      if corrections.is_empty() {
        values.extend([None; CORRECTION_COLUMNS.len()]);
      } else {
        corrections.sort_unstable_by(f64::total_cmp);
        for p in [0.50, 0.75, 0.90] {
          values.push(Some(interpolated_percentile(&corrections, p) as f32));
        }
        for threshold in [2.0, 5.0] {
          let above = corrections.len() - corrections.partition_point(|&width| width <= threshold);
          values.push(Some(above as f32 / corrections.len() as f32));
        }
      }
      curvature.extend(facing_curvature(&region, true));
      curvature.extend(facing_curvature(&region, false));
      for stride in [1, 3] {
        alignment.extend(normal_alignment(&region, stride));
      }
      spectrum.extend(gap_spectrum(&region));
    }
    values.extend(curvature);
    values.extend(alignment);
    values.extend(spectrum);
    values
  }
}

fn facing_curvature(rows: &[&[SurfacePoint]], along_slices: bool) -> [Option<f32>; 4] {
  let end_z = rows.len().saturating_sub(if along_slices { 2 } else { 0 });
  let end_x = JOINT_WINDOW_COLUMNS - if along_slices { 0 } else { 2 };
  let mut top = Vec::new();
  let mut bottom = Vec::new();
  let mut difference = Vec::new();
  let mut same_direction = 0;
  for z in 0..end_z {
    for x in 0..end_x {
      let points = std::array::from_fn::<_, 3, _>(|s| {
        let rz = if along_slices { z + s } else { z };
        let rx = if along_slices { x } else { x + s };
        rows[rz][rx].facing_rows()
      });
      if let [Some(a), Some(b), Some(c)] = points {
        let u = c.0 - 2.0 * b.0 + a.0;
        let v = c.1 - 2.0 * b.1 + a.1;
        top.push(u.abs());
        bottom.push(v.abs());
        difference.push((u - v).abs());
        same_direction += usize::from(u * v > 0.0);
      }
    }
  }
  if top.len() < 20 {
    return [None; CURVATURE_COLUMNS.len()];
  }
  for values in [&mut top, &mut bottom, &mut difference] {
    values.sort_unstable_by(f64::total_cmp);
  }
  [
    Some(interpolated_percentile(&top, 0.80) as f32),
    Some(interpolated_percentile(&bottom, 0.80) as f32),
    Some(interpolated_percentile(&difference, 0.90) as f32),
    Some(same_direction as f32 / top.len() as f32),
  ]
}

fn normal_alignment(region: &[&[SurfacePoint]], stride: usize) -> [Option<f32>; 5] {
  let mut cosine = Vec::new();
  let mut differences = Vec::new();
  for z in region.windows(3) {
    for x in stride..JOINT_WINDOW_COLUMNS - stride {
      let [Some(left), Some(right), Some(before), Some(after)] = [
        z[1][x - stride].facing_rows(),
        z[1][x + stride].facing_rows(),
        z[0][x].facing_rows(),
        z[2][x].facing_rows(),
      ] else {
        continue;
      };
      let horizontal = 6.0 * stride as f64;
      let (a, b) = ((right.0 - left.0) / horizontal, (after.0 - before.0) / 8.0);
      let (c, d) = ((right.1 - left.1) / horizontal, (after.1 - before.1) / 8.0);
      cosine.push((1.0 + a * c + b * d) / ((1.0 + a * a + b * b) * (1.0 + c * c + d * d)).sqrt());
      differences.push((c - a).hypot(d - b));
    }
  }
  if cosine.len() < 20 {
    return [None; NORMAL_COLS.len()];
  }
  cosine.sort_unstable_by(f64::total_cmp);
  differences.sort_unstable_by(f64::total_cmp);
  [
    Some(interpolated_percentile(&cosine, 0.10) as f32),
    Some(interpolated_percentile(&cosine, 0.50) as f32),
    Some(interpolated_percentile(&differences, 0.90) as f32),
    Some(cosine.partition_point(|&v| v < 0.8) as f32 / cosine.len() as f32),
    Some(
      (differences.len() - differences.partition_point(|&v| v <= 0.6)) as f32
        / differences.len() as f32,
    ),
  ]
}

fn gap_spectrum(region: &[&[SurfacePoint]]) -> [Option<f32>; SPECTRUM_BANDS.len()] {
  let mut measured: Vec<_> = region
    .iter()
    .flat_map(|row| {
      row
        .iter()
        .filter_map(|p| p.gap_width_px.map(|width| width as f64))
    })
    .collect();
  let Some(center) = median(&mut measured) else {
    return [None; SPECTRUM_BANDS.len()];
  };
  let x_basis: [_; JOINT_WINDOW_COLUMNS] =
    std::array::from_fn(|column| cosine_basis::<9>(column, JOINT_WINDOW_COLUMNS));
  let mut coefficients = [[0.0; 9]; 7];
  for (slice, row) in region.iter().enumerate() {
    let mut lateral = [0.0; 9];
    for (point, basis) in row.iter().zip(&x_basis) {
      if let Some(width) = point.gap_width_px {
        for (sum, weight) in lateral.iter_mut().zip(basis) {
          *sum += (width as f64 - center) * weight;
        }
      }
    }
    for (frequency, weight) in coefficients
      .iter_mut()
      .zip(cosine_basis::<7>(slice, region.len()))
    {
      for (coefficient, amplitude) in frequency.iter_mut().zip(lateral) {
        *coefficient += amplitude * weight;
      }
    }
  }
  SPECTRUM_BANDS.map(|(_, slices, columns)| {
    let squared_amplitude = coefficients[slices]
      .iter()
      .flat_map(|row| &row[columns.clone()])
      .map(|value| value * value)
      .sum::<f64>();
    Some((squared_amplitude.sqrt() / measured.len() as f64) as f32)
  })
}

fn cosine_basis<const N: usize>(position: usize, length: usize) -> [f64; N] {
  let phase = std::f64::consts::PI * (position as f64 + 0.5) / length as f64;
  std::array::from_fn(|frequency| (phase * frequency as f64).cos())
}
