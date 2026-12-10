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

use daedalus::prelude::{NodeConfig, Type, node};
use daedalus_cpu_author::{Ctx, Fault, Timed};
use daedalus_types::{Code, Error as TypeError, FromLiteral, Literal};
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
///
/// `Unknown` is for a camera whose lens is not known. Such a camera is not
/// calibrated, even with `fx` and `fy` set ([`CameraCalibration::is_calibrated`]
/// is false): the pose nodes solve nothing, and a self-calibration takes no
/// hint from it and chooses the lens from the views (`mapping.live_map`'s
/// `lens_model` `auto`). [`Lens::lens_model`] reads it as pinhole, a
/// low-level fallback only, never used to solve an unknown-lens camera.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Type, Serialize, Deserialize)]
#[type_key("eidos:lens_model")]
pub enum Lens {
    /// Brown-Conrady: radial `k1`, `k2`, `k3` over `k4`, `k5`, `k6`
    /// (OpenCV's rational model), tangential `p1`, `p2`.
    #[default]
    #[serde(rename = "pinhole")]
    Pinhole,
    /// Equidistant fisheye (`cv::fisheye`): `k1` to `k4`.
    #[serde(rename = "fisheye")]
    Fisheye,
    /// The lens is not known: the camera is not calibrated (see the type's
    /// docs). Its [`lens_model`](Lens::lens_model) is pinhole, a low-level
    /// fallback only.
    #[serde(rename = "unknown")]
    Unknown,
}

impl FromLiteral for Lens {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        let name = match value {
            Literal::Str(s) | Literal::Enum(s, None) => *s,
            _ => {
                return Err(TypeError::new(
                    Code::InvalidLiteral,
                    "expected \"pinhole\", \"fisheye\", or \"unknown\"",
                ));
            }
        };
        match name.to_ascii_lowercase().as_str() {
            "pinhole" => Ok(Self::Pinhole),
            "fisheye" => Ok(Self::Fisheye),
            "unknown" => Ok(Self::Unknown),
            _ => Err(TypeError::new(Code::InvalidLiteral, "unknown Lens variant")),
        }
    }
}

impl Lens {
    /// The model the solvers use. `Unknown` maps to pinhole, a low-level
    /// fallback: a camera with an unknown lens is not calibrated, so the
    /// solvers do not use its model.
    pub fn lens_model(self) -> LensModel {
        match self {
            Self::Pinhole | Self::Unknown => LensModel::Pinhole,
            Self::Fisheye => LensModel::Fisheye,
        }
    }

    /// `"pinhole"`, `"fisheye"` or `"unknown"`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Pinhole => "pinhole",
            Self::Fisheye => "fisheye",
            Self::Unknown => "unknown",
        }
    }
}

/// Where the pose nodes' covariance takes the calibration's uncertainty
/// from: the `camera` input's `uncertainty` (`from_calibration`, the default;
/// an absent uncertainty is estimated), or the node's override: `estimated`,
/// `known`, or `custom` with the sigmas the node's `focal_sigma_px`,
/// `principal_sigma_px` and `distortion_sigma` give.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Type, Serialize, Deserialize)]
#[type_key("eidos:calibration_uncertainty")]
pub enum CalibrationUncertainty {
    /// The camera's `uncertainty` (`eidos:camera_calibration`); estimated when
    /// it has none.
    #[default]
    #[serde(rename = "from_calibration")]
    FromCalibration,
    /// The sigmas of an estimated calibration, whatever the camera says.
    #[serde(rename = "estimated")]
    Estimated,
    /// The calibration is exact, whatever the camera says.
    #[serde(rename = "known")]
    Known,
    /// The sigmas of the node's `focal_sigma_px`, `principal_sigma_px` and
    /// `distortion_sigma`.
    #[serde(rename = "custom")]
    Custom,
}

