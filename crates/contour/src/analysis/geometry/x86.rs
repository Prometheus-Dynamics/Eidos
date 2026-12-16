#![allow(unsafe_code)]

//! x86_64 AVX2 form of the two passes of `extreme_indices_scalar`: the
//! extremes of x, y, x + y and x - y (saturating, as the scalar
//! `saturating_add` / `saturating_sub`; AVX2 has no 32-bit saturating add,
//! so the lanes clamp on signed overflow), then the first index reaching
//! each. Eight points a step; the remainder after the last group of eight
//! runs the scalar steps. Integer only, so the indices are the scalar ones.
//! `None` on a CPU without AVX2, where the caller runs the scalar passes.

use crate::PointI;
use core::arch::x86_64::*;

/// The kernel reads a point as two `i32` at offsets 0 and 4.
const _: () = assert!(
    core::mem::size_of::<PointI>() == 8
        && core::mem::offset_of!(PointI, x) == 0
        && core::mem::offset_of!(PointI, y) == 4
);

#[cfg(not(test))]
#[inline]
fn avx2() -> bool {
    eidos_core::x86_feature_detected!("avx2")
}

/// `[min x, max x, min y, max y, min x+y, max x+y, min x-y, max x-y]` first
/// indices, as `extreme_indices_scalar`; `None` without AVX2.
pub(super) fn extreme_indices(points: &[PointI]) -> Option<[u32; 8]> {
    if !avx2() {
        return None;
    }
    // SAFETY: AVX2 is present (checked above); the kernel reads only whole
    // groups of eight points inside `points`.
    Some(unsafe { scan(points) })
}

/// `a + b` saturated to the `i32` range, per lane.
#[inline]
#[target_feature(enable = "avx2")]
fn saturating_add(a: __m256i, b: __m256i) -> __m256i {
    let sum = _mm256_add_epi32(a, b);
    // Overflow: both operands have the sign the sum lacks.
    let overflow = _mm256_srai_epi32::<31>(_mm256_and_si256(
        _mm256_xor_si256(a, sum),
        _mm256_xor_si256(b, sum),
    ));
    // The bound on a's side: i32::MAX for a >= 0, i32::MIN below.
    let bound = _mm256_xor_si256(_mm256_srai_epi32::<31>(a), _mm256_set1_epi32(i32::MAX));
    _mm256_blendv_epi8(sum, bound, overflow)
}

/// `a - b` saturated to the `i32` range, per lane.
#[inline]
#[target_feature(enable = "avx2")]
fn saturating_sub(a: __m256i, b: __m256i) -> __m256i {
    let difference = _mm256_sub_epi32(a, b);
    // Overflow: the operands' signs differ and the result's is not a's.
    let overflow = _mm256_srai_epi32::<31>(_mm256_and_si256(
        _mm256_xor_si256(a, b),
        _mm256_xor_si256(a, difference),
    ));
    let bound = _mm256_xor_si256(_mm256_srai_epi32::<31>(a), _mm256_set1_epi32(i32::MAX));
    _mm256_blendv_epi8(difference, bound, overflow)
}

#[inline]
#[target_feature(enable = "avx2")]
fn reduce(v: __m256i, min: bool) -> i32 {
    let lo = _mm256_castsi256_si128(v);
    let hi = _mm256_extracti128_si256::<1>(v);
    if min {
        let m = _mm_min_epi32(lo, hi);
        let m = _mm_min_epi32(m, _mm_shuffle_epi32::<0x4E>(m));
        let m = _mm_min_epi32(m, _mm_shuffle_epi32::<0xB1>(m));
        _mm_cvtsi128_si32(m)
    } else {
        let m = _mm_max_epi32(lo, hi);
        let m = _mm_max_epi32(m, _mm_shuffle_epi32::<0x4E>(m));
        let m = _mm_max_epi32(m, _mm_shuffle_epi32::<0xB1>(m));
        _mm_cvtsi128_si32(m)
    }
}

#[inline]
#[target_feature(enable = "avx2")]
fn reduce_index(v: __m256i) -> u32 {
    let lo = _mm256_castsi256_si128(v);
    let hi = _mm256_extracti128_si256::<1>(v);
    let m = _mm_min_epu32(lo, hi);
    let m = _mm_min_epu32(m, _mm_shuffle_epi32::<0x4E>(m));
    let m = _mm_min_epu32(m, _mm_shuffle_epi32::<0xB1>(m));
    _mm_cvtsi128_si32(m) as u32
}

