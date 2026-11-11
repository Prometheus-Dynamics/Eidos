use crate::{
    PointF, PointI, Quad, RectI,
    analysis::{ConvexHullScratch, approximate_quad_douglas_peucker, convex_hull_into},
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{CvMetricsState, CvOperationMetrics, MaskFrame};
use eidos_frame::FrameRoi;
use eidos_geometry::{
    FitLineF, HalfOpenBoxU, intersect_fit_lines_f32, point_quad_i_area, point_quad_i_bounds,
    point_quad_i_center, point_quad_i_passes_basic_filters, signed_area2_points_f32,
};
use eidos_mask::{
    CompactRunImage, ComponentFilterConfig, ComponentRunSpan, ComponentRunSpanEntry,
    ConnectedComponents, component_label_find_readonly,
};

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

/// Reusable contour tracing workspace.
///
/// `ContourFinder` owns the label planes, mark planes, Suzuki-Abe state,
/// hierarchy buffers, and point buffers retained across contour passes.
pub type ContourWorkspace = ContourFinder;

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
    #[param(default = 1.0, range(0.0, 1000.0))]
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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContourTouchedRowSampleArgs {
    pub index: usize,
    pub total: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContourTouchedRowSampleConfig {
    pub max_sampled_rows: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContourTouchedRowSampleReport {
    pub sample: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContourTouchedRowSampleScratch {
    total: usize,
    accumulator: usize,
    sample_all: bool,
}

pub struct ContourTouchedRowSampler {
    config: ContourTouchedRowSampleConfig,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContourExtremaQuad {
    pub corners: [PointI; 4],
}

#[derive(Debug)]
pub struct ContourExtremaQuadCornersAppendArgs<'a> {
    pub quads: &'a [ContourExtremaQuad],
    pub corners: &'a mut Vec<[PointI; 4]>,
}

pub type ContourExtremaQuadCornersAppendCleanArgs<'a> = ContourExtremaQuadCornersAppendArgs<'a>;

#[derive(Debug)]
pub struct ContourExtremaQuadItemsAppendArgs<'a, T> {
    pub quads: &'a [ContourExtremaQuad],
    pub items: &'a mut Vec<T>,
}

pub type ContourExtremaQuadItemsAppendCleanArgs<'a, T> = ContourExtremaQuadItemsAppendArgs<'a, T>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContourExtremaQuadCornersAppendConfig {
    pub filter_basic: bool,
    pub reserve_for_source: bool,
}

pub type ContourExtremaQuadCornersAppendCleanConfig = ContourExtremaQuadCornersAppendConfig;
pub type ContourExtremaQuadItemsAppendConfig = ContourExtremaQuadCornersAppendConfig;
pub type ContourExtremaQuadItemsAppendCleanConfig = ContourExtremaQuadItemsAppendConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContourExtremaQuadCornersAppendReport {
    pub source_quad_count: usize,
    pub appended_quad_count: usize,
    pub skipped_quad_count: usize,
}

pub type ContourExtremaQuadCornersAppendCleanReport = ContourExtremaQuadCornersAppendReport;
pub type ContourExtremaQuadItemsAppendReport = ContourExtremaQuadCornersAppendReport;
pub type ContourExtremaQuadItemsAppendCleanReport = ContourExtremaQuadItemsAppendReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContourExtremaQuadCornersAppendScratch;

pub type ContourExtremaQuadCornersAppendCleanScratch = ContourExtremaQuadCornersAppendScratch;
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContourExtremaQuadItemsAppendScratch;

pub type ContourExtremaQuadItemsAppendCleanScratch = ContourExtremaQuadItemsAppendScratch;

pub struct ContourExtremaQuadCornersAppender {
    config: ContourExtremaQuadCornersAppendConfig,
}

pub struct ContourExtremaQuadCornersAppendCleaner {
    appender: ContourExtremaQuadCornersAppender,
}

pub struct ContourExtremaQuadItemsAppender {
    appender: ContourExtremaQuadCornersAppender,
}

pub struct ContourExtremaQuadItemsAppendCleaner {
    appender: ContourExtremaQuadItemsAppender,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoiBoxQuad {
    pub corners: [PointI; 4],
}

#[derive(Debug)]
pub struct PointQuadSideOffsetArgs {
    pub corners: [PointI; 4],
    pub offsets: [i32; 4],
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PointQuadSideOffsetConfig {
    pub frame_slop: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PointQuadSideOffsetReport {
    pub corners: Option<[PointI; 4]>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PointQuadSideOffsetScratch;

pub struct PointQuadSideOffsetFinder {
    config: PointQuadSideOffsetConfig,
}

pub type PointQuadSideOffsetCleanArgs = PointQuadSideOffsetArgs;
pub type PointQuadSideOffsetCleanConfig = PointQuadSideOffsetConfig;
pub type PointQuadSideOffsetCleanReport = PointQuadSideOffsetReport;
pub type PointQuadSideOffsetCleanScratch = PointQuadSideOffsetScratch;

pub struct PointQuadSideOffsetCleaner {
    finder: PointQuadSideOffsetFinder,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HullDpUnionBboxGateArgs {
    pub bbox: HalfOpenBoxU,
    pub bbox_area: usize,
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HullDpUnionBboxGateConfig {
    pub min_bbox_area: usize,
    pub lower_band_y_fraction: f32,
    pub lower_band_area: usize,
    pub upper_left_x_fraction: f32,
    pub upper_left_y_fraction: f32,
    pub upper_left_area: usize,
    pub right_edge_x_fraction: f32,
    pub right_edge_area: usize,
}

impl Default for HullDpUnionBboxGateConfig {
    fn default() -> Self {
        Self {
            min_bbox_area: 520,
            lower_band_y_fraction: 0.85,
            lower_band_area: 20_000,
            upper_left_x_fraction: 0.15,
            upper_left_y_fraction: 0.12,
            upper_left_area: 3_000,
            right_edge_x_fraction: 0.94,
            right_edge_area: 8_000,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HullDpUnionQuadGateArgs {
    pub corners: [PointI; 4],
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HullDpUnionQuadGateConfig {
    pub min_quad_area: f32,
    pub lower_band_y_fraction: f32,
    pub lower_band_area: f32,
    pub upper_left_x_fraction: f32,
    pub upper_left_y_fraction: f32,
    pub upper_left_area: f32,
    pub right_edge_x_fraction: f32,
    pub right_edge_area: f32,
}

impl Default for HullDpUnionQuadGateConfig {
    fn default() -> Self {
        Self {
            min_quad_area: 520.0,
            lower_band_y_fraction: 0.85,
            lower_band_area: 20_000.0,
            upper_left_x_fraction: 0.15,
            upper_left_y_fraction: 0.12,
            upper_left_area: 3_000.0,
            right_edge_x_fraction: 0.94,
            right_edge_area: 8_000.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HullDpUnionGateRejectReason {
    BboxAreaTooSmall,
    QuadAreaTooSmall,
    LowerBandSmall,
    UpperLeftSmall,
    RightEdgeSmall,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HullDpUnionBboxGateReport {
    pub passes: bool,
    pub reject_reason: Option<HullDpUnionGateRejectReason>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HullDpUnionBboxGateScratch;

pub struct HullDpUnionBboxGate {
    config: HullDpUnionBboxGateConfig,
}

pub type HullDpUnionBboxGateCleanArgs = HullDpUnionBboxGateArgs;
pub type HullDpUnionBboxGateCleanConfig = HullDpUnionBboxGateConfig;
pub type HullDpUnionBboxGateCleanReport = HullDpUnionBboxGateReport;
pub type HullDpUnionBboxGateCleanScratch = HullDpUnionBboxGateScratch;

pub struct HullDpUnionBboxGateCleaner {
    gate: HullDpUnionBboxGate,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HullDpUnionQuadGateReport {
    pub passes: bool,
    pub reject_reason: Option<HullDpUnionGateRejectReason>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HullDpUnionQuadGateScratch;

pub struct HullDpUnionQuadGate {
    config: HullDpUnionQuadGateConfig,
}

pub type HullDpUnionQuadGateCleanArgs = HullDpUnionQuadGateArgs;
pub type HullDpUnionQuadGateCleanConfig = HullDpUnionQuadGateConfig;
pub type HullDpUnionQuadGateCleanReport = HullDpUnionQuadGateReport;
pub type HullDpUnionQuadGateCleanScratch = HullDpUnionQuadGateScratch;

pub struct HullDpUnionQuadGateCleaner {
    gate: HullDpUnionQuadGate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SliverDiagonalCompletionArgs {
    pub corners: [PointI; 4],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SliverDiagonalCompletionConfig {
    pub min_major_len: f32,
    pub min_aspect: f32,
    pub ratio: f32,
}

impl Default for SliverDiagonalCompletionConfig {
    fn default() -> Self {
        Self {
            min_major_len: 16.0,
            min_aspect: 4.0,
            ratio: 0.40,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SliverDiagonalCompletionReport {
    pub variants: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SliverDiagonalCompletionScratch;

pub struct SliverDiagonalCompletionBuilder {
    config: SliverDiagonalCompletionConfig,
}

pub type SliverDiagonalCompletionCleanArgs = SliverDiagonalCompletionArgs;
pub type SliverDiagonalCompletionCleanConfig = SliverDiagonalCompletionConfig;
pub type SliverDiagonalCompletionCleanReport = SliverDiagonalCompletionReport;
pub type SliverDiagonalCompletionCleanScratch = SliverDiagonalCompletionScratch;

pub struct SliverDiagonalCompletionCleaner {
    builder: SliverDiagonalCompletionBuilder,
}

#[derive(Debug)]
pub struct RoiBoxQuadExpandArgs<'a> {
    pub rois: &'a [HalfOpenBoxU],
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RoiBoxQuadExpandConfig<'a> {
    pub scales_x100: &'a [i32],
    pub single_side_offsets: &'a [i32],
    pub pair_side_offsets: &'a [i32],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RoiBoxQuadExpandReport {
    pub quads: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RoiBoxQuadExpandScratch;

pub struct RoiBoxQuadExpander<'a> {
    config: RoiBoxQuadExpandConfig<'a>,
}

pub type RoiBoxQuadExpandCleanArgs<'a> = RoiBoxQuadExpandArgs<'a>;
pub type RoiBoxQuadExpandCleanConfig<'a> = RoiBoxQuadExpandConfig<'a>;
pub type RoiBoxQuadExpandCleanReport = RoiBoxQuadExpandReport;
pub type RoiBoxQuadExpandCleanScratch = RoiBoxQuadExpandScratch;

pub struct RoiBoxQuadExpandCleaner<'a> {
    expander: RoiBoxQuadExpander<'a>,
}

#[derive(Debug)]
pub struct ContourExtremaQuadArgs<'a> {
    pub points: &'a [PointI],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContourExtremaQuadConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContourExtremaQuadReport {
    pub quad: Option<ContourExtremaQuad>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContourExtremaQuadScratch;

#[derive(Default)]
pub struct ContourExtremaQuadFinder;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoundaryExtremaState {
    pub min_sum: i32,
    pub max_sum: i32,
    pub min_diff: i32,
    pub max_diff: i32,
    pub min_sum_point: PointI,
    pub max_sum_point: PointI,
    pub min_diff_point: PointI,
    pub max_diff_point: PointI,
    pub points_seen: usize,
}

#[derive(Debug)]
pub struct BoundaryExtremaSlotQuadBatchArgs<'a> {
    pub roots: &'a [usize],
    pub active_roots: Option<&'a [u8]>,
    pub skip_roots: Option<&'a [u8]>,
    pub min_sum_point: &'a [PointI],
    pub max_sum_point: &'a [PointI],
    pub min_diff_point: &'a [PointI],
    pub max_diff_point: &'a [PointI],
    pub points_seen: &'a [usize],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoundaryExtremaSlotQuadBatchConfig {
    pub min_points: usize,
}

impl Default for BoundaryExtremaSlotQuadBatchConfig {
    fn default() -> Self {
        Self { min_points: 4 }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BoundaryExtremaSlotQuadBatchReport {
    pub root_count: usize,
    pub skipped_root_count: usize,
    pub quad_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BoundaryExtremaSlotQuadBatchScratch;

pub struct BoundaryExtremaSlotQuadBatchFinder {
    config: BoundaryExtremaSlotQuadBatchConfig,
}

pub type BoundaryExtremaSlotQuadBatchCleanArgs<'a> = BoundaryExtremaSlotQuadBatchArgs<'a>;
pub type BoundaryExtremaSlotQuadBatchCleanConfig = BoundaryExtremaSlotQuadBatchConfig;
pub type BoundaryExtremaSlotQuadBatchCleanReport = BoundaryExtremaSlotQuadBatchReport;
pub type BoundaryExtremaSlotQuadBatchCleanScratch = BoundaryExtremaSlotQuadBatchScratch;

pub struct BoundaryExtremaSlotQuadBatchCleaner {
    finder: BoundaryExtremaSlotQuadBatchFinder,
}

pub trait HullRowSpanChainEntry: Copy {
    fn new(y: usize, min_x: i32, max_x: i32) -> Self;
    fn y(self) -> usize;
    fn min_x(self) -> i32;
    fn max_x(self) -> i32;
    fn set_min_x(&mut self, min_x: i32);
    fn set_max_x(&mut self, max_x: i32);
}

pub trait HullRunSpanEntry: Copy {
    fn y(self) -> usize;
    fn x0(self) -> usize;
    fn x1(self) -> usize;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HullRowSpanRecord {
    pub y: usize,
    pub min_x: i32,
    pub max_x: i32,
}

impl HullRowSpanChainEntry for HullRowSpanRecord {
    fn new(y: usize, min_x: i32, max_x: i32) -> Self {
        Self { y, min_x, max_x }
    }

    fn y(self) -> usize {
        self.y
    }

    fn min_x(self) -> i32 {
        self.min_x
    }

    fn max_x(self) -> i32 {
        self.max_x
    }

    fn set_min_x(&mut self, min_x: i32) {
        self.min_x = min_x;
    }

    fn set_max_x(&mut self, max_x: i32) {
        self.max_x = max_x;
    }
}

#[derive(Debug)]
pub struct HullRowSpanChainAppendArgs<'a, S> {
    pub root: usize,
    pub y: usize,
    pub x0: usize,
    pub x1: usize,
    pub frame_height: usize,
    pub run_heads: &'a mut [usize],
    pub run_tails: &'a mut [usize],
    pub span_counts: &'a mut [usize],
    pub run_next: &'a mut Vec<usize>,
    pub row_spans: &'a mut Vec<S>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HullRowSpanChainAppendConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HullRowSpanChainAppendReport {
    pub appended: bool,
    pub merged_tail: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HullRowSpanChainAppendScratch;

#[derive(Default)]
pub struct HullRowSpanChainAppender {
    config: HullRowSpanChainAppendConfig,
}

pub struct HullRowSpanChainAppendManyArgs<'a, S, I> {
    pub spans: I,
    pub reset_roots: &'a [usize],
    pub no_span: usize,
    pub frame_height: usize,
    pub run_heads: &'a mut [usize],
    pub run_tails: &'a mut [usize],
    pub span_counts: &'a mut [usize],
    pub run_next: &'a mut Vec<usize>,
    pub row_spans: &'a mut Vec<S>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HullRowSpanChainAppendManyConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HullRowSpanChainAppendManyReport {
    pub reset_root_count: usize,
    pub input_span_count: usize,
    pub appended_span_count: usize,
    pub merged_tail_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HullRowSpanChainAppendManyScratch {
    append: HullRowSpanChainAppendScratch,
}

pub struct HullRowSpanChainManyAppender {
    config: HullRowSpanChainAppendManyConfig,
}

pub type HullRowSpanChainAppendManyCleanArgs<'a, S, I> = HullRowSpanChainAppendManyArgs<'a, S, I>;
pub type HullRowSpanChainAppendManyCleanConfig = HullRowSpanChainAppendManyConfig;
pub type HullRowSpanChainAppendManyCleanReport = HullRowSpanChainAppendManyReport;
pub type HullRowSpanChainAppendManyCleanScratch = HullRowSpanChainAppendManyScratch;

pub struct HullRowSpanChainAppendManyCleaner {
    config: HullRowSpanChainAppendManyCleanConfig,
}

pub struct BoundaryExtremaHullRowSpanRunAppendArgs<'a, S, I> {
    pub spans: I,
    pub reset_roots: &'a [usize],
    pub frame_width: usize,
    pub frame_height: usize,
    pub no_span: usize,
    pub min_sum: &'a mut [i32],
    pub max_sum: &'a mut [i32],
    pub min_diff: &'a mut [i32],
    pub max_diff: &'a mut [i32],
    pub min_sum_point: &'a mut [PointI],
    pub max_sum_point: &'a mut [PointI],
    pub min_diff_point: &'a mut [PointI],
    pub max_diff_point: &'a mut [PointI],
    pub points_seen: &'a mut [usize],
    pub run_heads: &'a mut [usize],
    pub run_tails: &'a mut [usize],
    pub span_counts: &'a mut [usize],
    pub run_next: &'a mut Vec<usize>,
    pub row_spans: &'a mut Vec<S>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoundaryExtremaHullRowSpanRunAppendConfig {
    pub build_extrema: bool,
    pub build_hull_spans: bool,
}

impl Default for BoundaryExtremaHullRowSpanRunAppendConfig {
    fn default() -> Self {
        Self {
            build_extrema: true,
            build_hull_spans: true,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BoundaryExtremaHullRowSpanRunAppendReport {
    pub reset_root_count: usize,
    pub input_span_count: usize,
    pub extrema_update_count: usize,
    pub appended_span_count: usize,
    pub merged_tail_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BoundaryExtremaHullRowSpanRunAppendScratch {
    extrema_update: ClippedBoundaryExtremaRunUpdateScratch,
    hull_append: HullRowSpanChainAppendScratch,
}

pub struct BoundaryExtremaHullRowSpanRunAppender {
    config: BoundaryExtremaHullRowSpanRunAppendConfig,
}

pub type BoundaryExtremaHullRowSpanRunAppendCleanArgs<'a, S, I> =
    BoundaryExtremaHullRowSpanRunAppendArgs<'a, S, I>;
pub type BoundaryExtremaHullRowSpanRunAppendCleanConfig = BoundaryExtremaHullRowSpanRunAppendConfig;
pub type BoundaryExtremaHullRowSpanRunAppendCleanReport = BoundaryExtremaHullRowSpanRunAppendReport;
pub type BoundaryExtremaHullRowSpanRunAppendCleanScratch =
    BoundaryExtremaHullRowSpanRunAppendScratch;

pub struct BoundaryExtremaHullRowSpanRunAppendCleaner {
    config: BoundaryExtremaHullRowSpanRunAppendCleanConfig,
}

#[derive(Debug)]
pub struct ClippedHullRowSpanChainAppendArgs<'a, S> {
    pub root: usize,
    pub y: usize,
    pub x0: usize,
    pub x1: usize,
    pub frame_width: usize,
    pub frame_height: usize,
    pub run_heads: &'a mut [usize],
    pub run_tails: &'a mut [usize],
    pub span_counts: &'a mut [usize],
    pub run_next: &'a mut Vec<usize>,
    pub row_spans: &'a mut Vec<S>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClippedHullRowSpanChainAppendConfig;

pub type ClippedHullRowSpanChainAppendReport = HullRowSpanChainAppendReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClippedHullRowSpanChainAppendScratch {
    append: HullRowSpanChainAppendScratch,
}

pub struct ClippedHullRowSpanChainAppender {
    config: ClippedHullRowSpanChainAppendConfig,
}

#[derive(Debug)]
pub struct ClippedBoundaryExtremaRunUpdateArgs<'a> {
    pub root: usize,
    pub y: usize,
    pub x0: usize,
    pub x1: usize,
    pub frame_width: usize,
    pub frame_height: usize,
    pub min_sum: &'a mut [i32],
    pub max_sum: &'a mut [i32],
    pub min_diff: &'a mut [i32],
    pub max_diff: &'a mut [i32],
    pub min_sum_point: &'a mut [PointI],
    pub max_sum_point: &'a mut [PointI],
    pub min_diff_point: &'a mut [PointI],
    pub max_diff_point: &'a mut [PointI],
    pub points_seen: &'a mut [usize],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClippedBoundaryExtremaRunUpdateConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClippedBoundaryExtremaRunUpdateReport {
    pub updated: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClippedBoundaryExtremaRunUpdateScratch;

pub struct ClippedBoundaryExtremaRunUpdater {
    config: ClippedBoundaryExtremaRunUpdateConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActiveHullRunBoundaryExtremaConfig {
    pub chain_by_root: bool,
    pub build_hull_spans: bool,
    pub skip_extrema_for_hull: bool,
    pub no_run: usize,
    pub hull_row_sample: ActiveHullRunBoundaryExtremaRowSampleConfig,
    pub active_row_sample: ActiveHullRunBoundaryExtremaRowSampleConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActiveHullRunBoundaryExtremaRowSampleConfig {
    pub enabled: bool,
    pub min_bbox_height: usize,
    pub max_sampled_rows: usize,
    pub large_area: usize,
    pub large_max_rows: usize,
}

#[derive(Debug)]
pub struct ActiveHullRunBoundaryExtremaArgs<'a, R, S> {
    pub roots: &'a [usize],
    pub runs: &'a [R],
    pub active_roots: &'a [u8],
    pub hull_roots: &'a [u8],
    pub root_run_heads: &'a [usize],
    pub root_run_next: &'a [usize],
    pub component_x0: &'a [usize],
    pub component_y0: &'a [usize],
    pub component_x1: &'a [usize],
    pub component_y1: &'a [usize],
    pub frame_width: usize,
    pub frame_height: usize,
    pub min_sum: &'a mut [i32],
    pub max_sum: &'a mut [i32],
    pub min_diff: &'a mut [i32],
    pub max_diff: &'a mut [i32],
    pub min_sum_point: &'a mut [PointI],
    pub max_sum_point: &'a mut [PointI],
    pub min_diff_point: &'a mut [PointI],
    pub max_diff_point: &'a mut [PointI],
    pub points_seen: &'a mut [usize],
    pub hull_run_heads: &'a mut [usize],
    pub hull_run_tails: &'a mut [usize],
    pub hull_span_counts: &'a mut [usize],
    pub hull_run_next: &'a mut Vec<usize>,
    pub hull_row_spans: &'a mut Vec<S>,
}

#[derive(Debug)]
pub struct ActiveHullRootedRunBoundaryExtremaArgs<'a, S> {
    pub root: usize,
    pub y: usize,
    pub x0: usize,
    pub x1: usize,
    pub active: bool,
    pub hull_candidate: bool,
    pub component_x0: &'a [usize],
    pub component_y0: &'a [usize],
    pub component_x1: &'a [usize],
    pub component_y1: &'a [usize],
    pub frame_width: usize,
    pub frame_height: usize,
    pub min_sum: &'a mut [i32],
    pub max_sum: &'a mut [i32],
    pub min_diff: &'a mut [i32],
    pub max_diff: &'a mut [i32],
    pub min_sum_point: &'a mut [PointI],
    pub max_sum_point: &'a mut [PointI],
    pub min_diff_point: &'a mut [PointI],
    pub max_diff_point: &'a mut [PointI],
    pub points_seen: &'a mut [usize],
    pub hull_run_heads: &'a mut [usize],
    pub hull_run_tails: &'a mut [usize],
    pub hull_span_counts: &'a mut [usize],
    pub hull_run_next: &'a mut Vec<usize>,
    pub hull_row_spans: &'a mut Vec<S>,
}

pub trait ActiveHullRootedRunSpanEntry: Copy {
    fn root(self) -> usize;
    fn y(self) -> usize;
    fn x0(self) -> usize;
    fn x1(self) -> usize;
    fn include_hull(self) -> bool;
}

impl ActiveHullRootedRunSpanEntry for eidos_mask::TraceComponentRunRootScanSpan {
    fn root(self) -> usize {
        self.root()
    }

    fn y(self) -> usize {
        self.y()
    }

    fn x0(self) -> usize {
        self.x0()
    }

    fn x1(self) -> usize {
        self.x1()
    }

    fn include_hull(self) -> bool {
        self.include_hull
    }
}

#[derive(Debug)]
pub struct ActiveHullRootedRunSpanBoundaryExtremaArgs<'a, R, S> {
    pub spans: &'a [R],
    pub active: bool,
    pub component_x0: &'a [usize],
    pub component_y0: &'a [usize],
    pub component_x1: &'a [usize],
    pub component_y1: &'a [usize],
    pub frame_width: usize,
    pub frame_height: usize,
    pub min_sum: &'a mut [i32],
    pub max_sum: &'a mut [i32],
    pub min_diff: &'a mut [i32],
    pub max_diff: &'a mut [i32],
    pub min_sum_point: &'a mut [PointI],
    pub max_sum_point: &'a mut [PointI],
    pub min_diff_point: &'a mut [PointI],
    pub max_diff_point: &'a mut [PointI],
    pub points_seen: &'a mut [usize],
    pub hull_run_heads: &'a mut [usize],
    pub hull_run_tails: &'a mut [usize],
    pub hull_span_counts: &'a mut [usize],
    pub hull_run_next: &'a mut Vec<usize>,
    pub hull_row_spans: &'a mut Vec<S>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActiveHullRunBoundaryExtremaReport {
    pub visited_runs: usize,
    pub active_runs: usize,
    pub hull_runs: usize,
    pub extrema_updates: usize,
    pub hull_linked_runs: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ActiveHullRunBoundaryExtremaScratch {
    extrema_update: ClippedBoundaryExtremaRunUpdateScratch,
    hull_span_append: ClippedHullRowSpanChainAppendScratch,
}

pub struct ActiveHullRunBoundaryExtremaProcessor {
    config: ActiveHullRunBoundaryExtremaConfig,
}

pub type ActiveHullRunBoundaryExtremaCleanArgs<'a, R, S> =
    ActiveHullRunBoundaryExtremaArgs<'a, R, S>;
pub type ActiveHullRootedRunBoundaryExtremaCleanArgs<'a, S> =
    ActiveHullRootedRunBoundaryExtremaArgs<'a, S>;
pub type ActiveHullRunBoundaryExtremaCleanConfig = ActiveHullRunBoundaryExtremaConfig;
pub type ActiveHullRunBoundaryExtremaCleanReport = ActiveHullRunBoundaryExtremaReport;
pub type ActiveHullRunBoundaryExtremaCleanScratch = ActiveHullRunBoundaryExtremaScratch;
pub type ActiveHullRunBoundaryExtremaRowSampleCleanConfig =
    ActiveHullRunBoundaryExtremaRowSampleConfig;

pub struct ActiveHullRunBoundaryExtremaCleaner {
    processor: ActiveHullRunBoundaryExtremaProcessor,
}

pub type ActiveHullRootedRunSpanBoundaryExtremaConfig = ActiveHullRunBoundaryExtremaConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActiveHullRootedRunSpanBoundaryExtremaReport {
    pub visited_spans: usize,
    pub run_report: ActiveHullRunBoundaryExtremaReport,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ActiveHullRootedRunSpanBoundaryExtremaScratch {
    rooted_run: ActiveHullRunBoundaryExtremaScratch,
}

pub struct ActiveHullRootedRunSpanBoundaryExtremaProcessor {
    config: ActiveHullRootedRunSpanBoundaryExtremaConfig,
}

pub type ActiveHullRootedRunSpanBoundaryExtremaCleanArgs<'a, R, S> =
    ActiveHullRootedRunSpanBoundaryExtremaArgs<'a, R, S>;
pub type ActiveHullRootedRunSpanBoundaryExtremaCleanConfig =
    ActiveHullRootedRunSpanBoundaryExtremaConfig;
pub type ActiveHullRootedRunSpanBoundaryExtremaCleanReport =
    ActiveHullRootedRunSpanBoundaryExtremaReport;
pub type ActiveHullRootedRunSpanBoundaryExtremaCleanScratch =
    ActiveHullRootedRunSpanBoundaryExtremaScratch;

pub struct ActiveHullRootedRunSpanBoundaryExtremaCleaner {
    processor: ActiveHullRootedRunSpanBoundaryExtremaProcessor,
}

#[derive(Debug)]
pub struct ActiveHullBboxRowRunBoundaryExtremaArgs<'a, R, S> {
    pub roots: &'a [usize],
    pub runs: &'a [R],
    pub row_offsets: &'a [usize],
    pub active_roots: &'a [u8],
    pub hull_roots: &'a [u8],
    pub component_x0: &'a [usize],
    pub component_y0: &'a [usize],
    pub component_x1: &'a [usize],
    pub component_y1: &'a [usize],
    pub frame_width: usize,
    pub frame_height: usize,
    pub min_sum: &'a mut [i32],
    pub max_sum: &'a mut [i32],
    pub min_diff: &'a mut [i32],
    pub max_diff: &'a mut [i32],
    pub min_sum_point: &'a mut [PointI],
    pub max_sum_point: &'a mut [PointI],
    pub min_diff_point: &'a mut [PointI],
    pub max_diff_point: &'a mut [PointI],
    pub points_seen: &'a mut [usize],
    pub hull_run_heads: &'a mut [usize],
    pub hull_run_tails: &'a mut [usize],
    pub hull_span_counts: &'a mut [usize],
    pub hull_run_next: &'a mut Vec<usize>,
    pub hull_row_spans: &'a mut Vec<S>,
}

pub type ActiveHullBboxRowRunBoundaryExtremaConfig = ActiveHullRunBoundaryExtremaConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActiveHullBboxRowRunBoundaryExtremaReport {
    pub visited_roots: usize,
    pub skipped_roots: usize,
    pub run_report: ActiveHullRunBoundaryExtremaReport,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ActiveHullBboxRowRunBoundaryExtremaScratch {
    rooted_run: ActiveHullRunBoundaryExtremaScratch,
}

pub struct ActiveHullBboxRowRunBoundaryExtremaProcessor {
    config: ActiveHullBboxRowRunBoundaryExtremaConfig,
}

pub type ActiveHullBboxRowRunBoundaryExtremaCleanArgs<'a, R, S> =
    ActiveHullBboxRowRunBoundaryExtremaArgs<'a, R, S>;
pub type ActiveHullBboxRowRunBoundaryExtremaCleanConfig = ActiveHullBboxRowRunBoundaryExtremaConfig;
pub type ActiveHullBboxRowRunBoundaryExtremaCleanReport = ActiveHullBboxRowRunBoundaryExtremaReport;
pub type ActiveHullBboxRowRunBoundaryExtremaCleanScratch =
    ActiveHullBboxRowRunBoundaryExtremaScratch;

pub struct ActiveHullBboxRowRunBoundaryExtremaCleaner {
    processor: ActiveHullBboxRowRunBoundaryExtremaProcessor,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ActiveHullRunBoundaryExtremaProcessMode {
    #[default]
    SkippedPrebuilt,
    ChainedCcRuns,
    ScannedCcRuns,
    ScannedFusedRuns,
    BboxRowCcRuns,
    SkippedOnepass,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActiveHullRunBoundaryExtremaProcessSelectConfig {
    pub prebuilt_current_geom: bool,
    pub process_by_bbox_rows: bool,
    pub chain_runs: bool,
    pub prebuilt_current_chains: bool,
    pub scan_cc_runs: bool,
    pub onepass_geom: bool,
    pub no_run: usize,
    pub hull_row_sample: ActiveHullRunBoundaryExtremaRowSampleConfig,
    pub active_row_sample: ActiveHullRunBoundaryExtremaRowSampleConfig,
}

#[derive(Debug)]
pub struct ActiveHullRunBoundaryExtremaProcessSelectArgs<'a, C, F, S> {
    pub roots: &'a [usize],
    pub cc_runs: &'a [C],
    pub fused_runs: &'a [F],
    pub row_offsets: &'a [usize],
    pub active_roots: &'a [u8],
    pub hull_roots: &'a [u8],
    pub root_run_heads: &'a [usize],
    pub root_run_next: &'a [usize],
    pub component_x0: &'a [usize],
    pub component_y0: &'a [usize],
    pub component_x1: &'a [usize],
    pub component_y1: &'a [usize],
    pub frame_width: usize,
    pub frame_height: usize,
    pub min_sum: &'a mut [i32],
    pub max_sum: &'a mut [i32],
    pub min_diff: &'a mut [i32],
    pub max_diff: &'a mut [i32],
    pub min_sum_point: &'a mut [PointI],
    pub max_sum_point: &'a mut [PointI],
    pub min_diff_point: &'a mut [PointI],
    pub max_diff_point: &'a mut [PointI],
    pub points_seen: &'a mut [usize],
    pub hull_run_heads: &'a mut [usize],
    pub hull_run_tails: &'a mut [usize],
    pub hull_span_counts: &'a mut [usize],
    pub hull_run_next: &'a mut Vec<usize>,
    pub hull_row_spans: &'a mut Vec<S>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActiveHullRunBoundaryExtremaProcessSelectReport {
    pub mode: ActiveHullRunBoundaryExtremaProcessMode,
    pub run_report: ActiveHullRunBoundaryExtremaReport,
    pub bbox_row_report: Option<ActiveHullBboxRowRunBoundaryExtremaReport>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ActiveHullRunBoundaryExtremaProcessSelectScratch {
    run: ActiveHullRunBoundaryExtremaScratch,
    bbox_row: ActiveHullBboxRowRunBoundaryExtremaScratch,
}

pub struct ActiveHullRunBoundaryExtremaProcessSelector {
    config: ActiveHullRunBoundaryExtremaProcessSelectConfig,
}

pub type ActiveHullRunBoundaryExtremaProcessSelectCleanArgs<'a, C, F, S> =
    ActiveHullRunBoundaryExtremaProcessSelectArgs<'a, C, F, S>;
pub type ActiveHullRunBoundaryExtremaProcessSelectCleanConfig =
    ActiveHullRunBoundaryExtremaProcessSelectConfig;
pub type ActiveHullRunBoundaryExtremaProcessSelectCleanReport =
    ActiveHullRunBoundaryExtremaProcessSelectReport;
pub type ActiveHullRunBoundaryExtremaProcessSelectCleanScratch =
    ActiveHullRunBoundaryExtremaProcessSelectScratch;

pub struct ActiveHullRunBoundaryExtremaProcessSelectCleaner {
    selector: ActiveHullRunBoundaryExtremaProcessSelector,
}

#[derive(Debug)]
pub struct BoundaryExtremaSlotMergeArgs<'a> {
    pub keep: usize,
    pub drop: usize,
    pub min_sum: &'a mut [i32],
    pub max_sum: &'a mut [i32],
    pub min_diff: &'a mut [i32],
    pub max_diff: &'a mut [i32],
    pub min_sum_point: &'a mut [PointI],
    pub max_sum_point: &'a mut [PointI],
    pub min_diff_point: &'a mut [PointI],
    pub max_diff_point: &'a mut [PointI],
    pub points_seen: &'a mut [usize],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BoundaryExtremaSlotMergeConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BoundaryExtremaSlotMergeReport {
    pub merged: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BoundaryExtremaSlotMergeScratch;

pub struct BoundaryExtremaSlotMerger {
    config: BoundaryExtremaSlotMergeConfig,
}

pub type BoundaryExtremaSlotMergeCleanArgs<'a> = BoundaryExtremaSlotMergeArgs<'a>;
pub type BoundaryExtremaSlotMergeCleanConfig = BoundaryExtremaSlotMergeConfig;
pub type BoundaryExtremaSlotMergeCleanReport = BoundaryExtremaSlotMergeReport;
pub type BoundaryExtremaSlotMergeCleanScratch = BoundaryExtremaSlotMergeScratch;

pub struct BoundaryExtremaSlotMergeCleaner {
    config: BoundaryExtremaSlotMergeCleanConfig,
}

#[derive(Debug)]
pub struct BoundaryExtremaHullRowSpanAppendArgs<'a, S> {
    pub root: usize,
    pub y: usize,
    pub x0: usize,
    pub x1: usize,
    pub frame_width: usize,
    pub frame_height: usize,
    pub min_sum: &'a mut [i32],
    pub max_sum: &'a mut [i32],
    pub min_diff: &'a mut [i32],
    pub max_diff: &'a mut [i32],
    pub min_sum_point: &'a mut [PointI],
    pub max_sum_point: &'a mut [PointI],
    pub min_diff_point: &'a mut [PointI],
    pub max_diff_point: &'a mut [PointI],
    pub points_seen: &'a mut [usize],
    pub hull_run_heads: &'a mut [usize],
    pub hull_run_tails: &'a mut [usize],
    pub hull_span_counts: &'a mut [usize],
    pub hull_run_next: &'a mut Vec<usize>,
    pub hull_row_spans: &'a mut Vec<S>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BoundaryExtremaHullRowSpanAppendConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BoundaryExtremaHullRowSpanAppendReport {
    pub updated: bool,
    pub hull_appended: bool,
    pub hull_merged_tail: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BoundaryExtremaHullRowSpanAppendScratch {
    hull_append: HullRowSpanChainAppendScratch,
}

pub struct BoundaryExtremaHullRowSpanAppender {
    config: BoundaryExtremaHullRowSpanAppendConfig,
}

pub type BoundaryExtremaHullRowSpanAppendCleanArgs<'a, S> =
    BoundaryExtremaHullRowSpanAppendArgs<'a, S>;
pub type BoundaryExtremaHullRowSpanAppendCleanConfig = BoundaryExtremaHullRowSpanAppendConfig;
pub type BoundaryExtremaHullRowSpanAppendCleanReport = BoundaryExtremaHullRowSpanAppendReport;
pub type BoundaryExtremaHullRowSpanAppendCleanScratch = BoundaryExtremaHullRowSpanAppendScratch;

pub struct BoundaryExtremaHullRowSpanAppendCleaner {
    appender: BoundaryExtremaHullRowSpanAppender,
}

#[derive(Debug)]
pub struct HullRowSpanChainMergeArgs<'a, S> {
    pub touched_roots: &'a [usize],
    pub no_span: usize,
    pub src_run_heads: &'a [usize],
    pub src_run_tails: &'a [usize],
    pub src_span_counts: &'a [usize],
    pub src_run_next: &'a [usize],
    pub src_row_spans: &'a [S],
    pub dst_run_heads: &'a mut [usize],
    pub dst_run_tails: &'a mut [usize],
    pub dst_span_counts: &'a mut [usize],
    pub dst_run_next: &'a mut Vec<usize>,
    pub dst_row_spans: &'a mut Vec<S>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HullRowSpanChainMergeConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HullRowSpanChainMergeReport {
    pub touched_roots: usize,
    pub linked_roots: usize,
    pub copied_spans: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HullRowSpanChainMergeScratch;

pub struct HullRowSpanChainMerger {
    config: HullRowSpanChainMergeConfig,
}

#[derive(Debug)]
pub struct HullRowSpanChainResetMergeArgs<'a, S> {
    pub reset_roots: &'a [usize],
    pub merge_roots: &'a [usize],
    pub no_span: usize,
    pub src_run_heads: &'a [usize],
    pub src_run_tails: &'a [usize],
    pub src_span_counts: &'a [usize],
    pub src_run_next: &'a [usize],
    pub src_row_spans: &'a [S],
    pub dst_run_heads: &'a mut [usize],
    pub dst_run_tails: &'a mut [usize],
    pub dst_span_counts: &'a mut [usize],
    pub dst_run_next: &'a mut Vec<usize>,
    pub dst_row_spans: &'a mut Vec<S>,
}

pub type HullRowSpanChainResetMergeConfig = HullRowSpanChainMergeConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HullRowSpanChainResetMergeReport {
    pub reset_root_count: usize,
    pub touched_roots: usize,
    pub linked_roots: usize,
    pub copied_spans: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HullRowSpanChainResetMergeScratch {
    merge: HullRowSpanChainMergeScratch,
}

pub struct HullRowSpanChainResetMerger {
    config: HullRowSpanChainResetMergeConfig,
}

pub type HullRowSpanChainResetMergeCleanArgs<'a, S> = HullRowSpanChainResetMergeArgs<'a, S>;
pub type HullRowSpanChainResetMergeCleanConfig = HullRowSpanChainResetMergeConfig;
pub type HullRowSpanChainResetMergeCleanReport = HullRowSpanChainResetMergeReport;
pub type HullRowSpanChainResetMergeCleanScratch = HullRowSpanChainResetMergeScratch;

pub struct HullRowSpanChainResetMergeCleaner {
    config: HullRowSpanChainResetMergeCleanConfig,
}

#[derive(Debug)]
pub struct HullRunChainRowSpanCompactArgs<'a, R> {
    pub run_head: usize,
    pub no_run: usize,
    pub run_next: &'a [usize],
    pub runs: &'a [R],
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HullRunChainRowSpanCompactConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HullRunChainRowSpanCompactReport {
    pub visited_runs: usize,
    pub emitted_spans: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HullRunChainRowSpanCompactScratch;

#[derive(Default)]
pub struct HullRunChainRowSpanCompactor {
    config: HullRunChainRowSpanCompactConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct CollectedHullRowSpan {
    y: usize,
    min_x: i32,
    max_x: i32,
}

impl HullRowSpanChainEntry for CollectedHullRowSpan {
    fn new(y: usize, min_x: i32, max_x: i32) -> Self {
        Self { y, min_x, max_x }
    }

    fn y(self) -> usize {
        self.y
    }

    fn min_x(self) -> i32 {
        self.min_x
    }

    fn max_x(self) -> i32 {
        self.max_x
    }

    fn set_min_x(&mut self, min_x: i32) {
        self.min_x = min_x;
    }

    fn set_max_x(&mut self, max_x: i32) {
        self.max_x = max_x;
    }
}

#[derive(Debug)]
pub struct HullRunChainHullDpQuadArgs<'a, R> {
    pub run_head: usize,
    pub no_run: usize,
    pub run_next: &'a [usize],
    pub runs: &'a [R],
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HullRunChainHullDpQuadConfig {
    pub row_points: usize,
    pub row4_max_rows: usize,
    pub max_sampled_rows: usize,
    pub hull_dp: BoundaryPointsHullDpQuadConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HullRunChainHullDpQuadReport {
    pub quad: Option<ContourExtremaQuad>,
    pub visited_runs: usize,
    pub emitted_spans: usize,
    pub boundary_points: usize,
}

#[derive(Default)]
pub struct HullRunChainHullDpQuadScratch {
    row_spans: Vec<CollectedHullRowSpan>,
    compact: HullRunChainRowSpanCompactScratch,
    boundary_points: Vec<PointI>,
    boundary_point_collect: HullRowSpanBoundaryPointCollectScratch,
    hull_dp_quad: BoundaryPointsHullDpQuadScratch,
}

pub struct HullRunChainHullDpQuadFinder {
    config: HullRunChainHullDpQuadConfig,
}

pub type HullRunChainHullDpQuadCleanArgs<'a, R> = HullRunChainHullDpQuadArgs<'a, R>;
pub type HullRunChainHullDpQuadCleanConfig = HullRunChainHullDpQuadConfig;
pub type HullRunChainHullDpQuadCleanReport = HullRunChainHullDpQuadReport;
pub type HullRunChainHullDpQuadCleanScratch = HullRunChainHullDpQuadScratch;

pub struct HullRunChainHullDpQuadCleaner {
    finder: HullRunChainHullDpQuadFinder,
}

#[derive(Debug)]
pub struct HullRowSpanBoundaryPointCollectArgs<'a, S> {
    pub row_spans: &'a [S],
    pub run_next: &'a [usize],
    pub run_head: usize,
    pub no_run: usize,
    pub touched_row_count: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HullRowSpanBoundaryPointCollectConfig {
    pub max_sampled_rows: usize,
    pub include_bottom_points: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HullRowSpanBoundaryPointCollectReport {
    pub visited_rows: usize,
    pub sampled_rows: usize,
    pub point_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HullRowSpanBoundaryPointCollectScratch {
    sampler: ContourTouchedRowSampleScratch,
}

pub struct HullRowSpanBoundaryPointCollector {
    config: HullRowSpanBoundaryPointCollectConfig,
}

#[derive(Debug)]
pub struct HullRowSpanChainBoundaryExtremaRebuildArgs<'a, S> {
    pub roots: &'a [usize],
    pub no_span: usize,
    pub run_heads: &'a [usize],
    pub run_next: &'a [usize],
    pub row_spans: &'a [S],
    pub frame_width: usize,
    pub frame_height: usize,
    pub min_sum: &'a mut [i32],
    pub max_sum: &'a mut [i32],
    pub min_diff: &'a mut [i32],
    pub max_diff: &'a mut [i32],
    pub min_sum_point: &'a mut [PointI],
    pub max_sum_point: &'a mut [PointI],
    pub min_diff_point: &'a mut [PointI],
    pub max_diff_point: &'a mut [PointI],
    pub points_seen: &'a mut [usize],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HullRowSpanChainBoundaryExtremaRebuildConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HullRowSpanChainBoundaryExtremaRebuildReport {
    pub root_count: usize,
    pub skipped_root_count: usize,
    pub visited_span_count: usize,
    pub updated_span_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HullRowSpanChainBoundaryExtremaRebuildScratch;

pub struct HullRowSpanChainBoundaryExtremaRebuilder {
    config: HullRowSpanChainBoundaryExtremaRebuildConfig,
}

pub type HullRowSpanChainBoundaryExtremaRebuildCleanArgs<'a, S> =
    HullRowSpanChainBoundaryExtremaRebuildArgs<'a, S>;
pub type HullRowSpanChainBoundaryExtremaRebuildCleanConfig =
    HullRowSpanChainBoundaryExtremaRebuildConfig;
pub type HullRowSpanChainBoundaryExtremaRebuildCleanReport =
    HullRowSpanChainBoundaryExtremaRebuildReport;
pub type HullRowSpanChainBoundaryExtremaRebuildCleanScratch =
    HullRowSpanChainBoundaryExtremaRebuildScratch;

pub struct HullRowSpanChainBoundaryExtremaRebuildCleaner {
    rebuilder: HullRowSpanChainBoundaryExtremaRebuilder,
}

pub struct HullRowSpanChainRoiBoundaryExtremaBatchArgs<'a, S> {
    pub run_head: usize,
    pub no_span: usize,
    pub run_next: &'a [usize],
    pub row_spans: &'a [S],
    pub bbox: HalfOpenBoxU,
    pub rois: &'a [HalfOpenBoxU],
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HullRowSpanChainRoiBoundaryExtremaBatchConfig {
    pub min_roi_intersection_area: usize,
}

impl Default for HullRowSpanChainRoiBoundaryExtremaBatchConfig {
    fn default() -> Self {
        Self {
            min_roi_intersection_area: 256,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HullRowSpanChainRoiBoundaryExtremaBatchReport {
    pub roi_count: usize,
    pub visited_span_count: usize,
    pub quad_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HullRowSpanChainRoiBoundaryExtremaBatchScratch;

pub struct HullRowSpanChainRoiBoundaryExtremaBatchFinder {
    config: HullRowSpanChainRoiBoundaryExtremaBatchConfig,
}

#[derive(Debug)]
pub struct RowExtentBoundaryPointCollectArgs<'a> {
    pub rows: &'a [usize],
    pub row_x0: &'a [usize],
    pub row_x1: &'a [usize],
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RowExtentBoundaryPointCollectConfig {
    pub max_sampled_rows: usize,
    pub include_bottom_points: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RowExtentBoundaryPointCollectReport {
    pub visited_rows: usize,
    pub sampled_rows: usize,
    pub point_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RowExtentBoundaryPointCollectScratch {
    sampler: ContourTouchedRowSampleScratch,
}

pub struct RowExtentBoundaryPointCollector {
    config: RowExtentBoundaryPointCollectConfig,
}

#[derive(Debug)]
pub struct RowExtentHullDpQuadArgs<'a> {
    pub rows: &'a [usize],
    pub row_x0: &'a [usize],
    pub row_x1: &'a [usize],
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RowExtentHullDpQuadConfig {
    pub boundary_points: RowExtentBoundaryPointCollectConfig,
    pub hull_dp: BoundaryPointsHullDpQuadConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RowExtentHullDpQuadReport {
    pub quad: Option<ContourExtremaQuad>,
    pub visited_rows: usize,
    pub sampled_rows: usize,
    pub boundary_points: usize,
}

#[derive(Default)]
pub struct RowExtentHullDpQuadScratch {
    boundary_points: Vec<PointI>,
    boundary_point_collect: RowExtentBoundaryPointCollectScratch,
    hull_dp_quad: BoundaryPointsHullDpQuadScratch,
}

pub struct RowExtentHullDpQuadFinder {
    config: RowExtentHullDpQuadConfig,
}

pub type RowExtentHullDpQuadCleanArgs<'a> = RowExtentHullDpQuadArgs<'a>;
pub type RowExtentHullDpQuadCleanConfig = RowExtentHullDpQuadConfig;
pub type RowExtentHullDpQuadCleanReport = RowExtentHullDpQuadReport;
pub type RowExtentHullDpQuadCleanScratch = RowExtentHullDpQuadScratch;

#[derive(Debug)]
pub struct BoundaryPointsHullDpQuadArgs<'a> {
    pub points: &'a [PointI],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundaryPointsHullDpQuadConfig {
    pub douglas_peucker: DouglasPeuckerConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BoundaryPointsHullDpQuadReport {
    pub quad: Option<ContourExtremaQuad>,
}

#[derive(Default)]
pub struct BoundaryPointsHullDpQuadScratch {
    boundary_points: Vec<PointI>,
    hull: ConvexHullScratch,
    hull_points: Vec<PointI>,
    douglas_peucker: DouglasPeuckerQuadScratch,
}

pub struct BoundaryPointsHullDpQuadFinder {
    config: BoundaryPointsHullDpQuadConfig,
}

#[derive(Debug)]
pub struct HullRowSpanChainHullDpQuadCollectArgs<'a, S> {
    pub roots: &'a [usize],
    pub active_roots: Option<&'a [u8]>,
    pub no_span: usize,
    pub row_spans: &'a [S],
    pub run_next: &'a [usize],
    pub run_heads: &'a [usize],
    pub span_counts: &'a [usize],
    pub component_x0: &'a [usize],
    pub component_y0: &'a [usize],
    pub component_x1: &'a [usize],
    pub component_y1: &'a [usize],
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HullRowSpanChainHullDpQuadCollectConfig {
    pub row_points: usize,
    pub row4_max_rows: usize,
    pub max_sampled_rows: usize,
    pub large_area: usize,
    pub large_max_rows: usize,
    pub include_extrema_quad: bool,
    pub skip_hull_dp: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HullRowSpanChainHullDpQuadCollectReport {
    pub components: usize,
    pub quads: usize,
    pub boundary_points: usize,
}

#[derive(Default)]
pub struct HullRowSpanChainHullDpQuadCollectScratch {
    boundary_points: Vec<PointI>,
    boundary_point_collect: HullRowSpanBoundaryPointCollectScratch,
    hull_dp_quad: BoundaryPointsHullDpQuadScratch,
}

pub struct HullRowSpanChainHullDpQuadCollector {
    config: HullRowSpanChainHullDpQuadCollectConfig,
}

pub type HullRowSpanChainHullDpQuadCollectCleanArgs<'a, S> =
    HullRowSpanChainHullDpQuadCollectArgs<'a, S>;
pub type HullRowSpanChainHullDpQuadCollectCleanConfig = HullRowSpanChainHullDpQuadCollectConfig;
pub type HullRowSpanChainHullDpQuadCollectCleanReport = HullRowSpanChainHullDpQuadCollectReport;
pub type HullRowSpanChainHullDpQuadCollectCleanScratch = HullRowSpanChainHullDpQuadCollectScratch;

pub struct HullRowSpanChainHullDpQuadCollectCleaner {
    collector: HullRowSpanChainHullDpQuadCollector,
}

#[derive(Debug)]
pub struct HullRowSpanChainHullDpQuadGateArgs<'a, S> {
    pub collect: HullRowSpanChainHullDpQuadCollectArgs<'a, S>,
    pub frame_width: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HullRowSpanChainHullDpQuadGateConfig {
    pub collect: HullRowSpanChainHullDpQuadCollectConfig,
    pub union_gate: HullDpUnionQuadGateConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HullRowSpanChainHullDpQuadGateReport {
    pub components: usize,
    pub candidates: usize,
    pub accepted: usize,
    pub boundary_points: usize,
}

#[derive(Default)]
pub struct HullRowSpanChainHullDpQuadGateScratch {
    collect: HullRowSpanChainHullDpQuadCollectScratch,
    union_gate: HullDpUnionQuadGateScratch,
    candidates: Vec<ContourExtremaQuad>,
}

pub struct HullRowSpanChainHullDpQuadGateCleaner {
    config: HullRowSpanChainHullDpQuadGateConfig,
}

pub type HullRowSpanChainHullDpQuadGateCleanArgs<'a, S> = HullRowSpanChainHullDpQuadGateArgs<'a, S>;
pub type HullRowSpanChainHullDpQuadGateCleanConfig = HullRowSpanChainHullDpQuadGateConfig;
pub type HullRowSpanChainHullDpQuadGateCleanReport = HullRowSpanChainHullDpQuadGateReport;
pub type HullRowSpanChainHullDpQuadGateCleanScratch = HullRowSpanChainHullDpQuadGateScratch;

#[derive(Debug)]
pub struct ScaledRunChainBoundaryPointCollectArgs<'a, R> {
    pub run_head: usize,
    pub no_run: usize,
    pub run_next: &'a [usize],
    pub runs: &'a [R],
    pub row_start: usize,
    pub touched_row_count: usize,
    pub scale: usize,
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScaledRunChainBoundaryPointCollectConfig {
    pub max_sampled_rows: usize,
    pub include_bottom_points: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScaledRunChainBoundaryPointCollectReport {
    pub visited_runs: usize,
    pub sampled_runs: usize,
    pub point_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScaledRunChainBoundaryPointCollectScratch;

pub struct ScaledRunChainBoundaryPointCollector {
    config: ScaledRunChainBoundaryPointCollectConfig,
}

#[derive(Debug)]
pub struct ScaledRunChainHullDpQuadArgs<'a, R> {
    pub run_head: usize,
    pub no_run: usize,
    pub run_next: &'a [usize],
    pub runs: &'a [R],
    pub row_start: usize,
    pub touched_row_count: usize,
    pub scale: usize,
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScaledRunChainHullDpQuadConfig {
    pub boundary_points: ScaledRunChainBoundaryPointCollectConfig,
    pub hull_dp: BoundaryPointsHullDpQuadConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScaledRunChainHullDpQuadReport {
    pub quad: Option<ContourExtremaQuad>,
    pub visited_runs: usize,
    pub sampled_runs: usize,
    pub boundary_points: usize,
}

#[derive(Default)]
pub struct ScaledRunChainHullDpQuadScratch {
    boundary_points: Vec<PointI>,
    boundary_point_collect: ScaledRunChainBoundaryPointCollectScratch,
    hull_dp_quad: BoundaryPointsHullDpQuadScratch,
}

pub struct ScaledRunChainHullDpQuadFinder {
    config: ScaledRunChainHullDpQuadConfig,
}

pub type ScaledRunChainHullDpQuadCleanArgs<'a, R> = ScaledRunChainHullDpQuadArgs<'a, R>;
pub type ScaledRunChainHullDpQuadCleanConfig = ScaledRunChainHullDpQuadConfig;
pub type ScaledRunChainHullDpQuadCleanReport = ScaledRunChainHullDpQuadReport;
pub type ScaledRunChainHullDpQuadCleanScratch = ScaledRunChainHullDpQuadScratch;

impl HullRowSpanChainAppender {
    pub fn new(config: HullRowSpanChainAppendConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HullRowSpanChainAppendConfig {
        self.config
    }

    pub fn append<S: HullRowSpanChainEntry>(
        &self,
        args: HullRowSpanChainAppendArgs<'_, S>,
        _scratch: &mut HullRowSpanChainAppendScratch,
    ) -> HullRowSpanChainAppendReport {
        let no_span = usize::MAX;
        if args.x0 >= args.x1
            || args.y >= args.frame_height
            || args.root >= args.run_heads.len()
            || args.root >= args.run_tails.len()
            || args.root >= args.span_counts.len()
        {
            return HullRowSpanChainAppendReport::default();
        }

        let min_x = args.x0 as i32;
        let max_x = args.x1 as i32;
        let tail = args.run_tails[args.root];
        if tail != no_span && tail < args.row_spans.len() && args.row_spans[tail].y() == args.y {
            let span = &mut args.row_spans[tail];
            span.set_min_x(span.min_x().min(min_x));
            span.set_max_x(span.max_x().max(max_x));
            return HullRowSpanChainAppendReport {
                appended: false,
                merged_tail: true,
            };
        }

        let span_index = args.row_spans.len();
        args.row_spans
            .push(S::new(args.y, min_x.min(max_x), max_x.max(min_x)));
        if span_index < args.run_next.len() {
            args.run_next[span_index] = no_span;
        } else {
            args.run_next.push(no_span);
        }
        if args.run_heads[args.root] == no_span {
            args.run_heads[args.root] = span_index;
        } else {
            let previous_tail = args.run_tails[args.root];
            if previous_tail < args.run_next.len() {
                args.run_next[previous_tail] = span_index;
            }
        }
        args.run_tails[args.root] = span_index;
        args.span_counts[args.root] = args.span_counts[args.root].saturating_add(1);
        HullRowSpanChainAppendReport {
            appended: true,
            merged_tail: false,
        }
    }
}

impl ClippedHullRowSpanChainAppender {
    pub fn new(config: ClippedHullRowSpanChainAppendConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ClippedHullRowSpanChainAppendConfig {
        self.config
    }

    pub fn append<S: HullRowSpanChainEntry>(
        &self,
        args: ClippedHullRowSpanChainAppendArgs<'_, S>,
        scratch: &mut ClippedHullRowSpanChainAppendScratch,
    ) -> ClippedHullRowSpanChainAppendReport {
        let _ = self.config;
        let x0 = args.x0.min(args.frame_width);
        let x1 = args.x1.min(args.frame_width);
        if x0 >= x1 || args.y >= args.frame_height {
            return HullRowSpanChainAppendReport::default();
        }
        HullRowSpanChainAppender::default().append(
            HullRowSpanChainAppendArgs {
                root: args.root,
                y: args.y,
                x0,
                x1,
                frame_height: args.frame_height,
                run_heads: args.run_heads,
                run_tails: args.run_tails,
                span_counts: args.span_counts,
                run_next: args.run_next,
                row_spans: args.row_spans,
            },
            &mut scratch.append,
        )
    }
}

impl Default for ClippedHullRowSpanChainAppender {
    fn default() -> Self {
        Self::new(ClippedHullRowSpanChainAppendConfig)
    }
}

impl HullRowSpanChainManyAppender {
    pub fn new(config: HullRowSpanChainAppendManyConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HullRowSpanChainAppendManyConfig {
        self.config
    }

    pub fn append<S, I>(
        &self,
        args: HullRowSpanChainAppendManyArgs<'_, S, I>,
        scratch: &mut HullRowSpanChainAppendManyScratch,
    ) -> HullRowSpanChainAppendManyReport
    where
        S: HullRowSpanChainEntry,
        I: IntoIterator<Item = (usize, usize, usize, usize)>,
    {
        let _ = self.config;
        let mut report = HullRowSpanChainAppendManyReport {
            reset_root_count: args.reset_roots.len(),
            ..HullRowSpanChainAppendManyReport::default()
        };
        for root in args.reset_roots.iter().copied() {
            if root < args.run_heads.len() {
                args.run_heads[root] = args.no_span;
            }
            if root < args.run_tails.len() {
                args.run_tails[root] = args.no_span;
            }
            if root < args.span_counts.len() {
                args.span_counts[root] = 0;
            }
        }
        for (root, y, x0, x1) in args.spans {
            report.input_span_count = report.input_span_count.saturating_add(1);
            let append = HullRowSpanChainAppender::default().append(
                HullRowSpanChainAppendArgs {
                    root,
                    y,
                    x0,
                    x1,
                    frame_height: args.frame_height,
                    run_heads: args.run_heads,
                    run_tails: args.run_tails,
                    span_counts: args.span_counts,
                    run_next: args.run_next,
                    row_spans: args.row_spans,
                },
                &mut scratch.append,
            );
            if append.appended {
                report.appended_span_count = report.appended_span_count.saturating_add(1);
            }
            if append.merged_tail {
                report.merged_tail_count = report.merged_tail_count.saturating_add(1);
            }
        }
        report
    }
}

impl Default for HullRowSpanChainManyAppender {
    fn default() -> Self {
        Self::new(HullRowSpanChainAppendManyConfig)
    }
}

impl HullRowSpanChainAppendManyCleaner {
    pub fn new(config: HullRowSpanChainAppendManyCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HullRowSpanChainAppendManyCleanConfig {
        self.config
    }

    pub fn append<S, I>(
        &self,
        args: HullRowSpanChainAppendManyCleanArgs<'_, S, I>,
        scratch: &mut HullRowSpanChainAppendManyCleanScratch,
    ) -> HullRowSpanChainAppendManyCleanReport
    where
        S: HullRowSpanChainEntry,
        I: IntoIterator<Item = (usize, usize, usize, usize)>,
    {
        HullRowSpanChainManyAppender::new(self.config).append(args, scratch)
    }
}

impl Default for HullRowSpanChainAppendManyCleaner {
    fn default() -> Self {
        Self::new(HullRowSpanChainAppendManyConfig)
    }
}

impl BoundaryExtremaHullRowSpanRunAppender {
    pub fn new(config: BoundaryExtremaHullRowSpanRunAppendConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> BoundaryExtremaHullRowSpanRunAppendConfig {
        self.config
    }

    pub fn append<S, I>(
        &self,
        args: BoundaryExtremaHullRowSpanRunAppendArgs<'_, S, I>,
        scratch: &mut BoundaryExtremaHullRowSpanRunAppendScratch,
    ) -> BoundaryExtremaHullRowSpanRunAppendReport
    where
        S: HullRowSpanChainEntry,
        I: IntoIterator<Item = (usize, usize, usize, usize)>,
    {
        let mut report = BoundaryExtremaHullRowSpanRunAppendReport {
            reset_root_count: args.reset_roots.len(),
            ..BoundaryExtremaHullRowSpanRunAppendReport::default()
        };
        for root in args.reset_roots.iter().copied() {
            if self.config.build_extrema && root < args.points_seen.len() {
                args.min_sum[root] = i32::MAX;
                args.max_sum[root] = i32::MIN;
                args.min_diff[root] = i32::MAX;
                args.max_diff[root] = i32::MIN;
                args.min_sum_point[root] = PointI { x: 0, y: 0 };
                args.max_sum_point[root] = PointI { x: 0, y: 0 };
                args.min_diff_point[root] = PointI { x: 0, y: 0 };
                args.max_diff_point[root] = PointI { x: 0, y: 0 };
                args.points_seen[root] = 0;
            }
            if self.config.build_hull_spans
                && root < args.run_heads.len()
                && root < args.run_tails.len()
                && root < args.span_counts.len()
            {
                args.run_heads[root] = args.no_span;
                args.run_tails[root] = args.no_span;
                args.span_counts[root] = 0;
            }
        }
        for (root, y, x0, x1) in args.spans {
            report.input_span_count = report.input_span_count.saturating_add(1);
            if self.config.build_extrema {
                let update = ClippedBoundaryExtremaRunUpdater::default().update(
                    ClippedBoundaryExtremaRunUpdateArgs {
                        root,
                        y,
                        x0,
                        x1,
                        frame_width: args.frame_width,
                        frame_height: args.frame_height,
                        min_sum: &mut *args.min_sum,
                        max_sum: &mut *args.max_sum,
                        min_diff: &mut *args.min_diff,
                        max_diff: &mut *args.max_diff,
                        min_sum_point: &mut *args.min_sum_point,
                        max_sum_point: &mut *args.max_sum_point,
                        min_diff_point: &mut *args.min_diff_point,
                        max_diff_point: &mut *args.max_diff_point,
                        points_seen: &mut *args.points_seen,
                    },
                    &mut scratch.extrema_update,
                );
                if update.updated {
                    report.extrema_update_count = report.extrema_update_count.saturating_add(1);
                }
            }
            if self.config.build_hull_spans {
                let append = HullRowSpanChainAppender::default().append(
                    HullRowSpanChainAppendArgs {
                        root,
                        y,
                        x0,
                        x1,
                        frame_height: args.frame_height,
                        run_heads: &mut *args.run_heads,
                        run_tails: &mut *args.run_tails,
                        span_counts: &mut *args.span_counts,
                        run_next: &mut *args.run_next,
                        row_spans: &mut *args.row_spans,
                    },
                    &mut scratch.hull_append,
                );
                if append.appended {
                    report.appended_span_count = report.appended_span_count.saturating_add(1);
                }
                if append.merged_tail {
                    report.merged_tail_count = report.merged_tail_count.saturating_add(1);
                }
            }
        }
        report
    }
}

impl Default for BoundaryExtremaHullRowSpanRunAppender {
    fn default() -> Self {
        Self::new(BoundaryExtremaHullRowSpanRunAppendConfig::default())
    }
}

impl BoundaryExtremaHullRowSpanRunAppendCleaner {
    pub fn new(config: BoundaryExtremaHullRowSpanRunAppendCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> BoundaryExtremaHullRowSpanRunAppendCleanConfig {
        self.config
    }

    pub fn append<S, I>(
        &self,
        args: BoundaryExtremaHullRowSpanRunAppendCleanArgs<'_, S, I>,
        scratch: &mut BoundaryExtremaHullRowSpanRunAppendCleanScratch,
    ) -> BoundaryExtremaHullRowSpanRunAppendCleanReport
    where
        S: HullRowSpanChainEntry,
        I: IntoIterator<Item = (usize, usize, usize, usize)>,
    {
        BoundaryExtremaHullRowSpanRunAppender::new(self.config).append(args, scratch)
    }
}

impl Default for BoundaryExtremaHullRowSpanRunAppendCleaner {
    fn default() -> Self {
        Self::new(BoundaryExtremaHullRowSpanRunAppendCleanConfig::default())
    }
}

impl ClippedBoundaryExtremaRunUpdater {
    pub fn new(config: ClippedBoundaryExtremaRunUpdateConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ClippedBoundaryExtremaRunUpdateConfig {
        self.config
    }

    pub fn update(
        &self,
        args: ClippedBoundaryExtremaRunUpdateArgs<'_>,
        _scratch: &mut ClippedBoundaryExtremaRunUpdateScratch,
    ) -> ClippedBoundaryExtremaRunUpdateReport {
        let _ = self.config;
        let root = args.root;
        if root >= args.min_sum.len()
            || root >= args.max_sum.len()
            || root >= args.min_diff.len()
            || root >= args.max_diff.len()
            || root >= args.min_sum_point.len()
            || root >= args.max_sum_point.len()
            || root >= args.min_diff_point.len()
            || root >= args.max_diff_point.len()
            || root >= args.points_seen.len()
        {
            return ClippedBoundaryExtremaRunUpdateReport::default();
        }
        let x0 = args.x0.min(args.frame_width);
        let x1 = args.x1.min(args.frame_width);
        if x0 >= x1 || args.y >= args.frame_height {
            return ClippedBoundaryExtremaRunUpdateReport::default();
        }
        update_boundary_extrema_run_slots(
            args.y,
            x0,
            x1,
            args.frame_height,
            &mut args.min_sum[root],
            &mut args.max_sum[root],
            &mut args.min_diff[root],
            &mut args.max_diff[root],
            &mut args.min_sum_point[root],
            &mut args.max_sum_point[root],
            &mut args.min_diff_point[root],
            &mut args.max_diff_point[root],
            &mut args.points_seen[root],
        );
        ClippedBoundaryExtremaRunUpdateReport { updated: true }
    }
}

impl Default for ClippedBoundaryExtremaRunUpdater {
    fn default() -> Self {
        Self::new(ClippedBoundaryExtremaRunUpdateConfig)
    }
}

impl ActiveHullRunBoundaryExtremaProcessor {
    pub fn new(config: ActiveHullRunBoundaryExtremaConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ActiveHullRunBoundaryExtremaConfig {
        self.config
    }

    pub fn process<R, S>(
        &self,
        mut args: ActiveHullRunBoundaryExtremaArgs<'_, R, S>,
        scratch: &mut ActiveHullRunBoundaryExtremaScratch,
    ) -> ActiveHullRunBoundaryExtremaReport
    where
        R: ComponentRunSpanEntry,
        S: HullRowSpanChainEntry,
    {
        let mut report = ActiveHullRunBoundaryExtremaReport::default();
        if self.config.chain_by_root {
            for &root in args.roots {
                let hull_candidate = args.hull_roots.get(root).copied().unwrap_or(0) != 0;
                let active = args.active_roots.get(root).copied().unwrap_or(0) != 0
                    && !(self.config.skip_extrema_for_hull && hull_candidate);
                if !active && !hull_candidate {
                    continue;
                }
                let mut run_index = args
                    .root_run_heads
                    .get(root)
                    .copied()
                    .unwrap_or(self.config.no_run);
                while run_index != self.config.no_run {
                    if run_index >= args.runs.len() {
                        break;
                    }
                    let run = args.runs[run_index];
                    self.process_one_run(
                        root,
                        run_index,
                        run,
                        active,
                        hull_candidate,
                        &mut args,
                        scratch,
                        &mut report,
                    );
                    run_index = args
                        .root_run_next
                        .get(run_index)
                        .copied()
                        .unwrap_or(self.config.no_run);
                }
            }
        } else {
            for (run_index, run) in args.runs.iter().copied().enumerate() {
                let root = run.component_label();
                let hull_candidate = args.hull_roots.get(root).copied().unwrap_or(0) != 0;
                let active = args.active_roots.get(root).copied().unwrap_or(0) != 0
                    && !(self.config.skip_extrema_for_hull && hull_candidate);
                if !active && !hull_candidate {
                    continue;
                }
                self.process_one_run(
                    root,
                    run_index,
                    run,
                    active,
                    hull_candidate,
                    &mut args,
                    scratch,
                    &mut report,
                );
            }
        }
        report
    }

    pub fn process_rooted_run<S>(
        &self,
        args: ActiveHullRootedRunBoundaryExtremaArgs<'_, S>,
        scratch: &mut ActiveHullRunBoundaryExtremaScratch,
    ) -> ActiveHullRunBoundaryExtremaReport
    where
        S: HullRowSpanChainEntry,
    {
        let mut report = ActiveHullRunBoundaryExtremaReport::default();
        if !args.active && !args.hull_candidate {
            return report;
        }
        report.visited_runs = 1;
        if args.hull_candidate
            && self.row_sample_allows_parts(
                args.root,
                args.y,
                self.config.hull_row_sample,
                args.component_x0,
                args.component_y0,
                args.component_x1,
                args.component_y1,
            )
        {
            report.hull_runs = 1;
            if self.config.build_hull_spans {
                let append = ClippedHullRowSpanChainAppender::default().append(
                    ClippedHullRowSpanChainAppendArgs {
                        root: args.root,
                        y: args.y,
                        x0: args.x0,
                        x1: args.x1,
                        frame_width: args.frame_width,
                        frame_height: args.frame_height,
                        run_heads: args.hull_run_heads,
                        run_tails: args.hull_run_tails,
                        span_counts: args.hull_span_counts,
                        run_next: args.hull_run_next,
                        row_spans: args.hull_row_spans,
                    },
                    &mut scratch.hull_span_append,
                );
                if append.appended {
                    report.hull_linked_runs = 1;
                }
            }
        }
        if args.active
            && self.row_sample_allows_parts(
                args.root,
                args.y,
                self.config.active_row_sample,
                args.component_x0,
                args.component_y0,
                args.component_x1,
                args.component_y1,
            )
        {
            report.active_runs = 1;
            let update = ClippedBoundaryExtremaRunUpdater::default().update(
                ClippedBoundaryExtremaRunUpdateArgs {
                    root: args.root,
                    y: args.y,
                    x0: args.x0,
                    x1: args.x1,
                    frame_width: args.frame_width,
                    frame_height: args.frame_height,
                    min_sum: args.min_sum,
                    max_sum: args.max_sum,
                    min_diff: args.min_diff,
                    max_diff: args.max_diff,
                    min_sum_point: args.min_sum_point,
                    max_sum_point: args.max_sum_point,
                    min_diff_point: args.min_diff_point,
                    max_diff_point: args.max_diff_point,
                    points_seen: args.points_seen,
                },
                &mut scratch.extrema_update,
            );
            if update.updated {
                report.extrema_updates = 1;
            }
        }
        report
    }

    fn process_one_run<R, S>(
        &self,
        root: usize,
        run_index: usize,
        run: R,
        active: bool,
        hull_candidate: bool,
        args: &mut ActiveHullRunBoundaryExtremaArgs<'_, R, S>,
        scratch: &mut ActiveHullRunBoundaryExtremaScratch,
        report: &mut ActiveHullRunBoundaryExtremaReport,
    ) where
        R: ComponentRunSpanEntry,
        S: HullRowSpanChainEntry,
    {
        report.visited_runs = report.visited_runs.saturating_add(1);
        if hull_candidate
            && self.row_sample_allows_parts(
                root,
                run.component_y(),
                self.config.hull_row_sample,
                args.component_x0,
                args.component_y0,
                args.component_x1,
                args.component_y1,
            )
        {
            report.hull_runs = report.hull_runs.saturating_add(1);
            if self.config.build_hull_spans {
                let append = ClippedHullRowSpanChainAppender::default().append(
                    ClippedHullRowSpanChainAppendArgs {
                        root,
                        y: run.component_y(),
                        x0: run.component_x0(),
                        x1: run.component_x1(),
                        frame_width: args.frame_width,
                        frame_height: args.frame_height,
                        run_heads: args.hull_run_heads,
                        run_tails: args.hull_run_tails,
                        span_counts: args.hull_span_counts,
                        run_next: args.hull_run_next,
                        row_spans: args.hull_row_spans,
                    },
                    &mut scratch.hull_span_append,
                );
                if append.appended {
                    report.hull_linked_runs = report.hull_linked_runs.saturating_add(1);
                }
            } else if root < args.hull_run_heads.len()
                && root < args.hull_run_tails.len()
                && run_index < args.hull_run_next.len()
            {
                args.hull_run_next[run_index] = self.config.no_run;
                if args.hull_run_heads[root] == self.config.no_run {
                    args.hull_run_heads[root] = run_index;
                } else {
                    let tail = args.hull_run_tails[root];
                    if tail < args.hull_run_next.len() {
                        args.hull_run_next[tail] = run_index;
                    }
                }
                args.hull_run_tails[root] = run_index;
                report.hull_linked_runs = report.hull_linked_runs.saturating_add(1);
            }
        }
        if active
            && self.row_sample_allows_parts(
                root,
                run.component_y(),
                self.config.active_row_sample,
                args.component_x0,
                args.component_y0,
                args.component_x1,
                args.component_y1,
            )
        {
            report.active_runs = report.active_runs.saturating_add(1);
            let update = ClippedBoundaryExtremaRunUpdater::default().update(
                ClippedBoundaryExtremaRunUpdateArgs {
                    root,
                    y: run.component_y(),
                    x0: run.component_x0(),
                    x1: run.component_x1(),
                    frame_width: args.frame_width,
                    frame_height: args.frame_height,
                    min_sum: args.min_sum,
                    max_sum: args.max_sum,
                    min_diff: args.min_diff,
                    max_diff: args.max_diff,
                    min_sum_point: args.min_sum_point,
                    max_sum_point: args.max_sum_point,
                    min_diff_point: args.min_diff_point,
                    max_diff_point: args.max_diff_point,
                    points_seen: args.points_seen,
                },
                &mut scratch.extrema_update,
            );
            if update.updated {
                report.extrema_updates = report.extrema_updates.saturating_add(1);
            }
        }
    }

    fn row_sample_allows_parts(
        &self,
        root: usize,
        y: usize,
        config: ActiveHullRunBoundaryExtremaRowSampleConfig,
        component_x0: &[usize],
        component_y0: &[usize],
        component_x1: &[usize],
        component_y1: &[usize],
    ) -> bool {
        if !config.enabled {
            return true;
        }
        let (Some(&x0), Some(&y0), Some(&x1), Some(&y1)) = (
            component_x0.get(root),
            component_y0.get(root),
            component_x1.get(root),
            component_y1.get(root),
        ) else {
            return true;
        };
        let bbox_h = y1.saturating_sub(y0);
        if bbox_h <= 1 || bbox_h < config.min_bbox_height {
            return true;
        }
        let bbox_area = x1.saturating_sub(x0).saturating_mul(bbox_h);
        let max_sampled_rows =
            if config.large_area > 0 && config.large_max_rows > 0 && bbox_area >= config.large_area
            {
                config.large_max_rows
            } else {
                config.max_sampled_rows
            };
        if max_sampled_rows == 0 || bbox_h <= max_sampled_rows {
            return true;
        }
        if y <= y0 || y.saturating_add(1) >= y1 {
            return true;
        }
        contour_touched_row_should_sample(
            ContourTouchedRowSampleArgs {
                index: y.saturating_sub(y0),
                total: bbox_h,
            },
            ContourTouchedRowSampleConfig { max_sampled_rows },
        )
    }
}

impl ActiveHullRunBoundaryExtremaCleaner {
    pub fn new(config: ActiveHullRunBoundaryExtremaCleanConfig) -> Self {
        Self {
            processor: ActiveHullRunBoundaryExtremaProcessor::new(config),
        }
    }

    pub fn config(&self) -> ActiveHullRunBoundaryExtremaCleanConfig {
        self.processor.config()
    }

    pub fn process<R, S>(
        &self,
        args: ActiveHullRunBoundaryExtremaCleanArgs<'_, R, S>,
        scratch: &mut ActiveHullRunBoundaryExtremaCleanScratch,
    ) -> ActiveHullRunBoundaryExtremaCleanReport
    where
        R: ComponentRunSpanEntry,
        S: HullRowSpanChainEntry,
    {
        self.processor.process(args, scratch)
    }

    pub fn process_rooted_run<S>(
        &self,
        args: ActiveHullRootedRunBoundaryExtremaCleanArgs<'_, S>,
        scratch: &mut ActiveHullRunBoundaryExtremaCleanScratch,
    ) -> ActiveHullRunBoundaryExtremaCleanReport
    where
        S: HullRowSpanChainEntry,
    {
        self.processor.process_rooted_run(args, scratch)
    }
}

impl ActiveHullRootedRunSpanBoundaryExtremaProcessor {
    pub fn new(config: ActiveHullRootedRunSpanBoundaryExtremaConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ActiveHullRootedRunSpanBoundaryExtremaConfig {
        self.config
    }

    pub fn process<R, S>(
        &self,
        args: ActiveHullRootedRunSpanBoundaryExtremaArgs<'_, R, S>,
        scratch: &mut ActiveHullRootedRunSpanBoundaryExtremaScratch,
    ) -> ActiveHullRootedRunSpanBoundaryExtremaReport
    where
        R: ActiveHullRootedRunSpanEntry,
        S: HullRowSpanChainEntry,
    {
        let mut report = ActiveHullRootedRunSpanBoundaryExtremaReport {
            visited_spans: args.spans.len(),
            ..ActiveHullRootedRunSpanBoundaryExtremaReport::default()
        };
        let rooted = ActiveHullRunBoundaryExtremaProcessor::new(self.config);
        for span in args.spans.iter().copied() {
            let run_report = rooted.process_rooted_run(
                ActiveHullRootedRunBoundaryExtremaArgs {
                    root: span.root(),
                    y: span.y(),
                    x0: span.x0(),
                    x1: span.x1(),
                    active: args.active,
                    hull_candidate: span.include_hull(),
                    component_x0: args.component_x0,
                    component_y0: args.component_y0,
                    component_x1: args.component_x1,
                    component_y1: args.component_y1,
                    frame_width: args.frame_width,
                    frame_height: args.frame_height,
                    min_sum: &mut *args.min_sum,
                    max_sum: &mut *args.max_sum,
                    min_diff: &mut *args.min_diff,
                    max_diff: &mut *args.max_diff,
                    min_sum_point: &mut *args.min_sum_point,
                    max_sum_point: &mut *args.max_sum_point,
                    min_diff_point: &mut *args.min_diff_point,
                    max_diff_point: &mut *args.max_diff_point,
                    points_seen: &mut *args.points_seen,
                    hull_run_heads: &mut *args.hull_run_heads,
                    hull_run_tails: &mut *args.hull_run_tails,
                    hull_span_counts: &mut *args.hull_span_counts,
                    hull_run_next: &mut *args.hull_run_next,
                    hull_row_spans: &mut *args.hull_row_spans,
                },
                &mut scratch.rooted_run,
            );
            report.run_report.visited_runs = report
                .run_report
                .visited_runs
                .saturating_add(run_report.visited_runs);
            report.run_report.active_runs = report
                .run_report
                .active_runs
                .saturating_add(run_report.active_runs);
            report.run_report.hull_runs = report
                .run_report
                .hull_runs
                .saturating_add(run_report.hull_runs);
            report.run_report.extrema_updates = report
                .run_report
                .extrema_updates
                .saturating_add(run_report.extrema_updates);
            report.run_report.hull_linked_runs = report
                .run_report
                .hull_linked_runs
                .saturating_add(run_report.hull_linked_runs);
        }
        report
    }
}

impl Default for ActiveHullRootedRunSpanBoundaryExtremaProcessor {
    fn default() -> Self {
        Self::new(ActiveHullRootedRunSpanBoundaryExtremaConfig::default())
    }
}

impl ActiveHullRootedRunSpanBoundaryExtremaCleaner {
    pub fn new(config: ActiveHullRootedRunSpanBoundaryExtremaCleanConfig) -> Self {
        Self {
            processor: ActiveHullRootedRunSpanBoundaryExtremaProcessor::new(config),
        }
    }

    pub fn config(&self) -> ActiveHullRootedRunSpanBoundaryExtremaCleanConfig {
        self.processor.config()
    }

    pub fn process<R, S>(
        &self,
        args: ActiveHullRootedRunSpanBoundaryExtremaCleanArgs<'_, R, S>,
        scratch: &mut ActiveHullRootedRunSpanBoundaryExtremaCleanScratch,
    ) -> ActiveHullRootedRunSpanBoundaryExtremaCleanReport
    where
        R: ActiveHullRootedRunSpanEntry,
        S: HullRowSpanChainEntry,
    {
        self.processor.process(args, scratch)
    }
}

impl Default for ActiveHullRootedRunSpanBoundaryExtremaCleaner {
    fn default() -> Self {
        Self::new(ActiveHullRootedRunSpanBoundaryExtremaConfig::default())
    }
}

impl ActiveHullBboxRowRunBoundaryExtremaProcessor {
    pub fn new(config: ActiveHullBboxRowRunBoundaryExtremaConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ActiveHullBboxRowRunBoundaryExtremaConfig {
        self.config
    }

    pub fn process<R, S>(
        &self,
        args: ActiveHullBboxRowRunBoundaryExtremaArgs<'_, R, S>,
        scratch: &mut ActiveHullBboxRowRunBoundaryExtremaScratch,
    ) -> ActiveHullBboxRowRunBoundaryExtremaReport
    where
        R: ComponentRunSpanEntry,
        S: HullRowSpanChainEntry,
    {
        let mut report = ActiveHullBboxRowRunBoundaryExtremaReport {
            visited_roots: args.roots.len(),
            ..ActiveHullBboxRowRunBoundaryExtremaReport::default()
        };
        let rooted = ActiveHullRunBoundaryExtremaProcessor::new(self.config);
        for &root in args.roots {
            if root >= args.hull_roots.len()
                || root >= args.active_roots.len()
                || root >= args.component_y0.len()
                || root >= args.component_y1.len()
            {
                report.skipped_roots = report.skipped_roots.saturating_add(1);
                continue;
            }
            let hull_candidate = args.hull_roots[root] != 0;
            let active = args.active_roots[root] != 0;
            if !hull_candidate && !active {
                continue;
            }
            let y0 = args.component_y0[root].min(args.frame_height);
            let y1 = args.component_y1[root].min(args.frame_height);
            for y in y0..y1 {
                if y.saturating_add(1) >= args.row_offsets.len() {
                    break;
                }
                let row_start = args.row_offsets[y].min(args.runs.len());
                let row_end = args.row_offsets[y + 1].min(args.runs.len());
                for run in args.runs[row_start..row_end].iter().copied() {
                    if run.component_label() != root {
                        continue;
                    }
                    let run_report = rooted.process_rooted_run(
                        ActiveHullRootedRunBoundaryExtremaArgs {
                            root,
                            y: run.component_y(),
                            x0: run.component_x0(),
                            x1: run.component_x1(),
                            active,
                            hull_candidate,
                            component_x0: args.component_x0,
                            component_y0: args.component_y0,
                            component_x1: args.component_x1,
                            component_y1: args.component_y1,
                            frame_width: args.frame_width,
                            frame_height: args.frame_height,
                            min_sum: &mut *args.min_sum,
                            max_sum: &mut *args.max_sum,
                            min_diff: &mut *args.min_diff,
                            max_diff: &mut *args.max_diff,
                            min_sum_point: &mut *args.min_sum_point,
                            max_sum_point: &mut *args.max_sum_point,
                            min_diff_point: &mut *args.min_diff_point,
                            max_diff_point: &mut *args.max_diff_point,
                            points_seen: &mut *args.points_seen,
                            hull_run_heads: &mut *args.hull_run_heads,
                            hull_run_tails: &mut *args.hull_run_tails,
                            hull_span_counts: &mut *args.hull_span_counts,
                            hull_run_next: &mut *args.hull_run_next,
                            hull_row_spans: &mut *args.hull_row_spans,
                        },
                        &mut scratch.rooted_run,
                    );
                    report.run_report.visited_runs = report
                        .run_report
                        .visited_runs
                        .saturating_add(run_report.visited_runs);
                    report.run_report.active_runs = report
                        .run_report
                        .active_runs
                        .saturating_add(run_report.active_runs);
                    report.run_report.hull_runs = report
                        .run_report
                        .hull_runs
                        .saturating_add(run_report.hull_runs);
                    report.run_report.extrema_updates = report
                        .run_report
                        .extrema_updates
                        .saturating_add(run_report.extrema_updates);
                    report.run_report.hull_linked_runs = report
                        .run_report
                        .hull_linked_runs
                        .saturating_add(run_report.hull_linked_runs);
                }
            }
        }
        report
    }
}

impl Default for ActiveHullBboxRowRunBoundaryExtremaProcessor {
    fn default() -> Self {
        Self::new(ActiveHullBboxRowRunBoundaryExtremaConfig::default())
    }
}

impl ActiveHullBboxRowRunBoundaryExtremaCleaner {
    pub fn new(config: ActiveHullBboxRowRunBoundaryExtremaCleanConfig) -> Self {
        Self {
            processor: ActiveHullBboxRowRunBoundaryExtremaProcessor::new(config),
        }
    }

    pub fn config(&self) -> ActiveHullBboxRowRunBoundaryExtremaCleanConfig {
        self.processor.config()
    }

    pub fn process<R, S>(
        &self,
        args: ActiveHullBboxRowRunBoundaryExtremaCleanArgs<'_, R, S>,
        scratch: &mut ActiveHullBboxRowRunBoundaryExtremaCleanScratch,
    ) -> ActiveHullBboxRowRunBoundaryExtremaCleanReport
    where
        R: ComponentRunSpanEntry,
        S: HullRowSpanChainEntry,
    {
        self.processor.process(args, scratch)
    }
}

impl Default for ActiveHullBboxRowRunBoundaryExtremaCleaner {
    fn default() -> Self {
        Self::new(ActiveHullBboxRowRunBoundaryExtremaConfig::default())
    }
}

impl ActiveHullRunBoundaryExtremaProcessSelector {
    pub fn new(config: ActiveHullRunBoundaryExtremaProcessSelectConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ActiveHullRunBoundaryExtremaProcessSelectConfig {
        self.config
    }

    pub fn process<C, F, S>(
        &self,
        args: ActiveHullRunBoundaryExtremaProcessSelectArgs<'_, C, F, S>,
        scratch: &mut ActiveHullRunBoundaryExtremaProcessSelectScratch,
    ) -> ActiveHullRunBoundaryExtremaProcessSelectReport
    where
        C: ComponentRunSpanEntry,
        F: ComponentRunSpanEntry,
        S: HullRowSpanChainEntry,
    {
        if self.config.prebuilt_current_geom {
            return ActiveHullRunBoundaryExtremaProcessSelectReport {
                mode: ActiveHullRunBoundaryExtremaProcessMode::SkippedPrebuilt,
                ..ActiveHullRunBoundaryExtremaProcessSelectReport::default()
            };
        }

        let run_config = |chain_by_root| ActiveHullRunBoundaryExtremaConfig {
            chain_by_root,
            build_hull_spans: true,
            skip_extrema_for_hull: false,
            no_run: self.config.no_run,
            hull_row_sample: self.config.hull_row_sample,
            active_row_sample: self.config.active_row_sample,
        };

        if !self.config.process_by_bbox_rows {
            if self.config.chain_runs || self.config.prebuilt_current_chains {
                let run_report = ActiveHullRunBoundaryExtremaProcessor::new(run_config(true))
                    .process(
                        ActiveHullRunBoundaryExtremaArgs {
                            roots: args.roots,
                            runs: args.cc_runs,
                            active_roots: args.active_roots,
                            hull_roots: args.hull_roots,
                            root_run_heads: args.root_run_heads,
                            root_run_next: args.root_run_next,
                            component_x0: args.component_x0,
                            component_y0: args.component_y0,
                            component_x1: args.component_x1,
                            component_y1: args.component_y1,
                            frame_width: args.frame_width,
                            frame_height: args.frame_height,
                            min_sum: args.min_sum,
                            max_sum: args.max_sum,
                            min_diff: args.min_diff,
                            max_diff: args.max_diff,
                            min_sum_point: args.min_sum_point,
                            max_sum_point: args.max_sum_point,
                            min_diff_point: args.min_diff_point,
                            max_diff_point: args.max_diff_point,
                            points_seen: args.points_seen,
                            hull_run_heads: args.hull_run_heads,
                            hull_run_tails: args.hull_run_tails,
                            hull_span_counts: args.hull_span_counts,
                            hull_run_next: args.hull_run_next,
                            hull_row_spans: args.hull_row_spans,
                        },
                        &mut scratch.run,
                    );
                return ActiveHullRunBoundaryExtremaProcessSelectReport {
                    mode: ActiveHullRunBoundaryExtremaProcessMode::ChainedCcRuns,
                    run_report,
                    bbox_row_report: None,
                };
            }
            if self.config.scan_cc_runs {
                let run_report = ActiveHullRunBoundaryExtremaProcessor::new(run_config(false))
                    .process(
                        ActiveHullRunBoundaryExtremaArgs {
                            roots: args.roots,
                            runs: args.cc_runs,
                            active_roots: args.active_roots,
                            hull_roots: args.hull_roots,
                            root_run_heads: &[],
                            root_run_next: &[],
                            component_x0: args.component_x0,
                            component_y0: args.component_y0,
                            component_x1: args.component_x1,
                            component_y1: args.component_y1,
                            frame_width: args.frame_width,
                            frame_height: args.frame_height,
                            min_sum: args.min_sum,
                            max_sum: args.max_sum,
                            min_diff: args.min_diff,
                            max_diff: args.max_diff,
                            min_sum_point: args.min_sum_point,
                            max_sum_point: args.max_sum_point,
                            min_diff_point: args.min_diff_point,
                            max_diff_point: args.max_diff_point,
                            points_seen: args.points_seen,
                            hull_run_heads: args.hull_run_heads,
                            hull_run_tails: args.hull_run_tails,
                            hull_span_counts: args.hull_span_counts,
                            hull_run_next: args.hull_run_next,
                            hull_row_spans: args.hull_row_spans,
                        },
                        &mut scratch.run,
                    );
                return ActiveHullRunBoundaryExtremaProcessSelectReport {
                    mode: ActiveHullRunBoundaryExtremaProcessMode::ScannedCcRuns,
                    run_report,
                    bbox_row_report: None,
                };
            }
            if !self.config.onepass_geom {
                let run_report = ActiveHullRunBoundaryExtremaProcessor::new(run_config(false))
                    .process(
                        ActiveHullRunBoundaryExtremaArgs {
                            roots: args.roots,
                            runs: args.fused_runs,
                            active_roots: args.active_roots,
                            hull_roots: args.hull_roots,
                            root_run_heads: &[],
                            root_run_next: &[],
                            component_x0: args.component_x0,
                            component_y0: args.component_y0,
                            component_x1: args.component_x1,
                            component_y1: args.component_y1,
                            frame_width: args.frame_width,
                            frame_height: args.frame_height,
                            min_sum: args.min_sum,
                            max_sum: args.max_sum,
                            min_diff: args.min_diff,
                            max_diff: args.max_diff,
                            min_sum_point: args.min_sum_point,
                            max_sum_point: args.max_sum_point,
                            min_diff_point: args.min_diff_point,
                            max_diff_point: args.max_diff_point,
                            points_seen: args.points_seen,
                            hull_run_heads: args.hull_run_heads,
                            hull_run_tails: args.hull_run_tails,
                            hull_span_counts: args.hull_span_counts,
                            hull_run_next: args.hull_run_next,
                            hull_row_spans: args.hull_row_spans,
                        },
                        &mut scratch.run,
                    );
                return ActiveHullRunBoundaryExtremaProcessSelectReport {
                    mode: ActiveHullRunBoundaryExtremaProcessMode::ScannedFusedRuns,
                    run_report,
                    bbox_row_report: None,
                };
            }
            return ActiveHullRunBoundaryExtremaProcessSelectReport {
                mode: ActiveHullRunBoundaryExtremaProcessMode::SkippedOnepass,
                ..ActiveHullRunBoundaryExtremaProcessSelectReport::default()
            };
        }

        let bbox_row_report = ActiveHullBboxRowRunBoundaryExtremaProcessor::new(run_config(false))
            .process(
                ActiveHullBboxRowRunBoundaryExtremaArgs {
                    roots: args.roots,
                    runs: args.cc_runs,
                    row_offsets: args.row_offsets,
                    active_roots: args.active_roots,
                    hull_roots: args.hull_roots,
                    component_x0: args.component_x0,
                    component_y0: args.component_y0,
                    component_x1: args.component_x1,
                    component_y1: args.component_y1,
                    frame_width: args.frame_width,
                    frame_height: args.frame_height,
                    min_sum: args.min_sum,
                    max_sum: args.max_sum,
                    min_diff: args.min_diff,
                    max_diff: args.max_diff,
                    min_sum_point: args.min_sum_point,
                    max_sum_point: args.max_sum_point,
                    min_diff_point: args.min_diff_point,
                    max_diff_point: args.max_diff_point,
                    points_seen: args.points_seen,
                    hull_run_heads: args.hull_run_heads,
                    hull_run_tails: args.hull_run_tails,
                    hull_span_counts: args.hull_span_counts,
                    hull_run_next: args.hull_run_next,
                    hull_row_spans: args.hull_row_spans,
                },
                &mut scratch.bbox_row,
            );
        ActiveHullRunBoundaryExtremaProcessSelectReport {
            mode: ActiveHullRunBoundaryExtremaProcessMode::BboxRowCcRuns,
            run_report: bbox_row_report.run_report,
            bbox_row_report: Some(bbox_row_report),
        }
    }
}

impl Default for ActiveHullRunBoundaryExtremaProcessSelector {
    fn default() -> Self {
        Self::new(ActiveHullRunBoundaryExtremaProcessSelectConfig::default())
    }
}

impl ActiveHullRunBoundaryExtremaProcessSelectCleaner {
    pub fn new(config: ActiveHullRunBoundaryExtremaProcessSelectCleanConfig) -> Self {
        Self {
            selector: ActiveHullRunBoundaryExtremaProcessSelector::new(config),
        }
    }

    pub fn config(&self) -> ActiveHullRunBoundaryExtremaProcessSelectCleanConfig {
        self.selector.config()
    }

    pub fn process<C, F, S>(
        &self,
        args: ActiveHullRunBoundaryExtremaProcessSelectCleanArgs<'_, C, F, S>,
        scratch: &mut ActiveHullRunBoundaryExtremaProcessSelectCleanScratch,
    ) -> ActiveHullRunBoundaryExtremaProcessSelectCleanReport
    where
        C: ComponentRunSpanEntry,
        F: ComponentRunSpanEntry,
        S: HullRowSpanChainEntry,
    {
        self.selector.process(args, scratch)
    }
}

impl Default for ActiveHullRunBoundaryExtremaProcessSelectCleaner {
    fn default() -> Self {
        Self::new(ActiveHullRunBoundaryExtremaProcessSelectConfig::default())
    }
}

impl Default for ActiveHullRunBoundaryExtremaProcessor {
    fn default() -> Self {
        Self::new(ActiveHullRunBoundaryExtremaConfig::default())
    }
}

impl BoundaryExtremaSlotMerger {
    pub fn new(config: BoundaryExtremaSlotMergeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> BoundaryExtremaSlotMergeConfig {
        self.config
    }

    pub fn merge(
        &self,
        args: BoundaryExtremaSlotMergeArgs<'_>,
        _scratch: &mut BoundaryExtremaSlotMergeScratch,
    ) -> BoundaryExtremaSlotMergeReport {
        let _ = self.config;
        let keep = args.keep;
        let drop = args.drop;
        if keep == drop
            || keep >= args.min_sum.len()
            || keep >= args.max_sum.len()
            || keep >= args.min_diff.len()
            || keep >= args.max_diff.len()
            || keep >= args.min_sum_point.len()
            || keep >= args.max_sum_point.len()
            || keep >= args.min_diff_point.len()
            || keep >= args.max_diff_point.len()
            || keep >= args.points_seen.len()
            || drop >= args.min_sum.len()
            || drop >= args.max_sum.len()
            || drop >= args.min_diff.len()
            || drop >= args.max_diff.len()
            || drop >= args.min_sum_point.len()
            || drop >= args.max_sum_point.len()
            || drop >= args.min_diff_point.len()
            || drop >= args.max_diff_point.len()
            || drop >= args.points_seen.len()
        {
            return BoundaryExtremaSlotMergeReport::default();
        }

        let drop_min_sum = args.min_sum[drop];
        let drop_max_sum = args.max_sum[drop];
        let drop_min_diff = args.min_diff[drop];
        let drop_max_diff = args.max_diff[drop];
        let drop_min_sum_point = args.min_sum_point[drop];
        let drop_max_sum_point = args.max_sum_point[drop];
        let drop_min_diff_point = args.min_diff_point[drop];
        let drop_max_diff_point = args.max_diff_point[drop];
        let drop_points_seen = args.points_seen[drop];
        merge_boundary_extrema_slots(
            &mut args.min_sum[keep],
            &mut args.max_sum[keep],
            &mut args.min_diff[keep],
            &mut args.max_diff[keep],
            &mut args.min_sum_point[keep],
            &mut args.max_sum_point[keep],
            &mut args.min_diff_point[keep],
            &mut args.max_diff_point[keep],
            &mut args.points_seen[keep],
            drop_min_sum,
            drop_max_sum,
            drop_min_diff,
            drop_max_diff,
            drop_min_sum_point,
            drop_max_sum_point,
            drop_min_diff_point,
            drop_max_diff_point,
            drop_points_seen,
        );
        args.points_seen[drop] = 0;

        BoundaryExtremaSlotMergeReport { merged: true }
    }
}

impl Default for BoundaryExtremaSlotMerger {
    fn default() -> Self {
        Self::new(BoundaryExtremaSlotMergeConfig)
    }
}

impl BoundaryExtremaSlotMergeCleaner {
    pub fn new(config: BoundaryExtremaSlotMergeCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> BoundaryExtremaSlotMergeCleanConfig {
        self.config
    }

    pub fn merge(
        &self,
        args: BoundaryExtremaSlotMergeCleanArgs<'_>,
        scratch: &mut BoundaryExtremaSlotMergeCleanScratch,
    ) -> BoundaryExtremaSlotMergeCleanReport {
        BoundaryExtremaSlotMerger::new(self.config).merge(args, scratch)
    }
}

impl Default for BoundaryExtremaSlotMergeCleaner {
    fn default() -> Self {
        Self::new(BoundaryExtremaSlotMergeConfig)
    }
}

impl BoundaryExtremaHullRowSpanAppender {
    pub fn new(config: BoundaryExtremaHullRowSpanAppendConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> BoundaryExtremaHullRowSpanAppendConfig {
        self.config
    }

    pub fn append<S: HullRowSpanChainEntry>(
        &self,
        args: BoundaryExtremaHullRowSpanAppendArgs<'_, S>,
        scratch: &mut BoundaryExtremaHullRowSpanAppendScratch,
    ) -> BoundaryExtremaHullRowSpanAppendReport {
        let _ = self.config;
        let root = args.root;
        if root >= args.min_sum.len()
            || root >= args.max_sum.len()
            || root >= args.min_diff.len()
            || root >= args.max_diff.len()
            || root >= args.min_sum_point.len()
            || root >= args.max_sum_point.len()
            || root >= args.min_diff_point.len()
            || root >= args.max_diff_point.len()
            || root >= args.points_seen.len()
            || root >= args.hull_run_heads.len()
            || root >= args.hull_run_tails.len()
            || root >= args.hull_span_counts.len()
        {
            return BoundaryExtremaHullRowSpanAppendReport::default();
        }
        let x0 = args.x0.min(args.frame_width);
        let x1 = args.x1.min(args.frame_width);
        if x0 >= x1 || args.y >= args.frame_height {
            return BoundaryExtremaHullRowSpanAppendReport::default();
        }

        update_boundary_extrema_run_slots(
            args.y,
            x0,
            x1,
            args.frame_height,
            &mut args.min_sum[root],
            &mut args.max_sum[root],
            &mut args.min_diff[root],
            &mut args.max_diff[root],
            &mut args.min_sum_point[root],
            &mut args.max_sum_point[root],
            &mut args.min_diff_point[root],
            &mut args.max_diff_point[root],
            &mut args.points_seen[root],
        );
        let append_report = HullRowSpanChainAppender::default().append(
            HullRowSpanChainAppendArgs {
                root,
                y: args.y,
                x0,
                x1,
                frame_height: args.frame_height,
                run_heads: args.hull_run_heads,
                run_tails: args.hull_run_tails,
                span_counts: args.hull_span_counts,
                run_next: args.hull_run_next,
                row_spans: args.hull_row_spans,
            },
            &mut scratch.hull_append,
        );

        BoundaryExtremaHullRowSpanAppendReport {
            updated: true,
            hull_appended: append_report.appended,
            hull_merged_tail: append_report.merged_tail,
        }
    }
}

impl Default for BoundaryExtremaHullRowSpanAppender {
    fn default() -> Self {
        Self::new(BoundaryExtremaHullRowSpanAppendConfig)
    }
}

impl BoundaryExtremaHullRowSpanAppendCleaner {
    pub fn new(config: BoundaryExtremaHullRowSpanAppendCleanConfig) -> Self {
        Self {
            appender: BoundaryExtremaHullRowSpanAppender::new(config),
        }
    }

    pub fn config(&self) -> BoundaryExtremaHullRowSpanAppendCleanConfig {
        self.appender.config()
    }

    pub fn append<S: HullRowSpanChainEntry>(
        &self,
        args: BoundaryExtremaHullRowSpanAppendCleanArgs<'_, S>,
        scratch: &mut BoundaryExtremaHullRowSpanAppendCleanScratch,
    ) -> BoundaryExtremaHullRowSpanAppendCleanReport {
        self.appender.append(args, scratch)
    }
}

impl Default for BoundaryExtremaHullRowSpanAppendCleaner {
    fn default() -> Self {
        Self::new(BoundaryExtremaHullRowSpanAppendConfig)
    }
}

impl HullRowSpanChainMerger {
    pub fn new(config: HullRowSpanChainMergeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HullRowSpanChainMergeConfig {
        self.config
    }

    pub fn merge<S: HullRowSpanChainEntry>(
        &self,
        args: HullRowSpanChainMergeArgs<'_, S>,
        _scratch: &mut HullRowSpanChainMergeScratch,
    ) -> HullRowSpanChainMergeReport {
        let mut report = HullRowSpanChainMergeReport {
            touched_roots: args.touched_roots.len(),
            ..HullRowSpanChainMergeReport::default()
        };
        let span_offset = args.dst_row_spans.len();
        if !args.src_row_spans.is_empty() {
            args.dst_row_spans.extend_from_slice(args.src_row_spans);
            args.dst_run_next.reserve(args.src_run_next.len());
            for next in args.src_run_next.iter().copied() {
                args.dst_run_next.push(if next == args.no_span {
                    args.no_span
                } else {
                    span_offset.saturating_add(next)
                });
            }
            report.copied_spans = args.src_row_spans.len();
        }

        for root in args.touched_roots.iter().copied() {
            if root >= args.dst_run_heads.len()
                || root >= args.dst_run_tails.len()
                || root >= args.dst_span_counts.len()
                || root >= args.src_run_heads.len()
                || root >= args.src_run_tails.len()
                || root >= args.src_span_counts.len()
            {
                continue;
            }

            let src_head = args.src_run_heads[root];
            if src_head == args.no_span {
                continue;
            }

            let remapped_head = span_offset.saturating_add(src_head);
            if args.dst_run_heads[root] == args.no_span {
                args.dst_run_heads[root] = remapped_head;
            } else {
                let dst_tail = args.dst_run_tails[root];
                if dst_tail < args.dst_run_next.len() {
                    args.dst_run_next[dst_tail] = remapped_head;
                }
            }
            if args.src_run_tails[root] != args.no_span {
                args.dst_run_tails[root] = span_offset.saturating_add(args.src_run_tails[root]);
            }
            args.dst_span_counts[root] =
                args.dst_span_counts[root].saturating_add(args.src_span_counts[root]);
            report.linked_roots = report.linked_roots.saturating_add(1);
        }

        report
    }
}

impl Default for HullRowSpanChainMerger {
    fn default() -> Self {
        Self::new(HullRowSpanChainMergeConfig)
    }
}

impl HullRowSpanChainResetMerger {
    pub fn new(config: HullRowSpanChainResetMergeConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HullRowSpanChainResetMergeConfig {
        self.config
    }

    pub fn merge<S: HullRowSpanChainEntry>(
        &self,
        args: HullRowSpanChainResetMergeArgs<'_, S>,
        scratch: &mut HullRowSpanChainResetMergeScratch,
    ) -> HullRowSpanChainResetMergeReport {
        for root in args.reset_roots.iter().copied() {
            if root < args.dst_run_heads.len() {
                args.dst_run_heads[root] = args.no_span;
            }
            if root < args.dst_run_tails.len() {
                args.dst_run_tails[root] = args.no_span;
            }
            if root < args.dst_span_counts.len() {
                args.dst_span_counts[root] = 0;
            }
        }
        let merge = HullRowSpanChainMerger::new(self.config).merge(
            HullRowSpanChainMergeArgs {
                touched_roots: args.merge_roots,
                no_span: args.no_span,
                src_run_heads: args.src_run_heads,
                src_run_tails: args.src_run_tails,
                src_span_counts: args.src_span_counts,
                src_run_next: args.src_run_next,
                src_row_spans: args.src_row_spans,
                dst_run_heads: args.dst_run_heads,
                dst_run_tails: args.dst_run_tails,
                dst_span_counts: args.dst_span_counts,
                dst_run_next: args.dst_run_next,
                dst_row_spans: args.dst_row_spans,
            },
            &mut scratch.merge,
        );
        HullRowSpanChainResetMergeReport {
            reset_root_count: args.reset_roots.len(),
            touched_roots: merge.touched_roots,
            linked_roots: merge.linked_roots,
            copied_spans: merge.copied_spans,
        }
    }
}

impl Default for HullRowSpanChainResetMerger {
    fn default() -> Self {
        Self::new(HullRowSpanChainResetMergeConfig::default())
    }
}

impl HullRowSpanChainResetMergeCleaner {
    pub fn new(config: HullRowSpanChainResetMergeCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HullRowSpanChainResetMergeCleanConfig {
        self.config
    }

    pub fn merge<S: HullRowSpanChainEntry>(
        &self,
        args: HullRowSpanChainResetMergeCleanArgs<'_, S>,
        scratch: &mut HullRowSpanChainResetMergeCleanScratch,
    ) -> HullRowSpanChainResetMergeCleanReport {
        HullRowSpanChainResetMerger::new(self.config).merge(args, scratch)
    }
}

impl Default for HullRowSpanChainResetMergeCleaner {
    fn default() -> Self {
        Self::new(HullRowSpanChainResetMergeCleanConfig::default())
    }
}

impl HullRowSpanBoundaryPointCollector {
    pub fn new(config: HullRowSpanBoundaryPointCollectConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HullRowSpanBoundaryPointCollectConfig {
        self.config
    }

    pub fn collect_chain_into<S: HullRowSpanChainEntry>(
        &self,
        args: HullRowSpanBoundaryPointCollectArgs<'_, S>,
        scratch: &mut HullRowSpanBoundaryPointCollectScratch,
        dst: &mut Vec<PointI>,
    ) -> HullRowSpanBoundaryPointCollectReport {
        let before = dst.len();
        let mut report = HullRowSpanBoundaryPointCollectReport::default();
        let sampler = ContourTouchedRowSampler::new(ContourTouchedRowSampleConfig {
            max_sampled_rows: self.config.max_sampled_rows,
        });
        sampler.begin(args.touched_row_count, &mut scratch.sampler);

        let mut span_index = args.run_head;
        while span_index != args.no_run && report.visited_rows < args.touched_row_count {
            let Some(span) = args.row_spans.get(span_index).copied() else {
                break;
            };
            if sampler
                .take(report.visited_rows, &mut scratch.sampler)
                .sample
                && span.min_x() < span.max_x()
            {
                let y_top = span.y() as i32;
                dst.push(PointI {
                    x: span.min_x(),
                    y: y_top,
                });
                dst.push(PointI {
                    x: span.max_x(),
                    y: y_top,
                });
                if self.config.include_bottom_points {
                    let y_bottom = span.y().saturating_add(1).min(args.frame_height) as i32;
                    dst.push(PointI {
                        x: span.min_x(),
                        y: y_bottom,
                    });
                    dst.push(PointI {
                        x: span.max_x(),
                        y: y_bottom,
                    });
                }
                report.sampled_rows = report.sampled_rows.saturating_add(1);
            }
            report.visited_rows = report.visited_rows.saturating_add(1);
            span_index = args
                .run_next
                .get(span_index)
                .copied()
                .unwrap_or(args.no_run);
        }

        report.point_count = dst.len().saturating_sub(before);
        report
    }

    pub fn collect_slice_into<S: HullRowSpanChainEntry>(
        &self,
        row_spans: &[S],
        frame_height: usize,
        scratch: &mut HullRowSpanBoundaryPointCollectScratch,
        dst: &mut Vec<PointI>,
    ) -> HullRowSpanBoundaryPointCollectReport {
        let before = dst.len();
        let mut report = HullRowSpanBoundaryPointCollectReport::default();
        let sampler = ContourTouchedRowSampler::new(ContourTouchedRowSampleConfig {
            max_sampled_rows: self.config.max_sampled_rows,
        });
        sampler.begin(row_spans.len(), &mut scratch.sampler);

        for (row_index, span) in row_spans.iter().copied().enumerate() {
            report.visited_rows = report.visited_rows.saturating_add(1);
            if !sampler.take(row_index, &mut scratch.sampler).sample || span.min_x() >= span.max_x()
            {
                continue;
            }
            let y_top = span.y() as i32;
            dst.push(PointI {
                x: span.min_x(),
                y: y_top,
            });
            dst.push(PointI {
                x: span.max_x(),
                y: y_top,
            });
            if self.config.include_bottom_points {
                let y_bottom = span.y().saturating_add(1).min(frame_height) as i32;
                dst.push(PointI {
                    x: span.min_x(),
                    y: y_bottom,
                });
                dst.push(PointI {
                    x: span.max_x(),
                    y: y_bottom,
                });
            }
            report.sampled_rows = report.sampled_rows.saturating_add(1);
        }

        report.point_count = dst.len().saturating_sub(before);
        report
    }
}

impl Default for HullRowSpanBoundaryPointCollector {
    fn default() -> Self {
        Self::new(HullRowSpanBoundaryPointCollectConfig::default())
    }
}

impl HullRowSpanChainBoundaryExtremaRebuilder {
    pub fn new(config: HullRowSpanChainBoundaryExtremaRebuildConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HullRowSpanChainBoundaryExtremaRebuildConfig {
        self.config
    }

    pub fn rebuild<S: HullRowSpanChainEntry>(
        &self,
        args: HullRowSpanChainBoundaryExtremaRebuildArgs<'_, S>,
        _scratch: &mut HullRowSpanChainBoundaryExtremaRebuildScratch,
    ) -> HullRowSpanChainBoundaryExtremaRebuildReport {
        let _ = self.config;
        let mut report = HullRowSpanChainBoundaryExtremaRebuildReport {
            root_count: args.roots.len(),
            ..HullRowSpanChainBoundaryExtremaRebuildReport::default()
        };
        let max_visits = args.row_spans.len();

        for &root in args.roots {
            if root >= args.run_heads.len()
                || root >= args.min_sum.len()
                || root >= args.max_sum.len()
                || root >= args.min_diff.len()
                || root >= args.max_diff.len()
                || root >= args.min_sum_point.len()
                || root >= args.max_sum_point.len()
                || root >= args.min_diff_point.len()
                || root >= args.max_diff_point.len()
                || root >= args.points_seen.len()
            {
                report.skipped_root_count = report.skipped_root_count.saturating_add(1);
                continue;
            }

            reset_boundary_extrema_slots(
                &mut args.min_sum[root],
                &mut args.max_sum[root],
                &mut args.min_diff[root],
                &mut args.max_diff[root],
                &mut args.min_sum_point[root],
                &mut args.max_sum_point[root],
                &mut args.min_diff_point[root],
                &mut args.max_diff_point[root],
                &mut args.points_seen[root],
            );

            let mut span_index = args.run_heads[root];
            let mut visited = 0usize;
            while span_index != args.no_span {
                if visited >= max_visits || span_index >= args.row_spans.len() {
                    break;
                }
                visited = visited.saturating_add(1);
                report.visited_span_count = report.visited_span_count.saturating_add(1);
                let span = args.row_spans[span_index];
                let x0 = (span.min_x().max(0) as usize).min(args.frame_width);
                let x1 = (span.max_x().max(0) as usize).min(args.frame_width);
                if x0 < x1 && span.y() < args.frame_height {
                    update_boundary_extrema_run_slots(
                        span.y(),
                        x0,
                        x1,
                        args.frame_height,
                        &mut args.min_sum[root],
                        &mut args.max_sum[root],
                        &mut args.min_diff[root],
                        &mut args.max_diff[root],
                        &mut args.min_sum_point[root],
                        &mut args.max_sum_point[root],
                        &mut args.min_diff_point[root],
                        &mut args.max_diff_point[root],
                        &mut args.points_seen[root],
                    );
                    report.updated_span_count = report.updated_span_count.saturating_add(1);
                }
                span_index = args
                    .run_next
                    .get(span_index)
                    .copied()
                    .unwrap_or(args.no_span);
            }
        }

        report
    }
}

impl Default for HullRowSpanChainBoundaryExtremaRebuilder {
    fn default() -> Self {
        Self::new(HullRowSpanChainBoundaryExtremaRebuildConfig)
    }
}

impl HullRowSpanChainBoundaryExtremaRebuildCleaner {
    pub fn new(config: HullRowSpanChainBoundaryExtremaRebuildCleanConfig) -> Self {
        Self {
            rebuilder: HullRowSpanChainBoundaryExtremaRebuilder::new(config),
        }
    }

    pub fn config(&self) -> HullRowSpanChainBoundaryExtremaRebuildCleanConfig {
        self.rebuilder.config()
    }

    pub fn rebuild<S: HullRowSpanChainEntry>(
        &self,
        args: HullRowSpanChainBoundaryExtremaRebuildCleanArgs<'_, S>,
        scratch: &mut HullRowSpanChainBoundaryExtremaRebuildCleanScratch,
    ) -> HullRowSpanChainBoundaryExtremaRebuildCleanReport {
        self.rebuilder.rebuild(args, scratch)
    }
}

impl Default for HullRowSpanChainBoundaryExtremaRebuildCleaner {
    fn default() -> Self {
        Self::new(HullRowSpanChainBoundaryExtremaRebuildConfig)
    }
}

impl HullRowSpanChainRoiBoundaryExtremaBatchFinder {
    pub fn new(config: HullRowSpanChainRoiBoundaryExtremaBatchConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HullRowSpanChainRoiBoundaryExtremaBatchConfig {
        self.config
    }

    pub fn find_into<S: HullRowSpanChainEntry>(
        &self,
        args: HullRowSpanChainRoiBoundaryExtremaBatchArgs<'_, S>,
        _scratch: &mut HullRowSpanChainRoiBoundaryExtremaBatchScratch,
        dst: &mut Vec<ContourExtremaQuad>,
    ) -> HullRowSpanChainRoiBoundaryExtremaBatchReport {
        let before = dst.len();
        let mut report = HullRowSpanChainRoiBoundaryExtremaBatchReport {
            roi_count: args.rois.len(),
            ..HullRowSpanChainRoiBoundaryExtremaBatchReport::default()
        };
        let max_visits = args.row_spans.len();

        for roi in args.rois.iter().copied() {
            let x0 = args.bbox.x0.max(roi.x0).min(args.frame_width);
            let y0 = args.bbox.y0.max(roi.y0).min(args.frame_height);
            let x1 = args.bbox.x1.min(roi.x1).min(args.frame_width);
            let y1 = args.bbox.y1.min(roi.y1).min(args.frame_height);
            let intersection_area = x1.saturating_sub(x0).saturating_mul(y1.saturating_sub(y0));
            if x0 >= x1 || y0 >= y1 || intersection_area < self.config.min_roi_intersection_area {
                continue;
            }

            let mut min_sum = i32::MAX;
            let mut max_sum = i32::MIN;
            let mut min_diff = i32::MAX;
            let mut max_diff = i32::MIN;
            let mut min_sum_point = PointI { x: 0, y: 0 };
            let mut max_sum_point = PointI { x: 0, y: 0 };
            let mut min_diff_point = PointI { x: 0, y: 0 };
            let mut max_diff_point = PointI { x: 0, y: 0 };
            let mut points_seen = 0usize;
            let mut visited = 0usize;
            let mut span_index = args.run_head;
            while span_index != args.no_span {
                if visited >= max_visits || span_index >= args.row_spans.len() {
                    break;
                }
                visited = visited.saturating_add(1);
                report.visited_span_count = report.visited_span_count.saturating_add(1);
                let span = args.row_spans[span_index];
                let y = span.y();
                if y >= y0 && y < y1 {
                    let start_x = (span.min_x().max(x0 as i32)) as usize;
                    let end_x = (span.max_x().min(x1 as i32)) as usize;
                    if start_x < end_x {
                        update_boundary_extrema_run_slots(
                            y,
                            start_x,
                            end_x,
                            args.frame_height,
                            &mut min_sum,
                            &mut max_sum,
                            &mut min_diff,
                            &mut max_diff,
                            &mut min_sum_point,
                            &mut max_sum_point,
                            &mut min_diff_point,
                            &mut max_diff_point,
                            &mut points_seen,
                        );
                    }
                }
                span_index = args
                    .run_next
                    .get(span_index)
                    .copied()
                    .unwrap_or(args.no_span);
            }
            if let Some(quad) = boundary_extrema_quad_from_slots(
                min_sum,
                max_sum,
                min_diff,
                max_diff,
                min_sum_point,
                max_sum_point,
                min_diff_point,
                max_diff_point,
                points_seen,
            ) {
                dst.push(quad);
            }
        }

        report.quad_count = dst.len().saturating_sub(before);
        report
    }
}

impl Default for HullRowSpanChainRoiBoundaryExtremaBatchFinder {
    fn default() -> Self {
        Self::new(HullRowSpanChainRoiBoundaryExtremaBatchConfig::default())
    }
}

pub type HullRowSpanChainRoiBoundaryExtremaBatchCleanArgs<'a, S> =
    HullRowSpanChainRoiBoundaryExtremaBatchArgs<'a, S>;
pub type HullRowSpanChainRoiBoundaryExtremaBatchCleanConfig =
    HullRowSpanChainRoiBoundaryExtremaBatchConfig;
pub type HullRowSpanChainRoiBoundaryExtremaBatchCleanReport =
    HullRowSpanChainRoiBoundaryExtremaBatchReport;
pub type HullRowSpanChainRoiBoundaryExtremaBatchCleanScratch =
    HullRowSpanChainRoiBoundaryExtremaBatchScratch;

pub struct HullRowSpanChainRoiBoundaryExtremaBatchCleaner {
    finder: HullRowSpanChainRoiBoundaryExtremaBatchFinder,
}

impl HullRowSpanChainRoiBoundaryExtremaBatchCleaner {
    pub fn new(config: HullRowSpanChainRoiBoundaryExtremaBatchCleanConfig) -> Self {
        Self {
            finder: HullRowSpanChainRoiBoundaryExtremaBatchFinder::new(config),
        }
    }

    pub fn config(&self) -> HullRowSpanChainRoiBoundaryExtremaBatchCleanConfig {
        self.finder.config()
    }

    pub fn find_into<S: HullRowSpanChainEntry>(
        &self,
        args: HullRowSpanChainRoiBoundaryExtremaBatchCleanArgs<'_, S>,
        scratch: &mut HullRowSpanChainRoiBoundaryExtremaBatchCleanScratch,
        dst: &mut Vec<ContourExtremaQuad>,
    ) -> HullRowSpanChainRoiBoundaryExtremaBatchCleanReport {
        self.finder.find_into(args, scratch, dst)
    }
}

impl Default for HullRowSpanChainRoiBoundaryExtremaBatchCleaner {
    fn default() -> Self {
        Self::new(HullRowSpanChainRoiBoundaryExtremaBatchCleanConfig::default())
    }
}

impl RowExtentBoundaryPointCollector {
    pub fn new(config: RowExtentBoundaryPointCollectConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> RowExtentBoundaryPointCollectConfig {
        self.config
    }

    pub fn collect_into(
        &self,
        args: RowExtentBoundaryPointCollectArgs<'_>,
        scratch: &mut RowExtentBoundaryPointCollectScratch,
        dst: &mut Vec<PointI>,
    ) -> RowExtentBoundaryPointCollectReport {
        let before = dst.len();
        let mut report = RowExtentBoundaryPointCollectReport::default();
        let sampler = ContourTouchedRowSampler::new(ContourTouchedRowSampleConfig {
            max_sampled_rows: self.config.max_sampled_rows,
        });
        sampler.begin(args.rows.len(), &mut scratch.sampler);

        for (row_index, y) in args.rows.iter().copied().enumerate() {
            report.visited_rows = report.visited_rows.saturating_add(1);
            if !sampler.take(row_index, &mut scratch.sampler).sample || y >= args.frame_height {
                continue;
            }
            let Some(&x0) = args.row_x0.get(y) else {
                continue;
            };
            let Some(&x1) = args.row_x1.get(y) else {
                continue;
            };
            let sx = x0.min(args.frame_width);
            let ex = x1.min(args.frame_width);
            if sx >= ex {
                continue;
            }
            let y_top = y as i32;
            dst.push(PointI {
                x: sx as i32,
                y: y_top,
            });
            dst.push(PointI {
                x: ex as i32,
                y: y_top,
            });
            if self.config.include_bottom_points {
                let y_bottom = y.saturating_add(1).min(args.frame_height) as i32;
                dst.push(PointI {
                    x: sx as i32,
                    y: y_bottom,
                });
                dst.push(PointI {
                    x: ex as i32,
                    y: y_bottom,
                });
            }
            report.sampled_rows = report.sampled_rows.saturating_add(1);
        }

        report.point_count = dst.len().saturating_sub(before);
        report
    }
}

impl Default for RowExtentBoundaryPointCollector {
    fn default() -> Self {
        Self::new(RowExtentBoundaryPointCollectConfig::default())
    }
}

impl RowExtentHullDpQuadFinder {
    pub fn new(config: RowExtentHullDpQuadConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> RowExtentHullDpQuadConfig {
        self.config
    }

    pub fn find(
        &self,
        args: RowExtentHullDpQuadArgs<'_>,
        scratch: &mut RowExtentHullDpQuadScratch,
    ) -> RowExtentHullDpQuadReport {
        scratch.boundary_points.clear();
        let collect_report = RowExtentBoundaryPointCollector::new(self.config.boundary_points)
            .collect_into(
                RowExtentBoundaryPointCollectArgs {
                    rows: args.rows,
                    row_x0: args.row_x0,
                    row_x1: args.row_x1,
                    frame_width: args.frame_width,
                    frame_height: args.frame_height,
                },
                &mut scratch.boundary_point_collect,
                &mut scratch.boundary_points,
            );
        if scratch.boundary_points.len() < 4 {
            return RowExtentHullDpQuadReport {
                visited_rows: collect_report.visited_rows,
                sampled_rows: collect_report.sampled_rows,
                boundary_points: collect_report.point_count,
                ..RowExtentHullDpQuadReport::default()
            };
        }

        let hull_dp_report = BoundaryPointsHullDpQuadFinder::new(self.config.hull_dp).find(
            BoundaryPointsHullDpQuadArgs {
                points: &scratch.boundary_points,
            },
            &mut scratch.hull_dp_quad,
        );
        RowExtentHullDpQuadReport {
            quad: hull_dp_report.quad,
            visited_rows: collect_report.visited_rows,
            sampled_rows: collect_report.sampled_rows,
            boundary_points: collect_report.point_count,
        }
    }
}

impl Default for RowExtentHullDpQuadFinder {
    fn default() -> Self {
        Self::new(RowExtentHullDpQuadConfig::default())
    }
}

impl ScaledRunChainBoundaryPointCollector {
    pub fn new(config: ScaledRunChainBoundaryPointCollectConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ScaledRunChainBoundaryPointCollectConfig {
        self.config
    }

    pub fn collect_into<R: HullRunSpanEntry>(
        &self,
        args: ScaledRunChainBoundaryPointCollectArgs<'_, R>,
        _scratch: &mut ScaledRunChainBoundaryPointCollectScratch,
        dst: &mut Vec<PointI>,
    ) -> ScaledRunChainBoundaryPointCollectReport {
        let before = dst.len();
        let mut report = ScaledRunChainBoundaryPointCollectReport::default();
        let config = ContourTouchedRowSampleConfig {
            max_sampled_rows: self.config.max_sampled_rows,
        };
        let max_visits = args.runs.len().min(args.run_next.len());
        let mut run_index = args.run_head;
        while run_index != args.no_run && report.visited_runs < max_visits {
            let Some(run) = args.runs.get(run_index).copied() else {
                break;
            };
            report.visited_runs = report.visited_runs.saturating_add(1);
            if contour_touched_row_should_sample(
                ContourTouchedRowSampleArgs {
                    index: run.y().saturating_sub(args.row_start),
                    total: args.touched_row_count,
                },
                config,
            ) {
                let sx = run.x0().saturating_mul(args.scale).min(args.frame_width) as i32;
                let ex = run.x1().saturating_mul(args.scale).min(args.frame_width) as i32;
                let y_top = run.y().saturating_mul(args.scale).min(args.frame_height) as i32;
                let y_bottom = run
                    .y()
                    .saturating_add(1)
                    .saturating_mul(args.scale)
                    .min(args.frame_height) as i32;
                if sx < ex && y_top < y_bottom {
                    dst.push(PointI { x: sx, y: y_top });
                    dst.push(PointI { x: ex, y: y_top });
                    if self.config.include_bottom_points {
                        dst.push(PointI { x: sx, y: y_bottom });
                        dst.push(PointI { x: ex, y: y_bottom });
                    }
                    report.sampled_runs = report.sampled_runs.saturating_add(1);
                }
            }
            run_index = args.run_next.get(run_index).copied().unwrap_or(args.no_run);
        }

        report.point_count = dst.len().saturating_sub(before);
        report
    }
}

impl Default for ScaledRunChainBoundaryPointCollector {
    fn default() -> Self {
        Self::new(ScaledRunChainBoundaryPointCollectConfig::default())
    }
}

impl ScaledRunChainHullDpQuadFinder {
    pub fn new(config: ScaledRunChainHullDpQuadConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ScaledRunChainHullDpQuadConfig {
        self.config
    }

    pub fn find<R: HullRunSpanEntry>(
        &self,
        args: ScaledRunChainHullDpQuadArgs<'_, R>,
        scratch: &mut ScaledRunChainHullDpQuadScratch,
    ) -> ScaledRunChainHullDpQuadReport {
        scratch.boundary_points.clear();
        let collect_report = ScaledRunChainBoundaryPointCollector::new(self.config.boundary_points)
            .collect_into(
                ScaledRunChainBoundaryPointCollectArgs {
                    run_head: args.run_head,
                    no_run: args.no_run,
                    run_next: args.run_next,
                    runs: args.runs,
                    row_start: args.row_start,
                    touched_row_count: args.touched_row_count,
                    scale: args.scale,
                    frame_width: args.frame_width,
                    frame_height: args.frame_height,
                },
                &mut scratch.boundary_point_collect,
                &mut scratch.boundary_points,
            );
        if scratch.boundary_points.len() < 4 {
            return ScaledRunChainHullDpQuadReport {
                visited_runs: collect_report.visited_runs,
                sampled_runs: collect_report.sampled_runs,
                boundary_points: collect_report.point_count,
                ..ScaledRunChainHullDpQuadReport::default()
            };
        }

        let hull_dp_report = BoundaryPointsHullDpQuadFinder::new(self.config.hull_dp).find(
            BoundaryPointsHullDpQuadArgs {
                points: &scratch.boundary_points,
            },
            &mut scratch.hull_dp_quad,
        );
        ScaledRunChainHullDpQuadReport {
            quad: hull_dp_report.quad,
            visited_runs: collect_report.visited_runs,
            sampled_runs: collect_report.sampled_runs,
            boundary_points: collect_report.point_count,
        }
    }
}

impl Default for ScaledRunChainHullDpQuadFinder {
    fn default() -> Self {
        Self::new(ScaledRunChainHullDpQuadConfig::default())
    }
}

impl Default for BoundaryPointsHullDpQuadConfig {
    fn default() -> Self {
        Self {
            douglas_peucker: DouglasPeuckerConfig {
                epsilon: 0.0,
                closed: true,
                epsilon_policy: DouglasPeuckerEpsilonPolicy::PerimeterFraction {
                    fraction: 0.05,
                    min: 1.0,
                },
            },
        }
    }
}

impl BoundaryPointsHullDpQuadFinder {
    pub fn new(config: BoundaryPointsHullDpQuadConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> BoundaryPointsHullDpQuadConfig {
        self.config
    }

    pub fn find(
        &self,
        args: BoundaryPointsHullDpQuadArgs<'_>,
        scratch: &mut BoundaryPointsHullDpQuadScratch,
    ) -> BoundaryPointsHullDpQuadReport {
        if args.points.len() < 4 {
            return BoundaryPointsHullDpQuadReport::default();
        }

        scratch.boundary_points.clear();
        scratch.boundary_points.extend_from_slice(args.points);
        let source_contour = Contour {
            points: core::mem::take(&mut scratch.boundary_points),
        };
        convex_hull_into(&source_contour, &mut scratch.hull, &mut scratch.hull_points);
        scratch.boundary_points = source_contour.points;
        if scratch.hull_points.len() < 4 {
            return BoundaryPointsHullDpQuadReport::default();
        }

        let hull_contour = Contour {
            points: core::mem::take(&mut scratch.hull_points),
        };
        let candidate = approximate_quad_douglas_peucker(
            &hull_contour,
            self.config.douglas_peucker,
            &mut scratch.douglas_peucker,
        );
        scratch.hull_points = hull_contour.points;

        BoundaryPointsHullDpQuadReport {
            quad: candidate.map(|candidate| ContourExtremaQuad {
                corners: candidate.quad.corners.map(|point| PointI {
                    x: point.x.round() as i32,
                    y: point.y.round() as i32,
                }),
            }),
        }
    }
}

impl Default for BoundaryPointsHullDpQuadFinder {
    fn default() -> Self {
        Self::new(BoundaryPointsHullDpQuadConfig::default())
    }
}

impl HullRowSpanChainHullDpQuadCollector {
    pub fn new(config: HullRowSpanChainHullDpQuadCollectConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HullRowSpanChainHullDpQuadCollectConfig {
        self.config
    }

    pub fn collect_into<S: HullRowSpanChainEntry>(
        &self,
        args: HullRowSpanChainHullDpQuadCollectArgs<'_, S>,
        scratch: &mut HullRowSpanChainHullDpQuadCollectScratch,
        dst: &mut Vec<ContourExtremaQuad>,
    ) -> HullRowSpanChainHullDpQuadCollectReport {
        let mut report = HullRowSpanChainHullDpQuadCollectReport::default();
        let hull_dp_quad_finder = BoundaryPointsHullDpQuadFinder::default();

        for &root in args.roots {
            if args
                .active_roots
                .is_some_and(|active| active.get(root).copied().unwrap_or(0) == 0)
            {
                continue;
            }
            let Some(&run_head) = args.run_heads.get(root) else {
                continue;
            };
            if run_head == args.no_span {
                continue;
            }

            let touched_row_count = args.span_counts.get(root).copied().unwrap_or(0);
            scratch.boundary_points.clear();
            let use_row4_points =
                self.config.row_points != 2 && touched_row_count <= self.config.row4_max_rows;
            let bbox_area = component_bbox_area(
                root,
                args.component_x0,
                args.component_y0,
                args.component_x1,
                args.component_y1,
            );
            let max_sampled_rows = if self.config.large_area > 0
                && self.config.large_max_rows > 0
                && bbox_area >= self.config.large_area
            {
                self.config.large_max_rows
            } else {
                self.config.max_sampled_rows
            };

            HullRowSpanBoundaryPointCollector::new(HullRowSpanBoundaryPointCollectConfig {
                max_sampled_rows,
                include_bottom_points: use_row4_points,
            })
            .collect_chain_into(
                HullRowSpanBoundaryPointCollectArgs {
                    row_spans: args.row_spans,
                    run_next: args.run_next,
                    run_head,
                    no_run: args.no_span,
                    touched_row_count,
                    frame_height: args.frame_height,
                },
                &mut scratch.boundary_point_collect,
                &mut scratch.boundary_points,
            );

            if scratch.boundary_points.len() < 4 {
                continue;
            }
            report.components = report.components.saturating_add(1);
            report.boundary_points = report
                .boundary_points
                .saturating_add(scratch.boundary_points.len());

            if self.config.include_extrema_quad {
                if let Some(quad) = contour_extrema_quad_from_points(&scratch.boundary_points) {
                    dst.push(quad);
                    report.quads = report.quads.saturating_add(1);
                }
                if self.config.skip_hull_dp {
                    continue;
                }
            }

            if let Some(quad) = hull_dp_quad_finder
                .find(
                    BoundaryPointsHullDpQuadArgs {
                        points: &scratch.boundary_points,
                    },
                    &mut scratch.hull_dp_quad,
                )
                .quad
            {
                dst.push(quad);
                report.quads = report.quads.saturating_add(1);
            }
        }

        report
    }
}

impl HullRowSpanChainHullDpQuadCollectCleaner {
    pub fn new(config: HullRowSpanChainHullDpQuadCollectCleanConfig) -> Self {
        Self {
            collector: HullRowSpanChainHullDpQuadCollector::new(config),
        }
    }

    pub fn config(&self) -> HullRowSpanChainHullDpQuadCollectCleanConfig {
        self.collector.config()
    }

    pub fn collect_into<S: HullRowSpanChainEntry>(
        &self,
        args: HullRowSpanChainHullDpQuadCollectCleanArgs<'_, S>,
        scratch: &mut HullRowSpanChainHullDpQuadCollectCleanScratch,
        dst: &mut Vec<ContourExtremaQuad>,
    ) -> HullRowSpanChainHullDpQuadCollectCleanReport {
        self.collector.collect_into(args, scratch, dst)
    }
}

impl HullRowSpanChainHullDpQuadGateCleaner {
    pub fn new(config: HullRowSpanChainHullDpQuadGateCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HullRowSpanChainHullDpQuadGateCleanConfig {
        self.config
    }

    pub fn collect_into<S: HullRowSpanChainEntry>(
        &self,
        args: HullRowSpanChainHullDpQuadGateCleanArgs<'_, S>,
        scratch: &mut HullRowSpanChainHullDpQuadGateCleanScratch,
        dst: &mut Vec<ContourExtremaQuad>,
    ) -> HullRowSpanChainHullDpQuadGateCleanReport {
        scratch.candidates.clear();
        let frame_height = args.collect.frame_height;
        let collect_report = HullRowSpanChainHullDpQuadCollector::new(self.config.collect)
            .collect_into(args.collect, &mut scratch.collect, &mut scratch.candidates);
        let gate = HullDpUnionQuadGate::new(self.config.union_gate);
        let mut report = HullRowSpanChainHullDpQuadGateCleanReport {
            components: collect_report.components,
            candidates: scratch.candidates.len(),
            accepted: 0,
            boundary_points: collect_report.boundary_points,
        };

        for quad in scratch.candidates.drain(..) {
            if gate
                .evaluate(
                    HullDpUnionQuadGateArgs {
                        corners: quad.corners,
                        frame_width: args.frame_width,
                        frame_height,
                    },
                    &mut scratch.union_gate,
                )
                .passes
            {
                dst.push(quad);
                report.accepted = report.accepted.saturating_add(1);
            }
        }

        report
    }
}

impl Default for HullRowSpanChainHullDpQuadGateCleaner {
    fn default() -> Self {
        Self::new(HullRowSpanChainHullDpQuadGateCleanConfig::default())
    }
}

impl Default for HullRowSpanChainHullDpQuadCollector {
    fn default() -> Self {
        Self::new(HullRowSpanChainHullDpQuadCollectConfig::default())
    }
}

#[inline]
fn component_bbox_area(
    root: usize,
    x0: &[usize],
    y0: &[usize],
    x1: &[usize],
    y1: &[usize],
) -> usize {
    let (Some(&x0), Some(&y0), Some(&x1), Some(&y1)) =
        (x0.get(root), y0.get(root), x1.get(root), y1.get(root))
    else {
        return 0;
    };
    x1.saturating_sub(x0).saturating_mul(y1.saturating_sub(y0))
}

impl HullRunChainRowSpanCompactor {
    pub fn new(config: HullRunChainRowSpanCompactConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HullRunChainRowSpanCompactConfig {
        self.config
    }

    pub fn compact_into<R: HullRunSpanEntry, S: HullRowSpanChainEntry>(
        &self,
        args: HullRunChainRowSpanCompactArgs<'_, R>,
        _scratch: &mut HullRunChainRowSpanCompactScratch,
        dst: &mut Vec<S>,
    ) -> HullRunChainRowSpanCompactReport {
        let mut report = HullRunChainRowSpanCompactReport::default();
        let mut run_index = args.run_head;
        let mut current_y = usize::MAX;
        let mut current_min_x = 0i32;
        let mut current_max_x = 0i32;
        let max_visits = args.runs.len().min(args.run_next.len());

        while run_index != args.no_run && report.visited_runs < max_visits {
            let Some(run) = args.runs.get(run_index).copied() else {
                break;
            };
            report.visited_runs = report.visited_runs.saturating_add(1);
            let sx = run.x0().min(args.frame_width) as i32;
            let ex = run.x1().min(args.frame_width) as i32;
            let y = run.y();
            if sx < ex && y < args.frame_height {
                if current_y != y {
                    if current_y != usize::MAX {
                        dst.push(S::new(current_y, current_min_x, current_max_x));
                        report.emitted_spans = report.emitted_spans.saturating_add(1);
                    }
                    current_y = y;
                    current_min_x = sx;
                    current_max_x = ex;
                } else {
                    current_min_x = current_min_x.min(sx);
                    current_max_x = current_max_x.max(ex);
                }
            }
            run_index = args.run_next.get(run_index).copied().unwrap_or(args.no_run);
        }

        if current_y != usize::MAX {
            dst.push(S::new(current_y, current_min_x, current_max_x));
            report.emitted_spans = report.emitted_spans.saturating_add(1);
        }

        report
    }
}

impl HullRunChainHullDpQuadFinder {
    pub fn new(config: HullRunChainHullDpQuadConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HullRunChainHullDpQuadConfig {
        self.config
    }

    pub fn find<R: HullRunSpanEntry>(
        &self,
        args: HullRunChainHullDpQuadArgs<'_, R>,
        scratch: &mut HullRunChainHullDpQuadScratch,
    ) -> HullRunChainHullDpQuadReport {
        scratch.row_spans.clear();
        let compact_report = HullRunChainRowSpanCompactor::default().compact_into(
            HullRunChainRowSpanCompactArgs {
                run_head: args.run_head,
                no_run: args.no_run,
                run_next: args.run_next,
                runs: args.runs,
                frame_width: args.frame_width,
                frame_height: args.frame_height,
            },
            &mut scratch.compact,
            &mut scratch.row_spans,
        );
        scratch.boundary_points.clear();
        let use_row4_points = self.config.row_points != 2
            && compact_report.emitted_spans <= self.config.row4_max_rows;
        let collect_report =
            HullRowSpanBoundaryPointCollector::new(HullRowSpanBoundaryPointCollectConfig {
                max_sampled_rows: self.config.max_sampled_rows,
                include_bottom_points: use_row4_points,
            })
            .collect_slice_into(
                &scratch.row_spans,
                args.frame_height,
                &mut scratch.boundary_point_collect,
                &mut scratch.boundary_points,
            );
        if scratch.boundary_points.len() < 4 {
            return HullRunChainHullDpQuadReport {
                visited_runs: compact_report.visited_runs,
                emitted_spans: compact_report.emitted_spans,
                boundary_points: collect_report.point_count,
                ..HullRunChainHullDpQuadReport::default()
            };
        }

        let hull_dp_report = BoundaryPointsHullDpQuadFinder::new(self.config.hull_dp).find(
            BoundaryPointsHullDpQuadArgs {
                points: &scratch.boundary_points,
            },
            &mut scratch.hull_dp_quad,
        );
        HullRunChainHullDpQuadReport {
            quad: hull_dp_report.quad,
            visited_runs: compact_report.visited_runs,
            emitted_spans: compact_report.emitted_spans,
            boundary_points: collect_report.point_count,
        }
    }
}

impl HullRunChainHullDpQuadCleaner {
    pub fn new(config: HullRunChainHullDpQuadCleanConfig) -> Self {
        Self {
            finder: HullRunChainHullDpQuadFinder::new(config),
        }
    }

    pub fn config(&self) -> HullRunChainHullDpQuadCleanConfig {
        self.finder.config()
    }

    pub fn find<R: HullRunSpanEntry>(
        &self,
        args: HullRunChainHullDpQuadCleanArgs<'_, R>,
        scratch: &mut HullRunChainHullDpQuadCleanScratch,
    ) -> HullRunChainHullDpQuadCleanReport {
        self.finder.find(args, scratch)
    }
}

impl Default for HullRunChainHullDpQuadFinder {
    fn default() -> Self {
        Self::new(HullRunChainHullDpQuadConfig::default())
    }
}

impl Default for BoundaryExtremaState {
    fn default() -> Self {
        Self::empty()
    }
}

impl BoundaryExtremaState {
    pub fn empty() -> Self {
        Self {
            min_sum: i32::MAX,
            max_sum: i32::MIN,
            min_diff: i32::MAX,
            max_diff: i32::MIN,
            min_sum_point: PointI { x: 0, y: 0 },
            max_sum_point: PointI { x: 0, y: 0 },
            min_diff_point: PointI { x: 0, y: 0 },
            max_diff_point: PointI { x: 0, y: 0 },
            points_seen: 0,
        }
    }

    pub fn reset(&mut self) {
        *self = Self::empty();
    }

    pub fn update_point(&mut self, point: PointI) {
        self.points_seen = self.points_seen.saturating_add(1);
        let sum = point.x + point.y;
        let diff = point.x - point.y;
        if sum < self.min_sum {
            self.min_sum = sum;
            self.min_sum_point = point;
        }
        if sum > self.max_sum {
            self.max_sum = sum;
            self.max_sum_point = point;
        }
        if diff < self.min_diff {
            self.min_diff = diff;
            self.min_diff_point = point;
        }
        if diff > self.max_diff {
            self.max_diff = diff;
            self.max_diff_point = point;
        }
    }

    pub fn update_run(&mut self, y: usize, x0: usize, x1: usize, frame_height: usize) {
        if x0 >= x1 || y >= frame_height {
            return;
        }
        let sx = x0 as i32;
        let ex = x1 as i32;
        let y_top = y as i32;
        let y_bottom = y.saturating_add(1).min(frame_height) as i32;
        self.points_seen = self.points_seen.saturating_add(4);

        let min_sum = sx + y_top;
        if min_sum < self.min_sum {
            self.min_sum = min_sum;
            self.min_sum_point = PointI { x: sx, y: y_top };
        }
        let max_sum = ex + y_bottom;
        if max_sum > self.max_sum {
            self.max_sum = max_sum;
            self.max_sum_point = PointI { x: ex, y: y_bottom };
        }
        let min_diff = sx - y_bottom;
        if min_diff < self.min_diff {
            self.min_diff = min_diff;
            self.min_diff_point = PointI { x: sx, y: y_bottom };
        }
        let max_diff = ex - y_top;
        if max_diff > self.max_diff {
            self.max_diff = max_diff;
            self.max_diff_point = PointI { x: ex, y: y_top };
        }
    }

    pub fn merge(&mut self, other: Self) {
        if other.min_sum < self.min_sum {
            self.min_sum = other.min_sum;
            self.min_sum_point = other.min_sum_point;
        }
        if other.max_sum > self.max_sum {
            self.max_sum = other.max_sum;
            self.max_sum_point = other.max_sum_point;
        }
        if other.min_diff < self.min_diff {
            self.min_diff = other.min_diff;
            self.min_diff_point = other.min_diff_point;
        }
        if other.max_diff > self.max_diff {
            self.max_diff = other.max_diff;
            self.max_diff_point = other.max_diff_point;
        }
        self.points_seen = self.points_seen.saturating_add(other.points_seen);
    }

    pub fn quad(self) -> Option<ContourExtremaQuad> {
        (self.points_seen >= 4).then_some(ContourExtremaQuad {
            corners: [
                self.min_sum_point,
                self.max_diff_point,
                self.max_sum_point,
                self.min_diff_point,
            ],
        })
    }
}

#[allow(clippy::too_many_arguments)]
pub fn update_boundary_extrema_run_slots(
    y: usize,
    x0: usize,
    x1: usize,
    frame_height: usize,
    min_sum: &mut i32,
    max_sum: &mut i32,
    min_diff: &mut i32,
    max_diff: &mut i32,
    min_sum_point: &mut PointI,
    max_sum_point: &mut PointI,
    min_diff_point: &mut PointI,
    max_diff_point: &mut PointI,
    points_seen: &mut usize,
) {
    let mut state = BoundaryExtremaState {
        min_sum: *min_sum,
        max_sum: *max_sum,
        min_diff: *min_diff,
        max_diff: *max_diff,
        min_sum_point: *min_sum_point,
        max_sum_point: *max_sum_point,
        min_diff_point: *min_diff_point,
        max_diff_point: *max_diff_point,
        points_seen: *points_seen,
    };
    state.update_run(y, x0, x1, frame_height);
    *min_sum = state.min_sum;
    *max_sum = state.max_sum;
    *min_diff = state.min_diff;
    *max_diff = state.max_diff;
    *min_sum_point = state.min_sum_point;
    *max_sum_point = state.max_sum_point;
    *min_diff_point = state.min_diff_point;
    *max_diff_point = state.max_diff_point;
    *points_seen = state.points_seen;
}

#[allow(clippy::too_many_arguments)]
pub fn update_boundary_extrema_point_slots(
    point: PointI,
    min_sum: &mut i32,
    max_sum: &mut i32,
    min_diff: &mut i32,
    max_diff: &mut i32,
    min_sum_point: &mut PointI,
    max_sum_point: &mut PointI,
    min_diff_point: &mut PointI,
    max_diff_point: &mut PointI,
    points_seen: &mut usize,
) {
    let mut state = BoundaryExtremaState {
        min_sum: *min_sum,
        max_sum: *max_sum,
        min_diff: *min_diff,
        max_diff: *max_diff,
        min_sum_point: *min_sum_point,
        max_sum_point: *max_sum_point,
        min_diff_point: *min_diff_point,
        max_diff_point: *max_diff_point,
        points_seen: *points_seen,
    };
    state.update_point(point);
    *min_sum = state.min_sum;
    *max_sum = state.max_sum;
    *min_diff = state.min_diff;
    *max_diff = state.max_diff;
    *min_sum_point = state.min_sum_point;
    *max_sum_point = state.max_sum_point;
    *min_diff_point = state.min_diff_point;
    *max_diff_point = state.max_diff_point;
    *points_seen = state.points_seen;
}

#[allow(clippy::too_many_arguments)]
pub fn reset_boundary_extrema_slots(
    min_sum: &mut i32,
    max_sum: &mut i32,
    min_diff: &mut i32,
    max_diff: &mut i32,
    min_sum_point: &mut PointI,
    max_sum_point: &mut PointI,
    min_diff_point: &mut PointI,
    max_diff_point: &mut PointI,
    points_seen: &mut usize,
) {
    let state = BoundaryExtremaState::empty();
    *min_sum = state.min_sum;
    *max_sum = state.max_sum;
    *min_diff = state.min_diff;
    *max_diff = state.max_diff;
    *min_sum_point = state.min_sum_point;
    *max_sum_point = state.max_sum_point;
    *min_diff_point = state.min_diff_point;
    *max_diff_point = state.max_diff_point;
    *points_seen = state.points_seen;
}

#[allow(clippy::too_many_arguments)]
pub fn boundary_extrema_quad_from_slots(
    min_sum: i32,
    max_sum: i32,
    min_diff: i32,
    max_diff: i32,
    min_sum_point: PointI,
    max_sum_point: PointI,
    min_diff_point: PointI,
    max_diff_point: PointI,
    points_seen: usize,
) -> Option<ContourExtremaQuad> {
    BoundaryExtremaState {
        min_sum,
        max_sum,
        min_diff,
        max_diff,
        min_sum_point,
        max_sum_point,
        min_diff_point,
        max_diff_point,
        points_seen,
    }
    .quad()
}

#[allow(clippy::too_many_arguments)]
pub fn resize_boundary_extrema_slot_vectors(
    labels: usize,
    min_sum: &mut Vec<i32>,
    max_sum: &mut Vec<i32>,
    min_diff: &mut Vec<i32>,
    max_diff: &mut Vec<i32>,
    min_sum_point: &mut Vec<PointI>,
    max_sum_point: &mut Vec<PointI>,
    min_diff_point: &mut Vec<PointI>,
    max_diff_point: &mut Vec<PointI>,
    points_seen: &mut Vec<usize>,
) {
    min_sum.resize(labels, i32::MAX);
    max_sum.resize(labels, i32::MIN);
    min_diff.resize(labels, i32::MAX);
    max_diff.resize(labels, i32::MIN);
    min_sum_point.resize(labels, PointI { x: 0, y: 0 });
    max_sum_point.resize(labels, PointI { x: 0, y: 0 });
    min_diff_point.resize(labels, PointI { x: 0, y: 0 });
    max_diff_point.resize(labels, PointI { x: 0, y: 0 });
    points_seen.resize(labels, 0);
}

#[allow(clippy::too_many_arguments)]
pub fn boundary_extrema_quad_from_slot_vectors(
    root: usize,
    min_sum: &[i32],
    max_sum: &[i32],
    min_diff: &[i32],
    max_diff: &[i32],
    min_sum_point: &[PointI],
    max_sum_point: &[PointI],
    min_diff_point: &[PointI],
    max_diff_point: &[PointI],
    points_seen: &[usize],
) -> Option<ContourExtremaQuad> {
    boundary_extrema_quad_from_slots(
        min_sum[root],
        max_sum[root],
        min_diff[root],
        max_diff[root],
        min_sum_point[root],
        max_sum_point[root],
        min_diff_point[root],
        max_diff_point[root],
        points_seen[root],
    )
}

#[allow(clippy::too_many_arguments)]
pub fn reset_boundary_extrema_slot_vector_root(
    root: usize,
    min_sum: &mut [i32],
    max_sum: &mut [i32],
    min_diff: &mut [i32],
    max_diff: &mut [i32],
    min_sum_point: &mut [PointI],
    max_sum_point: &mut [PointI],
    min_diff_point: &mut [PointI],
    max_diff_point: &mut [PointI],
    points_seen: &mut [usize],
) {
    reset_boundary_extrema_slots(
        &mut min_sum[root],
        &mut max_sum[root],
        &mut min_diff[root],
        &mut max_diff[root],
        &mut min_sum_point[root],
        &mut max_sum_point[root],
        &mut min_diff_point[root],
        &mut max_diff_point[root],
        &mut points_seen[root],
    );
}

#[allow(clippy::too_many_arguments)]
pub fn append_boundary_extrema_run_to_slot_vectors<S: HullRowSpanChainEntry>(
    root: usize,
    y: usize,
    x0: usize,
    x1: usize,
    frame_height: usize,
    min_sum: &mut [i32],
    max_sum: &mut [i32],
    min_diff: &mut [i32],
    max_diff: &mut [i32],
    min_sum_point: &mut [PointI],
    max_sum_point: &mut [PointI],
    min_diff_point: &mut [PointI],
    max_diff_point: &mut [PointI],
    points_seen: &mut [usize],
    run_heads: &mut [usize],
    run_tails: &mut [usize],
    span_counts: &mut [usize],
    run_next: &mut Vec<usize>,
    row_spans: &mut Vec<S>,
    scratch: &mut BoundaryExtremaHullRowSpanRunAppendScratch,
) -> BoundaryExtremaHullRowSpanRunAppendReport {
    BoundaryExtremaHullRowSpanRunAppender::new(BoundaryExtremaHullRowSpanRunAppendConfig {
        build_extrema: true,
        build_hull_spans: false,
    })
    .append(
        BoundaryExtremaHullRowSpanRunAppendArgs {
            spans: [(root, y, x0, x1)],
            reset_roots: &[],
            frame_width: usize::MAX,
            frame_height,
            no_span: usize::MAX,
            min_sum,
            max_sum,
            min_diff,
            max_diff,
            min_sum_point,
            max_sum_point,
            min_diff_point,
            max_diff_point,
            points_seen,
            run_heads,
            run_tails,
            span_counts,
            run_next,
            row_spans,
        },
        scratch,
    )
}

impl BoundaryExtremaSlotQuadBatchFinder {
    pub fn new(config: BoundaryExtremaSlotQuadBatchConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> BoundaryExtremaSlotQuadBatchConfig {
        self.config
    }

    pub fn find_into(
        &self,
        args: BoundaryExtremaSlotQuadBatchArgs<'_>,
        _scratch: &mut BoundaryExtremaSlotQuadBatchScratch,
        dst: &mut Vec<ComponentBoundaryExtremaQuad>,
    ) -> BoundaryExtremaSlotQuadBatchReport {
        let before = dst.len();
        let mut report = BoundaryExtremaSlotQuadBatchReport {
            root_count: args.roots.len(),
            ..BoundaryExtremaSlotQuadBatchReport::default()
        };

        for root in args.roots.iter().copied() {
            if root >= args.min_sum_point.len()
                || root >= args.max_sum_point.len()
                || root >= args.min_diff_point.len()
                || root >= args.max_diff_point.len()
                || root >= args.points_seen.len()
            {
                report.skipped_root_count = report.skipped_root_count.saturating_add(1);
                continue;
            }
            if args
                .active_roots
                .is_some_and(|active| root >= active.len() || active[root] == 0)
                || args
                    .skip_roots
                    .is_some_and(|skip| root < skip.len() && skip[root] != 0)
                || args.points_seen[root] < self.config.min_points
            {
                report.skipped_root_count = report.skipped_root_count.saturating_add(1);
                continue;
            }

            if let Some(quad) = boundary_extrema_quad_from_slots(
                i32::MAX,
                i32::MIN,
                i32::MAX,
                i32::MIN,
                args.min_sum_point[root],
                args.max_sum_point[root],
                args.min_diff_point[root],
                args.max_diff_point[root],
                args.points_seen[root],
            ) {
                dst.push(ComponentBoundaryExtremaQuad { root, quad });
            }
        }
        report.quad_count = dst.len().saturating_sub(before);
        report
    }
}

impl BoundaryExtremaSlotQuadBatchCleaner {
    pub fn new(config: BoundaryExtremaSlotQuadBatchCleanConfig) -> Self {
        Self {
            finder: BoundaryExtremaSlotQuadBatchFinder::new(config),
        }
    }

    pub fn config(&self) -> BoundaryExtremaSlotQuadBatchCleanConfig {
        self.finder.config()
    }

    pub fn find_into(
        &self,
        args: BoundaryExtremaSlotQuadBatchCleanArgs<'_>,
        scratch: &mut BoundaryExtremaSlotQuadBatchCleanScratch,
        dst: &mut Vec<ComponentBoundaryExtremaQuad>,
    ) -> BoundaryExtremaSlotQuadBatchCleanReport {
        self.finder.find_into(args, scratch, dst)
    }
}

impl Default for BoundaryExtremaSlotQuadBatchCleaner {
    fn default() -> Self {
        Self::new(BoundaryExtremaSlotQuadBatchCleanConfig::default())
    }
}

impl Default for BoundaryExtremaSlotQuadBatchFinder {
    fn default() -> Self {
        Self::new(BoundaryExtremaSlotQuadBatchConfig::default())
    }
}

#[allow(clippy::too_many_arguments)]
pub fn merge_boundary_extrema_slots(
    dst_min_sum: &mut i32,
    dst_max_sum: &mut i32,
    dst_min_diff: &mut i32,
    dst_max_diff: &mut i32,
    dst_min_sum_point: &mut PointI,
    dst_max_sum_point: &mut PointI,
    dst_min_diff_point: &mut PointI,
    dst_max_diff_point: &mut PointI,
    dst_points_seen: &mut usize,
    src_min_sum: i32,
    src_max_sum: i32,
    src_min_diff: i32,
    src_max_diff: i32,
    src_min_sum_point: PointI,
    src_max_sum_point: PointI,
    src_min_diff_point: PointI,
    src_max_diff_point: PointI,
    src_points_seen: usize,
) {
    let mut state = BoundaryExtremaState {
        min_sum: *dst_min_sum,
        max_sum: *dst_max_sum,
        min_diff: *dst_min_diff,
        max_diff: *dst_max_diff,
        min_sum_point: *dst_min_sum_point,
        max_sum_point: *dst_max_sum_point,
        min_diff_point: *dst_min_diff_point,
        max_diff_point: *dst_max_diff_point,
        points_seen: *dst_points_seen,
    };
    state.merge(BoundaryExtremaState {
        min_sum: src_min_sum,
        max_sum: src_max_sum,
        min_diff: src_min_diff,
        max_diff: src_max_diff,
        min_sum_point: src_min_sum_point,
        max_sum_point: src_max_sum_point,
        min_diff_point: src_min_diff_point,
        max_diff_point: src_max_diff_point,
        points_seen: src_points_seen,
    });
    *dst_min_sum = state.min_sum;
    *dst_max_sum = state.max_sum;
    *dst_min_diff = state.min_diff;
    *dst_max_diff = state.max_diff;
    *dst_min_sum_point = state.min_sum_point;
    *dst_max_sum_point = state.max_sum_point;
    *dst_min_diff_point = state.min_diff_point;
    *dst_max_diff_point = state.max_diff_point;
    *dst_points_seen = state.points_seen;
}

#[derive(Debug)]
pub struct RunBoundaryExtremaQuadArgs<'a> {
    pub runs: &'a CompactRunImage,
    pub roi: HalfOpenBoxU,
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RunBoundaryExtremaQuadConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RunBoundaryExtremaQuadReport {
    pub quad: Option<ContourExtremaQuad>,
}

#[derive(Debug)]
pub struct RunBoundaryExtremaQuadBatchArgs<'a> {
    pub runs: &'a CompactRunImage,
    pub rois: &'a [HalfOpenBoxU],
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RunBoundaryExtremaQuadBatchConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RunBoundaryExtremaQuadBatchReport {
    pub roi_count: usize,
    pub quad_count: usize,
}

#[derive(Debug)]
pub struct ComponentRunBoundaryExtremaQuadArgs<'a> {
    pub runs: &'a [ComponentRunSpan],
    pub row_offsets: &'a [usize],
    pub roi: HalfOpenBoxU,
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunBoundaryExtremaQuadConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunBoundaryExtremaQuadReport {
    pub quad: Option<ContourExtremaQuad>,
}

#[derive(Debug)]
pub struct CompactRunBoundaryPointCollectArgs<'a> {
    pub runs: &'a CompactRunImage,
    pub roi: HalfOpenBoxU,
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompactRunBoundaryPointCollectConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompactRunBoundaryPointCollectReport {
    pub point_count: usize,
    pub run_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CompactRunBoundaryPointCollectScratch;

#[derive(Default)]
pub struct CompactRunBoundaryPointCollector;

#[derive(Debug)]
pub struct CompactRunHullDpQuadArgs<'a> {
    pub runs: &'a CompactRunImage,
    pub roi: HalfOpenBoxU,
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CompactRunHullDpQuadConfig {
    pub boundary_points: CompactRunBoundaryPointCollectConfig,
    pub hull_dp: BoundaryPointsHullDpQuadConfig,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompactRunHullDpQuadReport {
    pub quad: Option<ContourExtremaQuad>,
    pub boundary_points: usize,
    pub runs: usize,
}

#[derive(Default)]
pub struct CompactRunHullDpQuadScratch {
    boundary_points: Vec<PointI>,
    boundary_point_collect: CompactRunBoundaryPointCollectScratch,
    hull_dp_quad: BoundaryPointsHullDpQuadScratch,
}

pub struct CompactRunHullDpQuadFinder {
    config: CompactRunHullDpQuadConfig,
}

pub struct CompactRunComponentHullDpQuadBatchArgs<'a> {
    pub component_finder: &'a mut ConnectedComponents,
    pub frame_width: usize,
    pub frame_height: usize,
    pub runs: &'a CompactRunImage,
    pub rois: &'a [HalfOpenBoxU],
}

#[derive(Clone, Debug, PartialEq)]
pub struct CompactRunComponentHullDpQuadBatchConfig {
    pub component_filter: ComponentFilterConfig,
    pub hull_dp: CompactRunHullDpQuadConfig,
    pub filter_for_union: bool,
    pub union_gate: HullDpUnionQuadGateConfig,
}

impl Default for CompactRunComponentHullDpQuadBatchConfig {
    fn default() -> Self {
        Self {
            component_filter: ComponentFilterConfig {
                min_area: Some(16),
                min_width: Some(4),
                min_height: Some(4),
                ..ComponentFilterConfig::default()
            },
            hull_dp: CompactRunHullDpQuadConfig::default(),
            filter_for_union: false,
            union_gate: HullDpUnionQuadGateConfig::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CompactRunComponentHullDpQuadBatchReport {
    pub component_count: usize,
    pub roi_count: usize,
    pub visited_component_count: usize,
    pub quad_count: usize,
    pub union_reject_count: usize,
}

#[derive(Default)]
pub struct CompactRunComponentHullDpQuadBatchScratch {
    hull_dp: CompactRunHullDpQuadScratch,
    union_gate: HullDpUnionQuadGateScratch,
}

pub struct CompactRunComponentHullDpQuadBatchFinder {
    config: CompactRunComponentHullDpQuadBatchConfig,
}

pub type CompactRunComponentHullDpQuadBatchCleanArgs<'a> =
    CompactRunComponentHullDpQuadBatchArgs<'a>;
pub type CompactRunComponentHullDpQuadBatchCleanConfig = CompactRunComponentHullDpQuadBatchConfig;
pub type CompactRunComponentHullDpQuadBatchCleanReport = CompactRunComponentHullDpQuadBatchReport;
pub type CompactRunComponentHullDpQuadBatchCleanScratch = CompactRunComponentHullDpQuadBatchScratch;

pub struct CompactRunComponentHullDpQuadBatchCleaner {
    finder: CompactRunComponentHullDpQuadBatchFinder,
}

#[derive(Debug)]
pub struct ComponentRunBoundaryPointCollectArgs<'a> {
    pub runs: &'a [ComponentRunSpan],
    pub row_offsets: &'a [usize],
    pub roi: HalfOpenBoxU,
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunBoundaryPointCollectConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunBoundaryPointCollectReport {
    pub point_count: usize,
    pub run_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunBoundaryPointCollectScratch;

#[derive(Default)]
pub struct ComponentRunBoundaryPointCollector;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RunBoundaryExtremaQuadScratch {
    points: Vec<PointI>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RunBoundaryExtremaQuadBatchScratch {
    find: RunBoundaryExtremaQuadScratch,
}

#[derive(Default)]
pub struct RunBoundaryExtremaQuadFinder;

#[derive(Default)]
pub struct RunBoundaryExtremaQuadBatchFinder;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunBoundaryExtremaQuadScratch {
    points: Vec<PointI>,
}

#[derive(Default)]
pub struct ComponentRunBoundaryExtremaQuadFinder;

#[derive(Debug)]
pub struct ComponentRunEntryBoundaryExtremaQuadArgs<'a, R> {
    pub runs: &'a [R],
    pub row_offsets: &'a [usize],
    pub roi: HalfOpenBoxU,
    pub frame_width: usize,
    pub frame_height: usize,
}

pub type ComponentRunEntryBoundaryExtremaQuadConfig = ComponentRunBoundaryExtremaQuadConfig;
pub type ComponentRunEntryBoundaryExtremaQuadReport = ComponentRunBoundaryExtremaQuadReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunEntryBoundaryExtremaQuadScratch {
    runs: Vec<ComponentRunSpan>,
    find: ComponentRunBoundaryExtremaQuadScratch,
}

#[derive(Default)]
pub struct ComponentRunEntryBoundaryExtremaQuadFinder;

pub type ComponentRunEntryBoundaryExtremaQuadCleanArgs<'a, R> =
    ComponentRunEntryBoundaryExtremaQuadArgs<'a, R>;
pub type ComponentRunEntryBoundaryExtremaQuadCleanConfig =
    ComponentRunEntryBoundaryExtremaQuadConfig;
pub type ComponentRunEntryBoundaryExtremaQuadCleanReport =
    ComponentRunEntryBoundaryExtremaQuadReport;
pub type ComponentRunEntryBoundaryExtremaQuadCleanScratch =
    ComponentRunEntryBoundaryExtremaQuadScratch;

#[derive(Default)]
pub struct ComponentRunEntryBoundaryExtremaQuadCleaner {
    finder: ComponentRunEntryBoundaryExtremaQuadFinder,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentBoundaryExtremaQuad {
    pub root: usize,
    pub quad: ContourExtremaQuad,
}

#[derive(Debug)]
pub struct ComponentBoundaryExtremaQuadCornersAppendArgs<'a> {
    pub quads: &'a [ComponentBoundaryExtremaQuad],
    pub corners: &'a mut Vec<[PointI; 4]>,
}

pub type ComponentBoundaryExtremaQuadCornersAppendCleanArgs<'a> =
    ComponentBoundaryExtremaQuadCornersAppendArgs<'a>;

#[derive(Debug)]
pub struct ComponentBoundaryExtremaQuadItemsAppendArgs<'a, T> {
    pub quads: &'a [ComponentBoundaryExtremaQuad],
    pub items: &'a mut Vec<T>,
}

pub type ComponentBoundaryExtremaQuadItemsAppendCleanArgs<'a, T> =
    ComponentBoundaryExtremaQuadItemsAppendArgs<'a, T>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryExtremaQuadCornersAppendConfig {
    pub filter_basic: bool,
    pub reserve_for_source: bool,
}

pub type ComponentBoundaryExtremaQuadCornersAppendCleanConfig =
    ComponentBoundaryExtremaQuadCornersAppendConfig;
pub type ComponentBoundaryExtremaQuadItemsAppendConfig =
    ComponentBoundaryExtremaQuadCornersAppendConfig;
pub type ComponentBoundaryExtremaQuadItemsAppendCleanConfig =
    ComponentBoundaryExtremaQuadItemsAppendConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryExtremaQuadCornersAppendReport {
    pub source_quad_count: usize,
    pub appended_quad_count: usize,
    pub skipped_quad_count: usize,
}

pub type ComponentBoundaryExtremaQuadCornersAppendCleanReport =
    ComponentBoundaryExtremaQuadCornersAppendReport;
pub type ComponentBoundaryExtremaQuadItemsAppendReport =
    ComponentBoundaryExtremaQuadCornersAppendReport;
pub type ComponentBoundaryExtremaQuadItemsAppendCleanReport =
    ComponentBoundaryExtremaQuadItemsAppendReport;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryExtremaQuadCornersAppendScratch;

pub type ComponentBoundaryExtremaQuadCornersAppendCleanScratch =
    ComponentBoundaryExtremaQuadCornersAppendScratch;
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentBoundaryExtremaQuadItemsAppendScratch;

pub type ComponentBoundaryExtremaQuadItemsAppendCleanScratch =
    ComponentBoundaryExtremaQuadItemsAppendScratch;

pub struct ComponentBoundaryExtremaQuadCornersAppender {
    config: ComponentBoundaryExtremaQuadCornersAppendConfig,
}

pub struct ComponentBoundaryExtremaQuadCornersAppendCleaner {
    appender: ComponentBoundaryExtremaQuadCornersAppender,
}

pub struct ComponentBoundaryExtremaQuadItemsAppender {
    appender: ComponentBoundaryExtremaQuadCornersAppender,
}

pub struct ComponentBoundaryExtremaQuadItemsAppendCleaner {
    appender: ComponentBoundaryExtremaQuadItemsAppender,
}

#[derive(Debug)]
pub struct ComponentRunEntryBoundaryExtremaBatchArgs<'a, R> {
    pub runs: &'a [R],
    pub active_roots: &'a [u8],
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunEntryBoundaryExtremaBatchConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunEntryBoundaryExtremaBatchReport {
    pub active_roots: usize,
    pub visited_runs: usize,
    pub updated_runs: usize,
    pub quads: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunEntryBoundaryExtremaBatchScratch {
    extrema: Vec<BoundaryExtremaState>,
}

#[derive(Default)]
pub struct ComponentRunEntryBoundaryExtremaBatchFinder;

pub struct ComponentRunEntryRoiBoundaryExtremaBatchArgs<'a, R> {
    pub runs: &'a [R],
    pub parent: Option<&'a [usize]>,
    pub labels_rooted: bool,
    pub root: usize,
    pub bbox: HalfOpenBoxU,
    pub rois: &'a [HalfOpenBoxU],
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentRunEntryRoiBoundaryExtremaBatchConfig {
    pub min_roi_intersection_area: usize,
}

impl Default for ComponentRunEntryRoiBoundaryExtremaBatchConfig {
    fn default() -> Self {
        Self {
            min_roi_intersection_area: 1,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunEntryRoiBoundaryExtremaBatchReport {
    pub roi_count: usize,
    pub visited_run_count: usize,
    pub quad_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ComponentRunEntryRoiBoundaryExtremaBatchScratch;

pub struct ComponentRunEntryRoiBoundaryExtremaBatchFinder {
    config: ComponentRunEntryRoiBoundaryExtremaBatchConfig,
}

#[derive(Debug)]
pub struct MaskBoundaryExtremaQuadArgs<'a> {
    pub mask: &'a [u8],
    pub roi: HalfOpenBoxU,
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MaskBoundaryExtremaQuadConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MaskBoundaryExtremaQuadReport {
    pub quad: Option<ContourExtremaQuad>,
}

#[derive(Debug)]
pub struct MaskBoundaryExtremaQuadBatchArgs<'a> {
    pub mask: &'a [u8],
    pub rois: &'a [HalfOpenBoxU],
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MaskBoundaryExtremaQuadBatchConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MaskBoundaryExtremaQuadBatchReport {
    pub roi_count: usize,
    pub quad_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MaskBoundaryExtremaQuadScratch {
    extrema: BoundaryExtremaState,
}

#[derive(Default)]
pub struct MaskBoundaryExtremaQuadFinder;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MaskBoundaryExtremaQuadBatchScratch {
    find: MaskBoundaryExtremaQuadScratch,
}

#[derive(Default)]
pub struct MaskBoundaryExtremaQuadBatchFinder;

#[derive(Debug)]
pub struct RunSpanBoundaryExtremaQuadArgs<'a, R> {
    pub runs: &'a [R],
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RunSpanBoundaryExtremaQuadConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RunSpanBoundaryExtremaQuadReport {
    pub quad: Option<ContourExtremaQuad>,
    pub run_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RunSpanBoundaryExtremaQuadScratch {
    extrema: BoundaryExtremaState,
}

#[derive(Default)]
pub struct RunSpanBoundaryExtremaQuadFinder;

pub type RunSpanBoundaryExtremaQuadCleanArgs<'a, R> = RunSpanBoundaryExtremaQuadArgs<'a, R>;
pub type RunSpanBoundaryExtremaQuadCleanConfig = RunSpanBoundaryExtremaQuadConfig;
pub type RunSpanBoundaryExtremaQuadCleanReport = RunSpanBoundaryExtremaQuadReport;
pub type RunSpanBoundaryExtremaQuadCleanScratch = RunSpanBoundaryExtremaQuadScratch;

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

impl ContourTouchedRowSampler {
    pub fn new(config: ContourTouchedRowSampleConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ContourTouchedRowSampleConfig {
        self.config
    }

    pub fn sample(&self, args: ContourTouchedRowSampleArgs) -> ContourTouchedRowSampleReport {
        ContourTouchedRowSampleReport {
            sample: contour_touched_row_should_sample(args, self.config),
        }
    }

    pub fn begin(&self, total: usize, scratch: &mut ContourTouchedRowSampleScratch) {
        scratch.total = total;
        scratch.accumulator = 0;
        scratch.sample_all =
            self.config.max_sampled_rows == 0 || total <= self.config.max_sampled_rows;
    }

    pub fn take(
        &self,
        index: usize,
        scratch: &mut ContourTouchedRowSampleScratch,
    ) -> ContourTouchedRowSampleReport {
        if scratch.sample_all || index == 0 || index + 1 == scratch.total {
            return ContourTouchedRowSampleReport { sample: true };
        }
        scratch.accumulator = scratch
            .accumulator
            .saturating_add(self.config.max_sampled_rows);
        if scratch.accumulator >= scratch.total {
            scratch.accumulator -= scratch.total;
            ContourTouchedRowSampleReport { sample: true }
        } else {
            ContourTouchedRowSampleReport { sample: false }
        }
    }
}

impl Default for ContourTouchedRowSampler {
    fn default() -> Self {
        Self::new(ContourTouchedRowSampleConfig {
            max_sampled_rows: 0,
        })
    }
}

pub fn contour_touched_row_should_sample(
    args: ContourTouchedRowSampleArgs,
    config: ContourTouchedRowSampleConfig,
) -> bool {
    if config.max_sampled_rows == 0 || args.total <= config.max_sampled_rows {
        return true;
    }
    if args.index == 0 || args.index + 1 == args.total {
        return true;
    }
    let previous_bucket = (args.index - 1).saturating_mul(config.max_sampled_rows) / args.total;
    let current_bucket = args.index.saturating_mul(config.max_sampled_rows) / args.total;
    current_bucket != previous_bucket
}

impl ContourExtremaQuadFinder {
    pub fn find(
        &self,
        args: ContourExtremaQuadArgs<'_>,
        _config: ContourExtremaQuadConfig,
        _scratch: &mut ContourExtremaQuadScratch,
    ) -> ContourExtremaQuadReport {
        ContourExtremaQuadReport {
            quad: contour_extrema_quad_from_points(args.points),
        }
    }
}

impl ContourExtremaQuadCornersAppender {
    pub fn new(config: ContourExtremaQuadCornersAppendConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ContourExtremaQuadCornersAppendConfig {
        self.config
    }

    pub fn append(
        &self,
        args: ContourExtremaQuadCornersAppendArgs<'_>,
        _scratch: &mut ContourExtremaQuadCornersAppendScratch,
    ) -> ContourExtremaQuadCornersAppendReport {
        if self.config.reserve_for_source {
            args.corners.reserve(args.quads.len());
        }
        let before = args.corners.len();
        let mut skipped_quad_count = 0usize;
        for quad in args.quads.iter().copied() {
            if self.config.filter_basic && !point_quad_i_passes_basic_filters(quad.corners) {
                skipped_quad_count = skipped_quad_count.saturating_add(1);
                continue;
            }
            args.corners.push(quad.corners);
        }
        ContourExtremaQuadCornersAppendReport {
            source_quad_count: args.quads.len(),
            appended_quad_count: args.corners.len().saturating_sub(before),
            skipped_quad_count,
        }
    }
}

impl Default for ContourExtremaQuadCornersAppender {
    fn default() -> Self {
        Self::new(ContourExtremaQuadCornersAppendConfig::default())
    }
}

impl ContourExtremaQuadCornersAppendCleaner {
    pub fn new(config: ContourExtremaQuadCornersAppendCleanConfig) -> Self {
        Self {
            appender: ContourExtremaQuadCornersAppender::new(config),
        }
    }

    pub fn config(&self) -> ContourExtremaQuadCornersAppendCleanConfig {
        self.appender.config()
    }

    pub fn append(
        &self,
        args: ContourExtremaQuadCornersAppendCleanArgs<'_>,
        scratch: &mut ContourExtremaQuadCornersAppendCleanScratch,
    ) -> ContourExtremaQuadCornersAppendCleanReport {
        self.appender.append(args, scratch)
    }
}

impl Default for ContourExtremaQuadCornersAppendCleaner {
    fn default() -> Self {
        Self::new(ContourExtremaQuadCornersAppendConfig::default())
    }
}

impl ContourExtremaQuadItemsAppender {
    pub fn new(config: ContourExtremaQuadItemsAppendConfig) -> Self {
        Self {
            appender: ContourExtremaQuadCornersAppender::new(config),
        }
    }

    pub fn config(&self) -> ContourExtremaQuadItemsAppendConfig {
        self.appender.config()
    }

    pub fn append<T>(
        &self,
        args: ContourExtremaQuadItemsAppendArgs<'_, T>,
        _scratch: &mut ContourExtremaQuadItemsAppendScratch,
    ) -> ContourExtremaQuadItemsAppendReport
    where
        T: From<[PointI; 4]>,
    {
        if self.config().reserve_for_source {
            args.items.reserve(args.quads.len());
        }
        let before = args.items.len();
        let mut skipped_quad_count = 0usize;
        for quad in args.quads.iter().copied() {
            if self.config().filter_basic && !point_quad_i_passes_basic_filters(quad.corners) {
                skipped_quad_count = skipped_quad_count.saturating_add(1);
                continue;
            }
            args.items.push(T::from(quad.corners));
        }
        ContourExtremaQuadItemsAppendReport {
            source_quad_count: args.quads.len(),
            appended_quad_count: args.items.len().saturating_sub(before),
            skipped_quad_count,
        }
    }
}

impl Default for ContourExtremaQuadItemsAppender {
    fn default() -> Self {
        Self::new(ContourExtremaQuadItemsAppendConfig::default())
    }
}

impl ContourExtremaQuadItemsAppendCleaner {
    pub fn new(config: ContourExtremaQuadItemsAppendCleanConfig) -> Self {
        Self {
            appender: ContourExtremaQuadItemsAppender::new(config),
        }
    }

    pub fn config(&self) -> ContourExtremaQuadItemsAppendCleanConfig {
        self.appender.config()
    }

    pub fn append<T>(
        &self,
        args: ContourExtremaQuadItemsAppendCleanArgs<'_, T>,
        scratch: &mut ContourExtremaQuadItemsAppendCleanScratch,
    ) -> ContourExtremaQuadItemsAppendCleanReport
    where
        T: From<[PointI; 4]>,
    {
        self.appender.append(args, scratch)
    }
}

impl Default for ContourExtremaQuadItemsAppendCleaner {
    fn default() -> Self {
        Self::new(ContourExtremaQuadItemsAppendConfig::default())
    }
}

pub fn contour_extrema_quad_from_points(points: &[PointI]) -> Option<ContourExtremaQuad> {
    if points.len() < 4 {
        return None;
    }
    let mut min_sum = i32::MAX;
    let mut max_sum = i32::MIN;
    let mut min_diff = i32::MAX;
    let mut max_diff = i32::MIN;
    let mut min_sum_point = PointI { x: 0, y: 0 };
    let mut max_sum_point = PointI { x: 0, y: 0 };
    let mut min_diff_point = PointI { x: 0, y: 0 };
    let mut max_diff_point = PointI { x: 0, y: 0 };
    for point in points.iter().copied() {
        let sum = point.x + point.y;
        let diff = point.x - point.y;
        if sum < min_sum {
            min_sum = sum;
            min_sum_point = point;
        }
        if sum > max_sum {
            max_sum = sum;
            max_sum_point = point;
        }
        if diff < min_diff {
            min_diff = diff;
            min_diff_point = point;
        }
        if diff > max_diff {
            max_diff = diff;
            max_diff_point = point;
        }
    }
    Some(ContourExtremaQuad {
        corners: [min_sum_point, max_diff_point, max_sum_point, min_diff_point],
    })
}

impl<'a> RoiBoxQuadExpander<'a> {
    pub fn new(config: RoiBoxQuadExpandConfig<'a>) -> Self {
        Self { config }
    }

    pub fn config(&self) -> RoiBoxQuadExpandConfig<'a> {
        self.config
    }

    pub fn expand_into(
        &self,
        args: RoiBoxQuadExpandArgs<'_>,
        _scratch: &mut RoiBoxQuadExpandScratch,
        dst: &mut Vec<RoiBoxQuad>,
    ) -> RoiBoxQuadExpandReport {
        let before = dst.len();
        for roi in args.rois.iter().copied() {
            let Some(base) = roi_box_quad(roi, args.frame_width, args.frame_height) else {
                continue;
            };
            dst.push(base);
            for scale_x100 in self.config.scales_x100.iter().copied() {
                if scale_x100 == 100 || scale_x100 <= 0 {
                    continue;
                }
                push_unique_roi_box_quad(
                    dst,
                    scale_roi_box_quad_about_center(base, scale_x100 as f32 / 100.0),
                    args.frame_width,
                    args.frame_height,
                );
            }
            for offset in self.config.pair_side_offsets.iter().copied() {
                push_side_offset_roi_box_quad(
                    dst,
                    base,
                    [offset, 0, offset, 0],
                    args.frame_width,
                    args.frame_height,
                );
                push_side_offset_roi_box_quad(
                    dst,
                    base,
                    [0, offset, 0, offset],
                    args.frame_width,
                    args.frame_height,
                );
            }
            for offset in self.config.single_side_offsets.iter().copied() {
                for side in 0..4 {
                    let mut offsets = [0i32; 4];
                    offsets[side] = offset;
                    push_side_offset_roi_box_quad(
                        dst,
                        base,
                        offsets,
                        args.frame_width,
                        args.frame_height,
                    );
                }
            }
        }
        RoiBoxQuadExpandReport {
            quads: dst.len().saturating_sub(before),
        }
    }
}

impl<'a> RoiBoxQuadExpandCleaner<'a> {
    pub fn new(config: RoiBoxQuadExpandCleanConfig<'a>) -> Self {
        Self {
            expander: RoiBoxQuadExpander::new(config),
        }
    }

    pub fn config(&self) -> RoiBoxQuadExpandCleanConfig<'a> {
        self.expander.config()
    }

    pub fn expand_into(
        &self,
        args: RoiBoxQuadExpandCleanArgs<'_>,
        scratch: &mut RoiBoxQuadExpandCleanScratch,
        dst: &mut Vec<RoiBoxQuad>,
    ) -> RoiBoxQuadExpandCleanReport {
        self.expander.expand_into(args, scratch, dst)
    }
}

impl PointQuadSideOffsetFinder {
    pub fn new(config: PointQuadSideOffsetConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> PointQuadSideOffsetConfig {
        self.config
    }

    pub fn find(
        &self,
        args: PointQuadSideOffsetArgs,
        _scratch: &mut PointQuadSideOffsetScratch,
    ) -> PointQuadSideOffsetReport {
        PointQuadSideOffsetReport {
            corners: point_quad_from_side_offsets(
                args.corners,
                args.offsets,
                args.frame_width,
                args.frame_height,
                self.config.frame_slop,
            ),
        }
    }
}

impl HullDpUnionBboxGate {
    pub fn new(config: HullDpUnionBboxGateConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HullDpUnionBboxGateConfig {
        self.config
    }

    pub fn evaluate(
        &self,
        args: HullDpUnionBboxGateArgs,
        _scratch: &mut HullDpUnionBboxGateScratch,
    ) -> HullDpUnionBboxGateReport {
        if args.bbox_area < self.config.min_bbox_area {
            return HullDpUnionBboxGateReport {
                passes: false,
                reject_reason: Some(HullDpUnionGateRejectReason::BboxAreaTooSmall),
            };
        }

        let center_x = (args.bbox.x0 as f32 + args.bbox.x1 as f32) * 0.5;
        let center_y = (args.bbox.y0 as f32 + args.bbox.y1 as f32) * 0.5;
        let width = args.frame_width as f32;
        let height = args.frame_height as f32;
        if center_y > height * self.config.lower_band_y_fraction
            && args.bbox_area < self.config.lower_band_area
        {
            return HullDpUnionBboxGateReport {
                passes: false,
                reject_reason: Some(HullDpUnionGateRejectReason::LowerBandSmall),
            };
        }
        if center_x < width * self.config.upper_left_x_fraction
            && center_y < height * self.config.upper_left_y_fraction
            && args.bbox_area < self.config.upper_left_area
        {
            return HullDpUnionBboxGateReport {
                passes: false,
                reject_reason: Some(HullDpUnionGateRejectReason::UpperLeftSmall),
            };
        }
        if args.bbox.x1 >= args.frame_width
            && center_x > width * self.config.right_edge_x_fraction
            && args.bbox_area < self.config.right_edge_area
        {
            return HullDpUnionBboxGateReport {
                passes: false,
                reject_reason: Some(HullDpUnionGateRejectReason::RightEdgeSmall),
            };
        }
        HullDpUnionBboxGateReport {
            passes: true,
            reject_reason: None,
        }
    }
}

impl Default for HullDpUnionBboxGate {
    fn default() -> Self {
        Self::new(HullDpUnionBboxGateConfig::default())
    }
}

impl HullDpUnionBboxGateCleaner {
    pub fn new(config: HullDpUnionBboxGateCleanConfig) -> Self {
        Self {
            gate: HullDpUnionBboxGate::new(config),
        }
    }

    pub fn config(&self) -> HullDpUnionBboxGateCleanConfig {
        self.gate.config()
    }

    pub fn evaluate(
        &self,
        args: HullDpUnionBboxGateCleanArgs,
        scratch: &mut HullDpUnionBboxGateCleanScratch,
    ) -> HullDpUnionBboxGateCleanReport {
        self.gate.evaluate(args, scratch)
    }
}

impl Default for HullDpUnionBboxGateCleaner {
    fn default() -> Self {
        Self::new(HullDpUnionBboxGateCleanConfig::default())
    }
}

impl HullDpUnionQuadGate {
    pub fn new(config: HullDpUnionQuadGateConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> HullDpUnionQuadGateConfig {
        self.config
    }

    pub fn evaluate(
        &self,
        args: HullDpUnionQuadGateArgs,
        _scratch: &mut HullDpUnionQuadGateScratch,
    ) -> HullDpUnionQuadGateReport {
        let area = point_quad_i_area(args.corners);
        if area < self.config.min_quad_area {
            return HullDpUnionQuadGateReport {
                passes: false,
                reject_reason: Some(HullDpUnionGateRejectReason::QuadAreaTooSmall),
            };
        }

        let (_, _, max_x, _) = point_quad_i_bounds(args.corners);
        let center = point_quad_i_center(args.corners);
        let width = args.frame_width as f32;
        let height = args.frame_height as f32;
        if center.y > height * self.config.lower_band_y_fraction
            && area < self.config.lower_band_area
        {
            return HullDpUnionQuadGateReport {
                passes: false,
                reject_reason: Some(HullDpUnionGateRejectReason::LowerBandSmall),
            };
        }
        if center.x < width * self.config.upper_left_x_fraction
            && center.y < height * self.config.upper_left_y_fraction
            && area < self.config.upper_left_area
        {
            return HullDpUnionQuadGateReport {
                passes: false,
                reject_reason: Some(HullDpUnionGateRejectReason::UpperLeftSmall),
            };
        }
        if max_x >= args.frame_width as i32 - 1
            && center.x > width * self.config.right_edge_x_fraction
            && area < self.config.right_edge_area
        {
            return HullDpUnionQuadGateReport {
                passes: false,
                reject_reason: Some(HullDpUnionGateRejectReason::RightEdgeSmall),
            };
        }
        HullDpUnionQuadGateReport {
            passes: true,
            reject_reason: None,
        }
    }
}

impl PointQuadSideOffsetCleaner {
    pub fn new(config: PointQuadSideOffsetCleanConfig) -> Self {
        Self {
            finder: PointQuadSideOffsetFinder::new(config),
        }
    }

    pub fn config(&self) -> PointQuadSideOffsetCleanConfig {
        self.finder.config()
    }

    pub fn find(
        &self,
        args: PointQuadSideOffsetCleanArgs,
        scratch: &mut PointQuadSideOffsetCleanScratch,
    ) -> PointQuadSideOffsetCleanReport {
        self.finder.find(args, scratch)
    }
}

impl HullDpUnionQuadGateCleaner {
    pub fn new(config: HullDpUnionQuadGateCleanConfig) -> Self {
        Self {
            gate: HullDpUnionQuadGate::new(config),
        }
    }

    pub fn config(&self) -> HullDpUnionQuadGateCleanConfig {
        self.gate.config()
    }

    pub fn evaluate(
        &self,
        args: HullDpUnionQuadGateCleanArgs,
        scratch: &mut HullDpUnionQuadGateCleanScratch,
    ) -> HullDpUnionQuadGateCleanReport {
        self.gate.evaluate(args, scratch)
    }
}

impl Default for HullDpUnionQuadGateCleaner {
    fn default() -> Self {
        Self::new(HullDpUnionQuadGateCleanConfig::default())
    }
}

impl Default for HullDpUnionQuadGate {
    fn default() -> Self {
        Self::new(HullDpUnionQuadGateConfig::default())
    }
}

impl SliverDiagonalCompletionBuilder {
    pub fn new(config: SliverDiagonalCompletionConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> SliverDiagonalCompletionConfig {
        self.config
    }

    pub fn append_into(
        &self,
        args: SliverDiagonalCompletionArgs,
        _scratch: &mut SliverDiagonalCompletionScratch,
        dst: &mut Vec<ContourExtremaQuad>,
    ) -> SliverDiagonalCompletionReport {
        let before = dst.len();
        let mut max_side = 0usize;
        let mut max_len = 0.0f32;
        let mut min_len = f32::MAX;
        for side in 0..4 {
            let a = args.corners[side];
            let b = args.corners[(side + 1) & 3];
            let dx = (i64::from(b.x) - i64::from(a.x)) as f32;
            let dy = (i64::from(b.y) - i64::from(a.y)) as f32;
            let len = (dx * dx + dy * dy).sqrt();
            if len > max_len {
                max_len = len;
                max_side = side;
            }
            if len > 0.0 {
                min_len = min_len.min(len);
            }
        }
        if max_len < self.config.min_major_len
            || min_len == f32::MAX
            || max_len / min_len < self.config.min_aspect
        {
            return SliverDiagonalCompletionReport::default();
        }

        let a = args.corners[max_side];
        let b = args.corners[(max_side + 1) & 3];
        let ax = a.x as f32;
        let ay = a.y as f32;
        let bx = b.x as f32;
        let by = b.y as f32;
        let dx = bx - ax;
        let dy = by - ay;
        let len = (dx * dx + dy * dy).sqrt();
        if len <= f32::EPSILON {
            return SliverDiagonalCompletionReport::default();
        }
        let cx = (ax + bx) * 0.5;
        let cy = (ay + by) * 0.5;
        let px = -dy / len;
        let py = dx / len;
        let half_other = len * self.config.ratio * 0.5;
        let c0 = PointI {
            x: (cx - px * half_other).round() as i32,
            y: (cy - py * half_other).round() as i32,
        };
        let c2 = PointI {
            x: (cx + px * half_other).round() as i32,
            y: (cy + py * half_other).round() as i32,
        };
        dst.push(ContourExtremaQuad {
            corners: [c0, b, c2, a],
        });
        dst.push(ContourExtremaQuad {
            corners: [c2, b, c0, a],
        });

        SliverDiagonalCompletionReport {
            variants: dst.len().saturating_sub(before),
        }
    }
}

impl SliverDiagonalCompletionCleaner {
    pub fn new(config: SliverDiagonalCompletionCleanConfig) -> Self {
        Self {
            builder: SliverDiagonalCompletionBuilder::new(config),
        }
    }

    pub fn config(&self) -> SliverDiagonalCompletionCleanConfig {
        self.builder.config()
    }

    pub fn append_into(
        &self,
        args: SliverDiagonalCompletionCleanArgs,
        scratch: &mut SliverDiagonalCompletionCleanScratch,
        dst: &mut Vec<ContourExtremaQuad>,
    ) -> SliverDiagonalCompletionCleanReport {
        self.builder.append_into(args, scratch, dst)
    }
}

impl Default for SliverDiagonalCompletionBuilder {
    fn default() -> Self {
        Self::new(SliverDiagonalCompletionConfig::default())
    }
}

pub fn roi_box_quad(
    roi: HalfOpenBoxU,
    frame_width: usize,
    frame_height: usize,
) -> Option<RoiBoxQuad> {
    let x0 = roi.x0.min(frame_width);
    let x1 = roi.x1.min(frame_width);
    let y0 = roi.y0.min(frame_height);
    let y1 = roi.y1.min(frame_height);
    if x1.saturating_sub(x0) < 4 || y1.saturating_sub(y0) < 4 {
        return None;
    }
    Some(RoiBoxQuad {
        corners: [
            PointI {
                x: x1.saturating_sub(1) as i32,
                y: y1.saturating_sub(1) as i32,
            },
            PointI {
                x: x0 as i32,
                y: y1.saturating_sub(1) as i32,
            },
            PointI {
                x: x0 as i32,
                y: y0 as i32,
            },
            PointI {
                x: x1.saturating_sub(1) as i32,
                y: y0 as i32,
            },
        ],
    })
}

fn push_side_offset_roi_box_quad(
    dst: &mut Vec<RoiBoxQuad>,
    quad: RoiBoxQuad,
    offsets: [i32; 4],
    width: usize,
    height: usize,
) {
    if let Some(candidate) = roi_box_quad_from_side_offsets(quad, offsets, width, height) {
        push_unique_roi_box_quad(dst, candidate, width, height);
    }
}

fn push_unique_roi_box_quad(
    dst: &mut Vec<RoiBoxQuad>,
    quad: RoiBoxQuad,
    width: usize,
    height: usize,
) {
    if !roi_box_quad_passes_basic_filters(quad)
        || !roi_box_quad_within_frame_slop(quad, width, height, 8)
        || dst.iter().any(|existing| existing.corners == quad.corners)
    {
        return;
    }
    dst.push(quad);
}

fn scale_roi_box_quad_about_center(quad: RoiBoxQuad, scale: f32) -> RoiBoxQuad {
    let cx = quad.corners.iter().map(|p| p.x as f32).sum::<f32>() * 0.25;
    let cy = quad.corners.iter().map(|p| p.y as f32).sum::<f32>() * 0.25;
    let mut corners = quad.corners;
    for point in &mut corners {
        point.x = (cx + (point.x as f32 - cx) * scale).round() as i32;
        point.y = (cy + (point.y as f32 - cy) * scale).round() as i32;
    }
    RoiBoxQuad { corners }
}

fn roi_box_quad_from_side_offsets(
    quad: RoiBoxQuad,
    offsets: [i32; 4],
    width: usize,
    height: usize,
) -> Option<RoiBoxQuad> {
    point_quad_from_side_offsets(quad.corners, offsets, width, height, 8)
        .map(|corners| RoiBoxQuad { corners })
}

fn point_quad_from_side_offsets(
    corners: [PointI; 4],
    offsets: [i32; 4],
    width: usize,
    height: usize,
    frame_slop: i32,
) -> Option<[PointI; 4]> {
    let mut points = [(0.0f32, 0.0f32); 4];
    for (dst, src) in points.iter_mut().zip(corners) {
        *dst = (src.x as f32, src.y as f32);
    }
    let area2 = signed_area2_points_f32(points);
    if area2.abs() <= f32::EPSILON {
        return None;
    }
    let screen_clockwise = area2 > 0.0;
    let mut lines = [FitLineF::default(); 4];
    for side in 0..4 {
        let a = points[side];
        let b = points[(side + 1) & 3];
        let dx = b.0 - a.0;
        let dy = b.1 - a.1;
        let len = (dx * dx + dy * dy).sqrt();
        if len < 4.0 {
            return None;
        }
        let ux = dx / len;
        let uy = dy / len;
        let (nx, ny) = if screen_clockwise {
            (dy / len, -dx / len)
        } else {
            (-dy / len, dx / len)
        };
        let offset = offsets[side] as f32;
        lines[side] = FitLineF::from_tuples((a.0 + nx * offset, a.1 + ny * offset), (ux, uy));
    }

    let min_x = -frame_slop;
    let min_y = -frame_slop;
    let max_x = width as f32 + frame_slop as f32;
    let max_y = height as f32 + frame_slop as f32;
    let mut adjusted = [PointI { x: 0, y: 0 }; 4];
    for index in 0..4 {
        let point = intersect_fit_lines_f32(lines[(index + 3) & 3], lines[index])?;
        if point.x < min_x as f32 || point.y < min_y as f32 || point.x > max_x || point.y > max_y {
            return None;
        }
        adjusted[index] = PointI {
            x: point.x.round() as i32,
            y: point.y.round() as i32,
        };
    }
    Some(adjusted)
}

fn roi_box_quad_passes_basic_filters(quad: RoiBoxQuad) -> bool {
    for side in 0..4 {
        let a = quad.corners[side];
        let b = quad.corners[(side + 1) & 3];
        let dx = i64::from(a.x) - i64::from(b.x);
        let dy = i64::from(a.y) - i64::from(b.y);
        if dx.saturating_mul(dx).saturating_add(dy.saturating_mul(dy)) < 16 {
            return false;
        }
    }
    signed_area2_points_f32(quad.corners.map(|p| (p.x as f32, p.y as f32))).abs() > f32::EPSILON
}

fn roi_box_quad_within_frame_slop(
    quad: RoiBoxQuad,
    width: usize,
    height: usize,
    slop: i32,
) -> bool {
    let min_x = -slop;
    let min_y = -slop;
    let max_x = width as i32 + slop;
    let max_y = height as i32 + slop;
    quad.corners
        .iter()
        .all(|p| p.x >= min_x && p.y >= min_y && p.x <= max_x && p.y <= max_y)
}

impl RunBoundaryExtremaQuadFinder {
    pub fn find(
        &self,
        args: RunBoundaryExtremaQuadArgs<'_>,
        _config: RunBoundaryExtremaQuadConfig,
        scratch: &mut RunBoundaryExtremaQuadScratch,
    ) -> RunBoundaryExtremaQuadReport {
        scratch.points.clear();
        let mut collect_scratch = CompactRunBoundaryPointCollectScratch;
        CompactRunBoundaryPointCollector.collect_into(
            CompactRunBoundaryPointCollectArgs {
                runs: args.runs,
                roi: args.roi,
                frame_width: args.frame_width,
                frame_height: args.frame_height,
            },
            CompactRunBoundaryPointCollectConfig,
            &mut collect_scratch,
            &mut scratch.points,
        );

        RunBoundaryExtremaQuadReport {
            quad: contour_extrema_quad_from_points(&scratch.points),
        }
    }
}

impl RunBoundaryExtremaQuadBatchFinder {
    pub fn find_into(
        &self,
        args: RunBoundaryExtremaQuadBatchArgs<'_>,
        config: RunBoundaryExtremaQuadBatchConfig,
        scratch: &mut RunBoundaryExtremaQuadBatchScratch,
        dst: &mut Vec<ContourExtremaQuad>,
    ) -> RunBoundaryExtremaQuadBatchReport {
        let _ = config;
        dst.clear();
        let finder = RunBoundaryExtremaQuadFinder;
        for roi in args.rois.iter().copied() {
            if let Some(quad) = finder
                .find(
                    RunBoundaryExtremaQuadArgs {
                        runs: args.runs,
                        roi,
                        frame_width: args.frame_width,
                        frame_height: args.frame_height,
                    },
                    RunBoundaryExtremaQuadConfig,
                    &mut scratch.find,
                )
                .quad
            {
                dst.push(quad);
            }
        }
        RunBoundaryExtremaQuadBatchReport {
            roi_count: args.rois.len(),
            quad_count: dst.len(),
        }
    }
}

impl ComponentRunBoundaryExtremaQuadFinder {
    pub fn find(
        &self,
        args: ComponentRunBoundaryExtremaQuadArgs<'_>,
        _config: ComponentRunBoundaryExtremaQuadConfig,
        scratch: &mut ComponentRunBoundaryExtremaQuadScratch,
    ) -> ComponentRunBoundaryExtremaQuadReport {
        scratch.points.clear();
        let x0 = args.roi.x0.min(args.frame_width);
        let x1 = args.roi.x1.min(args.frame_width);
        let y0 = args.roi.y0.min(args.frame_height);
        let y1 = args.roi.y1.min(args.frame_height);
        if x0 >= x1 || y0 >= y1 || args.row_offsets.len() < y1.saturating_add(1) {
            return ComponentRunBoundaryExtremaQuadReport::default();
        }

        for y in y0..y1 {
            let start = args.row_offsets[y].min(args.runs.len());
            let end = args.row_offsets[y + 1].min(args.runs.len());
            if start >= end {
                continue;
            }
            let row_runs = &args.runs[start..end];
            let first = row_runs.partition_point(|run| run.end_x as usize <= x0);
            if first >= row_runs.len() {
                continue;
            }
            let last_exclusive =
                first + row_runs[first..].partition_point(|run| (run.start_x as usize) < x1);
            if last_exclusive <= first {
                continue;
            }
            let last = last_exclusive - 1;
            let start_x = (row_runs[first].start_x as usize).max(x0).min(x1);
            let end_x = (row_runs[last].end_x as usize).min(x1);
            if start_x >= end_x {
                continue;
            }
            let sx = start_x as i32;
            let ex = end_x as i32;
            let y_top = y as i32;
            let y_bottom = y.saturating_add(1).min(args.frame_height) as i32;
            scratch.points.push(PointI { x: sx, y: y_top });
            scratch.points.push(PointI { x: sx, y: y_bottom });
            scratch.points.push(PointI { x: ex, y: y_top });
            scratch.points.push(PointI { x: ex, y: y_bottom });
        }

        ComponentRunBoundaryExtremaQuadReport {
            quad: contour_extrema_quad_from_points(&scratch.points),
        }
    }
}

impl ComponentRunEntryBoundaryExtremaQuadFinder {
    pub fn find<R: ComponentRunSpanEntry>(
        &self,
        args: ComponentRunEntryBoundaryExtremaQuadArgs<'_, R>,
        config: ComponentRunEntryBoundaryExtremaQuadConfig,
        scratch: &mut ComponentRunEntryBoundaryExtremaQuadScratch,
    ) -> ComponentRunEntryBoundaryExtremaQuadReport {
        scratch.runs.clear();
        scratch.runs.extend(
            args.runs
                .iter()
                .copied()
                .map(|run| run.to_component_run_span()),
        );
        ComponentRunBoundaryExtremaQuadFinder.find(
            ComponentRunBoundaryExtremaQuadArgs {
                runs: scratch.runs.as_slice(),
                row_offsets: args.row_offsets,
                roi: args.roi,
                frame_width: args.frame_width,
                frame_height: args.frame_height,
            },
            config,
            &mut scratch.find,
        )
    }
}

impl ComponentRunEntryBoundaryExtremaQuadCleaner {
    pub fn new(_config: ComponentRunEntryBoundaryExtremaQuadCleanConfig) -> Self {
        Self {
            finder: ComponentRunEntryBoundaryExtremaQuadFinder,
        }
    }

    pub fn config(&self) -> ComponentRunEntryBoundaryExtremaQuadCleanConfig {
        ComponentRunEntryBoundaryExtremaQuadConfig::default()
    }

    pub fn find<R: ComponentRunSpanEntry>(
        &self,
        args: ComponentRunEntryBoundaryExtremaQuadCleanArgs<'_, R>,
        config: ComponentRunEntryBoundaryExtremaQuadCleanConfig,
        scratch: &mut ComponentRunEntryBoundaryExtremaQuadCleanScratch,
    ) -> ComponentRunEntryBoundaryExtremaQuadCleanReport {
        self.finder.find(args, config, scratch)
    }
}

impl ComponentBoundaryExtremaQuadCornersAppender {
    pub fn new(config: ComponentBoundaryExtremaQuadCornersAppendConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentBoundaryExtremaQuadCornersAppendConfig {
        self.config
    }

    pub fn append(
        &self,
        args: ComponentBoundaryExtremaQuadCornersAppendArgs<'_>,
        _scratch: &mut ComponentBoundaryExtremaQuadCornersAppendScratch,
    ) -> ComponentBoundaryExtremaQuadCornersAppendReport {
        if self.config.reserve_for_source {
            args.corners.reserve(args.quads.len());
        }
        let before = args.corners.len();
        let mut skipped_quad_count = 0usize;
        for component_quad in args.quads.iter().copied() {
            let corners = component_quad.quad.corners;
            if self.config.filter_basic && !point_quad_i_passes_basic_filters(corners) {
                skipped_quad_count = skipped_quad_count.saturating_add(1);
                continue;
            }
            args.corners.push(corners);
        }
        ComponentBoundaryExtremaQuadCornersAppendReport {
            source_quad_count: args.quads.len(),
            appended_quad_count: args.corners.len().saturating_sub(before),
            skipped_quad_count,
        }
    }
}

impl Default for ComponentBoundaryExtremaQuadCornersAppender {
    fn default() -> Self {
        Self::new(ComponentBoundaryExtremaQuadCornersAppendConfig::default())
    }
}

impl ComponentBoundaryExtremaQuadCornersAppendCleaner {
    pub fn new(config: ComponentBoundaryExtremaQuadCornersAppendCleanConfig) -> Self {
        Self {
            appender: ComponentBoundaryExtremaQuadCornersAppender::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundaryExtremaQuadCornersAppendCleanConfig {
        self.appender.config()
    }

    pub fn append(
        &self,
        args: ComponentBoundaryExtremaQuadCornersAppendCleanArgs<'_>,
        scratch: &mut ComponentBoundaryExtremaQuadCornersAppendCleanScratch,
    ) -> ComponentBoundaryExtremaQuadCornersAppendCleanReport {
        self.appender.append(args, scratch)
    }
}

impl Default for ComponentBoundaryExtremaQuadCornersAppendCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundaryExtremaQuadCornersAppendConfig::default())
    }
}

impl ComponentBoundaryExtremaQuadItemsAppender {
    pub fn new(config: ComponentBoundaryExtremaQuadItemsAppendConfig) -> Self {
        Self {
            appender: ComponentBoundaryExtremaQuadCornersAppender::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundaryExtremaQuadItemsAppendConfig {
        self.appender.config()
    }

    pub fn append<T>(
        &self,
        args: ComponentBoundaryExtremaQuadItemsAppendArgs<'_, T>,
        _scratch: &mut ComponentBoundaryExtremaQuadItemsAppendScratch,
    ) -> ComponentBoundaryExtremaQuadItemsAppendReport
    where
        T: From<[PointI; 4]>,
    {
        if self.config().reserve_for_source {
            args.items.reserve(args.quads.len());
        }
        let before = args.items.len();
        let mut skipped_quad_count = 0usize;
        for component_quad in args.quads.iter().copied() {
            let corners = component_quad.quad.corners;
            if self.config().filter_basic && !point_quad_i_passes_basic_filters(corners) {
                skipped_quad_count = skipped_quad_count.saturating_add(1);
                continue;
            }
            args.items.push(T::from(corners));
        }
        ComponentBoundaryExtremaQuadItemsAppendReport {
            source_quad_count: args.quads.len(),
            appended_quad_count: args.items.len().saturating_sub(before),
            skipped_quad_count,
        }
    }
}

impl Default for ComponentBoundaryExtremaQuadItemsAppender {
    fn default() -> Self {
        Self::new(ComponentBoundaryExtremaQuadItemsAppendConfig::default())
    }
}

impl ComponentBoundaryExtremaQuadItemsAppendCleaner {
    pub fn new(config: ComponentBoundaryExtremaQuadItemsAppendCleanConfig) -> Self {
        Self {
            appender: ComponentBoundaryExtremaQuadItemsAppender::new(config),
        }
    }

    pub fn config(&self) -> ComponentBoundaryExtremaQuadItemsAppendCleanConfig {
        self.appender.config()
    }

    pub fn append<T>(
        &self,
        args: ComponentBoundaryExtremaQuadItemsAppendCleanArgs<'_, T>,
        scratch: &mut ComponentBoundaryExtremaQuadItemsAppendCleanScratch,
    ) -> ComponentBoundaryExtremaQuadItemsAppendCleanReport
    where
        T: From<[PointI; 4]>,
    {
        self.appender.append(args, scratch)
    }
}

impl Default for ComponentBoundaryExtremaQuadItemsAppendCleaner {
    fn default() -> Self {
        Self::new(ComponentBoundaryExtremaQuadItemsAppendConfig::default())
    }
}

impl ComponentRunEntryBoundaryExtremaBatchFinder {
    pub fn find_into<R: ComponentRunSpanEntry>(
        &self,
        args: ComponentRunEntryBoundaryExtremaBatchArgs<'_, R>,
        _config: ComponentRunEntryBoundaryExtremaBatchConfig,
        scratch: &mut ComponentRunEntryBoundaryExtremaBatchScratch,
        dst: &mut Vec<ComponentBoundaryExtremaQuad>,
    ) -> ComponentRunEntryBoundaryExtremaBatchReport {
        dst.clear();
        let label_count = args.active_roots.len();
        if label_count == 0 {
            scratch.extrema.clear();
            return ComponentRunEntryBoundaryExtremaBatchReport::default();
        }

        scratch
            .extrema
            .resize(label_count, BoundaryExtremaState::empty());
        for state in &mut scratch.extrema {
            state.reset();
        }

        let mut report = ComponentRunEntryBoundaryExtremaBatchReport {
            active_roots: args
                .active_roots
                .iter()
                .filter(|active| **active != 0)
                .count(),
            visited_runs: args.runs.len(),
            ..ComponentRunEntryBoundaryExtremaBatchReport::default()
        };

        for run in args.runs.iter().copied() {
            let root = run.component_label();
            if root >= label_count || args.active_roots[root] == 0 {
                continue;
            }
            scratch.extrema[root].update_run(
                run.component_y().min(args.frame_height),
                run.component_x0().min(args.frame_width),
                run.component_x1().min(args.frame_width),
                args.frame_height,
            );
            report.updated_runs = report.updated_runs.saturating_add(1);
        }

        for root in 0..label_count {
            if args.active_roots[root] == 0 {
                continue;
            }
            if let Some(quad) = scratch.extrema[root].quad() {
                dst.push(ComponentBoundaryExtremaQuad { root, quad });
            }
        }
        report.quads = dst.len();
        report
    }
}

impl ComponentRunEntryRoiBoundaryExtremaBatchFinder {
    pub fn new(config: ComponentRunEntryRoiBoundaryExtremaBatchConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ComponentRunEntryRoiBoundaryExtremaBatchConfig {
        self.config
    }

    pub fn find_into<R: ComponentRunSpanEntry>(
        &self,
        args: ComponentRunEntryRoiBoundaryExtremaBatchArgs<'_, R>,
        _scratch: &mut ComponentRunEntryRoiBoundaryExtremaBatchScratch,
        dst: &mut Vec<ContourExtremaQuad>,
    ) -> ComponentRunEntryRoiBoundaryExtremaBatchReport {
        let before = dst.len();
        let mut report = ComponentRunEntryRoiBoundaryExtremaBatchReport {
            roi_count: args.rois.len(),
            ..ComponentRunEntryRoiBoundaryExtremaBatchReport::default()
        };

        for roi in args.rois.iter().copied() {
            let x0 = args.bbox.x0.max(roi.x0).min(args.frame_width);
            let y0 = args.bbox.y0.max(roi.y0).min(args.frame_height);
            let x1 = args.bbox.x1.min(roi.x1).min(args.frame_width);
            let y1 = args.bbox.y1.min(roi.y1).min(args.frame_height);
            let intersection_area = x1.saturating_sub(x0).saturating_mul(y1.saturating_sub(y0));
            if x0 >= x1 || y0 >= y1 || intersection_area < self.config.min_roi_intersection_area {
                continue;
            }

            let mut min_sum = i32::MAX;
            let mut max_sum = i32::MIN;
            let mut min_diff = i32::MAX;
            let mut max_diff = i32::MIN;
            let mut min_sum_point = PointI { x: 0, y: 0 };
            let mut max_sum_point = PointI { x: 0, y: 0 };
            let mut min_diff_point = PointI { x: 0, y: 0 };
            let mut max_diff_point = PointI { x: 0, y: 0 };
            let mut points_seen = 0usize;

            for run in args.runs.iter().copied() {
                let label = run.component_label();
                let run_root = if args.labels_rooted {
                    label
                } else if let Some(parent) = args.parent {
                    component_label_find_readonly(parent, label)
                } else {
                    label
                };
                if run_root != args.root {
                    continue;
                }
                let y = run.component_y();
                if y < y0 || y >= y1 {
                    continue;
                }
                let start_x = run.component_x0().max(x0).min(x1);
                let end_x = run.component_x1().min(x1);
                if start_x >= end_x {
                    continue;
                }
                report.visited_run_count = report.visited_run_count.saturating_add(1);
                update_boundary_extrema_run_slots(
                    y,
                    start_x,
                    end_x,
                    args.frame_height,
                    &mut min_sum,
                    &mut max_sum,
                    &mut min_diff,
                    &mut max_diff,
                    &mut min_sum_point,
                    &mut max_sum_point,
                    &mut min_diff_point,
                    &mut max_diff_point,
                    &mut points_seen,
                );
            }

            if let Some(quad) = boundary_extrema_quad_from_slots(
                min_sum,
                max_sum,
                min_diff,
                max_diff,
                min_sum_point,
                max_sum_point,
                min_diff_point,
                max_diff_point,
                points_seen,
            ) {
                dst.push(quad);
            }
        }

        report.quad_count = dst.len().saturating_sub(before);
        report
    }
}

impl Default for ComponentRunEntryRoiBoundaryExtremaBatchFinder {
    fn default() -> Self {
        Self::new(ComponentRunEntryRoiBoundaryExtremaBatchConfig::default())
    }
}

pub type ComponentRunEntryRoiBoundaryExtremaBatchCleanArgs<'a, R> =
    ComponentRunEntryRoiBoundaryExtremaBatchArgs<'a, R>;
pub type ComponentRunEntryRoiBoundaryExtremaBatchCleanConfig =
    ComponentRunEntryRoiBoundaryExtremaBatchConfig;
pub type ComponentRunEntryRoiBoundaryExtremaBatchCleanReport =
    ComponentRunEntryRoiBoundaryExtremaBatchReport;
pub type ComponentRunEntryRoiBoundaryExtremaBatchCleanScratch =
    ComponentRunEntryRoiBoundaryExtremaBatchScratch;

pub struct ComponentRunEntryRoiBoundaryExtremaBatchCleaner {
    finder: ComponentRunEntryRoiBoundaryExtremaBatchFinder,
}

impl ComponentRunEntryRoiBoundaryExtremaBatchCleaner {
    pub fn new(config: ComponentRunEntryRoiBoundaryExtremaBatchCleanConfig) -> Self {
        Self {
            finder: ComponentRunEntryRoiBoundaryExtremaBatchFinder::new(config),
        }
    }

    pub fn config(&self) -> ComponentRunEntryRoiBoundaryExtremaBatchCleanConfig {
        self.finder.config()
    }

    pub fn find_into<R: ComponentRunSpanEntry>(
        &self,
        args: ComponentRunEntryRoiBoundaryExtremaBatchCleanArgs<'_, R>,
        scratch: &mut ComponentRunEntryRoiBoundaryExtremaBatchCleanScratch,
        dst: &mut Vec<ContourExtremaQuad>,
    ) -> ComponentRunEntryRoiBoundaryExtremaBatchCleanReport {
        self.finder.find_into(args, scratch, dst)
    }
}

impl Default for ComponentRunEntryRoiBoundaryExtremaBatchCleaner {
    fn default() -> Self {
        Self::new(ComponentRunEntryRoiBoundaryExtremaBatchCleanConfig::default())
    }
}

impl MaskBoundaryExtremaQuadFinder {
    pub fn find(
        &self,
        args: MaskBoundaryExtremaQuadArgs<'_>,
        _config: MaskBoundaryExtremaQuadConfig,
        scratch: &mut MaskBoundaryExtremaQuadScratch,
    ) -> MaskBoundaryExtremaQuadReport {
        let x0 = args.roi.x0.min(args.frame_width);
        let x1 = args.roi.x1.min(args.frame_width);
        let y0 = args.roi.y0.min(args.frame_height);
        let y1 = args.roi.y1.min(args.frame_height);
        if x0 >= x1
            || y0 >= y1
            || args.mask.len() < args.frame_width.saturating_mul(args.frame_height)
        {
            scratch.extrema.reset();
            return MaskBoundaryExtremaQuadReport::default();
        }

        scratch.extrema.reset();
        for y in y0..y1 {
            let row_start = y.saturating_mul(args.frame_width);
            let row = &args.mask[row_start + x0..row_start + x1];
            let mut local_x = 0usize;
            while local_x < row.len() {
                while local_x < row.len() && row[local_x] == 0 {
                    local_x += 1;
                }
                if local_x >= row.len() {
                    break;
                }
                let run_start = local_x;
                while local_x < row.len() && row[local_x] != 0 {
                    local_x += 1;
                }
                let start_x = x0 + run_start;
                let end_x = x0 + local_x;
                if start_x < end_x {
                    scratch
                        .extrema
                        .update_run(y, start_x, end_x, args.frame_height);
                }
            }
        }

        MaskBoundaryExtremaQuadReport {
            quad: scratch.extrema.quad(),
        }
    }
}

impl MaskBoundaryExtremaQuadBatchFinder {
    pub fn find_into(
        &self,
        args: MaskBoundaryExtremaQuadBatchArgs<'_>,
        config: MaskBoundaryExtremaQuadBatchConfig,
        scratch: &mut MaskBoundaryExtremaQuadBatchScratch,
        dst: &mut Vec<ContourExtremaQuad>,
    ) -> MaskBoundaryExtremaQuadBatchReport {
        let _ = config;
        dst.clear();
        let finder = MaskBoundaryExtremaQuadFinder;
        for roi in args.rois.iter().copied() {
            if let Some(quad) = finder
                .find(
                    MaskBoundaryExtremaQuadArgs {
                        mask: args.mask,
                        roi,
                        frame_width: args.frame_width,
                        frame_height: args.frame_height,
                    },
                    MaskBoundaryExtremaQuadConfig,
                    &mut scratch.find,
                )
                .quad
            {
                dst.push(quad);
            }
        }
        MaskBoundaryExtremaQuadBatchReport {
            roi_count: args.rois.len(),
            quad_count: dst.len(),
        }
    }
}

impl RunSpanBoundaryExtremaQuadFinder {
    pub fn find<R: HullRunSpanEntry>(
        &self,
        args: RunSpanBoundaryExtremaQuadArgs<'_, R>,
        _config: RunSpanBoundaryExtremaQuadConfig,
        scratch: &mut RunSpanBoundaryExtremaQuadScratch,
    ) -> RunSpanBoundaryExtremaQuadReport {
        scratch.extrema.reset();
        let mut run_count = 0usize;
        for run in args.runs.iter().copied() {
            let y = run.y();
            let x0 = run.x0().min(args.frame_width);
            let x1 = run.x1().min(args.frame_width);
            if x0 < x1 && y < args.frame_height {
                scratch.extrema.update_run(y, x0, x1, args.frame_height);
                run_count = run_count.saturating_add(1);
            }
        }

        RunSpanBoundaryExtremaQuadReport {
            quad: scratch.extrema.quad(),
            run_count,
        }
    }
}

impl HullRunSpanEntry for eidos_mask::BinaryRun {
    fn y(self) -> usize {
        self.y as usize
    }

    fn x0(self) -> usize {
        self.start_x as usize
    }

    fn x1(self) -> usize {
        self.end_x as usize
    }
}

impl HullRunSpanEntry for eidos_mask::ComponentRunRecord {
    fn y(self) -> usize {
        self.y as usize
    }

    fn x0(self) -> usize {
        self.x0 as usize
    }

    fn x1(self) -> usize {
        self.x1 as usize
    }
}

impl CompactRunBoundaryPointCollector {
    pub fn collect_into(
        &self,
        args: CompactRunBoundaryPointCollectArgs<'_>,
        _config: CompactRunBoundaryPointCollectConfig,
        _scratch: &mut CompactRunBoundaryPointCollectScratch,
        dst: &mut Vec<PointI>,
    ) -> CompactRunBoundaryPointCollectReport {
        dst.clear();
        let x0 = args.roi.x0.min(args.frame_width);
        let x1 = args.roi.x1.min(args.frame_width);
        let y0 = args.roi.y0.min(args.frame_height);
        let y1 = args.roi.y1.min(args.frame_height);
        if x0 >= x1 || y0 >= y1 || y1 > args.runs.row_offsets().len().saturating_sub(1) {
            return CompactRunBoundaryPointCollectReport::default();
        }

        let row_offsets = args.runs.row_offsets();
        let all_runs = args.runs.runs();
        let mut run_count = 0usize;
        for y in y0..y1 {
            let row_runs = &all_runs[row_offsets[y]..row_offsets[y + 1]];
            let first = row_runs.partition_point(|run| run.end_x as usize <= x0);
            let last = first + row_runs[first..].partition_point(|run| (run.start_x as usize) < x1);
            for run in &row_runs[first..last] {
                let start_x = (run.start_x as usize).max(x0);
                let end_x = (run.end_x as usize).min(x1);
                if start_x >= end_x {
                    continue;
                }
                let sx = start_x as i32;
                let ex = end_x as i32;
                let y_top = y as i32;
                let y_bottom = y.saturating_add(1).min(args.frame_height) as i32;
                dst.push(PointI { x: sx, y: y_top });
                dst.push(PointI { x: ex, y: y_top });
                dst.push(PointI { x: sx, y: y_bottom });
                dst.push(PointI { x: ex, y: y_bottom });
                run_count = run_count.saturating_add(1);
            }
        }

        CompactRunBoundaryPointCollectReport {
            point_count: dst.len(),
            run_count,
        }
    }
}

impl CompactRunHullDpQuadFinder {
    pub fn new(config: CompactRunHullDpQuadConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> CompactRunHullDpQuadConfig {
        self.config
    }

    pub fn find(
        &self,
        args: CompactRunHullDpQuadArgs<'_>,
        scratch: &mut CompactRunHullDpQuadScratch,
    ) -> CompactRunHullDpQuadReport {
        scratch.boundary_points.clear();
        let collect_report = CompactRunBoundaryPointCollector.collect_into(
            CompactRunBoundaryPointCollectArgs {
                runs: args.runs,
                roi: args.roi,
                frame_width: args.frame_width,
                frame_height: args.frame_height,
            },
            self.config.boundary_points,
            &mut scratch.boundary_point_collect,
            &mut scratch.boundary_points,
        );
        if scratch.boundary_points.len() < 4 {
            return CompactRunHullDpQuadReport {
                boundary_points: collect_report.point_count,
                runs: collect_report.run_count,
                ..CompactRunHullDpQuadReport::default()
            };
        }

        let hull_dp_report = BoundaryPointsHullDpQuadFinder::new(self.config.hull_dp).find(
            BoundaryPointsHullDpQuadArgs {
                points: &scratch.boundary_points,
            },
            &mut scratch.hull_dp_quad,
        );
        CompactRunHullDpQuadReport {
            quad: hull_dp_report.quad,
            boundary_points: collect_report.point_count,
            runs: collect_report.run_count,
        }
    }
}

impl Default for CompactRunHullDpQuadFinder {
    fn default() -> Self {
        Self::new(CompactRunHullDpQuadConfig::default())
    }
}

impl CompactRunComponentHullDpQuadBatchFinder {
    pub fn new(config: CompactRunComponentHullDpQuadBatchConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> &CompactRunComponentHullDpQuadBatchConfig {
        &self.config
    }

    pub fn find_into(
        &self,
        args: CompactRunComponentHullDpQuadBatchArgs<'_>,
        scratch: &mut CompactRunComponentHullDpQuadBatchScratch,
        dst: &mut Vec<ContourExtremaQuad>,
    ) -> crate::EidosResult<CompactRunComponentHullDpQuadBatchReport> {
        dst.clear();
        if args.rois.is_empty() {
            return Ok(CompactRunComponentHullDpQuadBatchReport::default());
        }

        let components = args
            .component_finder
            .apply_compact_run_image_without_label_image_with_component_filter(
                args.runs,
                self.config.component_filter,
            )?;
        dst.reserve(components.items.len());
        let compact_run_hull_dp_finder = CompactRunHullDpQuadFinder::new(self.config.hull_dp);
        let hull_dp_union_quad_gate = HullDpUnionQuadGate::new(self.config.union_gate);
        let mut report = CompactRunComponentHullDpQuadBatchReport {
            component_count: components.items.len(),
            roi_count: args.rois.len(),
            ..CompactRunComponentHullDpQuadBatchReport::default()
        };

        for component in components.items.iter().copied() {
            let bbox = HalfOpenBoxU {
                x0: component.min_x as usize,
                y0: component.min_y as usize,
                x1: component.max_x.saturating_add(1) as usize,
                y1: component.max_y.saturating_add(1) as usize,
            };
            if !args
                .rois
                .iter()
                .copied()
                .any(|roi| roi.intersection_area(bbox) > 0)
            {
                continue;
            }
            report.visited_component_count = report.visited_component_count.saturating_add(1);

            let Some(quad) = compact_run_hull_dp_finder
                .find(
                    CompactRunHullDpQuadArgs {
                        runs: args.runs,
                        roi: bbox,
                        frame_width: args.frame_width,
                        frame_height: args.frame_height,
                    },
                    &mut scratch.hull_dp,
                )
                .quad
            else {
                continue;
            };

            if self.config.filter_for_union
                && !hull_dp_union_quad_gate
                    .evaluate(
                        HullDpUnionQuadGateArgs {
                            corners: quad.corners,
                            frame_width: args.frame_width,
                            frame_height: args.frame_height,
                        },
                        &mut scratch.union_gate,
                    )
                    .passes
            {
                report.union_reject_count = report.union_reject_count.saturating_add(1);
                continue;
            }

            dst.push(quad);
        }
        report.quad_count = dst.len();
        Ok(report)
    }
}

impl CompactRunComponentHullDpQuadBatchCleaner {
    pub fn new(config: CompactRunComponentHullDpQuadBatchCleanConfig) -> Self {
        Self {
            finder: CompactRunComponentHullDpQuadBatchFinder::new(config),
        }
    }

    pub fn config(&self) -> &CompactRunComponentHullDpQuadBatchCleanConfig {
        self.finder.config()
    }

    pub fn find_into(
        &self,
        args: CompactRunComponentHullDpQuadBatchCleanArgs<'_>,
        scratch: &mut CompactRunComponentHullDpQuadBatchCleanScratch,
        dst: &mut Vec<ContourExtremaQuad>,
    ) -> crate::EidosResult<CompactRunComponentHullDpQuadBatchCleanReport> {
        self.finder.find_into(args, scratch, dst)
    }
}

impl Default for CompactRunComponentHullDpQuadBatchFinder {
    fn default() -> Self {
        Self::new(CompactRunComponentHullDpQuadBatchConfig::default())
    }
}

impl ComponentRunBoundaryPointCollector {
    pub fn collect_into(
        &self,
        args: ComponentRunBoundaryPointCollectArgs<'_>,
        _config: ComponentRunBoundaryPointCollectConfig,
        _scratch: &mut ComponentRunBoundaryPointCollectScratch,
        dst: &mut Vec<PointI>,
    ) -> ComponentRunBoundaryPointCollectReport {
        dst.clear();
        let x0 = args.roi.x0.min(args.frame_width);
        let x1 = args.roi.x1.min(args.frame_width);
        let y0 = args.roi.y0.min(args.frame_height);
        let y1 = args.roi.y1.min(args.frame_height);
        if x0 >= x1 || y0 >= y1 || args.row_offsets.len() < y1.saturating_add(1) {
            return ComponentRunBoundaryPointCollectReport::default();
        }

        let mut run_count = 0usize;
        for y in y0..y1 {
            let start = args.row_offsets[y].min(args.runs.len());
            let end = args.row_offsets[y + 1].min(args.runs.len());
            if start >= end {
                continue;
            }
            let row_runs = &args.runs[start..end];
            let first = row_runs.partition_point(|run| run.end_x as usize <= x0);
            let last = first + row_runs[first..].partition_point(|run| (run.start_x as usize) < x1);
            for run in &row_runs[first..last] {
                let start_x = (run.start_x as usize).max(x0).min(x1);
                let end_x = (run.end_x as usize).min(x1);
                if start_x >= end_x {
                    continue;
                }
                let sx = start_x as i32;
                let ex = end_x as i32;
                let y_top = y as i32;
                let y_bottom = y.saturating_add(1).min(args.frame_height) as i32;
                dst.push(PointI { x: sx, y: y_top });
                dst.push(PointI { x: sx, y: y_bottom });
                dst.push(PointI { x: ex, y: y_top });
                dst.push(PointI { x: ex, y: y_bottom });
                run_count = run_count.saturating_add(1);
            }
        }

        ComponentRunBoundaryPointCollectReport {
            point_count: dst.len(),
            run_count,
        }
    }
}

#[cfg(test)]
mod roi_box_quad_tests {
    use super::*;

    /// The side-length check takes exact differences: opposite corners
    /// `i32::MAX` apart are a long side, not a wrapped one-pixel side.
    #[test]
    fn basic_filters_take_exact_sides_across_the_i32_range() {
        let p = |x, y| PointI { x, y };
        let wide = RoiBoxQuad {
            corners: [
                p(i32::MAX, i32::MAX),
                p(i32::MIN, i32::MAX),
                p(i32::MIN, i32::MIN),
                p(i32::MAX, i32::MIN),
            ],
        };
        assert!(roi_box_quad_passes_basic_filters(wide));
        let small = RoiBoxQuad {
            corners: [p(3, 3), p(0, 3), p(0, 0), p(3, 0)],
        };
        assert!(!roi_box_quad_passes_basic_filters(small));
    }

    #[test]
    fn builds_roi_box_quad_with_frame_clamp() {
        let quad = roi_box_quad(
            HalfOpenBoxU {
                x0: 2,
                y0: 3,
                x1: 20,
                y1: 30,
            },
            12,
            10,
        )
        .unwrap();

        assert_eq!(
            quad,
            RoiBoxQuad {
                corners: [
                    PointI { x: 11, y: 9 },
                    PointI { x: 2, y: 9 },
                    PointI { x: 2, y: 3 },
                    PointI { x: 11, y: 3 },
                ],
            }
        );
    }

    #[test]
    fn rejects_tiny_roi_box_quad() {
        assert_eq!(
            roi_box_quad(
                HalfOpenBoxU {
                    x0: 2,
                    y0: 3,
                    x1: 5,
                    y1: 9,
                },
                12,
                10,
            ),
            None
        );
    }

    #[test]
    fn expands_roi_box_quads_with_scale_and_offsets() {
        let rois = [HalfOpenBoxU {
            x0: 10,
            y0: 10,
            x1: 30,
            y1: 30,
        }];
        let expander = RoiBoxQuadExpander::new(RoiBoxQuadExpandConfig {
            scales_x100: &[120],
            single_side_offsets: &[2],
            pair_side_offsets: &[3],
        });
        let mut scratch = RoiBoxQuadExpandScratch;
        let mut dst = Vec::new();

        let report = expander.expand_into(
            RoiBoxQuadExpandArgs {
                rois: &rois,
                frame_width: 64,
                frame_height: 64,
            },
            &mut scratch,
            &mut dst,
        );

        assert_eq!(report.quads, dst.len());
        assert!(dst.len() >= 8);
        assert_eq!(dst[0], roi_box_quad(rois[0], 64, 64).unwrap());
        assert!(dst.iter().any(|quad| {
            quad.corners[0].x > 29
                && quad.corners[0].y > 29
                && quad.corners[2].x < 10
                && quad.corners[2].y < 10
        }));
    }

    #[test]
    fn offsets_point_quad_sides() {
        let finder = PointQuadSideOffsetFinder::new(PointQuadSideOffsetConfig { frame_slop: 8 });
        let mut scratch = PointQuadSideOffsetScratch;

        let report = finder.find(
            PointQuadSideOffsetArgs {
                corners: [
                    PointI { x: 19, y: 19 },
                    PointI { x: 10, y: 19 },
                    PointI { x: 10, y: 10 },
                    PointI { x: 19, y: 10 },
                ],
                offsets: [2, 2, 2, 2],
                frame_width: 32,
                frame_height: 32,
            },
            &mut scratch,
        );

        let corners = report.corners.unwrap();
        let min_x = corners.iter().map(|point| point.x).min().unwrap();
        let max_x = corners.iter().map(|point| point.x).max().unwrap();
        let min_y = corners.iter().map(|point| point.y).min().unwrap();
        let max_y = corners.iter().map(|point| point.y).max().unwrap();
        assert!(min_x < 10);
        assert!(min_y < 10);
        assert!(max_x > 19);
        assert!(max_y > 19);
    }

    #[test]
    fn hull_dp_union_bbox_gate_rejects_small_candidates() {
        let gate = HullDpUnionBboxGate::default();
        let mut scratch = HullDpUnionBboxGateScratch;

        let report = gate.evaluate(
            HullDpUnionBboxGateArgs {
                bbox: HalfOpenBoxU {
                    x0: 10,
                    y0: 10,
                    x1: 20,
                    y1: 20,
                },
                bbox_area: 100,
                frame_width: 100,
                frame_height: 100,
            },
            &mut scratch,
        );

        assert!(!report.passes);
        assert_eq!(
            report.reject_reason,
            Some(HullDpUnionGateRejectReason::BboxAreaTooSmall)
        );
    }

    #[test]
    fn hull_dp_union_bbox_gate_rejects_frame_noise_regions() {
        let gate = HullDpUnionBboxGate::default();
        let mut scratch = HullDpUnionBboxGateScratch;

        let lower_band = gate.evaluate(
            HullDpUnionBboxGateArgs {
                bbox: HalfOpenBoxU {
                    x0: 10,
                    y0: 90,
                    x1: 110,
                    y1: 100,
                },
                bbox_area: 1_000,
                frame_width: 200,
                frame_height: 100,
            },
            &mut scratch,
        );
        let upper_left = gate.evaluate(
            HullDpUnionBboxGateArgs {
                bbox: HalfOpenBoxU {
                    x0: 0,
                    y0: 0,
                    x1: 20,
                    y1: 20,
                },
                bbox_area: 1_000,
                frame_width: 200,
                frame_height: 200,
            },
            &mut scratch,
        );
        let right_edge = gate.evaluate(
            HullDpUnionBboxGateArgs {
                bbox: HalfOpenBoxU {
                    x0: 94,
                    y0: 10,
                    x1: 100,
                    y1: 180,
                },
                bbox_area: 1_020,
                frame_width: 100,
                frame_height: 200,
            },
            &mut scratch,
        );

        assert_eq!(
            lower_band.reject_reason,
            Some(HullDpUnionGateRejectReason::LowerBandSmall)
        );
        assert_eq!(
            upper_left.reject_reason,
            Some(HullDpUnionGateRejectReason::UpperLeftSmall)
        );
        assert_eq!(
            right_edge.reject_reason,
            Some(HullDpUnionGateRejectReason::RightEdgeSmall)
        );
    }

    #[test]
    fn hull_dp_union_bbox_gate_accepts_normal_candidate() {
        let gate = HullDpUnionBboxGate::default();
        let mut scratch = HullDpUnionBboxGateScratch;

        let report = gate.evaluate(
            HullDpUnionBboxGateArgs {
                bbox: HalfOpenBoxU {
                    x0: 60,
                    y0: 40,
                    x1: 260,
                    y1: 240,
                },
                bbox_area: 40_000,
                frame_width: 320,
                frame_height: 320,
            },
            &mut scratch,
        );

        assert!(report.passes);
        assert_eq!(report.reject_reason, None);
    }

    #[test]
    fn hull_dp_union_quad_gate_rejects_small_candidates() {
        let gate = HullDpUnionQuadGate::default();
        let mut scratch = HullDpUnionQuadGateScratch;

        let report = gate.evaluate(
            HullDpUnionQuadGateArgs {
                corners: [
                    PointI { x: 0, y: 0 },
                    PointI { x: 10, y: 0 },
                    PointI { x: 10, y: 10 },
                    PointI { x: 0, y: 10 },
                ],
                frame_width: 100,
                frame_height: 100,
            },
            &mut scratch,
        );

        assert!(!report.passes);
        assert_eq!(
            report.reject_reason,
            Some(HullDpUnionGateRejectReason::QuadAreaTooSmall)
        );
    }

    #[test]
    fn hull_dp_union_quad_gate_rejects_right_edge_noise() {
        let gate = HullDpUnionQuadGate::default();
        let mut scratch = HullDpUnionQuadGateScratch;

        let report = gate.evaluate(
            HullDpUnionQuadGateArgs {
                corners: [
                    PointI { x: 99, y: 200 },
                    PointI { x: 94, y: 200 },
                    PointI { x: 94, y: 0 },
                    PointI { x: 99, y: 0 },
                ],
                frame_width: 100,
                frame_height: 400,
            },
            &mut scratch,
        );

        assert!(!report.passes);
        assert_eq!(
            report.reject_reason,
            Some(HullDpUnionGateRejectReason::RightEdgeSmall)
        );
    }

    #[test]
    fn hull_dp_union_quad_gate_accepts_normal_candidate() {
        let gate = HullDpUnionQuadGate::default();
        let mut scratch = HullDpUnionQuadGateScratch;

        let report = gate.evaluate(
            HullDpUnionQuadGateArgs {
                corners: [
                    PointI { x: 60, y: 60 },
                    PointI { x: 20, y: 60 },
                    PointI { x: 20, y: 20 },
                    PointI { x: 60, y: 20 },
                ],
                frame_width: 100,
                frame_height: 100,
            },
            &mut scratch,
        );

        assert!(report.passes);
        assert_eq!(report.reject_reason, None);
    }

    #[test]
    fn builds_sliver_diagonal_completion_candidates() {
        let mut dst = Vec::new();
        let mut scratch = SliverDiagonalCompletionScratch;

        let report = SliverDiagonalCompletionBuilder::new(SliverDiagonalCompletionConfig {
            min_major_len: 16.0,
            min_aspect: 4.0,
            ratio: 0.40,
        })
        .append_into(
            SliverDiagonalCompletionArgs {
                corners: [
                    PointI { x: 0, y: 0 },
                    PointI { x: 40, y: 0 },
                    PointI { x: 40, y: 2 },
                    PointI { x: 0, y: 2 },
                ],
            },
            &mut scratch,
            &mut dst,
        );

        assert_eq!(report, SliverDiagonalCompletionReport { variants: 2 });
        assert_eq!(
            dst,
            vec![
                ContourExtremaQuad {
                    corners: [
                        PointI { x: 20, y: -8 },
                        PointI { x: 40, y: 0 },
                        PointI { x: 20, y: 8 },
                        PointI { x: 0, y: 0 },
                    ],
                },
                ContourExtremaQuad {
                    corners: [
                        PointI { x: 20, y: 8 },
                        PointI { x: 40, y: 0 },
                        PointI { x: 20, y: -8 },
                        PointI { x: 0, y: 0 },
                    ],
                },
            ]
        );
    }

    #[test]
    fn rejects_side_offset_quad_outside_frame_slop() {
        let finder = PointQuadSideOffsetFinder::new(PointQuadSideOffsetConfig { frame_slop: 0 });
        let mut scratch = PointQuadSideOffsetScratch;

        let report = finder.find(
            PointQuadSideOffsetArgs {
                corners: [
                    PointI { x: 19, y: 19 },
                    PointI { x: 10, y: 19 },
                    PointI { x: 10, y: 10 },
                    PointI { x: 19, y: 10 },
                ],
                offsets: [64, 64, 64, 64],
                frame_width: 32,
                frame_height: 32,
            },
            &mut scratch,
        );

        assert_eq!(report.corners, None);
    }

    #[test]
    fn boundary_extrema_state_updates_runs_and_points() {
        let mut state = BoundaryExtremaState::default();

        state.update_run(4, 10, 18, 32);
        state.update_point(PointI { x: 3, y: 20 });

        assert_eq!(state.points_seen, 5);
        assert_eq!(
            state.quad(),
            Some(ContourExtremaQuad {
                corners: [
                    PointI { x: 10, y: 4 },
                    PointI { x: 18, y: 4 },
                    PointI { x: 18, y: 5 },
                    PointI { x: 3, y: 20 },
                ],
            })
        );
    }

    #[test]
    fn boundary_extrema_state_merges_and_resets() {
        let mut left = BoundaryExtremaState::default();
        left.update_run(2, 10, 12, 16);
        let mut right = BoundaryExtremaState::default();
        right.update_run(8, 30, 40, 16);

        left.merge(right);

        assert_eq!(left.points_seen, 8);
        assert_eq!(
            left.quad(),
            Some(ContourExtremaQuad {
                corners: [
                    PointI { x: 10, y: 2 },
                    PointI { x: 40, y: 8 },
                    PointI { x: 40, y: 9 },
                    PointI { x: 10, y: 3 },
                ],
            })
        );

        left.reset();
        assert_eq!(left, BoundaryExtremaState::empty());
        assert_eq!(left.quad(), None);
    }

    #[test]
    fn boundary_extrema_run_slots_update_parallel_storage() {
        let mut min_sum = i32::MAX;
        let mut max_sum = i32::MIN;
        let mut min_diff = i32::MAX;
        let mut max_diff = i32::MIN;
        let mut min_sum_point = PointI { x: 0, y: 0 };
        let mut max_sum_point = PointI { x: 0, y: 0 };
        let mut min_diff_point = PointI { x: 0, y: 0 };
        let mut max_diff_point = PointI { x: 0, y: 0 };
        let mut points_seen = 0usize;

        update_boundary_extrema_run_slots(
            4,
            10,
            18,
            32,
            &mut min_sum,
            &mut max_sum,
            &mut min_diff,
            &mut max_diff,
            &mut min_sum_point,
            &mut max_sum_point,
            &mut min_diff_point,
            &mut max_diff_point,
            &mut points_seen,
        );

        assert_eq!(points_seen, 4);
        assert_eq!(min_sum_point, PointI { x: 10, y: 4 });
        assert_eq!(max_sum_point, PointI { x: 18, y: 5 });
        assert_eq!(min_diff_point, PointI { x: 10, y: 5 });
        assert_eq!(max_diff_point, PointI { x: 18, y: 4 });
        assert_eq!(
            boundary_extrema_quad_from_slots(
                min_sum,
                max_sum,
                min_diff,
                max_diff,
                min_sum_point,
                max_sum_point,
                min_diff_point,
                max_diff_point,
                points_seen,
            ),
            Some(ContourExtremaQuad {
                corners: [
                    PointI { x: 10, y: 4 },
                    PointI { x: 18, y: 4 },
                    PointI { x: 18, y: 5 },
                    PointI { x: 10, y: 5 },
                ],
            })
        );

        reset_boundary_extrema_slots(
            &mut min_sum,
            &mut max_sum,
            &mut min_diff,
            &mut max_diff,
            &mut min_sum_point,
            &mut max_sum_point,
            &mut min_diff_point,
            &mut max_diff_point,
            &mut points_seen,
        );

        assert_eq!(points_seen, 0);
        assert_eq!(
            boundary_extrema_quad_from_slots(
                min_sum,
                max_sum,
                min_diff,
                max_diff,
                min_sum_point,
                max_sum_point,
                min_diff_point,
                max_diff_point,
                points_seen,
            ),
            None
        );
    }

    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    struct TestHullRowSpan {
        y: usize,
        min_x: i32,
        max_x: i32,
    }

    impl HullRowSpanChainEntry for TestHullRowSpan {
        fn new(y: usize, min_x: i32, max_x: i32) -> Self {
            Self { y, min_x, max_x }
        }

        fn y(self) -> usize {
            self.y
        }

        fn min_x(self) -> i32 {
            self.min_x
        }

        fn max_x(self) -> i32 {
            self.max_x
        }

        fn set_min_x(&mut self, min_x: i32) {
            self.min_x = min_x;
        }

        fn set_max_x(&mut self, max_x: i32) {
            self.max_x = max_x;
        }
    }

    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    struct TestHullRun {
        y: usize,
        x0: usize,
        x1: usize,
    }

    impl HullRunSpanEntry for TestHullRun {
        fn y(self) -> usize {
            self.y
        }

        fn x0(self) -> usize {
            self.x0
        }

        fn x1(self) -> usize {
            self.x1
        }
    }

    #[test]
    fn hull_row_span_chain_appender_merges_same_row_tail() {
        let mut heads = vec![usize::MAX; 2];
        let mut tails = vec![usize::MAX; 2];
        let mut counts = vec![0; 2];
        let mut next = Vec::new();
        let mut spans: Vec<TestHullRowSpan> = Vec::new();
        let appender = HullRowSpanChainAppender::default();
        let mut scratch = HullRowSpanChainAppendScratch;

        let first = appender.append(
            HullRowSpanChainAppendArgs {
                root: 1,
                y: 4,
                x0: 10,
                x1: 14,
                frame_height: 16,
                run_heads: &mut heads,
                run_tails: &mut tails,
                span_counts: &mut counts,
                run_next: &mut next,
                row_spans: &mut spans,
            },
            &mut scratch,
        );
        let second = appender.append(
            HullRowSpanChainAppendArgs {
                root: 1,
                y: 4,
                x0: 8,
                x1: 20,
                frame_height: 16,
                run_heads: &mut heads,
                run_tails: &mut tails,
                span_counts: &mut counts,
                run_next: &mut next,
                row_spans: &mut spans,
            },
            &mut scratch,
        );

        assert_eq!(
            first,
            HullRowSpanChainAppendReport {
                appended: true,
                merged_tail: false
            }
        );
        assert_eq!(
            second,
            HullRowSpanChainAppendReport {
                appended: false,
                merged_tail: true
            }
        );
        assert_eq!(heads[1], 0);
        assert_eq!(tails[1], 0);
        assert_eq!(counts[1], 1);
        assert_eq!(
            spans,
            vec![TestHullRowSpan {
                y: 4,
                min_x: 8,
                max_x: 20
            }]
        );
    }

    #[test]
    fn hull_row_span_chain_appender_links_new_rows() {
        let mut heads = vec![usize::MAX];
        let mut tails = vec![usize::MAX];
        let mut counts = vec![0];
        let mut next = Vec::new();
        let mut spans: Vec<TestHullRowSpan> = Vec::new();
        let appender = HullRowSpanChainAppender::default();
        let mut scratch = HullRowSpanChainAppendScratch;

        for y in [2, 3] {
            appender.append(
                HullRowSpanChainAppendArgs {
                    root: 0,
                    y,
                    x0: 5,
                    x1: 9,
                    frame_height: 8,
                    run_heads: &mut heads,
                    run_tails: &mut tails,
                    span_counts: &mut counts,
                    run_next: &mut next,
                    row_spans: &mut spans,
                },
                &mut scratch,
            );
        }

        assert_eq!(heads[0], 0);
        assert_eq!(tails[0], 1);
        assert_eq!(counts[0], 2);
        assert_eq!(next, vec![1, usize::MAX]);
        assert_eq!(spans[0].y, 2);
        assert_eq!(spans[1].y, 3);
    }

    #[test]
    fn hull_row_span_chain_appender_uses_preallocated_next_slots() {
        let mut heads = vec![usize::MAX];
        let mut tails = vec![usize::MAX];
        let mut counts = vec![0];
        let mut next = vec![99; 4];
        let mut spans: Vec<TestHullRowSpan> = Vec::new();
        let appender = HullRowSpanChainAppender::default();
        let mut scratch = HullRowSpanChainAppendScratch;

        for y in [1, 2] {
            appender.append(
                HullRowSpanChainAppendArgs {
                    root: 0,
                    y,
                    x0: 4,
                    x1: 8,
                    frame_height: 8,
                    run_heads: &mut heads,
                    run_tails: &mut tails,
                    span_counts: &mut counts,
                    run_next: &mut next,
                    row_spans: &mut spans,
                },
                &mut scratch,
            );
        }

        assert_eq!(next, vec![1, usize::MAX, 99, 99]);
        assert_eq!(heads[0], 0);
        assert_eq!(tails[0], 1);
        assert_eq!(counts[0], 2);
    }

    #[test]
    fn hull_row_span_chain_many_appender_resets_roots_and_appends_spans() {
        let no_span = usize::MAX;
        let mut heads = vec![0, no_span];
        let mut tails = vec![0, no_span];
        let mut counts = vec![1, 0];
        let mut next = vec![no_span];
        let mut spans = vec![TestHullRowSpan {
            y: 0,
            min_x: 1,
            max_x: 3,
        }];
        let mut scratch = HullRowSpanChainAppendManyScratch::default();

        let report = HullRowSpanChainManyAppender::default().append(
            HullRowSpanChainAppendManyArgs {
                spans: [(0usize, 2usize, 4usize, 8usize), (0, 2, 2, 9), (1, 3, 5, 7)],
                reset_roots: &[0, 1],
                no_span,
                frame_height: 8,
                run_heads: &mut heads,
                run_tails: &mut tails,
                span_counts: &mut counts,
                run_next: &mut next,
                row_spans: &mut spans,
            },
            &mut scratch,
        );

        assert_eq!(
            report,
            HullRowSpanChainAppendManyReport {
                reset_root_count: 2,
                input_span_count: 3,
                appended_span_count: 2,
                merged_tail_count: 1,
            }
        );
        assert_eq!(heads, vec![1, 2]);
        assert_eq!(tails, vec![1, 2]);
        assert_eq!(counts, vec![1, 1]);
        assert_eq!(next, vec![no_span, no_span, no_span]);
        assert_eq!(
            spans[1],
            TestHullRowSpan {
                y: 2,
                min_x: 2,
                max_x: 9,
            }
        );
    }

    #[test]
    fn clipped_hull_row_span_chain_appender_clips_width_and_skips_invalid_rows() {
        let mut heads = vec![usize::MAX];
        let mut tails = vec![usize::MAX];
        let mut counts = vec![0];
        let mut next = Vec::new();
        let mut spans: Vec<TestHullRowSpan> = Vec::new();
        let mut scratch = ClippedHullRowSpanChainAppendScratch::default();

        let first = ClippedHullRowSpanChainAppender::default().append(
            ClippedHullRowSpanChainAppendArgs {
                root: 0,
                y: 3,
                x0: 6,
                x1: 20,
                frame_width: 12,
                frame_height: 8,
                run_heads: &mut heads,
                run_tails: &mut tails,
                span_counts: &mut counts,
                run_next: &mut next,
                row_spans: &mut spans,
            },
            &mut scratch,
        );
        let second = ClippedHullRowSpanChainAppender::default().append(
            ClippedHullRowSpanChainAppendArgs {
                root: 0,
                y: 9,
                x0: 1,
                x1: 5,
                frame_width: 12,
                frame_height: 8,
                run_heads: &mut heads,
                run_tails: &mut tails,
                span_counts: &mut counts,
                run_next: &mut next,
                row_spans: &mut spans,
            },
            &mut scratch,
        );

        assert_eq!(
            first,
            HullRowSpanChainAppendReport {
                appended: true,
                merged_tail: false,
            }
        );
        assert_eq!(second, HullRowSpanChainAppendReport::default());
        assert_eq!(
            spans,
            vec![TestHullRowSpan {
                y: 3,
                min_x: 6,
                max_x: 12,
            }]
        );
        assert_eq!(counts[0], 1);
    }

    #[test]
    fn clipped_boundary_extrema_run_updater_clips_width_and_skips_invalid_rows() {
        let mut min_sum = vec![i32::MAX; 2];
        let mut max_sum = vec![i32::MIN; 2];
        let mut min_diff = vec![i32::MAX; 2];
        let mut max_diff = vec![i32::MIN; 2];
        let mut min_sum_point = vec![PointI { x: 0, y: 0 }; 2];
        let mut max_sum_point = vec![PointI { x: 0, y: 0 }; 2];
        let mut min_diff_point = vec![PointI { x: 0, y: 0 }; 2];
        let mut max_diff_point = vec![PointI { x: 0, y: 0 }; 2];
        let mut points_seen = vec![0usize; 2];
        let mut scratch = ClippedBoundaryExtremaRunUpdateScratch;

        let first = ClippedBoundaryExtremaRunUpdater::default().update(
            ClippedBoundaryExtremaRunUpdateArgs {
                root: 1,
                y: 4,
                x0: 10,
                x1: 20,
                frame_width: 16,
                frame_height: 12,
                min_sum: &mut min_sum,
                max_sum: &mut max_sum,
                min_diff: &mut min_diff,
                max_diff: &mut max_diff,
                min_sum_point: &mut min_sum_point,
                max_sum_point: &mut max_sum_point,
                min_diff_point: &mut min_diff_point,
                max_diff_point: &mut max_diff_point,
                points_seen: &mut points_seen,
            },
            &mut scratch,
        );
        let second = ClippedBoundaryExtremaRunUpdater::default().update(
            ClippedBoundaryExtremaRunUpdateArgs {
                root: 1,
                y: 12,
                x0: 1,
                x1: 4,
                frame_width: 16,
                frame_height: 12,
                min_sum: &mut min_sum,
                max_sum: &mut max_sum,
                min_diff: &mut min_diff,
                max_diff: &mut max_diff,
                min_sum_point: &mut min_sum_point,
                max_sum_point: &mut max_sum_point,
                min_diff_point: &mut min_diff_point,
                max_diff_point: &mut max_diff_point,
                points_seen: &mut points_seen,
            },
            &mut scratch,
        );

        assert_eq!(
            first,
            ClippedBoundaryExtremaRunUpdateReport { updated: true }
        );
        assert_eq!(second, ClippedBoundaryExtremaRunUpdateReport::default());
        assert_eq!(points_seen[1], 4);
        assert_eq!(min_sum_point[1], PointI { x: 10, y: 4 });
        assert_eq!(max_sum_point[1], PointI { x: 16, y: 5 });
        assert_eq!(min_diff_point[1], PointI { x: 10, y: 5 });
        assert_eq!(max_diff_point[1], PointI { x: 16, y: 4 });
    }

    #[test]
    fn hull_row_span_chain_boundary_extrema_rebuilder_resets_and_rebuilds_roots() {
        let spans = vec![
            TestHullRowSpan {
                y: 1,
                min_x: 2,
                max_x: 5,
            },
            TestHullRowSpan {
                y: 2,
                min_x: 1,
                max_x: 6,
            },
        ];
        let roots = vec![1usize];
        let run_heads = vec![usize::MAX, 0];
        let run_next = vec![1, usize::MAX];
        let mut min_sum = vec![123, 123];
        let mut max_sum = vec![123, 123];
        let mut min_diff = vec![123, 123];
        let mut max_diff = vec![123, 123];
        let mut min_sum_point = vec![PointI { x: 9, y: 9 }; 2];
        let mut max_sum_point = vec![PointI { x: 9, y: 9 }; 2];
        let mut min_diff_point = vec![PointI { x: 9, y: 9 }; 2];
        let mut max_diff_point = vec![PointI { x: 9, y: 9 }; 2];
        let mut points_seen = vec![9usize, 9];
        let mut scratch = HullRowSpanChainBoundaryExtremaRebuildScratch;

        let report = HullRowSpanChainBoundaryExtremaRebuilder::default().rebuild(
            HullRowSpanChainBoundaryExtremaRebuildArgs {
                roots: &roots,
                no_span: usize::MAX,
                run_heads: &run_heads,
                run_next: &run_next,
                row_spans: &spans,
                frame_width: 8,
                frame_height: 8,
                min_sum: &mut min_sum,
                max_sum: &mut max_sum,
                min_diff: &mut min_diff,
                max_diff: &mut max_diff,
                min_sum_point: &mut min_sum_point,
                max_sum_point: &mut max_sum_point,
                min_diff_point: &mut min_diff_point,
                max_diff_point: &mut max_diff_point,
                points_seen: &mut points_seen,
            },
            &mut scratch,
        );

        assert_eq!(
            report,
            HullRowSpanChainBoundaryExtremaRebuildReport {
                root_count: 1,
                skipped_root_count: 0,
                visited_span_count: 2,
                updated_span_count: 2,
            }
        );
        assert_eq!(points_seen[1], 8);
        assert_eq!(min_sum_point[1], PointI { x: 2, y: 1 });
        assert_eq!(max_sum_point[1], PointI { x: 6, y: 3 });
        assert_eq!(min_diff_point[1], PointI { x: 1, y: 3 });
        assert_eq!(max_diff_point[1], PointI { x: 5, y: 1 });
    }

    #[test]
    fn hull_row_span_chain_roi_boundary_extrema_batch_clips_rois() {
        let spans = vec![
            TestHullRowSpan {
                y: 1,
                min_x: 2,
                max_x: 8,
            },
            TestHullRowSpan {
                y: 2,
                min_x: 1,
                max_x: 10,
            },
        ];
        let run_next = vec![1, usize::MAX];
        let rois = [
            HalfOpenBoxU {
                x0: 3,
                y0: 1,
                x1: 9,
                y1: 4,
            },
            HalfOpenBoxU {
                x0: 20,
                y0: 20,
                x1: 24,
                y1: 24,
            },
        ];
        let mut scratch = HullRowSpanChainRoiBoundaryExtremaBatchScratch;
        let mut quads = Vec::new();

        let report = HullRowSpanChainRoiBoundaryExtremaBatchFinder::new(
            HullRowSpanChainRoiBoundaryExtremaBatchConfig {
                min_roi_intersection_area: 1,
            },
        )
        .find_into(
            HullRowSpanChainRoiBoundaryExtremaBatchArgs {
                run_head: 0,
                no_span: usize::MAX,
                run_next: &run_next,
                row_spans: &spans,
                bbox: HalfOpenBoxU {
                    x0: 1,
                    y0: 1,
                    x1: 10,
                    y1: 3,
                },
                rois: &rois,
                frame_width: 16,
                frame_height: 8,
            },
            &mut scratch,
            &mut quads,
        );

        assert_eq!(report.roi_count, 2);
        assert_eq!(report.quad_count, 1);
        assert_eq!(quads.len(), 1);
        assert_eq!(
            quads[0],
            ContourExtremaQuad {
                corners: [
                    PointI { x: 3, y: 1 },
                    PointI { x: 8, y: 1 },
                    PointI { x: 9, y: 3 },
                    PointI { x: 3, y: 3 },
                ],
            }
        );
    }

    #[test]
    fn boundary_extrema_slot_merger_merges_drop_into_keep_and_clears_drop() {
        let mut min_sum = vec![0, 20];
        let mut max_sum = vec![0, 30];
        let mut min_diff = vec![0, -4];
        let mut max_diff = vec![0, 6];
        let mut min_sum_point = vec![PointI { x: 1, y: 1 }, PointI { x: 8, y: 12 }];
        let mut max_sum_point = vec![PointI { x: 1, y: 1 }, PointI { x: 12, y: 18 }];
        let mut min_diff_point = vec![PointI { x: 1, y: 1 }, PointI { x: 3, y: 7 }];
        let mut max_diff_point = vec![PointI { x: 1, y: 1 }, PointI { x: 9, y: 3 }];
        let mut points_seen = vec![1usize, 4];
        let mut scratch = BoundaryExtremaSlotMergeScratch;

        let report = BoundaryExtremaSlotMerger::default().merge(
            BoundaryExtremaSlotMergeArgs {
                keep: 0,
                drop: 1,
                min_sum: &mut min_sum,
                max_sum: &mut max_sum,
                min_diff: &mut min_diff,
                max_diff: &mut max_diff,
                min_sum_point: &mut min_sum_point,
                max_sum_point: &mut max_sum_point,
                min_diff_point: &mut min_diff_point,
                max_diff_point: &mut max_diff_point,
                points_seen: &mut points_seen,
            },
            &mut scratch,
        );

        assert_eq!(report, BoundaryExtremaSlotMergeReport { merged: true });
        assert_eq!(min_sum[0], 0);
        assert_eq!(max_sum[0], 30);
        assert_eq!(min_diff[0], -4);
        assert_eq!(max_diff[0], 6);
        assert_eq!(min_sum_point[0], PointI { x: 1, y: 1 });
        assert_eq!(max_sum_point[0], PointI { x: 12, y: 18 });
        assert_eq!(min_diff_point[0], PointI { x: 3, y: 7 });
        assert_eq!(max_diff_point[0], PointI { x: 9, y: 3 });
        assert_eq!(points_seen, vec![5, 0]);
    }

    #[test]
    fn boundary_extrema_slot_quad_batch_emits_active_non_skipped_roots() {
        let roots = vec![0usize, 1, 2];
        let active = vec![1u8, 1, 0];
        let skip = vec![0u8, 1, 0];
        let min_sum_point = vec![
            PointI { x: 1, y: 1 },
            PointI { x: 10, y: 1 },
            PointI { x: 20, y: 1 },
        ];
        let max_sum_point = vec![
            PointI { x: 5, y: 5 },
            PointI { x: 14, y: 5 },
            PointI { x: 24, y: 5 },
        ];
        let min_diff_point = vec![
            PointI { x: 1, y: 5 },
            PointI { x: 10, y: 5 },
            PointI { x: 20, y: 5 },
        ];
        let max_diff_point = vec![
            PointI { x: 5, y: 1 },
            PointI { x: 14, y: 1 },
            PointI { x: 24, y: 1 },
        ];
        let points_seen = vec![4usize, 4, 4];
        let mut scratch = BoundaryExtremaSlotQuadBatchScratch;
        let mut quads = Vec::new();

        let report = BoundaryExtremaSlotQuadBatchFinder::default().find_into(
            BoundaryExtremaSlotQuadBatchArgs {
                roots: &roots,
                active_roots: Some(&active),
                skip_roots: Some(&skip),
                min_sum_point: &min_sum_point,
                max_sum_point: &max_sum_point,
                min_diff_point: &min_diff_point,
                max_diff_point: &max_diff_point,
                points_seen: &points_seen,
            },
            &mut scratch,
            &mut quads,
        );

        assert_eq!(report.root_count, 3);
        assert_eq!(report.quad_count, 1);
        assert_eq!(quads.len(), 1);
        assert_eq!(quads[0].root, 0);
        assert_eq!(
            quads[0].quad,
            ContourExtremaQuad {
                corners: [
                    PointI { x: 1, y: 1 },
                    PointI { x: 5, y: 1 },
                    PointI { x: 5, y: 5 },
                    PointI { x: 1, y: 5 },
                ],
            }
        );
    }

    #[test]
    fn contour_extrema_quad_corners_appender_filters_basic_geometry() {
        let valid = ContourExtremaQuad {
            corners: [
                PointI { x: 0, y: 0 },
                PointI { x: 20, y: 0 },
                PointI { x: 20, y: 20 },
                PointI { x: 0, y: 20 },
            ],
        };
        let tiny = ContourExtremaQuad {
            corners: [
                PointI { x: 0, y: 0 },
                PointI { x: 1, y: 0 },
                PointI { x: 1, y: 1 },
                PointI { x: 0, y: 1 },
            ],
        };
        let mut corners = Vec::new();
        let mut scratch = ContourExtremaQuadCornersAppendScratch;

        let report =
            ContourExtremaQuadCornersAppender::new(ContourExtremaQuadCornersAppendConfig {
                filter_basic: true,
                reserve_for_source: true,
            })
            .append(
                ContourExtremaQuadCornersAppendArgs {
                    quads: &[valid, tiny],
                    corners: &mut corners,
                },
                &mut scratch,
            );

        assert_eq!(
            report,
            ContourExtremaQuadCornersAppendReport {
                source_quad_count: 2,
                appended_quad_count: 1,
                skipped_quad_count: 1,
            }
        );
        assert_eq!(corners, [valid.corners]);
    }

    #[test]
    fn component_boundary_extrema_quad_corners_appender_filters_basic_geometry() {
        let valid = ComponentBoundaryExtremaQuad {
            root: 3,
            quad: ContourExtremaQuad {
                corners: [
                    PointI { x: 0, y: 0 },
                    PointI { x: 20, y: 0 },
                    PointI { x: 20, y: 20 },
                    PointI { x: 0, y: 20 },
                ],
            },
        };
        let tiny = ComponentBoundaryExtremaQuad {
            root: 4,
            quad: ContourExtremaQuad {
                corners: [
                    PointI { x: 0, y: 0 },
                    PointI { x: 1, y: 0 },
                    PointI { x: 1, y: 1 },
                    PointI { x: 0, y: 1 },
                ],
            },
        };
        let mut corners = Vec::new();
        let mut scratch = ComponentBoundaryExtremaQuadCornersAppendScratch;

        let report = ComponentBoundaryExtremaQuadCornersAppender::new(
            ComponentBoundaryExtremaQuadCornersAppendConfig {
                filter_basic: true,
                reserve_for_source: true,
            },
        )
        .append(
            ComponentBoundaryExtremaQuadCornersAppendArgs {
                quads: &[valid, tiny],
                corners: &mut corners,
            },
            &mut scratch,
        );

        assert_eq!(
            report,
            ComponentBoundaryExtremaQuadCornersAppendReport {
                source_quad_count: 2,
                appended_quad_count: 1,
                skipped_quad_count: 1,
            }
        );
        assert_eq!(corners, [valid.quad.corners]);
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct TestQuadItem {
        corners: [PointI; 4],
    }

    impl From<[PointI; 4]> for TestQuadItem {
        fn from(corners: [PointI; 4]) -> Self {
            Self { corners }
        }
    }

    #[test]
    fn contour_extrema_quad_items_appender_filters_and_converts_items() {
        let valid = ContourExtremaQuad {
            corners: [
                PointI { x: 0, y: 0 },
                PointI { x: 20, y: 0 },
                PointI { x: 20, y: 20 },
                PointI { x: 0, y: 20 },
            ],
        };
        let tiny = ContourExtremaQuad {
            corners: [
                PointI { x: 0, y: 0 },
                PointI { x: 1, y: 0 },
                PointI { x: 1, y: 1 },
                PointI { x: 0, y: 1 },
            ],
        };
        let mut items = Vec::<TestQuadItem>::new();
        let mut scratch = ContourExtremaQuadItemsAppendScratch;

        let report = ContourExtremaQuadItemsAppender::new(ContourExtremaQuadItemsAppendConfig {
            filter_basic: true,
            reserve_for_source: true,
        })
        .append(
            ContourExtremaQuadItemsAppendArgs {
                quads: &[valid, tiny],
                items: &mut items,
            },
            &mut scratch,
        );

        assert_eq!(
            report,
            ContourExtremaQuadItemsAppendReport {
                source_quad_count: 2,
                appended_quad_count: 1,
                skipped_quad_count: 1,
            }
        );
        assert_eq!(items, [TestQuadItem::from(valid.corners)]);
    }

    #[test]
    fn component_boundary_extrema_quad_items_appender_filters_and_converts_items() {
        let valid = ComponentBoundaryExtremaQuad {
            root: 3,
            quad: ContourExtremaQuad {
                corners: [
                    PointI { x: 0, y: 0 },
                    PointI { x: 20, y: 0 },
                    PointI { x: 20, y: 20 },
                    PointI { x: 0, y: 20 },
                ],
            },
        };
        let tiny = ComponentBoundaryExtremaQuad {
            root: 4,
            quad: ContourExtremaQuad {
                corners: [
                    PointI { x: 0, y: 0 },
                    PointI { x: 1, y: 0 },
                    PointI { x: 1, y: 1 },
                    PointI { x: 0, y: 1 },
                ],
            },
        };
        let mut items = Vec::<TestQuadItem>::new();
        let mut scratch = ComponentBoundaryExtremaQuadItemsAppendScratch;

        let report = ComponentBoundaryExtremaQuadItemsAppender::new(
            ComponentBoundaryExtremaQuadItemsAppendConfig {
                filter_basic: true,
                reserve_for_source: true,
            },
        )
        .append(
            ComponentBoundaryExtremaQuadItemsAppendArgs {
                quads: &[valid, tiny],
                items: &mut items,
            },
            &mut scratch,
        );

        assert_eq!(
            report,
            ComponentBoundaryExtremaQuadItemsAppendReport {
                source_quad_count: 2,
                appended_quad_count: 1,
                skipped_quad_count: 1,
            }
        );
        assert_eq!(items, [TestQuadItem::from(valid.quad.corners)]);
    }

    #[test]
    fn boundary_extrema_hull_row_span_appender_updates_extrema_and_chain() {
        let mut min_sum = vec![i32::MAX; 2];
        let mut max_sum = vec![i32::MIN; 2];
        let mut min_diff = vec![i32::MAX; 2];
        let mut max_diff = vec![i32::MIN; 2];
        let mut min_sum_point = vec![PointI { x: 0, y: 0 }; 2];
        let mut max_sum_point = vec![PointI { x: 0, y: 0 }; 2];
        let mut min_diff_point = vec![PointI { x: 0, y: 0 }; 2];
        let mut max_diff_point = vec![PointI { x: 0, y: 0 }; 2];
        let mut points_seen = vec![0usize; 2];
        let mut heads = vec![usize::MAX; 2];
        let mut tails = vec![usize::MAX; 2];
        let mut counts = vec![0usize; 2];
        let mut next = Vec::new();
        let mut spans: Vec<TestHullRowSpan> = Vec::new();
        let mut scratch = BoundaryExtremaHullRowSpanAppendScratch::default();

        let report = BoundaryExtremaHullRowSpanAppender::default().append(
            BoundaryExtremaHullRowSpanAppendArgs {
                root: 1,
                y: 4,
                x0: 10,
                x1: 20,
                frame_width: 16,
                frame_height: 12,
                min_sum: &mut min_sum,
                max_sum: &mut max_sum,
                min_diff: &mut min_diff,
                max_diff: &mut max_diff,
                min_sum_point: &mut min_sum_point,
                max_sum_point: &mut max_sum_point,
                min_diff_point: &mut min_diff_point,
                max_diff_point: &mut max_diff_point,
                points_seen: &mut points_seen,
                hull_run_heads: &mut heads,
                hull_run_tails: &mut tails,
                hull_span_counts: &mut counts,
                hull_run_next: &mut next,
                hull_row_spans: &mut spans,
            },
            &mut scratch,
        );

        assert_eq!(
            report,
            BoundaryExtremaHullRowSpanAppendReport {
                updated: true,
                hull_appended: true,
                hull_merged_tail: false,
            }
        );
        assert_eq!(points_seen[1], 4);
        assert_eq!(min_sum_point[1], PointI { x: 10, y: 4 });
        assert_eq!(max_sum_point[1], PointI { x: 16, y: 5 });
        assert_eq!(min_diff_point[1], PointI { x: 10, y: 5 });
        assert_eq!(max_diff_point[1], PointI { x: 16, y: 4 });
        assert_eq!(heads[1], 0);
        assert_eq!(tails[1], 0);
        assert_eq!(counts[1], 1);
        assert_eq!(
            spans,
            vec![TestHullRowSpan {
                y: 4,
                min_x: 10,
                max_x: 16,
            }]
        );
    }

    #[test]
    fn hull_row_span_chain_merger_appends_remapped_source_chain() {
        let no_span = usize::MAX;
        let src_spans = vec![
            TestHullRowSpan {
                y: 2,
                min_x: 10,
                max_x: 20,
            },
            TestHullRowSpan {
                y: 3,
                min_x: 12,
                max_x: 22,
            },
        ];
        let src_next = vec![1, no_span];
        let src_heads = vec![no_span, 0];
        let src_tails = vec![no_span, 1];
        let src_counts = vec![0, 2];
        let mut dst_spans = vec![TestHullRowSpan {
            y: 1,
            min_x: 1,
            max_x: 5,
        }];
        let mut dst_next = vec![no_span];
        let mut dst_heads = vec![no_span, 0];
        let mut dst_tails = vec![no_span, 0];
        let mut dst_counts = vec![0, 1];

        let report = HullRowSpanChainMerger::default().merge(
            HullRowSpanChainMergeArgs {
                touched_roots: &[1],
                no_span,
                src_run_heads: &src_heads,
                src_run_tails: &src_tails,
                src_span_counts: &src_counts,
                src_run_next: &src_next,
                src_row_spans: &src_spans,
                dst_run_heads: &mut dst_heads,
                dst_run_tails: &mut dst_tails,
                dst_span_counts: &mut dst_counts,
                dst_run_next: &mut dst_next,
                dst_row_spans: &mut dst_spans,
            },
            &mut HullRowSpanChainMergeScratch,
        );

        assert_eq!(
            report,
            HullRowSpanChainMergeReport {
                touched_roots: 1,
                linked_roots: 1,
                copied_spans: 2,
            }
        );
        assert_eq!(dst_heads[1], 0);
        assert_eq!(dst_tails[1], 2);
        assert_eq!(dst_counts[1], 3);
        assert_eq!(dst_next, vec![1, 2, no_span]);
        assert_eq!(dst_spans[1], src_spans[0]);
        assert_eq!(dst_spans[2], src_spans[1]);
    }

    #[test]
    fn hull_row_span_chain_reset_merger_resets_destination_roots_before_merge() {
        let no_span = usize::MAX;
        let src_spans = vec![TestHullRowSpan {
            y: 2,
            min_x: 10,
            max_x: 20,
        }];
        let src_next = vec![no_span];
        let src_heads = vec![no_span, 0];
        let src_tails = vec![no_span, 0];
        let src_counts = vec![0, 1];
        let mut dst_spans = vec![TestHullRowSpan {
            y: 1,
            min_x: 1,
            max_x: 5,
        }];
        let mut dst_next = vec![no_span];
        let mut dst_heads = vec![0, 0];
        let mut dst_tails = vec![0, 0];
        let mut dst_counts = vec![1, 1];
        let mut scratch = HullRowSpanChainResetMergeScratch::default();

        let report = HullRowSpanChainResetMerger::default().merge(
            HullRowSpanChainResetMergeArgs {
                reset_roots: &[1],
                merge_roots: &[1],
                no_span,
                src_run_heads: &src_heads,
                src_run_tails: &src_tails,
                src_span_counts: &src_counts,
                src_run_next: &src_next,
                src_row_spans: &src_spans,
                dst_run_heads: &mut dst_heads,
                dst_run_tails: &mut dst_tails,
                dst_span_counts: &mut dst_counts,
                dst_run_next: &mut dst_next,
                dst_row_spans: &mut dst_spans,
            },
            &mut scratch,
        );

        assert_eq!(
            report,
            HullRowSpanChainResetMergeReport {
                reset_root_count: 1,
                touched_roots: 1,
                linked_roots: 1,
                copied_spans: 1,
            }
        );
        assert_eq!(dst_heads, vec![0, 1]);
        assert_eq!(dst_tails, vec![0, 1]);
        assert_eq!(dst_counts, vec![1, 1]);
        assert_eq!(dst_next, vec![no_span, no_span]);
        assert_eq!(dst_spans[1], src_spans[0]);
    }

    #[test]
    fn hull_run_chain_row_span_compactor_merges_adjacent_same_row_runs() {
        let runs = vec![
            TestHullRun {
                y: 4,
                x0: 8,
                x1: 12,
            },
            TestHullRun {
                y: 4,
                x0: 10,
                x1: 20,
            },
            TestHullRun { y: 6, x0: 2, x1: 5 },
        ];
        let next = vec![1, 2, usize::MAX];
        let mut spans: Vec<TestHullRowSpan> = Vec::new();
        let mut scratch = HullRunChainRowSpanCompactScratch;

        let report = HullRunChainRowSpanCompactor::default().compact_into(
            HullRunChainRowSpanCompactArgs {
                run_head: 0,
                no_run: usize::MAX,
                run_next: &next,
                runs: &runs,
                frame_width: 32,
                frame_height: 16,
            },
            &mut scratch,
            &mut spans,
        );

        assert_eq!(
            report,
            HullRunChainRowSpanCompactReport {
                visited_runs: 3,
                emitted_spans: 2
            }
        );
        assert_eq!(
            spans,
            vec![
                TestHullRowSpan {
                    y: 4,
                    min_x: 8,
                    max_x: 20
                },
                TestHullRowSpan {
                    y: 6,
                    min_x: 2,
                    max_x: 5
                }
            ]
        );
    }

    #[test]
    fn hull_run_chain_hull_dp_quad_finder_extracts_quad_after_compacting_runs() {
        let runs = vec![
            TestHullRun {
                y: 2,
                x0: 4,
                x1: 12,
            },
            TestHullRun {
                y: 2,
                x0: 10,
                x1: 18,
            },
            TestHullRun {
                y: 3,
                x0: 4,
                x1: 18,
            },
            TestHullRun {
                y: 4,
                x0: 4,
                x1: 18,
            },
            TestHullRun {
                y: 5,
                x0: 4,
                x1: 18,
            },
        ];
        let next = vec![1, 2, 3, 4, usize::MAX];
        let finder = HullRunChainHullDpQuadFinder::new(HullRunChainHullDpQuadConfig {
            row_points: 4,
            row4_max_rows: 8,
            max_sampled_rows: 0,
            ..HullRunChainHullDpQuadConfig::default()
        });
        let mut scratch = HullRunChainHullDpQuadScratch::default();

        let report = finder.find(
            HullRunChainHullDpQuadArgs {
                run_head: 0,
                no_run: usize::MAX,
                run_next: &next,
                runs: &runs,
                frame_width: 32,
                frame_height: 16,
            },
            &mut scratch,
        );

        assert_eq!(report.visited_runs, 5);
        assert_eq!(report.emitted_spans, 4);
        assert!(report.boundary_points >= 8);
        assert!(report.quad.is_some());
    }

    #[test]
    fn hull_row_span_boundary_point_collector_samples_linked_chain() {
        let spans = vec![
            TestHullRowSpan {
                y: 1,
                min_x: 4,
                max_x: 8,
            },
            TestHullRowSpan {
                y: 2,
                min_x: 5,
                max_x: 9,
            },
            TestHullRowSpan {
                y: 3,
                min_x: 6,
                max_x: 10,
            },
        ];
        let next = vec![1, 2, usize::MAX];
        let collector =
            HullRowSpanBoundaryPointCollector::new(HullRowSpanBoundaryPointCollectConfig {
                max_sampled_rows: 2,
                include_bottom_points: true,
            });
        let mut scratch = HullRowSpanBoundaryPointCollectScratch::default();
        let mut points = Vec::new();

        let report = collector.collect_chain_into(
            HullRowSpanBoundaryPointCollectArgs {
                row_spans: &spans,
                run_next: &next,
                run_head: 0,
                no_run: usize::MAX,
                touched_row_count: 3,
                frame_height: 8,
            },
            &mut scratch,
            &mut points,
        );

        assert_eq!(report.visited_rows, 3);
        assert_eq!(report.sampled_rows, 2);
        assert_eq!(report.point_count, 8);
        assert_eq!(
            points,
            vec![
                PointI { x: 4, y: 1 },
                PointI { x: 8, y: 1 },
                PointI { x: 4, y: 2 },
                PointI { x: 8, y: 2 },
                PointI { x: 6, y: 3 },
                PointI { x: 10, y: 3 },
                PointI { x: 6, y: 4 },
                PointI { x: 10, y: 4 },
            ]
        );
    }

    #[test]
    fn hull_row_span_boundary_point_collector_samples_slice() {
        let spans = vec![
            TestHullRowSpan {
                y: 1,
                min_x: 3,
                max_x: 7,
            },
            TestHullRowSpan {
                y: 2,
                min_x: 5,
                max_x: 5,
            },
            TestHullRowSpan {
                y: 3,
                min_x: 6,
                max_x: 12,
            },
        ];
        let collector =
            HullRowSpanBoundaryPointCollector::new(HullRowSpanBoundaryPointCollectConfig {
                max_sampled_rows: 0,
                include_bottom_points: false,
            });
        let mut scratch = HullRowSpanBoundaryPointCollectScratch::default();
        let mut points = Vec::new();

        let report = collector.collect_slice_into(&spans, 8, &mut scratch, &mut points);

        assert_eq!(
            report,
            HullRowSpanBoundaryPointCollectReport {
                visited_rows: 3,
                sampled_rows: 2,
                point_count: 4,
            }
        );
        assert_eq!(
            points,
            vec![
                PointI { x: 3, y: 1 },
                PointI { x: 7, y: 1 },
                PointI { x: 6, y: 3 },
                PointI { x: 12, y: 3 },
            ]
        );
    }

    #[test]
    fn hull_row_span_chain_hull_dp_collector_emits_quads_from_active_roots() {
        let no_span = usize::MAX;
        let spans = vec![
            TestHullRowSpan {
                y: 2,
                min_x: 10,
                max_x: 24,
            },
            TestHullRowSpan {
                y: 3,
                min_x: 10,
                max_x: 24,
            },
            TestHullRowSpan {
                y: 4,
                min_x: 10,
                max_x: 24,
            },
            TestHullRowSpan {
                y: 5,
                min_x: 10,
                max_x: 24,
            },
            TestHullRowSpan {
                y: 6,
                min_x: 10,
                max_x: 24,
            },
        ];
        let next = vec![1, 2, 3, 4, no_span];
        let heads = vec![0];
        let counts = vec![spans.len()];
        let component_x0 = vec![10];
        let component_y0 = vec![2];
        let component_x1 = vec![25];
        let component_y1 = vec![7];
        let collector =
            HullRowSpanChainHullDpQuadCollector::new(HullRowSpanChainHullDpQuadCollectConfig {
                row_points: 4,
                row4_max_rows: 8,
                max_sampled_rows: 0,
                large_area: 0,
                large_max_rows: 0,
                include_extrema_quad: true,
                skip_hull_dp: false,
            });
        let mut scratch = HullRowSpanChainHullDpQuadCollectScratch::default();
        let mut quads = Vec::new();

        let report = collector.collect_into(
            HullRowSpanChainHullDpQuadCollectArgs {
                roots: &[0],
                active_roots: Some(&[1]),
                no_span,
                row_spans: &spans,
                run_next: &next,
                run_heads: &heads,
                span_counts: &counts,
                component_x0: &component_x0,
                component_y0: &component_y0,
                component_x1: &component_x1,
                component_y1: &component_y1,
                frame_height: 16,
            },
            &mut scratch,
            &mut quads,
        );

        assert_eq!(report.components, 1);
        assert_eq!(report.quads, quads.len());
        assert!(report.quads >= 1);
        assert!(report.boundary_points >= 4);
        assert!(quads.iter().all(|quad| quad.corners.len() == 4));
    }

    #[test]
    fn hull_row_span_chain_hull_dp_gate_collector_filters_and_reports_candidates() {
        let no_span = usize::MAX;
        let spans = vec![
            TestHullRowSpan {
                y: 2,
                min_x: 10,
                max_x: 24,
            },
            TestHullRowSpan {
                y: 3,
                min_x: 10,
                max_x: 24,
            },
            TestHullRowSpan {
                y: 4,
                min_x: 10,
                max_x: 24,
            },
            TestHullRowSpan {
                y: 5,
                min_x: 10,
                max_x: 24,
            },
            TestHullRowSpan {
                y: 6,
                min_x: 10,
                max_x: 24,
            },
        ];
        let collector =
            HullRowSpanChainHullDpQuadGateCleaner::new(HullRowSpanChainHullDpQuadGateCleanConfig {
                collect: HullRowSpanChainHullDpQuadCollectConfig {
                    row_points: 4,
                    row4_max_rows: 8,
                    max_sampled_rows: 0,
                    large_area: 0,
                    large_max_rows: 0,
                    include_extrema_quad: true,
                    skip_hull_dp: false,
                },
                union_gate: HullDpUnionQuadGateConfig {
                    min_quad_area: 1.0,
                    ..HullDpUnionQuadGateConfig::default()
                },
            });
        let mut scratch = HullRowSpanChainHullDpQuadGateCleanScratch::default();
        let mut quads = Vec::new();

        let report = collector.collect_into(
            HullRowSpanChainHullDpQuadGateCleanArgs {
                collect: HullRowSpanChainHullDpQuadCollectArgs {
                    roots: &[0],
                    active_roots: Some(&[1]),
                    no_span,
                    row_spans: &spans,
                    run_next: &[1, 2, 3, 4, no_span],
                    run_heads: &[0],
                    span_counts: &[spans.len()],
                    component_x0: &[10],
                    component_y0: &[2],
                    component_x1: &[25],
                    component_y1: &[7],
                    frame_height: 32,
                },
                frame_width: 64,
            },
            &mut scratch,
            &mut quads,
        );

        assert_eq!(report.components, 1);
        assert_eq!(report.accepted, quads.len());
        assert!(report.candidates >= report.accepted);
        assert!(!quads.is_empty());
    }

    #[test]
    fn hull_row_span_chain_hull_dp_collector_ignores_inactive_roots() {
        let no_span = usize::MAX;
        let spans = vec![TestHullRowSpan {
            y: 2,
            min_x: 10,
            max_x: 24,
        }];
        let collector = HullRowSpanChainHullDpQuadCollector::default();
        let mut scratch = HullRowSpanChainHullDpQuadCollectScratch::default();
        let mut quads = Vec::new();

        let report = collector.collect_into(
            HullRowSpanChainHullDpQuadCollectArgs {
                roots: &[0],
                active_roots: Some(&[0]),
                no_span,
                row_spans: &spans,
                run_next: &[no_span],
                run_heads: &[0],
                span_counts: &[1],
                component_x0: &[10],
                component_y0: &[2],
                component_x1: &[25],
                component_y1: &[3],
                frame_height: 16,
            },
            &mut scratch,
            &mut quads,
        );

        assert_eq!(report, HullRowSpanChainHullDpQuadCollectReport::default());
        assert!(quads.is_empty());
    }

    #[test]
    fn row_extent_boundary_point_collector_samples_rows() {
        let rows = vec![1, 2, 4];
        let row_x0 = vec![0, 3, 8, 0, 6];
        let row_x1 = vec![0, 9, 8, 0, 12];
        let collector = RowExtentBoundaryPointCollector::new(RowExtentBoundaryPointCollectConfig {
            max_sampled_rows: 0,
            include_bottom_points: true,
        });
        let mut scratch = RowExtentBoundaryPointCollectScratch::default();
        let mut points = Vec::new();

        let report = collector.collect_into(
            RowExtentBoundaryPointCollectArgs {
                rows: &rows,
                row_x0: &row_x0,
                row_x1: &row_x1,
                frame_width: 10,
                frame_height: 5,
            },
            &mut scratch,
            &mut points,
        );

        assert_eq!(
            report,
            RowExtentBoundaryPointCollectReport {
                visited_rows: 3,
                sampled_rows: 2,
                point_count: 8,
            }
        );
        assert_eq!(
            points,
            vec![
                PointI { x: 3, y: 1 },
                PointI { x: 9, y: 1 },
                PointI { x: 3, y: 2 },
                PointI { x: 9, y: 2 },
                PointI { x: 6, y: 4 },
                PointI { x: 10, y: 4 },
                PointI { x: 6, y: 5 },
                PointI { x: 10, y: 5 },
            ]
        );
    }

    #[test]
    fn row_extent_hull_dp_quad_finder_extracts_quad() {
        let rows = vec![1, 2, 3, 4];
        let row_x0 = vec![0, 3, 3, 3, 3];
        let row_x1 = vec![0, 12, 12, 12, 12];
        let finder = RowExtentHullDpQuadFinder::new(RowExtentHullDpQuadConfig {
            boundary_points: RowExtentBoundaryPointCollectConfig {
                max_sampled_rows: 0,
                include_bottom_points: true,
            },
            ..RowExtentHullDpQuadConfig::default()
        });
        let mut scratch = RowExtentHullDpQuadScratch::default();

        let report = finder.find(
            RowExtentHullDpQuadArgs {
                rows: &rows,
                row_x0: &row_x0,
                row_x1: &row_x1,
                frame_width: 16,
                frame_height: 8,
            },
            &mut scratch,
        );

        assert_eq!(report.visited_rows, 4);
        assert_eq!(report.sampled_rows, 4);
        assert_eq!(report.boundary_points, 16);
        assert!(report.quad.is_some());
    }

    #[test]
    fn scaled_run_chain_boundary_point_collector_samples_runs() {
        let runs = vec![
            TestHullRun { y: 2, x0: 1, x1: 3 },
            TestHullRun { y: 3, x0: 2, x1: 5 },
            TestHullRun { y: 4, x0: 4, x1: 7 },
        ];
        let next = vec![1, 2, usize::MAX];
        let collector =
            ScaledRunChainBoundaryPointCollector::new(ScaledRunChainBoundaryPointCollectConfig {
                max_sampled_rows: 0,
                include_bottom_points: true,
            });
        let mut points = Vec::new();

        let report = collector.collect_into(
            ScaledRunChainBoundaryPointCollectArgs {
                run_head: 0,
                no_run: usize::MAX,
                run_next: &next,
                runs: &runs,
                row_start: 2,
                touched_row_count: 3,
                scale: 4,
                frame_width: 20,
                frame_height: 20,
            },
            &mut ScaledRunChainBoundaryPointCollectScratch,
            &mut points,
        );

        assert_eq!(
            report,
            ScaledRunChainBoundaryPointCollectReport {
                visited_runs: 3,
                sampled_runs: 3,
                point_count: 12,
            }
        );
        assert_eq!(
            points,
            vec![
                PointI { x: 4, y: 8 },
                PointI { x: 12, y: 8 },
                PointI { x: 4, y: 12 },
                PointI { x: 12, y: 12 },
                PointI { x: 8, y: 12 },
                PointI { x: 20, y: 12 },
                PointI { x: 8, y: 16 },
                PointI { x: 20, y: 16 },
                PointI { x: 16, y: 16 },
                PointI { x: 20, y: 16 },
                PointI { x: 16, y: 20 },
                PointI { x: 20, y: 20 },
            ]
        );
    }

    #[test]
    fn scaled_run_chain_hull_dp_quad_finder_extracts_quad() {
        let runs = vec![
            TestHullRun { y: 2, x0: 1, x1: 4 },
            TestHullRun { y: 3, x0: 1, x1: 4 },
            TestHullRun { y: 4, x0: 1, x1: 4 },
            TestHullRun { y: 5, x0: 1, x1: 4 },
        ];
        let next = vec![1, 2, 3, usize::MAX];
        let finder = ScaledRunChainHullDpQuadFinder::new(ScaledRunChainHullDpQuadConfig {
            boundary_points: ScaledRunChainBoundaryPointCollectConfig {
                max_sampled_rows: 0,
                include_bottom_points: true,
            },
            ..ScaledRunChainHullDpQuadConfig::default()
        });
        let mut scratch = ScaledRunChainHullDpQuadScratch::default();

        let report = finder.find(
            ScaledRunChainHullDpQuadArgs {
                run_head: 0,
                no_run: usize::MAX,
                run_next: &next,
                runs: &runs,
                row_start: 2,
                touched_row_count: 4,
                scale: 4,
                frame_width: 32,
                frame_height: 32,
            },
            &mut scratch,
        );

        assert_eq!(report.visited_runs, 4);
        assert_eq!(report.sampled_runs, 4);
        assert_eq!(report.boundary_points, 16);
        assert!(report.quad.is_some());
    }

    #[test]
    fn boundary_points_hull_dp_quad_finder_extracts_outer_quad() {
        let points = vec![
            PointI { x: 0, y: 0 },
            PointI { x: 10, y: 0 },
            PointI { x: 10, y: 10 },
            PointI { x: 0, y: 10 },
            PointI { x: 5, y: 5 },
        ];
        let finder = BoundaryPointsHullDpQuadFinder::default();
        let mut scratch = BoundaryPointsHullDpQuadScratch::default();

        let report = finder.find(
            BoundaryPointsHullDpQuadArgs { points: &points },
            &mut scratch,
        );

        assert_eq!(
            report.quad,
            Some(ContourExtremaQuad {
                corners: [
                    PointI { x: 0, y: 0 },
                    PointI { x: 10, y: 0 },
                    PointI { x: 10, y: 10 },
                    PointI { x: 0, y: 10 },
                ],
            })
        );
    }
}

#[cfg(test)]
mod touched_row_sampler_tests {
    use super::*;

    #[test]
    fn stateless_sampler_keeps_first_last_and_bucket_boundaries() {
        let config = ContourTouchedRowSampleConfig {
            max_sampled_rows: 3,
        };
        let sampled: Vec<_> = (0..10)
            .filter(|&index| {
                contour_touched_row_should_sample(
                    ContourTouchedRowSampleArgs { index, total: 10 },
                    config,
                )
            })
            .collect();

        assert_eq!(sampled, vec![0, 4, 7, 9]);
    }

    #[test]
    fn stateful_sampler_matches_hull_dp_progressive_sampling() {
        let sampler = ContourTouchedRowSampler::new(ContourTouchedRowSampleConfig {
            max_sampled_rows: 3,
        });
        let mut scratch = ContourTouchedRowSampleScratch::default();
        sampler.begin(10, &mut scratch);

        let sampled: Vec<_> = (0..10)
            .filter(|&index| sampler.take(index, &mut scratch).sample)
            .collect();

        assert_eq!(sampled, vec![0, 4, 7, 9]);
    }

    #[test]
    fn sampler_keeps_all_rows_when_under_limit() {
        let sampler = ContourTouchedRowSampler::new(ContourTouchedRowSampleConfig {
            max_sampled_rows: 8,
        });
        let mut scratch = ContourTouchedRowSampleScratch::default();
        sampler.begin(4, &mut scratch);

        assert!((0..4).all(|index| sampler.take(index, &mut scratch).sample));
    }

    #[test]
    fn extrema_quad_uses_sum_and_difference_corners() {
        let points = [
            PointI { x: 5, y: 5 },
            PointI { x: 0, y: 1 },
            PointI { x: 9, y: 2 },
            PointI { x: 8, y: 10 },
            PointI { x: 1, y: 9 },
        ];
        let mut scratch = ContourExtremaQuadScratch;
        let report = ContourExtremaQuadFinder.find(
            ContourExtremaQuadArgs { points: &points },
            ContourExtremaQuadConfig,
            &mut scratch,
        );

        assert_eq!(
            report.quad,
            Some(ContourExtremaQuad {
                corners: [
                    PointI { x: 0, y: 1 },
                    PointI { x: 9, y: 2 },
                    PointI { x: 8, y: 10 },
                    PointI { x: 1, y: 9 },
                ],
            })
        );
    }

    #[test]
    fn extrema_quad_rejects_too_few_points() {
        assert_eq!(
            contour_extrema_quad_from_points(&[
                PointI { x: 0, y: 0 },
                PointI { x: 1, y: 0 },
                PointI { x: 1, y: 1 },
            ]),
            None
        );
    }

    #[test]
    fn run_boundary_extrema_quad_clips_runs_to_roi() {
        let mut runs = CompactRunImage::default();
        runs.rebuild_from_sorted_row_runs(12, 8, [(1, 2, 7), (2, 1, 10), (4, 3, 8)])
            .unwrap();

        let mut scratch = RunBoundaryExtremaQuadScratch::default();
        let report = RunBoundaryExtremaQuadFinder.find(
            RunBoundaryExtremaQuadArgs {
                runs: &runs,
                roi: HalfOpenBoxU {
                    x0: 3,
                    y0: 1,
                    x1: 9,
                    y1: 5,
                },
                frame_width: 12,
                frame_height: 8,
            },
            RunBoundaryExtremaQuadConfig,
            &mut scratch,
        );

        assert_eq!(
            report.quad,
            Some(ContourExtremaQuad {
                corners: [
                    PointI { x: 3, y: 1 },
                    PointI { x: 9, y: 2 },
                    PointI { x: 8, y: 5 },
                    PointI { x: 3, y: 5 },
                ],
            })
        );
    }

    #[test]
    fn run_boundary_extrema_batch_extracts_quads_for_nonempty_rois() {
        let mut runs = CompactRunImage::default();
        runs.rebuild_from_sorted_row_runs(12, 8, [(1, 2, 7), (2, 1, 10), (4, 3, 8), (6, 9, 11)])
            .unwrap();
        let rois = [
            HalfOpenBoxU {
                x0: 3,
                y0: 1,
                x1: 9,
                y1: 5,
            },
            HalfOpenBoxU {
                x0: 8,
                y0: 6,
                x1: 12,
                y1: 8,
            },
            HalfOpenBoxU {
                x0: 0,
                y0: 0,
                x1: 1,
                y1: 1,
            },
        ];
        let mut scratch = RunBoundaryExtremaQuadBatchScratch::default();
        let mut quads = Vec::new();

        let report = RunBoundaryExtremaQuadBatchFinder.find_into(
            RunBoundaryExtremaQuadBatchArgs {
                runs: &runs,
                rois: &rois,
                frame_width: 12,
                frame_height: 8,
            },
            RunBoundaryExtremaQuadBatchConfig,
            &mut scratch,
            &mut quads,
        );

        assert_eq!(report.roi_count, 3);
        assert_eq!(report.quad_count, 2);
        assert_eq!(quads.len(), 2);
    }

    #[test]
    fn compact_run_boundary_point_collector_clips_each_run_to_roi() {
        let mut runs = CompactRunImage::default();
        runs.rebuild_from_sorted_row_runs(12, 5, [(1, 1, 5), (1, 7, 11), (3, 2, 9)])
            .unwrap();
        let mut scratch = CompactRunBoundaryPointCollectScratch;
        let mut points = Vec::new();

        let report = CompactRunBoundaryPointCollector.collect_into(
            CompactRunBoundaryPointCollectArgs {
                runs: &runs,
                roi: HalfOpenBoxU {
                    x0: 3,
                    y0: 1,
                    x1: 8,
                    y1: 4,
                },
                frame_width: 12,
                frame_height: 5,
            },
            CompactRunBoundaryPointCollectConfig,
            &mut scratch,
            &mut points,
        );

        assert_eq!(report.run_count, 3);
        assert_eq!(report.point_count, 12);
        assert_eq!(
            points,
            vec![
                PointI { x: 3, y: 1 },
                PointI { x: 5, y: 1 },
                PointI { x: 3, y: 2 },
                PointI { x: 5, y: 2 },
                PointI { x: 7, y: 1 },
                PointI { x: 8, y: 1 },
                PointI { x: 7, y: 2 },
                PointI { x: 8, y: 2 },
                PointI { x: 3, y: 3 },
                PointI { x: 8, y: 3 },
                PointI { x: 3, y: 4 },
                PointI { x: 8, y: 4 },
            ]
        );
    }

    #[test]
    fn compact_run_boundary_point_collector_rejects_empty_roi() {
        let mut runs = CompactRunImage::default();
        runs.rebuild_from_sorted_row_runs(12, 5, [(1, 1, 5)])
            .unwrap();
        let mut scratch = CompactRunBoundaryPointCollectScratch;
        let mut points = vec![PointI { x: 99, y: 99 }];

        let report = CompactRunBoundaryPointCollector.collect_into(
            CompactRunBoundaryPointCollectArgs {
                runs: &runs,
                roi: HalfOpenBoxU {
                    x0: 3,
                    y0: 1,
                    x1: 3,
                    y1: 4,
                },
                frame_width: 12,
                frame_height: 5,
            },
            CompactRunBoundaryPointCollectConfig,
            &mut scratch,
            &mut points,
        );

        assert_eq!(report, CompactRunBoundaryPointCollectReport::default());
        assert!(points.is_empty());
    }

    #[test]
    fn compact_run_hull_dp_quad_finder_extracts_clipped_roi_quad() {
        let mut runs = CompactRunImage::default();
        runs.rebuild_from_sorted_row_runs(
            16,
            10,
            [(2, 2, 12), (3, 2, 12), (4, 2, 12), (5, 2, 12), (6, 2, 12)],
        )
        .unwrap();
        let mut scratch = CompactRunHullDpQuadScratch::default();

        let report = CompactRunHullDpQuadFinder::default().find(
            CompactRunHullDpQuadArgs {
                runs: &runs,
                roi: HalfOpenBoxU {
                    x0: 4,
                    y0: 3,
                    x1: 10,
                    y1: 7,
                },
                frame_width: 16,
                frame_height: 10,
            },
            &mut scratch,
        );

        assert_eq!(report.runs, 4);
        assert_eq!(report.boundary_points, 16);
        assert!(report.quad.is_some());
    }

    #[test]
    fn compact_run_component_hull_dp_batch_finds_roi_quads() {
        let mut runs = CompactRunImage::default();
        runs.rebuild_from_sorted_row_runs(32, 32, (8..24).map(|y| (y, 8, 24)))
            .unwrap();
        let rois = [HalfOpenBoxU {
            x0: 0,
            y0: 0,
            x1: 32,
            y1: 32,
        }];
        let mut component_finder = ConnectedComponents::default();
        let mut scratch = CompactRunComponentHullDpQuadBatchScratch::default();
        let mut quads = Vec::new();

        let report = CompactRunComponentHullDpQuadBatchFinder::default()
            .find_into(
                CompactRunComponentHullDpQuadBatchArgs {
                    component_finder: &mut component_finder,
                    frame_width: 32,
                    frame_height: 32,
                    runs: &runs,
                    rois: &rois,
                },
                &mut scratch,
                &mut quads,
            )
            .unwrap();

        assert_eq!(report.component_count, 1);
        assert_eq!(report.roi_count, 1);
        assert_eq!(report.visited_component_count, 1);
        assert_eq!(report.quad_count, 1);
        assert_eq!(quads.len(), 1);
    }

    #[test]
    fn component_run_boundary_point_collector_clips_each_run_to_roi() {
        let runs = vec![
            ComponentRunSpan {
                y: 1,
                start_x: 1,
                end_x: 5,
                label: 0,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 7,
                end_x: 11,
                label: 1,
            },
            ComponentRunSpan {
                y: 3,
                start_x: 2,
                end_x: 9,
                label: 2,
            },
        ];
        let row_offsets = vec![0, 0, 2, 2, 3, 3];
        let mut scratch = ComponentRunBoundaryPointCollectScratch;
        let mut points = Vec::new();

        let report = ComponentRunBoundaryPointCollector.collect_into(
            ComponentRunBoundaryPointCollectArgs {
                runs: &runs,
                row_offsets: &row_offsets,
                roi: HalfOpenBoxU {
                    x0: 3,
                    y0: 1,
                    x1: 8,
                    y1: 4,
                },
                frame_width: 12,
                frame_height: 5,
            },
            ComponentRunBoundaryPointCollectConfig,
            &mut scratch,
            &mut points,
        );

        assert_eq!(report.run_count, 3);
        assert_eq!(report.point_count, 12);
        assert_eq!(
            points,
            vec![
                PointI { x: 3, y: 1 },
                PointI { x: 3, y: 2 },
                PointI { x: 5, y: 1 },
                PointI { x: 5, y: 2 },
                PointI { x: 7, y: 1 },
                PointI { x: 7, y: 2 },
                PointI { x: 8, y: 1 },
                PointI { x: 8, y: 2 },
                PointI { x: 3, y: 3 },
                PointI { x: 3, y: 4 },
                PointI { x: 8, y: 3 },
                PointI { x: 8, y: 4 },
            ]
        );
    }

    #[test]
    fn component_run_boundary_point_collector_rejects_missing_offsets() {
        let runs = vec![ComponentRunSpan {
            y: 1,
            start_x: 1,
            end_x: 5,
            label: 0,
        }];
        let mut scratch = ComponentRunBoundaryPointCollectScratch;
        let mut points = vec![PointI { x: 9, y: 9 }];

        let report = ComponentRunBoundaryPointCollector.collect_into(
            ComponentRunBoundaryPointCollectArgs {
                runs: &runs,
                row_offsets: &[0, 0],
                roi: HalfOpenBoxU {
                    x0: 1,
                    y0: 1,
                    x1: 5,
                    y1: 3,
                },
                frame_width: 12,
                frame_height: 5,
            },
            ComponentRunBoundaryPointCollectConfig,
            &mut scratch,
            &mut points,
        );

        assert_eq!(report, ComponentRunBoundaryPointCollectReport::default());
        assert!(points.is_empty());
    }

    #[test]
    fn component_run_boundary_extrema_quad_uses_first_and_last_run_per_row() {
        let runs = vec![
            ComponentRunSpan {
                y: 1,
                start_x: 1,
                end_x: 5,
                label: 0,
            },
            ComponentRunSpan {
                y: 1,
                start_x: 7,
                end_x: 11,
                label: 1,
            },
            ComponentRunSpan {
                y: 3,
                start_x: 2,
                end_x: 9,
                label: 2,
            },
        ];
        let row_offsets = vec![0, 0, 2, 2, 3, 3];
        let mut scratch = ComponentRunBoundaryExtremaQuadScratch::default();

        let report = ComponentRunBoundaryExtremaQuadFinder.find(
            ComponentRunBoundaryExtremaQuadArgs {
                runs: &runs,
                row_offsets: &row_offsets,
                roi: HalfOpenBoxU {
                    x0: 3,
                    y0: 1,
                    x1: 8,
                    y1: 4,
                },
                frame_width: 12,
                frame_height: 5,
            },
            ComponentRunBoundaryExtremaQuadConfig,
            &mut scratch,
        );

        assert_eq!(
            report.quad,
            Some(ContourExtremaQuad {
                corners: [
                    PointI { x: 3, y: 1 },
                    PointI { x: 8, y: 1 },
                    PointI { x: 8, y: 4 },
                    PointI { x: 3, y: 4 },
                ],
            })
        );
    }

    #[derive(Clone, Copy, Debug)]
    struct ExternalComponentRun {
        y: usize,
        x0: usize,
        x1: usize,
        label: usize,
    }

    impl ComponentRunSpanEntry for ExternalComponentRun {
        fn component_y(self) -> usize {
            self.y
        }

        fn component_x0(self) -> usize {
            self.x0
        }

        fn component_x1(self) -> usize {
            self.x1
        }

        fn component_label(self) -> usize {
            self.label
        }
    }

    #[test]
    fn component_run_entry_boundary_extrema_quad_uses_external_runs() {
        let runs = vec![
            ExternalComponentRun {
                y: 1,
                x0: 1,
                x1: 5,
                label: 0,
            },
            ExternalComponentRun {
                y: 1,
                x0: 7,
                x1: 11,
                label: 1,
            },
            ExternalComponentRun {
                y: 3,
                x0: 2,
                x1: 9,
                label: 2,
            },
        ];
        let row_offsets = vec![0, 0, 2, 2, 3, 3];
        let mut scratch = ComponentRunEntryBoundaryExtremaQuadScratch::default();

        let report = ComponentRunEntryBoundaryExtremaQuadFinder.find(
            ComponentRunEntryBoundaryExtremaQuadArgs {
                runs: &runs,
                row_offsets: &row_offsets,
                roi: HalfOpenBoxU {
                    x0: 3,
                    y0: 1,
                    x1: 8,
                    y1: 4,
                },
                frame_width: 12,
                frame_height: 5,
            },
            ComponentRunEntryBoundaryExtremaQuadConfig::default(),
            &mut scratch,
        );

        assert_eq!(
            report.quad,
            Some(ContourExtremaQuad {
                corners: [
                    PointI { x: 3, y: 1 },
                    PointI { x: 8, y: 1 },
                    PointI { x: 8, y: 4 },
                    PointI { x: 3, y: 4 },
                ],
            })
        );
    }

    #[test]
    fn component_run_entry_boundary_extrema_batch_collects_active_roots() {
        let runs = vec![
            ExternalComponentRun {
                y: 1,
                x0: 1,
                x1: 5,
                label: 0,
            },
            ExternalComponentRun {
                y: 1,
                x0: 7,
                x1: 11,
                label: 1,
            },
            ExternalComponentRun {
                y: 3,
                x0: 8,
                x1: 12,
                label: 1,
            },
            ExternalComponentRun {
                y: 2,
                x0: 2,
                x1: 4,
                label: 2,
            },
        ];
        let active = vec![0, 1, 0];
        let mut scratch = ComponentRunEntryBoundaryExtremaBatchScratch::default();
        let mut quads = Vec::new();

        let report = ComponentRunEntryBoundaryExtremaBatchFinder.find_into(
            ComponentRunEntryBoundaryExtremaBatchArgs {
                runs: &runs,
                active_roots: &active,
                frame_width: 16,
                frame_height: 8,
            },
            ComponentRunEntryBoundaryExtremaBatchConfig,
            &mut scratch,
            &mut quads,
        );

        assert_eq!(report.active_roots, 1);
        assert_eq!(report.visited_runs, runs.len());
        assert_eq!(report.updated_runs, 2);
        assert_eq!(report.quads, 1);
        assert_eq!(quads[0].root, 1);
        assert_eq!(
            quads[0].quad,
            ContourExtremaQuad {
                corners: [
                    PointI { x: 7, y: 1 },
                    PointI { x: 11, y: 1 },
                    PointI { x: 12, y: 4 },
                    PointI { x: 8, y: 4 },
                ],
            }
        );
    }

    #[test]
    fn component_run_entry_roi_boundary_extrema_batch_clips_runs_by_roi_and_root() {
        let runs = vec![
            ExternalComponentRun {
                y: 1,
                x0: 1,
                x1: 8,
                label: 0,
            },
            ExternalComponentRun {
                y: 2,
                x0: 2,
                x1: 10,
                label: 0,
            },
            ExternalComponentRun {
                y: 2,
                x0: 0,
                x1: 12,
                label: 1,
            },
        ];
        let rois = [
            HalfOpenBoxU {
                x0: 3,
                y0: 1,
                x1: 9,
                y1: 4,
            },
            HalfOpenBoxU {
                x0: 20,
                y0: 20,
                x1: 24,
                y1: 24,
            },
        ];
        let mut scratch = ComponentRunEntryRoiBoundaryExtremaBatchScratch;
        let mut quads = Vec::new();

        let report = ComponentRunEntryRoiBoundaryExtremaBatchFinder::default().find_into(
            ComponentRunEntryRoiBoundaryExtremaBatchArgs {
                runs: &runs,
                parent: None,
                labels_rooted: true,
                root: 0,
                bbox: HalfOpenBoxU {
                    x0: 1,
                    y0: 1,
                    x1: 10,
                    y1: 3,
                },
                rois: &rois,
                frame_width: 16,
                frame_height: 8,
            },
            &mut scratch,
            &mut quads,
        );

        assert_eq!(report.roi_count, 2);
        assert_eq!(report.visited_run_count, 2);
        assert_eq!(report.quad_count, 1);
        assert_eq!(
            quads[0],
            ContourExtremaQuad {
                corners: [
                    PointI { x: 3, y: 1 },
                    PointI { x: 8, y: 1 },
                    PointI { x: 9, y: 3 },
                    PointI { x: 3, y: 3 },
                ],
            }
        );
    }

    #[test]
    fn component_run_boundary_extrema_quad_rejects_missing_offsets() {
        let runs = vec![ComponentRunSpan {
            y: 1,
            start_x: 1,
            end_x: 5,
            label: 0,
        }];
        let mut scratch = ComponentRunBoundaryExtremaQuadScratch::default();

        let report = ComponentRunBoundaryExtremaQuadFinder.find(
            ComponentRunBoundaryExtremaQuadArgs {
                runs: &runs,
                row_offsets: &[0, 0],
                roi: HalfOpenBoxU {
                    x0: 1,
                    y0: 1,
                    x1: 5,
                    y1: 3,
                },
                frame_width: 12,
                frame_height: 5,
            },
            ComponentRunBoundaryExtremaQuadConfig,
            &mut scratch,
        );

        assert_eq!(report.quad, None);
    }

    #[test]
    fn run_boundary_extrema_quad_rejects_empty_roi() {
        let mut runs = CompactRunImage::default();
        runs.rebuild_from_sorted_row_runs(12, 8, [(1, 2, 7)])
            .unwrap();

        let mut scratch = RunBoundaryExtremaQuadScratch::default();
        let report = RunBoundaryExtremaQuadFinder.find(
            RunBoundaryExtremaQuadArgs {
                runs: &runs,
                roi: HalfOpenBoxU {
                    x0: 8,
                    y0: 1,
                    x1: 8,
                    y1: 5,
                },
                frame_width: 12,
                frame_height: 8,
            },
            RunBoundaryExtremaQuadConfig,
            &mut scratch,
        );

        assert_eq!(report.quad, None);
    }

    #[test]
    fn mask_boundary_extrema_quad_scans_nonzero_runs_inside_roi() {
        let width = 8usize;
        let height = 6usize;
        let mut mask = vec![0u8; width * height];
        for x in 2..6 {
            mask[width + x] = 255;
        }
        for x in 1..7 {
            mask[3 * width + x] = 255;
        }

        let mut scratch = MaskBoundaryExtremaQuadScratch::default();
        let report = MaskBoundaryExtremaQuadFinder.find(
            MaskBoundaryExtremaQuadArgs {
                mask: &mask,
                roi: HalfOpenBoxU {
                    x0: 2,
                    y0: 1,
                    x1: 6,
                    y1: 5,
                },
                frame_width: width,
                frame_height: height,
            },
            MaskBoundaryExtremaQuadConfig,
            &mut scratch,
        );

        assert_eq!(
            report.quad,
            Some(ContourExtremaQuad {
                corners: [
                    PointI { x: 2, y: 1 },
                    PointI { x: 6, y: 1 },
                    PointI { x: 6, y: 4 },
                    PointI { x: 2, y: 4 },
                ],
            })
        );
    }

    #[test]
    fn mask_boundary_extrema_batch_extracts_quads_for_nonempty_rois() {
        let width = 8usize;
        let height = 6usize;
        let mut mask = vec![0u8; width * height];
        for x in 2..6 {
            mask[width + x] = 255;
        }
        for x in 1..7 {
            mask[3 * width + x] = 255;
        }
        mask[5 * width + 6] = 255;
        let rois = [
            HalfOpenBoxU {
                x0: 2,
                y0: 1,
                x1: 6,
                y1: 5,
            },
            HalfOpenBoxU {
                x0: 6,
                y0: 5,
                x1: 8,
                y1: 6,
            },
            HalfOpenBoxU {
                x0: 0,
                y0: 0,
                x1: 1,
                y1: 1,
            },
        ];
        let mut scratch = MaskBoundaryExtremaQuadBatchScratch::default();
        let mut quads = Vec::new();

        let report = MaskBoundaryExtremaQuadBatchFinder.find_into(
            MaskBoundaryExtremaQuadBatchArgs {
                mask: &mask,
                rois: &rois,
                frame_width: width,
                frame_height: height,
            },
            MaskBoundaryExtremaQuadBatchConfig,
            &mut scratch,
            &mut quads,
        );

        assert_eq!(report.roi_count, 3);
        assert_eq!(report.quad_count, 2);
        assert_eq!(quads.len(), 2);
    }

    #[test]
    fn run_span_boundary_extrema_quad_accepts_binary_runs() {
        let runs = vec![
            eidos_mask::BinaryRun {
                y: 1,
                start_x: 2,
                end_x: 6,
            },
            eidos_mask::BinaryRun {
                y: 3,
                start_x: 1,
                end_x: 7,
            },
        ];
        let mut scratch = RunSpanBoundaryExtremaQuadScratch::default();

        let report = RunSpanBoundaryExtremaQuadFinder.find(
            RunSpanBoundaryExtremaQuadArgs {
                runs: &runs,
                frame_width: 8,
                frame_height: 6,
            },
            RunSpanBoundaryExtremaQuadConfig,
            &mut scratch,
        );

        assert_eq!(report.run_count, 2);
        assert_eq!(
            report.quad,
            Some(ContourExtremaQuad {
                corners: [
                    PointI { x: 2, y: 1 },
                    PointI { x: 6, y: 1 },
                    PointI { x: 7, y: 4 },
                    PointI { x: 1, y: 4 },
                ],
            })
        );
    }

    #[test]
    fn active_hull_run_boundary_extrema_processes_scan_runs() {
        let runs = vec![
            eidos_mask::ComponentRunRecord {
                y: 1,
                x0: 2,
                x1: 6,
                label: 0,
            },
            eidos_mask::ComponentRunRecord {
                y: 2,
                x0: 3,
                x1: 7,
                label: 0,
            },
            eidos_mask::ComponentRunRecord {
                y: 4,
                x0: 10,
                x1: 14,
                label: 1,
            },
        ];
        let roots = [0, 1];
        let active_roots = [1, 0];
        let hull_roots = [1, 0];
        let no_run = usize::MAX;
        let mut min_sum = vec![i32::MAX; 2];
        let mut max_sum = vec![i32::MIN; 2];
        let mut min_diff = vec![i32::MAX; 2];
        let mut max_diff = vec![i32::MIN; 2];
        let mut min_sum_point = vec![PointI { x: 0, y: 0 }; 2];
        let mut max_sum_point = vec![PointI { x: 0, y: 0 }; 2];
        let mut min_diff_point = vec![PointI { x: 0, y: 0 }; 2];
        let mut max_diff_point = vec![PointI { x: 0, y: 0 }; 2];
        let mut points_seen = vec![0usize; 2];
        let mut hull_run_heads = vec![no_run; 2];
        let mut hull_run_tails = vec![no_run; 2];
        let mut hull_span_counts = vec![0usize; 2];
        let mut hull_run_next = vec![no_run; runs.len()];
        let mut hull_row_spans = Vec::<HullRowSpanRecord>::new();
        let mut scratch = ActiveHullRunBoundaryExtremaScratch::default();

        let report =
            ActiveHullRunBoundaryExtremaProcessor::new(ActiveHullRunBoundaryExtremaConfig {
                chain_by_root: false,
                build_hull_spans: true,
                skip_extrema_for_hull: false,
                no_run,
                hull_row_sample: ActiveHullRunBoundaryExtremaRowSampleConfig::default(),
                active_row_sample: ActiveHullRunBoundaryExtremaRowSampleConfig::default(),
            })
            .process(
                ActiveHullRunBoundaryExtremaArgs {
                    roots: &roots,
                    runs: &runs,
                    active_roots: &active_roots,
                    hull_roots: &hull_roots,
                    root_run_heads: &[],
                    root_run_next: &[],
                    component_x0: &[2, 10],
                    component_y0: &[1, 4],
                    component_x1: &[7, 14],
                    component_y1: &[3, 5],
                    frame_width: 16,
                    frame_height: 8,
                    min_sum: &mut min_sum,
                    max_sum: &mut max_sum,
                    min_diff: &mut min_diff,
                    max_diff: &mut max_diff,
                    min_sum_point: &mut min_sum_point,
                    max_sum_point: &mut max_sum_point,
                    min_diff_point: &mut min_diff_point,
                    max_diff_point: &mut max_diff_point,
                    points_seen: &mut points_seen,
                    hull_run_heads: &mut hull_run_heads,
                    hull_run_tails: &mut hull_run_tails,
                    hull_span_counts: &mut hull_span_counts,
                    hull_run_next: &mut hull_run_next,
                    hull_row_spans: &mut hull_row_spans,
                },
                &mut scratch,
            );

        assert_eq!(report.visited_runs, 2);
        assert_eq!(report.active_runs, 2);
        assert_eq!(report.hull_runs, 2);
        assert_eq!(report.extrema_updates, 2);
        assert_eq!(report.hull_linked_runs, 2);
        assert_eq!(points_seen[0], 8);
        assert_eq!(hull_span_counts[0], 2);
        assert_eq!(hull_row_spans.len(), 2);
    }

    #[test]
    fn active_hull_bbox_row_run_boundary_extrema_processes_bbox_rows() {
        let runs = vec![
            eidos_mask::ComponentRunRecord {
                y: 0,
                x0: 1,
                x1: 3,
                label: 1,
            },
            eidos_mask::ComponentRunRecord {
                y: 1,
                x0: 2,
                x1: 6,
                label: 0,
            },
            eidos_mask::ComponentRunRecord {
                y: 2,
                x0: 3,
                x1: 7,
                label: 0,
            },
            eidos_mask::ComponentRunRecord {
                y: 4,
                x0: 10,
                x1: 14,
                label: 1,
            },
        ];
        let row_offsets = vec![0, 1, 2, 3, 3, 4];
        let roots = [0, 1];
        let active_roots = [1, 0];
        let hull_roots = [1, 0];
        let no_run = usize::MAX;
        let mut min_sum = vec![i32::MAX; 2];
        let mut max_sum = vec![i32::MIN; 2];
        let mut min_diff = vec![i32::MAX; 2];
        let mut max_diff = vec![i32::MIN; 2];
        let mut min_sum_point = vec![PointI { x: 0, y: 0 }; 2];
        let mut max_sum_point = vec![PointI { x: 0, y: 0 }; 2];
        let mut min_diff_point = vec![PointI { x: 0, y: 0 }; 2];
        let mut max_diff_point = vec![PointI { x: 0, y: 0 }; 2];
        let mut points_seen = vec![0usize; 2];
        let mut hull_run_heads = vec![no_run; 2];
        let mut hull_run_tails = vec![no_run; 2];
        let mut hull_span_counts = vec![0usize; 2];
        let mut hull_run_next = vec![no_run; runs.len()];
        let mut hull_row_spans = Vec::<HullRowSpanRecord>::new();
        let mut scratch = ActiveHullBboxRowRunBoundaryExtremaScratch::default();

        let report = ActiveHullBboxRowRunBoundaryExtremaProcessor::new(
            ActiveHullBboxRowRunBoundaryExtremaConfig {
                chain_by_root: false,
                build_hull_spans: true,
                skip_extrema_for_hull: false,
                no_run,
                hull_row_sample: ActiveHullRunBoundaryExtremaRowSampleConfig::default(),
                active_row_sample: ActiveHullRunBoundaryExtremaRowSampleConfig::default(),
            },
        )
        .process(
            ActiveHullBboxRowRunBoundaryExtremaArgs {
                roots: &roots,
                runs: &runs,
                row_offsets: &row_offsets,
                active_roots: &active_roots,
                hull_roots: &hull_roots,
                component_x0: &[2, 10],
                component_y0: &[1, 4],
                component_x1: &[7, 14],
                component_y1: &[3, 5],
                frame_width: 16,
                frame_height: 8,
                min_sum: &mut min_sum,
                max_sum: &mut max_sum,
                min_diff: &mut min_diff,
                max_diff: &mut max_diff,
                min_sum_point: &mut min_sum_point,
                max_sum_point: &mut max_sum_point,
                min_diff_point: &mut min_diff_point,
                max_diff_point: &mut max_diff_point,
                points_seen: &mut points_seen,
                hull_run_heads: &mut hull_run_heads,
                hull_run_tails: &mut hull_run_tails,
                hull_span_counts: &mut hull_span_counts,
                hull_run_next: &mut hull_run_next,
                hull_row_spans: &mut hull_row_spans,
            },
            &mut scratch,
        );

        assert_eq!(report.visited_roots, 2);
        assert_eq!(report.skipped_roots, 0);
        assert_eq!(report.run_report.visited_runs, 2);
        assert_eq!(report.run_report.active_runs, 2);
        assert_eq!(report.run_report.hull_runs, 2);
        assert_eq!(points_seen[0], 8);
        assert_eq!(hull_span_counts[0], 2);
        assert_eq!(hull_row_spans.len(), 2);
    }

    #[test]
    fn active_hull_run_boundary_extrema_process_selector_uses_fused_runs() {
        let cc_runs = Vec::<eidos_mask::ComponentRunRecord>::new();
        let fused_runs = vec![eidos_mask::PackedComponentRun {
            y: 2,
            x0: 3,
            x1: 8,
            label: 0,
        }];
        let roots = [0];
        let active_roots = [1];
        let hull_roots = [1];
        let no_run = usize::MAX;
        let mut min_sum = vec![i32::MAX; 1];
        let mut max_sum = vec![i32::MIN; 1];
        let mut min_diff = vec![i32::MAX; 1];
        let mut max_diff = vec![i32::MIN; 1];
        let mut min_sum_point = vec![PointI { x: 0, y: 0 }; 1];
        let mut max_sum_point = vec![PointI { x: 0, y: 0 }; 1];
        let mut min_diff_point = vec![PointI { x: 0, y: 0 }; 1];
        let mut max_diff_point = vec![PointI { x: 0, y: 0 }; 1];
        let mut points_seen = vec![0usize; 1];
        let mut hull_run_heads = vec![no_run; 1];
        let mut hull_run_tails = vec![no_run; 1];
        let mut hull_span_counts = vec![0usize; 1];
        let mut hull_run_next = Vec::new();
        let mut hull_row_spans = Vec::<HullRowSpanRecord>::new();
        let mut scratch = ActiveHullRunBoundaryExtremaProcessSelectScratch::default();

        let report = ActiveHullRunBoundaryExtremaProcessSelector::new(
            ActiveHullRunBoundaryExtremaProcessSelectConfig {
                prebuilt_current_geom: false,
                process_by_bbox_rows: false,
                chain_runs: false,
                prebuilt_current_chains: false,
                scan_cc_runs: false,
                onepass_geom: false,
                no_run,
                hull_row_sample: ActiveHullRunBoundaryExtremaRowSampleConfig::default(),
                active_row_sample: ActiveHullRunBoundaryExtremaRowSampleConfig::default(),
            },
        )
        .process(
            ActiveHullRunBoundaryExtremaProcessSelectArgs {
                roots: &roots,
                cc_runs: &cc_runs,
                fused_runs: &fused_runs,
                row_offsets: &[],
                active_roots: &active_roots,
                hull_roots: &hull_roots,
                root_run_heads: &[],
                root_run_next: &[],
                component_x0: &[3],
                component_y0: &[2],
                component_x1: &[8],
                component_y1: &[3],
                frame_width: 12,
                frame_height: 8,
                min_sum: &mut min_sum,
                max_sum: &mut max_sum,
                min_diff: &mut min_diff,
                max_diff: &mut max_diff,
                min_sum_point: &mut min_sum_point,
                max_sum_point: &mut max_sum_point,
                min_diff_point: &mut min_diff_point,
                max_diff_point: &mut max_diff_point,
                points_seen: &mut points_seen,
                hull_run_heads: &mut hull_run_heads,
                hull_run_tails: &mut hull_run_tails,
                hull_span_counts: &mut hull_span_counts,
                hull_run_next: &mut hull_run_next,
                hull_row_spans: &mut hull_row_spans,
            },
            &mut scratch,
        );

        assert_eq!(
            report.mode,
            ActiveHullRunBoundaryExtremaProcessMode::ScannedFusedRuns
        );
        assert_eq!(report.run_report.visited_runs, 1);
        assert_eq!(report.run_report.active_runs, 1);
        assert_eq!(report.run_report.hull_runs, 1);
        assert_eq!(points_seen[0], 4);
        assert_eq!(hull_span_counts[0], 1);
        assert_eq!(hull_row_spans.len(), 1);
    }

    #[test]
    fn active_hull_rooted_run_span_boundary_extrema_processes_scan_spans() {
        let no_run = usize::MAX;
        let spans = vec![
            eidos_mask::TraceComponentRunRootScanSpan {
                root: 0,
                y: 2,
                x0: 3,
                x1: 8,
                include_hull: true,
            },
            eidos_mask::TraceComponentRunRootScanSpan {
                root: 0,
                y: 3,
                x0: 4,
                x1: 7,
                include_hull: false,
            },
        ];
        let mut min_sum = vec![i32::MAX; 1];
        let mut max_sum = vec![i32::MIN; 1];
        let mut min_diff = vec![i32::MAX; 1];
        let mut max_diff = vec![i32::MIN; 1];
        let mut min_sum_point = vec![PointI { x: 0, y: 0 }; 1];
        let mut max_sum_point = vec![PointI { x: 0, y: 0 }; 1];
        let mut min_diff_point = vec![PointI { x: 0, y: 0 }; 1];
        let mut max_diff_point = vec![PointI { x: 0, y: 0 }; 1];
        let mut points_seen = vec![0usize; 1];
        let mut hull_run_heads = vec![no_run; 1];
        let mut hull_run_tails = vec![no_run; 1];
        let mut hull_span_counts = vec![0usize; 1];
        let mut hull_run_next = Vec::new();
        let mut hull_row_spans = Vec::<HullRowSpanRecord>::new();
        let mut scratch = ActiveHullRootedRunSpanBoundaryExtremaScratch::default();

        let report = ActiveHullRootedRunSpanBoundaryExtremaProcessor::new(
            ActiveHullRootedRunSpanBoundaryExtremaConfig {
                chain_by_root: false,
                build_hull_spans: true,
                skip_extrema_for_hull: false,
                no_run,
                hull_row_sample: ActiveHullRunBoundaryExtremaRowSampleConfig::default(),
                active_row_sample: ActiveHullRunBoundaryExtremaRowSampleConfig::default(),
            },
        )
        .process(
            ActiveHullRootedRunSpanBoundaryExtremaArgs {
                spans: spans.as_slice(),
                active: true,
                component_x0: &[3],
                component_y0: &[2],
                component_x1: &[8],
                component_y1: &[4],
                frame_width: 12,
                frame_height: 8,
                min_sum: &mut min_sum,
                max_sum: &mut max_sum,
                min_diff: &mut min_diff,
                max_diff: &mut max_diff,
                min_sum_point: &mut min_sum_point,
                max_sum_point: &mut max_sum_point,
                min_diff_point: &mut min_diff_point,
                max_diff_point: &mut max_diff_point,
                points_seen: &mut points_seen,
                hull_run_heads: &mut hull_run_heads,
                hull_run_tails: &mut hull_run_tails,
                hull_span_counts: &mut hull_span_counts,
                hull_run_next: &mut hull_run_next,
                hull_row_spans: &mut hull_row_spans,
            },
            &mut scratch,
        );

        assert_eq!(report.visited_spans, 2);
        assert_eq!(report.run_report.visited_runs, 2);
        assert_eq!(report.run_report.active_runs, 2);
        assert_eq!(report.run_report.hull_runs, 1);
        assert_eq!(report.run_report.extrema_updates, 2);
        assert_eq!(points_seen[0], 8);
        assert_eq!(hull_span_counts[0], 1);
        assert_eq!(hull_row_spans.len(), 1);
    }

    #[test]
    fn active_hull_run_boundary_extrema_processes_rooted_run() {
        let no_run = usize::MAX;
        let mut min_sum = vec![i32::MAX; 1];
        let mut max_sum = vec![i32::MIN; 1];
        let mut min_diff = vec![i32::MAX; 1];
        let mut max_diff = vec![i32::MIN; 1];
        let mut min_sum_point = vec![PointI { x: 0, y: 0 }; 1];
        let mut max_sum_point = vec![PointI { x: 0, y: 0 }; 1];
        let mut min_diff_point = vec![PointI { x: 0, y: 0 }; 1];
        let mut max_diff_point = vec![PointI { x: 0, y: 0 }; 1];
        let mut points_seen = vec![0usize; 1];
        let mut hull_run_heads = vec![no_run; 1];
        let mut hull_run_tails = vec![no_run; 1];
        let mut hull_span_counts = vec![0usize; 1];
        let mut hull_run_next = Vec::new();
        let mut hull_row_spans = Vec::<HullRowSpanRecord>::new();
        let mut scratch = ActiveHullRunBoundaryExtremaScratch::default();

        let report =
            ActiveHullRunBoundaryExtremaProcessor::new(ActiveHullRunBoundaryExtremaConfig {
                chain_by_root: false,
                build_hull_spans: true,
                skip_extrema_for_hull: false,
                no_run,
                hull_row_sample: ActiveHullRunBoundaryExtremaRowSampleConfig::default(),
                active_row_sample: ActiveHullRunBoundaryExtremaRowSampleConfig::default(),
            })
            .process_rooted_run(
                ActiveHullRootedRunBoundaryExtremaArgs {
                    root: 0,
                    y: 2,
                    x0: 3,
                    x1: 8,
                    active: true,
                    hull_candidate: true,
                    component_x0: &[3],
                    component_y0: &[2],
                    component_x1: &[8],
                    component_y1: &[3],
                    frame_width: 12,
                    frame_height: 8,
                    min_sum: &mut min_sum,
                    max_sum: &mut max_sum,
                    min_diff: &mut min_diff,
                    max_diff: &mut max_diff,
                    min_sum_point: &mut min_sum_point,
                    max_sum_point: &mut max_sum_point,
                    min_diff_point: &mut min_diff_point,
                    max_diff_point: &mut max_diff_point,
                    points_seen: &mut points_seen,
                    hull_run_heads: &mut hull_run_heads,
                    hull_run_tails: &mut hull_run_tails,
                    hull_span_counts: &mut hull_span_counts,
                    hull_run_next: &mut hull_run_next,
                    hull_row_spans: &mut hull_row_spans,
                },
                &mut scratch,
            );

        assert_eq!(report.visited_runs, 1);
        assert_eq!(report.active_runs, 1);
        assert_eq!(report.hull_runs, 1);
        assert_eq!(report.extrema_updates, 1);
        assert_eq!(report.hull_linked_runs, 1);
        assert_eq!(points_seen[0], 4);
        assert_eq!(hull_span_counts[0], 1);
    }
}
