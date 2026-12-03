#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The padded block's voxel decode and the trilinear TSDF lookup in NEON
//! (opt-in `neon` feature). Written, untested on board.
//!
//! Four voxels of a run are one register: the weight test, the decode and
//! the NaN of unobserved voxels in lanes, the observed and negative bits
//! read from the compare masks. The conversions are exact and the divisions
//! round to nearest even, as the scalar `f32` divisions do, so every value is
//! the scalar value bit for bit. The ray march's trilinear lookup is four
//! lerps along x in one register, then two along y; the last along z is
//! plain `f32`. Each lerp is the scalar `a + (b - a) * t` (no fused steps).

use core::arch::aarch64::*;

use crate::volume::{GREY_SCALE, TSDF_SCALE};

/// The longest run (a block row).
const MAX_RUN: usize = 16;

/// NEON is baseline on AArch64.
#[inline(always)]
pub(crate) fn available() -> bool {
    true
}

/// A run of `Pad::gather`: `out[i]` is the decoded distance of voxel `i`
/// where its weight is positive and at least `min_weight` after scaling,
/// NaN elsewhere. Returns the observed and the negative bits (bit `i` for
/// voxel `i`).
#[allow(dead_code)]
pub(super) fn decode_run(
    weights: &[u16],
    values: &[i16],
    weight_scale: f32,
    min_weight: f32,
    out: &mut [f32],
) -> (u16, u16) {
    let min_code = super::min_weight_code(weight_scale, min_weight, u32::from(u16::MAX));
    decode_run_code(weights, values, min_code, out)
}

/// [`decode_run`] with a precomputed exact integer threshold `min_code`.
pub(super) fn decode_run_code(
    weights: &[u16],
    values: &[i16],
    min_code: u32,
    out: &mut [f32],
) -> (u16, u16) {
    let n = out.len();
    assert!(n <= MAX_RUN && weights.len() >= n && values.len() >= n);
    let (mut observed, mut negative) = (0u16, 0u16);
    let mut i = 0usize;
    while i < n {
        // A partial tail runs one full lane set over padded copies.
        let take = (n - i).min(4);
        let (mut w, mut v) = ([0u16; 4], [0i16; 4]);
        w[..take].copy_from_slice(&weights[i..i + take]);
        v[..take].copy_from_slice(&values[i..i + take]);
        // SAFETY: NEON is baseline on AArch64; the lanes read the local arrays.
        let (decoded, obs, neg) = unsafe { decode_four(w, v, min_code) };
        out[i..i + take].copy_from_slice(&decoded[..take]);
        let keep = (1u16 << take) - 1;
        observed |= (obs & keep) << i;
        negative |= (neg & keep) << i;
        i += take;
    }
    (observed, negative)
}

#[target_feature(enable = "neon")]
unsafe fn decode_four(weights: [u16; 4], values: [i16; 4], min_code: u32) -> ([f32; 4], u16, u16) {
    const BITS: [u32; 4] = [1, 2, 4, 8];
    let weight = vmovl_u16(vld1_u16(weights.as_ptr()));
    let observed = vcgeq_u32(weight, vdupq_n_u32(min_code));
    let value = vmovl_s16(vld1_s16(values.as_ptr()));
    let negative = vandq_u32(vcltzq_s32(value), observed);
    let decoded = vdivq_f32(vcvtq_f32_s32(value), vdupq_n_f32(TSDF_SCALE));
    let lanes = vbslq_f32(
        observed,
        decoded,
        vreinterpretq_f32_u32(vdupq_n_u32(f32::NAN.to_bits())),
    );
    let mut out = [0f32; 4];
    vst1q_f32(out.as_mut_ptr(), lanes);
    let bit = vld1q_u32(BITS.as_ptr());
    (
        out,
        vaddvq_u32(vandq_u32(observed, bit)) as u16,
        vaddvq_u32(vandq_u32(negative, bit)) as u16,
    )
}

/// A run of grey values: `out[i] = src[i] / GREY_SCALE`.
#[allow(dead_code)]
pub(super) fn decode_grey_run(src: &[u16], out: &mut [f32]) {
    let n = out.len();
    assert!(n <= MAX_RUN && src.len() >= n);
    let mut i = 0usize;
    while i < n {
        let take = (n - i).min(4);
        let mut g = [0u16; 4];
        g[..take].copy_from_slice(&src[i..i + take]);
        // SAFETY: NEON is baseline on AArch64; the lanes read the local array.
        let lanes = unsafe { grey_four(g) };
        out[i..i + take].copy_from_slice(&lanes[..take]);
        i += take;
    }
}

#[target_feature(enable = "neon")]
unsafe fn grey_four(src: [u16; 4]) -> [f32; 4] {
    let wide = vcvtq_f32_u32(vmovl_u16(vld1_u16(src.as_ptr())));
    let mut out = [0f32; 4];
    vst1q_f32(out.as_mut_ptr(), vdivq_f32(wide, vdupq_n_f32(GREY_SCALE)));
    out
}

