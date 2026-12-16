#![allow(unsafe_code)]
//! x86_64 AVX2 form of the PnP normal equations' sums (`pnp/mod.rs`). A
//! point adds `w (J0a J0b + J1a J1b)` to every entry `(a, b)`, `b >= a`, of
//! `J^T W J`, and `w (J0a r0 + J1a r1)` to `J^T W r`; with the residual in
//! column 6 of the point's rows the gradient is column 6 of the same sums.
//! Row `a` of the sums runs over `b` four columns a register (from the group
//! holding `a`, to column 7), each lane the scalar entry's separate
//! multiplies and adds in the scalar order (no fused multiply-add), so the
//! used entries are the scalar sums bit for bit (lanes left of the diagonal,
//! and column 7, are never read).

use core::arch::x86_64::{
    _mm256_add_pd, _mm256_loadu_pd, _mm256_mul_pd, _mm256_set1_pd, _mm256_storeu_pd,
};

/// The running sums: row `a`, columns `0..8` (`b >= a` and column 6 used).
pub(super) type Sums = [[f64; 8]; 6];

/// The CPU has the lanes; without them the caller runs the scalar code.
#[cfg(not(test))]
#[inline]
pub(super) fn available() -> bool {
    eidos_core::x86_feature_detected!("avx2")
}

/// Adds one point's rows (`jac`, residual in column 6, column 7 zero) with
/// weight `weight` to `sums`.
///
/// # Panics
/// Without AVX2: the caller checks [`available`] first.
#[inline]
pub(super) fn accumulate(sums: &mut Sums, jac: &[[f64; 8]; 2], weight: f64) {
    assert!(available(), "the caller checks for AVX2");
    // SAFETY: AVX2 is present (asserted above).
    unsafe { accumulate_avx2(sums, jac, weight) }
}

#[target_feature(enable = "avx2")]
fn accumulate_avx2(sums: &mut Sums, jac: &[[f64; 8]; 2], weight: f64) {
    let w = _mm256_set1_pd(weight);
    for (a, row) in sums.iter_mut().enumerate() {
        let (j0a, j1a) = (_mm256_set1_pd(jac[0][a]), _mm256_set1_pd(jac[1][a]));
        let mut b = a & !3;
        while b < 8 {
            // SAFETY: `b` is 0 or 4, so `b + 4 <= 8`, inside the 8-value rows.
            unsafe {
                let terms = _mm256_add_pd(
                    _mm256_mul_pd(j0a, _mm256_loadu_pd(jac[0].as_ptr().add(b))),
                    _mm256_mul_pd(j1a, _mm256_loadu_pd(jac[1].as_ptr().add(b))),
                );
                let sum = _mm256_add_pd(
                    _mm256_loadu_pd(row.as_ptr().add(b)),
                    _mm256_mul_pd(w, terms),
                );
                _mm256_storeu_pd(row.as_mut_ptr().add(b), sum);
            }
            b += 4;
        }
    }
}

/// Test builds ask the host CPU: built without `std`, the crate sees only
/// compile-time features and its x86 tests could not reach these kernels
/// (`eidos_accel_conform::host_x86_avx2`).
#[cfg(test)]
pub(super) fn available() -> bool {
    crate::accel::host_x86_avx2()
}

#[cfg(test)]
mod tests {
    use super::super::{normal_equations, normal_equations_scalar, normal_equations_x86};
    use super::available;
    use crate::{
        CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel, PixelCoordinate,
        Point3, RobustLoss, RodriguesVector, Se3Transform, Translation3, rodrigues_to_matrix,
    };

    // The inputs of the NEON and RVV kernel tests (`pnp/neon.rs`).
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

    const LOSSES: [RobustLoss; 4] = [
        RobustLoss::L2,
        RobustLoss::Huber { delta: 1.5 },
        RobustLoss::Cauchy { c: 2.0 },
        RobustLoss::Tukey { c: 4.0 },
    ];

    /// One random refinement problem: a pinhole (even `case`) or fisheye
    /// camera, a pose, `count` points in front of it with pixels and weights.
    struct Problem {
        calibration: CameraCalibration,
        pose: Se3Transform,
        object: Vec<Point3>,
        image: Vec<PixelCoordinate>,
        weights: Vec<f64>,
    }

    fn problem(rng: &mut Lcg, case: usize, count: usize) -> Problem {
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
                k5: if fisheye { 0.0 } else { rng.range(-0.01, 0.01) },
                k6: if fisheye { 0.0 } else { rng.range(-0.01, 0.01) },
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
        let object = (0..count)
            .map(|_| Point3 {
                x: rng.range(-0.3, 0.3),
                y: rng.range(-0.3, 0.3),
                z: rng.range(-0.05, 0.05),
            })
            .collect();
        let image = (0..count)
            .map(|_| PixelCoordinate {
                u: rng.range(0.0, 1280.0),
                v: rng.range(0.0, 800.0),
            })
            .collect();
        let weights = (0..count).map(|_| rng.range(0.0, 2.0)).collect();
        Problem {
            calibration,
            pose,
            object,
            image,
            weights,
        }
    }

    /// Every point count to 72, then long odd ones, with each loss, both
    /// lens models, with and without weights.
    #[test]
    fn x86_normal_equations_match_scalar_exactly() {
        assert!(available(), "the x86 lane runs on AVX2 hosts");
        crate::accel::conform_x86(&["eidos.calibration.pnp_normal_equations"], || {
            let mut rng = Lcg(5);
            let counts = (1..=72usize).chain([95, 127, 129, 257]);
            for (case, count) in counts.enumerate() {
                for round in 0..4 {
                    let seed = case + round;
                    let p = problem(&mut rng, seed, count);
                    let loss = LOSSES[seed % LOSSES.len()];
                    for w in [None, Some(&p.weights[..])] {
                        let args = (&p.object[..], &p.image[..], &p.calibration, &p.pose);
                        let want = normal_equations_scalar(args.0, args.1, args.2, args.3, loss, w);
                        let got = normal_equations_x86(args.0, args.1, args.2, args.3, loss, w);
                        let dispatched = normal_equations(args.0, args.1, args.2, args.3, loss, w);
                        let bits = |r: Option<([[f64; 6]; 6], [f64; 6])>| {
                            r.map(|(n, g)| {
                                (n.map(|row| row.map(f64::to_bits)), g.map(f64::to_bits))
                            })
                        };
                        assert_eq!(bits(got), bits(want), "count {count} round {round}");
                        assert_eq!(bits(dispatched), bits(want), "count {count} round {round}");
                    }
                }
            }
        });
    }
}
