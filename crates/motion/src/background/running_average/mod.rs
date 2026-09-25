use super::baseline::*;
use super::*;
use eidos_core::{
    CvBackendKind, CvDimensions, CvInstrumentedOp, CvMetricsLevel, CvOperationId,
    CvOperationMetrics, CvParallelismKind, CvPathDeclaration, CvPathKind, CvPathPolicy, FourCc,
};
use eidos_frame::{LumaSourceKind, row_execution};
use std::mem::size_of;

impl RunningAverageBackground {
    pub fn new(config: RunningAverageBackgroundConfig) -> Self {
        Self {
            config,
            width: 0,
            height: 0,
            frames: 0,
            model: Vec::new(),
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MotionRunningAverageBackground),
        }
    }

    pub fn config(&self) -> RunningAverageBackgroundConfig {
        self.config
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        RUNNING_AVERAGE_BACKGROUND_PATHS
    }

    pub fn is_initialized(&self) -> bool {
        self.frames > 0
    }

    pub fn frame_count(&self) -> u64 {
        self.frames
    }

    pub fn dimensions(&self) -> Option<(usize, usize)> {
        self.is_initialized().then_some((self.width, self.height))
    }

    pub fn model_footprint_bytes(&self) -> usize {
        self.model.capacity().saturating_mul(size_of::<f32>())
    }

    pub fn with_metrics_level(mut self, level: CvMetricsLevel) -> Self {
        self.set_metrics_level(level);
        self
    }

    pub fn with_path_policy(mut self, policy: CvPathPolicy) -> Self {
        self.set_path_policy(policy);
        self
    }

    pub fn reset(&mut self) {
        self.width = 0;
        self.height = 0;
        self.frames = 0;
        self.model.clear();
    }

    pub fn confidence_at(&self, x: usize, y: usize, value: u8) -> Option<BackgroundConfidence> {
        let background = *self.model.get(y.checked_mul(self.width)?.checked_add(x)?)?;
        let diff = (f32::from(value) - background).abs();
        Some(BackgroundConfidence {
            value: (1.0 - diff / 255.0).clamp(0.0, 1.0),
        })
    }

    pub fn apply(&mut self, args: RunningAverageBackgroundArgs<'_>) -> EidosResult<()> {
        let descriptor = args.frame.descriptor();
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
        validate_alpha(
            self.config.alpha,
            "running-average background alpha must be finite and in [0, 1]",
        )?;
        validate_same_dimensions(args.frame, args.dst.as_frame())?;
        validate_motion_dst(args.dst)?;
        validate_no_alias_if_required(args.frame, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        let source = luma_source(args.frame, self.config.luma_policy)?;
        let path = background_luma_path(source.kind());
        if self.path_policy() == CvPathPolicy::RequireNative && !path.is_native() {
            self.metrics
                .reject_path_by_policy(CvPathPolicy::RequireNative, path);
            self.metrics.finish(timer);
            return Err(EidosError::OperationFailed {
                context: "eidos-motion::running_average_background".to_owned(),
                reason: "selected running-average path is not native".to_owned(),
            });
        }
        self.metrics.select_path(path);
        let source_rows = source.rows()?;
        let dst_shape = args.dst.as_frame().plane_shape(0)?;
        if source_rows.len() != dst_shape.height || source_rows.width() != dst_shape.row_bytes {
            self.metrics.finish(timer);
            return Err(EidosError::IncompatibleFrames {
                reason: "running-average background source luma and destination mask shapes differ",
            });
        }
        let execution = if !self.is_initialized() {
            self.initialize(source_rows, args.dst.as_frame_mut())
        } else if self.width != source_rows.width() || self.height != source_rows.len() {
            Err(EidosError::IncompatibleFrames {
                reason: "running-average background model dimensions differ from source frame",
            })
        } else {
            let result = update_model_rows(
                self.config,
                source_rows,
                &mut self.model,
                args.dst.as_frame_mut(),
            );
            if result.is_ok() {
                self.frames = self.frames.saturating_add(1);
            }
            result
        };
        if let Ok(report) = &execution {
            self.metrics
                .select_backend(CvBackendKind::ScalarSpecialized);
            record_background_parallelism(&mut self.metrics, *report);
            let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
            self.metrics.record_pixels(pixels, pixels);
            self.metrics.record_io_bytes(
                background_input_bytes(descriptor.fourcc, descriptor.width, descriptor.height),
                pixels,
            );
            self.metrics
                .record_model_bytes(self.model.len().saturating_mul(size_of::<f32>()) as u64);
            self.metrics
                .record_model_footprint_bytes(self.model_footprint_bytes() as u64);
        }
        self.metrics.finish(timer);
        execution.map(|_| ())
    }

    fn initialize(
        &mut self,
        source_rows: LumaRows<'_>,
        dst: &mut eidos_core::FrameLease,
    ) -> EidosResult<row_execution::RowExecutionReport> {
        self.width = source_rows.width();
        self.height = source_rows.len();
        self.model.clear();
        self.model
            .resize(self.width.saturating_mul(self.height), 0.0);
        let width = self.width;
        let report = row_execution::for_each_visible_row_mut_with_aux(
            dst,
            0,
            &mut self.model,
            width,
            |y, dst_row, model_row| {
                let source_row = source_rows.row(y)?;
                let dst_row =
                    dst_row
                        .get_mut(..width)
                        .ok_or(EidosError::InvalidFrameDescriptor {
                            reason: "running-average destination row is shorter than visible width",
                        })?;
                for (x, (background, dst)) in
                    model_row.iter_mut().zip(dst_row.iter_mut()).enumerate()
                {
                    *background = f32::from(source_row.value(x)?);
                    *dst = 0;
                }
                Ok(())
            },
        )?;
        self.frames = 1;
        Ok(report)
    }
}

