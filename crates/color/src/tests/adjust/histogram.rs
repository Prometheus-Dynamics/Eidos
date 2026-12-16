use super::*;
use eidos_core::CvOperationId;

#[test]
fn color_histogram_counts_logical_channels() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .build()
    .expect("frame");
    fill_pixels(
        &mut frame,
        &[
            Rgb8 {
                r: 10,
                g: 20,
                b: 30,
            },
            Rgb8 {
                r: 10,
                g: 25,
                b: 30,
            },
            Rgb8 {
                r: 40,
                g: 25,
                b: 30,
            },
        ],
    );

    let histogram = ColorHistogram::new()
        .calculate(ColorHistogramArgs {
            src: (&frame).into(),
        })
        .expect("histogram");

    assert_eq!(histogram.channel_count, 3);
    assert_eq!(histogram.channels[0][10], 2);
    assert_eq!(histogram.channels[0][40], 1);
    assert_eq!(histogram.channels[1][20], 1);
    assert_eq!(histogram.channels[1][25], 2);
    assert_eq!(histogram.channels[2][30], 3);
}

#[test]
fn color_histogram_reports_native_scalar_reduction_metrics() {
    let frame = packed_frame(
        FixtureFormat::Bgra,
        3,
        2,
        5,
        &[Rgba8 {
            r: 1,
            g: 2,
            b: 3,
            a: 4,
        }; 6],
    );
    let mut operation = ColorHistogram::new().with_metrics_level(CvMetricsLevel::Summary);
    let histogram = operation
        .calculate(ColorHistogramArgs {
            src: (&frame).into(),
        })
        .expect("histogram");

    assert_eq!(histogram.channel_count, 4);
    assert_eq!(operation.metrics().selected_path, CvPathKind::Native);
    assert_eq!(
        operation.metrics().selected_backend,
        CvBackendKind::ScalarSpecialized
    );
    assert_eq!(
        operation.metrics().selected_parallelism,
        CvParallelismKind::Serial
    );
    assert_eq!(operation.metrics().worker_threads, 1);
    assert_eq!(operation.metrics().counters.input_pixels_read, 6);
    assert_eq!(operation.metrics().counters.output_pixels_written, 0);
    assert_eq!(operation.metrics().counters.input_bytes_read, 24);
    assert_eq!(operation.metrics().counters.output_items, 4 * 256);
    assert_eq!(ColorHistogram::supported_paths().len(), 6);
}

#[cfg(feature = "rayon")]
#[test]
fn color_histogram_rayon_matches_serial_for_large_strided_bgra() {
    let width = 512u32;
    let height = 256u32;
    let pixels = (0..width * height)
        .map(|index| Rgba8 {
            r: (index as u8).wrapping_mul(17).wrapping_add(3),
            g: (index as u8).wrapping_mul(29).wrapping_add(5),
            b: (index as u8).wrapping_mul(43).wrapping_add(7),
            a: (index as u8).wrapping_mul(61).wrapping_add(11),
        })
        .collect::<Vec<_>>();
    let frame = packed_frame(FixtureFormat::Bgra, width, height, 11, &pixels);
    let before = frame.planes().pop().expect("source plane").data().to_vec();
    let serial_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .expect("serial pool");
    let parallel_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("parallel pool");
    let mut serial = ColorHistogram::new().with_metrics_level(CvMetricsLevel::Summary);
    let mut parallel = ColorHistogram::new().with_metrics_level(CvMetricsLevel::Summary);

    let serial_result = serial_pool
        .install(|| {
            serial.calculate(ColorHistogramArgs {
                src: (&frame).into(),
            })
        })
        .expect("serial histogram");
    let parallel_result = parallel_pool
        .install(|| {
            parallel.calculate(ColorHistogramArgs {
                src: (&frame).into(),
            })
        })
        .expect("parallel histogram");

    assert_eq!(parallel_result, serial_result);
    assert_eq!(
        serial.metrics().selected_parallelism,
        CvParallelismKind::Serial
    );
    assert_eq!(
        parallel.metrics().selected_parallelism,
        CvParallelismKind::Rayon
    );
    assert_eq!(parallel.metrics().worker_threads, 2);
    assert_eq!(
        frame.planes().pop().expect("source plane").data(),
        before.as_slice()
    );
}

