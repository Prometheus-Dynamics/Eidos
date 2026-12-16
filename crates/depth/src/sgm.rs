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
use eidos_frame::vector::{I16x, U8Kernel, U8x, dispatch};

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
    #[cfg(all(
        feature = "rayon",
        any(feature = "simd", feature = "x86", feature = "neon")
    ))]
    pub(crate) const DIAGS: Self = Self([false, true, false, true]);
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
    #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
    lane_costs: Vec<i16>,
    #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
    lane_sums: Vec<i16>,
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
        #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
        {
            self.lane_costs.clear();
            self.lane_costs.resize(labels, 0);
            self.lane_sums.clear();
            self.lane_sums.resize(labels, 0);
        }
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

    /// Vectorised [`Self::row`] for `u16` costs when `max_cost` and `p2` fit
    /// `i16` sums without overflow (`max_cost <= 8191 && p2 <= 8191`, giving
    /// bit-exact results to the `i32` reference). When `zero_sums` is true,
    /// `sums` is overwritten directly instead of reading/saturating against it.
    pub(crate) fn row_u16(
        &mut self,
        cost: &[u16],
        sums: &mut [i16],
        forward: bool,
        directions: Directions,
        p1: i32,
        p2: i32,
        max_cost: i32,
        zero_sums: bool,
    ) {
        #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
        if p1 >= 0 && p2 >= p1 && (0..=8191).contains(&max_cost) && p2 <= 8191 {
            let (width, labels) = (self.width, self.labels);
            let (current, previous) = if self.current == 0 {
                let [a, b] = &mut self.rows;
                (a.as_mut_slice(), b.as_slice())
            } else {
                let [a, b] = &mut self.rows;
                (b.as_mut_slice(), a.as_slice())
            };
            let (minima, previous_minima) = if self.current == 0 {
                let [a, b] = &mut self.minima;
                (a.as_mut_slice(), b.as_slice())
            } else {
                let [a, b] = &mut self.minima;
                (b.as_mut_slice(), a.as_slice())
            };
            let _ = dispatch(PathRowKernel {
                width,
                labels,
                cost,
                sums,
                current,
                previous,
                minima,
                previous_minima,
                lane_costs: &mut self.lane_costs,
                lane_sums: &mut self.lane_sums,
                forward,
                directions,
                p1: p1 as i16,
                p2: p2 as i16,
                zero_sums,
            });
            return;
        }
        #[cfg(not(any(feature = "simd", feature = "x86", feature = "neon")))]
        if p1 >= 0 && p2 >= p1 && (0..=8191).contains(&max_cost) && p2 <= 8191 {
            let (width, labels) = (self.width, self.labels);
            let stride = labels + 2;
            let column = 4 * stride;
            let (current, previous) = if self.current == 0 {
                let [a, b] = &mut self.rows;
                (a.as_mut_slice(), b.as_slice())
            } else {
                let [a, b] = &mut self.rows;
                (b.as_mut_slice(), a.as_slice())
            };
            let (minima, previous_minima) = if self.current == 0 {
                let [a, b] = &mut self.minima;
                (a.as_mut_slice(), b.as_slice())
            } else {
                let [a, b] = &mut self.minima;
                (b.as_mut_slice(), a.as_slice())
            };
            for border in [0, width + 1] {
                for slot in current[border * column..(border + 1) * column].chunks_exact_mut(stride)
                {
                    slot[1..stride - 1].fill(0);
                }
                minima[border * 4..border * 4 + 4].fill(0);
            }
            let p1 = p1 as i16;
            let p2 = p2 as i16;
            if directions == Directions::ALL {
                if zero_sums {
                    path_row_all_i16::<true>(
                        width,
                        labels,
                        stride,
                        cost,
                        sums,
                        current,
                        previous,
                        minima,
                        previous_minima,
                        forward,
                        p1,
                        p2,
                    );
                } else {
                    path_row_all_i16::<false>(
                        width,
                        labels,
                        stride,
                        cost,
                        sums,
                        current,
                        previous,
                        minima,
                        previous_minima,
                        forward,
                        p1,
                        p2,
                    );
                }
                return;
            }
            if directions == Directions::ROW {
                if zero_sums {
                    path_row_single_i16::<true>(
                        width, labels, stride, cost, sums, current, minima, forward, p1, p2,
                    );
                } else {
                    path_row_single_i16::<false>(
                        width, labels, stride, cost, sums, current, minima, forward, p1, p2,
                    );
                }
                return;
            }
        }
        let _ = max_cost;
        if zero_sums {
            sums.fill(0);
        }
        self.row(cost, sums, forward, directions, p1, p2);
    }
}

/// Fused 4-direction `i16` SGM row pass for targets without explicit SIMD
/// feature flags; equal-length slices allow LLVM auto-vectorization with
/// 8x/16x `i16` SIMD ops while eliminating 4x redundant cost reads and the
/// intermediate `i32` sum buffer.
#[cfg(not(any(feature = "simd", feature = "x86", feature = "neon")))]
#[allow(clippy::too_many_arguments)]
fn path_row_all_i16<const ZERO_SUMS: bool>(
    width: usize,
    labels: usize,
    stride: usize,
    cost: &[u16],
    sums: &mut [i16],
    current: &mut [i16],
    previous: &[i16],
    minima: &mut [i16],
    previous_minima: &[i16],
    forward: bool,
    p1: i16,
    p2: i16,
) {
    let step: isize = if forward { 1 } else { -1 };
    for i in 0..width {
        let x = if forward { i } else { width - 1 - i };
        let at = x + 1;
        let c_src = &cost[x * labels..(x + 1) * labels];
        let from0 = (at as isize - step) as usize;
        let d0 = minima[from0 * 4] + p2;
        let d1 = previous_minima[(at - 1) * 4 + 1] + p2;
        let d2 = previous_minima[at * 4 + 2] + p2;
        let d3 = previous_minima[(at + 1) * 4 + 3] + p2;

        let (prev0, out_all) = two_slots_span_i16(
            current,
            (from0 * 4) * stride,
            stride,
            (at * 4) * stride,
            4 * stride,
        );
        let (out0, rest) = out_all.split_at_mut(stride);
        let (out1, rest) = rest.split_at_mut(stride);
        let (out2, out3) = rest.split_at_mut(stride);
        let prev1 = &previous[((at - 1) * 4 + 1) * stride..][..stride];
        let prev2 = &previous[(at * 4 + 2) * stride..][..stride];
        let prev3 = &previous[((at + 1) * 4 + 3) * stride..][..stride];
        let s_row = &mut sums[x * labels..(x + 1) * labels];

        let (p0_l, p0_s, p0_u) = (
            &prev0[..labels],
            &prev0[1..labels + 1],
            &prev0[2..labels + 2],
        );
        let (p1_l, p1_s, p1_u) = (
            &prev1[..labels],
            &prev1[1..labels + 1],
            &prev1[2..labels + 2],
        );
        let (p2_l, p2_s, p2_u) = (
            &prev2[..labels],
            &prev2[1..labels + 1],
            &prev2[2..labels + 2],
        );
        let (p3_l, p3_s, p3_u) = (
            &prev3[..labels],
            &prev3[1..labels + 1],
            &prev3[2..labels + 2],
        );
        let o0 = &mut out0[1..labels + 1];
        let o1 = &mut out1[1..labels + 1];
        let o2 = &mut out2[1..labels + 1];
        let o3 = &mut out3[1..labels + 1];

        let (mut m0, mut m1, mut m2, mut m3) = (i16::MAX, i16::MAX, i16::MAX, i16::MAX);
        for d in 0..labels {
            let cv = c_src[d] as i16;

            let b0 = p0_l[d].min(p0_u[d]).saturating_add(p1).min(p0_s[d]).min(d0);
            let v0 = cv.wrapping_add(b0).wrapping_sub(d0);
            o0[d] = v0;
            m0 = m0.min(v0);

            let b1 = p1_l[d].min(p1_u[d]).saturating_add(p1).min(p1_s[d]).min(d1);
            let v1 = cv.wrapping_add(b1).wrapping_sub(d1);
            o1[d] = v1;
            m1 = m1.min(v1);

            let b2 = p2_l[d].min(p2_u[d]).saturating_add(p1).min(p2_s[d]).min(d2);
            let v2 = cv.wrapping_add(b2).wrapping_sub(d2);
            o2[d] = v2;
            m2 = m2.min(v2);

            let b3 = p3_l[d].min(p3_u[d]).saturating_add(p1).min(p3_s[d]).min(d3);
            let v3 = cv.wrapping_add(b3).wrapping_sub(d3);
            o3[d] = v3;
            m3 = m3.min(v3);

            let add = v0.wrapping_add(v1).wrapping_add(v2).wrapping_add(v3);
            s_row[d] = if ZERO_SUMS {
                add
            } else {
                s_row[d].saturating_add(add)
            };
        }
        minima[at * 4] = m0;
        minima[at * 4 + 1] = m1;
        minima[at * 4 + 2] = m2;
        minima[at * 4 + 3] = m3;
    }
}

#[cfg(not(any(feature = "simd", feature = "x86", feature = "neon")))]
#[allow(clippy::too_many_arguments)]
fn path_row_single_i16<const ZERO_SUMS: bool>(
    width: usize,
    labels: usize,
    stride: usize,
    cost: &[u16],
    sums: &mut [i16],
    current: &mut [i16],
    minima: &mut [i16],
    forward: bool,
    p1: i16,
    p2: i16,
) {
    let step: isize = if forward { 1 } else { -1 };
    for i in 0..width {
        let x = if forward { i } else { width - 1 - i };
        let at = x + 1;
        let c_src = &cost[x * labels..(x + 1) * labels];
        let from0 = (at as isize - step) as usize;
        let d0 = minima[from0 * 4] + p2;
        let (prev0, out0) = two_slots(current, (from0 * 4) * stride, (at * 4) * stride, stride);
        let s_row = &mut sums[x * labels..(x + 1) * labels];
        let (p0_l, p0_s, p0_u) = (
            &prev0[..labels],
            &prev0[1..labels + 1],
            &prev0[2..labels + 2],
        );
        let o0 = &mut out0[1..labels + 1];
        let mut m0 = i16::MAX;
        for d in 0..labels {
            let b0 = p0_l[d].min(p0_u[d]).saturating_add(p1).min(p0_s[d]).min(d0);
            let v0 = (c_src[d] as i16).wrapping_add(b0).wrapping_sub(d0);
            o0[d] = v0;
            m0 = m0.min(v0);
            s_row[d] = if ZERO_SUMS {
                v0
            } else {
                s_row[d].saturating_add(v0)
            };
        }
        minima[at * 4] = m0;
    }
}

