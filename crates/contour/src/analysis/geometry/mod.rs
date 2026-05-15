use super::baseline::*;
use super::*;

#[derive(Default)]
pub struct ConvexHullScratch {
    sorted: Vec<PointI>,
    upper: Vec<PointI>,
}

pub fn analyze_contour(contour: &Contour) -> ContourAnalysis {
    let measurement = measure_contour(contour);
    let area = polygon_area(&contour.points);
    let perimeter = polygon_perimeter(&contour.points, true);
    ContourAnalysis {
        bounds: measurement.bounds,
        point_count: measurement.point_count,
        area,
        perimeter,
        shape: classify_polygon_len(contour.points.len()),
    }
}

pub fn polygon_area(points: &[PointI]) -> f32 {
    if points.len() < 3 {
        return 0.0;
    }
    let mut sum = 0i64;
    for i in 0..points.len() {
        let a = points[i];
        let b = points[(i + 1) % points.len()];
        sum += a.x as i64 * b.y as i64 - b.x as i64 * a.y as i64;
    }
    sum.unsigned_abs() as f32 * 0.5
}

pub fn polygon_perimeter(points: &[PointI], closed: bool) -> f32 {
    if points.len() < 2 {
        return 0.0;
    }
    let last = if closed {
        points.len()
    } else {
        points.len() - 1
    };
    let mut sum = 0.0;
    for i in 0..last {
        let a = points[i];
        let b = points[(i + 1) % points.len()];
        sum += distance(a, b);
    }
    sum
}

pub fn classify_polygon_len(len: usize) -> PolygonShape {
    match len {
        0 => PolygonShape::Empty,
        3 => PolygonShape::Triangle,
        4 => PolygonShape::Quadrilateral,
        5 => PolygonShape::Pentagon,
        6 => PolygonShape::Hexagon,
        _ => PolygonShape::Polygon,
    }
}

pub fn convex_hull(contour: &Contour) -> ConvexHull {
    let mut scratch = ConvexHullScratch::default();
    let mut points = Vec::with_capacity(contour.points.len());
    convex_hull_into(contour, &mut scratch, &mut points);
    ConvexHull { points }
}

pub fn convex_hull_into(
    contour: &Contour,
    scratch: &mut ConvexHullScratch,
    output: &mut Vec<PointI>,
) {
    output.clear();
    scratch.sorted.clear();
    scratch.sorted.reserve(
        contour
            .points
            .len()
            .saturating_sub(scratch.sorted.capacity()),
    );
    scratch.sorted.extend_from_slice(&contour.points);
    scratch.sorted.sort_by_key(|point| (point.x, point.y));
    scratch.sorted.dedup();
    if scratch.sorted.len() <= 1 {
        output.extend_from_slice(&scratch.sorted);
        return;
    }

    if output.capacity() < scratch.sorted.len() {
        output.reserve(scratch.sorted.len());
    }
    for point in &scratch.sorted {
        while output.len() >= 2
            && cross(output[output.len() - 2], output[output.len() - 1], *point) <= 0
        {
            output.pop();
        }
        output.push(*point);
    }

    scratch.upper.clear();
    scratch.upper.reserve(
        scratch
            .sorted
            .len()
            .saturating_sub(scratch.upper.capacity()),
    );
    for point in scratch.sorted.iter().rev() {
        while scratch.upper.len() >= 2
            && cross(
                scratch.upper[scratch.upper.len() - 2],
                scratch.upper[scratch.upper.len() - 1],
                *point,
            ) <= 0
        {
            scratch.upper.pop();
        }
        scratch.upper.push(*point);
    }

    output.pop();
    scratch.upper.pop();
    output.extend_from_slice(&scratch.upper);
}

pub fn is_convex(contour: &Contour) -> bool {
    if contour.points.len() < 4 {
        return contour.points.len() >= 3;
    }
    let mut sign = 0i8;
    for i in 0..contour.points.len() {
        let value = cross(
            contour.points[i],
            contour.points[(i + 1) % contour.points.len()],
            contour.points[(i + 2) % contour.points.len()],
        );
        if value == 0 {
            continue;
        }
        let current = if value > 0 { 1 } else { -1 };
        if sign == 0 {
            sign = current;
        } else if sign != current {
            return false;
        }
    }
    sign != 0
}

pub fn convexity_defects(contour: &Contour) -> ConvexityDefects {
    let mut scratch = ConvexHullScratch::default();
    let mut hull_points = Vec::with_capacity(contour.points.len());
    let mut defects = ConvexityDefects::default();
    convexity_defects_into(contour, &mut scratch, &mut hull_points, &mut defects);
    defects
}

