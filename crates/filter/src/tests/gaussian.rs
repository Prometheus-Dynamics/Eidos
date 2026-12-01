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
        src: (&src).into(),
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
            src: (&src).into(),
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
fn gaussian_radius_one_scalar_fenceposts_match_oracle_for_all_formats_and_strides() {
    let general_sizes = [
        (1, 1),
        (2, 3),
        (3, 2),
        (15, 5),
        (16, 5),
        (17, 5),
        (18, 5),
        (31, 5),
        (32, 5),
        (33, 5),
        (65, 6),
    ];
    let paired_sizes = [(2, 2), (4, 4), (16, 6), (18, 6), (32, 6), (34, 6), (66, 6)];

    for (format_index, format) in [
        FixtureFormat::R8,
        FixtureFormat::Grey,
        FixtureFormat::Nv12,
        FixtureFormat::Yuyv,
        FixtureFormat::Rgb3,
        FixtureFormat::Rgb3FourCc,
        FixtureFormat::Bgr3,
        FixtureFormat::Bg24,
        FixtureFormat::Rgba,
        FixtureFormat::Bgra,
    ]
    .into_iter()
    .enumerate()
    {
        let sizes: &[(u32, u32)] = match format {
            FixtureFormat::Nv12 | FixtureFormat::Yuyv => &paired_sizes,
            _ => &general_sizes,
        };
        let mut blur = GaussianBlur::new(BlurConfig {
            radius: 1,
            border: BorderMode::Clamp,
        });

        for (shape_index, &(width, height)) in sizes.iter().enumerate() {
            let src = FrameFixture::new(FixtureSize { width, height })
                .format(format)
                .stride_padding(5 + shape_index % 3)
                .pattern(FixturePattern::DeterministicNoise {
                    seed: 0x6A03_0000_u32
                        .wrapping_add((format_index as u32) << 12)
                        .wrapping_add(shape_index as u32),
                    low: 0,
                    high: 255,
                })
                .build()
                .expect("Gaussian fencepost source");
            let source = materialized_luma_bytes(&src);
            let expected = gaussian_3x3_clamp_oracle(&source, width as usize, height as usize);

            for (output_index, output_format) in [FixtureFormat::R8, FixtureFormat::Grey]
                .into_iter()
                .enumerate()
            {
                let mut dst = LumaFrame::from_frame_unchecked(
                    FrameFixture::new(FixtureSize { width, height })
                        .format(output_format)
                        .stride_padding(9 + output_index)
                        .build()
                        .expect("Gaussian fencepost destination"),
                );

                blur.apply(FrameToFrameArgs {
                    src: (&src).into(),
                    dst: &mut dst,
                })
                .expect("Gaussian fencepost blur");

                assert_eq!(
                    visible_luma_bytes(dst.as_frame(), width as usize, height as usize),
                    expected,
                    "{format:?} -> {output_format:?} at {width}x{height}"
                );
                assert_luma_padding(dst.as_frame(), width as usize, height as usize, 0xA5);
            }
        }
    }
}

