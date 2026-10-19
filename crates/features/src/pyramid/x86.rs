#![allow(unsafe_code)]
//! The 7-tap Gaussian passes on AVX2 (8 lanes) and SSE2 (4 lanes), with
//! the scalar pass's operation order.

#[cfg(target_arch = "x86")]
use core::arch::x86::{
    __m128, __m128i, __m256, _mm_add_ps, _mm_cvtepi32_ps, _mm_cvtps_epi32, _mm_cvtsi32_si128,
    _mm_cvtsi128_si32, _mm_loadl_epi64, _mm_loadu_ps, _mm_mul_ps, _mm_packs_epi32,
    _mm_packus_epi16, _mm_set1_ps, _mm_setzero_si128, _mm_storel_epi64, _mm_storeu_ps,
    _mm_unpacklo_epi8, _mm_unpacklo_epi16, _mm256_add_ps, _mm256_castsi256_si128,
    _mm256_cvtepi32_ps, _mm256_cvtepu8_epi32, _mm256_cvtps_epi32, _mm256_extracti128_si256,
    _mm256_loadu_ps, _mm256_mul_ps, _mm256_set1_ps, _mm256_storeu_ps,
};
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::{
    __m128, __m128i, __m256, _mm_add_ps, _mm_cvtepi32_ps, _mm_cvtps_epi32, _mm_cvtsi32_si128,
    _mm_cvtsi128_si32, _mm_loadl_epi64, _mm_loadu_ps, _mm_mul_ps, _mm_packs_epi32,
    _mm_packus_epi16, _mm_set1_ps, _mm_setzero_si128, _mm_storel_epi64, _mm_storeu_ps,
    _mm_unpacklo_epi8, _mm_unpacklo_epi16, _mm256_add_ps, _mm256_castsi256_si128,
    _mm256_cvtepi32_ps, _mm256_cvtepu8_epi32, _mm256_cvtps_epi32, _mm256_extracti128_si256,
    _mm256_loadu_ps, _mm256_mul_ps, _mm256_set1_ps, _mm256_storeu_ps,
};

use super::GAUSSIAN_7;
use eidos_core::CvBackendKind;

fn has(feature: eidos_core::X86Feature) -> bool {
    eidos_core::detected_x86_features().supports(feature)
}

pub(crate) fn blur_row(src: &[u8], dst: &mut [f32]) -> usize {
    let mut x = 0;
    if has(eidos_core::X86Feature::Avx2) {
        // SAFETY: AVX2 is available (checked above).
        x = unsafe { blur_row_avx2(src, dst) };
    }
    if has(eidos_core::X86Feature::Sse2) {
        // SAFETY: SSE2 is available (checked above).
        x = unsafe { blur_row_sse2(src, dst, x) };
    }
    x
}

pub(crate) fn blur_column(rows: &[&[f32]; 7], dst: &mut [u8]) -> (usize, CvBackendKind) {
    let mut x = 0;
    let mut backend = CvBackendKind::Scalar;
    if has(eidos_core::X86Feature::Avx2) {
        // SAFETY: AVX2 is available (checked above).
        x = unsafe { blur_column_avx2(rows, dst) };
        backend = CvBackendKind::X86Avx2;
    }
    if has(eidos_core::X86Feature::Sse2) {
        // SAFETY: SSE2 is available (checked above).
        x = unsafe { blur_column_sse2(rows, dst, x) };
        if backend == CvBackendKind::Scalar {
            backend = CvBackendKind::X86Sse2;
        }
    }
    (x, backend)
}

/// Eight bytes widened to `f32` lanes.
#[target_feature(enable = "avx2")]
fn widen8(bytes: &[u8]) -> __m256 {
    let lanes = &bytes[..8];
    // SAFETY: `lanes` holds 8 bytes.
    let v = unsafe { _mm_loadl_epi64(lanes.as_ptr() as *const __m128i) };
    _mm256_cvtepi32_ps(_mm256_cvtepu8_epi32(v))
}

