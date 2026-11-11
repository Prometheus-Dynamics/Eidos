use crate::{
    ArucoDetection2d, ArucoDetections, ArucoQuad, quad_area, quad_bbox_iou_from_boxes, quad_center,
};
use eidos_geometry::point_quad_i_bounds as quad_bbox;

#[derive(Clone, Copy, Debug)]
pub struct FinalGeometryCleanupConfig {
    pub enabled: bool,
    pub drop_right_edge_partial: bool,
    pub right_edge_margin: i32,
    pub right_edge_center_frac: f32,
    pub right_edge_max_poly_area: f32,
    pub right_edge_max_bbox_area: f32,
    pub right_edge_min_y_frac: f32,
    pub right_edge_max_y_frac: f32,
    pub drop_cross_id_overlap: bool,
    pub cross_id_min_bbox_iou: f32,
    pub cross_id_min_area_ratio: f32,
    pub drop_multi_containers: bool,
    pub container_min_area: f32,
    pub container_max_child_area_ratio: f32,
    pub container_min_children: usize,
    pub container_one_child_sliver_min_area: f32,
    pub container_one_child_sliver_min_aspect: f32,
    pub drop_pathological_slivers: bool,
    pub pathological_sliver_min_aspect: f32,
    pub pathological_sliver_hamming_min_aspect: f32,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct FinalGeometryCleanupMeta {
    area: f32,
    center: (f32, f32),
    bbox: (i32, i32, i32, i32),
    bbox_width: usize,
    bbox_height: usize,
    bbox_area: f32,
    side_aspect: f32,
}

impl FinalGeometryCleanupMeta {
    fn from_detection(detection: ArucoDetection2d) -> Self {
        let bbox = quad_bbox(detection.quad.corners);
        let bbox_width = bbox.2.saturating_sub(bbox.0).max(0) as usize;
        let bbox_height = bbox.3.saturating_sub(bbox.1).max(0) as usize;
        Self {
            area: quad_area(&detection.quad),
            center: quad_center(&detection.quad),
            bbox,
            bbox_width,
            bbox_height,
            bbox_area: bbox.2.saturating_sub(bbox.0) as f32 * bbox.3.saturating_sub(bbox.1) as f32,
            side_aspect: quad_side_aspect(detection.quad),
        }
    }
}

impl Default for FinalGeometryCleanupConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            drop_right_edge_partial: true,
            right_edge_margin: 5,
            right_edge_center_frac: 0.94,
            right_edge_max_poly_area: 9_000.0,
            right_edge_max_bbox_area: 12_000.0,
            right_edge_min_y_frac: 0.25,
            right_edge_max_y_frac: 0.75,
            drop_cross_id_overlap: true,
            cross_id_min_bbox_iou: 0.45,
            cross_id_min_area_ratio: 0.30,
            drop_multi_containers: true,
            container_min_area: 2_500.0,
            container_max_child_area_ratio: 0.65,
            container_min_children: 2,
            container_one_child_sliver_min_area: 6_000.0,
            container_one_child_sliver_min_aspect: 3.0,
            drop_pathological_slivers: true,
            pathological_sliver_min_aspect: 4.0,
            pathological_sliver_hamming_min_aspect: 3.5,
        }
    }
}

impl FinalGeometryCleanupConfig {
    pub fn normalized(self) -> Self {
        Self {
            cross_id_min_area_ratio: self.cross_id_min_area_ratio.clamp(0.0, 1.0),
            container_max_child_area_ratio: self.container_max_child_area_ratio.clamp(0.0, 1.0),
            ..self
        }
    }
}

pub fn cleanup_final_detection_geometry(
    detections: &mut ArucoDetections,
    width: usize,
    height: usize,
    config: &FinalGeometryCleanupConfig,
) -> usize {
    let mut drop = Vec::new();
    cleanup_final_detection_geometry_with_scratch(detections, width, height, config, &mut drop)
}

pub fn cleanup_final_detection_geometry_with_scratch(
    detections: &mut ArucoDetections,
    width: usize,
    height: usize,
    config: &FinalGeometryCleanupConfig,
    drop: &mut Vec<bool>,
) -> usize {
    cleanup_final_detection_geometry_with_metadata_scratch(
        detections,
        width,
        height,
        config,
        drop,
        &mut Vec::new(),
    )
}

