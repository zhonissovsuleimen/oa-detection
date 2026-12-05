use crate::{
  Slice,
  consts::{BRIGHT_MASK_PIXEL, MASK_WIDTH, SLICES_PER_KNEE},
};
use std::ops::Range;

pub const COMPARTMENTS: [(&str, f64, f64); 2] = [("first", 0.15, 0.46), ("last", 0.54, 0.85)];
const JOINT_WINDOW_RADIUS: usize = 20;
pub const JOINT_WINDOW_COLUMNS: usize = 2 * JOINT_WINDOW_RADIUS + 1;
pub const SURFACE_COLUMN_STEP: usize = 3;
const SURFACE_SCAN_ROWS: Range<usize> = 116..276;

pub struct SurfacePoint {
  pub gap_width_px: Option<usize>,
  pub tibial_top_row: Option<usize>,
}

impl SurfacePoint {
  pub fn facing_rows(&self) -> Option<(f64, f64)> {
    let bottom = self.tibial_top_row?;
    Some(((bottom - self.gap_width_px?) as f64, bottom as f64))
  }
}

pub struct SurfaceGrid {
  pub rows: Vec<Vec<SurfacePoint>>,
  pub slice_positions: Vec<f64>,
  pub center_column: usize,
}

pub fn surface_slices(slices: &[Slice]) -> impl Iterator<Item = &Slice> {
  const SLICE_MARGIN: usize = 18;
  slices[SLICE_MARGIN..SLICES_PER_KNEE - SLICE_MARGIN]
    .iter()
    .step_by(2)
}

impl SurfaceGrid {
  pub fn new(slices: &[Slice], include_ridge: bool) -> Self {
    let width = MASK_WIDTH as usize;
    let mut rows = Vec::new();
    for slice in surface_slices(slices) {
      let pixels = slice.image.as_raw();
      let mut row = Vec::new();

      for x in (0..width).step_by(SURFACE_COLUMN_STEP) {
        let mut point = SurfacePoint {
          gap_width_px: None,
          tibial_top_row: None,
        };
        if let Some((top, bottom)) = locate_gap(pixels, x, SURFACE_SCAN_ROWS, 56, 253) {
          point.gap_width_px = Some(bottom - top);
          point.tibial_top_row = Some(bottom);
        } else if include_ridge {
          point.tibial_top_row = lower_run(pixels, x);
        }
        row.push(point);
      }
      rows.push(row);
    }
    let mut measured_slices = slices_with_enough_gaps(&rows, 14);
    if measured_slices.len() < 20 {
      measured_slices = slices_with_enough_gaps(&rows, 6);
    }
    let (first, last) = if measured_slices.len() > 12 {
      (
        measured_slices[0],
        measured_slices[measured_slices.len() - 1],
      )
    } else {
      (7, rows.len() - 8)
    };
    let mut slice_positions = Vec::new();
    for index in 0..rows.len() {
      slice_positions.push((index as f64 - first as f64) / (last - first) as f64);
    }

    let mut centers = Vec::new();
    for (row, &position) in rows.iter().zip(&slice_positions) {
      if !(0.15..=0.85).contains(&position) {
        continue;
      }
      let mut widths: Vec<_> = row.iter().filter_map(|point| point.gap_width_px).collect();
      if widths.is_empty() {
        continue;
      }
      widths.sort();
      let cutoff = widths[(widths.len() - 1) * 45 / 100];
      let mut narrow_columns = Vec::new();
      for (column, point) in row.iter().enumerate() {
        if let Some(width) = point.gap_width_px
          && width <= cutoff
        {
          narrow_columns.push(column as f64);
        }
      }
      if let Some(center) = median(&mut narrow_columns) {
        centers.push(center);
      }
    }
    let column_count = width.div_ceil(SURFACE_COLUMN_STEP);
    let center = match median(&mut centers) {
      Some(center) => center as usize,
      None => column_count / 2,
    };
    Self {
      rows,
      slice_positions,
      center_column: center.clamp(24, column_count - 24),
    }
  }

  pub fn joint_columns(&self) -> std::ops::RangeInclusive<usize> {
    self.center_column - JOINT_WINDOW_RADIUS..=self.center_column + JOINT_WINDOW_RADIUS
  }

  pub fn gap_widths_in_band(&self, first: f64, last: f64) -> Vec<Option<usize>> {
    self
      .rows_in_band(first, last)
      .flat_map(|(_, row)| row.iter().map(|point| point.gap_width_px))
      .collect()
  }

