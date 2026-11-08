//! Contour tracing, hierarchy, approximation and candidate quads.
//!
//! Without the default `std` feature the crate is `no_std` + `alloc`.
// Unit tests link std (the harness) while the code under test takes the
// `no_std` paths.
#![cfg_attr(not(any(feature = "std", test)), no_std)]

extern crate alloc;

use eidos_core::EidosError;
pub use eidos_geometry::{PointF, PointI, Quad, RectI, RotatedRect, SizeF};

pub type EidosResult<T> = Result<T, EidosError>;

/// Reads a boolean tuning knob from the environment: `Some(true)` for `1`
/// or `true` (any case), `Some(false)` for any other value, `None` when it
/// is unset or not Unicode. Without `std` there is no environment, so every
/// knob takes its default.
pub(crate) fn env_flag(name: &str) -> Option<bool> {
    #[cfg(feature = "std")]
    {
        std::env::var(name)
            .ok()
            .map(|value| value == "1" || value.eq_ignore_ascii_case("true"))
    }
    #[cfg(not(feature = "std"))]
    {
        let _ = name;
        None
    }
}

#[cfg(test)]
mod accel;
mod analysis;
mod candidate_quads;
pub mod catalog;
mod find_contours;
mod retrieval;
mod roi_mask;
mod run_outer_contours;
mod types;

pub use analysis::{
    ConvexHullScratch, TehChinCurvature, TehChinScratch, analyze_contour,
    approximate_contour_douglas_peucker_into, approximate_contour_teh_chin_into,
    approximate_quad_douglas_peucker, audit_contour_hierarchy, classify_polygon_len,
    contour_hu_moments, contour_shape_metrics, contour_spatial_moments, convex_hull,
    convex_hull_into, convexity_defects, convexity_defects_into, enclosing_circle,
    extract_quad_candidate, fit_ellipse, fit_line, is_convex, match_contour_shapes,
    match_hu_moments, min_area_rect, minimum_enclosing_triangle_policy, point_polygon_test,
    polygon_area, polygon_is_convex, polygon_perimeter, quad_candidate, rotated_rects_intersect,
    select_top_n, select_top_n_by, select_top_n_by_into, select_top_n_into,
    subpixel_refinement_policy,
};
pub use candidate_quads::CompactRunRoiQuadTraceReport;
pub use candidate_quads::{
    CompactRunFrameBoundsQuadTraceArgs, CompactRunIndexedRoiQuadTraceArgs,
    CompactRunRoiQuadTraceArgs, CompactRunRoiQuadTraceConfig, CompactRunRoiQuadTraceReport,
    CompactRunRoiQuadTraceScratch, CompactRunRoiQuadTracer, ContourCandidateQuadFinder,
    ContourCandidateQuadFinderArgs, ContourCandidateQuadFinderCompactRunBandsRoiArgs,
    ContourCandidateQuadFinderConfig, ContourCandidateQuadFinderReport,
    ContourCandidateQuadFinderRoiArgs, ContourCandidateQuadRunsReport, ContourCandidateQuadTiming,
    RunQuadRoute, RunQuadSlices, RunQuadsSubstageNs,
};
pub use retrieval::{
    ContourLinks, ContourRetrievalMode, ContourRetriever, LINK_FIRST_CHILD, LINK_NEXT, LINK_PARENT,
    LINK_PREV, find_contours,
};
pub use roi_mask::{
    RoiMaskPixelCountArgs, RoiMaskPixelCountConfig, RoiMaskPixelCountReport,
    RoiMaskPixelCountScratch, RoiMaskPixelCounter,
};
pub use types::{
    Contour, ContourAnalysis, ContourApproximationMode, ContourFilter, ContourFilterConfig,
    ContourFinder, ContourFinderArgs, ContourFinderConfig, ContourMeasurements, ContourMeasurer,
    ContourQuadExtractionConfig, ContourRankConfig, ContourRanker, ContourSimplifier,
    ContourTraceAlgorithm, Contours, DouglasPeuckerConfig, DouglasPeuckerEpsilonPolicy,
    LargestContour, LargestContourMetric, QuadCandidate, QuadCandidates, ShapeMatchMetric,
    SimplifyConfig,
};
#[allow(unused_imports)]
pub(crate) use types::{
    ContourConnectivity, ContourFinderMetricsOutput, ContourFinderOutput, ContourFinderRoiArgs,
    ContourHierarchyAudit, ContourHierarchyEntry, ContourMeasurement, ContourOutputFilterConfig,
    ContourQuadExtractionReport, ContourQuadExtractor, ContourRankings, ContourShapeMetrics,
    ContourSortOrder, ConvexHull, ConvexityDefect, ConvexityDefects, DouglasPeuckerQuadScratch,
    EnclosingCircle, HuMoments, MinimumEnclosingTrianglePolicy, PolygonShape, QuadExtraction,
    QuadExtractionConfig, QuadRejectionReason, ShapeMatchResult, SimplifyMode, SpatialMoments,
    SubpixelRefinementPolicy,
};

#[cfg(test)]
mod tests;
