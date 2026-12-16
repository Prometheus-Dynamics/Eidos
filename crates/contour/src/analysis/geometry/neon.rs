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

/// Byte indices for `vqtbl2q_u8` over eight `u32`: four lanes, lane `l`
/// reading word `w[l]`.
const fn word_bytes(w: [u8; 4]) -> [u8; 16] {
    let mut out = [0u8; 16];
    let mut lane = 0;
    while lane < 4 {
        let mut byte = 0;
        while byte < 4 {
            out[lane * 4 + byte] = w[lane] * 4 + byte as u8;
            byte += 1;
        }
        lane += 1;
    }
    out
}

/// The 28 pairs `(i, j)`, `i < j < 8`, in `farthest_extreme_pair` order, as
/// seven groups of four: the first points' and the second points' byte
/// indices.
const PAIR_TABLES: ([[u8; 16]; 7], [[u8; 16]; 7]) = {
    let mut first = [[0u8; 16]; 7];
    let mut second = [[0u8; 16]; 7];
    let (mut i, mut k) = (0u8, 0usize);
    let mut a = [0u8; 28];
    let mut b = [0u8; 28];
    while i < 8 {
        let mut j = i + 1;
        while j < 8 {
            a[k] = i;
            b[k] = j;
            k += 1;
            j += 1;
        }
        i += 1;
    }
    let mut group = 0;
    while group < 7 {
        let at = group * 4;
        first[group] = word_bytes([a[at], a[at + 1], a[at + 2], a[at + 3]]);
        second[group] = word_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]]);
        group += 1;
    }
    (first, second)
};

/// For `farthest_extreme_pair` when the extremes' box has both sides at
/// most `i16::MAX`: every squared distance is then at most
/// `2 * 32767^2 < 2^31` and exact in 32-bit lanes. The 28 distances of the
/// eight `corner` points, a pair of one index twice counting 0; returns the
/// largest and the position (pair order) of the first pair reaching it.
pub(super) fn extreme_pair_distances(corner: &[PointI; 8], extrema: &[u32; 8]) -> (u32, usize) {
    // SAFETY: NEON is part of the AArch64 base ISA; the kernel reads the
    // eight points and indices whole.
    unsafe { pair_scan(corner, extrema) }
}

#[target_feature(enable = "neon")]
unsafe fn pair_scan(corner: &[PointI; 8], extrema: &[u32; 8]) -> (u32, usize) {
    unsafe {
        let base = corner.as_ptr().cast::<u32>();
        let low = vld2q_u32(base);
        let high = vld2q_u32(base.add(8));
        let xs = uint8x16x2_t(vreinterpretq_u8_u32(low.0), vreinterpretq_u8_u32(high.0));
        let ys = uint8x16x2_t(vreinterpretq_u8_u32(low.1), vreinterpretq_u8_u32(high.1));
        let ids = uint8x16x2_t(
            vreinterpretq_u8_u32(vld1q_u32(extrema.as_ptr())),
            vreinterpretq_u8_u32(vld1q_u32(extrema.as_ptr().add(4))),
        );
        let gather = |table: uint8x16x2_t, index: &[u8; 16]| {
            vreinterpretq_u32_u8(vqtbl2q_u8(table, vld1q_u8(index.as_ptr())))
        };
        let mut distances = [vdupq_n_u32(0); 7];
        for (group, distance) in distances.iter_mut().enumerate() {
            let first = &PAIR_TABLES.0[group];
            let second = &PAIR_TABLES.1[group];
            let dx = vsubq_u32(gather(xs, first), gather(xs, second));
            let dy = vsubq_u32(gather(ys, first), gather(ys, second));
            // Wrapping u32 products equal the i32 ones; the sum is below 2^31.
            let squared = vmlaq_u32(vmulq_u32(dx, dx), dy, dy);
            let same = vceqq_u32(gather(ids, first), gather(ids, second));
            *distance = vbicq_u32(squared, same);
        }
        let mut most = distances[0];
        for distance in &distances[1..] {
            most = vmaxq_u32(most, *distance);
        }
        let max = vmaxvq_u32(most);
        let target = vdupq_n_u32(max);
        let lane = vld1q_u32([0u32, 1, 2, 3].as_ptr());
        let mut first = vdupq_n_u32(u32::MAX);
        for (group, distance) in distances.iter().enumerate() {
            let position = vaddq_u32(lane, vdupq_n_u32(group as u32 * 4));
            let hit = vceqq_u32(*distance, target);
            first = vminq_u32(first, vbslq_u32(hit, position, vdupq_n_u32(u32::MAX)));
        }
        (max, vminvq_u32(first) as usize)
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
