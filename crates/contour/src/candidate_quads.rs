use crate::run_outer_contours::{
    RunComponentGate, RunOuterContourScratch, is_all_foreground_image, trace_closed_components,
    trace_run_outer_contours,
};
use crate::{
    ContourApproximationMode, ContourFinder, ContourFinderArgs, ContourFinderConfig,
    ContourFinderRoiArgs, ContourOutputFilterConfig, ContourQuadExtractionConfig,
    ContourQuadExtractor, ContourTraceAlgorithm, Contours, DouglasPeuckerConfig,
    DouglasPeuckerEpsilonPolicy, EidosResult, PointI, QuadCandidate, QuadCandidates,
};
use core::time::Duration;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{CvInstrumentedOp, CvMetricsLevel, CvOperationMetrics, EidosError, MaskFrame};
use eidos_frame::FrameRoi;
use eidos_geometry::HalfOpenBoxU;
use eidos_mask::{
    CompactRunForegroundRoiArgs, CompactRunForegroundRoiFinder, CompactRunForegroundRoiScratch,
    CompactRunImage, CompactRunRoiTraceSelectArgs, CompactRunRoiTraceSelectConfig,
    CompactRunRoiTraceSelectScratch, CompactRunRoiTraceSelector,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct ContourCandidateQuadFinderConfig {
    /// Smallest bounding-box width of a candidate.
    #[param(default = 4, range(1, 4096))]
    pub min_width: u32,
    /// Smallest bounding-box height of a candidate.
    #[param(default = 4, range(1, 4096))]
    pub min_height: u32,
    /// Fewest contour points of a candidate.
    #[param(default = 4, range(4, 100000))]
    pub min_points: usize,
    /// Contour tracing.
    #[param(default = ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing)]
    pub contour_algorithm: ContourTraceAlgorithm,
    /// Douglas-Peucker tolerance as a fraction of the contour perimeter, in thousandths.
    #[param(default = 50, range(1, 500), name = "dp_fraction_x1000")]
    pub douglas_peucker_fraction_x1000: u32,
    /// Smallest Douglas-Peucker tolerance, in hundredths of a pixel.
    #[param(default = 100, range(0, 10000), name = "dp_min_x100")]
    pub douglas_peucker_min_x100: u32,
    #[param(skip = false)]
    pub preserve_contour_points: bool,
    /// Run route only: a foreground component that encloses no hole is
    /// traced only while its larger bounding-box side is below this many
    /// pixels; 0 traces every component, as the byte-mask route does. A
    /// marker's dark border encloses its bright cells, so larger holeless
    /// components are background texture: on a 36h11 test recording they are
    /// two thirds of the traced contours and none of the markers.
    #[param(default = 12, range(0, 65535))]
    pub solid_max_side: u32,
    /// Run route only: a foreground component whose larger bounding-box
    /// side is below this many pixels is not traced (0 or anything up to
    /// `min_width`/`min_height` changes nothing). Not a catalog parameter;
    /// the tracked detector sets it for its search level.
    #[param(skip = 0)]
    pub min_side: u32,
    /// Contours whose larger bounding-box side reaches this, and which
    /// Douglas-Peucker leaves with five to eight vertices, are tried again on
    /// the convex hull of those vertices
    /// (`ContourQuadExtractionConfig::hull_fallback_min_side`): markers whose
    /// outline touches clutter keep their quad; below 16 px only a contour
    /// enclosing at least 88% of its hull quad keeps it. 0 turns it off.
    #[param(default = 12, range(0, 65535))]
    pub dp_hull_fallback_min_side: u32,
}

impl Default for ContourCandidateQuadFinderConfig {
    fn default() -> Self {
        Self {
            min_width: 4,
            min_height: 4,
            min_points: 4,
            contour_algorithm: ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing,
            douglas_peucker_fraction_x1000: 50,
            douglas_peucker_min_x100: 100,
            preserve_contour_points: false,
            solid_max_side: 12,
            min_side: 0,
            dp_hull_fallback_min_side: 12,
        }
    }
}

pub struct ContourCandidateQuadFinder {
    contours: ContourFinder,
    extractor: ContourQuadExtractor,
    last_report: ContourCandidateQuadFinderReport,
    run_trace: RunTraceSetup,
    run_scratch: RunOuterContourScratch,
}

/// What the run-based path needs from the finder configuration.
#[derive(Clone, Copy, Debug)]
struct RunTraceSetup {
    supported: bool,
    chain_approx_simple: bool,
    gate: RunComponentGate,
}

/// Counts from [`ContourCandidateQuadFinder::apply_runs_quads_into`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContourCandidateQuadRunsReport {
    /// 8-connected foreground components in the runs.
    pub component_count: usize,
    /// Components whose bounding box passed the size gate and were traced.
    pub traced_component_count: usize,
    /// Contours traced from those components: one outer border each, plus
    /// the hole borders the byte-mask path also emits.
    pub contour_count: usize,
    /// Quad candidates appended.
    pub accepted_count: usize,
    /// Per-phase wall time in nanoseconds with the
    /// `run-quads-substage-timing` feature (or `stage-timing`), zero without
    /// it: union-find over the runs, component roots and bounds, painting the
    /// traced components, tracing their borders, Douglas-Peucker, the hull
    /// fallback, and the rest of quad extraction from the outer borders.
    pub substage_ns: RunQuadsSubstageNs,
}

