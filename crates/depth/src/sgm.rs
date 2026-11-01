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

/// The semi-global aggregation of a whole cost volume (`height` rows of
/// `width * labels`, labels innermost) into `sums` (same layout, offset
/// form: see the module docs), both passes. The scalar reference: the banded
/// aggregation with full windows is the same values (see `band_tests`).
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

/// Rows `from..to` of [`aggregate`], scalar (the reference for the banded
/// kernels, which run on the sweep).
#[cfg(test)]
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

/// The label windows of a banded cost volume: pixel `i`'s labels are the
/// absolute labels `base[i] .. base[i] + len[i]`, its costs at
/// `cost[off[i] ..]` in that order (`total` values in all, `stride` the
/// longest window). A label outside a pixel's window reads as [`MAX_COST`]
/// in the recurrence, so the paths between two pixels whose windows differ
/// still meet on absolute labels.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Bands<'a> {
    pub(crate) stride: usize,
    pub(crate) total: usize,
    pub(crate) off: &'a [usize],
    pub(crate) base: &'a [i32],
    pub(crate) len: &'a [u16],
}

/// The state of the banded aggregation (see [`Bands`]): the previous and
/// the current row's path values per column and direction (`stride` each),
/// their minima, and scratch.
#[derive(Clone, Debug, Default)]
pub(crate) struct BandRows {
    width: usize,
    stride: usize,
    rows: [Vec<i16>; 2],
    minima: [Vec<i16>; 2],
    acc: Vec<i32>,
    zeros: Vec<i16>,
    current: usize,
    /// The framed predecessor values of the window being computed (see
    /// [`frame_predecessor`]).
    ext: Vec<i16>,
    /// The lane kernels' scratch: a window's costs, the kernel's output
    /// (framed), and the direction sums.
    #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
    costs: Vec<i16>,
    #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
    outbuf: Vec<i16>,
    #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
    lane_sums: Vec<i16>,
}

impl BandRows {
    pub(crate) fn begin(&mut self, width: usize, stride: usize) {
        self.width = width;
        self.stride = stride;
        let len = (width + 2) * 4 * stride;
        for (row, minima) in self.rows.iter_mut().zip(&mut self.minima) {
            row.clear();
            row.resize(len, 0);
            minima.clear();
            minima.resize((width + 2) * 4, 0);
        }
        self.acc.clear();
        self.acc.resize(stride, 0);
        self.zeros.clear();
        self.zeros.resize(stride, 0);
        self.current = 0;
    }

    /// Makes the row just computed the previous one.
    pub(crate) fn finish_row(&mut self) {
        self.current ^= 1;
    }

