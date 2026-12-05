use super::shared::surface_grid::{
  COMPARTMENTS, JOINT_WINDOW_COLUMNS, SurfaceGrid, median, patch_extent,
};
use crate::{FeatureSet, Slice};

pub struct NarrowGapPatches;

impl FeatureSet for NarrowGapPatches {
  fn name(&self) -> &str {
    "narrow_gap_patches"
  }

  fn feature_names(&self) -> Vec<String> {
    let mut names = Vec::new();
    for (band, _, _) in COMPARTMENTS {
      for threshold in THRESHOLDS {
        for column in PATCH_COLUMNS {
          names.push(format!("narrow_gap_{band}_{threshold}px_{column}"));
        }
      }
    }
    names
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    let grid = SurfaceGrid::new(slices, false);
    const COLUMNS_PER_BAND: usize = THRESHOLDS.len() * PATCH_COLUMNS.len();
    let mut values = Vec::new();
    for (_, first, last) in COMPARTMENTS {
      let widths = grid.gap_widths_in_band(first, last);
      let observed = widths.iter().flatten().count();
      if observed < 10 {
        values.extend([None; COLUMNS_PER_BAND]);
        continue;
      }
      let slices_in_band = widths.len() / JOINT_WINDOW_COLUMNS;
      for threshold in THRESHOLDS {
        let mut narrow_widths = Vec::new();
        for &width in widths.iter().flatten() {
          if width <= threshold {
            narrow_widths.push(width as f64);
          }
        }
        let (largest_size, longest_span) = patch_extent(&widths, JOINT_WINDOW_COLUMNS, threshold);
        let median_width = median(&mut narrow_widths).unwrap_or(threshold as f64);
        values.extend([
          Some(narrow_widths.len() as f32 / observed as f32),
          Some(largest_size as f32 / observed as f32),
          Some(longest_span as f32 / slices_in_band as f32),
          Some(median_width as f32),
        ]);
      }
    }
    values
  }
}

const THRESHOLDS: [usize; 3] = [5, 8, 11];
const PATCH_COLUMNS: [&str; 4] = [
  "observed_fraction",
  "largest_patch_fraction",
  "longest_patch_slice_fraction",
  "median_width_px",
];
