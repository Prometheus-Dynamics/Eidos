use crate::{ArucoQuad, ArucoQuads, EidosResult, PointI};
use eidos_contour::{
    CompactRunFrameBoundsQuadTraceArgs, CompactRunIndexedRoiQuadTraceArgs,
    CompactRunRoiQuadTraceArgs, CompactRunRoiQuadTraceConfig, CompactRunRoiQuadTraceScratch,
    CompactRunRoiQuadTracer, ContourCandidateQuadFinder, ContourCandidateQuadFinderArgs,
    ContourCandidateQuadFinderCompactRunBandsRoiArgs, ContourCandidateQuadFinderConfig,
    ContourCandidateQuadFinderReport, ContourCandidateQuadFinderRoiArgs,
    ContourCandidateQuadRunsReport, ContourCandidateQuadTiming, PointF, QuadCandidate,
    RunQuadSlices,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{CvMetricsLevel, MaskFrame};
use eidos_frame::FrameRoi;
use eidos_geometry::HalfOpenBoxU;
use eidos_mask::CompactRunImage;
pub type CandidateQuadFinderConfig = ContourCandidateQuadFinderConfig;
pub type CandidateQuadTiming = ContourCandidateQuadTiming;
pub type CandidateQuadFinderReport = ContourCandidateQuadFinderReport;
pub type CandidateQuadRunsReport = ContourCandidateQuadRunsReport;

pub struct CandidateQuadFinder {
    inner: ContourCandidateQuadFinder,
    quads: ArucoQuads,
    candidate_buffer: Vec<QuadCandidate>,
    indexed_candidate_buffer: Vec<(usize, QuadCandidate)>,
    compact_run_roi_quad_trace: CompactRunRoiQuadTraceScratch,
}

pub struct CandidateQuadFinderArgs<'a> {
    pub mask: &'a MaskFrame,
}

pub struct CandidateQuadFinderRoiArgs<'a> {
    pub mask: &'a MaskFrame,
    pub roi: FrameRoi,
}

