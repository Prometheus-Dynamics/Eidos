use eidos_core::EidosError;
pub use eidos_geometry::{PointF, PointI, Quad, RectI, RotatedRect, SizeF};

pub type EidosResult<T> = Result<T, EidosError>;

mod analysis;
mod find_contours;
mod types;

pub use analysis::{
    ConvexHullScratch, analyze_contour, approximate_contour_douglas_peucker_into,
    approximate_quad_douglas_peucker, audit_contour_hierarchy, classify_polygon_len,
    contour_hu_moments, contour_shape_metrics, contour_spatial_moments, convex_hull,
    convex_hull_into, convexity_defects, convexity_defects_into, enclosing_circle,
    extract_quad_candidate, is_convex, match_contour_shapes, match_hu_moments, min_area_rect,
    minimum_enclosing_triangle_policy, polygon_area, polygon_is_convex, polygon_perimeter,
    quad_candidate, rotated_rects_intersect, select_top_n, select_top_n_by, select_top_n_by_into,
    select_top_n_into, subpixel_refinement_policy,
};
pub use types::{
    Contour, ContourAnalysis, ContourApproximationMode, ContourConnectivity, ContourFilter,
    ContourFilterConfig, ContourFinder, ContourFinderArgs, ContourFinderConfig,
    ContourFinderMetricsOutput, ContourFinderOutput, ContourFinderRoiArgs, ContourHierarchyAudit,
    ContourHierarchyEntry, ContourMeasurement, ContourMeasurements, ContourMeasurer,
    ContourOutputFilterConfig, ContourQuadExtractionConfig, ContourQuadExtractionReport,
    ContourQuadExtractor, ContourRankConfig, ContourRanker, ContourRankings, ContourShapeMetrics,
    ContourSimplifier, ContourSortOrder, ContourTraceAlgorithm, ContourWorkspace, Contours,
    ConvexHull, ConvexityDefect, ConvexityDefects, DouglasPeuckerConfig,
    DouglasPeuckerEpsilonPolicy, DouglasPeuckerQuadScratch, EnclosingCircle, HuMoments,
    LargestContour, LargestContourMetric, MinimumEnclosingTrianglePolicy, PolygonShape,
    QuadCandidate, QuadCandidates, QuadExtraction, QuadExtractionConfig, QuadRejectionReason,
    ShapeMatchMetric, ShapeMatchResult, SimplifyConfig, SimplifyMode, SpatialMoments,
    SubpixelRefinementPolicy,
};

#[cfg(test)]
mod tests;
