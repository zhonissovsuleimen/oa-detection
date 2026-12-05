use super::bone_profile_near_gap::{BANDS, CHANNELS, section_profiles};
use crate::{FeatureSet, Slice};

pub struct BoneFlare;

impl FeatureSet for BoneFlare {
  fn name(&self) -> &str {
    "bone_flare"
  }

  fn feature_names(&self) -> Vec<String> {
    let mut names = Vec::new();
    for column in FLARE_COLUMNS {
      names.push(format!("section_relative_flare_{column}"));
    }
    names
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    let mut profiles = [[0.0; CHANNELS]; BANDS];
    for (profile, measurements) in profiles
      .iter_mut()
      .zip(section_profiles(slices, OFFSETS, BANDS))
    {
      let Some(measurements) = measurements else {
        return vec![None; FLARE_COLUMNS.len()];
      };
      *profile = measurements;
    }

    const FEMUR_NEAR_WIDTH: usize = 0;
    const FEMUR_FAR_WIDTH: usize = 2;
    const TIBIA_NEAR_WIDTH: usize = 4;
    const TIBIA_FAR_WIDTH: usize = 6;
    const HALF: usize = BANDS / 2;

    let mut tibia_width_sum = 0.0;
    for profile in &profiles {
      tibia_width_sum += profile[TIBIA_FAR_WIDTH];
    }
    let scale = (tibia_width_sum / BANDS as f64).max(1.0);
    let mut flare = [[0.0; 2]; BANDS];
    for (sample, profile) in flare.iter_mut().zip(&profiles) {
      sample[0] = (profile[FEMUR_NEAR_WIDTH] - profile[FEMUR_FAR_WIDTH]) / scale;
      sample[1] = (profile[TIBIA_NEAR_WIDTH] - profile[TIBIA_FAR_WIDTH]) / scale;
    }

    let mut first = [0.0; 2];
    let mut last = [0.0; 2];
    let mut spread = [0.0; 2];
    for bone in 0..2 {
      for band in 0..HALF {
        first[bone] += flare[band][bone];
        last[bone] += flare[band + HALF][bone];
      }
      first[bone] /= HALF as f64;
      last[bone] /= HALF as f64;
      let mean = (first[bone] + last[bone]) * 0.5;
      let mut squared_deviations = 0.0;
      for sample in flare {
        squared_deviations += (sample[bone] - mean).powi(2);
      }
      spread[bone] = (squared_deviations / BANDS as f64).sqrt();
    }

    let width_columns = [
      FEMUR_NEAR_WIDTH,
      FEMUR_FAR_WIDTH,
      TIBIA_NEAR_WIDTH,
      TIBIA_FAR_WIDTH,
    ];
    let mut asymmetry = [0.0; 4];
    for (index, column) in width_columns.into_iter().enumerate() {
      let mut difference_sum = 0.0;
      for band in 0..HALF {
        let opposite_band = BANDS - 1 - band;
        difference_sum += (profiles[band][column] - profiles[opposite_band][column]).abs();
      }
      asymmetry[index] = difference_sum / (HALF as f64 * scale);
    }
    [
      scale,
      first[0],
      first[1],
      last[0],
      last[1],
      spread[0],
      spread[1],
      asymmetry[0],
      asymmetry[1],
      asymmetry[2],
      asymmetry[3],
    ]
    .map(|value| Some(value as f32))
    .to_vec()
  }
}

const OFFSETS: [i32; 2] = [10, 22];

const FLARE_COLUMNS: [&str; 11] = [
  "tibia_reference_width_px",
  "first_femur_flare_mean",
  "first_tibia_flare_mean",
  "last_femur_flare_mean",
  "last_tibia_flare_mean",
  "femur_flare_std",
  "tibia_flare_std",
  "femur_near_mirrored_width_asymmetry",
  "femur_far_mirrored_width_asymmetry",
  "tibia_near_mirrored_width_asymmetry",
  "tibia_far_mirrored_width_asymmetry",
];
