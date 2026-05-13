pub(crate) use super::*;

pub(crate) use crate::pixels::{write_pixel, write_pixel_span};
pub(crate) use crate::{DrawConfig, EidosResult, PointI, RectI, Rgba8};
pub(crate) use eidos_core::EidosError;
pub(crate) use eidos_frame::PackedChannels;

pub(crate) fn draw_rect(
    rows: &mut eidos_core::VisibleRowsMut<'_>,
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
    } else {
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
    rows: &mut eidos_core::VisibleRowsMut<'_>,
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
    let left = x0.max(0);
    let right = x1.min(width.saturating_sub(1));
    let top = y0.max(0);
    let bottom = y1.min(height.saturating_sub(1));
    if left > right || top > bottom {
        return Ok(());
    }
    let start_x = left as usize;
    let span_width = right.saturating_sub(left).saturating_add(1) as usize;
    let bpp = channels.bytes_per_pixel();
    let end = start_x
        .checked_add(span_width)
        .and_then(|x| x.checked_mul(bpp))
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "filled rectangle span byte offset overflowed",
        })?;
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
        write_pixel_span(
            row.data(),
            channels,
            start_x,
            span_width,
            color,
            config.blend,
        );
    });
    result
}

pub(crate) fn draw_polyline(
    rows: &mut eidos_core::VisibleRowsMut<'_>,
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
    rows: &mut eidos_core::VisibleRowsMut<'_>,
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
