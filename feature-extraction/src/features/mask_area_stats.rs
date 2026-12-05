use crate::{FeatureSet, Slice, consts::SLICES_PER_KNEE};

pub struct MaskAreaStats;

impl FeatureSet for MaskAreaStats {
  fn name(&self) -> &str {
    "mask_area_stats"
  }

  fn feature_names(&self) -> Vec<String> {
    vec![
      "mean_mask_area".into(),
      "min_mask_area".into(),
      "max_mask_area".into(),
    ]
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    const CENTRAL_SLICES: usize = 8;
    let start = (SLICES_PER_KNEE - CENTRAL_SLICES) / 2;
    let middle = &slices[start..start + CENTRAL_SLICES];

    let mut total = 0;
    let mut min = usize::MAX;
    let mut max = 0;
    for slice in middle {
      let area = slice
        .image
        .as_raw()
        .iter()
        .filter(|&&pixel| pixel > 127)
        .count();
      total += area;
      min = min.min(area);
      max = max.max(area);
    }

    vec![
      Some(total as f32 / CENTRAL_SLICES as f32),
      Some(min as f32),
      Some(max as f32),
    ]
  }
}
