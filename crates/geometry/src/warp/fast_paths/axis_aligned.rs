use super::*;
use std::sync::atomic::{AtomicU8, Ordering};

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
    let (tx, ty) = affine_translation(transform)?;
    if tx.fract() != 0.0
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

pub(crate) fn affine_translation(transform: crate::AffineTransform) -> Option<(f32, f32)> {
    if transform.m[0][0] != 1.0
        || transform.m[0][1] != 0.0
        || transform.m[1][0] != 0.0
        || transform.m[1][1] != 1.0
    {
        return None;
    }
    let tx = transform.m[0][2];
    let ty = transform.m[1][2];
    if !tx.is_finite() || !ty.is_finite() {
        return None;
    }
    Some((tx, ty))
}

pub(crate) fn affine_axis_aligned(
    transform: crate::AffineTransform,
) -> Option<(f32, f32, f32, f32)> {
    if transform.m[0][1] != 0.0 || transform.m[1][0] != 0.0 {
        return None;
    }
    let sx = transform.m[0][0];
    let sy = transform.m[1][1];
    let tx = transform.m[0][2];
    let ty = transform.m[1][2];
    if !sx.is_finite() || !sy.is_finite() || !tx.is_finite() || !ty.is_finite() {
        return None;
    }
    Some((sx, sy, tx, ty))
}

pub(crate) fn execute_translate_nearest_clamp_first_plane(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    tx: i32,
    ty: i32,
) -> EidosResult<WarpRowExecution> {
    let format_class = validate_readable(src)?.format_class();
    let bpp = first_plane_bytes_per_pixel(format_class)?;
    let src_width = src.descriptor().width as usize;
    let src_height = src.descriptor().height as usize;
    let dst_width = dst.descriptor().width as usize;
    let dst_height = dst.descriptor().height as usize;
    if src_width == 0 || src_height == 0 || dst_width == 0 || dst_height == 0 {
        let rows = eidos_frame::row_execution::for_each_visible_row_mut(dst, 0, |_, _| Ok(()))?;
        return Ok(WarpRowExecution::scalar(rows));
    }
    let src_rows = src.visible_rows(0)?;
    let rows = eidos_frame::row_execution::for_each_visible_row_mut_with_hint(
        dst,
        0,
        eidos_frame::row_execution::RowExecutionWorkHint::BandwidthBound,
        |dy, dst_row| {
            let sy = clamp_shifted_index(dy, ty, src_height);
            let src_row = src_rows.row(sy).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "warp translation source row is outside frame data",
            })?;
            let src_len = src_width.saturating_mul(bpp);
            let dst_len = dst_width.saturating_mul(bpp);
            let src_data =
                src_row
                    .data()
                    .get(..src_len)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "warp translation source row is shorter than visible width",
                    })?;
            let dst_data =
                dst_row
                    .get_mut(..dst_len)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "warp translation destination row is shorter than visible width",
                    })?;
            copy_translated_clamp_row(src_data, dst_data, src_width, dst_width, bpp, tx);
            Ok(())
        },
    )?;
    Ok(WarpRowExecution::scalar(rows))
}

pub(crate) fn execute_scale_nearest_clamp_first_plane(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    bpp: usize,
    sx: f32,
    sy: f32,
    tx: f32,
    ty: f32,
) -> EidosResult<WarpRowExecution> {
    let src_width = src.descriptor().width as usize;
    let src_height = src.descriptor().height as usize;
    let dst_width = dst.descriptor().width as usize;
    let dst_height = dst.descriptor().height as usize;
    if src_width == 0 || src_height == 0 || dst_width == 0 || dst_height == 0 {
        let rows = eidos_frame::row_execution::for_each_visible_row_mut(dst, 0, |_, _| Ok(()))?;
        return Ok(WarpRowExecution::scalar(rows));
    }
    if bpp == 0 || bpp > 4 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "warp nearest scale fast path supports one to four first-plane channels",
        });
    }

    let src_rows = src.visible_rows(0)?;
    let rows = eidos_frame::row_execution::for_each_visible_row_mut(dst, 0, |dy, dst_row| {
        let syi = clamp_i32_to_index((dy as f32).mul_add(sy, ty).round() as i32, src_height);
        let src_row = src_rows
            .row(syi)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "warp scale source row is outside frame data",
            })?;
        let src_len = src_width.saturating_mul(bpp);
        let dst_len = dst_width.saturating_mul(bpp);
        let src_data = src_row
            .data()
            .get(..src_len)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "warp scale source row is shorter than visible width",
            })?;
        let dst_data = dst_row
            .get_mut(..dst_len)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "warp scale destination row is shorter than visible width",
            })?;
        fill_nearest_axis_aligned_clamp_row(src_data, dst_data, src_width, dst_width, bpp, sx, tx);
        Ok(())
    })?;
    Ok(WarpRowExecution::scalar(rows))
}

