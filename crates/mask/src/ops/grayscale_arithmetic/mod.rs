use super::*;
use crate::ops::baseline::grayscale_arithmetic_rows;
impl GrayscaleArithmetic {
    pub fn new(config: GrayscaleArithmeticConfig) -> Self {
        Self {
            config,
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskGrayscaleArithmetic),
        }
    }

    pub fn config(&self) -> GrayscaleArithmeticConfig {
        self.config
    }

    pub fn with_metrics_level(mut self, level: CvMetricsLevel) -> Self {
        self.set_metrics_level(level);
        self
    }

    pub fn with_path_policy(mut self, policy: CvPathPolicy) -> Self {
        self.set_path_policy(policy);
        self
    }

    pub fn apply(&mut self, args: GrayscaleArithmeticArgs<'_>) -> EidosResult<()> {
        let descriptor = args.lhs.descriptor();
        let dst_descriptor = args.dst.as_frame().descriptor();
        let timer = self.metrics.begin(
            descriptor.fourcc,
            dst_descriptor.fourcc,
            CvDimensions {
                width: descriptor.width,
                height: descriptor.height,
            },
            None,
        );
        validate_same_dimensions(args.lhs, args.rhs)?;
        validate_same_dimensions(args.lhs, args.dst.as_frame())?;
        validate_mask_dst(args.dst)?;
        validate_no_alias_if_required(args.lhs, args.dst.as_frame())?;
        validate_no_alias_if_required(args.rhs, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        let lhs = luma_source(args.lhs, LumaPolicy::PreferNative)?;
        let rhs = luma_source(args.rhs, LumaPolicy::PreferNative)?;
        let lhs_rows = lhs.rows()?;
        let rhs_rows = rhs.rows()?;
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        let path = grayscale_arithmetic_path(lhs_rows.kind(), rhs_rows.kind());
        if self.path_policy() == CvPathPolicy::RequireNative && !path.is_native() {
            self.metrics
                .reject_path_by_policy(CvPathPolicy::RequireNative, path);
            self.metrics.finish(timer);
            return Err(EidosError::OperationFailed {
                context: "eidos-mask::grayscale_arithmetic".to_owned(),
                reason: "selected grayscale arithmetic path is not native".to_owned(),
            });
        }
        self.metrics.select_path(path);
        self.metrics
            .select_backend(CvBackendKind::ScalarSpecialized);
        let result = grayscale_arithmetic_rows(self.config, lhs_rows, rhs_rows, &mut dst_rows);
        if result.is_ok() {
            let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
            self.metrics.record_pixels(pixels.saturating_mul(2), pixels);
            self.metrics.record_pair_input_bytes(
                grayscale_arithmetic_input_bytes(
                    args.lhs.descriptor().fourcc,
                    descriptor.width,
                    descriptor.height,
                ),
                grayscale_arithmetic_input_bytes(
                    args.rhs.descriptor().fourcc,
                    descriptor.width,
                    descriptor.height,
                ),
            );
            self.metrics.record_io_bytes(
                0,
                grayscale_arithmetic_output_bytes(descriptor.width, descriptor.height),
            );
        }
        self.metrics.finish(timer);
        result
    }
}

impl CvInstrumentedOp for GrayscaleArithmetic {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::MaskGrayscaleArithmetic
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

fn grayscale_arithmetic_path(lhs: LumaSourceKind, rhs: LumaSourceKind) -> CvPathKind {
    if matches!(
        (lhs, rhs),
        (
            LumaSourceKind::Native | LumaSourceKind::Nv12,
            LumaSourceKind::Native | LumaSourceKind::Nv12
        )
    ) {
        CvPathKind::Native
    } else {
        CvPathKind::DerivedLuma
    }
}

fn grayscale_arithmetic_input_bytes(input_format: FourCc, width: u32, height: u32) -> u64 {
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

fn grayscale_arithmetic_output_bytes(width: u32, height: u32) -> u64 {
    visible_frame_bytes(width, height, FrameFormatClass::Luma8).unwrap_or(0) as u64
}
