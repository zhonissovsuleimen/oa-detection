use super::{
  BoneContours, GapCurvature, GapThresholdSweep, GapWidthProportions, JointMaskStrips,
  JointMaskVariation, NarrowGapPatches, RegisteredBoneProfile, TibialRelief, TibialRidge,
  nearest_gap_patches::{nearest_patch_names, nearest_patch_values},
  tibial_ridge::ridge_values,
};
use crate::{FeatureSet, Slice};

pub struct KneeGradeGeometry;

const PATCH_THRESHOLDS: [usize; 3] = [5, 8, 11];
const RIDGE_OFFSET: isize = 12;
const FEATURE_SETS: &[&dyn FeatureSet] = &[
  &GapWidthProportions,
  &RegisteredBoneProfile,
  &NarrowGapPatches,
  &JointMaskVariation,
  &GapThresholdSweep,
  &GapCurvature,
  &JointMaskStrips,
  &BoneContours,
  &TibialRelief,
];

impl FeatureSet for KneeGradeGeometry {
  fn name(&self) -> &str {
    "knee_grade_geometry"
  }

  fn feature_names(&self) -> Vec<String> {
    let mut names: Vec<_> = FEATURE_SETS
      .iter()
      .flat_map(|set| set.feature_names())
      .collect();
    names.extend(TibialRidge.feature_names());
    names.extend(nearest_patch_names(PATCH_THRESHOLDS));
    names
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    let mut values: Vec<_> = FEATURE_SETS
      .iter()
      .flat_map(|set| set.extract(slices))
      .collect();
    values.extend(ridge_values(slices, RIDGE_OFFSET));
    values.extend(nearest_patch_values(slices, PATCH_THRESHOLDS));
    values
  }
}
