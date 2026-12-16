//! Cubic and Lanczos3 warps and remaps on the vector layer, one output pixel
//! per `f32` lane, for one-channel, RGB and RGBA frames.
//!
//! A row is cut into batches of consecutive pixels whose taps all lie
//! inside the source. Per pixel, the point, its tap origin, its fraction
//! and (Lanczos3) its libm sines are computed exactly as
//! [`sample_kernel_scalar`] computes them; the weights then run in lanes
//! (cubic in `f32`, Lanczos3 in `f64`, unfused, in the scalar order), and
//! so do the tap sums: a lane takes a one-channel cubic pixel's four taps
//! from one [`I32x::gather_le32`] word, a one-channel Lanczos3 pixel's row
//! of taps from one [`I32x::gather_pairs`] window, and an RGB or RGBA
//! pixel's taps two per window, and adds each channel's taps with
//! [`F32x::mul_add`] in the scalar order (each horizontal sum from zero,
//! then the rows' sums into the total), so every backend writes the scalar
//! bytes. A pixel with a tap outside the source runs [`sample_kernel`] and
//! ends the batch.

use super::*;
use crate::interp_weights::{
    LANCZOS3_COS_K, LANCZOS3_SIN_K, MAX_TAPS, NATIVE_LANES, SeparableKernel, lanczos3_near_tap,
    lanczos3_sines,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::vector::{F32x, F64Of, F64x, I32Of, I32x, Lane1, U8Kernel, U8x, dispatch};

/// Pixels per batch; a multiple of every backend's `f32` lane count.
const BATCH: usize = 64;

/// Largest source dimension whose integer endpoints are exact as `f32`
/// (`width - taps + lead + 1 <= 2^24`).
const MAX_FLOAT_DIM: usize = (1 << 24) - 2;

/// Compact batch for cubic rows (768 B): holds only per-pixel offsets and
/// fractions, without Lanczos3's weight or 4 KB sine tables.
struct CubicBatch {
    /// Byte offset of each pixel's first tap in the source plane.
    offsets: [i32; BATCH],
    /// The fractions of pixel `i`'s point; the lanes compute the cubic
    /// weights from them.
    fx: [f32; BATCH],
    fy: [f32; BATCH],
}

impl CubicBatch {
    #[inline(always)]
    fn new() -> Self {
        Self {
            offsets: [0; BATCH],
            fx: [0.0; BATCH],
            fy: [0.0; BATCH],
        }
    }
}

/// One batch of interior pixels of a Lanczos3 row, in declaration order:
/// the per-pixel arrays first, the 4 KB of sines last.
#[repr(C)]
struct LanczosBatch {
    /// Bit `i` marks a pixel whose fractions take the scalar weights
    /// ([`lanczos3_near_tap`]).
    scalar_weights: u64,
    /// Byte offset of each pixel's first tap in the source plane.
    offsets: [i32; BATCH],
    /// The fractions of pixel `i`'s point.
    fx: [f32; BATCH],
    fy: [f32; BATCH],
    /// `wx[k][i]`, `wy[k][i]`, tap `k`'s weights of pixel `i`.
    wx: [[f32; BATCH]; MAX_TAPS],
    wy: [[f32; BATCH]; MAX_TAPS],
    /// `sines[axis][j][i]`, entry `j` of [`lanczos3_sines`] of pixel `i`'s
    /// fraction on `axis` (x, then y).
    sines: [[[f64; BATCH]; 4]; 2],
}

impl LanczosBatch {
    fn new() -> Self {
        Self {
            scalar_weights: 0,
            offsets: [0; BATCH],
            fx: [0.0; BATCH],
            fy: [0.0; BATCH],
            wx: [[0.0; BATCH]; MAX_TAPS],
            wy: [[0.0; BATCH]; MAX_TAPS],
            sines: [[[0.0; BATCH]; 4]; 2],
        }
    }

    /// Records pixel `i`'s fractions and Lanczos3 sines.
    #[inline(always)]
    fn push_fractions(&mut self, i: usize, fx: f32, fy: f32) {
        self.fx[i] = fx;
        self.fy[i] = fy;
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
}

/// Per-kernel batch storage and flush hook, statically monomorphized so
/// cubic rows allocate only the 768 B [`CubicBatch`] with no Lanczos3 branch.
trait KernelBatch {
    const KERNEL: SeparableKernel;
    const LEAD: i32;
    const TAPS: usize;

    fn new() -> Self;
    fn push(&mut self, index: usize, offset: i32, fx: f32, fy: f32);
    fn flush<const BPP: usize, const FULL: bool>(
        &mut self,
        len: usize,
        plane: Plane<'_>,
        dst: &mut [u8],
    ) -> eidos_core::CvBackendKind;
}

impl KernelBatch for CubicBatch {
    const KERNEL: SeparableKernel = SeparableKernel::Cubic;
    const LEAD: i32 = 1;
    const TAPS: usize = 4;

    #[inline(always)]
    fn new() -> Self {
        CubicBatch::new()
    }
    #[inline(always)]
    fn push(&mut self, index: usize, offset: i32, fx: f32, fy: f32) {
        self.offsets[index] = offset;
        self.fx[index] = fx;
        self.fy[index] = fy;
    }
    #[inline(never)]
    fn flush<const BPP: usize, const FULL: bool>(
        &mut self,
        len: usize,
        plane: Plane<'_>,
        dst: &mut [u8],
    ) -> eidos_core::CvBackendKind {
        dispatch(FlushCubic::<BPP, FULL> {
            batch: self,
            len,
            plane,
            dst,
        })
        .1
    }
}

impl KernelBatch for LanczosBatch {
    const KERNEL: SeparableKernel = SeparableKernel::Lanczos3;
    const LEAD: i32 = 2;
    const TAPS: usize = MAX_TAPS;

    #[inline(always)]
    fn new() -> Self {
        LanczosBatch::new()
    }
    #[inline(always)]
    fn push(&mut self, index: usize, offset: i32, fx: f32, fy: f32) {
        self.offsets[index] = offset;
        self.push_fractions(index, fx, fy);
    }
    #[inline(never)]
    fn flush<const BPP: usize, const FULL: bool>(
        &mut self,
        len: usize,
        plane: Plane<'_>,
        dst: &mut [u8],
    ) -> eidos_core::CvBackendKind {
        let backend = dispatch(FlushLanczos::<BPP> {
            batch: self,
            len,
            plane,
            dst,
        })
        .1;
        self.scalar_weights = 0;
        backend
    }
}

/// Writes one destination row's `[x_start, x_end)` of a cubic or Lanczos3
/// warp of one, three or four channels, `Ok(false)` when this route does not take the
/// row (the caller's scalar loop does).
#[allow(clippy::too_many_arguments)]
pub(crate) fn kernel_row_lanes<F>(
    rows: eidos_core::RowSlice<'_>,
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
    let taps = kernel.taps();
    // The warps take one-channel, RGB and RGBA frames, never two bytes.
    if !matches!(bpp, 1 | 3 | 4)
        || (bpp > 1 && kernel == SeparableKernel::Lanczos3 && !NATIVE_LANES)
        || width < taps
        || height < taps
        || width > MAX_FLOAT_DIM
        || height > MAX_FLOAT_DIM
        || x_end.checked_mul(bpp).is_none_or(|end| dst_row.len() < end)
    {
        return Ok(false);
    }
    let row_bytes = width * bpp;
    let data = rows.as_bytes();
    let stride = rows.stride();
    // Offsets are `i32` lanes; the 8-byte windows need at least eight bytes.
    if rows.len() < height
        || rows.row_bytes() < row_bytes
        || data.len() < 8
        || data.len() > i32::MAX as usize
        || (height - 1)
            .checked_mul(stride)
            .and_then(|start| start.checked_add(row_bytes))
            .is_none_or(|end| end > data.len())
    {
        return Ok(false);
    }
    let plane = Plane {
        data,
        stride: stride as i32,
    };
    macro_rules! run {
        ($batch:ty, $bpp:literal) => {
            row_lanes_bpp::<F, $batch, $bpp>(
                rows,
                plane,
                (width, height),
                border,
                map,
                (dy, x_start, x_end),
                dst_row,
            )
        };
    }
    match (kernel, bpp) {
        (SeparableKernel::Cubic, 1) => run!(CubicBatch, 1),
        (SeparableKernel::Cubic, 3) => run!(CubicBatch, 3),
        (SeparableKernel::Cubic, _) => run!(CubicBatch, 4),
        (SeparableKernel::Lanczos3, 1) => run!(LanczosBatch, 1),
        (SeparableKernel::Lanczos3, 3) => run!(LanczosBatch, 3),
        (SeparableKernel::Lanczos3, _) => run!(LanczosBatch, 4),
    }
}

/// Monomorphized row driver for `B` (`CubicBatch` or `LanczosBatch`) and
/// `BPP` in `{1, 3, 4}`. Keeps `first` and `len` in registers (never passed
/// by `&mut`) and flushes out of line so the pixel and SIMD loops do not
/// spill each other's invariants. Out of line itself for the same reason: the
/// six of them inlined into one caller share its registers, and each reloads
/// its bounds at every pixel.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn row_lanes_bpp<F, B: KernelBatch, const BPP: usize>(
    rows: eidos_core::RowSlice<'_>,
    plane: Plane<'_>,
    (width, height): (usize, usize),
    border: BorderMode,
    map: &F,
    (dy, x_start, x_end): (usize, usize, usize),
    dst_row: &mut [u8],
) -> EidosResult<bool>
where
    F: Fn(usize, usize) -> PointF + Sync,
{
    // Interior tap origin satisfies `0 <= floor - LEAD` and
    // `(floor - LEAD) + TAPS <= dim`, i.e. `LEAD <= floor <= dim - TAPS + LEAD`,
    // which for finite `f32` with `dim <= MAX_FLOAT_DIM` is exact as
    // `LEAD as f32 <= coord < (dim - TAPS + LEAD + 1) as f32` (and rejects NaN/inf).
    let min_coord = B::LEAD as f32;
    let margin = B::TAPS - B::LEAD as usize - 1;
    let max_x = (width - margin) as f32;
    let max_y = (height - margin) as f32;
    let stride = plane.stride;
    let tap_bias = B::LEAD * (stride + BPP as i32);
    let mut batch = B::new();
    let mut first = x_start;
    let mut len = 0usize;
    let mut noted = 0usize;
    let mut last_backend = None;
    for dx in x_start..x_end {
        let point = map(dx, dy);
        if point.x >= min_coord && point.x < max_x && point.y >= min_coord && point.y < max_y {
            let (x_floor, fx) = positive_floor_with_frac(point.x);
            let (y_floor, fy) = positive_floor_with_frac(point.y);
            // Inside the plane, which is at most `i32::MAX` bytes.
            let offset = y_floor * stride + x_floor * (BPP as i32) - tap_bias;
            batch.push(len, offset, fx, fy);
            len += 1;
            if len == BATCH {
                last_backend = Some(batch.flush::<BPP, true>(
                    BATCH,
                    plane,
                    &mut dst_row[first * BPP..(first + BATCH) * BPP],
                ));
                noted += BATCH;
                first = dx + 1;
                len = 0;
            }
        } else {
            if len > 0 {
                last_backend = Some(batch.flush::<BPP, false>(
                    len,
                    plane,
                    &mut dst_row[first * BPP..(first + len) * BPP],
                ));
                noted += len;
                len = 0;
            }
            let sample = sample_kernel(rows, width, height, BPP, border, point, B::KERNEL)?;
            dst_row[dx * BPP..dx * BPP + BPP].copy_from_slice(&sample[..BPP]);
            first = dx + 1;
        }
    }
    if len > 0 {
        last_backend = Some(batch.flush::<BPP, false>(
            len,
            plane,
            &mut dst_row[first * BPP..(first + len) * BPP],
        ));
        noted += len;
    }
    if let Some(backend) = last_backend {
        eidos_frame::backend_tally::note(backend, noted);
    }
    Ok(true)
}

/// `(x.floor() as i32, x - x.floor())` for `0.0 <= x < 2^24`.
///
/// On aarch64 `floor` is one instruction (`frintm`), so `fcvtzs` and `fsub`
/// run in parallel without converting back with `scvtf`. Elsewhere truncation
/// avoids an out-of-line `floorf` call, and positive `x` needs no sign fixup.
#[inline(always)]
fn positive_floor_with_frac(x: f32) -> (i32, f32) {
    #[cfg(target_arch = "aarch64")]
    {
        let fl = x.floor();
        (fl as i32, x - fl)
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        let whole = x as i32;
        (whole, x - whole as f32)
    }
}

#[derive(Clone, Copy)]
struct Plane<'a> {
    data: &'a [u8],
    stride: i32,
}

