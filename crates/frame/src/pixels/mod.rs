use crate::{
    EidosResult, PackedChannels, PackedColorChannel, PackedOverlayBlendMode, packed_row_prefix,
    packed_row_prefix_mut, row_prefix, row_prefix_mut,
};
use eidos_core::{EidosError, PixelValue, Rgb8, Rgba8, VisibleRows};
use std::{mem::size_of, sync::OnceLock};

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
mod x86;

pub fn read_rgb8(pixel: &[u8], channels: PackedChannels) -> Rgb8 {
    match channels {
        PackedChannels::Rgb | PackedChannels::Rgba => Rgb8 {
            r: pixel[0],
            g: pixel[1],
            b: pixel[2],
        },
        PackedChannels::Bgr | PackedChannels::Bgra => Rgb8 {
            r: pixel[2],
            g: pixel[1],
            b: pixel[0],
        },
    }
}

pub fn read_rgba8(pixel: &[u8], channels: PackedChannels) -> Rgba8 {
    let rgb = read_rgb8(pixel, channels);
    Rgba8 {
        r: rgb.r,
        g: rgb.g,
        b: rgb.b,
        a: match channels {
            PackedChannels::Rgb | PackedChannels::Bgr => 255,
            PackedChannels::Rgba | PackedChannels::Bgra => pixel[3],
        },
    }
}

pub fn read_pixel_value(pixel: &[u8], channels: PackedChannels) -> PixelValue {
    let rgba = read_rgba8(pixel, channels);
    match channels {
        PackedChannels::Rgb | PackedChannels::Bgr => PixelValue::rgb(rgba.r, rgba.g, rgba.b),
        PackedChannels::Rgba | PackedChannels::Bgra => {
            PixelValue::rgba(rgba.r, rgba.g, rgba.b, rgba.a)
        }
    }
}

pub fn write_rgb8(pixel: &mut [u8], channels: PackedChannels, rgb: Rgb8) {
    match channels {
        PackedChannels::Rgb | PackedChannels::Rgba => {
            pixel[0] = rgb.r;
            pixel[1] = rgb.g;
            pixel[2] = rgb.b;
        }
        PackedChannels::Bgr | PackedChannels::Bgra => {
            pixel[0] = rgb.b;
            pixel[1] = rgb.g;
            pixel[2] = rgb.r;
        }
    }
}

pub fn fill_rgba8_row(channels: PackedChannels, width: usize, row: &mut [u8], color: Rgba8) {
    let bpp = channels.bytes_per_pixel();
    let len = width.min(row.len() / bpp);
    if len == 0 {
        return;
    }
    if matches!(channels, PackedChannels::Rgba | PackedChannels::Bgra) {
        let pattern = packed_rgba_pattern(channels, color);
        fill_packed4_pattern_row(len, row, pattern);
        return;
    }
    let mut pixel = [0u8; 4];
    write_rgba8(&mut pixel[..bpp], channels, color);
    for chunk in row.chunks_exact_mut(bpp).take(len) {
        chunk.copy_from_slice(&pixel[..bpp]);
    }
}

pub fn fill_packed4_pattern_row(width: usize, row: &mut [u8], pattern: [u8; 4]) {
    let len = width.min(row.len() / 4);
    if len == 0 {
        return;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let mut x = neon::fill_packed4_row(len, row, pattern);
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    let mut x = x86::fill_packed4_row(len, row, pattern);
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    )))]
    let mut x = 0usize;
    while x < len {
        let start = x * 4;
        row[start..start + 4].copy_from_slice(&pattern);
        x += 1;
    }
}

pub fn fill_u8_row(width: usize, row: &mut [u8], value: u8) {
    let len = width.min(row.len());
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let start = neon::fill_u8_row(len, row, value);
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    let start = x86::fill_u8_row(len, row, value);
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    )))]
    let start = 0usize;
    row[start..len].fill(value);
}

pub fn copy_u8_row(width: usize, src: &[u8], dst: &mut [u8]) -> EidosResult<usize> {
    let src = row_prefix(
        src,
        width,
        "u8 copy source row is shorter than visible width",
    )?;
    let dst = row_prefix_mut(
        dst,
        width,
        "u8 copy destination row is shorter than visible width",
    )?;
    dst.copy_from_slice(src);
    Ok(width)
}

pub fn copy_packed_row(
    channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> EidosResult<usize> {
    let bpp = channels.bytes_per_pixel();
    let src = packed_row_prefix(
        src,
        width,
        bpp,
        "packed copy source row is shorter than visible width",
    )?;
    let dst = packed_row_prefix_mut(
        dst,
        width,
        bpp,
        "packed copy destination row is shorter than visible width",
    )?;
    dst.copy_from_slice(src);
    Ok(width)
}

pub fn sparse_apply_mask_row(src: &[u8], dst: &mut [u8], value: u8) -> u32 {
    let len = src.len().min(dst.len());
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if let Some(changed) = neon::sparse_apply_mask_row(&src[..len], &mut dst[..len], value) {
            return changed;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if let Some(changed) = x86::sparse_apply_mask_row(&src[..len], &mut dst[..len], value) {
            return changed;
        }
    }
    sparse_apply_mask_row_scalar(&src[..len], &mut dst[..len], value)
}

pub fn saturating_sub_constant_u8_row(width: usize, row: &mut [u8], value: u8) {
    let len = width.min(row.len());
    if value == 0 {
        return;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let start = neon::saturating_sub_constant_u8_row(&mut row[..len], value);
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    let start = x86::saturating_sub_constant_u8_row(&mut row[..len], value);
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    )))]
    let start = 0usize;
    saturating_sub_constant_u8_row_scalar(&mut row[start..len], value);
}

pub fn masked_saturating_add_else_sub_u8_row(
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    add_value: u8,
    sub_value: u8,
) {
    let len = width.min(mask.len()).min(row.len());
    if len == 0 {
        return;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let start = neon::masked_saturating_add_else_sub_u8_row(
        &mask[..len],
        &mut row[..len],
        add_value,
        sub_value,
    );
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    let start = x86::masked_saturating_add_else_sub_u8_row(
        &mask[..len],
        &mut row[..len],
        add_value,
        sub_value,
    );
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    )))]
    let start = 0usize;
    masked_saturating_add_else_sub_u8_row_scalar(
        &mask[start..len],
        &mut row[start..len],
        add_value,
        sub_value,
    );
}

#[inline(always)]
fn packed_rgba_pattern(channels: PackedChannels, color: Rgba8) -> [u8; 4] {
    match channels {
        PackedChannels::Rgba => [color.r, color.g, color.b, color.a],
        PackedChannels::Bgra => [color.b, color.g, color.r, color.a],
        PackedChannels::Rgb | PackedChannels::Bgr => {
            unreachable!("packed4 pattern requires RGBA/BGRA")
        }
    }
}

pub fn write_rgba8(pixel: &mut [u8], channels: PackedChannels, rgba: Rgba8) {
    write_rgb8(
        pixel,
        channels,
        Rgb8 {
            r: rgba.r,
            g: rgba.g,
            b: rgba.b,
        },
    );
    if matches!(channels, PackedChannels::Rgba | PackedChannels::Bgra) {
        pixel[3] = rgba.a;
    }
}

pub fn write_pixel_value(pixel: &mut [u8], channels: PackedChannels, value: PixelValue) {
    write_rgb8(
        pixel,
        channels,
        Rgb8 {
            r: value.r,
            g: value.g,
            b: value.b,
        },
    );
    if let (Some(alpha), PackedChannels::Rgba | PackedChannels::Bgra) = (value.a, channels) {
        pixel[3] = alpha;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PackedChannelOffsets {
    pub r: usize,
    pub g: usize,
    pub b: usize,
    pub a: Option<usize>,
    pub channel_count: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PackedChannelStats {
    pub channel_count: usize,
    pub count: u64,
    pub sum: [u64; 4],
    pub sum_sq: [u64; 4],
    pub min: [u8; 4],
    pub max: [u8; 4],
}

#[inline(always)]
pub fn packed_channel_offsets(channels: PackedChannels) -> PackedChannelOffsets {
    match channels {
        PackedChannels::Rgb => PackedChannelOffsets {
            r: 0,
            g: 1,
            b: 2,
            a: None,
            channel_count: 3,
        },
        PackedChannels::Bgr => PackedChannelOffsets {
            r: 2,
            g: 1,
            b: 0,
            a: None,
            channel_count: 3,
        },
        PackedChannels::Rgba => PackedChannelOffsets {
            r: 0,
            g: 1,
            b: 2,
            a: Some(3),
            channel_count: 4,
        },
        PackedChannels::Bgra => PackedChannelOffsets {
            r: 2,
            g: 1,
            b: 0,
            a: Some(3),
            channel_count: 4,
        },
    }
}

#[inline(always)]
pub fn packed_channel_offset(
    channels: PackedChannels,
    channel: PackedColorChannel,
) -> Option<usize> {
    let offsets = packed_channel_offsets(channels);
    match channel {
        PackedColorChannel::Red => Some(offsets.r),
        PackedColorChannel::Green => Some(offsets.g),
        PackedColorChannel::Blue => Some(offsets.b),
        PackedColorChannel::Alpha => offsets.a,
    }
}

pub fn packed_channel_row(
    channels: PackedChannels,
    channel: PackedColorChannel,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> EidosResult<usize> {
    let len = width.min(dst.len());
    if let Some(offset) = packed_channel_offset(channels, channel) {
        let bpp = channels.bytes_per_pixel();
        let required = len
            .checked_mul(bpp)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "packed channel row byte count overflowed",
            })?;
        let src = src
            .get(..required)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "packed channel source row is shorter than visible width",
            })?;
        for (pixel, dst) in src.chunks_exact(bpp).zip(dst.iter_mut()).take(len) {
            *dst = pixel[offset];
        }
    } else {
        dst.iter_mut().take(len).for_each(|dst| *dst = 255);
    }
    Ok(len)
}

pub fn packed_channel_range_mask_row(
    channels: PackedChannels,
    channel: PackedColorChannel,
    min: u8,
    max: u8,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> EidosResult<usize> {
    let len = width.min(dst.len());
    if let Some(offset) = packed_channel_offset(channels, channel) {
        let bpp = channels.bytes_per_pixel();
        let required = len
            .checked_mul(bpp)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "packed channel range mask row byte count overflowed",
            })?;
        let src = src
            .get(..required)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "packed channel range mask source row is shorter than visible width",
            })?;
        for (pixel, dst) in src.chunks_exact(bpp).zip(dst.iter_mut()).take(len) {
            let value = pixel[offset];
            *dst = 0u8.wrapping_sub((min <= value && value <= max) as u8);
        }
    } else {
        let value = 255;
        let mask = 0u8.wrapping_sub((min <= value && value <= max) as u8);
        dst.iter_mut().take(len).for_each(|dst| *dst = mask);
    }
    Ok(len)
}

pub fn packed_channel_histogram_rows(
    channels: PackedChannels,
    width: usize,
    src: VisibleRows<'_>,
    histogram: &mut [[u32; 256]; 4],
) -> EidosResult<u64> {
    let bpp = channels.bytes_per_pixel();
    let offsets = packed_channel_offsets(channels);
    let mut count = 0u64;
    for y in 0..src.len() {
        let Some(row) = src.row(y) else {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "packed channel histogram source row is outside frame data",
            });
        };
        for pixel in row.data().chunks_exact(bpp).take(width) {
            count = count.saturating_add(1);
            histogram[0][pixel[offsets.r] as usize] =
                histogram[0][pixel[offsets.r] as usize].saturating_add(1);
            histogram[1][pixel[offsets.g] as usize] =
                histogram[1][pixel[offsets.g] as usize].saturating_add(1);
            histogram[2][pixel[offsets.b] as usize] =
                histogram[2][pixel[offsets.b] as usize].saturating_add(1);
            if let Some(a) = offsets.a {
                histogram[3][pixel[a] as usize] = histogram[3][pixel[a] as usize].saturating_add(1);
            }
        }
    }
    Ok(count)
}

pub fn packed_channel_joint_histogram_rows(
    channels: PackedChannels,
    width: usize,
    src: VisibleRows<'_>,
    bins: &mut [u32],
) -> EidosResult<()> {
    if bins.len() != 256 * 256 {
        return Err(EidosError::OperationFailed {
            context: "eidos-frame::packed_channel_joint_histogram_rows".to_owned(),
            reason: "joint histogram requires 256x256 bins".to_owned(),
        });
    }
    let bpp = channels.bytes_per_pixel();
    let offsets = packed_channel_offsets(channels);
    for y in 0..src.len() {
        let Some(row) = src.row(y) else {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "packed channel joint histogram source row is outside frame data",
            });
        };
        for pixel in row.data().chunks_exact(bpp).take(width) {
            let bin = pixel[offsets.r] as usize * 256 + pixel[offsets.g] as usize;
            bins[bin] = bins[bin].saturating_add(1);
        }
    }
    Ok(())
}

pub fn packed_channel_stats_rows(
    channels: PackedChannels,
    width: usize,
    src: VisibleRows<'_>,
) -> EidosResult<PackedChannelStats> {
    let bpp = channels.bytes_per_pixel();
    let offsets = packed_channel_offsets(channels);
    let mut count = 0u64;
    let mut sum = [0u64; 4];
    let mut sum_sq = [0u64; 4];
    let mut min = [u8::MAX; 4];
    let mut max = [u8::MIN; 4];
    for y in 0..src.len() {
        let Some(row) = src.row(y) else {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "packed channel stats source row is outside frame data",
            });
        };
        for pixel in row.data().chunks_exact(bpp).take(width) {
            count = count.saturating_add(1);
            update_channel_stats(
                0,
                pixel[offsets.r],
                &mut sum,
                &mut sum_sq,
                &mut min,
                &mut max,
            );
            update_channel_stats(
                1,
                pixel[offsets.g],
                &mut sum,
                &mut sum_sq,
                &mut min,
                &mut max,
            );
            update_channel_stats(
                2,
                pixel[offsets.b],
                &mut sum,
                &mut sum_sq,
                &mut min,
                &mut max,
            );
            if let Some(a) = offsets.a {
                update_channel_stats(3, pixel[a], &mut sum, &mut sum_sq, &mut min, &mut max);
            }
        }
    }
    if count == 0 {
        min = [0; 4];
    }
    Ok(PackedChannelStats {
        channel_count: offsets.channel_count,
        count,
        sum,
        sum_sq,
        min,
        max,
    })
}

#[inline(always)]
fn update_channel_stats(
    channel: usize,
    value: u8,
    sum: &mut [u64; 4],
    sum_sq: &mut [u64; 4],
    min: &mut [u8; 4],
    max: &mut [u8; 4],
) {
    let value_u64 = value as u64;
    sum[channel] = sum[channel].saturating_add(value_u64);
    sum_sq[channel] = sum_sq[channel].saturating_add(value_u64 * value_u64);
    min[channel] = min[channel].min(value);
    max[channel] = max[channel].max(value);
}

/// Returns Rec.601 luma using the truncating fixed-point policy used by
/// derived-luma CV paths.
pub fn rgb8_luma(rgb: Rgb8) -> u8 {
    packed_luma_rgb(rgb.r, rgb.g, rgb.b)
}

