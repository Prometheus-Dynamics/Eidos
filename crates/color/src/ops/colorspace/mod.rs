use super::*;
use crate::ops::baseline::{
    PackedColorTransform, convert_packed_color, convert_packed_color_prepared,
    convert_packed_color_roi,
};
use eidos_core::{FrameLease, FrameLeaseCompat as _};

pub(crate) const RGB_TO_YCBCR: PackedColorTransform =
    PackedColorTransform::Split(rgb_to_ycbcr_rows, rgb_to_ycbcr_row);
pub(crate) const YCBCR_TO_RGB: PackedColorTransform =
    PackedColorTransform::Split(ycbcr_to_rgb_rows, ycbcr_to_rgb_row);

/// Declares a packed color-space operation's paths, constructor and
/// telemetry.
///
/// The color-space transform is independent of the physical channel order and
/// alpha presence, so all six supported packed layouts can be paired.
macro_rules! impl_packed_colorspace_paths {
    ($type:ident, $operation_id:expr, $paths:ident) => {
        static $paths: [CvPathDeclaration; 36] = packed_conversion_paths($operation_id);

        impl $type {
            pub fn new() -> Self {
                Self {
                    metrics: CvMetricsState::new($operation_id),
                }
            }
        }

        impl Default for $type {
            fn default() -> Self {
                Self::new()
            }
        }

        eidos_core::impl_cv_instrumented_op!($type, $operation_id, paths = &$paths);
    };
}

mod opencv_spaces;

impl_packed_colorspace_paths!(
    RgbToHsvFrame,
    CvOperationId::ColorRgbToHsv,
    RGB_TO_HSV_PATHS
);
impl_packed_colorspace_paths!(
    HsvToRgbFrame,
    CvOperationId::ColorHsvToRgb,
    HSV_TO_RGB_PATHS
);
impl_packed_colorspace_paths!(
    RgbToYcbcrFrame,
    CvOperationId::ColorRgbToYcbcr,
    RGB_TO_YCBCR_PATHS
);
impl_packed_colorspace_paths!(
    YcbcrToRgbFrame,
    CvOperationId::ColorYcbcrToRgb,
    YCBCR_TO_RGB_PATHS
);
impl_packed_colorspace_paths!(
    RgbToLabFrame,
    CvOperationId::ColorRgbToLab,
    RGB_TO_LAB_PATHS
);
impl_packed_colorspace_paths!(
    LabToRgbFrame,
    CvOperationId::ColorLabToRgb,
    LAB_TO_RGB_PATHS
);

fn validate_algorithm(
    plan: PreparedColorConvertPlan,
    expected: ColorConversionAlgorithm,
) -> EidosResult<PreparedColorConvertPlan> {
    if plan.algorithm == expected {
        Ok(plan)
    } else {
        Err(EidosError::IncompatibleFrames {
            reason: "prepared color conversion plan algorithm does not match operation",
        })
    }
}

impl RgbToHsvFrame {
    pub fn prepare(
        &self,
        src: &FrameLease,
        dst: &FrameLease,
    ) -> EidosResult<PreparedColorConvertPlan> {
        PreparedColorConvertPlan::new(ColorConversionAlgorithm::RgbToHsv, src, dst)
    }

    pub fn apply(&mut self, args: ColorConvertArgs<'_>) -> EidosResult<()> {
        let (input, output_format) = (args.src.descriptor(), args.dst.descriptor().fourcc);
        measure_color(&mut self.metrics, &input, output_format, None, || {
            convert_packed_color(args, PackedColorTransform::Row(rgb_to_hsv_row))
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
                validate_algorithm(plan, ColorConversionAlgorithm::RgbToHsv)?,
                args,
            )
        })
    }

    pub fn apply_roi(&mut self, args: ColorConvertRoiArgs<'_>) -> EidosResult<()> {
        let (input, output_format) = (args.src.descriptor(), args.dst.descriptor().fourcc);
        let roi = Some(args.roi);
        measure_color(&mut self.metrics, &input, output_format, roi, || {
            convert_packed_color_roi(args, |rgba| {
                let hsv = rgb_to_encoded_hsv(crate::Rgb8 {
                    r: rgba.r,
                    g: rgba.g,
                    b: rgba.b,
                });
                Rgba8 {
                    r: hsv.r,
                    g: hsv.g,
                    b: hsv.b,
                    a: rgba.a,
                }
            })
        })
    }
}

