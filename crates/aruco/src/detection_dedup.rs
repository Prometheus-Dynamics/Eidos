use crate::geometry::{quad_area, quad_center};
use crate::{ArucoDetection2d, ArucoDetections, ArucoQuad, ArucoQuads};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_geometry::{
    point_quad_i_center_x4, point_quad_i_min_cyclic_corner_dist2, point_quad_i_near_center_x4,
    point_quad_i_passes_basic_filters, point_quad_i_within_frame_slop, translate_point_quad_i,
};

#[derive(Clone, Copy, Debug)]
pub struct DetectionDedupMeta {
    pub detection: ArucoDetection2d,
    pub center_x: f32,
    pub center_y: f32,
    pub area: f32,
    pub bbox: (i32, i32, i32, i32),
    pub bbox_w: usize,
    pub bbox_h: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct QuadDedupConfig {
    pub center_dist_px: f32,
    pub min_area_ratio: f32,
    pub max_corner_dist_px: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct LatticeExtrapolatedQuadConfig {
    pub width: usize,
    pub height: usize,
    pub min_step_px: f32,
    pub max_step_px: f32,
    pub min_area_ratio: f32,
    pub skip_center_dist_px: f32,
    pub max_quads: usize,
}

impl QuadDedupConfig {
    pub fn normalized(self) -> Self {
        Self {
            center_dist_px: self.center_dist_px.max(0.0),
            min_area_ratio: self.min_area_ratio.clamp(0.0, 1.0),
            max_corner_dist_px: self.max_corner_dist_px.max(0.0),
        }
    }
}

impl LatticeExtrapolatedQuadConfig {
    pub fn normalized(self) -> Self {
        let min_step_px = self.min_step_px.max(0.0);
        Self {
            width: self.width,
            height: self.height,
            min_step_px,
            max_step_px: self.max_step_px.max(min_step_px),
            min_area_ratio: self.min_area_ratio.clamp(0.0, 1.0),
            skip_center_dist_px: self.skip_center_dist_px.max(0.0),
            max_quads: self.max_quads,
        }
    }
}

pub fn dedup_detections_after_decode_cached(
    detections: &mut ArucoDetections,
    dedup_cross_id_overlap: bool,
) {
    let mut metas = Vec::new();
    dedup_detections_after_decode_cached_with_scratch(
        detections,
        dedup_cross_id_overlap,
        &mut metas,
    );
}

pub fn dedup_detections_prefer_first(
    detections: &mut ArucoDetections,
    center_dist_px: f32,
    min_area_ratio: f32,
) {
    let dist2 = center_dist_px.max(0.0).powi(2);
    if detections.items.len() <= 1 || dist2 <= 0.0 {
        return;
    }
    let min_area_ratio = min_area_ratio.clamp(0.0, 1.0);
    let mut kept_len = 0usize;
    'read: for read_index in 0..detections.items.len() {
        let detection = detections.items[read_index];
        let center = quad_center(&detection.quad);
        let area = quad_area(&detection.quad);
        for existing in &detections.items[..kept_len] {
            if existing.id != detection.id {
                continue;
            }
            let existing_center = quad_center(&existing.quad);
            let dx = center.0 - existing_center.0;
            let dy = center.1 - existing_center.1;
            if dx * dx + dy * dy > dist2 {
                continue;
            }
            if min_area_ratio > 0.0 {
                let existing_area = quad_area(&existing.quad);
                let larger = area.max(existing_area);
                if larger > 0.0 && area.min(existing_area) / larger < min_area_ratio {
                    continue;
                }
            }
            continue 'read;
        }
        if kept_len != read_index {
            detections.items[kept_len] = detection;
        }
        kept_len += 1;
    }
    detections.items.truncate(kept_len);
}

pub fn dedup_overlapping_detections_prefer_first_any_id(detections: &mut ArucoDetections) {
    if detections.items.len() <= 1 {
        return;
    }
    let mut kept_len = 0usize;
    'read: for read_index in 0..detections.items.len() {
        let detection = detections.items[read_index];
        for existing_index in 0..kept_len {
            let existing = detections.items[existing_index];
            if detections_likely_share_physical_tag(existing.quad, detection.quad) {
                if detection.hamming_distance < existing.hamming_distance {
                    detections.items[existing_index] = detection;
                }
                continue 'read;
            }
        }
        if kept_len != read_index {
            detections.items[kept_len] = detection;
        }
        kept_len += 1;
    }
    detections.items.truncate(kept_len);
}

