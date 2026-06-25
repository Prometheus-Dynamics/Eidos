use super::*;

#[test]
fn gaussian_blur_uses_weighted_local_window() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .pattern(FixturePattern::Solid(10))
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 1 {
                row.data()[1] = 100;
            }
        });
    let mut dst = luma_dst(3, 3, 1);
    let mut blur = GaussianBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Clamp,
    });

    blur.apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("gaussian blur");

    assert_eq!(blur.scratch_capacity_pixels(), 0);
    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..3], &[16, 21, 16]);
    assert_eq!(&plane.data()[3..4], &[0xA5]);
    assert_eq!(&plane.data()[4..7], &[21, 33, 21]);
    assert_eq!(&plane.data()[8..11], &[16, 21, 16]);
}

#[test]
fn gaussian_blur_matches_oracle_across_bench_fixture_patterns() {
    let width = 17usize;
    let height = 9usize;
    let size = FixtureSize {
        width: width as u32,
        height: height as u32,
    };
    let patterns = [
        (
            "gradient",
            FixturePattern::SubpixelGradient {
                origin: 17,
                x_step: 3,
                y_step: 5,
            },
        ),
        (
            "random",
            FixturePattern::DeterministicNoise {
                seed: 0xE1D0_2026,
                low: 0,
                high: 255,
            },
        ),
        (
            "sparse",
            FixturePattern::CalibrationGrid {
                rows: 1,
                cols: 2,
                spacing: 5,
                dot_radius: 1,
                foreground: 255,
                background: 0,
            },
        ),
        (
            "dense",
            FixturePattern::Checkerboard {
                tile: 3,
                low: 16,
                high: 240,
            },
        ),
        (
            "equal_rows",
            FixturePattern::SubpixelGradient {
                origin: 31,
                x_step: 0,
                y_step: 7,
            },
        ),
        ("flat", FixturePattern::Solid(127)),
        (
            "camera_frame",
            FixturePattern::HoughLines {
                value: 220,
                background: 24,
            },
        ),
    ];

    for (pattern_name, pattern) in patterns {
        let src = FrameFixture::new(size)
            .stride_padding(2)
            .pattern(pattern)
            .build()
            .expect("src");
        let source = visible_luma_bytes(&src, width, height);
        let expected = gaussian_3x3_clamp_oracle(&source, width, height);
        let mut dst = luma_dst(width as u32, height as u32, 3);

        GaussianBlur::new(BlurConfig {
            radius: 1,
            border: BorderMode::Clamp,
        })
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("gaussian blur");

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), width, height),
            expected,
            "fixture {pattern_name}"
        );
        assert_luma_padding(dst.as_frame(), width, height, 0xA5);
    }
}

#[test]
fn gaussian_blur_reads_packed_bgr_luma() {
    let src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("src");
    let mut dst = luma_dst(2, 1, 1);

    GaussianBlur::new(BlurConfig {
        radius: 0,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("gaussian blur");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..2], &[255, 255]);
    assert_eq!(&plane.data()[2..3], &[0xA5]);
}

#[test]
fn gaussian_blur_metrics_report_path_io_scratch_and_stages() {
    let src = luma_src(3, 3, 1, &[10, 20, 30, 40, 50, 60, 70, 80, 90]);
    let mut dst = luma_dst(3, 3, 1);
    let mut blur = GaussianBlur::new(BlurConfig {
        radius: 2,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Detailed);

    blur.apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("gaussian blur");

    let metrics = blur.metrics();
    assert_eq!(
        metrics.operation_id,
        eidos_core::CvOperationId::FilterGaussianBlur
    );
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.input_format, Some(FourCc::R8));
    assert_eq!(metrics.output_format, Some(FourCc::R8));
    assert_eq!(metrics.counters.input_pixels_read, 9);
    assert_eq!(metrics.counters.output_pixels_written, 9);
    assert_eq!(metrics.counters.input_bytes_read, 9);
    assert_eq!(metrics.counters.output_bytes_written, 9);
    assert_eq!(
        metrics.counters.scratch_high_water_bytes,
        blur.scratch_capacity_bytes()
    );
    assert_eq!(
        blur.retained_capacity_bytes(),
        blur.scratch_capacity_bytes()
    );
    assert_eq!(metrics.events[0].kind, CvEventKind::SelectedNativePath);
    assert_eq!(metrics.stage_timings.len(), 3);
    assert_eq!(metrics.stage_timings[0].stage_id, 1);
    assert_eq!(metrics.stage_timings[1].stage_id, 2);
    assert_eq!(metrics.stage_timings[2].stage_id, 3);
}

#[test]
fn recursive_gaussian_blur_is_named_opt_in_and_smooths_impulses() {
    let src = luma_src(
        5,
        5,
        1,
        &[
            0, 0, 0, 0, 0, //
            0, 0, 0, 0, 0, //
            0, 0, 255, 0, 0, //
            0, 0, 0, 0, 0, //
            0, 0, 0, 0, 0,
        ],
    );
    let mut dst = luma_dst(5, 5, 1);
    let mut blur = RecursiveGaussianBlur::new(RecursiveGaussianConfig {
        sigma: 2.0,
        border: BorderMode::Clamp,
    });

    blur.apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("recursive gaussian");

    let out = visible_luma_bytes(dst.as_frame(), 5, 5);
    assert!(out[12] < 255);
    assert!(out[12] > out[7]);
    assert!(out[7].abs_diff(out[17]) <= 2);
    assert!(out[11].abs_diff(out[13]) <= 2);
    assert!(blur.scratch_capacity_bytes() >= 25 * std::mem::size_of::<f32>());
    assert_eq!(
        blur.retained_capacity_bytes(),
        blur.scratch_capacity_bytes()
    );
    assert_luma_padding(dst.as_frame(), 5, 5, 0xA5);
}

#[test]
fn recursive_gaussian_rejects_non_positive_sigma_and_non_clamp_border() {
    let src = luma_src(2, 2, 0, &[0, 1, 2, 3]);
    let mut dst = luma_dst(2, 2, 0);

    let err = RecursiveGaussianBlur::new(RecursiveGaussianConfig {
        sigma: 0.0,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect_err("invalid sigma");
    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));

    let err = RecursiveGaussianBlur::new(RecursiveGaussianConfig {
        sigma: 1.0,
        border: BorderMode::Mirror,
    })
    .apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect_err("unsupported border");
    assert!(matches!(err, EidosError::UnsupportedFormat { .. }));
}

#[test]
fn gaussian_blur_rejects_derived_luma_when_native_path_required() {
    let src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("src");
    let mut dst = luma_dst(2, 1, 1);
    let mut blur = GaussianBlur::new(BlurConfig {
        radius: 0,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Summary)
    .with_path_policy(CvPathPolicy::RequireNative);

    assert!(matches!(
        blur.apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        }),
        Err(EidosError::OperationFailed { .. })
    ));
    assert_eq!(blur.metrics().selected_path, CvPathKind::Unsupported);
    assert_eq!(blur.metrics().counters.fallback_paths, 1);
    assert_eq!(
        blur.metrics().events[0].kind,
        CvEventKind::PathRejectedByPolicy
    );
}
