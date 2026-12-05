use super::shared::bone_cross_section;
use crate::{FeatureSet, Slice, consts::SLICES_PER_KNEE};

pub struct BoneWidthsFixedRows;

const REFERENCE_ROW: usize = 205;
const OFFSETS: [usize; 2] = [12, 26];
const GROUPS: usize = 3;
const SLICE_MARGIN: usize = 20;
const SLICES_PER_GROUP: usize = (SLICES_PER_KNEE - 2 * SLICE_MARGIN) / GROUPS;
const ROWS: [usize; 4] = [
  REFERENCE_ROW - OFFSETS[0],
  REFERENCE_ROW - OFFSETS[1],
  REFERENCE_ROW + OFFSETS[0],
  REFERENCE_ROW + OFFSETS[1],
];

impl FeatureSet for BoneWidthsFixedRows {
  fn name(&self) -> &str {
    "bone_widths_fixed_rows"
  }

  fn feature_names(&self) -> Vec<String> {
    let mut names = Vec::new();
    for group in 1..=GROUPS {
      for row in ROWS {
        names.push(format!("group{group}_row{row}_width"));
      }
    }
    names
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    let inner_slices = &slices[SLICE_MARGIN..SLICES_PER_KNEE - SLICE_MARGIN];
    let mut values = Vec::new();
    for group in inner_slices.chunks_exact(SLICES_PER_GROUP) {
      let mut totals = [0; ROWS.len()];
      for slice in group {
        for (total, row) in totals.iter_mut().zip(ROWS) {
          let (width, _) = bone_cross_section(slice.image.as_raw(), row);
          *total += width;
        }
      }
      for total in totals {
        values.push(Some(total as f32 / SLICES_PER_GROUP as f32));
      }
    }
    values
  }
}
