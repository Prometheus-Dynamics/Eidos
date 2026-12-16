pub(crate) use super::*;
pub(crate) use crate::pixels::{DrawRows, DrawTarget, measure_draw, write_luma_pixel};
pub(crate) use crate::raster::{
    StrokeCanvas, StrokeSurface, draw_circle, draw_ellipse, draw_line, draw_point, draw_polygon,
    draw_polyline, draw_rect, draw_stroke_ring,
};
use crate::types::DrawBoundsExt;
pub(crate) use crate::{
    DrawArgs, DrawConfig, DrawPrimitive, EidosResult, PointF, PointI, PreparedDrawBatchArgs,
    PrimitiveDrawer, RectI, Rgba8,
};
use eidos_core::FrameLeaseCompat as _;
pub(crate) use eidos_core::{CvMetricsState, CvOperationId, CvPathDeclaration, EidosError};
pub(crate) use eidos_frame::PackedChannels;

impl Default for PrimitiveDrawer {
    fn default() -> Self {
        Self::new(DrawConfig::default())
    }
}

impl PrimitiveDrawer {
    pub fn new(config: DrawConfig) -> Self {
        Self {
            config,
            metrics: CvMetricsState::new(CvOperationId::DrawPrimitives),
        }
    }

    pub fn config(&self) -> DrawConfig {
        self.config
    }

    pub fn apply(&mut self, args: DrawArgs<'_>) -> EidosResult<()> {
        self.apply_primitives(args.frame, args.primitives, None)
    }

    pub fn apply_batch(&mut self, args: PreparedDrawBatchArgs<'_>) -> EidosResult<()> {
        self.apply_primitives(
            args.frame,
            args.batch.primitives(),
            Some(args.batch.bounds()),
        )
    }

    /// Draws the segment `start`-`end` in `color`, with the drawer's stroke
    /// and blend mode. Same pixels as a [`DrawPrimitive::Line`].
    pub fn line(
        &mut self,
        frame: &mut eidos_core::FrameLease,
        start: PointI,
        end: PointI,
        color: Rgba8,
    ) -> EidosResult<()> {
        self.draw_borrowed(frame, |raster, target| {
            raster.line_on(target, start, end, color)
        })
    }

    /// Draws the polyline through `points`, closed back to its first point
    /// when `closed`, in `color`. Takes the points borrowed, so a per-frame
    /// overlay needs no allocation. Same pixels as a
    /// [`DrawPrimitive::Polyline`].
    pub fn polyline(
        &mut self,
        frame: &mut eidos_core::FrameLease,
        points: &[PointI],
        closed: bool,
        color: Rgba8,
    ) -> EidosResult<()> {
        self.draw_borrowed(frame, |raster, target| {
            raster.polyline_on(target, points, closed, color)
        })
    }

    /// Draws the polygon through `points` in `color`: filled, or its outline
    /// only. Takes the points borrowed. Same pixels as a
    /// [`DrawPrimitive::Polygon`].
    pub fn polygon(
        &mut self,
        frame: &mut eidos_core::FrameLease,
        points: &[PointI],
        filled: bool,
        color: Rgba8,
    ) -> EidosResult<()> {
        self.draw_borrowed(frame, |raster, target| {
            raster.polygon_on(target, points, filled, color)
        })
    }

    /// Runs one borrowed-shape draw on `frame` under the drawer's metrics.
    fn draw_borrowed(
        &mut self,
        frame: &mut eidos_core::FrameLease,
        draw: impl FnOnce(&PrimitiveRaster, DrawTarget<'_, '_>) -> EidosResult<()>,
    ) -> EidosResult<()> {
        let raster = PrimitiveRaster {
            config: self.config,
        };
        measure_draw(&mut self.metrics, frame, |target| draw(&raster, target))
    }

