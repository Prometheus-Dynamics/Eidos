use super::*;
mod tracking;
use eidos_core::EidosError;
use eidos_test_fixtures::{FixtureFormat, FixtureSize, FrameFixture};

#[test]
fn sparse_lucas_kanade_plan_defines_ordered_work() {
    let prev = FrameFixture::new(FixtureSize {
        width: 8,
        height: 6,
    })
    .build()
    .expect("prev");
    let current = FrameFixture::new(FixtureSize {
        width: 8,
        height: 6,
    })
    .build()
    .expect("current");
    let points = [
        MotionPoint { x: 1.5, y: 2.0 },
        MotionPoint { x: 6.0, y: 4.5 },
    ];

    let plan = plan_sparse_lucas_kanade(
        SparseLucasKanadeArgs {
            prev: (&prev).into(),
            current: (&current).into(),
            points: &points,
        },
        SparseLucasKanadeConfig::default(),
    )
    .expect("plan");

    assert_eq!(plan.width, 8);
    assert_eq!(plan.height, 6);
    assert_eq!(plan.point_count, 2);
    assert_eq!(plan.config, SparseLucasKanadeConfig::default());
    assert_eq!(
        plan.steps,
        vec![
            SparseLucasKanadeStep::ValidateInputs,
            SparseLucasKanadeStep::BuildImagePyramids,
            SparseLucasKanadeStep::TrackCoarseToFine,
            SparseLucasKanadeStep::RejectWeakOrDivergedTracks,
            SparseLucasKanadeStep::EmitFlowVectors,
        ]
    );
}

#[test]
fn dense_block_matching_plan_and_flow_magnitude_helpers_are_explicit() {
    let prev = FrameFixture::new(FixtureSize {
        width: 9,
        height: 7,
    })
    .build()
    .expect("prev");
    let current = FrameFixture::new(FixtureSize {
        width: 9,
        height: 7,
    })
    .build()
    .expect("current");

    let plan = plan_dense_block_matching(
        &prev,
        &current,
        DenseBlockMatchingConfig {
            stride: 4,
            ..DenseBlockMatchingConfig::default()
        },
    )
    .expect("dense plan");

    assert_eq!(plan.grid_width, 3);
    assert_eq!(plan.grid_height, 2);
    assert_eq!(
        plan.steps,
        vec![
            DenseBlockMatchingStep::ValidateInputs,
            DenseBlockMatchingStep::BuildSearchGrid,
            DenseBlockMatchingStep::CompareCandidateBlocks,
            DenseBlockMatchingStep::EmitDenseFlowField,
        ]
    );
    assert_eq!(
        pyramidal_flow_boundary(),
        PyramidalFlowBoundary::ComposeSparseAndDensePlans
    );

    let flow = FlowVector {
        start: MotionPoint { x: 1.0, y: 1.0 },
        end: MotionPoint { x: 4.0, y: 5.0 },
        dx: 3.0,
        dy: 4.0,
    };
    let polar = flow_magnitude_orientation(flow);
    assert_eq!(polar.magnitude, 5.0);
    assert!((polar.orientation_radians - 4.0f32.atan2(3.0)).abs() < 1e-6);
}

#[test]
fn flow_plans_accept_one_column_and_one_row_luma_sources() {
    let column_prev = FrameFixture::new(FixtureSize {
        width: 1,
        height: 5,
    })
    .stride_padding(3)
    .build()
    .expect("column prev");
    let column_current = FrameFixture::new(FixtureSize {
        width: 1,
        height: 5,
    })
    .stride_padding(3)
    .build()
    .expect("column current");
    let column_points = [
        MotionPoint { x: 0.0, y: 0.0 },
        MotionPoint { x: 0.0, y: 4.0 },
    ];

    let sparse = plan_sparse_lucas_kanade(
        SparseLucasKanadeArgs {
            prev: (&column_prev).into(),
            current: (&column_current).into(),
            points: &column_points,
        },
        SparseLucasKanadeConfig::default(),
    )
    .expect("one-column sparse plan");
    assert_eq!(sparse.width, 1);
    assert_eq!(sparse.height, 5);
    assert_eq!(sparse.point_count, 2);

    let dense = plan_dense_block_matching(
        &column_prev,
        &column_current,
        DenseBlockMatchingConfig {
            stride: 2,
            ..DenseBlockMatchingConfig::default()
        },
    )
    .expect("one-column dense plan");
    assert_eq!(dense.width, 1);
    assert_eq!(dense.height, 5);
    assert_eq!(dense.grid_width, 1);
    assert_eq!(dense.grid_height, 3);

    let row_prev = FrameFixture::new(FixtureSize {
        width: 5,
        height: 1,
    })
    .stride_padding(2)
    .build()
    .expect("row prev");
    let row_current = FrameFixture::new(FixtureSize {
        width: 5,
        height: 1,
    })
    .stride_padding(2)
    .build()
    .expect("row current");
    let row_points = [
        MotionPoint { x: 0.0, y: 0.0 },
        MotionPoint { x: 4.0, y: 0.0 },
    ];

    let sparse = plan_sparse_lucas_kanade(
        SparseLucasKanadeArgs {
            prev: (&row_prev).into(),
            current: (&row_current).into(),
            points: &row_points,
        },
        SparseLucasKanadeConfig::default(),
    )
    .expect("one-row sparse plan");
    assert_eq!(sparse.width, 5);
    assert_eq!(sparse.height, 1);
    assert_eq!(sparse.point_count, 2);

    let dense = plan_dense_block_matching(
        &row_prev,
        &row_current,
        DenseBlockMatchingConfig {
            stride: 2,
            ..DenseBlockMatchingConfig::default()
        },
    )
    .expect("one-row dense plan");
    assert_eq!(dense.width, 5);
    assert_eq!(dense.height, 1);
    assert_eq!(dense.grid_width, 3);
    assert_eq!(dense.grid_height, 1);
}

