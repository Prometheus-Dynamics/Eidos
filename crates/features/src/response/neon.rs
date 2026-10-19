#![allow(unsafe_code)]
//! The corner-response row kernels on NEON: 4-lane `f32` derivatives,
//! 2-lane `f64` column sums, in the scalar order (no fused multiply-add).

use core::arch::aarch64::{
    float32x4_t, float64x2_t, vaddq_f32, vaddq_f64, vcombine_f32, vcvt_f32_f64, vcvtq_f32_s32,
    vdupq_n_f32, vld1q_f64, vld1q_s32, vmulq_f32, vsqrtq_f32, vst1q_f32, vst1q_f64, vsubq_f32,
    vsubq_f64,
};

use super::CornerMeasure;

#[target_feature(enable = "neon")]
fn lanes_i32(v: [i32; 4]) -> float32x4_t {
    // SAFETY: `v` holds 4 words.
    vcvtq_f32_s32(unsafe { vld1q_s32(v.as_ptr()) })
}

pub(crate) fn cov_row(rows: [&[u8]; 3], scale: f32, outputs: [&mut [f32]; 3]) -> usize {
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { cov_row_neon(rows, scale, outputs) }
}

pub(crate) fn column_response(
    sums: [&mut [f64]; 3],
    added: [&[f64]; 3],
    removed: [&[f64]; 3],
    measure: CornerMeasure,
    dst: &mut [f32],
) -> usize {
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { column_response_neon(sums, added, removed, measure, dst) }
}

#[target_feature(enable = "neon")]
unsafe fn cov_row_neon(rows: [&[u8]; 3], scale: f32, outputs: [&mut [f32]; 3]) -> usize {
    let width = rows[1].len();
    let [cxx, cxy, cyy] = outputs;
    let (s1, s2) = (vdupq_n_f32(scale), vdupq_n_f32(scale * 2.0));
    let px = |row: &[u8], x: usize| core::array::from_fn::<i32, 4, _>(|i| i32::from(row[x + i]));
    let diff = |row: &[u8], x: usize| {
        core::array::from_fn::<i32, 4, _>(|i| i32::from(row[x + 1 + i]) - i32::from(row[x - 1 + i]))
    };
    let store = |out: &mut [f32], x: usize, v: float32x4_t| {
        let lanes = &mut out[x..x + 4];
        // SAFETY: `lanes` holds 4 floats.
        unsafe { vst1q_f32(lanes.as_mut_ptr(), v) }
    };
    let mut x = 1;
    while x + 4 < width {
        let (d0, d1, d2) = (diff(rows[0], x), diff(rows[1], x), diff(rows[2], x));
        let outer = lanes_i32(core::array::from_fn(|i| d0[i] + d2[i]));
        let dx = vaddq_f32(vmulq_f32(outer, s1), vmulq_f32(lanes_i32(d1), s2));
        let scaled = |row: &[u8]| {
            vaddq_f32(
                vaddq_f32(
                    vmulq_f32(lanes_i32(px(row, x - 1)), s1),
                    vmulq_f32(lanes_i32(px(row, x)), s2),
                ),
                vmulq_f32(lanes_i32(px(row, x + 1)), s1),
            )
        };
        let dy = vsubq_f32(scaled(rows[2]), scaled(rows[0]));
        store(cxx, x, vmulq_f32(dx, dx));
        store(cxy, x, vmulq_f32(dx, dy));
        store(cyy, x, vmulq_f32(dy, dy));
        x += 4;
    }
    x
}

#[target_feature(enable = "neon")]
unsafe fn column_response_neon(
    sums: [&mut [f64]; 3],
    added: [&[f64]; 3],
    removed: [&[f64]; 3],
    measure: CornerMeasure,
    dst: &mut [f32],
) -> usize {
    let load = |v: &[f64], x: usize| -> float64x2_t {
        let lanes = &v[x..x + 2];
        // SAFETY: `lanes` holds 2 doubles.
        unsafe { vld1q_f64(lanes.as_ptr()) }
    };
    let store = |v: &mut [f64], x: usize, value: float64x2_t| {
        let lanes = &mut v[x..x + 2];
        // SAFETY: `lanes` holds 2 doubles.
        unsafe { vst1q_f64(lanes.as_mut_ptr(), value) }
    };
    let [sxx, sxy, syy] = sums;
    let half = vdupq_n_f32(0.5);
    let mut x = 0;
    while x + 4 <= dst.len() {
        let mut narrow = [vdupq_n_f32(0.0); 3];
        for (channel, (sums, (add, rem))) in [&mut *sxx, &mut *sxy, &mut *syy]
            .into_iter()
            .zip(added.iter().zip(removed.iter()))
            .enumerate()
        {
            let lo = vaddq_f64(load(sums, x), load(add, x));
            let hi = vaddq_f64(load(sums, x + 2), load(add, x + 2));
            narrow[channel] = vcombine_f32(vcvt_f32_f64(lo), vcvt_f32_f64(hi));
            store(sums, x, vsubq_f64(lo, load(rem, x)));
            store(sums, x + 2, vsubq_f64(hi, load(rem, x + 2)));
        }
        let [a, b, c] = narrow;
        let response = match measure {
            CornerMeasure::MinEigenValue => {
                let (a, c) = (vmulq_f32(a, half), vmulq_f32(c, half));
                let t = vsubq_f32(a, c);
                vsubq_f32(
                    vaddq_f32(a, c),
                    vsqrtq_f32(vaddq_f32(vmulq_f32(t, t), vmulq_f32(b, b))),
                )
            }
            CornerMeasure::Harris { k } => {
                let ac = vaddq_f32(a, c);
                vsubq_f32(
                    vsubq_f32(vmulq_f32(a, c), vmulq_f32(b, b)),
                    vmulq_f32(vmulq_f32(vdupq_n_f32(k), ac), ac),
                )
            }
        };
        let out = &mut dst[x..x + 4];
        // SAFETY: `out` holds 4 floats.
        unsafe { vst1q_f32(out.as_mut_ptr(), response) };
        x += 4;
    }
    x
}
