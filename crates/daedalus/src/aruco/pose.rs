//! Stage 6: tag poses and the field pose, through the calibration's lens
//! model (pinhole Brown-Conrady or equidistant fisheye).
//!
//! `aruco.pose` solves each detection on its own
//! (`TagPoseEstimator::apply_solutions_into`: both IPPE poses, refined in
//! the distorted image, with their errors and the ambiguity);
//! `aruco.field_pose` solves one camera pose from every detection of a
//! field layout (`FieldPoseEstimator`), and the robot's when the camera's
//! mount is configured.

use std::sync::Arc;

use daedalus::macros::node;
use daedalus::runtime::NodeError;
use daedalus::{DaedalusToValue, DaedalusTypeExpr, NodeConfig};
use eidos_aruco::{
    CameraCalibration, CameraExtrinsics, CameraIntrinsics, DistortionCoefficients, FieldPoseArgs,
    FieldPoseEstimator, LensModel, PnpRefineConfig, TagCornersArgs, TagPoseEstimator,
};
use eidos_calibration::{
    RodriguesVector, Se3Transform, Translation3, rodrigues_to_matrix, se3_compose,
};
use eidos_core::EidosError;
use serde::{Deserialize, Serialize};

use crate::support::{CachedStage, OutputPool, node_error};
use crate::types::{
    Detections, FieldLayout, FieldPose, RefinedCorners, TagPoseSolutions, TagPoses,
};

/// Lens model of a pose node's camera.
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
}

/// How the field pose node's mount pose is given.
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
#[daedalus(type_key = "eidos:camera_mount")]
pub enum Mount {
    /// No mount: no robot pose.
    #[default]
    #[serde(rename = "none")]
    None,
    /// The mount pose is the camera's optical frame (`x` right, `y` down,
    /// `z` forward) in the robot frame.
    #[serde(rename = "optical")]
    Optical,
    /// The mount pose is the camera's body frame (`x` forward along the
    /// optical axis, `y` left, `z` up) in the robot frame.
    #[serde(rename = "body")]
    Body,
}

/// A camera from the pose nodes' intrinsics, lens and coefficients.
#[allow(clippy::too_many_arguments)]
fn calibration(
    fx: f64,
    fy: f64,
    cx: f64,
    cy: f64,
    lens: Lens,
    k: [f64; 6],
    p: [f64; 2],
) -> CameraCalibration {
    CameraCalibration {
        intrinsics: CameraIntrinsics {
            fx,
            fy,
            cx,
            cy,
            skew: 0.0,
        },
        distortion: DistortionCoefficients {
            k1: k[0],
            k2: k[1],
            k3: k[2],
            k4: k[3],
            k5: k[4],
            k6: k[5],
            p1: p[0],
            p2: p[1],
        },
        undistort_iters: 5,
        lens_model: lens.lens_model(),
    }
}

/// Tag pose (`TagPoseEstimator`): the tag's edge length and the camera.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig, DaedalusToValue)]
pub struct PoseConfig {
    #[port(
        default = 0.1,
        min = 0.000001,
        max = 1000.0,
        description = "Edge length of the marker's black square, in metres."
    )]
    pub tag_size_m: f64,
    #[port(
        default = 0.0,
        min = 0.0,
        max = 1000000.0,
        description = "Focal length along x, in pixels; 0 (the default) is uncalibrated: no poses, status uncalibrated."
    )]
    pub fx: f64,
    #[port(
        default = 0.0,
        min = 0.0,
        max = 1000000.0,
        description = "Focal length along y, in pixels; 0 (the default) is uncalibrated."
    )]
    pub fy: f64,
    #[port(default = 0.0, description = "Principal point x, in pixels.")]
    pub cx: f64,
    #[port(default = 0.0, description = "Principal point y, in pixels.")]
    pub cy: f64,
    #[port(
        default = "pinhole",
        description = "Lens model: pinhole (Brown-Conrady) or fisheye (equidistant)."
    )]
    pub lens: Lens,
    #[port(
        default = 0.0,
        description = "Radial distortion k1 (both lens models)."
    )]
    pub k1: f64,
    #[port(
        default = 0.0,
        description = "Radial distortion k2 (both lens models)."
    )]
    pub k2: f64,
    #[port(
        default = 0.0,
        description = "Radial distortion k3 (both lens models)."
    )]
    pub k3: f64,
    #[port(
        default = 0.0,
        description = "Fisheye: the theta^8 coefficient k4. Pinhole: rational denominator k4."
    )]
    pub k4: f64,
    #[port(default = 0.0, description = "Pinhole rational denominator k5.")]
    pub k5: f64,
    #[port(default = 0.0, description = "Pinhole rational denominator k6.")]
    pub k6: f64,
    #[port(default = 0.0, description = "Pinhole tangential distortion p1.")]
    pub p1: f64,
    #[port(default = 0.0, description = "Pinhole tangential distortion p2.")]
    pub p2: f64,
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
            fx: 0.0,
            fy: 0.0,
            cx: 0.0,
            cy: 0.0,
            lens: Lens::Pinhole,
            k1: 0.0,
            k2: 0.0,
            k3: 0.0,
            k4: 0.0,
            k5: 0.0,
            k6: 0.0,
            p1: 0.0,
            p2: 0.0,
            refine_iterations: 20,
        }
    }
}

