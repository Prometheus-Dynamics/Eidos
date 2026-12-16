//! Tag poses from marker corners, through the calibration's lens model.
//!
//! [`TagPoseEstimator`] solves each detection's pose with
//! [`eidos_calibration::solve_square_pnp`]: the corners are unprojected
//! through the calibration's lens model (pinhole Brown-Conrady or
//! equidistant fisheye), IPPE gives the square's two poses, and both are
//! refined against the corners in the distorted image. [`TagPose`] is the
//! better pose; [`TagPoseSolution`] also has the other, both reprojection
//! errors and their ratio, the ambiguity.
//!
//! [`MultiTagPoseEstimator`] solves one camera pose in the caller's
//! reference frame from every detection whose tag pose is known
//! ([`KnownTagPoses`], [`eidos_calibration::MultiTagPoseSolver`]).
//!
//! The tag frame is [`eidos_calibration::square_object_corners`]'s: origin
//! at the marker's centre, `x` along the top edge (corner 0 to corner 1),
//! `y` down the left edge (corner 0 to corner 3), `z` into the marker.
//! # Outputs and frames
//!
//! Poses are `camera_from_tag`: a tag-frame point mapped into the camera's
//! optical frame (`x` right, `y` down, `z` forward). As a [`TagPose`] the
//! rotation is a unit quaternion stored as `[x, y, z, w]` and the
//! translation is in metres; [`TagPoseSolution`] carries both IPPE
//! solutions as typed [`eidos_calibration::Se3Transform`]s, readable as a
//! unit quaternion `(w, x, y, z)` with [`eidos_calibration::se3_quaternion`].
//!
//! Per seen tag ([`TagPoseSolution`]): the tag id, its four corners in
//! pixels (sub-pixel when refined, in the marker's corner order), the best
//! and alternative `camera_from_tag` ([`TagPoseSolution::camera_from_tag_best`],
//! [`TagPoseSolution::camera_from_tag_alternative`]), each solution's
//! reprojection error in pixels (RMS, through the calibration's lens model)
//! and the [ambiguity](SquarePoseSolution::ambiguity) in `[0, 1]`, near 1
//! when the corners fit two distinct branches about equally well.
//!
//! Multi-tag ([`MultiTagPose`] from [`MultiTagPoseEstimator`]): the camera
//! in the caller's reference frame, `reference_from_camera` (and its
//! inverse `camera_from_reference`), the rig's pose
//! (`reference_from_rig`, with [`CameraExtrinsics`]), the RMS pixel error
//! over the inlier corners, and the ids of the tags used
//! ([`MultiTagPose::used_tag_ids`]).
//!
//! Lens models: both paths unproject corners through the calibration's
//! lens model (pinhole Brown-Conrady or equidistant fisheye) before IPPE,
//! and refine and score in the distorted image through the same model.
//! The FLU helpers of [`eidos_calibration::flu_pose_from_optical`] convert
//! any of these poses to the forward-left-up camera convention.

mod jacobian;

use crate::{
    ArucoDetection2d, ArucoDetections, ArucoQuad, EidosResult, PointF, PointI, RefinedCorners,
};
use eidos_calibration::{
    BoardTagObservationF32, CalibrationPointPair, CalibrationStatus, CameraCalibration,
    CameraCalibrationF32, CameraDistortionF32, CameraExtrinsics, CoplanarDisambiguationConfigF32,
    CoplanarDisambiguationResultF32, FocalEstimateF32, GridBoardLayoutF32, Homography3,
    INTRINSIC_PARAMETERS, KnownTagPoses, MAX_BOARD_OBSERVATIONS_F32, MAX_FOCAL_SAMPLES_F32,
    MirrorStatus, MultiTagConfigF32, MultiTagPose, MultiTagPoseConfig, MultiTagPoseSolutionF32,
    MultiTagPoseSolver, PinholeIntrinsicsF32, PixelCoordinate, PnpRefineConfig, Point2, Point3,
    PoseCandidateF32, PreparedCameraF32, RotationMatrix3, Se3Transform, Se3TransformF32,
    SquarePoseSolution, SquarePoseSolutionF32, TagCorners, Translation3, UpPrior,
    disambiguate_coplanar_poses_with_prior_f32, estimate_grid_board_pose_f32, estimate_homography,
    estimate_pinhole_focal_from_squares_f32, placement_sigma_covariance, project_camera_point,
    project_se3_axes_f32, project_se3_cube_f32, se3_inverse, solve_square_pnp,
    solve_square_pnp_f32, solve_square_pnp_prepared_f32, square_object_corners,
    undistort_quad_corners_f32, unproject_pixel,
};
use eidos_core::EidosError;
#[allow(unused_imports)]
use eidos_core::prelude::*;

use jacobian::{
    add_covariance_terms, add_weighted, apply, intrinsic_derivatives, left_rows, point_jacobian,
    rotate, times_rotation,
};

pub use eidos_calibration::{IntrinsicsSigma, refine_coplanar_tag_orientations_f32};

pub struct PoseArgs<'a> {
    pub detections: &'a ArucoDetections,
    pub calibration: &'a CameraCalibration,
}

/// [`PoseArgs`] with sub-pixel corners parallel to the detections.
pub struct RefinedPoseArgs<'a> {
    pub detections: &'a ArucoDetections,
    pub corners: &'a RefinedCorners,
    pub calibration: &'a CameraCalibration,
}

/// The detections, and optionally sub-pixel corners parallel to them
/// (which then replace the integer quads), for the solution and multi-tag
/// paths.
#[derive(Clone, Copy)]
pub struct TagCornersArgs<'a> {
    pub detections: &'a ArucoDetections,
    pub corners: Option<&'a RefinedCorners>,
    pub calibration: &'a CameraCalibration,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TagPoses {
    pub items: Vec<TagPose>,
}

pub struct TagPoseEstimator {
    tag_size_meters: f32,
    refine: PnpRefineConfig,
    poses: TagPoses,
}

/// A tag's pose as single-precision arrays: `translation` is
/// `camera_from_tag`'s translation in metres (optical camera frame) and
/// `rotation` its unit quaternion stored as `[x, y, z, w]`. For a typed
/// transform, use [`TagPoseSolution::camera_from_tag_best`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TagPose {
    pub id: u32,
    pub translation: [f32; 3],
    /// `[x, y, z, w]`.
    pub rotation: [f32; 4],
}

/// One detection's full pose solution: its tag id, the four corners it was
/// solved from (pixels, marker corner order), the refined best fit and any
/// other closed-form IPPE branch, with their reprojection errors and ambiguity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TagPoseSolution {
    pub id: u32,
    /// The corners used: the refined ones when the solve had them.
    pub corners: [PixelCoordinate; 4],
    pub solution: SquarePoseSolution,
}

impl TagPoseSolution {
    /// The better pose as a [`TagPose`].
    pub fn tag_pose(&self) -> TagPose {
        tag_pose_from_se3(self.id, &self.solution.best.camera_from_object)
    }

    /// The other pose as a [`TagPose`].
    pub fn alternative_tag_pose(&self) -> Option<TagPose> {
        self.solution
            .alternative
            .map(|alternative| tag_pose_from_se3(self.id, &alternative.camera_from_object))
    }

    /// The better IPPE solution as `camera_from_tag` (optical camera frame).
    pub fn camera_from_tag_best(&self) -> Se3Transform {
        self.solution.best.camera_from_object
    }

    /// The other IPPE solution as `camera_from_tag`, when there is one.
    pub fn camera_from_tag_alternative(&self) -> Option<Se3Transform> {
        self.solution
            .alternative
            .map(|alternative| alternative.camera_from_object)
    }

    /// Root mean square reprojection error of the better pose, in pixels.
    pub fn reprojection_error_px(&self) -> f64 {
        self.solution.best.rms_px
    }

    /// Root mean square reprojection error of the other pose, in pixels.
    pub fn alternative_reprojection_error_px(&self) -> Option<f64> {
        self.solution
            .alternative
            .map(|alternative| alternative.rms_px)
    }

    /// See [`SquarePoseSolution::ambiguity`].
    pub fn ambiguity(&self) -> f64 {
        self.solution.ambiguity
    }

    /// The covariance of the better pose: the honest default, for
    /// `corner_sigma_px` standard deviation of each corner coordinate. It
    /// covers the corner noise and floor, the calibration, the tag size and
    /// the other IPPE solution (see [`Self::covariance_best_with`]). `None`
    /// when the pose is degenerate.
    pub fn covariance_best(
        &self,
        calibration: &CameraCalibration,
        tag_size_meters: f32,
        corner_sigma_px: f64,
    ) -> Option<PoseCovarianceMatrix> {
        self.covariance_best_with(
            calibration,
            tag_size_meters,
            corner_sigma_px,
            &PoseUncertainty::default(),
        )
    }

