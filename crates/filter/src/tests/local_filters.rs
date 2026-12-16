use super::*;

#[test]
fn local_filters_cover_rank_min_max_mean_and_range_modes() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[10, 30, 90]));
    let mut min = luma_dst(3, 1, 0);
    let mut max = luma_dst(3, 1, 0);
    let mut mean = luma_dst(3, 1, 0);
    let mut range = luma_dst(3, 1, 0);
    let mut rank = luma_dst(3, 1, 0);

    for (mode, dst) in [
        (LocalFilterMode::Min, &mut min),
        (LocalFilterMode::Max, &mut max),
        (LocalFilterMode::Mean, &mut mean),
        (LocalFilterMode::Range, &mut range),
        (LocalFilterMode::Rank { rank: 100 }, &mut rank),
    ] {
        LocalFilter::new(LocalFilterConfig {
            radius: 1,
            mode,
            border: BorderMode::Clamp,
        })
        .apply(FrameToFrameArgs {
            src: (&src).into(),
            dst,
        })
        .expect("local filter");
    }

    assert_eq!(
        min.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[10, 10, 30]
    );
    assert_eq!(
        max.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[30, 90, 90]
    );
    assert_eq!(
        mean.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[17, 43, 70]
    );
    assert_eq!(
        range
            .as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[20, 80, 60]
    );
    assert_eq!(
        rank.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[30, 90, 90]
    );
}

#[test]
fn local_filter_metrics_report_native_path_and_scratch() {
    let src = luma_src(3, 1, 0, &[10, 30, 90]);
    let mut dst = luma_dst(3, 1, 0);
    let mut filter = LocalFilter::new(LocalFilterConfig {
        radius: 1,
        mode: LocalFilterMode::Range,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Detailed);

    filter
        .apply(FrameToFrameArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .expect("local filter");

    let metrics = filter.metrics();
    assert_eq!(metrics.operation_id, CvOperationId::FilterLocal);
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.selected_backend, CvBackendKind::ScalarSpecialized);
    assert_eq!(metrics.selected_parallelism, CvParallelismKind::Serial);
    assert_eq!(metrics.worker_threads, 1);
    assert_eq!(metrics.input_format, Some(FourCc::R8));
    assert_eq!(metrics.output_format, Some(FourCc::R8));
    assert_eq!(metrics.counters.input_pixels_read, 3);
    assert_eq!(metrics.counters.output_pixels_written, 3);
    assert_eq!(metrics.counters.input_bytes_read, 3);
    assert_eq!(metrics.counters.output_bytes_written, 3);
    assert_eq!(
        metrics.counters.scratch_high_water_bytes,
        filter.scratch_capacity_pixels()
    );
    assert_eq!(
        metrics
            .stage_timings
            .iter()
            .map(|stage| stage.stage_id)
            .collect::<Vec<_>>(),
        vec![1, 2]
    );
    let path = cv_path_declaration(LocalFilter::supported_paths(), FourCc::R8, FourCc::R8)
        .expect("native local-filter path");
    assert_eq!(path.operation_id, CvOperationId::FilterLocal);
    assert_eq!(path.path_kind, CvPathKind::Native);
}

#[test]
fn local_filters_match_full_frame_clamp_oracles() {
    crate::accel::conform_all(
        &[
            ("eidos.filter.filter_local", daedalus_accel::Backend::Neon32),
            ("eidos.filter.filter_local", daedalus_accel::Backend::Rvv),
            ("eidos.filter.filter_local", daedalus_accel::Backend::Neon64),
            (
                "eidos.filter.filter_local",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.filter.filter_local",
                daedalus_accel::Backend::X86Sse2,
            ),
            (
                "eidos.filter.filter_local_range_radius2",
                daedalus_accel::Backend::Neon32,
            ),
            (
                "eidos.filter.filter_local_range_radius2",
                daedalus_accel::Backend::Rvv,
            ),
            (
                "eidos.filter.filter_local_range_radius2",
                daedalus_accel::Backend::Neon64,
            ),
            (
                "eidos.filter.filter_local_range_radius2",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.filter.filter_local_range_radius2",
                daedalus_accel::Backend::X86Sse2,
            ),
        ],
        || {
            let source = [
                5, 30, 80, 120, 160, 20, 45, 90, 140, 180, 15, 60, 110, 150, 210, 35, 70, 100, 170,
                220,
            ];
            let src = luma_src(5, 4, 2, &source);

            for mode in [
                LocalFilterMode::Min,
                LocalFilterMode::Max,
                LocalFilterMode::Mean,
                LocalFilterMode::Range,
                LocalFilterMode::Median,
                LocalFilterMode::Rank { rank: 75 },
            ] {
                let mut dst = luma_dst(5, 4, 3);
                LocalFilter::new(LocalFilterConfig {
                    radius: 1,
                    mode,
                    border: BorderMode::Clamp,
                })
                .apply(FrameToFrameArgs {
                    src: (&src).into(),
                    dst: &mut dst,
                })
                .expect("local filter");

                assert_eq!(
                    visible_luma_bytes(dst.as_frame(), 5, 4),
                    local_filter_clamp_oracle(&source, 5, 4, 1, mode),
                    "mode {mode:?}"
                );
            }
        },
    );
}

#[test]
fn generic_local_min_max_mean_range_stream_without_window_scratch() {
    let source = [
        5, 30, 80, 120, 160, 20, 45, 90, 140, 180, 15, 60, 110, 150, 210, 35, 70, 100, 170, 220,
    ];
    let src = luma_src(5, 4, 2, &source);

    for mode in [
        LocalFilterMode::Min,
        LocalFilterMode::Max,
        LocalFilterMode::Mean,
        LocalFilterMode::Range,
    ] {
        let mut dst = luma_dst(5, 4, 3);
        let mut filter = LocalFilter::new(LocalFilterConfig {
            radius: 2,
            mode,
            border: BorderMode::Clamp,
        });
        filter
            .apply(FrameToFrameArgs {
                src: (&src).into(),
                dst: &mut dst,
            })
            .expect("local filter");

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), 5, 4),
            local_filter_clamp_oracle(&source, 5, 4, 2, mode),
            "mode {mode:?}"
        );
        if mode == LocalFilterMode::Mean {
            assert_eq!(filter.scratch_capacity_pixels(), 0);
        } else {
            assert!(filter.scratch_capacity_pixels() <= 10 * 5 + 5 * std::mem::size_of::<usize>());
        }
    }
}