pub fn packed_luma(pixel: &[u8], channels: PackedChannels) -> u8 {
    rgb8_luma(read_rgb8(pixel, channels))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LumaDifferenceMode {
    Absolute,
    CurrentBrighter,
    CurrentDarker,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinaryMaskCombineMode {
    And,
    Or,
    Xor,
    Subtract,
    Replace,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinaryMorphology3x3Mode {
    Dilate,
    Erode,
    Gradient,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GrayscaleMorphology3x3Mode {
    Max,
    Min,
    Gradient,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GrayscaleArithmeticMode {
    AbsDiff,
    SaturatingAdd,
    SaturatingSubtract,
    Min,
    Max,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gradient3x3MagnitudeMode {
    Sobel,
    Prewitt,
    Scharr,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BorderRowPolicy {
    Clamp,
    Constant(u8),
    Reflect,
    Replicate,
    Skip,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BorderSample {
    Index(usize),
    Constant(u8),
    Skip,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Neighborhood3x3U8 {
    pub values: [u8; 9],
}

impl Neighborhood3x3U8 {
    #[inline(always)]
    pub fn top_left(self) -> u8 {
        self.values[0]
    }

    #[inline(always)]
    pub fn top(self) -> u8 {
        self.values[1]
    }

    #[inline(always)]
    pub fn top_right(self) -> u8 {
        self.values[2]
    }

    #[inline(always)]
    pub fn middle_left(self) -> u8 {
        self.values[3]
    }

    #[inline(always)]
    pub fn center(self) -> u8 {
        self.values[4]
    }

    #[inline(always)]
    pub fn middle_right(self) -> u8 {
        self.values[5]
    }

    #[inline(always)]
    pub fn bottom_left(self) -> u8 {
        self.values[6]
    }

    #[inline(always)]
    pub fn bottom(self) -> u8 {
        self.values[7]
    }

    #[inline(always)]
    pub fn bottom_right(self) -> u8 {
        self.values[8]
    }
}

pub fn border_sample_1d(policy: BorderRowPolicy, coord: isize, len: usize) -> BorderSample {
    if len == 0 {
        return match policy {
            BorderRowPolicy::Constant(value) => BorderSample::Constant(value),
            BorderRowPolicy::Clamp
            | BorderRowPolicy::Reflect
            | BorderRowPolicy::Replicate
            | BorderRowPolicy::Skip => BorderSample::Skip,
        };
    }
    if (0..len as isize).contains(&coord) {
        return BorderSample::Index(coord as usize);
    }
    match policy {
        BorderRowPolicy::Clamp | BorderRowPolicy::Replicate => {
            BorderSample::Index(coord.clamp(0, len.saturating_sub(1) as isize) as usize)
        }
        BorderRowPolicy::Constant(value) => BorderSample::Constant(value),
        BorderRowPolicy::Reflect => BorderSample::Index(reflect_border_index(coord, len)),
        BorderRowPolicy::Skip => BorderSample::Skip,
    }
}

pub fn border_index_1d(policy: BorderRowPolicy, coord: isize, len: usize) -> Option<usize> {
    match border_sample_1d(policy, coord, len) {
        BorderSample::Index(index) => Some(index),
        BorderSample::Constant(_) | BorderSample::Skip => None,
    }
}

pub fn border_value_u8(policy: BorderRowPolicy, coord: isize, row: &[u8]) -> Option<u8> {
    match border_sample_1d(policy, coord, row.len()) {
        BorderSample::Index(index) => row.get(index).copied(),
        BorderSample::Constant(value) => Some(value),
        BorderSample::Skip => None,
    }
}

fn reflect_border_index(coord: isize, len: usize) -> usize {
    if len <= 1 {
        return 0;
    }
    let period = (len as isize - 1) * 2;
    let mut value = coord.rem_euclid(period);
    if value >= len as isize {
        value = period - value;
    }
    value as usize
}

pub fn neighborhood_3x3_u8_clamp(
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    x: usize,
    len: usize,
) -> Option<Neighborhood3x3U8> {
    if len == 0 || x >= len || row0.len() < len || row1.len() < len || row2.len() < len {
        return None;
    }
    let left = x.saturating_sub(1);
    let right = (x + 1).min(len - 1);
    Some(Neighborhood3x3U8 {
        values: [
            row0[left],
            row0[x],
            row0[right],
            row1[left],
            row1[x],
            row1[right],
            row2[left],
            row2[x],
            row2[right],
        ],
    })
}

#[inline(always)]
pub fn packed_rgb_offsets(channels: PackedChannels) -> (usize, usize, usize) {
    match channels {
        PackedChannels::Rgb | PackedChannels::Rgba => (0, 1, 2),
        PackedChannels::Bgr | PackedChannels::Bgra => (2, 1, 0),
    }
}

/// Returns Rec.601 luma using `(77r + 150g + 29b) >> 8`.
#[inline(always)]
pub fn packed_luma_rgb(r: u8, g: u8, b: u8) -> u8 {
    (packed_luma_sum(r, g, b) >> 8) as u8
}

/// Returns rounded Rec.601 luma using `(77r + 150g + 29b + 128) >> 8`.
///
/// Color conversion uses this policy where user-facing coefficient selection
/// expects nearest integer rounding instead of the truncating CV row policy.
#[inline(always)]
pub fn packed_luma_rgb_rounded(r: u8, g: u8, b: u8) -> u8 {
    ((packed_luma_sum(r, g, b) + LUMA_ROUND_NEAREST) >> LUMA_SHIFT) as u8
}

/// Returns the unshifted Rec.601 weighted luma sum `77r + 150g + 29b`.
///
/// Threshold-style kernels use this to compare against `level << 8` without
/// changing edge behavior through an intermediate rounded or truncated luma.
#[inline(always)]
pub fn packed_luma_sum(r: u8, g: u8, b: u8) -> u16 {
    LUMA_R[r as usize] + LUMA_G[g as usize] + LUMA_B[b as usize]
}

#[inline(always)]
pub fn packed_luma_fast(pixel: &[u8], offsets: (usize, usize, usize)) -> u8 {
    packed_luma_rgb(pixel[offsets.0], pixel[offsets.1], pixel[offsets.2])
}

pub fn packed_luma_row(channels: PackedChannels, width: usize, src: &[u8], dst: &mut [u8]) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::packed_luma_row(channels, width, src, dst) {
            return;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::packed_luma_row(channels, width, src, dst) {
            return;
        }
    }
    match channels {
        PackedChannels::Rgb => packed_luma_row_layout::<3, 0, 1, 2>(width, src, dst),
        PackedChannels::Bgr => packed_luma_row_layout::<3, 2, 1, 0>(width, src, dst),
        PackedChannels::Rgba => packed_luma_row_layout::<4, 0, 1, 2>(width, src, dst),
        PackedChannels::Bgra => packed_luma_row_layout::<4, 2, 1, 0>(width, src, dst),
    }
}

pub fn threshold_packed_luma_row(
    channels: PackedChannels,
    level: u8,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width
        .min(dst.len())
        .min(src.len() / channels.bytes_per_pixel());
    if level == 0 {
        dst[..len].fill(255);
        return;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::threshold_packed_luma_row(channels, level, len, src, dst) {
            return;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::threshold_packed_luma_row(channels, level, len, src, dst) {
            return;
        }
    }
    match channels {
        PackedChannels::Rgb => threshold_packed_luma_row_layout::<3, 0, 1, 2>(level, len, src, dst),
        PackedChannels::Bgr => threshold_packed_luma_row_layout::<3, 2, 1, 0>(level, len, src, dst),
        PackedChannels::Rgba => {
            threshold_packed_luma_row_layout::<4, 0, 1, 2>(level, len, src, dst)
        }
        PackedChannels::Bgra => {
            threshold_packed_luma_row_layout::<4, 2, 1, 0>(level, len, src, dst)
        }
    }
}

pub fn threshold_luma_native_row(level: u8, src: &[u8], dst: &mut [u8]) {
    let len = src.len().min(dst.len());
    if level == 0 {
        dst[..len].fill(255);
        return;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::threshold_luma_native_row(level, &src[..len], &mut dst[..len]) {
            return;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::threshold_luma_native_row(level, &src[..len], &mut dst[..len]) {
            return;
        }
    }
    threshold_luma_native_row_scalar(level, &src[..len], &mut dst[..len]);
}

pub fn threshold_luma_strided_row(
    level: u8,
    stride: usize,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    if stride == 0 {
        return;
    }
    let len = width.min(dst.len()).min(src.len() / stride);
    if level == 0 {
        dst[..len].fill(255);
        return;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::threshold_luma_strided_row(level, stride, len, src, &mut dst[..len]) {
            return;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::threshold_luma_strided_row(level, stride, len, src, &mut dst[..len]) {
            return;
        }
    }
    threshold_luma_strided_row_scalar(level, stride, len, src, &mut dst[..len]);
}

pub fn range_mask_u8_row(
    min_value: u8,
    max_value: u8,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> EidosResult<usize> {
    let len = width.min(dst.len());
    let src = src.get(..len).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "u8 range mask source row is shorter than visible width",
    })?;
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let start = neon::range_mask_u8_row(min_value, max_value, src, &mut dst[..len]);
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    let start = x86::range_mask_u8_row(min_value, max_value, src, &mut dst[..len]);
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    )))]
    let start = 0usize;
    for (src, dst) in src[start..].iter().zip(dst[start..].iter_mut()) {
        *dst = 0u8.wrapping_sub((min_value <= *src && *src <= max_value) as u8);
    }
    Ok(len)
}

pub fn range_mask_strided_u8_row(
    min_value: u8,
    max_value: u8,
    stride: usize,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> EidosResult<usize> {
    if stride == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "strided range mask row stride must be non-zero",
        });
    }
    let len = width.min(dst.len());
    let required = len
        .saturating_sub(1)
        .checked_mul(stride)
        .and_then(|last| last.checked_add(1))
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "strided range mask row byte count overflowed",
        })?;
    let src = src
        .get(..required)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "strided range mask source row is shorter than visible width",
        })?;
    for (src, dst) in src.iter().step_by(stride).zip(dst.iter_mut()).take(len) {
        *dst = 0u8.wrapping_sub((min_value <= *src && *src <= max_value) as u8);
    }
    Ok(len)
}

pub fn equal_mask_u8_row(
    value: u8,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> EidosResult<usize> {
    let len = width.min(dst.len());
    let src = src.get(..len).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "u8 equality mask source row is shorter than visible width",
    })?;
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let start = neon::equal_mask_u8_row(value, src, &mut dst[..len]);
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    let start = x86::equal_mask_u8_row(value, src, &mut dst[..len]);
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    )))]
    let start = 0usize;
    for (src, dst) in src[start..].iter().zip(dst[start..].iter_mut()) {
        *dst = 0u8.wrapping_sub((*src == value) as u8);
    }
    Ok(len)
}

pub fn greater_than_mask_u8_row(
    threshold: u8,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> EidosResult<usize> {
    let len = width.min(dst.len());
    let src = src.get(..len).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "u8 greater-than mask source row is shorter than visible width",
    })?;
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let start = neon::greater_than_mask_u8_row(threshold, src, &mut dst[..len]);
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    let start = x86::greater_than_mask_u8_row(threshold, src, &mut dst[..len]);
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    )))]
    let start = 0usize;
    for (src, dst) in src[start..].iter().zip(dst[start..].iter_mut()) {
        *dst = 0u8.wrapping_sub((*src > threshold) as u8);
    }
    Ok(len)
}

pub fn abs_diff_u8_row(width: usize, lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> EidosResult<usize> {
    binary_u8_row(
        width,
        lhs,
        rhs,
        dst,
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        neon::abs_diff_u8_row,
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        x86::abs_diff_u8_row,
        #[cfg(not(any(
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
            all(feature = "neon", target_arch = "aarch64")
        )))]
        zero_binary_u8_row,
        |lhs, rhs| lhs.abs_diff(rhs),
        "absdiff",
    )
}

pub fn saturating_add_u8_row(
    width: usize,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) -> EidosResult<usize> {
    binary_u8_row(
        width,
        lhs,
        rhs,
        dst,
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        neon::saturating_add_u8_row,
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        x86::saturating_add_u8_row,
        #[cfg(not(any(
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
            all(feature = "neon", target_arch = "aarch64")
        )))]
        zero_binary_u8_row,
        |lhs, rhs| lhs.saturating_add(rhs),
        "saturating add",
    )
}

pub fn saturating_sub_u8_row(
    width: usize,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) -> EidosResult<usize> {
    binary_u8_row(
        width,
        lhs,
        rhs,
        dst,
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        neon::saturating_sub_u8_row,
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        x86::saturating_sub_u8_row,
        #[cfg(not(any(
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
            all(feature = "neon", target_arch = "aarch64")
        )))]
        zero_binary_u8_row,
        |lhs, rhs| lhs.saturating_sub(rhs),
        "saturating subtract",
    )
}

pub fn min_u8_row(width: usize, lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> EidosResult<usize> {
    binary_u8_row(
        width,
        lhs,
        rhs,
        dst,
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        neon::min_u8_row,
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        x86::min_u8_row,
        #[cfg(not(any(
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
            all(feature = "neon", target_arch = "aarch64")
        )))]
        zero_binary_u8_row,
        u8::min,
        "min",
    )
}

pub fn max_u8_row(width: usize, lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> EidosResult<usize> {
    binary_u8_row(
        width,
        lhs,
        rhs,
        dst,
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        neon::max_u8_row,
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        x86::max_u8_row,
        #[cfg(not(any(
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
            all(feature = "neon", target_arch = "aarch64")
        )))]
        zero_binary_u8_row,
        u8::max,
        "max",
    )
}

pub fn clamp_u8_row(
    width: usize,
    low: u8,
    high: u8,
    src: &[u8],
    dst: &mut [u8],
) -> EidosResult<usize> {
    let len = width.min(dst.len());
    let src = src.get(..len).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "u8 clamp source row is shorter than visible width",
    })?;
    let (low, high) = if low <= high {
        (low, high)
    } else {
        (high, low)
    };
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let start = neon::clamp_u8_row(low, high, src, &mut dst[..len]);
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    let start = x86::clamp_u8_row(low, high, src, &mut dst[..len]);
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    )))]
    let start = 0usize;
    for (src, dst) in src[start..].iter().copied().zip(dst[start..].iter_mut()) {
        *dst = src.clamp(low, high);
    }
    Ok(len)
}

pub fn min_max_u8_row(width: usize, src: &[u8]) -> EidosResult<Option<(u8, u8)>> {
    let src = src.get(..width).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "u8 min/max source row is shorter than visible width",
    })?;
    if src.is_empty() {
        return Ok(None);
    }
    let mut min_value = u8::MAX;
    let mut max_value = u8::MIN;
    for value in src.iter().copied() {
        min_value = min_value.min(value);
        max_value = max_value.max(value);
    }
    Ok(Some((min_value, max_value)))
}

pub fn min_max_strided_u8_row(
    stride: usize,
    width: usize,
    src: &[u8],
) -> EidosResult<Option<(u8, u8)>> {
    if stride == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "strided min/max row stride must be non-zero",
        });
    }
    if width == 0 {
        return Ok(None);
    }
    let required = width
        .saturating_sub(1)
        .checked_mul(stride)
        .and_then(|last| last.checked_add(1))
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "strided min/max row byte count overflowed",
        })?;
    let src = src
        .get(..required)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "strided min/max source row is shorter than visible width",
        })?;
    let mut min_value = u8::MAX;
    let mut max_value = u8::MIN;
    for value in src.iter().step_by(stride).take(width).copied() {
        min_value = min_value.min(value);
        max_value = max_value.max(value);
    }
    Ok(Some((min_value, max_value)))
}

