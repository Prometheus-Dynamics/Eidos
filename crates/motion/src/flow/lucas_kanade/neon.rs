#![allow(unsafe_code)]
//! NEON window kernels of the sparse Lucas-Kanade tracker. The arithmetic is
//! the scalar kernels' (`scalar.rs`) lane for lane: 14-bit weights in 16-bit
//! lanes, widening multiply-accumulates, and rounding narrowing shifts, so
//! the results are bit-identical. A window row is covered by eight-lane
//! chunks; the last chunk of a row overlaps the one before (interpolations
//! store the same values twice), and sums run over the flat buffers with
//! their own tail.

use core::arch::aarch64::{
    int16x4_t, int16x8_t, int32x4_t, uint32x4_t, vabsq_s16, vaddl_u8, vaddq_s16, vaddq_u16,
    vaddq_u32, vaddvq_s64, vaddvq_u32, vcombine_s16, vcombine_u8, vdup_n_s16, vdupq_n_s16,
    vdupq_n_s32, vdupq_n_s64, vdupq_n_u16, vdupq_n_u32, vget_high_s16, vget_high_u8, vget_low_s16,
    vget_low_u8, vld1_u8, vld1q_s16, vld1q_u8, vld1q_u8_x4, vld2q_u8, vmlal_s16, vmovl_u8,
    vmull_s16, vmulq_s16, vpadalq_s32, vpaddlq_u16, vqtbl4q_u8, vreinterpretq_s16_u8,
    vreinterpretq_s16_u16, vreinterpretq_u16_s16, vrshrn_n_s32, vshrn_n_u16, vst1q_s16, vst1q_u8,
    vsubq_s16,
};

use super::{Bilinear, OUTSIDE, VALUE_SHIFT, WEIGHT_BITS, scalar};

/// Lanes of one vector of 16-bit values.
pub(super) const LANES: usize = 8;

/// Chunks whose products a 32-bit lane may sum before it is flushed to 64
/// bits: 32 products of at most `8160 * 8160` stay below `2^31`.
pub(super) const DOT_FLUSH_CHUNKS: usize = 32;

// The rounding shifts below are spelled as constants: the intrinsics take
// them as const generics.
const _: () = assert!(VALUE_SHIFT == 9 && WEIGHT_BITS == 14);

/// The four tap weights, one per 16-bit lane (each fits: at most 2^14).
#[derive(Clone, Copy)]
pub(super) struct Taps {
    pub(super) w00: int16x4_t,
    pub(super) w01: int16x4_t,
    pub(super) w10: int16x4_t,
    pub(super) w11: int16x4_t,
}

impl Taps {
    #[target_feature(enable = "neon")]
    #[inline]
    pub(super) fn new(w: Bilinear) -> Self {
        Self {
            w00: vdup_n_s16(w.w00 as i16),
            w01: vdup_n_s16(w.w01 as i16),
            w10: vdup_n_s16(w.w10 as i16),
            w11: vdup_n_s16(w.w11 as i16),
        }
    }
}

/// The weighted sums of four tap vectors, as two halves of four 32-bit
/// lanes.
#[target_feature(enable = "neon")]
#[inline]
fn weighted(
    a: int16x8_t,
    b: int16x8_t,
    c: int16x8_t,
    d: int16x8_t,
    t: &Taps,
) -> (int32x4_t, int32x4_t) {
    let lo = vmlal_s16(
        vmlal_s16(
            vmlal_s16(vmull_s16(vget_low_s16(a), t.w00), vget_low_s16(b), t.w01),
            vget_low_s16(c),
            t.w10,
        ),
        vget_low_s16(d),
        t.w11,
    );
    let hi = vmlal_s16(
        vmlal_s16(
            vmlal_s16(vmull_s16(vget_high_s16(a), t.w00), vget_high_s16(b), t.w01),
            vget_high_s16(c),
            t.w10,
        ),
        vget_high_s16(d),
        t.w11,
    );
    (lo, hi)
}

/// Eight bilinear pixel values from the taps at `p0` and `p1` (and one
/// byte on), in [`super::VALUE_ONE`] units. Reads nine bytes from each.
///
/// # Safety
///
/// `p0` and `p1` must each be readable for nine bytes.
#[target_feature(enable = "neon")]
#[inline]
unsafe fn pixel_lanes(p0: *const u8, p1: *const u8, t: &Taps) -> int16x8_t {
    // SAFETY: the caller guarantees nine readable bytes from `p0` and `p1`.
    let (a, b, c, d) = unsafe {
        (
            vreinterpretq_s16_u16(vmovl_u8(vld1_u8(p0))),
            vreinterpretq_s16_u16(vmovl_u8(vld1_u8(p0.add(1)))),
            vreinterpretq_s16_u16(vmovl_u8(vld1_u8(p1))),
            vreinterpretq_s16_u16(vmovl_u8(vld1_u8(p1.add(1)))),
        )
    };
    let (lo, hi) = weighted(a, b, c, d, t);
    vcombine_s16(vrshrn_n_s32::<9>(lo), vrshrn_n_s32::<9>(hi))
}

