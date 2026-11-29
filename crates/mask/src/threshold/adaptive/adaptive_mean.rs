use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

impl AdaptiveMeanThreshold {
    pub fn new(config: AdaptiveThresholdConfig) -> Self {
        Self {
            config,
            scratch: Scratch::new(),
            roi_column_sums: Vec::new(),
            luma_row_ring: Vec::new(),
            luma_row_tags: Vec::new(),
            diagnostics: AdaptiveMeanThresholdDiagnostics::default(),
            parallel: ParallelWindow::new(),
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskAdaptiveMeanThreshold),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        ADAPTIVE_MEAN_THRESHOLD_PATHS
    }

    pub fn config(&self) -> AdaptiveThresholdConfig {
        self.config
    }

    pub fn scratch_diagnostics(&self) -> ScratchDiagnostics {
        self.parallel.add_to(self.serial_scratch_diagnostics())
    }

    fn serial_scratch_diagnostics(&self) -> ScratchDiagnostics {
        let mut diagnostics = self.scratch.diagnostics();
        let column_bytes = self
            .roi_column_sums
            .capacity()
            .saturating_mul(core::mem::size_of::<u32>());
        let ring_bytes = self.luma_row_ring.capacity();
        let tag_bytes = self
            .luma_row_tags
            .capacity()
            .saturating_mul(core::mem::size_of::<usize>());
        let extra_bytes = column_bytes
            .saturating_add(ring_bytes)
            .saturating_add(tag_bytes);
        diagnostics.live_bytes = diagnostics.live_bytes.saturating_add(extra_bytes);
        diagnostics.capacity_bytes = diagnostics.capacity_bytes.saturating_add(extra_bytes);
        diagnostics.peak_capacity_bytes =
            diagnostics.peak_capacity_bytes.saturating_add(extra_bytes);
        diagnostics
    }

    pub fn diagnostics(&self) -> AdaptiveMeanThresholdDiagnostics {
        self.diagnostics
    }

    /// Heap bytes of the serial path's scratch (the row executor's band
    /// scratch excluded), without building [`Self::scratch_diagnostics`]:
    /// `(in use, capacity)`. No allocation.
    pub fn scratch_bytes(&self) -> (usize, usize) {
        let extra = |len: usize, cap: usize| {
            (
                len.saturating_mul(core::mem::size_of::<u32>()),
                cap.saturating_mul(core::mem::size_of::<u32>()),
            )
        };
        let (column_live, column_cap) =
            extra(self.roi_column_sums.len(), self.roi_column_sums.capacity());
        let tag = core::mem::size_of::<usize>();
        let live = self.scratch.live_bytes()
            + column_live
            + self.luma_row_ring.len()
            + self.luma_row_tags.len() * tag;
        let capacity = self.scratch.capacity_bytes()
            + column_cap
            + self.luma_row_ring.capacity()
            + self.luma_row_tags.capacity() * tag;
        (live, capacity)
    }

    pub fn apply(&mut self, args: ThresholdArgs<'_>) -> EidosResult<()> {
        self.apply_with_polarity(args, ThresholdPolarity::Binary)
    }

    pub fn apply_roi(&mut self, args: RoiThresholdArgs<'_>) -> EidosResult<()> {
        self.apply_roi_with_polarity(args, ThresholdPolarity::Binary)
    }

    pub fn apply_with_polarity(
        &mut self,
        args: ThresholdArgs<'_>,
        polarity: ThresholdPolarity,
    ) -> EidosResult<()> {
        self.apply_ref_with_polarity(args.src.frame_ref(), args.dst, polarity)
    }

