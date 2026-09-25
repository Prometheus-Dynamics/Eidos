use super::*;

fn expected_encoded_absolute_difference_backend(
    prev: eidos_frame::LumaSourceKind,
    current: eidos_frame::LumaSourceKind,
) -> CvBackendKind {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if matches!(
        (prev, current),
        (
            eidos_frame::LumaSourceKind::Yuyv,
            eidos_frame::LumaSourceKind::Yuyv
        )
    ) && eidos_core::detected_neon_features().supports(eidos_core::NeonFeature::Neon)
    {
        return CvBackendKind::Neon;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if let (
        eidos_frame::LumaSourceKind::PackedColor(prev_channels),
        eidos_frame::LumaSourceKind::PackedColor(current_channels),
    ) = (prev, current)
        && prev_channels == current_channels
        && eidos_core::detected_neon_features().supports(eidos_core::NeonFeature::Neon)
    {
        return CvBackendKind::Neon;
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        let features = eidos_core::detected_x86_features();
        match (prev, current) {
            (eidos_frame::LumaSourceKind::Yuyv, eidos_frame::LumaSourceKind::Yuyv)
                if features.supports(eidos_core::X86Feature::Sse2) =>
            {
                return CvBackendKind::X86Sse2;
            }
            (
                eidos_frame::LumaSourceKind::PackedColor(prev_channels),
                eidos_frame::LumaSourceKind::PackedColor(current_channels),
            ) if prev_channels == current_channels
                && features.supports(eidos_core::X86Feature::Ssse3) =>
            {
                if prev_channels.bytes_per_pixel() == 4
                    && features.supports(eidos_core::X86Feature::Avx2)
                {
                    return CvBackendKind::X86Avx2;
                }
                return CvBackendKind::X86Ssse3;
            }
            _ => {}
        }
    }
    let _ = (prev, current);
    CvBackendKind::ScalarSpecialized
}

#[test]
fn absolute_difference_matches_oracle_across_bench_fixture_patterns() {
    let width = 17;
    let height = 9;
    let size = FixtureSize { width, height };
    let patterns = [
        (
            "gradient",
            FixturePattern::SubpixelGradient {
                origin: 17,
                x_step: 3,
                y_step: 5,
            },
            FixturePattern::SubpixelGradient {
                origin: 23,
                x_step: 5,
                y_step: 7,
            },
        ),
        (
            "random",
            FixturePattern::DeterministicNoise {
                seed: 0xE1D0_2026,
                low: 0,
                high: 255,
            },
            FixturePattern::DeterministicNoise {
                seed: 0x51CE_2026,
                low: 0,
                high: 255,
            },
        ),
        (
            "sparse",
            FixturePattern::SingleRect {
                rect: RectI {
                    x: 4,
                    y: 2,
                    width: 3,
                    height: 2,
                },
                value: 255,
                background: 0,
            },
            FixturePattern::SingleRect {
                rect: RectI {
                    x: 7,
                    y: 4,
                    width: 4,
                    height: 3,
                },
                value: 192,
                background: 8,
            },
        ),
        (
            "dense",
            FixturePattern::Checkerboard {
                tile: 3,
                low: 16,
                high: 240,
            },
            FixturePattern::Checkerboard {
                tile: 3,
                low: 240,
                high: 16,
            },
        ),
        (
            "equal_rows",
            FixturePattern::SubpixelGradient {
                origin: 31,
                x_step: 0,
                y_step: 7,
            },
            FixturePattern::SubpixelGradient {
                origin: 41,
                x_step: 0,
                y_step: 11,
            },
        ),
        (
            "flat",
            FixturePattern::Solid(127),
            FixturePattern::Solid(191),
        ),
        (
            "camera_frame",
            FixturePattern::BlurSpot {
                center: PointF { x: 7.14, y: 3.42 },
                radius: 7.65,
                high: 224,
                low: 24,
            },
            FixturePattern::BlurSpot {
                center: PointF { x: 9.35, y: 5.22 },
                radius: 6.25,
                high: 208,
                low: 32,
            },
        ),
    ];

    for (name, prev_pattern, current_pattern) in patterns {
        let prev = FrameFixture::new(size)
            .format(FixtureFormat::Bgr3)
            .stride_padding(3)
            .pattern(prev_pattern)
            .build()
            .expect("prev");
        let current = FrameFixture::new(size)
            .format(FixtureFormat::Bgr3)
            .stride_padding(5)
            .pattern(current_pattern)
            .build()
            .expect("current");
        let prev_luma = visible_packed_luma_bytes(&prev, FixtureFormat::Bgr3, width, height);
        let current_luma = visible_packed_luma_bytes(&current, FixtureFormat::Bgr3, width, height);
        let expected = prev_luma
            .iter()
            .zip(&current_luma)
            .map(|(prev, current)| current.abs_diff(*prev))
            .collect::<Vec<_>>();
        let mut dst = heatmap(width, height, 2);

        AbsoluteDifference::new(eidos_frame::LumaPolicy::PreferNative)
            .apply(AbsoluteDifferenceArgs {
                prev: &prev,
                current: &current,
                dst: &mut dst,
            })
            .expect("absolute difference");

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), width as usize, height as usize),
            expected,
            "fixture {name}"
        );
        let plane = dst.as_frame().planes().pop().expect("dst plane");
        for y in 0..height as usize {
            let padding = &plane.data()
                [y * plane.stride() + width as usize..y * plane.stride() + plane.stride()];
            assert_eq!(padding, &[0xA5; 2], "fixture {name} row {y} padding");
        }
    }
}

