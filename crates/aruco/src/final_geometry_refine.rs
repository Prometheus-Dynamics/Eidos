use crate::final_geometry_cleanup::cleanup_final_detection_geometry_with_metadata_scratch;
use crate::runtime_env::{
    collapsed_quad_pathology_config, fast_detection_dedup_enabled, guarded_corner_candidate_config,
    guarded_corner_refine_config, guarded_corner_score_config, guarded_threshold_outer_config,
    large_edge_repair_config, live_corner_postprocess_config, pathology_corner_repair_config,
    small_shift_repair_config,
};
use crate::{
    ArucoDetections, ArucoDictionaryKind, ArucoQuad, BitGrid, FinalGeometryCleanupConfig, PointI,
    dedup_detections_after_decode_cached, dedup_detections_prefer_first,
    dedup_detections_spatial_local, dedup_overlapping_detections_prefer_first_any_id, dictionary,
    quad_area, quad_center,
};
use eidos_core::FrameLease;
use eidos_frame::{LumaPolicy, luma_source};
use eidos_geometry::{
    angle_parallel_delta, point_i_distance as point_distance, point_i_side_angle as side_angle,
    point_quad_i_diagonal_ratio as quad_diagonal_ratio,
    point_quad_i_frame_border_margin as quad_frame_border_margin, point_quad_i_max_corner_move,
    point_quad_i_shape_penalty, scale_point_quad_i_about_center,
};
use std::{fs::OpenOptions, io::Write, path::Path};

use crate::collapsed_quad_repair::{
    quad_border_score, quad_refine_candidate_valid_with_margin, refine_detection_edges_if_enabled,
    repair_collapsed_quad_from_local_component,
};
use crate::detection_runtime::sample_aruco_quad_point;
use crate::grid_corner_refine::{
    FitLine, LiveEdgeRefineConfig, lines_to_refined_quad, quad_boundary_alignment,
    quad_center_distance, quad_grid_score, quad_start_marker_top_left, quad_to_points,
    refine_detection_corners_by_grid_if_enabled, refine_quad_by_grid_score,
    refine_quad_corners_local_from_gray, refine_quad_side_offsets_from_gray,
    refine_quad_side_offsets_from_gray_with_config, sample_gray_nearest,
};

#[derive(Clone, Copy)]
pub(crate) struct LiveCornerPostprocessConfig {
    pub(crate) edge_refine: LiveEdgeRefineConfig,
    pub(crate) grid_refine_enabled: bool,
    pub(crate) collapsed_repair_enabled: bool,
    pub(crate) spike_corner_repair_enabled: bool,
    pub(crate) guarded_corner_select_enabled: bool,
    pub(crate) post_scale_x100: usize,
    pub(crate) post_scale_min_frame_margin: i32,
    pub(crate) frame_clipped_repair: (bool, i32, f32),
    pub(crate) small_shift_repair_enabled: bool,
    pub(crate) pathology_repair_enabled: bool,
    pub(crate) large_edge_repair_enabled: bool,
    pub(crate) marker_order_enabled: bool,
}

pub(crate) fn dedup_detections_after_decode(
    detections: &mut ArucoDetections,
    detection_dedup: bool,
    dedup_cross_id_overlap: bool,
) {
    if !detection_dedup {
        return;
    }
    if fast_detection_dedup_enabled() {
        dedup_detections_after_decode_cached(detections, dedup_cross_id_overlap);
        return;
    }
    dedup_detections_prefer_first(detections, 20.0, 0.40);
    if dedup_cross_id_overlap {
        dedup_overlapping_detections_prefer_first_any_id(detections);
    }
    dedup_detections_spatial_local(detections, 4.0, 0.70);
}

pub(crate) fn postprocess_detection_corners_if_enabled(
    frame: &FrameLease,
    detections: &mut ArucoDetections,
    width: usize,
    height: usize,
    config: &LiveCornerPostprocessConfig,
) -> Result<usize, Box<dyn std::error::Error>> {
    let mut changed = 0usize;
    changed +=
        refine_detection_edges_if_enabled(frame, detections, width, height, &config.edge_refine)?;
    if config.grid_refine_enabled {
        changed += refine_detection_corners_by_grid_if_enabled(frame, detections, width, height)?;
    }
    if config.collapsed_repair_enabled {
        changed += repair_collapsed_detection_corners_if_enabled(frame, detections, width, height)?;
    }
    if config.spike_corner_repair_enabled {
        changed += repair_spike_detection_corners_if_enabled(frame, detections, width, height)?;
    }
    changed += repair_frame_clipped_detection_corners_with_config(
        frame,
        detections,
        width,
        height,
        config.frame_clipped_repair,
    )?;
    if config.small_shift_repair_enabled {
        changed +=
            repair_small_shift_detection_corners_if_enabled(frame, detections, width, height)?;
    }
    if config.pathology_repair_enabled {
        changed +=
            repair_pathological_detection_corners_if_enabled(frame, detections, width, height)?;
    }
    if config.large_edge_repair_enabled {
        changed += repair_large_detection_edges_if_enabled(frame, detections, width, height)?;
    }
    if config.guarded_corner_select_enabled {
        changed += guarded_refine_detection_corners_if_enabled(frame, detections, width, height)?;
    }

    if config.marker_order_enabled {
        for detection in &mut detections.items {
            detection.quad = quad_start_marker_top_left(detection.quad, detection.rotation);
        }
    }

    let scale_x100 = config.post_scale_x100;
    if scale_x100 == 100 || detections.items.is_empty() {
        return Ok(changed);
    }

    let scale = (scale_x100 as f32 / 100.0).clamp(0.50, 1.50);
    if (scale - 1.0).abs() < f32::EPSILON {
        return Ok(changed);
    }

    let min_margin = config.post_scale_min_frame_margin;
    for detection in &mut detections.items {
        if quad_frame_border_margin(detection.quad.corners, width, height) <= min_margin {
            continue;
        }
        let original = detection.quad;
        detection.quad = ArucoQuad {
            corners: scale_point_quad_i_about_center(detection.quad.corners, scale),
        };
        if detection.quad.corners != original.corners {
            changed += 1;
        }
    }
    Ok(changed)
}

pub(crate) fn marker_order_detection_corners_enabled() -> bool {
    std::env::var_os("EIDOS_DETECTION_MARKER_ORDER_CORNERS")
        .and_then(|value| value.to_str().map(str::to_owned))
        .is_some_and(|value| {
            let value = value.trim();
            !value.is_empty() && value != "0" && !value.eq_ignore_ascii_case("false")
        })
}

fn corner_trace_enabled() -> bool {
    std::env::var_os("EIDOS_CORNER_TRACE_CSV").is_some()
}

fn corner_trace_verbose_enabled() -> bool {
    std::env::var_os("EIDOS_CORNER_TRACE_VERBOSE")
        .and_then(|value| value.to_str().map(str::to_owned))
        .is_some_and(|value| {
            let value = value.trim();
            !value.is_empty() && value != "0" && !value.eq_ignore_ascii_case("false")
        })
}

fn corner_trace_detection(
    stage: &str,
    detection_index: usize,
    detection: &crate::ArucoDetection2d,
    before: ArucoQuad,
    after: ArucoQuad,
    reason: &str,
    border_score: Option<f32>,
    value_a: Option<f32>,
    value_b: Option<f32>,
) {
    let Some(path) = std::env::var_os("EIDOS_CORNER_TRACE_CSV") else {
        return;
    };
    let path = Path::new(&path);
    let needs_header = !path.exists();
    let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) else {
        return;
    };
    if needs_header {
        let _ = writeln!(
            file,
            "label,stage,detection_index,id,rotation,hamming,reason,border_score,value_a,value_b,before,after"
        );
    }
    let label = crate::corner_trace_current_label();
    let _ = writeln!(
        file,
        "{},{},{},{},{},{},{},{},{},{},{},{}",
        label,
        stage,
        detection_index,
        detection.id,
        detection.rotation,
        detection.hamming_distance,
        reason,
        format_optional_f32(border_score),
        format_optional_f32(value_a),
        format_optional_f32(value_b),
        format_quad_trace(before),
        format_quad_trace(after)
    );
}