#[cfg(not(any(
    feature = "simd",
    all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
    all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    )
)))]
#[test]
fn gaussian_radius_one_contiguous_row_pairs_match_oracle_across_layout_transitions() {
    let general_sizes = [(1, 1), (17, 5), (18, 6), (33, 7)];
    let paired_sizes = [(2, 2), (18, 6), (34, 8)];
    let mut blur = GaussianBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Clamp,
    });

    for (format_index, format) in [
        FixtureFormat::Rgb3,
        FixtureFormat::R8,
        FixtureFormat::Bgra,
        FixtureFormat::Nv12,
        FixtureFormat::Grey,
        FixtureFormat::Yuyv,
        FixtureFormat::Rgb3FourCc,
        FixtureFormat::Rgba,
        FixtureFormat::Bgr3,
        FixtureFormat::Bg24,
    ]
    .into_iter()
    .enumerate()
    {
        let sizes: &[(u32, u32)] = match format {
            FixtureFormat::Nv12 | FixtureFormat::Yuyv => &paired_sizes,
            _ => &general_sizes,
        };
        for (shape_index, &(width, height)) in sizes.iter().enumerate() {
            let src = FrameFixture::new(FixtureSize { width, height })
                .format(format)
                .stride_padding(3 + shape_index)
                .pattern(FixturePattern::DeterministicNoise {
                    seed: 0x6A03_1000_u32
                        .wrapping_add((format_index as u32) << 12)
                        .wrapping_add(shape_index as u32),
                    low: 0,
                    high: 255,
                })
                .build()
                .expect("Gaussian contiguous-pair source");
            let source = materialized_luma_bytes(&src);
            let expected = gaussian_3x3_clamp_oracle(&source, width as usize, height as usize);

            for output_format in [FixtureFormat::R8, FixtureFormat::Grey] {
                let mut dst = LumaFrame::from_frame_unchecked(
                    FrameFixture::new(FixtureSize { width, height })
                        .format(output_format)
                        .build()
                        .expect("Gaussian contiguous-pair destination"),
                );
                assert!(
                    dst.as_frame_mut()
                        .try_as_contiguous_visible_plane_mut(0)
                        .expect("inspect contiguous destination")
                        .is_some(),
                    "fixture must exercise the contiguous row-pair route"
                );

                blur.apply(FrameToFrameArgs {
                    src: (&src).into(),
                    dst: &mut dst,
                })
                .expect("Gaussian contiguous-pair blur");

                assert_eq!(
                    visible_luma_bytes(dst.as_frame(), width as usize, height as usize),
                    expected,
                    "{format:?} -> {output_format:?} at {width}x{height}"
                );
                assert_eq!(blur.horizontal_tags.len(), 3);
                if matches!(
                    format,
                    FixtureFormat::Nv12 | FixtureFormat::R8 | FixtureFormat::Grey
                ) {
                    assert!(blur.luma_ring.is_empty());
                    assert!(blur.luma_tags.is_empty());
                } else {
                    assert_eq!(blur.luma_ring.len(), width as usize * 4);
                    assert_eq!(blur.luma_tags.len(), 4);
                }
            }
        }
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
        src: (&src).into(),
        dst: &mut dst,
    })
    .expect("gaussian blur");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..2], &[255, 255]);
    assert_eq!(&plane.data()[2..3], &[0xA5]);
}

#[test]
fn gaussian_radius_three_clamp_matches_oracle_for_short_rows_and_all_sources() {
    const WIDTH: usize = 18;
    const HEIGHT: usize = 12;
    for (index, format) in [
        FixtureFormat::R8,
        FixtureFormat::Grey,
        FixtureFormat::Nv12,
        FixtureFormat::Yuyv,
        FixtureFormat::Rgb3,
        FixtureFormat::Bgr3,
        FixtureFormat::Rgba,
        FixtureFormat::Bgra,
    ]
    .into_iter()
    .enumerate()
    {
        let src = FrameFixture::new(FixtureSize {
            width: WIDTH as u32,
            height: HEIGHT as u32,
        })
        .format(format)
        .stride_padding(9)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0x6A07_0000_u32.wrapping_add(index as u32),
            low: 0,
            high: 255,
        })
        .build()
        .expect("radius-three Gaussian source");
        let source = materialized_luma_bytes(&src);
        let mut dst = luma_dst(WIDTH as u32, HEIGHT as u32, 7);
        let mut gaussian = GaussianBlur::new(BlurConfig {
            radius: 3,
            border: BorderMode::Clamp,
        });

        for _ in 0..2 {
            gaussian
                .apply(FrameToFrameArgs {
                    src: (&src).into(),
                    dst: &mut dst,
                })
                .expect("radius-three Gaussian blur");
        }

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), WIDTH, HEIGHT),
            gaussian_clamp_oracle(&source, WIDTH, HEIGHT, 3),
            "source format {format:?}"
        );
        assert_luma_padding(dst.as_frame(), WIDTH, HEIGHT, 0xA5);
    }

    for (width, height) in [(1usize, 1usize), (1, 8), (2, 3), (3, 2), (6, 5), (7, 4)] {
        let values = (0..width * height)
            .map(|index| (index.wrapping_mul(61).wrapping_add(23) & 0xff) as u8)
            .collect::<Vec<_>>();
        let src = luma_src(width as u32, height as u32, 5, &values);
        let mut dst = luma_dst(width as u32, height as u32, 3);

        GaussianBlur::new(BlurConfig {
            radius: 3,
            border: BorderMode::Clamp,
        })
        .apply(FrameToFrameArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .expect("short radius-three Gaussian blur");

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), width, height),
            gaussian_clamp_oracle(&values, width, height, 3),
            "{width}x{height}"
        );
        assert_luma_padding(dst.as_frame(), width, height, 0xA5);
    }
}

