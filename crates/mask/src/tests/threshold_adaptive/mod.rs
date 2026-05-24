use super::*;
use eidos_core::{FrameLease, MaskFrame};
use eidos_frame::FrameRoi;
use eidos_geometry::{PointF, RectI};
use eidos_test_fixtures::{FixtureFormat, FixturePattern, FixtureSize, FrameFixture};

#[test]
fn adaptive_mean_threshold_uses_local_window() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .pattern(FixturePattern::Solid(10))
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 1 {
                row.data()[1] = 100;
            }
        });
    let mut mask = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .stride_padding(1)
    .build_mask()
    .expect("mask");

    let mut threshold = AdaptiveMeanThreshold::new(AdaptiveThresholdConfig {
        radius: 1,
        offset: 0,
    });
    threshold
        .apply(ThresholdArgs {
            src: &frame,
            dst: &mut mask,
        })
        .expect("adaptive threshold");

    assert_eq!(threshold.scratch_diagnostics().named_regions, 1);
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..3], &[0, 0, 0]);
    assert_eq!(&plane.data()[3..4], &[0xA5]);
    assert_eq!(&plane.data()[4..7], &[0, 255, 0]);
    assert_eq!(&plane.data()[8..11], &[0, 0, 0]);
}

#[test]
fn adaptive_mean_threshold_binary_inv_matches_inverted_binary() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 9,
        height: 7,
    })
    .pattern(FixturePattern::Zero)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data()[..9].iter_mut().enumerate() {
                *value = ((x * 31 + y * 17 + 11) & 0xff) as u8;
            }
        });

    let mut binary = FrameFixture::new(FixtureSize {
        width: 9,
        height: 7,
    })
    .build_mask()
    .expect("binary mask");
    let mut binary_inv = FrameFixture::new(FixtureSize {
        width: 9,
        height: 7,
    })
    .build_mask()
    .expect("binary inv mask");
    let mut threshold = AdaptiveMeanThreshold::new(AdaptiveThresholdConfig {
        radius: 3,
        offset: 5,
    });

    threshold
        .apply(ThresholdArgs {
            src: &frame,
            dst: &mut binary,
        })
        .expect("binary threshold");
    threshold
        .apply_with_polarity(
            ThresholdArgs {
                src: &frame,
                dst: &mut binary_inv,
            },
            ThresholdPolarity::BinaryInv,
        )
        .expect("binary inv threshold");

    let binary_plane = binary.as_frame().planes().pop().expect("binary plane");
    let binary_inv_plane = binary_inv
        .as_frame()
        .planes()
        .pop()
        .expect("binary inv plane");
    for (value, inverted) in binary_plane
        .data()
        .iter()
        .zip(binary_inv_plane.data().iter())
        .take(9 * 7)
    {
        assert_eq!(*inverted, !*value);
    }
}

#[test]
fn box_local_high_pass_matches_adaptive_mean_binary_inv() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 19,
        height: 11,
    })
    .pattern(FixturePattern::Zero)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data()[..19].iter_mut().enumerate() {
                *value = ((x * 23 + y * 41 + (x * y) * 5 + 37) & 0xff) as u8;
            }
        });

    let mut adaptive = FrameFixture::new(FixtureSize {
        width: 19,
        height: 11,
    })
    .build_mask()
    .expect("adaptive mask");
    let mut high_pass = FrameFixture::new(FixtureSize {
        width: 19,
        height: 11,
    })
    .build_mask()
    .expect("high-pass mask");

    let mut adaptive_threshold = AdaptiveMeanThreshold::new(AdaptiveThresholdConfig {
        radius: 3,
        offset: 7,
    });
    let mut high_pass_threshold = BoxLocalHighPassThreshold::new(BoxLocalHighPassThresholdConfig {
        radius: 3,
        dark_contrast: 7,
    });

    adaptive_threshold
        .apply_with_polarity(
            ThresholdArgs {
                src: &frame,
                dst: &mut adaptive,
            },
            ThresholdPolarity::BinaryInv,
        )
        .expect("adaptive threshold");
    high_pass_threshold
        .apply(ThresholdArgs {
            src: &frame,
            dst: &mut high_pass,
        })
        .expect("box-local high-pass threshold");

    assert_eq!(
        adaptive.as_frame().planes().pop().expect("adaptive").data(),
        high_pass
            .as_frame()
            .planes()
            .pop()
            .expect("high-pass")
            .data()
    );
}

#[test]
fn box_local_high_pass_run_output_matches_mask_output() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 9,
        height: 5,
    })
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data().iter_mut().enumerate().take(9) {
                *value = if (2..=6).contains(&x) && (1..=3).contains(&y) {
                    20
                } else {
                    180
                };
            }
        });

    let mut mask_threshold = BoxLocalHighPassThreshold::new(BoxLocalHighPassThresholdConfig {
        radius: 3,
        dark_contrast: 7,
    });
    let mut run_threshold = BoxLocalHighPassThreshold::new(BoxLocalHighPassThresholdConfig {
        radius: 3,
        dark_contrast: 7,
    });
    let mut expected = FrameFixture::new(FixtureSize {
        width: 9,
        height: 5,
    })
    .build_mask()
    .expect("mask");
    let mut materialized = FrameFixture::new(FixtureSize {
        width: 9,
        height: 5,
    })
    .build_mask()
    .expect("mask");
    let mut runs = RunImage::default();

    mask_threshold
        .apply(ThresholdArgs {
            src: &frame,
            dst: &mut expected,
        })
        .expect("mask threshold");
    run_threshold
        .apply_runs(&frame, &mut runs)
        .expect("run threshold");
    runs.write_mask(&mut materialized)
        .expect("materialize runs");

    assert_eq!(
        visible_mask_bytes(&materialized, 9, 5),
        visible_mask_bytes(&expected, 9, 5)
    );
}

#[test]
fn adaptive_mean_row_ranges_match_full_frame_output() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 37,
        height: 23,
    })
    .pattern(FixturePattern::Zero)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data()[..37].iter_mut().enumerate() {
                *value = ((x * 17 + y * 29 + (x * y) * 3 + 19) & 0xff) as u8;
            }
        });

    let mut full = FrameFixture::new(FixtureSize {
        width: 37,
        height: 23,
    })
    .build_mask()
    .expect("full mask");
    let mut banded = FrameFixture::new(FixtureSize {
        width: 37,
        height: 23,
    })
    .build_mask()
    .expect("banded mask");

    let mut threshold = AdaptiveMeanThreshold::new(AdaptiveThresholdConfig {
        radius: 3,
        offset: 7,
    });
    threshold
        .apply_with_polarity(
            ThresholdArgs {
                src: &frame,
                dst: &mut full,
            },
            ThresholdPolarity::BinaryInv,
        )
        .expect("full threshold");

    for (start, end) in [(0, 5), (5, 11), (11, 17), (17, 23)] {
        threshold
            .apply_row_range_with_polarity(
                ThresholdArgs {
                    src: &frame,
                    dst: &mut banded,
                },
                start,
                end,
                ThresholdPolarity::BinaryInv,
            )
            .expect("band threshold");
    }

    let full_plane = full.as_frame().planes().pop().expect("full plane");
    let banded_plane = banded.as_frame().planes().pop().expect("banded plane");
    assert_eq!(full_plane.data(), banded_plane.data());
}

