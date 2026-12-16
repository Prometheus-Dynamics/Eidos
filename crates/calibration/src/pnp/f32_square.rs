//! Single-precision (`f32`), zero-allocation, `#![no_std]` planar-square IPPE
//! pose solver for hardware-FPU 32-bit MCUs (`riscv32imafc`, `xtensa-esp32s3`,
//! `thumbv7em-eabihf`).
//!
//! Uses a closed-form 4-point canonical-square (`[-1, 1]^2`) homography via a
//! 2x2 linear solve (avoiding 8x8 Gauss-Jordan elimination and scale-induced
//! `f32` conditioning loss), Collins & Bartoli IPPE rotation extraction using
//! the exact `B^{-1} = rv[0..2, 0..2]` identity and shared dual-branch matrix
//! multiply, closed-form centered Schur-complement planar translation (1
//! division shared across both IPPE branches), 4-way batch depth inversion for
//! reprojection scoring and AR overlay projection, and trig-free trace
//! comparison for flip ambiguity. Contains zero `f64` operations so bare-metal
//! linkers do not pull soft-double routines when callers use
//! [`CameraCalibrationF32`].

use crate::{CalibrationStatus, CameraCalibration, LensModel};
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// [`super::AMBIGUITY_ERROR_FLOOR_PX`] in single precision.
const AMBIGUITY_ERROR_FLOOR_PX_F32: f32 = 0.212_132_03;

/// `super::SAME_POSE_CHORD2` in single precision.
const SAME_POSE_CHORD2_F32: f32 = 0.002_740_930_5;

/// `super::ONE_BRANCH_CHORD2` in single precision.
const ONE_BRANCH_CHORD2_F32: f32 = 1e-6;

/// Row-major 3x3 single-precision matrix.
type Mat3F32 = [[f32; 3]; 3];

/// Largest angle off the optical axis an unprojected fisheye ray may have.
const FISHEYE_MAX_THETA_F32: f32 = core::f32::consts::FRAC_PI_2 - 1e-4;

/// Maximum Newton iterations for single-precision lens undistortion.
const NEWTON_STEPS_F32: usize = 12;

#[cold]
#[inline(never)]
#[allow(dead_code)]
fn rsqrt_fallback_f32(x: f32) -> f32 {
    1.0 / x.sqrt()
}

#[cold]
#[inline(never)]
#[allow(dead_code)]
fn sqrt_fallback_f32(x: f32) -> f32 {
    x.sqrt()
}

/// Fast, 100%-safe, `<= 1 ULP` IEEE-754 single-precision inverse square root
/// (`1 / sqrt(x)`) for positive normal `x`.
///
/// Uses direct hardware `1.0 / x.sqrt()` whenever `eidos_core::math::HAS_HW_SQRT_F32`
/// is true (e.g. `std` hosts and RISC-V targets with hardware `fsqrt.s`), and
/// Lomont's bit-level seed plus three residual-form Newton-Raphson iterations
/// on `no_std` targets without a single-instruction hardware `sqrtf`.
#[inline(always)]
pub(super) fn rsqrt_positive_f32(x: f32) -> f32 {
    if eidos_core::math::HAS_HW_SQRT_F32 {
        return 1.0 / x.sqrt();
    }
    if !(1e-36..=1e36).contains(&x) {
        return rsqrt_fallback_f32(x);
    }
    let half_x = 0.5 * x;
    let mut y = f32::from_bits(0x5f37_5a86u32.wrapping_sub(x.to_bits() >> 1));
    y += y * (0.5 - (half_x * y) * y);
    y += y * (0.5 - (half_x * y) * y);
    y += y * (0.5 - (half_x * y) * y);
    y
}

/// Fast `<= 1 ULP` single-precision square root for `x >= 0`: lowers to a
/// single hardware `fsqrt.s` when `eidos_core::math::HAS_HW_SQRT_F32` is true,
/// avoiding software `libm::sqrtf` calls on targets without hardware `sqrt`.
#[inline(always)]
pub(super) fn sqrt_nonneg_f32(x: f32) -> f32 {
    if x <= 0.0 {
        0.0
    } else if eidos_core::math::HAS_HW_SQRT_F32 {
        x.sqrt()
    } else if (1e-36..=1e36).contains(&x) {
        x * rsqrt_positive_f32(x)
    } else {
        sqrt_fallback_f32(x)
    }
}

/// 8-way batch reciprocal (`[1/z0, ..., 1/z7]`) using Montgomery's trick
/// (1 `fdiv.s` instead of 8 `fdiv.s`). Returns `None` if any `z` is non-finite
/// or `<= 1e-6`.
#[inline(always)]
pub(super) fn inv_z8_f32(z: [f32; 8]) -> Option<[f32; 8]> {
    let [z0, z1, z2, z3, z4, z5, z6, z7] = z;
    if !(z0 > 1e-6
        && z1 > 1e-6
        && z2 > 1e-6
        && z3 > 1e-6
        && z4 > 1e-6
        && z5 > 1e-6
        && z6 > 1e-6
        && z7 > 1e-6)
        || !(z0 + z1 + z2 + z3 + z4 + z5 + z6 + z7).is_finite()
    {
        return None;
    }
    let p01 = z0 * z1;
    let p23 = z2 * z3;
    let p45 = z4 * z5;
    let p67 = z6 * z7;
    let p0123 = p01 * p23;
    let p4567 = p45 * p67;
    let total = p0123 * p4567;
    if !(total > 0.0 && total.is_finite()) {
        // Underflow/overflow on extreme depths: fall back to two 4-way batches.
        let a = inv_z4_f32([z0, z1, z2, z3])?;
        let b = inv_z4_f32([z4, z5, z6, z7])?;
        return Some([a[0], a[1], a[2], a[3], b[0], b[1], b[2], b[3]]);
    }
    let inv_all = 1.0 / total;
    let inv_0123 = p4567 * inv_all;
    let inv_4567 = p0123 * inv_all;
    let inv_01 = p23 * inv_0123;
    let inv_23 = p01 * inv_0123;
    let inv_45 = p67 * inv_4567;
    let inv_67 = p45 * inv_4567;
    Some([
        z1 * inv_01,
        z0 * inv_01,
        z3 * inv_23,
        z2 * inv_23,
        z5 * inv_45,
        z4 * inv_45,
        z7 * inv_67,
        z6 * inv_67,
    ])
}

#[cold]
#[inline(never)]
fn inv_z4_fallback_f32(z: [f32; 4]) -> [f32; 4] {
    [1.0 / z[0], 1.0 / z[1], 1.0 / z[2], 1.0 / z[3]]
}

/// 4-way batch reciprocal (`[1/z0, 1/z1, 1/z2, 1/z3]`) using Montgomery's trick
/// (1 `fdiv.s` + 8 `fmul.s` instead of 4 `fdiv.s`). Returns `None` if any `z`
/// is non-finite or `<= 1e-6`.
#[inline(always)]
pub(super) fn inv_z4_f32(z: [f32; 4]) -> Option<[f32; 4]> {
    let [z0, z1, z2, z3] = z;
    if !(z0 > 1e-6 && z1 > 1e-6 && z2 > 1e-6 && z3 > 1e-6) || !(z0 + z1 + z2 + z3).is_finite() {
        return None;
    }
    let p01 = z0 * z1;
    let p23 = z2 * z3;
    let p0123 = p01 * p23;
    if p0123 > 1e-20 && p0123 < 1e20 {
        let inv_all = 1.0 / p0123;
        let inv_01 = inv_all * p23;
        let inv_23 = inv_all * p01;
        Some([inv_01 * z1, inv_01 * z0, inv_23 * z3, inv_23 * z2])
    } else {
        Some(inv_z4_fallback_f32(z))
    }
}

/// Single-precision camera intrinsics and lens distortion for
/// [`solve_square_pnp_f32`].
///
/// Construct directly with [`CameraCalibrationF32::pinhole`] (or field literals)
/// in bare-metal `f32`-FPU firmware to avoid linking any `f64` conversion or
/// soft-double helpers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraCalibrationF32 {
    pub fx: f32,
    pub fy: f32,
    pub cx: f32,
    pub cy: f32,
    pub skew: f32,
    pub k1: f32,
    pub k2: f32,
    pub k3: f32,
    pub k4: f32,
    pub k5: f32,
    pub k6: f32,
    pub p1: f32,
    pub p2: f32,
    pub lens_model: LensModel,
}

