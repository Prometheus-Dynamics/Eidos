#![allow(unsafe_code)]
//! The FAST row test on AVX2 (32 lanes) and SSE2 (16 lanes).

use alloc::vec::Vec;

#[cfg(target_arch = "x86")]
use core::arch::x86::{
    __m128i, __m256i, _mm_add_epi8, _mm_adds_epu8, _mm_alignr_epi8, _mm_and_si128, _mm_cmpgt_epi8,
    _mm_cvtsi128_si32, _mm_loadu_si128, _mm_max_epu8, _mm_movemask_epi8, _mm_or_si128,
    _mm_set1_epi8, _mm_setzero_si128, _mm_subs_epu8, _mm_xor_si128, _mm256_adds_epu8,
    _mm256_alignr_epi8, _mm256_and_si256, _mm256_castsi256_si128, _mm256_cmpgt_epi8,
    _mm256_extracti128_si256, _mm256_loadu_si256, _mm256_max_epu8, _mm256_min_epu8,
    _mm256_movemask_epi8, _mm256_or_si256, _mm256_set_m128i, _mm256_set1_epi8,
    _mm256_setzero_si256, _mm256_sub_epi8, _mm256_subs_epu8, _mm256_xor_si256,
};
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::{
    __m128i, __m256i, _mm_add_epi8, _mm_adds_epu8, _mm_alignr_epi8, _mm_and_si128, _mm_cmpgt_epi8,
    _mm_cvtsi128_si32, _mm_loadu_si128, _mm_max_epu8, _mm_movemask_epi8, _mm_or_si128,
    _mm_set1_epi8, _mm_setzero_si128, _mm_subs_epu8, _mm_xor_si128, _mm256_adds_epu8,
    _mm256_alignr_epi8, _mm256_and_si256, _mm256_castsi256_si128, _mm256_cmpgt_epi8,
    _mm256_extracti128_si256, _mm256_loadu_si256, _mm256_max_epu8, _mm256_min_epu8,
    _mm256_movemask_epi8, _mm256_or_si256, _mm256_set_m128i, _mm256_set1_epi8,
    _mm256_setzero_si256, _mm256_sub_epi8, _mm256_subs_epu8, _mm256_xor_si256,
};

use super::{FastType, OFFSETS_8, OFFSETS_12, OFFSETS_16, PREFILTER_PAIRS};
use eidos_core::CvBackendKind;

/// A circle's offsets repeated to 16 entries (OpenCV's wrapped table).
const fn wrapped<const P: usize>(offsets: [(i8, i8); P]) -> [(i8, i8); 16] {
    let mut out = [(0, 0); 16];
    let mut k = 0;
    while k < 16 {
        out[k] = offsets[k % P];
        k += 1;
    }
    out
}

const OFFSETS_12_WRAPPED: [(i8, i8); 16] = wrapped(OFFSETS_12);
const OFFSETS_8_WRAPPED: [(i8, i8); 16] = wrapped(OFFSETS_8);

/// Runs `$body` with `$k` bound to the constants `0..24` in turn, so the
/// circle offsets the body indexes fold into the loads.
macro_rules! unrolled_steps {
    ($k:ident, $body:block) => {
        unrolled_steps!(@ $k, $body, 0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23)
    };
    (@ $k:ident, $body:block, $($i:literal)*) => {
        $({
            let $k: usize = $i;
            $body
        })*
    };
}

