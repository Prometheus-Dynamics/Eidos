//! Scalar window kernels of the sparse Lucas-Kanade tracker: the reference
//! the NEON kernels match exactly. Every operation is integer, so sums are
//! order-independent and the vector kernels reproduce these results bit for
//! bit.

#![cfg_attr(all(feature = "neon", target_arch = "aarch64"), allow(dead_code))]

use super::{Bilinear, round_values};

/// One window row of bilinear pixel values: `out[x]` interpolates the taps
/// `r0[x]`, `r0[x + 1]`, `r1[x]`, `r1[x + 1]`, in [`super::VALUE_ONE`] units.
#[inline]
pub(super) fn interp_pixels(r0: &[u8], r1: &[u8], w: Bilinear, out: &mut [i16]) {
    for (x, o) in out.iter_mut().enumerate() {
        let acc = r0[x] as i32 * w.w00
            + r0[x + 1] as i32 * w.w01
            + r1[x] as i32 * w.w10
            + r1[x + 1] as i32 * w.w11;
        *o = round_values(acc) as i16;
    }
}

/// One window row of bilinear derivatives, at the Scharr scale.
#[inline]
pub(super) fn interp_planes(r0: &[i16], r1: &[i16], w: Bilinear, out: &mut [i16]) {
    for (x, o) in out.iter_mut().enumerate() {
        let acc = r0[x] as i32 * w.w00
            + r0[x + 1] as i32 * w.w01
            + r1[x] as i32 * w.w10
            + r1[x + 1] as i32 * w.w11;
        *o = super::round_weights(acc) as i16;
    }
}

/// One window row of the residual: the bilinear pixel values minus the
/// previous patch's values, in [`super::VALUE_ONE`] units.
#[inline]
pub(super) fn difference_row(r0: &[u8], r1: &[u8], w: Bilinear, values: &[i16], out: &mut [i16]) {
    for (x, (o, &v)) in out.iter_mut().zip(values).enumerate() {
        let acc = r0[x] as i32 * w.w00
            + r0[x + 1] as i32 * w.w01
            + r1[x] as i32 * w.w10
            + r1[x + 1] as i32 * w.w11;
        *o = (round_values(acc) - v as i32) as i16;
    }
}

/// The exact sum of products `a[i] * b[i]`.
#[inline]
pub(super) fn dot(a: &[i16], b: &[i16]) -> i64 {
    a.iter().zip(b).map(|(&x, &y)| x as i64 * y as i64).sum()
}

/// The exact sum of absolute values.
#[inline]
pub(super) fn abs_sum(a: &[i16]) -> i64 {
    a.iter().map(|&x| x.unsigned_abs() as i64).sum()
}

/// One output row of the 2x2 area reduction: `out[x]` is the mean of
/// `top[2x]`, `top[2x + 1]`, `bottom[2x]` and `bottom[2x + 1]`, rounded as
/// `(a + b + c + d + 2) / 4`.
#[inline]
pub(super) fn reduce_row(top: &[u8], bottom: &[u8], out: &mut [u8]) {
    for (x, o) in out.iter_mut().enumerate() {
        let sum = top[2 * x] as u32
            + top[2 * x + 1] as u32
            + bottom[2 * x] as u32
            + bottom[2 * x + 1] as u32;
        *o = ((sum + 2) / 4) as u8;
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
