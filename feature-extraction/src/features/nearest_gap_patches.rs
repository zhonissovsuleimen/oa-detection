use super::shared::surface_grid::{
  COMPARTMENTS, JOINT_WINDOW_COLUMNS, SURFACE_COLUMN_STEP, SurfaceGrid, interpolated_percentile,
  patch_extent,
};
use crate::{FeatureSet, Slice};

pub struct NearestGapPatches;
pub struct RelativeJointClearance;

impl FeatureSet for NearestGapPatches {
  fn name(&self) -> &str {
    "nearest_gap_patches"
  }

  fn feature_names(&self) -> Vec<String> {
    nearest_patch_names(PATCH_THRESHOLDS)
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    nearest_patch_values(slices, PATCH_THRESHOLDS)
  }
}

impl FeatureSet for RelativeJointClearance {
  fn name(&self) -> &str {
    "relative_joint_clearance"
  }

  fn feature_names(&self) -> Vec<String> {
    COMPARTMENTS
      .into_iter()
      .map(|(band, _, _)| format!("surface_alignment_{band}_relative_distance"))
      .collect()
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    let grid = SurfaceGrid::new(slices, false);
    let nearest = nearest_distances(&grid);
    let mut values = Vec::with_capacity(COMPARTMENTS.len());
    for (_, first, last) in COMPARTMENTS {
      let samples: Vec<_> = grid
        .rows_in_band(first, last)
        .flat_map(|(index, row)| {
          row
            .iter()
            .zip(nearest[index])
            .filter_map(|(point, distance)| Some((point.gap_width_px? as f64, distance?)))
        })
        .collect();
      if samples.len() < 44 {
        values.push(None);
        continue;
      }
      let mut widths: Vec<_> = samples.iter().map(|&(width, _)| width).collect();
      widths.sort_unstable_by(f64::total_cmp);
      let narrow = interpolated_percentile(&widths, 0.30);
      let wide = interpolated_percentile(&widths, 0.70);
      let scale = interpolated_percentile(&widths, 0.50).max(4.0);
      let (mut narrow_sum, mut wide_sum) = (0.0, 0.0);
      let (mut narrow_count, mut wide_count) = (0, 0);
      for (width, distance) in samples {
        if width <= narrow {
          narrow_sum += distance / scale;
          narrow_count += 1;
        }
        if width >= wide {
          wide_sum += distance / scale;
          wide_count += 1;
        }
      }
      values.push(Some(
        (narrow_sum / f64::from(narrow_count) - wide_sum / f64::from(wide_count)) as f32,
      ));
    }
    values
  }
}

pub(super) fn nearest_patch_names(thresholds: [usize; 3]) -> Vec<String> {
  let mut names = Vec::new();
  for (band, _, _) in COMPARTMENTS {
    for threshold in thresholds {
      for measure in NEAREST_PATCH_COLUMNS {
        names.push(format!("nearest_gap_{band}_{threshold}px_{measure}"));
      }
    }
  }
  names
}

pub(super) fn nearest_patch_values(slices: &[Slice], thresholds: [usize; 3]) -> Vec<Option<f32>> {
  let grid = SurfaceGrid::new(slices, false);
  let nearest = nearest_distances(&grid);
  let mut values = Vec::new();
  for (_, first, last) in COMPARTMENTS {
    let mut widths = Vec::new();
    for (row, &position) in nearest.iter().zip(&grid.slice_positions) {
      if (first..=last).contains(&position) {
        widths.extend_from_slice(row);
      }
    }
    let observed = widths.iter().flatten().count();
    for threshold in thresholds {
      if observed == 0 {
        values.extend([None; NEAREST_PATCH_COLUMNS.len()]);
        continue;
      }
      let threshold = threshold as f64;
      let narrow = widths
        .iter()
        .flatten()
        .filter(|&&width| width <= threshold)
        .count();
      let (size, span) = patch_extent(&widths, JOINT_WINDOW_COLUMNS, threshold);
      values.extend([
        Some(narrow as f32 / observed as f32),
        Some(size as f32 / observed as f32),
        Some(span as f32 / (widths.len() / JOINT_WINDOW_COLUMNS) as f32),
      ]);
    }
  }
  values
}

const SLICE_STEP: f64 = 4.0;
const PATCH_THRESHOLDS: [usize; 3] = [6, 9, 13];
const SLICE_RADIUS: usize = 3;
const COLUMN_RADIUS: usize = 4;
const NEAREST_PATCH_COLUMNS: [&str; 3] =
  ["observed_fraction", "largest_patch_fraction", "slice_span"];

pub(super) fn nearest_distances(grid: &SurfaceGrid) -> Vec<[Option<f64>; JOINT_WINDOW_COLUMNS]> {
  let mut pairs = Vec::new();
  for row in &grid.rows {
    let mut row_pairs = [None; JOINT_WINDOW_COLUMNS];
    for (pair, point) in row_pairs.iter_mut().zip(&row[grid.joint_columns()]) {
      *pair = point.facing_rows();
    }
    pairs.push(row_pairs);
  }

  let mut distances = Vec::new();
  for (slice, row) in pairs.iter().enumerate() {
    let mut row_distances = [None; JOINT_WINDOW_COLUMNS];
    let first_slice = slice.saturating_sub(SLICE_RADIUS);
    let last_slice = (slice + SLICE_RADIUS).min(pairs.len() - 1);
    for (column, &pair) in row.iter().enumerate() {
      let Some((top, bottom)) = pair else {
        continue;
      };
      let vertical_squared = (bottom - top).powi(2);
      let mut top_to_bottom = vertical_squared;
      let mut bottom_to_top = vertical_squared;
      let first_column = column.saturating_sub(COLUMN_RADIUS);
      let last_column = (column + COLUMN_RADIUS).min(JOINT_WINDOW_COLUMNS - 1);

      for neighbor_slice in first_slice..=last_slice {
        let slice_offset = neighbor_slice.abs_diff(slice) as f64 * SLICE_STEP;
        for neighbor_column in first_column..=last_column {
          if let Some((other_top, other_bottom)) = pairs[neighbor_slice][neighbor_column] {
            let column_offset =
              neighbor_column.abs_diff(column) as f64 * SURFACE_COLUMN_STEP as f64;
            let horizontal_squared = slice_offset.powi(2) + column_offset.powi(2);
            top_to_bottom = top_to_bottom.min(horizontal_squared + (other_bottom - top).powi(2));
            bottom_to_top = bottom_to_top.min(horizontal_squared + (other_top - bottom).powi(2));
          }
        }
      }
      row_distances[column] = Some((top_to_bottom.sqrt() + bottom_to_top.sqrt()) / 2.0);
    }
    distances.push(row_distances);
  }
  distances
}
