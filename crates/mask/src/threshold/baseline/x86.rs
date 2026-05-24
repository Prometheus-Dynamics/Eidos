#![allow(unsafe_code)]

use crate::{CompactRunImage, RowRun, ThresholdPolarity};
#[cfg(target_arch = "x86")]
use std::arch::x86::{
    __m128i, __m256i, _mm_add_epi16, _mm_add_epi32, _mm_and_si128, _mm_andnot_si128,
    _mm_cmpeq_epi8, _mm_cmpgt_epi8, _mm_cmpgt_epi16, _mm_loadl_epi64, _mm_loadu_si128,
    _mm_movemask_epi8, _mm_mullo_epi16, _mm_or_si128, _mm_packus_epi16, _mm_set1_epi8,
    _mm_set1_epi16, _mm_setzero_si128, _mm_slli_epi16, _mm_storel_epi64, _mm_storeu_si128,
    _mm_sub_epi16, _mm_sub_epi32, _mm_unpackhi_epi8, _mm_unpackhi_epi16, _mm_unpacklo_epi8,
    _mm_unpacklo_epi16, _mm_xor_si128, _mm256_add_epi16, _mm256_add_epi32, _mm256_and_si256,
    _mm256_castsi256_ps, _mm256_castsi256_si128, _mm256_cmpgt_epi16, _mm256_cmpgt_epi32,
    _mm256_cvtepu8_epi16, _mm256_cvtepu8_epi32, _mm256_cvtepu16_epi32, _mm256_extracti128_si256,
    _mm256_loadu_si256, _mm256_movemask_ps, _mm256_mullo_epi32, _mm256_packus_epi16,
    _mm256_set1_epi8, _mm256_set1_epi16, _mm256_set1_epi32, _mm256_setzero_si256,
    _mm256_slli_epi16, _mm256_storeu_si256, _mm256_sub_epi16, _mm256_xor_si256,
};
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::{
    __m128i, __m256i, _mm_add_epi16, _mm_add_epi32, _mm_and_si128, _mm_andnot_si128,
    _mm_cmpeq_epi8, _mm_cmpgt_epi8, _mm_cmpgt_epi16, _mm_loadl_epi64, _mm_loadu_si128,
    _mm_movemask_epi8, _mm_mullo_epi16, _mm_or_si128, _mm_packus_epi16, _mm_set1_epi8,
    _mm_set1_epi16, _mm_setzero_si128, _mm_slli_epi16, _mm_storel_epi64, _mm_storeu_si128,
    _mm_sub_epi16, _mm_sub_epi32, _mm_unpackhi_epi8, _mm_unpackhi_epi16, _mm_unpacklo_epi8,
    _mm_unpacklo_epi16, _mm_xor_si128, _mm256_add_epi16, _mm256_add_epi32, _mm256_and_si256,
    _mm256_castsi256_ps, _mm256_castsi256_si128, _mm256_cmpgt_epi16, _mm256_cmpgt_epi32,
    _mm256_cvtepu8_epi16, _mm256_cvtepu8_epi32, _mm256_cvtepu16_epi32, _mm256_extracti128_si256,
    _mm256_loadu_si256, _mm256_movemask_ps, _mm256_mullo_epi32, _mm256_packus_epi16,
    _mm256_set1_epi8, _mm256_set1_epi16, _mm256_set1_epi32, _mm256_setzero_si256,
    _mm256_slli_epi16, _mm256_storeu_si256, _mm256_sub_epi16, _mm256_xor_si256,
};

pub(crate) fn add_u8_to_u16_row(data: &[u8], stride: usize, column_sums: &mut [u16]) -> usize {
    if stride == 0 || !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return 0;
    }
    let len = column_sums.len().min(data.len() / stride);
    match stride {
        1 if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2) => unsafe {
            add_u8_to_u16_row_stride1_avx2(data, column_sums, len)
        },
        1 => unsafe { add_u8_to_u16_row_stride1_sse2(data, column_sums, len) },
        2 => unsafe { add_u8_to_u16_row_stride2_sse2(data, column_sums, len) },
        _ => 0,
    }
}

pub(crate) fn subtract_u8_from_u16_row(
    data: &[u8],
    stride: usize,
    column_sums: &mut [u16],
) -> usize {
    if stride == 0 || !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return 0;
    }
    let len = column_sums.len().min(data.len() / stride);
    match stride {
        1 if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2) => unsafe {
            subtract_u8_from_u16_row_stride1_avx2(data, column_sums, len)
        },
        1 => unsafe { subtract_u8_from_u16_row_stride1_sse2(data, column_sums, len) },
        2 => unsafe { subtract_u8_from_u16_row_stride2_sse2(data, column_sums, len) },
        _ => 0,
    }
}

pub(crate) fn add_sub_u8_rows_to_u16_row(
    add_data: &[u8],
    sub_data: &[u8],
    stride: usize,
    column_sums: &mut [u16],
) -> usize {
    if stride == 0 || !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return 0;
    }
    let len = column_sums
        .len()
        .min(add_data.len() / stride)
        .min(sub_data.len() / stride);
    match stride {
        1 if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2) => unsafe {
            add_sub_u8_rows_to_u16_row_stride1_avx2(add_data, sub_data, column_sums, len)
        },
        1 => unsafe {
            add_sub_u8_rows_to_u16_row_stride1_sse2(add_data, sub_data, column_sums, len)
        },
        2 => unsafe {
            add_sub_u8_rows_to_u16_row_stride2_sse2(add_data, sub_data, column_sums, len)
        },
        _ => 0,
    }
}

pub(crate) fn gaussian_radius3_vertical_u16(
    rows: [&[u8]; 7],
    column_sums: &mut [u16],
    width: usize,
) -> usize {
    if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return 0;
    }
    let len = rows
        .iter()
        .fold(width.min(column_sums.len()), |len, row| len.min(row.len()));
    unsafe { gaussian_radius3_vertical_u16_sse2(rows, column_sums, len) }
}

pub(crate) fn add_local_stats_radius3_row(
    data: &[u8],
    stride: usize,
    column_sums: &mut [u16],
    column_squared_sums: &mut [u32],
    width: usize,
) -> usize {
    if stride == 0 || !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return 0;
    }
    let len = width
        .min(column_sums.len())
        .min(column_squared_sums.len())
        .min(data.len() / stride);
    match stride {
        1 => unsafe {
            add_local_stats_radius3_row_stride1_sse2(data, column_sums, column_squared_sums, len)
        },
        2 => unsafe {
            add_local_stats_radius3_row_stride2_sse2(data, column_sums, column_squared_sums, len)
        },
        _ => 0,
    }
}

pub(crate) fn subtract_local_stats_radius3_row(
    data: &[u8],
    stride: usize,
    column_sums: &mut [u16],
    column_squared_sums: &mut [u32],
    width: usize,
) -> usize {
    if stride == 0 || !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return 0;
    }
    let len = width
        .min(column_sums.len())
        .min(column_squared_sums.len())
        .min(data.len() / stride);
    match stride {
        1 => unsafe {
            subtract_local_stats_radius3_row_stride1_sse2(
                data,
                column_sums,
                column_squared_sums,
                len,
            )
        },
        2 => unsafe {
            subtract_local_stats_radius3_row_stride2_sse2(
                data,
                column_sums,
                column_squared_sums,
                len,
            )
        },
        _ => 0,
    }
}

