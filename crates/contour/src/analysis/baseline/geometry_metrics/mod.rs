#[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
mod armv7;
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod rvv;
#[cfg(all(feature = "x86", target_arch = "x86_64"))]
mod x86;
use crate::analysis::geometry::analyze_contour;
use crate::analysis::shape_match::contour_shape_metrics;
use crate::{
    Contour, ContourFilterConfig, ContourMeasurement, HuMoments, LargestContourMetric, PointF,
    PointI, RectI, SimplifyConfig, SimplifyMode,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

pub(crate) fn contour_matches_analysis(config: ContourFilterConfig, contour: &Contour) -> bool {
    let measurement = measure_contour(contour);
    if !contour_matches_without_analysis(config, measurement) {
        return false;
    }
    if config.min_area.is_none()
        && config.max_area.is_none()
        && config.min_perimeter.is_none()
        && config.max_perimeter.is_none()
    {
        return true;
    }
    let analysis = analyze_contour(contour);
    if config.min_area.is_some_and(|min| analysis.area < min) {
        return false;
    }
    if config.max_area.is_some_and(|max| analysis.area > max) {
        return false;
    }
    if config
        .min_perimeter
        .is_some_and(|min| analysis.perimeter < min)
    {
        return false;
    }
    if config
        .max_perimeter
        .is_some_and(|max| analysis.perimeter > max)
    {
        return false;
    }
    true
}

pub(crate) fn contour_matches_without_analysis(
    config: ContourFilterConfig,
    measurement: ContourMeasurement,
) -> bool {
    if config
        .min_points
        .is_some_and(|min| measurement.point_count < min)
    {
        return false;
    }
    if config
        .max_points
        .is_some_and(|max| measurement.point_count > max)
    {
        return false;
    }
    if config
        .min_width
        .is_some_and(|min| measurement.bounds.width < min)
    {
        return false;
    }
    if config
        .min_height
        .is_some_and(|min| measurement.bounds.height < min)
    {
        return false;
    }
    if config
        .min_vertices
        .is_some_and(|min| measurement.point_count < min)
    {
        return false;
    }
    if config
        .max_vertices
        .is_some_and(|max| measurement.point_count > max)
    {
        return false;
    }
    true
}

pub(crate) fn simplify_contour_in_place(
    contour: &mut Contour,
    config: SimplifyConfig,
    scratch: &mut Vec<PointI>,
) {
    if config.mode == SimplifyMode::None || contour.points.len() <= 2 || config.epsilon <= 0.0 {
        return;
    }
    scratch.clear();
    douglas_peucker(&contour.points, config.epsilon, scratch);
    if config.closed && scratch.len() > 2 && scratch.first() == scratch.last() {
        scratch.pop();
    }
    contour.points.clear();
    contour.points.extend_from_slice(scratch);
}

pub(crate) fn douglas_peucker(points: &[PointI], epsilon: f32, out: &mut Vec<PointI>) {
    if points.len() <= 2 {
        out.extend_from_slice(points);
        return;
    }
    if let Some(index) = douglas_peucker_split(points, epsilon) {
        douglas_peucker(&points[..=index], epsilon, out);
        out.pop();
        douglas_peucker(&points[index..], epsilon, out);
    } else {
        out.push(points[0]);
        out.push(points[points.len() - 1]);
    }
}

#[cfg(any(
    all(
        target_pointer_width = "32",
        not(all(feature = "neon", target_arch = "arm", target_os = "linux"))
    ),
    test
))]
#[inline(always)]
fn douglas_peucker_split_i32(points: &[PointI], epsilon: f32) -> Option<Option<usize>> {
    let first = points[0];
    let last = points[points.len() - 1];
    // For coordinates in `0..=2047`, every intermediate term `dy * px`,
    // `dx * py`, `line_term`, and `dy * px - dx * py + line_term` has
    // magnitude <= 2 * 2047^2 = 8_380_418 < 2^24, so 32-bit integer
    // arithmetic is bit-exact with `f32` and executes zero soft-float
    // calls inside the per-point scan on 32-bit MCUs.
    if ((first.x | first.y | last.x | last.y) as u32) > 2047 {
        return None;
    }
    let dx = last.x - first.x;
    let dy = last.y - first.y;
    let inner = &points[1..points.len() - 1];
    let mut oob = 0u32;
    if dx == 0 && dy == 0 {
        let mut max_d2 = 0u32;
        let mut best = 0usize;
        for (i, point) in inner.iter().enumerate() {
            oob |= (point.x | point.y) as u32;
            let px = point.x - first.x;
            let py = point.y - first.y;
            let d2 = (px * px + py * py) as u32;
            if d2 > max_d2 {
                max_d2 = d2;
                best = i;
            }
        }
        if oob <= 2047 {
            return Some(((max_d2 as f32) > epsilon * epsilon).then_some(best + 1));
        }
    } else {
        let line_term = last.x * first.y - last.y * first.x;
        let mut max_num = 0u32;
        let mut best = 0usize;
        for (i, point) in inner.iter().enumerate() {
            oob |= (point.x | point.y) as u32;
            let num = (dy * point.x - dx * point.y + line_term).unsigned_abs();
            if num > max_num {
                max_num = num;
                best = i;
            }
        }
        if oob <= 2047 {
            let max_f = max_num as f32;
            let line_len_sq = (dx * dx + dy * dy) as f32;
            return Some((max_f * max_f > (epsilon * epsilon) * line_len_sq).then_some(best + 1));
        }
    }
    None
}