#[test]
fn joint_histogram_reports_native_scalar_reduction_metrics_and_paths() {
    let pixels = [
        Rgba8 {
            r: 5,
            g: 9,
            b: 200,
            a: 1,
        },
        Rgba8 {
            r: 5,
            g: 9,
            b: 201,
            a: 2,
        },
        Rgba8 {
            r: 7,
            g: 11,
            b: 202,
            a: 3,
        },
        Rgba8 {
            r: 7,
            g: 12,
            b: 203,
            a: 4,
        },
        Rgba8 {
            r: 13,
            g: 17,
            b: 204,
            a: 5,
        },
        Rgba8 {
            r: 13,
            g: 18,
            b: 205,
            a: 6,
        },
    ];
    let frame = packed_frame(FixtureFormat::Bgra, 3, 2, 7, &pixels);
    let mut bins = vec![7u32; JointHistogram::BIN_COUNT];
    let mut operation = JointHistogram::new().with_metrics_level(CvMetricsLevel::Summary);
    let histogram = operation
        .calculate_into(
            JointHistogramArgs {
                src: (&frame).into(),
            },
            &mut bins,
        )
        .expect("joint histogram");

    assert_eq!(histogram.bins[5 * 256 + 9], 2);
    assert_eq!(histogram.bins[7 * 256 + 11], 1);
    assert_eq!(histogram.bins[7 * 256 + 12], 1);
    assert_eq!(histogram.bins.iter().sum::<u32>(), pixels.len() as u32);
    assert_eq!(
        operation.metrics().operation_id,
        CvOperationId::ColorJointHistogram
    );
    assert_eq!(operation.metrics().selected_path, CvPathKind::Native);
    assert_eq!(
        operation.metrics().selected_backend,
        CvBackendKind::ScalarSpecialized
    );
    assert_eq!(
        operation.metrics().selected_parallelism,
        CvParallelismKind::Serial
    );
    assert_eq!(operation.metrics().worker_threads, 1);
    assert_eq!(operation.metrics().counters.input_pixels_read, 6);
    assert_eq!(operation.metrics().counters.output_pixels_written, 0);
    assert_eq!(operation.metrics().counters.input_bytes_read, 24);
    assert_eq!(
        operation.metrics().counters.output_bytes_written,
        (JointHistogram::BIN_COUNT * std::mem::size_of::<u32>()) as u64
    );
    assert_eq!(
        operation.metrics().counters.output_items,
        JointHistogram::BIN_COUNT as u64
    );
    assert_eq!(
        operation.metrics().counters.scratch_high_water_bytes,
        JointHistogram::BIN_COUNT * std::mem::size_of::<u32>()
    );
    assert_eq!(
        operation.metrics().output_storage,
        eidos_core::CvOutputStorage::Borrowed
    );

    let expected_formats = [
        FourCc::RG24,
        FourCc::RGB3,
        FourCc::BGR3,
        FourCc::BG24,
        FourCc::RGBA,
        FourCc::BGRA,
    ];
    let paths = JointHistogram::supported_paths();
    assert_eq!(paths.len(), expected_formats.len());
    for (path, expected_format) in paths.iter().zip(expected_formats) {
        assert_eq!(path.operation_id, CvOperationId::ColorJointHistogram);
        assert_eq!(path.path_kind, CvPathKind::Native);
        assert_eq!(path.input_format, expected_format);
        assert_eq!(path.output_format, expected_format);
        assert_eq!(path.io_shape.output_writes_per_pixel, 0);
        assert!(path.expects_scratch);
    }
}

#[test]
fn joint_histogram_preserves_logical_rgb_semantics_for_every_packed_layout() {
    crate::accel::conform_scalar(&["eidos.color.joint_histogram"], || {
        let pixels = [
            Rgba8 {
                r: 3,
                g: 250,
                b: 71,
                a: 9,
            },
            Rgba8 {
                r: 64,
                g: 129,
                b: 8,
                a: 19,
            },
            Rgba8 {
                r: 128,
                g: 63,
                b: 201,
                a: 29,
            },
            Rgba8 {
                r: 255,
                g: 0,
                b: 99,
                a: 39,
            },
        ];
        let expected = joint_histogram_rg_oracle(&pixels);
        let bins_per_channel = 7usize;
        let mut expected_quantized = vec![0u32; bins_per_channel * bins_per_channel];
        for pixel in pixels {
            let first = usize::from(pixel.r) * bins_per_channel / 256;
            let second = usize::from(pixel.g) * bins_per_channel / 256;
            let index = first * bins_per_channel + second;
            expected_quantized[index] += 1;
        }

        for format in [
            FixtureFormat::Rgb3,
            FixtureFormat::Rgb3FourCc,
            FixtureFormat::Bgr3,
            FixtureFormat::Bg24,
            FixtureFormat::Rgba,
            FixtureFormat::Bgra,
        ] {
            let frame = packed_frame(format, 2, 2, 9, &pixels);
            let before = frame.planes().pop().expect("source plane").data().to_vec();
            let mut operation = JointHistogram::new();
            let full = operation
                .calculate(JointHistogramArgs {
                    src: (&frame).into(),
                })
                .expect("full joint histogram");
            let quantized = operation
                .calculate_quantized(
                    JointHistogramArgs {
                        src: (&frame).into(),
                    },
                    bins_per_channel,
                )
                .expect("quantized joint histogram");

            assert_eq!(full.bins, expected, "{format:?}");
            assert_eq!(quantized.bins, expected_quantized, "{format:?}");
            assert_eq!(
                frame.planes().pop().expect("source plane").data(),
                before.as_slice(),
                "{format:?}"
            );
        }
    });
}

