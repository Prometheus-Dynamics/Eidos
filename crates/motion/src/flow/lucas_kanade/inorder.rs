#![allow(unsafe_code)]
//! The window kernels of `neon.rs` for the in-order Cortex-A53 and A55
//! (written from their pipeline rules, not yet run on a board; see the
//! CHANGELOG). The arithmetic is the same lane for lane, so the results are
//! bit-identical.
//!
//! The default kernels chain four multiply-accumulates through one
//! accumulator per half-vector and finish one eight-lane chunk before the
//! next starts. An out-of-order core overlaps chunks; an in-order one waits on
//! each chain. Here a chunk's taps split into two independent two-term chains
//! joined by one add, two chunks go through together with all their loads
//! issued first, and the reductions use two accumulator sets.

use core::arch::aarch64::{
    int16x8_t, int32x4_t, vabsq_s16, vaddq_s32, vaddq_u32, vaddvq_s64, vaddvq_u32, vcombine_s16,
    vdupq_n_s32, vdupq_n_s64, vdupq_n_u32, vget_high_s16, vget_low_s16, vld1_u8, vld1q_s16,
    vmlal_s16, vmovl_u8, vmull_s16, vpadalq_s32, vpaddlq_u16, vreinterpretq_s16_u16,
    vreinterpretq_u16_s16, vrshrn_n_s32, vst1q_s16, vsubq_s16,
};

use super::neon::{DOT_FLUSH_CHUNKS, LANES, Taps, check_window, chunk_starts};
use super::{Bilinear, scalar};

/// The four taps of a chunk, each widened to 16-bit lanes.
type Tap4 = [int16x8_t; 4];

/// The chunk's weighted sums as two halves of four 32-bit lanes: taps `a, b`
/// and `c, d` accumulate in separate chains, added at the end.
#[target_feature(enable = "neon")]
#[inline]
fn weighted(t4: &Tap4, t: &Taps) -> (int32x4_t, int32x4_t) {
    let [a, b, c, d] = *t4;
    let lo = vaddq_s32(
        vmlal_s16(vmull_s16(vget_low_s16(a), t.w00), vget_low_s16(b), t.w01),
        vmlal_s16(vmull_s16(vget_low_s16(c), t.w10), vget_low_s16(d), t.w11),
    );
    let hi = vaddq_s32(
        vmlal_s16(vmull_s16(vget_high_s16(a), t.w00), vget_high_s16(b), t.w01),
        vmlal_s16(vmull_s16(vget_high_s16(c), t.w10), vget_high_s16(d), t.w11),
    );
    (lo, hi)
}

/// Loads the four pixel taps at `p0` and `p1` (and one byte on), widened.
///
/// # Safety
///
/// `p0` and `p1` must each be readable for nine bytes.
#[target_feature(enable = "neon")]
#[inline]
unsafe fn load_pixels(p0: *const u8, p1: *const u8) -> Tap4 {
    // SAFETY: the caller guarantees nine readable bytes from each.
    unsafe {
        [
            vreinterpretq_s16_u16(vmovl_u8(vld1_u8(p0))),
            vreinterpretq_s16_u16(vmovl_u8(vld1_u8(p0.add(1)))),
            vreinterpretq_s16_u16(vmovl_u8(vld1_u8(p1))),
            vreinterpretq_s16_u16(vmovl_u8(vld1_u8(p1.add(1)))),
        ]
    }
}

/// Loads the four derivative taps at `p0` and `p1` (and one element on).
///
/// # Safety
///
/// `p0` and `p1` must each be readable for nine elements.
#[target_feature(enable = "neon")]
#[inline]
unsafe fn load_planes(p0: *const i16, p1: *const i16) -> Tap4 {
    // SAFETY: the caller guarantees nine readable elements from each.
    unsafe {
        [
            vld1q_s16(p0),
            vld1q_s16(p0.add(1)),
            vld1q_s16(p1),
            vld1q_s16(p1.add(1)),
        ]
    }
}

#[target_feature(enable = "neon")]
#[inline]
fn narrow<const SHIFT: i32>(sums: (int32x4_t, int32x4_t)) -> int16x8_t {
    vcombine_s16(vrshrn_n_s32::<SHIFT>(sums.0), vrshrn_n_s32::<SHIFT>(sums.1))
}