struct FlushCubic<'a, const BPP: usize, const FULL: bool> {
    batch: &'a CubicBatch,
    len: usize,
    plane: Plane<'a>,
    dst: &'a mut [u8],
}

impl<const BPP: usize, const FULL: bool> U8Kernel for FlushCubic<'_, BPP, FULL> {
    type Output = ();

    #[inline(always)]
    fn run<V: U8x>(self) {
        let lanes = <I32Of<V> as I32x>::LANES;
        let len = if FULL { BATCH } else { self.len };
        let mut i = 0;
        while i + lanes <= len {
            sum_and_store_cubic::<I32Of<V>, BPP>(
                self.batch,
                self.plane,
                i,
                &mut self.dst[i * BPP..(i + lanes) * BPP],
            );
            i += lanes;
        }
        if !FULL {
            while i < len {
                sum_and_store_cubic::<I32Of<Lane1>, BPP>(
                    self.batch,
                    self.plane,
                    i,
                    &mut self.dst[i * BPP..(i + 1) * BPP],
                );
                i += 1;
            }
        }
    }
}

struct FlushLanczos<'a, const BPP: usize> {
    batch: &'a mut LanczosBatch,
    len: usize,
    plane: Plane<'a>,
    dst: &'a mut [u8],
}

impl<const BPP: usize> U8Kernel for FlushLanczos<'_, BPP> {
    type Output = ();

    #[inline(always)]
    fn run<V: U8x>(self) {
        let lanes = <I32Of<V> as I32x>::LANES;
        let len = self.len;
        lanczos3_lanes::<V>(self.batch, len);
        let mut i = 0;
        while i + lanes <= len {
            sum_and_store_lanczos::<I32Of<V>, BPP>(
                self.batch,
                self.plane,
                i,
                &mut self.dst[i * BPP..(i + lanes) * BPP],
            );
            i += lanes;
        }
        while i < len {
            sum_and_store_lanczos::<I32Of<Lane1>, BPP>(
                self.batch,
                self.plane,
                i,
                &mut self.dst[i * BPP..(i + 1) * BPP],
            );
            i += 1;
        }
    }
}