impl CameraCalibrationF32 {
    /// Undistorted pinhole camera (`k1..k6 = 0, p1 = p2 = 0, skew = 0`).
    pub const fn pinhole(fx: f32, fy: f32, cx: f32, cy: f32) -> Self {
        Self {
            fx,
            fy,
            cx,
            cy,
            skew: 0.0,
            k1: 0.0,
            k2: 0.0,
            k3: 0.0,
            k4: 0.0,
            k5: 0.0,
            k6: 0.0,
            p1: 0.0,
            p2: 0.0,
            lens_model: LensModel::Pinhole,
        }
    }

    /// Converts a double-precision [`CameraCalibration`] to single precision.
    pub fn from_calibration(cal: &CameraCalibration) -> Self {
        Self {
            fx: cal.intrinsics.fx as f32,
            fy: cal.intrinsics.fy as f32,
            cx: cal.intrinsics.cx as f32,
            cy: cal.intrinsics.cy as f32,
            skew: cal.intrinsics.skew as f32,
            k1: cal.distortion.k1 as f32,
            k2: cal.distortion.k2 as f32,
            k3: cal.distortion.k3 as f32,
            k4: cal.distortion.k4 as f32,
            k5: cal.distortion.k5 as f32,
            k6: cal.distortion.k6 as f32,
            p1: cal.distortion.p1 as f32,
            p2: cal.distortion.p2 as f32,
            lens_model: cal.lens_model,
        }
    }

    /// Whether the calibration has finite positive focal lengths and finite
    /// principal point, skew, and distortion coefficients.
    pub fn status(&self) -> CalibrationStatus {
        let coeffs_sum =
            self.k1 + self.k2 + self.k3 + self.k4 + self.k5 + self.k6 + self.p1 + self.p2;
        if self.fx > 0.0
            && self.fy > 0.0
            && (self.fx + self.fy + self.cx + self.cy + self.skew + coeffs_sum).is_finite()
        {
            CalibrationStatus::Calibrated
        } else {
            CalibrationStatus::Uncalibrated
        }
    }

    /// Whether any pinhole distortion coefficient is non-zero.
    #[inline]
    pub fn has_pinhole_distortion(&self) -> bool {
        self.k1 != 0.0
            || self.k2 != 0.0
            || self.k3 != 0.0
            || self.k4 != 0.0
            || self.k5 != 0.0
            || self.k6 != 0.0
            || self.p1 != 0.0
            || self.p2 != 0.0
    }
}

/// Pre-classified lens distortion mode hoisted outside per-corner loops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LensModeF32 {
    /// Pinhole with all distortion coefficients zero.
    PinholeUndistorted,
    /// Standard 5-parameter Brown-Conrady (`k4 == k5 == k6 == 0`, denominator
    /// is identically `1.0`, eliminating per-iteration divisions).
    PinholeRadial5,
    /// Full 8-parameter rational Brown-Conrady (`k4 | k5 | k6 != 0`).
    PinholeRational,
    /// Equidistant fisheye model.
    Fisheye,
}

/// Pre-validated single-precision camera calibration with precomputed
/// reciprocal focal lengths and hoisted distortion dispatch.
///
/// Construct once per frame (or per multi-tag batch) via
/// [`PreparedCameraF32::new`] to amortize validation, `1/fx`, `1/fy`, and
/// distortion-flag inspection across every solved tag and projected overlay.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PreparedCameraF32 {
    cal: CameraCalibrationF32,
    inv_fx: f32,
    inv_fy: f32,
    has_skew: bool,
    mode: LensModeF32,
}

impl PreparedCameraF32 {
    /// Validates `cal` and precomputes `1/fx`, `1/fy`, and distortion dispatch.
    /// Returns `None` if `cal` is uncalibrated or has non-normal focal lengths.
    #[inline]
    pub fn new(cal: &CameraCalibrationF32) -> Option<Self> {
        if cal.status() == CalibrationStatus::Uncalibrated
            || !cal.fx.is_normal()
            || !cal.fy.is_normal()
        {
            return None;
        }
        let inv_fx = 1.0 / cal.fx;
        let inv_fy = 1.0 / cal.fy;
        if !(inv_fx + inv_fy).is_finite() {
            return None;
        }
        let mode = match cal.lens_model {
            LensModel::Pinhole => {
                if !cal.has_pinhole_distortion() {
                    LensModeF32::PinholeUndistorted
                } else if cal.k4 == 0.0 && cal.k5 == 0.0 && cal.k6 == 0.0 {
                    LensModeF32::PinholeRadial5
                } else {
                    LensModeF32::PinholeRational
                }
            }
            LensModel::Fisheye => LensModeF32::Fisheye,
        };
        Some(Self {
            cal: *cal,
            inv_fx,
            inv_fy,
            has_skew: cal.skew != 0.0,
            mode,
        })
    }

    #[inline(always)]
    pub(super) fn unproject_pixel(&self, pixel: [f32; 2]) -> Option<[f32; 2]> {
        let y = (pixel[1] - self.cal.cy) * self.inv_fy;
        let x = if self.has_skew {
            (pixel[0] - self.cal.cx - self.cal.skew * y) * self.inv_fx
        } else {
            (pixel[0] - self.cal.cx) * self.inv_fx
        };
        if !(x + y).is_finite() {
            return None;
        }
        match self.mode {
            LensModeF32::PinholeUndistorted => Some([x, y]),
            LensModeF32::PinholeRadial5 => undistort_pinhole_f32::<false>([x, y], &self.cal),
            LensModeF32::PinholeRational => undistort_pinhole_f32::<true>([x, y], &self.cal),
            LensModeF32::Fisheye => undistort_fisheye_f32([x, y], &self.cal),
        }
    }

    #[cold]
    #[inline(never)]
    fn distort_norms_cold(&self, norms: &mut [[f32; 2]]) {
        match self.mode {
            LensModeF32::PinholeUndistorted => {}
            LensModeF32::PinholeRadial5 => {
                for n in norms {
                    *n = distort_pinhole_f32::<false>(*n, &self.cal);
                }
            }
            LensModeF32::PinholeRational => {
                for n in norms {
                    *n = distort_pinhole_f32::<true>(*n, &self.cal);
                }
            }
            LensModeF32::Fisheye => {
                for n in norms {
                    *n = distort_fisheye_f32(*n, &self.cal);
                }
            }
        }
    }

    /// Projects four camera-frame 3D points using one shared 4-way batch depth
    /// inversion (`1 fdiv.s` instead of `4`) and a single hoisted lens-mode
    /// dispatch so the undistorted pinhole path stays compact in I-cache.
    #[inline]
    pub(super) fn project_four(&self, pts: [[f32; 3]; 4]) -> Option<[(f32, f32); 4]> {
        let inv_z = inv_z4_f32([pts[0][2], pts[1][2], pts[2][2], pts[3][2]])?;
        let mut norms = [
            [pts[0][0] * inv_z[0], pts[0][1] * inv_z[0]],
            [pts[1][0] * inv_z[1], pts[1][1] * inv_z[1]],
            [pts[2][0] * inv_z[2], pts[2][1] * inv_z[2]],
            [pts[3][0] * inv_z[3], pts[3][1] * inv_z[3]],
        ];
        if self.mode != LensModeF32::PinholeUndistorted {
            self.distort_norms_cold(&mut norms);
        }
        let fx = self.cal.fx;
        let fy = self.cal.fy;
        let cx = self.cal.cx;
        let cy = self.cal.cy;
        let skew = self.cal.skew;
        let out = if self.has_skew {
            [
                (
                    fx * norms[0][0] + skew * norms[0][1] + cx,
                    fy * norms[0][1] + cy,
                ),
                (
                    fx * norms[1][0] + skew * norms[1][1] + cx,
                    fy * norms[1][1] + cy,
                ),
                (
                    fx * norms[2][0] + skew * norms[2][1] + cx,
                    fy * norms[2][1] + cy,
                ),
                (
                    fx * norms[3][0] + skew * norms[3][1] + cx,
                    fy * norms[3][1] + cy,
                ),
            ]
        } else {
            [
                (fx * norms[0][0] + cx, fy * norms[0][1] + cy),
                (fx * norms[1][0] + cx, fy * norms[1][1] + cy),
                (fx * norms[2][0] + cx, fy * norms[2][1] + cy),
                (fx * norms[3][0] + cx, fy * norms[3][1] + cy),
            ]
        };
        if !(out[0].0 + out[0].1 + out[1].0 + out[1].1 + out[2].0 + out[2].1 + out[3].0 + out[3].1)
            .is_finite()
        {
            return None;
        }
        Some(out)
    }

