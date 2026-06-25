use super::*;

#[test]
fn median_blur_reads_packed_bgr_luma_through_row_cache() {
    let pixels = [10, 90, 20, 40, 255, 60, 70, 30, 80];
    let mut src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .format(FixtureFormat::Bgr3)
    .stride_padding(1)
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("src rows")
        .for_each_row_mut(|y, mut row| {
            for x in 0..3 {
                let value = pixels[y * 3 + x];
                let start = x * 3;
                row.data()[start..start + 3].copy_from_slice(&[value, value, value]);
            }
        });
    let mut dst = luma_dst(3, 3, 2);

    MedianBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("median blur");

    assert_eq!(
        visible_luma_bytes(dst.as_frame(), 3, 3),
        median_blur_oracle(&pixels, 3, 3, 1)
    );
    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[3..5], &[0xA5, 0xA5]);
}

#[test]
fn median_blur_removes_isolated_impulse() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 1 {
                row.data()[1] = 255;
            }
        });
    let mut dst = luma_dst(3, 3, 1);
    let mut blur = MedianBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Clamp,
    });

    blur.apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("median blur");

    assert!(blur.scratch_capacity_pixels() >= 9);
    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..3], &[0, 0, 0]);
    assert_eq!(&plane.data()[3..4], &[0xA5]);
    assert_eq!(&plane.data()[4..7], &[0, 0, 0]);
    assert_eq!(&plane.data()[8..11], &[0, 0, 0]);
}

#[test]
fn median_blur_radius_two_matches_clamp_oracle() {
    let source = [
        7, 11, 23, 41, 89, 13, 251, 29, 37, 43, 19, 31, 127, 47, 53, 59, 61, 67, 241, 71, 73, 79,
        83, 97, 101,
    ];
    let src = luma_src(5, 5, 1, &source);
    let mut dst = luma_dst(5, 5, 2);
    let mut blur = MedianBlur::new(BlurConfig {
        radius: 2,
        border: BorderMode::Clamp,
    });

    blur.apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("median blur");

    assert_eq!(
        visible_luma_bytes(dst.as_frame(), 5, 5),
        median_blur_oracle(&source, 5, 5, 2)
    );
    assert!(blur.scratch_capacity_pixels() <= 256);
}

#[test]
fn median_blur_radius_three_matches_clamp_oracle_without_window_scratch() {
    let source = [
        7, 11, 23, 41, 89, 107, 131, 13, 251, 29, 37, 43, 97, 103, 19, 31, 127, 47, 53, 59, 61, 67,
        241, 71, 73, 79, 83, 101, 109, 113, 137, 139, 149, 151, 157, 163, 167, 173, 179, 181, 191,
        193,
    ];
    let src = luma_src(7, 6, 1, &source);
    let mut dst = luma_dst(7, 6, 2);
    let mut blur = MedianBlur::new(BlurConfig {
        radius: 3,
        border: BorderMode::Clamp,
    });

    blur.apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("median blur");

    assert_eq!(
        visible_luma_bytes(dst.as_frame(), 7, 6),
        median_blur_oracle(&source, 7, 6, 3)
    );
    assert_eq!(
        blur.scratch_capacity_pixels(),
        0,
        "clamp radius > 1 should use the stack histogram path, not per-pixel window scratch"
    );
}

#[test]
fn median_blur_metrics_report_derived_luma_path_and_scratch() {
    let src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .format(FixtureFormat::Bgr3)
    .build()
    .expect("src");
    let mut dst = luma_dst(3, 3, 0);
    let mut blur = MedianBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Detailed);

    blur.apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("median blur");

    let metrics = blur.metrics();
    assert_eq!(metrics.operation_id, CvOperationId::FilterMedianBlur);
    assert_eq!(metrics.selected_path, CvPathKind::DerivedLuma);
    assert_eq!(metrics.input_format, Some(FourCc::BGR3));
    assert_eq!(metrics.output_format, Some(FourCc::R8));
    assert_eq!(metrics.counters.input_pixels_read, 9);
    assert_eq!(metrics.counters.output_pixels_written, 9);
    assert_eq!(metrics.counters.input_bytes_read, 27);
    assert_eq!(metrics.counters.output_bytes_written, 9);
    assert_eq!(
        metrics.counters.scratch_high_water_bytes,
        blur.scratch_capacity_pixels()
    );
    assert_eq!(
        metrics
            .stage_timings
            .iter()
            .map(|stage| stage.stage_id)
            .collect::<Vec<_>>(),
        vec![1, 2]
    );
}

