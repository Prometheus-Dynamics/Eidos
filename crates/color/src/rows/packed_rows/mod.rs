use super::color_math::{
    encoded_lab_tables, encoded_lab_to_rgb8_with_tables, hsv_to_rgb, linear_to_srgb_unit_table,
    rgb_to_encoded_lab_fixed_tables, rgb_to_encoded_lab_fixed_with_tables, rgb_to_hsv,
    rgb_to_ycbcr, rgb_to_ycbcr_centered_postshift, ycbcr_to_rgb,
};
use crate::{ColorAdjustConfig, EidosResult, Rgb8};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{CvBackendKind, EidosError, LumaFrame};
use eidos_frame::{
    FrameFormatClass, PackedChannels, read_rgb8, try_rgb_to_ycbcr_packed_row_accelerated,
    try_ycbcr_to_rgb_packed_row_accelerated, write_rgb8,
};

mod adjust_vector;
mod channel_order;
mod decoded_hsv_rows;
mod encoded_hsv_rows;
mod hls_luv_vector;
mod hsv_mask_vector;
mod hsv_vector;
mod lab_vector;
mod opencv_space_rows;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod spaces_rvv;
pub(crate) use opencv_space_rows::{
    hls_to_rgb_row, luv_to_rgb_row, rgb_to_hls_row, rgb_to_luv_row, rgb_to_xyz_row, xyz_to_rgb_row,
};
mod pixel_vector;
mod stats_vector;
mod vector_pixels;
mod xyz_vector;
mod ycbcr_vector;
pub(crate) use channel_order::PackedChannelOrderPlan;
use channel_order::{PackedColorConversionPlan, PackedConversionMode, rgba_offsets};
pub(crate) use hsv_mask_vector::{hsv_range_mask_on_lanes, hsv_range_mask_row};
pub(crate) use pixel_vector::{
    alpha_premultiply_row, alpha_unpremultiply_row, clear_unmasked_row, luma_range_mask_row,
    or_mask_into_row, or_masks_row, rounded_luma_row, swap_red_blue_in_place_row,
    yuyv_luma_range_mask_row,
};
pub(crate) use stats_vector::{ChannelSums, channel_sums_row};
pub(crate) use vector_pixels::{
    lane_backend, luma_lanes, packed_lanes, packed_row_hint, store_rgb,
};

pub(crate) struct PackedAdjustmentPlan {
    config: ColorAdjustConfig,
    channels: PackedChannels,
    width: usize,
    lut: Option<[u8; 256]>,
    /// `lut` as lane arithmetic, where it is affine and the lanes win.
    affine: Option<adjust_vector::AffineBytes>,
    /// Whether `lut` runs on vector lanes: where table lookups are native
    /// byte shuffles (AVX2, NEON), and on `wide` per [`WIDE_COLOR_TABLE`];
    /// SSE2 and the portable arrays keep the scalar table loop.
    vector_table: bool,
}

/// Whether the affine adjustment rows run for `channels` on this backend:
/// on every native backend (1.3-1.4x the lane tables on AVX2), and on
/// `wide` for three-byte rows only (1.2x the scalar table on x86-64; four-
/// byte rows measured 0.94x, its alpha select being portable). The portable
/// arrays keep the scalar table.
fn affine_lanes(channels: PackedChannels) -> bool {
    match lane_backend() {
        CvBackendKind::ScalarSpecialized => false,
        CvBackendKind::PortableSimd => channels.bytes_per_pixel() == 3,
        _ => true,
    }
}

/// `wide` has no native `lookup256`: the lane table gathers byte by byte
/// and measured 0.83x of the scalar table on x86-64, 0.86x on the CM5.
const WIDE_COLOR_TABLE: bool = false;

impl PackedAdjustmentPlan {
    pub(crate) fn new(config: ColorAdjustConfig, channels: PackedChannels, width: usize) -> Self {
        let lut =
            (config.saturation == 1.0 && config.hue_degrees == 0.0).then(|| adjustment_lut(config));
        let vector_table = lut.is_some() && packed_lanes(WIDE_COLOR_TABLE);
        let affine = lut
            .as_ref()
            .filter(|_| affine_lanes(channels))
            .and_then(|lut| adjust_vector::AffineBytes::fit(lut, config.contrast));
        Self {
            config,
            channels,
            width,
            lut,
            affine,
            vector_table,
        }
    }

    /// Adjusts one row in place and returns the backend that wrote it.
    pub(crate) fn apply_row(&self, row: &mut [u8]) -> CvBackendKind {
        if let Some(lut) = &self.lut {
            if let Some(form) = self.affine {
                let alpha = self.channels.bytes_per_pixel() == 4;
                let bytes = (self.width * self.channels.bytes_per_pixel()).min(row.len());
                let row = &mut row[..bytes];
                let (done, backend) = adjust_vector::affine_bytes_row(form, alpha, row);
                for (index, byte) in row.iter_mut().enumerate().skip(done) {
                    if !(alpha && index % 4 == 3) {
                        *byte = lut[usize::from(*byte)];
                    }
                }
                return if 2 * done > bytes {
                    backend
                } else {
                    CvBackendKind::ScalarSpecialized
                };
            }
            if self.vector_table {
                return pixel_vector::color_table_row(self.channels, lut, self.width, row);
            }
            adjust_row_with_lut(self.channels, self.width, row, lut);
            return CvBackendKind::ScalarSpecialized;
        }
        let bpp = self.channels.bytes_per_pixel();
        for pixel in row.chunks_exact_mut(bpp).take(self.width) {
            adjust_pixel(self.config, self.channels, pixel);
        }
        CvBackendKind::ScalarSpecialized
    }
}

