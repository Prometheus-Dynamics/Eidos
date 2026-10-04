use crate::{
    ArucoDetection2d, ArucoDetections, ArucoQuad, EidosResult, PointF, PointI, RefinedCorners,
};
use eidos_calibration::{
    CalibrationPointPair, CameraCalibration, Homography3, PixelCoordinate, Point2, Point3,
    RotationMatrix3, estimate_homography, project_camera_point, undistort_iter,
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

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TagPoses {
    pub items: Vec<TagPose>,
}

pub struct TagPoseEstimator {
    tag_size_meters: f32,
    poses: TagPoses,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TagPose {
    pub id: u32,
    pub translation: [f32; 3],
    pub rotation: [f32; 4],
}

impl TagPoseEstimator {
    pub fn new(tag_size_meters: f32) -> Self {
        Self {
            tag_size_meters,
            poses: TagPoses::default(),
        }
    }

    pub fn tag_size_meters(&self) -> f32 {
        self.tag_size_meters
    }

    pub fn apply(&mut self, args: PoseArgs<'_>) -> EidosResult<&TagPoses> {
        if self.tag_size_meters <= 0.0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "ArUco tag size must be positive",
            });
        }
        self.poses.items.clear();
        for detection in &args.detections.items {
            if let Some(pose) =
                estimate_tag_pose(detection, *args.calibration, self.tag_size_meters)
            {
                self.poses.items.push(pose);
            }
        }
        Ok(&self.poses)
    }

    /// Poses from sub-pixel corners: `args.corners.items[i]` (a
    /// [`crate::CornerRefiner`] output) replaces the integer quad of
    /// `args.detections.items[i]`. Writes into caller-held `poses`, without
    /// allocating once `poses.items` has grown to the detection count.
    pub fn apply_refined_into(
        &mut self,
        args: RefinedPoseArgs<'_>,
        poses: &mut TagPoses,
    ) -> EidosResult<()> {
        if self.tag_size_meters <= 0.0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "ArUco tag size must be positive",
            });
        }
        if args.corners.items.len() != args.detections.items.len() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "refined corners must hold one entry per detection",
            });
        }
        poses.items.clear();
        for (detection, refined) in args.detections.items.iter().zip(&args.corners.items) {
            if let Some(pose) = estimate_tag_pose_from_corners(
                detection.id,
                refined.corners,
                *args.calibration,
                self.tag_size_meters,
            ) {
                poses.items.push(pose);
            }
        }
        Ok(())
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
        let normalized = undistort_iter(
            calibration.intrinsics.normalize(PixelCoordinate {
                u: f64::from(corner.x),
                v: f64::from(corner.y),
            }),
            calibration.distortion,
            calibration.lens_model,
            calibration.undistort_iters,
        );
        *pair = CalibrationPointPair {
            object,
            image: normalized,
        };
    }
    estimate_homography(&pairs)
}

pub fn estimate_tag_pose(
    detection: &ArucoDetection2d,
    calibration: CameraCalibration,
    tag_size_meters: f32,
) -> Option<TagPose> {
    let h = estimate_tag_homography(detection, calibration, tag_size_meters)?;
    tag_pose_from_homography(detection.id, h)
}

/// [`estimate_tag_pose`] from sub-pixel corners in the detection's corner
/// order.
pub fn estimate_tag_pose_from_corners(
    id: u32,
    corners: [PointF; 4],
    calibration: CameraCalibration,
    tag_size_meters: f32,
) -> Option<TagPose> {
    let h = estimate_tag_homography_from_corners(corners, calibration, tag_size_meters)?;
    tag_pose_from_homography(id, h)
}

fn tag_pose_from_homography(id: u32, h: Homography3) -> Option<TagPose> {
    let (translation, rotation_matrix) = decompose_planar_homography(h)?;
    Some(TagPose {
        id,
        translation: [
            translation[0] as f32,
            translation[1] as f32,
            translation[2] as f32,
        ],
        rotation: quaternion_from_rotation_matrix(rotation_matrix),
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

fn decompose_planar_homography(h: Homography3) -> Option<([f64; 3], RotationMatrix3)> {
    let h1 = [h.m[0][0], h.m[1][0], h.m[2][0]];
    let h2 = [h.m[0][1], h.m[1][1], h.m[2][1]];
    let h3 = [h.m[0][2], h.m[1][2], h.m[2][2]];
    let n1 = vec3_norm(h1);
    let n2 = vec3_norm(h2);
    if !n1.is_finite() || !n2.is_finite() || n1 <= 1e-12 || n2 <= 1e-12 {
        return None;
    }
    let scale = 2.0 / (n1 + n2);
    let mut r1 = vec3_scale(h1, scale);
    let mut r2 = vec3_scale(h2, scale);
    let mut r3 = vec3_cross(r1, r2);
    let n3 = vec3_norm(r3);
    if !n3.is_finite() || n3 <= 1e-12 {
        return None;
    }
    r3 = vec3_scale(r3, 1.0 / n3);
    r2 = vec3_cross(r3, r1);
    let n2 = vec3_norm(r2);
    if !n2.is_finite() || n2 <= 1e-12 {
        return None;
    }
    r2 = vec3_scale(r2, 1.0 / n2);
    r1 = vec3_cross(r2, r3);
    Some((
        vec3_scale(h3, scale),
        RotationMatrix3 {
            m: [
                [r1[0], r2[0], r3[0]],
                [r1[1], r2[1], r3[1]],
                [r1[2], r2[2], r3[2]],
            ],
        },
    ))
}

fn vec3_norm(v: [f64; 3]) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

fn vec3_scale(v: [f64; 3], scale: f64) -> [f64; 3] {
    [v[0] * scale, v[1] * scale, v[2] * scale]
}

fn vec3_cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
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