pub(crate) fn cleanup_final_detection_geometry_with_metadata_scratch(
    detections: &mut ArucoDetections,
    width: usize,
    height: usize,
    config: &FinalGeometryCleanupConfig,
    drop: &mut Vec<bool>,
    metadata: &mut Vec<FinalGeometryCleanupMeta>,
) -> usize {
    let config = config.normalized();
    if !config.enabled || detections.items.len() <= 1 || width == 0 || height == 0 {
        return 0;
    }

    metadata.clear();
    metadata.extend(
        detections
            .items
            .iter()
            .copied()
            .map(FinalGeometryCleanupMeta::from_detection),
    );
    drop.clear();
    drop.resize(detections.items.len(), false);
    mark_final_right_edge_partials_cached(detections, metadata, width, height, &config, drop);
    mark_final_cross_id_overlap_conflicts_cached(detections, metadata, &config, drop);
    mark_final_multi_detection_containers_cached(detections, metadata, &config, drop);
    mark_final_pathological_slivers_cached(detections, metadata, &config, drop);

    let mut kept_len = 0usize;
    for (read_index, &should_drop) in drop.iter().enumerate().take(detections.items.len()) {
        if should_drop {
            continue;
        }
        if kept_len != read_index {
            detections.items[kept_len] = detections.items[read_index];
        }
        kept_len += 1;
    }
    let removed = detections.items.len().saturating_sub(kept_len);
    detections.items.truncate(kept_len);
    removed
}

fn mark_final_pathological_slivers_cached(
    detections: &ArucoDetections,
    metadata: &[FinalGeometryCleanupMeta],
    config: &FinalGeometryCleanupConfig,
    drop: &mut [bool],
) {
    if !config.drop_pathological_slivers {
        return;
    }
    for (index, detection) in detections.items.iter().copied().enumerate() {
        if drop[index] {
            continue;
        }
        let side_aspect = metadata[index].side_aspect;
        if side_aspect >= config.pathological_sliver_min_aspect
            || (detection.hamming_distance > 0
                && side_aspect >= config.pathological_sliver_hamming_min_aspect)
        {
            drop[index] = true;
        }
    }
}

fn mark_final_right_edge_partials_cached(
    detections: &ArucoDetections,
    metadata: &[FinalGeometryCleanupMeta],
    width: usize,
    height: usize,
    config: &FinalGeometryCleanupConfig,
    drop: &mut [bool],
) {
    if !config.drop_right_edge_partial {
        return;
    }
    let frame_max_x = width.saturating_sub(1) as i32;
    for (index, _detection) in detections.items.iter().enumerate() {
        if drop[index] {
            continue;
        }
        let meta = metadata[index];
        if meta.bbox.2 >= frame_max_x.saturating_sub(config.right_edge_margin)
            && meta.center.0 > width as f32 * config.right_edge_center_frac
            && (meta.bbox.1 as f32) > height as f32 * config.right_edge_min_y_frac
            && (meta.bbox.3 as f32) < height as f32 * config.right_edge_max_y_frac
            && meta.area < config.right_edge_max_poly_area
            && meta.bbox_area < config.right_edge_max_bbox_area
        {
            drop[index] = true;
        }
    }
}

fn mark_final_cross_id_overlap_conflicts_cached(
    detections: &ArucoDetections,
    metadata: &[FinalGeometryCleanupMeta],
    config: &FinalGeometryCleanupConfig,
    drop: &mut [bool],
) {
    if !config.drop_cross_id_overlap {
        return;
    }
    for left_index in 0..detections.items.len() {
        if drop[left_index] {
            continue;
        }
        let left = detections.items[left_index];
        for right_index in (left_index + 1)..detections.items.len() {
            if drop[right_index] {
                continue;
            }
            let right = detections.items[right_index];
            if left.id == right.id {
                continue;
            }
            let left_meta = metadata[left_index];
            let right_meta = metadata[right_index];
            if quad_bbox_iou_from_boxes(left_meta.bbox, right_meta.bbox)
                < config.cross_id_min_bbox_iou
            {
                continue;
            }
            let left_area = left_meta.area.max(1.0);
            let right_area = right_meta.area.max(1.0);
            if left_area.min(right_area) / left_area.max(right_area)
                < config.cross_id_min_area_ratio
            {
                continue;
            }
            let drop_index = cross_id_overlap_drop_index_cached(
                left_index,
                left,
                left_meta.area,
                right_index,
                right,
                right_meta.area,
            );
            drop[drop_index] = true;
        }
    }
}

