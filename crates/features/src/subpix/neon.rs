#![allow(unsafe_code)]
//! NEON forms of the sub-pixel refiner's two loops (`subpix.rs`): a patch
//! row of `getRectSubPix`'s incremental bilinear form, four outputs a step,
//! and the window's gradient sums, each pixel's terms in `f64` lanes four
//! pixels a step. Every value takes the scalar operations in their order (no
//! fused multiply-add) and the five sums still add one pixel at a time in
//! window order, so both are the scalar results bit for bit.
//!
//! Qemu-aarch64 instructions on a refiner bench (198 corners, 11x11
//! windows): 138.0 M scalar, 125.6 M with both loops (patch rows 28.0 M to
//! 16.4 M). The gradient sums two pixels a step instead of four: 127.6 M,
//! dropped.

use core::arch::aarch64::{
    float32x4_t, float64x2_t, vaddq_f32, vaddq_f64, vcombine_f32, vcvt_f32_f64, vcvt_f64_f32,
    vcvt_high_f64_f32, vcvtq_f32_u32, vdupq_n_f32, vdupq_n_f64, vextq_f32, vget_low_f32,
    vget_low_u16, vgetq_lane_f32, vgetq_lane_f64, vld1_f32, vld1_u8, vld1q_f32, vld1q_f64,
    vmovl_u8, vmovl_u16, vmulq_f32, vmulq_f64, vsetq_lane_f32, vst1q_f32, vsub_f32, vsubq_f32,
};
use eidos_frame::BorrowedLuma;

use super::scalar;

/// Four bytes from `bytes[at..]` as `f32` lanes (reads 8 bytes).
///
/// # Safety
/// `at + 8 <= bytes.len()`.
#[inline]
#[target_feature(enable = "neon")]
unsafe fn four(bytes: &[u8], at: usize) -> float32x4_t {
    // SAFETY: the caller keeps the 8-byte load inside `bytes`.
    let wide = vmovl_u8(unsafe { vld1_u8(bytes.as_ptr().add(at)) });
    vcvtq_f32_u32(vmovl_u16(vget_low_u16(wide)))
}

/// One patch row (see `scalar::sub_pix_row_from`): the taps `t` four at a
/// step, each output the previous tap's carried part plus its own.
#[cfg(test)]
pub(super) fn sub_pix_row(
    row: &[u8],
    next: &[u8],
    weights: (f32, f32, f64),
    first: f32,
    out: &mut [f32],
) {
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { sub_pix_row_neon(row, next, weights, first, out) }
}

/// Whole interior `win_w x win_h` patch of `rect_sub_pix` in one NEON entry,
/// hoisting vector broadcasts across all rows.
#[allow(clippy::too_many_arguments)]
pub(super) fn rect_sub_pix(
    image: &BorrowedLuma<'_>,
    ix: usize,
    iy: usize,
    win_w: usize,
    win_h: usize,
    a: f32,
    b: f32,
    dst: &mut [f32],
) {
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { rect_sub_pix_neon(image, ix, iy, win_w, win_h, a, b, dst) }
}

#[allow(clippy::too_many_arguments)]
#[target_feature(enable = "neon")]
unsafe fn rect_sub_pix_neon(
    image: &BorrowedLuma<'_>,
    ix: usize,
    iy: usize,
    win_w: usize,
    win_h: usize,
    a: f32,
    b: f32,
    dst: &mut [f32],
) {
    let a12 = a * (1.0 - b);
    let a22 = a * b;
    let b1 = 1.0 - b;
    let b2 = b;
    let s = (1.0 - f64::from(a)) / f64::from(a);
    let (w12, w22, sd) = (vdupq_n_f32(a12), vdupq_n_f32(a22), vdupq_n_f64(s));
    let one_minus_a = 1.0 - a;
    for i in 0..win_h {
        let row = &image.line(iy + i)[ix..];
        let next = &image.line(iy + i + 1)[ix..];
        let out = &mut dst[i * win_w..(i + 1) * win_w];
        let first = one_minus_a * (b1 * f32::from(row[0]) + b2 * f32::from(next[0]));
        sub_pix_row_neon_inner(row, next, (a12, a22, s), (w12, w22, sd), first, out);
    }
}

#[cfg(test)]
#[target_feature(enable = "neon")]
fn sub_pix_row_neon(
    row: &[u8],
    next: &[u8],
    (a12, a22, s): (f32, f32, f64),
    first: f32,
    out: &mut [f32],
) {
    let (w12, w22, sd) = (vdupq_n_f32(a12), vdupq_n_f32(a22), vdupq_n_f64(s));
    sub_pix_row_neon_inner(row, next, (a12, a22, s), (w12, w22, sd), first, out);
}