/// Phase times of [`ContourCandidateQuadFinder::apply_runs_quads_into`], in
/// nanoseconds (see [`ContourCandidateQuadRunsReport::substage_ns`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RunQuadsSubstageNs {
    pub join: u64,
    pub bounds: u64,
    pub paint: u64,
    /// Border tracing, quad extraction excluded.
    pub trace: u64,
    /// Douglas-Peucker approximation of the outer borders.
    pub douglas_peucker: u64,
    /// Hull fallback of the borders whose approximation has 5 to 8 vertices.
    pub hull_fallback: u64,
    /// The rest of quad extraction: size gates, area and convexity checks,
    /// corner ordering and the push of the candidate.
    pub extract: u64,
}

impl RunQuadsSubstageNs {
    /// Union-find and component bounds (the run join, fused).
    pub fn join_bounds(&self) -> u64 {
        self.join.saturating_add(self.bounds)
    }

    pub fn total(&self) -> u64 {
        [
            self.join,
            self.bounds,
            self.paint,
            self.trace,
            self.douglas_peucker,
            self.hull_fallback,
            self.extract,
        ]
        .iter()
        .fold(0u64, |sum, ns| sum.saturating_add(*ns))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContourCandidateQuadTiming {
    pub quads_added: usize,
    pub contours: usize,
    pub borders_followed: u64,
    pub border_pixels_visited: u64,
    pub points_emitted: u64,
    pub contour_ns: u128,
    pub label_setup_ns: u128,
    pub raster_follow_ns: u128,
    pub extract_ns: u128,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContourCandidateQuadFinderReport {
    pub contour_count: usize,
    pub contour_point_count: usize,
    pub accepted_count: usize,
    pub rejected_count: usize,
    pub below_min_points_count: usize,
    pub below_min_bounds_count: usize,
    pub approximation_not_four_count: usize,
    pub non_convex_count: usize,
    pub degenerate_area_count: usize,
    pub contour_elapsed: Duration,
    pub contour_background_elapsed: Duration,
    pub contour_background_clear_elapsed: Duration,
    pub contour_background_scan_elapsed: Duration,
    pub contour_label_setup_elapsed: Duration,
    pub contour_raster_follow_elapsed: Duration,
    pub filter_elapsed: Duration,
}

pub struct ContourCandidateQuadFinderArgs<'a> {
    pub mask: &'a MaskFrame,
}

pub struct ContourCandidateQuadFinderRoiArgs<'a> {
    pub mask: &'a MaskFrame,
    pub roi: FrameRoi,
}

pub struct ContourCandidateQuadFinderCompactRunBandsRoiArgs<'a, I>
where
    I: IntoIterator<Item = (usize, &'a CompactRunImage)>,
{
    pub frame_width: usize,
    pub frame_height: usize,
    pub bands: I,
    pub roi: FrameRoi,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct CompactRunRoiQuadTraceConfig {
    pub crop_foreground: bool,
    pub trace_i16: bool,
}

#[derive(Debug)]
pub struct CompactRunRoiQuadTraceArgs<'a> {
    pub frame_width: usize,
    pub frame_height: usize,
    pub runs: &'a CompactRunImage,
    pub rois: &'a [HalfOpenBoxU],
    pub min_mask_pixels: usize,
}

#[derive(Debug)]
pub struct CompactRunIndexedRoiQuadTraceArgs<'a, I>
where
    I: IntoIterator<Item = usize>,
{
    pub frame_width: usize,
    pub frame_height: usize,
    pub runs: &'a CompactRunImage,
    pub rois: &'a [HalfOpenBoxU],
    pub roi_indices: I,
    pub min_mask_pixels: usize,
}

#[derive(Debug)]
pub struct CompactRunFrameBoundsQuadTraceArgs<'a> {
    pub frame_width: usize,
    pub frame_height: usize,
    pub runs: &'a CompactRunImage,
    pub min_mask_pixels: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompactRunRoiQuadTraceReport {
    pub input_rois: usize,
    pub selected_rois: usize,
    pub accepted_rois: usize,
    pub skipped_empty_rois: usize,
    pub foreground_pixels: usize,
    pub quads_added: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CompactRunRoiQuadTraceScratch {
    select: CompactRunRoiTraceSelectScratch,
    foreground_roi: CompactRunForegroundRoiScratch,
}

pub struct CompactRunRoiQuadTracer {
    config: CompactRunRoiQuadTraceConfig,
}

/// The settings of [`ContourCandidateQuadFinder::apply_runs_quads_into`]'s
/// route, for a backend that runs it elsewhere: the contour settings whose
/// byte-mask trace of the kept components gives the run tracer's contours,
/// the quad extraction, and the component gate.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RunQuadRoute {
    pub contours: ContourFinderConfig,
    pub quads: ContourQuadExtractionConfig,
    pub min_width: u32,
    pub min_height: u32,
    pub solid_max_side: u32,
    pub min_side: u32,
}

/// A [`ContourCandidateQuadFinder::apply_runs_quads_into`] pass over a run
/// image whose rows arrive top to bottom: the components joined so far and
/// the tracing scratch, owned apart from the finder's own so the finder can
/// run other calls between slices. Steady state makes no heap allocations.
#[derive(Clone, Debug, Default)]
pub struct RunQuadSlices {
    scratch: RunOuterContourScratch,
    /// Candidates of the components traced so far, each with the index of
    /// the run that emitted its contour (the whole-frame order).
    candidates: Vec<(u32, QuadCandidate)>,
}

impl RunQuadSlices {
    /// Rows of the current image joined so far.
    pub fn joined_rows(&self) -> usize {
        self.scratch.joined_rows()
    }

    /// Candidates of the components traced so far, before
    /// [`ContourCandidateQuadFinder::finish_runs_slices`] orders them.
    pub fn traced_candidates(&self) -> usize {
        self.candidates.len()
    }
}

impl ContourCandidateQuadFinder {
    pub fn new(config: ContourCandidateQuadFinderConfig) -> Self {
        Self::new_with_external_only(config, true)
    }

    pub fn new_with_external_only(
        config: ContourCandidateQuadFinderConfig,
        external_only: bool,
    ) -> Self {
        let approximation = contour_approximation_for_candidate_source(
            config.contour_algorithm,
            config.preserve_contour_points,
        );
        let run_trace = RunTraceSetup {
            supported: external_only
                && config.contour_algorithm == ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing,
            chain_approx_simple: approximation == ContourApproximationMode::ChainApproxSimple,
            gate: RunComponentGate {
                min_width: config.min_width,
                min_height: config.min_height,
                solid_max_side: config.solid_max_side,
                min_side: config.min_side,
            },
        };
        Self {
            contours: ContourFinder::new(ContourFinderConfig {
                external_only,
                algorithm: config.contour_algorithm,
                approximation: contour_approximation_for_candidate_source(
                    config.contour_algorithm,
                    config.preserve_contour_points,
                ),
                output_filter: Some(ContourOutputFilterConfig {
                    min_width: config.min_width,
                    min_height: config.min_height,
                    min_points: config.min_points,
                }),
                ..ContourFinderConfig::default()
            }),
            extractor: ContourQuadExtractor::new(ContourQuadExtractionConfig {
                min_width: config.min_width,
                min_height: config.min_height,
                min_points: config.min_points,
                hull_fallback_min_side: config.dp_hull_fallback_min_side,
                douglas_peucker: (config.douglas_peucker_fraction_x1000 > 0).then_some(
                    DouglasPeuckerConfig {
                        epsilon: 0.0,
                        closed: true,
                        epsilon_policy: DouglasPeuckerEpsilonPolicy::PerimeterFraction {
                            fraction: config.douglas_peucker_fraction_x1000 as f32 / 1000.0,
                            min: config.douglas_peucker_min_x100 as f32 / 100.0,
                        },
                    },
                ),
            }),
            last_report: ContourCandidateQuadFinderReport::default(),
            run_trace,
            run_scratch: RunOuterContourScratch::default(),
        }
    }

    /// Appends the quad candidates of the foreground in `runs` to `dst`.
    ///
    /// Returns the same candidates, in the same order, as
    /// [`ContourCandidateQuadFinder::apply`] on a byte mask whose nonzero
    /// pixels are exactly `runs`, without a mask or label map: runs are
    /// joined into 8-connected components by union-find, components whose
    /// bounding box is narrower than `min_width` or shorter than
    /// `min_height` are dropped before tracing (the extractor would reject
    /// their contours anyway), and the survivors are traced on a one-bit
    /// plane with the Suzuki-Abe scan of the mask path, including the hole
    /// borders that path emits.
    ///
    /// Needs the default `SuzukiAbeCcompBorderFollowing` algorithm with
    /// `external_only`. Scratch is kept in the finder, so steady state makes
    /// no heap allocations.
    ///
    /// With a non-zero `solid_max_side` (the default) components without a
    /// hole whose bounding box reaches that size are skipped too, so the
    /// candidates are a subset of the byte-mask path's; with 0 they are the
    /// same.
    pub fn apply_runs_quads_into(
        &mut self,
        runs: &CompactRunImage,
        dst: &mut Vec<QuadCandidate>,
    ) -> EidosResult<ContourCandidateQuadRunsReport> {
        let mut scratch = core::mem::take(&mut self.run_scratch);
        scratch.reset_join();
        let report = self.runs_quads_with(runs, &mut scratch, dst);
        self.run_scratch = scratch;
        report
    }

    /// The settings of [`Self::apply_runs_quads_into`]'s route, `None` when
    /// this finder cannot take it (not the external-only Suzuki-Abe CCOMP
    /// trace).
    #[doc(hidden)]
    pub fn run_quad_route(&self) -> Option<RunQuadRoute> {
        let gate = self.run_trace.gate;
        self.run_trace.supported.then_some(RunQuadRoute {
            contours: self.contours.config,
            quads: self.extractor.config(),
            min_width: gate.min_width,
            min_height: gate.min_height,
            solid_max_side: gate.solid_max_side,
            min_side: gate.min_side,
        })
    }

    /// Starts [`Self::apply_runs_quads_into`] over a run image whose rows
    /// arrive top to bottom: forgets whatever `slices` holds.
    pub fn begin_runs_slices(&mut self, slices: &mut RunQuadSlices) {
        slices.scratch.reset_join();
        slices.candidates.clear();
    }

    /// Joins the runs of rows `0..rows_done` of `runs` into components, from
    /// where the last call on `slices` stopped, and traces the components
    /// those rows close (no run on row `rows_done - 1`): their candidates
    /// are final. Those rows must be finished and unchanged since the
    /// earlier calls; later rows are not read.
    pub fn advance_runs_slices(
        &mut self,
        runs: &CompactRunImage,
        rows_done: usize,
        slices: &mut RunQuadSlices,
    ) -> EidosResult<()> {
        if !self.run_trace.supported {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "run-based candidate quads need external-only suzuki-ccomp contours",
            });
        }
        // The last row closes every component; `finish_runs_slices` traces
        // them, after the whole-image special cases.
        let rows_done = rows_done.min((runs.height() as usize).saturating_sub(1));
        let extractor = &mut self.extractor;
        let candidates = &mut slices.candidates;
        trace_closed_components(
            runs,
            rows_done,
            self.run_trace.gate,
            self.run_trace.chain_approx_simple,
            &mut slices.scratch,
            |key, contour, measurement, clock, phases| {
                if let Some(candidate) =
                    extractor.candidate_no_report_timed(contour, measurement, clock, phases)
                {
                    candidates.push((key, candidate));
                }
            },
        );
        Ok(())
    }

