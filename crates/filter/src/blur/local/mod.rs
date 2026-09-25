use super::*;
use crate::blur::baseline::{
    DerivedLuma3x3Scratch, Local5x5RowScratch, local_filter_5x5_min_max_range_row_pair,
    local_filter_5x5_native_extrema_row_pair, local_filter_independent_row, local_filter_rows,
    median_3x3_backend, median_blur_cached_derived_3x3_row,
};
use eidos_frame::row_execution;
use std::time::Instant;

luma_filter_paths!(
    LOCAL_FILTER_PATHS,
    local_filter_path,
    CvOperationId::FilterLocal
);

impl LocalFilter {
    pub fn new(config: LocalFilterConfig) -> Self {
        Self {
            config,
            window: Vec::new(),
            row_tags: Vec::new(),
            metrics: CvMetricsState::new(CvOperationId::FilterLocal),
        }
    }

    pub fn config(&self) -> LocalFilterConfig {
        self.config
    }

    pub fn scratch_capacity_pixels(&self) -> usize {
        self.window
            .capacity()
            .saturating_add(self.row_tags.capacity() * std::mem::size_of::<usize>())
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        LOCAL_FILTER_PATHS
    }

    pub fn with_metrics_level(mut self, level: CvMetricsLevel) -> Self {
        self.set_metrics_level(level);
        self
    }

    pub fn with_path_policy(mut self, policy: CvPathPolicy) -> Self {
        self.set_path_policy(policy);
        self
    }