pub fn unpack_u8_to_u16_row(width: usize, src: &[u8], dst: &mut [u16]) -> EidosResult<usize> {
    let len = width.min(dst.len());
    let src = src.get(..len).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "u8 to u16 unpack source row is shorter than visible width",
    })?;
    for (src, dst) in src.iter().zip(dst.iter_mut()).take(len) {
        *dst = u16::from(*src);
    }
    Ok(len)
}

pub fn unpack_u8_to_i16_row(width: usize, src: &[u8], dst: &mut [i16]) -> EidosResult<usize> {
    let len = width.min(dst.len());
    let src = src.get(..len).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "u8 to i16 unpack source row is shorter than visible width",
    })?;
    for (src, dst) in src.iter().zip(dst.iter_mut()).take(len) {
        *dst = i16::from(*src);
    }
    Ok(len)
}

pub fn pack_u16_to_u8_saturating_row(
    width: usize,
    src: &[u16],
    dst: &mut [u8],
) -> EidosResult<usize> {
    let len = width.min(dst.len());
    let src = src.get(..len).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "u16 to u8 pack source row is shorter than visible width",
    })?;
    for (src, dst) in src.iter().zip(dst.iter_mut()).take(len) {
        *dst = (*src).min(255) as u8;
    }
    Ok(len)
}

pub fn pack_i16_to_u8_saturating_row(
    width: usize,
    src: &[i16],
    dst: &mut [u8],
) -> EidosResult<usize> {
    let len = width.min(dst.len());
    let src = src.get(..len).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "i16 to u8 pack source row is shorter than visible width",
    })?;
    for (src, dst) in src.iter().zip(dst.iter_mut()).take(len) {
        *dst = (*src).clamp(0, 255) as u8;
    }
    Ok(len)
}

#[inline]
pub fn binary_mask_bit_row_len(width: usize) -> EidosResult<usize> {
    width
        .checked_add(7)
        .map(|width| width / 8)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "binary mask bit row byte count overflowed",
        })
}

pub fn pack_binary_mask_bits_row(width: usize, src: &[u8], dst: &mut [u8]) -> EidosResult<usize> {
    let byte_len = binary_mask_bit_row_len(width)?;
    let src = src.get(..width).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "binary mask bit-pack source row is shorter than visible width",
    })?;
    let dst = dst
        .get_mut(..byte_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "binary mask bit-pack destination row is shorter than packed width",
        })?;
    dst.fill(0);
    for (x, value) in src.iter().copied().enumerate() {
        if value != 0 {
            dst[x >> 3] |= 1 << (x & 7);
        }
    }
    Ok(byte_len)
}

pub fn unpack_binary_mask_bits_row(width: usize, src: &[u8], dst: &mut [u8]) -> EidosResult<usize> {
    let byte_len = binary_mask_bit_row_len(width)?;
    let src = src
        .get(..byte_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "binary mask bit-unpack source row is shorter than packed width",
        })?;
    let dst = dst
        .get_mut(..width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "binary mask bit-unpack destination row is shorter than visible width",
        })?;
    for (x, dst) in dst.iter_mut().enumerate() {
        let bit = (src[x >> 3] >> (x & 7)) & 1;
        *dst = 0u8.wrapping_sub(bit);
    }
    Ok(width)
}

pub fn prefix_sum_u8_row(width: usize, src: &[u8], dst: &mut [u32]) -> EidosResult<u32> {
    let src = src.get(..width).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "u8 prefix-sum source row is shorter than visible width",
    })?;
    let prefix_len = width
        .checked_add(1)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "u8 prefix-sum row length overflowed",
        })?;
    let dst = dst
        .get_mut(..prefix_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "u8 prefix-sum destination row is shorter than width plus sentinel",
        })?;
    let mut sum = 0u32;
    dst[0] = 0;
    for (x, value) in src.iter().copied().enumerate() {
        sum = sum.saturating_add(u32::from(value));
        dst[x + 1] = sum;
    }
    Ok(sum)
}

pub fn prefix_sum_u8_square_row(
    width: usize,
    src: &[u8],
    sums: &mut [u32],
    squared_sums: &mut [u64],
) -> EidosResult<(u32, u64)> {
    let src = src.get(..width).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "u8 square prefix-sum source row is shorter than visible width",
    })?;
    let prefix_len = width
        .checked_add(1)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "u8 square prefix-sum row length overflowed",
        })?;
    let sums = sums
        .get_mut(..prefix_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "u8 square prefix-sum destination row is shorter than width plus sentinel",
        })?;
    let squared_sums =
        squared_sums
            .get_mut(..prefix_len)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "u8 square prefix-sum squared destination row is shorter than width plus sentinel",
            })?;
    let mut sum = 0u32;
    let mut squared_sum = 0u64;
    sums[0] = 0;
    squared_sums[0] = 0;
    for (x, value) in src.iter().copied().enumerate() {
        let value_u32 = u32::from(value);
        sum = sum.saturating_add(value_u32);
        squared_sum = squared_sum.saturating_add(u64::from(value_u32 * value_u32));
        sums[x + 1] = sum;
        squared_sums[x + 1] = squared_sum;
    }
    Ok((sum, squared_sum))
}

pub fn sliding_window_sum_u32_row(
    width: usize,
    radius: usize,
    src: &[u32],
    dst: &mut [u32],
) -> EidosResult<usize> {
    let src = src.get(..width).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "u32 sliding-window source row is shorter than visible width",
    })?;
    let dst = dst
        .get_mut(..width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "u32 sliding-window destination row is shorter than visible width",
        })?;
    if width == 0 {
        return Ok(0);
    }
    let mut x_min = 0usize;
    let mut x_max = radius.min(width - 1);
    let mut sum = 0u32;
    for value in &src[x_min..=x_max] {
        sum = sum.saturating_add(*value);
    }
    for x in 0..width {
        dst[x] = sum;
        if x + 1 < width {
            let next_x_min = (x + 1).saturating_sub(radius);
            let next_x_max = (x + 1).saturating_add(radius).min(width - 1);
            while x_min < next_x_min {
                sum = sum.saturating_sub(src[x_min]);
                x_min += 1;
            }
            while x_max < next_x_max {
                x_max += 1;
                sum = sum.saturating_add(src[x_max]);
            }
        }
    }
    Ok(width)
}

pub fn sliding_window_sum_u32_u64_row(
    width: usize,
    radius: usize,
    sums: &[u32],
    squared_sums: &[u64],
    sum_dst: &mut [u32],
    squared_sum_dst: &mut [u64],
) -> EidosResult<usize> {
    let sums = sums
        .get(..width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "u32/u64 sliding-window sum source row is shorter than visible width",
        })?;
    let squared_sums = squared_sums
        .get(..width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "u32/u64 sliding-window squared source row is shorter than visible width",
        })?;
    let sum_dst = sum_dst
        .get_mut(..width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "u32/u64 sliding-window sum destination row is shorter than visible width",
        })?;
    let squared_sum_dst = squared_sum_dst.get_mut(..width).ok_or(
        EidosError::InvalidFrameDescriptor {
            reason: "u32/u64 sliding-window squared destination row is shorter than visible width",
        },
    )?;
    if width == 0 {
        return Ok(0);
    }
    let mut x_min = 0usize;
    let mut x_max = radius.min(width - 1);
    let mut sum = 0u32;
    let mut squared_sum = 0u64;
    for x in x_min..=x_max {
        sum = sum.saturating_add(sums[x]);
        squared_sum = squared_sum.saturating_add(squared_sums[x]);
    }
    for x in 0..width {
        sum_dst[x] = sum;
        squared_sum_dst[x] = squared_sum;
        if x + 1 < width {
            let next_x_min = (x + 1).saturating_sub(radius);
            let next_x_max = (x + 1).saturating_add(radius).min(width - 1);
            while x_min < next_x_min {
                sum = sum.saturating_sub(sums[x_min]);
                squared_sum = squared_sum.saturating_sub(squared_sums[x_min]);
                x_min += 1;
            }
            while x_max < next_x_max {
                x_max += 1;
                sum = sum.saturating_add(sums[x_max]);
                squared_sum = squared_sum.saturating_add(squared_sums[x_max]);
            }
        }
    }
    Ok(width)
}

pub fn luma_strided_row(stride: usize, width: usize, src: &[u8], dst: &mut [u8]) {
    if stride == 0 {
        return;
    }
    let len = width.min(dst.len()).min(src.len() / stride);
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::luma_strided_row(stride, len, src, &mut dst[..len]) {
            return;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::luma_strided_row(stride, len, src, &mut dst[..len]) {
            return;
        }
    }
    luma_strided_row_scalar(stride, len, src, &mut dst[..len]);
}

pub fn difference_luma_native_mask_row(
    mode: LumaDifferenceMode,
    threshold: u8,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    let len = prev.len().min(current.len()).min(dst.len());
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::difference_luma_native_mask_row(
            mode,
            threshold,
            &prev[..len],
            &current[..len],
            &mut dst[..len],
        ) {
            return;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::difference_luma_native_mask_row(
            mode,
            threshold,
            &prev[..len],
            &current[..len],
            &mut dst[..len],
        ) {
            return;
        }
    }
    difference_luma_native_mask_row_scalar(
        mode,
        threshold,
        &prev[..len],
        &current[..len],
        &mut dst[..len],
    );
}