    /// The covariance of the better pose about its own estimate, with the
    /// error sources given.
    ///
    /// The square's two IPPE poses fit the corners about equally when the
    /// tag is seen nearly head-on, and the better one is then sometimes the
    /// wrong one. The error is therefore the mixture of the two: with the
    /// alternative's weight `w = 1 / (1 + exp((SSE_alt - SSE_best) / (2 v)))`
    /// (the corners' residual sums of squares, `SSE = 4 rms^2`, and `v` the
    /// corner variance `corner_sigma^2 + floor^2`), the covariance about the
    /// better pose is `(1 - w) S_best + w (S_alt + d d^T)`, where `d` is the
    /// alternative's increment from the better pose in the covariance's own
    /// parameterisation. With no alternative this is the covariance of the
    /// better pose alone ([`pose_covariance_with`]).
    pub fn covariance_best_with(
        &self,
        calibration: &CameraCalibration,
        tag_size_meters: f32,
        corner_sigma_px: f64,
        uncertainty: &PoseUncertainty,
    ) -> Option<PoseCovarianceMatrix> {
        self.covariances_with(calibration, tag_size_meters, corner_sigma_px, uncertainty)
            .0
    }

    /// The better pose's covariance ([`Self::covariance_best_with`]) and the
    /// other pose's single-branch covariance
    /// ([`Self::covariance_alternative_with`]) from one pass over both poses:
    /// the mixture needs the other pose's covariance, which is then not
    /// computed twice.
    pub fn covariances_with(
        &self,
        calibration: &CameraCalibration,
        tag_size_meters: f32,
        corner_sigma_px: f64,
        uncertainty: &PoseUncertainty,
    ) -> (Option<PoseCovarianceMatrix>, Option<PoseCovarianceMatrix>) {
        let side = f64::from(tag_size_meters);
        let best = self.solution.best.camera_from_object;
        let own = pose_covariance_with(best, side, calibration, corner_sigma_px, uncertainty);
        let Some(alternative) = self.solution.alternative else {
            return (own, None);
        };
        let other_pose = alternative.camera_from_object;
        let other =
            pose_covariance_with(other_pose, side, calibration, corner_sigma_px, uncertainty);
        let (Some(own), Some(other)) = (own, other) else {
            return (own, other);
        };
        let floor = uncertainty.corner_floor_px;
        let v = corner_sigma_px * corner_sigma_px + floor * floor;
        let sse_best = 4.0 * self.solution.best.rms_px * self.solution.best.rms_px;
        let sse_other = 4.0 * alternative.rms_px * alternative.rms_px;
        let weight = 1.0 / (1.0 + ((sse_other - sse_best) / (2.0 * v)).min(700.0).exp());
        let d = relative_increment(other_pose, best);
        let mut out = [[0.0f64; 6]; 6];
        for a in 0..6 {
            for b in 0..6 {
                out[a][b] = (1.0 - weight) * own[a][b] + weight * (other[a][b] + d[a] * d[b]);
            }
        }
        (Some(out), Some(other))
    }

    /// The covariance of the other pose; see [`Self::covariance_best`].
    pub fn covariance_alternative(
        &self,
        calibration: &CameraCalibration,
        tag_size_meters: f32,
        corner_sigma_px: f64,
    ) -> Option<PoseCovarianceMatrix> {
        let alternative = self.solution.alternative?;
        pose_covariance(
            alternative.camera_from_object,
            f64::from(tag_size_meters),
            calibration,
            corner_sigma_px,
        )
    }

    /// The covariance of the other pose with the error sources given (the
    /// single-branch covariance of that pose, see [`pose_covariance_with`]).
    pub fn covariance_alternative_with(
        &self,
        calibration: &CameraCalibration,
        tag_size_meters: f32,
        corner_sigma_px: f64,
        uncertainty: &PoseUncertainty,
    ) -> Option<PoseCovarianceMatrix> {
        let alternative = self.solution.alternative?;
        pose_covariance_with(
            alternative.camera_from_object,
            f64::from(tag_size_meters),
            calibration,
            corner_sigma_px,
            uncertainty,
        )
    }

    /// The corner noise this pose's residuals imply, in pixels per corner
    /// coordinate: the unbiased estimate `sqrt(sum of squared coordinate
    /// residuals / (8 - 6))`, which is `sqrt(2)` times the RMS of
    /// [`Self::reprojection_error_px`].
    pub fn residual_corner_sigma_px(&self) -> f64 {
        core::f64::consts::SQRT_2 * self.solution.best.rms_px
    }
}

/// The solutions of one frame's detections.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TagPoseSolutions {
    /// [`CalibrationStatus::Uncalibrated`] when the calibration was not
    /// usable ([`CameraCalibration::status`]): nothing was solved and
    /// `items` is empty. Without intrinsics there are no metric or angular
    /// poses to report, so none are guessed.
    pub status: CalibrationStatus,
    pub items: Vec<TagPoseSolution>,
}

fn tag_size_error() -> EidosError {
    EidosError::InvalidFrameDescriptor {
        reason: "ArUco tag size must be positive",
    }
}

fn uncalibrated_error() -> EidosError {
    EidosError::InvalidFrameDescriptor {
        reason: "tag pose needs a calibrated camera (positive, finite fx and fy)",
    }
}

fn corner_count_error() -> EidosError {
    EidosError::InvalidFrameDescriptor {
        reason: "refined corners must hold one entry per detection",
    }
}

fn pixel_corners(corners: [PointF; 4]) -> [PixelCoordinate; 4] {
    corners.map(|corner| PixelCoordinate {
        u: f64::from(corner.x),
        v: f64::from(corner.y),
    })
}

fn integer_corners(detection: &ArucoDetection2d) -> [PixelCoordinate; 4] {
    detection.quad.corners.map(|corner| PixelCoordinate {
        u: f64::from(corner.x),
        v: f64::from(corner.y),
    })
}

/// The corners of each detection: the refined ones when given.
fn detection_corners<'a>(
    args: &TagCornersArgs<'a>,
) -> EidosResult<impl Iterator<Item = (u32, [PixelCoordinate; 4])> + 'a> {
    if let Some(corners) = args.corners
        && corners.items.len() != args.detections.items.len()
    {
        return Err(corner_count_error());
    }
    let corners = args.corners;
    Ok(args
        .detections
        .items
        .iter()
        .enumerate()
        .map(move |(index, detection)| {
            let pixels = match corners {
                Some(corners) => pixel_corners(corners.items[index].corners),
                None => integer_corners(detection),
            };
            (detection.id, pixels)
        }))
}

impl TagPoseEstimator {
    pub fn new(tag_size_meters: f32) -> Self {
        Self {
            tag_size_meters,
            refine: PnpRefineConfig::default(),
            poses: TagPoses::default(),
        }
    }

    /// With `refine` for each pose's Levenberg-Marquardt refinement in the
    /// distorted image (default: 20 steps, squared error).
    pub fn with_refine(mut self, refine: PnpRefineConfig) -> Self {
        self.refine = refine;
        self
    }

    pub fn tag_size_meters(&self) -> f32 {
        self.tag_size_meters
    }

    pub fn refine_config(&self) -> PnpRefineConfig {
        self.refine
    }

    /// Poses from the detections' integer corners. Errors when the
    /// calibration is uncalibrated ([`CameraCalibration::status`]).
    pub fn apply(&mut self, args: PoseArgs<'_>) -> EidosResult<&TagPoses> {
        if self.tag_size_meters <= 0.0 {
            return Err(tag_size_error());
        }
        if args.calibration.status() == CalibrationStatus::Uncalibrated {
            return Err(uncalibrated_error());
        }
        self.poses.items.clear();
        let side = f64::from(self.tag_size_meters);
        for detection in &args.detections.items {
            if let Some(solution) = solve_square_pnp(
                &integer_corners(detection),
                side,
                args.calibration,
                self.refine,
            ) {
                self.poses.items.push(tag_pose_from_se3(
                    detection.id,
                    &solution.best.camera_from_object,
                ));
            }
        }
        Ok(&self.poses)
    }