  pub fn rows_in_band(
    &self,
    first: f64,
    last: f64,
  ) -> impl Iterator<Item = (usize, &[SurfacePoint])> {
    self
      .rows
      .iter()
      .zip(&self.slice_positions)
      .enumerate()
      .filter(move |&(_, (_, &position))| (first..=last).contains(&position))
      .map(|(index, (row, _))| (index, &row[self.joint_columns()]))
  }
}

fn slices_with_enough_gaps(rows: &[Vec<SurfacePoint>], minimum_gaps: usize) -> Vec<usize> {
  let mut slices = Vec::new();
  for (index, row) in rows.iter().enumerate() {
    let gap_count = row
      .iter()
      .filter(|point| point.gap_width_px.is_some())
      .count();
    if gap_count >= minimum_gaps {
      slices.push(index);
    }
  }
  slices
}

pub fn locate_gap(
  pixels: &[u8],
  column: usize,
  rows: Range<usize>,
  max_width: usize,
  max_midpoint: usize,
) -> Option<(usize, usize)> {
  let bright = |row| pixels[row * MASK_WIDTH as usize + column] >= BRIGHT_MASK_PIXEL;
  let mut previous = None;
  let mut best = None;
  let mut best_score = usize::MAX;
  let mut y = rows.start;
  while y < rows.end {
    if !bright(y) {
      y += 1;
      continue;
    }
    let start = y;
    while y < rows.end && bright(y) {
      y += 1;
    }
    let length = y - start;
    if let Some((left_end, left_length)) = previous {
      let width = start - left_end;
      let twice_middle = left_end + start;
      if left_length >= 9
        && length >= 9
        && (1..=max_width).contains(&width)
        && (316..=2 * max_midpoint).contains(&twice_middle)
      {
        let score = 5 * twice_middle.abs_diff(410) + 2 * width;
        if score < best_score {
          best_score = score;
          best = Some((left_end, start));
        }
      }
    }
    previous = Some((y, length));
  }
  best
}

pub fn patch_extent<T: Copy + PartialOrd>(
  widths: &[Option<T>],
  columns: usize,
  threshold: T,
) -> (usize, usize) {
  let mut narrow: Vec<_> = widths
    .iter()
    .map(|width| width.is_some_and(|w| w <= threshold))
    .collect();
  let mut stack = Vec::new();
  let (mut max_size, mut max_span) = (0, 0);
  let rows = widths.len() / columns;
  for i in 0..widths.len() {
    if !narrow[i] {
      continue;
    }
    narrow[i] = false;
    stack.push(i);
    let (mut first, mut last, mut size) = (i / columns, i / columns, 0);
    while let Some(j) = stack.pop() {
      let (z, x) = (j / columns, j % columns);
      first = first.min(z);
      last = last.max(z);
      size += 1;
      for (dy, dx) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
        let Some(nz) = z.checked_add_signed(dy).filter(|&row| row < rows) else {
          continue;
        };
        let Some(nx) = x.checked_add_signed(dx).filter(|&column| column < columns) else {
          continue;
        };
        let neighbor = nz * columns + nx;
        if narrow[neighbor] {
          narrow[neighbor] = false;
          stack.push(neighbor);
        }
      }
    }
    max_size = max_size.max(size);
    max_span = max_span.max(last - first + 1);
  }
  (max_size, max_span)
}

fn lower_run(pixels: &[u8], column: usize) -> Option<usize> {
  let rows = SURFACE_SCAN_ROWS;
  let bright = |row| pixels[row * MASK_WIDTH as usize + column] >= BRIGHT_MASK_PIXEL;
  let mut best = None;
  let mut best_score = usize::MAX;
  let mut y = rows.start;
  while y < rows.end {
    if !bright(y) {
      y += 1;
      continue;
    }
    let start = y;
    while y < rows.end && bright(y) {
      y += 1;
    }
    if (167..=246).contains(&start) && y - start >= 24 && y >= 247 {
      let score = 100 * start.abs_diff(205) + 8 * start;
      if score < best_score {
        best_score = score;
        best = Some(start);
      }
    }
  }
  best
}

pub fn median(values: &mut [f64]) -> Option<f64> {
  if values.is_empty() {
    return None;
  }
  values.sort_by(|left, right| left.total_cmp(right));
  let lower_middle = (values.len() - 1) / 2;
  let upper_middle = values.len() / 2;
  Some((values[lower_middle] + values[upper_middle]) * 0.5)
}

pub fn interpolated_percentile(sorted: &[f64], fraction: f64) -> f64 {
  let position = (sorted.len() - 1) as f64 * fraction;
  let lower = sorted[position.floor() as usize];
  let upper = sorted[position.ceil() as usize];
  lower + (upper - lower) * position.fract()
}
