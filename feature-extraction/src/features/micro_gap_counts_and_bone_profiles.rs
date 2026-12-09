use super::TinyGapCountsAndBoneProfiles;
use crate::{FeatureSet, Slice};

pub struct MicroGapCountsAndBoneProfiles;

impl FeatureSet for MicroGapCountsAndBoneProfiles {
  fn name(&self) -> &str {
    "micro_gap_counts_and_bone_profiles"
  }

  fn feature_names(&self) -> Vec<String> {
    TinyGapCountsAndBoneProfiles
      .feature_names()
      .into_iter()
      .filter(|name| keep_column(name))
      .collect()
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    TinyGapCountsAndBoneProfiles
      .feature_names()
      .into_iter()
      .zip(TinyGapCountsAndBoneProfiles.extract(slices))
      .filter_map(|(name, value)| keep_column(&name).then_some(value))
      .collect()
  }
}

fn keep_column(name: &str) -> bool {
  name.starts_with("gap_count_")
    || name.starts_with("gap_dct1_")
    || name.starts_with("section_dct1_") && name.ends_with("_43px_width")
    || name.ends_with("_width_asymmetry") && name != "section_femur_43px_width_asymmetry"
    || name.starts_with("narrow_gap_")
      && (name.contains("_8px_") && !name.ends_with("_largest_patch_fraction")
        || name == "narrow_gap_minimum_width_spread")
    || name == "last_slice_p20_gap_p10_px"
}
