//! Rows of the HLS, XYZ and Luv conversions: scalar per-pixel maps through
//! the shared packed-layout row walkers.

use super::transform_packed_rgb_row;
use crate::rows::color_math::{
    encoded_hls_to_rgb, encoded_luv_to_rgb, rgb_to_encoded_hls, rgb_to_encoded_luv, rgb_to_xyz8,
    xyz8_to_rgb,
};
use crate::{EidosResult, Rgb8};
use eidos_core::CvBackendKind;
use eidos_frame::PackedChannels;

macro_rules! pixel_rows {
    ($($(#[$doc:meta])* $name:ident => $convert:expr;)*) => {$(
        $(#[$doc])*
        pub(crate) fn $name(
            src_channels: PackedChannels,
            dst_channels: PackedChannels,
            width: usize,
            src: &[u8],
            dst: &mut [u8],
        ) -> EidosResult<CvBackendKind> {
            transform_packed_rgb_row(src_channels, dst_channels, width, src, dst, $convert);
            Ok(CvBackendKind::ScalarSpecialized)
        }
    )*};
}

pixel_rows! {
    /// RGB to 8-bit HLS (H, L, S in the R, G, B slots).
    rgb_to_hls_row => rgb_to_encoded_hls;
    /// 8-bit HLS back to RGB.
    hls_to_rgb_row => |p: Rgb8| encoded_hls_to_rgb(p.r, p.g, p.b);
    /// RGB to 8-bit XYZ.
    rgb_to_xyz_row => rgb_to_xyz8;
    /// 8-bit XYZ back to RGB.
    xyz_to_rgb_row => xyz8_to_rgb;
    /// sRGB to 8-bit L*u*v*.
    rgb_to_luv_row => rgb_to_encoded_luv;
    /// 8-bit L*u*v* back to sRGB.
    luv_to_rgb_row => |p: Rgb8| encoded_luv_to_rgb(p.r, p.g, p.b);
}