pub(crate) fn execute_translate_linear_clamp_first_plane(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    bpp: usize,
    tx: f32,
    ty: f32,
) -> EidosResult<WarpRowExecution> {
    // At integral coordinates bilinear interpolation has zero fractional
    // weights and is exactly nearest-neighbor sampling. Reuse the bulk-copy
    // translation path instead of paying four floating-point samples per
    // output channel.
    if let Some((tx, ty)) = integer_translation(crate::AffineTransform::translation(tx, ty)) {
        return execute_translate_nearest_clamp_first_plane(src, dst, tx, ty);
    }
    let src_width = src.descriptor().width as usize;
    let src_height = src.descriptor().height as usize;
    let dst_width = dst.descriptor().width as usize;
    let dst_height = dst.descriptor().height as usize;
    if src_width == 0 || src_height == 0 || dst_width == 0 || dst_height == 0 {
        let rows = eidos_frame::row_execution::for_each_visible_row_mut(dst, 0, |_, _| Ok(()))?;
        return Ok(WarpRowExecution::scalar(rows));
    }
    if bpp == 0 || bpp > 4 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "warp linear fast path supports one to four first-plane channels",
        });
    }

    let src_rows = src.visible_rows(0)?;
    let backend = AtomicU8::new(CvBackendKind::ScalarSpecialized as u8);
    let rows = eidos_frame::row_execution::for_each_visible_row_mut(dst, 0, |dy, dst_row| {
        let y = dy as f32 + ty;
        let y0f = y.floor();
        let wy = y - y0f;
        let y0 = clamp_i32_to_index(y0f as i32, src_height);
        let y1 = clamp_i32_to_index((y0f as i32).saturating_add(1), src_height);
        let row0 = src_rows.row(y0).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "warp linear source row is outside frame data",
        })?;
        let row1 = src_rows.row(y1).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "warp linear source row is outside frame data",
        })?;
        let src_len = src_width.saturating_mul(bpp);
        let dst_len = dst_width.saturating_mul(bpp);
        let src0 = row0
            .data()
            .get(..src_len)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "warp linear source row is shorter than visible width",
            })?;
        let src1 = row1
            .data()
            .get(..src_len)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "warp linear source row is shorter than visible width",
            })?;
        let dst = dst_row
            .get_mut(..dst_len)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "warp linear destination row is shorter than visible width",
            })?;
        let row_backend = match bpp {
            1 => fill_linear_translation_luma_row(src0, src1, dst, src_width, tx, wy),
            3 => {
                fill_linear_translation_packed_row(src0, src1, dst, src_width, bpp, tx, wy);
                CvBackendKind::ScalarSpecialized
            }
            4 => fill_linear_translation_packed4_row(src0, src1, dst, src_width, tx, wy),
            _ => {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "warp linear fast path supports luma, RGB/BGR, and RGBA/BGRA rows",
                });
            }
        };
        backend.fetch_max(row_backend as u8, Ordering::Relaxed);
        Ok(())
    })?;
    Ok(WarpRowExecution {
        rows,
        backend: axis_backend_from_u8(backend.load(Ordering::Relaxed)),
    })
}

