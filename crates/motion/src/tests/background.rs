use super::*;
use eidos_core::EidosError;
use eidos_test_fixtures::{FixtureFormat, FixturePattern, FixtureSize, FrameFixture};

#[test]
fn running_average_background_initializes_from_first_frame() {
    let frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .pattern(FixturePattern::Solid(42))
    .build()
    .expect("frame");
    let mut dst = motion_mask(3, 2, 1);
    let mut model = RunningAverageBackground::new(RunningAverageBackgroundConfig::default());

    model
        .apply(RunningAverageBackgroundArgs {
            frame: &frame,
            dst: &mut dst,
        })
        .expect("background");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..3], &[0, 0, 0]);
    assert_eq!(&plane.data()[3..4], &[0xA5]);
    assert_eq!(&plane.data()[4..7], &[0, 0, 0]);
    assert_eq!(model.dimensions(), Some((3, 2)));
    assert_eq!(model.frame_count(), 1);
}

#[test]
fn running_average_background_marks_changes_and_adapts_model() {
    let first = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .pattern(FixturePattern::Solid(0))
    .build()
    .expect("first");
    let second = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .pattern(FixturePattern::Solid(100))
    .build()
    .expect("second");
    let mut dst = motion_mask(2, 1, 0);
    let mut model = RunningAverageBackground::new(RunningAverageBackgroundConfig {
        alpha: 0.5,
        threshold: 60,
        ..RunningAverageBackgroundConfig::default()
    });

    model
        .apply(RunningAverageBackgroundArgs {
            frame: &first,
            dst: &mut dst,
        })
        .expect("initialize");
    model
        .apply(RunningAverageBackgroundArgs {
            frame: &second,
            dst: &mut dst,
        })
        .expect("second");
    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..2], &[255, 255]);
    assert_eq!(model.frame_count(), 2);

    model
        .apply(RunningAverageBackgroundArgs {
            frame: &second,
            dst: &mut dst,
        })
        .expect("third");
    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..2], &[0, 0]);
    assert_eq!(model.frame_count(), 3);
}

#[test]
fn background_models_expose_confidence_update_controls_and_boundaries() {
    let first = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .pattern(FixturePattern::Solid(10))
    .build()
    .expect("first");
    let second = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .pattern(FixturePattern::Solid(110))
    .build()
    .expect("second");
    let mut dst = motion_mask(1, 1, 0);
    let mut model = RunningAverageBackground::new(RunningAverageBackgroundConfig {
        alpha: 1.0,
        threshold: 20,
        update_policy: BackgroundUpdatePolicy::Freeze,
        ..RunningAverageBackgroundConfig::default()
    });

    model
        .apply(RunningAverageBackgroundArgs {
            frame: &first,
            dst: &mut dst,
        })
        .expect("initialize");
    model
        .apply(RunningAverageBackgroundArgs {
            frame: &second,
            dst: &mut dst,
        })
        .expect("frozen update");

    assert!(model.confidence_at(0, 0, 10).expect("confidence").value > 0.99);
    assert!(model.confidence_at(0, 0, 110).expect("confidence").value < 0.7);
    assert_eq!(
        RunningAverageBackgroundConfig::default().shadow_policy,
        BackgroundShadowPolicy::Disabled
    );
    assert_eq!(
        background_model_boundaries(),
        [
            BackgroundModelBoundary::RunningAverage,
            BackgroundModelBoundary::RunningVariance,
            BackgroundModelBoundary::MedianDeferred,
            BackgroundModelBoundary::MixtureDeferred,
        ]
    );
}

#[test]
fn running_average_background_reads_first_class_luma_sources() {
    for format in [
        FixtureFormat::Rgb3,
        FixtureFormat::Bgr3,
        FixtureFormat::Rgba,
        FixtureFormat::Bgra,
        FixtureFormat::Yuyv,
        FixtureFormat::Nv12,
    ] {
        let first = FrameFixture::new(FixtureSize {
            width: 2,
            height: 2,
        })
        .format(format)
        .pattern(FixturePattern::Solid(0))
        .build()
        .expect("first");
        let second = FrameFixture::new(FixtureSize {
            width: 2,
            height: 2,
        })
        .format(format)
        .pattern(FixturePattern::Solid(255))
        .build()
        .expect("second");
        let mut dst = motion_mask(2, 2, 0);
        let mut model = RunningAverageBackground::new(RunningAverageBackgroundConfig {
            threshold: 100,
            ..RunningAverageBackgroundConfig::default()
        });

        model
            .apply(RunningAverageBackgroundArgs {
                frame: &first,
                dst: &mut dst,
            })
            .expect("initialize");
        model
            .apply(RunningAverageBackgroundArgs {
                frame: &second,
                dst: &mut dst,
            })
            .expect("second");

        let plane = dst.as_frame().planes().pop().expect("dst plane");
        assert_eq!(&plane.data()[0..4], &[255, 255, 255, 255]);
    }
}

