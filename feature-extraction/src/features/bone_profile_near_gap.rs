use super::shared::surface_grid::{locate_gap, median};
use crate::consts::MASK_WIDTH;

pub(super) const BANDS: usize = 6;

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
