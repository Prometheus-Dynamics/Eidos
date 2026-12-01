use super::*;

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
        src: (&frame).into(),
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
        src: (&frame).into(),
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
        src: (&frame).into(),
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
        src: (&frame).into(),
        dst: &mut mask,
    })
    .expect("adaptive threshold one-column");

    let expected = adaptive_mean_radius3_oracle(&values, width, height, 5);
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