fn adjust_row_with_lut(channels: PackedChannels, width: usize, row: &mut [u8], lut: &[u8; 256]) {
    let bpp = channels.bytes_per_pixel();
    let offsets = rgba_offsets(channels);
    for pixel in row.chunks_exact_mut(bpp).take(width) {
        pixel[offsets.r] = lut[pixel[offsets.r] as usize];
        pixel[offsets.g] = lut[pixel[offsets.g] as usize];
        pixel[offsets.b] = lut[pixel[offsets.b] as usize];
    }
}

fn adjustment_lut(config: ColorAdjustConfig) -> [u8; 256] {
    let mut lut = [0; 256];
    for (value, adjusted) in lut.iter_mut().enumerate() {
        *adjusted = adjust_channel(value as u8, config);
    }
    lut
}

fn adjust_pixel(config: ColorAdjustConfig, channels: PackedChannels, pixel: &mut [u8]) {
    let rgb = read_rgb8(pixel, channels);
    let mut adjusted = Rgb8 {
        r: adjust_channel(rgb.r, config),
        g: adjust_channel(rgb.g, config),
        b: adjust_channel(rgb.b, config),
    };
    if config.saturation != 1.0 || config.hue_degrees != 0.0 {
        let (mut h, mut s, v) = rgb_to_hsv(adjusted.r, adjusted.g, adjusted.b);
        h = (h + config.hue_degrees).rem_euclid(360.0);
        s = (s * config.saturation).clamp(0.0, 1.0);
        adjusted = hsv_to_rgb(h, s, v);
    }
    write_rgb8(pixel, channels, adjusted);
}

fn adjust_channel(value: u8, config: ColorAdjustConfig) -> u8 {
    let adjusted = ((value as f32 - 128.0) * config.contrast) + 128.0 + config.brightness;
    adjusted.round().clamp(0.0, 255.0) as u8
}

pub(crate) fn validate_luma_dst(dst: &LumaFrame) -> EidosResult<()> {
    let descriptor = dst.as_frame().descriptor();
    if matches!(
        FrameFormatClass::from_fourcc(descriptor.fourcc),
        FrameFormatClass::Luma8
    ) {
        Ok(())
    } else {
        Err(EidosError::InvalidRasterRole {
            role: dst.role(),
            fourcc: descriptor.fourcc,
        })
    }
}

