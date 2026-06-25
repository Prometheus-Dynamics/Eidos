use super::*;

#[test]
fn procrustes_pose_estimates_planar_rigid_transform() {
    let map = MarkerMap {
        markers: vec![
            MarkerDefinition {
                id: 1,
                translation: Translation3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                rotation: None,
            },
            MarkerDefinition {
                id: 2,
                translation: Translation3 {
                    x: 0.0,
                    y: 1.0,
                    z: 0.0,
                },
                rotation: None,
            },
        ],
    };
    let observations = [
        MarkerObservation::new(1).with_translation(Translation3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }),
        MarkerObservation::new(2).with_translation(Translation3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        }),
    ];

    let pose = map
        .estimate_pose(&observations, PoseEstimationMethod::Procrustes)
        .expect("pose");

    assert_close(pose.translation.x, 0.0);
    assert_close(pose.translation.y, 0.0);
    assert_close(pose.rotation.yaw, std::f64::consts::FRAC_PI_2);
}

#[test]
fn pnp_pose_estimates_planar_camera_transform_from_pixels() {
    let map = MarkerMap {
        markers: vec![
            MarkerDefinition {
                id: 1,
                translation: Translation3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                rotation: None,
            },
            MarkerDefinition {
                id: 2,
                translation: Translation3 {
                    x: 1.0,
                    y: 0.0,
                    z: 0.0,
                },
                rotation: None,
            },
            MarkerDefinition {
                id: 3,
                translation: Translation3 {
                    x: 1.0,
                    y: 1.0,
                    z: 0.0,
                },
                rotation: None,
            },
            MarkerDefinition {
                id: 4,
                translation: Translation3 {
                    x: 0.0,
                    y: 1.0,
                    z: 0.0,
                },
                rotation: None,
            },
        ],
    };
    let calibration = CameraCalibration {
        intrinsics: CameraIntrinsics::new(100.0, 100.0, 10.0, 20.0),
        distortion: DistortionCoefficients::default(),
        undistort_iters: 5,
        lens_model: LensModel::Pinhole,
    };
    let observations = [
        MarkerObservation::new(1).with_pixel(PixelCoordinate { u: 10.0, v: 20.0 }),
        MarkerObservation::new(2).with_pixel(PixelCoordinate { u: 60.0, v: 20.0 }),
        MarkerObservation::new(3).with_pixel(PixelCoordinate { u: 60.0, v: 70.0 }),
        MarkerObservation::new(4).with_pixel(PixelCoordinate { u: 10.0, v: 70.0 }),
    ];

    let pose = map
        .estimate_pose(&observations, PoseEstimationMethod::Pnp { calibration })
        .expect("pnp pose");

    assert_close(pose.translation.x, 0.0);
    assert_close(pose.translation.y, 0.0);
    assert_close(pose.translation.z, 2.0);
    assert_close(pose.rotation.roll, 0.0);
    assert_close(pose.rotation.pitch, 0.0);
    assert_close(pose.rotation.yaw, 0.0);
}

#[test]
fn planar_pnp_refinement_returns_pose_and_reprojection_error() {
    let pairs = [
        CalibrationPointPair {
            object: Point2 { x: 0.0, y: 0.0 },
            image: Point2 { x: 0.0, y: 0.0 },
        },
        CalibrationPointPair {
            object: Point2 { x: 1.0, y: 0.0 },
            image: Point2 { x: 0.5, y: 0.0 },
        },
        CalibrationPointPair {
            object: Point2 { x: 1.0, y: 1.0 },
            image: Point2 { x: 0.5, y: 0.5 },
        },
        CalibrationPointPair {
            object: Point2 { x: 0.0, y: 1.0 },
            image: Point2 { x: 0.0, y: 0.5 },
        },
        CalibrationPointPair {
            object: Point2 { x: 0.5, y: 0.5 },
            image: Point2 { x: 0.25, y: 0.25 },
        },
    ];

    let result = estimate_planar_pnp(
        &pairs,
        PlanarPnpConfig {
            refinement_iterations: 4,
        },
    )
    .expect("pnp");

    assert_eq!(result.inliers, vec![0, 1, 2, 3, 4]);
    assert!(result.mean_error < 1e-9);
    assert_close(result.pose.translation.x, 0.0);
    assert_close(result.pose.translation.y, 0.0);
    assert_close(result.pose.translation.z, 2.0);
}

