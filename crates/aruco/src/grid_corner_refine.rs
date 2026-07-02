use crate::runtime_env::{
    edge_refine_scan_config, env_f32, env_flag, grid_corner_refine_config, live_edge_refine_config,
    local_corner_refine_config,
};
use crate::{
    ArucoDetections, ArucoDictionaryKind, ArucoQuad, BitGrid, PointI, dictionary, quad_area,
    quad_center,
};
use eidos_core::FrameLease;
use eidos_frame::{LumaPolicy, luma_source};
use eidos_geometry::scale_point_quad_i_about_center;

use crate::detection_runtime::{sample_aruco_quad_point, sample_gray_mean3x3};

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct FitLine {
    pub(crate) point: (f32, f32),
    pub(crate) dir: (f32, f32),
}

#[derive(Clone, Copy)]
pub(crate) struct LiveEdgeRefineConfig {
    pub(crate) enabled: bool,
    pub(crate) use_side_offsets: bool,
    pub(crate) use_local_corners: bool,
    pub(crate) grid_guard: bool,
    pub(crate) grid_guard_min_gain: f32,
    pub(crate) max_uneven_corner_move: f32,
    pub(crate) search_px: i32,
    pub(crate) min_side_score: f32,
    pub(crate) sample_gap: f32,
    pub(crate) side_sample_divisor: f32,
    pub(crate) side_sample_min: usize,
    pub(crate) side_sample_max: usize,
    pub(crate) closest_strong: bool,
    pub(crate) outermost: bool,
}

pub(crate) fn refine_detection_corners_by_grid_if_enabled(
    frame: &FrameLease,
    detections: &mut ArucoDetections,
    width: usize,
    height: usize,
) -> Result<usize, Box<dyn std::error::Error>> {
    let refine_config = grid_corner_refine_config();
    if !refine_config.enabled || detections.items.is_empty() {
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
        if let Some(refined) = refine_quad_by_grid_score_with_config(
            detection.quad,
            &grid,
            gray,
            width,
            height,
            &refine_config,
        ) {
            if refined.corners != detection.quad.corners {
                changed += 1;
            }
            detection.quad = refined;
        }
    }
    Ok(changed)
}

pub(crate) fn quad_start_marker_top_left(quad: ArucoQuad, rotation: u8) -> ArucoQuad {
    let corners = quad.corners;
    let top_left_index = (4usize - usize::from(rotation & 3)) & 3;
    ArucoQuad {
        corners: [
            corners[top_left_index],
            corners[(top_left_index + 1) & 3],
            corners[(top_left_index + 2) & 3],
            corners[(top_left_index + 3) & 3],
        ],
    }
}

pub(crate) fn refine_quad_by_grid_score(
    quad: ArucoQuad,
    grid: &BitGrid,
    gray: &[u8],
    width: usize,
    height: usize,
) -> Option<ArucoQuad> {
    let config = grid_corner_refine_config();
    refine_quad_by_grid_score_with_config(quad, grid, gray, width, height, &config)
}

pub(crate) fn refine_quad_by_grid_score_with_config(
    quad: ArucoQuad,
    grid: &BitGrid,
    gray: &[u8],
    width: usize,
    height: usize,
    config: &crate::runtime_env::GridCornerRefineConfig,
) -> Option<ArucoQuad> {
    let mut best_quad = quad;
    let mut best_score = quad_grid_score(quad, grid, gray, width, height)?;
    let center = quad_center(&quad);
    let min_gain = config.min_gain;
    let max_center_move = config.max_center_move;
    let max_corner_move = config.max_corner_move;
    let shape_guard = grid_refine_shape_guard_config();

    for scale_x100 in config.scales_x100.iter().copied() {
        if scale_x100 == 100 {
            continue;
        }
        let candidate = ArucoQuad {
            corners: scale_point_quad_i_about_center(quad.corners, scale_x100 as f32 / 100.0),
        };
        if !quad_refine_candidate_valid(
            quad,
            candidate,
            width,
            height,
            center,
            max_center_move,
            max_corner_move,
        ) || !quad_refine_shape_guard_passes(quad, candidate, shape_guard)
        {
            continue;
        }
        if let Some(score) = quad_grid_score(candidate, grid, gray, width, height)
            && score > best_score + min_gain
        {
            best_score = score;
            best_quad = candidate;
        }
    }

    for step in config.steps.iter().copied() {
        let step = step.abs().max(1);
        let mut improved = true;
        let mut rounds = 0usize;
        while improved && rounds < 6 {
            rounds += 1;
            improved = false;
            for corner in 0..4 {
                let base = best_quad;
                for dy in [-step, 0, step] {
                    for dx in [-step, 0, step] {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        let mut candidate = base;
                        candidate.corners[corner].x =
                            candidate.corners[corner].x.saturating_add(dx);
                        candidate.corners[corner].y =
                            candidate.corners[corner].y.saturating_add(dy);
                        if !quad_refine_candidate_valid(
                            quad,
                            candidate,
                            width,
                            height,
                            center,
                            max_center_move,
                            max_corner_move,
                        ) || !quad_refine_shape_guard_passes(quad, candidate, shape_guard)
                        {
                            continue;
                        }
                        if let Some(score) = quad_grid_score(candidate, grid, gray, width, height)
                            && score > best_score + min_gain
                        {
                            best_score = score;
                            best_quad = candidate;
                            improved = true;
                        }
                    }
                }
            }
        }
    }

    (best_quad.corners != quad.corners).then_some(best_quad)
}

