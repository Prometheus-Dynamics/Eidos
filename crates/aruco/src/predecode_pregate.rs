use crate::{ArucoDictionaryKind, ArucoQuad, DictionaryLookupTable, dictionary};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum PredecodeGridPregateOutcome {
    Passed,
    Invalid,
    Range,
    Delta,
    Point,
}

pub fn predecode_quad_grid_pregate_passes(
    data: &[u8],
    width: usize,
    height: usize,
    quad: ArucoQuad,
    min_delta: i16,
    min_range: i16,
    point_exact: bool,
    point_max_hamming: i16,
    dictionary_key_bits16: &[u64; 1024],
    dictionary_min_hamming16: &[u8; 65536],
) -> bool {
    predecode_quad_grid_pregate_outcome(
        data,
        width,
        height,
        quad,
        min_delta,
        min_range,
        point_exact,
        point_max_hamming,
        dictionary_key_bits16,
        dictionary_min_hamming16,
    ) == PredecodeGridPregateOutcome::Passed
}

pub(crate) fn predecode_quad_grid_pregate_outcome(
    data: &[u8],
    width: usize,
    height: usize,
    quad: ArucoQuad,
    min_delta: i16,
    min_range: i16,
    point_exact: bool,
    point_max_hamming: i16,
    dictionary_key_bits16: &[u64; 1024],
    dictionary_min_hamming16: &[u8; 65536],
) -> PredecodeGridPregateOutcome {
    const GRID: usize = 6;
    const PAYLOAD: usize = 16;
    if width == 0 || height == 0 || data.len() < width.saturating_mul(height) {
        return PredecodeGridPregateOutcome::Invalid;
    }
    let mut payload = [0u8; PAYLOAD];
    let mut payload_count = 0usize;
    let mut payload_min = u8::MAX;
    let mut payload_max = u8::MIN;
    let max_x = width.saturating_sub(1) as i32;
    let max_y = height.saturating_sub(1) as i32;
    let p00 = quad.corners[0];
    let p10 = quad.corners[1];
    let p11 = quad.corners[2];
    let p01 = quad.corners[3];
    let p00x = p00.x as f32;
    let p00y = p00.y as f32;
    let p10x = p10.x as f32;
    let p10y = p10.y as f32;
    let p11x = p11.x as f32;
    let p11y = p11.y as f32;
    let p01x = p01.x as f32;
    let p01y = p01.y as f32;
    let inv_grid = 1.0f32 / GRID as f32;

    for gy in 1..GRID - 1 {
        let v = (gy as f32 + 0.5) * inv_grid;
        let left_x = p00x + (p01x - p00x) * v;
        let left_y = p00y + (p01y - p00y) * v;
        let right_x = p10x + (p11x - p10x) * v;
        let right_y = p10y + (p11y - p10y) * v;
        let step_x = (right_x - left_x) * inv_grid;
        let step_y = (right_y - left_y) * inv_grid;
        for gx in 1..GRID - 1 {
            let sx = left_x + step_x * (gx as f32 + 0.5);
            let sy = left_y + step_y * (gx as f32 + 0.5);
            let x = (sx.round() as i32).clamp(0, max_x) as usize;
            let y = (sy.round() as i32).clamp(0, max_y) as usize;
            let value = data[y * width + x];
            if payload_count < PAYLOAD {
                payload[payload_count] = value;
                payload_count += 1;
                payload_min = payload_min.min(value);
                payload_max = payload_max.max(value);
            }
        }
    }

    if payload_count == 0 {
        return PredecodeGridPregateOutcome::Invalid;
    }
    if min_range > 0 && i16::from(payload_max).saturating_sub(i16::from(payload_min)) < min_range {
        return PredecodeGridPregateOutcome::Range;
    }
    if predecode_point_pregate_enabled(point_exact, point_max_hamming)
        && !point_pregate_payload_matches_apriltag16h5(
            &payload[..payload_count],
            point_exact,
            point_max_hamming,
            dictionary_key_bits16,
            dictionary_min_hamming16,
        )
    {
        return PredecodeGridPregateOutcome::Point;
    }
    if min_delta <= 0 {
        return PredecodeGridPregateOutcome::Passed;
    }

    let mut border_sum = 0u32;
    let mut border_count = 0u32;
    for gy in 0..GRID {
        let v = (gy as f32 + 0.5) * inv_grid;
        let left_x = p00x + (p01x - p00x) * v;
        let left_y = p00y + (p01y - p00y) * v;
        let right_x = p10x + (p11x - p10x) * v;
        let right_y = p10y + (p11y - p10y) * v;
        let step_x = (right_x - left_x) * inv_grid;
        let step_y = (right_y - left_y) * inv_grid;
        let mut sx = left_x + step_x * 0.5;
        let mut sy = left_y + step_y * 0.5;
        for gx in 0..GRID {
            if gx == 0 || gy == 0 || gx + 1 == GRID || gy + 1 == GRID {
                let x = (sx.round() as i32).clamp(0, max_x) as usize;
                let y = (sy.round() as i32).clamp(0, max_y) as usize;
                border_sum += u32::from(data[y * width + x]);
                border_count += 1;
            }
            sx += step_x;
            sy += step_y;
        }
    }

    if border_count == 0 {
        return PredecodeGridPregateOutcome::Invalid;
    }

    let bright_mean = top4_mean_u8(&payload[..payload_count]) as i16;
    let border_mean = (border_sum / border_count) as i16;
    if bright_mean - border_mean < min_delta {
        return PredecodeGridPregateOutcome::Delta;
    }
    PredecodeGridPregateOutcome::Passed
}

