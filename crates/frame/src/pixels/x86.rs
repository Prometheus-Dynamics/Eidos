#![allow(unsafe_code)]

use super::{
    BinaryMaskCombineMode, BinaryMorphology3x3Mode, Gradient3x3MagnitudeMode,
    GrayscaleArithmeticMode, LumaDifferenceMode,
};
use crate::PackedChannels;
use eidos_core::{Rgba8, X86Feature};

#[inline(always)]
fn scalar_packed_luma<const R: i8, const G: i8, const B: i8>(src: &[u8], base: usize) -> u8 {
    super::packed_luma_rgb(
        src[base + R as usize],
        src[base + G as usize],
        src[base + B as usize],
    )
}

#[inline(always)]
fn scalar_packed_luma_sum<const R: i8, const G: i8, const B: i8>(src: &[u8], base: usize) -> u16 {
    super::packed_luma_sum(
        src[base + R as usize],
        src[base + G as usize],
        src[base + B as usize],
    )
}

#[cfg(target_arch = "x86")]
use std::arch::x86::{
    __m128i, __m256i, _mm_add_epi16, _mm_add_epi32, _mm_add_epi64, _mm_adds_epu8, _mm_and_si128,
    _mm_andnot_si128, _mm_cmpeq_epi8, _mm_cmpgt_epi8, _mm_cmpgt_epi16, _mm_cvtepu8_epi32,
    _mm_cvtsi32_si128, _mm_cvtsi128_si32, _mm_hadd_epi16, _mm_loadl_epi64, _mm_loadu_si128,
    _mm_maddubs_epi16, _mm_max_epu8, _mm_min_epu8, _mm_movemask_epi8, _mm_mulhi_epu16,
    _mm_mullo_epi16, _mm_mullo_epi32, _mm_or_si128, _mm_packs_epi16, _mm_packs_epi32,
    _mm_packus_epi16, _mm_sad_epu8, _mm_set1_epi8, _mm_set1_epi16, _mm_set1_epi32, _mm_setr_epi8,
    _mm_setzero_si128, _mm_shuffle_epi8, _mm_slli_epi32, _mm_slli_si128, _mm_srai_epi32,
    _mm_srli_epi16, _mm_srli_si128, _mm_storel_epi64, _mm_storeu_si128, _mm_sub_epi16,
    _mm_sub_epi32, _mm_subs_epu8, _mm_unpackhi_epi8, _mm_unpackhi_epi16, _mm_unpacklo_epi8,
    _mm_unpacklo_epi16, _mm_xor_si128, _mm256_add_epi16, _mm256_and_si256, _mm256_castsi256_si128,
    _mm256_cmpgt_epi8, _mm256_cmpgt_epi16, _mm256_hadd_epi16, _mm256_loadu_si256,
    _mm256_maddubs_epi16, _mm256_packs_epi16, _mm256_packus_epi16, _mm256_permute4x64_epi64,
    _mm256_set1_epi8, _mm256_set1_epi16, _mm256_setr_epi8, _mm256_setzero_si256, _mm256_srli_epi16,
    _mm256_storeu_si256, _mm256_xor_si256,
};
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::{
    __m128i, __m256i, _mm_add_epi16, _mm_add_epi32, _mm_add_epi64, _mm_adds_epu8, _mm_and_si128,
    _mm_andnot_si128, _mm_cmpeq_epi8, _mm_cmpgt_epi8, _mm_cmpgt_epi16, _mm_cvtepu8_epi32,
    _mm_cvtsi32_si128, _mm_cvtsi128_si32, _mm_hadd_epi16, _mm_loadl_epi64, _mm_loadu_si128,
    _mm_maddubs_epi16, _mm_max_epu8, _mm_min_epu8, _mm_movemask_epi8, _mm_mulhi_epu16,
    _mm_mullo_epi16, _mm_mullo_epi32, _mm_or_si128, _mm_packs_epi16, _mm_packs_epi32,
    _mm_packus_epi16, _mm_sad_epu8, _mm_set1_epi8, _mm_set1_epi16, _mm_set1_epi32, _mm_setr_epi8,
    _mm_setzero_si128, _mm_shuffle_epi8, _mm_slli_epi32, _mm_slli_si128, _mm_srai_epi32,
    _mm_srli_epi16, _mm_srli_si128, _mm_storel_epi64, _mm_storeu_si128, _mm_sub_epi16,
    _mm_sub_epi32, _mm_subs_epu8, _mm_unpackhi_epi8, _mm_unpackhi_epi16, _mm_unpacklo_epi8,
    _mm_unpacklo_epi16, _mm_xor_si128, _mm256_add_epi16, _mm256_and_si256, _mm256_castsi256_si128,
    _mm256_cmpgt_epi8, _mm256_cmpgt_epi16, _mm256_hadd_epi16, _mm256_loadu_si256,
    _mm256_maddubs_epi16, _mm256_packs_epi16, _mm256_packus_epi16, _mm256_permute4x64_epi64,
    _mm256_set1_epi8, _mm256_set1_epi16, _mm256_setr_epi8, _mm256_setzero_si256, _mm256_srli_epi16,
    _mm256_storeu_si256, _mm256_xor_si256,
};