pub(crate) fn refine_quad_edges_from_gray(
    quad: ArucoQuad,
    gray: &[u8],
    width: usize,
    height: usize,
) -> Option<ArucoQuad> {
    if gray.len() < width.saturating_mul(height) {
        return None;
    }
    let points = quad_to_points(quad);
    let area2 = eidos_geometry::signed_area2_points_f32(points);
    if area2.abs() <= f32::EPSILON {
        return None;
    }
    let screen_clockwise = area2 > 0.0;
    let (search, min_score, closest_strong, outermost) = edge_refine_scan_config();
    let mut lines = [FitLine::default(); 4];
    for side in 0..4 {
        let a = points[side];
        let b = points[(side + 1) & 3];
        let dx = b.0 - a.0;
        let dy = b.1 - a.1;
        let len = (dx * dx + dy * dy).sqrt();
        if len < 8.0 {
            return None;
        }
        let (nx, ny) = if screen_clockwise {
            (dy / len, -dx / len)
        } else {
            (-dy / len, dx / len)
        };
        let sample_count = ((len / 8.0).round() as usize).clamp(6, 40);
        let mut edge_points = Vec::with_capacity(sample_count);
        for sample in 0..sample_count {
            let t = (sample as f32 + 0.5) / sample_count as f32;
            let base = (a.0 + dx * t, a.1 + dy * t);
            let mut best_score = -1i32;
            let mut best_point = None::<(f32, f32)>;
            let mut outermost_point = None::<(f32, f32)>;
            let start_offset = if closest_strong { -search } else { -2 };
            let mut samples = Vec::new();
            for offset in start_offset..=search {
                let before = sample_gray_nearest(
                    gray,
                    width,
                    height,
                    base.0 + nx * (offset as f32 - 1.0),
                    base.1 + ny * (offset as f32 - 1.0),
                )?;
                let after = sample_gray_nearest(
                    gray,
                    width,
                    height,
                    base.0 + nx * (offset as f32 + 1.0),
                    base.1 + ny * (offset as f32 + 1.0),
                )?;
                let score = (i32::from(after) - i32::from(before)).abs();
                if score > best_score {
                    best_score = score;
                    best_point = Some((base.0 + nx * offset as f32, base.1 + ny * offset as f32));
                }
                samples.push((offset, score));
                if outermost && score as f32 >= min_score {
                    outermost_point =
                        Some((base.0 + nx * offset as f32, base.1 + ny * offset as f32));
                }
            }
            if closest_strong {
                let threshold = ((best_score.max(0) as f32) * 0.65).max(min_score);
                if let Some((offset, _)) = samples
                    .iter()
                    .copied()
                    .filter(|(_, score)| *score as f32 >= threshold)
                    .min_by_key(|(offset, _)| offset.abs())
                {
                    edge_points.push((base.0 + nx * offset as f32, base.1 + ny * offset as f32));
                }
            } else if outermost {
                if let Some(point) = outermost_point {
                    edge_points.push(point);
                }
            } else if best_score as f32 >= min_score
                && let Some(point) = best_point
            {
                edge_points.push(point);
            }
        }
        if edge_points.len() < 4 {
            return None;
        }
        lines[side] = fit_line_pca_fastedge_refine(&edge_points)?;
    }
    lines_to_refined_quad(quad, lines, width, height, search)
}

