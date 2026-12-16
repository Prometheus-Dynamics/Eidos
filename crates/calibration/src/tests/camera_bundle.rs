use super::*;

/// A planar grid of object points on the target (metres, z = 0).
fn planar_grid(cols: u32, rows: u32, spacing: f64) -> Vec<Point2> {
    let mut points = Vec::new();
    for r in 0..rows {
        for c in 0..cols {
            points.push(Point2 {
                x: c as f64 * spacing,
                y: r as f64 * spacing,
            });
        }
    }
    points
}

/// Projects target points through a pose and a camera with the given lens.
fn synth_view(
    grid: &[Point2],
    pose: (RodriguesVector, Translation3),
    calibration: CameraCalibration,
) -> CalibrationView {
    let rotation = rodrigues_to_matrix(pose.0).m;
    let t = pose.1;
    let points = grid
        .iter()
        .map(|o| {
            let cam = Point3 {
                x: rotation[0][0] * o.x + rotation[0][1] * o.y + t.x,
                y: rotation[1][0] * o.x + rotation[1][1] * o.y + t.y,
                z: rotation[2][0] * o.x + rotation[2][1] * o.y + t.z,
            };
            let px = project_camera_point(cam, calibration).expect("in front");
            CalibrationPointPair {
                object: *o,
                image: Point2 { x: px.u, y: px.v },
            }
        })
        .collect();
    CalibrationView::new(points)
}

fn ground_truth(lens_model: LensModel) -> CameraCalibration {
    let distortion = match lens_model {
        LensModel::Pinhole => DistortionCoefficients {
            k1: -0.25,
            k2: 0.08,
            p1: 0.001,
            p2: -0.0008,
            k3: -0.01,
            ..DistortionCoefficients::default()
        },
        LensModel::Fisheye => DistortionCoefficients {
            k1: 0.05,
            k2: -0.01,
            k3: 0.002,
            k4: -0.0005,
            ..DistortionCoefficients::default()
        },
    };
    CameraCalibration {
        intrinsics: CameraIntrinsics {
            fx: 640.0,
            fy: 642.0,
            cx: 322.0,
            cy: 238.0,
            skew: 0.0,
        },
        distortion,
        undistort_iters: 5,
        lens_model,
    }
}

fn poses(count: usize) -> Vec<(RodriguesVector, Translation3)> {
    (0..count)
        .map(|i| {
            let f = i as f64;
            let tilt = 0.25 + 0.05 * f;
            (
                RodriguesVector {
                    x: 0.4 * (f * 0.7).sin() + tilt,
                    y: 0.35 * (f * 1.3).cos(),
                    z: 0.2 * (f * 0.5).sin(),
                },
                Translation3 {
                    x: -0.12 + 0.03 * f,
                    y: -0.08 + 0.02 * (f * 0.9).sin(),
                    z: 0.55 + 0.04 * f,
                },
            )
        })
        .collect()
}

/// Every fitted value of a calibration: intrinsics, lens, then poses.
fn fitted_values(fit: &CameraCalibrationFit) -> Vec<f64> {
    let (k, d) = (fit.calibration.intrinsics, fit.calibration.distortion);
    let mut values = vec![k.fx, k.fy, k.cx, k.cy, d.k1, d.k2, d.k3, d.k4, d.p1, d.p2];
    for pose in &fit.poses {
        values.extend([
            pose.rotation.x,
            pose.rotation.y,
            pose.rotation.z,
            pose.translation.x,
            pose.translation.y,
            pose.translation.z,
        ]);
    }
    values
}