#[test]
fn sparse_lucas_kanade_plan_reads_first_class_luma_sources() {
    for format in [
        FixtureFormat::Rgb3,
        FixtureFormat::Bgr3,
        FixtureFormat::Rgba,
        FixtureFormat::Bgra,
        FixtureFormat::Yuyv,
        FixtureFormat::Nv12,
    ] {
        let prev = FrameFixture::new(FixtureSize {
            width: 4,
            height: 4,
        })
        .format(format)
        .build()
        .expect("prev");
        let current = FrameFixture::new(FixtureSize {
            width: 4,
            height: 4,
        })
        .format(format)
        .build()
        .expect("current");
        let points = [MotionPoint { x: 2.0, y: 2.0 }];

        let plan = plan_sparse_lucas_kanade(
            SparseLucasKanadeArgs {
                prev: (&prev).into(),
                current: (&current).into(),
                points: &points,
            },
            SparseLucasKanadeConfig::default(),
        )
        .expect("plan");

        assert_eq!(plan.point_count, 1);
    }
}

#[test]
fn sparse_lucas_kanade_plan_rejects_invalid_config() {
    let prev = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .build()
    .expect("prev");
    let current = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .build()
    .expect("current");
    let points = [MotionPoint { x: 1.0, y: 1.0 }];
    for config in [
        SparseLucasKanadeConfig {
            window_radius: 0,
            ..SparseLucasKanadeConfig::default()
        },
        SparseLucasKanadeConfig {
            pyramid_levels: 0,
            ..SparseLucasKanadeConfig::default()
        },
        SparseLucasKanadeConfig {
            max_iterations: 0,
            ..SparseLucasKanadeConfig::default()
        },
        SparseLucasKanadeConfig {
            epsilon: f32::NAN,
            ..SparseLucasKanadeConfig::default()
        },
        SparseLucasKanadeConfig {
            min_eigenvalue: -1.0,
            ..SparseLucasKanadeConfig::default()
        },
    ] {
        let err = plan_sparse_lucas_kanade(
            SparseLucasKanadeArgs {
                prev: (&prev).into(),
                current: (&current).into(),
                points: &points,
            },
            config,
        )
        .expect_err("invalid config should fail");
        assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
    }
}

#[test]
fn dense_block_matching_plan_rejects_invalid_config() {
    let prev = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .build()
    .expect("prev");
    let current = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .build()
    .expect("current");

    for config in [
        DenseBlockMatchingConfig {
            block_radius: 0,
            ..DenseBlockMatchingConfig::default()
        },
        DenseBlockMatchingConfig {
            search_radius: 0,
            ..DenseBlockMatchingConfig::default()
        },
        DenseBlockMatchingConfig {
            stride: 0,
            ..DenseBlockMatchingConfig::default()
        },
    ] {
        let err = plan_dense_block_matching(&prev, &current, config)
            .expect_err("invalid dense config should fail");
        assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
    }
}

#[test]
fn sparse_lucas_kanade_plan_rejects_bad_points_and_frames() {
    let prev = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .build()
    .expect("prev");
    let current = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .build()
    .expect("current");

    for points in [
        [MotionPoint {
            x: f32::NAN,
            y: 1.0,
        }],
        [MotionPoint { x: 4.0, y: 1.0 }],
        [MotionPoint { x: 1.0, y: -0.1 }],
    ] {
        let err = plan_sparse_lucas_kanade(
            SparseLucasKanadeArgs {
                prev: (&prev).into(),
                current: (&current).into(),
                points: &points,
            },
            SparseLucasKanadeConfig::default(),
        )
        .expect_err("bad point should fail");
        assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
    }

    let current = FrameFixture::new(FixtureSize {
        width: 5,
        height: 4,
    })
    .build()
    .expect("current");
    let points = [MotionPoint { x: 1.0, y: 1.0 }];
    let err = plan_sparse_lucas_kanade(
        SparseLucasKanadeArgs {
            prev: (&prev).into(),
            current: (&current).into(),
            points: &points,
        },
        SparseLucasKanadeConfig::default(),
    )
    .expect_err("mismatched frames should fail");
    assert!(matches!(err, EidosError::IncompatibleFrames { .. }));

    let compressed = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .format(FixtureFormat::Mjpg)
    .build()
    .expect("compressed");
    let current = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .build()
    .expect("current");
    let err = plan_sparse_lucas_kanade(
        SparseLucasKanadeArgs {
            prev: (&compressed).into(),
            current: (&current).into(),
            points: &points,
        },
        SparseLucasKanadeConfig::default(),
    )
    .expect_err("compressed frame should fail");
    assert!(matches!(err, EidosError::FrameNotReadable { .. }));
}
