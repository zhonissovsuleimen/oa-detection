use super::{
  GapWidthProportions,
  shared::{
    bone_cross_section,
    surface_grid::{locate_gap, median},
  },
};
use crate::{
  FeatureSet, Slice,
  consts::{MASK_WIDTH, SLICES_PER_KNEE},
};

pub struct BoneProfileNearGap;

const SLICE_MARGIN: usize = 20;
const WIDTH_GROUPS: usize = 3;
const WIDTH_OFFSETS: [i32; 2] = [8, 18];
pub(super) const BANDS: usize = 6;
pub(super) const CHANNELS: usize = 2 * WIDTH_OFFSETS.len() * 2;

impl FeatureSet for BoneProfileNearGap {
  fn name(&self) -> &str {
    "bone_profile_near_gap"
  }

  fn feature_names(&self) -> Vec<String> {
    let mut names = GapWidthProportions.feature_names();
    for group in 1..=WIDTH_GROUPS {
      for bone in ["femur", "tibia"] {
        for offset in WIDTH_OFFSETS {
          names.push(format!("section_band{group}_{bone}_{offset}px_width"));
        }
      }
    }
    names
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    let mut values = GapWidthProportions.extract(slices);
    for profile in section_profiles(slices, WIDTH_OFFSETS, WIDTH_GROUPS) {
      if let Some(measurements) = profile {
        for &[width, _center] in measurements.as_chunks::<2>().0 {
          values.push(Some(width as f32));
        }
      } else {
        values.extend([None; 2 * WIDTH_OFFSETS.len()]);
      }
    }
    values
  }
}

pub(super) fn section_profiles(
  slices: &[Slice],
  offsets: [i32; 2],
  bands: usize,
) -> impl Iterator<Item = Option<[f64; CHANNELS]>> + '_ {
  let inner_slices = &slices[SLICE_MARGIN..SLICES_PER_KNEE - SLICE_MARGIN];
  inner_slices
    .chunks_exact(inner_slices.len() / bands)
    .take(bands)
    .map(move |band| {
      let mut sums = [0.0; CHANNELS];
      let mut measured_slices = 0;
      for slice in band {
        if let Some(measurements) = measure_sections(slice, offsets) {
          for (sum, measurement) in sums.iter_mut().zip(measurements) {
            *sum += measurement;
          }
          measured_slices += 1;
        }
      }
      (measured_slices > 0).then(|| sums.map(|sum| sum / measured_slices as f64))
    })
}

fn measure_sections(slice: &Slice, offsets: [i32; 2]) -> Option<[f64; CHANNELS]> {
  let pixels = slice.image.as_raw();
  let gaps = section_gaps(pixels);
  let (center_x, center_y) = section_center(&gaps)?;
  let mut bones = [0.0; CHANNELS];
  for (bone, direction) in [-1, 1].into_iter().enumerate() {
    for (offset_index, offset) in offsets.into_iter().enumerate() {
      let row = (center_y + direction * offset) as usize;
      let (count, x_sum) = bone_cross_section(pixels, row);
      if count > 0 {
        let width_index = 2 * (bone * offsets.len() + offset_index);
        bones[width_index] = count as f64;
        bones[width_index + 1] = x_sum as f64 / count as f64 - f64::from(center_x);
      }
    }
  }
  Some(bones)
}

pub(super) fn section_gaps(pixels: &[u8]) -> Vec<(usize, usize, usize)> {
  (0..MASK_WIDTH as usize)
    .filter_map(|x| locate_gap(pixels, x, 118..281, 60, 257).map(|(top, bottom)| (x, top, bottom)))
    .collect()
}

pub(super) fn section_center(gaps: &[(usize, usize, usize)]) -> Option<(i32, i32)> {
  if gaps.len() < 28 {
    return None;
  }
  let mut widths: Vec<_> = gaps.iter().map(|&(_, top, bottom)| bottom - top).collect();
  let cutoff_index = (widths.len() - 1) * 40 / 100;
  let cutoff = *widths.select_nth_unstable(cutoff_index).1;
  let mut narrow_columns = Vec::new();
  let mut narrow_midpoints = Vec::new();
  for &(x, top, bottom) in gaps {
    if bottom - top <= cutoff {
      narrow_columns.push(x as f64);
      narrow_midpoints.push((top + bottom) as f64 / 2.0);
    }
  }
  Some((
    median(&mut narrow_columns)? as i32,
    median(&mut narrow_midpoints)? as i32,
  ))
}