pub(super) fn packed_luma_row(
    channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> bool {
    if !has_ssse3() {
        return false;
    }
    match channels {
        PackedChannels::Rgb => {
            unsafe { packed_luma_row_bpp3_ssse3::<0, 1, 2>(width, src, dst) };
            true
        }
        PackedChannels::Bgr => {
            unsafe { packed_luma_row_bpp3_ssse3::<2, 1, 0>(width, src, dst) };
            true
        }
        PackedChannels::Rgba => {
            if has_avx2() {
                unsafe { packed_luma_row_bpp4_avx2::<0, 1, 2>(width, src, dst) };
                return true;
            }
            unsafe { packed_luma_row_bpp4_ssse3::<0, 1, 2>(width, src, dst) };
            true
        }
        PackedChannels::Bgra => {
            if has_avx2() {
                unsafe { packed_luma_row_bpp4_avx2::<2, 1, 0>(width, src, dst) };
                return true;
            }
            unsafe { packed_luma_row_bpp4_ssse3::<2, 1, 0>(width, src, dst) };
            true
        }
    }
}

pub(super) fn fill_packed4_row(width: usize, row: &mut [u8], pattern: [u8; 4]) -> usize {
    if !has_sse2() {
        return 0;
    }
    unsafe { fill_packed4_row_sse2(width, row, pattern) }
}

#[target_feature(enable = "sse2")]
unsafe fn fill_packed4_row_sse2(width: usize, row: &mut [u8], pattern: [u8; 4]) -> usize {
    let len = width.min(row.len() / 4);
    let simd_len = len & !3;
    let value = i32::from_ne_bytes(pattern);
    let vector = _mm_set1_epi32(value);
    let mut x = 0usize;
    while x < simd_len {
        unsafe { _mm_storeu_si128(row.as_mut_ptr().add(x * 4) as *mut __m128i, vector) };
        x += 4;
    }
    x
}

pub(super) fn fill_u8_row(width: usize, row: &mut [u8], value: u8) -> usize {
    if !has_sse2() {
        return 0;
    }
    unsafe { fill_u8_row_sse2(width, row, value) }
}

pub(super) fn sparse_apply_mask_row(src: &[u8], dst: &mut [u8], value: u8) -> Option<u32> {
    if !has_sse2() {
        return None;
    }
    Some(unsafe { sparse_apply_mask_row_sse2(src, dst, value) })
}

pub(super) fn saturating_sub_constant_u8_row(row: &mut [u8], value: u8) -> usize {
    if !has_sse2() {
        return 0;
    }
    unsafe { saturating_sub_constant_u8_row_sse2(row, value) }
}

pub(super) fn masked_saturating_add_else_sub_u8_row(
    mask: &[u8],
    row: &mut [u8],
    add_value: u8,
    sub_value: u8,
) -> usize {
    if !has_sse2() {
        return 0;
    }
    unsafe { masked_saturating_add_else_sub_u8_row_sse2(mask, row, add_value, sub_value) }
}

#[target_feature(enable = "sse2")]
unsafe fn fill_u8_row_sse2(width: usize, row: &mut [u8], value: u8) -> usize {
    let len = width.min(row.len());
    let simd_len = len & !15;
    let vector = _mm_set1_epi8(value as i8);
    let mut x = 0usize;
    while x < simd_len {
        unsafe { _mm_storeu_si128(row.as_mut_ptr().add(x) as *mut __m128i, vector) };
        x += 16;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn sparse_apply_mask_row_sse2(src: &[u8], dst: &mut [u8], value: u8) -> u32 {
    let len = src.len().min(dst.len());
    let simd_len = len & !15;
    let zero = _mm_setzero_si128();
    let all = _mm_cmpeq_epi8(zero, zero);
    let fill = _mm_set1_epi8(value as i8);
    let mut changed = 0u32;
    let mut x = 0usize;
    while x < simd_len {
        let mask_src = unsafe { _mm_loadu_si128(src.as_ptr().add(x) as *const __m128i) };
        let old_dst = unsafe { _mm_loadu_si128(dst.as_ptr().add(x) as *const __m128i) };
        let zero_mask = _mm_cmpeq_epi8(mask_src, zero);
        let write_mask = _mm_andnot_si128(zero_mask, all);
        let bits = _mm_movemask_epi8(write_mask) as u32;
        changed = changed.saturating_add(bits.count_ones());
        let out = _mm_or_si128(
            _mm_and_si128(write_mask, fill),
            _mm_andnot_si128(write_mask, old_dst),
        );
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, out) };
        x += 16;
    }
    while x < len {
        if src[x] != 0 {
            dst[x] = value;
            changed = changed.saturating_add(1);
        }
        x += 1;
    }
    changed
}

#[target_feature(enable = "sse2")]
unsafe fn saturating_sub_constant_u8_row_sse2(row: &mut [u8], value: u8) -> usize {
    let simd_len = row.len() & !15;
    let value = _mm_set1_epi8(value as i8);
    let mut x = 0usize;
    while x < simd_len {
        let current = unsafe { _mm_loadu_si128(row.as_ptr().add(x) as *const __m128i) };
        let out = _mm_subs_epu8(current, value);
        unsafe { _mm_storeu_si128(row.as_mut_ptr().add(x) as *mut __m128i, out) };
        x += 16;
    }
    simd_len
}

#[target_feature(enable = "sse2")]
unsafe fn masked_saturating_add_else_sub_u8_row_sse2(
    mask: &[u8],
    row: &mut [u8],
    add_value: u8,
    sub_value: u8,
) -> usize {
    let len = mask.len().min(row.len());
    let simd_len = len & !15;
    let zero = _mm_setzero_si128();
    let add_value = _mm_set1_epi8(add_value as i8);
    let sub_value = _mm_set1_epi8(sub_value as i8);
    let mut x = 0usize;
    while x < simd_len {
        let current = unsafe { _mm_loadu_si128(row.as_ptr().add(x) as *const __m128i) };
        let mask_values = unsafe { _mm_loadu_si128(mask.as_ptr().add(x) as *const __m128i) };
        let inactive_mask = _mm_cmpeq_epi8(mask_values, zero);
        let active = _mm_adds_epu8(current, add_value);
        let inactive = _mm_subs_epu8(current, sub_value);
        let out = _mm_or_si128(
            _mm_andnot_si128(inactive_mask, active),
            _mm_and_si128(inactive_mask, inactive),
        );
        unsafe { _mm_storeu_si128(row.as_mut_ptr().add(x) as *mut __m128i, out) };
        x += 16;
    }
    simd_len
}

#[target_feature(enable = "sse2")]
unsafe fn gate_mask_by_threshold_row_sse2(
    mask: &mut [u8],
    gradient: &[u8],
    min_gradient: u8,
) -> usize {
    let len = mask.len().min(gradient.len());
    let simd_len = len & !15;
    let sign = _mm_set1_epi8(i8::MIN);
    let cutoff = _mm_xor_si128(_mm_set1_epi8(min_gradient.wrapping_sub(1) as i8), sign);
    let mut x = 0usize;
    while x < simd_len {
        let mask_values = unsafe { _mm_loadu_si128(mask.as_ptr().add(x) as *const __m128i) };
        let gradient_values =
            unsafe { _mm_loadu_si128(gradient.as_ptr().add(x) as *const __m128i) };
        let biased = _mm_xor_si128(gradient_values, sign);
        let keep = _mm_cmpgt_epi8(biased, cutoff);
        unsafe {
            _mm_storeu_si128(
                mask.as_mut_ptr().add(x) as *mut __m128i,
                _mm_and_si128(mask_values, keep),
            )
        };
        x += 16;
    }
    x
}

pub(super) fn threshold_packed_luma_row(
    channels: PackedChannels,
    level: u8,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> bool {
    if !has_ssse3() {
        return false;
    }
    match channels {
        PackedChannels::Rgb => {
            unsafe { threshold_packed_luma_row_bpp3_ssse3::<0, 1, 2>(level, width, src, dst) };
            true
        }
        PackedChannels::Bgr => {
            unsafe { threshold_packed_luma_row_bpp3_ssse3::<2, 1, 0>(level, width, src, dst) };
            true
        }
        PackedChannels::Rgba => {
            if has_avx2() {
                unsafe { threshold_packed_luma_row_bpp4_avx2::<0, 1, 2>(level, width, src, dst) };
                return true;
            }
            unsafe { threshold_packed_luma_row_bpp4_ssse3::<0, 1, 2>(level, width, src, dst) };
            true
        }
        PackedChannels::Bgra => {
            if has_avx2() {
                unsafe { threshold_packed_luma_row_bpp4_avx2::<2, 1, 0>(level, width, src, dst) };
                return true;
            }
            unsafe { threshold_packed_luma_row_bpp4_ssse3::<2, 1, 0>(level, width, src, dst) };
            true
        }
    }
}

pub(super) fn threshold_luma_native_row(level: u8, src: &[u8], dst: &mut [u8]) -> bool {
    if !has_sse2() {
        return false;
    }
    if has_avx2() {
        unsafe { threshold_luma_native_row_avx2(level, src, dst) };
        return true;
    }
    unsafe { threshold_luma_native_row_sse2(level, src, dst) };
    true
}

pub(super) fn threshold_luma_strided_row(
    level: u8,
    stride: usize,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> bool {
    if stride != 2 || !has_sse2() {
        return false;
    }
    if has_avx2() {
        unsafe { threshold_luma_strided2_row_avx2(level, width, src, dst) };
        return true;
    }
    unsafe { threshold_luma_strided2_row_sse2(level, width, src, dst) };
    true
}

pub(super) fn abs_diff_u8_row(lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> usize {
    if !has_sse2() {
        return 0;
    }
    unsafe { binary_u8_row_sse2::<0>(lhs, rhs, dst) }
}

pub(super) fn saturating_add_u8_row(lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> usize {
    if !has_sse2() {
        return 0;
    }
    unsafe { binary_u8_row_sse2::<1>(lhs, rhs, dst) }
}

pub(super) fn saturating_sub_u8_row(lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> usize {
    if !has_sse2() {
        return 0;
    }
    unsafe { binary_u8_row_sse2::<2>(lhs, rhs, dst) }
}

pub(super) fn min_u8_row(lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> usize {
    if !has_sse2() {
        return 0;
    }
    unsafe { binary_u8_row_sse2::<3>(lhs, rhs, dst) }
}

pub(super) fn max_u8_row(lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> usize {
    if !has_sse2() {
        return 0;
    }
    unsafe { binary_u8_row_sse2::<4>(lhs, rhs, dst) }
}

pub(super) fn clamp_u8_row(low: u8, high: u8, src: &[u8], dst: &mut [u8]) -> usize {
    if !has_sse2() {
        return 0;
    }
    unsafe { clamp_u8_row_sse2(low, high, src, dst) }
}

pub(super) fn range_mask_u8_row(min_value: u8, max_value: u8, src: &[u8], dst: &mut [u8]) -> usize {
    if !has_sse2() {
        return 0;
    }
    unsafe { range_mask_u8_row_sse2(min_value, max_value, src, dst) }
}

pub(super) fn equal_mask_u8_row(value: u8, src: &[u8], dst: &mut [u8]) -> usize {
    if !has_sse2() {
        return 0;
    }
    unsafe { equal_mask_u8_row_sse2(value, src, dst) }
}

pub(super) fn greater_than_mask_u8_row(threshold: u8, src: &[u8], dst: &mut [u8]) -> usize {
    if !has_sse2() {
        return 0;
    }
    unsafe { greater_than_mask_u8_row_sse2(threshold, src, dst) }
}

pub(super) fn luma_strided_row(stride: usize, width: usize, src: &[u8], dst: &mut [u8]) -> bool {
    if stride != 2 || !has_sse2() {
        return false;
    }
    unsafe { luma_strided2_row_sse2(width, src, dst) };
    true
}

pub(super) fn difference_luma_native_mask_row(
    mode: LumaDifferenceMode,
    threshold: u8,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) -> bool {
    if !has_sse2() {
        return false;
    }
    unsafe { difference_luma_native_mask_row_sse2(mode, threshold, prev, current, dst) };
    true
}

pub(super) fn grayscale_arithmetic_native_row(
    mode: GrayscaleArithmeticMode,
    threshold: Option<u8>,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) -> bool {
    if !has_sse2() {
        return false;
    }
    unsafe { grayscale_arithmetic_native_row_sse2(mode, threshold, lhs, rhs, dst) };
    true
}

pub(super) fn grayscale_arithmetic_strided_row(
    mode: GrayscaleArithmeticMode,
    threshold: Option<u8>,
    stride: usize,
    width: usize,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) -> bool {
    if stride != 2 || !has_sse2() {
        return false;
    }
    unsafe { grayscale_arithmetic_strided2_row_sse2(mode, threshold, width, lhs, rhs, dst) };
    true
}

#[allow(clippy::too_many_arguments)]
pub(super) fn packed_luma_difference_mask_row(
    prev_channels: PackedChannels,
    current_channels: PackedChannels,
    width: usize,
    mode: LumaDifferenceMode,
    threshold: u8,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) -> bool {
    if !has_ssse3() {
        return false;
    }
    match (prev_channels, current_channels) {
        (PackedChannels::Rgb, PackedChannels::Rgb) => unsafe {
            packed_luma_difference_mask_row_bpp3_bpp3_ssse3::<0, 1, 2, 0, 1, 2>(
                width, mode, threshold, prev, current, dst,
            );
            true
        },
        (PackedChannels::Rgb, PackedChannels::Bgr) => unsafe {
            packed_luma_difference_mask_row_bpp3_bpp3_ssse3::<0, 1, 2, 2, 1, 0>(
                width, mode, threshold, prev, current, dst,
            );
            true
        },
        (PackedChannels::Rgb, PackedChannels::Rgba) => unsafe {
            packed_luma_difference_mask_row_bpp3_bpp4_ssse3::<0, 1, 2, 0, 1, 2>(
                width, mode, threshold, prev, current, dst,
            );
            true
        },
        (PackedChannels::Rgb, PackedChannels::Bgra) => unsafe {
            packed_luma_difference_mask_row_bpp3_bpp4_ssse3::<0, 1, 2, 2, 1, 0>(
                width, mode, threshold, prev, current, dst,
            );
            true
        },
        (PackedChannels::Bgr, PackedChannels::Rgb) => unsafe {
            packed_luma_difference_mask_row_bpp3_bpp3_ssse3::<2, 1, 0, 0, 1, 2>(
                width, mode, threshold, prev, current, dst,
            );
            true
        },
        (PackedChannels::Bgr, PackedChannels::Bgr) => unsafe {
            packed_luma_difference_mask_row_bpp3_bpp3_ssse3::<2, 1, 0, 2, 1, 0>(
                width, mode, threshold, prev, current, dst,
            );
            true
        },
        (PackedChannels::Bgr, PackedChannels::Rgba) => unsafe {
            packed_luma_difference_mask_row_bpp3_bpp4_ssse3::<2, 1, 0, 0, 1, 2>(
                width, mode, threshold, prev, current, dst,
            );
            true
        },
        (PackedChannels::Bgr, PackedChannels::Bgra) => unsafe {
            packed_luma_difference_mask_row_bpp3_bpp4_ssse3::<2, 1, 0, 2, 1, 0>(
                width, mode, threshold, prev, current, dst,
            );
            true
        },
        (PackedChannels::Rgba, PackedChannels::Rgb) => unsafe {
            packed_luma_difference_mask_row_bpp4_bpp3_ssse3::<0, 1, 2, 0, 1, 2>(
                width, mode, threshold, prev, current, dst,
            );
            true
        },
        (PackedChannels::Rgba, PackedChannels::Bgr) => unsafe {
            packed_luma_difference_mask_row_bpp4_bpp3_ssse3::<0, 1, 2, 2, 1, 0>(
                width, mode, threshold, prev, current, dst,
            );
            true
        },
        (PackedChannels::Rgba, PackedChannels::Rgba) => unsafe {
            if has_avx2() {
                packed_luma_difference_mask_row_bpp4_bpp4_avx2::<0, 1, 2, 0, 1, 2>(
                    width, mode, threshold, prev, current, dst,
                );
                return true;
            }
            packed_luma_difference_mask_row_bpp4_bpp4_ssse3::<0, 1, 2, 0, 1, 2>(
                width, mode, threshold, prev, current, dst,
            );
            true
        },
        (PackedChannels::Rgba, PackedChannels::Bgra) => unsafe {
            if has_avx2() {
                packed_luma_difference_mask_row_bpp4_bpp4_avx2::<0, 1, 2, 2, 1, 0>(
                    width, mode, threshold, prev, current, dst,
                );
                return true;
            }
            packed_luma_difference_mask_row_bpp4_bpp4_ssse3::<0, 1, 2, 2, 1, 0>(
                width, mode, threshold, prev, current, dst,
            );
            true
        },
        (PackedChannels::Bgra, PackedChannels::Rgb) => unsafe {
            packed_luma_difference_mask_row_bpp4_bpp3_ssse3::<2, 1, 0, 0, 1, 2>(
                width, mode, threshold, prev, current, dst,
            );
            true
        },
        (PackedChannels::Bgra, PackedChannels::Bgr) => unsafe {
            packed_luma_difference_mask_row_bpp4_bpp3_ssse3::<2, 1, 0, 2, 1, 0>(
                width, mode, threshold, prev, current, dst,
            );
            true
        },
        (PackedChannels::Bgra, PackedChannels::Rgba) => unsafe {
            if has_avx2() {
                packed_luma_difference_mask_row_bpp4_bpp4_avx2::<2, 1, 0, 0, 1, 2>(
                    width, mode, threshold, prev, current, dst,
                );
                return true;
            }
            packed_luma_difference_mask_row_bpp4_bpp4_ssse3::<2, 1, 0, 0, 1, 2>(
                width, mode, threshold, prev, current, dst,
            );
            true
        },
        (PackedChannels::Bgra, PackedChannels::Bgra) => unsafe {
            if has_avx2() {
                packed_luma_difference_mask_row_bpp4_bpp4_avx2::<2, 1, 0, 2, 1, 0>(
                    width, mode, threshold, prev, current, dst,
                );
                return true;
            }
            packed_luma_difference_mask_row_bpp4_bpp4_ssse3::<2, 1, 0, 2, 1, 0>(
                width, mode, threshold, prev, current, dst,
            );
            true
        },
    }
}

pub(super) fn sum_abs_diff_native_row(prev: &[u8], current: &[u8]) -> Option<u64> {
    if !has_sse2() {
        return None;
    }
    Some(unsafe { sum_abs_diff_native_row_sse2(prev, current) })
}

pub(super) fn sum_abs_diff_luma_strided_row(
    stride: usize,
    width: usize,
    prev: &[u8],
    current: &[u8],
) -> Option<u64> {
    if stride != 2 || !has_ssse3() {
        return None;
    }
    Some(unsafe { sum_abs_diff_luma_strided2_row_ssse3(width, prev, current) })
}

pub(super) fn sum_abs_diff_packed_luma_row(
    channels: PackedChannels,
    width: usize,
    prev: &[u8],
    current: &[u8],
) -> Option<u64> {
    if !has_ssse3() {
        return None;
    }
    match channels {
        PackedChannels::Rgb => Some(unsafe {
            sum_abs_diff_packed_luma_row_bpp3_ssse3::<0, 1, 2>(width, prev, current)
        }),
        PackedChannels::Bgr => Some(unsafe {
            sum_abs_diff_packed_luma_row_bpp3_ssse3::<2, 1, 0>(width, prev, current)
        }),
        PackedChannels::Rgba => Some(unsafe {
            if has_avx2() {
                return Some(sum_abs_diff_packed_luma_row_bpp4_avx2::<0, 1, 2>(
                    width, prev, current,
                ));
            }
            sum_abs_diff_packed_luma_row_bpp4_ssse3::<0, 1, 2>(width, prev, current)
        }),
        PackedChannels::Bgra => Some(unsafe {
            if has_avx2() {
                return Some(sum_abs_diff_packed_luma_row_bpp4_avx2::<2, 1, 0>(
                    width, prev, current,
                ));
            }
            sum_abs_diff_packed_luma_row_bpp4_ssse3::<2, 1, 0>(width, prev, current)
        }),
    }
}

pub(super) fn abs_diff_packed_luma_row(
    channels: PackedChannels,
    width: usize,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) -> bool {
    if !has_ssse3() {
        return false;
    }
    match channels {
        PackedChannels::Rgb => {
            unsafe { abs_diff_packed_luma_row_bpp3_ssse3::<0, 1, 2>(width, prev, current, dst) };
            true
        }
        PackedChannels::Bgr => {
            unsafe { abs_diff_packed_luma_row_bpp3_ssse3::<2, 1, 0>(width, prev, current, dst) };
            true
        }
        PackedChannels::Rgba => {
            if has_avx2() {
                unsafe { abs_diff_packed_luma_row_bpp4_avx2::<0, 1, 2>(width, prev, current, dst) };
                return true;
            }
            unsafe { abs_diff_packed_luma_row_bpp4_ssse3::<0, 1, 2>(width, prev, current, dst) };
            true
        }
        PackedChannels::Bgra => {
            if has_avx2() {
                unsafe { abs_diff_packed_luma_row_bpp4_avx2::<2, 1, 0>(width, prev, current, dst) };
                return true;
            }
            unsafe { abs_diff_packed_luma_row_bpp4_ssse3::<2, 1, 0>(width, prev, current, dst) };
            true
        }
    }
}

pub(super) fn combine_binary_mask_row(
    mode: BinaryMaskCombineMode,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) -> bool {
    if !has_sse2() {
        return false;
    }
    unsafe { combine_binary_mask_row_sse2(mode, lhs, rhs, dst) };
    true
}

pub(super) fn invert_mask_row(row: &mut [u8]) -> bool {
    if !has_sse2() {
        return false;
    }
    unsafe { invert_mask_row_sse2(row) };
    true
}

pub(super) fn gate_mask_by_threshold_row(
    mask: &mut [u8],
    gradient: &[u8],
    min_gradient: u8,
) -> usize {
    if !has_sse2() {
        return 0;
    }
    unsafe { gate_mask_by_threshold_row_sse2(mask, gradient, min_gradient) }
}

pub(super) fn binary_morphology_3x3_inner_row(
    mode: BinaryMorphology3x3Mode,
    prev: &[u8],
    curr: &[u8],
    next: &[u8],
    dst: &mut [u8],
) -> bool {
    if !has_sse2() {
        return false;
    }
    unsafe { binary_morphology_3x3_inner_row_sse2(mode, prev, curr, next, dst) };
    true
}

pub(super) fn swap_rgb_bgr_packed_row(
    channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> bool {
    if !has_ssse3() {
        return false;
    }
    match channels {
        PackedChannels::Rgba | PackedChannels::Bgra => {
            unsafe { swap_rgb_bgr_bpp4_ssse3(width, src, dst) };
            true
        }
        PackedChannels::Rgb | PackedChannels::Bgr => false,
    }
}

pub(super) fn alpha_premultiply_packed_row(
    channels: PackedChannels,
    width: usize,
    row: &mut [u8],
) -> bool {
    if !has_ssse3() {
        return false;
    }
    match channels {
        PackedChannels::Rgba | PackedChannels::Bgra => {
            unsafe { alpha_premultiply_bpp4_ssse3(width, row) };
            true
        }
        PackedChannels::Rgb | PackedChannels::Bgr => false,
    }
}

pub(super) fn horizontal_3tap_luma_row_u16(data: &[u8], out: &mut [u16]) -> bool {
    if !has_sse2() {
        return false;
    }
    unsafe { horizontal_3tap_luma_row_u16_sse2(data, out) };
    true
}

pub(super) fn horizontal_3tap_luma_row_u32(data: &[u8], out: &mut [u32]) -> bool {
    if !has_sse2() {
        return false;
    }
    unsafe { horizontal_3tap_luma_row_u32_sse2(data, out) };
    true
}

pub(super) fn rgb_to_ycbcr_packed_row(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> bool {
    if !has_ssse3() || !has_sse41() {
        return false;
    }
    match (src_channels, dst_channels) {
        (PackedChannels::Rgba, PackedChannels::Rgba) => unsafe {
            rgb_to_ycbcr_bpp4_sse41::<0, 1, 2, 0, 1, 2>(width, src, dst);
            true
        },
        (PackedChannels::Rgba, PackedChannels::Bgra) => unsafe {
            rgb_to_ycbcr_bpp4_sse41::<0, 1, 2, 2, 1, 0>(width, src, dst);
            true
        },
        (PackedChannels::Bgra, PackedChannels::Rgba) => unsafe {
            rgb_to_ycbcr_bpp4_sse41::<2, 1, 0, 0, 1, 2>(width, src, dst);
            true
        },
        (PackedChannels::Bgra, PackedChannels::Bgra) => unsafe {
            rgb_to_ycbcr_bpp4_sse41::<2, 1, 0, 2, 1, 0>(width, src, dst);
            true
        },
        _ => false,
    }
}

pub(super) fn ycbcr_to_rgb_packed_row(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> bool {
    if !has_ssse3() || !has_sse41() {
        return false;
    }
    match (src_channels, dst_channels) {
        (PackedChannels::Rgba, PackedChannels::Rgba) => unsafe {
            ycbcr_to_rgb_bpp4_sse41::<0, 1, 2, 0, 1, 2>(width, src, dst);
            true
        },
        (PackedChannels::Rgba, PackedChannels::Bgra) => unsafe {
            ycbcr_to_rgb_bpp4_sse41::<0, 1, 2, 2, 1, 0>(width, src, dst);
            true
        },
        (PackedChannels::Bgra, PackedChannels::Rgba) => unsafe {
            ycbcr_to_rgb_bpp4_sse41::<2, 1, 0, 0, 1, 2>(width, src, dst);
            true
        },
        (PackedChannels::Bgra, PackedChannels::Bgra) => unsafe {
            ycbcr_to_rgb_bpp4_sse41::<2, 1, 0, 2, 1, 0>(width, src, dst);
            true
        },
        _ => false,
    }
}

pub(super) fn downscale_2x2_u8_row(row0: &[u8], row1: &[u8], dst: &mut [u8]) -> bool {
    if !has_ssse3() {
        return false;
    }
    unsafe { downscale_2x2_u8_row_ssse3(row0, row1, dst) };
    true
}

pub(super) fn mask_highlight_replace_packed_row(
    channels: PackedChannels,
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    r: u8,
    g: u8,
    b: u8,
) -> bool {
    if !has_ssse3() {
        return false;
    }
    match channels {
        PackedChannels::Rgba => {
            unsafe { mask_highlight_replace_bpp4_ssse3::<0, 1, 2>(width, mask, row, r, g, b) };
            true
        }
        PackedChannels::Bgra => {
            unsafe { mask_highlight_replace_bpp4_ssse3::<2, 1, 0>(width, mask, row, r, g, b) };
            true
        }
        PackedChannels::Rgb | PackedChannels::Bgr => false,
    }
}

pub(super) fn mask_highlight_average_packed_row(
    channels: PackedChannels,
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    r: u8,
    g: u8,
    b: u8,
) -> bool {
    if !has_ssse3() {
        return false;
    }
    match channels {
        PackedChannels::Rgba => {
            unsafe { mask_highlight_average_bpp4_ssse3::<0, 1, 2>(width, mask, row, r, g, b) };
            true
        }
        PackedChannels::Bgra => {
            unsafe { mask_highlight_average_bpp4_ssse3::<2, 1, 0>(width, mask, row, r, g, b) };
            true
        }
        PackedChannels::Rgb | PackedChannels::Bgr => false,
    }
}

pub(super) fn mask_highlight_additive_packed_row(
    channels: PackedChannels,
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    r: u8,
    g: u8,
    b: u8,
) -> bool {
    if !has_ssse3() {
        return false;
    }
    match channels {
        PackedChannels::Rgba => {
            unsafe { mask_highlight_additive_bpp4_ssse3::<0, 1, 2>(width, mask, row, r, g, b) };
            true
        }
        PackedChannels::Bgra => {
            unsafe { mask_highlight_additive_bpp4_ssse3::<2, 1, 0>(width, mask, row, r, g, b) };
            true
        }
        PackedChannels::Rgb | PackedChannels::Bgr => false,
    }
}

pub(super) fn mask_apply_rgba_replace_packed_row(
    channels: PackedChannels,
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    color: Rgba8,
) -> bool {
    if !has_ssse3() {
        return false;
    }
    match channels {
        PackedChannels::Rgba => {
            unsafe { mask_apply_rgba_replace_bpp4_ssse3::<0, 1, 2, 3>(width, mask, row, color) };
            true
        }
        PackedChannels::Bgra => {
            unsafe { mask_apply_rgba_replace_bpp4_ssse3::<2, 1, 0, 3>(width, mask, row, color) };
            true
        }
        PackedChannels::Rgb | PackedChannels::Bgr => false,
    }
}

pub(super) fn source_over_packed4_row(width: usize, src: &[u8], dst: &mut [u8]) -> bool {
    if !has_ssse3() {
        return false;
    }
    unsafe { source_over_packed4_row_ssse3(width, src, dst) };
    true
}

pub(super) fn additive_packed4_row(width: usize, src: &[u8], dst: &mut [u8]) -> bool {
    if !has_ssse3() {
        return false;
    }
    unsafe { additive_packed4_row_ssse3(width, src, dst) };
    true
}

pub(super) fn median_3x3_u8_clamp_row(
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    width: usize,
    dst: &mut [u8],
) -> usize {
    if !has_sse2() {
        return 1;
    }
    unsafe { median_3x3_u8_clamp_row_sse2(row0, row1, row2, width, dst) }
}

pub(super) fn first_nonzero_u8(values: &[u8]) -> Option<usize> {
    if !has_sse2() {
        return super::first_nonzero_u8_scalar(values);
    }
    unsafe { first_nonzero_u8_sse2(values) }
}

pub(super) fn last_nonzero_u8(values: &[u8]) -> Option<usize> {
    if !has_sse2() {
        return super::last_nonzero_u8_scalar(values);
    }
    unsafe { last_nonzero_u8_sse2(values) }
}

pub(super) fn slice_has_nonzero_u8(values: &[u8]) -> bool {
    if !has_sse2() {
        return super::slice_has_nonzero_u8_scalar(values);
    }
    unsafe { slice_has_nonzero_u8_sse2(values) }
}

pub(super) fn slice_has_zero_u8(values: &[u8]) -> bool {
    if !has_sse2() {
        return super::slice_has_zero_u8_scalar(values);
    }
    unsafe { slice_has_zero_u8_sse2(values) }
}

#[inline]
fn has_sse2() -> bool {
    eidos_core::detected_x86_features().supports(X86Feature::Sse2)
}

#[inline]
fn has_ssse3() -> bool {
    eidos_core::detected_x86_features().supports(X86Feature::Ssse3)
}

#[inline]
fn has_sse41() -> bool {
    eidos_core::detected_x86_features().supports(X86Feature::Sse41)
}

#[inline]
fn has_avx2() -> bool {
    eidos_core::detected_x86_features().supports(X86Feature::Avx2)
}

#[target_feature(enable = "sse2")]
unsafe fn first_nonzero_u8_sse2(values: &[u8]) -> Option<usize> {
    let zero = _mm_setzero_si128();
    let mut index = 0usize;
    while index + 16 <= values.len() {
        let chunk = unsafe { _mm_loadu_si128(values.as_ptr().add(index) as *const __m128i) };
        let zero_mask = _mm_movemask_epi8(_mm_cmpeq_epi8(chunk, zero)) as u32;
        let nonzero_mask = !zero_mask & 0xffff;
        if nonzero_mask != 0 {
            return Some(index + nonzero_mask.trailing_zeros() as usize);
        }
        index += 16;
    }
    values[index..]
        .iter()
        .position(|&value| value != 0)
        .map(|tail| index + tail)
}

#[target_feature(enable = "sse2")]
unsafe fn last_nonzero_u8_sse2(values: &[u8]) -> Option<usize> {
    let zero = _mm_setzero_si128();
    let mut index = values.len();
    while index >= 16 {
        index -= 16;
        let chunk = unsafe { _mm_loadu_si128(values.as_ptr().add(index) as *const __m128i) };
        let zero_mask = _mm_movemask_epi8(_mm_cmpeq_epi8(chunk, zero)) as u32;
        let nonzero_mask = !zero_mask & 0xffff;
        if nonzero_mask != 0 {
            return Some(index + (31 - nonzero_mask.leading_zeros()) as usize);
        }
    }
    values[..index].iter().rposition(|&value| value != 0)
}

#[target_feature(enable = "sse2")]
unsafe fn slice_has_nonzero_u8_sse2(values: &[u8]) -> bool {
    let zero = _mm_setzero_si128();
    let mut index = 0usize;
    while index + 16 <= values.len() {
        let chunk = unsafe { _mm_loadu_si128(values.as_ptr().add(index) as *const __m128i) };
        if _mm_movemask_epi8(_mm_cmpeq_epi8(chunk, zero)) != 0xffff {
            return true;
        }
        index += 16;
    }
    values[index..].iter().any(|&value| value != 0)
}

#[target_feature(enable = "sse2")]
unsafe fn slice_has_zero_u8_sse2(values: &[u8]) -> bool {
    let zero = _mm_setzero_si128();
    let mut index = 0usize;
    while index + 16 <= values.len() {
        let chunk = unsafe { _mm_loadu_si128(values.as_ptr().add(index) as *const __m128i) };
        if _mm_movemask_epi8(_mm_cmpeq_epi8(chunk, zero)) != 0 {
            return true;
        }
        index += 16;
    }
    values[index..].contains(&0)
}

#[target_feature(enable = "sse2")]
unsafe fn median_3x3_u8_clamp_row_sse2(
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    width: usize,
    dst: &mut [u8],
) -> usize {
    let len = width
        .min(row0.len())
        .min(row1.len())
        .min(row2.len())
        .min(dst.len());
    if len < 18 {
        return 1;
    }
    let mut x = 1usize;
    while x + 16 <= len - 1 {
        let mut values = [
            unsafe { _mm_loadu_si128(row0.as_ptr().add(x - 1) as *const __m128i) },
            unsafe { _mm_loadu_si128(row0.as_ptr().add(x) as *const __m128i) },
            unsafe { _mm_loadu_si128(row0.as_ptr().add(x + 1) as *const __m128i) },
            unsafe { _mm_loadu_si128(row1.as_ptr().add(x - 1) as *const __m128i) },
            unsafe { _mm_loadu_si128(row1.as_ptr().add(x) as *const __m128i) },
            unsafe { _mm_loadu_si128(row1.as_ptr().add(x + 1) as *const __m128i) },
            unsafe { _mm_loadu_si128(row2.as_ptr().add(x - 1) as *const __m128i) },
            unsafe { _mm_loadu_si128(row2.as_ptr().add(x) as *const __m128i) },
            unsafe { _mm_loadu_si128(row2.as_ptr().add(x + 1) as *const __m128i) },
        ];
        unsafe { median9_vectors(&mut values) };
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, values[4]) };
        x += 16;
    }
    x
}

pub(super) fn gradient_3x3_magnitude_u8_clamp_row(
    mode: Gradient3x3MagnitudeMode,
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    width: usize,
    dst: &mut [u8],
) -> usize {
    if !has_sse2() {
        return 1;
    }
    unsafe { gradient_3x3_magnitude_u8_clamp_row_sse2(mode, row0, row1, row2, width, dst) }
}

#[target_feature(enable = "sse2")]
unsafe fn gradient_3x3_magnitude_u8_clamp_row_sse2(
    mode: Gradient3x3MagnitudeMode,
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    width: usize,
    dst: &mut [u8],
) -> usize {
    let len = width
        .min(row0.len())
        .min(row1.len())
        .min(row2.len())
        .min(dst.len());
    if len < 10 {
        return 1;
    }
    let zero = _mm_setzero_si128();
    let mut x = 1usize;
    while x + 8 <= len - 1 {
        let tl = unsafe { load_u8x8_as_i16(row0.as_ptr().add(x - 1)) };
        let tc = unsafe { load_u8x8_as_i16(row0.as_ptr().add(x)) };
        let tr = unsafe { load_u8x8_as_i16(row0.as_ptr().add(x + 1)) };
        let ml = unsafe { load_u8x8_as_i16(row1.as_ptr().add(x - 1)) };
        let mr = unsafe { load_u8x8_as_i16(row1.as_ptr().add(x + 1)) };
        let bl = unsafe { load_u8x8_as_i16(row2.as_ptr().add(x - 1)) };
        let bc = unsafe { load_u8x8_as_i16(row2.as_ptr().add(x)) };
        let br = unsafe { load_u8x8_as_i16(row2.as_ptr().add(x + 1)) };
        let (gx, gy) = match mode {
            Gradient3x3MagnitudeMode::Sobel => {
                let right = _mm_add_epi16(_mm_add_epi16(tr, br), _mm_add_epi16(mr, mr));
                let left = _mm_add_epi16(_mm_add_epi16(tl, bl), _mm_add_epi16(ml, ml));
                let bottom = _mm_add_epi16(_mm_add_epi16(bl, br), _mm_add_epi16(bc, bc));
                let top = _mm_add_epi16(_mm_add_epi16(tl, tr), _mm_add_epi16(tc, tc));
                (_mm_sub_epi16(right, left), _mm_sub_epi16(bottom, top))
            }
            Gradient3x3MagnitudeMode::Prewitt => {
                let right = _mm_add_epi16(_mm_add_epi16(tr, mr), br);
                let left = _mm_add_epi16(_mm_add_epi16(tl, ml), bl);
                let bottom = _mm_add_epi16(_mm_add_epi16(bl, bc), br);
                let top = _mm_add_epi16(_mm_add_epi16(tl, tc), tr);
                (_mm_sub_epi16(right, left), _mm_sub_epi16(bottom, top))
            }
            Gradient3x3MagnitudeMode::Scharr => {
                let three = _mm_set1_epi16(3);
                let ten = _mm_set1_epi16(10);
                let right = _mm_add_epi16(
                    _mm_add_epi16(_mm_mullo_epi16(tr, three), _mm_mullo_epi16(br, three)),
                    _mm_mullo_epi16(mr, ten),
                );
                let left = _mm_add_epi16(
                    _mm_add_epi16(_mm_mullo_epi16(tl, three), _mm_mullo_epi16(bl, three)),
                    _mm_mullo_epi16(ml, ten),
                );
                let bottom = _mm_add_epi16(
                    _mm_add_epi16(_mm_mullo_epi16(bl, three), _mm_mullo_epi16(br, three)),
                    _mm_mullo_epi16(bc, ten),
                );
                let top = _mm_add_epi16(
                    _mm_add_epi16(_mm_mullo_epi16(tl, three), _mm_mullo_epi16(tr, three)),
                    _mm_mullo_epi16(tc, ten),
                );
                (_mm_sub_epi16(right, left), _mm_sub_epi16(bottom, top))
            }
        };
        let sum = _mm_add_epi16(unsafe { abs_i16(gx, zero) }, unsafe { abs_i16(gy, zero) });
        let scaled = match mode {
            Gradient3x3MagnitudeMode::Sobel => _mm_srli_epi16(sum, 2),
            Gradient3x3MagnitudeMode::Prewitt => unsafe { div3_u16_exact(sum) },
            Gradient3x3MagnitudeMode::Scharr => _mm_srli_epi16(sum, 4),
        };
        let packed = _mm_packus_epi16(scaled, zero);
        let values = _mm_cvtsi128_si32(packed) as u32 as u64
            | ((_mm_cvtsi128_si32(_mm_srli_si128(packed, 4)) as u32 as u64) << 32);
        unsafe { (dst.as_mut_ptr().add(x) as *mut u64).write_unaligned(values) };
        x += 8;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn load_u8x8_as_i16(ptr: *const u8) -> __m128i {
    let bytes = unsafe { _mm_loadl_epi64(ptr as *const __m128i) };
    _mm_unpacklo_epi8(bytes, _mm_setzero_si128())
}

#[target_feature(enable = "sse2")]
unsafe fn abs_i16(value: __m128i, zero: __m128i) -> __m128i {
    let mask = _mm_cmpgt_epi16(zero, value);
    _mm_sub_epi16(_mm_xor_si128(value, mask), mask)
}

#[target_feature(enable = "sse2")]
unsafe fn div3_u16_exact(value: __m128i) -> __m128i {
    _mm_mulhi_epu16(value, _mm_set1_epi16(21846i16))
}

#[target_feature(enable = "sse2")]
unsafe fn median9_vectors(values: &mut [__m128i; 9]) {
    macro_rules! sort_pair {
        ($a:expr, $b:expr) => {{
            let lo = _mm_min_epu8(values[$a], values[$b]);
            let hi = _mm_max_epu8(values[$a], values[$b]);
            values[$a] = lo;
            values[$b] = hi;
        }};
    }
    sort_pair!(1, 2);
    sort_pair!(4, 5);
    sort_pair!(7, 8);
    sort_pair!(0, 1);
    sort_pair!(3, 4);
    sort_pair!(6, 7);
    sort_pair!(1, 2);
    sort_pair!(4, 5);
    sort_pair!(7, 8);
    sort_pair!(0, 3);
    sort_pair!(5, 8);
    sort_pair!(4, 7);
    sort_pair!(3, 6);
    sort_pair!(1, 4);
    sort_pair!(2, 5);
    sort_pair!(4, 7);
    sort_pair!(4, 2);
    sort_pair!(6, 4);
    sort_pair!(4, 2);
}

#[target_feature(enable = "ssse3")]
unsafe fn swap_rgb_bgr_bpp4_ssse3(width: usize, src: &[u8], dst: &mut [u8]) {
    let len = width.min(src.len() / 4).min(dst.len() / 4);
    let simd_len = len & !3;
    let mask = _mm_setr_epi8(2, 1, 0, 3, 6, 5, 4, 7, 10, 9, 8, 11, 14, 13, 12, 15);
    let mut x = 0usize;
    while x < simd_len {
        let offset = x * 4;
        let src = unsafe { _mm_loadu_si128(src.as_ptr().add(offset) as *const __m128i) };
        let swapped = _mm_shuffle_epi8(src, mask);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(offset) as *mut __m128i, swapped) };
        x += 4;
    }
    while x < len {
        let offset = x * 4;
        dst[offset] = src[offset + 2];
        dst[offset + 1] = src[offset + 1];
        dst[offset + 2] = src[offset];
        dst[offset + 3] = src[offset + 3];
        x += 1;
    }
}

#[target_feature(enable = "ssse3")]
unsafe fn alpha_premultiply_bpp4_ssse3(width: usize, row: &mut [u8]) {
    let len = width.min(row.len() / 4);
    let simd_len = len & !3;
    let alpha_shuffle = _mm_setr_epi8(
        3, 3, 3, -128, 7, 7, 7, -128, 11, 11, 11, -128, 15, 15, 15, -128,
    );
    let rgb_mask = _mm_setr_epi8(-1, -1, -1, 0, -1, -1, -1, 0, -1, -1, -1, 0, -1, -1, -1, 0);
    let alpha_mask = _mm_setr_epi8(0, 0, 0, -1, 0, 0, 0, -1, 0, 0, 0, -1, 0, 0, 0, -1);
    let zero = _mm_setzero_si128();
    let round = _mm_set1_epi16(128);
    let mut x = 0usize;
    while x < simd_len {
        let offset = x * 4;
        let value = unsafe { _mm_loadu_si128(row.as_ptr().add(offset) as *const __m128i) };
        let alpha = _mm_shuffle_epi8(value, alpha_shuffle);
        let lo = premultiply_u8x8(
            _mm_unpacklo_epi8(value, zero),
            _mm_unpacklo_epi8(alpha, zero),
            round,
        );
        let hi = premultiply_u8x8(
            _mm_unpackhi_epi8(value, zero),
            _mm_unpackhi_epi8(alpha, zero),
            round,
        );
        let premultiplied = _mm_packus_epi16(lo, hi);
        let rgb = _mm_and_si128(premultiplied, rgb_mask);
        let alpha = _mm_and_si128(value, alpha_mask);
        unsafe {
            _mm_storeu_si128(
                row.as_mut_ptr().add(offset) as *mut __m128i,
                _mm_or_si128(rgb, alpha),
            )
        };
        x += 4;
    }
    while x < len {
        let offset = x * 4;
        let alpha = u16::from(row[offset + 3]);
        row[offset] = ((u16::from(row[offset]) * alpha + 127) / 255) as u8;
        row[offset + 1] = ((u16::from(row[offset + 1]) * alpha + 127) / 255) as u8;
        row[offset + 2] = ((u16::from(row[offset + 2]) * alpha + 127) / 255) as u8;
        x += 1;
    }
}

#[target_feature(enable = "ssse3")]
fn premultiply_u8x8(value: __m128i, alpha: __m128i, round: __m128i) -> __m128i {
    let product = _mm_add_epi16(_mm_mullo_epi16(value, alpha), round);
    _mm_srli_epi16::<8>(_mm_add_epi16(product, _mm_srli_epi16::<8>(product)))
}

#[target_feature(enable = "sse4.1")]
#[target_feature(enable = "ssse3")]
unsafe fn rgb_to_ycbcr_bpp4_sse41<
    const SR: i8,
    const SG: i8,
    const SB: i8,
    const DY: usize,
    const DCB: usize,
    const DCR: usize,
>(
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(src.len() / 4).min(dst.len() / 4);
    let simd_len = len & !3;
    let r_mask = channel4_mask::<SR>();
    let g_mask = channel4_mask::<SG>();
    let b_mask = channel4_mask::<SB>();
    let round = _mm_set1_epi32(32_768);
    let chroma_offset = _mm_set1_epi32(8_388_608);
    let mut x = 0usize;
    while x < simd_len {
        let offset = x * 4;
        let value = unsafe { _mm_loadu_si128(src.as_ptr().add(offset) as *const __m128i) };
        let r = _mm_cvtepu8_epi32(_mm_shuffle_epi8(value, r_mask));
        let g = _mm_cvtepu8_epi32(_mm_shuffle_epi8(value, g_mask));
        let b = _mm_cvtepu8_epi32(_mm_shuffle_epi8(value, b_mask));
        let y = bt601_shift(_mm_add_epi32(
            round,
            _mm_add_epi32(
                _mm_mullo_epi32(r, _mm_set1_epi32(19_595)),
                _mm_add_epi32(
                    _mm_mullo_epi32(g, _mm_set1_epi32(38_470)),
                    _mm_mullo_epi32(b, _mm_set1_epi32(7_471)),
                ),
            ),
        ));
        let cb = bt601_shift(_mm_add_epi32(
            round,
            _mm_add_epi32(
                chroma_offset,
                _mm_add_epi32(
                    _mm_sub_epi32(
                        _mm_mullo_epi32(b, _mm_set1_epi32(32_768)),
                        _mm_mullo_epi32(r, _mm_set1_epi32(11_059)),
                    ),
                    _mm_mullo_epi32(g, _mm_set1_epi32(-21_709)),
                ),
            ),
        ));
        let cr = bt601_shift(_mm_add_epi32(
            round,
            _mm_add_epi32(
                chroma_offset,
                _mm_add_epi32(
                    _mm_sub_epi32(
                        _mm_mullo_epi32(r, _mm_set1_epi32(32_768)),
                        _mm_mullo_epi32(g, _mm_set1_epi32(27_439)),
                    ),
                    _mm_mullo_epi32(b, _mm_set1_epi32(-5_329)),
                ),
            ),
        ));
        let y = pack_i32x4_to_u8_array(y);
        let cb = pack_i32x4_to_u8_array(cb);
        let cr = pack_i32x4_to_u8_array(cr);
        for lane in 0..4 {
            let src_offset = offset + lane * 4;
            let dst_offset = src_offset;
            dst[dst_offset + DY] = y[lane];
            dst[dst_offset + DCB] = cb[lane];
            dst[dst_offset + DCR] = cr[lane];
            dst[dst_offset + 3] = src[src_offset + 3];
        }
        x += 4;
    }
    while x < len {
        let src_offset = x * 4;
        let r = i32::from(src[src_offset + SR as usize]);
        let g = i32::from(src[src_offset + SG as usize]);
        let b = i32::from(src[src_offset + SB as usize]);
        dst[src_offset + DY] = bt601_i32_to_u8(19_595 * r + 38_470 * g + 7_471 * b);
        dst[src_offset + DCB] = bt601_i32_to_u8(8_388_608 - 11_059 * r - 21_709 * g + 32_768 * b);
        dst[src_offset + DCR] = bt601_i32_to_u8(8_388_608 + 32_768 * r - 27_439 * g - 5_329 * b);
        dst[src_offset + 3] = src[src_offset + 3];
        x += 1;
    }
}

#[target_feature(enable = "sse4.1")]
#[target_feature(enable = "ssse3")]
unsafe fn ycbcr_to_rgb_bpp4_sse41<
    const SY: i8,
    const SCB: i8,
    const SCR: i8,
    const DR: usize,
    const DG: usize,
    const DB: usize,
>(
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(src.len() / 4).min(dst.len() / 4);
    let simd_len = len & !3;
    let y_mask = channel4_mask::<SY>();
    let cb_mask = channel4_mask::<SCB>();
    let cr_mask = channel4_mask::<SCR>();
    let round = _mm_set1_epi32(32_768);
    let offset = _mm_set1_epi32(128);
    let mut x = 0usize;
    while x < simd_len {
        let byte_offset = x * 4;
        let value = unsafe { _mm_loadu_si128(src.as_ptr().add(byte_offset) as *const __m128i) };
        let y = _mm_slli_epi32::<16>(_mm_cvtepu8_epi32(_mm_shuffle_epi8(value, y_mask)));
        let cb = _mm_sub_epi32(_mm_cvtepu8_epi32(_mm_shuffle_epi8(value, cb_mask)), offset);
        let cr = _mm_sub_epi32(_mm_cvtepu8_epi32(_mm_shuffle_epi8(value, cr_mask)), offset);
        let r = bt601_shift(_mm_add_epi32(
            round,
            _mm_add_epi32(y, _mm_mullo_epi32(cr, _mm_set1_epi32(91_881))),
        ));
        let g = bt601_shift(_mm_add_epi32(
            round,
            _mm_sub_epi32(
                _mm_sub_epi32(y, _mm_mullo_epi32(cb, _mm_set1_epi32(22_553))),
                _mm_mullo_epi32(cr, _mm_set1_epi32(46_802)),
            ),
        ));
        let b = bt601_shift(_mm_add_epi32(
            round,
            _mm_add_epi32(y, _mm_mullo_epi32(cb, _mm_set1_epi32(116_130))),
        ));
        let r = pack_i32x4_to_u8_array(r);
        let g = pack_i32x4_to_u8_array(g);
        let b = pack_i32x4_to_u8_array(b);
        for lane in 0..4 {
            let src_offset = byte_offset + lane * 4;
            let dst_offset = src_offset;
            dst[dst_offset + DR] = r[lane];
            dst[dst_offset + DG] = g[lane];
            dst[dst_offset + DB] = b[lane];
            dst[dst_offset + 3] = src[src_offset + 3];
        }
        x += 4;
    }
    while x < len {
        let src_offset = x * 4;
        let y = i32::from(src[src_offset + SY as usize]) << 16;
        let cb = i32::from(src[src_offset + SCB as usize]) - 128;
        let cr = i32::from(src[src_offset + SCR as usize]) - 128;
        dst[src_offset + DR] = bt601_i32_to_u8(y + 91_881 * cr);
        dst[src_offset + DG] = bt601_i32_to_u8(y - 22_553 * cb - 46_802 * cr);
        dst[src_offset + DB] = bt601_i32_to_u8(y + 116_130 * cb);
        dst[src_offset + 3] = src[src_offset + 3];
        x += 1;
    }
}

#[target_feature(enable = "sse4.1")]
#[inline]
fn bt601_shift(value: __m128i) -> __m128i {
    _mm_srai_epi32::<16>(value)
}

#[target_feature(enable = "ssse3")]
#[inline]
fn channel4_mask<const C: i8>() -> __m128i {
    _mm_setr_epi8(
        C,
        C + 4,
        C + 8,
        C + 12,
        -128,
        -128,
        -128,
        -128,
        -128,
        -128,
        -128,
        -128,
        -128,
        -128,
        -128,
        -128,
    )
}

#[target_feature(enable = "sse4.1")]
#[inline]
fn pack_i32x4_to_u8_array(value: __m128i) -> [u8; 4] {
    let zero = _mm_setzero_si128();
    let bytes = _mm_packus_epi16(_mm_packs_epi32(value, zero), zero);
    let mut out = [0u8; 16];
    unsafe { _mm_storeu_si128(out.as_mut_ptr() as *mut __m128i, bytes) };
    [out[0], out[1], out[2], out[3]]
}

#[inline]
fn bt601_i32_to_u8(value: i32) -> u8 {
    ((value + 32_768) >> 16).clamp(0, 255) as u8
}

#[target_feature(enable = "ssse3")]
unsafe fn downscale_2x2_u8_row_ssse3(row0: &[u8], row1: &[u8], dst: &mut [u8]) {
    let len = dst.len().min(row0.len() / 2).min(row1.len() / 2);
    let simd_len = len & !15;
    let ones = _mm_set1_epi8(1);
    let mut x = 0usize;
    while x < simd_len {
        let src_offset = x * 2;
        let top0 = unsafe { _mm_loadu_si128(row0.as_ptr().add(src_offset) as *const __m128i) };
        let top1 = unsafe { _mm_loadu_si128(row0.as_ptr().add(src_offset + 16) as *const __m128i) };
        let bottom0 = unsafe { _mm_loadu_si128(row1.as_ptr().add(src_offset) as *const __m128i) };
        let bottom1 =
            unsafe { _mm_loadu_si128(row1.as_ptr().add(src_offset + 16) as *const __m128i) };
        let lo = _mm_srli_epi16::<2>(_mm_add_epi16(
            _mm_maddubs_epi16(top0, ones),
            _mm_maddubs_epi16(bottom0, ones),
        ));
        let hi = _mm_srli_epi16::<2>(_mm_add_epi16(
            _mm_maddubs_epi16(top1, ones),
            _mm_maddubs_epi16(bottom1, ones),
        ));
        let out = _mm_packus_epi16(lo, hi);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, out) };
        x += 16;
    }
    while x < len {
        let src_offset = x * 2;
        let sum = u16::from(row0[src_offset])
            + u16::from(row0[src_offset + 1])
            + u16::from(row1[src_offset])
            + u16::from(row1[src_offset + 1]);
        dst[x] = (sum >> 2) as u8;
        x += 1;
    }
}

#[target_feature(enable = "ssse3")]
unsafe fn mask_highlight_replace_bpp4_ssse3<const R: usize, const G: usize, const B: usize>(
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    r: u8,
    g: u8,
    b: u8,
) {
    let len = width.min(mask.len()).min(row.len() / 4);
    let simd_len = len & !3;
    let mask_shuffle = _mm_setr_epi8(0, 0, 0, -128, 1, 1, 1, -128, 2, 2, 2, -128, 3, 3, 3, -128);
    let zero = _mm_setzero_si128();
    let color = match (R, G, B) {
        (0, 1, 2) => _mm_setr_epi8(
            r as i8, g as i8, b as i8, 0, r as i8, g as i8, b as i8, 0, r as i8, g as i8, b as i8,
            0, r as i8, g as i8, b as i8, 0,
        ),
        (2, 1, 0) => _mm_setr_epi8(
            b as i8, g as i8, r as i8, 0, b as i8, g as i8, r as i8, 0, b as i8, g as i8, r as i8,
            0, b as i8, g as i8, r as i8, 0,
        ),
        _ => unreachable!(),
    };
    let mut x = 0usize;
    while x < simd_len {
        let byte_offset = x * 4;
        let current = unsafe { _mm_loadu_si128(row.as_ptr().add(byte_offset) as *const __m128i) };
        let mask4 = unsafe {
            _mm_cvtsi32_si128(std::ptr::read_unaligned(mask.as_ptr().add(x) as *const i32))
        };
        let lane_mask = _mm_shuffle_epi8(mask4, mask_shuffle);
        let lane_mask =
            _mm_andnot_si128(_mm_cmpeq_epi8(lane_mask, zero), _mm_cmpeq_epi8(zero, zero));
        let out = _mm_or_si128(
            _mm_and_si128(color, lane_mask),
            _mm_andnot_si128(lane_mask, current),
        );
        unsafe { _mm_storeu_si128(row.as_mut_ptr().add(byte_offset) as *mut __m128i, out) };
        x += 4;
    }
    while x < len {
        if mask[x] != 0 {
            let offset = x * 4;
            row[offset + R] = r;
            row[offset + G] = g;
            row[offset + B] = b;
        }
        x += 1;
    }
}

#[target_feature(enable = "ssse3")]
unsafe fn mask_highlight_average_bpp4_ssse3<const R: usize, const G: usize, const B: usize>(
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    r: u8,
    g: u8,
    b: u8,
) {
    let len = width.min(mask.len()).min(row.len() / 4);
    let simd_len = len & !3;
    let mask_shuffle = _mm_setr_epi8(0, 0, 0, -128, 1, 1, 1, -128, 2, 2, 2, -128, 3, 3, 3, -128);
    let zero = _mm_setzero_si128();
    let color = match (R, G, B) {
        (0, 1, 2) => _mm_setr_epi8(
            r as i8, g as i8, b as i8, 0, r as i8, g as i8, b as i8, 0, r as i8, g as i8, b as i8,
            0, r as i8, g as i8, b as i8, 0,
        ),
        (2, 1, 0) => _mm_setr_epi8(
            b as i8, g as i8, r as i8, 0, b as i8, g as i8, r as i8, 0, b as i8, g as i8, r as i8,
            0, b as i8, g as i8, r as i8, 0,
        ),
        _ => unreachable!(),
    };
    let mut x = 0usize;
    while x < simd_len {
        let byte_offset = x * 4;
        let current = unsafe { _mm_loadu_si128(row.as_ptr().add(byte_offset) as *const __m128i) };
        let mask4 = unsafe {
            _mm_cvtsi32_si128(std::ptr::read_unaligned(mask.as_ptr().add(x) as *const i32))
        };
        let lane_mask = _mm_shuffle_epi8(mask4, mask_shuffle);
        let lane_mask =
            _mm_andnot_si128(_mm_cmpeq_epi8(lane_mask, zero), _mm_cmpeq_epi8(zero, zero));
        let lo = _mm_srli_epi16::<1>(_mm_add_epi16(
            _mm_unpacklo_epi8(current, zero),
            _mm_unpacklo_epi8(color, zero),
        ));
        let hi = _mm_srli_epi16::<1>(_mm_add_epi16(
            _mm_unpackhi_epi8(current, zero),
            _mm_unpackhi_epi8(color, zero),
        ));
        let averaged = _mm_packus_epi16(lo, hi);
        let out = _mm_or_si128(
            _mm_and_si128(averaged, lane_mask),
            _mm_andnot_si128(lane_mask, current),
        );
        unsafe { _mm_storeu_si128(row.as_mut_ptr().add(byte_offset) as *mut __m128i, out) };
        x += 4;
    }
    while x < len {
        if mask[x] != 0 {
            let offset = x * 4;
            row[offset + R] = ((u16::from(row[offset + R]) + u16::from(r)) / 2) as u8;
            row[offset + G] = ((u16::from(row[offset + G]) + u16::from(g)) / 2) as u8;
            row[offset + B] = ((u16::from(row[offset + B]) + u16::from(b)) / 2) as u8;
        }
        x += 1;
    }
}

#[target_feature(enable = "ssse3")]
unsafe fn mask_highlight_additive_bpp4_ssse3<const R: usize, const G: usize, const B: usize>(
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    r: u8,
    g: u8,
    b: u8,
) {
    let len = width.min(mask.len()).min(row.len() / 4);
    let simd_len = len & !3;
    let mask_shuffle = _mm_setr_epi8(0, 0, 0, -128, 1, 1, 1, -128, 2, 2, 2, -128, 3, 3, 3, -128);
    let zero = _mm_setzero_si128();
    let color = match (R, G, B) {
        (0, 1, 2) => _mm_setr_epi8(
            r as i8, g as i8, b as i8, 0, r as i8, g as i8, b as i8, 0, r as i8, g as i8, b as i8,
            0, r as i8, g as i8, b as i8, 0,
        ),
        (2, 1, 0) => _mm_setr_epi8(
            b as i8, g as i8, r as i8, 0, b as i8, g as i8, r as i8, 0, b as i8, g as i8, r as i8,
            0, b as i8, g as i8, r as i8, 0,
        ),
        _ => unreachable!(),
    };
    let mut x = 0usize;
    while x < simd_len {
        let byte_offset = x * 4;
        let current = unsafe { _mm_loadu_si128(row.as_ptr().add(byte_offset) as *const __m128i) };
        let mask4 = unsafe {
            _mm_cvtsi32_si128(std::ptr::read_unaligned(mask.as_ptr().add(x) as *const i32))
        };
        let lane_mask = _mm_shuffle_epi8(mask4, mask_shuffle);
        let lane_mask =
            _mm_andnot_si128(_mm_cmpeq_epi8(lane_mask, zero), _mm_cmpeq_epi8(zero, zero));
        let added = _mm_adds_epu8(current, color);
        let out = _mm_or_si128(
            _mm_and_si128(added, lane_mask),
            _mm_andnot_si128(lane_mask, current),
        );
        unsafe { _mm_storeu_si128(row.as_mut_ptr().add(byte_offset) as *mut __m128i, out) };
        x += 4;
    }
    while x < len {
        if mask[x] != 0 {
            let offset = x * 4;
            row[offset + R] = row[offset + R].saturating_add(r);
            row[offset + G] = row[offset + G].saturating_add(g);
            row[offset + B] = row[offset + B].saturating_add(b);
        }
        x += 1;
    }
}

#[target_feature(enable = "ssse3")]
unsafe fn mask_apply_rgba_replace_bpp4_ssse3<
    const R: usize,
    const G: usize,
    const B: usize,
    const A: usize,
>(
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    color: Rgba8,
) {
    let len = width.min(mask.len()).min(row.len() / 4);
    let simd_len = len & !3;
    let mask_shuffle = _mm_setr_epi8(0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3);
    let zero = _mm_setzero_si128();
    let packed = match (R, G, B, A) {
        (0, 1, 2, 3) => _mm_setr_epi8(
            color.r as i8,
            color.g as i8,
            color.b as i8,
            color.a as i8,
            color.r as i8,
            color.g as i8,
            color.b as i8,
            color.a as i8,
            color.r as i8,
            color.g as i8,
            color.b as i8,
            color.a as i8,
            color.r as i8,
            color.g as i8,
            color.b as i8,
            color.a as i8,
        ),
        (2, 1, 0, 3) => _mm_setr_epi8(
            color.b as i8,
            color.g as i8,
            color.r as i8,
            color.a as i8,
            color.b as i8,
            color.g as i8,
            color.r as i8,
            color.a as i8,
            color.b as i8,
            color.g as i8,
            color.r as i8,
            color.a as i8,
            color.b as i8,
            color.g as i8,
            color.r as i8,
            color.a as i8,
        ),
        _ => unreachable!(),
    };
    let mut x = 0usize;
    while x < simd_len {
        let byte_offset = x * 4;
        let current = unsafe { _mm_loadu_si128(row.as_ptr().add(byte_offset) as *const __m128i) };
        let mask4 = unsafe {
            _mm_cvtsi32_si128(std::ptr::read_unaligned(mask.as_ptr().add(x) as *const i32))
        };
        let lane_mask = _mm_shuffle_epi8(mask4, mask_shuffle);
        let lane_mask =
            _mm_andnot_si128(_mm_cmpeq_epi8(lane_mask, zero), _mm_cmpeq_epi8(zero, zero));
        let out = _mm_or_si128(
            _mm_and_si128(packed, lane_mask),
            _mm_andnot_si128(lane_mask, current),
        );
        unsafe { _mm_storeu_si128(row.as_mut_ptr().add(byte_offset) as *mut __m128i, out) };
        x += 4;
    }
    while x < len {
        if mask[x] != 0 {
            let offset = x * 4;
            row[offset + R] = color.r;
            row[offset + G] = color.g;
            row[offset + B] = color.b;
            row[offset + A] = color.a;
        }
        x += 1;
    }
}

#[target_feature(enable = "ssse3")]
unsafe fn source_over_packed4_row_ssse3(width: usize, src: &[u8], dst: &mut [u8]) {
    let len = width.min(src.len() / 4).min(dst.len() / 4);
    let simd_len = len & !3;
    let alpha_shuffle = _mm_setr_epi8(
        3, 3, 3, -128, 7, 7, 7, -128, 11, 11, 11, -128, 15, 15, 15, -128,
    );
    let alpha_mask = _mm_setr_epi8(0, 0, 0, -1, 0, 0, 0, -1, 0, 0, 0, -1, 0, 0, 0, -1);
    let alpha_fill = _mm_setr_epi8(0, 0, 0, -1, 0, 0, 0, -1, 0, 0, 0, -1, 0, 0, 0, -1);
    let zero = _mm_setzero_si128();
    let bias = _mm_set1_epi16(127);
    let max_alpha = _mm_set1_epi16(255);
    let mut x = 0usize;
    while x < simd_len {
        let offset = x * 4;
        let src_px = unsafe { _mm_loadu_si128(src.as_ptr().add(offset) as *const __m128i) };
        let dst_px = unsafe { _mm_loadu_si128(dst.as_ptr().add(offset) as *const __m128i) };
        let alpha_bytes = _mm_shuffle_epi8(src_px, alpha_shuffle);
        let src_lo = _mm_unpacklo_epi8(src_px, zero);
        let src_hi = _mm_unpackhi_epi8(src_px, zero);
        let dst_lo = _mm_unpacklo_epi8(dst_px, zero);
        let dst_hi = _mm_unpackhi_epi8(dst_px, zero);
        let alpha_lo = _mm_unpacklo_epi8(alpha_bytes, zero);
        let alpha_hi = _mm_unpackhi_epi8(alpha_bytes, zero);
        let inv_lo = _mm_sub_epi16(max_alpha, alpha_lo);
        let inv_hi = _mm_sub_epi16(max_alpha, alpha_hi);
        let blended_lo = unsafe {
            div255_u16(_mm_add_epi16(
                _mm_add_epi16(
                    _mm_mullo_epi16(src_lo, alpha_lo),
                    _mm_mullo_epi16(dst_lo, inv_lo),
                ),
                bias,
            ))
        };
        let blended_hi = unsafe {
            div255_u16(_mm_add_epi16(
                _mm_add_epi16(
                    _mm_mullo_epi16(src_hi, alpha_hi),
                    _mm_mullo_epi16(dst_hi, inv_hi),
                ),
                bias,
            ))
        };
        let blended = _mm_packus_epi16(blended_lo, blended_hi);
        let out = _mm_or_si128(_mm_andnot_si128(alpha_mask, blended), alpha_fill);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(offset) as *mut __m128i, out) };
        x += 4;
    }
    while x < len {
        let offset = x * 4;
        let alpha = u16::from(src[offset + 3]);
        let inv = 255u16.saturating_sub(alpha);
        dst[offset] =
            (((u16::from(src[offset]) * alpha) + (u16::from(dst[offset]) * inv) + 127) / 255) as u8;
        dst[offset + 1] =
            (((u16::from(src[offset + 1]) * alpha) + (u16::from(dst[offset + 1]) * inv) + 127)
                / 255) as u8;
        dst[offset + 2] =
            (((u16::from(src[offset + 2]) * alpha) + (u16::from(dst[offset + 2]) * inv) + 127)
                / 255) as u8;
        dst[offset + 3] = 255;
        x += 1;
    }
}

#[target_feature(enable = "ssse3")]
unsafe fn additive_packed4_row_ssse3(width: usize, src: &[u8], dst: &mut [u8]) {
    let len = width.min(src.len() / 4).min(dst.len() / 4);
    let simd_len = len & !3;
    let alpha_shuffle = _mm_setr_epi8(
        3, 3, 3, -128, 7, 7, 7, -128, 11, 11, 11, -128, 15, 15, 15, -128,
    );
    let alpha_mask = _mm_setr_epi8(0, 0, 0, -1, 0, 0, 0, -1, 0, 0, 0, -1, 0, 0, 0, -1);
    let alpha_fill = _mm_setr_epi8(0, 0, 0, -1, 0, 0, 0, -1, 0, 0, 0, -1, 0, 0, 0, -1);
    let zero = _mm_setzero_si128();
    let bias = _mm_set1_epi16(127);
    let mut x = 0usize;
    while x < simd_len {
        let offset = x * 4;
        let src_px = unsafe { _mm_loadu_si128(src.as_ptr().add(offset) as *const __m128i) };
        let dst_px = unsafe { _mm_loadu_si128(dst.as_ptr().add(offset) as *const __m128i) };
        let alpha_bytes = _mm_shuffle_epi8(src_px, alpha_shuffle);
        let src_lo = _mm_unpacklo_epi8(src_px, zero);
        let src_hi = _mm_unpackhi_epi8(src_px, zero);
        let alpha_lo = _mm_unpacklo_epi8(alpha_bytes, zero);
        let alpha_hi = _mm_unpackhi_epi8(alpha_bytes, zero);
        let add_lo = unsafe { div255_u16(_mm_add_epi16(_mm_mullo_epi16(src_lo, alpha_lo), bias)) };
        let add_hi = unsafe { div255_u16(_mm_add_epi16(_mm_mullo_epi16(src_hi, alpha_hi), bias)) };
        let add = _mm_packus_epi16(add_lo, add_hi);
        let added = _mm_adds_epu8(dst_px, add);
        let out = _mm_or_si128(_mm_andnot_si128(alpha_mask, added), alpha_fill);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(offset) as *mut __m128i, out) };
        x += 4;
    }
    while x < len {
        let offset = x * 4;
        let alpha = u16::from(src[offset + 3]);
        dst[offset] =
            dst[offset].saturating_add(((u16::from(src[offset]) * alpha + 127) / 255) as u8);
        dst[offset + 1] = dst[offset + 1]
            .saturating_add(((u16::from(src[offset + 1]) * alpha + 127) / 255) as u8);
        dst[offset + 2] = dst[offset + 2]
            .saturating_add(((u16::from(src[offset + 2]) * alpha + 127) / 255) as u8);
        dst[offset + 3] = 255;
        x += 1;
    }
}

#[target_feature(enable = "sse2")]
unsafe fn div255_u16(value: __m128i) -> __m128i {
    let value = _mm_add_epi16(value, _mm_set1_epi16(1));
    let value = _mm_add_epi16(value, _mm_srli_epi16(value, 8));
    _mm_srli_epi16(value, 8)
}

#[target_feature(enable = "sse2")]
unsafe fn horizontal_3tap_luma_row_u16_sse2(data: &[u8], out: &mut [u16]) {
    let len = data.len().min(out.len());
    if len == 0 {
        return;
    }
    out[0] = 3 * u16::from(data[0]) + u16::from(data[len.min(2) - 1]);
    let zero = _mm_setzero_si128();
    let mut x = 1usize;
    while x + 16 <= len.saturating_sub(1) {
        let left = unsafe { _mm_loadu_si128(data.as_ptr().add(x - 1) as *const __m128i) };
        let center = unsafe { _mm_loadu_si128(data.as_ptr().add(x) as *const __m128i) };
        let right = unsafe { _mm_loadu_si128(data.as_ptr().add(x + 1) as *const __m128i) };
        let lo = _mm_add_epi16(
            _mm_add_epi16(
                _mm_unpacklo_epi8(left, zero),
                _mm_unpacklo_epi8(right, zero),
            ),
            _mm_add_epi16(
                _mm_unpacklo_epi8(center, zero),
                _mm_unpacklo_epi8(center, zero),
            ),
        );
        let hi = _mm_add_epi16(
            _mm_add_epi16(
                _mm_unpackhi_epi8(left, zero),
                _mm_unpackhi_epi8(right, zero),
            ),
            _mm_add_epi16(
                _mm_unpackhi_epi8(center, zero),
                _mm_unpackhi_epi8(center, zero),
            ),
        );
        unsafe {
            _mm_storeu_si128(out.as_mut_ptr().add(x) as *mut __m128i, lo);
            _mm_storeu_si128(out.as_mut_ptr().add(x + 8) as *mut __m128i, hi);
        }
        x += 16;
    }
    while x < len.saturating_sub(1) {
        out[x] = u16::from(data[x - 1]) + 2 * u16::from(data[x]) + u16::from(data[x + 1]);
        x += 1;
    }
    if len > 1 {
        out[len - 1] = u16::from(data[len - 2]) + 3 * u16::from(data[len - 1]);
    }
}

#[target_feature(enable = "sse2")]
unsafe fn horizontal_3tap_luma_row_u32_sse2(data: &[u8], out: &mut [u32]) {
    let len = data.len().min(out.len());
    if len == 0 {
        return;
    }
    out[0] = 3 * u32::from(data[0]) + u32::from(data[len.min(2) - 1]);
    let zero = _mm_setzero_si128();
    let mut x = 1usize;
    while x + 16 <= len.saturating_sub(1) {
        let left = unsafe { _mm_loadu_si128(data.as_ptr().add(x - 1) as *const __m128i) };
        let center = unsafe { _mm_loadu_si128(data.as_ptr().add(x) as *const __m128i) };
        let right = unsafe { _mm_loadu_si128(data.as_ptr().add(x + 1) as *const __m128i) };
        let lo = _mm_add_epi16(
            _mm_add_epi16(
                _mm_unpacklo_epi8(left, zero),
                _mm_unpacklo_epi8(right, zero),
            ),
            _mm_add_epi16(
                _mm_unpacklo_epi8(center, zero),
                _mm_unpacklo_epi8(center, zero),
            ),
        );
        let hi = _mm_add_epi16(
            _mm_add_epi16(
                _mm_unpackhi_epi8(left, zero),
                _mm_unpackhi_epi8(right, zero),
            ),
            _mm_add_epi16(
                _mm_unpackhi_epi8(center, zero),
                _mm_unpackhi_epi8(center, zero),
            ),
        );
        unsafe {
            _mm_storeu_si128(
                out.as_mut_ptr().add(x) as *mut __m128i,
                _mm_unpacklo_epi16(lo, zero),
            );
            _mm_storeu_si128(
                out.as_mut_ptr().add(x + 4) as *mut __m128i,
                _mm_unpackhi_epi16(lo, zero),
            );
            _mm_storeu_si128(
                out.as_mut_ptr().add(x + 8) as *mut __m128i,
                _mm_unpacklo_epi16(hi, zero),
            );
            _mm_storeu_si128(
                out.as_mut_ptr().add(x + 12) as *mut __m128i,
                _mm_unpackhi_epi16(hi, zero),
            );
        }
        x += 16;
    }
    while x < len.saturating_sub(1) {
        out[x] = u32::from(data[x - 1]) + 2 * u32::from(data[x]) + u32::from(data[x + 1]);
        x += 1;
    }
    if len > 1 {
        out[len - 1] = u32::from(data[len - 2]) + 3 * u32::from(data[len - 1]);
    }
}

#[target_feature(enable = "sse2")]
unsafe fn sum_abs_diff_native_row_sse2(prev: &[u8], current: &[u8]) -> u64 {
    let len = prev.len().min(current.len());
    let simd_len = len & !15;
    let zero = _mm_setzero_si128();
    let mut acc = zero;
    let mut x = 0usize;
    while x < simd_len {
        let prev = unsafe { _mm_loadu_si128(prev.as_ptr().add(x) as *const __m128i) };
        let current = unsafe { _mm_loadu_si128(current.as_ptr().add(x) as *const __m128i) };
        acc = _mm_add_epi64(acc, _mm_sad_epu8(current, prev));
        x += 16;
    }

    let mut lanes = [0u64; 2];
    unsafe { _mm_storeu_si128(lanes.as_mut_ptr() as *mut __m128i, acc) };
    let mut sum = lanes[0].saturating_add(lanes[1]);
    while x < len {
        sum += u64::from(current[x].abs_diff(prev[x]));
        x += 1;
    }
    sum
}

#[target_feature(enable = "ssse3")]
unsafe fn sum_abs_diff_luma_strided2_row_ssse3(width: usize, prev: &[u8], current: &[u8]) -> u64 {
    let len = width.min(prev.len() / 2).min(current.len() / 2);
    let simd_len = len & !15;
    let even_bytes = _mm_setr_epi8(
        0, 2, 4, 6, 8, 10, 12, 14, -128, -128, -128, -128, -128, -128, -128, -128,
    );
    let zero = _mm_setzero_si128();
    let mut acc = zero;
    let mut x = 0usize;
    while x < simd_len {
        let base = x * 2;
        let pa = unsafe { _mm_loadu_si128(prev.as_ptr().add(base) as *const __m128i) };
        let pb = unsafe { _mm_loadu_si128(prev.as_ptr().add(base + 16) as *const __m128i) };
        let ca = unsafe { _mm_loadu_si128(current.as_ptr().add(base) as *const __m128i) };
        let cb = unsafe { _mm_loadu_si128(current.as_ptr().add(base + 16) as *const __m128i) };
        let prev_luma = _mm_or_si128(
            _mm_shuffle_epi8(pa, even_bytes),
            _mm_slli_si128::<8>(_mm_shuffle_epi8(pb, even_bytes)),
        );
        let current_luma = _mm_or_si128(
            _mm_shuffle_epi8(ca, even_bytes),
            _mm_slli_si128::<8>(_mm_shuffle_epi8(cb, even_bytes)),
        );
        acc = _mm_add_epi64(acc, _mm_sad_epu8(current_luma, prev_luma));
        x += 16;
    }
    let mut lanes = [0u64; 2];
    unsafe { _mm_storeu_si128(lanes.as_mut_ptr() as *mut __m128i, acc) };
    let mut sum = lanes[0].saturating_add(lanes[1]);
    while x < len {
        let offset = x * 2;
        sum += u64::from(current[offset].abs_diff(prev[offset]));
        x += 1;
    }
    sum
}

#[target_feature(enable = "ssse3")]
unsafe fn sum_abs_diff_packed_luma_row_bpp3_ssse3<const R: i8, const G: i8, const B: i8>(
    width: usize,
    prev: &[u8],
    current: &[u8],
) -> u64 {
    let len = width.min(prev.len() / 3).min(current.len() / 3);
    let simd_len = len & !15;
    let zero = _mm_setzero_si128();
    let mut acc = zero;
    let mut x = 0usize;
    while x < simd_len {
        let base = x * 3;
        let pa = unsafe { _mm_loadu_si128(prev.as_ptr().add(base) as *const __m128i) };
        let pb = unsafe { _mm_loadu_si128(prev.as_ptr().add(base + 16) as *const __m128i) };
        let pc = unsafe { _mm_loadu_si128(prev.as_ptr().add(base + 32) as *const __m128i) };
        let ca = unsafe { _mm_loadu_si128(current.as_ptr().add(base) as *const __m128i) };
        let cb = unsafe { _mm_loadu_si128(current.as_ptr().add(base + 16) as *const __m128i) };
        let cc = unsafe { _mm_loadu_si128(current.as_ptr().add(base + 32) as *const __m128i) };
        let prev_luma = luma_16_u8(
            gather_bpp3_channel::<R>(pa, pb, pc),
            gather_bpp3_channel::<G>(pa, pb, pc),
            gather_bpp3_channel::<B>(pa, pb, pc),
        );
        let current_luma = luma_16_u8(
            gather_bpp3_channel::<R>(ca, cb, cc),
            gather_bpp3_channel::<G>(ca, cb, cc),
            gather_bpp3_channel::<B>(ca, cb, cc),
        );
        acc = _mm_add_epi64(acc, _mm_sad_epu8(current_luma, prev_luma));
        x += 16;
    }
    let mut lanes = [0u64; 2];
    unsafe { _mm_storeu_si128(lanes.as_mut_ptr() as *mut __m128i, acc) };
    let mut sum = lanes[0].saturating_add(lanes[1]);
    while x < len {
        let base = x * 3;
        let prev_luma = scalar_packed_luma::<R, G, B>(prev, base);
        let current_luma = scalar_packed_luma::<R, G, B>(current, base);
        sum += u64::from(current_luma.abs_diff(prev_luma));
        x += 1;
    }
    sum
}

#[target_feature(enable = "ssse3")]
unsafe fn sum_abs_diff_packed_luma_row_bpp4_ssse3<const R: i8, const G: i8, const B: i8>(
    width: usize,
    prev: &[u8],
    current: &[u8],
) -> u64 {
    let len = width.min(prev.len() / 4).min(current.len() / 4);
    let simd_len = len & !15;
    let zero = _mm_setzero_si128();
    let mut acc = zero;
    let mut x = 0usize;
    while x < simd_len {
        let base = x * 4;
        let pa = unsafe { _mm_loadu_si128(prev.as_ptr().add(base) as *const __m128i) };
        let pb = unsafe { _mm_loadu_si128(prev.as_ptr().add(base + 16) as *const __m128i) };
        let pc = unsafe { _mm_loadu_si128(prev.as_ptr().add(base + 32) as *const __m128i) };
        let pd = unsafe { _mm_loadu_si128(prev.as_ptr().add(base + 48) as *const __m128i) };
        let ca = unsafe { _mm_loadu_si128(current.as_ptr().add(base) as *const __m128i) };
        let cb = unsafe { _mm_loadu_si128(current.as_ptr().add(base + 16) as *const __m128i) };
        let cc = unsafe { _mm_loadu_si128(current.as_ptr().add(base + 32) as *const __m128i) };
        let cd = unsafe { _mm_loadu_si128(current.as_ptr().add(base + 48) as *const __m128i) };
        let prev_luma = luma_16_u8(
            gather_bpp4_channel::<R>(pa, pb, pc, pd),
            gather_bpp4_channel::<G>(pa, pb, pc, pd),
            gather_bpp4_channel::<B>(pa, pb, pc, pd),
        );
        let current_luma = luma_16_u8(
            gather_bpp4_channel::<R>(ca, cb, cc, cd),
            gather_bpp4_channel::<G>(ca, cb, cc, cd),
            gather_bpp4_channel::<B>(ca, cb, cc, cd),
        );
        acc = _mm_add_epi64(acc, _mm_sad_epu8(current_luma, prev_luma));
        x += 16;
    }
    let mut lanes = [0u64; 2];
    unsafe { _mm_storeu_si128(lanes.as_mut_ptr() as *mut __m128i, acc) };
    let mut sum = lanes[0].saturating_add(lanes[1]);
    while x < len {
        let base = x * 4;
        let prev_luma = scalar_packed_luma::<R, G, B>(prev, base);
        let current_luma = scalar_packed_luma::<R, G, B>(current, base);
        sum += u64::from(current_luma.abs_diff(prev_luma));
        x += 1;
    }
    sum
}

#[target_feature(enable = "avx2")]
unsafe fn sum_abs_diff_packed_luma_row_bpp4_avx2<const R: i8, const G: i8, const B: i8>(
    width: usize,
    prev: &[u8],
    current: &[u8],
) -> u64 {
    let len = width.min(prev.len() / 4).min(current.len() / 4);
    let simd_len = len & !7;
    let zero128 = _mm_setzero_si128();
    let zero256 = _mm256_setzero_si256();
    let mut acc = zero128;
    let mut x = 0usize;
    while x < simd_len {
        let base = x * 4;
        let prev_pixels = unsafe { _mm256_loadu_si256(prev.as_ptr().add(base) as *const __m256i) };
        let current_pixels =
            unsafe { _mm256_loadu_si256(current.as_ptr().add(base) as *const __m256i) };
        let prev_sums = _mm256_srli_epi16::<8>(luma_sum_8_packed4_u16::<R, G, B>(prev_pixels));
        let current_sums =
            _mm256_srli_epi16::<8>(luma_sum_8_packed4_u16::<R, G, B>(current_pixels));
        let prev_luma = _mm256_packus_epi16(prev_sums, zero256);
        let current_luma = _mm256_packus_epi16(current_sums, zero256);
        let prev_luma = _mm256_castsi256_si128(_mm256_permute4x64_epi64::<0xd8>(prev_luma));
        let current_luma = _mm256_castsi256_si128(_mm256_permute4x64_epi64::<0xd8>(current_luma));
        acc = _mm_add_epi64(acc, _mm_sad_epu8(current_luma, prev_luma));
        x += 8;
    }
    let mut lanes = [0u64; 2];
    unsafe { _mm_storeu_si128(lanes.as_mut_ptr() as *mut __m128i, acc) };
    let mut sum = lanes[0].saturating_add(lanes[1]);
    while x < len {
        let base = x * 4;
        let prev_luma = scalar_packed_luma::<R, G, B>(prev, base);
        let current_luma = scalar_packed_luma::<R, G, B>(current, base);
        sum += u64::from(current_luma.abs_diff(prev_luma));
        x += 1;
    }
    sum
}

#[target_feature(enable = "ssse3")]
unsafe fn abs_diff_packed_luma_row_bpp3_ssse3<const R: i8, const G: i8, const B: i8>(
    width: usize,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    let len = width
        .min(dst.len())
        .min(prev.len() / 3)
        .min(current.len() / 3);
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let base = x * 3;
        let pa = unsafe { _mm_loadu_si128(prev.as_ptr().add(base) as *const __m128i) };
        let pb = unsafe { _mm_loadu_si128(prev.as_ptr().add(base + 16) as *const __m128i) };
        let pc = unsafe { _mm_loadu_si128(prev.as_ptr().add(base + 32) as *const __m128i) };
        let ca = unsafe { _mm_loadu_si128(current.as_ptr().add(base) as *const __m128i) };
        let cb = unsafe { _mm_loadu_si128(current.as_ptr().add(base + 16) as *const __m128i) };
        let cc = unsafe { _mm_loadu_si128(current.as_ptr().add(base + 32) as *const __m128i) };
        let prev_luma = luma_16_u8(
            gather_bpp3_channel::<R>(pa, pb, pc),
            gather_bpp3_channel::<G>(pa, pb, pc),
            gather_bpp3_channel::<B>(pa, pb, pc),
        );
        let current_luma = luma_16_u8(
            gather_bpp3_channel::<R>(ca, cb, cc),
            gather_bpp3_channel::<G>(ca, cb, cc),
            gather_bpp3_channel::<B>(ca, cb, cc),
        );
        let delta = _mm_or_si128(
            _mm_subs_epu8(current_luma, prev_luma),
            _mm_subs_epu8(prev_luma, current_luma),
        );
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, delta) };
        x += 16;
    }
    while x < len {
        let base = x * 3;
        let prev_luma = scalar_packed_luma::<R, G, B>(prev, base);
        let current_luma = scalar_packed_luma::<R, G, B>(current, base);
        dst[x] = current_luma.abs_diff(prev_luma);
        x += 1;
    }
}

