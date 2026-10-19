#![allow(unsafe_code)]
//! The 7-tap Gaussian passes on NEON (8 outputs a step, two 4-lane
//! vectors), with the scalar pass's operation order (separate multiplies
//! and adds, never `vfma`), and the vertical resize pass (integer, exact).

use core::arch::aarch64::{
    float32x4_t, uint8x16_t, vaddq_f32, vaddq_u16, vcombine_u16, vcvtnq_s32_f32, vcvtq_f32_u32,
    vdupq_n_f32, vdupq_n_u16, vextq_f32, vget_high_u8, vget_high_u16, vget_low_u8, vget_low_u16,
    vld1q_f32, vld1q_u8, vmovl_u8, vmovl_u16, vmulq_f32, vmulq_u16, vqmovn_u16, vqmovun_s32,
    vst1_u8, vst1q_f32, vst1q_u16,
};

use super::GAUSSIAN_7;

pub(crate) fn blur_row(src: &[u8], dst: &mut [f32]) -> usize {
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { blur_row_neon(src, dst) }
}

pub(crate) fn blur_column(rows: &[&[f32]; 7], dst: &mut [u8]) -> usize {
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { blur_column_neon(rows, dst) }
}

/// 16 bytes widened to four `f32` vectors.
#[target_feature(enable = "neon")]
fn widen16(v: uint8x16_t) -> [float32x4_t; 4] {
    let (lo, hi) = (vmovl_u8(vget_low_u8(v)), vmovl_u8(vget_high_u8(v)));
    [
        vcvtq_f32_u32(vmovl_u16(vget_low_u16(lo))),
        vcvtq_f32_u32(vmovl_u16(vget_high_u16(lo))),
        vcvtq_f32_u32(vmovl_u16(vget_low_u16(hi))),
        vcvtq_f32_u32(vmovl_u16(vget_high_u16(hi))),
    ]
}

/// Eight outputs a step from the 16 source bytes at `x` (outputs `x..x +
/// 8` read `x..x + 14`): the windows of each tap come from `vext` across
/// the widened vectors, and each output is `k0 s0`, then `+ k1 s1` and so
/// on, as the scalar pass.
#[target_feature(enable = "neon")]
unsafe fn blur_row_neon(src: &[u8], dst: &mut [f32]) -> usize {
    let k = GAUSSIAN_7.map(|v| vdupq_n_f32(v));
    let n = dst.len().min(src.len().saturating_sub(8));
    let mut x = 0;
    while x + 8 <= n {
        let bytes = &src[x..x + 16];
        // SAFETY: `bytes` holds 16 bytes.
        let f = widen16(unsafe { vld1q_u8(bytes.as_ptr()) });
        // Each tap's window, sources `x + t ..x + t + 8`, in two vectors.
        let (mut lo, mut hi) = (vmulq_f32(k[0], f[0]), vmulq_f32(k[0], f[1]));
        let (a, b) = (vextq_f32::<1>(f[0], f[1]), vextq_f32::<1>(f[1], f[2]));
        lo = vaddq_f32(lo, vmulq_f32(k[1], a));
        hi = vaddq_f32(hi, vmulq_f32(k[1], b));
        let (a, b) = (vextq_f32::<2>(f[0], f[1]), vextq_f32::<2>(f[1], f[2]));
        lo = vaddq_f32(lo, vmulq_f32(k[2], a));
        hi = vaddq_f32(hi, vmulq_f32(k[2], b));
        let (a, b) = (vextq_f32::<3>(f[0], f[1]), vextq_f32::<3>(f[1], f[2]));
        lo = vaddq_f32(lo, vmulq_f32(k[3], a));
        hi = vaddq_f32(hi, vmulq_f32(k[3], b));
        // Taps 4..6 start in the second vector.
        let (a, b) = (f[1], f[2]);
        lo = vaddq_f32(lo, vmulq_f32(k[4], a));
        hi = vaddq_f32(hi, vmulq_f32(k[4], b));
        let (a, b) = (vextq_f32::<1>(f[1], f[2]), vextq_f32::<1>(f[2], f[3]));
        lo = vaddq_f32(lo, vmulq_f32(k[5], a));
        hi = vaddq_f32(hi, vmulq_f32(k[5], b));
        let (a, b) = (vextq_f32::<2>(f[1], f[2]), vextq_f32::<2>(f[2], f[3]));
        lo = vaddq_f32(lo, vmulq_f32(k[6], a));
        hi = vaddq_f32(hi, vmulq_f32(k[6], b));
        let out = &mut dst[x..x + 8];
        // SAFETY: `out` holds 8 floats.
        unsafe {
            vst1q_f32(out.as_mut_ptr(), lo);
            vst1q_f32(out.as_mut_ptr().add(4), hi);
        }
        x += 8;
    }
    x
}

