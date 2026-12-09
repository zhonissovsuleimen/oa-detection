use super::SmallFocusedGapAndBoneMargins;
use crate::{FeatureSet, Slice};

pub struct TinyFocusedGapAndBoneMargins;

impl FeatureSet for TinyFocusedGapAndBoneMargins {
  fn name(&self) -> &str {
    "tiny_focused_gap_and_bone_margins"
  }

  fn feature_names(&self) -> Vec<String> {
    SmallFocusedGapAndBoneMargins
      .feature_names()
      .into_iter()
      .filter(|name| keep_column(name))
      .collect()
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    SmallFocusedGapAndBoneMargins
      .feature_names()
      .into_iter()
      .zip(SmallFocusedGapAndBoneMargins.extract(slices))
      .filter_map(|(name, value)| keep_column(&name).then_some(value))
      .collect()
  }
}

fn keep_column(name: &str) -> bool {
  if name.starts_with("normalized_") {
    return name.ends_with("_coverage");
  }
  if name.starts_with("focused_") {
    return name.starts_with("focused_width_median_");
  }
  if name.starts_with("regional_") {
    return name.ends_with("_width_response");
  }
  if name.starts_with("gap_localization_") {
    return name.ends_with("_column_shift");
  }
  if name.starts_with("nearest_gap_") {
    return !name.ends_with("_5px_largest_patch_fraction");
  }
  if name.starts_with("gap_sweep_") {
    return !name.ends_with("_slice_span_low");
  }
  if name.starts_with("rim_") {
    return !name.ends_with("_sharpness");
  }
  !name.starts_with("gap_span_")
    && !matches!(
      name,
      "sqrt_gap_share_7_to_9_px"
        | "sqrt_gap_share_13_to_16_px"
        | "sqrt_gap_share_25_to_40_px"
        | "tibial_ridge_left_first_above_4px_fraction"
        | "tibial_ridge_left_last_peak_px"
        | "tibial_ridge_left_last_above_4px_fraction"
        | "tibial_ridge_left_max_rise_px"
        | "tibial_ridge_right_first_mean_px"
        | "tibial_ridge_right_mean_second_difference_px"
    )
}
