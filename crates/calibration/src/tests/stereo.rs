//! Two-view geometry, stereo calibration and rectification against
//! synthetic ground truth (with noise and outliers), and against
//! `cv2.stereoCalibrate` / `cv2.stereoRectify` (OpenCV 4.13) numbers for the
//! same cameras.

use super::pnp_synthetic::Rng;
use super::*;

const SIZE: (u32, u32) = (640, 480);

fn left_camera() -> CameraCalibration {
    CameraCalibration {
        intrinsics: CameraIntrinsics::new(700.0, 702.0, 318.0, 243.0),
        distortion: DistortionCoefficients {
            k1: -0.12,
            k2: 0.03,
            p1: 0.0007,
            p2: -0.0004,
            ..DistortionCoefficients::default()
        },
        undistort_iters: 5,
        lens_model: LensModel::Pinhole,
    }
}

fn right_camera() -> CameraCalibration {
    CameraCalibration {
        intrinsics: CameraIntrinsics::new(690.0, 693.0, 325.0, 236.0),
        distortion: DistortionCoefficients {
            k1: -0.1,
            k2: 0.02,
            p1: -0.0005,
            p2: 0.0003,
            ..DistortionCoefficients::default()
        },
        undistort_iters: 5,
        lens_model: LensModel::Pinhole,
    }
}

fn without_distortion(mut camera: CameraCalibration) -> CameraCalibration {
    camera.distortion = DistortionCoefficients::default();
    camera
}

fn truth_pose() -> Se3Transform {
    Se3Transform {
        rotation: rodrigues_to_matrix(RodriguesVector {
            x: 0.02,
            y: -0.03,
            z: 0.01,
        }),
        translation: Translation3 {
            x: -0.12,
            y: 0.004,
            z: 0.006,
        },
    }
}

fn model(left: CameraCalibration, right: CameraCalibration) -> StereoCameraModel {
    StereoCameraModel::new(left, right, truth_pose())
}

/// Undistorted cameras 35 cm apart and turned toward each other. With the
/// 12 cm pair of [`truth_pose`] the scene's 2 to 6 m depths are nearly at
/// infinity, and the fundamental matrix fixes the epipolar lines' direction
/// only weakly away from the matches.
fn wide_model() -> StereoCameraModel {
    StereoCameraModel::new(
        without_distortion(left_camera()),
        without_distortion(right_camera()),
        Se3Transform {
            rotation: rodrigues_to_matrix(RodriguesVector {
                x: 0.03,
                y: -0.09,
                z: 0.02,
            }),
            translation: Translation3 {
                x: -0.35,
                y: 0.03,
                z: 0.05,
            },
        },
    )
}

fn in_frame(p: PixelCoordinate) -> bool {
    p.u >= 0.0 && p.v >= 0.0 && p.u <= f64::from(SIZE.0 - 1) && p.v <= f64::from(SIZE.1 - 1)
}

/// Points in the left camera's frame visible in both images, with their
/// pixels in each camera.
fn scene(
    rng: &mut Rng,
    count: usize,
    model: &StereoCameraModel,
) -> (Vec<Point3>, Vec<PixelCoordinate>, Vec<PixelCoordinate>) {
    let (mut points, mut left, mut right) = (Vec::new(), Vec::new(), Vec::new());
    while points.len() < count {
        let x = Point3 {
            x: rng.range(-1.2, 1.2),
            y: rng.range(-0.9, 0.9),
            z: rng.range(2.0, 6.0),
        };
        let xr = transform_point(&model.right_from_left, x);
        let (Some(l), Some(r)) = (
            project_camera_point_checked(x, &model.left),
            project_camera_point_checked(xr, &model.right),
        ) else {
            continue;
        };
        if in_frame(l) && in_frame(r) {
            points.push(x);
            left.push(l);
            right.push(r);
        }
    }
    (points, left, right)
}

fn add_noise(points: &mut [PixelCoordinate], rng: &mut Rng, sigma: f64) {
    for p in points {
        p.u += sigma * rng.normal();
        p.v += sigma * rng.normal();
    }
}

/// Replaces every `1 / every`-th match's right pixel with a random one;
/// returns the replaced indices.
fn add_outliers(right: &mut [PixelCoordinate], rng: &mut Rng, fraction: f64) -> Vec<usize> {
    let mut replaced = Vec::new();
    for (i, p) in right.iter_mut().enumerate() {
        if rng.uniform() < fraction {
            *p = PixelCoordinate {
                u: rng.range(0.0, f64::from(SIZE.0 - 1)),
                v: rng.range(0.0, f64::from(SIZE.1 - 1)),
            };
            replaced.push(i);
        }
    }
    replaced
}

/// The largest entry difference of two matrices equal up to scale and sign,
/// after scaling both to unit Frobenius norm.
fn up_to_scale_difference(a: &[[f64; 3]; 3], b: &[[f64; 3]; 3]) -> f64 {
    let norm = |m: &[[f64; 3]; 3]| m.iter().flatten().map(|v| v * v).sum::<f64>().sqrt();
    let (na, nb) = (norm(a), norm(b));
    let diff = |sign: f64| {
        (0..9).fold(0.0f64, |acc, k| {
            acc.max((a[k / 3][k % 3] / na - sign * b[k / 3][k % 3] / nb).abs())
        })
    };
    diff(1.0).min(diff(-1.0))
}

