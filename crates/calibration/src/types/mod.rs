#[allow(unused_imports)]
use eidos_core::prelude::*;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Point2 {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Point3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Translation2 {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Translation3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Rotation2 {
    pub radians: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Rotation3 {
    pub roll: f64,
    pub pitch: f64,
    pub yaw: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct DevicePose {
    pub translation: Translation3,
    pub rotation: Rotation3,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AngleUnit {
    Radians,
    Degrees,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LengthUnit {
    Meters,
    Centimeters,
    Millimeters,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PoseUnits {
    pub length: LengthUnit,
    pub angle: AngleUnit,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CameraIntrinsics {
    pub fx: f64,
    pub fy: f64,
    pub cx: f64,
    pub cy: f64,
    pub skew: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct DistortionCoefficients {
    pub k1: f64,
    pub k2: f64,
    pub k3: f64,
    pub k4: f64,
    pub k5: f64,
    pub k6: f64,
    pub p1: f64,
    pub p2: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct DistortionModelCoverage {
    pub brown_conrady_radial: bool,
    pub brown_conrady_tangential: bool,
    pub rational_radial: bool,
    pub fisheye_equidistant: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum LensModel {
    #[default]
    Pinhole,
    Fisheye,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CameraCalibration {
    pub intrinsics: CameraIntrinsics,
    pub distortion: DistortionCoefficients,
    pub undistort_iters: u8,
    pub lens_model: LensModel,
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CalibrationOutputReport {
    pub schema_version: u32,
    pub calibration: CameraCalibration,
    pub views: usize,
    pub total_points: usize,
    pub rms_reprojection_error: f64,
    pub warnings: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ProjectionJacobian {
    pub du_d_point: [f64; 3],
    pub dv_d_point: [f64; 3],
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RodriguesVector {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RotationMatrix3 {
    pub m: [[f64; 3]; 3],
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CalibrationPointPair {
    pub object: Point2,
    pub image: Point2,
}

#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CalibrationView {
    pub points: Vec<CalibrationPointPair>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CheckerboardPattern {
    pub columns: u32,
    pub rows: u32,
    pub square_size: f64,
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CheckerboardObservation {
    pub pattern: CheckerboardPattern,
    pub image_points: Vec<PixelCoordinate>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum CircleGridLayout {
    Symmetric,
    Asymmetric,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CircleGridPattern {
    pub columns: u32,
    pub rows: u32,
    pub spacing: f64,
    pub layout: CircleGridLayout,
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CircleGridObservation {
    pub pattern: CircleGridPattern,
    pub image_points: Vec<PixelCoordinate>,
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct StereoObservationPair {
    pub left: CalibrationView,
    pub right: CalibrationView,
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct StereoCalibrationProblem {
    pub left: CameraCalibration,
    pub right: CameraCalibration,
    pub observations: Vec<StereoObservationPair>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum StereoCalibrationStep {
    ValidatePairedViews,
    EstimatePerViewExtrinsics,
    EstimateRelativePose,
    RefineStereoBundle,
    EstimateFundamentalEssential,
    GenerateRectificationMaps,
    ValidateTriangulation,
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct StereoCalibrationPlan {
    pub min_views: usize,
    pub require_matched_object_points: bool,
    pub steps: Vec<StereoCalibrationStep>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ProjectionMatrix3x4 {
    pub m: [[f64; 4]; 3],
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct TriangulatedPoint {
    pub point: Point3,
    pub left_reprojection: Point2,
    pub right_reprojection: Point2,
    pub mean_reprojection_error: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Homography3 {
    pub m: [[f64; 3]; 3],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HomographyRansacConfig {
    pub reprojection_threshold: f64,
    pub max_iterations: usize,
    pub min_inliers: usize,
}

impl Default for HomographyRansacConfig {
    fn default() -> Self {
        Self {
            reprojection_threshold: 2.0,
            max_iterations: 256,
            min_inliers: 4,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct HomographyRansacResult {
    pub homography: Homography3,
    pub inliers: Vec<usize>,
    pub mean_error: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct HomographyDegeneracyReport {
    pub point_count: usize,
    pub has_enough_points: bool,
    pub object_area: f64,
    pub image_area: f64,
    pub is_degenerate: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct HomographyDecomposition {
    pub pose: DevicePose,
    pub plane_normal: Point3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameUndistortInterpolation {
    Nearest,
    Linear,
}

pub struct FrameUndistortArgs<'a, F> {
    pub src: &'a F,
    pub dst: &'a mut F,
    pub calibration: CameraCalibration,
    pub interpolation: FrameUndistortInterpolation,
}

#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ReprojectionResiduals {
    pub residuals: Vec<(f64, f64)>,
    pub rms: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CalibrationSolveError {
    InsufficientPoints {
        required: usize,
        provided: usize,
    },
    InsufficientViews {
        required: usize,
        provided: usize,
    },
    MismatchedPointCounts {
        object_points: usize,
        image_points: usize,
    },
    MismatchedStereoViewPoints {
        view_index: usize,
        left_points: usize,
        right_points: usize,
    },
    MismatchedStereoObjectPoints {
        view_index: usize,
    },
    DegenerateGeometry,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FixedIntrinsicsSolver {
    pub(crate) residual_scratch: ReprojectionResiduals,
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CalibrationEvalReport {
    pub calibration: CameraCalibration,
    pub residuals: ReprojectionResiduals,
    pub object_points: usize,
    pub image_points: usize,
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct MarkerDefinition {
    pub id: u32,
    pub translation: Translation3,
    pub rotation: Option<Rotation3>,
}

#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct MarkerMap {
    pub markers: Vec<MarkerDefinition>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PixelCoordinate {
    pub u: f64,
    pub v: f64,
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct MarkerObservation {
    pub id: u32,
    pub translation: Option<Translation3>,
    pub rotation: Option<Rotation3>,
    pub pixel: Option<PixelCoordinate>,
    pub weight: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PoseEstimationMethod {
    Centroid,
    Procrustes,
    Pnp { calibration: CameraCalibration },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlanarPnpConfig {
    pub refinement_iterations: usize,
}

impl Default for PlanarPnpConfig {
    fn default() -> Self {
        Self {
            refinement_iterations: 8,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlanarPnpRansacConfig {
    pub reprojection_threshold: f64,
    pub max_iterations: usize,
    pub min_inliers: usize,
    pub refinement_iterations: usize,
}

impl Default for PlanarPnpRansacConfig {
    fn default() -> Self {
        Self {
            reprojection_threshold: 0.02,
            max_iterations: 256,
            min_inliers: 4,
            refinement_iterations: 8,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlanarPnpResult {
    pub pose: DevicePose,
    pub homography: Homography3,
    pub inliers: Vec<usize>,
    pub mean_error: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum PnpMethodDecision {
    PlanarHomography,
    EpnPDeferred,
    IppeDeferred,
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PoseQualityReport {
    pub inliers: usize,
    pub mean_error: f64,
    pub covariance_diag: [f64; 6],
}

#[derive(Clone, Debug, PartialEq)]
pub enum PoseEstimationError {
    InsufficientMarkers { required: usize, provided: usize },
    UnknownMarkerId(u32),
    MissingTranslation(u32),
    MissingPixel(u32),
    DegenerateGeometry,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Quaternion {
    pub w: f64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Se3Transform {
    pub rotation: RotationMatrix3,
    pub translation: Translation3,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum RobustLoss {
    L2,
    Huber { delta: f64 },
    Cauchy { c: f64 },
}

#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct SolverDiagnostics {
    pub iterations: usize,
    pub initial_error: f64,
    pub final_error: f64,
    pub converged: bool,
    pub messages: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CameraCalibrationSolvePlan {
    pub method: String,
    pub owns_intrinsics_solve: bool,
    pub owns_extrinsics_solve: bool,
    pub owns_bundle_adjustment: bool,
    pub diagnostics: SolverDiagnostics,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CameraCalibrationSolveConfig {
    pub min_views: usize,
    pub min_points_per_view: usize,
    pub estimate_skew: bool,
    pub undistort_iters: u8,
    pub lens_model: LensModel,
}

impl Default for CameraCalibrationSolveConfig {
    fn default() -> Self {
        Self {
            min_views: 1,
            min_points_per_view: 4,
            estimate_skew: true,
            undistort_iters: 5,
            lens_model: LensModel::Pinhole,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct CameraCalibrationSolveResult {
    pub calibration: CameraCalibration,
    pub diagnostics: SolverDiagnostics,
    pub report: CalibrationOutputReport,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum CharucoHandoffBoundary {
    DetectorProducesCornersAndIds,
    ArucoOwnsMarkerDecode,
    CalibrationOwnsBoardGeometryAndPose,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum MapCoordinateKind {
    SourcePixel,
    NormalizedCamera,
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct UndistortMap {
    pub width: u32,
    pub height: u32,
    pub kind: MapCoordinateKind,
    pub points: Vec<Point2>,
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct StereoCameraModel {
    pub left: CameraCalibration,
    pub right: CameraCalibration,
    pub right_from_left: Se3Transform,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct FundamentalMatrix3 {
    pub m: [[f64; 3]; 3],
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct StereoSolvePlan {
    pub solve_stereo_calibration: bool,
    pub estimate_fundamental: bool,
    pub estimate_essential: bool,
    pub rectify: bool,
    pub disparity_to_depth: bool,
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct MultiCameraCalibrationPlan {
    pub owns_camera_to_camera_extrinsics: bool,
    pub hand_eye_deferred: bool,
    pub target_board_models_owned_here: bool,
    pub diagnostics_owned_here: bool,
}