    /// Projects eight camera-frame 3D points (e.g. an AR wireframe cube) using
    /// one shared 8-way Montgomery depth inversion (`1 fdiv.s` instead of `8`)
    /// and a single hoisted lens-mode dispatch.
    #[inline]
    pub(super) fn project_eight(&self, pts: [[f32; 3]; 8]) -> Option<[(f32, f32); 8]> {
        let inv_z = inv_z8_f32([
            pts[0][2], pts[1][2], pts[2][2], pts[3][2], pts[4][2], pts[5][2], pts[6][2], pts[7][2],
        ])?;
        let mut norms = core::array::from_fn::<[f32; 2], 8, _>(|i| {
            [pts[i][0] * inv_z[i], pts[i][1] * inv_z[i]]
        });
        if self.mode != LensModeF32::PinholeUndistorted {
            self.distort_norms_cold(&mut norms);
        }
        let fx = self.cal.fx;
        let fy = self.cal.fy;
        let cx = self.cal.cx;
        let cy = self.cal.cy;
        let skew = self.cal.skew;
        let out = if self.has_skew {
            core::array::from_fn::<(f32, f32), 8, _>(|i| {
                (
                    fx * norms[i][0] + skew * norms[i][1] + cx,
                    fy * norms[i][1] + cy,
                )
            })
        } else {
            core::array::from_fn::<(f32, f32), 8, _>(|i| {
                (fx * norms[i][0] + cx, fy * norms[i][1] + cy)
            })
        };
        let mut sum = 0.0f32;
        for &(u, v) in &out {
            sum += u + v;
        }
        if !sum.is_finite() {
            return None;
        }
        Some(out)
    }

    /// Projects a camera-frame 3D point `p` (given precomputed `inv_z = 1 / p[2]`)
    /// into distorted pixels `[u, v]` together with its `2x3` pixel Jacobian
    /// `d(u, v) / d(X, Y, Z)` in pure `f32` (zero `libm` trig/sqrt).
    #[inline]
    pub(super) fn project_with_jacobian(
        &self,
        p: [f32; 3],
        inv_z: f32,
    ) -> Option<([f32; 2], [[f32; 3]; 2])> {
        let x = p[0] * inv_z;
        let y = p[1] * inv_z;
        let (dist, jd) = match self.mode {
            LensModeF32::PinholeUndistorted => ([x, y], [[1.0f32, 0.0], [0.0, 1.0]]),
            LensModeF32::PinholeRadial5 => pinhole_with_jacobian_f32::<false>([x, y], &self.cal),
            LensModeF32::PinholeRational => pinhole_with_jacobian_f32::<true>([x, y], &self.cal),
            LensModeF32::Fisheye => fisheye_with_jacobian_f32([x, y], &self.cal),
        };
        let fx = self.cal.fx;
        let fy = self.cal.fy;
        let skew = self.cal.skew;
        let (u, kd00, kd01) = if self.has_skew {
            (
                fx * dist[0] + skew * dist[1] + self.cal.cx,
                fx * jd[0][0] + skew * jd[1][0],
                fx * jd[0][1] + skew * jd[1][1],
            )
        } else {
            (fx * dist[0] + self.cal.cx, fx * jd[0][0], fx * jd[0][1])
        };
        let v = fy * dist[1] + self.cal.cy;
        let kd10 = fy * jd[1][0];
        let kd11 = fy * jd[1][1];
        if !(u + v).is_finite() {
            return None;
        }
        let ju_x = kd00 * inv_z;
        let ju_y = kd01 * inv_z;
        let ju_z = -(ju_x * x + ju_y * y);
        let jv_x = kd10 * inv_z;
        let jv_y = kd11 * inv_z;
        let jv_z = -(jv_x * x + jv_y * y);
        Some(([u, v], [[ju_x, ju_y, ju_z], [jv_x, jv_y, jv_z]]))
    }
}

/// Single-precision rigid transform `camera = R * object + t`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Se3TransformF32 {
    /// Row-major 3x3 rotation matrix `R`.
    pub rotation: [[f32; 3]; 3],
    /// Translation vector `[tx, ty, tz]` in the units of the tag edge `side`.
    pub translation: [f32; 3],
}

impl Se3TransformF32 {
    /// Builds a rigid transform directly from an already-normalized unit
    /// quaternion `[x, y, z, w]` (skipping a redundant `fsqrt.s + fdiv.s`).
    #[inline]
    pub(super) fn from_unit_quaternion_xyzw(unit_xyzw: [f32; 4], translation: [f32; 3]) -> Self {
        let [x, y, z, w] = unit_xyzw;
        let (xx, yy, zz) = (x * x, y * y, z * z);
        let (xy, xz, yz) = (x * y, x * z, y * z);
        let (wx, wy, wz) = (w * x, w * y, w * z);
        Self {
            rotation: [
                [1.0 - 2.0 * (yy + zz), 2.0 * (xy - wz), 2.0 * (xz + wy)],
                [2.0 * (xy + wz), 1.0 - 2.0 * (xx + zz), 2.0 * (yz - wx)],
                [2.0 * (xz - wy), 2.0 * (yz + wx), 1.0 - 2.0 * (xx + yy)],
            ],
            translation,
        }
    }

    /// Builds a rigid transform from a unit quaternion `[x, y, z, w]` (matching
    /// `eidos_aruco::TagPose::rotation`) and translation `[tx, ty, tz]` in pure
    /// `f32`, normalizing the quaternion first. Returns `None` if any component
    /// is non-finite or the quaternion has near-zero norm.
    pub fn from_quaternion_xyzw(rotation_xyzw: [f32; 4], translation: [f32; 3]) -> Option<Self> {
        let [qx, qy, qz, qw] = rotation_xyzw;
        let [tx, ty, tz] = translation;
        if !(qx + qy + qz + qw + tx + ty + tz).is_finite() {
            return None;
        }
        let norm_sq = qx * qx + qy * qy + qz * qz + qw * qw;
        if norm_sq <= 1e-12 {
            return None;
        }
        let inv = rsqrt_positive_f32(norm_sq);
        Some(Self::from_unit_quaternion_xyzw(
            [qx * inv, qy * inv, qz * inv, qw * inv],
            translation,
        ))
    }

    /// Transforms an object-frame 3D point into the camera frame (`R * p + t`).
    #[inline]
    pub fn transform_point(&self, point: [f32; 3]) -> [f32; 3] {
        let r = self.rotation;
        let t = self.translation;
        [
            r[0][0] * point[0] + r[0][1] * point[1] + r[0][2] * point[2] + t[0],
            r[1][0] * point[0] + r[1][1] * point[1] + r[1][2] * point[2] + t[1],
            r[2][0] * point[0] + r[2][1] * point[1] + r[2][2] * point[2] + t[2],
        ]
    }

    /// Rigid inverse `(R^T, -R^T * t)` in pure `f32`.
    #[inline]
    pub fn inverse(&self) -> Self {
        let r = self.rotation;
        let t = self.translation;
        let rt = [
            [r[0][0], r[1][0], r[2][0]],
            [r[0][1], r[1][1], r[2][1]],
            [r[0][2], r[1][2], r[2][2]],
        ];
        Self {
            rotation: rt,
            translation: [
                -(rt[0][0] * t[0] + rt[0][1] * t[1] + rt[0][2] * t[2]),
                -(rt[1][0] * t[0] + rt[1][1] * t[1] + rt[1][2] * t[2]),
                -(rt[2][0] * t[0] + rt[2][1] * t[1] + rt[2][2] * t[2]),
            ],
        }
    }

    /// Rigid composition `self * other = (R_a * R_b, R_a * t_b + t_a)` in pure `f32`.
    #[inline]
    pub fn compose(&self, other: &Self) -> Self {
        let a = self.rotation;
        let b = other.rotation;
        let mut r = [[0.0f32; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                r[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j];
            }
        }
        Self {
            rotation: r,
            translation: self.transform_point(other.translation),
        }
    }

