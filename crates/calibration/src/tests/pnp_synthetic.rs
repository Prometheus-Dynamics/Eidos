//! Lens-aware PnP against synthetic ground truth: tag corners rendered
//! through pinhole and fisheye cameras at known poses, with and without
//! pixel noise, single tags (both IPPE poses, the flip ambiguity) and
//! several known tags (joint pose, outliers, the camera rig).

use super::*;

/// xorshift64* with Box-Muller normals: deterministic test noise.
pub(super) struct Rng(pub(super) u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    pub(super) fn uniform(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    pub(super) fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.uniform()
    }

    pub(super) fn normal(&mut self) -> f64 {
        let u1 = self.uniform().max(1e-300);
        let u2 = self.uniform();
        (-2.0 * u1.ln()).sqrt() * (2.0 * core::f64::consts::PI * u2).cos()
    }
}

const WIDTH: f64 = 1280.0;
const HEIGHT: f64 = 800.0;

pub(super) fn fisheye_camera() -> CameraCalibration {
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

pub(super) fn pinhole_camera() -> CameraCalibration {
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

fn rotation_about(axis: [f64; 3], angle: f64) -> RotationMatrix3 {
    let n = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    rodrigues_to_matrix(RodriguesVector {
        x: axis[0] / n * angle,
        y: axis[1] / n * angle,
        z: axis[2] / n * angle,
    })
}

fn compose_rotation(a: RotationMatrix3, b: RotationMatrix3) -> RotationMatrix3 {
    se3_compose(
        Se3Transform {
            rotation: a,
            translation: Translation3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        },
        Se3Transform {
            rotation: b,
            translation: Translation3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        },
    )
    .rotation
}

fn in_image(pixel: PixelCoordinate) -> bool {
    pixel.u >= 2.0 && pixel.v >= 2.0 && pixel.u <= WIDTH - 3.0 && pixel.v <= HEIGHT - 3.0
}

/// Corners of a tag of edge `side` at `pose`, through `calibration`, if
/// the camera sees its face and they all land in the image.
fn render(
    pose: &Se3Transform,
    side: f64,
    calibration: &CameraCalibration,
) -> Option<[PixelCoordinate; 4]> {
    // The tag's z (into the marker) must point away from the camera.
    let z = [
        pose.rotation.m[0][2],
        pose.rotation.m[1][2],
        pose.rotation.m[2][2],
    ];
    let t = pose.translation;
    if z[0] * t.x + z[1] * t.y + z[2] * t.z <= 0.0 {
        return None;
    }
    let mut out = [PixelCoordinate { u: 0.0, v: 0.0 }; 4];
    for (pixel, corner) in out.iter_mut().zip(square_object_corners(side)) {
        let camera = transform_point(pose, corner);
        *pixel = project_camera_point_checked(camera, calibration)?;
        if !in_image(*pixel) {
            return None;
        }
        // Inside the lens model's domain: a radius past where the
        // distortion polynomial folds over lands in the image too, but no
        // real lens images it there.
        let ray = unproject_pixel(*pixel, calibration)?;
        if (ray.x - camera.x / camera.z).abs() > 1e-6 || (ray.y - camera.y / camera.z).abs() > 1e-6
        {
            return None;
        }
    }
    Some(out)
}

/// A random tag pose the camera sees: up to `max_off_axis` off the optical
/// axis, `distance` away, tilted up to `max_tilt` from facing the camera.
fn random_tag_pose(
    rng: &mut Rng,
    distance: (f64, f64),
    max_off_axis: f64,
    max_tilt: f64,
) -> Se3Transform {
    let off = rng.range(0.0, max_off_axis);
    let azimuth = rng.range(0.0, 2.0 * core::f64::consts::PI);
    let d = rng.range(distance.0, distance.1);
    let direction = [
        off.sin() * azimuth.cos(),
        off.sin() * azimuth.sin(),
        off.cos(),
    ];
    // Facing the camera: the tag's z (into the marker) along the ray, then
    // a tilt about an in-plane axis and a roll about z.
    let facing = {
        let z = [0.0, 0.0, 1.0];
        let axis = [
            z[1] * direction[2] - z[2] * direction[1],
            z[2] * direction[0] - z[0] * direction[2],
            z[0] * direction[1] - z[1] * direction[0],
        ];
        let s = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
        if s < 1e-12 {
            rotation_about([0.0, 0.0, 1.0], 0.0)
        } else {
            rotation_about(axis, s.atan2(direction[2]))
        }
    };
    let tilt_axis = rng.range(0.0, 2.0 * core::f64::consts::PI);
    let tilt = rotation_about(
        [tilt_axis.cos(), tilt_axis.sin(), 0.0],
        rng.range(0.0, max_tilt),
    );
    let roll = rotation_about([0.0, 0.0, 1.0], rng.range(-3.1, 3.1));
    Se3Transform {
        rotation: compose_rotation(facing, compose_rotation(tilt, roll)),
        translation: Translation3 {
            x: direction[0] * d,
            y: direction[1] * d,
            z: direction[2] * d,
        },
    }
}

fn translation_error(a: &Se3Transform, b: &Se3Transform) -> f64 {
    let dx = a.translation.x - b.translation.x;
    let dy = a.translation.y - b.translation.y;
    let dz = a.translation.z - b.translation.z;
    (dx * dx + dy * dy + dz * dz).sqrt()
}

fn translation_norm(a: &Se3Transform) -> f64 {
    (a.translation.x * a.translation.x
        + a.translation.y * a.translation.y
        + a.translation.z * a.translation.z)
        .sqrt()
}

fn add_noise(corners: &mut [PixelCoordinate; 4], rng: &mut Rng, sigma: f64) {
    for corner in corners {
        corner.u += sigma * rng.normal();
        corner.v += sigma * rng.normal();
    }
}

#[test]
fn distortion_jacobians_match_finite_differences() {
    for calibration in [pinhole_camera(), fisheye_camera()] {
        for point in [
            Point2 { x: 0.0, y: 0.0 },
            Point2 { x: 0.3, y: -0.2 },
            Point2 { x: -0.9, y: 0.6 },
            Point2 { x: 1.7, y: 1.1 },
            Point2 { x: 1e-9, y: -2e-9 },
        ] {
            let (value, jacobian) =
                distort_norm_with_jacobian(point, calibration.distortion, calibration.lens_model);
            let reference = distort_norm(point, calibration.distortion, calibration.lens_model);
            assert!((value.x - reference.x).abs() < 1e-14);
            assert!((value.y - reference.y).abs() < 1e-14);
            let eps = 1e-6;
            for col in 0..2 {
                let mut plus = point;
                let mut minus = point;
                if col == 0 {
                    plus.x += eps;
                    minus.x -= eps;
                } else {
                    plus.y += eps;
                    minus.y -= eps;
                }
                let p = distort_norm(plus, calibration.distortion, calibration.lens_model);
                let m = distort_norm(minus, calibration.distortion, calibration.lens_model);
                let numeric = [(p.x - m.x) / (2.0 * eps), (p.y - m.y) / (2.0 * eps)];
                for row in 0..2 {
                    assert!(
                        (jacobian[row][col] - numeric[row]).abs() < 1e-6,
                        "{:?} at {point:?}: d{row}/d{col} {} vs {}",
                        calibration.lens_model,
                        jacobian[row][col],
                        numeric[row]
                    );
                }
            }
        }
    }
}

#[test]
fn projection_jacobian_matches_finite_differences() {
    for calibration in [pinhole_camera(), fisheye_camera()] {
        let point = Point3 {
            x: 0.4,
            y: -0.25,
            z: 1.3,
        };
        let (pixel, jacobian) =
            project_camera_point_with_jacobian(point, &calibration).expect("in front");
        let reference = project_camera_point(point, calibration).expect("projects");
        assert!((pixel.u - reference.u).abs() < 1e-9);
        let eps = 1e-7;
        for axis in 0..3 {
            let mut plus = point;
            let mut minus = point;
            match axis {
                0 => {
                    plus.x += eps;
                    minus.x -= eps;
                }
                1 => {
                    plus.y += eps;
                    minus.y -= eps;
                }
                _ => {
                    plus.z += eps;
                    minus.z -= eps;
                }
            }
            let p = project_camera_point(plus, calibration).expect("plus");
            let m = project_camera_point(minus, calibration).expect("minus");
            assert!((jacobian[0][axis] - (p.u - m.u) / (2.0 * eps)).abs() < 1e-4);
            assert!((jacobian[1][axis] - (p.v - m.v) / (2.0 * eps)).abs() < 1e-4);
        }
    }
    assert!(
        project_camera_point_with_jacobian(
            Point3 {
                x: 0.0,
                y: 0.0,
                z: -1.0
            },
            &fisheye_camera()
        )
        .is_none()
    );
}

#[test]
fn newton_unprojection_inverts_both_lens_models_far_off_axis() {
    let fisheye = fisheye_camera();
    // Rays up to 85 degrees off axis on the fisheye lens.
    for step in 0..=85 {
        let theta = f64::from(step).to_radians();
        for azimuth in [0.3f64, 1.9, 4.0] {
            let ray = Point2 {
                x: theta.tan() * azimuth.cos(),
                y: theta.tan() * azimuth.sin(),
            };
            let distorted = distort_norm(ray, fisheye.distortion, LensModel::Fisheye);
            let back = undistort_norm(distorted, fisheye.distortion, LensModel::Fisheye)
                .expect("fisheye inverse");
            let tolerance = 1e-9 * (1.0 + theta.tan());
            assert!(
                (back.x - ray.x).abs() < tolerance && (back.y - ray.y).abs() < tolerance,
                "theta {step} deg: {back:?} vs {ray:?}"
            );
        }
    }
    // The fixed-point iteration this replaces is far off there.
    let ray = Point2 {
        x: 70f64.to_radians().tan(),
        y: 0.0,
    };
    let distorted = distort_norm(ray, fisheye.distortion, LensModel::Fisheye);
    let old = undistort_iter(distorted, fisheye.distortion, LensModel::Fisheye, 5);
    assert!((old.x - ray.x).abs() > 0.1, "{old:?}");

    let pinhole = pinhole_camera();
    for (x, y) in [(0.0, 0.0), (0.2, 0.1), (-0.55, 0.38), (0.7, -0.45)] {
        let ray = Point2 { x, y };
        let distorted = distort_norm(ray, pinhole.distortion, LensModel::Pinhole);
        let back = undistort_norm(distorted, pinhole.distortion, LensModel::Pinhole)
            .expect("pinhole inverse");
        assert!((back.x - ray.x).abs() < 1e-11 && (back.y - ray.y).abs() < 1e-11);
    }
    assert!(
        undistort_norm(
            Point2 { x: 2.0, y: 0.0 },
            fisheye.distortion,
            LensModel::Fisheye
        )
        .is_none(),
        "past 90 degrees there is no ray"
    );
}

#[test]
fn fisheye_model_reads_k4_not_p1() {
    let base = DistortionCoefficients::default();
    let point = Point2 { x: 0.8, y: 0.4 };
    let with_k4 = distort_norm_fisheye(point, DistortionCoefficients { k4: 0.1, ..base });
    let with_p1 = distort_norm_fisheye(point, DistortionCoefficients { p1: 0.1, ..base });
    let plain = distort_norm_fisheye(point, base);
    assert_ne!(with_k4, plain);
    assert_eq!(with_p1, plain);
}

#[test]
fn square_pnp_recovers_noise_free_poses_exactly() {
    let mut rng = Rng(0x5eed_0001);
    for (calibration, max_off_axis) in [(pinhole_camera(), 0.5), (fisheye_camera(), 1.25)] {
        let mut solved = 0;
        while solved < 200 {
            let truth = random_tag_pose(&mut rng, (0.4, 5.0), max_off_axis, 1.2);
            let side = 0.165;
            let Some(corners) = render(&truth, side, &calibration) else {
                continue;
            };
            let solution = solve_square_pnp(&corners, side, &calibration, Default::default())
                .expect("solution");
            let best = solution.best.camera_from_object;
            let rotation = rotation_angle_between(&best.rotation, &truth.rotation);
            let translation = translation_error(&best, &truth);
            assert!(
                rotation < 1e-6 && translation < 1e-7 * translation_norm(&truth).max(1.0),
                "{:?}: rotation {rotation}, translation {translation}, truth {truth:?}",
                calibration.lens_model
            );
            assert!(solution.best.rms_px < 1e-6);
            solved += 1;
        }
    }
}

#[test]
fn square_pnp_with_noise_stays_within_expected_error_on_both_lenses() {
    let mut rng = Rng(0x5eed_0002);
    for (calibration, max_off_axis) in [(pinhole_camera(), 0.5), (fisheye_camera(), 1.2)] {
        let mut rotation_errors = Vec::new();
        let mut relative_translation_errors = Vec::new();
        let mut flips = 0;
        while rotation_errors.len() < 400 {
            // Close, well-resolved tags: 0.5 to 2 m, tilted 20 to 60 degrees.
            let truth = random_tag_pose(&mut rng, (0.5, 2.0), max_off_axis, 1.05);
            let side = 0.165;
            let Some(mut corners) = render(&truth, side, &calibration) else {
                continue;
            };
            add_noise(&mut corners, &mut rng, 0.3);
            let solution = solve_square_pnp(&corners, side, &calibration, Default::default())
                .expect("solution");
            let best = solution.best.camera_from_object;
            let rotation = rotation_angle_between(&best.rotation, &truth.rotation);
            if rotation > 10f64.to_radians() {
                flips += 1;
                // When the other solution is the right one, the choice is a
                // flip and only acceptable when the corners cannot tell the
                // two poses apart.
                let other_right = solution.alternative.is_some_and(|alt| {
                    rotation_angle_between(&alt.camera_from_object.rotation, &truth.rotation)
                        < 10f64.to_radians()
                });
                if other_right {
                    assert!(solution.ambiguity > 0.3, "{solution:?}");
                }
            }
            rotation_errors.push(rotation);
            relative_translation_errors
                .push(translation_error(&best, &truth) / translation_norm(&truth));
        }
        rotation_errors.sort_by(f64::total_cmp);
        relative_translation_errors.sort_by(f64::total_cmp);
        let median_rotation = rotation_errors[rotation_errors.len() / 2].to_degrees();
        let median_translation = relative_translation_errors[relative_translation_errors.len() / 2];
        assert!(
            median_rotation < 1.5,
            "{:?}: median rotation error {median_rotation} deg",
            calibration.lens_model
        );
        assert!(
            median_translation < 0.01,
            "{:?}: median translation error {median_translation}",
            calibration.lens_model
        );
        assert!(flips < 40, "{:?}: {flips} flips", calibration.lens_model);
    }
}

#[test]
fn refinement_in_the_distorted_image_beats_the_undistorted_solve() {
    crate::accel::conform_scalar(
        &[
            "eidos.calibration.pnp_normal_equations",
            "eidos.calibration.pnp_robust_cost",
        ],
        || {
            // Noise is isotropic in the distorted image; far off axis on a
            // fisheye lens it is stretched by the undistortion, so IPPE on
            // undistorted points weighs the corners wrongly. The refined pose
            // must fit the observed pixels at least as well, and recover the
            // truth better on average.
            let mut rng = Rng(0x5eed_0003);
            let calibration = fisheye_camera();
            let mut refined_better = 0;
            let mut total = 0;
            let mut unrefined_sum = 0.0;
            let mut refined_sum = 0.0;
            while total < 300 {
                let truth = random_tag_pose(&mut rng, (0.6, 2.5), 1.2, 1.0);
                let side = 0.165;
                let Some(mut corners) = render(&truth, side, &calibration) else {
                    continue;
                };
                add_noise(&mut corners, &mut rng, 0.5);
                let unrefined = solve_square_pnp(
                    &corners,
                    side,
                    &calibration,
                    PnpRefineConfig {
                        max_iterations: 0,
                        ..Default::default()
                    },
                )
                .expect("unrefined");
                let refined = solve_square_pnp(&corners, side, &calibration, Default::default())
                    .expect("refined");
                assert!(refined.best.rms_px <= unrefined.best.rms_px + 1e-9);
                if refined.best.rms_px < unrefined.best.rms_px {
                    refined_better += 1;
                }
                unrefined_sum += translation_error(&unrefined.best.camera_from_object, &truth);
                refined_sum += translation_error(&refined.best.camera_from_object, &truth);
                total += 1;
            }
            assert!(refined_better > total / 2, "{refined_better} of {total}");
            assert!(
                refined_sum < unrefined_sum,
                "mean translation error refined {} vs unrefined {}",
                refined_sum / f64::from(total),
                unrefined_sum / f64::from(total)
            );
        },
    );
}

#[test]
fn square_pnp_reports_the_flip_and_its_ambiguity() {
    let calibration = pinhole_camera();
    let side = 0.165;
    // Oblique and close: the flip is clearly worse.
    let oblique = Se3Transform {
        rotation: rotation_about([1.0, 0.3, 0.0], 0.9),
        translation: Translation3 {
            x: 0.1,
            y: -0.05,
            z: 0.8,
        },
    };
    let corners = render(&oblique, side, &calibration).expect("visible");
    let solution =
        solve_square_pnp(&corners, side, &calibration, Default::default()).expect("solution");
    let alternative = solution.alternative.expect("both IPPE poses");
    assert!(
        rotation_angle_between(
            &solution.best.camera_from_object.rotation,
            &oblique.rotation
        ) < 1e-8
    );
    assert!(
        rotation_angle_between(&alternative.camera_from_object.rotation, &oblique.rotation) > 0.3,
        "the alternative is the other branch"
    );
    assert!(alternative.rms_px > 0.5, "{alternative:?}");
    assert!(solution.ambiguity < 1e-3, "{}", solution.ambiguity);

    // Small, far and nearly head-on, with noise: the corners barely tell
    // the two apart.
    let mut rng = Rng(0x5eed_0004);
    let far = Se3Transform {
        rotation: rotation_about([0.0, 1.0, 0.0], 0.12),
        translation: Translation3 {
            x: 0.0,
            y: 0.0,
            z: 6.0,
        },
    };
    let mut corners = render(&far, side, &calibration).expect("visible");
    add_noise(&mut corners, &mut rng, 0.3);
    let solution =
        solve_square_pnp(&corners, side, &calibration, Default::default()).expect("solution");
    assert!(solution.ambiguity > 0.3, "{}", solution.ambiguity);
    assert!(solution.alternative.is_some());
    assert!(solution.ambiguity <= 1.0);
}

#[test]
fn square_pnp_rejects_corners_without_rays() {
    let calibration = fisheye_camera();
    // A corner far outside the fisheye circle: more than 90 degrees.
    let corners = [
        PixelCoordinate { u: 600.0, v: 380.0 },
        PixelCoordinate { u: 640.0, v: 380.0 },
        PixelCoordinate { u: 640.0, v: 420.0 },
        PixelCoordinate {
            u: 600.0,
            v: 4000.0,
        },
    ];
    assert!(solve_square_pnp(&corners, 0.1, &calibration, Default::default()).is_none());
    assert!(solve_square_pnp(&corners, -1.0, &calibration, Default::default()).is_none());
}

/// Six tags on the walls of a 6 x 4 m room, facing in.
pub(super) fn room_tags() -> KnownTagPoses {
    // Tag z (into the marker) points into the wall: for a wall at x = 6
    // facing -x, the tag's z is +x, its x (right as seen) is +y... chosen
    // per wall so the face points into the room and y is down (-z).
    let wall = |id: u32, position: [f64; 3], into_wall: [f64; 3]| {
        let down = [0.0, 0.0, -1.0];
        // x = y_tag cross z_tag.
        let x = [
            down[1] * into_wall[2] - down[2] * into_wall[1],
            down[2] * into_wall[0] - down[0] * into_wall[2],
            down[0] * into_wall[1] - down[1] * into_wall[0],
        ];
        KnownTag {
            id,
            side: 0.165,
            reference_from_tag: Se3Transform {
                rotation: RotationMatrix3 {
                    m: [
                        [x[0], down[0], into_wall[0]],
                        [x[1], down[1], into_wall[1]],
                        [x[2], down[2], into_wall[2]],
                    ],
                },
                translation: Translation3 {
                    x: position[0],
                    y: position[1],
                    z: position[2],
                },
            },
            placement: None,
        }
    };
    KnownTagPoses::new(vec![
        wall(1, [6.0, 1.0, 0.6], [1.0, 0.0, 0.0]),
        wall(2, [6.0, 2.2, 1.1], [1.0, 0.0, 0.0]),
        wall(3, [6.0, 3.1, 0.5], [1.0, 0.0, 0.0]),
        wall(4, [3.5, 4.0, 0.8], [0.0, 1.0, 0.0]),
        wall(5, [4.6, 4.0, 1.3], [0.0, 1.0, 0.0]),
        wall(6, [4.0, 0.0, 0.7], [0.0, -1.0, 0.0]),
    ])
}

/// A camera at `position` in the room looking along `yaw` (about z)
/// with `pitch` down, as `reference_from_camera` (optical frame).
pub(super) fn camera_in_room(position: [f64; 3], yaw: f64, pitch: f64) -> Se3Transform {
    let flu = Se3Transform {
        rotation: compose_rotation(
            rotation_about([0.0, 0.0, 1.0], yaw),
            rotation_about([0.0, 1.0, 0.0], pitch),
        ),
        translation: Translation3 {
            x: position[0],
            y: position[1],
            z: position[2],
        },
    };
    se3_compose(flu, flu_from_optical())
}

fn observe(
    known: &KnownTagPoses,
    reference_from_camera: &Se3Transform,
    calibration: &CameraCalibration,
    rng: &mut Rng,
    sigma: f64,
) -> Vec<TagCorners> {
    let camera_from_reference = se3_inverse(*reference_from_camera);
    known
        .tags
        .iter()
        .filter_map(|tag| {
            let camera_from_tag = se3_compose(camera_from_reference, tag.reference_from_tag);
            let mut corners = render(&camera_from_tag, tag.side, calibration)?;
            add_noise(&mut corners, rng, sigma);
            Some(TagCorners {
                id: tag.id,
                corners,
            })
        })
        .collect()
}

#[test]
fn multi_tag_pose_recovers_the_camera_from_several_tags() {
    let known = room_tags();
    let mut solver = MultiTagPoseSolver::new(known.clone(), MultiTagPoseConfig::default());
    let mut rng = Rng(0x5eed_0005);
    for calibration in [fisheye_camera(), pinhole_camera()] {
        let mut checked = 0;
        for trial in 0..60 {
            let truth = camera_in_room(
                [
                    rng.range(0.5, 3.0),
                    rng.range(0.8, 3.2),
                    rng.range(0.3, 1.2),
                ],
                rng.range(-0.6, 0.9),
                rng.range(-0.2, 0.2),
            );
            let observations = observe(&known, &truth, &calibration, &mut rng, 0.3);
            if observations.len() < 2 {
                continue;
            }
            let mut out = MultiTagPose::default();
            assert!(
                solver.solve_into(&observations, &calibration, None, &mut out),
                "trial {trial}"
            );
            let position = translation_error(&out.reference_from_camera, &truth);
            let rotation =
                rotation_angle_between(&out.reference_from_camera.rotation, &truth.rotation);
            // The solve finds the optimum: refining from the truth itself
            // fits the corners no better.
            let object: Vec<Point3> = observations
                .iter()
                .flat_map(|o| known.tag(o.id).expect("tag").reference_corners())
                .collect();
            let image: Vec<PixelCoordinate> = observations.iter().flat_map(|o| o.corners).collect();
            let from_truth = refine_pose_lm(
                &object,
                &image,
                &calibration,
                se3_inverse(truth),
                PnpRefineConfig {
                    max_iterations: 50,
                    loss: RobustLoss::Huber { delta: 2.0 },
                },
            )
            .expect("refine from truth");
            assert_eq!(out.unsolved_tags, 0);
            assert!(
                out.rms_px <= from_truth.rms_px + 1e-6,
                "trial {trial}: {} vs optimum {}",
                out.rms_px,
                from_truth.rms_px
            );
            let distance = translation_norm(&se3_compose(
                se3_inverse(truth),
                known
                    .tag(observations[0].id)
                    .expect("tag")
                    .reference_from_tag,
            ));
            assert!(
                position < 0.015 * distance && rotation < 1f64.to_radians(),
                "{:?} trial {trial}: {} tags, position {position} m, rotation {} deg",
                calibration.lens_model,
                observations.len(),
                rotation.to_degrees()
            );
            assert_eq!(out.inlier_tags as usize, observations.len());
            assert!(out.rms_px < 1.0, "{}", out.rms_px);
            for tag in &out.tags {
                assert!(tag.inlier);
                let expected = se3_compose(
                    se3_inverse(truth),
                    known.tag(tag.id).expect("tag").reference_from_tag,
                );
                assert!(translation_error(&tag.camera_from_tag, &expected) < 0.015 * distance);
            }
            checked += 1;
        }
        assert!(checked > 20, "{:?}: {checked}", calibration.lens_model);
    }
}

#[test]
fn multi_tag_pose_rejects_a_misplaced_tag_and_ignores_unknown_ids() {
    let mut known = room_tags();
    let calibration = fisheye_camera();
    let truth = camera_in_room([2.0, 2.0, 0.8], 0.25, 0.05);
    let mut rng = Rng(0x5eed_0006);
    let mut observations = observe(&known, &truth, &calibration, &mut rng, 0.2);
    assert!(observations.len() >= 4, "{}", observations.len());
    // The solver's known tags have tag 2 half a metre from where it really is.
    let real = known.tag(2).copied().expect("tag 2");
    if let Some(tag) = known.tags.iter_mut().find(|tag| tag.id == 2) {
        tag.reference_from_tag.translation.y += 0.5;
    }
    // And the camera sees a tag not among the known tags.
    observations.push(TagCorners {
        id: 99,
        corners: observations[0].corners,
    });
    assert!(observations.iter().any(|o| o.id == real.id));
    let mut solver = MultiTagPoseSolver::new(known, MultiTagPoseConfig::default());
    let mut out = MultiTagPose::default();
    assert!(solver.solve_into(&observations, &calibration, None, &mut out));
    assert_eq!(out.unknown_tags, 1);
    let tag2 = out.tags.iter().find(|tag| tag.id == 2).expect("tag 2 seen");
    assert!(!tag2.inlier, "{tag2:?}");
    assert!(
        out.tags
            .iter()
            .filter(|tag| tag.id != 2)
            .all(|tag| tag.inlier)
    );
    assert!(translation_error(&out.reference_from_camera, &truth) < 0.03);
}

#[test]
fn multi_tag_pose_with_one_tag_reports_its_ambiguity_and_the_rig_pose() {
    let known = room_tags();
    let calibration = fisheye_camera();
    // A camera on a rig: 0.3 m forward, 0.1 m left, 0.5 m up, pitched up
    // 10 degrees (the rig's x forward, y left, z up).
    let rig_from_camera_flu = Se3Transform {
        rotation: rotation_about([0.0, 1.0, 0.0], -10f64.to_radians()),
        translation: Translation3 {
            x: 0.3,
            y: 0.1,
            z: 0.5,
        },
    };
    let extrinsics = CameraExtrinsics::from_flu_pose(rig_from_camera_flu);
    let reference_from_rig = Se3Transform {
        rotation: rotation_about([0.0, 0.0, 1.0], 0.2),
        translation: Translation3 {
            x: 3.4,
            y: 1.5,
            z: 0.0,
        },
    };
    let truth = se3_compose(reference_from_rig, extrinsics.rig_from_camera);
    let mut rng = Rng(0x5eed_0007);
    let observations: Vec<TagCorners> = observe(&known, &truth, &calibration, &mut rng, 0.0)
        .into_iter()
        .filter(|o| o.id == 2)
        .collect();
    assert_eq!(observations.len(), 1);
    let mut solver = MultiTagPoseSolver::new(known, MultiTagPoseConfig::default());
    let mut out = MultiTagPose::default();
    assert!(solver.solve_into(&observations, &calibration, Some(&extrinsics), &mut out));
    assert_eq!(out.inlier_tags, 1);
    assert_eq!(out.ambiguity, out.tags[0].single.ambiguity);
    let rig = out.reference_from_rig.expect("rig pose");
    assert!(
        translation_error(&rig, &reference_from_rig) < 1e-6,
        "{rig:?}"
    );
    assert!(rotation_angle_between(&rig.rotation, &reference_from_rig.rotation) < 1e-6);
}

#[test]
fn an_uncalibrated_camera_is_reported_not_solved() {
    let uncalibrated = CameraCalibration {
        intrinsics: CameraIntrinsics::new(0.0, 0.0, 0.0, 0.0),
        distortion: DistortionCoefficients::default(),
        undistort_iters: 5,
        lens_model: LensModel::Fisheye,
    };
    assert_eq!(uncalibrated.status(), CalibrationStatus::Uncalibrated);
    assert_eq!(fisheye_camera().status(), CalibrationStatus::Calibrated);
    let mut nan = pinhole_camera();
    nan.distortion.k2 = f64::NAN;
    assert_eq!(nan.status(), CalibrationStatus::Uncalibrated);

    let known = room_tags();
    let truth = camera_in_room([2.0, 2.0, 0.8], 0.25, 0.05);
    let mut rng = Rng(0x5eed_0008);
    let observations = observe(&known, &truth, &fisheye_camera(), &mut rng, 0.2);
    assert!(
        solve_square_pnp(
            &observations[0].corners,
            0.165,
            &uncalibrated,
            Default::default()
        )
        .is_none()
    );
    let mut solver = MultiTagPoseSolver::new(known, MultiTagPoseConfig::default());
    let mut out = MultiTagPose::default();
    assert!(solver.solve_into(&observations, &fisheye_camera(), None, &mut out));
    assert_eq!(out.status, CalibrationStatus::Calibrated);
    assert!(!solver.solve_into(&observations, &uncalibrated, None, &mut out));
    assert_eq!(out.status, CalibrationStatus::Uncalibrated);
    assert!(!out.valid && out.tags.is_empty());
}

/// The documented frames: a marker seen head-on and upright has the
/// identity rotation, its corner 0 is the image's top-left, the corners run
/// clockwise on screen, and the marker faces its `-Z`.
#[test]
fn tag_and_camera_frames_are_as_documented() {
    let calibration = pinhole_camera();
    let head_on = Se3Transform {
        rotation: rotation_about([0.0, 0.0, 1.0], 0.0),
        translation: Translation3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
    };
    let corners = render(&head_on, 0.165, &calibration).expect("visible");
    let (cx, cy) = (calibration.intrinsics.cx, calibration.intrinsics.cy);
    assert!(corners[0].u < cx && corners[0].v < cy, "corner 0 top-left");
    assert!(corners[1].u > cx && corners[1].v < cy, "corner 1 top-right");
    assert!(
        corners[2].u > cx && corners[2].v > cy,
        "corner 2 bottom-right"
    );
    assert!(
        corners[3].u < cx && corners[3].v > cy,
        "corner 3 bottom-left"
    );
    let solution =
        solve_square_pnp(&corners, 0.165, &calibration, Default::default()).expect("solution");
    assert!(
        rotation_angle_between(
            &solution.best.camera_from_object.rotation,
            &head_on.rotation
        ) < 1e-8
    );
    // Turned to face away (its +Z towards the camera), the marker is not
    // seen from the front.
    let from_behind = Se3Transform {
        rotation: rotation_about([0.0, 1.0, 0.0], core::f64::consts::PI),
        ..head_on
    };
    assert!(render(&from_behind, 0.165, &calibration).is_none());

    // A known tag facing along the reference -Y (its +Z is +Y) at y = 2,
    // seen by a camera at the reference origin looking along +Y.
    let known = KnownTag {
        id: 1,
        side: 0.165,
        reference_from_tag: Se3Transform {
            // Columns: tag +X = reference +X, tag +Y = reference -Z, tag +Z
            // = reference +Y.
            rotation: RotationMatrix3 {
                m: [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]],
            },
            translation: Translation3 {
                x: 0.0,
                y: 2.0,
                z: 0.0,
            },
        },
        placement: None,
    };
    let reference_from_camera = Se3Transform {
        rotation: RotationMatrix3 {
            m: [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]],
        },
        translation: Translation3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
    };
    let camera_from_tag = se3_compose(se3_inverse(reference_from_camera), known.reference_from_tag);
    let corners = render(&camera_from_tag, known.side, &calibration).expect("seen from the front");
    let mut solver = MultiTagPoseSolver::new(KnownTagPoses::new(vec![known]), Default::default());
    let mut out = MultiTagPose::default();
    assert!(solver.solve_into(
        &[TagCorners { id: 1, corners }],
        &calibration,
        None,
        &mut out
    ));
    assert!(translation_error(&out.reference_from_camera, &reference_from_camera) < 1e-6);
    assert!(
        rotation_angle_between(
            &out.reference_from_camera.rotation,
            &reference_from_camera.rotation
        ) < 1e-6
    );
}