/// Where [`douglas_peucker`] splits `points` (at least three): the first
/// point farthest from the chord between the ends, when it is farther than
/// `epsilon` (from the first point when the ends coincide).
#[inline(always)]
fn douglas_peucker_split(points: &[PointI], epsilon: f32) -> Option<usize> {
    #[cfg(all(
        target_pointer_width = "32",
        not(all(feature = "neon", target_arch = "arm", target_os = "linux"))
    ))]
    {
        if let Some(res) = douglas_peucker_split_i32(points, epsilon) {
            return res;
        }
        douglas_peucker_split_f32_cold(points, epsilon)
    }
    #[cfg(not(all(
        target_pointer_width = "32",
        not(all(feature = "neon", target_arch = "arm", target_os = "linux"))
    )))]
    {
        douglas_peucker_split_f32(points, epsilon)
    }
}

#[cfg(all(
    target_pointer_width = "32",
    not(all(feature = "neon", target_arch = "arm", target_os = "linux"))
))]
#[cold]
#[inline(never)]
fn douglas_peucker_split_f32_cold(points: &[PointI], epsilon: f32) -> Option<usize> {
    douglas_peucker_split_f32(points, epsilon)
}

#[inline(always)]
fn douglas_peucker_split_f32(points: &[PointI], epsilon: f32) -> Option<usize> {
    let first = points[0];
    let last = points[points.len() - 1];
    let mut index = 0usize;

    let dx = (last.x as f32) - (first.x as f32);
    let dy = (last.y as f32) - (first.y as f32);
    let epsilon_sq = epsilon * epsilon;
    let should_split = if dx == 0.0 && dy == 0.0 {
        let mut max_distance_sq = 0.0f32;
        for (i, point) in points.iter().enumerate().take(points.len() - 1).skip(1) {
            let distance_sq = squared_distance_f32(*point, first);
            if distance_sq > max_distance_sq {
                max_distance_sq = distance_sq;
                index = i;
            }
        }
        max_distance_sq > epsilon_sq
    } else {
        let line_len_sq = dx * dx + dy * dy;
        let line_term = (last.x as f32 * first.y as f32) - (last.y as f32 * first.x as f32);
        let (max_numerator_sq, farthest) =
            farthest_from_line(&points[1..points.len() - 1], dx, dy, line_term);
        index = farthest + 1;
        max_numerator_sq > epsilon_sq * line_len_sq
    };
    should_split.then_some(index)
}

