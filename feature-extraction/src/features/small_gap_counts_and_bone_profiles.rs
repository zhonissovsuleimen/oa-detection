use super::GapCountsAndBoneProfiles;
use crate::{FeatureSet, Slice};

pub struct SmallGapCountsAndBoneProfiles;

impl FeatureSet for SmallGapCountsAndBoneProfiles {
  fn name(&self) -> &str {
    "small_gap_counts_and_bone_profiles"
  }

  fn feature_names(&self) -> Vec<String> {
    GapCountsAndBoneProfiles
      .feature_names()
      .into_iter()
      .filter(|name| keep_column(name))
      .collect()
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    GapCountsAndBoneProfiles
      .feature_names()
      .into_iter()
      .zip(GapCountsAndBoneProfiles.extract(slices))
      .filter_map(|(name, value)| keep_column(&name).then_some(value))
      .collect()
  }
}

fn keep_column(name: &str) -> bool {
  let ends_with = |suffixes: &[&str]| suffixes.iter().any(|suffix| name.ends_with(suffix));
  if name.starts_with("section_") {
    let keep_depth = name.contains("_12px_") || name.contains("_43px_");
    return keep_depth
      && (name.starts_with("section_dct1_") || ends_with(&["_width", "_width_asymmetry"]));
  }
  if name.starts_with("gap_dct") {
    return !name.starts_with("gap_dct3_")
      && ends_with(&[
        "_p05",
        "_p25",
        "_p50",
        "_p90",
        "_le_6",
        "_le_10",
        "_vertical_minus_normal_width",
        "_left_minus_right_normal_width",
      ]);
  }
  if name.starts_with("narrow_gap_first_") || name.starts_with("narrow_gap_last_") {
    return name.contains("_5px_") || name.contains("_8px_");
  }
  if name.starts_with("nearest_gap_correction_") {
    return ends_with(&["_p50", "_p90", "_above_2_fraction"]);
  }
  if name.starts_with("facing_curvature_") {
    return ends_with(&["_difference_p90", "_same_direction_fraction"]);
  }
  if name.starts_with("gap_normals_") {
    return name.contains("_stride3_");
  }
  if name.starts_with("gap_spectral_amplitude_") {
    return ends_with(&["_slice_low", "_column_low", "_joint_low"]);
  }
  if name.starts_with("first_slice_") || name.starts_with("last_slice_") {
    return ends_with(&[
      "_p20_gap_p10_px",
      "_median_gap_p50_px",
      "_median_gap_p90_px",
    ]);
  }
  ![
    "first_femur_",
    "first_tibia_",
    "last_femur_",
    "last_tibia_",
    "surface_alignment_",
  ]
  .iter()
  .any(|prefix| name.starts_with(prefix))
}