#[test]
fn adaptive_mean_run_ranges_match_full_frame_output() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 37,
        height: 23,
    })
    .pattern(FixturePattern::Zero)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data()[..37].iter_mut().enumerate() {
                *value = ((x * 17 + y * 29 + (x * y) * 3 + 19) & 0xff) as u8;
            }
        });

    let mut full_threshold = BoxLocalHighPassThreshold::new(BoxLocalHighPassThresholdConfig {
        radius: 3,
        dark_contrast: 7,
    });
    let mut full = RunImage::new(37, 23);
    full_threshold
        .apply_runs(&frame, &mut full)
        .expect("full runs");

    let mut banded_threshold = BoxLocalHighPassThreshold::new(BoxLocalHighPassThresholdConfig {
        radius: 3,
        dark_contrast: 7,
    });
    let mut band_runs = Vec::new();
    for (start, end) in [(0, 5), (5, 11), (11, 17), (17, 23)] {
        banded_threshold
            .apply_runs_range(&frame, &mut band_runs, start, end)
            .expect("band runs");
    }
    let mut banded = RunImage::default();
    banded
        .rebuild_from_sorted_runs(37, 23, band_runs)
        .expect("banded runs");

    assert_eq!(full.row_offsets(), banded.row_offsets());
    assert_eq!(full.runs(), banded.runs());
}

#[test]
fn adaptive_threshold_config_names_opencv_block_size_mapping() {
    let config = AdaptiveThresholdConfig::from_opencv_block_size(7, 5).expect("block size");

    assert_eq!(config.radius, 3);
    assert_eq!(config.offset, 5);
    assert_eq!(config.opencv_block_size(), 7);
    assert_eq!(AdaptiveThresholdConfig::from_opencv_block_size(2, 5), None);
    assert_eq!(AdaptiveThresholdConfig::from_opencv_block_size(6, 5), None);
}

#[test]
fn adaptive_mean_threshold_roi_only_writes_roi() {
    const WIDTH: usize = 5;
    const HEIGHT: usize = 3;
    let values = [10, 20, 30, 40, 50, 15, 25, 200, 45, 55, 20, 30, 40, 50, 60];
    let mut frame = FrameFixture::new(FixtureSize {
        width: WIDTH as u32,
        height: HEIGHT as u32,
    })
    .pattern(FixturePattern::Zero)
    .build()
    .expect("frame");
    frame
        .planes_mut()
        .pop()
        .expect("plane")
        .data()
        .copy_from_slice(&values);
    let mut mask = FrameFixture::new(FixtureSize {
        width: WIDTH as u32,
        height: HEIGHT as u32,
    })
    .stride_padding(1)
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data()[..WIDTH].fill(17));

    let roi = FrameRoi {
        x: 1,
        y: 0,
        width: 3,
        height: 3,
    };
    let mut threshold = AdaptiveMeanThreshold::new(AdaptiveThresholdConfig {
        radius: 1,
        offset: 0,
    });
    threshold
        .apply_roi(RoiThresholdArgs {
            src: &frame,
            dst: &mut mask,
            roi,
        })
        .expect("adaptive mean ROI");

    let roi_values = [20, 30, 40, 25, 200, 45, 30, 40, 50];
    let expected = adaptive_mean_oracle(&roi_values, 3, 3, 1, 0);
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    for y in 0..HEIGHT {
        let row = &plane.data()[y * (WIDTH + 1)..y * (WIDTH + 1) + WIDTH];
        assert_eq!(row[0], 17, "left outside ROI row {y}");
        assert_eq!(row[4], 17, "right outside ROI row {y}");
        assert_eq!(&row[1..4], &expected[y * 3..(y + 1) * 3], "ROI row {y}");
        assert_eq!(plane.data()[y * (WIDTH + 1) + WIDTH], 0xA5);
    }
    assert!(threshold.scratch_diagnostics().peak_capacity_bytes >= 3 * std::mem::size_of::<u32>());
}

#[test]
fn bradley_roth_threshold_uses_integral_local_mean_rule() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .pattern(FixturePattern::Zero)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data()[..3].copy_from_slice(&[80, 100, 120]));
    let mut mask = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .stride_padding(1)
    .build_mask()
    .expect("mask");

    let mut threshold = BradleyRothThreshold::new(BradleyRothThresholdConfig {
        radius: 1,
        sensitivity_milli: 100,
    });
    threshold
        .apply(ThresholdArgs {
            src: &frame,
            dst: &mut mask,
        })
        .expect("Bradley-Roth threshold");

    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..3], &[0, 255, 255]);
    assert_eq!(&plane.data()[3..4], &[0xA5]);
    assert!(threshold.scratch_diagnostics().peak_capacity_bytes >= 8 * std::mem::size_of::<u32>());
}