    /// [`Self::apply_with_polarity`] with a [`FrameRef`] source (a frame of any pool).
    pub fn apply_ref_with_polarity(
        &mut self,
        src: FrameRef<'_>,
        dst: &mut MaskFrame,
        polarity: ThresholdPolarity,
    ) -> EidosResult<()> {
        let dst_format = dst.as_frame().descriptor().fourcc;
        let Self {
            config,
            scratch,
            luma_row_ring,
            luma_row_tags,
            diagnostics,
            parallel,
            metrics,
            ..
        } = self;
        measure_luma_threshold_executor(metrics, src, dst_format, full_region(src), || {
            *diagnostics = AdaptiveMeanThresholdDiagnostics::default();
            let rule = MeanRule {
                offset: config.offset,
                polarity,
            };
            // The serial radius-3 rows of x86 and NEON stream one window
            // down the frame faster than four Rayon workers ran the
            // per-row window route (79 against 143 us at 640x480, 382
            // against 594 us at 1080p on a Ryzen 9 5900X), so they stay
            // serial.
            let serial_rows = config.radius == 3 && crate::luma_vector::native_lanes();
            if !serial_rows
                && box_threshold_supported(rule, config.radius)
                && let Some(executor) = try_parallel(src, &mut *dst, |rows, dst| {
                    parallel.threshold(rule, config.radius, false, rows, dst)
                })?
            {
                return Ok(executor);
            }
            let source = luma_source_ref(src, LumaPolicy::PreferNative)?;
            validate_same_dimensions_ref(src, dst.as_frame())?;
            validate_mask_dst(dst)?;
            validate_no_alias_if_required_ref(src, dst.as_frame())?;
            validate_writable(dst.as_frame_mut())?;

            let source_rows = source.rows()?;
            let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
            if source_rows.len() != dst_rows.len() || source_rows.width() != dst_rows.row_bytes() {
                return Err(EidosError::IncompatibleFrames {
                    reason: "adaptive threshold source luma shape and destination mask shape differ",
                });
            }
            adaptive_mean_threshold_rows(
                *config,
                polarity,
                source_rows,
                &mut dst_rows,
                scratch,
                luma_row_ring,
                luma_row_tags,
                diagnostics,
            )
            .map(|()| ExecutionSummary::serial())
        })
    }

    pub fn apply_runs_with_polarity(
        &mut self,
        src: &FrameLease,
        dst: &mut RunImage,
        polarity: ThresholdPolarity,
    ) -> EidosResult<()> {
        self.diagnostics = AdaptiveMeanThresholdDiagnostics::default();
        let source = luma_source(src, LumaPolicy::PreferNative)?;
        let source_rows = source.rows()?;
        adaptive_mean_threshold_runs(
            self.config,
            polarity,
            source_rows,
            dst,
            &mut self.scratch,
            &mut self.diagnostics,
        )
    }

    pub fn apply_runs_range_with_polarity(
        &mut self,
        src: &FrameLease,
        dst: &mut Vec<BinaryRun>,
        polarity: ThresholdPolarity,
        row_start: usize,
        row_end: usize,
    ) -> EidosResult<()> {
        self.diagnostics = AdaptiveMeanThresholdDiagnostics::default();
        let source = luma_source(src, LumaPolicy::PreferNative)?;
        let source_rows = source.rows()?;
        adaptive_mean_threshold_runs_range(
            self.config,
            polarity,
            source_rows,
            row_start,
            row_end,
            dst,
            &mut self.scratch,
            &mut self.diagnostics,
        )
    }

    pub fn apply_dark_bright_runs_range(
        &mut self,
        src: &FrameLease,
        dark_dst: &mut Vec<BinaryRun>,
        bright_dst: &mut Vec<BinaryRun>,
        bright_offset: i16,
        row_start: usize,
        row_end: usize,
    ) -> EidosResult<()> {
        self.diagnostics = AdaptiveMeanThresholdDiagnostics::default();
        let source = luma_source(src, LumaPolicy::PreferNative)?;
        let source_rows = source.rows()?;
        adaptive_mean_threshold_dark_bright_runs_range(
            self.config,
            bright_offset,
            source_rows,
            row_start,
            row_end,
            dark_dst,
            bright_dst,
            &mut self.scratch,
            &mut self.diagnostics,
        )
    }

    pub fn apply_compact_runs_with_polarity(
        &mut self,
        src: &FrameLease,
        dst: &mut CompactRunImage,
        polarity: ThresholdPolarity,
    ) -> EidosResult<()> {
        self.apply_compact_runs_with_polarity_ref(src.frame_ref(), dst, polarity)
    }