#[test]
fn absolute_difference_tight_native_planes_match_strided_routes_and_metrics() {
    let width = 18usize;
    let height = 10usize;
    let size = FixtureSize {
        width: width as u32,
        height: height as u32,
    };

    for prev_format in [FixtureFormat::R8, FixtureFormat::Grey, FixtureFormat::Nv12] {
        let prev = FrameFixture::new(size)
            .format(prev_format)
            .pattern(FixturePattern::DeterministicNoise {
                seed: 0xa8d1_0000 ^ prev_format.fourcc().to_u32(),
                low: 0,
                high: 255,
            })
            .build()
            .expect("previous native frame");
        for current_format in [FixtureFormat::R8, FixtureFormat::Grey, FixtureFormat::Nv12] {
            let current = FrameFixture::new(size)
                .format(current_format)
                .pattern(FixturePattern::DeterministicNoise {
                    seed: 0xa8d2_0000 ^ current_format.fourcc().to_u32(),
                    low: 0,
                    high: 255,
                })
                .build()
                .expect("current native frame");
            let prev_rows = prev.visible_rows(0).expect("previous rows");
            let current_rows = current.visible_rows(0).expect("current rows");
            let mut expected = Vec::with_capacity(width * height);
            for y in 0..height {
                expected.extend(
                    prev_rows
                        .row(y)
                        .expect("previous row")
                        .data()
                        .iter()
                        .zip(current_rows.row(y).expect("current row").data())
                        .map(|(prev, current)| current.abs_diff(*prev)),
                );
            }

            for output_format in [FixtureFormat::R8, FixtureFormat::Grey] {
                let mut tight = eidos_core::HeatMapFrame::from_frame_unchecked(
                    FrameFixture::new(size)
                        .format(output_format)
                        .build()
                        .expect("tight heatmap"),
                );
                let mut strided = eidos_core::HeatMapFrame::from_frame_unchecked(
                    FrameFixture::new(size)
                        .format(output_format)
                        .stride_padding(5)
                        .build()
                        .expect("strided heatmap"),
                );
                let mut tight_op = AbsoluteDifference::new(eidos_frame::LumaPolicy::PreferNative)
                    .with_metrics_level(CvMetricsLevel::Summary);
                let mut strided_op = AbsoluteDifference::new(eidos_frame::LumaPolicy::PreferNative)
                    .with_metrics_level(CvMetricsLevel::Summary);

                tight_op
                    .apply(AbsoluteDifferenceArgs {
                        prev: &prev,
                        current: &current,
                        dst: &mut tight,
                    })
                    .expect("tight absolute difference");
                strided_op
                    .apply(AbsoluteDifferenceArgs {
                        prev: &prev,
                        current: &current,
                        dst: &mut strided,
                    })
                    .expect("strided absolute difference");

                let tight_bytes = visible_luma_bytes(tight.as_frame(), width, height);
                let strided_bytes = visible_luma_bytes(strided.as_frame(), width, height);
                assert_eq!(tight_bytes, expected);
                assert_eq!(strided_bytes, expected);
                assert_eq!(tight_bytes, strided_bytes);
                assert_eq!(tight_op.metrics().selected_path, CvPathKind::Native);
                assert_eq!(strided_op.metrics().selected_path, CvPathKind::Native);
                assert_eq!(
                    tight_op.metrics().selected_backend,
                    strided_op.metrics().selected_backend
                );
                #[cfg(all(feature = "simd", not(any(feature = "x86", feature = "neon"))))]
                assert_eq!(
                    tight_op.metrics().selected_backend,
                    if eidos_frame::row_kernels::simd::is_preferred_u8_backend() {
                        CvBackendKind::PortableSimd
                    } else {
                        CvBackendKind::ScalarSpecialized
                    }
                );
                assert_eq!(
                    tight_op.metrics().selected_parallelism,
                    CvParallelismKind::Serial
                );
                assert_eq!(
                    strided_op.metrics().selected_parallelism,
                    CvParallelismKind::Serial
                );
                assert_eq!(tight_op.metrics().worker_threads, 1);
                assert_eq!(strided_op.metrics().worker_threads, 1);
                assert_eq!(
                    tight_op.metrics().counters.input_pixels_read,
                    (width * height * 2) as u64
                );
                assert_eq!(
                    tight_op.metrics().counters.output_pixels_written,
                    (width * height) as u64
                );

                let plane = strided
                    .as_frame()
                    .planes()
                    .pop()
                    .expect("strided output plane");
                for row in plane.data().chunks_exact(width + 5) {
                    assert!(row[width..].iter().all(|value| *value == 0xa5));
                }
            }
        }
    }
}

