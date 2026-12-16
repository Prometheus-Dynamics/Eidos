use super::baseline::*;
use super::*;
use crate::EidosResult;
use eidos_core::EidosError;
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
mod armv7;
mod moments;
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod rvv;
#[cfg(all(feature = "x86", target_arch = "x86_64"))]
mod x86;

pub use moments::*;

#[derive(Debug, Default)]
pub struct ConvexHullScratch {
    sorted: Vec<PointI>,
    upper: Vec<PointI>,
}

pub fn analyze_contour(contour: &Contour) -> ContourAnalysis {
    let measurement = measure_contour(contour);
    let area = polygon_area(&contour.points);
    let perimeter = polygon_perimeter(&contour.points, true);
    ContourAnalysis {
        bounds: measurement.bounds,
        point_count: measurement.point_count,
        area,
        perimeter,
        shape: classify_polygon_len(contour.points.len()),
    }
}

/// `v as f32`, without the library call that cast is on a 32-bit target.
#[inline(always)]
fn u64_to_f32(v: u64) -> f32 {
    if cfg!(target_pointer_width = "64") {
        v as f32
    } else {
        u64_to_f32_exact(v)
    }
}

/// Exact IEEE-754 round-to-nearest-even `u64 -> f32` conversion using hardware
/// `u32 -> f32` for values `<= u32::MAX` (100% of image-sized polygons) and
/// bit-exact shift-and-round above `u32::MAX`, avoiding `__floatundisf` on
/// 32-bit MCUs.
#[inline(always)]
fn u64_to_f32_exact(v: u64) -> f32 {
    if v <= u64::from(u32::MAX) {
        return (v as u32) as f32;
    }
    let bit_len = v.bit_width();
    let shift = bit_len - 24;
    let mantissa = (v >> shift) as u32;
    let rem = v & ((1u64 << shift) - 1);
    let half = 1u64 << (shift - 1);
    let round_up = rem > half || (rem == half && (mantissa & 1) != 0);
    let mant = mantissa + u32::from(round_up);
    let exp = 127 + (bit_len - 1) + (mant >> 24);
    f32::from_bits((exp << 23) | (mant & 0x7F_FFFF))
}

pub fn polygon_area(points: &[PointI]) -> f32 {
    if points.len() < 3 {
        return 0.0;
    }
    if let Some(sum) = image_area2(points) {
        return u64_to_f32(sum.unsigned_abs()) * 0.5;
    }
    // Full `i32` range fallback in `i128`: a term reaches 2^63 and the sum of
    // `n` terms `n` times that, past `i64`.
    polygon_area_i128(points)
}

/// Two coordinates as one integer that orders as the pair does.
#[cfg(target_pointer_width = "64")]
#[inline(always)]
fn pair_key(high: i32, low: i32) -> i64 {
    (i64::from(high) << 32) | i64::from(low.cast_unsigned() ^ 0x8000_0000)
}

/// Sorts by `x`, then `y`: by one 64-bit key on the 64-bit targets, and on
/// the 32-bit ones by a function pointer, which shares the sort's code with
/// [`sort_points_by_yx`] for flash.
fn sort_points_by_xy(points: &mut [PointI]) {
    #[cfg(target_pointer_width = "64")]
    points.sort_unstable_by_key(|point| pair_key(point.x, point.y));
    #[cfg(not(target_pointer_width = "64"))]
    {
        fn by_xy(a: &PointI, b: &PointI) -> core::cmp::Ordering {
            a.x.cmp(&b.x).then_with(|| a.y.cmp(&b.y))
        }
        points.sort_unstable_by(by_xy as fn(&PointI, &PointI) -> core::cmp::Ordering);
    }
}

/// Sorts by `y`, then `x`, as [`sort_points_by_xy`] does.
pub(crate) fn sort_points_by_yx(points: &mut [PointI]) {
    #[cfg(target_pointer_width = "64")]
    points.sort_unstable_by_key(|point| pair_key(point.y, point.x));
    #[cfg(not(target_pointer_width = "64"))]
    {
        fn by_yx(a: &PointI, b: &PointI) -> core::cmp::Ordering {
            a.y.cmp(&b.y).then_with(|| a.x.cmp(&b.x))
        }
        points.sort_unstable_by(by_yx as fn(&PointI, &PointI) -> core::cmp::Ordering);
    }
}

/// Twice the signed area of a polygon whose coordinates are all within 15
/// bits (any image's), or `None`: every cross term then fits an `i32` and the
/// sum an `i64`, which spares the 32-bit targets their 128-bit arithmetic.
/// The range is gathered as the terms are summed, so the points are read once
/// and the loop vectorizes; a sum past the range is thrown away.
fn image_area2(points: &[PointI]) -> Option<i64> {
    let (&first, &last) = (points.first()?, points.last()?);
    if points.len() > 1_000_000 {
        return None;
    }
    let term =
        |a: PointI, b: PointI| i64::from(a.x.wrapping_mul(b.y).wrapping_sub(b.x.wrapping_mul(a.y)));
    let bits = |p: PointI| p.x.unsigned_abs() | p.y.unsigned_abs();
    let mut sum = term(last, first);
    let mut reach = bits(last);
    for pair in points.windows(2) {
        sum += term(pair[0], pair[1]);
        reach |= bits(pair[0]);
    }
    (reach < 32_768).then_some(sum)
}

#[cold]
#[inline(never)]
fn polygon_area_i128(points: &[PointI]) -> f32 {
    let mut sum = 0i128;
    for pair in points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        sum += i128::from(i64::from(a.x) * i64::from(b.y))
            - i128::from(i64::from(b.x) * i64::from(a.y));
    }
    let a = points[points.len() - 1];
    let b = points[0];
    sum +=
        i128::from(i64::from(a.x) * i64::from(b.y)) - i128::from(i64::from(b.x) * i64::from(a.y));
    let abs = sum.unsigned_abs();
    if abs <= u128::from(u64::MAX) {
        u64_to_f32(abs as u64) * 0.5
    } else {
        let bit_len = abs.bit_width();
        let shift = bit_len - 24;
        let mantissa = (abs >> shift) as u32;
        let rem = abs & ((1u128 << shift) - 1);
        let half = 1u128 << (shift - 1);
        let round_up = rem > half || (rem == half && (mantissa & 1) != 0);
        let mant = mantissa + u32::from(round_up);
        let exp = 127 + (bit_len - 1) + (mant >> 24);
        f32::from_bits((exp << 23) | (mant & 0x7F_FFFF)) * 0.5
    }
}

pub fn polygon_perimeter(points: &[PointI], closed: bool) -> f32 {
    if points.len() < 2 {
        return 0.0;
    }
    let last = if closed {
        points.len()
    } else {
        points.len() - 1
    };
    // The same additions in the same order as indexing `(i + 1) % len`,
    // without a division per point.
    let mut sum = open_path_length(points);
    if last == points.len() {
        sum += distance(points[points.len() - 1], points[0]);
    }
    sum
}

