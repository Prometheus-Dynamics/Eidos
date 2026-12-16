//! The tag-pose outputs on synthetic cameras with both lens models: per-tag
//! solutions (corners, both IPPE poses, errors, ambiguity), the multi-tag
//! camera pose in a reference frame (RMS, ids used, rig pose), and the
//! optical / FLU frame helpers.

use eidos_aruco::{
    ArucoDetection2d, ArucoDetections, ArucoQuad, CameraCalibration, CameraExtrinsics,
    CameraIntrinsics, DistortionCoefficients, KnownTag, KnownTagPoses, LensModel, MultiTagPose,
    MultiTagPoseArgs, MultiTagPoseConfig, MultiTagPoseEstimator, PointF, PointI, RefinedCorners,
    RefinedQuad, TagCornersArgs, TagPoseEstimator, TagPoseSolution, TagPoseSolutions,
};
use eidos_calibration::{
    AMBIGUITY_ERROR_FLOOR_PX, CalibrationStatus, MultiTagTagPose, PixelCoordinate, Point3,
    PoseCandidate, Quaternion, RodriguesVector, RotationMatrix3, Se3Transform, SquarePoseSolution,
    Translation3, flu_from_optical, flu_pose_from_optical, optical_from_flu, optical_pose_from_flu,
    project_camera_point_checked, rodrigues_to_matrix, rotation_angle_between,
    rotation_matrix_from_quaternion, se3_compose, se3_inverse, se3_quaternion,
    square_object_corners, transform_point,
};

const WIDTH: f64 = 1280.0;
const HEIGHT: f64 = 800.0;
const SIDE: f64 = 0.165;

/// Pinhole with Brown-Conrady coefficients of a wide-ish lens.
fn pinhole() -> CameraCalibration {
    CameraCalibration {
        intrinsics: CameraIntrinsics::new(910.0, 908.0, 637.0, 402.0),
        distortion: DistortionCoefficients {
            k1: -0.29,
            k2: 0.11,
            k3: -0.02,
            p1: 0.0009,
            p2: -0.0006,
            ..DistortionCoefficients::default()
        },
        undistort_iters: 5,
        lens_model: LensModel::Pinhole,
    }
}

/// Equidistant fisheye for a wide lens at 1280x800.
fn fisheye() -> CameraCalibration {
    CameraCalibration {
        intrinsics: CameraIntrinsics::new(430.0, 431.0, 641.5, 398.25),
        distortion: DistortionCoefficients {
            k1: -0.035,
            k2: 0.006,
            k3: -0.0021,
            k4: 0.0003,
            ..DistortionCoefficients::default()
        },
        undistort_iters: 5,
        lens_model: LensModel::Fisheye,
    }
}

struct Rng(u64);

impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.uniform()
    }

    fn normal(&mut self) -> f64 {
        let u1 = self.uniform().max(1e-12);
        let u2 = self.uniform();
        (-2.0 * u1.ln()).sqrt() * (2.0 * core::f64::consts::PI * u2).cos()
    }
}

fn rotation(axis: [f64; 3], angle: f64) -> RotationMatrix3 {
    let n = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    rodrigues_to_matrix(RodriguesVector {
        x: axis[0] / n * angle,
        y: axis[1] / n * angle,
        z: axis[2] / n * angle,
    })
}

fn mul(a: RotationMatrix3, b: RotationMatrix3) -> RotationMatrix3 {
    se3_compose(pose(a, [0.0; 3]), pose(b, [0.0; 3])).rotation
}

fn pose(rotation: RotationMatrix3, t: [f64; 3]) -> Se3Transform {
    Se3Transform {
        rotation,
        translation: Translation3 {
            x: t[0],
            y: t[1],
            z: t[2],
        },
    }
}

/// A tag facing the camera, `distance` metres away along `direction` (a
/// unit vector), tilted by up to `max_tilt` and rolled at random.
fn tag_in_camera(rng: &mut Rng, max_off: f64, distance: (f64, f64), max_tilt: f64) -> Se3Transform {
    let off = rng.range(0.0, max_off);
    let azimuth = rng.range(0.0, 2.0 * core::f64::consts::PI);
    let d = rng.range(distance.0, distance.1);
    let dir = [
        off.sin() * azimuth.cos(),
        off.sin() * azimuth.sin(),
        off.cos(),
    ];
    // The tag's +z (into the marker) turned onto the viewing ray, so the
    // marker faces the camera.
    let axis = [-dir[1], dir[0], 0.0];
    let s = (axis[0] * axis[0] + axis[1] * axis[1]).sqrt();
    let facing = if s < 1e-12 {
        if dir[2] > 0.0 {
            rotation([0.0, 0.0, 1.0], 0.0)
        } else {
            rotation([1.0, 0.0, 0.0], core::f64::consts::PI)
        }
    } else {
        rotation(axis, s.atan2(dir[2]))
    };
    let tilt_axis = rng.range(0.0, 2.0 * core::f64::consts::PI);
    let tilt = rotation(
        [tilt_axis.cos(), tilt_axis.sin(), 0.0],
        rng.range(0.0, max_tilt),
    );
    let roll = rotation([0.0, 0.0, 1.0], rng.range(-3.1, 3.1));
    pose(
        mul(facing, mul(tilt, roll)),
        [dir[0] * d, dir[1] * d, dir[2] * d],
    )
}

