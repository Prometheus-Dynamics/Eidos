#![allow(unsafe_code)]
//! The 7-tap Gaussian passes on NEON (4 lanes), with the scalar pass's
//! operation order (separate multiplies and adds, never `vfma`).

use core::arch::aarch64::{
    float32x4_t, vaddq_f32, vcombine_u16, vcvtnq_s32_f32, vcvtq_f32_u32, vdupq_n_f32, vld1q_f32,
    vmovl_u16, vmulq_f32, vqmovn_u16, vqmovun_s32, vst1q_f32,
};

use super::GAUSSIAN_7;

#[target_feature(enable = "neon")]
fn widen4(bytes: &[u8]) -> float32x4_t {
    let words: [u16; 4] = core::array::from_fn(|i| u16::from(bytes[i]));
    // SAFETY: `words` holds 4 halfwords.
    let v = unsafe { core::arch::aarch64::vld1_u16(words.as_ptr()) };
    vcvtq_f32_u32(vmovl_u16(v))
}

pub(crate) fn blur_row(src: &[u8], dst: &mut [f32]) -> usize {
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { blur_row_neon(src, dst) }
}

pub(crate) fn blur_column(rows: &[&[f32]; 7], dst: &mut [u8]) -> usize {
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { blur_column_neon(rows, dst) }
}

#[target_feature(enable = "neon")]
unsafe fn blur_row_neon(src: &[u8], dst: &mut [f32]) -> usize {
    let k = GAUSSIAN_7.map(|v| vdupq_n_f32(v));
    let mut x = 0;
    while x + 4 <= dst.len() {
        let mut sum = vmulq_f32(k[0], widen4(&src[x..x + 4]));
        for i in 1..7 {
            sum = vaddq_f32(sum, vmulq_f32(k[i], widen4(&src[x + i..x + i + 4])));
        }
        let out = &mut dst[x..x + 4];
        // SAFETY: `out` holds 4 floats.
        unsafe { vst1q_f32(out.as_mut_ptr(), sum) };
        x += 4;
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
    let mut x = 0;
    while x + 4 <= dst.len() {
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
        // Round half to even, then saturate to u8.
        let halves = vqmovun_s32(vcvtnq_s32_f32(sum));
        let bytes = vqmovn_u16(vcombine_u16(halves, halves));
        let mut lanes = [0u8; 8];
        // SAFETY: `lanes` holds 8 bytes.
        unsafe { core::arch::aarch64::vst1_u8(lanes.as_mut_ptr(), bytes) };
        dst[x..x + 4].copy_from_slice(&lanes[..4]);
        x += 4;
    }
    x
}
