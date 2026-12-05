use feature_extraction::{
  FeatureSet,
  exporter::Exporter,
  features::{
    BoneContours, BoneFlare, BoneProfileAndGapPatches, BoneProfileNearGap, BoneWidthsFixedRows,
    GapCurvature, GapThresholdSweep, GapWidthBands, GapWidthCounts, GapWidthProportions,
    GigaKneeFeatures, JointMarginShape, JointMaskStrips, JointSpaceProfile, MaskAreaStats,
    NarrowGapPatches, NearestGapPatches, TibialRidge,
  },
  read_dataset,
};
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
  let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");

  let feature_sets: &[&dyn FeatureSet] = &[
    &MaskAreaStats,
    &GapWidthCounts,
    &GapWidthBands,
    &GapWidthProportions,
    &BoneProfileNearGap,
    &BoneProfileAndGapPatches,
    &BoneWidthsFixedRows,
    &NarrowGapPatches,
    &TibialRidge,
    &NearestGapPatches,
    &GapThresholdSweep,
    &GapCurvature,
    &BoneFlare,
    &JointMaskStrips,
    &BoneContours,
    &JointMarginShape,
    &JointSpaceProfile,
    &GigaKneeFeatures,
  ];

  let exporter = Exporter::new(
    &root.join("dataset/knee_labels.csv"),
    root.join("feature_exports"),
  )?;

  exporter.export(read_dataset()?, feature_sets)?;
  Ok(())
}