    /// One row of the pass: `y`, and `prev_y` the row before it in the pass
    /// (`None` on the first row, whose predecessors are zero paths).
    #[allow(clippy::too_many_arguments)]
    fn row(
        &mut self,
        cost: &[u8],
        bands: &Bands<'_>,
        width: usize,
        y: usize,
        prev_y: Option<usize>,
        sums: &mut [i16],
        forward: bool,
        directions: Directions,
        p1: i32,
        p2: i32,
    ) {
        let stride = self.stride;
        let column = 4 * stride;
        let [first, second] = &mut self.rows;
        let [first_min, second_min] = &mut self.minima;
        let (current, previous, minima, previous_minima) = if self.current == 0 {
            (first, &*second, first_min, &*second_min)
        } else {
            (second, &*first, second_min, &*first_min)
        };
        // Border columns: zero paths.
        for border in [0, width + 1] {
            current[border * column..(border + 1) * column].fill(0);
            minima[border * 4..border * 4 + 4].fill(0);
        }
        let step: isize = if forward { 1 } else { -1 };
        for i in 0..width {
            let x = if forward { i } else { width - 1 - i };
            let at = x + 1;
            let pix = y * width + x;
            let (b0, n) = (bands.base[pix], usize::from(bands.len[pix]));
            if n == 0 {
                // No labels here: the paths start afresh (zero minima).
                for (k, enabled) in directions.0.into_iter().enumerate() {
                    if enabled {
                        minima[at * 4 + k] = 0;
                    }
                }
                continue;
            }
            let o = bands.off[pix];
            let costs = &cost[o..o + n];
            self.acc[..n].fill(0);
            for (k, enabled) in directions.0.into_iter().enumerate() {
                if !enabled {
                    continue;
                }
                let out_start = (at * 4 + k) * stride;
                // Each direction: the predecessor's window framed on this
                // window's labels, then the step.
                let minimum = if k == 0 {
                    // Along the row: the previous column of this row.
                    let from = (at as isize - step) as usize;
                    let delta = i32::from(minima[from * 4]) + p2;
                    if from == 0 || from == width + 1 {
                        frame_predecessor(&mut self.ext, &self.zeros[..n], b0, b0, n);
                    } else {
                        let from_pix = y * width + (from - 1);
                        let pn = usize::from(bands.len[from_pix]);
                        let pb = bands.base[from_pix];
                        let src = &current[from * 4 * stride..from * 4 * stride + pn];
                        frame_predecessor(&mut self.ext, src, pb, b0, n);
                    }
                    path_band_step(
                        costs,
                        &self.ext,
                        &mut current[out_start..out_start + n],
                        &mut self.acc[..n],
                        delta,
                        p1,
                    )
                } else {
                    // From the previous row, columns x - 1, x and x + 1.
                    let from = at + k - 2;
                    if from == 0 || from == width + 1 || prev_y.is_none() {
                        frame_predecessor(&mut self.ext, &self.zeros[..n], b0, b0, n);
                        path_band_step(
                            costs,
                            &self.ext,
                            &mut current[out_start..out_start + n],
                            &mut self.acc[..n],
                            p2,
                            p1,
                        )
                    } else {
                        let from_pix = prev_y.unwrap_or(0) * width + (from - 1);
                        let pn = usize::from(bands.len[from_pix]);
                        let pb = bands.base[from_pix];
                        let delta = i32::from(previous_minima[from * 4 + k]) + p2;
                        let prev_start = (from * 4 + k) * stride;
                        frame_predecessor(
                            &mut self.ext,
                            &previous[prev_start..prev_start + pn],
                            pb,
                            b0,
                            n,
                        );
                        path_band_step(
                            costs,
                            &self.ext,
                            &mut current[out_start..out_start + n],
                            &mut self.acc[..n],
                            delta,
                            p1,
                        )
                    }
                };
                minima[at * 4 + k] = minimum;
            }
            for (value, &add) in sums[o..o + n].iter_mut().zip(&self.acc[..n]) {
                *value = (i32::from(*value) + add).clamp(i32::from(i16::MIN), i32::from(i16::MAX))
                    as i16;
            }
        }
    }
}

/// The predecessor values of a window as the lane kernels read them: `ext[j]`
/// is the value at the absolute label `b0 - 1 + j` (`n + 2` of them), where
/// `src` holds the labels `pb ..` and [`MAX_COST`] outside them.
fn frame_predecessor(ext: &mut Vec<i16>, src: &[i16], pb: i32, b0: i32, n: usize) {
    ext.clear();
    ext.resize(n + 2, MAX_COST);
    // `src[q]` is the label `pb + q`, which `ext[j]` reads at `q = j - shift`:
    // the framed slots are one run, copied whole.
    let shift = pb - b0 + 1;
    let start = shift.max(0);
    let end = (shift + src.len() as i32).min((n + 2) as i32);
    if start < end {
        let (start, end) = (start as usize, end as usize);
        let from = (start as i32 - shift) as usize;
        ext[start..end].copy_from_slice(&src[from..from + end - start]);
    }
}

