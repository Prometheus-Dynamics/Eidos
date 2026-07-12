use crate::{
    ArucoQuad, DictionaryLookupTable, lookup_marker_bytes, marker_bit, mean3x3_clamped_u8,
};
use eidos_geometry::point_quad_i_sample_bilinear;

pub fn variant_grid_evidence_passes(
    data: &[u8],
    width: usize,
    height: usize,
    quad: ArucoQuad,
    id: u32,
    rotation: u8,
    lookup: &DictionaryLookupTable,
    min_total: usize,
    min_border: usize,
) -> bool {
    if lookup.marker_size != 4 {
        return true;
    }
    let Some(marker_bytes) = lookup_marker_bytes(lookup, id, rotation) else {
        return true;
    };

    let mut border_values = [0u8; 20];
    let mut border_count = 0usize;
    let mut payload_values = [0u8; 16];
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
                border_values[border_count] = value;
                border_count += 1;
            } else {
                payload_values[payload_count] = value;
                payload_count += 1;
            }
        }
    }
    if border_count != 20 || payload_count != 16 {
        return true;
    }

    let mut dark_values = [0u8; 36];
    let mut dark_count = 0usize;
    let mut white_values = [0u8; 16];
    let mut white_count = 0usize;
    for (index, value) in payload_values
        .iter()
        .copied()
        .enumerate()
        .take(payload_count)
    {
        if marker_bit(marker_bytes, index) {
            white_values[white_count] = value;
            white_count += 1;
        } else {
            dark_values[dark_count] = value;
            dark_count += 1;
        }
    }
    for value in border_values[..border_count].iter().copied() {
        dark_values[dark_count] = value;
        dark_count += 1;
    }
    if dark_count == 0 || white_count == 0 {
        return true;
    }

    dark_values[..dark_count].sort_unstable();
    white_values[..white_count].sort_unstable();
    let threshold =
        (dark_values[dark_count / 2] as f32 + white_values[white_count / 2] as f32) * 0.5;

    let mut payload_correct = 0usize;
    for (index, value) in payload_values
        .iter()
        .copied()
        .enumerate()
        .take(payload_count)
    {
        let is_white = marker_bit(marker_bytes, index);
        let value = value as f32;
        if (value >= threshold) == is_white {
            payload_correct += 1;
        }
    }

    let mut border_correct = 0usize;
    for value in border_values[..border_count].iter().copied() {
        if (value as f32) < threshold {
            border_correct += 1;
        }
    }

    payload_correct + border_correct >= min_total && border_correct >= min_border
}