    /// [`Self::apply_compact_runs_with_polarity`] with a [`FrameRef`] source (a frame of any pool).
    pub fn apply_compact_runs_with_polarity_ref(
        &mut self,
        src: FrameRef<'_>,
        dst: &mut CompactRunImage,
        polarity: ThresholdPolarity,
    ) -> EidosResult<()> {
        self.diagnostics = AdaptiveMeanThresholdDiagnostics::default();
        let source = luma_source_ref(src, LumaPolicy::PreferNative)?;
        let source_rows = source.rows()?;
        adaptive_mean_threshold_compact_runs(
            self.config,
            polarity,
            source_rows,
            dst,
            &mut self.scratch,
            &mut self.diagnostics,
        )
    }

    /// Starts [`Self::apply_compact_runs_with_polarity`] over a frame whose
    /// rows arrive top to bottom: resets `dst` to the frame size and
    /// `slices` to the frame's route. Rows are then thresholded by
    /// [`Self::advance_compact_runs_slices`] as they become ready. Reads no
    /// pixels.
    pub fn begin_compact_runs_slices(
        &mut self,
        src: &FrameLease,
        dst: &mut CompactRunImage,
        polarity: ThresholdPolarity,
        slices: &mut crate::CompactRunSlices,
    ) -> EidosResult<()> {
        self.begin_compact_runs_slices_ref(src.frame_ref(), dst, polarity, slices)
    }

    /// [`Self::begin_compact_runs_slices`] with a [`FrameRef`] source (a frame of any pool).
    pub fn begin_compact_runs_slices_ref(
        &mut self,
        src: FrameRef<'_>,
        dst: &mut CompactRunImage,
        polarity: ThresholdPolarity,
        slices: &mut crate::CompactRunSlices,
    ) -> EidosResult<()> {
        self.diagnostics = AdaptiveMeanThresholdDiagnostics::default();
        let source = luma_source_ref(src, LumaPolicy::PreferNative)?;
        let rows = source.rows()?;
        dst.reset_dimensions(rows.width() as u32, rows.len() as u32)?;
        dst.reserve_runs(rows.width().saturating_mul(rows.len()).saturating_div(32));
        slices.route = crate::threshold::SlicedRunsRoute::select(self.config, polarity, &rows);
        slices.polarity = polarity;
        slices.height = rows.len();
        slices.rows_done = 0;
        Ok(())
    }

    /// Thresholds every row of the frame `slices` was begun on whose window
    /// lies in source rows `0..rows_ready`, and returns the rows of `dst`
    /// finished so far. Rows at or past `rows_ready` are never read, so the
    /// frame may still be filling below them. A row needs the `radius` rows
    /// below it (none past the last row), and once `rows_ready` reaches the
    /// height every row is finished. The runs are exactly those of
    /// [`Self::apply_compact_runs_with_polarity`] on the complete frame,
    /// however the rows were split. Routes that cannot resume (other radii
    /// on the strided rows, packed colour) threshold the whole frame once
    /// every row is ready.
    pub fn advance_compact_runs_slices(
        &mut self,
        src: &FrameLease,
        rows_ready: usize,
        dst: &mut CompactRunImage,
        slices: &mut crate::CompactRunSlices,
    ) -> EidosResult<usize> {
        self.advance_compact_runs_slices_ref(src.frame_ref(), rows_ready, dst, slices)
    }

    /// [`Self::advance_compact_runs_slices`] with a [`FrameRef`] source (a frame of any pool).
    pub fn advance_compact_runs_slices_ref(
        &mut self,
        src: FrameRef<'_>,
        rows_ready: usize,
        dst: &mut CompactRunImage,
        slices: &mut crate::CompactRunSlices,
    ) -> EidosResult<usize> {
        let source = luma_source_ref(src, LumaPolicy::PreferNative)?;
        let rows = source.rows()?;
        let crate::CompactRunSlices {
            route,
            polarity,
            window,
            column_sums,
            rows_done,
            ..
        } = slices;
        *rows_done = crate::threshold::adaptive_mean_threshold_compact_runs_advance(
            self.config,
            *polarity,
            rows,
            rows_ready,
            route,
            window,
            column_sums,
            dst,
            &mut self.scratch,
            &mut self.diagnostics,
        )?;
        Ok(*rows_done)
    }

