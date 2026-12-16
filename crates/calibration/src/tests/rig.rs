//! Synthetic camera rigs: rig pose from known tags and rig extrinsic
//! calibration, against ground truth.

use super::*;

/// The reference frame here has `x` east, `y` down, `z` north; the rig
/// frame likewise, so a rig at the identity looks north with camera 0.
fn ry(degrees: f64) -> RotationMatrix3 {
    let (s, c) = degrees.to_radians().sin_cos();
    RotationMatrix3 {
        m: [[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]],
    }
}

fn rx(degrees: f64) -> RotationMatrix3 {
    let (s, c) = degrees.to_radians().sin_cos();
    RotationMatrix3 {
        m: [[1.0, 0.0, 0.0], [0.0, c, -s], [0.0, s, c]],
    }
}

fn rz(degrees: f64) -> RotationMatrix3 {
    let (s, c) = degrees.to_radians().sin_cos();
    RotationMatrix3 {
        m: [[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]],
    }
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

fn calibration(k1: f64) -> CameraCalibration {
    CameraCalibration {
        intrinsics: CameraIntrinsics {
            fx: 600.0,
            fy: 600.0,
            cx: 640.0,
            cy: 400.0,
            skew: 0.0,
        },
        distortion: DistortionCoefficients {
            k1,
            k2: 0.01,
            ..DistortionCoefficients::default()
        },
        undistort_iters: 8,
        lens_model: LensModel::Pinhole,
    }
}

/// `count` cameras spread evenly in yaw, each 12 cm out from the rig
/// centre along its optical axis and tilted a little.
fn ring_rig(count: usize) -> Rig {
    let cameras = (0..count)
        .map(|k| {
            let yaw = 360.0 * k as f64 / count as f64;
            let rotation = mul(ry(yaw), rx(4.0 - 2.0 * k as f64));
            let axis = transform_point(
                &pose(rotation, [0.0; 3]),
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.12,
                },
            );
            let rig_from_camera = pose(rotation, [axis.x, axis.y + 0.01 * k as f64, axis.z]);
            RigCamera::new(
                calibration(-0.05 + 0.01 * k as f64),
                se3_inverse(rig_from_camera),
            )
        })
        .collect();
    Rig::new(cameras)
}

/// Two tags on each of four walls 3 m from the origin, facing it.
fn room_map(side: f64) -> KnownTagPoses {
    let mut tags = Vec::new();
    for (wall, yaw) in [0.0, 90.0, 180.0, 270.0].into_iter().enumerate() {
        for (k, lateral) in [-0.6, 0.55].into_iter().enumerate() {
            let rotation = mul(ry(yaw), ry(8.0 * (k as f64 - 0.5)));
            let centre = transform_point(
                &pose(ry(yaw), [0.0; 3]),
                Point3 {
                    x: lateral,
                    y: if k == 0 { -0.25 } else { 0.2 },
                    z: 3.0 + 0.1 * wall as f64,
                },
            );
            tags.push(KnownTag {
                id: (10 * wall + k) as u32,
                side,
                reference_from_tag: pose(rotation, [centre.x, centre.y, centre.z]),
                placement: None,
            });
        }
    }
    KnownTagPoses::new(tags)
}

/// A deterministic standard normal sampler.
struct Noise(u64);

impl Noise {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 11) as f64 + 0.5) / (1u64 << 53) as f64
    }

    fn normal(&mut self) -> f64 {
        let (a, b) = (self.uniform(), self.uniform());
        (-2.0 * a.ln()).sqrt() * (core::f64::consts::TAU * b).cos()
    }
}

fn in_image(pixel: PixelCoordinate) -> bool {
    (2.0..1278.0).contains(&pixel.u) && (2.0..798.0).contains(&pixel.v)
}

/// Every tag every camera sees whole, with pixel noise `sigma`.
fn observe(
    rig: &Rig,
    map: &KnownTagPoses,
    reference_from_rig: &Se3Transform,
    sigma: f64,
    noise: &mut Noise,
) -> Vec<RigTagObservation> {
    let mut out = Vec::new();
    for camera in 0..rig.len() {
        for tag in &map.tags {
            let mut corners = [PixelCoordinate { u: 0.0, v: 0.0 }; 4];
            let mut visible = true;
            for (corner, point) in corners.iter_mut().zip(tag.reference_corners()) {
                match rig.project(camera, reference_from_rig, point) {
                    Some(pixel) if in_image(pixel) => *corner = pixel,
                    _ => visible = false,
                }
            }
            // Only the tag's face: the camera must be on its front side.
            let camera_from_tag = se3_compose(
                se3_compose(
                    rig.cameras[camera].camera_from_rig,
                    se3_inverse(*reference_from_rig),
                ),
                tag.reference_from_tag,
            );
            if !visible || camera_from_tag.rotation.m[2][2] <= 0.1 {
                continue;
            }
            for corner in &mut corners {
                corner.u += sigma * noise.normal();
                corner.v += sigma * noise.normal();
            }
            out.push(RigTagObservation {
                camera,
                tag: TagCorners {
                    id: tag.id,
                    corners,
                },
            });
        }
    }
    out
}

fn truth_pose() -> Se3Transform {
    pose(mul(ry(25.0), rx(3.0)), [0.2, -0.05, -0.3])
}

fn position_error(a: &Se3Transform, b: &Se3Transform) -> f64 {
    let dx = a.translation.x - b.translation.x;
    let dy = a.translation.y - b.translation.y;
    let dz = a.translation.z - b.translation.z;
    (dx * dx + dy * dy + dz * dz).sqrt()
}

fn angle_error_degrees(a: &Se3Transform, b: &Se3Transform) -> f64 {
    rotation_angle_between(&a.rotation, &b.rotation).to_degrees()
}

/// The right-perturbation error `[w, v]` of `estimate` from `truth`:
/// `truth = estimate * (R(w), v)` to first order.
fn body_error(estimate: &Se3Transform, truth: &Se3Transform) -> [f64; 6] {
    let delta = se3_compose(se3_inverse(*estimate), *truth);
    let w = matrix_to_rodrigues(delta.rotation);
    [
        w.x,
        w.y,
        w.z,
        delta.translation.x,
        delta.translation.y,
        delta.translation.z,
    ]
}

