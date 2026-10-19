//! Edge-fit sub-pixel corner refinement for dark quads on a light
//! background.
//!
//! For each side of a quad, luma is sampled along the side's outward normal
//! at points spread along the side, an edge point is found on each profile,
//! a total-least-squares line is fit through those points and neighbouring
//! lines are intersected.
//!
//! A wide first pass (radius 6 % of the side, 3..12 px, a point every four
//! pixels over the middle 70 % of the side) takes the strongest dark-to-light
//! step of each profile, with parabolic sub-sample interpolation; it
//! recovers corners that polygon approximation or a 2x-downscaled candidate
//! search cut off. One or two polishing passes (two below 32 px of side)
//! then sample a point every two pixels (at most `max_side_samples`) over
//! the middle 90 % of the side, take the centroid of the positive gradient
//! inside a window of a tenth of the side (1.5..3 px) and fit each line
//! weighted by the gradient mass, as AprilTag's edge refinement does; the
//! centroid uses the whole blurred edge instead of its peak and roughly
//! halves the corner jitter on noisy frames.

use crate::decode::luma_plane::StridedLuma;
use crate::{
    ArucoDetections, ArucoQuad, ArucoQuads, EidosResult, PointF, RefinedCorners, RefinedQuad,
};
use eidos_core::{EidosError, FrameLease};

/// Profile samples along the normal are this far apart, in pixels.
const PROFILE_STEP: f32 = 0.5;
/// Longest profile: a search radius up to `(MAX_PROFILE - 1) / 4` pixels.
const MAX_PROFILE: usize = 64;
/// Most edge points fit per side.
const MAX_SIDE_SAMPLES: usize = 64;
/// Shortest side the refiner accepts, in pixels.
const MIN_SIDE_LENGTH: f32 = 8.0;
/// Polishing passes after the first pass: two on small quads, whose few
/// edge points leave the first polish noisier, one from
/// [`ONE_POLISH_SIDE`] px of mean side up.
const POLISH_PASSES: usize = 2;
const ONE_POLISH_SIDE: f32 = 32.0;
/// Polish window radius as a fraction of the side, and its smallest value.
const POLISH_RATE: f32 = 0.1;
const MIN_POLISH_RADIUS: f32 = 1.5;
/// Radius of the decoder retry's single peak polish.
const RETRY_POLISH_RADIUS: f32 = 1.5;
/// Edge points per pixel of side: the stage's first pass, which the
/// polish then corrects, the decoder retry's first pass, whose corners are
/// read as they are, and the polishing passes.
const STAGE_WIDE_DENSITY: f32 = 0.25;
const RETRY_WIDE_DENSITY: f32 = 0.5;
const POLISH_DENSITY: f32 = 0.5;

/// Tuning of [`CornerRefiner`].
#[derive(Clone, Copy, Debug, PartialEq, eidos_core::OpParams)]
pub struct CornerRefinerConfig {
    /// First-pass search radius as a fraction of the side length. Polygon
    /// approximation can cut a corner by several percent of the side; 6 %
    /// stays well under one cell of a 4x4 or 36h11 marker, so inner bit
    /// edges are out of reach.
    #[param(default = 0.06, range(0.0, 0.5))]
    pub search_rate: f32,
    /// Bounds of the first-pass radius in pixels; the lower bound covers the
    /// error of quads found on a 2x or 4x downscaled plane. `max_radius` is
    /// capped at 15.75.
    #[param(default = 3.0, range(0.5, 15.75))]
    pub min_radius: f32,
    #[param(default = 12.0, range(0.5, 15.75))]
    pub max_radius: f32,
    /// Largest radius of the polishing passes, whose window is a tenth of
    /// the side (at least 1.5 px); `0.0` skips them.
    #[param(default = 3.0, range(0.0, 15.75))]
    pub polish_radius: f32,
    /// Weakest accepted step, as the central luma difference across one
    /// pixel (two profile steps).
    #[param(default = 4.0, range(0.0, 255.0))]
    pub min_step: f32,
    /// Most edge points per side (at most 64): the first pass takes one
    /// every four pixels of side, at least 4, and the polishing passes one
    /// every two pixels, at least 8.
    #[param(default = 32, range(4, 64))]
    pub max_side_samples: usize,
}

