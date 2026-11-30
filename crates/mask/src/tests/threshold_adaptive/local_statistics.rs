use super::*;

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
            src: (&frame).into(),
            dst: &mut mask,
        })
        .expect("Bradley-Roth threshold");

    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..3], &[0, 255, 255]);
    assert_eq!(&plane.data()[3..4], &[0xA5]);
    // The retained buffer is the integral image, or the two column-sum byte
    // planes on the vector route.
    assert!(threshold.scratch_diagnostics().peak_capacity_bytes >= 2 * 3);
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
        src: (&frame).into(),
        dst: &mut sauvola_mask,
    })
    .expect("sauvola");
    NiblackThreshold::new(LocalThresholdConfig {
        radius: 1,
        k_milli: -200,
    })
    .apply(ThresholdArgs {
        src: (&frame).into(),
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
            .contains(&255)
    );
    assert!(
        niblack_mask
            .as_frame()
            .planes()
            .pop()
            .unwrap()
            .data()
            .contains(&0)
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
        .write()
        .expect("write")
        .plane(0)
        .expect("plane")
        .data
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
            src: (&frame).into(),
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
    // Native rows keep only per-column state: two column sums and two prefix
    // rows of `i32`.
    assert_eq!(diagnostics.named_regions, 0);
    assert!(diagnostics.peak_capacity_bytes <= (4 * 7 + 2) * core::mem::size_of::<i32>());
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
        src: (&frame).into(),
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
        .write()
        .expect("write")
        .plane(0)
        .expect("plane")
        .data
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
            src: (&frame).into(),
            dst: &mut sauvola_mask,
        })
        .expect("integral sauvola");
    let mut niblack = IntegralNiblackThreshold::new(LocalThresholdConfig {
        radius: 2,
        k_milli: -200,
    });
    niblack
        .apply(ThresholdArgs {
            src: (&frame).into(),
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
                        src: (&frame).into(),
                        dst: &mut mask,
                    },
                )
            }
            LocalStatisticsOracleMode::Niblack => {
                NiblackThreshold::new(LocalThresholdConfig { radius: 3, k_milli }).apply(
                    ThresholdArgs {
                        src: (&frame).into(),
                        dst: &mut mask,
                    },
                )
            }
        }
        .expect("local statistics threshold one-column");

        let expected = local_statistics_threshold_oracle(&values, width, height, 3, k_milli, mode);
        let plane = mask.as_frame().planes().pop().expect("mask plane");
        let stride = plane.stride();
        for (y, &expected_value) in expected.iter().enumerate().take(height) {
            assert_eq!(plane.data()[y * stride], expected_value, "{name} row {y}");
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
        .write()
        .expect("write")
        .plane(0)
        .expect("source plane")
        .data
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
            src: (&frame).into(),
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
        .write()
        .expect("write")
        .plane(0)
        .expect("source plane")
        .data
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
        src: (&frame).into(),
        dst: &mut cascade_mask,
    })
    .expect("mean-Sauvola cascade");
    SauvolaThreshold::new(LocalThresholdConfig {
        radius: 1,
        k_milli: 200,
    })
    .apply(ThresholdArgs {
        src: (&frame).into(),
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
