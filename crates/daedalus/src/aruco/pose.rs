//! Stage 6: tag poses and the multi-tag camera pose, through the camera's
//! lens model (pinhole Brown-Conrady or equidistant fisheye).
//!
//! `aruco.pose` solves each detection on its own
//! (`TagPoseEstimator::apply_solutions_into`: both IPPE poses, refined in
//! the distorted image, with their errors and the ambiguity);
//! `aruco.multi_tag_pose` solves one camera pose in the caller's reference
//! frame from every detection of a known tag (`MultiTagPoseEstimator`), and
//! the rig's pose when the camera's extrinsics are given.
//!
//! The camera comes in as one structured value on the `camera` input
//! (`eidos:camera_calibration`, [`CameraCalibration`]), the extrinsics on
//! `extrinsics` (`eidos:camera_extrinsics`, [`CameraExtrinsics`]); both are
//! optional inputs (taken by value: they are `Copy`, so a graph constant
//! or a held host input costs a copy, not an allocation), connected to a
//! host input or given as graph constants.
//! Without a camera the nodes solve nothing and report `uncalibrated`.

use std::sync::Arc;

use daedalus::macros::node;
use daedalus::runtime::NodeError;
use daedalus::{DaedalusToValue, DaedalusTypeExpr, NodeConfig};
use eidos_aruco::{
    CalibrationStatus, LensModel, MultiTagPoseArgs, MultiTagPoseEstimator, PnpRefineConfig,
    TagCornersArgs, TagPoseEstimator,
};
use eidos_core::EidosError;
use serde::{Deserialize, Serialize};

use crate::support::{CachedStage, OutputPool, node_error};
use crate::types::{
    CameraCalibration, CameraExtrinsics, Detections, KnownTagPoses, MultiTagPose, RefinedCorners,
    TagPoseSolutions, TagPoses,
};

/// Lens model of a [`CameraCalibration`].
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
#[daedalus(type_key = "eidos:lens_model")]
pub enum Lens {
    /// Brown-Conrady: radial `k1`, `k2`, `k3` over `k4`, `k5`, `k6`
    /// (OpenCV's rational model), tangential `p1`, `p2`.
    #[default]
    #[serde(rename = "pinhole")]
    Pinhole,
    /// Equidistant fisheye (`cv::fisheye`): `k1` to `k4`.
    #[serde(rename = "fisheye")]
    Fisheye,
}

impl Lens {
    pub fn lens_model(self) -> LensModel {
        match self {
            Self::Pinhole => LensModel::Pinhole,
            Self::Fisheye => LensModel::Fisheye,
        }
    }

    /// `"pinhole"` or `"fisheye"`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Pinhole => "pinhole",
            Self::Fisheye => "fisheye",
        }
    }
}

/// The calibration a pose node solves with for `detections`, and the
/// status it reports when it cannot use the camera: none given
/// (uncalibrated, which the solvers report on their own), or a camera for
/// another image size.
fn resolve_camera(
    camera: Option<CameraCalibration>,
    detections: &Detections,
) -> (eidos_aruco::CameraCalibration, Option<CalibrationStatus>) {
    let camera = camera.unwrap_or_default();
    match camera.status_for(detections.frame_width, detections.frame_height) {
        CalibrationStatus::ImageSizeMismatch => (
            // An uncalibrated camera: the solvers solve nothing.
            CameraCalibration::default().calibration(),
            Some(CalibrationStatus::ImageSizeMismatch),
        ),
        _ => (camera.calibration(), None),
    }
}

/// Tag pose (`TagPoseEstimator`): the tag's edge length and the pose
/// refinement. The camera is the `camera` input.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig, DaedalusToValue)]
pub struct PoseConfig {
    #[port(
        default = 0.1,
        min = 0.000001,
        max = 1000.0,
        description = "Edge length of the marker's black square, in the unit the translations come out in (metres by convention)."
    )]
    pub tag_size_m: f64,
    #[port(
        default = 20,
        min = 0,
        max = 1000,
        description = "Levenberg-Marquardt steps refining each pose in the distorted image; 0 keeps the IPPE poses."
    )]
    pub refine_iterations: u32,
}

