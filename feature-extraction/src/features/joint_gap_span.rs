use super::shared::surface_grid::{COMPARTMENTS, JOINT_WINDOW_COLUMNS, SurfaceGrid};
use crate::{FeatureSet, Slice};

pub struct JointGapSpan;

#[derive(Clone, Copy, Default)]
struct Patch {
  root: usize,
  size: usize,
  first_row: usize,
  last_row: usize,
  first_column: usize,
  last_column: usize,
}

impl FeatureSet for JointGapSpan {
  fn name(&self) -> &str {
    "joint_gap_span"
  }

  fn feature_names(&self) -> Vec<String> {
    COMPARTMENTS
      .map(|(band, _, _)| format!("gap_span_{band}_direction"))
      .to_vec()
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    let grid = SurfaceGrid::new(slices, false);
    let width = JOINT_WINDOW_COLUMNS;
    let mut values = Vec::with_capacity(COMPARTMENTS.len());
    for (_, first, last) in COMPARTMENTS {
      let widths = grid.gap_widths_in_band(first, last);
      let height = widths.len() / width;
      let mut observed: Vec<_> = widths
        .iter()
        .enumerate()
        .filter_map(|(point, width)| width.map(|gap| (gap, point)))
        .collect();
      if observed.len() < 40 || height < 8 {
        values.push(None);
        continue;
      }
      observed.sort_unstable();
      let lower = observed[(observed.len() - 1) / 2].0 as f64;
      let upper = observed[observed.len() / 2].0 as f64;
      let scale = ((lower + upper) / 2.0).max(3.0);
      let minimum_area = observed.len().div_ceil(12);
      let mut patches = vec![Patch::default(); widths.len()];
      let (mut along_slices, mut across_columns) = (None, None);
      // Add cells in order of gap width and join adjacent cells as the threshold rises.
      for (gap, point) in observed {
        let (row, column) = (point / width, point % width);
        patches[point] = Patch {
          root: point,
          size: 1,
          first_row: row,
          last_row: row,
          first_column: column,
          last_column: column,
        };
        let neighbors = [
          (row > 0).then(|| point - width),
          (row + 1 < height).then_some(point + width),
          (column > 0).then(|| point - 1),
          (column + 1 < width).then_some(point + 1),
        ];
        for mut neighbor in neighbors.into_iter().flatten() {
          if patches[neighbor].size == 0 {
            continue;
          }
          while patches[neighbor].root != neighbor {
            let parent = patches[neighbor].root;
            patches[neighbor].root = patches[parent].root;
            neighbor = patches[neighbor].root;
          }
          if neighbor == point {
            continue;
          }
          let added = patches[neighbor];
          patches[neighbor].root = point;
          let patch = &mut patches[point];
          patch.size += added.size;
          patch.first_row = patch.first_row.min(added.first_row);
          patch.last_row = patch.last_row.max(added.last_row);
          patch.first_column = patch.first_column.min(added.first_column);
          patch.last_column = patch.last_column.max(added.last_column);
        }
        let patch = patches[point];
        if patch.size >= minimum_area {
          let rows = patch.last_row - patch.first_row + 1;
          let columns = patch.last_column - patch.first_column + 1;
          if 3 * rows >= 2 * height && 3 * columns >= width {
            along_slices.get_or_insert(gap);
          }
          if 3 * columns >= 2 * width && 3 * rows >= height {
            across_columns.get_or_insert(gap);
          }
        }
        if along_slices.is_some() && across_columns.is_some() {
          break;
        }
      }
      values.push(
        along_slices
          .zip(across_columns)
          .map(|(along, across)| ((along as f64 - across as f64) / scale) as f32),
      );
    }
    values
  }
}
