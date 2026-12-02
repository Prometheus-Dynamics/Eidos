use crate::{PointF, PointI, Quad, RectI, analysis::ConvexHullScratch};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{CvMetricsState, CvOperationMetrics, MaskFrame};
use eidos_frame::FrameRoi;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Contour {
    pub points: Vec<PointI>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Contours {
    pub items: Vec<Contour>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContourFinderOutput {
    pub contours: Contours,
    pub hierarchy: Vec<ContourHierarchyEntry>,
    pub measurements: ContourMeasurements,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContourHierarchyEntry {
    pub parent: Option<usize>,
    pub first_child: Option<usize>,
    pub next_sibling: Option<usize>,
    pub is_hole: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContourFinderConfig {
    /// When true, suppress the background-component pass that reports holes.
    pub external_only: bool,
    pub roi_offset: PointI,
    /// Foreground component connectivity used by the flood-fill pass.
    pub connectivity: ContourConnectivity,
    pub algorithm: ContourTraceAlgorithm,
    pub approximation: ContourApproximationMode,
    /// Optional output gate for consumers that only need contours large enough
    /// for a later operation. The gate is applied only in `external_only`
    /// mode, so hierarchy-producing calls keep a complete contour tree.
    pub output_filter: Option<ContourOutputFilterConfig>,
}

pub struct ContourFinderArgs<'a> {
    pub mask: &'a MaskFrame,
}

pub struct ContourFinderRoiArgs<'a> {
    pub mask: &'a MaskFrame,
    pub roi: FrameRoi,
}

pub struct ContourFinderMetricsOutput<'a> {
    pub contours: &'a Contours,
    pub measurements: &'a ContourMeasurements,
    pub metrics: CvOperationMetrics,
}

/// Finds foreground boundaries in a binary mask.
pub struct ContourFinder {
    pub(crate) config: ContourFinderConfig,
    pub(crate) labels: LabelPlane,
    pub(crate) queue: Vec<u32>,
    pub(crate) boundary_marks: MarkPlane,
    pub(crate) background_marks: MarkPlane,
    pub(crate) suzuki_labels_u8: Vec<u8>,
    pub(crate) suzuki_u8_row_states: Vec<u8>,
    pub(crate) suzuki_labels_i16: Vec<i16>,
    pub(crate) suzuki_labels: Vec<i32>,
    pub(crate) suzuki_nbd_to_contour: Vec<u32>,
    pub(crate) suzuki_border_parent_nbd: Vec<i32>,
    pub(crate) suzuki_border_is_hole: Vec<bool>,
    pub(crate) suzuki_background_runs_u16: Vec<u16>,
    pub(crate) suzuki_background_runs_u32: Vec<u32>,
    pub(crate) suzuki_selected_label_width_bits: u8,
    pub(crate) suzuki_selected_label_bytes: usize,
    pub(crate) borders_followed: u64,
    pub(crate) border_pixels_visited: u64,
    pub(crate) marked_boundary_indices: Vec<u32>,
    pub(crate) label_to_contour: Vec<Option<usize>>,
    pub(crate) link_runs: Vec<ContourRun>,
    pub(crate) link_previous_runs: Vec<ContourRun>,
    pub(crate) link_current_runs: Vec<ContourRun>,
    pub(crate) link_parent_labels: Vec<u32>,
    pub(crate) link_final_labels: Vec<u32>,
    pub(crate) link_label_to_contour: Vec<Option<usize>>,
    pub(crate) link_background_runs: Vec<ContourRun>,
    pub(crate) link_background_previous_runs: Vec<ContourRun>,
    pub(crate) link_background_current_runs: Vec<ContourRun>,
    pub(crate) link_background_parent_labels: Vec<u32>,
    pub(crate) link_background_final_labels: Vec<u32>,
    pub(crate) link_hole_components: Vec<LinkRunHoleComponent>,
    pub(crate) link_label_to_hole_contour: Vec<Option<usize>>,
    pub(crate) link_row_offsets: Vec<usize>,
    pub(crate) point_buffers: Vec<Vec<PointI>>,
    pub(crate) contours: Contours,
    pub(crate) hierarchy: Vec<ContourHierarchyEntry>,
    pub(crate) contour_measurements: ContourMeasurements,
    pub(crate) metrics: CvMetricsState,
    pub(crate) row_slices: RowSliceBuffer,
    pub(crate) cropped_row_slices: RowSliceBuffer,
    /// Scratch of the Teh-Chin approximations.
    pub(crate) teh_chin: TehChinBuffers,
}

/// Reusable storage of the Teh-Chin pass over traced borders.
#[derive(Default)]
pub(crate) struct TehChinBuffers {
    pub(crate) scratch: crate::TehChinScratch,
    pub(crate) points: Vec<PointI>,
}

/// Reusable storage for the per-call lists of mask row slices, so frames
/// taller than any inline capacity are traced without a heap allocation per
/// call.
#[derive(Default)]
pub(crate) struct RowSliceBuffer {
    storage: Vec<&'static [u8]>,
}

impl RowSliceBuffer {
    /// An empty row list that reuses this buffer's allocation.
    pub(crate) fn take<'a>(&mut self) -> Vec<&'a [u8]> {
        recycle_row_slices(core::mem::take(&mut self.storage))
    }

    /// Hands a row list's allocation back for the next call.
    pub(crate) fn restore(&mut self, rows: Vec<&[u8]>) {
        self.storage = recycle_row_slices(rows);
    }
}

/// Empties `rows` and re-types it for another borrow lifetime. Both element
/// types have the same layout, so the standard library collects in place and
/// keeps the allocation; no slice survives the conversion.
fn recycle_row_slices<'b>(mut rows: Vec<&[u8]>) -> Vec<&'b [u8]> {
    rows.clear();
    rows.into_iter().map(|_| -> &'b [u8] { &[] }).collect()
}

pub(crate) enum LabelPlane {
    U8(Vec<u8>),
    U16(Vec<u16>),
    U32(Vec<u32>),
}

#[derive(Default)]
pub(crate) struct MarkPlane {
    words: Vec<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ContourRun {
    pub(crate) y: u32,
    pub(crate) start_x: u32,
    pub(crate) end_x: u32,
    pub(crate) label: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct LinkRunHoleComponent {
    pub(crate) touches_frame_border: bool,
    pub(crate) parent_label: u32,
}

impl Default for LabelPlane {
    fn default() -> Self {
        Self::U8(Vec::new())
    }
}

impl LabelPlane {
    #[inline(always)]
    pub(crate) fn release(&mut self) {
        *self = Self::default();
    }

    #[inline(always)]
    pub(crate) fn use_tiny(&mut self, len: usize) {
        match self {
            Self::U8(labels) => {
                labels.resize(len, 0);
                labels.fill(0);
            }
            Self::U16(labels) => {
                let tiny = vec![0; len];
                labels.clear();
                *self = Self::U8(tiny);
            }
            Self::U32(labels) => {
                let tiny = vec![0; len];
                labels.clear();
                *self = Self::U8(tiny);
            }
        }
    }

    #[inline(always)]
    pub(crate) fn use_compact(&mut self, len: usize) {
        match self {
            Self::U8(labels) => {
                let compact = vec![0; len];
                labels.clear();
                *self = Self::U16(compact);
            }
            Self::U16(labels) => {
                labels.resize(len, 0);
                labels.fill(0);
            }
            Self::U32(labels) => {
                let compact = vec![0; len];
                labels.clear();
                *self = Self::U16(compact);
            }
        }
    }

    #[inline(always)]
    pub(crate) fn use_wide(&mut self, len: usize) {
        match self {
            Self::U8(labels) => {
                let wide = vec![0; len];
                labels.clear();
                *self = Self::U32(wide);
            }
            Self::U16(labels) => {
                let wide = vec![0; len];
                labels.clear();
                *self = Self::U32(wide);
            }
            Self::U32(labels) => {
                labels.resize(len, 0);
                labels.fill(0);
            }
        }
    }

    #[inline(always)]
    pub(crate) fn is_compact(&self) -> bool {
        matches!(self, Self::U16(_))
    }

    #[inline(always)]
    pub(crate) fn is_tiny(&self) -> bool {
        matches!(self, Self::U8(_))
    }

    #[cfg(test)]
    pub(crate) fn is_empty(&self) -> bool {
        match self {
            Self::U8(labels) => labels.is_empty(),
            Self::U16(labels) => labels.is_empty(),
            Self::U32(labels) => labels.is_empty(),
        }
    }

    #[inline(always)]
    pub(crate) fn get(&self, index: usize) -> u32 {
        match self {
            Self::U8(labels) => u32::from(labels[index]),
            Self::U16(labels) => u32::from(labels[index]),
            Self::U32(labels) => labels[index],
        }
    }

    #[inline(always)]
    pub(crate) fn set(&mut self, index: usize, label: u32) {
        match self {
            Self::U8(labels) => labels[index] = label as u8,
            Self::U16(labels) => labels[index] = label as u16,
            Self::U32(labels) => labels[index] = label,
        }
    }

    #[inline(always)]
    pub(crate) fn fill_range(&mut self, start: usize, end: usize, label: u32) {
        match self {
            Self::U8(labels) => labels[start..end].fill(label as u8),
            Self::U16(labels) => labels[start..end].fill(label as u16),
            Self::U32(labels) => labels[start..end].fill(label),
        }
    }

    #[inline(always)]
    pub(crate) fn capacity_bytes(&self) -> usize {
        match self {
            Self::U8(labels) => labels.capacity() * core::mem::size_of::<u8>(),
            Self::U16(labels) => labels.capacity() * core::mem::size_of::<u16>(),
            Self::U32(labels) => labels.capacity() * core::mem::size_of::<u32>(),
        }
    }
}

impl MarkPlane {
    #[inline(always)]
    pub(crate) fn release(&mut self) {
        self.words = Vec::new();
    }

    #[inline(always)]
    pub(crate) fn ensure_clear(&mut self, bits: usize) {
        let words = bits.saturating_add(63) / 64;
        self.words.resize(words, 0);
        self.words.fill(0);
    }

    #[inline(always)]
    pub(crate) fn is_set(&self, index: usize) -> bool {
        let word = index / 64;
        let bit = index % 64;
        (self.words[word] & (1u64 << bit)) != 0
    }

    #[inline(always)]
    pub(crate) fn set(&mut self, index: usize) {
        let word = index / 64;
        let bit = index % 64;
        self.words[word] |= 1u64 << bit;
    }

    #[inline]
    pub(crate) fn set_range(&mut self, start: usize, end: usize) {
        if start >= end {
            return;
        }
        let first_word = start / 64;
        let last_word = (end - 1) / 64;
        let first_bit = start % 64;
        let last_bit = (end - 1) % 64;
        if first_word == last_word {
            let low_mask = u64::MAX << first_bit;
            let high_mask = u64::MAX >> (63 - last_bit);
            self.words[first_word] |= low_mask & high_mask;
            return;
        }
        self.words[first_word] |= u64::MAX << first_bit;
        for word in &mut self.words[first_word + 1..last_word] {
            *word = u64::MAX;
        }
        self.words[last_word] |= u64::MAX >> (63 - last_bit);
    }

    #[inline(always)]
    pub(crate) fn capacity_bytes(&self) -> usize {
        self.words.capacity() * core::mem::size_of::<u64>()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContourHierarchyAudit {
    pub contour_count: usize,
    pub hierarchy_count: usize,
    pub external_count: usize,
    pub hole_count: usize,
    pub invalid_parent_refs: usize,
    pub invalid_sibling_refs: usize,
    pub valid_suzuki_abe_style_hierarchy: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContourMeasurement {
    pub bounds: RectI,
    pub point_count: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContourOutputFilterConfig {
    pub min_width: u32,
    pub min_height: u32,
    pub min_points: usize,
}

impl ContourOutputFilterConfig {
    #[inline]
    pub fn accepts(self, measurement: ContourMeasurement) -> bool {
        measurement.point_count >= self.min_points
            && measurement.bounds.width >= self.min_width
            && measurement.bounds.height >= self.min_height
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, eidos_core::ParamEnum)]
pub enum ContourConnectivity {
    #[default]
    /// Edge neighbours.
    Four,
    /// Edge and corner neighbours.
    Eight,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, eidos_core::ParamEnum)]
pub enum ContourTraceAlgorithm {
    /// Flood-fill connected foreground components, collect boundary pixels,
    /// and optionally run a background-component pass for hole hierarchy.
    #[default]
    #[param(name = "component_boundary")]
    ConnectedComponentBoundary,
    /// Suzuki-Abe-style Moore-neighbor border following for external contours.
    /// This path follows foreground borders directly instead of labeling full
    /// components. It does not build hole hierarchy; use
    /// `ConnectedComponentBoundary` when hole contours are required.
    #[param(name = "suzuki_abe_external")]
    SuzukiAbeExternalBorderFollowing,
    /// Suzuki-Abe border following with CCOMP-style outer/hole hierarchy.
    ///
    /// This follows the same border-number raster scan family used by
    /// OpenCV's `findContours` implementation rather than flood-filling
    /// foreground/background components.
    #[param(name = "suzuki_abe_ccomp")]
    SuzukiAbeCcompBorderFollowing,
    /// Scan and group boundary pixels directly. This is not Suzuki-Abe border
    /// following; it is an external boundary-pixel grouping path for lower
    /// memory pressure when hierarchy is not required.
    RasterBoundaryScan,
    /// Link foreground row runs with a union-find pass, then emit external
    /// boundary pixels from finalized runs.
    ///
    /// This is a low-memory external-contour mode. It does not build hole
    /// hierarchy and is not a Suzuki-Abe border follower.
    #[param(name = "link_runs_external")]
    LinkRunsExternalBoundary,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum ContourApproximationMode {
    #[default]
    /// Every boundary pixel.
    None,
    /// OpenCV-style CHAIN_APPROX_SIMPLE: store only segment endpoints for
    /// horizontal, vertical, and diagonal runs while preserving the contour.
    #[param(name = "chain_approx_simple")]
    ChainApproxSimple,
    /// OpenCV-style CHAIN_APPROX_TC89_L1: Teh-Chin dominant points under
    /// 1-curvature. It needs a border traced as a closed chain of
    /// 8-neighbour steps (the Suzuki-Abe and raster-scan tracers); a point
    /// set that is not one (component boundaries, link runs) is kept as
    /// traced. `find_contours` gives OpenCV's exact points.
    #[param(name = "chain_approx_tc89_l1")]
    Tc89L1,
    /// OpenCV-style CHAIN_APPROX_TC89_KCOS: Teh-Chin dominant points under
    /// k-cosine curvature, on the same terms as `Tc89L1`.
    #[param(name = "chain_approx_tc89_kcos")]
    Tc89Kcos,
}

impl ContourApproximationMode {
    /// The Teh-Chin curvature of the TC89 modes.
    pub fn teh_chin_curvature(self) -> Option<crate::TehChinCurvature> {
        match self {
            Self::Tc89L1 => Some(crate::TehChinCurvature::L1),
            Self::Tc89Kcos => Some(crate::TehChinCurvature::KCosine),
            Self::None | Self::ChainApproxSimple => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContourShapeMetrics {
    pub circularity: f32,
    pub solidity: f32,
    pub extent: f32,
    pub eccentricity: f32,
    pub orientation_degrees: f32,
    pub major_axis: f32,
    pub minor_axis: f32,
    pub aspect_ratio: f32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContourMeasurements {
    pub items: Vec<ContourMeasurement>,
}

#[derive(Default)]
pub struct ContourMeasurer {
    pub(crate) measurements: ContourMeasurements,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ContourFilterConfig {
    pub min_points: Option<usize>,
    pub max_points: Option<usize>,
    pub min_width: Option<u32>,
    pub min_height: Option<u32>,
    pub min_area: Option<f32>,
    pub max_area: Option<f32>,
    pub min_perimeter: Option<f32>,
    pub max_perimeter: Option<f32>,
    pub min_vertices: Option<usize>,
    pub max_vertices: Option<usize>,
}

pub struct ContourFilter {
    pub(crate) config: ContourFilterConfig,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::ParamEnum)]
pub enum LargestContourMetric {
    PointCount,
    /// Bounding-box area.
    BoundsArea,
    /// Polygon area.
    Area,
    Perimeter,
    Circularity,
    /// Area over convex-hull area.
    Solidity,
    /// Area over bounding-box area.
    Extent,
    AspectRatio,
}

pub struct LargestContour {
    pub(crate) metric: LargestContourMetric,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, eidos_core::ParamEnum)]
pub enum ContourSortOrder {
    Ascending,
    #[default]
    Descending,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContourRankConfig {
    pub metric: LargestContourMetric,
    pub order: ContourSortOrder,
    pub limit: Option<usize>,
}

impl Default for ContourRankConfig {
    fn default() -> Self {
        Self {
            metric: LargestContourMetric::PointCount,
            order: ContourSortOrder::Descending,
            limit: None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContourRankings {
    pub indices: Vec<usize>,
}

pub struct ContourRanker {
    pub(crate) config: ContourRankConfig,
    pub(crate) rankings: ContourRankings,
    pub(crate) scores: Vec<f32>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContourAnalysis {
    pub bounds: RectI,
    pub point_count: usize,
    pub area: f32,
    pub perimeter: f32,
    pub shape: PolygonShape,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConvexHull {
    pub points: Vec<PointI>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConvexityDefect {
    pub start: PointI,
    pub end: PointI,
    pub farthest: PointI,
    pub depth: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConvexityDefects {
    pub items: Vec<ConvexityDefect>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnclosingCircle {
    pub center: PointF,
    pub radius: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QuadCandidate {
    pub quad: Quad,
    pub area: f32,
    pub perimeter: f32,
    pub score: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpatialMoments {
    pub m00: f64,
    pub m10: f64,
    pub m01: f64,
    pub m20: f64,
    pub m11: f64,
    pub m02: f64,
    pub m30: f64,
    pub m21: f64,
    pub m12: f64,
    pub m03: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HuMoments {
    pub values: [f64; 7],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ShapeMatchMetric {
    HuI1,
    #[default]
    HuI2,
    HuI3,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShapeMatchResult {
    pub metric: ShapeMatchMetric,
    pub score: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PolygonShape {
    Empty,
    Triangle,
    Quadrilateral,
    Pentagon,
    Hexagon,
    Polygon,
}

#[derive(Clone, Copy, Debug, PartialEq, eidos_core::OpParams)]
pub struct SimplifyConfig {
    /// Largest distance of a dropped point from the simplified polygon, in pixels.
    #[param(default = 1.0, range(0.0, 1000.0), unit = "px")]
    pub epsilon: f32,
    /// Treat each contour as a closed polygon.
    #[param(default = true)]
    pub closed: bool,
    /// Simplification.
    #[param(default = SimplifyMode::DouglasPeucker)]
    pub mode: SimplifyMode,
}

pub struct ContourSimplifier {
    pub(crate) config: SimplifyConfig,
    pub(crate) scratch: Vec<PointI>,
}

pub struct ContourQuadExtractor {
    pub(crate) config: ContourQuadExtractionConfig,
    pub(crate) candidates: QuadCandidates,
    pub(crate) approximation_scratch: DouglasPeuckerQuadScratch,
    pub(crate) last_report: ContourQuadExtractionReport,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContourQuadExtractionConfig {
    pub min_width: u32,
    pub min_height: u32,
    pub min_points: usize,
    pub douglas_peucker: Option<DouglasPeuckerConfig>,
    /// When Douglas-Peucker leaves five to eight vertices of a contour whose
    /// larger bounding-box side reaches this, approximate the convex hull of
    /// those vertices with the same tolerance and keep a convex four-point
    /// result (in the contour's winding): a quad whose outline touches
    /// clutter on one side keeps its four hull corners. Below 16 px a
    /// contour keeps that quad only when it encloses at least 88% of it
    /// (small markers' outlines step at pixel scale; texture blobs fill
    /// their hull less). 0 turns it off.
    pub hull_fallback_min_side: u32,
}

impl Default for ContourQuadExtractionConfig {
    fn default() -> Self {
        Self {
            min_width: 1,
            min_height: 1,
            min_points: 4,
            douglas_peucker: None,
            hull_fallback_min_side: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContourQuadExtractionReport {
    pub contour_count: usize,
    pub contour_point_count: usize,
    pub accepted_count: usize,
    pub rejected_count: usize,
    pub below_min_points_count: usize,
    pub below_min_bounds_count: usize,
    pub approximation_not_four_count: usize,
    pub non_convex_count: usize,
    pub degenerate_area_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct QuadCandidates {
    pub items: Vec<QuadCandidate>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DouglasPeuckerConfig {
    pub epsilon: f32,
    pub closed: bool,
    pub epsilon_policy: DouglasPeuckerEpsilonPolicy,
}

impl Default for DouglasPeuckerConfig {
    fn default() -> Self {
        Self {
            epsilon: 1.0,
            closed: true,
            epsilon_policy: DouglasPeuckerEpsilonPolicy::Absolute,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum DouglasPeuckerEpsilonPolicy {
    #[default]
    Absolute,
    PerimeterFraction {
        fraction: f32,
        min: f32,
    },
}

#[derive(Debug, Default)]
pub struct DouglasPeuckerQuadScratch {
    pub(crate) output: Vec<PointI>,
    pub(crate) work: Vec<PointI>,
    pub(crate) hull: ConvexHullScratch,
    pub(crate) hull_points: Vec<PointI>,
    /// Douglas-Peucker output of the hull fallback.
    pub(crate) input_hull_quad: Vec<PointI>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, eidos_core::ParamEnum)]
pub enum SimplifyMode {
    /// Keep every point.
    None,
    #[default]
    /// Douglas-Peucker.
    DouglasPeucker,
}

impl Default for SimplifyConfig {
    fn default() -> Self {
        Self {
            epsilon: 1.0,
            closed: true,
            mode: SimplifyMode::DouglasPeucker,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MinimumEnclosingTrianglePolicy {
    Deferred,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QuadExtractionConfig {
    pub min_area: f32,
    pub min_score: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuadRejectionReason {
    NotFourHullPoints,
    DegenerateArea,
    NonConvex,
    BelowMinimumArea,
    BelowMinimumScore,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QuadExtraction {
    pub candidate: Option<QuadCandidate>,
    pub rejection: Option<QuadRejectionReason>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubpixelRefinementPolicy {
    HookOnly,
}

#[cfg(test)]
mod roi_box_quad_tests {}

#[cfg(test)]
mod touched_row_sampler_tests {}