#[test]
fn refined_pose_covariance_grows_with_each_error_source() {
    // A pinhole camera 4 m from a 3x3 grid of points, pixels with a
    // deterministic 0.3 px wobble; the covariance at the true pose.
    let calibration = CameraCalibration {
        intrinsics: CameraIntrinsics::new(600.0, 600.0, 320.0, 240.0),
        distortion: DistortionCoefficients::default(),
        undistort_iters: 5,
        lens_model: LensModel::Pinhole,
    };
    let pose = Se3Transform {
        rotation: RotationMatrix3 {
            m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        },
        translation: Translation3 {
            x: 0.0,
            y: 0.0,
            z: 4.0,
        },
    };
    let mut object = Vec::new();
    for i in -1..=1 {
        for j in -1..=1 {
            object.push(Point3 {
                x: 0.2 * f64::from(i),
                y: 0.2 * f64::from(j),
                z: 0.0,
            });
        }
    }
    let image: Vec<PixelCoordinate> = object
        .iter()
        .enumerate()
        .map(|(k, o)| {
            let p = project_camera_point_checked(transform_point(&pose, *o), &calibration)
                .expect("visible");
            let wobble = if k % 2 == 0 { 0.3 } else { -0.3 };
            PixelCoordinate {
                u: p.u + wobble,
                v: p.v - wobble,
            }
        })
        .collect();
    let covariance =
        |corner_floor_px: f64, point_sigma_m: f64, intrinsics: Option<IntrinsicsSigma>| {
            refine_pose_covariance_with(
                &object,
                &image,
                &calibration,
                pose,
                RobustLoss::L2,
                &PoseCovarianceOptions {
                    corner_floor_px,
                    point_sigma_m,
                    intrinsics,
                },
            )
            .expect("covariance")
            .covariance
        };
    let known = Some(IntrinsicsSigma::known());
    let base = covariance(0.0, 0.0, known);
    let floor = covariance(0.3, 0.0, known);
    let points = covariance(0.0, 0.02, known);
    let calibrated = covariance(0.0, 0.0, None);
    let default = refine_pose_covariance(&object, &image, &calibration, pose, RobustLoss::L2)
        .expect("covariance")
        .covariance;
    assert!(
        calibrated
            .iter()
            .flatten()
            .zip(base.iter().flatten())
            .any(|(c, b)| c > b)
    );
    for k in 0..6 {
        assert!(floor[k][k] > base[k][k], "floor, diagonal {k}");
        assert!(points[k][k] > base[k][k], "points, diagonal {k}");
        // A principal-point shift does not move the roll of a symmetric grid.
        assert!(calibrated[k][k] >= base[k][k], "calibration, diagonal {k}");
        assert!(default[k][k] >= floor[k][k].max(points[k][k]).max(calibrated[k][k]));
    }
}

