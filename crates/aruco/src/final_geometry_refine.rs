use crate::runtime_env::{
    collapsed_quad_pathology_config, fast_detection_dedup_enabled, guarded_corner_candidate_config,
    guarded_corner_refine_config, guarded_corner_score_config, guarded_threshold_outer_config,
    live_corner_postprocess_config,
};
use crate::{
    ArucoDetections, ArucoDictionaryKind, ArucoQuad, BitGrid, FinalGeometryCleanupConfig,
    cleanup_final_detection_geometry_with_scratch, dedup_detections_after_decode_cached,
    dedup_detections_prefer_first, dedup_detections_spatial_local,
    dedup_overlapping_detections_prefer_first_any_id, dictionary, quad_area, quad_center,
};
use eidos_core::FrameLease;
use eidos_frame::{LumaPolicy, luma_source};
use eidos_geometry::{
    angle_parallel_delta, point_i_distance as point_distance, point_i_side_angle as side_angle,
    point_quad_i_diagonal_ratio as quad_diagonal_ratio,
    point_quad_i_frame_border_margin as quad_frame_border_margin, point_quad_i_max_corner_move,
    point_quad_i_shape_penalty, scale_point_quad_i_about_center,
};

use crate::collapsed_quad_repair::{
    quad_border_score, quad_refine_candidate_valid_with_margin, refine_detection_edges_if_enabled,
    repair_collapsed_quad_from_local_component,
};
use crate::detection_runtime::sample_aruco_quad_point;
use crate::grid_corner_refine::{
    FitLine, LiveEdgeRefineConfig, lines_to_refined_quad, quad_center_distance, quad_grid_score,
    quad_start_marker_top_left, quad_to_points, refine_detection_corners_by_grid_if_enabled,
    refine_quad_by_grid_score, refine_quad_corners_local_from_gray,
    refine_quad_side_offsets_from_gray, sample_gray_nearest,
};

#[derive(Clone, Copy)]
pub(crate) struct LiveCornerPostprocessConfig {
    pub(crate) edge_refine: LiveEdgeRefineConfig,
    pub(crate) grid_refine_enabled: bool,
    pub(crate) collapsed_repair_enabled: bool,
    pub(crate) guarded_corner_select_enabled: bool,
    pub(crate) post_scale_x100: usize,
    pub(crate) post_scale_min_frame_margin: i32,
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
    if config.guarded_corner_select_enabled {
        changed += guarded_refine_detection_corners_if_enabled(frame, detections, width, height)?;
    }

    if marker_order_detection_corners_enabled() {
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

fn marker_order_detection_corners_enabled() -> bool {
    std::env::var_os("EIDOS_DETECTION_MARKER_ORDER_CORNERS")
        .and_then(|value| value.to_str().map(str::to_owned))
        .is_some_and(|value| {
            let value = value.trim();
            !value.is_empty() && value != "0" && !value.eq_ignore_ascii_case("false")
        })
}

pub(crate) fn cleanup_final_detection_geometry_after_corner_refine_with_config_and_scratch(
    detections: &mut ArucoDetections,
    width: usize,
    height: usize,
    config: &FinalGeometryCleanupConfig,
    drop: &mut Vec<bool>,
) -> usize {
    cleanup_final_detection_geometry_with_scratch(detections, width, height, config, drop)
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
    for detection in &mut detections.items {
        let Some(grid) = BitGrid::from_marker(dictionary, detection.id, detection.rotation) else {
            continue;
        };
        let original = detection.quad;
        if let Some(refined) =
            guarded_refine_detection_corner_quad(original, &grid, gray, width, height)
            && refined.corners != original.corners
        {
            detection.quad = refined;
            changed += 1;
        }
    }
    Ok(changed)
}

pub(crate) fn guarded_refine_detection_corner_quad(
    original: ArucoQuad,
    grid: &BitGrid,
    gray: &[u8],
    width: usize,
    height: usize,
) -> Option<ArucoQuad> {
    let config = guarded_corner_refine_config();
    let base_score = guarded_corner_candidate_score(original, original, grid, gray, width, height)?;
    let min_gain = config.min_gain;
    let mut best_quad = original;
    let mut best_gain = 0.0f32;

    let mut try_candidate = |candidate: Option<ArucoQuad>| {
        let Some(candidate) = candidate else {
            return;
        };
        if candidate.corners == original.corners {
            return;
        }
        if !guarded_corner_candidate_valid(original, candidate, width, height) {
            return;
        }
        let Some(score) =
            guarded_corner_candidate_score(original, candidate, grid, gray, width, height)
        else {
            return;
        };
        let gain = score - base_score;
        if gain >= min_gain && gain > best_gain {
            best_gain = gain;
            best_quad = candidate;
        }
    };

    if config.use_threshold_outer {
        try_candidate(refine_quad_threshold_outer_edge(
            original, grid, gray, width, height,
        ));
    }
    if config.use_grid {
        try_candidate(refine_quad_by_grid_score(
            original, grid, gray, width, height,
        ));
    }
    if config.use_side_offset {
        try_candidate(refine_quad_side_offsets_from_gray(
            original, gray, width, height,
        ));
    }
    if config.use_local {
        try_candidate(refine_quad_corners_local_from_gray(
            original, gray, width, height,
        ));
    }

    (best_quad.corners != original.corners).then_some(best_quad)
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