    /// Unit quaternion `[x, y, z, w]` matching `eidos_aruco::TagPose::rotation`.
    pub fn to_quaternion_xyzw(&self) -> [f32; 4] {
        let m = self.rotation;
        let trace = m[0][0] + m[1][1] + m[2][2];
        let (x, y, z, w) = if trace > 0.0 {
            let v = trace + 1.0;
            let inv_s = 0.5 * rsqrt_positive_f32(v);
            (
                (m[2][1] - m[1][2]) * inv_s,
                (m[0][2] - m[2][0]) * inv_s,
                (m[1][0] - m[0][1]) * inv_s,
                v * inv_s,
            )
        } else if m[0][0] > m[1][1] && m[0][0] > m[2][2] {
            let v = (1.0 + m[0][0] - m[1][1] - m[2][2]).max(1e-12);
            let inv_s = 0.5 * rsqrt_positive_f32(v);
            (
                v * inv_s,
                (m[0][1] + m[1][0]) * inv_s,
                (m[0][2] + m[2][0]) * inv_s,
                (m[2][1] - m[1][2]) * inv_s,
            )
        } else if m[1][1] > m[2][2] {
            let v = (1.0 + m[1][1] - m[0][0] - m[2][2]).max(1e-12);
            let inv_s = 0.5 * rsqrt_positive_f32(v);
            (
                (m[0][1] + m[1][0]) * inv_s,
                v * inv_s,
                (m[1][2] + m[2][1]) * inv_s,
                (m[0][2] - m[2][0]) * inv_s,
            )
        } else {
            let v = (1.0 + m[2][2] - m[0][0] - m[1][1]).max(1e-12);
            let inv_s = 0.5 * rsqrt_positive_f32(v);
            (
                (m[0][2] + m[2][0]) * inv_s,
                (m[1][2] + m[2][1]) * inv_s,
                v * inv_s,
                (m[1][0] - m[0][1]) * inv_s,
            )
        };
        let norm_sq = x * x + y * y + z * z + w * w;
        if (norm_sq - 1.0).abs() < 1e-2 {
            // Orthogonal SO(3) rotation matrices already yield `norm_sq ~= 1.0`;
            // one Newton-Raphson step (`1.5 - 0.5 * norm_sq`) achieves full
            // 24-bit `f32` precision with zero `fsqrt.s` and zero `fdiv.s`.
            let inv = 1.5 - 0.5 * norm_sq;
            [x * inv, y * inv, z * inv, w * inv]
        } else if norm_sq > 0.0 && norm_sq.is_finite() {
            let inv = rsqrt_positive_f32(norm_sq);
            [x * inv, y * inv, z * inv, w * inv]
        } else {
            [0.0, 0.0, 0.0, 1.0]
        }
    }
}

/// One single-precision IPPE square pose and its reprojection RMS in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PoseCandidateF32 {
    pub camera_from_object: Se3TransformF32,
    pub rms_px: f32,
}

/// Both IPPE square poses solved in single precision, closed form and ordered
/// by distorted-image reprojection error, with their flip ambiguity in
/// `[0, 1]` as the f64 [`super::SquarePoseSolution`] scores it. `alternative`
/// is the other branch, `None` (ambiguity 0) when the two are one pose.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SquarePoseSolutionF32 {
    pub best: PoseCandidateF32,
    pub alternative: Option<PoseCandidateF32>,
    pub ambiguity: f32,
}

impl SquarePoseSolutionF32 {
    /// Selects between [`Self::best`] and [`Self::alternative`] by rotation
    /// continuity against a previous 3×3 rotation matrix `prev_rotation` using
    /// exact relative trace `tr(R_prev^T R_cand) = 1 + 2 cos(theta)` (zero
    /// trig, zero `sqrt`, zero `f64`).
    ///
    /// Returns `(chosen_candidate, chose_alternative)`. The alternative branch
    /// is eligible whenever `max_error_ratio > 0.0` and
    /// `alt.rms_px <= best.rms_px.max(0.25) * max_error_ratio.max(1.0)` (the
    /// `0.25 px` floor keeps sub-pixel corner noise from locking out the true
    /// continuous branch when both solutions are sub-pixel).
    #[inline]
    pub fn select_closest_rotation_mat(
        &self,
        prev_rotation: [[f32; 3]; 3],
        max_error_ratio: f32,
    ) -> (PoseCandidateF32, bool) {
        let Some(alt) = self.alternative else {
            return (self.best, false);
        };
        if !(max_error_ratio > 0.0 && max_error_ratio.is_finite()) {
            return (self.best, false);
        }
        let eff_best = self.best.rms_px.max(0.25);
        let max_alt_rms = eff_best * max_error_ratio.max(1.0);
        if !alt.rms_px.is_finite() || alt.rms_px > max_alt_rms {
            return (self.best, false);
        }
        let tr_best =
            rotation_relative_trace_f32(&prev_rotation, &self.best.camera_from_object.rotation);
        let tr_alt = rotation_relative_trace_f32(&prev_rotation, &alt.camera_from_object.rotation);
        if tr_alt > tr_best {
            (alt, true)
        } else {
            (self.best, false)
        }
    }

    /// Selects between [`Self::best`] and [`Self::alternative`] by rotation
    /// continuity against a previous unit quaternion `prev_quat_xyzw`
    /// (`[x, y, z, w]`) in pure `f32` (zero trig, zero `f64`).
    #[inline]
    pub fn select_closest_rotation(
        &self,
        prev_quat_xyzw: [f32; 4],
        max_error_ratio: f32,
    ) -> (PoseCandidateF32, bool) {
        let Some(prev_se3) = Se3TransformF32::from_quaternion_xyzw(prev_quat_xyzw, [0.0; 3]) else {
            return (self.best, false);
        };
        self.select_closest_rotation_mat(prev_se3.rotation, max_error_ratio)
    }
}

/// Unprojects pixel `[u, v]` to undistorted normalized coordinates `[x/z, y/z]`
/// in pure single precision.
#[inline]
pub fn unproject_pixel_f32(pixel: [f32; 2], cal: &CameraCalibrationF32) -> Option<[f32; 2]> {
    if !cal.fx.is_normal() || !cal.fy.is_normal() {
        return None;
    }
    let y = (pixel[1] - cal.cy) / cal.fy;
    let x = (pixel[0] - cal.cx - cal.skew * y) / cal.fx;
    if !(x + y).is_finite() {
        return None;
    }
    match cal.lens_model {
        LensModel::Pinhole => {
            if !cal.has_pinhole_distortion() {
                Some([x, y])
            } else if cal.k4 == 0.0 && cal.k5 == 0.0 && cal.k6 == 0.0 {
                undistort_pinhole_f32::<false>([x, y], cal)
            } else {
                undistort_pinhole_f32::<true>([x, y], cal)
            }
        }
        LensModel::Fisheye => undistort_fisheye_f32([x, y], cal),
    }
}

/// Projects a camera-frame 3D point `[x, y, z]` (`z > 0`) to distorted pixels
/// `[u, v]` in pure single precision.
#[inline]
pub fn project_camera_point_f32(point: [f32; 3], cal: &CameraCalibrationF32) -> Option<[f32; 2]> {
    if point[2] <= 1e-6 || !(point[0] + point[1] + point[2]).is_finite() {
        return None;
    }
    let inv_z = 1.0 / point[2];
    let norm = [point[0] * inv_z, point[1] * inv_z];
    let dist = match cal.lens_model {
        LensModel::Pinhole => {
            if !cal.has_pinhole_distortion() {
                norm
            } else if cal.k4 == 0.0 && cal.k5 == 0.0 && cal.k6 == 0.0 {
                distort_pinhole_f32::<false>(norm, cal)
            } else {
                distort_pinhole_f32::<true>(norm, cal)
            }
        }
        LensModel::Fisheye => distort_fisheye_f32(norm, cal),
    };
    let u = cal.fx * dist[0] + cal.skew * dist[1] + cal.cx;
    let v = cal.fy * dist[1] + cal.cy;
    (u + v).is_finite().then_some([u, v])
}

