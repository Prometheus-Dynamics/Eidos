use super::*;

fn assert_close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9, "{a} != {b}");
}

#[test]
fn estimates_homography_from_four_point_pairs() {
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

    let h = estimate_homography(&pairs).expect("homography");
    let mapped = apply_homography(h, Point2 { x: 0.5, y: 0.5 }).expect("mapped");

    assert_close(mapped.x, 11.0);
    assert_close(mapped.y, 21.5);
}

#[test]
fn estimates_homography_from_more_than_four_point_pairs() {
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
        CalibrationPointPair {
            object: Point2 { x: 0.5, y: 0.5 },
            image: Point2 { x: 11.0, y: 21.5 },
        },
    ];

    let h = estimate_homography(&pairs).expect("homography");
    let mapped = apply_homography(h, Point2 { x: 0.25, y: 0.75 }).expect("mapped");

    assert!((mapped.x - 10.5).abs() < 1e-7);
    assert!((mapped.y - 22.25).abs() < 1e-7);
}

#[test]
fn homography_degeneracy_audit_rejects_underconstrained_and_collinear_pairs() {
    let too_few = [
        CalibrationPointPair {
            object: Point2 { x: 0.0, y: 0.0 },
            image: Point2 { x: 10.0, y: 20.0 },
        },
        CalibrationPointPair {
            object: Point2 { x: 1.0, y: 0.0 },
            image: Point2 { x: 12.0, y: 20.0 },
        },
        CalibrationPointPair {
            object: Point2 { x: 2.0, y: 0.0 },
            image: Point2 { x: 14.0, y: 20.0 },
        },
    ];
    let too_few_report = audit_homography_degeneracy(&too_few);
    assert_eq!(
        too_few_report,
        HomographyDegeneracyReport {
            point_count: 3,
            has_enough_points: false,
            object_area: 0.0,
            image_area: 0.0,
            is_degenerate: true,
        }
    );
    assert_eq!(estimate_homography_normalized(&too_few), None);
    assert_eq!(
        estimate_homography_ransac(&too_few, HomographyRansacConfig::default()),
        None
    );

    let collinear = [
        CalibrationPointPair {
            object: Point2 { x: 0.0, y: 0.0 },
            image: Point2 { x: 10.0, y: 20.0 },
        },
        CalibrationPointPair {
            object: Point2 { x: 1.0, y: 0.0 },
            image: Point2 { x: 12.0, y: 20.0 },
        },
        CalibrationPointPair {
            object: Point2 { x: 2.0, y: 0.0 },
            image: Point2 { x: 14.0, y: 20.0 },
        },
        CalibrationPointPair {
            object: Point2 { x: 3.0, y: 0.0 },
            image: Point2 { x: 16.0, y: 20.0 },
        },
    ];
    let collinear_report = audit_homography_degeneracy(&collinear);
    assert!(collinear_report.has_enough_points);
    assert_eq!(collinear_report.object_area, 0.0);
    assert_eq!(collinear_report.image_area, 0.0);
    assert!(collinear_report.is_degenerate);
    assert_eq!(estimate_homography_normalized(&collinear), None);
}

#[test]
fn apply_homography_and_decompose_reject_non_finite_degenerate_cases() {
    let zero_w = Homography3 {
        m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 0.0]],
    };
    assert_eq!(apply_homography(zero_w, Point2 { x: 1.0, y: 2.0 }), None);

    let non_finite = Homography3 {
        m: [[1.0, 0.0, f64::INFINITY], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
    };
    assert_eq!(decompose_homography(non_finite), None);
}