    /// Thresholds the `roi` window of `src` into `dst`'s foreground runs, in
    /// the window's own coordinates (`dst` is `roi.width` x `roi.height`).
    ///
    /// The window is thresholded exactly as a frame holding only its pixels
    /// would be by [`Self::apply_compact_runs_with_polarity`] (same kernels,
    /// same border rule at the window's edges), without copying them. So a
    /// pixel at least `radius` from every window edge that is not also a
    /// frame edge gets the same value as in the full-frame runs. Steady
    /// state makes no heap allocations.
    pub fn apply_compact_runs_roi_with_polarity(
        &mut self,
        src: &FrameLease,
        roi: eidos_frame::FrameRoi,
        dst: &mut CompactRunImage,
        polarity: ThresholdPolarity,
    ) -> EidosResult<()> {
        self.apply_compact_runs_roi_with_polarity_ref(src.frame_ref(), roi, dst, polarity)
    }

    /// [`Self::apply_compact_runs_roi_with_polarity`] with a [`FrameRef`] source (a frame of any pool).
    pub fn apply_compact_runs_roi_with_polarity_ref(
        &mut self,
        src: FrameRef<'_>,
        roi: eidos_frame::FrameRoi,
        dst: &mut CompactRunImage,
        polarity: ThresholdPolarity,
    ) -> EidosResult<()> {
        self.diagnostics = AdaptiveMeanThresholdDiagnostics::default();
        let source = luma_source_ref(src, LumaPolicy::PreferNative)?;
        let source_rows = source.rows()?.window(
            roi.x as usize,
            roi.y as usize,
            roi.width as usize,
            roi.height as usize,
        )?;
        adaptive_mean_threshold_compact_runs(
            self.config,
            polarity,
            source_rows,
            dst,
            &mut self.scratch,
            &mut self.diagnostics,
        )
    }

    pub fn apply_compact_runs_range_with_polarity(
        &mut self,
        src: &FrameLease,
        dst: &mut CompactRunImage,
        polarity: ThresholdPolarity,
        row_start: usize,
        row_end: usize,
    ) -> EidosResult<()> {
        self.diagnostics = AdaptiveMeanThresholdDiagnostics::default();
        let source = luma_source(src, LumaPolicy::PreferNative)?;
        let source_rows = source.rows()?;
        adaptive_mean_threshold_compact_runs_range(
            self.config,
            polarity,
            source_rows,
            row_start,
            row_end,
            dst,
            &mut self.scratch,
            &mut self.diagnostics,
        )
    }

    pub fn apply_compact_runs_mask_range_with_polarity(
        &mut self,
        src: &FrameLease,
        dst: &mut CompactRunImage,
        mask_rows: &mut [u8],
        polarity: ThresholdPolarity,
        row_start: usize,
        row_end: usize,
    ) -> EidosResult<()> {
        self.diagnostics = AdaptiveMeanThresholdDiagnostics::default();
        let source = luma_source(src, LumaPolicy::PreferNative)?;
        let source_rows = source.rows()?;
        adaptive_mean_threshold_compact_runs_mask_range(
            self.config,
            polarity,
            source_rows,
            row_start,
            row_end,
            dst,
            mask_rows,
            &mut self.scratch,
            &mut self.diagnostics,
        )
    }

    pub fn apply_bitmask_with_polarity(
        &mut self,
        src: &FrameLease,
        dst: &mut BitMaskImage,
        polarity: ThresholdPolarity,
    ) -> EidosResult<()> {
        self.diagnostics = AdaptiveMeanThresholdDiagnostics::default();
        let source = luma_source(src, LumaPolicy::PreferNative)?;
        let source_rows = source.rows()?;
        adaptive_mean_threshold_bitmask(
            self.config,
            polarity,
            source_rows,
            dst,
            &mut self.scratch,
            &mut self.diagnostics,
        )
    }

