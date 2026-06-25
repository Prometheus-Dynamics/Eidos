use super::*;

#[test]
fn box_blur_rejects_non_luma_destination() {
    let src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .build()
    .expect("src");
    let mut dst = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 2,
            height: 1,
        })
        .format(FixtureFormat::Bgr3)
        .build()
        .expect("dst"),
    );

    let err = BoxBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect_err("non-luma destination should fail");

    assert!(matches!(err, EidosError::InvalidRasterRole { .. }));
}

#[test]
fn box_blur_returns_typed_errors_for_unsupported_sources() {
    let compressed = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .format(FixtureFormat::Mjpg)
    .build()
    .expect("compressed");
    let mut dst = luma_dst(2, 2, 0);

    let err = BoxBlur::new(BlurConfig {
        radius: 0,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: &compressed,
        dst: &mut dst,
    })
    .expect_err("compressed source should fail");

    assert!(matches!(
        err,
        EidosError::FrameNotReadable { .. } | EidosError::UnsupportedFormat { .. }
    ));
}

#[test]
fn sobel_edges_writes_edge_frame_without_touching_padding() {
    let src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("src");
    let mut dst = edge_dst(4, 2, 2);

    let mut sobel = SobelEdges::new();
    sobel
        .apply(EdgeArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("sobel");
    assert_eq!(
        sobel.retained_capacity_bytes(),
        sobel.scratch_capacity_bytes()
    );

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..4], &[1, 2, 2, 1]);
    assert_eq!(&plane.data()[4..6], &[0xA5, 0xA5]);
    assert_eq!(&plane.data()[6..10], &[1, 2, 2, 1]);
}

#[test]
fn sobel_edges_reads_packed_bgr_luma() {
    let src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("src");
    let mut dst = edge_dst(3, 1, 0);

    SobelEdges::new()
        .apply(EdgeArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("sobel");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..3], &[3, 6, 3]);
}

#[test]
fn convolution_applies_static_kernel_to_luma_rows() {
    static SHARPEN: [i16; 9] = [0, -1, 0, -1, 5, -1, 0, -1, 0];
    let src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("src");
    let mut dst = luma_dst(3, 1, 0);

    let mut op = ConvolveLuma::new(ConvolutionConfig {
        kernel: &SHARPEN,
        width: 3,
        height: 3,
        divisor: 1,
        offset: 0,
        border: BorderMode::Clamp,
        normalization: KernelNormalization::None,
    });
    op.apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("convolve");
    assert_eq!(op.retained_capacity_bytes(), op.scratch_capacity_bytes());

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..3], &[0, 1, 3]);
}

#[test]
fn f32_convolution_plan_applies_owned_kernel_anchor_and_border() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[10, 20, 40]));
    let mut dst = luma_dst(3, 1, 1);
    let plan = F32KernelPlan::new(F32KernelConfig {
        kernel: vec![1.0, 1.0, 1.0],
        width: 3,
        height: 1,
        anchor_x: 1,
        anchor_y: 0,
        scale: 1.0 / 3.0,
        offset: 0.0,
        border: BorderMode::Clamp,
    })
    .expect("plan");

    let mut op = ConvolveLumaF32::new(plan);
    op.apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("f32 convolve");
    assert_eq!(op.retained_capacity_bytes(), op.scratch_capacity_bytes());

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..3], &[13, 23, 33]);
    assert_eq!(&plane.data()[3..4], &[0xA5]);
}

#[test]
fn laplacian_edge_config_writes_edges() {
    let src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("src");
    let mut dst = edge_dst(3, 1, 0);

    EdgeLuma::new(EdgeConfig::laplacian())
        .apply(EdgeArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("laplacian");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..3], &[1, 0, 1]);
}

#[test]
fn roberts_edge_config_writes_diagonal_gradient() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 0 {
                row.data().copy_from_slice(&[10, 20]);
            } else {
                row.data().copy_from_slice(&[30, 60]);
            }
        });
    let mut dst = edge_dst(2, 2, 1);

    EdgeLuma::new(EdgeConfig::roberts())
        .apply(EdgeArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("roberts");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..2], &[60, 80]);
    assert_eq!(&plane.data()[2..3], &[0xA5]);
}

