//! The calibration operations as catalog entries (`eidos_core::catalog`).

use eidos_core::catalog::{
    CatalogOp, IoKind, OpDescriptor, OpInputs, OpOutputs, OpParams, OpPort, boxed, no_paths,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{CvOperationId, EidosError, EidosResult};

use crate::{
    CameraCalibration, CameraIntrinsics, DistortionCoefficients, FixedIntrinsicsSolver, LensModel,
    PixelCoordinate, Point3, ReprojectionResiduals,
};

/// Object points and the image points they project to, parallel (the
/// catalog's `correspondences` hand-off).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PointCorrespondences {
    pub object: Vec<Point3>,
    pub image: Vec<PixelCoordinate>,
}

/// A pinhole camera with Brown-Conrady distortion, as parameters.
#[derive(Clone, Copy, Debug, PartialEq, eidos_core::OpParams)]
pub struct CameraParams {
    /// Focal length along x, in pixels.
    #[param(default = 1.0, range(0.000001, 1000000.0), unit = "px")]
    pub fx: f64,
    /// Focal length along y, in pixels.
    #[param(default = 1.0, range(0.000001, 1000000.0), unit = "px")]
    pub fy: f64,
    /// Principal point x, in pixels.
    #[param(default = 0.0, unit = "px")]
    pub cx: f64,
    /// Principal point y, in pixels.
    #[param(default = 0.0, unit = "px")]
    pub cy: f64,
    /// Radial distortion k1.
    #[param(default = 0.0)]
    pub k1: f64,
    /// Radial distortion k2.
    #[param(default = 0.0)]
    pub k2: f64,
    /// Radial distortion k3.
    #[param(default = 0.0)]
    pub k3: f64,
    /// Tangential distortion p1.
    #[param(default = 0.0)]
    pub p1: f64,
    /// Tangential distortion p2.
    #[param(default = 0.0)]
    pub p2: f64,
}

impl CameraParams {
    pub fn calibration(self) -> CameraCalibration {
        CameraCalibration {
            intrinsics: CameraIntrinsics {
                fx: self.fx,
                fy: self.fy,
                cx: self.cx,
                cy: self.cy,
                skew: 0.0,
            },
            distortion: DistortionCoefficients {
                k1: self.k1,
                k2: self.k2,
                k3: self.k3,
                p1: self.p1,
                p2: self.p2,
                ..DistortionCoefficients::default()
            },
            undistort_iters: 5,
            lens_model: LensModel::Pinhole,
        }
    }
}

/// `calibration.reprojection_residuals`.
struct ResidualsOp {
    solver: FixedIntrinsicsSolver,
    calibration: CameraCalibration,
}

impl CatalogOp for ResidualsOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let points = inputs.get::<PointCorrespondences>(0)?;
        let residuals = self
            .solver
            .evaluate(&points.object, &points.image, self.calibration)
            .map_err(|error| EidosError::OperationFailed {
                context: "eidos-calibration::FixedIntrinsicsSolver::evaluate".to_owned(),
                reason: format!("{error:?}"),
            })?;
        let out = outputs.get::<ReprojectionResiduals>(0)?;
        out.residuals.clear();
        out.residuals.extend_from_slice(&residuals.residuals);
        out.rms = residuals.rms;
        Ok(())
    }
}

/// Every calibration operation.
pub fn operations() -> &'static [OpDescriptor] {
    OPERATIONS
}

const OPERATIONS: &[OpDescriptor] = &[OpDescriptor {
    id: CvOperationId::CalibrationFixedIntrinsicsSolver,
    name: "calibration.reprojection_residuals",
    summary: "Reprojection residuals and their RMS of point correspondences under a fixed camera.",
    inputs: &[OpPort::new("correspondences", IoKind::Correspondences)],
    outputs: &[OpPort::new("residuals", IoKind::Residuals)],
    params: CameraParams::PARAMS,
    paths: no_paths,
    instantiate: |params| {
        boxed(ResidualsOp {
            solver: FixedIntrinsicsSolver::new(),
            calibration: CameraParams::from_params(params).calibration(),
        })
    },
}];