#[target_feature(enable = "ssse3")]
unsafe fn abs_diff_packed_luma_row_bpp4_ssse3<const R: i8, const G: i8, const B: i8>(
    width: usize,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    let len = width
        .min(dst.len())
        .min(prev.len() / 4)
        .min(current.len() / 4);
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let base = x * 4;
        let pa = unsafe { _mm_loadu_si128(prev.as_ptr().add(base) as *const __m128i) };
        let pb = unsafe { _mm_loadu_si128(prev.as_ptr().add(base + 16) as *const __m128i) };
        let pc = unsafe { _mm_loadu_si128(prev.as_ptr().add(base + 32) as *const __m128i) };
        let pd = unsafe { _mm_loadu_si128(prev.as_ptr().add(base + 48) as *const __m128i) };
        let ca = unsafe { _mm_loadu_si128(current.as_ptr().add(base) as *const __m128i) };
        let cb = unsafe { _mm_loadu_si128(current.as_ptr().add(base + 16) as *const __m128i) };
        let cc = unsafe { _mm_loadu_si128(current.as_ptr().add(base + 32) as *const __m128i) };
        let cd = unsafe { _mm_loadu_si128(current.as_ptr().add(base + 48) as *const __m128i) };
        let prev_luma = luma_16_u8(
            gather_bpp4_channel::<R>(pa, pb, pc, pd),
            gather_bpp4_channel::<G>(pa, pb, pc, pd),
            gather_bpp4_channel::<B>(pa, pb, pc, pd),
        );
        let current_luma = luma_16_u8(
            gather_bpp4_channel::<R>(ca, cb, cc, cd),
            gather_bpp4_channel::<G>(ca, cb, cc, cd),
            gather_bpp4_channel::<B>(ca, cb, cc, cd),
        );
        let delta = _mm_or_si128(
            _mm_subs_epu8(current_luma, prev_luma),
            _mm_subs_epu8(prev_luma, current_luma),
        );
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, delta) };
        x += 16;
    }
    while x < len {
        let base = x * 4;
        let prev_luma = scalar_packed_luma::<R, G, B>(prev, base);
        let current_luma = scalar_packed_luma::<R, G, B>(current, base);
        dst[x] = current_luma.abs_diff(prev_luma);
        x += 1;
    }
}