pub fn predecode_quad_point_pregate_passes(
    data: &[u8],
    width: usize,
    height: usize,
    quad: ArucoQuad,
    point_exact: bool,
    point_max_hamming: i16,
    dictionary_key_bits16: &[u64; 1024],
    dictionary_min_hamming16: &[u8; 65536],
) -> bool {
    const GRID: usize = 6;
    const PAYLOAD: usize = 16;
    if width == 0 || height == 0 || data.len() < width.saturating_mul(height) {
        return false;
    }
    let max_x = width.saturating_sub(1) as i32;
    let max_y = height.saturating_sub(1) as i32;
    let p00 = quad.corners[0];
    let p10 = quad.corners[1];
    let p11 = quad.corners[2];
    let p01 = quad.corners[3];
    let p00x = p00.x as f32;
    let p00y = p00.y as f32;
    let p10x = p10.x as f32;
    let p10y = p10.y as f32;
    let p11x = p11.x as f32;
    let p11y = p11.y as f32;
    let p01x = p01.x as f32;
    let p01y = p01.y as f32;
    let inv_grid = 1.0f32 / GRID as f32;
    let mut payload = [0u8; PAYLOAD];
    let mut payload_count = 0usize;

    for gy in 1..GRID - 1 {
        let v = (gy as f32 + 0.5) * inv_grid;
        let left_x = p00x + (p01x - p00x) * v;
        let left_y = p00y + (p01y - p00y) * v;
        let right_x = p10x + (p11x - p10x) * v;
        let right_y = p10y + (p11y - p10y) * v;
        let step_x = (right_x - left_x) * inv_grid;
        let step_y = (right_y - left_y) * inv_grid;
        for gx in 1..GRID - 1 {
            let sx = left_x + step_x * (gx as f32 + 0.5);
            let sy = left_y + step_y * (gx as f32 + 0.5);
            let x = (sx.round() as i32).clamp(0, max_x) as usize;
            let y = (sy.round() as i32).clamp(0, max_y) as usize;
            payload[payload_count] = data[y * width + x];
            payload_count += 1;
        }
    }

    point_pregate_payload_matches_apriltag16h5(
        &payload[..payload_count],
        point_exact,
        point_max_hamming,
        dictionary_key_bits16,
        dictionary_min_hamming16,
    )
}

pub fn predecode_grid_pregate_enabled(min_delta: i16, min_range: i16) -> bool {
    min_delta > 0 || min_range > 0
}

pub fn predecode_point_pregate_enabled(point_exact: bool, point_max_hamming: i16) -> bool {
    point_exact || point_max_hamming >= 0
}

pub fn build_dictionary_key_bits16(lookup: &DictionaryLookupTable) -> [u64; 1024] {
    let mut bits = [0u64; 1024];
    if lookup.marker_size != 4 || lookup.byte_count != 2 {
        return bits;
    }
    for entry in &lookup.entries {
        let key = (u16::from(entry.bytes[0]) << 8) | u16::from(entry.bytes[1]);
        bits[(key as usize) >> 6] |= 1u64 << (usize::from(key) & 63);
    }
    bits
}

pub fn build_dictionary_min_hamming16(lookup: &DictionaryLookupTable) -> Box<[u8; 65536]> {
    let mut distances = Box::new([u8::MAX; 65536]);
    if lookup.marker_size != 4 || lookup.byte_count != 2 {
        return distances;
    }
    let mut keys = Vec::with_capacity(lookup.entries.len());
    for entry in &lookup.entries {
        keys.push((u16::from(entry.bytes[0]) << 8) | u16::from(entry.bytes[1]));
    }
    for (candidate, distance) in distances.iter_mut().enumerate() {
        let candidate = candidate as u16;
        let mut best = u8::MAX;
        for key in &keys {
            best = best.min((candidate ^ *key).count_ones() as u8);
            if best == 0 {
                break;
            }
        }
        *distance = best;
    }
    distances
}