#[test]
fn absolute_difference_tight_encoded_planes_match_strided_routes_and_metrics() {
    let width = 18usize;
    let height = 10usize;
    let size = FixtureSize {
        width: width as u32,
        height: height as u32,
    };
    let packed_formats = [
        FixtureFormat::Rgb3,
        FixtureFormat::Rgb3FourCc,
        FixtureFormat::Bgr3,
        FixtureFormat::Bg24,
        FixtureFormat::Rgba,
        FixtureFormat::Bgra,
    ];
    let mut format_pairs = vec![(FixtureFormat::Yuyv, FixtureFormat::Yuyv)];
    for prev_format in packed_formats {
        for current_format in packed_formats {
            format_pairs.push((prev_format, current_format));
        }
    }

    for (prev_format, current_format) in format_pairs {
        let prev = FrameFixture::new(size)
            .format(prev_format)
            .pattern(FixturePattern::DeterministicNoise {
                seed: 0xa8d4_0000 ^ prev_format.fourcc().to_u32(),
                low: 0,
                high: 255,
            })
            .build()
            .expect("previous encoded frame");
        let current = FrameFixture::new(size)
            .format(current_format)
            .pattern(FixturePattern::DeterministicNoise {
                seed: 0xa8d5_0000 ^ current_format.fourcc().to_u32(),
                low: 0,
                high: 255,
            })
            .build()
            .expect("current encoded frame");
        let prev_rows = eidos_frame::luma_source(&prev, eidos_frame::LumaPolicy::PreferNative)
            .expect("previous luma source")
            .rows()
            .expect("previous luma rows");
        let current_rows =
            eidos_frame::luma_source(&current, eidos_frame::LumaPolicy::PreferNative)
                .expect("current luma source")
                .rows()
                .expect("current luma rows");
        let mut expected = Vec::with_capacity(width * height);
        for y in 0..height {
            let prev_row = prev_rows.row(y).expect("previous luma row");
            let current_row = current_rows.row(y).expect("current luma row");
            for x in 0..width {
                expected.push(
                    current_row
                        .value(x)
                        .expect("current luma")
                        .abs_diff(prev_row.value(x).expect("previous luma")),
                );
            }
        }

        for output_format in [FixtureFormat::R8, FixtureFormat::Grey] {
            let mut tight = eidos_core::HeatMapFrame::from_frame_unchecked(
                FrameFixture::new(size)
                    .format(output_format)
                    .build()
                    .expect("tight heatmap"),
            );
            let mut strided = eidos_core::HeatMapFrame::from_frame_unchecked(
                FrameFixture::new(size)
                    .format(output_format)
                    .stride_padding(5)
                    .build()
                    .expect("strided heatmap"),
            );
            let mut tight_op = AbsoluteDifference::new(eidos_frame::LumaPolicy::PreferNative)
                .with_metrics_level(CvMetricsLevel::Summary);
            let mut strided_op = AbsoluteDifference::new(eidos_frame::LumaPolicy::PreferNative)
                .with_metrics_level(CvMetricsLevel::Summary);

            tight_op
                .apply(AbsoluteDifferenceArgs {
                    prev: &prev,
                    current: &current,
                    dst: &mut tight,
                })
                .expect("tight encoded absolute difference");
            strided_op
                .apply(AbsoluteDifferenceArgs {
                    prev: &prev,
                    current: &current,
                    dst: &mut strided,
                })
                .expect("strided encoded absolute difference");

            let tight_bytes = visible_luma_bytes(tight.as_frame(), width, height);
            let strided_bytes = visible_luma_bytes(strided.as_frame(), width, height);
            assert_eq!(tight_bytes, expected);
            assert_eq!(strided_bytes, expected);
            assert_eq!(tight_bytes, strided_bytes);
            assert_eq!(tight_op.metrics().selected_path, CvPathKind::DerivedLuma);
            assert_eq!(strided_op.metrics().selected_path, CvPathKind::DerivedLuma);
            assert_eq!(
                tight_op.metrics().selected_backend,
                strided_op.metrics().selected_backend
            );
            assert_eq!(
                tight_op.metrics().selected_backend,
                expected_encoded_absolute_difference_backend(prev_rows.kind(), current_rows.kind(),),
                "backend mismatch for {prev_format:?} -> {current_format:?}",
            );
            assert_eq!(
                tight_op.metrics().selected_parallelism,
                CvParallelismKind::Serial
            );
            assert_eq!(
                strided_op.metrics().selected_parallelism,
                CvParallelismKind::Serial
            );
            assert_eq!(tight_op.metrics().worker_threads, 1);
            assert_eq!(strided_op.metrics().worker_threads, 1);

            let plane = strided
                .as_frame()
                .planes()
                .pop()
                .expect("strided output plane");
            for row in plane.data().chunks_exact(width + 5) {
                assert!(row[width..].iter().all(|value| *value == 0xa5));
            }
        }
    }
}

