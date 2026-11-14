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
use crate::interp_weights::{
    LANCZOS3_COS_K, LANCZOS3_SIN_K, MAX_TAPS, SeparableKernel, lanczos3_near_tap, lanczos3_sines,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::vector::{F32x, F64Of, F64x, I32Of, I32x, Lane1, U8Kernel, U8x, dispatch};

/// Pixels per batch; a multiple of every backend's `f32` lane count.
const BATCH: usize = 64;

/// One batch of interior pixels of a row, in declaration order: the
/// per-pixel arrays first, the 4 KB of Lanczos3 sines last (Rust ordering
/// put them first, which cost the cubic rows 3-7% more aarch64 instructions).
#[repr(C)]
struct Batch {
    /// Taps per axis (4 cubic, 6 Lanczos3).
    taps: usize,
    /// The destination column of the batch's first pixel.
    first: usize,
    len: usize,
    /// Lanczos3: bit `i` marks a pixel whose fractions take the scalar
    /// weights ([`lanczos3_near_tap`]).
    scalar_weights: u64,
    /// Byte offset of each pixel's first tap in the source plane.
    offsets: [i32; BATCH],
    /// The fractions of pixel `i`'s point; the lanes compute the cubic
    /// weights from them.
    fx: [f32; BATCH],
    fy: [f32; BATCH],
    /// Lanczos3: `wx[k][i]`, `wy[k][i]`, tap `k`'s weights of pixel `i`.
    wx: [[f32; BATCH]; MAX_TAPS],
    wy: [[f32; BATCH]; MAX_TAPS],
    /// Lanczos3: `sines[axis][j][i]`, entry `j` of
    /// [`lanczos3_sines`] of pixel `i`'s fraction on `axis` (x, then y).
    sines: [[[f64; BATCH]; 4]; 2],
}

impl Batch {
    fn new(taps: usize, first: usize) -> Self {
        Self {
            offsets: [0; BATCH],
            fx: [0.0; BATCH],
            fy: [0.0; BATCH],
            sines: [[[0.0; BATCH]; 4]; 2],
            scalar_weights: 0,
            wx: [[0.0; BATCH]; MAX_TAPS],
            wy: [[0.0; BATCH]; MAX_TAPS],
            taps,
            first,
            len: 0,
        }
    }

    /// Records pixel `len`'s fractions (and its Lanczos3 sines) and counts
    /// it; the caller sets its offset.
    #[inline(always)]
    fn push_fractions(&mut self, kernel: SeparableKernel, fx: f32, fy: f32) {
        let i = self.len;
        self.fx[i] = fx;
        self.fy[i] = fy;
        if kernel == SeparableKernel::Lanczos3 {
            for (axis, fraction) in [fx, fy].into_iter().enumerate() {
                let sines = lanczos3_sines(fraction);
                if lanczos3_near_tap(sines[0]) {
                    self.scalar_weights |= 1 << i;
                }
                for (lanes, sine) in self.sines[axis].iter_mut().zip(sines) {
                    lanes[i] = sine;
                }
            }
        }
        self.len += 1;
    }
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
    let mut batch = Batch::new(taps, x_start);
    let plane = Plane {
        data,
        stride: stride as i32,
    };
    for dx in x_start..x_end {
        let point = map(dx, dy);
        let inside = point.x.is_finite() && point.y.is_finite() && {
            let x_floor = floor_i32(point.x);
            let y_floor = floor_i32(point.y);
            let x_first = x_floor.saturating_sub(kernel.lead());
            let y_first = y_floor.saturating_sub(kernel.lead());
            let inside = x_first >= 0
                && y_first >= 0
                && (x_first as usize).saturating_add(taps) <= width
                && (y_first as usize).saturating_add(taps) <= height;
            if inside {
                if batch.len == 0 {
                    batch.first = dx;
                }
                // Inside the plane, which is at most `i32::MAX` bytes.
                batch.offsets[batch.len] = (y_first as usize * stride + x_first as usize) as i32;
                // Inside, so both floors are below `2^31` and exact as `f32`.
                batch.push_fractions(kernel, point.x - x_floor as f32, point.y - y_floor as f32);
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

/// `x.floor() as i32` for finite `x` (saturating like `as i32`). aarch64
/// floors in one instruction; elsewhere (x86 before SSE4.1, RISC-V
/// without Zfa, 32-bit ARM) `floor` is a libm call, so truncation steps
/// down for negative non-integers instead.
#[inline(always)]
fn floor_i32(x: f32) -> i32 {
    #[cfg(target_arch = "aarch64")]
    {
        x.floor() as i32
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        let whole = x as i32;
        if whole as f32 > x {
            whole.saturating_sub(1)
        } else {
            whole
        }
    }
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
    let len = batch.len;
    let (_, backend) = match batch.taps {
        4 => dispatch(Flush::<4> {
            batch: &mut *batch,
            plane,
            dst,
        }),
        _ => dispatch(Flush::<6> {
            batch: &mut *batch,
            plane,
            dst,
        }),
    };
    eidos_frame::backend_tally::note(backend, len);
    batch.len = 0;
    batch.scalar_weights = 0;
}

struct Flush<'a, const TAPS: usize> {
    batch: &'a mut Batch,
    plane: Plane<'a>,
    dst: &'a mut [u8],
}

impl<const TAPS: usize> U8Kernel for Flush<'_, TAPS> {
    type Output = ();

    #[inline(always)]
    fn run<V: U8x>(self) {
        let lanes = <I32Of<V> as I32x>::LANES;
        let len = self.dst.len();
        if TAPS == 6 {
            lanczos3_lanes::<V>(self.batch, len);
        }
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

/// The Lanczos3 weights of the batch's first `len` pixels, both axes:
/// [`lanczos3_weights`](crate::interp_weights::lanczos3_weights) after its
/// sines, in `f64` lanes in its order of operations, then the marked pixels
/// again through the scalar weights.
#[inline(always)]
fn lanczos3_lanes<V: U8x>(batch: &mut Batch, len: usize) {
    let lanes = <F64Of<V> as F64x>::LANES;
    for axis in 0..2 {
        let mut i = 0;
        while i + lanes <= len {
            lanczos3_axis::<F64Of<V>>(batch, axis, i);
            i += lanes;
        }
        while i < len {
            lanczos3_axis::<F64Of<Lane1>>(batch, axis, i);
            i += 1;
        }
    }
    let mut marked = batch.scalar_weights;
    while marked != 0 {
        let i = marked.trailing_zeros() as usize;
        marked &= marked - 1;
        let wx = SeparableKernel::Lanczos3.weights(batch.fx[i]);
        let wy = SeparableKernel::Lanczos3.weights(batch.fy[i]);
        for k in 0..6 {
            batch.wx[k][i] = wx[k];
            batch.wy[k][i] = wy[k];
        }
    }
}

/// One axis of [`lanczos3_lanes`] for pixels `i..i + D::LANES`. A lane whose
/// tap sits on zero divides by zero here; the scalar pass overwrites it.
#[inline(always)]
fn lanczos3_axis<D: F64x>(batch: &mut Batch, axis: usize, i: usize) {
    use core::f64::consts::PI;
    let lanes = i..i + D::LANES;
    let [x, s1, s3, c3] = batch.sines[axis]
        .each_ref()
        .map(|values| D::load(&values[lanes.clone()]));
    // `-s1`, sign of zero included.
    let minus_s1 = s1.mul(D::splat(-1.0));
    let mut weights = [D::splat(0.0); MAX_TAPS];
    let mut sum = D::splat(0.0);
    for (k, weight) in weights.iter_mut().enumerate() {
        let t = x.add(D::splat(2.0)).sub(D::splat(k as f64));
        let sin_pi_t = if k % 2 == 0 { s1 } else { minus_s1 };
        let sin_pi_t3 = s3
            .mul(D::splat(LANCZOS3_COS_K[k]))
            .add(c3.mul(D::splat(LANCZOS3_SIN_K[k])));
        *weight = D::splat(3.0)
            .mul(sin_pi_t)
            .mul(sin_pi_t3)
            .div(D::splat(PI * PI).mul(t).mul(t));
        sum = sum.add(*weight);
    }
    let out = if axis == 0 {
        &mut batch.wx
    } else {
        &mut batch.wy
    };
    for (row, weight) in out.iter_mut().zip(weights) {
        weight.div(sum).store_f32(&mut row[lanes.clone()]);
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interp_weights::{cubic_weights, lanczos3_weights};
    use eidos_frame::vector::F32Of;

    /// Both kernels' lane weights for the batch's pixels.
    struct LaneWeights<'a> {
        batch: &'a mut Batch,
        cubic: &'a mut [[f32; BATCH]; 4],
    }

    impl U8Kernel for LaneWeights<'_> {
        type Output = ();

        fn run<V: U8x>(self) {
            let len = self.batch.len;
            lanczos3_lanes::<V>(self.batch, len);
            let lanes = <F32Of<V> as F32x>::LANES;
            let mut i = 0;
            while i + lanes <= len {
                cubic_into::<F32Of<V>>(self.batch, self.cubic, i);
                i += lanes;
            }
            while i < len {
                cubic_into::<F32Of<Lane1>>(self.batch, self.cubic, i);
                i += 1;
            }
        }
    }

    fn cubic_into<F: F32x>(batch: &Batch, out: &mut [[f32; BATCH]; 4], i: usize) {
        let lanes = i..i + F::LANES;
        let mut weights = [F::splat(0.0); MAX_TAPS];
        cubic_lanes(F::load(&batch.fx[lanes.clone()]), &mut weights);
        for (row, weight) in out.iter_mut().zip(weights) {
            weight.store(&mut row[lanes.clone()]);
        }
    }

    /// Every lane weight equals the scalar weight bit for bit: 2^16 even
    /// fractions, fractions on and next to 0 and 1 (Lanczos3's scalar
    /// hand-off), and batches of every length.
    #[test]
    fn lane_weights_match_the_scalar_weights_bit_for_bit() {
        use daedalus_accel::Backend;
        let mut pairs = Vec::new();
        for op in [
            "eidos.geometry.remap_cubic",
            "eidos.geometry.remap_lanczos3",
        ] {
            for backend in [
                Backend::Neon32,
                Backend::Neon64,
                Backend::Rvv,
                Backend::X86Avx2,
                Backend::X86Sse2,
            ] {
                pairs.push((op, backend));
            }
        }
        crate::accel::conform_all(&pairs, || {
            let near = [
                0.0f32,
                1e-30,
                1e-12,
                1e-10,
                1e-9,
                5e-9,
                1e-8,
                2e-8,
                0.999_999_9,
                0.999_999_94,
                1.0,
            ];
            let fractions = (0..1u32 << 16)
                .map(|k| k as f32 / 65536.0)
                .chain(near)
                .collect::<Vec<_>>();
            let mut start = 0;
            let mut len = 1;
            while start < fractions.len() {
                let chunk = &fractions[start..(start + len).min(fractions.len())];
                start += chunk.len();
                len = len % BATCH + 1;
                let mut batch = Batch::new(6, 0);
                for (i, &fx) in chunk.iter().enumerate() {
                    let fy = chunk[chunk.len() - 1 - i];
                    batch.push_fractions(SeparableKernel::Lanczos3, fx, fy);
                }
                let mut cubic = [[0.0; BATCH]; 4];
                dispatch(LaneWeights {
                    batch: &mut batch,
                    cubic: &mut cubic,
                });
                for (i, &fx) in chunk.iter().enumerate() {
                    let fy = chunk[chunk.len() - 1 - i];
                    let (wx, wy) = (lanczos3_weights(fx), lanczos3_weights(fy));
                    let cx = cubic_weights(fx);
                    for k in 0..6 {
                        assert_eq!(
                            batch.wx[k][i].to_bits(),
                            wx[k].to_bits(),
                            "lanczos3 x={fx} tap {k}"
                        );
                        assert_eq!(
                            batch.wy[k][i].to_bits(),
                            wy[k].to_bits(),
                            "lanczos3 y={fy} tap {k}"
                        );
                    }
                    for k in 0..4 {
                        assert_eq!(
                            cubic[k][i].to_bits(),
                            cx[k].to_bits(),
                            "cubic x={fx} tap {k}"
                        );
                    }
                }
            }
        });
    }
}