pub(crate) fn refine_quad_side_offsets_from_gray(
    quad: ArucoQuad,
    gray: &[u8],
    width: usize,
    height: usize,
) -> Option<ArucoQuad> {
    let config = live_edge_refine_config();
    refine_quad_side_offsets_from_gray_with_config(quad, gray, width, height, &config)
}

pub(crate) fn refine_quad_side_offsets_from_gray_with_config(
    quad: ArucoQuad,
    gray: &[u8],
    width: usize,
    height: usize,
    config: &LiveEdgeRefineConfig,
) -> Option<ArucoQuad> {
    if gray.len() < width.saturating_mul(height) {
        return None;
    }
    let points = quad_to_points(quad);
    let area2 = eidos_geometry::signed_area2_points_f32(points);
    if area2.abs() <= f32::EPSILON {
        return None;
    }
    let screen_clockwise = area2 > 0.0;
    let search = config.search_px;
    let min_score = config.min_side_score;
    let gap = config.sample_gap;
    let closest_strong = config.closest_strong;
    let outermost = config.outermost;
    let mut lines = [FitLine::default(); 4];
    for side in 0..4 {
        let a = points[side];
        let b = points[(side + 1) & 3];
        let dx = b.0 - a.0;
        let dy = b.1 - a.1;
        let len = (dx * dx + dy * dy).sqrt();
        if len < 8.0 {
            return None;
        }
        let ux = dx / len;
        let uy = dy / len;
        let (nx, ny) = if screen_clockwise {
            (dy / len, -dx / len)
        } else {
            (-dy / len, dx / len)
        };
        let sample_min = config.side_sample_min.min(config.side_sample_max).max(3);
        let sample_count = ((len / config.side_sample_divisor).round() as usize)
            .clamp(sample_min, config.side_sample_max);
        let min_valid = (sample_count / 2).max(4);
        let mut sample_base_x = [0.0f32; 48];
        let mut sample_base_y = [0.0f32; 48];
        for sample in 0..sample_count {
            let t = (sample as f32 + 0.5) / sample_count as f32;
            sample_base_x[sample] = a.0 + dx * t;
            sample_base_y[sample] = a.1 + dy * t;
        }
        let inside_dx = nx * gap;
        let inside_dy = ny * gap;
        let reach_x = nx.abs() * (search as f32 + gap);
        let reach_y = ny.abs() * (search as f32 + gap);
        let round_guard = 0.51f32;
        let fast_inbounds = a.0.min(b.0) - reach_x >= round_guard
            && a.1.min(b.1) - reach_y >= round_guard
            && a.0.max(b.0) + reach_x + round_guard < width as f32
            && a.1.max(b.1) + reach_y + round_guard < height as f32;
        let mut best_adjusted = f32::NEG_INFINITY;
        let mut best_score = f32::NEG_INFINITY;
        let mut best_offset = 0i32;
        let mut scored_offsets = [(0i32, f32::NEG_INFINITY); 97];
        let mut scored_count = 0usize;
        for offset in -search..=search {
            let offset_f = offset as f32;
            let offset_x = nx * offset_f;
            let offset_y = ny * offset_f;
            let mut inside_sum = 0u32;
            let mut outside_sum = 0u32;
            let mut valid = 0usize;
            for sample in 0..sample_count {
                let base_x = sample_base_x[sample] + offset_x;
                let base_y = sample_base_y[sample] + offset_y;
                let (inside, outside) = if fast_inbounds {
                    (
                        sample_gray_nearest_unchecked(
                            gray,
                            width,
                            base_x - inside_dx,
                            base_y - inside_dy,
                        ),
                        sample_gray_nearest_unchecked(
                            gray,
                            width,
                            base_x + inside_dx,
                            base_y + inside_dy,
                        ),
                    )
                } else {
                    let inside = sample_gray_nearest(
                        gray,
                        width,
                        height,
                        base_x - inside_dx,
                        base_y - inside_dy,
                    );
                    let outside = sample_gray_nearest(
                        gray,
                        width,
                        height,
                        base_x + inside_dx,
                        base_y + inside_dy,
                    );
                    let (Some(inside), Some(outside)) = (inside, outside) else {
                        continue;
                    };
                    (inside, outside)
                };
                inside_sum = inside_sum.saturating_add(u32::from(inside));
                outside_sum = outside_sum.saturating_add(u32::from(outside));
                valid += 1;
            }
            if valid < min_valid {
                continue;
            }
            let inside_mean = inside_sum as f32 / valid as f32;
            let outside_mean = outside_sum as f32 / valid as f32;
            let score = outside_mean - inside_mean;
            if scored_count < scored_offsets.len() {
                scored_offsets[scored_count] = (offset, score);
                scored_count += 1;
            }
            let adjusted = score - 0.25 * offset.unsigned_abs() as f32;
            if adjusted > best_adjusted {
                best_adjusted = adjusted;
                best_score = score;
                best_offset = offset;
            }
        }
        if closest_strong && best_score >= min_score {
            let threshold = (best_score * 0.65).max(min_score);
            if let Some((offset, score)) = scored_offsets
                .iter()
                .take(scored_count)
                .copied()
                .filter(|(_, score)| *score >= threshold)
                .min_by_key(|(offset, _)| offset.abs())
            {
                best_offset = offset;
                best_score = score;
            }
        } else if outermost && best_score >= min_score {
            let threshold = (best_score * 0.65).max(min_score);
            if let Some((offset, score)) = scored_offsets
                .iter()
                .take(scored_count)
                .copied()
                .filter(|(offset, score)| *offset >= 0 && *score >= threshold)
                .max_by_key(|(offset, _)| *offset)
            {
                best_offset = offset;
                best_score = score;
            }
        }
        if best_score < min_score {
            return None;
        }
        let offset = best_offset as f32;
        lines[side] = FitLine {
            point: (a.0 + nx * offset, a.1 + ny * offset),
            dir: (ux, uy),
        };
    }
    lines_to_refined_quad(quad, lines, width, height, search)
}

