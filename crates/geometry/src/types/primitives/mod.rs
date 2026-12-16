use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PointI {
    pub x: i32,
    pub y: i32,
}

/// `repr(C)`, so a slice of points is also a slice of interleaved `x, y`
/// floats.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct PointF {
    pub x: f32,
    pub y: f32,
}

impl PointF {
    /// The coordinates of `points` as interleaved `x, y` floats.
    #[allow(unsafe_code)]
    pub(crate) fn interleaved(points: &[Self]) -> &[f32] {
        const {
            assert!(size_of::<Self>() == size_of::<[f32; 2]>());
            assert!(align_of::<Self>() == align_of::<f32>());
        }
        // SAFETY: `PointF` is `repr(C)` with two `f32` fields and, as
        // asserted above, no padding, so `points` spans exactly
        // `2 * points.len()` initialized, aligned floats.
        unsafe { core::slice::from_raw_parts(points.as_ptr().cast::<f32>(), 2 * points.len()) }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RectI {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RectF {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LineSegment {
    pub start: PointF,
    pub end: PointF,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FitLineF {
    pub point: PointF,
    pub dir: PointF,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Quad {
    pub corners: [PointF; 4],
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RotatedRect {
    pub center: PointF,
    pub size: SizeF,
    pub angle_degrees: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SizeF {
    pub width: f32,
    pub height: f32,
}

impl RectI {
    pub fn is_empty(self) -> bool {
        self.width == 0 || self.height == 0
    }

    pub fn right(self) -> i32 {
        self.x.saturating_add(self.width as i32)
    }

    pub fn bottom(self) -> i32 {
        self.y.saturating_add(self.height as i32)
    }

    pub fn contains(self, point: PointI) -> bool {
        point.x >= self.x && point.y >= self.y && point.x < self.right() && point.y < self.bottom()
    }

    pub fn intersects(self, other: Self) -> bool {
        !self.intersection(other).is_empty()
    }

    pub fn intersection(self, other: Self) -> Self {
        let x0 = self.x.max(other.x);
        let y0 = self.y.max(other.y);
        let x1 = self.right().min(other.right());
        let y1 = self.bottom().min(other.bottom());
        if x1 <= x0 || y1 <= y0 {
            return Self {
                x: x0,
                y: y0,
                width: 0,
                height: 0,
            };
        }
        Self {
            x: x0,
            y: y0,
            width: (x1 - x0) as u32,
            height: (y1 - y0) as u32,
        }
    }

    pub fn clipped_to(self, bounds: Self) -> Self {
        self.intersection(bounds)
    }

    pub fn to_frame_roi(self) -> EidosResult<FrameRoi> {
        if self.x < 0 || self.y < 0 || self.width == 0 || self.height == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "ROI must have non-negative origin and non-zero dimensions",
            });
        }
        Ok(FrameRoi {
            x: self.x as u32,
            y: self.y as u32,
            width: self.width,
            height: self.height,
        })
    }
}

impl PointF {
    pub fn distance_squared(self, other: Self) -> f32 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        dx * dx + dy * dy
    }

    pub fn distance(self, other: Self) -> f32 {
        self.distance_squared(other).sqrt()
    }
}

impl From<PointI> for PointF {
    fn from(point: PointI) -> Self {
        Self {
            x: point.x as f32,
            y: point.y as f32,
        }
    }
}

impl LineSegment {
    pub fn new(start: PointF, end: PointF) -> Self {
        Self { start, end }
    }

    pub fn vector(self) -> PointF {
        PointF {
            x: self.end.x - self.start.x,
            y: self.end.y - self.start.y,
        }
    }

    pub fn length_squared(self) -> f32 {
        self.start.distance_squared(self.end)
    }

    pub fn length(self) -> f32 {
        self.length_squared().sqrt()
    }

    pub fn midpoint(self) -> PointF {
        PointF {
            x: (self.start.x + self.end.x) * 0.5,
            y: (self.start.y + self.end.y) * 0.5,
        }
    }
}

impl FitLineF {
    pub fn new(point: PointF, dir: PointF) -> Self {
        Self { point, dir }
    }

    pub fn from_tuples(point: (f32, f32), dir: (f32, f32)) -> Self {
        Self {
            point: PointF {
                x: point.0,
                y: point.1,
            },
            dir: PointF { x: dir.0, y: dir.1 },
        }
    }

    pub fn point_tuple(self) -> (f32, f32) {
        (self.point.x, self.point.y)
    }

    pub fn dir_tuple(self) -> (f32, f32) {
        (self.dir.x, self.dir.y)
    }
}

pub fn fit_line_pca_f32(points: &[(f32, f32)]) -> Option<FitLineF> {
    if points.len() < 2 {
        return None;
    }
    let mut mean_x = 0.0f32;
    let mut mean_y = 0.0f32;
    for point in points {
        mean_x += point.0;
        mean_y += point.1;
    }
    let inv = 1.0 / points.len() as f32;
    mean_x *= inv;
    mean_y *= inv;

    let mut sxx = 0.0f32;
    let mut syy = 0.0f32;
    let mut sxy = 0.0f32;
    for point in points {
        let dx = point.0 - mean_x;
        let dy = point.1 - mean_y;
        sxx += dx * dx;
        syy += dy * dy;
        sxy += dx * dy;
    }
    let theta = 0.5 * (2.0 * sxy).atan2(sxx - syy);
    let dir = PointF {
        x: theta.cos(),
        y: theta.sin(),
    };
    if !dir.x.is_finite() || !dir.y.is_finite() {
        return None;
    }
    Some(FitLineF {
        point: PointF {
            x: mean_x,
            y: mean_y,
        },
        dir,
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThresholdOuterSideLineArgs<'a> {
    pub points: [(f32, f32); 4],
    pub side: usize,
    pub threshold: f32,
    pub search: i32,
    pub samples: usize,
    pub min_delta: f32,
    pub min_fraction: f32,
    pub gray: &'a [u8],
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ThresholdOuterSideLineConfig;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ThresholdOuterSideLineReport {
    pub accepted: bool,
    pub fallback: bool,
    pub point_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ThresholdOuterSideLineScratch {
    edge_points: Vec<(f32, (f32, f32))>,
    deviations: Vec<f32>,
    filtered: Vec<(f32, f32)>,
}

pub struct ThresholdOuterSideLineFinder;

impl ThresholdOuterSideLineFinder {
    pub fn find(
        args: ThresholdOuterSideLineArgs<'_>,
        _config: ThresholdOuterSideLineConfig,
        scratch: &mut ThresholdOuterSideLineScratch,
    ) -> (Option<FitLineF>, ThresholdOuterSideLineReport) {
        threshold_outer_side_line(args, scratch)
    }
}

pub type ThresholdOuterSideLineCleanArgs<'a> = ThresholdOuterSideLineArgs<'a>;
pub type ThresholdOuterSideLineCleanConfig = ThresholdOuterSideLineConfig;
pub type ThresholdOuterSideLineCleanReport = ThresholdOuterSideLineReport;
pub type ThresholdOuterSideLineCleanScratch = ThresholdOuterSideLineScratch;

pub struct ThresholdOuterSideLineCleaner;

impl ThresholdOuterSideLineCleaner {
    pub fn find(
        args: ThresholdOuterSideLineCleanArgs<'_>,
        config: ThresholdOuterSideLineCleanConfig,
        scratch: &mut ThresholdOuterSideLineCleanScratch,
    ) -> (Option<FitLineF>, ThresholdOuterSideLineCleanReport) {
        ThresholdOuterSideLineFinder::find(args, config, scratch)
    }
}

fn threshold_outer_side_line(
    args: ThresholdOuterSideLineArgs<'_>,
    scratch: &mut ThresholdOuterSideLineScratch,
) -> (Option<FitLineF>, ThresholdOuterSideLineReport) {
    let side = args.side & 3;
    let a = args.points[side];
    let b = args.points[(side + 1) & 3];
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let len = (dx * dx + dy * dy).sqrt();
    if len <= 1.0e-6 {
        return (None, ThresholdOuterSideLineReport::default());
    }
    let fallback = FitLineF::from_tuples(a, (dx / len, dy / len));
    let screen_clockwise = signed_area2_points_f32(args.points) > 0.0;
    let (nx, ny) = if screen_clockwise {
        (dy / len, -dx / len)
    } else {
        (-dy / len, dx / len)
    };
    let module = len / 6.0;
    let outward = (args.search as f32).min(3.0f32.max(module * 0.70));
    let inward = (args.search as f32).min(4.0f32.max(module * 1.45));
    let step = 0.5f32;
    let offset_count = ((outward + inward) / step).ceil().max(2.0) as usize;
    let needed = (args.samples as f32 * args.min_fraction).ceil().max(3.0) as usize;
    scratch.edge_points.clear();
    scratch.edge_points.reserve(args.samples);

    for sample in 0..args.samples {
        let t = 0.10 + 0.80 * (sample as f32 + 0.5) / args.samples as f32;
        let base_x = a.0 + dx * t;
        let base_y = a.1 + dy * t;
        let mut sampled: [(f32, f32); 57] = [(0.0, 0.0); 57];
        let mut sampled_count = 0usize;
        for offset_index in 0..=offset_count.min(56) {
            let mut offset = outward - offset_index as f32 * step;
            if offset < -inward {
                offset = -inward;
            }
            if let Some(value) = sample_gray_nearest_u8(
                args.gray,
                args.width,
                args.height,
                base_x + nx * offset,
                base_y + ny * offset,
            ) {
                sampled[sampled_count] = (offset, f32::from(value));
                sampled_count += 1;
            }
        }
        if sampled_count < 4 {
            continue;
        }

        let mut best_score = f32::NEG_INFINITY;
        let mut best_offset = None::<f32>;
        for pair in 0..sampled_count.saturating_sub(1) {
            let (outer_offset, outer_value) = sampled[pair];
            let (inner_offset, inner_value) = sampled[pair + 1];
            let delta = outer_value - inner_value;
            let crosses = outer_value >= args.threshold && inner_value <= args.threshold;
            if crosses && delta >= args.min_delta {
                let denom = outer_value - inner_value;
                let ratio = if denom.abs() > 1.0e-6 {
                    ((outer_value - args.threshold) / denom).clamp(0.0, 1.0)
                } else {
                    0.5
                };
                best_offset = Some(outer_offset + (inner_offset - outer_offset) * ratio);
                best_score = delta;
                break;
            }
            let score =
                delta - (args.threshold - outer_value).max(0.0) * 0.15 - inner_offset.abs() * 0.04;
            if score > best_score {
                best_score = score;
                best_offset = Some((outer_offset + inner_offset) * 0.5);
            }
        }
        let Some(best_offset) = best_offset else {
            continue;
        };
        if best_score < args.min_delta {
            continue;
        }
        scratch.edge_points.push((
            best_offset,
            (base_x + nx * best_offset, base_y + ny * best_offset),
        ));
    }

    if scratch.edge_points.len() < needed {
        return (
            Some(fallback),
            ThresholdOuterSideLineReport {
                accepted: true,
                fallback: true,
                point_count: scratch.edge_points.len(),
            },
        );
    }
    scratch.edge_points.sort_by(|a, b| a.0.total_cmp(&b.0));
    let median_offset = scratch.edge_points[scratch.edge_points.len() / 2].0;
    scratch.deviations.clear();
    scratch.deviations.extend(
        scratch
            .edge_points
            .iter()
            .map(|(offset, _)| (*offset - median_offset).abs()),
    );
    scratch.deviations.sort_by(|a, b| a.total_cmp(b));
    let mad = (scratch.deviations[scratch.deviations.len() / 2] * 2.5).max(1.0);
    scratch.filtered.clear();
    for (offset, point) in &scratch.edge_points {
        if (*offset - median_offset).abs() <= mad {
            scratch.filtered.push(*point);
        }
    }
    if scratch.filtered.len() < needed {
        scratch.filtered.clear();
        scratch
            .filtered
            .extend(scratch.edge_points.iter().map(|(_, point)| *point));
    }
    let line = fit_line_pca_f32(&scratch.filtered).unwrap_or(fallback);
    (
        Some(line),
        ThresholdOuterSideLineReport {
            accepted: true,
            fallback: false,
            point_count: scratch.filtered.len(),
        },
    )
}

fn sample_gray_nearest_u8(data: &[u8], width: usize, height: usize, x: f32, y: f32) -> Option<u8> {
    if width == 0 || height == 0 || data.len() < width.saturating_mul(height) {
        return None;
    }
    let sx = x.round() as i32;
    let sy = y.round() as i32;
    if sx < 0 || sy < 0 || sx >= width as i32 || sy >= height as i32 {
        return None;
    }
    Some(data[sy as usize * width + sx as usize])
}

pub fn intersect_fit_lines_f32(a: FitLineF, b: FitLineF) -> Option<PointF> {
    let cross = a.dir.x * b.dir.y - a.dir.y * b.dir.x;
    if cross.abs() < 1.0e-5 {
        return None;
    }
    let dx = b.point.x - a.point.x;
    let dy = b.point.y - a.point.y;
    let t = (dx * b.dir.y - dy * b.dir.x) / cross;
    Some(PointF {
        x: a.point.x + a.dir.x * t,
        y: a.point.y + a.dir.y * t,
    })
}

pub fn signed_area2_points_f32(points: [(f32, f32); 4]) -> f32 {
    let mut area2 = 0.0f32;
    for index in 0..4 {
        let a = points[index];
        let b = points[(index + 1) & 3];
        area2 += a.0 * b.1 - b.0 * a.1;
    }
    area2
}

#[derive(Clone, Copy, Debug)]
pub struct PointQuadIBoundingSizeGateArgs {
    pub corners: [PointI; 4],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PointQuadIBoundingSizeGateConfig {
    pub min_area: usize,
    pub max_area: usize,
    pub min_side: usize,
    pub max_side: usize,
    pub max_aspect_x100: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PointQuadIBoundingSizeGateReport {
    pub width: usize,
    pub height: usize,
    pub area: usize,
    pub passes: bool,
}

#[derive(Default)]
pub struct PointQuadIBoundingSizeGateScratch;

pub struct PointQuadIBoundingSizeGate {
    config: PointQuadIBoundingSizeGateConfig,
}

pub type PointQuadIBoundingSizeGateCleanArgs = PointQuadIBoundingSizeGateArgs;
pub type PointQuadIBoundingSizeGateCleanConfig = PointQuadIBoundingSizeGateConfig;
pub type PointQuadIBoundingSizeGateCleanReport = PointQuadIBoundingSizeGateReport;
pub type PointQuadIBoundingSizeGateCleanScratch = PointQuadIBoundingSizeGateScratch;

pub struct PointQuadIBoundingSizeGateCleaner {
    config: PointQuadIBoundingSizeGateCleanConfig,
}

pub struct PointQuadIFromFitLinesArgs {
    pub original: [PointI; 4],
    pub lines: [FitLineF; 4],
    pub frame_width: usize,
    pub frame_height: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct PointQuadIFromFitLinesConfig {
    pub frame_slop: f32,
    pub min_area2_abs: i64,
    pub max_corner_move: f32,
}

impl Default for PointQuadIFromFitLinesConfig {
    fn default() -> Self {
        Self {
            frame_slop: 2.0,
            min_area2_abs: 32,
            max_corner_move: 14.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PointQuadIFromFitLinesReport {
    pub accepted: bool,
}

#[derive(Default)]
pub struct PointQuadIFromFitLinesScratch;

pub struct PointQuadIFromFitLinesFinder;

pub type PointQuadIFromFitLinesCleanArgs = PointQuadIFromFitLinesArgs;
pub type PointQuadIFromFitLinesCleanConfig = PointQuadIFromFitLinesConfig;
pub type PointQuadIFromFitLinesCleanReport = PointQuadIFromFitLinesReport;
pub type PointQuadIFromFitLinesCleanScratch = PointQuadIFromFitLinesScratch;

pub struct PointQuadIFromFitLinesCleaner;

impl PointQuadIFromFitLinesFinder {
    pub fn find(
        args: PointQuadIFromFitLinesArgs,
        config: PointQuadIFromFitLinesConfig,
        _scratch: &mut PointQuadIFromFitLinesScratch,
    ) -> PointQuadIFromFitLinesReport {
        Self::find_corners(args, config, _scratch).1
    }

    pub fn find_corners(
        args: PointQuadIFromFitLinesArgs,
        config: PointQuadIFromFitLinesConfig,
        _scratch: &mut PointQuadIFromFitLinesScratch,
    ) -> (Option<[PointI; 4]>, PointQuadIFromFitLinesReport) {
        let mut corners = [PointI { x: 0, y: 0 }; 4];
        for (index, corner) in corners.iter_mut().enumerate() {
            let point =
                match intersect_fit_lines_f32(args.lines[(index + 3) & 3], args.lines[index]) {
                    Some(point) => point,
                    None => return (None, PointQuadIFromFitLinesReport { accepted: false }),
                };
            if point.x < -config.frame_slop
                || point.y < -config.frame_slop
                || point.x > args.frame_width as f32 + config.frame_slop - 1.0
                || point.y > args.frame_height as f32 + config.frame_slop - 1.0
            {
                return (None, PointQuadIFromFitLinesReport { accepted: false });
            }
            *corner = PointI {
                x: point.x.round() as i32,
                y: point.y.round() as i32,
            };
        }
        if point_quad_i_area2_abs(corners) < config.min_area2_abs {
            return (None, PointQuadIFromFitLinesReport { accepted: false });
        }
        for (before, after) in args.original.iter().zip(corners.iter()) {
            let dx = (i64::from(after.x) - i64::from(before.x)) as f32;
            let dy = (i64::from(after.y) - i64::from(before.y)) as f32;
            if (dx * dx + dy * dy).sqrt() > config.max_corner_move {
                return (None, PointQuadIFromFitLinesReport { accepted: false });
            }
        }
        (
            Some(corners),
            PointQuadIFromFitLinesReport { accepted: true },
        )
    }
}

impl PointQuadIFromFitLinesCleaner {
    pub fn find(
        args: PointQuadIFromFitLinesCleanArgs,
        config: PointQuadIFromFitLinesCleanConfig,
        scratch: &mut PointQuadIFromFitLinesCleanScratch,
    ) -> PointQuadIFromFitLinesCleanReport {
        PointQuadIFromFitLinesFinder::find(args, config, scratch)
    }

    pub fn find_corners(
        args: PointQuadIFromFitLinesCleanArgs,
        config: PointQuadIFromFitLinesCleanConfig,
        scratch: &mut PointQuadIFromFitLinesCleanScratch,
    ) -> (Option<[PointI; 4]>, PointQuadIFromFitLinesCleanReport) {
        PointQuadIFromFitLinesFinder::find_corners(args, config, scratch)
    }
}

impl PointQuadIBoundingSizeGate {
    pub fn new(config: PointQuadIBoundingSizeGateConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> PointQuadIBoundingSizeGateConfig {
        self.config
    }

    pub fn evaluate(
        &self,
        args: PointQuadIBoundingSizeGateArgs,
        _scratch: &mut PointQuadIBoundingSizeGateScratch,
    ) -> PointQuadIBoundingSizeGateReport {
        let (width, height) = point_quad_i_bounding_size(args.corners);
        let area = width.saturating_mul(height);
        let mut passes = width >= self.config.min_side
            && height >= self.config.min_side
            && area >= self.config.min_area
            && (self.config.max_side == 0
                || (width <= self.config.max_side && height <= self.config.max_side))
            && (self.config.max_area == 0 || area <= self.config.max_area);

        if passes && self.config.max_aspect_x100 > 0 {
            let min_side = width.min(height).max(1);
            let max_side = width.max(height);
            passes = max_side.saturating_mul(100)
                <= min_side.saturating_mul(self.config.max_aspect_x100);
        }

        PointQuadIBoundingSizeGateReport {
            width,
            height,
            area,
            passes,
        }
    }
}

impl Default for PointQuadIBoundingSizeGate {
    fn default() -> Self {
        Self::new(PointQuadIBoundingSizeGateConfig::default())
    }
}

impl PointQuadIBoundingSizeGateCleaner {
    pub fn new(config: PointQuadIBoundingSizeGateCleanConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> PointQuadIBoundingSizeGateCleanConfig {
        self.config
    }

    pub fn evaluate(
        &self,
        args: PointQuadIBoundingSizeGateCleanArgs,
        scratch: &mut PointQuadIBoundingSizeGateCleanScratch,
    ) -> PointQuadIBoundingSizeGateCleanReport {
        PointQuadIBoundingSizeGate::new(self.config).evaluate(args, scratch)
    }
}

impl Default for PointQuadIBoundingSizeGateCleaner {
    fn default() -> Self {
        Self::new(PointQuadIBoundingSizeGateCleanConfig::default())
    }
}

pub fn point_quad_i_center(corners: [PointI; 4]) -> PointF {
    let mut x = 0.0f32;
    let mut y = 0.0f32;
    for point in corners {
        x += point.x as f32;
        y += point.y as f32;
    }
    PointF {
        x: x * 0.25,
        y: y * 0.25,
    }
}

pub fn point_quad_i_sample_bilinear(corners: [PointI; 4], u: f32, v: f32) -> PointF {
    let p00 = corners[0];
    let p10 = corners[1];
    let p11 = corners[2];
    let p01 = corners[3];
    let top_x = lerp_f32(p00.x as f32, p10.x as f32, u);
    let top_y = lerp_f32(p00.y as f32, p10.y as f32, u);
    let bottom_x = lerp_f32(p01.x as f32, p11.x as f32, u);
    let bottom_y = lerp_f32(p01.y as f32, p11.y as f32, u);
    PointF {
        x: lerp_f32(top_x, bottom_x, v),
        y: lerp_f32(top_y, bottom_y, v),
    }
}

pub fn point_quad_i_contains_f32(corners: [PointI; 4], point: PointF) -> bool {
    let mut sign = 0i8;
    for index in 0..4 {
        let a = corners[index];
        let b = corners[(index + 1) & 3];
        let cross = (i64::from(b.x) - i64::from(a.x)) as f32 * (point.y - a.y as f32)
            - (i64::from(b.y) - i64::from(a.y)) as f32 * (point.x - a.x as f32);
        if cross.abs() <= f32::EPSILON {
            continue;
        }
        let current = if cross > 0.0 { 1 } else { -1 };
        if sign == 0 {
            sign = current;
        } else if sign != current {
            return false;
        }
    }
    true
}

pub fn point_i_distance_x100(a: PointI, b: PointI) -> i64 {
    let dx = i64::from(a.x) - i64::from(b.x);
    let dy = i64::from(a.y) - i64::from(b.y);
    (((dx * dx + dy * dy) as f64).sqrt() * 100.0).round() as i64
}

pub fn point_i_distance(a: PointI, b: PointI) -> f32 {
    let dx = (i64::from(b.x) - i64::from(a.x)) as f32;
    let dy = (i64::from(b.y) - i64::from(a.y)) as f32;
    (dx * dx + dy * dy).sqrt()
}

pub fn point_f32_distance(a: (f32, f32), b: (f32, f32)) -> f32 {
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    (dx * dx + dy * dy).sqrt()
}

pub fn point_i_side_angle(a: PointI, b: PointI) -> f32 {
    ((i64::from(b.y) - i64::from(a.y)) as f32).atan2((i64::from(b.x) - i64::from(a.x)) as f32)
}

pub fn angle_parallel_delta(a: f32, b: f32) -> f32 {
    let pi = core::f32::consts::PI;
    let two_pi = pi * 2.0;
    let delta = (a - b + pi).rem_euclid(two_pi) - pi;
    let delta = delta.abs();
    delta.min((pi - delta).abs())
}

pub fn lerp_point_i_ratio(a: PointI, b: PointI, num: i32, den: i32) -> PointI {
    let den = den.max(1);
    PointI {
        x: (a.x.saturating_mul(den - num) + b.x.saturating_mul(num) + den / 2) / den,
        y: (a.y.saturating_mul(den - num) + b.y.saturating_mul(num) + den / 2) / den,
    }
}

pub fn point_i_add_sub(a: PointI, b: PointI, sub: PointI) -> PointI {
    PointI {
        x: a.x.saturating_add(b.x).saturating_sub(sub.x),
        y: a.y.saturating_add(b.y).saturating_sub(sub.y),
    }
}

pub fn point_quad_i_from_bounds(min_x: i32, min_y: i32, max_x: i32, max_y: i32) -> [PointI; 4] {
    [
        PointI { x: max_x, y: max_y },
        PointI { x: min_x, y: max_y },
        PointI { x: min_x, y: min_y },
        PointI { x: max_x, y: min_y },
    ]
}

#[inline(always)]
pub fn point_quad_i_key_packed(corners: [PointI; 4]) -> u128 {
    let mut key = 0u128;
    for point in corners {
        key = (key << 16) | u128::from((point.x as i16) as u16);
        key = (key << 16) | u128::from((point.y as i16) as u16);
    }
    key
}

#[inline(always)]
pub fn point_quad_i_center_x4(corners: [PointI; 4]) -> (i32, i32) {
    let mut x = 0i32;
    let mut y = 0i32;
    for point in corners {
        x = x.saturating_add(point.x);
        y = y.saturating_add(point.y);
    }
    (x, y)
}

pub fn point_quad_i_near_center_x4(
    corners: [PointI; 4],
    centers_x4: &[(i32, i32)],
    max_dist_x4_2: i64,
) -> bool {
    if max_dist_x4_2 <= 0 || centers_x4.is_empty() {
        return false;
    }
    let center = point_quad_i_center_x4(corners);
    centers_x4.iter().any(|existing_center| {
        let dx = i64::from(center.0.saturating_sub(existing_center.0));
        let dy = i64::from(center.1.saturating_sub(existing_center.1));
        dx.saturating_mul(dx).saturating_add(dy.saturating_mul(dy)) <= max_dist_x4_2
    })
}

pub fn point_quad_i_avg_corner_dist2(a: [PointI; 4], b: [PointI; 4]) -> f32 {
    let mut sum = 0.0;
    for (a, b) in a.iter().zip(&b) {
        let dx = (i64::from(a.x) - i64::from(b.x)) as f32;
        let dy = (i64::from(a.y) - i64::from(b.y)) as f32;
        sum += dx * dx + dy * dy;
    }
    sum * 0.25
}

pub fn point_quad_i_min_cyclic_corner_dist2(a: [PointI; 4], b: [PointI; 4]) -> f32 {
    let mut best = f32::INFINITY;
    for shift in 0..4usize {
        let mut sum = 0.0;
        for (index, point) in a.iter().copied().enumerate() {
            let other = (index + shift) & 3;
            sum += point_i_dist2_f32(point, b[other]);
        }
        best = best.min(sum * 0.25);

        let mut reverse_sum = 0.0;
        for (index, point) in a.iter().copied().enumerate() {
            let other = (shift + 4 - index) & 3;
            reverse_sum += point_i_dist2_f32(point, b[other]);
        }
        best = best.min(reverse_sum * 0.25);
    }
    best
}

fn point_i_dist2_f32(a: PointI, b: PointI) -> f32 {
    let dx = (i64::from(a.x) - i64::from(b.x)) as f32;
    let dy = (i64::from(a.y) - i64::from(b.y)) as f32;
    dx * dx + dy * dy
}

fn lerp_f32(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn module_shape_point_quad_i(
    corners: [PointI; 4],
    scale_x100: i32,
    aspect_x100: i32,
    skew_x100: i32,
    yskew_x100: i32,
) -> Option<[PointI; 4]> {
    if scale_x100 <= 0 || aspect_x100 <= 0 {
        return None;
    }
    let center = point_quad_i_center(corners);
    let x_axis = (
        ((corners[1].x - corners[0].x) + (corners[2].x - corners[3].x)) as f32 * 0.5,
        ((corners[1].y - corners[0].y) + (corners[2].y - corners[3].y)) as f32 * 0.5,
    );
    let y_axis = (
        ((corners[3].x - corners[0].x) + (corners[2].x - corners[1].x)) as f32 * 0.5,
        ((corners[3].y - corners[0].y) + (corners[2].y - corners[1].y)) as f32 * 0.5,
    );
    let x_len = (x_axis.0 * x_axis.0 + x_axis.1 * x_axis.1).sqrt();
    let y_len = (y_axis.0 * y_axis.0 + y_axis.1 * y_axis.1).sqrt();
    if x_len < 4.0 || y_len < 4.0 {
        return None;
    }
    let x_unit = (x_axis.0 / x_len, x_axis.1 / x_len);
    let y_unit = (y_axis.0 / y_len, y_axis.1 / y_len);
    let base_side = (x_len + y_len) * 0.5 * scale_x100 as f32 / 100.0;
    let width = base_side * aspect_x100 as f32 / 100.0;
    let height = base_side * 100.0 / aspect_x100 as f32;
    let half_x = (x_unit.0 * width * 0.5, x_unit.1 * width * 0.5);
    let half_y = (y_unit.0 * height * 0.5, y_unit.1 * height * 0.5);
    let x_skew = (
        x_unit.0 * width * skew_x100 as f32 / 100.0,
        x_unit.1 * width * skew_x100 as f32 / 100.0,
    );
    let y_skew = (
        y_unit.0 * height * yskew_x100 as f32 / 100.0,
        y_unit.1 * height * yskew_x100 as f32 / 100.0,
    );
    let make_point = |x: f32, y: f32| PointI {
        x: x.round() as i32,
        y: y.round() as i32,
    };
    Some([
        make_point(
            center.x - half_x.0 - half_y.0 + x_skew.0 - y_skew.0,
            center.y - half_x.1 - half_y.1 + x_skew.1 - y_skew.1,
        ),
        make_point(
            center.x + half_x.0 - half_y.0 + x_skew.0 + y_skew.0,
            center.y + half_x.1 - half_y.1 + x_skew.1 + y_skew.1,
        ),
        make_point(
            center.x + half_x.0 + half_y.0 - x_skew.0 + y_skew.0,
            center.y + half_x.1 + half_y.1 - x_skew.1 + y_skew.1,
        ),
        make_point(
            center.x - half_x.0 + half_y.0 - x_skew.0 - y_skew.0,
            center.y - half_x.1 + half_y.1 - x_skew.1 - y_skew.1,
        ),
    ])
}

pub fn translate_point_quad_i(corners: [PointI; 4], dx: i32, dy: i32) -> [PointI; 4] {
    let mut translated = corners;
    offset_point_quad_i_in_place(&mut translated, PointI { x: dx, y: dy });
    translated
}

pub fn offset_point_quad_i_in_place(corners: &mut [PointI; 4], offset: PointI) {
    for point in corners {
        point.x = point.x.saturating_add(offset.x);
        point.y = point.y.saturating_add(offset.y);
    }
}

pub fn scale_point_quad_i_in_place(corners: &mut [PointI; 4], scale: f32) {
    for point in corners {
        point.x = (point.x as f32 * scale).round() as i32;
        point.y = (point.y as f32 * scale).round() as i32;
    }
}

pub fn scale_point_quad_i_about_center(corners: [PointI; 4], scale: f32) -> [PointI; 4] {
    let center = point_quad_i_center(corners);
    corners.map(|point| {
        let x = center.x + (point.x as f32 - center.x) * scale;
        let y = center.y + (point.y as f32 - center.y) * scale;
        PointI {
            x: x.round() as i32,
            y: y.round() as i32,
        }
    })
}

pub fn point_quad_i_area2_abs(corners: [PointI; 4]) -> i64 {
    let mut area2 = 0i64;
    for index in 0..4 {
        let a = corners[index];
        let b = corners[(index + 1) & 3];
        area2 += i64::from(a.x) * i64::from(b.y) - i64::from(b.x) * i64::from(a.y);
    }
    area2.abs()
}

pub fn point_quad_i_area(corners: [PointI; 4]) -> f32 {
    point_quad_i_area2_abs(corners) as f32 * 0.5
}

pub fn point_quad_i_diagonal_ratio(corners: [PointI; 4]) -> f32 {
    let diag0 = point_i_distance(corners[0], corners[2]);
    let diag1 = point_i_distance(corners[1], corners[3]);
    let min_diag = diag0.min(diag1).max(1.0);
    diag0.max(diag1) / min_diag
}

pub fn point_quad_i_max_corner_move(original: [PointI; 4], candidate: [PointI; 4]) -> f32 {
    (0..4)
        .map(|index| point_i_distance(original[index], candidate[index]))
        .fold(0.0f32, f32::max)
}

pub fn point_quad_i_shape_penalty(original: [PointI; 4], candidate: [PointI; 4]) -> f32 {
    let mut penalty = 0.0f32;
    for index in 0..4 {
        let before = point_i_distance(original[index], original[(index + 1) & 3]);
        let after = point_i_distance(candidate[index], candidate[(index + 1) & 3]);
        if before <= 1.0 || after <= 1.0 {
            penalty += 40.0;
            continue;
        }
        penalty += (after / before).clamp(0.10, 10.0).ln().abs() * 10.0;
    }
    let area_ratio = point_quad_i_area(candidate).max(1.0) / point_quad_i_area(original).max(1.0);
    penalty + area_ratio.ln().abs() * 12.0
}

pub fn point_quad_i_max_side_length(corners: [PointI; 4]) -> f32 {
    (0..4)
        .map(|index| point_i_distance(corners[index], corners[(index + 1) & 3]))
        .fold(0.0f32, f32::max)
}

pub fn point_quad_i_bbox_area(corners: [PointI; 4]) -> f32 {
    let (min_x, min_y, max_x, max_y) = point_quad_i_bounds(corners);
    max_x.saturating_sub(min_x) as f32 * max_y.saturating_sub(min_y) as f32
}

pub fn point_quad_i_frame_border_margin(corners: [PointI; 4], width: usize, height: usize) -> i32 {
    let (min_x, min_y, max_x, max_y) = point_quad_i_bounds(corners);
    min_x
        .min(min_y)
        .min(width.saturating_sub(1) as i32 - max_x)
        .min(height.saturating_sub(1) as i32 - max_y)
}

pub fn point_quad_i_bounds(corners: [PointI; 4]) -> (i32, i32, i32, i32) {
    let mut min_x = i32::MAX;
    let mut min_y = i32::MAX;
    let mut max_x = i32::MIN;
    let mut max_y = i32::MIN;
    for point in corners {
        min_x = min_x.min(point.x);
        min_y = min_y.min(point.y);
        max_x = max_x.max(point.x);
        max_y = max_y.max(point.y);
    }
    (min_x, min_y, max_x, max_y)
}

pub fn point_quad_i_bounding_size(corners: [PointI; 4]) -> (usize, usize) {
    let (min_x, min_y, max_x, max_y) = point_quad_i_bounds(corners);
    (
        max_x.saturating_sub(min_x).max(0) as usize,
        max_y.saturating_sub(min_y).max(0) as usize,
    )
}

pub fn point_quad_i_within_frame_slop(
    corners: [PointI; 4],
    width: usize,
    height: usize,
    slop: i32,
) -> bool {
    let max_x = width as i32 + slop;
    let max_y = height as i32 + slop;
    corners
        .iter()
        .all(|point| point.x >= -slop && point.y >= -slop && point.x <= max_x && point.y <= max_y)
}

pub fn point_f32_in_quad(point: (f32, f32), quad: [(f32, f32); 4]) -> bool {
    let mut inside = false;
    let mut previous = 3usize;
    for current in 0..4 {
        let a = quad[current];
        let b = quad[previous];
        let crosses = (a.1 > point.1) != (b.1 > point.1);
        if crosses {
            let denom = b.1 - a.1;
            if denom.abs() > 1.0e-6 {
                let x_intersect = (b.0 - a.0) * (point.1 - a.1) / denom + a.0;
                if point.0 < x_intersect {
                    inside = !inside;
                }
            }
        }
        previous = current;
    }
    inside
}

pub fn min_area_rect_for_points_f32(points: &[(f32, f32)]) -> Option<[(f32, f32); 4]> {
    let hull = convex_hull_f32(points);
    if hull.len() < 2 {
        return None;
    }
    let mut best = None::<([(f32, f32); 4], f32)>;
    for index in 0..hull.len() {
        let a = hull[index];
        let b = hull[(index + 1) % hull.len()];
        let dx = b.0 - a.0;
        let dy = b.1 - a.1;
        let len = (dx * dx + dy * dy).sqrt();
        if len <= 1.0e-3 {
            continue;
        }
        let (candidate, area) = oriented_box_for_axis_with_area_f32(points, (dx / len, dy / len));
        if best.map(|(_, best_area)| area < best_area).unwrap_or(true) {
            best = Some((candidate, area));
        }
    }
    best.map(|(candidate, _)| candidate)
}

pub fn convex_hull_f32(points: &[(f32, f32)]) -> Vec<(f32, f32)> {
    if points.len() <= 1 {
        return points.to_vec();
    }
    let mut sorted = points.to_vec();
    sorted.sort_by(|a, b| {
        a.0.partial_cmp(&b.0)
            .unwrap_or(core::cmp::Ordering::Equal)
            .then_with(|| a.1.partial_cmp(&b.1).unwrap_or(core::cmp::Ordering::Equal))
    });
    sorted.dedup_by(|a, b| (a.0 - b.0).abs() < f32::EPSILON && (a.1 - b.1).abs() < f32::EPSILON);
    if sorted.len() <= 2 {
        return sorted;
    }

    let mut lower = Vec::<(f32, f32)>::with_capacity(sorted.len());
    for point in sorted.iter().copied() {
        while lower.len() >= 2 {
            let b = lower[lower.len() - 1];
            let a = lower[lower.len() - 2];
            if cross_points_f32(a, b, point) > 0.0 {
                break;
            }
            lower.pop();
        }
        lower.push(point);
    }

    let mut upper = Vec::<(f32, f32)>::with_capacity(sorted.len());
    for point in sorted.iter().rev().copied() {
        while upper.len() >= 2 {
            let b = upper[upper.len() - 1];
            let a = upper[upper.len() - 2];
            if cross_points_f32(a, b, point) > 0.0 {
                break;
            }
            upper.pop();
        }
        upper.push(point);
    }

    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}

pub fn cross_points_f32(a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> f32 {
    (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
}

pub fn pca_axis_f32(points: &[(f32, f32)]) -> Option<(f32, f32)> {
    if points.len() < 4 {
        return None;
    }
    let inv = 1.0 / points.len() as f32;
    let mean_x = points.iter().map(|point| point.0).sum::<f32>() * inv;
    let mean_y = points.iter().map(|point| point.1).sum::<f32>() * inv;
    let mut sxx = 0.0f32;
    let mut syy = 0.0f32;
    let mut sxy = 0.0f32;
    for &(x, y) in points {
        let dx = x - mean_x;
        let dy = y - mean_y;
        sxx += dx * dx;
        syy += dy * dy;
        sxy += dx * dy;
    }
    let theta = 0.5 * (2.0 * sxy).atan2(sxx - syy);
    let axis = (theta.cos(), theta.sin());
    (axis.0.is_finite() && axis.1.is_finite()).then_some(axis)
}

pub fn oriented_box_for_axis_f32(points: &[(f32, f32)], axis: (f32, f32)) -> [(f32, f32); 4] {
    oriented_box_for_axis_with_area_f32(points, axis).0
}

pub fn oriented_box_for_axis_with_area_f32(
    points: &[(f32, f32)],
    axis: (f32, f32),
) -> ([(f32, f32); 4], f32) {
    let ux = axis.0;
    let uy = axis.1;
    let vx = -uy;
    let vy = ux;
    let mut min_u = f32::INFINITY;
    let mut max_u = f32::NEG_INFINITY;
    let mut min_v = f32::INFINITY;
    let mut max_v = f32::NEG_INFINITY;
    for &(x, y) in points {
        let u = x * ux + y * uy;
        let v = x * vx + y * vy;
        min_u = min_u.min(u);
        max_u = max_u.max(u);
        min_v = min_v.min(v);
        max_v = max_v.max(v);
    }
    let project = |u: f32, v: f32| (ux * u + vx * v, uy * u + vy * v);
    let corners = [
        project(min_u, min_v),
        project(max_u, min_v),
        project(max_u, max_v),
        project(min_u, max_v),
    ];
    let area = (max_u - min_u).abs() * (max_v - min_v).abs();
    (corners, area)
}

pub fn point_quad_i_passes_basic_filters(corners: [PointI; 4]) -> bool {
    let (min_x, min_y, max_x, max_y) = point_quad_i_bounds(corners);
    let width = max_x.saturating_sub(min_x);
    let height = max_y.saturating_sub(min_y);
    width >= 4 && height >= 4 && point_quad_i_area2_abs(corners) >= 16
}

impl Quad {
    pub fn new(corners: [PointF; 4]) -> Self {
        Self { corners }
    }

    pub fn from_points_i(corners: [PointI; 4]) -> Self {
        Self {
            corners: corners.map(PointF::from),
        }
    }

    pub fn area(self) -> f32 {
        polygon_area(&self.corners)
    }

    pub fn signed_area(self) -> f32 {
        polygon_signed_area(&self.corners)
    }

    pub fn center(self) -> PointF {
        let mut x = 0.0;
        let mut y = 0.0;
        for point in self.corners {
            x += point.x;
            y += point.y;
        }
        PointF {
            x: x * 0.25,
            y: y * 0.25,
        }
    }

    pub fn bounds(self) -> RectF {
        let mut min_x = f32::INFINITY;
        let mut min_y = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut max_y = f32::NEG_INFINITY;
        for point in self.corners {
            min_x = min_x.min(point.x);
            min_y = min_y.min(point.y);
            max_x = max_x.max(point.x);
            max_y = max_y.max(point.y);
        }
        RectF {
            x: min_x,
            y: min_y,
            width: max_x - min_x,
            height: max_y - min_y,
        }
    }

    pub fn contains(self, point: PointF) -> bool {
        convex_polygon_contains(&self.corners, point)
    }

    pub fn edge(self, index: usize) -> LineSegment {
        let i = index & 3;
        LineSegment::new(self.corners[i], self.corners[(i + 1) & 3])
    }
}

impl RotatedRect {
    pub fn new(center: PointF, size: SizeF, angle_degrees: f32) -> Self {
        Self {
            center,
            size,
            angle_degrees,
        }
    }

    pub fn area(self) -> f32 {
        self.size.width.abs() * self.size.height.abs()
    }

    pub fn corners(self) -> [PointF; 4] {
        let half_w = self.size.width * 0.5;
        let half_h = self.size.height * 0.5;
        let radians = self.angle_degrees.to_radians();
        let cos = radians.cos();
        let sin = radians.sin();
        [
            rotate_offset(-half_w, -half_h, cos, sin, self.center),
            rotate_offset(half_w, -half_h, cos, sin, self.center),
            rotate_offset(half_w, half_h, cos, sin, self.center),
            rotate_offset(-half_w, half_h, cos, sin, self.center),
        ]
    }

    pub fn to_quad(self) -> Quad {
        Quad::new(self.corners())
    }

    pub fn bounds(self) -> RectF {
        self.to_quad().bounds()
    }
}
fn rotate_offset(x: f32, y: f32, cos: f32, sin: f32, center: PointF) -> PointF {
    PointF {
        x: center.x + x * cos - y * sin,
        y: center.y + x * sin + y * cos,
    }
}
fn polygon_signed_area(points: &[PointF]) -> f32 {
    if points.len() < 3 {
        return 0.0;
    }
    let mut area = 0.0;
    for i in 0..points.len() {
        let a = points[i];
        let b = points[(i + 1) % points.len()];
        area += a.x * b.y - b.x * a.y;
    }
    area * 0.5
}

fn polygon_area(points: &[PointF]) -> f32 {
    polygon_signed_area(points).abs()
}

fn convex_polygon_contains(points: &[PointF], point: PointF) -> bool {
    if points.len() < 3 {
        return false;
    }
    let mut sign = 0i8;
    for i in 0..points.len() {
        let a = points[i];
        let b = points[(i + 1) % points.len()];
        let cross = (b.x - a.x) * (point.y - a.y) - (b.y - a.y) * (point.x - a.x);
        if cross.abs() <= f32::EPSILON {
            continue;
        }
        let current = if cross > 0.0 { 1 } else { -1 };
        if sign == 0 {
            sign = current;
        } else if sign != current {
            return false;
        }
    }
    true
}