#[cfg(feature = "rayon")]
#[test]
fn absolute_difference_large_tight_native_planes_keep_auto_rayon() {
    let width = 512usize;
    let height = 512usize;
    let size = FixtureSize {
        width: width as u32,
        height: height as u32,
    };
    let prev = FrameFixture::new(size)
        .format(FixtureFormat::Grey)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0xa8d3_0001,
            low: 0,
            high: 255,
        })
        .build()
        .expect("tight previous frame");
    let current = FrameFixture::new(size)
        .format(FixtureFormat::Nv12)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0xa8d3_0002,
            low: 0,
            high: 255,
        })
        .build()
        .expect("tight current frame");
    let prev_data = prev
        .try_as_contiguous_visible_plane(0)
        .expect("previous plane")
        .expect("tight previous data");
    let current_data = current
        .try_as_contiguous_visible_plane(0)
        .expect("current plane")
        .expect("tight current data");
    let expected: Vec<_> = prev_data
        .iter()
        .zip(current_data)
        .map(|(prev, current)| current.abs_diff(*prev))
        .collect();
    let mut dst = heatmap(width as u32, height as u32, 0);
    let mut op = AbsoluteDifference::new(eidos_frame::LumaPolicy::PreferNative)
        .with_metrics_level(CvMetricsLevel::Summary);
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("pool");

    pool.install(|| {
        op.apply(AbsoluteDifferenceArgs {
            prev: &prev,
            current: &current,
            dst: &mut dst,
        })
    })
    .expect("parallel tight absolute difference");

    assert_eq!(
        dst.as_frame()
            .try_as_contiguous_visible_plane(0)
            .expect("destination plane")
            .expect("tight destination"),
        expected
    );
    assert_eq!(op.metrics().selected_path, CvPathKind::Native);
    assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Rayon);
    assert_eq!(op.metrics().worker_threads, 2);
}

#[test]
fn frame_difference_metrics_report_derived_luma_policy_and_supported_paths() {
    let path = cv_path_declaration(FrameDifference::supported_paths(), FourCc::BGR3, FourCc::R8)
        .expect("BGR3 path");
    assert_eq!(path.path_kind, CvPathKind::DerivedLuma);
    assert_eq!(path.io_shape.input_reads_per_pixel, 6);
    assert_eq!(path.io_shape.output_writes_per_pixel, 1);

    let prev = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(0))
    .build()
    .expect("prev");
    let current = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("current");
    let mut dst = motion_mask(2, 1, 0);
    let mut op = FrameDifference::new(FrameDifferenceConfig {
        threshold: 100,
        ..FrameDifferenceConfig::default()
    })
    .with_metrics_level(CvMetricsLevel::Summary);

    op.apply(FrameDifferenceArgs {
        prev: &prev,
        current: &current,
        dst: &mut dst,
    })
    .expect("difference");

    assert_eq!(op.metrics().selected_path, CvPathKind::DerivedLuma);
    assert_eq!(op.metrics().counters.previous_input_bytes_read, 6);
    assert_eq!(op.metrics().counters.input_bytes_read, 6);
    assert_eq!(op.metrics().counters.output_bytes_written, 2);
    assert_eq!(
        op.metrics().events[0].kind,
        CvEventKind::SelectedDerivedLumaPath
    );

    op.set_path_policy(CvPathPolicy::RequireNative);
    let err = op
        .apply(FrameDifferenceArgs {
            prev: &prev,
            current: &current,
            dst: &mut dst,
        })
        .expect_err("derived path should fail when native is required");
    assert!(matches!(err, EidosError::OperationFailed { .. }));
    assert_eq!(op.metrics().counters.fallback_paths, 1);
    assert_eq!(
        op.metrics().events[0].kind,
        CvEventKind::PathRejectedByPolicy
    );
}

#[test]
fn frame_difference_reads_packed_bgr_luma_without_gray_copy() {
    let prev = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(0))
    .build()
    .expect("prev");
    let current = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("current");
    let mut dst = motion_mask(2, 1, 2);

    FrameDifference::new(FrameDifferenceConfig {
        threshold: 100,
        ..FrameDifferenceConfig::default()
    })
    .apply(FrameDifferenceArgs {
        prev: &prev,
        current: &current,
        dst: &mut dst,
    })
    .expect("difference");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..2], &[255, 255]);
    assert_eq!(&plane.data()[2..4], &[0xA5, 0xA5]);
}