#[test]
fn running_average_background_reset_allows_new_dimensions() {
    let first = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .build()
    .expect("first");
    let second = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .build()
    .expect("second");
    let mut dst = motion_mask(2, 1, 0);
    let mut model = RunningAverageBackground::new(RunningAverageBackgroundConfig::default());

    model
        .apply(RunningAverageBackgroundArgs {
            frame: &first,
            dst: &mut dst,
        })
        .expect("initialize");
    assert_eq!(model.dimensions(), Some((2, 1)));

    model.reset();
    let mut dst = motion_mask(3, 1, 0);
    model
        .apply(RunningAverageBackgroundArgs {
            frame: &second,
            dst: &mut dst,
        })
        .expect("reinitialize");

    assert_eq!(model.dimensions(), Some((3, 1)));
    assert_eq!(model.frame_count(), 1);
}

#[test]
fn running_average_background_rejects_invalid_alpha_and_shape_changes() {
    let first = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .build()
    .expect("first");
    let second = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .build()
    .expect("second");
    let mut dst = motion_mask(2, 1, 0);
    let mut invalid = RunningAverageBackground::new(RunningAverageBackgroundConfig {
        alpha: 1.5,
        ..RunningAverageBackgroundConfig::default()
    });
    let err = invalid
        .apply(RunningAverageBackgroundArgs {
            frame: &first,
            dst: &mut dst,
        })
        .expect_err("invalid alpha should fail");
    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));

    let mut model = RunningAverageBackground::new(RunningAverageBackgroundConfig::default());
    model
        .apply(RunningAverageBackgroundArgs {
            frame: &first,
            dst: &mut dst,
        })
        .expect("initialize");
    let mut dst = motion_mask(3, 1, 0);
    let err = model
        .apply(RunningAverageBackgroundArgs {
            frame: &second,
            dst: &mut dst,
        })
        .expect_err("shape change should fail");
    assert!(matches!(err, EidosError::IncompatibleFrames { .. }));
}

#[test]
fn running_variance_background_initializes_from_first_frame() {
    let frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .pattern(FixturePattern::Solid(42))
    .build()
    .expect("frame");
    let mut dst = motion_mask(3, 2, 1);
    let mut model = RunningVarianceBackground::new(RunningVarianceBackgroundConfig::default());

    model
        .apply(RunningVarianceBackgroundArgs {
            frame: &frame,
            dst: &mut dst,
        })
        .expect("background");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..3], &[0, 0, 0]);
    assert_eq!(&plane.data()[3..4], &[0xA5]);
    assert_eq!(&plane.data()[4..7], &[0, 0, 0]);
    assert_eq!(model.dimensions(), Some((3, 2)));
    assert_eq!(model.frame_count(), 1);
}

#[test]
fn running_variance_background_uses_sigma_gate_and_adapts() {
    let first = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .pattern(FixturePattern::Solid(100))
    .build()
    .expect("first");
    let small_change = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .pattern(FixturePattern::Solid(108))
    .build()
    .expect("small change");
    let large_change = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .pattern(FixturePattern::Solid(140))
    .build()
    .expect("large change");
    let mut dst = motion_mask(2, 1, 0);
    let mut model = RunningVarianceBackground::new(RunningVarianceBackgroundConfig {
        alpha: 0.5,
        variance_alpha: 0.5,
        threshold: 0,
        sigma_threshold: 3.0,
        initial_variance: 16.0,
        ..RunningVarianceBackgroundConfig::default()
    });

    model
        .apply(RunningVarianceBackgroundArgs {
            frame: &first,
            dst: &mut dst,
        })
        .expect("initialize");
    model
        .apply(RunningVarianceBackgroundArgs {
            frame: &small_change,
            dst: &mut dst,
        })
        .expect("small change");
    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..2], &[0, 0]);

    model
        .apply(RunningVarianceBackgroundArgs {
            frame: &large_change,
            dst: &mut dst,
        })
        .expect("large change");
    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..2], &[255, 255]);

    model
        .apply(RunningVarianceBackgroundArgs {
            frame: &large_change,
            dst: &mut dst,
        })
        .expect("adapted large change");
    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..2], &[0, 0]);
    assert_eq!(model.frame_count(), 4);
}

