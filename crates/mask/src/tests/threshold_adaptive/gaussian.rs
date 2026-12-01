use super::*;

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
            src: (&frame).into(),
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
            src: (&frame).into(),
            dst: &mut mask,
        })
        .expect("adaptive Gaussian threshold");

    let diagnostics = threshold.scratch_diagnostics();
    assert_eq!(diagnostics.named_regions, 0);
    // Radius-3 column sums, or the two column-sum byte planes on the vector
    // route.
    assert!(diagnostics.peak_capacity_bytes >= 2 * 9);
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

    AdaptiveGaussianThreshold::new(AdaptiveThresholdConfig {
        radius: 3,
        offset: -4,
    })
    .apply(ThresholdArgs {
        src: (&frame).into(),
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
        src: (&frame).into(),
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
        src: (&frame).into(),
        dst: &mut mask,
    })
    .expect("adaptive Gaussian threshold one-column");

    let expected = adaptive_gaussian_radius3_oracle(&values, width, height, 5);
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    let stride = plane.stride();
    for (y, &expected_value) in expected.iter().enumerate().take(height) {
        assert_eq!(plane.data()[y * stride], expected_value, "row {y}");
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
        .write()
        .expect("write")
        .plane(0)
        .expect("plane")
        .data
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
        src: (&frame).into(),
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
        src: (&frame).into(),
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
        src: (&frame).into(),
        dst: &mut mask,
    })
    .expect("adaptive Gaussian threshold");

    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert!(plane.data().iter().all(|value| *value == 255));
}