#[test]
fn frame_difference_modes_match_packed_luma_oracle_for_layout_pairs() {
    let prev_pixels = [
        Rgb8 {
            r: 10,
            g: 20,
            b: 30,
        },
        Rgb8 {
            r: 90,
            g: 10,
            b: 40,
        },
        Rgb8 {
            r: 30,
            g: 160,
            b: 80,
        },
        Rgb8 {
            r: 220,
            g: 70,
            b: 15,
        },
        Rgb8 {
            r: 80,
            g: 90,
            b: 100,
        },
        Rgb8 {
            r: 5,
            g: 180,
            b: 220,
        },
        Rgb8 {
            r: 140,
            g: 30,
            b: 210,
        },
        Rgb8 {
            r: 240,
            g: 240,
            b: 10,
        },
        Rgb8 {
            r: 12,
            g: 34,
            b: 56,
        },
        Rgb8 {
            r: 200,
            g: 120,
            b: 30,
        },
        Rgb8 {
            r: 60,
            g: 220,
            b: 90,
        },
        Rgb8 {
            r: 180,
            g: 25,
            b: 75,
        },
    ];
    let current_pixels = [
        Rgb8 {
            r: 60,
            g: 20,
            b: 30,
        },
        Rgb8 {
            r: 70,
            g: 10,
            b: 40,
        },
        Rgb8 {
            r: 30,
            g: 120,
            b: 80,
        },
        Rgb8 {
            r: 230,
            g: 180,
            b: 15,
        },
        Rgb8 {
            r: 20,
            g: 90,
            b: 100,
        },
        Rgb8 {
            r: 5,
            g: 220,
            b: 220,
        },
        Rgb8 {
            r: 180,
            g: 30,
            b: 210,
        },
        Rgb8 {
            r: 200,
            g: 240,
            b: 10,
        },
        Rgb8 {
            r: 12,
            g: 80,
            b: 56,
        },
        Rgb8 {
            r: 200,
            g: 60,
            b: 30,
        },
        Rgb8 {
            r: 90,
            g: 220,
            b: 90,
        },
        Rgb8 {
            r: 130,
            g: 25,
            b: 75,
        },
    ];
    let cases = [
        (FixtureFormat::Rgb3, FixtureFormat::Rgb3),
        (FixtureFormat::Bgr3, FixtureFormat::Bgr3),
        (FixtureFormat::Rgba, FixtureFormat::Bgra),
        (FixtureFormat::Bgra, FixtureFormat::Rgba),
    ];
    let modes = [
        DifferenceMode::Absolute,
        DifferenceMode::CurrentBrighter,
        DifferenceMode::CurrentDarker,
    ];

    for (prev_format, current_format) in cases {
        let mut prev = packed_frame(prev_format, 4, 3, 3, &prev_pixels);
        let mut current = packed_frame(current_format, 4, 3, 5, &current_pixels);
        for mode in modes {
            let mut dst = motion_mask(4, 3, 2);

            FrameDifference::new(FrameDifferenceConfig {
                threshold: 24,
                mode,
                ..FrameDifferenceConfig::default()
            })
            .apply(FrameDifferenceArgs {
                prev: &prev,
                current: &current,
                dst: &mut dst,
            })
            .expect("difference");

            let expected = frame_difference_oracle(&prev_pixels, &current_pixels, mode, 24);
            assert_eq!(
                visible_luma_bytes(dst.as_frame(), 4, 3),
                expected,
                "prev {prev_format:?} current {current_format:?} mode {mode:?}"
            );
        }

        // Keep the frames mutable within the loop so this test fails if the
        // operation accidentally mutates either source.
        write_packed_pixels(&mut prev, prev_format, 4, &prev_pixels);
        write_packed_pixels(&mut current, current_format, 4, &current_pixels);
    }
}