pub fn dedup_quads_spatial_local(quads: &mut ArucoQuads, config: QuadDedupConfig) {
    if quads.items.len() <= 1 {
        return;
    }

    let config = config.normalized();
    let center_dist2 = config.center_dist_px * config.center_dist_px;
    let max_corner_dist2 = config.max_corner_dist_px * config.max_corner_dist_px;
    let mut kept_len = 0usize;
    'read: for read_index in 0..quads.items.len() {
        let quad = quads.items[read_index];
        let center = quad_center(&quad);
        let area = quad_area(&quad);
        for existing_index in 0..kept_len {
            let existing = quads.items[existing_index];
            let existing_center = quad_center(&existing);
            let dx = center.0 - existing_center.0;
            let dy = center.1 - existing_center.1;
            if dx * dx + dy * dy > center_dist2 {
                continue;
            }
            let existing_area = quad_area(&existing);
            let larger = area.max(existing_area);
            if larger > 0.0 && area.min(existing_area) / larger < config.min_area_ratio {
                continue;
            }
            if point_quad_i_min_cyclic_corner_dist2(quad.corners, existing.corners)
                > max_corner_dist2
            {
                continue;
            }
            if area > existing_area {
                quads.items[existing_index] = quad;
            }
            continue 'read;
        }
        if kept_len != read_index {
            quads.items[kept_len] = quad;
        }
        kept_len += 1;
    }
    quads.items.truncate(kept_len);
}

pub fn filter_variant_detections_by_support(detections: &mut ArucoDetections, min_support: usize) {
    if min_support <= 1 || detections.items.len() <= 1 {
        return;
    }

    let mut kept_len = 0usize;
    'read: for read_index in 0..detections.items.len() {
        let detection = detections.items[read_index];
        let mut support = 0usize;
        for candidate in &detections.items {
            if variant_detections_support_each_other(
                detection.quad,
                detection.id,
                candidate.quad,
                candidate.id,
            ) {
                support += 1;
                if support >= min_support {
                    if kept_len != read_index {
                        detections.items[kept_len] = detection;
                    }
                    kept_len += 1;
                    continue 'read;
                }
            }
        }
    }
    detections.items.truncate(kept_len);
}

pub fn variant_detections_support_each_other(
    a: ArucoQuad,
    a_id: u32,
    b: ArucoQuad,
    b_id: u32,
) -> bool {
    if a_id != b_id {
        return false;
    }
    let (aw, ah) = quad_bbox_size_from_bbox(quad_bbox(a));
    let (bw, bh) = quad_bbox_size_from_bbox(quad_bbox(b));
    let a_area = aw.saturating_mul(ah) as f32;
    let b_area = bw.saturating_mul(bh) as f32;
    if a_area <= 0.0 || b_area <= 0.0 {
        return false;
    }
    if a_area.min(b_area) / a_area.max(b_area) < 0.50 {
        return false;
    }
    let ac = quad_center(&a);
    let bc = quad_center(&b);
    let dx = ac.0 - bc.0;
    let dy = ac.1 - bc.1;
    let side_scale = ((aw + ah + bw + bh) as f32 * 0.10).clamp(6.0, 24.0);
    dx * dx + dy * dy <= side_scale * side_scale && quad_bbox_iou(a, b) >= 0.25
}

pub fn filter_variant_quads_not_near_detections(
    quads: &ArucoQuads,
    detections: &ArucoDetections,
    center_dist_px: f32,
    dst: &mut ArucoQuads,
) {
    let mut centers_x4 = Vec::new();
    filter_variant_quads_not_near_detections_with_scratch(
        quads,
        detections,
        center_dist_px,
        dst,
        &mut centers_x4,
    );
}

pub fn filter_variant_quads_not_near_detections_with_scratch(
    quads: &ArucoQuads,
    detections: &ArucoDetections,
    center_dist_px: f32,
    dst: &mut ArucoQuads,
    centers_x4: &mut Vec<(i32, i32)>,
) {
    dst.items.clear();
    if center_dist_px <= 0.0 || detections.items.is_empty() {
        dst.items.extend(quads.items.iter().copied());
        return;
    }
    zero_hamming_detection_centers_x4_into(detections, centers_x4);
    if centers_x4.is_empty() {
        dst.items.extend(quads.items.iter().copied());
        return;
    }
    let max_dist_x4 = (center_dist_px * 4.0).round() as i64;
    let max_dist_x4_2 = max_dist_x4.saturating_mul(max_dist_x4);
    dst.items.reserve(quads.items.len());
    for quad in quads.items.iter().copied() {
        if !point_quad_i_near_center_x4(quad.corners, centers_x4, max_dist_x4_2) {
            dst.items.push(quad);
        }
    }
}

