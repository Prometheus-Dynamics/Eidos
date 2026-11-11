#![allow(unsafe_code)]

//! The Otsu split of a decode grid with NEON lanes: the split variances of
//! four splits a vector, each by the scalar sweep's `f32` operations in
//! their order (separate multiplies and adds, IEEE division), so every
//! variance, and so the first split with the largest one, is the scalar
//! sweep's ([`super::grid::otsu_dark_level_scalar`]).
//!
//! A junk candidate's grid holds up to 64 distinct values, so the scalar
//! sweep chains up to 63 splits of two divisions each; here the integer
//! prefix (counting sort, split counts and dark sums) stays scalar and the
//! divisions run four lanes at a time.

use super::grid::MAX_GRID_CELLS;
use core::arch::aarch64::*;

/// Lanes of split statistics: room for every split of a full grid (at most
/// `MAX_GRID_CELLS - 1`), rounded up to whole vectors.
const LANES: usize = MAX_GRID_CELLS.div_ceil(4) * 4;

pub(super) fn otsu_dark_level(values: &[u8]) -> Option<u8> {
    let count = values.len();
    if count > MAX_GRID_CELLS {
        return None;
    }
    let mut counts = [0u8; 256];
    for value in values {
        counts[usize::from(*value)] += 1;
    }
    // The distinct values as bits (`present[w]` bit `b` for value
    // `64 w + b`) and the sum, on lanes: one pass over the 256 counts and
    // one over the values, instead of two more updates per value.
    // SAFETY: NEON is part of the AArch64 base ISA; the loads read whole
    // vectors inside `counts` and `values`.
    let (present, sum_all) = unsafe { present_and_sum(&counts, values) };
    // Split k (between distinct values k and k + 1 in ascending order):
    // the dark class's size and sum, as integers, and the dark level. The
    // bright sum and every conversion to `f32` are taken on the lanes below
    // (the same values as converting each integer on its own); lanes past
    // the last split are masked to a variance of zero, which never beats a
    // real split and leaves "no split" at 0.
    let mut weight_dark = [0u32; LANES];
    let mut sum_dark_at = [0u32; LANES];
    let mut level = [0u8; LANES];
    let mut splits = 0usize;
    let (mut split, mut sum_dark) = (0u32, 0u32);
    let mut previous: Option<u8> = None;
    for (word_index, mut word) in present.into_iter().enumerate() {
        while word != 0 {
            let value = (word_index * 64 + word.trailing_zeros() as usize) as u8;
            word &= word - 1;
            if let Some(prev) = previous {
                // SAFETY: a split lies between two of the at most
                // `MAX_GRID_CELLS` values, so `splits < MAX_GRID_CELLS <=
                // LANES`.
                unsafe {
                    *weight_dark.get_unchecked_mut(splits) = split;
                    *sum_dark_at.get_unchecked_mut(splits) = sum_dark;
                    *level.get_unchecked_mut(splits) = prev;
                }
                splits += 1;
            }
            let n = u32::from(counts[usize::from(value)]);
            split += n;
            sum_dark += u32::from(value) * n;
            previous = Some(value);
        }
    }
    if splits == 0 {
        return None;
    }
    let mut between = [0.0f32; LANES];
    // SAFETY: NEON is part of the AArch64 base ISA; every load and store is
    // a whole vector inside the `LANES`-long arrays (`chunk * 4 + 4 <=
    // LANES` for every chunk below `splits.div_ceil(4)`).
    let best = unsafe {
        let total = vdupq_n_f32(count as f32);
        let sum_all = vdupq_n_u32(sum_all);
        let used = vdupq_n_u32(splits as u32);
        const LANE: [u32; 4] = [0, 1, 2, 3];
        let mut lane = vld1q_u32(LANE.as_ptr());
        let mut best = vdupq_n_f32(0.0);
        for chunk in 0..splits.div_ceil(4) {
            let at = chunk * 4;
            let dark = vld1q_u32(weight_dark.as_ptr().add(at));
            let sum_dark = vld1q_u32(sum_dark_at.as_ptr().add(at));
            let wd = vcvtq_f32_u32(dark);
            let wb = vsubq_f32(total, wd);
            let mean_dark = vdivq_f32(vcvtq_f32_u32(sum_dark), wd);
            let mean_bright = vdivq_f32(vcvtq_f32_u32(vsubq_u32(sum_all, sum_dark)), wb);
            let diff = vsubq_f32(mean_dark, mean_bright);
            let b = vmulq_f32(vmulq_f32(vmulq_f32(wd, wb), diff), diff);
            // Lanes past the last split (zero weights, so not a number)
            // count as zero.
            let b =
                vreinterpretq_f32_u32(vandq_u32(vcltq_u32(lane, used), vreinterpretq_u32_f32(b)));
            vst1q_f32(between.as_mut_ptr().add(at), b);
            best = vmaxq_f32(best, b);
            lane = vaddq_u32(lane, vdupq_n_u32(4));
        }
        vmaxvq_f32(best)
    };
    // The scalar sweep keeps the first split whose variance beats every
    // earlier one (from 0): the first split holding the largest variance.
    // No real split is NaN: both its classes are non-empty.
    if best <= 0.0 {
        return None;
    }
    between[..splits]
        .iter()
        .position(|&b| b == best)
        .map(|k| level[k])
}