#[test]
fn gaussian_radius_two_reuses_scratch_across_source_layouts() {
    let mut blur = GaussianBlur::new(BlurConfig {
        radius: 2,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Detailed);

    for (case_index, (format, width, height, horizontal_rows, luma_rows, expected_path)) in [
        (
            FixtureFormat::Rgb3,
            5usize,
            3usize,
            5usize,
            5usize,
            CvPathKind::DerivedLuma,
        ),
        (FixtureFormat::Rgba, 6, 4, 5, 5, CvPathKind::DerivedLuma),
        (FixtureFormat::R8, 3, 5, 5, 0, CvPathKind::Native),
        (FixtureFormat::Yuyv, 4, 3, 5, 5, CvPathKind::DerivedLuma),
        (FixtureFormat::Bgr3, 5, 4, 5, 5, CvPathKind::DerivedLuma),
        (FixtureFormat::Bgra, 3, 5, 5, 5, CvPathKind::DerivedLuma),
        (FixtureFormat::Nv12, 6, 4, 5, 0, CvPathKind::Native),
        (FixtureFormat::Bg24, 2, 7, 5, 5, CvPathKind::DerivedLuma),
        (
            FixtureFormat::Rgb3FourCc,
            1,
            1,
            5,
            5,
            CvPathKind::DerivedLuma,
        ),
        (FixtureFormat::Yuyv, 2, 1, 5, 5, CvPathKind::DerivedLuma),
    ]
    .into_iter()
    .enumerate()
    {
        let src = FrameFixture::new(FixtureSize {
            width: width as u32,
            height: height as u32,
        })
        .format(format)
        .stride_padding(3 + case_index % 4)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0x6A05_0000_u32.wrapping_add(case_index as u32),
            low: 0,
            high: 255,
        })
        .build()
        .expect("radius-two cross-layout Gaussian source");
        let source = materialized_luma_bytes(&src);
        let expected = gaussian_clamp_oracle(&source, width, height, 2);

        for (output_index, output_format) in [FixtureFormat::R8, FixtureFormat::Grey]
            .into_iter()
            .enumerate()
        {
            let mut dst = LumaFrame::from_frame_unchecked(
                FrameFixture::new(FixtureSize {
                    width: width as u32,
                    height: height as u32,
                })
                .format(output_format)
                .stride_padding(7 + output_index)
                .build()
                .expect("radius-two cross-layout Gaussian destination"),
            );

            blur.apply(FrameToFrameArgs {
                src: (&src).into(),
                dst: &mut dst,
            })
            .expect("radius-two cross-layout Gaussian blur");

            assert_eq!(
                visible_luma_bytes(dst.as_frame(), width, height),
                expected,
                "{format:?} -> {output_format:?} at {width}x{height}"
            );
            assert_luma_padding(dst.as_frame(), width, height, 0xA5);
            assert_eq!(
                blur.horizontal_sums_u16.len() + blur.horizontal_sums_i16.len(),
                width * horizontal_rows
            );
            assert_eq!(blur.horizontal_tags.len(), horizontal_rows);
            assert_eq!(blur.luma_ring.len(), width * luma_rows);
            assert_eq!(blur.luma_tags.len(), luma_rows.min(5));
            assert_eq!(blur.metrics().selected_path, expected_path);
            assert_eq!(
                blur.metrics().selected_parallelism,
                CvParallelismKind::Serial
            );
            assert_eq!(blur.metrics().stage_timings.len(), 3);
        }
    }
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
        src: (&src).into(),
        dst: &mut dst,
    })
    .expect("gaussian blur");

    let metrics = blur.metrics();
    assert_eq!(
        metrics.operation_id,
        eidos_core::CvOperationId::FilterGaussianBlur
    );
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.selected_backend, CvBackendKind::ScalarSpecialized);
    assert_eq!(metrics.selected_parallelism, CvParallelismKind::Serial);
    assert_eq!(metrics.worker_threads, 1);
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
        src: (&src).into(),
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
        src: (&src).into(),
        dst: &mut dst,
    })
    .expect_err("invalid sigma");
    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));

    let err = RecursiveGaussianBlur::new(RecursiveGaussianConfig {
        sigma: 1.0,
        border: BorderMode::Mirror,
    })
    .apply(FrameToFrameArgs {
        src: (&src).into(),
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
            src: (&src).into(),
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

#[cfg(feature = "rayon")]
#[test]
fn gaussian_parallel_bands_match_oracle_at_seams_tails_stride_and_formats() {
    const WIDTH: usize = 258;
    const HEIGHT: usize = 520;
    let serial_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .expect("serial pool");
    let parallel_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("parallel pool");

    for format in [FixtureFormat::R8, FixtureFormat::Grey, FixtureFormat::Nv12] {
        let src = FrameFixture::new(FixtureSize {
            width: WIDTH as u32,
            height: HEIGHT as u32,
        })
        .format(format)
        .stride_padding(7)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0x6A_55_1A,
            low: 0,
            high: 255,
        })
        .build()
        .expect("native luma source");
        let source_rows = src.visible_rows(0).expect("source luma rows");
        let mut source = Vec::with_capacity(WIDTH * HEIGHT);
        for row in source_rows.iter() {
            source.extend_from_slice(row.data());
        }
        let expected = gaussian_3x3_clamp_oracle(&source, WIDTH, HEIGHT);
        let mut serial_dst = luma_dst(WIDTH as u32, HEIGHT as u32, 13);
        let mut parallel_dst = luma_dst(WIDTH as u32, HEIGHT as u32, 13);
        let mut serial = GaussianBlur::new(BlurConfig {
            radius: 1,
            border: BorderMode::Clamp,
        })
        .with_metrics_level(CvMetricsLevel::Summary);
        let mut parallel = GaussianBlur::new(BlurConfig {
            radius: 1,
            border: BorderMode::Clamp,
        })
        .with_metrics_level(CvMetricsLevel::Summary);

        serial_pool
            .install(|| {
                serial.apply(FrameToFrameArgs {
                    src: (&src).into(),
                    dst: &mut serial_dst,
                })
            })
            .expect("serial Gaussian blur");
        parallel_pool
            .install(|| {
                parallel.apply(FrameToFrameArgs {
                    src: (&src).into(),
                    dst: &mut parallel_dst,
                })
            })
            .expect("parallel Gaussian blur");

        let serial_bytes = visible_luma_bytes(serial_dst.as_frame(), WIDTH, HEIGHT);
        let parallel_bytes = visible_luma_bytes(parallel_dst.as_frame(), WIDTH, HEIGHT);
        assert_eq!(serial_bytes, expected, "serial format {format:?}");
        assert_eq!(parallel_bytes, expected, "parallel format {format:?}");
        assert_eq!(
            serial.metrics().selected_parallelism,
            CvParallelismKind::Serial
        );
        assert_eq!(serial.metrics().worker_threads, 1);
        assert_eq!(
            parallel.metrics().selected_parallelism,
            CvParallelismKind::Rayon
        );
        assert_eq!(parallel.metrics().worker_threads, 2);
        assert_eq!(
            parallel.metrics().selected_backend,
            expected_gaussian_3x3_backend()
        );
        assert_eq!(parallel.horizontal_sums_u16.len(), WIDTH * 3);
        let transient_band_bytes = WIDTH * 3 * std::mem::size_of::<u16>() * 2;
        assert_eq!(
            parallel.metrics().counters.scratch_high_water_bytes,
            parallel.scratch_capacity_bytes() + transient_band_bytes
        );
        assert_luma_padding(parallel_dst.as_frame(), WIDTH, HEIGHT, 0xA5);
    }
}

