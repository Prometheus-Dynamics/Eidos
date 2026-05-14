#![allow(unsafe_code)]

#[cfg(target_arch = "x86")]
use std::arch::x86::{
    __m128, __m128i, _mm_add_epi16, _mm_add_ps, _mm_cvtepi32_ps, _mm_cvtsi32_si128,
    _mm_cvttps_epi32, _mm_loadu_si128, _mm_mul_ps, _mm_packus_epi16, _mm_set1_epi16, _mm_set1_ps,
    _mm_setzero_si128, _mm_srli_epi16, _mm_storeu_si128, _mm_unpackhi_epi8, _mm_unpacklo_epi8,
    _mm_unpacklo_epi16,
};
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::{
    __m128, __m128i, _mm_add_epi16, _mm_add_ps, _mm_cvtepi32_ps, _mm_cvtsi32_si128,
    _mm_cvttps_epi32, _mm_loadu_si128, _mm_mul_ps, _mm_packus_epi16, _mm_set1_epi16, _mm_set1_ps,
    _mm_setzero_si128, _mm_srli_epi16, _mm_storeu_si128, _mm_unpackhi_epi8, _mm_unpacklo_epi8,
    _mm_unpacklo_epi16,
};

pub(super) fn fill_linear_half_luma_row(
    row0: &[u8],
    row1: &[u8],
    dst: &mut [u8],
    dst_start_x: usize,
    base_x: i32,
) -> usize {
    if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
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
    if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return 0;
    }
    unsafe { fill_linear_half_packed4_row_sse2(row0, row1, dst, dst_start_x, base_x) }
}

pub(super) fn fill_linear_fixed_luma_row(
    row0: &[u8],
    row1: &[u8],
    dst: &mut [u8],
    dst_start_x: usize,
    base_x: i32,
    wx: f32,
    wy: f32,
) -> usize {
    if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return 0;
    }
    unsafe { fill_linear_fixed_luma_row_sse2(row0, row1, dst, dst_start_x, base_x, wx, wy) }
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
unsafe fn fill_linear_fixed_luma_row_sse2(
    row0: &[u8],
    row1: &[u8],
    dst: &mut [u8],
    dst_start_x: usize,
    base_x: i32,
    wx: f32,
    wy: f32,
) -> usize {
    let simd_len = dst.len() & !3;
    let inv_wx_scalar = 1.0 - wx;
    let inv_wy_scalar = 1.0 - wy;
    let wx = _mm_set1_ps(wx);
    let inv_wx = _mm_set1_ps(inv_wx_scalar);
    let wy = _mm_set1_ps(wy);
    let inv_wy = _mm_set1_ps(inv_wy_scalar);
    let half = _mm_set1_ps(0.5);
    let mut lanes = [0i32; 4];
    let mut x = 0usize;
    while x < simd_len {
        let sx = (dst_start_x + x) as i32 + base_x;
        debug_assert!(sx >= 0);
        let sx = sx as usize;
        let p00 = unsafe { load_u8x4_as_f32(row0.as_ptr().add(sx)) };
        let p10 = unsafe { load_u8x4_as_f32(row0.as_ptr().add(sx + 1)) };
        let p01 = unsafe { load_u8x4_as_f32(row1.as_ptr().add(sx)) };
        let p11 = unsafe { load_u8x4_as_f32(row1.as_ptr().add(sx + 1)) };
        let top = _mm_add_ps(_mm_mul_ps(p00, inv_wx), _mm_mul_ps(p10, wx));
        let bottom = _mm_add_ps(_mm_mul_ps(p01, inv_wx), _mm_mul_ps(p11, wx));
        let value = _mm_add_ps(
            _mm_add_ps(_mm_mul_ps(top, inv_wy), _mm_mul_ps(bottom, wy)),
            half,
        );
        let rounded = _mm_cvttps_epi32(value);
        unsafe { _mm_storeu_si128(lanes.as_mut_ptr() as *mut __m128i, rounded) };
        dst[x] = lanes[0] as u8;
        dst[x + 1] = lanes[1] as u8;
        dst[x + 2] = lanes[2] as u8;
        dst[x + 3] = lanes[3] as u8;
        x += 4;
    }
    x
}

#[target_feature(enable = "sse2")]
#[inline]
unsafe fn load_u8x4_as_f32(ptr: *const u8) -> __m128 {
    let bytes = unsafe { _mm_cvtsi32_si128(std::ptr::read_unaligned(ptr as *const i32)) };
    let words = _mm_unpacklo_epi8(bytes, _mm_setzero_si128());
    let dwords = _mm_unpacklo_epi16(words, _mm_setzero_si128());
    _mm_cvtepi32_ps(dwords)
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
