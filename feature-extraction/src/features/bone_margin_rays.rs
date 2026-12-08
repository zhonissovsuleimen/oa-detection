use super::shared::surface_grid::interpolated_percentile;
use crate::{
  FeatureSet, Slice,
  consts::{BRIGHT_MASK_PIXEL, MASK_HEIGHT, MASK_WIDTH},
};

pub struct PooledBoneMargins;
pub struct BoneMarginDetail;
pub struct BoneMarginProfile;

const WIDTH: usize = MASK_WIDTH as usize / 2;
const ANGLES: usize = 32;
const VIEWS: usize = 8;
const PROFILE_SLICES: usize = 72;
const ARCS: [std::ops::Range<usize>; 3] = [6..13, 13..20, 20..26];
const COMPARTMENTS: [(f64, f64); 2] = [(0.13, 0.44), (0.56, 0.87)];
type Profiles = [[f32; ANGLES]; VIEWS];

const POOLED_COLUMNS: usize = (VIEWS / 2 + 1) * COMPARTMENTS.len();

impl FeatureSet for PooledBoneMargins {
  fn name(&self) -> &str {
    "pooled_bone_margins"
  }

  fn feature_names(&self) -> Vec<String> {
    let mut names = Vec::with_capacity(POOLED_COLUMNS);
    for bone in ["femur", "tibia"] {
      for margin in ["left", "right"] {
        for compartment in ["first", "last"] {
          names.push(format!(
            "margin_{bone}_{margin}_{compartment}_persistent_curvature_p95_mean"
          ));
        }
      }
    }
    for compartment in ["first", "last"] {
      names.push(format!("early_margin_both_{compartment}_curvature_delta"));
    }
    names
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    pooled_ray_features(slices)
  }
}

impl FeatureSet for BoneMarginDetail {
  fn name(&self) -> &str {
    "bone_margin_detail"
  }

  fn feature_names(&self) -> Vec<String> {
    ["first", "last"]
      .into_iter()
      .flat_map(|band| {
        ["sharpness", "depth_difference", "curvature_spread"]
          .map(|measure| format!("rim_{band}_{measure}"))
      })
      .collect()
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    let frames = margin_frames(slices);
    let mut eligible =
      (0..frames.len()).filter(|&z| frames[z][0][15].is_finite() && frames[z][4][15].is_finite());
    let Some(start) = eligible.next() else {
      return vec![None; 6];
    };
    let extent = eligible.next_back().unwrap_or(start).max(start + 1) - start;
    let mut values = Vec::with_capacity(6);
    for (first, last) in COMPARTMENTS {
      let first = (start + (extent as f64 * first) as usize).max(2);
      let last = (start + (extent as f64 * last) as usize).min(frames.len() - 3);
      let mut tips = [None; VIEWS];
      let mut spreads = [None; VIEWS];
      for view in 0..VIEWS {
        let radius = |z: usize, a: usize| f64::from(frames[z][view][a]);
        let mut widths: Vec<_> = (0..frames.len())
          .map(|z| radius(z, 12))
          .filter(|width| width.is_finite())
          .collect();
        if widths.len() < 8 {
          continue;
        }
        widths.sort_unstable_by(f64::total_cmp);
        let scale = interpolated_percentile(&widths, 0.50).max(20.0);
        let bend = |z, a, step| radius(z, a) - (radius(z, a - step) + radius(z, a + step)) / 2.0;
        // Subtract the wider bend at the corresponding quadratic scale to isolate a sharp tip.
        let sharpness = |z, a| bend(z, a, 2) - 0.16 * bend(z, a, 5);
        let mut tip_samples = Vec::new();
        let mut direction_samples = Vec::new();
        for z in first..=last {
          for a in 6..26 {
            let tip = [sharpness(z - 1, a), sharpness(z, a), sharpness(z + 1, a)];
            if tip.iter().all(|value| value.is_finite()) {
              tip_samples.push(tip[0].min(tip[1]).min(tip[2]) / scale);
            }
            let slice_bend = radius(z, a) - (radius(z - 2, a) + radius(z + 2, a)) / 2.0;
            let directional_difference = slice_bend - bend(z, a, 4);
            if directional_difference.is_finite() {
              direction_samples.push(directional_difference / scale);
            }
          }
        }
        if tip_samples.len() >= 20 {
          tip_samples.sort_unstable_by(f64::total_cmp);
          tips[view] = Some(interpolated_percentile(&tip_samples, 0.90));
        }
        if direction_samples.len() >= 20 {
          direction_samples.sort_unstable_by(f64::total_cmp);
          spreads[view] = Some(
            interpolated_percentile(&direction_samples, 0.85)
              - interpolated_percentile(&direction_samples, 0.15),
          );
        }
      }
      values.extend([
        mean(tips.into_iter().flatten()),
        mean(
          tips
            .chunks_exact(2)
            .filter_map(|pair| Some(pair[0]? - pair[1]?)),
        ),
        mean(spreads.into_iter().flatten()),
      ]);
    }
    values
  }
}

