use crate::predecode_variants::LiveBaseExtraPregateConfig;
use crate::runtime_env::{outer_border_gate_interior_margin, quad_dedup_config};
use crate::{
    ArucoDetection2d, ArucoDetections, ArucoQuad, ArucoQuads, DecodeQuadsArgs, DecodeQuadsReport,
    DetectionDedupMeta, DetectionGridEvidenceScore, DictionaryLookupTable,
    FastFalsePositiveGateConfig, QuadDetectionDecoder, dedup_quads_spatial_local,
    detection_dedup_meta, detection_grid_evidence_gate_passes, detection_grid_evidence_prefer,
    detection_grid_evidence_score, detection_grid_evidence_weak_rejects,
    detection_metas_likely_share_physical_tag, detection_outer_border_contrast_passes,
    detections_likely_share_physical_tag, fast_false_positive_gate_rejects_detection,
    filter_variant_detections_by_support, near_frame_partial_rejects_detection,
    predecode_quad_grid_pregate_passes, quad_area, quad_bbox_iou, quad_center,
    quad_is_axis_aligned_bbox_like, variant_grid_evidence_passes,
};
use eidos_core::FrameLease;
use eidos_frame::{LumaPolicy, luma_source};
use eidos_geometry::{
    HalfOpenBoxU as RoiBox, point_quad_i_frame_border_margin, point_quad_i_key_packed,
};

pub(crate) fn sample_aruco_quad_point(quad: ArucoQuad, u: f32, v: f32) -> (f32, f32) {
    let p0 = quad.corners[0];
    let p1 = quad.corners[1];
    let p2 = quad.corners[2];
    let p3 = quad.corners[3];
    let x = (1.0 - u) * (1.0 - v) * p0.x as f32
        + u * (1.0 - v) * p1.x as f32
        + u * v * p2.x as f32
        + (1.0 - u) * v * p3.x as f32;
    let y = (1.0 - u) * (1.0 - v) * p0.y as f32
        + u * (1.0 - v) * p1.y as f32
        + u * v * p2.y as f32
        + (1.0 - u) * v * p3.y as f32;
    (x, y)
}

