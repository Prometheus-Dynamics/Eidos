#![allow(unsafe_code)]
#![cfg_attr(target_arch = "arm", allow(unsafe_op_in_unsafe_fn))]
//! NEON window kernels of the sparse Lucas-Kanade tracker. The arithmetic is
//! the scalar kernels' (`scalar.rs`) lane for lane: 14-bit weights in 16-bit
//! lanes, widening multiply-accumulates, and rounding narrowing shifts, so
//! the results are bit-identical. A window row is covered by eight-lane
//! chunks; the last chunk of a row overlaps the one before (interpolations
//! store the same values twice), and sums run over the flat buffers with
//! their own tail.
//!
//! The window kernels serve every core class. A chunk's four taps go through
//! two independent two-term multiply-accumulate chains joined by one add,
//! two chunks a step with all their loads issued first, and the Gram, dot
//! and absolute sums run two accumulator sets. They began as the in-order
//! (Cortex-A53/A55) variants and replaced the one-chain, one-chunk defaults
//! when llvm-mca (2026-11-11, cycles per chunk) found them as fast or
//! faster on every class: pixel interpolation A55 28-35.5 -> 18.5-24.5, A76
//! 9.6-12.1 -> 8.3-9.3; derivative interpolation A55 11-15 -> 6.1-9.25, A76
//! 2.8-4.3 -> 2.3-2.6; residuals A55 19.7-22.3 -> 13.3-16.3, A76 6.7-8.1 ->
//! 5.7-6.4; Gram A55 7.0 -> 6.25, A76 3.02 both; dot2 A55 5.0 -> 4.0, A76
//! 1.68 -> 1.51; absolute sum A55 10.0 -> 6.5, A76 5.03 -> 2.03 (A53 tracks
//! the A55; docs/accel/core-classes.md).

#[cfg(target_arch = "aarch64")]
use core::arch::aarch64::{
    int16x4_t, int16x8_t, int32x4_t, vabsq_s16, vadd_s16, vaddl_u8, vaddq_s16, vaddq_s32, vaddq_u8,
    vaddq_u16, vaddq_u32, vaddvq_s64, vaddvq_u32, vand_s16, vandq_s16, vcombine_s16, vcombine_u8,
    vdup_n_s16, vdupq_n_s16, vdupq_n_s32, vdupq_n_s64, vdupq_n_u8, vdupq_n_u16, vdupq_n_u32,
    vext_s16, vextq_s16, vget_high_s16, vget_high_u8, vget_low_s16, vget_low_u8, vld1_s16, vld1_u8,
    vld1q_s16, vld1q_u8, vld1q_u8_x4, vld2q_u8, vmlal_s16, vmovl_u8, vmul_s16, vmull_s16,
    vmulq_s16, vpadalq_s32, vpaddlq_u16, vqtbl4q_u8, vreinterpretq_s16_u8, vreinterpretq_s16_u16,
    vreinterpretq_u16_s16, vrshrn_n_s32, vshrn_n_u16, vst1_s16, vst1q_s16, vst1q_u8, vsub_s16,
    vsubq_s16,
};
#[cfg(target_arch = "arm")]
use eidos_frame::armv7::neon::{
    int16x4_t, int16x8_t, int32x4_t, vabsq_s16, vaddl_u8, vaddq_s16, vaddq_s32, vaddq_u8,
    vaddq_u16, vaddq_u32, vaddvq_s64, vaddvq_u32, vandq_s16, vcombine_s16, vcombine_u8, vdup_n_s16,
    vdupq_n_s16, vdupq_n_s32, vdupq_n_s64, vdupq_n_u8, vdupq_n_u16, vdupq_n_u32, vget_high_s16,
    vget_high_u8, vget_low_s16, vget_low_u8, vld1_u8, vld1q_s16, vld1q_u8, vld1q_u8_x4, vld2q_u8,
    vmlal_s16, vmovl_u8, vmull_s16, vmulq_s16, vpadalq_s32, vpaddlq_u16, vqtbl4q_u8,
    vreinterpretq_s16_u8, vreinterpretq_s16_u16, vreinterpretq_u16_s16, vrshrn_n_s32, vshrn_n_u16,
    vst1q_s16, vst1q_u8, vsubq_s16,
};

/// Whether NEON is usable on the running core (architectural on AArch64;
/// runtime `AT_HWCAP` probe on 32-bit ARM Linux).
#[inline(always)]
fn available() -> bool {
    #[cfg(target_arch = "aarch64")]
    {
        true
    }
    #[cfg(target_arch = "arm")]
    {
        eidos_frame::armv7::available()
    }
}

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
    #[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
    #[inline]
    pub(super) unsafe fn new(w: Bilinear) -> Self {
        Self {
            w00: vdup_n_s16(w.w00 as i16),
            w01: vdup_n_s16(w.w01 as i16),
            w10: vdup_n_s16(w.w10 as i16),
            w11: vdup_n_s16(w.w11 as i16),
        }
    }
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

/// The four taps of a chunk, each widened to 16-bit lanes.
type Tap4 = [int16x8_t; 4];

