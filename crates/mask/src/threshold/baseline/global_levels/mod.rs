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

    // Exact integer between-class variance comparison for frames up to 524,288
    // pixels (all MCU frames and up to 800x600): compares
    // `(N * S_b - w_b * S)^2 / (w_b * w_f)` by cross-multiplying in `u128`,
    // avoiding divisions and soft-float `f64` calls on MCUs.
    // Upper bound: (255 * N^2 / 4)^2 * (N^2 / 4) < 2^124 < u128::MAX.
    if total <= 524_288 {
        let mut best_num_sq = 0u128;
        let mut best_denom = 1u64;
        for (value, &count) in histogram.iter().enumerate() {
            if count == 0 {
                continue;
            }
            background_weight += u64::from(count);
            let foreground_weight = total - background_weight;
            if foreground_weight == 0 {
                break;
            }
            background_sum += value as u64 * u64::from(count);
            let diff = (total * background_sum).abs_diff(background_weight * sum_total) as u128;
            let num_sq = diff * diff;
            let denom = background_weight * foreground_weight;
            if num_sq * u128::from(best_denom) > best_num_sq * u128::from(denom) {
                best_num_sq = num_sq;
                best_denom = denom;
                best_level = value as u8;
            }
        }
        return best_level.saturating_add(1);
    }

    let mut best_between = 0f64;

    for (value, &count) in histogram.iter().enumerate() {
        if count == 0 {
            continue;
        }
        background_weight += count as u64;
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

#[cfg(test)]
mod tests {
    use super::otsu_level;

    fn otsu_level_f64_reference(histogram: &[u32; 256]) -> u8 {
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

    #[test]
    fn integer_otsu_matches_f64_reference() {
        // Empty, single-bin, bimodal, and pseudo-random MCU-sized histograms.
        assert_eq!(otsu_level(&[0; 256]), 0);
        let mut flat = [0u32; 256];
        flat[128] = 25_600;
        assert_eq!(otsu_level(&flat), otsu_level_f64_reference(&flat));

        let mut state = 0x1234_5678_9ABC_DEF1u64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        for _ in 0..200 {
            let mut hist = [0u32; 256];
            let peak_a = (next() % 110) as usize;
            let peak_b = 140 + (next() % 110) as usize;
            for _ in 0..500 {
                let idx = if next() & 1 == 0 {
                    (peak_a + (next() % 16) as usize).min(255)
                } else {
                    (peak_b + (next() % 16) as usize).min(255)
                };
                hist[idx] += 1 + (next() % 64) as u32;
            }
            assert_eq!(otsu_level(&hist), otsu_level_f64_reference(&hist));
        }
    }
}
