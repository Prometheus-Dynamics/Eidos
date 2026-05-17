pub(crate) use super::*;
pub(crate) use crate::types::ResizeLinearIndex;
pub(crate) fn resize_roi_nearest(
    src_rows: eidos_core::VisibleRows<'_>,
    dst_rows: &mut eidos_core::VisibleRowsMut<'_>,
    roi: crate::RectI,
    dst_width: usize,
    dst_height: usize,
    bpp: usize,
) -> EidosResult<()> {
    let roi_w = roi.width as usize;
    let roi_h = roi.height as usize;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|dy, mut dst_row| {
        if result.is_err() {
            return;
        }
        let sy = roi.y as usize + dy.saturating_mul(roi_h) / dst_height;
        let Some(src_row) = src_rows.row(sy) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "ROI resize source row is outside frame data",
            });
            return;
        };
        for dx in 0..dst_width {
            let sx = roi.x as usize + dx.saturating_mul(roi_w) / dst_width;
            if let Err(err) = copy_pixel(src_row.data(), dst_row.data(), sx, dx, bpp, "resize") {
                result = Err(err);
                return;
            }
        }
    });
    result
}

pub(crate) fn resize_roi_linear(
    src_rows: eidos_core::VisibleRows<'_>,
    dst_rows: &mut eidos_core::VisibleRowsMut<'_>,
    roi: crate::RectI,
    dst_width: usize,
    dst_height: usize,
    bpp: usize,
) -> EidosResult<()> {
    let roi_w = roi.width as usize;
    let roi_h = roi.height as usize;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|dy, mut dst_row| {
        if result.is_err() {
            return;
        }
        let fy = if dst_height <= 1 {
            0.0
        } else {
            dy as f32 * (roi_h - 1) as f32 / (dst_height - 1) as f32
        };
        let y0 = roi.y as usize + fy.floor() as usize;
        let y1 = (y0 + 1).min(roi.bottom() as usize - 1);
        let wy = fy - fy.floor();
        let (Some(row0), Some(row1)) = (src_rows.row(y0), src_rows.row(y1)) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "linear ROI resize source row is outside frame data",
            });
            return;
        };
        for dx in 0..dst_width {
            let fx = if dst_width <= 1 {
                0.0
            } else {
                dx as f32 * (roi_w - 1) as f32 / (dst_width - 1) as f32
            };
            let x0 = roi.x as usize + fx.floor() as usize;
            let x1 = (x0 + 1).min(roi.right() as usize - 1);
            let wx = fx - fx.floor();
            for channel in 0..bpp {
                let p00 = row0.data()[x0 * bpp + channel] as f32;
                let p10 = row0.data()[x1 * bpp + channel] as f32;
                let p01 = row1.data()[x0 * bpp + channel] as f32;
                let p11 = row1.data()[x1 * bpp + channel] as f32;
                let top = p00 + (p10 - p00) * wx;
                let bottom = p01 + (p11 - p01) * wx;
                dst_row.data()[dx * bpp + channel] =
                    (top + (bottom - top) * wy).round().clamp(0.0, 255.0) as u8;
            }
        }
    });
    result
}
pub(crate) fn resize_linear(
    src_rows: eidos_core::VisibleRows<'_>,
    dst_rows: &mut eidos_core::VisibleRowsMut<'_>,
    x_indices: &[ResizeLinearIndex],
    y_indices: &[ResizeLinearIndex],
    bpp: usize,
) -> EidosResult<()> {
    const SCALE: u64 = 1 << 16;
    const ROUND: u64 = 1 << 31;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|dy, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y = y_indices[dy];
        let (Some(row0), Some(row1)) = (src_rows.row(y.first), src_rows.row(y.second)) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "linear resize source row is outside frame data",
            });
            return;
        };
        for (dx, x) in x_indices.iter().copied().enumerate() {
            let wx = u64::from(x.weight);
            let wy = u64::from(y.weight);
            let inv_wx = SCALE - wx;
            let inv_wy = SCALE - wy;
            for channel in 0..bpp {
                let p00 = u64::from(row0.data()[x.first * bpp + channel]);
                let p10 = u64::from(row0.data()[x.second * bpp + channel]);
                let p01 = u64::from(row1.data()[x.first * bpp + channel]);
                let p11 = u64::from(row1.data()[x.second * bpp + channel]);
                let weighted = p00 * inv_wx * inv_wy
                    + p10 * wx * inv_wy
                    + p01 * inv_wx * wy
                    + p11 * wx * wy
                    + ROUND;
                dst_row.data()[dx * bpp + channel] = (weighted >> 32) as u8;
            }
        }
    });
    result
}

pub(crate) fn build_linear_indices(
    indices: &mut Vec<ResizeLinearIndex>,
    src_len: usize,
    dst_len: usize,
) {
    indices.clear();
    indices.reserve(dst_len);
    for d in 0..dst_len {
        let f = if dst_len <= 1 {
            0.0
        } else {
            d as f32 * (src_len - 1) as f32 / (dst_len - 1) as f32
        };
        let first = f.floor() as usize;
        indices.push(ResizeLinearIndex {
            first,
            second: (first + 1).min(src_len - 1),
            weight: ((f - first as f32) * 65_536.0).round().clamp(0.0, 65_536.0) as u32,
        });
    }
}

pub(crate) fn resize_area_downscale(
    src_rows: eidos_core::VisibleRows<'_>,
    dst_rows: &mut eidos_core::VisibleRowsMut<'_>,
    src_width: usize,
    src_height: usize,
    dst_width: usize,
    bpp: usize,
) -> EidosResult<()> {
    let dst_height = dst_rows.len();
    if !src_width.is_multiple_of(dst_width) || !src_height.is_multiple_of(dst_height) {
        return Err(EidosError::IncompatibleFrames {
            reason: "area resize requires integer downscale ratios",
        });
    }
    let scale_x = src_width / dst_width;
    let scale_y = src_height / dst_height;
    let area = (scale_x * scale_y) as u32;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|dy, mut dst_row| {
        if result.is_err() {
            return;
        }
        for dx in 0..dst_width {
            let mut sums = [0u32; 4];
            for oy in 0..scale_y {
                let Some(src_row) = src_rows.row(dy * scale_y + oy) else {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "area resize source row is outside frame data",
                    });
                    return;
                };
                for ox in 0..scale_x {
                    let start = ((dx * scale_x) + ox) * bpp;
                    for (channel, sum) in sums.iter_mut().enumerate().take(bpp) {
                        *sum += src_row.data()[start + channel] as u32;
                    }
                }
            }
            let dst_start = dx * bpp;
            for (channel, sum) in sums.iter().enumerate().take(bpp) {
                dst_row.data()[dst_start + channel] = ((*sum + (area / 2)) / area) as u8;
            }
        }
    });
    result
}