pub struct CandidateQuadFinderCompactRunBandsRoiArgs<'a, I>
where
    I: IntoIterator<Item = (usize, &'a CompactRunImage)>,
{
    pub frame_width: usize,
    pub frame_height: usize,
    pub bands: I,
    pub roi: FrameRoi,
}

impl CandidateQuadFinder {
    pub fn new(config: CandidateQuadFinderConfig) -> Self {
        Self::new_with_external_only(config, true)
    }

    pub fn new_with_external_only(config: CandidateQuadFinderConfig, external_only: bool) -> Self {
        Self {
            inner: ContourCandidateQuadFinder::new_with_external_only(config, external_only),
            quads: ArucoQuads::default(),
            candidate_buffer: Vec::new(),
            indexed_candidate_buffer: Vec::new(),
            compact_run_roi_quad_trace: CompactRunRoiQuadTraceScratch::default(),
        }
    }

    pub fn apply(
        &mut self,
        args: CandidateQuadFinderArgs<'_>,
    ) -> EidosResult<(&ArucoQuads, CandidateQuadFinderReport)> {
        let (candidates, report) = self
            .inner
            .apply(ContourCandidateQuadFinderArgs { mask: args.mask })?;
        map_candidates_to_quads(candidates.items.as_slice(), &mut self.quads);
        Ok((&self.quads, report))
    }

    /// Replaces `dst` with the candidate quads of the foreground runs
    /// `runs`, as produced by [`crate::ArucoMaskPrep::apply_runs_into`].
    ///
    /// No mask or label map is built. Components whose bounding box is
    /// below the configured `min_width`/`min_height` are dropped before
    /// tracing, and with a non-zero `solid_max_side` (the default, 12) so
    /// are components without a hole whose bounding box reaches that size.
    /// Components at least `dp_hull_fallback_min_side` across are judged
    /// from their runs first (run proposals,
    /// `eidos_contour::ContourCandidateQuadFinder::apply_runs_quads_into`):
    /// the quads then cover the ones [`CandidateQuadFinder::apply`] returns
    /// for a byte mask holding the same foreground (each has a quad of the
    /// same outline here, to within the sum of the two routes'
    /// simplification tolerances) and may
    /// add more. With `dp_hull_fallback_min_side` 0 and `solid_max_side` 0
    /// they are exactly the byte-mask quads, in the same order; with a
    /// non-zero `solid_max_side` a subset of them, in order. Needs
    /// the default external-only Suzuki-Abe contour algorithm. Scratch lives
    /// in the finder and `dst` is reused, so steady state makes no heap
    /// allocations.
    pub fn apply_runs_into(
        &mut self,
        runs: &CompactRunImage,
        dst: &mut ArucoQuads,
    ) -> EidosResult<CandidateQuadRunsReport> {
        self.candidate_buffer.clear();
        let report = self
            .inner
            .apply_runs_quads_into(runs, &mut self.candidate_buffer)?;
        dst.items.clear();
        append_candidates_to_quads(self.candidate_buffer.as_slice(), dst)?;
        Ok(report)
    }

    /// Parallel [`Self::apply_runs_into`]: dispatches run-proposal
    /// classification and Suzuki-Abe contour tracing + Douglas-Peucker quad
    /// extraction across `exec`, producing bit-identical quads in serial order.
    pub fn apply_runs_into_with_executor(
        &mut self,
        runs: &CompactRunImage,
        dst: &mut ArucoQuads,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<CandidateQuadRunsReport> {
        if exec.worker_count() <= 1 {
            return self.apply_runs_into(runs, dst);
        }
        self.candidate_buffer.clear();
        let report = self.inner.apply_runs_quads_into_with_executor(
            runs,
            &mut self.candidate_buffer,
            exec,
        )?;
        dst.items.clear();
        append_candidates_to_quads(self.candidate_buffer.as_slice(), dst)?;
        Ok(report)
    }

    /// Parallel [`Self::apply_runs_into`] with optional pre-walk component
    /// pruning (`skip_boxes` for already-tracked tags + `max_kept` clutter cap).
    pub fn apply_runs_filtered_into_with_executor(
        &mut self,
        runs: &CompactRunImage,
        filter: eidos_contour::RunComponentFilter<'_>,
        dst: &mut ArucoQuads,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<CandidateQuadRunsReport> {
        self.candidate_buffer.clear();
        let report = self.inner.apply_runs_quads_filtered_into_with_executor(
            runs,
            filter,
            &mut self.candidate_buffer,
            exec,
        )?;
        dst.items.clear();
        append_candidates_to_quads(self.candidate_buffer.as_slice(), dst)?;
        Ok(report)
    }

    /// The settings of [`CandidateQuadFinder::apply_runs_into`]'s run route
    /// (a GPU route's), `None` where it refuses the run route.
    #[doc(hidden)]
    pub fn run_quad_route(&self) -> Option<eidos_contour::RunQuadRoute> {
        self.inner.run_quad_route()
    }

    /// Starts [`CandidateQuadFinder::apply_runs_into`] over a run image
    /// whose rows arrive top to bottom ([`crate::ArucoMaskPrep::advance_runs_slices`]).
    pub fn begin_runs_slices(&mut self, slices: &mut RunQuadSlices) {
        self.inner.begin_runs_slices(slices);
    }

    /// Joins rows `0..rows_done` of `runs` into components, from where the
    /// last call on `slices` stopped, and traces the components they close.
    /// Those rows must be finished; later rows are not read.
    pub fn advance_runs_slices(
        &mut self,
        runs: &CompactRunImage,
        rows_done: usize,
        slices: &mut RunQuadSlices,
    ) -> EidosResult<()> {
        self.inner.advance_runs_slices(runs, rows_done, slices)
    }

    /// Finishes a sliced pass on the complete `runs`: replaces `dst` with the
    /// quads [`CandidateQuadFinder::apply_runs_into`] returns for the same
    /// runs, in the same order. Other calls on the finder between slices do
    /// not disturb `slices`.
    pub fn finish_runs_slices(
        &mut self,
        runs: &CompactRunImage,
        slices: &mut RunQuadSlices,
        dst: &mut ArucoQuads,
    ) -> EidosResult<CandidateQuadRunsReport> {
        self.candidate_buffer.clear();
        let report = self
            .inner
            .finish_runs_slices(runs, slices, &mut self.candidate_buffer)?;
        dst.items.clear();
        append_candidates_to_quads(self.candidate_buffer.as_slice(), dst)?;
        Ok(report)
    }

    pub fn apply_roi(
        &mut self,
        args: CandidateQuadFinderRoiArgs<'_>,
    ) -> EidosResult<(&ArucoQuads, CandidateQuadFinderReport)> {
        let (candidates, report) = self.inner.apply_roi(ContourCandidateQuadFinderRoiArgs {
            mask: args.mask,
            roi: args.roi,
        })?;
        map_candidates_to_quads(candidates.items.as_slice(), &mut self.quads);
        Ok((&self.quads, report))
    }

    pub fn apply_roi_quads_only(
        &mut self,
        args: CandidateQuadFinderRoiArgs<'_>,
    ) -> EidosResult<&ArucoQuads> {
        let candidates = self
            .inner
            .apply_roi_quads_only(ContourCandidateQuadFinderRoiArgs {
                mask: args.mask,
                roi: args.roi,
            })?;
        map_candidates_to_quads(candidates.items.as_slice(), &mut self.quads);
        Ok(&self.quads)
    }

    pub fn apply_roi_quads_into(
        &mut self,
        args: CandidateQuadFinderRoiArgs<'_>,
        dst: &mut ArucoQuads,
    ) -> EidosResult<usize> {
        self.candidate_buffer.clear();
        self.inner.apply_roi_quads_into(
            ContourCandidateQuadFinderRoiArgs {
                mask: args.mask,
                roi: args.roi,
            },
            &mut self.candidate_buffer,
        )?;
        append_candidates_to_quads(self.candidate_buffer.as_slice(), dst)
    }

    pub fn apply_contiguous_roi_quads_into(
        &mut self,
        rows_data: &[u8],
        stride: usize,
        width: usize,
        height: usize,
        roi_offset: PointI,
        dst: &mut ArucoQuads,
    ) -> EidosResult<usize> {
        self.apply_contiguous_roi_quads_into_no_metrics(
            rows_data, stride, width, height, roi_offset, dst,
        )
    }

    pub fn apply_contiguous_roi_quads_into_no_metrics(
        &mut self,
        rows_data: &[u8],
        stride: usize,
        width: usize,
        height: usize,
        roi_offset: PointI,
        dst: &mut ArucoQuads,
    ) -> EidosResult<usize> {
        self.candidate_buffer.clear();
        self.inner.apply_contiguous_roi_quads_into_no_metrics(
            rows_data,
            stride,
            width,
            height,
            roi_offset,
            &mut self.candidate_buffer,
        )?;
        append_candidates_to_quads(self.candidate_buffer.as_slice(), dst)
    }

    pub fn apply_contiguous_roi_quads_into_no_metrics_timed(
        &mut self,
        rows_data: &[u8],
        stride: usize,
        width: usize,
        height: usize,
        roi_offset: PointI,
        dst: &mut ArucoQuads,
    ) -> EidosResult<CandidateQuadTiming> {
        self.candidate_buffer.clear();
        let timing = self
            .inner
            .apply_contiguous_roi_quads_into_no_metrics_timed(
                rows_data,
                stride,
                width,
                height,
                roi_offset,
                &mut self.candidate_buffer,
            )?;
        append_candidates_to_quads(self.candidate_buffer.as_slice(), dst)?;
        Ok(timing)
    }

    pub fn apply_compact_run_bands_roi_quads_into_no_metrics<'a, I>(
        &mut self,
        args: CandidateQuadFinderCompactRunBandsRoiArgs<'a, I>,
        dst: &mut ArucoQuads,
    ) -> EidosResult<usize>
    where
        I: Clone + IntoIterator<Item = (usize, &'a CompactRunImage)>,
    {
        self.candidate_buffer.clear();
        self.inner
            .apply_compact_run_bands_roi_quads_into_no_metrics(
                ContourCandidateQuadFinderCompactRunBandsRoiArgs {
                    frame_width: args.frame_width,
                    frame_height: args.frame_height,
                    bands: args.bands,
                    roi: args.roi,
                },
                &mut self.candidate_buffer,
            )?;
        append_candidates_to_quads(self.candidate_buffer.as_slice(), dst)
    }

    pub fn apply_compact_run_bands_roi_indexed_quads_into_no_metrics<'a, I>(
        &mut self,
        args: CandidateQuadFinderCompactRunBandsRoiArgs<'a, I>,
        roi_index: usize,
        dst: &mut Vec<(usize, ArucoQuad)>,
    ) -> EidosResult<usize>
    where
        I: Clone + IntoIterator<Item = (usize, &'a CompactRunImage)>,
    {
        self.indexed_candidate_buffer.clear();
        self.inner
            .apply_compact_run_bands_roi_indexed_quads_into_no_metrics(
                ContourCandidateQuadFinderCompactRunBandsRoiArgs {
                    frame_width: args.frame_width,
                    frame_height: args.frame_height,
                    bands: args.bands,
                    roi: args.roi,
                },
                roi_index,
                &mut self.indexed_candidate_buffer,
            )?;
        append_indexed_candidates_to_quads(self.indexed_candidate_buffer.as_slice(), dst)
    }

    pub fn apply_compact_run_bands_roi_indexed_quads_i16_into_no_metrics<'a, I>(
        &mut self,
        args: CandidateQuadFinderCompactRunBandsRoiArgs<'a, I>,
        roi_index: usize,
        dst: &mut Vec<(usize, ArucoQuad)>,
    ) -> EidosResult<usize>
    where
        I: IntoIterator<Item = (usize, &'a CompactRunImage)>,
    {
        self.indexed_candidate_buffer.clear();
        self.inner
            .apply_compact_run_bands_roi_indexed_quads_i16_into_no_metrics(
                ContourCandidateQuadFinderCompactRunBandsRoiArgs {
                    frame_width: args.frame_width,
                    frame_height: args.frame_height,
                    bands: args.bands,
                    roi: args.roi,
                },
                roi_index,
                &mut self.indexed_candidate_buffer,
            )?;
        append_indexed_candidates_to_quads(self.indexed_candidate_buffer.as_slice(), dst)
    }

    pub fn apply_compact_run_bands_roi_indexed_quads_into_no_metrics_timed<'a, I>(
        &mut self,
        args: CandidateQuadFinderCompactRunBandsRoiArgs<'a, I>,
        roi_index: usize,
        dst: &mut Vec<(usize, ArucoQuad)>,
    ) -> EidosResult<CandidateQuadTiming>
    where
        I: Clone + IntoIterator<Item = (usize, &'a CompactRunImage)>,
    {
        self.indexed_candidate_buffer.clear();
        let timing = self
            .inner
            .apply_compact_run_bands_roi_indexed_quads_into_no_metrics_timed(
                ContourCandidateQuadFinderCompactRunBandsRoiArgs {
                    frame_width: args.frame_width,
                    frame_height: args.frame_height,
                    bands: args.bands,
                    roi: args.roi,
                },
                roi_index,
                &mut self.indexed_candidate_buffer,
            )?;
        append_indexed_candidates_to_quads(self.indexed_candidate_buffer.as_slice(), dst)?;
        Ok(timing)
    }

    pub fn apply_compact_run_bands_roi_quads_i16_into_no_metrics<'a, I>(
        &mut self,
        args: CandidateQuadFinderCompactRunBandsRoiArgs<'a, I>,
        dst: &mut ArucoQuads,
    ) -> EidosResult<usize>
    where
        I: IntoIterator<Item = (usize, &'a CompactRunImage)>,
    {
        self.candidate_buffer.clear();
        self.inner
            .apply_compact_run_bands_roi_quads_i16_into_no_metrics(
                ContourCandidateQuadFinderCompactRunBandsRoiArgs {
                    frame_width: args.frame_width,
                    frame_height: args.frame_height,
                    bands: args.bands,
                    roi: args.roi,
                },
                &mut self.candidate_buffer,
            )?;
        append_candidates_to_quads(self.candidate_buffer.as_slice(), dst)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn apply_compact_run_rois_quads_into_no_metrics(
        &mut self,
        frame_width: usize,
        frame_height: usize,
        runs: &CompactRunImage,
        rois: &[HalfOpenBoxU],
        min_mask_pixels: usize,
        crop_foreground: bool,
        trace_i16: bool,
        dst: &mut ArucoQuads,
    ) -> EidosResult<usize> {
        self.candidate_buffer.clear();
        let report = CompactRunRoiQuadTracer::new(CompactRunRoiQuadTraceConfig {
            crop_foreground,
            trace_i16,
        })
        .trace_into(
            &mut self.inner,
            CompactRunRoiQuadTraceArgs {
                frame_width,
                frame_height,
                runs,
                rois,
                min_mask_pixels,
            },
            &mut self.compact_run_roi_quad_trace,
            &mut self.candidate_buffer,
        )?;
        let added = append_candidates_to_quads(self.candidate_buffer.as_slice(), dst)?;
        debug_assert_eq!(added, report.quads_added);
        Ok(added)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn apply_compact_run_indexed_rois_quads_into_no_metrics<I>(
        &mut self,
        frame_width: usize,
        frame_height: usize,
        runs: &CompactRunImage,
        rois: &[HalfOpenBoxU],
        roi_indices: I,
        min_mask_pixels: usize,
        crop_foreground: bool,
        trace_i16: bool,
        dst: &mut Vec<(usize, ArucoQuad)>,
    ) -> EidosResult<usize>
    where
        I: IntoIterator<Item = usize>,
    {
        self.indexed_candidate_buffer.clear();
        let report = CompactRunRoiQuadTracer::new(CompactRunRoiQuadTraceConfig {
            crop_foreground,
            trace_i16,
        })
        .trace_indexed_into(
            &mut self.inner,
            CompactRunIndexedRoiQuadTraceArgs {
                frame_width,
                frame_height,
                runs,
                rois,
                roi_indices,
                min_mask_pixels,
            },
            &mut self.compact_run_roi_quad_trace,
            &mut self.indexed_candidate_buffer,
        )?;
        let added =
            append_indexed_candidates_to_quads(self.indexed_candidate_buffer.as_slice(), dst)?;
        debug_assert_eq!(added, report.quads_added);
        Ok(added)
    }

    pub fn apply_compact_run_frame_bounds_quads_into_no_metrics(
        &mut self,
        frame_width: usize,
        frame_height: usize,
        runs: &CompactRunImage,
        min_mask_pixels: usize,
        crop_foreground: bool,
        trace_i16: bool,
        dst: &mut ArucoQuads,
    ) -> EidosResult<usize> {
        self.candidate_buffer.clear();
        let report = CompactRunRoiQuadTracer::new(CompactRunRoiQuadTraceConfig {
            crop_foreground,
            trace_i16,
        })
        .trace_frame_bounds_into(
            &mut self.inner,
            CompactRunFrameBoundsQuadTraceArgs {
                frame_width,
                frame_height,
                runs,
                min_mask_pixels,
            },
            &mut self.compact_run_roi_quad_trace,
            &mut self.candidate_buffer,
        )?;
        let added = append_candidates_to_quads(self.candidate_buffer.as_slice(), dst)?;
        debug_assert_eq!(added, report.quads_added);
        Ok(added)
    }

    pub fn apply_roi_quads_into_with_report(
        &mut self,
        args: CandidateQuadFinderRoiArgs<'_>,
        dst: &mut ArucoQuads,
    ) -> EidosResult<(usize, CandidateQuadFinderReport)> {
        self.candidate_buffer.clear();
        let (_, report) = self.inner.apply_roi_quads_into_with_report(
            ContourCandidateQuadFinderRoiArgs {
                mask: args.mask,
                roi: args.roi,
            },
            &mut self.candidate_buffer,
        )?;
        let added = append_candidates_to_quads(self.candidate_buffer.as_slice(), dst)?;
        Ok((added, report))
    }

    /// Heap bytes the run path holds across calls: the contour finder's run
    /// scratch and the candidate buffer. No allocation.
    pub fn runs_scratch_capacity_bytes(&self) -> usize {
        self.inner.runs_scratch_capacity_bytes()
            + self.candidate_buffer.capacity() * core::mem::size_of::<QuadCandidate>()
    }

    pub fn set_contour_metrics_level(&mut self, level: CvMetricsLevel) {
        self.inner.set_contour_metrics_level(level);
    }
}

fn map_candidates_to_quads(candidates: &[QuadCandidate], dst: &mut ArucoQuads) {
    dst.items.clear();
    let _ = append_candidates_to_quads(candidates, dst);
}

fn append_candidates_to_quads(
    candidates: &[QuadCandidate],
    dst: &mut ArucoQuads,
) -> EidosResult<usize> {
    let start_len = dst.items.len();
    dst.items.reserve(candidates.len());
    dst.items.extend(
        candidates
            .iter()
            .map(|candidate| aruco_quad_from_points(candidate.quad.corners)),
    );
    Ok(dst.items.len().saturating_sub(start_len))
}

fn append_indexed_candidates_to_quads(
    candidates: &[(usize, QuadCandidate)],
    dst: &mut Vec<(usize, ArucoQuad)>,
) -> EidosResult<usize> {
    let start_len = dst.len();
    dst.reserve(candidates.len());
    dst.extend(candidates.iter().map(|(roi_index, candidate)| {
        (*roi_index, aruco_quad_from_points(candidate.quad.corners))
    }));
    Ok(dst.len().saturating_sub(start_len))
}

fn aruco_quad_from_points(points: [PointF; 4]) -> ArucoQuad {
    ArucoQuad {
        corners: points.map(|point| PointI {
            x: point.x.round() as i32,
            y: point.y.round() as i32,
        }),
    }
}
