use super::FocusedGapAndBoneMargins;
use crate::{FeatureSet, Slice};

pub struct SmallFocusedGapAndBoneMargins;

impl FeatureSet for SmallFocusedGapAndBoneMargins {
  fn name(&self) -> &str {
    "small_focused_gap_and_bone_margins"
  }

  fn feature_names(&self) -> Vec<String> {
    FocusedGapAndBoneMargins
      .feature_names()
      .into_iter()
      .filter(|name| keep_column(name))
      .collect()
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    FocusedGapAndBoneMargins
      .feature_names()
      .into_iter()
      .zip(FocusedGapAndBoneMargins.extract(slices))
      .filter_map(|(name, value)| keep_column(&name).then_some(value))
      .collect()
  }
}

fn keep_column(name: &str) -> bool {
  if name.starts_with("normalized_") {
    return ["_p10", "_p50", "_share05", "_slice_lower", "_coverage"]
      .iter()
      .any(|suffix| name.ends_with(suffix));
  }
  if name.starts_with("focused_") {
    return !name.starts_with("focused_width_p25_") && !name.starts_with("focused_width_p75_");
  }
  ![
    "coronal_",
    "tibial_taper_",
    "upper_kl_tibial_relief_",
    "rim_profile_",
  ]
  .iter()
  .any(|prefix| name.starts_with(prefix))
}