#[test]
fn frame_difference_tight_planes_match_luma_oracle_for_every_declared_layout_and_mode() {
    let width = 34u32;
    let height = 6u32;
    let size = FixtureSize { width, height };
    let formats = [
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
    ];
    let modes = [
        DifferenceMode::Absolute,
        DifferenceMode::CurrentBrighter,
        DifferenceMode::CurrentDarker,
    ];

    for format in formats {
        let prev = FrameFixture::new(size)
            .format(format)
            .pattern(FixturePattern::DeterministicNoise {
                seed: 0x51ce_1001,
                low: 0,
                high: 255,
            })
            .build()
            .expect("tight previous frame");
        let current = FrameFixture::new(size)
            .format(format)
            .pattern(FixturePattern::DeterministicNoise {
                seed: 0x51ce_2002,
                low: 0,
                high: 255,
            })
            .build()
            .expect("tight current frame");
        let prev_rows = eidos_frame::luma_source(&prev, eidos_frame::LumaPolicy::PreferNative)
            .expect("previous luma source")
            .rows()
            .expect("previous luma rows");
        let current_rows =
            eidos_frame::luma_source(&current, eidos_frame::LumaPolicy::PreferNative)
                .expect("current luma source")
                .rows()
                .expect("current luma rows");
        let prev_before: Vec<_> = prev
            .planes()
            .into_iter()
            .map(|plane| plane.data().to_vec())
            .collect();
        let current_before: Vec<_> = current
            .planes()
            .into_iter()
            .map(|plane| plane.data().to_vec())
            .collect();

        for mode in modes {
            let mut expected = Vec::with_capacity(width as usize * height as usize);
            for y in 0..height as usize {
                let prev_row = prev_rows.row(y).expect("previous row");
                let current_row = current_rows.row(y).expect("current row");
                for x in 0..width as usize {
                    let prev = prev_row.value(x).expect("previous luma");
                    let current = current_row.value(x).expect("current luma");
                    let delta = match mode {
                        DifferenceMode::Absolute => current.abs_diff(prev),
                        DifferenceMode::CurrentBrighter => current.saturating_sub(prev),
                        DifferenceMode::CurrentDarker => prev.saturating_sub(current),
                    };
                    expected.push(0u8.wrapping_sub((delta > 16) as u8));
                }
            }

            for output_format in [FixtureFormat::R8, FixtureFormat::Grey] {
                let mut dst = MotionMask::from_frame_unchecked(
                    FrameFixture::new(size)
                        .format(output_format)
                        .build()
                        .expect("tight destination"),
                );
                let mut op = FrameDifference::new(FrameDifferenceConfig {
                    threshold: 16,
                    mode,
                    ..FrameDifferenceConfig::default()
                })
                .with_metrics_level(CvMetricsLevel::Summary);

                op.apply(FrameDifferenceArgs {
                    prev: &prev,
                    current: &current,
                    dst: &mut dst,
                })
                .expect("tight frame difference");

                assert_eq!(
                    visible_luma_bytes(dst.as_frame(), width as usize, height as usize),
                    expected,
                    "input {format:?}, output {output_format:?}, mode {mode:?}"
                );
                assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Serial);
                assert_eq!(op.metrics().worker_threads, 1);
            }
        }

        assert_eq!(
            prev.planes()
                .into_iter()
                .map(|plane| plane.data().to_vec())
                .collect::<Vec<_>>(),
            prev_before,
            "previous source changed for {format:?}"
        );
        assert_eq!(
            current
                .planes()
                .into_iter()
                .map(|plane| plane.data().to_vec())
                .collect::<Vec<_>>(),
            current_before,
            "current source changed for {format:?}"
        );
    }
}

#[test]
fn frame_difference_tight_cross_layout_pairs_match_luma_oracle_for_every_mode() {
    let width = 34u32;
    let height = 6u32;
    let size = FixtureSize { width, height };
    let cases = [
        (FixtureFormat::R8, FixtureFormat::Nv12),
        (FixtureFormat::Nv12, FixtureFormat::Grey),
        (FixtureFormat::Rgb3, FixtureFormat::Bgra),
        (FixtureFormat::Rgba, FixtureFormat::Bgr3),
    ];

    for (prev_format, current_format) in cases {
        let prev = FrameFixture::new(size)
            .format(prev_format)
            .pattern(FixturePattern::DeterministicNoise {
                seed: 0x51ce_3003,
                low: 0,
                high: 255,
            })
            .build()
            .expect("tight cross-layout previous frame");
        let current = FrameFixture::new(size)
            .format(current_format)
            .pattern(FixturePattern::DeterministicNoise {
                seed: 0x51ce_4004,
                low: 0,
                high: 255,
            })
            .build()
            .expect("tight cross-layout current frame");
        let prev_rows = eidos_frame::luma_source(&prev, eidos_frame::LumaPolicy::PreferNative)
            .expect("previous source")
            .rows()
            .expect("previous rows");
        let current_rows =
            eidos_frame::luma_source(&current, eidos_frame::LumaPolicy::PreferNative)
                .expect("current source")
                .rows()
                .expect("current rows");

        for mode in [
            DifferenceMode::Absolute,
            DifferenceMode::CurrentBrighter,
            DifferenceMode::CurrentDarker,
        ] {
            let mut expected = Vec::with_capacity(width as usize * height as usize);
            for y in 0..height as usize {
                let prev_row = prev_rows.row(y).expect("previous row");
                let current_row = current_rows.row(y).expect("current row");
                for x in 0..width as usize {
                    let prev = prev_row.value(x).expect("previous luma");
                    let current = current_row.value(x).expect("current luma");
                    let delta = match mode {
                        DifferenceMode::Absolute => current.abs_diff(prev),
                        DifferenceMode::CurrentBrighter => current.saturating_sub(prev),
                        DifferenceMode::CurrentDarker => prev.saturating_sub(current),
                    };
                    expected.push(0u8.wrapping_sub((delta > 16) as u8));
                }
            }

            let mut dst = motion_mask(width, height, 0);
            FrameDifference::new(FrameDifferenceConfig {
                threshold: 16,
                mode,
                ..FrameDifferenceConfig::default()
            })
            .apply(FrameDifferenceArgs {
                prev: &prev,
                current: &current,
                dst: &mut dst,
            })
            .expect("tight cross-layout frame difference");

            assert_eq!(
                dst.as_frame()
                    .try_as_contiguous_visible_plane(0)
                    .expect("destination plane")
                    .expect("tight destination"),
                expected,
                "previous {prev_format:?}, current {current_format:?}, mode {mode:?}"
            );
        }
    }
}