#[test]
fn local_5x5_extrema_match_materialized_luma_oracle_for_every_supported_source() {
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
    let general_sizes = (1..=70)
        .map(|width| (width, 1 + width % 7))
        .chain([(1, 7), (130, 9), (1037, 5)])
        .collect::<Vec<_>>();
    let yuyv_sizes = [(2, 1), (2, 7), (4, 3), (6, 2), (18, 9), (66, 6)];
    let nv12_sizes = [(2, 2), (2, 8), (4, 4), (6, 2), (18, 10), (66, 6)];

    for format in formats {
        let sizes: &[(u32, u32)] = match format {
            FixtureFormat::Yuyv => &yuyv_sizes,
            FixtureFormat::Nv12 => &nv12_sizes,
            _ => general_sizes.as_slice(),
        };
        for &(width, height) in sizes {
            let src = FrameFixture::new(FixtureSize { width, height })
                .format(format)
                .stride_padding(7)
                .pattern(FixturePattern::DeterministicNoise {
                    seed: 0x5EED_5A17 ^ width ^ height.rotate_left(7),
                    low: 0,
                    high: 255,
                })
                .build()
                .expect("local 5x5 source");
            let source = materialized_luma_bytes(&src);
            let source_storage = src
                .planes()
                .iter()
                .map(|plane| plane.data().to_vec())
                .collect::<Vec<_>>();
            for mode in [
                LocalFilterMode::Min,
                LocalFilterMode::Max,
                LocalFilterMode::Range,
            ] {
                let expected =
                    local_filter_clamp_oracle(&source, width as usize, height as usize, 2, mode);
                for output_format in [FixtureFormat::R8, FixtureFormat::Grey] {
                    let mut dst = LumaFrame::from_frame_unchecked(
                        FrameFixture::new(FixtureSize { width, height })
                            .format(output_format)
                            .stride_padding(11)
                            .build()
                            .expect("local 5x5 destination"),
                    );
                    let mut filter = LocalFilter::new(LocalFilterConfig {
                        radius: 2,
                        mode,
                        border: BorderMode::Clamp,
                    })
                    .with_metrics_level(CvMetricsLevel::Summary);
                    filter
                        .apply(FrameToFrameArgs {
                            src: (&src).into(),
                            dst: &mut dst,
                        })
                        .expect("local 5x5 extrema");
                    assert_eq!(
                        filter.metrics().selected_backend,
                        expected_lane_rows_backend(width as usize, 0, width as usize),
                        "5x5 {mode:?} backend for {format:?} at {width}x{height}"
                    );

                    assert_eq!(
                        visible_luma_bytes(dst.as_frame(), width as usize, height as usize),
                        expected,
                        "5x5 {mode:?} mismatch for {format:?} -> {output_format:?} at {width}x{height}"
                    );
                    assert_luma_padding(dst.as_frame(), width as usize, height as usize, 0xA5);
                    for (plane, expected) in src.planes().iter().zip(&source_storage) {
                        assert_eq!(
                            plane.data(),
                            expected,
                            "5x5 {mode:?} modified {format:?} source storage"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn local_5x5_rolling_refill_populates_only_missing_rows_across_source_kinds() {
    use crate::blur::baseline::{Local5x5RowScratch, local_filter_5x5_min_max_range_row_pair};

    let cases = [
        (FixtureFormat::R8, 7u32, 7u32),
        (FixtureFormat::Nv12, 8, 8),
        (FixtureFormat::Yuyv, 8, 7),
        (FixtureFormat::Rgb3, 7, 7),
        (FixtureFormat::Rgba, 7, 7),
    ];
    for (format, width, height) in cases {
        let src = FrameFixture::new(FixtureSize { width, height })
            .format(format)
            .stride_padding(7)
            .pattern(FixturePattern::DeterministicNoise {
                seed: 0x5011_1A6E ^ width ^ height.rotate_left(5),
                low: 0,
                high: 255,
            })
            .build()
            .expect("rolling-refill source");
        let materialized = materialized_luma_bytes(&src);
        let luma = luma_source(&src, LumaPolicy::PreferNative).expect("rolling-refill luma");
        let rows = luma.rows().expect("rolling-refill rows");
        let width = width as usize;
        let height = height as usize;

        for mode in [
            LocalFilterMode::Min,
            LocalFilterMode::Max,
            LocalFilterMode::Range,
        ] {
            let expected = local_filter_clamp_oracle(&materialized, width, height, 2, mode);
            let mut scratch = Local5x5RowScratch::new(width, mode, rows.kind());
            assert!(
                scratch.horizontal_rows_are_aligned(),
                "{format:?} {mode:?} horizontal rows must be cache-line aligned"
            );
            for y in (0..height).step_by(2) {
                let mut first = vec![0; width];
                let mut second = vec![0; width];
                let second_dst = (y + 1 < height).then_some(second.as_mut_slice());
                local_filter_5x5_min_max_range_row_pair(
                    mode,
                    &rows,
                    y,
                    &mut first,
                    second_dst,
                    &mut scratch,
                )
                .expect("rolling-refill row pair");
                assert_eq!(
                    first,
                    expected[y * width..(y + 1) * width],
                    "{format:?} {mode:?} first row {y}"
                );
                if y + 1 < height {
                    assert_eq!(
                        second,
                        expected[(y + 1) * width..(y + 2) * width],
                        "{format:?} {mode:?} second row {}",
                        y + 1
                    );
                }
            }
            assert_eq!(
                scratch.horizontal_rows_populated(),
                height,
                "{format:?} {mode:?} should horizontally filter each source row exactly once"
            );
        }
    }
}

#[test]
fn local_5x5_native_extrema_specializations_match_oracles_and_roll_once() {
    crate::accel::conform_all(
        &[
            (
                "eidos.filter.filter_local_range_radius2",
                daedalus_accel::Backend::Neon32,
            ),
            (
                "eidos.filter.filter_local_range_radius2",
                daedalus_accel::Backend::Rvv,
            ),
            (
                "eidos.filter.filter_local_range_radius2",
                daedalus_accel::Backend::Neon64,
            ),
            (
                "eidos.filter.filter_local_range_radius2",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.filter.filter_local_range_radius2",
                daedalus_accel::Backend::X86Sse2,
            ),
        ],
        || {
            use crate::blur::baseline::{
                Local5x5RowScratch, local_filter_5x5_native_extrema_row_pair,
            };

            for (format, width, height) in [
                (FixtureFormat::R8, 17u32, 9u32),
                (FixtureFormat::Nv12, 18, 10),
            ] {
                let src = FrameFixture::new(FixtureSize { width, height })
                    .format(format)
                    .stride_padding(7)
                    .pattern(FixturePattern::DeterministicNoise {
                        seed: 0x51EC_1A17 ^ width ^ height.rotate_left(5),
                        low: 0,
                        high: 255,
                    })
                    .build()
                    .expect("native specialized source");
                let materialized = materialized_luma_bytes(&src);
                let luma = luma_source(&src, LumaPolicy::PreferNative)
                    .expect("native specialized source luma");
                let rows = luma.rows().expect("native specialized source rows");
                let width = width as usize;
                let height = height as usize;

                for mode in [LocalFilterMode::Min, LocalFilterMode::Max] {
                    let expected = local_filter_clamp_oracle(&materialized, width, height, 2, mode);
                    let mut scratch = Local5x5RowScratch::new(width, mode, rows.kind());
                    for y in (0..height).step_by(2) {
                        let mut first = vec![0; width];
                        let mut second = vec![0; width];
                        let second_dst = (y + 1 < height).then_some(second.as_mut_slice());
                        match mode {
                            LocalFilterMode::Min => {
                                local_filter_5x5_native_extrema_row_pair::<false>(
                                    &rows,
                                    y,
                                    &mut first,
                                    second_dst,
                                    &mut scratch,
                                )
                            }
                            LocalFilterMode::Max => {
                                local_filter_5x5_native_extrema_row_pair::<true>(
                                    &rows,
                                    y,
                                    &mut first,
                                    second_dst,
                                    &mut scratch,
                                )
                            }
                            _ => unreachable!(),
                        }
                        .expect("native specialized row pair");
                        assert_eq!(
                            first,
                            expected[y * width..(y + 1) * width],
                            "{format:?} {mode:?} first row {y}"
                        );
                        if y + 1 < height {
                            assert_eq!(
                                second,
                                expected[(y + 1) * width..(y + 2) * width],
                                "{format:?} {mode:?} second row {}",
                                y + 1
                            );
                        }
                    }
                    assert_eq!(
                        scratch.horizontal_rows_populated(),
                        height,
                        "{format:?} {mode:?} should horizontally filter each direct-luma row once"
                    );
                }
            }
        },
    );
}

#[test]
fn local_5x5_rolling_refill_resets_for_noncontiguous_worker_bands() {
    use crate::blur::baseline::{Local5x5RowScratch, local_filter_5x5_min_max_range_row_pair};

    const WIDTH: usize = 7;
    const HEIGHT: usize = 7;
    let src = FrameFixture::new(FixtureSize {
        width: WIDTH as u32,
        height: HEIGHT as u32,
    })
    .stride_padding(5)
    .pattern(FixturePattern::DeterministicNoise {
        seed: 0xBAAD_5EED,
        low: 0,
        high: 255,
    })
    .build()
    .expect("rolling-refill reset source");
    let materialized = materialized_luma_bytes(&src);
    let expected = local_filter_clamp_oracle(&materialized, WIDTH, HEIGHT, 2, LocalFilterMode::Min);
    let luma = luma_source(&src, LumaPolicy::PreferNative).expect("rolling-refill reset luma");
    let rows = luma.rows().expect("rolling-refill reset rows");
    let mut scratch = Local5x5RowScratch::new(WIDTH, LocalFilterMode::Min, rows.kind());

    // This covers every output row, but deliberately jumps between bands:
    // initialize in the middle, reset to the top, roll once, then reset to the
    // odd final row. Valid ring tags may be reused across either reset.
    for y in [4usize, 0, 2, 6] {
        let mut first = vec![0; WIDTH];
        let mut second = vec![0; WIDTH];
        let second_dst = (y + 1 < HEIGHT).then_some(second.as_mut_slice());
        local_filter_5x5_min_max_range_row_pair(
            LocalFilterMode::Min,
            &rows,
            y,
            &mut first,
            second_dst,
            &mut scratch,
        )
        .expect("noncontiguous rolling-refill row pair");
        assert_eq!(first, expected[y * WIDTH..(y + 1) * WIDTH]);
        if y + 1 < HEIGHT {
            assert_eq!(second, expected[(y + 1) * WIDTH..(y + 2) * WIDTH]);
        }
    }
    assert_eq!(
        scratch.horizontal_rows_populated(),
        HEIGHT + 1,
        "band resets should reuse valid tags and refill the one row evicted by the jump"
    );
}

#[test]
fn local_5x5_extrema_metrics_report_mode_and_source_aware_scratch() {
    use crate::blur::baseline::Local5x5RowScratch;

    const WIDTH: usize = 17;
    const HEIGHT: usize = 9;
    let cases = [
        (FixtureFormat::R8, LocalFilterMode::Min),
        (FixtureFormat::R8, LocalFilterMode::Range),
        (FixtureFormat::Bgr3, LocalFilterMode::Min),
        (FixtureFormat::Bgr3, LocalFilterMode::Range),
    ];

    for (format, mode) in cases {
        let src = FrameFixture::new(FixtureSize {
            width: WIDTH as u32,
            height: HEIGHT as u32,
        })
        .format(format)
        .stride_padding(7)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0x51A7_CAFE,
            low: 0,
            high: 255,
        })
        .build()
        .expect("local 5x5 metrics source");
        let source_kind = luma_source(&src, LumaPolicy::PreferNative)
            .expect("local 5x5 metrics luma")
            .rows()
            .expect("local 5x5 metrics rows")
            .kind();
        let expected_scratch =
            Local5x5RowScratch::required_capacity_bytes(WIDTH, mode, source_kind);
        let mut dst = luma_dst(WIDTH as u32, HEIGHT as u32, 9);
        let mut filter = LocalFilter::new(LocalFilterConfig {
            radius: 2,
            mode,
            border: BorderMode::Clamp,
        })
        .with_metrics_level(CvMetricsLevel::Detailed);
        filter
            .apply(FrameToFrameArgs {
                src: (&src).into(),
                dst: &mut dst,
            })
            .expect("local 5x5 metrics filter");

        assert_eq!(
            filter.metrics().selected_parallelism,
            CvParallelismKind::Serial
        );
        assert_eq!(filter.metrics().worker_threads, 1);
        assert_eq!(
            filter.metrics().counters.scratch_high_water_bytes,
            expected_scratch,
            "scratch mismatch for {format:?} {mode:?}"
        );
        assert_eq!(filter.scratch_capacity_pixels(), 0);
    }
}

#[test]
fn large_local_min_max_range_use_separable_clamp_path() {
    let source = [
        5, 30, 80, 120, 160, 200, 240, 20, 45, 90, 140, 180, 210, 230, 15, 60, 110, 150, 190, 215,
        235, 35, 70, 100, 170, 220, 225, 245, 10, 55, 95, 135, 175, 205, 250, 25, 65, 105, 145,
        185, 195, 255,
    ];
    let src = luma_src(7, 6, 2, &source);

    for mode in [
        LocalFilterMode::Min,
        LocalFilterMode::Max,
        LocalFilterMode::Range,
    ] {
        let mut dst = luma_dst(7, 6, 3);
        let mut filter = LocalFilter::new(LocalFilterConfig {
            radius: 3,
            mode,
            border: BorderMode::Clamp,
        });
        filter
            .apply(FrameToFrameArgs {
                src: (&src).into(),
                dst: &mut dst,
            })
            .expect("large local min/max filter");

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), 7, 6),
            local_filter_clamp_oracle(&source, 7, 6, 3, mode),
            "mode {mode:?}"
        );
        assert!(
            filter.scratch_capacity_pixels()
                <= source.len() * 4 + 13 * std::mem::size_of::<usize>(),
            "unexpected retained scratch for mode {mode:?}: {}",
            filter.scratch_capacity_pixels()
        );
    }
}

#[test]
fn local_window_filters_match_oracles_for_one_row_and_one_column() {
    let one_row = [9, 80, 12, 200, 33];
    let row_src = luma_src(5, 1, 2, &one_row);
    let mut gaussian_row = luma_dst(5, 1, 1);
    GaussianBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: (&row_src).into(),
        dst: &mut gaussian_row,
    })
    .expect("one-row gaussian blur");
    assert_eq!(
        visible_luma_bytes(gaussian_row.as_frame(), 5, 1),
        gaussian_3x3_clamp_oracle(&one_row, 5, 1)
    );

    let mut local_row = luma_dst(5, 1, 1);
    LocalFilter::new(LocalFilterConfig {
        radius: 1,
        mode: LocalFilterMode::Range,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: (&row_src).into(),
        dst: &mut local_row,
    })
    .expect("one-row local range");
    assert_eq!(
        visible_luma_bytes(local_row.as_frame(), 5, 1),
        local_filter_clamp_oracle(&one_row, 5, 1, 1, LocalFilterMode::Range)
    );

    let one_column = [9, 80, 12, 200, 33];
    let column_src = luma_src(1, 5, 2, &one_column);
    let mut median_column = luma_dst(1, 5, 2);
    MedianBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: (&column_src).into(),
        dst: &mut median_column,
    })
    .expect("one-column median blur");
    assert_eq!(
        visible_luma_bytes(median_column.as_frame(), 1, 5),
        median_blur_oracle(&one_column, 1, 5, 1)
    );
}