pub(crate) fn trace_corner_postprocess_result(
    stage: &str,
    before: &[ArucoQuad],
    detections: &ArucoDetections,
    changed_count: usize,
) {
    if !corner_trace_enabled() {
        return;
    }
    for (index, detection) in detections.items.iter().enumerate() {
        let original = before.get(index).copied().unwrap_or(detection.quad);
        let after = detection.quad;
        let max_move = max_corner_delta(original, after);
        let reason = if after.corners != original.corners {
            "applied"
        } else {
            "unchanged"
        };
        corner_trace_detection(
            stage,
            index,
            detection,
            original,
            after,
            reason,
            None,
            Some(max_move),
            Some(changed_count as f32),
        );
    }
}

pub(crate) fn trace_corner_boundary_alignment(
    stage: &str,
    frame: &FrameLease,
    detections: &ArucoDetections,
    width: usize,
    height: usize,
) -> Result<(), Box<dyn std::error::Error>> {
    if !corner_trace_enabled() || detections.items.is_empty() {
        return Ok(());
    }
    let source = luma_source(frame, LumaPolicy::PreferNative)?;
    let rows = source.rows()?;
    let Some(gray) = rows.contiguous_data() else {
        return Ok(());
    };
    if rows.width() != width || rows.len() != height || gray.len() < width.saturating_mul(height) {
        return Ok(());
    }
    for (index, detection) in detections.items.iter().enumerate() {
        let Some(alignment) = quad_boundary_alignment(detection.quad, gray, width, height) else {
            continue;
        };
        corner_trace_detection(
            stage,
            index,
            detection,
            detection.quad,
            detection.quad,
            &format!("boundary_alignment_min:{:.3}", alignment.best_min),
            Some(alignment.best_mean),
            Some(alignment.max_abs_offset),
            Some(alignment.rms_offset),
        );
    }
    Ok(())
}

fn format_optional_f32(value: Option<f32>) -> String {
    value.map(|value| format!("{value:.3}")).unwrap_or_default()
}

fn format_quad_trace(quad: ArucoQuad) -> String {
    quad.corners
        .iter()
        .map(|point| format!("{}:{}", point.x, point.y))
        .collect::<Vec<_>>()
        .join(";")
}

pub(crate) fn cleanup_final_detection_geometry_after_corner_refine_with_config_and_scratch(
    detections: &mut ArucoDetections,
    width: usize,
    height: usize,
    config: &FinalGeometryCleanupConfig,
    drop: &mut Vec<bool>,
    metadata: &mut Vec<crate::final_geometry_cleanup::FinalGeometryCleanupMeta>,
) -> usize {
    cleanup_final_detection_geometry_with_metadata_scratch(
        detections, width, height, config, drop, metadata,
    )
}

pub(crate) fn repair_collapsed_detection_corners_if_enabled(
    frame: &FrameLease,
    detections: &mut ArucoDetections,
    width: usize,
    height: usize,
) -> Result<usize, Box<dyn std::error::Error>> {
    if !live_corner_postprocess_config().collapsed_repair_enabled || detections.items.is_empty() {
        return Ok(0);
    }
    if !detections
        .items
        .iter()
        .any(|detection| quad_collapse_pathology(detection.quad))
    {
        return Ok(0);
    }

    let source = luma_source(frame, LumaPolicy::PreferNative)?;
    let rows = source.rows()?;
    let Some(gray) = rows.contiguous_data() else {
        return Ok(0);
    };
    if rows.width() != width || rows.len() != height || gray.len() < width.saturating_mul(height) {
        return Ok(0);
    }

    let dictionary = dictionary(ArucoDictionaryKind::AprilTag16h5);
    let mut changed = 0usize;
    for detection in &mut detections.items {
        if !quad_collapse_pathology(detection.quad) {
            continue;
        }
        let Some(grid) = BitGrid::from_marker(dictionary, detection.id, detection.rotation) else {
            continue;
        };
        if let Some(refined) =
            repair_collapsed_quad_from_local_component(detection.quad, &grid, gray, width, height)
        {
            if refined.corners != detection.quad.corners {
                changed += 1;
            }
            detection.quad = refined;
        }
    }
    Ok(changed)
}

pub(crate) fn repair_spike_detection_corners_if_enabled(
    frame: &FrameLease,
    detections: &mut ArucoDetections,
    width: usize,
    height: usize,
) -> Result<usize, Box<dyn std::error::Error>> {
    if detections.items.is_empty()
        || !detections
            .items
            .iter()
            .any(|detection| spike_corner_candidate(detection.quad).is_some())
    {
        return Ok(0);
    }

    let source = luma_source(frame, LumaPolicy::PreferNative)?;
    let rows = source.rows()?;
    let Some(gray) = rows.contiguous_data() else {
        return Ok(0);
    };
    if rows.width() != width || rows.len() != height || gray.len() < width.saturating_mul(height) {
        return Ok(0);
    }

    let dictionary = dictionary(ArucoDictionaryKind::AprilTag16h5);
    let mut changed = 0usize;
    for detection in &mut detections.items {
        let Some(spike) = spike_corner_candidate(detection.quad) else {
            continue;
        };
        let Some(grid) = BitGrid::from_marker(dictionary, detection.id, detection.rotation) else {
            continue;
        };
        let original = detection.quad;
        if let Some(refined) = repair_spike_corner_quad(original, &grid, gray, width, height, spike)
            && refined.corners != original.corners
        {
            detection.quad = refined;
            changed += 1;
        }
    }
    Ok(changed)
}

pub(crate) fn repair_large_detection_edges_if_enabled(
    frame: &FrameLease,
    detections: &mut ArucoDetections,
    width: usize,
    height: usize,
) -> Result<usize, Box<dyn std::error::Error>> {
    let (
        enabled,
        min_side,
        min_frame_frac,
        min_move,
        max_move,
        min_area_ratio,
        max_area_ratio,
        target_border_below,
        max_detections,
        config,
    ) = large_edge_repair_config();
    let relative_min_side = min_side.max(width.min(height) as f32 * min_frame_frac);
    if !enabled
        || detections.items.is_empty()
        || !detections
            .items
            .iter()
            .any(|detection| quad_min_side_length(detection.quad) >= relative_min_side)
    {
        return Ok(0);
    }

    let source = luma_source(frame, LumaPolicy::PreferNative)?;
    let rows = source.rows()?;
    let Some(gray) = rows.contiguous_data() else {
        return Ok(0);
    };
    if rows.width() != width || rows.len() != height || gray.len() < width.saturating_mul(height) {
        return Ok(0);
    }

    let dictionary = config
        .grid_guard
        .then(|| dictionary(ArucoDictionaryKind::AprilTag16h5));
    let target_indexes = large_edge_repair_candidate_indexes(
        detections,
        gray,
        width,
        height,
        relative_min_side,
        target_border_below,
        max_detections,
    );
    trace_large_edge_candidate_selection(
        detections,
        gray,
        width,
        height,
        relative_min_side,
        target_border_below,
        &target_indexes,
    );
    let mut changed = 0usize;
    for index in target_indexes {
        let detection = &mut detections.items[index];
        let original = detection.quad;
        let Some(refined) =
            refine_quad_side_offsets_from_gray_with_config(original, gray, width, height, &config)
        else {
            corner_trace_detection(
                "large_edge",
                index,
                detection,
                original,
                original,
                "no_refined_quad",
                quad_border_score(original, gray, width, height),
                None,
                None,
            );
            continue;
        };
        let max_move_delta = max_corner_delta(original, refined);
        if max_move_delta < min_move {
            corner_trace_detection(
                "large_edge",
                index,
                detection,
                original,
                refined,
                "move_too_small",
                quad_border_score(original, gray, width, height),
                Some(max_move_delta),
                None,
            );
            continue;
        }
        if max_move > 0.0 && max_move_delta > max_move {
            corner_trace_detection(
                "large_edge",
                index,
                detection,
                original,
                refined,
                "move_too_large",
                quad_border_score(original, gray, width, height),
                Some(max_move_delta),
                None,
            );
            continue;
        }
        let original_area = quad_area(&original).max(1.0);
        let area_ratio = quad_area(&refined) / original_area;
        if area_ratio < min_area_ratio || area_ratio > max_area_ratio {
            corner_trace_detection(
                "large_edge",
                index,
                detection,
                original,
                refined,
                "area_ratio_rejected",
                quad_border_score(original, gray, width, height),
                Some(max_move_delta),
                Some(area_ratio),
            );
            continue;
        }
        if config.grid_guard {
            let Some(dictionary) = dictionary else {
                corner_trace_detection(
                    "large_edge",
                    index,
                    detection,
                    original,
                    refined,
                    "missing_dictionary",
                    quad_border_score(original, gray, width, height),
                    Some(max_move_delta),
                    Some(area_ratio),
                );
                continue;
            };
            let Some(grid) = BitGrid::from_marker(dictionary, detection.id, detection.rotation)
            else {
                corner_trace_detection(
                    "large_edge",
                    index,
                    detection,
                    original,
                    refined,
                    "missing_grid",
                    quad_border_score(original, gray, width, height),
                    Some(max_move_delta),
                    Some(area_ratio),
                );
                continue;
            };
            let Some(original_score) = quad_grid_score(original, &grid, gray, width, height) else {
                corner_trace_detection(
                    "large_edge",
                    index,
                    detection,
                    original,
                    refined,
                    "original_grid_score_failed",
                    quad_border_score(original, gray, width, height),
                    Some(max_move_delta),
                    Some(area_ratio),
                );
                continue;
            };
            let Some(refined_score) = quad_grid_score(refined, &grid, gray, width, height) else {
                corner_trace_detection(
                    "large_edge",
                    index,
                    detection,
                    original,
                    refined,
                    "refined_grid_score_failed",
                    quad_border_score(original, gray, width, height),
                    Some(max_move_delta),
                    Some(area_ratio),
                );
                continue;
            };
            if refined_score < original_score + config.grid_guard_min_gain {
                corner_trace_detection(
                    "large_edge",
                    index,
                    detection,
                    original,
                    refined,
                    "grid_guard_rejected",
                    quad_border_score(original, gray, width, height),
                    Some(max_move_delta),
                    Some(area_ratio),
                );
                continue;
            }
        }
        if refined.corners != original.corners {
            detection.quad = refined;
            corner_trace_detection(
                "large_edge",
                index,
                detection,
                original,
                refined,
                "accepted",
                quad_border_score(original, gray, width, height),
                Some(max_move_delta),
                Some(area_ratio),
            );
            changed += 1;
        } else {
            corner_trace_detection(
                "large_edge",
                index,
                detection,
                original,
                refined,
                "unchanged",
                quad_border_score(original, gray, width, height),
                Some(max_move_delta),
                Some(area_ratio),
            );
        }
    }
    Ok(changed)
}