pub fn grayscale_arithmetic_native_row(
    mode: GrayscaleArithmeticMode,
    threshold: Option<u8>,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) {
    let len = lhs.len().min(rhs.len()).min(dst.len());
    if threshold == Some(0) {
        dst[..len].fill(255);
        return;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::grayscale_arithmetic_native_row(
            mode,
            threshold,
            &lhs[..len],
            &rhs[..len],
            &mut dst[..len],
        ) {
            return;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::grayscale_arithmetic_native_row(
            mode,
            threshold,
            &lhs[..len],
            &rhs[..len],
            &mut dst[..len],
        ) {
            return;
        }
    }
    grayscale_arithmetic_native_row_scalar(
        mode,
        threshold,
        &lhs[..len],
        &rhs[..len],
        &mut dst[..len],
    );
}

pub fn grayscale_arithmetic_strided_row(
    mode: GrayscaleArithmeticMode,
    threshold: Option<u8>,
    stride: usize,
    width: usize,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) {
    if stride == 0 {
        return;
    }
    let len = width
        .min(dst.len())
        .min(lhs.len() / stride)
        .min(rhs.len() / stride);
    if threshold == Some(0) {
        dst[..len].fill(255);
        return;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::grayscale_arithmetic_strided_row(
            mode,
            threshold,
            stride,
            len,
            lhs,
            rhs,
            &mut dst[..len],
        ) {
            return;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::grayscale_arithmetic_strided_row(
            mode,
            threshold,
            stride,
            len,
            lhs,
            rhs,
            &mut dst[..len],
        ) {
            return;
        }
    }
    grayscale_arithmetic_strided_row_scalar(
        mode,
        threshold,
        stride,
        len,
        lhs,
        rhs,
        &mut dst[..len],
    );
}

pub fn sum_abs_diff_native_row(prev: &[u8], current: &[u8]) -> u64 {
    let len = prev.len().min(current.len());
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if let Some(sum) = neon::sum_abs_diff_native_row(&prev[..len], &current[..len]) {
            return sum;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if let Some(sum) = x86::sum_abs_diff_native_row(&prev[..len], &current[..len]) {
            return sum;
        }
    }
    sum_abs_diff_native_row_scalar(&prev[..len], &current[..len])
}

pub fn sum_abs_diff_luma_strided_row(
    stride: usize,
    width: usize,
    prev: &[u8],
    current: &[u8],
) -> u64 {
    if stride == 0 {
        return 0;
    }
    let len = width.min(prev.len() / stride).min(current.len() / stride);
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if let Some(sum) = neon::sum_abs_diff_luma_strided_row(stride, len, prev, current) {
            return sum;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if let Some(sum) = x86::sum_abs_diff_luma_strided_row(stride, len, prev, current) {
            return sum;
        }
    }
    sum_abs_diff_luma_strided_row_scalar(stride, len, prev, current)
}

pub fn sum_abs_diff_packed_luma_row(
    channels: PackedChannels,
    width: usize,
    prev: &[u8],
    current: &[u8],
) -> u64 {
    let len = width
        .min(prev.len() / channels.bytes_per_pixel())
        .min(current.len() / channels.bytes_per_pixel());
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if let Some(sum) = neon::sum_abs_diff_packed_luma_row(channels, len, prev, current) {
            return sum;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if let Some(sum) = x86::sum_abs_diff_packed_luma_row(channels, len, prev, current) {
            return sum;
        }
    }
    match channels {
        PackedChannels::Rgb => {
            sum_abs_diff_packed_luma_row_layout::<3, 0, 1, 2>(len, prev, current)
        }
        PackedChannels::Bgr => {
            sum_abs_diff_packed_luma_row_layout::<3, 2, 1, 0>(len, prev, current)
        }
        PackedChannels::Rgba => {
            sum_abs_diff_packed_luma_row_layout::<4, 0, 1, 2>(len, prev, current)
        }
        PackedChannels::Bgra => {
            sum_abs_diff_packed_luma_row_layout::<4, 2, 1, 0>(len, prev, current)
        }
    }
}

pub fn sum_abs_diff_packed_luma_pair_row(
    prev_channels: PackedChannels,
    current_channels: PackedChannels,
    width: usize,
    prev: &[u8],
    current: &[u8],
) -> u64 {
    if prev_channels == current_channels {
        return sum_abs_diff_packed_luma_row(prev_channels, width, prev, current);
    }
    match (prev_channels, current_channels) {
        (PackedChannels::Rgb, PackedChannels::Bgr) => {
            sum_abs_diff_packed_luma_pair_row_layout::<3, 0, 1, 2, 3, 2, 1, 0>(width, prev, current)
        }
        (PackedChannels::Rgb, PackedChannels::Rgba) => {
            sum_abs_diff_packed_luma_pair_row_layout::<3, 0, 1, 2, 4, 0, 1, 2>(width, prev, current)
        }
        (PackedChannels::Rgb, PackedChannels::Bgra) => {
            sum_abs_diff_packed_luma_pair_row_layout::<3, 0, 1, 2, 4, 2, 1, 0>(width, prev, current)
        }
        (PackedChannels::Bgr, PackedChannels::Rgb) => {
            sum_abs_diff_packed_luma_pair_row_layout::<3, 2, 1, 0, 3, 0, 1, 2>(width, prev, current)
        }
        (PackedChannels::Bgr, PackedChannels::Rgba) => {
            sum_abs_diff_packed_luma_pair_row_layout::<3, 2, 1, 0, 4, 0, 1, 2>(width, prev, current)
        }
        (PackedChannels::Bgr, PackedChannels::Bgra) => {
            sum_abs_diff_packed_luma_pair_row_layout::<3, 2, 1, 0, 4, 2, 1, 0>(width, prev, current)
        }
        (PackedChannels::Rgba, PackedChannels::Rgb) => {
            sum_abs_diff_packed_luma_pair_row_layout::<4, 0, 1, 2, 3, 0, 1, 2>(width, prev, current)
        }
        (PackedChannels::Rgba, PackedChannels::Bgr) => {
            sum_abs_diff_packed_luma_pair_row_layout::<4, 0, 1, 2, 3, 2, 1, 0>(width, prev, current)
        }
        (PackedChannels::Rgba, PackedChannels::Bgra) => {
            sum_abs_diff_packed_luma_pair_row_layout::<4, 0, 1, 2, 4, 2, 1, 0>(width, prev, current)
        }
        (PackedChannels::Bgra, PackedChannels::Rgb) => {
            sum_abs_diff_packed_luma_pair_row_layout::<4, 2, 1, 0, 3, 0, 1, 2>(width, prev, current)
        }
        (PackedChannels::Bgra, PackedChannels::Bgr) => {
            sum_abs_diff_packed_luma_pair_row_layout::<4, 2, 1, 0, 3, 2, 1, 0>(width, prev, current)
        }
        (PackedChannels::Bgra, PackedChannels::Rgba) => {
            sum_abs_diff_packed_luma_pair_row_layout::<4, 2, 1, 0, 4, 0, 1, 2>(width, prev, current)
        }
        (PackedChannels::Rgb, PackedChannels::Rgb)
        | (PackedChannels::Bgr, PackedChannels::Bgr)
        | (PackedChannels::Rgba, PackedChannels::Rgba)
        | (PackedChannels::Bgra, PackedChannels::Bgra) => {
            sum_abs_diff_packed_luma_row(prev_channels, width, prev, current)
        }
    }
}

pub fn abs_diff_packed_luma_row(
    channels: PackedChannels,
    width: usize,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    let len = width
        .min(dst.len())
        .min(prev.len() / channels.bytes_per_pixel())
        .min(current.len() / channels.bytes_per_pixel());
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::abs_diff_packed_luma_row(channels, len, prev, current, &mut dst[..len]) {
            return;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::abs_diff_packed_luma_row(channels, len, prev, current, &mut dst[..len]) {
            return;
        }
    }
    match channels {
        PackedChannels::Rgb => {
            abs_diff_packed_luma_row_layout::<3, 0, 1, 2>(len, prev, current, dst)
        }
        PackedChannels::Bgr => {
            abs_diff_packed_luma_row_layout::<3, 2, 1, 0>(len, prev, current, dst)
        }
        PackedChannels::Rgba => {
            abs_diff_packed_luma_row_layout::<4, 0, 1, 2>(len, prev, current, dst)
        }
        PackedChannels::Bgra => {
            abs_diff_packed_luma_row_layout::<4, 2, 1, 0>(len, prev, current, dst)
        }
    }
}

pub fn abs_diff_packed_luma_pair_row(
    prev_channels: PackedChannels,
    current_channels: PackedChannels,
    width: usize,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    if prev_channels == current_channels {
        abs_diff_packed_luma_row(prev_channels, width, prev, current, dst);
        return;
    }
    match (prev_channels, current_channels) {
        (PackedChannels::Rgb, PackedChannels::Bgr) => {
            abs_diff_packed_luma_pair_row_layout::<3, 0, 1, 2, 3, 2, 1, 0>(
                width, prev, current, dst,
            )
        }
        (PackedChannels::Rgb, PackedChannels::Rgba) => {
            abs_diff_packed_luma_pair_row_layout::<3, 0, 1, 2, 4, 0, 1, 2>(
                width, prev, current, dst,
            )
        }
        (PackedChannels::Rgb, PackedChannels::Bgra) => {
            abs_diff_packed_luma_pair_row_layout::<3, 0, 1, 2, 4, 2, 1, 0>(
                width, prev, current, dst,
            )
        }
        (PackedChannels::Bgr, PackedChannels::Rgb) => {
            abs_diff_packed_luma_pair_row_layout::<3, 2, 1, 0, 3, 0, 1, 2>(
                width, prev, current, dst,
            )
        }
        (PackedChannels::Bgr, PackedChannels::Rgba) => {
            abs_diff_packed_luma_pair_row_layout::<3, 2, 1, 0, 4, 0, 1, 2>(
                width, prev, current, dst,
            )
        }
        (PackedChannels::Bgr, PackedChannels::Bgra) => {
            abs_diff_packed_luma_pair_row_layout::<3, 2, 1, 0, 4, 2, 1, 0>(
                width, prev, current, dst,
            )
        }
        (PackedChannels::Rgba, PackedChannels::Rgb) => {
            abs_diff_packed_luma_pair_row_layout::<4, 0, 1, 2, 3, 0, 1, 2>(
                width, prev, current, dst,
            )
        }
        (PackedChannels::Rgba, PackedChannels::Bgr) => {
            abs_diff_packed_luma_pair_row_layout::<4, 0, 1, 2, 3, 2, 1, 0>(
                width, prev, current, dst,
            )
        }
        (PackedChannels::Rgba, PackedChannels::Bgra) => {
            abs_diff_packed_luma_pair_row_layout::<4, 0, 1, 2, 4, 2, 1, 0>(
                width, prev, current, dst,
            )
        }
        (PackedChannels::Bgra, PackedChannels::Rgb) => {
            abs_diff_packed_luma_pair_row_layout::<4, 2, 1, 0, 3, 0, 1, 2>(
                width, prev, current, dst,
            )
        }
        (PackedChannels::Bgra, PackedChannels::Bgr) => {
            abs_diff_packed_luma_pair_row_layout::<4, 2, 1, 0, 3, 2, 1, 0>(
                width, prev, current, dst,
            )
        }
        (PackedChannels::Bgra, PackedChannels::Rgba) => {
            abs_diff_packed_luma_pair_row_layout::<4, 2, 1, 0, 4, 0, 1, 2>(
                width, prev, current, dst,
            )
        }
        (PackedChannels::Rgb, PackedChannels::Rgb)
        | (PackedChannels::Bgr, PackedChannels::Bgr)
        | (PackedChannels::Rgba, PackedChannels::Rgba)
        | (PackedChannels::Bgra, PackedChannels::Bgra) => {
            abs_diff_packed_luma_row(prev_channels, width, prev, current, dst)
        }
    }
}

pub fn threshold_state_native_row(
    low: u8,
    high: u8,
    prev: &[u8],
    current: &[u8],
    state: &mut [u8],
) {
    let len = prev.len().min(current.len()).min(state.len());
    for x in 0..len {
        state[x] = threshold_state_from_delta(current[x].abs_diff(prev[x]), low, high);
    }
}

pub fn threshold_state_strided_row(
    low: u8,
    high: u8,
    stride: usize,
    width: usize,
    prev: &[u8],
    current: &[u8],
    state: &mut [u8],
) {
    if stride == 0 {
        return;
    }
    let len = width
        .min(state.len())
        .min(prev.len() / stride)
        .min(current.len() / stride);
    for x in 0..len {
        let offset = x * stride;
        state[x] = threshold_state_from_delta(current[offset].abs_diff(prev[offset]), low, high);
    }
}

pub fn threshold_state_packed_luma_pair_row(
    low: u8,
    high: u8,
    prev_channels: PackedChannels,
    current_channels: PackedChannels,
    width: usize,
    prev: &[u8],
    current: &[u8],
    state: &mut [u8],
) {
    macro_rules! run {
        ($pbpp:expr, $pr:expr, $pg:expr, $pb:expr, $cbpp:expr, $cr:expr, $cg:expr, $cb:expr) => {
            threshold_state_packed_luma_pair_row_layout::<
                $pbpp, $pr, $pg, $pb, $cbpp, $cr, $cg, $cb,
            >(low, high, width, prev, current, state)
        };
    }
    match (prev_channels, current_channels) {
        (PackedChannels::Rgb, PackedChannels::Rgb) => run!(3, 0, 1, 2, 3, 0, 1, 2),
        (PackedChannels::Rgb, PackedChannels::Bgr) => run!(3, 0, 1, 2, 3, 2, 1, 0),
        (PackedChannels::Rgb, PackedChannels::Rgba) => run!(3, 0, 1, 2, 4, 0, 1, 2),
        (PackedChannels::Rgb, PackedChannels::Bgra) => run!(3, 0, 1, 2, 4, 2, 1, 0),
        (PackedChannels::Bgr, PackedChannels::Rgb) => run!(3, 2, 1, 0, 3, 0, 1, 2),
        (PackedChannels::Bgr, PackedChannels::Bgr) => run!(3, 2, 1, 0, 3, 2, 1, 0),
        (PackedChannels::Bgr, PackedChannels::Rgba) => run!(3, 2, 1, 0, 4, 0, 1, 2),
        (PackedChannels::Bgr, PackedChannels::Bgra) => run!(3, 2, 1, 0, 4, 2, 1, 0),
        (PackedChannels::Rgba, PackedChannels::Rgb) => run!(4, 0, 1, 2, 3, 0, 1, 2),
        (PackedChannels::Rgba, PackedChannels::Bgr) => run!(4, 0, 1, 2, 3, 2, 1, 0),
        (PackedChannels::Rgba, PackedChannels::Rgba) => run!(4, 0, 1, 2, 4, 0, 1, 2),
        (PackedChannels::Rgba, PackedChannels::Bgra) => run!(4, 0, 1, 2, 4, 2, 1, 0),
        (PackedChannels::Bgra, PackedChannels::Rgb) => run!(4, 2, 1, 0, 3, 0, 1, 2),
        (PackedChannels::Bgra, PackedChannels::Bgr) => run!(4, 2, 1, 0, 3, 2, 1, 0),
        (PackedChannels::Bgra, PackedChannels::Rgba) => run!(4, 2, 1, 0, 4, 0, 1, 2),
        (PackedChannels::Bgra, PackedChannels::Bgra) => run!(4, 2, 1, 0, 4, 2, 1, 0),
    }
}

pub fn hysteresis_state_to_mask_row(
    weak: u8,
    strong: u8,
    prev_state: &[u8],
    current_state: &[u8],
    next_state: &[u8],
    width: usize,
    dst: &mut [u8],
) {
    let len = width
        .min(dst.len())
        .min(prev_state.len())
        .min(current_state.len())
        .min(next_state.len());
    if len == 0 {
        return;
    }
    dst[0] =
        hysteresis_state_to_mask_pixel(weak, strong, prev_state, current_state, next_state, len, 0);
    let mut x = 1usize;
    while x + 1 < len {
        dst[x] = hysteresis_state_to_mask_interior_pixel(
            weak,
            strong,
            prev_state,
            current_state,
            next_state,
            x,
        );
        x += 1;
    }
    if len > 1 {
        let last = len - 1;
        dst[last] = hysteresis_state_to_mask_pixel(
            weak,
            strong,
            prev_state,
            current_state,
            next_state,
            len,
            last,
        );
    }
}

pub fn grayscale_arithmetic_packed_luma_pair_row(
    mode: GrayscaleArithmeticMode,
    threshold: Option<u8>,
    lhs_channels: PackedChannels,
    rhs_channels: PackedChannels,
    width: usize,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) {
    if threshold == Some(0) {
        let len = width
            .min(dst.len())
            .min(lhs.len() / lhs_channels.bytes_per_pixel())
            .min(rhs.len() / rhs_channels.bytes_per_pixel());
        dst[..len].fill(255);
        return;
    }
    if mode == GrayscaleArithmeticMode::AbsDiff
        && let Some(threshold) = threshold
    {
        packed_luma_difference_mask_row(
            lhs_channels,
            rhs_channels,
            width,
            LumaDifferenceMode::Absolute,
            threshold - 1,
            lhs,
            rhs,
            dst,
        );
        return;
    }
    if mode == GrayscaleArithmeticMode::AbsDiff && threshold.is_none() {
        abs_diff_packed_luma_pair_row(lhs_channels, rhs_channels, width, lhs, rhs, dst);
        return;
    }
    macro_rules! run {
        ($lbpp:expr, $lr:expr, $lg:expr, $lb:expr, $rbpp:expr, $rr:expr, $rg:expr, $rb:expr) => {
            grayscale_arithmetic_packed_luma_pair_row_layout::<
                $lbpp,
                $lr,
                $lg,
                $lb,
                $rbpp,
                $rr,
                $rg,
                $rb,
            >(mode, threshold, width, lhs, rhs, dst)
        };
    }
    match (lhs_channels, rhs_channels) {
        (PackedChannels::Rgb, PackedChannels::Rgb) => run!(3, 0, 1, 2, 3, 0, 1, 2),
        (PackedChannels::Rgb, PackedChannels::Bgr) => run!(3, 0, 1, 2, 3, 2, 1, 0),
        (PackedChannels::Rgb, PackedChannels::Rgba) => run!(3, 0, 1, 2, 4, 0, 1, 2),
        (PackedChannels::Rgb, PackedChannels::Bgra) => run!(3, 0, 1, 2, 4, 2, 1, 0),
        (PackedChannels::Bgr, PackedChannels::Rgb) => run!(3, 2, 1, 0, 3, 0, 1, 2),
        (PackedChannels::Bgr, PackedChannels::Bgr) => run!(3, 2, 1, 0, 3, 2, 1, 0),
        (PackedChannels::Bgr, PackedChannels::Rgba) => run!(3, 2, 1, 0, 4, 0, 1, 2),
        (PackedChannels::Bgr, PackedChannels::Bgra) => run!(3, 2, 1, 0, 4, 2, 1, 0),
        (PackedChannels::Rgba, PackedChannels::Rgb) => run!(4, 0, 1, 2, 3, 0, 1, 2),
        (PackedChannels::Rgba, PackedChannels::Bgr) => run!(4, 0, 1, 2, 3, 2, 1, 0),
        (PackedChannels::Rgba, PackedChannels::Rgba) => run!(4, 0, 1, 2, 4, 0, 1, 2),
        (PackedChannels::Rgba, PackedChannels::Bgra) => run!(4, 0, 1, 2, 4, 2, 1, 0),
        (PackedChannels::Bgra, PackedChannels::Rgb) => run!(4, 2, 1, 0, 3, 0, 1, 2),
        (PackedChannels::Bgra, PackedChannels::Bgr) => run!(4, 2, 1, 0, 3, 2, 1, 0),
        (PackedChannels::Bgra, PackedChannels::Rgba) => run!(4, 2, 1, 0, 4, 0, 1, 2),
        (PackedChannels::Bgra, PackedChannels::Bgra) => run!(4, 2, 1, 0, 4, 2, 1, 0),
    }
}

pub fn combine_binary_mask_row(
    mode: BinaryMaskCombineMode,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) {
    let len = lhs.len().min(rhs.len()).min(dst.len());
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::combine_binary_mask_row(mode, &lhs[..len], &rhs[..len], &mut dst[..len]) {
            return;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::combine_binary_mask_row(mode, &lhs[..len], &rhs[..len], &mut dst[..len]) {
            return;
        }
    }
    combine_binary_mask_row_scalar(mode, &lhs[..len], &rhs[..len], &mut dst[..len]);
}

pub fn invert_mask_row(row: &mut [u8]) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::invert_mask_row(row) {
            return;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::invert_mask_row(row) {
            return;
        }
    }
    invert_mask_row_scalar(row);
}

pub fn gate_mask_by_threshold_row(mask: &mut [u8], gradient: &[u8], min_gradient: u8) {
    let len = mask.len().min(gradient.len());
    if min_gradient == 0 {
        return;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let start = neon::gate_mask_by_threshold_row(&mut mask[..len], &gradient[..len], min_gradient);
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    let start = x86::gate_mask_by_threshold_row(&mut mask[..len], &gradient[..len], min_gradient);
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    )))]
    let start = 0usize;
    for x in start..len {
        if gradient[x] < min_gradient {
            mask[x] = 0;
        }
    }
}

pub fn binary_morphology_3x3_inner_row(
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
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::binary_morphology_3x3_inner_row(
            mode,
            &prev[..len],
            &curr[..len],
            &next[..len],
            &mut dst[..len],
        ) {
            return;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::binary_morphology_3x3_inner_row(
            mode,
            &prev[..len],
            &curr[..len],
            &next[..len],
            &mut dst[..len],
        ) {
            return;
        }
    }
    binary_morphology_3x3_inner_row_scalar(
        mode,
        &prev[..len],
        &curr[..len],
        &next[..len],
        &mut dst[..len],
    );
}

