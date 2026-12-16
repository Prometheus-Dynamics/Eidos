//! The lens models with their derivatives and exact inverses, for solvers
//! that work in the distorted image.
//!
//! [`distort_norm`] maps an undistorted normalized point (`x/z`, `y/z`) to
//! its distorted normalized point for the calibration's [`LensModel`]:
//!
//! - [`LensModel::Pinhole`]: Brown-Conrady with the rational radial term,
//!   OpenCV's 8-coefficient model (`k1`, `k2`, `k3` over `k4`, `k5`, `k6`,
//!   tangential `p1`, `p2`).
//! - [`LensModel::Fisheye`]: the equidistant model of `cv::fisheye`,
//!   `theta_d = theta (1 + k1 theta^2 + k2 theta^4 + k3 theta^6 + k4 theta^8)`
//!   with `theta = atan(r)`.
//!
//! Here each model also has its 2x2 Jacobian ([`distort_norm_with_jacobian`])
//! and an inverse solved to convergence by Newton's method
//! ([`undistort_norm`]), unlike [`crate::undistort_iter`]'s fixed number of
//! fixed-point steps, which converge slowly far off axis on a fisheye lens.
//! [`project_camera_point_with_jacobian`] and [`unproject_pixel`] are the
//! whole camera, pixels to camera-frame rays and back.

use crate::{
    CameraCalibration, DistortionCoefficients, LensModel, PixelCoordinate, Point2, Point3,
    distort_norm,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

mod fov;
pub use fov::{FieldOfView, field_of_view, ray_angle_rad};

/// A 2x2 Jacobian, `m[row][col]`: d(output row) / d(input col).
pub type Jacobian2 = [[f64; 2]; 2];

/// A 2x3 Jacobian of a pixel with respect to a camera-frame point:
/// `m[0]` is d`u`/d(`x`, `y`, `z`), `m[1]` is d`v`/d(`x`, `y`, `z`).
pub type Jacobian2x3 = [[f64; 3]; 2];

/// Largest angle off the optical axis an unprojected fisheye ray may have:
/// the equidistant model only describes rays in front of the camera.
const FISHEYE_MAX_THETA: f64 = core::f64::consts::FRAC_PI_2 - 1e-6;

/// Newton steps of the inverses; each converges in a handful.
const NEWTON_STEPS: usize = 24;

/// Whether a [`CameraCalibration`] describes a camera.
///
/// Pose needs the intrinsics: without them corners give neither metric
/// translations nor angles. A calibration whose focal lengths are not
/// positive and finite (as the pose nodes' defaults, 0), or with a
/// non-finite principal point, skew or distortion coefficient, is
/// [`CalibrationStatus::Uncalibrated`], and the pose solvers then report
/// that instead of solving.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CalibrationStatus {
    /// No usable calibration: nothing was solved.
    #[default]
    Uncalibrated,
    /// The calibration was usable and the solve ran.
    Calibrated,
    /// The calibration names an image size the frame does not have:
    /// intrinsics for one resolution do not describe another, so nothing
    /// was solved. Callers that know both sizes set it
    /// ([`CameraCalibration::status`] does not know the frame).
    ImageSizeMismatch,
}

impl CalibrationStatus {
    /// `"calibrated"`, `"uncalibrated"` or `"image_size_mismatch"`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Uncalibrated => "uncalibrated",
            Self::Calibrated => "calibrated",
            Self::ImageSizeMismatch => "image_size_mismatch",
        }
    }
}

impl CameraCalibration {
    /// The camera of an image reduced 2x2 `halvings` times (each output
    /// pixel the mean of a 2x2 block, odd trailing rows and columns dropped).
    /// Pixel centres are at integer coordinates, so after one halving output
    /// pixel `i` is centred on source coordinate `2 i + 0.5`: the focal
    /// lengths and skew halve and `c` maps to `(c - 0.5) / 2`. The lens model
    /// and its coefficients are unchanged.
    pub fn halved(&self, halvings: u32) -> CameraCalibration {
        let mut half = *self;
        for _ in 0..halvings {
            let k = &mut half.intrinsics;
            k.fx *= 0.5;
            k.fy *= 0.5;
            k.skew *= 0.5;
            k.cx = (k.cx - 0.5) * 0.5;
            k.cy = (k.cy - 0.5) * 0.5;
        }
        half
    }