/// The trilinear value of eight corners (x in bit 0, y in bit 1, z in bit 2
/// of the index): along x, then y, then z.
pub(crate) fn trilinear(values: &[f32; 8], frac: [f32; 3]) -> f32 {
    // SAFETY: NEON is baseline on AArch64; the loads read the local array.
    unsafe { trilinear_lanes(values, frac) }
}

#[target_feature(enable = "neon")]
unsafe fn trilinear_lanes(values: &[f32; 8], [fx, fy, fz]: [f32; 3]) -> f32 {
    let lower = [values[0], values[2], values[4], values[6]];
    let upper = [values[1], values[3], values[5], values[7]];
    let (a, b) = (vld1q_f32(lower.as_ptr()), vld1q_f32(upper.as_ptr()));
    // [x00, x10, x01, x11]
    let x = vaddq_f32(a, vmulq_n_f32(vsubq_f32(b, a), fx));
    // [x00, x01] and [x10, x11]
    let y_low = vuzp1_f32(vget_low_f32(x), vget_high_f32(x));
    let y_high = vuzp2_f32(vget_low_f32(x), vget_high_f32(x));
    let y = vadd_f32(y_low, vmul_n_f32(vsub_f32(y_high, y_low), fy));
    let (y0, y1) = (vget_lane_f32::<0>(y), vget_lane_f32::<1>(y));
    y0 + (y1 - y0) * fz
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use super::*;
    use crate::volume::{decode_grey, decode_tsdf};

    fn noise(seed: &mut u64) -> u64 {
        *seed ^= *seed << 13;
        *seed ^= *seed >> 7;
        *seed ^= *seed << 17;
        *seed
    }

    #[test]
    fn neon_trilinear_matches_scalar_exactly() {
        crate::accel::conform(
            "eidos.reconstruction.tsdf_raycast",
            daedalus_accel::Backend::Neon64,
            || {
                let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
                let mut seed = 0x0f1e_2d3c_4b5a_6978u64;
                for _ in 0..4096 {
                    let v: [f32; 8] =
                        core::array::from_fn(|_| noise(&mut seed) as i16 as f32 / 32767.0);
                    let f: [f32; 3] =
                        core::array::from_fn(|_| (noise(&mut seed) % 4097) as f32 / 4096.0);
                    let x00 = lerp(v[0], v[1], f[0]);
                    let x10 = lerp(v[2], v[3], f[0]);
                    let x01 = lerp(v[4], v[5], f[0]);
                    let x11 = lerp(v[6], v[7], f[0]);
                    let want = lerp(lerp(x00, x10, f[1]), lerp(x01, x11, f[1]), f[2]);
                    assert_eq!(trilinear(&v, f).to_bits(), want.to_bits());
                }
            },
        );
    }

    #[test]
    fn neon_pad_runs_match_scalar_exactly() {
        crate::accel::conform(
            "eidos.reconstruction.marching_cubes",
            daedalus_accel::Backend::Neon64,
            || {
                let mut seed = 0x0123_4567_89ab_cdefu64;
                for round in 0..400 {
                    let n = round % (MAX_RUN + 1);
                    let weights: Vec<u16> = (0..n)
                        .map(|_| match noise(&mut seed) % 4 {
                            0 => 0,
                            1 => (noise(&mut seed) % 4) as u16,
                            _ => noise(&mut seed) as u16,
                        })
                        .collect();
                    let values: Vec<i16> = (0..n)
                        .map(|_| match noise(&mut seed) % 5 {
                            0 => 0,
                            1 => i16::MAX,
                            2 => i16::MIN,
                            _ => noise(&mut seed) as i16,
                        })
                        .collect();
                    let greys: Vec<u16> = (0..n).map(|_| noise(&mut seed) as u16).collect();
                    let weight_scale = [1.0f32, 65535.0 / 64.0, 3.7][round % 3];
                    let min_weight = [0.0f32, 0.5, 2.0, 1e-3][round % 4];
                    let (mut so, mut sn) = (0u16, 0u16);
                    let scalar: Vec<f32> = (0..n)
                        .map(|i| {
                            let (weight, value) = (weights[i], values[i]);
                            let v = if weight > 0 && f32::from(weight) / weight_scale >= min_weight
                            {
                                decode_tsdf(value)
                            } else {
                                f32::NAN
                            };
                            so |= u16::from(!v.is_nan()) << i;
                            sn |= u16::from(v < 0.0) << i;
                            v
                        })
                        .collect();
                    let mut lanes = alloc::vec![0.0f32; n];
                    let (lo, ln) =
                        decode_run(&weights, &values, weight_scale, min_weight, &mut lanes);
                    let bits = |v: &[f32]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
                    assert_eq!(
                        (bits(&scalar), so, sn),
                        (bits(&lanes), lo, ln),
                        "run {round}"
                    );
                    let scalar: Vec<f32> = greys.iter().map(|&g| decode_grey(g)).collect();
                    let mut lanes = alloc::vec![0.0f32; n];
                    decode_grey_run(&greys, &mut lanes);
                    assert_eq!(bits(&scalar), bits(&lanes), "grey run {round}");
                }
            },
        );
    }
}
