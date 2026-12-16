//! Cubic and Lanczos3 resize rows on the vector layer, one output pixel per
//! `i32` lane, for one-channel, RGB and RGBA frames.
//!
//! The columns whose taps are all distinct source columns (every column but
//! a few at each edge, where [`build_axis`](super::build_axis) repeats the
//! edge pixel) form one interior run. A lane reads its pixel's row of taps
//! from [`I32x::gather_pairs`] windows (one window per row for one channel,
//! two taps per window for three and four) and forms the scalar sums in
//! wrapping `i32` arithmetic: each horizontal sum, then the rows' sum
//! weighted by the row coefficients, then `(sum + 2^21) >> 22`, saturated.
//! Integer sums do not depend on their order, and wrapping arithmetic is
//! exact modulo `2^32`, so a lane equals the scalar `i64` sum whenever that
//! sum lies in the `i32` range; [`LaneTables::build`] proves it does for
//! every pixel from the coefficient tables before the route runs.

use super::{ROUND_SHIFT, ResizeKernelAxis};
use crate::interp_weights::NATIVE_LANES;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::vector::{I32Of, I32x, Lane1, U8Kernel, U8x, dispatch};

/// The horizontal taps of the interior columns in lane order, rebuilt with
/// the axis tables.
#[derive(Clone, Debug, Default)]
pub(crate) struct LaneTables {
    /// The interior columns `[first, end)`; empty when the route is off.
    first: usize,
    end: usize,
    /// Byte offset of each interior column's first tap within a row.
    offsets: Vec<i32>,
    /// `coef[k * len + i]`: tap `k`'s coefficient of interior column `i`.
    coef: Vec<i32>,
}

/// The largest sums of positive and of negative coefficients over an
/// axis's outputs.
fn coefficient_mass(coef: &[i16], taps: usize) -> (i64, i64) {
    let (mut positive, mut negative) = (0i64, 0i64);
    for output in coef.chunks_exact(taps) {
        let plus: i64 = output.iter().map(|&c| i64::from(c.max(0))).sum();
        let minus: i64 = output.iter().map(|&c| -i64::from(c.min(0))).sum();
        positive = positive.max(plus);
        negative = negative.max(minus);
    }
    (positive, negative)
}

impl LaneTables {
    pub(crate) fn scratch_bytes(&self) -> usize {
        (self.offsets.capacity() + self.coef.capacity()) * core::mem::size_of::<i32>()
    }

    /// Fills the tables for `x` and `y`, or leaves the route off when a
    /// sum could leave the `i32` range (and for RGB and RGBA Lanczos3
    /// without [`NATIVE_LANES`]).
    ///
    /// With pixels in `0..=255`, an output's sum is at most `255 (Px Py +
    /// Nx Ny)` and at least `-255 (Px Ny + Nx Py)`, where `P` and `N` are
    /// the largest sums of positive and of negative coefficients of an
    /// axis; the rounding adds `2^21`.
    pub(crate) fn build(
        &mut self,
        x: &ResizeKernelAxis,
        y: &ResizeKernelAxis,
        taps: usize,
        bpp: usize,
    ) {
        self.first = 0;
        self.end = 0;
        self.offsets.clear();
        self.coef.clear();
        if taps == 6 && bpp > 1 && !NATIVE_LANES {
            return;
        }
        let (px, nx) = coefficient_mass(&x.coef, taps);
        let (py, ny) = coefficient_mass(&y.coef, taps);
        let high = 255 * (px * py + nx * ny) + (1 << (ROUND_SHIFT - 1));
        let low = -255 * (px * ny + nx * py);
        if high > i64::from(i32::MAX) || low < i64::from(i32::MIN) {
            return;
        }
        let interior = |d: &usize| {
            let index = &x.index[d * taps..d * taps + taps];
            index[taps - 1] - index[0] == (taps - 1) as u32
        };
        let outputs = x.index.len() / taps;
        let Some(first) = (0..outputs).find(interior) else {
            return;
        };
        let end = (first..outputs).find(|d| !interior(d)).unwrap_or(outputs);
        let len = end - first;
        self.first = first;
        self.end = end;
        self.offsets.extend(
            (first..end).map(|d| (x.index[d * taps] as usize * bpp).min(i32::MAX as usize) as i32),
        );
        self.coef.resize(taps * len, 0);
        for (i, d) in (first..end).enumerate() {
            for k in 0..taps {
                self.coef[k * len + i] = i32::from(x.coef[d * taps + k]);
            }
        }
    }

    /// The interior columns this route writes.
    pub(crate) fn columns(&self) -> core::ops::Range<usize> {
        self.first..self.end
    }
}