pub fn classify_polygon_len(len: usize) -> PolygonShape {
    match len {
        0 => PolygonShape::Empty,
        3 => PolygonShape::Triangle,
        4 => PolygonShape::Quadrilateral,
        5 => PolygonShape::Pentagon,
        6 => PolygonShape::Hexagon,
        _ => PolygonShape::Polygon,
    }
}

pub fn convex_hull(contour: &Contour) -> ConvexHull {
    let mut scratch = ConvexHullScratch::default();
    let mut points = Vec::with_capacity(contour.points.len());
    convex_hull_into(contour, &mut scratch, &mut points);
    ConvexHull { points }
}

pub fn convex_hull_into(
    contour: &Contour,
    scratch: &mut ConvexHullScratch,
    output: &mut Vec<PointI>,
) {
    output.clear();
    scratch.sorted.clear();
    if scratch.sorted.capacity() < contour.points.len() {
        scratch.sorted.reserve(contour.points.len());
    }
    scratch.sorted.extend_from_slice(&contour.points);
    sort_points_by_xy(&mut scratch.sorted);
    scratch.sorted.dedup();
    if scratch.sorted.len() <= 1 {
        output.extend_from_slice(&scratch.sorted);
        return;
    }

    if output.capacity() < scratch.sorted.len() {
        output.reserve(scratch.sorted.len());
    }
    for point in &scratch.sorted {
        while output.len() >= 2
            && cross(output[output.len() - 2], output[output.len() - 1], *point) <= 0
        {
            output.pop();
        }
        output.push(*point);
    }

    scratch.upper.clear();
    if scratch.upper.capacity() < scratch.sorted.len() {
        scratch.upper.reserve(scratch.sorted.len());
    }
    for point in scratch.sorted.iter().rev() {
        while scratch.upper.len() >= 2
            && cross(
                scratch.upper[scratch.upper.len() - 2],
                scratch.upper[scratch.upper.len() - 1],
                *point,
            ) <= 0
        {
            scratch.upper.pop();
        }
        scratch.upper.push(*point);
    }

    output.pop();
    scratch.upper.pop();
    output.extend_from_slice(&scratch.upper);
}

pub fn is_convex(contour: &Contour) -> bool {
    polygon_is_convex(&contour.points)
}

pub fn polygon_is_convex(points: &[PointI]) -> bool {
    if points.len() < 4 {
        return points.len() >= 3;
    }
    let mut sign = 0i8;
    for i in 0..points.len() {
        let value = cross(
            points[i],
            points[(i + 1) % points.len()],
            points[(i + 2) % points.len()],
        );
        if value == 0 {
            continue;
        }
        let current = if value > 0 { 1 } else { -1 };
        if sign == 0 {
            sign = current;
        } else if sign != current {
            return false;
        }
    }
    sign != 0
}

pub fn approximate_contour_douglas_peucker_into(
    points: &[PointI],
    config: DouglasPeuckerConfig,
    output: &mut Vec<PointI>,
) {
    let mut work = Vec::new();
    approximate_contour_douglas_peucker_with_work(points, config, output, &mut work);
}

fn approximate_contour_douglas_peucker_with_work(
    points: &[PointI],
    config: DouglasPeuckerConfig,
    output: &mut Vec<PointI>,
    work: &mut Vec<PointI>,
) {
    output.clear();
    if points.is_empty() {
        return;
    }
    let points = if config.closed && points.len() > 1 && points.first() == points.last() {
        &points[..points.len() - 1]
    } else {
        points
    };
    if points.is_empty() {
        return;
    }
    let epsilon = douglas_peucker_epsilon(points, config);
    if points.len() <= 2 || epsilon <= 0.0 {
        output.extend_from_slice(points);
        return;
    }
    if config.closed {
        douglas_peucker_closed(points, epsilon, output, work);
    } else {
        douglas_peucker(points, epsilon, output);
    }
}

/// Replaces `scratch.output`, a Douglas-Peucker approximation of `contour`
/// with five to eight vertices, with the approximation of their convex hull
/// (in the contour's winding, starting at the corner the contour reaches
/// first) when that has exactly four points; otherwise leaves it alone.
fn hull_quad_into(
    contour: &Contour,
    config: DouglasPeuckerConfig,
    scratch: &mut DouglasPeuckerQuadScratch,
) {
    // The hull of the Douglas-Peucker vertices: the contour's hull within
    // the tolerance, from five to eight points.
    let vertices = Contour {
        points: core::mem::take(&mut scratch.output),
    };
    convex_hull_into(&vertices, &mut scratch.hull, &mut scratch.hull_points);
    scratch.output = vertices.points;
    if scratch.hull_points.len() < 4 {
        return;
    }
    // The hull is counter-clockwise in (x, y); follow the contour's winding.
    let contour_area = signed_area2(&contour.points);
    let hull_area = signed_area2(&scratch.hull_points);
    if (contour_area < 0) != (hull_area < 0) {
        scratch.hull_points.reverse();
    }
    let mut hull = core::mem::take(&mut scratch.hull_points);
    let mut quad = core::mem::take(&mut scratch.input_hull_quad);
    approximate_contour_douglas_peucker_with_work(&hull, config, &mut quad, &mut scratch.work);
    if quad.len() == 4 {
        // Start at the corner the contour reaches first, as the direct
        // approximation starts at the contour's first point when it keeps it.
        // The corners are distinct, so the first contour point that is one
        // of them names it: one scan that stops there.
        let corners = [quad[0], quad[1], quad[2], quad[3]];
        let first = contour
            .points
            .iter()
            .find_map(|p| corners.iter().position(|corner| corner == p))
            .unwrap_or(0);
        quad.rotate_left(first);
        scratch.output.clear();
        scratch.output.extend_from_slice(&quad);
    }
    hull.clear();
    scratch.hull_points = hull;
    scratch.input_hull_quad = quad;
}

/// Contours whose larger bounding-box side is below this keep a hull
/// fallback quad only when they fill [`SMALL_HULL_QUAD_MIN_FILL`] of it.
/// Below this size a marker's traced outline steps at pixel scale, so
/// Douglas-Peucker keeps five to eight vertices on a clean marker as well as
/// on a texture blob, and the fill tells the two apart.
pub(crate) const SMALL_HULL_FALLBACK_SIDE: u32 = 16;

/// The least share of its hull fallback quad a small contour
/// ([`SMALL_HULL_FALLBACK_SIDE`]) must enclose.
pub(crate) const SMALL_HULL_QUAD_MIN_FILL: f32 = 0.88;

/// How the hull fallback treats one contour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HullFallback {
    /// Below `min_side` (or `min_side` 0): no fallback.
    Off,
    /// The fallback quad stands as fitted.
    On,
    /// A small contour: the fallback quad stands when the contour fills
    /// enough of it.
    Filled,
}