/// Projects the object-frame origin `(0, 0, 0)` and the three positive axis
/// tips `(+axis_len, 0, 0)`, `(0, +axis_len, 0)`, `(0, 0, +axis_len)` through
/// `calibration` into distorted pixel coordinates `(origin, x_tip, y_tip, z_tip)`.
///
/// Pure `f32`, zero heap allocations, zero `f64`, and zero extra `libm` calls.
/// Returns `None` if `axis_len` is not finite/positive, `calibration` is
/// uncalibrated, or any axis endpoint lies behind the camera.
#[inline]
pub fn project_se3_axes_f32(
    pose: &Se3TransformF32,
    calibration: &CameraCalibrationF32,
    axis_len: f32,
) -> Option<[(f32, f32); 4]> {
    let prep = PreparedCameraF32::new(calibration)?;
    project_se3_axes_prepared_f32(pose, &prep, axis_len)
}

/// [`project_se3_axes_f32`] using a pre-validated [`PreparedCameraF32`].
#[inline]
pub fn project_se3_axes_prepared_f32(
    pose: &Se3TransformF32,
    calibration: &PreparedCameraF32,
    axis_len: f32,
) -> Option<[(f32, f32); 4]> {
    if !(axis_len.is_finite() && axis_len > 0.0) {
        return None;
    }
    let t = pose.translation;
    let r = pose.rotation;
    let pts = [
        t,
        [
            t[0] + r[0][0] * axis_len,
            t[1] + r[1][0] * axis_len,
            t[2] + r[2][0] * axis_len,
        ],
        [
            t[0] + r[0][1] * axis_len,
            t[1] + r[1][1] * axis_len,
            t[2] + r[2][1] * axis_len,
        ],
        [
            t[0] + r[0][2] * axis_len,
            t[1] + r[1][2] * axis_len,
            t[2] + r[2][2] * axis_len,
        ],
    ];
    calibration.project_four(pts)
}

/// Projects the 8 screen-space vertices of a 3D wireframe cube of edge `side`
/// resting on a square marker in pure `f32` (zero heap allocations, zero `f64`,
/// zero extra `libm` calls).
///
/// Vertex order matches standard AR cube wireframe drawers (e.g. Styx's
/// `draw_3d_wireframe_cube_rgb565`):
/// - `0..4`: base square on the marker plane `z = 0` in marker corner order
///   `[(-h, -h, 0), (+h, -h, 0), (+h, +h, 0), (-h, +h, 0)]` (TL, TR, BR, BL).
/// - `4..8`: extruded face at `z = -side` (popping out of the marker toward
///   the camera, since `+z` points into the marker) in matching corner order
///   `[(-h, -h, -s), (+h, -h, -s), (+h, +h, -s), (-h, +h, -s)]`, so pillar edge
///   `i` connects vertex `i` to vertex `i + 4`.
///
/// Returns `None` if `side` is not finite/positive, `calibration` is
/// uncalibrated, or any cube vertex lies behind the camera.
#[inline]
pub fn project_se3_cube_f32(
    pose: &Se3TransformF32,
    calibration: &CameraCalibrationF32,
    side: f32,
) -> Option<[(f32, f32); 8]> {
    let prep = PreparedCameraF32::new(calibration)?;
    project_se3_cube_prepared_f32(pose, &prep, side)
}

/// [`project_se3_cube_f32`] using a pre-validated [`PreparedCameraF32`].
#[inline]
pub fn project_se3_cube_prepared_f32(
    pose: &Se3TransformF32,
    calibration: &PreparedCameraF32,
    side: f32,
) -> Option<[(f32, f32); 8]> {
    if !(side.is_finite() && side > 0.0) {
        return None;
    }
    let half = side * 0.5;
    let r = pose.rotation;
    let t = pose.translation;
    let hx = [r[0][0] * half, r[1][0] * half, r[2][0] * half];
    let hy = [r[0][1] * half, r[1][1] * half, r[2][1] * half];
    let hz = [r[0][2] * side, r[1][2] * side, r[2][2] * side];

    let b0 = [
        t[0] - hx[0] - hy[0],
        t[1] - hx[1] - hy[1],
        t[2] - hx[2] - hy[2],
    ];
    let b1 = [
        t[0] + hx[0] - hy[0],
        t[1] + hx[1] - hy[1],
        t[2] + hx[2] - hy[2],
    ];
    let b2 = [
        t[0] + hx[0] + hy[0],
        t[1] + hx[1] + hy[1],
        t[2] + hx[2] + hy[2],
    ];
    let b3 = [
        t[0] - hx[0] + hy[0],
        t[1] - hx[1] + hy[1],
        t[2] - hx[2] + hy[2],
    ];

    let pts = [
        b0,
        b1,
        b2,
        b3,
        [b0[0] - hz[0], b0[1] - hz[1], b0[2] - hz[2]],
        [b1[0] - hz[0], b1[1] - hz[1], b1[2] - hz[2]],
        [b2[0] - hz[0], b2[1] - hz[1], b2[2] - hz[2]],
        [b3[0] - hz[0], b3[1] - hz[1], b3[2] - hz[2]],
    ];

    calibration.project_eight(pts)
}

/// The two closed-form IPPE poses of a square of edge `side` whose corners
/// (top-left, top-right, bottom-right, bottom-left) sit at undistorted
/// normalized image coordinates `normalized`.
pub fn ippe_square_f32(normalized: &[[f32; 2]; 4], side: f32) -> Option<[Se3TransformF32; 2]> {
    if !(side.is_finite() && side > 0.0) {
        return None;
    }
    let h = homography_unit_square_f32(normalized)?;
    // Precompute centered corner spread for planar translation so its
    // reciprocal batches with `1 / sqrt(gamma2)` inside `ippe_rotations_f32`
    // (1 shared `fdiv.s` instead of 2).
    let [x0, y0] = normalized[0];
    let [x1, y1] = normalized[1];
    let [x2, y2] = normalized[2];
    let [x3, y3] = normalized[3];
    let mx = 0.25 * (x0 + x1 + x2 + x3);
    let my = 0.25 * (y0 + y1 + y2 + y3);
    let centered = [
        [x0 - mx, y0 - my],
        [x1 - mx, y1 - my],
        [x2 - mx, y2 - my],
        [x3 - mx, y3 - my],
    ];
    let trans_denom = centered[0][0] * centered[0][0]
        + centered[0][1] * centered[0][1]
        + centered[1][0] * centered[1][0]
        + centered[1][1] * centered[1][1]
        + centered[2][0] * centered[2][0]
        + centered[2][1] * centered[2][1]
        + centered[3][0] * centered[3][0]
        + centered[3][1] * centered[3][1];
    if !trans_denom.is_finite() || trans_denom <= 1e-12 {
        return None;
    }
    // Jacobian of the unit-square homography at the origin (h[2][2] == 1).
    let j00 = h[0][0] - h[2][0] * h[0][2];
    let j01 = h[0][1] - h[2][1] * h[0][2];
    let j10 = h[1][0] - h[2][0] * h[1][2];
    let j11 = h[1][1] - h[2][1] * h[1][2];
    let (ra, rb, inv_trans_denom) =
        ippe_rotations_f32([[j00, j01], [j10, j11]], h[0][2], h[1][2], trans_denom)?;
    let half = side * 0.5;
    let (ta, tb) = planar_translation_pair_f32(
        normalized,
        mx,
        my,
        &centered,
        inv_trans_denom,
        &ra,
        &rb,
        half,
    )?;
    Some([
        Se3TransformF32 {
            rotation: ra,
            translation: ta,
        },
        Se3TransformF32 {
            rotation: rb,
            translation: tb,
        },
    ])
}

/// Single-precision closed-form IPPE pose of a square of edge `side` from its
/// four distorted pixel corners (top-left, top-right, bottom-right,
/// bottom-left). Zero heap allocations and zero `f64` operations.
pub fn solve_square_pnp_f32(
    corners: &[[f32; 2]; 4],
    side: f32,
    calibration: &CameraCalibrationF32,
) -> Option<SquarePoseSolutionF32> {
    let prep = PreparedCameraF32::new(calibration)?;
    solve_square_pnp_prepared_f32(corners, side, &prep)
}