pub fn append_lattice_extrapolated_detection_quads(
    detections: &ArucoDetections,
    config: LatticeExtrapolatedQuadConfig,
    dst: &mut ArucoQuads,
) {
    let config = config.normalized();
    if detections.items.len() < 2 || config.max_quads == 0 {
        return;
    }

    let max_len = dst.items.len().saturating_add(config.max_quads);
    let min_step2 = config.min_step_px * config.min_step_px;
    let max_step2 = config.max_step_px * config.max_step_px;
    let skip_center_dist2 = config.skip_center_dist_px * config.skip_center_dist_px;

    for a_index in 0..detections.items.len() {
        let a = detections.items[a_index];
        if a.hamming_distance != 0 {
            continue;
        }
        let ac = quad_center(&a.quad);
        let aa = quad_area(&a.quad).max(1.0);

        for b_index in 0..detections.items.len() {
            if dst.items.len() >= max_len {
                return;
            }
            if a_index == b_index {
                continue;
            }

            let b = detections.items[b_index];
            if b.hamming_distance != 0 {
                continue;
            }
            let bc = quad_center(&b.quad);
            let dx = bc.0 - ac.0;
            let dy = bc.1 - ac.1;
            let step2 = dx * dx + dy * dy;
            if step2 < min_step2 || step2 > max_step2 {
                continue;
            }

            let ba = quad_area(&b.quad).max(1.0);
            if aa.min(ba) / aa.max(ba) < config.min_area_ratio {
                continue;
            }

            let shift_x = dx.round() as i32;
            let shift_y = dy.round() as i32;
            if shift_x == 0 && shift_y == 0 {
                continue;
            }

            let forward = ArucoQuad {
                corners: translate_point_quad_i(b.quad.corners, shift_x, shift_y),
            };
            if !quad_center_near_zero_hamming_detection(forward, detections, skip_center_dist2) {
                push_unique_generated_quad(dst, forward, config.width, config.height, max_len);
            }
            let backward = ArucoQuad {
                corners: translate_point_quad_i(a.quad.corners, -shift_x, -shift_y),
            };
            if !quad_center_near_zero_hamming_detection(backward, detections, skip_center_dist2) {
                push_unique_generated_quad(dst, backward, config.width, config.height, max_len);
            }
        }
    }
}

pub fn dedup_detections_after_decode_cached_with_scratch(
    detections: &mut ArucoDetections,
    dedup_cross_id_overlap: bool,
    metas: &mut Vec<DetectionDedupMeta>,
) {
    if detections.items.len() <= 1 {
        return;
    }
    metas.clear();
    metas.reserve(detections.items.len());
    metas.extend(detections.items.iter().copied().map(detection_dedup_meta));
    dedup_detection_metas_prefer_first(metas, 20.0, 0.40, true);
    if dedup_cross_id_overlap {
        dedup_detection_metas_overlapping_any_id(metas);
    }
    dedup_detection_metas_spatial_local(metas, 4.0, 0.70);
    detections.items.clear();
    detections.items.reserve(metas.len());
    detections
        .items
        .extend(metas.iter().map(|meta| meta.detection));
}

#[inline(always)]
pub fn detection_dedup_meta(detection: ArucoDetection2d) -> DetectionDedupMeta {
    let center = quad_center(&detection.quad);
    let area = quad_area(&detection.quad);
    let bbox = quad_bbox(detection.quad);
    let bbox_w = bbox.2.saturating_sub(bbox.0).max(0) as usize;
    let bbox_h = bbox.3.saturating_sub(bbox.1).max(0) as usize;
    DetectionDedupMeta {
        detection,
        center_x: center.0,
        center_y: center.1,
        area,
        bbox,
        bbox_w,
        bbox_h,
    }
}

pub fn dedup_detection_metas_prefer_first(
    metas: &mut Vec<DetectionDedupMeta>,
    center_dist_px: f32,
    min_area_ratio: f32,
    require_same_id: bool,
) {
    let dist2 = center_dist_px.max(0.0).powi(2);
    if metas.len() <= 1 || dist2 <= 0.0 {
        return;
    }
    let min_area_ratio = min_area_ratio.clamp(0.0, 1.0);
    let mut kept_len = 0usize;
    'read: for read_index in 0..metas.len() {
        let detection = metas[read_index];
        for existing in &metas[..kept_len] {
            if require_same_id && existing.detection.id != detection.detection.id {
                continue;
            }
            let dx = detection.center_x - existing.center_x;
            let dy = detection.center_y - existing.center_y;
            if dx * dx + dy * dy > dist2 {
                continue;
            }
            if min_area_ratio > 0.0 {
                let larger = detection.area.max(existing.area);
                if larger > 0.0 && detection.area.min(existing.area) / larger < min_area_ratio {
                    continue;
                }
            }
            continue 'read;
        }
        if kept_len != read_index {
            metas[kept_len] = detection;
        }
        kept_len += 1;
    }
    metas.truncate(kept_len);
}

