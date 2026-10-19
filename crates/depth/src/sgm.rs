//! Semi-global aggregation (Hirschmuller's SGM) over a cost volume, the one
//! dynamic-programming kernel both the plane sweep and the rectified SGBM
//! run.
//!
//! Along each path direction `r` every pixel `p` and label `d` (a disparity
//! or a depth plane) gets
//!
//! ```text
//! L_r(p, d) = C(p, d) + min(L_r(p - r, d),
//!                           L_r(p - r, d - 1) + P1,
//!                           L_r(p - r, d + 1) + P1,
//!                           min_k L_r(p - r, k) + P2) - min_k L_r(p - r, k) - P2
//! ```
//!
//! which is the paper's recurrence minus `P2`, as OpenCV's `StereoSGBM`
//! keeps it: the values stay below the largest `C`, so they fit `i16`, and
//! a path entering the image starts at `C - P2`. The aggregated cost `S` is
//! the sum over the paths, saturated to `i16` after each group of four
//! directions as OpenCV does; adding `paths * P2` gives the paper's sum.
//!
//! The rows are swept like OpenCV's `computeDisparitySGBM`: a pass visits
//! rows in order and, in each row, the columns in order, and computes up to
//! four directions at once (from the previous column of the row and from
//! the previous row's columns `x - 1`, `x` and `x + 1`). The forward pass
//! (top to bottom, left to right) covers left, up-left, up and up-right; the
//! backward pass covers right, down-right, down and down-left.

use alloc::vec::Vec;

#[allow(unused_imports)]
use eidos_core::prelude::*;

/// The sentinel beyond the first and last label of a path row.
pub(crate) const MAX_COST: i16 = i16::MAX;

/// Which directions a semi-global aggregation sums.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SgmPaths {
    /// Left, right, up and down.
    Four,
    /// The four axis directions and the four diagonals.
    #[default]
    Eight,
}

impl SgmPaths {
    /// The number of directions summed.
    pub fn count(self) -> i32 {
        match self {
            Self::Four => 4,
            Self::Eight => 8,
        }
    }

    pub(crate) fn directions(self) -> Directions {
        match self {
            Self::Four => Directions::AXES,
            Self::Eight => Directions::ALL,
        }
    }
}

/// The directions a pass computes, relative to its scan order: along the
/// row (from the previous column), and from the previous row's column
/// `x - 1`, `x` and `x + 1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Directions([bool; 4]);

impl Directions {
    pub(crate) const ALL: Self = Self([true; 4]);
    pub(crate) const AXES: Self = Self([true, false, true, false]);
    pub(crate) const ROW: Self = Self([true, false, false, false]);
}

/// The path costs of the current and the previous row, kept between calls.
///
/// Each row holds, per column (and one border column on each side), four
/// directions of `labels + 2` entries: the sentinels [`MAX_COST`] at both
/// ends around the labels.
#[derive(Clone, Debug, Default)]
pub(crate) struct PathRows {
    width: usize,
    labels: usize,
    rows: [Vec<i16>; 2],
    minima: [Vec<i16>; 2],
    sums: Vec<i32>,
    current: usize,
}

impl PathRows {
    /// Starts a pass over rows of `width` columns and `labels` labels: both
    /// rows are a border (zero, with the sentinels).
    pub(crate) fn begin(&mut self, width: usize, labels: usize) {
        self.width = width;
        self.labels = labels;
        let stride = labels + 2;
        let len = (width + 2) * 4 * stride;
        for (row, minima) in self.rows.iter_mut().zip(&mut self.minima) {
            row.clear();
            row.resize(len, 0);
            for slot in row.chunks_exact_mut(stride) {
                slot[0] = MAX_COST;
                slot[stride - 1] = MAX_COST;
            }
            minima.clear();
            minima.resize((width + 2) * 4, 0);
        }
        self.sums.clear();
        self.sums.resize(labels, 0);
        self.current = 0;
    }

    /// Makes the current row the previous one.
    pub(crate) fn next_row(&mut self) {
        self.current ^= 1;
    }