impl CornerRefinerConfig {
    pub const DEFAULT: Self = Self {
        search_rate: 0.06,
        min_radius: 3.0,
        max_radius: 12.0,
        polish_radius: 3.0,
        min_step: 4.0,
        max_side_samples: 32,
    };
}

impl Default for CornerRefinerConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

pub struct CornerRefineArgs<'a> {
    /// One-byte luma frame (R8, GREY or NV12), tight or strided, read in
    /// place: the full-resolution frame the detections are in.
    pub frame: &'a FrameLease,
    pub detections: &'a ArucoDetections,
}

pub struct CornerRefineQuadsArgs<'a> {
    pub frame: &'a FrameLease,
    pub quads: &'a ArucoQuads,
}

/// Input of [`CornerRefiner::apply_corners_into`]: sub-pixel corners to
/// refine further, for example the output of a decoder's
/// `apply_subpixel_into`.
pub struct CornerRefineCornersArgs<'a> {
    pub frame: &'a FrameLease,
    pub corners: &'a RefinedCorners,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CornerRefineReport {
    pub input_count: usize,
    /// Quads whose first pass succeeded.
    pub refined_count: usize,
    /// Quads that kept their input corners.
    pub unrefined_count: usize,
    /// Refined quads whose polishing pass failed and kept the first pass.
    pub polish_fallback_count: usize,
    /// Sub-step times and sample counts with the `stage-timing` feature,
    /// zero without it.
    pub substage_ns: crate::RefineSubstageNs,
}

/// Sub-pixel corner refinement stage. Holds no per-frame state besides the
/// last report; the caller holds the output, and a call makes no heap
/// allocation once `out.items` has grown to the input count.
pub struct CornerRefiner {
    config: CornerRefinerConfig,
    last_report: CornerRefineReport,
}

impl CornerRefiner {
    pub fn new(config: CornerRefinerConfig) -> Self {
        Self {
            config,
            last_report: CornerRefineReport::default(),
        }
    }

    pub fn config(&self) -> CornerRefinerConfig {
        self.config
    }

    pub fn last_report(&self) -> CornerRefineReport {
        self.last_report
    }

    /// Refines the corners of every detection into `out.items`, one entry
    /// per detection in the same order.
    pub fn apply_into(
        &mut self,
        args: CornerRefineArgs<'_>,
        out: &mut RefinedCorners,
    ) -> EidosResult<()> {
        let plane = refine_plane(args.frame)?;
        self.last_report = CornerRefineReport {
            input_count: args.detections.items.len(),
            ..CornerRefineReport::default()
        };
        out.items.clear();
        out.items.reserve(args.detections.items.len());
        for detection in &args.detections.items {
            let refined = refine_quad(plane, &detection.quad, self.config, &mut self.last_report);
            out.items.push(refined);
        }
        Ok(())
    }

    /// [`Self::apply_into`] for undecoded quads.
    pub fn apply_quads_into(
        &mut self,
        args: CornerRefineQuadsArgs<'_>,
        out: &mut RefinedCorners,
    ) -> EidosResult<()> {
        let plane = refine_plane(args.frame)?;
        self.last_report = CornerRefineReport {
            input_count: args.quads.items.len(),
            ..CornerRefineReport::default()
        };
        out.items.clear();
        out.items.reserve(args.quads.items.len());
        for quad in &args.quads.items {
            let refined = refine_quad(plane, quad, self.config, &mut self.last_report);
            out.items.push(refined);
        }
        Ok(())
    }

    /// [`Self::apply_quads_into`] starting from sub-pixel corners. An entry
    /// whose refinement fails keeps its input corners and `refined` flag.
    pub fn apply_corners_into(
        &mut self,
        args: CornerRefineCornersArgs<'_>,
        out: &mut RefinedCorners,
    ) -> EidosResult<()> {
        let plane = refine_plane(args.frame)?;
        self.last_report = CornerRefineReport {
            input_count: args.corners.items.len(),
            ..CornerRefineReport::default()
        };
        out.items.clear();
        out.items.reserve(args.corners.items.len());
        for input in &args.corners.items {
            let refined = refine_from(plane, *input, self.config, &mut self.last_report);
            out.items.push(refined);
        }
        Ok(())
    }
}