#[cfg(feature = "rayon")]
#[test]
fn gaussian_auto_fallback_keeps_serial_three_row_ring_below_gate() {
    const WIDTH: usize = 67;
    const HEIGHT: usize = 31;
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("pool");
    let src = FrameFixture::new(FixtureSize {
        width: WIDTH as u32,
        height: HEIGHT as u32,
    })
    .stride_padding(5)
    .pattern(FixturePattern::DeterministicNoise {
        seed: 0x6A_55_0B,
        low: 0,
        high: 255,
    })
    .build()
    .expect("source");
    let source = visible_luma_bytes(&src, WIDTH, HEIGHT);
    let mut dst = luma_dst(WIDTH as u32, HEIGHT as u32, 9);
    let mut blur = GaussianBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Summary);

    pool.install(|| {
        blur.apply(FrameToFrameArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
    })
    .expect("Gaussian blur");

    assert_eq!(
        blur.metrics().selected_parallelism,
        CvParallelismKind::Serial
    );
    assert_eq!(blur.metrics().worker_threads, 1);
    assert_eq!(blur.horizontal_sums_u16.len(), WIDTH * 3);
    assert_eq!(
        visible_luma_bytes(dst.as_frame(), WIDTH, HEIGHT),
        gaussian_3x3_clamp_oracle(&source, WIDTH, HEIGHT)
    );
    assert_luma_padding(dst.as_frame(), WIDTH, HEIGHT, 0xA5);
}