/// Converts one packed row between channel orders and returns the backend
/// that wrote it.
pub(crate) fn channel_swap_row(
    plan: PackedChannelOrderPlan,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> eidos_core::CvBackendKind {
    plan.apply_row(width, src, dst)
}

// The `wide` verdicts below ([`packed_lanes`]) come from Myra colorspace
// cells, lanes against the scalar rows, on x86-64 and on the CM5.

/// RGB to HSV on `wide`: the lanes win only between four-byte layouts on
/// x86-64 (1.08-1.10x); every pair with a three-byte side lost there
/// (0.83-0.98x), and every pair on the CM5 (0.69x).
pub(crate) fn wide_rgb_to_hsv(src: PackedChannels, dst: PackedChannels) -> bool {
    cfg!(target_arch = "x86_64") && src.bytes_per_pixel() == 4 && dst.bytes_per_pixel() == 4
}

/// Whether the pair's red and blue bytes change places.
fn swaps_red_blue(src: PackedChannels, dst: PackedChannels) -> bool {
    let red_first = |channels| matches!(channels, PackedChannels::Rgb | PackedChannels::Rgba);
    red_first(src) != red_first(dst)
}

/// HSV to RGB on `wide`: the lanes win for four-byte same-layout pairs
/// (1.7x on x86-64, 1.3x on the CM5) and on x86-64 wherever red and blue
/// swap (1.4-1.7x); elsewhere the scalar rows are 1.1-1.25x faster.
pub(crate) fn wide_hsv_to_rgb(src: PackedChannels, dst: PackedChannels) -> bool {
    (src == dst && src.bytes_per_pixel() == 4)
        || (cfg!(target_arch = "x86_64") && swaps_red_blue(src, dst))
}

/// RGB to YCbCr on `wide`: the lanes win for every pair on x86-64 (1.9x
/// geomean) but on the CM5 only where red and blue swap (1.2-1.6x); its
/// same-order scalar rows are 1.6-2.5x faster.
pub(crate) fn wide_rgb_to_ycbcr(src: PackedChannels, dst: PackedChannels) -> bool {
    cfg!(target_arch = "x86_64") || swaps_red_blue(src, dst)
}

/// YCbCr to RGB on `wide`: as [`wide_rgb_to_ycbcr`] (2.3x on x86-64), but
/// on the CM5 the four-byte swaps keep their scalar cross-layout rows,
/// which beat the lanes 1.6x there.
pub(crate) fn wide_ycbcr_to_rgb(src: PackedChannels, dst: PackedChannels) -> bool {
    cfg!(target_arch = "x86_64")
        || (swaps_red_blue(src, dst) && src.bytes_per_pixel() + dst.bytes_per_pixel() < 8)
}

/// RGB to encoded HSV for one row. The vector kernel runs where channels
/// split natively (AVX2, NEON) and on `wide` per [`wide_rgb_to_hsv`]; on
/// SSE2 and the portable arrays the scalar tables measured faster.
pub(crate) fn rgb_to_hsv_row(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> EidosResult<CvBackendKind> {
    if packed_lanes(wide_rgb_to_hsv(src_channels, dst_channels)) {
        return hsv_vector::rgb_to_hsv_row(src_channels, dst_channels, width, src, dst);
    }
    encoded_hsv_rows::transform_row(src_channels, dst_channels, width, src, dst);
    Ok(CvBackendKind::ScalarSpecialized)
}

/// Encoded HSV to RGB for one row, routed as [`rgb_to_hsv_row`] with
/// [`wide_hsv_to_rgb`].
pub(crate) fn hsv_to_rgb_row(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> EidosResult<CvBackendKind> {
    if packed_lanes(wide_hsv_to_rgb(src_channels, dst_channels)) {
        return vector_pixels::map_rgb_row(
            hsv_vector::HsvToRgb,
            src_channels,
            dst_channels,
            width,
            src,
            dst,
        );
    }
    decoded_hsv_rows::transform_row(src_channels, dst_channels, width, src, dst);
    Ok(CvBackendKind::ScalarSpecialized)
}

/// On RVV a strip-mined row loop (`spaces_rvv::affine3_row`). Otherwise
/// uses the vector kernel where the backend splits channels natively
/// (AVX2, NEON) and on `wide` per [`wide_rgb_to_ycbcr`]; elsewhere the
/// scalar rows measured faster.
pub(crate) fn rgb_to_ycbcr_rows(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<CvBackendKind> {
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if let Some(result) = spaces_rvv::affine3_rows(
        &spaces_rvv::RGB_TO_YCBCR,
        src_channels,
        dst_channels,
        width,
        src,
        dst,
    ) {
        return result;
    }
    if !packed_lanes(wide_rgb_to_ycbcr(src_channels, dst_channels)) {
        return rgb_to_ycbcr_rows_scalar(src_channels, dst_channels, width, src, dst);
    }
    vector_pixels::map_rgb_rows(
        ycbcr_vector::RgbToYcbcr,
        src_channels,
        dst_channels,
        width,
        src,
        dst,
    )
}

fn rgb_to_ycbcr_rows_scalar(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<CvBackendKind> {
    if let Some(backend) = transform_bpp4_rows_accelerated(
        src_channels,
        dst_channels,
        width,
        src,
        dst,
        try_rgb_to_ycbcr_packed_row_accelerated,
    ) {
        return Ok(backend);
    }
    if use_centered_rgb_to_ycbcr_route(src_channels, dst_channels) {
        transform_centered_rgb_to_ycbcr_rows(src_channels, dst_channels, width, src, dst)?;
    } else {
        transform_legacy_rgb_to_ycbcr_rows(src_channels, dst_channels, width, src, dst)?;
    }
    Ok(CvBackendKind::ScalarSpecialized)
}

/// [`rgb_to_ycbcr_rows`] for one row, the unit the Rayon executor runs. It
/// takes the same routes; mixed layouts use the shared row helpers.
pub(crate) fn rgb_to_ycbcr_row(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> EidosResult<CvBackendKind> {
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if let Some(backend) = spaces_rvv::affine3_row(
        &spaces_rvv::RGB_TO_YCBCR,
        src_channels,
        dst_channels,
        width,
        src,
        dst,
    ) {
        return Ok(backend);
    }
    if packed_lanes(wide_rgb_to_ycbcr(src_channels, dst_channels)) {
        return vector_pixels::map_rgb_row(
            ycbcr_vector::RgbToYcbcr,
            src_channels,
            dst_channels,
            width,
            src,
            dst,
        );
    }
    if let Some(backend) =
        try_rgb_to_ycbcr_packed_row_accelerated(src_channels, dst_channels, width, src, dst)
    {
        return Ok(backend);
    }
    if use_centered_rgb_to_ycbcr_route(src_channels, dst_channels) {
        centered_rgb_to_ycbcr_row(src_channels, dst_channels, width, src, dst);
    } else {
        transform_packed_rgb_row(src_channels, dst_channels, width, src, dst, rgb_to_ycbcr);
    }
    Ok(CvBackendKind::ScalarSpecialized)
}

#[inline(never)]
fn transform_legacy_rgb_to_ycbcr_rows(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    transform_packed_rgb_rows(src_channels, dst_channels, width, src, dst, rgb_to_ycbcr)
}

#[inline]
fn use_centered_rgb_to_ycbcr_route(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
) -> bool {
    matches!(
        (src_channels, dst_channels),
        (PackedChannels::Rgb, PackedChannels::Rgb)
            | (PackedChannels::Rgb, PackedChannels::Rgba)
            | (PackedChannels::Bgr, PackedChannels::Bgra)
            | (PackedChannels::Rgba, PackedChannels::Rgba)
            | (PackedChannels::Bgra, PackedChannels::Bgra)
    )
}

const CENTERED_ALPHA_NONE: u8 = 0;
const CENTERED_ALPHA_OPAQUE: u8 = 1;
const CENTERED_ALPHA_COPY: u8 = 2;

#[inline(never)]
fn transform_centered_rgb_to_ycbcr_rows(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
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
                reason: "packed color conversion source row is outside frame data",
            });
            return;
        };
        centered_rgb_to_ycbcr_row(
            src_channels,
            dst_channels,
            width,
            src_row.data(),
            dst_row.data(),
        );
    });
    result
}

/// One row of the centered route, for the layouts
/// [`use_centered_rgb_to_ycbcr_route`] selects.
#[inline(always)]
fn centered_rgb_to_ycbcr_row(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    match (src_channels, dst_channels) {
        (PackedChannels::Rgb, PackedChannels::Rgb) => {
            centered_rgb_to_ycbcr_layout_row::<3, 3, 0, 1, 2, 0, 1, 2, CENTERED_ALPHA_NONE>(
                width, src, dst,
            )
        }
        (PackedChannels::Rgb, PackedChannels::Rgba) => {
            centered_rgb_to_ycbcr_layout_row::<3, 4, 0, 1, 2, 0, 1, 2, CENTERED_ALPHA_OPAQUE>(
                width, src, dst,
            )
        }
        (PackedChannels::Bgr, PackedChannels::Bgra) => {
            centered_rgb_to_ycbcr_layout_row::<3, 4, 2, 1, 0, 2, 1, 0, CENTERED_ALPHA_OPAQUE>(
                width, src, dst,
            )
        }
        (PackedChannels::Rgba, PackedChannels::Rgba) => {
            centered_rgb_to_ycbcr_layout_row::<4, 4, 0, 1, 2, 0, 1, 2, CENTERED_ALPHA_COPY>(
                width, src, dst,
            )
        }
        (PackedChannels::Bgra, PackedChannels::Bgra) => {
            centered_rgb_to_ycbcr_layout_row::<4, 4, 2, 1, 0, 2, 1, 0, CENTERED_ALPHA_COPY>(
                width, src, dst,
            )
        }
        _ => unreachable!("non-selected route reached centered RGB-to-YCbCr rows"),
    }
}

#[inline(always)]
fn centered_rgb_to_ycbcr_layout_row<
    const SRC_BPP: usize,
    const DST_BPP: usize,
    const SRC_R: usize,
    const SRC_G: usize,
    const SRC_B: usize,
    const DST_R: usize,
    const DST_G: usize,
    const DST_B: usize,
    const ALPHA_POLICY: u8,
>(
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    for (src_pixel, dst_pixel) in src
        .chunks_exact(SRC_BPP)
        .zip(dst.chunks_exact_mut(DST_BPP))
        .take(width)
    {
        let converted = rgb_to_ycbcr_centered_postshift(Rgb8 {
            r: src_pixel[SRC_R],
            g: src_pixel[SRC_G],
            b: src_pixel[SRC_B],
        });
        dst_pixel[DST_R] = converted.r;
        dst_pixel[DST_G] = converted.g;
        dst_pixel[DST_B] = converted.b;
        match ALPHA_POLICY {
            CENTERED_ALPHA_NONE => {}
            CENTERED_ALPHA_OPAQUE => dst_pixel[3] = 255,
            CENTERED_ALPHA_COPY => dst_pixel[3] = src_pixel[3],
            _ => unreachable!("invalid centered RGB-to-YCbCr alpha policy"),
        }
    }
}

/// Routed as [`rgb_to_ycbcr_rows`], with [`wide_rgb_to_ycbcr`].
pub(crate) fn ycbcr_to_rgb_rows(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<CvBackendKind> {
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if let Some(result) = spaces_rvv::affine3_rows(
        &spaces_rvv::YCBCR_TO_RGB,
        src_channels,
        dst_channels,
        width,
        src,
        dst,
    ) {
        return result;
    }
    if !packed_lanes(wide_ycbcr_to_rgb(src_channels, dst_channels)) {
        return ycbcr_to_rgb_rows_scalar(src_channels, dst_channels, width, src, dst);
    }
    vector_pixels::map_rgb_rows(
        ycbcr_vector::YcbcrToRgb,
        src_channels,
        dst_channels,
        width,
        src,
        dst,
    )
}

fn ycbcr_to_rgb_rows_scalar(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<CvBackendKind> {
    if let Some(backend) = transform_bpp4_rows_accelerated(
        src_channels,
        dst_channels,
        width,
        src,
        dst,
        try_ycbcr_to_rgb_packed_row_accelerated,
    ) {
        return Ok(backend);
    }
    if matches!(
        (src_channels, dst_channels),
        (PackedChannels::Rgba, PackedChannels::Bgra) | (PackedChannels::Bgra, PackedChannels::Rgba)
    ) {
        transform_packed_rgb_bpp4_cross_layout_rows(src_channels, width, src, dst, ycbcr_to_rgb)?;
    } else {
        transform_packed_rgb_rows(src_channels, dst_channels, width, src, dst, ycbcr_to_rgb)?;
    }
    Ok(CvBackendKind::ScalarSpecialized)
}

/// [`ycbcr_to_rgb_rows`] for one row, the unit the Rayon executor runs.
pub(crate) fn ycbcr_to_rgb_row(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> EidosResult<CvBackendKind> {
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if let Some(backend) = spaces_rvv::affine3_row(
        &spaces_rvv::YCBCR_TO_RGB,
        src_channels,
        dst_channels,
        width,
        src,
        dst,
    ) {
        return Ok(backend);
    }
    if packed_lanes(wide_ycbcr_to_rgb(src_channels, dst_channels)) {
        return vector_pixels::map_rgb_row(
            ycbcr_vector::YcbcrToRgb,
            src_channels,
            dst_channels,
            width,
            src,
            dst,
        );
    }
    if let Some(backend) =
        try_ycbcr_to_rgb_packed_row_accelerated(src_channels, dst_channels, width, src, dst)
    {
        return Ok(backend);
    }
    if matches!(
        (src_channels, dst_channels),
        (PackedChannels::Rgba, PackedChannels::Bgra) | (PackedChannels::Bgra, PackedChannels::Rgba)
    ) {
        packed_rgb_bpp4_cross_layout_row(src_channels, width, src, dst, ycbcr_to_rgb);
    } else {
        transform_packed_rgb_row(src_channels, dst_channels, width, src, dst, ycbcr_to_rgb);
    }
    Ok(CvBackendKind::ScalarSpecialized)
}

/// A hardware packed row kernel that returns its backend when it ran.
type AcceleratedPackedRow =
    fn(PackedChannels, PackedChannels, usize, &[u8], &mut [u8]) -> Option<CvBackendKind>;

/// Runs a hardware bpp4 row kernel over every row and returns its backend,
/// or `None` when any row was not handled so the caller's scalar route
/// rewrites the whole frame. A frame with no rows reports `None`; the scalar
/// route then has nothing to write either.
fn transform_bpp4_rows_accelerated(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    transform: AcceleratedPackedRow,
) -> Option<CvBackendKind> {
    if !matches!(
        (src_channels, dst_channels),
        (
            PackedChannels::Rgba | PackedChannels::Bgra,
            PackedChannels::Rgba | PackedChannels::Bgra
        )
    ) {
        return None;
    }
    let mut ok = true;
    let mut backend = None;
    dst.for_each_row_mut(|y, mut dst_row| {
        if !ok {
            return;
        }
        let Some(src_row) = src.row(y) else {
            ok = false;
            return;
        };
        backend = transform(
            src_channels,
            dst_channels,
            width,
            src_row.data(),
            dst_row.data(),
        );
        ok = backend.is_some();
    });
    if ok { backend } else { None }
}

fn transform_packed_rgb_bpp4_cross_layout_rows<F>(
    src_channels: PackedChannels,
    width: usize,
    src: &eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    mut convert: F,
) -> EidosResult<()>
where
    F: FnMut(Rgb8) -> Rgb8,
{
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "packed color conversion source row is outside frame data",
            });
            return;
        };
        packed_rgb_bpp4_cross_layout_row(
            src_channels,
            width,
            src_row.data(),
            dst_row.data(),
            &mut convert,
        );
    });
    result
}