/// The angle, in degrees, between the marker's normal and the viewing ray.
fn incidence_deg(camera_from_tag: &Se3Transform) -> f64 {
    let t = &camera_from_tag.translation;
    let norm = (t.x * t.x + t.y * t.y + t.z * t.z).sqrt();
    let m = camera_from_tag.rotation.m;
    let normal = [m[0][2], m[1][2], m[2][2]];
    let cos = ((normal[0] * t.x + normal[1] * t.y + normal[2] * t.z) / norm).abs();
    cos.min(1.0).acos().to_degrees()
}

/// The four corners of a tag in the image, or `None` unless all four are in
/// front of the camera and inside the frame.
fn render(
    camera_from_tag: &Se3Transform,
    calibration: &CameraCalibration,
) -> Option<[PixelCoordinate; 4]> {
    let mut out = [PixelCoordinate { u: 0.0, v: 0.0 }; 4];
    for (dst, corner) in out.iter_mut().zip(square_object_corners(SIDE)) {
        let p =
            project_camera_point_checked(transform_point(camera_from_tag, corner), calibration)?;
        if !(0.0..WIDTH).contains(&p.u) || !(0.0..HEIGHT).contains(&p.v) {
            return None;
        }
        *dst = p;
    }
    Some(out)
}

/// The smallest distance from a corner to the frame's edge, in pixels.
fn edge_margin(corners: &[PixelCoordinate; 4]) -> f64 {
    corners
        .iter()
        .map(|p| p.u.min(WIDTH - p.u).min(p.v).min(HEIGHT - p.v))
        .fold(f64::INFINITY, f64::min)
}

fn add_noise(corners: &mut [PixelCoordinate; 4], rng: &mut Rng, sigma: f64) {
    for corner in corners {
        corner.u += sigma * rng.normal();
        corner.v += sigma * rng.normal();
    }
}

fn to_refined(corners: &[PixelCoordinate; 4]) -> [PointF; 4] {
    corners.map(|p| PointF {
        x: p.u as f32,
        y: p.v as f32,
    })
}

/// The per-tag solution of one detection with the given corners.
fn solve_tag(
    id: u32,
    corners: &[PixelCoordinate; 4],
    calibration: &CameraCalibration,
) -> TagPoseSolution {
    let detections = ArucoDetections {
        items: vec![ArucoDetection2d {
            id,
            rotation: 0,
            hamming_distance: 0,
            quad: ArucoQuad {
                corners: [PointI { x: 0, y: 0 }; 4],
            },
        }],
    };
    let refined = RefinedCorners {
        items: vec![RefinedQuad {
            corners: to_refined(corners),
            refined: true,
        }],
    };
    let mut out = TagPoseSolutions::default();
    TagPoseEstimator::new(SIDE as f32)
        .apply_solutions_into(
            TagCornersArgs {
                detections: &detections,
                corners: Some(&refined),
                calibration,
            },
            &mut out,
        )
        .expect("solve");
    assert_eq!(out.status, CalibrationStatus::Calibrated);
    out.items.pop().expect("a solution")
}

fn translation_distance(a: &Se3Transform, b: &Se3Transform) -> f64 {
    let dx = a.translation.x - b.translation.x;
    let dy = a.translation.y - b.translation.y;
    let dz = a.translation.z - b.translation.z;
    (dx * dx + dy * dy + dz * dz).sqrt()
}

fn assert_pose_close(a: &Se3Transform, b: &Se3Transform, rotation_tol: f64, translation_tol: f64) {
    let rot = rotation_angle_between(&a.rotation, &b.rotation);
    let trans = translation_distance(a, b);
    assert!(
        rot < rotation_tol && trans < translation_tol,
        "rotation {rot} rad (tol {rotation_tol}), translation {trans} (tol {translation_tol})"
    );
}

fn median(values: &mut [f64]) -> f64 {
    values.sort_by(f64::total_cmp);
    values[values.len() / 2]
}