pub fn apriltag16h5_predecode_tables() -> &'static ([u64; 1024], Box<[u8; 65536]>) {
    static TABLES: std::sync::OnceLock<([u64; 1024], Box<[u8; 65536]>)> =
        std::sync::OnceLock::new();
    TABLES.get_or_init(|| {
        let dictionary = dictionary(ArucoDictionaryKind::AprilTag16h5);
        let lookup = dictionary.compact_lookup_table();
        (
            build_dictionary_key_bits16(&lookup),
            build_dictionary_min_hamming16(&lookup),
        )
    })
}

#[inline(always)]
pub fn top4_mean_u8(values: &[u8]) -> u8 {
    if values.is_empty() {
        return 0;
    }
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
    let sum = match used {
        1 => u32::from(top0),
        2 => u32::from(top0) + u32::from(top1),
        3 => u32::from(top0) + u32::from(top1) + u32::from(top2),
        _ => u32::from(top0) + u32::from(top1) + u32::from(top2) + u32::from(top3),
    };
    (sum / used as u32) as u8
}

fn point_pregate_payload_matches_apriltag16h5(
    values: &[u8],
    point_exact: bool,
    point_max_hamming: i16,
    key_bits: &[u64; 1024],
    min_hamming: &[u8; 65536],
) -> bool {
    if values.len() != 16 {
        return true;
    }
    if point_exact {
        return point_pregate_payload_matches_apriltag16h5_exact(values, key_bits);
    }
    let max_hamming = if point_max_hamming >= 0 {
        point_max_hamming as u8
    } else {
        return true;
    };
    let mut sorted = [(0u8, 0usize); 16];
    for (index, value) in values.iter().copied().enumerate() {
        sorted[index] = (value, index);
    }
    let mut i = 1usize;
    while i < sorted.len() {
        let current = sorted[i];
        let mut j = i;
        while j > 0 && sorted[j - 1].0 > current.0 {
            sorted[j] = sorted[j - 1];
            j -= 1;
        }
        sorted[j] = current;
        i += 1;
    }

    let mut key = u16::MAX;
    let mut unique_start = 0usize;
    let mut off_start = 0usize;
    let mut last_threshold = None::<u8>;
    while unique_start < sorted.len() {
        let previous = sorted[unique_start].0;
        let mut next_start = unique_start + 1;
        while next_start < sorted.len() && sorted[next_start].0 == previous {
            next_start += 1;
        }
        if next_start >= sorted.len() {
            break;
        }
        let current = sorted[next_start].0;
        let threshold = ((u16::from(previous) + u16::from(current)) / 2) as u8;
        unique_start = next_start;
        if last_threshold == Some(threshold) {
            continue;
        }
        while off_start < sorted.len() && sorted[off_start].0 < threshold {
            key &= !(1u16 << (15 - sorted[off_start].1));
            off_start += 1;
        }
        if point_key_passes(key, max_hamming, key_bits, min_hamming) {
            return true;
        }
        last_threshold = Some(threshold);
    }

    let mut key128 = 0u16;
    for (index, value) in values.iter().copied().enumerate() {
        if value >= 128 {
            key128 |= 1u16 << (15 - index);
        }
    }
    point_key_passes(key128, max_hamming, key_bits, min_hamming)
}

fn point_pregate_payload_matches_apriltag16h5_exact(values: &[u8], key_bits: &[u64; 1024]) -> bool {
    point_pregate_payload_matches_apriltag16h5_exact_pairs(values, key_bits)
}

pub(crate) fn prewarm_exact_pair_filter() {
    let _ = apriltag16h5_exact_pair_filter();
}

struct ExactPairFilter {
    active: [u64; 2],
    conflicts: [[[u64; 2]; 16]; 16],
}

fn apriltag16h5_exact_pair_filter() -> &'static ExactPairFilter {
    static FILTER: std::sync::OnceLock<ExactPairFilter> = std::sync::OnceLock::new();
    FILTER.get_or_init(|| {
        let lookup = dictionary(ArucoDictionaryKind::AprilTag16h5).compact_lookup_table();
        let mut active = [0u64; 2];
        let mut conflicts = [[[0u64; 2]; 16]; 16];
        for (key_index, entry) in lookup.entries.iter().enumerate() {
            assert!(
                key_index < 128,
                "AprilTag16h5 exact pair filter exceeds two words"
            );
            let key = (u16::from(entry.bytes[0]) << 8) | u16::from(entry.bytes[1]);
            let word = key_index >> 6;
            let bit = 1u64 << (key_index & 63);
            active[word] |= bit;
            for (black, row) in conflicts.iter_mut().enumerate() {
                if key & (1u16 << (15 - black)) != 0 {
                    continue;
                }
                for (white, mask) in row.iter_mut().enumerate() {
                    if key & (1u16 << (15 - white)) != 0 {
                        mask[word] |= bit;
                    }
                }
            }
        }
        ExactPairFilter { active, conflicts }
    })
}

