//! Scalar window kernels of the sparse Lucas-Kanade tracker: the reference
//! the NEON kernels match exactly. Every operation is integer, so sums are
//! order-independent and the vector kernels reproduce these results bit for
//! bit.
//!
//! A window is a `size` x `size` block of output pixels whose taps are read
//! from `src` at `origin + wy * stride + wx` (the bilinear taps reach one
//! pixel right and one row down), so `src` must hold `size + 1` columns and
//! rows from `origin`.
//!
//! The row loops take their taps as equal-length slices and index them, so
//! the compiler sees every access in bounds and vectorizes the loop (a zip
//! of five or six slices was built out of line and copied, 144 bytes, per
//! window row).

#![cfg_attr(
    any(
        all(feature = "neon", target_arch = "aarch64"),
        all(feature = "x86", target_arch = "x86_64")
    ),
    allow(dead_code)
)]

use super::{Bilinear, OUTSIDE, round_values, round_weights};

/// The four bilinear weights as the 16-bit values they are (at most
/// `WEIGHT_ONE`), widened for the products.
#[inline(always)]
fn weights16(w: Bilinear) -> [i32; 4] {
    [
        w.w00 as i16 as i32,
        w.w01 as i16 as i32,
        w.w10 as i16 as i32,
        w.w11 as i16 as i32,
    ]
}

/// The bilinear taps of one window row: the row's top pair and bottom pair,
/// each a left and a right slice of `size` taps.
#[inline(always)]
fn taps<T>(
    src: &[T],
    stride: usize,
    origin: usize,
    wy: usize,
    size: usize,
) -> (&[T], &[T], &[T], &[T]) {
    let top = origin + wy * stride;
    let r0 = &src[top..top + size + 1];
    let r1 = &src[top + stride..top + stride + size + 1];
    (&r0[..size], &r0[1..], &r1[..size], &r1[1..])
}

/// Bilinear pixel values of a window, in [`super::VALUE_ONE`] units.
#[inline]
pub(super) fn interp_window_pixels(
    src: &[u8],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    out: &mut [i16],
) {
    let [w00, w01, w10, w11] = weights16(w);
    for wy in 0..size {
        let (a, b, c, d) = taps(src, stride, origin, wy, size);
        let row = &mut out[wy * size..][..size];
        for x in 0..size {
            let acc = a[x] as i16 as i32 * w00
                + b[x] as i16 as i32 * w01
                + c[x] as i16 as i32 * w10
                + d[x] as i16 as i32 * w11;
            row[x] = round_values(acc) as i16;
        }
    }
}

/// Bilinear derivatives of a window, at the Scharr scale.
#[inline]
pub(super) fn interp_window_planes(
    src: &[i16],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    out: &mut [i16],
) {
    let [w00, w01, w10, w11] = weights16(w);
    for wy in 0..size {
        let (a, b, c, d) = taps(src, stride, origin, wy, size);
        let row = &mut out[wy * size..][..size];
        for x in 0..size {
            let acc = a[x] as i32 * w00 + b[x] as i32 * w01 + c[x] as i32 * w10 + d[x] as i32 * w11;
            row[x] = round_weights(acc) as i16;
        }
    }
}

/// The residual of a window: its bilinear pixel values minus the previous
/// patch's `values`, in [`super::VALUE_ONE`] units.
#[allow(dead_code)]
#[inline]
pub(super) fn difference_window(
    src: &[u8],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    values: &[i16],
    out: &mut [i16],
) {
    let [w00, w01, w10, w11] = weights16(w);
    for wy in 0..size {
        let (a, b, c, d) = taps(src, stride, origin, wy, size);
        let row = wy * size..(wy + 1) * size;
        let (o, v) = (&mut out[row.clone()], &values[row]);
        for x in 0..size {
            let acc = a[x] as i16 as i32 * w00
                + b[x] as i16 as i32 * w01
                + c[x] as i16 as i32 * w10
                + d[x] as i16 as i32 * w11;
            o[x] = (round_values(acc) - v[x] as i32) as i16;
        }
    }
}

