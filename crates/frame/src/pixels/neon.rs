#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

use super::{
    BinaryMaskCombineMode, BinaryMorphology3x3Mode, Gradient3x3MagnitudeMode,
    GrayscaleArithmeticMode, LumaDifferenceMode,
};
use crate::PackedChannels;
use eidos_core::Rgba8;
use std::arch::aarch64::{
    int16x8_t, uint8x16_t, uint8x16x4_t, uint16x8_t, vabdq_u8, vabsq_s16, vaddlvq_u8, vaddq_s16,
    vaddq_u16, vaddvq_u8, vandq_u8, vbicq_u8, vbslq_u8, vceqq_u8, vcgeq_u8, vcgeq_u16, vcgtq_u8,
    vcleq_u8, vcombine_u8, vcombine_u16, vdup_n_u8, vdupq_n_u8, vdupq_n_u16, vdupq_n_u32, veorq_u8,
    vget_high_u8, vget_high_u16, vget_low_u8, vget_low_u16, vld1_u8, vld1q_u8, vld3q_u8, vld4q_u8,
    vmaxq_u8, vmaxq_u16, vmaxvq_u8, vminq_u8, vminvq_u8, vmlal_u8, vmovl_u8, vmovl_u16, vmull_u8,
    vmulq_n_s16, vmulq_n_u32, vorrq_u8, vpaddlq_u8, vqaddq_u8, vqmovn_u16, vqsubq_u8,
    vreinterpretq_s16_u16, vreinterpretq_u8_u32, vreinterpretq_u16_s16, vshrn_n_u16, vshrn_n_u32,
    vshrq_n_u8, vshrq_n_u16, vst1_u8, vst1q_u8, vst1q_u16, vst1q_u32, vst4q_u8, vsubq_s16,
    vuzp1q_u8,
};