#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
impl BandRows {
    /// [`BandRows::row`] on the lanes of `V`: the same values, through
    /// [`path_step_lanes`] on each window's framed predecessors. The
    /// penalties are within [`LANE_PENALTY_MAX`].
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn row_lanes<V: I16x>(
        &mut self,
        cost: &[u8],
        bands: &Bands<'_>,
        width: usize,
        y: usize,
        prev_y: Option<usize>,
        sums: &mut [i16],
        forward: bool,
        directions: Directions,
        p1: i32,
        p2: i32,
    ) {
        let stride = self.stride;
        let column = 4 * stride;
        let [first, second] = &mut self.rows;
        let [first_min, second_min] = &mut self.minima;
        let (current, previous, minima, previous_minima) = if self.current == 0 {
            (first, &*second, first_min, &*second_min)
        } else {
            (second, &*first, second_min, &*first_min)
        };
        for border in [0, width + 1] {
            current[border * column..(border + 1) * column].fill(0);
            minima[border * 4..border * 4 + 4].fill(0);
        }
        let p1_lane = p1 as i16;
        let step: isize = if forward { 1 } else { -1 };
        for i in 0..width {
            let x = if forward { i } else { width - 1 - i };
            let at = x + 1;
            let pix = y * width + x;
            let (b0, n) = (bands.base[pix], usize::from(bands.len[pix]));
            if n == 0 {
                for (k, enabled) in directions.0.into_iter().enumerate() {
                    if enabled {
                        minima[at * 4 + k] = 0;
                    }
                }
                continue;
            }
            let o = bands.off[pix];
            self.costs.resize(n, 0);
            for (wide, &c) in self.costs.iter_mut().zip(&cost[o..o + n]) {
                *wide = i16::from(c);
            }
            self.lane_sums.clear();
            self.lane_sums.resize(n, 0);
            self.outbuf.resize(n + 2, 0);
            for (k, enabled) in directions.0.into_iter().enumerate() {
                if !enabled {
                    continue;
                }
                let out_start = (at * 4 + k) * stride;
                // The predecessor's window (`src` holds labels `pb ..`), its
                // delta, and where it sits in `current` or `previous`.
                let minimum = if k == 0 {
                    // Along the row: the previous column of this row.
                    let from = (at as isize - step) as usize;
                    let delta = i32::from(minima[from * 4]) + p2;
                    if from == 0 || from == width + 1 {
                        frame_predecessor(&mut self.ext, &self.zeros[..n], b0, b0, n);
                    } else {
                        let from_pix = y * width + (from - 1);
                        let pn = usize::from(bands.len[from_pix]);
                        let pb = bands.base[from_pix];
                        let src = &current[from * 4 * stride..from * 4 * stride + pn];
                        frame_predecessor(&mut self.ext, src, pb, b0, n);
                    }
                    path_step_lanes::<V>(
                        &self.costs,
                        &self.ext,
                        &mut self.outbuf,
                        &mut self.lane_sums,
                        delta as i16,
                        p1_lane,
                    )
                } else {
                    // From the previous row, columns x - 1, x and x + 1.
                    let from = at + k - 2;
                    if from == 0 || from == width + 1 || prev_y.is_none() {
                        frame_predecessor(&mut self.ext, &self.zeros[..n], b0, b0, n);
                        path_step_lanes::<V>(
                            &self.costs,
                            &self.ext,
                            &mut self.outbuf,
                            &mut self.lane_sums,
                            p2 as i16,
                            p1_lane,
                        )
                    } else {
                        let from_pix = prev_y.unwrap_or(0) * width + (from - 1);
                        let pn = usize::from(bands.len[from_pix]);
                        let pb = bands.base[from_pix];
                        let delta = i32::from(previous_minima[from * 4 + k]) + p2;
                        let prev_start = (from * 4 + k) * stride;
                        frame_predecessor(
                            &mut self.ext,
                            &previous[prev_start..prev_start + pn],
                            pb,
                            b0,
                            n,
                        );
                        path_step_lanes::<V>(
                            &self.costs,
                            &self.ext,
                            &mut self.outbuf,
                            &mut self.lane_sums,
                            delta as i16,
                            p1_lane,
                        )
                    }
                };
                current[out_start..out_start + n].copy_from_slice(&self.outbuf[1..n + 1]);
                minima[at * 4 + k] = minimum;
            }
            for (value, &add) in sums[o..o + n].iter_mut().zip(&self.lane_sums) {
                *value = (i32::from(*value) + i32::from(add))
                    .clamp(i32::from(i16::MIN), i32::from(i16::MAX))
                    as i16;
            }
        }
    }
}