    /// Poses from sub-pixel corners: `args.corners.items[i]` (a
    /// [`crate::CornerRefiner`] output) replaces the integer quad of
    /// `args.detections.items[i]`. Writes into caller-held `poses`, without
    /// allocating once `poses.items` has grown to the detection count.
    /// Errors when the calibration is uncalibrated.
    pub fn apply_refined_into(
        &mut self,
        args: RefinedPoseArgs<'_>,
        poses: &mut TagPoses,
    ) -> EidosResult<()> {
        if self.tag_size_meters <= 0.0 {
            return Err(tag_size_error());
        }
        if args.calibration.status() == CalibrationStatus::Uncalibrated {
            return Err(uncalibrated_error());
        }
        if args.corners.items.len() != args.detections.items.len() {
            return Err(corner_count_error());
        }
        poses.items.clear();
        let side = f64::from(self.tag_size_meters);
        for (detection, refined) in args.detections.items.iter().zip(&args.corners.items) {
            if let Some(solution) = solve_square_pnp(
                &pixel_corners(refined.corners),
                side,
                args.calibration,
                self.refine,
            ) {
                poses.items.push(tag_pose_from_se3(
                    detection.id,
                    &solution.best.camera_from_object,
                ));
            }
        }
        Ok(())
    }

    /// Every detection's full solution (both poses, their errors and the
    /// ambiguity) into caller-held `out`, from the refined corners when
    /// `args.corners` is given. A detection without a solution is left
    /// out. No allocation once `out.items` has grown to the detection
    /// count. An uncalibrated camera is no error: `out.status` says so and
    /// `out.items` stays empty.
    pub fn apply_solutions_into(
        &mut self,
        args: TagCornersArgs<'_>,
        out: &mut TagPoseSolutions,
    ) -> EidosResult<()> {
        if self.tag_size_meters <= 0.0 {
            return Err(tag_size_error());
        }
        out.items.clear();
        out.status = args.calibration.status();
        if out.status == CalibrationStatus::Uncalibrated {
            // Still reject mismatched corners, as a calibrated call would.
            let _checked = detection_corners(&args)?;
            return Ok(());
        }
        let side = f64::from(self.tag_size_meters);
        for (id, corners) in detection_corners(&args)? {
            if let Some(solution) = solve_square_pnp(&corners, side, args.calibration, self.refine)
            {
                out.items.push(TagPoseSolution {
                    id,
                    corners,
                    solution,
                });
            }
        }
        Ok(())
    }
}

/// [`TagCornersArgs`] plus the camera's pose on its rig, for
/// [`MultiTagPoseEstimator::apply_into`].
#[derive(Clone, Copy)]
pub struct MultiTagPoseArgs<'a> {
    pub tags: TagCornersArgs<'a>,
    /// With it, the solve also reports the rig's pose in the reference
    /// frame.
    pub extrinsics: Option<&'a CameraExtrinsics>,
}

/// The camera (and rig) pose in the reference frame of the known tags,
/// from every detection of a known tag ([`MultiTagPoseSolver`]); the
/// per-frame state is held here.
#[derive(Clone, Debug, Default)]
pub struct MultiTagPoseEstimator {
    solver: MultiTagPoseSolver,
    observations: Vec<TagCorners>,
}

impl MultiTagPoseEstimator {
    pub fn new(known_tags: KnownTagPoses, config: MultiTagPoseConfig) -> Self {
        let observations = Vec::with_capacity(known_tags.tags.len());
        Self {
            solver: MultiTagPoseSolver::new(known_tags, config),
            observations,
        }
    }

    pub fn known_tags(&self) -> &KnownTagPoses {
        self.solver.known_tags()
    }

    pub fn config(&self) -> &MultiTagPoseConfig {
        self.solver.config()
    }

    /// Replaces the known tags (allocates only when there are more).
    pub fn set_known_tags(&mut self, known_tags: KnownTagPoses) {
        self.observations.reserve(
            known_tags
                .tags
                .len()
                .saturating_sub(self.observations.len()),
        );
        self.solver.set_known_tags(known_tags);
    }

    pub fn set_config(&mut self, config: MultiTagPoseConfig) {
        self.solver.set_config(config);
    }

    /// Solves the camera pose into caller-held `out` (see
    /// [`MultiTagPoseSolver::solve_into`]); `out.valid` says whether there was
    /// one. No allocation once the scratch and `out.tags` have grown to
    /// the most detections seen.
    pub fn apply_into(
        &mut self,
        args: MultiTagPoseArgs<'_>,
        out: &mut MultiTagPose,
    ) -> EidosResult<()> {
        self.apply_with_prior_into(args, None, out)
    }

    /// [`Self::apply_into`] with an up prior that chooses between a coplanar
    /// pose and its mirror when they fit about as well (see
    /// [`MultiTagPoseSolver::solve_with_prior_into`]).
    pub fn apply_with_prior_into(
        &mut self,
        args: MultiTagPoseArgs<'_>,
        up: Option<&UpPrior>,
        out: &mut MultiTagPose,
    ) -> EidosResult<()> {
        self.observations.clear();
        for (id, corners) in detection_corners(&args.tags)? {
            self.observations.push(TagCorners { id, corners });
        }
        self.solver.reserve(self.observations.len());
        out.tags
            .reserve(self.observations.len().saturating_sub(out.tags.len()));
        self.solver.solve_with_prior_into(
            &self.observations,
            args.tags.calibration,
            args.extrinsics,
            up,
            out,
        );
        Ok(())
    }
}

fn tag_pose_from_se3(id: u32, pose: &Se3Transform) -> TagPose {
    TagPose {
        id,
        translation: [
            pose.translation.x as f32,
            pose.translation.y as f32,
            pose.translation.z as f32,
        ],
        rotation: quaternion_from_rotation_matrix(pose.rotation),
    }
}

pub fn estimate_tag_homography(
    detection: &ArucoDetection2d,
    calibration: CameraCalibration,
    tag_size_meters: f32,
) -> Option<Homography3> {
    estimate_tag_homography_from_corners(
        detection.quad.corners.map(|corner| PointF {
            x: corner.x as f32,
            y: corner.y as f32,
        }),
        calibration,
        tag_size_meters,
    )
}

/// [`estimate_tag_homography`] from sub-pixel corners in the detection's
/// corner order.
pub fn estimate_tag_homography_from_corners(
    corners: [PointF; 4],
    calibration: CameraCalibration,
    tag_size_meters: f32,
) -> Option<Homography3> {
    if tag_size_meters <= 0.0 {
        return None;
    }
    let half = f64::from(tag_size_meters) * 0.5;
    let objects = [
        Point2 { x: -half, y: -half },
        Point2 { x: half, y: -half },
        Point2 { x: half, y: half },
        Point2 { x: -half, y: half },
    ];
    let mut pairs = [CalibrationPointPair {
        object: Point2 { x: 0.0, y: 0.0 },
        image: Point2 { x: 0.0, y: 0.0 },
    }; 4];
    for (pair, (object, corner)) in pairs.iter_mut().zip(objects.into_iter().zip(corners)) {
        let normalized = unproject_pixel(
            PixelCoordinate {
                u: f64::from(corner.x),
                v: f64::from(corner.y),
            },
            &calibration,
        )?;
        *pair = CalibrationPointPair {
            object,
            image: normalized,
        };
    }
    estimate_homography(&pairs)
}

/// The better pose of `detection` ([`solve_square_pnp`] with the default
/// refinement) from its integer corners.
pub fn estimate_tag_pose(
    detection: &ArucoDetection2d,
    calibration: CameraCalibration,
    tag_size_meters: f32,
) -> Option<TagPose> {
    let solution = solve_square_pnp(
        &integer_corners(detection),
        f64::from(tag_size_meters),
        &calibration,
        PnpRefineConfig::default(),
    )?;
    Some(tag_pose_from_se3(
        detection.id,
        &solution.best.camera_from_object,
    ))
}

/// [`estimate_tag_pose`] from sub-pixel corners in the detection's corner
/// order.
pub fn estimate_tag_pose_from_corners(
    id: u32,
    corners: [PointF; 4],
    calibration: CameraCalibration,
    tag_size_meters: f32,
) -> Option<TagPose> {
    let solution = solve_square_pnp(
        &pixel_corners(corners),
        f64::from(tag_size_meters),
        &calibration,
        PnpRefineConfig::default(),
    )?;
    Some(tag_pose_from_se3(id, &solution.best.camera_from_object))
}

/// The full solution of `id` from corners in the detection's corner order.
pub fn estimate_tag_pose_solution(
    id: u32,
    corners: [PointF; 4],
    calibration: &CameraCalibration,
    tag_size_meters: f32,
    refine: PnpRefineConfig,
) -> Option<TagPoseSolution> {
    let pixels = pixel_corners(corners);
    let solution = solve_square_pnp(&pixels, f64::from(tag_size_meters), calibration, refine)?;
    Some(TagPoseSolution {
        id,
        corners: pixels,
        solution,
    })
}