#[target_feature(enable = "avx2")]
unsafe fn abs_diff_packed_luma_row_bpp4_avx2<const R: i8, const G: i8, const B: i8>(
    width: usize,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    let len = width
        .min(dst.len())
        .min(prev.len() / 4)
        .min(current.len() / 4);
    let simd_len = len & !7;
    let zero = _mm256_setzero_si256();
    let mut x = 0usize;
    while x < simd_len {
        let base = x * 4;
        let prev_pixels = unsafe { _mm256_loadu_si256(prev.as_ptr().add(base) as *const __m256i) };
        let current_pixels =
            unsafe { _mm256_loadu_si256(current.as_ptr().add(base) as *const __m256i) };
        let prev_luma = _mm256_srli_epi16::<8>(luma_sum_8_packed4_u16::<R, G, B>(prev_pixels));
        let current_luma =
            _mm256_srli_epi16::<8>(luma_sum_8_packed4_u16::<R, G, B>(current_pixels));
        let prev_luma = _mm256_packus_epi16(prev_luma, zero);
        let current_luma = _mm256_packus_epi16(current_luma, zero);
        let prev_luma = _mm256_castsi256_si128(_mm256_permute4x64_epi64::<0xd8>(prev_luma));
        let current_luma = _mm256_castsi256_si128(_mm256_permute4x64_epi64::<0xd8>(current_luma));
        let delta = _mm_or_si128(
            _mm_subs_epu8(current_luma, prev_luma),
            _mm_subs_epu8(prev_luma, current_luma),
        );
        unsafe { _mm_storel_epi64(dst.as_mut_ptr().add(x) as *mut __m128i, delta) };
        x += 8;
    }
    while x < len {
        let base = x * 4;
        let prev_luma = scalar_packed_luma::<R, G, B>(prev, base);
        let current_luma = scalar_packed_luma::<R, G, B>(current, base);
        dst[x] = current_luma.abs_diff(prev_luma);
        x += 1;
    }
}

