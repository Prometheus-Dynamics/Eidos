#![allow(unsafe_code)]
//! Descriptor distances on x86: AVX2 nibble-LUT `vpshufb` + `psadbw` (8 rows a
//! step) for 256-bit Hamming, POPCNT for general widths / non-AVX2 hosts, and
//! SSE2 (two 4-lane partials) for L2.
//!
//! Eidos's backend labels have no POPCNT tier; the POPCNT fallback reports
//! `X86Sse41`, the generation POPCNT ships with, and runs only where the
//! CPU has both.

#[cfg(target_arch = "x86")]
use core::arch::x86::{
    __m128i, __m256i, _mm_add_epi64, _mm_add_ps, _mm_castsi128_ps, _mm_cmpgt_epi32, _mm_loadu_ps,
    _mm_min_epu32, _mm_movemask_ps, _mm_mul_ps, _mm_set1_epi32, _mm_setzero_ps, _mm_shuffle_ps,
    _mm_storeu_ps, _mm_storeu_si128, _mm_sub_ps, _mm256_add_epi8, _mm256_add_epi64,
    _mm256_and_si256, _mm256_castsi256_si128, _mm256_extracti128_si256, _mm256_loadu_si256,
    _mm256_sad_epu8, _mm256_set1_epi8, _mm256_setr_epi8, _mm256_setzero_si256, _mm256_shuffle_epi8,
    _mm256_srli_epi16, _mm256_unpackhi_epi64, _mm256_unpacklo_epi64, _mm256_xor_si256, _popcnt32,
};
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::{
    __m128i, __m256i, _mm_add_epi64, _mm_add_ps, _mm_castsi128_ps, _mm_cmpgt_epi32, _mm_loadu_ps,
    _mm_min_epu32, _mm_movemask_ps, _mm_mul_ps, _mm_set1_epi32, _mm_setzero_ps, _mm_shuffle_ps,
    _mm_storeu_ps, _mm_storeu_si128, _mm_sub_ps, _mm256_add_epi8, _mm256_add_epi64,
    _mm256_and_si256, _mm256_castsi256_si128, _mm256_extracti128_si256, _mm256_loadu_si256,
    _mm256_sad_epu8, _mm256_set1_epi8, _mm256_setr_epi8, _mm256_setzero_si256, _mm256_shuffle_epi8,
    _mm256_srli_epi16, _mm256_unpackhi_epi64, _mm256_unpacklo_epi64, _mm256_xor_si256, _popcnt64,
};

use super::combine8;
use eidos_core::CvBackendKind;
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[inline]
fn has_avx2() -> bool {
    eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2)
}

#[inline]
fn has_popcnt() -> bool {
    eidos_core::x86_feature_detected!("popcnt")
        && eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse41)
}

pub(crate) fn hamming_to_all(
    query: &[u64],
    train: &[u64],
    out: &mut [u32],
) -> (usize, CvBackendKind) {
    if query.len() == 4 && has_avx2() {
        // SAFETY: AVX2 is available (checked above).
        let done = unsafe { hamming4_avx2(query, train, out) };
        return (done, CvBackendKind::X86Avx2);
    }
    if !has_popcnt() {
        return (0, CvBackendKind::Scalar);
    }
    // SAFETY: POPCNT is available (checked above).
    unsafe { hamming_popcnt(query, train, out) };
    (out.len(), CvBackendKind::X86Sse41)
}

#[inline]
#[target_feature(enable = "avx2")]
unsafe fn row_sad_avx2(
    q: __m256i,
    t_ptr: *const u8,
    low_mask: __m256i,
    lut: __m256i,
    zero: __m256i,
) -> __m256i {
    // SAFETY: caller ensures 32 readable bytes at `t_ptr`.
    let x = _mm256_xor_si256(q, unsafe { _mm256_loadu_si256(t_ptr as *const __m256i) });
    let lo = _mm256_shuffle_epi8(lut, _mm256_and_si256(x, low_mask));
    let hi = _mm256_shuffle_epi8(lut, _mm256_and_si256(_mm256_srli_epi16::<4>(x), low_mask));
    _mm256_sad_epu8(_mm256_add_epi8(lo, hi), zero)
}