/// Eight bilinear derivatives from the taps at `p0` and `p1` (and one
/// element on), at the Scharr scale. Reads nine elements from each.
///
/// # Safety
///
/// `p0` and `p1` must each be readable for nine elements.
#[target_feature(enable = "neon")]
#[inline]
unsafe fn plane_lanes(p0: *const i16, p1: *const i16, t: &Taps) -> int16x8_t {
    // SAFETY: the caller guarantees nine readable elements from `p0` and `p1`.
    let (a, b, c, d) = unsafe {
        (
            vld1q_s16(p0),
            vld1q_s16(p0.add(1)),
            vld1q_s16(p1),
            vld1q_s16(p1.add(1)),
        )
    };
    let (lo, hi) = weighted(a, b, c, d, t);
    vcombine_s16(vrshrn_n_s32::<14>(lo), vrshrn_n_s32::<14>(hi))
}

/// The starts of the eight-lane chunks covering a row of `size >= LANES`:
/// the last chunk ends at `size`, overlapping its predecessor when `size` is
/// not a multiple of [`LANES`].
pub(super) fn chunk_starts(size: usize) -> impl Iterator<Item = usize> {
    let last = size - LANES;
    let tail = (!last.is_multiple_of(LANES)).then_some(last);
    (0..=last).step_by(LANES).chain(tail)
}

/// Checks that a window's taps lie inside `src`: rows `stride` apart from
/// `origin`, `size + 1` taps each.
#[inline]
pub(super) fn check_window(src_len: usize, stride: usize, origin: usize, size: usize) {
    assert!(
        origin + size * stride + size < src_len,
        "window taps lie inside the source"
    );
}

/// The bilinear pixel values of a window, in [`super::VALUE_ONE`] units.
pub(super) fn interp_window_pixels(
    src: &[u8],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    out: &mut [i16],
) {
    if eidos_frame::arm_core::in_order() {
        return super::inorder::interp_window_pixels(src, stride, origin, size, w, out);
    }
    interp_window_pixels_default(src, stride, origin, size, w, out)
}

/// The default NEON kernel of [`interp_window_pixels`], without the in-order choice (tests and
/// the in-order variants' comparisons call it directly).
fn interp_window_pixels_default(
    src: &[u8],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    out: &mut [i16],
) {
    if size < LANES {
        return scalar::interp_window_pixels(src, stride, origin, size, w, out);
    }
    check_window(src.len(), stride, origin, size);
    assert!(out.len() >= size * size, "one value per window pixel");
    // SAFETY: NEON is part of the AArch64 baseline; `check_window` covers
    // every chunk's reads and `out` holds the `size * size` values.
    unsafe { interp_window_pixels_neon(src, stride, origin, size, w, out) }
}

#[target_feature(enable = "neon")]
unsafe fn interp_window_pixels_neon(
    src: &[u8],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    out: &mut [i16],
) {
    let taps = Taps::new(w);
    for wy in 0..size {
        let top = origin + wy * stride;
        let row = &mut out[wy * size..][..size];
        for x in chunk_starts(size) {
            // SAFETY: the chunk reads nine taps from each of two rows that
            // `check_window` keeps inside `src`, and writes `LANES` values.
            unsafe {
                let value = pixel_lanes(
                    src.as_ptr().add(top + x),
                    src.as_ptr().add(top + stride + x),
                    &taps,
                );
                vst1q_s16(row.as_mut_ptr().add(x), value);
            }
        }
    }
}

/// The bilinear derivatives of a window, at the Scharr scale.
pub(super) fn interp_window_planes(
    src: &[i16],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    out: &mut [i16],
) {
    if eidos_frame::arm_core::in_order() {
        return super::inorder::interp_window_planes(src, stride, origin, size, w, out);
    }
    interp_window_planes_default(src, stride, origin, size, w, out)
}

/// The default NEON kernel of [`interp_window_planes`], without the in-order choice (tests and
/// the in-order variants' comparisons call it directly).
fn interp_window_planes_default(
    src: &[i16],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    out: &mut [i16],
) {
    if size < LANES {
        return scalar::interp_window_planes(src, stride, origin, size, w, out);
    }
    check_window(src.len(), stride, origin, size);
    assert!(out.len() >= size * size, "one derivative per window pixel");
    // SAFETY: as for `interp_window_pixels`.
    unsafe { interp_window_planes_neon(src, stride, origin, size, w, out) }
}