pub(crate) fn sample_gray_mean3x3(
    gray: &[u8],
    width: usize,
    height: usize,
    x: f32,
    y: f32,
) -> Option<u8> {
    let cx = x.round() as i32;
    let cy = y.round() as i32;
    let mut sum = 0u32;
    let mut count = 0u32;
    for dy in -1..=1 {
        for dx in -1..=1 {
            let x = cx + dx;
            let y = cy + dy;
            if x < 0 || y < 0 || x >= width as i32 || y >= height as i32 {
                return None;
            }
            sum = sum.saturating_add(u32::from(gray[y as usize * width + x as usize]));
            count = count.saturating_add(1);
        }
    }
    (count > 0).then_some((sum / count) as u8)
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct DecodeUnionReport {
    pub(crate) primary: DecodeQuadsReport,
    pub(crate) extra: DecodeQuadsReport,
    pub(crate) extra_pregate_rejected_count: usize,
    pub(crate) primary_elapsed: std::time::Duration,
    pub(crate) extra_select_elapsed: std::time::Duration,
    pub(crate) extra_elapsed: std::time::Duration,
    pub(crate) extra_publish_elapsed: std::time::Duration,
}

pub(crate) fn decode_quads_into_union(
    decoder: &mut QuadDetectionDecoder,
    extra_decoder: Option<&mut QuadDetectionDecoder>,
    extra_detections: &mut ArucoDetections,
    extra_quads: &mut ArucoQuads,
    primary_quad_keys: &mut Vec<u128>,
    base_extra_pregate: &LiveBaseExtraPregateConfig,
    frame: &FrameLease,
    quads: &ArucoQuads,
    dictionary_key_bits16: &[u64; 1024],
    dictionary_min_hamming16: &[u8; 65536],
    detections: &mut ArucoDetections,
) -> Result<DecodeUnionReport, Box<dyn std::error::Error>> {
    let mut report = DecodeUnionReport::default();
    let primary_start = std::time::Instant::now();
    decoder.apply_into(DecodeQuadsArgs { frame, quads }, detections)?;
    report.primary_elapsed = primary_start.elapsed();
    report.primary = decoder.last_report();
    if let Some(extra_decoder) = extra_decoder {
        let extra_select_start = std::time::Instant::now();
        let pregate_rows = if base_extra_pregate.enabled {
            let source = luma_source(frame, LumaPolicy::PreferNative)?;
            Some(source.rows()?)
        } else {
            None
        };
        let pregate_data = pregate_rows
            .as_ref()
            .and_then(|rows| rows.contiguous_data())
            .filter(|data| {
                pregate_rows
                    .as_ref()
                    .is_some_and(|rows| data.len() >= rows.width().saturating_mul(rows.len()))
            });

        primary_quad_keys.clear();
        primary_quad_keys.extend(
            detections
                .items
                .iter()
                .map(|detection| point_quad_i_key_packed(detection.quad.corners)),
        );
        primary_quad_keys.sort_unstable();

        extra_quads.items.clear();
        extra_quads.items.reserve(quads.items.len());
        for quad in quads.items.iter().copied() {
            let key = point_quad_i_key_packed(quad.corners);
            if primary_quad_keys.binary_search(&key).is_err() {
                let pregate_rejects =
                    if let (Some(rows), Some(data)) = (pregate_rows.as_ref(), pregate_data) {
                        !predecode_quad_grid_pregate_passes(
                            data,
                            rows.width(),
                            rows.len(),
                            quad,
                            base_extra_pregate.min_delta,
                            base_extra_pregate.min_range,
                            base_extra_pregate.point_exact,
                            base_extra_pregate.point_max_hamming,
                            dictionary_key_bits16,
                            dictionary_min_hamming16,
                        )
                    } else {
                        false
                    };
                if pregate_rejects {
                    report.extra_pregate_rejected_count =
                        report.extra_pregate_rejected_count.saturating_add(1);
                    continue;
                }
                extra_quads.items.push(quad);
            }
        }
        if extra_quads.items.is_empty() {
            report.extra_select_elapsed = extra_select_start.elapsed();
            extra_detections.items.clear();
            return Ok(report);
        }
        report.extra_select_elapsed = extra_select_start.elapsed();

        let extra_start = std::time::Instant::now();
        extra_decoder.apply_into(
            DecodeQuadsArgs {
                frame,
                quads: extra_quads,
            },
            extra_detections,
        )?;
        report.extra_elapsed = extra_start.elapsed();
        report.extra = extra_decoder.last_report();
        let extra_publish_start = std::time::Instant::now();
        filter_corrected_detections_touching_frame(extra_detections, frame);
        detections
            .items
            .extend(extra_detections.items.iter().copied());
        report.extra_publish_elapsed = extra_publish_start.elapsed();
    }
    Ok(report)
}

pub(crate) fn decode_quads_primary_into_union(
    decoder: &mut QuadDetectionDecoder,
    extra_decoder: Option<&mut QuadDetectionDecoder>,
    extra_quads: &mut ArucoQuads,
    primary_quad_keys: &mut Vec<u128>,
    extra_decode_detections: &mut ArucoDetections,
    frame: &FrameLease,
    quads: &ArucoQuads,
    scratch_detections: &mut ArucoDetections,
    detections: &mut ArucoDetections,
    min_support: usize,
    lookup: &DictionaryLookupTable,
    grid_gate_min_total: usize,
    grid_gate_min_border: usize,
    outer_border_min_delta: i16,
) -> Result<DecodeUnionReport, Box<dyn std::error::Error>> {
    if quads.items.is_empty() {
        return Ok(DecodeUnionReport::default());
    }
    let mut report = DecodeUnionReport::default();
    decoder.apply_into(DecodeQuadsArgs { frame, quads }, scratch_detections)?;
    report.primary = decoder.last_report();
    if let Some(extra_decoder) = extra_decoder {
        primary_quad_keys.clear();
        primary_quad_keys.extend(
            scratch_detections
                .items
                .iter()
                .map(|detection| point_quad_i_key_packed(detection.quad.corners)),
        );
        primary_quad_keys.sort_unstable();

        extra_quads.items.clear();
        extra_quads.items.reserve(quads.items.len());
        for quad in quads.items.iter().copied() {
            let key = point_quad_i_key_packed(quad.corners);
            if primary_quad_keys.binary_search(&key).is_err() {
                extra_quads.items.push(quad);
            }
        }

        if !extra_quads.items.is_empty() {
            extra_decoder.apply_into(
                DecodeQuadsArgs {
                    frame,
                    quads: extra_quads,
                },
                extra_decode_detections,
            )?;
            report.extra = extra_decoder.last_report();
            scratch_detections
                .items
                .extend(extra_decode_detections.items.iter().copied());
        } else {
            extra_decode_detections.items.clear();
        }
    }
    filter_variant_detections_by_support(scratch_detections, min_support);
    if grid_gate_min_total > 0 || grid_gate_min_border > 0 {
        filter_variant_detections_by_grid_evidence(
            frame,
            scratch_detections,
            lookup,
            grid_gate_min_total,
            grid_gate_min_border,
        )?;
    }
    if outer_border_min_delta > 0 {
        filter_detections_by_outer_border_gate(
            frame,
            scratch_detections,
            outer_border_min_delta,
            outer_border_gate_interior_margin(),
        )?;
    }
    filter_corrected_detections_touching_frame(scratch_detections, frame);
    detections
        .items
        .extend(scratch_detections.items.iter().copied());
    Ok(report)
}

pub(crate) fn filter_corrected_detections_touching_frame(
    detections: &mut ArucoDetections,
    frame: &FrameLease,
) {
    if !detections
        .items
        .iter()
        .any(|detection| detection.hamming_distance > 0)
    {
        return;
    }
    let descriptor = frame.descriptor();
    let width = descriptor.width as usize;
    let height = descriptor.height as usize;
    detections.items.retain(|detection| {
        detection.hamming_distance == 0
            || point_quad_i_frame_border_margin(detection.quad.corners, width, height) > 0
    });
}

pub(crate) fn filter_variant_detections_by_grid_evidence(
    frame: &FrameLease,
    detections: &mut ArucoDetections,
    lookup: &DictionaryLookupTable,
    min_total: usize,
    min_border: usize,
) -> Result<(), Box<dyn std::error::Error>> {
    if detections.items.is_empty() {
        return Ok(());
    }
    let source = luma_source(frame, LumaPolicy::PreferNative)?;
    let rows = source.rows()?;
    let Some(data) = rows.contiguous_data() else {
        return Ok(());
    };
    let width = rows.width();
    let height = rows.len();
    if width == 0 || height == 0 || data.len() < width.saturating_mul(height) {
        return Ok(());
    }

    detections.items.retain(|detection| {
        variant_grid_evidence_passes(
            data,
            width,
            height,
            detection.quad,
            detection.id,
            detection.rotation,
            lookup,
            min_total,
            min_border,
        )
    });
    Ok(())
}

pub(crate) fn dedup_cross_id_overlaps_by_grid_evidence(
    frame: &FrameLease,
    detections: &mut ArucoDetections,
    lookup: &DictionaryLookupTable,
    scores: &mut Vec<DetectionGridEvidenceScore>,
    kept_scores: &mut Vec<DetectionGridEvidenceScore>,
    metas: &mut Vec<DetectionDedupMeta>,
) -> Result<(), Box<dyn std::error::Error>> {
    if detections.items.len() <= 1 {
        return Ok(());
    }

    metas.clear();
    metas.reserve(detections.items.len());
    metas.extend(detections.items.iter().copied().map(detection_dedup_meta));

    let mut cross_id_overlap_indices = Vec::new();
    let mut cross_id_overlap_flags = vec![false; detections.items.len()];
    for left_index in 0..detections.items.len() {
        let left = metas[left_index];
        for (right_offset, right) in metas[(left_index + 1)..].iter().copied().enumerate() {
            let right_index = left_index + 1 + right_offset;
            if left.detection.id != right.detection.id
                && detection_metas_likely_share_physical_tag(left, right)
            {
                if !cross_id_overlap_flags[left_index] {
                    cross_id_overlap_flags[left_index] = true;
                    cross_id_overlap_indices.push(left_index);
                }
                if !cross_id_overlap_flags[right_index] {
                    cross_id_overlap_flags[right_index] = true;
                    cross_id_overlap_indices.push(right_index);
                }
            }
        }
    }
    if cross_id_overlap_indices.is_empty() {
        return Ok(());
    }

    let source = luma_source(frame, LumaPolicy::PreferNative)?;
    let rows = source.rows()?;
    let Some(data) = rows.contiguous_data() else {
        return Ok(());
    };
    let width = rows.width();
    let height = rows.len();
    if width == 0 || height == 0 || data.len() < width.saturating_mul(height) {
        return Ok(());
    }

    scores.clear();
    scores.reserve(detections.items.len());
    scores.resize(
        detections.items.len(),
        DetectionGridEvidenceScore::default(),
    );
    for index in cross_id_overlap_indices {
        let detection = detections.items[index];
        scores[index] = detection_grid_evidence_score(
            data,
            width,
            height,
            detection.quad,
            detection.id,
            detection.rotation,
            lookup,
        );
    }

    kept_scores.clear();
    kept_scores.reserve(detections.items.len());
    let mut kept_len = 0usize;
    'read: for read_index in 0..detections.items.len() {
        let detection = detections.items[read_index];
        let detection_meta = metas[read_index];
        let score = scores[read_index];
        for kept_index in 0..kept_len {
            let existing = detections.items[kept_index];
            if existing.id == detection.id
                || !detection_metas_likely_share_physical_tag(metas[kept_index], detection_meta)
            {
                continue;
            }
            if detection_grid_evidence_prefer(detection, score, existing, kept_scores[kept_index]) {
                detections.items[kept_index] = detection;
                metas[kept_index] = detection_meta;
                kept_scores[kept_index] = score;
            }
            continue 'read;
        }
        if kept_len != read_index {
            detections.items[kept_len] = detection;
            metas[kept_len] = detection_meta;
        }
        if kept_scores.len() == kept_len {
            kept_scores.push(score);
        } else {
            kept_scores[kept_len] = score;
        }
        kept_len += 1;
    }
    detections.items.truncate(kept_len);
    metas.truncate(kept_len);
    Ok(())
}