#[target_feature(enable = "sse2")]
unsafe fn threshold_luma_native_row_sse2(level: u8, src: &[u8], dst: &mut [u8]) {
    let len = src.len().min(dst.len());
    let simd_len = len & !15;
    let sign = _mm_set1_epi8(i8::MIN);
    let threshold = _mm_set1_epi8(level.wrapping_sub(1) as i8);
    let threshold = _mm_xor_si128(threshold, sign);
    let mut x = 0usize;
    while x < simd_len {
        let value = unsafe { _mm_loadu_si128(src.as_ptr().add(x) as *const __m128i) };
        let value = _mm_xor_si128(value, sign);
        let mask = _mm_cmpgt_epi8(value, threshold);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, mask) };
        x += 16;
    }
    while x < len {
        dst[x] = 0u8.wrapping_sub((src[x] >= level) as u8);
        x += 1;
    }
}

#[target_feature(enable = "avx2")]
unsafe fn threshold_luma_native_row_avx2(level: u8, src: &[u8], dst: &mut [u8]) {
    let len = src.len().min(dst.len());
    let simd_len = len & !31;
    let sign = _mm256_set1_epi8(i8::MIN);
    let threshold = _mm256_set1_epi8(level.wrapping_sub(1) as i8);
    let threshold = _mm256_xor_si256(threshold, sign);
    let mut x = 0usize;
    while x < simd_len {
        let value = unsafe { _mm256_loadu_si256(src.as_ptr().add(x) as *const __m256i) };
        let value = _mm256_xor_si256(value, sign);
        let mask = _mm256_cmpgt_epi8(value, threshold);
        unsafe { _mm256_storeu_si256(dst.as_mut_ptr().add(x) as *mut __m256i, mask) };
        x += 32;
    }
    while x < len {
        dst[x] = 0u8.wrapping_sub((src[x] >= level) as u8);
        x += 1;
    }
}