fn trace_large_edge_candidate_selection(
    detections: &ArucoDetections,
    gray: &[u8],
    width: usize,
    height: usize,
    relative_min_side: f32,
    target_border_below: f32,
    target_indexes: &[usize],
) {
    if !corner_trace_enabled() {
        return;
    }
    for (index, detection) in detections.items.iter().enumerate() {
        let original = detection.quad;
        let min_side = quad_min_side_length(original);
        let border = quad_border_score(original, gray, width, height);
        let reason = if min_side < relative_min_side {
            "not_large"
        } else if border.is_none() {
            "border_score_failed"
        } else if target_border_below > 0.0
            && border.unwrap_or(f32::NEG_INFINITY) >= target_border_below
        {
            "border_score_not_low"
        } else if !target_indexes.contains(&index) {
            "ranked_out"
        } else {
            "selected"
        };
        if reason == "selected" || corner_trace_verbose_enabled() {
            corner_trace_detection(
                "large_edge_select",
                index,
                detection,
                original,
                original,
                reason,
                border,
                Some(min_side),
                None,
            );
        }
    }
}

fn large_edge_repair_candidate_indexes(
    detections: &ArucoDetections,
    gray: &[u8],
    width: usize,
    height: usize,
    relative_min_side: f32,
    target_border_below: f32,
    max_detections: usize,
) -> Vec<usize> {
    let targeted = target_border_below > 0.0 || max_detections > 0;
    if !targeted {
        return detections
            .items
            .iter()
            .enumerate()
            .filter_map(|(index, detection)| {
                (quad_min_side_length(detection.quad) >= relative_min_side).then_some(index)
            })
            .collect();
    }

    let mut ranked = Vec::with_capacity(detections.items.len().min(max_detections.max(1)));
    for (index, detection) in detections.items.iter().enumerate() {
        if quad_min_side_length(detection.quad) < relative_min_side {
            continue;
        }
        let Some(score) = quad_border_score(detection.quad, gray, width, height) else {
            continue;
        };
        if target_border_below > 0.0 && score >= target_border_below {
            continue;
        }
        ranked.push((index, score));
    }
    ranked.sort_by(|left, right| left.1.total_cmp(&right.1));
    if max_detections > 0 && ranked.len() > max_detections {
        ranked.truncate(max_detections);
    }
    ranked.into_iter().map(|(index, _)| index).collect()
}

pub(crate) fn repair_small_shift_detection_corners_if_enabled(
    frame: &FrameLease,
    detections: &mut ArucoDetections,
    width: usize,
    height: usize,
) -> Result<usize, Box<dyn std::error::Error>> {
    let (enabled, min_side, max_side, max_shift, border_below, min_border_gain, grid_min_delta) =
        small_shift_repair_config();
    if !enabled
        || detections.items.is_empty()
        || !detections.items.iter().any(|detection| {
            let side = quad_min_side_length(detection.quad);
            side >= min_side && side <= max_side
        })
    {
        return Ok(0);
    }

    let source = luma_source(frame, LumaPolicy::PreferNative)?;
    let rows = source.rows()?;
    let Some(gray) = rows.contiguous_data() else {
        return Ok(0);
    };
    if rows.width() != width || rows.len() != height || gray.len() < width.saturating_mul(height) {
        return Ok(0);
    }

    let dictionary = dictionary(ArucoDictionaryKind::AprilTag16h5);
    let mut changed = 0usize;
    for detection in &mut detections.items {
        let side = quad_min_side_length(detection.quad);
        if side < min_side || side > max_side {
            continue;
        }
        let original = detection.quad;
        let Some(original_border) = quad_border_score(original, gray, width, height) else {
            continue;
        };
        if original_border >= border_below {
            continue;
        }

        let mut best_quad = original;
        let mut best_border = original_border;
        for dy in -max_shift..=max_shift {
            for dx in -max_shift..=max_shift {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let Some(candidate) = translate_quad(original, dx, dy, width, height) else {
                    continue;
                };
                let Some(score) = quad_border_score(candidate, gray, width, height) else {
                    continue;
                };
                if score > best_border {
                    best_border = score;
                    best_quad = candidate;
                }
            }
        }
        if best_quad.corners == original.corners || best_border < original_border + min_border_gain
        {
            continue;
        }

        let Some(grid) = BitGrid::from_marker(dictionary, detection.id, detection.rotation) else {
            continue;
        };
        let Some(original_grid) = quad_grid_score(original, &grid, gray, width, height) else {
            continue;
        };
        let Some(best_grid) = quad_grid_score(best_quad, &grid, gray, width, height) else {
            continue;
        };
        if best_grid < original_grid + grid_min_delta {
            continue;
        }

        detection.quad = best_quad;
        changed += 1;
    }
    Ok(changed)
}

