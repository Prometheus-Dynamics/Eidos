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
    KnownTagPoses, MultiTagPose, MultiTagPoseConfig, MultiTagPoseSolver, PixelCoordinate,
    PnpRefineConfig, Point2, Point3, RodriguesVector, RotationMatrix3, Se3Transform,
    SquarePoseSolution, TagCorners, Translation3, estimate_homography, project_camera_point,
    rodrigues_to_matrix, solve_square_pnp, unproject_pixel,
};
use eidos_core::EidosError;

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

    /// The covariance of the better pose from the corners' noise, for
    /// `corner_sigma_px` standard deviation of each corner coordinate (see
    /// [`pose_covariance`]); `None` when the pose is degenerate.
    pub fn covariance_best(
        &self,
        calibration: &CameraCalibration,
        tag_size_meters: f32,
        corner_sigma_px: f64,
    ) -> Option<PoseCovariance> {
        pose_covariance(
            self.solution.best.camera_from_object,
            f64::from(tag_size_meters),
            calibration,
            corner_sigma_px,
        )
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

/// The covariance of `camera_from_tag` (the tag's `side_m` square, in
/// `calibration`'s lens model) from the corners' noise: the eight corner
/// coordinates are independent with standard deviation `corner_sigma_px`,
/// so the pose's covariance is `sigma^2 (J^T J)^-1` for the Jacobian `J` of
/// the projected corners with respect to the six pose parameters, taken by
/// central differences. The corners' own errors, not the pose's
/// residuals, set the scale, so [`TagPoseSolution::residual_corner_sigma_px`]
/// is the natural `corner_sigma_px` when nothing better is known. `None`
/// for a corner behind the camera or a singular `J^T J` (a tag seen edge-on
/// along an axis it cannot be resolved along).
pub fn pose_covariance(
    camera_from_tag: Se3Transform,
    side_m: f64,
    calibration: &CameraCalibration,
    corner_sigma_px: f64,
) -> Option<PoseCovariance> {
    if !(side_m.is_finite() && side_m > 0.0 && corner_sigma_px.is_finite()) {
        return None;
    }
    const STEP: f64 = 1e-6;
    let objects = eidos_calibration::square_object_corners(side_m);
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
        let mut out = [0.0; 8];
        for (k, object) in objects.iter().enumerate() {
            let pixel = project_camera_point(
                eidos_calibration::transform_point(&pose, *object),
                *calibration,
            )?;
            out[2 * k] = pixel.u;
            out[2 * k + 1] = pixel.v;
        }
        Some(out)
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
    let variance = corner_sigma_px * corner_sigma_px;
    Some(inverse.map(|row| row.map(|value| value * variance)))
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
/// `camera_from_reference`, in the same order as [`pose_covariance`]) from
/// the corner noise of its inlier tags: the corners of every inlier tag
/// (`camera_from_reference * reference_from_tag` applied to its square) are
/// stacked, each coordinate with standard deviation `corner_sigma_px`, and
/// the covariance is `sigma^2 (J^T J)^-1` for their Jacobian. The joint
/// solve's Huber loss is not modelled: this is the Gauss-Newton covariance
/// at the solution, exact when no inlier is an outlier. `None` when the pose
/// is not valid, an inlier has no known tag, or the system is singular.
pub fn multi_tag_covariance(
    pose: &MultiTagPose,
    known_tags: &KnownTagPoses,
    calibration: &CameraCalibration,
    corner_sigma_px: f64,
) -> Option<PoseCovariance> {
    if !pose.valid || !(corner_sigma_px.is_finite() && corner_sigma_px > 0.0) {
        return None;
    }
    // Each inlier tag's square, in the reference frame's own tag poses.
    let mut squares = Vec::new();
    for tag in pose.tags.iter().filter(|tag| tag.inlier) {
        let known = known_tags.tag(tag.id)?;
        squares.push((
            eidos_calibration::square_object_corners(known.side),
            known.reference_from_tag,
        ));
    }
    if squares.is_empty() {
        return None;
    }
    const STEP: f64 = 1e-6;
    let rows = 8 * squares.len();
    let project = |delta: [f64; 6]| -> Option<Vec<f64>> {
        let w = RodriguesVector {
            x: delta[0],
            y: delta[1],
            z: delta[2],
        };
        let rotation = mat3_mul(
            rodrigues_to_matrix(w).m,
            pose.camera_from_reference.rotation.m,
        );
        let camera_from_reference = Se3Transform {
            rotation: RotationMatrix3 { m: rotation },
            translation: Translation3 {
                x: pose.camera_from_reference.translation.x + delta[3],
                y: pose.camera_from_reference.translation.y + delta[4],
                z: pose.camera_from_reference.translation.z + delta[5],
            },
        };
        let mut out = Vec::with_capacity(rows);
        for (objects, reference_from_tag) in &squares {
            let camera_from_tag =
                eidos_calibration::se3_compose(camera_from_reference, *reference_from_tag);
            for object in objects {
                let pixel = project_camera_point(
                    eidos_calibration::transform_point(&camera_from_tag, *object),
                    *calibration,
                )?;
                out.push(pixel.u);
                out.push(pixel.v);
            }
        }
        Some(out)
    };
    let mut columns = vec![vec![0.0f64; rows]; 6];
    for (j, column) in columns.iter_mut().enumerate() {
        let mut plus = [0.0; 6];
        let mut minus = [0.0; 6];
        plus[j] = STEP;
        minus[j] = -STEP;
        let (hi, lo) = (project(plus)?, project(minus)?);
        for k in 0..rows {
            column[k] = (hi[k] - lo[k]) / (2.0 * STEP);
        }
    }
    let mut normal = [[0.0f64; 6]; 6];
    for (i, row) in normal.iter_mut().enumerate() {
        for (j, value) in row.iter_mut().enumerate() {
            *value = columns[i].iter().zip(&columns[j]).map(|(a, b)| a * b).sum();
        }
    }
    let inverse = invert6(normal)?;
    let variance = corner_sigma_px * corner_sigma_px;
    Some(inverse.map(|row| row.map(|value| value * variance)))
}
