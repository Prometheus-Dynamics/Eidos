//! Calibration PnP: the pose of an object from its 2D-3D correspondences,
//! through the camera's lens model (pinhole Brown-Conrady or equidistant
//! fisheye).
//!
//! - `calibration.pnp_square`: a planar square of known edge (a tag's
//!   corners, in [`eidos_calibration::square_object_corners`] order) by IPPE,
//!   both poses refined, the better one reported with its ambiguity.
//! - `calibration.pnp`: any correspondences by P3P, EPnP or SQPnP (the
//!   non-robust solvers), refined.
//! - `calibration.pnp_ransac`: the same with outliers, `solvePnPRansac`'s
//!   sampling; `inliers` are the consensus set.
//! - `calibration.pnp_refine`: Levenberg-Marquardt refinement of a pose
//!   (from any of the above) against the pixels.
//!
//! Poses are `camera_from_object` (see [`PnpPose`]). Without a `camera`
//! (`eidos:camera_calibration`) nothing is solved: the output is not `valid`.
//! Corner counts that do not match, and object and image lists of unequal
//! length, are graph errors, not data.

use std::sync::Arc;

use daedalus::macros::node;
use daedalus::runtime::NodeError;
use daedalus::{DaedalusToValue, DaedalusTypeExpr, NodeConfig};
use eidos_calibration::{
    CalibrationStatus, PixelCoordinate, PnpMethod, PnpRansacConfig, PnpRansacResult,
    PnpRansacSample, PnpRefineConfig, PnpSolver, Point3, RobustLoss, Se3Transform, refine_pose_lm,
    solve_square_pnp,
};
use serde::{Deserialize, Serialize};

use crate::support::OutputPool;
use crate::types::{CameraCalibration, ImagePoints, ObjectPoints, PnpPose, Pose3};

/// The solver of `calibration.pnp`.
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    Hash,
    DaedalusTypeExpr,
    DaedalusToValue,
    Serialize,
    Deserialize,
)]
#[daedalus(type_key = "eidos:pnp_algorithm")]
pub enum PnpAlgorithm {
    /// Sequential quadratic programming: the global minimum of the
    /// object-space error, from three or more points.
    #[default]
    #[serde(rename = "sqpnp")]
    Sqpnp,
    /// EPnP, from four or more points.
    #[serde(rename = "epnp")]
    Epnp,
    /// P3P on the first three points, the rest choosing among its poses.
    #[serde(rename = "p3p")]
    P3p,
}

impl PnpAlgorithm {
    fn method(self) -> PnpMethod {
        match self {
            Self::Sqpnp => PnpMethod::Sqpnp,
            Self::Epnp => PnpMethod::Epnp,
            Self::P3p => PnpMethod::P3p,
        }
    }
}

/// The sample of `calibration.pnp_ransac`.
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    Hash,
    DaedalusTypeExpr,
    DaedalusToValue,
    Serialize,
    Deserialize,
)]
#[daedalus(type_key = "eidos:pnp_ransac_sample")]
pub enum RansacSample {
    /// Three points through P3P, each of its poses a hypothesis: the fewest
    /// draws at a given outlier ratio.
    #[default]
    #[serde(rename = "p3p")]
    P3p,
    /// `sample_points` points through EPnP, one hypothesis per sample:
    /// steadier under noise.
    #[serde(rename = "epnp")]
    Epnp,
}

/// `calibration.pnp_square`: the square's edge length and the refinement.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig, DaedalusToValue)]
pub struct SquarePnpConfig {
    #[port(
        default = 0.1,
        min = 0.000001,
        max = 1000.0,
        description = "Edge length of the square, in the unit the translation comes out in (metres by convention).",
        meta(step = 0.0001)
    )]
    pub side: f64,
    #[port(
        default = 20,
        min = 0,
        max = 1000,
        description = "Levenberg-Marquardt steps refining each IPPE pose in the distorted image; 0 keeps the IPPE poses."
    )]
    pub refine_iterations: u32,
}

impl Default for SquarePnpConfig {
    fn default() -> Self {
        Self {
            side: 0.1,
            refine_iterations: 20,
        }
    }
}

