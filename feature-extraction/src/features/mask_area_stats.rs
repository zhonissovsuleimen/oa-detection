use crate::{FeatureSet, Slice};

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
    if slices.is_empty() {
      return vec![None; 3];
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
