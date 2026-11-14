//! Cubic and Lanczos3 warps and remaps on the vector layer, one output pixel
//! per `f32` lane.
//!
//! A row is cut into batches of consecutive pixels whose taps all lie
//! inside the source. Per pixel, the point, its tap origin and its
//! fraction (cubic) or weights (Lanczos3, from `f64` sines) are computed
//! exactly as [`sample_kernel_scalar`] computes them; the cubic weights
//! then run in lanes (unfused `f32` operations in the scalar order), and so do
//! the tap sums: a lane takes its taps from [`I32x::gather_pairs`]
//! windows of the source plane and adds them with [`F32x::mul_add`] in the
//! scalar order (each horizontal sum from zero, then the rows' sums into the
//! total), so every backend writes the scalar bytes. A pixel with a tap
//! outside the source runs [`sample_kernel`] and ends the batch.

use super::*;
use crate::interp_weights::{MAX_TAPS, SeparableKernel};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::vector::{F32x, I32Of, I32x, Lane1, U8Kernel, U8x, dispatch};

/// Pixels per batch; a multiple of every backend's `f32` lane count.
const BATCH: usize = 64;

/// One batch of interior pixels of a row.
struct Batch {
    /// Byte offset of each pixel's first tap in the source plane.
    offsets: [i32; BATCH],
    /// Cubic: the fractions of pixel `i`'s point, whose weights the lanes
    /// compute.
    fx: [f32; BATCH],
    fy: [f32; BATCH],
    /// Lanczos3: `wx[k][i]`, `wy[k][i]`, tap `k`'s weights of pixel `i`.
    wx: [[f32; BATCH]; MAX_TAPS],
    wy: [[f32; BATCH]; MAX_TAPS],
    /// Taps per axis (4 cubic, 6 Lanczos3).
    taps: usize,
    /// The destination column of the batch's first pixel.
    first: usize,
    len: usize,
}

/// Writes one destination row's `[x_start, x_end)` of a single-channel
/// cubic or Lanczos3 warp, `Ok(false)` when this route does not take the
/// row (the caller's scalar loop does).
#[allow(clippy::too_many_arguments)]
pub(crate) fn kernel_row_lanes<F>(
    rows: eidos_core::VisibleRows<'_>,
    (width, height, bpp): (usize, usize, usize),
    border: BorderMode,
    map: &F,
    (dy, x_start, x_end): (usize, usize, usize),
    kernel: SeparableKernel,
    dst_row: &mut [u8],
) -> EidosResult<bool>
where
    F: Fn(usize, usize) -> PointF + Sync,
{
    if bpp != 1 || width == 0 || height == 0 || dst_row.len() < x_end {
        return Ok(false);
    }
    let data = rows.as_bytes();
    let stride = rows.stride();
    // Offsets are `i32` lanes; the windows need eight readable bytes.
    if rows.len() < height
        || rows.row_bytes() < width
        || data.len() < 8
        || data.len() > i32::MAX as usize
        || (height - 1)
            .checked_mul(stride)
            .and_then(|start| start.checked_add(width))
            .is_none_or(|end| end > data.len())
    {
        return Ok(false);
    }
    let taps = kernel.taps();
    let mut batch = Batch {
        offsets: [0; BATCH],
        fx: [0.0; BATCH],
        fy: [0.0; BATCH],
        wx: [[0.0; BATCH]; MAX_TAPS],
        wy: [[0.0; BATCH]; MAX_TAPS],
        taps,
        first: x_start,
        len: 0,
    };
    let plane = Plane {
        data,
        stride: stride as i32,
    };
    for dx in x_start..x_end {
        let point = map(dx, dy);
        let inside = point.x.is_finite() && point.y.is_finite() && {
            let x_floor = point.x.floor();
            let y_floor = point.y.floor();
            let x_first = (x_floor as i32).saturating_sub(kernel.lead());
            let y_first = (y_floor as i32).saturating_sub(kernel.lead());
            let inside = x_first >= 0
                && y_first >= 0
                && (x_first as usize).saturating_add(taps) <= width
                && (y_first as usize).saturating_add(taps) <= height;
            if inside {
                if batch.len == 0 {
                    batch.first = dx;
                }
                let i = batch.len;
                if kernel == SeparableKernel::Cubic {
                    batch.fx[i] = point.x - x_floor;
                    batch.fy[i] = point.y - y_floor;
                } else {
                    let wx = kernel.weights(point.x - x_floor);
                    let wy = kernel.weights(point.y - y_floor);
                    for k in 0..taps {
                        batch.wx[k][i] = wx[k];
                        batch.wy[k][i] = wy[k];
                    }
                }
                // Inside the plane, which is at most `i32::MAX` bytes.
                batch.offsets[i] = (y_first as usize * stride + x_first as usize) as i32;
                batch.len += 1;
                if batch.len == BATCH {
                    flush(&mut batch, plane, dst_row);
                }
            }
            inside
        };
        if !inside {
            flush(&mut batch, plane, dst_row);
            let sample = sample_kernel(rows, width, height, bpp, border, point, kernel)?;
            dst_row[dx] = sample[0];
        }
    }
    flush(&mut batch, plane, dst_row);
    Ok(true)
}