fn unit_angle(a: Translation3, b: Translation3) -> f64 {
    let na = (a.x * a.x + a.y * a.y + a.z * a.z).sqrt();
    let nb = (b.x * b.x + b.y * b.y + b.z * b.z).sqrt();
    ((a.x * b.x + a.y * b.y + a.z * b.z) / (na * nb))
        .clamp(-1.0, 1.0)
        .acos()
}

fn rays(points: &[PixelCoordinate], camera: &CameraCalibration) -> Vec<Point2> {
    points
        .iter()
        .map(|&p| unproject_pixel(p, camera).expect("ray"))
        .collect()
}

#[test]
fn essential_and_fundamental_of_a_pose_match_opencv_stereo_calibrate() {
    // cv2.stereoCalibrate(CALIB_FIX_INTRINSIC) on noise-free views of these
    // cameras and this pose: E = [T]x R, F = K2^-T E K1^-1 with F[2][2] = 1.
    let opencv_e: [[f64; 3]; 3] = [
        [
            6.218542957270324e-05,
            -0.005919124587381545,
            0.004118263456213573,
        ],
        [
            0.009608165194160714,
            0.002319654766124386,
            0.11974264988608928,
        ],
        [
            -0.005161715995092357,
            -0.11992881212643289,
            0.0025370082528031832,
        ],
    ];
    let opencv_f: [[f64; 3]; 3] = [
        [
            2.8700536663084355e-08,
            -2.724079562474533e-06,
            0.0019833204764192905,
        ],
        [
            4.415274369711969e-06,
            1.0629222949370071e-06,
            0.03685568907611203,
        ],
        [-0.0026951157672617156, -0.037448854988571506, 1.0],
    ];
    let model = model(left_camera(), right_camera());
    let e = essential_from_pose(&model.right_from_left);
    let f = fundamental_from_stereo(&model);
    for i in 0..3 {
        for j in 0..3 {
            assert!((e.m[i][j] - opencv_e[i][j]).abs() < 1e-7, "E {i}{j}");
            assert!(
                (f.m[i][j] - opencv_f[i][j]).abs() < 1e-7 + 1e-5 * opencv_f[i][j].abs(),
                "F {i}{j}: {} vs {}",
                f.m[i][j],
                opencv_f[i][j]
            );
        }
    }
    assert_eq!(f.m[2][2], 1.0);
}

#[test]
fn eight_point_fundamental_matches_opencv() {
    // cv2.findFundamentalMat(left, right, cv2.FM_8POINT) on twelve noisy
    // matches of the 12 cm pair. OpenCV solves on f32 copies of the points,
    // so the entries agree to about 1e-5 relative.
    let pixels = |p: &[(f64, f64)]| -> Vec<PixelCoordinate> {
        p.iter().map(|&(u, v)| PixelCoordinate { u, v }).collect()
    };
    let left = pixels(&[
        (176.647, 243.314),
        (179.296, 164.719),
        (193.6, 162.372),
        (369.164, 201.439),
        (424.875, 131.322),
        (436.63, 296.222),
        (408.093, 253.099),
        (192.521, 260.667),
        (234.505, 282.552),
        (520.344, 426.889),
        (294.591, 122.571),
        (573.869, 209.007),
    ]);
    let right = pixels(&[
        (144.957, 221.414),
        (152.56, 143.612),
        (167.192, 140.498),
        (334.47, 182.872),
        (378.752, 114.472),
        (401.099, 276.339),
        (378.461, 234.028),
        (158.799, 239.469),
        (192.322, 261.483),
        (466.491, 404.541),
        (246.031, 104.143),
        (522.759, 192.65),
    ]);
    let opencv: [[f64; 3]; 3] = [
        [
            -1.3462713845042564e-08,
            -5.82720949260615e-06,
            0.0026827032939760556,
        ],
        [
            7.416034496886374e-06,
            1.0930800649446063e-06,
            0.03545648276732474,
        ],
        [-0.0033155929527273744, -0.03622384371451402, 1.0],
    ];
    let f = estimate_fundamental_matrix(&left, &right).expect("fundamental");
    for i in 0..3 {
        for j in 0..3 {
            assert!(
                (f.m[i][j] - opencv[i][j]).abs() < 1e-11 + 1e-4 * opencv[i][j].abs(),
                "F {i}{j}: {} vs {}",
                f.m[i][j],
                opencv[i][j]
            );
        }
    }
}

#[test]
fn eight_point_fundamental_recovers_the_true_matrix() {
    let model = model(
        without_distortion(left_camera()),
        without_distortion(right_camera()),
    );
    let truth = fundamental_from_stereo(&model);
    let mut rng = Rng(0x0f0f_1234);
    let (_, left, right) = scene(&mut rng, 60, &model);

    let f = estimate_fundamental_matrix(&left, &right).expect("fundamental");
    assert!(up_to_scale_difference(&f.m, &truth.m) < 1e-7);
    assert_eq!(f.m[2][2], 1.0);
    for (&l, &r) in left.iter().zip(&right) {
        assert!(epipolar_distance(f, l, r) < 1e-6);
    }

    // Half a pixel of noise: the true matches stay within a fraction of a
    // pixel of the estimated lines (FM_8POINT averages 0.20 px over 40 such
    // scenes, as does this solver).
    let (mut noisy_left, mut noisy_right) = (left.clone(), right.clone());
    add_noise(&mut noisy_left, &mut rng, 0.5);
    add_noise(&mut noisy_right, &mut rng, 0.5);
    let f = estimate_fundamental_matrix(&noisy_left, &noisy_right).expect("noisy");
    let mean = left
        .iter()
        .zip(&right)
        .map(|(&l, &r)| epipolar_distance(f, l, r))
        .sum::<f64>()
        / left.len() as f64;
    assert!(mean < 0.35, "mean epipolar distance {mean}");
}