pub(crate) fn repair_pathological_detection_corners_if_enabled(
    frame: &FrameLease,
    detections: &mut ArucoDetections,
    width: usize,
    height: usize,
) -> Result<usize, Box<dyn std::error::Error>> {
    let config = pathology_corner_repair_config();
    if !config.enabled
        || detections.items.is_empty()
        || !detections
            .items
            .iter()
            .any(|detection| pathology_corner_geometry_candidate(detection, width, height, &config))
    {
        return Ok(0);
    }

    let source = luma_source(frame, LumaPolicy::PreferNative)?;
    let rows = source.rows()?;
    let Some(gray) = rows.contiguous_data() else {
        return Ok(0);
    };
    if rows.width() != width || rows.len() != height || gray.len() < width.saturating_mul(height) {
        return Ok(0);
    }

    let dictionary = dictionary(ArucoDictionaryKind::AprilTag16h5);
    let side_config = LiveEdgeRefineConfig {
        enabled: true,
        use_side_offsets: true,
        use_local_corners: false,
        grid_guard: false,
        grid_guard_min_gain: 0.0,
        max_uneven_corner_move: 0.0,
        search_px: config.side_search_px,
        min_side_score: 1.0,
        sample_gap: 2.0,
        side_sample_divisor: config.side_sample_divisor,
        side_sample_min: 4,
        side_sample_max: config.side_sample_max,
        closest_strong: false,
        outermost: false,
    };

    let mut changed = 0usize;
    for (index, detection) in detections.items.iter_mut().enumerate() {
        let original = detection.quad;
        if !pathology_corner_geometry_candidate(detection, width, height, &config) {
            if corner_trace_verbose_enabled() {
                corner_trace_detection(
                    "pathology_corner_select",
                    index,
                    detection,
                    original,
                    original,
                    "geometry_rejected",
                    quad_border_score(original, gray, width, height),
                    None,
                    None,
                );
            }
            continue;
        }

        let border = quad_border_score(original, gray, width, height);
        let frame_margin = quad_frame_border_margin(original.corners, width, height);
        if border.is_some_and(|score| score >= config.target_border_below)
            && frame_margin > config.frame_margin
        {
            corner_trace_detection(
                "pathology_corner_select",
                index,
                detection,
                original,
                original,
                "border_score_not_low",
                border,
                Some(frame_margin as f32),
                None,
            );
            continue;
        }

        corner_trace_detection(
            "pathology_corner_select",
            index,
            detection,
            original,
            original,
            "selected",
            border,
            Some(frame_margin as f32),
            None,
        );

        let Some(grid) = BitGrid::from_marker(dictionary, detection.id, detection.rotation) else {
            corner_trace_detection(
                "pathology_corner",
                index,
                detection,
                original,
                original,
                "missing_grid",
                border,
                None,
                None,
            );
            continue;
        };
        let Some(base_score) =
            pathology_corner_candidate_score(original, original, &grid, gray, width, height)
        else {
            corner_trace_detection(
                "pathology_corner",
                index,
                detection,
                original,
                original,
                "base_score_failed",
                border,
                None,
                None,
            );
            continue;
        };

        let candidates = [
            (
                "threshold_outer",
                refine_quad_threshold_outer_edge(original, &grid, gray, width, height),
            ),
            (
                "side_offsets",
                refine_quad_side_offsets_from_gray_with_config(
                    original,
                    gray,
                    width,
                    height,
                    &side_config,
                ),
            ),
        ];

        let mut best_quad = original;
        let mut best_gain = f32::NEG_INFINITY;
        for (source, candidate) in candidates {
            let Some(candidate) = candidate else {
                corner_trace_detection(
                    "pathology_corner",
                    index,
                    detection,
                    original,
                    original,
                    source,
                    border,
                    None,
                    None,
                );
                continue;
            };
            let max_move = max_corner_delta(original, candidate);
            let area_ratio = quad_area(&candidate) / quad_area(&original).max(1.0);
            if !pathology_corner_candidate_valid(original, candidate, width, height, &config) {
                corner_trace_detection(
                    "pathology_corner",
                    index,
                    detection,
                    original,
                    candidate,
                    "candidate_invalid",
                    border,
                    Some(max_move),
                    Some(area_ratio),
                );
                continue;
            }
            let Some(score) =
                pathology_corner_candidate_score(original, candidate, &grid, gray, width, height)
            else {
                corner_trace_detection(
                    "pathology_corner",
                    index,
                    detection,
                    original,
                    candidate,
                    "candidate_score_failed",
                    border,
                    Some(max_move),
                    Some(area_ratio),
                );
                continue;
            };
            let gain = score - base_score;
            corner_trace_detection(
                "pathology_corner",
                index,
                detection,
                original,
                candidate,
                source,
                border,
                Some(gain),
                Some(area_ratio),
            );
            if gain >= config.min_gain && gain > best_gain {
                best_gain = gain;
                best_quad = candidate;
            }
        }

        if best_quad.corners == original.corners {
            corner_trace_detection(
                "pathology_corner",
                index,
                detection,
                original,
                original,
                "no_accepted_candidate",
                border,
                Some(best_gain),
                None,
            );
            continue;
        }
        if !config.shadow {
            detection.quad = best_quad;
            changed += 1;
        }
        corner_trace_detection(
            "pathology_corner",
            index,
            detection,
            original,
            best_quad,
            if config.shadow {
                "shadow_accepted"
            } else {
                "accepted"
            },
            border,
            Some(best_gain),
            Some(quad_area(&best_quad) / quad_area(&original).max(1.0)),
        );
    }
    Ok(changed)
}

fn repair_frame_clipped_detection_corners_with_config(
    frame: &FrameLease,
    detections: &mut ArucoDetections,
    width: usize,
    height: usize,
    config: (bool, i32, f32),
) -> Result<usize, Box<dyn std::error::Error>> {
    let (enabled, margin, short_ratio) = config;
    if !enabled
        || width == 0
        || height == 0
        || detections.items.is_empty()
        || !detections.items.iter().any(|detection| {
            detection.hamming_distance == 0
                && frame_clipped_corner_candidate(detection.quad, width, height, margin)
        })
    {
        return Ok(0);
    }

    let source = luma_source(frame, LumaPolicy::PreferNative)?;
    let rows = source.rows()?;
    let Some(gray) = rows.contiguous_data() else {
        return Ok(0);
    };
    if rows.width() != width || rows.len() != height || gray.len() < width.saturating_mul(height) {
        return Ok(0);
    }

    let dictionary = dictionary(ArucoDictionaryKind::AprilTag16h5);
    let mut changed = 0usize;
    for detection in &mut detections.items {
        if detection.hamming_distance != 0 {
            continue;
        }
        let original = detection.quad;
        if !frame_clipped_corner_candidate(original, width, height, margin) {
            continue;
        }
        let Some(grid) = BitGrid::from_marker(dictionary, detection.id, detection.rotation) else {
            continue;
        };
        let Some(base_score) = frame_clipped_corner_score(original, &grid, gray, width, height)
        else {
            continue;
        };
        let mut best_quad = original;
        let mut best_score = base_score;
        for corner in 0..4 {
            if !frame_clipped_corner_is_short(original, corner, short_ratio) {
                continue;
            }
            for candidate in
                frame_clipped_corner_candidates(original, corner, width, height, margin)
            {
                if candidate.corners == original.corners
                    || !frame_clipped_corner_candidate_valid(original, candidate, width, height)
                {
                    continue;
                }
                let Some(score) = frame_clipped_corner_score(candidate, &grid, gray, width, height)
                else {
                    continue;
                };
                if score > best_score {
                    best_score = score;
                    best_quad = candidate;
                }
            }
        }
        if best_quad.corners != original.corners {
            detection.quad = best_quad;
            changed += 1;
        }
    }
    Ok(changed)
}

pub(crate) fn guarded_refine_detection_corners_if_enabled(
    frame: &FrameLease,
    detections: &mut ArucoDetections,
    width: usize,
    height: usize,
) -> Result<usize, Box<dyn std::error::Error>> {
    let config = guarded_corner_refine_config();
    if !config.enabled || detections.items.is_empty() {
        return Ok(0);
    }

    let source = luma_source(frame, LumaPolicy::PreferNative)?;
    let rows = source.rows()?;
    let Some(gray) = rows.contiguous_data() else {
        return Ok(0);
    };
    if rows.width() != width || rows.len() != height || gray.len() < width.saturating_mul(height) {
        return Ok(0);
    }

    let dictionary = dictionary(ArucoDictionaryKind::AprilTag16h5);
    let mut changed = 0usize;
    let candidate_indexes =
        guarded_refine_candidate_indexes(detections, gray, width, height, config);
    for index in candidate_indexes {
        let detection = &mut detections.items[index];
        let Some(grid) = BitGrid::from_marker(dictionary, detection.id, detection.rotation) else {
            continue;
        };
        let original = detection.quad;
        let refined = if corner_trace_verbose_enabled() {
            guarded_refine_detection_corner_quad_traced(
                original, &grid, gray, width, height, index, detection,
            )
        } else {
            guarded_refine_detection_corner_quad(original, &grid, gray, width, height)
        };
        if let Some(refined) = refined
            && refined.corners != original.corners
        {
            detection.quad = refined;
            changed += 1;
        }
    }
    Ok(changed)
}

