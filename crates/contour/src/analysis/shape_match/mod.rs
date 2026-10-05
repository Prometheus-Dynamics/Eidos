use super::baseline::*;
use super::geometry::*;
use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

pub fn match_contour_shapes(
    left: &Contour,
    right: &Contour,
    metric: ShapeMatchMetric,
) -> ShapeMatchResult {
    match_hu_moments(contour_hu_moments(left), contour_hu_moments(right), metric)
}

pub fn match_hu_moments(
    left: HuMoments,
    right: HuMoments,
    metric: ShapeMatchMetric,
) -> ShapeMatchResult {
    let left = signed_log_hu(left);
    let right = signed_log_hu(right);
    let score = match metric {
        ShapeMatchMetric::HuI1 => left
            .iter()
            .zip(right.iter())
            .map(|(left, right)| {
                if left.abs() <= f64::EPSILON || right.abs() <= f64::EPSILON {
                    0.0
                } else {
                    (1.0 / left - 1.0 / right).abs()
                }
            })
            .sum(),
        ShapeMatchMetric::HuI2 => left
            .iter()
            .zip(right.iter())
            .map(|(left, right)| (left - right).abs())
            .sum(),
        ShapeMatchMetric::HuI3 => left
            .iter()
            .zip(right.iter())
            .map(|(left, right)| {
                if left.abs() <= f64::EPSILON {
                    0.0
                } else {
                    ((left - right) / left).abs()
                }
            })
            .fold(0.0, f64::max),
    };
    ShapeMatchResult { metric, score }
}

pub fn contour_shape_metrics(contour: &Contour) -> ContourShapeMetrics {
    let analysis = analyze_contour(contour);
    let hull = convex_hull(contour);
    let hull_area = polygon_area(&hull.points);
    let bounds_area = analysis.bounds.width as f32 * analysis.bounds.height as f32;
    let circularity = if analysis.perimeter <= f32::EPSILON {
        0.0
    } else {
        (4.0 * core::f32::consts::PI * analysis.area) / (analysis.perimeter * analysis.perimeter)
    };
    let solidity = if hull_area <= f32::EPSILON {
        0.0
    } else {
        analysis.area / hull_area
    };
    let extent = if bounds_area <= f32::EPSILON {
        0.0
    } else {
        analysis.area / bounds_area
    };
    let rect = min_area_rect(contour).unwrap_or_default();
    let major_axis = rect.size.width.max(rect.size.height).abs();
    let minor_axis = rect.size.width.min(rect.size.height).abs();
    let aspect_ratio = if minor_axis <= f32::EPSILON {
        0.0
    } else {
        major_axis / minor_axis
    };
    let eccentricity = if major_axis <= f32::EPSILON {
        0.0
    } else {
        (1.0 - (minor_axis * minor_axis) / (major_axis * major_axis))
            .max(0.0)
            .sqrt()
    };
    ContourShapeMetrics {
        circularity,
        solidity,
        extent,
        eccentricity,
        orientation_degrees: rect.angle_degrees,
        major_axis,
        minor_axis,
        aspect_ratio,
    }
}