/// Runs `chunk` over the chunks of a row in pairs: both chunks' taps are
/// loaded before either is computed. `load(x)` reads a chunk's taps and
/// `store(x, taps)` finishes and stores one.
macro_rules! row_pairs {
    ($size:expr, $load:expr, $store:expr) => {{
        let mut starts = chunk_starts($size);
        while let Some(x0) = starts.next() {
            match starts.next() {
                Some(x1) => {
                    let (l0, l1) = ($load(x0), $load(x1));
                    $store(x0, l0);
                    $store(x1, l1);
                }
                None => {
                    let l0 = $load(x0);
                    $store(x0, l0);
                }
            }
        }
    }};
}

pub(super) fn interp_window_pixels(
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
        // SAFETY (both): as for `neon::interp_window_pixels_neon`.
        let load = |x: usize| unsafe {
            load_pixels(
                src.as_ptr().add(top + x),
                src.as_ptr().add(top + stride + x),
            )
        };
        let mut store = |x: usize, taps4: Tap4| unsafe {
            vst1q_s16(
                row.as_mut_ptr().add(x),
                narrow::<9>(weighted(&taps4, &taps)),
            )
        };
        row_pairs!(size, load, store);
    }
}

pub(super) fn interp_window_planes(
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
        // SAFETY (both): as for `neon::interp_window_planes_neon`.
        let load = |x: usize| unsafe {
            load_planes(
                src.as_ptr().add(top + x),
                src.as_ptr().add(top + stride + x),
            )
        };
        let mut store = |x: usize, taps4: Tap4| unsafe {
            vst1q_s16(
                row.as_mut_ptr().add(x),
                narrow::<14>(weighted(&taps4, &taps)),
            )
        };
        row_pairs!(size, load, store);
    }
}

pub(super) fn difference_window(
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
        let base = wy * size;
        // SAFETY (all): as for `neon::difference_window_neon`.
        let load = |x: usize| unsafe {
            (
                load_pixels(
                    src.as_ptr().add(top + x),
                    src.as_ptr().add(top + stride + x),
                ),
                vld1q_s16(values.as_ptr().add(base + x)),
            )
        };
        let mut store = |x: usize, (taps4, patch): (Tap4, int16x8_t)| unsafe {
            let value = narrow::<9>(weighted(&taps4, &taps));
            vst1q_s16(out.as_mut_ptr().add(base + x), vsubq_s16(value, patch));
        };
        row_pairs!(size, load, store);
    }
}