/// `calibrate_camera`, checked against the same solve on the dense normal
/// equations: the block-eliminating solve must take the same steps, reach
/// the same cost to rounding, and land as close to the dense solution as the
/// dense solve itself does when only the order of each view's points
/// changes. (The forward-difference Jacobian and the stop at a 1e-12
/// relative cost decrease pin the minimum along its flattest directions,
/// the lens against the focal lengths, only to a few parts in 1e6 for any
/// solve.)
fn calibrate_matching_dense(
    views: &[CalibrationView],
    config: CameraCalibrationConfig,
) -> Result<CameraCalibrationFit, CalibrationSolveError> {
    let fit = calibrate_camera(views, config);
    let reordered: Vec<CalibrationView> = views
        .iter()
        .map(|view| {
            let mut view = view.clone();
            view.points.reverse();
            view
        })
        .collect();
    crate::camera::bundle::DENSE_REFERENCE.with(|dense| dense.set(true));
    let dense = calibrate_camera(views, config);
    let dense_reordered = calibrate_camera(&reordered, config);
    crate::camera::bundle::DENSE_REFERENCE.with(|dense| dense.set(false));
    let (Ok(a), Ok(b), Ok(c)) = (&fit, &dense, &dense_reordered) else {
        assert_eq!(fit, dense);
        return fit;
    };
    assert_eq!(a.iterations, b.iterations);
    assert_eq!(a.converged, b.converged);
    assert!(
        (a.rms - b.rms).abs() <= 1e-9 * b.rms + 1e-12,
        "rms {} vs dense {}",
        a.rms,
        b.rms
    );
    let (x, y) = (fitted_values(a), fitted_values(b));
    let mut spread = fitted_values(c);
    // The reordered solve's poses reverse nothing: views keep their order.
    for (s, d) in spread.iter_mut().zip(&y) {
        *s = (*s - d).abs();
    }
    // Per kind (intrinsics, lens, poses), four times the dense solve's own
    // spread, and never under 5e-8 relative: on aarch64 one reordering's
    // spread can come out just under the elimination's rounding (fx 9.3e-6
    // apart on 325.8 against a 9.2e-6 bound).
    // The lens coefficients are the least determined: under musl on
    // aarch64 (whose libm rounds trigonometry differently) one sat 2.5e-7
    // from the dense solve on 0.07, against 2.1e-7 from the spread.
    let kinds = [(0..4, 5e-8), (4..10, 1e-6), (10..x.len(), 5e-8)];
    for (kind, floor) in kinds {
        let own = spread[kind.clone()].iter().fold(0.0f64, |m, v| m.max(*v));
        for i in kind {
            let tolerance = 4.0 * own + floor * (1.0 + y[i].abs());
            assert!(
                (x[i] - y[i]).abs() <= tolerance,
                "value {i}: {} vs dense {} (dense spread {own:e})",
                x[i],
                y[i]
            );
        }
    }
    fit
}

fn check_recovery(lens_model: LensModel, tolerance_px: f64, focal_tolerance: f64) {
    let truth = ground_truth(lens_model);
    let grid = planar_grid(9, 6, 0.03);
    let views: Vec<CalibrationView> = poses(10)
        .into_iter()
        .map(|pose| synth_view(&grid, pose, truth))
        .collect();
    let fit = calibrate_matching_dense(
        &views,
        CameraCalibrationConfig {
            lens_model,
            ..CameraCalibrationConfig::default()
        },
    )
    .expect("calibrates");
    let got = fit.calibration;
    assert!(fit.rms < tolerance_px, "rms {}", fit.rms);
    assert!(
        (got.intrinsics.fx - truth.intrinsics.fx).abs() < focal_tolerance * truth.intrinsics.fx
    );
    assert!(
        (got.intrinsics.fy - truth.intrinsics.fy).abs() < focal_tolerance * truth.intrinsics.fy
    );
    assert!((got.intrinsics.cx - truth.intrinsics.cx).abs() < 3.0);
    assert!((got.intrinsics.cy - truth.intrinsics.cy).abs() < 3.0);
    assert!((got.distortion.k1 - truth.distortion.k1).abs() < 0.02);
}

#[test]
fn bundle_recovers_pinhole_intrinsics_and_distortion() {
    check_recovery(LensModel::Pinhole, 0.05, 0.01);
}

#[test]
fn bundle_recovers_fisheye_intrinsics_and_distortion() {
    check_recovery(LensModel::Fisheye, 0.05, 0.01);
}

#[test]
fn bundle_of_many_noisy_views_matches_the_dense_solve() {
    // Forty noisy views of a board, both lens models: the block elimination
    // against the dense Gaussian elimination.
    for lens_model in [LensModel::Pinhole, LensModel::Fisheye] {
        let truth = ground_truth(lens_model);
        let grid = planar_grid(9, 6, 0.03);
        let mut state = 0x9e37_79b9_7f4a_7c15u64;
        let mut noise = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            ((state >> 11) as f64 / (1u64 << 53) as f64 - 0.5) * 0.6
        };
        let views: Vec<CalibrationView> = poses(40)
            .into_iter()
            .map(|pose| {
                let mut view = synth_view(&grid, pose, truth);
                for pair in &mut view.points {
                    pair.image.x += noise();
                    pair.image.y += noise();
                }
                view
            })
            .collect();
        let fit = calibrate_matching_dense(
            &views,
            CameraCalibrationConfig {
                lens_model,
                ..CameraCalibrationConfig::default()
            },
        )
        .expect("calibrates");
        assert!(fit.rms < 0.5, "rms {}", fit.rms);
    }
}