#[test]
fn named_edge_kernels_match_full_frame_oracles() {
    let source = [
        3, 17, 29, 43, 61, 71, 83, 97, 109, 127, 139, 149, 163, 181, 193, 211, 223, 227, 239, 251,
    ];
    let src = luma_src(5, 4, 2, &source);

    for config in [
        EdgeConfig::sobel(),
        EdgeConfig::scharr(),
        EdgeConfig::prewitt(),
        EdgeConfig::laplacian(),
        EdgeConfig::roberts(),
    ] {
        let mut dst = edge_dst(5, 4, 3);
        EdgeLuma::new(config)
            .apply(EdgeArgs {
                src: &src,
                dst: &mut dst,
            })
            .expect("edge luma");

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), 5, 4),
            edge_kernel_oracle(&source, 5, 4, config.kernel),
            "kernel {:?}",
            config.kernel
        );
    }
}

#[test]
fn named_edge_kernels_match_one_column_oracles_without_touching_padding() {
    let source = [9, 80, 12, 200, 33];
    let src = luma_src(1, 5, 2, &source);

    for config in [
        EdgeConfig::sobel(),
        EdgeConfig::scharr(),
        EdgeConfig::prewitt(),
        EdgeConfig::laplacian(),
        EdgeConfig::roberts(),
    ] {
        let mut dst = edge_dst(1, 5, 3);
        EdgeLuma::new(config)
            .apply(EdgeArgs {
                src: &src,
                dst: &mut dst,
            })
            .expect("one-column edge luma");

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), 1, 5),
            edge_kernel_oracle(&source, 1, 5, config.kernel),
            "kernel {:?}",
            config.kernel
        );

        let plane = dst.as_frame().planes().pop().expect("dst plane");
        let stride = plane.stride();
        for y in 0..5 {
            assert_eq!(
                &plane.data()[y * stride + 1..y * stride + stride],
                &[0xA5; 3],
                "kernel {:?} row {y} padding",
                config.kernel
            );
        }
    }
}

#[test]
fn dog_log_and_non_max_suppression_write_edge_primitives() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 5,
        height: 1,
    })
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[0, 0, 255, 0, 0]));
    let mut dog = luma_dst(5, 1, 0);
    let mut log = edge_dst(5, 1, 0);

    DifferenceOfGaussians::new(DifferenceOfGaussiansConfig {
        small_radius: 0,
        large_radius: 1,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dog,
    })
    .expect("dog");
    LaplacianOfGaussian::new(LaplacianOfGaussianConfig {
        radius: 1,
        border: BorderMode::Clamp,
    })
    .apply(EdgeArgs {
        src: &src,
        dst: &mut log,
    })
    .expect("log");

    assert!(
        dog.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data()[2]
            > 0
    );
    assert!(
        log.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data()[2]
            > 0
    );

    let mut magnitude = edge_dst(5, 1, 0);
    magnitude
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("mag rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[0, 20, 50, 20, 0]));
    let mut orientation = luma_dst(5, 1, 0);
    orientation
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("ori rows")
        .for_each_row_mut(|_, mut row| row.data().fill(0));
    let mut nms = edge_dst(5, 1, 0);

    NonMaxSuppression::new(NonMaxSuppressionConfig { threshold: 10 })
        .apply(EdgeToEdgeArgs {
            magnitude: &magnitude,
            orientation: &orientation,
            dst: &mut nms,
        })
        .expect("nms");

    assert_eq!(
        nms.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[0, 0, 50, 0, 0]
    );
}

