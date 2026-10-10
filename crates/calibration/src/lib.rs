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
mod lens;
mod pnp;
mod pose;
mod residuals;
mod stereo;
mod tag_map;
mod triangulation;
mod types;
mod undistort_remap;
mod units;

pub use camera::{
    CameraCalibrationConfig, CameraCalibrationFit, ViewPose, brown_conrady_model_coverage,
    calibrate_camera, camera_calibration_solve_plan, charuco_handoff_boundaries, distort_norm,
    distort_norm_fisheye, distort_norm_pinhole, generate_undistort_map, project_camera_point,
    project_camera_points, projection_jacobian_numeric, solve_camera_calibration, undistort_iter,
    undistort_points_iter,
};
pub use homography::{
    apply_homography, audit_homography_degeneracy, decompose_homography, estimate_homography,
    estimate_homography_normalized, estimate_homography_ransac, matrix_to_rodrigues,
    rodrigues_to_matrix,
};
pub use lens::{
    CalibrationStatus, Jacobian2, Jacobian2x3, distort_norm_with_jacobian,
    project_camera_point_checked, project_camera_point_with_jacobian, undistort_norm,
    unproject_pixel,
};
pub use pnp::{
    AMBIGUITY_ERROR_FLOOR_PX, PnpRefineConfig, PnpRefineResult, PoseCandidate, SquarePoseSolution,
    ippe_square, refine_pose_lm, reprojection_rms, rotation_angle_between, solve_square_pnp,
    square_object_corners, transform_point,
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
pub use tag_map::{
    CameraExtrinsics, KnownTag, KnownTagPoses, MultiTagPose, MultiTagPoseConfig,
    MultiTagPoseSolver, MultiTagTagPose, TagCorners, flu_from_optical, flu_pose_from_optical,
    optical_from_flu, optical_pose_from_flu, se3_quaternion,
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
pub use undistort_remap::{NewCamera, UndistortRemap, distort_points, undistort_points};
pub use units::{convert_angle, convert_length};

#[cfg(test)]
mod tests;
