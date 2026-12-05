use super::{
  GapWidthProportions, NarrowGapPatches,
  bone_profile_near_gap::{BANDS, CHANNELS, section_profiles},
};
use crate::{FeatureSet, Slice};

pub struct BoneProfileAndGapPatches;

const DEPTHS: [i32; 2] = [12, 26];

impl FeatureSet for BoneProfileAndGapPatches {
  fn name(&self) -> &str {
    "bone_profile_and_gap_patches"
  }

  fn feature_names(&self) -> Vec<String> {
    let mut names = GapWidthProportions.feature_names();
    for band in 1..=BANDS {
      for bone in ["femur", "tibia"] {
        for depth in DEPTHS {
          let prefix = format!("section_band{band}_{bone}_{depth}px");
          names.extend([format!("{prefix}_width"), format!("{prefix}_center")]);
        }
      }
    }
    names.extend(NarrowGapPatches.feature_names());
    names
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    let mut values = GapWidthProportions.extract(slices);
    for profile in section_profiles(slices, DEPTHS, BANDS) {
      if let Some(profile) = profile {
        values.extend(profile.map(|value| Some(value as f32)));
      } else {
        values.extend([None; CHANNELS]);
      }
    }
    values.extend(NarrowGapPatches.extract(slices));
    values
  }
}