#[derive(Clone, Copy)]
pub(crate) struct SameIdGeometryAlternateConfig {
    pub(crate) enabled: bool,
    pub(crate) center_dist2: f32,
    pub(crate) min_iou: f32,
    pub(crate) min_area_ratio: f32,
    pub(crate) max_area_ratio: f32,
}

pub(crate) fn replace_detections_with_same_id_geometry_alternates(
    detections: &mut ArucoDetections,
    config: &SameIdGeometryAlternateConfig,
) {
    if !config.enabled || detections.items.len() <= 1 {
        return;
    }

    let mut drop = vec![false; detections.items.len()];

    for index in 0..detections.items.len() {
        if drop[index] {
            continue;
        }
        let current = detections.items[index];
        if !quad_is_axis_aligned_bbox_like(current.quad) {
            continue;
        }
        let current_center = quad_center(&current.quad);
        let current_area = quad_area(&current.quad).max(1.0);
        let mut best_index = None;
        let mut best_score = f32::MIN;
        for (candidate_index, &drop_candidate) in drop.iter().enumerate().skip(index + 1) {
            if drop_candidate {
                continue;
            }
            let candidate = detections.items[candidate_index];
            if candidate.id != current.id
                || candidate.hamming_distance > current.hamming_distance
                || quad_is_axis_aligned_bbox_like(candidate.quad)
            {
                continue;
            }
            let candidate_area = quad_area(&candidate.quad).max(1.0);
            let area_ratio = candidate_area / current_area;
            if area_ratio < config.min_area_ratio || area_ratio > config.max_area_ratio {
                continue;
            }
            let candidate_center = quad_center(&candidate.quad);
            let dx = candidate_center.0 - current_center.0;
            let dy = candidate_center.1 - current_center.1;
            let dist2 = dx * dx + dy * dy;
            if dist2 > config.center_dist2 {
                continue;
            }
            let iou = quad_bbox_iou(current.quad, candidate.quad);
            if iou < config.min_iou {
                continue;
            }
            let score = iou - dist2 / config.center_dist2.max(1.0);
            if score > best_score {
                best_score = score;
                best_index = Some(candidate_index);
            }
        }
        if let Some(candidate_index) = best_index {
            detections.items[index] = detections.items[candidate_index];
            drop[candidate_index] = true;
        }
    }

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
    detections.items.truncate(kept_len);
}

