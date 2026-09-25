use super::*;
use crate::difference::baseline::validate_heatmap_r8;
use crate::difference::baseline::{write_abs_diff_roi_rows, write_abs_diff_rows};
impl AbsoluteDifference {
    pub fn new(luma_policy: eidos_frame::LumaPolicy) -> Self {
        Self {
            luma_policy,
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MotionAbsoluteDifference),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        ABSOLUTE_DIFFERENCE_PATHS
    }

    pub fn with_metrics_level(mut self, level: CvMetricsLevel) -> Self {
        self.set_metrics_level(level);
        self
    }

    pub fn with_path_policy(mut self, policy: CvPathPolicy) -> Self {
        self.set_path_policy(policy);
        self
    }

    pub fn apply(&mut self, args: AbsoluteDifferenceArgs<'_>) -> EidosResult<()> {
        let descriptor = args.prev.descriptor();
        let timer = self.metrics.begin(
            descriptor.fourcc,
            args.dst.as_frame().descriptor().fourcc,
            CvDimensions {
                width: descriptor.width,
                height: descriptor.height,
            },
            None,
        );
        validate_same_dimensions(args.prev, args.current)?;
        validate_same_dimensions(args.prev, args.dst.as_frame())?;
        validate_heatmap_r8(args.dst)?;
        validate_no_alias_if_required(args.prev, args.dst.as_frame())?;
        validate_no_alias_if_required(args.current, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;
        let prev = luma_source(args.prev, self.luma_policy)?;
        let current = luma_source(args.current, self.luma_policy)?;
        let prev_rows = prev.rows()?;
        let current_rows = current.rows()?;
        let path = absolute_difference_path(prev_rows.kind(), current_rows.kind());
        if self.path_policy() == CvPathPolicy::RequireNative && !path.is_native() {
            self.metrics
                .reject_path_by_policy(CvPathPolicy::RequireNative, path);
            self.metrics.finish(timer);
            return Err(EidosError::OperationFailed {
                context: "eidos-motion::absolute_difference".to_owned(),
                reason: "selected absolute-difference path is not native".to_owned(),
            });
        }
        self.metrics.select_path(path);
        self.metrics.select_backend(absolute_difference_backend(
            prev_rows.kind(),
            current_rows.kind(),
        ));
        let result = write_abs_diff_rows(prev_rows, current_rows, args.dst.as_frame_mut());
        if let Ok(execution) = &result {
            self.metrics.select_parallelism(
                if execution.used_rayon() {
                    eidos_core::CvParallelismKind::Rayon
                } else {
                    eidos_core::CvParallelismKind::Serial
                },
                execution.worker_threads(),
            );
            record_absolute_difference_metrics(
                &mut self.metrics,
                args.prev,
                args.current,
                descriptor.width,
                descriptor.height,
            );
        }
        self.metrics.finish(timer);
        result.map(|_| ())
    }

    pub fn apply_roi(&mut self, args: AbsoluteDifferenceRoiArgs<'_>) -> EidosResult<()> {
        let descriptor = args.prev.descriptor();
        let timer = self.metrics.begin(
            descriptor.fourcc,
            args.dst.as_frame().descriptor().fourcc,
            CvDimensions {
                width: descriptor.width,
                height: descriptor.height,
            },
            Some(CvDimensions {
                width: args.roi.width,
                height: args.roi.height,
            }),
        );
        validate_same_dimensions(args.prev, args.current)?;
        validate_same_dimensions(args.prev, args.dst.as_frame())?;
        validate_heatmap_r8(args.dst)?;
        validate_no_alias_if_required(args.prev, args.dst.as_frame())?;
        validate_no_alias_if_required(args.current, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;
        let prev = luma_source(args.prev, self.luma_policy)?;
        let current = luma_source(args.current, self.luma_policy)?;
        let prev_rows = prev.rows()?;
        let current_rows = current.rows()?;
        let path = absolute_difference_path(prev_rows.kind(), current_rows.kind());
        if self.path_policy() == CvPathPolicy::RequireNative && !path.is_native() {
            self.metrics
                .reject_path_by_policy(CvPathPolicy::RequireNative, path);
            self.metrics.finish(timer);
            return Err(EidosError::OperationFailed {
                context: "eidos-motion::absolute_difference".to_owned(),
                reason: "selected ROI absolute-difference path is not native".to_owned(),
            });
        }
        self.metrics.select_path(path);
        self.metrics
            .select_backend(CvBackendKind::ScalarSpecialized);
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        let result = write_abs_diff_roi_rows(prev_rows, current_rows, &mut dst_rows, args.roi);
        if result.is_ok() {
            self.metrics
                .select_parallelism(eidos_core::CvParallelismKind::Serial, 1);
            record_absolute_difference_metrics(
                &mut self.metrics,
                args.prev,
                args.current,
                args.roi.width,
                args.roi.height,
            );
        }
        self.metrics.finish(timer);
        result
    }
}

impl CvInstrumentedOp for AbsoluteDifference {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::MotionAbsoluteDifference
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

fn absolute_difference_path(prev: LumaSourceKind, current: LumaSourceKind) -> CvPathKind {
    if matches!(
        (prev, current),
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

fn absolute_difference_backend(prev: LumaSourceKind, current: LumaSourceKind) -> CvBackendKind {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if matches!(
        (prev, current),
        (
            LumaSourceKind::Native | LumaSourceKind::Nv12,
            LumaSourceKind::Native | LumaSourceKind::Nv12
        ) | (LumaSourceKind::Yuyv, LumaSourceKind::Yuyv)
    ) && eidos_core::detected_neon_features().supports(eidos_core::NeonFeature::Neon)
    {
        return CvBackendKind::Neon;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if let (
        LumaSourceKind::PackedColor(prev_channels),
        LumaSourceKind::PackedColor(current_channels),
    ) = (prev, current)
        && prev_channels == current_channels
        && eidos_core::detected_neon_features().supports(eidos_core::NeonFeature::Neon)
    {
        return CvBackendKind::Neon;
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        let features = eidos_core::detected_x86_features();
        match (prev, current) {
            (
                LumaSourceKind::Native | LumaSourceKind::Nv12,
                LumaSourceKind::Native | LumaSourceKind::Nv12,
            )
            | (LumaSourceKind::Yuyv, LumaSourceKind::Yuyv)
                if features.supports(eidos_core::X86Feature::Sse2) =>
            {
                return CvBackendKind::X86Sse2;
            }
            (
                LumaSourceKind::PackedColor(prev_channels),
                LumaSourceKind::PackedColor(current_channels),
            ) if prev_channels == current_channels
                && features.supports(eidos_core::X86Feature::Ssse3) =>
            {
                if prev_channels.bytes_per_pixel() == 4
                    && features.supports(eidos_core::X86Feature::Avx2)
                {
                    return CvBackendKind::X86Avx2;
                }
                return CvBackendKind::X86Ssse3;
            }
            _ => {}
        }
    }
    #[cfg(feature = "simd")]
    if absolute_difference_path(prev, current).is_native()
        && eidos_frame::row_kernels::simd::is_preferred_u8_backend()
    {
        return CvBackendKind::PortableSimd;
    }
    let _ = (prev, current);
    CvBackendKind::ScalarSpecialized
}

fn record_absolute_difference_metrics(
    metrics: &mut eidos_core::CvMetricsState,
    prev: &eidos_core::FrameLease,
    current: &eidos_core::FrameLease,
    width: u32,
    height: u32,
) {
    let pixels = u64::from(width) * u64::from(height);
    metrics.record_pixels(pixels.saturating_mul(2), pixels);
    metrics.record_pair_input_bytes(
        absolute_difference_input_bytes(prev.descriptor().fourcc, width, height),
        absolute_difference_input_bytes(current.descriptor().fourcc, width, height),
    );
    metrics.record_io_bytes(0, pixels);
}

fn absolute_difference_input_bytes(input_format: FourCc, width: u32, height: u32) -> u64 {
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

macro_rules! absolute_difference_paths {
    ($(($input:expr, $path:expr, $reads:expr)),+ $(,)?) => {
        const ABSOLUTE_DIFFERENCE_PATHS: &[CvPathDeclaration] = &[
            $(
                absolute_difference_path_declaration($input, FourCc::R8, $path, $reads),
                absolute_difference_path_declaration($input, FourCc::GREY, $path, $reads),
            )+
        ];
    };
}

absolute_difference_paths! {
    (FourCc::R8, CvPathKind::Native, 2),
    (FourCc::GREY, CvPathKind::Native, 2),
    (FourCc::NV12, CvPathKind::Native, 2),
    (FourCc::YUYV, CvPathKind::DerivedLuma, 4),
    (FourCc::RG24, CvPathKind::DerivedLuma, 6),
    (FourCc::RGB3, CvPathKind::DerivedLuma, 6),
    (FourCc::BGR3, CvPathKind::DerivedLuma, 6),
    (FourCc::BG24, CvPathKind::DerivedLuma, 6),
    (FourCc::RGBA, CvPathKind::DerivedLuma, 8),
    (FourCc::BGRA, CvPathKind::DerivedLuma, 8),
}

const fn absolute_difference_path_declaration(
    input: FourCc,
    output: FourCc,
    path: CvPathKind,
    reads: u8,
) -> CvPathDeclaration {
    CvPathDeclaration::new(
        CvOperationId::MotionAbsoluteDifference,
        path,
        input,
        output,
        reads,
        1,
    )
}