pub fn grayscale_morphology_3x3_inner_row(
    mode: GrayscaleMorphology3x3Mode,
    prev: &[u8],
    curr: &[u8],
    next: &[u8],
    dst: &mut [u8],
) {
    let len = prev.len().min(curr.len()).min(next.len()).min(dst.len());
    if len < 3 {
        return;
    }
    for x in 1..len.saturating_sub(1) {
        let n = neighborhood_3x3_u8_clamp(prev, curr, next, x, len)
            .expect("grayscale morphology 3x3 caller validates row width");
        let min_value = n.values.iter().copied().min().expect("3x3 min");
        let max_value = n.values.iter().copied().max().expect("3x3 max");
        dst[x] = match mode {
            GrayscaleMorphology3x3Mode::Max => max_value,
            GrayscaleMorphology3x3Mode::Min => min_value,
            GrayscaleMorphology3x3Mode::Gradient => max_value.saturating_sub(min_value),
        };
    }
}

pub fn swap_rgb_bgr_packed_row(channels: PackedChannels, width: usize, src: &[u8], dst: &mut [u8]) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::swap_rgb_bgr_packed_row(channels, width, src, dst) {
            return;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::swap_rgb_bgr_packed_row(channels, width, src, dst) {
            return;
        }
    }
    match channels {
        PackedChannels::Rgb | PackedChannels::Bgr => {
            swap_rgb_bgr_packed_row_layout::<3>(width, src, dst)
        }
        PackedChannels::Rgba | PackedChannels::Bgra => {
            swap_rgb_bgr_packed_row_layout::<4>(width, src, dst)
        }
    }
}

pub fn alpha_premultiply_packed_row(
    channels: PackedChannels,
    width: usize,
    row: &mut [u8],
) -> bool {
    if !matches!(channels, PackedChannels::Rgba | PackedChannels::Bgra) {
        return false;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::alpha_premultiply_packed_row(channels, width, row) {
            return true;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::alpha_premultiply_packed_row(channels, width, row) {
            return true;
        }
    }
    alpha_premultiply_packed_row_scalar(width, row);
    true
}

pub fn alpha_unpremultiply_packed_row(
    channels: PackedChannels,
    width: usize,
    row: &mut [u8],
) -> bool {
    if !matches!(channels, PackedChannels::Rgba | PackedChannels::Bgra) {
        return false;
    }
    alpha_unpremultiply_packed_row_scalar(width, row, alpha_unpremultiply_table());
    true
}

pub fn horizontal_3tap_luma_row_u16(data: &[u8], width: usize, out: &mut [u16]) {
    let len = data.len().min(width).min(out.len());
    if len == 0 {
        return;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::horizontal_3tap_luma_row_u16(&data[..len], &mut out[..len]) {
            return;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::horizontal_3tap_luma_row_u16(&data[..len], &mut out[..len]) {
            return;
        }
    }
    horizontal_3tap_luma_row_u16_scalar(&data[..len], &mut out[..len]);
}

pub fn horizontal_3tap_luma_row_u32(data: &[u8], width: usize, out: &mut [u32]) {
    let len = data.len().min(width).min(out.len());
    if len == 0 {
        return;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::horizontal_3tap_luma_row_u32(&data[..len], &mut out[..len]) {
            return;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::horizontal_3tap_luma_row_u32(&data[..len], &mut out[..len]) {
            return;
        }
    }
    horizontal_3tap_luma_row_u32_scalar(&data[..len], &mut out[..len]);
}

pub fn rgb_to_ycbcr_packed_row(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> bool {
    if !matches!(
        (src_channels, dst_channels),
        (
            PackedChannels::Rgba | PackedChannels::Bgra,
            PackedChannels::Rgba | PackedChannels::Bgra
        )
    ) {
        return false;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::rgb_to_ycbcr_packed_row(src_channels, dst_channels, width, src, dst) {
            return true;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::rgb_to_ycbcr_packed_row(src_channels, dst_channels, width, src, dst) {
            return true;
        }
    }
    rgb_to_ycbcr_packed_row_scalar(src_channels, dst_channels, width, src, dst);
    true
}

pub fn ycbcr_to_rgb_packed_row(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> bool {
    if !matches!(
        (src_channels, dst_channels),
        (
            PackedChannels::Rgba | PackedChannels::Bgra,
            PackedChannels::Rgba | PackedChannels::Bgra
        )
    ) {
        return false;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::ycbcr_to_rgb_packed_row(src_channels, dst_channels, width, src, dst) {
            return true;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::ycbcr_to_rgb_packed_row(src_channels, dst_channels, width, src, dst) {
            return true;
        }
    }
    ycbcr_to_rgb_packed_row_scalar(src_channels, dst_channels, width, src, dst);
    true
}

pub fn downscale_2x2_u8_row(row0: &[u8], row1: &[u8], dst: &mut [u8]) {
    let len = dst.len().min(row0.len() / 2).min(row1.len() / 2);
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::downscale_2x2_u8_row(row0, row1, &mut dst[..len]) {
            return;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::downscale_2x2_u8_row(row0, row1, &mut dst[..len]) {
            return;
        }
    }
    downscale_2x2_u8_row_scalar(row0, row1, &mut dst[..len]);
}

pub fn mask_highlight_replace_packed_row(
    channels: PackedChannels,
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    r: u8,
    g: u8,
    b: u8,
) -> bool {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::mask_highlight_replace_packed_row(channels, width, mask, row, r, g, b) {
            return true;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::mask_highlight_replace_packed_row(channels, width, mask, row, r, g, b) {
            return true;
        }
    }
    match channels {
        PackedChannels::Rgb => {
            mask_highlight_replace_packed_row_scalar::<3, 0, 1, 2>(width, mask, row, r, g, b)
        }
        PackedChannels::Bgr => {
            mask_highlight_replace_packed_row_scalar::<3, 2, 1, 0>(width, mask, row, r, g, b)
        }
        PackedChannels::Rgba => {
            mask_highlight_replace_packed_row_scalar::<4, 0, 1, 2>(width, mask, row, r, g, b)
        }
        PackedChannels::Bgra => {
            mask_highlight_replace_packed_row_scalar::<4, 2, 1, 0>(width, mask, row, r, g, b)
        }
    }
    true
}

pub fn mask_highlight_average_packed_row(
    channels: PackedChannels,
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    r: u8,
    g: u8,
    b: u8,
) -> bool {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::mask_highlight_average_packed_row(channels, width, mask, row, r, g, b) {
            return true;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::mask_highlight_average_packed_row(channels, width, mask, row, r, g, b) {
            return true;
        }
    }
    match channels {
        PackedChannels::Rgb => {
            mask_highlight_average_packed_row_scalar::<3, 0, 1, 2>(width, mask, row, r, g, b)
        }
        PackedChannels::Bgr => {
            mask_highlight_average_packed_row_scalar::<3, 2, 1, 0>(width, mask, row, r, g, b)
        }
        PackedChannels::Rgba => {
            mask_highlight_average_packed_row_scalar::<4, 0, 1, 2>(width, mask, row, r, g, b)
        }
        PackedChannels::Bgra => {
            mask_highlight_average_packed_row_scalar::<4, 2, 1, 0>(width, mask, row, r, g, b)
        }
    }
    true
}

pub fn mask_highlight_additive_packed_row(
    channels: PackedChannels,
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    r: u8,
    g: u8,
    b: u8,
) -> bool {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::mask_highlight_additive_packed_row(channels, width, mask, row, r, g, b) {
            return true;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::mask_highlight_additive_packed_row(channels, width, mask, row, r, g, b) {
            return true;
        }
    }
    match channels {
        PackedChannels::Rgb => {
            mask_highlight_additive_packed_row_scalar::<3, 0, 1, 2>(width, mask, row, r, g, b)
        }
        PackedChannels::Bgr => {
            mask_highlight_additive_packed_row_scalar::<3, 2, 1, 0>(width, mask, row, r, g, b)
        }
        PackedChannels::Rgba => {
            mask_highlight_additive_packed_row_scalar::<4, 0, 1, 2>(width, mask, row, r, g, b)
        }
        PackedChannels::Bgra => {
            mask_highlight_additive_packed_row_scalar::<4, 2, 1, 0>(width, mask, row, r, g, b)
        }
    }
    true
}

pub fn mask_apply_rgba_replace_packed_row(
    channels: PackedChannels,
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    color: Rgba8,
) -> bool {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::mask_apply_rgba_replace_packed_row(channels, width, mask, row, color) {
            return true;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::mask_apply_rgba_replace_packed_row(channels, width, mask, row, color) {
            return true;
        }
    }
    match channels {
        PackedChannels::Rgb => {
            mask_apply_rgba_replace_packed_row_scalar::<3, 0, 1, 2, 3>(width, mask, row, color)
        }
        PackedChannels::Bgr => {
            mask_apply_rgba_replace_packed_row_scalar::<3, 2, 1, 0, 3>(width, mask, row, color)
        }
        PackedChannels::Rgba => {
            mask_apply_rgba_replace_packed_row_scalar::<4, 0, 1, 2, 3>(width, mask, row, color)
        }
        PackedChannels::Bgra => {
            mask_apply_rgba_replace_packed_row_scalar::<4, 2, 1, 0, 3>(width, mask, row, color)
        }
    }
    true
}

pub fn source_over_rgba_packed_row(
    channels: PackedChannels,
    width: usize,
    row: &mut [u8],
    color: Rgba8,
) -> bool {
    if color.a == 0 {
        return true;
    }
    if color.a == 255 {
        fill_rgba8_row(channels, width, row, color);
        return true;
    }
    match channels {
        PackedChannels::Rgb => {
            source_over_rgba_packed_row_scalar::<3, 0, 1, 2, 3>(width, row, color)
        }
        PackedChannels::Bgr => {
            source_over_rgba_packed_row_scalar::<3, 2, 1, 0, 3>(width, row, color)
        }
        PackedChannels::Rgba => {
            source_over_rgba_packed_row_scalar::<4, 0, 1, 2, 3>(width, row, color)
        }
        PackedChannels::Bgra => {
            source_over_rgba_packed_row_scalar::<4, 2, 1, 0, 3>(width, row, color)
        }
    }
    true
}

pub fn additive_rgba_packed_row(
    channels: PackedChannels,
    width: usize,
    row: &mut [u8],
    color: Rgba8,
) -> bool {
    if color.a == 0 {
        return true;
    }
    match channels {
        PackedChannels::Rgb => additive_rgba_packed_row_scalar::<3, 0, 1, 2, 3>(width, row, color),
        PackedChannels::Bgr => additive_rgba_packed_row_scalar::<3, 2, 1, 0, 3>(width, row, color),
        PackedChannels::Rgba => additive_rgba_packed_row_scalar::<4, 0, 1, 2, 3>(width, row, color),
        PackedChannels::Bgra => additive_rgba_packed_row_scalar::<4, 2, 1, 0, 3>(width, row, color),
    }
    true
}

pub fn mask_apply_rgba_source_over_packed_row(
    channels: PackedChannels,
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    color: Rgba8,
) -> bool {
    if color.a == 0 {
        return true;
    }
    match channels {
        PackedChannels::Rgb => {
            mask_apply_rgba_source_over_packed_row_scalar::<3, 0, 1, 2, 3>(width, mask, row, color)
        }
        PackedChannels::Bgr => {
            mask_apply_rgba_source_over_packed_row_scalar::<3, 2, 1, 0, 3>(width, mask, row, color)
        }
        PackedChannels::Rgba => {
            mask_apply_rgba_source_over_packed_row_scalar::<4, 0, 1, 2, 3>(width, mask, row, color)
        }
        PackedChannels::Bgra => {
            mask_apply_rgba_source_over_packed_row_scalar::<4, 2, 1, 0, 3>(width, mask, row, color)
        }
    }
    true
}

pub fn mask_apply_rgba_additive_packed_row(
    channels: PackedChannels,
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    color: Rgba8,
) -> bool {
    if color.a == 0 {
        return true;
    }
    match channels {
        PackedChannels::Rgb => {
            mask_apply_rgba_additive_packed_row_scalar::<3, 0, 1, 2, 3>(width, mask, row, color)
        }
        PackedChannels::Bgr => {
            mask_apply_rgba_additive_packed_row_scalar::<3, 2, 1, 0, 3>(width, mask, row, color)
        }
        PackedChannels::Rgba => {
            mask_apply_rgba_additive_packed_row_scalar::<4, 0, 1, 2, 3>(width, mask, row, color)
        }
        PackedChannels::Bgra => {
            mask_apply_rgba_additive_packed_row_scalar::<4, 2, 1, 0, 3>(width, mask, row, color)
        }
    }
    true
}

pub fn mask_clear_rgb_packed_row(
    channels: PackedChannels,
    width: usize,
    mask: &[u8],
    row: &mut [u8],
) -> EidosResult<usize> {
    let bpp = channels.bytes_per_pixel();
    let byte_len = width
        .checked_mul(bpp)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "packed mask-clear row byte count overflowed",
        })?;
    let mask = mask
        .get(..width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "packed mask-clear mask row is shorter than visible width",
        })?;
    let row = row
        .get_mut(..byte_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "packed mask-clear row is shorter than visible width",
        })?;
    let offsets = packed_channel_offsets(channels);
    for (x, mask) in mask.iter().copied().enumerate() {
        if mask != 0 {
            continue;
        }
        let offset = x * bpp;
        row[offset + offsets.r] = 0;
        row[offset + offsets.g] = 0;
        row[offset + offsets.b] = 0;
    }
    Ok(width)
}

pub fn source_over_packed4_row(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> bool {
    if src_channels != dst_channels
        || !matches!(src_channels, PackedChannels::Rgba | PackedChannels::Bgra)
    {
        return false;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::source_over_packed4_row(width, src, dst) {
            return true;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::source_over_packed4_row(width, src, dst) {
            return true;
        }
    }
    source_over_packed4_row_scalar(width, src, dst);
    true
}

pub fn additive_packed4_row(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> bool {
    if src_channels != dst_channels
        || !matches!(src_channels, PackedChannels::Rgba | PackedChannels::Bgra)
    {
        return false;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::additive_packed4_row(width, src, dst) {
            return true;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::additive_packed4_row(width, src, dst) {
            return true;
        }
    }
    additive_packed4_row_scalar(width, src, dst);
    true
}

#[derive(Clone, Copy)]
struct PackedOverlayLayout {
    bpp: usize,
    r: usize,
    g: usize,
    b: usize,
    a: Option<usize>,
}

pub fn overlay_packed_row(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
    blend: PackedOverlayBlendMode,
) -> EidosResult<()> {
    if blend == PackedOverlayBlendMode::SourceOver
        && source_over_packed4_row(src_channels, dst_channels, width, src, dst)
    {
        return Ok(());
    }
    if blend == PackedOverlayBlendMode::Additive
        && additive_packed4_row(src_channels, dst_channels, width, src, dst)
    {
        return Ok(());
    }

    let src_layout = packed_overlay_layout(src_channels);
    let dst_layout = packed_overlay_layout(dst_channels);
    let src_len = checked_packed_overlay_row_len(
        width,
        src_layout.bpp,
        "packed overlay source row byte count",
    )?;
    let dst_len = checked_packed_overlay_row_len(
        width,
        dst_layout.bpp,
        "packed overlay destination row byte count",
    )?;
    let src = src
        .get(..src_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "packed overlay source row is shorter than visible width",
        })?;
    let dst = dst
        .get_mut(..dst_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "packed overlay destination row is shorter than visible width",
        })?;

    if src_channels == dst_channels
        && (blend == PackedOverlayBlendMode::Replace
            || (blend == PackedOverlayBlendMode::SourceOver && src_layout.a.is_none()))
    {
        dst.copy_from_slice(src);
        return Ok(());
    }
    if src_channels == dst_channels
        && blend == PackedOverlayBlendMode::Additive
        && src_layout.a.is_none()
    {
        additive_same_layout_opaque_row(src, dst);
        return Ok(());
    }

    match blend {
        PackedOverlayBlendMode::Replace => {
            replace_overlay_row(src_layout, dst_layout, width, src, dst)
        }
        PackedOverlayBlendMode::SourceOver => {
            source_over_overlay_row(src_layout, dst_layout, width, src, dst)
        }
        PackedOverlayBlendMode::Additive => {
            additive_overlay_row(src_layout, dst_layout, width, src, dst)
        }
    }
    Ok(())
}

pub fn median_3x3_u8_clamp_row(
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    width: usize,
    dst: &mut [u8],
) {
    let len = width
        .min(row0.len())
        .min(row1.len())
        .min(row2.len())
        .min(dst.len());
    if len == 0 {
        return;
    }
    dst[0] = median_3x3_u8_clamp_pixel(row0, row1, row2, 0, len);
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let mut x = neon::median_3x3_u8_clamp_row(row0, row1, row2, len, dst);
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    let mut x = x86::median_3x3_u8_clamp_row(row0, row1, row2, len, dst);
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    )))]
    let mut x = 1usize;
    while x < len.saturating_sub(1) {
        dst[x] = median_3x3_u8_clamp_pixel(row0, row1, row2, x, len);
        x += 1;
    }
    if len > 1 {
        let last = len - 1;
        dst[last] = median_3x3_u8_clamp_pixel(row0, row1, row2, last, len);
    }
}

pub fn gradient_3x3_magnitude_u8_clamp_row(
    mode: Gradient3x3MagnitudeMode,
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    width: usize,
    dst: &mut [u8],
) {
    let len = width
        .min(row0.len())
        .min(row1.len())
        .min(row2.len())
        .min(dst.len());
    if len == 0 {
        return;
    }
    dst[0] = gradient_3x3_magnitude_u8_clamp_pixel(mode, row0, row1, row2, 0, len);
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let mut x = neon::gradient_3x3_magnitude_u8_clamp_row(mode, row0, row1, row2, len, dst);
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    let mut x = x86::gradient_3x3_magnitude_u8_clamp_row(mode, row0, row1, row2, len, dst);
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    )))]
    let mut x = 1usize;
    while x < len.saturating_sub(1) {
        dst[x] = gradient_3x3_magnitude_u8_clamp_pixel(mode, row0, row1, row2, x, len);
        x += 1;
    }
    if len > 1 {
        let last = len - 1;
        dst[last] = gradient_3x3_magnitude_u8_clamp_pixel(mode, row0, row1, row2, last, len);
    }
}

