use crate::runtime_env::{
    collapsed_quad_repair_border_weight, collapsed_quad_repair_config,
    collapsed_quad_repair_local_component_config,
};
use crate::{
    ArucoDetections, ArucoDictionaryKind, ArucoQuad, BitGrid, PointI, dictionary, quad_area,
    quad_center,
};
use eidos_core::FrameLease;
use eidos_frame::{LumaPolicy, luma_source};
use eidos_geometry::{
    min_area_rect_for_points_f32, oriented_box_for_axis_f32, pca_axis_f32,
    point_f32_distance as point_distance_f32, point_f32_in_quad,
    point_i_distance as point_distance, point_quad_i_avg_corner_dist2,
    point_quad_i_bounding_size as quad_bbox_size, point_quad_i_bounds as quad_bbox,
    point_quad_i_max_side_length,
};
use eidos_mask::{close_binary_mask_3x3, gaussian_blur3x3_u8, histogram_quantile_u8};

use crate::grid_corner_refine::{
    LiveEdgeRefineConfig, corner_border_score, points_to_quad, quad_center_distance,
    quad_grid_score, quad_to_points, refine_quad_corners_local_from_gray,
    refine_quad_edges_from_gray, refine_quad_side_offsets_from_gray_with_config,
};

pub(crate) fn repair_collapsed_quad_from_local_component(
    quad: ArucoQuad,
    grid: &BitGrid,
    gray: &[u8],
    width: usize,
    height: usize,
) -> Option<ArucoQuad> {
    let local = local_dark_component_rect_from_gray(quad, grid, gray, width, height)?;
    let before = collapsed_quad_repair_score(quad, grid, gray, width, height)?;
    let side = max_quad_side_length(quad).max(1.0);
    let config = collapsed_quad_repair_config(side);
    let original_center = quad_center(&quad);

    let mut best_quad = quad;
    let mut best_gain = 0.0f32;
    for corner in 0..4 {
        let indexes = [corner, 4usize];
        try_collapsed_quad_repair_variants(
            quad,
            local,
            &indexes,
            before,
            grid,
            gray,
            width,
            height,
            original_center,
            config.max_move,
            config.max_center,
            config.min_gain,
            config.min_changed_move,
            config.min_area_ratio,
            config.max_area_ratio,
            &mut best_quad,
            &mut best_gain,
        );
    }
    for side_index in 0..4 {
        let indexes = [side_index, (side_index + 1) & 3];
        try_collapsed_quad_repair_variants(
            quad,
            local,
            &indexes,
            before,
            grid,
            gray,
            width,
            height,
            original_center,
            config.max_move,
            config.max_center,
            config.min_gain,
            config.min_changed_move,
            config.min_area_ratio,
            config.max_area_ratio,
            &mut best_quad,
            &mut best_gain,
        );
    }

    (best_quad.corners != quad.corners).then_some(best_quad)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn try_collapsed_quad_repair_variants(
    original: ArucoQuad,
    local: ArucoQuad,
    indexes: &[usize; 2],
    before: f32,
    grid: &BitGrid,
    gray: &[u8],
    width: usize,
    height: usize,
    original_center: (f32, f32),
    max_move: f32,
    max_center: f32,
    min_gain: f32,
    min_changed_move: f32,
    min_area_ratio: f32,
    max_area_ratio: f32,
    best_quad: &mut ArucoQuad,
    best_gain: &mut f32,
) {
    for blend in [0.45f32, 0.65, 0.85, 1.0] {
        let candidate = blend_quad_indexes(original, local, indexes, blend);
        if candidate.corners == original.corners {
            continue;
        }
        if !quad_refine_candidate_valid_with_margin(
            original,
            candidate,
            width,
            height,
            original_center,
            max_center,
            max_move,
            4.0,
        ) {
            continue;
        }
        let area_ratio = quad_area(&candidate) / quad_area(&original).max(1.0);
        if area_ratio < min_area_ratio || area_ratio > max_area_ratio {
            continue;
        }
        let changed_move = indexes
            .iter()
            .copied()
            .filter(|&index| index < 4)
            .map(|index| point_distance(original.corners[index], candidate.corners[index]))
            .fold(0.0f32, f32::max);
        if changed_move < min_changed_move {
            continue;
        }
        let Some(after) = collapsed_quad_repair_score(candidate, grid, gray, width, height) else {
            continue;
        };
        let center_move = quad_center_distance(candidate, original_center);
        let corner_count = indexes.iter().filter(|&&index| index < 4).count();
        let mut gain = after - before;
        gain -= corner_count.saturating_sub(1) as f32 * 1.5;
        gain -= (center_move - 3.0).max(0.0) * 0.9;
        if gain > *best_gain && gain >= min_gain {
            *best_gain = gain;
            *best_quad = candidate;
        }
    }
}

pub(crate) fn blend_quad_indexes(
    original: ArucoQuad,
    local: ArucoQuad,
    indexes: &[usize; 2],
    blend: f32,
) -> ArucoQuad {
    let mut corners = original.corners;
    for &index in indexes {
        if index >= 4 {
            continue;
        }
        let ox = original.corners[index].x as f32;
        let oy = original.corners[index].y as f32;
        let lx = local.corners[index].x as f32;
        let ly = local.corners[index].y as f32;
        corners[index] = PointI {
            x: (ox + (lx - ox) * blend).round() as i32,
            y: (oy + (ly - oy) * blend).round() as i32,
        };
    }
    ArucoQuad { corners }
}

pub(crate) fn collapsed_quad_repair_score(
    quad: ArucoQuad,
    grid: &BitGrid,
    gray: &[u8],
    width: usize,
    height: usize,
) -> Option<f32> {
    let grid_score = quad_grid_score(quad, grid, gray, width, height)?;
    let border_score = quad_border_score(quad, gray, width, height).unwrap_or(0.0);
    Some(grid_score + border_score * collapsed_quad_repair_border_weight())
}

pub(crate) fn quad_border_score(
    quad: ArucoQuad,
    gray: &[u8],
    width: usize,
    height: usize,
) -> Option<f32> {
    let points = quad_to_points(quad);
    let mut total = 0.0f32;
    let mut count = 0usize;
    for corner in 0..4 {
        if let Some(score) = corner_border_score(points, corner, gray, width, height) {
            total += score;
            count += 1;
        }
    }
    (count > 0).then_some(total / count as f32)
}

pub(crate) fn local_dark_component_rect_from_gray(
    quad: ArucoQuad,
    grid: &BitGrid,
    gray: &[u8],
    width: usize,
    height: usize,
) -> Option<ArucoQuad> {
    if gray.len() < width.saturating_mul(height) || width == 0 || height == 0 {
        return None;
    }
    let side = max_quad_side_length(quad).max(1.0);
    let (bx0, by0, bx1, by1) = quad_bbox(quad.corners);
    let (pad_ratio, quantile, close_3x3) = collapsed_quad_repair_local_component_config();
    let pad = 6i32.max((side * pad_ratio).round() as i32);
    let x0 = (bx0 - pad).clamp(0, width.saturating_sub(1) as i32) as usize;
    let y0 = (by0 - pad).clamp(0, height.saturating_sub(1) as i32) as usize;
    let x1 = (bx1 + pad + 1).clamp(0, width as i32) as usize;
    let y1 = (by1 + pad + 1).clamp(0, height as i32) as usize;
    if x1 <= x0 + 2 || y1 <= y0 + 2 {
        return None;
    }

    let crop_w = x1 - x0;
    let crop_h = y1 - y0;
    let mut crop = vec![0u8; crop_w * crop_h];
    for y in 0..crop_h {
        let src = &gray[(y0 + y) * width + x0..(y0 + y) * width + x1];
        let dst = &mut crop[y * crop_w..(y + 1) * crop_w];
        dst.copy_from_slice(src);
    }
    let blurred = gaussian_blur3x3_u8(&crop, crop_w, crop_h);
    let mut histogram = [0u32; 256];
    for value in blurred.iter().copied() {
        histogram[value as usize] = histogram[value as usize].saturating_add(1);
    }
    let threshold = histogram_quantile_u8(&histogram, crop_w * crop_h, quantile);
    let mut mask = vec![0u8; crop_w * crop_h];
    for (out, value) in mask.iter_mut().zip(blurred.iter().copied()) {
        *out = u8::from(value <= threshold);
    }
    if close_3x3 {
        mask = close_binary_mask_3x3(&mask, crop_w, crop_h);
    }

    let original_area = quad_area(&quad).max(1.0);
    let min_area = 18.0f32.max(original_area * 0.04);
    let max_area = original_area * 2.2;
    let min_overlap = 12usize.max((original_area * 0.04).round() as usize);
    let mut visited = vec![0u8; mask.len()];
    let mut stack = Vec::<usize>::new();
    let mut best_quad = None;
    let mut best_score = f32::NEG_INFINITY;

    for start in 0..mask.len() {
        if mask[start] == 0 || visited[start] != 0 {
            continue;
        }
        stack.clear();
        stack.push(start);
        visited[start] = 1;
        let mut points = Vec::<(f32, f32)>::new();
        let mut overlap = 0usize;
        while let Some(index) = stack.pop() {
            let px = index % crop_w;
            let py = index / crop_w;
            let gx = x0 + px;
            let gy = y0 + py;
            let point = (gx as f32 + 0.5, gy as f32 + 0.5);
            if point_f32_in_quad(point, quad_to_points(quad)) {
                overlap += 1;
            }
            points.push(point);

            let y_min = py.saturating_sub(1);
            let y_max = (py + 1).min(crop_h - 1);
            let x_min = px.saturating_sub(1);
            let x_max = (px + 1).min(crop_w - 1);
            for ny in y_min..=y_max {
                for nx in x_min..=x_max {
                    if nx == px && ny == py {
                        continue;
                    }
                    let next = ny * crop_w + nx;
                    if mask[next] != 0 && visited[next] == 0 {
                        visited[next] = 1;
                        stack.push(next);
                    }
                }
            }
        }

        let area = points.len() as f32;
        if area < min_area || area > max_area || overlap < min_overlap {
            continue;
        }
        let overlap_frac = overlap as f32 / original_area.max(1.0);
        for candidate in component_oriented_boxes(&points, quad) {
            let (cw, ch) = quad_bbox_size(candidate.corners);
            let min_side = (cw.min(ch) as f32).max(1.0);
            let max_side = cw.max(ch) as f32;
            if min_side < 3.0_f32.max(side * 0.20) || max_side > side * 1.8 {
                continue;
            }
            if max_side / min_side > 2.2 {
                continue;
            }
            if !quad_refine_candidate_valid_with_margin(
                quad,
                candidate,
                width,
                height,
                quad_center(&quad),
                8.0_f32.max(side * 0.14),
                16.0_f32.max(side * 0.25),
                4.0,
            ) {
                continue;
            }
            let Some(evidence) = collapsed_quad_repair_score(candidate, grid, gray, width, height)
            else {
                continue;
            };
            let score = evidence + overlap_frac * 20.0
                - quad_center_distance(candidate, quad_center(&quad)) * 0.8;
            if score > best_score {
                best_score = score;
                best_quad = Some(candidate);
            }
        }
    }

    best_quad
}

pub(crate) fn component_oriented_boxes(
    points: &[(f32, f32)],
    original: ArucoQuad,
) -> Vec<ArucoQuad> {
    let mut axes = Vec::<(f32, f32)>::with_capacity(5);
    let mut boxes = Vec::with_capacity(6);
    if let Some(candidate) = min_area_rect_for_points_f32(points) {
        boxes.push(order_quad_like(candidate, original));
    }
    for side in 0..4 {
        let a = original.corners[side];
        let b = original.corners[(side + 1) & 3];
        let dx = (i64::from(b.x) - i64::from(a.x)) as f32;
        let dy = (i64::from(b.y) - i64::from(a.y)) as f32;
        let len = (dx * dx + dy * dy).sqrt();
        if len > 1.0 {
            axes.push((dx / len, dy / len));
        }
    }
    if let Some(axis) = pca_axis_f32(points) {
        axes.push(axis);
    }

    for axis in axes {
        let candidate = oriented_box_for_axis_f32(points, axis);
        let ordered = order_quad_like(candidate, original);
        if !boxes
            .iter()
            .any(|existing| point_quad_i_avg_corner_dist2(existing.corners, ordered.corners) < 1.0)
        {
            boxes.push(ordered);
        }
    }
    boxes
}

pub(crate) fn order_quad_like(points: [(f32, f32); 4], original: ArucoQuad) -> ArucoQuad {
    let original_points = quad_to_points(original);
    let original_sign = eidos_geometry::signed_area2_points_f32(original_points).signum();
    let mut best = points;
    let mut best_score = f32::INFINITY;
    for flip in 0..2 {
        let mut seq = points;
        if flip == 1 {
            seq.swap(1, 3);
        }
        for shift in 0..4 {
            let candidate = [
                seq[shift],
                seq[(shift + 1) & 3],
                seq[(shift + 2) & 3],
                seq[(shift + 3) & 3],
            ];
            let sign_penalty =
                if eidos_geometry::signed_area2_points_f32(candidate).signum() == original_sign {
                    0.0
                } else {
                    10_000.0
                };
            let score = sign_penalty
                + (0..4)
                    .map(|index| point_distance_f32(candidate[index], original_points[index]))
                    .sum::<f32>();
            if score < best_score {
                best_score = score;
                best = candidate;
            }
        }
    }
    points_to_quad(best)
}

pub(crate) fn quad_refine_candidate_valid_with_margin(
    original: ArucoQuad,
    candidate: ArucoQuad,
    width: usize,
    height: usize,
    original_center: (f32, f32),
    max_center_move: f32,
    max_corner_move: f32,
    frame_margin: f32,
) -> bool {
    if width == 0 || height == 0 || quad_area(&candidate) < 16.0 {
        return false;
    }
    let max_x = width.saturating_sub(1) as f32 + frame_margin;
    let max_y = height.saturating_sub(1) as f32 + frame_margin;
    if candidate.corners.iter().any(|point| {
        (point.x as f32) < -frame_margin
            || (point.y as f32) < -frame_margin
            || (point.x as f32) > max_x
            || (point.y as f32) > max_y
    }) {
        return false;
    }
    if quad_center_distance(candidate, original_center) > max_center_move {
        return false;
    }
    for index in 0..4 {
        if point_distance(original.corners[index], candidate.corners[index]) > max_corner_move {
            return false;
        }
    }
    true
}

pub(crate) fn max_quad_side_length(quad: ArucoQuad) -> f32 {
    point_quad_i_max_side_length(quad.corners)
}

pub(crate) fn refine_detection_edges_if_enabled(
    frame: &FrameLease,
    detections: &mut ArucoDetections,
    width: usize,
    height: usize,
    config: &LiveEdgeRefineConfig,
) -> Result<usize, Box<dyn std::error::Error>> {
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

    let dictionary = config
        .grid_guard
        .then(|| dictionary(ArucoDictionaryKind::AprilTag16h5));
    let mut changed = 0usize;
    for detection in &mut detections.items {
        let original = detection.quad;
        let grid = dictionary.and_then(|dictionary| {
            BitGrid::from_marker(dictionary, detection.id, detection.rotation)
        });
        let refined = if config.use_side_offsets {
            refine_quad_side_offsets_from_gray_with_config(
                detection.quad,
                gray,
                width,
                height,
                config,
            )
        } else {
            refine_quad_edges_from_gray(detection.quad, gray, width, height)
        };
        if let Some(refined) = refined {
            detection.quad = refined;
        }
        if config.use_local_corners
            && let Some(refined) =
                refine_quad_corners_local_from_gray(detection.quad, gray, width, height)
        {
            detection.quad = refined;
        }
        if detection.quad.corners != original.corners && config.grid_guard {
            let Some(grid) = grid.as_ref() else {
                detection.quad = original;
                continue;
            };
            let Some(original_score) = quad_grid_score(original, grid, gray, width, height) else {
                detection.quad = original;
                continue;
            };
            let Some(refined_score) = quad_grid_score(detection.quad, grid, gray, width, height)
            else {
                detection.quad = original;
                continue;
            };
            if refined_score < original_score + config.grid_guard_min_gain {
                detection.quad = original;
                continue;
            }
        }
        if detection.quad.corners != original.corners
            && config.max_uneven_corner_move > 0.0
            && quad_max_uneven_corner_move(original, detection.quad) > config.max_uneven_corner_move
        {
            detection.quad = original;
            continue;
        }
        if detection.quad.corners != original.corners {
            changed += 1;
        }
    }
    Ok(changed)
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