#[target_feature(enable = "sse2")]
unsafe fn binary_u8_row_sse2<const MODE: u8>(lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> usize {
    let len = lhs.len().min(rhs.len()).min(dst.len());
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let lhs_v = unsafe { _mm_loadu_si128(lhs.as_ptr().add(x) as *const __m128i) };
        let rhs_v = unsafe { _mm_loadu_si128(rhs.as_ptr().add(x) as *const __m128i) };
        let out = match MODE {
            0 => {
                let hi = _mm_max_epu8(lhs_v, rhs_v);
                let lo = _mm_min_epu8(lhs_v, rhs_v);
                _mm_subs_epu8(hi, lo)
            }
            1 => _mm_adds_epu8(lhs_v, rhs_v),
            2 => _mm_subs_epu8(lhs_v, rhs_v),
            3 => _mm_min_epu8(lhs_v, rhs_v),
            4 => _mm_max_epu8(lhs_v, rhs_v),
            _ => unreachable!(),
        };
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, out) };
        x += 16;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn clamp_u8_row_sse2(low: u8, high: u8, src: &[u8], dst: &mut [u8]) -> usize {
    let len = src.len().min(dst.len());
    let simd_len = len & !15;
    let low_v = _mm_set1_epi8(low as i8);
    let high_v = _mm_set1_epi8(high as i8);
    let mut x = 0usize;
    while x < simd_len {
        let src_v = unsafe { _mm_loadu_si128(src.as_ptr().add(x) as *const __m128i) };
        let out = _mm_min_epu8(_mm_max_epu8(src_v, low_v), high_v);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, out) };
        x += 16;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn range_mask_u8_row_sse2(
    min_value: u8,
    max_value: u8,
    src: &[u8],
    dst: &mut [u8],
) -> usize {
    let len = src.len().min(dst.len());
    let simd_len = len & !15;
    let sign = _mm_set1_epi8(i8::MIN);
    let min_threshold = _mm_xor_si128(_mm_set1_epi8(min_value.wrapping_sub(1) as i8), sign);
    let max_threshold = _mm_xor_si128(_mm_set1_epi8(max_value as i8), sign);
    let ones = _mm_cmpeq_epi8(_mm_setzero_si128(), _mm_setzero_si128());
    let mut x = 0usize;
    while x < simd_len {
        let value = unsafe { _mm_loadu_si128(src.as_ptr().add(x) as *const __m128i) };
        let value = _mm_xor_si128(value, sign);
        let lower = if min_value == 0 {
            ones
        } else {
            _mm_cmpgt_epi8(value, min_threshold)
        };
        let upper = _mm_andnot_si128(_mm_cmpgt_epi8(value, max_threshold), ones);
        let mask = _mm_and_si128(lower, upper);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, mask) };
        x += 16;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn equal_mask_u8_row_sse2(value: u8, src: &[u8], dst: &mut [u8]) -> usize {
    let len = src.len().min(dst.len());
    let simd_len = len & !15;
    let target = _mm_set1_epi8(value as i8);
    let mut x = 0usize;
    while x < simd_len {
        let values = unsafe { _mm_loadu_si128(src.as_ptr().add(x) as *const __m128i) };
        let mask = _mm_cmpeq_epi8(values, target);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, mask) };
        x += 16;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn greater_than_mask_u8_row_sse2(threshold: u8, src: &[u8], dst: &mut [u8]) -> usize {
    let len = src.len().min(dst.len());
    let simd_len = len & !15;
    let sign = _mm_set1_epi8(i8::MIN);
    let threshold = _mm_xor_si128(_mm_set1_epi8(threshold as i8), sign);
    let mut x = 0usize;
    while x < simd_len {
        let value = unsafe { _mm_loadu_si128(src.as_ptr().add(x) as *const __m128i) };
        let value = _mm_xor_si128(value, sign);
        let mask = _mm_cmpgt_epi8(value, threshold);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, mask) };
        x += 16;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn threshold_luma_strided2_row_sse2(level: u8, width: usize, src: &[u8], dst: &mut [u8]) {
    let len = width.min(dst.len()).min(src.len() / 2);
    let simd_len = len & !15;
    let byte_mask = _mm_set1_epi16(0x00ff);
    let sign = _mm_set1_epi8(i8::MIN);
    let threshold = _mm_xor_si128(_mm_set1_epi8(level.wrapping_sub(1) as i8), sign);
    let mut x = 0usize;
    while x < simd_len {
        let byte = x * 2;
        let src0 = unsafe { _mm_loadu_si128(src.as_ptr().add(byte) as *const __m128i) };
        let src1 = unsafe { _mm_loadu_si128(src.as_ptr().add(byte + 16) as *const __m128i) };
        let values = _mm_packus_epi16(
            _mm_and_si128(src0, byte_mask),
            _mm_and_si128(src1, byte_mask),
        );
        let mask = _mm_cmpgt_epi8(_mm_xor_si128(values, sign), threshold);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, mask) };
        x += 16;
    }
    while x < len {
        dst[x] = 0u8.wrapping_sub((src[x * 2] >= level) as u8);
        x += 1;
    }
}

#[target_feature(enable = "avx2")]
unsafe fn threshold_luma_strided2_row_avx2(level: u8, width: usize, src: &[u8], dst: &mut [u8]) {
    let len = width.min(dst.len()).min(src.len() / 2);
    let simd_len = len & !31;
    let byte_mask = _mm256_set1_epi16(0x00ff);
    let sign = _mm256_set1_epi8(i8::MIN);
    let threshold = _mm256_xor_si256(_mm256_set1_epi8(level.wrapping_sub(1) as i8), sign);
    let mut x = 0usize;
    while x < simd_len {
        let byte = x * 2;
        let src0 = unsafe { _mm256_loadu_si256(src.as_ptr().add(byte) as *const __m256i) };
        let src1 = unsafe { _mm256_loadu_si256(src.as_ptr().add(byte + 32) as *const __m256i) };
        let values = _mm256_packus_epi16(
            _mm256_and_si256(src0, byte_mask),
            _mm256_and_si256(src1, byte_mask),
        );
        let values = _mm256_permute4x64_epi64::<0xd8>(values);
        let mask = _mm256_cmpgt_epi8(_mm256_xor_si256(values, sign), threshold);
        unsafe { _mm256_storeu_si256(dst.as_mut_ptr().add(x) as *mut __m256i, mask) };
        x += 32;
    }
    while x < len {
        dst[x] = 0u8.wrapping_sub((src[x * 2] >= level) as u8);
        x += 1;
    }
}

#[target_feature(enable = "sse2")]
unsafe fn luma_strided2_row_sse2(width: usize, src: &[u8], dst: &mut [u8]) {
    let len = width.min(dst.len()).min(src.len() / 2);
    let simd_len = len & !7;
    let keep_luma = _mm_set1_epi16(0x00ff);
    let zero = _mm_setzero_si128();
    let mut x = 0usize;
    while x < simd_len {
        let value = unsafe { _mm_loadu_si128(src.as_ptr().add(x * 2) as *const __m128i) };
        let luma = _mm_packus_epi16(_mm_and_si128(value, keep_luma), zero);
        unsafe { _mm_storel_epi64(dst.as_mut_ptr().add(x) as *mut __m128i, luma) };
        x += 8;
    }
    while x < len {
        dst[x] = src[x * 2];
        x += 1;
    }
}

#[target_feature(enable = "sse2")]
unsafe fn difference_luma_native_mask_row_sse2(
    mode: LumaDifferenceMode,
    threshold: u8,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    let len = prev.len().min(current.len()).min(dst.len());
    let simd_len = len & !15;
    let sign = _mm_set1_epi8(i8::MIN);
    let threshold_vector = _mm_xor_si128(_mm_set1_epi8(threshold as i8), sign);
    let mut x = 0usize;
    while x < simd_len {
        let prev = unsafe { _mm_loadu_si128(prev.as_ptr().add(x) as *const __m128i) };
        let current = unsafe { _mm_loadu_si128(current.as_ptr().add(x) as *const __m128i) };
        let delta = match mode {
            LumaDifferenceMode::Absolute => {
                _mm_or_si128(_mm_subs_epu8(current, prev), _mm_subs_epu8(prev, current))
            }
            LumaDifferenceMode::CurrentBrighter => _mm_subs_epu8(current, prev),
            LumaDifferenceMode::CurrentDarker => _mm_subs_epu8(prev, current),
        };
        let delta = _mm_xor_si128(delta, sign);
        let mask = _mm_cmpgt_epi8(delta, threshold_vector);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, mask) };
        x += 16;
    }
    while x < len {
        let delta = match mode {
            LumaDifferenceMode::Absolute => current[x].abs_diff(prev[x]),
            LumaDifferenceMode::CurrentBrighter => current[x].saturating_sub(prev[x]),
            LumaDifferenceMode::CurrentDarker => prev[x].saturating_sub(current[x]),
        };
        dst[x] = 0u8.wrapping_sub((delta > threshold) as u8);
        x += 1;
    }
}

#[target_feature(enable = "sse2")]
unsafe fn grayscale_arithmetic_native_row_sse2(
    mode: GrayscaleArithmeticMode,
    threshold: Option<u8>,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) {
    let len = lhs.len().min(rhs.len()).min(dst.len());
    let simd_len = len & !15;
    let sign = _mm_set1_epi8(i8::MIN);
    let threshold_vector = threshold
        .map(|threshold| _mm_xor_si128(_mm_set1_epi8(threshold.wrapping_sub(1) as i8), sign));
    let mut x = 0usize;
    while x < simd_len {
        let lhs_values = unsafe { _mm_loadu_si128(lhs.as_ptr().add(x) as *const __m128i) };
        let rhs_values = unsafe { _mm_loadu_si128(rhs.as_ptr().add(x) as *const __m128i) };
        let values = match mode {
            GrayscaleArithmeticMode::AbsDiff => {
                let hi = _mm_max_epu8(lhs_values, rhs_values);
                let lo = _mm_min_epu8(lhs_values, rhs_values);
                _mm_subs_epu8(hi, lo)
            }
            GrayscaleArithmeticMode::SaturatingAdd => _mm_adds_epu8(lhs_values, rhs_values),
            GrayscaleArithmeticMode::SaturatingSubtract => _mm_subs_epu8(lhs_values, rhs_values),
            GrayscaleArithmeticMode::Min => _mm_min_epu8(lhs_values, rhs_values),
            GrayscaleArithmeticMode::Max => _mm_max_epu8(lhs_values, rhs_values),
        };
        let out = match threshold_vector {
            Some(threshold) => _mm_cmpgt_epi8(_mm_xor_si128(values, sign), threshold),
            None => values,
        };
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, out) };
        x += 16;
    }
    while x < len {
        let value = match mode {
            GrayscaleArithmeticMode::AbsDiff => lhs[x].abs_diff(rhs[x]),
            GrayscaleArithmeticMode::SaturatingAdd => lhs[x].saturating_add(rhs[x]),
            GrayscaleArithmeticMode::SaturatingSubtract => lhs[x].saturating_sub(rhs[x]),
            GrayscaleArithmeticMode::Min => lhs[x].min(rhs[x]),
            GrayscaleArithmeticMode::Max => lhs[x].max(rhs[x]),
        };
        dst[x] = match threshold {
            Some(threshold) => 0u8.wrapping_sub((value >= threshold) as u8),
            None => value,
        };
        x += 1;
    }
}

#[target_feature(enable = "sse2")]
unsafe fn grayscale_arithmetic_strided2_row_sse2(
    mode: GrayscaleArithmeticMode,
    threshold: Option<u8>,
    width: usize,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(dst.len()).min(lhs.len() / 2).min(rhs.len() / 2);
    let simd_len = len & !15;
    let byte_mask = _mm_set1_epi16(0x00ff);
    let sign = _mm_set1_epi8(i8::MIN);
    let threshold_vector = threshold
        .map(|threshold| _mm_xor_si128(_mm_set1_epi8(threshold.wrapping_sub(1) as i8), sign));
    let mut x = 0usize;
    while x < simd_len {
        let byte = x * 2;
        let lhs0 = unsafe { _mm_loadu_si128(lhs.as_ptr().add(byte) as *const __m128i) };
        let lhs1 = unsafe { _mm_loadu_si128(lhs.as_ptr().add(byte + 16) as *const __m128i) };
        let rhs0 = unsafe { _mm_loadu_si128(rhs.as_ptr().add(byte) as *const __m128i) };
        let rhs1 = unsafe { _mm_loadu_si128(rhs.as_ptr().add(byte + 16) as *const __m128i) };
        let lhs_values = _mm_packus_epi16(
            _mm_and_si128(lhs0, byte_mask),
            _mm_and_si128(lhs1, byte_mask),
        );
        let rhs_values = _mm_packus_epi16(
            _mm_and_si128(rhs0, byte_mask),
            _mm_and_si128(rhs1, byte_mask),
        );
        let values = grayscale_arithmetic_vector(mode, lhs_values, rhs_values);
        let out = match threshold_vector {
            Some(threshold) => _mm_cmpgt_epi8(_mm_xor_si128(values, sign), threshold),
            None => values,
        };
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, out) };
        x += 16;
    }
    while x < len {
        let value = match mode {
            GrayscaleArithmeticMode::AbsDiff => lhs[x * 2].abs_diff(rhs[x * 2]),
            GrayscaleArithmeticMode::SaturatingAdd => lhs[x * 2].saturating_add(rhs[x * 2]),
            GrayscaleArithmeticMode::SaturatingSubtract => lhs[x * 2].saturating_sub(rhs[x * 2]),
            GrayscaleArithmeticMode::Min => lhs[x * 2].min(rhs[x * 2]),
            GrayscaleArithmeticMode::Max => lhs[x * 2].max(rhs[x * 2]),
        };
        dst[x] = match threshold {
            Some(threshold) => 0u8.wrapping_sub((value >= threshold) as u8),
            None => value,
        };
        x += 1;
    }
}

#[target_feature(enable = "sse2")]
fn grayscale_arithmetic_vector(
    mode: GrayscaleArithmeticMode,
    lhs_values: __m128i,
    rhs_values: __m128i,
) -> __m128i {
    match mode {
        GrayscaleArithmeticMode::AbsDiff => _mm_or_si128(
            _mm_subs_epu8(lhs_values, rhs_values),
            _mm_subs_epu8(rhs_values, lhs_values),
        ),
        GrayscaleArithmeticMode::SaturatingAdd => _mm_adds_epu8(lhs_values, rhs_values),
        GrayscaleArithmeticMode::SaturatingSubtract => _mm_subs_epu8(lhs_values, rhs_values),
        GrayscaleArithmeticMode::Min => _mm_min_epu8(lhs_values, rhs_values),
        GrayscaleArithmeticMode::Max => _mm_max_epu8(lhs_values, rhs_values),
    }
}