/// The hull fallback for a contour with `measurement`: on when its larger
/// bounding-box side reaches `min_side` (0 turns it off), with the fill check
/// below [`SMALL_HULL_FALLBACK_SIDE`].
fn hull_fallback_for(min_side: u32, measurement: ContourMeasurement) -> HullFallback {
    let side = measurement.bounds.width.max(measurement.bounds.height);
    if min_side == 0 || side < min_side {
        HullFallback::Off
    } else if side < SMALL_HULL_FALLBACK_SIDE {
        HullFallback::Filled
    } else {
        HullFallback::On
    }
}

/// Whether `contour` encloses less than [`SMALL_HULL_QUAD_MIN_FILL`] of
/// `quad`.
fn fills_too_little(contour: &[PointI], quad: &[PointI]) -> bool {
    let enclosed = signed_area2(contour).unsigned_abs() as f32 * 0.5;
    enclosed < SMALL_HULL_QUAD_MIN_FILL * polygon_area(quad)
}

/// Twice the signed area in `i128`: a term reaches 2^63 and the sum of `n`
/// terms `n` times that, past `i64`; every sum `i64` holds is unchanged.
/// Uses an exact `i32` term / `i64` accumulator fast path whenever coordinates
/// fit in `[-16384, 16383]` (all camera frames), avoiding 128-bit arithmetic
/// and `__floatuntisf` on 32-bit MCUs.
fn signed_area2(points: &[PointI]) -> i128 {
    let (Some(&first), Some(&last)) = (points.first(), points.last()) else {
        return 0;
    };
    if let Some(sum) = image_area2(points) {
        return i128::from(sum);
    }
    let cross = |a: PointI, b: PointI| {
        i128::from(i64::from(a.x) * i64::from(b.y)) - i128::from(i64::from(b.x) * i64::from(a.y))
    };
    // The closing edge last: the same integer sum as indexing `(i + 1) %
    // len`, without a division per point.
    let mut sum = 0i128;
    for pair in points.windows(2) {
        sum += cross(pair[0], pair[1]);
    }
    sum + cross(last, first)
}

pub fn approximate_quad_douglas_peucker(
    contour: &Contour,
    config: DouglasPeuckerConfig,
    scratch: &mut DouglasPeuckerQuadScratch,
) -> Option<QuadCandidate> {
    approximate_quad_douglas_peucker_with_rejection(contour, config, HullFallback::Off, scratch)
        .candidate
}

fn approximate_quad_douglas_peucker_with_rejection(
    contour: &Contour,
    config: DouglasPeuckerConfig,
    hull_fallback: HullFallback,
    scratch: &mut DouglasPeuckerQuadScratch,
) -> QuadExtraction {
    approximate_quad_douglas_peucker_timed(
        contour,
        config,
        hull_fallback,
        scratch,
        &mut eidos_core::stage_timing::NoLapClock,
        &mut crate::RunQuadsSubstageNs::default(),
    )
}

/// [`approximate_quad_douglas_peucker_with_rejection`], lapping `clock` into
/// `phases` after Douglas-Peucker and after the hull fallback.
fn approximate_quad_douglas_peucker_timed<C: eidos_core::stage_timing::StageLap>(
    contour: &Contour,
    config: DouglasPeuckerConfig,
    hull_fallback: HullFallback,
    scratch: &mut DouglasPeuckerQuadScratch,
    clock: &mut C,
    phases: &mut crate::RunQuadsSubstageNs,
) -> QuadExtraction {
    if contour.points.len() < 4 {
        return QuadExtraction {
            candidate: None,
            rejection: Some(QuadRejectionReason::NotFourHullPoints),
        };
    }
    if config.closed {
        let eps = douglas_peucker_epsilon(&contour.points, config);
        scratch.output.clear();
        if eps <= 0.0 {
            scratch.output.extend_from_slice(&contour.points);
        } else {
            // Closed DP begins with 2 endpoints and adds 1 vertex per split.
            // Stop once the vertex count already exceeds any accepted quad or
            // hull-fallback window (with 2-split safety margin for dedup).
            let mut splits = if hull_fallback == HullFallback::Off {
                4u32
            } else {
                8u32
            };
            let (start, end) = farthest_point_pair(&contour.points);
            let mut within = douglas_peucker_budget(
                &contour.points[start..=end],
                eps,
                &mut scratch.output,
                &mut splits,
            );
            if within {
                if scratch.output.len() > 1 {
                    scratch.output.dedup();
                }
                if !scratch.output.is_empty() {
                    scratch.output.pop();
                }
                let len_before = scratch.output.len();
                scratch.work.clear();
                scratch.work.extend_from_slice(&contour.points[end..]);
                scratch.work.extend_from_slice(&contour.points[..=start]);
                within =
                    douglas_peucker_budget(&scratch.work, eps, &mut scratch.output, &mut splits);
                if within {
                    if scratch.output.len() > len_before + 1 {
                        scratch.output.dedup();
                    }
                    if !scratch.output.is_empty() {
                        scratch.output.pop();
                    }
                    if let Some(first_index) = scratch
                        .output
                        .iter()
                        .position(|point| *point == contour.points[0])
                    {
                        scratch.output.rotate_left(first_index);
                    }
                }
            }
            if !within {
                clock.lap(&mut phases.douglas_peucker);
                return QuadExtraction {
                    candidate: None,
                    rejection: Some(QuadRejectionReason::NotFourHullPoints),
                };
            }
        }
    } else {
        approximate_contour_douglas_peucker_with_work(
            &contour.points,
            config,
            &mut scratch.output,
            &mut scratch.work,
        );
    }
    clock.lap(&mut phases.douglas_peucker);
    if hull_fallback != HullFallback::Off && (5..=8).contains(&scratch.output.len()) {
        hull_quad_into(contour, config, scratch);
        if hull_fallback == HullFallback::Filled
            && scratch.output.len() == 4
            && fills_too_little(&contour.points, &scratch.output)
        {
            scratch.output.clear();
        }
        clock.lap(&mut phases.hull_fallback);
    }
    if scratch.output.len() != 4 {
        return QuadExtraction {
            candidate: None,
            rejection: Some(QuadRejectionReason::NotFourHullPoints),
        };
    }
    if polygon_area(&scratch.output) <= f32::EPSILON {
        return QuadExtraction {
            candidate: None,
            rejection: Some(QuadRejectionReason::DegenerateArea),
        };
    }
    if !polygon_is_convex(&scratch.output) {
        return QuadExtraction {
            candidate: None,
            rejection: Some(QuadRejectionReason::NonConvex),
        };
    }
    QuadExtraction {
        candidate: quad_candidate_from_hull_points(&scratch.output),
        rejection: None,
    }
}