impl FeatureSet for BoneMarginProfile {
  fn name(&self) -> &str {
    "bone_margin_profile"
  }

  fn feature_names(&self) -> Vec<String> {
    ["first", "last"]
      .into_iter()
      .flat_map(|band| {
        ["deep_curve", "local_slope_spread", "central_bulge"]
          .map(|measure| format!("rim_profile_{band}_{measure}"))
      })
      .collect()
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    let frames = margin_frames(slices);
    let mut eligible =
      (0..frames.len()).filter(|&z| frames[z][0][15].is_finite() && frames[z][4][15].is_finite());
    let Some(start) = eligible.next() else {
      return vec![None; 6];
    };
    let extent = eligible.next_back().unwrap_or(start).max(start + 1) - start;
    let mut values = Vec::with_capacity(6);
    for (first, last) in COMPARTMENTS {
      let first = start + (extent as f64 * first) as usize;
      let last = start + (extent as f64 * last) as usize;
      let mut curves = Vec::new();
      let (mut widest_slopes, mut largest_bulge): (Option<f64>, Option<f64>) = (None, None);
      for shallow in (0..VIEWS).step_by(2) {
        let deep = shallow + 1;
        let mut widths: Vec<_> = frames
          .iter()
          .map(|frame| f64::from(frame[deep][12]))
          .filter(|width| width.is_finite())
          .collect();
        if widths.len() < 8 {
          continue;
        }
        widths.sort_unstable_by(f64::total_cmp);
        let scale = interpolated_percentile(&widths, 0.50).max(20.0);
        let (mut curve, mut bulge, mut slope_spread) = (Vec::new(), Vec::new(), Vec::new());
        for frame in &frames[first..=last] {
          let difference =
            |angle: usize| f64::from(frame[shallow][angle] - frame[deep][angle]) / scale;
          let sector_means = [5..12, 12..20, 20..27].map(|angles| {
            let (sum, count) = angles
              .map(difference)
              .filter(|v| v.is_finite())
              .fold((0.0, 0), |(sum, count), v| (sum + v, count + 1));
            (count >= 4).then(|| sum / f64::from(count))
          });
          let [Some(low), Some(center), Some(high)] = sector_means else {
            continue;
          };
          bulge.push(center - (low + high) / 2.0);
          let mut slopes: Vec<_> = (5..27)
            .filter(|&angle| difference(angle).is_finite())
            .map(|angle| difference(angle + 2) - difference(angle - 2))
            .filter(|slope| slope.is_finite())
            .collect();
          if slopes.len() >= 12 {
            slopes.sort_unstable_by(f64::total_cmp);
            slope_spread.push(
              interpolated_percentile(&slopes, 0.85) - interpolated_percentile(&slopes, 0.15),
            );
          }
          let radius = |angle: usize| f64::from(frame[deep][angle]);
          let bend = (radius(16) - (radius(8) + radius(24)) / 2.0) / scale;
          if bend.is_finite() {
            curve.push(bend);
          }
        }
        if curve.len() >= 4 {
          curve.sort_unstable_by(f64::total_cmp);
          curves.push(interpolated_percentile(&curve, 0.50));
        }
        if slope_spread.len() >= 4 {
          slope_spread.sort_unstable_by(f64::total_cmp);
          let spread = interpolated_percentile(&slope_spread, 0.50);
          widest_slopes = Some(widest_slopes.map_or(spread, |previous| previous.max(spread)));
        }
        if bulge.len() >= 4 {
          bulge.sort_unstable_by(f64::total_cmp);
          let peak = interpolated_percentile(&bulge, 0.80);
          largest_bulge = Some(largest_bulge.map_or(peak, |previous| previous.max(peak)));
        }
      }
      values.extend([
        mean(curves.into_iter()),
        widest_slopes.map(|v| v as f32),
        largest_bulge.map(|v| v as f32),
      ]);
    }
    values
  }
}

fn mean(values: impl Iterator<Item = f64>) -> Option<f32> {
  let (total, count) = values.fold((0.0, 0), |(total, count), v| (total + v, count + 1));
  (count > 0).then(|| (total / f64::from(count)) as f32)
}

fn margin_frames(slices: &[Slice]) -> [Profiles; PROFILE_SLICES] {
  let mut frames = [[[f32::NAN; ANGLES]; VIEWS]; PROFILE_SLICES];
  let directions = std::array::from_fn(|index| {
    let angle = (3.0 * index as f64 - 36.0) * 0.0174532925199433;
    (angle.cos(), angle.sin())
  });
  for slice in slices {
    if !(11..=153).contains(&slice.number)
      || slice.number % 2 == 0
      || slice.image.dimensions() != (MASK_WIDTH, MASK_HEIGHT)
    {
      continue;
    }
    let index = (slice.number as usize - 11) / 2;
    frames[index] = radial_profiles(slice, &directions);
  }
  frames
}