/// Folds four `row_sad_avx2` vectors into four `u32` Hamming distances in one `__m128i`.
#[inline]
#[target_feature(enable = "avx2")]
unsafe fn fold4_avx2(s0: __m256i, s1: __m256i, s2: __m256i, s3: __m256i) -> __m128i {
    let p01 = _mm256_add_epi64(_mm256_unpacklo_epi64(s0, s1), _mm256_unpackhi_epi64(s0, s1));
    let p23 = _mm256_add_epi64(_mm256_unpacklo_epi64(s2, s3), _mm256_unpackhi_epi64(s2, s3));
    let d01 = _mm_add_epi64(
        _mm256_castsi256_si128(p01),
        _mm256_extracti128_si256::<1>(p01),
    );
    let d23 = _mm_add_epi64(
        _mm256_castsi256_si128(p23),
        _mm256_extracti128_si256::<1>(p23),
    );
    #[cfg(target_arch = "x86")]
    use core::arch::x86::_mm_castps_si128;
    #[cfg(target_arch = "x86_64")]
    use core::arch::x86_64::_mm_castps_si128;
    _mm_castps_si128(_mm_shuffle_ps::<0b10_00_10_00>(
        _mm_castsi128_ps(d01),
        _mm_castsi128_ps(d23),
    ))
}

#[target_feature(enable = "avx2")]
unsafe fn hamming4_avx2(query: &[u64], train: &[u64], out: &mut [u32]) -> usize {
    assert!(query.len() == 4 && train.len() >= out.len() * 4);
    // SAFETY: `query` holds 4 u64 = 32 bytes.
    let q = unsafe { _mm256_loadu_si256(query.as_ptr() as *const __m256i) };
    let low_mask = _mm256_set1_epi8(0x0f);
    let lut = _mm256_setr_epi8(
        0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3, 3, 4, 0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3,
        3, 4,
    );
    let zero = _mm256_setzero_si256();
    let rows = out.len() / 4 * 4;
    let base = train.as_ptr() as *const u8;
    let mut row = 0;
    while row + 8 <= rows {
        // SAFETY: 8 rows = 256 bytes inside `train`, 8 `u32` inside `out`.
        unsafe {
            let t = base.add(row * 32);
            let lo = fold4_avx2(
                row_sad_avx2(q, t, low_mask, lut, zero),
                row_sad_avx2(q, t.add(32), low_mask, lut, zero),
                row_sad_avx2(q, t.add(64), low_mask, lut, zero),
                row_sad_avx2(q, t.add(96), low_mask, lut, zero),
            );
            let hi = fold4_avx2(
                row_sad_avx2(q, t.add(128), low_mask, lut, zero),
                row_sad_avx2(q, t.add(160), low_mask, lut, zero),
                row_sad_avx2(q, t.add(192), low_mask, lut, zero),
                row_sad_avx2(q, t.add(224), low_mask, lut, zero),
            );
            _mm_storeu_si128(out.as_mut_ptr().add(row) as *mut __m128i, lo);
            _mm_storeu_si128(out.as_mut_ptr().add(row + 4) as *mut __m128i, hi);
        }
        row += 8;
    }
    if row + 4 <= rows {
        // SAFETY: 4 rows = 128 bytes inside `train`, 4 `u32` inside `out`.
        unsafe {
            let t = base.add(row * 32);
            let lo = fold4_avx2(
                row_sad_avx2(q, t, low_mask, lut, zero),
                row_sad_avx2(q, t.add(32), low_mask, lut, zero),
                row_sad_avx2(q, t.add(64), low_mask, lut, zero),
                row_sad_avx2(q, t.add(96), low_mask, lut, zero),
            );
            _mm_storeu_si128(out.as_mut_ptr().add(row) as *mut __m128i, lo);
        }
        row += 4;
    }
    row
}

#[cfg(target_arch = "x86_64")]
#[inline]
#[target_feature(enable = "popcnt")]
fn count(word: u64) -> u32 {
    _popcnt64(word as i64) as u32
}