impl ContourQuadExtractor {
    /// The quad a run hull proposes (`hull` convex, in the traced contours'
    /// winding, starting where the contour starts): the closed
    /// Douglas-Peucker simplification with the extractor's tolerance, which
    /// it returns, with the candidate and its corners when exactly four
    /// vertices remain and they make a convex quad of positive area. The
    /// simplification stops once it has split more than twice (more than
    /// four vertices); below that its result is the full one.
    pub(crate) fn run_hull_quad(
        &mut self,
        hull: &[PointI],
    ) -> (f32, Option<(QuadCandidate, [PointI; 4])>) {
        let Some(config) = self.config.douglas_peucker else {
            return (0.0, None);
        };
        let eps = douglas_peucker_epsilon(hull, config);
        if hull.len() < 4 || eps <= 0.0 {
            return (eps, None);
        }
        let scratch = &mut self.approximation_scratch;
        let output = &mut scratch.output;
        output.clear();
        let (start, end) = farthest_point_pair(hull);
        let mut splits = 2u32;
        if !douglas_peucker_budget(&hull[start..=end], eps, output, &mut splits) {
            return (eps, None);
        }
        output.pop();
        let work = &mut scratch.work;
        work.clear();
        work.extend_from_slice(&hull[end..]);
        work.extend_from_slice(&hull[..=start]);
        if !douglas_peucker_budget(work, eps, output, &mut splits) {
            return (eps, None);
        }
        output.pop();
        if let Some(first) = output.iter().position(|point| *point == hull[0]) {
            output.rotate_left(first);
        }
        let output = &scratch.output;
        if output.len() != 4 || polygon_area(output) <= f32::EPSILON || !polygon_is_convex(output) {
            return (eps, None);
        }
        let corners = [output[0], output[1], output[2], output[3]];
        (
            eps,
            quad_candidate_from_hull_points(output).map(|candidate| (candidate, corners)),
        )
    }

    /// The hull-fallback size: run proposals are made for components whose
    /// larger box side reaches it (0 turns them off, as it turns the
    /// fallback off).
    pub(crate) fn hull_fallback_min_side(&self) -> u32 {
        self.config.hull_fallback_min_side
    }

    pub fn new(config: ContourQuadExtractionConfig) -> Self {
        Self {
            config,
            candidates: QuadCandidates::default(),
            approximation_scratch: DouglasPeuckerQuadScratch::default(),
            last_report: ContourQuadExtractionReport::default(),
        }
    }

    pub fn config(&self) -> ContourQuadExtractionConfig {
        self.config
    }

    pub fn apply(&mut self, contours: &Contours) -> (&QuadCandidates, ContourQuadExtractionReport) {
        self.apply_with_measurement_iter(contours, contours.items.iter().map(measure_contour))
    }

    pub fn apply_with_measurements(
        &mut self,
        contours: &Contours,
        measurements: &ContourMeasurements,
    ) -> EidosResult<(&QuadCandidates, ContourQuadExtractionReport)> {
        if contours.items.len() != measurements.items.len() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "quad extraction contour measurements must align one-to-one with contours",
            });
        }
        Ok(self.apply_with_measurement_iter(contours, measurements.items.iter().copied()))
    }

    pub fn apply_with_measurements_no_report(
        &mut self,
        contours: &Contours,
        measurements: &ContourMeasurements,
    ) -> EidosResult<&QuadCandidates> {
        if contours.items.len() != measurements.items.len() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "quad extraction contour measurements must align one-to-one with contours",
            });
        }
        self.candidates.items.clear();
        for (contour, measurement) in contours
            .items
            .iter()
            .zip(measurements.items.iter().copied())
        {
            if contour.points.len() < self.config.min_points {
                continue;
            }
            if measurement.bounds.width < self.config.min_width
                || measurement.bounds.height < self.config.min_height
            {
                continue;
            }
            let candidate = if contour.points.len() == 4 {
                quad_candidate_with_scratch(contour, &mut self.approximation_scratch)
            } else if let Some(config) = self.config.douglas_peucker {
                approximate_quad_douglas_peucker_with_rejection(
                    contour,
                    config,
                    hull_fallback_for(self.config.hull_fallback_min_side, measurement),
                    &mut self.approximation_scratch,
                )
                .candidate
            } else {
                quad_candidate_with_scratch(contour, &mut self.approximation_scratch)
            };
            if let Some(candidate) = candidate {
                self.candidates.items.push(candidate);
            }
        }
        Ok(&self.candidates)
    }

    pub fn for_each_with_measurements_no_report<F>(
        &mut self,
        contours: &Contours,
        measurements: &ContourMeasurements,
        mut visit: F,
    ) -> EidosResult<usize>
    where
        F: FnMut(QuadCandidate),
    {
        if contours.items.len() != measurements.items.len() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "quad extraction contour measurements must align one-to-one with contours",
            });
        }
        let mut accepted = 0usize;
        for (contour, measurement) in contours
            .items
            .iter()
            .zip(measurements.items.iter().copied())
        {
            if let Some(candidate) = self.candidate_no_report(contour, measurement) {
                visit(candidate);
                accepted = accepted.saturating_add(1);
            }
        }
        Ok(accepted)
    }

    /// The quad candidate of one contour, with the same size gates and
    /// approximation as [`ContourQuadExtractor::for_each_with_measurements_no_report`].
    /// [`Self::candidate_no_report`] for the run path, lapping its phase
    /// clock after Douglas-Peucker and the hull fallback.
    #[inline(never)]
    pub(crate) fn candidate_no_report_timed(
        &mut self,
        contour: &Contour,
        measurement: ContourMeasurement,
        clock: &mut crate::run_outer_contours::PhaseClock,
        phases: &mut crate::RunQuadsSubstageNs,
    ) -> Option<QuadCandidate> {
        if contour.points.len() < self.config.min_points {
            return None;
        }
        if measurement.bounds.width < self.config.min_width
            || measurement.bounds.height < self.config.min_height
        {
            return None;
        }
        if contour.points.len() == 4 {
            quad_candidate_with_scratch(contour, &mut self.approximation_scratch)
        } else if let Some(config) = self.config.douglas_peucker {
            approximate_quad_douglas_peucker_timed(
                contour,
                config,
                hull_fallback_for(self.config.hull_fallback_min_side, measurement),
                &mut self.approximation_scratch,
                clock,
                phases,
            )
            .candidate
        } else {
            quad_candidate_with_scratch(contour, &mut self.approximation_scratch)
        }
    }

    pub(crate) fn candidate_no_report(
        &mut self,
        contour: &Contour,
        measurement: ContourMeasurement,
    ) -> Option<QuadCandidate> {
        if contour.points.len() < self.config.min_points {
            return None;
        }
        if measurement.bounds.width < self.config.min_width
            || measurement.bounds.height < self.config.min_height
        {
            return None;
        }
        if contour.points.len() == 4 {
            quad_candidate_with_scratch(contour, &mut self.approximation_scratch)
        } else if let Some(config) = self.config.douglas_peucker {
            approximate_quad_douglas_peucker_with_rejection(
                contour,
                config,
                hull_fallback_for(self.config.hull_fallback_min_side, measurement),
                &mut self.approximation_scratch,
            )
            .candidate
        } else {
            quad_candidate_with_scratch(contour, &mut self.approximation_scratch)
        }
    }

    fn apply_with_measurement_iter(
        &mut self,
        contours: &Contours,
        measurements: impl Iterator<Item = ContourMeasurement>,
    ) -> (&QuadCandidates, ContourQuadExtractionReport) {
        self.candidates.items.clear();
        self.last_report = ContourQuadExtractionReport {
            contour_count: contours.items.len(),
            contour_point_count: 0,
            accepted_count: 0,
            rejected_count: 0,
            below_min_points_count: 0,
            below_min_bounds_count: 0,
            approximation_not_four_count: 0,
            non_convex_count: 0,
            degenerate_area_count: 0,
        };
        for (contour, measurement) in contours.items.iter().zip(measurements) {
            let point_count = contour.points.len();
            self.last_report.contour_point_count = self
                .last_report
                .contour_point_count
                .saturating_add(point_count);
            if point_count < self.config.min_points {
                self.last_report.below_min_points_count =
                    self.last_report.below_min_points_count.saturating_add(1);
                self.last_report.rejected_count = self.last_report.rejected_count.saturating_add(1);
                continue;
            }
            if measurement.bounds.width < self.config.min_width
                || measurement.bounds.height < self.config.min_height
            {
                self.last_report.below_min_bounds_count =
                    self.last_report.below_min_bounds_count.saturating_add(1);
                self.last_report.rejected_count = self.last_report.rejected_count.saturating_add(1);
                continue;
            }
            let candidate = if contour.points.len() == 4 {
                quad_candidate_with_scratch(contour, &mut self.approximation_scratch)
            } else if let Some(config) = self.config.douglas_peucker {
                let extraction = approximate_quad_douglas_peucker_with_rejection(
                    contour,
                    config,
                    hull_fallback_for(self.config.hull_fallback_min_side, measurement),
                    &mut self.approximation_scratch,
                );
                if extraction.candidate.is_none() {
                    record_quad_rejection(&mut self.last_report, extraction.rejection);
                }
                extraction.candidate
            } else {
                let candidate =
                    quad_candidate_with_scratch(contour, &mut self.approximation_scratch);
                if candidate.is_none() {
                    record_quad_rejection(
                        &mut self.last_report,
                        Some(QuadRejectionReason::NotFourHullPoints),
                    );
                }
                candidate
            };
            let Some(candidate) = candidate else {
                self.last_report.rejected_count = self.last_report.rejected_count.saturating_add(1);
                continue;
            };
            self.candidates.items.push(candidate);
            self.last_report.accepted_count = self.last_report.accepted_count.saturating_add(1);
        }
        (&self.candidates, self.last_report)
    }
}