/// The non-zero entries of `counts` as bits, 64 values a word in ascending
/// order, and the sum of `values` (at most [`MAX_GRID_CELLS`] of them).
#[target_feature(enable = "neon")]
unsafe fn present_and_sum(counts: &[u8; 256], values: &[u8]) -> ([u64; 4], u32) {
    unsafe {
        // Byte k of a 16-byte block marks value bit k % 8 of its byte.
        const WEIGHTS: [u8; 16] = [1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128];
        let weights = vld1q_u8(WEIGHTS.as_ptr());
        let mut present = [0u64; 4];
        for (word, out) in present.iter_mut().enumerate() {
            let block = |k: usize| {
                let c = vld1q_u8(counts.as_ptr().add(word * 64 + k * 16));
                vandq_u8(vtstq_u8(c, c), weights)
            };
            // Three pairwise adds fold each 8-byte half into one byte:
            // bytes 0..7 of the result are the eight bytes of the word.
            let pairs = vpaddq_u8(vpaddq_u8(block(0), block(1)), vpaddq_u8(block(2), block(3)));
            let bytes = vpaddq_u8(pairs, pairs);
            *out = vgetq_lane_u64::<0>(vreinterpretq_u64_u8(bytes));
        }
        let mut sum = 0u32;
        let mut chunks = values.chunks_exact(16);
        for chunk in &mut chunks {
            sum += u32::from(vaddlvq_u8(vld1q_u8(chunk.as_ptr())));
        }
        for value in chunks.remainder() {
            sum += u32::from(*value);
        }
        (present, sum)
    }
}

/// [`super::grid::perspective_cell_centres`] four cells of a grid row a
/// vector: the same `f32` products and sums in the same order, one IEEE
/// division per cell, so every centre is the scalar centre bit for bit.
pub(super) fn perspective_cell_centres(
    corners: [crate::PointF; 4],
    sample_size: usize,
    [w1, w2, w3]: [f32; 3],
    xs: &mut [f32; MAX_GRID_CELLS],
    ys: &mut [f32; MAX_GRID_CELLS],
) {
    let (p00, p10, p11, p01) = (corners[0], corners[1], corners[2], corners[3]);
    let n = sample_size as f32;
    // The column fractions of a row, padded to whole vectors (the padding
    // lanes' centres are computed and dropped).
    let mut us = [0.5f32; 12];
    for (gx, u) in us.iter_mut().enumerate().take(sample_size) {
        *u = (gx as f32 + 0.5) / n;
    }
    let chunks = sample_size.div_ceil(4);
    // SAFETY: NEON is part of the AArch64 base ISA; the fraction loads stay
    // inside the 12-lane array (`chunks <= 3`), and each row's results are
    // stored to a 12-lane buffer and copied out `sample_size` at a time.
    unsafe {
        let one = vdupq_n_f32(1.0);
        let (w1, w2, w3) = (vdupq_n_f32(w1), vdupq_n_f32(w2), vdupq_n_f32(w3));
        let (x00, x10, x11, x01) = (
            vdupq_n_f32(p00.x),
            vdupq_n_f32(p10.x),
            vdupq_n_f32(p11.x),
            vdupq_n_f32(p01.x),
        );
        let (y00, y10, y11, y01) = (
            vdupq_n_f32(p00.y),
            vdupq_n_f32(p10.y),
            vdupq_n_f32(p11.y),
            vdupq_n_f32(p01.y),
        );
        let mut row_x = [0.0f32; 12];
        let mut row_y = [0.0f32; 12];
        for gy in 0..sample_size {
            let v = vdupq_n_f32((gy as f32 + 0.5) / n);
            let one_minus_v = vsubq_f32(one, v);
            for chunk in 0..chunks {
                let at = chunk * 4;
                let u = vld1q_f32(us.as_ptr().add(at));
                let one_minus_u = vsubq_f32(one, u);
                let k00 = vmulq_f32(one_minus_u, one_minus_v);
                let k10 = vmulq_f32(vmulq_f32(u, one_minus_v), w1);
                let k11 = vmulq_f32(vmulq_f32(u, v), w2);
                let k01 = vmulq_f32(vmulq_f32(one_minus_u, v), w3);
                let inv = vdivq_f32(one, vaddq_f32(vaddq_f32(vaddq_f32(k00, k10), k11), k01));
                let blend = |a: float32x4_t, b: float32x4_t, c: float32x4_t, d: float32x4_t| {
                    vmulq_f32(
                        vaddq_f32(
                            vaddq_f32(
                                vaddq_f32(vmulq_f32(k00, a), vmulq_f32(k10, b)),
                                vmulq_f32(k11, c),
                            ),
                            vmulq_f32(k01, d),
                        ),
                        inv,
                    )
                };
                vst1q_f32(row_x.as_mut_ptr().add(at), blend(x00, x10, x11, x01));
                vst1q_f32(row_y.as_mut_ptr().add(at), blend(y00, y10, y11, y01));
            }
            let base = gy * sample_size;
            let copy = crate::decode::luma_plane::neon::copy_short::<f32>;
            copy(&mut xs[base..base + sample_size], &row_x[..sample_size]);
            copy(&mut ys[base..base + sample_size], &row_y[..sample_size]);
        }
    }
}