    fn apply_primitives(
        &mut self,
        frame: &mut eidos_core::FrameLease,
        primitives: &[DrawPrimitive],
        precomputed_bounds: Option<&[RectI]>,
    ) -> EidosResult<()> {
        if let Some(bounds) = precomputed_bounds {
            debug_assert_eq!(primitives.len(), bounds.len());
        }
        let descriptor = frame.descriptor();
        let frame_bounds = RectI {
            x: 0,
            y: 0,
            width: descriptor.width,
            height: descriptor.height,
        };
        // Stored bounds cover the geometry only; a thick or anti-aliased
        // stroke reaches past them by its halo.
        let halo = self.config.stroke.halo() as i32;
        let visible = |index: usize| {
            !precomputed_bounds
                .and_then(|bounds| bounds.get(index))
                .is_some_and(|bounds| !bounds.expanded(halo).intersects(frame_bounds))
        };
        let raster = PrimitiveRaster {
            config: self.config,
        };
        measure_draw(&mut self.metrics, frame, |target| {
            match target {
                DrawTarget::Packed(rows, channels, width, height) => {
                    for (index, primitive) in primitives.iter().enumerate() {
                        if visible(index) {
                            raster
                                .draw_packed_primitive(rows, channels, width, height, primitive)?;
                        }
                    }
                }
                DrawTarget::Luma(rows, width, height) => {
                    for (index, primitive) in primitives.iter().enumerate() {
                        if visible(index) {
                            raster.draw_luma_primitive(rows, width, height, primitive)?;
                        }
                    }
                }
            }
            Ok(())
        })
    }
}

eidos_core::impl_cv_instrumented_op!(
    PrimitiveDrawer,
    CvOperationId::DrawPrimitives,
    paths = &PRIMITIVE_PATHS
);

const PRIMITIVE_PATHS: [CvPathDeclaration; 8] =
    CvPathDeclaration::native_for(CvOperationId::DrawPrimitives, crate::DRAW_FORMATS, 1, 1);

/// The rasterizer behind [`PrimitiveDrawer`], split from it so the drawer's
/// metrics can time a call while the rasterizer runs.
struct PrimitiveRaster {
    config: DrawConfig,
}

impl PrimitiveRaster {
    fn line_on(
        &self,
        target: DrawTarget<'_, '_>,
        start: PointI,
        end: PointI,
        color: Rgba8,
    ) -> EidosResult<()> {
        match target {
            DrawTarget::Packed(rows, channels, width, height) => draw_line(
                rows,
                channels,
                width,
                height,
                start,
                end,
                color,
                self.config,
            ),
            DrawTarget::Luma(rows, width, height) => {
                draw_luma_line(rows, width, height, start, end, color, self.config)
            }
        }
    }

    fn polyline_on(
        &self,
        target: DrawTarget<'_, '_>,
        points: &[PointI],
        closed: bool,
        color: Rgba8,
    ) -> EidosResult<()> {
        match target {
            DrawTarget::Packed(rows, channels, width, height) => draw_polyline(
                rows,
                channels,
                width,
                height,
                points,
                closed,
                color,
                self.config,
            ),
            DrawTarget::Luma(rows, width, height) => {
                draw_luma_polyline(rows, width, height, points, closed, color, self.config)
            }
        }
    }

    fn polygon_on(
        &self,
        target: DrawTarget<'_, '_>,
        points: &[PointI],
        filled: bool,
        color: Rgba8,
    ) -> EidosResult<()> {
        match target {
            DrawTarget::Packed(rows, channels, width, height) => draw_polygon(
                rows,
                channels,
                width,
                height,
                points,
                color,
                filled,
                self.config,
            ),
            DrawTarget::Luma(rows, width, height) => {
                draw_luma_polyline(rows, width, height, points, true, color, self.config)
            }
        }
    }