#[cfg(feature = "rayon")]
#[test]
fn joint_histogram_full_and_quantized_rayon_match_serial_on_padded_bgra() {
    // 32 samples per 65,536-bin accumulator is the operation's full-histogram
    // parallel break-even. This fixture lands exactly on that gate.
    let width = 2_048u32;
    let height = 1_024u32;
    let pixels = (0..width * height)
        .map(|index| Rgba8 {
            r: (index as u8)
                .wrapping_mul(17)
                .wrapping_add((index >> 9) as u8),
            g: (index as u8)
                .wrapping_mul(29)
                .wrapping_add((index >> 5) as u8),
            b: (index as u8).wrapping_mul(43).wrapping_add(7),
            a: (index as u8).wrapping_mul(61).wrapping_add(11),
        })
        .collect::<Vec<_>>();
    let frame = packed_frame(FixtureFormat::Bgra, width, height, 13, &pixels);
    let before = frame.planes().pop().expect("source plane").data().to_vec();
    let serial_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .expect("serial pool");
    let parallel_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("parallel pool");
    let mut serial = JointHistogram::new().with_metrics_level(CvMetricsLevel::Summary);
    let mut parallel = JointHistogram::new().with_metrics_level(CvMetricsLevel::Summary);
    let mut serial_bins = vec![0u32; JointHistogram::BIN_COUNT];
    let mut parallel_bins = vec![0u32; JointHistogram::BIN_COUNT];

    serial_pool
        .install(|| {
            serial.calculate_into(
                JointHistogramArgs {
                    src: (&frame).into(),
                },
                &mut serial_bins,
            )
        })
        .expect("serial full joint histogram");
    parallel_pool
        .install(|| {
            parallel.calculate_into(
                JointHistogramArgs {
                    src: (&frame).into(),
                },
                &mut parallel_bins,
            )
        })
        .expect("parallel full joint histogram");

    assert_eq!(parallel_bins, serial_bins);
    assert_eq!(serial_bins.iter().sum::<u32>(), width * height);
    assert_eq!(
        serial.metrics().selected_parallelism,
        CvParallelismKind::Serial
    );
    assert_eq!(
        parallel.metrics().selected_parallelism,
        CvParallelismKind::Rayon
    );
    assert_eq!(parallel.metrics().worker_threads, 2);
    let full_parallel_scratch = parallel.metrics().counters.scratch_high_water_bytes;

    let bins_per_channel = 16usize;
    let quantized_bin_count = bins_per_channel * bins_per_channel;
    let mut serial_quantized = vec![0u32; quantized_bin_count];
    let mut parallel_quantized = vec![0u32; quantized_bin_count];
    serial_pool
        .install(|| {
            serial.calculate_quantized_into(
                JointHistogramArgs {
                    src: (&frame).into(),
                },
                bins_per_channel,
                &mut serial_quantized,
            )
        })
        .expect("serial quantized joint histogram");
    parallel_pool
        .install(|| {
            parallel.calculate_quantized_into(
                JointHistogramArgs {
                    src: (&frame).into(),
                },
                bins_per_channel,
                &mut parallel_quantized,
            )
        })
        .expect("parallel quantized joint histogram");

    assert_eq!(parallel_quantized, serial_quantized);
    assert_eq!(serial_quantized.iter().sum::<u32>(), width * height);
    assert_eq!(
        serial.metrics().selected_parallelism,
        CvParallelismKind::Serial
    );
    assert_eq!(
        parallel.metrics().selected_parallelism,
        CvParallelismKind::Rayon
    );
    assert_eq!(parallel.metrics().worker_threads, 2);
    assert!(parallel.metrics().counters.scratch_high_water_bytes < full_parallel_scratch);
    assert_eq!(
        frame.planes().pop().expect("source plane").data(),
        before.as_slice()
    );
}

