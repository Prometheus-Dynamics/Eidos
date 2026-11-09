pub(crate) use super::*;

pub(crate) use crate::pixels::{DrawRows, DrawSpan, write_pixel, write_span};
pub(crate) use crate::{DrawConfig, EidosResult, PointI, RectI, Rgba8};
pub(crate) use eidos_core::EidosError;
pub(crate) use eidos_frame::PackedChannels;

pub(crate) fn draw_rect(
    rows: &mut DrawRows<'_>,
    channels: PackedChannels,
    width: i32,
    height: i32,
    rect: RectI,
    color: Rgba8,
    filled: bool,
    config: DrawConfig,
) -> EidosResult<()> {
    if rect.width == 0 || rect.height == 0 {
        return Ok(());
    }
    let x0 = rect.x;
    let y0 = rect.y;
    let x1 = rect.x.saturating_add(rect.width as i32).saturating_sub(1);
    let y1 = rect.y.saturating_add(rect.height as i32).saturating_sub(1);

    if filled {
        draw_filled_rect_span(rows, channels, width, height, x0, y0, x1, y1, color, config)?;
    } else if !config.stroke.is_plain() {
        let corners = [
            PointI { x: x0, y: y0 },
            PointI { x: x1, y: y0 },
            PointI { x: x1, y: y1 },
            PointI { x: x0, y: y1 },
        ];
        draw_polyline(rows, channels, width, height, &corners, true, color, config)?;
    } else {
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        if crate::raster::rvv::rect_outline(
            rows,
            channels,
            width,
            height,
            rect,
            color,
            config.blend,
        )? {
            return Ok(());
        }
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        if crate::raster::neon::rect_outline(
            rows,
            channels,
            width,
            height,
            rect,
            color,
            config.blend,
        )? {
            return Ok(());
        }
        for x in x0..=x1 {
            draw_point(
                rows,
                channels,
                width,
                height,
                PointI { x, y: y0 },
                color,
                config,
            )?;
            if y1 != y0 {
                draw_point(
                    rows,
                    channels,
                    width,
                    height,
                    PointI { x, y: y1 },
                    color,
                    config,
                )?;
            }
        }
        for y in y0.saturating_add(1)..y1 {
            draw_point(
                rows,
                channels,
                width,
                height,
                PointI { x: x0, y },
                color,
                config,
            )?;
            if x1 != x0 {
                draw_point(
                    rows,
                    channels,
                    width,
                    height,
                    PointI { x: x1, y },
                    color,
                    config,
                )?;
            }
        }
    }
    Ok(())
}

fn draw_filled_rect_span(
    rows: &mut DrawRows<'_>,
    channels: PackedChannels,
    width: i32,
    height: i32,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    color: Rgba8,
    config: DrawConfig,
) -> EidosResult<()> {
    let top = y0.max(0);
    let bottom = y1.min(height.saturating_sub(1));
    if top > bottom {
        return Ok(());
    }
    let Some(first_span) = DrawSpan::horizontal_clipped(top, x0, x1, width, height) else {
        return Ok(());
    };
    let end = first_span.end_byte(channels)?;
    let mut result = Ok(());
    rows.for_each_row_mut(|y, mut row| {
        if result.is_err() || y < top as usize || y > bottom as usize {
            return;
        }
        if row.data().len() < end {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "filled rectangle span is outside row data",
            });
            return;
        }
        let span = DrawSpan { y, ..first_span };
        let backend = write_span(row.data(), channels, span, color, config.blend);
        eidos_frame::backend_tally::note(backend, span.width);
    });
    result
}

pub(crate) fn draw_polyline(
    rows: &mut DrawRows<'_>,
    channels: PackedChannels,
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
        draw_line(
            rows, channels, width, height, segment[0], segment[1], color, config,
        )?;
    }
    if closed {
        draw_line(
            rows,
            channels,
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

pub(crate) fn draw_polygon(
    rows: &mut DrawRows<'_>,
    channels: PackedChannels,
    width: i32,
    height: i32,
    points: &[PointI],
    color: Rgba8,
    filled: bool,
    config: DrawConfig,
) -> EidosResult<()> {
    if points.len() < 2 {
        return Ok(());
    }
    if filled && points.len() >= 3 {
        fill_polygon(rows, channels, width, height, points, color, config)?;
    }
    draw_polyline(rows, channels, width, height, points, true, color, config)
}
