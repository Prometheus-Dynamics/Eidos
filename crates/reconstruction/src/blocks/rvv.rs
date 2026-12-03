#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The padded block's voxel decode in RVV 1.0 (inline assembly in
//! `.option arch, +v`, the V bit read from `AT_HWCAP` by `eidos_frame::rvv`;
//! without V the scalar code runs). Written, untested on board.
//!
//! A run of voxels from one block is one register: the weight test, the
//! decode and the NaN of unobserved voxels in lanes, the observed and
//! negative bits read from the compare masks. The conversions are exact and
//! the divisions round to nearest even, as the scalar `f32` divisions do,
//! so every value is the scalar value bit for bit.

use core::arch::asm;

pub(super) use eidos_frame::rvv::available;

use crate::volume::{GREY_SCALE, TSDF_SCALE};

/// The longest run (a block row).
const MAX_RUN: usize = 16;

/// A run of `Pad::gather`: `out[i]` is the decoded distance of voxel `i`
/// where its weight is positive and at least `min_weight` after scaling,
/// NaN elsewhere. Returns the observed and the negative bits (bit `i` for
/// voxel `i`).
pub(super) fn decode_run(
    weights: &[u16],
    values: &[i16],
    weight_scale: f32,
    min_weight: f32,
    out: &mut [f32],
) -> (u16, u16) {
    let n = out.len();
    assert!(n <= MAX_RUN && weights.len() >= n && values.len() >= n);
    if n == 0 {
        return (0, 0);
    }
    let (obs, neg): (usize, usize);
    // SAFETY: V is present (checked by the caller); `n <= 16` lanes fit one
    // e32/m4 register at every VLEN from 128 on, and lane `i` reads
    // `weights[i]` and `values[i]` and writes `out[i]`.
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "frrm {mode}",
            "fsrmi 0",
            "vsetvli zero, {n}, e16, m2, ta, ma",
            "vle16.v v8, ({w})",
            "vle16.v v10, ({v})",
            "vsetvli zero, zero, e32, m4, ta, ma",
            // observed: weight > 0 and weight / scale >= min
            "vzext.vf2 v12, v8",
            "vmsne.vi v1, v12, 0",
            "vfcvt.f.xu.v v12, v12",
            "vfdiv.vf v12, v12, {ws}",
            "vmfge.vf v2, v12, {min}",
            "vmand.mm v0, v1, v2",
            // value / TSDF_SCALE, NaN where unobserved
            "vsext.vf2 v16, v10",
            "vmslt.vx v3, v16, zero",
            "vmand.mm v3, v3, v0",
            "vfcvt.f.x.v v16, v16",
            "vfdiv.vf v16, v16, {ts}",
            "vmv.v.x v20, {nan}",
            "vmerge.vvm v20, v20, v16, v0",
            "vse32.v v20, ({o})",
            "vsetivli zero, 1, e16, m1, ta, ma",
            "vmv.x.s {obs}, v0",
            "vmv.x.s {neg}, v3",
            "fsrm {mode}",
            ".option pop",
            mode = out(reg) _,
            obs = out(reg) obs,
            neg = out(reg) neg,
            n = in(reg) n,
            w = in(reg) weights.as_ptr(),
            v = in(reg) values.as_ptr(),
            o = in(reg) out.as_mut_ptr(),
            ws = in(freg) weight_scale,
            min = in(freg) min_weight,
            ts = in(freg) TSDF_SCALE,
            nan = in(reg) f32::NAN.to_bits() as usize,
            out("v0") _, out("v1") _, out("v2") _, out("v3") _,
            out("v8") _, out("v9") _, out("v10") _, out("v11") _,
            out("v12") _, out("v13") _, out("v14") _, out("v15") _,
            out("v16") _, out("v17") _, out("v18") _, out("v19") _,
            out("v20") _, out("v21") _, out("v22") _, out("v23") _,
            options(nostack),
        );
    }
    // Mask tails are agnostic: keep the run's bits.
    let keep = ((1u32 << n) - 1) as usize;
    ((obs & keep) as u16, (neg & keep) as u16)
}

/// A run of grey values: `out[i] = src[i] / GREY_SCALE`.
#[allow(dead_code)]
pub(super) fn decode_grey_run(src: &[u16], out: &mut [f32]) {
    let n = out.len();
    assert!(n <= MAX_RUN && src.len() >= n);
    if n == 0 {
        return;
    }
    // SAFETY: as in `decode_run`.
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "frrm {mode}",
            "fsrmi 0",
            "vsetvli zero, {n}, e16, m2, ta, ma",
            "vle16.v v8, ({s})",
            "vsetvli zero, zero, e32, m4, ta, ma",
            "vzext.vf2 v12, v8",
            "vfcvt.f.xu.v v12, v12",
            "vfdiv.vf v12, v12, {gs}",
            "vse32.v v12, ({o})",
            "fsrm {mode}",
            ".option pop",
            mode = out(reg) _,
            n = in(reg) n,
            s = in(reg) src.as_ptr(),
            o = in(reg) out.as_mut_ptr(),
            gs = in(freg) GREY_SCALE,
            out("v8") _, out("v9") _,
            out("v12") _, out("v13") _, out("v14") _, out("v15") _,
            options(nostack),
        );
    }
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
    fn rvv_pad_runs_match_scalar_exactly() {
        crate::accel::conform(
            "eidos.reconstruction.marching_cubes",
            daedalus_accel::Backend::Rvv,
            || {
                if !available() {
                    return;
                }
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