#[test]
fn median_blur_uses_border_policy() {
    let src = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .pattern(FixturePattern::Solid(90))
    .build()
    .expect("src");
    let mut dst = luma_dst(1, 1, 0);

    MedianBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Constant(0),
    })
    .apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("median blur");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..1], &[0]);
}

#[test]
fn bilateral_and_speckle_denoise_reduce_impulses_without_padding_writes() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .pattern(FixturePattern::Solid(20))
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 1 {
                row.data()[1] = 200;
            }
        });
    let mut bilateral = luma_dst(3, 3, 1);
    let mut speckle = luma_dst(3, 3, 1);

    BilateralFilter::new(BilateralConfig {
        radius: 1,
        spatial_sigma: 1.0,
        range_sigma: 80.0,
        border: BorderMode::Clamp,
        spatial_support: BilateralSpatialSupport::Square,
    })
    .apply(FrameToFrameArgs {
        src: &src,
        dst: &mut bilateral,
    })
    .expect("bilateral");
    SpeckleDenoise::new(SpeckleDenoiseConfig {
        radius: 1,
        threshold: 80,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: &src,
        dst: &mut speckle,
    })
    .expect("speckle");

    let bilateral_plane = bilateral
        .as_frame()
        .planes()
        .pop()
        .expect("bilateral plane");
    assert!(bilateral_plane.data()[4] < 200);
    assert_eq!(&bilateral_plane.data()[3..4], &[0xA5]);
    let speckle_plane = speckle.as_frame().planes().pop().expect("speckle plane");
    assert_eq!(speckle_plane.data()[4], 20);
    assert_eq!(&speckle_plane.data()[3..4], &[0xA5]);
}

#[test]
fn speckle_metrics_report_native_path_and_scratch() {
    let src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .pattern(FixturePattern::Solid(20))
    .build()
    .expect("src");
    let mut dst = luma_dst(3, 3, 0);
    let mut speckle = SpeckleDenoise::new(SpeckleDenoiseConfig {
        radius: 1,
        threshold: 80,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Detailed);

    speckle
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("speckle");

    let metrics = speckle.metrics();
    assert_eq!(metrics.operation_id, CvOperationId::FilterSpeckleDenoise);
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.input_format, Some(FourCc::R8));
    assert_eq!(metrics.output_format, Some(FourCc::R8));
    assert_eq!(metrics.counters.input_pixels_read, 9);
    assert_eq!(metrics.counters.output_pixels_written, 9);
    assert_eq!(metrics.counters.input_bytes_read, 9);
    assert_eq!(metrics.counters.output_bytes_written, 9);
    assert_eq!(
        metrics.counters.scratch_high_water_bytes,
        speckle.scratch_capacity_pixels()
    );
    assert_eq!(
        metrics
            .stage_timings
            .iter()
            .map(|stage| stage.stage_id)
            .collect::<Vec<_>>(),
        vec![1, 2]
    );
}

#[test]
fn bilateral_filter_radius_one_matches_clamp_gaussian_oracle() {
    let source = [
        10, 30, 60, 90, 120, 20, 50, 200, 95, 130, 30, 45, 85, 110, 140, 25, 70, 100, 150, 180,
    ];
    let src = luma_src(5, 4, 2, &source);
    let mut dst = luma_dst(5, 4, 3);
    let config = BilateralConfig {
        radius: 1,
        spatial_sigma: 1.25,
        range_sigma: 32.0,
        border: BorderMode::Clamp,
        spatial_support: BilateralSpatialSupport::Square,
    };

    BilateralFilter::new(config)
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("bilateral");

    let actual = visible_luma_bytes(dst.as_frame(), 5, 4);
    let expected = bilateral_clamp_oracle(&source, 5, 4, config);
    for (index, (&actual, &expected)) in actual.iter().zip(&expected).enumerate() {
        assert!(
            actual.abs_diff(expected) <= 1,
            "bilateral pixel {index}: actual {actual}, expected {expected}"
        );
    }
}

