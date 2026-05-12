pub(crate) use super::*;

pub(crate) use crate::pixels::write_pixel;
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
        for y in y0..=y1 {
            for x in x0..=x1 {
                draw_point(
                    rows,
                    channels,
                    width,
                    height,
                    PointI { x, y },
                    color,
                    config,
                )?;
            }
        }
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
