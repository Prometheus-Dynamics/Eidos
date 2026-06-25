#[inline]
fn abs_diff_packed_luma_pair_row_layout<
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
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    let len = width
        .min(dst.len())
        .min(prev.len() / PREV_BPP)
        .min(current.len() / CURRENT_BPP);
    for (x, value) in dst.iter_mut().enumerate().take(len) {
        let prev_base = x * PREV_BPP;
        let current_base = x * CURRENT_BPP;
        let prev_luma = packed_luma_rgb(
            prev[prev_base + PREV_R],
            prev[prev_base + PREV_G],
            prev[prev_base + PREV_B],
        );
        let current_luma = packed_luma_rgb(
            current[current_base + CURRENT_R],
            current[current_base + CURRENT_G],
            current[current_base + CURRENT_B],
        );
        *value = current_luma.abs_diff(prev_luma);
    }
}

#[inline]
fn grayscale_arithmetic_native_row_scalar(
    mode: GrayscaleArithmeticMode,
    threshold: Option<u8>,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) {
    match threshold {
        Some(threshold) => {
            for ((lhs, rhs), dst) in lhs.iter().zip(rhs).zip(dst.iter_mut()) {
                let value = grayscale_arithmetic_value(mode, *lhs, *rhs);
                *dst = 0u8.wrapping_sub((value >= threshold) as u8);
            }
        }
        None => {
            for ((lhs, rhs), dst) in lhs.iter().zip(rhs).zip(dst.iter_mut()) {
                *dst = grayscale_arithmetic_value(mode, *lhs, *rhs);
            }
        }
    }
}

fn binary_u8_row(
    width: usize,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
    x86_start: impl FnOnce(&[u8], &[u8], &mut [u8]) -> usize,
    op: impl Fn(u8, u8) -> u8,
    operation: &'static str,
) -> EidosResult<usize> {
    let len = width.min(dst.len());
    let lhs = lhs.get(..len).ok_or(EidosError::InvalidFrameDescriptor {
        reason: match operation {
            "absdiff" => "u8 absdiff lhs row is shorter than visible width",
            "saturating add" => "u8 saturating add lhs row is shorter than visible width",
            "saturating subtract" => "u8 saturating subtract lhs row is shorter than visible width",
            "min" => "u8 min lhs row is shorter than visible width",
            "max" => "u8 max lhs row is shorter than visible width",
            _ => "u8 binary lhs row is shorter than visible width",
        },
    })?;
    let rhs = rhs.get(..len).ok_or(EidosError::InvalidFrameDescriptor {
        reason: match operation {
            "absdiff" => "u8 absdiff rhs row is shorter than visible width",
            "saturating add" => "u8 saturating add rhs row is shorter than visible width",
            "saturating subtract" => "u8 saturating subtract rhs row is shorter than visible width",
            "min" => "u8 min rhs row is shorter than visible width",
            "max" => "u8 max rhs row is shorter than visible width",
            _ => "u8 binary rhs row is shorter than visible width",
        },
    })?;
    let start = x86_start(lhs, rhs, &mut dst[..len]);
    for ((lhs, rhs), dst) in lhs[start..]
        .iter()
        .copied()
        .zip(rhs[start..].iter().copied())
        .zip(dst[start..].iter_mut())
    {
        *dst = op(lhs, rhs);
    }
    Ok(len)
}

#[cfg_attr(all(feature = "neon", target_arch = "aarch64"), allow(dead_code))]
#[cfg(not(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))))]
fn zero_binary_u8_row(_lhs: &[u8], _rhs: &[u8], _dst: &mut [u8]) -> usize {
    0
}