/// Single-precision full IPPE pose solution for `id`, with zero heap
/// allocations and zero `f64` math (hardware-FPU fast-path for 32-bit MCUs).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TagPoseSolutionF32 {
    pub id: u32,
    pub corners: [[f32; 2]; 4],
    pub solution: SquarePoseSolutionF32,
}

impl TagPoseSolutionF32 {
    /// Extracts the best pose as [`TagPose`] (`translation` in metres and
    /// unit quaternion `[x, y, z, w]`) in pure `f32`.
    pub fn best_tag_pose(&self) -> TagPose {
        let best = self.solution.best.camera_from_object;
        TagPose {
            id: self.id,
            translation: best.translation,
            rotation: best.to_quaternion_xyzw(),
        }
    }

    /// Selects the rotation-continuous IPPE branch against a previous unit
    /// quaternion `prev_rot_xyzw` (`[x, y, z, w]`) and returns `(tag_pose, chose_alternative)`
    /// in pure `f32` (zero trig, zero `f64`, zero heap allocations).
    #[inline]
    pub fn select_closest_rotation(
        &self,
        prev_rot_xyzw: [f32; 4],
        max_error_ratio: f32,
    ) -> (TagPose, bool) {
        let (cand, chose_alt) = self
            .solution
            .select_closest_rotation(prev_rot_xyzw, max_error_ratio);
        (
            TagPose {
                id: self.id,
                translation: cand.camera_from_object.translation,
                rotation: cand.camera_from_object.to_quaternion_xyzw(),
            },
            chose_alt,
        )
    }

    /// Selects the rotation-continuous IPPE branch against a previous 3×3
    /// rotation matrix `prev_rot_mat` in pure `f32`.
    #[inline]
    pub fn select_closest_se3(
        &self,
        prev_rot_mat: [[f32; 3]; 3],
        max_error_ratio: f32,
    ) -> (eidos_calibration::PoseCandidateF32, bool) {
        self.solution
            .select_closest_rotation_mat(prev_rot_mat, max_error_ratio)
    }

    /// Projects the best pose's 3D origin and `(X, Y, Z)` axis tips of length
    /// `axis_len_m` metres into pixel coordinates `(origin, x_tip, y_tip, z_tip)`
    /// in pure `f32` (zero `f64`, zero heap allocation).
    #[inline]
    pub fn project_axes(
        &self,
        calibration: &CameraCalibrationF32,
        axis_len_m: f32,
    ) -> Option<[(f32, f32); 4]> {
        project_se3_axes_f32(
            &self.solution.best.camera_from_object,
            calibration,
            axis_len_m,
        )
    }

    /// Projects the 8 screen-space vertices of a 3D wireframe cube of edge
    /// `tag_size_meters` resting on this marker in pure `f32` (zero `f64`,
    /// zero heap allocation).
    ///
    /// Indices `0..4` are the base square on the tag plane `z = 0` in marker
    /// corner order (TL, TR, BR, BL); indices `4..8` are the extruded face at
    /// `z = -tag_size_meters` toward the camera in matching order.
    #[inline]
    pub fn project_cube(
        &self,
        calibration: &CameraCalibrationF32,
        tag_size_meters: f32,
    ) -> Option<[(f32, f32); 8]> {
        project_se3_cube_f32(
            &self.solution.best.camera_from_object,
            calibration,
            tag_size_meters,
        )
    }
}

/// Projects a [`TagPose`]'s 3D origin and `(X, Y, Z)` axis tips of length
/// `axis_len_m` metres through `calibration` into distorted pixel coordinates
/// `(origin, x_tip, y_tip, z_tip)`.
///
/// Pure `f32`, zero heap allocations, zero `f64`, and zero extra `libm` calls,
/// ready to feed directly into 2D axis overlay drawers on bare-metal MCUs.
#[inline]
pub fn project_tag_axes_f32(
    pose: &TagPose,
    calibration: &CameraCalibrationF32,
    axis_len_m: f32,
) -> Option<[(f32, f32); 4]> {
    let se3 = Se3TransformF32::from_quaternion_xyzw(pose.rotation, pose.translation)?;
    project_se3_axes_f32(&se3, calibration, axis_len_m)
}

/// Projects the 8 screen-space vertices of a 3D wireframe cube of edge
/// `tag_size_meters` resting on `pose` through `calibration` in pure `f32`
/// (zero heap allocations, zero `f64`, zero extra `libm` calls).
///
/// Indices `0..4` are the base square on the tag plane `z = 0` in marker corner
/// order (TL, TR, BR, BL); indices `4..8` are the extruded face at
/// `z = -tag_size_meters` (popping out of the marker toward the camera) in
/// matching order, ready for Styx `draw_3d_wireframe_cube_rgb565`.
#[inline]
pub fn project_tag_cube_f32(
    pose: &TagPose,
    calibration: &CameraCalibrationF32,
    tag_size_meters: f32,
) -> Option<[(f32, f32); 8]> {
    let se3 = Se3TransformF32::from_quaternion_xyzw(pose.rotation, pose.translation)?;
    project_se3_cube_f32(&se3, calibration, tag_size_meters)
}

/// Pure-`f32` closed-form IPPE full tag pose solution from sub-pixel corners
/// in marker corner order. Zero heap allocations and zero `f64` operations.
pub fn estimate_tag_pose_solution_f32(
    id: u32,
    corners: [PointF; 4],
    calibration: &CameraCalibrationF32,
    tag_size_meters: f32,
) -> Option<TagPoseSolutionF32> {
    let px = [
        [corners[0].x, corners[0].y],
        [corners[1].x, corners[1].y],
        [corners[2].x, corners[2].y],
        [corners[3].x, corners[3].y],
    ];
    let solution = solve_square_pnp_f32(&px, tag_size_meters, calibration)?;
    Some(TagPoseSolutionF32 {
        id,
        corners: px,
        solution,
    })
}

/// Pure-`f32` closed-form IPPE full tag pose solution from raw distorted
/// sub-pixel corners: undistorts only the 4 corners via
/// [`undistort_quad_corners_f32`] and solves IPPE against the clean undistorted
/// pinhole camera. Zero heap allocations and zero `f64` operations.
pub fn estimate_tag_pose_solution_undistorted_f32(
    id: u32,
    corners: [PointF; 4],
    intrinsics: &PinholeIntrinsicsF32,
    dist: &CameraDistortionF32,
    tag_size_meters: f32,
) -> Option<TagPoseSolutionF32> {
    let raw = [
        [corners[0].x, corners[0].y],
        [corners[1].x, corners[1].y],
        [corners[2].x, corners[2].y],
        [corners[3].x, corners[3].y],
    ];
    let rectified = undistort_quad_corners_f32(&raw, intrinsics, dist);
    let pinhole = intrinsics.to_pinhole_calibration();
    let solution = solve_square_pnp_f32(&rectified, tag_size_meters, &pinhole)?;
    Some(TagPoseSolutionF32 {
        id,
        corners: rectified,
        solution,
    })
}

/// Pure-`f32` closed-form IPPE [`TagPose`] from sub-pixel corners in marker
/// corner order. Zero heap allocations and zero `f64` operations.
pub fn estimate_tag_pose_f32(
    id: u32,
    corners: [PointF; 4],
    calibration: &CameraCalibrationF32,
    tag_size_meters: f32,
) -> Option<TagPose> {
    estimate_tag_pose_solution_f32(id, corners, calibration, tag_size_meters)
        .map(|sol| sol.best_tag_pose())
}

#[inline]
fn detection_corners_f32(
    det: &ArucoDetection2d,
    corners: Option<&RefinedCorners>,
    index: usize,
) -> [[f32; 2]; 4] {
    match corners {
        Some(refined) => {
            let c = refined.items[index].corners;
            [
                [c[0].x, c[0].y],
                [c[1].x, c[1].y],
                [c[2].x, c[2].y],
                [c[3].x, c[3].y],
            ]
        }
        None => {
            let c = det.quad.corners;
            [
                [c[0].x as f32, c[0].y as f32],
                [c[1].x as f32, c[1].y as f32],
                [c[2].x as f32, c[2].y as f32],
                [c[3].x as f32, c[3].y as f32],
            ]
        }
    }
}