fn guarded_refine_candidate_indexes(
    detections: &ArucoDetections,
    gray: &[u8],
    width: usize,
    height: usize,
    config: crate::runtime_env::GuardedCornerRefineConfig,
) -> Vec<usize> {
    let target_border_below = config.target_border_below;
    let max_detections = config.max_detections;
    let target_hamming_min = config.target_hamming_min;
    let target_frame_margin = config.target_frame_margin;
    let sparse_target_enabled = config.target_sparse_max_detections > 0
        && detections.items.len() <= config.target_sparse_max_detections;
    let targeting_enabled = target_border_below > 0.0
        || max_detections > 0
        || target_hamming_min > 0
        || config.target_hamming_max < 255
        || config.target_sparse_max_detections > 0
        || target_frame_margin >= 0
        || config.target_collapsed;
    if !targeting_enabled {
        return (0..detections.items.len()).collect();
    }

    let mut hard_candidates = Vec::with_capacity(detections.items.len().min(max_detections.max(1)));
    let mut ranked_candidates = Vec::with_capacity(detections.items.len());
    for (index, detection) in detections.items.iter().enumerate() {
        let hard_target = (target_hamming_min > 0
            && detection.hamming_distance >= target_hamming_min)
            || (sparse_target_enabled
                && (config.target_min_side <= 0.0
                    || quad_min_side_length(detection.quad) >= config.target_min_side))
            || (config.target_collapsed && quad_collapse_pathology(detection.quad))
            || (target_frame_margin >= 0
                && quad_frame_border_margin(detection.quad.corners, width, height)
                    <= target_frame_margin);
        if config.target_hamming_max < 255 && detection.hamming_distance > config.target_hamming_max
        {
            continue;
        }
        if hard_target {
            hard_candidates.push(index);
        } else if target_border_below > 0.0 {
            let score =
                quad_border_score(detection.quad, gray, width, height).unwrap_or(f32::NEG_INFINITY);
            if score < target_border_below {
                ranked_candidates.push((index, score));
            }
        }
    }
    if target_border_below <= 0.0 && !hard_candidates.is_empty() {
        let mut selected = Vec::with_capacity(detections.items.len().min(max_detections.max(1)));
        for index in hard_candidates {
            selected.push(index);
            if max_detections > 0 && selected.len() >= max_detections {
                break;
            }
        }
        return selected;
    }
    if target_border_below <= 0.0 {
        return Vec::new();
    }
    ranked_candidates.sort_by(|a, b| a.1.total_cmp(&b.1));

    let mut selected = Vec::with_capacity(detections.items.len().min(max_detections.max(1)));
    for index in hard_candidates {
        if selected.contains(&index) {
            continue;
        }
        selected.push(index);
        if max_detections > 0 && selected.len() >= max_detections {
            return selected;
        }
    }
    for (index, _) in ranked_candidates {
        if selected.contains(&index) {
            continue;
        }
        selected.push(index);
        if max_detections > 0 && selected.len() >= max_detections {
            break;
        }
    }
    selected
}

pub(crate) fn guarded_refine_detection_corner_quad(
    original: ArucoQuad,
    grid: &BitGrid,
    gray: &[u8],
    width: usize,
    height: usize,
) -> Option<ArucoQuad> {
    guarded_refine_detection_corner_quad_impl(original, grid, gray, width, height, None)
}

fn guarded_refine_detection_corner_quad_traced(
    original: ArucoQuad,
    grid: &BitGrid,
    gray: &[u8],
    width: usize,
    height: usize,
    detection_index: usize,
    detection: &crate::ArucoDetection2d,
) -> Option<ArucoQuad> {
    let trace = corner_trace_verbose_enabled().then_some((detection_index, detection));
    guarded_refine_detection_corner_quad_impl(original, grid, gray, width, height, trace)
}

fn guarded_refine_detection_corner_quad_impl(
    original: ArucoQuad,
    grid: &BitGrid,
    gray: &[u8],
    width: usize,
    height: usize,
    trace: Option<(usize, &crate::ArucoDetection2d)>,
) -> Option<ArucoQuad> {
    let config = guarded_corner_refine_config();
    let base_score = guarded_corner_candidate_score(original, original, grid, gray, width, height)?;
    let min_gain = config.min_gain;
    let mut best_quad = original;
    let mut best_gain = 0.0f32;

    if let Some((detection_index, detection)) = trace {
        corner_trace_detection(
            "guarded_corner_base",
            detection_index,
            detection,
            original,
            original,
            "base_score",
            quad_border_score(original, gray, width, height),
            Some(base_score),
            Some(min_gain),
        );
    }

    let mut try_candidate = |name: &str, candidate: Option<ArucoQuad>| {
        let Some(candidate) = candidate else {
            if let Some((detection_index, detection)) = trace {
                corner_trace_detection(
                    name,
                    detection_index,
                    detection,
                    original,
                    original,
                    "candidate_none",
                    quad_border_score(original, gray, width, height),
                    Some(base_score),
                    Some(best_gain),
                );
            }
            return;
        };
        if candidate.corners == original.corners {
            if let Some((detection_index, detection)) = trace {
                corner_trace_detection(
                    name,
                    detection_index,
                    detection,
                    original,
                    candidate,
                    "candidate_same",
                    quad_border_score(candidate, gray, width, height),
                    Some(base_score),
                    Some(best_gain),
                );
            }
            return;
        }
        if !guarded_corner_candidate_valid(original, candidate, width, height) {
            if let Some((detection_index, detection)) = trace {
                corner_trace_detection(
                    name,
                    detection_index,
                    detection,
                    original,
                    candidate,
                    "candidate_invalid",
                    quad_border_score(candidate, gray, width, height),
                    Some(max_corner_delta(original, candidate)),
                    Some(quad_center_distance(candidate, quad_center(&original))),
                );
            }
            return;
        }
        let Some(score) =
            guarded_corner_candidate_score(original, candidate, grid, gray, width, height)
        else {
            if let Some((detection_index, detection)) = trace {
                corner_trace_detection(
                    name,
                    detection_index,
                    detection,
                    original,
                    candidate,
                    "score_none",
                    quad_border_score(candidate, gray, width, height),
                    Some(max_corner_delta(original, candidate)),
                    Some(quad_center_distance(candidate, quad_center(&original))),
                );
            }
            return;
        };
        let gain = score - base_score;
        if let Some((detection_index, detection)) = trace {
            let reason = if gain >= min_gain && gain > best_gain {
                "candidate_selected"
            } else if gain < min_gain {
                "gain_below_min"
            } else {
                "gain_not_best"
            };
            corner_trace_detection(
                name,
                detection_index,
                detection,
                original,
                candidate,
                reason,
                quad_border_score(candidate, gray, width, height),
                Some(gain),
                Some(score),
            );
        }
        if gain >= min_gain && gain > best_gain {
            best_gain = gain;
            best_quad = candidate;
        }
    };

    if config.use_threshold_outer {
        try_candidate(
            "guarded_corner_threshold_outer",
            refine_quad_threshold_outer_edge(original, grid, gray, width, height),
        );
    }
    if config.use_grid {
        try_candidate(
            "guarded_corner_grid",
            refine_quad_by_grid_score(original, grid, gray, width, height),
        );
    }
    if config.use_side_offset {
        try_candidate(
            "guarded_corner_side_offset",
            refine_quad_side_offsets_from_gray(original, gray, width, height),
        );
    }
    if config.use_side_pair {
        try_candidate(
            "guarded_corner_side_pair",
            refine_quad_side_pair_by_guarded_score(original, grid, gray, width, height),
        );
    }
    if config.use_local {
        try_candidate(
            "guarded_corner_local",
            refine_quad_corners_local_from_gray(original, gray, width, height),
        );
    }

    (best_quad.corners != original.corners).then_some(best_quad)
}