#[cfg(all(
    test,
    feature = "x86",
    any(target_arch = "x86", target_arch = "x86_64")
))]
pub(crate) mod test_x86 {
    pub(crate) fn abs_diff_u8_row(lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> usize {
        super::x86::abs_diff_u8_row(lhs, rhs, dst)
    }

    pub(crate) fn saturating_add_u8_row(lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> usize {
        super::x86::saturating_add_u8_row(lhs, rhs, dst)
    }

    pub(crate) fn saturating_sub_u8_row(lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> usize {
        super::x86::saturating_sub_u8_row(lhs, rhs, dst)
    }

    pub(crate) fn min_u8_row(lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> usize {
        super::x86::min_u8_row(lhs, rhs, dst)
    }

    pub(crate) fn max_u8_row(lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> usize {
        super::x86::max_u8_row(lhs, rhs, dst)
    }

    pub(crate) fn clamp_u8_row(low: u8, high: u8, src: &[u8], dst: &mut [u8]) -> usize {
        super::x86::clamp_u8_row(low, high, src, dst)
    }

    pub(crate) fn range_mask_u8_row(
        min_value: u8,
        max_value: u8,
        src: &[u8],
        dst: &mut [u8],
    ) -> usize {
        super::x86::range_mask_u8_row(min_value, max_value, src, dst)
    }

    pub(crate) fn equal_mask_u8_row(value: u8, src: &[u8], dst: &mut [u8]) -> usize {
        super::x86::equal_mask_u8_row(value, src, dst)
    }

    pub(crate) fn greater_than_mask_u8_row(threshold: u8, src: &[u8], dst: &mut [u8]) -> usize {
        super::x86::greater_than_mask_u8_row(threshold, src, dst)
    }
}

#[cfg(all(test, feature = "neon", target_arch = "aarch64"))]
#[allow(dead_code)]
pub(crate) mod test_neon {
    use super::{
        BinaryMaskCombineMode, BinaryMorphology3x3Mode, Gradient3x3MagnitudeMode,
        GrayscaleArithmeticMode, LumaDifferenceMode, PackedChannels,
    };
    use eidos_core::Rgba8;

    pub(crate) fn packed_luma_row(
        channels: PackedChannels,
        width: usize,
        src: &[u8],
        dst: &mut [u8],
    ) -> bool {
        super::neon::packed_luma_row(channels, width, src, dst)
    }

    pub(crate) fn threshold_packed_luma_row(
        channels: PackedChannels,
        level: u8,
        width: usize,
        src: &[u8],
        dst: &mut [u8],
    ) -> bool {
        super::neon::threshold_packed_luma_row(channels, level, width, src, dst)
    }

    pub(crate) fn threshold_luma_native_row(level: u8, src: &[u8], dst: &mut [u8]) -> bool {
        super::neon::threshold_luma_native_row(level, src, dst)
    }

    pub(crate) fn fill_packed4_row(width: usize, row: &mut [u8], pattern: [u8; 4]) -> usize {
        super::neon::fill_packed4_row(width, row, pattern)
    }

    pub(crate) fn fill_u8_row(width: usize, row: &mut [u8], value: u8) -> usize {
        super::neon::fill_u8_row(width, row, value)
    }

    pub(crate) fn sparse_apply_mask_row(src: &[u8], dst: &mut [u8], value: u8) -> Option<u32> {
        super::neon::sparse_apply_mask_row(src, dst, value)
    }

    pub(crate) fn threshold_luma_strided_row(
        level: u8,
        stride: usize,
        width: usize,
        src: &[u8],
        dst: &mut [u8],
    ) -> bool {
        super::neon::threshold_luma_strided_row(level, stride, width, src, dst)
    }

    pub(crate) fn luma_strided_row(
        stride: usize,
        width: usize,
        src: &[u8],
        dst: &mut [u8],
    ) -> bool {
        super::neon::luma_strided_row(stride, width, src, dst)
    }

    pub(crate) fn sum_abs_diff_native_row(prev: &[u8], current: &[u8]) -> Option<u64> {
        super::neon::sum_abs_diff_native_row(prev, current)
    }

    pub(crate) fn sum_abs_diff_luma_strided_row(
        stride: usize,
        width: usize,
        prev: &[u8],
        current: &[u8],
    ) -> Option<u64> {
        super::neon::sum_abs_diff_luma_strided_row(stride, width, prev, current)
    }

    pub(crate) fn sum_abs_diff_packed_luma_row(
        channels: PackedChannels,
        width: usize,
        prev: &[u8],
        current: &[u8],
    ) -> Option<u64> {
        super::neon::sum_abs_diff_packed_luma_row(channels, width, prev, current)
    }

    pub(crate) fn abs_diff_packed_luma_row(
        channels: PackedChannels,
        width: usize,
        prev: &[u8],
        current: &[u8],
        dst: &mut [u8],
    ) -> bool {
        super::neon::abs_diff_packed_luma_row(channels, width, prev, current, dst)
    }

    pub(crate) fn packed_luma_difference_mask_row(
        prev_channels: PackedChannels,
        current_channels: PackedChannels,
        width: usize,
        mode: LumaDifferenceMode,
        threshold: u8,
        prev: &[u8],
        current: &[u8],
        dst: &mut [u8],
    ) -> bool {
        super::neon::packed_luma_difference_mask_row(
            prev_channels,
            current_channels,
            width,
            mode,
            threshold,
            prev,
            current,
            dst,
        )
    }

    pub(crate) fn swap_rgb_bgr_packed_row(
        channels: PackedChannels,
        width: usize,
        src: &[u8],
        dst: &mut [u8],
    ) -> bool {
        super::neon::swap_rgb_bgr_packed_row(channels, width, src, dst)
    }

    pub(crate) fn alpha_premultiply_packed_row(
        channels: PackedChannels,
        width: usize,
        row: &mut [u8],
    ) -> bool {
        super::neon::alpha_premultiply_packed_row(channels, width, row)
    }

    pub(crate) fn mask_highlight_replace_packed_row(
        channels: PackedChannels,
        width: usize,
        mask: &[u8],
        row: &mut [u8],
        r: u8,
        g: u8,
        b: u8,
    ) -> bool {
        super::neon::mask_highlight_replace_packed_row(channels, width, mask, row, r, g, b)
    }

    pub(crate) fn mask_highlight_average_packed_row(
        channels: PackedChannels,
        width: usize,
        mask: &[u8],
        row: &mut [u8],
        r: u8,
        g: u8,
        b: u8,
    ) -> bool {
        super::neon::mask_highlight_average_packed_row(channels, width, mask, row, r, g, b)
    }

    pub(crate) fn mask_highlight_additive_packed_row(
        channels: PackedChannels,
        width: usize,
        mask: &[u8],
        row: &mut [u8],
        r: u8,
        g: u8,
        b: u8,
    ) -> bool {
        super::neon::mask_highlight_additive_packed_row(channels, width, mask, row, r, g, b)
    }

    pub(crate) fn mask_apply_rgba_replace_packed_row(
        channels: PackedChannels,
        width: usize,
        mask: &[u8],
        row: &mut [u8],
        color: Rgba8,
    ) -> bool {
        super::neon::mask_apply_rgba_replace_packed_row(channels, width, mask, row, color)
    }

    pub(crate) fn rgb_to_ycbcr_packed_row(
        src_channels: PackedChannels,
        dst_channels: PackedChannels,
        width: usize,
        src: &[u8],
        dst: &mut [u8],
    ) -> bool {
        super::neon::rgb_to_ycbcr_packed_row(src_channels, dst_channels, width, src, dst)
    }

    pub(crate) fn ycbcr_to_rgb_packed_row(
        src_channels: PackedChannels,
        dst_channels: PackedChannels,
        width: usize,
        src: &[u8],
        dst: &mut [u8],
    ) -> bool {
        super::neon::ycbcr_to_rgb_packed_row(src_channels, dst_channels, width, src, dst)
    }

    pub(crate) fn source_over_packed4_row(width: usize, src: &[u8], dst: &mut [u8]) -> bool {
        super::neon::source_over_packed4_row(width, src, dst)
    }

    pub(crate) fn additive_packed4_row(width: usize, src: &[u8], dst: &mut [u8]) -> bool {
        super::neon::additive_packed4_row(width, src, dst)
    }

    pub(crate) fn combine_binary_mask_row(
        mode: BinaryMaskCombineMode,
        lhs: &[u8],
        rhs: &[u8],
        dst: &mut [u8],
    ) -> bool {
        super::neon::combine_binary_mask_row(mode, lhs, rhs, dst)
    }

    pub(crate) fn invert_mask_row(row: &mut [u8]) -> bool {
        super::neon::invert_mask_row(row)
    }

    pub(crate) fn gate_mask_by_threshold_row(
        mask: &mut [u8],
        gradient: &[u8],
        min_gradient: u8,
    ) -> usize {
        super::neon::gate_mask_by_threshold_row(mask, gradient, min_gradient)
    }

    pub(crate) fn binary_morphology_3x3_inner_row(
        mode: BinaryMorphology3x3Mode,
        prev: &[u8],
        curr: &[u8],
        next: &[u8],
        dst: &mut [u8],
    ) -> bool {
        super::neon::binary_morphology_3x3_inner_row(mode, prev, curr, next, dst)
    }

    pub(crate) fn difference_luma_native_mask_row(
        mode: LumaDifferenceMode,
        threshold: u8,
        prev: &[u8],
        current: &[u8],
        dst: &mut [u8],
    ) -> bool {
        super::neon::difference_luma_native_mask_row(mode, threshold, prev, current, dst)
    }

    pub(crate) fn grayscale_arithmetic_native_row(
        mode: GrayscaleArithmeticMode,
        threshold: Option<u8>,
        lhs: &[u8],
        rhs: &[u8],
        dst: &mut [u8],
    ) -> bool {
        super::neon::grayscale_arithmetic_native_row(mode, threshold, lhs, rhs, dst)
    }

    pub(crate) fn grayscale_arithmetic_strided_row(
        mode: GrayscaleArithmeticMode,
        threshold: Option<u8>,
        stride: usize,
        width: usize,
        lhs: &[u8],
        rhs: &[u8],
        dst: &mut [u8],
    ) -> bool {
        super::neon::grayscale_arithmetic_strided_row(mode, threshold, stride, width, lhs, rhs, dst)
    }

    pub(crate) fn horizontal_3tap_luma_row_u16(data: &[u8], out: &mut [u16]) -> bool {
        super::neon::horizontal_3tap_luma_row_u16(data, out)
    }

    pub(crate) fn horizontal_3tap_luma_row_u32(data: &[u8], out: &mut [u32]) -> bool {
        super::neon::horizontal_3tap_luma_row_u32(data, out)
    }

    pub(crate) fn downscale_2x2_u8_row(row0: &[u8], row1: &[u8], dst: &mut [u8]) -> bool {
        super::neon::downscale_2x2_u8_row(row0, row1, dst)
    }

    pub(crate) fn median_3x3_u8_clamp_row(
        row0: &[u8],
        row1: &[u8],
        row2: &[u8],
        width: usize,
        dst: &mut [u8],
    ) -> usize {
        super::neon::median_3x3_u8_clamp_row(row0, row1, row2, width, dst)
    }

    pub(crate) fn gradient_3x3_magnitude_u8_clamp_row(
        mode: Gradient3x3MagnitudeMode,
        row0: &[u8],
        row1: &[u8],
        row2: &[u8],
        width: usize,
        dst: &mut [u8],
    ) -> usize {
        super::neon::gradient_3x3_magnitude_u8_clamp_row(mode, row0, row1, row2, width, dst)
    }

    pub(crate) fn saturating_sub_constant_u8_row(row: &mut [u8], value: u8) -> usize {
        super::neon::saturating_sub_constant_u8_row(row, value)
    }

    pub(crate) fn masked_saturating_add_else_sub_u8_row(
        mask: &[u8],
        row: &mut [u8],
        add_value: u8,
        sub_value: u8,
    ) -> usize {
        super::neon::masked_saturating_add_else_sub_u8_row(mask, row, add_value, sub_value)
    }

    pub(crate) fn abs_diff_u8_row(lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> usize {
        super::neon::abs_diff_u8_row(lhs, rhs, dst)
    }

    pub(crate) fn saturating_add_u8_row(lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> usize {
        super::neon::saturating_add_u8_row(lhs, rhs, dst)
    }

    pub(crate) fn saturating_sub_u8_row(lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> usize {
        super::neon::saturating_sub_u8_row(lhs, rhs, dst)
    }

    pub(crate) fn min_u8_row(lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> usize {
        super::neon::min_u8_row(lhs, rhs, dst)
    }

    pub(crate) fn max_u8_row(lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> usize {
        super::neon::max_u8_row(lhs, rhs, dst)
    }

    pub(crate) fn clamp_u8_row(low: u8, high: u8, src: &[u8], dst: &mut [u8]) -> usize {
        super::neon::clamp_u8_row(low, high, src, dst)
    }

    pub(crate) fn range_mask_u8_row(
        min_value: u8,
        max_value: u8,
        src: &[u8],
        dst: &mut [u8],
    ) -> usize {
        super::neon::range_mask_u8_row(min_value, max_value, src, dst)
    }

    pub(crate) fn equal_mask_u8_row(value: u8, src: &[u8], dst: &mut [u8]) -> usize {
        super::neon::equal_mask_u8_row(value, src, dst)
    }

    pub(crate) fn greater_than_mask_u8_row(threshold: u8, src: &[u8], dst: &mut [u8]) -> usize {
        super::neon::greater_than_mask_u8_row(threshold, src, dst)
    }

    pub(crate) fn first_nonzero_u8(values: &[u8]) -> Option<usize> {
        super::neon::first_nonzero_u8(values)
    }

    pub(crate) fn last_nonzero_u8(values: &[u8]) -> Option<usize> {
        super::neon::last_nonzero_u8(values)
    }

    pub(crate) fn slice_has_nonzero_u8(values: &[u8]) -> bool {
        super::neon::slice_has_nonzero_u8(values)
    }

    pub(crate) fn slice_has_zero_u8(values: &[u8]) -> bool {
        super::neon::slice_has_zero_u8(values)
    }
}

fn grayscale_arithmetic_strided_row_scalar(
    mode: GrayscaleArithmeticMode,
    threshold: Option<u8>,
    stride: usize,
    width: usize,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) {
    for x in 0..width {
        let value = grayscale_arithmetic_value(mode, lhs[x * stride], rhs[x * stride]);
        dst[x] = match threshold {
            Some(threshold) => 0u8.wrapping_sub((value >= threshold) as u8),
            None => value,
        };
    }
}

fn source_over_packed4_row_scalar(width: usize, src: &[u8], dst: &mut [u8]) {
    let len = width.min(src.len() / 4).min(dst.len() / 4);
    for x in 0..len {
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
    }
}

fn additive_packed4_row_scalar(width: usize, src: &[u8], dst: &mut [u8]) {
    let len = width.min(src.len() / 4).min(dst.len() / 4);
    for x in 0..len {
        let offset = x * 4;
        let alpha = u16::from(src[offset + 3]);
        for channel in 0..3 {
            let addend = ((u16::from(src[offset + channel]) * alpha + 127) / 255) as u8;
            dst[offset + channel] = dst[offset + channel].saturating_add(addend);
        }
        dst[offset + 3] = 255;
    }
}

fn packed_overlay_layout(channels: PackedChannels) -> PackedOverlayLayout {
    match channels {
        PackedChannels::Rgb => PackedOverlayLayout {
            bpp: 3,
            r: 0,
            g: 1,
            b: 2,
            a: None,
        },
        PackedChannels::Bgr => PackedOverlayLayout {
            bpp: 3,
            r: 2,
            g: 1,
            b: 0,
            a: None,
        },
        PackedChannels::Rgba => PackedOverlayLayout {
            bpp: 4,
            r: 0,
            g: 1,
            b: 2,
            a: Some(3),
        },
        PackedChannels::Bgra => PackedOverlayLayout {
            bpp: 4,
            r: 2,
            g: 1,
            b: 0,
            a: Some(3),
        },
    }
}

fn checked_packed_overlay_row_len(
    width: usize,
    bpp: usize,
    reason: &'static str,
) -> EidosResult<usize> {
    width
        .checked_mul(bpp)
        .ok_or(EidosError::InvalidFrameDescriptor { reason })
}

fn replace_overlay_row(
    src_layout: PackedOverlayLayout,
    dst_layout: PackedOverlayLayout,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    for x in 0..width {
        let src_offset = x * src_layout.bpp;
        let dst_offset = x * dst_layout.bpp;
        dst[dst_offset + dst_layout.r] = src[src_offset + src_layout.r];
        dst[dst_offset + dst_layout.g] = src[src_offset + src_layout.g];
        dst[dst_offset + dst_layout.b] = src[src_offset + src_layout.b];
        if let Some(dst_a) = dst_layout.a {
            dst[dst_offset + dst_a] = src_layout
                .a
                .map(|src_a| src[src_offset + src_a])
                .unwrap_or(255);
        }
    }
}

fn additive_same_layout_opaque_row(src: &[u8], dst: &mut [u8]) {
    for (dst, src) in dst.iter_mut().zip(src.iter().copied()) {
        *dst = dst.saturating_add(src);
    }
}

fn source_over_overlay_row(
    src_layout: PackedOverlayLayout,
    dst_layout: PackedOverlayLayout,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    for x in 0..width {
        let src_offset = x * src_layout.bpp;
        let dst_offset = x * dst_layout.bpp;
        let alpha = src_layout
            .a
            .map(|src_a| src[src_offset + src_a])
            .unwrap_or(255);
        if alpha == 255 {
            dst[dst_offset + dst_layout.r] = src[src_offset + src_layout.r];
            dst[dst_offset + dst_layout.g] = src[src_offset + src_layout.g];
            dst[dst_offset + dst_layout.b] = src[src_offset + src_layout.b];
        } else {
            let alpha = alpha as u16;
            let inv = 255u16.saturating_sub(alpha);
            dst[dst_offset + dst_layout.r] = (((src[src_offset + src_layout.r] as u16 * alpha)
                + (dst[dst_offset + dst_layout.r] as u16 * inv)
                + 127)
                / 255) as u8;
            dst[dst_offset + dst_layout.g] = (((src[src_offset + src_layout.g] as u16 * alpha)
                + (dst[dst_offset + dst_layout.g] as u16 * inv)
                + 127)
                / 255) as u8;
            dst[dst_offset + dst_layout.b] = (((src[src_offset + src_layout.b] as u16 * alpha)
                + (dst[dst_offset + dst_layout.b] as u16 * inv)
                + 127)
                / 255) as u8;
        }
        if let Some(dst_a) = dst_layout.a {
            dst[dst_offset + dst_a] = 255;
        }
    }
}

fn additive_overlay_row(
    src_layout: PackedOverlayLayout,
    dst_layout: PackedOverlayLayout,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    for x in 0..width {
        let src_offset = x * src_layout.bpp;
        let dst_offset = x * dst_layout.bpp;
        let alpha = src_layout
            .a
            .map(|src_a| src[src_offset + src_a])
            .unwrap_or(255) as u16;
        dst[dst_offset + dst_layout.r] = dst[dst_offset + dst_layout.r]
            .saturating_add(((src[src_offset + src_layout.r] as u16 * alpha + 127) / 255) as u8);
        dst[dst_offset + dst_layout.g] = dst[dst_offset + dst_layout.g]
            .saturating_add(((src[src_offset + src_layout.g] as u16 * alpha + 127) / 255) as u8);
        dst[dst_offset + dst_layout.b] = dst[dst_offset + dst_layout.b]
            .saturating_add(((src[src_offset + src_layout.b] as u16 * alpha + 127) / 255) as u8);
        if let Some(dst_a) = dst_layout.a {
            dst[dst_offset + dst_a] = 255;
        }
    }
}

#[inline(always)]
fn grayscale_arithmetic_value(mode: GrayscaleArithmeticMode, lhs: u8, rhs: u8) -> u8 {
    match mode {
        GrayscaleArithmeticMode::AbsDiff => lhs.abs_diff(rhs),
        GrayscaleArithmeticMode::SaturatingAdd => lhs.saturating_add(rhs),
        GrayscaleArithmeticMode::SaturatingSubtract => lhs.saturating_sub(rhs),
        GrayscaleArithmeticMode::Min => lhs.min(rhs),
        GrayscaleArithmeticMode::Max => lhs.max(rhs),
    }
}

fn sparse_apply_mask_row_scalar(src: &[u8], dst: &mut [u8], value: u8) -> u32 {
    let mut changed = 0u32;
    for (src, dst) in src.iter().copied().zip(dst.iter_mut()) {
        if src != 0 {
            *dst = value;
            changed = changed.saturating_add(1);
        }
    }
    changed
}

#[inline]
fn saturating_sub_constant_u8_row_scalar(row: &mut [u8], value: u8) {
    let mut chunks = row.chunks_exact_mut(8);
    for chunk in &mut chunks {
        chunk[0] = chunk[0].saturating_sub(value);
        chunk[1] = chunk[1].saturating_sub(value);
        chunk[2] = chunk[2].saturating_sub(value);
        chunk[3] = chunk[3].saturating_sub(value);
        chunk[4] = chunk[4].saturating_sub(value);
        chunk[5] = chunk[5].saturating_sub(value);
        chunk[6] = chunk[6].saturating_sub(value);
        chunk[7] = chunk[7].saturating_sub(value);
    }
    for value_ref in chunks.into_remainder() {
        *value_ref = value_ref.saturating_sub(value);
    }
}