#[inline]
#[target_feature(enable = "neon")]
fn sub_pix_row_neon_inner(
    row: &[u8],
    next: &[u8],
    (a12, a22, s): (f32, f32, f64),
    (w12, w22, sd): (float32x4_t, float32x4_t, float64x2_t),
    first: f32,
    out: &mut [f32],
) {
    let n = out.len();
    let mut carry = vsetq_lane_f32::<3>(first, vdupq_n_f32(0.0));
    let mut j = 0;
    // The byte loads read `j + 1..j + 9`.
    while j + 4 <= n && j + 9 <= row.len().min(next.len()) {
        // SAFETY: `j + 9` bytes of both rows, `j + 4` outputs.
        unsafe {
            let t = vaddq_f32(
                vmulq_f32(w12, four(row, j + 1)),
                vmulq_f32(w22, four(next, j + 1)),
            );
            let low = vcvt_f32_f64(vmulq_f64(vcvt_f64_f32(vget_low_f32(t)), sd));
            let high = vcvt_f32_f64(vmulq_f64(vcvt_high_f64_f32(t), sd));
            let part = vcombine_f32(low, high);
            vst1q_f32(
                out.as_mut_ptr().add(j),
                vaddq_f32(vextq_f32::<3>(carry, part), t),
            );
            carry = part;
        }
        j += 4;
    }
    let prev = vgetq_lane_f32::<3>(carry);
    scalar::sub_pix_row_from(row, next, (a12, a22, s), prev, j, out);
}

/// The window's five gradient sums (see the loop in `refine_corners`): each
/// pixel's terms in `f64` lanes, two pixels a register, then added to the
/// sums in window order.
pub(super) fn gradient_sums(
    patch: &[f32],
    weights: &[f32],
    window: (usize, usize),
    half: (usize, usize),
) -> [f64; 5] {
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { gradient_sums_neon(patch, weights, window, half) }
}

#[target_feature(enable = "neon")]
fn gradient_sums_neon(
    patch: &[f32],
    weights: &[f32],
    (win_w, win_h): (usize, usize),
    (hw, hh): (usize, usize),
) -> [f64; 5] {
    let pw = win_w + 2;
    assert!(patch.len() >= pw * (win_h + 2) && weights.len() >= win_w * win_h);
    let mut sums = [0.0f64; 5];
    let hw_f = hw as f64;
    let px_arr = [-hw_f, 1.0 - hw_f];
    // SAFETY: two-element array.
    let px_init = unsafe { vld1q_f64(px_arr.as_ptr()) };
    let step2 = vdupq_n_f64(2.0);
    let step4 = vdupq_n_f64(4.0);
    for i in 0..win_h {
        let py_s = i as f64 - hh as f64;
        let py = vdupq_n_f64(py_s);
        let row = &patch[(i + 1) * pw..(i + 2) * pw];
        let above = &patch[i * pw..(i + 1) * pw];
        let below = &patch[(i + 2) * pw..(i + 3) * pw];
        let weights = &weights[i * win_w..(i + 1) * win_w];
        let mut px_low = px_init;
        let mut j = 0;
        while j + 4 <= win_w {
            // SAFETY: `j + 4 <= win_w`: the loads read `j..j + 6` of the
            // patch rows (`win_w + 2` long) and `j..j + 4` of the weights.
            let (tgx, tgy, m) = unsafe {
                (
                    vsubq_f32(
                        vld1q_f32(row.as_ptr().add(j + 2)),
                        vld1q_f32(row.as_ptr().add(j)),
                    ),
                    vsubq_f32(
                        vld1q_f32(below.as_ptr().add(j + 1)),
                        vld1q_f32(above.as_ptr().add(j + 1)),
                    ),
                    vld1q_f32(weights.as_ptr().add(j)),
                )
            };
            let px_high = vaddq_f64(px_low, step2);
            add(
                &mut sums,
                terms(
                    vcvt_f64_f32(vget_low_f32(tgx)),
                    vcvt_f64_f32(vget_low_f32(tgy)),
                    vcvt_f64_f32(vget_low_f32(m)),
                    px_low,
                    py,
                ),
            );
            add(
                &mut sums,
                terms(
                    vcvt_high_f64_f32(tgx),
                    vcvt_high_f64_f32(tgy),
                    vcvt_high_f64_f32(m),
                    px_high,
                    py,
                ),
            );
            px_low = vaddq_f64(px_low, step4);
            j += 4;
        }
        if j + 2 <= win_w {
            // SAFETY: `j + 2 <= win_w`, so `j + 4 <= win_w + 2`.
            let (tgx, tgy, m) = unsafe {
                (
                    vsub_f32(
                        vld1_f32(row.as_ptr().add(j + 2)),
                        vld1_f32(row.as_ptr().add(j)),
                    ),
                    vsub_f32(
                        vld1_f32(below.as_ptr().add(j + 1)),
                        vld1_f32(above.as_ptr().add(j + 1)),
                    ),
                    vld1_f32(weights.as_ptr().add(j)),
                )
            };
            add(
                &mut sums,
                terms(
                    vcvt_f64_f32(tgx),
                    vcvt_f64_f32(tgy),
                    vcvt_f64_f32(m),
                    px_low,
                    py,
                ),
            );
            j += 2;
        }
        for j in j..win_w {
            // The scalar loop's pixel (`subpix.rs`).
            let m = f64::from(weights[j]);
            let tgx = f64::from(row[j + 2] - row[j]);
            let tgy = f64::from(below[j + 1] - above[j + 1]);
            let (gxx, gxy, gyy) = (tgx * tgx * m, tgx * tgy * m, tgy * tgy * m);
            let px = j as f64 - hw_f;
            let t = [gxx, gxy, gyy, gxx * px + gxy * py_s, gxy * px + gyy * py_s];
            for (sum, term) in sums.iter_mut().zip(t) {
                *sum += term;
            }
        }
    }
    sums
}