impl FromLiteral for CalibrationUncertainty {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        let name = match value {
            Literal::Str(s) | Literal::Enum(s, None) => *s,
            _ => {
                return Err(TypeError::new(
                    Code::InvalidLiteral,
                    "expected \"from_calibration\", \"estimated\", \"known\", or \"custom\"",
                ));
            }
        };
        match name.to_ascii_lowercase().as_str() {
            "from_calibration" | "fromcalibration" => Ok(Self::FromCalibration),
            "estimated" => Ok(Self::Estimated),
            "known" => Ok(Self::Known),
            "custom" => Ok(Self::Custom),
            _ => Err(TypeError::new(
                Code::InvalidLiteral,
                "unknown CalibrationUncertainty variant",
            )),
        }
    }
}

/// A library covariance (rotation left, translation additive) as the output
/// convention: a left perturbation in the pose's target frame, for the pose
/// `pose` (see [`eidos_aruco::left_perturbation_covariance`]).
fn left_in_target(
    covariance: eidos_aruco::PoseCovarianceMatrix,
    pose: eidos_calibration::Se3Transform,
) -> eidos_aruco::PoseCovarianceMatrix {
    let t = pose.translation;
    eidos_aruco::left_perturbation_covariance(&covariance, [t.x, t.y, t.z])
}

/// The covariance's intrinsics uncertainty for a pose node: the node's
/// override, or the camera's own (see [`CalibrationUncertainty`]). An error
/// when the camera's distortion sigmas do not match its lens.
fn pose_uncertainty(
    ctx: &Ctx,
    setting: CalibrationUncertainty,
    focal_sigma_px: f64,
    principal_sigma_px: f64,
    distortion_sigma: f64,
    camera: Option<&CameraCalibration>,
    calibration: &eidos_calibration::CameraCalibration,
) -> Result<eidos_aruco::PoseUncertainty, Fault> {
    let intrinsics = match setting {
        CalibrationUncertainty::Estimated => None,
        CalibrationUncertainty::Known => Some(eidos_aruco::IntrinsicsSigma::known()),
        CalibrationUncertainty::Custom => Some(eidos_aruco::IntrinsicsSigma {
            fx: focal_sigma_px,
            fy: focal_sigma_px,
            cx: principal_sigma_px,
            cy: principal_sigma_px,
            distortion: [distortion_sigma; 8],
            covariance: None,
        }),
        CalibrationUncertainty::FromCalibration => match camera.and_then(|c| c.uncertainty) {
            None => None,
            Some(uncertainty) => uncertainty
                .intrinsics(calibration.lens_model, calibration)
                .map_err(|message| {
                    ctx.detail_fmt(format_args!("camera uncertainty: {message}"));
                    Fault {
                        code: 1,
                        reason: "invalid camera uncertainty",
                    }
                })?,
        },
    };
    Ok(eidos_aruco::PoseUncertainty {
        intrinsics,
        ..eidos_aruco::PoseUncertainty::default()
    })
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
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig)]
pub struct PoseConfig {
    #[port(
        default = 0.1,
        min = 0.000001,
        max = 1000.0,
        step = 0.0001,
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
    #[port(
        default = "from_calibration",
        description = "Where the covariance's calibration uncertainty comes from: from_calibration (the camera's uncertainty, estimated when it has none), or estimated, known, custom (the sigmas below) as an override."
    )]
    pub calibration_uncertainty: CalibrationUncertainty,
    #[port(
        default = 0.0,
        min = 0.0,
        max = 1000.0,
        step = 0.1,
        description = "With calibration_uncertainty = custom: the focal lengths' 1-sigma, pixels."
    )]
    pub focal_sigma_px: f64,
    #[port(
        default = 0.0,
        min = 0.0,
        max = 1000.0,
        step = 0.1,
        description = "With calibration_uncertainty = custom: the principal point's 1-sigma, pixels."
    )]
    pub principal_sigma_px: f64,
    #[port(
        default = 0.0,
        min = 0.0,
        max = 10.0,
        description = "With calibration_uncertainty = custom: each distortion coefficient's 1-sigma."
    )]
    pub distortion_sigma: f64,
}