#[target_feature(enable = "avx2")]
unsafe fn add_u8_to_u16_row_stride1_avx2(
    data: &[u8],
    column_sums: &mut [u16],
    len: usize,
) -> usize {
    let simd_len = len & !31;
    let mut x = 0usize;
    while x < simd_len {
        let bytes0 = unsafe { _mm_loadu_si128(data.as_ptr().add(x) as *const __m128i) };
        let bytes1 = unsafe { _mm_loadu_si128(data.as_ptr().add(x + 16) as *const __m128i) };
        let values0 = _mm256_cvtepu8_epi16(bytes0);
        let values1 = _mm256_cvtepu8_epi16(bytes1);
        let sums0 = unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x) as *const __m256i) };
        let sums1 =
            unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x + 16) as *const __m256i) };
        unsafe {
            _mm256_storeu_si256(
                column_sums.as_mut_ptr().add(x) as *mut __m256i,
                _mm256_add_epi16(sums0, values0),
            );
            _mm256_storeu_si256(
                column_sums.as_mut_ptr().add(x + 16) as *mut __m256i,
                _mm256_add_epi16(sums1, values1),
            );
        }
        x += 32;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn add_u8_to_u16_row_stride1_sse2(
    data: &[u8],
    column_sums: &mut [u16],
    len: usize,
) -> usize {
    let zero = _mm_setzero_si128();
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let bytes = unsafe { _mm_loadu_si128(data.as_ptr().add(x) as *const __m128i) };
        let lo = _mm_unpacklo_epi8(bytes, zero);
        let hi = _mm_unpackhi_epi8(bytes, zero);
        let sums_lo = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x) as *const __m128i) };
        let sums_hi = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x + 8) as *const __m128i) };
        unsafe {
            _mm_storeu_si128(
                column_sums.as_mut_ptr().add(x) as *mut __m128i,
                _mm_add_epi16(sums_lo, lo),
            );
            _mm_storeu_si128(
                column_sums.as_mut_ptr().add(x + 8) as *mut __m128i,
                _mm_add_epi16(sums_hi, hi),
            );
        }
        x += 16;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn add_u8_to_u16_row_stride2_sse2(
    data: &[u8],
    column_sums: &mut [u16],
    len: usize,
) -> usize {
    let byte_mask = _mm_set1_epi16(255);
    let simd_len = len & !7;
    let mut x = 0usize;
    while x < simd_len {
        let bytes = unsafe { _mm_loadu_si128(data.as_ptr().add(x * 2) as *const __m128i) };
        let values = _mm_and_si128(bytes, byte_mask);
        let sums = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x) as *const __m128i) };
        unsafe {
            _mm_storeu_si128(
                column_sums.as_mut_ptr().add(x) as *mut __m128i,
                _mm_add_epi16(sums, values),
            )
        };
        x += 8;
    }
    x
}

#[target_feature(enable = "avx2")]
unsafe fn subtract_u8_from_u16_row_stride1_avx2(
    data: &[u8],
    column_sums: &mut [u16],
    len: usize,
) -> usize {
    let simd_len = len & !31;
    let mut x = 0usize;
    while x < simd_len {
        let bytes0 = unsafe { _mm_loadu_si128(data.as_ptr().add(x) as *const __m128i) };
        let bytes1 = unsafe { _mm_loadu_si128(data.as_ptr().add(x + 16) as *const __m128i) };
        let values0 = _mm256_cvtepu8_epi16(bytes0);
        let values1 = _mm256_cvtepu8_epi16(bytes1);
        let sums0 = unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x) as *const __m256i) };
        let sums1 =
            unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x + 16) as *const __m256i) };
        unsafe {
            _mm256_storeu_si256(
                column_sums.as_mut_ptr().add(x) as *mut __m256i,
                _mm256_sub_epi16(sums0, values0),
            );
            _mm256_storeu_si256(
                column_sums.as_mut_ptr().add(x + 16) as *mut __m256i,
                _mm256_sub_epi16(sums1, values1),
            );
        }
        x += 32;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn subtract_u8_from_u16_row_stride1_sse2(
    data: &[u8],
    column_sums: &mut [u16],
    len: usize,
) -> usize {
    let zero = _mm_setzero_si128();
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let bytes = unsafe { _mm_loadu_si128(data.as_ptr().add(x) as *const __m128i) };
        let lo = _mm_unpacklo_epi8(bytes, zero);
        let hi = _mm_unpackhi_epi8(bytes, zero);
        let sums_lo = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x) as *const __m128i) };
        let sums_hi = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x + 8) as *const __m128i) };
        unsafe {
            _mm_storeu_si128(
                column_sums.as_mut_ptr().add(x) as *mut __m128i,
                _mm_sub_epi16(sums_lo, lo),
            );
            _mm_storeu_si128(
                column_sums.as_mut_ptr().add(x + 8) as *mut __m128i,
                _mm_sub_epi16(sums_hi, hi),
            );
        }
        x += 16;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn subtract_u8_from_u16_row_stride2_sse2(
    data: &[u8],
    column_sums: &mut [u16],
    len: usize,
) -> usize {
    let byte_mask = _mm_set1_epi16(255);
    let simd_len = len & !7;
    let mut x = 0usize;
    while x < simd_len {
        let bytes = unsafe { _mm_loadu_si128(data.as_ptr().add(x * 2) as *const __m128i) };
        let values = _mm_and_si128(bytes, byte_mask);
        let sums = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x) as *const __m128i) };
        unsafe {
            _mm_storeu_si128(
                column_sums.as_mut_ptr().add(x) as *mut __m128i,
                _mm_sub_epi16(sums, values),
            )
        };
        x += 8;
    }
    x
}