/// Fused residual + `(diff . dx, diff . dy)` without writing a residual buffer.
#[allow(clippy::too_many_arguments)]
#[inline]
pub(super) fn difference_dot2(
    src: &[u8],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    values: &[i16],
    dx: &[i16],
    dy: &[i16],
    _scratch: &mut [i16],
) -> (i64, i64) {
    let [w00, w01, w10, w11] = weights16(w);
    let (mut sx, mut sy) = (0i64, 0i64);
    for wy in 0..size {
        let (a, b, c, d) = taps(src, stride, origin, wy, size);
        let row = wy * size..(wy + 1) * size;
        let (v, gx, gy) = (&values[row.clone()], &dx[row.clone()], &dy[row]);
        let mut x = 0;
        while x < size {
            let end = (x + DOT_BLOCK).min(size);
            let (mut bx, mut by) = (0i32, 0i32);
            for k in x..end {
                let acc = a[k] as i16 as i32 * w00
                    + b[k] as i16 as i32 * w01
                    + c[k] as i16 as i32 * w10
                    + d[k] as i16 as i32 * w11;
                let diff = (round_values(acc) - v[k] as i32) as i16 as i32;
                bx += diff * gx[k] as i32;
                by += diff * gy[k] as i32;
            }
            sx += bx as i64;
            sy += by as i64;
            x = end;
        }
    }
    (sx, sy)
}

/// Fused residual + sum of absolute values without writing a residual buffer.
#[allow(clippy::too_many_arguments)]
#[inline]
pub(super) fn difference_abs_sum(
    src: &[u8],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    values: &[i16],
    _scratch: &mut [i16],
) -> i64 {
    let [w00, w01, w10, w11] = weights16(w);
    let mut total = 0i64;
    for wy in 0..size {
        let (a, b, c, d) = taps(src, stride, origin, wy, size);
        let v = &values[wy * size..(wy + 1) * size];
        let mut row_sum = 0i32;
        for x in 0..size {
            let acc = a[x] as i16 as i32 * w00
                + b[x] as i16 as i32 * w01
                + c[x] as i16 as i32 * w10
                + d[x] as i16 as i32 * w11;
            let diff = (round_values(acc) - v[x] as i32) as i16;
            row_sum += diff.unsigned_abs() as i32;
        }
        total += row_sum as i64;
    }
    total
}

/// Products of at most this many pairs of `i16` values are summed in 32
/// bits: eight products of magnitude at most `8192 * 8192` stay below `2^31`.
const DOT_BLOCK: usize = 8;

/// The Gram sums of two windows, `(a . a, a . b, b . b)`, one pass over both.
/// Values are at most 8192 in magnitude, so blocks of [`DOT_BLOCK`] products
/// sum exactly in 32 bits.
#[inline]
pub(super) fn gram(a: &[i16], b: &[i16]) -> (i64, i64, i64) {
    let (mut xx, mut xy, mut yy) = (0i64, 0i64, 0i64);
    for (x, y) in a.chunks(DOT_BLOCK).zip(b.chunks(DOT_BLOCK)) {
        let (mut bxx, mut bxy, mut byy) = (0i32, 0i32, 0i32);
        for (&p, &q) in x.iter().zip(y) {
            let (p, q) = (p as i32, q as i32);
            bxx += p * p;
            bxy += p * q;
            byy += q * q;
        }
        xx += bxx as i64;
        xy += bxy as i64;
        yy += byy as i64;
    }
    (xx, xy, yy)
}

/// The sums `(a . x, a . y)` of one window against two others, one pass over
/// `a`, blocked as in [`gram`].
#[allow(dead_code)]
#[inline]
pub(super) fn dot2(a: &[i16], x: &[i16], y: &[i16]) -> (i64, i64) {
    let (mut sx, mut sy) = (0i64, 0i64);
    for ((ca, cx), cy) in a
        .chunks(DOT_BLOCK)
        .zip(x.chunks(DOT_BLOCK))
        .zip(y.chunks(DOT_BLOCK))
    {
        let (mut bx, mut by) = (0i32, 0i32);
        for ((&p, &u), &v) in ca.iter().zip(cx).zip(cy) {
            bx += p as i32 * u as i32;
            by += p as i32 * v as i32;
        }
        sx += bx as i64;
        sy += by as i64;
    }
    (sx, sy)
}

