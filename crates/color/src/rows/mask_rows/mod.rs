use super::color_math::{rgb_to_hsl, rgb_to_hsv};
use crate::{ColorMaskConfig, EidosResult, HslRange, HsvRange, Rgb8};
use eidos_core::{CvBackendKind, EidosError, Rgba8};
use eidos_frame::{
    PackedChannels, PackedColorChannel, packed_channel_range_mask_row, range_mask_strided_u8_row,
    range_mask_u8_row_with_backend, read_rgba8, rgb8_luma, yuv_to_rgb8,
};

/// Writes the packed color mask and returns the backend of its per-pixel
/// test: the vector rows for a luma range, scalar range tests otherwise.
pub(crate) fn mask_rows(
    config: &ColorMaskConfig,
    channels: PackedChannels,
    width: usize,
    src: &eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<CvBackendKind> {
    if let ColorMaskConfig::LumaRange { min, max } = config {
        return mask_luma_range_rows(*min, *max, channels, width, src, dst);
    }
    if let ColorMaskConfig::AlphaRange { min, max } = config {
        return mask_alpha_range_rows(*min, *max, channels, width, src, dst)
            .map(|()| CvBackendKind::ScalarSpecialized);
    }
    if let ColorMaskConfig::RgbRange { min, max } = config {
        return mask_rgb_range_rows(*min, *max, channels, width, src, dst)
            .map(|()| CvBackendKind::ScalarSpecialized);
    }
    if let ColorMaskConfig::RgbRanges(ranges) = config {
        return mask_rgb_ranges_rows(ranges, channels, width, src, dst)
            .map(|()| CvBackendKind::ScalarSpecialized);
    }
    if let ColorMaskConfig::HsvRange(range) = config
        && super::packed_rows::hsv_range_mask_on_lanes()
    {
        return mask_hsv_range_rows(*range, channels, width, src, dst);
    }
    let bpp = channels.bytes_per_pixel();
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "color mask source row is outside frame data",
            });
            return;
        };
        let src_data = src_row.data();
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            let start = match x.checked_mul(bpp) {
                Some(start) => start,
                None => {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "packed color byte offset overflowed",
                    });
                    return;
                }
            };
            let Some(pixel) = src_data.get(start..start + bpp) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "packed color pixel is outside row data",
                });
                return;
            };
            let rgba = read_rgba8(pixel, channels);
            *dst = if color_matches(config, rgba) { 255 } else { 0 };
        }
    });
    result.map(|()| CvBackendKind::ScalarSpecialized)
}

/// HSV range rows on the vector lanes, one row at a time.
fn mask_hsv_range_rows(
    range: HsvRange,
    channels: PackedChannels,
    width: usize,
    src: &eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<CvBackendKind> {
    let mut backend = CvBackendKind::ScalarSpecialized;
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "color mask source row is outside frame data",
            });
            return;
        };
        match super::packed_rows::hsv_range_mask_row(
            range,
            channels,
            width,
            src_row.data(),
            dst_row.data(),
        ) {
            Ok(ran) => backend = ran,
            Err(error) => result = Err(error),
        }
    });
    result.map(|()| backend)
}

fn mask_rgb_range_rows(
    min: Rgb8,
    max: Rgb8,
    channels: PackedChannels,
    width: usize,
    src: &eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let bpp = channels.bytes_per_pixel();
    let (r_index, g_index, b_index) = rgb_offsets(channels);
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "color RGB range mask source row is outside frame data",
            });
            return;
        };
        for (pixel, dst) in src_row
            .data()
            .chunks_exact(bpp)
            .zip(dst_row.data().iter_mut())
            .take(width)
        {
            *dst = if (min.r..=max.r).contains(&pixel[r_index])
                && (min.g..=max.g).contains(&pixel[g_index])
                && (min.b..=max.b).contains(&pixel[b_index])
            {
                255
            } else {
                0
            };
        }
    });
    result
}

fn mask_rgb_ranges_rows(
    ranges: &[(Rgb8, Rgb8)],
    channels: PackedChannels,
    width: usize,
    src: &eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let bpp = channels.bytes_per_pixel();
    let (r_index, g_index, b_index) = rgb_offsets(channels);
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "color RGB ranges mask source row is outside frame data",
            });
            return;
        };
        for (pixel, dst) in src_row
            .data()
            .chunks_exact(bpp)
            .zip(dst_row.data().iter_mut())
            .take(width)
        {
            let rgb = Rgb8 {
                r: pixel[r_index],
                g: pixel[g_index],
                b: pixel[b_index],
            };
            *dst = if rgb_matches_any(rgb, ranges) { 255 } else { 0 };
        }
    });
    result
}