pub(crate) fn refine_quad_corners_local_from_gray(
    quad: ArucoQuad,
    gray: &[u8],
    width: usize,
    height: usize,
) -> Option<ArucoQuad> {
    let (search, min_gain) = local_corner_refine_config();
    refine_quad_corners_local_from_gray_with_config(quad, gray, width, height, search, min_gain)
}

pub(crate) fn refine_quad_corners_local_from_gray_with_config(
    quad: ArucoQuad,
    gray: &[u8],
    width: usize,
    height: usize,
    search: i32,
    min_gain: f32,
) -> Option<ArucoQuad> {
    if gray.len() < width.saturating_mul(height) {
        return None;
    }
    let mut points = quad_to_points(quad);
    if eidos_geometry::signed_area2_points_f32(points).abs() <= f32::EPSILON {
        return None;
    }

    let search = search.clamp(1, 12);
    let original_center = quad_center(&quad);
    let shape_guard = grid_refine_shape_guard_config();
    let mut changed = false;
    for corner in 0..4 {
        let original = points[corner];
        let mut best_point = original;
        let mut best_score = corner_border_score(points, corner, gray, width, height)?;
        for dy in -search..=search {
            for dx in -search..=search {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let dist2 = (dx * dx + dy * dy) as f32;
                if dist2 > (search * search) as f32 {
                    continue;
                }
                let candidate_point = (original.0 + dx as f32, original.1 + dy as f32);
                if candidate_point.0 < -2.0
                    || candidate_point.1 < -2.0
                    || candidate_point.0 > width as f32 + 1.0
                    || candidate_point.1 > height as f32 + 1.0
                {
                    continue;
                }
                let mut candidate_points = points;
                candidate_points[corner] = candidate_point;
                let candidate_quad = points_to_quad(candidate_points);
                if quad_area(&candidate_quad) < 16.0
                    || quad_center_distance(candidate_quad, original_center) > 8.0
                    || !quad_refine_shape_guard_passes(quad, candidate_quad, shape_guard)
                {
                    continue;
                }
                let Some(score) =
                    corner_border_score(candidate_points, corner, gray, width, height)
                else {
                    continue;
                };
                let adjusted = score - 0.12 * dist2;
                if adjusted > best_score + min_gain {
                    best_score = adjusted;
                    best_point = candidate_point;
                }
            }
        }
        if (best_point.0 - original.0).abs() > f32::EPSILON
            || (best_point.1 - original.1).abs() > f32::EPSILON
        {
            points[corner] = best_point;
            changed = true;
        }
    }

    if !changed {
        return None;
    }
    let refined = points_to_quad(points);
    (quad_area(&refined) >= 16.0 && quad_refine_shape_guard_passes(quad, refined, shape_guard))
        .then_some(refined)
}