#[test]
fn frame_difference_mixed_tight_source_kinds_keep_the_generic_fallback_exact() {
    let width = 18u32;
    let height = 4u32;
    let size = FixtureSize { width, height };
    let cases = [
        (FixtureFormat::R8, FixtureFormat::Bgr3),
        (FixtureFormat::Nv12, FixtureFormat::Yuyv),
        (FixtureFormat::Yuyv, FixtureFormat::Rgba),
        (FixtureFormat::Rgb3, FixtureFormat::Grey),
    ];

    for (prev_format, current_format) in cases {
        let prev = FrameFixture::new(size)
            .format(prev_format)
            .pattern(FixturePattern::SubpixelGradient {
                origin: 7,
                x_step: 11,
                y_step: 17,
            })
            .build()
            .expect("mixed previous frame");
        let current = FrameFixture::new(size)
            .format(current_format)
            .pattern(FixturePattern::SubpixelGradient {
                origin: 29,
                x_step: 5,
                y_step: 23,
            })
            .build()
            .expect("mixed current frame");
        let prev_rows = eidos_frame::luma_source(&prev, eidos_frame::LumaPolicy::PreferNative)
            .expect("previous source")
            .rows()
            .expect("previous rows");
        let current_rows =
            eidos_frame::luma_source(&current, eidos_frame::LumaPolicy::PreferNative)
                .expect("current source")
                .rows()
                .expect("current rows");

        for mode in [
            DifferenceMode::Absolute,
            DifferenceMode::CurrentBrighter,
            DifferenceMode::CurrentDarker,
        ] {
            let mut expected = Vec::with_capacity(width as usize * height as usize);
            for y in 0..height as usize {
                let prev_row = prev_rows.row(y).expect("previous row");
                let current_row = current_rows.row(y).expect("current row");
                for x in 0..width as usize {
                    let prev = prev_row.value(x).expect("previous luma");
                    let current = current_row.value(x).expect("current luma");
                    let delta = match mode {
                        DifferenceMode::Absolute => current.abs_diff(prev),
                        DifferenceMode::CurrentBrighter => current.saturating_sub(prev),
                        DifferenceMode::CurrentDarker => prev.saturating_sub(current),
                    };
                    expected.push(0u8.wrapping_sub((delta > 16) as u8));
                }
            }

            for dst_padding in [0usize, 3] {
                let mut dst = motion_mask(width, height, dst_padding);
                FrameDifference::new(FrameDifferenceConfig {
                    threshold: 16,
                    mode,
                    ..FrameDifferenceConfig::default()
                })
                .apply(FrameDifferenceArgs {
                    prev: &prev,
                    current: &current,
                    dst: &mut dst,
                })
                .expect("mixed frame difference");

                assert_eq!(
                    visible_luma_bytes(dst.as_frame(), width as usize, height as usize),
                    expected,
                    "previous {prev_format:?}, current {current_format:?}, mode {mode:?}, \
                     destination padding {dst_padding}"
                );
                let plane = dst.as_frame().planes().pop().expect("destination plane");
                for y in 0..height as usize {
                    let start = y * (width as usize + dst_padding) + width as usize;
                    assert!(
                        plane.data()[start..start + dst_padding]
                            .iter()
                            .all(|&byte| byte == 0xa5)
                    );
                }
            }
        }
    }
}

#[test]
fn frame_difference_handles_padded_non_native_luma_sources() {
    let prev = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .format(FixtureFormat::Rgba)
    .stride_padding(5)
    .pattern(FixturePattern::Solid(0))
    .build()
    .expect("prev");
    let current = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .format(FixtureFormat::Rgba)
    .stride_padding(7)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("current");
    let mut dst = motion_mask(3, 2, 1);

    FrameDifference::new(FrameDifferenceConfig {
        threshold: 100,
        mode: DifferenceMode::CurrentBrighter,
        ..FrameDifferenceConfig::default()
    })
    .apply(FrameDifferenceArgs {
        prev: &prev,
        current: &current,
        dst: &mut dst,
    })
    .expect("difference");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..3], &[255, 255, 255]);
    assert_eq!(&plane.data()[3..4], &[0xA5]);
    assert_eq!(&plane.data()[4..7], &[255, 255, 255]);
    assert_eq!(&plane.data()[7..8], &[0xA5]);
}

