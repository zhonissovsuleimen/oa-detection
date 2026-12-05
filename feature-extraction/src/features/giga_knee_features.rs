use super::{
  BoneContours, BoneFlare, BoneProfileNearGap, BoneWidthsFixedRows, GapCurvature,
  GapThresholdSweep, JointMaskStrips, NarrowGapPatches, NearestGapPatches, TibialRidge,
};
use crate::{FeatureSet, Slice};

pub struct GigaKneeFeatures;

const FEATURE_SETS: &[&dyn FeatureSet] = &[
  &BoneProfileNearGap,
  &BoneWidthsFixedRows,
  &NarrowGapPatches,
  &TibialRidge,
  &NearestGapPatches,
  &GapThresholdSweep,
  &GapCurvature,
  &BoneFlare,
  &JointMaskStrips,
  &BoneContours,
];

impl FeatureSet for GigaKneeFeatures {
  fn name(&self) -> &str {
    "giga_knee_features"
  }

  fn feature_names(&self) -> Vec<String> {
    let mut names = Vec::new();
    for set in FEATURE_SETS {
      names.extend(set.feature_names());
    }
    names
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    let mut values = Vec::new();
    for set in FEATURE_SETS {
      values.extend(set.extract(slices));
    }
    values
  }
}