pub(crate) fn fill_linear_translation_luma_row(
    row0: &[u8],
    row1: &[u8],
    dst: &mut [u8],
    src_width: usize,
    tx: f32,
    wy: f32,
) -> CvBackendKind {
    #[cfg(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    ))]
    if tx - tx.floor() == 0.5
        && wy == 0.5
        && let Some((start, end)) = half_pixel_interior_span(tx, dst.len(), src_width)
    {
        let base_x = tx.floor() as i32;
        fill_linear_translation_luma_row_scalar(row0, row1, &mut dst[..start], src_width, tx, wy);
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        let vector_written =
            neon::fill_linear_half_luma_row(row0, row1, &mut dst[start..end], start, base_x);
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        let vector_written =
            x86::fill_linear_half_luma_row(row0, row1, &mut dst[start..end], start, base_x);
        let tail_start = start + vector_written;
        fill_linear_translation_luma_row_scalar(
            row0,
            row1,
            &mut dst[tail_start..],
            src_width,
            tx + tail_start as f32,
            wy,
        );
        return linear_vector_backend(vector_written);
    }
    #[cfg(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    ))]
    if let Some((start, end)) = half_pixel_interior_span(tx, dst.len(), src_width) {
        let base_x = tx.floor() as i32;
        let wx = tx - tx.floor();
        fill_linear_translation_luma_row_scalar(row0, row1, &mut dst[..start], src_width, tx, wy);
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        let vector_written = neon::fill_linear_fixed_luma_row(
            row0,
            row1,
            &mut dst[start..end],
            start,
            base_x,
            wx,
            wy,
        );
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        let vector_written = x86::fill_linear_fixed_luma_row(
            row0,
            row1,
            &mut dst[start..end],
            start,
            base_x,
            wx,
            wy,
        );
        let tail_start = start + vector_written;
        fill_linear_translation_luma_row_scalar(
            row0,
            row1,
            &mut dst[tail_start..],
            src_width,
            tx + tail_start as f32,
            wy,
        );
        return linear_vector_backend(vector_written);
    }
    fill_linear_translation_luma_row_scalar(row0, row1, dst, src_width, tx, wy);
    CvBackendKind::ScalarSpecialized
}

fn fill_linear_translation_luma_row_scalar(
    row0: &[u8],
    row1: &[u8],
    dst: &mut [u8],
    src_width: usize,
    tx: f32,
    wy: f32,
) {
    for (dx, out) in dst.iter_mut().enumerate() {
        let x = dx as f32 + tx;
        let x0f = x.floor();
        let wx = x - x0f;
        let x0 = clamp_i32_to_index(x0f as i32, src_width);
        let x1 = clamp_i32_to_index((x0f as i32).saturating_add(1), src_width);
        let p00 = row0[x0] as f32;
        let p10 = row0[x1] as f32;
        let p01 = row1[x0] as f32;
        let p11 = row1[x1] as f32;
        let top = p00.mul_add(1.0 - wx, p10 * wx);
        let bottom = p01.mul_add(1.0 - wx, p11 * wx);
        *out = top.mul_add(1.0 - wy, bottom * wy).round().clamp(0.0, 255.0) as u8;
    }
}

fn half_pixel_interior_span(tx: f32, dst_width: usize, src_width: usize) -> Option<(usize, usize)> {
    if src_width < 2 || dst_width == 0 {
        return None;
    }
    let base_x = tx.floor() as i64;
    let start = 0i64.max(-base_x) as usize;
    let end = (dst_width as i64).min(src_width as i64 - 1 - base_x) as usize;
    (end > start).then_some((start, end))
}

pub(crate) fn fill_linear_translation_packed_row(
    row0: &[u8],
    row1: &[u8],
    dst: &mut [u8],
    src_width: usize,
    bpp: usize,
    tx: f32,
    wy: f32,
) {
    if bpp == 3
        && tx - tx.floor() == 0.5
        && wy == 0.5
        && let Some((start, end)) = half_pixel_interior_span(tx, dst.len() / bpp, src_width)
    {
        let base_x = tx.floor() as i32;
        fill_linear_translation_packed_row(
            row0,
            row1,
            &mut dst[..start * bpp],
            src_width,
            bpp,
            tx,
            wy,
        );
        fill_linear_half_packed3_row_scalar(
            row0,
            row1,
            &mut dst[start * bpp..end * bpp],
            start,
            base_x,
        );
        fill_linear_translation_packed_row(
            row0,
            row1,
            &mut dst[end * bpp..],
            src_width,
            bpp,
            tx + end as f32,
            wy,
        );
        return;
    }
    for dx in 0..(dst.len() / bpp) {
        let x = dx as f32 + tx;
        let x0f = x.floor();
        let wx = x - x0f;
        let x0 = clamp_i32_to_index(x0f as i32, src_width);
        let x1 = clamp_i32_to_index((x0f as i32).saturating_add(1), src_width);
        let p00_start = x0 * bpp;
        let p10_start = x1 * bpp;
        let dst_start = dx * bpp;
        for channel in 0..bpp {
            let p00 = row0[p00_start + channel] as f32;
            let p10 = row0[p10_start + channel] as f32;
            let p01 = row1[p00_start + channel] as f32;
            let p11 = row1[p10_start + channel] as f32;
            let top = p00.mul_add(1.0 - wx, p10 * wx);
            let bottom = p01.mul_add(1.0 - wx, p11 * wx);
            dst[dst_start + channel] =
                top.mul_add(1.0 - wy, bottom * wy).round().clamp(0.0, 255.0) as u8;
        }
    }
}