/// See `simd::row_candidates`: 32-lane blocks with AVX2, then 16-lane
/// blocks; returns the first untested column, the widest backend that ran
/// (scalar when the CPU lacks SSE2) and the column up to which the corners'
/// scores are written into `scores` (the AVX2 blocks score 9-of-16
/// corners).
pub(crate) fn row_candidates(
    rows: &[&[u8]; 7],
    width: usize,
    threshold: u8,
    kind: FastType,
    out: &mut Vec<u32>,
    scores: Option<&mut [u8]>,
) -> (usize, CvBackendKind, usize) {
    let features = eidos_core::detected_x86_features();
    let mut x = 3;
    let mut scored = 3;
    let mut backend = CvBackendKind::Scalar;
    if features.supports(eidos_core::X86Feature::Avx2) {
        // SAFETY: AVX2 is available (checked above).
        x = unsafe {
            match kind {
                FastType::Type9_16 => {
                    row_candidates_avx2::<16>(rows, width, threshold, kind, out, scores)
                }
                FastType::Type7_12 => {
                    row_candidates_avx2::<12>(rows, width, threshold, kind, out, scores)
                }
                FastType::Type5_8 => {
                    row_candidates_avx2::<8>(rows, width, threshold, kind, out, scores)
                }
            }
        };
        if kind == FastType::Type9_16 {
            scored = x;
        }
        backend = CvBackendKind::X86Avx2;
    }
    if features.supports(eidos_core::X86Feature::Sse2) {
        // SAFETY: SSE2 is available (checked above).
        x = unsafe {
            match kind {
                FastType::Type9_16 => {
                    row_candidates_sse2::<16>(rows, width, threshold, kind, out, x)
                }
                FastType::Type7_12 => {
                    row_candidates_sse2::<12>(rows, width, threshold, kind, out, x)
                }
                FastType::Type5_8 => row_candidates_sse2::<8>(rows, width, threshold, kind, out, x),
            }
        };
        if backend == CvBackendKind::Scalar {
            backend = CvBackendKind::X86Sse2;
        }
    }
    (x, backend, scored)
}