#[test]
fn ransac_homography_rejects_outlier_pair() {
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
        CalibrationPointPair {
            object: Point2 { x: 0.5, y: 0.5 },
            image: Point2 { x: 11.0, y: 21.5 },
        },
        CalibrationPointPair {
            object: Point2 { x: 2.0, y: 2.0 },
            image: Point2 {
                x: -100.0,
                y: 300.0,
            },
        },
    ];

    let result = estimate_homography_ransac(
        &pairs,
        HomographyRansacConfig {
            reprojection_threshold: 0.01,
            max_iterations: 32,
            min_inliers: 5,
        },
    )
    .expect("ransac");

    assert_eq!(result.inliers, vec![0, 1, 2, 3, 4]);
    assert!(result.mean_error < 1e-7);
    let mapped = apply_homography(result.homography, Point2 { x: 0.5, y: 0.5 }).expect("mapped");
    assert!((mapped.x - 11.0).abs() < 1e-7);
    assert!((mapped.y - 21.5).abs() < 1e-7);
}

#[test]
fn rodrigues_round_trips_axis_angle_vector() {
    let vector = RodriguesVector {
        x: 0.0,
        y: 0.0,
        z: std::f64::consts::FRAC_PI_2,
    };

    let matrix = rodrigues_to_matrix(vector);
    let round_trip = matrix_to_rodrigues(matrix);

    assert_close(matrix.m[0][0], 0.0);
    assert_close(matrix.m[1][0], 1.0);
    assert_close(round_trip.x, vector.x);
    assert_close(round_trip.y, vector.y);
    assert_close(round_trip.z, vector.z);
}

#[test]
fn rodrigues_handles_identity_and_small_angle_vectors() {
    let identity = rodrigues_to_matrix(RodriguesVector {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    });
    assert_close(identity.m[0][0], 1.0);
    assert_close(identity.m[1][1], 1.0);
    assert_close(identity.m[2][2], 1.0);
    assert_eq!(
        matrix_to_rodrigues(identity),
        RodriguesVector {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
    );

    let small = RodriguesVector {
        x: 1.0e-6,
        y: -2.0e-6,
        z: 3.0e-6,
    };
    let round_trip = matrix_to_rodrigues(rodrigues_to_matrix(small));
    assert!((round_trip.x - small.x).abs() < 1.0e-12);
    assert!((round_trip.y - small.y).abs() < 1.0e-12);
    assert!((round_trip.z - small.z).abs() < 1.0e-12);
}

#[test]
fn residual_helper_returns_per_point_errors() {
    let calibration = CameraCalibration {
        intrinsics: CameraIntrinsics::new(100.0, 100.0, 10.0, 20.0),
        distortion: DistortionCoefficients::default(),
        undistort_iters: 5,
        lens_model: LensModel::Pinhole,
    };
    let object_points = [Point3 {
        x: 1.0,
        y: 2.0,
        z: 1.0,
    }];
    let image_points = [PixelCoordinate { u: 111.0, v: 219.0 }];

    let residuals = reprojection_residuals(&object_points, &image_points, calibration);

    assert_eq!(residuals.residuals, vec![(-1.0, 1.0)]);
    assert_close(residuals.rms, 2.0f64.sqrt());
}

#[test]
fn fixed_intrinsics_solver_reuses_owned_residual_scratch() {
    let calibration = CameraCalibration {
        intrinsics: CameraIntrinsics::new(100.0, 100.0, 10.0, 20.0),
        distortion: DistortionCoefficients::default(),
        undistort_iters: 5,
        lens_model: LensModel::Pinhole,
    };
    let object_points = [
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 1.0,
        },
        Point3 {
            x: 0.0,
            y: 1.0,
            z: 1.0,
        },
        Point3 {
            x: 1.0,
            y: 1.0,
            z: 1.0,
        },
    ];
    let image_points = [
        PixelCoordinate { u: 10.0, v: 20.0 },
        PixelCoordinate { u: 110.0, v: 20.0 },
        PixelCoordinate { u: 10.0, v: 120.0 },
        PixelCoordinate { u: 111.0, v: 119.0 },
    ];
    let mut solver = FixedIntrinsicsSolver::new();

    let residuals = solver
        .evaluate(&object_points, &image_points, calibration)
        .expect("residuals");

    assert_eq!(residuals.residuals.len(), 4);
    assert_eq!(solver.residuals().residuals.len(), 4);
}