impl Default for PoseConfig {
    fn default() -> Self {
        Self {
            tag_size_m: 0.1,
            refine_iterations: 20,
        }
    }
}

impl PoseConfig {
    /// The pose refinement.
    pub fn refine(&self) -> PnpRefineConfig {
        PnpRefineConfig {
            max_iterations: self.refine_iterations,
            ..PnpRefineConfig::default()
        }
    }

    /// The stage this node runs.
    pub fn estimator(&self) -> TagPoseEstimator {
        TagPoseEstimator::new(self.tag_size_m as f32).with_refine(self.refine())
    }
}

#[derive(Default)]
pub struct PoseState {
    stage: CachedStage<PoseConfig, TagPoseEstimator>,
    poses: OutputPool<TagPoses>,
    solutions: OutputPool<TagPoseSolutions>,
}

/// Estimates each detection's pose from its refined corners when
/// `refined_corners` is connected, else from the decoded integer corners,
/// through the `camera`'s lens model: `solutions`
/// (`eidos:tag_pose_solutions`) has both IPPE poses, their reprojection
/// errors and the ambiguity, `poses` (`eidos:tag_poses`) the better pose of
/// each. A detection whose pose has no solution is left out of both.
/// Without a `camera` nothing is solved: `solutions.status` is
/// `uncalibrated` (`image_size_mismatch` for a camera of another image
/// size) and both outputs are empty.
#[node(
    id = "aruco.pose",
    summary = "ArUco/AprilTag tag pose (pinhole or fisheye lens) from refined or decoded corners",
    inputs("detections", "refined_corners", "camera", config = PoseConfig),
    outputs("poses", "solutions"),
    state(PoseState),
    shareable
)]
pub fn pose(
    detections: &Detections,
    refined_corners: Option<&RefinedCorners>,
    camera: Option<CameraCalibration>,
    config: PoseConfig,
    state: &mut PoseState,
) -> Result<(Arc<TagPoses>, Arc<TagPoseSolutions>), NodeError> {
    let PoseState {
        stage,
        poses,
        solutions,
    } = state;
    let estimator = stage.get(config, PoseConfig::estimator);
    let (calibration, status) = resolve_camera(camera, detections);
    let solutions = solutions
        .fill(
            || Ok(TagPoseSolutions::default()),
            |out| {
                estimator.apply_solutions_into(
                    TagCornersArgs {
                        detections: &detections.detections,
                        corners: refined_corners.map(|refined| &refined.corners),
                        calibration: &calibration,
                    },
                    &mut out.solutions,
                )?;
                if let Some(status) = status {
                    out.solutions.status = status;
                }
                Ok::<(), EidosError>(())
            },
        )
        .map_err(node_error)?;
    let poses = poses
        .fill(
            || Ok(TagPoses::default()),
            |out| {
                out.poses.items.clear();
                out.poses
                    .items
                    .extend(solutions.solutions.items.iter().map(|s| s.tag_pose()));
                Ok::<(), EidosError>(())
            },
        )
        .map_err(node_error)?;
    Ok((poses, solutions))
}

/// Multi-tag pose (`MultiTagPoseEstimator`): the solver's parameters. The
/// camera, its extrinsics and the known tags are inputs.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig, DaedalusToValue)]
pub struct MultiTagPoseConfig {
    #[port(
        default = 20,
        min = 0,
        max = 1000,
        description = "Levenberg-Marquardt steps refining each tag's own pose."
    )]
    pub tag_refine_iterations: u32,
    #[port(
        default = 30,
        min = 0,
        max = 1000,
        description = "Levenberg-Marquardt steps of each joint refinement over all tags."
    )]
    pub joint_iterations: u32,
    #[port(
        default = 2.0,
        min = 0.001,
        max = 1000.0,
        description = "Huber threshold of the joint refinement, in pixels."
    )]
    pub huber_delta_px: f64,
    #[port(
        default = 4.0,
        min = 0.001,
        max = 1000.0,
        description = "A tag whose corners the joint pose misses by more than this root mean square, in pixels, is an outlier."
    )]
    pub inlier_threshold_px: f64,
    #[port(
        default = 1,
        min = 1,
        max = 1000,
        description = "Fewest inlier tags of a valid pose."
    )]
    pub min_inlier_tags: u32,
}