/// One row between the four-byte layouts with red and blue swapped,
/// copying alpha.
#[inline(always)]
fn packed_rgb_bpp4_cross_layout_row<F>(
    src_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
    convert: F,
) where
    F: FnMut(Rgb8) -> Rgb8,
{
    match src_channels {
        PackedChannels::Rgba => {
            packed_rgb_bpp4_layout_row::<0, 1, 2, 2, 1, 0, F>(width, src, dst, convert)
        }
        PackedChannels::Bgra => {
            packed_rgb_bpp4_layout_row::<2, 1, 0, 0, 1, 2, F>(width, src, dst, convert)
        }
        PackedChannels::Rgb | PackedChannels::Bgr => {
            unreachable!("non-bpp4 source reached bpp4 cross-layout conversion")
        }
    }
}

#[inline(always)]
fn packed_rgb_bpp4_layout_row<
    const SRC_R: usize,
    const SRC_G: usize,
    const SRC_B: usize,
    const DST_R: usize,
    const DST_G: usize,
    const DST_B: usize,
    F,
>(
    width: usize,
    src: &[u8],
    dst: &mut [u8],
    mut convert: F,
) where
    F: FnMut(Rgb8) -> Rgb8,
{
    for (src_pixel, dst_pixel) in src.chunks_exact(4).zip(dst.chunks_exact_mut(4)).take(width) {
        let converted = convert(Rgb8 {
            r: src_pixel[SRC_R],
            g: src_pixel[SRC_G],
            b: src_pixel[SRC_B],
        });
        dst_pixel[DST_R] = converted.r;
        dst_pixel[DST_G] = converted.g;
        dst_pixel[DST_B] = converted.b;
        dst_pixel[3] = src_pixel[3];
    }
}