/// Solves pure-`f32` closed-form IPPE poses for every detection in
/// `detections` in parallel across `exec`, writing valid solutions into `out`
/// in exact input order (bit-for-bit identical to serial).
///
/// Uses `corners.items[i]` when `corners` is `Some`, otherwise falls back to
/// each detection's integer quad corners. Precomputes camera reciprocals and
/// lens-distortion dispatch once across the whole batch. Zero `f64` math, and
/// zero heap allocations for up to 16 detections once `out` has capacity.
pub fn estimate_tag_poses_f32_with_executor(
    detections: &ArucoDetections,
    corners: Option<&RefinedCorners>,
    calibration: &CameraCalibrationF32,
    tag_size_meters: f32,
    exec: &impl eidos_core::BandExecutor,
    out: &mut Vec<TagPoseSolutionF32>,
) -> EidosResult<()> {
    if !(tag_size_meters.is_finite() && tag_size_meters > 0.0) {
        return Err(tag_size_error());
    }
    let len = detections.items.len();
    if let Some(refined) = corners
        && refined.items.len() != len
    {
        return Err(corner_count_error());
    }
    out.clear();
    if len == 0 {
        return Ok(());
    }
    let Some(prep) = PreparedCameraF32::new(calibration) else {
        return Ok(());
    };
    out.reserve(len);
    let dets = &detections.items;
    if exec.worker_count() <= 1 || len <= 1 {
        for (idx, det) in dets.iter().enumerate() {
            let px = detection_corners_f32(det, corners, idx);
            if let Some(solution) = solve_square_pnp_prepared_f32(&px, tag_size_meters, &prep) {
                out.push(TagPoseSolutionF32 {
                    id: det.id,
                    corners: px,
                    solution,
                });
            }
        }
        return Ok(());
    }

    const STACK_SLOTS: usize = 16;
    if len <= STACK_SLOTS {
        let mut stack_slots = [None::<TagPoseSolutionF32>; STACK_SLOTS];
        let shared = eidos_core::sync::Mutex::new(&mut stack_slots[..len]);
        exec.run_bands(len, |_band_idx, range| {
            for idx in range {
                let det = &dets[idx];
                let px = detection_corners_f32(det, corners, idx);
                if let Some(solution) = solve_square_pnp_prepared_f32(&px, tag_size_meters, &prep) {
                    let sol = TagPoseSolutionF32 {
                        id: det.id,
                        corners: px,
                        solution,
                    };
                    let mut guard = match shared.lock() {
                        Ok(g) => g,
                        Err(p) => p.into_inner(),
                    };
                    guard[idx] = Some(sol);
                }
            }
        });
        let slots = match shared.into_inner() {
            Ok(s) => s,
            Err(p) => p.into_inner(),
        };
        for sol in slots.iter().flatten() {
            out.push(*sol);
        }
    } else {
        let mut heap_slots = vec![None::<TagPoseSolutionF32>; len];
        let shared = eidos_core::sync::Mutex::new(heap_slots.as_mut_slice());
        exec.run_bands(len, |_band_idx, range| {
            for idx in range {
                let det = &dets[idx];
                let px = detection_corners_f32(det, corners, idx);
                if let Some(solution) = solve_square_pnp_prepared_f32(&px, tag_size_meters, &prep) {
                    let sol = TagPoseSolutionF32 {
                        id: det.id,
                        corners: px,
                        solution,
                    };
                    let mut guard = match shared.lock() {
                        Ok(g) => g,
                        Err(p) => p.into_inner(),
                    };
                    guard[idx] = Some(sol);
                }
            }
        });
        let slots = match shared.into_inner() {
            Ok(s) => s,
            Err(p) => p.into_inner(),
        };
        for sol in slots.iter().flatten() {
            out.push(*sol);
        }
    }
    Ok(())
}

/// Zero-allocation pure-`f32` coplanar disambiguation over a batch of
/// [`TagPoseSolutionF32`]s (up to [`MAX_BOARD_OBSERVATIONS_F32`] = 64 tags on
/// the stack), without requiring known board coordinates or spacing.
///
/// Writes the disambiguated [`PoseCandidateF32`] for each input tag into
/// `out[..n]` and returns the consensus surface normal and flip summary.
pub fn disambiguate_coplanar_tag_poses_f32(
    solutions: &[TagPoseSolutionF32],
    prior_normal: Option<[f32; 3]>,
    config: &CoplanarDisambiguationConfigF32,
    out: &mut [PoseCandidateF32],
) -> CoplanarDisambiguationResultF32 {
    let n = solutions
        .len()
        .min(out.len())
        .min(MAX_BOARD_OBSERVATIONS_F32);
    if n == 0 {
        return disambiguate_coplanar_poses_with_prior_f32(&[], prior_normal, config, &mut []);
    }
    let mut stack = [solutions[0].solution; MAX_BOARD_OBSERVATIONS_F32];
    for i in 1..n {
        stack[i] = solutions[i].solution;
    }
    disambiguate_coplanar_poses_with_prior_f32(&stack[..n], prior_normal, config, &mut out[..n])
}

/// Zero-allocation pure-`f32` rigid planar grid-board 6-DOF pose solve directly
/// from [`ArucoDetections`] (and optional sub-pixel [`RefinedCorners`]).
///
/// Collects up to [`MAX_BOARD_OBSERVATIONS_F32`] (64) detections on the stack
/// and solves jointly via [`estimate_grid_board_pose_f32`], eliminating
/// single-tag IPPE flip ambiguity whenever `>= 2` board tags are visible.
pub fn estimate_grid_board_pose_from_detections_f32(
    layout: &GridBoardLayoutF32,
    detections: &ArucoDetections,
    corners: Option<&RefinedCorners>,
    camera: &PreparedCameraF32,
    config: &MultiTagConfigF32,
) -> Option<MultiTagPoseSolutionF32> {
    let len = detections.items.len();
    if let Some(refined) = corners
        && refined.items.len() != len
    {
        return None;
    }
    let count = len.min(MAX_BOARD_OBSERVATIONS_F32);
    if count == 0 {
        return None;
    }
    let mut obs = [BoardTagObservationF32 {
        tag_id: 0,
        corners: [[0.0; 2]; 4],
    }; MAX_BOARD_OBSERVATIONS_F32];
    for (idx, det) in detections.items.iter().take(count).enumerate() {
        obs[idx] = BoardTagObservationF32 {
            tag_id: det.id,
            corners: detection_corners_f32(det, corners, idx),
        };
    }
    estimate_grid_board_pose_f32(layout, &obs[..count], camera, config)
}

/// Zero-allocation pure-`f32` on-chip pinhole focal-length estimation directly
/// from [`ArucoDetections`] (and optional sub-pixel [`RefinedCorners`]), given
/// known principal point `(cx, cy)`.
pub fn estimate_pinhole_focal_from_detections_f32(
    detections: &ArucoDetections,
    corners: Option<&RefinedCorners>,
    cx: f32,
    cy: f32,
) -> Option<FocalEstimateF32> {
    let len = detections.items.len();
    if let Some(refined) = corners
        && refined.items.len() != len
    {
        return None;
    }
    let count = len.min(MAX_FOCAL_SAMPLES_F32);
    if count == 0 {
        return None;
    }
    let mut quads = [[[0.0f32; 2]; 4]; MAX_FOCAL_SAMPLES_F32];
    for (idx, det) in detections.items.iter().take(count).enumerate() {
        quads[idx] = detection_corners_f32(det, corners, idx);
    }
    estimate_pinhole_focal_from_squares_f32(&quads[..count], cx, cy)
}

pub fn project_tag_corners(
    pose: TagPose,
    calibration: CameraCalibration,
    tag_size_meters: f32,
) -> Option<ArucoQuad> {
    if tag_size_meters <= 0.0 {
        return None;
    }
    let half = f64::from(tag_size_meters) * 0.5;
    let rotation = rotation_matrix_from_quaternion(pose.rotation)?;
    let corners = [
        Point3 {
            x: -half,
            y: -half,
            z: 0.0,
        },
        Point3 {
            x: half,
            y: -half,
            z: 0.0,
        },
        Point3 {
            x: half,
            y: half,
            z: 0.0,
        },
        Point3 {
            x: -half,
            y: half,
            z: 0.0,
        },
    ];
    let mut projected = [PointI { x: 0, y: 0 }; 4];
    for (dst, corner) in projected.iter_mut().zip(corners) {
        let camera = transform_point(rotation, pose.translation, corner);
        let pixel = project_camera_point(camera, calibration)?;
        *dst = PointI {
            x: pixel.u.round() as i32,
            y: pixel.v.round() as i32,
        };
    }
    Some(ArucoQuad { corners: projected })
}

