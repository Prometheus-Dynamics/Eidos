use super::*;
use crate::ops::baseline::{luma_frame_with_coefficients, luma_roi, validate_roi};
#[allow(unused_imports)]
use eidos_core::prelude::*;
impl ColorToLuma {
    pub fn new() -> Self {
        Self {
            metrics: eidos_core::CvMetricsState::new(CvOperationId::ColorToLuma),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        COLOR_TO_LUMA_PATHS
    }

    pub fn apply(&mut self, args: ColorToLumaArgs<'_>) -> EidosResult<()> {
        self.apply_with_coefficients(args, LumaCoefficients::Rec601)
    }

    pub fn apply_with_coefficients(
        &mut self,
        args: ColorToLumaArgs<'_>,
        coefficients: LumaCoefficients,
    ) -> EidosResult<()> {
        let descriptor = args.src.descriptor();
        let dimensions = CvDimensions::from(&descriptor);
        let timer = self.metrics.begin(
            descriptor.fourcc,
            args.dst.as_frame().descriptor().fourcc,
            dimensions,
            None,
        );
        validate_same_dimensions_ref(args.src, args.dst.as_frame())?;
        validate_no_alias_if_required_ref(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;
        validate_luma_dst(args.dst)?;
        let kernel =
            color_to_luma_kernel(descriptor.fourcc, args.dst.as_frame().descriptor().fourcc)?;
        let src_class = validate_readable_ref(args.src)?;
        let channels = match src_class {
            FrameFormatClass::PackedColor(channels) => channels,
            _ => {
                return Err(EidosError::UnsupportedFormat {
                    fourcc: args.src.descriptor().fourcc,
                });
            }
        };
        if self.path_policy() == CvPathPolicy::RequireNative {
            self.metrics
                .reject_path_by_policy(CvPathPolicy::RequireNative, kernel.path_kind);
            self.metrics.finish(timer);
            return Err(EidosError::OperationFailed {
                context: "eidos-color::color_to_luma".to_owned(),
                reason: "selected color-to-luma path is not native".to_owned(),
            });
        }
        self.metrics.select_path(kernel.path_kind);
        self.metrics
            .record_conversion(descriptor.fourcc, args.dst.as_frame().descriptor().fourcc);
        self.metrics
            .record_coefficient_policy(luma_coefficient_id(coefficients));
        let width = args.src.plane_shape(0)?.width;
        let work_hint = if luma_backend_hint(coefficients) == CvBackendKind::Neon {
            eidos_frame::row_execution::RowExecutionWorkHint::LightNative
        } else {
            eidos_frame::row_execution::RowExecutionWorkHint::ComputeHeavy
        };
        let (result, backend) =
            eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
                luma_frame_with_coefficients(
                    channels,
                    width,
                    args.src,
                    args.dst.as_frame_mut(),
                    coefficients,
                    work_hint,
                )
            });
        self.metrics.select_backend(backend);
        if let Ok(execution) = &result {
            execution.record_into(&mut self.metrics);
        }
        if result.is_ok() {
            let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
            self.metrics.record_pixels(pixels, pixels);
            self.metrics.record_io_bytes(
                color_to_luma_input_bytes(kernel.input_format, descriptor.width, descriptor.height),
                color_to_luma_output_bytes(descriptor.width, descriptor.height),
            );
        }
        self.metrics.finish(timer);
        result.map(|_| ())
    }

    pub fn apply_roi(&mut self, args: ColorToLumaRoiArgs<'_>) -> EidosResult<()> {
        self.apply_roi_with_coefficients(args, LumaCoefficients::Rec601)
    }