/// Whether the Lab kernels run on lanes: on AVX2 only, whose native
/// 32-bit gather feeds them. Elsewhere the gathers are per-lane loops and
/// the lanes lost to the scalar tables (Myra cells against the scalar rows,
/// x86-64): 0.22x on the portable arrays, 0.69x on `wide`. NEON's gathers
/// are lane by lane; it runs the lanes for the rest of the arithmetic
/// (written, untested on board).
pub(crate) fn lab_lanes() -> bool {
    // RVV gathers natively (`vluxei32`, `vluxei8`), as AVX2 does.
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if lane_backend() == CvBackendKind::Rvv {
        return true;
    }
    matches!(lane_backend(), CvBackendKind::X86Avx2 | CvBackendKind::Neon)
}

/// RGB to encoded Lab for one row.
pub(crate) fn rgb_to_lab_row(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> EidosResult<CvBackendKind> {
    if lab_lanes() {
        return vector_pixels::map_rgb_row(
            lab_vector::RgbToLab::new(),
            src_channels,
            dst_channels,
            width,
            src,
            dst,
        );
    }
    let (lab_f, xyz, encode) = rgb_to_encoded_lab_fixed_tables();
    let convert = |rgb| rgb_to_encoded_lab_fixed_with_tables(rgb, lab_f, xyz, encode);
    if src_channels == dst_channels {
        transform_packed_rgb_row_same_layout_indexed(src_channels, width, src, dst, convert);
    } else {
        transform_packed_rgb_row(src_channels, dst_channels, width, src, dst, convert);
    }
    Ok(CvBackendKind::ScalarSpecialized)
}

/// Encoded Lab to RGB for one row.
pub(crate) fn lab_to_rgb_row(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> EidosResult<CvBackendKind> {
    // Since the rows run as whole-row bands the lanes beat the scalar
    // tables for every pair: 1.16-1.32x where red and blue swap, 1.04-1.2x
    // for same-order pairs from 640x480 to 1080p, a tie at 4K.
    if lab_lanes() {
        return vector_pixels::map_rgb_row(
            lab_vector::LabToRgb::new(),
            src_channels,
            dst_channels,
            width,
            src,
            dst,
        );
    }
    let lab = encoded_lab_tables();
    let srgb = linear_to_srgb_unit_table();
    if src_channels == dst_channels {
        lab_to_rgb_row_same_layout(src_channels, width, src, dst, lab, srgb);
    } else {
        transform_packed_rgb_row(src_channels, dst_channels, width, src, dst, |rgb| {
            encoded_lab_to_rgb8_with_tables(rgb.r, rgb.g, rgb.b, lab, srgb)
        });
    }
    Ok(CvBackendKind::ScalarSpecialized)
}

fn lab_to_rgb_row_same_layout(
    channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
    lab: &super::color_math::EncodedLabTables,
    srgb: &[u8; 8_192],
) {
    match channels {
        PackedChannels::Rgb => {
            let len = width * 3;
            let src_data = &src[..len];
            let dst_data = &mut dst[..len];
            let mut index = 0;
            while index < len {
                let converted = encoded_lab_to_rgb8_with_tables(
                    src_data[index],
                    src_data[index + 1],
                    src_data[index + 2],
                    lab,
                    srgb,
                );
                dst_data[index] = converted.r;
                dst_data[index + 1] = converted.g;
                dst_data[index + 2] = converted.b;
                index += 3;
            }
        }
        PackedChannels::Bgr => {
            let len = width * 3;
            let src_data = &src[..len];
            let dst_data = &mut dst[..len];
            let mut index = 0;
            while index < len {
                let converted = encoded_lab_to_rgb8_with_tables(
                    src_data[index + 2],
                    src_data[index + 1],
                    src_data[index],
                    lab,
                    srgb,
                );
                dst_data[index + 2] = converted.r;
                dst_data[index + 1] = converted.g;
                dst_data[index] = converted.b;
                index += 3;
            }
        }
        PackedChannels::Rgba => {
            let len = width * 4;
            let src_data = &src[..len];
            let dst_data = &mut dst[..len];
            let mut index = 0;
            while index < len {
                let converted = encoded_lab_to_rgb8_with_tables(
                    src_data[index],
                    src_data[index + 1],
                    src_data[index + 2],
                    lab,
                    srgb,
                );
                dst_data[index] = converted.r;
                dst_data[index + 1] = converted.g;
                dst_data[index + 2] = converted.b;
                dst_data[index + 3] = src_data[index + 3];
                index += 4;
            }
        }
        PackedChannels::Bgra => {
            let len = width * 4;
            let src_data = &src[..len];
            let dst_data = &mut dst[..len];
            let mut index = 0;
            while index < len {
                let converted = encoded_lab_to_rgb8_with_tables(
                    src_data[index + 2],
                    src_data[index + 1],
                    src_data[index],
                    lab,
                    srgb,
                );
                dst_data[index + 2] = converted.r;
                dst_data[index + 1] = converted.g;
                dst_data[index] = converted.b;
                dst_data[index + 3] = src_data[index + 3];
                index += 4;
            }
        }
    }
}

// The YCbCr scalar rows keep their frame loops: routed through the row
// helpers below they measured slower on mixed layouts.
fn transform_packed_rgb_rows<F>(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    mut convert: F,
) -> EidosResult<()>
where
    F: FnMut(Rgb8) -> Rgb8,
{
    let plan = PackedColorConversionPlan::new(src_channels, dst_channels);
    if plan.mode == PackedConversionMode::SameLayout {
        return transform_packed_rgb_rows_same_layout(src_channels, width, src, dst, convert);
    }
    if plan.mode == PackedConversionMode::AlphaChange {
        return transform_packed_rgb_rows_alpha_change(src_channels, width, src, dst, convert);
    }
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "packed color conversion source row is outside frame data",
            });
            return;
        };
        for (src_pixel, dst_pixel) in src_row
            .data()
            .chunks_exact(plan.src_bpp)
            .zip(dst_row.data().chunks_exact_mut(plan.dst_bpp))
            .take(width)
        {
            let converted = convert(Rgb8 {
                r: src_pixel[plan.src_offsets.r],
                g: src_pixel[plan.src_offsets.g],
                b: src_pixel[plan.src_offsets.b],
            });
            dst_pixel[plan.dst_offsets.r] = converted.r;
            dst_pixel[plan.dst_offsets.g] = converted.g;
            dst_pixel[plan.dst_offsets.b] = converted.b;
            if let Some(dst_a) = plan.dst_offsets.a {
                dst_pixel[dst_a] = plan
                    .src_offsets
                    .a
                    .map(|src_a| src_pixel[src_a])
                    .unwrap_or(255);
            }
        }
    });
    result
}