/// `calibration.pnp`: the algorithm and the refinement.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig, DaedalusToValue)]
pub struct PnpConfig {
    #[port(
        default = "sqpnp",
        description = "Solver: sqpnp (global minimum, three or more points), epnp or p3p (three points, the rest choosing among its poses)."
    )]
    pub algorithm: PnpAlgorithm,
    #[port(
        default = 20,
        min = 0,
        max = 1000,
        description = "Levenberg-Marquardt steps refining the solved pose in the distorted image; 0 keeps the solver's pose."
    )]
    pub refine_iterations: u32,
}

impl Default for PnpConfig {
    fn default() -> Self {
        Self {
            algorithm: PnpAlgorithm::Sqpnp,
            refine_iterations: 20,
        }
    }
}

/// `calibration.pnp_ransac`: the consensus search and the refinement of its
/// inliers.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig, DaedalusToValue)]
pub struct RansacPnpConfig {
    #[port(
        default = 8.0,
        min = 0.001,
        max = 1000.0,
        description = "Inlier threshold on a point's reprojection error in the distorted image, in pixels.",
        meta(step = 0.1)
    )]
    pub threshold_px: f64,
    #[port(
        default = 0.99,
        min = 0.000001,
        max = 0.999999,
        description = "Probability of drawing at least one outlier-free sample; the iteration count adapts to the best inlier ratio."
    )]
    pub confidence: f64,
    #[port(
        default = 100,
        min = 1,
        max = 1000000,
        description = "Most samples drawn."
    )]
    pub max_iterations: u32,
    #[port(
        default = 0,
        min = 0,
        max = 1000000000,
        description = "Seed of the sample generator: the same seed and input give the same pose."
    )]
    pub seed: u32,
    #[port(
        default = "p3p",
        description = "Sample: p3p (three points, minimal) or epnp (sample_points points through EPnP)."
    )]
    pub sample: RansacSample,
    #[port(
        default = 5,
        min = 4,
        max = 64,
        description = "Points per sample for the epnp sample."
    )]
    pub sample_points: u32,
    #[port(
        default = 20,
        min = 0,
        max = 1000,
        description = "Levenberg-Marquardt steps refining the pose on its inliers; 0 keeps the best sample's pose."
    )]
    pub refine_iterations: u32,
}

impl Default for RansacPnpConfig {
    fn default() -> Self {
        Self {
            threshold_px: 8.0,
            confidence: 0.99,
            max_iterations: 100,
            seed: 0,
            sample: RansacSample::P3p,
            sample_points: 5,
            refine_iterations: 20,
        }
    }
}

/// `calibration.pnp_refine`: the refinement's steps.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig, DaedalusToValue)]
pub struct PoseRefineConfig {
    #[port(
        default = 20,
        min = 0,
        max = 1000,
        description = "Levenberg-Marquardt steps against the pixels in the distorted image."
    )]
    pub refine_iterations: u32,
}

impl Default for PoseRefineConfig {
    fn default() -> Self {
        Self {
            refine_iterations: 20,
        }
    }
}

fn refine_config(iterations: u32) -> PnpRefineConfig {
    PnpRefineConfig {
        max_iterations: iterations,
        loss: RobustLoss::L2,
    }
}

/// The lens model a PnP node solves with: no camera is an uncalibrated one,
/// which every solver reports as no pose.
fn calibration_of(camera: Option<CameraCalibration>) -> eidos_calibration::CameraCalibration {
    camera.unwrap_or_default().calibration()
}

/// Copies `points` into `out` as the solvers' object points.
fn object_into(points: &ObjectPoints, out: &mut Vec<Point3>) {
    out.clear();
    out.extend(points.points.iter().map(|p| Point3 {
        x: p.x,
        y: p.y,
        z: p.z,
    }));
}

/// Copies `points` into `out` as the solvers' pixels.
fn pixels_into(points: &ImagePoints, out: &mut Vec<PixelCoordinate>) {
    out.clear();
    out.extend(
        points
            .points
            .iter()
            .map(|p| PixelCoordinate { u: p.x, v: p.y }),
    );
}

fn check_lengths(objects: usize, images: usize) -> Result<(), NodeError> {
    if objects == images {
        Ok(())
    } else {
        Err(NodeError::Handler(format!(
            "PnP needs one image point per object point ({objects} object points, {images} image points)"
        )))
    }
}

