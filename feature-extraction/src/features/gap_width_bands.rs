use crate::{
  FeatureSet, Slice,
  consts::{BRIGHT_MASK_PIXEL, MASK_HEIGHT, MASK_WIDTH, SLICES_PER_KNEE},
};

pub struct GapWidthBands;

const WIDTH_BANDS: [(u32, &str); 8] = [
  (3, "1_to_3"),
  (6, "4_to_6"),
  (9, "7_to_9"),
  (12, "10_to_12"),
  (16, "13_to_16"),
  (24, "17_to_24"),
  (40, "25_to_40"),
  (u32::MAX, "41_plus"),
];

impl FeatureSet for GapWidthBands {
  fn name(&self) -> &str {
    "gap_width_bands"
  }

  fn feature_names(&self) -> Vec<String> {
    let mut names = Vec::new();
    for (_, label) in WIDTH_BANDS {
      names.push(format!("gap_band_count_{label}_px"));
    }
    names
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    let mut counts = [0u32; WIDTH_BANDS.len()];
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
        for y in bright_rows {
          let width = y - previous - 1;
          previous = y;
          if width > 0 {
            let band = WIDTH_BANDS.partition_point(|&(upper, _)| upper < width);
            counts[band] += 1;
          }
        }
      }
    }

    let mut values = Vec::new();
    for count in counts {
      values.push(Some(count as f32));
    }
    values
  }
}