#[target_feature(enable = "avx2")]
unsafe fn add_sub_u8_rows_to_u16_row_stride1_avx2(
    add_data: &[u8],
    sub_data: &[u8],
    column_sums: &mut [u16],
    len: usize,
) -> usize {
    let simd_len = len & !31;
    let mut x = 0usize;
    while x < simd_len {
        let add0 = unsafe { _mm_loadu_si128(add_data.as_ptr().add(x) as *const __m128i) };
        let add1 = unsafe { _mm_loadu_si128(add_data.as_ptr().add(x + 16) as *const __m128i) };
        let sub0 = unsafe { _mm_loadu_si128(sub_data.as_ptr().add(x) as *const __m128i) };
        let sub1 = unsafe { _mm_loadu_si128(sub_data.as_ptr().add(x + 16) as *const __m128i) };
        let add0 = _mm256_cvtepu8_epi16(add0);
        let add1 = _mm256_cvtepu8_epi16(add1);
        let sub0 = _mm256_cvtepu8_epi16(sub0);
        let sub1 = _mm256_cvtepu8_epi16(sub1);
        let sums0 = unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x) as *const __m256i) };
        let sums1 =
            unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x + 16) as *const __m256i) };
        unsafe {
            _mm256_storeu_si256(
                column_sums.as_mut_ptr().add(x) as *mut __m256i,
                _mm256_sub_epi16(_mm256_add_epi16(sums0, add0), sub0),
            );
            _mm256_storeu_si256(
                column_sums.as_mut_ptr().add(x + 16) as *mut __m256i,
                _mm256_sub_epi16(_mm256_add_epi16(sums1, add1), sub1),
            );
        }
        x += 32;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn add_sub_u8_rows_to_u16_row_stride1_sse2(
    add_data: &[u8],
    sub_data: &[u8],
    column_sums: &mut [u16],
    len: usize,
) -> usize {
    let zero = _mm_setzero_si128();
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let add = unsafe { _mm_loadu_si128(add_data.as_ptr().add(x) as *const __m128i) };
        let sub = unsafe { _mm_loadu_si128(sub_data.as_ptr().add(x) as *const __m128i) };
        let add_lo = _mm_unpacklo_epi8(add, zero);
        let add_hi = _mm_unpackhi_epi8(add, zero);
        let sub_lo = _mm_unpacklo_epi8(sub, zero);
        let sub_hi = _mm_unpackhi_epi8(sub, zero);
        let sums_lo = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x) as *const __m128i) };
        let sums_hi = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x + 8) as *const __m128i) };
        unsafe {
            _mm_storeu_si128(
                column_sums.as_mut_ptr().add(x) as *mut __m128i,
                _mm_sub_epi16(_mm_add_epi16(sums_lo, add_lo), sub_lo),
            );
            _mm_storeu_si128(
                column_sums.as_mut_ptr().add(x + 8) as *mut __m128i,
                _mm_sub_epi16(_mm_add_epi16(sums_hi, add_hi), sub_hi),
            );
        }
        x += 16;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn add_sub_u8_rows_to_u16_row_stride2_sse2(
    add_data: &[u8],
    sub_data: &[u8],
    column_sums: &mut [u16],
    len: usize,
) -> usize {
    let byte_mask = _mm_set1_epi16(255);
    let simd_len = len & !7;
    let mut x = 0usize;
    while x < simd_len {
        let add = unsafe { _mm_loadu_si128(add_data.as_ptr().add(x * 2) as *const __m128i) };
        let sub = unsafe { _mm_loadu_si128(sub_data.as_ptr().add(x * 2) as *const __m128i) };
        let add = _mm_and_si128(add, byte_mask);
        let sub = _mm_and_si128(sub, byte_mask);
        let sums = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x) as *const __m128i) };
        unsafe {
            _mm_storeu_si128(
                column_sums.as_mut_ptr().add(x) as *mut __m128i,
                _mm_sub_epi16(_mm_add_epi16(sums, add), sub),
            )
        };
        x += 8;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn gaussian_radius3_vertical_u16_sse2(
    rows: [&[u8]; 7],
    column_sums: &mut [u16],
    len: usize,
) -> usize {
    let zero = _mm_setzero_si128();
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let r0 = unsafe { _mm_loadu_si128(rows[0].as_ptr().add(x) as *const __m128i) };
        let r1 = unsafe { _mm_loadu_si128(rows[1].as_ptr().add(x) as *const __m128i) };
        let r2 = unsafe { _mm_loadu_si128(rows[2].as_ptr().add(x) as *const __m128i) };
        let r3 = unsafe { _mm_loadu_si128(rows[3].as_ptr().add(x) as *const __m128i) };
        let r4 = unsafe { _mm_loadu_si128(rows[4].as_ptr().add(x) as *const __m128i) };
        let r5 = unsafe { _mm_loadu_si128(rows[5].as_ptr().add(x) as *const __m128i) };
        let r6 = unsafe { _mm_loadu_si128(rows[6].as_ptr().add(x) as *const __m128i) };

        let lo = gaussian_radius3_vertical_half_u16(
            _mm_unpacklo_epi8(r0, zero),
            _mm_unpacklo_epi8(r1, zero),
            _mm_unpacklo_epi8(r2, zero),
            _mm_unpacklo_epi8(r3, zero),
            _mm_unpacklo_epi8(r4, zero),
            _mm_unpacklo_epi8(r5, zero),
            _mm_unpacklo_epi8(r6, zero),
        );
        let hi = gaussian_radius3_vertical_half_u16(
            _mm_unpackhi_epi8(r0, zero),
            _mm_unpackhi_epi8(r1, zero),
            _mm_unpackhi_epi8(r2, zero),
            _mm_unpackhi_epi8(r3, zero),
            _mm_unpackhi_epi8(r4, zero),
            _mm_unpackhi_epi8(r5, zero),
            _mm_unpackhi_epi8(r6, zero),
        );
        unsafe {
            _mm_storeu_si128(column_sums.as_mut_ptr().add(x) as *mut __m128i, lo);
            _mm_storeu_si128(column_sums.as_mut_ptr().add(x + 8) as *mut __m128i, hi);
        }
        x += 16;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn add_local_stats_radius3_row_stride1_sse2(
    data: &[u8],
    column_sums: &mut [u16],
    column_squared_sums: &mut [u32],
    len: usize,
) -> usize {
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let values = unsafe { _mm_loadu_si128(data.as_ptr().add(x) as *const __m128i) };
        let (lo, hi) = unpack_u8_to_u16(values);
        add_local_stats_half_u16(lo, column_sums, column_squared_sums, x);
        add_local_stats_half_u16(hi, column_sums, column_squared_sums, x + 8);
        x += 16;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn add_local_stats_radius3_row_stride2_sse2(
    data: &[u8],
    column_sums: &mut [u16],
    column_squared_sums: &mut [u32],
    len: usize,
) -> usize {
    let byte_mask = _mm_set1_epi16(255);
    let simd_len = len & !7;
    let mut x = 0usize;
    while x < simd_len {
        let values = unsafe { _mm_loadu_si128(data.as_ptr().add(x * 2) as *const __m128i) };
        add_local_stats_half_u16(
            _mm_and_si128(values, byte_mask),
            column_sums,
            column_squared_sums,
            x,
        );
        x += 8;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn subtract_local_stats_radius3_row_stride1_sse2(
    data: &[u8],
    column_sums: &mut [u16],
    column_squared_sums: &mut [u32],
    len: usize,
) -> usize {
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let values = unsafe { _mm_loadu_si128(data.as_ptr().add(x) as *const __m128i) };
        let (lo, hi) = unpack_u8_to_u16(values);
        subtract_local_stats_half_u16(lo, column_sums, column_squared_sums, x);
        subtract_local_stats_half_u16(hi, column_sums, column_squared_sums, x + 8);
        x += 16;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn subtract_local_stats_radius3_row_stride2_sse2(
    data: &[u8],
    column_sums: &mut [u16],
    column_squared_sums: &mut [u32],
    len: usize,
) -> usize {
    let byte_mask = _mm_set1_epi16(255);
    let simd_len = len & !7;
    let mut x = 0usize;
    while x < simd_len {
        let values = unsafe { _mm_loadu_si128(data.as_ptr().add(x * 2) as *const __m128i) };
        subtract_local_stats_half_u16(
            _mm_and_si128(values, byte_mask),
            column_sums,
            column_squared_sums,
            x,
        );
        x += 8;
    }
    x
}

#[target_feature(enable = "sse2")]
fn unpack_u8_to_u16(values: __m128i) -> (__m128i, __m128i) {
    let zero = _mm_setzero_si128();
    (
        _mm_unpacklo_epi8(values, zero),
        _mm_unpackhi_epi8(values, zero),
    )
}

#[target_feature(enable = "sse2")]
fn square_u16_to_u32(values: __m128i) -> (__m128i, __m128i) {
    let squared = _mm_mullo_epi16(values, values);
    let zero = _mm_setzero_si128();
    (
        _mm_unpacklo_epi16(squared, zero),
        _mm_unpackhi_epi16(squared, zero),
    )
}

#[target_feature(enable = "sse2")]
fn add_local_stats_half_u16(
    values: __m128i,
    column_sums: &mut [u16],
    column_squared_sums: &mut [u32],
    x: usize,
) {
    let sums = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x) as *const __m128i) };
    let (sq_lo, sq_hi) = square_u16_to_u32(values);
    let squared_lo =
        unsafe { _mm_loadu_si128(column_squared_sums.as_ptr().add(x) as *const __m128i) };
    let squared_hi =
        unsafe { _mm_loadu_si128(column_squared_sums.as_ptr().add(x + 4) as *const __m128i) };
    unsafe {
        _mm_storeu_si128(
            column_sums.as_mut_ptr().add(x) as *mut __m128i,
            _mm_add_epi16(sums, values),
        );
        _mm_storeu_si128(
            column_squared_sums.as_mut_ptr().add(x) as *mut __m128i,
            _mm_add_epi32(squared_lo, sq_lo),
        );
        _mm_storeu_si128(
            column_squared_sums.as_mut_ptr().add(x + 4) as *mut __m128i,
            _mm_add_epi32(squared_hi, sq_hi),
        );
    }
}

#[target_feature(enable = "sse2")]
fn subtract_local_stats_half_u16(
    values: __m128i,
    column_sums: &mut [u16],
    column_squared_sums: &mut [u32],
    x: usize,
) {
    let sums = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x) as *const __m128i) };
    let (sq_lo, sq_hi) = square_u16_to_u32(values);
    let squared_lo =
        unsafe { _mm_loadu_si128(column_squared_sums.as_ptr().add(x) as *const __m128i) };
    let squared_hi =
        unsafe { _mm_loadu_si128(column_squared_sums.as_ptr().add(x + 4) as *const __m128i) };
    unsafe {
        _mm_storeu_si128(
            column_sums.as_mut_ptr().add(x) as *mut __m128i,
            _mm_sub_epi16(sums, values),
        );
        _mm_storeu_si128(
            column_squared_sums.as_mut_ptr().add(x) as *mut __m128i,
            _mm_sub_epi32(squared_lo, sq_lo),
        );
        _mm_storeu_si128(
            column_squared_sums.as_mut_ptr().add(x + 4) as *mut __m128i,
            _mm_sub_epi32(squared_hi, sq_hi),
        );
    }
}