#[test]
fn per_tag_solutions_recover_strong_angle_and_edge_tags_on_both_lenses() {
    let mut rng = Rng(0x7a9_0001);
    // Off-axis angles that put tags near the frame's edge on both lenses.
    for (calibration, max_off, max_tilt) in [(pinhole(), 0.62, 1.0), (fisheye(), 0.95, 1.1)] {
        let lens = calibration.lens_model;
        let mut checked = 0;
        let mut near_edge_strong = 0;
        let mut clear_flips = 0;
        let mut strong_angle = 0;
        while checked < 150 {
            let truth = tag_in_camera(&mut rng, max_off, (0.4, 3.0), max_tilt);
            let Some(corners) = render(&truth, &calibration) else {
                continue;
            };
            let solution = solve_tag(7, &corners, &calibration);
            assert_eq!(solution.id, 7);
            for (got, want) in solution.corners.iter().zip(&corners) {
                assert!((got.u - want.u).abs() < 1e-3 && (got.v - want.v).abs() < 1e-3);
            }

            // The better pose recovers the truth, noise-free (corners pass
            // through f32, about 6e-5 px at this scale).
            assert_pose_close(&solution.camera_from_tag_best(), &truth, 1e-4, 1e-4);
            assert!(solution.reprojection_error_px() < 1e-3, "{lens:?}");

            // The best and its tag pose agree, and the quaternion is [x, y, z, w].
            let best = solution.camera_from_tag_best();
            let tag = solution.tag_pose();
            let q = se3_quaternion(&best);
            let stored = [
                tag.rotation[0],
                tag.rotation[1],
                tag.rotation[2],
                tag.rotation[3],
            ]
            .map(f64::from);
            assert!(
                (stored[0] - q.x).abs() < 1e-5
                    && (stored[1] - q.y).abs() < 1e-5
                    && (stored[2] - q.z).abs() < 1e-5
                    && (stored[3] - q.w).abs() < 1e-5,
                "{stored:?} vs {q:?}"
            );

            // The ambiguity is in range; the alternative is the other IPPE
            // branch, and a clear flip is clearly rejected.
            let ambiguity = solution.ambiguity();
            assert!((0.0..=1.0).contains(&ambiguity), "{ambiguity}");
            if let Some(alternative) = solution.camera_from_tag_alternative() {
                let alt_rms = solution
                    .alternative_reprojection_error_px()
                    .expect("alternative");
                assert!(alt_rms >= solution.reprojection_error_px());
                if alt_rms > 1.0 {
                    clear_flips += 1;
                    assert!(
                        rotation_angle_between(&alternative.rotation, &truth.rotation)
                            > 2f64.to_radians(),
                        "the alternative is the other branch"
                    );
                    // The best fits to rounding, so the ratio is the noise
                    // floor's over the alternative's error (0.19 at 1 px).
                    let floor = AMBIGUITY_ERROR_FLOOR_PX;
                    let bound = (floor * floor / (alt_rms * alt_rms + floor * floor)).sqrt();
                    assert!(
                        ambiguity <= bound + 1e-6,
                        "{lens:?}: ambiguity {ambiguity} with alternative {alt_rms} px"
                    );
                }
            }

            if edge_margin(&corners) < 60.0 {
                near_edge_strong += 1;
            }
            if incidence_deg(&truth) > 50.0 {
                strong_angle += 1;
            }
            checked += 1;
        }
        assert!(
            near_edge_strong >= 10,
            "{lens:?}: {near_edge_strong} tags near the edge"
        );
        assert!(
            strong_angle >= 15,
            "{lens:?}: {strong_angle} tags at strong angles"
        );
        assert!(clear_flips >= 10, "{lens:?}: {clear_flips} clear flips");
    }
}

