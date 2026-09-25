pub(super) fn packed_luma_row(
    channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> bool {
    unsafe {
        match channels {
            PackedChannels::Rgb => packed_luma_row_bpp3_neon::<0, 1, 2, false>(width, src, dst),
            PackedChannels::Bgr => packed_luma_row_bpp3_neon::<2, 1, 0, false>(width, src, dst),
            PackedChannels::Rgba => packed_luma_row_bpp4_neon::<0, 1, 2, false>(width, src, dst),
            PackedChannels::Bgra => packed_luma_row_bpp4_neon::<2, 1, 0, false>(width, src, dst),
        }
    }
    true
}

pub(super) fn packed_luma_row_rounded(
    channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> bool {
    unsafe {
        match channels {
            PackedChannels::Rgb => packed_luma_row_bpp3_neon::<0, 1, 2, true>(width, src, dst),
            PackedChannels::Bgr => packed_luma_row_bpp3_neon::<2, 1, 0, true>(width, src, dst),
            PackedChannels::Rgba => packed_luma_row_bpp4_neon::<0, 1, 2, true>(width, src, dst),
            PackedChannels::Bgra => packed_luma_row_bpp4_neon::<2, 1, 0, true>(width, src, dst),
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
unsafe fn scalar_packed_luma_rounded<const R: usize, const G: usize, const B: usize>(
    src: &[u8],
    base: usize,
) -> u8 {
    super::packed_luma_rgb_rounded(src[base + R], src[base + G], src[base + B])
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
unsafe fn luma_from_channels_with_rounding<const ROUND: bool>(
    r: uint8x16_t,
    g: uint8x16_t,
    b: uint8x16_t,
) -> uint8x16_t {
    if !ROUND {
        return luma_from_channels(r, g, b);
    }
    let rounding = vdupq_n_u16(128);
    let lo = vaddq_u16(luma_sum_lo(r, g, b), rounding);
    let hi = vaddq_u16(luma_sum_hi(r, g, b), rounding);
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

unsafe fn packed_luma_row_bpp3_neon<
    const R: usize,
    const G: usize,
    const B: usize,
    const ROUND: bool,
>(
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(dst.len()).min(src.len() / 3);
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let (r, g, b) = bpp3_channels::<R, G, B>(src, x * 3);
        store_u8x16(dst, x, luma_from_channels_with_rounding::<ROUND>(r, g, b));
        x += 16;
    }
    while x < len {
        dst[x] = if ROUND {
            scalar_packed_luma_rounded::<R, G, B>(src, x * 3)
        } else {
            scalar_packed_luma::<R, G, B>(src, x * 3)
        };
        x += 1;
    }
}

unsafe fn packed_luma_row_bpp4_neon<
    const R: usize,
    const G: usize,
    const B: usize,
    const ROUND: bool,
>(
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(dst.len()).min(src.len() / 4);
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let (r, g, b) = bpp4_channels::<R, G, B>(src, x * 4);
        store_u8x16(dst, x, luma_from_channels_with_rounding::<ROUND>(r, g, b));
        x += 16;
    }
    while x < len {
        dst[x] = if ROUND {
            scalar_packed_luma_rounded::<R, G, B>(src, x * 4)
        } else {
            scalar_packed_luma::<R, G, B>(src, x * 4)
        };
        x += 1;
    }
}

#[inline(always)]
unsafe fn threshold_luma_sums(lo: uint16x8_t, hi: uint16x8_t, threshold: uint16x8_t) -> uint8x16_t {
    let lo = vshrn_n_u16::<8>(vcgeq_u16(lo, threshold));
    let hi = vshrn_n_u16::<8>(vcgeq_u16(hi, threshold));
    vcombine_u8(lo, hi)
}