#[derive(Clone, Copy)]
struct GridRefineShapeGuardConfig {
    enabled: bool,
    max_uneven_corner_move: f32,
    min_area_ratio: f32,
    max_area_ratio: f32,
}

fn grid_refine_shape_guard_config() -> GridRefineShapeGuardConfig {
    let min_area_ratio = env_f32("EIDOS_DETECTION_GRID_REFINE_MIN_AREA_RATIO", 0.0).max(0.0);
    let max_area_ratio = env_f32("EIDOS_DETECTION_GRID_REFINE_MAX_AREA_RATIO", 0.0).max(0.0);
    GridRefineShapeGuardConfig {
        enabled: env_flag("EIDOS_DETECTION_GRID_REFINE_SHAPE_GUARD"),
        max_uneven_corner_move: env_f32("EIDOS_DETECTION_GRID_REFINE_MAX_UNEVEN_CORNER_MOVE", 3.0)
            .max(0.0),
        min_area_ratio,
        max_area_ratio,
    }
}

fn quad_refine_shape_guard_passes(
    original: ArucoQuad,
    candidate: ArucoQuad,
    config: GridRefineShapeGuardConfig,
) -> bool {
    if !config.enabled {
        return true;
    }

    let original_area2 = eidos_geometry::signed_area2_points_f32(quad_to_points(original));
    let candidate_area2 = eidos_geometry::signed_area2_points_f32(quad_to_points(candidate));
    if original_area2.abs() <= f32::EPSILON
        || candidate_area2.abs() <= f32::EPSILON
        || original_area2 * candidate_area2 <= 0.0
    {
        return false;
    }

    let area_ratio = candidate_area2.abs() / original_area2.abs();
    if config.min_area_ratio > 0.0 && area_ratio < config.min_area_ratio {
        return false;
    }
    if config.max_area_ratio > 0.0 && area_ratio > config.max_area_ratio {
        return false;
    }

    config.max_uneven_corner_move <= 0.0
        || quad_max_uneven_corner_move(original, candidate) <= config.max_uneven_corner_move
}

fn quad_max_uneven_corner_move(original: ArucoQuad, candidate: ArucoQuad) -> f32 {
    let moves = std::array::from_fn::<_, 4, _>(|index| {
        let dx = (candidate.corners[index].x - original.corners[index].x) as f32;
        let dy = (candidate.corners[index].y - original.corners[index].y) as f32;
        (dx * dx + dy * dy).sqrt()
    });
    let mean = moves.iter().sum::<f32>() * 0.25;
    moves
        .iter()
        .map(|corner_move| (corner_move - mean).abs())
        .fold(0.0, f32::max)
}

pub(crate) fn quad_refine_candidate_valid(
    original: ArucoQuad,
    candidate: ArucoQuad,
    width: usize,
    height: usize,
    original_center: (f32, f32),
    max_center_move: f32,
    max_corner_move: f32,
) -> bool {
    if width == 0 || height == 0 || quad_area(&candidate) < 16.0 {
        return false;
    }
    if candidate.corners.iter().any(|point| {
        point.x < 0 || point.y < 0 || point.x >= width as i32 || point.y >= height as i32
    }) {
        return false;
    }
    let center = quad_center(&candidate);
    let dx = center.0 - original_center.0;
    let dy = center.1 - original_center.1;
    if (dx * dx + dy * dy).sqrt() > max_center_move {
        return false;
    }
    for index in 0..4 {
        let dx = candidate.corners[index].x - original.corners[index].x;
        let dy = candidate.corners[index].y - original.corners[index].y;
        if ((dx * dx + dy * dy) as f32).sqrt() > max_corner_move {
            return false;
        }
    }
    true
}