#[test]
fn fundamental_ransac_rejects_outliers_deterministically() {
    // The wide pair: with the 12 cm pair an outlier can slide far along a
    // line whose direction the matches barely fix.
    let model = wide_model();
    let mut rng = Rng(0xabcd_0042);
    let (_, clean_left, clean_right) = scene(&mut rng, 200, &model);
    let (mut left, mut right) = (clean_left.clone(), clean_right.clone());
    add_noise(&mut left, &mut rng, 0.3);
    add_noise(&mut right, &mut rng, 0.3);
    let outliers = add_outliers(&mut right, &mut rng, 0.3);
    assert!(outliers.len() > 40);

    let config = EpipolarRansacConfig {
        threshold: 1.5,
        seed: 7,
        ..EpipolarRansacConfig::default()
    };
    let result = estimate_fundamental_ransac(&left, &right, config).expect("ransac");
    // A replaced match can land near its true epipolar line by chance; only
    // those may be kept.
    let truth = fundamental_from_stereo(&model);
    let accepted_outliers = result
        .inliers
        .iter()
        .filter(|i| outliers.contains(i))
        .count();
    for &i in result.inliers.iter().filter(|i| outliers.contains(i)) {
        let d = epipolar_distance(truth, clean_left[i], right[i]);
        assert!(d < 2.5, "outlier {i} kept at {d} px from its true line");
    }
    let true_inliers = left.len() - outliers.len();
    assert!(accepted_outliers <= 4, "{accepted_outliers} outliers kept");
    assert!(
        result.inliers.len() - accepted_outliers >= true_inliers * 95 / 100,
        "{} of {true_inliers} inliers",
        result.inliers.len() - accepted_outliers
    );
    let mean = clean_left
        .iter()
        .zip(&clean_right)
        .map(|(&l, &r)| epipolar_distance(result.fundamental, l, r))
        .sum::<f64>()
        / clean_left.len() as f64;
    assert!(mean < 0.3, "mean epipolar distance {mean}");

    // The same seed gives the same answer; another seed also succeeds.
    assert_eq!(
        estimate_fundamental_ransac(&left, &right, config).expect("again"),
        result
    );
    let other =
        estimate_fundamental_ransac(&left, &right, EpipolarRansacConfig { seed: 99, ..config })
            .expect("other seed");
    assert!(other.inliers.len() >= true_inliers * 95 / 100);
}

#[test]
fn epipolar_solvers_reject_bad_input() {
    let p = PixelCoordinate { u: 1.0, v: 2.0 };
    assert_eq!(
        estimate_fundamental_matrix(&[p; 8], &[p; 7]),
        Err(CalibrationSolveError::MismatchedPointCounts {
            object_points: 8,
            image_points: 7,
        })
    );
    assert_eq!(
        estimate_fundamental_matrix(&[p; 7], &[p; 7]),
        Err(CalibrationSolveError::InsufficientPoints {
            required: 8,
            provided: 7,
        })
    );
    let camera = left_camera();
    assert!(
        estimate_essential_ransac(
            &[p; 9],
            &[p; 9],
            &camera,
            &camera,
            EpipolarRansacConfig {
                threshold: 0.0,
                ..EpipolarRansacConfig::default()
            }
        )
        .is_err()
    );
}

#[test]
fn decompose_essential_lists_the_true_pose() {
    let pose = truth_pose();
    let decomposition = decompose_essential(essential_from_pose(&pose));
    let t = pose.translation;
    let baseline = (t.x * t.x + t.y * t.y + t.z * t.z).sqrt();
    let rotation_error = rotation_angle_between(&decomposition.r1, &pose.rotation)
        .min(rotation_angle_between(&decomposition.r2, &pose.rotation));
    assert!(rotation_error < 1e-9, "{rotation_error}");
    let u = decomposition.translation;
    let along = (u.x * t.x + u.y * t.y + u.z * t.z) / baseline;
    assert!((along.abs() - 1.0).abs() < 1e-12);
    for r in [decomposition.r1, decomposition.r2] {
        let m = r.m;
        let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
            - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
            + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
        assert!((det - 1.0).abs() < 1e-12);
    }
}

#[test]
fn essential_from_rays_recovers_the_pose_through_cheirality() {
    let model = model(left_camera(), right_camera());
    let mut rng = Rng(0x7777_0001);
    let (points, left, right) = scene(&mut rng, 40, &model);
    let (left_rays, right_rays) = (rays(&left, &model.left), rays(&right, &model.right));
    let e = estimate_essential_matrix(&left_rays, &right_rays).expect("essential");
    let truth = essential_from_pose(&model.right_from_left);
    assert!(up_to_scale_difference(&e.m, &truth.m) < 1e-7);

    let pose = recover_pose(e, &left_rays, &right_rays, RECOVER_POSE_DISTANCE).expect("pose");
    assert!(rotation_angle_between(&pose.rotation, &model.right_from_left.rotation) < 1e-7);
    assert!(unit_angle(pose.translation, model.right_from_left.translation) < 1e-6);
    assert_eq!(pose.inliers, (0..points.len()).collect::<Vec<_>>());

    // A point behind the cameras fails cheirality under the true pose.
    let mut behind_left = left_rays.clone();
    let mut behind_right = right_rays.clone();
    behind_left[0] = Point2 { x: -0.1, y: 0.05 };
    behind_right[0] = Point2 { x: 0.2, y: 0.05 };
    let pose = recover_pose(e, &behind_left, &behind_right, RECOVER_POSE_DISTANCE).expect("pose");
    assert!(!pose.inliers.contains(&0));
    assert_eq!(pose.inliers.len(), points.len() - 1);
}

