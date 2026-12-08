use crate::{
  FeatureSet, Slice,
  consts::{BRIGHT_MASK_PIXEL, MASK_HEIGHT, MASK_WIDTH, SLICES_PER_KNEE},
};

const UPPER_BOUNDS: [u32; 23] = [
  0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 20, 24, 32, 40, 48, 64,
];
const POOLED_UPPER_BOUNDS: [u32; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 9, 13, 20, 32];

pub struct GapWidthCounts;
pub struct PooledGapWidthCounts;

impl FeatureSet for GapWidthCounts {
  fn name(&self) -> &str {
    "gap_width_counts"
  }

  fn feature_names(&self) -> Vec<String> {
    bin_names(&UPPER_BOUNDS)
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    count_gaps(slices, &UPPER_BOUNDS)
  }
}

impl FeatureSet for PooledGapWidthCounts {
  fn name(&self) -> &str {
    "pooled_gap_width_counts"
  }

  fn feature_names(&self) -> Vec<String> {
    bin_names(&POOLED_UPPER_BOUNDS)
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    count_gaps(slices, &POOLED_UPPER_BOUNDS)
  }
}

fn bin_names(upper_bounds: &[u32]) -> Vec<String> {
  let mut names = Vec::with_capacity(upper_bounds.len() + 1);
  let mut lower = 0;
  for &upper in upper_bounds {
    let name = if lower == upper {
      format!("gap_count_{upper}_px")
    } else {
      format!("gap_count_{lower}_to_{upper}_px")
    };
    names.push(name);
    lower = upper + 1;
  }
  names.push(format!("gap_count_{lower}_plus_px"));
  names
}

fn count_gaps(slices: &[Slice], upper_bounds: &[u32]) -> Vec<Option<f32>> {
  let mut counts = vec![0u32; upper_bounds.len() + 1];
  let first_slice = SLICES_PER_KNEE / 4 + 1;
  let end_slice = 3 * SLICES_PER_KNEE / 4;
  let first_row = MASK_HEIGHT / 4;
  let end_row = 3 * MASK_HEIGHT / 4;

  for slice in slices[first_slice..end_slice].iter().step_by(4) {
    for x in 0..MASK_WIDTH {
      let mut bright_rows =
        (first_row..end_row).filter(|&y| slice.image.get_pixel(x, y)[0] >= BRIGHT_MASK_PIXEL);
      let Some(mut previous) = bright_rows.next() else {
        continue;
      };
      let mut found_gap = false;
      for y in bright_rows {
        let width = y - previous - 1;
        previous = y;
        if width > 0 {
          let bin = upper_bounds.partition_point(|&upper| upper < width);
          counts[bin] += 1;
          found_gap = true;
        }
      }
      if !found_gap {
        counts[0] += 1;
      }
    }
  }
  counts.into_iter().map(|count| Some(count as f32)).collect()
}
