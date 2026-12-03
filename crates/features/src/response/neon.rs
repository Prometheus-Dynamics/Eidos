#![allow(unsafe_code)]
//! The corner-response row kernels on NEON: 4-lane `f32` derivatives,
//! 2-lane `f64` column sums, in the scalar order (no fused multiply-add).

use core::arch::aarch64::{
    float32x4_t, int16x8_t, vaddq_f32, vaddq_f64, vaddq_s16, vcombine_f32, vcvt_f32_f64,
    vcvt_f64_f32, vcvt_high_f64_f32, vcvtq_f32_s32, vdupq_n_f32, vextq_f32, vextq_f64, vextq_s16,
    vget_high_s16, vget_low_f32, vget_low_s16, vld1_f32, vld1_u8, vld1q_f32, vld1q_f64, vld1q_s16,
    vmovl_s16, vmovl_u8, vmulq_f32, vreinterpretq_s16_u16, vsqrtq_f32, vst1q_f32, vst1q_f64,
    vsubq_f32, vsubq_f64, vsubq_s16,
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

pub(crate) fn row_sums_bs3(ext: &[f32], out: &mut [f64]) -> usize {
    let n = out.len();
    if n == 0 || ext.len() < n + 2 {
        return 0;
    }
    // SAFETY: NEON is part of the AArch64 baseline; `ext` holds `n + 2` values.
    unsafe { row_sums_bs3_neon(ext, out) }
}

#[target_feature(enable = "neon")]
unsafe fn row_sums_bs3_neon(ext: &[f32], out: &mut [f64]) -> usize {
    let n = out.len();
    let k = n / 4 * 4;
    if k == 0 {
        return 0;
    }
    let ep = ext.as_ptr();
    let dp = out.as_mut_ptr();
    // SAFETY: `k >= 4` and `ext.len() >= n + 2 >= k + 2 >= 6`.
    unsafe {
        let f_init = vld1q_f32(ep);
        let mut p_lo = vcvt_f64_f32(vget_low_f32(f_init));
        let mut p_hi = vcvt_high_f64_f32(f_init);
        let mut i = 0;
        while i + 4 < k {
            let f_next = vld1q_f32(ep.add(i + 4));
            let n_lo = vcvt_f64_f32(vget_low_f32(f_next));
            let n_hi = vcvt_high_f64_f32(f_next);
            let a1 = vextq_f64::<1>(p_lo, p_hi);
            let lo = vaddq_f64(vaddq_f64(p_lo, a1), p_hi);
            let b1 = vextq_f64::<1>(p_hi, n_lo);
            let hi = vaddq_f64(vaddq_f64(p_hi, b1), n_lo);
            vst1q_f64(dp.add(i), lo);
            vst1q_f64(dp.add(i + 2), hi);
            p_lo = n_lo;
            p_hi = n_hi;
            i += 4;
        }
        let n_lo = vcvt_f64_f32(vld1_f32(ep.add(k)));
        let a1 = vextq_f64::<1>(p_lo, p_hi);
        let lo = vaddq_f64(vaddq_f64(p_lo, a1), p_hi);
        let b1 = vextq_f64::<1>(p_hi, n_lo);
        let hi = vaddq_f64(vaddq_f64(p_hi, b1), n_lo);
        vst1q_f64(dp.add(i), lo);
        vst1q_f64(dp.add(i + 2), hi);
    }
    k
}

pub(crate) fn widen_differences(leaving: &[f32], entering: &[f32], out: &mut [f64]) -> usize {
    let n = out.len();
    if n == 0 || leaving.len() < n || entering.len() < n {
        return 0;
    }
    // SAFETY: NEON is part of the AArch64 baseline; all slices hold `n` values.
    unsafe { widen_differences_neon(leaving, entering, out) }
}

#[target_feature(enable = "neon")]
unsafe fn widen_differences_neon(leaving: &[f32], entering: &[f32], out: &mut [f64]) -> usize {
    let n = out.len();
    let k = n / 4 * 4;
    let lp = leaving.as_ptr();
    let rp = entering.as_ptr();
    let dp = out.as_mut_ptr();
    let mut i = 0;
    while i < k {
        // SAFETY: `i + 4 <= k <= n`, inside all three slices.
        unsafe {
            let l = vld1q_f32(lp.add(i));
            let r = vld1q_f32(rp.add(i));
            vst1q_f64(
                dp.add(i),
                vsubq_f64(vcvt_f64_f32(vget_low_f32(r)), vcvt_f64_f32(vget_low_f32(l))),
            );
            vst1q_f64(
                dp.add(i + 2),
                vsubq_f64(vcvt_high_f64_f32(r), vcvt_high_f64_f32(l)),
            );
        }
        i += 4;
    }
    k
}

pub(crate) fn column_response_bs3(
    r0: [&[f64]; 3],
    r1: [&[f64]; 3],
    r2: [&[f64]; 3],
    measure: CornerMeasure,
    dst: &mut [f32],
) -> usize {
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { column_response_bs3_neon(r0, r1, r2, measure, dst) }
}

#[target_feature(enable = "neon")]
unsafe fn column_response_bs3_neon(
    r0: [&[f64]; 3],
    r1: [&[f64]; 3],
    r2: [&[f64]; 3],
    measure: CornerMeasure,
    dst: &mut [f32],
) -> usize {
    let n = dst.len().min(
        r0.iter()
            .chain(&r1)
            .chain(&r2)
            .map(|v| v.len())
            .min()
            .unwrap_or(0),
    );
    let half = vdupq_n_f32(0.5);
    #[inline(always)]
    fn sum3_4(a: &[f64], b: &[f64], c: &[f64], x: usize) -> float32x4_t {
        // SAFETY: `x + 4 <= n`, inside all three slices; NEON is the AArch64 baseline.
        unsafe {
            let lo = vaddq_f64(
                vaddq_f64(vld1q_f64(a.as_ptr().add(x)), vld1q_f64(b.as_ptr().add(x))),
                vld1q_f64(c.as_ptr().add(x)),
            );
            let hi = vaddq_f64(
                vaddq_f64(
                    vld1q_f64(a.as_ptr().add(x + 2)),
                    vld1q_f64(b.as_ptr().add(x + 2)),
                ),
                vld1q_f64(c.as_ptr().add(x + 2)),
            );
            vcombine_f32(vcvt_f32_f64(lo), vcvt_f32_f64(hi))
        }
    }
    let mut x = 0;
    while x + 4 <= n {
        let (a, b, c) = (
            sum3_4(r0[0], r1[0], r2[0], x),
            sum3_4(r0[1], r1[1], r2[1], x),
            sum3_4(r0[2], r1[2], r2[2], x),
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
        // SAFETY: `x + 4 <= n <= dst.len()`.
        unsafe { vst1q_f32(dst.as_mut_ptr().add(x), response) };
        x += 4;
    }
    x
}

/// Eight pixels a step with a sliding window: each row is loaded and widened
/// once per pixel (3 loads instead of 8), and the `s1`-scaled values of rows 0
/// and 2 are reused across the 3-tap horizontal filter via `vextq_f32`.
#[target_feature(enable = "neon")]
unsafe fn cov_row_neon(rows: [&[u8]; 3], scale: f32, outputs: [&mut [f32]; 3]) -> usize {
    let width = rows[1].len();
    if width < 10 || !(scale.abs() >= 1e-30 && scale.abs() <= 1e30) {
        return 1;
    }
    let [cxx, cxy, cyy] = outputs;
    let (s1, s2) = (vdupq_n_f32(scale), vdupq_n_f32(scale * 2.0));
    let load = |row: &[u8], at: usize| -> int16x8_t {
        let bytes = &row[at..at + 8];
        // SAFETY: `bytes` holds 8 bytes.
        vreinterpretq_s16_u16(vmovl_u8(unsafe { vld1_u8(bytes.as_ptr()) }))
    };
    let init_i16 = |row: &[u8]| -> int16x8_t {
        let arr = [0i16, 0, 0, 0, 0, 0, i16::from(row[0]), i16::from(row[1])];
        // SAFETY: `arr` holds 8 lanes.
        unsafe { vld1q_s16(arr.as_ptr()) }
    };
    let init_s1 = |row: &[u8]| -> float32x4_t {
        let arr = [
            0.0f32,
            0.0,
            f32::from(row[0]) * scale,
            f32::from(row[1]) * scale,
        ];
        // SAFETY: `arr` holds 4 lanes.
        unsafe { vld1q_f32(arr.as_ptr()) }
    };
    let store = |out: &mut [f32], x: usize, v: [float32x4_t; 2]| {
        let lanes = &mut out[x..x + 8];
        // SAFETY: `lanes` holds 8 floats.
        unsafe {
            vst1q_f32(lanes.as_mut_ptr(), v[0]);
            vst1q_f32(lanes.as_mut_ptr().add(4), v[1]);
        }
    };
    let mut p0_i16 = init_i16(rows[0]);
    let mut p1_i16 = init_i16(rows[1]);
    let mut p2_i16 = init_i16(rows[2]);
    let mut p0_s1_hi = init_s1(rows[0]);
    let mut p2_s1_hi = init_s1(rows[2]);
    let mut x = 1;
    while x + 8 < width {
        let n0 = load(rows[0], x + 1);
        let n1 = load(rows[1], x + 1);
        let n2 = load(rows[2], x + 1);
        let l0 = vextq_s16::<6>(p0_i16, n0);
        let l1 = vextq_s16::<6>(p1_i16, n1);
        let l2 = vextq_s16::<6>(p2_i16, n2);
        let outer = to_f32(vaddq_s16(vsubq_s16(n0, l0), vsubq_s16(n2, l2)));
        let inner = to_f32(vsubq_s16(n1, l1));
        p0_i16 = n0;
        p1_i16 = n1;
        p2_i16 = n2;

        let r0_f = to_f32(n0);
        let r0_s1 = [vmulq_f32(r0_f[0], s1), vmulq_f32(r0_f[1], s1)];
        let r2_f = to_f32(n2);
        let r2_s1 = [vmulq_f32(r2_f[0], s1), vmulq_f32(r2_f[1], s1)];

        let a_l0 = vextq_f32::<2>(p0_s1_hi, r0_s1[0]);
        let a_l1 = vextq_f32::<2>(r0_s1[0], r0_s1[1]);
        let a_c0 = vextq_f32::<3>(p0_s1_hi, r0_s1[0]);
        let a_c1 = vextq_f32::<3>(r0_s1[0], r0_s1[1]);
        let above = [
            vaddq_f32(vaddq_f32(a_l0, vaddq_f32(a_c0, a_c0)), r0_s1[0]),
            vaddq_f32(vaddq_f32(a_l1, vaddq_f32(a_c1, a_c1)), r0_s1[1]),
        ];
        p0_s1_hi = r0_s1[1];

        let b_l0 = vextq_f32::<2>(p2_s1_hi, r2_s1[0]);
        let b_l1 = vextq_f32::<2>(r2_s1[0], r2_s1[1]);
        let b_c0 = vextq_f32::<3>(p2_s1_hi, r2_s1[0]);
        let b_c1 = vextq_f32::<3>(r2_s1[0], r2_s1[1]);
        let below = [
            vaddq_f32(vaddq_f32(b_l0, vaddq_f32(b_c0, b_c0)), r2_s1[0]),
            vaddq_f32(vaddq_f32(b_l1, vaddq_f32(b_c1, b_c1)), r2_s1[1]),
        ];
        p2_s1_hi = r2_s1[1];

        let dx = [
            vaddq_f32(vmulq_f32(outer[0], s1), vmulq_f32(inner[0], s2)),
            vaddq_f32(vmulq_f32(outer[1], s1), vmulq_f32(inner[1], s2)),
        ];
        let dy = [
            vsubq_f32(below[0], above[0]),
            vsubq_f32(below[1], above[1]),
        ];
        store(cxx, x, [vmulq_f32(dx[0], dx[0]), vmulq_f32(dx[1], dx[1])]);
        store(cxy, x, [vmulq_f32(dx[0], dy[0]), vmulq_f32(dx[1], dy[1])]);
        store(cyy, x, [vmulq_f32(dy[0], dy[0]), vmulq_f32(dy[1], dy[1])]);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::response::{column_response_scalar, cov_row_scalar};

    fn bytes(n: usize, seed: u64) -> Vec<u8> {
        let mut state = seed | 1;
        (0..n)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                state as u8
            })
            .collect()
    }

    /// Doubles with fractions, so the narrowing to `f32` rounds.
    fn doubles(n: usize, seed: u64) -> Vec<f64> {
        let mut state = seed | 1;
        (0..n)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                (state % 4_000_000) as f64 / 7.0
            })
            .collect()
    }

    /// The NEON derivative kernel writes `1..done`, the scalar pass finishes
    /// the row, and the row equals the scalar row (column 0 is scalar, as in
    /// `cov_row`). Covers odd widths and tails.
    #[test]
    fn neon_good_features_matches_scalar_cov_row() {
        crate::accel::conform(
            "eidos.features.good_features",
            daedalus_accel::Backend::Neon64,
            || {
                let mut covered = 0;
                for width in [3usize, 4, 9, 13, 17, 33, 35, 41, 67] {
                    for (seed, scale) in [(1u64, 1.0f32 / 12.0), (2, 0.25), (3, 1.0 / 3.0)] {
                        let data: [Vec<u8>; 3] = core::array::from_fn(|i| {
                            bytes(width, seed * 101 + width as u64 + i as u64)
                        });
                        let refs = [&data[0][..], &data[1][..], &data[2][..]];
                        let mut want: [Vec<f32>; 3] = core::array::from_fn(|_| vec![0f32; width]);
                        cov_row_scalar(refs, scale, 0..width, want.each_mut().map(|v| &mut v[..]));
                        let mut got: [Vec<f32>; 3] = core::array::from_fn(|_| vec![0f32; width]);
                        cov_row_scalar(refs, scale, 0..1, got.each_mut().map(|v| &mut v[..]));
                        let done = cov_row(refs, scale, got.each_mut().map(|v| &mut v[..]));
                        assert!(done <= width, "width {width}");
                        covered += done.saturating_sub(1);
                        let tail = done.max(1)..width;
                        cov_row_scalar(refs, scale, tail, got.each_mut().map(|v| &mut v[..]));
                        assert_eq!(got, want, "width {width} seed {seed} done {done}");
                    }
                }
                assert!(covered > 0, "the NEON kernel covered no columns");
            },
        );
    }

    /// The NEON column-sum kernel (4 lanes) with the scalar tail equals the
    /// scalar column responses and sums, for both measures.
    #[test]
    fn neon_good_features_matches_scalar_column_response() {
        crate::accel::conform(
            "eidos.features.good_features",
            daedalus_accel::Backend::Neon64,
            || {
                let mut covered = 0;
                for n in [4usize, 7, 8, 9, 12, 17, 33, 41] {
                    for measure in [
                        CornerMeasure::MinEigenValue,
                        CornerMeasure::Harris { k: 0.04 },
                    ] {
                        for seed in 1..4u64 {
                            let base: [Vec<f64>; 3] =
                                core::array::from_fn(|i| doubles(n, seed + i as u64));
                            let add: [Vec<f64>; 3] =
                                core::array::from_fn(|i| doubles(n, 10 + seed + i as u64));
                            let rem: [Vec<f64>; 3] =
                                core::array::from_fn(|i| doubles(n, 20 + seed + i as u64));
                            let (a, r) = (
                                add.each_ref().map(|v| &v[..]),
                                rem.each_ref().map(|v| &v[..]),
                            );
                            let mut want_sums = base.clone();
                            let mut want = vec![0f32; n];
                            column_response_scalar(
                                want_sums.each_mut().map(|v| &mut v[..]),
                                a,
                                r,
                                measure,
                                &mut want,
                                0,
                            );
                            let mut got_sums = base.clone();
                            let mut got = vec![0f32; n];
                            let done = column_response(
                                got_sums.each_mut().map(|v| &mut v[..]),
                                a,
                                r,
                                measure,
                                &mut got,
                            );
                            assert!(done <= n, "n {n}");
                            covered += done;
                            column_response_scalar(
                                got_sums.each_mut().map(|v| &mut v[..]),
                                a,
                                r,
                                measure,
                                &mut got,
                                done,
                            );
                            assert_eq!(got, want, "n {n} seed {seed} done {done}");
                            assert_eq!(got_sums, want_sums, "sums n {n} seed {seed}");
                        }
                    }
                }
                assert!(covered > 0, "the NEON kernel covered no columns");
            },
        );
    }
}