#[derive(Clone, Copy)]
pub(crate) struct SameIdEvidenceAlternateConfig {
    pub(crate) enabled: bool,
    pub(crate) center_dist2: f32,
    pub(crate) min_iou: f32,
    pub(crate) min_area_ratio: f32,
    pub(crate) max_area_ratio: f32,
}

pub(crate) fn replace_detections_with_same_id_evidence_alternates(
    frame: &FrameLease,
    detections: &mut ArucoDetections,
    lookup: &DictionaryLookupTable,
    config: &SameIdEvidenceAlternateConfig,
    kept_detections: &mut Vec<ArucoDetection2d>,
    kept_scores: &mut Vec<DetectionGridEvidenceScore>,
) -> Result<(), Box<dyn std::error::Error>> {
    if !config.enabled || detections.items.len() <= 1 {
        return Ok(());
    }

    let source = luma_source(frame, LumaPolicy::PreferNative)?;
    let rows = source.rows()?;
    let Some(data) = rows.contiguous_data() else {
        return Ok(());
    };
    let width = rows.width();
    let height = rows.len();
    if width == 0 || height == 0 || data.len() < width.saturating_mul(height) {
        return Ok(());
    }

    kept_detections.clear();
    kept_detections.reserve(detections.items.len());
    kept_scores.clear();
    kept_scores.reserve(detections.items.len());
    'read: for detection in detections.items.iter().copied() {
        let score = detection_grid_evidence_score(
            data,
            width,
            height,
            detection.quad,
            detection.id,
            detection.rotation,
            lookup,
        );
        for kept_index in 0..kept_detections.len() {
            let existing = kept_detections[kept_index];
            if same_id_evidence_alternate_match(
                existing,
                detection,
                config.center_dist2,
                config.min_iou,
                config.min_area_ratio,
                config.max_area_ratio,
            ) {
                if detection_grid_evidence_prefer(
                    detection,
                    score,
                    existing,
                    kept_scores[kept_index],
                ) {
                    kept_detections[kept_index] = detection;
                    kept_scores[kept_index] = score;
                }
                continue 'read;
            }
        }
        kept_detections.push(detection);
        kept_scores.push(score);
    }
    detections.items.clear();
    detections.items.extend(kept_detections.iter().copied());
    Ok(())
}

