use crate::run_outer_contours::{
    ComponentSink, Decision, PhaseClock, RunComponent, RunComponentGate, RunOuterContourScratch,
    is_all_foreground_image, trace_closed_components_with, trace_run_outer_contours_with,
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

/// The quad sink of the run route: each large enough component is first
/// judged from its runs ([`RunComponent`]), and only the undecided ones are
/// walked and go through the extractor.
pub(crate) struct QuadSink<'a, P> {
    pub(crate) extractor: &'a mut ContourQuadExtractor,
    pub(crate) push: P,
}

/// Non-generic [`ComponentSink`] pushing candidates directly into a `Vec`,
/// sharing a single monomorphization of `trace_run_outer_contours_filtered_with`
/// across all `Vec<QuadCandidate>` callers.
pub(crate) struct VecQuadSink<'a> {
    pub(crate) extractor: &'a mut ContourQuadExtractor,
    pub(crate) dst: &'a mut Vec<QuadCandidate>,
}

impl ComponentSink for VecQuadSink<'_> {
    fn proposal_min_side(&self) -> u32 {
        match self.extractor.hull_fallback_min_side() {
            0 => u32::MAX,
            side => side,
        }
    }

    fn propose(&mut self, component: &RunComponent<'_>) -> Decision {
        propose_quad_component(self.extractor, component)
    }

    fn contour(
        &mut self,
        _key: u32,
        contour: &crate::Contour,
        measurement: crate::ContourMeasurement,
        clock: &mut PhaseClock,
        phases: &mut RunQuadsSubstageNs,
    ) {
        if let Some(candidate) =
            self.extractor
                .candidate_no_report_timed(contour, measurement, clock, phases)
        {
            self.dst.push(candidate);
        }
    }

    fn accepted(&mut self, _key: u32, candidate: QuadCandidate) {
        self.dst.push(candidate);
    }
}

#[inline(never)]
pub(crate) fn propose_quad_component(
    extractor: &mut ContourQuadExtractor,
    component: &RunComponent<'_>,
) -> Decision {
    if component.hull.len() <= 2 {
        // PROOF that the walk gives no candidate: every pixel of the
        // component lies between its row's first and last pixel, so
        // the hull of the row extremes is the hull of all its pixels;
        // two vertices or fewer means every pixel lies on one line. The
        // walked outline's points are pixels of the component, and
        // every route of the extractor (`candidate_no_report_timed`:
        // the four-point outline, the simplification, its hull
        // fallback) ends in `quad_candidate_from_hull_points` or the
        // area test before it, which reject an area of at most
        // `f32::EPSILON`; four collinear points have area 0.
        return Decision::Skip;
    }
    let (eps, quad) = extractor.run_hull_quad(component.hull);
    let Some((candidate, q)) = quad else {
        return Decision::Walk;
    };
    // Inside the convex quad the distance to the outline is the least
    // distance to a side's line (`max_k signed_dist_k >= -eps`, equivalent to
    // `exists k: sc_k^2 <= eps^2 * l2_k`); outside it the exact squared segment
    // distance decides — exact integer fast path for normal image coordinates
    // (`|coord| <= 16_000`, zero float ops per row on soft-float MCUs), with
    // a cold `f32` fallback for extreme coordinates.
    let supported = if let Some(ok) = propose_quad_supported_int(&q, component, eps) {
        ok
    } else {
        propose_quad_supported_f32(&q, component.min_y, component.rows, eps)
    };
    if supported {
        Decision::Accept(candidate)
    } else {
        Decision::Walk
    }
}