fn douglas_peucker_epsilon(points: &[PointI], config: DouglasPeuckerConfig) -> f32 {
    match config.epsilon_policy {
        DouglasPeuckerEpsilonPolicy::Absolute => config.epsilon,
        DouglasPeuckerEpsilonPolicy::PerimeterFraction { fraction, min } => {
            (polygon_perimeter(points, config.closed) * fraction).max(min)
        }
    }
}

fn douglas_peucker_closed(
    points: &[PointI],
    epsilon: f32,
    output: &mut Vec<PointI>,
    work: &mut Vec<PointI>,
) {
    if points.len() <= 2 {
        output.extend_from_slice(points);
        return;
    }
    let (start, end) = farthest_point_pair(points);
    debug_assert!(start < end);
    douglas_peucker_append(&points[start..=end], epsilon, output);
    if !output.is_empty() {
        output.pop();
    }

    work.clear();
    work.extend_from_slice(&points[end..]);
    work.extend_from_slice(&points[..=start]);
    douglas_peucker_append(work, epsilon, output);
    if !output.is_empty() {
        output.pop();
    }

    if let Some(first_index) = output.iter().position(|point| *point == points[0]) {
        output.rotate_left(first_index);
    }
}

fn farthest_point_pair(points: &[PointI]) -> (usize, usize) {
    // The first index of each extreme of x, y, x + y and x - y. One pass
    // takes the eight extremes, a second the lowest index at which each is
    // reached: the same indices as tracking them with strict comparisons.
    // Each pass is a set of plain min/max reductions over the points, which
    // the compiler vectorises across points (NEON has 32-bit lane min/max),
    // instead of a loop-carried compare-and-select chain per extreme.
    // On 32-bit ARM with NEON both passes are one asm kernel each
    // (`armv7::extreme_indices`), on AArch64 NEON intrinsics
    // (`neon::extreme_indices`, fewer instructions than the compiler's
    // vectorised passes), and on RISC-V with V one RVV kernel each
    // (`rvv::extreme_indices`), with the same indices.
    #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
    let first = armv7::extreme_indices(points).unwrap_or_else(|| extreme_indices_scalar(points));
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    let first = rvv::extreme_indices(points).unwrap_or_else(|| extreme_indices_scalar(points));
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let first = neon::extreme_indices(points);
    #[cfg(not(any(
        all(feature = "neon", target_arch = "arm", target_os = "linux"),
        all(feature = "neon", target_arch = "aarch64"),
        all(feature = "rvv", target_arch = "riscv64")
    )))]
    let first = extreme_indices_scalar(points);
    let extrema = first.map(|index| index as usize);

    // Every point lies within the extremes' box, so when both of its sides
    // fit in 31 bits every squared distance fits in `i64` (at most
    // `2 (2^31 - 1)^2 < 2^63`) and equals the `i128` one: the same pairs win.
    let span_x = i64::from(points[extrema[1]].x) - i64::from(points[extrema[0]].x);
    let span_y = i64::from(points[extrema[3]].y) - i64::from(points[extrema[2]].y);
    // Spans of at most `i16::MAX` (every image below 32768 pixels a side):
    // the 28 distances fit 32-bit lanes, all at once on AArch64 NEON or x86 AVX2.
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if span_x <= i64::from(i16::MAX) && span_y <= i64::from(i16::MAX) {
        let corner = extrema.map(|index| points[index]);
        let (max, pair) = neon::extreme_pair_distances(&corner, &first);
        // As the scan: the first pair at the largest distance wins only
        // when it is farther than the first two points (a pair of one index
        // twice counts 0 here, -1 there: neither can be farther).
        if i64::from(max) > squared_distance_i64(points[0], points[1]) {
            let (i, j) = EXTREME_PAIRS[pair];
            return (extrema[i].min(extrema[j]), extrema[i].max(extrema[j]));
        }
        return (0, 1);
    }
    #[cfg(all(feature = "x86", target_arch = "x86_64"))]
    if span_x <= i64::from(i16::MAX) && span_y <= i64::from(i16::MAX) {
        let corner = extrema.map(|index| points[index]);
        if let Some((max, pair)) = x86::extreme_pair_distances(&corner, &first) {
            if i64::from(max) > squared_distance_i64(points[0], points[1]) {
                let (i, j) = EXTREME_PAIRS[pair];
                return (extrema[i].min(extrema[j]), extrema[i].max(extrema[j]));
            }
            return (0, 1);
        }
    }
    if span_x <= i64::from(i16::MAX) && span_y <= i64::from(i16::MAX) {
        return farthest_extreme_pair(points, extrema, squared_distance_i32);
    }
    farthest_extreme_pair_wide(points, extrema, span_x, span_y)
}

