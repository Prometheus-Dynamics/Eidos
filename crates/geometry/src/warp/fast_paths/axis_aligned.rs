use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::vector::{I16x, Lane1, U8Kernel, U8x};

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

// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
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
        let rows = crate::helpers::for_each_row(dst, false, |_, _| Ok(()))?;
        return Ok(WarpRowExecution::scalar(rows));
    }
    let src_rows = src.visible_rows(0)?;
    // Each row also clamps its ends, so this pays on Rayon below the copy
    // floor (640x480 luma: 1.7x on four workers).
    let rows =
        crate::helpers::for_each_work_row(dst, crate::helpers::RowWork::Light, |dy, dst_row| {
            let sy = clamp_shifted_index(dy, ty, src_height);
            let src_row = src_rows
                .row(sy)
                .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                    reason: "warp translation source row is outside frame data",
                })?;
            let src_len = src_width.saturating_mul(bpp);
            let dst_len = dst_width.saturating_mul(bpp);
            let src_data = src_row.data().get(..src_len).ok_or_else(|| {
                EidosError::InvalidFrameDescriptor {
                    reason: "warp translation source row is shorter than visible width",
                }
            })?;
            let dst_data =
                dst_row
                    .get_mut(..dst_len)
                    .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                        reason: "warp translation destination row is shorter than visible width",
                    })?;
            copy_translated_clamp_row(src_data, dst_data, src_width, dst_width, bpp, tx);
            Ok(())
        })?;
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
        let rows = crate::helpers::for_each_row(dst, false, |_, _| Ok(()))?;
        return Ok(WarpRowExecution::scalar(rows));
    }
    if bpp == 0 || bpp > 4 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "warp nearest scale fast path supports one to four first-plane channels",
        });
    }

    let src_rows = src.visible_rows(0)?;
    let rows =
        crate::helpers::for_each_work_row(dst, crate::helpers::RowWork::Kernel, |dy, dst_row| {
            let syi = clamp_i32_to_index((dy as f32).mul_add(sy, ty).round() as i32, src_height);
            let src_row = src_rows
                .row(syi)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "warp scale source row is outside frame data",
                })?;
            let src_len = src_width.saturating_mul(bpp);
            let dst_len = dst_width.saturating_mul(bpp);
            let src_data =
                src_row
                    .data()
                    .get(..src_len)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "warp scale source row is shorter than visible width",
                    })?;
            let dst_data =
                dst_row
                    .get_mut(..dst_len)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "warp scale destination row is shorter than visible width",
                    })?;
            fill_nearest_axis_aligned_clamp_row(
                src_data, dst_data, src_width, dst_width, bpp, sx, tx,
            );
            Ok(())
        })?;
    Ok(WarpRowExecution::scalar(rows))
}

// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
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
        let rows = crate::helpers::for_each_row(dst, false, |_, _| Ok(()))?;
        return Ok(WarpRowExecution::scalar(rows));
    }
    if bpp == 0 || bpp > 4 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "warp linear fast path supports one to four first-plane channels",
        });
    }

    let src_rows = src.visible_rows(0)?;
    let (rows, backend) = eidos_frame::backend_tally::tally(
        CvBackendKind::ScalarSpecialized,
        || {
            crate::helpers::for_each_work_row(
                dst,
                crate::helpers::RowWork::Kernel,
                |dy, dst_row| {
                    let y = dy as f32 + ty;
                    let y0f = y.floor();
                    let wy = y - y0f;
                    let y0 = clamp_i32_to_index(y0f as i32, src_height);
                    let y1 = clamp_i32_to_index((y0f as i32).saturating_add(1), src_height);
                    let row0 =
                        src_rows
                            .row(y0)
                            .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                                reason: "warp linear source row is outside frame data",
                            })?;
                    let row1 =
                        src_rows
                            .row(y1)
                            .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                                reason: "warp linear source row is outside frame data",
                            })?;
                    let src_len = src_width.saturating_mul(bpp);
                    let dst_len = dst_width.saturating_mul(bpp);
                    let src0 = row0.data().get(..src_len).ok_or_else(|| {
                        EidosError::InvalidFrameDescriptor {
                            reason: "warp linear source row is shorter than visible width",
                        }
                    })?;
                    let src1 = row1.data().get(..src_len).ok_or_else(|| {
                        EidosError::InvalidFrameDescriptor {
                            reason: "warp linear source row is shorter than visible width",
                        }
                    })?;
                    let dst = dst_row.get_mut(..dst_len).ok_or_else(|| {
                        EidosError::InvalidFrameDescriptor {
                            reason: "warp linear destination row is shorter than visible width",
                        }
                    })?;
                    let row_backend = match bpp {
                        1 | 3 | 4 => {
                            fill_linear_translation_row(src0, src1, dst, src_width, bpp, tx, wy)
                        }
                        _ => {
                            return Err(EidosError::InvalidFrameDescriptor {
                                reason: "warp linear fast path supports luma, RGB/BGR, and RGBA/BGRA rows",
                            });
                        }
                    };
                    eidos_frame::backend_tally::note(row_backend, dst_width);
                    Ok(())
                },
            )
        },
    );
    Ok(WarpRowExecution {
        rows: rows?,
        backend,
    })
}

