use super::{
  bone_profile_near_gap::BANDS,
  bone_section_spectrum::{DEPTHS, bone_profiles, sample_sections},
};
use crate::{FeatureSet, Slice};

pub struct RegisteredBoneProfile;

const FLARE_COLUMNS: [&str; 11] = [
  "tibia_reference_width_px",
  "first_femur_flare_mean",
  "first_tibia_flare_mean",
  "last_femur_flare_mean",
  "last_tibia_flare_mean",
  "femur_flare_std",
  "tibia_flare_std",
  "femur_12px_mirrored_width_asymmetry",
  "femur_26px_mirrored_width_asymmetry",
  "tibia_12px_mirrored_width_asymmetry",
  "tibia_26px_mirrored_width_asymmetry",
];

impl FeatureSet for RegisteredBoneProfile {
  fn name(&self) -> &str {
    "registered_bone_profile"
  }

  fn feature_names(&self) -> Vec<String> {
    let mut names = Vec::new();
    for band in 1..=BANDS {
      for bone in ["femur", "tibia"] {
        for depth in &DEPTHS[..2] {
          let prefix = format!("section_band{band}_{bone}_{depth}px");
          names.extend([format!("{prefix}_width"), format!("{prefix}_center")]);
        }
      }
    }
    names.extend(FLARE_COLUMNS.map(|column| format!("section_relative_flare_{column}")));
    names
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    const FEMUR: usize = 0;
    const TIBIA: usize = 2 * DEPTHS.len();
    const HALF: usize = BANDS / 2;
    let sections = sample_sections(slices);
    if sections.len() < BANDS + 2 {
      return vec![None; BANDS * 8 + FLARE_COLUMNS.len()];
    }
    let profiles = bone_profiles(&sections[1..sections.len() - 1]);
    let mut values = Vec::new();
    for profile in &profiles {
      for bone in [FEMUR, TIBIA] {
        values.extend(
          profile[bone..bone + 4]
            .iter()
            .map(|&value| Some(value as f32)),
        );
      }
    }

    let scale = (profiles.iter().map(|row| row[TIBIA + 2]).sum::<f64>() / BANDS as f64).max(1.0);
    let flare = profiles.map(|row| {
      [
        (row[FEMUR] - row[FEMUR + 2]) / scale,
        (row[TIBIA] - row[TIBIA + 2]) / scale,
      ]
    });
    let [first_mean, last_mean] = [&flare[..HALF], &flare[HALF..]]
      .map(|half| [0, 1].map(|bone| half.iter().map(|row| row[bone]).sum::<f64>() / HALF as f64));
    let spread = [0, 1].map(|bone| {
      let mean = (first_mean[bone] + last_mean[bone]) * 0.5;
      let squared = flare
        .iter()
        .map(|row| (row[bone] - mean).powi(2))
        .sum::<f64>();
      (squared / BANDS as f64).sqrt()
    });
    values.push(Some(scale as f32));
    for pair in [first_mean, last_mean, spread] {
      values.extend(pair.map(|value| Some(value as f32)));
    }
    for channel in [FEMUR, FEMUR + 2, TIBIA, TIBIA + 2] {
      let difference = profiles[..HALF]
        .iter()
        .zip(profiles[HALF..].iter().rev())
        .map(|(first, last)| (first[channel] - last[channel]).abs())
        .sum::<f64>();
      values.push(Some((difference / (HALF as f64 * scale)) as f32));
    }
    values
  }
}
