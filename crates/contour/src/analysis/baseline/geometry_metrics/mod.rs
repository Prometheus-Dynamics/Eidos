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

/// Where [`douglas_peucker`] splits `points` (at least three): the first
/// point farthest from the chord between the ends, when it is farther than
/// `epsilon` (from the first point when the ends coincide).
#[inline(always)]
fn douglas_peucker_split(points: &[PointI], epsilon: f32) -> Option<usize> {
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
        return (max, index);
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

/// `(b - a) x (c - a)`, exact for every `i32` point: uses `i64` products when
/// differences fit in `i32` (all image coordinates) and widens to `i128` only
/// for full-range `i32` extremes.
#[inline]
pub(crate) fn cross(a: PointI, b: PointI, c: PointI) -> i128 {
    let abx = i64::from(b.x) - i64::from(a.x);
    let aby = i64::from(b.y) - i64::from(a.y);
    let acx = i64::from(c.x) - i64::from(a.x);
    let acy = i64::from(c.y) - i64::from(a.y);
    if (abx.unsigned_abs() | aby.unsigned_abs() | acx.unsigned_abs() | acy.unsigned_abs())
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
    #[allow(unreachable_code)]
    let mut sum = 0.0f32;
    for pair in points.windows(2) {
        #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
        {
            let dx = (pair[0].x as f32) - (pair[1].x as f32);
            let dy = (pair[0].y as f32) - (pair[1].y as f32);
            sum += (dx * dx + dy * dy).sqrt();
        }
        #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
        {
            let dx = ((pair[0].x as f32) - (pair[1].x as f32)).abs();
            let dy = ((pair[0].y as f32) - (pair[1].y as f32)).abs();
            // 8-connected contour chains are strictly axis-aligned or 45-degree
            // diagonal; handle them without calling `sqrt`.
            let seg = if dx == 0.0 {
                dy
            } else if dy == 0.0 {
                dx
            } else if dx == dy {
                dx * core::f32::consts::SQRT_2
            } else {
                (dx * dx + dy * dy).sqrt()
            };
            sum += seg;
        }
    }
    sum
}

/// The edge length, from the exact `i64` differences rounded to `f32` (the
/// vector kernels take the same values from the differences' magnitudes).
pub(crate) fn distance(a: PointI, b: PointI) -> f32 {
    let dx = (a.x as f32) - (b.x as f32);
    let dy = (a.y as f32) - (b.y as f32);
    (dx * dx + dy * dy).sqrt()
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
        LargestContourMetric::Area => analyze_contour(contour).area,
        LargestContourMetric::Perimeter => analyze_contour(contour).perimeter,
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
}
