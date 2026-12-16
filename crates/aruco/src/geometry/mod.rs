use crate::{ArucoDetection2d, ArucoQuad, DetectionSelectMode};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_geometry::PointI;

pub(crate) fn scale_quad_in_place(quad: &mut ArucoQuad, scale: f32) {
    eidos_geometry::scale_point_quad_i_in_place(&mut quad.corners, scale);
}

pub(crate) fn offset_quad_in_place(quad: &mut ArucoQuad, offset: PointI) {
    eidos_geometry::offset_point_quad_i_in_place(&mut quad.corners, offset);
}

pub fn quad_area(quad: &ArucoQuad) -> f32 {
    eidos_geometry::point_quad_i_area(quad.corners)
}

pub fn quad_center(quad: &ArucoQuad) -> (f32, f32) {
    let center = eidos_geometry::point_quad_i_center(quad.corners);
    (center.x, center.y)
}

pub(crate) fn quad_min_avg_corner_dist2(a: &ArucoQuad, b: &ArucoQuad) -> f32 {
    eidos_geometry::point_quad_i_min_cyclic_corner_dist2(a.corners, b.corners)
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
) -> core::cmp::Ordering {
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
    let mut keep = vec![true; detections.len()];
    for i in 0..detections.len() {
        if !keep[i] {
            continue;
        }
        let area_i = detection_area(&detections[i]);
        let (cx, cy) = detection_center(&detections[i]);
        for j in 0..detections.len() {
            if i == j || !keep[j] {
                continue;
            }
            let area_j = detection_area(&detections[j]);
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
    eidos_geometry::point_quad_i_contains_f32(quad.corners, eidos_geometry::PointF { x: px, y: py })
}
