#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! Rigid transforms and pinhole projections of point batches on riscv64 in
//! RVV 1.0 (inline assembly in `.option arch, +v`, the V bit read from
//! `AT_HWCAP` by `eidos_frame::rvv`), for the depth filters. Written,
//! untested on board.
//!
//! Each lane runs `sweep::transform`'s and `project_camera_point_checked`'s
//! scalar sequences with separate `f64` multiplies and adds, so each result
//! is the scalar one bit for bit. The fisheye model calls `atan` per point
//! and stays scalar.

use core::arch::asm;

use eidos_calibration::{CameraCalibration, LensModel, Se3Transform};

/// Points per call of [`project_pinhole_batch`].
pub(crate) const BATCH: usize = 16;

/// Whether [`project_pinhole_batch`] can serve `calibration`.
pub(crate) fn pinhole_lanes_ready(calibration: &CameraCalibration) -> bool {
    eidos_frame::rvv::available() && calibration.lens_model == LensModel::Pinhole
}

/// Projects `n <= BATCH` points given as three columns of `BATCH` values
/// (x, then y, then z) into two columns (u, then v), as
/// `project_camera_point_checked`: `valid[i]` is 1 for its `Some`, else 0,
/// and the pixel of an invalid point is unspecified. The caller checks
/// [`pinhole_lanes_ready`].
pub(crate) fn project_pinhole_batch(
    calibration: &CameraCalibration,
    n: usize,
    points: &[f64; 3 * BATCH],
    pixels: &mut [f64; 2 * BATCH],
    valid: &mut [u8; BATCH],
) {
    assert!(n <= BATCH && pinhole_lanes_ready(calibration));
    if n == 0 {
        return;
    }
    let (d, i) = (calibration.distortion, calibration.intrinsics);
    let k: [f64; 18] = [
        1e-9,
        f64::INFINITY,
        1.0,
        2.0,
        d.k1,
        d.k2,
        d.k3,
        d.k4,
        d.k5,
        d.k6,
        d.p1,
        d.p2,
        1e-12,
        i.fx,
        i.skew,
        i.cx,
        i.fy,
        i.cy,
    ];
    // SAFETY: V is present; the columns hold `BATCH >= n` values each.
    unsafe {
        project_loop(
            points.as_ptr(),
            n,
            k.as_ptr(),
            pixels.as_mut_ptr(),
            valid.as_mut_ptr(),
        )
    };
}