#[test]
fn fixed_intrinsics_solver_returns_structured_failure_detail() {
    let calibration = CameraCalibration {
        intrinsics: CameraIntrinsics::new(1.0, 1.0, 0.0, 0.0),
        distortion: DistortionCoefficients::default(),
        undistort_iters: 5,
        lens_model: LensModel::Pinhole,
    };
    let mut solver = FixedIntrinsicsSolver::new();
    let err = solver
        .evaluate(&[], &[], calibration)
        .expect_err("too few points should fail");

    assert_eq!(
        err,
        CalibrationSolveError::InsufficientPoints {
            required: 4,
            provided: 0,
        }
    );
}

#[test]
fn calibration_eval_report_keeps_json_ready_shape() {
    let calibration = CameraCalibration {
        intrinsics: CameraIntrinsics::new(1.0, 1.0, 0.0, 0.0),
        distortion: DistortionCoefficients::default(),
        undistort_iters: 5,
        lens_model: LensModel::Pinhole,
    };
    let report = CalibrationEvalReport::new(
        calibration,
        &[Point3 {
            x: 1.0,
            y: 1.0,
            z: 1.0,
        }],
        &[PixelCoordinate { u: 1.0, v: 1.0 }],
    );

    assert_eq!(report.object_points, 1);
    assert_eq!(report.image_points, 1);
    assert_eq!(report.residuals.rms, 0.0);
}

#[test]
fn checkerboard_pattern_generates_planar_object_points() {
    let pattern = CheckerboardPattern::new(3, 2, 0.025);

    let points_2d = pattern.object_points_2d().expect("2d points");
    let points_3d = pattern.object_points_3d().expect("3d points");

    assert_eq!(pattern.point_count(), 6);
    assert_eq!(points_2d[0], Point2 { x: 0.0, y: 0.0 });
    assert_eq!(points_2d[5], Point2 { x: 0.05, y: 0.025 });
    assert_eq!(
        points_3d[5],
        Point3 {
            x: 0.05,
            y: 0.025,
            z: 0.0,
        }
    );
    assert!(
        CheckerboardPattern::new(0, 2, 0.025)
            .object_points_2d()
            .is_none()
    );
    assert!(
        CheckerboardPattern::new(3, 2, 0.0)
            .object_points_2d()
            .is_none()
    );
}

#[test]
fn checkerboard_observation_builds_calibration_view() {
    let pattern = CheckerboardPattern::new(2, 2, 1.0);
    let observation = CheckerboardObservation::new(
        pattern,
        vec![
            PixelCoordinate { u: 10.0, v: 20.0 },
            PixelCoordinate { u: 12.0, v: 20.0 },
            PixelCoordinate { u: 10.0, v: 22.0 },
            PixelCoordinate { u: 12.0, v: 22.0 },
        ],
    );

    let view = observation.calibration_view().expect("view");

    assert!(observation.is_complete());
    assert_eq!(view.len(), 4);
    assert_eq!(view.points[0].object, Point2 { x: 0.0, y: 0.0 });
    assert_eq!(view.points[0].image, Point2 { x: 10.0, y: 20.0 });
    assert_eq!(view.points[3].object, Point2 { x: 1.0, y: 1.0 });
    assert_eq!(view.points[3].image, Point2 { x: 12.0, y: 22.0 });

    let incomplete =
        CheckerboardObservation::new(pattern, vec![PixelCoordinate { u: 1.0, v: 2.0 }]);
    assert!(!incomplete.is_complete());
    assert!(incomplete.calibration_view().is_none());
}

#[test]
fn circle_grid_pattern_generates_symmetric_object_points() {
    let pattern = CircleGridPattern::new(3, 2, 0.5, CircleGridLayout::Symmetric);

    let points_2d = pattern.object_points_2d().expect("2d points");
    let points_3d = pattern.object_points_3d().expect("3d points");

    assert_eq!(pattern.point_count(), 6);
    assert_eq!(points_2d[0], Point2 { x: 0.0, y: 0.0 });
    assert_eq!(points_2d[5], Point2 { x: 1.0, y: 0.5 });
    assert_eq!(
        points_3d[5],
        Point3 {
            x: 1.0,
            y: 0.5,
            z: 0.0,
        }
    );
    assert!(
        CircleGridPattern::new(0, 2, 0.5, CircleGridLayout::Symmetric)
            .object_points_2d()
            .is_none()
    );
    assert!(
        CircleGridPattern::new(3, 2, f64::NAN, CircleGridLayout::Symmetric)
            .object_points_2d()
            .is_none()
    );
}

