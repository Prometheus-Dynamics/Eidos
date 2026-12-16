use crate::{ArucoQuad, DictionaryLookupTable};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_geometry::point_quad_i_sample_bilinear;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DetectionGridEvidenceScore {
    pub total_correct: u8,
    pub border_correct: u8,
    pub p10_margin2: i16,
    pub median_margin2: i16,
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
    const INV_6: f32 = 1.0 / 6.0;
    for gy in 0..6 {
        let v = (gy as f32 + 0.5) * INV_6;
        for gx in 0..6 {
            let u = (gx as f32 + 0.5) * INV_6;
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