#[test]
fn calibrate_camera_rejects_too_few_views() {
    let err = calibrate_camera(&[], CameraCalibrationConfig::default()).expect_err("missing views");

    assert_eq!(
        err,
        CalibrationSolveError::InsufficientViews {
            required: 3,
            provided: 0,
        }
    );
}

#[test]
fn fit_covariance_is_symmetric_and_covers_the_estimate_error() {
    // Noisy views of the pinhole board: the fit's parameter covariance (order
    // fx, fy, cx, cy, then k1, k2, p1, p2, k3) brackets the true intrinsics
    // within a few of its standard deviations.
    for lens_model in [LensModel::Pinhole, LensModel::Fisheye] {
        let truth = ground_truth(lens_model);
        let grid = planar_grid(9, 6, 0.03);
        let mut state = 0x2545_f491_4f6c_dd1du64;
        let mut noise = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            ((state >> 11) as f64 / (1u64 << 53) as f64 - 0.5) * 0.6
        };
        let views: Vec<CalibrationView> = poses(20)
            .into_iter()
            .map(|pose| {
                let mut view = synth_view(&grid, pose, truth);
                for pair in &mut view.points {
                    pair.image.x += noise();
                    pair.image.y += noise();
                }
                view
            })
            .collect();
        let fit = calibrate_matching_dense(
            &views,
            CameraCalibrationConfig {
                lens_model,
                ..CameraCalibrationConfig::default()
            },
        )
        .expect("calibrates");
        let n = match lens_model {
            LensModel::Pinhole => 9,
            LensModel::Fisheye => 8,
        };
        assert_eq!(fit.covariance.len(), n * n, "{lens_model:?}");
        for a in 0..n {
            assert!(
                fit.covariance[a * n + a] > 0.0,
                "{lens_model:?} diagonal {a}"
            );
            for b in 0..n {
                let (x, y) = (fit.covariance[a * n + b], fit.covariance[b * n + a]);
                assert!((x - y).abs() <= 1e-6 * (1.0 + x.abs()), "symmetric");
            }
        }
        let sigma = fit.intrinsics_sigma().expect("a sigma");
        let k = fit.calibration.intrinsics;
        assert!(
            (k.fx - truth.intrinsics.fx).abs() < 3.0 * sigma.fx.max(1e-9) + 1.0,
            "fx"
        );
        assert!(
            (k.fy - truth.intrinsics.fy).abs() < 3.0 * sigma.fy.max(1e-9) + 1.0,
            "fy"
        );
        assert!(
            (k.cx - truth.intrinsics.cx).abs() < 3.0 * sigma.cx.max(1e-9) + 1.0,
            "cx"
        );
        assert!(
            (k.cy - truth.intrinsics.cy).abs() < 3.0 * sigma.cy.max(1e-9) + 1.0,
            "cy"
        );
        assert!(sigma.covariance.is_some());
    }
}

/// The lens coefficients stay within `distortion_bound`, and a bound the
/// truth fits inside leaves the fit as it was.
#[test]
fn distortion_bound_limits_the_lens() {
    let truth = ground_truth(LensModel::Pinhole);
    let grid = planar_grid(9, 6, 0.03);
    let views: Vec<CalibrationView> = poses(10)
        .into_iter()
        .map(|pose| synth_view(&grid, pose, truth))
        .collect();
    let config = |bound: f64| CameraCalibrationConfig {
        lens_model: LensModel::Pinhole,
        distortion_bound: bound,
        ..CameraCalibrationConfig::default()
    };
    let tight = calibrate_camera(&views, config(0.1)).expect("calibrates");
    let d = tight.calibration.distortion;
    for k in [d.k1, d.k2, d.k3] {
        assert!(k.abs() <= 0.1 + 1e-12, "coefficient {k} beyond the bound");
    }
    let loose = calibrate_camera(&views, config(1.0)).expect("calibrates");
    assert!(loose.rms <= tight.rms + 1e-9);
    assert!(
        (loose.calibration.intrinsics.fx - truth.intrinsics.fx).abs() < 0.05 * truth.intrinsics.fx
    );
}