/// Channel `c` (`c < 4`) of a little-endian word of pixel bytes.
#[inline(always)]
fn byte_of<W: I32x>(word: W, c: usize) -> W {
    match c {
        0 => word,
        1 => word.shr::<8>(),
        2 => word.shr::<16>(),
        _ => word.shr::<24>(),
    }
    .and(W::splat(0xff))
}

/// Evaluates and stores the packed (RGB/RGBA) separable tap sums for pixels
/// `i..i + W::LANES`.
#[inline(always)]
fn sum_and_store_packed<W: I32x, const TAPS: usize, const BPP: usize>(
    mut offsets: W,
    plane: Plane<'_>,
    wx: &[W::F32; TAPS],
    wy: &[W::F32; TAPS],
    dst: &mut [u8],
) {
    let row_step = W::splat(plane.stride);
    let zero = W::F32::splat(0.0);
    let mut sums = [zero; 4];
    for &row_weight in wy {
        let mut horizontal = [zero; 4];
        for pair in 0..TAPS / 2 {
            let window = offsets.wrapping_add(W::splat((2 * pair * BPP) as i32));
            let words = match BPP {
                3 => W::gather_pairs::<3>(plane.data, window),
                _ => W::gather_pairs::<4>(plane.data, window),
            };
            for (half, word) in words.into_iter().enumerate() {
                let kx = 2 * pair + half;
                for (c, h) in horizontal.iter_mut().enumerate().take(BPP) {
                    let tap = byte_of(word, c).to_f32();
                    *h = tap.mul_add(wx[kx], *h);
                }
            }
        }
        for (sum, value) in sums.iter_mut().zip(horizontal).take(BPP) {
            *sum = value.mul_add(row_weight, *sum);
        }
        offsets = offsets.wrapping_add(row_step);
    }
    let mut rounded = [W::splat(0); 4];
    for c in 0..BPP {
        rounded[c] = sums[c]
            .round_half_away()
            .max(W::splat(0))
            .min(W::splat(255));
    }
    store_pixels::<W, BPP>(rounded, dst);
}