/// Involution mapping logical corner index `0..8` to the lane order produced
/// by `_mm256_shuffle_ps::<0x88>` / `0xdd` on two 4-point loads.
const CORNER_ORDER: [i32; 8] = [0, 1, 4, 5, 2, 3, 6, 7];

/// The 28 pairs `(i, j)`, `i < j < 8`, in `farthest_extreme_pair` order,
/// padded to 32 lanes (4 AVX2 vectors) with `(0, 0)` dummy lanes (whose
/// identical indices force their distance to 0), with each index remapped
/// through [`CORNER_ORDER`] so a single `vpermd` gathers from `xs`/`ys`/`ids`.
const PAIR_TABLES: ([[i32; 8]; 4], [[i32; 8]; 4]) = {
    let mut a = [0i32; 32];
    let mut b = [0i32; 32];
    let (mut i, mut k) = (0usize, 0usize);
    while i < 8 {
        let mut j = i + 1;
        while j < 8 {
            a[k] = CORNER_ORDER[i];
            b[k] = CORNER_ORDER[j];
            k += 1;
            j += 1;
        }
        i += 1;
    }
    let mut first = [[0i32; 8]; 4];
    let mut second = [[0i32; 8]; 4];
    let mut group = 0;
    while group < 4 {
        let mut lane = 0;
        while lane < 8 {
            first[group][lane] = a[group * 8 + lane];
            second[group][lane] = b[group * 8 + lane];
            lane += 1;
        }
        group += 1;
    }
    (first, second)
};

/// For `farthest_extreme_pair` when the extremes' box has both sides at most
/// `i16::MAX`: every squared distance is at most `2 * 32767^2 < 2^31` and
/// exact in 32-bit lanes. Evaluates all 28 pairs of the eight `corner` points
/// in four branchless AVX2 vectors (a pair of one index twice counting 0);
/// returns the largest squared distance and the first pair position reaching
/// it, or `None` without AVX2.
pub(super) fn extreme_pair_distances(
    corner: &[PointI; 8],
    extrema: &[u32; 8],
) -> Option<(u32, usize)> {
    if !avx2() {
        return None;
    }
    // SAFETY: AVX2 is present (checked above); `corner` and `extrema` have 8 elements.
    Some(unsafe { pair_scan(corner, extrema) })
}

#[target_feature(enable = "avx2")]
unsafe fn pair_scan(corner: &[PointI; 8], extrema: &[u32; 8]) -> (u32, usize) {
    unsafe {
        let base = corner.as_ptr().cast::<i32>();
        let low = _mm256_castsi256_ps(_mm256_loadu_si256(base.cast()));
        let high = _mm256_castsi256_ps(_mm256_loadu_si256(base.add(8).cast()));
        let xs = _mm256_castps_si256(_mm256_shuffle_ps::<0x88>(low, high));
        let ys = _mm256_castps_si256(_mm256_shuffle_ps::<0xdd>(low, high));
        let order = _mm256_loadu_si256(CORNER_ORDER.as_ptr().cast());
        let ids = _mm256_permutevar8x32_epi32(_mm256_loadu_si256(extrema.as_ptr().cast()), order);

        let mut distances = [_mm256_setzero_si256(); 4];
        for group in 0..4 {
            let idx_a = _mm256_loadu_si256(PAIR_TABLES.0[group].as_ptr().cast());
            let idx_b = _mm256_loadu_si256(PAIR_TABLES.1[group].as_ptr().cast());
            let dx = _mm256_sub_epi32(
                _mm256_permutevar8x32_epi32(xs, idx_a),
                _mm256_permutevar8x32_epi32(xs, idx_b),
            );
            let dy = _mm256_sub_epi32(
                _mm256_permutevar8x32_epi32(ys, idx_a),
                _mm256_permutevar8x32_epi32(ys, idx_b),
            );
            let sq = _mm256_add_epi32(_mm256_mullo_epi32(dx, dx), _mm256_mullo_epi32(dy, dy));
            let same = _mm256_cmpeq_epi32(
                _mm256_permutevar8x32_epi32(ids, idx_a),
                _mm256_permutevar8x32_epi32(ids, idx_b),
            );
            distances[group] = _mm256_andnot_si256(same, sq);
        }

        let m01 = _mm256_max_epu32(distances[0], distances[1]);
        let m23 = _mm256_max_epu32(distances[2], distances[3]);
        let m = _mm256_max_epu32(m01, m23);
        let m128 = _mm_max_epu32(_mm256_castsi256_si128(m), _mm256_extracti128_si256::<1>(m));
        let m128 = _mm_max_epu32(m128, _mm_shuffle_epi32::<0x4E>(m128));
        let m128 = _mm_max_epu32(m128, _mm_shuffle_epi32::<0xB1>(m128));
        let max = _mm_cvtsi128_si32(m128) as u32;
        let target = _mm256_set1_epi32(max as i32);

        let m0 = _mm256_movemask_ps(_mm256_castsi256_ps(_mm256_cmpeq_epi32(
            distances[0],
            target,
        ))) as u32;
        let m1 = _mm256_movemask_ps(_mm256_castsi256_ps(_mm256_cmpeq_epi32(
            distances[1],
            target,
        ))) as u32;
        let m2 = _mm256_movemask_ps(_mm256_castsi256_ps(_mm256_cmpeq_epi32(
            distances[2],
            target,
        ))) as u32;
        let m3 = _mm256_movemask_ps(_mm256_castsi256_ps(_mm256_cmpeq_epi32(
            distances[3],
            target,
        ))) as u32;
        let mask = (m0 | (m1 << 8) | (m2 << 16) | (m3 << 24)) & 0x0FFF_FFFF;
        (max, mask.trailing_zeros() as usize)
    }
}