#[test]
fn color_stats_reductions_report_native_scalar_metrics_and_paths() {
    let pixels = [
        Rgba8 {
            r: 1,
            g: 2,
            b: 3,
            a: 4,
        },
        Rgba8 {
            r: 11,
            g: 12,
            b: 13,
            a: 14,
        },
        Rgba8 {
            r: 21,
            g: 22,
            b: 23,
            a: 24,
        },
        Rgba8 {
            r: 31,
            g: 32,
            b: 33,
            a: 34,
        },
        Rgba8 {
            r: 41,
            g: 42,
            b: 43,
            a: 44,
        },
        Rgba8 {
            r: 51,
            g: 52,
            b: 53,
            a: 54,
        },
    ];
    let frame = packed_frame(FixtureFormat::Bgra, 3, 2, 7, &pixels);
    let mut stats = ColorStats::new().with_metrics_level(CvMetricsLevel::Summary);
    let result = stats
        .calculate(ColorStatsArgs {
            src: (&frame).into(),
        })
        .expect("stats");

    assert_color_stats_eq(&result, &color_stats_oracle(&pixels, 4));
    assert_eq!(stats.metrics().operation_id, CvOperationId::ColorStats);
    assert_eq!(stats.metrics().selected_path, CvPathKind::Native);
    // The vector rows run on every backend.
    assert_eq!(
        stats.metrics().selected_backend,
        crate::rows::lane_backend()
    );
    assert_eq!(
        stats.metrics().selected_parallelism,
        CvParallelismKind::Serial
    );
    assert_eq!(stats.metrics().worker_threads, 1);
    assert_eq!(stats.metrics().counters.input_pixels_read, 6);
    assert_eq!(stats.metrics().counters.output_pixels_written, 0);
    assert_eq!(stats.metrics().counters.input_bytes_read, 24);
    assert_eq!(stats.metrics().counters.output_items, 17);
    assert!(stats.metrics().counters.scratch_high_water_bytes > 0);

    let mut percentiles = ColorPercentileStats::new().with_metrics_level(CvMetricsLevel::Summary);
    let percentile_result = percentiles
        .calculate(ColorStatsArgs {
            src: (&frame).into(),
        })
        .expect("percentiles");
    assert_eq!(percentile_result, color_percentiles_oracle(&pixels, 4));
    assert_eq!(
        percentiles.metrics().operation_id,
        CvOperationId::ColorPercentileStats
    );
    assert_eq!(percentiles.metrics().selected_path, CvPathKind::Native);
    assert_eq!(
        percentiles.metrics().selected_backend,
        CvBackendKind::ScalarSpecialized
    );
    assert_eq!(
        percentiles.metrics().selected_parallelism,
        CvParallelismKind::Serial
    );
    assert_eq!(percentiles.metrics().worker_threads, 1);
    assert_eq!(percentiles.metrics().counters.input_pixels_read, 6);
    assert_eq!(percentiles.metrics().counters.input_bytes_read, 24);
    assert_eq!(percentiles.metrics().counters.output_items, 8);
    assert!(
        percentiles.metrics().counters.scratch_high_water_bytes
            >= percentiles.scratch_capacity_bytes()
    );

    let expected_formats = [
        FourCc::RG24,
        FourCc::RGB3,
        FourCc::BGR3,
        FourCc::BG24,
        FourCc::RGBA,
        FourCc::BGRA,
    ];
    for (paths, operation_id) in [
        (ColorStats::supported_paths(), CvOperationId::ColorStats),
        (
            ColorPercentileStats::supported_paths(),
            CvOperationId::ColorPercentileStats,
        ),
    ] {
        assert_eq!(paths.len(), expected_formats.len());
        for (path, expected_format) in paths.iter().zip(expected_formats) {
            assert_eq!(path.operation_id, operation_id);
            assert_eq!(path.path_kind, CvPathKind::Native);
            assert_eq!(path.input_format, expected_format);
            assert_eq!(path.output_format, expected_format);
            assert_eq!(path.io_shape.output_writes_per_pixel, 0);
            assert!(path.expects_scratch);
        }
    }
}

#[test]
fn color_stats_reductions_match_all_packed_channel_orders_with_padding() {
    let pixels = [
        Rgba8 {
            r: 3,
            g: 200,
            b: 17,
            a: 99,
        },
        Rgba8 {
            r: 250,
            g: 11,
            b: 64,
            a: 7,
        },
        Rgba8 {
            r: 31,
            g: 31,
            b: 220,
            a: 128,
        },
        Rgba8 {
            r: 96,
            g: 173,
            b: 5,
            a: 255,
        },
        Rgba8 {
            r: 0,
            g: 85,
            b: 170,
            a: 42,
        },
        Rgba8 {
            r: 127,
            g: 127,
            b: 127,
            a: 13,
        },
    ];
    for (format, channel_count) in [
        (FixtureFormat::Rgb3, 3),
        (FixtureFormat::Bgr3, 3),
        (FixtureFormat::Rgba, 4),
        (FixtureFormat::Bgra, 4),
    ] {
        let frame = packed_frame(format, 3, 2, 9, &pixels);
        let stats = ColorStats::new()
            .calculate(ColorStatsArgs {
                src: (&frame).into(),
            })
            .expect("stats");
        assert_color_stats_eq(&stats, &color_stats_oracle(&pixels, channel_count));

        let percentiles = ColorPercentileStats::new()
            .calculate(ColorStatsArgs {
                src: (&frame).into(),
            })
            .expect("percentiles");
        assert_eq!(
            percentiles,
            color_percentiles_oracle(&pixels, channel_count),
            "{format:?}"
        );
    }
}

