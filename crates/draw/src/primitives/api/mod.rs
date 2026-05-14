pub(crate) use super::*;
pub(crate) use crate::pixels::write_luma_pixel;
pub(crate) use crate::raster::{
    draw_circle, draw_ellipse, draw_line, draw_point, draw_polygon, draw_polyline, draw_rect,
};
pub(crate) use crate::{
    DrawArgs, DrawConfig, DrawPrimitive, EidosResult, PointF, PointI, PreparedDrawBatchArgs,
    PrimitiveDrawer, RectI, Rgba8,
};
pub(crate) use eidos_core::{EidosError, VisibleRowsMut};
pub(crate) use eidos_frame::{FrameFormatClass, PackedChannels, validate_writable};

impl PrimitiveDrawer {
    pub fn new(config: DrawConfig) -> Self {
        Self { config }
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
        let width = descriptor.width as i32;
        let height = descriptor.height as i32;
        let fourcc = descriptor.fourcc;
        let frame_bounds = RectI {
            x: 0,
            y: 0,
            width: descriptor.width,
            height: descriptor.height,
        };
        let writable = validate_writable(frame)?;
        match writable.format_class() {
            FrameFormatClass::PackedColor(channels) => {
                let mut rows = frame.visible_rows_mut(0)?;
                for (index, primitive) in primitives.iter().enumerate() {
                    if precomputed_bounds
                        .and_then(|bounds| bounds.get(index))
                        .is_some_and(|bounds| !bounds.intersects(frame_bounds))
                    {
                        continue;
                    }
                    self.draw_packed_primitive(&mut rows, channels, width, height, primitive)?;
                }
                Ok(())
            }
            FrameFormatClass::Luma8 => {
                let mut rows = frame.visible_rows_mut(0)?;
                for (index, primitive) in primitives.iter().enumerate() {
                    if precomputed_bounds
                        .and_then(|bounds| bounds.get(index))
                        .is_some_and(|bounds| !bounds.intersects(frame_bounds))
                    {
                        continue;
                    }
                    self.draw_luma_primitive(&mut rows, width, height, primitive)?;
                }
                Ok(())
            }
            _ => {
                return Err(EidosError::UnsupportedFormat { fourcc });
            }
        }
    }

    fn draw_packed_primitive(
        &self,
        rows: &mut VisibleRowsMut<'_>,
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
                    rows: rows,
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
                    rows: rows,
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
        rows: &mut VisibleRowsMut<'_>,
        width: i32,
        height: i32,
        primitive: &DrawPrimitive,
    ) -> EidosResult<()> {
        for segment in primitive_segments(primitive) {
            draw_luma_line(
                rows,
                width,
                height,
                segment.0,
                segment.1,
                segment.2,
                self.config,
            )?;
        }
        for point in primitive_points(primitive) {
            draw_luma_point(rows, width, height, point.0, point.1, self.config)?;
        }
        Ok(())
    }
}