/// [`douglas_peucker`] that gives up (returns false, `out` unusable) once
/// it would split more than `budget` times: the output is the same whenever
/// it returns true.
pub(crate) fn douglas_peucker_budget(
    points: &[PointI],
    epsilon: f32,
    out: &mut Vec<PointI>,
    budget: &mut u32,
) -> bool {
    if points.len() <= 2 {
        out.extend_from_slice(points);
        return true;
    }
    if let Some(index) = douglas_peucker_split(points, epsilon) {
        if *budget == 0 {
            return false;
        }
        *budget -= 1;
        if !douglas_peucker_budget(&points[..=index], epsilon, out, budget) {
            return false;
        }
        out.pop();
        douglas_peucker_budget(&points[index..], epsilon, out, budget)
    } else {
        out.push(points[0]);
        out.push(points[points.len() - 1]);
        true
    }
}

/// Lanes of [`farthest_from_line`].
#[cfg_attr(
    any(
        all(feature = "neon", target_arch = "aarch64"),
        target_pointer_width = "32"
    ),
    allow(dead_code)
)]
const LINE_LANES: usize = 8;

/// The largest squared line numerator `|dy * x - dx * y + line_term|^2`
/// over `points` and the first index that reaches it (0 when none is above
/// zero), the same values and index as one scan with a strict `>`: each of
/// [`LINE_LANES`] lanes keeps its first maximum, the lowest index among the
/// lanes holding the overall maximum is the first one, and the remainder is
/// scanned after them. Every numerator is computed with the scan's own
/// operations, so no value changes; the lanes are independent selects
/// instead of one compare-and-branch chain whose outcome follows the
/// contour.
#[inline]
fn farthest_from_line(points: &[PointI], dx: f32, dy: f32, line_term: f32) -> (f32, usize) {
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    {
        if let Some(found) = rvv::farthest_from_line(points, dx, dy, line_term) {
            return found;
        }
    }
    #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
    {
        if let Some(found) = armv7::farthest_from_line(points, dx, dy, line_term) {
            return found;
        }
    }
    #[cfg(all(feature = "x86", target_arch = "x86_64"))]
    {
        if points.len() >= 8
            && let Some(found) = x86::farthest_from_line(points, dx, dy, line_term)
        {
            return found;
        }
    }
    // Maximize `|dy * x - dx * y + line_term|` instead of its square per point,
    // squaring once at the end (strictly monotone for non-negative `f32`).
    let numerator_abs =
        |point: PointI| ((dy * point.x as f32) - (dx * point.y as f32) + line_term).abs();
    // On AArch64 the lanes are merged on the vector unit too.
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let (mut max, mut index, offset) = neon::farthest_lanes(points, dx, dy, line_term);
    #[cfg(all(
        not(all(feature = "neon", target_arch = "aarch64")),
        target_pointer_width = "32"
    ))]
    let (mut max, mut index, offset) = (0.0f32, 0usize, 0usize);
    #[cfg(all(
        not(all(feature = "neon", target_arch = "aarch64")),
        not(target_pointer_width = "32")
    ))]
    let (mut max, mut index, offset) = if points.len() < LINE_LANES {
        (0.0f32, 0usize, 0usize)
    } else {
        let chunks = points.chunks_exact(LINE_LANES);
        let offset = points.len() - chunks.remainder().len();
        let mut lane_max = [0.0f32; LINE_LANES];
        let mut lane_index = [0u32; LINE_LANES];
        for (chunk_index, chunk) in chunks.enumerate() {
            let base = (chunk_index * LINE_LANES) as u32;
            for lane in 0..LINE_LANES {
                let value = numerator_abs(chunk[lane]);
                let above = value > lane_max[lane];
                lane_max[lane] = if above { value } else { lane_max[lane] };
                lane_index[lane] = if above {
                    base + lane as u32
                } else {
                    lane_index[lane]
                };
            }
        }
        let mut max = 0.0f32;
        let mut index = 0usize;
        for lane in 0..LINE_LANES {
            let at = lane_index[lane] as usize;
            if lane_max[lane] > max || (lane_max[lane] == max && max > 0.0 && at < index) {
                max = lane_max[lane];
                index = at;
            }
        }
        (max, index, offset)
    };
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        for (i, point) in points[offset..].iter().enumerate() {
            let n = numerator_abs(*point);
            let value = n * n;
            if value > max {
                max = value;
                index = offset + i;
            }
        }
        (max, index)
    }
    #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
    {
        for (i, point) in points[offset..].iter().enumerate() {
            let value = numerator_abs(*point);
            if value > max {
                max = value;
                index = offset + i;
            }
        }
        (max * max, index)
    }
}

