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

/// 1-sigma uncertainty of the calibration's parameters, in the units of
/// [`CameraIntrinsics`] (pixels for the focal lengths and principal point,
/// the distortion coefficients as they are). A calibration fit supplies these
/// ([`crate::CameraCalibrationFit::intrinsics_sigma`]), or
/// [`IntrinsicsSigma::estimated`] gives the defaults of an estimated
/// calibration.
///
/// The parameters are, in this order: `fx`, `fy`, `cx`, `cy`, then the
/// distortion coefficients `k1` to `k6`, `p1`, `p2` (the fields of
/// [`DistortionCoefficients`]; the lens model uses some of them). With
/// `covariance` set, it is the full 12 x 12 covariance of those parameters
/// (their correlations included) and the diagonal sigmas are ignored.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IntrinsicsSigma {
    pub fx: f64,
    pub fy: f64,
    pub cx: f64,
    pub cy: f64,
    /// `k1`, `k2`, `k3`, `k4`, `k5`, `k6`, `p1`, `p2`.
    pub distortion: [f64; 8],
    /// The full covariance of the 12 parameters in the order above, when it
    /// is known.
    pub covariance: Option<[[f64; 12]; 12]>,
}

/// The number of parameters of [`IntrinsicsSigma`].
pub const INTRINSIC_PARAMETERS: usize = 12;

impl IntrinsicsSigma {
    /// No calibration error: the calibration is known exactly.
    pub fn known() -> Self {
        Self {
            fx: 0.0,
            fy: 0.0,
            cx: 0.0,
            cy: 0.0,
            distortion: [0.0; 8],
            covariance: None,
        }
    }

    /// The sigmas of a calibration estimated from the tags: focal lengths 2%
    /// of the focal length, principal point 40 px, each radial coefficient
    /// 0.04 and each tangential one 0.002. These are the spread a
    /// self-calibration from a few hundred views of one fisheye camera
    /// leaves: the synthetic room's self-calibration (250 views) was 36 px off
    /// in `cx` and 2% off in the focal length. The fisheye model uses only
    /// `k1` to `k4`, so its defaults are the same as before the tangential
    /// terms were included.
    pub fn estimated(calibration: &CameraCalibration) -> Self {
        let i = calibration.intrinsics;
        Self {
            fx: 0.02 * i.fx.abs(),
            fy: 0.02 * i.fy.abs(),
            cx: 40.0,
            cy: 40.0,
            distortion: [0.04, 0.04, 0.04, 0.04, 0.04, 0.04, 0.002, 0.002],
            covariance: None,
        }
    }

    /// The full covariance of the 12 parameters: `covariance` when given,
    /// else the diagonal of the sigmas.
    pub fn covariance_matrix(&self) -> [[f64; 12]; 12] {
        if let Some(covariance) = self.covariance {
            return covariance;
        }
        let mut out = [[0.0f64; 12]; 12];
        let sigmas = [
            self.fx,
            self.fy,
            self.cx,
            self.cy,
            self.distortion[0],
            self.distortion[1],
            self.distortion[2],
            self.distortion[3],
            self.distortion[4],
            self.distortion[5],
            self.distortion[6],
            self.distortion[7],
        ];
        for (k, sigma) in sigmas.iter().enumerate() {
            out[k][k] = sigma * sigma;
        }
        out
    }

    /// The sigmas of a calibration whose parameters are known to the given
    /// standard deviations, in the order of `lens`'s distortion coefficients
    /// (see [`distortion_order`]): `distortion` lists one per coefficient of
    /// that model. With `covariance` (the `4 + distortion.len()` square,
    /// row-major, in the order `fx`, `fy`, `cx`, `cy`, then `distortion`), the
    /// full covariance is used and the diagonal of `fx`... is taken from it.
    /// `None` when `covariance` has the wrong size.
    pub fn from_fit(
        lens: LensModel,
        fx: f64,
        fy: f64,
        cx: f64,
        cy: f64,
        distortion: &[f64],
        covariance: Option<&[f64]>,
    ) -> Option<Self> {
        let order = distortion_order(lens);
        if distortion.len() != order.len() {
            return None;
        }
        let mut sigma = Self {
            fx,
            fy,
            cx,
            cy,
            distortion: [0.0; 8],
            covariance: None,
        };
        for (position, &value) in distortion.iter().enumerate() {
            sigma.distortion[order[position] - 4] = value;
        }
        if let Some(values) = covariance {
            let n = 4 + distortion.len();
            if values.len() != n * n {
                return None;
            }
            // Fit position to the 12-parameter index.
            let index = |position: usize| {
                if position < 4 {
                    position
                } else {
                    order[position - 4]
                }
            };
            let mut full = [[0.0f64; 12]; 12];
            for a in 0..n {
                for b in 0..n {
                    full[index(a)][index(b)] = values[a * n + b];
                }
            }
            sigma.covariance = Some(full);
        }
        Some(sigma)
    }
}

