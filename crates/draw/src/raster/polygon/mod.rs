pub(crate) use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;
pub(crate) fn fill_polygon(
    rows: &mut DrawRows<'_>,
    channels: PackedChannels,
    width: i32,
    height: i32,
    points: &[PointI],
    color: Rgba8,
    config: DrawConfig,
) -> EidosResult<()> {
    let Some(min_y) = points.iter().map(|point| point.y).min() else {
        return Ok(());
    };
    let Some(max_y) = points.iter().map(|point| point.y).max() else {
        return Ok(());
    };
    let y_start = min_y.max(0);
    let y_end = max_y.min(height.saturating_sub(1));
    let mut intersections = Vec::with_capacity(points.len());
    for y in y_start..=y_end {
        let scan_y = y as f32 + 0.5;
        intersections.clear();
        for index in 0..points.len() {
            let a = points[index];
            let b = points[(index + 1) % points.len()];
            if a.y == b.y {
                continue;
            }
            let ay = a.y as f32;
            let by = b.y as f32;
            let min_edge_y = ay.min(by);
            let max_edge_y = ay.max(by);
            if scan_y < min_edge_y || scan_y >= max_edge_y {
                continue;
            }
            let t = (scan_y - ay) / (by - ay);
            intersections.push(a.x as f32 + t * (b.x - a.x) as f32);
        }
        intersections.sort_by(f32::total_cmp);
        for pair in intersections.chunks_exact(2) {
            let x_start = pair[0].ceil() as i32;
            let x_end = pair[1].floor() as i32;
            for x in x_start.max(0)..=x_end.min(width.saturating_sub(1)) {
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
    }
    Ok(())
}

pub(crate) fn draw_circle(
    rows: &mut DrawRows<'_>,
    channels: PackedChannels,
    bounds: RectI,
    center: PointI,
    radius: u32,
    color: Rgba8,
    filled: bool,
    config: DrawConfig,
) -> EidosResult<()> {
    if !filled && !config.stroke.is_plain() {
        let mut canvas = StrokeCanvas {
            rows,
            surface: StrokeSurface::Packed(channels),
            width: bounds.width as i32,
            height: bounds.height as i32,
            config,
        };
        return draw_stroke_ring(&mut canvas, center, radius, color);
    }
    let radius = radius as i32;
    let r2 = radius.saturating_mul(radius);
    for y in center.y - radius..=center.y + radius {
        for x in center.x - radius..=center.x + radius {
            let dx = x - center.x;
            let dy = y - center.y;
            let d2 = dx.saturating_mul(dx).saturating_add(dy.saturating_mul(dy));
            let on_edge = d2 <= r2 && d2 >= (radius - 1).max(0).saturating_mul((radius - 1).max(0));
            if (filled && d2 <= r2) || (!filled && on_edge) {
                draw_point(
                    rows,
                    channels,
                    bounds.width as i32,
                    bounds.height as i32,
                    PointI { x, y },
                    color,
                    config,
                )?;
            }
        }
    }
    Ok(())
}

pub(crate) fn draw_ellipse(
    rows: &mut DrawRows<'_>,
    channels: PackedChannels,
    bounds: RectI,
    center: PointI,
    radii: (u32, u32),
    color: Rgba8,
    filled: bool,
    config: DrawConfig,
) -> EidosResult<()> {
    let (radius_x, radius_y) = radii;
    if radius_x == 0 || radius_y == 0 {
        return Ok(());
    }
    let rx = radius_x as i32;
    let ry = radius_y as i32;
    let rx2 = (rx * rx) as f32;
    let ry2 = (ry * ry) as f32;
    for y in center.y - ry..=center.y + ry {
        for x in center.x - rx..=center.x + rx {
            let dx = (x - center.x) as f32;
            let dy = (y - center.y) as f32;
            let value = (dx * dx / rx2) + (dy * dy / ry2);
            if (filled && value <= 1.0) || (!filled && (0.85..=1.15).contains(&value)) {
                draw_point(
                    rows,
                    channels,
                    bounds.width as i32,
                    bounds.height as i32,
                    PointI { x, y },
                    color,
                    config,
                )?;
            }
        }
    }
    Ok(())
}

pub(crate) fn draw_line(
    rows: &mut DrawRows<'_>,
    channels: PackedChannels,
    width: i32,
    height: i32,
    start: PointI,
    end: PointI,
    color: Rgba8,
    config: DrawConfig,
) -> EidosResult<()> {
    if !config.stroke.is_plain() {
        let mut canvas = StrokeCanvas {
            rows,
            surface: StrokeSurface::Packed(channels),
            width,
            height,
            config,
        };
        return draw_stroke_segment(&mut canvas, start, end, color);
    }
    if start.y == end.y {
        return draw_horizontal_line_span(rows, channels, width, height, start, end, color, config);
    }
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if crate::raster::rvv::line(
        rows,
        Some(channels),
        width,
        height,
        start,
        end,
        color,
        config.blend,
    )? {
        return Ok(());
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if crate::raster::neon::line(
        rows,
        Some(channels),
        width,
        height,
        start,
        end,
        color,
        config.blend,
    )? {
        return Ok(());
    }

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
        draw_point(
            rows,
            channels,
            width,
            height,
            PointI { x: x0, y: y0 },
            color,
            config,
        )?;
        if x0 == x1 && y0 == y1 {
            break;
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
    Ok(())
}

fn draw_horizontal_line_span(
    rows: &mut DrawRows<'_>,
    channels: PackedChannels,
    width: i32,
    height: i32,
    start: PointI,
    end: PointI,
    color: Rgba8,
    config: DrawConfig,
) -> EidosResult<()> {
    let Some(span) = DrawSpan::horizontal_clipped(start.y, start.x, end.x, width, height) else {
        return Ok(());
    };
    let end_byte = span.end_byte(channels)?;
    let mut result = Ok(());
    rows.for_each_row_mut(|y, mut row| {
        if y != span.y || result.is_err() {
            return;
        }
        if row.data().len() < end_byte {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "horizontal line span is outside row data",
            });
            return;
        }
        let backend = write_span(row.data(), channels, span, color, config.blend);
        eidos_frame::backend_tally::note(backend, span.width);
    });
    result
}

pub(crate) fn draw_point(
    rows: &mut DrawRows<'_>,
    channels: PackedChannels,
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
    let bpp = channels.bytes_per_pixel();
    let start = x
        .checked_mul(bpp)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "draw pixel byte offset overflowed",
        })?;
    let mut result = Ok(());
    rows.for_each_row_mut(|y, mut row| {
        if y != row_index || result.is_err() {
            return;
        }
        let Some(pixel) = row.data().get_mut(start..start + bpp) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "draw pixel is outside row data",
            });
            return;
        };
        write_pixel(pixel, channels, color, config.blend);
    });
    if result.is_ok() {
        rows.record(eidos_core::CvBackendKind::ScalarSpecialized, 1);
    }
    result
}