#[cfg(feature = "rayon")]
#[test]
fn local_filter_parallel_rows_match_serial_for_formats_modes_radii_and_borders() {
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
    let configs = [
        LocalFilterConfig {
            radius: 1,
            mode: LocalFilterMode::Median,
            border: BorderMode::Clamp,
        },
        LocalFilterConfig {
            radius: 2,
            mode: LocalFilterMode::Min,
            border: BorderMode::Clamp,
        },
        LocalFilterConfig {
            radius: 2,
            mode: LocalFilterMode::Max,
            border: BorderMode::Clamp,
        },
        LocalFilterConfig {
            radius: 2,
            mode: LocalFilterMode::Range,
            border: BorderMode::Clamp,
        },
        LocalFilterConfig {
            radius: 2,
            mode: LocalFilterMode::Rank { rank: 75 },
            border: BorderMode::Reflect101,
        },
    ];

    for format in [
        FixtureFormat::R8,
        FixtureFormat::Grey,
        FixtureFormat::Nv12,
        FixtureFormat::Yuyv,
    ] {
        let src = FrameFixture::new(FixtureSize {
            width: WIDTH as u32,
            height: HEIGHT as u32,
        })
        .format(format)
        .stride_padding(7)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0x10_CA_15,
            low: 0,
            high: 255,
        })
        .build()
        .expect("local-filter source");

        for config in configs {
            let mut serial_dst = luma_dst(WIDTH as u32, HEIGHT as u32, 13);
            let mut parallel_dst = luma_dst(WIDTH as u32, HEIGHT as u32, 13);
            let mut serial = LocalFilter::new(config).with_metrics_level(CvMetricsLevel::Summary);
            let mut parallel = LocalFilter::new(config).with_metrics_level(CvMetricsLevel::Summary);
            serial_pool
                .install(|| {
                    serial.apply(FrameToFrameArgs {
                        src: (&src).into(),
                        dst: &mut serial_dst,
                    })
                })
                .expect("serial local filter");
            parallel_pool
                .install(|| {
                    parallel.apply(FrameToFrameArgs {
                        src: (&src).into(),
                        dst: &mut parallel_dst,
                    })
                })
                .expect("parallel local filter");

            assert_eq!(
                visible_luma_bytes(serial_dst.as_frame(), WIDTH, HEIGHT),
                visible_luma_bytes(parallel_dst.as_frame(), WIDTH, HEIGHT),
                "local-filter mismatch for {format:?}, {config:?}"
            );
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
                if config.radius == 1 && config.mode == LocalFilterMode::Median {
                    expected_local_median_3x3_backend()
                } else if config.radius == 2
                    && config.border == BorderMode::Clamp
                    && matches!(
                        config.mode,
                        LocalFilterMode::Min | LocalFilterMode::Max | LocalFilterMode::Range
                    )
                {
                    expected_lane_rows_backend(WIDTH, 0, WIDTH)
                } else {
                    CvBackendKind::ScalarSpecialized
                }
            );
            if matches!(
                format,
                FixtureFormat::R8 | FixtureFormat::Grey | FixtureFormat::Nv12
            ) && config.radius == 2
                && matches!(
                    config.mode,
                    LocalFilterMode::Min | LocalFilterMode::Max | LocalFilterMode::Range
                )
            {
                let source_kind = luma_source(&src, LumaPolicy::PreferNative)
                    .expect("parallel local-filter luma")
                    .rows()
                    .expect("parallel local-filter rows")
                    .kind();
                assert_eq!(
                    parallel.metrics().counters.scratch_high_water_bytes,
                    crate::blur::baseline::Local5x5RowScratch::required_capacity_bytes(
                        WIDTH,
                        config.mode,
                        source_kind,
                    ) * 2
                );
            }
            assert_luma_padding(serial_dst.as_frame(), WIDTH, HEIGHT, 0xA5);
            assert_luma_padding(parallel_dst.as_frame(), WIDTH, HEIGHT, 0xA5);
        }
    }
}