    /// One row of a pass: the enabled `directions` of every column in
    /// `cost` (`width * labels`, column-major labels), added to `sums` (the
    /// same layout) with `i16` saturation per column. `forward` scans the
    /// columns left to right.
    pub(crate) fn row<C: Copy + Into<i32>>(
        &mut self,
        cost: &[C],
        sums: &mut [i16],
        forward: bool,
        directions: Directions,
        p1: i32,
        p2: i32,
    ) {
        let (width, labels) = (self.width, self.labels);
        let stride = labels + 2;
        let column = 4 * stride;
        let (current, previous) = if self.current == 0 {
            let [a, b] = &mut self.rows;
            (a, &*b)
        } else {
            let [a, b] = &mut self.rows;
            (b, &*a)
        };
        let (minima, previous_minima) = if self.current == 0 {
            let [a, b] = &mut self.minima;
            (a, &*b)
        } else {
            let [a, b] = &mut self.minima;
            (b, &*a)
        };
        // The border columns of the current row: zero paths.
        for border in [0, width + 1] {
            for slot in current[border * column..(border + 1) * column].chunks_exact_mut(stride) {
                slot[1..stride - 1].fill(0);
            }
            minima[border * 4..border * 4 + 4].fill(0);
        }
        let step: isize = if forward { 1 } else { -1 };
        for i in 0..width {
            let x = if forward { i } else { width - 1 - i };
            let at = x + 1;
            let costs = &cost[x * labels..(x + 1) * labels];
            self.sums.fill(0);
            for (k, enabled) in directions.0.into_iter().enumerate() {
                if !enabled {
                    continue;
                }
                let out_start = (at * 4 + k) * stride;
                let minimum = if k == 0 {
                    // Along the row: the previous column of this row.
                    let from = (at as isize - step) as usize;
                    let prev_start = (from * 4) * stride;
                    let delta = i32::from(minima[from * 4]) + p2;
                    let (prev, out) = two_slots(current, prev_start, out_start, stride);
                    path_step(costs, prev, out, &mut self.sums, delta, p1)
                } else {
                    // From the previous row, columns x - 1, x and x + 1.
                    let from = at + k - 2;
                    let prev_start = (from * 4 + k) * stride;
                    let delta = i32::from(previous_minima[from * 4 + k]) + p2;
                    let prev = &previous[prev_start..prev_start + stride];
                    let out = &mut current[out_start..out_start + stride];
                    path_step(costs, prev, out, &mut self.sums, delta, p1)
                };
                minima[at * 4 + k] = minimum;
            }
            let s = &mut sums[x * labels..(x + 1) * labels];
            for (value, &add) in s.iter_mut().zip(&self.sums) {
                *value = (i32::from(*value) + add).clamp(i32::from(i16::MIN), i32::from(i16::MAX))
                    as i16;
            }
        }
    }
}

/// `buffer[prev..prev + len]` to read and `buffer[out..out + len]` to write,
/// for two distinct slots.
fn two_slots(buffer: &mut [i16], prev: usize, out: usize, len: usize) -> (&[i16], &mut [i16]) {
    if prev < out {
        let (a, b) = buffer.split_at_mut(out);
        (&a[prev..prev + len], &mut b[..len])
    } else {
        let (a, b) = buffer.split_at_mut(prev);
        (&b[..len], &mut a[out..out + len])
    }
}

/// One direction at one pixel: `out[1..=labels]` from `prev` (both with the
/// sentinels at the ends), `delta = min_k prev + P2`; adds each value to
/// `sums` and returns the minimum.
#[inline]
fn path_step<C: Copy + Into<i32>>(
    costs: &[C],
    prev: &[i16],
    out: &mut [i16],
    sums: &mut [i32],
    delta: i32,
    p1: i32,
) -> i16 {
    let n = costs.len();
    // Equal-length slices, so the loop has no bounds checks and vectorizes.
    let (lower, same, upper) = (&prev[..n], &prev[1..n + 1], &prev[2..n + 2]);
    let out = &mut out[1..n + 1];
    let sums = &mut sums[..n];
    let mut minimum = i32::from(MAX_COST);
    for d in 0..n {
        let best = i32::from(same[d])
            .min(i32::from(lower[d]) + p1)
            .min(i32::from(upper[d]) + p1)
            .min(delta);
        let value = costs[d].into() + best - delta;
        out[d] = value as i16;
        minimum = minimum.min(value);
        sums[d] += value;
    }
    minimum as i16
}

/// The semi-global aggregation of a whole cost volume (`height` rows of
/// `width * labels`, labels innermost) into `sums` (same layout, offset
/// form: see the module docs), both passes.
pub(crate) fn aggregate<C: Copy + Into<i32>>(
    cost: &[C],
    width: usize,
    height: usize,
    labels: usize,
    paths: SgmPaths,
    p1: i32,
    p2: i32,
    rows: &mut PathRows,
    sums: &mut Vec<i16>,
) {
    let row_len = width * labels;
    sums.clear();
    sums.resize(row_len * height, 0);
    let directions = paths.directions();
    for forward in [true, false] {
        rows.begin(width, labels);
        for i in 0..height {
            let y = if forward { i } else { height - 1 - i };
            let range = y * row_len..(y + 1) * row_len;
            rows.row(
                &cost[range.clone()],
                &mut sums[range],
                forward,
                directions,
                p1,
                p2,
            );
            rows.next_row();
        }
    }
}