#[test]
fn sauvola_and_niblack_threshold_use_local_statistics() {
    let frame = FrameFixture::new(FixtureSize {
        width: 5,
        height: 1,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("frame");
    let mut sauvola_mask = FrameFixture::new(FixtureSize {
        width: 5,
        height: 1,
    })
    .build_mask()
    .expect("sauvola");
    let mut niblack_mask = FrameFixture::new(FixtureSize {
        width: 5,
        height: 1,
    })
    .build_mask()
    .expect("niblack");

    SauvolaThreshold::new(LocalThresholdConfig {
        radius: 1,
        k_milli: 500,
    })
    .apply(ThresholdArgs {
        src: &frame,
        dst: &mut sauvola_mask,
    })
    .expect("sauvola");
    NiblackThreshold::new(LocalThresholdConfig {
        radius: 1,
        k_milli: -200,
    })
    .apply(ThresholdArgs {
        src: &frame,
        dst: &mut niblack_mask,
    })
    .expect("niblack");

    assert!(
        sauvola_mask
            .as_frame()
            .planes()
            .pop()
            .unwrap()
            .data()
            .iter()
            .any(|value| *value == 255)
    );
    assert!(
        niblack_mask
            .as_frame()
            .planes()
            .pop()
            .unwrap()
            .data()
            .iter()
            .any(|value| *value == 0)
    );
}

#[test]
fn sauvola_radius_three_matches_local_statistics_oracle() {
    let values = [
        3, 19, 31, 47, 59, 71, 83, 97, 109, 127, 139, 151, 163, 181, 193, 207, 211, 223, 229, 239,
        241, 13, 29, 43, 61, 79, 89, 101, 113, 131, 149, 167, 173, 191, 199, 17, 37, 53, 67, 73,
        103, 107, 137, 157, 179, 197, 227, 233, 251,
    ];
    let mut frame = FrameFixture::new(FixtureSize {
        width: 7,
        height: 7,
    })
    .pattern(FixturePattern::Zero)
    .build()
    .expect("frame");
    frame
        .planes_mut()
        .pop()
        .expect("plane")
        .data()
        .copy_from_slice(&values);
    let mut mask = FrameFixture::new(FixtureSize {
        width: 7,
        height: 7,
    })
    .stride_padding(2)
    .build_mask()
    .expect("mask");

    let mut threshold = SauvolaThreshold::new(LocalThresholdConfig {
        radius: 3,
        k_milli: 200,
    });
    threshold
        .apply(ThresholdArgs {
            src: &frame,
            dst: &mut mask,
        })
        .expect("sauvola");

    let expected = local_statistics_threshold_oracle(
        &values,
        7,
        7,
        3,
        200,
        LocalStatisticsOracleMode::Sauvola,
    );
    let diagnostics = threshold.scratch_diagnostics();
    assert_eq!(diagnostics.named_regions, 2);
    assert!(
        diagnostics.peak_capacity_bytes
            <= 7 * (std::mem::size_of::<u16>() + std::mem::size_of::<u32>())
    );
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    for y in 0..7 {
        let row = &plane.data()[y * 9..y * 9 + 7];
        assert_eq!(row, &expected[y * 7..(y + 1) * 7], "row {y}");
        assert_eq!(plane.data()[y * 9 + 7], 0xA5);
        assert_eq!(plane.data()[y * 9 + 8], 0xA5);
    }
}

#[test]
fn niblack_radius_three_matches_bgr_luma_local_statistics_oracle() {
    const WIDTH: usize = 8;
    const HEIGHT: usize = 5;
    let mut frame = FrameFixture::new(FixtureSize {
        width: WIDTH as u32,
        height: HEIGHT as u32,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Zero)
    .build()
    .expect("frame");
    let mut luma = vec![0u8; WIDTH * HEIGHT];
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for x in 0..WIDTH {
                let r = (x as u8)
                    .wrapping_mul(31)
                    .wrapping_add((y as u8).wrapping_mul(17))
                    .wrapping_add(11);
                let g = (x as u8)
                    .wrapping_mul(19)
                    .wrapping_add((y as u8).wrapping_mul(23))
                    .wrapping_add(37);
                let b = (x as u8)
                    .wrapping_mul(13)
                    .wrapping_add((y as u8).wrapping_mul(29))
                    .wrapping_add(5);
                let start = x * 3;
                row.data()[start] = b;
                row.data()[start + 1] = g;
                row.data()[start + 2] = r;
                luma[y * WIDTH + x] = test_luma(r, g, b);
            }
        });
    let mut mask = FrameFixture::new(FixtureSize {
        width: WIDTH as u32,
        height: HEIGHT as u32,
    })
    .stride_padding(1)
    .build_mask()
    .expect("mask");

    NiblackThreshold::new(LocalThresholdConfig {
        radius: 3,
        k_milli: -200,
    })
    .apply(ThresholdArgs {
        src: &frame,
        dst: &mut mask,
    })
    .expect("niblack");

    let expected = local_statistics_threshold_oracle(
        &luma,
        WIDTH,
        HEIGHT,
        3,
        -200,
        LocalStatisticsOracleMode::Niblack,
    );
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    for y in 0..HEIGHT {
        let row = &plane.data()[y * (WIDTH + 1)..y * (WIDTH + 1) + WIDTH];
        assert_eq!(row, &expected[y * WIDTH..(y + 1) * WIDTH], "row {y}");
        assert_eq!(plane.data()[y * (WIDTH + 1) + WIDTH], 0xA5);
    }
}

#[test]
fn integral_sauvola_and_niblack_match_local_statistics_oracle() {
    const WIDTH: usize = 6;
    const HEIGHT: usize = 4;
    let values = [
        3, 19, 31, 47, 59, 71, 83, 97, 109, 127, 139, 151, 163, 181, 193, 207, 211, 223, 229, 239,
        241, 13, 29, 43,
    ];
    let mut frame = FrameFixture::new(FixtureSize {
        width: WIDTH as u32,
        height: HEIGHT as u32,
    })
    .pattern(FixturePattern::Zero)
    .build()
    .expect("frame");
    frame
        .planes_mut()
        .pop()
        .expect("plane")
        .data()
        .copy_from_slice(&values);

    let mut sauvola_mask = FrameFixture::new(FixtureSize {
        width: WIDTH as u32,
        height: HEIGHT as u32,
    })
    .stride_padding(1)
    .build_mask()
    .expect("sauvola mask");
    let mut niblack_mask = FrameFixture::new(FixtureSize {
        width: WIDTH as u32,
        height: HEIGHT as u32,
    })
    .stride_padding(1)
    .build_mask()
    .expect("niblack mask");

    let mut sauvola = IntegralSauvolaThreshold::new(LocalThresholdConfig {
        radius: 2,
        k_milli: 200,
    });
    sauvola
        .apply(ThresholdArgs {
            src: &frame,
            dst: &mut sauvola_mask,
        })
        .expect("integral sauvola");
    let mut niblack = IntegralNiblackThreshold::new(LocalThresholdConfig {
        radius: 2,
        k_milli: -200,
    });
    niblack
        .apply(ThresholdArgs {
            src: &frame,
            dst: &mut niblack_mask,
        })
        .expect("integral niblack");

    let expected_sauvola = local_statistics_threshold_oracle(
        &values,
        WIDTH,
        HEIGHT,
        2,
        200,
        LocalStatisticsOracleMode::Sauvola,
    );
    let expected_niblack = local_statistics_threshold_oracle(
        &values,
        WIDTH,
        HEIGHT,
        2,
        -200,
        LocalStatisticsOracleMode::Niblack,
    );

    let sauvola_plane = sauvola_mask
        .as_frame()
        .planes()
        .pop()
        .expect("sauvola plane");
    let niblack_plane = niblack_mask
        .as_frame()
        .planes()
        .pop()
        .expect("niblack plane");
    for y in 0..HEIGHT {
        let row_start = y * (WIDTH + 1);
        assert_eq!(
            &sauvola_plane.data()[row_start..row_start + WIDTH],
            &expected_sauvola[y * WIDTH..(y + 1) * WIDTH],
            "sauvola row {y}"
        );
        assert_eq!(
            &niblack_plane.data()[row_start..row_start + WIDTH],
            &expected_niblack[y * WIDTH..(y + 1) * WIDTH],
            "niblack row {y}"
        );
        assert_eq!(sauvola_plane.data()[row_start + WIDTH], 0xA5);
        assert_eq!(niblack_plane.data()[row_start + WIDTH], 0xA5);
    }
    assert!(sauvola.scratch_diagnostics().peak_capacity_bytes > 0);
    assert!(niblack.scratch_diagnostics().peak_capacity_bytes > 0);
}

#[test]
fn adaptive_mean_threshold_reads_bgr_luma() {
    let frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("frame");
    let mut mask = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .build_mask()
    .expect("mask");

    AdaptiveMeanThreshold::new(AdaptiveThresholdConfig {
        radius: 0,
        offset: 0,
    })
    .apply(ThresholdArgs {
        src: &frame,
        dst: &mut mask,
    })
    .expect("adaptive threshold");

    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..2], &[255, 255]);
}

#[test]
fn adaptive_mean_radius3_threshold_reads_yuyv_luma() {
    let width = 9usize;
    let height = 9usize;
    let mut values = vec![0u8; width * height];
    let mut frame = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .format(FixtureFormat::Yuyv)
    .stride_padding(2)
    .pattern(FixturePattern::Solid(0))
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for x in 0..width {
                let value = ((x * 29 + y * 17 + 3) & 0xff) as u8;
                values[y * width + x] = value;
                row.data()[x * 2] = value;
                row.data()[x * 2 + 1] = 0x80;
            }
        });
    let mut mask = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .build_mask()
    .expect("mask");

    AdaptiveMeanThreshold::new(AdaptiveThresholdConfig {
        radius: 3,
        offset: 5,
    })
    .apply(ThresholdArgs {
        src: &frame,
        dst: &mut mask,
    })
    .expect("adaptive threshold");

    let expected = adaptive_mean_radius3_oracle(&values, width, height, 5);
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[..width * height], expected.as_slice());
}

#[test]
fn adaptive_mean_radius3_wide_native_matches_oracle() {
    let width = 37usize;
    let height = 11usize;
    let mut values = vec![0u8; width * height];
    let mut frame = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .format(FixtureFormat::R8)
    .stride_padding(5)
    .pattern(FixturePattern::Solid(0))
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for x in 0..width {
                let value = ((x * 23 + y * 31 + x * y * 3 + 11) & 0xff) as u8;
                values[y * width + x] = value;
                row.data()[x] = value;
            }
        });
    let mut mask = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .build_mask()
    .expect("mask");

    AdaptiveMeanThreshold::new(AdaptiveThresholdConfig {
        radius: 3,
        offset: 5,
    })
    .apply(ThresholdArgs {
        src: &frame,
        dst: &mut mask,
    })
    .expect("adaptive threshold");

    let expected = adaptive_mean_radius3_oracle(&values, width, height, 5);
    let rows = mask.as_frame().visible_rows(0).expect("mask rows");
    for y in 0..height {
        let row = rows.row(y).expect("mask row");
        assert_eq!(&row.data()[..width], &expected[y * width..(y + 1) * width]);
    }
}

