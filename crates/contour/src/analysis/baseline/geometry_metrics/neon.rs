#![allow(unsafe_code)]

//! AArch64 NEON kernels for the Douglas-Peucker farthest-point scan and the
//! edge-length sum of an open polyline. The scalar references are
//! `farthest_from_line` and `open_path_length` in the parent module.
//! Written, untested on board.
//!
//! Both read four points per load (`ld2` splits x and y). Every operation
//! is the scalar one in IEEE single precision (round to nearest, no fused
//! multiply-add; AArch64 NEON keeps subnormals), so each lane gives the
//! scalar value: the scan keeps each lane's first maximum with a strict `>`
//! select and the parent's lane merge picks the first index overall; the
//! path length takes four edge roots at once (`fsqrt` is exact) and adds
//! them to the running sum one by one in order, as the scalar fold does.

use crate::PointI;
use core::arch::aarch64::*;

/// The kernels read a point as two `i32` at offsets 0 and 4.
const _: () = assert!(
    core::mem::size_of::<PointI>() == 8
        && core::mem::offset_of!(PointI, x) == 0
        && core::mem::offset_of!(PointI, y) == 4
);

/// The largest squared numerator `|dy * x - dx * y + line_term|^2` and the
/// first index reaching it (0 while none is above zero), over the points
/// before the returned count; the caller scans the rest. Groups of
/// eight go to lanes by index modulo 8; with four or more points the rest
/// are read as four more lanes, the last of them overlapping points already
/// read so the four end at the last point, and the count is every point.
///
/// Each lane sees its points in ascending index order and keeps the first
/// of its maxima, so the lane holding the overall maximum's first index
/// reports it and every other lane at that maximum reports a later index
/// (a point read twice reports one index twice): the lowest index among
/// the lanes at the maximum, as the lanes are merged here, is the scalar
/// scan's.
pub(super) fn farthest_lanes(
    points: &[PointI],
    dx: f32,
    dy: f32,
    line_term: f32,
) -> (f32, usize, usize) {
    // SAFETY: NEON is part of the AArch64 base ISA; the kernel reads only
    // whole groups of eight points inside `points`.
    unsafe { farthest_scan(points, dx, dy, line_term) }
}

#[target_feature(enable = "neon")]
unsafe fn farthest_scan(
    points: &[PointI],
    dx: f32,
    dy: f32,
    line_term: f32,
) -> (f32, usize, usize) {
    let len = points.len();
    let mut consumed = len / 8 * 8;
    unsafe {
        let (dx, dy, term) = (vdupq_n_f32(dx), vdupq_n_f32(dy), vdupq_n_f32(line_term));
        let numerator_sq = |at: *const i32| {
            let xy = vld2q_s32(at);
            let x = vcvtq_f32_s32(xy.0);
            let y = vcvtq_f32_s32(xy.1);
            let numerator = vabsq_f32(vaddq_f32(
                vsubq_f32(vmulq_f32(dy, x), vmulq_f32(dx, y)),
                term,
            ));
            vmulq_f32(numerator, numerator)
        };
        let (mut max_low, mut max_high) = (vdupq_n_f32(0.0), vdupq_n_f32(0.0));
        let (mut index_low, mut index_high) = (vdupq_n_u32(0), vdupq_n_u32(0));
        const START: [u32; 4] = [0, 1, 2, 3];
        let mut at_low = vld1q_u32(START.as_ptr());
        let mut at_high = vaddq_u32(at_low, vdupq_n_u32(4));
        let step = vdupq_n_u32(8);
        let base = points.as_ptr().cast::<i32>();
        for group in 0..points.len() / 8 {
            let low = numerator_sq(base.add(group * 16));
            let high = numerator_sq(base.add(group * 16 + 8));
            let above_low = vcgtq_f32(low, max_low);
            let above_high = vcgtq_f32(high, max_high);
            max_low = vbslq_f32(above_low, low, max_low);
            max_high = vbslq_f32(above_high, high, max_high);
            index_low = vbslq_u32(above_low, at_low, index_low);
            index_high = vbslq_u32(above_high, at_high, index_high);
            at_low = vaddq_u32(at_low, step);
            at_high = vaddq_u32(at_high, step);
        }
        // The rest, four lanes at a time on the low lanes: first the next
        // four whole points, then the last four (overlapping), whose lane
        // indices still rise past every index those lanes hold.
        if len >= 4 && consumed < len {
            let mut fold = |start: usize| {
                let value = numerator_sq(base.add(start * 2));
                let at = vaddq_u32(vld1q_u32(START.as_ptr()), vdupq_n_u32(start as u32));
                let above = vcgtq_f32(value, max_low);
                max_low = vbslq_f32(above, value, max_low);
                index_low = vbslq_u32(above, at, index_low);
            };
            if len - consumed > 4 {
                fold(consumed);
            }
            fold(len - 4);
            consumed = len;
        }
        // The maximum over the lanes, then the lowest index among the lanes
        // holding it; with no value above zero the index is 0.
        let max = vmaxvq_f32(vmaxq_f32(max_low, max_high));
        let at_max = vdupq_n_f32(max);
        let none = vdupq_n_u32(u32::MAX);
        let index = vminvq_u32(vminq_u32(
            vbslq_u32(vceqq_f32(max_low, at_max), index_low, none),
            vbslq_u32(vceqq_f32(max_high, at_max), index_high, none),
        ));
        if max > 0.0 {
            (max, index as usize, consumed)
        } else {
            (0.0, 0, consumed)
        }
    }
}

