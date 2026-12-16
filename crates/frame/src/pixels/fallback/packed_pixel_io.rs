#[allow(unused_imports)]
use eidos_core::prelude::*;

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
    fill_rgba8_row_with_backend(channels, width, row, color);
}

/// [`fill_rgba8_row`], returning the backend that filled the row: the vector
/// backend when its kernel covered any pixel, otherwise `ScalarSpecialized`.
pub fn fill_rgba8_row_with_backend(
    channels: PackedChannels,
    width: usize,
    row: &mut [u8],
    color: Rgba8,
) -> eidos_core::CvBackendKind {
    let bpp = channels.bytes_per_pixel();
    let len = width.min(row.len() / bpp);
    if len == 0 {
        return eidos_core::CvBackendKind::ScalarSpecialized;
    }
    if matches!(channels, PackedChannels::Rgba | PackedChannels::Bgra) {
        let pattern = packed_rgba_pattern(channels, color);
        return fill_packed4_pattern_row_with_backend(len, row, pattern);
    }
    let mut pixel = [0u8; 4];
    write_rgba8(&mut pixel[..bpp], channels, color);
    for chunk in row.chunks_exact_mut(bpp).take(len) {
        chunk.copy_from_slice(&pixel[..bpp]);
    }
    eidos_core::CvBackendKind::ScalarSpecialized
}

pub fn fill_packed4_pattern_row(width: usize, row: &mut [u8], pattern: [u8; 4]) {
    fill_packed4_pattern_row_with_backend(width, row, pattern);
}

/// [`fill_packed4_pattern_row`], returning the backend that filled the row:
/// the vector backend when its kernel covered any pixel, otherwise
/// `ScalarSpecialized` (the vector kernels skip rows shorter than one vector).
pub fn fill_packed4_pattern_row_with_backend(
    width: usize,
    row: &mut [u8],
    pattern: [u8; 4],
) -> eidos_core::CvBackendKind {
    let len = width.min(row.len() / 4);
    if len == 0 {
        return eidos_core::CvBackendKind::ScalarSpecialized;
    }
    #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
    let mut x = neon::fill_packed4_row(len, row, pattern);
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    let mut x = x86::fill_packed4_row(len, row, pattern);
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux")))
    )))]
    let mut x = 0usize;
    #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
    let backend = if x > 0 {
        crate::NEON_BACKEND
    } else {
        eidos_core::CvBackendKind::ScalarSpecialized
    };
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    let backend = if x > 0 {
        eidos_core::CvBackendKind::X86Sse2
    } else {
        eidos_core::CvBackendKind::ScalarSpecialized
    };
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux")))
    )))]
    let backend = eidos_core::CvBackendKind::ScalarSpecialized;
    while x < len {
        let start = x * 4;
        row[start..start + 4].copy_from_slice(&pattern);
        x += 1;
    }
    backend
}

pub fn fill_u8_row(width: usize, row: &mut [u8], value: u8) {
    fill_u8_row_with_backend(width, row, value);
}

/// [`fill_u8_row`] that also returns the backend that ran: the SIMD backend
/// when its leaf filled any bytes, otherwise scalar.
pub fn fill_u8_row_with_backend(
    width: usize,
    row: &mut [u8],
    value: u8,
) -> eidos_core::CvBackendKind {
    let len = width.min(row.len());
    #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
    let (start, simd_backend) = (
        neon::fill_u8_row(len, row, value),
        crate::NEON_BACKEND,
    );
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    let (start, simd_backend) = (
        x86::fill_u8_row(len, row, value),
        eidos_core::CvBackendKind::X86Sse2,
    );
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    let (start, simd_backend) = (
        rvv::fill_u8_row(len, row, value),
        eidos_core::CvBackendKind::Rvv,
    );
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))),
        all(feature = "rvv", target_arch = "riscv64")
    )))]
    let (start, simd_backend) = (0usize, eidos_core::CvBackendKind::Scalar);
    row[start..len].fill(value);
    if start != 0 {
        simd_backend
    } else {
        eidos_core::CvBackendKind::Scalar
    }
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
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if crate::row_kernels::rvv::copy_bytes(src, dst) {
        return Ok(width);
    }
    dst.copy_from_slice(src);
    Ok(width)
}

pub(crate) fn copy_packed_row(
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

pub fn saturating_sub_constant_u8_row(width: usize, row: &mut [u8], value: u8) {
    let len = width.min(row.len());
    if value == 0 {
        return;
    }
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if rvv::saturating_sub_constant_u8_row(&mut row[..len], value) {
        return;
    }
    #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
    let start = neon::saturating_sub_constant_u8_row(&mut row[..len], value);
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    let start = x86::saturating_sub_constant_u8_row(&mut row[..len], value);
    #[cfg(all(
        feature = "simd",
        not(any(
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
            all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux")))
        ))
    ))]
    let start = crate::row_kernels::simd::saturating_sub_constant_u8_prefix(&mut row[..len], value);
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))),
        feature = "simd"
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
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if rvv::masked_saturating_add_else_sub_u8_row(&mask[..len], &mut row[..len], add_value, sub_value) {
        return;
    }
    #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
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
    #[cfg(all(
        feature = "simd",
        not(any(
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
            all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux")))
        ))
    ))]
    let start = crate::row_kernels::simd::masked_saturating_add_else_sub_u8_prefix(
        &mask[..len],
        &mut row[..len],
        add_value,
        sub_value,
    );
    #[cfg(not(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))),
        feature = "simd"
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
    LUMA_REC601_R * u16::from(r) + LUMA_REC601_G * u16::from(g) + LUMA_REC601_B * u16::from(b)
}
