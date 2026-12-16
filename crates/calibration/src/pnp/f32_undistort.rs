//! Pure-`f32`, zero-allocation, `#![no_std]` per-corner Brown-Conrady radial
//! and tangential undistortion/distortion for hardware-FPU 32-bit MCUs
//! (`riscv32imafc`, `xtensa`, `thumbv7em-eabihf`).
//!
//! On wide-angle M12 lenses (`120–160 deg` FoV, e.g. `k1 ≈ -0.35, k2 ≈ 0.12`),
//! undistorting a full `1280×960` image costs milliseconds per frame, whereas
//! detecting fiducial corners on the raw distorted image and undistorting **only
//! the 4 sub-pixel corners per tag** via [`undistort_quad_corners_f32`] costs
//! microseconds and eliminates radial/tangential PnP & focal-estimation bias.
//!
//! Uses damped 2×2 analytic-Jacobian Newton iteration on normalized coordinates
//! with a zero-distortion 0-flop fast path, trust-region step clamping, and safe
//! extreme-edge radius clamping. Contains zero heap allocations, zero `unsafe`,
//! zero `f64`, zero `u64` division, and zero `libm` trig/exp/sqrt calls.

use super::f32_square::{CameraCalibrationF32, rsqrt_positive_f32};
use crate::LensModel;

/// Maximum damped Newton iterations per point (typical interior points converge
/// in 3–4 iterations; extreme wide-angle corners in 5–6).
const MAX_UNDISTORT_ITERS: usize = 10;

/// Safe normalized-plane radius clamp (`r <= 8.0`, covering > 165 deg FoV) so
/// extreme or noisy out-of-FOV pixels never diverge to `Inf`/`NaN`.
const MAX_NORM_RADIUS_F32: f32 = 8.0;
const MAX_NORM_RADIUS_SQ_F32: f32 = MAX_NORM_RADIUS_F32 * MAX_NORM_RADIUS_F32;

/// Single-precision pinhole camera intrinsics `(fx, fy, cx, cy)` for fast
/// per-point and per-quad Brown-Conrady undistortion.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PinholeIntrinsicsF32 {
    pub fx: f32,
    pub fy: f32,
    pub cx: f32,
    pub cy: f32,
}

impl PinholeIntrinsicsF32 {
    /// Creates pinhole intrinsics `(fx, fy, cx, cy)`.
    #[inline]
    pub const fn new(fx: f32, fy: f32, cx: f32, cy: f32) -> Self {
        Self { fx, fy, cx, cy }
    }

    /// Extracts `(fx, fy, cx, cy)` from a [`CameraCalibrationF32`].
    #[inline]
    pub const fn from_calibration(cal: &CameraCalibrationF32) -> Self {
        Self {
            fx: cal.fx,
            fy: cal.fy,
            cx: cal.cx,
            cy: cal.cy,
        }
    }

    /// Returns an undistorted pinhole [`CameraCalibrationF32`] using `self`
    /// (for passing undistorted corners directly into `solve_square_pnp_f32` or
    /// `PreparedCameraF32::new`).
    #[inline]
    pub const fn to_pinhole_calibration(&self) -> CameraCalibrationF32 {
        CameraCalibrationF32::pinhole(self.fx, self.fy, self.cx, self.cy)
    }

    /// Combines `self` with 5-parameter Brown-Conrady distortion `dist` into a
    /// full [`CameraCalibrationF32`].
    #[inline]
    pub const fn to_calibration_with_distortion(
        &self,
        dist: &CameraDistortionF32,
    ) -> CameraCalibrationF32 {
        CameraCalibrationF32 {
            fx: self.fx,
            fy: self.fy,
            cx: self.cx,
            cy: self.cy,
            skew: 0.0,
            k1: dist.k1,
            k2: dist.k2,
            k3: dist.k3,
            k4: 0.0,
            k5: 0.0,
            k6: 0.0,
            p1: dist.p1,
            p2: dist.p2,
            lens_model: LensModel::Pinhole,
        }
    }