/// Group `group`'s x, y, x + y and x - y lanes (points in `ORDER`).
///
/// # Safety
/// Points `8 group..8 group + 8` are readable at `base`.
#[inline]
#[target_feature(enable = "avx2")]
unsafe fn load(base: *const i32, group: usize) -> [__m256i; 4] {
    unsafe {
        let low = _mm256_castsi256_ps(_mm256_loadu_si256(base.add(group * 16).cast()));
        let high = _mm256_castsi256_ps(_mm256_loadu_si256(base.add(group * 16 + 8).cast()));
        let x = _mm256_castps_si256(_mm256_shuffle_ps::<0x88>(low, high));
        let y = _mm256_castps_si256(_mm256_shuffle_ps::<0xdd>(low, high));
        [x, y, saturating_add(x, y), saturating_sub(x, y)]
    }
}

#[target_feature(enable = "avx2")]
unsafe fn scan(points: &[PointI]) -> [u32; 8] {
    // `load` takes points 0, 1, 4, 5 | 2, 3, 6, 7 of a group.
    const ORDER: [u32; 8] = [0, 1, 4, 5, 2, 3, 6, 7];
    let groups = points.len() / 8;
    let tail = &points[groups * 8..];
    let base = points.as_ptr().cast::<i32>();
    let sum = |point: &PointI| point.x.saturating_add(point.y);
    let difference = |point: &PointI| point.x.saturating_sub(point.y);
    unsafe {
        let mut low = [_mm256_set1_epi32(i32::MAX); 4];
        let mut high = [_mm256_set1_epi32(i32::MIN); 4];
        for group in 0..groups {
            let values = load(base, group);
            for k in 0..4 {
                low[k] = _mm256_min_epi32(low[k], values[k]);
                high[k] = _mm256_max_epi32(high[k], values[k]);
            }
        }
        let mut lows = low.map(|v| reduce(v, true));
        let mut highs = high.map(|v| reduce(v, false));
        for point in tail {
            for (k, value) in [point.x, point.y, sum(point), difference(point)]
                .into_iter()
                .enumerate()
            {
                lows[k] = lows[k].min(value);
                highs[k] = highs[k].max(value);
            }
        }
        let low = [0, 1, 2, 3].map(|k| _mm256_set1_epi32(lows[k]));
        let high = [0, 1, 2, 3].map(|k| _mm256_set1_epi32(highs[k]));
        let none = _mm256_set1_epi32(-1);
        let mut first = [none; 8];
        let mut at = _mm256_loadu_si256(ORDER.as_ptr().cast());
        let step = _mm256_set1_epi32(8);
        for group in 0..groups {
            let values = load(base, group);
            for k in 0..4 {
                let reached_low = _mm256_cmpeq_epi32(values[k], low[k]);
                let reached_high = _mm256_cmpeq_epi32(values[k], high[k]);
                first[2 * k] =
                    _mm256_min_epu32(first[2 * k], _mm256_blendv_epi8(none, at, reached_low));
                first[2 * k + 1] =
                    _mm256_min_epu32(first[2 * k + 1], _mm256_blendv_epi8(none, at, reached_high));
            }
            at = _mm256_add_epi32(at, step);
        }
        let mut out = first.map(|v| reduce_index(v));
        for (offset, point) in tail.iter().enumerate() {
            let index = (groups * 8 + offset) as u32;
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

/// Test builds ask the host CPU: built without `std`, the crate sees only
/// compile-time features and its x86 tests could not reach these kernels
/// (`eidos_accel_conform::host_x86_avx2`).
#[cfg(test)]
fn avx2() -> bool {
    crate::accel::host_x86_avx2()
}

#[cfg(test)]
mod tests {
    use super::extreme_indices;
    use crate::PointI;
    use alloc::vec::Vec;

    /// The two scalar passes (`extreme_indices_scalar` as it reads without
    /// the x86 dispatch at its top).
    fn reference(points: &[PointI]) -> [u32; 8] {
        let sum = |point: &PointI| point.x.saturating_add(point.y);
        let difference = |point: &PointI| point.x.saturating_sub(point.y);
        let mut lows = [i32::MAX; 4];
        let mut highs = [i32::MIN; 4];
        for point in points {
            for (k, value) in [point.x, point.y, sum(point), difference(point)]
                .into_iter()
                .enumerate()
            {
                lows[k] = lows[k].min(value);
                highs[k] = highs[k].max(value);
            }
        }
        let mut first = [u32::MAX; 8];
        for (index, point) in points.iter().enumerate() {
            for (k, value) in [point.x, point.y, sum(point), difference(point)]
                .into_iter()
                .enumerate()
            {
                if value == lows[k] {
                    first[2 * k] = first[2 * k].min(index as u32);
                }
                if value == highs[k] {
                    first[2 * k + 1] = first[2 * k + 1].min(index as u32);
                }
            }
        }
        first
    }

    /// Every length up to 80 (each tail after the groups of eight), then
    /// long contours; small spreads for ties and saturating extremes on
    /// both sides.
    #[test]
    fn x86_extreme_indices_match_the_scalar_passes() {
        assert!(super::avx2(), "the x86 lane runs on AVX2 hosts");
        crate::accel::conform(
            "eidos.contour.contour_area_and_hull",
            daedalus_accel::Backend::X86Avx2,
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
                            // Each coordinate near either end of the range, so
                            // x + y and x - y saturate both ways.
                            let ends = next(4);
                            let end = |high: bool, near: u64| {
                                if high {
                                    i32::MAX - near as i32
                                } else {
                                    i32::MIN + near as i32
                                }
                            };
                            let (nx, ny) = (next(3), next(3));
                            PointI {
                                x: if wide {
                                    end(ends & 1 != 0, nx)
                                } else {
                                    next(spread) as i32 - 1000
                                },
                                y: if wide {
                                    end(ends & 2 != 0, ny)
                                } else {
                                    next(spread) as i32 - 1000
                                },
                            }
                        })
                        .collect();
                    let want = reference(&points);
                    assert_eq!(
                        super::super::extreme_indices_scalar(&points),
                        want,
                        "case {case}"
                    );
                    assert_eq!(
                        extreme_indices(&points),
                        Some(want),
                        "case {case} len {len}"
                    );
                }
            },
        );
    }

    #[test]
    fn x86_extreme_pair_distances_match_scalar() {
        assert!(super::avx2(), "the x86 lane runs on AVX2 hosts");
        let mut state = 0xd1b5_4a32_d192_ed03u64;
        let mut next = |bound: u64| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state % bound
        };
        for case in 0..4000 {
            let mut corner = [PointI { x: 0, y: 0 }; 8];
            let mut extrema = [0u32; 8];
            let spread = match case % 4 {
                0 => 4,
                1 => 300,
                2 => 32_000,
                _ => 1,
            };
            let base_x = next(2000) as i32 - 1000;
            let base_y = next(2000) as i32 - 1000;
            for k in 0..8 {
                corner[k] = PointI {
                    x: base_x + next(spread) as i32,
                    y: base_y + next(spread) as i32,
                };
                extrema[k] = next(if case % 5 == 0 { 4 } else { 16 }) as u32;
            }
            let mut best_dist = 0u32;
            let mut best_pair = 0usize;
            let mut p = 0usize;
            for i in 0..8 {
                for j in (i + 1)..8 {
                    let dist = if extrema[i] == extrema[j] {
                        0
                    } else {
                        let dx = corner[i].x - corner[j].x;
                        let dy = corner[i].y - corner[j].y;
                        (dx * dx + dy * dy) as u32
                    };
                    if dist > best_dist {
                        best_dist = dist;
                        best_pair = p;
                    }
                    p += 1;
                }
            }
            assert_eq!(
                super::extreme_pair_distances(&corner, &extrema),
                Some((best_dist, best_pair)),
                "case {case}"
            );
        }
    }
}
