use super::{
  BoneSectionSpectrum, GapSurfaceShape, JointMarginShape, JointSpaceProfile, NarrowGapConsistency,
  NarrowGapPatches, PooledBoneMargins, PooledGapWidthCounts, RelativeJointClearance,
};
use crate::{FeatureSet, Slice};

pub struct GapCountsAndBoneProfiles;

const FEATURE_SETS: [&dyn FeatureSet; 9] = [
  &PooledGapWidthCounts,
  &BoneSectionSpectrum,
  &NarrowGapPatches,
  &GapSurfaceShape,
  &JointMarginShape,
  &JointSpaceProfile,
  &PooledBoneMargins,
  &NarrowGapConsistency,
  &RelativeJointClearance,
];

impl FeatureSet for GapCountsAndBoneProfiles {
  fn name(&self) -> &str {
    "gap_counts_and_bone_profiles"
  }

  fn feature_names(&self) -> Vec<String> {
    FEATURE_SETS
      .into_iter()
      .flat_map(|set| set.feature_names())
      .filter(|name| keep_column(name))
      .collect()
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    FEATURE_SETS
      .into_iter()
      .flat_map(|set| set.feature_names().into_iter().zip(set.extract(slices)))
      .filter_map(|(name, value)| keep_column(&name).then_some(value))
      .collect()
  }
}

fn keep_column(name: &str) -> bool {
  !(name.starts_with("margin_")
    || name.ends_with("_narrow_column_fraction")
    || name == "section_dct1_femur_60px_center"
    || name.starts_with("facing_curvature_") && name.ends_with("_column_tibia_p80")
    || name.starts_with("narrow_gap_")
      && (name.ends_with("_8px_observed_fraction") || name.ends_with("_11px_observed_fraction"))
    || name.starts_with("gap_spectral_amplitude_") && name.ends_with("_joint_high")
    || name.starts_with("section_dct2_") && name.ends_with("_center")
    || name.starts_with("gap_normals_")
      && (name.ends_with("_above_0_6") || name.ends_with("_below_0_8")))
}