#[target_feature(enable = "neon")]
unsafe fn interp_window_planes_neon(
    src: &[i16],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    out: &mut [i16],
) {
    let taps = Taps::new(w);
    for wy in 0..size {
        let top = origin + wy * stride;
        let row = &mut out[wy * size..][..size];
        for x in chunk_starts(size) {
            // SAFETY: as for `interp_window_pixels_neon`.
            unsafe {
                let value = plane_lanes(
                    src.as_ptr().add(top + x),
                    src.as_ptr().add(top + stride + x),
                    &taps,
                );
                vst1q_s16(row.as_mut_ptr().add(x), value);
            }
        }
    }
}

/// The residual of a window: its bilinear pixel values minus the previous
/// patch's `values`, in [`super::VALUE_ONE`] units.
pub(super) fn difference_window(
    src: &[u8],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    values: &[i16],
    out: &mut [i16],
) {
    if eidos_frame::arm_core::in_order() {
        return super::inorder::difference_window(src, stride, origin, size, w, values, out);
    }
    difference_window_default(src, stride, origin, size, w, values, out)
}

/// The default NEON kernel of [`difference_window`], without the in-order choice (tests and
/// the in-order variants' comparisons call it directly).
fn difference_window_default(
    src: &[u8],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    values: &[i16],
    out: &mut [i16],
) {
    if size < LANES {
        return scalar::difference_window(src, stride, origin, size, w, values, out);
    }
    check_window(src.len(), stride, origin, size);
    assert!(values.len() >= size * size && out.len() >= size * size);
    // SAFETY: as for `interp_window_pixels`; `values` and `out` hold the
    // `size * size` window pixels.
    unsafe { difference_window_neon(src, stride, origin, size, w, values, out) }
}

#[target_feature(enable = "neon")]
unsafe fn difference_window_neon(
    src: &[u8],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    values: &[i16],
    out: &mut [i16],
) {
    let taps = Taps::new(w);
    for wy in 0..size {
        let top = origin + wy * stride;
        for x in chunk_starts(size) {
            let index = wy * size + x;
            // SAFETY: as for `interp_window_pixels_neon`; `index + LANES`
            // stays inside the `size * size` window.
            unsafe {
                let value = pixel_lanes(
                    src.as_ptr().add(top + x),
                    src.as_ptr().add(top + stride + x),
                    &taps,
                );
                let patch = vld1q_s16(values.as_ptr().add(index));
                vst1q_s16(out.as_mut_ptr().add(index), vsubq_s16(value, patch));
            }
        }
    }
}

/// The Gram sums of two windows (see [`scalar::gram`]), one pass.
pub(super) fn gram(a: &[i16], b: &[i16]) -> (i64, i64, i64) {
    if eidos_frame::arm_core::in_order() {
        return super::inorder::gram(a, b);
    }
    gram_default(a, b)
}

/// The default NEON kernel of [`gram`], without the in-order choice (tests and
/// the in-order variants' comparisons call it directly).
fn gram_default(a: &[i16], b: &[i16]) -> (i64, i64, i64) {
    let n = a.len().min(b.len());
    let full = n - n % LANES;
    // SAFETY: NEON is part of the AArch64 baseline; `full` elements of both
    // slices are in bounds.
    let (mut xx, mut xy, mut yy) = unsafe { gram_neon(&a[..full], &b[..full]) };
    for i in full..n {
        xx += a[i] as i64 * a[i] as i64;
        xy += a[i] as i64 * b[i] as i64;
        yy += b[i] as i64 * b[i] as i64;
    }
    (xx, xy, yy)
}