#[cfg(all(
    feature = "rayon",
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
fn expected_gaussian_3x3_backend() -> CvBackendKind {
    if eidos_frame::neon_ready() {
        eidos_frame::NEON_BACKEND
    } else {
        CvBackendKind::ScalarSpecialized
    }
}

#[cfg(all(
    feature = "rayon",
    feature = "x86",
    any(target_arch = "x86", target_arch = "x86_64")
))]
fn expected_gaussian_3x3_backend() -> CvBackendKind {
    let features = eidos_core::detected_x86_features();
    if features.supports(eidos_core::X86Feature::Avx2) {
        return CvBackendKind::X86Avx2;
    }
    if features.supports(eidos_core::X86Feature::Sse2) {
        return CvBackendKind::X86Sse2;
    }
    CvBackendKind::ScalarSpecialized
}

#[cfg(all(
    feature = "rayon",
    not(any(
        all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    ))
))]
fn expected_gaussian_3x3_backend() -> CvBackendKind {
    #[cfg(feature = "simd")]
    if eidos_frame::row_kernels::simd::is_preferred_u8_backend() {
        return CvBackendKind::PortableSimd;
    }
    CvBackendKind::ScalarSpecialized
}

/// The original scalar recursive blur: a row recursion, then a column
/// recursion over every column, then round and clamp.
fn recursive_reference(src: &[u8], width: usize, height: usize, sigma: f32) -> Vec<u8> {
    fn smooth(line: &mut [f32], alpha: f32) {
        if line.len() <= 1 {
            return;
        }
        for index in 1..line.len() {
            line[index] = line[index - 1] + alpha * (line[index] - line[index - 1]);
        }
        for index in (0..line.len() - 1).rev() {
            line[index] = line[index + 1] + alpha * (line[index] - line[index + 1]);
        }
    }
    let alpha = 1.0 - (-core::f32::consts::SQRT_2 / sigma.max(0.001)).exp();
    let mut temp = vec![0.0f32; width * height];
    for y in 0..height {
        let mut line: Vec<f32> = src[y * width..][..width]
            .iter()
            .map(|v| f32::from(*v))
            .collect();
        smooth(&mut line, alpha);
        temp[y * width..][..width].copy_from_slice(&line);
    }
    for x in 0..width {
        let mut column: Vec<f32> = (0..height).map(|y| temp[y * width + x]).collect();
        smooth(&mut column, alpha);
        for (y, value) in column.iter().enumerate() {
            temp[y * width + x] = *value;
        }
    }
    temp.iter()
        .map(|value| value.round().clamp(0.0, 255.0) as u8)
        .collect()
}

#[test]
fn recursive_gaussian_matches_the_scalar_recursion_for_every_tail_and_sigma() {
    for (width, height) in [
        (1usize, 1usize),
        (1, 7),
        (2, 3),
        (3, 2),
        (5, 5),
        (9, 4),
        (15, 3),
        (16, 6),
        (17, 2),
        (31, 5),
        (33, 4),
        (65, 3),
        (257, 4),
        (640, 3),
    ] {
        for sigma in [0.5f32, 2.0, 7.5] {
            let src: Vec<u8> = (0..width * height)
                .map(|i| match i % 9 {
                    0 => 0,
                    1 => 255,
                    _ => ((i * 53 + width * 7) % 256) as u8,
                })
                .collect();
            let src_frame = luma_src(width as u32, height as u32, 3, &src);
            let mut dst = luma_dst(width as u32, height as u32, 3);
            let mut blur = RecursiveGaussianBlur::new(RecursiveGaussianConfig {
                sigma,
                border: BorderMode::Clamp,
            });
            blur.apply(FrameToFrameArgs {
                src: (&src_frame).into(),
                dst: &mut dst,
            })
            .expect("recursive gaussian");
            assert_eq!(
                visible_luma_bytes(dst.as_frame(), width, height),
                recursive_reference(&src, width, height, sigma),
                "{width}x{height} sigma={sigma}"
            );
        }
    }
}

/// Unsigned integers in base 2^32, for the large-radius oracle (a window sum
/// reaches 2^260 at radius 63).
fn big_mul(a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut out = vec![0u32; a.len() + b.len()];
    for (i, &x) in a.iter().enumerate() {
        let mut carry = 0u64;
        for (j, &y) in b.iter().enumerate() {
            let t = u64::from(x) * u64::from(y) + u64::from(out[i + j]) + carry;
            out[i + j] = t as u32;
            carry = t >> 32;
        }
        out[i + b.len()] = carry as u32;
    }
    out
}