#[cfg(feature = "rayon")]
#[test]
fn local_5x5_derived_extrema_rayon_matches_serial_and_reports_worker_scratch() {
    const WIDTH: usize = 258;
    const HEIGHT: usize = 521;
    let serial_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .expect("serial pool");
    let parallel_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("parallel pool");

    for format in [
        FixtureFormat::Yuyv,
        FixtureFormat::Rgb3,
        FixtureFormat::Rgb3FourCc,
        FixtureFormat::Bgr3,
        FixtureFormat::Bg24,
        FixtureFormat::Rgba,
        FixtureFormat::Bgra,
    ] {
        let src = FrameFixture::new(FixtureSize {
            width: WIDTH as u32,
            height: HEIGHT as u32,
        })
        .format(format)
        .stride_padding(7)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0x5A17_CA5E,
            low: 0,
            high: 255,
        })
        .build()
        .expect("derived local-filter source");

        for mode in [
            LocalFilterMode::Min,
            LocalFilterMode::Max,
            LocalFilterMode::Range,
        ] {
            let config = LocalFilterConfig {
                radius: 2,
                mode,
                border: BorderMode::Clamp,
            };
            let mut serial_dst = luma_dst(WIDTH as u32, HEIGHT as u32, 13);
            let mut parallel_dst = luma_dst(WIDTH as u32, HEIGHT as u32, 13);
            let mut serial = LocalFilter::new(config).with_metrics_level(CvMetricsLevel::Summary);
            let mut parallel = LocalFilter::new(config).with_metrics_level(CvMetricsLevel::Summary);
            serial_pool
                .install(|| {
                    serial.apply(FrameToFrameArgs {
                        src: (&src).into(),
                        dst: &mut serial_dst,
                    })
                })
                .expect("serial derived local extrema");
            parallel_pool
                .install(|| {
                    parallel.apply(FrameToFrameArgs {
                        src: (&src).into(),
                        dst: &mut parallel_dst,
                    })
                })
                .expect("parallel derived local extrema");

            assert_eq!(
                visible_luma_bytes(serial_dst.as_frame(), WIDTH, HEIGHT),
                visible_luma_bytes(parallel_dst.as_frame(), WIDTH, HEIGHT),
                "derived local-extrema mismatch for {format:?} {mode:?}"
            );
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
            let source_kind = luma_source(&src, LumaPolicy::PreferNative)
                .expect("derived local-filter luma")
                .rows()
                .expect("derived local-filter rows")
                .kind();
            let per_worker = crate::blur::baseline::Local5x5RowScratch::required_capacity_bytes(
                WIDTH,
                mode,
                source_kind,
            );
            assert_eq!(
                parallel.metrics().counters.scratch_high_water_bytes,
                per_worker * 2,
                "Rayon scratch mismatch for {format:?} {mode:?}"
            );
            assert_luma_padding(serial_dst.as_frame(), WIDTH, HEIGHT, 0xA5);
            assert_luma_padding(parallel_dst.as_frame(), WIDTH, HEIGHT, 0xA5);
        }
    }
}