fn mask_alpha_range_rows(
    min: u8,
    max: u8,
    channels: PackedChannels,
    width: usize,
    src: &eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "color alpha mask source row is outside frame data",
            });
            return;
        };
        result = packed_channel_range_mask_row(
            channels,
            PackedColorChannel::Alpha,
            min,
            max,
            width,
            src_row.data(),
            dst_row.data(),
        )
        .map(|_| ());
    });
    result
}

/// Where a luma-range mask reads its luma.
#[derive(Clone, Copy)]
pub(crate) enum LumaRangeSource {
    /// Packed RGB, with whether the vector rows run: on native lanes (x86,
    /// NEON). Only the Rayon route reads packed rows here; serially they
    /// keep the frame loop of [`mask_luma_range_rows`].
    Packed(PackedChannels, bool),
    /// Every other byte of a `YUYV` row.
    Yuyv,
    /// An `NV12` luma plane row.
    Nv12,
}

/// Writes one row of a luma-range mask and returns the backend that wrote
/// it. `src` is the source row, or the luma plane row for `NV12`.
pub(crate) fn luma_range_source_row(
    source: LumaRangeSource,
    min: u8,
    max: u8,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> EidosResult<CvBackendKind> {
    match source {
        LumaRangeSource::Packed(channels, native) => {
            Ok(packed_luma_range_row(native, channels, min, max, width, src, dst).0)
        }
        LumaRangeSource::Yuyv => {
            let pixels = width.min(dst.len());
            if src.len() >= 2 * pixels {
                return Ok(crate::rows::yuyv_luma_range_mask_row(
                    min, max, pixels, src, dst,
                ));
            }
            // A row shorter than two bytes per pixel keeps the strided
            // scalar row and its error.
            range_mask_strided_u8_row(min, max, 2, width, src, dst)
                .map(|_| CvBackendKind::ScalarSpecialized)
        }
        LumaRangeSource::Nv12 => {
            range_mask_u8_row_with_backend(min, max, width, src, dst).map(|(_, backend)| backend)
        }
    }
}

/// One packed luma-range row: the vector rows on native lanes (x86, NEON);
/// the portable lanes lose to the scalar luma rows plus a byte range test.
/// Returns the backend that wrote it and the pixels it wrote.
#[inline(always)]
fn packed_luma_range_row(
    native: bool,
    channels: PackedChannels,
    min: u8,
    max: u8,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> (CvBackendKind, usize) {
    let pixels = width
        .min(src.len() / channels.bytes_per_pixel())
        .min(dst.len());
    let dst = &mut dst[..pixels];
    let backend = if native {
        crate::rows::luma_range_mask_row(channels, min, max, pixels, src, dst)
    } else {
        // The shared row kernel writes the same truncating Rec.601 luma as
        // `rgb8_luma`; the range test then runs as one branch-free byte loop.
        eidos_frame::packed_luma_row(channels, pixels, src, dst);
        luma_range_mask_in_place(min, max, dst);
        CvBackendKind::ScalarSpecialized
    };
    (backend, pixels)
}

/// Packed luma-range rows in a frame loop of their own, the serial route.
fn mask_luma_range_rows(
    min: u8,
    max: u8,
    channels: PackedChannels,
    width: usize,
    src: &eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<CvBackendKind> {
    let native = crate::rows::luma_lanes();
    let (result, backend) =
        eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
            let mut result = Ok(());
            dst.for_each_row_mut(|y, mut dst_row| {
                if result.is_err() {
                    return;
                }
                let Some(src_row) = src.row(y) else {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "color mask source row is outside frame data",
                    });
                    return;
                };
                let (backend, pixels) = packed_luma_range_row(
                    native,
                    channels,
                    min,
                    max,
                    width,
                    src_row.data(),
                    dst_row.data(),
                );
                eidos_frame::backend_tally::note(backend, pixels);
            });
            result
        });
    result.map(|()| backend)
}

/// Replaces each luma byte with 255 when it lies in `min..=max`, else 0.
///
/// An empty range (`min > max`) selects nothing, matching `RangeInclusive`.
fn luma_range_mask_in_place(min: u8, max: u8, values: &mut [u8]) {
    if min > max {
        values.fill(0);
        return;
    }
    let span = max - min;
    for value in values {
        *value = if value.wrapping_sub(min) <= span {
            255
        } else {
            0
        };
    }
}

fn rgb_offsets(channels: PackedChannels) -> (usize, usize, usize) {
    match channels {
        PackedChannels::Rgb | PackedChannels::Rgba => (0, 1, 2),
        PackedChannels::Bgr | PackedChannels::Bgra => (2, 1, 0),
    }
}