/// `e^T C^-1 e`.
fn mahalanobis(error: &[f64; 6], covariance: &[[f64; 6]; 6]) -> f64 {
    let inverse = crate::rig::cholesky_inverse(covariance).expect("covariance");
    let mut sum = 0.0;
    for a in 0..6 {
        for b in 0..6 {
            sum += error[a] * inverse[a][b] * error[b];
        }
    }
    sum
}

#[test]
fn rig_pose_from_four_cameras_and_eight_tags_matches_the_truth() {
    let rig = ring_rig(4);
    let map = room_map(0.16);
    let truth = truth_pose();
    let observations = observe(&rig, &map, &truth, 0.5, &mut Noise(7));
    assert!(
        observations.len() >= 8,
        "{} observations",
        observations.len()
    );
    let cameras_seeing: usize = (0..4)
        .filter(|&c| observations.iter().any(|o| o.camera == c))
        .count();
    assert_eq!(cameras_seeing, 4);

    let mut solver = RigPoseSolver::new(RigPoseConfig {
        pixel_sigma: 0.5,
        ..RigPoseConfig::default()
    });
    let mut estimate = RigPoseEstimate::default();
    assert!(solver.solve_into(&observations, &rig, &map, 42, &mut estimate));
    let pose = estimate.pose.reference_from_rig;
    assert_eq!(estimate.pose.timestamp_ns, 42);
    assert_eq!(estimate.inlier_tags as usize, observations.len());
    assert_eq!(estimate.cameras_used, 4);
    assert!(estimate.rms_px < 1.0, "rms {}", estimate.rms_px);
    assert!(estimate.ambiguity < 0.5, "ambiguity {}", estimate.ambiguity);
    assert!(
        position_error(&pose, &truth) < 0.01,
        "{}",
        position_error(&pose, &truth)
    );
    assert!(angle_error_degrees(&pose, &truth) < 0.15);
    for tag in &estimate.tags {
        assert!(tag.inlier && tag.rms_px < 2.0, "{tag:?}");
    }
    // The error is plausible under the covariance (chi-square, 6 dof,
    // 99.9 %: 22.5).
    for a in 0..6 {
        assert!(estimate.pose.covariance[a][a] > 0.0);
    }
    let error = body_error(&pose, &truth);
    assert!(mahalanobis(&error, &estimate.pose.covariance) < 22.5);
}

#[test]
fn rig_pose_covariance_matches_the_spread_of_noisy_solves() {
    let rig = ring_rig(4);
    let map = room_map(0.16);
    let truth = truth_pose();
    let sigma = 0.6;
    let mut solver = RigPoseSolver::new(RigPoseConfig {
        pixel_sigma: sigma,
        ..RigPoseConfig::default()
    });
    let mut estimate = RigPoseEstimate::default();
    let mut noise = Noise(99);
    let trials = 150;
    let mut squared = [0.0; 6];
    let mut predicted = [0.0; 6];
    let mut chi2 = 0.0;
    for _ in 0..trials {
        let observations = observe(&rig, &map, &truth, sigma, &mut noise);
        assert!(solver.solve_into(&observations, &rig, &map, 0, &mut estimate));
        let error = body_error(&estimate.pose.reference_from_rig, &truth);
        for a in 0..6 {
            squared[a] += error[a] * error[a] / trials as f64;
            predicted[a] += estimate.pose.covariance[a][a] / trials as f64;
        }
        chi2 += mahalanobis(&error, &estimate.pose.covariance) / trials as f64;
    }
    for a in 0..6 {
        let ratio = squared[a] / predicted[a];
        assert!(
            (0.5..2.0).contains(&ratio),
            "axis {a}: measured {} predicted {}",
            squared[a],
            predicted[a]
        );
    }
    // The mean Mahalanobis distance of a well-scaled 6-dof covariance is 6.
    assert!((4.0..9.0).contains(&chi2), "mean chi2 {chi2}");
}

#[test]
fn rig_pose_rejects_misplaced_and_misidentified_tags() {
    let rig = ring_rig(4);
    let map = room_map(0.16);
    let truth = truth_pose();
    let mut observations = observe(&rig, &map, &truth, 0.3, &mut Noise(3));
    // One detection slides 25 px; another decodes as a tag on another wall.
    for corner in &mut observations[1].tag.corners {
        corner.u += 25.0;
        corner.v -= 10.0;
    }
    let wrong = observations[4].tag.id;
    let other = map
        .tags
        .iter()
        .map(|tag| tag.id)
        .find(|&id| id / 10 != wrong / 10)
        .expect("another wall");
    observations[4].tag.id = other;

    let mut solver = RigPoseSolver::new(RigPoseConfig::default());
    let mut estimate = RigPoseEstimate::default();
    assert!(solver.solve_into(&observations, &rig, &map, 0, &mut estimate));
    let pose = estimate.pose.reference_from_rig;
    assert!(!estimate.tags[1].inlier);
    assert!(!estimate.tags[4].inlier);
    assert_eq!(estimate.inlier_tags as usize, observations.len() - 2);
    assert!(position_error(&pose, &truth) < 0.01);
    assert!(angle_error_degrees(&pose, &truth) < 0.15);
}