#[target_feature(enable = "ssse3")]
#[allow(clippy::too_many_arguments)]
unsafe fn packed_luma_difference_mask_row_bpp3_bpp3_ssse3<
    const PREV_R: i8,
    const PREV_G: i8,
    const PREV_B: i8,
    const CURRENT_R: i8,
    const CURRENT_G: i8,
    const CURRENT_B: i8,
>(
    width: usize,
    mode: LumaDifferenceMode,
    threshold: u8,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    let len = width
        .min(dst.len())
        .min(prev.len() / 3)
        .min(current.len() / 3);
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let prev_base = x * 3;
        let current_base = x * 3;
        let pa = unsafe { _mm_loadu_si128(prev.as_ptr().add(prev_base) as *const __m128i) };
        let pb = unsafe { _mm_loadu_si128(prev.as_ptr().add(prev_base + 16) as *const __m128i) };
        let pc = unsafe { _mm_loadu_si128(prev.as_ptr().add(prev_base + 32) as *const __m128i) };
        let ca = unsafe { _mm_loadu_si128(current.as_ptr().add(current_base) as *const __m128i) };
        let cb =
            unsafe { _mm_loadu_si128(current.as_ptr().add(current_base + 16) as *const __m128i) };
        let cc =
            unsafe { _mm_loadu_si128(current.as_ptr().add(current_base + 32) as *const __m128i) };
        let prev_luma = luma_16_u8(
            gather_bpp3_channel::<PREV_R>(pa, pb, pc),
            gather_bpp3_channel::<PREV_G>(pa, pb, pc),
            gather_bpp3_channel::<PREV_B>(pa, pb, pc),
        );
        let current_luma = luma_16_u8(
            gather_bpp3_channel::<CURRENT_R>(ca, cb, cc),
            gather_bpp3_channel::<CURRENT_G>(ca, cb, cc),
            gather_bpp3_channel::<CURRENT_B>(ca, cb, cc),
        );
        let mask = difference_luma_mask_vector(mode, threshold, prev_luma, current_luma);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, mask) };
        x += 16;
    }
    packed_luma_difference_mask_row_tail::<
        3,
        PREV_R,
        PREV_G,
        PREV_B,
        3,
        CURRENT_R,
        CURRENT_G,
        CURRENT_B,
    >(x, len, mode, threshold, prev, current, dst);
}

#[target_feature(enable = "ssse3")]
#[allow(clippy::too_many_arguments)]
unsafe fn packed_luma_difference_mask_row_bpp3_bpp4_ssse3<
    const PREV_R: i8,
    const PREV_G: i8,
    const PREV_B: i8,
    const CURRENT_R: i8,
    const CURRENT_G: i8,
    const CURRENT_B: i8,
>(
    width: usize,
    mode: LumaDifferenceMode,
    threshold: u8,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    let len = width
        .min(dst.len())
        .min(prev.len() / 3)
        .min(current.len() / 4);
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let prev_base = x * 3;
        let current_base = x * 4;
        let pa = unsafe { _mm_loadu_si128(prev.as_ptr().add(prev_base) as *const __m128i) };
        let pb = unsafe { _mm_loadu_si128(prev.as_ptr().add(prev_base + 16) as *const __m128i) };
        let pc = unsafe { _mm_loadu_si128(prev.as_ptr().add(prev_base + 32) as *const __m128i) };
        let ca = unsafe { _mm_loadu_si128(current.as_ptr().add(current_base) as *const __m128i) };
        let cb =
            unsafe { _mm_loadu_si128(current.as_ptr().add(current_base + 16) as *const __m128i) };
        let cc =
            unsafe { _mm_loadu_si128(current.as_ptr().add(current_base + 32) as *const __m128i) };
        let cd =
            unsafe { _mm_loadu_si128(current.as_ptr().add(current_base + 48) as *const __m128i) };
        let prev_luma = luma_16_u8(
            gather_bpp3_channel::<PREV_R>(pa, pb, pc),
            gather_bpp3_channel::<PREV_G>(pa, pb, pc),
            gather_bpp3_channel::<PREV_B>(pa, pb, pc),
        );
        let current_luma = luma_16_u8(
            gather_bpp4_channel::<CURRENT_R>(ca, cb, cc, cd),
            gather_bpp4_channel::<CURRENT_G>(ca, cb, cc, cd),
            gather_bpp4_channel::<CURRENT_B>(ca, cb, cc, cd),
        );
        let mask = difference_luma_mask_vector(mode, threshold, prev_luma, current_luma);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, mask) };
        x += 16;
    }
    packed_luma_difference_mask_row_tail::<
        3,
        PREV_R,
        PREV_G,
        PREV_B,
        4,
        CURRENT_R,
        CURRENT_G,
        CURRENT_B,
    >(x, len, mode, threshold, prev, current, dst);
}

#[target_feature(enable = "ssse3")]
#[allow(clippy::too_many_arguments)]
unsafe fn packed_luma_difference_mask_row_bpp4_bpp3_ssse3<
    const PREV_R: i8,
    const PREV_G: i8,
    const PREV_B: i8,
    const CURRENT_R: i8,
    const CURRENT_G: i8,
    const CURRENT_B: i8,
>(
    width: usize,
    mode: LumaDifferenceMode,
    threshold: u8,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    let len = width
        .min(dst.len())
        .min(prev.len() / 4)
        .min(current.len() / 3);
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let prev_base = x * 4;
        let current_base = x * 3;
        let pa = unsafe { _mm_loadu_si128(prev.as_ptr().add(prev_base) as *const __m128i) };
        let pb = unsafe { _mm_loadu_si128(prev.as_ptr().add(prev_base + 16) as *const __m128i) };
        let pc = unsafe { _mm_loadu_si128(prev.as_ptr().add(prev_base + 32) as *const __m128i) };
        let pd = unsafe { _mm_loadu_si128(prev.as_ptr().add(prev_base + 48) as *const __m128i) };
        let ca = unsafe { _mm_loadu_si128(current.as_ptr().add(current_base) as *const __m128i) };
        let cb =
            unsafe { _mm_loadu_si128(current.as_ptr().add(current_base + 16) as *const __m128i) };
        let cc =
            unsafe { _mm_loadu_si128(current.as_ptr().add(current_base + 32) as *const __m128i) };
        let prev_luma = luma_16_u8(
            gather_bpp4_channel::<PREV_R>(pa, pb, pc, pd),
            gather_bpp4_channel::<PREV_G>(pa, pb, pc, pd),
            gather_bpp4_channel::<PREV_B>(pa, pb, pc, pd),
        );
        let current_luma = luma_16_u8(
            gather_bpp3_channel::<CURRENT_R>(ca, cb, cc),
            gather_bpp3_channel::<CURRENT_G>(ca, cb, cc),
            gather_bpp3_channel::<CURRENT_B>(ca, cb, cc),
        );
        let mask = difference_luma_mask_vector(mode, threshold, prev_luma, current_luma);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, mask) };
        x += 16;
    }
    packed_luma_difference_mask_row_tail::<
        4,
        PREV_R,
        PREV_G,
        PREV_B,
        3,
        CURRENT_R,
        CURRENT_G,
        CURRENT_B,
    >(x, len, mode, threshold, prev, current, dst);
}

#[target_feature(enable = "ssse3")]
#[allow(clippy::too_many_arguments)]
unsafe fn packed_luma_difference_mask_row_bpp4_bpp4_ssse3<
    const PREV_R: i8,
    const PREV_G: i8,
    const PREV_B: i8,
    const CURRENT_R: i8,
    const CURRENT_G: i8,
    const CURRENT_B: i8,
>(
    width: usize,
    mode: LumaDifferenceMode,
    threshold: u8,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    let len = width
        .min(dst.len())
        .min(prev.len() / 4)
        .min(current.len() / 4);
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let prev_base = x * 4;
        let current_base = x * 4;
        let pa = unsafe { _mm_loadu_si128(prev.as_ptr().add(prev_base) as *const __m128i) };
        let pb = unsafe { _mm_loadu_si128(prev.as_ptr().add(prev_base + 16) as *const __m128i) };
        let pc = unsafe { _mm_loadu_si128(prev.as_ptr().add(prev_base + 32) as *const __m128i) };
        let pd = unsafe { _mm_loadu_si128(prev.as_ptr().add(prev_base + 48) as *const __m128i) };
        let ca = unsafe { _mm_loadu_si128(current.as_ptr().add(current_base) as *const __m128i) };
        let cb =
            unsafe { _mm_loadu_si128(current.as_ptr().add(current_base + 16) as *const __m128i) };
        let cc =
            unsafe { _mm_loadu_si128(current.as_ptr().add(current_base + 32) as *const __m128i) };
        let cd =
            unsafe { _mm_loadu_si128(current.as_ptr().add(current_base + 48) as *const __m128i) };
        let prev_luma = luma_16_u8(
            gather_bpp4_channel::<PREV_R>(pa, pb, pc, pd),
            gather_bpp4_channel::<PREV_G>(pa, pb, pc, pd),
            gather_bpp4_channel::<PREV_B>(pa, pb, pc, pd),
        );
        let current_luma = luma_16_u8(
            gather_bpp4_channel::<CURRENT_R>(ca, cb, cc, cd),
            gather_bpp4_channel::<CURRENT_G>(ca, cb, cc, cd),
            gather_bpp4_channel::<CURRENT_B>(ca, cb, cc, cd),
        );
        let mask = difference_luma_mask_vector(mode, threshold, prev_luma, current_luma);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, mask) };
        x += 16;
    }
    packed_luma_difference_mask_row_tail::<
        4,
        PREV_R,
        PREV_G,
        PREV_B,
        4,
        CURRENT_R,
        CURRENT_G,
        CURRENT_B,
    >(x, len, mode, threshold, prev, current, dst);
}

#[target_feature(enable = "avx2")]
#[allow(clippy::too_many_arguments)]
unsafe fn packed_luma_difference_mask_row_bpp4_bpp4_avx2<
    const PREV_R: i8,
    const PREV_G: i8,
    const PREV_B: i8,
    const CURRENT_R: i8,
    const CURRENT_G: i8,
    const CURRENT_B: i8,
>(
    width: usize,
    mode: LumaDifferenceMode,
    threshold: u8,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    let len = width
        .min(dst.len())
        .min(prev.len() / 4)
        .min(current.len() / 4);
    let simd_len = len & !7;
    let zero = _mm256_setzero_si256();
    let mut x = 0usize;
    while x < simd_len {
        let base = x * 4;
        let prev_pixels = unsafe { _mm256_loadu_si256(prev.as_ptr().add(base) as *const __m256i) };
        let current_pixels =
            unsafe { _mm256_loadu_si256(current.as_ptr().add(base) as *const __m256i) };
        let prev_luma = _mm256_srli_epi16::<8>(luma_sum_8_packed4_u16::<PREV_R, PREV_G, PREV_B>(
            prev_pixels,
        ));
        let current_luma =
            _mm256_srli_epi16::<8>(luma_sum_8_packed4_u16::<CURRENT_R, CURRENT_G, CURRENT_B>(
                current_pixels,
            ));
        let prev_luma = _mm256_packus_epi16(prev_luma, zero);
        let current_luma = _mm256_packus_epi16(current_luma, zero);
        let prev_luma = _mm256_castsi256_si128(_mm256_permute4x64_epi64::<0xd8>(prev_luma));
        let current_luma = _mm256_castsi256_si128(_mm256_permute4x64_epi64::<0xd8>(current_luma));
        let mask = difference_luma_mask_vector(mode, threshold, prev_luma, current_luma);
        unsafe { _mm_storel_epi64(dst.as_mut_ptr().add(x) as *mut __m128i, mask) };
        x += 8;
    }
    packed_luma_difference_mask_row_tail::<
        4,
        PREV_R,
        PREV_G,
        PREV_B,
        4,
        CURRENT_R,
        CURRENT_G,
        CURRENT_B,
    >(x, len, mode, threshold, prev, current, dst);
}

#[target_feature(enable = "ssse3")]
#[inline]
fn difference_luma_mask_vector(
    mode: LumaDifferenceMode,
    threshold: u8,
    prev: __m128i,
    current: __m128i,
) -> __m128i {
    let delta = match mode {
        LumaDifferenceMode::Absolute => {
            _mm_or_si128(_mm_subs_epu8(current, prev), _mm_subs_epu8(prev, current))
        }
        LumaDifferenceMode::CurrentBrighter => _mm_subs_epu8(current, prev),
        LumaDifferenceMode::CurrentDarker => _mm_subs_epu8(prev, current),
    };
    let sign = _mm_set1_epi8(i8::MIN);
    _mm_cmpgt_epi8(
        _mm_xor_si128(delta, sign),
        _mm_xor_si128(_mm_set1_epi8(threshold as i8), sign),
    )
}

#[inline]
#[allow(clippy::too_many_arguments)]
fn packed_luma_difference_mask_row_tail<
    const PREV_BPP: usize,
    const PREV_R: i8,
    const PREV_G: i8,
    const PREV_B: i8,
    const CURRENT_BPP: usize,
    const CURRENT_R: i8,
    const CURRENT_G: i8,
    const CURRENT_B: i8,
>(
    mut x: usize,
    len: usize,
    mode: LumaDifferenceMode,
    threshold: u8,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    while x < len {
        let prev_base = x * PREV_BPP;
        let current_base = x * CURRENT_BPP;
        let prev_luma = scalar_packed_luma::<PREV_R, PREV_G, PREV_B>(prev, prev_base);
        let current_luma =
            scalar_packed_luma::<CURRENT_R, CURRENT_G, CURRENT_B>(current, current_base);
        let delta = match mode {
            LumaDifferenceMode::Absolute => current_luma.abs_diff(prev_luma),
            LumaDifferenceMode::CurrentBrighter => current_luma.saturating_sub(prev_luma),
            LumaDifferenceMode::CurrentDarker => prev_luma.saturating_sub(current_luma),
        };
        dst[x] = 0u8.wrapping_sub((delta > threshold) as u8);
        x += 1;
    }
}

#[target_feature(enable = "sse2")]
unsafe fn combine_binary_mask_row_sse2(
    mode: BinaryMaskCombineMode,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) {
    let len = lhs.len().min(rhs.len()).min(dst.len());
    let simd_len = len & !15;
    let zero = _mm_setzero_si128();
    let ones = _mm_cmpeq_epi8(zero, zero);
    let mut x = 0usize;
    while x < simd_len {
        let lhs = unsafe { _mm_loadu_si128(lhs.as_ptr().add(x) as *const __m128i) };
        let rhs = unsafe { _mm_loadu_si128(rhs.as_ptr().add(x) as *const __m128i) };
        let lhs_on = _mm_andnot_si128(_mm_cmpeq_epi8(lhs, zero), ones);
        let rhs_on = _mm_andnot_si128(_mm_cmpeq_epi8(rhs, zero), ones);
        let out = match mode {
            BinaryMaskCombineMode::And => _mm_and_si128(lhs_on, rhs_on),
            BinaryMaskCombineMode::Or => _mm_or_si128(lhs_on, rhs_on),
            BinaryMaskCombineMode::Xor => _mm_xor_si128(lhs_on, rhs_on),
            BinaryMaskCombineMode::Subtract => _mm_andnot_si128(rhs_on, lhs_on),
            BinaryMaskCombineMode::Replace => lhs_on,
        };
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, out) };
        x += 16;
    }
    while x < len {
        let lhs_on = lhs[x] != 0;
        let rhs_on = rhs[x] != 0;
        let on = match mode {
            BinaryMaskCombineMode::And => lhs_on && rhs_on,
            BinaryMaskCombineMode::Or => lhs_on || rhs_on,
            BinaryMaskCombineMode::Xor => lhs_on ^ rhs_on,
            BinaryMaskCombineMode::Subtract => lhs_on && !rhs_on,
            BinaryMaskCombineMode::Replace => lhs_on,
        };
        dst[x] = 0u8.wrapping_sub(on as u8);
        x += 1;
    }
}

#[target_feature(enable = "sse2")]
unsafe fn invert_mask_row_sse2(row: &mut [u8]) {
    let simd_len = row.len() & !15;
    let ones = _mm_cmpeq_epi8(_mm_setzero_si128(), _mm_setzero_si128());
    let mut x = 0usize;
    while x < simd_len {
        let value = unsafe { _mm_loadu_si128(row.as_ptr().add(x) as *const __m128i) };
        let inverted = _mm_xor_si128(value, ones);
        unsafe { _mm_storeu_si128(row.as_mut_ptr().add(x) as *mut __m128i, inverted) };
        x += 16;
    }
    while x < row.len() {
        row[x] = 255u8.saturating_sub(row[x]);
        x += 1;
    }
}

#[target_feature(enable = "sse2")]
unsafe fn binary_morphology_3x3_inner_row_sse2(
    mode: BinaryMorphology3x3Mode,
    prev: &[u8],
    curr: &[u8],
    next: &[u8],
    dst: &mut [u8],
) {
    let len = prev.len().min(curr.len()).min(next.len()).min(dst.len());
    if len < 3 {
        return;
    }
    let mut x = 1usize;
    while x + 16 < len {
        let p0 = unsafe { _mm_loadu_si128(prev.as_ptr().add(x - 1) as *const __m128i) };
        let p1 = unsafe { _mm_loadu_si128(prev.as_ptr().add(x) as *const __m128i) };
        let p2 = unsafe { _mm_loadu_si128(prev.as_ptr().add(x + 1) as *const __m128i) };
        let c0 = unsafe { _mm_loadu_si128(curr.as_ptr().add(x - 1) as *const __m128i) };
        let c1 = unsafe { _mm_loadu_si128(curr.as_ptr().add(x) as *const __m128i) };
        let c2 = unsafe { _mm_loadu_si128(curr.as_ptr().add(x + 1) as *const __m128i) };
        let n0 = unsafe { _mm_loadu_si128(next.as_ptr().add(x - 1) as *const __m128i) };
        let n1 = unsafe { _mm_loadu_si128(next.as_ptr().add(x) as *const __m128i) };
        let n2 = unsafe { _mm_loadu_si128(next.as_ptr().add(x + 1) as *const __m128i) };

        let dilated = nonzero_mask_sse2(_mm_or_si128(
            _mm_or_si128(_mm_or_si128(p0, p1), _mm_or_si128(p2, c0)),
            _mm_or_si128(_mm_or_si128(_mm_or_si128(c1, c2), _mm_or_si128(n0, n1)), n2),
        ));
        let out = match mode {
            BinaryMorphology3x3Mode::Dilate => dilated,
            BinaryMorphology3x3Mode::Erode => {
                erode_3x3_masks_sse2(p0, p1, p2, c0, c1, c2, n0, n1, n2)
            }
            BinaryMorphology3x3Mode::Gradient => {
                let eroded = erode_3x3_masks_sse2(p0, p1, p2, c0, c1, c2, n0, n1, n2);
                _mm_andnot_si128(eroded, dilated)
            }
        };
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, out) };
        x += 16;
    }
    while x < len - 1 {
        let dilated = prev[x - 1] != 0
            || prev[x] != 0
            || prev[x + 1] != 0
            || curr[x - 1] != 0
            || curr[x] != 0
            || curr[x + 1] != 0
            || next[x - 1] != 0
            || next[x] != 0
            || next[x + 1] != 0;
        let eroded = prev[x - 1] != 0
            && prev[x] != 0
            && prev[x + 1] != 0
            && curr[x - 1] != 0
            && curr[x] != 0
            && curr[x + 1] != 0
            && next[x - 1] != 0
            && next[x] != 0
            && next[x + 1] != 0;
        dst[x] = match mode {
            BinaryMorphology3x3Mode::Dilate => 0u8.wrapping_sub(dilated as u8),
            BinaryMorphology3x3Mode::Erode => 0u8.wrapping_sub(eroded as u8),
            BinaryMorphology3x3Mode::Gradient => 0u8.wrapping_sub((dilated && !eroded) as u8),
        };
        x += 1;
    }
}