pub(crate) fn quad_grid_score(
    quad: ArucoQuad,
    grid: &BitGrid,
    gray: &[u8],
    width: usize,
    height: usize,
) -> Option<f32> {
    if gray.len() < width.saturating_mul(height) {
        return None;
    }
    let marker_size = grid.size() as usize;
    let sample_size = marker_size + 2;
    let mut white_sum = 0u32;
    let mut white_count = 0u32;
    let mut black_sum = 0u32;
    let mut black_count = 0u32;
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
            let value = sample_gray_mean3x3(gray, width, height, x, y)?;
            if expected_white {
                white_sum = white_sum.saturating_add(u32::from(value));
                white_count = white_count.saturating_add(1);
            } else {
                black_sum = black_sum.saturating_add(u32::from(value));
                black_count = black_count.saturating_add(1);
            }
        }
    }
    if white_count == 0 || black_count == 0 {
        return None;
    }
    Some(white_sum as f32 / white_count as f32 - black_sum as f32 / black_count as f32)
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct QuadBoundaryAlignment {
    pub(crate) best_mean: f32,
    pub(crate) best_min: f32,
    pub(crate) max_abs_offset: f32,
    pub(crate) rms_offset: f32,
}

pub(crate) fn quad_boundary_alignment(
    quad: ArucoQuad,
    gray: &[u8],
    width: usize,
    height: usize,
) -> Option<QuadBoundaryAlignment> {
    if gray.len() < width.saturating_mul(height) {
        return None;
    }
    let points = quad_to_points(quad);
    let area2 = eidos_geometry::signed_area2_points_f32(points);
    if area2.abs() <= f32::EPSILON {
        return None;
    }
    let screen_clockwise = area2 > 0.0;
    let mut score_sum = 0.0f32;
    let mut score_min = f32::INFINITY;
    let mut max_abs_offset = 0.0f32;
    let mut offset_sq_sum = 0.0f32;
    for side in 0..4 {
        let (score, offset) = side_best_boundary_score(
            points,
            side,
            0.12,
            0.88,
            screen_clockwise,
            gray,
            width,
            height,
        )?;
        score_sum += score;
        score_min = score_min.min(score);
        let abs_offset = offset.unsigned_abs() as f32;
        max_abs_offset = max_abs_offset.max(abs_offset);
        offset_sq_sum += (offset * offset) as f32;
    }
    Some(QuadBoundaryAlignment {
        best_mean: score_sum * 0.25,
        best_min: score_min,
        max_abs_offset,
        rms_offset: (offset_sq_sum * 0.25).sqrt(),
    })
}

#[allow(clippy::too_many_arguments)]
fn side_best_boundary_score(
    points: [(f32, f32); 4],
    side: usize,
    t0: f32,
    t1: f32,
    screen_clockwise: bool,
    gray: &[u8],
    width: usize,
    height: usize,
) -> Option<(f32, i32)> {
    let mut best_score = f32::NEG_INFINITY;
    let mut best_offset = 0i32;
    for offset in -8..=8 {
        let score = side_segment_border_score_at_offset(
            points,
            side,
            t0,
            t1,
            screen_clockwise,
            offset as f32,
            gray,
            width,
            height,
        )?;
        if score > best_score {
            best_score = score;
            best_offset = offset;
        }
    }
    Some((best_score, best_offset))
}

#[allow(clippy::too_many_arguments)]
fn side_segment_border_score_at_offset(
    points: [(f32, f32); 4],
    side: usize,
    t0: f32,
    t1: f32,
    screen_clockwise: bool,
    offset: f32,
    gray: &[u8],
    width: usize,
    height: usize,
) -> Option<f32> {
    let a = points[side];
    let b = points[(side + 1) & 3];
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 8.0 {
        return None;
    }
    let (nx, ny) = if screen_clockwise {
        (dy / len, -dx / len)
    } else {
        (-dy / len, dx / len)
    };
    let samples = ((len * (t1 - t0) / 6.0).round() as usize).clamp(3, 12);
    let mut score = 0.0f32;
    for sample in 0..samples {
        let t = t0 + (t1 - t0) * (sample as f32 + 0.5) / samples as f32;
        let base_x = a.0 + dx * t + nx * offset;
        let base_y = a.1 + dy * t + ny * offset;
        let inside =
            sample_gray_nearest(gray, width, height, base_x - nx * 2.0, base_y - ny * 2.0)?;
        let outside =
            sample_gray_nearest(gray, width, height, base_x + nx * 2.0, base_y + ny * 2.0)?;
        score += f32::from(outside) - f32::from(inside);
    }
    Some(score / samples as f32)
}