#[test]
fn bilateral_filter_radius_one_unrolled_interior_row_matches_clamp_oracle() {
    let width = 12usize;
    let height = 3usize;
    let source = [
        10, 18, 26, 45, 90, 120, 160, 190, 210, 180, 96, 40, 20, 34, 80, 210, 75, 55, 200, 45, 225,
        85, 60, 30, 15, 28, 50, 100, 130, 170, 205, 220, 190, 120, 70, 35,
    ];
    let src = luma_src(width as u32, height as u32, 1, &source);
    let mut dst = luma_dst(width as u32, height as u32, 1);
    let config = BilateralConfig {
        radius: 1,
        spatial_sigma: 1.25,
        range_sigma: 32.0,
        border: BorderMode::Clamp,
        spatial_support: BilateralSpatialSupport::Square,
    };

    BilateralFilter::new(config)
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("bilateral");

    let actual = visible_luma_bytes(dst.as_frame(), width, height);
    let expected = bilateral_clamp_oracle(&source, width, height, config);
    for (index, (&actual, &expected)) in actual.iter().zip(&expected).enumerate() {
        assert!(
            actual.abs_diff(expected) <= 1,
            "unrolled bilateral pixel {index}: actual {actual}, expected {expected}"
        );
    }
    assert_luma_padding(dst.as_frame(), width, height, 0xA5);
}

#[test]
fn bilateral_filter_matches_oracle_across_bench_fixture_patterns() {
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
    let configs = [
        (
            "square",
            BilateralConfig {
                radius: 1,
                spatial_sigma: 1.25,
                range_sigma: 32.0,
                border: BorderMode::Clamp,
                spatial_support: BilateralSpatialSupport::Square,
            },
        ),
        (
            "disc",
            BilateralConfig {
                radius: 1,
                spatial_sigma: 1.25,
                range_sigma: 32.0,
                border: BorderMode::Clamp,
                spatial_support: BilateralSpatialSupport::Disc,
            },
        ),
    ];

    for (pattern_name, pattern) in patterns {
        for (support_name, config) in configs {
            let src = FrameFixture::new(size)
                .stride_padding(2)
                .pattern(pattern)
                .build()
                .expect("src");
            let source = visible_luma_bytes(&src, width, height);
            let expected = bilateral_clamp_oracle(&source, width, height, config);
            let mut dst = luma_dst(width as u32, height as u32, 3);

            BilateralFilter::new(config)
                .apply(FrameToFrameArgs {
                    src: &src,
                    dst: &mut dst,
                })
                .expect("bilateral");

            let actual = visible_luma_bytes(dst.as_frame(), width, height);
            for (index, (&actual, &expected)) in actual.iter().zip(&expected).enumerate() {
                assert!(
                    actual.abs_diff(expected) <= 1,
                    "{pattern_name} {support_name} bilateral pixel {index}: actual {actual}, expected {expected}"
                );
            }
            assert_luma_padding(dst.as_frame(), width, height, 0xA5);
        }
    }
}

#[test]
fn fast_guided_filter_preserves_constant_luma() {
    let source = [96u8; 25];
    let src = luma_src(5, 5, 2, &source);
    let mut dst = luma_dst(5, 5, 3);
    let config = FastGuidedFilterConfig {
        radius: 2,
        epsilon: 64.0,
        subsampling: 1,
        border: BorderMode::Clamp,
    };

    FastGuidedFilter::new(config)
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("fast guided filter");

    assert_eq!(visible_luma_bytes(dst.as_frame(), 5, 5), source);
    assert_luma_padding(dst.as_frame(), 5, 5, 0xA5);
}