    #[inline(always)]
    fn reciprocals(&self) -> Option<(f32, f32)> {
        if !(self.fx.is_normal() && self.fy.is_normal() && (self.cx + self.cy).is_finite()) {
            return None;
        }
        let inv_fx = 1.0 / self.fx;
        let inv_fy = 1.0 / self.fy;
        (inv_fx + inv_fy).is_finite().then_some((inv_fx, inv_fy))
    }
}

/// 5-parameter Brown-Conrady radial (`k1, k2, k3`) and tangential (`p1, p2`)
/// lens distortion coefficients in pure `f32`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CameraDistortionF32 {
    pub k1: f32,
    pub k2: f32,
    pub p1: f32,
    pub p2: f32,
    pub k3: f32,
}

impl CameraDistortionF32 {
    /// Zero distortion (triggers the 0-flop identity fast path).
    pub const ZERO: Self = Self {
        k1: 0.0,
        k2: 0.0,
        p1: 0.0,
        p2: 0.0,
        k3: 0.0,
    };

    /// Constructs 5-parameter Brown-Conrady distortion coefficients.
    #[inline]
    pub const fn new(k1: f32, k2: f32, p1: f32, p2: f32, k3: f32) -> Self {
        Self { k1, k2, p1, p2, k3 }
    }

    /// Extracts `(k1, k2, p1, p2, k3)` from a [`CameraCalibrationF32`].
    #[inline]
    pub const fn from_calibration(cal: &CameraCalibrationF32) -> Self {
        Self {
            k1: cal.k1,
            k2: cal.k2,
            p1: cal.p1,
            p2: cal.p2,
            k3: cal.k3,
        }
    }

    /// Returns `true` when all five coefficients are exact zero.
    #[inline(always)]
    pub const fn is_zero(&self) -> bool {
        self.k1 == 0.0 && self.k2 == 0.0 && self.p1 == 0.0 && self.p2 == 0.0 && self.k3 == 0.0
    }

    #[inline(always)]
    fn is_finite(&self) -> bool {
        (self.k1 + self.k2 + self.p1 + self.p2 + self.k3).is_finite()
    }
}

#[inline(always)]
fn clamp_norm_radius(p: [f32; 2]) -> [f32; 2] {
    let r2 = p[0] * p[0] + p[1] * p[1];
    if !r2.is_finite() {
        return [0.0, 0.0];
    }
    if r2 > MAX_NORM_RADIUS_SQ_F32 {
        let s = MAX_NORM_RADIUS_F32 * rsqrt_positive_f32(r2);
        [p[0] * s, p[1] * s]
    } else {
        p
    }
}

#[inline(always)]
fn distort_norm_brown_conrady_f32(p: [f32; 2], d: &CameraDistortionF32) -> [f32; 2] {
    let (x, y) = (p[0], p[1]);
    let x2 = x * x;
    let y2 = y * y;
    let r2 = x2 + y2;
    let radial = 1.0 + r2 * (d.k1 + r2 * (d.k2 + r2 * d.k3));
    let xy2 = 2.0 * x * y;
    [
        x * radial + d.p1 * xy2 + d.p2 * (r2 + 2.0 * x2),
        y * radial + d.p1 * (r2 + 2.0 * y2) + d.p2 * xy2,
    ]
}