    /// Finishes a sliced pass on the complete `runs`: traces the components
    /// still open and appends every candidate in whole-frame order. They
    /// are the candidates [`Self::apply_runs_quads_into`] appends for the
    /// same runs, in the same order, however the rows arrived. Other calls
    /// on the finder between slices do not disturb `slices`.
    pub fn finish_runs_slices(
        &mut self,
        runs: &CompactRunImage,
        slices: &mut RunQuadSlices,
        dst: &mut Vec<QuadCandidate>,
    ) -> EidosResult<ContourCandidateQuadRunsReport> {
        if !self.run_trace.supported {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "run-based candidate quads need external-only suzuki-ccomp contours",
            });
        }
        if runs.runs().is_empty() || is_all_foreground_image(runs) {
            // The whole-frame call's special cases; an all-foreground image
            // has one component, closed only by its last row, so nothing
            // was traced before.
            slices.scratch.reset_join();
            slices.candidates.clear();
            return self.runs_quads_with(runs, &mut slices.scratch, dst);
        }
        let start_len = dst.len();
        let extractor = &mut self.extractor;
        let candidates = &mut slices.candidates;
        let trace = trace_closed_components(
            runs,
            runs.height() as usize,
            self.run_trace.gate,
            self.run_trace.chain_approx_simple,
            &mut slices.scratch,
            |key, contour, measurement, clock, phases| {
                if let Some(candidate) =
                    extractor.candidate_no_report_timed(contour, measurement, clock, phases)
                {
                    candidates.push((key, candidate));
                }
            },
        );
        // Run indices are unique, so the order is total.
        candidates.sort_unstable_by_key(|&(key, _)| key);
        dst.extend(candidates.drain(..).map(|(_, candidate)| candidate));
        slices.scratch.reset_join();
        Ok(ContourCandidateQuadRunsReport {
            component_count: trace.components,
            traced_component_count: trace.kept_components,
            contour_count: trace.contours,
            accepted_count: dst.len().saturating_sub(start_len),
            substage_ns: trace.substage_ns,
        })
    }

    fn runs_quads_with(
        &mut self,
        runs: &CompactRunImage,
        scratch: &mut RunOuterContourScratch,
        dst: &mut Vec<QuadCandidate>,
    ) -> EidosResult<ContourCandidateQuadRunsReport> {
        if !self.run_trace.supported {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "run-based candidate quads need external-only suzuki-ccomp contours",
            });
        }
        let start_len = dst.len();
        let extractor = &mut self.extractor;
        let trace = trace_run_outer_contours(
            runs,
            self.run_trace.gate,
            self.run_trace.chain_approx_simple,
            scratch,
            |contour, measurement, clock, phases| {
                if let Some(candidate) =
                    extractor.candidate_no_report_timed(contour, measurement, clock, phases)
                {
                    dst.push(candidate);
                }
            },
        );
        Ok(ContourCandidateQuadRunsReport {
            component_count: trace.components,
            traced_component_count: trace.kept_components,
            contour_count: trace.contours,
            accepted_count: dst.len().saturating_sub(start_len),
            substage_ns: trace.substage_ns,
        })
    }

    /// Heap bytes held by the run-based path's scratch.
    pub fn runs_scratch_capacity_bytes(&self) -> usize {
        self.run_scratch.capacity_bytes()
    }

    pub fn apply(
        &mut self,
        args: ContourCandidateQuadFinderArgs<'_>,
    ) -> EidosResult<(&QuadCandidates, ContourCandidateQuadFinderReport)> {
        let contour_start = eidos_core::time::Instant::now();
        self.contours
            .apply_mask(ContourFinderArgs { mask: args.mask })?;
        let contour_elapsed = contour_start.elapsed();
        let contour_stage_timings = contour_stage_timings(self.contours.metrics.metrics());
        apply_candidate_contours(
            &mut self.extractor,
            &mut self.last_report,
            &self.contours.contours,
            &self.contours.contour_measurements,
            contour_elapsed,
            contour_stage_timings,
        )
    }

    pub fn apply_roi(
        &mut self,
        args: ContourCandidateQuadFinderRoiArgs<'_>,
    ) -> EidosResult<(&QuadCandidates, ContourCandidateQuadFinderReport)> {
        let contour_start = eidos_core::time::Instant::now();
        self.contours
            .apply_roi_with_measurements(ContourFinderRoiArgs {
                mask: args.mask,
                roi: args.roi,
            })?;
        let contour_elapsed = contour_start.elapsed();
        let contour_stage_timings = contour_stage_timings(self.contours.metrics.metrics());
        apply_candidate_contours(
            &mut self.extractor,
            &mut self.last_report,
            &self.contours.contours,
            &self.contours.contour_measurements,
            contour_elapsed,
            contour_stage_timings,
        )
    }

    pub fn apply_roi_quads_only(
        &mut self,
        args: ContourCandidateQuadFinderRoiArgs<'_>,
    ) -> EidosResult<&QuadCandidates> {
        let (contours, measurements) =
            self.contours
                .apply_roi_with_measurements(ContourFinderRoiArgs {
                    mask: args.mask,
                    roi: args.roi,
                })?;
        self.extractor
            .apply_with_measurements_no_report(contours, measurements)
    }

    pub fn apply_roi_quads_into(
        &mut self,
        args: ContourCandidateQuadFinderRoiArgs<'_>,
        dst: &mut Vec<QuadCandidate>,
    ) -> EidosResult<usize> {
        let (contours, measurements) =
            self.contours
                .apply_roi_with_measurements(ContourFinderRoiArgs {
                    mask: args.mask,
                    roi: args.roi,
                })?;
        append_candidates_into(&mut self.extractor, contours, measurements, dst)
    }

    pub fn apply_contiguous_roi_quads_into_no_metrics(
        &mut self,
        rows_data: &[u8],
        stride: usize,
        width: usize,
        height: usize,
        roi_offset: PointI,
        dst: &mut Vec<QuadCandidate>,
    ) -> EidosResult<usize> {
        let (contours, measurements) = self.contours.apply_contiguous_rows_with_offset_no_metrics(
            rows_data, stride, width, height, roi_offset,
        )?;
        append_candidates_into(&mut self.extractor, contours, measurements, dst)
    }

    pub fn apply_contiguous_roi_quads_into_no_metrics_timed(
        &mut self,
        rows_data: &[u8],
        stride: usize,
        width: usize,
        height: usize,
        roi_offset: PointI,
        dst: &mut Vec<QuadCandidate>,
    ) -> EidosResult<ContourCandidateQuadTiming> {
        let contour_start = eidos_core::time::Instant::now();
        let contour_output = self
            .contours
            .apply_contiguous_rows_with_offset_metrics_output(
                rows_data, stride, width, height, roi_offset,
            )?;
        let contour_ns = contour_start.elapsed().as_nanos();
        let contour_stage_timings = contour_stage_timings(&contour_output.metrics);
        let contour_count = contour_output.contours.items.len();
        let extract_start = eidos_core::time::Instant::now();
        let quads_added = append_candidates_into(
            &mut self.extractor,
            contour_output.contours,
            contour_output.measurements,
            dst,
        )?;
        let extract_ns = extract_start.elapsed().as_nanos();
        Ok(ContourCandidateQuadTiming {
            quads_added,
            contours: contour_count,
            borders_followed: contour_output.metrics.counters.borders_followed,
            border_pixels_visited: contour_output.metrics.counters.border_pixels_visited,
            points_emitted: contour_output.metrics.counters.points_emitted,
            contour_ns,
            label_setup_ns: contour_stage_timings.label_setup_elapsed.as_nanos(),
            raster_follow_ns: contour_stage_timings.raster_follow_elapsed.as_nanos(),
            extract_ns,
        })
    }

    pub fn apply_compact_run_bands_roi_quads_into_no_metrics<'a, I>(
        &mut self,
        args: ContourCandidateQuadFinderCompactRunBandsRoiArgs<'a, I>,
        dst: &mut Vec<QuadCandidate>,
    ) -> EidosResult<usize>
    where
        I: Clone + IntoIterator<Item = (usize, &'a CompactRunImage)>,
    {
        let (contours, measurements) = self
            .contours
            .apply_compact_run_bands_roi_with_offset_no_metrics(
                args.frame_width,
                args.frame_height,
                args.bands,
                args.roi,
            )?;
        append_candidates_into(&mut self.extractor, contours, measurements, dst)
    }

    pub fn apply_compact_run_bands_roi_indexed_quads_into_no_metrics<'a, I>(
        &mut self,
        args: ContourCandidateQuadFinderCompactRunBandsRoiArgs<'a, I>,
        roi_index: usize,
        dst: &mut Vec<(usize, QuadCandidate)>,
    ) -> EidosResult<usize>
    where
        I: Clone + IntoIterator<Item = (usize, &'a CompactRunImage)>,
    {
        let (contours, measurements) = self
            .contours
            .apply_compact_run_bands_roi_with_offset_no_metrics(
                args.frame_width,
                args.frame_height,
                args.bands,
                args.roi,
            )?;
        append_indexed_candidates_into(&mut self.extractor, contours, measurements, roi_index, dst)
    }

    pub fn apply_compact_run_bands_roi_indexed_quads_i16_into_no_metrics<'a, I>(
        &mut self,
        args: ContourCandidateQuadFinderCompactRunBandsRoiArgs<'a, I>,
        roi_index: usize,
        dst: &mut Vec<(usize, QuadCandidate)>,
    ) -> EidosResult<usize>
    where
        I: IntoIterator<Item = (usize, &'a CompactRunImage)>,
    {
        let (contours, measurements) = self
            .contours
            .apply_compact_run_bands_roi_with_offset_i16_no_metrics(
                args.frame_width,
                args.frame_height,
                args.bands,
                args.roi,
            )?;
        append_indexed_candidates_into(&mut self.extractor, contours, measurements, roi_index, dst)
    }

    pub fn apply_compact_run_bands_roi_indexed_quads_into_no_metrics_timed<'a, I>(
        &mut self,
        args: ContourCandidateQuadFinderCompactRunBandsRoiArgs<'a, I>,
        roi_index: usize,
        dst: &mut Vec<(usize, QuadCandidate)>,
    ) -> EidosResult<ContourCandidateQuadTiming>
    where
        I: Clone + IntoIterator<Item = (usize, &'a CompactRunImage)>,
    {
        let contour_start = eidos_core::time::Instant::now();
        let (contour_count, points_emitted, extract_ns, quads_added) = {
            let (contours, measurements) = self
                .contours
                .apply_compact_run_bands_roi_with_offset_no_metrics(
                    args.frame_width,
                    args.frame_height,
                    args.bands,
                    args.roi,
                )?;
            let contour_count = contours.items.len();
            let points_emitted = contours
                .items
                .iter()
                .map(|contour| contour.points.len() as u64)
                .sum();
            let extract_start = eidos_core::time::Instant::now();
            let quads_added = append_indexed_candidates_into(
                &mut self.extractor,
                contours,
                measurements,
                roi_index,
                dst,
            )?;
            (
                contour_count,
                points_emitted,
                extract_start.elapsed().as_nanos(),
                quads_added,
            )
        };
        let contour_ns = contour_start
            .elapsed()
            .as_nanos()
            .saturating_sub(extract_ns);
        Ok(ContourCandidateQuadTiming {
            quads_added,
            contours: contour_count,
            borders_followed: self.contours.borders_followed(),
            border_pixels_visited: self.contours.border_pixels_visited(),
            points_emitted,
            contour_ns,
            label_setup_ns: 0,
            raster_follow_ns: 0,
            extract_ns,
        })
    }

    pub fn apply_compact_run_bands_roi_quads_i16_into_no_metrics<'a, I>(
        &mut self,
        args: ContourCandidateQuadFinderCompactRunBandsRoiArgs<'a, I>,
        dst: &mut Vec<QuadCandidate>,
    ) -> EidosResult<usize>
    where
        I: IntoIterator<Item = (usize, &'a CompactRunImage)>,
    {
        let (contours, measurements) = self
            .contours
            .apply_compact_run_bands_roi_with_offset_i16_no_metrics(
                args.frame_width,
                args.frame_height,
                args.bands,
                args.roi,
            )?;
        append_candidates_into(&mut self.extractor, contours, measurements, dst)
    }

    pub fn apply_roi_quads_into_with_report(
        &mut self,
        args: ContourCandidateQuadFinderRoiArgs<'_>,
        dst: &mut Vec<QuadCandidate>,
    ) -> EidosResult<(usize, ContourCandidateQuadFinderReport)> {
        let contour_start = eidos_core::time::Instant::now();
        self.contours
            .apply_roi_with_measurements(ContourFinderRoiArgs {
                mask: args.mask,
                roi: args.roi,
            })?;
        let contour_elapsed = contour_start.elapsed();
        let contour_stage_timings = contour_stage_timings(self.contours.metrics.metrics());
        let filter_start = eidos_core::time::Instant::now();
        let (candidates, extraction_report) = self.extractor.apply_with_measurements(
            &self.contours.contours,
            &self.contours.contour_measurements,
        )?;
        let start_len = dst.len();
        dst.extend(candidates.items.iter().copied());
        let filter_elapsed = filter_start.elapsed();
        self.last_report = report_from_extraction(
            extraction_report,
            contour_elapsed,
            contour_stage_timings,
            filter_elapsed,
        );
        Ok((dst.len().saturating_sub(start_len), self.last_report))
    }

    pub fn set_contour_metrics_level(&mut self, level: CvMetricsLevel) {
        self.contours.set_metrics_level(level);
    }
}

