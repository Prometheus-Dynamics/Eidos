use super::*;
use crate::difference::baseline::validate_heatmap_r8;

const MOTION_TRAIL_PATHS: &[CvPathDeclaration] = &[
    motion_trail_path(FourCc::R8, FourCc::R8),
    motion_trail_path(FourCc::R8, FourCc::GREY),
    motion_trail_path(FourCc::GREY, FourCc::R8),
    motion_trail_path(FourCc::GREY, FourCc::GREY),
];

const fn motion_trail_path(input: FourCc, output: FourCc) -> CvPathDeclaration {
    CvPathDeclaration::new(
        CvOperationId::MotionTrail,
        CvPathKind::Native,
        input,
        output,
        2,
        1,
    )
}

impl MotionTrail {
    pub fn new(config: MotionTrailConfig) -> Self {
        Self {
            config,
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MotionTrail),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        MOTION_TRAIL_PATHS
    }

    pub fn with_metrics_level(mut self, level: CvMetricsLevel) -> Self {
        self.set_metrics_level(level);
        self
    }

    pub fn with_path_policy(mut self, policy: CvPathPolicy) -> Self {
        self.set_path_policy(policy);
        self
    }

    pub fn apply(&mut self, args: MotionTrailArgs<'_>) -> EidosResult<()> {
        let mask_descriptor = args.mask.as_frame().descriptor();
        let heat_descriptor = args.heatmap.as_frame().descriptor();
        let timer = self.metrics.begin(
            mask_descriptor.fourcc,
            heat_descriptor.fourcc,
            CvDimensions {
                width: mask_descriptor.width,
                height: mask_descriptor.height,
            },
            None,
        );
        validate_same_dimensions(args.mask.as_frame(), args.heatmap.as_frame())?;
        validate_motion_dst(args.mask)?;
        validate_heatmap_r8(args.heatmap)?;
        validate_writable(args.heatmap.as_frame_mut())?;
        self.metrics.select_path(CvPathKind::Native);
        self.metrics
            .select_backend(pointwise_u8_backend(mask_descriptor.width as usize));

        let mask_rows = args.mask.as_frame().visible_rows(0)?;
        let width = mask_rows.row_bytes();
        let active_increment = self.config.active_increment;
        let inactive_decay = self.config.inactive_decay;
        let result = eidos_frame::row_execution::for_each_visible_row_mut(
            args.heatmap.as_frame_mut(),
            0,
            |y, heat_row| {
                let mask_row = mask_rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "motion trail mask row is outside data",
                })?;
                eidos_frame::masked_saturating_add_else_sub_u8_row(
                    width,
                    mask_row.data(),
                    heat_row,
                    active_increment,
                    inactive_decay,
                );
                Ok(())
            },
        );
        if let Ok(execution) = &result {
            record_row_execution(&mut self.metrics, *execution);
            let pixels = u64::from(mask_descriptor.width) * u64::from(mask_descriptor.height);
            self.metrics.record_pixels(pixels.saturating_mul(2), pixels);
            self.metrics
                .record_io_bytes(pixels.saturating_mul(2), pixels);
        }
        self.metrics.finish(timer);
        result.map(|_| ())
    }
}

impl CvInstrumentedOp for MotionTrail {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::MotionTrail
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
