#![allow(unsafe_code)]

//! AArch64 NEON form of the two passes of `extreme_indices_scalar`: the
//! extremes of x, y, x + y and x - y (saturating, as the scalar
//! `saturating_add` / `saturating_sub`), then the first index reaching each.
//! Four points a step (`ld2` splits x and y); the remainder after the last
//! group of four runs the scalar steps. Integer only, so the indices are the
//! scalar ones. Written, untested on board.

use crate::PointI;
use core::arch::aarch64::*;

/// The kernel reads a point as two `i32` at offsets 0 and 4.
const _: () = assert!(
    core::mem::size_of::<PointI>() == 8
        && core::mem::offset_of!(PointI, x) == 0
        && core::mem::offset_of!(PointI, y) == 4
);

/// `[min x, max x, min y, max y, min x+y, max x+y, min x-y, max x-y]` first
/// indices, as `extreme_indices_scalar`.
pub(super) fn extreme_indices(points: &[PointI]) -> [u32; 8] {
    // SAFETY: NEON is part of the AArch64 base ISA; the kernel reads only
    // whole groups of four points inside `points`.
    unsafe { scan(points) }
}

#[target_feature(enable = "neon")]
unsafe fn scan(points: &[PointI]) -> [u32; 8] {
    let groups = points.len() / 4;
    let tail = &points[groups * 4..];
    let base = points.as_ptr().cast::<i32>();
    let sum = |point: &PointI| point.x.saturating_add(point.y);
    let difference = |point: &PointI| point.x.saturating_sub(point.y);
    unsafe {
        let load = |group: usize| {
            let xy = vld2q_s32(base.add(group * 8));
            [xy.0, xy.1, vqaddq_s32(xy.0, xy.1), vqsubq_s32(xy.0, xy.1)]
        };
        let mut low = [vdupq_n_s32(i32::MAX); 4];
        let mut high = [vdupq_n_s32(i32::MIN); 4];
        for group in 0..groups {
            let values = load(group);
            for k in 0..4 {
                low[k] = vminq_s32(low[k], values[k]);
                high[k] = vmaxq_s32(high[k], values[k]);
            }
        }
        let mut lows = low.map(|v| vminvq_s32(v));
        let mut highs = high.map(|v| vmaxvq_s32(v));
        for point in tail {
            for (k, value) in [point.x, point.y, sum(point), difference(point)]
                .into_iter()
                .enumerate()
            {
                lows[k] = lows[k].min(value);
                highs[k] = highs[k].max(value);
            }
        }
        let low = lows.map(|v| vdupq_n_s32(v));
        let high = highs.map(|v| vdupq_n_s32(v));
        let mut first = [vdupq_n_u32(u32::MAX); 8];
        const START: [u32; 4] = [0, 1, 2, 3];
        let mut at = vld1q_u32(START.as_ptr());
        let step = vdupq_n_u32(4);
        let none = vdupq_n_u32(u32::MAX);
        for group in 0..groups {
            let values = load(group);
            for k in 0..4 {
                let reached_low = vceqq_s32(values[k], low[k]);
                let reached_high = vceqq_s32(values[k], high[k]);
                first[2 * k] = vminq_u32(first[2 * k], vbslq_u32(reached_low, at, none));
                first[2 * k + 1] = vminq_u32(first[2 * k + 1], vbslq_u32(reached_high, at, none));
            }
            at = vaddq_u32(at, step);
        }
        let mut out = first.map(|v| vminvq_u32(v));
        for (offset, point) in tail.iter().enumerate() {
            let index = (groups * 4 + offset) as u32;
            for (k, value) in [point.x, point.y, sum(point), difference(point)]
                .into_iter()
                .enumerate()
            {
                if value == lows[k] {
                    out[2 * k] = out[2 * k].min(index);
                }
                if value == highs[k] {
                    out[2 * k + 1] = out[2 * k + 1].min(index);
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::extreme_indices;
    use crate::PointI;
    use alloc::vec::Vec;

    /// Every length up to 80 (each tail after the groups of four), then long
    /// contours; small spreads for ties and a few saturating extremes.
    #[test]
    fn neon_extreme_indices_match_the_scalar_passes() {
        crate::accel::conform(
            "eidos.contour.contour_area_and_hull",
            daedalus_accel::Backend::Neon64,
            || {
                let mut state = 0x9e37_79b9_7f4a_7c15u64;
                let mut next = |bound: u64| {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    state % bound
                };
                for case in 0..3000 {
                    let len = if case < 240 {
                        1 + case % 80
                    } else {
                        1 + next(600) as usize
                    };
                    let points: Vec<PointI> = (0..len)
                        .map(|_| {
                            let spread = if case % 3 == 0 { 5 } else { 2000 };
                            let wide = case % 17 == 0 && next(4) == 0;
                            PointI {
                                x: if wide {
                                    i32::MAX - next(3) as i32
                                } else {
                                    next(spread) as i32 - 1000
                                },
                                y: if wide {
                                    i32::MIN + next(3) as i32
                                } else {
                                    next(spread) as i32 - 1000
                                },
                            }
                        })
                        .collect();
                    let want = super::super::extreme_indices_scalar(&points);
                    assert_eq!(extreme_indices(&points), want, "case {case} len {len}");
                }
            },
        );
    }
}