#[test]
fn planar_pnp_ransac_rejects_outlier_pair() {
    let pairs = [
        CalibrationPointPair {
            object: Point2 { x: 0.0, y: 0.0 },
            image: Point2 { x: 0.0, y: 0.0 },
        },
        CalibrationPointPair {
            object: Point2 { x: 1.0, y: 0.0 },
            image: Point2 { x: 0.5, y: 0.0 },
        },
        CalibrationPointPair {
            object: Point2 { x: 1.0, y: 1.0 },
            image: Point2 { x: 0.5, y: 0.5 },
        },
        CalibrationPointPair {
            object: Point2 { x: 0.0, y: 1.0 },
            image: Point2 { x: 0.0, y: 0.5 },
        },
        CalibrationPointPair {
            object: Point2 { x: 0.5, y: 0.5 },
            image: Point2 { x: 0.25, y: 0.25 },
        },
        CalibrationPointPair {
            object: Point2 { x: 2.0, y: 2.0 },
            image: Point2 { x: -4.0, y: 9.0 },
        },
    ];

    let result = estimate_planar_pnp_ransac(
        &pairs,
        PlanarPnpRansacConfig {
            reprojection_threshold: 0.001,
            max_iterations: 32,
            min_inliers: 5,
            refinement_iterations: 4,
        },
    )
    .expect("pnp ransac");

    assert_eq!(result.inliers, vec![0, 1, 2, 3, 4]);
    assert!(result.mean_error < 1e-9);
    assert_close(result.pose.translation.z, 2.0);
}

#[test]
fn frame_undistort_contract_is_destination_required() {
    let src = 1u32;
    let mut dst = 2u32;
    let args = FrameUndistortArgs {
        src: &src,
        dst: &mut dst,
        calibration: CameraCalibration {
            intrinsics: CameraIntrinsics::new(1.0, 1.0, 0.0, 0.0),
            distortion: DistortionCoefficients::default(),
            undistort_iters: 5,
            lens_model: LensModel::Pinhole,
        },
        interpolation: FrameUndistortInterpolation::Linear,
    };

    assert!(matches!(
        args.interpolation,
        FrameUndistortInterpolation::Linear
    ));
}

#[test]
fn baseline_camera_model_reports_batch_projection_maps_and_jacobians() {
    let calibration = CameraCalibration {
        intrinsics: CameraIntrinsics::new(100.0, 100.0, 10.0, 20.0),
        distortion: DistortionCoefficients {
            k1: 0.01,
            k4: 0.001,
            p1: 0.001,
            p2: 0.002,
            ..DistortionCoefficients::default()
        },
        undistort_iters: 5,
        lens_model: LensModel::Pinhole,
    };
    let points = [
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
    ];

    let coverage = brown_conrady_model_coverage();
    let projected = project_camera_points(&points, calibration);
    let jacobian = projection_jacobian_numeric(points[0], calibration, 1e-6).expect("jacobian");
    let map = generate_undistort_map(2, 2, calibration).expect("map");
    let undistorted = undistort_points_iter(
        &[Point2 { x: 0.1, y: 0.2 }],
        calibration.distortion,
        calibration.lens_model,
        calibration.undistort_iters,
    );

    assert!(coverage.brown_conrady_radial);
    assert!(coverage.brown_conrady_tangential);
    assert!(coverage.rational_radial);
    assert!(projected[0].is_some());
    assert!(projected[1].is_none());
    assert!(jacobian.du_d_point[0] > 90.0);
    assert_eq!(map.points.len(), 4);
    assert_eq!(undistorted.len(), 1);
}

#[test]
fn baseline_calibration_reports_and_handoff_boundaries_are_defined() {
    let calibration = CameraCalibration {
        intrinsics: CameraIntrinsics::new(10.0, 10.0, 0.0, 0.0),
        distortion: DistortionCoefficients::default(),
        undistort_iters: 3,
        lens_model: LensModel::Pinhole,
    };
    let view = CalibrationView::new(vec![CalibrationPointPair {
        object: Point2 { x: 0.0, y: 0.0 },
        image: Point2 { x: 0.0, y: 0.0 },
    }]);

    let report = CalibrationOutputReport::new(
        calibration,
        &[view],
        &[Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        }],
        &[PixelCoordinate { u: 0.0, v: 0.0 }],
    );
    let plan = camera_calibration_solve_plan();
    let boundaries = charuco_handoff_boundaries();

    assert_eq!(report.schema_version, 1);
    assert_eq!(report.views, 1);
    assert_eq!(report.total_points, 1);
    assert!(plan.owns_intrinsics_solve);
    assert_eq!(
        boundaries,
        [
            CharucoHandoffBoundary::DetectorProducesCornersAndIds,
            CharucoHandoffBoundary::ArucoOwnsMarkerDecode,
            CharucoHandoffBoundary::CalibrationOwnsBoardGeometryAndPose,
        ]
    );
}

#[test]
fn solve_camera_calibration_estimates_planar_affine_intrinsics() {
    let view = CalibrationView::new(vec![
        CalibrationPointPair {
            object: Point2 { x: 0.0, y: 0.0 },
            image: Point2 { x: 320.0, y: 240.0 },
        },
        CalibrationPointPair {
            object: Point2 { x: 1.0, y: 0.0 },
            image: Point2 { x: 420.0, y: 240.0 },
        },
        CalibrationPointPair {
            object: Point2 { x: 0.0, y: 1.0 },
            image: Point2 { x: 320.0, y: 360.0 },
        },
        CalibrationPointPair {
            object: Point2 { x: 1.0, y: 1.0 },
            image: Point2 { x: 420.0, y: 360.0 },
        },
    ]);

    let result = solve_camera_calibration(
        &[view],
        CameraCalibrationSolveConfig {
            estimate_skew: false,
            ..CameraCalibrationSolveConfig::default()
        },
    )
    .expect("solve");

    assert_close(result.calibration.intrinsics.fx, 100.0);
    assert_close(result.calibration.intrinsics.fy, 120.0);
    assert_close(result.calibration.intrinsics.cx, 320.0);
    assert_close(result.calibration.intrinsics.cy, 240.0);
    assert_close(result.calibration.intrinsics.skew, 0.0);
    assert!(result.diagnostics.converged);
    assert_eq!(result.report.views, 1);
    assert_eq!(result.report.total_points, 4);
}