fn quaternion_from_rotation_matrix(matrix: RotationMatrix3) -> [f32; 4] {
    let trace = matrix.m[0][0] + matrix.m[1][1] + matrix.m[2][2];
    let (w, x, y, z) = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        (
            0.25 * s,
            (matrix.m[2][1] - matrix.m[1][2]) / s,
            (matrix.m[0][2] - matrix.m[2][0]) / s,
            (matrix.m[1][0] - matrix.m[0][1]) / s,
        )
    } else if matrix.m[0][0] > matrix.m[1][1] && matrix.m[0][0] > matrix.m[2][2] {
        let s = (1.0 + matrix.m[0][0] - matrix.m[1][1] - matrix.m[2][2]).sqrt() * 2.0;
        (
            (matrix.m[2][1] - matrix.m[1][2]) / s,
            0.25 * s,
            (matrix.m[0][1] + matrix.m[1][0]) / s,
            (matrix.m[0][2] + matrix.m[2][0]) / s,
        )
    } else if matrix.m[1][1] > matrix.m[2][2] {
        let s = (1.0 + matrix.m[1][1] - matrix.m[0][0] - matrix.m[2][2]).sqrt() * 2.0;
        (
            (matrix.m[0][2] - matrix.m[2][0]) / s,
            (matrix.m[0][1] + matrix.m[1][0]) / s,
            0.25 * s,
            (matrix.m[1][2] + matrix.m[2][1]) / s,
        )
    } else {
        let s = (1.0 + matrix.m[2][2] - matrix.m[0][0] - matrix.m[1][1]).sqrt() * 2.0;
        (
            (matrix.m[1][0] - matrix.m[0][1]) / s,
            (matrix.m[0][2] + matrix.m[2][0]) / s,
            (matrix.m[1][2] + matrix.m[2][1]) / s,
            0.25 * s,
        )
    };
    [x as f32, y as f32, z as f32, w as f32]
}

fn rotation_matrix_from_quaternion(q: [f32; 4]) -> Option<RotationMatrix3> {
    let [x, y, z, w] = q.map(f64::from);
    let norm = (x * x + y * y + z * z + w * w).sqrt();
    if !norm.is_finite() || norm <= 1e-12 {
        return None;
    }
    let x = x / norm;
    let y = y / norm;
    let z = z / norm;
    let w = w / norm;
    Some(RotationMatrix3 {
        m: [
            [
                1.0 - 2.0 * (y * y + z * z),
                2.0 * (x * y - z * w),
                2.0 * (x * z + y * w),
            ],
            [
                2.0 * (x * y + z * w),
                1.0 - 2.0 * (x * x + z * z),
                2.0 * (y * z - x * w),
            ],
            [
                2.0 * (x * z - y * w),
                2.0 * (y * z + x * w),
                1.0 - 2.0 * (x * x + y * y),
            ],
        ],
    })
}

fn transform_point(rotation: RotationMatrix3, translation: [f32; 3], point: Point3) -> Point3 {
    Point3 {
        x: rotation.m[0][0] * point.x
            + rotation.m[0][1] * point.y
            + rotation.m[0][2] * point.z
            + f64::from(translation[0]),
        y: rotation.m[1][0] * point.x
            + rotation.m[1][1] * point.y
            + rotation.m[1][2] * point.z
            + f64::from(translation[1]),
        z: rotation.m[2][0] * point.x
            + rotation.m[2][1] * point.y
            + rotation.m[2][2] * point.z
            + f64::from(translation[2]),
    }
}

/// A pose's 6x6 covariance, in the order (rotation, translation): the
/// rotation as a camera-frame rotation vector in radians (the pose is
/// perturbed as `exp([w]x) R`), then the translation in metres.
pub type PoseCovarianceMatrix = [[f64; 6]; 6];

/// The error sources a tag pose covariance covers beyond the corners' own
/// noise. The default is the honest model for a calibration that was
/// estimated from the same camera's tags; a pure corner-noise covariance is
/// [`PoseUncertainty::corner_noise_only`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PoseUncertainty {
    /// Systematic corner error, pixels per corner coordinate (1 sigma): the
    /// corner detector's bias, which does not average out over frames. It
    /// adds in quadrature to the corner noise.
    pub corner_floor_px: f64,
    /// The calibration's 1-sigma uncertainty, the projection's dependence on
    /// the intrinsics propagated through the corners. `None`: the sigmas of
    /// an estimated calibration ([`IntrinsicsSigma::estimated`]); a known
    /// calibration is `Some(IntrinsicsSigma::known())`.
    pub intrinsics: Option<IntrinsicsSigma>,
    /// The tag's edge length relative 1-sigma (the printed size, a fraction
    /// of the side). Its error scales the whole pose along the view ray.
    pub tag_size_rel: f64,
    /// Placement of a known tag without its own [`eidos_calibration::KnownTag::placement`]
    /// covariance (multi-tag only): the translation's 1-sigma, metres, about
    /// the tag's own centre and in its axes (the shorthand of
    /// [`eidos_calibration::placement_sigma_covariance`]). A tag that has one
    /// uses it instead.
    pub placement_m: f64,
    /// Placement of a known tag without its own covariance: the rotation's
    /// 1-sigma, radians, about the tag's centre.
    pub placement_rad: f64,
}

impl Default for PoseUncertainty {
    /// Covers corner noise with a 0.3 px floor, the estimated calibration's
    /// intrinsics and a 0.2% tag size error. A known tag's placement is exact
    /// unless the tag says otherwise ([`eidos_calibration::KnownTag::placement`]).
    fn default() -> Self {
        Self {
            corner_floor_px: 0.3,
            intrinsics: None,
            tag_size_rel: 0.002,
            placement_m: 0.0,
            placement_rad: 0.0,
        }
    }
}

impl PoseUncertainty {
    /// Only the corners' noise, as the first versions of the covariance
    /// modelled it.
    pub fn corner_noise_only() -> Self {
        Self {
            corner_floor_px: 0.0,
            intrinsics: Some(IntrinsicsSigma::known()),
            tag_size_rel: 0.0,
            placement_m: 0.0,
            placement_rad: 0.0,
        }
    }
}

/// A pose covariance re-expressed as a **left perturbation in the pose's
/// target frame**: for a pose `A_from_B` with translation `t`, the increment
/// `(omega, v)` of `A_from_B' = exp([omega, v]^) A_from_B` (rotation first, as
/// the other covariances; `omega` and `v` in frame `A`, radians and metres).
///
/// The library's covariances perturb the rotation on the left and add the
/// translation, `t' = t + u`. To first order the two are related by
/// `v = u + t x omega` (`exp([omega, v]^) A` moves the translation by
/// `omega x t + v`), so the covariance is `M Sigma M^T` with `M` the identity
/// plus the cross-product block `[t]x` in the translation rows. This is the
/// convention the daedalus pose nodes emit.
pub fn left_perturbation_covariance(
    covariance: &PoseCovarianceMatrix,
    translation: [f64; 3],
) -> PoseCovarianceMatrix {
    let [tx, ty, tz] = translation;
    // Rows of M: the rotation rows are the identity; v = u + t x omega.
    let mut m = [[0.0f64; 6]; 6];
    for (i, row) in m.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    m[3][1] = -tz;
    m[3][2] = ty;
    m[4][0] = tz;
    m[4][2] = -tx;
    m[5][0] = -ty;
    m[5][1] = tx;
    let mut mm = [[0.0f64; 6]; 6];
    for a in 0..6 {
        for b in 0..6 {
            mm[a][b] = (0..6).map(|k| m[a][k] * covariance[k][b]).sum();
        }
    }
    let mut out = [[0.0f64; 6]; 6];
    for a in 0..6 {
        for b in 0..6 {
            out[a][b] = (0..6).map(|k| mm[a][k] * m[b][k]).sum();
        }
    }
    out
}

/// The covariance of `camera_from_tag` (the tag's `side_m` square, in
/// `calibration`'s lens model) from the corners' noise, with the default
/// [`PoseUncertainty`]: corner noise of `corner_sigma_px` standard deviation
/// per corner coordinate, a systematic corner floor, the calibration's
/// intrinsics uncertainty and the tag size error. See [`pose_covariance_with`]
/// for the model and for the inputs. `corner_sigma_px` is the noise the
/// residuals imply ([`TagPoseSolution::residual_corner_sigma_px`]), and `None`
/// for a corner behind the camera or a singular Jacobian.
pub fn pose_covariance(
    camera_from_tag: Se3Transform,
    side_m: f64,
    calibration: &CameraCalibration,
    corner_sigma_px: f64,
) -> Option<PoseCovarianceMatrix> {
    pose_covariance_with(
        camera_from_tag,
        side_m,
        calibration,
        corner_sigma_px,
        &PoseUncertainty::default(),
    )
}

