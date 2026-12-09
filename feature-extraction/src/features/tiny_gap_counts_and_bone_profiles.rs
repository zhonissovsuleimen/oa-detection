use super::SmallGapCountsAndBoneProfiles;
use crate::{FeatureSet, Slice};

pub struct TinyGapCountsAndBoneProfiles;

impl FeatureSet for TinyGapCountsAndBoneProfiles {
  fn name(&self) -> &str {
    "tiny_gap_counts_and_bone_profiles"
  }

  fn feature_names(&self) -> Vec<String> {
    SmallGapCountsAndBoneProfiles
      .feature_names()
      .into_iter()
      .filter(|name| keep_column(name))
      .collect()
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    SmallGapCountsAndBoneProfiles
      .feature_names()
      .into_iter()
      .zip(SmallGapCountsAndBoneProfiles.extract(slices))
      .filter_map(|(name, value)| keep_column(&name).then_some(value))
      .collect()
  }
}

fn keep_column(name: &str) -> bool {
  if name.starts_with("gap_dct1_") {
    return [
      "_p05",
      "_p50",
      "_p90",
      "_le_6",
      "_vertical_minus_normal_width",
      "_left_minus_right_normal_width",
    ]
    .iter()
    .any(|suffix| name.ends_with(suffix));
  }
  if name.starts_with("first_slice_") || name.starts_with("last_slice_") {
    return name.ends_with("_p20_gap_p10_px") || name.ends_with("_median_gap_p50_px");
  }
  name.starts_with("section_dct1_") && name.ends_with("_width")
    || name.ends_with("_width_asymmetry")
    || ["gap_count_", "narrow_gap_", "early_margin_"]
      .iter()
      .any(|prefix| name.starts_with(prefix))
}
