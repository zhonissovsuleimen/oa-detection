use super::{
  joint_mask_strips::{joint_centers, strip_mean},
  shared::surface_grid::{COMPARTMENTS, SurfaceGrid, surface_slices},
};
use crate::{FeatureSet, Slice};

pub struct JointMaskVariation;

const STRIPS: [(&str, i32); 5] = [
  ("above_10", -10),
  ("above_5", -5),
  ("center", 0),
  ("below_5", 5),
  ("below_10", 10),
];

impl FeatureSet for JointMaskVariation {
  fn name(&self) -> &str {
    "joint_mask_variation"
  }

  fn feature_names(&self) -> Vec<String> {
    let mut names = Vec::new();
    for (band, _, _) in COMPARTMENTS {
      names.extend(STRIPS.map(|(strip, _)| format!("raw_strip_std_{band}_{strip}")));
    }
    names
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    let grid = SurfaceGrid::new(slices, false);
    let Some((center_x, joint_rows)) = joint_centers(&grid) else {
      return vec![None; COMPARTMENTS.len() * STRIPS.len()];
    };
    let columns = center_x - 50..center_x + 50;
    let frames: Vec<_> = surface_slices(slices).collect();
    let mut values = Vec::new();
    for (_, first, last) in COMPARTMENTS {
      for (_, offset) in STRIPS {
        let mut samples = Vec::new();
        for (index, _) in grid.rows_in_band(first, last) {
          if let Some(joint_row) = joint_rows[index] {
            let row = (joint_row as i32 + offset) as usize;
            samples.push(strip_mean(frames[index], row - 2..row + 3, columns.clone()));
          }
        }
        let count = samples.len() as f64;
        let deviation = (!samples.is_empty()).then(|| {
          let mean = samples.iter().sum::<f64>() / count;
          let squared = samples
            .iter()
            .map(|sample| (sample - mean).powi(2))
            .sum::<f64>();
          (squared / count).sqrt() as f32
        });
        values.push(deviation);
      }
    }
    values
  }
}