/// Sets `out`'s pose, error and validity from a solved pose, or to no pose.
/// The inliers are the caller's to set.
fn set_solved(out: &mut PnpPose, solved: Option<(Se3Transform, f64)>) {
    match solved {
        Some((pose, rms_px)) => {
            out.valid = true;
            out.pose = Pose3::from_se3(&pose);
            out.rms_px = rms_px;
            out.ambiguity = 0.0;
        }
        None => {
            out.valid = false;
            out.pose = Pose3::default();
            out.rms_px = 0.0;
            out.ambiguity = 0.0;
            out.inliers.clear();
        }
    }
}

/// Sets `out`'s inliers to the points `0..count`.
fn all_inliers(out: &mut PnpPose, count: usize) {
    out.inliers.clear();
    out.inliers.extend((0..count).map(|i| i as u32));
}

#[derive(Default)]
pub struct PnpState {
    solver: PnpSolver,
    objects: Vec<Point3>,
    pixels: Vec<PixelCoordinate>,
    ransac: PnpRansacResult,
    pose: OutputPool<PnpPose>,
}

/// The pose of a square of edge `side` from its four corners in pixels
/// (`solve_square_pnp`: IPPE, both poses refined, the better reported).
/// `pose.ambiguity` is the error ratio of the two poses: near 0 the choice
/// is certain, near 1 the corners fit both (a guess). `corners` must have
/// four points, in corner order: top-left, top-right, bottom-right,
/// bottom-left.
#[node(
    id = "calibration.pnp_square",
    summary = "Pose of a square of known edge from its four corners (IPPE, refined; pinhole or fisheye lens)",
    inputs("corners", "camera", config = SquarePnpConfig),
    outputs("pose"),
    state(PnpState),
    shareable
)]
pub fn pnp_square(
    corners: &ImagePoints,
    camera: Option<CameraCalibration>,
    config: SquarePnpConfig,
    state: &mut PnpState,
) -> Result<Arc<PnpPose>, NodeError> {
    let [a, b, c, d] = corners.points.as_slice() else {
        return Err(NodeError::Handler(format!(
            "a square has four corners, got {}",
            corners.points.len()
        )));
    };
    let corners = [a, b, c, d].map(|p| PixelCoordinate { u: p.x, v: p.y });
    let calibration = calibration_of(camera);
    let solved = solve_square_pnp(
        &corners,
        config.side,
        &calibration,
        refine_config(config.refine_iterations),
    );
    state.pose.fill(
        || Ok::<_, NodeError>(PnpPose::default()),
        |out| {
            set_solved(
                out,
                solved.map(|s| (s.best.camera_from_object, s.best.rms_px)),
            );
            all_inliers(out, if solved.is_some() { 4 } else { 0 });
            out.ambiguity = solved.map_or(0.0, |s| s.ambiguity);
            Ok::<(), NodeError>(())
        },
    )
}

/// The pose of `object_points` seen at `image_points` by `algorithm`, refined
/// (`PnpSolver::solve`). Every point is an inlier: nothing is rejected.
#[node(
    id = "calibration.pnp",
    summary = "Camera pose of 3D-2D point correspondences (SQPnP, EPnP or P3P, refined; pinhole or fisheye lens)",
    inputs("object_points", "image_points", "camera", config = PnpConfig),
    outputs("pose"),
    state(PnpState),
    shareable
)]
pub fn pnp(
    object_points: &ObjectPoints,
    image_points: &ImagePoints,
    camera: Option<CameraCalibration>,
    config: PnpConfig,
    state: &mut PnpState,
) -> Result<Arc<PnpPose>, NodeError> {
    check_lengths(object_points.points.len(), image_points.points.len())?;
    let PnpState {
        solver,
        objects,
        pixels,
        pose,
        ..
    } = state;
    object_into(object_points, objects);
    pixels_into(image_points, pixels);
    let calibration = calibration_of(camera);
    let solved = solver.solve(
        objects.as_slice(),
        pixels.as_slice(),
        &calibration,
        config.algorithm.method(),
        refine_config(config.refine_iterations),
    );
    let count = objects.len();
    pose.fill(
        || Ok::<_, NodeError>(PnpPose::default()),
        |out| {
            set_solved(out, solved.map(|s| (s.camera_from_object, s.rms_px)));
            all_inliers(out, if solved.is_some() { count } else { 0 });
            Ok::<(), NodeError>(())
        },
    )
}