impl Default for CornerRefiner {
    fn default() -> Self {
        Self::new(CornerRefinerConfig::DEFAULT)
    }
}

fn refine_plane(frame: &FrameLease) -> EidosResult<StridedLuma<'_>> {
    StridedLuma::from_frame(frame)?.ok_or(EidosError::InvalidFrameDescriptor {
        reason: "corner refinement needs a one-byte luma plane (R8, GREY or NV12)",
    })
}

fn refine_quad(
    plane: StridedLuma<'_>,
    quad: &ArucoQuad,
    config: CornerRefinerConfig,
    report: &mut CornerRefineReport,
) -> RefinedQuad {
    refine_from(plane, RefinedQuad::unrefined(quad), config, report)
}

/// Refines `coarse`; on failure returns it unchanged.
fn refine_from(
    plane: StridedLuma<'_>,
    coarse: RefinedQuad,
    config: CornerRefinerConfig,
    report: &mut CornerRefineReport,
) -> RefinedQuad {
    // Tags of at least BAND_MIN_SIDE px: the all-pixel band fit, which beats
    // the polished profile fit there on the synthetic renders; smaller tags
    // keep the profile path. A failed band fit falls through to it.
    if mean_side(coarse.corners) >= BAND_MIN_SIDE
        && let Some(corners) = band_refine(plane, coarse.corners)
    {
        report.refined_count += 1;
        return RefinedQuad {
            corners,
            refined: true,
        };
    }
    let mut clock = crate::stage_record::StageClock::start();
    let phases = &mut report.substage_ns;
    let Some(first) = refine_pass_timed(
        plane,
        coarse.corners,
        Pass::Wide(STAGE_WIDE_DENSITY),
        config,
        &mut clock,
        phases,
    ) else {
        report.unrefined_count += 1;
        return coarse;
    };
    if crate::stage_record::StageClock::LIVE {
        phases.corners += 4;
    }
    report.refined_count += 1;
    let corners = if config.polish_radius > 0.0 {
        let phases = &mut report.substage_ns;
        match polish(plane, first, config, &mut clock, phases) {
            Some(polished) => polished,
            None => {
                report.polish_fallback_count += 1;
                first
            }
        }
    } else {
        first
    };
    RefinedQuad {
        corners,
        refined: true,
    }
}

/// The decoder's corner retry: the first pass of [`CornerRefiner`] and,
/// unless `polish_radius` is `0.0`, one peak polish of
/// [`RETRY_POLISH_RADIUS`]; `None` when the first pass fails. A failed polish
/// keeps the first pass. The retry only resamples the grid, so it keeps the
/// cheaper peak fit, whose corners decode the same tags.
pub(crate) fn refine_corners(
    plane: StridedLuma<'_>,
    corners: [PointF; 4],
    config: CornerRefinerConfig,
) -> Option<[PointF; 4]> {
    let first = refine_pass(plane, corners, Pass::Wide(RETRY_WIDE_DENSITY), config)?;
    if config.polish_radius > 0.0 {
        return Some(
            refine_pass(plane, first, Pass::Peak(RETRY_POLISH_RADIUS), config).unwrap_or(first),
        );
    }
    Some(first)
}

/// One refinement pass: how far each profile reaches and how its edge
/// point is found.
#[derive(Clone, Copy)]
enum Pass {
    /// The first pass: radius `search_rate` of the side, strongest step,
    /// this many edge points per pixel of side.
    Wide(f32),
    /// Strongest step within this radius.
    Peak(f32),
    /// Gradient centroid within a tenth of the side, at most this radius.
    Centroid(f32),
}