#[target_feature(enable = "sse2")]
fn gaussian_radius3_vertical_half_u16(
    r0: __m128i,
    r1: __m128i,
    r2: __m128i,
    r3: __m128i,
    r4: __m128i,
    r5: __m128i,
    r6: __m128i,
) -> __m128i {
    _mm_add_epi16(
        _mm_add_epi16(r0, r6),
        _mm_add_epi16(
            _mm_add_epi16(mul_u16_by_6(r1), mul_u16_by_6(r5)),
            _mm_add_epi16(
                _mm_add_epi16(mul_u16_by_15(r2), mul_u16_by_15(r4)),
                mul_u16_by_20(r3),
            ),
        ),
    )
}

#[allow(dead_code)]
pub(crate) fn adaptive_mean_radius3_offset5_threshold_row_u16(
    src_data: &[u8],
    src_stride: usize,
    column_sums: &[u16],
    dst_data: &mut [u8],
    width: usize,
) -> usize {
    adaptive_mean_radius3_offset_threshold_row_u16(
        src_data,
        src_stride,
        column_sums,
        dst_data,
        width,
        5,
        ThresholdPolarity::Binary,
    )
}

pub(crate) fn adaptive_mean_radius3_offset_threshold_row_u16(
    src_data: &[u8],
    src_stride: usize,
    column_sums: &[u16],
    dst_data: &mut [u8],
    width: usize,
    offset: i16,
    polarity: ThresholdPolarity,
) -> usize {
    if src_stride == 0
        || !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2)
    {
        return 3;
    }
    let Ok(offset) = u16::try_from(offset.saturating_add(1)) else {
        return 3;
    };
    let len = width
        .min(src_data.len() / src_stride)
        .min(column_sums.len())
        .min(dst_data.len());
    if src_stride == 1 {
        if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2) {
            return unsafe {
                adaptive_mean_radius3_offset5_threshold_row_u16_avx2(
                    src_data,
                    column_sums,
                    dst_data,
                    len,
                    offset,
                    polarity,
                )
            };
        }
        unsafe {
            adaptive_mean_radius3_offset5_threshold_row_u16_sse2(
                src_data,
                column_sums,
                dst_data,
                len,
                offset,
                polarity,
            )
        }
    } else if src_stride == 2 {
        unsafe {
            adaptive_mean_radius3_offset5_threshold_row_u16_strided2_sse2(
                src_data,
                column_sums,
                dst_data,
                len,
                offset,
                polarity,
            )
        }
    } else {
        3
    }
}

pub(crate) fn adaptive_mean_radius3_offset_threshold_row_compact_runs_u16(
    src_data: &[u8],
    src_stride: usize,
    column_sums: &[u16],
    width: usize,
    offset: i16,
    polarity: ThresholdPolarity,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) -> usize {
    if src_stride == 0
        || !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2)
    {
        return 3;
    }
    let Ok(offset) = u16::try_from(offset.saturating_add(1)) else {
        return 3;
    };
    let len = width
        .min(src_data.len() / src_stride)
        .min(column_sums.len());
    if src_stride == 1 {
        unsafe {
            return adaptive_mean_radius3_offset_threshold_row_compact_runs_u16_sse2(
                src_data,
                column_sums,
                len,
                offset,
                polarity,
                run_start,
                runs,
            );
        }
    }
    3
}

pub(crate) fn adaptive_mean_box_offset_threshold_row_compact_runs_u16<const RADIUS: usize>(
    src_data: &[u8],
    src_stride: usize,
    column_sums: &[u16],
    width: usize,
    offset: i16,
    polarity: ThresholdPolarity,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) -> usize {
    if src_stride != 1
        || !(4..=7).contains(&RADIUS)
        || !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2)
    {
        return RADIUS.min(width);
    }
    let Ok(offset) = u16::try_from(offset.saturating_add(1)) else {
        return RADIUS.min(width);
    };
    let len = width
        .min(src_data.len() / src_stride)
        .min(column_sums.len());
    unsafe {
        adaptive_mean_box_offset_threshold_row_compact_runs_u16_sse2::<RADIUS>(
            src_data,
            column_sums,
            len,
            offset,
            polarity,
            run_start,
            runs,
        )
    }
}

pub(crate) fn adaptive_mean_radius3_offset_threshold_row_bitmask_u16(
    src_data: &[u8],
    src_stride: usize,
    column_sums: &[u16],
    width: usize,
    offset: i16,
    polarity: ThresholdPolarity,
    row_words: &mut [u64],
) -> usize {
    if src_stride != 1 {
        return 3;
    }
    let Ok(offset) = u16::try_from(offset.saturating_add(1)) else {
        return 3;
    };
    let len = width.min(column_sums.len()).min(src_data.len());
    if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2) {
        unsafe {
            return adaptive_mean_radius3_offset_threshold_row_bitmask_u16_avx2(
                src_data,
                column_sums,
                len,
                offset,
                polarity,
                row_words,
            );
        }
    }
    if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return 3;
    }
    unsafe {
        adaptive_mean_radius3_offset_threshold_row_bitmask_u16_sse2(
            src_data,
            column_sums,
            len,
            offset,
            polarity,
            row_words,
        )
    }
}