impl Default for MultiTagPoseConfig {
    fn default() -> Self {
        Self {
            tag_refine_iterations: 20,
            joint_iterations: 30,
            huber_delta_px: 2.0,
            inlier_threshold_px: 4.0,
            min_inlier_tags: 1,
        }
    }
}

impl MultiTagPoseConfig {
    /// The solver's parameters.
    pub fn solver_config(&self) -> eidos_aruco::MultiTagPoseConfig {
        eidos_aruco::MultiTagPoseConfig {
            tag_refine: PnpRefineConfig {
                max_iterations: self.tag_refine_iterations,
                ..PnpRefineConfig::default()
            },
            max_iterations: self.joint_iterations,
            huber_delta_px: self.huber_delta_px,
            inlier_threshold_px: self.inlier_threshold_px,
            min_inlier_tags: self.min_inlier_tags,
        }
    }
}

/// The stage built for one set of known tags and configuration.
struct BuiltMultiTagPose {
    known_tags: KnownTagPoses,
    config: MultiTagPoseConfig,
    estimator: MultiTagPoseEstimator,
}

#[derive(Default)]
pub struct MultiTagPoseState {
    built: Option<BuiltMultiTagPose>,
    outputs: OutputPool<MultiTagPose>,
}

/// Solves one camera pose in the reference frame of `known_tags`
/// (`eidos:known_tag_poses`) from every detection of a known tag, through
/// the `camera`'s lens model, from the refined corners when
/// `refined_corners` is connected: per-tag poses, outlier tags, the camera
/// in the reference frame and, with `extrinsics`, the rig in the reference
/// frame (`camera_pose`, `eidos:multi_tag_pose`). The stage is rebuilt
/// only when the known tags or the config change. Without a `camera`
/// nothing is solved: `camera_pose.status` is `uncalibrated`
/// (`image_size_mismatch` for a camera of another image size) and `valid`
/// false.
#[node(
    id = "aruco.multi_tag_pose",
    summary = "Camera pose in the reference frame of known ArUco/AprilTag tag poses (pinhole or fisheye lens)",
    inputs(
        "detections",
        "refined_corners",
        "known_tags",
        "camera",
        "extrinsics",
        config = MultiTagPoseConfig
    ),
    outputs("camera_pose"),
    state(MultiTagPoseState),
    shareable
)]
pub fn multi_tag_pose(
    detections: &Detections,
    refined_corners: Option<&RefinedCorners>,
    known_tags: &KnownTagPoses,
    camera: Option<CameraCalibration>,
    extrinsics: Option<CameraExtrinsics>,
    config: MultiTagPoseConfig,
    state: &mut MultiTagPoseState,
) -> Result<Arc<MultiTagPose>, NodeError> {
    let MultiTagPoseState { built, outputs } = state;
    let stale = built
        .as_ref()
        .is_none_or(|built| built.config != config || built.known_tags != *known_tags);
    if stale {
        let known_tags = known_tags.clone();
        let estimator =
            MultiTagPoseEstimator::new(known_tags.to_known_tags(), config.solver_config());
        *built = Some(BuiltMultiTagPose {
            known_tags,
            config,
            estimator,
        });
    }
    let Some(built) = built.as_mut() else {
        return Err(NodeError::Handler(
            "multi-tag pose stage missing".to_owned(),
        ));
    };
    let (calibration, status) = resolve_camera(camera, detections);
    let extrinsics = extrinsics.map(|extrinsics| extrinsics.extrinsics());
    outputs
        .fill(
            || Ok(MultiTagPose::default()),
            |out| {
                built.estimator.apply_into(
                    MultiTagPoseArgs {
                        tags: TagCornersArgs {
                            detections: &detections.detections,
                            corners: refined_corners.map(|refined| &refined.corners),
                            calibration: &calibration,
                        },
                        extrinsics: extrinsics.as_ref(),
                    },
                    &mut out.pose,
                )?;
                if let Some(status) = status {
                    out.pose.status = status;
                }
                Ok::<(), EidosError>(())
            },
        )
        .map_err(node_error)
}
