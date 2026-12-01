use super::*;
use crate::types::AdaptiveBandWorkerScratch;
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
            band_workers: Vec::new(),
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
        self.apply_ref_with_polarity(args.src, args.dst, polarity)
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

    /// Thresholds `src` into per-row foreground runs in `dst` using `exec` to
    /// dispatch disjoint row bands across one or more homogeneous or
    /// heterogeneous workers.
    ///
    /// Produces run-for-run identical output to
    /// [`Self::apply_compact_runs_with_polarity`] regardless of worker count or
    /// band weights.
    pub fn apply_compact_runs_with_executor<'a>(
        &mut self,
        src: impl Into<FrameRef<'a>>,
        dst: &mut CompactRunImage,
        polarity: ThresholdPolarity,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        self.apply_compact_runs_opt_roi_with_executor(src.into(), None, dst, polarity, exec)
    }

    /// Thresholds the `roi` window of `src` into per-row foreground runs in
    /// `dst` using `exec` to dispatch disjoint row bands across one or more
    /// workers.
    ///
    /// Produces run-for-run identical output to
    /// [`Self::apply_compact_runs_roi_with_polarity`] regardless of worker
    /// count or band weights.
    pub fn apply_compact_runs_roi_with_executor<'a>(
        &mut self,
        src: impl Into<FrameRef<'a>>,
        roi: eidos_frame::FrameRoi,
        dst: &mut CompactRunImage,
        polarity: ThresholdPolarity,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        self.apply_compact_runs_opt_roi_with_executor(src.into(), Some(roi), dst, polarity, exec)
    }

    fn apply_compact_runs_opt_roi_with_executor(
        &mut self,
        src: FrameRef<'_>,
        roi: Option<eidos_frame::FrameRoi>,
        dst: &mut CompactRunImage,
        polarity: ThresholdPolarity,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        let run_serial = |this: &mut Self, dst: &mut CompactRunImage| match roi {
            Some(r) => this.apply_compact_runs_roi_with_polarity_ref(src, r, dst, polarity),
            None => this.apply_compact_runs_with_polarity_ref(src, dst, polarity),
        };
        if exec.worker_count() <= 1 {
            return run_serial(self, dst);
        }
        let source = luma_source_ref(src, LumaPolicy::PreferNative)?;
        if !matches!(
            source.kind(),
            LumaSourceKind::Native | LumaSourceKind::Nv12 | LumaSourceKind::Yuyv
        ) {
            return run_serial(self, dst);
        }
        let source_rows = match roi {
            Some(r) => source.rows()?.window(
                r.x as usize,
                r.y as usize,
                r.width as usize,
                r.height as usize,
            )?,
            None => source.rows()?,
        };
        let width = source_rows.width();
        let height = source_rows.len();
        drop(source_rows);
        if height < exec.worker_count().saturating_mul(4) {
            return run_serial(self, dst);
        }

        self.diagnostics = AdaptiveMeanThresholdDiagnostics::default();
        let config = self.config;
        let needed_workers = exec.worker_count();
        if self.band_workers.len() < needed_workers {
            self.band_workers.resize_with(needed_workers, || {
                eidos_core::sync::Mutex::new(AdaptiveBandWorkerScratch::default())
            });
        }
        for slot in &mut self.band_workers {
            let worker = match slot.get_mut() {
                Ok(w) => w,
                Err(p) => p.into_inner(),
            };
            worker.active = false;
        }
        let workers = &self.band_workers;
        let overflow = eidos_core::sync::Mutex::new(Vec::<(usize, CompactRunImage)>::new());
        let first_err = eidos_core::sync::Mutex::new(None::<EidosError>);

        exec.run_bands(height, |band_idx, y_range| {
            let Ok(band_src) = luma_source_ref(src, LumaPolicy::PreferNative) else {
                return;
            };
            let Ok(full_rows) = band_src.rows() else {
                return;
            };
            let Ok(band_rows) = (match roi {
                Some(r) => full_rows.window(
                    r.x as usize,
                    r.y as usize,
                    r.width as usize,
                    r.height as usize,
                ),
                None => Ok(full_rows),
            }) else {
                return;
            };
            let mut local_diag = AdaptiveMeanThresholdDiagnostics::default();
            if let Some(slot) = workers.get(band_idx) {
                let mut worker = match slot.lock() {
                    Ok(g) => g,
                    Err(p) => p.into_inner(),
                };
                let AdaptiveBandWorkerScratch {
                    scratch,
                    runs,
                    active,
                    ..
                } = &mut *worker;
                match adaptive_mean_threshold_compact_runs_range(
                    config,
                    polarity,
                    band_rows,
                    y_range.start,
                    y_range.end,
                    runs,
                    scratch,
                    &mut local_diag,
                ) {
                    Ok(()) => *active = true,
                    Err(err) => {
                        let mut guard = match first_err.lock() {
                            Ok(g) => g,
                            Err(p) => p.into_inner(),
                        };
                        if guard.is_none() {
                            *guard = Some(err);
                        }
                    }
                }
            } else {
                let mut local_scratch = Scratch::new();
                let mut local_runs = CompactRunImage::default();
                match adaptive_mean_threshold_compact_runs_range(
                    config,
                    polarity,
                    band_rows,
                    y_range.start,
                    y_range.end,
                    &mut local_runs,
                    &mut local_scratch,
                    &mut local_diag,
                ) {
                    Ok(()) => {
                        let mut guard = match overflow.lock() {
                            Ok(g) => g,
                            Err(p) => p.into_inner(),
                        };
                        guard.push((band_idx, local_runs));
                    }
                    Err(err) => {
                        let mut guard = match first_err.lock() {
                            Ok(g) => g,
                            Err(p) => p.into_inner(),
                        };
                        if guard.is_none() {
                            *guard = Some(err);
                        }
                    }
                }
            }
        });

        if let Some(err) = match first_err.into_inner() {
            Ok(e) => e,
            Err(p) => p.into_inner(),
        } {
            return Err(err);
        }

        let mut extra = match overflow.into_inner() {
            Ok(v) => v,
            Err(p) => p.into_inner(),
        };
        if !extra.is_empty() {
            extra.sort_unstable_by_key(|(idx, _)| *idx);
        }

        dst.reset_dimensions(width as u32, height as u32)?;
        let mut total_runs = 0usize;
        for slot in &mut self.band_workers {
            let worker = match slot.get_mut() {
                Ok(w) => w,
                Err(p) => p.into_inner(),
            };
            if worker.active {
                total_runs += worker.runs.runs.len();
            }
        }
        for (_, band) in &extra {
            total_runs += band.runs.len();
        }
        let mut row_cursor = 0usize;
        let mut swapped_first = false;
        dst.row_offsets[0] = 0;
        for slot in &mut self.band_workers {
            let worker = match slot.get_mut() {
                Ok(w) => w,
                Err(p) => p.into_inner(),
            };
            if !worker.active {
                continue;
            }
            let band_h = worker.runs.height as usize;
            if !swapped_first {
                core::mem::swap(&mut dst.runs, &mut worker.runs.runs);
                dst.row_offsets[1..=band_h].copy_from_slice(&worker.runs.row_offsets[1..=band_h]);
                row_cursor = band_h;
                // Include both the per-band initial reservation and one row's
                // worst-case spare (`width / 2 + 2`) so neither `reserve_runs`
                // nor `with_reserved_row` reallocates on Frame 1, while keeping
                // both buffers bounded strictly by geometry + `total_runs` (no
                // `capacity()` mirroring that could double across swaps).
                let need_runs = total_runs
                    .saturating_add(width / 2 + 2)
                    .max(width.saturating_mul(band_h).saturating_div(32));
                if dst.runs.capacity() < need_runs {
                    dst.runs.reserve_exact(need_runs - dst.runs.len());
                }
                if worker.runs.runs.capacity() < need_runs {
                    worker
                        .runs
                        .runs
                        .reserve_exact(need_runs - worker.runs.runs.len());
                }
                swapped_first = true;
            } else {
                let base = dst.runs.len();
                dst.runs.extend_from_slice(&worker.runs.runs);
                for y in 0..band_h {
                    dst.row_offsets[row_cursor + y + 1] = base + worker.runs.row_offsets[y + 1];
                }
                row_cursor += band_h;
            }
        }
        if !swapped_first && dst.runs.capacity() < total_runs {
            dst.runs.reserve(total_runs - dst.runs.len());
        }
        for (_, band) in &extra {
            let base = dst.runs.len();
            dst.runs.extend_from_slice(&band.runs);
            let band_h = band.height as usize;
            for y in 0..band_h {
                dst.row_offsets[row_cursor + y + 1] = base + band.row_offsets[y + 1];
            }
            row_cursor += band_h;
        }
        dst.current_row_start = dst.row_offsets[height.saturating_sub(1)];
        Ok(())
    }

    /// Fuses 2x2 (`shift == 1`) or 4x4 (`shift == 2`) box downscaling of a
    /// luma or raw Bayer8 `src` frame with radius-3 adaptive-mean compact-run
    /// extraction across `exec`, eliminating the intermediate downscaled frame
    /// allocation, write/reload traffic, and extra multi-core barrier.
    ///
    /// Produces bit-for-bit identical runs to downscaling `src` into a `GREY`
    /// frame and calling [`Self::apply_compact_runs_with_executor`].
    pub fn apply_box_downscaled_compact_runs_with_executor<'a>(
        &mut self,
        src: impl Into<FrameRef<'a>>,
        shift: u32,
        dst: &mut CompactRunImage,
        polarity: ThresholdPolarity,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        self.apply_box_downscaled_compact_runs_row_range_with_executor(
            src,
            shift,
            0,
            usize::MAX,
            dst,
            polarity,
            exec,
        )
    }

    /// Fuses 2x2 (`shift == 1`), 4x4 (`shift == 2`), or bandwidth-reduced 8x
    /// coarse (`shift == 3`) box downscaling of a direct-luma `src` frame
    /// directly with radius-3 adaptive-mean compact-run extraction over the
    /// downscaled row range `row_start..row_end` across `exec`.
    ///
    /// Produces bit-for-bit identical runs to cropping rows `row_start..row_end`
    /// out of the full-frame downscaled compact-run image (including exact
    /// halo-row context above `row_start` and below `row_end`), with zero
    /// intermediate downscaled frame buffer traffic.
    #[allow(clippy::too_many_arguments)]
    pub fn apply_box_downscaled_compact_runs_row_range_with_executor<'a>(
        &mut self,
        src: impl Into<FrameRef<'a>>,
        shift: u32,
        row_start: usize,
        row_end: usize,
        dst: &mut CompactRunImage,
        polarity: ThresholdPolarity,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        self.apply_box_downscaled_compact_runs_row_range_impl(
            src.into(),
            shift,
            false,
            row_start,
            row_end,
            dst,
            polarity,
            exec,
        )
    }

    /// Bandwidth-reduced variant of
    /// [`Self::apply_box_downscaled_compact_runs_row_range_with_executor`]:
    /// uses 1-in-4 row reads (`box4_coarse_row_direct`) for packed 2-bpp
    /// formats (`UYVY`/`YUYV`/`RGB565`) and aligned 2-in-4 row reads for
    /// 1-bpp formats (`Plane1Bpp`/`Bayer8`) at `shift == 2` (and 1-in-8 /
    /// 2-in-8 at `shift == 3`), cutting external-RAM bandwidth 2×–4× on
    /// discovery strips and dense-board fallback passes.
    #[allow(clippy::too_many_arguments)]
    pub fn apply_coarse_downscaled_compact_runs_row_range_with_executor<'a>(
        &mut self,
        src: impl Into<FrameRef<'a>>,
        shift: u32,
        row_start: usize,
        row_end: usize,
        dst: &mut CompactRunImage,
        polarity: ThresholdPolarity,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        self.apply_box_downscaled_compact_runs_row_range_impl(
            src.into(),
            shift,
            true,
            row_start,
            row_end,
            dst,
            polarity,
            exec,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn apply_box_downscaled_compact_runs_row_range_impl(
        &mut self,
        src: FrameRef<'_>,
        shift: u32,
        strided_coarse: bool,
        row_start: usize,
        row_end: usize,
        dst: &mut CompactRunImage,
        polarity: ThresholdPolarity,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        if self.config.radius != 3 || !(1..=4).contains(&shift) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "fused box-downscale adaptive mean requires radius == 3 and shift in {1, 2, 3, 4}",
            });
        }
        let Some(fmt) = eidos_frame::DirectLumaFormat::from_frame(src) else {
            return Err(EidosError::UnsupportedFormat {
                fourcc: src.format().code,
            });
        };
        let src_shape = src.plane_shape(0)?;
        let src_w = src_shape.width;
        let src_h = src_shape.height;
        let dst_w = src_w >> shift;
        let dst_h = src_h >> shift;
        if dst_w == 0 || dst_h == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "source frame is too small for fused box-downscale adaptive mean",
            });
        }
        let r_start = row_start.min(dst_h);
        let r_end = row_end.min(dst_h);
        let band_h = r_end.saturating_sub(r_start);
        if band_h == 0 {
            dst.reset_dimensions(dst_w as u32, 0)?;
            return Ok(());
        }
        let src_planes = src.planes();
        let Some(src_plane) = src_planes.first() else {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "fused box-downscale source plane is missing",
            });
        };
        let src_stride = src_plane.stride();
        let src_data = src_plane.data();
        let factor = 1usize << shift;
        let src_row_bytes = dst_w.checked_mul(factor * fmt.bytes_per_pixel()).ok_or(
            EidosError::InvalidFrameDescriptor {
                reason: "fused box-downscale source plane bounds overflow",
            },
        )?;
        let needed_src = (dst_h * factor - 1)
            .checked_mul(src_stride)
            .and_then(|o| o.checked_add(src_row_bytes))
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "fused box-downscale source plane bounds overflow",
            })?;
        if src_data.len() < needed_src {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "fused box-downscale source plane is smaller than declared dimensions",
            });
        }

        self.diagnostics = AdaptiveMeanThresholdDiagnostics::default();
        let config = self.config;

        if exec.worker_count() <= 1 || band_h < exec.worker_count().saturating_mul(4) {
            if self.band_workers.is_empty() {
                self.band_workers.push(eidos_core::sync::Mutex::new(
                    AdaptiveBandWorkerScratch::default(),
                ));
            }
            let worker = match self.band_workers[0].get_mut() {
                Ok(w) => w,
                Err(p) => p.into_inner(),
            };
            return crate::threshold::baseline::adaptive_mean_radius3_box_downscaled_compact_runs_range(
                config,
                polarity,
                fmt,
                src_data,
                src_stride,
                shift,
                strided_coarse,
                dst_w,
                dst_h,
                r_start,
                r_end,
                &mut worker.ring_u32,
                dst,
                &mut self.scratch,
            );
        }

        let needed_workers = exec.worker_count();
        if self.band_workers.len() < needed_workers {
            self.band_workers.resize_with(needed_workers, || {
                eidos_core::sync::Mutex::new(AdaptiveBandWorkerScratch::default())
            });
        }
        for slot in &mut self.band_workers {
            let worker = match slot.get_mut() {
                Ok(w) => w,
                Err(p) => p.into_inner(),
            };
            worker.active = false;
        }
        let workers = &self.band_workers;
        let overflow = eidos_core::sync::Mutex::new(Vec::<(usize, CompactRunImage)>::new());
        let first_err = eidos_core::sync::Mutex::new(None::<EidosError>);

        exec.run_bands(band_h, |band_idx, rel_range| {
            let y0 = r_start + rel_range.start;
            let y1 = r_start + rel_range.end;
            if let Some(slot) = workers.get(band_idx) {
                let mut worker = match slot.lock() {
                    Ok(g) => g,
                    Err(p) => p.into_inner(),
                };
                let AdaptiveBandWorkerScratch {
                    scratch,
                    runs,
                    ring_u32,
                    active,
                } = &mut *worker;
                match crate::threshold::baseline::adaptive_mean_radius3_box_downscaled_compact_runs_range(
                    config,
                    polarity,
                    fmt,
                    src_data,
                    src_stride,
                    shift,
                    strided_coarse,
                    dst_w,
                    dst_h,
                    y0,
                    y1,
                    ring_u32,
                    runs,
                    scratch,
                ) {
                    Ok(()) => *active = true,
                    Err(err) => {
                        let mut guard = match first_err.lock() {
                            Ok(g) => g,
                            Err(p) => p.into_inner(),
                        };
                        if guard.is_none() {
                            *guard = Some(err);
                        }
                    }
                }
            } else {
                let mut local_scratch = Scratch::new();
                let mut local_runs = CompactRunImage::default();
                let mut local_ring = Vec::new();
                match crate::threshold::baseline::adaptive_mean_radius3_box_downscaled_compact_runs_range(
                    config,
                    polarity,
                    fmt,
                    src_data,
                    src_stride,
                    shift,
                    strided_coarse,
                    dst_w,
                    dst_h,
                    y0,
                    y1,
                    &mut local_ring,
                    &mut local_runs,
                    &mut local_scratch,
                ) {
                    Ok(()) => {
                        let mut guard = match overflow.lock() {
                            Ok(g) => g,
                            Err(p) => p.into_inner(),
                        };
                        guard.push((band_idx, local_runs));
                    }
                    Err(err) => {
                        let mut guard = match first_err.lock() {
                            Ok(g) => g,
                            Err(p) => p.into_inner(),
                        };
                        if guard.is_none() {
                            *guard = Some(err);
                        }
                    }
                }
            }
        });

        if let Some(err) = match first_err.into_inner() {
            Ok(e) => e,
            Err(p) => p.into_inner(),
        } {
            return Err(err);
        }

        let mut extra = match overflow.into_inner() {
            Ok(v) => v,
            Err(p) => p.into_inner(),
        };
        if !extra.is_empty() {
            extra.sort_unstable_by_key(|(idx, _)| *idx);
        }

        dst.reset_dimensions(dst_w as u32, band_h as u32)?;
        let mut total_runs = 0usize;
        for slot in &mut self.band_workers {
            let worker = match slot.get_mut() {
                Ok(w) => w,
                Err(p) => p.into_inner(),
            };
            if worker.active {
                total_runs += worker.runs.runs.len();
            }
        }
        for (_, band) in &extra {
            total_runs += band.runs.len();
        }
        let mut row_cursor = 0usize;
        let mut swapped_first = false;
        dst.row_offsets[0] = 0;
        for slot in &mut self.band_workers {
            let worker = match slot.get_mut() {
                Ok(w) => w,
                Err(p) => p.into_inner(),
            };
            if !worker.active {
                continue;
            }
            let band_h = worker.runs.height as usize;
            if !swapped_first {
                core::mem::swap(&mut dst.runs, &mut worker.runs.runs);
                dst.row_offsets[1..=band_h].copy_from_slice(&worker.runs.row_offsets[1..=band_h]);
                row_cursor = band_h;
                // Include both the per-band initial reservation and one row's
                // worst-case spare (`dst_w / 2 + 2`) so neither `reserve_runs`
                // nor `with_reserved_row` reallocates on Frame 1, while keeping
                // both buffers bounded strictly by geometry + `total_runs` (no
                // `capacity()` mirroring that could double across swaps).
                let need_runs = total_runs
                    .saturating_add(dst_w / 2 + 2)
                    .max(dst_w.saturating_mul(band_h).saturating_div(32));
                if dst.runs.capacity() < need_runs {
                    dst.runs.reserve_exact(need_runs - dst.runs.len());
                }
                if worker.runs.runs.capacity() < need_runs {
                    worker
                        .runs
                        .runs
                        .reserve_exact(need_runs - worker.runs.runs.len());
                }
                swapped_first = true;
            } else {
                let base = dst.runs.len();
                dst.runs.extend_from_slice(&worker.runs.runs);
                for y in 0..band_h {
                    dst.row_offsets[row_cursor + y + 1] = base + worker.runs.row_offsets[y + 1];
                }
                row_cursor += band_h;
            }
        }
        if !swapped_first && dst.runs.capacity() < total_runs {
            dst.runs.reserve(total_runs - dst.runs.len());
        }
        for (_, band) in &extra {
            let base = dst.runs.len();
            dst.runs.extend_from_slice(&band.runs);
            let band_h = band.height as usize;
            for y in 0..band_h {
                dst.row_offsets[row_cursor + y + 1] = base + band.row_offsets[y + 1];
            }
            row_cursor += band_h;
        }
        dst.current_row_start = dst.row_offsets[band_h.saturating_sub(1)];
        Ok(())
    }

    /// Thresholds `args.src` into `args.dst` with `polarity`, dispatching
    /// disjoint row bands through `exec`.
    ///
    /// Produces byte-identical output to [`Self::apply_with_polarity`]
    /// regardless of worker count or heterogeneous band weights.
    pub fn apply_with_polarity_and_executor(
        &mut self,
        args: ThresholdArgs<'_>,
        polarity: ThresholdPolarity,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        if exec.worker_count() <= 1 {
            return self.apply_with_polarity(args, polarity);
        }
        let source = luma_source_ref(args.src, LumaPolicy::PreferNative)?;
        if !matches!(
            source.kind(),
            LumaSourceKind::Native | LumaSourceKind::Nv12 | LumaSourceKind::Yuyv
        ) {
            return self.apply_with_polarity(args, polarity);
        }
        validate_same_dimensions_ref(args.src, args.dst.as_frame())?;
        validate_mask_dst(args.dst)?;
        validate_no_alias_if_required_ref(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        let source_rows = source.rows()?;
        let width = source_rows.width();
        let height = source_rows.len();
        drop(source_rows);
        if height < exec.worker_count().saturating_mul(4) {
            return self.apply_with_polarity(args, polarity);
        }

        let dst_shape = args.dst.as_frame().plane_shape(0)?;
        if height != dst_shape.height || width != dst_shape.row_bytes {
            return Err(EidosError::IncompatibleFrames {
                reason: "adaptive threshold source luma shape and destination mask shape differ",
            });
        }

        self.diagnostics = AdaptiveMeanThresholdDiagnostics::default();
        let config = self.config;
        let needed_workers = exec.worker_count();
        if self.band_workers.len() < needed_workers {
            self.band_workers.resize_with(needed_workers, || {
                eidos_core::sync::Mutex::new(AdaptiveBandWorkerScratch::default())
            });
        }
        let workers = &self.band_workers;
        let src = args.src;
        let mut write = args
            .dst
            .as_frame_mut()
            .write()
            .ok_or(EidosError::FrameNotWritable {
                mutability: eidos_core::FrameMutability::ReadOnly,
            })?;
        let dst_plane = write.plane(0).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "adaptive threshold destination plane is missing",
        })?;
        let dst_stride = dst_plane.stride;
        let dst_data = dst_plane.data;
        let first_err = eidos_core::sync::Mutex::new(None::<EidosError>);

        exec.run_bands_mut(
            height,
            dst_stride,
            dst_data,
            |band_idx, y_range, dst_band| {
                let Ok(band_src) = luma_source_ref(src, LumaPolicy::PreferNative) else {
                    return;
                };
                let Ok(band_rows) = band_src.rows() else {
                    return;
                };
                let mut local_diag = AdaptiveMeanThresholdDiagnostics::default();
                let mut write_runs = |runs: &CompactRunImage| {
                    for local_y in 0..y_range.len() {
                        let row = &mut dst_band[local_y * dst_stride..local_y * dst_stride + width];
                        row.fill(0);
                        for run in runs.row_runs(local_y as u32) {
                            row[usize::from(run.start_x)..usize::from(run.end_x)].fill(255);
                        }
                    }
                };
                if let Some(slot) = workers.get(band_idx) {
                    let mut worker = match slot.lock() {
                        Ok(g) => g,
                        Err(p) => p.into_inner(),
                    };
                    let AdaptiveBandWorkerScratch { scratch, runs, .. } = &mut *worker;
                    if let Err(err) = adaptive_mean_threshold_compact_runs_range(
                        config,
                        polarity,
                        band_rows,
                        y_range.start,
                        y_range.end,
                        runs,
                        scratch,
                        &mut local_diag,
                    ) {
                        let mut guard = match first_err.lock() {
                            Ok(g) => g,
                            Err(p) => p.into_inner(),
                        };
                        if guard.is_none() {
                            *guard = Some(err);
                        }
                        return;
                    }
                    write_runs(runs);
                } else {
                    let mut local_scratch = Scratch::new();
                    let mut local_runs = CompactRunImage::default();
                    if let Err(err) = adaptive_mean_threshold_compact_runs_range(
                        config,
                        polarity,
                        band_rows,
                        y_range.start,
                        y_range.end,
                        &mut local_runs,
                        &mut local_scratch,
                        &mut local_diag,
                    ) {
                        let mut guard = match first_err.lock() {
                            Ok(g) => g,
                            Err(p) => p.into_inner(),
                        };
                        if guard.is_none() {
                            *guard = Some(err);
                        }
                        return;
                    }
                    write_runs(&local_runs);
                }
            },
        );

        if let Some(err) = match first_err.into_inner() {
            Ok(e) => e,
            Err(p) => p.into_inner(),
        } {
            return Err(err);
        }
        Ok(())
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
        measure_luma_threshold(metrics, args.src, dst_format, region, || {
            let roi = roi_view_ref(args.src, args.roi)?;
            let source_rows = roi.luma_rows(LumaPolicy::PreferNative)?;
            validate_same_dimensions_ref(args.src, args.dst.as_frame())?;
            validate_mask_dst(args.dst)?;
            validate_no_alias_if_required_ref(args.src, args.dst.as_frame())?;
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
        self.apply_row_range_ref_with_polarity(args.src, args.dst, row_start, row_end, polarity)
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

#[cfg(test)]
mod executor_tests {
    use super::*;

    struct TestScopedExecutor(&'static [u32]);

    impl eidos_core::BandExecutor for TestScopedExecutor {
        fn worker_count(&self) -> usize {
            self.0.iter().filter(|&&w| w > 0).count().max(1)
        }

        fn run_bands<F>(&self, total_rows: usize, f: F)
        where
            F: Fn(usize, core::ops::Range<usize>) + Sync,
        {
            std::thread::scope(|s| {
                eidos_core::for_each_weighted_band(total_rows, self.0, |idx, range| {
                    let f_ref = &f;
                    s.spawn(move || f_ref(idx, range));
                });
            });
        }

        fn run_bands_mut<F>(&self, total_rows: usize, dst_stride: usize, dst: &mut [u8], f: F)
        where
            F: Fn(usize, core::ops::Range<usize>, &mut [u8]) + Sync,
        {
            std::thread::scope(|s| {
                eidos_core::for_each_weighted_band_mut(
                    total_rows,
                    dst_stride,
                    dst,
                    self.0,
                    |idx, range, slice| {
                        let f_ref = &f;
                        s.spawn(move || f_ref(idx, range, slice));
                    },
                );
            });
        }
    }

    #[test]
    fn adaptive_mean_compact_runs_and_mask_with_executor_match_serial() {
        let (w, h) = (97usize, 79usize);
        let pixels: Vec<u8> = (0..w * h)
            .map(|i| {
                let (x, y) = (i % w, i / w);
                if (16..64).contains(&x) && (12..56).contains(&y) {
                    if ((x / 8) + (y / 8)) % 2 == 0 {
                        20
                    } else {
                        235
                    }
                } else {
                    ((x * 5 + y * 11) % 190 + 30) as u8
                }
            })
            .collect();
        let src = eidos_frame::from_bytes(FourCc::R8, w as u32, h as u32, &pixels).expect("src");

        for radius in [1usize, 3, 5] {
            for polarity in [ThresholdPolarity::Binary, ThresholdPolarity::BinaryInv] {
                let cfg = AdaptiveThresholdConfig { radius, offset: 7 };
                let mut serial_op = AdaptiveMeanThreshold::new(cfg);
                let mut want_runs = CompactRunImage::default();
                serial_op
                    .apply_compact_runs_with_polarity(&src, &mut want_runs, polarity)
                    .expect("serial runs");
                let mut want_mask = eidos_frame::allocate_mask(w as u32, h as u32).expect("mask");
                serial_op
                    .apply_with_polarity(
                        ThresholdArgs {
                            src: (&src).into(),
                            dst: &mut want_mask,
                        },
                        polarity,
                    )
                    .expect("serial mask");
                let want_bytes = want_mask.as_frame().to_visible_vec().expect("visible");

                let mut exec_op = AdaptiveMeanThreshold::new(cfg);
                for weights in [&[1u32][..], &[1, 1], &[9, 1], &[5, 3, 1], &[1, 1, 1, 1]] {
                    let exec = TestScopedExecutor(weights);
                    let mut got_runs = CompactRunImage::default();
                    exec_op
                        .apply_compact_runs_with_executor(&src, &mut got_runs, polarity, &exec)
                        .expect("exec runs");
                    assert_eq!(
                        got_runs, want_runs,
                        "runs radius={radius} polarity={polarity:?} weights={weights:?}"
                    );

                    let mut got_mask =
                        eidos_frame::allocate_mask(w as u32, h as u32).expect("mask");
                    exec_op
                        .apply_with_polarity_and_executor(
                            ThresholdArgs {
                                src: (&src).into(),
                                dst: &mut got_mask,
                            },
                            polarity,
                            &exec,
                        )
                        .expect("exec mask");
                    assert_eq!(
                        got_mask.as_frame().to_visible_vec().expect("visible"),
                        want_bytes,
                        "mask radius={radius} polarity={polarity:?} weights={weights:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn repeated_full_executor_calls_keep_run_capacities_strictly_flat() {
        let (w, h) = (160usize, 120usize);
        let pixels: Vec<u8> = (0..w * h)
            .map(|i| {
                let (x, y) = (i % w, i / w);
                if ((x / 6) + (y / 6)) % 2 == 0 {
                    25
                } else {
                    230
                }
            })
            .collect();
        let src = eidos_frame::from_bytes(FourCc::R8, w as u32, h as u32, &pixels).expect("src");
        let exec = TestScopedExecutor(&[1, 1]);
        let cfg = AdaptiveThresholdConfig {
            radius: 3,
            offset: 7,
        };

        // 1. Direct multi-band compact runs.
        let mut op = AdaptiveMeanThreshold::new(cfg);
        let mut dst = CompactRunImage::default();
        let mut baseline_dst_cap = 0usize;
        let mut baseline_worker_caps = Vec::new();
        for frame in 0..50 {
            op.apply_compact_runs_with_executor(
                &src,
                &mut dst,
                ThresholdPolarity::BinaryInv,
                &exec,
            )
            .expect("compact runs");
            let worker_caps: Vec<usize> = op
                .band_workers
                .iter_mut()
                .map(|s| s.get_mut().unwrap().runs.runs.capacity())
                .collect();
            if frame == 2 {
                baseline_dst_cap = dst.runs.capacity();
                baseline_worker_caps = worker_caps;
            } else if frame > 2 {
                assert_eq!(
                    dst.runs.capacity(),
                    baseline_dst_cap,
                    "dst.runs capacity grew on frame {frame}"
                );
                assert_eq!(
                    worker_caps, baseline_worker_caps,
                    "worker run capacities grew on frame {frame}"
                );
            }
        }

        // 2. Fused box-downscale (shift=1 and shift=2) multi-band compact runs.
        for shift in [1u32, 2] {
            let mut op = AdaptiveMeanThreshold::new(cfg);
            let mut dst = CompactRunImage::default();
            let mut baseline_dst_cap = 0usize;
            let mut baseline_worker_caps = Vec::new();
            for frame in 0..50 {
                op.apply_box_downscaled_compact_runs_with_executor(
                    &src,
                    shift,
                    &mut dst,
                    ThresholdPolarity::BinaryInv,
                    &exec,
                )
                .expect("fused box compact runs");
                let worker_caps: Vec<usize> = op
                    .band_workers
                    .iter_mut()
                    .map(|s| s.get_mut().unwrap().runs.runs.capacity())
                    .collect();
                if frame == 2 {
                    baseline_dst_cap = dst.runs.capacity();
                    baseline_worker_caps = worker_caps;
                } else if frame > 2 {
                    assert_eq!(
                        dst.runs.capacity(),
                        baseline_dst_cap,
                        "fused shift={shift} dst.runs capacity grew on frame {frame}"
                    );
                    assert_eq!(
                        worker_caps, baseline_worker_caps,
                        "fused shift={shift} worker run capacities grew on frame {frame}"
                    );
                }
            }
        }
    }
}