/// `P` is `kind`'s circle size, a constant so the offsets fold and the
/// mask loops unroll. The circle points are loaded through the seven row
/// pointers, whose bounds are checked once per row. With `scores`, the
/// 9-of-16 corners' scores are stored too.
#[target_feature(enable = "avx2")]
unsafe fn row_candidates_avx2<const P: usize>(
    rows: &[&[u8]; 7],
    width: usize,
    threshold: u8,
    kind: FastType,
    out: &mut Vec<u32>,
    mut scores: Option<&mut [u8]>,
) -> usize {
    // A run of `P / 2 + 1` on the circle shows within `P + P / 2` steps.
    let steps = P + P / 2;
    // Chosen by the constant `P`, so every offset folds.
    let offsets: &[(i8, i8); 16] = match P {
        16 => &OFFSETS_16,
        12 => &OFFSETS_12_WRAPPED,
        _ => &OFFSETS_8_WRAPPED,
    };
    if rows.iter().any(|row| row.len() < width) {
        return 3;
    }
    let base = rows.map(|row| row.as_ptr());
    let sign = _mm256_set1_epi8(i8::MIN);
    let arc = _mm256_set1_epi8((P / 2) as i8);
    let t = _mm256_set1_epi8(threshold as i8);
    let zero = _mm256_setzero_si256();
    let mut x = 3;
    while x + 32 + 3 <= width {
        // Sign-flipped bytes, so the signed compares order them unsigned.
        let load = |k: usize| {
            let (dx, dy) = offsets[k % 16];
            let start = (x as isize + dx as isize) as usize;
            // SAFETY: `start + 32 <= x + 35 <= width` (`|dx| <= 3`) and every
            // row holds `width` bytes (checked above).
            let v = unsafe {
                _mm256_loadu_si256(base[(3 + dy as isize) as usize].add(start) as *const __m256i)
            };
            _mm256_xor_si256(v, sign)
        };
        // SAFETY: as in `load`, with `dx = 0` and the centre row.
        let v = unsafe { _mm256_loadu_si256(base[3].add(x) as *const __m256i) };
        let hi = _mm256_xor_si256(_mm256_adds_epu8(v, t), sign);
        let lo = _mm256_xor_si256(_mm256_subs_epu8(v, t), sign);
        let side = |k: usize| {
            let c = load(k);
            (_mm256_cmpgt_epi8(c, hi), _mm256_cmpgt_epi8(lo, c))
        };
        // The quick test (see `simd::row_candidates`), per side.
        let (quick_bright, quick_dark) = if kind == FastType::Type9_16 {
            let q = [side(0), side(4), side(8), side(12)];
            let (mut b, mut d) = (zero, zero);
            for i in 0..4 {
                b = _mm256_or_si256(b, _mm256_and_si256(q[i].0, q[(i + 1) % 4].0));
                d = _mm256_or_si256(d, _mm256_and_si256(q[i].1, q[(i + 1) % 4].1));
            }
            (b, d)
        } else {
            let (a, b) = (side(0), side(8));
            (_mm256_or_si256(a.0, b.0), _mm256_or_si256(a.1, b.1))
        };
        let (any_bright, any_dark) = (
            _mm256_movemask_epi8(quick_bright) != 0,
            _mm256_movemask_epi8(quick_dark) != 0,
        );
        if !any_bright && !any_dark {
            x += 32;
            continue;
        }
        // The pair test: implied by a 9-arc on the 16-point circle, so only
        // the smaller circles (whose wrapped pairs OpenCV keeps) run it.
        let (mut pass_bright, mut pass_dark) = (_mm256_set1_epi8(-1), _mm256_set1_epi8(-1));
        if P != 16 {
            for (a, b) in PREFILTER_PAIRS {
                let ((ba, da), (bb, db)) = (side(a), side(b));
                pass_bright = _mm256_and_si256(pass_bright, _mm256_or_si256(ba, bb));
                pass_dark = _mm256_and_si256(pass_dark, _mm256_or_si256(da, db));
            }
        }
        // Longest runs per side (`run - mask` counts on, `& mask` resets); a
        // side no lane passes the quick test on has no corner and is skipped.
        // Both sides run in one loop when both are needed, so their
        // two-instruction dependency chains overlap. (Written out: closures
        // here are not inlined.)
        let (mut best_bright, mut best_dark) = (zero, zero);
        if any_bright && any_dark {
            let (mut run_bright, mut run_dark) = (zero, zero);
            unrolled_steps!(k, {
                if k < steps {
                    let c = load(k % P);
                    let (bright, dark) = (_mm256_cmpgt_epi8(c, hi), _mm256_cmpgt_epi8(lo, c));
                    run_bright = _mm256_and_si256(_mm256_sub_epi8(run_bright, bright), bright);
                    run_dark = _mm256_and_si256(_mm256_sub_epi8(run_dark, dark), dark);
                    best_bright = _mm256_max_epu8(best_bright, run_bright);
                    best_dark = _mm256_max_epu8(best_dark, run_dark);
                }
            });
        } else if any_bright {
            let mut run = zero;
            unrolled_steps!(k, {
                if k < steps {
                    let mask = _mm256_cmpgt_epi8(load(k % P), hi);
                    run = _mm256_and_si256(_mm256_sub_epi8(run, mask), mask);
                    best_bright = _mm256_max_epu8(best_bright, run);
                }
            });
        } else {
            let mut run = zero;
            unrolled_steps!(k, {
                if k < steps {
                    let mask = _mm256_cmpgt_epi8(lo, load(k % P));
                    run = _mm256_and_si256(_mm256_sub_epi8(run, mask), mask);
                    best_dark = _mm256_max_epu8(best_dark, run);
                }
            });
        }
        let corner = _mm256_or_si256(
            _mm256_and_si256(pass_bright, _mm256_cmpgt_epi8(best_bright, arc)),
            _mm256_and_si256(pass_dark, _mm256_cmpgt_epi8(best_dark, arc)),
        );
        let mut bits = _mm256_movemask_epi8(corner) as u32;
        while bits != 0 {
            let column = x + bits.trailing_zeros() as usize;
            out.push(column as u32);
            if P == 16
                && let Some(scores) = scores.as_deref_mut()
            {
                scores[column] = corner_score_16(&base, column, threshold);
            }
            bits &= bits - 1;
        }
        x += 32;
    }
    x
}