impl PoseConfig {
    /// The camera calibration.
    pub fn calibration(&self) -> CameraCalibration {
        calibration(
            self.fx,
            self.fy,
            self.cx,
            self.cy,
            self.lens,
            [self.k1, self.k2, self.k3, self.k4, self.k5, self.k6],
            [self.p1, self.p2],
        )
    }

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
/// through the camera's lens model: `solutions` (`eidos:tag_pose_solutions`)
/// has both IPPE poses, their reprojection errors and the ambiguity,
/// `poses` (`eidos:tag_poses`) the better pose of each. A detection whose
/// pose has no solution is left out of both. Without a calibration (`fx` or
/// `fy` 0, the defaults) nothing is solved: `solutions.status` is
/// `uncalibrated` and both outputs are empty.
#[node(
    id = "aruco.pose",
    summary = "ArUco/AprilTag tag pose (pinhole or fisheye lens) from refined or decoded corners",
    inputs("detections", "refined_corners", config = PoseConfig),
    outputs("poses", "solutions"),
    state(PoseState)
)]
pub fn pose(
    detections: &Detections,
    refined_corners: Option<&RefinedCorners>,
    config: PoseConfig,
    state: &mut PoseState,
) -> Result<(Arc<TagPoses>, Arc<TagPoseSolutions>), NodeError> {
    let PoseState {
        stage,
        poses,
        solutions,
    } = state;
    let estimator = stage.get(config, PoseConfig::estimator);
    let calibration = config.calibration();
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
                )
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

/// Field pose (`FieldPoseEstimator`): the camera, the solver's parameters
/// and the camera's mount on the robot.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig, DaedalusToValue)]
pub struct FieldPoseConfig {
    #[port(
        default = 0.0,
        min = 0.0,
        max = 1000000.0,
        description = "Focal length along x, in pixels; 0 (the default) is uncalibrated: no poses, status uncalibrated."
    )]
    pub fx: f64,
    #[port(
        default = 0.0,
        min = 0.0,
        max = 1000000.0,
        description = "Focal length along y, in pixels; 0 (the default) is uncalibrated."
    )]
    pub fy: f64,
    #[port(default = 0.0, description = "Principal point x, in pixels.")]
    pub cx: f64,
    #[port(default = 0.0, description = "Principal point y, in pixels.")]
    pub cy: f64,
    #[port(
        default = "pinhole",
        description = "Lens model: pinhole (Brown-Conrady) or fisheye (equidistant)."
    )]
    pub lens: Lens,
    #[port(
        default = 0.0,
        description = "Radial distortion k1 (both lens models)."
    )]
    pub k1: f64,
    #[port(
        default = 0.0,
        description = "Radial distortion k2 (both lens models)."
    )]
    pub k2: f64,
    #[port(
        default = 0.0,
        description = "Radial distortion k3 (both lens models)."
    )]
    pub k3: f64,
    #[port(
        default = 0.0,
        description = "Fisheye: the theta^8 coefficient k4. Pinhole: rational denominator k4."
    )]
    pub k4: f64,
    #[port(default = 0.0, description = "Pinhole rational denominator k5.")]
    pub k5: f64,
    #[port(default = 0.0, description = "Pinhole rational denominator k6.")]
    pub k6: f64,
    #[port(default = 0.0, description = "Pinhole tangential distortion p1.")]
    pub p1: f64,
    #[port(default = 0.0, description = "Pinhole tangential distortion p2.")]
    pub p2: f64,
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
    #[port(
        default = "none",
        description = "Camera mount on the robot: none (no robot pose), optical (the mount pose is the optical frame's) or body (x forward, y left, z up)."
    )]
    pub mount: Mount,
    #[port(
        default = 0.0,
        description = "Camera position in the robot frame, x, in metres."
    )]
    pub mount_x: f64,
    #[port(
        default = 0.0,
        description = "Camera position in the robot frame, y, in metres."
    )]
    pub mount_y: f64,
    #[port(
        default = 0.0,
        description = "Camera position in the robot frame, z, in metres."
    )]
    pub mount_z: f64,
    #[port(
        default = 0.0,
        description = "Camera frame roll about the robot's x axis, in radians (applied first)."
    )]
    pub mount_roll: f64,
    #[port(
        default = 0.0,
        description = "Camera frame pitch about the robot's y axis, in radians."
    )]
    pub mount_pitch: f64,
    #[port(
        default = 0.0,
        description = "Camera frame yaw about the robot's z axis, in radians (applied last)."
    )]
    pub mount_yaw: f64,
}

