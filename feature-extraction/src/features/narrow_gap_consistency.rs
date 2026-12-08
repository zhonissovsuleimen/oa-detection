use super::shared::surface_grid::{
  COMPARTMENTS, JOINT_WINDOW_COLUMNS, SurfaceGrid, interpolated_percentile,
};
use crate::{FeatureSet, Slice};

pub struct NarrowGapConsistency;

impl FeatureSet for NarrowGapConsistency {
  fn name(&self) -> &str {
    "narrow_gap_consistency"
  }

  fn feature_names(&self) -> Vec<String> {
    vec![
      "narrow_gap_minimum_width_spread".into(),
      "narrow_gap_mean_persistence_difference".into(),
    ]
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    let grid = SurfaceGrid::new(slices, false);
    let mut minimum_spread: Option<f64> = None;
    let mut persistence_sum = 0.0;
    let mut persistence_count = 0;
    for (_, first, last) in COMPARTMENTS {
      let mut narrow = vec![[None; JOINT_WINDOW_COLUMNS]; grid.rows.len()];
      let mut low_widths = Vec::new();
      for (z, widths) in grid.rows_in_band(first, last) {
        let mut measured: Vec<_> = widths
          .iter()
          .filter_map(|point| point.gap_width_px.map(|width| width as f64))
          .collect();
        if measured.len() < 16 {
          continue;
        }
        measured.sort_unstable_by(f64::total_cmp);
        let low = interpolated_percentile(&measured, 0.22);
        low_widths.push(low);
        for (flag, point) in narrow[z].iter_mut().zip(widths) {
          *flag = point.gap_width_px.map(|width| width as f64 <= low);
        }
      }
      if low_widths.len() < 8 {
        continue;
      }
      low_widths.sort_unstable_by(f64::total_cmp);
      let scale = interpolated_percentile(&low_widths, 0.50).max(4.0);
      let spread = (interpolated_percentile(&low_widths, 0.80)
        - interpolated_percentile(&low_widths, 0.20))
        / scale;
      minimum_spread = Some(minimum_spread.map_or(spread, |current| spread.min(current)));

      // Compare how often a narrow location stays narrow two samples away in each direction.
      let mut matches = [0; 2];
      let mut comparisons = [0; 2];
      for (z, row) in narrow.iter().enumerate() {
        for (col, flag) in row.iter().enumerate() {
          if *flag != Some(true) {
            continue;
          }
          let axial = narrow.get(z + 2).and_then(|next| next[col]);
          let lateral = row.get(col + 2).copied().flatten();
          for (direction, next) in [axial, lateral].into_iter().enumerate() {
            if let Some(stays_narrow) = next {
              matches[direction] += usize::from(stays_narrow);
              comparisons[direction] += 1;
            }
          }
        }
      }
      if comparisons.iter().all(|&count| count >= 8) {
        persistence_sum +=
          matches[0] as f64 / comparisons[0] as f64 - matches[1] as f64 / comparisons[1] as f64;
        persistence_count += 1;
      }
    }
    vec![
      minimum_spread.map(|spread| spread as f32),
      (persistence_count > 0).then(|| (persistence_sum / f64::from(persistence_count)) as f32),
    ]
  }
}