#[inline(always)]
fn distort_norm_with_jac_f32(p: [f32; 2], d: &CameraDistortionF32) -> ([f32; 2], [[f32; 2]; 2]) {
    let (x, y) = (p[0], p[1]);
    let x2 = x * x;
    let y2 = y * y;
    let r2 = x2 + y2;
    let radial = 1.0 + r2 * (d.k1 + r2 * (d.k2 + r2 * d.k3));
    let d_radial = d.k1 + r2 * (2.0 * d.k2 + r2 * 3.0 * d.k3);
    let xy2 = 2.0 * x * y;
    let mapped = [
        x * radial + d.p1 * xy2 + d.p2 * (r2 + 2.0 * x2),
        y * radial + d.p1 * (r2 + 2.0 * y2) + d.p2 * xy2,
    ];
    let cross = xy2 * d_radial + 2.0 * (d.p1 * x + d.p2 * y);
    let jac = [
        [
            radial + 2.0 * x2 * d_radial + 2.0 * d.p1 * y + 6.0 * d.p2 * x,
            cross,
        ],
        [
            cross,
            radial + 2.0 * y2 * d_radial + 6.0 * d.p1 * y + 2.0 * d.p2 * x,
        ],
    ];
    (mapped, jac)
}

/// Solves `distort(x, y) = (xd, yd)` in normalized coordinates via damped 2×2
/// Newton iteration with trust-region step clamping and residual descent check.
#[inline]
fn undistort_norm_brown_conrady_f32(distorted: [f32; 2], d: &CameraDistortionF32) -> [f32; 2] {
    let xd = distorted[0];
    let yd = distorted[1];
    let mut pt = clamp_norm_radius([xd, yd]);
    let tol = 1e-6 * (1.0 + xd.abs() + yd.abs());
    let tol2 = tol * tol;

    for _ in 0..MAX_UNDISTORT_ITERS {
        let (mapped, j) = distort_norm_with_jac_f32(pt, d);
        let ex = mapped[0] - xd;
        let ey = mapped[1] - yd;
        let err2 = ex * ex + ey * ey;
        if !err2.is_finite() || err2 <= tol2 {
            return pt;
        }
        let det = j[0][0] * j[1][1] - j[0][1] * j[1][0];
        if !det.is_finite() || det.abs() <= 1e-6 {
            return pt;
        }
        let inv_det = 1.0 / det;
        let mut dx = (j[1][1] * ex - j[0][1] * ey) * inv_det;
        let mut dy = (j[0][0] * ey - j[1][0] * ex) * inv_det;
        let step2 = dx * dx + dy * dy;
        if !step2.is_finite() {
            return pt;
        }
        // Trust-region step norm cap (`<= 1.0` normalized unit) prevents wild
        // overshoot near radial distortion folds at extreme wide-angle edges.
        if step2 > 1.0 {
            let s = rsqrt_positive_f32(step2);
            dx *= s;
            dy *= s;
        }

        // Accept full Newton step when residual decreases; otherwise damp by
        // half up to 2 times so non-monotonic extreme-edge points stay bounded.
        let mut cand = clamp_norm_radius([pt[0] - dx, pt[1] - dy]);
        let mut m = distort_norm_brown_conrady_f32(cand, d);
        let mut next_err2 = (m[0] - xd) * (m[0] - xd) + (m[1] - yd) * (m[1] - yd);
        if !next_err2.is_finite() || next_err2 >= err2 {
            let mut accepted = false;
            for scale in [0.5f32, 0.25f32] {
                cand = clamp_norm_radius([pt[0] - dx * scale, pt[1] - dy * scale]);
                m = distort_norm_brown_conrady_f32(cand, d);
                next_err2 = (m[0] - xd) * (m[0] - xd) + (m[1] - yd) * (m[1] - yd);
                if next_err2 < err2 {
                    accepted = true;
                    break;
                }
            }
            if !accepted {
                return pt;
            }
        }
        pt = cand;
    }
    pt
}