    /// See [`CalibrationStatus`].
    pub fn status(&self) -> CalibrationStatus {
        let k = self.intrinsics;
        let d = self.distortion;
        let focal = |f: f64| f.is_finite() && f > 0.0;
        let coefficients = [d.k1, d.k2, d.k3, d.k4, d.k5, d.k6, d.p1, d.p2];
        if focal(k.fx)
            && focal(k.fy)
            && k.cx.is_finite()
            && k.cy.is_finite()
            && k.skew.is_finite()
            && coefficients.iter().all(|c| c.is_finite())
        {
            CalibrationStatus::Calibrated
        } else {
            CalibrationStatus::Uncalibrated
        }
    }
}

/// [`distort_norm`] and its Jacobian with respect to the undistorted point.
pub fn distort_norm_with_jacobian(
    point: Point2,
    dist: DistortionCoefficients,
    lens_model: LensModel,
) -> (Point2, Jacobian2) {
    match lens_model {
        LensModel::Pinhole => pinhole_with_jacobian(point, dist),
        LensModel::Fisheye => fisheye_with_jacobian(point, dist),
    }
}

fn pinhole_with_jacobian(point: Point2, dist: DistortionCoefficients) -> (Point2, Jacobian2) {
    let x = point.x;
    let y = point.y;
    let r2 = x * x + y * y;
    let r4 = r2 * r2;
    let r6 = r4 * r2;
    let numerator = 1.0 + dist.k1 * r2 + dist.k2 * r4 + dist.k3 * r6;
    let d_numerator = dist.k1 + 2.0 * dist.k2 * r2 + 3.0 * dist.k3 * r4;
    let denominator = 1.0 + dist.k4 * r2 + dist.k5 * r4 + dist.k6 * r6;
    let d_denominator = dist.k4 + 2.0 * dist.k5 * r2 + 3.0 * dist.k6 * r4;
    // The same guard as `distort_norm_pinhole`.
    let (radial, d_radial) = if denominator.abs() <= 1e-12 {
        (numerator, d_numerator)
    } else {
        (
            numerator / denominator,
            (d_numerator * denominator - numerator * d_denominator) / (denominator * denominator),
        )
    };
    let xy2 = 2.0 * x * y;
    let distorted = Point2 {
        x: x * radial + dist.p1 * xy2 + dist.p2 * (r2 + 2.0 * x * x),
        y: y * radial + dist.p1 * (r2 + 2.0 * y * y) + dist.p2 * xy2,
    };
    let cross = 2.0 * x * y * d_radial + 2.0 * dist.p1 * x + 2.0 * dist.p2 * y;
    let jacobian = [
        [
            radial + 2.0 * x * x * d_radial + 2.0 * dist.p1 * y + 6.0 * dist.p2 * x,
            cross,
        ],
        [
            cross,
            radial + 2.0 * y * y * d_radial + 6.0 * dist.p1 * y + 2.0 * dist.p2 * x,
        ],
    ];
    (distorted, jacobian)
}

/// `theta_d(theta)` of the equidistant model and its derivative.
fn fisheye_theta_d(theta: f64, dist: DistortionCoefficients) -> (f64, f64) {
    let t2 = theta * theta;
    let t4 = t2 * t2;
    let t6 = t4 * t2;
    let t8 = t4 * t4;
    let value = theta * (1.0 + dist.k1 * t2 + dist.k2 * t4 + dist.k3 * t6 + dist.k4 * t8);
    let derivative =
        1.0 + 3.0 * dist.k1 * t2 + 5.0 * dist.k2 * t4 + 7.0 * dist.k3 * t6 + 9.0 * dist.k4 * t8;
    (value, derivative)
}