fn big_add(acc: &mut Vec<u32>, value: &[u32]) {
    if acc.len() < value.len() + 1 {
        acc.resize(value.len() + 1, 0);
    }
    let mut carry = 0u64;
    for (i, limb) in acc.iter_mut().enumerate() {
        let t = u64::from(*limb) + u64::from(value.get(i).copied().unwrap_or(0)) + carry;
        *limb = t as u32;
        carry = t >> 32;
    }
    assert_eq!(carry, 0);
}

/// `(value + 2^(bits - 1)) >> bits`.
fn big_rounded_shift(value: &[u32], bits: usize) -> u64 {
    let mut sum = value.to_vec();
    let mut half = vec![0u32; (bits - 1) / 32 + 1];
    half[(bits - 1) / 32] = 1 << ((bits - 1) % 32);
    big_add(&mut sum, &half);
    let mut out = 0u64;
    for bit in 0..40 {
        let at = bits + bit;
        if sum
            .get(at / 32)
            .is_some_and(|limb| limb >> (at % 32) & 1 == 1)
        {
            out |= 1 << bit;
        }
    }
    assert!(sum.iter().skip((bits + 40) / 32 + 1).all(|&limb| limb == 0));
    out
}

/// Row `2 * radius` of Pascal's triangle, by addition.
fn big_binomial_row(radius: usize) -> Vec<Vec<u32>> {
    let mut row = vec![vec![1u32]];
    for _ in 0..radius * 2 {
        let mut next = vec![vec![1u32]];
        for k in 1..row.len() {
            let mut sum = row[k - 1].clone();
            big_add(&mut sum, &row[k]);
            next.push(sum);
        }
        next.push(vec![1u32]);
        row = next;
    }
    row
}

/// The binomial blur of `radius` under a clamped border: the whole window's
/// sum in exact integers (rows first, each row summed once), rounded once.
fn gaussian_clamp_big_oracle(source: &[u8], width: usize, height: usize, radius: usize) -> Vec<u8> {
    let weights = big_binomial_row(radius);
    let clamp =
        |at: usize, offset: usize, len: usize| (at + offset).saturating_sub(radius).min(len - 1);
    let horizontal: Vec<Vec<u32>> = (0..width * height)
        .map(|i| {
            let row = &source[i / width * width..][..width];
            let mut sum = vec![0u32];
            for (kx, wx) in weights.iter().enumerate() {
                let value = u32::from(row[clamp(i % width, kx, width)]);
                big_add(&mut sum, &big_mul(wx, &[value]));
            }
            sum
        })
        .collect();
    let mut out = Vec::with_capacity(width * height);
    for y in 0..height {
        for x in 0..width {
            let mut sum = vec![0u32];
            for (ky, wy) in weights.iter().enumerate() {
                let row_sum = &horizontal[clamp(y, ky, height) * width + x];
                big_add(&mut sum, &big_mul(row_sum, wy));
            }
            let value = big_rounded_shift(&sum, 4 * radius);
            assert!(
                value <= 255,
                "radius {radius}: the mean {value} is above 255"
            );
            out.push(value as u8);
        }
    }
    out
}

fn gaussian_apply_bytes(
    src: &FrameLease,
    width: usize,
    height: usize,
    config: BlurConfig,
) -> Vec<u8> {
    let mut dst = luma_dst(width as u32, height as u32, 3);
    let mut blur = GaussianBlur::new(config);
    // Twice: the second run reuses the first one's scratch.
    for _ in 0..2 {
        blur.apply(FrameToFrameArgs {
            src: src.into(),
            dst: &mut dst,
        })
        .expect("gaussian blur");
    }
    assert_luma_padding(dst.as_frame(), width, height, 0xA5);
    visible_luma_bytes(dst.as_frame(), width, height)
}

/// Every documented radius on a saturated image: the `u32` sums overflowed
/// from radius 7 (a debug build panicked, a release build wrote zeros).
#[test]
fn gaussian_blur_of_a_flat_image_is_flat_at_every_documented_radius() {
    let (width, height) = (9usize, 7usize);
    for value in [255u8, 254, 16, 1] {
        let src = FrameFixture::new(FixtureSize {
            width: width as u32,
            height: height as u32,
        })
        .stride_padding(2)
        .pattern(FixturePattern::Solid(value))
        .build()
        .expect("src");
        for radius in 1..=63 {
            let config = BlurConfig {
                radius,
                border: BorderMode::Clamp,
            };
            assert_eq!(
                gaussian_apply_bytes(&src, width, height, config),
                vec![value; width * height],
                "value {value} radius {radius}"
            );
        }
    }
}