fn packed_frame(
    format: FixtureFormat,
    width: u32,
    height: u32,
    stride_padding: usize,
    pixels: &[Rgb8],
) -> FrameLease {
    let mut frame = FrameFixture::new(FixtureSize { width, height })
        .format(format)
        .stride_padding(stride_padding)
        .pattern(FixturePattern::Zero)
        .build()
        .expect("packed frame");
    write_packed_pixels(&mut frame, format, width as usize, pixels);
    frame
}

fn write_packed_pixels(
    frame: &mut FrameLease,
    format: FixtureFormat,
    width: usize,
    pixels: &[Rgb8],
) {
    let bpp = packed_bpp(format);
    let mut planes = frame.planes_mut();
    let mut plane = planes.pop().expect("plane");
    let stride = plane.stride();
    for (index, rgb) in pixels.iter().enumerate() {
        let y = index / width;
        let x = index % width;
        let offset = y * stride + x * bpp;
        match format {
            FixtureFormat::Rgb3 => {
                plane.data()[offset..offset + 3].copy_from_slice(&[rgb.r, rgb.g, rgb.b]);
            }
            FixtureFormat::Bgr3 => {
                plane.data()[offset..offset + 3].copy_from_slice(&[rgb.b, rgb.g, rgb.r]);
            }
            FixtureFormat::Rgba => {
                plane.data()[offset..offset + 4].copy_from_slice(&[rgb.r, rgb.g, rgb.b, 0xE1]);
            }
            FixtureFormat::Bgra => {
                plane.data()[offset..offset + 4].copy_from_slice(&[rgb.b, rgb.g, rgb.r, 0xE1]);
            }
            _ => panic!("unsupported packed test format"),
        }
    }
}

fn packed_bpp(format: FixtureFormat) -> usize {
    match format {
        FixtureFormat::Rgb3 | FixtureFormat::Bgr3 => 3,
        FixtureFormat::Rgba | FixtureFormat::Bgra => 4,
        _ => panic!("unsupported packed test format"),
    }
}

fn frame_difference_oracle(
    prev: &[Rgb8],
    current: &[Rgb8],
    mode: DifferenceMode,
    threshold: u8,
) -> Vec<u8> {
    prev.iter()
        .zip(current)
        .map(|(prev, current)| {
            let prev = rec601_luma(*prev);
            let current = rec601_luma(*current);
            let delta = match mode {
                DifferenceMode::Absolute => current.abs_diff(prev),
                DifferenceMode::CurrentBrighter => current.saturating_sub(prev),
                DifferenceMode::CurrentDarker => prev.saturating_sub(current),
            };
            if delta > threshold { 255 } else { 0 }
        })
        .collect()
}

fn rec601_luma(rgb: Rgb8) -> u8 {
    ((77u16 * u16::from(rgb.r) + 150u16 * u16::from(rgb.g) + 29u16 * u16::from(rgb.b)) >> 8) as u8
}

fn visible_luma_bytes(frame: &FrameLease, width: usize, height: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(width * height);
    let plane = frame.planes().pop().expect("plane");
    let stride = plane.stride();
    for y in 0..height {
        let start = y * stride;
        out.extend_from_slice(&plane.data()[start..start + width]);
    }
    out
}

fn visible_packed_luma_bytes(
    frame: &FrameLease,
    format: FixtureFormat,
    width: u32,
    height: u32,
) -> Vec<u8> {
    let width = width as usize;
    let height = height as usize;
    let bpp = packed_bpp(format);
    let plane = frame.planes().pop().expect("plane");
    let stride = plane.stride();
    let mut out = Vec::with_capacity(width.saturating_mul(height));
    for y in 0..height {
        for x in 0..width {
            let offset = y * stride + x * bpp;
            let data = plane.data();
            let rgb = match format {
                FixtureFormat::Rgb3 => Rgb8 {
                    r: data[offset],
                    g: data[offset + 1],
                    b: data[offset + 2],
                },
                FixtureFormat::Bgr3 => Rgb8 {
                    r: data[offset + 2],
                    g: data[offset + 1],
                    b: data[offset],
                },
                FixtureFormat::Rgba => Rgb8 {
                    r: data[offset],
                    g: data[offset + 1],
                    b: data[offset + 2],
                },
                FixtureFormat::Bgra => Rgb8 {
                    r: data[offset + 2],
                    g: data[offset + 1],
                    b: data[offset],
                },
                _ => panic!("unsupported packed test format"),
            };
            out.push(rec601_luma(rgb));
        }
    }
    out
}