/// The sum of the edge lengths of an open polyline, added in order from
/// `0.0`: the scalar fold's sum, bit for bit.
pub(super) fn open_path_length(points: &[PointI]) -> f32 {
    // SAFETY: NEON is part of the AArch64 base ISA; the kernel reads only
    // points inside `points`.
    unsafe { path_scan(points) }
}

#[target_feature(enable = "neon")]
unsafe fn path_scan(points: &[PointI]) -> f32 {
    let edges = points.len().saturating_sub(1);
    let groups = edges / 4;
    let mut sum = 0.0f32;
    unsafe {
        let base = points.as_ptr().cast::<i32>();
        for group in 0..groups {
            // Points 4g..4g+4 and 4g+1..4g+5: edges 4g..4g+4.
            let from = vld2q_s32(base.add(group * 8));
            let to = vld2q_s32(base.add(group * 8 + 2));
            // |dx| and |dy| as u32 (exact for any two i32s), then to f32:
            // the squares of the scalar's rounded i64 differences.
            let dx = vcvtq_f32_u32(vreinterpretq_u32_s32(vabdq_s32(from.0, to.0)));
            let dy = vcvtq_f32_u32(vreinterpretq_u32_s32(vabdq_s32(from.1, to.1)));
            let length = vsqrtq_f32(vaddq_f32(vmulq_f32(dx, dx), vmulq_f32(dy, dy)));
            sum += vgetq_lane_f32::<0>(length);
            sum += vgetq_lane_f32::<1>(length);
            sum += vgetq_lane_f32::<2>(length);
            sum += vgetq_lane_f32::<3>(length);
        }
    }
    for pair in points[groups * 4..].windows(2) {
        sum += super::distance(pair[0], pair[1]);
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::super::{farthest_from_line, open_path_length};
    use crate::PointI;
    use alloc::vec::Vec;

    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }

        fn coord(&mut self, span: u64) -> i32 {
            (self.next() % span) as i32 - (span / 2) as i32
        }
    }

    /// The scalar one-scan reference: strict `>` keeps the first maximum.
    fn reference(points: &[PointI], dx: f32, dy: f32, line_term: f32) -> (f32, usize) {
        let mut max = 0.0f32;
        let mut index = 0usize;
        for (i, p) in points.iter().enumerate() {
            let numerator = ((dy * p.x as f32) - (dx * p.y as f32) + line_term).abs();
            let value = numerator * numerator;
            if value > max {
                max = value;
                index = i;
            }
        }
        (max, index)
    }

    /// The farthest-point scan with the NEON lanes (every length's lane
    /// groups and remainder) against one strict-`>` scan, ties included.
    #[test]
    fn neon_farthest_matches_the_scalar_scan() {
        crate::accel::conform(
            "eidos.contour.approximate_douglas_peucker",
            daedalus_accel::Backend::Neon64,
            || {
                let mut rng = Rng(0x4d59_5dd1_2f0b_7a13);
                for len in (0usize..=27).chain([33, 100, 257, 1000]) {
                    for round in 0..40 {
                        // Coarse coordinates make ties common.
                        let span = if round % 2 == 0 { 6 } else { 4000 };
                        let points: Vec<PointI> = (0..len)
                            .map(|_| PointI {
                                x: rng.coord(span),
                                y: rng.coord(span),
                            })
                            .collect();
                        let dx = rng.coord(span) as f32;
                        let dy = rng.coord(span) as f32;
                        let line_term = rng.coord(span * 3) as f32;
                        let want = reference(&points, dx, dy, line_term);
                        let got = farthest_from_line(&points, dx, dy, line_term);
                        assert_eq!(got.0.to_bits(), want.0.to_bits(), "len={len} round={round}");
                        assert_eq!(got.1, want.1, "len={len} round={round}");
                    }
                }
                let zeros = alloc::vec![PointI { x: 0, y: 0 }; 37];
                assert_eq!(farthest_from_line(&zeros, 0.0, 0.0, 0.0), (0.0, 0));
            },
        );
    }

    /// The path length with the NEON roots against the edges added in order.
    #[test]
    fn neon_path_length_matches_the_ordered_scalar_sum() {
        crate::accel::conform(
            "eidos.contour.contour_perimeter",
            daedalus_accel::Backend::Neon64,
            || {
                let mut rng = Rng(0x0bad_5eed_1234_5679);
                for len in [
                    0usize, 1, 2, 3, 4, 5, 6, 7, 8, 9, 15, 16, 17, 33, 100, 257, 1000,
                ] {
                    for round in 0..30 {
                        let span = if round % 2 == 0 { 40 } else { 60_000 };
                        let points: Vec<PointI> = (0..len)
                            .map(|_| PointI {
                                x: rng.coord(span),
                                y: rng.coord(span),
                            })
                            .collect();
                        let mut want = 0.0f32;
                        for pair in points.windows(2) {
                            let dx = (pair[0].x - pair[1].x) as f32;
                            let dy = (pair[0].y - pair[1].y) as f32;
                            want += (dx * dx + dy * dy).sqrt();
                        }
                        let got = open_path_length(&points);
                        assert_eq!(got.to_bits(), want.to_bits(), "len={len} round={round}");
                    }
                }
            },
        );
    }
}