#[test]
fn solve_camera_calibration_rejects_underconstrained_views() {
    let err = solve_camera_calibration(&[], CameraCalibrationSolveConfig::default())
        .expect_err("missing views");

    assert_eq!(
        err,
        CalibrationSolveError::InsufficientViews {
            required: 1,
            provided: 0,
        }
    );
}

#[test]
fn baseline_homography_pose_and_solver_helpers_are_available() {
    let pairs = [
        CalibrationPointPair {
            object: Point2 { x: 0.0, y: 0.0 },
            image: Point2 { x: 10.0, y: 20.0 },
        },
        CalibrationPointPair {
            object: Point2 { x: 1.0, y: 0.0 },
            image: Point2 { x: 12.0, y: 20.0 },
        },
        CalibrationPointPair {
            object: Point2 { x: 1.0, y: 1.0 },
            image: Point2 { x: 12.0, y: 23.0 },
        },
        CalibrationPointPair {
            object: Point2 { x: 0.0, y: 1.0 },
            image: Point2 { x: 10.0, y: 23.0 },
        },
    ];
    let audit = audit_homography_degeneracy(&pairs);
    let h = estimate_homography_normalized(&pairs).expect("normalized dlt");
    let decomposition = decompose_homography(h).expect("decompose");
    let pnp = estimate_planar_pnp(&pairs, PlanarPnpConfig::default()).expect("pnp");
    let quality = pose_quality_report(&pnp);

    assert!(!audit.is_degenerate);
    assert!(audit.object_area > 0.0);
    assert!(decomposition.plane_normal.z > 0.0);
    assert!(pnp_method_decisions().contains(&PnpMethodDecision::PlanarHomography));
    assert_eq!(quality.inliers, 4);
    assert_eq!(quality.covariance_diag.len(), 6);
}

#[test]
fn baseline_quaternion_se3_and_robust_diagnostics_are_available() {
    let matrix = rodrigues_to_matrix(RodriguesVector {
        x: 0.0,
        y: 0.0,
        z: std::f64::consts::FRAC_PI_2,
    });
    let q = quaternion_from_rotation_matrix(matrix);
    let round_trip = rotation_matrix_from_quaternion(q);
    let transform = Se3Transform {
        rotation: matrix,
        translation: Translation3 {
            x: 1.0,
            y: 2.0,
            z: 3.0,
        },
    };
    let identity = se3_compose(transform, se3_inverse(transform));
    let diagnostics = residual_solver_diagnostics(10.0, 2.0, 4);

    assert_close(round_trip.m[0][0], matrix.m[0][0]);
    assert_close(identity.translation.x, 0.0);
    assert_close(identity.translation.y, 0.0);
    assert_close(identity.translation.z, 0.0);
    assert_close(
        robust_loss_weight(4.0, RobustLoss::Huber { delta: 2.0 }),
        0.5,
    );
    assert_close(robust_loss_weight(2.0, RobustLoss::Cauchy { c: 2.0 }), 0.5);
    assert!(diagnostics.converged);
}

#[test]
fn baseline_stereo_and_multicamera_boundaries_are_available() {
    let calibration = CameraCalibration {
        intrinsics: CameraIntrinsics::new(100.0, 100.0, 10.0, 20.0),
        distortion: DistortionCoefficients::default(),
        undistort_iters: 5,
        lens_model: LensModel::Pinhole,
    };
    let extrinsics = camera_to_camera_extrinsics(Translation3 {
        x: 0.2,
        y: 0.0,
        z: 0.0,
    });
    let model = StereoCameraModel::new(calibration, calibration, extrinsics);
    let fundamental = estimate_fundamental_translation_only(&model);
    let line = epipolar_line(fundamental, PixelCoordinate { u: 1.0, v: 2.0 });
    let rectify_maps = generate_stereo_rectify_maps(2, 2, &model).expect("rectify maps");
    let plan = stereo_solve_plan();
    let multi = multi_camera_calibration_plan();

    assert_eq!(
        default_stereo_camera_model(calibration, calibration).right_from_left,
        se3_identity()
    );
    assert_eq!(disparity_to_depth(100.0, 0.2, 10.0), Some(2.0));
    assert_eq!(
        rectify_identity_points(&[Point2 { x: 1.0, y: 2.0 }]).len(),
        1
    );
    assert_eq!(rectify_maps.0.points.len(), 4);
    assert_eq!(rectify_maps.1.points.len(), 4);
    assert_eq!(line[1], -0.2);
    assert!(plan.estimate_fundamental);
    assert!(multi.owns_camera_to_camera_extrinsics);
    assert!(multi.hand_eye_deferred);
}