#[derive(Clone, Copy)]
struct Plane<'a> {
    data: &'a [u8],
    stride: i32,
}

/// Writes the batch's pixels and empties it.
fn flush(batch: &mut Batch, plane: Plane<'_>, dst_row: &mut [u8]) {
    if batch.len == 0 {
        return;
    }
    let dst = &mut dst_row[batch.first..batch.first + batch.len];
    let (_, backend) = match batch.taps {
        4 => dispatch(Flush::<4> {
            batch: &*batch,
            plane,
            dst,
        }),
        _ => dispatch(Flush::<6> {
            batch: &*batch,
            plane,
            dst,
        }),
    };
    eidos_frame::backend_tally::note(backend, batch.len);
    batch.len = 0;
}

struct Flush<'a, const TAPS: usize> {
    batch: &'a Batch,
    plane: Plane<'a>,
    dst: &'a mut [u8],
}

impl<const TAPS: usize> U8Kernel for Flush<'_, TAPS> {
    type Output = ();

    #[inline(always)]
    fn run<V: U8x>(self) {
        let lanes = <I32Of<V> as I32x>::LANES;
        let len = self.dst.len();
        let mut i = 0;
        while i + lanes <= len {
            let out = sum_lanes::<I32Of<V>, TAPS>(self.batch, self.plane, i);
            store_bytes::<I32Of<V>>(out, &mut self.dst[i..i + lanes]);
            i += lanes;
        }
        while i < len {
            let out = sum_lanes::<I32Of<Lane1>, TAPS>(self.batch, self.plane, i);
            store_bytes(out, &mut self.dst[i..i + 1]);
            i += 1;
        }
    }
}

/// The rounded, saturated tap sums of the batch's pixels `i..i + W::LANES`.
#[inline(always)]
fn sum_lanes<W: I32x, const TAPS: usize>(batch: &Batch, plane: Plane<'_>, i: usize) -> W {
    let lanes = i..i + W::LANES;
    let mut offsets = W::load(&batch.offsets[lanes.clone()]);
    let row_step = W::splat(plane.stride);
    let byte = W::splat(0xff);
    let zero = W::F32::splat(0.0);
    let mut wx = [zero; MAX_TAPS];
    let mut wy = [zero; MAX_TAPS];
    if TAPS == 4 {
        cubic_lanes(W::F32::load(&batch.fx[lanes.clone()]), &mut wx);
        cubic_lanes(W::F32::load(&batch.fy[lanes.clone()]), &mut wy);
    } else {
        for k in 0..TAPS {
            wx[k] = W::F32::load(&batch.wx[k][lanes.clone()]);
            wy[k] = W::F32::load(&batch.wy[k][lanes.clone()]);
        }
    }
    let mut sums = zero;
    for ky in 0..TAPS {
        // Bytes 0-3 of each window in `low`, bytes 4-7 in `high`.
        let [low, high] = W::gather_pairs::<4>(plane.data, offsets);
        let mut horizontal = zero;
        for kx in 0..TAPS {
            let word = if kx < 4 { low } else { high };
            let tap = match kx % 4 {
                0 => word,
                1 => word.shr::<8>(),
                2 => word.shr::<16>(),
                _ => word.shr::<24>(),
            }
            .and(byte)
            .to_f32();
            horizontal = tap.mul_add(wx[kx], horizontal);
        }
        sums = horizontal.mul_add(wy[ky], sums);
        offsets = offsets.wrapping_add(row_step);
    }
    sums.round_half_away().max(W::splat(0)).min(W::splat(255))
}

/// [`cubic_weights`](crate::interp_weights::cubic_weights) per lane, in
/// its order of unfused `f32` operations.
#[inline(always)]
fn cubic_lanes<F: F32x>(x: F, out: &mut [F; MAX_TAPS]) {
    const A: f32 = -0.75;
    let one = F::splat(1.0);
    let a = F::splat(A);
    let x1 = x.add(one);
    let w0 = a
        .mul(x1)
        .sub(F::splat(5.0 * A))
        .mul(x1)
        .add(F::splat(8.0 * A))
        .mul(x1)
        .sub(F::splat(4.0 * A));
    let w1 = F::splat(A + 2.0)
        .mul(x)
        .sub(F::splat(A + 3.0))
        .mul(x)
        .mul(x)
        .add(one);
    let rx = one.sub(x);
    let w2 = F::splat(A + 2.0)
        .mul(rx)
        .sub(F::splat(A + 3.0))
        .mul(rx)
        .mul(rx)
        .add(one);
    out[0] = w0;
    out[1] = w1;
    out[2] = w2;
    out[3] = one.sub(w0).sub(w1).sub(w2);
}

#[inline(always)]
fn store_bytes<W: I32x>(values: W, dst: &mut [u8]) {
    let mut lanes = [0i32; 8];
    values.store(&mut lanes[..W::LANES]);
    for (out, value) in dst.iter_mut().zip(lanes) {
        *out = value as u8;
    }
}
