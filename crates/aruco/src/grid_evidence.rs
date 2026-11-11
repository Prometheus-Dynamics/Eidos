use crate::{
    ArucoDetection2d, ArucoQuad, DictionaryLookupTable,
    geometry::{quad_area, quad_center},
};
use eidos_geometry::{
    point_quad_i_bbox_area, point_quad_i_bounding_size, point_quad_i_bounds,
    point_quad_i_diagonal_ratio, point_quad_i_sample_bilinear,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DetectionGridEvidenceScore {
    pub total_correct: u8,
    pub border_correct: u8,
    pub p10_margin2: i16,
    pub median_margin2: i16,
}

#[derive(Clone, Copy, Debug)]
pub struct FastFalsePositiveGateConfig {
    pub min_poly_area: f32,
    pub right_edge_partial_margin: i32,
    pub reject_narrow_top_partial: bool,
    pub narrow_top_partial_margin: i32,
    pub narrow_top_partial_max_center_frac: f32,
    pub narrow_top_partial_min_aspect: f32,
    pub narrow_top_partial_max_poly_area: f32,
    pub narrow_top_partial_max_bbox_area: f32,
    pub sliver_grid_evidence_gate: bool,
    pub sliver_grid_min_diag_ratio: f32,
    pub sliver_grid_min_bbox_area: f32,
    pub sliver_grid_max_bbox_area: f32,
    pub sliver_grid_min_total: usize,
    pub sliver_grid_min_border: usize,
    pub sliver_grid_min_p10_margin2: i16,
    pub sliver_grid_min_median_margin2: i16,
}

pub fn fast_fp_expected_grid_evidence_is_weak(
    data: &[u8],
    width: usize,
    height: usize,
    quad: ArucoQuad,
    id: u32,
    rotation: u8,
    lookup: &DictionaryLookupTable,
) -> bool {
    let Some(marker_bytes) = lookup_marker_bytes(lookup, id, rotation) else {
        return false;
    };

    let Some(samples) = sample_detection_grid(data, width, height, quad) else {
        return false;
    };
    let Some(evidence) = split_grid_evidence(samples.payload, samples.border, marker_bytes) else {
        return false;
    };

    let threshold = (evidence.dark_median as f32 + evidence.white_median as f32) * 0.5;
    let mut payload_correct = 0usize;
    let mut border_correct = 0usize;
    let mut margins = [0f32; 36];
    let mut margin_count = 0usize;

    for (index, value) in samples.payload.iter().copied().enumerate() {
        let is_white = marker_bit(marker_bytes, index);
        let value = value as f32;
        if (value >= threshold) == is_white {
            payload_correct += 1;
        }
        margins[margin_count] = if is_white {
            value - threshold
        } else {
            threshold - value
        };
        margin_count += 1;
    }
    for value in samples.border {
        let margin = threshold - value as f32;
        if margin > 0.0 {
            border_correct += 1;
        }
        margins[margin_count] = margin;
        margin_count += 1;
    }
    margins[..margin_count].sort_by(|a, b| a.total_cmp(b));
    let p10_margin = margins[3.min(margin_count.saturating_sub(1))];
    payload_correct + border_correct < 32 || border_correct < 18 || p10_margin < 0.0
}

pub fn fast_false_positive_gate_rejects_detection(
    data: &[u8],
    width: usize,
    height: usize,
    quad: ArucoQuad,
    id: u32,
    rotation: u8,
    hamming_distance: u8,
    lookup: &DictionaryLookupTable,
    config: &FastFalsePositiveGateConfig,
) -> bool {
    let diag_ratio = point_quad_i_diagonal_ratio(quad.corners);
    let bbox_area = point_quad_i_bbox_area(quad.corners);
    let frame_area = width.saturating_mul(height) as f32;
    let sliver_like = diag_ratio > 2.2;
    let huge_like = bbox_area > 50_000.0 || bbox_area > frame_area * 0.12;
    let enormous_like = bbox_area > frame_area * 0.30;
    let (_min_x, min_y, max_x, max_y) = point_quad_i_bounds(quad.corners);
    let (center_x, center_y) = quad_center(&quad);
    let quad_poly_area = quad_area(&quad);
    let (bbox_w, bbox_h) = point_quad_i_bounding_size(quad.corners);
    let bbox_aspect = bbox_w.max(bbox_h) as f32 / bbox_w.min(bbox_h).max(1) as f32;
    if quad_poly_area < config.min_poly_area {
        return true;
    }
    let clipped_top_partial =
        min_y <= 1 && center_y < height as f32 * 0.045 && bbox_area < 12_000.0;
    let clipped_bottom_partial =
        max_y >= height as i32 - 4 && center_y > height as f32 * 0.94 && bbox_area < 12_000.0;
    if clipped_top_partial || clipped_bottom_partial {
        return true;
    }
    let clipped_right_partial = max_x >= width as i32 - config.right_edge_partial_margin
        && center_x > width as f32 * 0.94
        && min_y > height as i32 / 4
        && max_y < (height as i32 * 3) / 4
        && quad_poly_area < 9_000.0
        && bbox_area < 12_000.0;
    if clipped_right_partial {
        return true;
    }
    if config.reject_narrow_top_partial
        && min_y <= config.narrow_top_partial_margin
        && center_y < height as f32 * config.narrow_top_partial_max_center_frac
        && bbox_aspect >= config.narrow_top_partial_min_aspect
        && quad_poly_area <= config.narrow_top_partial_max_poly_area
        && bbox_area <= config.narrow_top_partial_max_bbox_area
    {
        return true;
    }
    let bottom_edge_skew_like =
        center_y > height as f32 * 0.92 && diag_ratio > 1.20 && bbox_area < 12_000.0;
    if bottom_edge_skew_like {
        return true;
    }

    if hamming_distance > 0 {
        if quad_poly_area < 1_000.0 {
            return true;
        }
        if !fast_fp_hamming_corrected_grid_evidence_passes(
            data, width, height, quad, id, rotation, lookup,
        ) {
            return true;
        }
    }
    if config.sliver_grid_evidence_gate
        && diag_ratio >= config.sliver_grid_min_diag_ratio
        && bbox_area >= config.sliver_grid_min_bbox_area
        && bbox_area <= config.sliver_grid_max_bbox_area
    {
        let score = detection_grid_evidence_score(data, width, height, quad, id, rotation, lookup);
        if !detection_grid_evidence_gate_passes(
            score,
            config.sliver_grid_min_total,
            config.sliver_grid_min_border,
            config.sliver_grid_min_p10_margin2,
            config.sliver_grid_min_median_margin2,
        ) {
            return true;
        }
    }
    if !sliver_like && !huge_like {
        return false;
    }

    let outer_delta = fast_fp_outer_border_delta(data, width, height, quad);
    if sliver_like && outer_delta < 16.0 {
        return true;
    }

    if huge_like {
        let weak_grid =
            fast_fp_expected_grid_evidence_is_weak(data, width, height, quad, id, rotation, lookup);
        return weak_grid && (outer_delta < 40.0 || enormous_like);
    }

    false
}

pub fn fast_fp_hamming_corrected_grid_evidence_passes(
    data: &[u8],
    width: usize,
    height: usize,
    quad: ArucoQuad,
    id: u32,
    rotation: u8,
    lookup: &DictionaryLookupTable,
) -> bool {
    let Some(marker_bytes) = lookup_marker_bytes(lookup, id, rotation) else {
        return true;
    };

    let Some(samples) = sample_detection_grid(data, width, height, quad) else {
        return true;
    };
    let Some(evidence) = split_grid_evidence(samples.payload, samples.border, marker_bytes) else {
        return true;
    };

    let threshold = (evidence.dark_median as f32 + evidence.white_median as f32) * 0.5;
    let mut payload_correct = 0usize;
    for (index, value) in samples.payload.iter().copied().enumerate() {
        let is_white = marker_bit(marker_bytes, index);
        let value = value as f32;
        if (value >= threshold) == is_white {
            payload_correct += 1;
        }
    }

    let mut border_correct = 0usize;
    for value in samples.border {
        if (value as f32) < threshold {
            border_correct += 1;
        }
    }

    payload_correct >= 14 && border_correct >= 14
}

pub fn lookup_marker_bytes(
    lookup: &DictionaryLookupTable,
    id: u32,
    rotation: u8,
) -> Option<[u8; 7]> {
    let rotation_index = usize::from(rotation);
    if rotation_index < 4 {
        let direct_index = (id as usize)
            .saturating_mul(4)
            .saturating_add(rotation_index);
        if let Some(entry) = lookup.entries.get(direct_index)
            && entry.id == id
            && entry.rotation == rotation
        {
            return Some(entry.bytes);
        }
    }
    lookup
        .entries
        .iter()
        .find(|entry| entry.id == id && entry.rotation == rotation)
        .map(|entry| entry.bytes)
}

pub fn marker_bit(marker_bytes: [u8; 7], index: usize) -> bool {
    marker_bytes[index / 8] & (1 << (7 - (index % 8))) != 0
}

pub fn detection_grid_evidence_score(
    data: &[u8],
    width: usize,
    height: usize,
    quad: ArucoQuad,
    id: u32,
    rotation: u8,
    lookup: &DictionaryLookupTable,
) -> DetectionGridEvidenceScore {
    let Some(marker_bytes) = lookup_marker_bytes(lookup, id, rotation) else {
        return DetectionGridEvidenceScore::default();
    };

    let Some(samples) = sample_detection_grid(data, width, height, quad) else {
        return DetectionGridEvidenceScore::default();
    };
    let Some(evidence) = split_grid_evidence(samples.payload, samples.border, marker_bytes) else {
        return DetectionGridEvidenceScore::default();
    };

    let threshold2 = i16::from(evidence.dark_median) + i16::from(evidence.white_median);
    let mut payload_correct = 0u8;
    let mut border_correct = 0u8;
    let mut margins2 = [0i16; 36];
    let mut margin_count = 0usize;

    for (index, value) in samples.payload.iter().copied().enumerate() {
        let value2 = i16::from(value) * 2;
        let is_white = marker_bit(marker_bytes, index);
        if (value2 >= threshold2) == is_white {
            payload_correct = payload_correct.saturating_add(1);
        }
        margins2[margin_count] = if is_white {
            value2 - threshold2
        } else {
            threshold2 - value2
        };
        margin_count += 1;
    }
    for value in samples.border {
        let margin2 = threshold2 - i16::from(value) * 2;
        if margin2 > 0 {
            border_correct = border_correct.saturating_add(1);
        }
        margins2[margin_count] = margin2;
        margin_count += 1;
    }

    let p10_index = 3.min(margin_count.saturating_sub(1));
    let median_index = margin_count / 2;
    let (p10_margin2, median_margin2) =
        grid_evidence_two_order_stats_i16(&mut margins2[..margin_count], p10_index, median_index);
    DetectionGridEvidenceScore {
        total_correct: payload_correct.saturating_add(border_correct),
        border_correct,
        p10_margin2,
        median_margin2,
    }
}

pub fn detection_grid_evidence_prefer(
    candidate: ArucoDetection2d,
    candidate_score: DetectionGridEvidenceScore,
    existing: ArucoDetection2d,
    existing_score: DetectionGridEvidenceScore,
) -> bool {
    if candidate.hamming_distance != existing.hamming_distance {
        return candidate.hamming_distance < existing.hamming_distance;
    }
    let candidate_rank = (
        candidate_score.total_correct,
        candidate_score.border_correct,
        candidate_score.p10_margin2,
        candidate_score.median_margin2,
    );
    let existing_rank = (
        existing_score.total_correct,
        existing_score.border_correct,
        existing_score.p10_margin2,
        existing_score.median_margin2,
    );
    candidate_rank > existing_rank
}

pub fn detection_grid_evidence_gate_passes(
    score: DetectionGridEvidenceScore,
    min_total: usize,
    min_border: usize,
    min_p10_margin2: i16,
    min_median_margin2: i16,
) -> bool {
    usize::from(score.total_correct) >= min_total
        && usize::from(score.border_correct) >= min_border
        && score.p10_margin2 >= min_p10_margin2
        && score.median_margin2 >= min_median_margin2
}

pub fn detection_grid_evidence_weak_rejects(
    score: DetectionGridEvidenceScore,
    max_total: usize,
    max_border: usize,
    min_p10_margin2: i16,
) -> bool {
    usize::from(score.total_correct) <= max_total
        && usize::from(score.border_correct) <= max_border
        && score.p10_margin2 < min_p10_margin2
}

pub fn detection_border_contrast_passes(
    data: &[u8],
    width: usize,
    height: usize,
    quad: ArucoQuad,
    min_delta: i16,
) -> bool {
    let Some(samples) = sample_detection_grid(data, width, height, quad) else {
        return false;
    };
    let border_sum = samples
        .border
        .iter()
        .fold(0u32, |sum, value| sum + u32::from(*value));
    let bright_mean = top4_mean_u8(&samples.payload) as i16;
    let border_mean = (border_sum / samples.border.len() as u32) as i16;
    bright_mean - border_mean >= min_delta
}

pub fn detection_outer_border_contrast_passes(
    data: &[u8],
    width: usize,
    height: usize,
    quad: ArucoQuad,
    min_delta: i16,
) -> bool {
    fast_fp_outer_border_delta(data, width, height, quad) >= f32::from(min_delta)
}

pub fn fast_fp_outer_border_delta(
    data: &[u8],
    width: usize,
    height: usize,
    quad: ArucoQuad,
) -> f32 {
    const GRID: f32 = 6.0;
    const SAMPLES_PER_SIDE: usize = 4;
    if width == 0 || height == 0 || data.len() < width.saturating_mul(height) {
        return 0.0;
    }

    let border_offset = 0.5 / GRID;
    let outside_offset = -0.5 / GRID;
    let far_offset = 1.0 - outside_offset;
    let near_far = 1.0 - border_offset;
    let mut border_sum = 0u32;
    let mut outside_sum = 0u32;
    let mut count = 0u32;

    for index in 0..SAMPLES_PER_SIDE {
        let t = (index as f32 + 1.5) / GRID;
        let sample_pairs = [
            ((t, border_offset), (t, outside_offset)),
            ((t, near_far), (t, far_offset)),
            ((border_offset, t), (outside_offset, t)),
            ((near_far, t), (far_offset, t)),
        ];
        for (border_uv, outside_uv) in sample_pairs {
            let border_point = point_quad_i_sample_bilinear(quad.corners, border_uv.0, border_uv.1);
            let outside_point =
                point_quad_i_sample_bilinear(quad.corners, outside_uv.0, outside_uv.1);
            border_sum += u32::from(mean3x3_clamped_u8(
                data,
                width,
                height,
                border_point.x.round() as i32,
                border_point.y.round() as i32,
            ));
            outside_sum += u32::from(mean3x3_clamped_u8(
                data,
                width,
                height,
                outside_point.x.round() as i32,
                outside_point.y.round() as i32,
            ));
            count += 1;
        }
    }

    if count == 0 {
        return 0.0;
    }
    outside_sum as f32 / count as f32 - border_sum as f32 / count as f32
}

pub fn near_frame_partial_rejects_detection(
    width: usize,
    height: usize,
    quad: ArucoQuad,
    margin: i32,
    max_area: f32,
    left_diag_ratio: f32,
    top_diag_ratio: f32,
    top_bbox_aspect_ratio: f32,
) -> bool {
    if margin < 0 {
        return false;
    }
    let (min_x, min_y, max_x, max_y) = point_quad_i_bounds(quad.corners);
    let (center_x, center_y) = quad_center(&quad);
    let bbox_area = point_quad_i_bbox_area(quad.corners);
    if bbox_area > max_area {
        return false;
    }
    let bbox_w = max_x.saturating_sub(min_x).max(1) as f32;
    let bbox_h = max_y.saturating_sub(min_y).max(1) as f32;
    let bbox_aspect = bbox_w.max(bbox_h) / bbox_w.min(bbox_h).max(1.0);
    let diag_ratio = point_quad_i_diagonal_ratio(quad.corners);
    let max_frame_x = width.saturating_sub(1) as i32;
    let max_frame_y = height.saturating_sub(1) as i32;
    let near_top = min_y <= margin
        && center_y < height as f32 * 0.10
        && (diag_ratio >= top_diag_ratio
            || (top_bbox_aspect_ratio > 0.0 && bbox_aspect >= top_bbox_aspect_ratio));
    let near_bottom = max_y >= max_frame_y.saturating_sub(margin)
        && center_y > height as f32 * 0.90
        && (diag_ratio >= top_diag_ratio
            || (top_bbox_aspect_ratio > 0.0 && bbox_aspect >= top_bbox_aspect_ratio));
    let near_right = max_x >= max_frame_x.saturating_sub(margin) && center_x > width as f32 * 0.90;
    let near_left_skew =
        min_x <= margin && center_x < width as f32 * 0.14 && diag_ratio >= left_diag_ratio;
    near_top || near_bottom || near_right || near_left_skew
}

pub fn mean3x3_clamped_u8(data: &[u8], width: usize, height: usize, sx: i32, sy: i32) -> u8 {
    let max_x = width.saturating_sub(1) as i32;
    let max_y = height.saturating_sub(1) as i32;
    let x0 = sx.saturating_sub(1).clamp(0, max_x) as usize;
    let x1 = sx.clamp(0, max_x) as usize;
    let x2 = sx.saturating_add(1).clamp(0, max_x) as usize;
    let y0 = sy.saturating_sub(1).clamp(0, max_y) as usize * width;
    let y1 = sy.clamp(0, max_y) as usize * width;
    let y2 = sy.saturating_add(1).clamp(0, max_y) as usize * width;
    let sum = u16::from(data[y0 + x0])
        + u16::from(data[y0 + x1])
        + u16::from(data[y0 + x2])
        + u16::from(data[y1 + x0])
        + u16::from(data[y1 + x1])
        + u16::from(data[y1 + x2])
        + u16::from(data[y2 + x0])
        + u16::from(data[y2 + x1])
        + u16::from(data[y2 + x2]);
    ((sum + 4) / 9) as u8
}

struct DetectionGridSamples {
    border: [u8; 20],
    payload: [u8; 16],
}

struct SplitGridEvidence {
    dark_median: u8,
    white_median: u8,
}

fn sample_detection_grid(
    data: &[u8],
    width: usize,
    height: usize,
    quad: ArucoQuad,
) -> Option<DetectionGridSamples> {
    if width == 0 || height == 0 || data.len() < width.saturating_mul(height) {
        return None;
    }
    let mut border = [0u8; 20];
    let mut border_count = 0usize;
    let mut payload = [0u8; 16];
    let mut payload_count = 0usize;
    for gy in 0..6 {
        let v = (gy as f32 + 0.5) / 6.0;
        for gx in 0..6 {
            let u = (gx as f32 + 0.5) / 6.0;
            let point = point_quad_i_sample_bilinear(quad.corners, u, v);
            let value = mean3x3_clamped_u8(
                data,
                width,
                height,
                point.x.round() as i32,
                point.y.round() as i32,
            );
            if gx == 0 || gy == 0 || gx == 5 || gy == 5 {
                border[border_count] = value;
                border_count += 1;
            } else {
                payload[payload_count] = value;
                payload_count += 1;
            }
        }
    }
    (border_count == 20 && payload_count == 16).then_some(DetectionGridSamples { border, payload })
}

fn split_grid_evidence(
    payload_values: [u8; 16],
    border_values: [u8; 20],
    marker_bytes: [u8; 7],
) -> Option<SplitGridEvidence> {
    let mut dark_values = [0u8; 36];
    let mut dark_count = 0usize;
    let mut white_values = [0u8; 16];
    let mut white_count = 0usize;
    for (index, value) in payload_values.iter().copied().enumerate() {
        if marker_bit(marker_bytes, index) {
            white_values[white_count] = value;
            white_count += 1;
        } else {
            dark_values[dark_count] = value;
            dark_count += 1;
        }
    }
    for value in border_values {
        dark_values[dark_count] = value;
        dark_count += 1;
    }
    if dark_count == 0 || white_count == 0 {
        return None;
    }
    let dark_median = grid_evidence_order_stat_u8(&mut dark_values[..dark_count], dark_count / 2);
    let white_median =
        grid_evidence_order_stat_u8(&mut white_values[..white_count], white_count / 2);
    Some(SplitGridEvidence {
        dark_median,
        white_median,
    })
}

#[inline(always)]
fn top4_mean_u8(values: &[u8]) -> u8 {
    let mut top0 = 0u8;
    let mut top1 = 0u8;
    let mut top2 = 0u8;
    let mut top3 = 0u8;
    let mut count = 0usize;
    for value in values.iter().copied() {
        count += 1;
        if value > top3 {
            if value > top2 {
                if value > top1 {
                    if value > top0 {
                        top3 = top2;
                        top2 = top1;
                        top1 = top0;
                        top0 = value;
                    } else {
                        top3 = top2;
                        top2 = top1;
                        top1 = value;
                    }
                } else {
                    top3 = top2;
                    top2 = value;
                }
            } else {
                top3 = value;
            }
        }
    }
    let used = count.min(4);
    if used == 0 {
        return 0;
    }
    let sum = match used {
        1 => u32::from(top0),
        2 => u32::from(top0) + u32::from(top1),
        3 => u32::from(top0) + u32::from(top1) + u32::from(top2),
        _ => u32::from(top0) + u32::from(top1) + u32::from(top2) + u32::from(top3),
    };
    (sum / used as u32) as u8
}

#[inline(always)]
fn grid_evidence_order_stat_u8(values: &mut [u8], index: usize) -> u8 {
    *values.select_nth_unstable(index).1
}

#[inline(always)]
fn grid_evidence_two_order_stats_i16(values: &mut [i16], a: usize, b: usize) -> (i16, i16) {
    if a == b {
        let value = *values.select_nth_unstable(a).1;
        return (value, value);
    }
    if a < b {
        let a_value = *values.select_nth_unstable(a).1;
        let b_value = *values[a + 1..].select_nth_unstable(b - a - 1).1;
        (a_value, b_value)
    } else {
        let b_value = *values.select_nth_unstable(b).1;
        let a_value = *values[b + 1..].select_nth_unstable(a - b - 1).1;
        (a_value, b_value)
    }
}