/// [`pose_covariance`] with the error sources given.
///
/// The eight corner coordinates are `h(pose, K, s) + e`, with `h` the
/// projection, `K` the intrinsics, `s` the tag size, and `e` the errors: the
/// corner noise and floor (independent per coordinate, variance
/// `corner_sigma^2 + floor^2`), the intrinsics error `dh/dK dK` and the size
/// error `dh/ds ds`. With `J = dh/dpose` (8 x 6), `R` the covariance of the
/// errors (8 x 8) and the estimate the least-squares pose, the pose error is
/// `(J^T J)^-1 J^T e`, so the covariance is `(J^T J)^-1 J^T R J (J^T J)^-1`.
/// With only the corner noise, `R = sigma^2 I` and this is `sigma^2
/// (J^T J)^-1`. The derivatives are analytic (the `jacobian` module). The result is in
/// the pose's own parameterisation (rotation first, then translation, the
/// same as [`PoseCovarianceMatrix`]).
pub fn pose_covariance_with(
    camera_from_tag: Se3Transform,
    side_m: f64,
    calibration: &CameraCalibration,
    corner_sigma_px: f64,
    uncertainty: &PoseUncertainty,
) -> Option<PoseCovarianceMatrix> {
    if !(side_m.is_finite() && side_m > 0.0 && corner_sigma_px.is_finite()) {
        return None;
    }
    // The tag is its own reference frame, and has no placement error.
    let tag = JointTag {
        side: side_m,
        reference_from_tag: IDENTITY_POSE,
        placement: [[0.0; 6]; 6],
    };
    joint_covariance(
        camera_from_tag,
        &[tag],
        calibration,
        corner_sigma_px,
        uncertainty,
    )
}

/// The identity pose, the reference frame of a single tag.
const IDENTITY_POSE: Se3Transform = Se3Transform {
    rotation: RotationMatrix3 {
        m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
    },
    translation: Translation3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    },
};

/// A tag of a joint covariance: its edge length, its pose in the reference
/// frame and the 6x6 covariance of its placement error (zero when exact).
#[derive(Clone, Copy, Debug)]
struct JointTag {
    side: f64,
    reference_from_tag: Se3Transform,
    placement: [[f64; 6]; 6],
}

/// The covariance of `camera_from_reference` from the corners of `tags`, with
/// the error sources given. Each corner is `pixel(camera_from_reference *
/// reference_from_tag * p)`, `p` its square's corner, and its derivatives
/// (the `jacobian` module) give one row pair of `J`: the pose columns `J (-[r]x | I)`
/// with `r = R q` for `q = reference_from_tag * p` (a left perturbation of
/// the camera's rotation about the camera's origin, its translation added),
/// the tag's size `J (x - origin)`, the placement `J R (-[q]x | I)` and the
/// intrinsics.
///
/// The error covariance is `R = sigma^2 I + sum_k s_k g_k g_k^T +
/// sum_k sum_pq C_kpq h_kp h_kq^T + sum_pq S_pq b_p b_q^T` in the stacked
/// pixels, where `g_k` is tag `k`'s size derivative, `h_kp` its placement
/// derivatives and `b_p` the intrinsics' (`s_k` the size variance, `C_k` the
/// placement covariance, `S` the intrinsics covariance). `J^T R J` is formed
/// from the 6-vectors `J^T g`, `J^T h` and `J^T b` and the 6x6 `J^T J`, so the
/// stacked `R` is never built. The covariance is `(J^T J)^-1 J^T R J (J^T
/// J)^-1`.
fn joint_covariance(
    camera_from_reference: Se3Transform,
    tags: &[JointTag],
    calibration: &CameraCalibration,
    corner_sigma_px: f64,
    uncertainty: &PoseUncertainty,
) -> Option<PoseCovarianceMatrix> {
    let rotation = camera_from_reference.rotation;
    let intrinsics = uncertainty
        .intrinsics
        .unwrap_or_else(|| IntrinsicsSigma::estimated(calibration));
    let intrinsic_covariance = intrinsics.covariance_matrix();
    let intrinsics_active = intrinsic_covariance.iter().flatten().any(|&v| v != 0.0);
    let size_active = uncertainty.tag_size_rel > 0.0;
    // J^T J, and the error terms summed into `error`. The intrinsics are
    // shared by every corner, so their vectors sum over all tags.
    let mut normal = [[0.0; 6]; 6];
    let mut error = [[0.0; 6]; 6];
    let mut intrinsic_grads = [[0.0; 6]; INTRINSIC_PARAMETERS];
    for tag in tags {
        let placement_active = tag.placement.iter().flatten().any(|&v| v != 0.0);
        let translation = tag.reference_from_tag.translation;
        // The tag's origin in the camera frame: the size scales about it.
        let origin = apply(
            &camera_from_reference,
            [translation.x, translation.y, translation.z],
        );
        let mut size_grad = [0.0; 6];
        let mut placement_grads = [[0.0; 6]; 6];
        for object in square_object_corners(tag.side) {
            let object = [object.x, object.y, object.z];
            let q = apply(&tag.reference_from_tag, object);
            let x = apply(&camera_from_reference, q);
            let jacobian = point_jacobian(x, calibration)?;
            let pose = left_rows(&jacobian, rotate(&rotation, q));
            for a in 0..6 {
                for b in 0..6 {
                    normal[a][b] += pose[0][a] * pose[0][b] + pose[1][a] * pose[1][b];
                }
            }
            if size_active {
                let relative = [x[0] - origin[0], x[1] - origin[1], x[2] - origin[2]];
                let along = [dot(&jacobian[0], relative), dot(&jacobian[1], relative)];
                add_weighted(&mut size_grad, &pose, along);
            }
            if placement_active {
                // The placement moves `q` by `w x q + v`, which the camera
                // sees rotated by `R`.
                let placed = left_rows(&times_rotation(&jacobian, &rotation), q);
                for (grad, p) in placement_grads.iter_mut().zip(0..6) {
                    add_weighted(grad, &pose, [placed[0][p], placed[1][p]]);
                }
            }
            if intrinsics_active {
                let derivatives = intrinsic_derivatives(x, calibration);
                for (grad, d) in intrinsic_grads.iter_mut().zip(derivatives) {
                    add_weighted(grad, &pose, d);
                }
            }
        }
        if size_active {
            let variance = uncertainty.tag_size_rel * uncertainty.tag_size_rel;
            add_covariance_terms(&mut error, &[[variance]], &[size_grad]);
        }
        if placement_active {
            add_covariance_terms(&mut error, &tag.placement, &placement_grads);
        }
    }
    if intrinsics_active {
        add_covariance_terms(&mut error, &intrinsic_covariance, &intrinsic_grads);
    }
    let inverse = invert6(normal)?;

    // J^T R J: the corners' noise and floor on the normal matrix, then the
    // error terms.
    let floor_variance = uncertainty.corner_floor_px * uncertainty.corner_floor_px;
    let corner_variance = corner_sigma_px * corner_sigma_px + floor_variance;
    let mut sandwich = error;
    for a in 0..6 {
        for b in 0..6 {
            sandwich[a][b] += corner_variance * normal[a][b];
        }
    }
    let mut out = [[0.0f64; 6]; 6];
    for (a, row) in out.iter_mut().enumerate() {
        for (b, value) in row.iter_mut().enumerate() {
            *value = (0..6)
                .map(|k| {
                    (0..6)
                        .map(|l| inverse[a][k] * sandwich[k][l] * inverse[l][b])
                        .sum::<f64>()
                })
                .sum();
        }
    }
    Some(out)
}