impl Default for PoseConfig {
    fn default() -> Self {
        Self {
            tag_size_m: 0.1,
            refine_iterations: 20,
            calibration_uncertainty: CalibrationUncertainty::FromCalibration,
            focal_sigma_px: 0.0,
            principal_sigma_px: 0.0,
            distortion_sigma: 0.0,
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

    /// The covariance's error sources (see the pose node uncertainty rules).
    pub fn uncertainty(
        &self,
        ctx: &Ctx,
        camera: Option<&CameraCalibration>,
        calibration: &eidos_calibration::CameraCalibration,
    ) -> Result<eidos_aruco::PoseUncertainty, Fault> {
        pose_uncertainty(
            ctx,
            self.calibration_uncertainty,
            self.focal_sigma_px,
            self.principal_sigma_px,
            self.distortion_sigma,
            camera,
            calibration,
        )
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

/// Estimates each detection's pose from its refined corners: the
/// `refined_corners` input when connected, else the detections' own refined
/// corners ([`Detections::refined`]), else the decoded integer corners,
/// through the `camera`'s lens model: `solutions`
/// (`eidos:tag_pose_solutions`) has both IPPE poses, their reprojection
/// errors and the ambiguity, `poses` (`eidos:tag_poses`) the better pose of
/// each. A detection whose pose has no solution is left out of both.
/// Without a `camera` nothing is solved: `solutions.status` is
/// `uncalibrated` (`image_size_mismatch` for a camera of another image
/// size) and both outputs are empty.
#[node(
    id = "eidos:aruco.pose",
    summary = "ArUco/AprilTag tag pose (pinhole or fisheye lens) from refined or decoded corners",
    inputs("detections", "refined_corners", "camera", config = PoseConfig),
    outputs("poses", "solutions"),
    state(PoseState),
    metrics(pose_ns = "ns", poses = "count"),
    shareable
)]
pub fn pose(
    ctx: &Ctx,
    detections: &Detections,
    refined_corners: Option<&RefinedCorners>,
    camera: Option<&CameraCalibration>,
    config: PoseConfig,
    state: &mut PoseState,
) -> Result<(Arc<TagPoses>, Arc<TagPoseSolutions>), Fault> {
    let stamp = detections.stamp;
    let camera = camera.copied();
    let PoseState {
        stage,
        poses,
        solutions,
    } = state;
    let estimator = stage.get(config, PoseConfig::estimator);
    let (calibration, status) = resolve_camera(camera, detections);
    let uncertainty = config.uncertainty(ctx, camera.as_ref(), &calibration)?;
    let tag_size = config.tag_size_m as f32;
    let solutions = ctx
        .timed(PoseMetric::PoseNs, || {
            solutions.fill(
                || Ok(TagPoseSolutions::default()),
                |out| {
                    out.stamp = stamp;
                    estimator.apply_solutions_into(
                        TagCornersArgs {
                            detections: &detections.detections,
                            corners: refined_corners
                                .map(|refined| &refined.corners)
                                .or_else(|| detections.refined_corners()),
                            calibration: &calibration,
                        },
                        &mut out.solutions,
                    )?;
                    if let Some(status) = status {
                        out.solutions.status = status;
                    }
                    // Both poses' covariances from one pass per detection (the
                    // better pose's mixture needs the other's).
                    out.covariances.clear();
                    out.alternative_covariances.clear();
                    for item in &out.solutions.items {
                        let (best, alternative) = item.covariances_with(
                            &calibration,
                            tag_size,
                            item.residual_corner_sigma_px(),
                            &uncertainty,
                        );
                        out.covariances.push(best.map(|covariance| {
                            left_in_target(covariance, item.camera_from_tag_best())
                        }));
                        out.alternative_covariances
                            .push(alternative.and_then(|covariance| {
                                item.camera_from_tag_alternative()
                                    .map(|pose| left_in_target(covariance, pose))
                            }));
                    }
                    Ok::<(), EidosError>(())
                },
            )
        })
        .map_err(node_error)?;
    ctx.metric(PoseMetric::Poses, solutions.solutions.items.len() as u64);
    let poses = poses
        .fill(
            || Ok(TagPoses::default()),
            |out| {
                out.stamp = stamp;
                out.poses.items.clear();
                out.poses
                    .items
                    .extend(solutions.solutions.items.iter().map(|s| s.tag_pose()));
                // Parallel to the poses: each pose's covariance is its
                // solution's (`camera_from_tag`, the same frame).
                out.covariances.clear();
                out.covariances
                    .extend(solutions.covariances.iter().cloned());
                out.family.clear();
                out.family.push_str(&detections.family);
                out.corners.clear();
                out.reprojection_errors.clear();
                out.ambiguities.clear();
                out.decision_margins.clear();
                for s in &solutions.solutions.items {
                    out.corners
                        .push(s.corners.map(|c| [c.u as f32, c.v as f32]));
                    out.reprojection_errors
                        .push(s.reprojection_error_px() as f32);
                    out.ambiguities.push(s.ambiguity() as f32);
                    let margin = detections
                        .detections
                        .items
                        .iter()
                        .position(|d| d.id == s.id)
                        .and_then(|idx| detections.decision_margins.get(idx).copied())
                        .unwrap_or(0.0);
                    out.decision_margins.push(margin);
                }
                Ok::<(), EidosError>(())
            },
        )
        .map_err(node_error)?;
    Ok((poses, solutions))
}

/// Multi-tag pose (`MultiTagPoseEstimator`): the solver's parameters. The
/// camera, its extrinsics and the known tags are inputs.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig)]
pub struct MultiTagPoseConfig {
    #[port(
        default = "from_calibration",
        description = "Where the covariance's calibration uncertainty comes from: from_calibration (the camera's uncertainty, estimated when it has none), or estimated, known, custom (the sigmas below) as an override."
    )]
    pub calibration_uncertainty: CalibrationUncertainty,
    #[port(
        default = 0.0,
        min = 0.0,
        max = 1000.0,
        step = 0.1,
        description = "With calibration_uncertainty = custom: the focal lengths' 1-sigma, pixels."
    )]
    pub focal_sigma_px: f64,
    #[port(
        default = 0.0,
        min = 0.0,
        max = 1000.0,
        step = 0.1,
        description = "With calibration_uncertainty = custom: the principal point's 1-sigma, pixels."
    )]
    pub principal_sigma_px: f64,
    #[port(
        default = 0.0,
        min = 0.0,
        max = 10.0,
        description = "With calibration_uncertainty = custom: each distortion coefficient's 1-sigma."
    )]
    pub distortion_sigma: f64,
}