/// Exact integer row-support test for `|x|, |y| <= 16_000`.
/// Every `dx`, `dy`, `px - ax`, `py - ay` has magnitude `<= 32_000`, so
/// `l2`, `sc`, `dot`, and `ux^2 + uy^2` are bounded by `2 * 32_000^2 = 2.048e9 < i32::MAX`.
fn propose_quad_supported_int(
    q: &[PointI; 4],
    component: &RunComponent<'_>,
    eps: f32,
) -> Option<bool> {
    const MAX_COORD: i32 = 16_000;
    const THRESH_CAP: f32 = 4.5e18;
    let eps_sq = eps * eps;
    if !eps_sq.is_finite() || eps_sq < 0.0 {
        return None;
    }
    for p in q.iter().chain(component.hull.iter()) {
        if p.x.abs() > MAX_COORD || p.y.abs() > MAX_COORD {
            return None;
        }
    }
    let mut area2 = 0i64;
    for k in 0..4 {
        let (a, b) = (q[k], q[(k + 1) & 3]);
        area2 += i64::from(a.x) * i64::from(b.y) - i64::from(b.x) * i64::from(a.y);
    }
    let sign = if area2 >= 0 { 1i32 } else { -1i32 };
    let eps_sq_i32 = if eps_sq >= i32::MAX as f32 {
        i32::MAX
    } else {
        eps_sq as i32
    };
    let mut nx_arr = [0i32; 4];
    let mut ny_arr = [0i32; 4];
    let mut lim = [0i32; 4];
    let mut neg_lim = [0i32; 4];
    let mut row_c = [0i32; 4];
    let mut edges = [(0i32, 0i32, 0i32, 0i32, 0i32, 0i32, 0i32); 4];
    let min_y = component.min_y;
    for k in 0..4 {
        let (a, b) = (q[k], q[(k + 1) & 3]);
        let dx = b.x - a.x;
        let dy = b.y - a.y;
        let l2 = dx * dx + dy * dy;
        let nx = sign * dy;
        let ny = -sign * dx;
        let prod = eps_sq * (l2 as f32);
        if !prod.is_finite() || prod >= THRESH_CAP {
            return None;
        }
        // Exact `floor(sqrt(prod))`: since `prod < 4.5e18 < (i32::MAX)^2`, `l`
        // and `-l` both fit in `i32`, turning per-row `i64 * i64 <= t` checks
        // into single `i32` comparisons with zero `f64` or `i64` multiplies per
        // row. Fast-path `(prod as u32).isqrt()` when `prod < 2^32` (99.9%+ of
        // quads) so 32-bit targets use a single `fcvt.wu.s` and avoid both
        // `__fixunssfdi` and 64-bit `__udivdi3`.
        let l_i32 = if prod < 2_147_483_648.0f32 {
            (prod as i32 as u32).isqrt() as i32
        } else {
            isqrt_f32_cold(prod)
        };
        nx_arr[k] = nx;
        ny_arr[k] = ny;
        lim[k] = l_i32;
        neg_lim[k] = -l_i32;
        // Pre-fold `ny * (min_y - a.y) - nx * a.x`; each subsequent row just
        // adds `ny`, so `sc_k = nx * px + row_c[k]`.
        row_c[k] = ny * (min_y - a.y) - nx * a.x;
        edges[k] = (a.x, a.y, b.x, b.y, dx, dy, l2);
    }
    let near_row_x = |px: i32, py: i32, rc: &[i32; 4]| -> bool {
        let sc0 = nx_arr[0] * px + rc[0];
        let sc1 = nx_arr[1] * px + rc[1];
        let sc2 = nx_arr[2] * px + rc[2];
        let sc3 = nx_arr[3] * px + rc[3];
        if sc0 <= 0 && sc1 <= 0 && sc2 <= 0 && sc3 <= 0 {
            return sc0 >= neg_lim[0]
                || sc1 >= neg_lim[1]
                || sc2 >= neg_lim[2]
                || sc3 >= neg_lim[3];
        }
        let sc = [sc0, sc1, sc2, sc3];
        for k in 0..4 {
            if sc[k] > lim[k] {
                return false;
            }
        }
        for k in 0..4 {
            let (ax, ay, bx, by, dx, dy, l2) = edges[k];
            let ux = px - ax;
            let uy = py - ay;
            let dot = ux * dx + uy * dy;
            let ok = if dot <= 0 {
                ux * ux + uy * uy <= eps_sq_i32
            } else if dot >= l2 {
                let vx = px - bx;
                let vy = py - by;
                vx * vx + vy * vy <= eps_sq_i32
            } else {
                sc[k] >= neg_lim[k]
            };
            if ok {
                return true;
            }
        }
        false
    };
    // Probe interior quarter/half rows first so concave non-quad components
    // fail in O(1) instead of scanning from the top hull edge downward.
    let n_rows = component.rows.len();
    if n_rows >= 8 {
        for idx in [n_rows >> 1, n_rows >> 2, (n_rows * 3) >> 2] {
            let row = component.rows[idx];
            let py = min_y + idx as i32;
            let d = idx as i32;
            let rc = [
                row_c[0] + ny_arr[0] * d,
                row_c[1] + ny_arr[1] * d,
                row_c[2] + ny_arr[2] * d,
                row_c[3] + ny_arr[3] * d,
            ];
            if !(near_row_x(i32::from(row[0]), py, &rc) && near_row_x(i32::from(row[1]), py, &rc)) {
                return Some(false);
            }
        }
    }
    for (py, row) in (min_y..).zip(component.rows.iter()) {
        if !(near_row_x(i32::from(row[0]), py, &row_c) && near_row_x(i32::from(row[1]), py, &row_c))
        {
            return Some(false);
        }
        row_c[0] += ny_arr[0];
        row_c[1] += ny_arr[1];
        row_c[2] += ny_arr[2];
        row_c[3] += ny_arr[3];
    }
    Some(true)
}

