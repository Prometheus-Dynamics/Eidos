use super::*;
use crate::blur::baseline::{
    Local5x5RowScratch, local_filter_5x5_min_max_range_row_pair,
    local_filter_5x5_native_extrema_row_pair, local_filter_independent_row, local_filter_rows,
    median_3x3_backend, median_blur_cached_derived_3x3_row,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::time::Instant;
use eidos_frame::row_execution;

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
            derived_luma: eidos_frame::derived_luma::DerivedLumaPlane::new(),
            local_pool: eidos_frame::worker_scratch::WorkerScratchPool::new(),
            derived_pool: eidos_frame::worker_scratch::WorkerScratchPool::new(),
            metrics: CvMetricsState::new(CvOperationId::FilterLocal),
        }
    }

    pub fn config(&self) -> LocalFilterConfig {
        self.config
    }

    pub fn scratch_capacity_pixels(&self) -> usize {
        self.window
            .capacity()
            .saturating_add(self.row_tags.capacity() * core::mem::size_of::<usize>())
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        LOCAL_FILTER_PATHS
    }

    pub fn apply(&mut self, args: FrameToFrameArgs<'_>) -> EidosResult<()> {
        // The rank is a percentile of the window; every route indexes the
        // sorted window by it, so one past 100 would index outside.
        if let LocalFilterMode::Rank { rank } = self.config.mode
            && rank > crate::LOCAL_FILTER_MAX_RANK
        {
            return Err(EidosError::OperationFailed {
                context: "eidos-filter::local_filter".to_owned(),
                reason: "rank is a percentile, 0 to 100".to_owned(),
            });
        }
        if crate::border_pad::uses_padded_source(self.config.border) {
            let (border, pad) = (self.config.border, self.config.radius as usize);
            return crate::border_pad::apply_padded(border, pad, args, |args| {
                let saved = core::mem::replace(&mut self.config.border, BorderMode::Clamp);
                let result = self.apply(args);
                self.config.border = saved;
                result
            });
        }
        let descriptor = args.src.descriptor();
        let output_format = args.dst.as_frame().descriptor().fourcc;
        let dimensions = CvDimensions::from(&descriptor);
        let timer = self
            .metrics
            .begin(descriptor.fourcc, output_format, dimensions, None);
        validate_same_dimensions_ref(args.src, args.dst.as_frame())?;
        validate_luma_dst(args.dst)?;
        validate_no_alias_if_required_ref(args.src, args.dst.as_frame())?;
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
        let src = luma_source_ref(args.src, LumaPolicy::PreferNative)?;
        let src_rows = src.rows()?;
        // Under Rayon, derived luma the filter would stream serially is
        // decoded once so the native route runs in parallel; the 5x5 extrema
        // and YUYV 3x3 median routes already run derived rows in parallel.
        let parallel_derived = self.config.border == BorderMode::Clamp
            && ((self.config.radius == 2
                && matches!(
                    self.config.mode,
                    LocalFilterMode::Min | LocalFilterMode::Max | LocalFilterMode::Range
                ))
                || (self.config.radius == 1
                    && self.config.mode == LocalFilterMode::Median
                    && src_rows.kind() == LumaSourceKind::Yuyv));
        let hint = crate::blur::window_derived_decode_hint(self.config.radius);
        let decoded = self
            .derived_luma
            .decode_if(!parallel_derived, &src_rows, hint)?;
        let src_rows = self.derived_luma.rows_or(src_rows)?;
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
        // Routes that note their output rows report the tallied backend; the
        // others keep the static label from `local_filter_backend`.
        let mut tallied_backend = None;
        let (result, execution, transient_scratch_per_worker) = if fixed_5x5_extrema {
            let width = src_rows.width();
            let mode = self.config.mode;
            let source = src_rows.kind();
            let scratch_bytes = Local5x5RowScratch::required_capacity_bytes(width, mode, source);
            let (execution, backend) = crate::backend::tally_route(
                CvBackendKind::ScalarSpecialized,
                u64::from(descriptor.width) * u64::from(descriptor.height),
                || match (source, mode) {
                    (LumaSourceKind::Native | LumaSourceKind::Nv12, LocalFilterMode::Min) => {
                        row_execution::for_each_visible_row_pair_mut_with_state(
                            args.dst.as_frame_mut(),
                            0,
                            crate::scratch_pool::task_scratch(
                                &self.local_pool,
                                (width, LocalFilterMode::Min, source),
                            ),
                            |scratch, y, first_dst, second_dst| {
                                local_filter_5x5_native_extrema_row_pair::<false>(
                                    &src_rows, y, first_dst, second_dst, scratch,
                                )
                            },
                        )
                    }
                    (LumaSourceKind::Native | LumaSourceKind::Nv12, LocalFilterMode::Max) => {
                        row_execution::for_each_visible_row_pair_mut_with_state(
                            args.dst.as_frame_mut(),
                            0,
                            crate::scratch_pool::task_scratch(
                                &self.local_pool,
                                (width, LocalFilterMode::Max, source),
                            ),
                            |scratch, y, first_dst, second_dst| {
                                local_filter_5x5_native_extrema_row_pair::<true>(
                                    &src_rows, y, first_dst, second_dst, scratch,
                                )
                            },
                        )
                    }
                    _ => row_execution::for_each_visible_row_pair_mut_with_state(
                        args.dst.as_frame_mut(),
                        0,
                        crate::scratch_pool::task_scratch(&self.local_pool, (width, mode, source)),
                        |scratch, y, first_dst, second_dst| {
                            local_filter_5x5_min_max_range_row_pair(
                                mode, &src_rows, y, first_dst, second_dst, scratch,
                            )
                        },
                    ),
                },
            );
            tallied_backend = Some(backend);
            match execution {
                Ok(report) => (Ok(()), Some(report), scratch_bytes),
                Err(err) => (Err(err), None, scratch_bytes),
            }
        } else if packed || large_native_extrema {
            let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
            (
                local_filter_rows(
                    self.config,
                    &src_rows,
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
                crate::scratch_pool::task_scratch(&self.derived_pool, width),
                |scratch, y, dst| median_blur_cached_derived_3x3_row(&src_rows, y, dst, scratch),
            ) {
                Ok(report) => (Ok(()), Some(report), width.saturating_mul(3)),
                Err(err) => (Err(err), None, width.saturating_mul(3)),
            }
        } else {
            match row_execution::for_each_visible_row_mut(args.dst.as_frame_mut(), 0, |y, dst| {
                local_filter_independent_row(self.config, &src_rows, y, dst)
            }) {
                Ok(report) => (Ok(()), Some(report), 0),
                Err(err) => (Err(err), None, 0),
            }
        };
        if result.is_ok() {
            self.metrics
                .record_stage_timing(2, row_start.elapsed().as_nanos());
            let backend = tallied_backend.unwrap_or_else(|| {
                let backend = local_filter_backend(self.config, src_rows.kind(), src_rows.width());
                crate::backend::note_route_pixels(
                    backend,
                    u64::from(descriptor.width) * u64::from(descriptor.height),
                );
                backend
            });
            self.metrics.select_backend(backend);
            let mut executor = decoded;
            if let Some(report) = execution {
                executor.merge(report);
            }
            executor.record_into(&mut self.metrics);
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
                    .saturating_add(transient_scratch)
                    .saturating_add(self.derived_luma.capacity_bytes()),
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
                | LumaSourceKind::Uyvy
                | LumaSourceKind::PackedColor(_)
        )
    {
        return median_3x3_backend(width);
    }
    CvBackendKind::ScalarSpecialized
}

eidos_core::impl_cv_instrumented_op!(LocalFilter, CvOperationId::FilterLocal);