/// Fixed solver settings of `aruco.multi_tag_pose` (not ports): the
/// Levenberg-Marquardt steps refining each tag's own pose (20) and the joint
/// refinement over all tags (30), its Huber threshold (2 px), the
/// root-mean-square error past which a tag is an outlier (4 px), and the
/// fewest inlier tags of a valid pose (1).
const TAG_REFINE_ITERATIONS: u32 = 20;
const JOINT_ITERATIONS: u32 = 30;
const HUBER_DELTA_PX: f64 = 2.0;
const INLIER_THRESHOLD_PX: f64 = 4.0;
const MIN_INLIER_TAGS: u32 = 1;

impl Default for MultiTagPoseConfig {
    fn default() -> Self {
        Self {
            calibration_uncertainty: CalibrationUncertainty::FromCalibration,
            focal_sigma_px: 0.0,
            principal_sigma_px: 0.0,
            distortion_sigma: 0.0,
        }
    }
}

impl MultiTagPoseConfig {
    /// The covariance's error sources (see the pose node uncertainty rules).
    pub fn uncertainty(
        &self,
        ctx: &Ctx,
        camera: Option<&CameraCalibration>,
        calibration: &eidos_calibration::CameraCalibration,
    ) -> Result<eidos_aruco::PoseUncertainty, Fault> {
        pose_uncertainty(
            ctx,
            self.calibration_uncertainty,
            self.focal_sigma_px,
            self.principal_sigma_px,
            self.distortion_sigma,
            camera,
            calibration,
        )
    }