#[test]
fn unit_weights_refine_like_the_plain_refinement() {
    let known = room_tags();
    let mut rng = Rng(0x5eed_0009);
    let calibration = fisheye_camera();
    let truth = camera_in_room([1.5, 2.0, 0.8], 0.3, 0.05);
    let observations = observe(&known, &truth, &calibration, &mut rng, 0.3);
    let object: Vec<Point3> = observations
        .iter()
        .flat_map(|o| known.tag(o.id).expect("tag").reference_corners())
        .collect();
    let image: Vec<PixelCoordinate> = observations.iter().flat_map(|o| o.corners).collect();
    let config = PnpRefineConfig {
        max_iterations: 50,
        loss: RobustLoss::Huber { delta: 2.0 },
    };
    let start = se3_inverse(truth);
    let plain = refine_pose_lm(&object, &image, &calibration, start, config).expect("plain");
    let ones = vec![1.0; object.len()];
    let unit = refine_pose_lm_weighted(&object, &image, &calibration, start, config, &ones)
        .expect("unit weights");
    assert!((plain.rms_px - unit.rms_px).abs() < 1e-9);
    assert!(translation_error(&plain.camera_from_object, &unit.camera_from_object) < 1e-9);
    // A weight per correspondence, or no refinement.
    assert!(
        refine_pose_lm_weighted(&object, &image, &calibration, start, config, &ones[1..]).is_none()
    );
}

