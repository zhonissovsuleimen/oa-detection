use feature_extraction::{
  FeatureSet,
  exporter::Exporter,
  features::{
    BoneContours, BoneFlare, BoneMarginDetail, BoneMarginProfile, BoneProfileAndGapPatches,
    BoneProfileNearGap, BoneSectionSpectrum, BoneWidthsFixedRows, CompactCoronalShape,
    FocusedGapAndBoneMargins, GapCountsAndBoneProfiles, GapCurvature, GapLocalization,
    GapSurfaceShape, GapThresholdSweep, GapWidthBands, GapWidthCounts, GapWidthProportions,
    GigaKneeFeatures, JointGapSpan, JointMarginShape, JointMaskStrips, JointMaskVariation,
    JointSpaceProfile, KneeGeometry, KneeGradeGeometry, MaskAreaStats,
    MicroFocusedGapAndBoneMargins, MicroGapCountsAndBoneProfiles, NanoFocusedGapAndBoneMargins,
    NanoGapCountsAndBoneProfiles, NarrowGapConsistency, NarrowGapPatches, NearestGapPatches,
    PooledBoneMargins, PooledGapWidthCounts, RegionalGapShape, RegisteredBoneProfile,
    RelativeJointClearance, SmallFocusedGapAndBoneMargins, SmallGapCountsAndBoneProfiles,
    TibialRelief, TibialRidge, TinyFocusedGapAndBoneMargins, TinyGapCountsAndBoneProfiles,
  },
  read_dataset,
};
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
  let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");

  let compact_sets: &[&dyn FeatureSet] = &[
    &FocusedGapAndBoneMargins,
    &GapCountsAndBoneProfiles,
    &SmallFocusedGapAndBoneMargins,
    &SmallGapCountsAndBoneProfiles,
    &TinyFocusedGapAndBoneMargins,
    &TinyGapCountsAndBoneProfiles,
    &MicroFocusedGapAndBoneMargins,
    &MicroGapCountsAndBoneProfiles,
    &NanoFocusedGapAndBoneMargins,
    &NanoGapCountsAndBoneProfiles,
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
  ];
  let additional_sets: &[&dyn FeatureSet] = &[
    &BoneContours,
    &BoneFlare,
    &BoneProfileAndGapPatches,
    &BoneProfileNearGap,
    &BoneWidthsFixedRows,
    &GapCurvature,
    &GapWidthBands,
    &GigaKneeFeatures,
    &JointMaskStrips,
    &JointMaskVariation,
    &KneeGeometry,
    &KneeGradeGeometry,
    &MaskAreaStats,
    &NearestGapPatches,
  ];
  let all_sets = [compact_sets, additional_sets].concat();
  let feature_sets: &[&dyn FeatureSet] =
    match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
      [] => &all_sets,
      [arg] if arg == "--all" => &all_sets,
      [arg] if arg == "--compact" => compact_sets,
      _ => return Err("Usage: feature-extraction [--compact | --all]".into()),
    };

  let exporter = Exporter::new(
    &root.join("dataset/knee_labels.csv"),
    root.join("feature_exports"),
  )?;

  exporter.export(read_dataset()?, feature_sets)?;
  Ok(())
}
