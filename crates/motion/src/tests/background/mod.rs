use super::*;
use eidos_core::{CvInstrumentedOp, CvMetricsLevel, CvPathKind, EidosError, FrameLease};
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
fn background_models_report_model_footprint_metrics() {
    let frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .pattern(FixturePattern::Solid(42))
    .build()
    .expect("frame");
    let mut dst = motion_mask(3, 2, 1);

    let mut average = RunningAverageBackground::new(RunningAverageBackgroundConfig::default())
        .with_metrics_level(CvMetricsLevel::Summary);
    average
        .apply(RunningAverageBackgroundArgs {
            frame: &frame,
            dst: &mut dst,
        })
        .expect("average");
    assert_eq!(average.metrics().selected_path, CvPathKind::Native);
    assert_eq!(average.metrics().counters.model_bytes_read, 24);
    assert_eq!(average.metrics().counters.model_footprint_bytes, 24);

    let mut variance = RunningVarianceBackground::new(RunningVarianceBackgroundConfig::default())
        .with_metrics_level(CvMetricsLevel::Summary);
    variance
        .apply(RunningVarianceBackgroundArgs {
            frame: &frame,
            dst: &mut dst,
        })
        .expect("variance");
    assert_eq!(variance.metrics().selected_path, CvPathKind::Native);
    assert_eq!(variance.metrics().counters.model_bytes_read, 48);
    assert_eq!(variance.metrics().counters.model_footprint_bytes, 48);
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
fn running_average_background_matches_full_frame_oracle_for_update_policies() {
    let first_values = [10, 40, 80, 120, 30, 60, 90, 150, 0, 100, 160, 220];
    let second_values = [12, 70, 60, 160, 80, 50, 125, 120, 40, 140, 130, 210];
    let third_values = [30, 65, 100, 130, 85, 90, 110, 170, 10, 100, 170, 250];
    let first = grey_frame(4, 3, 2, &first_values);
    let second = grey_frame(4, 3, 2, &second_values);
    let third = grey_frame(4, 3, 2, &third_values);

    for update_policy in [
        BackgroundUpdatePolicy::AdaptAlways,
        BackgroundUpdatePolicy::AdaptUnchangedOnly,
        BackgroundUpdatePolicy::Freeze,
    ] {
        let config = RunningAverageBackgroundConfig {
            alpha: 0.25,
            threshold: 25,
            update_policy,
            ..RunningAverageBackgroundConfig::default()
        };
        let mut model = RunningAverageBackground::new(config);
        let mut dst = motion_mask(4, 3, 2);
        let mut expected_model: Vec<f32> =
            first_values.iter().map(|&value| f32::from(value)).collect();

        model
            .apply(RunningAverageBackgroundArgs {
                frame: &first,
                dst: &mut dst,
            })
            .expect("initialize");
        assert_eq!(
            visible_mask_pixels(&dst, 4, 3),
            vec![0; 12],
            "initial frame should only seed the {update_policy:?} model"
        );

        let expected_second =
            running_average_oracle_step(config, &mut expected_model, &second_values);
        model
            .apply(RunningAverageBackgroundArgs {
                frame: &second,
                dst: &mut dst,
            })
            .expect("second");
        assert_eq!(
            visible_mask_pixels(&dst, 4, 3),
            expected_second,
            "second frame {update_policy:?}"
        );

        let expected_third =
            running_average_oracle_step(config, &mut expected_model, &third_values);
        model
            .apply(RunningAverageBackgroundArgs {
                frame: &third,
                dst: &mut dst,
            })
            .expect("third");
        assert_eq!(
            visible_mask_pixels(&dst, 4, 3),
            expected_third,
            "third frame {update_policy:?}"
        );

        for (index, expected_background) in expected_model.iter().enumerate() {
            let x = index % 4;
            let y = index / 4;
            let actual = model
                .confidence_at(x, y, third_values[index])
                .expect("confidence");
            let expected_confidence = (1.0
                - (f32::from(third_values[index]) - *expected_background).abs() / 255.0)
                .clamp(0.0, 1.0);
            assert!(
                (actual.value - expected_confidence).abs() < 1e-6,
                "confidence {update_policy:?} at ({x},{y})"
            );
        }
    }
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
fn running_variance_background_matches_full_frame_oracle_for_sigma_and_update_policies() {
    let first_values = [40, 80, 120, 160, 20, 60, 100, 140, 0, 90, 150, 210];
    let second_values = [45, 110, 130, 200, 45, 55, 135, 130, 35, 130, 120, 220];
    let third_values = [70, 100, 170, 180, 35, 95, 125, 175, 10, 100, 190, 250];
    let first = grey_frame(4, 3, 1, &first_values);
    let second = grey_frame(4, 3, 1, &second_values);
    let third = grey_frame(4, 3, 1, &third_values);

    for update_policy in [
        BackgroundUpdatePolicy::AdaptAlways,
        BackgroundUpdatePolicy::AdaptUnchangedOnly,
        BackgroundUpdatePolicy::Freeze,
    ] {
        let config = RunningVarianceBackgroundConfig {
            alpha: 0.5,
            variance_alpha: 0.25,
            threshold: 18,
            sigma_threshold: 2.0,
            initial_variance: 36.0,
            update_policy,
            ..RunningVarianceBackgroundConfig::default()
        };
        let mut model = RunningVarianceBackground::new(config);
        let mut dst = motion_mask(4, 3, 1);
        let mut expected_mean: Vec<f32> =
            first_values.iter().map(|&value| f32::from(value)).collect();
        let mut expected_variance = vec![config.initial_variance; first_values.len()];

        model
            .apply(RunningVarianceBackgroundArgs {
                frame: &first,
                dst: &mut dst,
            })
            .expect("initialize");
        assert_eq!(
            visible_mask_pixels(&dst, 4, 3),
            vec![0; 12],
            "initial frame should only seed the {update_policy:?} variance model"
        );

        let expected_second = running_variance_oracle_step(
            config,
            &mut expected_mean,
            &mut expected_variance,
            &second_values,
        );
        model
            .apply(RunningVarianceBackgroundArgs {
                frame: &second,
                dst: &mut dst,
            })
            .expect("second");
        assert_eq!(
            visible_mask_pixels(&dst, 4, 3),
            expected_second,
            "second frame {update_policy:?}"
        );

        let expected_third = running_variance_oracle_step(
            config,
            &mut expected_mean,
            &mut expected_variance,
            &third_values,
        );
        model
            .apply(RunningVarianceBackgroundArgs {
                frame: &third,
                dst: &mut dst,
            })
            .expect("third");
        assert_eq!(
            visible_mask_pixels(&dst, 4, 3),
            expected_third,
            "third frame {update_policy:?}"
        );

        for (index, (&mean, &variance)) in expected_mean.iter().zip(&expected_variance).enumerate()
        {
            let x = index % 4;
            let y = index / 4;
            let actual = model
                .confidence_at(x, y, third_values[index])
                .expect("confidence");
            let normalized =
                (f32::from(third_values[index]) - mean).abs() / variance.max(1.0).sqrt().max(1.0);
            let expected_confidence =
                (1.0 - normalized / config.sigma_threshold.max(1.0)).clamp(0.0, 1.0);
            assert!(
                (actual.value - expected_confidence).abs() < 1e-6,
                "confidence {update_policy:?} at ({x},{y})"
            );
        }
    }
}

#[test]
fn running_background_models_match_one_column_oracles_without_touching_padding() {
    let first_values = [10, 40, 80, 120, 200];
    let second_values = [12, 80, 50, 180, 160];
    let third_values = [30, 75, 100, 160, 210];
    let first = grey_frame(1, 5, 3, &first_values);
    let second = grey_frame(1, 5, 3, &second_values);
    let third = grey_frame(1, 5, 3, &third_values);

    let average_config = RunningAverageBackgroundConfig {
        alpha: 0.25,
        threshold: 25,
        update_policy: BackgroundUpdatePolicy::AdaptAlways,
        ..RunningAverageBackgroundConfig::default()
    };
    let mut average = RunningAverageBackground::new(average_config);
    let mut average_dst = motion_mask(1, 5, 2);
    let mut expected_average_model: Vec<f32> =
        first_values.iter().map(|&value| f32::from(value)).collect();

    average
        .apply(RunningAverageBackgroundArgs {
            frame: &first,
            dst: &mut average_dst,
        })
        .expect("average initialize");
    assert_eq!(visible_mask_pixels(&average_dst, 1, 5), vec![0; 5]);
    assert_mask_padding(&average_dst, 1, 5, 2);

    let expected_average_second =
        running_average_oracle_step(average_config, &mut expected_average_model, &second_values);
    average
        .apply(RunningAverageBackgroundArgs {
            frame: &second,
            dst: &mut average_dst,
        })
        .expect("average second");
    assert_eq!(
        visible_mask_pixels(&average_dst, 1, 5),
        expected_average_second
    );
    assert_mask_padding(&average_dst, 1, 5, 2);

    let expected_average_third =
        running_average_oracle_step(average_config, &mut expected_average_model, &third_values);
    average
        .apply(RunningAverageBackgroundArgs {
            frame: &third,
            dst: &mut average_dst,
        })
        .expect("average third");
    assert_eq!(
        visible_mask_pixels(&average_dst, 1, 5),
        expected_average_third
    );
    assert_mask_padding(&average_dst, 1, 5, 2);

    let variance_config = RunningVarianceBackgroundConfig {
        alpha: 0.5,
        variance_alpha: 0.25,
        threshold: 18,
        sigma_threshold: 2.0,
        initial_variance: 36.0,
        update_policy: BackgroundUpdatePolicy::AdaptAlways,
        ..RunningVarianceBackgroundConfig::default()
    };
    let mut variance = RunningVarianceBackground::new(variance_config);
    let mut variance_dst = motion_mask(1, 5, 2);
    let mut expected_mean: Vec<f32> = first_values.iter().map(|&value| f32::from(value)).collect();
    let mut expected_variance = vec![variance_config.initial_variance; first_values.len()];

    variance
        .apply(RunningVarianceBackgroundArgs {
            frame: &first,
            dst: &mut variance_dst,
        })
        .expect("variance initialize");
    assert_eq!(visible_mask_pixels(&variance_dst, 1, 5), vec![0; 5]);
    assert_mask_padding(&variance_dst, 1, 5, 2);

    let expected_variance_second = running_variance_oracle_step(
        variance_config,
        &mut expected_mean,
        &mut expected_variance,
        &second_values,
    );
    variance
        .apply(RunningVarianceBackgroundArgs {
            frame: &second,
            dst: &mut variance_dst,
        })
        .expect("variance second");
    assert_eq!(
        visible_mask_pixels(&variance_dst, 1, 5),
        expected_variance_second
    );
    assert_mask_padding(&variance_dst, 1, 5, 2);

    let expected_variance_third = running_variance_oracle_step(
        variance_config,
        &mut expected_mean,
        &mut expected_variance,
        &third_values,
    );
    variance
        .apply(RunningVarianceBackgroundArgs {
            frame: &third,
            dst: &mut variance_dst,
        })
        .expect("variance third");
    assert_eq!(
        visible_mask_pixels(&variance_dst, 1, 5),
        expected_variance_third
    );
    assert_mask_padding(&variance_dst, 1, 5, 2);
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

fn grey_frame(width: u32, height: u32, stride_padding: usize, pixels: &[u8]) -> FrameLease {
    let mut frame = FrameFixture::new(FixtureSize { width, height })
        .format(FixtureFormat::Grey)
        .stride_padding(stride_padding)
        .build()
        .expect("grey frame");
    {
        let mut planes = frame.planes_mut();
        let mut plane = planes.pop().expect("plane");
        let stride = plane.stride();
        let width = width as usize;
        for (index, value) in pixels.iter().enumerate() {
            let y = index / width;
            let x = index % width;
            plane.data()[y * stride + x] = *value;
        }
    }
    frame
}

fn visible_mask_pixels(mask: &MotionMask, width: usize, height: usize) -> Vec<u8> {
    let frame = mask.as_frame();
    let plane = frame.planes().pop().expect("plane");
    let stride = plane.stride();
    let mut out = Vec::with_capacity(width * height);
    for y in 0..height {
        out.extend_from_slice(&plane.data()[y * stride..y * stride + width]);
    }
    out
}

fn assert_mask_padding(mask: &MotionMask, width: usize, height: usize, padding: usize) {
    let frame = mask.as_frame();
    let plane = frame.planes().pop().expect("plane");
    let stride = plane.stride();
    for y in 0..height {
        assert_eq!(
            &plane.data()[y * stride + width..y * stride + width + padding],
            vec![0xA5; padding].as_slice(),
            "padding row {y}"
        );
    }
}

fn running_average_oracle_step(
    config: RunningAverageBackgroundConfig,
    model: &mut [f32],
    pixels: &[u8],
) -> Vec<u8> {
    let mut out = Vec::with_capacity(pixels.len());
    for (background, &pixel) in model.iter_mut().zip(pixels) {
        let current = f32::from(pixel);
        let changed = (current - *background).abs() > f32::from(config.threshold);
        if match config.update_policy {
            BackgroundUpdatePolicy::AdaptAlways => true,
            BackgroundUpdatePolicy::Freeze => false,
            BackgroundUpdatePolicy::AdaptUnchangedOnly => !changed,
        } {
            *background += config.alpha * (current - *background);
        }
        out.push(if changed { 255 } else { 0 });
    }
    out
}

fn running_variance_oracle_step(
    config: RunningVarianceBackgroundConfig,
    mean: &mut [f32],
    variance: &mut [f32],
    pixels: &[u8],
) -> Vec<u8> {
    let mut out = Vec::with_capacity(pixels.len());
    for ((mean, variance), &pixel) in mean.iter_mut().zip(variance).zip(pixels) {
        let current = f32::from(pixel);
        let diff = current - *mean;
        let sigma_gate = config.sigma_threshold * variance.max(0.0).sqrt();
        let changed = diff.abs() > f32::from(config.threshold).max(sigma_gate);
        if match config.update_policy {
            BackgroundUpdatePolicy::AdaptAlways => true,
            BackgroundUpdatePolicy::Freeze => false,
            BackgroundUpdatePolicy::AdaptUnchangedOnly => !changed,
        } {
            *mean += config.alpha * diff;
            let updated_diff = current - *mean;
            *variance += config.variance_alpha * (updated_diff * updated_diff - *variance);
            *variance = variance.max(0.0);
        }
        out.push(if changed { 255 } else { 0 });
    }
    out
}