/// [`gram`] over whole chunks; products accumulate in 32-bit lanes, flushed to
/// 64 bits every [`DOT_FLUSH_CHUNKS`] chunks, so the sums are exact.
#[target_feature(enable = "neon")]
unsafe fn gram_neon(a: &[i16], b: &[i16]) -> (i64, i64, i64) {
    let chunks = a.len() / LANES;
    let (mut txx, mut txy, mut tyy) = (vdupq_n_s64(0), vdupq_n_s64(0), vdupq_n_s64(0));
    let mut i = 0;
    let mut done = 0;
    while done < chunks {
        let block = (chunks - done).min(DOT_FLUSH_CHUNKS);
        let (mut xx_lo, mut xx_hi) = (vdupq_n_s32(0), vdupq_n_s32(0));
        let (mut xy_lo, mut xy_hi) = (vdupq_n_s32(0), vdupq_n_s32(0));
        let (mut yy_lo, mut yy_hi) = (vdupq_n_s32(0), vdupq_n_s32(0));
        for _ in 0..block {
            // SAFETY: `i + LANES <= a.len() == b.len()`.
            let (x, y) = unsafe { (vld1q_s16(a.as_ptr().add(i)), vld1q_s16(b.as_ptr().add(i))) };
            let (xl, xh) = (vget_low_s16(x), vget_high_s16(x));
            let (yl, yh) = (vget_low_s16(y), vget_high_s16(y));
            xx_lo = vmlal_s16(xx_lo, xl, xl);
            xx_hi = vmlal_s16(xx_hi, xh, xh);
            xy_lo = vmlal_s16(xy_lo, xl, yl);
            xy_hi = vmlal_s16(xy_hi, xh, yh);
            yy_lo = vmlal_s16(yy_lo, yl, yl);
            yy_hi = vmlal_s16(yy_hi, yh, yh);
            i += LANES;
        }
        txx = vpadalq_s32(vpadalq_s32(txx, xx_lo), xx_hi);
        txy = vpadalq_s32(vpadalq_s32(txy, xy_lo), xy_hi);
        tyy = vpadalq_s32(vpadalq_s32(tyy, yy_lo), yy_hi);
        done += block;
    }
    (vaddvq_s64(txx), vaddvq_s64(txy), vaddvq_s64(tyy))
}

/// The sums `(a . x, a . y)` of one window against two others (see
/// [`scalar::dot2`]), one pass over `a`.
pub(super) fn dot2(a: &[i16], x: &[i16], y: &[i16]) -> (i64, i64) {
    if eidos_frame::arm_core::in_order() {
        return super::inorder::dot2(a, x, y);
    }
    dot2_default(a, x, y)
}

/// The default NEON kernel of [`dot2`], without the in-order choice (tests and
/// the in-order variants' comparisons call it directly).
fn dot2_default(a: &[i16], x: &[i16], y: &[i16]) -> (i64, i64) {
    let n = a.len().min(x.len()).min(y.len());
    let full = n - n % LANES;
    // SAFETY: NEON is part of the AArch64 baseline; `full` elements of each
    // slice are in bounds.
    let (mut sx, mut sy) = unsafe { dot2_neon(&a[..full], &x[..full], &y[..full]) };
    for k in full..n {
        sx += a[k] as i64 * x[k] as i64;
        sy += a[k] as i64 * y[k] as i64;
    }
    (sx, sy)
}

/// [`dot2`] over whole chunks, flushed as [`gram_neon`] flushes.
#[target_feature(enable = "neon")]
unsafe fn dot2_neon(a: &[i16], x: &[i16], y: &[i16]) -> (i64, i64) {
    let chunks = a.len() / LANES;
    let (mut tx, mut ty) = (vdupq_n_s64(0), vdupq_n_s64(0));
    let mut i = 0;
    let mut done = 0;
    while done < chunks {
        let block = (chunks - done).min(DOT_FLUSH_CHUNKS);
        let (mut x_lo, mut x_hi) = (vdupq_n_s32(0), vdupq_n_s32(0));
        let (mut y_lo, mut y_hi) = (vdupq_n_s32(0), vdupq_n_s32(0));
        for _ in 0..block {
            // SAFETY: `i + LANES <= a.len() == x.len() == y.len()`.
            let (va, vx, vy) = unsafe {
                (
                    vld1q_s16(a.as_ptr().add(i)),
                    vld1q_s16(x.as_ptr().add(i)),
                    vld1q_s16(y.as_ptr().add(i)),
                )
            };
            let (al, ah) = (vget_low_s16(va), vget_high_s16(va));
            x_lo = vmlal_s16(x_lo, al, vget_low_s16(vx));
            x_hi = vmlal_s16(x_hi, ah, vget_high_s16(vx));
            y_lo = vmlal_s16(y_lo, al, vget_low_s16(vy));
            y_hi = vmlal_s16(y_hi, ah, vget_high_s16(vy));
            i += LANES;
        }
        tx = vpadalq_s32(vpadalq_s32(tx, x_lo), x_hi);
        ty = vpadalq_s32(vpadalq_s32(ty, y_lo), y_hi);
        done += block;
    }
    (vaddvq_s64(tx), vaddvq_s64(ty))
}

/// The exact sum of absolute values.
pub(super) fn abs_sum(a: &[i16]) -> i64 {
    if eidos_frame::arm_core::in_order() {
        return super::inorder::abs_sum(a);
    }
    abs_sum_default(a)
}