#[test]
fn rig_pose_with_one_camera_and_one_tag() {
    let rig = ring_rig(3);
    let map = room_map(0.16);
    let truth = truth_pose();
    let all = observe(&rig, &map, &truth, 0.0, &mut Noise(1));
    let first = all[0];
    let mut solver = RigPoseSolver::new(RigPoseConfig::default());
    let mut estimate = RigPoseEstimate::default();
    assert!(solver.solve_into(&[first], &rig, &map, 5, &mut estimate));
    assert_eq!(estimate.inlier_tags, 1);
    assert_eq!(estimate.cameras_used, 1);
    // Noise-free, the tag's own IPPE choice is right.
    let pose = estimate.pose.reference_from_rig;
    assert!(position_error(&pose, &truth) < 1e-4);
    assert!(angle_error_degrees(&pose, &truth) < 1e-3);
    assert_eq!(estimate.ambiguity, estimate.tags[0].single.ambiguity);
    assert!(estimate.pose.covariance[3][3] > 0.0);
    // One tag pins position far less than eight do.
    let observations = observe(&rig, &map, &truth, 0.0, &mut Noise(1));
    let mut many = RigPoseEstimate::default();
    assert!(solver.solve_into(&observations, &rig, &map, 5, &mut many));
    let single_trace: f64 = (3..6).map(|a| estimate.pose.covariance[a][a]).sum();
    let many_trace: f64 = (3..6).map(|a| many.pose.covariance[a][a]).sum();
    assert!(single_trace > 4.0 * many_trace);
}

#[test]
fn rig_pose_resolves_an_ambiguous_tag_with_a_second_camera() {
    // A small, distant tag seen nearly head-on in front is ambiguous on its
    // own; an ordinary tag seen by the back camera settles it.
    let rig = ring_rig(2);
    let mut map = room_map(0.16);
    for tag in map.tags.iter_mut().filter(|tag| tag.id < 10) {
        tag.side = 0.06;
    }
    let truth = pose(ry(0.0), [0.0, 0.0, 0.0]);
    let mut noise = Noise(11);
    let mut single_flips = 0;
    let mut flagged = 0;
    let trials = 40;
    for _ in 0..trials {
        let observations = observe(&rig, &map, &truth, 0.5, &mut noise);
        let front = observations
            .iter()
            .find(|o| o.camera == 0 && o.tag.id < 10)
            .expect("small tag in front");
        let back = observations
            .iter()
            .find(|o| o.camera == 1)
            .expect("tag behind");
        let pair = [*front, *back];
        let mut solver = RigPoseSolver::new(RigPoseConfig::default());
        let mut estimate = RigPoseEstimate::default();
        assert!(solver.solve_into(&pair[..1], &rig, &map, 0, &mut estimate));
        // A small tag's pose that is off is reported ambiguous: its other
        // IPPE branch fits the corners about as well. One that is not must
        // have a single-camera covariance that covers the error.
        if angle_error_degrees(&estimate.pose.reference_from_rig, &truth) > 5.0 {
            single_flips += 1;
            if estimate.ambiguity > 0.2 {
                flagged += 1;
            } else {
                let error = body_error(&estimate.pose.reference_from_rig, &truth);
                let c = estimate.pose.covariance;
                let sigma_rot = (0..3).map(|i| c[i][i]).fold(0.0, f64::max).sqrt();
                let w = (error[0] * error[0] + error[1] * error[1] + error[2] * error[2]).sqrt();
                assert!(
                    w <= 3.0 * sigma_rot,
                    "converged single-tag error {:.2} deg, 3 sigma {:.2} deg",
                    w.to_degrees(),
                    (3.0 * sigma_rot).to_degrees()
                );
            }
        }
        assert!(solver.solve_into(&pair, &rig, &map, 0, &mut estimate));
        assert_eq!(estimate.inlier_tags, 2);
        // The flip is about 8 degrees off for these tags; the pair lands on
        // the right side, within the accuracy one 12-pixel tag allows.
        let angle = angle_error_degrees(&estimate.pose.reference_from_rig, &truth);
        assert!(angle < 3.0, "{angle} deg");
    }
    assert!(single_flips > 0, "no single-tag flip in {trials} trials");
    // Every one of them, now that the other branch is the closed form's
    // rather than a refinement that slid back to the pose (ambiguity 0).
    assert_eq!(flagged, single_flips, "flips flagged ambiguous");
}

#[test]
fn rig_pose_ignores_cameras_without_tags_unknown_ids_and_missing_cameras() {
    let rig = ring_rig(4);
    let map = room_map(0.16);
    let truth = truth_pose();
    let mut observations: Vec<_> = observe(&rig, &map, &truth, 0.3, &mut Noise(5))
        .into_iter()
        .filter(|o| o.camera == 2)
        .collect();
    assert!(observations.len() >= 2);
    let mut unknown = observations[0];
    unknown.tag.id = 999;
    observations.push(unknown);
    let mut missing = observations[0];
    missing.camera = 9;
    observations.push(missing);

    let mut solver = RigPoseSolver::new(RigPoseConfig {
        pixel_sigma: 0.3,
        ..RigPoseConfig::default()
    });
    let mut estimate = RigPoseEstimate::default();
    assert!(solver.solve_into(&observations, &rig, &map, 0, &mut estimate));
    assert_eq!(estimate.unknown_tags, 1);
    assert_eq!(estimate.unsolved_tags, 1);
    assert_eq!(estimate.cameras_used, 1);
    assert_eq!(estimate.inlier_tags as usize, observations.len() - 2);
    assert!(estimate.used_tags().all(|(camera, _)| camera == 2));
    // Two tags on one wall in one camera pin the pose far less than eight
    // around the rig: check the error against the covariance.
    let pose = estimate.pose.reference_from_rig;
    assert!(position_error(&pose, &truth) < 0.25);
    assert!(angle_error_degrees(&pose, &truth) < 4.0);
    let error = body_error(&pose, &truth);
    assert!(mahalanobis(&error, &estimate.pose.covariance) < 22.5);

    // Nothing seen: no pose, and the timestamp still echoed.
    assert!(!solver.solve_into(&[], &rig, &map, 77, &mut estimate));
    assert_eq!(estimate.pose.timestamp_ns, 77);
}

#[test]
fn rig_pose_reaches_zero_allocation_after_the_first_frame() {
    let rig = ring_rig(4);
    let map = room_map(0.16);
    let observations = observe(&rig, &map, &truth_pose(), 0.3, &mut Noise(8));
    let mut solver = RigPoseSolver::new(RigPoseConfig::default());
    solver.reserve(observations.len());
    let mut estimate = RigPoseEstimate::default();
    estimate.tags.reserve(observations.len());
    assert!(solver.solve_into(&observations, &rig, &map, 0, &mut estimate));
    let capacity = estimate.tags.capacity();
    assert!(solver.solve_into(&observations, &rig, &map, 1, &mut estimate));
    assert_eq!(estimate.tags.capacity(), capacity);
}