/// One direction at one window: `out[d]` for the absolute label `b + d`,
/// from `ext`, the predecessor's values framed on the window's labels
/// ([`frame_predecessor`]: `ext[d + 1]` is label `b + d`, with [`MAX_COST`]
/// outside the predecessor's window). `delta = min prev + P2`; adds each value
/// to `sums` and returns the minimum.
#[inline]
fn path_band_step(
    costs: &[u8],
    ext: &[i16],
    out: &mut [i16],
    sums: &mut [i32],
    delta: i32,
    p1: i32,
) -> i16 {
    let n = costs.len();
    let (lower, same, upper) = (&ext[..n], &ext[1..n + 1], &ext[2..n + 2]);
    let out = &mut out[..n];
    let sums = &mut sums[..n];
    let mut minimum = i32::from(MAX_COST);
    for d in 0..n {
        let best = i32::from(same[d])
            .min(i32::from(lower[d]) + p1)
            .min(i32::from(upper[d]) + p1)
            .min(delta);
        let value = i32::from(costs[d]) + best - delta;
        out[d] = value as i16;
        minimum = minimum.min(value);
        sums[d] += value;
    }
    minimum as i16
}

/// The semi-global aggregation of a banded cost volume (see [`Bands`]) into
/// `sums` (same layout), rows `from..to` of the two passes as
/// [`aggregate_band_rows_scalar`]. The vector kernels when the build has them and the
/// penalties are within [`LANE_PENALTY_MAX`]; the same values either way.
pub(crate) fn aggregate_band_rows(
    cost: &[u8],
    bands: &Bands<'_>,
    width: usize,
    height: usize,
    paths: SgmPaths,
    p1: i32,
    p2: i32,
    rows: &mut BandRows,
    sums: &mut Vec<i16>,
    from: usize,
    to: usize,
) {
    #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
    if (0..=LANE_PENALTY_MAX).contains(&p1) && (0..=LANE_PENALTY_MAX).contains(&p2) {
        return crate::vector::aggregate_band_rows(
            cost, bands, width, height, paths, p1, p2, rows, sums, from, to,
        );
    }
    aggregate_band_rows_scalar(
        cost, bands, width, height, paths, p1, p2, rows, sums, from, to,
    );
}

/// The scalar [`aggregate_band_rows`] (the same values).
pub(crate) fn aggregate_band_rows_scalar(
    cost: &[u8],
    bands: &Bands<'_>,
    width: usize,
    height: usize,
    paths: SgmPaths,
    p1: i32,
    p2: i32,
    rows: &mut BandRows,
    sums: &mut Vec<i16>,
    from: usize,
    to: usize,
) {
    if from == 0 {
        sums.clear();
        sums.resize(bands.total, 0);
    }
    let directions = paths.directions();
    for index in from..to {
        let (forward, i) = if index < height {
            (true, index)
        } else {
            (false, index - height)
        };
        if i == 0 {
            rows.begin(width, bands.stride);
        }
        let y = if forward { i } else { height - 1 - i };
        let prev_y = match (i, forward) {
            (0, _) => None,
            (_, true) => Some(y - 1),
            (_, false) => Some(y + 1),
        };
        rows.row(
            cost, bands, width, y, prev_y, sums, forward, directions, p1, p2,
        );
        rows.finish_row();
    }
}

#[cfg(test)]
mod band_tests {
    use super::*;

    fn lcg(state: &mut u64) -> u64 {
        *state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        *state >> 33
    }

    #[test]
    fn full_windows_match_the_dense_aggregation() {
        for &(w, h, labels) in &[(7usize, 5usize, 12usize), (16, 9, 48)] {
            for paths in [SgmPaths::Four, SgmPaths::Eight] {
                let mut seed = 7u64;
                let cost: Vec<u8> = (0..w * h * labels)
                    .map(|_| (lcg(&mut seed) % 256) as u8)
                    .collect();
                let mut dense_rows = PathRows::default();
                let mut dense = Vec::new();
                aggregate_scalar(
                    &cost,
                    w,
                    h,
                    labels,
                    paths,
                    12,
                    96,
                    &mut dense_rows,
                    &mut dense,
                );
                let base = vec![0i32; w * h];
                let len = vec![labels as u16; w * h];
                let off: Vec<usize> = (0..w * h).map(|i| i * labels).collect();
                let bands = Bands {
                    stride: labels,
                    total: w * h * labels,
                    off: &off,
                    base: &base,
                    len: &len,
                };
                let mut band_rows = BandRows::default();
                let mut banded = Vec::new();
                aggregate_band_rows(
                    &cost,
                    &bands,
                    w,
                    h,
                    paths,
                    12,
                    96,
                    &mut band_rows,
                    &mut banded,
                    0,
                    2 * h,
                );
                assert_eq!(dense, banded, "w {w} h {h} labels {labels} {paths:?}");
            }
        }
    }