#[test]
fn gaussian_large_radii_match_the_exact_oracle_on_bright_images() {
    let (width, height) = (9usize, 7usize);
    let patterns = [
        (
            "bright_noise",
            FixturePattern::DeterministicNoise {
                seed: 0xB1A5_0007,
                low: 200,
                high: 255,
            },
        ),
        (
            "full_noise",
            FixturePattern::DeterministicNoise {
                seed: 0xB1A5_0008,
                low: 0,
                high: 255,
            },
        ),
        (
            "checker",
            FixturePattern::Checkerboard {
                tile: 2,
                low: 0,
                high: 255,
            },
        ),
    ];
    // Each side of every width boundary (u32 through 6, u64 through 14, 320
    // bits past it), the radii the old sums first failed at (7, 8, 9, 16)
    // and the largest.
    for radius in [6usize, 7, 8, 9, 14, 15, 16, 17, 31, 63] {
        for (name, pattern) in patterns {
            let src = FrameFixture::new(FixtureSize {
                width: width as u32,
                height: height as u32,
            })
            .stride_padding(2)
            .pattern(pattern)
            .build()
            .expect("src");
            let source = visible_luma_bytes(&src, width, height);
            let config = BlurConfig {
                radius: radius as u32,
                border: BorderMode::Clamp,
            };
            assert_eq!(
                gaussian_apply_bytes(&src, width, height, config),
                gaussian_clamp_big_oracle(&source, width, height, radius),
                "radius {radius} {name}"
            );
        }
    }
}

/// The padded borders at the wide radii: a constant frame of the image's own
/// value keeps a flat image flat, and Transparent darkens it toward zero.
#[test]
fn gaussian_large_radii_hold_under_every_border() {
    let (width, height) = (6usize, 4usize);
    let src = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("src");
    for radius in [7u32, 15, 63] {
        // The padded copy grows with the radius; the largest runs one border.
        let borders: &[BorderMode] = if radius == 63 {
            &[BorderMode::Reflect101]
        } else {
            &[
                BorderMode::Constant(255),
                BorderMode::Mirror,
                BorderMode::Repeat,
                BorderMode::Reflect101,
            ]
        };
        for &border in borders {
            assert_eq!(
                gaussian_apply_bytes(&src, width, height, BlurConfig { radius, border }),
                vec![255; width * height],
                "radius {radius} {border:?}"
            );
        }
        if radius == 63 {
            continue;
        }
        let dark = gaussian_apply_bytes(
            &src,
            width,
            height,
            BlurConfig {
                radius,
                border: BorderMode::Constant(0),
            },
        );
        assert!(
            dark.iter().all(|&v| v > 0 && v < 255),
            "radius {radius}: {dark:?}"
        );
        assert_eq!(
            gaussian_apply_bytes(
                &src,
                width,
                height,
                BlurConfig {
                    radius,
                    border: BorderMode::Transparent,
                },
            ),
            dark,
            "radius {radius}"
        );
    }
}

#[test]
fn gaussian_blur_rejects_a_radius_above_the_documented_range() {
    let src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .pattern(FixturePattern::Solid(9))
    .build()
    .expect("src");
    let mut dst = luma_dst(4, 4, 0);
    for border in [BorderMode::Clamp, BorderMode::Reflect101] {
        let result = GaussianBlur::new(BlurConfig { radius: 64, border }).apply(FrameToFrameArgs {
            src: (&src).into(),
            dst: &mut dst,
        });
        assert!(result.is_err(), "{border:?}");
    }
}

fn bright_test_image(width: usize, height: usize, pattern: usize) -> Vec<u8> {
    let mut state = 0x9e37_79b9_u32 ^ pattern as u32;
    (0..width * height)
        .map(|i| match pattern {
            0 => 255,
            1 => {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                160 + (state >> 26) as u8 + (state >> 27) as u8
            }
            _ => {
                if (i % width + i / width).is_multiple_of(3) {
                    255
                } else {
                    7
                }
            }
        })
        .collect()
}