#[test]
fn noisy_corners_keep_the_pose_and_the_ambiguity_follows_the_geometry() {
    let mut rng = Rng(0x7a9_0002);
    for calibration in [pinhole(), fisheye()] {
        let lens = calibration.lens_model;
        let mut frontal_near = 0;
        let mut frontal_flips = 0;
        let mut frontal_flip_ambiguous = 0;
        let mut oblique_ambiguity = Vec::new();
        let mut oblique_rotation = Vec::new();
        while frontal_near + frontal_flips < 60 || oblique_ambiguity.len() < 60 {
            let truth = tag_in_camera(&mut rng, 0.3, (1.0, 4.0), 1.1);
            let incidence = incidence_deg(&truth);
            let frontal = incidence < 10.0;
            let oblique = (45.0..70.0).contains(&incidence) && truth.translation.z < 1.5;
            if !frontal && !oblique {
                continue;
            }
            let Some(mut corners) = render(&truth, &calibration) else {
                continue;
            };
            add_noise(&mut corners, &mut rng, 0.3);
            let solution = solve_tag(3, &corners, &calibration);
            let ambiguity = solution.ambiguity();
            assert!((0.0..=1.0).contains(&ambiguity), "{lens:?}: {ambiguity}");
            if frontal && frontal_near + frontal_flips < 60 {
                // A head-on tag's alternative is its other IPPE branch, never
                // a copy of the best pose. Within 3 degrees of it the two are
                // nearly one pose and the ambiguity is at most half the error
                // ratio (`SAME_POSE_CHORD2` in eidos-calibration's pnp);
                // further apart it is a real flip, which the corners may or
                // may not resolve.
                let gap = rotation_angle_between(
                    &solution
                        .camera_from_tag_alternative()
                        .expect("the other branch")
                        .rotation,
                    &solution.camera_from_tag_best().rotation,
                );
                assert!(gap > 0.0, "{lens:?}: a copy of the best pose");
                if gap >= 3f64.to_radians() {
                    frontal_flips += 1;
                    if ambiguity > 0.3 {
                        frontal_flip_ambiguous += 1;
                    }
                } else {
                    assert!(
                        ambiguity <= 0.5 + 1e-9,
                        "{lens:?}: {ambiguity} at {gap} rad"
                    );
                    frontal_near += 1;
                }
            } else if oblique && oblique_ambiguity.len() < 60 {
                oblique_ambiguity.push(ambiguity);
                let rot = rotation_angle_between(
                    &solution.camera_from_tag_best().rotation,
                    &truth.rotation,
                );
                oblique_rotation.push(rot.to_degrees());
            }
        }
        let oblique_median = median(&mut oblique_ambiguity);
        let rotation_median = median(&mut oblique_rotation);
        // Nearly every real head-on flip is reported as ambiguous.
        assert!(
            frontal_flips >= 30,
            "{lens:?}: {frontal_flips} head-on flips"
        );
        assert!(
            frontal_flip_ambiguous * 4 >= frontal_flips * 3,
            "{lens:?}: {frontal_flip_ambiguous} of {frontal_flips} fronto-parallel flips ambiguous"
        );
        assert!(
            oblique_median < 0.2,
            "{lens:?}: oblique median ambiguity {oblique_median}"
        );
        assert!(
            rotation_median < 1.5,
            "{lens:?}: oblique median rotation error {rotation_median} deg"
        );
    }
}

/// The rotation whose columns are the reference frame's images of the rig
/// axes: rig `x` is reference `z`, rig `y` is reference `x`, rig `z` is
/// reference `y`.
fn rotation_matrix_from_rig_axes() -> RotationMatrix3 {
    RotationMatrix3 {
        m: [[0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]],
    }
}

/// Four tags on a wall 3 m in front of the reference origin.
fn wall_tags() -> KnownTagPoses {
    let tag = |id: u32, x: f64, y: f64| KnownTag {
        id,
        side: SIDE,
        reference_from_tag: pose(rotation([0.0, 1.0, 0.0], 0.2 * x), [x, y, 3.0]),
        placement: None,
    };
    KnownTagPoses::new(vec![
        tag(0, -1.2, -0.3),
        tag(1, -0.4, 0.4),
        tag(2, 0.5, -0.2),
        tag(3, 1.3, 0.3),
    ])
}

/// Each visible wall tag's id and corners for the camera at
/// `reference_from_camera`.
fn wall_view(
    known: &KnownTagPoses,
    reference_from_camera: &Se3Transform,
    calibration: &CameraCalibration,
) -> Vec<(u32, [PixelCoordinate; 4])> {
    let camera_from_reference = se3_inverse(*reference_from_camera);
    known
        .tags
        .iter()
        .filter_map(|tag| {
            let camera_from_tag = se3_compose(camera_from_reference, tag.reference_from_tag);
            render(&camera_from_tag, calibration).map(|corners| (tag.id, corners))
        })
        .collect()
}