/// The default NEON kernel of [`abs_sum`], without the in-order choice (tests and
/// the in-order variants' comparisons call it directly).
fn abs_sum_default(a: &[i16]) -> i64 {
    let full = a.len() - a.len() % LANES;
    // SAFETY: NEON is part of the AArch64 baseline.
    let head = unsafe { abs_sum_neon(&a[..full]) };
    head as i64 + scalar::abs_sum(&a[full..])
}

/// Absolute values (at most 2^13) paired into 32-bit lanes and summed; a
/// window's sum stays far below 2^32.
#[target_feature(enable = "neon")]
unsafe fn abs_sum_neon(a: &[i16]) -> u64 {
    let mut acc: uint32x4_t = vdupq_n_u32(0);
    let mut i = 0;
    while i < a.len() {
        // SAFETY: `i + LANES <= a.len()`.
        let x = unsafe { vld1q_s16(a.as_ptr().add(i)) };
        acc = vaddq_u32(acc, vpaddlq_u16(vreinterpretq_u16_s16(vabsq_s16(x))));
        i += LANES;
    }
    vaddvq_u32(acc) as u64
}

/// One output row of the 2x2 area reduction, 16 outputs a step.
pub(super) fn reduce_row(top: &[u8], bottom: &[u8], out: &mut [u8]) {
    let width = out.len();
    if width < 16 {
        return scalar::reduce_row(top, bottom, out);
    }
    assert!(top.len() >= 2 * width && bottom.len() >= 2 * width);
    // SAFETY: as for `interp_window_pixels`: 2x + 32 <= 2 * width for every step.
    unsafe { reduce_row_neon(top, bottom, out) }
}

#[target_feature(enable = "neon")]
unsafe fn reduce_row_neon(top: &[u8], bottom: &[u8], out: &mut [u8]) {
    let width = out.len();
    let mut start = 0;
    loop {
        let x = start.min(width - 16);
        // SAFETY: the 32 bytes at `2x` lie inside the `2 * width` rows.
        unsafe {
            // Deinterleaved: `.0` holds the even columns, `.1` the odd.
            let t = vld2q_u8(top.as_ptr().add(2 * x));
            let b = vld2q_u8(bottom.as_ptr().add(2 * x));
            let two = vdupq_n_u16(2);
            let lo = vaddq_u16(
                vaddl_u8(vget_low_u8(t.0), vget_low_u8(t.1)),
                vaddl_u8(vget_low_u8(b.0), vget_low_u8(b.1)),
            );
            let hi = vaddq_u16(
                vaddl_u8(vget_high_u8(t.0), vget_high_u8(t.1)),
                vaddl_u8(vget_high_u8(b.0), vget_high_u8(b.1)),
            );
            // (sum + 2) / 4 is at most 255, so the narrowing shift is exact.
            let mean = vcombine_u8(
                vshrn_n_u16::<2>(vaddq_u16(lo, two)),
                vshrn_n_u16::<2>(vaddq_u16(hi, two)),
            );
            vst1q_u8(out.as_mut_ptr().add(x), mean);
        }
        if x + 16 >= width {
            break;
        }
        start += 16;
    }
}

/// The vertical pass of the Scharr derivative over one row.
pub(super) fn scharr_vertical(
    above: &[u8],
    row: &[u8],
    below: &[u8],
    smooth: &mut [i16],
    diff: &mut [i16],
) {
    let width = smooth.len();
    if width < LANES {
        return scalar::scharr_vertical(above, row, below, smooth, diff);
    }
    assert!(above.len() >= width && row.len() >= width && below.len() >= width);
    assert!(diff.len() >= width);
    // SAFETY: as for `interp_window_pixels`, with eight-wide chunks inside `width`.
    unsafe { scharr_vertical_neon(above, row, below, smooth, diff) }
}

#[target_feature(enable = "neon")]
unsafe fn scharr_vertical_neon(
    above: &[u8],
    row: &[u8],
    below: &[u8],
    smooth: &mut [i16],
    diff: &mut [i16],
) {
    let width = smooth.len();
    let (three, ten) = (vdupq_n_s16(3), vdupq_n_s16(10));
    for x in chunk_starts(width) {
        // SAFETY: `x + LANES <= width`, inside every row and the outputs.
        unsafe {
            let load = |p: *const u8| vreinterpretq_s16_u16(vmovl_u8(vld1_u8(p)));
            let a = load(above.as_ptr().add(x));
            let r = load(row.as_ptr().add(x));
            let b = load(below.as_ptr().add(x));
            let sum = vaddq_s16(vmulq_s16(vaddq_s16(a, b), three), vmulq_s16(r, ten));
            vst1q_s16(smooth.as_mut_ptr().add(x), sum);
            vst1q_s16(diff.as_mut_ptr().add(x), vsubq_s16(b, a));
        }
    }
}