#[cfg(not(any(feature = "simd", feature = "x86", feature = "neon")))]
#[inline(always)]
fn two_slots_span_i16(
    buffer: &mut [i16],
    prev: usize,
    prev_len: usize,
    out: usize,
    out_len: usize,
) -> (&[i16], &mut [i16]) {
    if prev < out {
        let (a, b) = buffer.split_at_mut(out);
        (&a[prev..prev + prev_len], &mut b[..out_len])
    } else {
        let (a, b) = buffer.split_at_mut(prev);
        (&b[..prev_len], &mut a[out..out + out_len])
    }
}

#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
struct PathRowKernel<'a> {
    width: usize,
    labels: usize,
    cost: &'a [u16],
    sums: &'a mut [i16],
    current: &'a mut [i16],
    previous: &'a [i16],
    minima: &'a mut [i16],
    previous_minima: &'a [i16],
    lane_costs: &'a mut [i16],
    lane_sums: &'a mut [i16],
    forward: bool,
    directions: Directions,
    p1: i16,
    p2: i16,
    zero_sums: bool,
}

#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
impl U8Kernel for PathRowKernel<'_> {
    type Output = ();
    #[inline(always)]
    fn run<V: U8x>(self) {
        path_row_lanes::<V::I16>(self);
    }
}

#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
#[inline(always)]
fn two_slots_span(
    buffer: &mut [i16],
    prev: usize,
    prev_len: usize,
    out: usize,
    out_len: usize,
) -> (&[i16], &mut [i16]) {
    if prev < out {
        let (a, b) = buffer.split_at_mut(out);
        (&a[prev..prev + prev_len], &mut b[..out_len])
    } else {
        let (a, b) = buffer.split_at_mut(prev);
        (&b[..prev_len], &mut a[out..out + out_len])
    }
}

#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
#[inline(always)]
fn min_lane_i16<V: I16x>(v: V) -> i16 {
    v.min_lane()
}

/// One vector step of the SGM path recurrence:
/// `cv + min(prev[d + 1], min(prev[d], prev[d + 2]).saturating_add(p1), dv) - dv`.
///
/// Since `p1 >= 0`, `x.saturating_add(p1)` is monotone non-decreasing and equals
/// `x.min(i16::MAX - p1) + p1` for every `x: i16`, so `min(f(a), f(b)) == f(min(a, b))`.
#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
#[inline(always)]
fn sgm_step<V: I16x>(prev: &[i16], d: usize, cv: V, p1v: V, dv: V) -> V {
    let best = V::load(&prev[d..])
        .min(V::load(&prev[d + 2..]))
        .saturating_add(p1v)
        .min(V::load(&prev[d + 1..]))
        .min(dv);
    cv.wrapping_add(best).wrapping_sub(dv)
}

#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn path_row_all_lanes<V: I16x, const ZERO_SUMS: bool>(
    width: usize,
    labels: usize,
    stride: usize,
    cost: &[u16],
    sums: &mut [i16],
    current: &mut [i16],
    previous: &[i16],
    minima: &mut [i16],
    previous_minima: &[i16],
    forward: bool,
    p1: i16,
    p2: i16,
) {
    let step: isize = if forward { 1 } else { -1 };
    let p1v = V::splat(p1);
    let lanes = V::LANES;

    for i in 0..width {
        let x = if forward { i } else { width - 1 - i };
        let at = x + 1;
        let c_src = &cost[x * labels..(x + 1) * labels];
        let from0 = (at as isize - step) as usize;
        let d0 = minima[from0 * 4] + p2;
        let d1 = previous_minima[(at - 1) * 4 + 1] + p2;
        let d2 = previous_minima[at * 4 + 2] + p2;
        let d3 = previous_minima[(at + 1) * 4 + 3] + p2;
        let (dv0, dv1, dv2, dv3) = (V::splat(d0), V::splat(d1), V::splat(d2), V::splat(d3));

        let (prev0, out_all) = two_slots_span(
            current,
            (from0 * 4) * stride,
            stride,
            (at * 4) * stride,
            4 * stride,
        );
        let (out0, rest) = out_all.split_at_mut(stride);
        let (out1, rest) = rest.split_at_mut(stride);
        let (out2, out3) = rest.split_at_mut(stride);
        let prev1 = &previous[((at - 1) * 4 + 1) * stride..][..stride];
        let prev2 = &previous[(at * 4 + 2) * stride..][..stride];
        let prev3 = &previous[((at + 1) * 4 + 3) * stride..][..stride];
        let s_row = &mut sums[x * labels..(x + 1) * labels];

        let mut low0 = V::splat(i16::MAX);
        let mut low1 = V::splat(i16::MAX);
        let mut low2 = V::splat(i16::MAX);
        let mut low3 = V::splat(i16::MAX);
        let mut d = 0usize;
        while d + lanes <= labels {
            let cv = V::load_u16(&c_src[d..]);

            let v0 = sgm_step(prev0, d, cv, p1v, dv0);
            v0.store(&mut out0[d + 1..]);
            low0 = low0.min(v0);

            let v1 = sgm_step(prev1, d, cv, p1v, dv1);
            v1.store(&mut out1[d + 1..]);
            low1 = low1.min(v1);

            let v2 = sgm_step(prev2, d, cv, p1v, dv2);
            v2.store(&mut out2[d + 1..]);
            low2 = low2.min(v2);

            let v3 = sgm_step(prev3, d, cv, p1v, dv3);
            v3.store(&mut out3[d + 1..]);
            low3 = low3.min(v3);

            let add = v0.wrapping_add(v1).wrapping_add(v2).wrapping_add(v3);
            if ZERO_SUMS {
                add.store(&mut s_row[d..]);
            } else {
                V::load(&s_row[d..])
                    .saturating_add(add)
                    .store(&mut s_row[d..]);
            }
            d += lanes;
        }
        let mut m0 = min_lane_i16(low0);
        let mut m1 = min_lane_i16(low1);
        let mut m2 = min_lane_i16(low2);
        let mut m3 = min_lane_i16(low3);
        for d in d..labels {
            let cv = c_src[d] as i16;
            let b0 = prev0[d]
                .min(prev0[d + 2])
                .saturating_add(p1)
                .min(prev0[d + 1])
                .min(d0);
            let v0 = cv.wrapping_add(b0).wrapping_sub(d0);
            out0[d + 1] = v0;
            m0 = m0.min(v0);

            let b1 = prev1[d]
                .min(prev1[d + 2])
                .saturating_add(p1)
                .min(prev1[d + 1])
                .min(d1);
            let v1 = cv.wrapping_add(b1).wrapping_sub(d1);
            out1[d + 1] = v1;
            m1 = m1.min(v1);

            let b2 = prev2[d]
                .min(prev2[d + 2])
                .saturating_add(p1)
                .min(prev2[d + 1])
                .min(d2);
            let v2 = cv.wrapping_add(b2).wrapping_sub(d2);
            out2[d + 1] = v2;
            m2 = m2.min(v2);

            let b3 = prev3[d]
                .min(prev3[d + 2])
                .saturating_add(p1)
                .min(prev3[d + 1])
                .min(d3);
            let v3 = cv.wrapping_add(b3).wrapping_sub(d3);
            out3[d + 1] = v3;
            m3 = m3.min(v3);

            let add = v0.wrapping_add(v1).wrapping_add(v2).wrapping_add(v3);
            s_row[d] = if ZERO_SUMS {
                add
            } else {
                s_row[d].saturating_add(add)
            };
        }
        minima[at * 4] = m0;
        minima[at * 4 + 1] = m1;
        minima[at * 4 + 2] = m2;
        minima[at * 4 + 3] = m3;
    }
}

#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn path_row_single_lanes<V: I16x, const ZERO_SUMS: bool>(
    width: usize,
    labels: usize,
    stride: usize,
    cost: &[u16],
    sums: &mut [i16],
    current: &mut [i16],
    minima: &mut [i16],
    forward: bool,
    p1: i16,
    p2: i16,
) {
    let step: isize = if forward { 1 } else { -1 };
    let p1v = V::splat(p1);
    let lanes = V::LANES;

    for i in 0..width {
        let x = if forward { i } else { width - 1 - i };
        let at = x + 1;
        let c_src = &cost[x * labels..(x + 1) * labels];
        let from0 = (at as isize - step) as usize;
        let d0 = minima[from0 * 4] + p2;
        let dv0 = V::splat(d0);
        let (prev0, out0) = two_slots(current, (from0 * 4) * stride, (at * 4) * stride, stride);
        let s_row = &mut sums[x * labels..(x + 1) * labels];
        let mut low0 = V::splat(i16::MAX);
        let mut d = 0usize;
        while d + lanes <= labels {
            let cv = V::load_u16(&c_src[d..]);
            let v0 = sgm_step(prev0, d, cv, p1v, dv0);
            v0.store(&mut out0[d + 1..]);
            low0 = low0.min(v0);
            if ZERO_SUMS {
                v0.store(&mut s_row[d..]);
            } else {
                V::load(&s_row[d..])
                    .saturating_add(v0)
                    .store(&mut s_row[d..]);
            }
            d += lanes;
        }
        let mut m0 = min_lane_i16(low0);
        for d in d..labels {
            let b0 = prev0[d]
                .min(prev0[d + 2])
                .saturating_add(p1)
                .min(prev0[d + 1])
                .min(d0);
            let v0 = (c_src[d] as i16).wrapping_add(b0).wrapping_sub(d0);
            out0[d + 1] = v0;
            m0 = m0.min(v0);
            s_row[d] = if ZERO_SUMS {
                v0
            } else {
                s_row[d].saturating_add(v0)
            };
        }
        minima[at * 4] = m0;
    }
}