pub(crate) fn same_id_evidence_alternate_match(
    a: ArucoDetection2d,
    b: ArucoDetection2d,
    center_dist2: f32,
    min_iou: f32,
    min_area_ratio: f32,
    max_area_ratio: f32,
) -> bool {
    if a.id != b.id {
        return false;
    }
    let area_a = quad_area(&a.quad).max(1.0);
    let area_b = quad_area(&b.quad).max(1.0);
    let ratio = area_a.min(area_b) / area_a.max(area_b);
    if ratio < min_area_ratio || ratio > max_area_ratio {
        return false;
    }
    let center_a = quad_center(&a.quad);
    let center_b = quad_center(&b.quad);
    let dx = center_a.0 - center_b.0;
    let dy = center_a.1 - center_b.1;
    if dx * dx + dy * dy > center_dist2 {
        return false;
    }
    quad_bbox_iou(a.quad, b.quad) >= min_iou || detections_likely_share_physical_tag(a.quad, b.quad)
}

pub(crate) fn mark_trace_rois_for_detection_quads(
    rois: &[RoiBox],
    detections: &ArucoDetections,
    detection_start_index: usize,
    frame_width: usize,
    frame_height: usize,
    skip_min_cover_x100: usize,
    large_roi_area: usize,
    large_roi_skip_cover_x100: usize,
    skip_rois: &mut [u8],
) -> Result<usize, Box<dyn std::error::Error>> {
    let cover_boxes = detections
        .items
        .iter()
        .skip(detection_start_index)
        .map(|detection| {
            eidos_geometry::point_quad_bounding_box(
                detection.quad.corners,
                frame_width,
                frame_height,
            )
        })
        .collect::<Vec<_>>();
    let mut scratch = eidos_geometry::HalfOpenBoxCoverMarkCleanScratch::default();
    let report = eidos_geometry::HalfOpenBoxCoverMarkCleaner::new(
        eidos_geometry::HalfOpenBoxCoverMarkCleanConfig {
            min_cover_x100: skip_min_cover_x100,
            large_candidate_area: large_roi_area,
            large_candidate_cover_x100: large_roi_skip_cover_x100,
        },
    )
    .mark(
        eidos_geometry::HalfOpenBoxCoverMarkCleanArgs {
            candidates: rois,
            cover_boxes: &cover_boxes,
            width: frame_width,
            height: frame_height,
            marks: skip_rois,
        },
        &mut scratch,
    );
    Ok(report.marked_count)
}