#[test]
fn rig_pose_covariance_rotates_into_the_reference_frame() {
    let mut pose = RigPose {
        reference_from_rig: pose(ry(90.0), [0.0; 3]),
        ..RigPose::default()
    };
    pose.covariance[3][3] = 4.0; // rig x
    pose.covariance[5][5] = 1.0; // rig z
    pose.covariance[0][0] = 0.5;
    let position = pose.position_covariance();
    // Rig x is reference -z after a 90 degree yaw; rig z is reference x.
    assert!((position[2][2] - 4.0).abs() < 1e-12);
    assert!((position[0][0] - 1.0).abs() < 1e-12);
    assert_eq!(pose.rotation_covariance()[0][0], 0.5);
}

// Rig extrinsic calibration.

/// A planar board of `columns x rows` points `square` apart, centred on its
/// origin.
fn board_points(columns: usize, rows: usize, square: f64) -> Vec<Point2> {
    let mut points = Vec::new();
    for row in 0..rows {
        for column in 0..columns {
            points.push(Point2 {
                x: (column as f64 - 0.5 * (columns - 1) as f64) * square,
                y: (row as f64 - 0.5 * (rows - 1) as f64) * square,
            });
        }
    }
    points
}

/// The board as a camera sees it with the rig at `reference_from_rig`;
/// `None` unless every point is in the image and the board faces the
/// camera.
fn board_view(
    rig: &Rig,
    camera: usize,
    reference_from_rig: &Se3Transform,
    reference_from_board: &Se3Transform,
    points: &[Point2],
    sigma: f64,
    noise: &mut Noise,
) -> Option<CalibrationView> {
    let camera_from_board = se3_compose(
        se3_compose(
            rig.cameras[camera].camera_from_rig,
            se3_inverse(*reference_from_rig),
        ),
        *reference_from_board,
    );
    if camera_from_board.rotation.m[2][2] <= 0.2 {
        return None;
    }
    let mut pairs = Vec::new();
    for point in points {
        let camera_point = transform_point(
            &camera_from_board,
            Point3 {
                x: point.x,
                y: point.y,
                z: 0.0,
            },
        );
        let pixel = project_camera_point_checked(camera_point, &rig.cameras[camera].calibration)?;
        if !in_image(pixel) {
            return None;
        }
        pairs.push(CalibrationPointPair {
            object: *point,
            image: Point2 {
                x: pixel.u + sigma * noise.normal(),
                y: pixel.v + sigma * noise.normal(),
            },
        });
    }
    Some(CalibrationView::new(pairs))
}

/// Checks every camera's solved extrinsics against the truth: within the
/// given bounds, and plausible under the fit's covariance (chi-square, 6
/// dof, 99.9 %: 22.5).
/// `calibrate_rig`, checked bit for bit against its previous paths, and
/// against the same solve on the dense normal equations: the reduced (Schur complement) solve must take the same steps
/// and reach the same result to rounding. The lens coefficients and the
/// focal lengths are nearly interchangeable, so rounding in the last steps
/// moves them by a few parts in 1e8; the tolerance is 1e-7 relative.
fn calibrate_matching_dense(
    cameras: &[CameraCalibration],
    targets: &[RigTarget],
    views: &[RigTargetView],
    config: RigCalibrationConfig,
) -> Result<RigCalibrationFit, CalibrationSolveError> {
    let fit = calibrate_rig(cameras, targets, views, config);
    crate::rig::PREVIOUS_PATHS.with(|previous| previous.set(true));
    let previous = calibrate_rig(cameras, targets, views, config);
    crate::rig::PREVIOUS_PATHS.with(|previous| previous.set(false));
    assert_eq!(fit, previous, "the previous paths' solve differs");
    crate::rig::DENSE_REFERENCE.with(|dense| dense.set(true));
    let dense = calibrate_rig(cameras, targets, views, config);
    crate::rig::DENSE_REFERENCE.with(|dense| dense.set(false));
    let (Ok(a), Ok(b)) = (&fit, &dense) else {
        assert_eq!(fit, dense);
        return fit;
    };
    assert_eq!(a.iterations, b.iterations);
    assert_eq!(a.converged, b.converged);
    assert_eq!(a.used_views, b.used_views);
    assert_eq!(a.rejected_points, b.rejected_points);
    let close = |x: f64, y: f64, what: &str| {
        assert!(
            (x - y).abs() <= 1e-7 * (1.0 + x.abs().max(y.abs())),
            "{what}: {x} vs dense {y}"
        );
    };
    let same_pose = |x: &Se3Transform, y: &Se3Transform, what: &str| {
        for r in 0..3 {
            for c in 0..3 {
                close(x.rotation.m[r][c], y.rotation.m[r][c], what);
            }
        }
        close(x.translation.x, y.translation.x, what);
        close(x.translation.y, y.translation.y, what);
        close(x.translation.z, y.translation.z, what);
    };
    close(a.rms, b.rms, "rms");
    for (x, y) in a.rig.cameras.iter().zip(&b.rig.cameras) {
        same_pose(&x.camera_from_rig, &y.camera_from_rig, "camera");
        let (k, l) = (x.calibration.intrinsics, y.calibration.intrinsics);
        for (p, q) in [(k.fx, l.fx), (k.fy, l.fy), (k.cx, l.cx), (k.cy, l.cy)] {
            close(p, q, "intrinsics");
        }
        let (d, e) = (x.calibration.distortion, y.calibration.distortion);
        for (p, q) in [
            (d.k1, e.k1),
            (d.k2, e.k2),
            (d.k3, e.k3),
            (d.k4, e.k4),
            (d.p1, e.p1),
        ] {
            close(p, q, "lens");
        }
    }
    assert_eq!(a.target_poses.len(), b.target_poses.len());
    for (x, y) in a.target_poses.iter().zip(&b.target_poses) {
        assert_eq!((x.frame, x.target), (y.frame, y.target));
        same_pose(&x.rig_from_target, &y.rig_from_target, "moving target");
    }
    assert_eq!(a.frame_poses.len(), b.frame_poses.len());
    for (x, y) in a.frame_poses.iter().zip(&b.frame_poses) {
        assert_eq!(x.frame, y.frame);
        same_pose(&x.reference_from_rig, &y.reference_from_rig, "frame");
    }
    assert_eq!(a.static_targets.len(), b.static_targets.len());
    for (x, y) in a.static_targets.iter().zip(&b.static_targets) {
        assert_eq!(x.target, y.target);
        same_pose(
            &x.reference_from_target,
            &y.reference_from_target,
            "static target",
        );
    }
    for (x, y) in a.camera_covariance.iter().zip(&b.camera_covariance) {
        let scale = y.iter().flatten().fold(0.0f64, |m, v| m.max(v.abs()));
        for (p, q) in x.iter().flatten().zip(y.iter().flatten()) {
            assert!((p - q).abs() <= 1e-6 * scale, "covariance {p} vs dense {q}");
        }
    }
    for (x, y) in a.view_rms.iter().zip(&b.view_rms) {
        close(*x, *y, "view rms");
    }
    fit
}

