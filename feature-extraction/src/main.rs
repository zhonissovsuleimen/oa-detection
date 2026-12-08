use feature_extraction::{
  FeatureSet,
  exporter::Exporter,
  features::{
    BoneMarginDetail, BoneMarginProfile, BoneSectionSpectrum, CompactCoronalShape,
    FocusedGapAndBoneMargins, GapCountsAndBoneProfiles, GapLocalization, GapSurfaceShape,
    GapThresholdSweep, GapWidthCounts, GapWidthProportions, JointGapSpan, JointMarginShape,
    JointSpaceProfile, NarrowGapConsistency, NarrowGapPatches, PooledBoneMargins,
    PooledGapWidthCounts, RegionalGapShape, RegisteredBoneProfile, RelativeJointClearance,
    TibialRelief, TibialRidge,
  },
  read_dataset,
};
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
  let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");

  let feature_sets: &[&dyn FeatureSet] =
    match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
      [] => &[&FocusedGapAndBoneMargins, &GapCountsAndBoneProfiles],
      [arg] if arg == "--compact" || arg == "--all" => &[
        &FocusedGapAndBoneMargins,
        &GapCountsAndBoneProfiles,
        &BoneMarginDetail,
        &BoneMarginProfile,
        &BoneSectionSpectrum,
        &CompactCoronalShape,
        &GapLocalization,
        &GapSurfaceShape,
        &GapThresholdSweep,
        &GapWidthCounts,
        &GapWidthProportions,
        &JointGapSpan,
        &JointMarginShape,
        &JointSpaceProfile,
        &NarrowGapConsistency,
        &NarrowGapPatches,
        &PooledBoneMargins,
        &PooledGapWidthCounts,
        &RegionalGapShape,
        &RegisteredBoneProfile,
        &RelativeJointClearance,
        &TibialRelief,
        &TibialRidge,
      ],
      _ => return Err("Usage: feature-extraction [--compact | --all]".into()),
    };

  let exporter = Exporter::new(
    &root.join("dataset/knee_labels.csv"),
    root.join("feature_exports"),
  )?;

  exporter.export(read_dataset()?, feature_sets)?;
  Ok(())
}