/// Polishing passes on the first pass's `corners`: one or
/// [`POLISH_PASSES`] gradient-centroid line fits; `None` when the first of them fails, and a
/// later failure keeps the pass before it.
fn polish<C: StageLapLive>(
    plane: StridedLuma<'_>,
    corners: [PointF; 4],
    config: CornerRefinerConfig,
    clock: &mut C,
    phases: &mut crate::RefineSubstageNs,
) -> Option<[PointF; 4]> {
    let pass = Pass::Centroid(config.polish_radius);
    let mut current = refine_pass_timed(plane, corners, pass, config, clock, phases)?;
    let perimeter = (0..4)
        .map(|k| distance(current[k], current[(k + 1) % 4]))
        .sum::<f32>();
    let passes = if perimeter >= 4.0 * ONE_POLISH_SIDE {
        1
    } else {
        POLISH_PASSES
    };
    for _ in 1..passes {
        match refine_pass_timed(plane, current, pass, config, clock, phases) {
            Some(next) => current = next,
            None => break,
        }
    }
    Some(current)
}

/// A fitted line: a point on it and its unit direction.
#[derive(Clone, Copy)]
struct Line {
    point: PointF,
    dir: PointF,
}

fn refine_pass(
    plane: StridedLuma<'_>,
    corners: [PointF; 4],
    pass: Pass,
    config: CornerRefinerConfig,
) -> Option<[PointF; 4]> {
    refine_pass_timed(
        plane,
        corners,
        pass,
        config,
        &mut eidos_core::stage_timing::NoLapClock,
        &mut crate::RefineSubstageNs::default(),
    )
}

/// [`refine_pass`], lapping `clock` into `phases` after each side's edge
/// profiles, after each line fit and after the intersections; counts the
/// profile loads when the clock is live.
fn refine_pass_timed<C: StageLapLive>(
    plane: StridedLuma<'_>,
    corners: [PointF; 4],
    pass: Pass,
    config: CornerRefinerConfig,
    clock: &mut C,
    phases: &mut crate::RefineSubstageNs,
) -> Option<[PointF; 4]> {
    let max_samples = config.max_side_samples.clamp(4, MAX_SIDE_SAMPLES);
    let centre = PointF {
        x: (corners[0].x + corners[1].x + corners[2].x + corners[3].x) * 0.25,
        y: (corners[0].y + corners[1].y + corners[2].y + corners[3].y) * 0.25,
    };
    let mut max_radius = 0.0f32;
    let mut lines = [Line {
        point: PointF::default(),
        dir: PointF::default(),
    }; 4];
    let mut points = [PointF::default(); MAX_SIDE_SAMPLES];
    let mut weights = [1.0f32; MAX_SIDE_SAMPLES];
    for side in 0..4 {
        let (a, b) = (corners[side], corners[(side + 1) % 4]);
        let length = distance(a, b);
        if length.is_nan() || length < MIN_SIDE_LENGTH {
            return None;
        }
        let dir = PointF {
            x: (b.x - a.x) / length,
            y: (b.y - a.y) / length,
        };
        let mut normal = PointF {
            x: -dir.y,
            y: dir.x,
        };
        let mid = PointF {
            x: (a.x + b.x) * 0.5,
            y: (a.y + b.y) * 0.5,
        };
        if (mid.x - centre.x) * normal.x + (mid.y - centre.y) * normal.y < 0.0 {
            normal = PointF {
                x: -normal.x,
                y: -normal.y,
            };
        }
        // The centroid window is a tenth of the side, on the profile grid so
        // it is centred on the current line: wide enough to hold the
        // blurred edge, short of the next cell edge inward.
        let centroid = matches!(pass, Pass::Centroid(_));
        let side_radius = match pass {
            Pass::Wide(_) => {
                (config.search_rate * length).clamp(config.min_radius, config.max_radius)
            }
            Pass::Peak(radius) => radius,
            Pass::Centroid(largest) => {
                ((POLISH_RATE * length).clamp(MIN_POLISH_RADIUS, largest.max(MIN_POLISH_RADIUS))
                    / PROFILE_STEP)
                    .round()
                    * PROFILE_STEP
            }
        }
        .min(((MAX_PROFILE - 1) as f32 * PROFILE_STEP) * 0.5);
        max_radius = max_radius.max(side_radius);
        let (samples, span) = match pass {
            Pass::Centroid(_) => (
                ((length * POLISH_DENSITY) as usize).clamp(8, max_samples.max(8)),
                0.9,
            ),
            Pass::Wide(density) => (((length * density) as usize).clamp(4, max_samples), 0.7),
            Pass::Peak(_) => (((length / 2.0) as usize).clamp(4, max_samples), 0.7),
        };
        let mut count = 0usize;
        for k in 0..samples {
            let t = (1.0 - span) * 0.5 + span * k as f32 / (samples - 1) as f32;
            let p = PointF {
                x: (b.x - a.x) * t + a.x,
                y: (b.y - a.y) * t + a.y,
            };
            if C::LIVE {
                // Four plane bytes per bilinear profile sample.
                phases.sample_loads +=
                    4 * (((2.0 * side_radius / PROFILE_STEP) as u64 + 1).min(MAX_PROFILE as u64));
            }
            if let Some((offset, weight)) =
                edge_offset(plane, p, normal, side_radius, config.min_step, centroid)
            {
                points[count] = PointF {
                    x: normal.x * offset + p.x,
                    y: normal.y * offset + p.y,
                };
                weights[count] = if centroid { weight } else { 1.0 };
                count += 1;
            }
        }
        clock.lap(&mut phases.edges);
        if count < samples / 2 + 1 {
            return None;
        }
        lines[side] = fit_line(&points[..count], &weights[..count]);
        clock.lap(&mut phases.fit);
    }
    let mut refined = [PointF::default(); 4];
    for corner in 0..4 {
        let Some(point) = intersect(lines[(corner + 3) % 4], lines[corner]) else {
            clock.lap(&mut phases.intersect);
            return None;
        };
        refined[corner] = point;
        if distance(refined[corner], corners[corner]) > 2.0 * max_radius {
            clock.lap(&mut phases.intersect);
            return None;
        }
    }
    clock.lap(&mut phases.intersect);
    Some(refined)
}

