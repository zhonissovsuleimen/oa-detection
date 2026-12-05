use super::shared::surface_grid::{SurfaceGrid, median};
use crate::{FeatureSet, Slice};

pub struct TibialRidge;

impl FeatureSet for TibialRidge {
  fn name(&self) -> &str {
    "tibial_ridge"
  }

  fn feature_names(&self) -> Vec<String> {
    let mut names = Vec::new();
    for (window, _) in RIDGE_OFFSETS {
      for column in RIDGE_COLUMNS {
        names.push(format!("tibial_ridge_{window}_{column}"));
      }
    }
    names
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    let grid = SurfaceGrid::new(slices, true);
    let mut values = Vec::new();
    for (_, offset) in RIDGE_OFFSETS {
      let center = grid.center_column.checked_add_signed(offset).unwrap();
      let mut points = Vec::new();
      for (row, &position) in grid.rows.iter().zip(&grid.slice_positions) {
        let mut tibial_rows = Vec::new();
        for point in &row[center - WINDOW_RADIUS..=center + WINDOW_RADIUS] {
          if let Some(y) = point.tibial_top_row {
            tibial_rows.push(y as f64);
          }
        }
        if let Some(y) = median(&mut tibial_rows) {
          points.push((position, y));
        }
      }
      let mut shoulders = Vec::new();
      let mut center_count = 0;
      for &(position, height) in &points {
        if (0.18..=0.35).contains(&position) || (0.65..=0.82).contains(&position) {
          shoulders.push((position, height));
        }
        if (0.32..=0.68).contains(&position) {
          center_count += 1;
        }
      }
      if shoulders.len() < 5 || center_count < 7 {
        values.extend([None; RIDGE_COLUMNS.len()]);
        continue;
      }
      let mut position_sum = 0.0;
      let mut height_sum = 0.0;
      for &(position, height) in &shoulders {
        position_sum += position;
        height_sum += height;
      }
      let mean_position = position_sum / shoulders.len() as f64;
      let mean_height = height_sum / shoulders.len() as f64;
      let mut position_variance = 0.0;
      let mut position_height_covariance = 0.0;
      for &(position, height) in &shoulders {
        let position_offset = position - mean_position;
        position_variance += position_offset.powi(2);
        position_height_covariance += position_offset * (height - mean_height);
      }
      let slope = position_height_covariance / position_variance;

      let mut center = Vec::new();
      let mut rise = Vec::new();
      for &position in &grid.slice_positions {
        if (0.32..=0.68).contains(&position) {
          let baseline = mean_height + slope * (position - mean_position);
          center.push(position);
          rise.push(baseline - interpolate(&points, position));
        }
      }
      let mut smoothed = Vec::new();
      for index in 0..rise.len() {
        let mut weighted_sum = 0.0;
        for (offset, weight) in [(-2, 1.0), (-1, 2.0), (0, 3.0), (1, 2.0), (2, 1.0)] {
          let neighbor = index.saturating_add_signed(offset).min(rise.len() - 1);
          weighted_sum += weight * rise[neighbor];
        }
        smoothed.push(weighted_sum / 9.0);
      }
      let halfway = smoothed.len() / 2;
      let [left_peak, left_mean, left_fraction, left_position] =
        peak(&smoothed[..halfway], &center[..halfway]);
      let [right_peak, right_mean, right_fraction, right_position] =
        peak(&smoothed[halfway..], &center[halfway..]);
      let max_step = smoothed
        .windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .fold(0.0, f64::max);
      let bend = smoothed
        .windows(3)
        .map(|w| (w[2] - 2.0 * w[1] + w[0]).abs())
        .sum::<f64>()
        / (smoothed.len() - 2) as f64;
      values.extend(
        [
          left_peak,
          left_mean,
          left_fraction,
          right_peak,
          right_mean,
          right_fraction,
          right_position - left_position,
          left_peak.max(right_peak),
          median(&mut smoothed).unwrap(),
          max_step,
          bend,
        ]
        .map(|value| Some(value as f32)),
      );
    }
    values
  }
}

const RIDGE_OFFSETS: [(&str, isize); 3] = [("left", -15), ("center", 0), ("right", 15)];
const WINDOW_RADIUS: usize = 5;
const RIDGE_COLUMNS: [&str; 11] = [
  "first_peak_px",
  "first_mean_px",
  "first_above_4px_fraction",
  "last_peak_px",
  "last_mean_px",
  "last_above_4px_fraction",
  "peak_spacing_fraction",
  "max_rise_px",
  "median_rise_px",
  "max_profile_step_px",
  "mean_second_difference_px",
];

fn interpolate(points: &[(f64, f64)], x: f64) -> f64 {
  let mut right = 0;
  while right < points.len() && points[right].0 < x {
    right += 1;
  }
  if right == 0 {
    return points[0].1;
  }
  if right == points.len() {
    return points[right - 1].1;
  }
  let (left_position, left_height) = points[right - 1];
  let (right_position, right_height) = points[right];
  let fraction = (x - left_position) / (right_position - left_position);
  left_height + fraction * (right_height - left_height)
}

fn peak(values: &[f64], positions: &[f64]) -> [f64; 4] {
  let mut peak_index = 0;
  let mut above_four_pixels = 0;
  for (index, &value) in values.iter().enumerate() {
    if value.total_cmp(&values[peak_index]).is_gt() {
      peak_index = index;
    }
    if value > 4.0 {
      above_four_pixels += 1;
    }
  }
  let sample_count = values.len() as f64;
  [
    values[peak_index],
    values.iter().sum::<f64>() / sample_count,
    above_four_pixels as f64 / sample_count,
    positions[peak_index],
  ]
}
