//! The HLS, XYZ and Luv conversions: scalar packed rows, every pair of the
//! six packed layouts, like the other colour-space operations.

use super::*;
use crate::rows::{
    encoded_hls_to_rgb, encoded_luv_to_rgb, hls_to_rgb_row, luv_to_rgb_row, rgb_to_encoded_hls,
    rgb_to_encoded_luv, rgb_to_hls_row, rgb_to_luv_row, rgb_to_xyz_row, rgb_to_xyz8,
    xyz_to_rgb_row, xyz8_to_rgb,
};
use crate::{
    HlsToRgbFrame, LuvToRgbFrame, RgbToHlsFrame, RgbToLuvFrame, RgbToXyzFrame, XyzToRgbFrame,
};

/// Declares a pixel-mapped colour-space operation: paths, constructor,
/// telemetry, and the whole-frame, prepared and ROI entry points.
macro_rules! impl_pixel_colorspace {
    ($type:ident, $operation_id:expr, $paths:ident, $algorithm:ident, $row:ident, $pixel:expr) => {
        impl_packed_colorspace_paths!($type, $operation_id, $paths);

        impl $type {
            pub fn prepare(
                &self,
                src: &FrameLease,
                dst: &FrameLease,
            ) -> EidosResult<PreparedColorConvertPlan> {
                PreparedColorConvertPlan::new(ColorConversionAlgorithm::$algorithm, src, dst)
            }

            pub fn apply(&mut self, args: ColorConvertArgs<'_>) -> EidosResult<()> {
                let (input, output_format) = (args.src.descriptor(), args.dst.descriptor().fourcc);
                measure_color(&mut self.metrics, &input, output_format, None, || {
                    convert_packed_color(args, PackedColorTransform::Row($row))
                })
            }

            pub fn apply_prepared(
                &mut self,
                plan: PreparedColorConvertPlan,
                args: ColorConvertArgs<'_>,
            ) -> EidosResult<()> {
                let (input, output_format) = (args.src.descriptor(), args.dst.descriptor().fourcc);
                measure_color(&mut self.metrics, &input, output_format, None, || {
                    convert_packed_color_prepared(
                        validate_algorithm(plan, ColorConversionAlgorithm::$algorithm)?,
                        args,
                    )
                })
            }

            pub fn apply_roi(&mut self, args: ColorConvertRoiArgs<'_>) -> EidosResult<()> {
                let (input, output_format) = (args.src.descriptor(), args.dst.descriptor().fourcc);
                let roi = Some(args.roi);
                let pixel: fn(crate::Rgb8) -> crate::Rgb8 = $pixel;
                measure_color(&mut self.metrics, &input, output_format, roi, || {
                    convert_packed_color_roi(args, |rgba| {
                        let out = pixel(crate::Rgb8 {
                            r: rgba.r,
                            g: rgba.g,
                            b: rgba.b,
                        });
                        Rgba8 {
                            r: out.r,
                            g: out.g,
                            b: out.b,
                            a: rgba.a,
                        }
                    })
                })
            }
        }
    };
}

impl_pixel_colorspace!(
    RgbToHlsFrame,
    CvOperationId::ColorRgbToHls,
    RGB_TO_HLS_PATHS,
    RgbToHls,
    rgb_to_hls_row,
    rgb_to_encoded_hls
);
impl_pixel_colorspace!(
    HlsToRgbFrame,
    CvOperationId::ColorHlsToRgb,
    HLS_TO_RGB_PATHS,
    HlsToRgb,
    hls_to_rgb_row,
    |p| encoded_hls_to_rgb(p.r, p.g, p.b)
);
impl_pixel_colorspace!(
    RgbToXyzFrame,
    CvOperationId::ColorRgbToXyz,
    RGB_TO_XYZ_PATHS,
    RgbToXyz,
    rgb_to_xyz_row,
    rgb_to_xyz8
);
impl_pixel_colorspace!(
    XyzToRgbFrame,
    CvOperationId::ColorXyzToRgb,
    XYZ_TO_RGB_PATHS,
    XyzToRgb,
    xyz_to_rgb_row,
    xyz8_to_rgb
);
impl_pixel_colorspace!(
    RgbToLuvFrame,
    CvOperationId::ColorRgbToLuv,
    RGB_TO_LUV_PATHS,
    RgbToLuv,
    rgb_to_luv_row,
    rgb_to_encoded_luv
);
impl_pixel_colorspace!(
    LuvToRgbFrame,
    CvOperationId::ColorLuvToRgb,
    LUV_TO_RGB_PATHS,
    LuvToRgb,
    luv_to_rgb_row,
    |p| encoded_luv_to_rgb(p.r, p.g, p.b)
);
