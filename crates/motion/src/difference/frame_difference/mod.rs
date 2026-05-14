use super::*;
use crate::difference::baseline::{difference_roi_rows, difference_rows};
use std::mem::size_of;
impl FrameDifference {
    pub fn new(config: FrameDifferenceConfig) -> Self {
        Self {
            config,
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MotionFrameDifference),
        }
    }

    pub fn config(&self) -> FrameDifferenceConfig {
        self.config
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        FRAME_DIFFERENCE_PATHS
    }

    pub fn with_metrics_level(mut self, level: CvMetricsLevel) -> Self {
        self.set_metrics_level(level);
        self
    }

    pub fn with_path_policy(mut self, policy: CvPathPolicy) -> Self {
        self.set_path_policy(policy);
        self
    }

    pub fn apply(&mut self, args: FrameDifferenceArgs<'_>) -> EidosResult<()> {
        let descriptor = args.prev.descriptor();
        let dimensions = CvDimensions {
            width: descriptor.width,
            height: descriptor.height,
        };
        let timer = self.metrics.begin(
            descriptor.fourcc,
            args.dst.as_frame().descriptor().fourcc,
            dimensions,
            None,
        );
        validate_same_dimensions(args.prev, args.current)?;
        validate_same_dimensions(args.prev, args.dst.as_frame())?;
        validate_motion_dst(args.dst)?;
        validate_no_alias_if_required(args.prev, args.dst.as_frame())?;
        validate_no_alias_if_required(args.current, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        let prev = luma_source(args.prev, self.config.luma_policy)?;
        let current = luma_source(args.current, self.config.luma_policy)?;
        let kernel = frame_difference_kernel(
            args.prev.descriptor().fourcc,
            args.current.descriptor().fourcc,
            args.dst.as_frame().descriptor().fourcc,
        )?;
        let path = kernel.path_kind;
        if self.path_policy() == CvPathPolicy::RequireNative && !path.is_native() {
            self.metrics
                .reject_path_by_policy(CvPathPolicy::RequireNative, path);
            self.metrics.finish(timer);
            return Err(EidosError::OperationFailed {
                context: "eidos-motion::frame_difference".to_owned(),
                reason: "selected frame-difference path is not native".to_owned(),
            });
        }
        self.metrics.select_path(path);
        let prev_rows = prev.rows()?;
        let current_rows = current.rows()?;
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        if prev_rows.len() != current_rows.len()
            || prev_rows.width() != current_rows.width()
            || prev_rows.len() != dst_rows.len()
            || prev_rows.width() != dst_rows.row_bytes()
        {
            return Err(EidosError::IncompatibleFrames {
                reason: "motion difference source luma and destination mask shapes differ",
            });
        }
        let result = difference_rows(self.config, prev_rows, current_rows, &mut dst_rows);
        if result.is_ok() {
            let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
            self.metrics.record_pixels(pixels.saturating_mul(2), pixels);
            self.metrics.record_pair_input_bytes(
                frame_difference_input_bytes(
                    args.prev.descriptor().fourcc,
                    descriptor.width,
                    descriptor.height,
                ),
                frame_difference_input_bytes(
                    args.current.descriptor().fourcc,
                    descriptor.width,
                    descriptor.height,
                ),
            );
            self.metrics.record_io_bytes(
                0,
                frame_difference_output_bytes(descriptor.width, descriptor.height),
            );
            if self.config.cleanup.is_some() {
                self.metrics
                    .record_temporary_allocation(pixels as usize * size_of::<u8>());
                self.metrics.record_fallback_path(1);
            }
        }
        self.metrics.finish(timer);
        result
    }

    pub fn apply_roi(&mut self, args: FrameDifferenceRoiArgs<'_>) -> EidosResult<()> {
        let descriptor = args.prev.descriptor();
        let dimensions = CvDimensions {
            width: descriptor.width,
            height: descriptor.height,
        };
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
        validate_same_dimensions(args.prev, args.current)?;
        validate_same_dimensions(args.prev, args.dst.as_frame())?;
        validate_motion_dst(args.dst)?;
        validate_writable(args.dst.as_frame_mut())?;

        let prev = luma_source(args.prev, self.config.luma_policy)?;
        let current = luma_source(args.current, self.config.luma_policy)?;
        let kernel = frame_difference_kernel(
            args.prev.descriptor().fourcc,
            args.current.descriptor().fourcc,
            args.dst.as_frame().descriptor().fourcc,
        )?;
        let path = kernel.path_kind;
        if self.path_policy() == CvPathPolicy::RequireNative && !path.is_native() {
            self.metrics
                .reject_path_by_policy(CvPathPolicy::RequireNative, path);
            self.metrics.finish(timer);
            return Err(EidosError::OperationFailed {
                context: "eidos-motion::frame_difference".to_owned(),
                reason: "selected frame-difference path is not native".to_owned(),
            });
        }
        self.metrics.select_path(path);
        let prev_rows = prev.rows()?;
        let current_rows = current.rows()?;
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        let result = difference_roi_rows(
            self.config,
            prev_rows,
            current_rows,
            &mut dst_rows,
            args.roi,
        );
        if result.is_ok() {
            let pixels = u64::from(args.roi.width) * u64::from(args.roi.height);
            self.metrics.record_pixels(pixels.saturating_mul(2), pixels);
            self.metrics.record_pair_input_bytes(
                frame_difference_input_bytes(
                    args.prev.descriptor().fourcc,
                    args.roi.width,
                    args.roi.height,
                ),
                frame_difference_input_bytes(
                    args.current.descriptor().fourcc,
                    args.roi.width,
                    args.roi.height,
                ),
            );
            self.metrics.record_io_bytes(
                0,
                frame_difference_output_bytes(args.roi.width, args.roi.height),
            );
        }
        self.metrics.finish(timer);
        result
    }
}