pub fn convexity_defects_into(
    contour: &Contour,
    scratch: &mut ConvexHullScratch,
    hull_points: &mut Vec<PointI>,
    defects: &mut ConvexityDefects,
) {
    convex_hull_into(contour, scratch, hull_points);
    defects.items.clear();
    if hull_points.len() < 3 || contour.points.len() <= hull_points.len() {
        return;
    }
    if defects.items.capacity() < hull_points.len() {
        defects.items.reserve(hull_points.len());
    }
    for i in 0..hull_points.len() {
        let start = hull_points[i];
        let end = hull_points[(i + 1) % hull_points.len()];
        let mut farthest = start;
        let mut depth = 0.0f32;
        for point in &contour.points {
            if hull_points.contains(point) {
                continue;
            }
            let distance = perpendicular_distance(*point, start, end);
            if distance > depth {
                depth = distance;
                farthest = *point;
            }
        }
        if depth > f32::EPSILON {
            defects.items.push(ConvexityDefect {
                start,
                end,
                farthest,
                depth,
            });
        }
    }
}

pub fn min_area_rect(contour: &Contour) -> Option<RotatedRect> {
    let hull = convex_hull(contour);
    if hull.points.is_empty() {
        return None;
    }
    if hull.points.len() == 1 {
        let point = hull.points[0];
        return Some(RotatedRect::new(
            PointF {
                x: point.x as f32,
                y: point.y as f32,
            },
            SizeF {
                width: 0.0,
                height: 0.0,
            },
            0.0,
        ));
    }
    let mut best: Option<(f32, RotatedRect)> = None;
    for i in 0..hull.points.len() {
        let a = hull.points[i];
        let b = hull.points[(i + 1) % hull.points.len()];
        let angle = ((b.y - a.y) as f32).atan2((b.x - a.x) as f32);
        let cos = angle.cos();
        let sin = angle.sin();
        let mut min_x = f32::INFINITY;
        let mut min_y = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut max_y = f32::NEG_INFINITY;
        for point in &hull.points {
            let x = point.x as f32 * cos + point.y as f32 * sin;
            let y = -(point.x as f32) * sin + point.y as f32 * cos;
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x);
            max_y = max_y.max(y);
        }
        let width = max_x - min_x;
        let height = max_y - min_y;
        let area = width * height;
        let center_rot = PointF {
            x: (min_x + max_x) * 0.5,
            y: (min_y + max_y) * 0.5,
        };
        let center = PointF {
            x: center_rot.x * cos - center_rot.y * sin,
            y: center_rot.x * sin + center_rot.y * cos,
        };
        let rect = RotatedRect::new(center, SizeF { width, height }, angle.to_degrees());
        if best.is_none_or(|(best_area, _)| area < best_area) {
            best = Some((area, rect));
        }
    }
    best.map(|(_, rect)| rect)
}

pub fn enclosing_circle(contour: &Contour) -> Option<EnclosingCircle> {
    let first = *contour.points.first()?;
    let mut center = PointF {
        x: first.x as f32,
        y: first.y as f32,
    };
    let mut radius = 0.0f32;
    for point in &contour.points {
        let p = PointF {
            x: point.x as f32,
            y: point.y as f32,
        };
        let distance = center.distance(p);
        if distance > radius {
            let new_radius = (radius + distance) * 0.5;
            let shift = if distance <= f32::EPSILON {
                0.0
            } else {
                (new_radius - radius) / distance
            };
            center.x += (p.x - center.x) * shift;
            center.y += (p.y - center.y) * shift;
            radius = new_radius;
        }
    }
    Some(EnclosingCircle { center, radius })
}

pub fn quad_candidate(contour: &Contour) -> Option<QuadCandidate> {
    let hull = convex_hull(contour);
    quad_candidate_from_hull_points(&hull.points)
}

fn quad_candidate_from_hull_points(points: &[PointI]) -> Option<QuadCandidate> {
    if points.len() != 4 {
        return None;
    }
    let area = polygon_area(points);
    if area <= f32::EPSILON {
        return None;
    }
    let perimeter = polygon_perimeter(points, true);
    let quad = Quad::from_points_i([points[0], points[1], points[2], points[3]]);
    let bounds = quad.bounds();
    let extent = if bounds.width <= 0.0 || bounds.height <= 0.0 {
        0.0
    } else {
        area / (bounds.width * bounds.height)
    };
    Some(QuadCandidate {
        quad,
        area,
        perimeter,
        score: extent.clamp(0.0, 1.0),
    })
}