impl CompactRunRoiQuadTracer {
    pub fn new(config: CompactRunRoiQuadTraceConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CompactRunRoiQuadTraceConfig {
        self.config
    }

    pub fn trace_into(
        &self,
        finder: &mut ContourCandidateQuadFinder,
        args: CompactRunRoiQuadTraceArgs<'_>,
        scratch: &mut CompactRunRoiQuadTraceScratch,
        dst: &mut Vec<QuadCandidate>,
    ) -> EidosResult<CompactRunRoiQuadTraceReport> {
        let mut report = CompactRunRoiQuadTraceReport {
            input_rois: args.rois.len(),
            ..CompactRunRoiQuadTraceReport::default()
        };
        let selector = self.selector();
        for roi in args.rois.iter().copied() {
            let Some(frame_roi) = select_compact_run_trace_roi(
                &selector,
                &mut scratch.select,
                args.frame_width,
                args.frame_height,
                args.runs,
                roi,
                args.min_mask_pixels,
                &mut report,
            ) else {
                continue;
            };
            let before = dst.len();
            if self.config.trace_i16 {
                finder.apply_compact_run_bands_roi_quads_i16_into_no_metrics(
                    ContourCandidateQuadFinderCompactRunBandsRoiArgs {
                        frame_width: args.frame_width,
                        frame_height: args.frame_height,
                        bands: core::iter::once((0usize, args.runs)),
                        roi: frame_roi,
                    },
                    dst,
                )?;
            } else {
                finder.apply_compact_run_bands_roi_quads_into_no_metrics(
                    ContourCandidateQuadFinderCompactRunBandsRoiArgs {
                        frame_width: args.frame_width,
                        frame_height: args.frame_height,
                        bands: core::iter::once((0usize, args.runs)),
                        roi: frame_roi,
                    },
                    dst,
                )?;
            }
            report.quads_added = report
                .quads_added
                .saturating_add(dst.len().saturating_sub(before));
        }
        Ok(report)
    }

    pub fn trace_indexed_into<I>(
        &self,
        finder: &mut ContourCandidateQuadFinder,
        args: CompactRunIndexedRoiQuadTraceArgs<'_, I>,
        scratch: &mut CompactRunRoiQuadTraceScratch,
        dst: &mut Vec<(usize, QuadCandidate)>,
    ) -> EidosResult<CompactRunRoiQuadTraceReport>
    where
        I: IntoIterator<Item = usize>,
    {
        let mut report = CompactRunRoiQuadTraceReport::default();
        let selector = self.selector();
        for roi_index in args.roi_indices {
            report.input_rois = report.input_rois.saturating_add(1);
            let Some(roi) = args.rois.get(roi_index).copied() else {
                continue;
            };
            let Some(frame_roi) = select_compact_run_trace_roi(
                &selector,
                &mut scratch.select,
                args.frame_width,
                args.frame_height,
                args.runs,
                roi,
                args.min_mask_pixels,
                &mut report,
            ) else {
                continue;
            };
            let before = dst.len();
            if self.config.trace_i16 {
                finder.apply_compact_run_bands_roi_indexed_quads_i16_into_no_metrics(
                    ContourCandidateQuadFinderCompactRunBandsRoiArgs {
                        frame_width: args.frame_width,
                        frame_height: args.frame_height,
                        bands: core::iter::once((0usize, args.runs)),
                        roi: frame_roi,
                    },
                    roi_index,
                    dst,
                )?;
            } else {
                finder.apply_compact_run_bands_roi_indexed_quads_into_no_metrics(
                    ContourCandidateQuadFinderCompactRunBandsRoiArgs {
                        frame_width: args.frame_width,
                        frame_height: args.frame_height,
                        bands: core::iter::once((0usize, args.runs)),
                        roi: frame_roi,
                    },
                    roi_index,
                    dst,
                )?;
            }
            report.quads_added = report
                .quads_added
                .saturating_add(dst.len().saturating_sub(before));
        }
        Ok(report)
    }

    pub fn trace_frame_bounds_into(
        &self,
        finder: &mut ContourCandidateQuadFinder,
        args: CompactRunFrameBoundsQuadTraceArgs<'_>,
        scratch: &mut CompactRunRoiQuadTraceScratch,
        dst: &mut Vec<QuadCandidate>,
    ) -> EidosResult<CompactRunRoiQuadTraceReport> {
        let Some(roi) = CompactRunForegroundRoiFinder::default()
            .find(
                CompactRunForegroundRoiArgs {
                    runs: args.runs,
                    frame_width: args.frame_width,
                    frame_height: args.frame_height,
                },
                &mut scratch.foreground_roi,
            )
            .bounds
        else {
            return Ok(CompactRunRoiQuadTraceReport::default());
        };
        self.trace_into(
            finder,
            CompactRunRoiQuadTraceArgs {
                frame_width: args.frame_width,
                frame_height: args.frame_height,
                runs: args.runs,
                rois: core::slice::from_ref(&roi),
                min_mask_pixels: args.min_mask_pixels,
            },
            scratch,
            dst,
        )
    }

    fn selector(&self) -> CompactRunRoiTraceSelector {
        CompactRunRoiTraceSelector::new(CompactRunRoiTraceSelectConfig {
            crop_foreground: self.config.crop_foreground,
        })
    }
}

impl Default for CompactRunRoiQuadTracer {
    fn default() -> Self {
        Self::new(CompactRunRoiQuadTraceConfig::default())
    }
}

#[allow(clippy::too_many_arguments)]
fn select_compact_run_trace_roi(
    selector: &CompactRunRoiTraceSelector,
    scratch: &mut CompactRunRoiTraceSelectScratch,
    frame_width: usize,
    frame_height: usize,
    runs: &CompactRunImage,
    roi: HalfOpenBoxU,
    min_mask_pixels: usize,
    report: &mut CompactRunRoiQuadTraceReport,
) -> Option<FrameRoi> {
    let selection = selector.select(
        CompactRunRoiTraceSelectArgs {
            runs,
            frame_width,
            frame_height,
            roi,
            min_pixels: min_mask_pixels,
        },
        scratch,
    );
    report.foreground_pixels = report.foreground_pixels.saturating_add(selection.pixels);
    if !selection.accepted {
        return None;
    }
    report.accepted_rois = report.accepted_rois.saturating_add(1);
    let trace_roi = selection.roi?;
    let x0 = trace_roi.x0.min(frame_width);
    let x1 = trace_roi.x1.min(frame_width);
    let y0 = trace_roi.y0.min(frame_height);
    let y1 = trace_roi.y1.min(frame_height);
    let roi_width = x1.saturating_sub(x0);
    let roi_height = y1.saturating_sub(y0);
    if roi_width == 0 || roi_height == 0 {
        report.skipped_empty_rois = report.skipped_empty_rois.saturating_add(1);
        return None;
    }
    report.selected_rois = report.selected_rois.saturating_add(1);
    Some(FrameRoi {
        x: x0 as u32,
        y: y0 as u32,
        width: roi_width as u32,
        height: roi_height as u32,
    })
}

fn append_candidates_into(
    extractor: &mut ContourQuadExtractor,
    contours: &Contours,
    measurements: &crate::ContourMeasurements,
    dst: &mut Vec<QuadCandidate>,
) -> EidosResult<usize> {
    let start_len = dst.len();
    dst.reserve(contours.items.len());
    extractor.for_each_with_measurements_no_report(contours, measurements, |candidate| {
        dst.push(candidate);
    })?;
    Ok(dst.len().saturating_sub(start_len))
}

fn append_indexed_candidates_into(
    extractor: &mut ContourQuadExtractor,
    contours: &Contours,
    measurements: &crate::ContourMeasurements,
    roi_index: usize,
    dst: &mut Vec<(usize, QuadCandidate)>,
) -> EidosResult<usize> {
    let start_len = dst.len();
    dst.reserve(contours.items.len());
    extractor.for_each_with_measurements_no_report(contours, measurements, |candidate| {
        dst.push((roi_index, candidate));
    })?;
    Ok(dst.len().saturating_sub(start_len))
}

fn contour_approximation_for_candidate_source(
    _algorithm: ContourTraceAlgorithm,
    preserve_contour_points: bool,
) -> ContourApproximationMode {
    if preserve_contour_points {
        return ContourApproximationMode::None;
    }
    ContourApproximationMode::ChainApproxSimple
}

fn apply_candidate_contours<'a>(
    extractor: &'a mut ContourQuadExtractor,
    last_report: &mut ContourCandidateQuadFinderReport,
    contours: &Contours,
    measurements: &crate::ContourMeasurements,
    contour_elapsed: Duration,
    contour_stage_timings: ContourStageTimings,
) -> EidosResult<(&'a QuadCandidates, ContourCandidateQuadFinderReport)> {
    let filter_start = eidos_core::time::Instant::now();
    let (candidates, extraction_report) =
        extractor.apply_with_measurements(contours, measurements)?;
    *last_report = report_from_extraction(
        extraction_report,
        contour_elapsed,
        contour_stage_timings,
        filter_start.elapsed(),
    );
    Ok((candidates, *last_report))
}

