use super::{
  BoneSectionSpectrum, GapSurfaceShape, GapWidthCounts, JointMarginShape, JointSpaceProfile,
  NarrowGapPatches,
};
use crate::{FeatureSet, Slice};

pub struct KneeGeometry;

const FEATURE_SETS: &[&dyn FeatureSet] = &[
  &GapWidthCounts,
  &BoneSectionSpectrum,
  &NarrowGapPatches,
  &GapSurfaceShape,
  &JointMarginShape,
  &JointSpaceProfile,
];

impl FeatureSet for KneeGeometry {
  fn name(&self) -> &str {
    "knee_geometry"
  }

  fn feature_names(&self) -> Vec<String> {
    FEATURE_SETS
      .iter()
      .flat_map(|set| set.feature_names())
      .collect()
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    FEATURE_SETS
      .iter()
      .flat_map(|set| set.extract(slices))
      .collect()
  }
}
