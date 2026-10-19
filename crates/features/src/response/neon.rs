#![allow(unsafe_code)]
//! The corner-response row kernels on NEON: 4-lane `f32` derivatives,
//! 2-lane `f64` column sums, in the scalar order (no fused multiply-add).

use core::arch::aarch64::{
    float32x4_t, int16x8_t, vaddq_f32, vaddq_f64, vaddq_s16, vcombine_f32, vcvt_f32_f64,
    vcvtq_f32_s32, vdupq_n_f32, vget_high_s16, vget_low_s16, vld1_u8, vld1q_f64, vmovl_s16,
    vmovl_u8, vmulq_f32, vreinterpretq_s16_u16, vsqrtq_f32, vst1q_f32, vst1q_f64, vsubq_f32,
    vsubq_f64, vsubq_s16,
};

use super::CornerMeasure;

/// The two halves of 8 `i16` lanes as `f32` vectors.
#[target_feature(enable = "neon")]
fn to_f32(v: int16x8_t) -> [float32x4_t; 2] {
    [
        vcvtq_f32_s32(vmovl_s16(vget_low_s16(v))),
        vcvtq_f32_s32(vmovl_s16(vget_high_s16(v))),
    ]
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

/// Eight pixels a step: the bytes widened to `i16` once (the differences
/// and their sums are exact there), then each lane's `f32` operations in
/// the scalar order.
#[target_feature(enable = "neon")]
unsafe fn cov_row_neon(rows: [&[u8]; 3], scale: f32, outputs: [&mut [f32]; 3]) -> usize {
    let width = rows[1].len();
    let [cxx, cxy, cyy] = outputs;
    let (s1, s2) = (vdupq_n_f32(scale), vdupq_n_f32(scale * 2.0));
    let load = |row: &[u8], at: usize| -> int16x8_t {
        let bytes = &row[at..at + 8];
        // SAFETY: `bytes` holds 8 bytes.
        vreinterpretq_s16_u16(vmovl_u8(unsafe { vld1_u8(bytes.as_ptr()) }))
    };
    let store = |out: &mut [f32], x: usize, v: [float32x4_t; 2]| {
        let lanes = &mut out[x..x + 8];
        // SAFETY: `lanes` holds 8 floats.
        unsafe {
            vst1q_f32(lanes.as_mut_ptr(), v[0]);
            vst1q_f32(lanes.as_mut_ptr().add(4), v[1]);
        }
    };
    let mut x = 1;
    while x + 8 < width {
        // (left, centre, right) of a row.
        let three = |row: &[u8]| (load(row, x - 1), load(row, x), load(row, x + 1));
        let (r0, r1, r2) = (three(rows[0]), three(rows[1]), three(rows[2]));
        let outer = to_f32(vaddq_s16(vsubq_s16(r0.2, r0.0), vsubq_s16(r2.2, r2.0)));
        let inner = to_f32(vsubq_s16(r1.2, r1.0));
        let scaled = |row: (int16x8_t, int16x8_t, int16x8_t)| {
            let (l, c, r) = (to_f32(row.0), to_f32(row.1), to_f32(row.2));
            [0, 1].map(|h| {
                vaddq_f32(
                    vaddq_f32(vmulq_f32(l[h], s1), vmulq_f32(c[h], s2)),
                    vmulq_f32(r[h], s1),
                )
            })
        };
        let (below, above) = (scaled(r2), scaled(r0));
        let dx = [0, 1].map(|h| vaddq_f32(vmulq_f32(outer[h], s1), vmulq_f32(inner[h], s2)));
        let dy = [0, 1].map(|h| vsubq_f32(below[h], above[h]));
        store(cxx, x, [0, 1].map(|h| vmulq_f32(dx[h], dx[h])));
        store(cxy, x, [0, 1].map(|h| vmulq_f32(dx[h], dy[h])));
        store(cyy, x, [0, 1].map(|h| vmulq_f32(dy[h], dy[h])));
        x += 8;
    }
    x
}

/// Four outputs a step: per product, two 2-lane `f64` column sums gain the
/// new row sums, narrow to `f32` for the response, and lose the oldest row
/// sums (the scalar order); the response in 4 `f32` lanes.
#[target_feature(enable = "neon")]
unsafe fn column_response_neon(
    sums: [&mut [f64]; 3],
    added: [&[f64]; 3],
    removed: [&[f64]; 3],
    measure: CornerMeasure,
    dst: &mut [f32],
) -> usize {
    let [sxx, sxy, syy] = sums;
    let n = dst.len().min(sxx.len()).min(sxy.len()).min(syy.len()).min(
        added
            .iter()
            .chain(&removed)
            .map(|v| v.len())
            .min()
            .unwrap_or(0),
    );
    let half = vdupq_n_f32(0.5);
    // One product's 4 outputs: its column sums updated, the new sums as f32.
    #[inline(always)]
    fn channel(sums: &mut [f64], add: &[f64], rem: &[f64], x: usize) -> float32x4_t {
        let (s, a, r) = (&mut sums[x..x + 4], &add[x..x + 4], &rem[x..x + 4]);
        // SAFETY: each slice holds 4 doubles; NEON is the AArch64 baseline.
        unsafe {
            let lo = vaddq_f64(vld1q_f64(s.as_ptr()), vld1q_f64(a.as_ptr()));
            let hi = vaddq_f64(vld1q_f64(s.as_ptr().add(2)), vld1q_f64(a.as_ptr().add(2)));
            vst1q_f64(s.as_mut_ptr(), vsubq_f64(lo, vld1q_f64(r.as_ptr())));
            vst1q_f64(
                s.as_mut_ptr().add(2),
                vsubq_f64(hi, vld1q_f64(r.as_ptr().add(2))),
            );
            vcombine_f32(vcvt_f32_f64(lo), vcvt_f32_f64(hi))
        }
    }
    let mut x = 0;
    while x + 4 <= n {
        let (a, b, c) = (
            channel(sxx, added[0], removed[0], x),
            channel(sxy, added[1], removed[1], x),
            channel(syy, added[2], removed[2], x),
        );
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