#[test]
fn circle_grid_pattern_generates_asymmetric_object_points() {
    let pattern = CircleGridPattern::new(3, 2, 0.5, CircleGridLayout::Asymmetric);

    let points = pattern.object_points_2d().expect("points");

    assert_eq!(points[0], Point2 { x: 0.0, y: 0.0 });
    assert_eq!(points[1], Point2 { x: 1.0, y: 0.0 });
    assert_eq!(points[2], Point2 { x: 2.0, y: 0.0 });
    assert_eq!(points[3], Point2 { x: 0.5, y: 0.5 });
    assert_eq!(points[4], Point2 { x: 1.5, y: 0.5 });
    assert_eq!(points[5], Point2 { x: 2.5, y: 0.5 });
}

#[test]
fn circle_grid_observation_builds_calibration_view() {
    let pattern = CircleGridPattern::new(2, 2, 1.0, CircleGridLayout::Asymmetric);
    let observation = CircleGridObservation::new(
        pattern,
        vec![
            PixelCoordinate { u: 10.0, v: 20.0 },
            PixelCoordinate { u: 14.0, v: 20.0 },
            PixelCoordinate { u: 12.0, v: 22.0 },
            PixelCoordinate { u: 16.0, v: 22.0 },
        ],
    );

    let view = observation.calibration_view().expect("view");

    assert!(observation.is_complete());
    assert_eq!(view.len(), 4);
    assert_eq!(view.points[0].object, Point2 { x: 0.0, y: 0.0 });
    assert_eq!(view.points[1].object, Point2 { x: 2.0, y: 0.0 });
    assert_eq!(view.points[2].object, Point2 { x: 1.0, y: 1.0 });
    assert_eq!(view.points[3].image, Point2 { x: 16.0, y: 22.0 });

    let incomplete = CircleGridObservation::new(pattern, vec![PixelCoordinate { u: 1.0, v: 2.0 }]);
    assert!(!incomplete.is_complete());
    assert!(incomplete.calibration_view().is_none());
}

#[test]
fn stereo_calibration_plan_defines_ordered_work() {
    let plan = StereoCalibrationPlan::default();

    assert_eq!(plan.min_views, 2);
    assert!(plan.require_matched_object_points);
    assert_eq!(
        plan.steps,
        vec![
            StereoCalibrationStep::ValidatePairedViews,
            StereoCalibrationStep::EstimatePerViewExtrinsics,
            StereoCalibrationStep::EstimateRelativePose,
            StereoCalibrationStep::RefineStereoBundle,
            StereoCalibrationStep::EstimateFundamentalEssential,
            StereoCalibrationStep::GenerateRectificationMaps,
            StereoCalibrationStep::ValidateTriangulation,
        ]
    );
}

