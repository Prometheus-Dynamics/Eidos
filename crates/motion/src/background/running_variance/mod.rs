use super::baseline::*;
use super::running_average::{
    background_input_bytes, background_luma_path, background_path, background_paths,
    record_background_parallelism,
};
use super::*;
use eidos_core::{
    CvBackendKind, CvDimensions, CvInstrumentedOp, CvMetricsLevel, CvOperationId,
    CvOperationMetrics, CvPathDeclaration, CvPathKind, CvPathPolicy, FourCc,
};
use eidos_frame::row_execution;
use std::mem::size_of;

impl RunningVarianceBackground {
    pub fn new(config: RunningVarianceBackgroundConfig) -> Self {
        Self {
            config,
            width: 0,
            height: 0,
            frames: 0,
            mean: Vec::new(),
            variance: Vec::new(),
            metrics: eidos_core::CvMetricsState::new(
                CvOperationId::MotionRunningVarianceBackground,
            ),
        }
    }

    pub fn config(&self) -> RunningVarianceBackgroundConfig {
        self.config
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        RUNNING_VARIANCE_BACKGROUND_PATHS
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
        self.mean
            .capacity()
            .saturating_add(self.variance.capacity())
            .saturating_mul(size_of::<f32>())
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
        self.mean.clear();
        self.variance.clear();
    }

    pub fn apply(&mut self, args: RunningVarianceBackgroundArgs<'_>) -> EidosResult<()> {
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
        validate_alpha(self.config.alpha, "running-variance background alpha")?;
        validate_alpha(
            self.config.variance_alpha,
            "running-variance background variance alpha",
        )?;
        validate_sigma_threshold(self.config.sigma_threshold)?;
        validate_initial_variance(self.config.initial_variance)?;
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
                context: "eidos-motion::running_variance_background".to_owned(),
                reason: "selected running-variance path is not native".to_owned(),
            });
        }
        self.metrics.select_path(path);
        let source_rows = source.rows()?;
        let dst_shape = args.dst.as_frame().plane_shape(0)?;
        if source_rows.len() != dst_shape.height || source_rows.width() != dst_shape.row_bytes {
            self.metrics.finish(timer);
            return Err(EidosError::IncompatibleFrames {
                reason: "running-variance background source luma and destination mask shapes differ",
            });
        }
        let was_initialized = self.is_initialized();
        let execution = if !was_initialized {
            self.initialize(source_rows, args.dst.as_frame_mut())
        } else if self.width != source_rows.width() || self.height != source_rows.len() {
            Err(EidosError::IncompatibleFrames {
                reason: "running-variance background model dimensions differ from source frame",
            })
        } else {
            let result = update_variance_rows(
                self.config,
                source_rows,
                &mut self.mean,
                &mut self.variance,
                args.dst.as_frame_mut(),
            );
            if result.is_ok() {
                self.frames = self.frames.saturating_add(1);
            }
            result
        };
        if let Ok(report) = &execution {
            self.metrics.select_backend(running_variance_backend(
                self.config,
                source.kind(),
                source_rows.width(),
                was_initialized,
            ));
            record_background_parallelism(&mut self.metrics, *report);
            let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
            self.metrics.record_pixels(pixels, pixels);
            self.metrics.record_io_bytes(
                background_input_bytes(descriptor.fourcc, descriptor.width, descriptor.height),
                pixels,
            );
            let model_len = self.mean.len().saturating_add(self.variance.len());
            self.metrics
                .record_model_bytes(model_len.saturating_mul(size_of::<f32>()) as u64);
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
        let len = self.width.saturating_mul(self.height);
        self.mean.clear();
        self.mean.resize(len, 0.0);
        self.variance.clear();
        self.variance.resize(len, 0.0);
        let width = self.width;
        let initial_variance = self.config.initial_variance;
        let report = row_execution::for_each_visible_row_mut_with_two_aux(
            dst,
            0,
            &mut self.mean,
            width,
            &mut self.variance,
            width,
            |y, dst_row, mean_row, variance_row| {
                let source_row = source_rows.row(y)?;
                let dst_row = dst_row.get_mut(..width).ok_or(
                    EidosError::InvalidFrameDescriptor {
                        reason: "running-variance destination row is shorter than visible width",
                    },
                )?;
                for (x, ((mean, variance), dst)) in mean_row
                    .iter_mut()
                    .zip(variance_row.iter_mut())
                    .zip(dst_row.iter_mut())
                    .enumerate()
                {
                    *mean = f32::from(source_row.value(x)?);
                    *variance = initial_variance;
                    *dst = 0;
                }
                Ok(())
            },
        )?;
        self.frames = 1;
        Ok(report)
    }

    pub fn confidence_at(&self, x: usize, y: usize, value: u8) -> Option<BackgroundConfidence> {
        let index = y.checked_mul(self.width)?.checked_add(x)?;
        let mean = *self.mean.get(index)?;
        let variance = self.variance.get(index).copied().unwrap_or(0.0).max(1.0);
        let normalized = (f32::from(value) - mean).abs() / variance.sqrt().max(1.0);
        Some(BackgroundConfidence {
            value: (1.0 - normalized / self.config.sigma_threshold.max(1.0)).clamp(0.0, 1.0),
        })
    }
}

fn running_variance_backend(
    config: RunningVarianceBackgroundConfig,
    source_kind: LumaSourceKind,
    width: usize,
    updating_existing_model: bool,
) -> CvBackendKind {
    if !updating_existing_model
        || width < 4
        || config.update_policy != BackgroundUpdatePolicy::AdaptAlways
        || config.shadow_policy != BackgroundShadowPolicy::Disabled
        || !matches!(source_kind, LumaSourceKind::Native | LumaSourceKind::Nv12)
    {
        return CvBackendKind::ScalarSpecialized;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        CvBackendKind::Neon
    }
    #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
    {
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        {
            if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
                return CvBackendKind::X86Sse2;
            }
        }
        CvBackendKind::ScalarSpecialized
    }
}

impl CvInstrumentedOp for RunningVarianceBackground {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::MotionRunningVarianceBackground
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

background_paths!(
    RUNNING_VARIANCE_BACKGROUND_PATHS,
    CvOperationId::MotionRunningVarianceBackground
);
