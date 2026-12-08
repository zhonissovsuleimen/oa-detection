use crate::{
  FeatureSet, Slice,
  consts::{BRIGHT_MASK_PIXEL, MASK_HEIGHT, MASK_WIDTH, SLICES_PER_KNEE},
};

pub struct BoneContours;

impl FeatureSet for BoneContours {
  fn name(&self) -> &str {
    "bone_contours"
  }

  fn feature_names(&self) -> Vec<String> {
    let mut names = Vec::new();
    for (band, _, _) in CONTOUR_SLICE_BANDS_PERCENT {
      for column in SHAPE_COLUMNS {
        names.push(format!("{band}_{column}"));
      }
    }
    names
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    let mut values = Vec::new();
    for (_, start_percent, end_percent) in CONTOUR_SLICE_BANDS_PERCENT {
      let mut femur_roughness = Vec::new();
      let mut tibia_roughness = Vec::new();
      let mut femur_bend = Vec::new();
      let mut tibia_bend = Vec::new();
      let start = SLICES_PER_KNEE * start_percent / 100;
      let end = SLICES_PER_KNEE * end_percent / 100;
      for slice in slices[start..end].iter().step_by(SLICE_STEP) {
        let profile = joint_edges(slice.image.as_raw());
        let mut femur_deviations = Vec::new();
        let mut tibia_deviations = Vec::new();
        for window in profile.windows(ROUGHNESS_WINDOW) {
          if let [Some(left), Some(middle), Some(right)] = [
            window[0],
            window[ROUGHNESS_WINDOW / 2],
            window[ROUGHNESS_WINDOW - 1],
          ] {
            femur_deviations.push(deviation(left.femur, middle.femur, right.femur));
            tibia_deviations.push(deviation(left.tibia, middle.tibia, right.tibia));
          }
        }
        if femur_deviations.len() >= 10 {
          femur_roughness.push(percentile(&mut femur_deviations, 75).unwrap());
          tibia_roughness.push(percentile(&mut tibia_deviations, 75).unwrap());
        }
        for window in profile.windows(BEND_WINDOW) {
          if let [Some(left), Some(middle), Some(right)] =
            [window[0], window[BEND_WINDOW / 2], window[BEND_WINDOW - 1]]
          {
            femur_bend.push(deviation(left.femur, middle.femur, right.femur));
            tibia_bend.push(deviation(left.tibia, middle.tibia, right.tibia));
          }
        }
      }
      values.extend([
        percentile(&mut femur_roughness, 50),
        percentile(&mut femur_roughness, 90),
        percentile(&mut tibia_roughness, 50),
        percentile(&mut tibia_roughness, 90),
        percentile(&mut femur_bend, 50),
        percentile(&mut femur_bend, 90),
        percentile(&mut tibia_bend, 50),
        percentile(&mut tibia_bend, 90),
      ]);
    }
    values
  }
}

pub(super) const CONTOUR_SLICE_BANDS_PERCENT: [(&str, usize, usize); 2] =
  [("first", 25, 45), ("last", 55, 75)];
const ROUGHNESS_WINDOW: usize = 11;
const BEND_WINDOW: usize = 37;
pub(super) const SLICE_STEP: usize = 4;
const MIN_BONE_RUN_PIXELS: usize = 8;
const SHAPE_COLUMNS: [&str; 8] = [
  "femur_roughness_p50",
  "femur_roughness_p90",
  "tibia_roughness_p50",
  "tibia_roughness_p90",
  "femur_bend_p50",
  "femur_bend_p90",
  "tibia_bend_p50",
  "tibia_bend_p90",
];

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

fn deviation(left: usize, mid: usize, right: usize) -> f32 {
  (2 * mid).abs_diff(left + right) as f32 / 2.0
}

pub(super) fn percentile(values: &mut [f32], percent: usize) -> Option<f32> {
  if values.is_empty() {
    return None;
  }
  values.sort_by(|left, right| left.total_cmp(right));
  let rank = (values.len() - 1) * percent / 100;
  Some(values[rank])
}