pub fn first_nonzero_u8(values: &[u8]) -> Option<usize> {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        return neon::first_nonzero_u8(values);
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        return x86::first_nonzero_u8(values);
    }
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    )))]
    {
        first_nonzero_u8_scalar(values)
    }
}

pub fn last_nonzero_u8(values: &[u8]) -> Option<usize> {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        return neon::last_nonzero_u8(values);
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        return x86::last_nonzero_u8(values);
    }
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    )))]
    {
        last_nonzero_u8_scalar(values)
    }
}

pub fn slice_has_nonzero_u8(values: &[u8]) -> bool {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        return neon::slice_has_nonzero_u8(values);
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        return x86::slice_has_nonzero_u8(values);
    }
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    )))]
    {
        slice_has_nonzero_u8_scalar(values)
    }
}

pub fn slice_has_zero_u8(values: &[u8]) -> bool {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        return neon::slice_has_zero_u8(values);
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        return x86::slice_has_zero_u8(values);
    }
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    )))]
    {
        slice_has_zero_u8_scalar(values)
    }
}

#[inline]
pub fn row_all_zero_u8(row: &[u8], width: usize) -> bool {
    !slice_has_nonzero_u8(&row[..width])
}

#[inline]
pub fn row_all_nonzero_u8(row: &[u8], width: usize) -> bool {
    !slice_has_zero_u8(&row[..width])
}

pub fn packed_luma_difference_mask_row(
    prev_channels: PackedChannels,
    current_channels: PackedChannels,
    width: usize,
    mode: LumaDifferenceMode,
    threshold: u8,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::packed_luma_difference_mask_row(
            prev_channels,
            current_channels,
            width,
            mode,
            threshold,
            prev,
            current,
            dst,
        ) {
            return;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::packed_luma_difference_mask_row(
            prev_channels,
            current_channels,
            width,
            mode,
            threshold,
            prev,
            current,
            dst,
        ) {
            return;
        }
    }
    match (prev_channels, current_channels) {
        (PackedChannels::Rgb, PackedChannels::Rgb) => {
            packed_luma_difference_mask_row_layout::<3, 0, 1, 2, 3, 0, 1, 2>(
                width, mode, threshold, prev, current, dst,
            )
        }
        (PackedChannels::Rgb, PackedChannels::Bgr) => {
            packed_luma_difference_mask_row_layout::<3, 0, 1, 2, 3, 2, 1, 0>(
                width, mode, threshold, prev, current, dst,
            )
        }
        (PackedChannels::Rgb, PackedChannels::Rgba) => {
            packed_luma_difference_mask_row_layout::<3, 0, 1, 2, 4, 0, 1, 2>(
                width, mode, threshold, prev, current, dst,
            )
        }
        (PackedChannels::Rgb, PackedChannels::Bgra) => {
            packed_luma_difference_mask_row_layout::<3, 0, 1, 2, 4, 2, 1, 0>(
                width, mode, threshold, prev, current, dst,
            )
        }
        (PackedChannels::Bgr, PackedChannels::Rgb) => {
            packed_luma_difference_mask_row_layout::<3, 2, 1, 0, 3, 0, 1, 2>(
                width, mode, threshold, prev, current, dst,
            )
        }
        (PackedChannels::Bgr, PackedChannels::Bgr) => {
            packed_luma_difference_mask_row_layout::<3, 2, 1, 0, 3, 2, 1, 0>(
                width, mode, threshold, prev, current, dst,
            )
        }
        (PackedChannels::Bgr, PackedChannels::Rgba) => {
            packed_luma_difference_mask_row_layout::<3, 2, 1, 0, 4, 0, 1, 2>(
                width, mode, threshold, prev, current, dst,
            )
        }
        (PackedChannels::Bgr, PackedChannels::Bgra) => {
            packed_luma_difference_mask_row_layout::<3, 2, 1, 0, 4, 2, 1, 0>(
                width, mode, threshold, prev, current, dst,
            )
        }
        (PackedChannels::Rgba, PackedChannels::Rgb) => {
            packed_luma_difference_mask_row_layout::<4, 0, 1, 2, 3, 0, 1, 2>(
                width, mode, threshold, prev, current, dst,
            )
        }
        (PackedChannels::Rgba, PackedChannels::Bgr) => {
            packed_luma_difference_mask_row_layout::<4, 0, 1, 2, 3, 2, 1, 0>(
                width, mode, threshold, prev, current, dst,
            )
        }
        (PackedChannels::Rgba, PackedChannels::Rgba) => {
            packed_luma_difference_mask_row_layout::<4, 0, 1, 2, 4, 0, 1, 2>(
                width, mode, threshold, prev, current, dst,
            )
        }
        (PackedChannels::Rgba, PackedChannels::Bgra) => {
            packed_luma_difference_mask_row_layout::<4, 0, 1, 2, 4, 2, 1, 0>(
                width, mode, threshold, prev, current, dst,
            )
        }
        (PackedChannels::Bgra, PackedChannels::Rgb) => {
            packed_luma_difference_mask_row_layout::<4, 2, 1, 0, 3, 0, 1, 2>(
                width, mode, threshold, prev, current, dst,
            )
        }
        (PackedChannels::Bgra, PackedChannels::Bgr) => {
            packed_luma_difference_mask_row_layout::<4, 2, 1, 0, 3, 2, 1, 0>(
                width, mode, threshold, prev, current, dst,
            )
        }
        (PackedChannels::Bgra, PackedChannels::Rgba) => {
            packed_luma_difference_mask_row_layout::<4, 2, 1, 0, 4, 0, 1, 2>(
                width, mode, threshold, prev, current, dst,
            )
        }
        (PackedChannels::Bgra, PackedChannels::Bgra) => {
            packed_luma_difference_mask_row_layout::<4, 2, 1, 0, 4, 2, 1, 0>(
                width, mode, threshold, prev, current, dst,
            )
        }
    }
}

#[inline]
fn alpha_premultiply_packed_row_scalar(width: usize, row: &mut [u8]) {
    let len = width.min(row.len() / 4);
    for pixel in row.chunks_exact_mut(4).take(len) {
        let alpha = u16::from(pixel[3]);
        pixel[0] = ((u16::from(pixel[0]) * alpha + 127) / 255) as u8;
        pixel[1] = ((u16::from(pixel[1]) * alpha + 127) / 255) as u8;
        pixel[2] = ((u16::from(pixel[2]) * alpha + 127) / 255) as u8;
    }
}

#[inline]
fn alpha_unpremultiply_packed_row_scalar(width: usize, row: &mut [u8], table: &[u8; 256 * 256]) {
    let len = width.min(row.len() / 4);
    for pixel in row.chunks_exact_mut(4).take(len) {
        let offset = pixel[3] as usize * 256;
        pixel[0] = table[offset + pixel[0] as usize];
        pixel[1] = table[offset + pixel[1] as usize];
        pixel[2] = table[offset + pixel[2] as usize];
    }
}

fn alpha_unpremultiply_table() -> &'static [u8; 256 * 256] {
    static TABLE: OnceLock<Box<[u8; 256 * 256]>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table = Box::new([0; 256 * 256]);
        for value in 0..256 {
            table[value] = value as u8;
        }
        for alpha in 1..256 {
            for value in 0..256 {
                table[alpha * 256 + value] =
                    ((value as u16 * 255 + alpha as u16 / 2) / alpha as u16).min(255) as u8;
            }
        }
        table
    })
}

#[inline]
fn horizontal_3tap_luma_row_u16_scalar(data: &[u8], out: &mut [u16]) {
    let len = data.len().min(out.len());
    if len == 0 {
        return;
    }
    out[0] = 3 * u16::from(data[0]) + u16::from(data[len.min(2) - 1]);
    for x in 1..len.saturating_sub(1) {
        out[x] = u16::from(data[x - 1]) + 2 * u16::from(data[x]) + u16::from(data[x + 1]);
    }
    if len > 1 {
        out[len - 1] = u16::from(data[len - 2]) + 3 * u16::from(data[len - 1]);
    }
}

#[inline]
fn horizontal_3tap_luma_row_u32_scalar(data: &[u8], out: &mut [u32]) {
    let len = data.len().min(out.len());
    if len == 0 {
        return;
    }
    out[0] = 3 * u32::from(data[0]) + u32::from(data[len.min(2) - 1]);
    for x in 1..len.saturating_sub(1) {
        out[x] = u32::from(data[x - 1]) + 2 * u32::from(data[x]) + u32::from(data[x + 1]);
    }
    if len > 1 {
        out[len - 1] = u32::from(data[len - 2]) + 3 * u32::from(data[len - 1]);
    }
}

#[inline]
fn rgb_to_ycbcr_packed_row_scalar(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(src.len() / 4).min(dst.len() / 4);
    let (sr, sg, sb) = packed_rgb_offsets(src_channels);
    let (dy, dcb, dcr) = packed_rgb_offsets(dst_channels);
    for x in 0..len {
        let offset = x * 4;
        let r = i32::from(src[offset + sr]);
        let g = i32::from(src[offset + sg]);
        let b = i32::from(src[offset + sb]);
        dst[offset + dy] = bt601_i32_to_u8(19_595 * r + 38_470 * g + 7_471 * b);
        dst[offset + dcb] = bt601_i32_to_u8(8_388_608 - 11_059 * r - 21_709 * g + 32_768 * b);
        dst[offset + dcr] = bt601_i32_to_u8(8_388_608 + 32_768 * r - 27_439 * g - 5_329 * b);
        dst[offset + 3] = src[offset + 3];
    }
}

#[inline]
fn ycbcr_to_rgb_packed_row_scalar(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(src.len() / 4).min(dst.len() / 4);
    let (sy, scb, scr) = packed_rgb_offsets(src_channels);
    let (dr, dg, db) = packed_rgb_offsets(dst_channels);
    for x in 0..len {
        let offset = x * 4;
        let y = i32::from(src[offset + sy]) << 16;
        let cb = i32::from(src[offset + scb]) - 128;
        let cr = i32::from(src[offset + scr]) - 128;
        dst[offset + dr] = bt601_i32_to_u8(y + 91_881 * cr);
        dst[offset + dg] = bt601_i32_to_u8(y - 22_553 * cb - 46_802 * cr);
        dst[offset + db] = bt601_i32_to_u8(y + 116_130 * cb);
        dst[offset + 3] = src[offset + 3];
    }
}

#[inline]
fn bt601_i32_to_u8(value: i32) -> u8 {
    ((value + 32_768) >> 16).clamp(0, 255) as u8
}

#[inline]
fn downscale_2x2_u8_row_scalar(row0: &[u8], row1: &[u8], dst: &mut [u8]) {
    let len = dst.len().min(row0.len() / 2).min(row1.len() / 2);
    for (x, out) in dst.iter_mut().enumerate().take(len) {
        let offset = x * 2;
        let sum = u16::from(row0[offset])
            + u16::from(row0[offset + 1])
            + u16::from(row1[offset])
            + u16::from(row1[offset + 1]);
        *out = (sum >> 2) as u8;
    }
}

#[inline]
fn mask_highlight_replace_packed_row_scalar<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    r: u8,
    g: u8,
    b: u8,
) {
    let len = width.min(mask.len()).min(row.len() / BPP);
    for (x, mask) in mask.iter().copied().enumerate().take(len) {
        if mask != 0 {
            let offset = x * BPP;
            row[offset + R] = r;
            row[offset + G] = g;
            row[offset + B] = b;
        }
    }
}

#[inline]
fn mask_highlight_average_packed_row_scalar<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    r: u8,
    g: u8,
    b: u8,
) {
    let len = width.min(mask.len()).min(row.len() / BPP);
    for (x, mask) in mask.iter().copied().enumerate().take(len) {
        if mask != 0 {
            let offset = x * BPP;
            row[offset + R] = ((u16::from(row[offset + R]) + u16::from(r)) / 2) as u8;
            row[offset + G] = ((u16::from(row[offset + G]) + u16::from(g)) / 2) as u8;
            row[offset + B] = ((u16::from(row[offset + B]) + u16::from(b)) / 2) as u8;
        }
    }
}

#[inline]
fn mask_highlight_additive_packed_row_scalar<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    r: u8,
    g: u8,
    b: u8,
) {
    let len = width.min(mask.len()).min(row.len() / BPP);
    for (x, mask) in mask.iter().copied().enumerate().take(len) {
        if mask != 0 {
            let offset = x * BPP;
            row[offset + R] = row[offset + R].saturating_add(r);
            row[offset + G] = row[offset + G].saturating_add(g);
            row[offset + B] = row[offset + B].saturating_add(b);
        }
    }
}