#[test]
fn stereo_observation_pair_requires_matching_target_points() {
    let left = CalibrationView::new(vec![
        CalibrationPointPair {
            object: Point2 { x: 0.0, y: 0.0 },
            image: Point2 { x: 10.0, y: 20.0 },
        },
        CalibrationPointPair {
            object: Point2 { x: 1.0, y: 0.0 },
            image: Point2 { x: 12.0, y: 20.0 },
        },
    ]);
    let right = CalibrationView::new(vec![
        CalibrationPointPair {
            object: Point2 { x: 0.0, y: 0.0 },
            image: Point2 { x: 9.0, y: 20.0 },
        },
        CalibrationPointPair {
            object: Point2 { x: 1.0, y: 0.0 },
            image: Point2 { x: 11.0, y: 20.0 },
        },
    ]);
    let mismatched_right = CalibrationView::new(vec![
        CalibrationPointPair {
            object: Point2 { x: 0.0, y: 0.0 },
            image: Point2 { x: 9.0, y: 20.0 },
        },
        CalibrationPointPair {
            object: Point2 { x: 2.0, y: 0.0 },
            image: Point2 { x: 11.0, y: 20.0 },
        },
    ]);

    let pair = StereoObservationPair::new(left.clone(), right);
    let mismatched_pair = StereoObservationPair::new(left, mismatched_right);

    assert_eq!(pair.len(), 2);
    assert!(pair.has_matching_point_count());
    assert!(pair.has_matching_object_points());
    assert!(pair.is_complete());
    assert!(mismatched_pair.has_matching_point_count());
    assert!(!mismatched_pair.has_matching_object_points());
    assert!(!mismatched_pair.is_complete());
}

#[test]
fn stereo_calibration_problem_validation_checks_views_and_pairs() {
    let calibration = CameraCalibration {
        intrinsics: CameraIntrinsics::new(100.0, 100.0, 10.0, 20.0),
        distortion: DistortionCoefficients::default(),
        undistort_iters: 5,
        lens_model: LensModel::Pinhole,
    };
    let left = CheckerboardObservation::new(
        CheckerboardPattern::new(2, 2, 1.0),
        vec![
            PixelCoordinate { u: 10.0, v: 20.0 },
            PixelCoordinate { u: 12.0, v: 20.0 },
            PixelCoordinate { u: 10.0, v: 22.0 },
            PixelCoordinate { u: 12.0, v: 22.0 },
        ],
    )
    .calibration_view()
    .expect("left view");
    let right = CheckerboardObservation::new(
        CheckerboardPattern::new(2, 2, 1.0),
        vec![
            PixelCoordinate { u: 9.0, v: 20.0 },
            PixelCoordinate { u: 11.0, v: 20.0 },
            PixelCoordinate { u: 9.0, v: 22.0 },
            PixelCoordinate { u: 11.0, v: 22.0 },
        ],
    )
    .calibration_view()
    .expect("right view");
    let pair = StereoObservationPair::new(left.clone(), right);
    let valid = StereoCalibrationProblem::new(calibration, calibration, vec![pair.clone(), pair]);

    assert_eq!(valid.view_count(), 2);
    assert_eq!(valid.point_count(), 8);
    assert!(validate_stereo_calibration_problem(&valid, &StereoCalibrationPlan::default()).is_ok());

    let too_few_views = StereoCalibrationProblem::new(
        calibration,
        calibration,
        vec![StereoObservationPair::new(left.clone(), left.clone())],
    );
    assert_eq!(
        validate_stereo_calibration_problem(&too_few_views, &StereoCalibrationPlan::default()),
        Err(CalibrationSolveError::InsufficientViews {
            required: 2,
            provided: 1,
        })
    );

    let mismatched_counts = StereoCalibrationProblem::new(
        calibration,
        calibration,
        vec![
            StereoObservationPair::new(left.clone(), left.clone()),
            StereoObservationPair::new(
                left.clone(),
                CalibrationView::new(vec![CalibrationPointPair {
                    object: Point2 { x: 0.0, y: 0.0 },
                    image: Point2 { x: 1.0, y: 1.0 },
                }]),
            ),
        ],
    );
    assert_eq!(
        validate_stereo_calibration_problem(&mismatched_counts, &StereoCalibrationPlan::default()),
        Err(CalibrationSolveError::MismatchedStereoViewPoints {
            view_index: 1,
            left_points: 4,
            right_points: 1,
        })
    );

    let mut changed_object_points = left.clone();
    changed_object_points.points[3].object = Point2 { x: 2.0, y: 2.0 };
    let mismatched_objects = StereoCalibrationProblem::new(
        calibration,
        calibration,
        vec![
            StereoObservationPair::new(left.clone(), left.clone()),
            StereoObservationPair::new(left, changed_object_points),
        ],
    );
    assert_eq!(
        validate_stereo_calibration_problem(&mismatched_objects, &StereoCalibrationPlan::default()),
        Err(CalibrationSolveError::MismatchedStereoObjectPoints { view_index: 1 })
    );
}