fn fisheye_with_jacobian(point: Point2, dist: DistortionCoefficients) -> (Point2, Jacobian2) {
    let x = point.x;
    let y = point.y;
    let r2 = x * x + y * y;
    let r = r2.sqrt();
    if !r.is_finite() || r <= 1e-8 {
        // s(r) = theta_d / r = 1 + (k1 - 1/3) r^2 + O(r^4): the scale is 1
        // and g = s'(r) / r tends to 2 (k1 - 1/3).
        let g = 2.0 * (dist.k1 - 1.0 / 3.0);
        return (
            point,
            [[1.0 + g * x * x, g * x * y], [g * x * y, 1.0 + g * y * y]],
        );
    }
    let theta = r.atan();
    let (theta_d, d_theta_d) = fisheye_theta_d(theta, dist);
    let scale = theta_d / r;
    // d theta / d r = 1 / (1 + r^2).
    let d_scale = (d_theta_d / (1.0 + r2) * r - theta_d) / r2;
    let g = d_scale / r;
    (
        Point2 {
            x: x * scale,
            y: y * scale,
        },
        [
            [scale + g * x * x, g * x * y],
            [g * x * y, scale + g * y * y],
        ],
    )
}

/// The undistorted normalized point whose [`distort_norm`] is `distorted`,
/// by Newton's method to convergence, or `None` when the model has no
/// inverse there (a fisheye ray at or past 90 degrees off axis, or a
/// distortion that folds over at that radius).
pub fn undistort_norm(
    distorted: Point2,
    dist: DistortionCoefficients,
    lens_model: LensModel,
) -> Option<Point2> {
    if !distorted.x.is_finite() || !distorted.y.is_finite() {
        return None;
    }
    match lens_model {
        LensModel::Pinhole => undistort_pinhole(distorted, dist),
        LensModel::Fisheye => undistort_fisheye(distorted, dist),
    }
}

fn undistort_fisheye(distorted: Point2, dist: DistortionCoefficients) -> Option<Point2> {
    let theta_d = (distorted.x * distorted.x + distorted.y * distorted.y).sqrt();
    if theta_d <= 1e-12 {
        return Some(distorted);
    }
    let mut theta = theta_d.min(FISHEYE_MAX_THETA);
    let mut converged = false;
    for _ in 0..NEWTON_STEPS {
        let (value, derivative) = fisheye_theta_d(theta, dist);
        if derivative.is_nan() || derivative <= 1e-12 {
            return None;
        }
        let step = (value - theta_d) / derivative;
        theta -= step;
        if !theta.is_finite() {
            return None;
        }
        if step.abs() <= 1e-15 * theta.abs().max(1.0) {
            converged = true;
            break;
        }
    }
    let (value, derivative) = fisheye_theta_d(theta, dist);
    if !(0.0..FISHEYE_MAX_THETA).contains(&theta) || derivative.is_nan() || derivative <= 0.0 {
        return None;
    }
    if !converged && (value - theta_d).abs() > 1e-12 * theta_d.max(1.0) {
        return None;
    }
    let scale = theta.tan() / theta_d;
    Some(Point2 {
        x: distorted.x * scale,
        y: distorted.y * scale,
    })
}

fn undistort_pinhole(distorted: Point2, dist: DistortionCoefficients) -> Option<Point2> {
    let mut point = distorted;
    let tolerance = 1e-13 * (1.0 + distorted.x.abs() + distorted.y.abs());
    for _ in 0..NEWTON_STEPS {
        let (mapped, j) = pinhole_with_jacobian(point, dist);
        let ex = mapped.x - distorted.x;
        let ey = mapped.y - distorted.y;
        if ex.abs() <= tolerance && ey.abs() <= tolerance {
            return Some(point);
        }
        let det = j[0][0] * j[1][1] - j[0][1] * j[1][0];
        if det.is_nan() || det.abs() <= 1e-15 {
            return None;
        }
        point.x -= (j[1][1] * ex - j[0][1] * ey) / det;
        point.y -= (j[0][0] * ey - j[1][0] * ex) / det;
        if !point.x.is_finite() || !point.y.is_finite() {
            return None;
        }
    }
    let mapped = distort_norm(point, dist, LensModel::Pinhole);
    let error = (mapped.x - distorted.x).abs() + (mapped.y - distorted.y).abs();
    (error <= 1e-10 * (1.0 + distorted.x.abs() + distorted.y.abs())).then_some(point)
}

