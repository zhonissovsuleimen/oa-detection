use super::shared::{
  band_range, interpolate,
  surface_grid::{interpolated_percentile, median},
};
use crate::{
  FeatureSet, Slice,
  consts::{BRIGHT_MASK_PIXEL, MASK_HEIGHT, MASK_WIDTH},
};

pub struct CompactCoronalShape;

const PLANES: usize = 37;
const DEPTHS: usize = 26;
const WIDTH_BANDS: usize = 6;
const SHAPE_BANDS: usize = 5;
const SIDES: [&str; 2] = ["first", "last"];
const COMPACT_COLUMNS: [&str; 10] = [
  "coronal_tibial_bulge_depth_3_24px_band2_first",
  "coronal_tibial_bulge_depth_3_24px_band2_last",
  "coronal_tibial_bend_3_21px_stride3px_band2_first",
  "coronal_tibial_bend_3_21px_stride3px_band2_last",
  "coronal_femoral_peak_3_24px_p90_first",
  "coronal_femoral_peak_3_24px_p90_last",
  "coronal_tibial_width_band2_depth_mean",
  "coronal_tibial_width_band5_depth_mean",
  "tibial_taper_first",
  "tibial_taper_last",
];
type Edges = [[[f64; 2]; DEPTHS]; PLANES];

impl FeatureSet for CompactCoronalShape {
  fn name(&self) -> &str {
    "compact_coronal_shape"
  }

  fn feature_names(&self) -> Vec<String> {
    COMPACT_COLUMNS
      .iter()
      .map(|name| name.to_string())
      .collect()
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    let mut values = vec![None; COMPACT_COLUMNS.len()];
    let Some([tibia, femur]) = registered_edges(slices) else {
      return values;
    };
    let (chord_start, chord_end) = (0, 7);
    if let Some(mut edges) = tibia {
      for (i, band) in [1, 4].into_iter().enumerate() {
        let mut widths: Vec<_> = edges[band_range(PLANES, WIDTH_BANDS, band)]
          .iter()
          .map(|plane| plane.iter().map(|[left, right]| right - left).sum::<f64>() / DEPTHS as f64)
          .collect();
        widths.sort_unstable_by(f64::total_cmp);
        values[6 + i] = Some(interpolated_percentile(&widths, 0.5) as f32);
      }
      let flare = std::array::from_fn::<_, WIDTH_BANDS, _>(|band| {
        let mut offsets: Vec<_> = edges[band_range(PLANES, WIDTH_BANDS, band)]
          .iter()
          .map(|plane| {
            let mean_edge = |range: std::ops::Range<usize>| {
              let n = range.len() as f64;
              plane[range].iter().fold([0.0; 2], |sum, &[left, right]| {
                [sum[0] + left / n, sum[1] + right / n]
              })
            };
            let [near_left, near_right] = mean_edge(0..4);
            let [mid_left, mid_right] = mean_edge(6..10);
            let [deep_left, deep_right] = mean_edge(13..19);
            let width = (deep_right - deep_left).max(8.0);
            // Extrapolate the mid-to-deep slope toward the joint, then measure the excess.
            let left = (mid_left - (deep_left - mid_left) * 0.75 - near_left) / width;
            let right = (near_right - (mid_right - (deep_right - mid_right) * 0.75)) / width;
            left + right
          })
          .collect();
        offsets.sort_unstable_by(f64::total_cmp);
        interpolated_percentile(&offsets, 0.90) as f32
      });
      for (i, half) in flare.chunks_exact(WIDTH_BANDS / 2).enumerate() {
        values[8 + i] =
          Some((half.iter().map(|&v| f64::from(v)).sum::<f64>() / half.len() as f64) as f32);
      }
      normalize_margins(&mut edges);
      let planes = &edges[band_range(PLANES, SHAPE_BANDS, 1)];
      let (bend_start, bend_end, step) = (0, 5, 1);
      for side in 0..SIDES.len() {
        let depth: f64 = planes
          .iter()
          .map(|plane| chord_peak(plane, side, chord_start, chord_end).1)
          .sum();
        values[side] = Some((depth / planes.len() as f64) as f32);
        values[2 + side] = Some(mean_bend(planes, bend_start, bend_end, step, side) as f32);
      }
    }
    if let Some(mut edges) = femur {
      normalize_margins(&mut edges);
      for side in 0..SIDES.len() {
        let mut peaks = edges.map(|plane| chord_peak(&plane, side, chord_start, chord_end).0);
        peaks.sort_unstable_by(f64::total_cmp);
        values[4 + side] = Some(interpolated_percentile(&peaks, 0.9) as f32);
      }
    }
    values
  }
}

fn mean_bend(
  planes: &[[[f64; 2]; DEPTHS]],
  first: usize,
  last: usize,
  step: usize,
  side: usize,
) -> f64 {
  let mut bend = 0.0;
  for plane in planes {
    for depth in first..last {
      bend += (plane[depth + 2 * step][side] + plane[depth][side]
        - 2.0 * plane[depth + step][side])
        .abs();
    }
  }
  bend / ((last - first) * planes.len()) as f64
}