    /// The solver's parameters.
    pub fn solver_config(&self) -> eidos_aruco::MultiTagPoseConfig {
        eidos_aruco::MultiTagPoseConfig {
            tag_refine: PnpRefineConfig {
                max_iterations: TAG_REFINE_ITERATIONS,
                ..PnpRefineConfig::default()
            },
            max_iterations: JOINT_ITERATIONS,
            huber_delta_px: HUBER_DELTA_PX,
            inlier_threshold_px: INLIER_THRESHOLD_PX,
            min_inlier_tags: MIN_INLIER_TAGS,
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
    covariance: eidos_aruco::MultiTagCovarianceScratch,
}

/// Solves one camera pose in the reference frame of `known_tags`
/// (`eidos:known_tag_poses`) from every detection of a known tag, through
/// the `camera`'s lens model, from the best corners the detections have
/// ([`Detections::best_corners`]; `camera_pose.corners` says which): per-tag poses, outlier tags, the camera
/// in the reference frame and, with `extrinsics`, the rig in the reference
/// frame (`camera_pose`, `eidos:multi_tag_pose`). The stage is rebuilt
/// only when the known tags or the config change. Without a `camera`
/// nothing is solved: `camera_pose.status` is `uncalibrated`
/// (`image_size_mismatch` for a camera of another image size) and `valid`
/// false.
#[node(
    id = "eidos:aruco.multi_tag_pose",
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
    ctx: &Ctx,
    detections: &Detections,
    refined_corners: Option<&RefinedCorners>,
    known_tags: &KnownTagPoses,
    camera: Option<&CameraCalibration>,
    extrinsics: Option<&CameraExtrinsics>,
    config: MultiTagPoseConfig,
    state: &mut MultiTagPoseState,
) -> Result<Arc<MultiTagPose>, Fault> {
    let stamp = detections.stamp;
    let camera = camera.copied();
    let extrinsics = extrinsics.copied();
    let MultiTagPoseState {
        built,
        outputs,
        covariance,
    } = state;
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
        return Err(Fault {
            code: 1,
            reason: "multi-tag pose stage missing",
        });
    };
    let (calibration, status) = resolve_camera(camera, detections);
    let extrinsics = extrinsics.map(|extrinsics| extrinsics.extrinsics());
    let uncertainty = config.uncertainty(ctx, camera.as_ref(), &calibration)?;
    outputs
        .fill(
            || Ok(MultiTagPose::default()),
            |out| {
                out.stamp = stamp;
                let (corners, source) =
                    detections.best_corners(refined_corners.map(|refined| &refined.corners));
                out.corners = source;
                built.estimator.apply_into(
                    MultiTagPoseArgs {
                        tags: TagCornersArgs {
                            detections: &detections.detections,
                            corners,
                            calibration: &calibration,
                        },
                        extrinsics: extrinsics.as_ref(),
                    },
                    &mut out.pose,
                )?;
                if let Some(status) = status {
                    out.pose.status = status;
                }
                // The joint pose's covariance from the inlier corners' noise
                // (`corner_sigma_px`: the residuals' unbiased per-coordinate
                // sigma over the inliers' degrees of freedom).
                // The solver's covariance is of camera_from_reference; the
                // output is reference_from_camera's (first order, through the
                // estimation crate's inverse).
                out.covariance = if out.pose.valid {
                    eidos_aruco::multi_tag_covariance_with_scratch(
                        &out.pose,
                        built.estimator.known_tags(),
                        &calibration,
                        out.pose.corner_sigma_px(),
                        &uncertainty,
                        covariance,
                    )
                    .map(|camera_from_reference| {
                        let reference_from_camera = out.pose.reference_from_camera;
                        left_in_target(
                            eidos_estimation::reference_pose_covariance(
                                &camera_from_reference,
                                &reference_from_camera,
                            ),
                            reference_from_camera,
                        )
                    })
                } else {
                    None
                };
                Ok::<(), EidosError>(())
            },
        )
        .map_err(node_error)
}