    pub fn apply_bitmask_range_with_polarity(
        &mut self,
        src: &FrameLease,
        dst: &mut BitMaskImage,
        polarity: ThresholdPolarity,
        row_start: usize,
        row_end: usize,
    ) -> EidosResult<()> {
        self.diagnostics = AdaptiveMeanThresholdDiagnostics::default();
        let source = luma_source(src, LumaPolicy::PreferNative)?;
        let source_rows = source.rows()?;
        adaptive_mean_threshold_bitmask_range(
            self.config,
            polarity,
            source_rows,
            row_start,
            row_end,
            dst,
            &mut self.scratch,
            &mut self.diagnostics,
        )
    }

    pub fn apply_roi_with_polarity(
        &mut self,
        args: RoiThresholdArgs<'_>,
        polarity: ThresholdPolarity,
    ) -> EidosResult<()> {
        let dst_format = args.dst.as_frame().descriptor().fourcc;
        let region = (args.roi.width, args.roi.height);
        let Self {
            config,
            roi_column_sums,
            metrics,
            ..
        } = self;
        measure_luma_threshold(metrics, args.src.frame_ref(), dst_format, region, || {
            let roi = roi_view(args.src, args.roi)?;
            let source_rows = roi.luma_rows(LumaPolicy::PreferNative)?;
            validate_same_dimensions(args.src, args.dst.as_frame())?;
            validate_mask_dst(args.dst)?;
            validate_no_alias_if_required(args.src, args.dst.as_frame())?;
            validate_writable(args.dst.as_frame_mut())?;

            let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
            adaptive_mean_threshold_roi_rows(
                *config,
                source_rows,
                &mut dst_rows,
                args.roi,
                roi_column_sums,
                polarity,
            )
        })
    }

    pub fn apply_row_range_with_polarity(
        &mut self,
        args: ThresholdArgs<'_>,
        row_start: usize,
        row_end: usize,
        polarity: ThresholdPolarity,
    ) -> EidosResult<()> {
        self.apply_row_range_ref_with_polarity(
            args.src.frame_ref(),
            args.dst,
            row_start,
            row_end,
            polarity,
        )
    }

    /// [`Self::apply_row_range_with_polarity`] with a [`FrameRef`] source.
    pub fn apply_row_range_ref_with_polarity(
        &mut self,
        src: FrameRef<'_>,
        dst: &mut MaskFrame,
        row_start: usize,
        row_end: usize,
        polarity: ThresholdPolarity,
    ) -> EidosResult<()> {
        let dst_format = dst.as_frame().descriptor().fourcc;
        let (width, height) = full_region(src);
        let rows = (row_end.min(height as usize).saturating_sub(row_start)) as u32;
        let Self {
            config,
            scratch,
            luma_row_ring,
            luma_row_tags,
            diagnostics,
            metrics,
            ..
        } = self;
        measure_luma_threshold(metrics, src, dst_format, (width, rows), || {
            *diagnostics = AdaptiveMeanThresholdDiagnostics::default();
            let source = luma_source_ref(src, LumaPolicy::PreferNative)?;
            validate_same_dimensions_ref(src, dst.as_frame())?;
            validate_mask_dst(dst)?;
            validate_no_alias_if_required_ref(src, dst.as_frame())?;
            validate_writable(dst.as_frame_mut())?;

            let source_rows = source.rows()?;
            let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
            if source_rows.len() != dst_rows.len() || source_rows.width() != dst_rows.row_bytes() {
                return Err(EidosError::IncompatibleFrames {
                    reason: "adaptive threshold source luma shape and destination mask shape differ",
                });
            }
            adaptive_mean_threshold_rows_range(
                *config,
                polarity,
                source_rows,
                &mut dst_rows,
                scratch,
                luma_row_ring,
                luma_row_tags,
                diagnostics,
                row_start,
                row_end,
            )
        })
    }

    pub fn apply_with_output<'a>(
        &mut self,
        args: ThresholdOutputArgs<'a>,
    ) -> EidosResult<MaskOutputResult<'a>> {
        apply_threshold_output(args, |src, dst| self.apply(ThresholdArgs { src, dst }))
    }
}

eidos_core::impl_cv_instrumented_op!(
    AdaptiveMeanThreshold,
    CvOperationId::MaskAdaptiveMeanThreshold
);