fn dot(a: &[f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The increment `(w, u)` that takes `from` to `to` in the covariance's
/// parameterisation: `to.R = exp([w]x) from.R` and `to.t - from.t = u`.
fn relative_increment(to: Se3Transform, from: Se3Transform) -> [f64; 6] {
    let r = mat3_mul(to.rotation.m, se3_inverse(from).rotation.m);
    let w = rotation_log(r);
    [
        w[0],
        w[1],
        w[2],
        to.translation.x - from.translation.x,
        to.translation.y - from.translation.y,
        to.translation.z - from.translation.z,
    ]
}

/// The rotation vector of a rotation matrix (`exp` inverse), in radians.
fn rotation_log(r: [[f64; 3]; 3]) -> [f64; 3] {
    let c = ((r[0][0] + r[1][1] + r[2][2] - 1.0) / 2.0).clamp(-1.0, 1.0);
    let angle = c.acos();
    if angle < 1e-9 {
        return [0.0; 3];
    }
    if core::f64::consts::PI - angle < 1e-6 {
        // Near pi the skew part vanishes: the axis from the diagonal.
        let b = [
            [
                (r[0][0] + 1.0) / 2.0,
                (r[0][1] + r[1][0]) / 4.0,
                (r[0][2] + r[2][0]) / 4.0,
            ],
            [
                (r[1][0] + r[0][1]) / 4.0,
                (r[1][1] + 1.0) / 2.0,
                (r[1][2] + r[2][1]) / 4.0,
            ],
            [
                (r[2][0] + r[0][2]) / 4.0,
                (r[2][1] + r[1][2]) / 4.0,
                (r[2][2] + 1.0) / 2.0,
            ],
        ];
        let mut axis = [
            b[0][0].max(0.0).sqrt(),
            b[1][1].max(0.0).sqrt(),
            b[2][2].max(0.0).sqrt(),
        ];
        let k = (0..3)
            .max_by(|&i, &j| axis[i].total_cmp(&axis[j]))
            .unwrap_or(0);
        for j in 0..3 {
            if j != k && b[k][j] < 0.0 {
                axis[j] = -axis[j];
            }
        }
        let n = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
        return axis.map(|a| angle * a / n);
    }
    let scale = angle / (2.0 * angle.sin());
    [
        scale * (r[2][1] - r[1][2]),
        scale * (r[0][2] - r[2][0]),
        scale * (r[1][0] - r[0][1]),
    ]
}

fn mat3_mul(a: [[f64; 3]; 3], b: [[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let mut out = [[0.0; 3]; 3];
    for (i, row) in out.iter_mut().enumerate() {
        for (j, value) in row.iter_mut().enumerate() {
            *value = (0..3).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    out
}

/// Gauss-Jordan inverse with partial pivoting; `None` when a pivot is
/// negligible against the matrix's largest entry.
fn invert6(mut m: [[f64; 6]; 6]) -> Option<[[f64; 6]; 6]> {
    let scale = m
        .iter()
        .flatten()
        .fold(0.0f64, |acc, value| acc.max(value.abs()));
    if !(scale.is_finite() && scale > 0.0) {
        return None;
    }
    let mut inv = [[0.0f64; 6]; 6];
    for (i, row) in inv.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    for col in 0..6 {
        let pivot = (col..6).max_by(|&a, &b| m[a][col].abs().total_cmp(&m[b][col].abs()))?;
        if m[pivot][col].abs() <= 1e-12 * scale {
            return None;
        }
        m.swap(col, pivot);
        inv.swap(col, pivot);
        let p = m[col][col];
        for value in m[col].iter_mut() {
            *value /= p;
        }
        for value in inv[col].iter_mut() {
            *value /= p;
        }
        for row in 0..6 {
            if row != col {
                let f = m[row][col];
                if f != 0.0 {
                    let (pivot_row, pivot_inv) = (m[col], inv[col]);
                    for k in 0..6 {
                        m[row][k] -= f * pivot_row[k];
                        inv[row][k] -= f * pivot_inv[k];
                    }
                }
            }
        }
    }
    Some(inv)
}

/// The covariance of the joint camera pose of a [`MultiTagPose`] (its
/// `camera_from_reference`, in the same order as [`pose_covariance`]), with
/// the default [`PoseUncertainty`]: the honest model that covers the corners'
/// noise and floor, the calibration, each tag's size and each known tag's
/// placement (see [`multi_tag_covariance_with`]). `None` when the pose is not
/// valid, an inlier has no known tag, or the system is singular.
pub fn multi_tag_covariance(
    pose: &MultiTagPose,
    known_tags: &KnownTagPoses,
    calibration: &CameraCalibration,
    corner_sigma_px: f64,
) -> Option<PoseCovarianceMatrix> {
    multi_tag_covariance_with(
        pose,
        known_tags,
        calibration,
        corner_sigma_px,
        &PoseUncertainty::default(),
    )
}

/// Buffers for [`multi_tag_covariance_with_scratch`]: they grow to the
/// largest joint solve seen and are reused, so a node that holds one does not
/// allocate per frame.
#[derive(Clone, Debug, Default)]
pub struct MultiTagCovarianceScratch {
    tags: Vec<JointTag>,
}

/// [`multi_tag_covariance_with`] with the buffers given (see
/// [`MultiTagCovarianceScratch`]). The same covariance, without allocating
/// once the buffers have grown.
pub fn multi_tag_covariance_with_scratch(
    pose: &MultiTagPose,
    known_tags: &KnownTagPoses,
    calibration: &CameraCalibration,
    corner_sigma_px: f64,
    uncertainty: &PoseUncertainty,
    scratch: &mut MultiTagCovarianceScratch,
) -> Option<PoseCovarianceMatrix> {
    let ambiguous = pose.mirror == MirrorStatus::Ambiguous;
    if !(pose.valid || ambiguous) || !(corner_sigma_px.is_finite() && corner_sigma_px > 0.0) {
        return None;
    }
    let tags = &mut scratch.tags;
    // Each inlier tag's square, in the reference frame's own tag poses.
    tags.clear();
    for tag in pose.tags.iter().filter(|tag| tag.inlier) {
        let known = known_tags.tag(tag.id)?;
        // A tag without its own placement covariance takes the default's.
        let placement = known.placement.unwrap_or_else(|| {
            placement_sigma_covariance(
                known.reference_from_tag,
                uncertainty.placement_m,
                uncertainty.placement_rad,
            )
        });
        tags.push(JointTag {
            side: known.side,
            reference_from_tag: known.reference_from_tag,
            placement,
        });
    }
    if tags.is_empty() {
        return None;
    }
    let own = joint_covariance(
        pose.camera_from_reference,
        tags,
        calibration,
        corner_sigma_px,
        uncertainty,
    )?;
    // A coplanar pose whose mirror is a separate minimum: the mixture of
    // the two, as for one tag's two IPPE poses (see
    // `TagPoseSolution::covariance_best_with`). When the prior chose the
    // branch the other is ruled out.
    let Some(alternative) = pose
        .alternative
        .filter(|_| pose.mirror != MirrorStatus::Disambiguated)
    else {
        return Some(own);
    };
    let Some(other) = joint_covariance(
        alternative.camera_from_reference,
        tags,
        calibration,
        corner_sigma_px,
        uncertainty,
    ) else {
        return Some(own);
    };
    let floor = uncertainty.corner_floor_px;
    let v = corner_sigma_px * corner_sigma_px + floor * floor;
    let corners = 4.0 * tags.len() as f64;
    let sse_best = corners * pose.rms_px * pose.rms_px;
    let sse_other = corners * alternative.rms_px * alternative.rms_px;
    let weight = 1.0 / (1.0 + ((sse_other - sse_best) / (2.0 * v)).min(700.0).exp());
    let d = relative_increment(
        alternative.camera_from_reference,
        pose.camera_from_reference,
    );
    let mut out = [[0.0f64; 6]; 6];
    for a in 0..6 {
        for b in 0..6 {
            out[a][b] = (1.0 - weight) * own[a][b] + weight * (other[a][b] + d[a] * d[b]);
        }
    }
    Some(out)
}

/// [`multi_tag_covariance`] with the error sources given. The joint solve
/// fits `h(camera_from_reference, reference_from_tag_k, K, s_k) + e` to the
/// corners of the inlier tags, where `K` is shared by all tags (so their
/// intrinsics errors are correlated), `s_k` is each tag's own size and
/// `reference_from_tag_k` is each known tag's placement, its error
/// independent per tag. The error covariance `R` is therefore block
/// diagonal in the tags' corner noise and size and placement terms, plus
/// the intrinsics term across all tags. The covariance is
/// `(J^T J)^-1 J^T R J (J^T J)^-1` over the stacked Jacobian `J`, as for one
/// tag ([`pose_covariance_with`]). The joint solve's Huber loss is not
/// modelled: this is the Gauss-Newton covariance at the solution, exact when
/// no inlier is an outlier.
///
/// A coplanar pose kept on the corners alone with its mirror reported
/// ([`MultiTagPose::alternative`], [`MirrorStatus::Unique`]) gets the
/// mixture of the two minima, as one tag's two IPPE poses do
/// ([`TagPoseSolution::covariance_best_with`]): `(1 - w) C_pose + w (C_mirror
/// + d d^T)`, `w` the mirror's likelihood weight on the corners. So does an
/// ambiguous pose ([`MirrorStatus::Ambiguous`], not valid but solved): the
/// one pose that is not valid with a covariance, spanning both candidates.
/// A pose the up prior chose ([`MirrorStatus::Disambiguated`]) keeps its own.
pub fn multi_tag_covariance_with(
    pose: &MultiTagPose,
    known_tags: &KnownTagPoses,
    calibration: &CameraCalibration,
    corner_sigma_px: f64,
    uncertainty: &PoseUncertainty,
) -> Option<PoseCovarianceMatrix> {
    multi_tag_covariance_with_scratch(
        pose,
        known_tags,
        calibration,
        corner_sigma_px,
        uncertainty,
        &mut MultiTagCovarianceScratch::default(),
    )
}
