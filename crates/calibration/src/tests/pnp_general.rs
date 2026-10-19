//! General PnP against synthetic ground truth: P3P, EPnP and SQPnP on
//! random scenes through pinhole and fisheye cameras, noise-free and noisy,
//! near-planar and distant point sets, RANSAC with up to half the points
//! wrong, and agreement with OpenCV 4.13 on the same correspondences.

use super::pnp_synthetic::{Rng, fisheye_camera, pinhole_camera};
use super::*;

const WIDTH: f64 = 1280.0;
const HEIGHT: f64 = 800.0;

struct Scene {
    truth: Se3Transform,
    object: Vec<Point3>,
    image: Vec<PixelCoordinate>,
}

fn in_image(pixel: PixelCoordinate) -> bool {
    pixel.u >= 0.0 && pixel.v >= 0.0 && pixel.u <= WIDTH - 1.0 && pixel.v <= HEIGHT - 1.0
}

fn random_rotation(rng: &mut Rng, max_angle: f64) -> RotationMatrix3 {
    let z = rng.range(-1.0, 1.0);
    let azimuth = rng.range(0.0, 2.0 * core::f64::consts::PI);
    let s = (1.0 - z * z).sqrt();
    let angle = rng.range(0.0, max_angle);
    rodrigues_to_matrix(RodriguesVector {
        x: s * azimuth.cos() * angle,
        y: s * azimuth.sin() * angle,
        z: z * angle,
    })
}

/// The lens's usable half extent of the image in normalized coordinates.
fn spread(calibration: &CameraCalibration) -> (f64, f64) {
    match calibration.lens_model {
        LensModel::Pinhole => (0.68, 0.43),
        LensModel::Fisheye => (1.4, 0.9),
    }
}

/// `n` points at depths `depth` across the whole image, seen from a
/// random pose.
fn scene(rng: &mut Rng, calibration: &CameraCalibration, n: usize, depth: (f64, f64)) -> Scene {
    let truth = Se3Transform {
        rotation: random_rotation(rng, core::f64::consts::PI),
        translation: Translation3 {
            x: rng.range(-1.0, 1.0),
            y: rng.range(-1.0, 1.0),
            z: rng.range(-1.0, 1.0),
        },
    };
    let object_from_camera = se3_inverse(truth);
    let (sx, sy) = spread(calibration);
    let mut object = Vec::with_capacity(n);
    let mut image = Vec::with_capacity(n);
    while object.len() < n {
        let z = rng.range(depth.0, depth.1);
        let camera = Point3 {
            x: rng.range(-sx, sx) * z,
            y: rng.range(-sy, sy) * z,
            z,
        };
        let Some(pixel) = project_camera_point_checked(camera, calibration) else {
            continue;
        };
        if !in_image(pixel) {
            continue;
        }
        object.push(transform_point(&object_from_camera, camera));
        image.push(pixel);
    }
    Scene {
        truth,
        object,
        image,
    }
}

/// `n` points on a 2 x 2 square (plus `thickness` of normal noise off its
/// plane) tilted up to 50 degrees, 3 to 5 units in front of the camera.
fn plane_scene(rng: &mut Rng, calibration: &CameraCalibration, n: usize, thickness: f64) -> Scene {
    let tilt_axis = rng.range(0.0, 2.0 * core::f64::consts::PI);
    let tilt = rodrigues_to_matrix(RodriguesVector {
        x: tilt_axis.cos() * rng.range(0.0, 0.87),
        y: tilt_axis.sin() * rng.range(0.0, 0.87),
        z: rng.range(-3.1, 3.1),
    });
    let truth = Se3Transform {
        rotation: tilt,
        translation: Translation3 {
            x: rng.range(-0.3, 0.3),
            y: rng.range(-0.3, 0.3),
            z: rng.range(3.0, 5.0),
        },
    };
    let mut object = Vec::with_capacity(n);
    let mut image = Vec::with_capacity(n);
    while object.len() < n {
        let point = Point3 {
            x: rng.range(-1.0, 1.0),
            y: rng.range(-1.0, 1.0),
            z: thickness * rng.normal(),
        };
        let Some(pixel) = project_camera_point_checked(transform_point(&truth, point), calibration)
        else {
            continue;
        };
        if !in_image(pixel) {
            continue;
        }
        object.push(point);
        image.push(pixel);
    }
    Scene {
        truth,
        object,
        image,
    }
}

/// `n` points in a cube of edge `extent` centred `distance` ahead: a small
/// angular spread, as distant structure gives.
fn distant_scene(
    rng: &mut Rng,
    calibration: &CameraCalibration,
    n: usize,
    extent: f64,
    distance: f64,
) -> Scene {
    let truth = Se3Transform {
        rotation: random_rotation(rng, core::f64::consts::PI),
        translation: Translation3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
    };
    let object_from_camera = se3_inverse(truth);
    let mut object = Vec::with_capacity(n);
    let mut image = Vec::with_capacity(n);
    let h = 0.5 * extent;
    while object.len() < n {
        let camera = Point3 {
            x: rng.range(-h, h),
            y: rng.range(-h, h),
            z: distance + rng.range(-h, h),
        };
        let pixel = project_camera_point_checked(camera, calibration).unwrap();
        object.push(transform_point(&object_from_camera, camera));
        image.push(pixel);
    }
    Scene {
        truth,
        object,
        image,
    }
}

fn add_noise(image: &mut [PixelCoordinate], rng: &mut Rng, sigma: f64) {
    for pixel in image {
        pixel.u += sigma * rng.normal();
        pixel.v += sigma * rng.normal();
    }
}

fn normalized(scene: &Scene, calibration: &CameraCalibration) -> Vec<Point2> {
    scene
        .image
        .iter()
        .map(|pixel| unproject_pixel(*pixel, calibration).unwrap())
        .collect()
}