#[inline(never)]
unsafe fn project_loop(p: *const f64, n: usize, k: *const f64, out: *mut f64, valid: *mut u8) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e64, m2, ta, ma",
        "vle64.v v8, ({p})",
        "addi {t}, {p}, 128",
        "vle64.v v10, ({t})",
        "addi {t}, {p}, 256",
        "vle64.v v12, ({t})",
        // Valid: z > 1e-9 (false for NaN), finite x and y.
        "fld {f}, 0({k})",
        "vmfgt.vf v0, v12, {f}",
        "fld {f}, 8({k})",
        "vfabs.v v14, v8",
        "vmflt.vf v1, v14, {f}",
        "vfabs.v v14, v10",
        "vmflt.vf v2, v14, {f}",
        "vmand.mm v3, v0, v1",
        "vmand.mm v3, v3, v2",
        // Normalized x v8, y v10; r2 v12, r4 v14, r6 v16.
        "vfdiv.vv v8, v8, v12",
        "vfdiv.vv v10, v10, v12",
        "vfmul.vv v12, v8, v8",
        "vfmul.vv v14, v10, v10",
        "vfadd.vv v12, v12, v14",
        "vfmul.vv v14, v12, v12",
        "vfmul.vv v16, v14, v12",
        // numerator v18 = ((1 + k1 r2) + k2 r4) + k3 r6.
        "fld {f}, 32({k})",
        "vfmul.vf v18, v12, {f}",
        "fld {f}, 16({k})",
        "vfadd.vf v18, v18, {f}",
        "fld {f}, 40({k})",
        "vfmul.vf v20, v14, {f}",
        "vfadd.vv v18, v18, v20",
        "fld {f}, 48({k})",
        "vfmul.vf v20, v16, {f}",
        "vfadd.vv v18, v18, v20",
        // denominator v20 with k4, k5, k6.
        "fld {f}, 56({k})",
        "vfmul.vf v20, v12, {f}",
        "fld {f}, 16({k})",
        "vfadd.vf v20, v20, {f}",
        "fld {f}, 64({k})",
        "vfmul.vf v22, v14, {f}",
        "vfadd.vv v20, v20, v22",
        "fld {f}, 72({k})",
        "vfmul.vf v22, v16, {f}",
        "vfadd.vv v20, v20, v22",
        // radial v22: the numerator where |denominator| <= 1e-12.
        "vfdiv.vv v22, v18, v20",
        "vfabs.v v24, v20",
        "fld {f}, 96({k})",
        "vmfle.vf v0, v24, {f}",
        "vmerge.vvm v22, v22, v18, v0",
        // xy2 v18 = (2 x) y.
        "fld {f}, 24({k})",
        "vfmul.vf v18, v8, {f}",
        "vfmul.vv v18, v18, v10",
        // xt v20 = p1 xy2 + p2 (r2 + (2 x) x).
        "vfmul.vf v24, v8, {f}",
        "vfmul.vv v24, v24, v8",
        "vfadd.vv v24, v12, v24",
        // yt v26's (r2 + (2 y) y), while f is 2.
        "vfmul.vf v26, v10, {f}",
        "vfmul.vv v26, v26, v10",
        "vfadd.vv v26, v12, v26",
        "fld {f}, 88({k})",
        "vfmul.vf v24, v24, {f}",
        "fld {f}, 80({k})",
        "vfmul.vf v20, v18, {f}",
        "vfadd.vv v20, v20, v24",
        // yt v26 = p1 (r2 + (2 y) y) + p2 xy2.
        "vfmul.vf v26, v26, {f}",
        "fld {f}, 88({k})",
        "vfmul.vf v24, v18, {f}",
        "vfadd.vv v26, v26, v24",
        // Distorted x v8, y v10.
        "vfmul.vv v8, v8, v22",
        "vfadd.vv v8, v8, v20",
        "vfmul.vv v10, v10, v22",
        "vfadd.vv v10, v10, v26",
        // u v12 = (fx x + skew y) + cx, v v14 = fy y + cy.
        "fld {f}, 104({k})",
        "vfmul.vf v12, v8, {f}",
        "fld {f}, 112({k})",
        "vfmul.vf v14, v10, {f}",
        "vfadd.vv v12, v12, v14",
        "fld {f}, 120({k})",
        "vfadd.vf v12, v12, {f}",
        "fld {f}, 128({k})",
        "vfmul.vf v14, v10, {f}",
        "fld {f}, 136({k})",
        "vfadd.vf v14, v14, {f}",
        // Finite pixels.
        "fld {f}, 8({k})",
        "vfabs.v v16, v12",
        "vmflt.vf v1, v16, {f}",
        "vfabs.v v16, v14",
        "vmflt.vf v2, v16, {f}",
        "vmand.mm v0, v3, v1",
        "vmand.mm v0, v0, v2",
        "vse64.v v12, ({out})",
        "addi {t}, {out}, 128",
        "vse64.v v14, ({t})",
        "vsetvli zero, {vl}, e8, mf4, ta, ma",
        "vmv.v.i v4, 0",
        "vmerge.vim v4, v4, 1, v0",
        "vse8.v v4, ({valid})",
        "slli {t}, {vl}, 3",
        "add {p}, {p}, {t}",
        "add {out}, {out}, {t}",
        "add {valid}, {valid}, {vl}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        f = out(freg) _,
        n = inout(reg) n => _,
        p = inout(reg) p => _,
        out = inout(reg) out => _,
        valid = inout(reg) valid => _,
        k = in(reg) k,
        options(nostack),
    );
}

/// Applies `pose` to `n <= BATCH` points in three columns of `BATCH` values
/// (x, then y, then z). V must be present.
pub(crate) fn transform_batch(
    pose: &Se3Transform,
    n: usize,
    input: &[f64; 3 * BATCH],
    output: &mut [f64; 3 * BATCH],
) {
    assert!(n <= BATCH);
    if n == 0 {
        return;
    }
    let (m, t) = (&pose.rotation.m, &pose.translation);
    let k: [f64; 12] = [
        m[0][0], m[0][1], m[0][2], t.x, m[1][0], m[1][1], m[1][2], t.y, m[2][0], m[2][1], m[2][2],
        t.z,
    ];
    // SAFETY: the caller checked V; the columns hold `BATCH >= n` values each.
    unsafe { transform_loop(input.as_ptr(), n, k.as_ptr(), output.as_mut_ptr()) };
}