/// Noisy views of the ground-truth camera (`count` poses, `noise` pixels).
fn noisy_views(lens_model: LensModel, count: usize, noise: f64) -> Vec<CalibrationView> {
    let truth = ground_truth(lens_model);
    let grid = planar_grid(9, 6, 0.03);
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    let mut jitter = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        ((state >> 11) as f64 / (1u64 << 53) as f64 - 0.5) * 2.0 * noise
    };
    poses(count)
        .into_iter()
        .map(|pose| {
            let mut view = synth_view(&grid, pose, truth);
            for pair in &mut view.points {
                pair.image.x += jitter();
                pair.image.y += jitter();
            }
            view
        })
        .collect()
}

/// The ground truth as a prior (the same lens and values), with the sigmas
/// the mapper uses.
fn truthful_prior(lens_model: LensModel) -> CameraPrior {
    let truth = ground_truth(lens_model);
    CameraPrior {
        calibration: truth,
        focal_sigma: 0.05,
        principal_sigma: [0.02 * 640.0, 0.02 * 480.0],
        distortion_sigma: 0.05,
    }
}

/// A prior on noisy views the data pin down: the fit lands on the truth as
/// without it, and the prior only tightens the covariance (it adds
/// information, so no sigma grows).
#[test]
fn a_prior_on_strong_views_keeps_the_fit_and_tightens_its_covariance() {
    for lens_model in [LensModel::Pinhole, LensModel::Fisheye] {
        let views = noisy_views(lens_model, 20, 0.3);
        let config = CameraCalibrationConfig {
            lens_model,
            ..CameraCalibrationConfig::default()
        };
        let plain = calibrate_camera(&views, config).expect("calibrates");
        let prior_config = CameraCalibrationConfig {
            prior: Some(truthful_prior(lens_model)),
            ..config
        };
        let with_prior = calibrate_camera(&views, prior_config).expect("calibrates with a prior");
        // The block-eliminating solve takes the dense solve's steps with a prior too.
        let dense = calibrate_matching_dense(&views, prior_config).expect("dense");
        let (x, y) = (
            with_prior.calibration.intrinsics,
            dense.calibration.intrinsics,
        );
        assert!((x.fx - y.fx).abs() < 1e-6 * x.fx, "{lens_model:?} dense fx");
        assert!(
            (x.cy - y.cy).abs() < 1e-6 * (1.0 + x.cy),
            "{lens_model:?} dense cy"
        );
        let truth = ground_truth(lens_model).intrinsics;
        let k = with_prior.calibration.intrinsics;
        assert!((k.fx - truth.fx).abs() < 2.0, "{lens_model:?} fx {}", k.fx);
        assert!((k.cx - truth.cx).abs() < 3.0, "{lens_model:?} cx {}", k.cx);
        let (a, b) = (
            plain.intrinsics_sigma().expect("sigma"),
            with_prior.intrinsics_sigma().expect("sigma"),
        );
        assert!(b.fx <= a.fx + 1e-12, "{lens_model:?} fx sigma grew");
        assert!(b.cx <= a.cx + 1e-12, "{lens_model:?} cx sigma grew");
    }
}

/// Five views of a near-fronto-parallel board leave the focal length to the
/// prior: the fit is still a fit, its focal sigma is no larger than the
/// prior's, and fx stays near the prior's value.
#[test]
fn a_prior_holds_the_focal_length_where_the_views_are_weak() {
    let lens_model = LensModel::Pinhole;
    let truth = ground_truth(lens_model);
    let grid = planar_grid(9, 6, 0.03);
    let views: Vec<CalibrationView> = (0..5)
        .map(|i| {
            let f = i as f64;
            let pose = (
                RodriguesVector {
                    x: 0.02 * f,
                    y: 0.01 * f,
                    z: 0.0,
                },
                Translation3 {
                    x: -0.1 + 0.05 * f,
                    y: -0.08,
                    z: 0.6,
                },
            );
            synth_view(&grid, pose, truth)
        })
        .collect();
    let prior = truthful_prior(lens_model);
    let fit = calibrate_camera(
        &views,
        CameraCalibrationConfig {
            lens_model,
            prior: Some(prior),
            ..CameraCalibrationConfig::default()
        },
    )
    .expect("the prior keeps the weak views a fit");
    let sigma = fit.intrinsics_sigma().expect("sigma");
    assert!(
        sigma.fx <= prior.focal_sigma * truth.intrinsics.fx + 1e-9,
        "fx sigma {} above the prior's",
        sigma.fx
    );
    let k = fit.calibration.intrinsics;
    assert!(
        (k.fx - truth.intrinsics.fx).abs() < 0.05 * truth.intrinsics.fx,
        "fx {}",
        k.fx
    );
}

