#![allow(unsafe_code)]

#[cfg(target_arch = "x86")]
use std::arch::x86::{
    __m128i, _mm_add_epi16, _mm_loadu_si128, _mm_packus_epi16, _mm_set1_epi16, _mm_setzero_si128,
    _mm_srli_epi16, _mm_storeu_si128, _mm_unpackhi_epi8, _mm_unpacklo_epi8,
};
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::{
    __m128i, _mm_add_epi16, _mm_loadu_si128, _mm_packus_epi16, _mm_set1_epi16, _mm_setzero_si128,
    _mm_srli_epi16, _mm_storeu_si128, _mm_unpackhi_epi8, _mm_unpacklo_epi8,
};

pub(super) fn fill_linear_half_luma_row(
    row0: &[u8],
    row1: &[u8],
    dst: &mut [u8],
    dst_start_x: usize,
    base_x: i32,
) -> usize {
    if !is_x86_feature_detected!("sse2") {
        return 0;
    }
    unsafe { fill_linear_half_luma_row_sse2(row0, row1, dst, dst_start_x, base_x) }
}

pub(super) fn fill_linear_half_packed4_row(
    row0: &[u8],
    row1: &[u8],
    dst: &mut [u8],
    dst_start_x: usize,
    base_x: i32,
) -> usize {
    if !is_x86_feature_detected!("sse2") {
        return 0;
    }
    unsafe { fill_linear_half_packed4_row_sse2(row0, row1, dst, dst_start_x, base_x) }
}

#[target_feature(enable = "sse2")]
unsafe fn fill_linear_half_luma_row_sse2(
    row0: &[u8],
    row1: &[u8],
    dst: &mut [u8],
    dst_start_x: usize,
    base_x: i32,
) -> usize {
    let simd_len = dst.len() & !15;
    let zero = _mm_setzero_si128();
    let round = _mm_set1_epi16(2);
    let mut x = 0usize;
    while x < simd_len {
        let sx = (dst_start_x + x) as i32 + base_x;
        debug_assert!(sx >= 0);
        let sx = sx as usize;
        let a = unsafe { _mm_loadu_si128(row0.as_ptr().add(sx) as *const __m128i) };
        let b = unsafe { _mm_loadu_si128(row0.as_ptr().add(sx + 1) as *const __m128i) };
        let c = unsafe { _mm_loadu_si128(row1.as_ptr().add(sx) as *const __m128i) };
        let d = unsafe { _mm_loadu_si128(row1.as_ptr().add(sx + 1) as *const __m128i) };

        let lo_sum = _mm_add_epi16(
            _mm_add_epi16(_mm_unpacklo_epi8(a, zero), _mm_unpacklo_epi8(b, zero)),
            _mm_add_epi16(_mm_unpacklo_epi8(c, zero), _mm_unpacklo_epi8(d, zero)),
        );
        let hi_sum = _mm_add_epi16(
            _mm_add_epi16(_mm_unpackhi_epi8(a, zero), _mm_unpackhi_epi8(b, zero)),
            _mm_add_epi16(_mm_unpackhi_epi8(c, zero), _mm_unpackhi_epi8(d, zero)),
        );
        let lo = _mm_srli_epi16(_mm_add_epi16(lo_sum, round), 2);
        let hi = _mm_srli_epi16(_mm_add_epi16(hi_sum, round), 2);
        let packed = _mm_packus_epi16(lo, hi);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, packed) };
        x += 16;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn fill_linear_half_packed4_row_sse2(
    row0: &[u8],
    row1: &[u8],
    dst: &mut [u8],
    dst_start_x: usize,
    base_x: i32,
) -> usize {
    let dst_pixels = dst.len() / 4;
    let simd_pixels = dst_pixels & !3;
    let zero = _mm_setzero_si128();
    let round = _mm_set1_epi16(2);
    let mut x = 0usize;
    while x < simd_pixels {
        let sx = (dst_start_x + x) as i32 + base_x;
        debug_assert!(sx >= 0);
        let byte = sx as usize * 4;
        let a = unsafe { _mm_loadu_si128(row0.as_ptr().add(byte) as *const __m128i) };
        let b = unsafe { _mm_loadu_si128(row0.as_ptr().add(byte + 4) as *const __m128i) };
        let c = unsafe { _mm_loadu_si128(row1.as_ptr().add(byte) as *const __m128i) };
        let d = unsafe { _mm_loadu_si128(row1.as_ptr().add(byte + 4) as *const __m128i) };

        let lo_sum = _mm_add_epi16(
            _mm_add_epi16(_mm_unpacklo_epi8(a, zero), _mm_unpacklo_epi8(b, zero)),
            _mm_add_epi16(_mm_unpacklo_epi8(c, zero), _mm_unpacklo_epi8(d, zero)),
        );
        let hi_sum = _mm_add_epi16(
            _mm_add_epi16(_mm_unpackhi_epi8(a, zero), _mm_unpackhi_epi8(b, zero)),
            _mm_add_epi16(_mm_unpackhi_epi8(c, zero), _mm_unpackhi_epi8(d, zero)),
        );
        let lo = _mm_srli_epi16(_mm_add_epi16(lo_sum, round), 2);
        let hi = _mm_srli_epi16(_mm_add_epi16(hi_sum, round), 2);
        let packed = _mm_packus_epi16(lo, hi);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x * 4) as *mut __m128i, packed) };
        x += 4;
    }
    x
}