/// The Gram sums of two windows (see [`scalar::gram`]), one pass.
pub(super) fn gram(a: &[i16], b: &[i16]) -> (i64, i64, i64) {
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

/// [`gram`] over whole chunks: two chunks a step into two accumulator sets
/// (halving each accumulate chain), merged and flushed to 64 bits every
/// [`DOT_FLUSH_CHUNKS`] chunks in all, so the 32-bit sums stay exact.
#[target_feature(enable = "neon")]
unsafe fn gram_neon(a: &[i16], b: &[i16]) -> (i64, i64, i64) {
    let chunks = a.len() / LANES;
    let (mut txx, mut txy, mut tyy) = (vdupq_n_s64(0), vdupq_n_s64(0), vdupq_n_s64(0));
    let mut i = 0;
    let mut done = 0;
    while done < chunks {
        let block = (chunks - done).min(DOT_FLUSH_CHUNKS);
        // [low half, high half] of the (xx, xy, yy) sums, two sets.
        let mut acc = [[[vdupq_n_s32(0); 2]; 3]; 2];
        let mut k = 0;
        while k < block {
            let lanes = if k + 2 <= block { 2 } else { 1 };
            // SAFETY: `i + lanes * LANES <= a.len() == b.len()`.
            let v = unsafe {
                [
                    (vld1q_s16(a.as_ptr().add(i)), vld1q_s16(b.as_ptr().add(i))),
                    (
                        vld1q_s16(a.as_ptr().add(i + LANES * (lanes - 1))),
                        vld1q_s16(b.as_ptr().add(i + LANES * (lanes - 1))),
                    ),
                ]
            };
            for (set, &(x, y)) in v.iter().enumerate().take(lanes) {
                let (xl, xh) = (vget_low_s16(x), vget_high_s16(x));
                let (yl, yh) = (vget_low_s16(y), vget_high_s16(y));
                let s = &mut acc[set];
                s[0][0] = vmlal_s16(s[0][0], xl, xl);
                s[0][1] = vmlal_s16(s[0][1], xh, xh);
                s[1][0] = vmlal_s16(s[1][0], xl, yl);
                s[1][1] = vmlal_s16(s[1][1], xh, yh);
                s[2][0] = vmlal_s16(s[2][0], yl, yl);
                s[2][1] = vmlal_s16(s[2][1], yh, yh);
            }
            i += LANES * lanes;
            k += lanes;
        }
        let sum = |p: usize, h: usize| vaddq_s32(acc[0][p][h], acc[1][p][h]);
        txx = vpadalq_s32(vpadalq_s32(txx, sum(0, 0)), sum(0, 1));
        txy = vpadalq_s32(vpadalq_s32(txy, sum(1, 0)), sum(1, 1));
        tyy = vpadalq_s32(vpadalq_s32(tyy, sum(2, 0)), sum(2, 1));
        done += block;
    }
    (vaddvq_s64(txx), vaddvq_s64(txy), vaddvq_s64(tyy))
}

/// The sums `(a . x, a . y)` of one window against two others (see
/// [`scalar::dot2`]), one pass over `a`.
pub(super) fn dot2(a: &[i16], x: &[i16], y: &[i16]) -> (i64, i64) {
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

/// [`dot2`] over whole chunks, in two accumulator sets as [`gram_neon`].
#[target_feature(enable = "neon")]
unsafe fn dot2_neon(a: &[i16], x: &[i16], y: &[i16]) -> (i64, i64) {
    let chunks = a.len() / LANES;
    let (mut tx, mut ty) = (vdupq_n_s64(0), vdupq_n_s64(0));
    let mut i = 0;
    let mut done = 0;
    while done < chunks {
        let block = (chunks - done).min(DOT_FLUSH_CHUNKS);
        // [low half, high half] of the (a . x, a . y) sums, two sets.
        let mut acc = [[[vdupq_n_s32(0); 2]; 2]; 2];
        let mut k = 0;
        while k < block {
            let lanes = if k + 2 <= block { 2 } else { 1 };
            for set in 0..lanes {
                let at = i + LANES * set;
                // SAFETY: `at + LANES <= a.len() == x.len() == y.len()`.
                let (va, vx, vy) = unsafe {
                    (
                        vld1q_s16(a.as_ptr().add(at)),
                        vld1q_s16(x.as_ptr().add(at)),
                        vld1q_s16(y.as_ptr().add(at)),
                    )
                };
                let (al, ah) = (vget_low_s16(va), vget_high_s16(va));
                let s = &mut acc[set];
                s[0][0] = vmlal_s16(s[0][0], al, vget_low_s16(vx));
                s[0][1] = vmlal_s16(s[0][1], ah, vget_high_s16(vx));
                s[1][0] = vmlal_s16(s[1][0], al, vget_low_s16(vy));
                s[1][1] = vmlal_s16(s[1][1], ah, vget_high_s16(vy));
            }
            i += LANES * lanes;
            k += lanes;
        }
        let sum = |p: usize, h: usize| vaddq_s32(acc[0][p][h], acc[1][p][h]);
        tx = vpadalq_s32(vpadalq_s32(tx, sum(0, 0)), sum(0, 1));
        ty = vpadalq_s32(vpadalq_s32(ty, sum(1, 0)), sum(1, 1));
        done += block;
    }
    (vaddvq_s64(tx), vaddvq_s64(ty))
}

/// The exact sum of absolute values.
pub(super) fn abs_sum(a: &[i16]) -> i64 {
    let full = a.len() - a.len() % LANES;
    // SAFETY: NEON is part of the AArch64 baseline.
    let head = unsafe { abs_sum_neon(&a[..full]) };
    head as i64 + scalar::abs_sum(&a[full..])
}

/// Absolute values (at most 2^13) paired into 32-bit lanes and summed in two
/// accumulators, two chunks a step; a window's sum stays far below 2^32.
#[target_feature(enable = "neon")]
unsafe fn abs_sum_neon(a: &[i16]) -> u64 {
    let (mut acc0, mut acc1) = (vdupq_n_u32(0), vdupq_n_u32(0));
    let mut i = 0;
    while i + 2 * LANES <= a.len() {
        // SAFETY: `i + 2 * LANES <= a.len()`.
        let (x, y) = unsafe {
            (
                vld1q_s16(a.as_ptr().add(i)),
                vld1q_s16(a.as_ptr().add(i + LANES)),
            )
        };
        acc0 = vaddq_u32(acc0, vpaddlq_u16(vreinterpretq_u16_s16(vabsq_s16(x))));
        acc1 = vaddq_u32(acc1, vpaddlq_u16(vreinterpretq_u16_s16(vabsq_s16(y))));
        i += 2 * LANES;
    }
    if i < a.len() {
        // SAFETY: `i + LANES <= a.len()`.
        let x = unsafe { vld1q_s16(a.as_ptr().add(i)) };
        acc0 = vaddq_u32(acc0, vpaddlq_u16(vreinterpretq_u16_s16(vabsq_s16(x))));
    }
    vaddvq_u32(vaddq_u32(acc0, acc1)) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Lcg(u64);

    impl Lcg {
        fn next(&mut self) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            self.0 >> 8
        }
    }

    #[test]
    fn window_kernels_match_scalar_exactly() {
        crate::accel::conform_in_order("eidos.motion.sparse_lucas_kanade", &[], || {
            let mut rng = Lcg(9);
            for size in (1..=30).chain([41, 64]) {
                for _ in 0..30 {
                    let w = Bilinear::new(
                        (rng.next() % 1000) as f32 / 1000.0,
                        (rng.next() % 1000) as f32 / 1000.0,
                    );
                    let stride = size + 1 + (rng.next() % 5) as usize;
                    let origin = (rng.next() % 4) as usize;
                    let len = origin + size * stride + size + 1 + stride;
                    let pix = |r: &mut Lcg| match r.next() % 8 {
                        0 => 0u8,
                        1 => 255,
                        _ => (r.next() % 256) as u8,
                    };
                    let pixels: Vec<u8> = (0..len).map(|_| pix(&mut rng)).collect();
                    let deriv = |r: &mut Lcg| ((r.next() % 16321) as i32 - 8160) as i16;
                    let dx: Vec<i16> = (0..len).map(|_| deriv(&mut rng)).collect();
                    let dy: Vec<i16> = (0..len).map(|_| deriv(&mut rng)).collect();
                    let values: Vec<i16> = (0..size * size)
                        .map(|_| pix(&mut rng) as i16 * 32)
                        .collect();
                    let (mut want, mut got) = (vec![0i16; size * size], vec![0i16; size * size]);
                    scalar::interp_window_pixels(&pixels, stride, origin, size, w, &mut want);
                    interp_window_pixels(&pixels, stride, origin, size, w, &mut got);
                    assert_eq!(got, want, "interp_window_pixels size {size}");
                    scalar::interp_window_planes(&dx, stride, origin, size, w, &mut want);
                    interp_window_planes(&dx, stride, origin, size, w, &mut got);
                    assert_eq!(got, want, "interp_window_planes size {size}");
                    scalar::difference_window(&pixels, stride, origin, size, w, &values, &mut want);
                    difference_window(&pixels, stride, origin, size, w, &values, &mut got);
                    assert_eq!(got, want, "difference_window size {size}");
                    let (x, y) = (&dx[..size * size], &dy[..size * size]);
                    assert_eq!(gram(x, y), scalar::gram(x, y), "gram size {size}");
                    assert_eq!(
                        dot2(&values, x, y),
                        scalar::dot2(&values, x, y),
                        "dot2 {size}"
                    );
                    assert_eq!(abs_sum(&want), scalar::abs_sum(&want), "abs_sum {size}");
                }
            }
        });
    }

    #[test]
    fn dots_stay_exact_at_the_flush_bound() {
        crate::accel::conform_in_order("eidos.motion.sparse_lucas_kanade", &[], || {
            // Every product at the extreme 8160 * 8160, over several flush blocks
            // and odd chunk counts.
            for len in [8, 16, 24, 255, 256, 257, 264, 441, 520, 1000] {
                let a = vec![8160i16; len];
                let b = vec![-8160i16; len];
                assert_eq!(gram(&a, &b), scalar::gram(&a, &b), "len {len}");
                assert_eq!(dot2(&a, &b, &b), scalar::dot2(&a, &b, &b), "len {len}");
                assert_eq!(abs_sum(&b), scalar::abs_sum(&b), "len {len}");
            }
        });
    }
}