#[test]
fn fast_and_none_pnp_presets_recover_distorted_square_poses() {
    let side = 0.16;
    let truth = Se3Transform {
        rotation: rodrigues_to_matrix(RodriguesVector {
            x: 0.25,
            y: -0.35,
            z: 0.15,
        }),
        translation: Translation3 {
            x: 0.18,
            y: -0.11,
            z: 1.4,
        },
    };
    for calibration in [pinhole_camera(), fisheye_camera()] {
        let mut rng = Rng(0x5eed_0010);
        let mut corners = render(&truth, side, &calibration).expect("visible");
        add_noise(&mut corners, &mut rng, 0.15);

        let sol_default =
            solve_square_pnp(&corners, side, &calibration, PnpRefineConfig::DEFAULT).expect("def");
        let sol_fast =
            solve_square_pnp(&corners, side, &calibration, PnpRefineConfig::FAST).expect("fast");
        let sol_none =
            solve_square_pnp(&corners, side, &calibration, PnpRefineConfig::NONE).expect("none");

        // FAST (4 iters) matches DEFAULT (20 iters) to sub-millimetre / sub-0.05 deg.
        assert!(
            translation_error(
                &sol_fast.best.camera_from_object,
                &sol_default.best.camera_from_object
            ) < 1e-4,
            "fast vs default trans delta too large"
        );
        assert!(
            rotation_angle_between(
                &sol_fast.best.camera_from_object.rotation,
                &sol_default.best.camera_from_object.rotation
            )
            .to_degrees()
                < 0.05,
            "fast vs default rot delta too large"
        );
        // NONE (IPPE-only) stays close to truth even with 0.15 px noise + lens distortion.
        assert!(
            translation_error(&sol_none.best.camera_from_object, &truth) < 0.02,
            "none vs truth trans error too large"
        );
        assert!(
            rotation_angle_between(&sol_none.best.camera_from_object.rotation, &truth.rotation)
                .to_degrees()
                < 3.0,
            "none vs truth rot error too large"
        );
    }
}

