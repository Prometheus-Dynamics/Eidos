#[allow(unused_imports)]
use eidos_core::prelude::*;
pub(crate) fn otsu_level(histogram: &[u32; 256]) -> u8 {
    let total: u64 = histogram.iter().map(|&count| count as u64).sum();
    if total == 0 {
        return 0;
    }
    let sum_total: u64 = histogram
        .iter()
        .enumerate()
        .map(|(value, &count)| value as u64 * count as u64)
        .sum();

    let mut background_weight = 0u64;
    let mut background_sum = 0u64;
    let mut best_level = 0u8;
    let mut best_between = 0f64;

    for (value, &count) in histogram.iter().enumerate() {
        background_weight += count as u64;
        if background_weight == 0 {
            continue;
        }
        let foreground_weight = total - background_weight;
        if foreground_weight == 0 {
            break;
        }
        background_sum += value as u64 * count as u64;
        let background_mean = background_sum as f64 / background_weight as f64;
        let foreground_mean = (sum_total - background_sum) as f64 / foreground_weight as f64;
        let delta = background_mean - foreground_mean;
        let between = background_weight as f64 * foreground_weight as f64 * delta * delta;
        if between > best_between {
            best_between = between;
            best_level = value as u8;
        }
    }
    best_level.saturating_add(1)
}

pub(crate) fn triangle_level(histogram: &[u32; 256]) -> u8 {
    let Some(min) = histogram.iter().position(|count| *count != 0) else {
        return 0;
    };
    let max = histogram
        .iter()
        .rposition(|count| *count != 0)
        .unwrap_or(min);
    if min == max {
        return min as u8;
    }
    let peak = histogram[min..=max]
        .iter()
        .enumerate()
        .max_by_key(|(_, count)| *count)
        .map(|(offset, _)| min + offset)
        .unwrap_or(min);
    let (left, right) = if peak - min < max - peak {
        (max, min)
    } else {
        (min, max)
    };
    let x0 = left as f64;
    let y0 = histogram[left] as f64;
    let x1 = right as f64;
    let y1 = histogram[right] as f64;
    let dx = x1 - x0;
    let dy = y1 - y0;
    let denom = (dx * dx + dy * dy).sqrt().max(f64::EPSILON);
    let start = left.min(right);
    let end = left.max(right);
    let mut best = peak;
    let mut best_distance = -1.0;
    for (x, &bucket) in histogram.iter().enumerate().take(end + 1).skip(start) {
        let y = bucket as f64;
        let distance = (dy * x as f64 - dx * y + x1 * y0 - y1 * x0).abs() / denom;
        if distance > best_distance {
            best_distance = distance;
            best = x;
        }
    }
    best as u8
}