#[inline(always)]
fn squared_distance_f32(a: PointI, b: PointI) -> f32 {
    let dx = (a.x as f32) - (b.x as f32);
    let dy = (a.y as f32) - (b.y as f32);
    dx * dx + dy * dy
}

pub(crate) fn perpendicular_distance(point: PointI, start: PointI, end: PointI) -> f32 {
    let dx = (end.x as f32) - (start.x as f32);
    let dy = (end.y as f32) - (start.y as f32);
    if dx == 0.0 && dy == 0.0 {
        return distance(point, start);
    }
    (((dy * point.x as f32) - (dx * point.y as f32) + (end.x as f32 * start.y as f32)
        - (end.y as f32 * start.x as f32))
        .abs())
        / (dx * dx + dy * dy).sqrt()
}

/// `(b - a) x (c - a)`, exact for every `i32` point. A 64-bit target
/// multiplies two `i64` into an `i128` in two instructions; a 32-bit one calls
/// a library for it, so there the differences that fit `i32` (all image
/// coordinates) take `i64` products.
#[inline]
pub(crate) fn cross(a: PointI, b: PointI, c: PointI) -> i128 {
    let abx = i64::from(b.x) - i64::from(a.x);
    let aby = i64::from(b.y) - i64::from(a.y);
    let acx = i64::from(c.x) - i64::from(a.x);
    let acy = i64::from(c.y) - i64::from(a.y);
    if cfg!(not(target_pointer_width = "64"))
        && (abx.unsigned_abs() | aby.unsigned_abs() | acx.unsigned_abs() | acy.unsigned_abs())
            <= 0x3FFF_FFFF
    {
        i128::from(abx * acy - aby * acx)
    } else {
        i128::from(abx) * i128::from(acy) - i128::from(aby) * i128::from(acx)
    }
}

pub(crate) fn normalized_central(mu: f64, m00: f64, order: i32) -> f64 {
    mu / m00.powf(1.0 + order as f64 * 0.5)
}

pub(crate) fn signed_log_hu(hu: HuMoments) -> [f64; 7] {
    hu.values.map(|value| {
        if value.abs() <= f64::EPSILON {
            0.0
        } else {
            value.signum() * value.abs().log10().abs()
        }
    })
}

/// The sum of the edge lengths of an open polyline, added in order from
/// `0.0`. The RVV, armv7 and AArch64 NEON kernels give the same sum with
/// the same order.
pub(crate) fn open_path_length(points: &[PointI]) -> f32 {
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    {
        if let Some(sum) = rvv::open_path_length(points) {
            return sum;
        }
    }
    #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
    {
        if let Some(sum) = armv7::open_path_length(points) {
            return sum;
        }
    }
    #[cfg(all(feature = "x86", target_arch = "x86_64"))]
    {
        if points.len() >= 16
            && let Some(sum) = x86::open_path_length(points)
        {
            return sum;
        }
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    return neon::open_path_length(points);
    #[cfg(all(
        not(all(feature = "neon", target_arch = "aarch64")),
        any(target_arch = "x86_64", target_arch = "aarch64")
    ))]
    {
        let mut sum = 0.0f32;
        for pair in points.windows(2) {
            let dx = (pair[0].x as f32) - (pair[1].x as f32);
            let dy = (pair[0].y as f32) - (pair[1].y as f32);
            sum += (dx * dx + dy * dy).sqrt();
        }
        sum
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        // Pure-integer accumulation for 8-connected contour chains (axis-aligned
        // or 45-degree diagonal segments with bounded steps): zero soft-float
        // calls and zero `sqrtf` inside the loop; falls back to exact ordered
        // `f32` accumulation on arbitrary-slope or wide-range polylines.
        let mut axis: u32 = 0;
        let mut diag: u32 = 0;
        for pair in points.windows(2) {
            let dx = pair[0].x.abs_diff(pair[1].x);
            let dy = pair[0].y.abs_diff(pair[1].y);
            if (dx | dy) > 16_383 {
                return open_path_length_ordered_cold(points);
            }
            if dx == 0 {
                axis = axis.wrapping_add(dy);
            } else if dy == 0 {
                axis = axis.wrapping_add(dx);
            } else if dx == dy {
                diag = diag.wrapping_add(dx);
            } else {
                return open_path_length_ordered_cold(points);
            }
        }
        let mut sum = axis as f32;
        if diag != 0 {
            sum += (diag as f32) * core::f32::consts::SQRT_2;
        }
        sum
    }
}