/// Writes one bilinear row sampled at `x + tx` from source rows `row0` and
/// `row1` blended by `wy`, and returns the backend that wrote it.
///
/// Half-pixel shifts average four neighbours per byte, which runs on the
/// vector layer for every layout. Other luma fractions use the float
/// kernels where the build has them; everything else is scalar.
pub(crate) fn fill_linear_translation_row(
    row0: &[u8],
    row1: &[u8],
    dst: &mut [u8],
    src_width: usize,
    bpp: usize,
    tx: f32,
    wy: f32,
) -> CvBackendKind {
    if tx - tx.floor() == 0.5
        && wy == 0.5
        && let Some((start, end)) = half_pixel_interior_span(tx, dst.len() / bpp, src_width)
    {
        let src_start = (start as i64 + tx.floor() as i64) as usize * bpp;
        let (head, rest) = dst.split_at_mut(start * bpp);
        let (interior, tail) = rest.split_at_mut((end - start) * bpp);
        fill_linear_translation_row_scalar(row0, row1, head, src_width, bpp, tx, wy);
        let backend = fill_linear_half_row(row0, row1, interior, src_start, bpp);
        fill_linear_translation_row_scalar(row0, row1, tail, src_width, bpp, tx + end as f32, wy);
        return backend;
    }
    #[cfg(any(
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        )
    ))]
    if bpp == 1
        && let Some((start, end)) = half_pixel_interior_span(tx, dst.len(), src_width)
    {
        let base_x = tx.floor() as i32;
        let wx = tx - tx.floor();
        fill_linear_translation_luma_row_scalar(row0, row1, &mut dst[..start], src_width, tx, wy);
        #[cfg(all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ))]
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
    fill_linear_translation_row_scalar(row0, row1, dst, src_width, bpp, tx, wy);
    CvBackendKind::ScalarSpecialized
}

fn fill_linear_translation_row_scalar(
    row0: &[u8],
    row1: &[u8],
    dst: &mut [u8],
    src_width: usize,
    bpp: usize,
    tx: f32,
    wy: f32,
) {
    if bpp == 1 {
        fill_linear_translation_luma_row_scalar(row0, row1, dst, src_width, tx, wy);
    } else {
        fill_linear_translation_packed_row_scalar(row0, row1, dst, src_width, bpp, tx, wy);
    }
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
    let start = 0i64.max(-base_x);
    let end = (dst_width as i64).min(src_width as i64 - 1 - base_x);
    (end > start).then_some((start as usize, end as usize))
}