#[cold]
#[inline(never)]
fn farthest_extreme_pair_wide(
    points: &[PointI],
    extrema: [usize; 8],
    span_x: i64,
    span_y: i64,
) -> (usize, usize) {
    if span_x <= i64::from(i32::MAX) && span_y <= i64::from(i32::MAX) {
        farthest_extreme_pair(points, extrema, squared_distance_i64)
    } else {
        farthest_extreme_pair(points, extrema, squared_distance)
    }
}

/// [`squared_distance`] for two points whose coordinates differ by at most
/// `i16::MAX` on each axis (`2 * 32767^2 = 2_147_352_578 < i32::MAX`).
#[inline(always)]
fn squared_distance_i32(a: PointI, b: PointI) -> i32 {
    let dx = a.x - b.x;
    let dy = a.y - b.y;
    dx * dx + dy * dy
}

/// The 28 pairs `(i, j)`, `i < j < 8`, of the eight extremes, in the order
/// [`farthest_extreme_pair`] scans them.
const EXTREME_PAIRS: [(usize, usize); 28] = {
    let mut pairs = [(0, 0); 28];
    let (mut i, mut k) = (0, 0);
    while i < 8 {
        let mut j = i + 1;
        while j < 8 {
            pairs[k] = (i, j);
            k += 1;
            j += 1;
        }
        i += 1;
    }
    pairs
};

/// The farthest of the 28 pairs of `extrema` by `distance`, the first in
/// pair order on ties, with selects: which pair wins follows the contour,
/// so branches on it mispredict, and on short contours this is most of the
/// call. A pair of one point twice is skipped (its distance counts as -1,
/// below any). The eight points are read once and the pairs unrolled.
#[inline(always)]
fn farthest_extreme_pair<D: Ord + From<i8> + Copy>(
    points: &[PointI],
    extrema: [usize; 8],
    distance_of: impl Fn(PointI, PointI) -> D,
) -> (usize, usize) {
    let corner = extrema.map(|index| points[index]);
    let mut best_start = 0usize;
    let mut best_end = 1usize;
    let mut best_distance = distance_of(points[0], points[1]);
    for &(i, j) in &EXTREME_PAIRS {
        let a = extrema[i];
        let b = extrema[j];
        let distance = if a == b {
            D::from(-1)
        } else {
            distance_of(corner[i], corner[j])
        };
        let farther = distance > best_distance;
        best_start = if farther { a.min(b) } else { best_start };
        best_end = if farther { a.max(b) } else { best_end };
        best_distance = if farther { distance } else { best_distance };
    }
    (best_start, best_end)
}

/// [`squared_distance`] for two points whose coordinates differ by at most
/// `i32::MAX` on each axis, where it fits in `i64`.
#[inline(always)]
fn squared_distance_i64(a: PointI, b: PointI) -> i64 {
    let dx = i64::from(a.x) - i64::from(b.x);
    let dy = i64::from(a.y) - i64::from(b.y);
    dx * dx + dy * dy
}

/// The two scalar passes of `farthest_point_pair`: the first index of each
/// extreme of x, y, x + y and x - y (`[min x, max x, min y, max y, min x+y,
/// max x+y, min x-y, max x-y]`).
#[inline(always)]
#[cfg_attr(
    all(feature = "neon", target_arch = "aarch64", not(test)),
    allow(dead_code)
)]
fn extreme_indices_scalar(points: &[PointI]) -> [u32; 8] {
    // On x86_64 with AVX2 both passes are one kernel (`x86::extreme_indices`,
    // the same indices); this is the one dispatch point the scalar build
    // keeps unchanged.
    #[cfg(all(feature = "x86", target_arch = "x86_64"))]
    if points.len() >= 16
        && let Some(first) = x86::extreme_indices(points)
    {
        return first;
    }
    let Some(&p0) = points.first() else {
        return [u32::MAX; 8];
    };
    let mut low_x = p0.x;
    let mut high_x = p0.x;
    let mut low_y = p0.y;
    let mut high_y = p0.y;
    let mut low_sum = p0.x.saturating_add(p0.y);
    let mut high_sum = low_sum;
    let mut low_diff = p0.x.saturating_sub(p0.y);
    let mut high_diff = low_diff;
    let mut first = [0u32; 8];
    for (idx, point) in points.iter().enumerate().skip(1) {
        let i = idx as u32;
        let px = point.x;
        let py = point.y;
        let s = px.saturating_add(py);
        let d = px.saturating_sub(py);
        if px < low_x {
            low_x = px;
            first[0] = i;
        }
        if px > high_x {
            high_x = px;
            first[1] = i;
        }
        if py < low_y {
            low_y = py;
            first[2] = i;
        }
        if py > high_y {
            high_y = py;
            first[3] = i;
        }
        if s < low_sum {
            low_sum = s;
            first[4] = i;
        }
        if s > high_sum {
            high_sum = s;
            first[5] = i;
        }
        if d < low_diff {
            low_diff = d;
            first[6] = i;
        }
        if d > high_diff {
            high_diff = d;
            first[7] = i;
        }
    }
    first
}

/// Exact for every `i32` pair: uses `i64` products when differences fit in
/// `i32` (all image coordinates) and widens to `i128` only for extreme `i32`
/// differences.
#[inline]
fn squared_distance(a: PointI, b: PointI) -> i128 {
    let dx = i64::from(a.x) - i64::from(b.x);
    let dy = i64::from(a.y) - i64::from(b.y);
    if (dx.unsigned_abs() | dy.unsigned_abs()) <= 0x3FFF_FFFF {
        i128::from(dx * dx + dy * dy)
    } else {
        i128::from(dx) * i128::from(dx) + i128::from(dy) * i128::from(dy)
    }
}

fn douglas_peucker_append(points: &[PointI], epsilon: f32, output: &mut Vec<PointI>) {
    let len_before = output.len();
    douglas_peucker(points, epsilon, output);
    if output.len() > len_before + 1 {
        output.dedup();
    }
}

fn record_quad_rejection(
    report: &mut ContourQuadExtractionReport,
    rejection: Option<QuadRejectionReason>,
) {
    match rejection {
        Some(QuadRejectionReason::NotFourHullPoints) => {
            report.approximation_not_four_count =
                report.approximation_not_four_count.saturating_add(1);
        }
        Some(QuadRejectionReason::DegenerateArea) => {
            report.degenerate_area_count = report.degenerate_area_count.saturating_add(1);
        }
        Some(QuadRejectionReason::NonConvex) => {
            report.non_convex_count = report.non_convex_count.saturating_add(1);
        }
        Some(QuadRejectionReason::BelowMinimumArea | QuadRejectionReason::BelowMinimumScore)
        | None => {}
    }
}

pub fn convexity_defects(contour: &Contour) -> ConvexityDefects {
    let mut scratch = ConvexHullScratch::default();
    let mut hull_points = Vec::with_capacity(contour.points.len());
    let mut defects = ConvexityDefects::default();
    convexity_defects_into(contour, &mut scratch, &mut hull_points, &mut defects);
    defects
}

