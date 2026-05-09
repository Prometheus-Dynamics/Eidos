use super::*;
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

    let level = TriangleThreshold::new()
        .apply(OtsuThresholdArgs {
            src: &frame,
            dst: &mut mask,
        })
        .expect("triangle");

    assert!(level >= 20);
    assert_eq!(
        mask.as_frame().planes().pop().unwrap().data(),
        &[0, 0, 0, 0, 0, 0, 255, 255]
    );
}