#[target_feature(enable = "sse2")]
#[inline]
fn nonzero_mask_sse2(value: __m128i) -> __m128i {
    _mm_andnot_si128(
        _mm_cmpeq_epi8(value, _mm_setzero_si128()),
        _mm_set1_epi8(-1),
    )
}

#[target_feature(enable = "sse2")]
#[inline]
#[allow(clippy::too_many_arguments)]
fn erode_3x3_masks_sse2(
    p0: __m128i,
    p1: __m128i,
    p2: __m128i,
    c0: __m128i,
    c1: __m128i,
    c2: __m128i,
    n0: __m128i,
    n1: __m128i,
    n2: __m128i,
) -> __m128i {
    let top = _mm_and_si128(
        nonzero_mask_sse2(p0),
        _mm_and_si128(nonzero_mask_sse2(p1), nonzero_mask_sse2(p2)),
    );
    let mid = _mm_and_si128(
        nonzero_mask_sse2(c0),
        _mm_and_si128(nonzero_mask_sse2(c1), nonzero_mask_sse2(c2)),
    );
    let bot = _mm_and_si128(
        nonzero_mask_sse2(n0),
        _mm_and_si128(nonzero_mask_sse2(n1), nonzero_mask_sse2(n2)),
    );
    _mm_and_si128(top, _mm_and_si128(mid, bot))
}

#[target_feature(enable = "ssse3")]
unsafe fn packed_luma_row_bpp3_ssse3<const R: i8, const G: i8, const B: i8>(
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(dst.len()).min(src.len() / 3);
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let base = x * 3;
        let a = unsafe { _mm_loadu_si128(src.as_ptr().add(base) as *const __m128i) };
        let b = unsafe { _mm_loadu_si128(src.as_ptr().add(base + 16) as *const __m128i) };
        let c = unsafe { _mm_loadu_si128(src.as_ptr().add(base + 32) as *const __m128i) };

        let r = gather_bpp3_channel::<R>(a, b, c);
        let g = gather_bpp3_channel::<G>(a, b, c);
        let b = gather_bpp3_channel::<B>(a, b, c);
        let y = luma_16_u8(r, g, b);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, y) };
        x += 16;
    }
    while x < len {
        let base = x * 3;
        dst[x] = scalar_packed_luma::<R, G, B>(src, base);
        x += 1;
    }
}

#[target_feature(enable = "ssse3")]
unsafe fn threshold_packed_luma_row_bpp3_ssse3<const R: i8, const G: i8, const B: i8>(
    level: u8,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(dst.len()).min(src.len() / 3);
    let simd_len = len & !15;
    let threshold = threshold_sum_ge_vector(level);
    let sign = _mm_set1_epi16(i16::MIN);
    let mut x = 0usize;
    while x < simd_len {
        let base = x * 3;
        let a = unsafe { _mm_loadu_si128(src.as_ptr().add(base) as *const __m128i) };
        let b = unsafe { _mm_loadu_si128(src.as_ptr().add(base + 16) as *const __m128i) };
        let c = unsafe { _mm_loadu_si128(src.as_ptr().add(base + 32) as *const __m128i) };
        let r = gather_bpp3_channel::<R>(a, b, c);
        let g = gather_bpp3_channel::<G>(a, b, c);
        let b = gather_bpp3_channel::<B>(a, b, c);
        let (lo, hi) = luma_sum_16_u16(r, g, b);
        let lo = _mm_cmpgt_epi16(_mm_xor_si128(lo, sign), threshold);
        let hi = _mm_cmpgt_epi16(_mm_xor_si128(hi, sign), threshold);
        unsafe {
            _mm_storeu_si128(
                dst.as_mut_ptr().add(x) as *mut __m128i,
                _mm_packs_epi16(lo, hi),
            )
        };
        x += 16;
    }
    while x < len {
        let base = x * 3;
        let sum = scalar_packed_luma_sum::<R, G, B>(src, base);
        dst[x] = 0u8.wrapping_sub((sum >= (u16::from(level) << 8)) as u8);
        x += 1;
    }
}

#[target_feature(enable = "ssse3")]
unsafe fn packed_luma_row_bpp4_ssse3<const R: i8, const G: i8, const B: i8>(
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(dst.len()).min(src.len() / 4);
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let base = x * 4;
        let a = unsafe { _mm_loadu_si128(src.as_ptr().add(base) as *const __m128i) };
        let b = unsafe { _mm_loadu_si128(src.as_ptr().add(base + 16) as *const __m128i) };
        let c = unsafe { _mm_loadu_si128(src.as_ptr().add(base + 32) as *const __m128i) };
        let d = unsafe { _mm_loadu_si128(src.as_ptr().add(base + 48) as *const __m128i) };

        let r = gather_bpp4_channel::<R>(a, b, c, d);
        let g = gather_bpp4_channel::<G>(a, b, c, d);
        let b = gather_bpp4_channel::<B>(a, b, c, d);
        let y = luma_16_u8(r, g, b);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, y) };
        x += 16;
    }
    while x < len {
        let base = x * 4;
        dst[x] = scalar_packed_luma::<R, G, B>(src, base);
        x += 1;
    }
}

#[target_feature(enable = "avx2")]
unsafe fn packed_luma_row_bpp4_avx2<const R: i8, const G: i8, const B: i8>(
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(dst.len()).min(src.len() / 4);
    let simd_len = len & !7;
    let mut x = 0usize;
    while x < simd_len {
        let base = x * 4;
        let pixels = unsafe { _mm256_loadu_si256(src.as_ptr().add(base) as *const __m256i) };
        let sums = luma_sum_8_packed4_u16::<R, G, B>(pixels);
        let values = _mm256_srli_epi16::<8>(sums);
        let packed = _mm256_packus_epi16(values, _mm256_setzero_si256());
        let packed = _mm256_permute4x64_epi64::<0xd8>(packed);
        unsafe {
            _mm_storel_epi64(
                dst.as_mut_ptr().add(x) as *mut __m128i,
                _mm256_castsi256_si128(packed),
            )
        };
        x += 8;
    }
    while x < len {
        let base = x * 4;
        dst[x] = scalar_packed_luma::<R, G, B>(src, base);
        x += 1;
    }
}

#[target_feature(enable = "ssse3")]
unsafe fn threshold_packed_luma_row_bpp4_ssse3<const R: i8, const G: i8, const B: i8>(
    level: u8,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(dst.len()).min(src.len() / 4);
    let simd_len = len & !3;
    let threshold = threshold_sum_ge_vector(level);
    let sign = _mm_set1_epi16(i16::MIN);
    let mut x = 0usize;
    while x < simd_len {
        let base = x * 4;
        let pixels = unsafe { _mm_loadu_si128(src.as_ptr().add(base) as *const __m128i) };
        let sums = luma_sum_4_packed4_u16::<R, G, B>(pixels);
        let mask = _mm_cmpgt_epi16(_mm_xor_si128(sums, sign), threshold);
        let packed = _mm_packs_epi16(mask, _mm_setzero_si128());
        let bits = _mm_cvtsi128_si32(packed);
        unsafe { (dst.as_mut_ptr().add(x) as *mut i32).write_unaligned(bits) };
        x += 4;
    }
    while x < len {
        let base = x * 4;
        let sum = scalar_packed_luma_sum::<R, G, B>(src, base);
        dst[x] = 0u8.wrapping_sub((sum >= (u16::from(level) << 8)) as u8);
        x += 1;
    }
}

#[target_feature(enable = "avx2")]
unsafe fn threshold_packed_luma_row_bpp4_avx2<const R: i8, const G: i8, const B: i8>(
    level: u8,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(dst.len()).min(src.len() / 4);
    let simd_len = len & !7;
    let threshold = threshold_sum_ge_vector256(level);
    let sign = _mm256_set1_epi16(i16::MIN);
    let mut x = 0usize;
    while x < simd_len {
        let base = x * 4;
        let pixels = unsafe { _mm256_loadu_si256(src.as_ptr().add(base) as *const __m256i) };
        let sums = luma_sum_8_packed4_u16::<R, G, B>(pixels);
        let mask = _mm256_cmpgt_epi16(_mm256_xor_si256(sums, sign), threshold);
        let packed = _mm256_packs_epi16(mask, _mm256_setzero_si256());
        let packed = _mm256_permute4x64_epi64::<0xd8>(packed);
        unsafe {
            _mm_storel_epi64(
                dst.as_mut_ptr().add(x) as *mut __m128i,
                _mm256_castsi256_si128(packed),
            )
        };
        x += 8;
    }
    while x < len {
        let base = x * 4;
        let sum = scalar_packed_luma_sum::<R, G, B>(src, base);
        dst[x] = 0u8.wrapping_sub((sum >= (u16::from(level) << 8)) as u8);
        x += 1;
    }
}

#[target_feature(enable = "avx2")]
#[inline]
fn luma_sum_8_packed4_u16<const R: i8, const G: i8, const B: i8>(pixels: __m256i) -> __m256i {
    let (weights0, weights1) = if R == 0 && G == 1 && B == 2 {
        (
            _mm256_setr_epi8(
                38, 75, 14, 0, 38, 75, 14, 0, 38, 75, 14, 0, 38, 75, 14, 0, 38, 75, 14, 0, 38, 75,
                14, 0, 38, 75, 14, 0, 38, 75, 14, 0,
            ),
            _mm256_setr_epi8(
                39, 75, 15, 0, 39, 75, 15, 0, 39, 75, 15, 0, 39, 75, 15, 0, 39, 75, 15, 0, 39, 75,
                15, 0, 39, 75, 15, 0, 39, 75, 15, 0,
            ),
        )
    } else {
        (
            _mm256_setr_epi8(
                14, 75, 38, 0, 14, 75, 38, 0, 14, 75, 38, 0, 14, 75, 38, 0, 14, 75, 38, 0, 14, 75,
                38, 0, 14, 75, 38, 0, 14, 75, 38, 0,
            ),
            _mm256_setr_epi8(
                15, 75, 39, 0, 15, 75, 39, 0, 15, 75, 39, 0, 15, 75, 39, 0, 15, 75, 39, 0, 15, 75,
                39, 0, 15, 75, 39, 0, 15, 75, 39, 0,
            ),
        )
    };
    let partial = _mm256_add_epi16(
        _mm256_maddubs_epi16(pixels, weights0),
        _mm256_maddubs_epi16(pixels, weights1),
    );
    let sums = _mm256_hadd_epi16(partial, _mm256_setzero_si256());
    _mm256_permute4x64_epi64::<0xd8>(sums)
}

#[target_feature(enable = "ssse3")]
#[inline]
fn luma_sum_4_packed4_u16<const R: i8, const G: i8, const B: i8>(pixels: __m128i) -> __m128i {
    let (weights0, weights1) = if R == 0 && G == 1 && B == 2 {
        (
            _mm_setr_epi8(38, 75, 14, 0, 38, 75, 14, 0, 38, 75, 14, 0, 38, 75, 14, 0),
            _mm_setr_epi8(39, 75, 15, 0, 39, 75, 15, 0, 39, 75, 15, 0, 39, 75, 15, 0),
        )
    } else {
        (
            _mm_setr_epi8(14, 75, 38, 0, 14, 75, 38, 0, 14, 75, 38, 0, 14, 75, 38, 0),
            _mm_setr_epi8(15, 75, 39, 0, 15, 75, 39, 0, 15, 75, 39, 0, 15, 75, 39, 0),
        )
    };
    let partial = _mm_add_epi16(
        _mm_maddubs_epi16(pixels, weights0),
        _mm_maddubs_epi16(pixels, weights1),
    );
    _mm_hadd_epi16(partial, _mm_setzero_si128())
}

#[target_feature(enable = "ssse3")]
#[inline]
fn threshold_sum_ge_vector(level: u8) -> __m128i {
    let sign = _mm_set1_epi16(i16::MIN);
    let cutoff = (u16::from(level) << 8).wrapping_sub(1);
    _mm_xor_si128(_mm_set1_epi16(cutoff as i16), sign)
}

#[target_feature(enable = "avx2")]
#[inline]
fn threshold_sum_ge_vector256(level: u8) -> __m256i {
    let sign = _mm256_set1_epi16(i16::MIN);
    let cutoff = (u16::from(level) << 8).wrapping_sub(1);
    _mm256_xor_si256(_mm256_set1_epi16(cutoff as i16), sign)
}

#[target_feature(enable = "ssse3")]
fn gather_bpp4_channel<const C: i8>(a: __m128i, b: __m128i, c: __m128i, d: __m128i) -> __m128i {
    let mask = _mm_setr_epi8(
        C,
        C + 4,
        C + 8,
        C + 12,
        -128,
        -128,
        -128,
        -128,
        -128,
        -128,
        -128,
        -128,
        -128,
        -128,
        -128,
        -128,
    );
    let a = _mm_cvtsi128_si32(_mm_shuffle_epi8(a, mask));
    let b = _mm_cvtsi128_si32(_mm_shuffle_epi8(b, mask));
    let c = _mm_cvtsi128_si32(_mm_shuffle_epi8(c, mask));
    let d = _mm_cvtsi128_si32(_mm_shuffle_epi8(d, mask));
    _mm_or_si128(
        _mm_or_si128(
            _mm_cvtsi32_si128(a),
            _mm_slli_si128::<4>(_mm_cvtsi32_si128(b)),
        ),
        _mm_or_si128(
            _mm_slli_si128::<8>(_mm_cvtsi32_si128(c)),
            _mm_slli_si128::<12>(_mm_cvtsi32_si128(d)),
        ),
    )
}

#[target_feature(enable = "ssse3")]
fn gather_bpp3_channel<const C: i8>(a: __m128i, b: __m128i, c: __m128i) -> __m128i {
    match C {
        0 => gather_bpp3_channel_masks::<6, 11>(
            a,
            b,
            c,
            _mm_setr_epi8(
                0, 3, 6, 9, 12, 15, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128,
            ),
            _mm_setr_epi8(
                2, 5, 8, 11, 14, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128,
            ),
            _mm_setr_epi8(
                1, 4, 7, 10, 13, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128,
            ),
        ),
        1 => gather_bpp3_channel_masks::<5, 11>(
            a,
            b,
            c,
            _mm_setr_epi8(
                1, 4, 7, 10, 13, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128,
            ),
            _mm_setr_epi8(
                0, 3, 6, 9, 12, 15, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128,
            ),
            _mm_setr_epi8(
                2, 5, 8, 11, 14, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128,
            ),
        ),
        _ => gather_bpp3_channel_masks::<5, 10>(
            a,
            b,
            c,
            _mm_setr_epi8(
                2, 5, 8, 11, 14, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128,
            ),
            _mm_setr_epi8(
                1, 4, 7, 10, 13, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128,
            ),
            _mm_setr_epi8(
                0, 3, 6, 9, 12, 15, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128,
            ),
        ),
    }
}

#[target_feature(enable = "ssse3")]
fn gather_bpp3_channel_masks<const SHIFT_B: i32, const SHIFT_C: i32>(
    a: __m128i,
    b: __m128i,
    c: __m128i,
    mask_a: __m128i,
    mask_b: __m128i,
    mask_c: __m128i,
) -> __m128i {
    _mm_or_si128(
        _mm_or_si128(
            _mm_shuffle_epi8(a, mask_a),
            _mm_slli_si128::<SHIFT_B>(_mm_shuffle_epi8(b, mask_b)),
        ),
        _mm_slli_si128::<SHIFT_C>(_mm_shuffle_epi8(c, mask_c)),
    )
}

#[target_feature(enable = "ssse3")]
fn luma_sum_16_u16(r: __m128i, g: __m128i, b: __m128i) -> (__m128i, __m128i) {
    let zero = _mm_setzero_si128();
    let wb = _mm_set1_epi16(29);
    let rg_weights0 = _mm_setr_epi8(
        38, 75, 38, 75, 38, 75, 38, 75, 38, 75, 38, 75, 38, 75, 38, 75,
    );
    let rg_weights1 = _mm_setr_epi8(
        39, 75, 39, 75, 39, 75, 39, 75, 39, 75, 39, 75, 39, 75, 39, 75,
    );

    let rg_lo = _mm_unpacklo_epi8(r, g);
    let rg_hi = _mm_unpackhi_epi8(r, g);
    let b_lo = _mm_unpacklo_epi8(b, zero);
    let b_hi = _mm_unpackhi_epi8(b, zero);

    let lo = _mm_add_epi16(
        _mm_add_epi16(
            _mm_maddubs_epi16(rg_lo, rg_weights0),
            _mm_maddubs_epi16(rg_lo, rg_weights1),
        ),
        _mm_mullo_epi16(b_lo, wb),
    );
    let hi = _mm_add_epi16(
        _mm_add_epi16(
            _mm_maddubs_epi16(rg_hi, rg_weights0),
            _mm_maddubs_epi16(rg_hi, rg_weights1),
        ),
        _mm_mullo_epi16(b_hi, wb),
    );
    (lo, hi)
}

#[target_feature(enable = "ssse3")]
fn luma_16_u8(r: __m128i, g: __m128i, b: __m128i) -> __m128i {
    let (lo, hi) = luma_sum_16_u16(r, g, b);
    let lo = _mm_srli_epi16::<8>(lo);
    let hi = _mm_srli_epi16::<8>(hi);
    _mm_packus_epi16(lo, hi)
}
