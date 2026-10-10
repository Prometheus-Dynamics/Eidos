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

fn check_recovery(lens_model: LensModel, tolerance_px: f64, focal_tolerance: f64) {
    let truth = ground_truth(lens_model);
    let grid = planar_grid(9, 6, 0.03);
    let views: Vec<CalibrationView> = poses(10)
        .into_iter()
        .map(|pose| synth_view(&grid, pose, truth))
        .collect();
    let fit = calibrate_camera(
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