#[test]
fn f32_ippe_square_pnp_matches_f64_across_pinhole_and_fisheye_poses() {
    let side = 0.16f64;
    let undist_pinhole = CameraCalibration {
        intrinsics: CameraIntrinsics::new(910.0, 908.0, 637.0, 402.0),
        distortion: DistortionCoefficients::default(),
        undistort_iters: 5,
        lens_model: LensModel::Pinhole,
    };
    let cameras = [
        ("pinhole_undist", undist_pinhole),
        ("pinhole_dist", pinhole_camera()),
        ("fisheye_dist", fisheye_camera()),
    ];
    for (name, cal64) in cameras {
        let cal32 = CameraCalibrationF32::from_calibration(&cal64);
        let mut rng = Rng(0x5eed_f320);
        let mut tested = 0usize;
        let mut max_trans_mm = 0.0f64;
        let mut max_rot_deg = 0.0f64;
        let mut max_quat_err = 0.0f64;
        while tested < 60 {
            let truth = random_tag_pose(&mut rng, (0.5, 2.5), 0.35, 0.75);
            let Some(mut corners64) = render(&truth, side, &cal64) else {
                continue;
            };
            add_noise(&mut corners64, &mut rng, 0.15);
            let sol64 =
                solve_square_pnp(&corners64, side, &cal64, PnpRefineConfig::NONE).expect("f64");
            // Skip near-flip ambiguous poses where 1e-6 RMS noise flips which branch wins.
            if sol64.ambiguity > 0.7 {
                continue;
            }
            let corners32 = [
                [corners64[0].u as f32, corners64[0].v as f32],
                [corners64[1].u as f32, corners64[1].v as f32],
                [corners64[2].u as f32, corners64[2].v as f32],
                [corners64[3].u as f32, corners64[3].v as f32],
            ];
            let sol32 = solve_square_pnp_f32(&corners32, side as f32, &cal32).expect("f32");

            let p64 = &sol64.best.camera_from_object;
            let p32 = &sol32.best.camera_from_object;
            let r32_as_64 = RotationMatrix3 {
                m: [
                    [
                        f64::from(p32.rotation[0][0]),
                        f64::from(p32.rotation[0][1]),
                        f64::from(p32.rotation[0][2]),
                    ],
                    [
                        f64::from(p32.rotation[1][0]),
                        f64::from(p32.rotation[1][1]),
                        f64::from(p32.rotation[1][2]),
                    ],
                    [
                        f64::from(p32.rotation[2][0]),
                        f64::from(p32.rotation[2][1]),
                        f64::from(p32.rotation[2][2]),
                    ],
                ],
            };
            let t32_as_64 = Se3Transform {
                rotation: r32_as_64,
                translation: Translation3 {
                    x: f64::from(p32.translation[0]),
                    y: f64::from(p32.translation[1]),
                    z: f64::from(p32.translation[2]),
                },
            };
            let dt_mm = translation_error(&t32_as_64, p64) * 1000.0;
            let dr_deg = rotation_angle_between(&r32_as_64, &p64.rotation).to_degrees();
            max_trans_mm = max_trans_mm.max(dt_mm);
            max_rot_deg = max_rot_deg.max(dr_deg);

            // Quaternion agreement up to sign.
            let q64 = quaternion_from_rotation_matrix(p64.rotation);
            let q32 = p32.to_quaternion_xyzw();
            let dot = (q64.x * f64::from(q32[0])
                + q64.y * f64::from(q32[1])
                + q64.z * f64::from(q32[2])
                + q64.w * f64::from(q32[3]))
            .abs();
            max_quat_err = max_quat_err.max((1.0 - dot).max(0.0));
            tested += 1;
        }
        assert!(
            max_trans_mm < 0.5,
            "{name}: f32 vs f64 max translation delta = {max_trans_mm:.4} mm"
        );
        assert!(
            max_rot_deg < 0.15,
            "{name}: f32 vs f64 max rotation delta = {max_rot_deg:.4} deg"
        );
        assert!(
            max_quat_err < 1e-4,
            "{name}: f32 vs f64 quaternion dot error = {max_quat_err:.6}"
        );
    }
}

