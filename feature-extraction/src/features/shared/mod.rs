pub mod surface_grid;

use crate::consts::{BRIGHT_MASK_PIXEL, MASK_WIDTH};
use std::ops::Range;

pub fn band_range(length: usize, count: usize, band: usize) -> Range<usize> {
  let boundary = |i: usize| i * (length / count) + i.min(length % count);
  boundary(band)..boundary(band + 1)
}

pub fn interpolate(points: &[(f64, f64)], position: f64) -> f64 {
  let right = points.partition_point(|&(x, _)| x < position);
  if right == 0 {
    return points[0].1;
  }
  if right == points.len() {
    return points[right - 1].1;
  }
  let [(left_position, left_value), (right_position, right_value)] =
    [points[right - 1], points[right]];
  let fraction = (position - left_position) / (right_position - left_position);
  left_value + fraction * (right_value - left_value)
}

pub fn bone_cross_section(pixels: &[u8], row: usize) -> (usize, usize) {
  let image_width = MASK_WIDTH as usize;
  let mut width = 0;
  let mut column_sum = 0;
  for column in 0..image_width {
    let mut bone_pixels = 0;
    for y in row - 2..=row + 2 {
      if pixels[y * image_width + column] >= BRIGHT_MASK_PIXEL {
        bone_pixels += 1;
      }
    }
    if bone_pixels >= 3 {
      width += 1;
      column_sum += column;
    }
  }
  (width, column_sum)
}