/// A lap clock that says whether it measures, so the timed pass counts its
/// samples only when it does.
trait StageLapLive: eidos_core::stage_timing::StageLap {
    const LIVE: bool;
}

impl StageLapLive for eidos_core::stage_timing::LapClock {
    const LIVE: bool = true;
}

impl StageLapLive for eidos_core::stage_timing::NoLapClock {
    const LIVE: bool = false;
}

/// Signed distance along `normal` from `p` to the dark-to-light edge within
/// `radius`, and the edge's weight: with `centroid`, the centroid of the
/// positive gradient and its sum, else the strongest step with parabolic
/// sub-sample interpolation and its height. `None` when the strongest step
/// is under `min_step`.
fn edge_offset(
    plane: StridedLuma<'_>,
    p: PointF,
    normal: PointF,
    radius: f32,
    min_step: f32,
    centroid: bool,
) -> Option<(f32, f32)> {
    let n = ((2.0 * radius / PROFILE_STEP) as usize + 1).min(MAX_PROFILE);
    if n < 3 {
        return None;
    }
    let mut values = [0.0f32; MAX_PROFILE];
    let start = PointF {
        x: p.x - normal.x * radius,
        y: p.y - normal.y * radius,
    };
    let step = PointF {
        x: normal.x * PROFILE_STEP,
        y: normal.y * PROFILE_STEP,
    };
    let last = (n - 1) as f32;
    let end = (step.x * last + start.x, step.y * last + start.y);
    if plane.segment_is_interior((start.x, start.y), end) {
        plane.bilinear_interior_steps((start.x, start.y), (step.x, step.y), &mut values[..n]);
    } else {
        for (j, value) in values.iter_mut().enumerate().take(n) {
            let s = j as f32;
            *value = plane.bilinear(step.x * s + start.x, step.y * s + start.y);
        }
    }
    // Central differences over j in 1..n-1; gradient index g is profile
    // index g + 1. On ties the last maximum wins.
    let gradient_at = |g: usize| values[g + 2] - values[g];
    let gradient_len = n - 2;
    let mut best = 0usize;
    let mut peak = gradient_at(0);
    for g in 1..gradient_len {
        let value = gradient_at(g);
        if value >= peak {
            peak = value;
            best = g;
        }
    }
    if peak.is_nan() || peak < min_step {
        return None;
    }
    if centroid {
        let (mut sum, mut moment) = (0.0f32, 0.0f32);
        for g in 0..gradient_len {
            let value = gradient_at(g);
            if value > 0.0 {
                sum += value;
                moment += value * (g + 1) as f32;
            }
        }
        return Some((-radius + moment / sum * PROFILE_STEP, sum));
    }
    let mut shift = 0.0f32;
    if best > 0 && best + 1 < gradient_len {
        let (left, right) = (gradient_at(best - 1), gradient_at(best + 1));
        let denom = left - 2.0 * peak + right;
        if denom.abs() > f32::EPSILON {
            shift = (0.5 * (left - right) / denom).clamp(-0.5, 0.5);
        }
    }
    Some((
        -radius + (best + 1) as f32 * PROFILE_STEP + shift * PROFILE_STEP,
        peak,
    ))
}