fn assert_extrinsics(fit: &RigCalibrationFit, truth: &Rig, position_m: f64, angle_degrees: f64) {
    for (camera, (solved, expected)) in fit.rig.cameras.iter().zip(&truth.cameras).enumerate() {
        let position = position_error(&solved.rig_from_camera(), &expected.rig_from_camera());
        let angle = angle_error_degrees(&solved.camera_from_rig, &expected.camera_from_rig);
        assert!(
            position < position_m && angle < angle_degrees,
            "camera {camera}: {position} m, {angle} deg"
        );
        if fit.camera_covariance[camera][0][0] == 0.0 {
            continue;
        }
        // The left step taking the solved camera_from_rig to the truth.
        let delta = se3_compose(
            expected.camera_from_rig,
            se3_inverse(solved.camera_from_rig),
        );
        let w = matrix_to_rodrigues(delta.rotation);
        let error = [
            w.x,
            w.y,
            w.z,
            delta.translation.x,
            delta.translation.y,
            delta.translation.z,
        ];
        let distance = mahalanobis(&error, &fit.camera_covariance[camera]);
        assert!(distance < 22.5, "camera {camera}: chi2 {distance}");
    }
}

#[test]
fn rig_calibration_from_a_known_tag_map_with_four_cameras() {
    const FRAMES: usize = 12;
    let truth = ring_rig(4);
    let map = room_map(0.2);
    let mut noise = Noise(21);
    let mut views = Vec::new();
    for frame in 0..FRAMES {
        let f = frame as f64;
        let reference_from_rig = pose(
            mul(ry(9.0 * f - 30.0), rx(4.0 * (f * 1.7).sin())),
            [0.04 * f - 0.2, 0.01 * f, 0.3 - 0.04 * f],
        );
        let observations = observe(&truth, &map, &reference_from_rig, 0.3, &mut noise);
        for camera in 0..truth.len() {
            let tags: Vec<TagCorners> = observations
                .iter()
                .filter(|o| o.camera == camera)
                .map(|o| o.tag)
                .collect();
            if tags.len() >= 2 {
                views.push(RigTargetView::from_tags(frame, camera, 0, &map, &tags));
            }
        }
    }
    // A few wild points in one view.
    for pixel in views[3].image.iter_mut().take(3) {
        pixel.u += 30.0;
    }
    let cameras: Vec<_> = truth.cameras.iter().map(|c| c.calibration).collect();
    let fit = calibrate_matching_dense(
        &cameras,
        &[RigTarget::Known(se3_identity())],
        &views,
        RigCalibrationConfig {
            reference_camera_from_rig: truth.cameras[0].camera_from_rig,
            ..RigCalibrationConfig::default()
        },
    )
    .expect("calibration");
    assert_eq!(fit.used_views, views.len());
    assert_extrinsics(&fit, &truth, 0.01, 0.2);
    assert_eq!(fit.frame_poses.len(), FRAMES);
    assert_eq!(fit.rejected_points, 3);
    assert_eq!(fit.camera_rms.len(), 4);
    for (camera, rms) in fit.camera_rms.iter().enumerate() {
        assert!(*rms > 0.2 && *rms < 0.7, "camera {camera} rms {rms}");
    }
}

#[test]
fn rig_calibration_links_non_overlapping_cameras_through_static_boards() {
    // Three cameras 120 degrees apart see nothing in common at once; two
    // boards fixed in the scene tie them together as the rig turns.
    let truth = ring_rig(3);
    let points = board_points(8, 5, 0.1);
    let boards = [
        pose(ry(0.0), [0.1, 0.0, 2.0]),
        pose(ry(150.0), [1.0, 0.1, -1.6]),
    ];
    let mut noise = Noise(31);
    let mut views = Vec::new();
    let mut frame = 0;
    for step in 0..36 {
        // The rig turns and tilts: a hand-eye solve needs rotations about
        // more than one axis.
        let tilt = 10.0 * (step as f64 * 1.3).sin();
        let roll = 8.0 * (step as f64 * 0.7).cos();
        let reference_from_rig = pose(
            mul(mul(ry(10.0 * step as f64), rx(tilt)), rz(roll)),
            [0.05 * (step % 3) as f64, 0.0, 0.0],
        );
        let mut seen = 0;
        for camera in 0..truth.len() {
            for (target, board) in boards.iter().enumerate() {
                if let Some(view) = board_view(
                    &truth,
                    camera,
                    &reference_from_rig,
                    board,
                    &points,
                    0.2,
                    &mut noise,
                ) {
                    views.push(RigTargetView::from_calibration_view(
                        frame, camera, target, &view,
                    ));
                    seen += 1;
                }
            }
        }
        if seen > 0 {
            frame += 1;
        }
    }
    // No frame has two views of one board.
    for a in &views {
        for b in &views {
            if a.frame == b.frame && a.camera != b.camera {
                assert_ne!(a.target, b.target);
            }
        }
    }
    let cameras: Vec<_> = truth.cameras.iter().map(|c| c.calibration).collect();
    let fit = calibrate_matching_dense(
        &cameras,
        &[RigTarget::Static, RigTarget::Static],
        &views,
        RigCalibrationConfig {
            reference_camera_from_rig: truth.cameras[0].camera_from_rig,
            ..RigCalibrationConfig::default()
        },
    )
    .expect("calibration");
    assert_eq!(fit.used_views, views.len());
    assert_extrinsics(&fit, &truth, 0.03, 1.0);
    assert_eq!(fit.static_targets.len(), 2);
    for rms in &fit.camera_rms {
        assert!(*rms < 0.5, "rms {rms}");
    }
}

