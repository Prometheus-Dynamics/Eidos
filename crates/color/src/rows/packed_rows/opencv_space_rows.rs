//! Rows of the HLS, XYZ and Luv conversions: the vector lanes on AVX2 and
//! NEON, else scalar per-pixel maps through the shared packed-layout row
//! walkers.

use super::hls_luv_vector::{HlsToRgb, LuvToRgb, RgbToHls, RgbToLuv};
use super::xyz_vector::Xyz3x3;
use super::{packed_lanes, transform_packed_rgb_row, vector_pixels};
use crate::rows::color_math::{
    RGB_TO_XYZ_FIXED, XYZ_TO_RGB_FIXED, encoded_hls_to_rgb, encoded_luv_to_rgb, rgb_to_encoded_hls,
    rgb_to_encoded_luv, rgb_to_xyz8, xyz8_to_rgb,
};
use crate::{EidosResult, Rgb8};
use eidos_core::CvBackendKind;
use eidos_frame::PackedChannels;

/// Whether the HLS and Luv rows run the vector lanes: AVX2 and NEON.
fn hls_luv_lanes() -> bool {
    matches!(
        vector_pixels::lane_backend(),
        CvBackendKind::X86Avx2 | CvBackendKind::Neon
    )
}

macro_rules! pixel_rows {
    ($($(#[$doc:meta])* $name:ident, $lanes:expr => $convert:expr;)*) => {$(
        $(#[$doc])*
        pub(crate) fn $name(
            src_channels: PackedChannels,
            dst_channels: PackedChannels,
            width: usize,
            src: &[u8],
            dst: &mut [u8],
        ) -> EidosResult<CvBackendKind> {
            #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
            if let Some(backend) =
                super::spaces_rvv::$name(src_channels, dst_channels, width, src, dst)
            {
                return Ok(backend);
            }
            if hls_luv_lanes() {
                return vector_pixels::map_rgb_row($lanes, src_channels, dst_channels, width, src, dst);
            }
            transform_packed_rgb_row(src_channels, dst_channels, width, src, dst, $convert);
            Ok(CvBackendKind::ScalarSpecialized)
        }
    )*};
}

pixel_rows! {
    /// RGB to 8-bit HLS (H, L, S in the R, G, B slots).
    rgb_to_hls_row, RgbToHls => rgb_to_encoded_hls;
    /// 8-bit HLS back to RGB.
    hls_to_rgb_row, HlsToRgb => |p: Rgb8| encoded_hls_to_rgb(p.r, p.g, p.b);
    /// sRGB to 8-bit L*u*v*.
    rgb_to_luv_row, RgbToLuv::new() => rgb_to_encoded_luv;
    /// 8-bit L*u*v* back to sRGB.
    luv_to_rgb_row, LuvToRgb::new() => |p: Rgb8| encoded_luv_to_rgb(p.r, p.g, p.b);
}

/// RGB to 8-bit XYZ: on RVV a strip-mined row loop
/// (`spaces_rvv::affine3_row`), else the vector rows where channels split natively (AVX2,
/// NEON, RVV), else the scalar rows.
pub(crate) fn rgb_to_xyz_row(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> EidosResult<CvBackendKind> {
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if let Some(backend) = super::spaces_rvv::affine3_row(
        &super::spaces_rvv::RGB_TO_XYZ,
        src_channels,
        dst_channels,
        width,
        src,
        dst,
    ) {
        return Ok(backend);
    }
    if packed_lanes(false) {
        return vector_pixels::map_rgb_row(
            Xyz3x3(&RGB_TO_XYZ_FIXED),
            src_channels,
            dst_channels,
            width,
            src,
            dst,
        );
    }
    transform_packed_rgb_row(src_channels, dst_channels, width, src, dst, rgb_to_xyz8);
    Ok(CvBackendKind::ScalarSpecialized)
}

/// 8-bit XYZ back to RGB, routed as [`rgb_to_xyz_row`].
pub(crate) fn xyz_to_rgb_row(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> EidosResult<CvBackendKind> {
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if let Some(backend) = super::spaces_rvv::affine3_row(
        &super::spaces_rvv::XYZ_TO_RGB,
        src_channels,
        dst_channels,
        width,
        src,
        dst,
    ) {
        return Ok(backend);
    }
    if packed_lanes(false) {
        return vector_pixels::map_rgb_row(
            Xyz3x3(&XYZ_TO_RGB_FIXED),
            src_channels,
            dst_channels,
            width,
            src,
            dst,
        );
    }
    transform_packed_rgb_row(src_channels, dst_channels, width, src, dst, xyz8_to_rgb);
    Ok(CvBackendKind::ScalarSpecialized)
}