/// Applies forward 5-parameter Brown-Conrady radial/tangential distortion to an
/// undistorted pinhole pixel `(u, v)`, returning the distorted image pixel.
///
/// Fast-paths zero distortion (`dist.is_zero()`) in 0 flops.
#[inline]
pub fn distort_point_brown_conrady_f32(
    u: f32,
    v: f32,
    intrinsics: &PinholeIntrinsicsF32,
    dist: &CameraDistortionF32,
) -> [f32; 2] {
    if dist.is_zero() || !(u + v).is_finite() || !dist.is_finite() {
        return [u, v];
    }
    let Some((inv_fx, inv_fy)) = intrinsics.reciprocals() else {
        return [u, v];
    };
    let xn = (u - intrinsics.cx) * inv_fx;
    let yn = (v - intrinsics.cy) * inv_fy;
    let d = distort_norm_brown_conrady_f32([xn, yn], dist);
    [
        d[0] * intrinsics.fx + intrinsics.cx,
        d[1] * intrinsics.fy + intrinsics.cy,
    ]
}

/// Undistorts a single raw image pixel `(u, v)` under the 5-parameter
/// Brown-Conrady model (`k1, k2, p1, p2, k3`), returning the rectified pinhole
/// pixel `[u_undist, v_undist]` in the same intrinsic pixel coordinates.
///
/// Fast-paths zero distortion (`dist.is_zero()`) in 0 flops and safely clamps
/// diverged extreme-edge points without returning `NaN`/`Inf`.
#[inline]
pub fn undistort_point_brown_conrady_f32(
    u: f32,
    v: f32,
    intrinsics: &PinholeIntrinsicsF32,
    dist: &CameraDistortionF32,
) -> [f32; 2] {
    if dist.is_zero() || !(u + v).is_finite() || !dist.is_finite() {
        return [u, v];
    }
    let Some((inv_fx, inv_fy)) = intrinsics.reciprocals() else {
        return [u, v];
    };
    let xd = (u - intrinsics.cx) * inv_fx;
    let yd = (v - intrinsics.cy) * inv_fy;
    let p = undistort_norm_brown_conrady_f32([xd, yd], dist);
    [
        p[0] * intrinsics.fx + intrinsics.cx,
        p[1] * intrinsics.fy + intrinsics.cy,
    ]
}

/// Undistorts all 4 sub-pixel corners of a detected marker quad under the
/// 5-parameter Brown-Conrady model, hoisting `1/fx`, `1/fy`, and the
/// zero-distortion check once across all 4 corners.
///
/// Feed the returned rectified corners directly into `solve_square_pnp_f32`,
/// `disambiguate_coplanar_poses_f32`, or `estimate_pinhole_focal_from_squares_f32`
/// using the matching undistorted pinhole camera (`intrinsics.to_pinhole_calibration()`).
#[inline]
pub fn undistort_quad_corners_f32(
    corners: &[[f32; 2]; 4],
    intrinsics: &PinholeIntrinsicsF32,
    dist: &CameraDistortionF32,
) -> [[f32; 2]; 4] {
    if dist.is_zero() || !dist.is_finite() {
        return *corners;
    }
    let Some((inv_fx, inv_fy)) = intrinsics.reciprocals() else {
        return *corners;
    };
    let (fx, fy, cx, cy) = (intrinsics.fx, intrinsics.fy, intrinsics.cx, intrinsics.cy);
    let mut out = *corners;
    for i in 0..4 {
        let (u, v) = (corners[i][0], corners[i][1]);
        if !(u + v).is_finite() {
            continue;
        }
        let xd = (u - cx) * inv_fx;
        let yd = (v - cy) * inv_fy;
        let p = undistort_norm_brown_conrady_f32([xd, yd], dist);
        out[i] = [p[0] * fx + cx, p[1] * fy + cy];
    }
    out
}