    fn draw_packed_primitive(
        &self,
        rows: &mut DrawRows<'_>,
        channels: PackedChannels,
        width: i32,
        height: i32,
        primitive: &DrawPrimitive,
    ) -> EidosResult<()> {
        match primitive {
            DrawPrimitive::Point { point, color } => {
                draw_point(rows, channels, width, height, *point, *color, self.config)?
            }
            DrawPrimitive::Line { start, end, color } => draw_line(
                rows,
                channels,
                width,
                height,
                *start,
                *end,
                *color,
                self.config,
            )?,
            DrawPrimitive::Arrow {
                start,
                end,
                color,
                head_len,
            } => draw_arrow(
                &mut RasterTarget {
                    rows,
                    channels,
                    width,
                    height,
                    config: self.config,
                },
                *start,
                *end,
                *color,
                *head_len,
            )?,
            DrawPrimitive::Vector {
                start,
                dx,
                dy,
                color,
                head_len,
            } => draw_arrow(
                &mut RasterTarget {
                    rows,
                    channels,
                    width,
                    height,
                    config: self.config,
                },
                *start,
                PointI {
                    x: start.x.saturating_add(*dx),
                    y: start.y.saturating_add(*dy),
                },
                *color,
                *head_len,
            )?,
            DrawPrimitive::Rect {
                rect,
                color,
                filled,
            } => draw_rect(
                rows,
                channels,
                width,
                height,
                *rect,
                *color,
                *filled,
                self.config,
            )?,
            DrawPrimitive::Circle {
                center,
                radius,
                color,
                filled,
            } => draw_circle(
                rows,
                channels,
                RectI {
                    x: 0,
                    y: 0,
                    width: width as u32,
                    height: height as u32,
                },
                *center,
                *radius,
                *color,
                *filled,
                self.config,
            )?,
            DrawPrimitive::Ellipse {
                center,
                radius_x,
                radius_y,
                color,
                filled,
            } => draw_ellipse(
                rows,
                channels,
                RectI {
                    x: 0,
                    y: 0,
                    width: width as u32,
                    height: height as u32,
                },
                *center,
                (*radius_x, *radius_y),
                *color,
                *filled,
                self.config,
            )?,
            DrawPrimitive::Crosshair { center, arm, color } => {
                let arm = *arm as i32;
                draw_line(
                    rows,
                    channels,
                    width,
                    height,
                    PointI {
                        x: center.x - arm,
                        y: center.y,
                    },
                    PointI {
                        x: center.x + arm,
                        y: center.y,
                    },
                    *color,
                    self.config,
                )?;
                draw_line(
                    rows,
                    channels,
                    width,
                    height,
                    PointI {
                        x: center.x,
                        y: center.y - arm,
                    },
                    PointI {
                        x: center.x,
                        y: center.y + arm,
                    },
                    *color,
                    self.config,
                )?;
            }
            DrawPrimitive::Keypoint {
                point,
                radius,
                color,
            } => {
                draw_circle(
                    rows,
                    channels,
                    RectI {
                        x: 0,
                        y: 0,
                        width: width as u32,
                        height: height as u32,
                    },
                    *point,
                    *radius,
                    *color,
                    false,
                    self.config,
                )?;
                draw_line(
                    rows,
                    channels,
                    width,
                    height,
                    PointI {
                        x: point.x.saturating_sub(*radius as i32),
                        y: point.y,
                    },
                    PointI {
                        x: point.x.saturating_add(*radius as i32),
                        y: point.y,
                    },
                    *color,
                    self.config,
                )?;
                draw_line(
                    rows,
                    channels,
                    width,
                    height,
                    PointI {
                        x: point.x,
                        y: point.y.saturating_sub(*radius as i32),
                    },
                    PointI {
                        x: point.x,
                        y: point.y.saturating_add(*radius as i32),
                    },
                    *color,
                    self.config,
                )?;
            }
            DrawPrimitive::Track {
                previous,
                current,
                color,
                head_len,
            } => draw_arrow(
                &mut RasterTarget {
                    rows,
                    channels,
                    width,
                    height,
                    config: self.config,
                },
                *previous,
                *current,
                *color,
                *head_len,
            )?,
            DrawPrimitive::Frustum { corners, color } => {
                for (a, b) in frustum_edges(corners) {
                    draw_line(rows, channels, width, height, a, b, *color, self.config)?;
                }
            }
            DrawPrimitive::Points { points, color } => {
                for point in points {
                    draw_point(rows, channels, width, height, *point, *color, self.config)?;
                }
            }
            DrawPrimitive::Polyline {
                points,
                closed,
                color,
            } => draw_polyline(
                rows,
                channels,
                width,
                height,
                points,
                *closed,
                *color,
                self.config,
            )?,
            DrawPrimitive::Polygon {
                points,
                color,
                filled,
            } => draw_polygon(
                rows,
                channels,
                width,
                height,
                points,
                *color,
                *filled,
                self.config,
            )?,
            DrawPrimitive::Quad {
                quad,
                color,
                filled,
            } => {
                let points = quad.corners.map(point_f_to_i);
                draw_polygon(
                    rows,
                    channels,
                    width,
                    height,
                    &points,
                    *color,
                    *filled,
                    self.config,
                )?;
            }
            DrawPrimitive::RotatedRect {
                rect,
                color,
                filled,
            } => {
                let points = rect.corners().map(point_f_to_i);
                draw_polygon(
                    rows,
                    channels,
                    width,
                    height,
                    &points,
                    *color,
                    *filled,
                    self.config,
                )?;
            }
        }
        Ok(())
    }

