//! Single-precision (`f32`), zero-allocation, `#![no_std]` planar-square IPPE
//! pose solver for hardware-FPU 32-bit MCUs (`riscv32imafc`, `xtensa-esp32s3`,
//! `thumbv7em-eabihf`).
//!
//! Uses a closed-form 4-point canonical-square (`[-1, 1]^2`) homography via a
//! 2x2 linear solve (avoiding 8x8 Gauss-Jordan elimination and scale-induced
//! `f32` conditioning loss), Collins & Bartoli IPPE rotation extraction,
//! least-squares planar translation, and trig-free trace comparison for flip
//! ambiguity. Contains zero `f64` operations so bare-metal linkers do not pull
//! soft-double routines when callers use [`CameraCalibrationF32`].

use crate::{CalibrationStatus, CameraCalibration, LensModel};
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// Floor added to both errors of the ambiguity ratio, in pixels.
const AMBIGUITY_ERROR_FLOOR_PX_F32: f32 = 1e-6;

/// `1 + 2 * cos(3 deg)`: if `trace(R_a^T R_b) > SAME_POSE_TRACE_THRESHOLD`,
/// the two rotations differ by less than 3 degrees (no `acosf` required).
const SAME_POSE_TRACE_THRESHOLD: f32 = 2.997_259;

/// Row-major 3x3 single-precision matrix.
type Mat3F32 = [[f32; 3]; 3];

/// Largest angle off the optical axis an unprojected fisheye ray may have.
const FISHEYE_MAX_THETA_F32: f32 = core::f32::consts::FRAC_PI_2 - 1e-4;

/// Maximum Newton iterations for single-precision lens undistortion.
const NEWTON_STEPS_F32: usize = 12;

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
        let coeffs = [
            self.k1, self.k2, self.k3, self.k4, self.k5, self.k6, self.p1, self.p2,
        ];
        if self.fx.is_finite()
            && self.fx > 0.0
            && self.fy.is_finite()
            && self.fy > 0.0
            && self.cx.is_finite()
            && self.cy.is_finite()
            && self.skew.is_finite()
            && coeffs.iter().all(|c| c.is_finite())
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

/// Single-precision rigid transform `camera = R * object + t`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Se3TransformF32 {
    /// Row-major 3x3 rotation matrix `R`.
    pub rotation: [[f32; 3]; 3],
    /// Translation vector `[tx, ty, tz]` in the units of the tag edge `side`.
    pub translation: [f32; 3],
}