#[test]
fn rig_calibration_with_a_moving_board_refines_intrinsics() {
    // Two forward cameras 15 cm apart, slightly toed in, and a board moved
    // through their shared view.
    let left = calibration(-0.05);
    let right = CameraCalibration {
        intrinsics: CameraIntrinsics {
            fx: 610.0,
            fy: 608.0,
            cx: 632.0,
            cy: 405.0,
            skew: 0.0,
        },
        ..calibration(-0.08)
    };
    let truth = Rig::new(vec![
        RigCamera::new(left, se3_identity()),
        RigCamera::new(
            right,
            se3_inverse(pose(mul(ry(-3.0), rx(1.0)), [0.15, 0.005, 0.0])),
        ),
    ]);
    let points = board_points(9, 6, 0.05);
    let mut noise = Noise(41);
    let mut views = Vec::new();
    for frame in 0..16 {
        let f = frame as f64;
        // Boards across the shared view, near and far, turned both ways.
        let board = pose(
            mul(ry(30.0 * (f * 0.9).sin()), rx(25.0 * (f * 1.3).cos())),
            [
                0.35 * (f * 0.7).sin() + 0.07,
                0.22 * (f * 1.1).cos(),
                0.85 + 0.04 * f,
            ],
        );
        for camera in 0..2 {
            if let Some(view) = board_view(
                &truth,
                camera,
                &se3_identity(),
                &board,
                &points,
                0.2,
                &mut noise,
            ) {
                views.push(RigTargetView::from_calibration_view(
                    frame, camera, 0, &view,
                ));
            }
        }
    }
    assert!(views.len() >= 20, "{} views", views.len());
    // Start from rounded intrinsics with no lens model.
    let start = |given: CameraCalibration| CameraCalibration {
        intrinsics: CameraIntrinsics {
            fx: 600.0,
            fy: 600.0,
            cx: 640.0,
            cy: 400.0,
            skew: 0.0,
        },
        distortion: DistortionCoefficients::default(),
        ..given
    };
    let cameras = [start(left), start(right)];
    let fixed = calibrate_matching_dense(&cameras, &[], &views, RigCalibrationConfig::default())
        .expect("fixed intrinsics");
    let fit = calibrate_matching_dense(
        &cameras,
        &[],
        &views,
        RigCalibrationConfig {
            refine_intrinsics: true,
            ..RigCalibrationConfig::default()
        },
    )
    .expect("refined intrinsics");
    assert!(fit.rms < 0.4, "rms {}", fit.rms);
    assert!(fixed.rms > fit.rms);
    // Refined intrinsics trade the principal point against the rotation.
    assert_extrinsics(&fit, &truth, 0.005, 0.25);
    let k = fit.rig.cameras[1].calibration.intrinsics;
    assert!(
        (k.fx - 610.0).abs() < 2.0 && (k.cx - 632.0).abs() < 2.0,
        "{k:?}"
    );
    assert!((fit.rig.cameras[1].calibration.distortion.k1 + 0.08).abs() < 0.02);
    assert!(fit.target_poses.len() >= 12);
    assert!(fit.frame_poses.is_empty());
}

#[test]
fn rig_calibration_reports_a_camera_with_no_shared_views() {
    let truth = ring_rig(2);
    let points = board_points(5, 4, 0.08);
    let mut noise = Noise(2);
    let board = pose(ry(0.0), [0.0, 0.0, 1.5]);
    let view =
        board_view(&truth, 0, &se3_identity(), &board, &points, 0.0, &mut noise).expect("view");
    let views = [RigTargetView::from_calibration_view(0, 0, 0, &view)];
    let cameras: Vec<_> = truth.cameras.iter().map(|c| c.calibration).collect();
    assert_eq!(
        calibrate_matching_dense(&cameras, &[], &views, RigCalibrationConfig::default()),
        Err(CalibrationSolveError::UnconnectedCamera { camera: 1 })
    );
    let mut stray = views[0].clone();
    stray.camera = 5;
    assert_eq!(
        calibrate_matching_dense(&cameras, &[], &[stray], RigCalibrationConfig::default()),
        Err(CalibrationSolveError::CameraOutOfRange {
            camera: 5,
            cameras: 2
        })
    );
}