fn cross_id_overlap_drop_index_cached(
    left_index: usize,
    left: ArucoDetection2d,
    left_area: f32,
    right_index: usize,
    right: ArucoDetection2d,
    right_area: f32,
) -> usize {
    if left.hamming_distance != right.hamming_distance {
        if left.hamming_distance > right.hamming_distance {
            left_index
        } else {
            right_index
        }
    } else if left_area >= right_area {
        left_index
    } else {
        right_index
    }
}

fn mark_final_multi_detection_containers_cached(
    detections: &ArucoDetections,
    metadata: &[FinalGeometryCleanupMeta],
    config: &FinalGeometryCleanupConfig,
    drop: &mut [bool],
) {
    if !config.drop_multi_containers {
        return;
    }
    for candidate_index in 0..detections.items.len() {
        if drop[candidate_index] {
            continue;
        }
        let candidate = detections.items[candidate_index];
        let candidate_meta = metadata[candidate_index];
        let candidate_area = candidate_meta.area.max(1.0);
        if candidate_area < config.container_min_area {
            continue;
        }
        let bbox_aspect = candidate_meta.bbox_width.max(candidate_meta.bbox_height) as f32
            / candidate_meta
                .bbox_width
                .min(candidate_meta.bbox_height)
                .max(1) as f32;
        let contained_children = contained_detection_count_cached(
            metadata,
            candidate_index,
            candidate,
            candidate_area,
            config,
            drop,
        );
        if contained_children >= config.container_min_children
            || (contained_children >= 1
                && candidate_area >= config.container_one_child_sliver_min_area
                && (bbox_aspect >= config.container_one_child_sliver_min_aspect
                    || candidate_meta.side_aspect >= config.container_one_child_sliver_min_aspect))
        {
            drop[candidate_index] = true;
        }
    }
}

fn contained_detection_count_cached(
    metadata: &[FinalGeometryCleanupMeta],
    candidate_index: usize,
    candidate: ArucoDetection2d,
    candidate_area: f32,
    config: &FinalGeometryCleanupConfig,
    drop: &[bool],
) -> usize {
    let mut contained_children = 0usize;
    for (child_index, child_meta) in metadata.iter().copied().enumerate() {
        if candidate_index == child_index || drop.get(child_index).copied().unwrap_or(false) {
            continue;
        }
        if child_meta.area.max(1.0) >= candidate_area * config.container_max_child_area_ratio {
            continue;
        }
        if point_in_quad_f32(child_meta.center, candidate.quad) {
            contained_children += 1;
        }
    }
    contained_children
}

pub fn quad_is_axis_aligned_bbox_like(quad: ArucoQuad) -> bool {
    let (x0, y0, x1, y1) = quad_bbox(quad.corners);
    for point in quad.corners {
        let on_x_edge = (point.x - x0).abs() <= 1 || (point.x - x1).abs() <= 1;
        let on_y_edge = (point.y - y0).abs() <= 1 || (point.y - y1).abs() <= 1;
        if !on_x_edge || !on_y_edge {
            return false;
        }
    }
    true
}

fn quad_side_aspect(quad: ArucoQuad) -> f32 {
    let mut min_side = f32::MAX;
    let mut max_side = 0.0f32;
    for index in 0..4 {
        let a = quad.corners[index];
        let b = quad.corners[(index + 1) & 3];
        let dx = (i64::from(a.x) - i64::from(b.x)) as f32;
        let dy = (i64::from(a.y) - i64::from(b.y)) as f32;
        let side = (dx.mul_add(dx, dy * dy)).sqrt();
        min_side = min_side.min(side);
        max_side = max_side.max(side);
    }
    max_side / min_side.max(1.0)
}

fn point_in_quad_f32(point: (f32, f32), quad: ArucoQuad) -> bool {
    let mut sign = 0.0f32;
    for index in 0..4 {
        let a = quad.corners[index];
        let b = quad.corners[(index + 1) & 3];
        let cross = (i64::from(b.x) - i64::from(a.x)) as f32 * (point.1 - a.y as f32)
            - (i64::from(b.y) - i64::from(a.y)) as f32 * (point.0 - a.x as f32);
        if cross.abs() <= f32::EPSILON {
            continue;
        }
        if sign == 0.0 {
            sign = cross.signum();
        } else if sign * cross < 0.0 {
            return false;
        }
    }
    true
}