fn normalize_margins(edges: &mut Edges) {
  let mut widths = Vec::new();
  let mut centers = Vec::new();
  for plane in edges.iter() {
    for &[left, right] in &plane[8..] {
      widths.push(right - left);
      centers.push((left + right) / 2.0);
    }
  }
  let scale = median(&mut widths).unwrap().max(5.0);
  let center = median(&mut centers).unwrap();
  for point in edges.iter_mut().flatten().flatten() {
    *point = (*point - center) / scale;
  }
}

// Retain the shallower depth when two offsets agree to floating-point precision.
fn chord_peak(plane: &[[f64; 2]; DEPTHS], side: usize, a: usize, b: usize) -> (f64, f64) {
  let sign = if side == 0 { -1. } else { 1. };
  let (mut peak, mut depth) = (0., 0.);
  for d in a..=b {
    let t = (d - a) as f64 / (b - a) as f64;
    let chord = (1. - t) * plane[a][side] + t * plane[b][side];
    let rise = (plane[d][side] - chord) * sign;
    if rise > peak + 1e-12 {
      peak = rise;
      depth = t;
    }
  }
  (peak, depth)
}

#[derive(Default, Clone, Copy)]
struct Section {
  count: usize,
  bounds: Option<(usize, usize)>,
}

// Two disconnected condyles can define the two outer margins. Three sampled slices form a run.
fn section(foreground: impl Iterator<Item = bool>) -> Section {
  let mut result = Section::default();
  let mut run = 0;
  for (i, on) in foreground.enumerate() {
    if on {
      result.count += 1;
      run += 1;
      if run >= 3 {
        result.bounds.get_or_insert((i + 1 - run, i + 1)).1 = i + 1;
      }
    } else {
      run = 0;
    }
  }
  result
}

fn registered_edges(slices: &[Slice]) -> Option<[Option<Edges>; 2]> {
  let frames: Vec<_> = slices.iter().skip(2).take(157).step_by(2).collect();
  if frames.len() < 10
    || frames
      .iter()
      .any(|f| f.image.dimensions() != (MASK_WIDTH, MASK_HEIGHT))
  {
    return None;
  }
  // Reconstruct coronal planes at three-pixel intervals along the sagittal image's horizontal axis.
  let planes: Vec<Vec<Section>> = (40..350)
    .step_by(3)
    .map(|x| {
      (76..328)
        .map(|y| {
          let idx = y * MASK_WIDTH as usize + x;
          section(
            frames
              .iter()
              .map(|frame| frame.image.as_raw()[idx] >= BRIGHT_MASK_PIXEL),
          )
        })
        .collect()
    })
    .collect();
  let mut anchors = Vec::new();
  for (i, plane) in planes.iter().enumerate() {
    let smooth = |y: usize| {
      0.2 * plane[y - 1].count as f64
        + 0.6 * plane[y].count as f64
        + 0.2 * plane[y + 1].count as f64
    };
    let cost = |y: usize| {
      smooth(y) - 0.6 * smooth(y - 22).min(smooth(y + 22)) + 0.075 * y.abs_diff(129) as f64
    };
    let waist = (92..=162).min_by(|&a, &b| cost(a).total_cmp(&cost(b)))?;
    if plane[waist - 22].count > 12 && plane[waist + 22].count > 12 {
      anchors.push((i as f64, waist as f64));
    }
  }
  if anchors.is_empty() {
    return None;
  }
  let n = planes.len();
  let (first, last) = if anchors.len() >= 10 {
    (anchors[0].0, anchors.last()?.0)
  } else {
    (16., (n - 16) as f64)
  };
  let waist: Vec<_> = (0..n)
    .map(|i| interpolate(&anchors, i as f64).round_ties_even())
    .collect();
  let center: Vec<_> = (0..n)
    .map(|i| median(&mut waist[i.saturating_sub(2)..(i + 3).min(n)].to_vec()).unwrap() as usize)
    .collect();
  let extract_bone = |tibia: bool| {
    let mut edges = [[[0.; 2]; DEPTHS]; PLANES];
    for depth in 0..DEPTHS {
      let offset = 3 * (depth + 1);
      let (mut left, mut right) = (Vec::new(), Vec::new());
      for (i, plane) in planes.iter().enumerate() {
        let row = if tibia {
          center[i] + offset
        } else {
          center[i] - offset
        };
        if let Some((a, b)) = plane[row].bounds.filter(|&(a, b)| b - a >= 8) {
          left.push((i as f64, a as f64));
          right.push((i as f64, b as f64));
        }
      }
      if left.is_empty() {
        return None;
      }
      for (x, depths) in edges.iter_mut().enumerate() {
        let pos = first + (0.06 + (0.94 - 0.06) * x as f64 / (PLANES - 1) as f64) * (last - first);
        depths[depth] = [interpolate(&left, pos), interpolate(&right, pos)];
      }
    }
    Some(edges)
  };
  Some([extract_bone(true), extract_bone(false)])
}
