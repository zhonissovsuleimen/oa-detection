use super::shared::{
  band_range, interpolate,
  surface_grid::{interpolated_percentile, median},
};
use crate::{
  FeatureSet, Slice,
  consts::{BRIGHT_MASK_PIXEL, MASK_HEIGHT, MASK_WIDTH},
};

pub struct CoronalBoneShape;

const PLANES: usize = 37;
const DEPTHS: usize = 26;
const WIDTH_DEPTHS: [usize; 7] = [0, 2, 4, 7, 12, 19, 25];
const WIDTH_BANDS: usize = 6;
const SHAPE_BANDS: usize = 5;
const CHORDS: [(usize, usize); 5] = [(0, 7), (2, 12), (5, 18), (0, 16), (1, 23)];
const BENDS: [(usize, usize, usize); 4] = [(0, 5, 1), (0, 6, 2), (2, 9, 3), (6, 14, 4)];
const PEAK_PERCENTILES: [usize; 4] = [25, 50, 75, 90];
const SIDES: [&str; 2] = ["first", "last"];
type Edges = [[[f64; 2]; DEPTHS]; PLANES];

impl FeatureSet for CoronalBoneShape {
  fn name(&self) -> &str {
    "coronal_bone_shape"
  }

  fn feature_names(&self) -> Vec<String> {
    let mut names = Vec::new();
    for band in 1..=WIDTH_BANDS {
      for depth in WIDTH_DEPTHS {
        names.push(format!(
          "coronal_tibial_width_band{band}_depth{}px",
          3 * (depth + 1)
        ));
      }
    }
    for (first, last) in CHORDS {
      let range = format!("{}_{}px", 3 * (first + 1), 3 * (last + 1));
      for band in 1..=SHAPE_BANDS {
        for side in SIDES {
          names.push(format!(
            "coronal_tibial_bulge_depth_{range}_band{band}_{side}"
          ));
        }
      }
    }
    for (first, last, step) in BENDS {
      for band in 1..=SHAPE_BANDS {
        for side in SIDES {
          names.push(format!(
            "coronal_tibial_bend_{}_{}px_stride{}px_band{band}_{side}",
            3 * (first + 1),
            3 * (last + 2 * step),
            3 * step
          ));
        }
      }
    }
    for (first, last) in CHORDS {
      let range = format!("{}_{}px", 3 * (first + 1), 3 * (last + 1));
      for p in PEAK_PERCENTILES {
        for side in SIDES {
          names.push(format!("coronal_femoral_peak_{range}_p{p}_{side}"));
        }
      }
    }
    names
  }

  fn extract(&self, slices: &[Slice]) -> Vec<Option<f32>> {
    const TIBIAL_COLUMNS: usize =
      WIDTH_BANDS * WIDTH_DEPTHS.len() + 2 * SHAPE_BANDS * (CHORDS.len() + BENDS.len());
    const FEMORAL_COLUMNS: usize = CHORDS.len() * PEAK_PERCENTILES.len() * 2;
    let Some([tibia, femur]) = registered_edges(slices) else {
      return vec![None; TIBIAL_COLUMNS + FEMORAL_COLUMNS];
    };
    let mut values = Vec::new();
    if let Some(mut edges) = tibia {
      for band in 0..WIDTH_BANDS {
        let planes = &edges[band_range(PLANES, WIDTH_BANDS, band)];
        for depth in WIDTH_DEPTHS {
          let width: f64 = planes.iter().map(|p| p[depth][1] - p[depth][0]).sum();
          values.push(Some((width / planes.len() as f64) as f32));
        }
      }
      normalize_margins(&mut edges);
      for (first, last) in CHORDS {
        let depths = edges.map(|plane| [0, 1].map(|side| chord_peak(&plane, side, first, last).1));
        for band in 0..SHAPE_BANDS {
          let planes = &depths[band_range(PLANES, SHAPE_BANDS, band)];
          for side in 0..SIDES.len() {
            let depth: f64 = planes.iter().map(|p| p[side]).sum();
            values.push(Some((depth / planes.len() as f64) as f32));
          }
        }
      }
      for (first, last, step) in BENDS {
        for band in 0..SHAPE_BANDS {
          let planes = &edges[band_range(PLANES, SHAPE_BANDS, band)];
          for side in 0..SIDES.len() {
            let mut bend = 0.0;
            for plane in planes {
              for depth in first..last {
                bend += (plane[depth + 2 * step][side] + plane[depth][side]
                  - 2.0 * plane[depth + step][side])
                  .abs();
              }
            }
            values.push(Some((bend / ((last - first) * planes.len()) as f64) as f32));
          }
        }
      }
    } else {
      values.extend([None; TIBIAL_COLUMNS]);
    }
    if let Some(mut edges) = femur {
      normalize_margins(&mut edges);
      for (first, last) in CHORDS {
        let peaks = [0, 1].map(|side| {
          let mut peaks = edges.map(|plane| chord_peak(&plane, side, first, last).0);
          peaks.sort_unstable_by(f64::total_cmp);
          peaks
        });
        for p in PEAK_PERCENTILES {
          for side in &peaks {
            values.push(Some(interpolated_percentile(side, p as f64 / 100.0) as f32));
          }
        }
      }
    } else {
      values.extend([None; FEMORAL_COLUMNS]);
    }
    values
  }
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