/// DoG past radius 6 on bright images: each blurred plane is `GaussianBlur`'s
/// (the u32 sums saturated there, and from radius 16 their kernel total
/// overflowed), under every border and with one or both radii past 6.
#[test]
fn dog_with_long_radii_on_bright_images_is_the_difference_of_gaussian_blurs() {
    let (width, height) = (9usize, 7usize);
    let borders = [
        BorderMode::Clamp,
        BorderMode::Reflect101,
        BorderMode::Mirror,
        BorderMode::Repeat,
        BorderMode::Constant(255),
        BorderMode::Transparent,
    ];
    for pattern in 0..3 {
        let source = bright_test_image(width, height, pattern);
        let src = luma_src(width as u32, height as u32, 2, &source);
        for (small_radius, large_radius) in [(2u32, 7u32), (6, 8), (7, 15), (14, 16), (16, 31)] {
            for border in borders {
                let blur = |radius| {
                    gaussian_apply_bytes(&src, width, height, BlurConfig { radius, border })
                };
                let expected: Vec<u8> = blur(small_radius)
                    .iter()
                    .zip(blur(large_radius))
                    .map(|(&s, l)| s.abs_diff(l))
                    .collect();
                let mut dog = DifferenceOfGaussians::new(DifferenceOfGaussiansConfig {
                    small_radius,
                    large_radius,
                    border,
                });
                let mut dst = luma_dst(width as u32, height as u32, 3);
                // Twice: the second run reuses the first one's scratch.
                for _ in 0..2 {
                    dog.apply(FrameToFrameArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })
                    .expect("dog");
                }
                assert_eq!(
                    visible_luma_bytes(dst.as_frame(), width, height),
                    expected,
                    "DoG {small_radius}/{large_radius} {border:?} pattern {pattern}"
                );
            }
        }
    }
}

/// LoG past radius 6 on bright images: the Laplacian of `GaussianBlur`'s
/// image.
#[test]
fn log_with_long_radii_on_bright_images_is_the_laplacian_of_the_gaussian_blur() {
    let (width, height) = (9usize, 7usize);
    for pattern in 0..3 {
        let source = bright_test_image(width, height, pattern);
        let src = luma_src(width as u32, height as u32, 2, &source);
        for radius in [6u32, 7, 8, 15, 16, 31] {
            for border in [
                BorderMode::Clamp,
                BorderMode::Reflect101,
                BorderMode::Constant(255),
                BorderMode::Transparent,
            ] {
                let blurred =
                    gaussian_apply_bytes(&src, width, height, BlurConfig { radius, border });
                // The clamped 4-neighbour Laplacian of the blurred image.
                let at = |x: usize, y: usize| i16::from(blurred[y * width + x]);
                let mut expected = vec![0u8; width * height];
                for y in 0..height {
                    for x in 0..width {
                        let response = 4 * at(x, y)
                            - at(x, y.saturating_sub(1))
                            - at(x, (y + 1).min(height - 1))
                            - at(x.saturating_sub(1), y)
                            - at((x + 1).min(width - 1), y);
                        expected[y * width + x] = response.unsigned_abs().min(255) as u8;
                    }
                }
                let mut log =
                    LaplacianOfGaussian::new(LaplacianOfGaussianConfig { radius, border });
                let mut dst = edge_dst(width as u32, height as u32, 3);
                for _ in 0..2 {
                    log.apply(EdgeArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })
                    .expect("log");
                }
                assert_eq!(
                    visible_luma_bytes(dst.as_frame(), width, height),
                    expected,
                    "LoG {radius} {border:?} pattern {pattern}"
                );
            }
        }
        // A saturated image has no edges at any radius.
        if pattern == 0 {
            for radius in [7u32, 16, 63] {
                let mut dst = edge_dst(width as u32, height as u32, 3);
                LaplacianOfGaussian::new(LaplacianOfGaussianConfig {
                    radius,
                    border: BorderMode::Clamp,
                })
                .apply(EdgeArgs {
                    src: (&src).into(),
                    dst: &mut dst,
                })
                .expect("log");
                assert_eq!(
                    visible_luma_bytes(dst.as_frame(), width, height),
                    vec![0u8; width * height],
                    "LoG {radius} flat"
                );
            }
        }
    }
}

/// Past radius 63 both ops refuse, as `GaussianBlur` does.
#[test]
fn dog_and_log_refuse_a_radius_above_63() {
    let src = luma_src(4, 3, 0, &[200; 12]);
    let mut dst = luma_dst(4, 3, 0);
    assert!(
        DifferenceOfGaussians::new(DifferenceOfGaussiansConfig {
            small_radius: 1,
            large_radius: 64,
            border: BorderMode::Clamp,
        })
        .apply(FrameToFrameArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .is_err()
    );
    let mut dst = edge_dst(4, 3, 0);
    assert!(
        LaplacianOfGaussian::new(LaplacianOfGaussianConfig {
            radius: 64,
            border: BorderMode::Reflect101,
        })
        .apply(EdgeArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .is_err()
    );
}
