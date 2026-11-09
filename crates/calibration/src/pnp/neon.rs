#![allow(unsafe_code)]
//! NEON form of the PnP normal equations' sums (`pnp/mod.rs`). A point adds
//! `w (J0a J0b + J1a J1b)` to every entry `(a, b)`, `b >= a`, of `J^T W J`,
//! and `w (J0a r0 + J1a r1)` to `J^T W r`; with the residual in column 6 of
//! the point's rows the gradient is column 6 of the same sums. Row `a` of
//! the sums runs over `b` two columns a register (from the pair holding
//! `a`, to column 7), each lane the scalar entry's separate multiplies and
//! adds in the scalar order, so the used entries are the scalar sums bit for
//! bit (lanes left of the diagonal, and column 7, are never read).
//!
//! Qemu-aarch64 instructions, 500 normal-equation passes over 40 points
//! (the projection included): 4.86 M scalar, 4.35 M NEON. The sums held in
//! 18 registers across the points instead of memory rows took 4.77 M
//! (dropped).

use crate::{
    CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel, PixelCoordinate,
    Point3, Se3Transform,
};
use core::arch::aarch64::{
    float64x2_t, vabsq_f64, vaddq_f64, vbslq_f64, vcleq_f64, vdivq_f64, vdupq_n_f64, vld1q_f64,
    vmulq_f64, vsqrtq_f64, vst1q_f64, vsubq_f64,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// The running sums: row `a`, columns `0..8` (`b >= a` and column 6 used).
pub(super) type Sums = [[f64; 8]; 6];

/// Adds one point's rows (`jac`, residual in column 6, column 7 zero) with
/// weight `weight` to `sums`.
#[inline]
pub(super) fn accumulate(sums: &mut Sums, jac: &[[f64; 8]; 2], weight: f64) {
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { accumulate_neon(sums, jac, weight) }
}

#[target_feature(enable = "neon")]
#[inline]
fn accumulate_neon(sums: &mut Sums, jac: &[[f64; 8]; 2], weight: f64) {
    let w = vdupq_n_f64(weight);
    for (a, row) in sums.iter_mut().enumerate() {
        let (j0a, j1a) = (vdupq_n_f64(jac[0][a]), vdupq_n_f64(jac[1][a]));
        for b in (a & !1..8).step_by(2) {
            // SAFETY: `b + 2 <= 8`, inside the 8-value rows.
            unsafe {
                let terms = vaddq_f64(
                    vmulq_f64(j0a, vld1q_f64(jac[0].as_ptr().add(b))),
                    vmulq_f64(j1a, vld1q_f64(jac[1].as_ptr().add(b))),
                );
                let sum = vaddq_f64(vld1q_f64(row.as_ptr().add(b)), vmulq_f64(w, terms));
                vst1q_f64(row.as_mut_ptr().add(b), sum);
            }
        }
    }
}

/// Two points' results from [`project_pair`].
pub(super) struct ProjectedPair {
    camera: [[f64; 2]; 3],
    pixel: [[f64; 2]; 2],
    squared: [f64; 2],
}

impl ProjectedPair {
    /// Point `k`'s `|r|^2`, or `None` where the scalar projection is `None`
    /// (a point not in front of the camera, or a non-finite pixel).
    #[inline]
    pub(super) fn squared(&self, k: usize) -> Option<f64> {
        let (x, y, z) = (self.camera[0][k], self.camera[1][k], self.camera[2][k]);
        if z.is_nan() || z <= 1e-9 || !x.is_finite() || !y.is_finite() {
            return None;
        }
        (self.pixel[0][k].is_finite() && self.pixel[1][k].is_finite()).then_some(self.squared[k])
    }
}

/// Projects `object[..2]` through `pose` and the lens model against
/// `image[..2]`, every lane taking `project_camera_point_checked`'s
/// operations in its order (separate multiplies and adds).
#[inline]
pub(super) fn project_pair(
    object: &[Point3],
    image: &[PixelCoordinate],
    calibration: &CameraCalibration,
    pose: &Se3Transform,
) -> ProjectedPair {
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { project_pair_neon(object, image, calibration, pose) }
}

#[inline]
#[target_feature(enable = "neon")]
fn lanes(a: f64, b: f64) -> float64x2_t {
    let values = [a, b];
    // SAFETY: `values` holds two `f64`.
    unsafe { vld1q_f64(values.as_ptr()) }
}

#[inline]
#[target_feature(enable = "neon")]
fn to_array(v: float64x2_t) -> [f64; 2] {
    let mut values = [0.0; 2];
    // SAFETY: `values` holds two `f64`.
    unsafe { vst1q_f64(values.as_mut_ptr(), v) };
    values
}

#[target_feature(enable = "neon")]
fn project_pair_neon(
    object: &[Point3],
    image: &[PixelCoordinate],
    calibration: &CameraCalibration,
    pose: &Se3Transform,
) -> ProjectedPair {
    let point = [
        lanes(object[0].x, object[1].x),
        lanes(object[0].y, object[1].y),
        lanes(object[0].z, object[1].z),
    ];
    let m = pose.rotation.m;
    let cx = camera_row(point, m[0], pose.translation.x);
    let cy = camera_row(point, m[1], pose.translation.y);
    let cz = camera_row(point, m[2], pose.translation.z);
    let nx = vdivq_f64(cx, cz);
    let ny = vdivq_f64(cy, cz);
    let (dx, dy) = match calibration.lens_model {
        LensModel::Pinhole => pinhole(nx, ny, calibration.distortion),
        LensModel::Fisheye => fisheye(nx, ny, calibration.distortion),
    };
    let (u, v) = pixel(dx, dy, calibration.intrinsics);
    let du = vsubq_f64(u, lanes(image[0].u, image[1].u));
    let dv = vsubq_f64(v, lanes(image[0].v, image[1].v));
    let squared = vaddq_f64(vmulq_f64(du, du), vmulq_f64(dv, dv));
    ProjectedPair {
        camera: [to_array(cx), to_array(cy), to_array(cz)],
        pixel: [to_array(u), to_array(v)],
        squared: to_array(squared),
    }
}

/// One row of `R o + t`: `(m0 x + m1 y) + m2 z`, then `+ t`.
#[inline]
#[target_feature(enable = "neon")]
fn camera_row(point: [float64x2_t; 3], m: [f64; 3], t: f64) -> float64x2_t {
    let xy = vaddq_f64(
        vmulq_f64(point[0], vdupq_n_f64(m[0])),
        vmulq_f64(point[1], vdupq_n_f64(m[1])),
    );
    vaddq_f64(
        vaddq_f64(xy, vmulq_f64(point[2], vdupq_n_f64(m[2]))),
        vdupq_n_f64(t),
    )
}

/// `(((1 + k1 r2) + k2 r4) + k3 r6)`, the radial numerator or denominator.
#[inline]
#[target_feature(enable = "neon")]
fn radial_poly(
    r2: float64x2_t,
    r4: float64x2_t,
    r6: float64x2_t,
    [k1, k2, k3]: [f64; 3],
) -> float64x2_t {
    let one = vaddq_f64(vmulq_f64(r2, vdupq_n_f64(k1)), vdupq_n_f64(1.0));
    let two = vaddq_f64(one, vmulq_f64(r4, vdupq_n_f64(k2)));
    vaddq_f64(two, vmulq_f64(r6, vdupq_n_f64(k3)))
}

/// `distort_norm_pinhole`.
#[inline]
#[target_feature(enable = "neon")]
fn pinhole(
    x: float64x2_t,
    y: float64x2_t,
    d: DistortionCoefficients,
) -> (float64x2_t, float64x2_t) {
    let two = vdupq_n_f64(2.0);
    let r2 = vaddq_f64(vmulq_f64(x, x), vmulq_f64(y, y));
    let r4 = vmulq_f64(r2, r2);
    let r6 = vmulq_f64(r4, r2);
    let numerator = radial_poly(r2, r4, r6, [d.k1, d.k2, d.k3]);
    let denominator = radial_poly(r2, r4, r6, [d.k4, d.k5, d.k6]);
    let radial = vbslq_f64(
        vcleq_f64(vabsq_f64(denominator), vdupq_n_f64(1e-12)),
        numerator,
        vdivq_f64(numerator, denominator),
    );
    let xy2 = vmulq_f64(vmulq_f64(two, x), y);
    let xx2 = vmulq_f64(vmulq_f64(two, x), x);
    let yy2 = vmulq_f64(vmulq_f64(two, y), y);
    let xt = vaddq_f64(
        vmulq_f64(xy2, vdupq_n_f64(d.p1)),
        vmulq_f64(vaddq_f64(r2, xx2), vdupq_n_f64(d.p2)),
    );
    let yt = vaddq_f64(
        vmulq_f64(vaddq_f64(r2, yy2), vdupq_n_f64(d.p1)),
        vmulq_f64(xy2, vdupq_n_f64(d.p2)),
    );
    (
        vaddq_f64(vmulq_f64(x, radial), xt),
        vaddq_f64(vmulq_f64(y, radial), yt),
    )
}

/// `distort_norm_fisheye`: the `atan` per lane, a point of radius zero or
/// non-finite left as it is.
#[inline]
#[target_feature(enable = "neon")]
fn fisheye(
    x: float64x2_t,
    y: float64x2_t,
    d: DistortionCoefficients,
) -> (float64x2_t, float64x2_t) {
    let r = vsqrtq_f64(vaddq_f64(vmulq_f64(x, x), vmulq_f64(y, y)));
    let radii = to_array(r);
    let passes = radii.map(|r| !r.is_finite() || r <= 1e-12);
    let thetas = lanes(
        if passes[0] { 0.0 } else { radii[0].atan() },
        if passes[1] { 0.0 } else { radii[1].atan() },
    );
    let t2 = vmulq_f64(thetas, thetas);
    let t4 = vmulq_f64(t2, t2);
    let t6 = vmulq_f64(t4, t2);
    let t8 = vmulq_f64(t4, t4);
    let mut poly = vaddq_f64(vmulq_f64(t2, vdupq_n_f64(d.k1)), vdupq_n_f64(1.0));
    poly = vaddq_f64(poly, vmulq_f64(t4, vdupq_n_f64(d.k2)));
    poly = vaddq_f64(poly, vmulq_f64(t6, vdupq_n_f64(d.k3)));
    poly = vaddq_f64(poly, vmulq_f64(t8, vdupq_n_f64(d.k4)));
    let scale = vdivq_f64(vmulq_f64(thetas, poly), r);
    let (dx, dy) = (to_array(vmulq_f64(x, scale)), to_array(vmulq_f64(y, scale)));
    let (nx, ny) = (to_array(x), to_array(y));
    let pick = |k: usize| {
        if passes[k] {
            (nx[k], ny[k])
        } else {
            (dx[k], dy[k])
        }
    };
    let (a, b) = (pick(0), pick(1));
    (lanes(a.0, b.0), lanes(a.1, b.1))
}

/// `project_normalized`: `(fx dx + skew dy) + cx`, `fy dy + cy`.
#[inline]
#[target_feature(enable = "neon")]
fn pixel(dx: float64x2_t, dy: float64x2_t, k: CameraIntrinsics) -> (float64x2_t, float64x2_t) {
    let u = vaddq_f64(
        vaddq_f64(
            vmulq_f64(dx, vdupq_n_f64(k.fx)),
            vmulq_f64(dy, vdupq_n_f64(k.skew)),
        ),
        vdupq_n_f64(k.cx),
    );
    let v = vaddq_f64(vmulq_f64(dy, vdupq_n_f64(k.fy)), vdupq_n_f64(k.cy));
    (u, v)
}

#[cfg(test)]
mod tests {
    use super::super::{
        normal_equations, normal_equations_neon, normal_equations_scalar, robust_cost,
        robust_cost_neon, robust_cost_scalar,
    };
    use crate::{
        CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel, PixelCoordinate,
        Point3, RobustLoss, RodriguesVector, Se3Transform, Translation3, rodrigues_to_matrix,
    };

    // The inputs of the RVV kernel tests (`pnp/rvv.rs`).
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

    #[test]
    fn robust_cost_matches_scalar_exactly() {
        crate::accel::conform_neon(&["eidos.calibration.pnp_robust_cost"], || {
            let mut rng = Lcg(9);
            for case in 0..240 {
                // Counts through every pair and tail, with points that fail.
                let count = case % 73;
                let mut p = problem(&mut rng, case, count);
                if case % 5 == 4 && count > 0 {
                    p.object[count / 2].z = -100.0;
                }
                for loss in LOSSES {
                    for w in [None, Some(&p.weights[..])] {
                        let args = (&p.object[..], &p.image[..], &p.calibration, &p.pose);
                        let want = robust_cost_scalar(args.0, args.1, args.2, args.3, loss, w);
                        let got = robust_cost_neon(args.0, args.1, args.2, args.3, loss, w);
                        let dispatched = robust_cost(args.0, args.1, args.2, args.3, loss, w);
                        let bits =
                            |r: Option<(f64, f64)>| r.map(|(a, b)| (a.to_bits(), b.to_bits()));
                        assert_eq!(bits(got), bits(want), "case {case}");
                        assert_eq!(bits(dispatched), bits(want), "case {case}");
                    }
                }
            }
        });
    }

    #[test]
    fn normal_equations_match_scalar_exactly() {
        crate::accel::conform_neon(&["eidos.calibration.pnp_normal_equations"], || {
            let mut rng = Lcg(5);
            for case in 0..200 {
                let p = problem(&mut rng, case, 1 + case % 40);
                let loss = LOSSES[case % LOSSES.len()];
                for w in [None, Some(&p.weights[..])] {
                    let args = (&p.object[..], &p.image[..], &p.calibration, &p.pose);
                    let want = normal_equations_scalar(args.0, args.1, args.2, args.3, loss, w);
                    let got = normal_equations_neon(args.0, args.1, args.2, args.3, loss, w);
                    let dispatched = normal_equations(args.0, args.1, args.2, args.3, loss, w);
                    let bits = |r: Option<([[f64; 6]; 6], [f64; 6])>| {
                        r.map(|(n, g)| (n.map(|row| row.map(f64::to_bits)), g.map(f64::to_bits)))
                    };
                    assert_eq!(bits(got), bits(want), "case {case}");
                    assert_eq!(bits(dispatched), bits(want), "case {case}");
                }
            }
        });
    }
}
