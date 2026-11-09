#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! Lane work shared by the multi-view depth filters on AArch64 (opt-in
//! `neon` feature). Written, untested on board.
//!
//! - The rigid map `R p + t` in `f64`: the x and y rows are the two lanes
//!   of a register, z a plain row; same multiply and add order as the
//!   scalar, no fused steps, so every value is the scalar one.
//! - The zero-mean NCC of the semi-dense search: differences and products
//!   in `f32` lanes, each product added to its sum in the scalar's order.

use core::arch::aarch64::*;
use eidos_calibration::Point3;

/// `R p + t`.
#[inline]
pub(crate) fn rigid(r: &[[f64; 3]; 3], t: [f64; 3], p: Point3) -> Point3 {
    // SAFETY: NEON is baseline on AArch64; the loads read local arrays.
    unsafe { rigid_lanes(r, t, p) }
}

#[target_feature(enable = "neon")]
unsafe fn rigid_lanes(r: &[[f64; 3]; 3], t: [f64; 3], p: Point3) -> Point3 {
    let column = |i: usize, v: f64| {
        let lanes = [r[0][i], r[1][i]];
        vmulq_n_f64(vld1q_f64(lanes.as_ptr()), v)
    };
    let sum = vaddq_f64(vaddq_f64(column(0, p.x), column(1, p.y)), column(2, p.z));
    let xy = vaddq_f64(sum, vld1q_f64(t.as_ptr()));
    Point3 {
        x: vgetq_lane_f64::<0>(xy),
        y: vgetq_lane_f64::<1>(xy),
        z: r[2][0] * p.x + r[2][1] * p.y + r[2][2] * p.z + t[2],
    }
}

/// The three sums of the zero-mean NCC (`sab`, `saa`, `sbb`).
#[inline]
pub(crate) fn zncc_sums(a: &[f32], b: &[f32], mean_a: f32, mean_b: f32) -> (f32, f32, f32) {
    // SAFETY: NEON is baseline on AArch64; the lanes stay inside the slices.
    unsafe { zncc_lanes(a, b, mean_a, mean_b) }
}

#[target_feature(enable = "neon")]
unsafe fn zncc_lanes(a: &[f32], b: &[f32], mean_a: f32, mean_b: f32) -> (f32, f32, f32) {
    let n = a.len().min(b.len());
    let (ma, mb) = (vdupq_n_f32(mean_a), vdupq_n_f32(mean_b));
    let (mut sab, mut saa, mut sbb) = (0.0f32, 0.0f32, 0.0f32);
    let mut i = 0usize;
    while i + 4 <= n {
        let dx = vsubq_f32(vld1q_f32(a.as_ptr().add(i)), ma);
        let dy = vsubq_f32(vld1q_f32(b.as_ptr().add(i)), mb);
        let (mut xy, mut xx, mut yy) = ([0f32; 4], [0f32; 4], [0f32; 4]);
        vst1q_f32(xy.as_mut_ptr(), vmulq_f32(dx, dy));
        vst1q_f32(xx.as_mut_ptr(), vmulq_f32(dx, dx));
        vst1q_f32(yy.as_mut_ptr(), vmulq_f32(dy, dy));
        for lane in 0..4 {
            sab += xy[lane];
            saa += xx[lane];
            sbb += yy[lane];
        }
        i += 4;
    }
    while i < n {
        let (dx, dy) = (a[i] - mean_a, b[i] - mean_b);
        sab += dx * dy;
        saa += dx * dx;
        sbb += dy * dy;
        i += 1;
    }
    (sab, saa, sbb)
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec::Vec;

    fn noise(seed: &mut u64) -> u64 {
        *seed ^= *seed << 13;
        *seed ^= *seed >> 7;
        *seed ^= *seed << 17;
        *seed
    }

    fn real(seed: &mut u64) -> f64 {
        (noise(seed) as i32 as f64) / 65536.0
    }

    #[test]
    fn neon_rigid_matches_scalar_exactly() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.depth.depth_consistency",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.depth.depth_temporal_filter",
                    daedalus_accel::Backend::Neon64,
                ),
            ],
            || {
                let mut seed = 0x1357_9bdf_0246_8ac1u64;
                for _ in 0..4096 {
                    let r: [[f64; 3]; 3] =
                        core::array::from_fn(|_| core::array::from_fn(|_| real(&mut seed)));
                    let t: [f64; 3] = core::array::from_fn(|_| real(&mut seed));
                    let p = Point3 {
                        x: real(&mut seed),
                        y: real(&mut seed),
                        z: real(&mut seed),
                    };
                    let got = rigid(&r, t, p);
                    let want = [
                        r[0][0] * p.x + r[0][1] * p.y + r[0][2] * p.z + t[0],
                        r[1][0] * p.x + r[1][1] * p.y + r[1][2] * p.z + t[1],
                        r[2][0] * p.x + r[2][1] * p.y + r[2][2] * p.z + t[2],
                    ];
                    assert_eq!(
                        [got.x.to_bits(), got.y.to_bits(), got.z.to_bits()],
                        want.map(f64::to_bits)
                    );
                }
            },
        );
    }

    #[test]
    fn neon_zncc_sums_match_scalar_exactly() {
        crate::accel::conform(
            "eidos.depth.semidense_depth",
            daedalus_accel::Backend::Neon64,
            || {
                let mut seed = 0x0246_8ace_1357_9bd1u64;
                for n in (0..=70).chain([95, 127, 129, 257]) {
                    for _ in 0..16 {
                        let a: Vec<f32> = (0..n)
                            .map(|_| (noise(&mut seed) % 65536) as f32 / 256.0)
                            .collect();
                        let b: Vec<f32> = (0..n)
                            .map(|_| (noise(&mut seed) % 65536) as f32 / 256.0)
                            .collect();
                        let (ma, mb) = (real(&mut seed) as f32, real(&mut seed) as f32);
                        let (mut sab, mut saa, mut sbb) = (0.0f32, 0.0f32, 0.0f32);
                        for (&x, &y) in a.iter().zip(b.iter()) {
                            let (dx, dy) = (x - ma, y - mb);
                            sab += dx * dy;
                            saa += dx * dx;
                            sbb += dy * dy;
                        }
                        let (gab, gaa, gbb) = zncc_sums(&a, &b, ma, mb);
                        assert_eq!(
                            [gab.to_bits(), gaa.to_bits(), gbb.to_bits()],
                            [sab.to_bits(), saa.to_bits(), sbb.to_bits()],
                            "n {n}"
                        );
                    }
                }
            },
        );
    }
}