pub(crate) fn record_background_parallelism(
    metrics: &mut eidos_core::CvMetricsState,
    report: row_execution::RowExecutionReport,
) {
    metrics.select_parallelism(
        if report.used_rayon() {
            CvParallelismKind::Rayon
        } else {
            CvParallelismKind::Serial
        },
        report.worker_threads(),
    );
}

impl CvInstrumentedOp for RunningAverageBackground {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::MotionRunningAverageBackground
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

pub(crate) fn background_luma_path(kind: LumaSourceKind) -> CvPathKind {
    match kind {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => CvPathKind::Native,
        LumaSourceKind::PackedColor(_) | LumaSourceKind::Yuyv => CvPathKind::DerivedLuma,
    }
}

macro_rules! background_paths {
    ($name:ident, $operation:expr) => {
        pub(crate) const $name: &[CvPathDeclaration] = &[
            background_path($operation, FourCc::R8, FourCc::R8, CvPathKind::Native, 1),
            background_path($operation, FourCc::R8, FourCc::GREY, CvPathKind::Native, 1),
            background_path($operation, FourCc::GREY, FourCc::R8, CvPathKind::Native, 1),
            background_path(
                $operation,
                FourCc::GREY,
                FourCc::GREY,
                CvPathKind::Native,
                1,
            ),
            background_path($operation, FourCc::NV12, FourCc::R8, CvPathKind::Native, 1),
            background_path(
                $operation,
                FourCc::NV12,
                FourCc::GREY,
                CvPathKind::Native,
                1,
            ),
            background_path(
                $operation,
                FourCc::YUYV,
                FourCc::R8,
                CvPathKind::DerivedLuma,
                2,
            ),
            background_path(
                $operation,
                FourCc::YUYV,
                FourCc::GREY,
                CvPathKind::DerivedLuma,
                2,
            ),
            background_path(
                $operation,
                FourCc::RG24,
                FourCc::R8,
                CvPathKind::DerivedLuma,
                3,
            ),
            background_path(
                $operation,
                FourCc::RG24,
                FourCc::GREY,
                CvPathKind::DerivedLuma,
                3,
            ),
            background_path(
                $operation,
                FourCc::RGB3,
                FourCc::R8,
                CvPathKind::DerivedLuma,
                3,
            ),
            background_path(
                $operation,
                FourCc::RGB3,
                FourCc::GREY,
                CvPathKind::DerivedLuma,
                3,
            ),
            background_path(
                $operation,
                FourCc::BG24,
                FourCc::R8,
                CvPathKind::DerivedLuma,
                3,
            ),
            background_path(
                $operation,
                FourCc::BG24,
                FourCc::GREY,
                CvPathKind::DerivedLuma,
                3,
            ),
            background_path(
                $operation,
                FourCc::BGR3,
                FourCc::R8,
                CvPathKind::DerivedLuma,
                3,
            ),
            background_path(
                $operation,
                FourCc::BGR3,
                FourCc::GREY,
                CvPathKind::DerivedLuma,
                3,
            ),
            background_path(
                $operation,
                FourCc::RGBA,
                FourCc::R8,
                CvPathKind::DerivedLuma,
                4,
            ),
            background_path(
                $operation,
                FourCc::RGBA,
                FourCc::GREY,
                CvPathKind::DerivedLuma,
                4,
            ),
            background_path(
                $operation,
                FourCc::BGRA,
                FourCc::R8,
                CvPathKind::DerivedLuma,
                4,
            ),
            background_path(
                $operation,
                FourCc::BGRA,
                FourCc::GREY,
                CvPathKind::DerivedLuma,
                4,
            ),
        ];
    };
}

pub(crate) use background_paths;

pub(crate) const fn background_path(
    operation: CvOperationId,
    input: FourCc,
    output: FourCc,
    path: CvPathKind,
    reads: u8,
) -> CvPathDeclaration {
    CvPathDeclaration::new(operation, path, input, output, reads, 1)
}

background_paths!(
    RUNNING_AVERAGE_BACKGROUND_PATHS,
    CvOperationId::MotionRunningAverageBackground
);

pub(crate) fn background_input_bytes(fourcc: eidos_core::FourCc, width: u32, height: u32) -> u64 {
    let bytes_per_pixel = match fourcc {
        eidos_core::FourCc::RG24
        | eidos_core::FourCc::RGB3
        | eidos_core::FourCc::BG24
        | eidos_core::FourCc::BGR3 => 3,
        eidos_core::FourCc::RGBA | eidos_core::FourCc::BGRA => 4,
        eidos_core::FourCc::YUYV => 2,
        eidos_core::FourCc::NV12 => 1,
        _ => 1,
    };
    u64::from(width)
        .saturating_mul(u64::from(height))
        .saturating_mul(bytes_per_pixel)
}