#[test]
fn tag_map_bundle_adjustment_matches_the_dense_solve() {
    // One fisheye camera walks past eight tags: every tag a static target
    // of unknown pose but the first (the reference), every frame's pose
    // unknown, the intrinsics refined, and a few wild corners dropped.
    let map = room_map(0.25);
    let truth = Rig::new(vec![RigCamera::new(
        CameraCalibration {
            lens_model: LensModel::Fisheye,
            distortion: DistortionCoefficients {
                k1: 0.05,
                k2: -0.01,
                k3: 0.002,
                ..DistortionCoefficients::default()
            },
            ..calibration(0.0)
        },
        se3_identity(),
    )]);
    let mut noise = Noise(77);
    let mut views = Vec::new();
    for frame in 0..90 {
        let f = frame as f64;
        let reference_from_rig = pose(
            mul(ry(4.0 * f), rx(5.0 * (f * 0.3).sin())),
            [
                0.3 * (f * 0.1).sin(),
                0.02 * (f * 0.2).cos(),
                0.3 * (f * 0.07).cos(),
            ],
        );
        for o in observe(&truth, &map, &reference_from_rig, 0.3, &mut noise) {
            let target = map.tags.iter().position(|t| t.id == o.tag.id).expect("tag");
            views.push(RigTargetView {
                frame,
                camera: 0,
                target,
                object: square_object_corners(0.25).to_vec(),
                image: o.tag.corners.to_vec(),
            });
        }
    }
    for pixel in views[7].image.iter_mut().take(2) {
        pixel.v -= 25.0;
    }
    let mut targets = vec![RigTarget::Static; map.tags.len()];
    targets[0] = RigTarget::Known(se3_identity());
    let start = CameraCalibration {
        intrinsics: CameraIntrinsics {
            fx: 590.0,
            fy: 590.0,
            cx: 636.0,
            cy: 404.0,
            skew: 0.0,
        },
        ..truth.cameras[0].calibration
    };
    let fit = calibrate_matching_dense(
        &[start],
        &targets,
        &views,
        RigCalibrationConfig {
            refine_intrinsics: true,
            loss: RobustLoss::Huber { delta: 1.5 },
            max_iterations: 200,
            outlier_threshold_px: 3.0,
            ..RigCalibrationConfig::default()
        },
    )
    .expect("bundle adjustment");
    assert!(
        fit.frame_poses.len() > 60,
        "{} frames",
        fit.frame_poses.len()
    );
    assert!(fit.rejected_points >= 2);
    assert!(fit.rms < 0.6, "rms {}", fit.rms);
}

#[test]
fn rig_calibration_leaves_out_unreached_targets_and_frames() {
    // Eight tags seen from 40 frames, and a ninth target seen alone from
    // frames 100..105: nothing links it or its frames to the reference, so
    // the solve cannot place them and must not report them (they were
    // reported at the identity before).
    let map = room_map(0.25);
    let truth = Rig::new(vec![RigCamera::new(calibration(0.0), se3_identity())]);
    let mut noise = Noise(5);
    let mut views = Vec::new();
    for frame in 0..40 {
        let f = frame as f64;
        let reference_from_rig = pose(ry(4.0 * f), [0.2 * (f * 0.1).sin(), 0.0, 0.0]);
        for o in observe(&truth, &map, &reference_from_rig, 0.3, &mut noise) {
            let target = map.tags.iter().position(|t| t.id == o.tag.id).expect("tag");
            views.push(RigTargetView {
                frame,
                camera: 0,
                target,
                object: square_object_corners(0.25).to_vec(),
                image: o.tag.corners.to_vec(),
            });
        }
    }
    let lone = map.tags.len();
    let seen = views[0].image.clone();
    for frame in 100..105 {
        views.push(RigTargetView {
            frame,
            camera: 0,
            target: lone,
            object: square_object_corners(0.25).to_vec(),
            image: seen
                .iter()
                .map(|p| PixelCoordinate {
                    u: p.u + frame as f64,
                    v: p.v,
                })
                .collect(),
        });
    }
    let mut targets = vec![RigTarget::Static; lone + 1];
    targets[0] = RigTarget::Known(se3_identity());
    let fit = calibrate_rig(
        &[truth.cameras[0].calibration],
        &targets,
        &views,
        RigCalibrationConfig::default(),
    )
    .expect("solve");
    assert!(fit.static_targets.iter().all(|t| t.target != lone));
    assert!(fit.frame_poses.iter().all(|p| p.frame < 100));
    assert!(
        fit.frame_poses.len() > 30,
        "{} frames",
        fit.frame_poses.len()
    );
    assert!(
        fit.static_targets.len() > 4,
        "{} targets",
        fit.static_targets.len()
    );
}

#[cfg(feature = "serde")]
#[test]
fn rig_round_trips_json() {
    let rig = ring_rig(3);
    let text = rig.to_json_string().expect("json");
    let parsed = Rig::from_json_str(&text).expect("parse");
    assert_eq!(parsed.len(), rig.len());
    for (a, b) in parsed.cameras.iter().zip(&rig.cameras) {
        assert_eq!(a.calibration.lens_model, b.calibration.lens_model);
        assert!((a.calibration.distortion.k1 - b.calibration.distortion.k1).abs() < 1e-15);
        assert!(position_error(&a.camera_from_rig, &b.camera_from_rig) < 1e-15);
        assert!(angle_error_degrees(&a.camera_from_rig, &b.camera_from_rig) < 1e-9);
    }
}

#[test]
fn hand_eye_recovers_the_fixed_transform() {
    let x = pose(mul(mul(ry(130.0), rx(-20.0)), rz(15.0)), [0.12, -0.04, 0.3]);
    let motions = [
        pose(mul(ry(30.0), rx(5.0)), [0.2, 0.0, -0.1]),
        pose(mul(rx(25.0), rz(-10.0)), [0.0, 0.1, 0.3]),
        pose(mul(rz(40.0), ry(-15.0)), [-0.3, 0.05, 0.0]),
    ];
    // A X = X B with B the rig motion: A = X B X^-1.
    let pairs: Vec<_> = motions
        .iter()
        .map(|b| (se3_compose(se3_compose(x, *b), se3_inverse(x)), *b))
        .collect();
    let solved = crate::rig::solve_hand_eye(&pairs).expect("hand-eye");
    assert!(position_error(&solved, &x) < 1e-9);
    assert!(angle_error_degrees(&solved, &x) < 1e-7);
    // One motion leaves the rotation about its axis free.
    assert!(crate::rig::solve_hand_eye(&pairs[..1]).is_none());
}

/// The known-tag-map views of [`ring_rig`] over `frames` frames.
fn ring_views(truth: &Rig, map: &KnownTagPoses, frames: usize) -> Vec<RigTargetView> {
    let mut noise = Noise(21);
    let mut views = Vec::new();
    for frame in 0..frames {
        let f = frame as f64;
        let reference_from_rig = pose(
            mul(ry(9.0 * f - 30.0), rx(4.0 * (f * 1.7).sin())),
            [0.04 * f - 0.2, 0.01 * f, 0.3 - 0.04 * f],
        );
        let observations = observe(truth, map, &reference_from_rig, 0.3, &mut noise);
        for camera in 0..truth.len() {
            let tags: Vec<TagCorners> = observations
                .iter()
                .filter(|o| o.camera == camera)
                .map(|o| o.tag)
                .collect();
            if tags.len() >= 2 {
                views.push(RigTargetView::from_tags(frame, camera, 0, map, &tags));
            }
        }
    }
    views
}