/// `plane.bilinear(xs[i], ys[i]).round().clamp(0.0, 255.0) as u8` into
/// `out[i]` for every cell, four cells a vector: the clamp, truncation and
/// fractions as the scalar sample takes them, the four taps gathered per
/// lane, and the interpolation by its separate multiplies and adds in their
/// order. False, with nothing written, when a position is not finite (the
/// scalar sample handles those).
pub(super) fn bilinear_cells(
    plane: crate::decode::luma_plane::StridedLuma<'_>,
    xs: &[f32],
    ys: &[f32],
    out: &mut [u8],
) -> bool {
    let n = out.len();
    assert!(n <= MAX_GRID_CELLS && xs.len() == n && ys.len() == n);
    if !xs.iter().chain(ys.iter()).all(|v| v.is_finite()) {
        return false;
    }
    let (data, stride, width, height) = plane.parts();
    let mut px = [0.0f32; LANES];
    let mut py = [0.0f32; LANES];
    px[..n].copy_from_slice(xs);
    py[..n].copy_from_slice(ys);
    let mut values = [0u32; LANES];
    // SAFETY: NEON is part of the AArch64 base ISA; position loads and value
    // stores are whole vectors inside the `LANES`-long arrays. Each tap
    // index is `y * stride + x` with `x <= width - 1` and `y <= height - 1`
    // (the clamped position, and its successor capped at the last
    // column/row), which `StridedLuma` keeps inside `data`.
    unsafe {
        let zero = vdupq_n_f32(0.0);
        let max_x = vdupq_n_f32((width - 1) as f32);
        let max_y = vdupq_n_f32((height - 1) as f32);
        let last_x = (width - 1) as u32;
        let last_y = (height - 1) as u32;
        for at in (0..n).step_by(4) {
            let x = vminq_f32(vmaxq_f32(vld1q_f32(px.as_ptr().add(at)), zero), max_x);
            let y = vminq_f32(vmaxq_f32(vld1q_f32(py.as_ptr().add(at)), zero), max_y);
            let x0 = vcvtq_u32_f32(x);
            let y0 = vcvtq_u32_f32(y);
            let fx = vsubq_f32(x, vcvtq_f32_u32(x0));
            let fy = vsubq_f32(y, vcvtq_f32_u32(y0));
            let mut x0s = [0u32; 4];
            let mut y0s = [0u32; 4];
            vst1q_u32(x0s.as_mut_ptr(), x0);
            vst1q_u32(y0s.as_mut_ptr(), y0);
            let mut taps = [[0.0f32; 4]; 4];
            for lane in 0..4 {
                let (cx, cy) = (x0s[lane], y0s[lane]);
                let (nx, ny) = ((cx + 1).min(last_x), (cy + 1).min(last_y));
                let (row0, row1) = (cy as usize * stride, ny as usize * stride);
                let tap = |at: usize| f32::from(*data.get_unchecked(at));
                taps[0][lane] = tap(row0 + cx as usize);
                taps[1][lane] = tap(row0 + nx as usize);
                taps[2][lane] = tap(row1 + cx as usize);
                taps[3][lane] = tap(row1 + nx as usize);
            }
            let (p00, p10) = (vld1q_f32(taps[0].as_ptr()), vld1q_f32(taps[1].as_ptr()));
            let (p01, p11) = (vld1q_f32(taps[2].as_ptr()), vld1q_f32(taps[3].as_ptr()));
            let top = vaddq_f32(vmulq_f32(vsubq_f32(p10, p00), fx), p00);
            let bottom = vaddq_f32(vmulq_f32(vsubq_f32(p11, p01), fx), p01);
            let value = vaddq_f32(vmulq_f32(vsubq_f32(bottom, top), fy), top);
            let rounded = vminq_f32(vmaxq_f32(vrndaq_f32(value), zero), vdupq_n_f32(255.0));
            vst1q_u32(values.as_mut_ptr().add(at), vcvtq_u32_f32(rounded));
        }
    }
    for (o, v) in out.iter_mut().zip(values.iter()) {
        *o = *v as u8;
    }
    true
}
