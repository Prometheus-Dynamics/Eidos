pub(crate) use super::*;
use eidos_frame::{fill_packed4_pattern_row, fill_u8_row};
pub(crate) fn copy_first_plane(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
) -> EidosResult<()> {
    let format_class = validate_readable(src)?.format_class();
    let bpp = first_plane_bytes_per_pixel(format_class)?;
    let width_bytes = (src.descriptor().width as usize).checked_mul(bpp).ok_or(
        EidosError::InvalidFrameDescriptor {
            reason: "warp copy row width overflowed",
        },
    )?;
    let src_rows = src.visible_rows(0)?;
    let mut dst_rows = dst.visible_rows_mut(0)?;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "warp copy source row is outside frame data",
            });
            return;
        };
        let Some(src_data) = src_row.data().get(..width_bytes) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "warp copy source row is shorter than visible width",
            });
            return;
        };
        let Some(dst_data) = dst_row.data().get_mut(..width_bytes) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "warp copy destination row is shorter than visible width",
            });
            return;
        };
        dst_data.copy_from_slice(src_data);
    });
    result
}

pub(crate) fn is_identity_remap(map: &[PointF], width: usize) -> bool {
    if width == 0 {
        return map.is_empty();
    }
    map.chunks_exact(width).enumerate().all(|(y, row)| {
        let y = y as f32;
        row.iter()
            .enumerate()
            .all(|(x, point)| point.x == x as f32 && point.y == y)
    })
}

pub(crate) fn integer_translation(transform: crate::AffineTransform) -> Option<(i32, i32)> {
    if transform.m[0][0] != 1.0
        || transform.m[0][1] != 0.0
        || transform.m[1][0] != 0.0
        || transform.m[1][1] != 1.0
    {
        return None;
    }
    let tx = transform.m[0][2];
    let ty = transform.m[1][2];
    if !tx.is_finite()
        || !ty.is_finite()
        || tx.fract() != 0.0
        || ty.fract() != 0.0
        || tx < i32::MIN as f32
        || tx > i32::MAX as f32
        || ty < i32::MIN as f32
        || ty > i32::MAX as f32
    {
        return None;
    }
    Some((tx as i32, ty as i32))
}

pub(crate) fn translate_nearest_clamp_first_plane(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    tx: i32,
    ty: i32,
) -> EidosResult<()> {
    let format_class = validate_readable(src)?.format_class();
    let bpp = first_plane_bytes_per_pixel(format_class)?;
    let src_width = src.descriptor().width as usize;
    let src_height = src.descriptor().height as usize;
    let dst_width = dst.descriptor().width as usize;
    let dst_height = dst.descriptor().height as usize;
    if src_width == 0 || src_height == 0 || dst_width == 0 || dst_height == 0 {
        return Ok(());
    }
    let src_rows = src.visible_rows(0)?;
    let mut dst_rows = dst.visible_rows_mut(0)?;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|dy, mut dst_row| {
        if result.is_err() {
            return;
        }
        let sy = clamp_shifted_index(dy, ty, src_height);
        let Some(src_row) = src_rows.row(sy) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "warp translation source row is outside frame data",
            });
            return;
        };
        let src_len = src_width.saturating_mul(bpp);
        let dst_len = dst_width.saturating_mul(bpp);
        let Some(src_data) = src_row.data().get(..src_len) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "warp translation source row is shorter than visible width",
            });
            return;
        };
        let Some(dst_data) = dst_row.data().get_mut(..dst_len) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "warp translation destination row is shorter than visible width",
            });
            return;
        };
        copy_translated_clamp_row(src_data, dst_data, src_width, dst_width, bpp, tx);
    });
    result
}

pub(crate) fn copy_translated_clamp_row(
    src: &[u8],
    dst: &mut [u8],
    src_width: usize,
    dst_width: usize,
    bpp: usize,
    tx: i32,
) {
    let first = &src[..bpp];
    let last_start = (src_width - 1) * bpp;
    let last = &src[last_start..last_start + bpp];
    let mut dx = 0usize;

    while dx < dst_width && (dx as i64 + tx as i64) < 0 {
        dx += 1;
    }
    fill_border_span(dst, bpp, 0, dx, first);

    let copy_start = dx;
    while dx < dst_width && (dx as i64 + tx as i64) < src_width as i64 {
        dx += 1;
    }

    if dx > copy_start {
        let sx = (copy_start as i64 + tx as i64) as usize;
        let len = dx - copy_start;
        let src_start = sx * bpp;
        let byte_len = len * bpp;
        let dst_start = copy_start * bpp;
        dst[dst_start..dst_start + byte_len].copy_from_slice(&src[src_start..src_start + byte_len]);
    }

    fill_border_span(dst, bpp, dx, dst_width, last);
}

fn fill_border_span(dst: &mut [u8], bpp: usize, start_x: usize, end_x: usize, pixel: &[u8]) {
    if start_x >= end_x {
        return;
    }
    let span_start = start_x * bpp;
    let span_width = end_x - start_x;
    let span_bytes = span_width * bpp;
    let row = &mut dst[span_start..span_start + span_bytes];
    if span_width < 16 {
        fill_border_span_scalar(row, bpp, pixel);
        return;
    }
    match bpp {
        1 => fill_u8_row(span_width, row, pixel[0]),
        4 => fill_packed4_pattern_row(span_width, row, [pixel[0], pixel[1], pixel[2], pixel[3]]),
        _ => fill_border_span_scalar(row, bpp, pixel),
    }
}

fn fill_border_span_scalar(row: &mut [u8], bpp: usize, pixel: &[u8]) {
    for chunk in row.chunks_exact_mut(bpp) {
        chunk.copy_from_slice(pixel);
    }
}

pub(crate) fn clamp_shifted_index(index: usize, delta: i32, len: usize) -> usize {
    let shifted = index as i64 + delta as i64;
    shifted.clamp(0, len.saturating_sub(1) as i64) as usize
}