fn assert_same_fit(warm: &RigCalibrationFit, cold: &RigCalibrationFit) {
    assert_eq!(warm.used_views, cold.used_views);
    assert_eq!(warm.rejected_points, cold.rejected_points);
    assert!(
        (warm.rms - cold.rms).abs() < 1e-6,
        "{} vs {}",
        warm.rms,
        cold.rms
    );
    assert_eq!(warm.rig.len(), cold.rig.len());
    for (a, b) in warm.rig.cameras.iter().zip(&cold.rig.cameras) {
        assert!(position_error(&a.camera_from_rig, &b.camera_from_rig) < 1e-6);
        assert!(angle_error_degrees(&a.camera_from_rig, &b.camera_from_rig) < 1e-4);
    }
    assert_eq!(warm.frame_poses.len(), cold.frame_poses.len());
    for (a, b) in warm.frame_poses.iter().zip(&cold.frame_poses) {
        assert_eq!(a.frame, b.frame);
        assert!(position_error(&a.reference_from_rig, &b.reference_from_rig) < 1e-6);
        assert!(angle_error_degrees(&a.reference_from_rig, &b.reference_from_rig) < 1e-4);
    }
    assert_eq!(warm.static_targets.len(), cold.static_targets.len());
    for (a, b) in warm.static_targets.iter().zip(&cold.static_targets) {
        assert!(position_error(&a.reference_from_target, &b.reference_from_target) < 1e-6);
    }
}

#[test]
fn a_warm_start_reaches_the_cold_solution() {
    const FRAMES: usize = 12;
    let truth = ring_rig(4);
    let map = room_map(0.2);
    let views = ring_views(&truth, &map, FRAMES);
    let cameras: Vec<_> = truth.cameras.iter().map(|c| c.calibration).collect();
    let targets = [RigTarget::Known(se3_identity())];
    let config = RigCalibrationConfig {
        reference_camera_from_rig: truth.cameras[0].camera_from_rig,
        ..RigCalibrationConfig::default()
    };
    let cold = calibrate_rig(&cameras, &targets, &views, config).expect("cold");
    assert!(cold.converged && cold.frame_poses.len() == FRAMES);

    // From a solve of the first eight frames: those frames start warm, the
    // rest are initialised as a cold solve would.
    let early: Vec<_> = views.iter().filter(|v| v.frame < 8).cloned().collect();
    let partial = calibrate_rig(&cameras, &targets, &early, config).expect("partial");
    let warm = calibrate_rig_warm(&cameras, &targets, &views, config, &partial).expect("warm");
    assert_same_fit(&warm, &cold);
    assert!(
        warm.iterations <= cold.iterations,
        "{} vs {}",
        warm.iterations,
        cold.iterations
    );

    // From the converged solution itself: nothing left to move.
    let again = calibrate_rig_warm(&cameras, &targets, &views, config, &cold).expect("again");
    assert_same_fit(&again, &cold);
    assert!(
        again.iterations < cold.iterations.max(1),
        "{}",
        again.iterations
    );
}

#[test]
fn tolerance_1e9_matches_1e12_without_extra_iterations() {
    const FRAMES: usize = 12;
    let truth = ring_rig(4);
    let map = room_map(0.2);
    let views = ring_views(&truth, &map, FRAMES);
    let cameras: Vec<_> = truth.cameras.iter().map(|c| c.calibration).collect();
    let targets = [RigTarget::Known(se3_identity())];
    let tight_cfg = RigCalibrationConfig {
        reference_camera_from_rig: truth.cameras[0].camera_from_rig,
        ..RigCalibrationConfig::default()
    };
    let loose_cfg = RigCalibrationConfig {
        tolerance: 1e-9,
        ..tight_cfg
    };
    let tight = calibrate_rig(&cameras, &targets, &views, tight_cfg).expect("1e-12");
    let loose = calibrate_rig(&cameras, &targets, &views, loose_cfg).expect("1e-9");
    assert!(tight.converged && loose.converged);
    assert!(loose.iterations <= tight.iterations);
    assert!(
        (loose.rms - tight.rms).abs() < 1e-4,
        "rms {} vs {}",
        loose.rms,
        tight.rms
    );
}

#[test]
fn resumable_rig_solve_matches_oneshot_bit_for_bit() {
    const FRAMES: usize = 12;
    let truth = ring_rig(4);
    let map = room_map(0.2);
    let views = ring_views(&truth, &map, FRAMES);
    let cameras: Vec<_> = truth.cameras.iter().map(|c| c.calibration).collect();
    let targets = [RigTarget::Known(se3_identity())];
    let config = RigCalibrationConfig {
        reference_camera_from_rig: truth.cameras[0].camera_from_rig,
        tolerance: 1e-9,
        ..RigCalibrationConfig::default()
    };
    let mut oneshot_cache = RigViewCache::default();
    let mut oneshot = RigCalibrationFit::default();
    calibrate_rig_cached_into(
        &cameras,
        &targets,
        &views,
        config,
        &mut oneshot_cache,
        &mut oneshot,
    )
    .expect("oneshot");

    let mut stepped_cache = RigViewCache::default();
    let mut stepped = RigCalibrationFit::default();
    stepped_cache
        .begin_solve(&cameras, &targets, &views, config)
        .expect("begin_solve");
    assert!(stepped_cache.solve_active());
    let mut calls = 0;
    while !stepped_cache.step_solve(&views, 2) {
        calls += 1;
        assert!(calls < 100, "resumable solve did not terminate");
    }
    stepped_cache.finish_solve(&views, &mut stepped);
    assert!(!stepped_cache.solve_active());
    assert!(calls >= 1, "expected multi-step execution");
    assert_eq!(stepped, oneshot);
}