impl HsvToRgbFrame {
    pub fn prepare(
        &self,
        src: &FrameLease,
        dst: &FrameLease,
    ) -> EidosResult<PreparedColorConvertPlan> {
        PreparedColorConvertPlan::new(ColorConversionAlgorithm::HsvToRgb, src, dst)
    }

    pub fn apply(&mut self, args: ColorConvertArgs<'_>) -> EidosResult<()> {
        let (input, output_format) = (args.src.descriptor(), args.dst.descriptor().fourcc);
        measure_color(&mut self.metrics, &input, output_format, None, || {
            convert_packed_color(args, PackedColorTransform::Row(hsv_to_rgb_row))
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
                validate_algorithm(plan, ColorConversionAlgorithm::HsvToRgb)?,
                args,
            )
        })
    }

    pub fn apply_roi(&mut self, args: ColorConvertRoiArgs<'_>) -> EidosResult<()> {
        let (input, output_format) = (args.src.descriptor(), args.dst.descriptor().fourcc);
        let roi = Some(args.roi);
        measure_color(&mut self.metrics, &input, output_format, roi, || {
            convert_packed_color_roi(args, |rgba| {
                let rgb = encoded_hsv_to_rgb(rgba.r, rgba.g, rgba.b);
                Rgba8 {
                    r: rgb.r,
                    g: rgb.g,
                    b: rgb.b,
                    a: rgba.a,
                }
            })
        })
    }
}

impl RgbToYcbcrFrame {
    pub fn prepare(
        &self,
        src: &FrameLease,
        dst: &FrameLease,
    ) -> EidosResult<PreparedColorConvertPlan> {
        PreparedColorConvertPlan::new(ColorConversionAlgorithm::RgbToYcbcr, src, dst)
    }

    pub fn apply(&mut self, args: ColorConvertArgs<'_>) -> EidosResult<()> {
        let (input, output_format) = (args.src.descriptor(), args.dst.descriptor().fourcc);
        measure_color(&mut self.metrics, &input, output_format, None, || {
            convert_packed_color(args, RGB_TO_YCBCR)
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
                validate_algorithm(plan, ColorConversionAlgorithm::RgbToYcbcr)?,
                args,
            )
        })
    }

    pub fn apply_roi(&mut self, args: ColorConvertRoiArgs<'_>) -> EidosResult<()> {
        let (input, output_format) = (args.src.descriptor(), args.dst.descriptor().fourcc);
        let roi = Some(args.roi);
        measure_color(&mut self.metrics, &input, output_format, roi, || {
            convert_packed_color_roi(args, |rgba| {
                let ycbcr = crate::rgb_to_ycbcr(crate::Rgb8 {
                    r: rgba.r,
                    g: rgba.g,
                    b: rgba.b,
                });
                Rgba8 {
                    r: ycbcr.r,
                    g: ycbcr.g,
                    b: ycbcr.b,
                    a: rgba.a,
                }
            })
        })
    }
}

impl YcbcrToRgbFrame {
    pub fn prepare(
        &self,
        src: &FrameLease,
        dst: &FrameLease,
    ) -> EidosResult<PreparedColorConvertPlan> {
        PreparedColorConvertPlan::new(ColorConversionAlgorithm::YcbcrToRgb, src, dst)
    }