#[test]
fn dog_metrics_report_path_io_scratch_and_stage_breakdown() {
    let src = luma_src(5, 1, 0, &[0, 0, 255, 0, 0]);
    let mut dst = luma_dst(5, 1, 0);
    let mut dog = DifferenceOfGaussians::new(DifferenceOfGaussiansConfig {
        small_radius: 0,
        large_radius: 1,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Detailed);

    dog.apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("dog");

    let metrics = dog.metrics();
    assert_eq!(
        metrics.operation_id,
        eidos_core::CvOperationId::FilterDifferenceOfGaussians
    );
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.input_format, Some(FourCc::R8));
    assert_eq!(metrics.output_format, Some(FourCc::R8));
    assert_eq!(metrics.counters.input_pixels_read, 5);
    assert_eq!(metrics.counters.output_pixels_written, 5);
    assert_eq!(metrics.counters.input_bytes_read, 5);
    assert_eq!(metrics.counters.output_bytes_written, 5);
    assert_eq!(
        metrics.counters.scratch_high_water_bytes,
        dog.scratch_capacity_bytes()
    );
    assert_eq!(dog.retained_capacity_bytes(), dog.scratch_capacity_bytes());
    assert_eq!(metrics.events[0].kind, CvEventKind::SelectedNativePath);
    assert_eq!(
        metrics
            .stage_timings
            .iter()
            .map(|stage| stage.stage_id)
            .collect::<Vec<_>>(),
        vec![1, 2, 3, 4, 5]
    );
}

#[test]
fn dog_rejects_derived_luma_when_native_path_required() {
    let src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("src");
    let mut dst = luma_dst(2, 1, 0);
    let mut dog = DifferenceOfGaussians::new(DifferenceOfGaussiansConfig {
        small_radius: 0,
        large_radius: 1,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Summary)
    .with_path_policy(CvPathPolicy::RequireNative);

    assert!(matches!(
        dog.apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        }),
        Err(EidosError::OperationFailed { .. })
    ));
    assert_eq!(dog.metrics().selected_path, CvPathKind::Unsupported);
    assert_eq!(dog.metrics().counters.fallback_paths, 1);
    assert_eq!(
        dog.metrics().events[0].kind,
        CvEventKind::PathRejectedByPolicy
    );
}

#[test]
fn log_metrics_report_path_io_scratch_and_stage_breakdown() {
    let src = luma_src(5, 1, 0, &[0, 0, 255, 0, 0]);
    let mut dst = edge_dst(5, 1, 0);
    let mut log = LaplacianOfGaussian::new(LaplacianOfGaussianConfig {
        radius: 2,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Detailed);

    log.apply(EdgeArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("log");

    let metrics = log.metrics();
    assert_eq!(
        metrics.operation_id,
        eidos_core::CvOperationId::FilterLaplacianOfGaussian
    );
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.input_format, Some(FourCc::R8));
    assert_eq!(metrics.output_format, Some(FourCc::R8));
    assert_eq!(metrics.counters.input_pixels_read, 5);
    assert_eq!(metrics.counters.output_pixels_written, 5);
    assert_eq!(metrics.counters.input_bytes_read, 5);
    assert_eq!(metrics.counters.output_bytes_written, 5);
    assert_eq!(
        metrics.counters.scratch_high_water_bytes,
        log.scratch_capacity_bytes()
    );
    assert_eq!(log.retained_capacity_bytes(), log.scratch_capacity_bytes());
    assert_eq!(metrics.events[0].kind, CvEventKind::SelectedNativePath);
    assert_eq!(
        metrics
            .stage_timings
            .iter()
            .map(|stage| stage.stage_id)
            .collect::<Vec<_>>(),
        vec![1, 2, 3]
    );
}

#[test]
fn log_rejects_derived_luma_when_native_path_required() {
    let src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("src");
    let mut dst = edge_dst(2, 1, 0);
    let mut log = LaplacianOfGaussian::new(LaplacianOfGaussianConfig {
        radius: 1,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Summary)
    .with_path_policy(CvPathPolicy::RequireNative);

    assert!(matches!(
        log.apply(EdgeArgs {
            src: &src,
            dst: &mut dst,
        }),
        Err(EidosError::OperationFailed { .. })
    ));
    assert_eq!(log.metrics().selected_path, CvPathKind::Unsupported);
    assert_eq!(log.metrics().counters.fallback_paths, 1);
    assert_eq!(
        log.metrics().events[0].kind,
        CvEventKind::PathRejectedByPolicy
    );
}