/// Largest element difference of two rotation matrices (the angle's acos
/// cannot resolve rounding-level differences).
fn rotation_difference(a: &RotationMatrix3, b: &RotationMatrix3) -> f64 {
    let mut largest = 0.0f64;
    for r in 0..3 {
        for c in 0..3 {
            largest = largest.max((a.m[r][c] - b.m[r][c]).abs());
        }
    }
    largest
}

/// `rotation` turned by `yaw` about the reference z axis (a heading error).
fn yawed(rotation: &RotationMatrix3, yaw: f64) -> RotationMatrix3 {
    compose_rotation(rotation_about([0.0, 0.0, 1.0], yaw), *rotation)
}

#[test]
fn translation_for_rotation_and_its_refinement_recover_the_truth() {
    let known = room_tags();
    let mut rng = Rng(0x5eed_0101);
    for calibration in [fisheye_camera(), pinhole_camera()] {
        let truth = camera_in_room([2.0, 2.0, 0.8], 0.25, 0.05);
        let camera_from_reference = se3_inverse(truth);
        let observations = observe(&known, &truth, &calibration, &mut rng, 0.0);
        assert!(observations.len() >= 2);
        let object: Vec<Point3> = observations
            .iter()
            .flat_map(|o| known.tag(o.id).expect("tag").reference_corners())
            .collect();
        let image: Vec<PixelCoordinate> = observations.iter().flat_map(|o| o.corners).collect();
        // Closed form, noise-free: the truth to rounding.
        let translation = translation_for_rotation(
            &object,
            &image,
            &calibration,
            &camera_from_reference.rotation,
        )
        .expect("translation");
        let start = Se3Transform {
            rotation: camera_from_reference.rotation,
            translation,
        };
        assert!(translation_error(&start, &camera_from_reference) < 1e-6);
        // From 20 cm off, the refinement returns to it and keeps the rotation.
        let off = Se3Transform {
            rotation: camera_from_reference.rotation,
            translation: Translation3 {
                x: translation.x + 0.2,
                y: translation.y - 0.1,
                z: translation.z + 0.15,
            },
        };
        let refined = refine_translation_lm(
            &object,
            &image,
            &calibration,
            off,
            PnpRefineConfig::default(),
        )
        .expect("refine");
        assert_eq!(
            refined.camera_from_object.rotation,
            camera_from_reference.rotation
        );
        assert!(
            translation_error(&refined.camera_from_object, &camera_from_reference) < 1e-6,
            "{refined:?}"
        );
        assert!(refined.rms_px < 1e-6 && refined.initial_rms_px > 1.0);
    }
    // Too few points, or mismatched lengths.
    let calibration = pinhole_camera();
    let one = [Point3 {
        x: 0.0,
        y: 0.0,
        z: 1.0,
    }];
    let pixel = [PixelCoordinate { u: 1.0, v: 2.0 }];
    let identity = se3_identity();
    assert!(translation_for_rotation(&one, &pixel, &calibration, &identity.rotation).is_none());
    assert!(
        refine_translation_lm(&one, &pixel, &calibration, identity, Default::default()).is_none()
    );
}