    /// The dispatched banded aggregation (the vector kernels when the build has
    /// them), row by row as the sweep runs it, against the scalar one: the
    /// same sums, byte for byte, over random windows and penalties.
    #[test]
    fn vector_bands_match_the_scalar_bands() {
        crate::accel::conform_all(
            &[
                ("eidos.depth.sgm_aggregate", daedalus_accel::Backend::Neon32),
                ("eidos.depth.sgm_aggregate", daedalus_accel::Backend::Rvv),
                ("eidos.depth.sgm_aggregate", daedalus_accel::Backend::Neon64),
                (
                    "eidos.depth.sgm_aggregate",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.depth.sgm_aggregate",
                    daedalus_accel::Backend::X86Sse2,
                ),
                ("eidos.depth.plane_sweep", daedalus_accel::Backend::Neon32),
                ("eidos.depth.plane_sweep", daedalus_accel::Backend::Rvv),
                ("eidos.depth.plane_sweep", daedalus_accel::Backend::Neon64),
                ("eidos.depth.plane_sweep", daedalus_accel::Backend::X86Avx2),
                ("eidos.depth.plane_sweep", daedalus_accel::Backend::X86Sse2),
            ],
            || {
                let mut seed = 99u64;
                for round in 0..24 {
                    let w = 3 + (lcg(&mut seed) % 30) as usize;
                    let h = 2 + (lcg(&mut seed) % 12) as usize;
                    let labels = 1 + (lcg(&mut seed) % 40) as usize;
                    let paths = if round % 2 == 0 {
                        SgmPaths::Four
                    } else {
                        SgmPaths::Eight
                    };
                    let p1 = (lcg(&mut seed) % 256) as i32;
                    let p2 = (lcg(&mut seed) % 2049) as i32;
                    let full = round % 3 == 0;
                    let mut base = vec![0i32; w * h];
                    let mut len = vec![0u16; w * h];
                    let mut off = vec![0usize; w * h];
                    let mut total = 0;
                    for i in 0..w * h {
                        let b = if full {
                            0
                        } else {
                            (lcg(&mut seed) % labels as u64) as usize
                        };
                        let n = if full {
                            labels
                        } else {
                            (lcg(&mut seed) % (labels - b + 1) as u64) as usize
                        };
                        base[i] = b as i32;
                        len[i] = n as u16;
                        off[i] = total;
                        total += n;
                    }
                    let cost: Vec<u8> = (0..total).map(|_| (lcg(&mut seed) % 256) as u8).collect();
                    let bands = Bands {
                        stride: labels,
                        total,
                        off: &off,
                        base: &base,
                        len: &len,
                    };
                    let (mut scalar_rows, mut lane_rows) =
                        (BandRows::default(), BandRows::default());
                    let (mut scalar, mut lanes) = (Vec::new(), Vec::new());
                    aggregate_band_rows_scalar(
                        &cost,
                        &bands,
                        w,
                        h,
                        paths,
                        p1,
                        p2,
                        &mut scalar_rows,
                        &mut scalar,
                        0,
                        2 * h,
                    );
                    // Two calls, as a sweep steps through the rows.
                    let cut = (lcg(&mut seed) % (2 * h as u64)) as usize;
                    aggregate_band_rows(
                        &cost,
                        &bands,
                        w,
                        h,
                        paths,
                        p1,
                        p2,
                        &mut lane_rows,
                        &mut lanes,
                        0,
                        cut,
                    );
                    aggregate_band_rows(
                        &cost,
                        &bands,
                        w,
                        h,
                        paths,
                        p1,
                        p2,
                        &mut lane_rows,
                        &mut lanes,
                        cut,
                        2 * h,
                    );
                    assert_eq!(
                        scalar, lanes,
                        "round {round}: w {w} h {h} labels {labels} p1 {p1} p2 {p2}"
                    );
                }
            },
        );
    }
}