#[inline(never)]
unsafe fn transform_loop(p: *const f64, n: usize, k: *const f64, out: *mut f64) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e64, m2, ta, ma",
        "vle64.v v8, ({p})",
        "addi {t}, {p}, 128",
        "vle64.v v10, ({t})",
        "addi {t}, {p}, 256",
        "vle64.v v12, ({t})",
        "li {row}, 0",
        "3:",
        "slli {t}, {row}, 5",
        "add {t}, {t}, {k}",
        "fld {f}, 0({t})",
        "vfmul.vf v14, v8, {f}",
        "fld {f}, 8({t})",
        "vfmul.vf v16, v10, {f}",
        "vfadd.vv v14, v14, v16",
        "fld {f}, 16({t})",
        "vfmul.vf v16, v12, {f}",
        "vfadd.vv v14, v14, v16",
        "fld {f}, 24({t})",
        "vfadd.vf v14, v14, {f}",
        "slli {t}, {row}, 7",
        "add {t}, {t}, {out}",
        "vse64.v v14, ({t})",
        "addi {row}, {row}, 1",
        "bltu {row}, {three}, 3b",
        "slli {t}, {vl}, 3",
        "add {p}, {p}, {t}",
        "add {out}, {out}, {t}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        row = out(reg) _,
        f = out(freg) _,
        n = inout(reg) n => _,
        p = inout(reg) p => _,
        out = inout(reg) out => _,
        k = in(reg) k,
        three = in(reg) 3usize,
        options(nostack),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sweep::transform;
    use eidos_calibration::{
        CameraIntrinsics, DistortionCoefficients, Point3, RotationMatrix3, Translation3,
        project_camera_point_checked,
    };

    #[test]
    fn rvv_transform_batches_match_scalar() {
        if !eidos_frame::rvv::available() {
            return;
        }
        let pose = Se3Transform {
            rotation: RotationMatrix3 {
                m: [
                    [0.936, -0.28, 0.2132],
                    [0.3123, 0.9441, -0.1056],
                    [-0.1717, 0.1683, 0.9707],
                ],
            },
            translation: Translation3 {
                x: 0.31,
                y: -0.17,
                z: 1.23,
            },
        };
        for n in 0..=BATCH {
            let mut input = [0.0; 3 * BATCH];
            for (i, value) in input.iter_mut().enumerate() {
                *value = (i as f64 * 0.733).sin() * 3.7 + i as f64 * 0.01;
            }
            let mut output = [9.5; 3 * BATCH];
            transform_batch(&pose, n, &input, &mut output);
            for i in 0..n {
                let want = transform(
                    &pose,
                    Point3 {
                        x: input[i],
                        y: input[BATCH + i],
                        z: input[2 * BATCH + i],
                    },
                );
                assert_eq!(output[i].to_bits(), want.x.to_bits());
                assert_eq!(output[BATCH + i].to_bits(), want.y.to_bits());
                assert_eq!(output[2 * BATCH + i].to_bits(), want.z.to_bits());
            }
            assert!(output[n..BATCH].iter().all(|&v| v == 9.5));
        }
    }

    fn calibration(d: DistortionCoefficients) -> CameraCalibration {
        CameraCalibration {
            intrinsics: CameraIntrinsics {
                fx: 412.5,
                fy: 408.25,
                cx: 319.75,
                cy: 201.5,
                skew: 0.125,
            },
            distortion: d,
            undistort_iters: 8,
            lens_model: LensModel::Pinhole,
        }
    }

    #[test]
    fn rvv_pinhole_batches_match_scalar() {
        if !eidos_frame::rvv::available() {
            return;
        }
        let zero = DistortionCoefficients::default();
        let full = DistortionCoefficients {
            k1: -0.21,
            k2: 0.043,
            k3: -0.002,
            k4: 0.11,
            k5: -0.03,
            k6: 0.004,
            p1: 0.0013,
            p2: -0.0021,
        };
        // A denominator that vanishes at r2 = 1: the guard's branch.
        let guard = DistortionCoefficients {
            k4: -1.0,
            ..DistortionCoefficients::default()
        };
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 11) as f64 / (1u64 << 53) as f64 - 0.5
        };
        for d in [zero, full, guard] {
            let c = calibration(d);
            for n in 0..=BATCH {
                for round in 0..64 {
                    let mut points = [0.0; 3 * BATCH];
                    for i in 0..n {
                        let (x, y, z) = (next() * 8.0, next() * 6.0, next() * 4.0 + 2.0);
                        let (x, y, z) = match (round + i) % 11 {
                            0 => (f64::NAN, y, z),
                            1 => (x, f64::INFINITY, z),
                            2 => (x, y, f64::NAN),
                            3 => (x, y, 1e-10),
                            4 => (x, y, -1.0),
                            5 => (1.0, 0.0, 1.0),
                            _ => (x, y, z),
                        };
                        points[i] = x;
                        points[BATCH + i] = y;
                        points[2 * BATCH + i] = z;
                    }
                    let mut pixels = [0.0; 2 * BATCH];
                    let mut valid = [7u8; BATCH];
                    project_pinhole_batch(&c, n, &points, &mut pixels, &mut valid);
                    for i in 0..n {
                        let point = Point3 {
                            x: points[i],
                            y: points[BATCH + i],
                            z: points[2 * BATCH + i],
                        };
                        match project_camera_point_checked(point, &c) {
                            Some(p) => {
                                assert_eq!(valid[i], 1, "{point:?}");
                                assert_eq!(pixels[i].to_bits(), p.u.to_bits(), "{point:?}");
                                assert_eq!(pixels[BATCH + i].to_bits(), p.v.to_bits(), "{point:?}");
                            }
                            None => assert_eq!(valid[i], 0, "{point:?}"),
                        }
                    }
                    assert!(valid[n..].iter().all(|&v| v == 7));
                }
            }
        }
    }
}
