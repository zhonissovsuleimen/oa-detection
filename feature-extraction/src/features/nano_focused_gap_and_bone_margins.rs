use super::MicroFocusedGapAndBoneMargins;
use crate::{FeatureSet, Slice};

pub struct NanoFocusedGapAndBoneMargins;

impl FeatureSet for NanoFocusedGapAndBoneMargins {
  fn name(&self) -> &str {
    "nano_focused_gap_and_bone_margins"
  }

  fn feature_names(&self) -> Vec<String> {
    MicroFocusedGapAndBoneMargins
      .feature_names()
      .into_iter()
      .filter(|name| keep_column(name))
      .collect()
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    MicroFocusedGapAndBoneMargins
      .feature_names()
      .into_iter()
      .zip(MicroFocusedGapAndBoneMargins.extract(slices))
      .filter_map(|(name, value)| keep_column(&name).then_some(value))
      .collect()
  }
}

fn keep_column(name: &str) -> bool {
  if let Some(measure) = name.strip_prefix("tibial_ridge_") {
    return matches!(
      measure,
      "left_last_mean_px"
        | "center_peak_spacing_fraction"
        | "right_first_above_4px_fraction"
        | "right_last_peak_px"
        | "right_last_above_4px_fraction"
        | "right_peak_spacing_fraction"
    );
  }
  !name.starts_with("normalized_")
    && !name.starts_with("margin_femur_left_")
    && !name.starts_with("margin_tibia_left_")
}