pub(crate) fn filter_trace_rois_by_skip(rois: &[RoiBox], skip_rois: &[u8], dst: &mut Vec<RoiBox>) {
    let mut scratch = eidos_geometry::HalfOpenBoxMarkFilterCleanScratch::default();
    eidos_geometry::HalfOpenBoxMarkFilterCleaner::default().filter_into(
        eidos_geometry::HalfOpenBoxMarkFilterCleanArgs {
            boxes: rois,
            marks: skip_rois,
        },
        &mut scratch,
        dst,
    );
}

pub(crate) fn dedup_roi_quads_before_decode(quads: &mut ArucoQuads) {
    dedup_quads_spatial_local(quads, quad_dedup_config());
}

pub(crate) fn filter_detections_by_outer_border_gate(
    frame: &FrameLease,
    detections: &mut ArucoDetections,
    min_delta: i16,
    interior_margin: i32,
) -> Result<(), Box<dyn std::error::Error>> {
    let source = luma_source(frame, LumaPolicy::PreferNative)?;
    let rows = source.rows()?;
    let Some(data) = rows.contiguous_data() else {
        return Ok(());
    };
    let width = rows.width();
    let height = rows.len();
    if width == 0 || height == 0 || data.len() < width.saturating_mul(height) {
        return Ok(());
    }

    detections.items.retain(|detection| {
        if interior_margin > 0
            && point_quad_i_frame_border_margin(detection.quad.corners, width, height)
                <= interior_margin
        {
            return true;
        }
        detection_outer_border_contrast_passes(data, width, height, detection.quad, min_delta)
    });
    Ok(())
}

