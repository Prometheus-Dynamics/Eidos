use crate::camera::{project_camera_point_with, with_lens_distortion};
use crate::{
    CalibrationSolveError, CameraCalibration, FixedIntrinsicsSolver, PixelCoordinate, Point3,
    ReprojectionResiduals, RobustLoss, SolverDiagnostics,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

impl FixedIntrinsicsSolver {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn residuals(&self) -> &ReprojectionResiduals {
        &self.residual_scratch
    }

    pub fn evaluate(
        &mut self,
        object_points: &[Point3],
        image_points: &[PixelCoordinate],
        calibration: CameraCalibration,
    ) -> Result<&ReprojectionResiduals, CalibrationSolveError> {
        if object_points.len() != image_points.len() {
            return Err(CalibrationSolveError::MismatchedPointCounts {
                object_points: object_points.len(),
                image_points: image_points.len(),
            });
        }
        if object_points.len() < 4 {
            return Err(CalibrationSolveError::InsufficientPoints {
                required: 4,
                provided: object_points.len(),
            });
        }
        reprojection_residuals_into(
            object_points,
            image_points,
            calibration,
            &mut self.residual_scratch,
        );
        Ok(&self.residual_scratch)
    }
}
pub fn reprojection_error(
    object_points: &[Point3],
    image_points: &[PixelCoordinate],
    calibration: CameraCalibration,
) -> f64 {
    let mut sum = 0.0;
    let mut count = 0u64;
    with_lens_distortion!(calibration.lens_model, |distort| {
        for (object, image) in object_points.iter().zip(image_points.iter()) {
            let Some(projected) = project_camera_point_with(*object, &calibration, distort) else {
                continue;
            };
            let du = projected.u - image.u;
            let dv = projected.v - image.v;
            if du.is_finite() && dv.is_finite() {
                sum += du * du + dv * dv;
                count += 1;
            }
        }
    });
    if count == 0 {
        return 0.0;
    }
    (sum / count as f64).sqrt()
}

pub fn reprojection_residuals(
    object_points: &[Point3],
    image_points: &[PixelCoordinate],
    calibration: CameraCalibration,
) -> ReprojectionResiduals {
    let mut residuals = ReprojectionResiduals::default();
    reprojection_residuals_into(object_points, image_points, calibration, &mut residuals);
    residuals
}

/// [`reprojection_residuals`] into caller-held `out`, without allocating
/// once its residual list has grown to the point count.
pub fn reprojection_residuals_into(
    object_points: &[Point3],
    image_points: &[PixelCoordinate],
    calibration: CameraCalibration,
    out: &mut ReprojectionResiduals,
) {
    out.residuals.clear();
    let mut sum = 0.0;
    // The lens model is matched once, not per point (ISOLATED-RISES-FIX).
    with_lens_distortion!(calibration.lens_model, |distort| {
        for (object, image) in object_points.iter().zip(image_points.iter()) {
            let Some(projected) = project_camera_point_with(*object, &calibration, distort) else {
                continue;
            };
            let du = projected.u - image.u;
            let dv = projected.v - image.v;
            if du.is_finite() && dv.is_finite() {
                out.residuals.push((du, dv));
                sum += du * du + dv * dv;
            }
        }
    });
    out.rms = if out.residuals.is_empty() {
        0.0
    } else {
        (sum / out.residuals.len() as f64).sqrt()
    };
}

pub fn robust_loss_weight(error: f64, loss: RobustLoss) -> f64 {
    let e = error.abs();
    match loss {
        RobustLoss::L2 => 1.0,
        RobustLoss::Huber { delta } => {
            let delta = delta.abs().max(1e-12);
            if e <= delta { 1.0 } else { delta / e }
        }
        RobustLoss::Cauchy { c } => {
            let c = c.abs().max(1e-12);
            1.0 / (1.0 + (e / c) * (e / c))
        }
        RobustLoss::Tukey { c } => {
            let c = c.abs().max(1e-12);
            if e < c {
                let u = 1.0 - (e / c) * (e / c);
                u * u
            } else {
                0.0
            }
        }
    }
}

impl RobustLoss {
    /// `[rho(s), rho'(s)]` of a squared residual length `s`, in Ceres'
    /// scaling: `rho(s) = s` for [`RobustLoss::L2`] and near zero for every
    /// loss, so `rho'(s)` is the IRLS weight ([`robust_loss_weight`] of
    /// `sqrt(s)`). Huber: `2 delta sqrt(s) - delta^2` past `delta^2`.
    /// Cauchy: `c^2 ln(1 + s / c^2)`. Tukey: `c^2 / 3 (1 - (1 - s / c^2)^3)`
    /// up to `c^2`, then the constant `c^2 / 3`.
    pub fn evaluate(self, s: f64) -> [f64; 2] {
        match self {
            RobustLoss::L2 => [s, 1.0],
            RobustLoss::Huber { delta } => {
                let delta = delta.abs().max(1e-12);
                let e = s.sqrt();
                if e <= delta {
                    [s, 1.0]
                } else {
                    [2.0 * delta * e - delta * delta, delta / e]
                }
            }
            RobustLoss::Cauchy { c } => {
                let c2 = (c * c).max(1e-24);
                [c2 * (s / c2).ln_1p(), 1.0 / (1.0 + s / c2)]
            }
            RobustLoss::Tukey { c } => {
                let c2 = (c * c).max(1e-24);
                if s < c2 {
                    let u = 1.0 - s / c2;
                    [c2 / 3.0 * (1.0 - u * u * u), u * u]
                } else {
                    [c2 / 3.0, 0.0]
                }
            }
        }
    }
}

pub fn residual_solver_diagnostics(
    initial_error: f64,
    final_error: f64,
    iterations: usize,
) -> SolverDiagnostics {
    SolverDiagnostics {
        iterations,
        initial_error,
        final_error,
        converged: final_error.is_finite() && final_error <= initial_error,
        messages: Vec::new(),
    }
}