#[test]
fn multi_tag_pose_recovers_the_camera_and_rig_in_the_reference_frame_on_both_lenses() {
    let known = wall_tags();
    // The rig is the body; the camera sits on it, 0.5 m up and turned.
    let extrinsics =
        CameraExtrinsics::from_flu_pose(pose(rotation([0.0, 0.0, 1.0], 0.1), [0.2, 0.0, 0.5]));
    let mut rng = Rng(0x7a9_0003);
    for calibration in [pinhole(), fisheye()] {
        let lens = calibration.lens_model;
        let mut estimator =
            MultiTagPoseEstimator::new(known.clone(), MultiTagPoseConfig::default());
        let mut out = MultiTagPose::default();
        out.tags.reserve(8);
        for sigma in [0.0, 0.3] {
            let mut rotation_errors = Vec::new();
            let mut translation_errors = Vec::new();
            for _ in 0..25 {
                // A rig pose in the reference frame, near the origin, turned up
                // to 0.2 rad about a random axis.
                let axis = [
                    rng.range(-1.0, 1.0),
                    rng.range(-1.0, 1.0),
                    rng.range(-1.0, 1.0),
                ];
                let turn = rng.range(-0.2, 0.2);
                // The rig's x is the camera's forward: the rig frame's x maps to the
                // reference frame's z, its y to x and its z to y, so the camera
                // looks down the wall at the origin.
                let rig_in_reference = rotation_matrix_from_rig_axes();
                let reference_from_rig = pose(
                    mul(rotation(axis, turn), rig_in_reference),
                    [
                        rng.range(-0.3, 0.3),
                        rng.range(-0.2, 0.2),
                        rng.range(-0.3, 0.3),
                    ],
                );
                let reference_from_camera =
                    se3_compose(reference_from_rig, extrinsics.rig_from_camera);
                let mut view = wall_view(&known, &reference_from_camera, &calibration);
                assert!(view.len() >= 2, "{lens:?}: {} tags visible", view.len());
                for (_, corners) in &mut view {
                    if sigma > 0.0 {
                        add_noise(corners, &mut rng, sigma);
                    }
                }
                let detections = ArucoDetections {
                    items: view
                        .iter()
                        .map(|(id, _)| ArucoDetection2d {
                            id: *id,
                            rotation: 0,
                            hamming_distance: 0,
                            quad: ArucoQuad {
                                corners: [PointI { x: 0, y: 0 }; 4],
                            },
                        })
                        .collect(),
                };
                let refined = RefinedCorners {
                    items: view
                        .iter()
                        .map(|(_, corners)| RefinedQuad {
                            corners: to_refined(corners),
                            refined: true,
                        })
                        .collect(),
                };
                estimator
                    .apply_into(
                        MultiTagPoseArgs {
                            tags: TagCornersArgs {
                                detections: &detections,
                                corners: Some(&refined),
                                calibration: &calibration,
                            },
                            extrinsics: Some(&extrinsics),
                        },
                        &mut out,
                    )
                    .expect("solve");
                assert!(out.valid, "{lens:?}: no pose");
                assert_eq!(out.status, CalibrationStatus::Calibrated);
                assert_eq!(out.unknown_tags, 0);

                // The camera in the reference frame, and the rig.
                let rig = out.reference_from_rig.expect("rig pose with extrinsics");
                if sigma == 0.0 {
                    assert_pose_close(
                        &out.reference_from_camera,
                        &reference_from_camera,
                        1e-5,
                        1e-5,
                    );
                    assert_pose_close(&rig, &reference_from_rig, 1e-5, 1e-5);
                } else {
                    rotation_errors.push(rotation_angle_between(
                        &out.reference_from_camera.rotation,
                        &reference_from_camera.rotation,
                    ));
                    translation_errors.push(translation_distance(
                        &out.reference_from_camera,
                        &reference_from_camera,
                    ));
                }

                // Every visible tag is used, and the RMS is in pixels.
                let mut used: Vec<u32> = out.used_tag_ids().collect();
                used.sort_unstable();
                let mut visible: Vec<u32> = view.iter().map(|(id, _)| *id).collect();
                visible.sort_unstable();
                if sigma == 0.0 {
                    assert_eq!(used, visible, "{lens:?}");
                    assert!(out.rms_px < 1e-3, "{lens:?}: rms {} px", out.rms_px);
                } else {
                    assert!(used.len() >= 2, "{lens:?}: used {used:?}");
                    assert!(out.rms_px < 1.0, "{lens:?}: rms {} px", out.rms_px);
                }
                assert_eq!(out.inlier_tags as usize, used.len());
            }
            if sigma > 0.0 {
                // 0.3 px corner noise on a 0.165 m tag at 3 m moves the depth by about
                // 1.5 % of the distance: 2 to 4 cm here.
                let rotation_median = median(&mut rotation_errors).to_degrees();
                let translation_median = median(&mut translation_errors);
                assert!(
                    rotation_median < 0.5,
                    "{lens:?}: median rotation {rotation_median} deg"
                );
                assert!(
                    translation_median < 0.05,
                    "{lens:?}: median translation {translation_median} m"
                );
            }
        }
    }
}