pub fn contour_spatial_moments(contour: &Contour) -> SpatialMoments {
    let mut moments = SpatialMoments::default();
    for point in &contour.points {
        let x = point.x as f64;
        let y = point.y as f64;
        moments.m00 += 1.0;
        moments.m10 += x;
        moments.m01 += y;
        moments.m20 += x * x;
        moments.m11 += x * y;
        moments.m02 += y * y;
        moments.m30 += x * x * x;
        moments.m21 += x * x * y;
        moments.m12 += x * y * y;
        moments.m03 += y * y * y;
    }
    moments
}

pub fn contour_hu_moments(contour: &Contour) -> HuMoments {
    let m = contour_spatial_moments(contour);
    if m.m00 <= f64::EPSILON {
        return HuMoments::default();
    }
    let cx = m.m10 / m.m00;
    let cy = m.m01 / m.m00;
    let mut mu20 = 0.0;
    let mut mu11 = 0.0;
    let mut mu02 = 0.0;
    let mut mu30 = 0.0;
    let mut mu21 = 0.0;
    let mut mu12 = 0.0;
    let mut mu03 = 0.0;
    for point in &contour.points {
        let x = point.x as f64 - cx;
        let y = point.y as f64 - cy;
        mu20 += x * x;
        mu11 += x * y;
        mu02 += y * y;
        mu30 += x * x * x;
        mu21 += x * x * y;
        mu12 += x * y * y;
        mu03 += y * y * y;
    }
    let n20 = normalized_central(mu20, m.m00, 2);
    let n11 = normalized_central(mu11, m.m00, 2);
    let n02 = normalized_central(mu02, m.m00, 2);
    let n30 = normalized_central(mu30, m.m00, 3);
    let n21 = normalized_central(mu21, m.m00, 3);
    let n12 = normalized_central(mu12, m.m00, 3);
    let n03 = normalized_central(mu03, m.m00, 3);
    HuMoments {
        values: [
            n20 + n02,
            (n20 - n02).powi(2) + 4.0 * n11.powi(2),
            (n30 - 3.0 * n12).powi(2) + (3.0 * n21 - n03).powi(2),
            (n30 + n12).powi(2) + (n21 + n03).powi(2),
            (n30 - 3.0 * n12) * (n30 + n12) * ((n30 + n12).powi(2) - 3.0 * (n21 + n03).powi(2))
                + (3.0 * n21 - n03)
                    * (n21 + n03)
                    * (3.0 * (n30 + n12).powi(2) - (n21 + n03).powi(2)),
            (n20 - n02) * ((n30 + n12).powi(2) - (n21 + n03).powi(2))
                + 4.0 * n11 * (n30 + n12) * (n21 + n03),
            (3.0 * n21 - n03) * (n30 + n12) * ((n30 + n12).powi(2) - 3.0 * (n21 + n03).powi(2))
                - (n30 - 3.0 * n12)
                    * (n21 + n03)
                    * (3.0 * (n30 + n12).powi(2) - (n21 + n03).powi(2)),
        ],
    }
}

pub fn extract_quad_candidate(contour: &Contour, config: QuadExtractionConfig) -> QuadExtraction {
    let hull = convex_hull(contour);
    if hull.points.len() != 4 {
        return QuadExtraction {
            candidate: None,
            rejection: Some(QuadRejectionReason::NotFourHullPoints),
        };
    }
    let Some(candidate) = quad_candidate_from_hull_points(&hull.points) else {
        return QuadExtraction {
            candidate: None,
            rejection: Some(QuadRejectionReason::DegenerateArea),
        };
    };
    if candidate.area < config.min_area {
        return QuadExtraction {
            candidate: None,
            rejection: Some(QuadRejectionReason::BelowMinimumArea),
        };
    }
    if candidate.score < config.min_score {
        return QuadExtraction {
            candidate: None,
            rejection: Some(QuadRejectionReason::BelowMinimumScore),
        };
    }
    QuadExtraction {
        candidate: Some(candidate),
        rejection: None,
    }
}

pub fn rotated_rects_intersect(a: RotatedRect, b: RotatedRect) -> bool {
    let a_corners = a.corners();
    let b_corners = b.corners();
    !has_separating_axis(&a_corners, &b_corners) && !has_separating_axis(&b_corners, &a_corners)
}