#[cfg(target_arch = "x86")]
#[inline]
#[target_feature(enable = "popcnt")]
fn count(word: u64) -> u32 {
    (_popcnt32(word as u32 as i32) + _popcnt32((word >> 32) as u32 as i32)) as u32
}

#[target_feature(enable = "popcnt")]
unsafe fn hamming_popcnt(query: &[u64], train: &[u64], out: &mut [u32]) {
    let words = query.len();
    for (row, distance) in out.iter_mut().enumerate() {
        let t = &train[row * words..(row + 1) * words];
        let mut sum = 0;
        for (q, t) in query.iter().zip(t) {
            sum += count(q ^ t);
        }
        *distance = sum;
    }
}

pub(crate) fn l2_to_all(query: &[f32], train: &[f32], out: &mut [f32]) -> (usize, CvBackendKind) {
    if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return (0, CvBackendKind::Scalar);
    }
    // SAFETY: SSE2 is available (checked above).
    unsafe { l2_sse2(query, train, out) };
    (out.len(), CvBackendKind::X86Sse2)
}

#[target_feature(enable = "sse2")]
unsafe fn l2_sse2(query: &[f32], train: &[f32], out: &mut [f32]) {
    let dims = query.len();
    let padded = |v: &[f32], i: usize| -> [f32; 8] {
        core::array::from_fn(|j| v.get(i + j).copied().unwrap_or(0.0))
    };
    let qp = query.as_ptr();
    for (row, distance) in out.iter_mut().enumerate() {
        let t = &train[row * dims..(row + 1) * dims];
        let tp = t.as_ptr();
        let (mut lo, mut hi) = (_mm_setzero_ps(), _mm_setzero_ps());
        let mut i = 0;
        while i + 8 <= dims {
            // SAFETY: `i + 8 <= dims`, inside both `query` and `t`.
            let (q0, q1, t0, t1) = unsafe {
                (
                    _mm_loadu_ps(qp.add(i)),
                    _mm_loadu_ps(qp.add(i + 4)),
                    _mm_loadu_ps(tp.add(i)),
                    _mm_loadu_ps(tp.add(i + 4)),
                )
            };
            let (d0, d1) = (_mm_sub_ps(q0, t0), _mm_sub_ps(q1, t1));
            lo = _mm_add_ps(lo, _mm_mul_ps(d0, d0));
            hi = _mm_add_ps(hi, _mm_mul_ps(d1, d1));
            i += 8;
        }
        if i < dims {
            let (q8, t8) = (padded(query, i), padded(t, i));
            // SAFETY: the arrays hold 8 floats.
            let (q0, q1, t0, t1) = unsafe {
                (
                    _mm_loadu_ps(q8.as_ptr()),
                    _mm_loadu_ps(q8.as_ptr().add(4)),
                    _mm_loadu_ps(t8.as_ptr()),
                    _mm_loadu_ps(t8.as_ptr().add(4)),
                )
            };
            let (d0, d1) = (_mm_sub_ps(q0, t0), _mm_sub_ps(q1, t1));
            lo = _mm_add_ps(lo, _mm_mul_ps(d0, d0));
            hi = _mm_add_ps(hi, _mm_mul_ps(d1, d1));
        }
        let mut s = [0.0f32; 8];
        // SAFETY: `s` holds 8 floats.
        unsafe {
            _mm_storeu_ps(s.as_mut_ptr(), lo);
            _mm_storeu_ps(s.as_mut_ptr().add(4), hi);
        }
        *distance = combine8(s).sqrt();
    }
}

/// The two nearest rows of `train` (four words each) to a four-word
/// `query`, as `(distance, row)` pairs, nearest first, ties in row order.
/// Uses AVX2 8-row nibble-LUT popcount when available, else POPCNT.
pub(crate) fn top2_words4(
    query: &[u64],
    train: &[u64],
) -> Option<([(u32, u32); 2], CvBackendKind)> {
    if query.len() == 4 && has_avx2() {
        // SAFETY: AVX2 is available (checked above).
        return Some((
            unsafe { top2_words4_avx2(query, train) },
            CvBackendKind::X86Avx2,
        ));
    }
    if !has_popcnt() {
        return None;
    }
    // SAFETY: POPCNT is available (checked above).
    Some((
        unsafe { top2_words4_popcnt(query, train) },
        CvBackendKind::X86Sse41,
    ))
}