#[cfg(feature = "rayon")]
#[test]
fn color_stats_reductions_rayon_match_serial_for_large_strided_bgra() {
    let width = 512u32;
    let height = 256u32;
    let pixels = (0..width * height)
        .map(|index| Rgba8 {
            r: (index as u8).wrapping_mul(17).wrapping_add(3),
            g: (index as u8).wrapping_mul(29).wrapping_add(5),
            b: (index as u8).wrapping_mul(43).wrapping_add(7),
            a: (index as u8).wrapping_mul(61).wrapping_add(11),
        })
        .collect::<Vec<_>>();
    let frame = packed_frame(FixtureFormat::Bgra, width, height, 13, &pixels);
    let before = frame.planes().pop().expect("source plane").data().to_vec();
    let serial_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .expect("serial pool");
    let parallel_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("parallel pool");

    let mut serial_stats = ColorStats::new().with_metrics_level(CvMetricsLevel::Summary);
    let mut parallel_stats = ColorStats::new().with_metrics_level(CvMetricsLevel::Summary);
    let serial_stats_result = serial_pool
        .install(|| {
            serial_stats.calculate(ColorStatsArgs {
                src: (&frame).into(),
            })
        })
        .expect("serial stats");
    let parallel_stats_result = parallel_pool
        .install(|| {
            parallel_stats.calculate(ColorStatsArgs {
                src: (&frame).into(),
            })
        })
        .expect("parallel stats");
    assert_eq!(parallel_stats_result, serial_stats_result);
    assert_eq!(
        serial_stats.metrics().selected_parallelism,
        CvParallelismKind::Serial
    );
    assert_eq!(
        parallel_stats.metrics().selected_parallelism,
        CvParallelismKind::Rayon
    );
    assert_eq!(parallel_stats.metrics().worker_threads, 2);

    let mut serial_percentiles =
        ColorPercentileStats::new().with_metrics_level(CvMetricsLevel::Summary);
    let mut parallel_percentiles =
        ColorPercentileStats::new().with_metrics_level(CvMetricsLevel::Summary);
    let serial_percentile_result = serial_pool
        .install(|| {
            serial_percentiles.calculate(ColorStatsArgs {
                src: (&frame).into(),
            })
        })
        .expect("serial percentiles");
    let parallel_percentile_result = parallel_pool
        .install(|| {
            parallel_percentiles.calculate(ColorStatsArgs {
                src: (&frame).into(),
            })
        })
        .expect("parallel percentiles");
    assert_eq!(parallel_percentile_result, serial_percentile_result);
    assert_eq!(
        serial_percentiles.metrics().selected_parallelism,
        CvParallelismKind::Serial
    );
    assert_eq!(
        parallel_percentiles.metrics().selected_parallelism,
        CvParallelismKind::Rayon
    );
    assert_eq!(parallel_percentiles.metrics().worker_threads, 2);
    assert_eq!(
        frame.planes().pop().expect("source plane").data(),
        before.as_slice()
    );
}