    pub fn apply(&mut self, args: FrameToFrameArgs<'_>) -> EidosResult<()> {
        let descriptor = args.src.descriptor();
        let output_format = args.dst.as_frame().descriptor().fourcc;
        let dimensions = CvDimensions {
            width: descriptor.width,
            height: descriptor.height,
        };
        let timer = self
            .metrics
            .begin(descriptor.fourcc, output_format, dimensions, None);
        validate_same_dimensions(args.src, args.dst.as_frame())?;
        validate_luma_dst(args.dst)?;
        validate_no_alias_if_required(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        let kernel = luma_filter_kernel(descriptor.fourcc, output_format)?;
        if self.path_policy() == CvPathPolicy::RequireNative && !kernel.path_kind.is_native() {
            self.metrics
                .reject_path_by_policy(CvPathPolicy::RequireNative, kernel.path_kind);
            self.metrics.finish(timer);
            return Err(EidosError::OperationFailed {
                context: "eidos-filter::local_filter".to_owned(),
                reason: "selected local filter path is not native".to_owned(),
            });
        }
        self.metrics.select_path(kernel.path_kind);

        let luma_start = Instant::now();
        let src = luma_source(args.src, LumaPolicy::PreferNative)?;
        let src_rows = src.rows()?;
        self.metrics
            .record_stage_timing(1, luma_start.elapsed().as_nanos());
        let dst_shape = args.dst.as_frame().plane_shape(0)?;
        if src_rows.len() != dst_shape.height || src_rows.width() != dst_shape.row_bytes {
            return Err(EidosError::IncompatibleFrames {
                reason: "local filter source luma shape and destination luma shape differ",
            });
        }
        if self.config.radius == 1 && self.config.border == BorderMode::Clamp {
            self.window.reserve(9);
        }

        let row_start = Instant::now();
        let packed = matches!(src_rows.kind(), LumaSourceKind::PackedColor(_));
        // Keep this source-neutral and ahead of the broad packed serial route:
        // the worker-local kernel owns its derived-luma and extrema row rings.
        let fixed_5x5_extrema = self.config.radius == 2
            && self.config.border == BorderMode::Clamp
            && matches!(
                self.config.mode,
                LocalFilterMode::Min | LocalFilterMode::Max | LocalFilterMode::Range
            );
        let large_native_extrema = self.config.radius > 2
            && self.config.border == BorderMode::Clamp
            && matches!(
                self.config.mode,
                LocalFilterMode::Min | LocalFilterMode::Max | LocalFilterMode::Range
            )
            && matches!(
                src_rows.kind(),
                LumaSourceKind::Native | LumaSourceKind::Nv12
            );
        let cached_yuyv_median = self.config.radius == 1
            && self.config.border == BorderMode::Clamp
            && self.config.mode == LocalFilterMode::Median
            && src_rows.kind() == LumaSourceKind::Yuyv;
        let (result, execution, transient_scratch_per_worker) = if fixed_5x5_extrema {
            let width = src_rows.width();
            let mode = self.config.mode;
            let source = src_rows.kind();
            let scratch_bytes = Local5x5RowScratch::required_capacity_bytes(width, mode, source);
            let execution = match (source, mode) {
                (LumaSourceKind::Native | LumaSourceKind::Nv12, LocalFilterMode::Min) => {
                    row_execution::for_each_visible_row_pair_mut_with_state(
                        args.dst.as_frame_mut(),
                        0,
                        || Local5x5RowScratch::new(width, LocalFilterMode::Min, source),
                        |scratch, y, first_dst, second_dst| {
                            local_filter_5x5_native_extrema_row_pair::<false>(
                                src_rows, y, first_dst, second_dst, scratch,
                            )
                        },
                    )
                }
                (LumaSourceKind::Native | LumaSourceKind::Nv12, LocalFilterMode::Max) => {
                    row_execution::for_each_visible_row_pair_mut_with_state(
                        args.dst.as_frame_mut(),
                        0,
                        || Local5x5RowScratch::new(width, LocalFilterMode::Max, source),
                        |scratch, y, first_dst, second_dst| {
                            local_filter_5x5_native_extrema_row_pair::<true>(
                                src_rows, y, first_dst, second_dst, scratch,
                            )
                        },
                    )
                }
                _ => row_execution::for_each_visible_row_pair_mut_with_state(
                    args.dst.as_frame_mut(),
                    0,
                    || Local5x5RowScratch::new(width, mode, source),
                    |scratch, y, first_dst, second_dst| {
                        local_filter_5x5_min_max_range_row_pair(
                            mode, src_rows, y, first_dst, second_dst, scratch,
                        )
                    },
                ),
            };
            match execution {
                Ok(report) => (Ok(()), Some(report), scratch_bytes),
                Err(err) => (Err(err), None, scratch_bytes),
            }
        } else if packed || large_native_extrema {
            let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
            (
                local_filter_rows(
                    self.config,
                    src_rows,
                    &mut dst_rows,
                    &mut self.window,
                    &mut self.row_tags,
                ),
                None,
                0,
            )
        } else if cached_yuyv_median {
            let width = src_rows.width();
            match row_execution::for_each_visible_row_mut_with_state(
                args.dst.as_frame_mut(),
                0,
                || DerivedLuma3x3Scratch::new(width),
                |scratch, y, dst| median_blur_cached_derived_3x3_row(src_rows, y, dst, scratch),
            ) {
                Ok(report) => (Ok(()), Some(report), width.saturating_mul(3)),
                Err(err) => (Err(err), None, width.saturating_mul(3)),
            }
        } else {
            match row_execution::for_each_visible_row_mut(args.dst.as_frame_mut(), 0, |y, dst| {
                local_filter_independent_row(self.config, src_rows, y, dst)
            }) {
                Ok(report) => (Ok(()), Some(report), 0),
                Err(err) => (Err(err), None, 0),
            }
        };
        if result.is_ok() {
            self.metrics
                .record_stage_timing(2, row_start.elapsed().as_nanos());
            self.metrics.select_backend(local_filter_backend(
                self.config,
                src_rows.kind(),
                src_rows.width(),
            ));
            self.metrics.select_parallelism(
                if execution.is_some_and(|report| report.used_rayon()) {
                    CvParallelismKind::Rayon
                } else {
                    CvParallelismKind::Serial
                },
                execution.map_or(1, |report| report.worker_threads()),
            );
            let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
            self.metrics.record_pixels(pixels, pixels);
            self.metrics.record_io_bytes(
                luma_filter_input_bytes(descriptor.fourcc, descriptor.width, descriptor.height),
                luma_filter_output_bytes(descriptor.width, descriptor.height),
            );
            let transient_scratch = transient_scratch_per_worker
                .saturating_mul(execution.map_or(1, |report| report.worker_threads()));
            self.metrics.record_scratch_high_water(
                self.scratch_capacity_pixels()
                    .saturating_add(transient_scratch),
            );
        }
        self.metrics.finish(timer);
        result
    }
}

fn local_filter_backend(
    config: LocalFilterConfig,
    source: LumaSourceKind,
    width: usize,
) -> CvBackendKind {
    if config.radius == 1
        && config.border == BorderMode::Clamp
        && config.mode == LocalFilterMode::Median
        && matches!(
            source,
            LumaSourceKind::Native
                | LumaSourceKind::Nv12
                | LumaSourceKind::Yuyv
                | LumaSourceKind::PackedColor(_)
        )
    {
        return median_3x3_backend(width);
    }
    CvBackendKind::ScalarSpecialized
}

impl CvInstrumentedOp for LocalFilter {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::FilterLocal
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