/// [`solve_square_pnp_f32`] using a pre-validated [`PreparedCameraF32`],
/// avoiding redundant calibration validation and `1/fx`, `1/fy` divisions
/// across multi-tag batches.
pub fn solve_square_pnp_prepared_f32(
    corners: &[[f32; 2]; 4],
    side: f32,
    calibration: &PreparedCameraF32,
) -> Option<SquarePoseSolutionF32> {
    if !(side.is_finite() && side > 0.0) {
        return None;
    }
    let normalized = [
        calibration.unproject_pixel(corners[0])?,
        calibration.unproject_pixel(corners[1])?,
        calibration.unproject_pixel(corners[2])?,
        calibration.unproject_pixel(corners[3])?,
    ];
    let [cand_a, cand_b] = ippe_square_f32(&normalized, side)?;
    let half = side * 0.5;
    let score_a =
        reprojection_rms_prepared_f32(half, corners, calibration, &cand_a).map(|rms_px| {
            PoseCandidateF32 {
                camera_from_object: cand_a,
                rms_px,
            }
        });
    let score_b =
        reprojection_rms_prepared_f32(half, corners, calibration, &cand_b).map(|rms_px| {
            PoseCandidateF32 {
                camera_from_object: cand_b,
                rms_px,
            }
        });
    let (best, alternative) = match (score_a, score_b) {
        (Some(a), Some(b)) if b.rms_px < a.rms_px => (b, Some(a)),
        (Some(a), b) => (a, b),
        (None, Some(b)) => (b, None),
        (None, None) => return None,
    };
    // As the f64 solve's closed-form pair (`super::SquarePoseSolution`): no
    // alternative when the branches are one pose, and the ambiguity the
    // floored error ratio scaled by how far apart they are.
    let apart = (3.0 - rotation_relative_trace_f32(&cand_a.rotation, &cand_b.rotation)).max(0.0);
    let alternative = alternative.filter(|_| apart >= ONE_BRANCH_CHORD2_F32);
    let ambiguity = alternative.map_or(0.0, |alt| {
        let floor2 = AMBIGUITY_ERROR_FLOOR_PX_F32 * AMBIGUITY_ERROR_FLOOR_PX_F32;
        let ratio = ((best.rms_px * best.rms_px + floor2) / (alt.rms_px * alt.rms_px + floor2))
            .sqrt()
            .min(1.0);
        ratio * apart / (apart + SAME_POSE_CHORD2_F32)
    });
    Some(SquarePoseSolutionF32 {
        best,
        alternative,
        ambiguity,
    })
}

/// Closed-form homography mapping `(-1,-1), (1,-1), (1,1), (-1,1)` to
/// `image[0..4]` with `H[2][2] == 1.0`, solved via a 2x2 linear system.
#[inline]
pub(super) fn homography_unit_square_f32(image: &[[f32; 2]; 4]) -> Option<[[f32; 3]; 3]> {
    let [x0, y0] = image[0];
    let [x1, y1] = image[1];
    let [x2, y2] = image[2];
    let [x3, y3] = image[3];

    let dx20 = x2 - x0;
    let dx13 = x1 - x3;
    let dy20 = y2 - y0;
    let dy13 = y1 - y3;

    let a00 = dx20 - dx13;
    let a01 = dx20 + dx13;
    let b0 = x1 + x3 - x0 - x2;
    let a10 = dy20 - dy13;
    let a11 = dy20 + dy13;
    let b1 = y1 + y3 - y0 - y2;

    let det = a00 * a11 - a01 * a10;
    if !det.is_finite() || det.abs() <= 1e-12 {
        return None;
    }
    let inv_det = 1.0 / det;
    let h20 = (b0 * a11 - a01 * b1) * inv_det;
    let h21 = (a00 * b1 - b0 * a10) * inv_det;

    let s0 = 1.0 - h20 - h21;
    let s1 = 1.0 + h20 - h21;
    let s2 = 1.0 + h20 + h21;
    let s3 = 1.0 - h20 + h21;
    if !(s0 > 1e-6 && s1 > 1e-6 && s2 > 1e-6 && s3 > 1e-6) {
        return None;
    }

    let (sx0, sx1, sx2, sx3) = (s0 * x0, s1 * x1, s2 * x2, s3 * x3);
    let (sy0, sy1, sy2, sy3) = (s0 * y0, s1 * y1, s2 * y2, s3 * y3);

    let sx02 = sx0 + sx2;
    let sx13 = sx1 + sx3;
    let sx2_0 = sx2 - sx0;
    let sx1_3 = sx1 - sx3;
    let h02 = 0.25 * (sx02 + sx13);
    let h00 = 0.25 * (sx2_0 + sx1_3);
    let h01 = 0.25 * (sx2_0 - sx1_3);

    let sy02 = sy0 + sy2;
    let sy13 = sy1 + sy3;
    let sy2_0 = sy2 - sy0;
    let sy1_3 = sy1 - sy3;
    let h12 = 0.25 * (sy02 + sy13);
    let h10 = 0.25 * (sy2_0 + sy1_3);
    let h11 = 0.25 * (sy2_0 - sy1_3);

    if !(h00 + h01 + h02 + h10 + h11 + h12).is_finite() {
        return None;
    }
    Some([[h00, h01, h02], [h10, h11, h12], [h20, h21, 1.0]])
}

/// IPPE's two rotations from the homography's Jacobian `j` at the plane's
/// origin and the origin's normalized image `(p, q)`.
///
/// Exploits two exact identities for the ray rotation `rv` mapping `[0, 0, 1]`
/// to `[p, q, 1] / norm`:
/// - `rv[2][2] == az == 1 / norm`
/// - `B = rv[0..2, 0..2] - [p; q] * rv[2, 0..2]` has exact inverse
///   `B^{-1} == rv[0..2, 0..2]` (zero determinant or division needed).
///
/// Both output rotations are built in a single shared pass over `rv`.
#[inline]
fn ippe_rotations_f32(
    j: [[f32; 2]; 2],
    p: f32,
    q: f32,
    trans_denom: f32,
) -> Option<(Mat3F32, Mat3F32, f32)> {
    // Combine `inv_norm = 1 / norm` and `d = 1 / (1 + inv_norm)` into a single
    // reciprocal `inv_nnp1 = 1 / (norm * (norm + 1))` using the exact identity
    // `ax^2 * d = p^2 / (norm * (norm + 1))` and `inv_norm = inv_nnp1 * (norm + 1)`.
    let norm = sqrt_nonneg_f32(p * p + q * q + 1.0);
    let norm_p1 = norm + 1.0;
    let inv_nnp1 = 1.0 / (norm * norm_p1);
    let inv_norm = inv_nnp1 * norm_p1;
    let (ax, ay, az) = (p * inv_norm, q * inv_norm, inv_norm);
    let rv00 = 1.0 - p * p * inv_nnp1;
    let rv01 = -p * q * inv_nnp1;
    let rv11 = 1.0 - q * q * inv_nnp1;

    // Exact identity: B^{-1} == [[rv00, rv01], [rv01, rv11]].
    let a00 = rv00 * j[0][0] + rv01 * j[1][0];
    let a01 = rv00 * j[0][1] + rv01 * j[1][1];
    let a10 = rv01 * j[0][0] + rv11 * j[1][0];
    let a11 = rv01 * j[0][1] + rv11 * j[1][1];

    let ata00 = a00 * a00 + a01 * a01;
    let ata01 = a00 * a10 + a01 * a11;
    let ata11 = a10 * a10 + a11 * a11;
    let diff = ata00 - ata11;
    let gamma2 = 0.5 * (ata00 + ata11 + sqrt_nonneg_f32(diff * diff + 4.0 * ata01 * ata01));
    if !gamma2.is_finite() || gamma2 <= 1e-12 {
        return None;
    }
    // Batch `1 / sqrt(gamma2)` and `1 / trans_denom` via 2-way Montgomery
    // reciprocal (1 `fdiv.s` instead of 2 on hardware-FPU targets).
    let g = sqrt_nonneg_f32(gamma2);
    let gd = g * trans_denom;
    let (inv_g, inv_trans_denom) = if gd > 1e-20 && gd < 1e20 {
        let inv_gd = 1.0 / gd;
        (inv_gd * trans_denom, inv_gd * g)
    } else {
        (1.0 / g, 1.0 / trans_denom)
    };
    let (r00, r01, r10, r11) = (a00 * inv_g, a01 * inv_g, a10 * inv_g, a11 * inv_g);
    let b0 = sqrt_nonneg_f32(1.0 - r00 * r00 - r10 * r10);
    let mut b1 = sqrt_nonneg_f32(1.0 - r01 * r01 - r11 * r11);
    if -r00 * r01 - r10 * r11 < 0.0 {
        b1 = -b1;
    }

    // Shared dual-branch `rv * local(+1)` and `rv * local(-1)`:
    // For sign s in {+1, -1}:
    //   c0 = [r00, r10, s*b0], c1 = [r01, r11, s*b1],
    //   c2 = [s*c2x, s*c2y, c2z].
    let c2x = r10 * b1 - b0 * r11;
    let c2y = b0 * r01 - r00 * b1;
    let c2z = r00 * r11 - r10 * r01;

    let rv = [[rv00, rv01, ax], [rv01, rv11, ay], [-ax, -ay, az]];
    let mut ra = [[0.0f32; 3]; 3];
    let mut rb = [[0.0f32; 3]; 3];
    for i in 0..3 {
        let [v0, v1, v2] = rv[i];
        let base0 = v0 * r00 + v1 * r10;
        let del0 = v2 * b0;
        ra[i][0] = base0 + del0;
        rb[i][0] = base0 - del0;

        let base1 = v0 * r01 + v1 * r11;
        let del1 = v2 * b1;
        ra[i][1] = base1 + del1;
        rb[i][1] = base1 - del1;

        let base2 = v2 * c2z;
        let del2 = v0 * c2x + v1 * c2y;
        ra[i][2] = base2 + del2;
        rb[i][2] = base2 - del2;
    }
    Some((ra, rb, inv_trans_denom))
}