/// Adds two pixels' terms to `sums`, the low lane's first.
#[inline]
#[target_feature(enable = "neon")]
fn add(sums: &mut [f64; 5], terms: [float64x2_t; 5]) {
    for (sum, term) in sums.iter_mut().zip(terms) {
        *sum += vgetq_lane_f64::<0>(term);
    }
    for (sum, term) in sums.iter_mut().zip(terms) {
        *sum += vgetq_lane_f64::<1>(term);
    }
}

/// One pixel pair's terms: `gxx`, `gxy`, `gyy`, `gxx px + gxy py` and
/// `gxy px + gyy py`, each product in the scalar order.
#[inline]
#[target_feature(enable = "neon")]
fn terms(
    tgx: float64x2_t,
    tgy: float64x2_t,
    m: float64x2_t,
    px: float64x2_t,
    py: float64x2_t,
) -> [float64x2_t; 5] {
    let gxx = vmulq_f64(vmulq_f64(tgx, tgx), m);
    let gxy = vmulq_f64(vmulq_f64(tgx, tgy), m);
    let gyy = vmulq_f64(vmulq_f64(tgy, tgy), m);
    [
        gxx,
        gxy,
        gyy,
        vaddq_f64(vmulq_f64(gxx, px), vmulq_f64(gxy, py)),
        vaddq_f64(vmulq_f64(gxy, px), vmulq_f64(gyy, py)),
    ]
}

#[cfg(test)]
mod tests {
    use super::scalar;
    use alloc::vec::Vec;

    /// The NEON patch rows equal the scalar rows bit for bit over random
    /// rows, sub-pixel offsets and window widths (every tail, and rows too
    /// short for the byte loads).
    #[test]
    fn neon_patch_rows_match_scalar() {
        crate::accel::conform(
            "eidos.features.corner_subpix",
            daedalus_accel::Backend::Neon64,
            || {
                let mut state = 3u64;
                let mut next = || {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    state
                };
                for win in 1..40usize {
                    for extra in [1usize, 2, 8, 30] {
                        let row: Vec<u8> = (0..win + extra).map(|_| next() as u8).collect();
                        let below: Vec<u8> = (0..win + extra).map(|_| next() as u8).collect();
                        let a = ((next() % 10_000) as f32 / 10_000.0).max(0.0001);
                        let b = (next() % 10_000) as f32 / 10_000.0;
                        let weights = (a * (1.0 - b), a * b, (1.0 - f64::from(a)) / f64::from(a));
                        let first =
                            (1.0 - a) * ((1.0 - b) * f32::from(row[0]) + b * f32::from(below[0]));
                        let (mut want, mut got) = (alloc::vec![0f32; win], alloc::vec![0f32; win]);
                        scalar::sub_pix_row_from(&row, &below, weights, first, 0, &mut want);
                        super::sub_pix_row(&row, &below, weights, first, &mut got);
                        let bits = |v: &[f32]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
                        assert_eq!(bits(&got), bits(&want), "win {win} extra {extra}");
                    }
                }
            },
        );
    }

    /// The NEON gradient sums equal the scalar loop's bit for bit over
    /// random patches and weights, every window width's tail included.
    #[test]
    fn neon_gradient_sums_match_scalar() {
        crate::accel::conform(
            "eidos.features.corner_subpix",
            daedalus_accel::Backend::Neon64,
            || {
                let mut state = 5u64;
                let mut next = || {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    state
                };
                for hw in 1..9usize {
                    for hh in [1usize, 2, 5] {
                        let (win_w, win_h) = (2 * hw + 1, 2 * hh + 1);
                        let patch: Vec<f32> = (0..(win_w + 2) * (win_h + 2))
                            .map(|_| (next() % 25_500) as f32 / 100.0)
                            .collect();
                        let weights: Vec<f32> = (0..win_w * win_h)
                            .map(|_| (next() % 10_000) as f32 / 10_000.0)
                            .collect();
                        let want =
                            scalar::gradient_sums(&patch, &weights, (win_w, win_h), (hw, hh));
                        let got = super::gradient_sums(&patch, &weights, (win_w, win_h), (hw, hh));
                        assert_eq!(
                            got.map(f64::to_bits),
                            want.map(f64::to_bits),
                            "hw {hw} hh {hh}"
                        );
                    }
                }
            },
        );
    }
}