/// `corner_score` of the 9-of-16 corner in column `x` of the centre row:
/// with `d = v - c` and `b = c - v` saturated at 0 for the circle points
/// `c`, the score is `max(t, max over 9-arcs of min d, max over 9-arcs of
/// min b) - 1` (negative arc minima lose to `t >= 0` either way). `d` and
/// `b` share one register, a 128-bit lane each, where byte rotations walk
/// the circle.
#[target_feature(enable = "avx2")]
fn corner_score_16(base: &[*const u8; 7], x: usize, threshold: u8) -> u8 {
    let c: [u8; 16] = core::array::from_fn(|k| {
        let (dx, dy) = OFFSETS_16[k];
        // SAFETY: the caller's column has the circle inside the rows
        // (`3 <= x < width - 3`, rows of `width` bytes).
        unsafe { *base[(3 + dy as isize) as usize].add((x as isize + dx as isize) as usize) }
    });
    // SAFETY: as above, for the centre.
    let v = _mm_set1_epi8(unsafe { *base[3].add(x) } as i8);
    // SAFETY: `c` holds 16 bytes.
    let c = unsafe { _mm_loadu_si128(c.as_ptr() as *const __m128i) };
    let both = _mm256_set_m128i(_mm_subs_epu8(c, v), _mm_subs_epu8(v, c));
    let w2 = _mm256_min_epu8(both, _mm256_alignr_epi8::<1>(both, both));
    let w4 = _mm256_min_epu8(w2, _mm256_alignr_epi8::<2>(w2, w2));
    let w8 = _mm256_min_epu8(w4, _mm256_alignr_epi8::<4>(w4, w4));
    let arcs = _mm256_min_epu8(w8, _mm256_alignr_epi8::<8>(both, both));
    let mut m = _mm_max_epu8(
        _mm256_castsi256_si128(arcs),
        _mm256_extracti128_si256::<1>(arcs),
    );
    m = _mm_max_epu8(m, _mm_alignr_epi8::<8>(m, m));
    m = _mm_max_epu8(m, _mm_alignr_epi8::<4>(m, m));
    m = _mm_max_epu8(m, _mm_alignr_epi8::<2>(m, m));
    m = _mm_max_epu8(m, _mm_alignr_epi8::<1>(m, m));
    let best = _mm_cvtsi128_si32(m) as u8;
    best.max(threshold).wrapping_sub(1)
}

