use crate::{ArucoDetection2d, ArucoQuad, DetectionSelectMode};
use eidos_geometry::PointI;

pub(crate) fn scale_quad_in_place(quad: &mut ArucoQuad, scale: f32) {
    for point in &mut quad.corners {
        point.x = (point.x as f32 * scale).round() as i32;
        point.y = (point.y as f32 * scale).round() as i32;
    }
}

pub(crate) fn offset_quad_in_place(quad: &mut ArucoQuad, offset: PointI) {
    for point in &mut quad.corners {
        point.x = point.x.saturating_add(offset.x);
        point.y = point.y.saturating_add(offset.y);
    }
}

pub(crate) fn quad_area(quad: &ArucoQuad) -> f32 {
    let mut area = 0i64;
    for i in 0..4 {
        let a = quad.corners[i];
        let b = quad.corners[(i + 1) & 3];
        area += a.x as i64 * b.y as i64 - b.x as i64 * a.y as i64;
    }
    area.unsigned_abs() as f32 * 0.5
}

pub(crate) fn quad_center(quad: &ArucoQuad) -> (f32, f32) {
    let mut x = 0.0;
    let mut y = 0.0;
    for point in quad.corners {
        x += point.x as f32;
        y += point.y as f32;
    }
    (x * 0.25, y * 0.25)
}

pub(crate) fn quad_min_avg_corner_dist2(a: &ArucoQuad, b: &ArucoQuad) -> f32 {
    let mut best = f32::INFINITY;
    for shift in 0..4usize {
        let mut sum = 0.0;
        for i in 0..4 {
            let j = (i + shift) & 3;
            sum += point_dist2(a.corners[i], b.corners[j]);
        }
        best = best.min(sum * 0.25);

        let mut sum_rev = 0.0;
        for i in 0..4 {
            let j = (shift + 4 - i) & 3;
            sum_rev += point_dist2(a.corners[i], b.corners[j]);
        }
        best = best.min(sum_rev * 0.25);
    }
    best
}

fn point_dist2(a: PointI, b: PointI) -> f32 {
    let dx = (a.x - b.x) as f32;
    let dy = (a.y - b.y) as f32;
    dx * dx + dy * dy
}

pub(crate) fn detection_area(detection: &ArucoDetection2d) -> f32 {
    quad_area(&detection.quad)
}

pub(crate) fn detection_center(detection: &ArucoDetection2d) -> (f32, f32) {
    quad_center(&detection.quad)
}

pub(crate) fn compare_detection_select(
    a: &ArucoDetection2d,
    b: &ArucoDetection2d,
    mode: DetectionSelectMode,
) -> std::cmp::Ordering {
    let (ax, ay) = detection_center(a);
    let (bx, by) = detection_center(b);
    match mode {
        DetectionSelectMode::LeftMost => bx.total_cmp(&ax),
        DetectionSelectMode::RightMost => ax.total_cmp(&bx),
        DetectionSelectMode::TopMost => by.total_cmp(&ay),
        DetectionSelectMode::BottomMost => ay.total_cmp(&by),
        DetectionSelectMode::Largest => detection_area(a).total_cmp(&detection_area(b)),
        DetectionSelectMode::Smallest => detection_area(b).total_cmp(&detection_area(a)),
    }
    .then_with(|| b.id.cmp(&a.id))
}

pub(crate) fn suppress_nested_detections(
    detections: &mut Vec<ArucoDetection2d>,
    nested_area_ratio_max: f32,
) {
    if detections.len() < 2 {
        return;
    }
    let ratio_max = nested_area_ratio_max.clamp(0.1, 1.0);
    let areas: Vec<f32> = detections.iter().map(detection_area).collect();
    let centers: Vec<(f32, f32)> = detections.iter().map(detection_center).collect();
    let mut keep = vec![true; detections.len()];
    for i in 0..detections.len() {
        if !keep[i] {
            continue;
        }
        let area_i = areas[i];
        let (cx, cy) = centers[i];
        for j in 0..detections.len() {
            if i == j || !keep[j] {
                continue;
            }
            let area_j = areas[j];
            if area_j <= area_i || area_i > area_j * ratio_max {
                continue;
            }
            if point_in_quad(cx, cy, &detections[j].quad) {
                keep[i] = false;
                break;
            }
        }
    }
    let mut idx = 0usize;
    detections.retain(|_| {
        let retain = keep[idx];
        idx += 1;
        retain
    });
}

fn point_in_quad(px: f32, py: f32, quad: &ArucoQuad) -> bool {
    let mut sign = 0i8;
    for i in 0..4 {
        let a = quad.corners[i];
        let b = quad.corners[(i + 1) & 3];
        let cross = (b.x - a.x) as f32 * (py - a.y as f32) - (b.y - a.y) as f32 * (px - a.x as f32);
        if cross.abs() <= f32::EPSILON {
            continue;
        }
        let current = if cross > 0.0 { 1 } else { -1 };
        if sign == 0 {
            sign = current;
        } else if sign != current {
            return false;
        }
    }
    true
}