/// The single nearest row of `train` (four words each) to a four-word
/// `query`, as `(distance, row)`, ties in row order.
pub(crate) fn top1_words4(query: &[u64], train: &[u64]) -> Option<((u32, u32), CvBackendKind)> {
    if query.len() == 4 && has_avx2() {
        // SAFETY: AVX2 is available (checked above).
        return Some((
            unsafe { top1_words4_avx2(query, train) },
            CvBackendKind::X86Avx2,
        ));
    }
    if !has_popcnt() {
        return None;
    }
    // SAFETY: POPCNT is available (checked above).
    Some((
        unsafe { top1_words4_popcnt(query, train) },
        CvBackendKind::X86Sse41,
    ))
}

#[target_feature(enable = "avx2")]
unsafe fn top2_words4_avx2(query: &[u64], train: &[u64]) -> [(u32, u32); 2] {
    const NONE: (u32, u32) = (u32::MAX, u32::MAX);
    let (mut first, mut second) = (NONE, NONE);
    let mut limit = _mm_set1_epi32(257);
    let rows = train.len() / 4;
    // SAFETY: `query` holds 4 u64 = 32 bytes.
    let q = unsafe { _mm256_loadu_si256(query.as_ptr() as *const __m256i) };
    let low_mask = _mm256_set1_epi8(0x0f);
    let lut = _mm256_setr_epi8(
        0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3, 3, 4, 0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3,
        3, 4,
    );
    let zero = _mm256_setzero_si256();
    let base = train.as_ptr() as *const u8;
    let mut row = 0;
    while row + 8 <= rows {
        // SAFETY: 8 rows = 256 bytes inside `train`.
        let (lo, hi) = unsafe {
            let t = base.add(row * 32);
            (
                fold4_avx2(
                    row_sad_avx2(q, t, low_mask, lut, zero),
                    row_sad_avx2(q, t.add(32), low_mask, lut, zero),
                    row_sad_avx2(q, t.add(64), low_mask, lut, zero),
                    row_sad_avx2(q, t.add(96), low_mask, lut, zero),
                ),
                fold4_avx2(
                    row_sad_avx2(q, t.add(128), low_mask, lut, zero),
                    row_sad_avx2(q, t.add(160), low_mask, lut, zero),
                    row_sad_avx2(q, t.add(192), low_mask, lut, zero),
                    row_sad_avx2(q, t.add(224), low_mask, lut, zero),
                ),
            )
        };
        let best = _mm_min_epu32(lo, hi);
        if _mm_movemask_ps(_mm_castsi128_ps(_mm_cmpgt_epi32(limit, best))) != 0 {
            let mut d = [0u32; 8];
            // SAFETY: `d` holds 8 `u32`.
            unsafe {
                _mm_storeu_si128(d.as_mut_ptr() as *mut __m128i, lo);
                _mm_storeu_si128(d.as_mut_ptr().add(4) as *mut __m128i, hi);
            }
            for (k, &dist) in d.iter().enumerate() {
                if dist < second.0 {
                    let idx = (row + k) as u32;
                    if dist < first.0 {
                        second = first;
                        first = (dist, idx);
                    } else {
                        second = (dist, idx);
                    }
                }
            }
            limit = _mm_set1_epi32(second.0.min(257) as i32);
        }
        row += 8;
    }
    let q0 = [query[0], query[1], query[2], query[3]];
    for r in row..rows {
        let t = &train[r * 4..r * 4 + 4];
        let dist = super::popcount4([q0[0] ^ t[0], q0[1] ^ t[1], q0[2] ^ t[2], q0[3] ^ t[3]]);
        if dist < second.0 {
            if dist < first.0 {
                second = first;
                first = (dist, r as u32);
            } else {
                second = (dist, r as u32);
            }
        }
    }
    [first, second]
}