#[test]
fn running_variance_background_reads_first_class_luma_sources() {
    for format in [
        FixtureFormat::Rgb3,
        FixtureFormat::Bgr3,
        FixtureFormat::Rgba,
        FixtureFormat::Bgra,
        FixtureFormat::Yuyv,
        FixtureFormat::Nv12,
    ] {
        let first = FrameFixture::new(FixtureSize {
            width: 2,
            height: 2,
        })
        .format(format)
        .pattern(FixturePattern::Solid(0))
        .build()
        .expect("first");
        let second = FrameFixture::new(FixtureSize {
            width: 2,
            height: 2,
        })
        .format(format)
        .pattern(FixturePattern::Solid(255))
        .build()
        .expect("second");
        let mut dst = motion_mask(2, 2, 0);
        let mut model = RunningVarianceBackground::new(RunningVarianceBackgroundConfig {
            threshold: 100,
            sigma_threshold: 0.0,
            ..RunningVarianceBackgroundConfig::default()
        });

        model
            .apply(RunningVarianceBackgroundArgs {
                frame: &first,
                dst: &mut dst,
            })
            .expect("initialize");
        model
            .apply(RunningVarianceBackgroundArgs {
                frame: &second,
                dst: &mut dst,
            })
            .expect("second");

        let plane = dst.as_frame().planes().pop().expect("dst plane");
        assert_eq!(&plane.data()[0..4], &[255, 255, 255, 255]);
    }
}

#[test]
fn running_variance_background_reset_allows_new_dimensions() {
    let first = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .build()
    .expect("first");
    let second = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .build()
    .expect("second");
    let mut dst = motion_mask(2, 1, 0);
    let mut model = RunningVarianceBackground::new(RunningVarianceBackgroundConfig::default());

    model
        .apply(RunningVarianceBackgroundArgs {
            frame: &first,
            dst: &mut dst,
        })
        .expect("initialize");
    assert_eq!(model.dimensions(), Some((2, 1)));

    model.reset();
    let mut dst = motion_mask(3, 1, 0);
    model
        .apply(RunningVarianceBackgroundArgs {
            frame: &second,
            dst: &mut dst,
        })
        .expect("reinitialize");

    assert_eq!(model.dimensions(), Some((3, 1)));
    assert_eq!(model.frame_count(), 1);
}

#[test]
fn running_variance_background_rejects_invalid_config_and_shape_changes() {
    let first = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .build()
    .expect("first");
    let second = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .build()
    .expect("second");
    let mut dst = motion_mask(2, 1, 0);
    for config in [
        RunningVarianceBackgroundConfig {
            alpha: 1.5,
            ..RunningVarianceBackgroundConfig::default()
        },
        RunningVarianceBackgroundConfig {
            variance_alpha: -0.1,
            ..RunningVarianceBackgroundConfig::default()
        },
        RunningVarianceBackgroundConfig {
            sigma_threshold: f32::NAN,
            ..RunningVarianceBackgroundConfig::default()
        },
        RunningVarianceBackgroundConfig {
            initial_variance: -1.0,
            ..RunningVarianceBackgroundConfig::default()
        },
    ] {
        let mut invalid = RunningVarianceBackground::new(config);
        let err = invalid
            .apply(RunningVarianceBackgroundArgs {
                frame: &first,
                dst: &mut dst,
            })
            .expect_err("invalid config should fail");
        assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
    }

    let mut model = RunningVarianceBackground::new(RunningVarianceBackgroundConfig::default());
    model
        .apply(RunningVarianceBackgroundArgs {
            frame: &first,
            dst: &mut dst,
        })
        .expect("initialize");
    let mut dst = motion_mask(3, 1, 0);
    let err = model
        .apply(RunningVarianceBackgroundArgs {
            frame: &second,
            dst: &mut dst,
        })
        .expect_err("shape change should fail");
    assert!(matches!(err, EidosError::IncompatibleFrames { .. }));
}