#[test]
fn color_stats_roi_masked_and_weighted_routes_report_serial_metrics() {
    let frame = packed_frame(
        FixtureFormat::Rgb3,
        3,
        1,
        5,
        &[
            Rgba8 {
                r: 10,
                g: 20,
                b: 30,
                a: 255,
            },
            Rgba8 {
                r: 40,
                g: 50,
                b: 60,
                a: 255,
            },
            Rgba8 {
                r: 70,
                g: 80,
                b: 90,
                a: 255,
            },
        ],
    );
    let mut stats = ColorStats::new().with_metrics_level(CvMetricsLevel::Summary);
    let roi = eidos_frame::FrameRoi {
        x: 1,
        y: 0,
        width: 2,
        height: 1,
    };
    let roi_result = stats
        .calculate_roi(ColorStatsRoiArgs {
            src: (&frame).into(),
            roi,
        })
        .expect("ROI stats");
    assert_eq!(roi_result.count, 2);
    assert_eq!(
        stats.metrics().selected_parallelism,
        CvParallelismKind::Serial
    );
    assert_eq!(
        stats.metrics().roi_dimensions.expect("ROI metrics").width,
        2
    );
    assert_eq!(stats.metrics().counters.input_pixels_read, 2);
    assert_eq!(stats.metrics().counters.input_bytes_read, 6);

    let mut gate = crate::tests::helpers::mask(3, 1, 0);
    gate.as_frame_mut()
        .visible_rows_mut(0)
        .expect("gate rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[0, 255, 255]));
    let masked = stats
        .calculate_masked(ColorStatsMaskedArgs {
            src: (&frame).into(),
            mask: &gate,
        })
        .expect("masked stats");
    assert_eq!(masked.count, 2);
    assert_eq!(
        stats.metrics().selected_parallelism,
        CvParallelismKind::Serial
    );
    assert_eq!(stats.metrics().counters.input_pixels_read, 3);
    assert_eq!(stats.metrics().counters.input_bytes_read, 9);

    let weighted = stats
        .calculate_weighted(&[
            WeightedColorSample {
                rgb: Rgb8 { r: 0, g: 0, b: 0 },
                weight: 1,
            },
            WeightedColorSample {
                rgb: Rgb8 {
                    r: 100,
                    g: 50,
                    b: 25,
                },
                weight: 3,
            },
        ])
        .expect("weighted stats");
    assert_eq!(weighted.count, 4);
    assert_eq!(stats.metrics().input_format, Some(FourCc::RGB3));
    assert_eq!(
        stats.metrics().selected_parallelism,
        CvParallelismKind::Serial
    );
    assert_eq!(stats.metrics().counters.input_pixels_read, 2);
}

#[test]
fn color_histogram_matches_expected_fixture_shapes() {
    let cases: &[(&str, &[Rgba8])] = &[
        (
            "flat",
            &[Rgba8 {
                r: 42,
                g: 42,
                b: 42,
                a: 255,
            }; 6],
        ),
        (
            "gradient",
            &[
                Rgba8 {
                    r: 0,
                    g: 10,
                    b: 20,
                    a: 30,
                },
                Rgba8 {
                    r: 32,
                    g: 42,
                    b: 52,
                    a: 62,
                },
                Rgba8 {
                    r: 64,
                    g: 74,
                    b: 84,
                    a: 94,
                },
                Rgba8 {
                    r: 96,
                    g: 106,
                    b: 116,
                    a: 126,
                },
                Rgba8 {
                    r: 128,
                    g: 138,
                    b: 148,
                    a: 158,
                },
                Rgba8 {
                    r: 160,
                    g: 170,
                    b: 180,
                    a: 190,
                },
            ],
        ),
        (
            "sparse",
            &[
                Rgba8 {
                    r: 0,
                    g: 0,
                    b: 0,
                    a: 0,
                },
                Rgba8 {
                    r: 0,
                    g: 0,
                    b: 0,
                    a: 0,
                },
                Rgba8 {
                    r: 255,
                    g: 0,
                    b: 0,
                    a: 255,
                },
                Rgba8 {
                    r: 0,
                    g: 255,
                    b: 0,
                    a: 255,
                },
                Rgba8 {
                    r: 0,
                    g: 0,
                    b: 255,
                    a: 255,
                },
                Rgba8 {
                    r: 255,
                    g: 255,
                    b: 255,
                    a: 255,
                },
            ],
        ),
        (
            "random",
            &[
                Rgba8 {
                    r: 13,
                    g: 201,
                    b: 87,
                    a: 4,
                },
                Rgba8 {
                    r: 250,
                    g: 19,
                    b: 33,
                    a: 128,
                },
                Rgba8 {
                    r: 71,
                    g: 92,
                    b: 233,
                    a: 44,
                },
                Rgba8 {
                    r: 8,
                    g: 144,
                    b: 200,
                    a: 255,
                },
                Rgba8 {
                    r: 199,
                    g: 3,
                    b: 111,
                    a: 99,
                },
                Rgba8 {
                    r: 65,
                    g: 65,
                    b: 65,
                    a: 65,
                },
            ],
        ),
    ];

    for (name, pixels) in cases {
        let frame = packed_frame(FixtureFormat::Bgra, 3, 2, 2, pixels);
        let histogram = ColorHistogram::new()
            .calculate(ColorHistogramArgs {
                src: (&frame).into(),
            })
            .expect("histogram");
        assert_eq!(histogram.channel_count, 4, "{name}");
        assert_eq!(
            histogram.channels,
            color_histogram_oracle(pixels, 4),
            "{name}"
        );
    }
}

#[test]
fn color_stats_reports_mean_stddev_min_max() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("frame");
    fill_pixels(
        &mut frame,
        &[
            Rgb8 {
                r: 10,
                g: 20,
                b: 30,
            },
            Rgb8 {
                r: 30,
                g: 60,
                b: 90,
            },
        ],
    );

    let stats = ColorStats::new()
        .calculate(ColorStatsArgs {
            src: (&frame).into(),
        })
        .expect("stats");

    assert_eq!(stats.channel_count, 4);
    assert_eq!(stats.count, 2);
    assert_eq!(stats.min, [10, 20, 30, 77]);
    assert_eq!(stats.max, [30, 60, 90, 77]);
    assert_eq!(stats.mean[0], 20.0);
    assert_eq!(stats.mean[1], 40.0);
    assert_eq!(stats.mean[2], 60.0);
    assert_eq!(stats.mean[3], 77.0);
    assert_eq!(stats.stddev[0], 10.0);
    assert_eq!(stats.stddev[1], 20.0);
    assert_eq!(stats.stddev[2], 30.0);
    assert_eq!(stats.stddev[3], 0.0);
}