    fn draw_luma_primitive(
        &self,
        rows: &mut DrawRows<'_>,
        width: i32,
        height: i32,
        primitive: &DrawPrimitive,
    ) -> EidosResult<()> {
        match primitive {
            DrawPrimitive::Point { point, color } => {
                draw_luma_point(rows, width, height, *point, *color, self.config)?;
            }
            DrawPrimitive::Line { start, end, color }
            | DrawPrimitive::Arrow {
                start, end, color, ..
            } => {
                draw_luma_line(rows, width, height, *start, *end, *color, self.config)?;
            }
            DrawPrimitive::Vector {
                start,
                dx,
                dy,
                color,
                ..
            } => {
                draw_luma_line(
                    rows,
                    width,
                    height,
                    *start,
                    PointI {
                        x: start.x.saturating_add(*dx),
                        y: start.y.saturating_add(*dy),
                    },
                    *color,
                    self.config,
                )?;
            }
            DrawPrimitive::Rect { rect, color, .. } => {
                draw_luma_rect_outline(rows, width, height, *rect, *color, self.config)?;
            }
            DrawPrimitive::Circle {
                center,
                radius,
                color,
                ..
            } => {
                draw_luma_circle_outline(
                    rows,
                    width,
                    height,
                    *center,
                    *radius,
                    *color,
                    self.config,
                )?;
            }
            DrawPrimitive::Ellipse { .. } => {}
            DrawPrimitive::Crosshair { center, arm, color } => {
                let arm = *arm as i32;
                draw_luma_line(
                    rows,
                    width,
                    height,
                    PointI {
                        x: center.x.saturating_sub(arm),
                        y: center.y,
                    },
                    PointI {
                        x: center.x.saturating_add(arm),
                        y: center.y,
                    },
                    *color,
                    self.config,
                )?;
                draw_luma_line(
                    rows,
                    width,
                    height,
                    PointI {
                        x: center.x,
                        y: center.y.saturating_sub(arm),
                    },
                    PointI {
                        x: center.x,
                        y: center.y.saturating_add(arm),
                    },
                    *color,
                    self.config,
                )?;
            }
            DrawPrimitive::Keypoint {
                point,
                radius,
                color,
            } => {
                let arm = *radius as i32;
                draw_luma_point(rows, width, height, *point, *color, self.config)?;
                draw_luma_point(
                    rows,
                    width,
                    height,
                    PointI {
                        x: point.x.saturating_sub(arm),
                        y: point.y,
                    },
                    *color,
                    self.config,
                )?;
                draw_luma_point(
                    rows,
                    width,
                    height,
                    PointI {
                        x: point.x.saturating_add(arm),
                        y: point.y,
                    },
                    *color,
                    self.config,
                )?;
                draw_luma_point(
                    rows,
                    width,
                    height,
                    PointI {
                        x: point.x,
                        y: point.y.saturating_sub(arm),
                    },
                    *color,
                    self.config,
                )?;
                draw_luma_point(
                    rows,
                    width,
                    height,
                    PointI {
                        x: point.x,
                        y: point.y.saturating_add(arm),
                    },
                    *color,
                    self.config,
                )?;
            }
            DrawPrimitive::Track {
                previous,
                current,
                color,
                ..
            } => {
                draw_luma_line(
                    rows,
                    width,
                    height,
                    *previous,
                    *current,
                    *color,
                    self.config,
                )?;
            }
            DrawPrimitive::Frustum { corners, color } => {
                for (start, end) in frustum_edges(corners) {
                    draw_luma_line(rows, width, height, start, end, *color, self.config)?;
                }
            }
            DrawPrimitive::Points { points, color } => {
                for point in points {
                    draw_luma_point(rows, width, height, *point, *color, self.config)?;
                }
            }
            DrawPrimitive::Polyline {
                points,
                closed,
                color,
            } => {
                draw_luma_polyline(rows, width, height, points, *closed, *color, self.config)?;
            }
            DrawPrimitive::Polygon { points, color, .. } => {
                draw_luma_polyline(rows, width, height, points, true, *color, self.config)?;
            }
            DrawPrimitive::Quad { quad, color, .. } => {
                let points = quad.corners.map(point_f_to_i);
                draw_luma_polyline(rows, width, height, &points, true, *color, self.config)?;
            }
            DrawPrimitive::RotatedRect { rect, color, .. } => {
                let points = rect.corners().map(point_f_to_i);
                draw_luma_polyline(rows, width, height, &points, true, *color, self.config)?;
            }
        }
        Ok(())
    }
}

