//! The per-point paths that match the lens model once (`with_lens_distortion`)
//! return the same bits as the per-point `distort_norm` code they replace, on
//! the crate's existing calibration fixtures and on fisheye ones
//! (ISOLATED-RISES-FIX). The `old_*` functions are that replaced code.

use super::*;
use crate::{NewCamera, UndistortRemap, distort_points, project_camera_points};

/// The calibrations the tests already use: the bench and solver fixture (no
/// distortion), the remap tests' pinhole and fisheye lenses, and the bundle
/// tests' ground-truth lenses of both models.
fn calibrations() -> Vec<CameraCalibration> {
    let pinhole = |fx, fy, cx, cy, distortion| CameraCalibration {
        intrinsics: CameraIntrinsics::new(fx, fy, cx, cy),
        distortion,
        undistort_iters: 5,
        lens_model: LensModel::Pinhole,
    };
    let fisheye = |fx, fy, cx, cy, distortion| CameraCalibration {
        lens_model: LensModel::Fisheye,
        ..pinhole(fx, fy, cx, cy, distortion)
    };
    vec![
        pinhole(
            1280.0,
            800.0,
            640.0,
            400.0,
            DistortionCoefficients::default(),
        ),
        pinhole(100.0, 100.0, 10.0, 20.0, DistortionCoefficients::default()),
        pinhole(
            900.0,
            900.0,
            639.5,
            399.5,
            DistortionCoefficients {
                k1: -0.28,
                k2: 0.09,
                k3: -0.012,
                p1: 0.0007,
                p2: -0.0004,
                ..DistortionCoefficients::default()
            },
        ),
        fisheye(
            500.0,
            500.0,
            639.5,
            399.5,
            DistortionCoefficients {
                k1: 0.03,
                k2: -0.008,
                k3: 0.0015,
                k4: -0.0003,
                ..DistortionCoefficients::default()
            },
        ),
        pinhole(
            640.0,
            642.0,
            322.0,
            238.0,
            DistortionCoefficients {
                k1: -0.25,
                k2: 0.08,
                p1: 0.001,
                p2: -0.0008,
                k3: -0.01,
                ..DistortionCoefficients::default()
            },
        ),
        fisheye(
            640.0,
            642.0,
            322.0,
            238.0,
            DistortionCoefficients {
                k1: 0.05,
                k2: -0.01,
                k3: 0.002,
                k4: -0.0005,
                ..DistortionCoefficients::default()
            },
        ),
    ]
}

/// Object points across the view, plus the edge cases each path skips or
/// keeps: on the camera plane, behind the camera, far off axis.
fn object_points() -> Vec<Point3> {
    let mut points = Vec::new();
    for i in 0..9 {
        for j in 0..7 {
            let z = 0.6 + 0.15 * f64::from(i + j);
            points.push(Point3 {
                x: (f64::from(i) - 4.0) * 0.21 * z,
                y: (f64::from(j) - 3.0) * 0.17 * z,
                z,
            });
        }
    }
    points.extend([
        Point3 {
            x: 1.0,
            y: 2.0,
            z: 1.0,
        },
        Point3 {
            x: 0.3,
            y: 0.1,
            z: 0.0,
        },
        Point3 {
            x: 0.3,
            y: 0.1,
            z: -1.5,
        },
        Point3 {
            x: 40.0,
            y: -25.0,
            z: 0.5,
        },
        Point3 {
            x: 1e-300,
            y: 0.0,
            z: 1e-13,
        },
    ]);
    points
}

fn image_points(count: usize) -> Vec<PixelCoordinate> {
    (0..count)
        .map(|i| PixelCoordinate {
            u: 17.0 + 13.5 * i as f64,
            v: 640.0 - 7.25 * i as f64,
        })
        .collect()
}

fn old_project(point: Point3, calibration: CameraCalibration) -> Option<PixelCoordinate> {
    if point.z.abs() < 1e-12 {
        return None;
    }
    let normalized = Point2 {
        x: point.x / point.z,
        y: point.y / point.z,
    };
    let distorted = distort_norm(normalized, calibration.distortion, calibration.lens_model);
    Some(calibration.intrinsics.project_normalized(distorted))
}

fn old_residuals(
    object_points: &[Point3],
    image_points: &[PixelCoordinate],
    calibration: CameraCalibration,
) -> (Vec<(f64, f64)>, f64, f64) {
    let mut residuals = Vec::new();
    let (mut sum, mut error_sum, mut count) = (0.0, 0.0, 0u64);
    for (object, image) in object_points.iter().zip(image_points.iter()) {
        let Some(projected) = old_project(*object, calibration) else {
            continue;
        };
        let du = projected.u - image.u;
        let dv = projected.v - image.v;
        if du.is_finite() && dv.is_finite() {
            residuals.push((du, dv));
            sum += du * du + dv * dv;
            error_sum += du * du + dv * dv;
            count += 1;
        }
    }
    let rms = if residuals.is_empty() {
        0.0
    } else {
        (sum / residuals.len() as f64).sqrt()
    };
    let error = if count == 0 {
        0.0
    } else {
        (error_sum / count as f64).sqrt()
    };
    (residuals, rms, error)
}

