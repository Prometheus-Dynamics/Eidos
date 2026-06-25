use super::*;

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
        .calculate(ColorHistogramArgs { src: &frame })
        .expect("histogram");

    assert_eq!(histogram.channel_count, 3);
    assert_eq!(histogram.channels[0][10], 2);
    assert_eq!(histogram.channels[0][40], 1);
    assert_eq!(histogram.channels[1][20], 1);
    assert_eq!(histogram.channels[1][25], 2);
    assert_eq!(histogram.channels[2][30], 3);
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
            .calculate(ColorHistogramArgs { src: &frame })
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
        .calculate(ColorStatsArgs { src: &frame })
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
        .calculate(ColorHistogramArgs { src: &frame })
        .expect("histogram");
    let expected_histogram = color_histogram_oracle(&pixels, 4);
    assert_eq!(histogram.channel_count, 4);
    assert_eq!(histogram.channels, expected_histogram);
    assert_eq!(owned_histogram.scratch_capacity_bytes(), histogram_scratch);

    let mut reusable_histogram = [[7u32; 256]; 4];
    let mut color_histogram = ColorHistogram::new();
    let histogram_view = color_histogram
        .calculate_into(ColorHistogramArgs { src: &frame }, &mut reusable_histogram)
        .expect("histogram into");
    assert_eq!(histogram_view.channel_count, 4);
    assert_eq!(histogram_view.channels, &expected_histogram);

    let joint = JointHistogram::new()
        .calculate(JointHistogramArgs { src: &frame })
        .expect("joint");
    assert_eq!(joint.first_channel, 0);
    assert_eq!(joint.second_channel, 1);
    assert_eq!(joint.bins, joint_histogram_rg_oracle(&pixels));

    let mut reusable_bins = vec![7u32; JointHistogram::BIN_COUNT];
    let mut joint_histogram = JointHistogram::new();
    let joint_view = joint_histogram
        .calculate_into(JointHistogramArgs { src: &frame }, &mut reusable_bins)
        .expect("joint into");
    assert_eq!(joint_view.first_channel, 0);
    assert_eq!(joint_view.second_channel, 1);
    assert_eq!(joint_view.bins, joint.bins.as_slice());

    let mut quantized_bins = vec![3u32; 4 * 4];
    let quantized = joint_histogram
        .calculate_quantized_into(JointHistogramArgs { src: &frame }, 4, &mut quantized_bins)
        .expect("quantized joint into");
    assert_eq!(quantized.first_channel, 0);
    assert_eq!(quantized.second_channel, 1);
    assert_eq!(quantized.bins.iter().sum::<u32>(), pixels.len() as u32);
    assert_eq!(quantized.bins[0], 3);
    assert_eq!(quantized.bins[1], 3);
    assert!(quantized.bins[2..].iter().all(|count| *count == 0));

    let owned_quantized = joint_histogram
        .calculate_quantized(JointHistogramArgs { src: &frame }, 4)
        .expect("quantized joint owned");
    assert_eq!(owned_quantized.first_channel, 0);
    assert_eq!(owned_quantized.second_channel, 1);
    assert_eq!(owned_quantized.bins, quantized.bins);

    let stats = ColorStats::new()
        .calculate(ColorStatsArgs { src: &frame })
        .expect("stats");
    assert_color_stats_eq(&stats, &color_stats_oracle(&pixels, 4));

    let mut percentile_stats = ColorPercentileStats::new();
    assert_eq!(percentile_stats.scratch_capacity_bytes(), histogram_scratch);
    let percentiles = percentile_stats
        .calculate(ColorStatsArgs { src: &frame })
        .expect("percentiles");
    assert_eq!(percentiles, color_percentiles_oracle(&pixels, 4));
    assert_eq!(percentile_stats.scratch_capacity_bytes(), histogram_scratch);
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
        .calculate(JointHistogramArgs { src: &frame })
        .expect("joint");
    assert_eq!(joint.bins[10 * 256 + 20], 1);
    assert_eq!(joint.bins[30 * 256 + 40], 1);

    let roi_stats = ColorStats::new()
        .calculate_roi(ColorStatsRoiArgs {
            src: &frame,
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
            src: &frame,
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
        .calculate(ColorStatsArgs { src: &frame })
        .expect("percentiles");
    assert_eq!(percentiles.p50[0], 30);
    assert_eq!(percentiles.p90[0], 50);

    let roi_histogram = ColorHistogram::new()
        .calculate_roi(ColorHistogramRoiArgs {
            src: &frame,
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