const ADAPTIVE_MEAN_THRESHOLD_PATHS: &[CvPathDeclaration] =
    &luma_to_mask_paths(CvOperationId::MaskAdaptiveMeanThreshold);

fn adaptive_mean_threshold_roi_rows(
    config: AdaptiveThresholdConfig,
    src: eidos_frame::RoiLumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    roi: eidos_frame::FrameRoi,
    column_sums: &mut Vec<u32>,
    polarity: ThresholdPolarity,
) -> EidosResult<()> {
    let height = src.len();
    let width = src.width();
    let radius = config.radius;
    column_sums.clear();
    column_sums.resize(width, 0);

    let mut summed_y_min = 0usize;
    let mut summed_y_max = 0usize;
    if height > 0 {
        summed_y_max = radius.min(height.saturating_sub(1));
        for yy in summed_y_min..=summed_y_max {
            let row = src.row(yy)?;
            for (x, sum) in column_sums.iter_mut().enumerate().take(width) {
                *sum = sum.saturating_add(u32::from(row.value(x)?));
            }
        }
    }

    let mut result = Ok(());
    dst.for_each_row_mut(|frame_y, mut dst_row| {
        if result.is_err()
            || frame_y < roi.y as usize
            || frame_y >= roi.y.saturating_add(roi.height) as usize
        {
            return;
        }
        let y = frame_y - roi.y as usize;
        let y_min = y.saturating_sub(radius);
        let y_max = y.saturating_add(radius).min(height.saturating_sub(1));
        while summed_y_min < y_min {
            let Ok(row) = src.row(summed_y_min) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "adaptive mean ROI source row is outside frame data",
                });
                return;
            };
            for (x, sum) in column_sums.iter_mut().enumerate().take(width) {
                match row.value(x) {
                    Ok(value) => *sum = sum.saturating_sub(u32::from(value)),
                    Err(err) => {
                        result = Err(err);
                        return;
                    }
                }
            }
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            let Ok(row) = src.row(summed_y_max) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "adaptive mean ROI source row is outside frame data",
                });
                return;
            };
            for (x, sum) in column_sums.iter_mut().enumerate().take(width) {
                match row.value(x) {
                    Ok(value) => *sum = sum.saturating_add(u32::from(value)),
                    Err(err) => {
                        result = Err(err);
                        return;
                    }
                }
            }
        }
        if width == 0 {
            return;
        }
        let Ok(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "adaptive mean ROI source row is outside frame data",
            });
            return;
        };
        let dst_data = dst_row.data();
        let dst_x0 = roi.x as usize;
        let mut x_min = 0usize;
        let mut x_max = radius.min(width.saturating_sub(1));
        let mut window_sum = 0u32;
        for sum in column_sums.iter().take(x_max + 1).skip(x_min) {
            window_sum = window_sum.saturating_add(*sum);
        }
        let window_height = (summed_y_max - summed_y_min + 1) as u32;
        for x in 0..width {
            let count = ((x_max - x_min + 1) as u32).saturating_mul(window_height);
            let value = match src_row.value(x) {
                Ok(value) => value,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            dst_data[dst_x0 + x] = threshold_polarity_value(
                adaptive_mean_threshold_value(value, window_sum, count, config.offset),
                polarity,
            );
            if x + 1 < width {
                let next_x_min = (x + 1).saturating_sub(radius);
                let next_x_max = (x + 1).saturating_add(radius).min(width.saturating_sub(1));
                while x_min < next_x_min {
                    window_sum = window_sum.saturating_sub(column_sums[x_min]);
                    x_min += 1;
                }
                while x_max < next_x_max {
                    x_max += 1;
                    window_sum = window_sum.saturating_add(column_sums[x_max]);
                }
            }
        }
    });
    result
}

#[inline]
fn adaptive_mean_threshold_value(value: u8, window_sum: u32, count: u32, offset: i16) -> u8 {
    let adjusted = i32::from(value) + i32::from(offset);
    if adjusted < 0 {
        return 0;
    }
    let rounded_numerator = u64::from(window_sum) + u64::from(count / 2);
    let upper = (adjusted as u64 + 1).saturating_mul(u64::from(count));
    if rounded_numerator < upper { 255 } else { 0 }
}
