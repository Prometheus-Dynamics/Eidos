use crate::pixels::write_luma_pixel;
use crate::raster::{
    draw_circle, draw_ellipse, draw_line, draw_point, draw_polygon, draw_polyline, draw_rect,
};
use crate::{
    DrawArgs, DrawConfig, DrawPrimitive, EidosResult, PointF, PointI, PrimitiveDrawer, RectI, Rgba8,
};
use eidos_core::{EidosError, VisibleRowsMut};
use eidos_frame::{FrameFormatClass, PackedChannels, validate_writable};

impl PrimitiveDrawer {
    pub fn new(config: DrawConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> DrawConfig {
        self.config
    }

    pub fn apply(&mut self, args: DrawArgs<'_>) -> EidosResult<()> {
        let descriptor = args.frame.descriptor();
        let width = descriptor.width as i32;
        let height = descriptor.height as i32;
        let fourcc = descriptor.fourcc;
        let writable = validate_writable(args.frame)?;
        match writable.format_class() {
            FrameFormatClass::PackedColor(channels) => {
                let mut rows = args.frame.visible_rows_mut(0)?;
                for primitive in args.primitives {
                    self.draw_packed_primitive(&mut rows, channels, width, height, primitive)?;
                }
                Ok(())
            }
            FrameFormatClass::Luma8 => {
                let mut rows = args.frame.visible_rows_mut(0)?;
                for primitive in args.primitives {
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

fn point_f_to_i(point: PointF) -> PointI {
    PointI {
        x: point.x.round() as i32,
        y: point.y.round() as i32,
    }
}

fn frustum_edges(corners: &[PointI; 8]) -> impl Iterator<Item = (PointI, PointI)> + '_ {
    const EDGES: [(usize, usize); 12] = [
        (0, 1),
        (1, 2),
        (2, 3),
        (3, 0),
        (4, 5),
        (5, 6),
        (6, 7),
        (7, 4),
        (0, 4),
        (1, 5),
        (2, 6),
        (3, 7),
    ];
    EDGES
        .into_iter()
        .map(|(start, end)| (corners[start], corners[end]))
}

fn primitive_segments(primitive: &DrawPrimitive) -> Vec<(PointI, PointI, Rgba8)> {
    match primitive {
        DrawPrimitive::Line { start, end, color }
        | DrawPrimitive::Arrow {
            start, end, color, ..
        } => vec![(*start, *end, *color)],
        DrawPrimitive::Track {
            previous,
            current,
            color,
            ..
        } => vec![(*previous, *current, *color)],
        DrawPrimitive::Vector {
            start,
            dx,
            dy,
            color,
            ..
        } => vec![(
            *start,
            PointI {
                x: start.x.saturating_add(*dx),
                y: start.y.saturating_add(*dy),
            },
            *color,
        )],
        DrawPrimitive::Crosshair { center, arm, color } => {
            let arm = *arm as i32;
            vec![
                (
                    PointI {
                        x: center.x - arm,
                        y: center.y,
                    },
                    PointI {
                        x: center.x + arm,
                        y: center.y,
                    },
                    *color,
                ),
                (
                    PointI {
                        x: center.x,
                        y: center.y - arm,
                    },
                    PointI {
                        x: center.x,
                        y: center.y + arm,
                    },
                    *color,
                ),
            ]
        }
        DrawPrimitive::Polyline {
            points,
            closed,
            color,
        } => polyline_segments(points, *closed, *color),
        DrawPrimitive::Polygon {
            points,
            color,
            filled: _,
        } => polyline_segments(points, true, *color),
        DrawPrimitive::Quad { quad, color, .. } => {
            let points = quad.corners.map(point_f_to_i);
            polyline_segments(&points, true, *color)
        }
        DrawPrimitive::RotatedRect { rect, color, .. } => {
            let points = rect.corners().map(point_f_to_i);
            polyline_segments(&points, true, *color)
        }
        DrawPrimitive::Rect {
            rect,
            color,
            filled: _,
        } => {
            let x0 = rect.x;
            let y0 = rect.y;
            let x1 = rect.x.saturating_add(rect.width as i32).saturating_sub(1);
            let y1 = rect.y.saturating_add(rect.height as i32).saturating_sub(1);
            polyline_segments(
                &[
                    PointI { x: x0, y: y0 },
                    PointI { x: x1, y: y0 },
                    PointI { x: x1, y: y1 },
                    PointI { x: x0, y: y1 },
                ],
                true,
                *color,
            )
        }
        DrawPrimitive::Frustum { corners, color } => frustum_edges(corners)
            .map(|(start, end)| (start, end, *color))
            .collect(),
        _ => Vec::new(),
    }
}

fn primitive_points(primitive: &DrawPrimitive) -> Vec<(PointI, Rgba8)> {
    match primitive {
        DrawPrimitive::Point { point, color } => vec![(*point, *color)],
        DrawPrimitive::Points { points, color } => {
            points.iter().map(|point| (*point, *color)).collect()
        }
        DrawPrimitive::Keypoint {
            point,
            radius,
            color,
        } => {
            let arm = *radius as i32;
            vec![
                (*point, *color),
                (
                    PointI {
                        x: point.x - arm,
                        y: point.y,
                    },
                    *color,
                ),
                (
                    PointI {
                        x: point.x + arm,
                        y: point.y,
                    },
                    *color,
                ),
                (
                    PointI {
                        x: point.x,
                        y: point.y - arm,
                    },
                    *color,
                ),
                (
                    PointI {
                        x: point.x,
                        y: point.y + arm,
                    },
                    *color,
                ),
            ]
        }
        DrawPrimitive::Circle {
            center,
            radius,
            color,
            ..
        } => circle_points(*center, *radius, *color),
        _ => Vec::new(),
    }
}

fn polyline_segments(
    points: &[PointI],
    closed: bool,
    color: Rgba8,
) -> Vec<(PointI, PointI, Rgba8)> {
    if points.len() < 2 {
        return Vec::new();
    }
    let mut segments = points
        .windows(2)
        .map(|points| (points[0], points[1], color))
        .collect::<Vec<_>>();
    if closed {
        segments.push((
            *points.last().expect("points is non-empty"),
            points[0],
            color,
        ));
    }
    segments
}

fn circle_points(center: PointI, radius: u32, color: Rgba8) -> Vec<(PointI, Rgba8)> {
    let radius = radius as i32;
    let mut points = Vec::new();
    for y in center.y - radius..=center.y + radius {
        for x in center.x - radius..=center.x + radius {
            let dx = x - center.x;
            let dy = y - center.y;
            let d2 = dx.saturating_mul(dx).saturating_add(dy.saturating_mul(dy));
            if d2 <= radius.saturating_mul(radius)
                && d2 >= (radius - 1).max(0).saturating_mul((radius - 1).max(0))
            {
                points.push((PointI { x, y }, color));
            }
        }
    }
    points
}

fn draw_luma_line(
    rows: &mut VisibleRowsMut<'_>,
    width: i32,
    height: i32,
    start: PointI,
    end: PointI,
    color: Rgba8,
    config: DrawConfig,
) -> EidosResult<()> {
    let mut x0 = start.x;
    let mut y0 = start.y;
    let x1 = end.x;
    let y1 = end.y;
    let dx = (x1 - x0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let dy = -(y1 - y0).abs();
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    loop {
        draw_luma_point(rows, width, height, PointI { x: x0, y: y0 }, color, config)?;
        if x0 == x1 && y0 == y1 {
            return Ok(());
        }
        let e2 = err.saturating_mul(2);
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
    }
}

fn draw_luma_point(
    rows: &mut VisibleRowsMut<'_>,
    width: i32,
    height: i32,
    point: PointI,
    color: Rgba8,
    config: DrawConfig,
) -> EidosResult<()> {
    if point.x < 0 || point.y < 0 || point.x >= width || point.y >= height {
        return Ok(());
    }
    let row_index = point.y as usize;
    let x = point.x as usize;
    let mut result = Ok(());
    rows.for_each_row_mut(|y, mut row| {
        if y != row_index || result.is_err() {
            return;
        }
        let Some(pixel) = row.data().get_mut(x) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "luma draw pixel is outside row data",
            });
            return;
        };
        write_luma_pixel(pixel, color, config.blend);
    });
    result
}

struct RasterTarget<'rows, 'frame> {
    rows: &'rows mut VisibleRowsMut<'frame>,
    channels: PackedChannels,
    width: i32,
    height: i32,
    config: DrawConfig,
}

fn draw_arrow(
    target: &mut RasterTarget<'_, '_>,
    start: PointI,
    end: PointI,
    color: Rgba8,
    head_len: u32,
) -> EidosResult<()> {
    draw_line(
        target.rows,
        target.channels,
        target.width,
        target.height,
        start,
        end,
        color,
        target.config,
    )?;
    if head_len == 0 || start == end {
        return Ok(());
    }

    let dx = (end.x - start.x) as f32;
    let dy = (end.y - start.y) as f32;
    let len = (dx * dx + dy * dy).sqrt();
    if len <= f32::EPSILON {
        return Ok(());
    }

    let ux = dx / len;
    let uy = dy / len;
    let px = -uy;
    let py = ux;
    let head = head_len as f32;
    let wing = head * 0.5;
    let base_x = end.x as f32 - ux * head;
    let base_y = end.y as f32 - uy * head;

    let left = PointI {
        x: (base_x + px * wing).round() as i32,
        y: (base_y + py * wing).round() as i32,
    };
    let right = PointI {
        x: (base_x - px * wing).round() as i32,
        y: (base_y - py * wing).round() as i32,
    };

    draw_line(
        target.rows,
        target.channels,
        target.width,
        target.height,
        end,
        left,
        color,
        target.config,
    )?;
    draw_line(
        target.rows,
        target.channels,
        target.width,
        target.height,
        end,
        right,
        color,
        target.config,
    )
}