/// The chunk's weighted sums as two halves of four 32-bit lanes: taps `a, b`
/// and `c, d` accumulate in separate chains, added at the end.
#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
#[inline]
unsafe fn weighted(t4: &Tap4, t: &Taps) -> (int32x4_t, int32x4_t) {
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
#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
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
#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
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

#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
#[inline]
unsafe fn narrow<const SHIFT: i32>(sums: (int32x4_t, int32x4_t)) -> int16x8_t {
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

#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
#[inline]
unsafe fn load_row_u8_12(p: *const u8) -> (int16x8_t, int16x4_t) {
    // SAFETY: caller guarantees 12 readable bytes at `p`.
    unsafe {
        let lo = vreinterpretq_s16_u16(vmovl_u8(vld1_u8(p)));
        let hi = vget_high_s16(vreinterpretq_s16_u16(vmovl_u8(vld1_u8(p.add(4)))));
        (lo, hi)
    }
}

#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
#[inline]
unsafe fn weighted4(a: int16x4_t, b: int16x4_t, c: int16x4_t, d: int16x4_t, t: &Taps) -> int32x4_t {
    vaddq_s32(
        vmlal_s16(vmull_s16(a, t.w00), b, t.w01),
        vmlal_s16(vmull_s16(c, t.w10), d, t.w11),
    )
}

/// Fused single-pass 11x11 window preparation for interior lazy-derivative
/// windows: loads each of the 14 source rows once, computes Scharr derivatives,
/// bilinearly interpolates `values`, `dx`, and `dy` into `out_*` (121 elements),
/// and accumulates exact `(xx, xy, yy)` Gram sums in registers without touching
/// intermediate tile buffers.
#[cfg(target_arch = "aarch64")]
#[allow(clippy::too_many_arguments)]
pub(super) fn prepare_window_11(
    src: &[u8],
    stride: usize,
    origin: usize,
    w: Bilinear,
    out_values: &mut [i16],
    out_dx: &mut [i16],
    out_dy: &mut [i16],
) -> (i64, i64, i64) {
    assert!(origin + 13 * stride + 14 <= src.len());
    assert!(out_values.len() >= 121 && out_dx.len() >= 121 && out_dy.len() >= 121);
    // SAFETY: NEON is AArch64 baseline; bounds verified above.
    unsafe { prepare_window_11_neon(src, stride, origin, w, out_values, out_dx, out_dy) }
}

#[cfg(target_arch = "aarch64")]
#[allow(clippy::too_many_arguments)]
#[target_feature(enable = "neon")]
unsafe fn prepare_window_11_neon(
    src: &[u8],
    stride: usize,
    origin: usize,
    w: Bilinear,
    out_values: &mut [i16],
    out_dx: &mut [i16],
    out_dy: &mut [i16],
) -> (i64, i64, i64) {
    let taps = unsafe { Taps::new(w) };
    let sp = src.as_ptr();
    let vp = out_values.as_mut_ptr();
    let xp = out_dx.as_mut_ptr();
    let yp = out_dy.as_mut_ptr();
    let (three, ten) = (vdupq_n_s16(3), vdupq_n_s16(10));
    let (three4, ten4) = (vdup_n_s16(3), vdup_n_s16(10));
    let mask_hi3: [i16; 4] = [0, -1, -1, -1];
    let mask3 = unsafe { vld1_s16(mask_hi3.as_ptr()) };

    let load14 = |row_idx: usize| -> (int16x8_t, int16x8_t) {
        // SAFETY: `row_idx <= 13`, `origin + 13 * stride + 14 <= src.len()`.
        unsafe {
            let p = sp.add(origin + row_idx * stride);
            let lo = vreinterpretq_s16_u16(vmovl_u8(vld1_u8(p)));
            let hi = vreinterpretq_s16_u16(vmovl_u8(vld1_u8(p.add(6))));
            (lo, hi)
        }
    };

    let (mut a_lo, mut a_hi) = load14(0);
    let (mut m_lo, mut m_hi) = load14(1);

    let (mut prev_p_lo, mut prev_p_hi) = (vdupq_n_s16(0), vdup_n_s16(0));
    let (mut prev_dx_lo, mut prev_dx_hi) = (vdupq_n_s16(0), vdup_n_s16(0));
    let (mut prev_dy_lo, mut prev_dy_hi) = (vdupq_n_s16(0), vdup_n_s16(0));

    let (mut gxx_lo, mut gxx_hi, mut gxx_t) = (vdupq_n_s32(0), vdupq_n_s32(0), vdupq_n_s32(0));
    let (mut gxy_lo, mut gxy_hi, mut gxy_t) = (vdupq_n_s32(0), vdupq_n_s32(0), vdupq_n_s32(0));
    let (mut gyy_lo, mut gyy_hi, mut gyy_t) = (vdupq_n_s32(0), vdupq_n_s32(0), vdupq_n_s32(0));

    for r in 0..12usize {
        let (b_lo, b_hi) = load14(r + 2);
        // Vertical Scharr on cols 0..8 and 6..14.
        let s_lo = vaddq_s16(
            vmulq_s16(vaddq_s16(a_lo, b_lo), three),
            vmulq_s16(m_lo, ten),
        );
        let s_hi = vaddq_s16(
            vmulq_s16(vaddq_s16(a_hi, b_hi), three),
            vmulq_s16(m_hi, ten),
        );
        let d_lo = vsubq_s16(b_lo, a_lo);
        let d_hi = vsubq_s16(b_hi, a_hi);

        // Horizontal Scharr for cols 1..13 -> (lo8 = 1..9, hi4 = 9..13).
        let s_8_13 = vextq_s16::<2>(s_hi, s_hi);
        let d_8_13 = vextq_s16::<2>(d_hi, d_hi);
        let dx_lo = vsubq_s16(vextq_s16::<2>(s_lo, s_8_13), s_lo);
        let dy_lo = vaddq_s16(
            vmulq_s16(vaddq_s16(d_lo, vextq_s16::<2>(d_lo, d_8_13)), three),
            vmulq_s16(vextq_s16::<1>(d_lo, d_8_13), ten),
        );
        let dx_hi = vsub_s16(vget_high_s16(s_hi), vget_low_s16(s_8_13));
        let d_8_11 = vget_low_s16(d_8_13);
        let d_10_13 = vget_high_s16(d_hi);
        let d_9_12 = vext_s16::<3>(vget_low_s16(d_hi), d_10_13);
        let dy_hi = vadd_s16(
            vmul_s16(vadd_s16(d_8_11, d_10_13), three4),
            vmul_s16(d_9_12, ten4),
        );

        // Pixel taps for row `r` (cols 1..13 of `m`).
        let m_8_13 = vextq_s16::<2>(m_hi, m_hi);
        let p_lo = vextq_s16::<1>(m_lo, m_8_13);
        let p_hi = vext_s16::<3>(vget_low_s16(m_hi), vget_high_s16(m_hi));

        if r > 0 {
            let base = (r - 1) * 11;
            // Interpolate `values` (shift 9).
            let p0_1 = vextq_s16::<1>(prev_p_lo, vcombine_s16(prev_p_hi, prev_p_hi));
            let p1_1 = vextq_s16::<1>(p_lo, vcombine_s16(p_hi, p_hi));
            let pv0_7 = unsafe { narrow::<9>(weighted(&[prev_p_lo, p0_1, p_lo, p1_1], &taps)) };
            let pv8_11 = vrshrn_n_s32::<9>(unsafe {
                weighted4(
                    prev_p_hi,
                    vext_s16::<1>(prev_p_hi, prev_p_hi),
                    p_hi,
                    vext_s16::<1>(p_hi, p_hi),
                    &taps,
                )
            });
            // Interpolate `dx` (shift 14).
            let x0_1 = vextq_s16::<1>(prev_dx_lo, vcombine_s16(prev_dx_hi, prev_dx_hi));
            let x1_1 = vextq_s16::<1>(dx_lo, vcombine_s16(dx_hi, dx_hi));
            let xv0_7 = unsafe { narrow::<14>(weighted(&[prev_dx_lo, x0_1, dx_lo, x1_1], &taps)) };
            let xv8_11 = vrshrn_n_s32::<14>(unsafe {
                weighted4(
                    prev_dx_hi,
                    vext_s16::<1>(prev_dx_hi, prev_dx_hi),
                    dx_hi,
                    vext_s16::<1>(dx_hi, dx_hi),
                    &taps,
                )
            });
            let xv7_10 = vext_s16::<3>(vget_high_s16(xv0_7), xv8_11);
            // Interpolate `dy` (shift 14).
            let y0_1 = vextq_s16::<1>(prev_dy_lo, vcombine_s16(prev_dy_hi, prev_dy_hi));
            let y1_1 = vextq_s16::<1>(dy_lo, vcombine_s16(dy_hi, dy_hi));
            let yv0_7 = unsafe { narrow::<14>(weighted(&[prev_dy_lo, y0_1, dy_lo, y1_1], &taps)) };
            let yv8_11 = vrshrn_n_s32::<14>(unsafe {
                weighted4(
                    prev_dy_hi,
                    vext_s16::<1>(prev_dy_hi, prev_dy_hi),
                    dy_hi,
                    vext_s16::<1>(dy_hi, dy_hi),
                    &taps,
                )
            });
            let yv7_10 = vext_s16::<3>(vget_high_s16(yv0_7), yv8_11);

            // SAFETY: `base + 11 <= 121` in all three output slices.
            unsafe {
                vst1q_s16(vp.add(base), pv0_7);
                vst1_s16(
                    vp.add(base + 7),
                    vext_s16::<3>(vget_high_s16(pv0_7), pv8_11),
                );
                vst1q_s16(xp.add(base), xv0_7);
                vst1_s16(xp.add(base + 7), xv7_10);
                vst1q_s16(yp.add(base), yv0_7);
                vst1_s16(yp.add(base + 7), yv7_10);
            }

            // Accumulate Gram sums in registers (exact: 11 * 8160^2 < 2^31).
            let (xl, xh) = (vget_low_s16(xv0_7), vget_high_s16(xv0_7));
            let (yl, yh) = (vget_low_s16(yv0_7), vget_high_s16(yv0_7));
            gxx_lo = vmlal_s16(gxx_lo, xl, xl);
            gxx_hi = vmlal_s16(gxx_hi, xh, xh);
            gxy_lo = vmlal_s16(gxy_lo, xl, yl);
            gxy_hi = vmlal_s16(gxy_hi, xh, yh);
            gyy_lo = vmlal_s16(gyy_lo, yl, yl);
            gyy_hi = vmlal_s16(gyy_hi, yh, yh);

            let xt = vand_s16(xv7_10, mask3);
            let yt = vand_s16(yv7_10, mask3);
            gxx_t = vmlal_s16(gxx_t, xt, xt);
            gxy_t = vmlal_s16(gxy_t, xt, yt);
            gyy_t = vmlal_s16(gyy_t, yt, yt);
        }

        prev_p_lo = p_lo;
        prev_p_hi = p_hi;
        prev_dx_lo = dx_lo;
        prev_dx_hi = dx_hi;
        prev_dy_lo = dy_lo;
        prev_dy_hi = dy_hi;
        a_lo = m_lo;
        a_hi = m_hi;
        m_lo = b_lo;
        m_hi = b_hi;
    }

    let txx = vpadalq_s32(
        vpadalq_s32(vpadalq_s32(vdupq_n_s64(0), gxx_lo), gxx_hi),
        gxx_t,
    );
    let txy = vpadalq_s32(
        vpadalq_s32(vpadalq_s32(vdupq_n_s64(0), gxy_lo), gxy_hi),
        gxy_t,
    );
    let tyy = vpadalq_s32(
        vpadalq_s32(vpadalq_s32(vdupq_n_s64(0), gyy_lo), gyy_hi),
        gyy_t,
    );
    (vaddvq_s64(txx), vaddvq_s64(txy), vaddvq_s64(tyy))
}

/// Fused single-pass `sample_prev_patch` for interior 15x15 windows (`radius = 7`):
/// computes Scharr derivatives on the fly from `src` (18x18 pixel footprint at `origin`),
/// bilinearly interpolates `values`, `dx`, and `dy` into 225-element patch slices,
/// and accumulates exact `(xx, xy, yy)` Gram sums in registers without touching
/// intermediate tile buffers.
#[cfg(target_arch = "aarch64")]
#[allow(clippy::too_many_arguments)]
pub(super) fn prepare_window_15(
    src: &[u8],
    stride: usize,
    origin: usize,
    w: Bilinear,
    out_values: &mut [i16],
    out_dx: &mut [i16],
    out_dy: &mut [i16],
) -> (i64, i64, i64) {
    assert!(origin + 17 * stride + 18 <= src.len());
    assert!(out_values.len() >= 225 && out_dx.len() >= 225 && out_dy.len() >= 225);
    // SAFETY: NEON is AArch64 baseline; bounds verified above.
    unsafe { prepare_window_15_neon(src, stride, origin, w, out_values, out_dx, out_dy) }
}

#[cfg(target_arch = "aarch64")]
#[allow(clippy::too_many_arguments)]
#[target_feature(enable = "neon")]
unsafe fn prepare_window_15_neon(
    src: &[u8],
    stride: usize,
    origin: usize,
    w: Bilinear,
    out_values: &mut [i16],
    out_dx: &mut [i16],
    out_dy: &mut [i16],
) -> (i64, i64, i64) {
    let taps = unsafe { Taps::new(w) };
    let sp = src.as_ptr();
    let vp = out_values.as_mut_ptr();
    let xp = out_dx.as_mut_ptr();
    let yp = out_dy.as_mut_ptr();
    let (three, ten) = (vdupq_n_s16(3), vdupq_n_s16(10));
    let mask_lo7: [i16; 8] = [-1, -1, -1, -1, -1, -1, -1, 0];
    let mask7 = unsafe { vld1q_s16(mask_lo7.as_ptr()) };

    let load18 = |row_idx: usize| -> (int16x8_t, int16x8_t, int16x8_t) {
        // SAFETY: `row_idx <= 17`, `origin + 17 * stride + 18 <= src.len()`.
        unsafe {
            let p = sp.add(origin + row_idx * stride);
            let c0 = vreinterpretq_s16_u16(vmovl_u8(vld1_u8(p)));
            let c1 = vreinterpretq_s16_u16(vmovl_u8(vld1_u8(p.add(8))));
            let c2 = vreinterpretq_s16_u16(vmovl_u8(vld1_u8(p.add(10))));
            (c0, c1, c2)
        }
    };

    let (mut a0, mut a1, mut a2) = load18(0);
    let (mut m0, mut m1, mut m2) = load18(1);

    let (mut prev_p_lo, mut prev_p_hi) = (vdupq_n_s16(0), vdupq_n_s16(0));
    let (mut prev_dx_lo, mut prev_dx_hi) = (vdupq_n_s16(0), vdupq_n_s16(0));
    let (mut prev_dy_lo, mut prev_dy_hi) = (vdupq_n_s16(0), vdupq_n_s16(0));

    let (mut gxx0, mut gxx1, mut gxx2, mut gxx3) = (
        vdupq_n_s32(0),
        vdupq_n_s32(0),
        vdupq_n_s32(0),
        vdupq_n_s32(0),
    );
    let (mut gxy0, mut gxy1, mut gxy2, mut gxy3) = (
        vdupq_n_s32(0),
        vdupq_n_s32(0),
        vdupq_n_s32(0),
        vdupq_n_s32(0),
    );
    let (mut gyy0, mut gyy1, mut gyy2, mut gyy3) = (
        vdupq_n_s32(0),
        vdupq_n_s32(0),
        vdupq_n_s32(0),
        vdupq_n_s32(0),
    );

    for r in 0..16usize {
        let (b0, b1, b2) = load18(r + 2);
        // Vertical Scharr on cols 0..8, 8..16, and 10..18.
        let s0 = vaddq_s16(vmulq_s16(vaddq_s16(a0, b0), three), vmulq_s16(m0, ten));
        let s1 = vaddq_s16(vmulq_s16(vaddq_s16(a1, b1), three), vmulq_s16(m1, ten));
        let s2 = vaddq_s16(vmulq_s16(vaddq_s16(a2, b2), three), vmulq_s16(m2, ten));
        let d0 = vsubq_s16(b0, a0);
        let d1 = vsubq_s16(b1, a1);
        let d2 = vsubq_s16(b2, a2);

        // Horizontal Scharr for cols 1..17 -> lo = 1..9, hi = 9..17.
        let dx_lo = vsubq_s16(vextq_s16::<2>(s0, s1), s0);
        let dy_lo = vaddq_s16(
            vmulq_s16(vaddq_s16(d0, vextq_s16::<2>(d0, d1)), three),
            vmulq_s16(vextq_s16::<1>(d0, d1), ten),
        );
        let dx_hi = vsubq_s16(s2, s1);
        let d_9_17 = vextq_s16::<1>(d1, vextq_s16::<6>(d2, d2));
        let dy_hi = vaddq_s16(vmulq_s16(vaddq_s16(d1, d2), three), vmulq_s16(d_9_17, ten));

        // Pixel taps for row `r` (cols 1..17 of `m`).
        let p_lo = vextq_s16::<1>(m0, m1);
        let p_hi = vextq_s16::<1>(m1, vextq_s16::<6>(m2, m2));

        if r > 0 {
            let base = (r - 1) * 15;
            // Interpolate `values` (shift 9).
            let p0_1 = vextq_s16::<1>(prev_p_lo, prev_p_hi);
            let p1_1 = vextq_s16::<1>(p_lo, p_hi);
            let pv0_7 = unsafe { narrow::<9>(weighted(&[prev_p_lo, p0_1, p_lo, p1_1], &taps)) };
            let pv8_15 = unsafe {
                narrow::<9>(weighted(
                    &[
                        prev_p_hi,
                        vextq_s16::<1>(prev_p_hi, prev_p_hi),
                        p_hi,
                        vextq_s16::<1>(p_hi, p_hi),
                    ],
                    &taps,
                ))
            };
            // Interpolate `dx` (shift 14).
            let x0_1 = vextq_s16::<1>(prev_dx_lo, prev_dx_hi);
            let x1_1 = vextq_s16::<1>(dx_lo, dx_hi);
            let xv0_7 = unsafe { narrow::<14>(weighted(&[prev_dx_lo, x0_1, dx_lo, x1_1], &taps)) };
            let xv8_15 = unsafe {
                narrow::<14>(weighted(
                    &[
                        prev_dx_hi,
                        vextq_s16::<1>(prev_dx_hi, prev_dx_hi),
                        dx_hi,
                        vextq_s16::<1>(dx_hi, dx_hi),
                    ],
                    &taps,
                ))
            };
            // Interpolate `dy` (shift 14).
            let y0_1 = vextq_s16::<1>(prev_dy_lo, prev_dy_hi);
            let y1_1 = vextq_s16::<1>(dy_lo, dy_hi);
            let yv0_7 = unsafe { narrow::<14>(weighted(&[prev_dy_lo, y0_1, dy_lo, y1_1], &taps)) };
            let yv8_15 = unsafe {
                narrow::<14>(weighted(
                    &[
                        prev_dy_hi,
                        vextq_s16::<1>(prev_dy_hi, prev_dy_hi),
                        dy_hi,
                        vextq_s16::<1>(dy_hi, dy_hi),
                    ],
                    &taps,
                ))
            };

            // SAFETY: `base + 15 <= 225` in all three output slices; overlapping store
            // at `base + 7` writes lanes `7..15` without crossing `base + 15`.
            unsafe {
                vst1q_s16(vp.add(base), pv0_7);
                vst1q_s16(vp.add(base + 7), vextq_s16::<7>(pv0_7, pv8_15));
                vst1q_s16(xp.add(base), xv0_7);
                vst1q_s16(xp.add(base + 7), vextq_s16::<7>(xv0_7, xv8_15));
                vst1q_s16(yp.add(base), yv0_7);
                vst1q_s16(yp.add(base + 7), vextq_s16::<7>(yv0_7, yv8_15));
            }

            // Accumulate Gram sums in registers (exact: 15 * 8160^2 < 2^31).
            let (xl0, xh0) = (vget_low_s16(xv0_7), vget_high_s16(xv0_7));
            let (yl0, yh0) = (vget_low_s16(yv0_7), vget_high_s16(yv0_7));
            gxx0 = vmlal_s16(gxx0, xl0, xl0);
            gxx1 = vmlal_s16(gxx1, xh0, xh0);
            gxy0 = vmlal_s16(gxy0, xl0, yl0);
            gxy1 = vmlal_s16(gxy1, xh0, yh0);
            gyy0 = vmlal_s16(gyy0, yl0, yl0);
            gyy1 = vmlal_s16(gyy1, yh0, yh0);

            let xm = vandq_s16(xv8_15, mask7);
            let ym = vandq_s16(yv8_15, mask7);
            let (xl1, xh1) = (vget_low_s16(xm), vget_high_s16(xm));
            let (yl1, yh1) = (vget_low_s16(ym), vget_high_s16(ym));
            gxx2 = vmlal_s16(gxx2, xl1, xl1);
            gxx3 = vmlal_s16(gxx3, xh1, xh1);
            gxy2 = vmlal_s16(gxy2, xl1, yl1);
            gxy3 = vmlal_s16(gxy3, xh1, yh1);
            gyy2 = vmlal_s16(gyy2, yl1, yl1);
            gyy3 = vmlal_s16(gyy3, yh1, yh1);
        }

        prev_p_lo = p_lo;
        prev_p_hi = p_hi;
        prev_dx_lo = dx_lo;
        prev_dx_hi = dx_hi;
        prev_dy_lo = dy_lo;
        prev_dy_hi = dy_hi;
        a0 = m0;
        a1 = m1;
        a2 = m2;
        m0 = b0;
        m1 = b1;
        m2 = b2;
    }

    let txx = vpadalq_s32(
        vpadalq_s32(vpadalq_s32(vpadalq_s32(vdupq_n_s64(0), gxx0), gxx1), gxx2),
        gxx3,
    );
    let txy = vpadalq_s32(
        vpadalq_s32(vpadalq_s32(vpadalq_s32(vdupq_n_s64(0), gxy0), gxy1), gxy2),
        gxy3,
    );
    let tyy = vpadalq_s32(
        vpadalq_s32(vpadalq_s32(vpadalq_s32(vdupq_n_s64(0), gyy0), gyy1), gyy2),
        gyy3,
    );
    (vaddvq_s64(txx), vaddvq_s64(txy), vaddvq_s64(tyy))
}

/// Fused single-pass AArch64 NEON window preparation for `size == 21` (`24x24`
/// pixel footprint at `origin = (y0 - 1) * stride + (x0 - 1)`).
#[cfg(target_arch = "aarch64")]
#[allow(clippy::too_many_arguments)]
pub(super) fn prepare_window_21(
    src: &[u8],
    stride: usize,
    origin: usize,
    w: Bilinear,
    out_values: &mut [i16],
    out_dx: &mut [i16],
    out_dy: &mut [i16],
) -> (i64, i64, i64) {
    assert!(origin + 23 * stride + 24 <= src.len());
    assert!(out_values.len() >= 441 && out_dx.len() >= 441 && out_dy.len() >= 441);
    // SAFETY: NEON is AArch64 baseline; bounds verified above.
    unsafe { prepare_window_21_neon(src, stride, origin, w, out_values, out_dx, out_dy) }
}

#[cfg(target_arch = "aarch64")]
#[allow(clippy::too_many_arguments)]
#[target_feature(enable = "neon")]
unsafe fn prepare_window_21_neon(
    src: &[u8],
    stride: usize,
    origin: usize,
    w: Bilinear,
    out_values: &mut [i16],
    out_dx: &mut [i16],
    out_dy: &mut [i16],
) -> (i64, i64, i64) {
    let taps = unsafe { Taps::new(w) };
    let sp = src.as_ptr();
    let vp = out_values.as_mut_ptr();
    let xp = out_dx.as_mut_ptr();
    let yp = out_dy.as_mut_ptr();
    let (three, ten) = (vdupq_n_s16(3), vdupq_n_s16(10));
    let mask_lo5: [i16; 8] = [-1, -1, -1, -1, -1, 0, 0, 0];
    let mask5 = unsafe { vld1q_s16(mask_lo5.as_ptr()) };

    let load24 = |row_idx: usize| -> (int16x8_t, int16x8_t, int16x8_t) {
        // SAFETY: `row_idx <= 23`, `origin + 23 * stride + 24 <= src.len()`.
        unsafe {
            let p = sp.add(origin + row_idx * stride);
            let c0 = vreinterpretq_s16_u16(vmovl_u8(vld1_u8(p)));
            let c1 = vreinterpretq_s16_u16(vmovl_u8(vld1_u8(p.add(8))));
            let c2 = vreinterpretq_s16_u16(vmovl_u8(vld1_u8(p.add(16))));
            (c0, c1, c2)
        }
    };

    let (mut a0, mut a1, mut a2) = load24(0);
    let (mut m0, mut m1, mut m2) = load24(1);

    let z = vdupq_n_s16(0);
    let (mut prev_p0, mut prev_p1, mut prev_p2) = (z, z, z);
    let (mut prev_dx0, mut prev_dx1, mut prev_dx2) = (z, z, z);
    let (mut prev_dy0, mut prev_dy1, mut prev_dy2) = (z, z, z);

    let z32 = vdupq_n_s32(0);
    let (mut gxx0, mut gxx1, mut gxx2, mut gxx3) = (z32, z32, z32, z32);
    let (mut gxy0, mut gxy1, mut gxy2, mut gxy3) = (z32, z32, z32, z32);
    let (mut gyy0, mut gyy1, mut gyy2, mut gyy3) = (z32, z32, z32, z32);
    let (mut gxx4, mut gxx5) = (z32, z32);
    let (mut gxy4, mut gxy5) = (z32, z32);
    let (mut gyy4, mut gyy5) = (z32, z32);

    for r in 0..22usize {
        let (b0, b1, b2) = load24(r + 2);
        // Vertical Scharr on cols 0..8, 8..16, 16..24.
        let s0 = vaddq_s16(vmulq_s16(vaddq_s16(a0, b0), three), vmulq_s16(m0, ten));
        let s1 = vaddq_s16(vmulq_s16(vaddq_s16(a1, b1), three), vmulq_s16(m1, ten));
        let s2 = vaddq_s16(vmulq_s16(vaddq_s16(a2, b2), three), vmulq_s16(m2, ten));
        let d0 = vsubq_s16(b0, a0);
        let d1 = vsubq_s16(b1, a1);
        let d2 = vsubq_s16(b2, a2);

        // Horizontal Scharr for tap cols 1..9 (`dx0`), 9..17 (`dx1`), 17..23 (`dx2`, lanes 0..6 valid).
        let dx0 = vsubq_s16(vextq_s16::<2>(s0, s1), s0);
        let dx1 = vsubq_s16(vextq_s16::<2>(s1, s2), s1);
        let dx2 = vsubq_s16(vextq_s16::<2>(s2, s2), s2);

        let dy0 = vaddq_s16(
            vmulq_s16(vaddq_s16(d0, vextq_s16::<2>(d0, d1)), three),
            vmulq_s16(vextq_s16::<1>(d0, d1), ten),
        );
        let dy1 = vaddq_s16(
            vmulq_s16(vaddq_s16(d1, vextq_s16::<2>(d1, d2)), three),
            vmulq_s16(vextq_s16::<1>(d1, d2), ten),
        );
        let dy2 = vaddq_s16(
            vmulq_s16(vaddq_s16(d2, vextq_s16::<2>(d2, d2)), three),
            vmulq_s16(vextq_s16::<1>(d2, d2), ten),
        );

        // Pixel taps for row `r` (cols 1..9, 9..17, 17..23 of `m`).
        let p0 = vextq_s16::<1>(m0, m1);
        let p1 = vextq_s16::<1>(m1, m2);
        let p2 = vextq_s16::<1>(m2, m2);

        if r > 0 {
            let base = (r - 1) * 21;
            // Interpolate `values` (shift 9).
            let p0_1 = vextq_s16::<1>(prev_p0, prev_p1);
            let p1_1 = vextq_s16::<1>(prev_p1, prev_p2);
            let p2_1 = vextq_s16::<1>(prev_p2, prev_p2);
            let q0_1 = vextq_s16::<1>(p0, p1);
            let q1_1 = vextq_s16::<1>(p1, p2);
            let q2_1 = vextq_s16::<1>(p2, p2);
            let pv0 = unsafe { narrow::<9>(weighted(&[prev_p0, p0_1, p0, q0_1], &taps)) };
            let pv1 = unsafe { narrow::<9>(weighted(&[prev_p1, p1_1, p1, q1_1], &taps)) };
            let pv2 = unsafe { narrow::<9>(weighted(&[prev_p2, p2_1, p2, q2_1], &taps)) };

            // Interpolate `dx` (shift 14).
            let x0_1 = vextq_s16::<1>(prev_dx0, prev_dx1);
            let x1_1 = vextq_s16::<1>(prev_dx1, prev_dx2);
            let x2_1 = vextq_s16::<1>(prev_dx2, prev_dx2);
            let cx0_1 = vextq_s16::<1>(dx0, dx1);
            let cx1_1 = vextq_s16::<1>(dx1, dx2);
            let cx2_1 = vextq_s16::<1>(dx2, dx2);
            let xv0 = unsafe { narrow::<14>(weighted(&[prev_dx0, x0_1, dx0, cx0_1], &taps)) };
            let xv1 = unsafe { narrow::<14>(weighted(&[prev_dx1, x1_1, dx1, cx1_1], &taps)) };
            let xv2 = unsafe { narrow::<14>(weighted(&[prev_dx2, x2_1, dx2, cx2_1], &taps)) };

            // Interpolate `dy` (shift 14).
            let y0_1 = vextq_s16::<1>(prev_dy0, prev_dy1);
            let y1_1 = vextq_s16::<1>(prev_dy1, prev_dy2);
            let y2_1 = vextq_s16::<1>(prev_dy2, prev_dy2);
            let cy0_1 = vextq_s16::<1>(dy0, dy1);
            let cy1_1 = vextq_s16::<1>(dy1, dy2);
            let cy2_1 = vextq_s16::<1>(dy2, dy2);
            let yv0 = unsafe { narrow::<14>(weighted(&[prev_dy0, y0_1, dy0, cy0_1], &taps)) };
            let yv1 = unsafe { narrow::<14>(weighted(&[prev_dy1, y1_1, dy1, cy1_1], &taps)) };
            let yv2 = unsafe { narrow::<14>(weighted(&[prev_dy2, y2_1, dy2, cy2_1], &taps)) };

            // SAFETY: `base + 21 <= 441` in all three output slices; overlapping store
            // at `base + 13` writes lanes `13..21` without crossing `base + 21`.
            unsafe {
                vst1q_s16(vp.add(base), pv0);
                vst1q_s16(vp.add(base + 8), pv1);
                vst1q_s16(vp.add(base + 13), vextq_s16::<5>(pv1, pv2));
                vst1q_s16(xp.add(base), xv0);
                vst1q_s16(xp.add(base + 8), xv1);
                vst1q_s16(xp.add(base + 13), vextq_s16::<5>(xv1, xv2));
                vst1q_s16(yp.add(base), yv0);
                vst1q_s16(yp.add(base + 8), yv1);
                vst1q_s16(yp.add(base + 13), vextq_s16::<5>(yv1, yv2));
            }

            // Accumulate Gram sums in registers (exact: 21 * 8160^2 = 1.40e9 < 2^31).
            let (xl0, xh0) = (vget_low_s16(xv0), vget_high_s16(xv0));
            let (yl0, yh0) = (vget_low_s16(yv0), vget_high_s16(yv0));
            gxx0 = vmlal_s16(gxx0, xl0, xl0);
            gxx1 = vmlal_s16(gxx1, xh0, xh0);
            gxy0 = vmlal_s16(gxy0, xl0, yl0);
            gxy1 = vmlal_s16(gxy1, xh0, yh0);
            gyy0 = vmlal_s16(gyy0, yl0, yl0);
            gyy1 = vmlal_s16(gyy1, yh0, yh0);

            let (xl1, xh1) = (vget_low_s16(xv1), vget_high_s16(xv1));
            let (yl1, yh1) = (vget_low_s16(yv1), vget_high_s16(yv1));
            gxx2 = vmlal_s16(gxx2, xl1, xl1);
            gxx3 = vmlal_s16(gxx3, xh1, xh1);
            gxy2 = vmlal_s16(gxy2, xl1, yl1);
            gxy3 = vmlal_s16(gxy3, xh1, yh1);
            gyy2 = vmlal_s16(gyy2, yl1, yl1);
            gyy3 = vmlal_s16(gyy3, yh1, yh1);

            let xm2 = vandq_s16(xv2, mask5);
            let ym2 = vandq_s16(yv2, mask5);
            let (xl2, xh2) = (vget_low_s16(xm2), vget_high_s16(xm2));
            let (yl2, yh2) = (vget_low_s16(ym2), vget_high_s16(ym2));
            gxx4 = vmlal_s16(gxx4, xl2, xl2);
            gxx5 = vmlal_s16(gxx5, xh2, xh2);
            gxy4 = vmlal_s16(gxy4, xl2, yl2);
            gxy5 = vmlal_s16(gxy5, xh2, yh2);
            gyy4 = vmlal_s16(gyy4, yl2, yl2);
            gyy5 = vmlal_s16(gyy5, yh2, yh2);
        }

        prev_p0 = p0;
        prev_p1 = p1;
        prev_p2 = p2;
        prev_dx0 = dx0;
        prev_dx1 = dx1;
        prev_dx2 = dx2;
        prev_dy0 = dy0;
        prev_dy1 = dy1;
        prev_dy2 = dy2;
        a0 = m0;
        a1 = m1;
        a2 = m2;
        m0 = b0;
        m1 = b1;
        m2 = b2;
    }

    let txx = vpadalq_s32(
        vpadalq_s32(
            vpadalq_s32(
                vpadalq_s32(vpadalq_s32(vpadalq_s32(vdupq_n_s64(0), gxx0), gxx1), gxx2),
                gxx3,
            ),
            gxx4,
        ),
        gxx5,
    );
    let txy = vpadalq_s32(
        vpadalq_s32(
            vpadalq_s32(
                vpadalq_s32(vpadalq_s32(vpadalq_s32(vdupq_n_s64(0), gxy0), gxy1), gxy2),
                gxy3,
            ),
            gxy4,
        ),
        gxy5,
    );
    let tyy = vpadalq_s32(
        vpadalq_s32(
            vpadalq_s32(
                vpadalq_s32(vpadalq_s32(vpadalq_s32(vdupq_n_s64(0), gyy0), gyy1), gyy2),
                gyy3,
            ),
            gyy4,
        ),
        gyy5,
    );
    (vaddvq_s64(txx), vaddvq_s64(txy), vaddvq_s64(tyy))
}

#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
unsafe fn interp_window_pixels_11_neon(
    src: &[u8],
    stride: usize,
    origin: usize,
    w: Bilinear,
    out: &mut [i16],
) {
    // SAFETY: NEON is AArch64 baseline; caller verified `check_window` for size 11 and `out.len() >= 121`.
    let taps = unsafe { Taps::new(w) };
    let sp = src.as_ptr();
    let op = out.as_mut_ptr();
    let (mut r0_lo, mut r0_hi) = unsafe { load_row_u8_12(sp.add(origin)) };
    for wy in 0..11usize {
        let (r1_lo, r1_hi) = unsafe { load_row_u8_12(sp.add(origin + (wy + 1) * stride)) };
        let r0_1 = vextq_s16::<1>(r0_lo, vcombine_s16(r0_hi, r0_hi));
        let r1_1 = vextq_s16::<1>(r1_lo, vcombine_s16(r1_hi, r1_hi));
        let v0_7 = unsafe { narrow::<9>(weighted(&[r0_lo, r0_1, r1_lo, r1_1], &taps)) };
        let q01 = vext_s16::<1>(r0_hi, r0_hi);
        let q11 = vext_s16::<1>(r1_hi, r1_hi);
        let v8_11 = vrshrn_n_s32::<9>(unsafe { weighted4(r0_hi, q01, r1_hi, q11, &taps) });
        let base = wy * 11;
        // SAFETY: `base + 11 <= 121 <= out.len()`.
        unsafe {
            vst1q_s16(op.add(base), v0_7);
            vst1_s16(op.add(base + 7), vext_s16::<3>(vget_high_s16(v0_7), v8_11));
        }
        r0_lo = r1_lo;
        r0_hi = r1_hi;
    }
}

#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
unsafe fn interp_window_planes_11_neon(
    src: &[i16],
    stride: usize,
    origin: usize,
    w: Bilinear,
    out: &mut [i16],
) {
    // SAFETY: NEON is AArch64 baseline; caller verified `check_window` for size 11 and `out.len() >= 121`.
    let taps = unsafe { Taps::new(w) };
    let sp = src.as_ptr();
    let op = out.as_mut_ptr();
    let (mut r0_lo, mut r0_hi) =
        unsafe { (vld1q_s16(sp.add(origin)), vld1_s16(sp.add(origin + 8))) };
    for wy in 0..11usize {
        let p1 = unsafe { sp.add(origin + (wy + 1) * stride) };
        let (r1_lo, r1_hi) = unsafe { (vld1q_s16(p1), vld1_s16(p1.add(8))) };
        let r0_1 = vextq_s16::<1>(r0_lo, vcombine_s16(r0_hi, r0_hi));
        let r1_1 = vextq_s16::<1>(r1_lo, vcombine_s16(r1_hi, r1_hi));
        let v0_7 = unsafe { narrow::<14>(weighted(&[r0_lo, r0_1, r1_lo, r1_1], &taps)) };
        let q01 = vext_s16::<1>(r0_hi, r0_hi);
        let q11 = vext_s16::<1>(r1_hi, r1_hi);
        let v8_11 = vrshrn_n_s32::<14>(unsafe { weighted4(r0_hi, q01, r1_hi, q11, &taps) });
        let base = wy * 11;
        // SAFETY: `base + 11 <= 121 <= out.len()`.
        unsafe {
            vst1q_s16(op.add(base), v0_7);
            vst1_s16(op.add(base + 7), vext_s16::<3>(vget_high_s16(v0_7), v8_11));
        }
        r0_lo = r1_lo;
        r0_hi = r1_hi;
    }
}

pub(super) fn interp_window_pixels(
    src: &[u8],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    out: &mut [i16],
) {
    if !available() || size < LANES {
        return scalar::interp_window_pixels(src, stride, origin, size, w, out);
    }
    check_window(src.len(), stride, origin, size);
    assert!(out.len() >= size * size, "one value per window pixel");
    #[cfg(target_arch = "aarch64")]
    if size == 11 {
        // SAFETY: NEON is AArch64 baseline; bounds verified above.
        unsafe { interp_window_pixels_11_neon(src, stride, origin, w, out) };
        return;
    }
    // SAFETY: NEON is part of the AArch64 baseline; `check_window` covers
    // every chunk's reads and `out` holds the `size * size` values.
    unsafe { interp_window_pixels_neon(src, stride, origin, size, w, out) }
}

#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
unsafe fn interp_window_pixels_neon(
    src: &[u8],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    out: &mut [i16],
) {
    // SAFETY: NEON was checked via `available()`.
    let taps = unsafe { Taps::new(w) };
    for wy in 0..size {
        let top = origin + wy * stride;
        let row = &mut out[wy * size..][..size];
        // SAFETY (both): as for `interp_window_pixels`.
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
    if !available() || size < LANES {
        return scalar::interp_window_planes(src, stride, origin, size, w, out);
    }
    check_window(src.len(), stride, origin, size);
    assert!(out.len() >= size * size, "one derivative per window pixel");
    #[cfg(target_arch = "aarch64")]
    if size == 11 {
        // SAFETY: NEON is AArch64 baseline; bounds verified above.
        unsafe { interp_window_planes_11_neon(src, stride, origin, w, out) };
        return;
    }
    // SAFETY: as for `interp_window_pixels`.
    unsafe { interp_window_planes_neon(src, stride, origin, size, w, out) }
}

#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
unsafe fn interp_window_planes_neon(
    src: &[i16],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    out: &mut [i16],
) {
    // SAFETY: NEON was checked via `available()`.
    let taps = unsafe { Taps::new(w) };
    for wy in 0..size {
        let top = origin + wy * stride;
        let row = &mut out[wy * size..][..size];
        // SAFETY (both): as for `interp_window_planes`.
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

#[cfg_attr(not(test), allow(dead_code))]
pub(super) fn difference_window(
    src: &[u8],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    values: &[i16],
    out: &mut [i16],
) {
    if !available() || size < LANES {
        return scalar::difference_window(src, stride, origin, size, w, values, out);
    }
    check_window(src.len(), stride, origin, size);
    assert!(values.len() >= size * size && out.len() >= size * size);
    // SAFETY: as for `interp_window_pixels`; `values` and `out` hold the
    // `size * size` window pixels.
    unsafe { difference_window_neon(src, stride, origin, size, w, values, out) }
}

#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
unsafe fn difference_window_neon(
    src: &[u8],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    values: &[i16],
    out: &mut [i16],
) {
    // SAFETY: NEON was checked via `available()`.
    let taps = unsafe { Taps::new(w) };
    for wy in 0..size {
        let top = origin + wy * stride;
        let base = wy * size;
        // SAFETY (all): as for `difference_window`.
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

/// Lane masks for the overlapping last 8-lane chunk when `rem = size % 8 != 0`:
/// lanes `0..8 - rem` are 0 (already counted), lanes `8 - rem..8` are `-1`.
const TAIL_MASK_8: [[i16; 8]; 8] = [
    [0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, -1],
    [0, 0, 0, 0, 0, 0, -1, -1],
    [0, 0, 0, 0, 0, -1, -1, -1],
    [0, 0, 0, 0, -1, -1, -1, -1],
    [0, 0, 0, -1, -1, -1, -1, -1],
    [0, 0, -1, -1, -1, -1, -1, -1],
    [0, -1, -1, -1, -1, -1, -1, -1],
];

#[cfg(target_arch = "aarch64")]
#[allow(clippy::too_many_arguments)]
#[target_feature(enable = "neon")]
unsafe fn difference_dot2_11_neon(
    src: &[u8],
    stride: usize,
    origin: usize,
    w: Bilinear,
    values: &[i16],
    dx: &[i16],
    dy: &[i16],
) -> (i64, i64) {
    // SAFETY: NEON is AArch64 baseline; caller verified `check_window` for size 11
    // and `values`/`dx`/`dy` lengths >= 121.
    let taps = unsafe { Taps::new(w) };
    let sp = src.as_ptr();
    let vp = values.as_ptr();
    let xp = dx.as_ptr();
    let yp = dy.as_ptr();
    let mask_hi3: [i16; 4] = [0, -1, -1, -1];
    let mask3 = unsafe { vld1_s16(mask_hi3.as_ptr()) };
    // Across all 11 rows, each i32 lane sums 11 products <= 11 * 8160^2 < 2^31,
    // so a single flush after the loop is exact with zero inner-loop flushes.
    let (mut ax_lo, mut ax_hi, mut ax_t) = (vdupq_n_s32(0), vdupq_n_s32(0), vdupq_n_s32(0));
    let (mut ay_lo, mut ay_hi, mut ay_t) = (vdupq_n_s32(0), vdupq_n_s32(0), vdupq_n_s32(0));
    let (mut r0_lo, mut r0_hi) = unsafe { load_row_u8_12(sp.add(origin)) };
    for wy in 0..11usize {
        let (r1_lo, r1_hi) = unsafe { load_row_u8_12(sp.add(origin + (wy + 1) * stride)) };
        let r0_1 = vextq_s16::<1>(r0_lo, vcombine_s16(r0_hi, r0_hi));
        let r1_1 = vextq_s16::<1>(r1_lo, vcombine_s16(r1_hi, r1_hi));
        let v0_7 = unsafe { narrow::<9>(weighted(&[r0_lo, r0_1, r1_lo, r1_1], &taps)) };
        let q01 = vext_s16::<1>(r0_hi, r0_hi);
        let q11 = vext_s16::<1>(r1_hi, r1_hi);
        let v8_11 = vrshrn_n_s32::<9>(unsafe { weighted4(r0_hi, q01, r1_hi, q11, &taps) });
        let v7_10 = vext_s16::<3>(vget_high_s16(v0_7), v8_11);
        let base = wy * 11;
        // SAFETY: `base + 11 <= 121` in `values`, `dx`, `dy`.
        unsafe {
            let diff = vsubq_s16(v0_7, vld1q_s16(vp.add(base)));
            let gx = vld1q_s16(xp.add(base));
            let gy = vld1q_s16(yp.add(base));
            let (dl, dh) = (vget_low_s16(diff), vget_high_s16(diff));
            ax_lo = vmlal_s16(ax_lo, dl, vget_low_s16(gx));
            ax_hi = vmlal_s16(ax_hi, dh, vget_high_s16(gx));
            ay_lo = vmlal_s16(ay_lo, dl, vget_low_s16(gy));
            ay_hi = vmlal_s16(ay_hi, dh, vget_high_s16(gy));

            let dt = vand_s16(vsub_s16(v7_10, vld1_s16(vp.add(base + 7))), mask3);
            ax_t = vmlal_s16(ax_t, dt, vld1_s16(xp.add(base + 7)));
            ay_t = vmlal_s16(ay_t, dt, vld1_s16(yp.add(base + 7)));
        }
        r0_lo = r1_lo;
        r0_hi = r1_hi;
    }
    let tx = vpadalq_s32(vpadalq_s32(vpadalq_s32(vdupq_n_s64(0), ax_lo), ax_hi), ax_t);
    let ty = vpadalq_s32(vpadalq_s32(vpadalq_s32(vdupq_n_s64(0), ay_lo), ay_hi), ay_t);
    (vaddvq_s64(tx), vaddvq_s64(ty))
}

/// Fused residual + `(diff . dx, diff . dy)` without touching a residual buffer.
#[allow(clippy::too_many_arguments)]
pub(super) fn difference_dot2(
    src: &[u8],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    values: &[i16],
    dx: &[i16],
    dy: &[i16],
    scratch: &mut [i16],
) -> (i64, i64) {
    if !available() || !(LANES..=192).contains(&size) {
        return scalar::difference_dot2(src, stride, origin, size, w, values, dx, dy, scratch);
    }
    check_window(src.len(), stride, origin, size);
    let area = size * size;
    assert!(values.len() >= area && dx.len() >= area && dy.len() >= area);
    #[cfg(target_arch = "aarch64")]
    if size == 11 {
        // SAFETY: NEON is AArch64 baseline; bounds verified above.
        return unsafe { difference_dot2_11_neon(src, stride, origin, w, values, dx, dy) };
    }
    // SAFETY: NEON is part of the AArch64 baseline; bounds checked above.
    unsafe { difference_dot2_neon(src, stride, origin, size, w, values, dx, dy) }
}

#[allow(clippy::too_many_arguments)]
#[inline(never)]
#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
unsafe fn difference_dot2_neon(
    src: &[u8],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    values: &[i16],
    dx: &[i16],
    dy: &[i16],
) -> (i64, i64) {
    // SAFETY: NEON was checked via `available()`.
    let taps = unsafe { Taps::new(w) };
    let rem = size % LANES;
    let last = size - LANES;
    // SAFETY: `rem < 8`, `TAIL_MASK_8[rem]` holds 8 `i16`.
    let tail_mask = unsafe { vld1q_s16(TAIL_MASK_8[rem].as_ptr()) };
    let (mut tx, mut ty) = (vdupq_n_s64(0), vdupq_n_s64(0));
    let src_ptr = src.as_ptr();
    let vp = values.as_ptr();
    let xp = dx.as_ptr();
    let yp = dy.as_ptr();
    for wy in 0..size {
        let top = origin + wy * stride;
        let base = wy * size;
        // Per-row 32-bit accumulators: `size <= 192` => at most 25 chunks/row,
        // `25 * 8160 * 8160 < 2^31`, so one flush per row is always exact with
        // zero inner-loop branches.
        let (mut ax_lo, mut ax_hi) = (vdupq_n_s32(0), vdupq_n_s32(0));
        let (mut ay_lo, mut ay_hi) = (vdupq_n_s32(0), vdupq_n_s32(0));
        let mut x = 0;
        while x + LANES <= size {
            // SAFETY: `x + 8 <= size`, all row reads are in bounds.
            unsafe {
                let t4 = load_pixels(src_ptr.add(top + x), src_ptr.add(top + stride + x));
                let val = narrow::<9>(weighted(&t4, &taps));
                let diff = vsubq_s16(val, vld1q_s16(vp.add(base + x)));
                let gx = vld1q_s16(xp.add(base + x));
                let gy = vld1q_s16(yp.add(base + x));
                let (dl, dh) = (vget_low_s16(diff), vget_high_s16(diff));
                ax_lo = vmlal_s16(ax_lo, dl, vget_low_s16(gx));
                ax_hi = vmlal_s16(ax_hi, dh, vget_high_s16(gx));
                ay_lo = vmlal_s16(ay_lo, dl, vget_low_s16(gy));
                ay_hi = vmlal_s16(ay_hi, dh, vget_high_s16(gy));
            }
            x += LANES;
        }
        if rem != 0 {
            // SAFETY: `last = size - 8 >= 0`, overlap lanes are masked to 0.
            unsafe {
                let t4 = load_pixels(src_ptr.add(top + last), src_ptr.add(top + stride + last));
                let val = narrow::<9>(weighted(&t4, &taps));
                let diff = vandq_s16(vsubq_s16(val, vld1q_s16(vp.add(base + last))), tail_mask);
                let gx = vld1q_s16(xp.add(base + last));
                let gy = vld1q_s16(yp.add(base + last));
                let (dl, dh) = (vget_low_s16(diff), vget_high_s16(diff));
                ax_lo = vmlal_s16(ax_lo, dl, vget_low_s16(gx));
                ax_hi = vmlal_s16(ax_hi, dh, vget_high_s16(gx));
                ay_lo = vmlal_s16(ay_lo, dl, vget_low_s16(gy));
                ay_hi = vmlal_s16(ay_hi, dh, vget_high_s16(gy));
            }
        }
        tx = vpadalq_s32(vpadalq_s32(tx, ax_lo), ax_hi);
        ty = vpadalq_s32(vpadalq_s32(ty, ay_lo), ay_hi);
    }
    (vaddvq_s64(tx), vaddvq_s64(ty))
}

/// Fused residual + sum of absolute values without touching a residual buffer.
#[allow(clippy::too_many_arguments)]
pub(super) fn difference_abs_sum(
    src: &[u8],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    values: &[i16],
    scratch: &mut [i16],
) -> i64 {
    if !available() || size < LANES {
        return scalar::difference_abs_sum(src, stride, origin, size, w, values, scratch);
    }
    check_window(src.len(), stride, origin, size);
    assert!(values.len() >= size * size);
    // SAFETY: NEON is part of the AArch64 baseline; bounds checked above.
    unsafe { difference_abs_sum_neon(src, stride, origin, size, w, values) }
}

#[inline(never)]
#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
unsafe fn difference_abs_sum_neon(
    src: &[u8],
    stride: usize,
    origin: usize,
    size: usize,
    w: Bilinear,
    values: &[i16],
) -> i64 {
    // SAFETY: NEON was checked via `available()`.
    let taps = unsafe { Taps::new(w) };
    let rem = size % LANES;
    let last = size - LANES;
    // SAFETY: `rem < 8`, `TAIL_MASK_8[rem]` holds 8 `i16`.
    let tail_mask = unsafe { vld1q_s16(TAIL_MASK_8[rem].as_ptr()) };
    let mut acc = vdupq_n_u32(0);
    let src_ptr = src.as_ptr();
    let vp = values.as_ptr();
    for wy in 0..size {
        let top = origin + wy * stride;
        let base = wy * size;
        let mut x = 0;
        while x + LANES <= size {
            // SAFETY: `x + 8 <= size`, all row reads are in bounds.
            unsafe {
                let t4 = load_pixels(src_ptr.add(top + x), src_ptr.add(top + stride + x));
                let val = narrow::<9>(weighted(&t4, &taps));
                let diff = vsubq_s16(val, vld1q_s16(vp.add(base + x)));
                acc = vaddq_u32(acc, vpaddlq_u16(vreinterpretq_u16_s16(vabsq_s16(diff))));
            }
            x += LANES;
        }
        if rem != 0 {
            // SAFETY: `last = size - 8 >= 0`, overlap lanes are masked to 0.
            unsafe {
                let t4 = load_pixels(src_ptr.add(top + last), src_ptr.add(top + stride + last));
                let val = narrow::<9>(weighted(&t4, &taps));
                let diff = vandq_s16(vsubq_s16(val, vld1q_s16(vp.add(base + last))), tail_mask);
                acc = vaddq_u32(acc, vpaddlq_u16(vreinterpretq_u16_s16(vabsq_s16(diff))));
            }
        }
    }
    vaddvq_u32(acc) as i64
}

/// The Gram sums of two windows (see [`scalar::gram`]), one pass.
pub(super) fn gram(a: &[i16], b: &[i16]) -> (i64, i64, i64) {
    if !available() {
        return scalar::gram(a, b);
    }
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
#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
unsafe fn gram_neon(a: &[i16], b: &[i16]) -> (i64, i64, i64) {
    let chunks = a.len() / LANES;
    let (mut txx, mut txy, mut tyy) = (vdupq_n_s64(0), vdupq_n_s64(0), vdupq_n_s64(0));
    let mut i = 0;
    let mut done = 0;
    while done < chunks {
        let block = (chunks - done).min(DOT_FLUSH_CHUNKS);
        // [low half, high half] of the (xx, xy, yy) sums, two sets.
        let mut acc = [[[vdupq_n_s32(0); 2]; 3]; 2];
        // SAFETY (all loads below): `i + 2 * LANES <= a.len() == b.len()` in
        // the pair loop, `i + LANES <=` for the odd chunk.
        let step = |s: &mut [[int32x4_t; 2]; 3], at: usize| unsafe {
            let (x, y) = (vld1q_s16(a.as_ptr().add(at)), vld1q_s16(b.as_ptr().add(at)));
            let (xl, xh) = (vget_low_s16(x), vget_high_s16(x));
            let (yl, yh) = (vget_low_s16(y), vget_high_s16(y));
            s[0][0] = vmlal_s16(s[0][0], xl, xl);
            s[0][1] = vmlal_s16(s[0][1], xh, xh);
            s[1][0] = vmlal_s16(s[1][0], xl, yl);
            s[1][1] = vmlal_s16(s[1][1], xh, yh);
            s[2][0] = vmlal_s16(s[2][0], yl, yl);
            s[2][1] = vmlal_s16(s[2][1], yh, yh);
        };
        for _ in 0..block / 2 {
            step(&mut acc[0], i);
            step(&mut acc[1], i + LANES);
            i += 2 * LANES;
        }
        if block % 2 == 1 {
            step(&mut acc[0], i);
            i += LANES;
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
#[cfg_attr(not(test), allow(dead_code))]
pub(super) fn dot2(a: &[i16], x: &[i16], y: &[i16]) -> (i64, i64) {
    if !available() {
        return scalar::dot2(a, x, y);
    }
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
#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
unsafe fn dot2_neon(a: &[i16], x: &[i16], y: &[i16]) -> (i64, i64) {
    let chunks = a.len() / LANES;
    let (mut tx, mut ty) = (vdupq_n_s64(0), vdupq_n_s64(0));
    let mut i = 0;
    let mut done = 0;
    while done < chunks {
        let block = (chunks - done).min(DOT_FLUSH_CHUNKS);
        // [low half, high half] of the (a . x, a . y) sums, two sets.
        let mut acc = [[[vdupq_n_s32(0); 2]; 2]; 2];
        // SAFETY (all loads below): as in `gram_neon`.
        let step = |s: &mut [[int32x4_t; 2]; 2], at: usize| unsafe {
            let (va, vx, vy) = (
                vld1q_s16(a.as_ptr().add(at)),
                vld1q_s16(x.as_ptr().add(at)),
                vld1q_s16(y.as_ptr().add(at)),
            );
            let (al, ah) = (vget_low_s16(va), vget_high_s16(va));
            s[0][0] = vmlal_s16(s[0][0], al, vget_low_s16(vx));
            s[0][1] = vmlal_s16(s[0][1], ah, vget_high_s16(vx));
            s[1][0] = vmlal_s16(s[1][0], al, vget_low_s16(vy));
            s[1][1] = vmlal_s16(s[1][1], ah, vget_high_s16(vy));
        };
        for _ in 0..block / 2 {
            step(&mut acc[0], i);
            step(&mut acc[1], i + LANES);
            i += 2 * LANES;
        }
        if block % 2 == 1 {
            step(&mut acc[0], i);
            i += LANES;
        }
        let sum = |p: usize, h: usize| vaddq_s32(acc[0][p][h], acc[1][p][h]);
        tx = vpadalq_s32(vpadalq_s32(tx, sum(0, 0)), sum(0, 1));
        ty = vpadalq_s32(vpadalq_s32(ty, sum(1, 0)), sum(1, 1));
        done += block;
    }
    (vaddvq_s64(tx), vaddvq_s64(ty))
}

/// The exact sum of absolute values.
#[cfg_attr(not(test), allow(dead_code))]
pub(super) fn abs_sum(a: &[i16]) -> i64 {
    if !available() {
        return scalar::abs_sum(a);
    }
    let full = a.len() - a.len() % LANES;
    // SAFETY: NEON is part of the AArch64 baseline.
    let head = unsafe { abs_sum_neon(&a[..full]) };
    head as i64 + scalar::abs_sum(&a[full..])
}

/// Absolute values (at most 2^13) paired into 32-bit lanes and summed in two
/// accumulators, two chunks a step; a window's sum stays far below 2^32.
#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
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

/// One output row of the 2x2 area reduction, 16 outputs a step.
pub(super) fn reduce_row(top: &[u8], bottom: &[u8], out: &mut [u8]) {
    let width = out.len();
    if !available() || width < 16 {
        return scalar::reduce_row(top, bottom, out);
    }
    assert!(top.len() >= 2 * width && bottom.len() >= 2 * width);
    // SAFETY: as for `interp_window_pixels`: 2x + 32 <= 2 * width for every step.
    unsafe { reduce_row_neon(top, bottom, out) }
}

#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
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
    if !available() || width < LANES {
        return scalar::scharr_vertical(above, row, below, smooth, diff);
    }
    assert!(above.len() >= width && row.len() >= width && below.len() >= width);
    assert!(diff.len() >= width);
    // SAFETY: as for `interp_window_pixels`, with eight-wide chunks inside `width`.
    unsafe { scharr_vertical_neon(above, row, below, smooth, diff) }
}

#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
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
    if !available() || width < LANES + 2 {
        return scalar::scharr_horizontal(smooth, diff, out_x, out_y);
    }
    assert!(diff.len() >= width && out_x.len() >= width && out_y.len() >= width);
    // SAFETY: as for `interp_window_pixels`; the steps cover columns `1..width - 1`.
    unsafe { scharr_horizontal_neon(smooth, diff, out_x, out_y) }
}

#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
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

/// A border window's pixel taps, `rows` x `cols` of an image with rows
/// `stride` apart, into `dst` (row-major). The taps' byte offsets from the
/// window's leftmost column are made once per window; each row is then one
/// 64-byte table (`vqtbl4q_u8`) and a lookup per sixteen taps. Windows wider
/// than 64 columns, spans of 64 or more, and rows with fewer than 64 bytes
/// left run the scalar gather.
///
/// Qemu-aarch64 instructions, 400 border windows of 22 x 22 taps at the
/// four edges: 0.55 M, against 1.52 M for the scalar gather and 3.64 M for
/// the per-row form this replaced (span and offsets made again for every
/// row, 2026-11-02), which was dropped.
pub(super) fn gather_rows_u8(
    src: &[u8],
    stride: usize,
    cols: &[usize],
    rows: &[usize],
    dst: &mut [u8],
) {
    let n = cols.len();
    let fits = if available() {
        match span(cols, usize::MAX) {
            Some((lo, hi)) if hi - lo < 64 && n <= 64 => Some(lo),
            _ => None,
        }
    } else {
        None
    };
    let Some(lo) = fits else {
        for (r, &y) in rows.iter().enumerate() {
            scalar::gather_row_u8(&src[y * stride..], cols, &mut dst[r * n..][..n]);
        }
        return;
    };
    let mut offsets = [0u8; 64];
    for (o, &c) in offsets.iter_mut().zip(cols) {
        *o = (c - lo) as u8;
    }
    // SAFETY: NEON was checked via `available()`.
    unsafe { gather_rows_u8_neon(src, stride, lo, &offsets, cols, rows, dst) }
}

#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
unsafe fn gather_rows_u8_neon(
    src: &[u8],
    stride: usize,
    lo: usize,
    offsets: &[u8; 64],
    cols: &[usize],
    rows: &[usize],
    dst: &mut [u8],
) {
    let n = cols.len();
    // SAFETY: a 64-byte array.
    let index = unsafe { vld1q_u8_x4(offsets.as_ptr()) };
    let index = [index.0, index.1, index.2, index.3];
    for (r, &y) in rows.iter().enumerate() {
        let out = &mut dst[r * n..][..n];
        let line = &src[y * stride..];
        if line.len() < 64 {
            scalar::gather_row_u8(line, cols, out);
            continue;
        }
        // The table starts at the leftmost tap, or 64 bytes before the end
        // of the data; every tap is inside it (the taps span under 64, and
        // the rightmost is inside the line).
        let base = lo.min(line.len() - 64);
        let shift = vdupq_n_u8((lo - base) as u8);
        // SAFETY: `base + 64 <= line.len()`.
        let table = unsafe { vld1q_u8_x4(line.as_ptr().add(base)) };
        if n < 16 {
            let mut part = [0u8; 16];
            // SAFETY: a 16-byte array.
            unsafe {
                vst1q_u8(
                    part.as_mut_ptr(),
                    vqtbl4q_u8(table, vaddq_u8(index[0], shift)),
                )
            };
            out.copy_from_slice(&part[..n]);
            continue;
        }
        let mut k = 0;
        loop {
            // The last step overlaps the one before; it writes the same
            // values there.
            let at = k.min(n - 16);
            // SAFETY: `at + 16 <= n <= 64`, inside `offsets` and `out`.
            unsafe {
                let taps = vqtbl4q_u8(table, vaddq_u8(vld1q_u8(offsets.as_ptr().add(at)), shift));
                vst1q_u8(out.as_mut_ptr().add(at), taps);
            }
            if at == n - 16 {
                break;
            }
            k += 16;
        }
    }
}

/// A border window's derivative taps, `rows` x `cols` of rows `width`
/// long, zero where a row or a column is [`OUTSIDE`], into `dst`. As
/// [`gather_rows_u8`]: byte offsets (two per tap, out of the table's range
/// for an [`OUTSIDE`] tap, so the lookup gives zero) made once per window,
/// then per row one 32-element table and a lookup per eight taps.
///
/// Same bench: 0.68 M instructions, against 1.69 M for the scalar gather
/// and 4.37 M for the dropped per-row form.
pub(super) fn gather_rows_i16(
    src: &[i16],
    width: usize,
    cols: &[usize],
    rows: &[usize],
    dst: &mut [i16],
) {
    let n = cols.len();
    let fits = if available() {
        match span(cols, OUTSIDE) {
            Some((lo, hi)) if hi - lo < 32 && n <= 64 && width >= 32 => Some(lo),
            _ => None,
        }
    } else {
        None
    };
    let Some(lo) = fits else {
        for (r, &y) in rows.iter().enumerate() {
            let out = &mut dst[r * n..][..n];
            if y == OUTSIDE {
                out.fill(0);
            } else {
                scalar::gather_row_i16(&src[y * width..][..width], cols, out);
            }
        }
        return;
    };
    let mut offsets = [0x80u8; 128];
    for (k, &c) in cols.iter().enumerate() {
        if c != OUTSIDE {
            let byte = 2 * (c - lo) as u8;
            offsets[2 * k] = byte;
            offsets[2 * k + 1] = byte + 1;
        }
    }
    // SAFETY: NEON was checked via `available()`.
    unsafe { gather_rows_i16_neon(src, width, lo, &offsets, n, rows, dst) }
}

#[cfg_attr(target_arch = "aarch64", target_feature(enable = "neon"))]
unsafe fn gather_rows_i16_neon(
    src: &[i16],
    width: usize,
    lo: usize,
    offsets: &[u8; 128],
    n: usize,
    rows: &[usize],
    dst: &mut [i16],
) {
    // The table starts at the leftmost tap or 32 elements before the row's
    // end (the taps span under 32 and the rightmost is inside the row).
    let base = lo.min(width - 32);
    // An OUTSIDE offset (0x80) stays at 0x80 or more with the shift added
    // (at most 62), so its lookup still gives zero.
    let shift = vdupq_n_u8((2 * (lo - base)) as u8);
    for (r, &y) in rows.iter().enumerate() {
        let out = &mut dst[r * n..][..n];
        if y == OUTSIDE {
            out.fill(0);
            continue;
        }
        let line = &src[y * width..][..width];
        // SAFETY: `base + 32 <= width`: 64 bytes of the row.
        let table = unsafe { vld1q_u8_x4(line.as_ptr().add(base).cast::<u8>()) };
        if n < 8 {
            let mut part = [0i16; 8];
            // SAFETY: an 8-element array.
            unsafe {
                let taps = vqtbl4q_u8(table, vaddq_u8(vld1q_u8(offsets.as_ptr()), shift));
                vst1q_s16(part.as_mut_ptr(), vreinterpretq_s16_u8(taps));
            }
            out.copy_from_slice(&part[..n]);
            continue;
        }
        let mut k = 0;
        loop {
            let at = k.min(n - 8);
            // SAFETY: `at + 8 <= n <= 64`: bytes `2 at .. 2 at + 16` of the
            // offsets, elements `at .. at + 8` of `out`.
            unsafe {
                let taps = vqtbl4q_u8(
                    table,
                    vaddq_u8(vld1q_u8(offsets.as_ptr().add(2 * at)), shift),
                );
                vst1q_s16(out.as_mut_ptr().add(at), vreinterpretq_s16_u8(taps));
            }
            if at == n - 8 {
                break;
            }
            k += 8;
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
            crate::accel::neon_backend(),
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
                        interp_window_pixels(&pixels, stride, origin, size, w, &mut got);
                        assert_eq!(got, want, "interp_window_pixels size {size}");

                        scalar::interp_window_planes(&derivs_x, stride, origin, size, w, &mut want);
                        interp_window_planes(&derivs_x, stride, origin, size, w, &mut got);
                        assert_eq!(got, want, "interp_window_planes size {size}");

                        scalar::difference_window(
                            &pixels, stride, origin, size, w, &values, &mut want,
                        );
                        difference_window(&pixels, stride, origin, size, w, &values, &mut got);
                        assert_eq!(got, want, "difference_window size {size}");

                        let (x, y) = (&derivs_x[..size * size], &derivs_y[..size * size]);
                        assert_eq!(gram(x, y), scalar::gram(x, y), "gram size {size}");
                        assert_eq!(
                            dot2(&values, x, y),
                            scalar::dot2(&values, x, y),
                            "dot2 size {size}"
                        );
                        assert_eq!(
                            abs_sum(&want),
                            scalar::abs_sum(&want),
                            "abs_sum size {size}"
                        );
                    }
                }
            },
        );
    }

    #[cfg(target_arch = "aarch64")]
    #[test]
    fn prepare_window_11_matches_multipass_exactly() {
        let mut rng = Lcg(99);
        for _ in 0..80 {
            let w = Bilinear::new(rng.fraction(), rng.fraction());
            let stride = 14 + (rng.next() % 11) as usize;
            let origin = (rng.next() % 7) as usize;
            let len = origin + 14 * stride + 14;
            let pixels: Vec<u8> = (0..len).map(|_| rng.pixel()).collect();

            // Multi-pass scalar reference matching `sample_prev_patch` (size=11, taps=12, n=14).
            let mut want_v = vec![0i16; 121];
            let mut want_dx = vec![0i16; 121];
            let mut want_dy = vec![0i16; 121];
            scalar::interp_window_pixels(&pixels, stride, origin + stride + 1, 11, w, &mut want_v);
            let mut smooth = vec![0i16; 14];
            let mut diff = vec![0i16; 14];
            let mut tile_dx = vec![0i16; 12 * 14];
            let mut tile_dy = vec![0i16; 12 * 14];
            for r in 0..12 {
                let above = &pixels[origin + r * stride..][..14];
                let mid = &pixels[origin + (r + 1) * stride..][..14];
                let below = &pixels[origin + (r + 2) * stride..][..14];
                scalar::scharr_vertical(above, mid, below, &mut smooth, &mut diff);
                scalar::scharr_horizontal(
                    &smooth,
                    &diff,
                    &mut tile_dx[r * 14..][..14],
                    &mut tile_dy[r * 14..][..14],
                );
            }
            scalar::interp_window_planes(&tile_dx, 14, 1, 11, w, &mut want_dx);
            scalar::interp_window_planes(&tile_dy, 14, 1, 11, w, &mut want_dy);
            let want_gram = scalar::gram(&want_dx, &want_dy);

            let mut got_v = vec![0i16; 121];
            let mut got_dx = vec![0i16; 121];
            let mut got_dy = vec![0i16; 121];
            let got_gram = prepare_window_11(
                &pixels,
                stride,
                origin,
                w,
                &mut got_v,
                &mut got_dx,
                &mut got_dy,
            );

            assert_eq!(got_v, want_v, "prepare_window_11 values mismatch");
            assert_eq!(got_dx, want_dx, "prepare_window_11 dx mismatch");
            assert_eq!(got_dy, want_dy, "prepare_window_11 dy mismatch");
            assert_eq!(got_gram, want_gram, "prepare_window_11 gram mismatch");
        }
    }

    #[cfg(target_arch = "aarch64")]
    #[test]
    fn prepare_window_15_matches_multipass_exactly() {
        let mut rng = Lcg(199);
        for _ in 0..80 {
            let w = Bilinear::new(rng.fraction(), rng.fraction());
            let stride = 18 + (rng.next() % 11) as usize;
            let origin = (rng.next() % 7) as usize;
            let len = origin + 18 * stride + 18;
            let pixels: Vec<u8> = (0..len).map(|_| rng.pixel()).collect();

            // Multi-pass scalar reference matching `sample_prev_patch` (size=15, taps=16, n=18).
            let mut want_v = vec![0i16; 225];
            let mut want_dx = vec![0i16; 225];
            let mut want_dy = vec![0i16; 225];
            scalar::interp_window_pixels(&pixels, stride, origin + stride + 1, 15, w, &mut want_v);
            let mut smooth = vec![0i16; 18];
            let mut diff = vec![0i16; 18];
            let mut tile_dx = vec![0i16; 16 * 18];
            let mut tile_dy = vec![0i16; 16 * 18];
            for r in 0..16 {
                let above = &pixels[origin + r * stride..][..18];
                let mid = &pixels[origin + (r + 1) * stride..][..18];
                let below = &pixels[origin + (r + 2) * stride..][..18];
                scalar::scharr_vertical(above, mid, below, &mut smooth, &mut diff);
                scalar::scharr_horizontal(
                    &smooth,
                    &diff,
                    &mut tile_dx[r * 18..][..18],
                    &mut tile_dy[r * 18..][..18],
                );
            }
            scalar::interp_window_planes(&tile_dx, 18, 1, 15, w, &mut want_dx);
            scalar::interp_window_planes(&tile_dy, 18, 1, 15, w, &mut want_dy);
            let want_gram = scalar::gram(&want_dx, &want_dy);

            let mut got_v = vec![0i16; 225];
            let mut got_dx = vec![0i16; 225];
            let mut got_dy = vec![0i16; 225];
            let got_gram = prepare_window_15(
                &pixels,
                stride,
                origin,
                w,
                &mut got_v,
                &mut got_dx,
                &mut got_dy,
            );

            assert_eq!(got_v, want_v, "prepare_window_15 values mismatch");
            assert_eq!(got_dx, want_dx, "prepare_window_15 dx mismatch");
            assert_eq!(got_dy, want_dy, "prepare_window_15 dy mismatch");
            assert_eq!(got_gram, want_gram, "prepare_window_15 gram mismatch");
        }
    }

    #[cfg(target_arch = "aarch64")]
    #[test]
    fn prepare_window_21_matches_multipass_exactly() {
        let mut rng = Lcg(211);
        for _ in 0..80 {
            let w = Bilinear::new(rng.fraction(), rng.fraction());
            let stride = 24 + (rng.next() % 13) as usize;
            let origin = (rng.next() % 7) as usize;
            let len = origin + 24 * stride + 24;
            let pixels: Vec<u8> = (0..len).map(|_| rng.pixel()).collect();

            let mut want_v = vec![0i16; 441];
            let mut want_dx = vec![0i16; 441];
            let mut want_dy = vec![0i16; 441];
            scalar::interp_window_pixels(&pixels, stride, origin + stride + 1, 21, w, &mut want_v);
            let mut smooth = vec![0i16; 24];
            let mut diff = vec![0i16; 24];
            let mut tile_dx = vec![0i16; 22 * 24];
            let mut tile_dy = vec![0i16; 22 * 24];
            for r in 0..22 {
                let above = &pixels[origin + r * stride..][..24];
                let mid = &pixels[origin + (r + 1) * stride..][..24];
                let below = &pixels[origin + (r + 2) * stride..][..24];
                scalar::scharr_vertical(above, mid, below, &mut smooth, &mut diff);
                scalar::scharr_horizontal(
                    &smooth,
                    &diff,
                    &mut tile_dx[r * 24..][..24],
                    &mut tile_dy[r * 24..][..24],
                );
            }
            scalar::interp_window_planes(&tile_dx, 24, 1, 21, w, &mut want_dx);
            scalar::interp_window_planes(&tile_dy, 24, 1, 21, w, &mut want_dy);
            let want_gram = scalar::gram(&want_dx, &want_dy);

            let mut got_v = vec![0i16; 441];
            let mut got_dx = vec![0i16; 441];
            let mut got_dy = vec![0i16; 441];
            let got_gram = prepare_window_21(
                &pixels,
                stride,
                origin,
                w,
                &mut got_v,
                &mut got_dx,
                &mut got_dy,
            );

            assert_eq!(got_v, want_v, "prepare_window_21 values mismatch");
            assert_eq!(got_dx, want_dx, "prepare_window_21 dx mismatch");
            assert_eq!(got_dy, want_dy, "prepare_window_21 dy mismatch");
            assert_eq!(got_gram, want_gram, "prepare_window_21 gram mismatch");
        }
    }

    #[test]
    fn gram_stays_exact_at_the_flush_bound() {
        crate::accel::conform(
            "eidos.motion.sparse_lucas_kanade",
            crate::accel::neon_backend(),
            || {
                // Every product at the extreme 8160 * 8160, over several flush
                // blocks and odd chunk counts.
                for len in [8, 16, 24, 255, 256, 257, 264, 441, 520, 1000] {
                    let a = vec![8160i16; len];
                    let b = vec![-8160i16; len];
                    assert_eq!(gram(&a, &b), scalar::gram(&a, &b), "len {len}");
                    assert_eq!(dot2(&a, &b, &b), scalar::dot2(&a, &b, &b), "len {len}");
                    assert_eq!(abs_sum(&b), scalar::abs_sum(&b), "len {len}");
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
            crate::accel::neon_backend(),
            || {
                let mut rng = Lcg(23);
                for width in [1usize, 2, 7, 16, 31, 32, 33, 64, 65, 80, 200] {
                    let height = 6;
                    let stride = width + (rng.next() as usize) % 3;
                    let pixels: Vec<u8> = (0..stride * height).map(|_| rng.pixel()).collect();
                    let derivs: Vec<i16> = (0..width * height).map(|_| rng.derivative()).collect();
                    for n in (0..=40).chain([63, 64, 65, 130]) {
                        let rows: Vec<usize> = (0..1 + n % 5)
                            .map(|_| (rng.next() as usize) % height)
                            .collect();
                        // Spans inside and beyond the table, near either end.
                        let reach = [8, 31, 63, width][(rng.next() % 4) as usize].min(width);
                        let start = (rng.next() as usize) % (width - reach + 1);
                        let cols: Vec<usize> = (0..n)
                            .map(|_| start + (rng.next() as usize) % reach)
                            .collect();
                        let (mut want, mut got) =
                            (vec![1u8; n * rows.len()], vec![2u8; n * rows.len()]);
                        for (r, &y) in rows.iter().enumerate() {
                            scalar::gather_row_u8(
                                &pixels[y * stride..],
                                &cols,
                                &mut want[r * n..][..n],
                            );
                        }
                        gather_rows_u8(&pixels, stride, &cols, &rows, &mut got);
                        assert_eq!(got, want, "gather_rows_u8 width {width} n {n}");

                        let cols: Vec<usize> = (0..n)
                            .map(|_| match rng.next() % 4 {
                                0 => OUTSIDE,
                                _ => start + (rng.next() as usize) % reach,
                            })
                            .collect();
                        let rows: Vec<usize> = rows
                            .iter()
                            .map(|&y| {
                                if rng.next().is_multiple_of(5) {
                                    OUTSIDE
                                } else {
                                    y
                                }
                            })
                            .collect();
                        let (mut want, mut got) =
                            (vec![1i16; n * rows.len()], vec![2i16; n * rows.len()]);
                        for (r, &y) in rows.iter().enumerate() {
                            let out = &mut want[r * n..][..n];
                            if y == OUTSIDE {
                                out.fill(0);
                            } else {
                                scalar::gather_row_i16(&derivs[y * width..][..width], &cols, out);
                            }
                        }
                        gather_rows_i16(&derivs, width, &cols, &rows, &mut got);
                        assert_eq!(got, want, "gather_rows_i16 width {width} n {n}");
                    }
                }
            },
        );
    }
}