#[test]
fn adaptive_mean_radius3_one_column_native_matches_oracle_and_preserves_padding() {
    let width = 1usize;
    let height = 9usize;
    let values = [3, 19, 47, 83, 127, 181, 211, 239, 17];
    let mut frame = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .format(FixtureFormat::R8)
    .stride_padding(4)
    .pattern(FixturePattern::Solid(0))
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[0] = values[y];
        });
    let mut mask = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .stride_padding(3)
    .build_mask()
    .expect("mask");

    AdaptiveMeanThreshold::new(AdaptiveThresholdConfig {
        radius: 3,
        offset: 5,
    })
    .apply(ThresholdArgs {
        src: &frame,
        dst: &mut mask,
    })
    .expect("adaptive threshold one-column");

    let expected = adaptive_mean_radius3_oracle(&values, width, height, 5);
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    let stride = plane.stride();
    for y in 0..height {
        assert_eq!(plane.data()[y * stride], expected[y], "row {y}");
        assert_eq!(
            &plane.data()[y * stride + 1..y * stride + stride],
            &[0xA5; 3],
            "row {y} padding"
        );
    }
}

#[test]
fn adaptive_gaussian_threshold_uses_weighted_local_window() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .pattern(FixturePattern::Solid(10))
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 1 {
                row.data()[1] = 100;
            }
        });
    let mut mask = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .stride_padding(1)
    .build_mask()
    .expect("mask");

    let mut threshold = AdaptiveGaussianThreshold::new(AdaptiveThresholdConfig {
        radius: 1,
        offset: 0,
    });
    threshold
        .apply(ThresholdArgs {
            src: &frame,
            dst: &mut mask,
        })
        .expect("adaptive Gaussian threshold");

    assert_eq!(threshold.scratch_diagnostics().named_regions, 1);
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..3], &[0, 0, 0]);
    assert_eq!(&plane.data()[3..4], &[0xA5]);
    assert_eq!(&plane.data()[4..7], &[0, 255, 0]);
    assert_eq!(&plane.data()[8..11], &[0, 0, 0]);
}

#[test]
fn adaptive_gaussian_threshold_radius_three_uses_binomial_window() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 9,
        height: 9,
    })
    .pattern(FixturePattern::Solid(10))
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 3 {
                row.data()[3] = 100;
            }
        });
    let mut mask = FrameFixture::new(FixtureSize {
        width: 9,
        height: 9,
    })
    .build_mask()
    .expect("mask");

    let mut threshold = AdaptiveGaussianThreshold::new(AdaptiveThresholdConfig {
        radius: 3,
        offset: 0,
    });
    threshold
        .apply(ThresholdArgs {
            src: &frame,
            dst: &mut mask,
        })
        .expect("adaptive Gaussian threshold");

    let diagnostics = threshold.scratch_diagnostics();
    assert_eq!(diagnostics.named_regions, 0);
    assert!(diagnostics.peak_capacity_bytes >= 9 * std::mem::size_of::<u32>());
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(plane.data()[3 * 9 + 3], 255);
    assert_eq!(plane.data()[2 * 9 + 3], 0);
}

#[test]
fn adaptive_gaussian_radius_three_matches_full_frame_binomial_oracle() {
    let values = [
        3, 19, 31, 47, 59, 71, 83, 97, 109, 127, 139, 151, 163, 181, 193, 207, 211, 223, 229, 239,
        241, 13, 29, 43, 61, 79, 89, 101, 113, 131, 149, 167, 173, 191, 199, 17, 37, 53, 67, 73,
        103, 107, 137, 157, 179, 197, 227, 233, 251,
    ];
    let mut frame = FrameFixture::new(FixtureSize {
        width: 7,
        height: 7,
    })
    .pattern(FixturePattern::Zero)
    .build()
    .expect("frame");
    frame
        .planes_mut()
        .pop()
        .expect("plane")
        .data()
        .copy_from_slice(&values);
    let mut mask = FrameFixture::new(FixtureSize {
        width: 7,
        height: 7,
    })
    .stride_padding(2)
    .build_mask()
    .expect("mask");

    AdaptiveGaussianThreshold::new(AdaptiveThresholdConfig {
        radius: 3,
        offset: -4,
    })
    .apply(ThresholdArgs {
        src: &frame,
        dst: &mut mask,
    })
    .expect("adaptive Gaussian threshold");

    let expected = adaptive_gaussian_radius3_oracle(&values, 7, 7, -4);
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    for y in 0..7 {
        let row = &plane.data()[y * 9..y * 9 + 7];
        assert_eq!(row, &expected[y * 7..(y + 1) * 7], "row {y}");
        assert_eq!(plane.data()[y * 9 + 7], 0xA5);
        assert_eq!(plane.data()[y * 9 + 8], 0xA5);
    }
}

#[test]
fn adaptive_gaussian_radius_three_wide_native_matches_binomial_oracle() {
    let width = 37usize;
    let height = 11usize;
    let mut values = vec![0u8; width * height];
    let mut frame = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .format(FixtureFormat::R8)
    .stride_padding(5)
    .pattern(FixturePattern::Zero)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for x in 0..width {
                let value = ((x * 19 + y * 37 + x * y * 5 + 7) & 0xff) as u8;
                values[y * width + x] = value;
                row.data()[x] = value;
            }
        });
    let mut mask = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .build_mask()
    .expect("mask");

    AdaptiveGaussianThreshold::new(AdaptiveThresholdConfig {
        radius: 3,
        offset: 5,
    })
    .apply(ThresholdArgs {
        src: &frame,
        dst: &mut mask,
    })
    .expect("adaptive Gaussian threshold");

    let expected = adaptive_gaussian_radius3_oracle(&values, width, height, 5);
    let rows = mask.as_frame().visible_rows(0).expect("mask rows");
    for y in 0..height {
        let row = rows.row(y).expect("mask row");
        assert_eq!(&row.data()[..width], &expected[y * width..(y + 1) * width]);
    }
}

#[test]
fn adaptive_gaussian_radius_three_one_column_native_matches_oracle_and_preserves_padding() {
    let width = 1usize;
    let height = 9usize;
    let values = [5, 23, 41, 67, 101, 149, 197, 229, 13];
    let mut frame = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .format(FixtureFormat::R8)
    .stride_padding(4)
    .pattern(FixturePattern::Zero)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[0] = values[y];
        });
    let mut mask = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .stride_padding(3)
    .build_mask()
    .expect("mask");

    AdaptiveGaussianThreshold::new(AdaptiveThresholdConfig {
        radius: 3,
        offset: 5,
    })
    .apply(ThresholdArgs {
        src: &frame,
        dst: &mut mask,
    })
    .expect("adaptive Gaussian threshold one-column");

    let expected = adaptive_gaussian_radius3_oracle(&values, width, height, 5);
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    let stride = plane.stride();
    for y in 0..height {
        assert_eq!(plane.data()[y * stride], expected[y], "row {y}");
        assert_eq!(
            &plane.data()[y * stride + 1..y * stride + stride],
            &[0xA5; 3],
            "row {y} padding"
        );
    }
}

#[test]
fn adaptive_gaussian_equal_rows_still_matches_binomial_oracle() {
    let row = [7, 23, 41, 67, 89, 113, 149, 173, 211];
    let mut values = Vec::with_capacity(row.len() * 9);
    for _ in 0..9 {
        values.extend_from_slice(&row);
    }
    let mut frame = FrameFixture::new(FixtureSize {
        width: 9,
        height: 9,
    })
    .pattern(FixturePattern::Zero)
    .build()
    .expect("frame");
    frame
        .planes_mut()
        .pop()
        .expect("plane")
        .data()
        .copy_from_slice(&values);
    let mut mask = FrameFixture::new(FixtureSize {
        width: 9,
        height: 9,
    })
    .build_mask()
    .expect("mask");

    AdaptiveGaussianThreshold::new(AdaptiveThresholdConfig {
        radius: 3,
        offset: 2,
    })
    .apply(ThresholdArgs {
        src: &frame,
        dst: &mut mask,
    })
    .expect("adaptive Gaussian threshold");

    let expected = adaptive_gaussian_radius3_oracle(&values, 9, 9, 2);
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(plane.data(), expected.as_slice());
}