impl Default for FieldPoseConfig {
    fn default() -> Self {
        Self {
            fx: 0.0,
            fy: 0.0,
            cx: 0.0,
            cy: 0.0,
            lens: Lens::Pinhole,
            k1: 0.0,
            k2: 0.0,
            k3: 0.0,
            k4: 0.0,
            k5: 0.0,
            k6: 0.0,
            p1: 0.0,
            p2: 0.0,
            tag_refine_iterations: 20,
            joint_iterations: 30,
            huber_delta_px: 2.0,
            inlier_threshold_px: 4.0,
            min_inlier_tags: 1,
            mount: Mount::None,
            mount_x: 0.0,
            mount_y: 0.0,
            mount_z: 0.0,
            mount_roll: 0.0,
            mount_pitch: 0.0,
            mount_yaw: 0.0,
        }
    }
}

impl FieldPoseConfig {
    /// The camera calibration.
    pub fn calibration(&self) -> CameraCalibration {
        calibration(
            self.fx,
            self.fy,
            self.cx,
            self.cy,
            self.lens,
            [self.k1, self.k2, self.k3, self.k4, self.k5, self.k6],
            [self.p1, self.p2],
        )
    }

    /// The solver's parameters.
    pub fn solver_config(&self) -> eidos_aruco::FieldPoseConfig {
        eidos_aruco::FieldPoseConfig {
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

    /// The camera's mount, `None` without one. The mount rotation is
    /// `Rz(yaw) * Ry(pitch) * Rx(roll)`.
    pub fn extrinsics(&self) -> Option<CameraExtrinsics> {
        let axis = |x: f64, y: f64, z: f64| rodrigues_to_matrix(RodriguesVector { x, y, z });
        let rotation = |rotation| Se3Transform {
            rotation,
            translation: Translation3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        };
        let mut pose = se3_compose(
            rotation(axis(0.0, 0.0, self.mount_yaw)),
            se3_compose(
                rotation(axis(0.0, self.mount_pitch, 0.0)),
                rotation(axis(self.mount_roll, 0.0, 0.0)),
            ),
        );
        pose.translation = Translation3 {
            x: self.mount_x,
            y: self.mount_y,
            z: self.mount_z,
        };
        match self.mount {
            Mount::None => None,
            Mount::Optical => Some(CameraExtrinsics::new(pose)),
            Mount::Body => Some(CameraExtrinsics::from_body_pose(pose)),
        }
    }
}

/// The stage built for one layout and configuration.
struct BuiltFieldPose {
    layout: FieldLayout,
    config: FieldPoseConfig,
    estimator: FieldPoseEstimator,
}

#[derive(Default)]
pub struct FieldPoseState {
    built: Option<BuiltFieldPose>,
    outputs: OutputPool<FieldPose>,
}

/// Solves one camera pose in the field from every detection whose id the
/// `layout` (`eidos:field_layout`) places, through the camera's lens model,
/// from the refined corners when `refined_corners` is connected: per-tag
/// poses, outlier tags, the camera in the field and, with a `mount`, the
/// robot in the field (`eidos:field_pose`). The stage is rebuilt only when
/// the layout or the config changes. Without a calibration (`fx` or `fy`
/// 0, the defaults) nothing is solved: `field_pose.status` is
/// `uncalibrated` and `valid` false.
#[node(
    id = "aruco.field_pose",
    summary = "Camera and robot pose in a field of ArUco/AprilTag tags (pinhole or fisheye lens)",
    inputs("detections", "refined_corners", "layout", config = FieldPoseConfig),
    outputs("field_pose"),
    state(FieldPoseState)
)]
pub fn field_pose(
    detections: &Detections,
    refined_corners: Option<&RefinedCorners>,
    layout: &FieldLayout,
    config: FieldPoseConfig,
    state: &mut FieldPoseState,
) -> Result<Arc<FieldPose>, NodeError> {
    let FieldPoseState { built, outputs } = state;
    let stale = built
        .as_ref()
        .is_none_or(|built| built.config != config || built.layout != *layout);
    if stale {
        let layout = layout.clone();
        let estimator = FieldPoseEstimator::new(layout.to_layout(), config.solver_config());
        *built = Some(BuiltFieldPose {
            layout,
            config,
            estimator,
        });
    }
    let Some(built) = built.as_mut() else {
        return Err(NodeError::Handler("field pose stage missing".to_owned()));
    };
    let calibration = config.calibration();
    let extrinsics = config.extrinsics();
    outputs
        .fill(
            || Ok(FieldPose::default()),
            |out| {
                built.estimator.apply_into(
                    FieldPoseArgs {
                        tags: TagCornersArgs {
                            detections: &detections.detections,
                            corners: refined_corners.map(|refined| &refined.corners),
                            calibration: &calibration,
                        },
                        extrinsics: extrinsics.as_ref(),
                    },
                    &mut out.pose,
                )
            },
        )
        .map_err(node_error)
}