/// Where each distortion coefficient of `lens` sits in
/// [`IntrinsicsSigma`]'s parameter order (as index into its 12 parameters, 4
/// to 11). These are the coefficients `calibrate_camera` fits, in its order:
/// pinhole `k1`, `k2`, `p1`, `p2`, `k3`; fisheye `k1` to `k4`.
pub fn distortion_order(lens: LensModel) -> &'static [usize] {
    match lens {
        // k1, k2, p1, p2, k3
        LensModel::Pinhole => &[4, 5, 10, 11, 6],
        LensModel::Fisheye => &[4, 5, 6, 7],
    }
}

/// Moves intrinsic parameter `param` (in [`IntrinsicsSigma`]'s order, 0 to
/// 11) of `calibration` by `delta`.
pub fn shift_intrinsic_parameter(
    calibration: &CameraCalibration,
    param: usize,
    delta: f64,
) -> CameraCalibration {
    let mut c = *calibration;
    match param {
        0 => c.intrinsics.fx += delta,
        1 => c.intrinsics.fy += delta,
        2 => c.intrinsics.cx += delta,
        3 => c.intrinsics.cy += delta,
        4 => c.distortion.k1 += delta,
        5 => c.distortion.k2 += delta,
        6 => c.distortion.k3 += delta,
        7 => c.distortion.k4 += delta,
        8 => c.distortion.k5 += delta,
        9 => c.distortion.k6 += delta,
        10 => c.distortion.p1 += delta,
        _ => c.distortion.p2 += delta,
    }
    c
}

/// The finite-difference step of intrinsic parameter `param`: half a pixel
/// for the focal lengths and principal point, 1e-4 for a coefficient.
pub fn intrinsic_step(param: usize) -> f64 {
    if param < 4 { 0.5 } else { 1e-4 }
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
    /// A view or setting names a camera the problem does not have.
    CameraOutOfRange {
        camera: usize,
        cameras: usize,
    },
    /// No chain of shared target views links this camera to the reference
    /// camera, so its pose on the rig is unknown.
    UnconnectedCamera {
        camera: usize,
    },
    /// A camera prior whose sigmas are not positive and finite, or whose
    /// values are not finite (see [`crate::CameraPrior`]).
    InvalidPrior,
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

/// A similarity transform `a_from_b`: a point `p` of frame `b` is
/// `scale * R p + t` in frame `a`. `scale` is positive; a rigid pose is the
/// same transform with `scale == 1` (see `sim3_from_se3`).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Sim3Transform {
    pub rotation: RotationMatrix3,
    pub translation: Translation3,
    pub scale: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum RobustLoss {
    L2,
    Huber {
        delta: f64,
    },
    Cauchy {
        c: f64,
    },
    /// Tukey's biweight: residuals longer than `c` get no weight at all.
    /// It is not convex, so it needs a start near the solution.
    Tukey {
        c: f64,
    },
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
pub struct StereoCameraModel {
    pub left: CameraCalibration,
    pub right: CameraCalibration,
    pub right_from_left: Se3Transform,
}

/// A fundamental matrix: `x_right^T F x_left = 0` for undistorted pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct FundamentalMatrix3 {
    pub m: [[f64; 3]; 3],
}

/// An essential matrix: `y_right^T E y_left = 0` for normalised rays.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct EssentialMatrix3 {
    pub m: [[f64; 3]; 3],
}

/// The product of two 3x3 matrices, summed in the order `k = 0, 1, 2`.
pub(crate) fn mat3_mul(a: [[f64; 3]; 3], b: [[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let mut out = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            for k in 0..3 {
                out[i][j] += a[i][k] * b[k][j];
            }
        }
    }
    out
}