/// The exact sum of absolute values, in blocks of [`DOT_BLOCK`].
#[allow(dead_code)]
#[inline]
pub(super) fn abs_sum(a: &[i16]) -> i64 {
    let blocks = a.chunks_exact(DOT_BLOCK);
    let tail = blocks.remainder();
    let mut total = 0i64;
    for x in blocks {
        let mut block = 0i32;
        for &p in x {
            block += p.unsigned_abs() as i32;
        }
        total += block as i64;
    }
    total + tail.iter().map(|&x| x.unsigned_abs() as i64).sum::<i64>()
}

/// One output row of the 2x2 area reduction: `out[x]` is the mean of
/// `top[2x]`, `top[2x + 1]`, `bottom[2x]` and `bottom[2x + 1]`, rounded as
/// `(a + b + c + d + 2) / 4`.
#[inline]
pub(super) fn reduce_row(top: &[u8], bottom: &[u8], out: &mut [u8]) {
    // Blocks of eight outputs read sixteen taps each, at fixed offsets, so
    // the compiler packs the block; the sums are at most 1020, so `(s + 2) / 4`
    // is `(s + 2) >> 2`.
    let blocks = out.len() / 8;
    let (head, tail) = out.split_at_mut(blocks * 8);
    for (o, (t, b)) in head
        .chunks_exact_mut(8)
        .zip(top.chunks_exact(16).zip(bottom.chunks_exact(16)))
    {
        for (i, o) in o.iter_mut().enumerate() {
            let sum = t[2 * i] as u32 + t[2 * i + 1] as u32 + b[2 * i] as u32 + b[2 * i + 1] as u32;
            *o = ((sum + 2) >> 2) as u8;
        }
    }
    let done = blocks * 8;
    for (x, o) in tail.iter_mut().enumerate() {
        let x = done + x;
        let sum = top[2 * x] as u32
            + top[2 * x + 1] as u32
            + bottom[2 * x] as u32
            + bottom[2 * x + 1] as u32;
        *o = ((sum + 2) >> 2) as u8;
    }
}

/// The vertical pass of OpenCV's Scharr derivative over one row:
/// `smooth = 3 * (above + below) + 10 * row` and `diff = below - above`.
#[inline]
pub(super) fn scharr_vertical(
    above: &[u8],
    row: &[u8],
    below: &[u8],
    smooth: &mut [i16],
    diff: &mut [i16],
) {
    for x in 0..smooth.len() {
        let (a, r, b) = (above[x] as i16, row[x] as i16, below[x] as i16);
        smooth[x] = 3 * (a + b) + 10 * r;
        diff[x] = b - a;
    }
}

/// The horizontal pass at the interior columns `1..n - 1` of a row of `n`:
/// `dx = smooth[x + 1] - smooth[x - 1]` and
/// `dy = 3 * (diff[x - 1] + diff[x + 1]) + 10 * diff[x]`.
#[inline]
pub(super) fn scharr_horizontal(
    smooth: &[i16],
    diff: &[i16],
    out_x: &mut [i16],
    out_y: &mut [i16],
) {
    let n = smooth.len();
    for x in 1..n.saturating_sub(1) {
        out_x[x] = smooth[x + 1] - smooth[x - 1];
        out_y[x] = 3 * (diff[x - 1] + diff[x + 1]) + 10 * diff[x];
    }
}

/// One row of a border window's pixel taps, `out[i] = line[cols[i]]`.
pub(super) fn gather_row_u8(line: &[u8], cols: &[usize], out: &mut [u8]) {
    for (o, &x) in out.iter_mut().zip(cols) {
        *o = line[x];
    }
}

/// One row of a border window's derivative taps, zero where the column is
/// [`OUTSIDE`].
pub(super) fn gather_row_i16(line: &[i16], cols: &[usize], out: &mut [i16]) {
    for (o, &x) in out.iter_mut().zip(cols) {
        *o = if x == OUTSIDE { 0 } else { line[x] };
    }
}