    pub fn apply_roi_with_coefficients(
        &mut self,
        args: ColorToLumaRoiArgs<'_>,
        coefficients: LumaCoefficients,
    ) -> EidosResult<()> {
        let descriptor = args.src.descriptor();
        let dimensions = CvDimensions::from(&descriptor);
        let roi_dimensions = Some(CvDimensions {
            width: args.roi.width,
            height: args.roi.height,
        });
        let timer = self.metrics.begin(
            descriptor.fourcc,
            args.dst.as_frame().descriptor().fourcc,
            dimensions,
            roi_dimensions,
        );
        validate_same_dimensions_ref(args.src, args.dst.as_frame())?;
        validate_no_alias_if_required_ref(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;
        validate_luma_dst(args.dst)?;
        validate_roi(args.src, args.roi)?;
        let kernel =
            color_to_luma_kernel(descriptor.fourcc, args.dst.as_frame().descriptor().fourcc)?;
        let src_class = validate_readable_ref(args.src)?;
        let channels = match src_class {
            FrameFormatClass::PackedColor(channels) => channels,
            _ => {
                return Err(EidosError::UnsupportedFormat {
                    fourcc: args.src.descriptor().fourcc,
                });
            }
        };
        if self.path_policy() == CvPathPolicy::RequireNative {
            self.metrics
                .reject_path_by_policy(CvPathPolicy::RequireNative, kernel.path_kind);
            self.metrics.finish(timer);
            return Err(EidosError::OperationFailed {
                context: "eidos-color::color_to_luma".to_owned(),
                reason: "selected color-to-luma path is not native".to_owned(),
            });
        }
        self.metrics.select_path(kernel.path_kind);
        self.metrics
            .record_conversion(descriptor.fourcc, args.dst.as_frame().descriptor().fourcc);
        self.metrics
            .record_coefficient_policy(luma_coefficient_id(coefficients));
        // The ROI implementation deliberately performs sparse scalar writes
        // into the existing destination rather than touching pixels outside
        // the requested rectangle.
        self.metrics
            .select_backend(CvBackendKind::ScalarSpecialized);
        let result = luma_roi(channels, args.src, args.dst, args.roi, coefficients);
        if result.is_ok() {
            self.metrics
                .select_parallelism(eidos_core::CvParallelismKind::Serial, 1);
            let pixels = u64::from(args.roi.width) * u64::from(args.roi.height);
            self.metrics.record_pixels(pixels, pixels);
            self.metrics.record_io_bytes(
                color_to_luma_input_bytes(kernel.input_format, args.roi.width, args.roi.height),
                color_to_luma_output_bytes(args.roi.width, args.roi.height),
            );
        }
        self.metrics.finish(timer);
        result
    }
}

/// The backend the Rec.601 rows will run on, for the scheduling hint only;
/// the reported backend is the one the rows note.
fn luma_backend_hint(coefficients: LumaCoefficients) -> CvBackendKind {
    if coefficients == LumaCoefficients::Rec601 && crate::rows::luma_lanes() {
        crate::rows::lane_backend()
    } else {
        CvBackendKind::ScalarSpecialized
    }
}

impl Default for ColorToLuma {
    fn default() -> Self {
        Self::new()
    }
}

eidos_core::impl_cv_instrumented_op!(ColorToLuma, CvOperationId::ColorToLuma);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ColorToLumaKernel {
    input_format: FourCc,
    path_kind: CvPathKind,
    input_reads_per_pixel: u8,
}

macro_rules! color_to_luma_kernels {
    ($(($input:expr, $reads:expr)),+ $(,)?) => {
        const COLOR_TO_LUMA_KERNELS: &[ColorToLumaKernel] = &[
            $(
                ColorToLumaKernel {
                    input_format: $input,
                    path_kind: CvPathKind::Converted,
                    input_reads_per_pixel: $reads,
                },
            )+
        ];

        const COLOR_TO_LUMA_PATHS: &[CvPathDeclaration] = &[
            $(
                color_to_luma_path($input, FourCc::R8, $reads),
                color_to_luma_path($input, FourCc::GREY, $reads),
            )+
        ];
    };
}

color_to_luma_kernels! {
    (FourCc::RG24, 3),
    (FourCc::RGB3, 3),
    (FourCc::BGR3, 3),
    (FourCc::BG24, 3),
    (FourCc::RGBA, 4),
    (FourCc::BGRA, 4),
}

fn color_to_luma_kernel(
    input_format: FourCc,
    output_format: FourCc,
) -> EidosResult<&'static ColorToLumaKernel> {
    if !matches!(output_format, FourCc::R8 | FourCc::GREY) {
        return Err(EidosError::UnsupportedFormat {
            fourcc: output_format,
        });
    }
    COLOR_TO_LUMA_KERNELS
        .iter()
        .find(|kernel| kernel.input_format == input_format)
        .ok_or(EidosError::UnsupportedFormat {
            fourcc: input_format,
        })
}

fn color_to_luma_input_bytes(input_format: FourCc, width: u32, height: u32) -> u64 {
    let format = match input_format {
        FourCc::RG24 | FourCc::RGB3 | FourCc::BG24 | FourCc::BGR3 => {
            FrameFormatClass::PackedColor(PackedChannels::Rgb)
        }
        FourCc::RGBA | FourCc::BGRA => FrameFormatClass::PackedColor(PackedChannels::Rgba),
        _ => return 0,
    };
    visible_frame_bytes(width, height, format).unwrap_or(0) as u64
}

fn color_to_luma_output_bytes(width: u32, height: u32) -> u64 {
    visible_frame_bytes(width, height, FrameFormatClass::Luma8).unwrap_or(0) as u64
}

const fn color_to_luma_path(
    input_format: FourCc,
    output_format: FourCc,
    input_reads_per_pixel: u8,
) -> CvPathDeclaration {
    CvPathDeclaration::new(
        CvOperationId::ColorToLuma,
        CvPathKind::Converted,
        input_format,
        output_format,
        input_reads_per_pixel,
        1,
    )
}

fn luma_coefficient_id(coefficients: LumaCoefficients) -> u32 {
    match coefficients {
        LumaCoefficients::Rec601 => 1,
        LumaCoefficients::Rec709 => 2,
        LumaCoefficients::Average => 3,
    }
}