#[test]
fn optical_and_flu_frame_helpers_round_trip() {
    let point = |x: f64, y: f64, z: f64| Point3 { x, y, z };
    let close = |a: Point3, b: Point3| {
        (a.x - b.x).abs() < 1e-12 && (a.y - b.y).abs() < 1e-12 && (a.z - b.z).abs() < 1e-12
    };

    // Optical right is FLU left, optical down is FLU down, optical forward
    // is FLU forward.
    assert!(close(
        transform_point(&flu_from_optical(), point(1.0, 0.0, 0.0)),
        point(0.0, -1.0, 0.0)
    ));
    assert!(close(
        transform_point(&flu_from_optical(), point(0.0, 1.0, 0.0)),
        point(0.0, 0.0, -1.0)
    ));
    assert!(close(
        transform_point(&flu_from_optical(), point(0.0, 0.0, 1.0)),
        point(1.0, 0.0, 0.0)
    ));

    // The inverse, and the pose conversions.
    let identity = se3_compose(flu_from_optical(), optical_from_flu());
    assert_pose_close(
        &identity,
        &pose(
            RotationMatrix3 {
                m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            },
            [0.0; 3],
        ),
        1e-12,
        1e-12,
    );

    let camera_pose = pose(rotation([1.0, 2.0, 3.0], 0.7), [0.4, -0.2, 1.1]);
    let flu_pose = flu_pose_from_optical(camera_pose);
    assert_pose_close(&optical_pose_from_flu(flu_pose), &camera_pose, 1e-12, 1e-12);
    // The same point lands in the same place in either convention.
    let p = point(0.3, -0.1, 2.0);
    let through_optical = transform_point(&camera_pose, p);
    let through_flu = transform_point(&flu_pose, transform_point(&flu_from_optical(), p));
    assert!(close(through_optical, through_flu));

    // The rig extrinsics from a FLU pose are the optical pose.
    let rig_flu = pose(rotation([0.0, 0.0, 1.0], 0.1), [0.2, 0.0, 0.5]);
    let extrinsics = CameraExtrinsics::from_flu_pose(rig_flu);
    assert_pose_close(
        &extrinsics.rig_from_camera,
        &optical_pose_from_flu(rig_flu),
        1e-12,
        1e-12,
    );

    // Quaternions: (w, x, y, z), unit, and back to the same rotation.
    let turn = pose(rotation([0.0, 0.0, 1.0], 0.7), [0.0; 3]);
    let q: Quaternion = se3_quaternion(&turn);
    assert!((q.w - (0.35f64).cos()).abs() < 1e-12, "{q:?}");
    assert!((q.z - (0.35f64).sin()).abs() < 1e-12, "{q:?}");
    assert!((q.w * q.w + q.x * q.x + q.y * q.y + q.z * q.z - 1.0).abs() < 1e-12);
    let back = rotation_matrix_from_quaternion(q);
    assert!(rotation_angle_between(&back, &turn.rotation) < 1e-12);
}

#[test]
fn pose_covariance_predicts_the_spread_of_noisy_solutions() {
    let mut rng = Rng(0x7a9_0003);
    let calibration = pinhole();
    let truth = pose(rotation([0.0, 1.0, 0.0], 0.3), [0.05, -0.02, 1.2]);
    let clean = render(&truth, &calibration).expect("visible tag");
    let sigma = 0.5;
    // Corner noise alone: the default also covers the floor, calibration and
    // tag size, which this spread check does not model.
    let noise_only = eidos_aruco::PoseUncertainty::corner_noise_only();
    let predicted =
        eidos_aruco::pose_covariance_with(truth, SIDE, &calibration, sigma, &noise_only)
            .expect("a well-posed tag has a covariance");
    let scaled =
        eidos_aruco::pose_covariance_with(truth, SIDE, &calibration, 2.0 * sigma, &noise_only)
            .expect("covariance");
    for i in 0..6 {
        for j in 0..6 {
            assert!(
                (predicted[i][j] - predicted[j][i]).abs() <= 1e-12 * (1.0 + predicted[i][j].abs())
            );
            assert!(
                (scaled[i][j] - 4.0 * predicted[i][j]).abs() <= 1e-9 * (1.0 + scaled[i][j].abs())
            );
        }
        assert!(predicted[i][i] > 0.0, "diagonal {i}");
    }
    let (mut dx, mut dz) = (Vec::new(), Vec::new());
    for _ in 0..400 {
        let mut corners = clean;
        add_noise(&mut corners, &mut rng, sigma);
        let solution = solve_tag(3, &corners, &calibration);
        let found = solution.camera_from_tag_best().translation;
        dx.push(found.x - truth.translation.x);
        dz.push(found.z - truth.translation.z);
    }
    let spread = |values: &[f64]| {
        let mean = values.iter().sum::<f64>() / values.len() as f64;
        (values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (values.len() - 1) as f64).sqrt()
    };
    let ratio_x = spread(&dx) / predicted[3][3].sqrt();
    let ratio_z = spread(&dz) / predicted[5][5].sqrt();
    assert!((0.8..1.25).contains(&ratio_x), "x spread ratio {ratio_x}");
    assert!((0.8..1.25).contains(&ratio_z), "z spread ratio {ratio_z}");
}

#[test]
fn default_pose_covariance_covers_a_calibration_offset_the_corner_noise_does_not() {
    // The pose is solved with an assumed calibration that is off by a
    // self-calibration's usual amount, from exact corners: the error is all
    // calibration error, which the corner noise alone does not cover.
    let calibration = pinhole();
    let mut assumed = calibration;
    assumed.intrinsics.cx += 10.0;
    assumed.intrinsics.fx *= 1.005;
    let truth = pose(rotation([0.0, 1.0, 0.0], 0.3), [0.05, -0.02, 1.2]);
    let clean = render(&truth, &calibration).expect("visible tag");
    let solution = solve_tag(3, &clean, &assumed);
    let estimate = solution.camera_from_tag_best();
    let sigma = solution.residual_corner_sigma_px();
    let honest = solution
        .covariance_best(&assumed, SIDE as f32, sigma)
        .expect("a covariance");
    let noise_only = eidos_aruco::pose_covariance_with(
        estimate,
        SIDE,
        &assumed,
        sigma,
        &eidos_aruco::PoseUncertainty::corner_noise_only(),
    )
    .expect("a covariance");
    let error = [
        truth.translation.x - estimate.translation.x,
        truth.translation.y - estimate.translation.y,
        truth.translation.z - estimate.translation.z,
    ];
    let within =
        |cov: &[[f64; 6]; 6]| (0..3).all(|i| error[i].abs() <= 3.0 * cov[3 + i][3 + i].sqrt());
    assert!(within(&honest), "default: error {error:?}, cov {honest:?}");
    assert!(
        !within(&noise_only),
        "the corner noise alone should not cover the calibration error {error:?}"
    );
}