#[test]
fn color_histogram_stats_and_percentiles_match_full_frame_oracles() {
    crate::accel::conform_scalar(
        &[
            "eidos.color.histogram_color",
            "eidos.color.measure_color_percentiles",
        ],
        || {
            let pixels = [
                Rgba8 {
                    r: 10,
                    g: 40,
                    b: 90,
                    a: 7,
                },
                Rgba8 {
                    r: 20,
                    g: 40,
                    b: 80,
                    a: 17,
                },
                Rgba8 {
                    r: 30,
                    g: 60,
                    b: 70,
                    a: 27,
                },
                Rgba8 {
                    r: 40,
                    g: 80,
                    b: 60,
                    a: 37,
                },
                Rgba8 {
                    r: 50,
                    g: 100,
                    b: 50,
                    a: 47,
                },
                Rgba8 {
                    r: 60,
                    g: 120,
                    b: 40,
                    a: 57,
                },
            ];
            let mut frame = FrameFixture::new(FixtureSize {
                width: 3,
                height: 2,
            })
            .format(FixtureFormat::Bgra)
            .stride_padding(2)
            .build()
            .expect("frame");
            frame
                .visible_rows_mut(0)
                .expect("rows")
                .for_each_row_mut(|y, mut row| {
                    for x in 0..3 {
                        let pixel = pixels[y * 3 + x];
                        let offset = x * 4;
                        row.data()[offset..offset + 4]
                            .copy_from_slice(&[pixel.b, pixel.g, pixel.r, pixel.a]);
                    }
                });

            let mut owned_histogram = ColorHistogram::new();
            let histogram_scratch = std::mem::size_of::<[[u32; 256]; 4]>();
            assert_eq!(owned_histogram.scratch_capacity_bytes(), histogram_scratch);
            let histogram = owned_histogram
                .calculate(ColorHistogramArgs {
                    src: (&frame).into(),
                })
                .expect("histogram");
            let expected_histogram = color_histogram_oracle(&pixels, 4);
            assert_eq!(histogram.channel_count, 4);
            assert_eq!(histogram.channels, expected_histogram);
            assert_eq!(owned_histogram.scratch_capacity_bytes(), histogram_scratch);

            let mut reusable_histogram = [[7u32; 256]; 4];
            let mut color_histogram = ColorHistogram::new();
            let histogram_view = color_histogram
                .calculate_into(
                    ColorHistogramArgs {
                        src: (&frame).into(),
                    },
                    &mut reusable_histogram,
                )
                .expect("histogram into");
            assert_eq!(histogram_view.channel_count, 4);
            assert_eq!(histogram_view.channels, &expected_histogram);

            let joint = JointHistogram::new()
                .calculate(JointHistogramArgs {
                    src: (&frame).into(),
                })
                .expect("joint");
            assert_eq!(joint.first_channel, 0);
            assert_eq!(joint.second_channel, 1);
            assert_eq!(joint.bins, joint_histogram_rg_oracle(&pixels));

            let mut reusable_bins = vec![7u32; JointHistogram::BIN_COUNT];
            let mut joint_histogram = JointHistogram::new();
            let joint_view = joint_histogram
                .calculate_into(
                    JointHistogramArgs {
                        src: (&frame).into(),
                    },
                    &mut reusable_bins,
                )
                .expect("joint into");
            assert_eq!(joint_view.first_channel, 0);
            assert_eq!(joint_view.second_channel, 1);
            assert_eq!(joint_view.bins, joint.bins.as_slice());

            let mut quantized_bins = vec![3u32; 4 * 4];
            let quantized = joint_histogram
                .calculate_quantized_into(
                    JointHistogramArgs {
                        src: (&frame).into(),
                    },
                    4,
                    &mut quantized_bins,
                )
                .expect("quantized joint into");
            assert_eq!(quantized.first_channel, 0);
            assert_eq!(quantized.second_channel, 1);
            assert_eq!(quantized.bins.iter().sum::<u32>(), pixels.len() as u32);
            assert_eq!(quantized.bins[0], 3);
            assert_eq!(quantized.bins[1], 3);
            assert!(quantized.bins[2..].iter().all(|count| *count == 0));

            let owned_quantized = joint_histogram
                .calculate_quantized(
                    JointHistogramArgs {
                        src: (&frame).into(),
                    },
                    4,
                )
                .expect("quantized joint owned");
            assert_eq!(owned_quantized.first_channel, 0);
            assert_eq!(owned_quantized.second_channel, 1);
            assert_eq!(owned_quantized.bins, quantized.bins);

            let stats = ColorStats::new()
                .calculate(ColorStatsArgs {
                    src: (&frame).into(),
                })
                .expect("stats");
            assert_color_stats_eq(&stats, &color_stats_oracle(&pixels, 4));

            let mut percentile_stats = ColorPercentileStats::new();
            assert_eq!(percentile_stats.scratch_capacity_bytes(), histogram_scratch);
            let percentiles = percentile_stats
                .calculate(ColorStatsArgs {
                    src: (&frame).into(),
                })
                .expect("percentiles");
            assert_eq!(percentiles, color_percentiles_oracle(&pixels, 4));
            assert_eq!(percentile_stats.scratch_capacity_bytes(), histogram_scratch);
        },
    );
}