#[cold]
#[inline(never)]
fn isqrt_f32_cold(v: f32) -> i32 {
    (v as u64).isqrt() as i32
}

#[cold]
#[inline(never)]
fn propose_quad_supported_f32(q: &[PointI; 4], min_y: i32, rows: &[[u16; 2]], eps: f32) -> bool {
    let mut area2 = 0.0f32;
    for k in 0..4 {
        let (a, b) = (q[k], q[(k + 1) & 3]);
        area2 += (a.x as f32) * (b.y as f32) - (b.x as f32) * (a.y as f32);
    }
    let sign = if area2 >= 0.0 { 1.0f32 } else { -1.0f32 };
    let eps_sq = eps * eps;
    let mut lines = [(0.0f32, 0.0f32, 0.0f32, 0.0f32); 4];
    let mut edges = [(0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32); 4];
    for k in 0..4 {
        let (a, b) = (q[k], q[(k + 1) & 3]);
        let (ax, ay) = (a.x as f32, a.y as f32);
        let (bx, by) = (b.x as f32, b.y as f32);
        let (dx, dy) = (bx - ax, by - ay);
        let l2 = dx * dx + dy * dy;
        let nx = sign * dy;
        let ny = -sign * dx;
        lines[k] = (nx, ny, -(nx * ax + ny * ay), eps_sq * l2);
        edges[k] = (ax, ay, bx, by, dx, dy, l2);
    }
    let near_row_x = |px: f32, py: f32, row_c: &[f32; 4]| -> bool {
        let sc0 = lines[0].0 * px + row_c[0];
        let sc1 = lines[1].0 * px + row_c[1];
        let sc2 = lines[2].0 * px + row_c[2];
        let sc3 = lines[3].0 * px + row_c[3];
        if sc0 <= 0.0 && sc1 <= 0.0 && sc2 <= 0.0 && sc3 <= 0.0 {
            return sc0 * sc0 <= lines[0].3
                || sc1 * sc1 <= lines[1].3
                || sc2 * sc2 <= lines[2].3
                || sc3 * sc3 <= lines[3].3;
        }
        let sc = [sc0, sc1, sc2, sc3];
        for k in 0..4 {
            if sc[k] > 0.0 && sc[k] * sc[k] > lines[k].3 {
                return false;
            }
        }
        for k in 0..4 {
            let (ax, ay, bx, by, dx, dy, l2) = edges[k];
            let ux = px - ax;
            let uy = py - ay;
            let dot = ux * dx + uy * dy;
            let ok = if dot <= 0.0 {
                ux * ux + uy * uy <= eps_sq
            } else if dot >= l2 {
                let vx = px - bx;
                let vy = py - by;
                vx * vx + vy * vy <= eps_sq
            } else {
                sc[k] * sc[k] <= lines[k].3
            };
            if ok {
                return true;
            }
        }
        false
    };
    rows.iter().enumerate().all(|(idx, row)| {
        let py = (min_y + idx as i32) as f32;
        let row_c = [
            lines[0].1 * py + lines[0].2,
            lines[1].1 * py + lines[1].2,
            lines[2].1 * py + lines[2].2,
            lines[3].1 * py + lines[3].2,
        ];
        near_row_x(f32::from(row[0]), py, &row_c) && near_row_x(f32::from(row[1]), py, &row_c)
    })
}