pub fn dedup_detection_metas_overlapping_any_id(metas: &mut Vec<DetectionDedupMeta>) {
    if metas.len() <= 1 {
        return;
    }
    let mut kept_len = 0usize;
    'read: for read_index in 0..metas.len() {
        let detection = metas[read_index];
        for existing in metas.iter_mut().take(kept_len) {
            if detection_metas_likely_share_physical_tag(*existing, detection) {
                if detection.detection.hamming_distance < existing.detection.hamming_distance {
                    *existing = detection;
                }
                continue 'read;
            }
        }
        if kept_len != read_index {
            metas[kept_len] = detection;
        }
        kept_len += 1;
    }
    metas.truncate(kept_len);
}

pub fn dedup_detection_metas_spatial_local(
    metas: &mut Vec<DetectionDedupMeta>,
    center_dist_px: f32,
    min_area_ratio: f32,
) {
    if metas.len() <= 1 {
        return;
    }
    metas.sort_by(|a, b| b.area.total_cmp(&a.area));
    dedup_detection_metas_prefer_first(metas, center_dist_px, min_area_ratio, false);
    metas.sort_by_key(|meta| meta.detection.id);
}

#[inline(always)]
pub fn detection_metas_likely_share_physical_tag(
    a: DetectionDedupMeta,
    b: DetectionDedupMeta,
) -> bool {
    let a_area = a.bbox_w.saturating_mul(a.bbox_h) as f32;
    let b_area = b.bbox_w.saturating_mul(b.bbox_h) as f32;
    if a_area <= 0.0 || b_area <= 0.0 {
        return false;
    }
    if a_area.min(b_area) / a_area.max(b_area) < 0.35 {
        return false;
    }

    let dx = a.center_x - b.center_x;
    let dy = a.center_y - b.center_y;
    let side_scale = ((a.bbox_w + a.bbox_h + b.bbox_w + b.bbox_h) as f32 * 0.125).clamp(8.0, 34.0);
    if dx * dx + dy * dy > side_scale * side_scale {
        return false;
    }

    quad_bbox_iou_from_boxes(a.bbox, b.bbox) >= 0.18
}

#[inline(always)]
pub fn detections_likely_share_physical_tag(a: ArucoQuad, b: ArucoQuad) -> bool {
    let a_bbox = quad_bbox(a);
    let b_bbox = quad_bbox(b);
    let a_bbox_w = a_bbox.2.saturating_sub(a_bbox.0).max(0) as usize;
    let a_bbox_h = a_bbox.3.saturating_sub(a_bbox.1).max(0) as usize;
    let b_bbox_w = b_bbox.2.saturating_sub(b_bbox.0).max(0) as usize;
    let b_bbox_h = b_bbox.3.saturating_sub(b_bbox.1).max(0) as usize;
    let a_area = a_bbox_w.saturating_mul(a_bbox_h) as f32;
    let b_area = b_bbox_w.saturating_mul(b_bbox_h) as f32;
    if a_area <= 0.0 || b_area <= 0.0 {
        return false;
    }
    if a_area.min(b_area) / a_area.max(b_area) < 0.35 {
        return false;
    }

    let ac = quad_center(&a);
    let bc = quad_center(&b);
    let dx = ac.0 - bc.0;
    let dy = ac.1 - bc.1;
    let side_scale = ((a_bbox_w + a_bbox_h + b_bbox_w + b_bbox_h) as f32 * 0.125).clamp(8.0, 34.0);
    if dx * dx + dy * dy > side_scale * side_scale {
        return false;
    }

    quad_bbox_iou_from_boxes(a_bbox, b_bbox) >= 0.18
}

#[inline(always)]
pub fn quad_bbox_iou(a: ArucoQuad, b: ArucoQuad) -> f32 {
    quad_bbox_iou_from_boxes(quad_bbox(a), quad_bbox(b))
}