fn pooled_ray_features(slices: &[Slice]) -> Vec<Option<f32>> {
  let frames = margin_frames(slices);
  let eligible: Vec<_> = (0..frames.len())
    .filter(|&z| frames[z][0][15].is_finite() && frames[z][4][15].is_finite())
    .collect();
  let Some((&start, &end)) = eligible.first().zip(eligible.last()) else {
    return vec![None; POOLED_COLUMNS];
  };
  let extent = end.max(start + 1) - start;
  let mut values = Vec::with_capacity(POOLED_COLUMNS);
  let mut pooled_tails = [[[None; ARCS.len()]; COMPARTMENTS.len()]; VIEWS];
  for view in 0..VIEWS {
    let mut radii: Vec<_> = eligible
      .iter()
      .map(|&z| frames[z][view][12])
      .filter(|r| r.is_finite())
      .collect();
    let scale = if radii.len() >= 8 {
      let mid = radii.len() / 2;
      (*radii.select_nth_unstable_by(mid, f32::total_cmp).1).max(20.0)
    } else {
      40.0
    };
    for (band, (first, last)) in COMPARTMENTS.into_iter().enumerate() {
      let first = start + (extent as f64 * first) as usize;
      let last = start + (extent as f64 * last) as usize;
      for (arc_index, arc) in ARCS.into_iter().enumerate() {
        let mut samples = Vec::new();
        for z in first..=last {
          let profile = &frames[z][view];
          for angle in arc.clone() {
            let radius = profile[angle];
            if !radius.is_finite() {
              continue;
            }
            let curvature = |r: &[f32; ANGLES]| r[angle] - (r[angle - 4] + r[angle + 4]) / 2.0;
            let bend = curvature(profile);
            if bend.is_finite() {
              // Keep outward curvature that persists in both neighboring slices.
              if z >= 2 && z + 2 < frames.len() {
                let before = curvature(&frames[z - 1][view]);
                let after = curvature(&frames[z + 1][view]);
                if before.is_finite() && after.is_finite() {
                  samples.push(bend.min(before).min(after));
                }
              }
            }
          }
        }
        if samples.len() >= 10 {
          let rank = ((samples.len() - 1) as f32 * 0.95) as usize;
          let tail = *samples.select_nth_unstable_by(rank, f32::total_cmp).1;
          pooled_tails[view][band][arc_index] = Some(f64::from(tail / scale));
        }
      }
      // The ray profiles interleave shallow and deep origins.
      if view % 2 == 1 {
        let (sum, count) = pooled_tails[view][band]
          .into_iter()
          .flatten()
          .fold((0.0, 0), |(sum, count), tail| (sum + tail, count + 1));
        values.push((count >= 2).then(|| (sum / f64::from(count)) as f32));
      }
    }
  }
  for band in 0..COMPARTMENTS.len() {
    let mut sum = 0.0;
    let mut count = 0;
    for pair in pooled_tails.chunks_exact(2) {
      for (shallow, deep) in pair[0][band].into_iter().zip(pair[1][band]) {
        if let (Some(shallow), Some(deep)) = (shallow, deep) {
          sum += shallow - deep;
          count += 1;
        }
      }
    }
    values.push((count >= 2).then(|| (sum / f64::from(count)) as f32));
  }
  values
}

struct Component {
  left: usize,
  right: usize,
  top: usize,
  bottom: usize,
  size: usize,
  y_sum: usize,
}