/// The horizontal pass of the Scharr derivative at the interior columns of a
/// row, eight a step (the last step overlaps the one before).
pub(super) fn scharr_horizontal(
    smooth: &[i16],
    diff: &[i16],
    out_x: &mut [i16],
    out_y: &mut [i16],
) {
    let width = smooth.len();
    if width < LANES + 2 {
        return scalar::scharr_horizontal(smooth, diff, out_x, out_y);
    }
    assert!(diff.len() >= width && out_x.len() >= width && out_y.len() >= width);
    // SAFETY: as for `interp_window_pixels`; the steps cover columns `1..width - 1`.
    unsafe { scharr_horizontal_neon(smooth, diff, out_x, out_y) }
}

#[target_feature(enable = "neon")]
unsafe fn scharr_horizontal_neon(
    smooth: &[i16],
    diff: &[i16],
    out_x: &mut [i16],
    out_y: &mut [i16],
) {
    let width = smooth.len();
    let (three, ten) = (vdupq_n_s16(3), vdupq_n_s16(10));
    // The last step starts at `width - 9`, so its eight columns end at
    // `width - 1`, the interior's end.
    let last = width - 9;
    let mut x = 1;
    loop {
        let at = x.min(last);
        // SAFETY: `at - 1 >= 0` and `at + 9 <= width`, inside both rows.
        unsafe {
            let sm = vld1q_s16(smooth.as_ptr().add(at - 1));
            let sp = vld1q_s16(smooth.as_ptr().add(at + 1));
            let dm = vld1q_s16(diff.as_ptr().add(at - 1));
            let dc = vld1q_s16(diff.as_ptr().add(at));
            let dp = vld1q_s16(diff.as_ptr().add(at + 1));
            vst1q_s16(out_x.as_mut_ptr().add(at), vsubq_s16(sp, sm));
            let dy = vaddq_s16(vmulq_s16(vaddq_s16(dm, dp), three), vmulq_s16(dc, ten));
            vst1q_s16(out_y.as_mut_ptr().add(at), dy);
        }
        if at >= last {
            break;
        }
        x = at + LANES;
    }
}

/// One row of a border window's pixel taps, `out[i] = line[cols[i]]`. A
/// 64-byte table lookup (`vqtbl4q_u8`) covers the taps when they fall in
/// one such span; otherwise the scalar gather runs.
pub(super) fn gather_row_u8(line: &[u8], cols: &[usize], out: &mut [u8]) {
    let Some((lo, hi)) = span(cols, usize::MAX) else {
        return scalar::gather_row_u8(line, cols, out);
    };
    if hi - lo >= 64 || lo + 64 > line.len() {
        return scalar::gather_row_u8(line, cols, out);
    }
    // SAFETY: `lo + 64 <= line.len()`, so the four-register table is in bounds.
    unsafe { gather_row_u8_neon(&line[lo..], lo, cols, out) }
}

/// The table form of [`gather_row_u8`]: sixteen taps per lookup.
///
/// # Safety
/// `table` must hold at least 64 bytes.
#[target_feature(enable = "neon")]
unsafe fn gather_row_u8_neon(table: &[u8], lo: usize, cols: &[usize], out: &mut [u8]) {
    // SAFETY: the caller checked that `table` holds the 64 bytes read below.
    unsafe {
        let t = vld1q_u8_x4(table.as_ptr());
        let whole = cols.len() / 16 * 16;
        let mut idx = [0u8; 16];
        for (dst, src) in out[..whole]
            .chunks_exact_mut(16)
            .zip(cols[..whole].chunks_exact(16))
        {
            for (i, &c) in idx.iter_mut().zip(src) {
                *i = (c - lo) as u8;
            }
            vst1q_u8(dst.as_mut_ptr(), vqtbl4q_u8(t, vld1q_u8(idx.as_ptr())));
        }
        for (o, &c) in out[whole..].iter_mut().zip(&cols[whole..]) {
            *o = table[c - lo];
        }
    }
}

/// One row of a border window's derivative taps, zero where the column is
/// [`OUTSIDE`]. The taps are 16-bit: a table lookup over bytes (two per tap)
/// covers them when they fall in one 32-element span.
pub(super) fn gather_row_i16(line: &[i16], cols: &[usize], out: &mut [i16]) {
    let Some((lo, hi)) = span(cols, OUTSIDE) else {
        return scalar::gather_row_i16(line, cols, out);
    };
    if hi - lo >= 32 || lo + 32 > line.len() {
        return scalar::gather_row_i16(line, cols, out);
    }
    // SAFETY: `lo + 32 <= line.len()`, so 64 bytes from `lo` are readable.
    unsafe { gather_row_i16_neon(&line[lo..], lo, cols, out) }
}