#[inline]
fn mask_apply_rgba_replace_packed_row_scalar<
    const BPP: usize,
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
    let len = width.min(mask.len()).min(row.len() / BPP);
    for (x, mask) in mask.iter().copied().enumerate().take(len) {
        if mask != 0 {
            let offset = x * BPP;
            row[offset + R] = color.r;
            row[offset + G] = color.g;
            row[offset + B] = color.b;
            if A < BPP {
                row[offset + A] = color.a;
            }
        }
    }
}

#[inline]
fn source_over_rgba_packed_row_scalar<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
    const A: usize,
>(
    width: usize,
    row: &mut [u8],
    color: Rgba8,
) {
    let len = width.min(row.len() / BPP);
    let alpha = u16::from(color.a);
    let inv = 255u16.saturating_sub(alpha);
    for x in 0..len {
        let offset = x * BPP;
        row[offset + R] =
            (((u16::from(color.r) * alpha) + (u16::from(row[offset + R]) * inv) + 127) / 255) as u8;
        row[offset + G] =
            (((u16::from(color.g) * alpha) + (u16::from(row[offset + G]) * inv) + 127) / 255) as u8;
        row[offset + B] =
            (((u16::from(color.b) * alpha) + (u16::from(row[offset + B]) * inv) + 127) / 255) as u8;
        if A < BPP {
            row[offset + A] = 255;
        }
    }
}

#[inline]
fn additive_rgba_packed_row_scalar<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
    const A: usize,
>(
    width: usize,
    row: &mut [u8],
    color: Rgba8,
) {
    let len = width.min(row.len() / BPP);
    let alpha = u16::from(color.a);
    let add_r = ((u16::from(color.r) * alpha + 127) / 255) as u8;
    let add_g = ((u16::from(color.g) * alpha + 127) / 255) as u8;
    let add_b = ((u16::from(color.b) * alpha + 127) / 255) as u8;
    for x in 0..len {
        let offset = x * BPP;
        row[offset + R] = row[offset + R].saturating_add(add_r);
        row[offset + G] = row[offset + G].saturating_add(add_g);
        row[offset + B] = row[offset + B].saturating_add(add_b);
        if A < BPP {
            row[offset + A] = 255;
        }
    }
}

#[inline]
fn mask_apply_rgba_source_over_packed_row_scalar<
    const BPP: usize,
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
    if color.a == 255 {
        mask_apply_rgba_replace_packed_row_scalar::<BPP, R, G, B, A>(width, mask, row, color);
        return;
    }
    let len = width.min(mask.len()).min(row.len() / BPP);
    let alpha = u16::from(color.a);
    let inv = 255u16.saturating_sub(alpha);
    for (x, mask) in mask.iter().copied().enumerate().take(len) {
        if mask != 0 {
            let offset = x * BPP;
            row[offset + R] =
                (((u16::from(color.r) * alpha) + (u16::from(row[offset + R]) * inv) + 127) / 255)
                    as u8;
            row[offset + G] =
                (((u16::from(color.g) * alpha) + (u16::from(row[offset + G]) * inv) + 127) / 255)
                    as u8;
            row[offset + B] =
                (((u16::from(color.b) * alpha) + (u16::from(row[offset + B]) * inv) + 127) / 255)
                    as u8;
            if A < BPP {
                row[offset + A] = 255;
            }
        }
    }
}

#[inline]
fn mask_apply_rgba_additive_packed_row_scalar<
    const BPP: usize,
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
    let len = width.min(mask.len()).min(row.len() / BPP);
    let alpha = u16::from(color.a);
    let add_r = ((u16::from(color.r) * alpha + 127) / 255) as u8;
    let add_g = ((u16::from(color.g) * alpha + 127) / 255) as u8;
    let add_b = ((u16::from(color.b) * alpha + 127) / 255) as u8;
    for (x, mask) in mask.iter().copied().enumerate().take(len) {
        if mask != 0 {
            let offset = x * BPP;
            row[offset + R] = row[offset + R].saturating_add(add_r);
            row[offset + G] = row[offset + G].saturating_add(add_g);
            row[offset + B] = row[offset + B].saturating_add(add_b);
            if A < BPP {
                row[offset + A] = 255;
            }
        }
    }
}

#[cfg_attr(all(feature = "neon", target_arch = "aarch64"), allow(dead_code))]
pub(super) fn first_nonzero_u8_scalar(values: &[u8]) -> Option<usize> {
    values.iter().position(|&value| value != 0)
}

#[cfg_attr(all(feature = "neon", target_arch = "aarch64"), allow(dead_code))]
pub(super) fn last_nonzero_u8_scalar(values: &[u8]) -> Option<usize> {
    values.iter().rposition(|&value| value != 0)
}

#[cfg_attr(all(feature = "neon", target_arch = "aarch64"), allow(dead_code))]
pub(super) fn slice_has_nonzero_u8_scalar(values: &[u8]) -> bool {
    let mut chunks = values.chunks_exact(size_of::<u64>());
    for chunk in &mut chunks {
        if u64::from_ne_bytes(chunk.try_into().unwrap()) != 0 {
            return true;
        }
    }
    chunks.remainder().iter().any(|&value| value != 0)
}

#[cfg_attr(all(feature = "neon", target_arch = "aarch64"), allow(dead_code))]
pub(super) fn slice_has_zero_u8_scalar(values: &[u8]) -> bool {
    const LO_BITS: u64 = 0x0101_0101_0101_0101;
    const HI_BITS: u64 = 0x8080_8080_8080_8080;

    let mut chunks = values.chunks_exact(size_of::<u64>());
    for chunk in &mut chunks {
        let word = u64::from_ne_bytes(chunk.try_into().unwrap());
        if ((word.wrapping_sub(LO_BITS)) & !word & HI_BITS) != 0 {
            return true;
        }
    }
    chunks.remainder().contains(&0)
}

#[inline(always)]
fn median_3x3_u8_clamp_pixel(row0: &[u8], row1: &[u8], row2: &[u8], x: usize, len: usize) -> u8 {
    median9_u8(
        neighborhood_3x3_u8_clamp(row0, row1, row2, x, len)
            .expect("median 3x3 clamp caller validates row width")
            .values,
    )
}

fn median9_u8(mut values: [u8; 9]) -> u8 {
    macro_rules! sort_pair {
        ($a:expr, $b:expr) => {
            if values[$a] > values[$b] {
                values.swap($a, $b);
            }
        };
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
    values[4]
}

#[inline(always)]
fn gradient_3x3_magnitude_u8_clamp_pixel(
    mode: Gradient3x3MagnitudeMode,
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    x: usize,
    len: usize,
) -> u8 {
    let n = neighborhood_3x3_u8_clamp(row0, row1, row2, x, len)
        .expect("gradient 3x3 clamp caller validates row width");
    let tl = i16::from(n.top_left());
    let tc = i16::from(n.top());
    let tr = i16::from(n.top_right());
    let ml = i16::from(n.middle_left());
    let mr = i16::from(n.middle_right());
    let bl = i16::from(n.bottom_left());
    let bc = i16::from(n.bottom());
    let br = i16::from(n.bottom_right());
    let (gx, gy, divisor) = match mode {
        Gradient3x3MagnitudeMode::Sobel => (
            (tr + 2 * mr + br) - (tl + 2 * ml + bl),
            (bl + 2 * bc + br) - (tl + 2 * tc + tr),
            4u16,
        ),
        Gradient3x3MagnitudeMode::Prewitt => (
            (tr + mr + br) - (tl + ml + bl),
            (bl + bc + br) - (tl + tc + tr),
            3u16,
        ),
        Gradient3x3MagnitudeMode::Scharr => (
            (3 * tr + 10 * mr + 3 * br) - (3 * tl + 10 * ml + 3 * bl),
            (3 * bl + 10 * bc + 3 * br) - (3 * tl + 10 * tc + 3 * tr),
            16u16,
        ),
    };
    ((gx.unsigned_abs() + gy.unsigned_abs()) / divisor).min(255) as u8
}

#[inline]
fn swap_rgb_bgr_packed_row_layout<const BPP: usize>(width: usize, src: &[u8], dst: &mut [u8]) {
    let len = width.min(src.len() / BPP).min(dst.len() / BPP);
    for (src, dst) in src
        .chunks_exact(BPP)
        .zip(dst.chunks_exact_mut(BPP))
        .take(len)
    {
        dst[0] = src[2];
        dst[1] = src[1];
        dst[2] = src[0];
        if BPP == 4 {
            dst[3] = src[3];
        }
    }
}

#[inline]
fn sum_abs_diff_native_row_scalar(prev: &[u8], current: &[u8]) -> u64 {
    prev.iter()
        .zip(current.iter())
        .map(|(prev, current)| u64::from(current.abs_diff(*prev)))
        .sum()
}

#[inline]
fn sum_abs_diff_luma_strided_row_scalar(
    stride: usize,
    len: usize,
    prev: &[u8],
    current: &[u8],
) -> u64 {
    let mut sum = 0u64;
    for x in 0..len {
        let offset = x * stride;
        sum += u64::from(current[offset].abs_diff(prev[offset]));
    }
    sum
}

#[inline]
fn sum_abs_diff_packed_luma_row_layout<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    width: usize,
    prev: &[u8],
    current: &[u8],
) -> u64 {
    let len = width.min(prev.len() / BPP).min(current.len() / BPP);
    let mut sum = 0u64;
    for (prev, current) in prev
        .chunks_exact(BPP)
        .zip(current.chunks_exact(BPP))
        .take(len)
    {
        let prev_luma = packed_luma_rgb(prev[R], prev[G], prev[B]);
        let current_luma = packed_luma_rgb(current[R], current[G], current[B]);
        sum += u64::from(current_luma.abs_diff(prev_luma));
    }
    sum
}

#[inline]
fn sum_abs_diff_packed_luma_pair_row_layout<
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
) -> u64 {
    let len = width
        .min(prev.len() / PREV_BPP)
        .min(current.len() / CURRENT_BPP);
    let mut sum = 0u64;
    for x in 0..len {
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
        sum += u64::from(current_luma.abs_diff(prev_luma));
    }
    sum
}

#[inline]
fn abs_diff_packed_luma_row_layout<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    width: usize,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    let len = width
        .min(dst.len())
        .min(prev.len() / BPP)
        .min(current.len() / BPP);
    for x in 0..len {
        let base = x * BPP;
        let prev_luma = packed_luma_rgb(prev[base + R], prev[base + G], prev[base + B]);
        let current_luma = packed_luma_rgb(current[base + R], current[base + G], current[base + B]);
        dst[x] = current_luma.abs_diff(prev_luma);
    }
}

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
    for x in 0..len {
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
        dst[x] = current_luma.abs_diff(prev_luma);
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

#[inline]
fn masked_saturating_add_else_sub_u8_row_scalar(
    mask: &[u8],
    row: &mut [u8],
    add_value: u8,
    sub_value: u8,
) {
    let mut mask_chunks = mask.chunks_exact(8);
    let mut row_chunks = row.chunks_exact_mut(8);
    for (mask, row) in mask_chunks.by_ref().zip(row_chunks.by_ref()) {
        row[0] = if mask[0] != 0 {
            row[0].saturating_add(add_value)
        } else {
            row[0].saturating_sub(sub_value)
        };
        row[1] = if mask[1] != 0 {
            row[1].saturating_add(add_value)
        } else {
            row[1].saturating_sub(sub_value)
        };
        row[2] = if mask[2] != 0 {
            row[2].saturating_add(add_value)
        } else {
            row[2].saturating_sub(sub_value)
        };
        row[3] = if mask[3] != 0 {
            row[3].saturating_add(add_value)
        } else {
            row[3].saturating_sub(sub_value)
        };
        row[4] = if mask[4] != 0 {
            row[4].saturating_add(add_value)
        } else {
            row[4].saturating_sub(sub_value)
        };
        row[5] = if mask[5] != 0 {
            row[5].saturating_add(add_value)
        } else {
            row[5].saturating_sub(sub_value)
        };
        row[6] = if mask[6] != 0 {
            row[6].saturating_add(add_value)
        } else {
            row[6].saturating_sub(sub_value)
        };
        row[7] = if mask[7] != 0 {
            row[7].saturating_add(add_value)
        } else {
            row[7].saturating_sub(sub_value)
        };
    }
    for (mask, row) in mask_chunks
        .remainder()
        .iter()
        .zip(row_chunks.into_remainder())
    {
        if *mask != 0 {
            *row = row.saturating_add(add_value);
        } else {
            *row = row.saturating_sub(sub_value);
        }
    }
}

#[inline]
fn invert_mask_row_scalar(row: &mut [u8]) {
    let mut chunks = row.chunks_exact_mut(8);
    for chunk in &mut chunks {
        chunk[0] = 255u8.saturating_sub(chunk[0]);
        chunk[1] = 255u8.saturating_sub(chunk[1]);
        chunk[2] = 255u8.saturating_sub(chunk[2]);
        chunk[3] = 255u8.saturating_sub(chunk[3]);
        chunk[4] = 255u8.saturating_sub(chunk[4]);
        chunk[5] = 255u8.saturating_sub(chunk[5]);
        chunk[6] = 255u8.saturating_sub(chunk[6]);
        chunk[7] = 255u8.saturating_sub(chunk[7]);
    }
    for byte in chunks.into_remainder() {
        *byte = 255u8.saturating_sub(*byte);
    }
}

#[inline]
fn combine_binary_mask_row_scalar(
    mode: BinaryMaskCombineMode,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) {
    for ((lhs, rhs), dst) in lhs.iter().zip(rhs.iter()).zip(dst.iter_mut()) {
        let lhs_on = *lhs != 0;
        let rhs_on = *rhs != 0;
        let on = match mode {
            BinaryMaskCombineMode::And => lhs_on && rhs_on,
            BinaryMaskCombineMode::Or => lhs_on || rhs_on,
            BinaryMaskCombineMode::Xor => lhs_on ^ rhs_on,
            BinaryMaskCombineMode::Subtract => lhs_on && !rhs_on,
            BinaryMaskCombineMode::Replace => lhs_on,
        };
        *dst = 0u8.wrapping_sub(on as u8);
    }
}

#[inline]
fn threshold_luma_native_row_scalar(level: u8, src: &[u8], dst: &mut [u8]) {
    for (src, dst) in src.iter().zip(dst.iter_mut()) {
        *dst = 0u8.wrapping_sub((*src >= level) as u8);
    }
}

#[inline]
fn threshold_luma_strided_row_scalar(
    level: u8,
    stride: usize,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    for x in 0..width {
        dst[x] = 0u8.wrapping_sub((src[x * stride] >= level) as u8);
    }
}

#[inline]
fn luma_strided_row_scalar(stride: usize, width: usize, src: &[u8], dst: &mut [u8]) {
    for x in 0..width {
        dst[x] = src[x * stride];
    }
}

#[inline]
fn threshold_packed_luma_row_layout<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    level: u8,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(dst.len()).min(src.len() / BPP);
    let threshold_sum = u16::from(level) << 8;
    let mut x = 0usize;
    while x + 4 <= len {
        threshold_packed_luma_pixel::<BPP, R, G, B>(threshold_sum, src, dst, x);
        threshold_packed_luma_pixel::<BPP, R, G, B>(threshold_sum, src, dst, x + 1);
        threshold_packed_luma_pixel::<BPP, R, G, B>(threshold_sum, src, dst, x + 2);
        threshold_packed_luma_pixel::<BPP, R, G, B>(threshold_sum, src, dst, x + 3);
        x += 4;
    }
    while x < len {
        threshold_packed_luma_pixel::<BPP, R, G, B>(threshold_sum, src, dst, x);
        x += 1;
    }
}