#[test]
fn multi_tag_pose_with_the_solved_rotation_given_equals_the_tags_only_pose() {
    let known = room_tags();
    let mut solver = MultiTagPoseSolver::new(known.clone(), MultiTagPoseConfig::default());
    let mut rng = Rng(0x5eed_0102);
    for calibration in [fisheye_camera(), pinhole_camera()] {
        let mut checked = 0;
        for _ in 0..40 {
            let truth = camera_in_room(
                [
                    rng.range(0.5, 3.0),
                    rng.range(0.8, 3.2),
                    rng.range(0.3, 1.2),
                ],
                rng.range(-0.6, 0.9),
                rng.range(-0.2, 0.2),
            );
            let observations = observe(&known, &truth, &calibration, &mut rng, 0.3);
            if observations.is_empty() {
                continue;
            }
            let mut free = MultiTagPose::default();
            if !solver.solve_into(&observations, &calibration, None, &mut free) {
                continue;
            }
            let mut given = MultiTagPose::default();
            assert!(solver.solve_with_rotation_into(
                &observations,
                &calibration,
                None,
                &free.reference_from_camera.rotation,
                &mut given,
            ));
            // The free pose is a minimum over all six parameters, so with
            // its rotation held the translation's minimum is the same.
            let position =
                translation_error(&given.reference_from_camera, &free.reference_from_camera);
            assert!(
                position < 1e-5,
                "{:?}: {} tags, {position} m",
                calibration.lens_model,
                observations.len()
            );
            assert!(
                rotation_difference(
                    &given.reference_from_camera.rotation,
                    &free.reference_from_camera.rotation
                ) < 1e-12
            );
            assert_eq!(given.inlier_tags, free.inlier_tags);
            assert!((given.rms_px - free.rms_px).abs() < 1e-6);
            assert_eq!(given.ambiguity, 0.0);
            checked += 1;
        }
        assert!(checked > 20, "{:?}: {checked}", calibration.lens_model);
    }
}