#[test]
fn adaptive_gaussian_threshold_reads_bgr_luma_and_allocates_output() {
    let frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("frame");

    let output = AdaptiveGaussianThreshold::new(AdaptiveThresholdConfig {
        radius: 0,
        offset: 0,
    })
    .apply_with_output(ThresholdOutputArgs {
        src: &frame,
        output: MaskOutput::Alloc(MaskSpec {
            timestamp: 71,
            ..MaskSpec::default()
        }),
    })
    .expect("adaptive Gaussian threshold");

    let MaskOutputResult::Allocated(mask) = output else {
        panic!("expected allocated mask");
    };
    assert_eq!(mask.as_frame().descriptor().timestamp, 71);
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..2], &[255, 255]);
}

#[test]
fn local_statistics_thresholds_one_column_native_match_oracles_and_preserve_padding() {
    let width = 1usize;
    let height = 7usize;
    let values = [7, 29, 73, 111, 173, 211, 43];
    let mut frame = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .format(FixtureFormat::R8)
    .stride_padding(4)
    .pattern(FixturePattern::Zero)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[0] = values[y];
        });

    for (name, mode, k_milli) in [
        ("sauvola", LocalStatisticsOracleMode::Sauvola, 200),
        ("niblack", LocalStatisticsOracleMode::Niblack, -200),
    ] {
        let mut mask = FrameFixture::new(FixtureSize {
            width: width as u32,
            height: height as u32,
        })
        .stride_padding(3)
        .build_mask()
        .expect("mask");

        match mode {
            LocalStatisticsOracleMode::Sauvola => {
                SauvolaThreshold::new(LocalThresholdConfig { radius: 3, k_milli }).apply(
                    ThresholdArgs {
                        src: &frame,
                        dst: &mut mask,
                    },
                )
            }
            LocalStatisticsOracleMode::Niblack => {
                NiblackThreshold::new(LocalThresholdConfig { radius: 3, k_milli }).apply(
                    ThresholdArgs {
                        src: &frame,
                        dst: &mut mask,
                    },
                )
            }
        }
        .expect("local statistics threshold one-column");

        let expected = local_statistics_threshold_oracle(&values, width, height, 3, k_milli, mode);
        let plane = mask.as_frame().planes().pop().expect("mask plane");
        let stride = plane.stride();
        for y in 0..height {
            assert_eq!(plane.data()[y * stride], expected[y], "{name} row {y}");
            assert_eq!(
                &plane.data()[y * stride + 1..y * stride + stride],
                &[0xA5; 3],
                "{name} row {y} padding"
            );
        }
    }
}

#[test]
fn mean_sauvola_cascade_matches_oracle_and_preserves_padding() {
    const WIDTH: usize = 5;
    const HEIGHT: usize = 3;
    let values = [
        20, 35, 50, 90, 140, 25, 45, 100, 150, 210, 30, 60, 120, 170, 230,
    ];
    let mut frame = FrameFixture::new(FixtureSize {
        width: WIDTH as u32,
        height: HEIGHT as u32,
    })
    .format(FixtureFormat::R8)
    .pattern(FixturePattern::Zero)
    .build()
    .expect("frame");
    frame
        .planes_mut()
        .pop()
        .expect("source plane")
        .data()
        .copy_from_slice(&values);
    let mut mask = FrameFixture::new(FixtureSize {
        width: WIDTH as u32,
        height: HEIGHT as u32,
    })
    .stride_padding(2)
    .build_mask()
    .expect("mask");
    let config = MeanSauvolaCascadeThresholdConfig {
        radius: 1,
        mean_offset: 3,
        sauvola_k_milli: 200,
        confidence_margin: 6,
    };

    let mut cascade = MeanSauvolaCascadeThreshold::new(config);
    cascade
        .apply(ThresholdArgs {
            src: &frame,
            dst: &mut mask,
        })
        .expect("mean-Sauvola cascade");

    let expected = mean_sauvola_cascade_threshold_oracle(&values, WIDTH, HEIGHT, config);
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    let stride = plane.stride();
    for y in 0..HEIGHT {
        assert_eq!(
            &plane.data()[y * stride..y * stride + WIDTH],
            &expected[y * WIDTH..(y + 1) * WIDTH],
            "row {y}"
        );
        assert_eq!(
            &plane.data()[y * stride + WIDTH..y * stride + stride],
            &[0xA5; 2],
            "row {y} padding"
        );
    }
    assert!(cascade.scratch_diagnostics().capacity_bytes > 0);
}

#[test]
fn mean_sauvola_cascade_full_margin_matches_sauvola() {
    const WIDTH: usize = 4;
    const HEIGHT: usize = 3;
    let values = [0, 40, 90, 220, 10, 80, 130, 240, 20, 120, 180, 255];
    let mut frame = FrameFixture::new(FixtureSize {
        width: WIDTH as u32,
        height: HEIGHT as u32,
    })
    .format(FixtureFormat::R8)
    .pattern(FixturePattern::Zero)
    .build()
    .expect("frame");
    frame
        .planes_mut()
        .pop()
        .expect("source plane")
        .data()
        .copy_from_slice(&values);
    let mut cascade_mask = FrameFixture::new(FixtureSize {
        width: WIDTH as u32,
        height: HEIGHT as u32,
    })
    .build_mask()
    .expect("cascade mask");
    let mut sauvola_mask = FrameFixture::new(FixtureSize {
        width: WIDTH as u32,
        height: HEIGHT as u32,
    })
    .build_mask()
    .expect("sauvola mask");

    MeanSauvolaCascadeThreshold::new(MeanSauvolaCascadeThresholdConfig {
        radius: 1,
        mean_offset: 0,
        sauvola_k_milli: 200,
        confidence_margin: u8::MAX,
    })
    .apply(ThresholdArgs {
        src: &frame,
        dst: &mut cascade_mask,
    })
    .expect("mean-Sauvola cascade");
    SauvolaThreshold::new(LocalThresholdConfig {
        radius: 1,
        k_milli: 200,
    })
    .apply(ThresholdArgs {
        src: &frame,
        dst: &mut sauvola_mask,
    })
    .expect("Sauvola");

    let cascade_plane = cascade_mask
        .as_frame()
        .planes()
        .pop()
        .expect("cascade plane");
    let sauvola_plane = sauvola_mask
        .as_frame()
        .planes()
        .pop()
        .expect("sauvola plane");
    assert_eq!(cascade_plane.data(), sauvola_plane.data());
}

#[derive(Clone, Copy)]
enum LocalStatisticsOracleMode {
    Sauvola,
    Niblack,
}

fn local_statistics_threshold_oracle(
    src: &[u8],
    width: usize,
    height: usize,
    radius: usize,
    k_milli: i16,
    mode: LocalStatisticsOracleMode,
) -> Vec<u8> {
    let mut out = vec![0u8; width * height];
    for y in 0..height {
        for x in 0..width {
            let y0 = y.saturating_sub(radius);
            let y1 = y.saturating_add(radius).min(height - 1);
            let x0 = x.saturating_sub(radius);
            let x1 = x.saturating_add(radius).min(width - 1);
            let mut sum = 0u32;
            let mut squared_sum = 0u64;
            let mut count = 0u32;
            for yy in y0..=y1 {
                for xx in x0..=x1 {
                    let value = u32::from(src[yy * width + xx]);
                    sum += value;
                    squared_sum += u64::from(value * value);
                    count += 1;
                }
            }
            out[y * width + x] = local_statistics_threshold_value_oracle(
                src[y * width + x],
                sum,
                squared_sum,
                count,
                k_milli,
                mode,
            );
        }
    }
    out
}