/// Total least squares line through `points`.
fn fit_line(points: &[PointF], weights: &[f32]) -> Line {
    let (mut total, mut sum_x, mut sum_y) = (0.0f32, 0.0f32, 0.0f32);
    for (point, &w) in points.iter().zip(weights) {
        total += w;
        sum_x += w * point.x;
        sum_y += w * point.y;
    }
    let mean = PointF {
        x: sum_x / total,
        y: sum_y / total,
    };
    let (mut sxx, mut sxy, mut syy) = (0.0f32, 0.0f32, 0.0f32);
    for (point, &w) in points.iter().zip(weights) {
        let (dx, dy) = (point.x - mean.x, point.y - mean.y);
        sxx += w * dx * dx;
        sxy += w * dx * dy;
        syy += w * dy * dy;
    }
    let angle = 0.5 * (2.0 * sxy).atan2(sxx - syy);
    let (sin, cos) = angle.sin_cos();
    Line {
        point: mean,
        dir: PointF { x: cos, y: sin },
    }
}

fn intersect(first: Line, second: Line) -> Option<PointF> {
    let (p, d) = (first.point, first.dir);
    let (q, e) = (second.point, second.dir);
    let cross = d.x * e.y - d.y * e.x;
    if cross.is_nan() || cross.abs() < 1e-3 {
        return None;
    }
    let t = ((q.x - p.x) * e.y - (q.y - p.y) * e.x) / cross;
    Some(PointF {
        x: d.x * t + p.x,
        y: d.y * t + p.y,
    })
}

#[inline(always)]
fn distance(a: PointF, b: PointF) -> f32 {
    (a.x - b.x).hypot(a.y - b.y)
}

/// Experiment: the current refiner's quad entry, for the accuracy harness.
#[cfg(test)]
pub(crate) fn refine_quad_plane(
    plane: StridedLuma<'_>,
    quad: &ArucoQuad,
    config: CornerRefinerConfig,
) -> RefinedQuad {
    refine_quad(plane, quad, config, &mut CornerRefineReport::default())
}

#[cfg(test)]
/// Experiment: every pixel of a band around each side votes for its line.
/// Samples on a 1 px grid across the side's middle 80 %, perpendicular
/// offsets -`radius`..=`radius` px; each sample's weight is the squared
/// outward luma step (dark to light only), and each side is one weighted
/// total least squares fit. Two passes; the second re-centres on the first.
pub(crate) fn refine_quad_band(
    plane: StridedLuma<'_>,
    quad: &ArucoQuad,
    config: CornerRefinerConfig,
) -> RefinedQuad {
    let coarse = RefinedQuad::unrefined(quad).corners;
    let mut current = coarse;
    for radius in [BAND_RADIUS, BAND_RADIUS_LAST] {
        match band_pass(plane, current, radius) {
            Some(next) => current = next,
            None => {
                return RefinedQuad {
                    corners: coarse,
                    refined: false,
                };
            }
        }
    }
    let _ = config;
    RefinedQuad {
        corners: current,
        refined: true,
    }
}

/// Tags whose mean side is at least this many pixels take the band fit.
/// Crossover on the synthetic size sweep: at 24 px the profile fit is still
/// marginally better (0.177 against 0.185 px), from 28 px the band fit is.
const BAND_MIN_SIDE: f32 = 26.0;

