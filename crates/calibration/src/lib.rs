//! Calibration, projection, and localization primitives for Eidos.
//!
//! Without the default `std` feature the crate is `no_std` + `alloc`.
// Unit tests link std (the harness) while the code under test takes the
// `no_std` paths.
#![cfg_attr(not(any(feature = "std", test)), no_std)]

extern crate alloc;

use eidos_core::EidosError;

pub type EidosResult<T> = Result<T, EidosError>;

mod camera;
pub mod catalog;
mod homography;
mod pose;
mod residuals;
mod stereo;
mod triangulation;
mod types;
mod units;

pub use camera::{
    brown_conrady_model_coverage, camera_calibration_solve_plan, charuco_handoff_boundaries,
    distort_norm, distort_norm_fisheye, distort_norm_pinhole, generate_undistort_map,
    project_camera_point, project_camera_points, projection_jacobian_numeric,
    solve_camera_calibration, undistort_iter, undistort_points_iter,
};
pub use homography::{
    apply_homography, audit_homography_degeneracy, decompose_homography, estimate_homography,
    estimate_homography_normalized, estimate_homography_ransac, matrix_to_rodrigues,
    rodrigues_to_matrix,
};
pub use pose::{
    device_pose_from_quaternion, estimate_planar_pnp, estimate_planar_pnp_ransac,
    pnp_method_decisions, pose_quality_report, quaternion_from_rotation_matrix, refine_planar_pnp,
    rotation_matrix_from_quaternion, se3_compose, se3_identity, se3_inverse,
};
pub use residuals::{
    reprojection_error, reprojection_residuals, reprojection_residuals_into,
    residual_solver_diagnostics, robust_loss_weight,
};
pub use stereo::{
    camera_to_camera_extrinsics, default_stereo_camera_model, disparity_to_depth, epipolar_line,
    estimate_fundamental_translation_only, generate_stereo_rectify_maps,
    multi_camera_calibration_plan, rectify_identity_points, stereo_solve_plan,
    validate_stereo_calibration_problem,
};
pub use triangulation::{triangulate_point, triangulate_points};
pub use types::{
    AngleUnit, CalibrationEvalReport, CalibrationOutputReport, CalibrationPointPair,
    CalibrationSolveError, CalibrationView, CameraCalibration, CameraCalibrationSolveConfig,
    CameraCalibrationSolvePlan, CameraCalibrationSolveResult, CameraIntrinsics,
    CharucoHandoffBoundary, CheckerboardObservation, CheckerboardPattern, CircleGridLayout,
    CircleGridObservation, CircleGridPattern, DevicePose, DistortionCoefficients,
    DistortionModelCoverage, FixedIntrinsicsSolver, FrameUndistortArgs,
    FrameUndistortInterpolation, FundamentalMatrix3, Homography3, HomographyDecomposition,
    HomographyDegeneracyReport, HomographyRansacConfig, HomographyRansacResult, LengthUnit,
    LensModel, MapCoordinateKind, MarkerDefinition, MarkerMap, MarkerObservation,
    MultiCameraCalibrationPlan, PixelCoordinate, PlanarPnpConfig, PlanarPnpRansacConfig,
    PlanarPnpResult, PnpMethodDecision, Point2, Point3, PoseEstimationError, PoseEstimationMethod,
    PoseQualityReport, PoseUnits, ProjectionJacobian, ProjectionMatrix3x4, Quaternion,
    ReprojectionResiduals, RobustLoss, RodriguesVector, Rotation2, Rotation3, RotationMatrix3,
    Se3Transform, SolverDiagnostics, StereoCalibrationPlan, StereoCalibrationProblem,
    StereoCalibrationStep, StereoCameraModel, StereoObservationPair, StereoSolvePlan, Translation2,
    Translation3, TriangulatedPoint, UndistortMap,
};
pub use units::{convert_angle, convert_length};

#[cfg(test)]
mod tests;
