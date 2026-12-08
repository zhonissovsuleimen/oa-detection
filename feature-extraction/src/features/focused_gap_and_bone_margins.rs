use super::{
  BoneMarginDetail, BoneMarginProfile, CompactCoronalShape, GapLocalization, GapThresholdSweep,
  GapWidthProportions, JointGapSpan, PooledBoneMargins, RegionalGapShape, RegisteredBoneProfile,
  TibialRelief, TibialRidge,
  nearest_gap_patches::{nearest_patch_names, nearest_patch_values},
  shared::surface_grid::{COMPARTMENTS, SurfaceGrid, interpolated_percentile},
  tibial_ridge::ridge_values,
};
use crate::{FeatureSet, Slice};

pub struct FocusedGapAndBoneMargins;

const PATCH_THRESHOLDS: [usize; 3] = [5, 8, 11];
const RIDGE_OFFSET: isize = 12;
const TIBIA_REFERENCE_WIDTH: &str = "section_relative_flare_tibia_reference_width_px";
const GAP_SETS: &[&dyn FeatureSet] = &[&GapWidthProportions, &GapThresholdSweep, &TibialRelief];
const SHAPE_SETS: &[&dyn FeatureSet] = &[
  &CompactCoronalShape,
  &PooledBoneMargins,
  &RegionalGapShape,
  &BoneMarginDetail,
  &JointGapSpan,
  &GapLocalization,
  &BoneMarginProfile,
];

const GAP_QUANTILES: [f64; 5] = [0.10, 0.30, 0.50, 0.75, 0.90];
const GAP_THRESHOLDS: [f64; 4] = [0.03, 0.05, 0.075, 0.10];
const GAP_COLUMNS: [&str; 13] = [
  "p10",
  "p30",
  "p50",
  "p75",
  "p90",
  "share03",
  "share05",
  "share075",
  "share10",
  "slice_lower",
  "slice_typical",
  "slice_median",
  "coverage",
];
const FOCUSED_GAP_COLUMNS: [&str; 6] = [
  "width_p10",
  "width_p25",
  "width_median",
  "width_p75",
  "slice_p10",
  "slice_median",
];

impl FeatureSet for FocusedGapAndBoneMargins {
  fn name(&self) -> &str {
    "focused_gap_and_bone_margins"
  }