#[test]
fn projection_matrix_projects_points() {
    let projection = ProjectionMatrix3x4::new([
        [2.0, 0.0, 0.0, 0.0],
        [0.0, 3.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
    ]);

    let projected = projection
        .project(Point3 {
            x: 1.0,
            y: 2.0,
            z: 4.0,
        })
        .expect("projected");

    assert_close(projected.x, 0.5);
    assert_close(projected.y, 1.5);
}

#[test]
fn triangulate_point_recovers_rectified_stereo_point() {
    let left_projection = ProjectionMatrix3x4::new([
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
    ]);
    let right_projection = ProjectionMatrix3x4::new([
        [1.0, 0.0, 0.0, -1.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
    ]);

    let result = triangulate_point(
        left_projection,
        right_projection,
        Point2 { x: 0.25, y: 0.5 },
        Point2 { x: -0.25, y: 0.5 },
    )
    .expect("triangulated");

    assert_close(result.point.x, 0.5);
    assert_close(result.point.y, 1.0);
    assert_close(result.point.z, 2.0);
    assert!(result.mean_reprojection_error < 1e-12);
}

#[test]
fn triangulate_points_recovers_ordered_rectified_stereo_points() {
    let left_projection = ProjectionMatrix3x4::new([
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
    ]);
    let right_projection = ProjectionMatrix3x4::new([
        [1.0, 0.0, 0.0, -1.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
    ]);

    let result = triangulate_points(
        left_projection,
        right_projection,
        &[Point2 { x: 0.25, y: 0.5 }, Point2 { x: -0.25, y: 0.25 }],
        &[Point2 { x: -0.25, y: 0.5 }, Point2 { x: -0.5, y: 0.25 }],
    )
    .expect("triangulated points");

    assert_eq!(result.len(), 2);
    assert_close(result[0].point.x, 0.5);
    assert_close(result[0].point.y, 1.0);
    assert_close(result[0].point.z, 2.0);
    assert_close(result[1].point.x, -1.0);
    assert_close(result[1].point.y, 1.0);
    assert_close(result[1].point.z, 4.0);
    assert!(
        result
            .iter()
            .all(|point| point.mean_reprojection_error < 1e-12)
    );
}

#[test]
fn triangulate_points_validates_pair_count() {
    let projection = ProjectionMatrix3x4::new([
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
    ]);

    assert_eq!(
        triangulate_points(
            projection,
            projection,
            &[Point2 { x: 0.0, y: 0.0 }],
            &[Point2 { x: 0.0, y: 0.0 }, Point2 { x: 1.0, y: 1.0 },],
        ),
        Err(CalibrationSolveError::MismatchedPointCounts {
            object_points: 1,
            image_points: 2,
        })
    );
}

#[test]
fn triangulate_point_rejects_degenerate_projection_pair() {
    let projection = ProjectionMatrix3x4::new([
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
    ]);

    assert_eq!(
        triangulate_point(
            projection,
            projection,
            Point2 { x: 0.0, y: 0.0 },
            Point2 { x: 0.0, y: 0.0 },
        ),
        Err(CalibrationSolveError::DegenerateGeometry)
    );
}

#[cfg(feature = "serde")]
#[test]
fn calibration_eval_report_round_trips_json() {
    let calibration = CameraCalibration {
        intrinsics: CameraIntrinsics::new(1.0, 1.0, 0.0, 0.0),
        distortion: DistortionCoefficients::default(),
        undistort_iters: 5,
        lens_model: LensModel::Pinhole,
    };
    let report = CalibrationEvalReport::new(calibration, &[], &[]);
    let json = report.to_json_string().expect("json");
    let decoded = CalibrationEvalReport::from_json_str(&json).expect("decoded");

    assert_eq!(decoded.calibration, calibration);
}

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
