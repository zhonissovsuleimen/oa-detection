use feature_extraction::{
  FeatureSet,
  exporter::Exporter,
  features::{
    GapWidthBands, GapWidthCounts, GapWidthProportions, MaskAreaStats, NarrowGapPatches,
    NearestGapPatches,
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
    &NarrowGapPatches,
    &NearestGapPatches,
  ];

  let exporter = Exporter::new(
    &root.join("dataset/knee_labels.csv"),
    root.join("feature_exports"),
  )?;

  exporter.export(read_dataset()?, feature_sets)?;
  Ok(())
}
