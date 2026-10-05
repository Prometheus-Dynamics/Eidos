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
fn scalar_packed_luma_rounded<const R: i8, const G: i8, const B: i8>(
    src: &[u8],
    base: usize,
) -> u8 {
    super::packed_luma_rgb_rounded(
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
use core::arch::x86::{
    __m128i, __m256i, _mm_add_epi16, _mm_add_epi32, _mm_add_epi64, _mm_adds_epu8, _mm_and_si128,
    _mm_andnot_si128, _mm_cmpeq_epi8, _mm_cmpgt_epi8, _mm_cmpgt_epi16, _mm_cvtepu8_epi32,
    _mm_cvtsi32_si128, _mm_cvtsi128_si32, _mm_hadd_epi16, _mm_loadl_epi64, _mm_loadu_si128,
    _mm_maddubs_epi16, _mm_max_epu8, _mm_min_epu8, _mm_movemask_epi8, _mm_mulhi_epu16,
    _mm_mullo_epi16, _mm_mullo_epi32, _mm_or_si128, _mm_packs_epi16, _mm_packs_epi32,
    _mm_packus_epi16, _mm_sad_epu8, _mm_set1_epi8, _mm_set1_epi16, _mm_set1_epi32, _mm_setr_epi8,
    _mm_setzero_si128, _mm_shuffle_epi8, _mm_slli_epi32, _mm_slli_si128, _mm_srai_epi32,
    _mm_srli_epi16, _mm_srli_si128, _mm_storel_epi64, _mm_storeu_si128, _mm_sub_epi16,
    _mm_sub_epi32, _mm_subs_epu8, _mm_unpackhi_epi8, _mm_unpackhi_epi16, _mm_unpacklo_epi8,
    _mm_unpacklo_epi16, _mm_xor_si128, _mm256_abs_epi16, _mm256_add_epi16, _mm256_and_si256,
    _mm256_castsi256_si128, _mm256_cmpgt_epi8, _mm256_cmpgt_epi16, _mm256_cvtepu8_epi16,
    _mm256_hadd_epi16, _mm256_loadu_si256, _mm256_maddubs_epi16, _mm256_mulhi_epu16,
    _mm256_mullo_epi16, _mm256_packs_epi16, _mm256_packus_epi16, _mm256_permute4x64_epi64,
    _mm256_set1_epi8, _mm256_set1_epi16, _mm256_setr_epi8, _mm256_setzero_si256, _mm256_srli_epi16,
    _mm256_storeu_si256, _mm256_sub_epi16, _mm256_xor_si256,
};
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::{
    __m128i, __m256i, _mm_add_epi16, _mm_add_epi32, _mm_add_epi64, _mm_adds_epu8, _mm_and_si128,
    _mm_andnot_si128, _mm_cmpeq_epi8, _mm_cmpgt_epi8, _mm_cmpgt_epi16, _mm_cvtepu8_epi32,
    _mm_cvtsi32_si128, _mm_cvtsi128_si32, _mm_hadd_epi16, _mm_loadl_epi64, _mm_loadu_si128,
    _mm_maddubs_epi16, _mm_max_epu8, _mm_min_epu8, _mm_movemask_epi8, _mm_mulhi_epu16,
    _mm_mullo_epi16, _mm_mullo_epi32, _mm_or_si128, _mm_packs_epi16, _mm_packs_epi32,
    _mm_packus_epi16, _mm_sad_epu8, _mm_set1_epi8, _mm_set1_epi16, _mm_set1_epi32, _mm_setr_epi8,
    _mm_setzero_si128, _mm_shuffle_epi8, _mm_slli_epi32, _mm_slli_si128, _mm_srai_epi32,
    _mm_srli_epi16, _mm_srli_si128, _mm_storel_epi64, _mm_storeu_si128, _mm_sub_epi16,
    _mm_sub_epi32, _mm_subs_epu8, _mm_unpackhi_epi8, _mm_unpackhi_epi16, _mm_unpacklo_epi8,
    _mm_unpacklo_epi16, _mm_xor_si128, _mm256_abs_epi16, _mm256_add_epi16, _mm256_and_si256,
    _mm256_castsi256_si128, _mm256_cmpgt_epi8, _mm256_cmpgt_epi16, _mm256_cvtepu8_epi16,
    _mm256_hadd_epi16, _mm256_loadu_si256, _mm256_maddubs_epi16, _mm256_mulhi_epu16,
    _mm256_mullo_epi16, _mm256_packs_epi16, _mm256_packus_epi16, _mm256_permute4x64_epi64,
    _mm256_set1_epi8, _mm256_set1_epi16, _mm256_setr_epi8, _mm256_setzero_si256, _mm256_srli_epi16,
    _mm256_storeu_si256, _mm256_sub_epi16, _mm256_xor_si256,
};

include!("x86_impl/luma_fill_threshold.rs");
include!("x86_impl/color_downscale_highlight.rs");
include!("x86_impl/ssse3_downscale_highlight.rs");
include!("x86_impl/luma_difference.rs");
include!("x86_impl/luma_difference_mask.rs");