fn report_from_extraction(
    extraction_report: crate::ContourQuadExtractionReport,
    contour_elapsed: Duration,
    contour_stage_timings: ContourStageTimings,
    filter_elapsed: Duration,
) -> ContourCandidateQuadFinderReport {
    ContourCandidateQuadFinderReport {
        contour_count: extraction_report.contour_count,
        contour_point_count: extraction_report.contour_point_count,
        accepted_count: extraction_report.accepted_count,
        rejected_count: extraction_report.rejected_count,
        below_min_points_count: extraction_report.below_min_points_count,
        below_min_bounds_count: extraction_report.below_min_bounds_count,
        approximation_not_four_count: extraction_report.approximation_not_four_count,
        non_convex_count: extraction_report.non_convex_count,
        degenerate_area_count: extraction_report.degenerate_area_count,
        contour_elapsed,
        contour_background_elapsed: contour_stage_timings.background_elapsed,
        contour_background_clear_elapsed: contour_stage_timings.background_clear_elapsed,
        contour_background_scan_elapsed: contour_stage_timings.background_scan_elapsed,
        contour_label_setup_elapsed: contour_stage_timings.label_setup_elapsed,
        contour_raster_follow_elapsed: contour_stage_timings.raster_follow_elapsed,
        filter_elapsed,
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct ContourStageTimings {
    background_elapsed: Duration,
    background_clear_elapsed: Duration,
    background_scan_elapsed: Duration,
    label_setup_elapsed: Duration,
    raster_follow_elapsed: Duration,
}

fn contour_stage_timings(metrics: &CvOperationMetrics) -> ContourStageTimings {
    let mut timings = ContourStageTimings::default();
    for timing in &metrics.stage_timings {
        let elapsed = Duration::from_nanos(timing.elapsed_ns.min(u64::MAX as u128) as u64);
        match timing.stage_id {
            1 => timings.background_elapsed = timings.background_elapsed.saturating_add(elapsed),
            2 => timings.label_setup_elapsed = timings.label_setup_elapsed.saturating_add(elapsed),
            3 => {
                timings.raster_follow_elapsed =
                    timings.raster_follow_elapsed.saturating_add(elapsed);
            }
            4 => {
                timings.background_clear_elapsed =
                    timings.background_clear_elapsed.saturating_add(elapsed);
            }
            5 => {
                timings.background_scan_elapsed =
                    timings.background_scan_elapsed.saturating_add(elapsed);
            }
            _ => {}
        }
    }
    timings
}
