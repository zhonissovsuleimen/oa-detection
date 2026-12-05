use super::shared::surface_grid::{COMPARTMENTS, JOINT_WINDOW_COLUMNS, SurfaceGrid, patch_extent};
use crate::{FeatureSet, Slice};

pub struct GapThresholdSweep;

impl FeatureSet for GapThresholdSweep {
  fn name(&self) -> &str {
    "gap_threshold_sweep"
  }

  fn feature_names(&self) -> Vec<String> {
    let mut names = Vec::new();
    for (band, _, _) in COMPARTMENTS {
      for column in SWEEP_COLS {
        names.push(format!("gap_sweep_{band}_{column}"));
      }
    }
    names
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    let grid = SurfaceGrid::new(slices, false);
    let mut values = Vec::new();
    for (_, first, last) in COMPARTMENTS {
      let widths = grid.gap_widths_in_band(first, last);
      let observed = widths.iter().flatten().count();
      if observed == 0 {
        values.extend([None; SWEEP_COLS.len()]);
        continue;
      }
      let slice_count = (widths.len() / JOINT_WINDOW_COLUMNS) as f64;
      let mut low_area_sum = 0.0;
      let mut low_span_sum = 0.0;
      let mut low_share_sum = 0.0;
      let mut previous_area = 0.0;
      let mut previous_span = 0.0;
      let mut max_area_increase = 0.0_f64;
      let mut max_span_increase = 0.0_f64;
      for (i, threshold) in THRESHOLDS.into_iter().enumerate() {
        let (area, span) = patch_extent(&widths, JOINT_WINDOW_COLUMNS, threshold);
        let area_fraction = area as f64 / observed as f64;
        let span_fraction = span as f64 / slice_count;
        if i < LOW_THRESHOLDS {
          let narrow = widths.iter().flatten().filter(|&&w| w <= threshold).count();
          low_area_sum += area_fraction;
          low_span_sum += span_fraction;
          low_share_sum += area as f64 / narrow.max(1) as f64;
        }
        if i > 0 {
          max_area_increase = max_area_increase.max(area_fraction - previous_area);
          max_span_increase = max_span_increase.max(span_fraction - previous_span);
        }
        previous_area = area_fraction;
        previous_span = span_fraction;
      }
      values.extend([
        Some((low_area_sum / LOW_THRESHOLDS as f64) as f32),
        Some((low_span_sum / LOW_THRESHOLDS as f64) as f32),
        Some((low_share_sum / LOW_THRESHOLDS as f64) as f32),
        Some(max_area_increase as f32),
        Some(max_span_increase as f32),
      ]);
    }
    values
  }
}

const LOW_THRESHOLDS: usize = 4;
const THRESHOLDS: [usize; 8] = [3, 5, 7, 9, 11, 14, 17, 20];
const SWEEP_COLS: [&str; 5] = [
  "connected_area_low",
  "slice_span_low",
  "largest_patch_share_low",
  "max_area_increase",
  "max_span_increase",
];