fn mean_side(corners: [PointF; 4]) -> f32 {
    (0..4)
        .map(|k| distance(corners[k], corners[(k + 1) % 4]))
        .sum::<f32>()
        * 0.25
}

/// The band fit's two passes, `None` when either fails.
fn band_refine(plane: StridedLuma<'_>, coarse: [PointF; 4]) -> Option<[PointF; 4]> {
    band_pass(plane, coarse, BAND_RADIUS).and_then(|next| band_pass(plane, next, BAND_RADIUS_LAST))
}

/// Band half-width of the first and second band pass, in pixels.
const BAND_RADIUS: i32 = 3;
const BAND_RADIUS_LAST: i32 = 2;

fn band_pass(plane: StridedLuma<'_>, corners: [PointF; 4], radius: i32) -> Option<[PointF; 4]> {
    let centre = PointF {
        x: (corners[0].x + corners[1].x + corners[2].x + corners[3].x) * 0.25,
        y: (corners[0].y + corners[1].y + corners[2].y + corners[3].y) * 0.25,
    };
    let mut lines = [Line {
        point: PointF::default(),
        dir: PointF::default(),
    }; 4];
    for side in 0..4 {
        let (a, b) = (corners[side], corners[(side + 1) % 4]);
        let length = distance(a, b);
        if length.is_nan() || length < MIN_SIDE_LENGTH {
            return None;
        }
        let dir = PointF {
            x: (b.x - a.x) / length,
            y: (b.y - a.y) / length,
        };
        let mut normal = PointF {
            x: -dir.y,
            y: dir.x,
        };
        let mid = PointF {
            x: (a.x + b.x) * 0.5,
            y: (a.y + b.y) * 0.5,
        };
        if (mid.x - centre.x) * normal.x + (mid.y - centre.y) * normal.y < 0.0 {
            normal = PointF {
                x: -normal.x,
                y: -normal.y,
            };
        }
        // Accumulators relative to the side's midpoint, in f64.
        let (mut total, mut sum_x, mut sum_y) = (0.0f64, 0.0f64, 0.0f64);
        let (mut sum_xx, mut sum_xy, mut sum_yy) = (0.0f64, 0.0f64, 0.0f64);
        let steps = (length * 0.8) as i32;
        for k in 0..=steps {
            let t = 0.1 * length + k as f32 * (0.8 * length / steps.max(1) as f32);
            let along = PointF {
                x: a.x + dir.x * t,
                y: a.y + dir.y * t,
            };
            for s in -radius..=radius {
                let offset = s as f32;
                let q = PointF {
                    x: along.x + normal.x * offset,
                    y: along.y + normal.y * offset,
                };
                let outside = plane.bilinear(q.x + normal.x, q.y + normal.y);
                let inside = plane.bilinear(q.x - normal.x, q.y - normal.y);
                let step = f64::from(outside - inside);
                if step <= 0.0 {
                    continue;
                }
                let w = step * step;
                let (x, y) = (f64::from(q.x - mid.x), f64::from(q.y - mid.y));
                total += w;
                sum_x += w * x;
                sum_y += w * y;
                sum_xx += w * x * x;
                sum_xy += w * x * y;
                sum_yy += w * y * y;
            }
        }
        if total <= 0.0 {
            return None;
        }
        let (mx, my) = (sum_x / total, sum_y / total);
        let sxx = sum_xx - total * mx * mx;
        let sxy = sum_xy - total * mx * my;
        let syy = sum_yy - total * my * my;
        let angle = 0.5 * (2.0 * sxy).atan2(sxx - syy);
        lines[side] = Line {
            point: PointF {
                x: (mx as f32) + mid.x,
                y: (my as f32) + mid.y,
            },
            dir: PointF {
                x: angle.cos() as f32,
                y: angle.sin() as f32,
            },
        };
    }
    let mut refined = [PointF::default(); 4];
    for corner in 0..4 {
        let point = intersect(lines[(corner + 3) % 4], lines[corner])?;
        if distance(point, corners[corner]) > 2.0 * radius as f32 + 2.0 {
            return None;
        }
        refined[corner] = point;
    }
    Some(refined)
}
