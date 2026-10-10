use super::*;
use crate::{NewCamera, UndistortRemap, distort_points, undistort_points};

const SOURCE: (u32, u32) = (1280, 800);

fn fisheye_calibration() -> CameraCalibration {
    CameraCalibration {
        intrinsics: CameraIntrinsics::new(500.0, 500.0, 639.5, 399.5),
        distortion: DistortionCoefficients {
            k1: 0.03,
            k2: -0.008,
            k3: 0.0015,
            k4: -0.0003,
            ..DistortionCoefficients::default()
        },
        undistort_iters: 5,
        lens_model: LensModel::Fisheye,
    }
}

fn pinhole_calibration() -> CameraCalibration {
    CameraCalibration {
        intrinsics: CameraIntrinsics::new(900.0, 900.0, 639.5, 399.5),
        distortion: DistortionCoefficients {
            k1: -0.28,
            k2: 0.09,
            k3: -0.012,
            p1: 0.0007,
            p2: -0.0004,
            ..DistortionCoefficients::default()
        },
        undistort_iters: 5,
        lens_model: LensModel::Pinhole,
    }
}

fn both() -> [CameraCalibration; 2] {
    [pinhole_calibration(), fisheye_calibration()]
}

#[test]
fn map_agrees_with_per_point_inverse_inside_the_valid_region() {
    for calibration in both() {
        for new_camera in [NewCamera::Same, NewCamera::Balanced { balance: 0.5 }] {
            let map = UndistortRemap::build(&calibration, SOURCE, SOURCE, new_camera)
                .expect("map builds");
            let mut checked = 0usize;
            let mut worst = 0.0f64;
            for v in (0..map.height).step_by(13) {
                for u in (0..map.width).step_by(17) {
                    let [x, y] = map.points[(v * map.width + u) as usize];
                    let source = PixelCoordinate {
                        u: f64::from(x),
                        v: f64::from(y),
                    };
                    let inside = x >= 0.0
                        && y >= 0.0
                        && x <= (SOURCE.0 - 1) as f32
                        && y <= (SOURCE.1 - 1) as f32;
                    if !inside {
                        continue;
                    }
                    let back = undistort_points(&[source], &calibration, map.new_intrinsics)[0]
                        .expect("inverse exists inside the frame");
                    let error =
                        ((back.u - f64::from(u)).powi(2) + (back.v - f64::from(v)).powi(2)).sqrt();
                    worst = worst.max(error);
                    checked += 1;
                }
            }
            assert!(checked > 2000, "too few inside points: {checked}");
            assert!(
                worst < 0.01,
                "{:?}: worst inverse error {worst} px",
                calibration.lens_model
            );
        }
    }
}

#[test]
fn zero_distortion_same_camera_map_is_identity() {
    let calibration = CameraCalibration {
        intrinsics: CameraIntrinsics::new(500.0, 500.0, 320.0, 240.0),
        distortion: DistortionCoefficients::default(),
        undistort_iters: 5,
        lens_model: LensModel::Pinhole,
    };
    let map =
        UndistortRemap::build(&calibration, (640, 480), (640, 480), NewCamera::Same).expect("map");
    for (index, point) in map.points.iter().enumerate() {
        let u = (index % 640) as f32;
        let v = (index / 640) as f32;
        assert!((point[0] - u).abs() < 1e-4 && (point[1] - v).abs() < 1e-4);
    }
    assert_eq!(map.outside_source_count((640, 480)), 0);
}

#[test]
fn balance_zero_samples_only_inside_and_balance_one_keeps_the_full_view() {
    for calibration in both() {
        let b0 = NewCamera::Balanced { balance: 0.0 }
            .resolve(&calibration, SOURCE, SOURCE)
            .expect("balance 0 resolves");
        let b1 = NewCamera::Balanced { balance: 1.0 }
            .resolve(&calibration, SOURCE, SOURCE)
            .expect("balance 1 resolves");
        // All-valid is the tighter fit, so it zooms in more.
        assert!(
            b0.fx >= b1.fx,
            "{:?}: {} < {}",
            calibration.lens_model,
            b0.fx,
            b1.fx
        );

        let map0 = UndistortRemap::build(
            &calibration,
            SOURCE,
            SOURCE,
            NewCamera::Balanced { balance: 0.0 },
        )
        .expect("map 0");
        assert_eq!(
            map0.outside_source_count(SOURCE),
            0,
            "{:?}: balance 0 must not read outside the frame",
            calibration.lens_model
        );

        // Every source border point lands inside the balance-1 output.
        let mut border = Vec::new();
        for i in 0..=100u32 {
            let u = f64::from(i) * f64::from(SOURCE.0 - 1) / 100.0;
            let v = f64::from(i) * f64::from(SOURCE.1 - 1) / 100.0;
            for pixel in [
                PixelCoordinate { u, v: 0.0 },
                PixelCoordinate {
                    u,
                    v: f64::from(SOURCE.1 - 1),
                },
                PixelCoordinate { u: 0.0, v },
                PixelCoordinate {
                    u: f64::from(SOURCE.0 - 1),
                    v,
                },
            ] {
                border.push(pixel);
            }
        }
        for mapped in undistort_points(&border, &calibration, b1)
            .into_iter()
            .flatten()
        {
            assert!(
                mapped.u >= -1e-6
                    && mapped.v >= -1e-6
                    && mapped.u <= f64::from(SOURCE.0 - 1) + 1e-6
                    && mapped.v <= f64::from(SOURCE.1 - 1) + 1e-6,
                "{:?}: border point {mapped:?} outside the balance-1 output",
                calibration.lens_model
            );
        }
    }
}

#[test]
fn undistort_and_distort_points_round_trip() {
    for calibration in both() {
        let new_camera = NewCamera::Balanced { balance: 0.5 }
            .resolve(&calibration, SOURCE, SOURCE)
            .expect("new camera");
        let points: Vec<PixelCoordinate> = (0..40)
            .map(|i| PixelCoordinate {
                u: 40.0 + f64::from(i) * 29.0,
                v: 30.0 + f64::from((i * 7) % 40) * 17.0,
            })
            .collect();
        let undistorted = undistort_points(&points, &calibration, new_camera);
        let mut round_trips = 0usize;
        for (point, out) in points.iter().zip(&undistorted) {
            let Some(out) = out else { continue };
            let back = distort_points(&[*out], &calibration, new_camera)[0].expect("finite");
            assert!((back.u - point.u).abs() < 1e-6 && (back.v - point.v).abs() < 1e-6);
            round_trips += 1;
        }
        assert!(
            round_trips >= 35,
            "{:?}: {round_trips}",
            calibration.lens_model
        );
    }
}

#[test]
fn unusable_inputs_build_no_map() {
    let calibration = pinhole_calibration();
    let mut uncalibrated = calibration;
    uncalibrated.intrinsics.fx = 0.0;
    assert!(UndistortRemap::build(&uncalibrated, SOURCE, SOURCE, NewCamera::Same).is_none());
    assert!(UndistortRemap::build(&calibration, SOURCE, (0, 0), NewCamera::Same).is_none());
    let bad = NewCamera::Explicit(CameraIntrinsics::new(-1.0, 1.0, 0.0, 0.0));
    assert!(UndistortRemap::build(&calibration, SOURCE, SOURCE, bad).is_none());
    assert!(
        NewCamera::Balanced { balance: f64::NAN }
            .resolve(&calibration, SOURCE, SOURCE)
            .is_none()
    );
}