/// Closed-form centered Schur-complement least-squares translation on the
/// canonical square `[-1, 1]^2` for both IPPE rotation candidates, sharing one
/// precomputed reciprocal across both solves with zero catastrophic cancellation.
///
/// The normal equations `A^T A t = A^T b` have arrow structure
/// `[[4, 0, -sx], [0, 4, -sy], [-sx, -sy, c]]` whose Schur complement is the
/// strictly positive centered corner spread `sum_i ((x_i - mx)^2 + (y_i - my)^2)`.
#[allow(clippy::too_many_arguments)]
#[inline]
fn planar_translation_pair_f32(
    image: &[[f32; 2]; 4],
    mx: f32,
    my: f32,
    centered: &[[f32; 2]; 4],
    inv_denom: f32,
    ra: &Mat3F32,
    rb: &Mat3F32,
    half: f32,
) -> Option<([f32; 3], [f32; 3])> {
    let [x0, y0] = image[0];
    let [x1, y1] = image[1];
    let [x2, y2] = image[2];
    let [x3, y3] = image[3];

    let [dx0, dy0] = centered[0];
    let [dx1, dy1] = centered[1];
    let [dx2, dy2] = centered[2];
    let [dx3, dy3] = centered[3];

    let d0 = x0 * dx0 + y0 * dy0;
    let d1 = x1 * dx1 + y1 * dy1;
    let d2 = x2 * dx2 + y2 * dy2;
    let d3 = x3 * dx3 + y3 * dy3;

    // Image moments against unit-square corners (-1,-1), (+1,-1), (+1,+1), (-1,+1).
    let dx2_0 = dx2 - dx0;
    let dx1_3 = dx1 - dx3;
    let m_ox_x = dx2_0 + dx1_3;
    let m_oy_x = dx2_0 - dx1_3;

    let dy2_0 = dy2 - dy0;
    let dy1_3 = dy1 - dy3;
    let m_ox_y = dy2_0 + dy1_3;
    let m_oy_y = dy2_0 - dy1_3;

    let d2_0 = d2 - d0;
    let d1_3 = d1 - d3;
    let m_ox_d = d2_0 + d1_3;
    let m_oy_d = d2_0 - d1_3;

    let solve_one = |r: &Mat3F32| -> Option<[f32; 3]> {
        let b0 = r[2][0] * m_ox_x + r[2][1] * m_oy_x;
        let b1 = r[2][0] * m_ox_y + r[2][1] * m_oy_y;
        let num_z = r[0][0] * m_ox_x + r[0][1] * m_oy_x + r[1][0] * m_ox_y + r[1][1] * m_oy_y
            - r[2][0] * m_ox_d
            - r[2][1] * m_oy_d;
        let tz = num_z * inv_denom;
        let tx = 0.25 * b0 + mx * tz;
        let ty = 0.25 * b1 + my * tz;
        let scaled = [tx * half, ty * half, tz * half];
        (scaled[2] > 1e-6 && (scaled[0] + scaled[1] + scaled[2]).is_finite()).then_some(scaled)
    };

    Some((solve_one(ra)?, solve_one(rb)?))
}

/// `trace(a^T * b) == sum_{r,c} a[r][c] * b[r][c]`.
#[inline]
fn rotation_relative_trace_f32(a: &[[f32; 3]; 3], b: &[[f32; 3]; 3]) -> f32 {
    a[0][0] * b[0][0]
        + a[0][1] * b[0][1]
        + a[0][2] * b[0][2]
        + a[1][0] * b[1][0]
        + a[1][1] * b[1][1]
        + a[1][2] * b[1][2]
        + a[2][0] * b[2][0]
        + a[2][1] * b[2][1]
        + a[2][2] * b[2][2]
}

#[inline]
fn reprojection_rms_prepared_f32(
    half: f32,
    corners: &[[f32; 2]; 4],
    cal: &PreparedCameraF32,
    pose: &Se3TransformF32,
) -> Option<f32> {
    let r = pose.rotation;
    let t = pose.translation;
    let hx = [r[0][0] * half, r[1][0] * half, r[2][0] * half];
    let hy = [r[0][1] * half, r[1][1] * half, r[2][1] * half];
    let pts = [
        [
            t[0] - hx[0] - hy[0],
            t[1] - hx[1] - hy[1],
            t[2] - hx[2] - hy[2],
        ],
        [
            t[0] + hx[0] - hy[0],
            t[1] + hx[1] - hy[1],
            t[2] + hx[2] - hy[2],
        ],
        [
            t[0] + hx[0] + hy[0],
            t[1] + hx[1] + hy[1],
            t[2] + hx[2] + hy[2],
        ],
        [
            t[0] - hx[0] + hy[0],
            t[1] - hx[1] + hy[1],
            t[2] - hx[2] + hy[2],
        ],
    ];
    let proj = cal.project_four(pts)?;
    let du0 = proj[0].0 - corners[0][0];
    let dv0 = proj[0].1 - corners[0][1];
    let du1 = proj[1].0 - corners[1][0];
    let dv1 = proj[1].1 - corners[1][1];
    let du2 = proj[2].0 - corners[2][0];
    let dv2 = proj[2].1 - corners[2][1];
    let du3 = proj[3].0 - corners[3][0];
    let dv3 = proj[3].1 - corners[3][1];
    let sum_sq = du0 * du0
        + dv0 * dv0
        + du1 * du1
        + dv1 * dv1
        + du2 * du2
        + dv2 * dv2
        + du3 * du3
        + dv3 * dv3;
    Some(sqrt_nonneg_f32(sum_sq * 0.25))
}

#[inline]
fn distort_pinhole_f32<const RATIONAL: bool>(
    point: [f32; 2],
    cal: &CameraCalibrationF32,
) -> [f32; 2] {
    let (x, y) = (point[0], point[1]);
    let x2 = x * x;
    let y2 = y * y;
    let r2 = x2 + y2;
    let num = 1.0 + r2 * (cal.k1 + r2 * (cal.k2 + r2 * cal.k3));
    let radial = if RATIONAL {
        let den = 1.0 + r2 * (cal.k4 + r2 * (cal.k5 + r2 * cal.k6));
        if den.abs() <= 1e-6 { num } else { num / den }
    } else {
        num
    };
    let xy2 = 2.0 * x * y;
    [
        x * radial + cal.p1 * xy2 + cal.p2 * (r2 + 2.0 * x2),
        y * radial + cal.p1 * (r2 + 2.0 * y2) + cal.p2 * xy2,
    ]
}