pub(crate) fn filter_detections_by_fast_false_positive_gate(
    frame: &FrameLease,
    detections: &mut ArucoDetections,
    lookup: &DictionaryLookupTable,
    config: &FastFalsePositiveGateRuntimeConfig,
) -> Result<(), Box<dyn std::error::Error>> {
    let source = luma_source(frame, LumaPolicy::PreferNative)?;
    let rows = source.rows()?;
    let Some(data) = rows.contiguous_data() else {
        return Ok(());
    };
    let width = rows.width();
    let height = rows.len();
    if width == 0 || height == 0 || data.len() < width.saturating_mul(height) {
        return Ok(());
    }

    detections.items.retain(|detection| {
        if config.reject_near_frame_partial
            && near_frame_partial_rejects_detection(
                width,
                height,
                detection.quad,
                config.near_frame_margin,
                config.near_frame_max_area,
                config.near_frame_left_diag,
                config.near_frame_top_diag,
                config.near_frame_top_aspect,
            )
        {
            return false;
        }
        if config.grid_gate_all && detection.hamming_distance <= config.grid_gate_max_hamming {
            let score = detection_grid_evidence_score(
                data,
                width,
                height,
                detection.quad,
                detection.id,
                detection.rotation,
                lookup,
            );
            if !detection_grid_evidence_gate_passes(
                score,
                config.grid_gate_min_total,
                config.grid_gate_min_border,
                config.grid_gate_min_p10_margin2,
                config.grid_gate_min_median_margin2,
            ) {
                return false;
            }
        }
        if config.reject_weak_grid {
            let score = detection_grid_evidence_score(
                data,
                width,
                height,
                detection.quad,
                detection.id,
                detection.rotation,
                lookup,
            );
            if detection_grid_evidence_weak_rejects(
                score,
                config.weak_grid_max_total,
                config.weak_grid_max_border,
                config.weak_grid_min_p10_margin2,
            ) {
                return false;
            }
        }
        if config.hamming_grid_gate && detection.hamming_distance > 0 {
            let score = detection_grid_evidence_score(
                data,
                width,
                height,
                detection.quad,
                detection.id,
                detection.rotation,
                lookup,
            );
            if !detection_grid_evidence_gate_passes(
                score,
                config.hamming_grid_min_total,
                config.hamming_grid_min_border,
                config.hamming_grid_min_p10_margin2,
                config.hamming_grid_min_median_margin2,
            ) {
                return false;
            }
        }
        !fast_false_positive_gate_rejects_detection(
            data,
            width,
            height,
            detection.quad,
            detection.id,
            detection.rotation,
            detection.hamming_distance,
            lookup,
            &config.fast_fp,
        )
    });
    Ok(())
}

#[derive(Clone, Copy)]
pub(crate) struct FastFalsePositiveGateRuntimeConfig {
    pub(crate) grid_gate_all: bool,
    pub(crate) grid_gate_min_total: usize,
    pub(crate) grid_gate_min_border: usize,
    pub(crate) grid_gate_min_p10_margin2: i16,
    pub(crate) grid_gate_min_median_margin2: i16,
    pub(crate) grid_gate_max_hamming: u8,
    pub(crate) reject_weak_grid: bool,
    pub(crate) weak_grid_max_total: usize,
    pub(crate) weak_grid_max_border: usize,
    pub(crate) weak_grid_min_p10_margin2: i16,
    pub(crate) hamming_grid_gate: bool,
    pub(crate) hamming_grid_min_total: usize,
    pub(crate) hamming_grid_min_border: usize,
    pub(crate) hamming_grid_min_p10_margin2: i16,
    pub(crate) hamming_grid_min_median_margin2: i16,
    pub(crate) reject_near_frame_partial: bool,
    pub(crate) near_frame_margin: i32,
    pub(crate) near_frame_max_area: f32,
    pub(crate) near_frame_left_diag: f32,
    pub(crate) near_frame_top_diag: f32,
    pub(crate) near_frame_top_aspect: f32,
    pub(crate) fast_fp: FastFalsePositiveGateConfig,
}