pub fn convexity_defects_into(
    contour: &Contour,
    scratch: &mut ConvexHullScratch,
    hull_points: &mut Vec<PointI>,
    defects: &mut ConvexityDefects,
) {
    convex_hull_into(contour, scratch, hull_points);
    defects.items.clear();
    if hull_points.len() < 3 || contour.points.len() <= hull_points.len() {
        return;
    }
    if defects.items.capacity() < hull_points.len() {
        defects.items.reserve(hull_points.len());
    }
    for i in 0..hull_points.len() {
        let start = hull_points[i];
        let end = hull_points[(i + 1) % hull_points.len()];
        let mut farthest = start;
        let mut depth = 0.0f32;
        for point in &contour.points {
            if hull_points.contains(point) {
                continue;
            }
            let distance = perpendicular_distance(*point, start, end);
            if distance > depth {
                depth = distance;
                farthest = *point;
            }
        }
        if depth > f32::EPSILON {
            defects.items.push(ConvexityDefect {
                start,
                end,
                farthest,
                depth,
            });
        }
    }
}

pub fn min_area_rect(contour: &Contour) -> Option<RotatedRect> {
    let hull = convex_hull(contour);
    if hull.points.is_empty() {
        return None;
    }
    if hull.points.len() == 1 {
        let point = hull.points[0];
        return Some(RotatedRect::new(
            PointF {
                x: point.x as f32,
                y: point.y as f32,
            },
            SizeF {
                width: 0.0,
                height: 0.0,
            },
            0.0,
        ));
    }
    let mut best: Option<(f32, RotatedRect)> = None;
    for i in 0..hull.points.len() {
        let a = hull.points[i];
        let b = hull.points[(i + 1) % hull.points.len()];
        // Exact for all image coordinates; avoids `i64 -> f32` (`__floatdisf`) on 32-bit MCUs.
        let dy = (b.y as f32) - (a.y as f32);
        let dx = (b.x as f32) - (a.x as f32);
        let angle = dy.atan2(dx);
        let cos = angle.cos();
        let sin = angle.sin();
        let mut min_x = f32::INFINITY;
        let mut min_y = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut max_y = f32::NEG_INFINITY;
        for point in &hull.points {
            let x = point.x as f32 * cos + point.y as f32 * sin;
            let y = -(point.x as f32) * sin + point.y as f32 * cos;
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x);
            max_y = max_y.max(y);
        }
        let width = max_x - min_x;
        let height = max_y - min_y;
        let area = width * height;
        let center_rot = PointF {
            x: (min_x + max_x) * 0.5,
            y: (min_y + max_y) * 0.5,
        };
        let center = PointF {
            x: center_rot.x * cos - center_rot.y * sin,
            y: center_rot.x * sin + center_rot.y * cos,
        };
        let rect = RotatedRect::new(center, SizeF { width, height }, angle.to_degrees());
        if best.is_none_or(|(best_area, _)| area < best_area) {
            best = Some((area, rect));
        }
    }
    best.map(|(_, rect)| rect)
}

pub fn enclosing_circle(contour: &Contour) -> Option<EnclosingCircle> {
    let first = *contour.points.first()?;
    let mut center = PointF {
        x: first.x as f32,
        y: first.y as f32,
    };
    let mut radius = 0.0f32;
    for point in &contour.points {
        let p = PointF {
            x: point.x as f32,
            y: point.y as f32,
        };
        let distance = center.distance(p);
        if distance > radius {
            let new_radius = (radius + distance) * 0.5;
            let shift = if distance <= f32::EPSILON {
                0.0
            } else {
                (new_radius - radius) / distance
            };
            center.x += (p.x - center.x) * shift;
            center.y += (p.y - center.y) * shift;
            radius = new_radius;
        }
    }
    Some(EnclosingCircle { center, radius })
}

pub fn quad_candidate(contour: &Contour) -> Option<QuadCandidate> {
    let hull = convex_hull(contour);
    quad_candidate_from_hull_points(&hull.points)
}

/// [`quad_candidate`] with the hull built in reusable scratch.
fn quad_candidate_with_scratch(
    contour: &Contour,
    scratch: &mut DouglasPeuckerQuadScratch,
) -> Option<QuadCandidate> {
    convex_hull_into(contour, &mut scratch.hull, &mut scratch.hull_points);
    quad_candidate_from_hull_points(&scratch.hull_points)
}

fn quad_candidate_from_hull_points(points: &[PointI]) -> Option<QuadCandidate> {
    if points.len() != 4 {
        return None;
    }
    let area = polygon_area(points);
    if area <= f32::EPSILON {
        return None;
    }
    let perimeter = polygon_perimeter(points, true);
    let quad = Quad::from_points_i([points[0], points[1], points[2], points[3]]);
    let bounds = quad.bounds();
    let extent = if bounds.width <= 0.0 || bounds.height <= 0.0 {
        0.0
    } else {
        area / (bounds.width * bounds.height)
    };
    Some(QuadCandidate {
        quad,
        area,
        perimeter,
        score: extent.clamp(0.0, 1.0),
    })
}

pub fn extract_quad_candidate(contour: &Contour, config: QuadExtractionConfig) -> QuadExtraction {
    let hull = convex_hull(contour);
    if hull.points.len() != 4 {
        return QuadExtraction {
            candidate: None,
            rejection: Some(QuadRejectionReason::NotFourHullPoints),
        };
    }
    let Some(candidate) = quad_candidate_from_hull_points(&hull.points) else {
        return QuadExtraction {
            candidate: None,
            rejection: Some(QuadRejectionReason::DegenerateArea),
        };
    };
    if candidate.area < config.min_area {
        return QuadExtraction {
            candidate: None,
            rejection: Some(QuadRejectionReason::BelowMinimumArea),
        };
    }
    if candidate.score < config.min_score {
        return QuadExtraction {
            candidate: None,
            rejection: Some(QuadRejectionReason::BelowMinimumScore),
        };
    }
    QuadExtraction {
        candidate: Some(candidate),
        rejection: None,
    }
}

pub fn rotated_rects_intersect(a: RotatedRect, b: RotatedRect) -> bool {
    let a_corners = a.corners();
    let b_corners = b.corners();
    !has_separating_axis(&a_corners, &b_corners) && !has_separating_axis(&b_corners, &a_corners)
}
#[cfg(test)]
mod tests {
    use super::*;