#[inline]
fn pinhole_with_jacobian_f32<const RATIONAL: bool>(
    point: [f32; 2],
    cal: &CameraCalibrationF32,
) -> ([f32; 2], [[f32; 2]; 2]) {
    let (x, y) = (point[0], point[1]);
    let x2 = x * x;
    let y2 = y * y;
    let r2 = x2 + y2;
    let num = 1.0 + r2 * (cal.k1 + r2 * (cal.k2 + r2 * cal.k3));
    let d_num = cal.k1 + r2 * (2.0 * cal.k2 + r2 * 3.0 * cal.k3);
    let (radial, d_radial) = if RATIONAL {
        let den = 1.0 + r2 * (cal.k4 + r2 * (cal.k5 + r2 * cal.k6));
        let d_den = cal.k4 + r2 * (2.0 * cal.k5 + r2 * 3.0 * cal.k6);
        if den.abs() <= 1e-6 {
            (num, d_num)
        } else {
            let inv_den = 1.0 / den;
            let radial = num * inv_den;
            (radial, (d_num - radial * d_den) * inv_den)
        }
    } else {
        (num, d_num)
    };
    let xy2 = 2.0 * x * y;
    let distorted = [
        x * radial + cal.p1 * xy2 + cal.p2 * (r2 + 2.0 * x2),
        y * radial + cal.p1 * (r2 + 2.0 * y2) + cal.p2 * xy2,
    ];
    let cross = xy2 * d_radial + 2.0 * (cal.p1 * x + cal.p2 * y);
    let jac = [
        [
            radial + 2.0 * x2 * d_radial + 2.0 * cal.p1 * y + 6.0 * cal.p2 * x,
            cross,
        ],
        [
            cross,
            radial + 2.0 * y2 * d_radial + 6.0 * cal.p1 * y + 2.0 * cal.p2 * x,
        ],
    ];
    (distorted, jac)
}

#[inline(never)]
fn undistort_pinhole_f32<const RATIONAL: bool>(
    distorted: [f32; 2],
    cal: &CameraCalibrationF32,
) -> Option<[f32; 2]> {
    let mut point = distorted;
    let tol = 1e-6 * (1.0 + distorted[0].abs() + distorted[1].abs());
    for _ in 0..NEWTON_STEPS_F32 {
        let (mapped, j) = pinhole_with_jacobian_f32::<RATIONAL>(point, cal);
        let ex = mapped[0] - distorted[0];
        let ey = mapped[1] - distorted[1];
        if ex.abs() <= tol && ey.abs() <= tol {
            return Some(point);
        }
        let det = j[0][0] * j[1][1] - j[0][1] * j[1][0];
        if !det.is_finite() || det.abs() <= 1e-12 {
            return None;
        }
        let inv = 1.0 / det;
        point[0] -= (j[1][1] * ex - j[0][1] * ey) * inv;
        point[1] -= (j[0][0] * ey - j[1][0] * ex) * inv;
        if !(point[0] + point[1]).is_finite() {
            return None;
        }
    }
    let mapped = distort_pinhole_f32::<RATIONAL>(point, cal);
    let err = (mapped[0] - distorted[0]).abs() + (mapped[1] - distorted[1]).abs();
    (err <= 1e-4 * (1.0 + distorted[0].abs() + distorted[1].abs())).then_some(point)
}

#[inline]
fn fisheye_theta_d_f32(theta: f32, cal: &CameraCalibrationF32) -> (f32, f32) {
    let t2 = theta * theta;
    let val = theta * (1.0 + t2 * (cal.k1 + t2 * (cal.k2 + t2 * (cal.k3 + t2 * cal.k4))));
    let deriv =
        1.0 + t2 * (3.0 * cal.k1 + t2 * (5.0 * cal.k2 + t2 * (7.0 * cal.k3 + t2 * 9.0 * cal.k4)));
    (val, deriv)
}

/// Pure-`f32` `tan(theta)` for `theta` in `(0, pi/2)`, avoiding `libm::tanf`'s
/// internal `f64` promotion so `rv32imafc` pulls zero soft-double routines.
#[inline]
fn tan_first_quadrant_f32(theta: f32) -> f32 {
    let flip = theta > core::f32::consts::FRAC_PI_4;
    let u = if flip {
        core::f32::consts::FRAC_PI_2 - theta
    } else {
        theta
    };
    let u2 = u * u;
    let s = u
        * (1.0
            + u2 * (-1.666_666_7e-1
                + u2 * (8.333_334e-3 + u2 * (-1.984_127e-4 + u2 * 2.755_732e-6))));
    let c =
        1.0 + u2 * (-0.5 + u2 * (4.166_666_8e-2 + u2 * (-1.388_888_9e-3 + u2 * 2.480_158_8e-5)));
    if flip { c / s } else { s / c }
}

/// Pure-`f32` `atan(r)` for `r > 0`, accurate to ~1 ULP across `(0, +inf)`
/// without pulling `libm::atanf` or soft-double helpers.
#[inline]
fn atan_positive_f32(r: f32) -> f32 {
    const TAN_PI_8: f32 = 0.414_213_57;
    let (x, recip) = if r > 1.0 { (1.0 / r, true) } else { (r, false) };
    let (t, base) = if x > TAN_PI_8 {
        ((x - 1.0) / (x + 1.0), core::f32::consts::FRAC_PI_4)
    } else {
        (x, 0.0)
    };
    let t2 = t * t;
    let poly = t
        * (1.0
            + t2 * (-3.333_333_4e-1
                + t2 * (2.0e-1
                    + t2 * (-1.428_571_5e-1
                        + t2 * (1.111_111_1e-1 + t2 * (-9.090_909e-2 + t2 * 7.692_308e-2))))));
    let ang = base + poly;
    if recip {
        core::f32::consts::FRAC_PI_2 - ang
    } else {
        ang
    }
}

#[inline(never)]
fn distort_fisheye_f32(point: [f32; 2], cal: &CameraCalibrationF32) -> [f32; 2] {
    let r2 = point[0] * point[0] + point[1] * point[1];
    if !r2.is_finite() || r2 <= 1e-12 {
        return point;
    }
    let inv_r = rsqrt_positive_f32(r2);
    let r = r2 * inv_r;
    let theta = atan_positive_f32(r);
    let (theta_d, _) = fisheye_theta_d_f32(theta, cal);
    let scale = theta_d * inv_r;
    [point[0] * scale, point[1] * scale]
}

#[inline(never)]
fn fisheye_with_jacobian_f32(
    point: [f32; 2],
    cal: &CameraCalibrationF32,
) -> ([f32; 2], [[f32; 2]; 2]) {
    let (x, y) = (point[0], point[1]);
    let r2 = x * x + y * y;
    if !r2.is_finite() || r2 <= 1e-10 {
        return (point, [[1.0, 0.0], [0.0, 1.0]]);
    }
    let inv_r = rsqrt_positive_f32(r2);
    let r = r2 * inv_r;
    let theta = atan_positive_f32(r);
    let (theta_d, d_theta_d) = fisheye_theta_d_f32(theta, cal);
    let scale = theta_d * inv_r;
    let inv_r2 = inv_r * inv_r;
    let k = (d_theta_d / (1.0 + r2) - scale) * inv_r2;
    let cross = x * y * k;
    (
        [x * scale, y * scale],
        [[scale + x * x * k, cross], [cross, scale + y * y * k]],
    )
}

#[inline(never)]
fn undistort_fisheye_f32(distorted: [f32; 2], cal: &CameraCalibrationF32) -> Option<[f32; 2]> {
    let r2 = distorted[0] * distorted[0] + distorted[1] * distorted[1];
    if !r2.is_finite() || r2 <= 1e-12 {
        return Some(distorted);
    }
    let inv_theta_d = rsqrt_positive_f32(r2);
    let theta_d = r2 * inv_theta_d;
    let mut theta = theta_d.min(FISHEYE_MAX_THETA_F32);
    let mut converged = false;
    for _ in 0..NEWTON_STEPS_F32 {
        let (val, deriv) = fisheye_theta_d_f32(theta, cal);
        if !deriv.is_finite() || deriv <= 1e-6 {
            return None;
        }
        let step = (val - theta_d) / deriv;
        theta -= step;
        if !theta.is_finite() {
            return None;
        }
        if step.abs() <= 1e-6 * theta.abs().max(1.0) {
            converged = true;
            break;
        }
    }
    let (val, deriv) = fisheye_theta_d_f32(theta, cal);
    if !(0.0..FISHEYE_MAX_THETA_F32).contains(&theta) || !deriv.is_finite() || deriv <= 0.0 {
        return None;
    }
    if !converged && (val - theta_d).abs() > 1e-4 * theta_d.max(1.0) {
        return None;
    }
    let scale = tan_first_quadrant_f32(theta) * inv_theta_d;
    Some([distorted[0] * scale, distorted[1] * scale])
}
