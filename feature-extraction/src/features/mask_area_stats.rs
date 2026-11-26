use crate::{FeatureSet, Slice};

pub struct MaskAreaStats;

impl FeatureSet for MaskAreaStats {
  fn name(&self) -> &str {
    "mask_area_stats"
  }

  fn feature_names(&self) -> &[&str] {
    &["mean_mask_area", "min_mask_area", "max_mask_area"]
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    if slices.is_empty() {
      return vec![None; self.feature_names().len()];
    }

    let count = slices.len().min(8);
    let start = (slices.len() - count) / 2;
    let middle = &slices[start..start + count];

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
      Some(total as f32 / count as f32),
      Some(min as f32),
      Some(max as f32),
    ]
  }
}