#[target_feature(enable = "avx2")]
unsafe fn top1_words4_avx2(query: &[u64], train: &[u64]) -> (u32, u32) {
    let mut first = (u32::MAX, u32::MAX);
    let mut limit = _mm_set1_epi32(257);
    let rows = train.len() / 4;
    // SAFETY: `query` holds 4 u64 = 32 bytes.
    let q = unsafe { _mm256_loadu_si256(query.as_ptr() as *const __m256i) };
    let low_mask = _mm256_set1_epi8(0x0f);
    let lut = _mm256_setr_epi8(
        0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3, 3, 4, 0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3,
        3, 4,
    );
    let zero = _mm256_setzero_si256();
    let base = train.as_ptr() as *const u8;
    let mut row = 0;
    while row + 8 <= rows {
        // SAFETY: 8 rows = 256 bytes inside `train`.
        let (lo, hi) = unsafe {
            let t = base.add(row * 32);
            (
                fold4_avx2(
                    row_sad_avx2(q, t, low_mask, lut, zero),
                    row_sad_avx2(q, t.add(32), low_mask, lut, zero),
                    row_sad_avx2(q, t.add(64), low_mask, lut, zero),
                    row_sad_avx2(q, t.add(96), low_mask, lut, zero),
                ),
                fold4_avx2(
                    row_sad_avx2(q, t.add(128), low_mask, lut, zero),
                    row_sad_avx2(q, t.add(160), low_mask, lut, zero),
                    row_sad_avx2(q, t.add(192), low_mask, lut, zero),
                    row_sad_avx2(q, t.add(224), low_mask, lut, zero),
                ),
            )
        };
        let best = _mm_min_epu32(lo, hi);
        if _mm_movemask_ps(_mm_castsi128_ps(_mm_cmpgt_epi32(limit, best))) != 0 {
            let mut d = [0u32; 8];
            // SAFETY: `d` holds 8 `u32`.
            unsafe {
                _mm_storeu_si128(d.as_mut_ptr() as *mut __m128i, lo);
                _mm_storeu_si128(d.as_mut_ptr().add(4) as *mut __m128i, hi);
            }
            for (k, &dist) in d.iter().enumerate() {
                if dist < first.0 {
                    first = (dist, (row + k) as u32);
                }
            }
            limit = _mm_set1_epi32(first.0.min(257) as i32);
        }
        row += 8;
    }
    let q0 = [query[0], query[1], query[2], query[3]];
    for r in row..rows {
        let t = &train[r * 4..r * 4 + 4];
        let dist = super::popcount4([q0[0] ^ t[0], q0[1] ^ t[1], q0[2] ^ t[2], q0[3] ^ t[3]]);
        if dist < first.0 {
            first = (dist, r as u32);
        }
    }
    first
}

#[target_feature(enable = "popcnt")]
unsafe fn top2_words4_popcnt(query: &[u64], train: &[u64]) -> [(u32, u32); 2] {
    const NONE: (u32, u32) = (u32::MAX, u32::MAX);
    let (mut first, mut second) = (NONE, NONE);
    for (row, t) in train.chunks_exact(4).enumerate() {
        let d = count(query[0] ^ t[0])
            + count(query[1] ^ t[1])
            + count(query[2] ^ t[2])
            + count(query[3] ^ t[3]);
        if d < second.0 {
            if d < first.0 {
                second = first;
                first = (d, row as u32);
            } else {
                second = (d, row as u32);
            }
        }
    }
    [first, second]
}

#[target_feature(enable = "popcnt")]
unsafe fn top1_words4_popcnt(query: &[u64], train: &[u64]) -> (u32, u32) {
    let mut first = (u32::MAX, u32::MAX);
    for (row, t) in train.chunks_exact(4).enumerate() {
        let d = count(query[0] ^ t[0])
            + count(query[1] ^ t[1])
            + count(query[2] ^ t[2])
            + count(query[3] ^ t[3]);
        if d < first.0 {
            first = (d, row as u32);
        }
    }
    first
}
