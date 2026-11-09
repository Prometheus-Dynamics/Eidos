pub(crate) use super::*;
use crate::raster::{StrokeCanvas, StrokeSurface, draw_stroke_segment};
pub(crate) fn draw_luma_line(
    rows: &mut DrawRows<'_>,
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
            surface: StrokeSurface::Luma,
            width,
            height,
            config,
        };
        return draw_stroke_segment(&mut canvas, start, end, color);
    }
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if crate::raster::rvv::line(rows, None, width, height, start, end, color, config.blend)? {
        return Ok(());
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if crate::raster::neon::line(rows, None, width, height, start, end, color, config.blend)? {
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

pub(crate) fn draw_luma_point(
    rows: &mut DrawRows<'_>,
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
    if result.is_ok() {
        rows.record(eidos_core::CvBackendKind::ScalarSpecialized, 1);
    }
    result
}