fn refine_quad_side_pair_by_guarded_score(
    original: ArucoQuad,
    grid: &BitGrid,
    gray: &[u8],
    width: usize,
    height: usize,
) -> Option<ArucoQuad> {
    let _ = grid;
    let search = std::env::var("EIDOS_GUARDED_CORNER_SIDE_PAIR_SEARCH")
        .ok()
        .and_then(|value| value.parse::<i32>().ok())
        .unwrap_or(3)
        .clamp(1, 6);
    let directional = std::env::var_os("EIDOS_GUARDED_CORNER_SIDE_PAIR_DIRECTIONAL").is_some();
    let base_score = quad_border_score(original, gray, width, height)?;
    let min_gain = std::env::var("EIDOS_GUARDED_CORNER_SIDE_PAIR_MIN_GAIN")
        .ok()
        .and_then(|value| value.parse::<f32>().ok())
        .unwrap_or(1.0);
    let points = quad_to_points(original);
    let area2 = eidos_geometry::signed_area2_points_f32(points);
    if area2.abs() <= f32::EPSILON {
        return None;
    }

    let mut best_quad = original;
    let mut best_gain = min_gain;
    for side in 0..4 {
        let next = (side + 1) & 3;
        let mut deltas = [(0i32, 0i32); 169];
        let delta_count = if directional {
            side_pair_directional_deltas(points, side, search, &mut deltas)
        } else {
            side_pair_radius_deltas(search, &mut deltas)
        };
        for &(dx, dy) in deltas.iter().take(delta_count) {
            let dist2 = dx * dx + dy * dy;
            let mut candidate = original;
            candidate.corners[side].x = candidate.corners[side].x.saturating_add(dx);
            candidate.corners[side].y = candidate.corners[side].y.saturating_add(dy);
            candidate.corners[next].x = candidate.corners[next].x.saturating_add(dx);
            candidate.corners[next].y = candidate.corners[next].y.saturating_add(dy);
            if !guarded_corner_candidate_valid(original, candidate, width, height) {
                continue;
            }
            let Some(score) = quad_border_score(candidate, gray, width, height) else {
                continue;
            };
            let move_px = point_quad_i_max_corner_move(original.corners, candidate.corners);
            let center_move = quad_center_distance(candidate, quad_center(&original));
            let area_ratio = quad_area(&candidate) / quad_area(&original).max(1.0);
            let gain = score
                - base_score
                - 0.10 * dist2 as f32
                - 0.10 * move_px
                - 0.08 * center_move
                - area_ratio.clamp(0.25, 4.0).ln().abs() * 5.0;
            if gain > best_gain {
                best_gain = gain;
                best_quad = candidate;
            }
        }
    }

    (best_quad.corners != original.corners).then_some(best_quad)
}

fn side_pair_radius_deltas(search: i32, deltas: &mut [(i32, i32); 169]) -> usize {
    let mut count = 0usize;
    for dy in -search..=search {
        for dx in -search..=search {
            if dx == 0 && dy == 0 {
                continue;
            }
            let dist2 = dx * dx + dy * dy;
            if dist2 > search * search || count >= deltas.len() {
                continue;
            }
            deltas[count] = (dx, dy);
            count += 1;
        }
    }
    count
}

fn side_pair_directional_deltas(
    points: [(f32, f32); 4],
    side: usize,
    search: i32,
    deltas: &mut [(i32, i32); 169],
) -> usize {
    let a = points[side];
    let b = points[(side + 1) & 3];
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 1.0 {
        return 0;
    }
    let screen_clockwise = eidos_geometry::signed_area2_points_f32(points) > 0.0;
    let (nx, ny) = if screen_clockwise {
        (dy / len, -dx / len)
    } else {
        (-dy / len, dx / len)
    };
    let ux = dx / len;
    let uy = dy / len;
    let step = search.clamp(1, 2) as f32;
    let candidates = [
        (nx * step, ny * step),
        (nx * step + ux, ny * step + uy),
        (nx * step - ux, ny * step - uy),
    ];
    let mut count = 0usize;
    for (fx, fy) in candidates {
        let dx = fx.round().clamp(-(search as f32), search as f32) as i32;
        let dy = fy.round().clamp(-(search as f32), search as f32) as i32;
        if dx == 0 && dy == 0 || deltas.iter().take(count).any(|delta| *delta == (dx, dy)) {
            continue;
        }
        deltas[count] = (dx, dy);
        count += 1;
    }
    count
}