pub(crate) fn adaptive_gaussian_radius3_offset5_threshold_row_u16(
    src_data: &[u8],
    src_stride: usize,
    row0: &[u16],
    row1: &[u16],
    row2: &[u16],
    row3: &[u16],
    row4: &[u16],
    row5: &[u16],
    row6: &[u16],
    dst_data: &mut [u8],
    width: usize,
) -> usize {
    if src_stride != 1
        || !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2)
    {
        return 3;
    }
    let len = width
        .min(src_data.len())
        .min(row0.len())
        .min(row1.len())
        .min(row2.len())
        .min(row3.len())
        .min(row4.len())
        .min(row5.len())
        .min(row6.len())
        .min(dst_data.len());
    unsafe {
        adaptive_gaussian_radius3_offset5_threshold_row_u16_avx2(
            src_data, row0, row1, row2, row3, row4, row5, row6, dst_data, len,
        )
    }
}

#[target_feature(enable = "avx2")]
unsafe fn adaptive_gaussian_radius3_offset5_threshold_row_u16_avx2(
    src_data: &[u8],
    row0: &[u16],
    row1: &[u16],
    row2: &[u16],
    row3: &[u16],
    row4: &[u16],
    row5: &[u16],
    row6: &[u16],
    dst_data: &mut [u8],
    width: usize,
) -> usize {
    const RADIUS: usize = 3;
    if width <= RADIUS * 2 {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    let half_count = _mm256_set1_epi32(2048);
    let offset_term = _mm256_set1_epi32(24_576);
    let full_weight = _mm256_set1_epi32(4096);
    let mut x = RADIUS;
    while x + 8 <= interior_end {
        let window = weighted_radius3_sum_u16x8_avx2(row0, row1, row2, row3, row4, row5, row6, x);
        let lhs = _mm256_add_epi32(window, half_count);
        let src = unsafe { _mm_loadl_epi64(src_data.as_ptr().add(x) as *const __m128i) };
        let src = _mm256_cvtepu8_epi32(src);
        let upper = _mm256_add_epi32(_mm256_mullo_epi32(src, full_weight), offset_term);
        let mask = _mm256_movemask_ps(_mm256_castsi256_ps(_mm256_cmpgt_epi32(upper, lhs)));
        for lane in 0..8 {
            dst_data[x + lane] = 0u8.wrapping_sub(((mask >> lane) & 1) as u8);
        }
        x += 8;
    }
    x
}

#[target_feature(enable = "avx2")]
fn weighted_radius3_sum_u16x8_avx2(
    row0: &[u16],
    row1: &[u16],
    row2: &[u16],
    row3: &[u16],
    row4: &[u16],
    row5: &[u16],
    row6: &[u16],
    x: usize,
) -> __m256i {
    let r0 = load_u16x8_as_u32_avx2(row0, x);
    let r1 = load_u16x8_as_u32_avx2(row1, x);
    let r2 = load_u16x8_as_u32_avx2(row2, x);
    let r3 = load_u16x8_as_u32_avx2(row3, x);
    let r4 = load_u16x8_as_u32_avx2(row4, x);
    let r5 = load_u16x8_as_u32_avx2(row5, x);
    let r6 = load_u16x8_as_u32_avx2(row6, x);
    _mm256_add_epi32(
        _mm256_add_epi32(
            _mm256_add_epi32(r0, r6),
            _mm256_add_epi32(
                _mm256_mullo_epi32(r1, _mm256_set1_epi32(6)),
                _mm256_mullo_epi32(r5, _mm256_set1_epi32(6)),
            ),
        ),
        _mm256_add_epi32(
            _mm256_add_epi32(
                _mm256_mullo_epi32(r2, _mm256_set1_epi32(15)),
                _mm256_mullo_epi32(r4, _mm256_set1_epi32(15)),
            ),
            _mm256_mullo_epi32(r3, _mm256_set1_epi32(20)),
        ),
    )
}

#[target_feature(enable = "avx2")]
fn load_u16x8_as_u32_avx2(values: &[u16], x: usize) -> __m256i {
    let packed = unsafe { _mm_loadu_si128(values.as_ptr().add(x) as *const __m128i) };
    _mm256_cvtepu16_epi32(packed)
}

#[target_feature(enable = "avx2")]
unsafe fn adaptive_mean_radius3_offset5_threshold_row_u16_avx2(
    src_data: &[u8],
    column_sums: &[u16],
    dst_data: &mut [u8],
    width: usize,
    offset: u16,
    polarity: ThresholdPolarity,
) -> usize {
    const RADIUS: usize = 3;
    if width <= RADIUS * 2 {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    let half_count = _mm256_set1_epi16(24);
    let offset_term = _mm256_set1_epi16((offset.saturating_mul(49)) as i16);
    let byte_mask = _mm256_set1_epi16(255);
    let zero = _mm256_setzero_si256();
    let invert_mask = match polarity {
        ThresholdPolarity::Binary => _mm256_setzero_si256(),
        ThresholdPolarity::BinaryInv => _mm256_set1_epi8(-1),
    };
    let mut x = RADIUS;
    while x + 16 <= interior_end {
        let c0 = unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x - 3) as *const __m256i) };
        let c1 = unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x - 2) as *const __m256i) };
        let c2 = unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x - 1) as *const __m256i) };
        let c3 = unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x) as *const __m256i) };
        let c4 = unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x + 1) as *const __m256i) };
        let c5 = unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x + 2) as *const __m256i) };
        let c6 = unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x + 3) as *const __m256i) };
        let window = _mm256_add_epi16(
            _mm256_add_epi16(_mm256_add_epi16(c0, c1), _mm256_add_epi16(c2, c3)),
            _mm256_add_epi16(_mm256_add_epi16(c4, c5), c6),
        );
        let lhs = _mm256_add_epi16(window, half_count);
        let src = unsafe { _mm_loadu_si128(src_data.as_ptr().add(x) as *const __m128i) };
        let src = _mm256_cvtepu8_epi16(src);
        let upper = _mm256_add_epi16(mul_u16_by_49_avx2(src), offset_term);
        let mask = _mm256_and_si256(_mm256_cmpgt_epi16(upper, lhs), byte_mask);
        let packed = _mm256_packus_epi16(mask, zero);
        let packed = _mm256_xor_si256(packed, invert_mask);
        let lo = _mm256_castsi256_si128(packed);
        let hi = _mm256_extracti128_si256::<1>(packed);
        unsafe {
            _mm_storel_epi64(dst_data.as_mut_ptr().add(x) as *mut __m128i, lo);
            _mm_storel_epi64(dst_data.as_mut_ptr().add(x + 8) as *mut __m128i, hi);
        }
        x += 16;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn adaptive_mean_radius3_offset5_threshold_row_u16_sse2(
    src_data: &[u8],
    column_sums: &[u16],
    dst_data: &mut [u8],
    width: usize,
    offset: u16,
    polarity: ThresholdPolarity,
) -> usize {
    const RADIUS: usize = 3;
    if width <= RADIUS * 2 {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    let half_count = _mm_set1_epi16(24);
    let offset_term = _mm_set1_epi16((offset.saturating_mul(49)) as i16);
    let byte_mask = _mm_set1_epi16(255);
    let zero = _mm_setzero_si128();
    let invert_mask = match polarity {
        ThresholdPolarity::Binary => _mm_setzero_si128(),
        ThresholdPolarity::BinaryInv => _mm_set1_epi8(-1),
    };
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
        let packed = _mm_xor_si128(packed, invert_mask);
        unsafe { _mm_storel_epi64(dst_data.as_mut_ptr().add(x) as *mut __m128i, packed) };
        x += 8;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn adaptive_mean_radius3_offset_threshold_row_compact_runs_u16_sse2(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    offset: u16,
    polarity: ThresholdPolarity,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) -> usize {
    const RADIUS: usize = 3;
    if width <= RADIUS * 2 {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    let half_count = _mm_set1_epi16(24);
    let offset_term = _mm_set1_epi16((offset.saturating_mul(49)) as i16);
    let byte_mask = _mm_set1_epi16(255);
    let zero = _mm_setzero_si128();
    let invert_mask = match polarity {
        ThresholdPolarity::Binary => _mm_setzero_si128(),
        ThresholdPolarity::BinaryInv => _mm_set1_epi8(-1),
    };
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
        let packed = _mm_xor_si128(_mm_packus_epi16(mask, zero), invert_mask);
        let bits = (_mm_movemask_epi8(packed) as u32) & 0xff;
        append_run_bits(bits, x, run_start, runs);
        x += 8;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn adaptive_mean_box_offset_threshold_row_compact_runs_u16_sse2<const RADIUS: usize>(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    offset: u16,
    polarity: ThresholdPolarity,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) -> usize {
    if width <= RADIUS * 2 || !(4..=7).contains(&RADIUS) {
        return RADIUS.min(width);
    }
    let full_width = RADIUS * 2 + 1;
    let count = (full_width * full_width) as i16;
    let interior_end = width - RADIUS;
    let half_count = _mm_set1_epi16(count / 2);
    let count_vec = _mm_set1_epi16(count);
    let offset_term = _mm_set1_epi16((offset.saturating_mul(count as u16)) as i16);
    let byte_mask = _mm_set1_epi16(255);
    let zero = _mm_setzero_si128();
    let invert_mask = match polarity {
        ThresholdPolarity::Binary => _mm_setzero_si128(),
        ThresholdPolarity::BinaryInv => _mm_set1_epi8(-1),
    };
    let mut x = RADIUS;
    while x + 8 <= interior_end {
        let mut window = _mm_setzero_si128();
        let base = x - RADIUS;
        for i in 0..full_width {
            let c =
                unsafe { _mm_loadu_si128(column_sums.as_ptr().add(base + i) as *const __m128i) };
            window = _mm_add_epi16(window, c);
        }
        let lhs = _mm_add_epi16(window, half_count);
        let src = unsafe { _mm_loadl_epi64(src_data.as_ptr().add(x) as *const __m128i) };
        let src = _mm_unpacklo_epi8(src, zero);
        let upper = _mm_add_epi16(_mm_mullo_epi16(src, count_vec), offset_term);
        let mask = _mm_and_si128(_mm_cmpgt_epi16(upper, lhs), byte_mask);
        let packed = _mm_xor_si128(_mm_packus_epi16(mask, zero), invert_mask);
        let bits = (_mm_movemask_epi8(packed) as u32) & 0xff;
        append_run_bits(bits, x, run_start, runs);
        x += 8;
    }
    x
}

#[target_feature(enable = "avx2")]
unsafe fn adaptive_mean_radius3_offset_threshold_row_bitmask_u16_avx2(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    offset: u16,
    polarity: ThresholdPolarity,
    row_words: &mut [u64],
) -> usize {
    const RADIUS: usize = 3;
    if width <= RADIUS * 2 {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    let half_count = _mm256_set1_epi16(24);
    let offset_term = _mm256_set1_epi16((offset.saturating_mul(49)) as i16);
    let byte_mask = _mm256_set1_epi16(255);
    let zero = _mm256_setzero_si256();
    let invert_mask = match polarity {
        ThresholdPolarity::Binary => _mm256_setzero_si256(),
        ThresholdPolarity::BinaryInv => _mm256_set1_epi8(-1),
    };
    let mut x = RADIUS;
    while x + 16 <= interior_end {
        let c0 = unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x - 3) as *const __m256i) };
        let c1 = unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x - 2) as *const __m256i) };
        let c2 = unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x - 1) as *const __m256i) };
        let c3 = unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x) as *const __m256i) };
        let c4 = unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x + 1) as *const __m256i) };
        let c5 = unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x + 2) as *const __m256i) };
        let c6 = unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x + 3) as *const __m256i) };
        let window = _mm256_add_epi16(
            _mm256_add_epi16(_mm256_add_epi16(c0, c1), _mm256_add_epi16(c2, c3)),
            _mm256_add_epi16(_mm256_add_epi16(c4, c5), c6),
        );
        let lhs = _mm256_add_epi16(window, half_count);
        let src = unsafe { _mm_loadu_si128(src_data.as_ptr().add(x) as *const __m128i) };
        let src = _mm256_cvtepu8_epi16(src);
        let upper = _mm256_add_epi16(mul_u16_by_49_avx2(src), offset_term);
        let mask = _mm256_and_si256(_mm256_cmpgt_epi16(upper, lhs), byte_mask);
        let packed = _mm256_xor_si256(_mm256_packus_epi16(mask, zero), invert_mask);
        let lo = _mm256_castsi256_si128(packed);
        let hi = _mm256_extracti128_si256::<1>(packed);
        let bits = ((_mm_movemask_epi8(lo) as u64) & 0xff)
            | (((_mm_movemask_epi8(hi) as u64) & 0xff) << 8);
        or_row_bits(row_words, x, bits);
        x += 16;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn adaptive_mean_radius3_offset_threshold_row_bitmask_u16_sse2(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    offset: u16,
    polarity: ThresholdPolarity,
    row_words: &mut [u64],
) -> usize {
    const RADIUS: usize = 3;
    if width <= RADIUS * 2 {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    let half_count = _mm_set1_epi16(24);
    let offset_term = _mm_set1_epi16((offset.saturating_mul(49)) as i16);
    let byte_mask = _mm_set1_epi16(255);
    let zero = _mm_setzero_si128();
    let invert_mask = match polarity {
        ThresholdPolarity::Binary => _mm_setzero_si128(),
        ThresholdPolarity::BinaryInv => _mm_set1_epi8(-1),
    };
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
        let packed = _mm_xor_si128(_mm_packus_epi16(mask, zero), invert_mask);
        let bits = (_mm_movemask_epi8(packed) as u64) & 0xff;
        or_row_bits(row_words, x, bits);
        x += 8;
    }
    x
}