#[target_feature(enable = "avx2")]
unsafe fn blur_row_avx2(src: &[u8], dst: &mut [f32]) -> usize {
    let k = GAUSSIAN_7.map(|v| _mm256_set1_ps(v));
    let mut x = 0;
    while x + 8 <= dst.len() {
        let mut sum = _mm256_mul_ps(k[0], widen8(&src[x..]));
        for i in 1..7 {
            sum = _mm256_add_ps(sum, _mm256_mul_ps(k[i], widen8(&src[x + i..])));
        }
        let out = &mut dst[x..x + 8];
        // SAFETY: `out` holds 8 floats.
        unsafe { _mm256_storeu_ps(out.as_mut_ptr(), sum) };
        x += 8;
    }
    x
}

#[target_feature(enable = "avx2")]
unsafe fn blur_column_avx2(rows: &[&[f32]; 7], dst: &mut [u8]) -> usize {
    let k = GAUSSIAN_7.map(|v| _mm256_set1_ps(v));
    let load = |row: &[f32], x: usize| {
        let lanes = &row[x..x + 8];
        // SAFETY: `lanes` holds 8 floats.
        unsafe { _mm256_loadu_ps(lanes.as_ptr()) }
    };
    let mut x = 0;
    while x + 8 <= dst.len() {
        let mut sum = _mm256_mul_ps(k[3], load(rows[3], x));
        for i in 1..4 {
            let pair = _mm256_add_ps(load(rows[3 + i], x), load(rows[3 - i], x));
            sum = _mm256_add_ps(sum, _mm256_mul_ps(k[3 + i], pair));
        }
        // Round half to even (the default MXCSR mode), then saturate to u8.
        let ints = _mm256_cvtps_epi32(sum);
        let words = _mm_packs_epi32(
            _mm256_castsi256_si128(ints),
            _mm256_extracti128_si256::<1>(ints),
        );
        let bytes = _mm_packus_epi16(words, _mm_setzero_si128());
        let out = &mut dst[x..x + 8];
        // SAFETY: `out` holds 8 bytes.
        unsafe { _mm_storel_epi64(out.as_mut_ptr() as *mut __m128i, bytes) };
        x += 8;
    }
    x
}

/// Four bytes widened to `f32` lanes.
#[target_feature(enable = "sse2")]
fn widen4(bytes: &[u8]) -> __m128 {
    let word = i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    let zero = _mm_setzero_si128();
    let v: __m128i = _mm_cvtsi32_si128(word);
    _mm_cvtepi32_ps(_mm_unpacklo_epi16(_mm_unpacklo_epi8(v, zero), zero))
}

#[target_feature(enable = "sse2")]
unsafe fn blur_row_sse2(src: &[u8], dst: &mut [f32], start: usize) -> usize {
    let k = GAUSSIAN_7.map(|v| _mm_set1_ps(v));
    let mut x = start;
    while x + 4 <= dst.len() {
        let mut sum = _mm_mul_ps(k[0], widen4(&src[x..x + 4]));
        for i in 1..7 {
            sum = _mm_add_ps(sum, _mm_mul_ps(k[i], widen4(&src[x + i..x + i + 4])));
        }
        let out = &mut dst[x..x + 4];
        // SAFETY: `out` holds 4 floats.
        unsafe { _mm_storeu_ps(out.as_mut_ptr(), sum) };
        x += 4;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn blur_column_sse2(rows: &[&[f32]; 7], dst: &mut [u8], start: usize) -> usize {
    let k = GAUSSIAN_7.map(|v| _mm_set1_ps(v));
    let load = |row: &[f32], x: usize| {
        let lanes = &row[x..x + 4];
        // SAFETY: `lanes` holds 4 floats.
        unsafe { _mm_loadu_ps(lanes.as_ptr()) }
    };
    let mut x = start;
    while x + 4 <= dst.len() {
        let mut sum = _mm_mul_ps(k[3], load(rows[3], x));
        for i in 1..4 {
            sum = _mm_add_ps(
                sum,
                _mm_mul_ps(
                    k[3 + i],
                    _mm_add_ps(load(rows[3 + i], x), load(rows[3 - i], x)),
                ),
            );
        }
        // Round half to even (the default MXCSR mode), then saturate to u8.
        let ints = _mm_cvtps_epi32(sum);
        let bytes = _mm_packus_epi16(_mm_packs_epi32(ints, ints), _mm_setzero_si128());
        dst[x..x + 4].copy_from_slice(&_mm_cvtsi128_si32(bytes).to_le_bytes());
        x += 4;
    }
    x
}