#[test]
fn multi_tag_pose_with_a_given_rotation_places_a_distant_lone_tag_better() {
    let known = room_tags();
    let mut solver = MultiTagPoseSolver::new(known.clone(), MultiTagPoseConfig::default());
    let mut rng = Rng(0x5eed_0103);
    for calibration in [fisheye_camera(), pinhole_camera()] {
        let mut free_errors = Vec::new();
        let mut given_errors = Vec::new();
        for _ in 0..80 {
            // 5 to 5.7 m from the far wall, one tag in view, 0.5 px noise,
            // the heading known to 0.5 degrees.
            let truth = camera_in_room(
                [
                    rng.range(0.3, 1.0),
                    rng.range(1.8, 2.6),
                    rng.range(0.6, 1.4),
                ],
                rng.range(-0.15, 0.15),
                rng.range(-0.1, 0.1),
            );
            let observations: Vec<TagCorners> =
                observe(&known, &truth, &calibration, &mut rng, 0.5)
                    .into_iter()
                    .filter(|o| o.id == 2)
                    .collect();
            if observations.len() != 1 {
                continue;
            }
            let mut free = MultiTagPose::default();
            let mut given = MultiTagPose::default();
            let heading = yawed(&truth.rotation, 0.5f64.to_radians() * rng.normal());
            assert!(solver.solve_with_rotation_into(
                &observations,
                &calibration,
                None,
                &heading,
                &mut given,
            ));
            assert_eq!(given.reference_from_camera.rotation, heading);
            given_errors.push(translation_error(&given.reference_from_camera, &truth));
            free_errors.push(
                if solver.solve_into(&observations, &calibration, None, &mut free) {
                    translation_error(&free.reference_from_camera, &truth)
                } else {
                    f64::INFINITY
                },
            );
        }
        assert!(free_errors.len() > 50, "{}", free_errors.len());
        let median = |errors: &mut Vec<f64>| {
            errors.sort_by(f64::total_cmp);
            errors[errors.len() / 2]
        };
        let p90 = |errors: &Vec<f64>| errors[errors.len() * 9 / 10];
        let (free_median, given_median) = (median(&mut free_errors), median(&mut given_errors));
        let (free_p90, given_p90) = (p90(&free_errors), p90(&given_errors));
        assert!(
            given_median < 0.5 * free_median && given_p90 < 0.5 * free_p90,
            "{:?}: given median {given_median} p90 {given_p90}, free median {free_median} p90 {free_p90}",
            calibration.lens_model
        );
    }
}

#[test]
fn multi_tag_pose_with_a_given_rotation_uses_the_rig_and_rejects_a_misplaced_tag() {
    let mut known = room_tags();
    let calibration = fisheye_camera();
    let rig_from_camera_flu = Se3Transform {
        rotation: rotation_about([0.0, 1.0, 0.0], -10f64.to_radians()),
        translation: Translation3 {
            x: 0.3,
            y: 0.1,
            z: 0.5,
        },
    };
    let extrinsics = CameraExtrinsics::from_flu_pose(rig_from_camera_flu);
    let reference_from_rig = Se3Transform {
        rotation: rotation_about([0.0, 0.0, 1.0], 0.25),
        translation: Translation3 {
            x: 2.0,
            y: 2.0,
            z: 0.3,
        },
    };
    let truth = se3_compose(reference_from_rig, extrinsics.rig_from_camera);
    let mut rng = Rng(0x5eed_0104);
    let observations = observe(&known, &truth, &calibration, &mut rng, 0.0);
    assert!(observations.len() >= 3, "{}", observations.len());
    if let Some(tag) = known.tags.iter_mut().find(|tag| tag.id == 2) {
        tag.reference_from_tag.translation.y += 0.5;
    }
    assert!(observations.iter().any(|o| o.id == 2));
    let mut solver = MultiTagPoseSolver::new(known, MultiTagPoseConfig::default());
    let mut out = MultiTagPose::default();
    assert!(solver.solve_with_rotation_into(
        &observations,
        &calibration,
        Some(&extrinsics),
        &reference_from_rig.rotation,
        &mut out,
    ));
    let tag2 = out.tags.iter().find(|tag| tag.id == 2).expect("tag 2");
    assert!(!tag2.inlier, "{tag2:?}");
    assert_eq!(out.inlier_tags as usize, observations.len() - 1);
    let rig = out.reference_from_rig.expect("rig pose");
    assert!(
        translation_error(&rig, &reference_from_rig) < 1e-6,
        "{rig:?}"
    );
    assert!(rotation_difference(&rig.rotation, &reference_from_rig.rotation) < 1e-12);
    assert!(translation_error(&out.reference_from_camera, &truth) < 1e-6);
}