/// Applies forward 5-parameter Brown-Conrady distortion to all 4 corners of an
/// undistorted quad, hoisting `1/fx`, `1/fy`, and the zero-distortion check
/// once across all 4 corners.
#[inline]
pub fn distort_quad_corners_f32(
    corners: &[[f32; 2]; 4],
    intrinsics: &PinholeIntrinsicsF32,
    dist: &CameraDistortionF32,
) -> [[f32; 2]; 4] {
    if dist.is_zero() || !dist.is_finite() {
        return *corners;
    }
    let Some((inv_fx, inv_fy)) = intrinsics.reciprocals() else {
        return *corners;
    };
    let (fx, fy, cx, cy) = (intrinsics.fx, intrinsics.fy, intrinsics.cx, intrinsics.cy);
    let mut out = *corners;
    for i in 0..4 {
        let (u, v) = (corners[i][0], corners[i][1]);
        if !(u + v).is_finite() {
            continue;
        }
        let xn = (u - cx) * inv_fx;
        let yn = (v - cy) * inv_fy;
        let d = distort_norm_brown_conrady_f32([xn, yn], dist);
        out[i] = [d[0] * fx + cx, d[1] * fy + cy];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pnp::f32_board::{CoplanarDisambiguationConfigF32, disambiguate_coplanar_poses_f32};
    use crate::pnp::f32_focal::estimate_pinhole_focal_from_squares_f32;
    use crate::pnp::f32_multitag::{Se3F32, mat3_mul_f32, so3_exp_f32};
    use crate::pnp::f32_square::{
        PoseCandidateF32, PreparedCameraF32, SquarePoseSolutionF32, project_camera_point_f32,
        solve_square_pnp_prepared_f32,
    };

    fn rot_error_deg(a: [[f32; 3]; 3], b: [[f32; 3]; 3]) -> f32 {
        let mut tr = 0.0f32;
        for c in 0..3 {
            tr += a[0][c] * b[0][c] + a[1][c] * b[1][c] + a[2][c] * b[2][c];
        }
        (((tr - 1.0) * 0.5).clamp(-1.0, 1.0)).acos().to_degrees()
    }

    fn vec_l2_mm(a: [f32; 3], b: [f32; 3]) -> f32 {
        let dx = a[0] - b[0];
        let dy = a[1] - b[1];
        let dz = a[2] - b[2];
        (dx * dx + dy * dy + dz * dz).sqrt() * 1000.0
    }

    #[test]
    fn wide_angle_m12_round_trip_distort_undistort_under_0_005_px_across_1280x960() {
        // Wide-angle M12 lens (~125 deg diagonal FoV on 1280x960)
        let intr = PinholeIntrinsicsF32::new(560.0, 560.0, 640.0, 480.0);
        let dist = CameraDistortionF32::new(-0.35, 0.12, 0.002, -0.001, -0.015);

        let mut max_err_px = 0.0f32;
        let mut tested = 0usize;
        // Sweep across the entire 1280x960 FOV (including extreme corners!).
        for iy in 0..=24 {
            let v = iy as f32 * (960.0 / 24.0);
            for ix in 0..=32 {
                let u = ix as f32 * (1280.0 / 32.0);
                // Start from undistorted pinhole pixel covering the full sensor FOV
                // (normalized radius up to ~1.25 at the corners).
                let d_px = distort_point_brown_conrady_f32(u, v, &intr, &dist);
                let rec = undistort_point_brown_conrady_f32(d_px[0], d_px[1], &intr, &dist);
                let err = ((rec[0] - u).powi(2) + (rec[1] - v).powi(2)).sqrt();
                max_err_px = max_err_px.max(err);
                tested += 1;
            }
        }
        assert!(tested > 800);
        assert!(
            max_err_px < 0.005,
            "round-trip max error {max_err_px:.6} px >= 0.005 px"
        );

        // Zero-distortion fast path returns bit-exact input.
        let zero = CameraDistortionF32::ZERO;
        assert_eq!(
            undistort_point_brown_conrady_f32(123.456, 789.012, &intr, &zero),
            [123.456, 789.012]
        );
        let q = [[10.0, 20.0], [110.0, 25.0], [108.0, 125.0], [12.0, 118.0]];
        assert_eq!(undistort_quad_corners_f32(&q, &intr, &zero), q);

        // Extreme out-of-FOV / non-monotonic fold resilience: never NaN/Inf.
        let extreme_dist = CameraDistortionF32::new(-0.48, 0.05, 0.003, -0.002, 0.0);
        for (eu, ev) in [(-5000.0f32, -4000.0f32), (8000.0, 6000.0), (0.0, 960.0)] {
            let out = undistort_point_brown_conrady_f32(eu, ev, &intr, &extreme_dist);
            assert!(
                out[0].is_finite() && out[1].is_finite(),
                "extreme edge ({eu},{ev}) produced non-finite {out:?}"
            );
        }
    }

    #[test]
    fn undistort_quad_corners_crushes_wide_angle_pnp_and_coplanar_pose_error() {
        let intr = PinholeIntrinsicsF32::new(560.0, 560.0, 640.0, 480.0);
        let dist = CameraDistortionF32::new(-0.35, 0.12, 0.002, -0.001, 0.0);
        let cal_distorted = intr.to_calibration_with_distortion(&dist);
        let cal_pinhole = intr.to_pinhole_calibration();
        let prep_pinhole = PreparedCameraF32::new(&cal_pinhole).expect("pinhole");

        // 4 coplanar oblique tags distributed toward the wide-angle periphery
        // where barrel distortion (`k1 = -0.35`) strongly bends tag geometry.
        let r_true = mat3_mul_f32(
            so3_exp_f32([0.0, 24.0f32.to_radians(), 0.0]),
            so3_exp_f32([-14.0f32.to_radians(), 0.0, 0.0]),
        );
        let tag_size_m = 0.14f32;
        let half = 0.5 * tag_size_m;
        let local = [
            [-half, -half, 0.0],
            [half, -half, 0.0],
            [half, half, 0.0],
            [-half, half, 0.0],
        ];
        let centers: [[f32; 3]; 4] = [
            [-0.45, -0.30, 0.85],
            [0.45, -0.28, 0.85],
            [0.42, 0.30, 0.85],
            [-0.42, 0.28, 0.85],
        ];

        let mut raw_sols = [SquarePoseSolutionF32 {
            best: PoseCandidateF32 {
                camera_from_object: Se3F32 {
                    rotation: r_true,
                    translation: [0.0; 3],
                },
                rms_px: 0.0,
            },
            alternative: None,
            ambiguity: 0.0,
        }; 4];
        let mut und_sols = raw_sols;
        let mut und_quads = [[[0.0f32; 2]; 4]; 4];

        let mut raw_t_err_max = 0.0f32;
        let mut raw_r_err_max = 0.0f32;
        let mut und_t_err_max = 0.0f32;
        let mut und_r_err_max = 0.0f32;

        for i in 0..4 {
            let se3_true = Se3F32 {
                rotation: r_true,
                translation: centers[i],
            };
            let distorted_quad: [[f32; 2]; 4] = core::array::from_fn(|k| {
                let pc = se3_true.transform_point(local[k]);
                project_camera_point_f32(pc, &cal_distorted).expect("visible")
            });
            let rectified_quad = undistort_quad_corners_f32(&distorted_quad, &intr, &dist);
            und_quads[i] = rectified_quad;

            raw_sols[i] = solve_square_pnp_prepared_f32(&distorted_quad, tag_size_m, &prep_pinhole)
                .expect("raw pnp");
            und_sols[i] = solve_square_pnp_prepared_f32(&rectified_quad, tag_size_m, &prep_pinhole)
                .expect("undistorted pnp");
        }

        let cfg = CoplanarDisambiguationConfigF32::DEFAULT;
        let mut raw_out = [raw_sols[0].best; 4];
        let mut und_out = [und_sols[0].best; 4];
        let _ = disambiguate_coplanar_poses_f32(&raw_sols, &cfg, &mut raw_out);
        let und_res = disambiguate_coplanar_poses_f32(&und_sols, &cfg, &mut und_out);
        assert!(und_res.mean_normal_alignment > 0.999);

        for i in 0..4 {
            raw_t_err_max = raw_t_err_max.max(vec_l2_mm(
                raw_out[i].camera_from_object.translation,
                centers[i],
            ));
            raw_r_err_max = raw_r_err_max.max(rot_error_deg(
                raw_out[i].camera_from_object.rotation,
                r_true,
            ));
            und_t_err_max = und_t_err_max.max(vec_l2_mm(
                und_out[i].camera_from_object.translation,
                centers[i],
            ));
            und_r_err_max = und_r_err_max.max(rot_error_deg(
                und_out[i].camera_from_object.rotation,
                r_true,
            ));
        }

        assert!(
            raw_t_err_max > 80.0 && raw_r_err_max > 8.0,
            "expected large uncorrected wide-angle PnP error, got t={raw_t_err_max:.1} mm, r={raw_r_err_max:.2} deg"
        );
        assert!(
            und_t_err_max < 0.5 && und_r_err_max < 0.1,
            "undistorted corners should crush PnP error: got t={und_t_err_max:.3} mm, r={und_r_err_max:.3} deg (vs raw t={raw_t_err_max:.1} mm, r={raw_r_err_max:.2} deg)"
        );

        // Undistorted corners also recover exact pinhole focal length!
        let focal = estimate_pinhole_focal_from_squares_f32(&und_quads, intr.cx, intr.cy)
            .expect("focal on undistorted quads");
        assert!(focal.confident);
        assert!(
            (focal.focal_px - 560.0).abs() / 560.0 < 0.01,
            "expected focal ~560 px on undistorted quads, got {}",
            focal.focal_px
        );
    }

    #[test]
    #[ignore = "timing microbench for undistort_quad_corners_f32 (AVG/P50/P90/P99/MAX)"]
    #[allow(clippy::print_stderr)]
    fn bench_undistort_quad_corners_f32() {
        let intr = PinholeIntrinsicsF32::new(560.0, 560.0, 640.0, 480.0);
        let dist = CameraDistortionF32::new(-0.35, 0.12, 0.002, -0.001, -0.015);
        // 64 quads spanning center to extreme wide-angle corners of 1280x960.
        let mut quads = [[[0.0f32; 2]; 4]; 64];
        for (i, q) in quads.iter_mut().enumerate() {
            let col = (i % 8) as f32;
            let row = (i / 8) as f32;
            let u0 = 60.0 + col * 150.0;
            let v0 = 50.0 + row * 115.0;
            *q = [
                [u0, v0],
                [u0 + 64.0, v0 + 4.0],
                [u0 + 60.0, v0 + 68.0],
                [u0 - 4.0, v0 + 64.0],
            ];
        }
        // Warmup.
        let mut sink = 0.0f32;
        for q in &quads {
            sink += undistort_quad_corners_f32(q, &intr, &dist)[0][0];
        }

        // Measure 200 batches of 64 quads -> report per-quad AVG/P50/P90/P99/MAX in us.
        let mut per_quad_us = [0.0f64; 200];
        for slot in &mut per_quad_us {
            let t0 = std::time::Instant::now();
            for q in &quads {
                let u = undistort_quad_corners_f32(q, &intr, &dist);
                sink += u[0][0];
            }
            *slot = t0.elapsed().as_secs_f64() * 1e6 / quads.len() as f64;
        }
        assert!(sink.is_finite());
        let avg = per_quad_us.iter().sum::<f64>() / per_quad_us.len() as f64;
        per_quad_us.sort_by(|a, b| a.total_cmp(b));
        let p50 = per_quad_us[100];
        let p90 = per_quad_us[180];
        let p99 = per_quad_us[198];
        let max = per_quad_us[199];
        eprintln!(
            "undistort_quad_corners_f32 (wide M12 1280x960): AVG={avg:.4} us/quad | P50={p50:.4} us | P90={p90:.4} us | P99={p99:.4} us | MAX={max:.4} us"
        );
    }
}