    /// The one-pass extreme search `farthest_point_pair` replaced: strict
    /// comparisons per extreme, then the farthest pair with branches.
    fn farthest_point_pair_reference(points: &[PointI]) -> (usize, usize) {
        let lanes = |point: PointI| {
            [
                point.x,
                point.y,
                point.x.saturating_add(point.y),
                point.x.saturating_sub(point.y),
            ]
        };
        let mut low = lanes(points[0]);
        let mut high = low;
        let mut low_index = [0usize; 4];
        let mut high_index = [0usize; 4];
        for (index, point) in points.iter().enumerate().skip(1) {
            let values = lanes(*point);
            for lane in 0..4 {
                if values[lane] < low[lane] {
                    low[lane] = values[lane];
                    low_index[lane] = index;
                }
                if values[lane] > high[lane] {
                    high[lane] = values[lane];
                    high_index[lane] = index;
                }
            }
        }
        let extrema = [
            low_index[0],
            high_index[0],
            low_index[1],
            high_index[1],
            low_index[2],
            high_index[2],
            low_index[3],
            high_index[3],
        ];
        let (mut best_start, mut best_end) = (0, 1);
        let mut best_distance = squared_distance(points[0], points[1]);
        for i in 0..8 {
            for j in i + 1..8 {
                let (a, b) = (extrema[i], extrema[j]);
                if a == b {
                    continue;
                }
                let distance = squared_distance(points[a], points[b]);
                if distance > best_distance {
                    best_start = a.min(b);
                    best_end = a.max(b);
                    best_distance = distance;
                }
            }
        }
        (best_start, best_end)
    }

    fn signed_area2_reference(points: &[PointI]) -> i128 {
        let mut sum = 0i128;
        for (index, a) in points.iter().enumerate() {
            let b = points[(index + 1) % points.len()];
            sum += i128::from(a.x) * i128::from(b.y) - i128::from(b.x) * i128::from(a.y);
        }
        sum
    }

    /// Twice the signed area holds its sum when the terms pass `i64`.
    #[test]
    fn signed_area2_holds_its_sum_across_the_i32_range() {
        let p = |x, y| PointI { x, y };
        let square = [
            p(i32::MIN, i32::MIN),
            p(i32::MAX, i32::MIN),
            p(i32::MAX, i32::MAX),
            p(i32::MIN, i32::MAX),
        ];
        let side = i128::from(i32::MAX) - i128::from(i32::MIN);
        assert_eq!(signed_area2(&square), 2 * side * side);
        let reversed: Vec<PointI> = square.iter().rev().copied().collect();
        assert_eq!(signed_area2(&reversed), -2 * side * side);
    }

    #[test]
    fn image_areas_are_exact_up_to_15_bits_and_none_past_them() {
        let p = |x, y| PointI { x, y };
        for side in [1, 500, 32_766, 32_767] {
            let square = [
                p(-side, -side),
                p(side, -side),
                p(side, side),
                p(-side, side),
            ];
            let want = signed_area2_reference(&square);
            assert_eq!(image_area2(&square).map(i128::from), Some(want));
            // One coordinate past the range, wherever it is.
            for at in 0..4 {
                for out in [p(32_768, 0), p(0, -32_768), p(i32::MIN, i32::MAX)] {
                    let mut wide = square;
                    wide[at] = out;
                    assert_eq!(image_area2(&wide), None, "{wide:?}");
                    assert_eq!(signed_area2(&wide), signed_area2_reference(&wide));
                }
            }
        }
    }

    #[test]
    fn farthest_pair_and_area_match_the_one_pass_forms() {
        let mut state = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = |bound: u32| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state % u64::from(bound)) as i32
        };
        for case in 0..5000 {
            let len = 2 + next(90) as usize;
            // Small spreads give many tied extremes and repeated points; the
            // last two put the box's side at 32767 and 32768, either side of
            // the 32-bit lane distances.
            let spread: i32 = [3, 8, 64, 2000, 32768, 32769][case % 6];
            let mut points: Vec<PointI> = (0..len)
                .map(|_| PointI {
                    x: next(spread as u32) - spread / 2,
                    y: next(spread as u32) - spread / 2,
                })
                .collect();
            if case % 97 == 0 {
                // Near i32::MAX: x + y saturates, differences stay small.
                for point in &mut points {
                    point.x += i32::MAX - 4096 - spread;
                    point.y += i32::MAX - 4096 - spread;
                }
            }
            assert_eq!(
                farthest_point_pair(&points),
                farthest_point_pair_reference(&points),
                "case {case} {points:?}"
            );
            if case % 97 != 0 {
                assert_eq!(signed_area2(&points), signed_area2_reference(&points));
            }
        }
        assert_eq!(signed_area2(&[]), 0);
        // Boxes wider than 31 bits take the 128-bit distances.
        for case in 0..2000 {
            let len = 2 + next(40) as usize;
            let points: Vec<PointI> = (0..len)
                .map(|_| {
                    let wide = |v: i32| (v - 500).saturating_mul(4_294_967 + case);
                    PointI {
                        x: wide(next(1000)),
                        y: wide(next(1000)),
                    }
                })
                .collect();
            assert_eq!(
                farthest_point_pair(&points),
                farthest_point_pair_reference(&points),
                "wide case {case} {points:?}"
            );
        }
    }

    #[test]
    fn points_sort_as_their_coordinate_pairs() {
        let at = [i32::MIN, -70_000, -1, 0, 1, 70_000, i32::MAX];
        let mut points: Vec<PointI> = at
            .iter()
            .flat_map(|&x| at.iter().rev().map(move |&y| PointI { x, y }))
            .collect();
        points.reverse();
        let mut want = points.clone();
        want.sort_by_key(|point| (point.x, point.y));
        sort_points_by_xy(&mut points);
        assert_eq!(points, want);
        want.sort_by_key(|point| (point.y, point.x));
        sort_points_by_yx(&mut points);
        assert_eq!(points, want);
    }

    #[test]
    fn u64_to_f32_exact_matches_cast_bit_for_bit() {
        let edges = [
            0u64,
            1,
            u64::from(u32::MAX) - 1,
            u64::from(u32::MAX),
            u64::from(u32::MAX) + 1,
            (1u64 << 32) + (1u64 << 8),
            (1u64 << 32) + (1u64 << 8) - 1,
            (1u64 << 32) + (1u64 << 8) + 1,
            (1u64 << 53) - 1,
            1u64 << 53,
            (1u64 << 53) + 1,
            u64::MAX - (1u64 << 40),
            u64::MAX - (1u64 << 39),
            u64::MAX - 1,
            u64::MAX,
        ];
        for v in edges {
            assert_eq!(
                u64_to_f32_exact(v).to_bits(),
                (v as f32).to_bits(),
                "edge v={v:#x}"
            );
        }
        // Tie-to-even boundary sweep across every bit length 33..=64.
        for bit_len in 33u32..=64 {
            let shift = bit_len - 24;
            let base = 1u64 << (bit_len - 1);
            let half = 1u64 << (shift - 1);
            for mant_lsb in [0u64, 1, 2, 3, (1u64 << 23) - 1] {
                let top = base | (mant_lsb << shift);
                for delta in [0u64, 1, half - 1, half, half + 1, (1u64 << shift) - 1] {
                    let v = top.saturating_add(delta);
                    assert_eq!(
                        u64_to_f32_exact(v).to_bits(),
                        (v as f32).to_bits(),
                        "bit_len={bit_len} v={v:#x}"
                    );
                }
            }
        }
    }
}