/// The 3x3 median rows run on the dispatched vector backend, except the
/// portable arrays, which report scalar code either way.
#[cfg(feature = "rayon")]
fn expected_local_median_3x3_backend() -> CvBackendKind {
    crate::lanes::dispatched_lanes().1
}

/// A rank is a percentile. Past 100 the 3x3 Clamp route indexed outside its
/// nine-value window (a panic from rank 107) and the other routes read a
/// different order statistic each; every route now refuses it.
#[test]
fn local_filter_rejects_a_rank_above_100_on_every_route() {
    let (width, height) = (12u32, 9u32);
    for format in [FixtureFormat::R8, FixtureFormat::Yuyv, FixtureFormat::Rgb3] {
        let src = FrameFixture::new(FixtureSize { width, height })
            .format(format)
            .pattern(FixturePattern::DeterministicNoise {
                seed: 0x0107,
                low: 0,
                high: 255,
            })
            .build()
            .expect("src");
        for radius in [0u32, 1, 2, 3, 7] {
            for border in [
                BorderMode::Clamp,
                BorderMode::Constant(3),
                BorderMode::Reflect101,
                BorderMode::Transparent,
            ] {
                for rank in [101u8, 106, 107, 200, 255] {
                    let mut dst = luma_dst(width, height, 1);
                    let result = LocalFilter::new(LocalFilterConfig {
                        radius,
                        mode: LocalFilterMode::Rank { rank },
                        border,
                    })
                    .apply(FrameToFrameArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    });
                    assert!(
                        matches!(result, Err(EidosError::OperationFailed { .. })),
                        "{format:?} radius {radius} {border:?} rank {rank}: {result:?}"
                    );
                }
                let mut top = luma_dst(width, height, 1);
                let mut max = luma_dst(width, height, 1);
                for (mode, dst) in [
                    (
                        LocalFilterMode::Rank {
                            rank: eidos_filter_max_rank(),
                        },
                        &mut top,
                    ),
                    (LocalFilterMode::Max, &mut max),
                ] {
                    LocalFilter::new(LocalFilterConfig {
                        radius,
                        mode,
                        border,
                    })
                    .apply(FrameToFrameArgs {
                        src: (&src).into(),
                        dst,
                    })
                    .expect("local filter");
                }
                assert_eq!(
                    visible_luma_bytes(top.as_frame(), width as usize, height as usize),
                    visible_luma_bytes(max.as_frame(), width as usize, height as usize),
                    "{format:?} radius {radius} {border:?}"
                );
            }
        }
    }
}

fn eidos_filter_max_rank() -> u8 {
    crate::LOCAL_FILTER_MAX_RANK
}