/// Evaluates and stores the cubic tap sums for pixels `i..i + W::LANES`.
#[inline(always)]
fn sum_and_store_cubic<W: I32x, const BPP: usize>(
    batch: &CubicBatch,
    plane: Plane<'_>,
    i: usize,
    dst: &mut [u8],
) {
    let lanes = i..i + W::LANES;
    let mut offsets = W::load(&batch.offsets[lanes.clone()]);
    let zero = W::F32::splat(0.0);
    let mut wx = [zero; 4];
    let mut wy = [zero; 4];
    cubic_lanes(W::F32::load(&batch.fx[lanes.clone()]), &mut wx);
    cubic_lanes(W::F32::load(&batch.fy[lanes.clone()]), &mut wy);
    if BPP == 1 {
        let row_step = W::splat(plane.stride);
        let mut sum = zero;
        for &row_weight in &wy {
            // One 4-byte word holds all four horizontal taps of a 1-channel pixel.
            let word = W::gather_le32(plane.data, offsets);
            let mut horizontal = zero;
            for (kx, &weight) in wx.iter().enumerate() {
                let tap = byte_of(word, kx).to_f32();
                horizontal = tap.mul_add(weight, horizontal);
            }
            sum = horizontal.mul_add(row_weight, sum);
            offsets = offsets.wrapping_add(row_step);
        }
        sum.round_half_away().store_u8_clamped(dst);
    } else {
        sum_and_store_packed::<W, 4, BPP>(offsets, plane, &wx, &wy, dst);
    }
}

