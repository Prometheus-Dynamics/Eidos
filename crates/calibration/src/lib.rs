//! Calibration, projection, and localization primitives for Eidos.
//!
//! Without the default `std` feature the crate is `no_std` + `alloc`.
// Unit tests link std (the harness) while the code under test takes the
// `no_std` paths.
#![cfg_attr(not(any(feature = "std", test)), no_std)]

extern crate alloc;

use eidos_core::EidosError;

pub type EidosResult<T> = Result<T, EidosError>;

#[cfg(test)]
mod accel;
mod camera;
pub mod catalog;
mod homography;
mod lens;
mod lie;
mod online;
mod pnp;
mod pose;
mod residuals;
mod rig;
mod stereo;
mod tag_map;
mod target_session;
mod triangulation;
mod types;
mod undistort_remap;
mod units;

pub use camera::{
    CameraCalibrationConfig, CameraCalibrationFit, CameraPrior, ViewPose,
    brown_conrady_model_coverage, calibrate_camera, calibrate_camera_from, distort_norm,
    distort_norm_fisheye, distort_norm_pinhole, fit_view_pose, project_camera_point,
    project_camera_points, projection_jacobian_numeric, undistort_iter, undistort_points_iter,
};
pub use homography::{
    apply_homography, audit_homography_degeneracy, decompose_homography, estimate_homography,
    estimate_homography_normalized, estimate_homography_ransac, matrix_to_rodrigues,
    rodrigues_to_matrix,
};
pub use lens::{
    CalibrationStatus, FieldOfView, Jacobian2, Jacobian2x3, distort_norm_with_jacobian,
    field_of_view, project_camera_point_checked, project_camera_point_with_jacobian, ray_angle_rad,
    undistort_norm, unproject_pixel, unproject_rows,
};
pub use lie::{
    Matrix3, Matrix6, Matrix7, Vector3, Vector6, Vector7, rodrigues_vector, se3_act, se3_adjoint,
    se3_adjoint_covariance, se3_adjoint_wv, se3_exp, se3_left_jacobian, se3_left_jacobian_inverse,
    se3_log, se3_retract, se3_right_jacobian, se3_right_jacobian_inverse, sim3_act, sim3_adjoint,
    sim3_compose, sim3_exp, sim3_from_se3, sim3_identity, sim3_inverse, sim3_log, sim3_retract,
    so3_exp, so3_hat, so3_left_jacobian, so3_left_jacobian_inverse, so3_log, so3_orthonormalize,
    so3_right_jacobian, so3_right_jacobian_inverse, so3_vee,
};
pub use online::{
    OnlineFrame, OnlineRefineConfig, OnlineRefinement, refine_online, refine_online_from,
    select_views,
};
pub use pnp::{
    AMBIGUITY_ERROR_FLOOR_PX, BoardPoseConfigF32, BoardPoseResultF32, BoardPoseTrackResultF32,
    BoardTagObservationF32, BoardViewF32, CalibSolveConfigF32, CalibSolveResultF32,
    CameraCalibrationF32, CameraDistortionF32, CameraExtrinsicF32, CameraIntrinsicsF32,
    CoplanarDisambiguationConfigF32, CoplanarDisambiguationResultF32, DEFAULT_POINT_SIGMA_M,
    FocalEstimateF32, FocalSanityCheckF32, GridBoardLayoutF32, MAX_BOARD_OBSERVATIONS_F32,
    MAX_CALIB_VIEWS_F32, MAX_FOCAL_SAMPLES_F32, MultiCamConfigF32, MultiCamPoseSolutionF32,
    MultiCamTagObservationF32, MultiTagConfigF32, MultiTagPoseSolutionF32, OneEuroPoseConfigF32,
    OnlineFocalEstimatorF32, P3pSolutions, PinholeIntrinsicsF32, PlanarPointObsF32, PnpMethod,
    PnpRansacConfig, PnpRansacResult, PnpRansacSample, PnpRefineConfig, PnpRefineResult, PnpSolver,
    PoseCandidate, PoseCandidateF32, PoseCovariance, PoseCovarianceOptions, PoseCovarianceScratch,
    PreparedCameraF32, RigidBoardTagObsF32, Se3F32, Se3OneEuroFilterF32, Se3TransformF32,
    SquarePoseSolution, SquarePoseSolutionF32, TagFieldObservationF32, TagFieldPoseF32,
    TemporalBoardPoseConfigF32, TemporalGridBoardPoseTrackerF32, TemporalTagPoseConfigF32,
    TemporalTagPoseTrackerF32, calibrate_planar_intrinsics_f32, check_pinhole_focal_sanity_f32,
    disambiguate_coplanar_poses_f32, disambiguate_coplanar_poses_with_prior_f32,
    distort_point_brown_conrady_f32, distort_quad_corners_f32, epnp, estimate_grid_board_pose_f32,
    estimate_multicam_field_pose_f32, estimate_multitag_pose_f32,
    estimate_pinhole_focal_from_distorted_squares_f32, estimate_pinhole_focal_from_squares_f32,
    intersect_ray_plane_f32, ippe_square, ippe_square_f32, p3p, pnp_normal_equations,
    pnp_robust_cost, project_camera_point_f32, project_pixel_to_plane_f32, project_se3_axes_f32,
    project_se3_axes_prepared_f32, project_se3_cube_f32, project_se3_cube_prepared_f32,
    refine_coplanar_tag_orientations_f32, refine_pose_covariance, refine_pose_covariance_into,
    refine_pose_covariance_with, refine_pose_lm, refine_pose_lm_weighted, refine_translation_lm,
    reprojection_rms, rotation_angle_between, solve_pnp, solve_pnp_ransac,
    solve_rigid_board_pose_distorted_f32, solve_rigid_board_pose_f32, solve_square_pnp,
    solve_square_pnp_f32, solve_square_pnp_prepared_f32, solve_square_pnp_with_corner_sigma, sqpnp,
    square_object_corners, transform_point, translation_for_rotation, try_unproject_pixel_ray_f32,
    undistort_point_brown_conrady_f32, undistort_quad_corners_f32, unproject_pixel_f32,
    unproject_pixel_ray_f32,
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
pub use rig::{
    Rig, RigCalibrationConfig, RigCalibrationFit, RigCamera, RigFramePose, RigPose, RigPoseConfig,
    RigPoseEstimate, RigPoseSolver, RigStaticTargetPose, RigTagObservation, RigTagResidual,
    RigTarget, RigTargetPose, RigTargetView, RigViewCache, calibrate_rig, calibrate_rig_cached,
    calibrate_rig_cached_into, calibrate_rig_warm,
};
pub use stereo::calibrate::{
    StereoCalibrationConfig, StereoCalibrationFit, stereo_calibrate,
    validate_stereo_calibration_problem,
};
pub use stereo::disparity_to_depth;
pub use stereo::epipolar::{
    EpipolarRansacConfig, EssentialDecomposition, EssentialRansacResult, FundamentalRansacResult,
    RECOVER_POSE_DISTANCE, RecoveredPose, RelativePoseEstimate, decompose_essential,
    epipolar_distance, epipolar_line, essential_from_pose, estimate_essential_matrix,
    estimate_essential_ransac, estimate_fundamental_matrix, estimate_fundamental_ransac,
    estimate_relative_pose, fundamental_from_essential, fundamental_from_stereo, recover_pose,
};
pub use stereo::rectify::{
    PixelRect, StereoRectification, StereoRectifyConfig, rectify_points, stereo_rectify,
    stereo_rectify_maps,
};
pub use tag_map::{
    COPLANAR_NORMAL_DEG, COPLANAR_OFFSET, CameraExtrinsics, DEFAULT_MIRROR_ODDS, KnownTag,
    KnownTagPoses, MirrorStatus, MultiTagAlternative, MultiTagPose, MultiTagPoseConfig,
    MultiTagPoseSolver, MultiTagTagPose, TagCorners, UP_PRIOR_AGREEMENT_SIGMAS,
    UP_PRIOR_SEPARATION_SIGMAS, UpPrior, flu_from_optical, flu_pose_from_optical, optical_from_flu,
    optical_pose_from_flu, placement_sigma_covariance, se3_quaternion,
};
pub use target_session::{
    COVERAGE_GRID, Coverage, KeptView, MIN_SOLVE_VIEWS, Outcome, Rejection, SessionConfig,
    Solution, TargetSession, TargetView, TiltSpread, ViewCorners, ViewError, ViewGeometry,
    view_geometry,
};
pub use triangulation::{triangulate_point, triangulate_points};
pub use types::{
    AngleUnit, CalibrationEvalReport, CalibrationPointPair, CalibrationSolveError, CalibrationView,
    CameraCalibration, CameraIntrinsics, CheckerboardObservation, CheckerboardPattern,
    CircleGridLayout, CircleGridObservation, CircleGridPattern, DevicePose, DistortionCoefficients,
    DistortionModelCoverage, EssentialMatrix3, FixedIntrinsicsSolver, FundamentalMatrix3,
    Homography3, HomographyDecomposition, HomographyDegeneracyReport, HomographyRansacConfig,
    HomographyRansacResult, INTRINSIC_PARAMETERS, IntrinsicsSigma, LengthUnit, LensModel,
    MarkerDefinition, MarkerMap, MarkerObservation, PixelCoordinate, PlanarPnpConfig,
    PlanarPnpRansacConfig, PlanarPnpResult, PnpMethodDecision, Point2, Point3, PoseEstimationError,
    PoseEstimationMethod, PoseQualityReport, PoseUnits, ProjectionJacobian, ProjectionMatrix3x4,
    Quaternion, ReprojectionResiduals, RobustLoss, RodriguesVector, Rotation2, Rotation3,
    RotationMatrix3, Se3Transform, Sim3Transform, SolverDiagnostics, StereoCalibrationProblem,
    StereoCameraModel, StereoObservationPair, Translation2, Translation3, TriangulatedPoint,
    distortion_order, intrinsic_step, shift_intrinsic_parameter,
};
pub use undistort_remap::{NewCamera, UndistortRemap, distort_points, undistort_points};
pub use units::{convert_angle, convert_length};

#[cfg(test)]
mod tests;

/// The kernels this crate was built with ([`eidos_core::SimdPath`]).
pub const SIMD_PATH: eidos_core::SimdPath = eidos_core::simd_path!();