#[derive(Clone, Copy)]
struct SpikeCornerCandidate {
    indexes: [usize; 4],
    kind: SpikeCornerKind,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SpikeCornerKind {
    InwardSpike,
    EdgeInset,
}

fn spike_corner_candidate(quad: ArucoQuad) -> Option<SpikeCornerCandidate> {
    let lengths = [
        point_distance(quad.corners[0], quad.corners[1]),
        point_distance(quad.corners[1], quad.corners[2]),
        point_distance(quad.corners[2], quad.corners[3]),
        point_distance(quad.corners[3], quad.corners[0]),
    ];
    if lengths.iter().copied().fold(f32::MAX, f32::min) < 8.0 {
        return None;
    }

    let high_ratio = 1.18f32;
    let low_ratio = 0.74f32;
    let soft_low_ratio = 0.92f32;
    let mut best_spike = None;
    let mut best_spike_strength = 0.0f32;
    let mut best_inset = None;
    let mut best_inset_strength = 0.0f32;
    for corner in 0..4 {
        let prev_edge = (corner + 3) & 3;
        let next_edge = corner;
        let opp_prev = (corner + 1) & 3;
        let opp_next = (corner + 2) & 3;
        let prev_ratio = lengths[prev_edge] / lengths[opp_prev].max(1.0);
        let next_ratio = lengths[next_edge] / lengths[opp_next].max(1.0);
        let spike_strength = prev_ratio.min(next_ratio);
        let inset_strength = (1.0 / prev_ratio.max(0.01)).max(1.0 / next_ratio.max(0.01));
        let is_spike = prev_ratio >= high_ratio && next_ratio >= high_ratio;
        let is_inset = (prev_ratio <= low_ratio && next_ratio <= soft_low_ratio)
            || (next_ratio <= low_ratio && prev_ratio <= soft_low_ratio);
        let (strength, kind) = if is_spike {
            (spike_strength, SpikeCornerKind::InwardSpike)
        } else if is_inset {
            (inset_strength, SpikeCornerKind::EdgeInset)
        } else {
            continue;
        };
        let candidate = SpikeCornerCandidate {
            indexes: [corner, (corner + 3) & 3, (corner + 1) & 3, (corner + 2) & 3],
            kind,
        };
        if kind == SpikeCornerKind::InwardSpike && strength > best_spike_strength {
            best_spike_strength = strength;
            best_spike = Some(candidate);
        } else if kind == SpikeCornerKind::EdgeInset && strength > best_inset_strength {
            best_inset_strength = strength;
            best_inset = Some(candidate);
        }
    }
    best_spike.or(best_inset)
}

fn quad_min_side_length(quad: ArucoQuad) -> f32 {
    [
        point_distance(quad.corners[0], quad.corners[1]),
        point_distance(quad.corners[1], quad.corners[2]),
        point_distance(quad.corners[2], quad.corners[3]),
        point_distance(quad.corners[3], quad.corners[0]),
    ]
    .into_iter()
    .fold(f32::MAX, f32::min)
}

fn max_corner_delta(a: ArucoQuad, b: ArucoQuad) -> f32 {
    [
        point_distance(a.corners[0], b.corners[0]),
        point_distance(a.corners[1], b.corners[1]),
        point_distance(a.corners[2], b.corners[2]),
        point_distance(a.corners[3], b.corners[3]),
    ]
    .into_iter()
    .fold(0.0, f32::max)
}

fn quad_min_max_side_length(quad: ArucoQuad) -> (f32, f32) {
    let mut min_side = f32::MAX;
    let mut max_side = 0.0f32;
    for side in 0..4 {
        let length = point_distance(quad.corners[side], quad.corners[(side + 1) & 3]);
        min_side = min_side.min(length);
        max_side = max_side.max(length);
    }
    (min_side, max_side)
}

fn pathology_corner_geometry_candidate(
    detection: &crate::ArucoDetection2d,
    width: usize,
    height: usize,
    config: &crate::runtime_env::PathologyCornerRepairConfig,
) -> bool {
    let quad = detection.quad;
    if !quad_collapse_pathology(quad) {
        return false;
    }
    let (min_side, max_side) = quad_min_max_side_length(quad);
    if min_side > config.min_side_max || max_side > config.max_side_max {
        return false;
    }
    detection.hamming_distance > 0
        || quad_frame_border_margin(quad.corners, width, height) <= config.frame_margin
}

fn pathology_corner_candidate_valid(
    original: ArucoQuad,
    candidate: ArucoQuad,
    width: usize,
    height: usize,
    config: &crate::runtime_env::PathologyCornerRepairConfig,
) -> bool {
    if !quad_refine_candidate_valid_with_margin(
        original,
        candidate,
        width,
        height,
        quad_center(&original),
        config.max_center,
        config.max_move,
        config.frame_margin as f32,
    ) {
        return false;
    }
    let original_area2 = eidos_geometry::signed_area2_points_f32(quad_to_points(original));
    let candidate_area2 = eidos_geometry::signed_area2_points_f32(quad_to_points(candidate));
    if original_area2.abs() <= f32::EPSILON
        || candidate_area2.abs() <= f32::EPSILON
        || original_area2 * candidate_area2 <= 0.0
    {
        return false;
    }
    let area_ratio = candidate_area2.abs() / original_area2.abs().max(1.0);
    area_ratio >= config.min_area_ratio && area_ratio <= config.max_area_ratio
}

fn pathology_corner_candidate_score(
    original: ArucoQuad,
    candidate: ArucoQuad,
    grid: &BitGrid,
    gray: &[u8],
    width: usize,
    height: usize,
) -> Option<f32> {
    let grid_score = quad_grid_score(candidate, grid, gray, width, height)?;
    let border_score = quad_border_score(candidate, gray, width, height).unwrap_or(-80.0);
    let max_move = max_corner_delta(original, candidate);
    let center_move = quad_center_distance(candidate, quad_center(&original));
    let area_ratio = quad_area(&candidate) / quad_area(&original).max(1.0);
    let mut score = grid_score + border_score * 0.35;
    score -= max_move * 0.05;
    score -= center_move * 0.08;
    score -= area_ratio.clamp(0.25, 4.0).ln().abs() * 8.0;
    Some(score)
}

fn frame_clipped_corner_candidate(
    quad: ArucoQuad,
    width: usize,
    height: usize,
    margin: i32,
) -> bool {
    quad.corners.iter().any(|point| {
        point.x <= margin
            || point.y <= margin
            || (width as i32).saturating_sub(point.x) <= margin
            || (height as i32).saturating_sub(point.y) <= margin
    })
}

fn frame_clipped_corner_is_short(quad: ArucoQuad, corner: usize, short_ratio: f32) -> bool {
    let lengths = [
        point_distance(quad.corners[0], quad.corners[1]),
        point_distance(quad.corners[1], quad.corners[2]),
        point_distance(quad.corners[2], quad.corners[3]),
        point_distance(quad.corners[3], quad.corners[0]),
    ];
    if lengths.iter().copied().fold(f32::MAX, f32::min) < 8.0 {
        return false;
    }
    let prev_edge = (corner + 3) & 3;
    let next_edge = corner;
    let opp_prev = (corner + 1) & 3;
    let opp_next = (corner + 2) & 3;
    lengths[prev_edge] <= lengths[opp_prev].max(1.0) * short_ratio
        || lengths[next_edge] <= lengths[opp_next].max(1.0) * short_ratio
}

fn frame_clipped_corner_candidates(
    original: ArucoQuad,
    corner: usize,
    width: usize,
    height: usize,
    margin: i32,
) -> impl Iterator<Item = ArucoQuad> {
    let point = original.corners[corner];
    let mut candidates = Vec::with_capacity(4);
    let mut push = |x: i32, y: i32| {
        let mut candidate = original;
        candidate.corners[corner] = PointI { x, y };
        candidates.push(candidate);
    };
    if point.x <= margin {
        push(0, point.y);
    }
    if point.y <= margin {
        push(point.x, 0);
    }
    let right = width as i32;
    let bottom = height as i32;
    if right.saturating_sub(point.x) <= margin {
        push(right, point.y);
    }
    if bottom.saturating_sub(point.y) <= margin {
        push(point.x, bottom);
    }
    candidates.into_iter()
}

fn frame_clipped_corner_candidate_valid(
    original: ArucoQuad,
    candidate: ArucoQuad,
    width: usize,
    height: usize,
) -> bool {
    if candidate.corners.iter().any(|point| {
        point.x < -1 || point.y < -1 || point.x > width as i32 + 1 || point.y > height as i32 + 1
    }) {
        return false;
    }
    let original_area2 = eidos_geometry::signed_area2_points_f32(quad_to_points(original));
    let candidate_area2 = eidos_geometry::signed_area2_points_f32(quad_to_points(candidate));
    if original_area2.abs() <= f32::EPSILON
        || candidate_area2.abs() <= f32::EPSILON
        || original_area2 * candidate_area2 <= 0.0
    {
        return false;
    }
    let area_ratio = candidate_area2.abs() / original_area2.abs().max(1.0);
    if !(0.88..=1.18).contains(&area_ratio) {
        return false;
    }
    let center = quad_center(&original);
    if quad_center_distance(candidate, center) > 2.5 {
        return false;
    }
    max_corner_delta(original, candidate) <= 8.0
}

fn frame_clipped_corner_score(
    quad: ArucoQuad,
    grid: &BitGrid,
    gray: &[u8],
    width: usize,
    height: usize,
) -> Option<f32> {
    let grid_score = quad_grid_score(quad, grid, gray, width, height)?;
    let border_score = quad_border_score(quad, gray, width, height).unwrap_or(0.0);
    Some(grid_score + border_score * 0.12)
}

fn translate_quad(
    quad: ArucoQuad,
    dx: i32,
    dy: i32,
    width: usize,
    height: usize,
) -> Option<ArucoQuad> {
    let corners = quad.corners.map(|point| PointI {
        x: point.x.saturating_add(dx),
        y: point.y.saturating_add(dy),
    });
    if corners.iter().any(|point| {
        point.x < 0 || point.y < 0 || point.x >= width as i32 || point.y >= height as i32
    }) {
        return None;
    }
    Some(ArucoQuad { corners })
}

fn repair_spike_corner_quad(
    original: ArucoQuad,
    grid: &BitGrid,
    gray: &[u8],
    width: usize,
    height: usize,
    spike: SpikeCornerCandidate,
) -> Option<ArucoQuad> {
    let base_score = spike_corner_repair_score(original, grid, gray, width, height)?;
    let indexes = spike.indexes;
    let corner = indexes[0];
    let prev = indexes[1];
    let next = indexes[2];
    let opposite = indexes[3];
    let candidate_point = PointI {
        x: original.corners[prev]
            .x
            .saturating_add(original.corners[next].x)
            .saturating_sub(original.corners[opposite].x),
        y: original.corners[prev]
            .y
            .saturating_add(original.corners[next].y)
            .saturating_sub(original.corners[opposite].y),
    };
    let move_px = point_distance(original.corners[corner], candidate_point);
    let side = point_distance(original.corners[prev], original.corners[next]).max(1.0);
    let max_move = (side * 0.58).clamp(10.0, 82.0);
    if move_px < 3.0 || move_px > max_move {
        return None;
    }

    let mut candidate = original;
    candidate.corners[corner] = candidate_point;
    if spike.kind == SpikeCornerKind::EdgeInset
        && !spike_edge_inset_near_frame(
            original.corners[corner],
            candidate_point,
            width,
            height,
            side,
        )
    {
        return None;
    }
    if !spike_corner_candidate_valid(original, candidate, width, height, side) {
        return None;
    }
    let score = spike_corner_repair_score(candidate, grid, gray, width, height)?;
    let center_move = quad_center_distance(candidate, quad_center(&original));
    let gain = score - base_score - (move_px - 8.0).max(0.0) * 0.02 - center_move * 0.05;
    let min_gain = if spike.kind == SpikeCornerKind::InwardSpike {
        -8.0
    } else {
        -1.25
    };
    (gain >= min_gain).then_some(candidate)
}

fn spike_edge_inset_near_frame(
    original: PointI,
    candidate: PointI,
    width: usize,
    height: usize,
    side: f32,
) -> bool {
    let margin = (side * 0.65).clamp(20.0, 120.0) as i32;
    let max_x = width.saturating_sub(1) as i32;
    let max_y = height.saturating_sub(1) as i32;
    [original, candidate].iter().any(|point| {
        point.x <= margin
            || point.y <= margin
            || max_x.saturating_sub(point.x) <= margin
            || max_y.saturating_sub(point.y) <= margin
    })
}

fn spike_corner_candidate_valid(
    original: ArucoQuad,
    candidate: ArucoQuad,
    width: usize,
    height: usize,
    side: f32,
) -> bool {
    if !quad_refine_candidate_valid_with_margin(
        original,
        candidate,
        width,
        height,
        quad_center(&original),
        (side * 0.24).clamp(6.0, 40.0),
        (side * 0.58).clamp(10.0, 82.0),
        4.0,
    ) {
        return false;
    }
    let original_area2 = eidos_geometry::signed_area2_points_f32(quad_to_points(original));
    let candidate_area2 = eidos_geometry::signed_area2_points_f32(quad_to_points(candidate));
    if original_area2 * candidate_area2 <= 0.0 {
        return false;
    }
    let area_ratio = quad_area(&candidate) / quad_area(&original).max(1.0);
    (0.62..=1.62).contains(&area_ratio)
}

fn spike_corner_repair_score(
    quad: ArucoQuad,
    grid: &BitGrid,
    gray: &[u8],
    width: usize,
    height: usize,
) -> Option<f32> {
    let grid_score = quad_grid_score(quad, grid, gray, width, height)?;
    let border_score = quad_border_score(quad, gray, width, height).unwrap_or(0.0);
    Some(grid_score + border_score * 0.18)
}

pub(crate) fn guarded_corner_candidate_valid(
    original: ArucoQuad,
    candidate: ArucoQuad,
    width: usize,
    height: usize,
) -> bool {
    let config = guarded_corner_candidate_config();
    if !quad_refine_candidate_valid_with_margin(
        original,
        candidate,
        width,
        height,
        quad_center(&original),
        config.max_center,
        config.max_move,
        config.frame_margin,
    ) {
        return false;
    }
    let original_area2 = eidos_geometry::signed_area2_points_f32(quad_to_points(original));
    let candidate_area2 = eidos_geometry::signed_area2_points_f32(quad_to_points(candidate));
    if original_area2 * candidate_area2 <= 0.0 {
        return false;
    }
    let area_ratio = quad_area(&candidate) / quad_area(&original).max(1.0);
    area_ratio >= config.min_area_ratio && area_ratio <= config.max_area_ratio
}

pub(crate) fn guarded_corner_candidate_score(
    original: ArucoQuad,
    candidate: ArucoQuad,
    grid: &BitGrid,
    gray: &[u8],
    width: usize,
    height: usize,
) -> Option<f32> {
    let grid_score = quad_grid_score(candidate, grid, gray, width, height)?;
    let border_score = quad_border_score(candidate, gray, width, height).unwrap_or(-80.0);
    let move_px = point_quad_i_max_corner_move(original.corners, candidate.corners);
    let center_move = quad_center_distance(candidate, quad_center(&original));
    let area_ratio = quad_area(&candidate) / quad_area(&original).max(1.0);
    let config = guarded_corner_score_config();
    let mut score = grid_score + border_score * config.border_weight;
    score -= point_quad_i_shape_penalty(original.corners, candidate.corners);
    score -= move_px * config.move_penalty;
    score -= center_move * config.center_penalty;
    score -= (move_px - 5.0).max(0.0) * 1.2;
    score -= (center_move - 1.5).max(0.0) * 1.6;
    score -= area_ratio.clamp(0.25, 4.0).ln().abs() * 18.0;
    Some(score)
}

pub(crate) fn refine_quad_threshold_outer_edge(
    quad: ArucoQuad,
    grid: &BitGrid,
    gray: &[u8],
    width: usize,
    height: usize,
) -> Option<ArucoQuad> {
    let threshold = tag_threshold_from_grid(quad, grid, gray, width, height)?;
    let config = guarded_threshold_outer_config();

    let points = quad_to_points(quad);
    if eidos_geometry::signed_area2_points_f32(points).abs() <= f32::EPSILON {
        return None;
    }
    let mut lines = [FitLine::default(); 4];
    let mut line_scratch = eidos_geometry::ThresholdOuterSideLineScratch::default();
    for (side, line) in lines.iter_mut().enumerate() {
        let (found, _) = eidos_geometry::ThresholdOuterSideLineCleaner::find(
            eidos_geometry::ThresholdOuterSideLineArgs {
                points,
                side,
                threshold,
                search: config.search,
                samples: config.samples,
                min_delta: config.min_delta,
                min_fraction: config.min_fraction,
                gray,
                width,
                height,
            },
            eidos_geometry::ThresholdOuterSideLineConfig,
            &mut line_scratch,
        );
        let found = found?;
        *line = FitLine {
            point: found.point_tuple(),
            dir: found.dir_tuple(),
        };
    }
    lines_to_refined_quad(quad, lines, width, height, config.search)
}

pub(crate) fn tag_threshold_from_grid(
    quad: ArucoQuad,
    grid: &BitGrid,
    gray: &[u8],
    width: usize,
    height: usize,
) -> Option<f32> {
    let marker_size = grid.size() as usize;
    let sample_size = marker_size + 2;
    if sample_size == 0 || sample_size * sample_size > 64 {
        return None;
    }
    let mut black = [0u8; 64];
    let mut white = [0u8; 64];
    let mut black_count = 0usize;
    let mut white_count = 0usize;
    for gy in 0..sample_size {
        for gx in 0..sample_size {
            let expected_white =
                if gx == 0 || gy == 0 || gx + 1 == sample_size || gy + 1 == sample_size {
                    false
                } else {
                    grid.bit(gx - 1, gy - 1)
                };
            let u = (gx as f32 + 0.5) / sample_size as f32;
            let v = (gy as f32 + 0.5) / sample_size as f32;
            let (x, y) = sample_aruco_quad_point(quad, u, v);
            let value = sample_gray_nearest(gray, width, height, x, y)?;
            if expected_white {
                white[white_count] = value;
                white_count += 1;
            } else {
                black[black_count] = value;
                black_count += 1;
            }
        }
    }
    if black_count == 0 || white_count == 0 {
        return None;
    }
    black[..black_count].sort_unstable();
    white[..white_count].sort_unstable();
    let black_med = f32::from(black[black_count / 2]);
    let white_med = f32::from(white[white_count / 2]);
    (white_med > black_med + 3.0).then_some((black_med + white_med) * 0.5)
}

pub(crate) fn quad_collapse_pathology(quad: ArucoQuad) -> bool {
    let lengths = [
        point_distance(quad.corners[0], quad.corners[1]),
        point_distance(quad.corners[1], quad.corners[2]),
        point_distance(quad.corners[2], quad.corners[3]),
        point_distance(quad.corners[3], quad.corners[0]),
    ];
    if lengths.iter().copied().fold(f32::MAX, f32::min) <= 1.0 {
        return false;
    }

    let opp_len = ((lengths[0] - lengths[2]).abs() / lengths[0].max(lengths[2]).max(1.0))
        .max((lengths[1] - lengths[3]).abs() / lengths[1].max(lengths[3]).max(1.0));
    let angles = [
        side_angle(quad.corners[0], quad.corners[1]),
        side_angle(quad.corners[1], quad.corners[2]),
        side_angle(quad.corners[2], quad.corners[3]),
        side_angle(quad.corners[3], quad.corners[0]),
    ];
    let opp_angle = angle_parallel_delta(angles[0], angles[2])
        .max(angle_parallel_delta(angles[1], angles[3]))
        .to_degrees();
    let diag_ratio = quad_diagonal_ratio(quad.corners);

    let (min_opp_len, min_opp_angle, min_diag_ratio) = collapsed_quad_pathology_config();
    opp_len >= min_opp_len && opp_angle >= min_opp_angle && diag_ratio >= min_diag_ratio
}