/// Evaluates and stores the Lanczos3 tap sums for pixels `i..i + W::LANES`.
#[inline(always)]
fn sum_and_store_lanczos<W: I32x, const BPP: usize>(
    batch: &LanczosBatch,
    plane: Plane<'_>,
    i: usize,
    dst: &mut [u8],
) {
    let lanes = i..i + W::LANES;
    let mut offsets = W::load(&batch.offsets[lanes.clone()]);
    let zero = W::F32::splat(0.0);
    let mut wx = [zero; MAX_TAPS];
    let mut wy = [zero; MAX_TAPS];
    for k in 0..MAX_TAPS {
        wx[k] = W::F32::load(&batch.wx[k][lanes.clone()]);
        wy[k] = W::F32::load(&batch.wy[k][lanes.clone()]);
    }
    if BPP == 1 {
        let row_step = W::splat(plane.stride);
        let mut sum = zero;
        for &row_weight in &wy {
            // Bytes 0-3 of each window in `low`, bytes 4-5 in `high`.
            let [low, high] = W::gather_pairs::<4>(plane.data, offsets);
            let mut horizontal = zero;
            for (kx, &weight) in wx.iter().enumerate() {
                let word = if kx < 4 { low } else { high };
                let tap = byte_of(word, kx % 4).to_f32();
                horizontal = tap.mul_add(weight, horizontal);
            }
            sum = horizontal.mul_add(row_weight, sum);
            offsets = offsets.wrapping_add(row_step);
        }
        sum.round_half_away().store_u8_clamped(dst);
    } else {
        sum_and_store_packed::<W, MAX_TAPS, BPP>(offsets, plane, &wx, &wy, dst);
    }
}

/// The Lanczos3 weights of the batch's first `len` pixels, both axes:
/// [`lanczos3_weights`](crate::interp_weights::lanczos3_weights) after its
/// sines, in `f64` lanes in its order of operations, then the marked pixels
/// again through the scalar weights.
#[inline(always)]
fn lanczos3_lanes<V: U8x>(batch: &mut LanczosBatch, len: usize) {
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
fn lanczos3_axis<D: F64x>(batch: &mut LanczosBatch, axis: usize, i: usize) {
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
fn cubic_lanes<F: F32x>(x: F, out: &mut [F; 4]) {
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

/// Writes `W::LANES` pixels of `BPP` channels, interleaved.
#[inline(always)]
fn store_pixels<W: I32x, const BPP: usize>(channels: [W; 4], dst: &mut [u8]) {
    let mut lanes = [[0i32; 8]; 4];
    for (values, lanes) in channels.into_iter().zip(&mut lanes).take(BPP) {
        values.store(&mut lanes[..W::LANES]);
    }
    for (pixel, out) in dst.chunks_exact_mut(BPP).enumerate().take(W::LANES) {
        for (c, out) in out.iter_mut().enumerate() {
            *out = lanes[c][pixel] as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interp_weights::{cubic_weights, lanczos3_weights};
    use eidos_frame::vector::F32Of;

    /// Both kernels' lane weights for the batch's pixels.
    struct LaneWeights<'a> {
        batch: &'a mut LanczosBatch,
        len: usize,
        cubic: &'a mut [[f32; BATCH]; 4],
    }

    impl U8Kernel for LaneWeights<'_> {
        type Output = ();

        fn run<V: U8x>(self) {
            let len = self.len;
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

    fn cubic_into<F: F32x>(batch: &LanczosBatch, out: &mut [[f32; BATCH]; 4], i: usize) {
        let lanes = i..i + F::LANES;
        let mut weights = [F::splat(0.0); 4];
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
                let mut batch = LanczosBatch::new();
                for (i, &fx) in chunk.iter().enumerate() {
                    let fy = chunk[chunk.len() - 1 - i];
                    batch.push_fractions(i, fx, fy);
                }
                let mut cubic = [[0.0; BATCH]; 4];
                dispatch(LaneWeights {
                    batch: &mut batch,
                    len: chunk.len(),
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