fn fill_linear_half_packed3_row_scalar(
    row0: &[u8],
    row1: &[u8],
    dst: &mut [u8],
    dst_start_x: usize,
    base_x: i32,
) -> usize {
    let pixels = dst.len() / 3;
    for x in 0..pixels {
        let sx = (dst_start_x + x) as i32 + base_x;
        debug_assert!(sx >= 0);
        let src_start = sx as usize * 3;
        let dst_start = x * 3;
        for channel in 0..3 {
            let sum = u16::from(row0[src_start + channel])
                + u16::from(row0[src_start + 3 + channel])
                + u16::from(row1[src_start + channel])
                + u16::from(row1[src_start + 3 + channel]);
            dst[dst_start + channel] = ((sum + 2) >> 2) as u8;
        }
    }
    pixels
}

pub(crate) fn fill_linear_translation_packed4_row(
    row0: &[u8],
    row1: &[u8],
    dst: &mut [u8],
    src_width: usize,
    tx: f32,
    wy: f32,
) -> CvBackendKind {
    #[cfg(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(feature = "neon", target_arch = "aarch64")
    ))]
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    if tx - tx.floor() == 0.5
        && wy == 0.5
        && let Some((start, end)) = half_pixel_interior_span(tx, dst.len() / 4, src_width)
    {
        let base_x = tx.floor() as i32;
        fill_linear_translation_packed_row(row0, row1, &mut dst[..start * 4], src_width, 4, tx, wy);
        let vector_written = x86::fill_linear_half_packed4_row(
            row0,
            row1,
            &mut dst[start * 4..end * 4],
            start,
            base_x,
        );
        let tail_start = start + vector_written;
        fill_linear_translation_packed_row(
            row0,
            row1,
            &mut dst[tail_start * 4..],
            src_width,
            4,
            tx + tail_start as f32,
            wy,
        );
        return linear_vector_backend(vector_written);
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if tx - tx.floor() == 0.5
        && wy == 0.5
        && let Some((start, end)) = half_pixel_interior_span(tx, dst.len() / 4, src_width)
    {
        let base_x = tx.floor() as i32;
        fill_linear_translation_packed_row(row0, row1, &mut dst[..start * 4], src_width, 4, tx, wy);
        let vector_written = neon::fill_linear_half_packed4_row(
            row0,
            row1,
            &mut dst[start * 4..end * 4],
            start,
            base_x,
        );
        let tail_start = start + vector_written;
        fill_linear_translation_packed_row(
            row0,
            row1,
            &mut dst[tail_start * 4..],
            src_width,
            4,
            tx + tail_start as f32,
            wy,
        );
        return linear_vector_backend(vector_written);
    }
    fill_linear_translation_packed_row(row0, row1, dst, src_width, 4, tx, wy);
    CvBackendKind::ScalarSpecialized
}

#[inline]
#[cfg(any(
    all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
    all(feature = "neon", target_arch = "aarch64")
))]
fn linear_vector_backend(vector_written: usize) -> CvBackendKind {
    if vector_written == 0 {
        return CvBackendKind::ScalarSpecialized;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        return CvBackendKind::Neon;
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        return CvBackendKind::X86Sse2;
    }
    #[allow(unreachable_code)]
    CvBackendKind::ScalarSpecialized
}

#[inline]
fn axis_backend_from_u8(value: u8) -> CvBackendKind {
    match value {
        value if value == CvBackendKind::Neon as u8 => CvBackendKind::Neon,
        value if value == CvBackendKind::X86Sse2 as u8 => CvBackendKind::X86Sse2,
        _ => CvBackendKind::ScalarSpecialized,
    }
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

fn fill_nearest_axis_aligned_clamp_row(
    src: &[u8],
    dst: &mut [u8],
    src_width: usize,
    dst_width: usize,
    bpp: usize,
    sx: f32,
    tx: f32,
) {
    for dx in 0..dst_width {
        let src_x = clamp_i32_to_index((dx as f32).mul_add(sx, tx).round() as i32, src_width);
        let src_start = src_x * bpp;
        let dst_start = dx * bpp;
        dst[dst_start..dst_start + bpp].copy_from_slice(&src[src_start..src_start + bpp]);
    }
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

fn clamp_i32_to_index(value: i32, len: usize) -> usize {
    if value <= 0 {
        0
    } else {
        (value as usize).min(len - 1)
    }
}