#[target_feature(enable = "sse2")]
unsafe fn row_candidates_sse2<const P: usize>(
    rows: &[&[u8]; 7],
    width: usize,
    threshold: u8,
    kind: FastType,
    out: &mut Vec<u32>,
    start: usize,
) -> usize {
    let pattern = P;
    let steps = pattern + pattern / 2 + 1;
    let offsets = kind.offsets();
    let sign = _mm_set1_epi8(i8::MIN);
    let arc = _mm_set1_epi8((pattern / 2) as i8);
    let t = _mm_set1_epi8(threshold as i8);
    let one = _mm_set1_epi8(1);
    let zero = _mm_setzero_si128();
    let mut x = start;
    while x + 16 + 3 <= width {
        let load = |(dx, dy): (i8, i8)| {
            let start = (x as isize + dx as isize) as usize;
            let lanes = &rows[(3 + dy as isize) as usize][start..start + 16];
            // SAFETY: `lanes` holds 16 bytes.
            unsafe { _mm_loadu_si128(lanes.as_ptr() as *const __m128i) }
        };
        // Unsigned `a > b` as a signed compare of the sign-flipped bytes.
        let gt =
            |a: __m128i, b: __m128i| _mm_cmpgt_epi8(_mm_xor_si128(a, sign), _mm_xor_si128(b, sign));
        let v = load((0, 0));
        let hi = _mm_adds_epu8(v, t);
        let lo = _mm_subs_epu8(v, t);
        // The quick test (see `simd::row_candidates`).
        let side = |k: usize| {
            let c = load(offsets[k % pattern]);
            (gt(c, hi), gt(lo, c))
        };
        let quick = if kind == FastType::Type9_16 {
            let q = [side(0), side(4), side(8), side(12)];
            let (mut b, mut d) = (zero, zero);
            for i in 0..4 {
                b = _mm_or_si128(b, _mm_and_si128(q[i].0, q[(i + 1) % 4].0));
                d = _mm_or_si128(d, _mm_and_si128(q[i].1, q[(i + 1) % 4].1));
            }
            _mm_or_si128(b, d)
        } else {
            let (a, b) = (side(0), side(8));
            _mm_or_si128(_mm_or_si128(a.0, a.1), _mm_or_si128(b.0, b.1))
        };
        if _mm_movemask_epi8(quick) == 0 {
            x += 16;
            continue;
        }
        // The pair test (see the AVX2 kernel).
        let (mut pass_bright, mut pass_dark) = (_mm_set1_epi8(-1), _mm_set1_epi8(-1));
        if P != 16 {
            for (a, b) in PREFILTER_PAIRS {
                let ((ba, da), (bb, db)) = (side(a), side(b));
                pass_bright = _mm_and_si128(pass_bright, _mm_or_si128(ba, bb));
                pass_dark = _mm_and_si128(pass_dark, _mm_or_si128(da, db));
            }
        }
        if _mm_movemask_epi8(_mm_or_si128(pass_bright, pass_dark)) != 0 {
            let (mut run_bright, mut run_dark) = (zero, zero);
            let (mut best_bright, mut best_dark) = (zero, zero);
            for k in 0..steps {
                let (bright, dark) = side(k);
                run_bright = _mm_and_si128(_mm_add_epi8(run_bright, one), bright);
                run_dark = _mm_and_si128(_mm_add_epi8(run_dark, one), dark);
                best_bright = _mm_max_epu8(best_bright, run_bright);
                best_dark = _mm_max_epu8(best_dark, run_dark);
            }
            // Runs are at most 25, so a signed compare is exact.
            let corner = _mm_or_si128(
                _mm_and_si128(pass_bright, _mm_cmpgt_epi8(best_bright, arc)),
                _mm_and_si128(pass_dark, _mm_cmpgt_epi8(best_dark, arc)),
            );
            let mut bits = _mm_movemask_epi8(corner) as u32;
            while bits != 0 {
                out.push(x as u32 + bits.trailing_zeros());
                bits &= bits - 1;
            }
        }
        x += 16;
    }
    x
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fast::tests::kernel_matches_scalar_before_its_tail;

    fn avx2_row(
        rows: &[&[u8]; 7],
        width: usize,
        threshold: u8,
        kind: FastType,
        out: &mut Vec<u32>,
    ) -> usize {
        // SAFETY: the callers check AVX2 first.
        unsafe {
            match kind {
                FastType::Type9_16 => {
                    row_candidates_avx2::<16>(rows, width, threshold, kind, out, None)
                }
                FastType::Type7_12 => {
                    row_candidates_avx2::<12>(rows, width, threshold, kind, out, None)
                }
                FastType::Type5_8 => {
                    row_candidates_avx2::<8>(rows, width, threshold, kind, out, None)
                }
            }
        }
    }

    fn sse2_row(
        rows: &[&[u8]; 7],
        width: usize,
        threshold: u8,
        kind: FastType,
        out: &mut Vec<u32>,
    ) -> usize {
        // SAFETY: the callers check SSE2 first.
        unsafe {
            match kind {
                FastType::Type9_16 => {
                    row_candidates_sse2::<16>(rows, width, threshold, kind, out, 3)
                }
                FastType::Type7_12 => {
                    row_candidates_sse2::<12>(rows, width, threshold, kind, out, 3)
                }
                FastType::Type5_8 => row_candidates_sse2::<8>(rows, width, threshold, kind, out, 3),
            }
        }
    }

    /// The AVX2 row kernel (32 lanes, then the tail it leaves) matches the
    /// scalar corners on widths that are not multiples of 32.
    #[test]
    fn avx2_fast_matches_scalar_corners_before_tail() {
        if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2) {
            return;
        }
        crate::accel::conform(
            "eidos.features.fast",
            daedalus_accel::Backend::X86Avx2,
            || {
                let covered = kernel_matches_scalar_before_its_tail(&avx2_row);
                assert!(covered > 0, "the AVX2 kernel covered no columns");
            },
        );
    }

    /// The SSE2 row kernel (16 lanes), run from column 3, matches the
    /// scalar corners on widths that are not multiples of 16.
    #[test]
    fn sse2_fast_matches_scalar_corners_before_tail() {
        if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
            return;
        }
        crate::accel::conform(
            "eidos.features.fast",
            daedalus_accel::Backend::X86Sse2,
            || {
                let covered = kernel_matches_scalar_before_its_tail(&sse2_row);
                assert!(covered > 0, "the SSE2 kernel covered no columns");
            },
        );
    }
}
