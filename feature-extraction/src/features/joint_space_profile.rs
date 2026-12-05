use super::bone_contours::{CONTOUR_SLICE_BANDS_PERCENT, SLICE_STEP, joint_edges, percentile};
use crate::{
  FeatureSet, Slice,
  consts::{BRIGHT_MASK_PIXEL, MASK_HEIGHT, MASK_WIDTH, SLICES_PER_KNEE},
};

pub struct JointSpaceProfile;

const COLUMNS: [&str; 5] = [
  "slice_p20_gap_p10_px",
  "slice_median_gap_p10_px",
  "slice_median_gap_p50_px",
  "slice_median_gap_p90_px",
  "narrow_column_fraction",
];

impl FeatureSet for JointSpaceProfile {
  fn name(&self) -> &str {
    "joint_space_profile"
  }

  fn feature_names(&self) -> Vec<String> {
    let mut names = Vec::new();
    for (band, _, _) in CONTOUR_SLICE_BANDS_PERCENT {
      for column in COLUMNS {
        names.push(format!("{band}_{column}"));
      }
    }
    names
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    const CONTACT_NEIGHBORS: usize = 18;
    const CONTACT_HALF_HEIGHT: usize = 8;
    let width = MASK_WIDTH as usize;
    let mut values = Vec::new();
    for (_, first, last) in CONTOUR_SLICE_BANDS_PERCENT {
      let start = SLICES_PER_KNEE * first / 100;
      let end = SLICES_PER_KNEE * last / 100;
      let mut narrow = 0;
      let mut total = 0;
      let [mut lower, mut middle, mut upper] = [Vec::new(), Vec::new(), Vec::new()];
      for slice in slices[start..end].iter().step_by(SLICE_STEP) {
        let pixels = slice.image.as_raw();
        let measured = joint_edges(pixels);
        let mut gaps = Vec::new();
        for (column, edge) in measured.iter().enumerate() {
          if let Some(edge) = edge {
            gaps.push(edge.tibia - edge.femur - 1);
            continue;
          }
          // Estimate contact only when both neighboring gaps agree on the joint row.
          let left = &measured[column.saturating_sub(CONTACT_NEIGHBORS)..column];
          let right = &measured[column + 1..(column + CONTACT_NEIGHBORS + 1).min(measured.len())];
          let (Some(left), Some(right)) = (
            left.iter().rev().flatten().next(),
            right.iter().flatten().next(),
          ) else {
            continue;
          };
          let left_row = (left.femur + left.tibia) / 2;
          let right_row = (right.femur + right.tibia) / 2;
          let row = (left_row + right_row) / 2;
          let x = width / 6 + column;
          if left_row.abs_diff(right_row) <= 16
            && row >= CONTACT_HALF_HEIGHT
            && row + CONTACT_HALF_HEIGHT < MASK_HEIGHT as usize
            && (row - CONTACT_HALF_HEIGHT..=row + CONTACT_HALF_HEIGHT)
              .all(|y| pixels[y * width + x] >= BRIGHT_MASK_PIXEL)
          {
            gaps.push(0);
          }
        }
        if gaps.len() < 10 {
          continue;
        }
        narrow += gaps.iter().filter(|&&gap| gap <= 2).count();
        total += gaps.len();
        gaps.sort_unstable();
        let last_gap = gaps.len() - 1;
        lower.push(gaps[last_gap * 10 / 100] as f32);
        middle.push(gaps[last_gap * 50 / 100] as f32);
        upper.push(gaps[last_gap * 90 / 100] as f32);
      }
      values.extend([
        percentile(&mut lower, 20),
        percentile(&mut lower, 50),
        percentile(&mut middle, 50),
        percentile(&mut upper, 50),
        (total > 0).then(|| narrow as f32 / total as f32),
      ]);
    }
    values
  }
}