/// The pose of `object_points` seen at `image_points` when some are wrong
/// (`solve_pnp_ransac`): `inliers` is the consensus set, `rms_px` its error.
/// Deterministic: the same seed and points give the same pose.
#[node(
    id = "calibration.pnp_ransac",
    summary = "Camera pose of 3D-2D point correspondences with outliers (RANSAC over P3P or EPnP samples, refined on the inliers)",
    inputs("object_points", "image_points", "camera", config = RansacPnpConfig),
    outputs("pose"),
    state(PnpState),
    shareable
)]
pub fn pnp_ransac(
    object_points: &ObjectPoints,
    image_points: &ImagePoints,
    camera: Option<CameraCalibration>,
    config: RansacPnpConfig,
    state: &mut PnpState,
) -> Result<Arc<PnpPose>, NodeError> {
    check_lengths(object_points.points.len(), image_points.points.len())?;
    let PnpState {
        solver,
        objects,
        pixels,
        ransac,
        pose,
    } = state;
    object_into(object_points, objects);
    pixels_into(image_points, pixels);
    let calibration = calibration_of(camera);
    let sample = match config.sample {
        RansacSample::P3p => PnpRansacSample::P3p,
        RansacSample::Epnp => PnpRansacSample::Epnp {
            points: config.sample_points as usize,
        },
    };
    let ransac_config = PnpRansacConfig {
        threshold_px: config.threshold_px,
        confidence: config.confidence,
        max_iterations: config.max_iterations as usize,
        seed: u64::from(config.seed),
        sample,
        refine: refine_config(config.refine_iterations),
    };
    // A degenerate input (too few points, no solution) is no pose, not an
    // error: the output says so.
    let found = solver
        .solve_ransac_into(
            objects.as_slice(),
            pixels.as_slice(),
            &calibration,
            ransac_config,
            ransac,
        )
        .is_ok();
    pose.fill(
        || Ok::<_, NodeError>(PnpPose::default()),
        |out| {
            if found {
                set_solved(out, Some((ransac.camera_from_object, ransac.rms_px)));
                out.inliers.clear();
                out.inliers.extend(ransac.inliers.iter().map(|&i| i as u32));
            } else {
                set_solved(out, None);
            }
            Ok::<(), NodeError>(())
        },
    )
}

/// Levenberg-Marquardt refinement of `pose` (`refine_pose_lm`) against the
/// pixels of `object_points` and `image_points`. The inliers of `pose` are
/// kept. When there is nothing to refine (`pose` is not `valid`, or there is
/// no camera) or the refinement finds no solution, the input pose is passed
/// through unchanged.
#[node(
    id = "calibration.pnp_refine",
    summary = "Refines a camera pose against the image points (Levenberg-Marquardt; pinhole or fisheye lens)",
    inputs("pose", "object_points", "image_points", "camera", config = PoseRefineConfig),
    outputs("pose"),
    state(PnpState),
    shareable
)]
pub fn pnp_refine(
    pose: &PnpPose,
    object_points: &ObjectPoints,
    image_points: &ImagePoints,
    camera: Option<CameraCalibration>,
    config: PoseRefineConfig,
    state: &mut PnpState,
) -> Result<Arc<PnpPose>, NodeError> {
    check_lengths(object_points.points.len(), image_points.points.len())?;
    let PnpState {
        objects,
        pixels,
        pose: out_pose,
        ..
    } = state;
    object_into(object_points, objects);
    pixels_into(image_points, pixels);
    let calibration = calibration_of(camera);
    // An uncalibrated camera has nothing to refine against: `refine_pose_lm`
    // would still return a pose, so it is not asked.
    let refined = if pose.valid && calibration.status() != CalibrationStatus::Uncalibrated {
        refine_pose_lm(
            objects.as_slice(),
            pixels.as_slice(),
            &calibration,
            pose.pose.to_se3(),
            refine_config(config.refine_iterations),
        )
    } else {
        None
    };
    out_pose.fill(
        || Ok::<_, NodeError>(PnpPose::default()),
        |out| {
            match refined {
                Some(refined) => {
                    set_solved(out, Some((refined.camera_from_object, refined.rms_px)));
                    out.inliers.clear();
                    out.inliers.extend_from_slice(&pose.inliers);
                }
                // No refinement (no valid input pose, or the solver found
                // none): the input pose comes out unchanged.
                None => out.clone_from(pose),
            }
            Ok::<(), NodeError>(())
        },
    )
}