fn transform_packed_rgb_rows_alpha_change<F>(
    src_channels: PackedChannels,
    width: usize,
    src: &eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    mut convert: F,
) -> EidosResult<()>
where
    F: FnMut(Rgb8) -> Rgb8,
{
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "packed color conversion source row is outside frame data",
            });
            return;
        };
        match src_channels {
            PackedChannels::Rgb => {
                for (src_pixel, dst_pixel) in src_row
                    .data()
                    .chunks_exact(3)
                    .zip(dst_row.data().chunks_exact_mut(4))
                    .take(width)
                {
                    let converted = convert(Rgb8 {
                        r: src_pixel[0],
                        g: src_pixel[1],
                        b: src_pixel[2],
                    });
                    dst_pixel[0] = converted.r;
                    dst_pixel[1] = converted.g;
                    dst_pixel[2] = converted.b;
                    dst_pixel[3] = 255;
                }
            }
            PackedChannels::Rgba => {
                for (src_pixel, dst_pixel) in src_row
                    .data()
                    .chunks_exact(4)
                    .zip(dst_row.data().chunks_exact_mut(3))
                    .take(width)
                {
                    let converted = convert(Rgb8 {
                        r: src_pixel[0],
                        g: src_pixel[1],
                        b: src_pixel[2],
                    });
                    dst_pixel[0] = converted.r;
                    dst_pixel[1] = converted.g;
                    dst_pixel[2] = converted.b;
                }
            }
            PackedChannels::Bgr => {
                for (src_pixel, dst_pixel) in src_row
                    .data()
                    .chunks_exact(3)
                    .zip(dst_row.data().chunks_exact_mut(4))
                    .take(width)
                {
                    let converted = convert(Rgb8 {
                        r: src_pixel[2],
                        g: src_pixel[1],
                        b: src_pixel[0],
                    });
                    dst_pixel[0] = converted.b;
                    dst_pixel[1] = converted.g;
                    dst_pixel[2] = converted.r;
                    dst_pixel[3] = 255;
                }
            }
            PackedChannels::Bgra => {
                for (src_pixel, dst_pixel) in src_row
                    .data()
                    .chunks_exact(4)
                    .zip(dst_row.data().chunks_exact_mut(3))
                    .take(width)
                {
                    let converted = convert(Rgb8 {
                        r: src_pixel[2],
                        g: src_pixel[1],
                        b: src_pixel[0],
                    });
                    dst_pixel[0] = converted.b;
                    dst_pixel[1] = converted.g;
                    dst_pixel[2] = converted.r;
                }
            }
        }
    });
    result
}