#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
#[cold]
#[inline(never)]
fn open_path_length_ordered_cold(points: &[PointI]) -> f32 {
    let mut sum = 0.0f32;
    for pair in points.windows(2) {
        let dx = pair[0].x.abs_diff(pair[1].x);
        let dy = pair[0].y.abs_diff(pair[1].y);
        let seg = if dx == 0 {
            dy as f32
        } else if dy == 0 {
            dx as f32
        } else if dx == dy && dx <= 16_383 {
            (dx as f32) * core::f32::consts::SQRT_2
        } else {
            let fx = dx as f32;
            let fy = dy as f32;
            (fx * fx + fy * fy).sqrt()
        };
        sum += seg;
    }
    sum
}

/// The edge length, from the exact `i64` differences rounded to `f32` (the
/// vector kernels take the same values from the differences' magnitudes).
pub(crate) fn distance(a: PointI, b: PointI) -> f32 {
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        let dx = a.x.abs_diff(b.x);
        let dy = a.y.abs_diff(b.y);
        if dx == 0 {
            return dy as f32;
        }
        if dy == 0 {
            return dx as f32;
        }
        if dx == dy && dx <= 16_383 {
            return (dx as f32) * core::f32::consts::SQRT_2;
        }
        let fx = dx as f32;
        let fy = dy as f32;
        (fx * fx + fy * fy).sqrt()
    }
    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    {
        let dx = (a.x as f32) - (b.x as f32);
        let dy = (a.y as f32) - (b.y as f32);
        (dx * dx + dy * dy).sqrt()
    }
}

pub(crate) fn metric_value(metric: LargestContourMetric, contour: &Contour) -> f32 {
    // The bounds scan only where the metric reads it: the other arms never
    // did, and a caller with a run-time metric would otherwise pay for it.
    match metric {
        LargestContourMetric::PointCount => contour.points.len() as f32,
        LargestContourMetric::BoundsArea => {
            let bounds = measure_contour(contour).bounds;
            bounds.width as f32 * bounds.height as f32
        }
        LargestContourMetric::Area => crate::polygon_area(&contour.points),
        LargestContourMetric::Perimeter => crate::polygon_perimeter(&contour.points, true),
        LargestContourMetric::Circularity => contour_shape_metrics(contour).circularity,
        LargestContourMetric::Solidity => contour_shape_metrics(contour).solidity,
        LargestContourMetric::Extent => contour_shape_metrics(contour).extent,
        LargestContourMetric::AspectRatio => contour_shape_metrics(contour).aspect_ratio,
    }
}

pub(crate) fn has_separating_axis(a: &[PointF; 4], b: &[PointF; 4]) -> bool {
    for i in 0..4 {
        let p0 = a[i];
        let p1 = a[(i + 1) & 3];
        let axis = PointF {
            x: -(p1.y - p0.y),
            y: p1.x - p0.x,
        };
        let (a_min, a_max) = project_points(a, axis);
        let (b_min, b_max) = project_points(b, axis);
        if a_max < b_min || b_max < a_min {
            return true;
        }
    }
    false
}