fn mean_sauvola_cascade_threshold_oracle(
    src: &[u8],
    width: usize,
    height: usize,
    config: MeanSauvolaCascadeThresholdConfig,
) -> Vec<u8> {
    let mut out = vec![0u8; width * height];
    for y in 0..height {
        for x in 0..width {
            let y0 = y.saturating_sub(config.radius);
            let y1 = y.saturating_add(config.radius).min(height - 1);
            let x0 = x.saturating_sub(config.radius);
            let x1 = x.saturating_add(config.radius).min(width - 1);
            let mut sum = 0u32;
            let mut squared_sum = 0u64;
            let mut count = 0u32;
            for yy in y0..=y1 {
                for xx in x0..=x1 {
                    let value = u32::from(src[yy * width + xx]);
                    sum += value;
                    squared_sum += u64::from(value * value);
                    count += 1;
                }
            }
            let value = src[y * width + x];
            let adjusted = i32::from(value) + i32::from(config.mean_offset);
            out[y * width + x] = if adjusted < 0 {
                0
            } else {
                let value_scaled = (adjusted as i64) * i64::from(count);
                let mean_scaled = i64::from(sum);
                let margin_scaled = i64::from(config.confidence_margin) * i64::from(count);
                if value_scaled.saturating_sub(mean_scaled).abs() > margin_scaled {
                    if value_scaled >= mean_scaled { 255 } else { 0 }
                } else {
                    local_statistics_threshold_value_oracle(
                        value,
                        sum,
                        squared_sum,
                        count,
                        config.sauvola_k_milli,
                        LocalStatisticsOracleMode::Sauvola,
                    )
                }
            };
        }
    }
    out
}

fn local_statistics_threshold_value_oracle(
    value: u8,
    window_sum: u32,
    window_squared_sum: u64,
    count: u32,
    k_milli: i16,
    mode: LocalStatisticsOracleMode,
) -> u8 {
    let count = count.max(1) as f32;
    let mean = window_sum as f32 / count;
    let variance = (window_squared_sum as f32 / count - mean * mean).max(0.0);
    let stddev = variance.sqrt();
    let k = k_milli as f32 / 1000.0;
    let threshold = match mode {
        LocalStatisticsOracleMode::Sauvola => mean * (1.0 + k * (stddev / 128.0 - 1.0)),
        LocalStatisticsOracleMode::Niblack => mean + k * stddev,
    };
    if value as f32 >= threshold { 255 } else { 0 }
}

fn test_luma(r: u8, g: u8, b: u8) -> u8 {
    ((77u16 * u16::from(r) + 150u16 * u16::from(g) + 29u16 * u16::from(b)) >> 8) as u8
}

fn adaptive_gaussian_radius3_oracle(
    src: &[u8],
    width: usize,
    height: usize,
    offset: i16,
) -> Vec<u8> {
    const KERNEL: [u32; 7] = [1, 6, 15, 20, 15, 6, 1];
    let mut out = vec![0u8; width * height];
    for y in 0..height {
        for x in 0..width {
            let y0 = y.saturating_sub(3);
            let y1 = y.saturating_add(3).min(height - 1);
            let x0 = x.saturating_sub(3);
            let x1 = x.saturating_add(3).min(width - 1);
            let mut weighted_sum = 0u32;
            let mut weight_sum = 0u32;
            for yy in y0..=y1 {
                let wy = KERNEL[yy + 3 - y];
                for xx in x0..=x1 {
                    let weight = wy * KERNEL[xx + 3 - x];
                    weighted_sum += u32::from(src[yy * width + xx]) * weight;
                    weight_sum += weight;
                }
            }
            out[y * width + x] =
                rounded_mean_threshold_oracle(src[y * width + x], weighted_sum, weight_sum, offset);
        }
    }
    out
}

fn adaptive_mean_radius3_oracle(src: &[u8], width: usize, height: usize, offset: i16) -> Vec<u8> {
    adaptive_mean_oracle(src, width, height, 3, offset)
}

fn adaptive_mean_oracle(
    src: &[u8],
    width: usize,
    height: usize,
    radius: usize,
    offset: i16,
) -> Vec<u8> {
    let mut out = vec![0u8; width * height];
    for y in 0..height {
        for x in 0..width {
            let y0 = y.saturating_sub(radius);
            let y1 = y.saturating_add(radius).min(height - 1);
            let x0 = x.saturating_sub(radius);
            let x1 = x.saturating_add(radius).min(width - 1);
            let mut sum = 0u32;
            let mut count = 0u32;
            for yy in y0..=y1 {
                for xx in x0..=x1 {
                    sum += u32::from(src[yy * width + xx]);
                    count += 1;
                }
            }
            out[y * width + x] =
                rounded_mean_threshold_oracle(src[y * width + x], sum, count, offset);
        }
    }
    out
}

fn rounded_mean_threshold_oracle(value: u8, window_sum: u32, count: u32, offset: i16) -> u8 {
    let adjusted = i32::from(value) + i32::from(offset);
    if adjusted < 0 {
        return 0;
    }
    let rounded_mean = (u64::from(window_sum) + u64::from(count / 2)) / u64::from(count);
    if u64::from(adjusted as u32) >= rounded_mean {
        255
    } else {
        0
    }
}

#[test]
fn adaptive_gaussian_threshold_handles_large_radius_without_overflow() {
    let frame = FrameFixture::new(FixtureSize {
        width: 32,
        height: 24,
    })
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("frame");
    let mut mask = FrameFixture::new(FixtureSize {
        width: 32,
        height: 24,
    })
    .build_mask()
    .expect("mask");

    AdaptiveGaussianThreshold::new(AdaptiveThresholdConfig {
        radius: 12,
        offset: 4,
    })
    .apply(ThresholdArgs {
        src: &frame,
        dst: &mut mask,
    })
    .expect("adaptive Gaussian threshold");

    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert!(plane.data().iter().all(|value| *value == 255));
}

#[test]
fn hysteresis_threshold_keeps_weak_pixels_connected_to_strong_pixels() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 6,
        height: 3,
    })
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| match y {
            1 => row.data().copy_from_slice(&[0, 80, 90, 200, 0, 0]),
            2 => row.data().copy_from_slice(&[0, 0, 0, 0, 0, 80]),
            _ => row.data().fill(0),
        });
    let mut mask = FrameFixture::new(FixtureSize {
        width: 6,
        height: 3,
    })
    .stride_padding(1)
    .build_mask()
    .expect("mask");

    let mut threshold = HysteresisThreshold::new(HysteresisThresholdConfig { low: 64, high: 128 });
    threshold
        .apply(ThresholdArgs {
            src: &frame,
            dst: &mut mask,
        })
        .expect("hysteresis threshold");

    assert_eq!(threshold.scratch_diagnostics().named_regions, 1);
    let diagnostics = threshold.diagnostics();
    assert_eq!(diagnostics.classified_pixels, 18);
    assert_eq!(diagnostics.initial_strong_pixels, 1);
    assert_eq!(diagnostics.initial_weak_pixels, 3);
    assert_eq!(diagnostics.promoted_weak_pixels, 2);
    assert_eq!(diagnostics.queue_high_water, 2);
    assert!(diagnostics.classify_time_ns > 0);
    assert!(diagnostics.propagation_time_ns > 0);
    assert!(diagnostics.finalize_time_ns > 0);
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..6], &[0, 0, 0, 0, 0, 0]);
    assert_eq!(&plane.data()[6..7], &[0xA5]);
    assert_eq!(&plane.data()[7..13], &[0, 255, 255, 255, 0, 0]);
    assert_eq!(&plane.data()[14..20], &[0, 0, 0, 0, 0, 0]);
}

