use crate::{
    CalibrationSolveError, CameraCalibration, FixedIntrinsicsSolver, PixelCoordinate, Point3,
    ReprojectionResiduals, RobustLoss, SolverDiagnostics, project_camera_point,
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
    for (object, image) in object_points.iter().zip(image_points.iter()) {
        let Some(projected) = project_camera_point(*object, calibration) else {
            continue;
        };
        let du = projected.u - image.u;
        let dv = projected.v - image.v;
        if du.is_finite() && dv.is_finite() {
            sum += du * du + dv * dv;
            count += 1;
        }
    }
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
    for (object, image) in object_points.iter().zip(image_points.iter()) {
        let Some(projected) = project_camera_point(*object, calibration) else {
            continue;
        };
        let du = projected.u - image.u;
        let dv = projected.v - image.v;
        if du.is_finite() && dv.is_finite() {
            out.residuals.push((du, dv));
            sum += du * du + dv * dv;
        }
    }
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
