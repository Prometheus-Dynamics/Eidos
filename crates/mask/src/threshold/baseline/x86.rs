#![allow(unsafe_code)]

#[cfg(target_arch = "x86")]
use std::arch::x86::{
    __m128i, _mm_add_epi16, _mm_and_si128, _mm_cmpgt_epi16, _mm_loadl_epi64, _mm_loadu_si128,
    _mm_packus_epi16, _mm_set1_epi16, _mm_setzero_si128, _mm_slli_epi16, _mm_storel_epi64,
    _mm_unpacklo_epi8,
};
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::{
    __m128i, _mm_add_epi16, _mm_and_si128, _mm_cmpgt_epi16, _mm_loadl_epi64, _mm_loadu_si128,
    _mm_packus_epi16, _mm_set1_epi16, _mm_setzero_si128, _mm_slli_epi16, _mm_storel_epi64,
    _mm_unpacklo_epi8,
};

pub(crate) fn adaptive_mean_radius3_offset5_threshold_row_u16(
    src_data: &[u8],
    column_sums: &[u16],
    dst_data: &mut [u8],
    width: usize,
) -> usize {
    if !is_x86_feature_detected!("sse2") {
        return 3;
    }
    let len = width
        .min(src_data.len())
        .min(column_sums.len())
        .min(dst_data.len());
    unsafe {
        adaptive_mean_radius3_offset5_threshold_row_u16_sse2(src_data, column_sums, dst_data, len)
    }
}

#[target_feature(enable = "sse2")]
unsafe fn adaptive_mean_radius3_offset5_threshold_row_u16_sse2(
    src_data: &[u8],
    column_sums: &[u16],
    dst_data: &mut [u8],
    width: usize,
) -> usize {
    const RADIUS: usize = 3;
    if width <= RADIUS * 2 {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    let half_count = _mm_set1_epi16(24);
    let offset_term = _mm_set1_epi16(294);
    let byte_mask = _mm_set1_epi16(255);
    let zero = _mm_setzero_si128();
    let mut x = RADIUS;
    while x + 8 <= interior_end {
        let c0 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x - 3) as *const __m128i) };
        let c1 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x - 2) as *const __m128i) };
        let c2 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x - 1) as *const __m128i) };
        let c3 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x) as *const __m128i) };
        let c4 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x + 1) as *const __m128i) };
        let c5 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x + 2) as *const __m128i) };
        let c6 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x + 3) as *const __m128i) };
        let window = _mm_add_epi16(
            _mm_add_epi16(_mm_add_epi16(c0, c1), _mm_add_epi16(c2, c3)),
            _mm_add_epi16(_mm_add_epi16(c4, c5), c6),
        );
        let lhs = _mm_add_epi16(window, half_count);
        let src = unsafe { _mm_loadl_epi64(src_data.as_ptr().add(x) as *const __m128i) };
        let src = _mm_unpacklo_epi8(src, zero);
        let upper = _mm_add_epi16(mul_u16_by_49(src), offset_term);
        let mask = _mm_and_si128(_mm_cmpgt_epi16(upper, lhs), byte_mask);
        let packed = _mm_packus_epi16(mask, zero);
        unsafe { _mm_storel_epi64(dst_data.as_mut_ptr().add(x) as *mut __m128i, packed) };
        x += 8;
    }
    x
}

#[target_feature(enable = "sse2")]
fn mul_u16_by_49(value: __m128i) -> __m128i {
    _mm_add_epi16(
        _mm_add_epi16(_mm_slli_epi16(value, 5), _mm_slli_epi16(value, 4)),
        value,
    )
}
