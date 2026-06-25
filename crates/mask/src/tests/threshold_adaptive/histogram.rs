use super::*;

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
        for (y, &expected_value) in expected.iter().enumerate().take(height) {
            assert_eq!(plane.data()[y * stride], expected_value, "{name} row {y}");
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