fn transform_packed_rgb_rows_same_layout<F>(
    channels: PackedChannels,
    width: usize,
    src: &eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    mut convert: F,
) -> EidosResult<()>
where
    F: FnMut(Rgb8) -> Rgb8,
{
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "packed color conversion source row is outside frame data",
            });
            return;
        };
        match channels {
            PackedChannels::Rgb => {
                for (src_pixel, dst_pixel) in src_row
                    .data()
                    .chunks_exact(3)
                    .zip(dst_row.data().chunks_exact_mut(3))
                    .take(width)
                {
                    let converted = convert(Rgb8 {
                        r: src_pixel[0],
                        g: src_pixel[1],
                        b: src_pixel[2],
                    });
                    dst_pixel[0] = converted.r;
                    dst_pixel[1] = converted.g;
                    dst_pixel[2] = converted.b;
                }
            }
            PackedChannels::Bgr => {
                for (src_pixel, dst_pixel) in src_row
                    .data()
                    .chunks_exact(3)
                    .zip(dst_row.data().chunks_exact_mut(3))
                    .take(width)
                {
                    let converted = convert(Rgb8 {
                        r: src_pixel[2],
                        g: src_pixel[1],
                        b: src_pixel[0],
                    });
                    dst_pixel[2] = converted.r;
                    dst_pixel[1] = converted.g;
                    dst_pixel[0] = converted.b;
                }
            }
            PackedChannels::Rgba => {
                for (src_pixel, dst_pixel) in src_row
                    .data()
                    .chunks_exact(4)
                    .zip(dst_row.data().chunks_exact_mut(4))
                    .take(width)
                {
                    let converted = convert(Rgb8 {
                        r: src_pixel[0],
                        g: src_pixel[1],
                        b: src_pixel[2],
                    });
                    dst_pixel[0] = converted.r;
                    dst_pixel[1] = converted.g;
                    dst_pixel[2] = converted.b;
                    dst_pixel[3] = src_pixel[3];
                }
            }
            PackedChannels::Bgra => {
                for (src_pixel, dst_pixel) in src_row
                    .data()
                    .chunks_exact(4)
                    .zip(dst_row.data().chunks_exact_mut(4))
                    .take(width)
                {
                    let converted = convert(Rgb8 {
                        r: src_pixel[2],
                        g: src_pixel[1],
                        b: src_pixel[0],
                    });
                    dst_pixel[2] = converted.r;
                    dst_pixel[1] = converted.g;
                    dst_pixel[0] = converted.b;
                    dst_pixel[3] = src_pixel[3];
                }
            }
        }
    });
    result
}

#[inline(always)]
fn transform_packed_rgb_row<F>(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
    mut convert: F,
) where
    F: FnMut(Rgb8) -> Rgb8,
{
    let plan = PackedColorConversionPlan::new(src_channels, dst_channels);
    if plan.mode == PackedConversionMode::SameLayout {
        return transform_packed_rgb_row_same_layout(src_channels, width, src, dst, convert);
    }
    if plan.mode == PackedConversionMode::AlphaChange {
        return transform_packed_rgb_row_alpha_change(src_channels, width, src, dst, convert);
    }
    for (src_pixel, dst_pixel) in src
        .chunks_exact(plan.src_bpp)
        .zip(dst.chunks_exact_mut(plan.dst_bpp))
        .take(width)
    {
        let converted = convert(Rgb8 {
            r: src_pixel[plan.src_offsets.r],
            g: src_pixel[plan.src_offsets.g],
            b: src_pixel[plan.src_offsets.b],
        });
        dst_pixel[plan.dst_offsets.r] = converted.r;
        dst_pixel[plan.dst_offsets.g] = converted.g;
        dst_pixel[plan.dst_offsets.b] = converted.b;
        if let Some(dst_a) = plan.dst_offsets.a {
            dst_pixel[dst_a] = plan
                .src_offsets
                .a
                .map(|src_a| src_pixel[src_a])
                .unwrap_or(255);
        }
    }
}

#[inline(always)]
fn transform_packed_rgb_row_alpha_change<F>(
    src_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
    mut convert: F,
) where
    F: FnMut(Rgb8) -> Rgb8,
{
    match src_channels {
        PackedChannels::Rgb => {
            for (src_pixel, dst_pixel) in
                src.chunks_exact(3).zip(dst.chunks_exact_mut(4)).take(width)
            {
                let converted = convert(Rgb8 {
                    r: src_pixel[0],
                    g: src_pixel[1],
                    b: src_pixel[2],
                });
                dst_pixel[0] = converted.r;
                dst_pixel[1] = converted.g;
                dst_pixel[2] = converted.b;
                dst_pixel[3] = 255;
            }
        }
        PackedChannels::Rgba => {
            for (src_pixel, dst_pixel) in
                src.chunks_exact(4).zip(dst.chunks_exact_mut(3)).take(width)
            {
                let converted = convert(Rgb8 {
                    r: src_pixel[0],
                    g: src_pixel[1],
                    b: src_pixel[2],
                });
                dst_pixel[0] = converted.r;
                dst_pixel[1] = converted.g;
                dst_pixel[2] = converted.b;
            }
        }
        PackedChannels::Bgr => {
            for (src_pixel, dst_pixel) in
                src.chunks_exact(3).zip(dst.chunks_exact_mut(4)).take(width)
            {
                let converted = convert(Rgb8 {
                    r: src_pixel[2],
                    g: src_pixel[1],
                    b: src_pixel[0],
                });
                dst_pixel[0] = converted.b;
                dst_pixel[1] = converted.g;
                dst_pixel[2] = converted.r;
                dst_pixel[3] = 255;
            }
        }
        PackedChannels::Bgra => {
            for (src_pixel, dst_pixel) in
                src.chunks_exact(4).zip(dst.chunks_exact_mut(3)).take(width)
            {
                let converted = convert(Rgb8 {
                    r: src_pixel[2],
                    g: src_pixel[1],
                    b: src_pixel[0],
                });
                dst_pixel[0] = converted.b;
                dst_pixel[1] = converted.g;
                dst_pixel[2] = converted.r;
            }
        }
    }
}