pub(crate) fn project_points(points: &[PointF; 4], axis: PointF) -> (f32, f32) {
    let mut min = f32::INFINITY;
    let mut max = f32::NEG_INFINITY;
    for point in points {
        let value = point.x * axis.x + point.y * axis.y;
        min = min.min(value);
        max = max.max(value);
    }
    (min, max)
}

pub(crate) fn measure_contour(contour: &Contour) -> ContourMeasurement {
    let mut min_x = i32::MAX;
    let mut min_y = i32::MAX;
    let mut max_x = i32::MIN;
    let mut max_y = i32::MIN;
    for point in &contour.points {
        min_x = min_x.min(point.x);
        min_y = min_y.min(point.y);
        max_x = max_x.max(point.x);
        max_y = max_y.max(point.y);
    }
    let bounds = if contour.points.is_empty() {
        RectI {
            x: 0,
            y: 0,
            width: 0,
            height: 0,
        }
    } else {
        RectI {
            x: min_x,
            y: min_y,
            width: (max_x - min_x + 1) as u32,
            height: (max_y - min_y + 1) as u32,
        }
    };
    ContourMeasurement {
        bounds,
        point_count: contour.points.len(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The one-scan reference of [`farthest_from_line`].
    fn farthest_scan(points: &[PointI], dx: f32, dy: f32, line_term: f32) -> (f32, usize) {
        let (mut max, mut index) = (0.0f32, 0usize);
        for (i, point) in points.iter().enumerate() {
            let numerator = ((dy * point.x as f32) - (dx * point.y as f32) + line_term).abs();
            let value = numerator * numerator;
            if value > max {
                max = value;
                index = i;
            }
        }
        (max, index)
    }

    #[test]
    fn lane_scan_matches_one_scan_with_ties() {
        let mut state = 0x2545_f491_4f6c_dd1du64;
        let mut next = |bound: u32| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state % u64::from(bound)) as i32
        };
        for case in 0..4000 {
            let len = 1 + next(70) as usize;
            // Small coordinates: many points on the line and many equal
            // distances, so ties across lanes and the remainder are common.
            let spread = if case % 2 == 0 { 4 } else { 300 };
            let points: Vec<PointI> = (0..len)
                .map(|_| PointI {
                    x: next(spread),
                    y: next(spread),
                })
                .collect();
            let (a, b) = (
                PointI {
                    x: next(spread),
                    y: next(spread),
                },
                PointI {
                    x: next(spread),
                    y: next(spread),
                },
            );
            let (dx, dy) = ((b.x - a.x) as f32, (b.y - a.y) as f32);
            let line_term = (b.x as f32 * a.y as f32) - (b.y as f32 * a.x as f32);
            let expected = farthest_scan(&points, dx, dy, line_term);
            let actual = farthest_from_line(&points, dx, dy, line_term);
            assert_eq!(actual.0.to_bits(), expected.0.to_bits(), "case {case}");
            if expected.0 > 0.0 {
                assert_eq!(actual.1, expected.1, "case {case} {points:?}");
            }
        }
    }

    #[test]
    fn douglas_peucker_split_i32_matches_f32_across_0_to_2047() {
        let mut state = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = |bound: u32| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state % u64::from(bound)) as i32
        };
        for case in 0..2000 {
            let len = 3 + next(64) as usize;
            let bound = match case % 3 {
                0 => 16,
                1 => 300,
                _ => 2048,
            };
            let mut points: Vec<PointI> = (0..len)
                .map(|_| PointI {
                    x: next(bound),
                    y: next(bound),
                })
                .collect();
            if case % 11 == 0 {
                // Coincident endpoints case (`dx == 0 && dy == 0`).
                points[len - 1] = points[0];
            }
            let eps = (next(50) as f32) * 0.25;
            let got = douglas_peucker_split_i32(&points, eps).expect("in 0..=2047");
            let want = douglas_peucker_split_f32(&points, eps);
            assert_eq!(got, want, "case {case} eps {eps}");
        }
    }
}
