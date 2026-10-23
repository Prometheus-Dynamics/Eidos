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
#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
use eidos_frame::vector::I16x;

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
    /// The lane kernels' per-column costs and direction sums (`i16`).
    #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
    costs: Vec<i16>,
    #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
    lane_sums: Vec<i16>,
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

/// The largest penalty the lane kernels take: with the costs at most 255,
/// every direction value lies in `[-P2, 255]`, so a pass's sums stay within
/// `i16` (8 directions of at most `P2`) and the sentinels cannot wrap.
#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
pub(crate) const LANE_PENALTY_MAX: i32 = 2048;

/// [`path_step`] on the lanes of `V`, the same values: `out[1..=n]` from
/// `prev` (sentinels at both ends), `delta` = the previous minimum + P2,
/// added into `sums`, returns the minimum.
#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
#[inline(always)]
fn path_step_lanes<V: I16x>(
    costs: &[i16],
    prev: &[i16],
    out: &mut [i16],
    sums: &mut [i16],
    delta: i16,
    p1: i16,
) -> i16 {
    let n = costs.len();
    let (lower, same, upper) = (&prev[..n], &prev[1..n + 1], &prev[2..n + 2]);
    let out = &mut out[1..n + 1];
    let sums = &mut sums[..n];
    // A sentinel `i16::MAX` plus `p1` would wrap: capping it first keeps the
    // sum at `i16::MAX`, where the scalar code's larger value never wins.
    let cap = V::splat(i16::MAX - p1);
    let (p1v, dv) = (V::splat(p1), V::splat(delta));
    let mut lowest = V::splat(i16::MAX);
    let mut d = 0;
    while d + V::LANES <= n {
        let best = V::load(&same[d..])
            .min(V::load(&lower[d..]).min(cap).wrapping_add(p1v))
            .min(V::load(&upper[d..]).min(cap).wrapping_add(p1v))
            .min(dv);
        let value = V::load(&costs[d..]).wrapping_add(best).wrapping_sub(dv);
        value.store(&mut out[d..]);
        lowest = lowest.min(value);
        V::load(&sums[d..])
            .wrapping_add(value)
            .store(&mut sums[d..]);
        d += V::LANES;
    }
    let mut lanes = [i16::MAX; 32];
    lowest.store(&mut lanes);
    let mut minimum = lanes[..V::LANES].iter().fold(i16::MAX, |m, &v| m.min(v));
    for d in d..n {
        let best = same[d]
            .min((lower[d].min(i16::MAX - p1)) + p1)
            .min((upper[d].min(i16::MAX - p1)) + p1)
            .min(delta);
        let value = costs[d] + best - delta;
        out[d] = value;
        minimum = minimum.min(value);
        sums[d] += value;
    }
    minimum
}

#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
impl PathRows {
    /// [`PathRows::row`] on the lanes of `V`: the same values, byte for
    /// byte, under the bounds of [`LANE_PENALTY_MAX`].
    pub(crate) fn row_lanes<V: I16x>(
        &mut self,
        cost: &[u8],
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
        for border in [0, width + 1] {
            for slot in current[border * column..(border + 1) * column].chunks_exact_mut(stride) {
                slot[1..stride - 1].fill(0);
            }
            minima[border * 4..border * 4 + 4].fill(0);
        }
        let (p1, p2) = (p1 as i16, p2 as i16);
        let step: isize = if forward { 1 } else { -1 };
        for i in 0..width {
            let x = if forward { i } else { width - 1 - i };
            let at = x + 1;
            let costs = &cost[x * labels..(x + 1) * labels];
            self.costs.resize(labels, 0);
            for (wide, &c) in self.costs.iter_mut().zip(costs) {
                *wide = i16::from(c);
            }
            self.lane_sums.resize(labels, 0);
            self.lane_sums.fill(0);
            for (k, enabled) in directions.0.into_iter().enumerate() {
                if !enabled {
                    continue;
                }
                let out_start = (at * 4 + k) * stride;
                let minimum = if k == 0 {
                    let from = (at as isize - step) as usize;
                    let prev_start = (from * 4) * stride;
                    let delta = minima[from * 4] + p2;
                    let (prev, out) = two_slots(current, prev_start, out_start, stride);
                    path_step_lanes::<V>(&self.costs, prev, out, &mut self.lane_sums, delta, p1)
                } else {
                    let from = at + k - 2;
                    let prev_start = (from * 4 + k) * stride;
                    let delta = previous_minima[from * 4 + k] + p2;
                    let prev = &previous[prev_start..prev_start + stride];
                    let out = &mut current[out_start..out_start + stride];
                    path_step_lanes::<V>(&self.costs, prev, out, &mut self.lane_sums, delta, p1)
                };
                minima[at * 4 + k] = minimum;
            }
            let s = &mut sums[x * labels..(x + 1) * labels];
            // Within the bounds of `LANE_PENALTY_MAX` the sums never leave
            // `i16`, so the scalar clamp is a no-op and this is the same add.
            for (value, &add) in s.iter_mut().zip(&self.lane_sums) {
                *value += add;
            }
        }
    }
}

