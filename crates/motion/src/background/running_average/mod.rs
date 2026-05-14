use super::baseline::*;
use super::*;
use eidos_core::{
    CvBackendKind, CvDimensions, CvInstrumentedOp, CvMetricsLevel, CvOperationId,
    CvOperationMetrics, CvPathDeclaration, CvPathKind, CvPathPolicy,
};
use eidos_frame::LumaSourceKind;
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
        self.metrics
            .select_path(background_luma_path(source.kind()));
        self.metrics
            .select_backend(CvBackendKind::ScalarSpecialized);
        let source_rows = source.rows()?;
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        if source_rows.len() != dst_rows.len() || source_rows.width() != dst_rows.row_bytes() {
            self.metrics.finish(timer);
            return Err(EidosError::IncompatibleFrames {
                reason: "running-average background source luma and destination mask shapes differ",
            });
        }
        let result = if !self.is_initialized() {
            self.initialize(source_rows, &mut dst_rows)
        } else if self.width != source_rows.width() || self.height != source_rows.len() {
            Err(EidosError::IncompatibleFrames {
                reason: "running-average background model dimensions differ from source frame",
            })
        } else {
            let result =
                update_model_rows(self.config, source_rows, &mut self.model, &mut dst_rows);
            if result.is_ok() {
                self.frames = self.frames.saturating_add(1);
            }
            result
        };
        if result.is_ok() {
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
        result
    }

    fn initialize(
        &mut self,
        source_rows: LumaRows<'_>,
        dst_rows: &mut eidos_core::VisibleRowsMut<'_>,
    ) -> EidosResult<()> {
        self.width = source_rows.width();
        self.height = source_rows.len();
        self.model.clear();
        self.model
            .resize(self.width.saturating_mul(self.height), 0.0);
        let mut result = Ok(());
        dst_rows.for_each_row_mut(|y, mut dst_row| {
            if result.is_err() {
                return;
            }
            let source_row = match source_rows.row(y) {
                Ok(row) => row,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            for (x, dst) in dst_row.data().iter_mut().enumerate().take(self.width) {
                match source_row.value(x) {
                    Ok(value) => {
                        self.model[y * self.width + x] = f32::from(value);
                        *dst = 0;
                    }
                    Err(err) => {
                        result = Err(err);
                        return;
                    }
                }
            }
        });
        result?;
        self.frames = 1;
        Ok(())
    }
}

impl CvInstrumentedOp for RunningAverageBackground {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::MotionRunningAverageBackground
    }

    fn supported_paths(&self) -> &'static [CvPathDeclaration] {
        &[]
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
        LumaSourceKind::Native => CvPathKind::Native,
        LumaSourceKind::PackedColor(_) | LumaSourceKind::Nv12 | LumaSourceKind::Yuyv => {
            CvPathKind::DerivedLuma
        }
    }
}

pub(crate) fn background_input_bytes(fourcc: eidos_core::FourCc, width: u32, height: u32) -> u64 {
    let bytes_per_pixel = match fourcc {
        eidos_core::FourCc::RGB3 | eidos_core::FourCc::BGR3 => 3,
        eidos_core::FourCc::RGBA | eidos_core::FourCc::BGRA => 4,
        eidos_core::FourCc::YUYV => 2,
        eidos_core::FourCc::NV12 => 1,
        _ => 1,
    };
    u64::from(width)
        .saturating_mul(u64::from(height))
        .saturating_mul(bytes_per_pixel)
}