fn fill_linear_translation_packed_row_scalar(
    row0: &[u8],
    row1: &[u8],
    dst: &mut [u8],
    src_width: usize,
    bpp: usize,
    tx: f32,
    wy: f32,
) {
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

/// Writes `(a + b + c + d + 2) >> 2` for every byte of `dst`, where `a` and
/// `c` are byte `src_start + j` of `row0` and `row1` and `b` and `d` the
/// bytes one pixel (`bpp` bytes) to their right: the half-pixel bilinear
/// sample, exact against the float formula. Returns the backend that ran.
///
/// The bytes are independent, so packed layouts need no channel split.
fn fill_linear_half_row(
    row0: &[u8],
    row1: &[u8],
    dst: &mut [u8],
    src_start: usize,
    bpp: usize,
) -> CvBackendKind {
    struct Job<'a> {
        row0: &'a [u8],
        row1: &'a [u8],
        bpp: usize,
        dst: &'a mut [u8],
    }
    impl U8Kernel for Job<'_> {
        type Output = ();
        #[inline(always)]
        fn run<V: U8x>(self) {
            let Self {
                row0,
                row1,
                bpp,
                dst,
            } = self;
            let full = dst.len() / V::LANES * V::LANES;
            let (blocks, tail) = dst.split_at_mut(full);
            for (index, block) in blocks.chunks_exact_mut(V::LANES).enumerate() {
                average4::<V>(row0, row1, bpp, index * V::LANES, block);
            }
            for (index, value) in tail.chunks_exact_mut(1).enumerate() {
                average4::<Lane1>(row0, row1, bpp, full + index, value);
            }
        }
    }
    let len = dst.len();
    // `row0` and `row1` start at the first byte read; the pixel to the right
    // follows `bpp` bytes later.
    let row0 = &row0[src_start..src_start + len + bpp];
    let row1 = &row1[src_start..src_start + len + bpp];
    let (_, backend) = eidos_frame::vector::dispatch(Job {
        row0,
        row1,
        bpp,
        dst,
    });
    backend
}

/// One register of [`fill_linear_half_row`] starting at byte `at`.
#[inline(always)]
fn average4<V: U8x>(row0: &[u8], row1: &[u8], bpp: usize, at: usize, dst: &mut [u8]) {
    let round = V::I16::splat(2);
    let [a0, a1] = V::load(&row0[at..]).widen();
    let [b0, b1] = V::load(&row0[at + bpp..]).widen();
    let [c0, c1] = V::load(&row1[at..]).widen();
    let [d0, d1] = V::load(&row1[at + bpp..]).widen();
    let low = a0.wrapping_add(b0).wrapping_add(c0).wrapping_add(d0);
    let high = a1.wrapping_add(b1).wrapping_add(c1).wrapping_add(d1);
    V::narrow_sat([
        low.wrapping_add(round).shr::<2>(),
        high.wrapping_add(round).shr::<2>(),
    ])
    .store(dst);
}

/// The backend of the float luma kernels: vector when they wrote any pixel.
#[inline]
#[cfg(any(
    all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
    all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    )
))]
fn linear_vector_backend(vector_written: usize) -> CvBackendKind {
    if vector_written == 0 {
        return CvBackendKind::ScalarSpecialized;
    }
    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    {
        return eidos_frame::NEON_BACKEND;
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        return CvBackendKind::X86Sse2;
    }
    #[allow(unreachable_code)]
    CvBackendKind::ScalarSpecialized
}

pub(crate) fn copy_translated_clamp_row(
    src: &[u8],
    dst: &mut [u8],
    src_width: usize,
    dst_width: usize,
    bpp: usize,
    tx: i32,
) {
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if crate::warp::rvv::translated_clamp_row(src, dst, src_width, dst_width, bpp, tx) {
        return;
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn row(len: usize, seed: usize) -> Vec<u8> {
        (0..len)
            .map(|index| match (index + seed) % 9 {
                0 => 0,
                1 => 255,
                _ => (index * 37 + seed * 13) as u8,
            })
            .collect()
    }

    #[test]
    fn half_pixel_rows_match_the_float_formula_at_every_register_tail() {
        for bpp in [1usize, 3, 4] {
            for width in (1..=70).chain([95, 96, 97, 255, 256, 257]) {
                let row0 = row(width * bpp, width);
                let row1 = row(width * bpp, width + 5);
                for tx in [-3.5f32, -0.5, 0.5, 1.5, 7.5] {
                    let mut expected = vec![0u8; width * bpp];
                    fill_linear_translation_row_scalar(
                        &row0,
                        &row1,
                        &mut expected,
                        width,
                        bpp,
                        tx,
                        0.5,
                    );
                    let mut actual = vec![0u8; width * bpp];
                    fill_linear_translation_row(&row0, &row1, &mut actual, width, bpp, tx, 0.5);
                    assert_eq!(actual, expected, "bpp={bpp} width={width} tx={tx}");
                }
            }
        }
    }
}
