use super::shared::surface_grid::{COMPARTMENTS, SurfaceGrid};
use crate::{FeatureSet, Slice};

pub struct TibialRelief;

const STRIDES: [usize; 2] = [3, 6];
const COLUMNS: [&str; 3] = [
  "tight_positive_mean",
  "tight_negative_mean",
  "open_absolute_mean",
];

impl FeatureSet for TibialRelief {
  fn name(&self) -> &str {
    "tibial_relief"
  }

  fn feature_names(&self) -> Vec<String> {
    let mut names = Vec::new();
    for (band, _, _) in COMPARTMENTS {
      for stride in STRIDES {
        names.extend(
          COLUMNS.map(|column| format!("upper_kl_tibial_relief_{band}_stride{stride}_{column}")),
        );
      }
    }
    names
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    let grid = SurfaceGrid::new(slices, false);
    let mut values = Vec::new();
    for (_, first, last) in COMPARTMENTS {
      for stride in STRIDES {
        let (mut positive, mut negative, mut open) = (0.0, 0.0, 0.0);
        let (mut tight_count, mut open_count) = (0, 0);
        for (_, row) in grid.rows_in_band(first, last) {
          for window in row.windows(2 * stride + 1) {
            let center = &window[stride];
            let (Some(left_y), Some(center_y), Some(right_y), Some(gap)) = (
              window[0].tibial_top_row,
              center.tibial_top_row,
              window[2 * stride].tibial_top_row,
              center.gap_width_px,
            ) else {
              continue;
            };
            let bend = center_y as f64 - (left_y + right_y) as f64 * 0.5;
            if gap <= 5 {
              positive += bend.max(0.0);
              negative += (-bend).max(0.0);
              tight_count += 1;
            } else {
              open += bend.abs();
              open_count += 1;
            }
          }
        }
        values.extend(
          [
            (positive, tight_count),
            (negative, tight_count),
            (open, open_count),
          ]
          .map(|(sum, count)| (count > 0).then(|| (sum / count as f64) as f32)),
        );
      }
    }
    values
  }
}
