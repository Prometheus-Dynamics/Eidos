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

#[inline]
fn avx2() -> bool {
    // Test builds ask the host CPU: built without `std`, the crate sees
    // only compile-time features and its x86 tests could not reach these
    // kernels (`eidos_accel_conform::host_x86_avx2`).
    #[cfg(test)]
    return crate::accel::host_x86_avx2();
    #[cfg(not(test))]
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
    let mut lanes = [0i32; 8];
    // SAFETY: a plain store of eight lanes into an eight-lane array.
    unsafe { _mm256_storeu_si256(lanes.as_mut_ptr().cast(), v) };
    if min {
        lanes.into_iter().min().unwrap_or(i32::MAX)
    } else {
        lanes.into_iter().max().unwrap_or(i32::MIN)
    }
}

#[inline]
#[target_feature(enable = "avx2")]
fn reduce_index(v: __m256i) -> u32 {
    let mut lanes = [0u32; 8];
    // SAFETY: a plain store of eight lanes into an eight-lane array.
    unsafe { _mm256_storeu_si256(lanes.as_mut_ptr().cast(), v) };
    lanes.into_iter().min().unwrap_or(u32::MAX)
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
}
