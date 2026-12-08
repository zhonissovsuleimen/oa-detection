use super::shared::surface_grid::{
  COMPARTMENTS, JOINT_WINDOW_COLUMNS, SurfaceGrid, interpolated_percentile,
};
use crate::{FeatureSet, Slice};

pub struct GapLocalization;

impl FeatureSet for GapLocalization {
  fn name(&self) -> &str {
    "gap_localization"
  }

  fn feature_names(&self) -> Vec<String> {
    COMPARTMENTS
      .into_iter()
      .flat_map(|(band, _, _)| {
        ["column_shift", "central_anisotropy_shift"]
          .map(|measure| format!("gap_localization_{band}_{measure}"))
      })
      .collect()
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    let grid = SurfaceGrid::new(slices, false);
    let radius = (JOINT_WINDOW_COLUMNS / 2) as f64;
    let mut values = Vec::with_capacity(4);
    for (_, first, last) in COMPARTMENTS {
      for trim in [0, 7] {
        let mut points = Vec::new();
        for (slice, row) in grid.rows_in_band(first, last) {
          let depth = 2.0 * (grid.slice_positions[slice] - first) / (last - first) - 1.0;
          for (column, point) in row.iter().enumerate().skip(trim).take(row.len() - 2 * trim) {
            if let Some(width) = point.gap_width_px {
              let offset = (column as f64 - radius) / radius;
              points.push((offset, depth, width as f64));
            }
          }
        }
        if points.len() < 48 {
          values.push(None);
          continue;
        }
        let mut widths: Vec<_> = points.iter().map(|&(_, _, width)| width).collect();
        widths.sort_unstable_by(f64::total_cmp);
        // Describe the narrower parts of the joint at two relative gap widths.
        let [tight, broad] = [0.45, 0.70].map(|quantile| {
          let limit = interpolated_percentile(&widths, quantile);
          let (mut mass, mut sum_x, mut sum_z) = (0.0, 0.0, 0.0);
          let (mut sum_xx, mut sum_zz, mut sum_xz) = (0.0, 0.0, 0.0);
          for &(x, z, width) in &points {
            let weight = (limit - width).max(0.0);
            mass += weight;
            sum_x += weight * x;
            sum_z += weight * z;
            sum_xx += weight * x * x;
            sum_zz += weight * z * z;
            sum_xz += weight * x * z;
          }
          if mass == 0.0 {
            return None;
          }
          let center_x = sum_x / mass;
          if trim == 0 {
            return Some(center_x);
          }
          let center_z = sum_z / mass;
          let variance_x = sum_xx / mass - center_x * center_x;
          let variance_z = sum_zz / mass - center_z * center_z;
          let covariance = sum_xz / mass - center_x * center_z;
          Some((variance_x - variance_z).hypot(2.0 * covariance))
        });
        values.push(
          tight
            .zip(broad)
            .map(|(tight, broad)| (tight - broad) as f32),
        );
      }
    }
    values
  }
}
