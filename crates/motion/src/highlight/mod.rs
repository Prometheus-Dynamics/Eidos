use crate::{
    EidosResult, HighlightColor, HighlightMotionArgs, HighlightMotionConfig,
    MotionDrawBlendAlignment, MotionHighlightBlendMode, MotionHighlighter,
};
use eidos_core::{
    CvDimensions, CvInstrumentedOp, CvMetricsLevel, CvOperationId, CvOperationMetrics,
    CvParallelismKind, CvPathDeclaration, CvPathKind, CvPathPolicy, EidosError, FourCc,
};
use eidos_frame::{
    FrameFormatClass, MaskHighlightPackedRowPlan, PackedChannels, validate_mask_dst,
    validate_no_alias_if_required, validate_same_dimensions, validate_writable,
};

const MOTION_HIGHLIGHTER_PATHS: &[CvPathDeclaration] = &[
    motion_highlighter_path(FourCc::RG24),
    motion_highlighter_path(FourCc::RGB3),
    motion_highlighter_path(FourCc::BG24),
    motion_highlighter_path(FourCc::BGR3),
    motion_highlighter_path(FourCc::RGBA),
    motion_highlighter_path(FourCc::BGRA),
];

const fn motion_highlighter_path(format: FourCc) -> CvPathDeclaration {
    CvPathDeclaration::new(
        CvOperationId::MotionHighlighter,
        CvPathKind::Native,
        format,
        format,
        2,
        1,
    )
}

fn prepare_highlight_plan(
    channels: PackedChannels,
    width: usize,
    color: HighlightColor,
    blend: MotionHighlightBlendMode,
) -> MaskHighlightPackedRowPlan {
    match blend {
        MotionHighlightBlendMode::Replace => {
            MaskHighlightPackedRowPlan::replace(channels, width, color.r, color.g, color.b)
        }
        MotionHighlightBlendMode::SourceOver => {
            MaskHighlightPackedRowPlan::average(channels, width, color.r, color.g, color.b)
        }
        MotionHighlightBlendMode::Additive => {
            MaskHighlightPackedRowPlan::additive(channels, width, color.r, color.g, color.b)
        }
    }
}

impl MotionHighlighter {
    pub fn new(config: HighlightMotionConfig) -> Self {
        Self {
            config,
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MotionHighlighter),
        }
    }

    pub fn config(&self) -> HighlightMotionConfig {
        self.config
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        MOTION_HIGHLIGHTER_PATHS
    }

    pub fn with_metrics_level(mut self, level: CvMetricsLevel) -> Self {
        self.set_metrics_level(level);
        self
    }

    pub fn with_path_policy(mut self, policy: CvPathPolicy) -> Self {
        self.set_path_policy(policy);
        self
    }

    pub fn apply(&mut self, args: HighlightMotionArgs<'_>) -> EidosResult<()> {
        self.apply_with_blend(args, MotionHighlightBlendMode::Replace)
    }

    pub fn apply_with_blend(
        &mut self,
        args: HighlightMotionArgs<'_>,
        blend: MotionHighlightBlendMode,
    ) -> EidosResult<()> {
        let descriptor = args.frame.descriptor();
        let timer = self.metrics.begin(
            descriptor.fourcc,
            descriptor.fourcc,
            CvDimensions {
                width: descriptor.width,
                height: descriptor.height,
            },
            None,
        );
        validate_same_dimensions(args.mask.as_frame(), args.frame)?;
        validate_mask_dst(args.mask)?;
        validate_no_alias_if_required(args.mask.as_frame(), args.frame)?;
        let writable = validate_writable(args.frame)?;
        let channels = match writable.format_class() {
            FrameFormatClass::PackedColor(channels) => channels,
            _ => {
                self.metrics.finish(timer);
                return Err(EidosError::UnsupportedFormat {
                    fourcc: args.frame.descriptor().fourcc,
                });
            }
        };
        self.metrics.select_path(CvPathKind::Native);
        let width = descriptor.width as usize;
        let height = descriptor.height as usize;
        let pixels = width
            .checked_mul(height)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "motion highlight pixel count overflowed",
            })?;
        let packed_bytes = pixels.checked_mul(channels.bytes_per_pixel()).ok_or(
            EidosError::InvalidFrameDescriptor {
                reason: "motion highlight visible byte count overflowed",
            },
        )?;
        let mask_shape = args.mask.as_frame().plane_shape(0)?;
        let frame_shape = args.frame.plane_shape(0)?;
        let use_contiguous_serial =
            !eidos_frame::row_execution::auto_prefers_rayon(height, packed_bytes)
                && mask_shape.stride == mask_shape.row_bytes
                && frame_shape.stride == frame_shape.row_bytes;
        let color = self.config.color;
        let plan = prepare_highlight_plan(
            channels,
            if use_contiguous_serial { pixels } else { width },
            color,
            blend,
        );
        self.metrics.select_backend(plan.backend());
        let result: EidosResult<(CvParallelismKind, usize)> = if use_contiguous_serial {
            let mask_plane = args
                .mask
                .as_frame()
                .try_as_contiguous_visible_plane(0)?
                .ok_or_else(|| EidosError::InvalidFrameLayout {
                    reason: "tight motion highlight mask did not expose a contiguous plane"
                        .to_owned(),
                })?;
            let frame_plane = args
                .frame
                .try_as_contiguous_visible_plane_mut(0)?
                .ok_or_else(|| EidosError::InvalidFrameLayout {
                    reason: "tight motion highlight frame did not expose a contiguous plane"
                        .to_owned(),
                })?;
            plan.apply(mask_plane, frame_plane);
            Ok((CvParallelismKind::Serial, 1))
        } else {
            let mask_rows = args.mask.as_frame().visible_rows(0)?;
            eidos_frame::row_execution::for_each_visible_row_mut(args.frame, 0, |y, row| {
                let mask_row = mask_rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "motion highlight mask row is outside frame data",
                })?;
                plan.apply(mask_row.data(), row);
                Ok(())
            })
            .map(|execution| {
                (
                    if execution.used_rayon() {
                        CvParallelismKind::Rayon
                    } else {
                        CvParallelismKind::Serial
                    },
                    execution.worker_threads(),
                )
            })
        };
        if let Ok(&(parallelism, worker_threads)) = result.as_ref() {
            self.metrics.select_parallelism(parallelism, worker_threads);
            let metric_pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
            let metric_packed_bytes =
                metric_pixels.saturating_mul(channels.bytes_per_pixel() as u64);
            self.metrics
                .record_pixels(metric_pixels.saturating_mul(2), metric_pixels);
            self.metrics.record_io_bytes(
                metric_packed_bytes.saturating_add(metric_pixels),
                metric_packed_bytes,
            );
        }
        self.metrics.finish(timer);
        result.map(|_| ())
    }
}

impl CvInstrumentedOp for MotionHighlighter {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::MotionHighlighter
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

pub fn draw_blend_alignment() -> MotionDrawBlendAlignment {
    MotionDrawBlendAlignment {
        replace: MotionHighlightBlendMode::Replace,
        source_over: MotionHighlightBlendMode::SourceOver,
        additive: MotionHighlightBlendMode::Additive,
    }
}
