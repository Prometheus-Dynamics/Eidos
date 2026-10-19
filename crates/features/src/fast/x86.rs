#![allow(unsafe_code)]
//! The FAST row test on AVX2 (32 lanes) and SSE2 (16 lanes).

use alloc::vec::Vec;

#[cfg(target_arch = "x86")]
use core::arch::x86::{
    __m128i, __m256i, _mm_add_epi8, _mm_adds_epu8, _mm_and_si128, _mm_cmpgt_epi8, _mm_loadu_si128,
    _mm_max_epu8, _mm_movemask_epi8, _mm_or_si128, _mm_set1_epi8, _mm_setzero_si128, _mm_subs_epu8,
    _mm_xor_si128, _mm256_add_epi8, _mm256_adds_epu8, _mm256_and_si256, _mm256_cmpgt_epi8,
    _mm256_loadu_si256, _mm256_max_epu8, _mm256_movemask_epi8, _mm256_or_si256, _mm256_set1_epi8,
    _mm256_setzero_si256, _mm256_subs_epu8, _mm256_xor_si256,
};
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::{
    __m128i, __m256i, _mm_add_epi8, _mm_adds_epu8, _mm_and_si128, _mm_cmpgt_epi8, _mm_loadu_si128,
    _mm_max_epu8, _mm_movemask_epi8, _mm_or_si128, _mm_set1_epi8, _mm_setzero_si128, _mm_subs_epu8,
    _mm_xor_si128, _mm256_add_epi8, _mm256_adds_epu8, _mm256_and_si256, _mm256_cmpgt_epi8,
    _mm256_loadu_si256, _mm256_max_epu8, _mm256_movemask_epi8, _mm256_or_si256, _mm256_set1_epi8,
    _mm256_setzero_si256, _mm256_subs_epu8, _mm256_xor_si256,
};

use super::{FastType, PREFILTER_PAIRS};
use eidos_core::CvBackendKind;

/// See `simd::row_candidates`: 32-lane blocks with AVX2, then 16-lane
/// blocks; returns the first untested column and the widest backend that
/// ran (scalar when the CPU lacks SSE2).
pub(crate) fn row_candidates(
    rows: &[&[u8]; 7],
    width: usize,
    threshold: u8,
    kind: FastType,
    out: &mut Vec<u32>,
) -> (usize, CvBackendKind) {
    let features = eidos_core::detected_x86_features();
    let mut x = 3;
    let mut backend = CvBackendKind::Scalar;
    if features.supports(eidos_core::X86Feature::Avx2) {
        // SAFETY: AVX2 is available (checked above).
        x = unsafe {
            match kind {
                FastType::Type9_16 => row_candidates_avx2::<16>(rows, width, threshold, kind, out),
                FastType::Type7_12 => row_candidates_avx2::<12>(rows, width, threshold, kind, out),
                FastType::Type5_8 => row_candidates_avx2::<8>(rows, width, threshold, kind, out),
            }
        };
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
    (x, backend)
}

/// `P` is `kind`'s circle size, a constant so the mask loops unroll.
#[target_feature(enable = "avx2")]
unsafe fn row_candidates_avx2<const P: usize>(
    rows: &[&[u8]; 7],
    width: usize,
    threshold: u8,
    kind: FastType,
    out: &mut Vec<u32>,
) -> usize {
    let pattern = P;
    let steps = pattern + pattern / 2 + 1;
    let offsets = kind.offsets();
    let sign = _mm256_set1_epi8(i8::MIN);
    let arc = _mm256_set1_epi8((pattern / 2) as i8);
    let t = _mm256_set1_epi8(threshold as i8);
    let one = _mm256_set1_epi8(1);
    let zero = _mm256_setzero_si256();
    let mut x = 3;
    while x + 32 + 3 <= width {
        let load = |(dx, dy): (i8, i8)| {
            let start = (x as isize + dx as isize) as usize;
            let lanes = &rows[(3 + dy as isize) as usize][start..start + 32];
            // SAFETY: `lanes` holds 32 bytes.
            unsafe { _mm256_loadu_si256(lanes.as_ptr() as *const __m256i) }
        };
        let gt = |a: __m256i, b: __m256i| {
            _mm256_cmpgt_epi8(_mm256_xor_si256(a, sign), _mm256_xor_si256(b, sign))
        };
        let v = load((0, 0));
        let hi = _mm256_adds_epu8(v, t);
        let lo = _mm256_subs_epu8(v, t);
        // The quick test (see `simd::row_candidates`).
        let side = |k: usize| {
            let c = load(offsets[k % pattern]);
            (gt(c, hi), gt(lo, c))
        };
        let quick = if kind == FastType::Type9_16 {
            let q = [side(0), side(4), side(8), side(12)];
            let (mut b, mut d) = (zero, zero);
            for i in 0..4 {
                b = _mm256_or_si256(b, _mm256_and_si256(q[i].0, q[(i + 1) % 4].0));
                d = _mm256_or_si256(d, _mm256_and_si256(q[i].1, q[(i + 1) % 4].1));
            }
            _mm256_or_si256(b, d)
        } else {
            let (a, b) = (side(0), side(8));
            _mm256_or_si256(_mm256_or_si256(a.0, a.1), _mm256_or_si256(b.0, b.1))
        };
        if _mm256_movemask_epi8(quick) == 0 {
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
        if _mm256_movemask_epi8(_mm256_or_si256(pass_bright, pass_dark)) != 0 {
            let (mut run_bright, mut run_dark) = (zero, zero);
            let (mut best_bright, mut best_dark) = (zero, zero);
            for k in 0..steps {
                let (bright, dark) = side(k);
                run_bright = _mm256_and_si256(_mm256_add_epi8(run_bright, one), bright);
                run_dark = _mm256_and_si256(_mm256_add_epi8(run_dark, one), dark);
                best_bright = _mm256_max_epu8(best_bright, run_bright);
                best_dark = _mm256_max_epu8(best_dark, run_dark);
            }
            let corner = _mm256_or_si256(
                _mm256_and_si256(pass_bright, _mm256_cmpgt_epi8(best_bright, arc)),
                _mm256_and_si256(pass_dark, _mm256_cmpgt_epi8(best_dark, arc)),
            );
            let mut bits = _mm256_movemask_epi8(corner) as u32;
            while bits != 0 {
                out.push(x as u32 + bits.trailing_zeros());
                bits &= bits - 1;
            }
        }
        x += 32;
    }
    x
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
