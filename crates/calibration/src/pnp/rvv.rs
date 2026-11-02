#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! PnP refinement in RVV 1.0 (inline assembly in `.option arch, +v`, the V
//! bit read from `AT_HWCAP` by `eidos_frame::rvv`; without V the scalar code
//! runs). Written, untested on board.
//!
//! The normal equations' sums run over the entries, not the points: each
//! point adds `w (J0a J0b + J1a J1b)` to the 21 entries of the upper
//! triangle of `J^T W J` and `w (J0a r0 + J1a r1)` to the 6 of `J^T W r`, so
//! the 27 entries are 27 lanes, each the scalar entry's own sequence of
//! separate `f64` multiplies and adds, point by point in the scalar order.
//! The results are the scalar results bit for bit; the projection and the
//! robust weight stay the scalar code's (the lens models call `libm`).

use core::arch::asm;

pub(super) use eidos_frame::rvv::available;

/// Entries of the normal equations: the 21 upper-triangle `(a, b)` of
/// `J^T W J` row by row, then `(a, 6)` for `J^T W r` (column 6 of a point's
/// row holds its residual).
pub(super) const ENTRIES: usize = 27;

/// Byte offsets of each entry's `a` and `b` into a point's 8-value row.
const fn offsets() -> ([u64; ENTRIES], [u64; ENTRIES]) {
    let (mut a, mut b) = ([0u64; ENTRIES], [0u64; ENTRIES]);
    let mut i = 0;
    let mut row = 0;
    while row < 6 {
        let mut col = row;
        while col < 6 {
            a[i] = row as u64 * 8;
            b[i] = col as u64 * 8;
            i += 1;
            col += 1;
        }
        row += 1;
    }
    let mut row = 0;
    while row < 6 {
        a[i] = row as u64 * 8;
        b[i] = 6 * 8;
        i += 1;
        row += 1;
    }
    (a, b)
}

static OFFSETS: ([u64; ENTRIES], [u64; ENTRIES]) = offsets();