#[test]
fn hysteresis_threshold_reads_packed_luma_and_allocates_output() {
    let frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("frame");

    let output = HysteresisThreshold::new(HysteresisThresholdConfig {
        low: 128,
        high: 200,
    })
    .apply_with_output(ThresholdOutputArgs {
        src: &frame,
        output: MaskOutput::Alloc(MaskSpec {
            timestamp: 72,
            ..MaskSpec::default()
        }),
    })
    .expect("hysteresis threshold");

    let MaskOutputResult::Allocated(mask) = output else {
        panic!("expected allocated mask");
    };
    assert_eq!(mask.as_frame().descriptor().timestamp, 72);
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..2], &[255, 255]);
}

#[test]
fn hysteresis_threshold_clears_reused_destination_state() {
    let frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .pattern(FixturePattern::Zero)
    .build()
    .expect("frame");
    let mut mask = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .stride_padding(1)
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data()[..4].fill(255));

    HysteresisThreshold::new(HysteresisThresholdConfig { low: 64, high: 128 })
        .apply(ThresholdArgs {
            src: &frame,
            dst: &mut mask,
        })
        .expect("hysteresis threshold");

    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..4], &[0, 0, 0, 0]);
    assert_eq!(plane.data()[4], 0xA5);
    assert_eq!(&plane.data()[5..9], &[0, 0, 0, 0]);
    assert_eq!(plane.data()[9], 0xA5);
}

#[test]
fn hysteresis_threshold_has_expected_outputs_for_degenerate_shapes() {
    for (name, width, height, values, expected) in [
        (
            "one row connected weak run",
            5usize,
            1usize,
            vec![0, 80, 90, 200, 80],
            vec![0, 255, 255, 255, 255],
        ),
        (
            "one column connected weak run",
            1,
            5,
            vec![0, 80, 90, 200, 80],
            vec![0, 255, 255, 255, 255],
        ),
        ("empty odd mask", 5, 3, vec![0; 15], vec![0; 15]),
        ("full odd mask", 5, 3, vec![255; 15], vec![255; 15]),
        (
            "border touching diagonal weak chain",
            3,
            3,
            vec![
                200, 80, 0, //
                0, 80, 0, //
                0, 0, 80,
            ],
            vec![
                255, 255, 0, //
                0, 255, 0, //
                0, 0, 255,
            ],
        ),
    ] {
        let mut frame = FrameFixture::new(FixtureSize {
            width: width as u32,
            height: height as u32,
        })
        .build()
        .expect("frame");
        frame
            .visible_rows_mut(0)
            .expect("rows")
            .for_each_row_mut(|y, mut row| {
                let start = y * width;
                row.data().copy_from_slice(&values[start..start + width]);
            });

        let mut mask = FrameFixture::new(FixtureSize {
            width: width as u32,
            height: height as u32,
        })
        .stride_padding(2)
        .build_mask()
        .expect("mask");

        HysteresisThreshold::new(HysteresisThresholdConfig { low: 64, high: 128 })
            .apply(ThresholdArgs {
                src: &frame,
                dst: &mut mask,
            })
            .expect("hysteresis threshold");

        let plane = mask.as_frame().planes().pop().expect("mask plane");
        let stride = plane.stride();
        let mut actual = Vec::with_capacity(width * height);
        for y in 0..height {
            actual.extend_from_slice(&plane.data()[y * stride..y * stride + width]);
            assert!(
                plane.data()[y * stride + width..(y + 1) * stride]
                    .iter()
                    .all(|value| *value == 0xA5),
                "{name} padding changed"
            );
        }
        assert_eq!(actual, expected, "{name}");
    }
}

#[test]
fn hysteresis_threshold_matches_oracle_across_bench_fixture_patterns() {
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
            FixturePattern::BlurSpot {
                center: PointF { x: 7.14, y: 3.42 },
                radius: 7.65,
                high: 224,
                low: 24,
            },
        ),
    ];

    for (name, pattern) in patterns {
        let frame = FrameFixture::new(size)
            .format(FixtureFormat::R8)
            .stride_padding(3)
            .pattern(pattern)
            .build()
            .expect("frame");
        let expected = hysteresis_threshold_oracle(
            &visible_frame_bytes(&frame, width, height),
            width,
            height,
            64,
            128,
        );
        let mut mask = FrameFixture::new(size)
            .stride_padding(2)
            .build_mask()
            .expect("mask");

        HysteresisThreshold::new(HysteresisThresholdConfig { low: 64, high: 128 })
            .apply(ThresholdArgs {
                src: &frame,
                dst: &mut mask,
            })
            .expect("hysteresis threshold");

        assert_eq!(visible_mask_bytes(&mask, width, height), expected, "{name}");
        let plane = mask.as_frame().planes().pop().expect("mask plane");
        for y in 0..height {
            let row_padding = &plane.data()[y * plane.stride() + width..(y + 1) * plane.stride()];
            assert!(
                row_padding.iter().all(|value| *value == 0xA5),
                "{name} padding changed"
            );
        }
    }
}

#[test]
fn invert_mask_mutates_visible_rows_only() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .stride_padding(2)
    .pattern(FixturePattern::HorizontalGradient)
    .build_mask()
    .expect("mask");

    InvertMask::new()
        .apply(InvertMaskArgs { mask: &mut mask })
        .expect("invert");

    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..4], &[255, 254, 253, 252]);
    assert_eq!(&plane.data()[4..6], &[0xA5, 0xA5]);
    assert_eq!(&plane.data()[6..10], &[255, 254, 253, 252]);
    assert_eq!(&plane.data()[10..12], &[0xA5, 0xA5]);
}

#[test]
fn otsu_thresholds_bimodal_luma() {
    let frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .pattern(FixturePattern::Checkerboard {
        tile: 2,
        low: 0,
        high: 255,
    })
    .build()
    .expect("frame");
    let mut mask = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .stride_padding(1)
    .build_mask()
    .expect("mask");

    let level = OtsuThreshold::new()
        .apply(OtsuThresholdArgs {
            src: &frame,
            dst: &mut mask,
        })
        .expect("otsu");

    assert_eq!(level, 1);
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..4], &[0, 0, 255, 255]);
    assert_eq!(&plane.data()[4..5], &[0xA5]);
    assert_eq!(&plane.data()[5..9], &[0, 0, 255, 255]);
    assert_eq!(&plane.data()[9..10], &[0xA5]);
}

#[test]
fn otsu_tracks_histogram_and_can_allocate_output() {
    let frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("frame");
    let mut otsu = OtsuThreshold::new();

    let (mask, level) = otsu.apply_to_new(&frame, 55).expect("otsu");

    assert_eq!(mask.as_frame().descriptor().timestamp, 55);
    assert!(level > 0);
    assert_eq!(otsu.histogram().iter().sum::<u32>(), 4);
    assert_eq!(
        otsu.scratch_capacity_bytes(),
        std::mem::size_of::<[u32; 256]>()
    );
}

