use super::shared::surface_grid::{
  COMPARTMENTS, JOINT_WINDOW_COLUMNS, SurfaceGrid, interpolated_percentile,
};
use crate::{FeatureSet, Slice};

pub struct RegionalGapShape;

const MEASURES: [&str; 2] = ["tibia_lip", "width_response"];

impl FeatureSet for RegionalGapShape {
  fn name(&self) -> &str {
    "regional_gap_shape"
  }

  fn feature_names(&self) -> Vec<String> {
    COMPARTMENTS
      .iter()
      .flat_map(|(band, _, _)| MEASURES.map(|measure| format!("regional_{band}_{measure}")))
      .collect()
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    let grid = SurfaceGrid::new(slices, false);
    let points: Vec<Vec<_>> = grid
      .rows
      .iter()
      .map(|row| {
        row[grid.joint_columns()]
          .iter()
          .map(|point| point.facing_rows())
          .collect()
      })
      .collect();
    let mut values = Vec::new();
    for (_, first, last) in COMPARTMENTS {
      let mut samples = Vec::new();
      for (z, _) in grid.rows_in_band(first, last) {
        if !(2..points.len().saturating_sub(2)).contains(&z) {
          continue;
        }
        for x in 4..JOINT_WINDOW_COLUMNS - 4 {
          let [
            Some((top, bottom)),
            Some(left),
            Some(right),
            Some(before),
            Some(after),
          ] = [
            points[z][x],
            points[z][x - 2],
            points[z][x + 2],
            points[z - 1][x],
            points[z + 1][x],
          ]
          else {
            continue;
          };
          let femur = top - (left.0 + right.0 + before.0 + after.0) / 4.0;
          let tibia = (left.1 + right.1 + before.1 + after.1) / 4.0 - bottom;
          samples.push((bottom - top, [tibia, femur + tibia]));
        }
      }
      if samples.len() < 40 {
        values.extend([None; MEASURES.len()]);
        continue;
      }
      let mut widths: Vec<_> = samples.iter().map(|(width, _)| *width).collect();
      widths.sort_unstable_by(f64::total_cmp);
      let narrow = interpolated_percentile(&widths, 0.30);
      let open = interpolated_percentile(&widths, 0.70);
      let scale = interpolated_percentile(&widths, 0.50).max(3.0);
      // Compare local bone relief in narrow and open parts of the same compartment.
      for measure in 0..MEASURES.len() {
        let mut tight = Vec::new();
        let mut wide = Vec::new();
        for &(width, relief) in &samples {
          if width <= narrow {
            tight.push(relief[measure]);
          }
          if width >= open {
            wide.push(relief[measure]);
          }
        }
        tight.sort_unstable_by(f64::total_cmp);
        wide.sort_unstable_by(f64::total_cmp);
        let difference =
          interpolated_percentile(&tight, 0.75) - interpolated_percentile(&wide, 0.75);
        values.push(Some((difference / scale) as f32));
      }
    }
    values
  }
}