/// The table form of [`gather_row_i16`]: eight taps per lookup. Each tap
/// selects its two bytes; an [`OUTSIDE`] tap selects indices the lookup
/// returns as zero.
///
/// # Safety
/// `table` must hold at least 32 elements (64 bytes).
#[target_feature(enable = "neon")]
unsafe fn gather_row_i16_neon(table: &[i16], lo: usize, cols: &[usize], out: &mut [i16]) {
    // SAFETY: the caller checked that `table` holds the 64 bytes read below.
    unsafe {
        let t = vld1q_u8_x4(table.as_ptr() as *const u8);
        let whole = cols.len() / 8 * 8;
        let mut idx = [0u8; 16];
        for (dst, src) in out[..whole]
            .chunks_exact_mut(8)
            .zip(cols[..whole].chunks_exact(8))
        {
            for (k, &c) in src.iter().enumerate() {
                let (a, b) = if c == OUTSIDE {
                    (0x80, 0x80)
                } else {
                    let byte = 2 * (c - lo) as u8;
                    (byte, byte + 1)
                };
                idx[2 * k] = a;
                idx[2 * k + 1] = b;
            }
            let v = vqtbl4q_u8(t, vld1q_u8(idx.as_ptr()));
            vst1q_s16(dst.as_mut_ptr(), vreinterpretq_s16_u8(v));
        }
        for (o, &c) in out[whole..].iter_mut().zip(&cols[whole..]) {
            *o = if c == OUTSIDE { 0 } else { table[c - lo] };
        }
    }
}