impl CvInstrumentedOp for FrameDifference {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::MotionFrameDifference
    }

    fn supported_paths(&self) -> &'static [CvPathDeclaration] {
        Self::supported_paths()
    }

    fn metrics_level(&self) -> CvMetricsLevel {
        self.metrics.level()
    }

    fn set_metrics_level(&mut self, level: CvMetricsLevel) {
        self.metrics.set_level(level);
    }

    fn path_policy(&self) -> CvPathPolicy {
        self.metrics.path_policy()
    }

    fn set_path_policy(&mut self, policy: CvPathPolicy) {
        self.metrics.set_path_policy(policy);
    }

    fn metrics(&self) -> &CvOperationMetrics {
        self.metrics.metrics()
    }

    fn reset_metrics(&mut self) {
        self.metrics.reset();
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FrameDifferenceKernel {
    input_format: FourCc,
    path_kind: CvPathKind,
    input_reads_per_pixel: u8,
}

macro_rules! frame_difference_kernels {
    ($(($input:expr, $path:expr, $reads:expr)),+ $(,)?) => {
        const FRAME_DIFFERENCE_KERNELS: &[FrameDifferenceKernel] = &[
            $(
                FrameDifferenceKernel {
                    input_format: $input,
                    path_kind: $path,
                    input_reads_per_pixel: $reads,
                },
            )+
        ];

        const FRAME_DIFFERENCE_PATHS: &[CvPathDeclaration] = &[
            $(
                motion_path($input, FourCc::R8, $path, $reads.saturating_mul(2)),
                motion_path($input, FourCc::GREY, $path, $reads.saturating_mul(2)),
            )+
        ];
    };
}

frame_difference_kernels! {
    (FourCc::R8, CvPathKind::Native, 1_u8),
    (FourCc::GREY, CvPathKind::Native, 1_u8),
    (FourCc::NV12, CvPathKind::Native, 1_u8),
    (FourCc::YUYV, CvPathKind::DerivedLuma, 2_u8),
    (FourCc::RG24, CvPathKind::DerivedLuma, 3_u8),
    (FourCc::RGB3, CvPathKind::DerivedLuma, 3_u8),
    (FourCc::BGR3, CvPathKind::DerivedLuma, 3_u8),
    (FourCc::BG24, CvPathKind::DerivedLuma, 3_u8),
    (FourCc::RGBA, CvPathKind::DerivedLuma, 4_u8),
    (FourCc::BGRA, CvPathKind::DerivedLuma, 4_u8),
}

fn frame_difference_kernel(
    prev_format: FourCc,
    current_format: FourCc,
    output_format: FourCc,
) -> EidosResult<FrameDifferenceKernel> {
    if !matches!(output_format, FourCc::R8 | FourCc::GREY) {
        return Err(EidosError::UnsupportedFormat {
            fourcc: output_format,
        });
    }
    let prev = frame_difference_input_kernel(prev_format)?;
    let current = frame_difference_input_kernel(current_format)?;
    Ok(FrameDifferenceKernel {
        input_format: prev.input_format,
        path_kind: if prev.path_kind.is_native() && current.path_kind.is_native() {
            CvPathKind::Native
        } else {
            CvPathKind::DerivedLuma
        },
        input_reads_per_pixel: prev
            .input_reads_per_pixel
            .saturating_add(current.input_reads_per_pixel),
    })
}

fn frame_difference_input_kernel(
    input_format: FourCc,
) -> EidosResult<&'static FrameDifferenceKernel> {
    FRAME_DIFFERENCE_KERNELS
        .iter()
        .find(|kernel| kernel.input_format == input_format)
        .ok_or(EidosError::UnsupportedFormat {
            fourcc: input_format,
        })
}

fn frame_difference_input_bytes(input_format: FourCc, width: u32, height: u32) -> u64 {
    let format = match input_format {
        FourCc::R8 | FourCc::GREY | FourCc::NV12 => FrameFormatClass::Luma8,
        FourCc::YUYV => FrameFormatClass::Yuyv,
        FourCc::RG24 | FourCc::RGB3 | FourCc::BG24 | FourCc::BGR3 => {
            FrameFormatClass::PackedColor(PackedChannels::Rgb)
        }
        FourCc::RGBA | FourCc::BGRA => FrameFormatClass::PackedColor(PackedChannels::Rgba),
        _ => return 0,
    };
    visible_frame_bytes(width, height, format).unwrap_or(0) as u64
}

fn frame_difference_output_bytes(width: u32, height: u32) -> u64 {
    visible_frame_bytes(width, height, FrameFormatClass::Luma8).unwrap_or(0) as u64
}

const fn motion_path(
    input_format: FourCc,
    output_format: FourCc,
    path_kind: CvPathKind,
    input_reads_per_pixel: u8,
) -> CvPathDeclaration {
    CvPathDeclaration::new(
        CvOperationId::MotionFrameDifference,
        path_kind,
        input_format,
        output_format,
        input_reads_per_pixel,
        1,
    )
}