    pub fn apply(&mut self, args: ColorConvertArgs<'_>) -> EidosResult<()> {
        let (input, output_format) = (args.src.descriptor(), args.dst.descriptor().fourcc);
        measure_color(&mut self.metrics, &input, output_format, None, || {
            convert_packed_color(args, YCBCR_TO_RGB)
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
                validate_algorithm(plan, ColorConversionAlgorithm::YcbcrToRgb)?,
                args,
            )
        })
    }

    pub fn apply_roi(&mut self, args: ColorConvertRoiArgs<'_>) -> EidosResult<()> {
        let (input, output_format) = (args.src.descriptor(), args.dst.descriptor().fourcc);
        let roi = Some(args.roi);
        measure_color(&mut self.metrics, &input, output_format, roi, || {
            convert_packed_color_roi(args, |rgba| {
                let rgb = crate::ycbcr_to_rgb(crate::Rgb8 {
                    r: rgba.r,
                    g: rgba.g,
                    b: rgba.b,
                });
                Rgba8 {
                    r: rgb.r,
                    g: rgb.g,
                    b: rgb.b,
                    a: rgba.a,
                }
            })
        })
    }
}

impl RgbToLabFrame {
    pub fn prepare(
        &self,
        src: &FrameLease,
        dst: &FrameLease,
    ) -> EidosResult<PreparedColorConvertPlan> {
        PreparedColorConvertPlan::new(ColorConversionAlgorithm::RgbToLab, src, dst)
    }

    pub fn apply(&mut self, args: ColorConvertArgs<'_>) -> EidosResult<()> {
        let (input, output_format) = (args.src.descriptor(), args.dst.descriptor().fourcc);
        measure_color(&mut self.metrics, &input, output_format, None, || {
            convert_packed_color(args, PackedColorTransform::Row(rgb_to_lab_row))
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
                validate_algorithm(plan, ColorConversionAlgorithm::RgbToLab)?,
                args,
            )
        })
    }

    pub fn apply_roi(&mut self, args: ColorConvertRoiArgs<'_>) -> EidosResult<()> {
        let (input, output_format) = (args.src.descriptor(), args.dst.descriptor().fourcc);
        let roi = Some(args.roi);
        measure_color(&mut self.metrics, &input, output_format, roi, || {
            convert_packed_color_roi(args, |rgba| {
                let lab = rgb_to_encoded_lab(crate::Rgb8 {
                    r: rgba.r,
                    g: rgba.g,
                    b: rgba.b,
                });
                Rgba8 {
                    r: lab.r,
                    g: lab.g,
                    b: lab.b,
                    a: rgba.a,
                }
            })
        })
    }
}

impl LabToRgbFrame {
    pub fn prepare(
        &self,
        src: &FrameLease,
        dst: &FrameLease,
    ) -> EidosResult<PreparedColorConvertPlan> {
        PreparedColorConvertPlan::new(ColorConversionAlgorithm::LabToRgb, src, dst)
    }

    pub fn apply(&mut self, args: ColorConvertArgs<'_>) -> EidosResult<()> {
        let (input, output_format) = (args.src.descriptor(), args.dst.descriptor().fourcc);
        measure_color(&mut self.metrics, &input, output_format, None, || {
            convert_packed_color(args, PackedColorTransform::Row(lab_to_rgb_row))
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
                validate_algorithm(plan, ColorConversionAlgorithm::LabToRgb)?,
                args,
            )
        })
    }

    pub fn apply_roi(&mut self, args: ColorConvertRoiArgs<'_>) -> EidosResult<()> {
        let (input, output_format) = (args.src.descriptor(), args.dst.descriptor().fourcc);
        let roi = Some(args.roi);
        measure_color(&mut self.metrics, &input, output_format, roi, || {
            convert_packed_color_roi(args, |rgba| {
                let rgb = encoded_lab_to_rgb8(rgba.r, rgba.g, rgba.b);
                Rgba8 {
                    r: rgb.r,
                    g: rgb.g,
                    b: rgb.b,
                    a: rgba.a,
                }
            })
        })
    }
}
