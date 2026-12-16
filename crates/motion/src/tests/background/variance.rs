use super::*;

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
            frame: (&frame).into(),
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
            frame: (&first).into(),
            dst: &mut dst,
        })
        .expect("initialize");
    model
        .apply(RunningVarianceBackgroundArgs {
            frame: (&small_change).into(),
            dst: &mut dst,
        })
        .expect("small change");
    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..2], &[0, 0]);
    drop(plane);

    model
        .apply(RunningVarianceBackgroundArgs {
            frame: (&large_change).into(),
            dst: &mut dst,
        })
        .expect("large change");
    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..2], &[255, 255]);
    drop(plane);

    model
        .apply(RunningVarianceBackgroundArgs {
            frame: (&large_change).into(),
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
                frame: (&first).into(),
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
                frame: (&second).into(),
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
                frame: (&third).into(),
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
fn running_variance_background_matches_oracle_across_simd_tail_widths() {
    for frame_width in [5u32, 7, 9, 17] {
        let width = frame_width as usize;
        let first_values: Vec<u8> = (0..width)
            .map(|x| 20u8.saturating_add((x * 9) as u8))
            .collect();
        let second_values: Vec<u8> = first_values
            .iter()
            .enumerate()
            .map(|(x, &value)| value.saturating_add(10 + (x % 4) as u8 * 8))
            .collect();
        let first = grey_frame(frame_width, 1, 3, &first_values);
        let second = grey_frame(frame_width, 1, 3, &second_values);
        let config = RunningVarianceBackgroundConfig {
            alpha: 0.4,
            variance_alpha: 0.3,
            threshold: 12,
            sigma_threshold: 1.5,
            initial_variance: 25.0,
            update_policy: BackgroundUpdatePolicy::AdaptAlways,
            ..RunningVarianceBackgroundConfig::default()
        };
        let mut model = RunningVarianceBackground::new(config);
        let mut dst = motion_mask(frame_width, 1, 2);
        let mut expected_mean: Vec<f32> =
            first_values.iter().map(|&value| f32::from(value)).collect();
        let mut expected_variance = vec![config.initial_variance; width];

        model
            .apply(RunningVarianceBackgroundArgs {
                frame: (&first).into(),
                dst: &mut dst,
            })
            .expect("initialize");
        let expected = running_variance_oracle_step(
            config,
            &mut expected_mean,
            &mut expected_variance,
            &second_values,
        );
        model
            .apply(RunningVarianceBackgroundArgs {
                frame: (&second).into(),
                dst: &mut dst,
            })
            .expect("update");

        assert_eq!(
            visible_mask_pixels(&dst, width, 1),
            expected,
            "width {width}"
        );
        assert_mask_padding(&dst, width, 1, 2);
        for x in 0..width {
            let actual = model
                .confidence_at(x, 0, second_values[x])
                .expect("confidence");
            let normalized = (f32::from(second_values[x]) - expected_mean[x]).abs()
                / expected_variance[x].max(1.0).sqrt().max(1.0);
            let expected_confidence =
                (1.0 - normalized / config.sigma_threshold.max(1.0)).clamp(0.0, 1.0);
            assert!(
                (actual.value - expected_confidence).abs() < 1e-6,
                "confidence at width {width}, x {x}"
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
            frame: (&first).into(),
            dst: &mut average_dst,
        })
        .expect("average initialize");
    assert_eq!(visible_mask_pixels(&average_dst, 1, 5), vec![0; 5]);
    assert_mask_padding(&average_dst, 1, 5, 2);

    let expected_average_second =
        running_average_oracle_step(average_config, &mut expected_average_model, &second_values);
    average
        .apply(RunningAverageBackgroundArgs {
            frame: (&second).into(),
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
            frame: (&third).into(),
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
            frame: (&first).into(),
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
            frame: (&second).into(),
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
            frame: (&third).into(),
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
                frame: (&first).into(),
                dst: &mut dst,
            })
            .expect("initialize");
        model
            .apply(RunningVarianceBackgroundArgs {
                frame: (&second).into(),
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
            frame: (&first).into(),
            dst: &mut dst,
        })
        .expect("initialize");
    assert_eq!(model.dimensions(), Some((2, 1)));

    model.reset();
    let mut dst = motion_mask(3, 1, 0);
    model
        .apply(RunningVarianceBackgroundArgs {
            frame: (&second).into(),
            dst: &mut dst,
        })
        .expect("reinitialize");

    assert_eq!(model.dimensions(), Some((3, 1)));
    assert_eq!(model.frame_count(), 1);
}

#[test]
fn running_variance_background_rejects_invalid_config_and_restart_on_shape_changes() {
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
                frame: (&first).into(),
                dst: &mut dst,
            })
            .expect_err("invalid config should fail");
        assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
    }

    let mut model = RunningVarianceBackground::new(RunningVarianceBackgroundConfig::default());
    model
        .apply(RunningVarianceBackgroundArgs {
            frame: (&first).into(),
            dst: &mut dst,
        })
        .expect("initialize");
    // A frame of another size starts the model over (never an error that
    // repeats on every later frame).
    let mut dst = motion_mask(3, 1, 0);
    for _ in 0..2 {
        model
            .apply(RunningVarianceBackgroundArgs {
                frame: (&second).into(),
                dst: &mut dst,
            })
            .expect("a new size starts the model over");
    }
    assert_eq!(model.dimensions(), Some((3, 1)));
    assert_eq!(model.frame_count(), 2);
}

/// The first frame seeds the models on the same route as the updates, so
/// even a single call reports the backend that wrote its pixels.
#[test]
fn background_models_report_the_seeding_backend_on_the_first_frame() {
    let lanes = super::super::vector_backend();
    for format in [FixtureFormat::R8, FixtureFormat::Yuyv, FixtureFormat::Rgb3] {
        let native = !matches!(format, FixtureFormat::Rgb3);
        let expected = match lanes {
            eidos_core::CvBackendKind::PortableSimd if native && !cfg!(target_arch = "x86_64") => {
                eidos_core::CvBackendKind::ScalarSpecialized
            }
            lanes => lanes,
        };
        let frame = FrameFixture::new(FixtureSize {
            width: 70,
            height: 3,
        })
        .format(format)
        .pattern(FixturePattern::HorizontalGradient)
        .build()
        .expect("frame");
        let mut dst = motion_mask(70, 3, 0);
        let mut average = RunningAverageBackground::new(RunningAverageBackgroundConfig::default())
            .with_metrics_level(CvMetricsLevel::Summary);
        average
            .apply(RunningAverageBackgroundArgs {
                frame: (&frame).into(),
                dst: &mut dst,
            })
            .expect("seed average");
        assert_eq!(average.metrics().selected_backend, expected, "{format:?}");
        let mut variance =
            RunningVarianceBackground::new(RunningVarianceBackgroundConfig::default())
                .with_metrics_level(CvMetricsLevel::Summary);
        variance
            .apply(RunningVarianceBackgroundArgs {
                frame: (&frame).into(),
                dst: &mut dst,
            })
            .expect("seed variance");
        assert_eq!(variance.metrics().selected_backend, expected, "{format:?}");
        let plane = dst.as_frame().planes().pop().expect("dst plane");
        assert!(plane.data().iter().all(|&value| value == 0));
    }
}
