use super::TinyFocusedGapAndBoneMargins;
use crate::{FeatureSet, Slice};

pub struct MicroFocusedGapAndBoneMargins;

impl FeatureSet for MicroFocusedGapAndBoneMargins {
  fn name(&self) -> &str {
    "micro_focused_gap_and_bone_margins"
  }

  fn feature_names(&self) -> Vec<String> {
    TinyFocusedGapAndBoneMargins
      .feature_names()
      .into_iter()
      .filter(|name| keep_column(name))
      .collect()
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    TinyFocusedGapAndBoneMargins
      .feature_names()
      .into_iter()
      .zip(TinyFocusedGapAndBoneMargins.extract(slices))
      .filter_map(|(name, value)| keep_column(&name).then_some(value))
      .collect()
  }
}

fn keep_column(name: &str) -> bool {
  if let Some(measure) = name.strip_prefix("tibial_ridge_") {
    return matches!(
      measure,
      "left_first_mean_px"
        | "left_last_mean_px"
        | "left_peak_spacing_fraction"
        | "center_first_mean_px"
        | "center_first_above_4px_fraction"
        | "center_peak_spacing_fraction"
        | "center_max_rise_px"
        | "right_first_above_4px_fraction"
        | "right_last_peak_px"
        | "right_last_above_4px_fraction"
        | "right_peak_spacing_fraction"
        | "right_max_rise_px"
    );
  }
  if name.starts_with("gap_sweep_") {
    return name.ends_with("_largest_patch_share_low") || name.ends_with("_max_area_increase");
  }
  if name.starts_with("nearest_gap_") {
    return (name.contains("_8px_") || name.contains("_11px_")) && name.ends_with("_slice_span");
  }
  matches!(name, "sqrt_gap_share_4_to_6_px" | "no_gap_fraction")
    || [
      "margin_",
      "early_margin_",
      "rim_",
      "normalized_",
      "focused_",
    ]
    .iter()
    .any(|prefix| name.starts_with(prefix))
}