#[inline(always)]
fn threshold_packed_luma_pixel<const BPP: usize, const R: usize, const G: usize, const B: usize>(
    threshold_sum: u16,
    src: &[u8],
    dst: &mut [u8],
    x: usize,
) {
    let offset = x * BPP;
    let sum = packed_luma_sum(src[offset + R], src[offset + G], src[offset + B]);
    dst[x] = 0u8.wrapping_sub((sum >= threshold_sum) as u8);
}

#[inline]
fn binary_morphology_3x3_inner_row_scalar(
    mode: BinaryMorphology3x3Mode,
    prev: &[u8],
    curr: &[u8],
    next: &[u8],
    dst: &mut [u8],
) {
    let len = prev.len().min(curr.len()).min(next.len()).min(dst.len());
    for x in 1..len.saturating_sub(1) {
        let n = neighborhood_3x3_u8_clamp(prev, curr, next, x, len)
            .expect("binary morphology 3x3 caller validates row width");
        let dilated = n.values.iter().any(|value| *value != 0);
        let eroded = n.values.iter().all(|value| *value != 0);
        dst[x] = match mode {
            BinaryMorphology3x3Mode::Dilate => 0u8.wrapping_sub(dilated as u8),
            BinaryMorphology3x3Mode::Erode => 0u8.wrapping_sub(eroded as u8),
            BinaryMorphology3x3Mode::Gradient => 0u8.wrapping_sub((dilated && !eroded) as u8),
        };
    }
}

#[inline]
fn difference_luma_native_mask_row_scalar(
    mode: LumaDifferenceMode,
    threshold: u8,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    for ((prev, current), dst) in prev.iter().zip(current).zip(dst.iter_mut()) {
        let delta = match mode {
            LumaDifferenceMode::Absolute => current.abs_diff(*prev),
            LumaDifferenceMode::CurrentBrighter => current.saturating_sub(*prev),
            LumaDifferenceMode::CurrentDarker => prev.saturating_sub(*current),
        };
        *dst = 0u8.wrapping_sub((delta > threshold) as u8);
    }
}

#[inline]
fn packed_luma_row_layout<const BPP: usize, const R: usize, const G: usize, const B: usize>(
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(dst.len()).min(src.len() / BPP);
    let mut x = 0usize;
    while x + 4 <= len {
        packed_luma_pixel::<BPP, R, G, B>(src, dst, x);
        packed_luma_pixel::<BPP, R, G, B>(src, dst, x + 1);
        packed_luma_pixel::<BPP, R, G, B>(src, dst, x + 2);
        packed_luma_pixel::<BPP, R, G, B>(src, dst, x + 3);
        x += 4;
    }
    while x < len {
        packed_luma_pixel::<BPP, R, G, B>(src, dst, x);
        x += 1;
    }
}

#[inline(always)]
fn packed_luma_pixel<const BPP: usize, const R: usize, const G: usize, const B: usize>(
    src: &[u8],
    dst: &mut [u8],
    x: usize,
) {
    let offset = x * BPP;
    dst[x] = packed_luma_rgb(src[offset + R], src[offset + G], src[offset + B]);
}

#[inline]
fn packed_luma_difference_mask_row_layout<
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
    let mut x = 0usize;
    while x + 4 <= len {
        packed_luma_difference_mask_pixel::<
            PREV_BPP,
            PREV_R,
            PREV_G,
            PREV_B,
            CURRENT_BPP,
            CURRENT_R,
            CURRENT_G,
            CURRENT_B,
        >(mode, threshold, prev, current, dst, x);
        packed_luma_difference_mask_pixel::<
            PREV_BPP,
            PREV_R,
            PREV_G,
            PREV_B,
            CURRENT_BPP,
            CURRENT_R,
            CURRENT_G,
            CURRENT_B,
        >(mode, threshold, prev, current, dst, x + 1);
        packed_luma_difference_mask_pixel::<
            PREV_BPP,
            PREV_R,
            PREV_G,
            PREV_B,
            CURRENT_BPP,
            CURRENT_R,
            CURRENT_G,
            CURRENT_B,
        >(mode, threshold, prev, current, dst, x + 2);
        packed_luma_difference_mask_pixel::<
            PREV_BPP,
            PREV_R,
            PREV_G,
            PREV_B,
            CURRENT_BPP,
            CURRENT_R,
            CURRENT_G,
            CURRENT_B,
        >(mode, threshold, prev, current, dst, x + 3);
        x += 4;
    }
    while x < len {
        packed_luma_difference_mask_pixel::<
            PREV_BPP,
            PREV_R,
            PREV_G,
            PREV_B,
            CURRENT_BPP,
            CURRENT_R,
            CURRENT_G,
            CURRENT_B,
        >(mode, threshold, prev, current, dst, x);
        x += 1;
    }
}

#[inline(always)]
fn packed_luma_difference_mask_pixel<
    const PREV_BPP: usize,
    const PREV_R: usize,
    const PREV_G: usize,
    const PREV_B: usize,
    const CURRENT_BPP: usize,
    const CURRENT_R: usize,
    const CURRENT_G: usize,
    const CURRENT_B: usize,
>(
    mode: LumaDifferenceMode,
    threshold: u8,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
    x: usize,
) {
    let prev_offset = x * PREV_BPP;
    let current_offset = x * CURRENT_BPP;
    let prev = packed_luma_rgb(
        prev[prev_offset + PREV_R],
        prev[prev_offset + PREV_G],
        prev[prev_offset + PREV_B],
    );
    let current = packed_luma_rgb(
        current[current_offset + CURRENT_R],
        current[current_offset + CURRENT_G],
        current[current_offset + CURRENT_B],
    );
    let delta = match mode {
        LumaDifferenceMode::Absolute => current.abs_diff(prev),
        LumaDifferenceMode::CurrentBrighter => current.saturating_sub(prev),
        LumaDifferenceMode::CurrentDarker => prev.saturating_sub(current),
    };
    dst[x] = 0u8.wrapping_sub((delta > threshold) as u8);
}

#[inline(always)]
fn threshold_state_from_delta(delta: u8, low: u8, high: u8) -> u8 {
    if delta >= high {
        2
    } else if delta >= low {
        1
    } else {
        0
    }
}

#[inline]
fn threshold_state_packed_luma_pair_row_layout<
    const PREV_BPP: usize,
    const PREV_R: usize,
    const PREV_G: usize,
    const PREV_B: usize,
    const CURRENT_BPP: usize,
    const CURRENT_R: usize,
    const CURRENT_G: usize,
    const CURRENT_B: usize,
>(
    low: u8,
    high: u8,
    width: usize,
    prev: &[u8],
    current: &[u8],
    state: &mut [u8],
) {
    let len = width
        .min(state.len())
        .min(prev.len() / PREV_BPP)
        .min(current.len() / CURRENT_BPP);
    let mut x = 0usize;
    while x + 4 <= len {
        threshold_state_packed_luma_pair_pixel::<
            PREV_BPP,
            PREV_R,
            PREV_G,
            PREV_B,
            CURRENT_BPP,
            CURRENT_R,
            CURRENT_G,
            CURRENT_B,
        >(low, high, prev, current, state, x);
        threshold_state_packed_luma_pair_pixel::<
            PREV_BPP,
            PREV_R,
            PREV_G,
            PREV_B,
            CURRENT_BPP,
            CURRENT_R,
            CURRENT_G,
            CURRENT_B,
        >(low, high, prev, current, state, x + 1);
        threshold_state_packed_luma_pair_pixel::<
            PREV_BPP,
            PREV_R,
            PREV_G,
            PREV_B,
            CURRENT_BPP,
            CURRENT_R,
            CURRENT_G,
            CURRENT_B,
        >(low, high, prev, current, state, x + 2);
        threshold_state_packed_luma_pair_pixel::<
            PREV_BPP,
            PREV_R,
            PREV_G,
            PREV_B,
            CURRENT_BPP,
            CURRENT_R,
            CURRENT_G,
            CURRENT_B,
        >(low, high, prev, current, state, x + 3);
        x += 4;
    }
    while x < len {
        threshold_state_packed_luma_pair_pixel::<
            PREV_BPP,
            PREV_R,
            PREV_G,
            PREV_B,
            CURRENT_BPP,
            CURRENT_R,
            CURRENT_G,
            CURRENT_B,
        >(low, high, prev, current, state, x);
        x += 1;
    }
}

#[inline(always)]
fn threshold_state_packed_luma_pair_pixel<
    const PREV_BPP: usize,
    const PREV_R: usize,
    const PREV_G: usize,
    const PREV_B: usize,
    const CURRENT_BPP: usize,
    const CURRENT_R: usize,
    const CURRENT_G: usize,
    const CURRENT_B: usize,
>(
    low: u8,
    high: u8,
    prev: &[u8],
    current: &[u8],
    state: &mut [u8],
    x: usize,
) {
    let prev_offset = x * PREV_BPP;
    let current_offset = x * CURRENT_BPP;
    let prev_luma = packed_luma_rgb(
        prev[prev_offset + PREV_R],
        prev[prev_offset + PREV_G],
        prev[prev_offset + PREV_B],
    );
    let current_luma = packed_luma_rgb(
        current[current_offset + CURRENT_R],
        current[current_offset + CURRENT_G],
        current[current_offset + CURRENT_B],
    );
    state[x] = threshold_state_from_delta(current_luma.abs_diff(prev_luma), low, high);
}

#[inline(always)]
fn hysteresis_state_to_mask_pixel(
    weak: u8,
    strong: u8,
    prev_state: &[u8],
    current_state: &[u8],
    next_state: &[u8],
    len: usize,
    x: usize,
) -> u8 {
    if current_state[x] == strong {
        return 255;
    }
    if current_state[x] != weak {
        return 0;
    }
    let x0 = x.saturating_sub(1);
    let x1 = (x + 1).min(len - 1);
    let keep = prev_state[x0] == strong
        || prev_state[x] == strong
        || prev_state[x1] == strong
        || current_state[x0] == strong
        || current_state[x1] == strong
        || next_state[x0] == strong
        || next_state[x] == strong
        || next_state[x1] == strong;
    0u8.wrapping_sub(keep as u8)
}

#[inline(always)]
fn hysteresis_state_to_mask_interior_pixel(
    weak: u8,
    strong: u8,
    prev_state: &[u8],
    current_state: &[u8],
    next_state: &[u8],
    x: usize,
) -> u8 {
    if current_state[x] == strong {
        return 255;
    }
    if current_state[x] != weak {
        return 0;
    }
    let keep = prev_state[x - 1] == strong
        || prev_state[x] == strong
        || prev_state[x + 1] == strong
        || current_state[x - 1] == strong
        || current_state[x + 1] == strong
        || next_state[x - 1] == strong
        || next_state[x] == strong
        || next_state[x + 1] == strong;
    0u8.wrapping_sub(keep as u8)
}

fn grayscale_arithmetic_packed_luma_pair_row_layout<
    const LHS_BPP: usize,
    const LHS_R: usize,
    const LHS_G: usize,
    const LHS_B: usize,
    const RHS_BPP: usize,
    const RHS_R: usize,
    const RHS_G: usize,
    const RHS_B: usize,
>(
    mode: GrayscaleArithmeticMode,
    threshold: Option<u8>,
    width: usize,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) {
    let len = width
        .min(dst.len())
        .min(lhs.len() / LHS_BPP)
        .min(rhs.len() / RHS_BPP);
    let mut x = 0usize;
    while x + 4 <= len {
        grayscale_arithmetic_packed_luma_pair_pixel::<
            LHS_BPP,
            LHS_R,
            LHS_G,
            LHS_B,
            RHS_BPP,
            RHS_R,
            RHS_G,
            RHS_B,
        >(mode, threshold, lhs, rhs, dst, x);
        grayscale_arithmetic_packed_luma_pair_pixel::<
            LHS_BPP,
            LHS_R,
            LHS_G,
            LHS_B,
            RHS_BPP,
            RHS_R,
            RHS_G,
            RHS_B,
        >(mode, threshold, lhs, rhs, dst, x + 1);
        grayscale_arithmetic_packed_luma_pair_pixel::<
            LHS_BPP,
            LHS_R,
            LHS_G,
            LHS_B,
            RHS_BPP,
            RHS_R,
            RHS_G,
            RHS_B,
        >(mode, threshold, lhs, rhs, dst, x + 2);
        grayscale_arithmetic_packed_luma_pair_pixel::<
            LHS_BPP,
            LHS_R,
            LHS_G,
            LHS_B,
            RHS_BPP,
            RHS_R,
            RHS_G,
            RHS_B,
        >(mode, threshold, lhs, rhs, dst, x + 3);
        x += 4;
    }
    while x < len {
        grayscale_arithmetic_packed_luma_pair_pixel::<
            LHS_BPP,
            LHS_R,
            LHS_G,
            LHS_B,
            RHS_BPP,
            RHS_R,
            RHS_G,
            RHS_B,
        >(mode, threshold, lhs, rhs, dst, x);
        x += 1;
    }
}

#[inline(always)]
fn grayscale_arithmetic_packed_luma_pair_pixel<
    const LHS_BPP: usize,
    const LHS_R: usize,
    const LHS_G: usize,
    const LHS_B: usize,
    const RHS_BPP: usize,
    const RHS_R: usize,
    const RHS_G: usize,
    const RHS_B: usize,
>(
    mode: GrayscaleArithmeticMode,
    threshold: Option<u8>,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
    x: usize,
) {
    let lhs_offset = x * LHS_BPP;
    let rhs_offset = x * RHS_BPP;
    let lhs = packed_luma_rgb(
        lhs[lhs_offset + LHS_R],
        lhs[lhs_offset + LHS_G],
        lhs[lhs_offset + LHS_B],
    );
    let rhs = packed_luma_rgb(
        rhs[rhs_offset + RHS_R],
        rhs[rhs_offset + RHS_G],
        rhs[rhs_offset + RHS_B],
    );
    let value = grayscale_arithmetic_value(mode, lhs, rhs);
    dst[x] = match threshold {
        Some(threshold) => 0u8.wrapping_sub((value >= threshold) as u8),
        None => value,
    };
}

const LUMA_REC601_R: u16 = 77;
const LUMA_REC601_G: u16 = 150;
const LUMA_REC601_B: u16 = 29;
const LUMA_SHIFT: u16 = 8;
const LUMA_ROUND_NEAREST: u16 = 1 << (LUMA_SHIFT - 1);

const LUMA_R: [u16; 256] = weighted_luma_table(LUMA_REC601_R);
const LUMA_G: [u16; 256] = weighted_luma_table(LUMA_REC601_G);
const LUMA_B: [u16; 256] = weighted_luma_table(LUMA_REC601_B);

const fn weighted_luma_table(weight: u16) -> [u16; 256] {
    let mut table = [0u16; 256];
    let mut index = 0usize;
    while index < 256 {
        table[index] = weight * index as u16;
        index += 1;
    }
    table
}

pub fn yuv_to_rgb8(y: u8, u: u8, v: u8) -> Rgb8 {
    let c = (y as i32).saturating_sub(16).max(0);
    let d = u as i32 - 128;
    let e = v as i32 - 128;
    Rgb8 {
        r: clamp_yuv_channel((298 * c + 409 * e + 128) >> 8),
        g: clamp_yuv_channel((298 * c - 100 * d - 208 * e + 128) >> 8),
        b: clamp_yuv_channel((298 * c + 516 * d + 128) >> 8),
    }
}

fn clamp_yuv_channel(value: i32) -> u8 {
    value.clamp(0, 255) as u8
}