/// Writes the interior columns of one destination row, `false` when the
/// route does not take the row (the caller's scalar loop then writes every
/// column); `rows` are the row's `taps` source rows and `y_coef` their
/// coefficients.
pub(crate) fn resize_row_lanes(
    tables: &LaneTables,
    rows: &[&[u8]],
    y_coef: &[i16],
    bpp: usize,
    dst_row: &mut [u8],
) -> bool {
    let len = tables.end - tables.first;
    // Offsets are `i32` lanes, the windows need eight readable bytes, and
    // every tap of an interior column lies inside its row.
    let last_tap = tables.offsets.last().map_or(0, |&o| o as usize) + rows.len() * bpp;
    if len == 0
        || !matches!(bpp, 1 | 3 | 4)
        || dst_row.len() < tables.end * bpp
        || rows
            .iter()
            .any(|row| row.len() < 8 || row.len() > i32::MAX as usize || row.len() < last_tap)
    {
        return false;
    }
    let dst = &mut dst_row[tables.first * bpp..tables.end * bpp];
    macro_rules! run {
        ($taps:literal, $bpp:literal) => {
            dispatch(ResizeRow::<$taps, $bpp> {
                tables,
                rows,
                y_coef,
                dst,
            })
        };
    }
    let (_, backend) = match (rows.len(), bpp) {
        (4, 1) => run!(4, 1),
        (4, 3) => run!(4, 3),
        (4, _) => run!(4, 4),
        (_, 1) => run!(6, 1),
        (_, 3) => run!(6, 3),
        (_, _) => run!(6, 4),
    };
    eidos_frame::backend_tally::note(backend, len);
    true
}

struct ResizeRow<'a, const TAPS: usize, const BPP: usize> {
    tables: &'a LaneTables,
    rows: &'a [&'a [u8]],
    y_coef: &'a [i16],
    dst: &'a mut [u8],
}

impl<const TAPS: usize, const BPP: usize> U8Kernel for ResizeRow<'_, TAPS, BPP> {
    type Output = ();

    #[inline(always)]
    fn run<V: U8x>(self) {
        let lanes = <I32Of<V> as I32x>::LANES;
        let len = self.tables.end - self.tables.first;
        let mut i = 0;
        while i + lanes <= len {
            let out = sum_lanes::<I32Of<V>, TAPS, BPP>(self.tables, self.rows, self.y_coef, i);
            store_pixels::<I32Of<V>, BPP>(out, &mut self.dst[i * BPP..(i + lanes) * BPP]);
            i += lanes;
        }
        while i < len {
            let out = sum_lanes::<I32Of<Lane1>, TAPS, BPP>(self.tables, self.rows, self.y_coef, i);
            store_pixels::<I32Of<Lane1>, BPP>(out, &mut self.dst[i * BPP..(i + 1) * BPP]);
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

/// The rounded, saturated sums of interior columns `i..i + W::LANES`, per
/// channel (entries past `BPP` are unused).
#[inline(always)]
fn sum_lanes<W: I32x, const TAPS: usize, const BPP: usize>(
    tables: &LaneTables,
    rows: &[&[u8]],
    y_coef: &[i16],
    i: usize,
) -> [W; 4] {
    let len = tables.end - tables.first;
    let lanes = i..i + W::LANES;
    let offsets = W::load(&tables.offsets[lanes.clone()]);
    let mut coef = [W::splat(0); 6];
    for (k, coef) in coef.iter_mut().enumerate().take(TAPS) {
        *coef = W::load(&tables.coef[k * len + i..k * len + i + W::LANES]);
    }
    let mut sums = [W::splat(0); 4];
    for (row, &beta) in rows.iter().zip(y_coef).take(TAPS) {
        let mut horizontal = [W::splat(0); 4];
        if BPP == 1 {
            // Bytes 0-3 of each window in `low`, bytes 4-7 in `high`.
            let [low, high] = W::gather_pairs::<4>(row, offsets);
            for (kx, coef) in coef.iter().enumerate().take(TAPS) {
                let word = if kx < 4 { low } else { high };
                let tap = byte_of(word, kx % 4);
                horizontal[0] = horizontal[0].wrapping_add(tap.wrapping_mul(*coef));
            }
        } else {
            // Taps `2j` and `2j + 1` from one window: each word holds a
            // pixel's channels in its low `BPP` bytes.
            for pair in 0..TAPS / 2 {
                let window = offsets.wrapping_add(W::splat((2 * pair * BPP) as i32));
                let words = match BPP {
                    3 => W::gather_pairs::<3>(row, window),
                    _ => W::gather_pairs::<4>(row, window),
                };
                for (half, word) in words.into_iter().enumerate() {
                    let coef = coef[2 * pair + half];
                    for (c, sum) in horizontal.iter_mut().enumerate().take(BPP) {
                        *sum = sum.wrapping_add(byte_of(word, c).wrapping_mul(coef));
                    }
                }
            }
        }
        let beta = W::splat(i32::from(beta));
        for (sum, value) in sums.iter_mut().zip(horizontal).take(BPP) {
            *sum = sum.wrapping_add(value.wrapping_mul(beta));
        }
    }
    sums.map(|sum| {
        sum.wrapping_add(W::splat(1 << (ROUND_SHIFT - 1)))
            .shr::<{ ROUND_SHIFT as i32 }>()
            .max(W::splat(0))
            .min(W::splat(255))
    })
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