/// A tight prior holds the fit at its value even when the views say
/// otherwise; a loose one lets the views decide.
#[test]
fn a_prior_pulls_the_fit_toward_its_mean() {
    let lens_model = LensModel::Fisheye;
    let views = noisy_views(lens_model, 20, 0.3);
    let truth = ground_truth(lens_model);
    let biased = |sigma: f64| {
        let mut prior = truthful_prior(lens_model);
        prior.calibration.intrinsics.fx *= 1.02;
        prior.focal_sigma = sigma;
        CameraCalibrationConfig {
            lens_model,
            prior: Some(prior),
            ..CameraCalibrationConfig::default()
        }
    };
    let tight = calibrate_camera(&views, biased(1e-4)).expect("tight");
    let loose = calibrate_camera(&views, biased(1.0)).expect("loose");
    let prior_fx = truth.intrinsics.fx * 1.02;
    assert!(
        (tight.calibration.intrinsics.fx - prior_fx).abs() < 0.5,
        "tight prior fx {}",
        tight.calibration.intrinsics.fx
    );
    assert!(
        (loose.calibration.intrinsics.fx - truth.intrinsics.fx).abs() < 2.0,
        "loose prior fx {}",
        loose.calibration.intrinsics.fx
    );
}

/// A prior with a sigma that is not positive is an error, and a prior of
/// another lens model is not used (the fit is the one without it).
#[test]
fn a_prior_is_checked_and_needs_its_lens() {
    let views = noisy_views(LensModel::Fisheye, 12, 0.3);
    let mut bad = truthful_prior(LensModel::Fisheye);
    bad.distortion_sigma = 0.0;
    let error = calibrate_camera(
        &views,
        CameraCalibrationConfig {
            lens_model: LensModel::Fisheye,
            prior: Some(bad),
            ..CameraCalibrationConfig::default()
        },
    )
    .expect_err("a zero sigma is refused");
    assert_eq!(error, CalibrationSolveError::InvalidPrior);

    let config = CameraCalibrationConfig {
        lens_model: LensModel::Fisheye,
        ..CameraCalibrationConfig::default()
    };
    let plain = calibrate_camera(&views, config).expect("calibrates");
    let other_lens = calibrate_camera(
        &views,
        CameraCalibrationConfig {
            prior: Some(truthful_prior(LensModel::Pinhole)),
            ..config
        },
    )
    .expect("calibrates");
    assert_eq!(
        plain, other_lens,
        "a prior of the other lens changes nothing"
    );
}

/// A prior at another image size scales the focal lengths and the principal
/// point with the image, and its principal sigma with it.
#[test]
fn a_prior_resizes_with_the_image() {
    let prior = truthful_prior(LensModel::Pinhole);
    let resized = prior.resized((640.0, 480.0), (1280.0, 800.0));
    let (a, b) = (prior.calibration.intrinsics, resized.calibration.intrinsics);
    assert!((b.fx - 2.0 * a.fx).abs() < 1e-9);
    assert!((b.fy - 800.0 / 480.0 * a.fy).abs() < 1e-9);
    assert!((b.cx - 2.0 * a.cx).abs() < 1e-9);
    assert!((b.cy - 800.0 / 480.0 * a.cy).abs() < 1e-9);
    assert_eq!(resized.calibration.distortion, prior.calibration.distortion);
    assert!((resized.principal_sigma[0] - 2.0 * prior.principal_sigma[0]).abs() < 1e-9);
    assert!((resized.principal_sigma[1] - 800.0 / 480.0 * prior.principal_sigma[1]).abs() < 1e-9);
    assert_eq!(resized.focal_sigma, prior.focal_sigma);
}
