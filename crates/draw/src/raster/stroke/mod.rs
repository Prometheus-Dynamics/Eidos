pub(crate) use super::*;
use crate::{BlendMode, LineType};
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// Slack on the distance tests, so a pixel centre exactly on the stroke's
/// edge counts as inside it despite `f32` rounding.
const EDGE_EPSILON: f32 = 1e-4;

/// Where stroke pixels go: packed colour rows, or 8-bit luma rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StrokeSurface {
    Packed(PackedChannels),
    Luma,
}

/// The destination of one stroke: its rows, the surface they hold and the
/// draw configuration (stroke, blend mode).
pub(crate) struct StrokeCanvas<'rows, 'frame> {
    pub(crate) rows: &'rows mut DrawRows<'frame>,
    pub(crate) surface: StrokeSurface,
    pub(crate) width: i32,
    pub(crate) height: i32,
    pub(crate) config: DrawConfig,
}

impl StrokeCanvas<'_, '_> {
    /// Writes `color` at full coverage.
    fn put(&mut self, point: PointI, color: Rgba8) -> EidosResult<()> {
        self.write(point, color, self.config)
    }

    /// Writes `color` at `coverage` of the pixel: its alpha scales by the
    /// coverage. `Replace` blends over the pixel as `SourceOver`, since a hard
    /// replace would undo the anti-aliasing; `Additive` stays additive.
    fn put_covered(&mut self, point: PointI, color: Rgba8, coverage: f32) -> EidosResult<()> {
        let coverage = (coverage.clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
        let alpha = (color.a as u32 * coverage + 127) / 255;
        if alpha == 0 {
            return Ok(());
        }
        let blend = match self.config.blend {
            BlendMode::Additive => BlendMode::Additive,
            BlendMode::Replace | BlendMode::SourceOver => BlendMode::SourceOver,
        };
        let config = DrawConfig {
            blend,
            ..self.config
        };
        self.write(
            point,
            Rgba8 {
                a: alpha as u8,
                ..color
            },
            config,
        )
    }

    fn write(&mut self, point: PointI, color: Rgba8, config: DrawConfig) -> EidosResult<()> {
        match self.surface {
            StrokeSurface::Packed(channels) => draw_point(
                self.rows,
                channels,
                self.width,
                self.height,
                point,
                color,
                config,
            ),
            StrokeSurface::Luma => crate::primitive::draw_luma_point(
                self.rows,
                self.width,
                self.height,
                point,
                color,
                config,
            ),
        }
    }
}

/// Distance from `point` to the segment `start`-`end`.
fn distance_to_segment(point: PointI, start: PointI, end: PointI) -> f32 {
    let (dx, dy) = (end.x as f32 - start.x as f32, end.y as f32 - start.y as f32);
    let (px, py) = (
        point.x as f32 - start.x as f32,
        point.y as f32 - start.y as f32,
    );
    let length_sq = dx * dx + dy * dy;
    let t = if length_sq > 0.0 {
        ((px * dx + py * dy) / length_sq).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let (ex, ey) = (px - t * dx, py - t * dy);
    (ex * ex + ey * ey).sqrt()
}

/// Visits every pixel of the frame whose centre lies within `reach` of the
/// segment `start`-`end`, with its distance to the segment.
///
/// The walk runs along the major axis and, in each column (row), only through
/// the minor-axis band the stroke can reach, so a long line costs about its
/// length rather than its bounding box.
fn for_each_near_segment(
    start: PointI,
    end: PointI,
    reach: f32,
    width: i32,
    height: i32,
    mut visit: impl FnMut(PointI, f32) -> EidosResult<()>,
) -> EidosResult<()> {
    let ext = reach.ceil() as i64 + 1;
    let (dx, dy) = (end.x as i64 - start.x as i64, end.y as i64 - start.y as i64);
    let x_major = dx.abs() >= dy.abs();
    let (major_start, minor_start, major_end, minor_end, major_size, minor_size) = if x_major {
        (start.x, start.y, end.x, end.y, width, height)
    } else {
        (start.y, start.x, end.y, end.x, height, width)
    };
    let major_span = (major_end as i64 - major_start as i64).abs();
    let length = (dx as f32 * dx as f32 + dy as f32 * dy as f32).sqrt();
    let slope = if major_span > 0 {
        (minor_end as f32 - minor_start as f32) / (major_end as f32 - major_start as f32)
    } else {
        0.0
    };
    // Vertical reach of the band at a column: the perpendicular reach
    // stretched by the slope, plus one for the rounding of its ends.
    let half_band = if major_span > 0 {
        reach * length / major_span as f32 + 1.0
    } else {
        ext as f32
    };
    let lo = (major_start.min(major_end) as i64 - ext).max(0);
    let hi = (major_start.max(major_end) as i64 + ext).min(major_size as i64 - 1);
    for major in lo..=hi {
        let centre = minor_start as f32 + (major as f32 - major_start as f32) * slope;
        let minor_lo = ((centre - half_band).floor() as i64).max(0);
        let minor_hi = ((centre + half_band).ceil() as i64).min(minor_size as i64 - 1);
        for minor in minor_lo..=minor_hi {
            let point = if x_major {
                PointI {
                    x: major as i32,
                    y: minor as i32,
                }
            } else {
                PointI {
                    x: minor as i32,
                    y: major as i32,
                }
            };
            let distance = distance_to_segment(point, start, end);
            if distance <= reach + EDGE_EPSILON {
                visit(point, distance)?;
            }
        }
    }
    Ok(())
}

/// Draws the segment `start`-`end` with the canvas's stroke: `thickness`
/// pixels wide with round ends, or anti-aliased. Anti-aliasing covers a pixel
/// by the stroke's distance from its centre, so a one-pixel line is a
/// `1 - distance` ramp. OpenCV's `LINE_AA` spreads a little more onto the
/// neighbours of axis-aligned lines and matches this model on diagonals.
///
/// A thick stroke keeps the pixels within `ceil(thickness / 2)` of the
/// segment, the half-width OpenCV's `ThickLine` uses. Against `cv2.line` this
/// is exact on horizontal and vertical lines; on oblique lines OpenCV's
/// polygon fill differs on some boundary pixels (about one in ten for random
/// segments of thickness 2 to 7).
pub(crate) fn draw_stroke_segment(
    canvas: &mut StrokeCanvas<'_, '_>,
    start: PointI,
    end: PointI,
    color: Rgba8,
) -> EidosResult<()> {
    let stroke = canvas.config.stroke;
    let (width, height) = (canvas.width, canvas.height);
    match stroke.line_type {
        LineType::Connected8 => {
            let radius = stroke.width().div_ceil(2) as f32;
            for_each_near_segment(start, end, radius, width, height, |point, _| {
                canvas.put(point, color)
            })
        }
        LineType::AntiAliased => {
            // Coverage ramps from full inside the stroke's half-width to none
            // half a pixel past it: a one-pixel line is `1 - distance` wide.
            let half = stroke.width() as f32 / 2.0;
            for_each_near_segment(start, end, half + 0.5, width, height, |point, distance| {
                canvas.put_covered(point, color, half + 0.5 - distance)
            })
        }
    }
}

/// Draws the outline of the circle at `centre` with the canvas's stroke: a
/// ring centred on `radius`, `thickness` pixels wide, or anti-aliased.
///
/// A thick ring keeps the pixels whose distance from the centre lies within
/// `ceil(thickness / 2)` of `radius`. Against `cv2.circle` it is exact for
/// radius 4 and thickness 3 in a frame that holds the circle; for larger
/// circles OpenCV's outer edge reaches slightly further out at some pixels.
pub(crate) fn draw_stroke_ring(
    canvas: &mut StrokeCanvas<'_, '_>,
    centre: PointI,
    radius: u32,
    color: Rgba8,
) -> EidosResult<()> {
    let stroke = canvas.config.stroke;
    let radius = radius as f32;
    let half = match stroke.line_type {
        LineType::Connected8 => stroke.width().div_ceil(2) as f32,
        LineType::AntiAliased => stroke.width() as f32 / 2.0,
    };
    let reach = radius + half + 0.5;
    let x_lo = (centre.x as i64 - reach.ceil() as i64).max(0);
    let x_hi = (centre.x as i64 + reach.ceil() as i64).min(canvas.width as i64 - 1);
    let y_lo = (centre.y as i64 - reach.ceil() as i64).max(0);
    let y_hi = (centre.y as i64 + reach.ceil() as i64).min(canvas.height as i64 - 1);
    for y in y_lo..=y_hi {
        for x in x_lo..=x_hi {
            let point = PointI {
                x: x as i32,
                y: y as i32,
            };
            let dx = x as f32 - centre.x as f32;
            let dy = y as f32 - centre.y as f32;
            let offset = (dx * dx + dy * dy).sqrt() - radius;
            match stroke.line_type {
                LineType::Connected8 => {
                    if offset.abs() <= half + EDGE_EPSILON {
                        canvas.put(point, color)?;
                    }
                }
                LineType::AntiAliased => {
                    canvas.put_covered(point, color, half + 0.5 - offset.abs())?;
                }
            }
        }
    }
    Ok(())
}