/// Adds one point to the 27 sums: `sums[i] += w * (j0[a] * j0[b] + j1[a] *
/// j1[b])` with `(a, b)` entry `i`'s, `j0` and `j1` the point's two
/// Jacobian rows with the residual in column 6.
pub(super) fn accumulate(sums: &mut [f64; ENTRIES], j0: &[f64; 8], j1: &[f64; 8], w: f64) {
    let (a, b) = &OFFSETS;
    // SAFETY: V is present (checked by the caller); the offsets index the
    // 8-value rows; `sums` holds 27 values.
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "frrm {rm}",
            "fsrmi 0",
            "1:",
            "vsetvli {vl}, {n}, e64, m2, ta, ma",
            "vle64.v v2, ({a})",
            "vle64.v v4, ({b})",
            "vluxei64.v v6, ({j0}), v2",
            "vluxei64.v v8, ({j0}), v4",
            "vluxei64.v v10, ({j1}), v2",
            "vluxei64.v v12, ({j1}), v4",
            "vfmul.vv v6, v6, v8",
            "vfmul.vv v10, v10, v12",
            "vfadd.vv v6, v6, v10",
            "vfmul.vf v6, v6, {w}",
            "vle64.v v14, ({s})",
            "vfadd.vv v14, v14, v6",
            "vse64.v v14, ({s})",
            "slli {t}, {vl}, 3",
            "add {a}, {a}, {t}",
            "add {b}, {b}, {t}",
            "add {s}, {s}, {t}",
            "sub {n}, {n}, {vl}",
            "bnez {n}, 1b",
            "fsrm {rm}",
            ".option pop",
            vl = out(reg) _,
            t = out(reg) _,
            rm = out(reg) _,
            n = inout(reg) ENTRIES => _,
            a = inout(reg) a.as_ptr() => _,
            b = inout(reg) b.as_ptr() => _,
            s = inout(reg) sums.as_mut_ptr() => _,
            j0 = in(reg) j0.as_ptr(),
            j1 = in(reg) j1.as_ptr(),
            w = in(freg) w,
            out("v2") _, out("v3") _, out("v4") _, out("v5") _, out("v6") _, out("v7") _,
            out("v8") _, out("v9") _, out("v10") _, out("v11") _, out("v12") _, out("v13") _,
            out("v14") _, out("v15") _,
            options(nostack),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::super::{normal_equations, normal_equations_rvv, normal_equations_scalar};
    use crate::{
        CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel, PixelCoordinate,
        Point3, RobustLoss, RodriguesVector, Se3Transform, Translation3, rodrigues_to_matrix,
    };

    /// A small deterministic generator for the test inputs.
    struct Lcg(u64);

    impl Lcg {
        fn unit(&mut self) -> f64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (self.0 >> 11) as f64 / (1u64 << 53) as f64
        }

        fn range(&mut self, lo: f64, hi: f64) -> f64 {
            lo + (hi - lo) * self.unit()
        }
    }

    #[test]
    fn normal_equations_match_scalar_exactly() {
        crate::accel::conform_rvv(&["eidos.calibration.pnp_normal_equations"], || {
            let mut rng = Lcg(5);
            let losses = [
                RobustLoss::L2,
                RobustLoss::Huber { delta: 1.5 },
                RobustLoss::Cauchy { c: 2.0 },
                RobustLoss::Tukey { c: 4.0 },
            ];
            for case in 0..200 {
                let fisheye = case % 2 == 1;
                let calibration = CameraCalibration {
                    intrinsics: CameraIntrinsics::new(
                        rng.range(300.0, 900.0),
                        rng.range(300.0, 900.0),
                        rng.range(300.0, 700.0),
                        rng.range(200.0, 500.0),
                    ),
                    distortion: DistortionCoefficients {
                        k1: rng.range(-0.1, 0.1),
                        k2: rng.range(-0.1, 0.1),
                        k3: rng.range(-0.02, 0.02),
                        k4: rng.range(-0.01, 0.01),
                        p1: if fisheye {
                            0.0
                        } else {
                            rng.range(-0.001, 0.001)
                        },
                        p2: if fisheye {
                            0.0
                        } else {
                            rng.range(-0.001, 0.001)
                        },
                        ..DistortionCoefficients::default()
                    },
                    undistort_iters: 5,
                    lens_model: if fisheye {
                        LensModel::Fisheye
                    } else {
                        LensModel::Pinhole
                    },
                };
                let pose = Se3Transform {
                    rotation: rodrigues_to_matrix(RodriguesVector {
                        x: rng.range(-0.4, 0.4),
                        y: rng.range(-0.4, 0.4),
                        z: rng.range(-0.4, 0.4),
                    }),
                    translation: Translation3 {
                        x: rng.range(-0.2, 0.2),
                        y: rng.range(-0.2, 0.2),
                        z: rng.range(0.5, 3.0),
                    },
                };
                let count = 1 + case % 40;
                let object: Vec<Point3> = (0..count)
                    .map(|_| Point3 {
                        x: rng.range(-0.3, 0.3),
                        y: rng.range(-0.3, 0.3),
                        z: rng.range(-0.05, 0.05),
                    })
                    .collect();
                let image: Vec<PixelCoordinate> = (0..count)
                    .map(|_| PixelCoordinate {
                        u: rng.range(0.0, 1280.0),
                        v: rng.range(0.0, 800.0),
                    })
                    .collect();
                let weights: Vec<f64> = (0..count).map(|_| rng.range(0.0, 2.0)).collect();
                let loss = losses[case % losses.len()];
                for w in [None, Some(&weights[..])] {
                    let want =
                        normal_equations_scalar(&object, &image, &calibration, &pose, loss, w);
                    // Without V the dispatch is the scalar code itself.
                    let got = if super::available() {
                        normal_equations_rvv(&object, &image, &calibration, &pose, loss, w)
                    } else {
                        normal_equations(&object, &image, &calibration, &pose, loss, w)
                    };
                    let bits = |r: Option<([[f64; 6]; 6], [f64; 6])>| {
                        r.map(|(n, g)| (n.map(|row| row.map(f64::to_bits)), g.map(f64::to_bits)))
                    };
                    assert_eq!(bits(got), bits(want), "case {case}");
                }
            }
        });
    }
}