/// The semi-global aggregation of a whole cost volume (`height` rows of
/// `width * labels`, labels innermost) into `sums` (same layout, offset
/// form: see the module docs), both passes. The vector kernels when the
/// build has them and the penalties are within [`LANE_PENALTY_MAX`].
#[cfg(test)]
pub(crate) fn aggregate(
    cost: &[u8],
    width: usize,
    height: usize,
    labels: usize,
    paths: SgmPaths,
    p1: i32,
    p2: i32,
    rows: &mut PathRows,
    sums: &mut Vec<i16>,
) {
    aggregate_rows(
        cost,
        width,
        height,
        labels,
        paths,
        p1,
        p2,
        rows,
        sums,
        0,
        2 * height,
    );
}

/// Rows `from..to` of [`aggregate`], so a caller can run the aggregation in
/// steps. Row `r` of the sequence `0..2 * height` is row `r` of the forward
/// pass for `r < height`, and row `r - height` of the backward pass after.
/// Row 0 starts the sums, and the rows must run in order from 0 (the same
/// sums as [`aggregate`]).
pub(crate) fn aggregate_rows(
    cost: &[u8],
    width: usize,
    height: usize,
    labels: usize,
    paths: SgmPaths,
    p1: i32,
    p2: i32,
    rows: &mut PathRows,
    sums: &mut Vec<i16>,
    from: usize,
    to: usize,
) {
    #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
    if (0..=LANE_PENALTY_MAX).contains(&p1) && (0..=LANE_PENALTY_MAX).contains(&p2) {
        return crate::vector::aggregate_rows(
            cost, width, height, labels, paths, p1, p2, rows, sums, from, to,
        );
    }
    aggregate_scalar_rows(
        cost, width, height, labels, paths, p1, p2, rows, sums, from, to,
    );
}

/// The scalar [`aggregate`].
#[cfg(test)]
#[cfg_attr(
    not(any(feature = "simd", feature = "x86", feature = "neon")),
    allow(dead_code)
)]
pub(crate) fn aggregate_scalar<C: Copy + Into<i32>>(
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
    aggregate_scalar_rows(
        cost,
        width,
        height,
        labels,
        paths,
        p1,
        p2,
        rows,
        sums,
        0,
        2 * height,
    );
}

/// The scalar [`aggregate_rows`].
#[cfg_attr(
    any(feature = "simd", feature = "x86", feature = "neon"),
    allow(dead_code)
)]
pub(crate) fn aggregate_scalar_rows<C: Copy + Into<i32>>(
    cost: &[C],
    width: usize,
    height: usize,
    labels: usize,
    paths: SgmPaths,
    p1: i32,
    p2: i32,
    rows: &mut PathRows,
    sums: &mut Vec<i16>,
    from: usize,
    to: usize,
) {
    let row_len = width * labels;
    if from == 0 {
        sums.clear();
        sums.resize(row_len * height, 0);
    }
    let directions = paths.directions();
    for index in from..to {
        let (forward, i) = if index < height {
            (true, index)
        } else {
            (false, index - height)
        };
        if i == 0 {
            rows.begin(width, labels);
        }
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
