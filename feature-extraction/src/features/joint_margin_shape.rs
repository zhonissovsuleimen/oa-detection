use super::bone_contours::{CONTOUR_SLICE_BANDS_PERCENT, SLICE_STEP, joint_edges, percentile};
use crate::{
  FeatureSet, Slice,
  consts::{BRIGHT_MASK_PIXEL, MASK_WIDTH, SLICES_PER_KNEE},
};

pub struct JointMarginShape;

const COLUMNS: [&str; 5] = [
  "width_ratio_p50",
  "left_flare_p50",
  "left_flare_p90",
  "right_flare_p50",
  "right_flare_p90",
];

impl FeatureSet for JointMarginShape {
  fn name(&self) -> &str {
    "joint_margin_shape"
  }

  fn feature_names(&self) -> Vec<String> {
    let mut names = Vec::new();
    for (band, _, _) in CONTOUR_SLICE_BANDS_PERCENT {
      for bone in ["femur", "tibia"] {
        for column in COLUMNS {
          names.push(format!("{band}_{bone}_{column}"));
        }
      }
    }
    names
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    let width = MASK_WIDTH as usize;
    let mut values = Vec::new();
    for (_, first, last) in CONTOUR_SLICE_BANDS_PERCENT {
      let start = SLICES_PER_KNEE * first / 100;
      let end = SLICES_PER_KNEE * last / 100;
      let mut measures: [[Vec<f32>; 3]; 2] = Default::default();
      for slice in slices[start..end].iter().step_by(SLICE_STEP) {
        let pixels = slice.image.as_raw();
        let profile = joint_edges(pixels);
        let mut gaps: Vec<_> = profile
          .iter()
          .flatten()
          .filter(|edge| edge.tibia - edge.femur > 1)
          .collect();
        if gaps.len() < 10 {
          continue;
        }
        gaps.sort_unstable_by_key(|edge| edge.tibia - edge.femur - 1);
        let mut midpoints: Vec<_> = gaps[..gaps.len() / 2]
          .iter()
          .map(|edge| (edge.femur + edge.tibia) / 2)
          .collect();
        midpoints.sort_unstable();
        let joint_row = midpoints[(midpoints.len() - 1) / 2];
        for ([ratios, lefts, rights], direction) in measures.iter_mut().zip([-1isize, 1]) {
          let [near, middle, deep] = [20, 36, 52].map(|depth| {
            let y = joint_row.saturating_add_signed(direction * depth);
            let mut bands: Vec<_> = pixels
              .chunks_exact(width)
              .skip(y - 2)
              .take(5)
              .filter_map(widest_bone_run)
              .collect();
            bands.sort_unstable_by_key(|&(left, right)| right - left);
            (!bands.is_empty()).then(|| bands[(bands.len() - 1) / 2])
          });
          let (
            Some((near_left, near_right)),
            Some((mid_left, mid_right)),
            Some((deep_left, deep_right)),
          ) = (near, middle, deep)
          else {
            continue;
          };
          let reference_width = (mid_right - mid_left + 1) as f32;
          ratios.push((near_right - near_left + 1) as f32 / reference_width);
          lefts.push((2 * mid_left - deep_left - near_left) as f32 / reference_width);
          rights.push((near_right + deep_right - 2 * mid_right) as f32 / reference_width);
        }
      }
      for [mut ratios, mut lefts, mut rights] in measures {
        values.extend([
          percentile(&mut ratios, 50),
          percentile(&mut lefts, 50),
          percentile(&mut lefts, 90),
          percentile(&mut rights, 50),
          percentile(&mut rights, 90),
        ]);
      }
    }
    values
  }
}

fn widest_bone_run(row: &[u8]) -> Option<(i32, i32)> {
  let mut start = 0;
  let mut longest = (0, 0);
  for (x, &pixel) in row.iter().enumerate() {
    if pixel < BRIGHT_MASK_PIXEL {
      start = x + 1;
    } else if x + 1 - start > longest.1 - longest.0 {
      longest = (start, x + 1);
    }
  }
  (longest.1 - longest.0 >= row.len() / 12).then(|| (longest.0 as i32, longest.1 as i32 - 1))
}