#[test]
fn left_perturbation_covariance_predicts_the_spread_of_noisy_solutions() {
    // The solutions' errors as left perturbations in the camera frame,
    // `exp([w, v]^) A_from_B = A_hat`, re-expressed from the library's
    // covariance by `left_perturbation_covariance`: the Monte Carlo spread
    // of the noisy solutions must match the predicted diagonal.
    let mut rng = Rng(0x7a9_0005);
    let calibration = pinhole();
    let truth = pose(rotation([0.0, 1.0, 0.0], 0.3), [0.05, -0.02, 1.2]);
    let clean = render(&truth, &calibration).expect("visible tag");
    let sigma = 0.5;
    let noise_only = eidos_aruco::PoseUncertainty::corner_noise_only();
    let t = truth.translation;
    let predicted = eidos_aruco::left_perturbation_covariance(
        &eidos_aruco::pose_covariance_with(truth, SIDE, &calibration, sigma, &noise_only)
            .expect("covariance"),
        [t.x, t.y, t.z],
    );
    let mut samples: Vec<[f64; 6]> = Vec::new();
    for _ in 0..400 {
        let mut corners = clean;
        add_noise(&mut corners, &mut rng, sigma);
        let estimate = solve_tag(3, &corners, &calibration).camera_from_tag_best();
        // A_hat A^-1 = exp([w, v]^): the log, rotation first.
        let relative =
            eidos_calibration::se3_compose(estimate, eidos_calibration::se3_inverse(truth));
        let xi = eidos_calibration::se3_log(relative);
        samples.push([xi[3], xi[4], xi[5], xi[0], xi[1], xi[2]]);
    }
    let n = samples.len() as f64;
    let mean: [f64; 6] = std::array::from_fn(|k| samples.iter().map(|x| x[k]).sum::<f64>() / n);
    for k in 0..6 {
        let variance = samples
            .iter()
            .map(|x| (x[k] - mean[k]).powi(2))
            .sum::<f64>()
            / (n - 1.0);
        let ratio = variance / predicted[k][k];
        assert!(
            (0.7..1.4).contains(&ratio),
            "diagonal {k}: spread ratio {ratio}"
        );
    }
}

#[test]
fn multi_tag_covariance_predicts_the_spread_of_the_joint_pose() {
    // Corner noise alone; the default also covers the calibration, tag size
    // and placement, which this spread check does not model.
    let mut rng = Rng(0x7a9_0004);
    let known = wall_tags();
    let calibration = pinhole();
    let identity = RotationMatrix3 {
        m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
    };
    let reference_from_camera = pose(identity, [0.0, 0.0, 0.0]);
    let camera_from_reference = se3_inverse(reference_from_camera);
    let clean = wall_view(&known, &reference_from_camera, &calibration);
    assert_eq!(clean.len(), 4, "all wall tags visible");
    let sigma = 0.5;
    let predicted = eidos_aruco::multi_tag_covariance_with(
        &joint_truth(&known, &camera_from_reference, &calibration),
        &known,
        &calibration,
        sigma,
        &eidos_aruco::PoseUncertainty::corner_noise_only(),
    )
    .expect("a joint covariance");
    let mut estimator = MultiTagPoseEstimator::new(known.clone(), MultiTagPoseConfig::default());
    let mut out = MultiTagPose::default();
    let (mut dx, mut dz) = (Vec::new(), Vec::new());
    for _ in 0..300 {
        let mut view = clean.clone();
        for (_, corners) in &mut view {
            add_noise(corners, &mut rng, sigma);
        }
        let detections = ArucoDetections {
            items: view
                .iter()
                .map(|(id, _)| ArucoDetection2d {
                    id: *id,
                    rotation: 0,
                    hamming_distance: 0,
                    quad: ArucoQuad {
                        corners: [PointI { x: 0, y: 0 }; 4],
                    },
                })
                .collect(),
        };
        let refined = RefinedCorners {
            items: view
                .iter()
                .map(|(_, corners)| RefinedQuad {
                    corners: to_refined(corners),
                    refined: true,
                })
                .collect(),
        };
        estimator
            .apply_into(
                MultiTagPoseArgs {
                    tags: TagCornersArgs {
                        detections: &detections,
                        corners: Some(&refined),
                        calibration: &calibration,
                    },
                    extrinsics: None,
                },
                &mut out,
            )
            .expect("solve");
        assert!(out.valid, "joint solve valid");
        dx.push(out.camera_from_reference.translation.x - camera_from_reference.translation.x);
        dz.push(out.camera_from_reference.translation.z - camera_from_reference.translation.z);
    }
    let spread = |values: &[f64]| {
        let mean = values.iter().sum::<f64>() / values.len() as f64;
        (values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (values.len() - 1) as f64).sqrt()
    };
    let ratio_x = spread(&dx) / predicted[3][3].sqrt();
    let ratio_z = spread(&dz) / predicted[5][5].sqrt();
    assert!(
        (0.7..1.4).contains(&ratio_x),
        "joint x spread ratio {ratio_x}"
    );
    assert!(
        (0.7..1.4).contains(&ratio_z),
        "joint z spread ratio {ratio_z}"
    );
}