#[test]
fn color_boundary_policies_are_queryable() {
    assert_eq!(
        BayerColorPolicy::current(),
        [
            BayerColorPolicy::DemosaicBelongsInColor,
            BayerColorPolicy::BayerToLumaBelongsInColor
        ]
    );
    assert_eq!(
        HighBitDepthColorPolicy::current(),
        [
            HighBitDepthColorPolicy::PreservePrecisionAtBoundaries,
            HighBitDepthColorPolicy::ExplicitDownconvertRequired
        ]
    );
    assert_eq!(
        LabConversionPolicy::rgb_to_lab(),
        LabConversionPolicy::AcceptedInColor
    );
    assert_eq!(
        LabConversionPolicy::lab_to_rgb(),
        LabConversionPolicy::AcceptedInColor
    );
    assert_eq!(
        LumaCoefficientPolicy::current(),
        LumaCoefficientPolicy::Rec601Integer
    );
    assert!(ColorAdjustmentBoundaries::current().white_balance_in_color);
    assert!(ColorAdjustmentBoundaries::current().gain_offset_in_color);
    assert!(ColorAdjustmentBoundaries::current().gamma_in_color);
}

#[test]
fn joint_histogram_roi_mask_weighted_and_percentile_stats_are_available() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("frame");
    fill_pixels(
        &mut frame,
        &[
            Rgb8 { r: 10, g: 20, b: 1 },
            Rgb8 { r: 30, g: 40, b: 2 },
            Rgb8 { r: 50, g: 60, b: 3 },
        ],
    );

    let joint = JointHistogram::new()
        .calculate(JointHistogramArgs {
            src: (&frame).into(),
        })
        .expect("joint");
    assert_eq!(joint.bins[10 * 256 + 20], 1);
    assert_eq!(joint.bins[30 * 256 + 40], 1);

    let roi_stats = ColorStats::new()
        .calculate_roi(ColorStatsRoiArgs {
            src: (&frame).into(),
            roi: eidos_frame::FrameRoi {
                x: 1,
                y: 0,
                width: 2,
                height: 1,
            },
        })
        .expect("roi stats");
    assert_eq!(roi_stats.count, 2);
    assert_eq!(roi_stats.min[0], 30);
    assert_eq!(roi_stats.max[0], 50);

    let mut gate = crate::tests::helpers::mask(3, 1, 0);
    gate.as_frame_mut()
        .visible_rows_mut(0)
        .expect("gate rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[0, 255, 255]));
    let masked = ColorStats::new()
        .calculate_masked(ColorStatsMaskedArgs {
            src: (&frame).into(),
            mask: &gate,
        })
        .expect("masked stats");
    assert_eq!(masked.count, 2);
    assert_eq!(masked.mean[0], 40.0);

    let weighted = ColorStats::new()
        .calculate_weighted(&[
            WeightedColorSample {
                rgb: Rgb8 { r: 0, g: 0, b: 0 },
                weight: 1,
            },
            WeightedColorSample {
                rgb: Rgb8 {
                    r: 100,
                    g: 50,
                    b: 25,
                },
                weight: 3,
            },
        ])
        .expect("weighted");
    assert_eq!(weighted.count, 4);
    assert_eq!(weighted.mean[0], 75.0);

    let percentiles = ColorPercentileStats::new()
        .calculate(ColorStatsArgs {
            src: (&frame).into(),
        })
        .expect("percentiles");
    assert_eq!(percentiles.p50[0], 30);
    assert_eq!(percentiles.p90[0], 50);

    let roi_histogram = ColorHistogram::new()
        .calculate_roi(ColorHistogramRoiArgs {
            src: (&frame).into(),
            roi: eidos_frame::FrameRoi {
                x: 1,
                y: 0,
                width: 1,
                height: 1,
            },
        })
        .expect("roi histogram");
    assert_eq!(roi_histogram.channels[0][30], 1);
    assert_eq!(roi_histogram.channels[0][10], 0);
}
