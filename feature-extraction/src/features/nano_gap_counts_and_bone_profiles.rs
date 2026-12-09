use super::MicroGapCountsAndBoneProfiles;
use crate::{FeatureSet, Slice};

pub struct NanoGapCountsAndBoneProfiles;

impl FeatureSet for NanoGapCountsAndBoneProfiles {
  fn name(&self) -> &str {
    "nano_gap_counts_and_bone_profiles"
  }

  fn feature_names(&self) -> Vec<String> {
    MicroGapCountsAndBoneProfiles
      .feature_names()
      .into_iter()
      .filter(|name| keep_column(name))
      .collect()
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    MicroGapCountsAndBoneProfiles
      .feature_names()
      .into_iter()
      .zip(MicroGapCountsAndBoneProfiles.extract(slices))
      .filter_map(|(name, value)| keep_column(&name).then_some(value))
      .collect()
  }
}

fn keep_column(name: &str) -> bool {
  if let Some(bin) = name.strip_prefix("gap_count_") {
    return matches!(
      bin,
      "0_px" | "3_px" | "6_px" | "7_px" | "8_to_9_px" | "21_to_32_px"
    );
  }
  name.starts_with("section_")
    || name.starts_with("gap_dct1_")
    || name.starts_with("narrow_gap_") && name.contains("_8px_")
}