#[inline(always)]
fn or_row_bits(row_words: &mut [u64], x: usize, bits: u64) {
    let word_index = x >> 6;
    let shift = x & 63;
    if let Some(word) = row_words.get_mut(word_index) {
        *word |= bits << shift;
    }
    if shift != 0 {
        if let Some(word) = row_words.get_mut(word_index + 1) {
            *word |= bits >> (64 - shift);
        }
    }
}

#[inline]
fn append_run_bits(
    mut bits: u32,
    base_x: usize,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) {
    const NO_RUN: usize = usize::MAX;
    for lane in 0..8 {
        let x = base_x + lane;
        if (bits & 1) != 0 {
            if *run_start == NO_RUN {
                *run_start = x;
            }
        } else if *run_start != NO_RUN {
            runs.push_run_reserved(RowRun {
                start_x: *run_start as u16,
                end_x: x as u16,
            });
            *run_start = NO_RUN;
        }
        bits >>= 1;
    }
}

#[target_feature(enable = "sse2")]
unsafe fn adaptive_mean_radius3_offset5_threshold_row_u16_strided2_sse2(
    src_data: &[u8],
    column_sums: &[u16],
    dst_data: &mut [u8],
    width: usize,
    offset: u16,
    polarity: ThresholdPolarity,
) -> usize {
    const RADIUS: usize = 3;
    if width <= RADIUS * 2 {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    let half_count = _mm_set1_epi16(24);
    let offset_term = _mm_set1_epi16((offset.saturating_mul(49)) as i16);
    let byte_mask = _mm_set1_epi16(255);
    let zero = _mm_setzero_si128();
    let invert_mask = match polarity {
        ThresholdPolarity::Binary => _mm_setzero_si128(),
        ThresholdPolarity::BinaryInv => _mm_set1_epi8(-1),
    };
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
        let src = unsafe { _mm_loadu_si128(src_data.as_ptr().add(x * 2) as *const __m128i) };
        let src = _mm_and_si128(src, byte_mask);
        let upper = _mm_add_epi16(mul_u16_by_49(src), offset_term);
        let mask = _mm_and_si128(_mm_cmpgt_epi16(upper, lhs), byte_mask);
        let packed = _mm_packus_epi16(mask, zero);
        let packed = _mm_xor_si128(packed, invert_mask);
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

#[target_feature(enable = "avx2")]
fn mul_u16_by_49_avx2(value: __m256i) -> __m256i {
    _mm256_add_epi16(
        _mm256_add_epi16(_mm256_slli_epi16(value, 5), _mm256_slli_epi16(value, 4)),
        value,
    )
}

#[target_feature(enable = "sse2")]
fn mul_u16_by_6(value: __m128i) -> __m128i {
    _mm_add_epi16(_mm_slli_epi16(value, 2), _mm_slli_epi16(value, 1))
}

#[target_feature(enable = "sse2")]
fn mul_u16_by_15(value: __m128i) -> __m128i {
    _mm_sub_epi16(_mm_slli_epi16(value, 4), value)
}

#[target_feature(enable = "sse2")]
fn mul_u16_by_20(value: __m128i) -> __m128i {
    _mm_add_epi16(_mm_slli_epi16(value, 4), _mm_slli_epi16(value, 2))
}

pub(crate) fn classify_hysteresis_native_row(
    data: &[u8],
    low: u8,
    high: u8,
    state: &mut [u8],
) -> usize {
    if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return 0;
    }
    let len = data.len().min(state.len());
    unsafe { classify_hysteresis_native_row_sse2(data, low, high, state, len) }
}

pub(crate) fn classify_hysteresis_strided2_row(
    data: &[u8],
    low: u8,
    high: u8,
    state: &mut [u8],
) -> usize {
    if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return 0;
    }
    let len = state.len().min(data.len() / 2);
    unsafe { classify_hysteresis_strided2_row_sse2(data, low, high, state, len) }
}