fn draw_luma_polyline(
    rows: &mut DrawRows<'_>,
    width: i32,
    height: i32,
    points: &[PointI],
    closed: bool,
    color: Rgba8,
    config: DrawConfig,
) -> EidosResult<()> {
    if points.len() < 2 {
        return Ok(());
    }
    for segment in points.windows(2) {
        draw_luma_line(rows, width, height, segment[0], segment[1], color, config)?;
    }
    if closed {
        draw_luma_line(
            rows,
            width,
            height,
            *points.last().expect("points is non-empty"),
            points[0],
            color,
            config,
        )?;
    }
    Ok(())
}

fn draw_luma_rect_outline(
    rows: &mut DrawRows<'_>,
    width: i32,
    height: i32,
    rect: RectI,
    color: Rgba8,
    config: DrawConfig,
) -> EidosResult<()> {
    if rect.width == 0 || rect.height == 0 {
        return Ok(());
    }
    let x0 = rect.x;
    let y0 = rect.y;
    let x1 = rect.x.saturating_add(rect.width as i32).saturating_sub(1);
    let y1 = rect.y.saturating_add(rect.height as i32).saturating_sub(1);
    draw_luma_polyline(
        rows,
        width,
        height,
        &[
            PointI { x: x0, y: y0 },
            PointI { x: x1, y: y0 },
            PointI { x: x1, y: y1 },
            PointI { x: x0, y: y1 },
        ],
        true,
        color,
        config,
    )
}

fn draw_luma_circle_outline(
    rows: &mut DrawRows<'_>,
    width: i32,
    height: i32,
    center: PointI,
    radius: u32,
    color: Rgba8,
    config: DrawConfig,
) -> EidosResult<()> {
    if !config.stroke.is_plain() {
        let mut canvas = StrokeCanvas {
            rows,
            surface: StrokeSurface::Luma,
            width,
            height,
            config,
        };
        return draw_stroke_ring(&mut canvas, center, radius, color);
    }
    let radius = radius as i32;
    let radius_sq = radius.saturating_mul(radius);
    let inner_sq = (radius - 1).max(0).saturating_mul((radius - 1).max(0));
    for y in center.y - radius..=center.y + radius {
        for x in center.x - radius..=center.x + radius {
            let dx = x - center.x;
            let dy = y - center.y;
            let d2 = dx.saturating_mul(dx).saturating_add(dy.saturating_mul(dy));
            if d2 <= radius_sq && d2 >= inner_sq {
                draw_luma_point(rows, width, height, PointI { x, y }, color, config)?;
            }
        }
    }
    Ok(())
}