fn radial_profiles(slice: &Slice, directions: &[(f64, f64); ANGLES]) -> Profiles {
  const EMPTY: usize = usize::MAX;
  let pixels = slice.image.as_raw();
  let foreground: Vec<_> = pixels
    .chunks_exact(MASK_WIDTH as usize)
    .step_by(2)
    .flat_map(|row| row.iter().step_by(2).map(|&v| v >= BRIGHT_MASK_PIXEL))
    .collect();
  let mut labels = vec![EMPTY; foreground.len()];
  let mut queue = Vec::new();
  let mut components = Vec::new();
  for start in 0..foreground.len() {
    if !foreground[start] || labels[start] != EMPTY {
      continue;
    }
    let id = components.len();
    labels[start] = id;
    queue.clear();
    queue.push(start);
    let (mut left, mut right, mut top, mut bottom, mut y_sum) = (WIDTH, 0, WIDTH, 0, 0);
    let mut cursor = 0;
    while let Some(&point) = queue.get(cursor) {
      cursor += 1;
      let (x, y) = (point % WIDTH, point / WIDTH);
      left = left.min(x);
      right = right.max(x);
      top = top.min(y);
      bottom = bottom.max(y);
      y_sum += y;
      let neighbors = [
        (x > 0).then(|| point - 1),
        (x + 1 < WIDTH).then_some(point + 1),
        (y > 0).then(|| point - WIDTH),
        (y + 1 < WIDTH).then_some(point + WIDTH),
      ];
      for neighbor in neighbors.into_iter().flatten() {
        if labels[neighbor] == EMPTY && foreground[neighbor] {
          labels[neighbor] = id;
          queue.push(neighbor);
        }
      }
    }
    components.push(Component {
      left,
      right,
      top,
      bottom,
      size: queue.len(),
      y_sum,
    });
  }

  // Select the vertically opposed bones whose horizontal extents overlap.
  let mut pair = None;
  let mut best_score = 0.0;
  for (i, upper) in components.iter().enumerate() {
    if upper.size < 250 || !(62..=150).contains(&upper.bottom) {
      continue;
    }
    for (j, lower) in components.iter().enumerate() {
      if lower.size < 250 || !(60..=152).contains(&lower.top) {
        continue;
      }
      let separation =
        lower.y_sum as f32 / lower.size as f32 - upper.y_sum as f32 / upper.size as f32;
      let overlap = upper
        .right
        .min(lower.right)
        .saturating_sub(upper.left.max(lower.left));
      if separation < 18.0 || overlap < 18 {
        continue;
      }
      let score = overlap as f32 * (upper.size as f32 * lower.size as f32).sqrt()
        / (1.0 + 0.029 * upper.bottom.abs_diff(lower.top) as f32);
      if score > best_score {
        best_score = score;
        pair = Some([i, j]);
      }
    }
  }

  let mut profiles = [[f32::NAN; ANGLES]; VIEWS];
  let Some(pair) = pair else {
    return profiles;
  };
  for (bone, (&id, toward_joint)) in pair.iter().zip([1_isize, -1]).enumerate() {
    let bone_bounds = &components[id];
    let middle = (bone_bounds.left + bone_bounds.right) / 2;
    let span = bone_bounds.right - bone_bounds.left;
    let mut surface = Vec::new();
    for x in middle - span / 4..=middle + span / 4 {
      let range = bone_bounds.top..=bone_bounds.bottom;
      let belongs = |&y: &usize| labels[y * WIDTH + x] == id;
      let y = if toward_joint > 0 {
        range.rev().find(belongs)
      } else {
        range.into_iter().find(belongs)
      };
      surface.extend(y);
    }
    if surface.len() < 10 {
      continue;
    }
    let mid = surface.len() / 2;
    let surface_y = *surface.select_nth_unstable(mid).1;
    for (origin, fraction) in [0.16_f32, 0.26].into_iter().enumerate() {
      let depth = ((fraction * span as f32) as isize).clamp(9, 29);
      let Some(y) = surface_y
        .checked_add_signed(-toward_joint * depth)
        .filter(|&y| y < WIDTH)
      else {
        continue;
      };
      let row = &labels[y * WIDTH..(y + 1) * WIDTH];
      let left = (bone_bounds.left..=middle).rev().find(|&x| row[x] == id);
      let right = (middle..=bone_bounds.right).find(|&x| row[x] == id);
      let Some(x) = left
        .into_iter()
        .chain(right)
        .min_by_key(|&x| x.abs_diff(middle))
      else {
        continue;
      };
      let left = (0..x)
        .rev()
        .take_while(|&p| row[p] == id)
        .last()
        .unwrap_or(x);
      let right = (x + 1..WIDTH)
        .take_while(|&p| row[p] == id)
        .last()
        .unwrap_or(x);
      if right - left < 20 {
        continue;
      }
      let x = ((left + right) / 2) as f64;
      for (side, horizontal) in [-1.0, 1.0].into_iter().enumerate() {
        let profile = &mut profiles[(2 * bone + side) * 2 + origin];
        for (radius, &(cosine, sine)) in profile.iter_mut().zip(directions) {
          let (dx, dy) = (horizontal * cosine, toward_joint as f64 * sine);
          let (mut outside, mut last) = (0, 0.0);
          for step in 1..=2 * WIDTH {
            let distance = step as f64 * 0.5;
            let xx = (x + distance * dx).round() as isize;
            let yy = (y as f64 + distance * dy).round() as isize;
            if !(0..WIDTH as isize).contains(&xx) || !(0..WIDTH as isize).contains(&yy) {
              break;
            }
            if labels[yy as usize * WIDTH + xx as usize] == id {
              last = distance;
              outside = 0;
            } else {
              outside += 1;
              if outside == 3 {
                break;
              }
            }
          }
          if last > 3.0 {
            *radius = last as f32;
          }
        }
      }
    }
  }
  profiles
}