#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
#[inline(always)]
fn path_row_lanes<V: I16x>(k: PathRowKernel<'_>) {
    let PathRowKernel {
        width,
        labels,
        cost,
        sums,
        current,
        previous,
        minima,
        previous_minima,
        lane_costs,
        lane_sums,
        forward,
        directions,
        p1,
        p2,
        zero_sums,
    } = k;
    let stride = labels + 2;
    let column = 4 * stride;
    for border in [0, width + 1] {
        for slot in current[border * column..(border + 1) * column].chunks_exact_mut(stride) {
            slot[1..stride - 1].fill(0);
        }
        minima[border * 4..border * 4 + 4].fill(0);
    }
    let step: isize = if forward { 1 } else { -1 };
    let lanes = V::LANES;

    if directions == Directions::ALL {
        if zero_sums {
            path_row_all_lanes::<V, true>(
                width,
                labels,
                stride,
                cost,
                sums,
                current,
                previous,
                minima,
                previous_minima,
                forward,
                p1,
                p2,
            );
        } else {
            path_row_all_lanes::<V, false>(
                width,
                labels,
                stride,
                cost,
                sums,
                current,
                previous,
                minima,
                previous_minima,
                forward,
                p1,
                p2,
            );
        }
        return;
    }

    if directions == Directions::ROW {
        if zero_sums {
            path_row_single_lanes::<V, true>(
                width, labels, stride, cost, sums, current, minima, forward, p1, p2,
            );
        } else {
            path_row_single_lanes::<V, false>(
                width, labels, stride, cost, sums, current, minima, forward, p1, p2,
            );
        }
        return;
    }

    // General subset of directions (e.g. `Directions::AXES`).
    for i in 0..width {
        let x = if forward { i } else { width - 1 - i };
        let at = x + 1;
        let c_src = &cost[x * labels..(x + 1) * labels];
        for (dst, &src) in lane_costs[..labels].iter_mut().zip(c_src) {
            *dst = src as i16;
        }
        lane_sums[..labels].fill(0);
        for (dir_idx, enabled) in directions.0.into_iter().enumerate() {
            if !enabled {
                continue;
            }
            let out_start = (at * 4 + dir_idx) * stride;
            let minimum = if dir_idx == 0 {
                let from = (at as isize - step) as usize;
                let prev_start = (from * 4) * stride;
                let delta = minima[from * 4] + p2;
                let (prev, out) = two_slots(current, prev_start, out_start, stride);
                path_step_lanes::<V>(
                    &lane_costs[..labels],
                    prev,
                    out,
                    &mut lane_sums[..labels],
                    delta,
                    p1,
                )
            } else {
                let from = at + dir_idx - 2;
                let prev_start = (from * 4 + dir_idx) * stride;
                let delta = previous_minima[from * 4 + dir_idx] + p2;
                let prev = &previous[prev_start..prev_start + stride];
                let out = &mut current[out_start..out_start + stride];
                path_step_lanes::<V>(
                    &lane_costs[..labels],
                    prev,
                    out,
                    &mut lane_sums[..labels],
                    delta,
                    p1,
                )
            };
            minima[at * 4 + dir_idx] = minimum;
        }
        let s_row = &mut sums[x * labels..(x + 1) * labels];
        let mut d = 0usize;
        while d + lanes <= labels {
            let add = V::load(&lane_sums[d..]);
            if zero_sums {
                add.store(&mut s_row[d..]);
            } else {
                V::load(&s_row[d..])
                    .saturating_add(add)
                    .store(&mut s_row[d..]);
            }
            d += lanes;
        }
        for d in d..labels {
            s_row[d] = if zero_sums {
                lane_sums[d]
            } else {
                s_row[d].saturating_add(lane_sums[d])
            };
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
    let (p1v, dv) = (V::splat(p1), V::splat(delta));
    let mut lowest = V::splat(i16::MAX);
    let mut d = 0;
    while d + V::LANES <= n {
        let best = V::load(&lower[d..])
            .min(V::load(&upper[d..]))
            .saturating_add(p1v)
            .min(V::load(&same[d..]))
            .min(dv);
        let value = V::load(&costs[d..]).wrapping_add(best).wrapping_sub(dv);
        value.store(&mut out[d..]);
        lowest = lowest.min(value);
        V::load(&sums[d..])
            .wrapping_add(value)
            .store(&mut sums[d..]);
        d += V::LANES;
    }
    let mut minimum = lowest.min_lane();
    for d in d..n {
        let best = lower[d]
            .min(upper[d])
            .saturating_add(p1)
            .min(same[d])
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
    #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
    ext_extra: [Vec<i16>; 3],
    /// The lane kernels' scratch: a window's costs and the direction sums.
    #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
    costs: Vec<i16>,
    #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
    lane_sums: Vec<i16>,
}

/// Extra `i16` sentinel padding past `n + 1` in each framed predecessor/output
/// slot so vector loads/stores of up to 16 `i16` lanes stay in bounds even
/// when a pixel's band is narrower than a SIMD register.
const BAND_SIMD_PAD: usize = 16;

impl BandRows {
    pub(crate) fn begin(&mut self, width: usize, stride: usize) {
        self.width = width;
        // Two extra slots per window store the `MAX_COST` sentinels at `[0]`
        // and `[n + 1]`, plus `BAND_SIMD_PAD` slack lanes for tail vector ops.
        let framed = stride + 2 + BAND_SIMD_PAD;
        self.stride = framed;
        let len = (width + 2) * 4 * framed;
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
                // Each direction: matching-band predecessors already carry their
                // `MAX_COST` sentinels at `[0]` and `[n + 1]`, so they run in
                // place; mismatched bands frame through `self.ext`.
                let minimum = if k == 0 {
                    // Along the row: the previous column of this row.
                    let from = (at as isize - step) as usize;
                    let delta = i32::from(minima[from * 4]) + p2;
                    let from_start = from * 4 * stride;
                    let same_band = from != 0 && from != width + 1 && {
                        let from_pix = y * width + (from - 1);
                        bands.base[from_pix] == b0 && usize::from(bands.len[from_pix]) == n
                    };
                    if same_band {
                        let (prev_slice, out_slice) = if from_start < out_start {
                            let (left, right) = current.split_at_mut(out_start);
                            (&left[from_start..from_start + n + 2], &mut right[..n + 2])
                        } else {
                            let (left, right) = current.split_at_mut(from_start);
                            (&right[..n + 2], &mut left[out_start..out_start + n + 2])
                        };
                        out_slice[0] = MAX_COST;
                        out_slice[n + 1] = MAX_COST;
                        path_band_step(
                            costs,
                            prev_slice,
                            &mut out_slice[1..n + 1],
                            &mut self.acc[..n],
                            delta,
                            p1,
                        )
                    } else {
                        if from == 0 || from == width + 1 {
                            frame_predecessor(&mut self.ext, &self.zeros[..n], b0, b0, n);
                        } else {
                            let from_pix = y * width + (from - 1);
                            let pn = usize::from(bands.len[from_pix]);
                            let pb = bands.base[from_pix];
                            let src = &current[from_start + 1..from_start + 1 + pn];
                            frame_predecessor(&mut self.ext, src, pb, b0, n);
                        }
                        let out_slice = &mut current[out_start..out_start + n + 2];
                        out_slice[0] = MAX_COST;
                        out_slice[n + 1] = MAX_COST;
                        path_band_step(
                            costs,
                            &self.ext,
                            &mut out_slice[1..n + 1],
                            &mut self.acc[..n],
                            delta,
                            p1,
                        )
                    }
                } else {
                    // From the previous row, columns x - 1, x and x + 1.
                    let from = at + k - 2;
                    let out_slice = &mut current[out_start..out_start + n + 2];
                    out_slice[0] = MAX_COST;
                    out_slice[n + 1] = MAX_COST;
                    if from == 0 || from == width + 1 || prev_y.is_none() {
                        frame_predecessor(&mut self.ext, &self.zeros[..n], b0, b0, n);
                        path_band_step(
                            costs,
                            &self.ext,
                            &mut out_slice[1..n + 1],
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
                        if pb == b0 && pn == n {
                            path_band_step(
                                costs,
                                &previous[prev_start..prev_start + n + 2],
                                &mut out_slice[1..n + 1],
                                &mut self.acc[..n],
                                delta,
                                p1,
                            )
                        } else {
                            frame_predecessor(
                                &mut self.ext,
                                &previous[prev_start + 1..prev_start + 1 + pn],
                                pb,
                                b0,
                                n,
                            );
                            path_band_step(
                                costs,
                                &self.ext,
                                &mut out_slice[1..n + 1],
                                &mut self.acc[..n],
                                delta,
                                p1,
                            )
                        }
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
/// is the value at the absolute label `b0 - 1 + j` (`n + 2` of them, plus
/// [`BAND_SIMD_PAD`] trailing sentinels for padded tail vector loads), where
/// `src` holds the labels `pb ..` and [`MAX_COST`] outside them.
fn frame_predecessor(ext: &mut Vec<i16>, src: &[i16], pb: i32, b0: i32, n: usize) {
    ext.clear();
    ext.resize(n + 2 + BAND_SIMD_PAD, MAX_COST);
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
const LANE_IDX_I16: [i16; 32] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26, 27, 28, 29, 30, 31,
];

#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
impl BandRows {
    /// [`BandRows::row`] on the lanes of `V`: the same values, fusing enabled
    /// directions into one pass per pixel with padded tail vectorisation so
    /// narrow coarse-to-fine bands (`n < V::LANES`) stay vectorised. The
    /// penalties are within [`LANE_PENALTY_MAX`].
    #[allow(clippy::too_many_arguments)]
    #[inline(always)]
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
        zero_sums: bool,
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
        let p1v = V::splat(p1_lane);
        let max_v = V::splat(MAX_COST);
        let lane_idx = V::load(&LANE_IDX_I16);
        let lanes = V::LANES;
        let step: isize = if forward { 1 } else { -1 };

        // Fused 2-direction fast path for `SgmPaths::Four` (`Directions::AXES`):
        // k = 0 (along the row) and k = 2 (straight from the previous row).
        if directions == Directions::AXES {
            let [ext0, ext2, _] = &mut self.ext_extra;
            let row_base = y * width;
            let prev_row_base = prev_y.map(|py| py * width);
            for i in 0..width {
                let x = if forward { i } else { width - 1 - i };
                let at = x + 1;
                let pix = row_base + x;
                let (b0, n) = (bands.base[pix], usize::from(bands.len[pix]));
                if n == 0 {
                    minima[at * 4] = 0;
                    minima[at * 4 + 2] = 0;
                    continue;
                }
                let o = bands.off[pix];
                let from0 = (at as isize - step) as usize;
                let d0 = (i32::from(minima[from0 * 4]) + p2) as i16;
                let from0_start = from0 * 4 * stride;
                let out0_start = (at * 4) * stride;
                let out2_start = (at * 4 + 2) * stride;
                let same0 = from0 != 0 && from0 != width + 1 && {
                    let fp = row_base + (from0 - 1);
                    bands.base[fp] == b0 && usize::from(bands.len[fp]) == n
                };
                let (d2, same2, prev2_start) = if let Some(prb) = prev_row_base {
                    let fp = prb + x;
                    let pb = bands.base[fp];
                    let pn = usize::from(bands.len[fp]);
                    let d2 = (i32::from(previous_minima[at * 4 + 2]) + p2) as i16;
                    let ps = (at * 4 + 2) * stride;
                    if pb == b0 && pn == n {
                        (d2, true, ps)
                    } else {
                        frame_predecessor(ext2, &previous[ps + 1..ps + 1 + pn], pb, b0, n);
                        (d2, false, 0)
                    }
                } else {
                    frame_predecessor(ext2, &self.zeros[..n], b0, b0, n);
                    (p2 as i16, false, 0)
                };
                if !same0 {
                    if from0 == 0 || from0 == width + 1 {
                        frame_predecessor(ext0, &self.zeros[..n], b0, b0, n);
                    } else {
                        let fp = row_base + (from0 - 1);
                        let pn = usize::from(bands.len[fp]);
                        let pb = bands.base[fp];
                        frame_predecessor(
                            ext0,
                            &current[from0_start + 1..from0_start + 1 + pn],
                            pb,
                            b0,
                            n,
                        );
                    }
                }
                let slot_len = n + 2 + lanes;
                let (prev0_slice, out_all): (&[i16], &mut [i16]) = if same0 {
                    let (p0, oa) = two_slots_span(
                        current,
                        from0_start,
                        slot_len,
                        out0_start,
                        2 * stride + slot_len,
                    );
                    (p0, oa)
                } else {
                    (
                        &ext0[..slot_len],
                        &mut current[out0_start..out0_start + 2 * stride + slot_len],
                    )
                };
                let (out0_head, out2_tail) = out_all.split_at_mut(2 * stride);
                let out0 = &mut out0_head[..slot_len];
                let out2 = &mut out2_tail[..slot_len];
                let prev2_slice: &[i16] = if same2 {
                    &previous[prev2_start..prev2_start + slot_len]
                } else {
                    &ext2[..slot_len]
                };
                out0[0] = MAX_COST;
                out2[0] = MAX_COST;

                let (dv0, dv2) = (V::splat(d0), V::splat(d2));
                let mut low0 = max_v;
                let mut low2 = max_v;
                let s_row = &mut sums[o..o + n];
                let mut d = 0usize;
                while d + lanes <= n {
                    let cv = V::load_u8(&cost[o + d..]);
                    let v0 = sgm_step(prev0_slice, d, cv, p1v, dv0);
                    v0.store(&mut out0[d + 1..]);
                    low0 = low0.min(v0);

                    let v2 = sgm_step(prev2_slice, d, cv, p1v, dv2);
                    v2.store(&mut out2[d + 1..]);
                    low2 = low2.min(v2);

                    let add = v0.wrapping_add(v2);
                    if zero_sums {
                        add.store(&mut s_row[d..]);
                    } else {
                        V::load(&s_row[d..])
                            .saturating_add(add)
                            .store(&mut s_row[d..]);
                    }
                    d += lanes;
                }
                let rem = n - d;
                if rem > 0 {
                    let cv = if o + d + lanes <= cost.len() {
                        V::load_u8(&cost[o + d..])
                    } else {
                        let mut cbuf = [0u8; 32];
                        cbuf[..rem].copy_from_slice(&cost[o + d..o + n]);
                        V::load_u8(&cbuf)
                    };
                    let v0 = sgm_step(prev0_slice, d, cv, p1v, dv0);
                    v0.store(&mut out0[d + 1..]);

                    let v2 = sgm_step(prev2_slice, d, cv, p1v, dv2);
                    v2.store(&mut out2[d + 1..]);

                    let active = V::splat(rem as i16).gt_mask(lane_idx);
                    low0 = low0.min(V::select(active, v0, max_v));
                    low2 = low2.min(V::select(active, v2, max_v));

                    let add = v0.wrapping_add(v2);
                    let mut abuf = [0i16; 32];
                    add.store(&mut abuf);
                    if zero_sums {
                        s_row[d..n].copy_from_slice(&abuf[..rem]);
                    } else {
                        for j in 0..rem {
                            s_row[d + j] = s_row[d + j].saturating_add(abuf[j]);
                        }
                    }
                }
                out0[n + 1] = MAX_COST;
                out2[n + 1] = MAX_COST;
                let _ = out2_start;
                minima[at * 4] = low0.min_lane();
                minima[at * 4 + 2] = low2.min_lane();
            }
            return;
        }

        // Fused 2-direction fast path for the two diagonal directions (`k = 1`, `k = 3`).
        #[cfg(feature = "rayon")]
        if directions == Directions::DIAGS {
            let ext1 = &mut self.ext;
            let ext3 = &mut self.ext_extra[0];
            let row_base = y * width;
            let prev_row_base = prev_y.map(|py| py * width);
            for i in 0..width {
                let x = if forward { i } else { width - 1 - i };
                let at = x + 1;
                let pix = row_base + x;
                let (b0, n) = (bands.base[pix], usize::from(bands.len[pix]));
                if n == 0 {
                    minima[at * 4 + 1] = 0;
                    minima[at * 4 + 3] = 0;
                    continue;
                }
                let o = bands.off[pix];
                let prep_diag = |k: usize, ext_k: &mut Vec<i16>| -> (i16, bool, usize) {
                    let from = at + k - 2;
                    if from == 0 || from == width + 1 || prev_row_base.is_none() {
                        frame_predecessor(ext_k, &self.zeros[..n], b0, b0, n);
                        (p2 as i16, false, 0)
                    } else {
                        let fp = prev_row_base.unwrap_or(0) + (from - 1);
                        let pn = usize::from(bands.len[fp]);
                        let pb = bands.base[fp];
                        let dk = (i32::from(previous_minima[from * 4 + k]) + p2) as i16;
                        let ps = (from * 4 + k) * stride;
                        if pb == b0 && pn == n {
                            (dk, true, ps)
                        } else {
                            frame_predecessor(ext_k, &previous[ps + 1..ps + 1 + pn], pb, b0, n);
                            (dk, false, 0)
                        }
                    }
                };
                let (d1, same1, ps1) = prep_diag(1, ext1);
                let (d3, same3, ps3) = prep_diag(3, ext3);
                let slot_len = n + 2 + lanes;
                let out1_start = (at * 4 + 1) * stride;
                let out_pair = &mut current[out1_start..out1_start + 2 * stride + slot_len];
                let (out1_head, out3_tail) = out_pair.split_at_mut(2 * stride);
                let out1 = &mut out1_head[..slot_len];
                let out3 = &mut out3_tail[..slot_len];
                let prev1_slice: &[i16] = if same1 {
                    &previous[ps1..ps1 + slot_len]
                } else {
                    &ext1[..slot_len]
                };
                let prev3_slice: &[i16] = if same3 {
                    &previous[ps3..ps3 + slot_len]
                } else {
                    &ext3[..slot_len]
                };
                out1[0] = MAX_COST;
                out3[0] = MAX_COST;

                let (dv1, dv3) = (V::splat(d1), V::splat(d3));
                let mut low1 = max_v;
                let mut low3 = max_v;
                let s_row = &mut sums[o..o + n];
                let mut d = 0usize;
                while d + lanes <= n {
                    let cv = V::load_u8(&cost[o + d..]);
                    let v1 = sgm_step(prev1_slice, d, cv, p1v, dv1);
                    v1.store(&mut out1[d + 1..]);
                    low1 = low1.min(v1);

                    let v3 = sgm_step(prev3_slice, d, cv, p1v, dv3);
                    v3.store(&mut out3[d + 1..]);
                    low3 = low3.min(v3);

                    let add = v1.wrapping_add(v3);
                    if zero_sums {
                        add.store(&mut s_row[d..]);
                    } else {
                        V::load(&s_row[d..])
                            .saturating_add(add)
                            .store(&mut s_row[d..]);
                    }
                    d += lanes;
                }
                let rem = n - d;
                if rem > 0 {
                    let cv = if o + d + lanes <= cost.len() {
                        V::load_u8(&cost[o + d..])
                    } else {
                        let mut cbuf = [0u8; 32];
                        cbuf[..rem].copy_from_slice(&cost[o + d..o + n]);
                        V::load_u8(&cbuf)
                    };
                    let v1 = sgm_step(prev1_slice, d, cv, p1v, dv1);
                    v1.store(&mut out1[d + 1..]);

                    let v3 = sgm_step(prev3_slice, d, cv, p1v, dv3);
                    v3.store(&mut out3[d + 1..]);

                    let active = V::splat(rem as i16).gt_mask(lane_idx);
                    low1 = low1.min(V::select(active, v1, max_v));
                    low3 = low3.min(V::select(active, v3, max_v));

                    let add = v1.wrapping_add(v3);
                    let mut abuf = [0i16; 32];
                    add.store(&mut abuf);
                    if zero_sums {
                        s_row[d..n].copy_from_slice(&abuf[..rem]);
                    } else {
                        for j in 0..rem {
                            s_row[d + j] = s_row[d + j].saturating_add(abuf[j]);
                        }
                    }
                }
                out1[n + 1] = MAX_COST;
                out3[n + 1] = MAX_COST;
                minima[at * 4 + 1] = low1.min_lane();
                minima[at * 4 + 3] = low3.min_lane();
            }
            return;
        }

        // Fused 4-direction fast path for `SgmPaths::Eight` (`Directions::ALL`).
        if directions == Directions::ALL {
            let ext0 = &mut self.ext;
            let [ext1, ext2, ext3] = &mut self.ext_extra;
            let row_base = y * width;
            let prev_row_base = prev_y.map(|py| py * width);
            for i in 0..width {
                let x = if forward { i } else { width - 1 - i };
                let at = x + 1;
                let pix = row_base + x;
                let (b0, n) = (bands.base[pix], usize::from(bands.len[pix]));
                if n == 0 {
                    minima[at * 4..at * 4 + 4].fill(0);
                    continue;
                }
                let o = bands.off[pix];
                let from0 = (at as isize - step) as usize;
                let d0 = (i32::from(minima[from0 * 4]) + p2) as i16;
                let from0_start = from0 * 4 * stride;
                let out_all_start = (at * 4) * stride;
                let same0 = from0 != 0 && from0 != width + 1 && {
                    let fp = row_base + (from0 - 1);
                    bands.base[fp] == b0 && usize::from(bands.len[fp]) == n
                };
                if !same0 {
                    if from0 == 0 || from0 == width + 1 {
                        frame_predecessor(ext0, &self.zeros[..n], b0, b0, n);
                    } else {
                        let fp = row_base + (from0 - 1);
                        let pn = usize::from(bands.len[fp]);
                        let pb = bands.base[fp];
                        frame_predecessor(
                            ext0,
                            &current[from0_start + 1..from0_start + 1 + pn],
                            pb,
                            b0,
                            n,
                        );
                    }
                }
                let prep_prev = |k: usize, ext_k: &mut Vec<i16>| -> (i16, bool, usize) {
                    let from = at + k - 2;
                    if from == 0 || from == width + 1 || prev_row_base.is_none() {
                        frame_predecessor(ext_k, &self.zeros[..n], b0, b0, n);
                        (p2 as i16, false, 0)
                    } else {
                        let fp = prev_row_base.unwrap_or(0) + (from - 1);
                        let pn = usize::from(bands.len[fp]);
                        let pb = bands.base[fp];
                        let dk = (i32::from(previous_minima[from * 4 + k]) + p2) as i16;
                        let ps = (from * 4 + k) * stride;
                        if pb == b0 && pn == n {
                            (dk, true, ps)
                        } else {
                            frame_predecessor(ext_k, &previous[ps + 1..ps + 1 + pn], pb, b0, n);
                            (dk, false, 0)
                        }
                    }
                };
                let (d1, same1, ps1) = prep_prev(1, ext1);
                let (d2, same2, ps2) = prep_prev(2, ext2);
                let (d3, same3, ps3) = prep_prev(3, ext3);

                let slot_len = n + 2 + lanes;
                let (prev0_slice, out_all): (&[i16], &mut [i16]) = if same0 {
                    two_slots_span(current, from0_start, slot_len, out_all_start, 4 * stride)
                } else {
                    (
                        &ext0[..slot_len],
                        &mut current[out_all_start..out_all_start + 4 * stride],
                    )
                };
                let (out0, rest) = out_all.split_at_mut(stride);
                let (out1, rest) = rest.split_at_mut(stride);
                let (out2, out3) = rest.split_at_mut(stride);
                let prev1_slice: &[i16] = if same1 {
                    &previous[ps1..ps1 + slot_len]
                } else {
                    &ext1[..slot_len]
                };
                let prev2_slice: &[i16] = if same2 {
                    &previous[ps2..ps2 + slot_len]
                } else {
                    &ext2[..slot_len]
                };
                let prev3_slice: &[i16] = if same3 {
                    &previous[ps3..ps3 + slot_len]
                } else {
                    &ext3[..slot_len]
                };
                out0[0] = MAX_COST;
                out1[0] = MAX_COST;
                out2[0] = MAX_COST;
                out3[0] = MAX_COST;

                let (dv0, dv1, dv2, dv3) = (V::splat(d0), V::splat(d1), V::splat(d2), V::splat(d3));
                let (mut low0, mut low1, mut low2, mut low3) = (max_v, max_v, max_v, max_v);
                let s_row = &mut sums[o..o + n];
                let mut d = 0usize;
                while d + lanes <= n {
                    let cv = V::load_u8(&cost[o + d..]);
                    let v0 = sgm_step(prev0_slice, d, cv, p1v, dv0);
                    v0.store(&mut out0[d + 1..]);
                    low0 = low0.min(v0);

                    let v1 = sgm_step(prev1_slice, d, cv, p1v, dv1);
                    v1.store(&mut out1[d + 1..]);
                    low1 = low1.min(v1);

                    let v2 = sgm_step(prev2_slice, d, cv, p1v, dv2);
                    v2.store(&mut out2[d + 1..]);
                    low2 = low2.min(v2);

                    let v3 = sgm_step(prev3_slice, d, cv, p1v, dv3);
                    v3.store(&mut out3[d + 1..]);
                    low3 = low3.min(v3);

                    let add = v0.wrapping_add(v1).wrapping_add(v2).wrapping_add(v3);
                    if zero_sums {
                        add.store(&mut s_row[d..]);
                    } else {
                        V::load(&s_row[d..])
                            .saturating_add(add)
                            .store(&mut s_row[d..]);
                    }
                    d += lanes;
                }
                let rem = n - d;
                if rem > 0 {
                    let cv = if o + d + lanes <= cost.len() {
                        V::load_u8(&cost[o + d..])
                    } else {
                        let mut cbuf = [0u8; 32];
                        cbuf[..rem].copy_from_slice(&cost[o + d..o + n]);
                        V::load_u8(&cbuf)
                    };
                    let v0 = sgm_step(prev0_slice, d, cv, p1v, dv0);
                    v0.store(&mut out0[d + 1..]);

                    let v1 = sgm_step(prev1_slice, d, cv, p1v, dv1);
                    v1.store(&mut out1[d + 1..]);

                    let v2 = sgm_step(prev2_slice, d, cv, p1v, dv2);
                    v2.store(&mut out2[d + 1..]);

                    let v3 = sgm_step(prev3_slice, d, cv, p1v, dv3);
                    v3.store(&mut out3[d + 1..]);

                    let active = V::splat(rem as i16).gt_mask(lane_idx);
                    low0 = low0.min(V::select(active, v0, max_v));
                    low1 = low1.min(V::select(active, v1, max_v));
                    low2 = low2.min(V::select(active, v2, max_v));
                    low3 = low3.min(V::select(active, v3, max_v));

                    let add = v0.wrapping_add(v1).wrapping_add(v2).wrapping_add(v3);
                    let mut abuf = [0i16; 32];
                    add.store(&mut abuf);
                    if zero_sums {
                        s_row[d..n].copy_from_slice(&abuf[..rem]);
                    } else {
                        for j in 0..rem {
                            s_row[d + j] = s_row[d + j].saturating_add(abuf[j]);
                        }
                    }
                }
                out0[n + 1] = MAX_COST;
                out1[n + 1] = MAX_COST;
                out2[n + 1] = MAX_COST;
                out3[n + 1] = MAX_COST;
                minima[at * 4] = low0.min_lane();
                minima[at * 4 + 1] = low1.min_lane();
                minima[at * 4 + 2] = low2.min_lane();
                minima[at * 4 + 3] = low3.min_lane();
            }
            return;
        }

        // General subset of directions fallback.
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
            for (k, enabled) in directions.0.into_iter().enumerate() {
                if !enabled {
                    continue;
                }
                let out_start = (at * 4 + k) * stride;
                let minimum = if k == 0 {
                    let from = (at as isize - step) as usize;
                    let delta = i32::from(minima[from * 4]) + p2;
                    let from_start = from * 4 * stride;
                    let same_band = from != 0 && from != width + 1 && {
                        let from_pix = y * width + (from - 1);
                        bands.base[from_pix] == b0 && usize::from(bands.len[from_pix]) == n
                    };
                    if same_band {
                        let (prev_slice, out_slice) = if from_start < out_start {
                            let (left, right) = current.split_at_mut(out_start);
                            (&left[from_start..from_start + n + 2], &mut right[..n + 2])
                        } else {
                            let (left, right) = current.split_at_mut(from_start);
                            (&right[..n + 2], &mut left[out_start..out_start + n + 2])
                        };
                        out_slice[0] = MAX_COST;
                        out_slice[n + 1] = MAX_COST;
                        path_step_lanes::<V>(
                            &self.costs,
                            prev_slice,
                            out_slice,
                            &mut self.lane_sums,
                            delta as i16,
                            p1_lane,
                        )
                    } else {
                        if from == 0 || from == width + 1 {
                            frame_predecessor(&mut self.ext, &self.zeros[..n], b0, b0, n);
                        } else {
                            let from_pix = y * width + (from - 1);
                            let pn = usize::from(bands.len[from_pix]);
                            let pb = bands.base[from_pix];
                            let src = &current[from_start + 1..from_start + 1 + pn];
                            frame_predecessor(&mut self.ext, src, pb, b0, n);
                        }
                        let out_slice = &mut current[out_start..out_start + n + 2];
                        out_slice[0] = MAX_COST;
                        out_slice[n + 1] = MAX_COST;
                        path_step_lanes::<V>(
                            &self.costs,
                            &self.ext,
                            out_slice,
                            &mut self.lane_sums,
                            delta as i16,
                            p1_lane,
                        )
                    }
                } else {
                    let from = at + k - 2;
                    let out_slice = &mut current[out_start..out_start + n + 2];
                    out_slice[0] = MAX_COST;
                    out_slice[n + 1] = MAX_COST;
                    if from == 0 || from == width + 1 || prev_y.is_none() {
                        frame_predecessor(&mut self.ext, &self.zeros[..n], b0, b0, n);
                        path_step_lanes::<V>(
                            &self.costs,
                            &self.ext,
                            out_slice,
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
                        if pb == b0 && pn == n {
                            path_step_lanes::<V>(
                                &self.costs,
                                &previous[prev_start..prev_start + n + 2],
                                out_slice,
                                &mut self.lane_sums,
                                delta as i16,
                                p1_lane,
                            )
                        } else {
                            frame_predecessor(
                                &mut self.ext,
                                &previous[prev_start + 1..prev_start + 1 + pn],
                                pb,
                                b0,
                                n,
                            );
                            path_step_lanes::<V>(
                                &self.costs,
                                &self.ext,
                                out_slice,
                                &mut self.lane_sums,
                                delta as i16,
                                p1_lane,
                            )
                        }
                    }
                };
                minima[at * 4 + k] = minimum;
            }
            for (value, &add) in sums[o..o + n].iter_mut().zip(&self.lane_sums) {
                *value = value.saturating_add(add);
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

/// Evaluates one banded SGM direction for a single pixel using `V::LANES` SIMD
/// lanes, writing `v0` into `out_slot[1..=n]` (with `MAX_COST` sentinels at
/// `[0]` and `[n + 1]`) and storing or adding into `s_row[..n]`. Returns the
/// minimum across `0..n`.
#[cfg(all(
    feature = "rayon",
    any(feature = "simd", feature = "x86", feature = "neon")
))]
#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn sgm_band_single_dir<V: I16x, const OVERWRITE: bool>(
    cost: &[u8],
    o: usize,
    n: usize,
    prev_slice: &[i16],
    out_slot: &mut [i16],
    s_row: &mut [i16],
    p1v: V,
    dv: V,
    max_v: V,
    lane_idx: V,
) -> i16 {
    let lanes = V::LANES;
    out_slot[0] = MAX_COST;
    let mut low = max_v;
    let mut d = 0usize;
    while d + lanes <= n {
        let cv = V::load_u8(&cost[o + d..]);
        let v = sgm_step(prev_slice, d, cv, p1v, dv);
        v.store(&mut out_slot[d + 1..]);
        low = low.min(v);
        if OVERWRITE {
            v.store(&mut s_row[d..]);
        } else {
            V::load(&s_row[d..]).wrapping_add(v).store(&mut s_row[d..]);
        }
        d += lanes;
    }
    let rem = n - d;
    if rem > 0 {
        let cv = if o + d + lanes <= cost.len() {
            V::load_u8(&cost[o + d..])
        } else {
            let mut cbuf = [0u8; 32];
            cbuf[..rem].copy_from_slice(&cost[o + d..o + n]);
            V::load_u8(&cbuf)
        };
        let v = sgm_step(prev_slice, d, cv, p1v, dv);
        v.store(&mut out_slot[d + 1..]);
        let active = V::splat(rem as i16).gt_mask(lane_idx);
        low = low.min(V::select(active, v, max_v));
        let mut abuf = [0i16; 32];
        v.store(&mut abuf);
        if OVERWRITE {
            s_row[d..n].copy_from_slice(&abuf[..rem]);
        } else {
            for j in 0..rem {
                s_row[d + j] = s_row[d + j].wrapping_add(abuf[j]);
            }
        }
    }
    out_slot[n + 1] = MAX_COST;
    min_lane_i16(low)
}

/// N-thread Rayon parallel SIMD banded aggregation for [`SgmPaths::Four`]:
/// runs `L→R` + `R→L` in parallel across horizontal row bands, `T→B` + `B→T`
/// in parallel across vertical column strips (reusing `bwd_sums` and `scratch`
/// with zero steady-state allocations and zero `unsafe`), and merges in
/// parallel. Bit-for-bit identical to [`aggregate_band_rows_scalar`] for all
/// `p1, p2 in 0..=LANE_PENALTY_MAX` (sum of 4 paths fits strictly in `i16`).
#[cfg(all(
    feature = "rayon",
    any(feature = "simd", feature = "x86", feature = "neon")
))]
#[allow(clippy::too_many_arguments)]
pub(crate) fn aggregate_band_four_parallel(
    cost: &[u8],
    bands: &Bands<'_>,
    width: usize,
    height: usize,
    p1: i32,
    p2: i32,
    scratch: &mut BandRows,
    sums: &mut Vec<i16>,
    bwd_sums: &mut Vec<i16>,
) -> bool {
    use rayon::prelude::*;

    const MAX_STRIDE: usize = 128;
    const MAX_SLICE: usize = MAX_STRIDE + 2 + BAND_SIMD_PAD;
    const MAX_PARTS: usize = 16;

    if !(0..=LANE_PENALTY_MAX).contains(&p1)
        || !(0..=LANE_PENALTY_MAX).contains(&p2)
        || bands.stride == 0
        || bands.stride > MAX_STRIDE
        || width == 0
        || height == 0
    {
        return false;
    }

    let threads = rayon::current_num_threads();
    if threads < 2 {
        return false;
    }

    sums.clear();
    sums.resize(bands.total, 0);
    bwd_sums.clear();
    bwd_sums.resize(bands.total, 0);

    // 1. Horizontal passes (`L->R` + `R->L`) in parallel across row bands.
    let num_hbands = (threads * 2).min(MAX_PARTS).min(height);
    let hband_rows = height.div_ceil(num_hbands);
    type HBand<'a> = (usize, usize, usize, &'a mut [i16]);
    let mut hband_ranges = [(0usize, 0usize, 0usize); MAX_PARTS];
    let mut hband_count = 0usize;
    {
        let mut hbands: [Option<HBand<'_>>; MAX_PARTS] = Default::default();
        let mut rem = sums.as_mut_slice();
        let mut consumed = 0usize;
        for b in 0..num_hbands {
            let y0 = b * hband_rows;
            if y0 >= height {
                break;
            }
            let y1 = (y0 + hband_rows).min(height);
            let off0 = bands.off[y0 * width];
            let off1 = if y1 < height {
                bands.off[y1 * width]
            } else {
                bands.total
            };
            let take = off1.saturating_sub(consumed);
            let (slice, rest) = rem.split_at_mut(take);
            rem = rest;
            consumed = off1;
            hband_ranges[hband_count] = (y0, y1, off0);
            hbands[hband_count] = Some((y0, y1, off0, slice));
            hband_count += 1;
        }

        hbands[..hband_count].par_iter_mut().for_each(|slot| {
            let Some((y0, y1, off0, sums_band)) = slot.take() else {
                return;
            };
            struct HJob<'a, 'b> {
                cost: &'a [u8],
                bands: &'a Bands<'b>,
                width: usize,
                y0: usize,
                y1: usize,
                off0: usize,
                p1: i32,
                p2: i32,
                sums_band: &'a mut [i16],
            }
            impl U8Kernel for HJob<'_, '_> {
                type Output = ();
                #[inline(always)]
                fn run<V: U8x>(self) {
                    let p1v = <V::I16 as I16x>::splat(self.p1 as i16);
                    let max_v = <V::I16 as I16x>::splat(MAX_COST);
                    let lane_idx = <V::I16 as I16x>::load(&LANE_IDX_I16);
                    let zeros = [0i16; MAX_STRIDE];
                    let mut buf_a = [MAX_COST; MAX_SLICE];
                    let mut buf_b = [MAX_COST; MAX_SLICE];
                    let mut ext = [MAX_COST; MAX_SLICE];

                    for y in self.y0..self.y1 {
                        let row_base = y * self.width;
                        // Left-to-right (overwrite `sums_band`).
                        let mut prev_min = 0i16;
                        let mut prev_b = 0i32;
                        let mut prev_n = 0usize;
                        let mut at_border = true;
                        let mut prev_is_a = true;
                        for x in 0..self.width {
                            let pix = row_base + x;
                            let (b0, n) = (self.bands.base[pix], usize::from(self.bands.len[pix]));
                            if n == 0 {
                                prev_min = 0;
                                prev_b = b0;
                                prev_n = 0;
                                at_border = false;
                                continue;
                            }
                            let o = self.bands.off[pix];
                            let (prev_buf, out_buf) = if prev_is_a {
                                (&buf_a[..], &mut buf_b[..])
                            } else {
                                (&buf_b[..], &mut buf_a[..])
                            };
                            let d0 = (i32::from(prev_min) + self.p2) as i16;
                            let prev_slice: &[i16] = if at_border {
                                frame_predecessor_slice(&mut ext, &zeros[..n], b0, b0, n);
                                &ext
                            } else if prev_b == b0 && prev_n == n {
                                prev_buf
                            } else {
                                frame_predecessor_slice(
                                    &mut ext,
                                    &prev_buf[1..1 + prev_n],
                                    prev_b,
                                    b0,
                                    n,
                                );
                                &ext
                            };
                            let s_row = &mut self.sums_band[o - self.off0..o - self.off0 + n];
                            prev_min = sgm_band_single_dir::<V::I16, true>(
                                self.cost,
                                o,
                                n,
                                prev_slice,
                                out_buf,
                                s_row,
                                p1v,
                                <V::I16 as I16x>::splat(d0),
                                max_v,
                                lane_idx,
                            );
                            prev_b = b0;
                            prev_n = n;
                            at_border = false;
                            prev_is_a = !prev_is_a;
                        }

                        // Right-to-left (add into `sums_band`).
                        prev_min = 0;
                        prev_b = 0;
                        prev_n = 0;
                        at_border = true;
                        prev_is_a = true;
                        for x in (0..self.width).rev() {
                            let pix = row_base + x;
                            let (b0, n) = (self.bands.base[pix], usize::from(self.bands.len[pix]));
                            if n == 0 {
                                prev_min = 0;
                                prev_b = b0;
                                prev_n = 0;
                                at_border = false;
                                continue;
                            }
                            let o = self.bands.off[pix];
                            let (prev_buf, out_buf) = if prev_is_a {
                                (&buf_a[..], &mut buf_b[..])
                            } else {
                                (&buf_b[..], &mut buf_a[..])
                            };
                            let d0 = (i32::from(prev_min) + self.p2) as i16;
                            let prev_slice: &[i16] = if at_border {
                                frame_predecessor_slice(&mut ext, &zeros[..n], b0, b0, n);
                                &ext
                            } else if prev_b == b0 && prev_n == n {
                                prev_buf
                            } else {
                                frame_predecessor_slice(
                                    &mut ext,
                                    &prev_buf[1..1 + prev_n],
                                    prev_b,
                                    b0,
                                    n,
                                );
                                &ext
                            };
                            let s_row = &mut self.sums_band[o - self.off0..o - self.off0 + n];
                            prev_min = sgm_band_single_dir::<V::I16, false>(
                                self.cost,
                                o,
                                n,
                                prev_slice,
                                out_buf,
                                s_row,
                                p1v,
                                <V::I16 as I16x>::splat(d0),
                                max_v,
                                lane_idx,
                            );
                            prev_b = b0;
                            prev_n = n;
                            at_border = false;
                            prev_is_a = !prev_is_a;
                        }
                    }
                }
            }
            let _ = dispatch(HJob {
                cost,
                bands,
                width,
                y0,
                y1,
                off0,
                p1,
                p2,
                sums_band,
            });
        });
    }

    // 2. Vertical passes (`T->B` + `B->T`) in parallel across column strips,
    // reusing `bwd_sums` for per-strip vertical outputs and `scratch.rows`/`minima`
    // for per-strip double-buffered row states (zero steady-state heap allocations).
    let num_strips = threads.min(MAX_PARTS).min(width);
    let strip_cols = width.div_ceil(num_strips);
    let mut strip_x = [(0usize, 0usize); MAX_PARTS];
    let mut strip_totals = [0usize; MAX_PARTS];
    let mut strip_hband_start = [[0usize; MAX_PARTS]; MAX_PARTS];
    let mut strip_count = 0usize;
    for s in 0..num_strips {
        let x0 = s * strip_cols;
        if x0 >= width {
            break;
        }
        let x1 = (x0 + strip_cols).min(width);
        strip_x[strip_count] = (x0, x1);
        strip_count += 1;
    }
    for b in 0..hband_count {
        let (y0, y1, _) = hband_ranges[b];
        for s in 0..strip_count {
            strip_hband_start[s][b] = strip_totals[s];
            let (x0, x1) = strip_x[s];
            let mut acc = 0usize;
            for y in y0..y1 {
                let row = y * width;
                for x in x0..x1 {
                    acc += usize::from(bands.len[row + x]);
                }
            }
            strip_totals[s] += acc;
        }
    }

    let framed = bands.stride + 2 + BAND_SIMD_PAD;
    scratch.rows[0].resize(width * framed, 0);
    scratch.rows[1].resize(width * framed, 0);
    scratch.minima[0].resize(width, 0);

    type VStrip<'a> = (
        usize,
        usize,
        &'a mut [i16],
        &'a mut [i16],
        &'a mut [i16],
        &'a mut [i16],
    );
    let mut vstrips: [Option<VStrip<'_>>; MAX_PARTS] = Default::default();
    let mut strip_base_off = [0usize; MAX_PARTS];
    {
        let mut rem_bwd = bwd_sums.as_mut_slice();
        let [r0, r1] = &mut scratch.rows;
        let mut rem_r0 = &mut r0[..width * framed];
        let mut rem_r1 = &mut r1[..width * framed];
        let mut rem_min = &mut scratch.minima[0][..width];
        let mut bwd_pos = 0usize;
        for s in 0..strip_count {
            let (x0, x1) = strip_x[s];
            let w_s = x1 - x0;
            let (sb, rest_b) = rem_bwd.split_at_mut(strip_totals[s]);
            rem_bwd = rest_b;
            let (sr0, rest_r0) = rem_r0.split_at_mut(w_s * framed);
            rem_r0 = rest_r0;
            let (sr1, rest_r1) = rem_r1.split_at_mut(w_s * framed);
            rem_r1 = rest_r1;
            let (smin, rest_min) = rem_min.split_at_mut(w_s);
            rem_min = rest_min;
            strip_base_off[s] = bwd_pos;
            bwd_pos += strip_totals[s];
            vstrips[s] = Some((x0, x1, sb, sr0, sr1, smin));
        }
    }

    vstrips[..strip_count].par_iter_mut().for_each(|slot| {
        let Some((x0, x1, strip_buf, row_a, row_b, prev_mins)) = slot.take() else {
            return;
        };
        struct VJob<'a, 'b> {
            cost: &'a [u8],
            bands: &'a Bands<'b>,
            width: usize,
            height: usize,
            framed: usize,
            x0: usize,
            x1: usize,
            p1: i32,
            p2: i32,
            strip_buf: &'a mut [i16],
            row_a: &'a mut [i16],
            row_b: &'a mut [i16],
            prev_mins: &'a mut [i16],
        }
        impl U8Kernel for VJob<'_, '_> {
            type Output = ();
            #[inline(always)]
            fn run<V: U8x>(self) {
                let p1v = <V::I16 as I16x>::splat(self.p1 as i16);
                let max_v = <V::I16 as I16x>::splat(MAX_COST);
                let lane_idx = <V::I16 as I16x>::load(&LANE_IDX_I16);
                let zeros = [0i16; MAX_STRIDE];
                let mut ext = [MAX_COST; MAX_SLICE];
                let strip_w = self.x1 - self.x0;
                let framed = self.framed;

                // Top-to-bottom (overwrite `strip_buf` sequentially).
                let mut pos = 0usize;
                let mut prev_is_a = true;
                for y in 0..self.height {
                    let row_base = y * self.width;
                    let (prev_row, curr_row): (&[i16], &mut [i16]) = if prev_is_a {
                        (self.row_a, self.row_b)
                    } else {
                        (self.row_b, self.row_a)
                    };
                    for dx in 0..strip_w {
                        let x = self.x0 + dx;
                        let pix = row_base + x;
                        let (b0, n) = (self.bands.base[pix], usize::from(self.bands.len[pix]));
                        if n == 0 {
                            self.prev_mins[dx] = 0;
                            continue;
                        }
                        let o = self.bands.off[pix];
                        let slot_off = dx * framed;
                        let (d2, prev_slice): (i16, &[i16]) = if y == 0 {
                            frame_predecessor_slice(&mut ext, &zeros[..n], b0, b0, n);
                            (self.p2 as i16, &ext)
                        } else {
                            let fp = (y - 1) * self.width + x;
                            let pb = self.bands.base[fp];
                            let pn = usize::from(self.bands.len[fp]);
                            let d2 = (i32::from(self.prev_mins[dx]) + self.p2) as i16;
                            if pb == b0 && pn == n {
                                (d2, &prev_row[slot_off..slot_off + framed])
                            } else {
                                frame_predecessor_slice(
                                    &mut ext,
                                    &prev_row[slot_off + 1..slot_off + 1 + pn],
                                    pb,
                                    b0,
                                    n,
                                );
                                (d2, &ext)
                            }
                        };
                        let s_row = &mut self.strip_buf[pos..pos + n];
                        self.prev_mins[dx] = sgm_band_single_dir::<V::I16, true>(
                            self.cost,
                            o,
                            n,
                            prev_slice,
                            &mut curr_row[slot_off..slot_off + framed],
                            s_row,
                            p1v,
                            <V::I16 as I16x>::splat(d2),
                            max_v,
                            lane_idx,
                        );
                        pos += n;
                    }
                    prev_is_a = !prev_is_a;
                }

                // Bottom-to-top (walk reverse so `pos -= n` hits the exact pixel in `strip_buf`).
                prev_is_a = true;
                for y in (0..self.height).rev() {
                    let row_base = y * self.width;
                    let (prev_row, curr_row): (&[i16], &mut [i16]) = if prev_is_a {
                        (self.row_a, self.row_b)
                    } else {
                        (self.row_b, self.row_a)
                    };
                    for dx in (0..strip_w).rev() {
                        let x = self.x0 + dx;
                        let pix = row_base + x;
                        let (b0, n) = (self.bands.base[pix], usize::from(self.bands.len[pix]));
                        if n == 0 {
                            self.prev_mins[dx] = 0;
                            continue;
                        }
                        pos -= n;
                        let o = self.bands.off[pix];
                        let slot_off = dx * framed;
                        let (d2, prev_slice): (i16, &[i16]) = if y + 1 == self.height {
                            frame_predecessor_slice(&mut ext, &zeros[..n], b0, b0, n);
                            (self.p2 as i16, &ext)
                        } else {
                            let fp = (y + 1) * self.width + x;
                            let pb = self.bands.base[fp];
                            let pn = usize::from(self.bands.len[fp]);
                            let d2 = (i32::from(self.prev_mins[dx]) + self.p2) as i16;
                            if pb == b0 && pn == n {
                                (d2, &prev_row[slot_off..slot_off + framed])
                            } else {
                                frame_predecessor_slice(
                                    &mut ext,
                                    &prev_row[slot_off + 1..slot_off + 1 + pn],
                                    pb,
                                    b0,
                                    n,
                                );
                                (d2, &ext)
                            }
                        };
                        let s_row = &mut self.strip_buf[pos..pos + n];
                        self.prev_mins[dx] = sgm_band_single_dir::<V::I16, false>(
                            self.cost,
                            o,
                            n,
                            prev_slice,
                            &mut curr_row[slot_off..slot_off + framed],
                            s_row,
                            p1v,
                            <V::I16 as I16x>::splat(d2),
                            max_v,
                            lane_idx,
                        );
                    }
                    prev_is_a = !prev_is_a;
                }
            }
        }
        let _ = dispatch(VJob {
            cost,
            bands,
            width,
            height,
            framed,
            x0,
            x1,
            p1,
            p2,
            strip_buf,
            row_a,
            row_b,
            prev_mins,
        });
    });

    // 3. Merge per-strip vertical sums into horizontal `sums` in parallel across row bands.
    let mut merge_bands: [Option<HBand<'_>>; MAX_PARTS] = Default::default();
    {
        let mut rem = sums.as_mut_slice();
        let mut consumed = 0usize;
        for b in 0..hband_count {
            let (y0, y1, off0) = hband_ranges[b];
            let off1 = if y1 < height {
                bands.off[y1 * width]
            } else {
                bands.total
            };
            let take = off1.saturating_sub(consumed);
            let (slice, rest) = rem.split_at_mut(take);
            rem = rest;
            consumed = off1;
            merge_bands[b] = Some((y0, y1, off0, slice));
        }
    }
    let bwd_slice = bwd_sums.as_slice();
    merge_bands[..hband_count]
        .par_iter_mut()
        .enumerate()
        .for_each(|(b, slot)| {
            let Some((y0, y1, off0, sums_band)) = slot.take() else {
                return;
            };
            let mut cursors = [0usize; MAX_PARTS];
            for s in 0..strip_count {
                cursors[s] = strip_base_off[s] + strip_hband_start[s][b];
            }
            for y in y0..y1 {
                let row = y * width;
                for s in 0..strip_count {
                    let (x0, x1) = strip_x[s];
                    let mut c = cursors[s];
                    for x in x0..x1 {
                        let pix = row + x;
                        let n = usize::from(bands.len[pix]);
                        if n == 0 {
                            continue;
                        }
                        let dst = &mut sums_band[bands.off[pix] - off0..bands.off[pix] - off0 + n];
                        let src = &bwd_slice[c..c + n];
                        for (d, &v) in dst.iter_mut().zip(src) {
                            *d = d.saturating_add(v);
                        }
                        c += n;
                    }
                    cursors[s] = c;
                }
            }
        });

    true
}

/// 4-thread fused SIMD parallel banded aggregation for [`SgmPaths::Eight`]:
/// runs `fwd AXES` (`L→R + T→B`), `bwd AXES` (`R→L + B→T`), `fwd DIAGS`
/// (`TL→BR + TR→BL`), and `bwd DIAGS` (`BR→TL + BL→TR`) simultaneously on 4
/// Rayon workers (2 fused SIMD directions per worker, single sequential read
/// of `cost`), then sums the 4 buffers in parallel. Bit-for-bit identical to
/// [`aggregate_band_rows_scalar`] for all `p1, p2 in 0..=LANE_PENALTY_MAX`,
/// with zero steady-state allocations and zero `unsafe`.
#[cfg(all(
    feature = "rayon",
    any(feature = "simd", feature = "x86", feature = "neon")
))]
#[allow(clippy::too_many_arguments)]
pub(crate) fn aggregate_band_eight_parallel(
    cost: &[u8],
    bands: &Bands<'_>,
    width: usize,
    height: usize,
    p1: i32,
    p2: i32,
    fwd_rows: &mut BandRows,
    bwd_rows: &mut BandRows,
    diag_fwd_rows: &mut BandRows,
    diag_bwd_rows: &mut BandRows,
    sums: &mut Vec<i16>,
    bwd_sums: &mut Vec<i16>,
    diag_fwd_sums: &mut Vec<i16>,
    diag_bwd_sums: &mut Vec<i16>,
) -> bool {
    use rayon::prelude::*;

    if !(0..=LANE_PENALTY_MAX).contains(&p1)
        || !(0..=LANE_PENALTY_MAX).contains(&p2)
        || bands.stride == 0
        || width == 0
        || height == 0
        || rayon::current_num_threads() < 4
    {
        return false;
    }

    let total = bands.total;
    sums.resize(total, 0);
    bwd_sums.resize(total, 0);
    diag_fwd_sums.resize(total, 0);
    diag_bwd_sums.resize(total, 0);

    rayon::join(
        || {
            rayon::join(
                || {
                    crate::vector::aggregate_band_rows_dir(
                        cost,
                        bands,
                        width,
                        height,
                        Directions::AXES,
                        p1,
                        p2,
                        fwd_rows,
                        sums,
                        0,
                        height,
                        true,
                    );
                },
                || {
                    crate::vector::aggregate_band_rows_dir(
                        cost,
                        bands,
                        width,
                        height,
                        Directions::AXES,
                        p1,
                        p2,
                        bwd_rows,
                        bwd_sums,
                        height,
                        2 * height,
                        true,
                    );
                },
            );
        },
        || {
            rayon::join(
                || {
                    crate::vector::aggregate_band_rows_dir(
                        cost,
                        bands,
                        width,
                        height,
                        Directions::DIAGS,
                        p1,
                        p2,
                        diag_fwd_rows,
                        diag_fwd_sums,
                        0,
                        height,
                        true,
                    );
                },
                || {
                    crate::vector::aggregate_band_rows_dir(
                        cost,
                        bands,
                        width,
                        height,
                        Directions::DIAGS,
                        p1,
                        p2,
                        diag_bwd_rows,
                        diag_bwd_sums,
                        height,
                        2 * height,
                        true,
                    );
                },
            );
        },
    );

    let chunk = (total / (rayon::current_num_threads() * 2)).max(4096);
    sums.par_chunks_mut(chunk)
        .zip(bwd_sums.par_chunks(chunk))
        .zip(diag_fwd_sums.par_chunks(chunk))
        .zip(diag_bwd_sums.par_chunks(chunk))
        .for_each(|(((dst, b), df), db)| {
            for i in 0..dst.len() {
                dst[i] = dst[i]
                    .saturating_add(b[i])
                    .saturating_add(df[i])
                    .saturating_add(db[i]);
            }
        });

    true
}

/// Frames `prev` (`prev_base..prev_base + prev.len()`) into fixed stack slice
/// `ext[0..n + 2 + BAND_SIMD_PAD]` for window `base..base + n`.
#[cfg(all(
    feature = "rayon",
    any(feature = "simd", feature = "x86", feature = "neon")
))]
#[inline(always)]
fn frame_predecessor_slice(ext: &mut [i16], prev: &[i16], prev_base: i32, base: i32, n: usize) {
    let total = n + 2 + BAND_SIMD_PAD;
    ext[..total].fill(MAX_COST);
    let shift = prev_base - base + 1;
    let start = shift.max(0);
    let end = (shift + prev.len() as i32).min((n + 2) as i32);
    if start < end {
        let (start, end) = (start as usize, end as usize);
        let from = (start as i32 - shift) as usize;
        ext[start..end].copy_from_slice(&prev[from..from + end - start]);
    }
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

    #[cfg(all(
        feature = "rayon",
        any(feature = "simd", feature = "x86", feature = "neon")
    ))]
    #[test]
    fn parallel_four_matches_scalar_bands() {
        let mut seed = 0x1234_5678_9abc_def0u64;
        for round in 0..24 {
            let w = 32 + (lcg(&mut seed) % 65) as usize;
            let h = 32 + (lcg(&mut seed) % 41) as usize;
            let labels = 1 + (lcg(&mut seed) % 64) as usize;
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
            let mut scalar_rows = BandRows::default();
            let mut scalar = Vec::new();
            aggregate_band_rows_scalar(
                &cost,
                &bands,
                w,
                h,
                SgmPaths::Four,
                p1,
                p2,
                &mut scalar_rows,
                &mut scalar,
                0,
                2 * h,
            );
            let mut par_scratch = BandRows::default();
            let mut par_sums = Vec::new();
            let mut par_bwd = Vec::new();
            let ran = aggregate_band_four_parallel(
                &cost,
                &bands,
                w,
                h,
                p1,
                p2,
                &mut par_scratch,
                &mut par_sums,
                &mut par_bwd,
            );
            assert!(ran, "expected parallel four to run on round {round}");
            assert_eq!(
                scalar, par_sums,
                "round {round}: w {w} h {h} labels {labels} p1 {p1} p2 {p2}"
            );
        }
    }

    #[cfg(all(
        feature = "rayon",
        any(feature = "simd", feature = "x86", feature = "neon")
    ))]
    #[test]
    fn parallel_eight_matches_scalar_bands() {
        let mut seed = 0x517c_c1b7_2722_0a95u64;
        for round in 0..16 {
            let w = 16 + (lcg(&mut seed) % 64) as usize;
            let h = 16 + (lcg(&mut seed) % 48) as usize;
            let labels = 4 + (lcg(&mut seed) % 48) as usize;
            let p1 = (lcg(&mut seed) % 256) as i32;
            let p2 = (lcg(&mut seed) % (LANE_PENALTY_MAX as u64 + 1)) as i32;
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
            let mut scalar_rows = BandRows::default();
            let mut scalar = Vec::new();
            aggregate_band_rows_scalar(
                &cost,
                &bands,
                w,
                h,
                SgmPaths::Eight,
                p1,
                p2,
                &mut scalar_rows,
                &mut scalar,
                0,
                2 * h,
            );
            let mut r0 = BandRows::default();
            let mut r1 = BandRows::default();
            let mut r2 = BandRows::default();
            let mut r3 = BandRows::default();
            let mut s0 = Vec::new();
            let mut s1 = Vec::new();
            let mut s2 = Vec::new();
            let mut s3 = Vec::new();
            let ran = aggregate_band_eight_parallel(
                &cost, &bands, w, h, p1, p2, &mut r0, &mut r1, &mut r2, &mut r3, &mut s0, &mut s1,
                &mut s2, &mut s3,
            );
            if rayon::current_num_threads() >= 4 {
                assert!(ran, "expected parallel eight to run on round {round}");
                assert_eq!(
                    scalar, s0,
                    "round {round}: w {w} h {h} labels {labels} p1 {p1} p2 {p2}"
                );
            }
        }
    }
}
