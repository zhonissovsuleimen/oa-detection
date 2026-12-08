use crate::consts::{BRIGHT_MASK_PIXEL, MASK_HEIGHT, MASK_WIDTH};

pub(super) const CONTOUR_SLICE_BANDS_PERCENT: [(&str, usize, usize); 2] =
  [("first", 25, 45), ("last", 55, 75)];
pub(super) const SLICE_STEP: usize = 4;
const MIN_BONE_RUN_PIXELS: usize = 8;
#[derive(Clone, Copy)]
pub(super) struct Edges {
  pub(super) femur: usize,
  pub(super) tibia: usize,
}

pub(super) fn joint_edges(pixels: &[u8]) -> Vec<Option<Edges>> {
  let width = MASK_WIDTH as usize;
  (width / 6..width - width / 6)
    .map(|x| column_edges(pixels, x))
    .collect()
}

fn column_edges(pixels: &[u8], column: usize) -> Option<Edges> {
  let height = MASK_HEIGHT as usize;
  let bright = |row| pixels[row * MASK_WIDTH as usize + column] >= BRIGHT_MASK_PIXEL;
  let mut runs = Vec::new();
  let mut y = height / 4;
  let end = height - y;
  while y < end {
    if !bright(y) {
      y += 1;
      continue;
    }
    let start = y;
    while y < end && bright(y) {
      y += 1;
    }
    if y - start >= MIN_BONE_RUN_PIXELS {
      runs.push((start, y - 1));
    }
  }
  let expected_joint_row = height * 55 / 100;
  let joint_rows = height * 43 / 100..=height * 67 / 100;
  let mut best_edge = None;
  let mut best_distance = usize::MAX;
  for pair in runs.windows(2) {
    let edge = Edges {
      femur: pair[0].1,
      tibia: pair[1].0,
    };
    let midpoint = (edge.femur + edge.tibia) / 2;
    let gap_width = edge.tibia - edge.femur - 1;
    if gap_width <= height / 6 && joint_rows.contains(&midpoint) {
      let distance = midpoint.abs_diff(expected_joint_row);
      if distance < best_distance {
        best_distance = distance;
        best_edge = Some(edge);
      }
    }
  }
  best_edge
}

pub(super) fn percentile(values: &mut [f32], percent: usize) -> Option<f32> {
  if values.is_empty() {
    return None;
  }
  values.sort_by(|left, right| left.total_cmp(right));
  let rank = (values.len() - 1) * percent / 100;
  Some(values[rank])
}