#[test]
fn histogram_thresholds_one_column_native_preserve_padding() {
    for (name, values, expected, threshold) in [
        ("otsu", [0, 0, 255, 255, 255], [0, 0, 255, 255, 255], "otsu"),
        (
            "triangle",
            [20, 20, 20, 20, 220],
            [0, 0, 0, 0, 255],
            "triangle",
        ),
    ] {
        let height = values.len();
        let mut frame = FrameFixture::new(FixtureSize {
            width: 1,
            height: height as u32,
        })
        .format(FixtureFormat::R8)
        .stride_padding(3)
        .pattern(FixturePattern::Zero)
        .build()
        .expect("frame");
        frame
            .visible_rows_mut(0)
            .expect("rows")
            .for_each_row_mut(|y, mut row| {
                row.data()[0] = values[y];
            });
        let mut mask = FrameFixture::new(FixtureSize {
            width: 1,
            height: height as u32,
        })
        .stride_padding(2)
        .build_mask()
        .expect("mask");

        let level = match threshold {
            "otsu" => OtsuThreshold::new()
                .apply(OtsuThresholdArgs {
                    src: &frame,
                    dst: &mut mask,
                })
                .expect("otsu"),
            "triangle" => TriangleThreshold::new()
                .apply(OtsuThresholdArgs {
                    src: &frame,
                    dst: &mut mask,
                })
                .expect("triangle"),
            _ => unreachable!(),
        };

        assert!(level > 0, "{name} level");
        let plane = mask.as_frame().planes().pop().expect("mask plane");
        let stride = plane.stride();
        for y in 0..height {
            assert_eq!(plane.data()[y * stride], expected[y], "{name} row {y}");
            assert_eq!(
                &plane.data()[y * stride + 1..y * stride + stride],
                &[0xA5; 2],
                "{name} row {y} padding"
            );
        }
    }
}

#[test]
fn triangle_threshold_handles_skewed_histogram() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 8,
        height: 1,
    })
    .pattern(FixturePattern::Solid(20))
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data()[6] = 220;
            row.data()[7] = 220;
        });
    let mut mask = FrameFixture::new(FixtureSize {
        width: 8,
        height: 1,
    })
    .build_mask()
    .expect("mask");

    let mut triangle = TriangleThreshold::new();
    let level = triangle
        .apply(OtsuThresholdArgs {
            src: &frame,
            dst: &mut mask,
        })
        .expect("triangle");

    assert!(level >= 20);
    assert_eq!(
        triangle.scratch_capacity_bytes(),
        std::mem::size_of::<[u32; 256]>()
    );
    assert_eq!(
        mask.as_frame().planes().pop().unwrap().data(),
        &[0, 0, 0, 0, 0, 0, 255, 255]
    );
}

#[test]
fn histogram_thresholds_keep_fixed_scratch_capacity_across_frames() {
    let first = FrameFixture::new(FixtureSize {
        width: 8,
        height: 1,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("first");
    let second = FrameFixture::new(FixtureSize {
        width: 8,
        height: 1,
    })
    .pattern(FixturePattern::Solid(17))
    .build()
    .expect("second");
    let mut mask = FrameFixture::new(FixtureSize {
        width: 8,
        height: 1,
    })
    .build_mask()
    .expect("mask");
    let fixed_capacity = std::mem::size_of::<[u32; 256]>();
    let mut otsu = OtsuThreshold::new();
    let mut triangle = TriangleThreshold::new();

    otsu.apply(OtsuThresholdArgs {
        src: &first,
        dst: &mut mask,
    })
    .expect("otsu first");
    assert_eq!(otsu.scratch_capacity_bytes(), fixed_capacity);
    otsu.apply(OtsuThresholdArgs {
        src: &second,
        dst: &mut mask,
    })
    .expect("otsu second");
    assert_eq!(otsu.scratch_capacity_bytes(), fixed_capacity);

    triangle
        .apply(OtsuThresholdArgs {
            src: &first,
            dst: &mut mask,
        })
        .expect("triangle first");
    assert_eq!(triangle.scratch_capacity_bytes(), fixed_capacity);
    triangle
        .apply(OtsuThresholdArgs {
            src: &second,
            dst: &mut mask,
        })
        .expect("triangle second");
    assert_eq!(triangle.scratch_capacity_bytes(), fixed_capacity);
}

#[test]
fn adaptive_thresholds_retain_local_scratch_across_frame_sizes() {
    let large = FrameFixture::new(FixtureSize {
        width: 13,
        height: 7,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("large");
    let small = FrameFixture::new(FixtureSize {
        width: 5,
        height: 3,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(64))
    .build()
    .expect("small");
    let mut large_mask = FrameFixture::new(FixtureSize {
        width: 13,
        height: 7,
    })
    .build_mask()
    .expect("large mask");
    let mut small_mask = FrameFixture::new(FixtureSize {
        width: 5,
        height: 3,
    })
    .build_mask()
    .expect("small mask");

    let mut mean = AdaptiveMeanThreshold::new(AdaptiveThresholdConfig {
        radius: 3,
        offset: 2,
    });
    mean.apply(ThresholdArgs {
        src: &large,
        dst: &mut large_mask,
    })
    .expect("mean large");
    let mean_capacity = mean.scratch_diagnostics().capacity_bytes;
    assert!(mean_capacity > 0);
    mean.apply(ThresholdArgs {
        src: &small,
        dst: &mut small_mask,
    })
    .expect("mean small");
    assert_eq!(mean.scratch_diagnostics().capacity_bytes, mean_capacity);

    let mut gaussian = AdaptiveGaussianThreshold::new(AdaptiveThresholdConfig {
        radius: 3,
        offset: 2,
    });
    gaussian
        .apply(ThresholdArgs {
            src: &large,
            dst: &mut large_mask,
        })
        .expect("gaussian large");
    let gaussian_capacity = gaussian.scratch_diagnostics().capacity_bytes;
    assert!(gaussian_capacity > 0);
    gaussian
        .apply(ThresholdArgs {
            src: &small,
            dst: &mut small_mask,
        })
        .expect("gaussian small");
    assert_eq!(
        gaussian.scratch_diagnostics().capacity_bytes,
        gaussian_capacity
    );
}

fn hysteresis_threshold_oracle(
    source: &[u8],
    width: usize,
    height: usize,
    low: u8,
    high: u8,
) -> Vec<u8> {
    let mut state = source
        .iter()
        .map(|value| {
            if *value >= high {
                2u8
            } else if *value >= low {
                1u8
            } else {
                0u8
            }
        })
        .collect::<Vec<_>>();
    let mut queue = Vec::new();
    for (index, value) in state.iter().enumerate() {
        if *value == 2 {
            queue.push(index);
        }
    }
    let mut head = 0usize;
    while head < queue.len() {
        let index = queue[head];
        head += 1;
        let x = index % width;
        let y = index / width;
        let y_min = y.saturating_sub(1);
        let y_max = y.saturating_add(1).min(height.saturating_sub(1));
        let x_min = x.saturating_sub(1);
        let x_max = x.saturating_add(1).min(width.saturating_sub(1));
        for yy in y_min..=y_max {
            for xx in x_min..=x_max {
                let neighbor = yy * width + xx;
                if state[neighbor] == 1 {
                    state[neighbor] = 2;
                    queue.push(neighbor);
                }
            }
        }
    }
    state
        .into_iter()
        .map(|value| if value == 2 { 255 } else { 0 })
        .collect()
}

fn visible_frame_bytes(frame: &FrameLease, width: usize, height: usize) -> Vec<u8> {
    let plane = frame.planes().pop().expect("plane");
    let mut out = Vec::with_capacity(width.saturating_mul(height));
    for y in 0..height {
        let start = y * plane.stride();
        out.extend_from_slice(&plane.data()[start..start + width]);
    }
    out
}

fn visible_mask_bytes(mask: &MaskFrame, width: usize, height: usize) -> Vec<u8> {
    let plane = mask.as_frame().planes().pop().expect("plane");
    let mut out = Vec::with_capacity(width.saturating_mul(height));
    for y in 0..height {
        let start = y * plane.stride();
        out.extend_from_slice(&plane.data()[start..start + width]);
    }
    out
}