  fn feature_names(&self) -> Vec<String> {
    let mut names: Vec<_> = GAP_SETS
      .iter()
      .flat_map(|set| set.feature_names())
      .chain(TibialRidge.feature_names())
      .chain(nearest_patch_names(PATCH_THRESHOLDS))
      .chain(SHAPE_SETS.iter().flat_map(|set| set.feature_names()))
      .filter(|name| keep_column(name))
      .collect();
    for (band, _, _) in COMPARTMENTS {
      names.extend(GAP_COLUMNS.map(|column| format!("normalized_{band}_{column}")));
    }
    for column in FOCUSED_GAP_COLUMNS {
      names.extend([
        format!("focused_{column}_narrower"),
        format!("focused_{column}_wider"),
      ]);
    }
    names
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    let scale = RegisteredBoneProfile
      .feature_names()
      .iter()
      .position(|name| name == TIBIA_REFERENCE_WIDTH)
      .and_then(|index| RegisteredBoneProfile.extract(slices)[index])
      .map(f64::from)
      .unwrap_or(120.0);
    let ridge = TibialRidge
      .feature_names()
      .into_iter()
      .zip(ridge_values(slices, RIDGE_OFFSET));
    let nearest = nearest_patch_names(PATCH_THRESHOLDS)
      .into_iter()
      .zip(nearest_patch_values(slices, PATCH_THRESHOLDS));
    let mut values: Vec<_> = GAP_SETS
      .iter()
      .flat_map(|set| set.feature_names().into_iter().zip(set.extract(slices)))
      .chain(ridge)
      .chain(nearest)
      .chain(
        SHAPE_SETS
          .iter()
          .flat_map(|set| set.feature_names().into_iter().zip(set.extract(slices))),
      )
      .filter_map(|(name, value)| keep_column(&name).then_some(value))
      .collect();

    let grid = SurfaceGrid::new(slices, false);
    const EDGE_TRIM: usize = 8;
    for (_, first, last) in COMPARTMENTS {
      let (mut widths, mut lower, mut medians) = (Vec::new(), Vec::new(), Vec::new());
      let mut possible = 0;
      for (_, points) in grid.rows_in_band(first, last) {
        let center = &points[EDGE_TRIM..points.len() - EDGE_TRIM];
        possible += center.len();
        let mut slice_widths: Vec<_> = center
          .iter()
          .filter_map(|point| point.gap_width_px.map(|width| width as f64 / scale))
          .collect();
        if slice_widths.len() < 12 {
          continue;
        }
        slice_widths.sort_unstable_by(f64::total_cmp);
        lower.push(interpolated_percentile(&slice_widths, 0.20));
        medians.push(interpolated_percentile(&slice_widths, 0.50));
        widths.extend(slice_widths);
      }
      if lower.len() < 6 {
        values.extend([None; GAP_COLUMNS.len()]);
        continue;
      }
      widths.sort_unstable_by(f64::total_cmp);
      lower.sort_unstable_by(f64::total_cmp);
      medians.sort_unstable_by(f64::total_cmp);
      values.extend(GAP_QUANTILES.map(|q| Some(interpolated_percentile(&widths, q) as f32)));
      values.extend(GAP_THRESHOLDS.map(|cut| {
        Some(widths.partition_point(|&width| width <= cut) as f32 / widths.len() as f32)
      }));
      values.extend([
        Some(interpolated_percentile(&lower, 0.20) as f32),
        Some((lower.iter().sum::<f64>() / lower.len() as f64) as f32),
        Some(interpolated_percentile(&medians, 0.20) as f32),
        Some(widths.len() as f32 / possible as f32),
      ]);
    }

    const SEARCH_RADIUS: usize = 2;
    const FOCUS_RADIUS: usize = 6;
    let profiles = COMPARTMENTS.map(|(_, first, last)| {
      let rows: Vec<_> = grid.rows_in_band(first, last).map(|(_, row)| row).collect();
      let mut candidates = Vec::new();
      for column in FOCUS_RADIUS..rows.first()?.len() - FOCUS_RADIUS {
        let mut widths: Vec<_> = rows
          .iter()
          .flat_map(|row| &row[column - SEARCH_RADIUS..=column + SEARCH_RADIUS])
          .filter_map(|point| point.gap_width_px.map(|width| width as f64))
          .collect();
        if widths.len() * 10 < rows.len() * (2 * SEARCH_RADIUS + 1) * 7 {
          continue;
        }
        widths.sort_unstable_by(f64::total_cmp);
        candidates.push((interpolated_percentile(&widths, 0.40), column));
      }
      if candidates.len() < 5 {
        return None;
      }
      candidates.sort_by(|left, right| left.0.total_cmp(&right.0));
      let mut centers = std::array::from_fn::<_, 5, _>(|i| candidates[i].1);
      centers.sort_unstable();
      let center = centers[2];

      let (mut widths, mut lower) = (Vec::new(), Vec::new());
      for row in rows {
        let mut local: Vec<_> = row[center - FOCUS_RADIUS..=center + FOCUS_RADIUS]
          .iter()
          .filter_map(|point| point.gap_width_px.map(|width| width as f64 / scale))
          .collect();
        if local.len() <= FOCUS_RADIUS {
          continue;
        }
        local.sort_unstable_by(f64::total_cmp);
        lower.push(interpolated_percentile(&local, 0.25));
        widths.extend(local);
      }
      if lower.len() < 6 {
        return None;
      }
      widths.sort_unstable_by(f64::total_cmp);
      lower.sort_unstable_by(f64::total_cmp);
      Some([
        interpolated_percentile(&widths, 0.10),
        interpolated_percentile(&widths, 0.25),
        interpolated_percentile(&widths, 0.50),
        interpolated_percentile(&widths, 0.75),
        interpolated_percentile(&lower, 0.10),
        interpolated_percentile(&lower, 0.50),
      ])
    });
    for i in 0..FOCUSED_GAP_COLUMNS.len() {
      let [mut a, mut b] = profiles.map(|profile| profile.map(|widths| widths[i] as f32));
      if matches!((a, b), (Some(a), Some(b)) if a > b) {
        std::mem::swap(&mut a, &mut b);
      }
      values.extend([a, b]);
    }
    values
  }
}

fn keep_column(name: &str) -> bool {
  !(name.starts_with("upper_kl_tibial_relief_")
    && (!name.contains("stride3_") || name.ends_with("_tight_negative_mean"))
    || name.starts_with("tibial_ridge_")
      && (name.ends_with("_median_rise_px") || name.ends_with("_max_profile_step_px"))
    || name.starts_with("nearest_gap_")
      && (name.ends_with("_observed_fraction") || name.ends_with("_11px_largest_patch_fraction"))
    || name.starts_with("gap_sweep_") && name.ends_with("_connected_area_low"))
}