#[test]
fn relative_pose_from_noisy_matches_with_outliers() {
    let model = model(left_camera(), right_camera());
    let mut rng = Rng(0x1357_9bdf);
    let (_, mut left, mut right) = scene(&mut rng, 250, &model);
    add_noise(&mut left, &mut rng, 0.3);
    add_noise(&mut right, &mut rng, 0.3);
    let outliers = add_outliers(&mut right, &mut rng, 0.3);

    let estimate = estimate_relative_pose(
        &left,
        &right,
        &model.left,
        &model.right,
        EpipolarRansacConfig {
            threshold: 1.0,
            seed: 3,
            ..EpipolarRansacConfig::default()
        },
    )
    .expect("relative pose");
    let rotation_error =
        rotation_angle_between(&estimate.pose.rotation, &model.right_from_left.rotation);
    let translation_error =
        unit_angle(estimate.pose.translation, model.right_from_left.translation);
    // cv2.findEssentialMat (5-point) + recoverPose on this scene layout:
    // median 0.33 degrees, worst 1.2 over 20 draws.
    assert!(rotation_error.to_degrees() < 0.3, "{rotation_error}");
    assert!(translation_error.to_degrees() < 3.0, "{translation_error}");
    let kept_outliers = estimate
        .pose
        .inliers
        .iter()
        .filter(|i| outliers.contains(i))
        .count();
    assert!(kept_outliers <= 2, "{kept_outliers}");
    let true_inliers = left.len() - outliers.len();
    assert!(estimate.ransac_inliers.len() >= true_inliers * 95 / 100);
    // recoverPose drops points beyond 50 baselines (6 m here): the far end
    // of the scene.
    assert!(estimate.pose.inliers.len() >= true_inliers * 3 / 4);
    assert!(
        estimate
            .pose
            .inliers
            .iter()
            .all(|i| estimate.ransac_inliers.contains(i))
    );
}

/// An 8 x 6 board of `square`-sized squares, z = 0.
fn board(square: f64) -> Vec<Point2> {
    (0..6)
        .flat_map(|r| {
            (0..8).map(move |c| Point2 {
                x: c as f64 * square,
                y: r as f64 * square,
            })
        })
        .collect()
}

/// Paired views of the board (30 mm squares at `scale = 1`, the OpenCV
/// reference script's board and poses); `scale` grows the board and its
/// offsets together.
fn board_views(model: &StereoCameraModel, count: usize, scale: f64) -> Vec<StereoObservationPair> {
    let grid = board(0.03 * scale);
    (0..count)
        .map(|i| {
            let f = i as f64;
            let rotation = rodrigues_to_matrix(RodriguesVector {
                x: 0.2 * f.sin(),
                y: 0.25 * (1.3 * f).cos(),
                z: 0.1 * f - 0.2,
            });
            let target = Se3Transform {
                rotation,
                translation: Translation3 {
                    x: (-0.1 + 0.02 * f) * scale,
                    y: (-0.08 + 0.01 * f) * scale,
                    z: 0.6 + 0.05 * f,
                },
            };
            let mut left = Vec::new();
            let mut right = Vec::new();
            for &o in &grid {
                let xl = transform_point(
                    &target,
                    Point3 {
                        x: o.x,
                        y: o.y,
                        z: 0.0,
                    },
                );
                let xr = transform_point(&model.right_from_left, xl);
                let pl = project_camera_point_checked(xl, &model.left).expect("left");
                let pr = project_camera_point_checked(xr, &model.right).expect("right");
                left.push(CalibrationPointPair {
                    object: o,
                    image: Point2 { x: pl.u, y: pl.v },
                });
                right.push(CalibrationPointPair {
                    object: o,
                    image: Point2 { x: pr.u, y: pr.v },
                });
            }
            StereoObservationPair::new(CalibrationView::new(left), CalibrationView::new(right))
        })
        .collect()
}

fn noisy(views: &[StereoObservationPair], rng: &mut Rng, sigma: f64) -> Vec<StereoObservationPair> {
    let mut views = views.to_vec();
    for view in &mut views {
        for pair in view
            .left
            .points
            .iter_mut()
            .chain(view.right.points.iter_mut())
        {
            pair.image.x += sigma * rng.normal();
            pair.image.y += sigma * rng.normal();
        }
    }
    views
}

fn translation_error(a: Translation3, b: Translation3) -> f64 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2) + (a.z - b.z).powi(2)).sqrt()
}