/// The solved-pose shell the covariance reads: its valid flag, the joint pose
/// and the inlier tags, with their own poses from the noise-free view.
fn joint_truth(
    known: &KnownTagPoses,
    camera_from_reference: &Se3Transform,
    calibration: &CameraCalibration,
) -> MultiTagPose {
    let tags = known
        .tags
        .iter()
        .map(|tag| MultiTagTagPose {
            id: tag.id,
            single: SquarePoseSolution {
                best: PoseCandidate {
                    camera_from_object: se3_compose(*camera_from_reference, tag.reference_from_tag),
                    rms_px: 0.0,
                },
                alternative: None,
                ambiguity: 0.0,
            },
            camera_from_tag: se3_compose(*camera_from_reference, tag.reference_from_tag),
            rms_px: 0.0,
            inlier: true,
        })
        .collect();
    let _ = calibration;
    MultiTagPose {
        status: CalibrationStatus::Calibrated,
        valid: true,
        camera_from_reference: *camera_from_reference,
        reference_from_camera: se3_inverse(*camera_from_reference),
        reference_from_rig: None,
        rms_px: 0.0,
        inlier_tags: known.tags.len() as u32,
        ambiguity: 0.0,
        unknown_tags: 0,
        unsolved_tags: 0,
        tags,
        ..Default::default()
    }
}

#[test]
fn multi_tag_placement_covariance_adds_each_tags_own_placement() {
    // The joint pose's covariance with the layout exact, then with one
    // tag's placement uncertain: the translation grows, and the sigma
    // shorthand is the same covariance as the explicit diagonal.
    let known = wall_tags();
    let calibration = pinhole();
    let identity = RotationMatrix3 {
        m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
    };
    let reference_from_camera = pose(identity, [0.0, 0.0, 0.0]);
    let camera_from_reference = se3_inverse(reference_from_camera);
    let truth = joint_truth(&known, &camera_from_reference, &calibration);
    let uncertainty = eidos_aruco::PoseUncertainty::corner_noise_only();
    let exact =
        eidos_aruco::multi_tag_covariance_with(&truth, &known, &calibration, 0.5, &uncertainty)
            .expect("exact layout");

    let mut placed = known.clone();
    let first = placed.tags[0].id;
    let tag = placed.tags.iter_mut().find(|tag| tag.id == first).unwrap();
    tag.placement = Some(eidos_aruco::placement_sigma_covariance(
        tag.reference_from_tag,
        0.05,
        0.0,
    ));
    let uncertain =
        eidos_aruco::multi_tag_covariance_with(&truth, &placed, &calibration, 0.5, &uncertainty)
            .expect("placed layout");
    for k in 3..6 {
        assert!(
            uncertain[k][k] > exact[k][k] * 1.01,
            "translation {k}: {} not above {}",
            uncertain[k][k],
            exact[k][k]
        );
    }

    // The shorthand is the local diagonal (about the tag's centre, in its
    // axes) moved to the reference frame by the tag's adjoint.
    let mut explicit = known.clone();
    let tag = explicit
        .tags
        .iter_mut()
        .find(|tag| tag.id == first)
        .unwrap();
    let mut diagonal = [[0.0; 6]; 6];
    for (axis, row) in diagonal.iter_mut().enumerate() {
        row[axis] = if axis < 3 { 0.0 } else { 0.05 * 0.05 };
    }
    tag.placement = Some(eidos_calibration::se3_adjoint_covariance(
        tag.reference_from_tag,
        &diagonal,
    ));
    let same =
        eidos_aruco::multi_tag_covariance_with(&truth, &explicit, &calibration, 0.5, &uncertainty)
            .expect("explicit layout");
    for a in 0..6 {
        for b in 0..6 {
            assert!((same[a][b] - uncertain[a][b]).abs() <= 1e-12 * (1.0 + same[a][b].abs()));
        }
    }
}