#[inline]
fn point_pregate_payload_matches_apriltag16h5_exact_pairs(
    values: &[u8],
    key_bits: &[u64; 1024],
) -> bool {
    if point_pregate_key128_matches(values, key_bits) {
        return true;
    }
    let filter = apriltag16h5_exact_pair_filter();
    let mut candidates = filter.active;
    for left in 0..15 {
        let left_value = values[left];
        for right in left + 1..16 {
            let right_value = values[right];
            if left_value >= right_value {
                candidates[0] &= !filter.conflicts[left][right][0];
                candidates[1] &= !filter.conflicts[left][right][1];
            }
            if right_value >= left_value {
                candidates[0] &= !filter.conflicts[right][left][0];
                candidates[1] &= !filter.conflicts[right][left][1];
            }
            if candidates == [0, 0] {
                return false;
            }
        }
    }
    point_pregate_payload_matches_apriltag16h5_exact_sorted(values, key_bits)
}

#[inline]
fn point_pregate_key128_matches(values: &[u8], key_bits: &[u64; 1024]) -> bool {
    let mut key128 = 0u16;
    for (index, value) in values.iter().copied().enumerate() {
        if value >= 128 {
            key128 |= 1u16 << (15 - index);
        }
    }
    dictionary_key_bits16_contains(key_bits, key128)
}

fn point_pregate_payload_matches_apriltag16h5_exact_sorted(
    values: &[u8],
    key_bits: &[u64; 1024],
) -> bool {
    let mut sorted = [0u16; 16];
    for (index, value) in values.iter().copied().enumerate() {
        sorted[index] = (u16::from(value) << 4) | index as u16;
    }
    let mut i = 1usize;
    while i < sorted.len() {
        let current = sorted[i];
        let mut j = i;
        while j > 0 && sorted[j - 1] > current {
            sorted[j] = sorted[j - 1];
            j -= 1;
        }
        sorted[j] = current;
        i += 1;
    }

    let mut key = u16::MAX;
    let mut unique_start = 0usize;
    let mut off_start = 0usize;
    let mut last_threshold = None::<u8>;
    while unique_start < sorted.len() {
        let previous = (sorted[unique_start] >> 4) as u8;
        let mut next_start = unique_start + 1;
        while next_start < sorted.len() && (sorted[next_start] >> 4) as u8 == previous {
            next_start += 1;
        }
        if next_start >= sorted.len() {
            break;
        }
        let current = (sorted[next_start] >> 4) as u8;
        let threshold = ((u16::from(previous) + u16::from(current)) / 2) as u8;
        unique_start = next_start;
        if last_threshold == Some(threshold) {
            continue;
        }
        while off_start < sorted.len() && ((sorted[off_start] >> 4) as u8) < threshold {
            key &= !(1u16 << (15 - (sorted[off_start] & 15)));
            off_start += 1;
        }
        if dictionary_key_bits16_contains(key_bits, key) {
            return true;
        }
        last_threshold = Some(threshold);
    }

    point_pregate_key128_matches(values, key_bits)
}

#[inline(always)]
fn point_key_passes(
    key: u16,
    max_hamming: u8,
    key_bits: &[u64; 1024],
    min_hamming: &[u8; 65536],
) -> bool {
    if max_hamming == 0 {
        dictionary_key_bits16_contains(key_bits, key)
    } else {
        min_hamming[key as usize] <= max_hamming
    }
}

#[inline(always)]
fn dictionary_key_bits16_contains(bits: &[u64; 1024], key: u16) -> bool {
    (bits[(key as usize) >> 6] & (1u64 << (usize::from(key) & 63))) != 0
}

#[cfg(test)]
mod exact_pair_filter_tests {
    use super::*;

    #[test]
    fn exact_pair_filter_matches_sorted_threshold_walk() {
        let (key_bits, _) = apriltag16h5_predecode_tables();
        let mut state = 0x9e37_79b9_7f4a_7c15u64;
        for _ in 0..100_000 {
            let mut values = [0u8; 16];
            for value in &mut values {
                state ^= state << 7;
                state ^= state >> 9;
                state ^= state << 8;
                *value = state as u8;
            }
            let pairs = point_pregate_payload_matches_apriltag16h5_exact_pairs(&values, key_bits);
            let sorted = point_pregate_payload_matches_apriltag16h5_exact_sorted(&values, key_bits);
            assert_eq!(pairs, sorted, "payload={values:?}");
        }
    }
}
