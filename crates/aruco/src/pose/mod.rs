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
//! and the ambiguity in `[0, 1]`: the best error over the alternative's,
//! near 0 when the alternative is clearly worse and near 1 when the corners
//! fit both poses (a small or distant tag seen nearly head-on).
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

use crate::{
    ArucoDetection2d, ArucoDetections, ArucoQuad, EidosResult, PointF, PointI, RefinedCorners,
};
use eidos_calibration::{
    CalibrationPointPair, CalibrationStatus, CameraCalibration, CameraExtrinsics, Homography3,
    INTRINSIC_PARAMETERS, KnownTagPoses, MultiTagPose, MultiTagPoseConfig, MultiTagPoseSolver,
    PixelCoordinate, PnpRefineConfig, Point2, Point3, RodriguesVector, RotationMatrix3,
    Se3Transform, SquarePoseSolution, TagCorners, Translation3, estimate_homography,
    intrinsic_step, placement_sigma_covariance, project_camera_point, rodrigues_to_matrix,
    se3_compose, shift_intrinsic_parameter, solve_square_pnp, unproject_pixel,
};
use eidos_core::EidosError;

pub use eidos_calibration::IntrinsicsSigma;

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
/// solved from (pixels, marker corner order), and both IPPE poses, refined,
/// with their reprojection errors and ambiguity.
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
    ) -> Option<PoseCovariance> {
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
    ) -> Option<PoseCovariance> {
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
    ) -> (Option<PoseCovariance>, Option<PoseCovariance>) {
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
    ) -> Option<PoseCovariance> {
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
    ) -> Option<PoseCovariance> {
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
        std::f64::consts::SQRT_2 * self.solution.best.rms_px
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
        self.observations.clear();
        for (id, corners) in detection_corners(&args.tags)? {
            self.observations.push(TagCorners { id, corners });
        }
        self.solver.reserve(self.observations.len());
        out.tags
            .reserve(self.observations.len().saturating_sub(out.tags.len()));
        self.solver.solve_into(
            &self.observations,
            args.tags.calibration,
            args.extrinsics,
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
pub type PoseCovariance = [[f64; 6]; 6];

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
    covariance: &PoseCovariance,
    translation: [f64; 3],
) -> PoseCovariance {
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
) -> Option<PoseCovariance> {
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
/// (J^T J)^-1`. The Jacobians are taken by central differences. The result
/// is in the pose's own parameterisation (rotation first, then translation,
/// the same as [`PoseCovariance`]).
pub fn pose_covariance_with(
    camera_from_tag: Se3Transform,
    side_m: f64,
    calibration: &CameraCalibration,
    corner_sigma_px: f64,
    uncertainty: &PoseUncertainty,
) -> Option<PoseCovariance> {
    if !(side_m.is_finite() && side_m > 0.0 && corner_sigma_px.is_finite()) {
        return None;
    }
    const STEP: f64 = 1e-6;
    let project = |delta: [f64; 6]| -> Option<[f64; 8]> {
        let w = RodriguesVector {
            x: delta[0],
            y: delta[1],
            z: delta[2],
        };
        let r = mat3_mul(rodrigues_to_matrix(w).m, camera_from_tag.rotation.m);
        let pose = Se3Transform {
            rotation: RotationMatrix3 { m: r },
            translation: Translation3 {
                x: camera_from_tag.translation.x + delta[3],
                y: camera_from_tag.translation.y + delta[4],
                z: camera_from_tag.translation.z + delta[5],
            },
        };
        project_square(pose, side_m, *calibration)
    };
    // J is 8 x 6, stored by column.
    let mut columns = [[0.0f64; 8]; 6];
    for (j, column) in columns.iter_mut().enumerate() {
        let mut plus = [0.0; 6];
        let mut minus = [0.0; 6];
        plus[j] = STEP;
        minus[j] = -STEP;
        let (hi, lo) = (project(plus)?, project(minus)?);
        for k in 0..8 {
            column[k] = (hi[k] - lo[k]) / (2.0 * STEP);
        }
    }
    let mut normal = [[0.0f64; 6]; 6];
    for (i, row) in normal.iter_mut().enumerate() {
        for (j, value) in row.iter_mut().enumerate() {
            *value = (0..8).map(|k| columns[i][k] * columns[j][k]).sum();
        }
    }
    let inverse = invert6(normal)?;

    // R, the covariance of the corner errors.
    let mut residual = [[0.0f64; 8]; 8];
    let floor_variance = uncertainty.corner_floor_px * uncertainty.corner_floor_px;
    let corner_variance = corner_sigma_px * corner_sigma_px + floor_variance;
    for (k, row) in residual.iter_mut().enumerate() {
        row[k] = corner_variance;
    }
    let add_rank_one = |residual: &mut [[f64; 8]; 8], g: &[f64; 8], variance: f64| {
        for a in 0..8 {
            for b in 0..8 {
                residual[a][b] += variance * g[a] * g[b];
            }
        }
    };
    if uncertainty.tag_size_rel > 0.0 {
        // Relative size: the corners at side (1 +- h).
        const SIZE_STEP: f64 = 1e-4;
        let (hi, lo) = (
            project_square(camera_from_tag, side_m * (1.0 + SIZE_STEP), *calibration)?,
            project_square(camera_from_tag, side_m * (1.0 - SIZE_STEP), *calibration)?,
        );
        let g: [f64; 8] = std::array::from_fn(|k| (hi[k] - lo[k]) / (2.0 * SIZE_STEP));
        add_rank_one(
            &mut residual,
            &g,
            uncertainty.tag_size_rel * uncertainty.tag_size_rel,
        );
    }
    // The calibration's error: the corners' sensitivity to each intrinsic
    // parameter, and residual += sum_pq S_pq g_p g_q^T.
    let intrinsics = uncertainty
        .intrinsics
        .unwrap_or_else(|| IntrinsicsSigma::estimated(calibration));
    let covariance = intrinsics.covariance_matrix();
    let mut sensitivities = [[0.0f64; 8]; INTRINSIC_PARAMETERS];
    for (param, g) in sensitivities.iter_mut().enumerate() {
        let step = intrinsic_step(param);
        let hi = project_square(
            camera_from_tag,
            side_m,
            shift_intrinsic_parameter(calibration, param, step),
        )?;
        let lo = project_square(
            camera_from_tag,
            side_m,
            shift_intrinsic_parameter(calibration, param, -step),
        )?;
        *g = std::array::from_fn(|k| (hi[k] - lo[k]) / (2.0 * step));
    }
    for p in 0..INTRINSIC_PARAMETERS {
        for q in 0..INTRINSIC_PARAMETERS {
            let s_pq = covariance[p][q];
            if s_pq == 0.0 {
                continue;
            }
            for a in 0..8 {
                for b in 0..8 {
                    residual[a][b] += s_pq * sensitivities[p][a] * sensitivities[q][b];
                }
            }
        }
    }

    // J^T R J, then the two-sided inverse.
    let mut rj = [[0.0f64; 6]; 8];
    for (k, row) in rj.iter_mut().enumerate() {
        for (c, value) in row.iter_mut().enumerate() {
            *value = (0..8).map(|l| residual[k][l] * columns[c][l]).sum();
        }
    }
    let mut sandwich = [[0.0f64; 6]; 6];
    for (a, row) in sandwich.iter_mut().enumerate() {
        for (b, value) in row.iter_mut().enumerate() {
            *value = (0..8).map(|k| columns[a][k] * rj[k][b]).sum();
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

/// The 8 pixel coordinates of the tag's corners (marker order) with the tag
/// of edge `side_m` at `camera_from_tag`, through `calibration`.
fn project_square(
    camera_from_tag: Se3Transform,
    side_m: f64,
    calibration: CameraCalibration,
) -> Option<[f64; 8]> {
    let objects = eidos_calibration::square_object_corners(side_m);
    let mut out = [0.0; 8];
    for (k, object) in objects.iter().enumerate() {
        let pixel = project_camera_point(
            eidos_calibration::transform_point(&camera_from_tag, *object),
            calibration,
        )?;
        out[2 * k] = pixel.u;
        out[2 * k + 1] = pixel.v;
    }
    Some(out)
}

/// The increment `(w, u)` that takes `from` to `to` in the covariance's
/// parameterisation: `to.R = exp([w]x) from.R` and `to.t - from.t = u`.
fn relative_increment(to: Se3Transform, from: Se3Transform) -> [f64; 6] {
    let r = mat3_mul(to.rotation.m, transpose3(from.rotation.m));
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

fn transpose3(m: [[f64; 3]; 3]) -> [[f64; 3]; 3] {
    [
        [m[0][0], m[1][0], m[2][0]],
        [m[0][1], m[1][1], m[2][1]],
        [m[0][2], m[1][2], m[2][2]],
    ]
}

/// The rotation vector of a rotation matrix (`exp` inverse), in radians.
fn rotation_log(r: [[f64; 3]; 3]) -> [f64; 3] {
    let c = ((r[0][0] + r[1][1] + r[2][2] - 1.0) / 2.0).clamp(-1.0, 1.0);
    let angle = c.acos();
    if angle < 1e-9 {
        return [0.0; 3];
    }
    if std::f64::consts::PI - angle < 1e-6 {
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
) -> Option<PoseCovariance> {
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
    tags: Vec<(f64, Se3Transform)>,
    placements: Vec<[[f64; 6]; 6]>,
    hi: Vec<f64>,
    lo: Vec<f64>,
    gradient: Vec<f64>,
    /// The six placement columns of the tag in turn (`6 * rows`).
    gradients: Vec<f64>,
    parameters: Vec<f64>,
    columns: Vec<f64>,
    residual: Vec<f64>,
    jtr: Vec<f64>,
}

/// `camera_from_reference` moved by the increment `delta` (rotation first),
/// as the joint solve's pose steps.
fn perturbed_reference(camera_from_reference: Se3Transform, delta: [f64; 6]) -> Se3Transform {
    let w = RodriguesVector {
        x: delta[0],
        y: delta[1],
        z: delta[2],
    };
    Se3Transform {
        rotation: RotationMatrix3 {
            m: mat3_mul(rodrigues_to_matrix(w).m, camera_from_reference.rotation.m),
        },
        translation: Translation3 {
            x: camera_from_reference.translation.x + delta[3],
            y: camera_from_reference.translation.y + delta[4],
            z: camera_from_reference.translation.z + delta[5],
        },
    }
}

/// `pose` moved by the left perturbation `delta` (rotation `w` first, then
/// translation `v`, in the reference frame): `exp([w, v]^) * pose` to first
/// order, `R' = exp([w]x) R` and `t' = t + w x t + v`.
fn left_perturbed(pose: Se3Transform, delta: [f64; 6]) -> Se3Transform {
    let w = RodriguesVector {
        x: delta[0],
        y: delta[1],
        z: delta[2],
    };
    let t = pose.translation;
    Se3Transform {
        rotation: RotationMatrix3 {
            m: mat3_mul(rodrigues_to_matrix(w).m, pose.rotation.m),
        },
        translation: Translation3 {
            x: t.x + delta[1] * t.z - delta[2] * t.y + delta[3],
            y: t.y + delta[2] * t.x - delta[0] * t.z + delta[4],
            z: t.z + delta[0] * t.y - delta[1] * t.x + delta[5],
        },
    }
}

/// The stacked corners of the tags (side, `reference_from_tag`) seen from
/// `camera_from_reference`, into `out`. `placement` moves tag `k`'s known
/// pose by the left perturbation `(w, v)` ([`left_perturbed`]); `size` scales
/// tag `k`'s side by `1 + size`.
fn stacked_corners(
    tags: &[(f64, Se3Transform)],
    camera_from_reference: Se3Transform,
    calibration: CameraCalibration,
    placement: Option<(usize, [f64; 6])>,
    size: Option<(usize, f64)>,
    out: &mut Vec<f64>,
) -> Option<()> {
    out.clear();
    for (k, (side, reference_from_tag)) in tags.iter().enumerate() {
        let mut tag_pose = *reference_from_tag;
        if let Some((tag, delta)) = placement
            && tag == k
        {
            tag_pose = left_perturbed(tag_pose, delta);
        }
        let scale = match size {
            Some((tag, relative)) if tag == k => 1.0 + relative,
            _ => 1.0,
        };
        let camera_from_tag = se3_compose(camera_from_reference, tag_pose);
        let corners = project_square(camera_from_tag, side * scale, calibration)?;
        out.extend_from_slice(&corners);
    }
    Some(())
}

/// Adds the calibration's error to the `rows`-square row-major `residual`:
/// `sum_pq S_pq g_p g_q^T`, where `S` is the intrinsics' covariance and
/// `sensitivities[p * rows..(p + 1) * rows]` the corners' derivative with
/// respect to parameter `p` ([`IntrinsicsSigma`]'s order).
fn add_intrinsic_terms(
    residual: &mut [f64],
    rows: usize,
    covariance: &[[f64; INTRINSIC_PARAMETERS]; INTRINSIC_PARAMETERS],
    sensitivities: &[f64],
) {
    for p in 0..INTRINSIC_PARAMETERS {
        for q in 0..INTRINSIC_PARAMETERS {
            let s_pq = covariance[p][q];
            if s_pq == 0.0 {
                continue;
            }
            for a in 0..rows {
                let scaled = s_pq * sensitivities[p * rows + a];
                for b in 0..rows {
                    residual[a * rows + b] += scaled * sensitivities[q * rows + b];
                }
            }
        }
    }
}

/// Adds `sum_pq C_pq g_p g_q^T` to the `rows`-square row-major `residual`,
/// where `gradients[p * rows..(p + 1) * rows]` is the derivative of the
/// corners with respect to the placement increment `p` and `covariance` the
/// tag's placement covariance.
fn add_placement_terms(
    residual: &mut [f64],
    rows: usize,
    covariance: &[[f64; 6]; 6],
    gradients: &[f64],
) {
    for p in 0..6 {
        for q in 0..6 {
            let c_pq = covariance[p][q];
            if c_pq == 0.0 {
                continue;
            }
            for a in 0..rows {
                let scaled = c_pq * gradients[p * rows + a];
                for b in 0..rows {
                    residual[a * rows + b] += scaled * gradients[q * rows + b];
                }
            }
        }
    }
}

/// Adds `variance * g g^T` to the `g.len()`-square row-major `residual`.
fn add_rank_one(residual: &mut [f64], g: &[f64], variance: f64) {
    let rows = g.len();
    for a in 0..rows {
        for b in 0..rows {
            residual[a * rows + b] += variance * g[a] * g[b];
        }
    }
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
) -> Option<PoseCovariance> {
    if !pose.valid || !(corner_sigma_px.is_finite() && corner_sigma_px > 0.0) {
        return None;
    }
    let MultiTagCovarianceScratch {
        tags,
        placements,
        gradients,
        hi,
        lo,
        gradient,
        parameters,
        columns,
        residual,
        jtr,
    } = scratch;
    // Each inlier tag's square, in the reference frame's own tag poses.
    tags.clear();
    placements.clear();
    for tag in pose.tags.iter().filter(|tag| tag.inlier) {
        let known = known_tags.tag(tag.id)?;
        tags.push((known.side, known.reference_from_tag));
        // A tag without its own placement covariance takes the default's.
        placements.push(known.placement.unwrap_or_else(|| {
            placement_sigma_covariance(
                known.reference_from_tag,
                uncertainty.placement_m,
                uncertainty.placement_rad,
            )
        }));
    }
    if tags.is_empty() {
        return None;
    }
    let camera = pose.camera_from_reference;
    let rows = 8 * tags.len();
    // The Jacobian with respect to the pose increments, column-major.
    const STEP: f64 = 1e-6;
    columns.clear();
    columns.resize(6 * rows, 0.0);
    for j in 0..6 {
        let mut plus = [0.0; 6];
        let mut minus = [0.0; 6];
        plus[j] = STEP;
        minus[j] = -STEP;
        stacked_corners(
            tags,
            perturbed_reference(camera, plus),
            *calibration,
            None,
            None,
            hi,
        )?;
        stacked_corners(
            tags,
            perturbed_reference(camera, minus),
            *calibration,
            None,
            None,
            lo,
        )?;
        for k in 0..rows {
            columns[j * rows + k] = (hi[k] - lo[k]) / (2.0 * STEP);
        }
    }
    let mut normal = [[0.0f64; 6]; 6];
    for (i, row) in normal.iter_mut().enumerate() {
        for (j, value) in row.iter_mut().enumerate() {
            *value = (0..rows)
                .map(|k| columns[i * rows + k] * columns[j * rows + k])
                .sum();
        }
    }
    let inverse = invert6(normal)?;

    // R: corner noise and floor on the diagonal, then the error sources.
    residual.clear();
    residual.resize(rows * rows, 0.0);
    let floor_variance = uncertainty.corner_floor_px * uncertainty.corner_floor_px;
    let corner_variance = corner_sigma_px * corner_sigma_px + floor_variance;
    for k in 0..rows {
        residual[k * rows + k] = corner_variance;
    }
    // A finite difference of the stacked corners into `gradient`.
    let relative_step = 1e-4;
    for k in 0..tags.len() {
        if uncertainty.tag_size_rel > 0.0 {
            stacked_corners(
                tags,
                camera,
                *calibration,
                None,
                Some((k, relative_step)),
                hi,
            )?;
            stacked_corners(
                tags,
                camera,
                *calibration,
                None,
                Some((k, -relative_step)),
                lo,
            )?;
            gradient.clear();
            gradient.extend((0..rows).map(|r| (hi[r] - lo[r]) / (2.0 * relative_step)));
            add_rank_one(
                residual,
                gradient,
                uncertainty.tag_size_rel * uncertainty.tag_size_rel,
            );
        }
        // Each known tag's placement: the Jacobian of its corners with
        // respect to the six placement increments, then the tag's covariance
        // (its own rows only: the placements are independent per tag).
        let covariance = placements[k];
        if covariance.iter().flatten().any(|&value| value != 0.0) {
            let placement_step = STEP * 1e3;
            gradients.clear();
            gradients.resize(6 * rows, 0.0);
            for axis in 0..6 {
                let mut plus = [0.0; 6];
                let mut minus = [0.0; 6];
                plus[axis] = placement_step;
                minus[axis] = -placement_step;
                stacked_corners(tags, camera, *calibration, Some((k, plus)), None, hi)?;
                stacked_corners(tags, camera, *calibration, Some((k, minus)), None, lo)?;
                for r in 0..rows {
                    gradients[axis * rows + r] = (hi[r] - lo[r]) / (2.0 * placement_step);
                }
            }
            add_placement_terms(residual, rows, &covariance, gradients);
        }
    }
    // The calibration's error, shared by all the tags: the stacked corners'
    // sensitivity to each intrinsic parameter, then residual += sum_pq S_pq
    // g_p g_q^T over the rows.
    let intrinsics = uncertainty
        .intrinsics
        .unwrap_or_else(|| IntrinsicsSigma::estimated(calibration));
    let covariance = intrinsics.covariance_matrix();
    parameters.clear();
    parameters.resize(INTRINSIC_PARAMETERS * rows, 0.0);
    for param in 0..INTRINSIC_PARAMETERS {
        let step = intrinsic_step(param);
        stacked_corners(
            tags,
            camera,
            shift_intrinsic_parameter(calibration, param, step),
            None,
            None,
            hi,
        )?;
        stacked_corners(
            tags,
            camera,
            shift_intrinsic_parameter(calibration, param, -step),
            None,
            None,
            lo,
        )?;
        for r in 0..rows {
            parameters[param * rows + r] = (hi[r] - lo[r]) / (2.0 * step);
        }
    }
    add_intrinsic_terms(residual, rows, &covariance, parameters);

    // J^T R J, then the two-sided inverse.
    jtr.clear();
    jtr.resize(rows * 6, 0.0);
    for k in 0..rows {
        for c in 0..6 {
            jtr[k * 6 + c] = (0..rows)
                .map(|l| residual[k * rows + l] * columns[c * rows + l])
                .sum();
        }
    }
    let mut sandwich = [[0.0f64; 6]; 6];
    for (a, row) in sandwich.iter_mut().enumerate() {
        for (b, value) in row.iter_mut().enumerate() {
            *value = (0..rows)
                .map(|k| columns[a * rows + k] * jtr[k * 6 + b])
                .sum();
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
pub fn multi_tag_covariance_with(
    pose: &MultiTagPose,
    known_tags: &KnownTagPoses,
    calibration: &CameraCalibration,
    corner_sigma_px: f64,
    uncertainty: &PoseUncertainty,
) -> Option<PoseCovariance> {
    multi_tag_covariance_with_scratch(
        pose,
        known_tags,
        calibration,
        corner_sigma_px,
        uncertainty,
        &mut MultiTagCovarianceScratch::default(),
    )
}
