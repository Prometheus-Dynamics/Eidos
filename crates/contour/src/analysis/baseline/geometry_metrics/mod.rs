use crate::analysis::geometry::analyze_contour;
use crate::analysis::shape_match::contour_shape_metrics;
use crate::{
    Contour, ContourFilterConfig, ContourMeasurement, HuMoments, LargestContourMetric, PointF,
    PointI, RectI, SimplifyConfig, SimplifyMode,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

pub(crate) fn contour_matches_analysis(config: ContourFilterConfig, contour: &Contour) -> bool {
    let measurement = measure_contour(contour);
    if !contour_matches_without_analysis(config, measurement) {
        return false;
    }
    if config.min_area.is_none()
        && config.max_area.is_none()
        && config.min_perimeter.is_none()
        && config.max_perimeter.is_none()
    {
        return true;
    }
    let analysis = analyze_contour(contour);
    if config.min_area.is_some_and(|min| analysis.area < min) {
        return false;
    }
    if config.max_area.is_some_and(|max| analysis.area > max) {
        return false;
    }
    if config
        .min_perimeter
        .is_some_and(|min| analysis.perimeter < min)
    {
        return false;
    }
    if config
        .max_perimeter
        .is_some_and(|max| analysis.perimeter > max)
    {
        return false;
    }
    true
}

pub(crate) fn contour_matches_without_analysis(
    config: ContourFilterConfig,
    measurement: ContourMeasurement,
) -> bool {
    if config
        .min_points
        .is_some_and(|min| measurement.point_count < min)
    {
        return false;
    }
    if config
        .max_points
        .is_some_and(|max| measurement.point_count > max)
    {
        return false;
    }
    if config
        .min_width
        .is_some_and(|min| measurement.bounds.width < min)
    {
        return false;
    }
    if config
        .min_height
        .is_some_and(|min| measurement.bounds.height < min)
    {
        return false;
    }
    if config
        .min_vertices
        .is_some_and(|min| measurement.point_count < min)
    {
        return false;
    }
    if config
        .max_vertices
        .is_some_and(|max| measurement.point_count > max)
    {
        return false;
    }
    true
}

pub(crate) fn simplify_contour_in_place(
    contour: &mut Contour,
    config: SimplifyConfig,
    scratch: &mut Vec<PointI>,
) {
    if config.mode == SimplifyMode::None || contour.points.len() <= 2 || config.epsilon <= 0.0 {
        return;
    }
    scratch.clear();
    douglas_peucker(&contour.points, config.epsilon, scratch);
    if config.closed && scratch.len() > 2 && scratch.first() == scratch.last() {
        scratch.pop();
    }
    contour.points.clear();
    contour.points.extend_from_slice(scratch);
}

pub(crate) fn douglas_peucker(points: &[PointI], epsilon: f32, out: &mut Vec<PointI>) {
    if points.len() <= 2 {
        out.extend_from_slice(points);
        return;
    }
    let first = points[0];
    let last = points[points.len() - 1];
    let mut index = 0usize;

    let dx = (last.x - first.x) as f32;
    let dy = (last.y - first.y) as f32;
    let epsilon_sq = epsilon * epsilon;
    let should_split = if dx == 0.0 && dy == 0.0 {
        let mut max_distance_sq = 0.0f32;
        for (i, point) in points.iter().enumerate().take(points.len() - 1).skip(1) {
            let distance_sq = squared_distance_f32(*point, first);
            if distance_sq > max_distance_sq {
                max_distance_sq = distance_sq;
                index = i;
            }
        }
        max_distance_sq > epsilon_sq
    } else {
        let line_len_sq = dx * dx + dy * dy;
        let line_term = (last.x as f32 * first.y as f32) - (last.y as f32 * first.x as f32);
        let mut max_numerator_sq = 0.0f32;
        for (i, point) in points.iter().enumerate().take(points.len() - 1).skip(1) {
            let numerator = ((dy * point.x as f32) - (dx * point.y as f32) + line_term).abs();
            let numerator_sq = numerator * numerator;
            if numerator_sq > max_numerator_sq {
                max_numerator_sq = numerator_sq;
                index = i;
            }
        }
        max_numerator_sq > epsilon_sq * line_len_sq
    };

    if should_split {
        douglas_peucker(&points[..=index], epsilon, out);
        out.pop();
        douglas_peucker(&points[index..], epsilon, out);
    } else {
        out.push(first);
        out.push(last);
    }
}

#[inline(always)]
fn squared_distance_f32(a: PointI, b: PointI) -> f32 {
    let dx = (a.x - b.x) as f32;
    let dy = (a.y - b.y) as f32;
    dx * dx + dy * dy
}

pub(crate) fn perpendicular_distance(point: PointI, start: PointI, end: PointI) -> f32 {
    let dx = (end.x - start.x) as f32;
    let dy = (end.y - start.y) as f32;
    if dx == 0.0 && dy == 0.0 {
        return distance(point, start);
    }
    (((dy * point.x as f32) - (dx * point.y as f32) + (end.x as f32 * start.y as f32)
        - (end.y as f32 * start.x as f32))
        .abs())
        / (dx * dx + dy * dy).sqrt()
}

pub(crate) fn cross(a: PointI, b: PointI, c: PointI) -> i64 {
    let abx = (b.x - a.x) as i64;
    let aby = (b.y - a.y) as i64;
    let acx = (c.x - a.x) as i64;
    let acy = (c.y - a.y) as i64;
    abx * acy - aby * acx
}

pub(crate) fn normalized_central(mu: f64, m00: f64, order: i32) -> f64 {
    mu / m00.powf(1.0 + order as f64 * 0.5)
}

pub(crate) fn signed_log_hu(hu: HuMoments) -> [f64; 7] {
    hu.values.map(|value| {
        if value.abs() <= f64::EPSILON {
            0.0
        } else {
            value.signum() * value.abs().log10().abs()
        }
    })
}

pub(crate) fn distance(a: PointI, b: PointI) -> f32 {
    let dx = (a.x - b.x) as f32;
    let dy = (a.y - b.y) as f32;
    (dx * dx + dy * dy).sqrt()
}

pub(crate) fn metric_value(metric: LargestContourMetric, contour: &Contour) -> f32 {
    let measurement = measure_contour(contour);
    match metric {
        LargestContourMetric::PointCount => measurement.point_count as f32,
        LargestContourMetric::BoundsArea => {
            measurement.bounds.width as f32 * measurement.bounds.height as f32
        }
        LargestContourMetric::Area => analyze_contour(contour).area,
        LargestContourMetric::Perimeter => analyze_contour(contour).perimeter,
        LargestContourMetric::Circularity => contour_shape_metrics(contour).circularity,
        LargestContourMetric::Solidity => contour_shape_metrics(contour).solidity,
        LargestContourMetric::Extent => contour_shape_metrics(contour).extent,
        LargestContourMetric::AspectRatio => contour_shape_metrics(contour).aspect_ratio,
    }
}

pub(crate) fn has_separating_axis(a: &[PointF; 4], b: &[PointF; 4]) -> bool {
    for i in 0..4 {
        let p0 = a[i];
        let p1 = a[(i + 1) & 3];
        let axis = PointF {
            x: -(p1.y - p0.y),
            y: p1.x - p0.x,
        };
        let (a_min, a_max) = project_points(a, axis);
        let (b_min, b_max) = project_points(b, axis);
        if a_max < b_min || b_max < a_min {
            return true;
        }
    }
    false
}

pub(crate) fn project_points(points: &[PointF; 4], axis: PointF) -> (f32, f32) {
    let mut min = f32::INFINITY;
    let mut max = f32::NEG_INFINITY;
    for point in points {
        let value = point.x * axis.x + point.y * axis.y;
        min = min.min(value);
        max = max.max(value);
    }
    (min, max)
}

pub(crate) fn measure_contour(contour: &Contour) -> ContourMeasurement {
    let mut min_x = i32::MAX;
    let mut min_y = i32::MAX;
    let mut max_x = i32::MIN;
    let mut max_y = i32::MIN;
    for point in &contour.points {
        min_x = min_x.min(point.x);
        min_y = min_y.min(point.y);
        max_x = max_x.max(point.x);
        max_y = max_y.max(point.y);
    }
    let bounds = if contour.points.is_empty() {
        RectI {
            x: 0,
            y: 0,
            width: 0,
            height: 0,
        }
    } else {
        RectI {
            x: min_x,
            y: min_y,
            width: (max_x - min_x + 1) as u32,
            height: (max_y - min_y + 1) as u32,
        }
    };
    ContourMeasurement {
        bounds,
        point_count: contour.points.len(),
    }
}
