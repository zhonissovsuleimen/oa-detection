use feature_extraction::{
  FeatureSet,
  exporter::Exporter,
  features::{
    BoneContours, BoneFlare, BoneProfileAndGapPatches, BoneProfileNearGap, BoneSectionSpectrum,
    BoneWidthsFixedRows, CoronalBoneShape, GapCurvature, GapSurfaceShape, GapThresholdSweep,
    GapWidthBands, GapWidthCounts, GapWidthProportions, GigaKneeFeatures, JointMarginShape,
    JointMaskStrips, JointMaskVariation, JointSpaceProfile, KneeGeometry, KneeGradeGeometry,
    MaskAreaStats, NarrowGapPatches, NearestGapPatches, RegisteredBoneProfile, TibialRelief,
    TibialRidge,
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
    &BoneSectionSpectrum,
    &GapSurfaceShape,
    &CoronalBoneShape,
    &RegisteredBoneProfile,
    &JointMaskVariation,
    &TibialRelief,
    &KneeGeometry,
    &KneeGradeGeometry,
    &GigaKneeFeatures,
  ];

  let exporter = Exporter::new(
    &root.join("dataset/knee_labels.csv"),
    root.join("feature_exports"),
  )?;

  exporter.export(read_dataset()?, feature_sets)?;
  Ok(())
}