/// The smallest and largest tap column other than `skip`, or `None` when
/// every tap is `skip`.
fn span(cols: &[usize], skip: usize) -> Option<(usize, usize)> {
    let mut range: Option<(usize, usize)> = None;
    for &c in cols {
        if c == skip {
            continue;
        }
        range = Some(match range {
            None => (c, c),
            Some((lo, hi)) => (lo.min(c), hi.max(c)),
        });
    }
    range
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A small deterministic generator for the test inputs.
    struct Lcg(u32);

    impl Lcg {
        fn next(&mut self) -> u32 {
            self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            self.0 >> 8
        }

        fn pixel(&mut self) -> u8 {
            // Extremes in the mix: flat 0 and 255 runs as well as noise.
            match self.next() % 8 {
                0 => 0,
                1 => 255,
                _ => (self.next() % 256) as u8,
            }
        }

        fn derivative(&mut self) -> i16 {
            // Scharr derivatives reach 8160 in magnitude.
            let v = (self.next() % 16321) as i32 - 8160;
            v as i16
        }

        fn fraction(&mut self) -> f32 {
            (self.next() % 1000) as f32 / 1000.0
        }
    }

    #[test]
    fn window_kernels_match_scalar_exactly() {
        crate::accel::conform(
            "eidos.motion.sparse_lucas_kanade",
            daedalus_accel::Backend::Neon64,
            || {
                let mut rng = Lcg(7);
                for size in (1..=30).chain([41, 64]) {
                    for _ in 0..40 {
                        let w = Bilinear::new(rng.fraction(), rng.fraction());
                        // A window inside a source with a row of slack on each side.
                        let stride = size + 1 + (rng.next() % 5) as usize;
                        let origin = (rng.next() % 4) as usize;
                        let len = origin + size * stride + size + 1 + stride;
                        let pixels: Vec<u8> = (0..len).map(|_| rng.pixel()).collect();
                        let derivs_x: Vec<i16> = (0..len).map(|_| rng.derivative()).collect();
                        let derivs_y: Vec<i16> = (0..len).map(|_| rng.derivative()).collect();
                        let values: Vec<i16> =
                            (0..size * size).map(|_| rng.pixel() as i16 * 32).collect();

                        let (mut want, mut got) =
                            (vec![0i16; size * size], vec![0i16; size * size]);
                        scalar::interp_window_pixels(&pixels, stride, origin, size, w, &mut want);
                        interp_window_pixels_default(&pixels, stride, origin, size, w, &mut got);
                        assert_eq!(got, want, "interp_window_pixels size {size}");

                        scalar::interp_window_planes(&derivs_x, stride, origin, size, w, &mut want);
                        interp_window_planes_default(&derivs_x, stride, origin, size, w, &mut got);
                        assert_eq!(got, want, "interp_window_planes size {size}");

                        scalar::difference_window(
                            &pixels, stride, origin, size, w, &values, &mut want,
                        );
                        difference_window_default(
                            &pixels, stride, origin, size, w, &values, &mut got,
                        );
                        assert_eq!(got, want, "difference_window size {size}");

                        let (x, y) = (&derivs_x[..size * size], &derivs_y[..size * size]);
                        assert_eq!(gram_default(x, y), scalar::gram(x, y), "gram size {size}");
                        assert_eq!(
                            dot2_default(&values, x, y),
                            scalar::dot2(&values, x, y),
                            "dot2 size {size}"
                        );
                        assert_eq!(
                            abs_sum_default(&want),
                            scalar::abs_sum(&want),
                            "abs_sum size {size}"
                        );
                    }
                }
            },
        );
    }

    #[test]
    fn gram_stays_exact_at_the_flush_bound() {
        crate::accel::conform(
            "eidos.motion.sparse_lucas_kanade",
            daedalus_accel::Backend::Neon64,
            || {
                // Every product at the extreme 8160 * 8160, over several flush blocks.
                for len in [8, 255, 256, 257, 441, 1000] {
                    let a = vec![8160i16; len];
                    let b = vec![-8160i16; len];
                    assert_eq!(gram_default(&a, &b), scalar::gram(&a, &b), "len {len}");
                    assert_eq!(
                        dot2_default(&a, &b, &b),
                        scalar::dot2(&a, &b, &b),
                        "len {len}"
                    );
                }
            },
        );
    }

    #[test]
    fn build_kernels_match_scalar_exactly() {
        let mut rng = Lcg(11);
        for width in (1..=40).chain([63, 64, 65, 1280]) {
            let row =
                |rng: &mut Lcg, n: usize| -> Vec<u8> { (0..n).map(|_| rng.pixel()).collect() };
            let (above, mid, below) = (
                row(&mut rng, width),
                row(&mut rng, width),
                row(&mut rng, width),
            );
            let (mut smooth_want, mut diff_want) = (vec![0i16; width], vec![0i16; width]);
            let (mut smooth_got, mut diff_got) = (vec![0i16; width], vec![0i16; width]);
            scalar::scharr_vertical(&above, &mid, &below, &mut smooth_want, &mut diff_want);
            scharr_vertical(&above, &mid, &below, &mut smooth_got, &mut diff_got);
            assert_eq!(smooth_got, smooth_want, "smooth width {width}");
            assert_eq!(diff_got, diff_want, "diff width {width}");

            let (mut x_want, mut y_want) = (vec![0i16; width], vec![0i16; width]);
            let (mut x_got, mut y_got) = (vec![0i16; width], vec![0i16; width]);
            scalar::scharr_horizontal(&smooth_want, &diff_want, &mut x_want, &mut y_want);
            scharr_horizontal(&smooth_want, &diff_want, &mut x_got, &mut y_got);
            assert_eq!(x_got, x_want, "dx width {width}");
            assert_eq!(y_got, y_want, "dy width {width}");

            // A reduction reads two rows of 2 * width pixels.
            let top = row(&mut rng, 2 * width);
            let bottom = row(&mut rng, 2 * width);
            let (mut want, mut got) = (vec![0u8; width], vec![0u8; width]);
            scalar::reduce_row(&top, &bottom, &mut want);
            reduce_row(&top, &bottom, &mut got);
            assert_eq!(got, want, "reduce width {width}");
        }
    }

    #[test]
    fn border_gathers_match_scalar_exactly() {
        crate::accel::conform(
            "eidos.motion.lucas_kanade_driver",
            daedalus_accel::Backend::Neon64,
            || {
                let mut rng = Lcg(23);
                for len in [1usize, 2, 7, 16, 33, 64, 80, 200] {
                    let pixels: Vec<u8> = (0..len).map(|_| rng.pixel()).collect();
                    let derivs: Vec<i16> = (0..len).map(|_| rng.derivative()).collect();
                    for n in (0..=40).chain([65, 130]) {
                        // Spans both inside and beyond the 64-byte table.
                        let cols: Vec<usize> =
                            (0..n).map(|_| (rng.next() as usize) % len).collect();
                        let (mut want, mut got) = (vec![1u8; n], vec![2u8; n]);
                        scalar::gather_row_u8(&pixels, &cols, &mut want);
                        gather_row_u8(&pixels, &cols, &mut got);
                        assert_eq!(got, want, "gather_row_u8 len {len} n {n}");

                        let cols: Vec<usize> = (0..n)
                            .map(|_| match rng.next() % 4 {
                                0 => OUTSIDE,
                                _ => (rng.next() as usize) % len,
                            })
                            .collect();
                        let (mut want, mut got) = (vec![1i16; n], vec![2i16; n]);
                        scalar::gather_row_i16(&derivs, &cols, &mut want);
                        gather_row_i16(&derivs, &cols, &mut got);
                        assert_eq!(got, want, "gather_row_i16 len {len} n {n}");
                    }
                }
            },
        );
    }
}