#[test]
fn fast_guided_filter_smooths_impulse_without_flattening_edges() {
    let source = [
        10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 240, 10, 10, 10, 10, 10, 10, 10, 10, 10,
        10, 10, 10,
    ];
    let src = luma_src(5, 5, 1, &source);
    let mut dst = luma_dst(5, 5, 2);
    let config = FastGuidedFilterConfig {
        radius: 2,
        epsilon: 512.0,
        subsampling: 1,
        border: BorderMode::Clamp,
    };

    FastGuidedFilter::new(config)
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("fast guided filter");

    let actual = visible_luma_bytes(dst.as_frame(), 5, 5);
    assert!(
        actual[12] < 240,
        "center impulse was not reduced: {actual:?}"
    );
    assert!(
        actual[12] > actual[11],
        "guided response should preserve the impulse as a local maximum: {actual:?}"
    );
    assert!(
        actual[11] > 10,
        "neighboring pixels should receive some smoothing contribution: {actual:?}"
    );
    assert_luma_padding(dst.as_frame(), 5, 5, 0xA5);
}

#[test]
fn fast_guided_filter_metrics_report_native_path_and_retained_scratch() {
    let source = [
        10, 30, 60, 90, 120, 20, 50, 200, 95, 130, 30, 45, 85, 110, 140, 25, 70, 100, 150, 180,
    ];
    let src = luma_src(5, 4, 2, &source);
    let mut dst = luma_dst(5, 4, 3);
    let mut filter = FastGuidedFilter::new(FastGuidedFilterConfig {
        radius: 2,
        epsilon: 64.0,
        subsampling: 2,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Detailed);

    filter
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("fast guided filter");

    let metrics = filter.metrics();
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.operation_id, CvOperationId::FilterFastGuided);
    assert_eq!(metrics.counters.input_pixels_read, 20);
    assert_eq!(metrics.counters.output_pixels_written, 20);
    assert_eq!(
        metrics.counters.scratch_high_water_bytes,
        filter.scratch_capacity_bytes()
    );
    assert!(filter.retained_capacity_bytes() > 20);
}

#[test]
fn bilateral_metrics_report_path_io_scratch_and_stages() {
    let source = [
        10, 30, 60, 90, 120, 20, 50, 200, 95, 130, 30, 45, 85, 110, 140, 25, 70, 100, 150, 180,
    ];
    let src = luma_src(5, 4, 2, &source);
    let mut dst = luma_dst(5, 4, 3);
    let config = BilateralConfig {
        radius: 1,
        spatial_sigma: 1.25,
        range_sigma: 32.0,
        border: BorderMode::Clamp,
        spatial_support: BilateralSpatialSupport::Square,
    };
    let mut filter = BilateralFilter::new(config).with_metrics_level(CvMetricsLevel::Detailed);

    filter
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("bilateral");

    let metrics = filter.metrics();
    assert_eq!(
        metrics.operation_id,
        eidos_core::CvOperationId::FilterBilateral
    );
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.input_format, Some(FourCc::R8));
    assert_eq!(metrics.output_format, Some(FourCc::R8));
    assert_eq!(metrics.counters.input_pixels_read, 20);
    assert_eq!(metrics.counters.output_pixels_written, 20);
    assert_eq!(metrics.counters.input_bytes_read, 20);
    assert_eq!(metrics.counters.output_bytes_written, 20);
    assert_eq!(
        metrics.counters.scratch_high_water_bytes,
        filter.scratch_capacity_bytes()
    );
    assert_eq!(
        filter.retained_capacity_bytes(),
        filter.scratch_capacity_bytes()
    );
    assert_eq!(metrics.events[0].kind, CvEventKind::SelectedNativePath);
    assert_eq!(
        metrics
            .stage_timings
            .iter()
            .map(|stage| stage.stage_id)
            .collect::<Vec<_>>(),
        vec![1, 2, 3, 4]
    );
}

#[test]
fn bilateral_rejects_derived_luma_when_native_path_required() {
    let src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("src");
    let mut dst = luma_dst(2, 1, 1);
    let mut filter = BilateralFilter::new(BilateralConfig {
        radius: 1,
        spatial_sigma: 1.0,
        range_sigma: 32.0,
        border: BorderMode::Clamp,
        spatial_support: BilateralSpatialSupport::Square,
    })
    .with_metrics_level(CvMetricsLevel::Summary)
    .with_path_policy(CvPathPolicy::RequireNative);

    assert!(matches!(
        filter.apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        }),
        Err(EidosError::OperationFailed { .. })
    ));
    assert_eq!(filter.metrics().selected_path, CvPathKind::Unsupported);
    assert_eq!(filter.metrics().counters.fallback_paths, 1);
    assert_eq!(
        filter.metrics().events[0].kind,
        CvEventKind::PathRejectedByPolicy
    );
}