#[inline(always)]
pub fn quad_bbox_iou_from_boxes(a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)) -> f32 {
    let ix0 = a.0.max(b.0);
    let iy0 = a.1.max(b.1);
    let ix1 = a.2.min(b.2);
    let iy1 = a.3.min(b.3);
    if ix1 <= ix0 || iy1 <= iy0 {
        return 0.0;
    }
    let inter = ix1.saturating_sub(ix0) as f32 * iy1.saturating_sub(iy0) as f32;
    let area_a = a.2.saturating_sub(a.0) as f32 * a.3.saturating_sub(a.1) as f32;
    let area_b = b.2.saturating_sub(b.0) as f32 * b.3.saturating_sub(b.1) as f32;
    let union = area_a + area_b - inter;
    if union <= 0.0 { 0.0 } else { inter / union }
}

pub fn dedup_detections_spatial_local(
    detections: &mut ArucoDetections,
    center_dist_px: f32,
    min_area_ratio: f32,
) {
    if detections.items.len() <= 1 {
        return;
    }
    let dist = center_dist_px.max(0.0);
    if dist <= 0.0 {
        return;
    }
    let dist2 = dist * dist;
    let min_area_ratio = min_area_ratio.clamp(0.0, 1.0);
    detections
        .items
        .sort_by(|a, b| quad_area(&b.quad).total_cmp(&quad_area(&a.quad)));

    let mut kept_len = 0usize;
    'read: for read_index in 0..detections.items.len() {
        let detection = detections.items[read_index];
        let center = quad_center(&detection.quad);
        let area = quad_area(&detection.quad);
        for existing_index in 0..kept_len {
            let existing = detections.items[existing_index];
            let existing_center = quad_center(&existing.quad);
            let dx = center.0 - existing_center.0;
            let dy = center.1 - existing_center.1;
            if dx * dx + dy * dy > dist2 {
                continue;
            }
            let existing_area = quad_area(&existing.quad);
            let larger = area.max(existing_area);
            if min_area_ratio > 0.0
                && larger > 0.0
                && area.min(existing_area) / larger < min_area_ratio
            {
                continue;
            }
            continue 'read;
        }
        if kept_len != read_index {
            detections.items[kept_len] = detection;
        }
        kept_len += 1;
    }
    detections.items.truncate(kept_len);
    detections.items.sort_by_key(|detection| detection.id);
}

fn quad_bbox(quad: ArucoQuad) -> (i32, i32, i32, i32) {
    let mut min_x = i32::MAX;
    let mut min_y = i32::MAX;
    let mut max_x = i32::MIN;
    let mut max_y = i32::MIN;
    for point in quad.corners {
        min_x = min_x.min(point.x);
        min_y = min_y.min(point.y);
        max_x = max_x.max(point.x);
        max_y = max_y.max(point.y);
    }
    (min_x, min_y, max_x, max_y)
}

fn quad_bbox_size_from_bbox(bbox: (i32, i32, i32, i32)) -> (usize, usize) {
    (
        bbox.2.saturating_sub(bbox.0).max(0) as usize,
        bbox.3.saturating_sub(bbox.1).max(0) as usize,
    )
}

fn zero_hamming_detection_centers_x4_into(
    detections: &ArucoDetections,
    centers: &mut Vec<(i32, i32)>,
) {
    centers.clear();
    centers.reserve(detections.items.len());
    for detection in &detections.items {
        if detection.hamming_distance == 0 {
            centers.push(point_quad_i_center_x4(detection.quad.corners));
        }
    }
}

fn quad_center_near_zero_hamming_detection(
    quad: ArucoQuad,
    detections: &ArucoDetections,
    max_dist2: f32,
) -> bool {
    if max_dist2 <= 0.0 {
        return false;
    }

    let center = quad_center(&quad);
    for detection in &detections.items {
        if detection.hamming_distance > 0 {
            continue;
        }
        let detection_center = quad_center(&detection.quad);
        let dx = center.0 - detection_center.0;
        let dy = center.1 - detection_center.1;
        if dx * dx + dy * dy <= max_dist2 {
            return true;
        }
    }
    false
}

fn push_unique_generated_quad(
    dst: &mut ArucoQuads,
    quad: ArucoQuad,
    width: usize,
    height: usize,
    max_variants: usize,
) {
    if dst.items.len() >= max_variants
        || !point_quad_i_passes_basic_filters(quad.corners)
        || !point_quad_i_within_frame_slop(quad.corners, width, height, 8)
        || dst
            .items
            .iter()
            .any(|existing| existing.corners == quad.corners)
    {
        return;
    }
    dst.items.push(quad);
}