fn bits(p: Option<PixelCoordinate>) -> Option<(u64, u64)> {
    p.map(|p| (p.u.to_bits(), p.v.to_bits()))
}

fn pair_bits(values: &[(f64, f64)]) -> Vec<(u64, u64)> {
    values
        .iter()
        .map(|(u, v)| (u.to_bits(), v.to_bits()))
        .collect()
}

#[test]
fn hoisted_residuals_and_projections_equal_the_per_point_code_bit_for_bit() {
    let objects = object_points();
    let images = image_points(objects.len());
    let mut solver = FixedIntrinsicsSolver::new();
    for calibration in calibrations() {
        let (residuals, rms, error) = old_residuals(&objects, &images, calibration);
        let model = calibration.lens_model;

        let new = reprojection_residuals(&objects, &images, calibration);
        assert_eq!(
            pair_bits(&new.residuals),
            pair_bits(&residuals),
            "{model:?}"
        );
        assert_eq!(new.rms.to_bits(), rms.to_bits(), "{model:?}");

        let solved = solver
            .evaluate(&objects, &images, calibration)
            .expect("residuals");
        assert_eq!(
            pair_bits(&solved.residuals),
            pair_bits(&residuals),
            "{model:?}"
        );
        assert_eq!(solved.rms.to_bits(), rms.to_bits(), "{model:?}");

        let new_error = reprojection_error(&objects, &images, calibration);
        assert_eq!(new_error.to_bits(), error.to_bits(), "{model:?}");

        let projected = project_camera_points(&objects, calibration);
        assert_eq!(projected.len(), objects.len());
        for (point, new) in objects.iter().zip(&projected) {
            assert_eq!(
                bits(*new),
                bits(old_project(*point, calibration)),
                "{model:?}"
            );
            assert_eq!(
                bits(project_camera_point(*point, calibration)),
                bits(old_project(*point, calibration)),
                "{model:?}"
            );
        }
        // Every fixture keeps residuals on both models' paths.
        assert!(residuals.len() > 60, "{model:?}: {}", residuals.len());
    }
}

/// `distort_points` (hoisted) and the remap builds (left per pixel: fat LTO
/// already inlines `distort_norm` there, and the split loops measured one
/// instruction per pixel more) against the per-pixel `distort_norm` code, on
/// each fixture, through the map's own output camera.
#[test]
fn hoisted_distort_points_and_remaps_equal_the_per_point_code_bit_for_bit() {
    let output = (48, 30);
    let source = (1280, 800);
    let old_pixel = |calibration: &CameraCalibration, n: Point2| {
        let distorted = distort_norm(n, calibration.distortion, calibration.lens_model);
        calibration.intrinsics.project_normalized(distorted)
    };
    let rotation = rodrigues_to_matrix(RodriguesVector {
        x: 0.04,
        y: -0.03,
        z: 0.02,
    });
    for calibration in calibrations() {
        let model = calibration.lens_model;
        let map =
            UndistortRemap::build(&calibration, source, output, NewCamera::Same).expect("remap");
        let mut expected = Vec::new();
        for v in 0..output.1 {
            for u in 0..output.0 {
                let n = map.new_intrinsics.normalize(PixelCoordinate {
                    u: f64::from(u),
                    v: f64::from(v),
                });
                let p = old_pixel(&calibration, n);
                expected.push([(p.u as f32).to_bits(), (p.v as f32).to_bits()]);
            }
        }
        let got: Vec<[u32; 2]> = map
            .points
            .iter()
            .map(|p| [p[0].to_bits(), p[1].to_bits()])
            .collect();
        assert_eq!(got, expected, "build {model:?}");

        let rectified =
            UndistortRemap::build_rectified(&calibration, output, rotation, map.new_intrinsics)
                .expect("rectified");
        let r = rotation.m;
        let mut expected = Vec::new();
        for v in 0..output.1 {
            for u in 0..output.0 {
                let n = rectified.new_intrinsics.normalize(PixelCoordinate {
                    u: f64::from(u),
                    v: f64::from(v),
                });
                let x = r[0][0] * n.x + r[1][0] * n.y + r[2][0];
                let y = r[0][1] * n.x + r[1][1] * n.y + r[2][1];
                let z = r[0][2] * n.x + r[1][2] * n.y + r[2][2];
                assert!(z > 1e-12);
                let p = old_pixel(&calibration, Point2 { x: x / z, y: y / z });
                expected.push([(p.u as f32).to_bits(), (p.v as f32).to_bits()]);
            }
        }
        let got: Vec<[u32; 2]> = rectified
            .points
            .iter()
            .map(|p| [p[0].to_bits(), p[1].to_bits()])
            .collect();
        assert_eq!(got, expected, "build_rectified {model:?}");

        let pixels: Vec<PixelCoordinate> = image_points(40);
        let new = distort_points(&pixels, &calibration, map.new_intrinsics);
        for (pixel, new) in pixels.iter().zip(new) {
            let p = old_pixel(&calibration, map.new_intrinsics.normalize(*pixel));
            let old = (p.u.is_finite() && p.v.is_finite()).then_some(p);
            assert_eq!(bits(new), bits(old), "distort_points {model:?}");
        }
    }
}
