//! Cubic and Lanczos3 sampling for warps and remaps.
//!
//! Like [`Interpolation::Linear`](crate::Interpolation::Linear), the taps
//! are weighted by the source point's exact `f32` fraction (OpenCV first
//! quantizes it to 1/32 pixel and uses 15-bit weights, so its results can
//! differ by a level or two where neighbouring taps differ strongly). Each
//! tap outside the source follows the border mode the way a bilinear tap
//! does: `Constant` and `Transparent` taps read the constant (zero for
//! `Transparent`), `Skip` fails, and the extension modes read the extended
//! pixel. The weighted sum rounds half away from zero and saturates.

use super::*;
use crate::interp_weights::{MAX_TAPS, SeparableKernel};
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// One output pixel: the first `bpp` bytes of the result.
#[inline]
pub(crate) fn sample_kernel(
    rows: eidos_core::RowSlice<'_>,
    width: usize,
    height: usize,
    bpp: usize,
    border: BorderMode,
    point: PointF,
    kernel: SeparableKernel,
) -> EidosResult<[u8; 4]> {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if let Some(sample) =
        crate::kernel_neon::sample_interior(rows, width, height, bpp, point, kernel)?
    {
        return Ok(sample);
    }
    sample_kernel_scalar(rows, width, height, bpp, border, point, kernel)
}

/// [`sample_kernel`] on the portable path: the only path for a pixel whose
/// taps leave the source, and the reference for the lane kernels.
// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
pub(crate) fn sample_kernel_scalar(
    rows: eidos_core::RowSlice<'_>,
    width: usize,
    height: usize,
    bpp: usize,
    border: BorderMode,
    point: PointF,
    kernel: SeparableKernel,
) -> EidosResult<[u8; 4]> {
    if !point.x.is_finite() || !point.y.is_finite() {
        return constant_or_invalid(border);
    }
    let taps = kernel.taps();
    let x_floor = point.x.floor();
    let y_floor = point.y.floor();
    let wx = kernel.weights(point.x - x_floor);
    let wy = kernel.weights(point.y - y_floor);
    let x_first = (x_floor as i32).saturating_sub(kernel.lead());
    let y_first = (y_floor as i32).saturating_sub(kernel.lead());
    let inside = x_first >= 0
        && y_first >= 0
        && (x_first as usize).saturating_add(taps) <= width
        && (y_first as usize).saturating_add(taps) <= height;
    let mut sums = [0.0f32; 4];
    for ky in 0..taps {
        let mut horizontal = [0.0f32; 4];
        let y = y_first.saturating_add(ky as i32);
        if inside {
            let row = rows
                .row(y as usize)
                .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                    reason: "warp source row is outside frame data",
                })?
                .data();
            let start = x_first as usize * bpp;
            let pixels = row.get(start..start + taps * bpp).ok_or_else(|| {
                EidosError::InvalidFrameDescriptor {
                    reason: "warp source pixel is outside row data",
                }
            })?;
            for (pixel, weight) in pixels.chunks_exact(bpp).zip(wx) {
                for (sum, &value) in horizontal.iter_mut().zip(pixel) {
                    *sum = f32::from(value).mul_add(weight, *sum);
                }
            }
        } else {
            for (kx, weight) in wx.iter().enumerate().take(taps) {
                let x = x_first.saturating_add(kx as i32);
                let pixel = sample_integer(rows, width, height, bpp, border, x, y)?;
                for (sum, &value) in horizontal.iter_mut().zip(&pixel[..bpp]) {
                    *sum = f32::from(value).mul_add(*weight, *sum);
                }
            }
        }
        for (sum, value) in sums.iter_mut().zip(horizontal) {
            *sum = value.mul_add(wy[ky], *sum);
        }
    }
    let mut out = [0u8; 4];
    for (out, sum) in out.iter_mut().zip(sums).take(bpp) {
        *out = sum.round().clamp(0.0, 255.0) as u8;
    }
    Ok(out)
}

/// Writes `[x_start, x_end) x [y_start, y_end)` of `dst` from `map`.
///
/// Not inlined: the caller holds the source's read bracket, whose guard is
/// dropped on every return; out of line, the per-pixel loops hold only the
/// rows' `Copy` view.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn execute_kernel_remap_rows<F>(
    src_rows: eidos_core::RowSlice<'_>,
    src_width: usize,
    src_height: usize,
    dst: &mut eidos_core::FrameLease,
    x_start: usize,
    x_end: usize,
    y_start: usize,
    y_end: usize,
    bpp: usize,
    border: BorderMode,
    map: &F,
    kernel: SeparableKernel,
) -> EidosResult<WarpRowExecution>
where
    F: Fn(usize, usize) -> PointF + Sync,
{
    debug_assert!(kernel.taps() <= MAX_TAPS);
    let rows =
        crate::helpers::for_each_work_row(dst, crate::helpers::RowWork::Kernel, |dy, dst_row| {
            if dy < y_start || dy >= y_end {
                return Ok(());
            }
            #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
            if crate::warp::rvv::kernel_row(
                src_rows,
                (src_width, src_height, bpp),
                border,
                map,
                (dy, x_start, x_end),
                kernel,
                dst_row,
            )? {
                return Ok(());
            }
            if super::kernel_lanes::kernel_row_lanes(
                src_rows,
                (src_width, src_height, bpp),
                border,
                map,
                (dy, x_start, x_end),
                kernel,
                dst_row,
            )? {
                return Ok(());
            }
            for dx in x_start..x_end {
                let point = map(dx, dy);
                let sample =
                    sample_kernel(src_rows, src_width, src_height, bpp, border, point, kernel)?;
                let dst_start = dx * bpp;
                let Some(dst_pixel) = dst_row.get_mut(dst_start..dst_start + bpp) else {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "warp destination pixel is outside row data",
                    });
                };
                dst_pixel.copy_from_slice(&sample[..bpp]);
            }
            Ok(())
        })?;
    Ok(WarpRowExecution::scalar(rows))
}