/// `stereo_calibrate`, checked against the same solve on the dense normal
/// equations (see `camera_bundle::calibrate_matching_dense`).
fn stereo_matching_dense(
    problem: &StereoCalibrationProblem,
    config: StereoCalibrationConfig,
) -> Result<StereoCalibrationFit, CalibrationSolveError> {
    let fit = stereo_calibrate(problem, config);
    crate::camera::bundle::DENSE_REFERENCE.with(|dense| dense.set(true));
    let dense = stereo_calibrate(problem, config);
    crate::camera::bundle::DENSE_REFERENCE.with(|dense| dense.set(false));
    let (Ok(a), Ok(b)) = (&fit, &dense) else {
        assert_eq!(fit, dense);
        return fit;
    };
    assert_eq!(a.iterations, b.iterations);
    assert_eq!(a.converged, b.converged);
    let close = |x: f64, y: f64, what: &str| {
        assert!(
            (x - y).abs() <= 1e-7 * (1.0 + x.abs().max(y.abs())),
            "{what}: {x} vs dense {y}"
        );
    };
    let (p, q) = (a.model.right_from_left, b.model.right_from_left);
    for r in 0..3 {
        for c in 0..3 {
            close(p.rotation.m[r][c], q.rotation.m[r][c], "rotation");
        }
    }
    close(p.translation.x, q.translation.x, "translation");
    close(p.translation.y, q.translation.y, "translation");
    close(p.translation.z, q.translation.z, "translation");
    for (x, y) in [(a.model.left, b.model.left), (a.model.right, b.model.right)] {
        let (k, l) = (x.intrinsics, y.intrinsics);
        for (p, q) in [(k.fx, l.fx), (k.fy, l.fy), (k.cx, l.cx), (k.cy, l.cy)] {
            close(p, q, "intrinsics");
        }
        let (d, e) = (x.distortion, y.distortion);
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
    close(a.rms, b.rms, "rms");
    fit
}

#[test]
fn stereo_calibration_with_fixed_intrinsics_recovers_the_extrinsics() {
    let truth = model(left_camera(), right_camera());
    let views = board_views(&truth, 6, 1.0);
    let problem = StereoCalibrationProblem::new(truth.left, truth.right, views.clone());
    let fit = stereo_matching_dense(&problem, StereoCalibrationConfig::default()).expect("fit");
    assert!(fit.rms < 1e-6, "rms {}", fit.rms);
    assert!(
        rotation_angle_between(
            &fit.model.right_from_left.rotation,
            &truth.right_from_left.rotation
        ) < 1e-8
    );
    assert!(
        translation_error(
            fit.model.right_from_left.translation,
            truth.right_from_left.translation
        ) < 1e-8
    );
    assert_eq!(fit.model.left, truth.left);
    assert_eq!(fit.view_rms.len(), 6);
    assert_eq!(fit.left_poses.len(), 6);
    assert!(fit.converged);
    assert_eq!(
        fit.essential,
        essential_from_pose(&fit.model.right_from_left)
    );

    // F relates undistorted pixels: the board's undistorted corners obey it.
    for view in &views {
        for (l, r) in view.left.points.iter().zip(&view.right.points) {
            let ul = undistort_points(
                &[PixelCoordinate {
                    u: l.image.x,
                    v: l.image.y,
                }],
                &truth.left,
                truth.left.intrinsics,
            )[0]
            .expect("left");
            let ur = undistort_points(
                &[PixelCoordinate {
                    u: r.image.x,
                    v: r.image.y,
                }],
                &truth.right,
                truth.right.intrinsics,
            )[0]
            .expect("right");
            assert!(epipolar_distance(fit.fundamental, ul, ur) < 1e-6);
        }
    }

    // A fifth of a pixel of noise per coordinate: the RMS is the Euclidean
    // per-point error, about sqrt(2) * 0.2 (OpenCV returns 0.273 here).
    let mut rng = Rng(0x2468_ace0);
    let problem =
        StereoCalibrationProblem::new(truth.left, truth.right, noisy(&views, &mut rng, 0.2));
    let fit =
        stereo_matching_dense(&problem, StereoCalibrationConfig::default()).expect("noisy fit");
    assert!(fit.rms > 0.25 && fit.rms < 0.3, "rms {}", fit.rms);
    let rotation_error = rotation_angle_between(
        &fit.model.right_from_left.rotation,
        &truth.right_from_left.rotation,
    );
    assert!(rotation_error.to_degrees() < 0.05, "{rotation_error}");
    assert!(
        translation_error(
            fit.model.right_from_left.translation,
            truth.right_from_left.translation
        ) < 1e-3
    );
}

#[test]
fn stereo_calibration_refines_intrinsics_from_a_guess() {
    let truth = model(left_camera(), right_camera());
    // A board twice the size: intrinsics need views that cover the frame.
    let views = board_views(&truth, 10, 2.0);
    let mut rng = Rng(0x0dd0_beef);
    let views = noisy(&views, &mut rng, 0.1);
    let mut left_guess = truth.left;
    left_guess.intrinsics.fx *= 1.02;
    left_guess.intrinsics.fy *= 1.02;
    left_guess.intrinsics.cx += 5.0;
    left_guess.distortion.k1 = 0.0;
    let mut right_guess = truth.right;
    right_guess.intrinsics.cy -= 4.0;
    right_guess.distortion.k1 = -0.05;
    let problem = StereoCalibrationProblem::new(left_guess, right_guess, views);
    let fit = stereo_matching_dense(
        &problem,
        StereoCalibrationConfig {
            fix_intrinsics: false,
            ..StereoCalibrationConfig::default()
        },
    )
    .expect("fit");
    assert!(fit.rms < 0.15, "rms {}", fit.rms);
    let (l, r) = (fit.model.left.intrinsics, fit.model.right.intrinsics);
    assert!((l.fx / 700.0 - 1.0).abs() < 0.005, "fx {}", l.fx);
    assert!((l.cx - 318.0).abs() < 2.0, "cx {}", l.cx);
    assert!((r.cy - 236.0).abs() < 2.0, "cy {}", r.cy);
    assert!((fit.model.left.distortion.k1 + 0.12).abs() < 0.02);
    let rotation_error = rotation_angle_between(
        &fit.model.right_from_left.rotation,
        &truth.right_from_left.rotation,
    );
    assert!(rotation_error.to_degrees() < 0.1, "{rotation_error}");
    assert!(
        translation_error(
            fit.model.right_from_left.translation,
            truth.right_from_left.translation
        ) < 2e-3
    );
}

#[test]
fn stereo_calibration_pairs_a_pinhole_with_a_fisheye_camera() {
    let right = super::pnp_synthetic::fisheye_camera();
    let right = CameraCalibration {
        intrinsics: CameraIntrinsics::new(330.0, 331.0, 320.0, 240.0),
        ..right
    };
    let truth = model(left_camera(), right);
    let problem =
        StereoCalibrationProblem::new(truth.left, truth.right, board_views(&truth, 5, 1.0));
    let fit = stereo_matching_dense(&problem, StereoCalibrationConfig::default()).expect("fit");
    assert!(fit.rms < 1e-6, "rms {}", fit.rms);
    assert!(
        translation_error(
            fit.model.right_from_left.translation,
            truth.right_from_left.translation
        ) < 1e-8
    );
}

#[test]
fn stereo_calibration_rejects_views_without_a_homography() {
    let truth = model(left_camera(), right_camera());
    let mut views = board_views(&truth, 2, 1.0);
    views[1].left.points.truncate(3);
    views[1].right.points.truncate(3);
    let problem = StereoCalibrationProblem::new(truth.left, truth.right, views);
    assert_eq!(
        stereo_matching_dense(&problem, StereoCalibrationConfig::default()),
        Err(CalibrationSolveError::InsufficientPoints {
            required: 4,
            provided: 3,
        })
    );
}

/// Asserts an OpenCV `stereoRectify` result: the rotations exactly, the
/// projections and `Q` within `px` (pixels for the focal lengths and
/// principal points) (OpenCV rounds its corner points to
/// `f32` and undistorts them in five fixed-point steps), the ROIs within one
/// pixel.
fn assert_rectification(
    got: &StereoRectification,
    r1: [[f64; 3]; 3],
    r2: [[f64; 3]; 3],
    p1: [[f64; 4]; 3],
    p2: [[f64; 4]; 3],
    q: [[f64; 4]; 4],
    rois: [[u32; 4]; 2],
    px: f64,
) {
    for i in 0..3 {
        for j in 0..3 {
            assert!((got.r1.m[i][j] - r1[i][j]).abs() < 1e-12, "r1");
            assert!((got.r2.m[i][j] - r2[i][j]).abs() < 1e-12, "r2");
        }
    }
    let close = |a: f64, b: f64, what: &str| {
        assert!((a - b).abs() <= px, "{what}: {a} vs {b}");
    };
    for i in 0..3 {
        for j in 0..4 {
            close(got.p1.m[i][j], p1[i][j], "p1");
            close(got.p2.m[i][j], p2[i][j], "p2");
        }
    }
    for i in 0..4 {
        for j in 0..4 {
            close(got.q[i][j], q[i][j], "q");
        }
    }
    for (roi, want) in [got.left_valid, got.right_valid].iter().zip(rois) {
        let have = [roi.x, roi.y, roi.width, roi.height];
        for k in 0..4 {
            assert!(have[k].abs_diff(want[k]) <= 1, "roi {have:?} vs {want:?}");
        }
    }
}

const OPENCV_R1: [[f64; 3]; 3] = [
    [0.995875663692936, -0.0445345631950241, -0.0790464113365211],
    [
        0.04373128874860687,
        0.9989728693049402,
        -0.011865107544430317,
    ],
    [
        0.07949362772285623,
        0.008359370411899037,
        0.9968003230726685,
    ],
];
const OPENCV_R2: [[f64; 3]; 3] = [
    [
        0.9981993198216695,
        -0.03327331066072282,
        -0.049909965991084305,
    ],
    [
        0.033777054641277476,
        0.9993862745645814,
        0.009283576449152191,
    ],
    [
        0.04957043965223949,
        -0.010952671345481354,
        0.9987105739417609,
    ],
];

fn p(f: f64, cx: f64, cy: f64, tx: f64, ty: f64) -> [[f64; 4]; 3] {
    [[f, 0.0, cx, tx], [0.0, f, cy, ty], [0.0, 0.0, 1.0, 0.0]]
}

fn q(cx: f64, cy: f64, f: f64, a: f64, b: f64) -> [[f64; 4]; 4] {
    [
        [1.0, 0.0, 0.0, -cx],
        [0.0, 1.0, 0.0, -cy],
        [0.0, 0.0, 0.0, f],
        [0.0, 0.0, a, b],
    ]
}

#[test]
fn stereo_rectify_matches_opencv() {
    let plain = model(
        without_distortion(left_camera()),
        without_distortion(right_camera()),
    );
    let distorted = model(left_camera(), right_camera());

    // cv2.stereoRectify(K1, 0, K2, 0, (640, 480), R, T)
    let got = stereo_rectify(&plain, SIZE, StereoRectifyConfig::default()).expect("plain");
    let (cx, cy) = (376.15985679626465, 240.71718978881836);
    assert_rectification(
        &got,
        OPENCV_R1,
        OPENCV_R2,
        p(697.5, cx, cy, 0.0, 0.0),
        p(697.5, cx, cy, -83.85098881348983, 0.0),
        q(cx, cy, 697.5, 8.31832766518058, 0.0),
        [[1, 13, 619, 448], [14, 26, 626, 454]],
        1e-4,
    );
    assert!(!got.vertical);

    // With distortion, alpha -1, 0 and 1.
    let (cx, cy) = (377.01270294189453, 240.80616188049316);
    let got = stereo_rectify(&distorted, SIZE, StereoRectifyConfig::default()).expect("dist");
    assert_rectification(
        &got,
        OPENCV_R1,
        OPENCV_R2,
        p(697.5, cx, cy, 0.0, 0.0),
        p(697.5, cx, cy, -83.85098881348983, 0.0),
        q(cx, cy, 697.5, 8.31832766518058, 0.0),
        [[0, 4, 632, 465], [3, 20, 637, 460]],
        1e-4,
    );
    let alpha = |a: f64| StereoRectifyConfig {
        alpha: Some(a),
        ..StereoRectifyConfig::default()
    };
    let got = stereo_rectify(&distorted, SIZE, alpha(0.0)).expect("alpha 0");
    assert_rectification(
        &got,
        OPENCV_R1,
        OPENCV_R2,
        p(757.644076067826, cx, cy, 0.0, 0.0),
        p(757.644076067826, cx, cy, -91.08129741501091, 0.0),
        q(cx, cy, 757.644076067826, 8.31832766518058, 0.0),
        [[0, 0, 640, 480], [0, 0, 640, 480]],
        1e-4,
    );
    let got = stereo_rectify(&distorted, SIZE, alpha(1.0)).expect("alpha 1");
    assert_rectification(
        &got,
        OPENCV_R1,
        OPENCV_R2,
        p(586.6306240440364, cx, cy, 0.0, 0.0),
        p(586.6306240440364, cx, cy, -70.52266364783807, 0.0),
        q(cx, cy, 586.6306240440364, 8.31832766518058, 0.0),
        [[50, 41, 542, 391], [63, 55, 549, 400]],
        1e-4,
    );

    // alpha 0, flags 0 (principal points differ along x), 800 x 600 output.
    let got = stereo_rectify(
        &plain,
        SIZE,
        StereoRectifyConfig {
            alpha: Some(0.0),
            new_size: Some((800, 600)),
            zero_disparity: false,
        },
    )
    .expect("new size");
    assert_eq!(got.size, (800, 600));
    let f = 978.2175592944103;
    assert_rectification(
        &got,
        OPENCV_R1,
        OPENCV_R2,
        p(f, 501.38659477233887, 301.2768602371216, 0.0, 0.0),
        p(
            f,
            474.4254493713379,
            301.2768602371216,
            -117.59786325670957,
            0.0,
        ),
        q(
            501.38659477233887,
            301.2768602371216,
            f,
            8.31832766518058,
            -224.27164167410263,
        ),
        [[0, 0, 800, 600], [0, 0, 800, 600]],
        1e-4,
    );

    // Vertical stereo: the right camera 10 cm below.
    let mut vertical = plain.clone();
    vertical.right_from_left.translation = Translation3 {
        x: 0.003,
        y: -0.1,
        z: 0.004,
    };
    let got = stereo_rectify(&vertical, SIZE, StereoRectifyConfig::default()).expect("vertical");
    assert!(got.vertical);
    let (cx, cy) = (321.92290115356445, 277.97828674316406);
    assert_rectification(
        &got,
        [
            [
                0.9996627982978741,
                0.020559505532650218,
                -0.015861791560752046,
            ],
            [
                -0.021464205965036186,
                0.9980183998029019,
                -0.0591486391825351,
            ],
            [
                0.014614293056946871,
                0.05946915492175876,
                0.9981231597610274,
            ],
        ],
        [
            [
                0.9994254677189949,
                0.030568338808557395,
                0.014639369424728078,
            ],
            [
                -0.029962570166333833,
                0.9987523388778449,
                -0.03995009355511074,
            ],
            [
                -0.015842312447870162,
                0.03948850780315485,
                0.9990944294148497,
            ],
        ],
        p(695.0, cx, cy, 0.0, 0.0),
        p(695.0, cx, cy, 0.0, -69.58682077089024),
        q(cx, cy, 695.0, 9.987523388778445, 0.0),
        [[4, 0, 623, 459], [19, 22, 621, 458]],
        1e-4,
    );
}

#[test]
fn rectified_matches_share_a_row_and_reproject_through_q() {
    for vertical in [false, true] {
        let mut stereo = model(left_camera(), right_camera());
        if vertical {
            stereo.right_from_left.translation = Translation3 {
                x: 0.003,
                y: -0.1,
                z: 0.004,
            };
        }
        let rect = stereo_rectify(&stereo, SIZE, StereoRectifyConfig::default()).expect("rect");
        let mut rng = Rng(0x9999_0000 + vertical as u64);
        let (points, left, right) = scene(&mut rng, 50, &stereo);
        let left_rect = rectify_points(&left, &stereo.left, rect.r1, rect.left_intrinsics());
        let right_rect = rectify_points(&right, &stereo.right, rect.r2, rect.right_intrinsics());
        for ((x, l), r) in points.iter().zip(&left_rect).zip(&right_rect) {
            let (l, r) = (l.expect("left"), r.expect("right"));
            let disparity = if vertical {
                assert!((l.u - r.u).abs() < 1e-8, "columns {} {}", l.u, r.u);
                l.v - r.v
            } else {
                assert!((l.v - r.v).abs() < 1e-8, "rows {} {}", l.v, r.v);
                l.u - r.u
            };
            let back = rect.reproject(l.u, l.v, disparity).expect("reproject");
            let want = transform_point(
                &Se3Transform {
                    rotation: rect.r1,
                    translation: Translation3 {
                        x: 0.0,
                        y: 0.0,
                        z: 0.0,
                    },
                },
                *x,
            );
            let error =
                ((back.x - want.x).powi(2) + (back.y - want.y).powi(2) + (back.z - want.z).powi(2))
                    .sqrt();
            assert!(error < 1e-8 * want.z, "{error}");
            // Positive disparity in front of the cameras, depth f b / d.
            let baseline = if vertical { 0.1 } else { 0.12 };
            assert!(disparity > 0.0);
            let depth = disparity_to_depth(rect.p1.m[0][0], baseline, disparity).expect("depth");
            assert!((depth / want.z - 1.0).abs() < 0.01);
        }
    }
}

#[test]
fn rectify_maps_invert_rectify_points() {
    let stereo = model(left_camera(), right_camera());
    let rect = stereo_rectify(&stereo, SIZE, StereoRectifyConfig::default()).expect("rect");
    let (left_map, right_map) = stereo_rectify_maps(&stereo, &rect).expect("maps");
    for (map, camera, rotation, k, roi) in [
        (
            &left_map,
            &stereo.left,
            rect.r1,
            rect.left_intrinsics(),
            rect.left_valid,
        ),
        (
            &right_map,
            &stereo.right,
            rect.r2,
            rect.right_intrinsics(),
            rect.right_valid,
        ),
    ] {
        assert_eq!((map.width, map.height), SIZE);
        assert_eq!(map.new_intrinsics, k);
        for v in (roi.y..roi.y + roi.height).step_by(37) {
            for u in (roi.x..roi.x + roi.width).step_by(41) {
                let source = map.points[(v * map.width + u) as usize];
                let back = rectify_points(
                    &[PixelCoordinate {
                        u: f64::from(source[0]),
                        v: f64::from(source[1]),
                    }],
                    camera,
                    rotation,
                    k,
                )[0]
                .expect("back");
                assert!((back.u - f64::from(u)).abs() < 2e-3, "{} vs {u}", back.u);
                assert!((back.v - f64::from(v)).abs() < 2e-3, "{} vs {v}", back.v);
            }
        }
    }

    // alpha 0: every output pixel reads inside the source; alpha 1: the
    // whole source fits.
    let tight = stereo_rectify(
        &stereo,
        SIZE,
        StereoRectifyConfig {
            alpha: Some(0.0),
            ..StereoRectifyConfig::default()
        },
    )
    .expect("alpha 0");
    let (left_map, right_map) = stereo_rectify_maps(&stereo, &tight).expect("maps");
    let total = (SIZE.0 * SIZE.1) as usize;
    assert!(left_map.outside_source_count(SIZE) * 200 < total);
    assert!(right_map.outside_source_count(SIZE) * 200 < total);
    let wide = stereo_rectify(
        &stereo,
        SIZE,
        StereoRectifyConfig {
            alpha: Some(1.0),
            ..StereoRectifyConfig::default()
        },
    )
    .expect("alpha 1");
    let corners = [
        PixelCoordinate { u: 0.0, v: 0.0 },
        PixelCoordinate { u: 639.0, v: 0.0 },
        PixelCoordinate { u: 0.0, v: 479.0 },
        PixelCoordinate { u: 639.0, v: 479.0 },
    ];
    for p in rectify_points(&corners, &stereo.left, wide.r1, wide.left_intrinsics()) {
        let p = p.expect("corner");
        assert!(
            p.u > -0.5 && p.v > -0.5 && p.u < 639.5 && p.v < 479.5,
            "{p:?}"
        );
    }
}

#[test]
fn rectified_map_with_identity_rotation_is_the_undistort_map() {
    let camera = left_camera();
    let k = CameraIntrinsics::new(650.0, 650.0, 320.0, 240.0);
    let plain =
        UndistortRemap::build(&camera, SIZE, (64, 48), NewCamera::Explicit(k)).expect("map");
    let identity = RotationMatrix3 {
        m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
    };
    let rectified = UndistortRemap::build_rectified(&camera, (64, 48), identity, k).expect("map");
    assert_eq!(plain, rectified);
}

#[test]
fn stereo_rectify_refuses_degenerate_pairs() {
    let mut stereo = model(left_camera(), right_camera());
    stereo.right_from_left.translation = Translation3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    assert!(stereo_rectify(&stereo, SIZE, StereoRectifyConfig::default()).is_none());
    let stereo = model(left_camera(), right_camera());
    assert!(stereo_rectify(&stereo, (0, 480), StereoRectifyConfig::default()).is_none());
    let mut broken = stereo.clone();
    broken.left.intrinsics.fx = f64::NAN;
    assert!(stereo_rectify(&broken, SIZE, StereoRectifyConfig::default()).is_none());
}