impl<P: FnMut(u32, QuadCandidate)> ComponentSink for QuadSink<'_, P> {
    fn proposal_min_side(&self) -> u32 {
        match self.extractor.hull_fallback_min_side() {
            0 => u32::MAX,
            side => side,
        }
    }

    /// - The run hull has two vertices or fewer: dropped, no walk (proof
    ///   below).
    /// - The run hull simplified with the extractor's tolerance is four
    ///   convex vertices and every row's first and last pixel lies within
    ///   the tolerance of that quad's outline: that quad is the candidate,
    ///   no walk. The rows see through a break in a thin border or a jagged
    ///   step that defeats the walked outline's simplification.
    /// - Anything else: walked, and the extractor judges its outline as
    ///   before.
    ///
    /// So a component gives no candidate only when the walk gives none
    /// either; where both give one they are the same outline, simplified
    /// twice, so their corners agree to within the sum of the two
    /// tolerances (`run_candidate_quads_cover_mask_candidate_quads`).
    fn propose(&mut self, component: &RunComponent<'_>) -> Decision {
        propose_quad_component(self.extractor, component)
    }

    fn contour(
        &mut self,
        key: u32,
        contour: &crate::Contour,
        measurement: crate::ContourMeasurement,
        clock: &mut PhaseClock,
        phases: &mut RunQuadsSubstageNs,
    ) {
        if let Some(candidate) =
            self.extractor
                .candidate_no_report_timed(contour, measurement, clock, phases)
        {
            (self.push)(key, candidate);
        }
    }

    fn accepted(&mut self, key: u32, candidate: QuadCandidate) {
        (self.push)(key, candidate);
    }
}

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
    #[param(default = 50, range(1, 500), name = "dp_fraction_x1000", unit = "‰")]
    pub douglas_peucker_fraction_x1000: u32,
    /// Smallest Douglas-Peucker tolerance, in hundredths of a pixel.
    #[param(default = 100, range(0, 10000), name = "dp_min_x100", unit = "0.01 px")]
    pub douglas_peucker_min_x100: u32,
    #[param(skip = false)]
    pub preserve_contour_points: bool,
    /// Run route only: a foreground component that encloses no hole is
    /// traced only while its larger bounding-box side is below this many
    /// pixels; 0 traces every component, as the byte-mask route does. A
    /// marker's dark border encloses its bright cells, so larger holeless
    /// components are background texture: on a 36h11 test recording they are
    /// two thirds of the traced contours and none of the markers.
    #[param(default = 12, range(0, 65535), unit = "px")]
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
    #[param(default = 12, range(0, 65535), unit = "px")]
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
    /// Runs are joined into 8-connected components by union-find, without a
    /// mask or label map; components whose bounding box is narrower than
    /// `min_width` or shorter than `min_height` are dropped before tracing
    /// (the extractor would reject their contours anyway), and with a
    /// non-zero `solid_max_side` (the default) so are components without a
    /// hole whose bounding box reaches that size.
    ///
    /// A component whose larger box side reaches `dp_hull_fallback_min_side`
    /// is first judged from its runs: the convex hull of its rows' first and
    /// last pixels, simplified with the extractor's tolerance. When that is
    /// a convex quad and every row's first and last pixel lies within the
    /// tolerance of its outline, the quad is the component's candidate and
    /// its border is not walked; when the hull is a line the component can
    /// give no candidate and is dropped. Every other component is traced on
    /// a one-bit plane with the Suzuki-Abe scan of the mask path, including
    /// the hole borders that path emits, and its outline goes through the
    /// extractor.
    ///
    /// So the candidates cover those of [`ContourCandidateQuadFinder::apply`]
    /// on a byte mask whose nonzero pixels are exactly `runs` (with
    /// `solid_max_side` 0): each mask candidate has a run candidate of the
    /// same outline, to within the sum of the two routes' simplification
    /// tolerances (each simplifies the same boundary), and the runs
    /// find more, whose walked outline the simplification loses (a thin
    /// border with a break, a steep quad's short side). With
    /// `dp_hull_fallback_min_side` 0 (no hull fallback, no proposals) and
    /// `solid_max_side` 0 they are the mask candidates, in the same order.
    ///
    /// Needs the default `SuzukiAbeCcompBorderFollowing` algorithm with
    /// `external_only`. Scratch is kept in the finder, so steady state makes
    /// no heap allocations.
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

    /// Parallel [`Self::apply_runs_quads_into`]: dispatches run-proposal
    /// classification and Suzuki-Abe contour tracing + Douglas-Peucker quad
    /// extraction across `exec`, producing bit-identical candidates in exact
    /// serial scan order.
    pub fn apply_runs_quads_into_with_executor(
        &mut self,
        runs: &CompactRunImage,
        dst: &mut Vec<QuadCandidate>,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<ContourCandidateQuadRunsReport> {
        self.apply_runs_quads_filtered_into_with_executor(
            runs,
            crate::RunComponentFilter::default(),
            dst,
            exec,
        )
    }

    /// Parallel [`Self::apply_runs_quads_into`] with optional pre-walk
    /// [`crate::RunComponentFilter`] pruning (skips already-tracked tag boxes
    /// and caps kept components by bounding-box area BEFORE contour walking).
    pub fn apply_runs_quads_filtered_into_with_executor(
        &mut self,
        runs: &CompactRunImage,
        filter: crate::RunComponentFilter<'_>,
        dst: &mut Vec<QuadCandidate>,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<ContourCandidateQuadRunsReport> {
        if !self.run_trace.supported {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "run-based candidate quads need external-only suzuki-ccomp contours",
            });
        }
        let mut scratch = core::mem::take(&mut self.run_scratch);
        scratch.reset_join();
        let start_len = dst.len();
        let trace = if exec.worker_count() <= 1 {
            let extractor = &mut self.extractor;
            crate::run_outer_contours::trace_run_outer_contours_filtered_with(
                runs,
                self.run_trace.gate,
                filter,
                self.run_trace.chain_approx_simple,
                &mut scratch,
                &mut VecQuadSink { extractor, dst },
            )
        } else {
            crate::run_outer_contours::trace_run_outer_contours_quads_filtered_with_executor(
                runs,
                self.run_trace.gate,
                filter,
                self.run_trace.chain_approx_simple,
                self.extractor.config(),
                &mut scratch,
                dst,
                exec,
            )
        };
        self.run_scratch = scratch;
        Ok(ContourCandidateQuadRunsReport {
            component_count: trace.components,
            traced_component_count: trace.kept_components,
            contour_count: trace.contours,
            accepted_count: dst.len().saturating_sub(start_len),
            substage_ns: trace.substage_ns,
        })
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
        trace_closed_components_with(
            runs,
            rows_done,
            self.run_trace.gate,
            self.run_trace.chain_approx_simple,
            &mut slices.scratch,
            &mut QuadSink {
                extractor,
                push: |key, candidate| candidates.push((key, candidate)),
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
        let trace = trace_closed_components_with(
            runs,
            runs.height() as usize,
            self.run_trace.gate,
            self.run_trace.chain_approx_simple,
            &mut slices.scratch,
            &mut QuadSink {
                extractor,
                push: |key, candidate| candidates.push((key, candidate)),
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
        let trace = trace_run_outer_contours_with(
            runs,
            self.run_trace.gate,
            self.run_trace.chain_approx_simple,
            scratch,
            &mut VecQuadSink { extractor, dst },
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