pub(super) fn packed_luma_row(
    channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> bool {
    unsafe {
        match channels {
            PackedChannels::Rgb => packed_luma_row_bpp3_neon::<0, 1, 2>(width, src, dst),
            PackedChannels::Bgr => packed_luma_row_bpp3_neon::<2, 1, 0>(width, src, dst),
            PackedChannels::Rgba => packed_luma_row_bpp4_neon::<0, 1, 2>(width, src, dst),
            PackedChannels::Bgra => packed_luma_row_bpp4_neon::<2, 1, 0>(width, src, dst),
        }
    }
    true
}

pub(super) fn fill_packed4_row(width: usize, row: &mut [u8], pattern: [u8; 4]) -> usize {
    unsafe { fill_packed4_row_neon(width, row, pattern) }
}

pub(super) fn fill_u8_row(width: usize, row: &mut [u8], value: u8) -> usize {
    unsafe { fill_u8_row_neon(width, row, value) }
}

pub(super) fn sparse_apply_mask_row(src: &[u8], dst: &mut [u8], value: u8) -> Option<u32> {
    Some(unsafe { sparse_apply_mask_row_neon(src, dst, value) })
}

pub(super) fn threshold_luma_native_row(level: u8, src: &[u8], dst: &mut [u8]) -> bool {
    unsafe { threshold_luma_native_row_neon(level, src, dst) };
    true
}

pub(super) fn threshold_packed_luma_row(
    channels: PackedChannels,
    level: u8,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> bool {
    unsafe {
        match channels {
            PackedChannels::Rgb => {
                threshold_packed_luma_row_bpp3_neon::<0, 1, 2>(level, width, src, dst)
            }
            PackedChannels::Bgr => {
                threshold_packed_luma_row_bpp3_neon::<2, 1, 0>(level, width, src, dst)
            }
            PackedChannels::Rgba => {
                threshold_packed_luma_row_bpp4_neon::<0, 1, 2>(level, width, src, dst)
            }
            PackedChannels::Bgra => {
                threshold_packed_luma_row_bpp4_neon::<2, 1, 0>(level, width, src, dst)
            }
        }
    }
    true
}

pub(super) fn threshold_luma_strided_row(
    level: u8,
    stride: usize,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> bool {
    if stride != 2 {
        return false;
    }
    unsafe { threshold_luma_strided2_row_neon(level, width, src, dst) };
    true
}

pub(super) fn luma_strided_row(stride: usize, width: usize, src: &[u8], dst: &mut [u8]) -> bool {
    if stride != 2 {
        return false;
    }
    unsafe { luma_strided2_row_neon(width, src, dst) };
    true
}

pub(super) fn sum_abs_diff_native_row(prev: &[u8], current: &[u8]) -> Option<u64> {
    Some(unsafe { sum_abs_diff_native_row_neon(prev, current) })
}

pub(super) fn sum_abs_diff_luma_strided_row(
    stride: usize,
    width: usize,
    prev: &[u8],
    current: &[u8],
) -> Option<u64> {
    if stride != 2 {
        return None;
    }
    Some(unsafe { sum_abs_diff_luma_strided2_row_neon(width, prev, current) })
}

pub(super) fn sum_abs_diff_packed_luma_row(
    channels: PackedChannels,
    width: usize,
    prev: &[u8],
    current: &[u8],
) -> Option<u64> {
    Some(unsafe {
        match channels {
            PackedChannels::Rgb => {
                sum_abs_diff_packed_luma_row_bpp3_neon::<0, 1, 2>(width, prev, current)
            }
            PackedChannels::Bgr => {
                sum_abs_diff_packed_luma_row_bpp3_neon::<2, 1, 0>(width, prev, current)
            }
            PackedChannels::Rgba => {
                sum_abs_diff_packed_luma_row_bpp4_neon::<0, 1, 2>(width, prev, current)
            }
            PackedChannels::Bgra => {
                sum_abs_diff_packed_luma_row_bpp4_neon::<2, 1, 0>(width, prev, current)
            }
        }
    })
}

pub(super) fn abs_diff_packed_luma_row(
    channels: PackedChannels,
    width: usize,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) -> bool {
    unsafe {
        match channels {
            PackedChannels::Rgb => {
                abs_diff_packed_luma_row_bpp3_neon::<0, 1, 2>(width, prev, current, dst)
            }
            PackedChannels::Bgr => {
                abs_diff_packed_luma_row_bpp3_neon::<2, 1, 0>(width, prev, current, dst)
            }
            PackedChannels::Rgba => {
                abs_diff_packed_luma_row_bpp4_neon::<0, 1, 2>(width, prev, current, dst)
            }
            PackedChannels::Bgra => {
                abs_diff_packed_luma_row_bpp4_neon::<2, 1, 0>(width, prev, current, dst)
            }
        }
    }
    true
}

pub(super) fn swap_rgb_bgr_packed_row(
    channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> bool {
    match channels {
        PackedChannels::Rgba | PackedChannels::Bgra => {
            unsafe { swap_rgb_bgr_bpp4_neon(width, src, dst) };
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
    match channels {
        PackedChannels::Rgba | PackedChannels::Bgra => {
            unsafe { alpha_premultiply_bpp4_neon(width, row) };
            true
        }
        PackedChannels::Rgb | PackedChannels::Bgr => false,
    }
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
    match channels {
        PackedChannels::Rgba => {
            unsafe { mask_highlight_replace_bpp4_neon::<0, 1, 2>(width, mask, row, r, g, b) };
            true
        }
        PackedChannels::Bgra => {
            unsafe { mask_highlight_replace_bpp4_neon::<2, 1, 0>(width, mask, row, r, g, b) };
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
    match channels {
        PackedChannels::Rgba => {
            unsafe { mask_highlight_average_bpp4_neon::<0, 1, 2>(width, mask, row, r, g, b) };
            true
        }
        PackedChannels::Bgra => {
            unsafe { mask_highlight_average_bpp4_neon::<2, 1, 0>(width, mask, row, r, g, b) };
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
    match channels {
        PackedChannels::Rgba => {
            unsafe { mask_highlight_additive_bpp4_neon::<0, 1, 2>(width, mask, row, r, g, b) };
            true
        }
        PackedChannels::Bgra => {
            unsafe { mask_highlight_additive_bpp4_neon::<2, 1, 0>(width, mask, row, r, g, b) };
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
    match channels {
        PackedChannels::Rgba => {
            unsafe { mask_apply_rgba_replace_bpp4_neon::<0, 1, 2>(width, mask, row, color) };
            true
        }
        PackedChannels::Bgra => {
            unsafe { mask_apply_rgba_replace_bpp4_neon::<2, 1, 0>(width, mask, row, color) };
            true
        }
        PackedChannels::Rgb | PackedChannels::Bgr => false,
    }
}

pub(super) fn rgb_to_ycbcr_packed_row(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> bool {
    match (src_channels, dst_channels) {
        (PackedChannels::Rgba, PackedChannels::Rgba) => unsafe {
            rgb_to_ycbcr_bpp4_neon::<0, 1, 2, 0, 1, 2>(width, src, dst);
            true
        },
        (PackedChannels::Rgba, PackedChannels::Bgra) => unsafe {
            rgb_to_ycbcr_bpp4_neon::<0, 1, 2, 2, 1, 0>(width, src, dst);
            true
        },
        (PackedChannels::Bgra, PackedChannels::Rgba) => unsafe {
            rgb_to_ycbcr_bpp4_neon::<2, 1, 0, 0, 1, 2>(width, src, dst);
            true
        },
        (PackedChannels::Bgra, PackedChannels::Bgra) => unsafe {
            rgb_to_ycbcr_bpp4_neon::<2, 1, 0, 2, 1, 0>(width, src, dst);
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
    match (src_channels, dst_channels) {
        (PackedChannels::Rgba, PackedChannels::Rgba) => unsafe {
            ycbcr_to_rgb_bpp4_neon::<0, 1, 2, 0, 1, 2>(width, src, dst);
            true
        },
        (PackedChannels::Rgba, PackedChannels::Bgra) => unsafe {
            ycbcr_to_rgb_bpp4_neon::<0, 1, 2, 2, 1, 0>(width, src, dst);
            true
        },
        (PackedChannels::Bgra, PackedChannels::Rgba) => unsafe {
            ycbcr_to_rgb_bpp4_neon::<2, 1, 0, 0, 1, 2>(width, src, dst);
            true
        },
        (PackedChannels::Bgra, PackedChannels::Bgra) => unsafe {
            ycbcr_to_rgb_bpp4_neon::<2, 1, 0, 2, 1, 0>(width, src, dst);
            true
        },
        _ => false,
    }
}

pub(super) fn source_over_packed4_row(width: usize, src: &[u8], dst: &mut [u8]) -> bool {
    unsafe { source_over_packed4_row_neon(width, src, dst) };
    true
}

pub(super) fn additive_packed4_row(width: usize, src: &[u8], dst: &mut [u8]) -> bool {
    unsafe { additive_packed4_row_neon(width, src, dst) };
    true
}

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
    unsafe {
        match (prev_channels, current_channels) {
            (PackedChannels::Rgb, PackedChannels::Rgb) => {
                packed_luma_difference_mask_row_neon::<3, 0, 1, 2, 3, 0, 1, 2>(
                    width, mode, threshold, prev, current, dst,
                )
            }
            (PackedChannels::Rgb, PackedChannels::Bgr) => {
                packed_luma_difference_mask_row_neon::<3, 0, 1, 2, 3, 2, 1, 0>(
                    width, mode, threshold, prev, current, dst,
                )
            }
            (PackedChannels::Rgb, PackedChannels::Rgba) => {
                packed_luma_difference_mask_row_neon::<3, 0, 1, 2, 4, 0, 1, 2>(
                    width, mode, threshold, prev, current, dst,
                )
            }
            (PackedChannels::Rgb, PackedChannels::Bgra) => {
                packed_luma_difference_mask_row_neon::<3, 0, 1, 2, 4, 2, 1, 0>(
                    width, mode, threshold, prev, current, dst,
                )
            }
            (PackedChannels::Bgr, PackedChannels::Rgb) => {
                packed_luma_difference_mask_row_neon::<3, 2, 1, 0, 3, 0, 1, 2>(
                    width, mode, threshold, prev, current, dst,
                )
            }
            (PackedChannels::Bgr, PackedChannels::Bgr) => {
                packed_luma_difference_mask_row_neon::<3, 2, 1, 0, 3, 2, 1, 0>(
                    width, mode, threshold, prev, current, dst,
                )
            }
            (PackedChannels::Bgr, PackedChannels::Rgba) => {
                packed_luma_difference_mask_row_neon::<3, 2, 1, 0, 4, 0, 1, 2>(
                    width, mode, threshold, prev, current, dst,
                )
            }
            (PackedChannels::Bgr, PackedChannels::Bgra) => {
                packed_luma_difference_mask_row_neon::<3, 2, 1, 0, 4, 2, 1, 0>(
                    width, mode, threshold, prev, current, dst,
                )
            }
            (PackedChannels::Rgba, PackedChannels::Rgb) => {
                packed_luma_difference_mask_row_neon::<4, 0, 1, 2, 3, 0, 1, 2>(
                    width, mode, threshold, prev, current, dst,
                )
            }
            (PackedChannels::Rgba, PackedChannels::Bgr) => {
                packed_luma_difference_mask_row_neon::<4, 0, 1, 2, 3, 2, 1, 0>(
                    width, mode, threshold, prev, current, dst,
                )
            }
            (PackedChannels::Rgba, PackedChannels::Rgba) => {
                packed_luma_difference_mask_row_neon::<4, 0, 1, 2, 4, 0, 1, 2>(
                    width, mode, threshold, prev, current, dst,
                )
            }
            (PackedChannels::Rgba, PackedChannels::Bgra) => {
                packed_luma_difference_mask_row_neon::<4, 0, 1, 2, 4, 2, 1, 0>(
                    width, mode, threshold, prev, current, dst,
                )
            }
            (PackedChannels::Bgra, PackedChannels::Rgb) => {
                packed_luma_difference_mask_row_neon::<4, 2, 1, 0, 3, 0, 1, 2>(
                    width, mode, threshold, prev, current, dst,
                )
            }
            (PackedChannels::Bgra, PackedChannels::Bgr) => {
                packed_luma_difference_mask_row_neon::<4, 2, 1, 0, 3, 2, 1, 0>(
                    width, mode, threshold, prev, current, dst,
                )
            }
            (PackedChannels::Bgra, PackedChannels::Rgba) => {
                packed_luma_difference_mask_row_neon::<4, 2, 1, 0, 4, 0, 1, 2>(
                    width, mode, threshold, prev, current, dst,
                )
            }
            (PackedChannels::Bgra, PackedChannels::Bgra) => {
                packed_luma_difference_mask_row_neon::<4, 2, 1, 0, 4, 2, 1, 0>(
                    width, mode, threshold, prev, current, dst,
                )
            }
        }
    }
    true
}

pub(super) fn difference_luma_native_mask_row(
    mode: LumaDifferenceMode,
    threshold: u8,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) -> bool {
    unsafe { difference_luma_native_mask_row_neon(mode, threshold, prev, current, dst) };
    true
}

pub(super) fn grayscale_arithmetic_native_row(
    mode: GrayscaleArithmeticMode,
    threshold: Option<u8>,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) -> bool {
    unsafe { grayscale_arithmetic_native_row_neon(mode, threshold, lhs, rhs, dst) };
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
    if stride != 2 {
        return false;
    }
    unsafe { grayscale_arithmetic_strided2_row_neon(mode, threshold, width, lhs, rhs, dst) };
    true
}

pub(super) fn saturating_sub_constant_u8_row(row: &mut [u8], value: u8) -> usize {
    unsafe { saturating_sub_constant_u8_row_neon(row, value) }
}

pub(super) fn masked_saturating_add_else_sub_u8_row(
    mask: &[u8],
    row: &mut [u8],
    add_value: u8,
    sub_value: u8,
) -> usize {
    unsafe { masked_saturating_add_else_sub_u8_row_neon(mask, row, add_value, sub_value) }
}

pub(super) fn abs_diff_u8_row(lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> usize {
    unsafe { binary_u8_row_neon::<0>(lhs, rhs, dst) }
}

pub(super) fn saturating_add_u8_row(lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> usize {
    unsafe { binary_u8_row_neon::<1>(lhs, rhs, dst) }
}

pub(super) fn saturating_sub_u8_row(lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> usize {
    unsafe { binary_u8_row_neon::<2>(lhs, rhs, dst) }
}

pub(super) fn min_u8_row(lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> usize {
    unsafe { binary_u8_row_neon::<3>(lhs, rhs, dst) }
}

pub(super) fn max_u8_row(lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> usize {
    unsafe { binary_u8_row_neon::<4>(lhs, rhs, dst) }
}

pub(super) fn clamp_u8_row(low: u8, high: u8, src: &[u8], dst: &mut [u8]) -> usize {
    unsafe { clamp_u8_row_neon(low, high, src, dst) }
}

pub(super) fn range_mask_u8_row(min_value: u8, max_value: u8, src: &[u8], dst: &mut [u8]) -> usize {
    unsafe { range_mask_u8_row_neon(min_value, max_value, src, dst) }
}

pub(super) fn equal_mask_u8_row(value: u8, src: &[u8], dst: &mut [u8]) -> usize {
    unsafe { equal_mask_u8_row_neon(value, src, dst) }
}

pub(super) fn greater_than_mask_u8_row(threshold: u8, src: &[u8], dst: &mut [u8]) -> usize {
    unsafe { greater_than_mask_u8_row_neon(threshold, src, dst) }
}

pub(super) fn combine_binary_mask_row(
    mode: BinaryMaskCombineMode,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) -> bool {
    unsafe { combine_binary_mask_row_neon(mode, lhs, rhs, dst) };
    true
}

pub(super) fn invert_mask_row(row: &mut [u8]) -> bool {
    unsafe { invert_mask_row_neon(row) };
    true
}

pub(super) fn gate_mask_by_threshold_row(
    mask: &mut [u8],
    gradient: &[u8],
    min_gradient: u8,
) -> usize {
    unsafe { gate_mask_by_threshold_row_neon(mask, gradient, min_gradient) }
}

pub(super) fn binary_morphology_3x3_inner_row(
    mode: BinaryMorphology3x3Mode,
    prev: &[u8],
    curr: &[u8],
    next: &[u8],
    dst: &mut [u8],
) -> bool {
    unsafe { binary_morphology_3x3_inner_row_neon(mode, prev, curr, next, dst) };
    true
}

pub(super) fn horizontal_3tap_luma_row_u16(data: &[u8], out: &mut [u16]) -> bool {
    unsafe { horizontal_3tap_luma_row_u16_neon(data, out) };
    true
}

pub(super) fn horizontal_3tap_luma_row_u32(data: &[u8], out: &mut [u32]) -> bool {
    unsafe { horizontal_3tap_luma_row_u32_neon(data, out) };
    true
}

pub(super) fn downscale_2x2_u8_row(row0: &[u8], row1: &[u8], dst: &mut [u8]) -> bool {
    unsafe { downscale_2x2_u8_row_neon(row0, row1, dst) };
    true
}

pub(super) fn median_3x3_u8_clamp_row(
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    width: usize,
    dst: &mut [u8],
) -> usize {
    unsafe { median_3x3_u8_clamp_row_neon(row0, row1, row2, width, dst) }
}

pub(super) fn gradient_3x3_magnitude_u8_clamp_row(
    mode: Gradient3x3MagnitudeMode,
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    width: usize,
    dst: &mut [u8],
) -> usize {
    unsafe { gradient_3x3_magnitude_u8_clamp_row_neon(mode, row0, row1, row2, width, dst) }
}

pub(super) fn first_nonzero_u8(values: &[u8]) -> Option<usize> {
    unsafe { first_nonzero_u8_neon(values) }
}

pub(super) fn last_nonzero_u8(values: &[u8]) -> Option<usize> {
    unsafe { last_nonzero_u8_neon(values) }
}

pub(super) fn slice_has_nonzero_u8(values: &[u8]) -> bool {
    unsafe { slice_has_nonzero_u8_neon(values) }
}

pub(super) fn slice_has_zero_u8(values: &[u8]) -> bool {
    unsafe { slice_has_zero_u8_neon(values) }
}

#[inline]
unsafe fn load_u8x16(values: &[u8], index: usize) -> uint8x16_t {
    unsafe { vld1q_u8(values.as_ptr().add(index)) }
}

#[inline]
unsafe fn store_u8x16(values: &mut [u8], index: usize, value: uint8x16_t) {
    unsafe { vst1q_u8(values.as_mut_ptr().add(index), value) };
}

#[inline(always)]
unsafe fn scalar_packed_luma<const R: usize, const G: usize, const B: usize>(
    src: &[u8],
    base: usize,
) -> u8 {
    super::packed_luma_rgb(src[base + R], src[base + G], src[base + B])
}

#[inline(always)]
unsafe fn scalar_packed_luma_sum<const R: usize, const G: usize, const B: usize>(
    src: &[u8],
    base: usize,
) -> u16 {
    super::packed_luma_sum(src[base + R], src[base + G], src[base + B])
}

#[inline(always)]
unsafe fn luma_from_channels(r: uint8x16_t, g: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
    let lo = luma_sum_lo(r, g, b);
    let hi = luma_sum_hi(r, g, b);
    vcombine_u8(vshrn_n_u16::<8>(lo), vshrn_n_u16::<8>(hi))
}

#[inline(always)]
unsafe fn luma_sum_lo(r: uint8x16_t, g: uint8x16_t, b: uint8x16_t) -> uint16x8_t {
    let mut sum = vmull_u8(vget_low_u8(r), vdup_n_u8(77));
    sum = vmlal_u8(sum, vget_low_u8(g), vdup_n_u8(150));
    vmlal_u8(sum, vget_low_u8(b), vdup_n_u8(29))
}

#[inline(always)]
unsafe fn luma_sum_hi(r: uint8x16_t, g: uint8x16_t, b: uint8x16_t) -> uint16x8_t {
    let mut sum = vmull_u8(vget_high_u8(r), vdup_n_u8(77));
    sum = vmlal_u8(sum, vget_high_u8(g), vdup_n_u8(150));
    vmlal_u8(sum, vget_high_u8(b), vdup_n_u8(29))
}

#[inline(always)]
unsafe fn select3<const INDEX: usize>(a: uint8x16_t, b: uint8x16_t, c: uint8x16_t) -> uint8x16_t {
    match INDEX {
        0 => a,
        1 => b,
        2 => c,
        _ => unreachable!("packed channel index must be in range"),
    }
}

#[inline(always)]
unsafe fn select4<const INDEX: usize>(
    a: uint8x16_t,
    b: uint8x16_t,
    c: uint8x16_t,
    d: uint8x16_t,
) -> uint8x16_t {
    match INDEX {
        0 => a,
        1 => b,
        2 => c,
        3 => d,
        _ => unreachable!("packed channel index must be in range"),
    }
}

#[inline(always)]
unsafe fn bpp3_channels<const R: usize, const G: usize, const B: usize>(
    src: &[u8],
    base: usize,
) -> (uint8x16_t, uint8x16_t, uint8x16_t) {
    let pixels = vld3q_u8(src.as_ptr().add(base));
    (
        select3::<R>(pixels.0, pixels.1, pixels.2),
        select3::<G>(pixels.0, pixels.1, pixels.2),
        select3::<B>(pixels.0, pixels.1, pixels.2),
    )
}

#[inline(always)]
unsafe fn bpp4_channels<const R: usize, const G: usize, const B: usize>(
    src: &[u8],
    base: usize,
) -> (uint8x16_t, uint8x16_t, uint8x16_t) {
    let pixels = vld4q_u8(src.as_ptr().add(base));
    (
        select4::<R>(pixels.0, pixels.1, pixels.2, pixels.3),
        select4::<G>(pixels.0, pixels.1, pixels.2, pixels.3),
        select4::<B>(pixels.0, pixels.1, pixels.2, pixels.3),
    )
}

unsafe fn packed_luma_row_bpp3_neon<const R: usize, const G: usize, const B: usize>(
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(dst.len()).min(src.len() / 3);
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let (r, g, b) = bpp3_channels::<R, G, B>(src, x * 3);
        store_u8x16(dst, x, luma_from_channels(r, g, b));
        x += 16;
    }
    while x < len {
        dst[x] = scalar_packed_luma::<R, G, B>(src, x * 3);
        x += 1;
    }
}

unsafe fn packed_luma_row_bpp4_neon<const R: usize, const G: usize, const B: usize>(
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(dst.len()).min(src.len() / 4);
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let (r, g, b) = bpp4_channels::<R, G, B>(src, x * 4);
        store_u8x16(dst, x, luma_from_channels(r, g, b));
        x += 16;
    }
    while x < len {
        dst[x] = scalar_packed_luma::<R, G, B>(src, x * 4);
        x += 1;
    }
}

#[inline(always)]
unsafe fn threshold_luma_sums(lo: uint16x8_t, hi: uint16x8_t, threshold: uint16x8_t) -> uint8x16_t {
    let lo = vshrn_n_u16::<8>(vcgeq_u16(lo, threshold));
    let hi = vshrn_n_u16::<8>(vcgeq_u16(hi, threshold));
    vcombine_u8(lo, hi)
}

unsafe fn threshold_packed_luma_row_bpp3_neon<const R: usize, const G: usize, const B: usize>(
    level: u8,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(dst.len()).min(src.len() / 3);
    let simd_len = len & !15;
    let threshold = vdupq_n_u16(u16::from(level) << 8);
    let threshold_sum = u16::from(level) << 8;
    let mut x = 0usize;
    while x < simd_len {
        let (r, g, b) = bpp3_channels::<R, G, B>(src, x * 3);
        let mask = threshold_luma_sums(luma_sum_lo(r, g, b), luma_sum_hi(r, g, b), threshold);
        store_u8x16(dst, x, mask);
        x += 16;
    }
    while x < len {
        let sum = scalar_packed_luma_sum::<R, G, B>(src, x * 3);
        dst[x] = 0u8.wrapping_sub((sum >= threshold_sum) as u8);
        x += 1;
    }
}

unsafe fn threshold_packed_luma_row_bpp4_neon<const R: usize, const G: usize, const B: usize>(
    level: u8,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(dst.len()).min(src.len() / 4);
    let simd_len = len & !15;
    let threshold = vdupq_n_u16(u16::from(level) << 8);
    let threshold_sum = u16::from(level) << 8;
    let mut x = 0usize;
    while x < simd_len {
        let (r, g, b) = bpp4_channels::<R, G, B>(src, x * 4);
        let mask = threshold_luma_sums(luma_sum_lo(r, g, b), luma_sum_hi(r, g, b), threshold);
        store_u8x16(dst, x, mask);
        x += 16;
    }
    while x < len {
        let sum = scalar_packed_luma_sum::<R, G, B>(src, x * 4);
        dst[x] = 0u8.wrapping_sub((sum >= threshold_sum) as u8);
        x += 1;
    }
}

unsafe fn sum_abs_diff_packed_luma_row_bpp3_neon<const R: usize, const G: usize, const B: usize>(
    width: usize,
    prev: &[u8],
    current: &[u8],
) -> u64 {
    let len = width.min(prev.len() / 3).min(current.len() / 3);
    let simd_len = len & !15;
    let mut sum = 0u64;
    let mut x = 0usize;
    while x < simd_len {
        let (prev_r, prev_g, prev_b) = bpp3_channels::<R, G, B>(prev, x * 3);
        let (curr_r, curr_g, curr_b) = bpp3_channels::<R, G, B>(current, x * 3);
        let diff = vabdq_u8(
            luma_from_channels(prev_r, prev_g, prev_b),
            luma_from_channels(curr_r, curr_g, curr_b),
        );
        sum += u64::from(vaddlvq_u8(diff));
        x += 16;
    }
    while x < len {
        let base = x * 3;
        let prev_luma = scalar_packed_luma::<R, G, B>(prev, base);
        let curr_luma = scalar_packed_luma::<R, G, B>(current, base);
        sum += u64::from(curr_luma.abs_diff(prev_luma));
        x += 1;
    }
    sum
}

unsafe fn sum_abs_diff_packed_luma_row_bpp4_neon<const R: usize, const G: usize, const B: usize>(
    width: usize,
    prev: &[u8],
    current: &[u8],
) -> u64 {
    let len = width.min(prev.len() / 4).min(current.len() / 4);
    let simd_len = len & !15;
    let mut sum = 0u64;
    let mut x = 0usize;
    while x < simd_len {
        let (prev_r, prev_g, prev_b) = bpp4_channels::<R, G, B>(prev, x * 4);
        let (curr_r, curr_g, curr_b) = bpp4_channels::<R, G, B>(current, x * 4);
        let diff = vabdq_u8(
            luma_from_channels(prev_r, prev_g, prev_b),
            luma_from_channels(curr_r, curr_g, curr_b),
        );
        sum += u64::from(vaddlvq_u8(diff));
        x += 16;
    }
    while x < len {
        let base = x * 4;
        let prev_luma = scalar_packed_luma::<R, G, B>(prev, base);
        let curr_luma = scalar_packed_luma::<R, G, B>(current, base);
        sum += u64::from(curr_luma.abs_diff(prev_luma));
        x += 1;
    }
    sum
}

unsafe fn abs_diff_packed_luma_row_bpp3_neon<const R: usize, const G: usize, const B: usize>(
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
        let (prev_r, prev_g, prev_b) = bpp3_channels::<R, G, B>(prev, x * 3);
        let (curr_r, curr_g, curr_b) = bpp3_channels::<R, G, B>(current, x * 3);
        let diff = vabdq_u8(
            luma_from_channels(prev_r, prev_g, prev_b),
            luma_from_channels(curr_r, curr_g, curr_b),
        );
        store_u8x16(dst, x, diff);
        x += 16;
    }
    while x < len {
        let base = x * 3;
        let prev_luma = scalar_packed_luma::<R, G, B>(prev, base);
        let curr_luma = scalar_packed_luma::<R, G, B>(current, base);
        dst[x] = curr_luma.abs_diff(prev_luma);
        x += 1;
    }
}

unsafe fn abs_diff_packed_luma_row_bpp4_neon<const R: usize, const G: usize, const B: usize>(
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
        let (prev_r, prev_g, prev_b) = bpp4_channels::<R, G, B>(prev, x * 4);
        let (curr_r, curr_g, curr_b) = bpp4_channels::<R, G, B>(current, x * 4);
        let diff = vabdq_u8(
            luma_from_channels(prev_r, prev_g, prev_b),
            luma_from_channels(curr_r, curr_g, curr_b),
        );
        store_u8x16(dst, x, diff);
        x += 16;
    }
    while x < len {
        let base = x * 4;
        let prev_luma = scalar_packed_luma::<R, G, B>(prev, base);
        let curr_luma = scalar_packed_luma::<R, G, B>(current, base);
        dst[x] = curr_luma.abs_diff(prev_luma);
        x += 1;
    }
}

#[inline(always)]
unsafe fn packed_luma_vector<const BPP: usize, const R: usize, const G: usize, const B: usize>(
    src: &[u8],
    base: usize,
) -> uint8x16_t {
    if BPP == 3 {
        let (r, g, b) = bpp3_channels::<R, G, B>(src, base);
        luma_from_channels(r, g, b)
    } else {
        let (r, g, b) = bpp4_channels::<R, G, B>(src, base);
        luma_from_channels(r, g, b)
    }
}

unsafe fn packed_luma_difference_mask_row_neon<
    const PREV_BPP: usize,
    const PREV_R: usize,
    const PREV_G: usize,
    const PREV_B: usize,
    const CURRENT_BPP: usize,
    const CURRENT_R: usize,
    const CURRENT_G: usize,
    const CURRENT_B: usize,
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
        .min(prev.len() / PREV_BPP)
        .min(current.len() / CURRENT_BPP);
    let simd_len = len & !15;
    let threshold_value = threshold;
    let threshold = vdupq_n_u8(threshold_value);
    let mut x = 0usize;
    while x < simd_len {
        let prev_luma = packed_luma_vector::<PREV_BPP, PREV_R, PREV_G, PREV_B>(prev, x * PREV_BPP);
        let current_luma = packed_luma_vector::<CURRENT_BPP, CURRENT_R, CURRENT_G, CURRENT_B>(
            current,
            x * CURRENT_BPP,
        );
        let delta = match mode {
            LumaDifferenceMode::Absolute => vabdq_u8(current_luma, prev_luma),
            LumaDifferenceMode::CurrentBrighter => vqsubq_u8(current_luma, prev_luma),
            LumaDifferenceMode::CurrentDarker => vqsubq_u8(prev_luma, current_luma),
        };
        store_u8x16(dst, x, vcgtq_u8(delta, threshold));
        x += 16;
    }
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
        dst[x] = 0u8.wrapping_sub((delta > threshold_value) as u8);
        x += 1;
    }
}

#[inline(always)]
unsafe fn load_packed4(src: &[u8], pixel: usize) -> uint8x16x4_t {
    vld4q_u8(src.as_ptr().add(pixel * 4))
}

#[inline(always)]
unsafe fn store_packed4(dst: &mut [u8], pixel: usize, values: uint8x16x4_t) {
    vst4q_u8(dst.as_mut_ptr().add(pixel * 4), values);
}

#[inline(always)]
unsafe fn alpha_mul_u8(values: uint8x16_t, alpha: uint8x16_t) -> uint8x16_t {
    let lo = vmull_u8(vget_low_u8(values), vget_low_u8(alpha));
    let hi = vmull_u8(vget_high_u8(values), vget_high_u8(alpha));
    let lo = {
        let rounded = vaddq_u16(lo, vdupq_n_u16(128));
        let adjusted = vaddq_u16(rounded, vshrq_n_u16::<8>(rounded));
        vshrn_n_u16::<8>(adjusted)
    };
    let hi = {
        let rounded = vaddq_u16(hi, vdupq_n_u16(128));
        let adjusted = vaddq_u16(rounded, vshrq_n_u16::<8>(rounded));
        vshrn_n_u16::<8>(adjusted)
    };
    vcombine_u8(lo, hi)
}

#[inline(always)]
unsafe fn alpha_blend_u8(
    src: uint8x16_t,
    alpha: uint8x16_t,
    dst: uint8x16_t,
    inv_alpha: uint8x16_t,
) -> uint8x16_t {
    let lo = {
        let mut sum = vmull_u8(vget_low_u8(src), vget_low_u8(alpha));
        sum = vmlal_u8(sum, vget_low_u8(dst), vget_low_u8(inv_alpha));
        let rounded = vaddq_u16(sum, vdupq_n_u16(128));
        let adjusted = vaddq_u16(rounded, vshrq_n_u16::<8>(rounded));
        vshrn_n_u16::<8>(adjusted)
    };
    let hi = {
        let mut sum = vmull_u8(vget_high_u8(src), vget_high_u8(alpha));
        sum = vmlal_u8(sum, vget_high_u8(dst), vget_high_u8(inv_alpha));
        let rounded = vaddq_u16(sum, vdupq_n_u16(128));
        let adjusted = vaddq_u16(rounded, vshrq_n_u16::<8>(rounded));
        vshrn_n_u16::<8>(adjusted)
    };
    vcombine_u8(lo, hi)
}

#[inline(always)]
unsafe fn average_with_const_u8(values: uint8x16_t, value: u8) -> uint8x16_t {
    let constant = vdupq_n_u8(value);
    vcombine_u8(
        vshrn_n_u16::<1>(vaddq_u16(
            vmovl_u8(vget_low_u8(values)),
            vmovl_u8(vget_low_u8(constant)),
        )),
        vshrn_n_u16::<1>(vaddq_u16(
            vmovl_u8(vget_high_u8(values)),
            vmovl_u8(vget_high_u8(constant)),
        )),
    )
}

unsafe fn swap_rgb_bgr_bpp4_neon(width: usize, src: &[u8], dst: &mut [u8]) {
    let len = width.min(src.len() / 4).min(dst.len() / 4);
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let pixels = load_packed4(src, x);
        store_packed4(dst, x, uint8x16x4_t(pixels.2, pixels.1, pixels.0, pixels.3));
        x += 16;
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

unsafe fn alpha_premultiply_bpp4_neon(width: usize, row: &mut [u8]) {
    let len = width.min(row.len() / 4);
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let pixels = load_packed4(row, x);
        let alpha = pixels.3;
        store_packed4(
            row,
            x,
            uint8x16x4_t(
                alpha_mul_u8(pixels.0, alpha),
                alpha_mul_u8(pixels.1, alpha),
                alpha_mul_u8(pixels.2, alpha),
                alpha,
            ),
        );
        x += 16;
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

#[inline(always)]
unsafe fn replace_channel<const INDEX: usize>(
    pixels: uint8x16x4_t,
    values: uint8x16_t,
) -> uint8x16x4_t {
    match INDEX {
        0 => uint8x16x4_t(values, pixels.1, pixels.2, pixels.3),
        1 => uint8x16x4_t(pixels.0, values, pixels.2, pixels.3),
        2 => uint8x16x4_t(pixels.0, pixels.1, values, pixels.3),
        _ => unreachable!("packed channel index must be in range"),
    }
}

unsafe fn mask_highlight_replace_bpp4_neon<const R: usize, const G: usize, const B: usize>(
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    r: u8,
    g: u8,
    b: u8,
) {
    let len = width.min(mask.len()).min(row.len() / 4);
    let simd_len = len & !15;
    let zero = vdupq_n_u8(0);
    let mut x = 0usize;
    while x < simd_len {
        let active = vcgtq_u8(load_u8x16(mask, x), zero);
        let mut pixels = load_packed4(row, x);
        pixels = replace_channel::<R>(
            pixels,
            vbslq_u8(
                active,
                vdupq_n_u8(r),
                select4::<R>(pixels.0, pixels.1, pixels.2, pixels.3),
            ),
        );
        pixels = replace_channel::<G>(
            pixels,
            vbslq_u8(
                active,
                vdupq_n_u8(g),
                select4::<G>(pixels.0, pixels.1, pixels.2, pixels.3),
            ),
        );
        pixels = replace_channel::<B>(
            pixels,
            vbslq_u8(
                active,
                vdupq_n_u8(b),
                select4::<B>(pixels.0, pixels.1, pixels.2, pixels.3),
            ),
        );
        store_packed4(row, x, pixels);
        x += 16;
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

unsafe fn mask_highlight_average_bpp4_neon<const R: usize, const G: usize, const B: usize>(
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    r: u8,
    g: u8,
    b: u8,
) {
    let len = width.min(mask.len()).min(row.len() / 4);
    let simd_len = len & !15;
    let zero = vdupq_n_u8(0);
    let mut x = 0usize;
    while x < simd_len {
        let active = vcgtq_u8(load_u8x16(mask, x), zero);
        let mut pixels = load_packed4(row, x);
        let rv = average_with_const_u8(select4::<R>(pixels.0, pixels.1, pixels.2, pixels.3), r);
        let gv = average_with_const_u8(select4::<G>(pixels.0, pixels.1, pixels.2, pixels.3), g);
        let bv = average_with_const_u8(select4::<B>(pixels.0, pixels.1, pixels.2, pixels.3), b);
        pixels = replace_channel::<R>(
            pixels,
            vbslq_u8(
                active,
                rv,
                select4::<R>(pixels.0, pixels.1, pixels.2, pixels.3),
            ),
        );
        pixels = replace_channel::<G>(
            pixels,
            vbslq_u8(
                active,
                gv,
                select4::<G>(pixels.0, pixels.1, pixels.2, pixels.3),
            ),
        );
        pixels = replace_channel::<B>(
            pixels,
            vbslq_u8(
                active,
                bv,
                select4::<B>(pixels.0, pixels.1, pixels.2, pixels.3),
            ),
        );
        store_packed4(row, x, pixels);
        x += 16;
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

unsafe fn mask_highlight_additive_bpp4_neon<const R: usize, const G: usize, const B: usize>(
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    r: u8,
    g: u8,
    b: u8,
) {
    let len = width.min(mask.len()).min(row.len() / 4);
    let simd_len = len & !15;
    let zero = vdupq_n_u8(0);
    let mut x = 0usize;
    while x < simd_len {
        let active = vcgtq_u8(load_u8x16(mask, x), zero);
        let mut pixels = load_packed4(row, x);
        let rv = vqaddq_u8(
            select4::<R>(pixels.0, pixels.1, pixels.2, pixels.3),
            vdupq_n_u8(r),
        );
        let gv = vqaddq_u8(
            select4::<G>(pixels.0, pixels.1, pixels.2, pixels.3),
            vdupq_n_u8(g),
        );
        let bv = vqaddq_u8(
            select4::<B>(pixels.0, pixels.1, pixels.2, pixels.3),
            vdupq_n_u8(b),
        );
        pixels = replace_channel::<R>(
            pixels,
            vbslq_u8(
                active,
                rv,
                select4::<R>(pixels.0, pixels.1, pixels.2, pixels.3),
            ),
        );
        pixels = replace_channel::<G>(
            pixels,
            vbslq_u8(
                active,
                gv,
                select4::<G>(pixels.0, pixels.1, pixels.2, pixels.3),
            ),
        );
        pixels = replace_channel::<B>(
            pixels,
            vbslq_u8(
                active,
                bv,
                select4::<B>(pixels.0, pixels.1, pixels.2, pixels.3),
            ),
        );
        store_packed4(row, x, pixels);
        x += 16;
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

unsafe fn mask_apply_rgba_replace_bpp4_neon<const R: usize, const G: usize, const B: usize>(
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    color: Rgba8,
) {
    let len = width.min(mask.len()).min(row.len() / 4);
    let simd_len = len & !15;
    let zero = vdupq_n_u8(0);
    let mut x = 0usize;
    while x < simd_len {
        let active = vcgtq_u8(load_u8x16(mask, x), zero);
        let mut pixels = load_packed4(row, x);
        pixels = replace_channel::<R>(
            pixels,
            vbslq_u8(
                active,
                vdupq_n_u8(color.r),
                select4::<R>(pixels.0, pixels.1, pixels.2, pixels.3),
            ),
        );
        pixels = replace_channel::<G>(
            pixels,
            vbslq_u8(
                active,
                vdupq_n_u8(color.g),
                select4::<G>(pixels.0, pixels.1, pixels.2, pixels.3),
            ),
        );
        pixels = replace_channel::<B>(
            pixels,
            vbslq_u8(
                active,
                vdupq_n_u8(color.b),
                select4::<B>(pixels.0, pixels.1, pixels.2, pixels.3),
            ),
        );
        pixels.3 = vbslq_u8(active, vdupq_n_u8(color.a), pixels.3);
        store_packed4(row, x, pixels);
        x += 16;
    }
    while x < len {
        if mask[x] != 0 {
            let offset = x * 4;
            row[offset + R] = color.r;
            row[offset + G] = color.g;
            row[offset + B] = color.b;
            row[offset + 3] = color.a;
        }
        x += 1;
    }
}

#[inline(always)]
fn bt601_i32_to_u8(value: i32) -> u8 {
    ((value + 32_768) >> 16).clamp(0, 255) as u8
}

unsafe fn rgb_to_ycbcr_bpp4_neon<
    const SR: usize,
    const SG: usize,
    const SB: usize,
    const DY: usize,
    const DCB: usize,
    const DCR: usize,
>(
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(src.len() / 4).min(dst.len() / 4);
    let simd_len = len & !15;
    let mut x = 0usize;
    let mut r = [0u8; 16];
    let mut g = [0u8; 16];
    let mut b = [0u8; 16];
    let mut a = [0u8; 16];
    let mut y = [0u8; 16];
    let mut cb = [0u8; 16];
    let mut cr = [0u8; 16];
    while x < simd_len {
        let pixels = load_packed4(src, x);
        vst1q_u8(
            r.as_mut_ptr(),
            select4::<SR>(pixels.0, pixels.1, pixels.2, pixels.3),
        );
        vst1q_u8(
            g.as_mut_ptr(),
            select4::<SG>(pixels.0, pixels.1, pixels.2, pixels.3),
        );
        vst1q_u8(
            b.as_mut_ptr(),
            select4::<SB>(pixels.0, pixels.1, pixels.2, pixels.3),
        );
        vst1q_u8(a.as_mut_ptr(), pixels.3);
        for lane in 0..16 {
            let rr = i32::from(r[lane]);
            let gg = i32::from(g[lane]);
            let bb = i32::from(b[lane]);
            y[lane] = bt601_i32_to_u8(19_595 * rr + 38_470 * gg + 7_471 * bb);
            cb[lane] = bt601_i32_to_u8(8_388_608 - 11_059 * rr - 21_709 * gg + 32_768 * bb);
            cr[lane] = bt601_i32_to_u8(8_388_608 + 32_768 * rr - 27_439 * gg - 5_329 * bb);
        }
        let mut out = uint8x16x4_t(
            vdupq_n_u8(0),
            vdupq_n_u8(0),
            vdupq_n_u8(0),
            vld1q_u8(a.as_ptr()),
        );
        out = replace_channel::<DY>(out, vld1q_u8(y.as_ptr()));
        out = replace_channel::<DCB>(out, vld1q_u8(cb.as_ptr()));
        out = replace_channel::<DCR>(out, vld1q_u8(cr.as_ptr()));
        store_packed4(dst, x, out);
        x += 16;
    }
    while x < len {
        let offset = x * 4;
        let rr = i32::from(src[offset + SR]);
        let gg = i32::from(src[offset + SG]);
        let bb = i32::from(src[offset + SB]);
        dst[offset + DY] = bt601_i32_to_u8(19_595 * rr + 38_470 * gg + 7_471 * bb);
        dst[offset + DCB] = bt601_i32_to_u8(8_388_608 - 11_059 * rr - 21_709 * gg + 32_768 * bb);
        dst[offset + DCR] = bt601_i32_to_u8(8_388_608 + 32_768 * rr - 27_439 * gg - 5_329 * bb);
        dst[offset + 3] = src[offset + 3];
        x += 1;
    }
}

unsafe fn ycbcr_to_rgb_bpp4_neon<
    const SY: usize,
    const SCB: usize,
    const SCR: usize,
    const DR: usize,
    const DG: usize,
    const DB: usize,
>(
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(src.len() / 4).min(dst.len() / 4);
    let simd_len = len & !15;
    let mut x = 0usize;
    let mut y = [0u8; 16];
    let mut cb = [0u8; 16];
    let mut cr = [0u8; 16];
    let mut a = [0u8; 16];
    let mut r = [0u8; 16];
    let mut g = [0u8; 16];
    let mut b = [0u8; 16];
    while x < simd_len {
        let pixels = load_packed4(src, x);
        vst1q_u8(
            y.as_mut_ptr(),
            select4::<SY>(pixels.0, pixels.1, pixels.2, pixels.3),
        );
        vst1q_u8(
            cb.as_mut_ptr(),
            select4::<SCB>(pixels.0, pixels.1, pixels.2, pixels.3),
        );
        vst1q_u8(
            cr.as_mut_ptr(),
            select4::<SCR>(pixels.0, pixels.1, pixels.2, pixels.3),
        );
        vst1q_u8(a.as_mut_ptr(), pixels.3);
        for lane in 0..16 {
            let yy = i32::from(y[lane]) << 16;
            let cbb = i32::from(cb[lane]) - 128;
            let crr = i32::from(cr[lane]) - 128;
            r[lane] = bt601_i32_to_u8(yy + 91_881 * crr);
            g[lane] = bt601_i32_to_u8(yy - 22_553 * cbb - 46_802 * crr);
            b[lane] = bt601_i32_to_u8(yy + 116_130 * cbb);
        }
        let mut out = uint8x16x4_t(
            vdupq_n_u8(0),
            vdupq_n_u8(0),
            vdupq_n_u8(0),
            vld1q_u8(a.as_ptr()),
        );
        out = replace_channel::<DR>(out, vld1q_u8(r.as_ptr()));
        out = replace_channel::<DG>(out, vld1q_u8(g.as_ptr()));
        out = replace_channel::<DB>(out, vld1q_u8(b.as_ptr()));
        store_packed4(dst, x, out);
        x += 16;
    }
    while x < len {
        let offset = x * 4;
        let yy = i32::from(src[offset + SY]) << 16;
        let cbb = i32::from(src[offset + SCB]) - 128;
        let crr = i32::from(src[offset + SCR]) - 128;
        dst[offset + DR] = bt601_i32_to_u8(yy + 91_881 * crr);
        dst[offset + DG] = bt601_i32_to_u8(yy - 22_553 * cbb - 46_802 * crr);
        dst[offset + DB] = bt601_i32_to_u8(yy + 116_130 * cbb);
        dst[offset + 3] = src[offset + 3];
        x += 1;
    }
}

unsafe fn source_over_packed4_row_neon(width: usize, src: &[u8], dst: &mut [u8]) {
    let len = width.min(src.len() / 4).min(dst.len() / 4);
    let simd_len = len & !15;
    let opaque = vdupq_n_u8(255);
    let mut x = 0usize;
    while x < simd_len {
        let src_pixels = load_packed4(src, x);
        let dst_pixels = load_packed4(dst, x);
        let alpha = src_pixels.3;
        let inv = vqsubq_u8(opaque, alpha);
        store_packed4(
            dst,
            x,
            uint8x16x4_t(
                alpha_blend_u8(src_pixels.0, alpha, dst_pixels.0, inv),
                alpha_blend_u8(src_pixels.1, alpha, dst_pixels.1, inv),
                alpha_blend_u8(src_pixels.2, alpha, dst_pixels.2, inv),
                opaque,
            ),
        );
        x += 16;
    }
    while x < len {
        let offset = x * 4;
        let alpha = u16::from(src[offset + 3]);
        let inv = 255u16.saturating_sub(alpha);
        for channel in 0..3 {
            dst[offset + channel] = (((u16::from(src[offset + channel]) * alpha)
                + (u16::from(dst[offset + channel]) * inv)
                + 127)
                / 255) as u8;
        }
        dst[offset + 3] = 255;
        x += 1;
    }
}

unsafe fn additive_packed4_row_neon(width: usize, src: &[u8], dst: &mut [u8]) {
    let len = width.min(src.len() / 4).min(dst.len() / 4);
    let simd_len = len & !15;
    let opaque = vdupq_n_u8(255);
    let mut x = 0usize;
    while x < simd_len {
        let src_pixels = load_packed4(src, x);
        let dst_pixels = load_packed4(dst, x);
        let alpha = src_pixels.3;
        store_packed4(
            dst,
            x,
            uint8x16x4_t(
                vqaddq_u8(dst_pixels.0, alpha_mul_u8(src_pixels.0, alpha)),
                vqaddq_u8(dst_pixels.1, alpha_mul_u8(src_pixels.1, alpha)),
                vqaddq_u8(dst_pixels.2, alpha_mul_u8(src_pixels.2, alpha)),
                opaque,
            ),
        );
        x += 16;
    }
    while x < len {
        let offset = x * 4;
        let alpha = u16::from(src[offset + 3]);
        for channel in 0..3 {
            let addend = ((u16::from(src[offset + channel]) * alpha + 127) / 255) as u8;
            dst[offset + channel] = dst[offset + channel].saturating_add(addend);
        }
        dst[offset + 3] = 255;
        x += 1;
    }
}

#[inline(always)]
unsafe fn sort_pair_u8(a: &mut uint8x16_t, b: &mut uint8x16_t) {
    let lo = vminq_u8(*a, *b);
    let hi = vmaxq_u8(*a, *b);
    *a = lo;
    *b = hi;
}

unsafe fn median9_vectors(values: &mut [uint8x16_t; 9]) {
    macro_rules! sort_pair {
        ($a:expr, $b:expr) => {{
            let mut a = values[$a];
            let mut b = values[$b];
            sort_pair_u8(&mut a, &mut b);
            values[$a] = a;
            values[$b] = b;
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

unsafe fn median_3x3_u8_clamp_row_neon(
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
            load_u8x16(row0, x - 1),
            load_u8x16(row0, x),
            load_u8x16(row0, x + 1),
            load_u8x16(row1, x - 1),
            load_u8x16(row1, x),
            load_u8x16(row1, x + 1),
            load_u8x16(row2, x - 1),
            load_u8x16(row2, x),
            load_u8x16(row2, x + 1),
        ];
        median9_vectors(&mut values);
        store_u8x16(dst, x, values[4]);
        x += 16;
    }
    x
}

#[inline(always)]
unsafe fn load_u8x8_as_i16(values: &[u8], index: usize) -> int16x8_t {
    vreinterpretq_s16_u16(vmovl_u8(vld1_u8(values.as_ptr().add(index))))
}

#[inline(always)]
unsafe fn abs_i16_to_u16(values: int16x8_t) -> uint16x8_t {
    vreinterpretq_u16_s16(vabsq_s16(values))
}

#[inline(always)]
unsafe fn div3_u16_exact(values: uint16x8_t) -> uint16x8_t {
    let lo = vshrn_n_u32::<16>(vmulq_n_u32(vmovl_u16(vget_low_u16(values)), 21_846));
    let hi = vshrn_n_u32::<16>(vmulq_n_u32(vmovl_u16(vget_high_u16(values)), 21_846));
    vcombine_u16(lo, hi)
}

unsafe fn gradient_3x3_magnitude_u8_clamp_row_neon(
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
    let mut x = 1usize;
    while x + 8 <= len - 1 {
        let tl = load_u8x8_as_i16(row0, x - 1);
        let tc = load_u8x8_as_i16(row0, x);
        let tr = load_u8x8_as_i16(row0, x + 1);
        let ml = load_u8x8_as_i16(row1, x - 1);
        let mr = load_u8x8_as_i16(row1, x + 1);
        let bl = load_u8x8_as_i16(row2, x - 1);
        let bc = load_u8x8_as_i16(row2, x);
        let br = load_u8x8_as_i16(row2, x + 1);
        let (gx, gy) = match mode {
            Gradient3x3MagnitudeMode::Sobel => {
                let right = vaddq_s16(vaddq_s16(tr, br), vaddq_s16(mr, mr));
                let left = vaddq_s16(vaddq_s16(tl, bl), vaddq_s16(ml, ml));
                let bottom = vaddq_s16(vaddq_s16(bl, br), vaddq_s16(bc, bc));
                let top = vaddq_s16(vaddq_s16(tl, tr), vaddq_s16(tc, tc));
                (vsubq_s16(right, left), vsubq_s16(bottom, top))
            }
            Gradient3x3MagnitudeMode::Prewitt => {
                let right = vaddq_s16(vaddq_s16(tr, mr), br);
                let left = vaddq_s16(vaddq_s16(tl, ml), bl);
                let bottom = vaddq_s16(vaddq_s16(bl, bc), br);
                let top = vaddq_s16(vaddq_s16(tl, tc), tr);
                (vsubq_s16(right, left), vsubq_s16(bottom, top))
            }
            Gradient3x3MagnitudeMode::Scharr => {
                let right = vaddq_s16(
                    vaddq_s16(vmulq_n_s16(tr, 3), vmulq_n_s16(br, 3)),
                    vmulq_n_s16(mr, 10),
                );
                let left = vaddq_s16(
                    vaddq_s16(vmulq_n_s16(tl, 3), vmulq_n_s16(bl, 3)),
                    vmulq_n_s16(ml, 10),
                );
                let bottom = vaddq_s16(
                    vaddq_s16(vmulq_n_s16(bl, 3), vmulq_n_s16(br, 3)),
                    vmulq_n_s16(bc, 10),
                );
                let top = vaddq_s16(
                    vaddq_s16(vmulq_n_s16(tl, 3), vmulq_n_s16(tr, 3)),
                    vmulq_n_s16(tc, 10),
                );
                (vsubq_s16(right, left), vsubq_s16(bottom, top))
            }
        };
        let sum = vaddq_u16(abs_i16_to_u16(gx), abs_i16_to_u16(gy));
        let scaled = match mode {
            Gradient3x3MagnitudeMode::Sobel => vshrq_n_u16::<2>(sum),
            Gradient3x3MagnitudeMode::Prewitt => div3_u16_exact(sum),
            Gradient3x3MagnitudeMode::Scharr => vshrq_n_u16::<4>(sum),
        };
        vst1_u8(dst.as_mut_ptr().add(x), qmovn_u16_to_u8(scaled));
        x += 8;
    }
    x
}

#[inline(always)]
unsafe fn qmovn_u16_to_u8(values: uint16x8_t) -> std::arch::aarch64::uint8x8_t {
    vqmovn_u16(vmaxq_u16(values, vdupq_n_u16(0)))
}

unsafe fn fill_packed4_row_neon(width: usize, row: &mut [u8], pattern: [u8; 4]) -> usize {
    let len = width.min(row.len() / 4);
    let simd_len = len & !3;
    let vector = vreinterpretq_u8_u32(vdupq_n_u32(u32::from_ne_bytes(pattern)));
    let mut x = 0usize;
    while x < simd_len {
        unsafe { store_u8x16(row, x * 4, vector) };
        x += 4;
    }
    x
}

unsafe fn fill_u8_row_neon(width: usize, row: &mut [u8], value: u8) -> usize {
    let len = width.min(row.len());
    let simd_len = len & !15;
    let vector = vdupq_n_u8(value);
    let mut x = 0usize;
    while x < simd_len {
        unsafe { store_u8x16(row, x, vector) };
        x += 16;
    }
    x
}

unsafe fn sparse_apply_mask_row_neon(src: &[u8], dst: &mut [u8], value: u8) -> u32 {
    let len = src.len().min(dst.len());
    let simd_len = len & !15;
    let zero = vdupq_n_u8(0);
    let fill = vdupq_n_u8(value);
    let mut changed = 0u32;
    let mut x = 0usize;
    while x < simd_len {
        let mask_src = unsafe { load_u8x16(src, x) };
        let old_dst = unsafe { load_u8x16(dst, x) };
        let write_mask = vcgtq_u8(mask_src, zero);
        changed = changed.saturating_add(vaddvq_u8(vshrq_n_u8(write_mask, 7)) as u32);
        unsafe { store_u8x16(dst, x, vbslq_u8(write_mask, fill, old_dst)) };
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

unsafe fn threshold_luma_native_row_neon(level: u8, src: &[u8], dst: &mut [u8]) {
    let len = src.len().min(dst.len());
    let simd_len = len & !15;
    let threshold = vdupq_n_u8(level);
    let mut x = 0usize;
    while x < simd_len {
        let value = unsafe { load_u8x16(src, x) };
        unsafe { store_u8x16(dst, x, vcgeq_u8(value, threshold)) };
        x += 16;
    }
    while x < len {
        dst[x] = 0u8.wrapping_sub((src[x] >= level) as u8);
        x += 1;
    }
}

unsafe fn threshold_luma_strided2_row_neon(level: u8, width: usize, src: &[u8], dst: &mut [u8]) {
    let len = width.min(dst.len()).min(src.len() / 2);
    let simd_len = len & !15;
    let threshold = vdupq_n_u8(level);
    let mut x = 0usize;
    while x < simd_len {
        let lo = unsafe { load_u8x16(src, x * 2) };
        let hi = unsafe { load_u8x16(src, x * 2 + 16) };
        let luma = vuzp1q_u8(lo, hi);
        unsafe { store_u8x16(dst, x, vcgeq_u8(luma, threshold)) };
        x += 16;
    }
    while x < len {
        dst[x] = 0u8.wrapping_sub((src[x * 2] >= level) as u8);
        x += 1;
    }
}

unsafe fn luma_strided2_row_neon(width: usize, src: &[u8], dst: &mut [u8]) {
    let len = width.min(dst.len()).min(src.len() / 2);
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let lo = unsafe { load_u8x16(src, x * 2) };
        let hi = unsafe { load_u8x16(src, x * 2 + 16) };
        unsafe { store_u8x16(dst, x, vuzp1q_u8(lo, hi)) };
        x += 16;
    }
    while x < len {
        dst[x] = src[x * 2];
        x += 1;
    }
}

unsafe fn sum_abs_diff_native_row_neon(prev: &[u8], current: &[u8]) -> u64 {
    let len = prev.len().min(current.len());
    let simd_len = len & !15;
    let mut sum = 0u64;
    let mut x = 0usize;
    while x < simd_len {
        let prev = unsafe { load_u8x16(prev, x) };
        let current = unsafe { load_u8x16(current, x) };
        sum += u64::from(vaddlvq_u8(vabdq_u8(current, prev)));
        x += 16;
    }
    while x < len {
        sum += u64::from(current[x].abs_diff(prev[x]));
        x += 1;
    }
    sum
}

unsafe fn sum_abs_diff_luma_strided2_row_neon(width: usize, prev: &[u8], current: &[u8]) -> u64 {
    let len = width.min(prev.len() / 2).min(current.len() / 2);
    let simd_len = len & !15;
    let mut sum = 0u64;
    let mut x = 0usize;
    while x < simd_len {
        let base = x * 2;
        let prev_lo = unsafe { load_u8x16(prev, base) };
        let prev_hi = unsafe { load_u8x16(prev, base + 16) };
        let current_lo = unsafe { load_u8x16(current, base) };
        let current_hi = unsafe { load_u8x16(current, base + 16) };
        let prev_luma = vuzp1q_u8(prev_lo, prev_hi);
        let current_luma = vuzp1q_u8(current_lo, current_hi);
        sum += u64::from(vaddlvq_u8(vabdq_u8(current_luma, prev_luma)));
        x += 16;
    }
    while x < len {
        let offset = x * 2;
        sum += u64::from(current[offset].abs_diff(prev[offset]));
        x += 1;
    }
    sum
}

unsafe fn difference_luma_native_mask_row_neon(
    mode: LumaDifferenceMode,
    threshold: u8,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    let len = prev.len().min(current.len()).min(dst.len());
    let simd_len = len & !15;
    let threshold_v = vdupq_n_u8(threshold);
    let mut x = 0usize;
    while x < simd_len {
        let prev_v = unsafe { load_u8x16(prev, x) };
        let current_v = unsafe { load_u8x16(current, x) };
        let delta = match mode {
            LumaDifferenceMode::Absolute => vabdq_u8(current_v, prev_v),
            LumaDifferenceMode::CurrentBrighter => vqsubq_u8(current_v, prev_v),
            LumaDifferenceMode::CurrentDarker => vqsubq_u8(prev_v, current_v),
        };
        unsafe { store_u8x16(dst, x, vcgtq_u8(delta, threshold_v)) };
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

unsafe fn grayscale_arithmetic_native_row_neon(
    mode: GrayscaleArithmeticMode,
    threshold: Option<u8>,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) {
    let len = lhs.len().min(rhs.len()).min(dst.len());
    let simd_len = len & !15;
    let threshold_v = threshold.map(|threshold| vdupq_n_u8(threshold));
    let mut x = 0usize;
    while x < simd_len {
        let lhs_values = unsafe { load_u8x16(lhs, x) };
        let rhs_values = unsafe { load_u8x16(rhs, x) };
        let values = unsafe { grayscale_arithmetic_values(mode, lhs_values, rhs_values) };
        let out = match threshold_v {
            Some(threshold) => vcgeq_u8(values, threshold),
            None => values,
        };
        unsafe { store_u8x16(dst, x, out) };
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

unsafe fn grayscale_arithmetic_strided2_row_neon(
    mode: GrayscaleArithmeticMode,
    threshold: Option<u8>,
    width: usize,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(dst.len()).min(lhs.len() / 2).min(rhs.len() / 2);
    let simd_len = len & !15;
    let threshold_v = threshold.map(|threshold| vdupq_n_u8(threshold));
    let mut x = 0usize;
    while x < simd_len {
        let base = x * 2;
        let lhs_lo = unsafe { load_u8x16(lhs, base) };
        let lhs_hi = unsafe { load_u8x16(lhs, base + 16) };
        let rhs_lo = unsafe { load_u8x16(rhs, base) };
        let rhs_hi = unsafe { load_u8x16(rhs, base + 16) };
        let lhs_values = vuzp1q_u8(lhs_lo, lhs_hi);
        let rhs_values = vuzp1q_u8(rhs_lo, rhs_hi);
        let values = unsafe { grayscale_arithmetic_values(mode, lhs_values, rhs_values) };
        let out = match threshold_v {
            Some(threshold) => vcgeq_u8(values, threshold),
            None => values,
        };
        unsafe { store_u8x16(dst, x, out) };
        x += 16;
    }
    while x < len {
        let offset = x * 2;
        let value = match mode {
            GrayscaleArithmeticMode::AbsDiff => lhs[offset].abs_diff(rhs[offset]),
            GrayscaleArithmeticMode::SaturatingAdd => lhs[offset].saturating_add(rhs[offset]),
            GrayscaleArithmeticMode::SaturatingSubtract => lhs[offset].saturating_sub(rhs[offset]),
            GrayscaleArithmeticMode::Min => lhs[offset].min(rhs[offset]),
            GrayscaleArithmeticMode::Max => lhs[offset].max(rhs[offset]),
        };
        dst[x] = match threshold {
            Some(threshold) => 0u8.wrapping_sub((value >= threshold) as u8),
            None => value,
        };
        x += 1;
    }
}

#[inline]
unsafe fn grayscale_arithmetic_values(
    mode: GrayscaleArithmeticMode,
    lhs_values: uint8x16_t,
    rhs_values: uint8x16_t,
) -> uint8x16_t {
    match mode {
        GrayscaleArithmeticMode::AbsDiff => vabdq_u8(lhs_values, rhs_values),
        GrayscaleArithmeticMode::SaturatingAdd => vqaddq_u8(lhs_values, rhs_values),
        GrayscaleArithmeticMode::SaturatingSubtract => vqsubq_u8(lhs_values, rhs_values),
        GrayscaleArithmeticMode::Min => vminq_u8(lhs_values, rhs_values),
        GrayscaleArithmeticMode::Max => vmaxq_u8(lhs_values, rhs_values),
    }
}

unsafe fn saturating_sub_constant_u8_row_neon(row: &mut [u8], value: u8) -> usize {
    let simd_len = row.len() & !15;
    let value = vdupq_n_u8(value);
    let mut x = 0usize;
    while x < simd_len {
        let current = unsafe { load_u8x16(row, x) };
        unsafe { store_u8x16(row, x, vqsubq_u8(current, value)) };
        x += 16;
    }
    simd_len
}

unsafe fn masked_saturating_add_else_sub_u8_row_neon(
    mask: &[u8],
    row: &mut [u8],
    add_value: u8,
    sub_value: u8,
) -> usize {
    let len = mask.len().min(row.len());
    let simd_len = len & !15;
    let zero = vdupq_n_u8(0);
    let add = vdupq_n_u8(add_value);
    let sub = vdupq_n_u8(sub_value);
    let mut x = 0usize;
    while x < simd_len {
        let current = unsafe { load_u8x16(row, x) };
        let mask_values = unsafe { load_u8x16(mask, x) };
        let active_mask = vcgtq_u8(mask_values, zero);
        let active = vqaddq_u8(current, add);
        let inactive = vqsubq_u8(current, sub);
        unsafe { store_u8x16(row, x, vbslq_u8(active_mask, active, inactive)) };
        x += 16;
    }
    simd_len
}

unsafe fn binary_u8_row_neon<const MODE: u8>(lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> usize {
    let len = lhs.len().min(rhs.len()).min(dst.len());
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let lhs_v = unsafe { load_u8x16(lhs, x) };
        let rhs_v = unsafe { load_u8x16(rhs, x) };
        let out = match MODE {
            0 => vabdq_u8(lhs_v, rhs_v),
            1 => vqaddq_u8(lhs_v, rhs_v),
            2 => vqsubq_u8(lhs_v, rhs_v),
            3 => vminq_u8(lhs_v, rhs_v),
            4 => vmaxq_u8(lhs_v, rhs_v),
            _ => unreachable!(),
        };
        unsafe { store_u8x16(dst, x, out) };
        x += 16;
    }
    x
}

unsafe fn clamp_u8_row_neon(low: u8, high: u8, src: &[u8], dst: &mut [u8]) -> usize {
    let len = src.len().min(dst.len());
    let simd_len = len & !15;
    let low_v = vdupq_n_u8(low);
    let high_v = vdupq_n_u8(high);
    let mut x = 0usize;
    while x < simd_len {
        let src_v = unsafe { load_u8x16(src, x) };
        unsafe { store_u8x16(dst, x, vminq_u8(vmaxq_u8(src_v, low_v), high_v)) };
        x += 16;
    }
    x
}

unsafe fn range_mask_u8_row_neon(
    min_value: u8,
    max_value: u8,
    src: &[u8],
    dst: &mut [u8],
) -> usize {
    let len = src.len().min(dst.len());
    let simd_len = len & !15;
    let min_v = vdupq_n_u8(min_value);
    let max_v = vdupq_n_u8(max_value);
    let mut x = 0usize;
    while x < simd_len {
        let value = unsafe { load_u8x16(src, x) };
        let mask = vandq_u8(vcgeq_u8(value, min_v), vcleq_u8(value, max_v));
        unsafe { store_u8x16(dst, x, mask) };
        x += 16;
    }
    x
}

unsafe fn equal_mask_u8_row_neon(value: u8, src: &[u8], dst: &mut [u8]) -> usize {
    let len = src.len().min(dst.len());
    let simd_len = len & !15;
    let target = vdupq_n_u8(value);
    let mut x = 0usize;
    while x < simd_len {
        let values = unsafe { load_u8x16(src, x) };
        unsafe { store_u8x16(dst, x, vceqq_u8(values, target)) };
        x += 16;
    }
    x
}

unsafe fn greater_than_mask_u8_row_neon(threshold: u8, src: &[u8], dst: &mut [u8]) -> usize {
    let len = src.len().min(dst.len());
    let simd_len = len & !15;
    let threshold = vdupq_n_u8(threshold);
    let mut x = 0usize;
    while x < simd_len {
        let value = unsafe { load_u8x16(src, x) };
        unsafe { store_u8x16(dst, x, vcgtq_u8(value, threshold)) };
        x += 16;
    }
    x
}

unsafe fn combine_binary_mask_row_neon(
    mode: BinaryMaskCombineMode,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) {
    let len = lhs.len().min(rhs.len()).min(dst.len());
    let simd_len = len & !15;
    let zero = vdupq_n_u8(0);
    let mut x = 0usize;
    while x < simd_len {
        let lhs_on = vcgtq_u8(unsafe { load_u8x16(lhs, x) }, zero);
        let rhs_on = vcgtq_u8(unsafe { load_u8x16(rhs, x) }, zero);
        let out = match mode {
            BinaryMaskCombineMode::And => vandq_u8(lhs_on, rhs_on),
            BinaryMaskCombineMode::Or => vorrq_u8(lhs_on, rhs_on),
            BinaryMaskCombineMode::Xor => veorq_u8(lhs_on, rhs_on),
            BinaryMaskCombineMode::Subtract => vbicq_u8(lhs_on, rhs_on),
            BinaryMaskCombineMode::Replace => lhs_on,
        };
        unsafe { store_u8x16(dst, x, out) };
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

unsafe fn invert_mask_row_neon(row: &mut [u8]) {
    let simd_len = row.len() & !15;
    let ones = vdupq_n_u8(u8::MAX);
    let mut x = 0usize;
    while x < simd_len {
        let value = unsafe { load_u8x16(row, x) };
        unsafe { store_u8x16(row, x, veorq_u8(value, ones)) };
        x += 16;
    }
    while x < row.len() {
        row[x] = 255u8.saturating_sub(row[x]);
        x += 1;
    }
}

unsafe fn gate_mask_by_threshold_row_neon(
    mask: &mut [u8],
    gradient: &[u8],
    min_gradient: u8,
) -> usize {
    let len = mask.len().min(gradient.len());
    let simd_len = len & !15;
    let cutoff = vdupq_n_u8(min_gradient);
    let mut x = 0usize;
    while x < simd_len {
        let mask_values = unsafe { load_u8x16(mask, x) };
        let gradient_values = unsafe { load_u8x16(gradient, x) };
        let keep = vcgeq_u8(gradient_values, cutoff);
        unsafe { store_u8x16(mask, x, vandq_u8(mask_values, keep)) };
        x += 16;
    }
    x
}

unsafe fn binary_morphology_3x3_inner_row_neon(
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
        let p0 = unsafe { load_u8x16(prev, x - 1) };
        let p1 = unsafe { load_u8x16(prev, x) };
        let p2 = unsafe { load_u8x16(prev, x + 1) };
        let c0 = unsafe { load_u8x16(curr, x - 1) };
        let c1 = unsafe { load_u8x16(curr, x) };
        let c2 = unsafe { load_u8x16(curr, x + 1) };
        let n0 = unsafe { load_u8x16(next, x - 1) };
        let n1 = unsafe { load_u8x16(next, x) };
        let n2 = unsafe { load_u8x16(next, x + 1) };
        let dilated = unsafe {
            nonzero_mask(vorrq_u8(
                vorrq_u8(vorrq_u8(p0, p1), vorrq_u8(p2, c0)),
                vorrq_u8(vorrq_u8(vorrq_u8(c1, c2), vorrq_u8(n0, n1)), n2),
            ))
        };
        let out = match mode {
            BinaryMorphology3x3Mode::Dilate => dilated,
            BinaryMorphology3x3Mode::Erode => unsafe {
                erode_3x3_masks(p0, p1, p2, c0, c1, c2, n0, n1, n2)
            },
            BinaryMorphology3x3Mode::Gradient => {
                let eroded = unsafe { erode_3x3_masks(p0, p1, p2, c0, c1, c2, n0, n1, n2) };
                vbicq_u8(dilated, eroded)
            }
        };
        unsafe { store_u8x16(dst, x, out) };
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

unsafe fn horizontal_3tap_luma_row_u16_neon(data: &[u8], out: &mut [u16]) {
    let len = data.len().min(out.len());
    if len == 0 {
        return;
    }
    out[0] = 3 * u16::from(data[0]) + u16::from(data[len.min(2) - 1]);
    let mut x = 1usize;
    while x + 16 <= len.saturating_sub(1) {
        let left = unsafe { load_u8x16(data, x - 1) };
        let center = unsafe { load_u8x16(data, x) };
        let right = unsafe { load_u8x16(data, x + 1) };
        let lo = unsafe {
            horizontal_3tap_u16(vget_low_u8(left), vget_low_u8(center), vget_low_u8(right))
        };
        let hi = unsafe {
            horizontal_3tap_u16(
                vget_high_u8(left),
                vget_high_u8(center),
                vget_high_u8(right),
            )
        };
        vst1q_u16(out.as_mut_ptr().add(x), lo);
        vst1q_u16(out.as_mut_ptr().add(x + 8), hi);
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

unsafe fn horizontal_3tap_luma_row_u32_neon(data: &[u8], out: &mut [u32]) {
    let len = data.len().min(out.len());
    if len == 0 {
        return;
    }
    out[0] = 3 * u32::from(data[0]) + u32::from(data[len.min(2) - 1]);
    let mut x = 1usize;
    while x + 8 <= len.saturating_sub(1) {
        let left = vld1_u8(data.as_ptr().add(x - 1));
        let center = vld1_u8(data.as_ptr().add(x));
        let right = vld1_u8(data.as_ptr().add(x + 1));
        let sum = unsafe { horizontal_3tap_u16(left, center, right) };
        let lo = vmovl_u16(vget_low_u16(sum));
        let hi = vmovl_u16(vget_high_u16(sum));
        vst1q_u32(out.as_mut_ptr().add(x), lo);
        vst1q_u32(out.as_mut_ptr().add(x + 4), hi);
        x += 8;
    }
    while x < len.saturating_sub(1) {
        out[x] = u32::from(data[x - 1]) + 2 * u32::from(data[x]) + u32::from(data[x + 1]);
        x += 1;
    }
    if len > 1 {
        out[len - 1] = u32::from(data[len - 2]) + 3 * u32::from(data[len - 1]);
    }
}

unsafe fn downscale_2x2_u8_row_neon(row0: &[u8], row1: &[u8], dst: &mut [u8]) {
    let len = dst.len().min(row0.len() / 2).min(row1.len() / 2);
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let src_offset = x * 2;
        let top0 = unsafe { load_u8x16(row0, src_offset) };
        let top1 = unsafe { load_u8x16(row0, src_offset + 16) };
        let bottom0 = unsafe { load_u8x16(row1, src_offset) };
        let bottom1 = unsafe { load_u8x16(row1, src_offset + 16) };
        let lo = vaddq_u16(vpaddlq_u8(top0), vpaddlq_u8(bottom0));
        let hi = vaddq_u16(vpaddlq_u8(top1), vpaddlq_u8(bottom1));
        unsafe {
            store_u8x16(
                dst,
                x,
                vcombine_u8(vshrn_n_u16::<2>(lo), vshrn_n_u16::<2>(hi)),
            )
        };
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

#[inline]
unsafe fn horizontal_3tap_u16(
    left: std::arch::aarch64::uint8x8_t,
    center: std::arch::aarch64::uint8x8_t,
    right: std::arch::aarch64::uint8x8_t,
) -> uint16x8_t {
    vaddq_u16(
        vaddq_u16(vmovl_u8(left), vmovl_u8(right)),
        vaddq_u16(vmovl_u8(center), vmovl_u8(center)),
    )
}

#[inline]
unsafe fn nonzero_mask(value: uint8x16_t) -> uint8x16_t {
    vcgtq_u8(value, vdupq_n_u8(0))
}

#[inline]
#[allow(clippy::too_many_arguments)]
unsafe fn erode_3x3_masks(
    p0: uint8x16_t,
    p1: uint8x16_t,
    p2: uint8x16_t,
    c0: uint8x16_t,
    c1: uint8x16_t,
    c2: uint8x16_t,
    n0: uint8x16_t,
    n1: uint8x16_t,
    n2: uint8x16_t,
) -> uint8x16_t {
    let top = vandq_u8(
        unsafe { nonzero_mask(p0) },
        vandq_u8(unsafe { nonzero_mask(p1) }, unsafe { nonzero_mask(p2) }),
    );
    let mid = vandq_u8(
        unsafe { nonzero_mask(c0) },
        vandq_u8(unsafe { nonzero_mask(c1) }, unsafe { nonzero_mask(c2) }),
    );
    let bot = vandq_u8(
        unsafe { nonzero_mask(n0) },
        vandq_u8(unsafe { nonzero_mask(n1) }, unsafe { nonzero_mask(n2) }),
    );
    vandq_u8(top, vandq_u8(mid, bot))
}

unsafe fn first_nonzero_u8_neon(values: &[u8]) -> Option<usize> {
    let mut index = 0usize;
    while index + 16 <= values.len() {
        let chunk = unsafe { load_u8x16(values, index) };
        if unsafe { vmaxvq_u8(chunk) } != 0 {
            return values[index..index + 16]
                .iter()
                .position(|&value| value != 0)
                .map(|tail| index + tail);
        }
        index += 16;
    }
    values[index..]
        .iter()
        .position(|&value| value != 0)
        .map(|tail| index + tail)
}

unsafe fn last_nonzero_u8_neon(values: &[u8]) -> Option<usize> {
    let mut index = values.len();
    while index >= 16 {
        index -= 16;
        let chunk = unsafe { load_u8x16(values, index) };
        if unsafe { vmaxvq_u8(chunk) } != 0 {
            return values[index..index + 16]
                .iter()
                .rposition(|&value| value != 0)
                .map(|tail| index + tail);
        }
    }
    values[..index].iter().rposition(|&value| value != 0)
}

unsafe fn slice_has_nonzero_u8_neon(values: &[u8]) -> bool {
    let mut index = 0usize;
    while index + 16 <= values.len() {
        let chunk = unsafe { load_u8x16(values, index) };
        if unsafe { vmaxvq_u8(chunk) } != 0 {
            return true;
        }
        index += 16;
    }
    values[index..].iter().any(|&value| value != 0)
}

unsafe fn slice_has_zero_u8_neon(values: &[u8]) -> bool {
    let mut index = 0usize;
    while index + 16 <= values.len() {
        let chunk = unsafe { load_u8x16(values, index) };
        if unsafe { vminvq_u8(chunk) } == 0 {
            return true;
        }
        index += 16;
    }
    values[index..].contains(&0)
}