/// The undistorted normalized point (`x/z`, `y/z`) of the ray that `pixel`
/// sees: the pixel through the inverse intrinsics and [`undistort_norm`].
pub fn unproject_pixel(pixel: PixelCoordinate, calibration: &CameraCalibration) -> Option<Point2> {
    let intrinsics = calibration.intrinsics;
    if !intrinsics.fx.is_normal() || !intrinsics.fy.is_normal() {
        return None;
    }
    undistort_norm(
        intrinsics.normalize(pixel),
        calibration.distortion,
        calibration.lens_model,
    )
}

/// The undistorted normalised point of every pixel centre in rows `rows` of
/// a `width`-wide image of `calibration`, row-major: [`unproject_pixel`] at
/// integer coordinates, `None` where the lens has no inverse. The per-pixel
/// ray tables (depth, fusion, the GPU stages) are all made from it.
pub fn unproject_rows(
    calibration: &CameraCalibration,
    width: usize,
    rows: core::ops::Range<usize>,
) -> impl Iterator<Item = Option<Point2>> + '_ {
    rows.flat_map(move |v| {
        (0..width).map(move |u| {
            unproject_pixel(
                PixelCoordinate {
                    u: u as f64,
                    v: v as f64,
                },
                calibration,
            )
        })
    })
}

/// The pixel a camera-frame point projects to, through the calibration's
/// lens model, and the pixel's Jacobian with respect to the point; `None`
/// for a point not in front of the camera.
pub fn project_camera_point_with_jacobian(
    point: Point3,
    calibration: &CameraCalibration,
) -> Option<(PixelCoordinate, Jacobian2x3)> {
    if point.z.is_nan() || point.z <= 1e-9 || !point.x.is_finite() || !point.y.is_finite() {
        return None;
    }
    let inv_z = 1.0 / point.z;
    let normalized = Point2 {
        x: point.x * inv_z,
        y: point.y * inv_z,
    };
    let (distorted, d) =
        distort_norm_with_jacobian(normalized, calibration.distortion, calibration.lens_model);
    let k = calibration.intrinsics;
    let pixel = k.project_normalized(distorted);
    // d(normalized)/d(point) = [[1/z, 0, -x/z^2], [0, 1/z, -y/z^2]].
    let n = [
        [inv_z, 0.0, -normalized.x * inv_z],
        [0.0, inv_z, -normalized.y * inv_z],
    ];
    // d(pixel)/d(distorted) = [[fx, skew], [0, fy]].
    let kd = [
        [
            k.fx * d[0][0] + k.skew * d[1][0],
            k.fx * d[0][1] + k.skew * d[1][1],
        ],
        [k.fy * d[1][0], k.fy * d[1][1]],
    ];
    let mut jacobian = [[0.0; 3]; 2];
    for (row, kd_row) in jacobian.iter_mut().zip(kd) {
        for (col, value) in row.iter_mut().enumerate() {
            *value = kd_row[0] * n[0][col] + kd_row[1] * n[1][col];
        }
    }
    Some((pixel, jacobian))
}

/// The pixel a camera-frame point projects to through the calibration's
/// lens model; `None` for a point not in front of the camera.
pub fn project_camera_point_checked(
    point: Point3,
    calibration: &CameraCalibration,
) -> Option<PixelCoordinate> {
    if point.z.is_nan() || point.z <= 1e-9 || !point.x.is_finite() || !point.y.is_finite() {
        return None;
    }
    let normalized = Point2 {
        x: point.x / point.z,
        y: point.y / point.z,
    };
    let distorted = distort_norm(normalized, calibration.distortion, calibration.lens_model);
    let pixel = calibration.intrinsics.project_normalized(distorted);
    (pixel.u.is_finite() && pixel.v.is_finite()).then_some(pixel)
}