pub(crate) fn lines_to_refined_quad(
    original: ArucoQuad,
    lines: [FitLine; 4],
    width: usize,
    height: usize,
    search: i32,
) -> Option<ArucoQuad> {
    let mut scratch = eidos_geometry::PointQuadIFromFitLinesCleanScratch::default();
    let (corners, _) = eidos_geometry::PointQuadIFromFitLinesCleaner::find_corners(
        eidos_geometry::PointQuadIFromFitLinesCleanArgs {
            original: original.corners,
            lines: lines.map(|line| eidos_geometry::FitLineF::from_tuples(line.point, line.dir)),
            frame_width: width,
            frame_height: height,
        },
        eidos_geometry::PointQuadIFromFitLinesCleanConfig {
            frame_slop: 2.0,
            min_area2_abs: 32,
            max_corner_move: search as f32 * 1.5 + 2.0,
        },
        &mut scratch,
    );
    corners.map(|corners| ArucoQuad { corners })
}

pub(crate) fn fit_line_pca_fastedge_refine(points: &[(f32, f32)]) -> Option<FitLine> {
    let line = eidos_geometry::fit_line_pca_f32(points)?;
    Some(FitLine {
        point: line.point_tuple(),
        dir: line.dir_tuple(),
    })
}

pub(crate) fn quad_to_points(quad: ArucoQuad) -> [(f32, f32); 4] {
    quad.corners.map(|point| (point.x as f32, point.y as f32))
}

pub(crate) fn points_to_quad(points: [(f32, f32); 4]) -> ArucoQuad {
    ArucoQuad {
        corners: points.map(|point| PointI {
            x: point.0.round() as i32,
            y: point.1.round() as i32,
        }),
    }
}

pub(crate) fn quad_center_distance(quad: ArucoQuad, center: (f32, f32)) -> f32 {
    let next = quad_center(&quad);
    ((next.0 - center.0).powi(2) + (next.1 - center.1).powi(2)).sqrt()
}

pub(crate) fn corner_border_score(
    points: [(f32, f32); 4],
    corner: usize,
    gray: &[u8],
    width: usize,
    height: usize,
) -> Option<f32> {
    let area2 = eidos_geometry::signed_area2_points_f32(points);
    if area2.abs() <= f32::EPSILON {
        return None;
    }
    let screen_clockwise = area2 > 0.0;
    let mut score = 0.0f32;
    let mut count = 0usize;
    score += side_segment_border_score(
        points,
        corner,
        0.08,
        0.34,
        screen_clockwise,
        gray,
        width,
        height,
        &mut count,
    )?;
    score += side_segment_border_score(
        points,
        (corner + 3) & 3,
        0.66,
        0.92,
        screen_clockwise,
        gray,
        width,
        height,
        &mut count,
    )?;
    (count >= 4).then_some(score / count as f32)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn side_segment_border_score(
    points: [(f32, f32); 4],
    side: usize,
    t0: f32,
    t1: f32,
    screen_clockwise: bool,
    gray: &[u8],
    width: usize,
    height: usize,
    count: &mut usize,
) -> Option<f32> {
    let a = points[side];
    let b = points[(side + 1) & 3];
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 8.0 {
        return None;
    }
    let (nx, ny) = if screen_clockwise {
        (dy / len, -dx / len)
    } else {
        (-dy / len, dx / len)
    };
    let samples = ((len * (t1 - t0) / 6.0).round() as usize).clamp(3, 12);
    let mut score = 0.0f32;
    for sample in 0..samples {
        let t = t0 + (t1 - t0) * (sample as f32 + 0.5) / samples as f32;
        let x = a.0 + dx * t;
        let y = a.1 + dy * t;
        let inside = sample_gray_nearest(gray, width, height, x - nx * 2.0, y - ny * 2.0)?;
        let outside = sample_gray_nearest(gray, width, height, x + nx * 2.0, y + ny * 2.0)?;
        score += f32::from(outside) - f32::from(inside);
        *count += 1;
    }
    Some(score)
}

pub(crate) fn sample_gray_nearest(
    gray: &[u8],
    width: usize,
    height: usize,
    x: f32,
    y: f32,
) -> Option<u8> {
    let xi = x.round() as i32;
    let yi = y.round() as i32;
    if xi < 0 || yi < 0 || xi >= width as i32 || yi >= height as i32 {
        return None;
    }
    Some(gray[yi as usize * width + xi as usize])
}

#[inline(always)]
pub(crate) fn sample_gray_nearest_unchecked(gray: &[u8], width: usize, x: f32, y: f32) -> u8 {
    let xi = x.round() as usize;
    let yi = y.round() as usize;
    gray[yi * width + xi]
}