pub(crate) fn mask_yuyv_rows(
    config: &ColorMaskConfig,
    width: usize,
    src: &eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "YUYV color mask source row is outside frame data",
            });
            return;
        };
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            let pair = x & !1;
            let start = pair.saturating_mul(2);
            let y_offset = if x.is_multiple_of(2) { 0 } else { 2 };
            let Some(pixel) = src_row.data().get(start..start + 4) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "YUYV color mask pixel is outside row data",
                });
                return;
            };
            let rgb = yuv_to_rgb8(pixel[y_offset], pixel[1], pixel[3]);
            *dst = if color_matches(
                config,
                Rgba8 {
                    r: rgb.r,
                    g: rgb.g,
                    b: rgb.b,
                    a: 255,
                },
            ) {
                255
            } else {
                0
            };
        }
    });
    result
}

/// Writes the NV12 color mask for any range but a luma range (see
/// [`luma_range_source_row`]): scalar YUV to RGB conversion and matching.
pub(crate) fn mask_nv12_rows(
    config: &ColorMaskConfig,
    width: usize,
    y_rows: &eidos_core::VisibleRows<'_>,
    uv_rows: &eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<CvBackendKind> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(y_row) = y_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "NV12 luma row is outside frame data",
            });
            return;
        };
        let Some(uv_row) = uv_rows.row(y / 2) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "NV12 chroma row is outside frame data",
            });
            return;
        };
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            let uv_start = (x / 2).saturating_mul(2);
            let Some(uv) = uv_row.data().get(uv_start..uv_start + 2) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "NV12 chroma sample is outside row data",
                });
                return;
            };
            let rgb = yuv_to_rgb8(y_row.data()[x], uv[0], uv[1]);
            *dst = if color_matches(
                config,
                Rgba8 {
                    r: rgb.r,
                    g: rgb.g,
                    b: rgb.b,
                    a: 255,
                },
            ) {
                255
            } else {
                0
            };
        }
    });
    result.map(|()| CvBackendKind::ScalarSpecialized)
}

pub(crate) fn color_matches(config: &ColorMaskConfig, rgba: Rgba8) -> bool {
    let rgb = Rgb8 {
        r: rgba.r,
        g: rgba.g,
        b: rgba.b,
    };
    match config {
        ColorMaskConfig::RgbRange { min, max } => rgb_matches(rgb, *min, *max),
        ColorMaskConfig::RgbRanges(ranges) => rgb_matches_any(rgb, ranges),
        ColorMaskConfig::HsvRange(range) => hsv_matches(rgb_to_hsv(rgb.r, rgb.g, rgb.b), *range),
        ColorMaskConfig::HsvRanges(ranges) => {
            let hsv = rgb_to_hsv(rgb.r, rgb.g, rgb.b);
            ranges.iter().any(|range| hsv_matches(hsv, *range))
        }
        ColorMaskConfig::HslRange(range) => hsl_matches(rgb_to_hsl(rgb.r, rgb.g, rgb.b), *range),
        ColorMaskConfig::LumaRange { min, max } => (*min..=*max).contains(&rgb8_luma(rgb)),
        ColorMaskConfig::AlphaRange { min, max } => (*min..=*max).contains(&rgba.a),
    }
}

fn rgb_matches(rgb: Rgb8, min: Rgb8, max: Rgb8) -> bool {
    (min.r..=max.r).contains(&rgb.r)
        && (min.g..=max.g).contains(&rgb.g)
        && (min.b..=max.b).contains(&rgb.b)
}

fn rgb_matches_any(rgb: Rgb8, ranges: &[(Rgb8, Rgb8)]) -> bool {
    ranges.iter().any(|(min, max)| rgb_matches(rgb, *min, *max))
}

fn hsv_matches((h, s, v): (f32, f32, f32), range: HsvRange) -> bool {
    let hue_matches = if range.min_h <= range.max_h {
        h >= range.min_h && h <= range.max_h
    } else {
        h >= range.min_h || h <= range.max_h
    };
    hue_matches && s >= range.min_s && s <= range.max_s && v >= range.min_v && v <= range.max_v
}

fn hsl_matches((h, s, l): (f32, f32, f32), range: HslRange) -> bool {
    let hue_matches = if range.min_h <= range.max_h {
        h >= range.min_h && h <= range.max_h
    } else {
        h >= range.min_h || h <= range.max_h
    };
    hue_matches && s >= range.min_s && s <= range.max_s && l >= range.min_l && l <= range.max_l
}