/// Rotation error in radians and translation error relative to the
/// translation's length (or absolute below unit length).
fn pose_error(a: &Se3Transform, b: &Se3Transform) -> (f64, f64) {
    let d = [
        a.translation.x - b.translation.x,
        a.translation.y - b.translation.y,
        a.translation.z - b.translation.z,
    ];
    let t = &b.translation;
    let length = (t.x * t.x + t.y * t.y + t.z * t.z).sqrt().max(1.0);
    (
        rotation_angle_between(&a.rotation, &b.rotation),
        (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() / length,
    )
}

fn no_refine() -> PnpRefineConfig {
    PnpRefineConfig {
        max_iterations: 0,
        ..PnpRefineConfig::default()
    }
}

fn cameras() -> [CameraCalibration; 2] {
    [pinhole_camera(), fisheye_camera()]
}

#[test]
fn p3p_finds_the_true_pose_among_valid_solutions() {
    let mut rng = Rng(0x5eed_0001);
    let mut found = 0;
    let mut most = 0;
    let mut multiple = 0;
    let trials = 2000;
    for trial in 0..trials {
        let calibration = cameras()[trial % 2];
        let scene = scene(&mut rng, &calibration, 3, (1.0, 10.0));
        let rays = normalized(&scene, &calibration);
        let solutions = p3p(
            &[scene.object[0], scene.object[1], scene.object[2]],
            &[rays[0], rays[1], rays[2]],
        );
        assert!(solutions.len() <= 4);
        most = most.max(solutions.len());
        if solutions.len() > 2 {
            multiple += 1;
        }
        let mut hit = false;
        for pose in solutions.as_slice() {
            // Every solution puts every point in front, on its ray.
            for (o, x) in scene.object.iter().zip(&rays) {
                let c = transform_point(pose, *o);
                assert!(c.z > 0.0, "trial {trial}: a point behind the camera");
                let du = c.x / c.z - x.x;
                let dv = c.y / c.z - x.y;
                assert!(
                    (du * du + dv * dv).sqrt() < 1e-8,
                    "trial {trial}: off its ray"
                );
            }
            let (rotation, translation) = pose_error(pose, &scene.truth);
            hit |= rotation < 1e-7 && translation < 1e-7;
        }
        found += usize::from(hit);
    }
    // Lambda Twist misses nothing on well-spread triples.
    assert!(
        found >= trials - 2,
        "true pose found in {found} of {trials}"
    );
    assert!(most >= 3, "never more than {most} solutions");
    assert!(multiple > 0);
}

#[test]
fn p3p_rejects_collinear_and_invalid_points() {
    let object = [
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        Point3 {
            x: 1.0,
            y: 1.0,
            z: 1.0,
        },
        Point3 {
            x: 2.0,
            y: 2.0,
            z: 2.0,
        },
    ];
    let rays = [
        Point2 { x: 0.0, y: 0.0 },
        Point2 { x: 0.1, y: 0.0 },
        Point2 { x: 0.0, y: 0.1 },
    ];
    assert!(p3p(&object, &rays).is_empty());
    let mut coincident = object;
    coincident[1] = coincident[0];
    assert!(p3p(&coincident, &rays).is_empty());
    let nan = [Point2 {
        x: f64::NAN,
        y: 0.0,
    }; 3];
    let spread = [
        object[0],
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
    ];
    assert!(p3p(&spread, &nan).is_empty());
}

#[test]
fn epnp_and_sqpnp_recover_noise_free_poses_exactly() {
    let mut rng = Rng(0x5eed_0002);
    for calibration in cameras() {
        for n in [5, 6, 10, 50, 300] {
            for _ in 0..10 {
                let scene = scene(&mut rng, &calibration, n, (1.0, 10.0));
                let rays = normalized(&scene, &calibration);
                for (name, pose) in [
                    ("epnp", epnp(&scene.object, &rays)),
                    ("sqpnp", sqpnp(&scene.object, &rays)),
                ] {
                    let pose = pose.unwrap_or_else(|| panic!("{name} n={n}: no pose"));
                    let (rotation, translation) = pose_error(&pose, &scene.truth);
                    assert!(
                        rotation < 1e-7 && translation < 1e-7,
                        "{name} n={n} {:?}: {rotation:e} rad, {translation:e}",
                        calibration.lens_model
                    );
                }
            }
        }
    }
}

#[test]
fn epnp_on_four_points_is_mostly_exact() {
    // Four points leave EPnP's distance equations barely determined, with
    // local minima. On noise-free four-point scenes like these OpenCV 4.13's
    // EPnP is exact (1e-6 rad) on 35 % of them; ours, whose weight fit runs
    // to convergence, on about three quarters. P3P and SQPnP are exact on
    // all of them.
    let mut rng = Rng(0x5eed_000a);
    for calibration in cameras() {
        let trials = 300;
        let exact = (0..trials)
            .filter(|_| {
                let scene = scene(&mut rng, &calibration, 4, (1.0, 10.0));
                let pose = epnp(&scene.object, &normalized(&scene, &calibration)).unwrap();
                let (rotation, translation) = pose_error(&pose, &scene.truth);
                rotation < 1e-6 && translation < 1e-6
            })
            .count();
        assert!(exact * 10 >= trials * 7, "{exact} of {trials} exact");
    }
}

#[test]
fn sqpnp_on_three_points_returns_an_exact_solution() {
    let mut rng = Rng(0x5eed_0003);
    for trial in 0..200 {
        let calibration = cameras()[trial % 2];
        let scene = scene(&mut rng, &calibration, 3, (1.0, 10.0));
        let rays = normalized(&scene, &calibration);
        let pose = sqpnp(&scene.object, &rays).expect("a pose");
        for (o, x) in scene.object.iter().zip(&rays) {
            let c = transform_point(&pose, *o);
            assert!(c.z > 0.0);
            let error = ((c.x / c.z - x.x).powi(2) + (c.y / c.z - x.y).powi(2)).sqrt();
            assert!(error < 1e-7, "trial {trial}: {error:e}");
        }
    }
}

#[test]
fn solvers_with_noise_stay_near_the_truth_and_refinement_reaches_the_noise_floor() {
    let mut rng = Rng(0x5eed_0004);
    let sigma = 0.5;
    let mut solver = PnpSolver::new();
    for calibration in cameras() {
        let mut worst = [(0.0f64, 0.0f64); 3];
        for _ in 0..40 {
            let mut scene = scene(&mut rng, &calibration, 60, (2.0, 8.0));
            add_noise(&mut scene.image, &mut rng, sigma);
            for (k, method) in [PnpMethod::Epnp, PnpMethod::Sqpnp, PnpMethod::P3p]
                .into_iter()
                .enumerate()
            {
                let raw = solver
                    .solve(
                        &scene.object,
                        &scene.image,
                        &calibration,
                        method,
                        no_refine(),
                    )
                    .unwrap();
                let refined = solver
                    .solve(
                        &scene.object,
                        &scene.image,
                        &calibration,
                        method,
                        PnpRefineConfig::default(),
                    )
                    .unwrap();
                assert!(refined.rms_px <= raw.rms_px + 1e-12);
                // The least-squares optimum's residual: sigma * sqrt(2) less
                // the six fitted degrees of freedom.
                if method != PnpMethod::P3p {
                    assert!(refined.rms_px < 0.85, "{method:?}: {} px", refined.rms_px);
                }
                let (rotation, translation) = pose_error(&raw.camera_from_object, &scene.truth);
                worst[k].0 = worst[k].0.max(rotation);
                worst[k].1 = worst[k].1.max(translation);
                let (rotation, translation) = pose_error(&refined.camera_from_object, &scene.truth);
                if method != PnpMethod::P3p {
                    assert!(
                        rotation < 0.3f64.to_radians() && translation < 0.01,
                        "{method:?} refined: {} deg, {translation}",
                        rotation.to_degrees()
                    );
                }
            }
        }
        // Unrefined: EPnP and SQPnP use every point; P3P only three.
        assert!(worst[0].0 < 1.0f64.to_radians(), "epnp {worst:?}");
        assert!(worst[1].0 < 0.5f64.to_radians(), "sqpnp {worst:?}");
        assert!(worst[0].1 < 0.03 && worst[1].1 < 0.02, "{worst:?}");
    }
}

#[test]
fn planar_and_near_planar_points_solve() {
    let mut rng = Rng(0x5eed_0005);
    for calibration in cameras() {
        for thickness in [0.0, 1e-6, 1e-4, 1e-2] {
            for _ in 0..10 {
                let scene = plane_scene(&mut rng, &calibration, 30, thickness);
                let rays = normalized(&scene, &calibration);
                for (name, pose) in [
                    ("epnp", epnp(&scene.object, &rays)),
                    ("sqpnp", sqpnp(&scene.object, &rays)),
                ] {
                    let pose = pose.unwrap_or_else(|| panic!("{name} {thickness}: no pose"));
                    let (rotation, translation) = pose_error(&pose, &scene.truth);
                    assert!(
                        rotation < 1e-6 && translation < 1e-6,
                        "{name} thickness {thickness}: {rotation:e} rad, {translation:e}"
                    );
                }
                let mut noisy = plane_scene(&mut rng, &calibration, 30, thickness);
                add_noise(&mut noisy.image, &mut rng, 0.5);
                for method in [PnpMethod::Epnp, PnpMethod::Sqpnp] {
                    let refined = solve_pnp(
                        &noisy.object,
                        &noisy.image,
                        &calibration,
                        method,
                        PnpRefineConfig::default(),
                    )
                    .unwrap();
                    let (rotation, translation) =
                        pose_error(&refined.camera_from_object, &noisy.truth);
                    assert!(
                        rotation < 1.0f64.to_radians() && translation < 0.02,
                        "{method:?} thickness {thickness}: {} deg, {translation}",
                        rotation.to_degrees()
                    );
                }
            }
        }
    }
}

#[test]
fn distant_points_with_a_small_angular_spread_solve() {
    let mut rng = Rng(0x5eed_0006);
    for calibration in cameras() {
        for _ in 0..10 {
            let scene = distant_scene(&mut rng, &calibration, 40, 1.0, 15.0);
            let rays = normalized(&scene, &calibration);
            for (name, pose) in [
                ("epnp", epnp(&scene.object, &rays)),
                ("sqpnp", sqpnp(&scene.object, &rays)),
            ] {
                let (rotation, translation) = pose_error(&pose.unwrap(), &scene.truth);
                assert!(
                    rotation < 1e-6 && translation < 1e-5,
                    "{name}: {rotation:e} rad, {translation:e}"
                );
            }
            let mut noisy = distant_scene(&mut rng, &calibration, 40, 1.0, 15.0);
            add_noise(&mut noisy.image, &mut rng, 0.3);
            let refined = solve_pnp(
                &noisy.object,
                &noisy.image,
                &calibration,
                PnpMethod::Sqpnp,
                PnpRefineConfig::default(),
            )
            .unwrap();
            // The camera sits at the origin: judge where it is, in units of
            // the 15 m range.
            let camera = se3_inverse(refined.camera_from_object).translation;
            let offset = (camera.x * camera.x + camera.y * camera.y + camera.z * camera.z).sqrt();
            assert!(offset / 15.0 < 0.1, "camera {offset} m off");
            assert!(refined.rms_px < 0.5, "{} px", refined.rms_px);
        }
    }
}

/// Replaces a `fraction` of the pixels by uniformly random ones at least
/// 30 px from the truth; returns which points are outliers.
fn corrupt(image: &mut [PixelCoordinate], rng: &mut Rng, fraction: f64) -> Vec<bool> {
    let n = image.len();
    let count = (fraction * n as f64).round() as usize;
    let mut outlier = vec![false; n];
    let mut placed = 0;
    while placed < count {
        let i = (rng.uniform() * n as f64) as usize % n;
        if outlier[i] {
            continue;
        }
        let pixel = PixelCoordinate {
            u: rng.range(0.0, WIDTH - 1.0),
            v: rng.range(0.0, HEIGHT - 1.0),
        };
        let du = pixel.u - image[i].u;
        let dv = pixel.v - image[i].v;
        if du * du + dv * dv < 30.0 * 30.0 {
            continue;
        }
        image[i] = pixel;
        outlier[i] = true;
        placed += 1;
    }
    outlier
}

#[test]
fn ransac_rejects_up_to_half_outliers_on_both_lenses() {
    let mut rng = Rng(0x5eed_0007);
    let mut solver = PnpSolver::new();
    let mut out = PnpRansacResult::default();
    for calibration in cameras() {
        for (fraction, sample) in [
            (0.0, PnpRansacSample::P3p),
            (0.2, PnpRansacSample::P3p),
            (0.5, PnpRansacSample::P3p),
            (0.3, PnpRansacSample::Epnp { points: 5 }),
            (0.5, PnpRansacSample::Epnp { points: 6 }),
        ] {
            for trial in 0..8 {
                let mut scene = scene(&mut rng, &calibration, 120, (2.0, 8.0));
                add_noise(&mut scene.image, &mut rng, 0.5);
                let outlier = corrupt(&mut scene.image, &mut rng, fraction);
                let config = PnpRansacConfig {
                    threshold_px: 3.0,
                    max_iterations: 2000,
                    seed: trial,
                    sample,
                    ..PnpRansacConfig::default()
                };
                solver
                    .solve_ransac_into(&scene.object, &scene.image, &calibration, config, &mut out)
                    .unwrap();
                let wrong = out.inliers.iter().filter(|&&i| outlier[i]).count();
                let kept = out.inliers.len() - wrong;
                let true_inliers = outlier.iter().filter(|&&o| !o).count();
                let label = format!(
                    "{:?} {fraction} {sample:?} trial {trial}",
                    calibration.lens_model
                );
                assert_eq!(wrong, 0, "{label}: outliers kept");
                assert!(
                    kept as f64 >= 0.97 * true_inliers as f64,
                    "{label}: {kept} of {true_inliers} inliers"
                );
                assert!(out.inliers.windows(2).all(|w| w[0] < w[1]));
                let (rotation, translation) = pose_error(&out.camera_from_object, &scene.truth);
                assert!(
                    rotation < 0.3f64.to_radians() && translation < 0.01,
                    "{label}: {} deg, {translation}",
                    rotation.to_degrees()
                );
                assert!(out.rms_px < 0.9, "{label}: {} px", out.rms_px);
                if fraction == 0.0 {
                    assert!(
                        out.iterations <= 10,
                        "{label}: {} iterations",
                        out.iterations
                    );
                }
            }
        }
    }
}

#[test]
fn ransac_is_deterministic_per_seed_and_reuses_its_buffers() {
    let mut rng = Rng(0x5eed_0008);
    let calibration = pinhole_camera();
    let mut scene = scene(&mut rng, &calibration, 80, (2.0, 8.0));
    add_noise(&mut scene.image, &mut rng, 0.5);
    corrupt(&mut scene.image, &mut rng, 0.4);
    let config = PnpRansacConfig {
        seed: 42,
        ..PnpRansacConfig::default()
    };
    let first = solve_pnp_ransac(&scene.object, &scene.image, &calibration, config).unwrap();
    let again = solve_pnp_ransac(&scene.object, &scene.image, &calibration, config).unwrap();
    assert_eq!(first, again);
    let mut solver = PnpSolver::new();
    solver.reserve(scene.object.len());
    let mut out = PnpRansacResult::default();
    out.inliers.reserve(scene.object.len());
    let buffer = out.inliers.as_ptr();
    for _ in 0..3 {
        solver
            .solve_ransac_into(&scene.object, &scene.image, &calibration, config, &mut out)
            .unwrap();
        assert_eq!(out, first);
        assert_eq!(out.inliers.as_ptr(), buffer);
    }
    // Another seed draws other samples but lands on the same inliers.
    let other = solve_pnp_ransac(
        &scene.object,
        &scene.image,
        &calibration,
        PnpRansacConfig { seed: 7, ..config },
    )
    .unwrap();
    assert_eq!(other.inliers, first.inliers);
}

#[test]
fn ransac_and_solve_report_bad_input() {
    let calibration = pinhole_camera();
    let mut rng = Rng(0x5eed_0009);
    let scene = scene(&mut rng, &calibration, 10, (2.0, 8.0));
    let config = PnpRansacConfig::default();
    assert_eq!(
        solve_pnp_ransac(&scene.object, &scene.image[..9], &calibration, config),
        Err(CalibrationSolveError::MismatchedPointCounts {
            object_points: 10,
            image_points: 9
        })
    );
    assert_eq!(
        solve_pnp_ransac(&scene.object[..2], &scene.image[..2], &calibration, config),
        Err(CalibrationSolveError::InsufficientPoints {
            required: 3,
            provided: 2
        })
    );
    assert_eq!(
        solve_pnp_ransac(
            &scene.object[..4],
            &scene.image[..4],
            &calibration,
            PnpRansacConfig {
                sample: PnpRansacSample::Epnp { points: 5 },
                ..config
            }
        ),
        Err(CalibrationSolveError::InsufficientPoints {
            required: 5,
            provided: 4
        })
    );
    assert_eq!(
        solve_pnp_ransac(
            &scene.object,
            &scene.image,
            &calibration,
            PnpRansacConfig {
                threshold_px: 0.0,
                ..config
            }
        ),
        Err(CalibrationSolveError::DegenerateGeometry)
    );
    let mut uncalibrated = calibration;
    uncalibrated.intrinsics.fx = f64::NAN;
    assert!(solve_pnp_ransac(&scene.object, &scene.image, &uncalibrated, config).is_err());
    assert!(
        solve_pnp(
            &scene.object,
            &scene.image,
            &uncalibrated,
            PnpMethod::Sqpnp,
            no_refine()
        )
        .is_none()
    );
    assert!(
        solve_pnp(
            &scene.object[..3],
            &scene.image[..3],
            &calibration,
            PnpMethod::Epnp,
            no_refine()
        )
        .is_none()
    );
    // Every point on one spot: nothing to solve.
    let same = vec![scene.object[0]; 10];
    assert!(epnp(&same, &normalized(&scene, &calibration)).is_none());
    assert!(sqpnp(&same, &normalized(&scene, &calibration)).is_none());
}

/// Agreement with OpenCV 4.13 on the same correspondences. A script kept
/// outside the repository builds seeded scenes, projects them through the
/// two test cameras (`cv2.projectPoints`, `cv2.fisheye.projectPoints`), adds
/// 0.4 px of noise (none for one scene; 0.3 px and 12 gross outliers for
/// RANSAC), undistorts
/// with `undistortPointsIter` / `fisheye.undistortPoints` at tight criteria,
/// and runs `solvePnP` (`SOLVEPNP_EPNP`, `SOLVEPNP_SQPNP`, `SOLVEPNP_P3P`)
/// and `solvePnPRansac` (`SOLVEPNP_EPNP`, 3 px over the mean focal length,
/// confidence 0.999) on the normalized points with `K = I`.
mod opencv {
    use super::*;

    fn object(points: &[[f64; 3]]) -> Vec<Point3> {
        points
            .iter()
            .map(|p| Point3 {
                x: p[0],
                y: p[1],
                z: p[2],
            })
            .collect()
    }

    fn pixels(points: &[[f64; 2]]) -> Vec<PixelCoordinate> {
        points
            .iter()
            .map(|p| PixelCoordinate { u: p[0], v: p[1] })
            .collect()
    }

    fn pose((rotation, t): ([[f64; 3]; 3], [f64; 3])) -> Se3Transform {
        Se3Transform {
            rotation: RotationMatrix3 { m: rotation },
            translation: Translation3 {
                x: t[0],
                y: t[1],
                z: t[2],
            },
        }
    }

    /// SQPnP's error: each camera point's squared distance from its ray.
    fn object_space_error(object: &[Point3], rays: &[Point2], pose: &Se3Transform) -> f64 {
        object
            .iter()
            .zip(rays)
            .map(|(o, x)| {
                let c = transform_point(pose, *o);
                let ray = [x.x, x.y, 1.0];
                let along = (c.x * ray[0] + c.y * ray[1] + c.z * ray[2])
                    / (ray[0] * ray[0] + ray[1] * ray[1] + 1.0);
                (c.x - along * ray[0]).powi(2)
                    + (c.y - along * ray[1]).powi(2)
                    + (c.z - along).powi(2)
            })
            .sum()
    }

    fn assert_pose(label: &str, ours: &Se3Transform, theirs: &Se3Transform, tolerance: f64) {
        let (rotation, translation) = pose_error(ours, theirs);
        assert!(
            rotation < tolerance && translation < tolerance,
            "{label}: {rotation:e} rad, {translation:e} from OpenCV"
        );
    }

    #[test]
    fn unprojection_epnp_and_sqpnp_match_opencv() {
        for (
            label,
            exact,
            planar,
            truth,
            calibration,
            object_points,
            pixel_points,
            normalized_points,
            opencv_epnp,
            opencv_sqpnp,
        ) in [
            (
                "pinhole",
                false,
                false,
                pose(PINHOLE_TRUTH),
                pinhole_camera(),
                &PINHOLE_OBJECT[..],
                &PINHOLE_PIXELS[..],
                &PINHOLE_NORMALIZED[..],
                PINHOLE_EPNP,
                PINHOLE_SQPNP,
            ),
            (
                "fisheye",
                false,
                false,
                pose(FISHEYE_TRUTH),
                fisheye_camera(),
                &FISHEYE_OBJECT[..],
                &FISHEYE_PIXELS[..],
                &FISHEYE_NORMALIZED[..],
                FISHEYE_EPNP,
                FISHEYE_SQPNP,
            ),
            (
                "planar",
                false,
                true,
                pose(PLANAR_TRUTH),
                pinhole_camera(),
                &PLANAR_OBJECT[..],
                &PLANAR_PIXELS[..],
                &PLANAR_NORMALIZED[..],
                PLANAR_EPNP,
                PLANAR_SQPNP,
            ),
            (
                "noise-free fisheye",
                true,
                false,
                pose(EXACT_TRUTH),
                fisheye_camera(),
                &EXACT_OBJECT[..],
                &EXACT_PIXELS[..],
                &EXACT_NORMALIZED[..],
                EXACT_EPNP,
                EXACT_SQPNP,
            ),
        ] {
            let object = object(object_points);
            let image = pixels(pixel_points);
            let rays: Vec<Point2> = image
                .iter()
                .map(|p| unproject_pixel(*p, &calibration).unwrap())
                .collect();
            for (ours, theirs) in rays.iter().zip(normalized_points) {
                let error = (ours.x - theirs[0]).abs().max((ours.y - theirs[1]).abs());
                assert!(error < 1e-10, "{label}: unprojection {error:e} from OpenCV");
            }
            // Noise-free, both are exact. With noise, SQPnP: both minimise
            // the same object-space error, and ours gets at least as low.
            // OpenCV's SQP stops short: on the fisheye scene its pose's
            // error is 2.7 % above ours and its gradient 0.05, against about
            // 1e-5 (finite differences) at ours. EPnP: OpenCV stops its
            // weight fit after five Gauss-Newton steps and ours runs to
            // convergence, so the poses differ at the noise level.
            let (sqpnp_tolerance, epnp_tolerance) = if exact {
                // The angle's resolution (acos near 1) is 2e-8 rad.
                (1e-7, 1e-7)
            } else {
                (1e-2, 5e-3)
            };
            let ours = sqpnp(&object, &rays).unwrap();
            let theirs = pose(opencv_sqpnp);
            let (ours_cost, theirs_cost) = (
                object_space_error(&object, &rays, &ours),
                object_space_error(&object, &rays, &theirs),
            );
            assert!(
                ours_cost <= theirs_cost * (1.0 + 1e-9) + 1e-20 * object.len() as f64,
                "{label} sqpnp: {ours_cost:e} against OpenCV's {theirs_cost:e}"
            );
            assert_pose(&format!("{label} sqpnp"), &ours, &theirs, sqpnp_tolerance);
            let solved = solve_pnp(&object, &image, &calibration, PnpMethod::Sqpnp, no_refine());
            assert_eq!(solved.unwrap().camera_from_object, ours);
            let ours = epnp(&object, &rays).unwrap();
            let theirs = pose(opencv_epnp);
            if planar {
                // On a plane OpenCV keeps four control points (a singular
                // spread it pseudo-inverts) where ours takes three, as the
                // EPnP paper does: judged against the truth instead.
                let ours_error = pose_error(&ours, &truth);
                let theirs_error = pose_error(&theirs, &truth);
                assert!(
                    ours_error.0 <= theirs_error.0 && ours_error.1 <= theirs_error.1,
                    "{label} epnp: {ours_error:?} from the truth, OpenCV {theirs_error:?}"
                );
            } else {
                assert_pose(&format!("{label} epnp"), &ours, &theirs, epnp_tolerance);
            }
            let solved = solve_pnp(&object, &image, &calibration, PnpMethod::Epnp, no_refine());
            assert_eq!(solved.unwrap().camera_from_object, ours);
        }
    }

    #[test]
    fn p3p_matches_opencv() {
        let calibration = pinhole_camera();
        for (label, object_points, pixel_points, theirs) in [
            ("exact", P3P_EXACT_OBJECT, P3P_EXACT_PIXELS, P3P_EXACT_POSE),
            ("noisy", P3P_NOISY_OBJECT, P3P_NOISY_PIXELS, P3P_NOISY_POSE),
        ] {
            let solved = solve_pnp(
                &object(&object_points),
                &pixels(&pixel_points),
                &calibration,
                PnpMethod::P3p,
                no_refine(),
            )
            .unwrap();
            assert_pose(label, &solved.camera_from_object, &pose(theirs), 1e-9);
        }
    }

    #[test]
    fn ransac_matches_opencv() {
        let calibration = pinhole_camera();
        let object = object(&RANSAC_OBJECT);
        let image = pixels(&RANSAC_PIXELS);
        for sample in [PnpRansacSample::P3p, PnpRansacSample::Epnp { points: 5 }] {
            let result = solve_pnp_ransac(
                &object,
                &image,
                &calibration,
                PnpRansacConfig {
                    threshold_px: 3.0,
                    confidence: 0.999,
                    max_iterations: 1000,
                    sample,
                    ..PnpRansacConfig::default()
                },
            )
            .unwrap();
            assert_eq!(result.inliers, RANSAC_INLIERS, "{sample:?}");
            // OpenCV's final pose is EPnP on the inliers; ours is refined in
            // pixels, so it lies close by and fits the inlier pixels better.
            let theirs = pose(RANSAC_POSE);
            assert_pose(
                &format!("{sample:?}"),
                &result.camera_from_object,
                &theirs,
                5e-3,
            );
            let inlier_object: Vec<Point3> = RANSAC_INLIERS.iter().map(|&i| object[i]).collect();
            let inlier_image: Vec<PixelCoordinate> =
                RANSAC_INLIERS.iter().map(|&i| image[i]).collect();
            let theirs_rms =
                reprojection_rms(&inlier_object, &inlier_image, &calibration, &theirs).unwrap();
            assert!(
                result.rms_px < theirs_rms,
                "{sample:?}: {} px against OpenCV's {theirs_rms} px",
                result.rms_px
            );
        }
    }

    // Generated with OpenCV 4.13.0 (see the comment above).

    const PINHOLE_OBJECT: [[f64; 3]; 12] = [
        [0.8283382317114945, 1.4280325675404544, 1.4940142825396925],
        [1.4992896616109763, 1.657399324308945, -0.19230805441362045],
        [6.796721314866416, 5.605716568830855, -0.5066074930456967],
        [6.379357902255856, 4.729885125256277, -0.2155642823352449],
        [5.686536988625883, 3.9614558997076004, -0.12807968914359505],
        [2.2541328099745064, 1.6302508307595425, 0.6177072513111203],
        [2.7710559521874876, 0.4942886900360702, 2.1724191216955924],
        [1.8977521329637912, 1.553212580006698, 0.8148120303843984],
        [5.233108440817464, 1.0985331452464726, 4.540879782922042],
        [4.085190483908797, 5.747725760310682, 1.357442285150308],
        [1.8619760580353428, 3.295631998015803, -0.2141625558880988],
        [1.76755029990379, 0.5248692852397328, 0.8915846606449899],
    ];

    const PINHOLE_PIXELS: [[f64; 2]; 12] = [
        [959.9232666697295, 115.31501974295637],
        [259.64392204194075, 394.6415609870108],
        [199.86239410882035, 434.817083363941],
        [244.5147120910281, 477.0694507574413],
        [266.67876162216976, 504.72469386375036],
        [539.6158063240462, 473.5624172779598],
        [993.2871684481945, 636.1793906381063],
        [622.9947821335229, 408.26883658786966],
        [988.331501875902, 572.9778977630133],
        [375.1535618370061, 145.47264160856056],
        [171.06499722418067, 131.27778131687742],
        [852.6457537040742, 679.9324446590907],
    ];

    const PINHOLE_NORMALIZED: [[f64; 2]; 12] = [
        [0.38157722411114614, -0.3396056712604224],
        [-0.4368334650344284, -0.008720408175318814],
        [-0.5160612796953529, 0.03858139946079667],
        [-0.45733221458085954, 0.08748467739867677],
        [-0.42945739793600923, 0.11923732394094994],
        [-0.10752801005923997, 0.07918239960012696],
        [0.41956665976347013, 0.27602901791716256],
        [-0.01539097295911679, 0.0069041053050535066],
        [0.40894151941086365, 0.19919126908955434],
        [-0.30241466818280827, -0.29720555250927605],
        [-0.5738423221358963, -0.3347723580174182],
        [0.24809361880464031, 0.32016921198057957],
    ];

    const PINHOLE_TRUTH: ([[f64; 3]; 3], [f64; 3]) = (
        [
            [-0.1924503848951451, -0.4740872451674934, 0.8591880663296062],
            [
                0.6014661288914699,
                -0.7488003122142705,
                -0.27845392477772846,
            ],
            [0.7753717464223341, 0.463183955245978, 0.42925432840295474],
        ],
        [0.3590255149245344, 0.2699538472697821, 0.16631466352672863],
    );

    const PINHOLE_EPNP: ([[f64; 3]; 3], [f64; 3]) = (
        [
            [
                -0.19229421833850413,
                -0.47432667233955045,
                0.8590908808158028,
            ],
            [0.6016237013925263, -0.7485982901862231, -0.2786566379130763],
            [0.7752882402799229, 0.4632653751766386, 0.4293172913430202],
        ],
        [0.3594395502338107, 0.2682064623286912, 0.1670028019896872],
    );

    const PINHOLE_SQPNP: ([[f64; 3]; 3], [f64; 3]) = (
        [
            [
                -0.19222437465260322,
                -0.47424297913976543,
                0.8591527143215316,
            ],
            [0.6017286114228563, -0.7485491926314644, -0.2785619938288498],
            [0.7752241404810203, 0.4634303647231404, 0.42925496976510347],
        ],
        [0.3586143897616849, 0.2681427290224704, 0.16579504092333164],
    );

    const FISHEYE_OBJECT: [[f64; 3]; 12] = [
        [8.775100186190224, 3.8486682646209966, 0.8504349538482545],
        [8.02294264461056, -1.1077164784057436, -0.6999121052399162],
        [3.5573950829218823, 6.206718353762483, 5.243668332538977],
        [8.118558738232315, 4.1173616959984205, 2.183859818865782],
        [4.060163847367633, 2.288829688160068, 1.0933063795016362],
        [5.891858469160069, 2.809971106773958, 5.379896594820995],
        [7.001621401458474, -0.524209691303805, 0.8867209053620629],
        [5.093750613227453, -3.5598780433677595, 5.675697573936799],
        [4.436961046958555, 2.466671219245189, -0.5253262962815338],
        [1.0151672176617739, 4.237039184080087, 5.756124259778997],
        [11.795470976548172, -3.3283237485156483, 0.13336040477758168],
        [3.262129523971174, -3.4421848910964545, 7.628680559733468],
    ];

    const FISHEYE_PIXELS: [[f64; 2]; 12] = [
        [900.2460171276754, 532.3852089884546],
        [996.7615640329424, 270.317677449069],
        [552.7701547282895, 678.0579594568701],
        [829.8555158056132, 543.5576203125056],
        [831.1866352104128, 552.4503219442844],
        [634.7761605896392, 479.1318952307953],
        [908.4202141223458, 293.3413670331084],
        [594.7018186762035, 136.50841203369228],
        [982.645014045947, 580.4814084406066],
        [383.8510319888991, 625.2929848591959],
        [947.1211704931922, 214.20987310643878],
        [459.13170200125836, 155.62798201205692],
    ];

    const FISHEYE_NORMALIZED: [[f64; 2]; 12] = [
        [0.7302150769853168, 0.37766879096988915],
        [1.187920171101427, -0.42678633260439636],
        [-0.2510292554530932, 0.7897795123824805],
        [0.49524667434991754, 0.3811735888089236],
        [0.502516466576843, 0.4075585706583026],
        [-0.015844395783258254, 0.1901519810919344],
        [0.7480770368784894, -0.2933372880286704],
        [-0.12727342687401477, -0.7101869379340996],
        [1.1676341146669398, 0.6222747287226348],
        [-0.7969692235927036, 0.700668214676267],
        [0.9728108433718832, -0.5844517691019573],
        [-0.5243190103617207, -0.69593336036728],
    ];

    const FISHEYE_TRUTH: ([[f64; 3]; 3], [f64; 3]) = (
        [
            [
                0.6751335956271359,
                -0.004500586439033151,
                -0.7376817557573724,
            ],
            [
                -0.07955999263386054,
                0.9937045231016708,
                -0.0788766653667678,
            ],
            [0.7333926885561887, 0.11194224175433418, 0.6705252410486419],
        ],
        [
            -0.12895985561292866,
            -0.4062020033725604,
            -0.3937213231023662,
        ],
    );

    const FISHEYE_EPNP: ([[f64; 3]; 3], [f64; 3]) = (
        [
            [
                0.6771951574014852,
                -0.004195402515251974,
                -0.735791490430348,
            ],
            [-0.07869118816584089, 0.9938357324402591, -0.078091189195593],
            [0.7315834987867249, 0.11078328178325779, 0.6726906040523424],
        ],
        [
            -0.16593195147662043,
            -0.41231489935446725,
            -0.3945168702345816,
        ],
    );

    const FISHEYE_SQPNP: ([[f64; 3]; 3], [f64; 3]) = (
        [
            [
                0.6748661479912622,
                -0.004834893653819332,
                -0.7379243227450849,
            ],
            [
                -0.07896434446161243,
                0.9937638437395264,
                -0.07872772815082257,
            ],
            [0.7337031515532584, 0.11140038904509383, 0.6702757930295694],
        ],
        [
            -0.1258190448683968,
            -0.40901463454642695,
            -0.39729517028980577,
        ],
    );

    const PLANAR_OBJECT: [[f64; 3]; 10] = [
        [-0.4883475021765694, 1.9224419525892984, 3.7038296897116214],
        [-1.1374289162531295, 0.5124720176919524, 3.371960937025656],
        [-1.6678677016142376, 2.369376678995232, 3.279553500561179],
        [-1.1197452182556182, 1.5926032292407022, 3.4429001547690827],
        [-2.1979154101413627, 2.1076010528520754, 3.0614058862008275],
        [-1.610485784591322, 1.2533055964206488, 3.2351701221866715],
        [-0.4651912025643985, 1.443072954775192, 3.6841968398847],
        [-1.694578155721687, 1.8656465436140013, 3.2394132224728693],
        [-1.6222695794694635, 2.0701107023827756, 3.279199818244544],
        [-2.419059095617969, 0.5829761765604354, 2.8862894968388666],
    ];

    const PLANAR_PIXELS: [[f64; 2]; 10] = [
        [907.4213654826168, 409.7121767694403],
        [657.9302632867194, 193.86905922091833],
        [693.9838938026943, 573.9321830895668],
        [752.547159114386, 406.944101128485],
        [567.6738417982693, 575.3179011195331],
        [615.6493735711905, 389.10402343261524],
        [885.7877829432827, 322.2150460985116],
        [649.4576365509279, 499.4432218184849],
        [680.2390510949823, 525.8886344547186],
        [365.22231694379684, 337.0094038362905],
    ];

    const PLANAR_NORMALIZED: [[f64; 2]; 10] = [
        [0.30530120060668986, 0.008638216548690038],
        [0.023408261721087658, -0.23300183155465784],
        [0.06336316332844674, 0.19148916439616412],
        [0.12760288224420008, 0.005456800687740667],
        [-0.07707351904649407, 0.19313740636517898],
        [-0.02346683426325737, -0.014206357200372798],
        [0.28041223973214513, -0.09018774986294217],
        [0.01374106586811386, 0.10765269723255663],
        [0.04780950148632388, 0.1372299087190926],
        [-0.3070755825788148, -0.07370022835601298],
    ];

    const PLANAR_TRUTH: ([[f64; 3]; 3], [f64; 3]) = (
        [
            [0.8872258244399042, 0.3739977275301952, 0.27010375089802485],
            [
                -0.19533714825699264,
                0.8349560894980467,
                -0.5144819988308199,
            ],
            [-0.41793987002648847, 0.4037004191382267, 0.8138502544263669],
        ],
        [
            -0.009430344118569689,
            0.24386755029943952,
            0.19006575337089726,
        ],
    );

    const PLANAR_EPNP: ([[f64; 3]; 3], [f64; 3]) = (
        [
            [0.8887316318163113, 0.3739813558721765, 0.2651302171935987],
            [-0.1939973946901028, 0.830822070282894, -0.5216317651220047],
            [-0.4153565907296631, 0.41215607843492286, 0.810929262973397],
        ],
        [0.00946227975728986, 0.2763794424538661, 0.18198149912298334],
    );

    const PLANAR_SQPNP: ([[f64; 3]; 3], [f64; 3]) = (
        [
            [0.888306032641835, 0.3743647959485253, 0.26601389423588795],
            [
                -0.19656598070826686,
                0.8334249611867531,
                -0.5164926420570348,
            ],
            [-0.4150592820312785, 0.4065142477518815, 0.8139238040347521],
        ],
        [
            0.005304436732784013,
            0.25105310867152564,
            0.18342217960268847,
        ],
    );

    const EXACT_OBJECT: [[f64; 3]; 8] = [
        [2.684375376736919, 0.8396480157705559, 0.2912097142443085],
        [0.04633771908692259, 2.3039084277908097, 4.127979012260363],
        [0.2614099717754672, 1.0931673673162285, 3.3962374976868523],
        [0.5053203840346389, 3.6141826709980487, 2.3961700248894804],
        [3.8976665823542382, 3.143389308357306, 1.024034951240755],
        [-0.36407524970843413, 1.6091460371687902, 2.080043624093755],
        [5.938400993766711, 5.89469668952287, -0.04279555700670455],
        [-2.0584276355357454, 7.41567888691152, 6.557972485206848],
    ];

    const EXACT_PIXELS: [[f64; 2]; 8] = [
        [961.5874039242408, 401.0388582191385],
        [444.53741889455193, 223.57966184973503],
        [506.4520622995625, 135.26175712160642],
        [471.9415591208693, 433.90712033062096],
        [800.8741299867291, 495.9997384958241],
        [402.9088459931586, 245.52394145921858],
        [791.4176183278291, 611.6161289703932],
        [314.7845430812235, 392.7492767793665],
    ];

    const EXACT_NORMALIZED: [[f64; 2]; 8] = [
        [0.947490210636697, 0.008236140922437244],
        [-0.5340442479795039, -0.47250222872600867],
        [-0.3833596849658449, -0.7448108623511116],
        [-0.4197656065885363, 0.08806936995395956],
        [0.3988180174983224, 0.2440415265451026],
        [-0.6651287106500748, -0.42477180932418857],
        [0.40510798660560454, 0.5752210818572436],
        [-0.9789625367004754, -0.01644399626619413],
    ];

    const EXACT_TRUTH: ([[f64; 3]; 3], [f64; 3]) = (
        [
            [0.8229533649130834, -0.4326323769398094, -0.3682078022009371],
            [0.04454032916773734, 0.695268129621031, -0.7173690730794734],
            [0.5663602371775964, 0.5739611958631733, 0.591442835265973],
        ],
        [
            0.40662245064360014,
            -0.47579082244717197,
            0.08966052732979823,
        ],
    );

    const EXACT_EPNP: ([[f64; 3]; 3], [f64; 3]) = (
        [
            [
                0.8229533649130826,
                -0.4326323769398104,
                -0.36820780220093724,
            ],
            [0.04454032916773612, 0.695268129621029, -0.7173690730794754],
            [0.5663602371775974, 0.5739611958631748, 0.5914428352659703],
        ],
        [0.4066224506436371, -0.4757908224471538, 0.08966052732979968],
    );

    const EXACT_SQPNP: ([[f64; 3]; 3], [f64; 3]) = (
        [
            [0.8229533649130836, -0.4326323769398088, -0.3682078022009368],
            [
                0.044540329167736675,
                0.6952681296210305,
                -0.7173690730794738,
            ],
            [0.566360237177596, 0.5739611958631742, 0.5914428352659724],
        ],
        [0.4066224506435985, -0.4757908224471745, 0.08966052732980567],
    );

    const P3P_EXACT_OBJECT: [[f64; 3]; 4] = [
        [0.933517131411097, 2.7618730189976652, 7.689944820123862],
        [0.18992955401660053, 1.7813239133139593, 7.2723671898677456],
        [-0.439216208933831, 2.4982554071254346, 8.219021093896881],
        [2.12546125084356, 2.0845382783625146, 3.3978776623624243],
    ];

    const P3P_EXACT_PIXELS: [[f64; 2]; 4] = [
        [320.24658644358726, 613.5881991172415],
        [196.34232744587706, 565.5218893000448],
        [157.6098101727025, 657.9219483608442],
        [745.962339193544, 518.795252387439],
    ];

    const P3P_EXACT_POSE: ([[f64; 3]; 3], [f64; 3]) = (
        [
            [0.7101302114997998, 0.36576222410888076, -0.6016087417335079],
            [-0.444377821464958, 0.8956167609764398, 0.019974214581021693],
            [0.5461166857964583, 0.2531572888008474, 0.798541140218647],
        ],
        [
            0.2924801265678676,
            -0.4318184724652825,
            -0.09772530324936124,
        ],
    );

    const P3P_NOISY_OBJECT: [[f64; 3]; 4] = [
        [1.150851303102519, 0.6193565805146173, 5.333665116897643],
        [2.416367172719998, -1.2882000996776617, 3.042114411434094],
        [-0.427802807525312, 1.5389476669842725, 4.666858174911927],
        [1.6521902603420116, -1.4314403086675163, 1.915296488071233],
    ];

    const P3P_NOISY_PIXELS: [[f64; 2]; 4] = [
        [511.1301424007822, 577.5924274264394],
        [971.002739902765, 335.4348947982362],
        [225.58202092382982, 696.6670384717758],
        [1020.5889685029838, 215.72475221813224],
    ];

    const P3P_NOISY_POSE: ([[f64; 3]; 3], [f64; 3]) = (
        [
            [0.9160487559960233, -0.2542084917897612, -0.3102139895944621],
            [
                0.25599745674121416,
                0.9660192676390205,
                -0.03566618415531178,
            ],
            [0.3087393379214387, -0.04674202875512934, 0.949997475769113],
        ],
        [
            -0.04844781632526651,
            0.42448615007916024,
            0.3435139776533225,
        ],
    );

    const RANSAC_OBJECT: [[f64; 3]; 40] = [
        [0.8895671003563259, 0.48216071990128956, 3.2824006428048],
        [2.11274835143615, 1.0179983156888148, 1.55605699531688],
        [2.210893199755358, -2.229165382321142, 6.006390554520371],
        [2.2042131018781426, 1.507216186821749, 5.8337575282590945],
        [1.7842542893909195, 0.726985156581223, 4.1138875022393435],
        [4.019884149353342, 3.667386731592265, 5.8255783647991315],
        [0.7762042799684377, -1.423525335500829, 7.816623425115141],
        [0.395991126647042, -1.506255661023695, 6.0013787206011555],
        [2.7340113120016265, -0.5214865467321287, 3.2355537498655496],
        [5.4736103371551295, 5.328843792546649, 5.792692400217874],
        [0.14995879937261664, -0.2636971966644981, 3.9418286086156704],
        [0.6795182948467415, 0.7272043952752069, 2.072887309845646],
        [0.5808133629589565, -1.6564237713224303, 3.508977728481035],
        [1.4023820116130825, 1.4686187320952613, 2.09544479144083],
        [4.020690420351914, 0.2554689117598241, 3.0126337636876164],
        [2.7259868531773708, -0.7095588148571521, 3.899184553071311],
        [1.63644263534643, 0.34209402228804897, 7.232487488893052],
        [1.939223259572886, -0.57130543523969, 4.217300325209162],
        [0.19430899845257216, 1.1474495355973402, 5.60768471064299],
        [-1.0352213765655187, 0.7063935727499472, 6.638164241574195],
        [1.279047395299442, 0.09852305182976731, 2.9927195489796308],
        [1.4001397485989227, -0.6309616588780869, 5.82378216072556],
        [1.4844859524744436, -1.4206089549730911, 4.813761669184596],
        [3.0541057187797245, 3.04047831139856, 3.807839903858007],
        [4.9815584552767245, 0.19654849379557907, 4.962589230776408],
        [1.3224168781785137, 1.417107267267372, 3.4540183639145723],
        [1.7683989034895706, -0.47916292948619227, 3.172742827806078],
        [0.6393809012221386, 1.2468294077864215, 7.165981081812692],
        [3.6990414750254486, 3.293584025905157, 3.494606209977128],
        [4.194068516166048, 1.3767521926818334, 4.691470439712787],
        [1.8394664800194964, 1.5913092489429808, 4.406170671068267],
        [1.1884812934002154, 1.3518480727961593, 5.782947008585701],
        [1.1403864205299203, 1.7092746034175648, 2.5461750664667693],
        [6.094276915580046, 2.0121934306243614, 5.021175213154717],
        [2.4257285504753363, 1.3128184074265423, 3.1354816341477294],
        [
            -0.47454795757867135,
            0.12759624615843768,
            3.6529317310772558,
        ],
        [3.091635093449697, 3.3164673705625405, 4.096122389072088],
        [-0.07149350923605279, 0.25675163648141097, 3.829407542672457],
        [4.600652548605176, 1.803365385728448, 3.635151804222357],
        [7.134354977482723, 1.6080108468870116, 4.543677871596074],
    ];

    const RANSAC_PIXELS: [[f64; 2]; 40] = [
        [792.0381556214896, 301.1707730849292],
        [599.4585421389642, 365.98991128121025],
        [916.0090457314552, 674.0464092201794],
        [1062.8772884818711, 789.658898274709],
        [54.374826767531204, 688.281892634728],
        [148.79460576935662, 265.1489500617349],
        [1019.8546257355381, 434.6056178999854],
        [1083.4308843915599, 474.3852628444413],
        [588.0178180976561, 695.5441884738259],
        [164.42496658034474, 148.08632230497105],
        [365.9303847621062, 3.189619359689407],
        [71.07317051213295, 639.1234592128606],
        [1116.7578260294772, 669.2725017615132],
        [400.85403661656784, 168.66221880364554],
        [317.55968678228965, 677.0765919957022],
        [658.3486243336471, 667.1936789934813],
        [823.0061907050838, 328.1731352014865],
        [1180.3364740099298, 451.6790235587638],
        [890.4141952368167, 127.03630849387987],
        [1070.490824333292, 97.98337090952582],
        [750.0661496204792, 447.8081403237568],
        [894.3283028915548, 450.04488805279436],
        [936.2516196764626, 606.7549157823307],
        [263.07824545676965, 153.20065731992048],
        [273.29674484294304, 299.14814169229555],
        [599.481298060423, 180.23584878612516],
        [607.7468504111686, 185.78527015118502],
        [856.7586445383247, 169.71489707948317],
        [153.99569116154333, 190.66276072517311],
        [372.1941135579707, 448.4583674312897],
        [582.124339967536, 218.6278849383064],
        [756.1255007285866, 191.66700597574453],
        [626.3051669056816, 720.8017803905925],
        [437.67015136926943, 796.586414641192],
        [407.8936360346489, 345.46211203255183],
        [1115.9011511155686, 186.6155265594082],
        [976.944384679732, 193.75702121254386],
        [1019.3213591267338, 214.43097330997867],
        [204.1019637309927, 460.84779193529073],
        [157.11194050397165, 593.6443589582567],
    ];

    const RANSAC_POSE: ([[f64; 3]; 3], [f64; 3]) = (
        [
            [
                -0.7524669816389057,
                -0.5527621453319816,
                0.35811653442869673,
            ],
            [0.5237492280110915, -0.8318694362779845, -0.1835210809262357],
            [0.39934970602345565, 0.04946970461336343, 0.915463030725133],
        ],
        [
            0.37615402076602256,
            0.13659708387113115,
            0.19002164552199474,
        ],
    );

    const RANSAC_INLIERS: [usize; 28] = [
        0, 2, 6, 7, 8, 9, 12, 13, 14, 15, 16, 18, 19, 20, 21, 22, 23, 25, 27, 28, 29, 30, 31, 34,
        35, 37, 38, 39,
    ];
}