#[test]
fn bilateral_filter_radius_one_disc_support_matches_clamp_oracle() {
    let source = [
        10, 30, 60, 90, 120, 20, 50, 200, 95, 130, 30, 45, 85, 110, 140, 25, 70, 100, 150, 180,
    ];
    let src = luma_src(5, 4, 2, &source);
    let mut dst = luma_dst(5, 4, 3);
    let config = BilateralConfig {
        radius: 1,
        spatial_sigma: 1.25,
        range_sigma: 32.0,
        border: BorderMode::Clamp,
        spatial_support: BilateralSpatialSupport::Disc,
    };

    BilateralFilter::new(config)
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("bilateral");

    let actual = visible_luma_bytes(dst.as_frame(), 5, 4);
    let expected = bilateral_clamp_oracle(&source, 5, 4, config);
    for (index, (&actual, &expected)) in actual.iter().zip(&expected).enumerate() {
        assert!(
            actual.abs_diff(expected) <= 1,
            "disc bilateral pixel {index}: actual {actual}, expected {expected}"
        );
    }
}

#[test]
fn bilateral_cached_derived_luma_matches_native_luma() {
    const VALUES: [[u8; 4]; 3] = [[10, 40, 80, 120], [20, 200, 90, 130], [30, 50, 100, 140]];

    let mut native_src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .pattern(FixturePattern::Solid(0))
    .build()
    .expect("native src");
    native_src
        .visible_rows_mut(0)
        .expect("native rows")
        .for_each_row_mut(|y, mut row| row.data().copy_from_slice(&VALUES[y]));
    let mut native_dst = luma_dst(4, 3, 0);
    BilateralFilter::new(BilateralConfig {
        radius: 1,
        spatial_sigma: 1.5,
        range_sigma: 16.0,
        border: BorderMode::Clamp,
        spatial_support: BilateralSpatialSupport::Square,
    })
    .apply(FrameToFrameArgs {
        src: &native_src,
        dst: &mut native_dst,
    })
    .expect("native bilateral");
    let expected = native_dst
        .as_frame()
        .planes()
        .pop()
        .expect("native dst")
        .data()
        .to_vec();

    for format in [
        FixtureFormat::Yuyv,
        FixtureFormat::Bgr3,
        FixtureFormat::Rgba,
    ] {
        let mut src = FrameFixture::new(FixtureSize {
            width: 4,
            height: 3,
        })
        .format(format)
        .pattern(FixturePattern::Solid(0))
        .build()
        .expect("derived src");
        src.visible_rows_mut(0)
            .expect("derived rows")
            .for_each_row_mut(|y, mut row| match format {
                FixtureFormat::Yuyv => {
                    for (pixel, value) in row.data().chunks_exact_mut(2).zip(VALUES[y]) {
                        pixel[0] = value;
                        pixel[1] = 128;
                    }
                }
                FixtureFormat::Bgr3 => {
                    for (pixel, value) in row.data().chunks_exact_mut(3).zip(VALUES[y]) {
                        pixel.copy_from_slice(&[value, value, value]);
                    }
                }
                FixtureFormat::Rgba => {
                    for (pixel, value) in row.data().chunks_exact_mut(4).zip(VALUES[y]) {
                        pixel.copy_from_slice(&[value, value, value, 255]);
                    }
                }
                _ => unreachable!("test only covers cached derived-luma formats"),
            });
        let mut dst = luma_dst(4, 3, 0);
        let mut op = BilateralFilter::new(BilateralConfig {
            radius: 1,
            spatial_sigma: 1.5,
            range_sigma: 16.0,
            border: BorderMode::Clamp,
            spatial_support: BilateralSpatialSupport::Square,
        });

        op.apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("derived bilateral");

        let plane = dst.as_frame().planes().pop().expect("derived dst");
        assert_eq!(plane.data(), expected.as_slice());
        assert!(op.scratch_capacity_bytes() >= 3 * 256 * std::mem::size_of::<u32>());
    }
}