#[target_feature(enable = "sse2")]
unsafe fn classify_hysteresis_native_row_sse2(
    data: &[u8],
    low: u8,
    high: u8,
    state: &mut [u8],
    len: usize,
) -> usize {
    let sign = _mm_set1_epi8(i8::MIN);
    let one = _mm_set1_epi8(1);
    let two = _mm_set1_epi8(2);
    let low_cutoff = _mm_xor_si128(_mm_set1_epi8(low.wrapping_sub(1) as i8), sign);
    let high_cutoff = _mm_xor_si128(_mm_set1_epi8(high.wrapping_sub(1) as i8), sign);
    let mut x = 0usize;
    while x + 16 <= len {
        let values = unsafe { _mm_loadu_si128(data.as_ptr().add(x) as *const __m128i) };
        let biased = _mm_xor_si128(values, sign);
        let high_mask = if high == 0 {
            _mm_set1_epi8(-1)
        } else {
            _mm_cmpgt_epi8(biased, high_cutoff)
        };
        let low_mask = if low == 0 {
            _mm_set1_epi8(-1)
        } else {
            _mm_cmpgt_epi8(biased, low_cutoff)
        };
        let weak = _mm_and_si128(_mm_andnot_si128(high_mask, low_mask), one);
        let strong = _mm_and_si128(high_mask, two);
        let out = _mm_or_si128(weak, strong);
        unsafe { _mm_storeu_si128(state.as_mut_ptr().add(x) as *mut __m128i, out) };
        x += 16;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn classify_hysteresis_strided2_row_sse2(
    data: &[u8],
    low: u8,
    high: u8,
    state: &mut [u8],
    len: usize,
) -> usize {
    let byte_mask = _mm_set1_epi16(0x00ff);
    let sign = _mm_set1_epi8(i8::MIN);
    let one = _mm_set1_epi8(1);
    let two = _mm_set1_epi8(2);
    let low_cutoff = _mm_xor_si128(_mm_set1_epi8(low.wrapping_sub(1) as i8), sign);
    let high_cutoff = _mm_xor_si128(_mm_set1_epi8(high.wrapping_sub(1) as i8), sign);
    let mut x = 0usize;
    while x + 16 <= len {
        let byte = x * 2;
        let src0 = unsafe { _mm_loadu_si128(data.as_ptr().add(byte) as *const __m128i) };
        let src1 = unsafe { _mm_loadu_si128(data.as_ptr().add(byte + 16) as *const __m128i) };
        let values = _mm_packus_epi16(
            _mm_and_si128(src0, byte_mask),
            _mm_and_si128(src1, byte_mask),
        );
        let biased = _mm_xor_si128(values, sign);
        let high_mask = if high == 0 {
            _mm_set1_epi8(-1)
        } else {
            _mm_cmpgt_epi8(biased, high_cutoff)
        };
        let low_mask = if low == 0 {
            _mm_set1_epi8(-1)
        } else {
            _mm_cmpgt_epi8(biased, low_cutoff)
        };
        let weak = _mm_and_si128(_mm_andnot_si128(high_mask, low_mask), one);
        let strong = _mm_and_si128(high_mask, two);
        let out = _mm_or_si128(weak, strong);
        unsafe { _mm_storeu_si128(state.as_mut_ptr().add(x) as *mut __m128i, out) };
        x += 16;
    }
    x
}

pub(crate) fn finalize_hysteresis_state_row(state: &mut [u8]) -> usize {
    if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return 0;
    }
    unsafe { finalize_hysteresis_state_row_sse2(state) }
}

#[target_feature(enable = "sse2")]
unsafe fn finalize_hysteresis_state_row_sse2(state: &mut [u8]) -> usize {
    let strong = _mm_set1_epi8(2);
    let mut x = 0usize;
    while x + 16 <= state.len() {
        let values = unsafe { _mm_loadu_si128(state.as_ptr().add(x) as *const __m128i) };
        let out = _mm_cmpeq_epi8(values, strong);
        unsafe { _mm_storeu_si128(state.as_mut_ptr().add(x) as *mut __m128i, out) };
        x += 16;
    }
    x
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(width: usize, stride: usize, seed: usize) -> Vec<u8> {
        let len = width.saturating_mul(stride).saturating_add(stride);
        (0..len)
            .map(|x| ((x * seed + x / 3 * 11 + 7) & 0xff) as u8)
            .collect()
    }

    fn u16_row(width: usize, seed: usize) -> Vec<u16> {
        (0..width)
            .map(|x| ((x * seed + x / 5 * 13 + 19) & 0x3ff) as u16)
            .collect()
    }

    fn u32_row(width: usize, seed: usize) -> Vec<u32> {
        (0..width)
            .map(|x| ((x * seed + x / 7 * 17 + 23) & 0xffff) as u32)
            .collect()
    }

    fn strided_value(data: &[u8], stride: usize, x: usize) -> u8 {
        data[x * stride]
    }

    #[test]
    fn x86_column_sum_rows_match_scalar_tail_widths() {
        if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
            return;
        }
        for stride in [1, 2] {
            for width in [0, 1, 2, 7, 8, 9, 15, 16, 17, 31, 32, 33, 65] {
                let data = row(width, stride, 29);
                let base = u16_row(width, 5);
                let mut added = base.clone();
                let mut expected_added = base.clone();
                let written = add_u8_to_u16_row(&data, stride, &mut added);
                for x in 0..written {
                    expected_added[x] += u16::from(strided_value(&data, stride, x));
                }
                assert_eq!(added, expected_added, "add stride {stride} width {width}");

                let mut subtracted = added.clone();
                let mut expected_subtracted = added.clone();
                let written = subtract_u8_from_u16_row(&data, stride, &mut subtracted);
                for x in 0..written {
                    expected_subtracted[x] -= u16::from(strided_value(&data, stride, x));
                }
                assert_eq!(
                    subtracted, expected_subtracted,
                    "subtract stride {stride} width {width}"
                );
            }
        }
    }

    #[test]
    fn x86_local_stats_rows_match_scalar_tail_widths() {
        if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
            return;
        }
        for stride in [1, 2] {
            for width in [0, 1, 2, 7, 8, 9, 15, 16, 17, 31, 32, 33, 65] {
                let data = row(width, stride, 31);
                let base_sums = u16_row(width, 3);
                let base_sq = u32_row(width, 11);
                let mut sums = base_sums.clone();
                let mut sq = base_sq.clone();
                let mut expected_sums = base_sums.clone();
                let mut expected_sq = base_sq.clone();
                let written = add_local_stats_radius3_row(&data, stride, &mut sums, &mut sq, width);
                for x in 0..written {
                    let value = u16::from(strided_value(&data, stride, x));
                    expected_sums[x] += value;
                    expected_sq[x] += u32::from(value * value);
                }
                assert_eq!(
                    sums, expected_sums,
                    "add sums stride {stride} width {width}"
                );
                assert_eq!(sq, expected_sq, "add squares stride {stride} width {width}");

                let written =
                    subtract_local_stats_radius3_row(&data, stride, &mut sums, &mut sq, width);
                for x in 0..written {
                    let value = u16::from(strided_value(&data, stride, x));
                    expected_sums[x] -= value;
                    expected_sq[x] -= u32::from(value * value);
                }
                assert_eq!(
                    sums, expected_sums,
                    "subtract sums stride {stride} width {width}"
                );
                assert_eq!(
                    sq, expected_sq,
                    "subtract squares stride {stride} width {width}"
                );
            }
        }
    }

    #[test]
    fn x86_gaussian_radius3_vertical_row_matches_scalar_tail_widths() {
        if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
            return;
        }
        for width in [0, 1, 2, 7, 8, 15, 16, 17, 31, 32, 33, 65] {
            let rows = [
                row(width, 1, 3),
                row(width, 1, 5),
                row(width, 1, 7),
                row(width, 1, 11),
                row(width, 1, 13),
                row(width, 1, 17),
                row(width, 1, 19),
            ];
            let views = [
                rows[0].as_slice(),
                rows[1].as_slice(),
                rows[2].as_slice(),
                rows[3].as_slice(),
                rows[4].as_slice(),
                rows[5].as_slice(),
                rows[6].as_slice(),
            ];
            let mut actual = vec![0; width];
            let written = gaussian_radius3_vertical_u16(views, &mut actual, width);
            let weights = [1u16, 6, 15, 20, 15, 6, 1];
            let mut expected = vec![0; width];
            for x in 0..written {
                expected[x] = weights
                    .iter()
                    .zip(rows.iter())
                    .map(|(weight, row)| weight * u16::from(row[x]))
                    .sum();
            }
            assert_eq!(actual, expected, "width {width}");
        }
    }

    #[test]
    fn x86_adaptive_mean_radius3_row_matches_scalar_prefix() {
        if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
            return;
        }
        for stride in [1, 2] {
            for width in [0, 1, 2, 6, 7, 8, 15, 16, 17, 31, 32, 33, 65] {
                let src = row(width, stride, 37);
                let columns = u16_row(width, 41);
                let mut actual = vec![0x7f; width];
                let mut expected = actual.clone();
                let written = adaptive_mean_radius3_offset5_threshold_row_u16(
                    &src,
                    stride,
                    &columns,
                    &mut actual,
                    width,
                );
                for x in 3..written {
                    let window: u16 = columns[x - 3..=x + 3].iter().copied().sum();
                    let source = u16::from(strided_value(&src, stride, x));
                    expected[x] = if source * 49 + 294 > window + 24 {
                        255
                    } else {
                        0
                    };
                }
                assert_eq!(actual, expected, "stride {stride} width {width}");
            }
        }
    }

    #[test]
    fn x86_hysteresis_classify_and_finalize_match_scalar_prefix() {
        if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
            return;
        }
        for width in [0, 1, 2, 7, 8, 15, 16, 17, 31, 32, 33, 65] {
            let data = row(width, 1, 43);
            let mut actual = vec![0x7f; width];
            let mut expected = actual.clone();
            let written = classify_hysteresis_native_row(&data, 73, 151, &mut actual);
            for x in 0..written {
                expected[x] = if data[x] >= 151 {
                    2
                } else if data[x] >= 73 {
                    1
                } else {
                    0
                };
            }
            assert_eq!(actual, expected, "classify width {width}");

            let written = finalize_hysteresis_state_row(&mut actual);
            for value in expected.iter_mut().take(written) {
                *value = if *value == 2 { 255 } else { 0 };
            }
            assert_eq!(actual, expected, "finalize width {width}");

            let yuyv = row(width, 2, 59);
            let mut actual = vec![0x7f; width];
            let mut expected = actual.clone();
            let written = classify_hysteresis_strided2_row(&yuyv, 73, 151, &mut actual);
            for x in 0..written {
                let value = yuyv[x * 2];
                expected[x] = if value >= 151 {
                    2
                } else if value >= 73 {
                    1
                } else {
                    0
                };
            }
            assert_eq!(actual, expected, "strided classify width {width}");
        }
    }
}
