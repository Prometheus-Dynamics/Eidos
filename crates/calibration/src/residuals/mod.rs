use crate::{
    CalibrationSolveError, CameraCalibration, FixedIntrinsicsSolver, PixelCoordinate, Point3,
    ReprojectionResiduals, RobustLoss, SolverDiagnostics, project_camera_point,
};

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
        self.residual_scratch = reprojection_residuals(object_points, image_points, calibration);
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
    let mut residuals = Vec::new();
    let mut sum = 0.0;
    for (object, image) in object_points.iter().zip(image_points.iter()) {
        let Some(projected) = project_camera_point(*object, calibration) else {
            continue;
        };
        let du = projected.u - image.u;
        let dv = projected.v - image.v;
        if du.is_finite() && dv.is_finite() {
            residuals.push((du, dv));
            sum += du * du + dv * dv;
        }
    }
    let rms = if residuals.is_empty() {
        0.0
    } else {
        (sum / residuals.len() as f64).sqrt()
    };
    ReprojectionResiduals { residuals, rms }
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