impl Se3TransformF32 {
    /// Builds a rigid transform from a unit quaternion `[x, y, z, w]` (matching
    /// `eidos_aruco::TagPose::rotation`) and translation `[tx, ty, tz]` in pure
    /// `f32`, normalizing the quaternion first. Returns `None` if any component
    /// is non-finite or the quaternion has near-zero norm.
    pub fn from_quaternion_xyzw(rotation_xyzw: [f32; 4], translation: [f32; 3]) -> Option<Self> {
        if !rotation_xyzw.iter().all(|v| v.is_finite())
            || !translation.iter().all(|v| v.is_finite())
        {
            return None;
        }
        let [qx, qy, qz, qw] = rotation_xyzw;
        let norm_sq = qx * qx + qy * qy + qz * qz + qw * qw;
        if norm_sq <= 1e-12 {
            return None;
        }
        let inv = 1.0 / norm_sq.sqrt();
        let (x, y, z, w) = (qx * inv, qy * inv, qz * inv, qw * inv);
        let (xx, yy, zz) = (x * x, y * y, z * z);
        let (xy, xz, yz) = (x * y, x * z, y * z);
        let (wx, wy, wz) = (w * x, w * y, w * z);
        Some(Self {
            rotation: [
                [1.0 - 2.0 * (yy + zz), 2.0 * (xy - wz), 2.0 * (xz + wy)],
                [2.0 * (xy + wz), 1.0 - 2.0 * (xx + zz), 2.0 * (yz - wx)],
                [2.0 * (xz - wy), 2.0 * (yz + wx), 1.0 - 2.0 * (xx + yy)],
            ],
            translation,
        })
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

    /// Unit quaternion `[x, y, z, w]` matching `eidos_aruco::TagPose::rotation`.
    pub fn to_quaternion_xyzw(&self) -> [f32; 4] {
        let m = self.rotation;
        let trace = m[0][0] + m[1][1] + m[2][2];
        let (x, y, z, w) = if trace > 0.0 {
            let s = (trace + 1.0).sqrt() * 2.0;
            (
                (m[2][1] - m[1][2]) / s,
                (m[0][2] - m[2][0]) / s,
                (m[1][0] - m[0][1]) / s,
                0.25 * s,
            )
        } else if m[0][0] > m[1][1] && m[0][0] > m[2][2] {
            let s = (1.0 + m[0][0] - m[1][1] - m[2][2]).max(0.0).sqrt() * 2.0;
            (
                0.25 * s,
                (m[0][1] + m[1][0]) / s,
                (m[0][2] + m[2][0]) / s,
                (m[2][1] - m[1][2]) / s,
            )
        } else if m[1][1] > m[2][2] {
            let s = (1.0 + m[1][1] - m[0][0] - m[2][2]).max(0.0).sqrt() * 2.0;
            (
                (m[0][1] + m[1][0]) / s,
                0.25 * s,
                (m[1][2] + m[2][1]) / s,
                (m[0][2] - m[2][0]) / s,
            )
        } else {
            let s = (1.0 + m[2][2] - m[0][0] - m[1][1]).max(0.0).sqrt() * 2.0;
            (
                (m[0][2] + m[2][0]) / s,
                (m[1][2] + m[2][1]) / s,
                0.25 * s,
                (m[1][0] - m[0][1]) / s,
            )
        };
        let norm = (x * x + y * y + z * z + w * w).sqrt();
        if norm > 0.0 && norm.is_finite() {
            let inv = 1.0 / norm;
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

/// Both IPPE square poses solved in single precision, ordered by distorted-image
/// reprojection error, with their flip-ambiguity ratio in `[0, 1]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SquarePoseSolutionF32 {
    pub best: PoseCandidateF32,
    pub alternative: Option<PoseCandidateF32>,
    pub ambiguity: f32,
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
    if !x.is_finite() || !y.is_finite() {
        return None;
    }
    match cal.lens_model {
        LensModel::Pinhole => {
            if !cal.has_pinhole_distortion() {
                Some([x, y])
            } else {
                undistort_pinhole_f32([x, y], cal)
            }
        }
        LensModel::Fisheye => undistort_fisheye_f32([x, y], cal),
    }
}

/// Projects a camera-frame 3D point `[x, y, z]` (`z > 0`) to distorted pixels
/// `[u, v]` in pure single precision.
#[inline]
pub fn project_camera_point_f32(point: [f32; 3], cal: &CameraCalibrationF32) -> Option<[f32; 2]> {
    if !point[2].is_finite() || point[2] <= 1e-6 || !point[0].is_finite() || !point[1].is_finite() {
        return None;
    }
    let inv_z = 1.0 / point[2];
    let norm = [point[0] * inv_z, point[1] * inv_z];
    let dist = match cal.lens_model {
        LensModel::Pinhole => {
            if !cal.has_pinhole_distortion() {
                norm
            } else {
                distort_pinhole_f32(norm, cal)
            }
        }
        LensModel::Fisheye => distort_fisheye_f32(norm, cal),
    };
    let u = cal.fx * dist[0] + cal.skew * dist[1] + cal.cx;
    let v = cal.fy * dist[1] + cal.cy;
    (u.is_finite() && v.is_finite()).then_some([u, v])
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
    if !(axis_len.is_finite() && axis_len > 0.0)
        || calibration.status() == CalibrationStatus::Uncalibrated
    {
        return None;
    }
    let t = pose.translation;
    let r = pose.rotation;
    let o = project_camera_point_f32(t, calibration)?;
    let x = project_camera_point_f32(
        [
            t[0] + r[0][0] * axis_len,
            t[1] + r[1][0] * axis_len,
            t[2] + r[2][0] * axis_len,
        ],
        calibration,
    )?;
    let y = project_camera_point_f32(
        [
            t[0] + r[0][1] * axis_len,
            t[1] + r[1][1] * axis_len,
            t[2] + r[2][1] * axis_len,
        ],
        calibration,
    )?;
    let z = project_camera_point_f32(
        [
            t[0] + r[0][2] * axis_len,
            t[1] + r[1][2] * axis_len,
            t[2] + r[2][2] * axis_len,
        ],
        calibration,
    )?;
    Some([(o[0], o[1]), (x[0], x[1]), (y[0], y[1]), (z[0], z[1])])
}

/// The two closed-form IPPE poses of a square of edge `side` whose corners
/// (top-left, top-right, bottom-right, bottom-left) sit at undistorted
/// normalized image coordinates `normalized`.
pub fn ippe_square_f32(normalized: &[[f32; 2]; 4], side: f32) -> Option<[Se3TransformF32; 2]> {
    if !(side.is_finite() && side > 0.0) {
        return None;
    }
    let h = homography_unit_square_f32(normalized)?;
    // Jacobian of the unit-square homography at the origin (h[2][2] == 1).
    let j00 = h[0][0] - h[2][0] * h[0][2];
    let j01 = h[0][1] - h[2][1] * h[0][2];
    let j10 = h[1][0] - h[2][0] * h[1][2];
    let j11 = h[1][1] - h[2][1] * h[1][2];
    let (ra, rb) = ippe_rotations_f32([[j00, j01], [j10, j11]], h[0][2], h[1][2])?;
    let half = side * 0.5;
    let ta = planar_translation_unit_f32(normalized, &ra, half)?;
    let tb = planar_translation_unit_f32(normalized, &rb, half)?;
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
    if !(side.is_finite() && side > 0.0) || calibration.status() == CalibrationStatus::Uncalibrated
    {
        return None;
    }
    let mut normalized = [[0.0f32; 2]; 4];
    for (out, &corner) in normalized.iter_mut().zip(corners) {
        *out = unproject_pixel_f32(corner, calibration)?;
    }
    let candidates = ippe_square_f32(&normalized, side)?;
    let half = side * 0.5;
    let object = [
        [-half, -half, 0.0f32],
        [half, -half, 0.0],
        [half, half, 0.0],
        [-half, half, 0.0],
    ];
    let mut scored: [Option<PoseCandidateF32>; 2] = [None; 2];
    for (out, candidate) in scored.iter_mut().zip(candidates) {
        if let Some(rms_px) = reprojection_rms_f32(&object, corners, calibration, &candidate) {
            *out = Some(PoseCandidateF32 {
                camera_from_object: candidate,
                rms_px,
            });
        }
    }
    let (best, alternative) = match scored {
        [Some(a), Some(b)] if b.rms_px < a.rms_px => (b, Some(a)),
        [Some(a), b] => (a, b),
        [None, Some(b)] => (b, None),
        [None, None] => return None,
    };
    let ambiguity = alternative.map_or(0.0, |alt| {
        let trace = rotation_relative_trace_f32(
            &best.camera_from_object.rotation,
            &alt.camera_from_object.rotation,
        );
        if trace > SAME_POSE_TRACE_THRESHOLD {
            0.0
        } else {
            ((best.rms_px + AMBIGUITY_ERROR_FLOOR_PX_F32)
                / (alt.rms_px + AMBIGUITY_ERROR_FLOOR_PX_F32))
                .min(1.0)
        }
    });
    Some(SquarePoseSolutionF32 {
        best,
        alternative,
        ambiguity,
    })
}

/// Closed-form homography mapping `(-1,-1), (1,-1), (1,1), (-1,1)` to
/// `image[0..4]` with `H[2][2] == 1.0`, solved via a 2x2 linear system.
fn homography_unit_square_f32(image: &[[f32; 2]; 4]) -> Option<[[f32; 3]; 3]> {
    let [x0, y0] = image[0];
    let [x1, y1] = image[1];
    let [x2, y2] = image[2];
    let [x3, y3] = image[3];

    let a00 = x2 - x0 - x1 + x3;
    let a01 = x2 - x0 + x1 - x3;
    let b0 = x1 + x3 - x0 - x2;
    let a10 = y2 - y0 - y1 + y3;
    let a11 = y2 - y0 + y1 - y3;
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

    let h02 = 0.25 * (sx0 + sx1 + sx2 + sx3);
    let h00 = 0.25 * (-sx0 + sx1 + sx2 - sx3);
    let h01 = 0.25 * (-sx0 - sx1 + sx2 + sx3);
    let h12 = 0.25 * (sy0 + sy1 + sy2 + sy3);
    let h10 = 0.25 * (-sy0 + sy1 + sy2 - sy3);
    let h11 = 0.25 * (-sy0 - sy1 + sy2 + sy3);

    let m = [[h00, h01, h02], [h10, h11, h12], [h20, h21, 1.0]];
    m.iter().flatten().all(|v| v.is_finite()).then_some(m)
}

/// IPPE's two rotations from the homography's Jacobian `j` at the plane's
/// origin and the origin's normalized image `(p, q)`.
fn ippe_rotations_f32(j: [[f32; 2]; 2], p: f32, q: f32) -> Option<(Mat3F32, Mat3F32)> {
    let norm = (p * p + q * q + 1.0).sqrt();
    let (ax, ay, az) = (p / norm, q / norm, 1.0 / norm);
    let d = 1.0 / (1.0 + az);
    // `rv` is transpose of `to_z`.
    let rv = [
        [1.0 - ax * ax * d, -ax * ay * d, ax],
        [-ax * ay * d, 1.0 - ay * ay * d, ay],
        [-ax, -ay, 1.0 - (ax * ax + ay * ay) * d],
    ];
    let b00 = rv[0][0] - p * rv[2][0];
    let b01 = rv[0][1] - p * rv[2][1];
    let b10 = rv[1][0] - q * rv[2][0];
    let b11 = rv[1][1] - q * rv[2][1];
    let det = b00 * b11 - b01 * b10;
    if !det.is_finite() || det.abs() <= 1e-12 {
        return None;
    }
    let inv = 1.0 / det;
    let (bi00, bi01, bi10, bi11) = (b11 * inv, -b01 * inv, -b10 * inv, b00 * inv);
    let a00 = bi00 * j[0][0] + bi01 * j[1][0];
    let a01 = bi00 * j[0][1] + bi01 * j[1][1];
    let a10 = bi10 * j[0][0] + bi11 * j[1][0];
    let a11 = bi10 * j[0][1] + bi11 * j[1][1];

    let ata00 = a00 * a00 + a01 * a01;
    let ata01 = a00 * a10 + a01 * a11;
    let ata11 = a10 * a10 + a11 * a11;
    let diff = ata00 - ata11;
    let gamma2 = 0.5 * (ata00 + ata11 + (diff * diff + 4.0 * ata01 * ata01).sqrt());
    let gamma = gamma2.sqrt();
    if !gamma.is_finite() || gamma <= 1e-6 {
        return None;
    }
    let inv_g = 1.0 / gamma;
    let (r00, r01, r10, r11) = (a00 * inv_g, a01 * inv_g, a10 * inv_g, a11 * inv_g);
    let b0 = (1.0 - r00 * r00 - r10 * r10).max(0.0).sqrt();
    let mut b1 = (1.0 - r01 * r01 - r11 * r11).max(0.0).sqrt();
    if -r00 * r01 - r10 * r11 < 0.0 {
        b1 = -b1;
    }
    let make_rot = |sign: f32| {
        let c0 = [r00, r10, sign * b0];
        let c1 = [r01, r11, sign * b1];
        let c2 = [
            c0[1] * c1[2] - c0[2] * c1[1],
            c0[2] * c1[0] - c0[0] * c1[2],
            c0[0] * c1[1] - c0[1] * c1[0],
        ];
        let local = [
            [c0[0], c1[0], c2[0]],
            [c0[1], c1[1], c2[1]],
            [c0[2], c1[2], c2[2]],
        ];
        mat3_mul_f32(rv, local)
    };
    Some((make_rot(1.0), make_rot(-1.0)))
}

/// Least-squares translation on the canonical square `[-1, 1]^2`, then scaled
/// by `half = side * 0.5`.
fn planar_translation_unit_f32(
    image: &[[f32; 2]; 4],
    rotation: &[[f32; 3]; 3],
    half: f32,
) -> Option<[f32; 3]> {
    const UNIT_CORNERS: [[f32; 2]; 4] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
    let mut ata = [[0.0f32; 3]; 3];
    let mut atb = [0.0f32; 3];
    for (&[ox, oy], &[ix, iy]) in UNIT_CORNERS.iter().zip(image) {
        let rx0 = rotation[0][0] * ox + rotation[0][1] * oy;
        let rx1 = rotation[1][0] * ox + rotation[1][1] * oy;
        let rx2 = rotation[2][0] * ox + rotation[2][1] * oy;
        // Row 0: [1, 0, -ix] * t = ix * rx2 - rx0
        // Row 1: [0, 1, -iy] * t = iy * rx2 - rx1
        let rhs0 = ix * rx2 - rx0;
        let rhs1 = iy * rx2 - rx1;
        ata[0][0] += 1.0;
        ata[0][2] -= ix;
        ata[1][1] += 1.0;
        ata[1][2] -= iy;
        ata[2][2] += ix * ix + iy * iy;
        atb[0] += rhs0;
        atb[1] += rhs1;
        atb[2] -= ix * rhs0 + iy * rhs1;
    }
    ata[2][0] = ata[0][2];
    ata[2][1] = ata[1][2];
    let t = solve_3x3_f32(ata, atb)?;
    let scaled = [t[0] * half, t[1] * half, t[2] * half];
    (scaled[2] > 1e-6 && scaled.iter().all(|v| v.is_finite())).then_some(scaled)
}

fn solve_3x3_f32(mut a: [[f32; 3]; 3], mut b: [f32; 3]) -> Option<[f32; 3]> {
    for col in 0..3 {
        let mut pivot = col;
        let mut best = a[col][col].abs();
        for (row, r) in a.iter().enumerate().skip(col + 1) {
            let v = r[col].abs();
            if v > best {
                best = v;
                pivot = row;
            }
        }
        if !best.is_finite() || best <= 1e-12 {
            return None;
        }
        if pivot != col {
            a.swap(col, pivot);
            b.swap(col, pivot);
        }
        let inv = 1.0 / a[col][col];
        for row in (col + 1)..3 {
            let factor = a[row][col] * inv;
            for k in col..3 {
                a[row][k] -= factor * a[col][k];
            }
            b[row] -= factor * b[col];
        }
    }
    let mut x = [0.0f32; 3];
    for row in (0..3).rev() {
        let mut sum = b[row];
        for k in (row + 1)..3 {
            sum -= a[row][k] * x[k];
        }
        x[row] = sum / a[row][row];
    }
    x.iter().all(|v| v.is_finite()).then_some(x)
}

#[inline]
fn mat3_mul_f32(a: [[f32; 3]; 3], b: [[f32; 3]; 3]) -> [[f32; 3]; 3] {
    let mut out = [[0.0f32; 3]; 3];
    for r in 0..3 {
        for c in 0..3 {
            out[r][c] = a[r][0] * b[0][c] + a[r][1] * b[1][c] + a[r][2] * b[2][c];
        }
    }
    out
}

/// `trace(a^T * b) == sum_{r,c} a[r][c] * b[r][c]`.
#[inline]
fn rotation_relative_trace_f32(a: &[[f32; 3]; 3], b: &[[f32; 3]; 3]) -> f32 {
    let mut trace = 0.0f32;
    for r in 0..3 {
        for c in 0..3 {
            trace += a[r][c] * b[r][c];
        }
    }
    trace
}

fn reprojection_rms_f32(
    object: &[[f32; 3]; 4],
    corners: &[[f32; 2]; 4],
    cal: &CameraCalibrationF32,
    pose: &Se3TransformF32,
) -> Option<f32> {
    let mut sum_sq = 0.0f32;
    let r = pose.rotation;
    let t = pose.translation;
    for (&o, &px) in object.iter().zip(corners) {
        let cam = [
            r[0][0] * o[0] + r[0][1] * o[1] + r[0][2] * o[2] + t[0],
            r[1][0] * o[0] + r[1][1] * o[1] + r[1][2] * o[2] + t[1],
            r[2][0] * o[0] + r[2][1] * o[1] + r[2][2] * o[2] + t[2],
        ];
        let proj = project_camera_point_f32(cam, cal)?;
        let du = proj[0] - px[0];
        let dv = proj[1] - px[1];
        sum_sq += du * du + dv * dv;
    }
    Some((sum_sq * 0.25).sqrt())
}

fn distort_pinhole_f32(point: [f32; 2], cal: &CameraCalibrationF32) -> [f32; 2] {
    let (x, y) = (point[0], point[1]);
    let r2 = x * x + y * y;
    let r4 = r2 * r2;
    let r6 = r4 * r2;
    let num = 1.0 + cal.k1 * r2 + cal.k2 * r4 + cal.k3 * r6;
    let den = 1.0 + cal.k4 * r2 + cal.k5 * r4 + cal.k6 * r6;
    let radial = if den.abs() <= 1e-6 { num } else { num / den };
    let xy2 = 2.0 * x * y;
    [
        x * radial + cal.p1 * xy2 + cal.p2 * (r2 + 2.0 * x * x),
        y * radial + cal.p1 * (r2 + 2.0 * y * y) + cal.p2 * xy2,
    ]
}

fn pinhole_with_jacobian_f32(
    point: [f32; 2],
    cal: &CameraCalibrationF32,
) -> ([f32; 2], [[f32; 2]; 2]) {
    let (x, y) = (point[0], point[1]);
    let r2 = x * x + y * y;
    let r4 = r2 * r2;
    let r6 = r4 * r2;
    let num = 1.0 + cal.k1 * r2 + cal.k2 * r4 + cal.k3 * r6;
    let d_num = cal.k1 + 2.0 * cal.k2 * r2 + 3.0 * cal.k3 * r4;
    let den = 1.0 + cal.k4 * r2 + cal.k5 * r4 + cal.k6 * r6;
    let d_den = cal.k4 + 2.0 * cal.k5 * r2 + 3.0 * cal.k6 * r4;
    let (radial, d_radial) = if den.abs() <= 1e-6 {
        (num, d_num)
    } else {
        (num / den, (d_num * den - num * d_den) / (den * den))
    };
    let xy2 = 2.0 * x * y;
    let distorted = [
        x * radial + cal.p1 * xy2 + cal.p2 * (r2 + 2.0 * x * x),
        y * radial + cal.p1 * (r2 + 2.0 * y * y) + cal.p2 * xy2,
    ];
    let cross = 2.0 * x * y * d_radial + 2.0 * cal.p1 * x + 2.0 * cal.p2 * y;
    let jac = [
        [
            radial + 2.0 * x * x * d_radial + 2.0 * cal.p1 * y + 6.0 * cal.p2 * x,
            cross,
        ],
        [
            cross,
            radial + 2.0 * y * y * d_radial + 6.0 * cal.p1 * y + 2.0 * cal.p2 * x,
        ],
    ];
    (distorted, jac)
}

fn undistort_pinhole_f32(distorted: [f32; 2], cal: &CameraCalibrationF32) -> Option<[f32; 2]> {
    let mut point = distorted;
    let tol = 1e-6 * (1.0 + distorted[0].abs() + distorted[1].abs());
    for _ in 0..NEWTON_STEPS_F32 {
        let (mapped, j) = pinhole_with_jacobian_f32(point, cal);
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
        if !point[0].is_finite() || !point[1].is_finite() {
            return None;
        }
    }
    let mapped = distort_pinhole_f32(point, cal);
    let err = (mapped[0] - distorted[0]).abs() + (mapped[1] - distorted[1]).abs();
    (err <= 1e-4 * (1.0 + distorted[0].abs() + distorted[1].abs())).then_some(point)
}

fn fisheye_theta_d_f32(theta: f32, cal: &CameraCalibrationF32) -> (f32, f32) {
    let t2 = theta * theta;
    let t4 = t2 * t2;
    let t6 = t4 * t2;
    let t8 = t4 * t4;
    let val = theta * (1.0 + cal.k1 * t2 + cal.k2 * t4 + cal.k3 * t6 + cal.k4 * t8);
    let deriv = 1.0 + 3.0 * cal.k1 * t2 + 5.0 * cal.k2 * t4 + 7.0 * cal.k3 * t6 + 9.0 * cal.k4 * t8;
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

fn distort_fisheye_f32(point: [f32; 2], cal: &CameraCalibrationF32) -> [f32; 2] {
    let r = (point[0] * point[0] + point[1] * point[1]).sqrt();
    if !r.is_finite() || r <= 1e-6 {
        return point;
    }
    let theta = atan_positive_f32(r);
    let (theta_d, _) = fisheye_theta_d_f32(theta, cal);
    let scale = theta_d / r;
    [point[0] * scale, point[1] * scale]
}

fn undistort_fisheye_f32(distorted: [f32; 2], cal: &CameraCalibrationF32) -> Option<[f32; 2]> {
    let theta_d = (distorted[0] * distorted[0] + distorted[1] * distorted[1]).sqrt();
    if theta_d <= 1e-6 {
        return Some(distorted);
    }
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
    let scale = tan_first_quadrant_f32(theta) / theta_d;
    Some([distorted[0] * scale, distorted[1] * scale])
}