#[inline(always)]
fn transform_packed_rgb_row_same_layout<F>(
    channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
    mut convert: F,
) where
    F: FnMut(Rgb8) -> Rgb8,
{
    match channels {
        PackedChannels::Rgb => {
            for (src_pixel, dst_pixel) in
                src.chunks_exact(3).zip(dst.chunks_exact_mut(3)).take(width)
            {
                let converted = convert(Rgb8 {
                    r: src_pixel[0],
                    g: src_pixel[1],
                    b: src_pixel[2],
                });
                dst_pixel[0] = converted.r;
                dst_pixel[1] = converted.g;
                dst_pixel[2] = converted.b;
            }
        }
        PackedChannels::Bgr => {
            for (src_pixel, dst_pixel) in
                src.chunks_exact(3).zip(dst.chunks_exact_mut(3)).take(width)
            {
                let converted = convert(Rgb8 {
                    r: src_pixel[2],
                    g: src_pixel[1],
                    b: src_pixel[0],
                });
                dst_pixel[2] = converted.r;
                dst_pixel[1] = converted.g;
                dst_pixel[0] = converted.b;
            }
        }
        PackedChannels::Rgba => {
            for (src_pixel, dst_pixel) in
                src.chunks_exact(4).zip(dst.chunks_exact_mut(4)).take(width)
            {
                let converted = convert(Rgb8 {
                    r: src_pixel[0],
                    g: src_pixel[1],
                    b: src_pixel[2],
                });
                dst_pixel[0] = converted.r;
                dst_pixel[1] = converted.g;
                dst_pixel[2] = converted.b;
                dst_pixel[3] = src_pixel[3];
            }
        }
        PackedChannels::Bgra => {
            for (src_pixel, dst_pixel) in
                src.chunks_exact(4).zip(dst.chunks_exact_mut(4)).take(width)
            {
                let converted = convert(Rgb8 {
                    r: src_pixel[2],
                    g: src_pixel[1],
                    b: src_pixel[0],
                });
                dst_pixel[2] = converted.r;
                dst_pixel[1] = converted.g;
                dst_pixel[0] = converted.b;
                dst_pixel[3] = src_pixel[3];
            }
        }
    }
}

#[inline(always)]
fn transform_packed_rgb_row_same_layout_indexed<F>(
    channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
    mut convert: F,
) where
    F: FnMut(Rgb8) -> Rgb8,
{
    match channels {
        PackedChannels::Rgb => {
            let len = width * 3;
            let src_data = &src[..len];
            let dst_data = &mut dst[..len];
            let mut index = 0;
            while index < len {
                let converted = convert(Rgb8 {
                    r: src_data[index],
                    g: src_data[index + 1],
                    b: src_data[index + 2],
                });
                dst_data[index] = converted.r;
                dst_data[index + 1] = converted.g;
                dst_data[index + 2] = converted.b;
                index += 3;
            }
        }
        PackedChannels::Bgr => {
            let len = width * 3;
            let src_data = &src[..len];
            let dst_data = &mut dst[..len];
            let mut index = 0;
            while index < len {
                let converted = convert(Rgb8 {
                    r: src_data[index + 2],
                    g: src_data[index + 1],
                    b: src_data[index],
                });
                dst_data[index + 2] = converted.r;
                dst_data[index + 1] = converted.g;
                dst_data[index] = converted.b;
                index += 3;
            }
        }
        PackedChannels::Rgba => {
            let len = width * 4;
            let src_data = &src[..len];
            let dst_data = &mut dst[..len];
            let mut index = 0;
            while index < len {
                let converted = convert(Rgb8 {
                    r: src_data[index],
                    g: src_data[index + 1],
                    b: src_data[index + 2],
                });
                dst_data[index] = converted.r;
                dst_data[index + 1] = converted.g;
                dst_data[index + 2] = converted.b;
                dst_data[index + 3] = src_data[index + 3];
                index += 4;
            }
        }
        PackedChannels::Bgra => {
            let len = width * 4;
            let src_data = &src[..len];
            let dst_data = &mut dst[..len];
            let mut index = 0;
            while index < len {
                let converted = convert(Rgb8 {
                    r: src_data[index + 2],
                    g: src_data[index + 1],
                    b: src_data[index],
                });
                dst_data[index + 2] = converted.r;
                dst_data[index + 1] = converted.g;
                dst_data[index] = converted.b;
                dst_data[index + 3] = src_data[index + 3];
                index += 4;
            }
        }
    }
}

#[cfg(test)]
mod rgb_to_ycbcr_route_tests {
    use super::*;

    #[test]
    fn centered_postshift_is_bounded_to_the_five_benchmarked_physical_routes() {
        const CHANNELS: [PackedChannels; 4] = [
            PackedChannels::Rgb,
            PackedChannels::Bgr,
            PackedChannels::Rgba,
            PackedChannels::Bgra,
        ];
        const CENTERED: [(PackedChannels, PackedChannels); 5] = [
            (PackedChannels::Rgb, PackedChannels::Rgb),
            (PackedChannels::Rgb, PackedChannels::Rgba),
            (PackedChannels::Bgr, PackedChannels::Bgra),
            (PackedChannels::Rgba, PackedChannels::Rgba),
            (PackedChannels::Bgra, PackedChannels::Bgra),
        ];

        for src in CHANNELS {
            for dst in CHANNELS {
                assert_eq!(
                    use_centered_rgb_to_ycbcr_route(src, dst),
                    CENTERED.contains(&(src, dst)),
                    "unexpected RGB-to-YCbCr route selection for {src:?}->{dst:?}",
                );
            }
        }
    }
}