#[target_feature(enable = "neon")]
unsafe fn blur_column_neon(rows: &[&[f32]; 7], dst: &mut [u8]) -> usize {
    let k = GAUSSIAN_7.map(|v| vdupq_n_f32(v));
    let load = |row: &[f32], x: usize| {
        let lanes = &row[x..x + 4];
        // SAFETY: `lanes` holds 4 floats.
        unsafe { vld1q_f32(lanes.as_ptr()) }
    };
    let sum4 = |x: usize| {
        let mut sum = vmulq_f32(k[3], load(rows[3], x));
        for i in 1..4 {
            sum = vaddq_f32(
                sum,
                vmulq_f32(
                    k[3 + i],
                    vaddq_f32(load(rows[3 + i], x), load(rows[3 - i], x)),
                ),
            );
        }
        // Round half to even, then saturate to 16 bits (and below to u8).
        vqmovun_s32(vcvtnq_s32_f32(sum))
    };
    let mut x = 0;
    while x + 8 <= dst.len() {
        let bytes = vqmovn_u16(vcombine_u16(sum4(x), sum4(x + 4)));
        let out = &mut dst[x..x + 8];
        // SAFETY: `out` holds 8 bytes.
        unsafe { vst1_u8(out.as_mut_ptr(), bytes) };
        x += 8;
    }
    x
}

/// `column[i] = c0 a[i] + c1 b[i]` (no overflow: `c0 + c1 = 256`) for the
/// first whole blocks of 16; returns how many it wrote.
pub(crate) fn resize_column(a: &[u8], b: &[u8], c0: u16, c1: u16, column: &mut [u16]) -> usize {
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { resize_column_neon(a, b, c0, c1, column) }
}

#[target_feature(enable = "neon")]
fn resize_column_neon(a: &[u8], b: &[u8], c0: u16, c1: u16, column: &mut [u16]) -> usize {
    let (w0, w1) = (vdupq_n_u16(c0), vdupq_n_u16(c1));
    let n = column.len().min(a.len()).min(b.len());
    let mut x = 0;
    while x + 16 <= n {
        let (a, b) = (&a[x..x + 16], &b[x..x + 16]);
        // SAFETY: `a` and `b` hold 16 bytes.
        let (a, b) = unsafe { (vld1q_u8(a.as_ptr()), vld1q_u8(b.as_ptr())) };
        let lo = vaddq_u16(
            vmulq_u16(vmovl_u8(vget_low_u8(a)), w0),
            vmulq_u16(vmovl_u8(vget_low_u8(b)), w1),
        );
        let hi = vaddq_u16(
            vmulq_u16(vmovl_u8(vget_high_u8(a)), w0),
            vmulq_u16(vmovl_u8(vget_high_u8(b)), w1),
        );
        let out = &mut column[x..x + 16];
        // SAFETY: `out` holds 16 words.
        unsafe {
            vst1q_u16(out.as_mut_ptr(), lo);
            vst1q_u16(out.as_mut_ptr().add(8), hi);
        }
        x += 16;
    }
    x
}
