use super::shared::surface_grid::{COMPARTMENTS, SurfaceGrid};
use crate::{FeatureSet, Slice};

pub struct GapCurvature;

impl FeatureSet for GapCurvature {
  fn name(&self) -> &str {
    "gap_curvature"
  }

  fn feature_names(&self) -> Vec<String> {
    let mut names = Vec::new();
    for (band, _, _) in COMPARTMENTS {
      for column in QUADRATIC_COLS {
        names.push(format!("gap_fit_{band}_{column}"));
      }
    }
    names
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    let grid = SurfaceGrid::new(slices, false);
    let mut values = Vec::new();
    for (_, first, last) in COMPARTMENTS {
      let mut samples = Vec::new();
      for (row, &position) in grid.rows.iter().zip(&grid.slice_positions) {
        if !(first..=last).contains(&position) {
          continue;
        }
        let z = 2.0 * (position - first) / (last - first) - 1.0;
        let columns = grid.center_column - WINDOW_RADIUS..=grid.center_column + WINDOW_RADIUS;
        for (column, point) in row[columns].iter().enumerate() {
          if let Some(width) = point.gap_width_px {
            let x = column as f64 / WINDOW_RADIUS as f64 - 1.0;
            let terms = [1.0, x, z, x * x, x * z, z * z];
            samples.push((terms, width as f64));
          }
        }
      }
      if samples.len() < 30 {
        values.extend([None; QUADRATIC_COLS.len()]);
        continue;
      }
      let mut equations = [[0.0; 7]; 6];
      for (terms, width) in &samples {
        for i in 0..6 {
          for j in 0..6 {
            equations[i][j] += terms[i] * terms[j];
          }
          equations[i][6] += terms[i] * width;
        }
      }
      let Some(coefficients) = solve_system(equations) else {
        values.extend([None; QUADRATIC_COLS.len()]);
        continue;
      };
      let mut residuals = Vec::new();
      for (terms, width) in samples {
        let mut fitted_width = 0.0;
        for (term, coefficient) in terms.into_iter().zip(coefficients) {
          fitted_width += term * coefficient;
        }
        residuals.push(width - fitted_width);
      }
      let mean_residual = residuals.iter().sum::<f64>() / residuals.len() as f64;
      let mut squared_deviations = 0.0;
      for &residual in &residuals {
        squared_deviations += (residual - mean_residual).powi(2);
      }
      let residual_std = (squared_deviations / residuals.len() as f64).sqrt();
      residuals.sort_by(|left, right| left.total_cmp(right));
      let mean_curvature = (coefficients[3] + coefficients[5]) * 0.5;
      let difference = ((coefficients[3] - coefficients[5]) * 0.5).hypot(coefficients[4] * 0.5);
      values.extend([
        Some((mean_curvature - difference) as f32),
        Some((mean_curvature + difference) as f32),
        Some(residual_std as f32),
        Some(interpolated_percentile(&residuals, 0.10) as f32),
        Some(interpolated_percentile(&residuals, 0.90) as f32),
      ]);
    }
    values
  }
}

const WINDOW_RADIUS: usize = 17;

const QUADRATIC_COLS: [&str; 5] = [
  "min_curvature_coefficient",
  "max_curvature_coefficient",
  "residual_std",
  "residual_p10",
  "residual_p90",
];

fn solve_system(mut matrix: [[f64; 7]; 6]) -> Option<[f64; 6]> {
  for col in 0..6 {
    let mut pivot_row = col;
    for row in col + 1..6 {
      let candidate = matrix[row][col].abs();
      let best = matrix[pivot_row][col].abs();
      if candidate.total_cmp(&best).is_ge() {
        pivot_row = row;
      }
    }
    if matrix[pivot_row][col].abs() < 1e-8 {
      return None;
    }
    matrix.swap(col, pivot_row);
    let divisor = matrix[col][col];
    for value in &mut matrix[col][col..] {
      *value /= divisor;
    }
    let pivot = matrix[col];
    for (i, row) in matrix.iter_mut().enumerate() {
      if i != col {
        let factor = row[col];
        for (value, &source) in row[col..].iter_mut().zip(&pivot[col..]) {
          *value -= factor * source;
        }
      }
    }
  }
  Some(matrix.map(|row| row[6]))
}

fn interpolated_percentile(sorted: &[f64], fraction: f64) -> f64 {
  let position = (sorted.len() - 1) as f64 * fraction;
  let lower_value = sorted[position.floor() as usize];
  let upper_value = sorted[position.ceil() as usize];
  lower_value + (upper_value - lower_value) * position.fract()
}
