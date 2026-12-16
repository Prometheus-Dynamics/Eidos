use super::*;
#[cfg(feature = "rayon")]
use eidos_core::CvBackendKind;
use eidos_core::{
    CvInstrumentedOp, CvMetricsLevel, CvParallelismKind, CvPathKind, CvPathPolicy, EidosError,
    FourCc, FrameLease, FrameLeaseCompat as _,
};
use eidos_test_fixtures::{FixtureFormat, FixturePattern, FixtureSize, FrameFixture};
mod variance;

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
            frame: (&frame).into(),
            dst: &mut dst,
        })
        .expect("average");
    assert_eq!(average.metrics().selected_path, CvPathKind::Native);
    assert_eq!(average.metrics().counters.model_bytes_read, 24);
    assert_eq!(average.metrics().counters.model_footprint_bytes, 24);
    assert_eq!(
        average.metrics().selected_parallelism,
        CvParallelismKind::Serial
    );
    assert_eq!(average.metrics().worker_threads, 1);

    let mut variance = RunningVarianceBackground::new(RunningVarianceBackgroundConfig::default())
        .with_metrics_level(CvMetricsLevel::Summary);
    variance
        .apply(RunningVarianceBackgroundArgs {
            frame: (&frame).into(),
            dst: &mut dst,
        })
        .expect("variance");
    assert_eq!(variance.metrics().selected_path, CvPathKind::Native);
    assert_eq!(variance.metrics().counters.model_bytes_read, 48);
    assert_eq!(variance.metrics().counters.model_footprint_bytes, 48);
    assert_eq!(RunningAverageBackground::supported_paths().len(), 20);
    assert_eq!(RunningVarianceBackground::supported_paths().len(), 20);
    assert!(
        RunningAverageBackground::supported_paths()
            .iter()
            .any(|path| {
                path.input_format == FourCc::NV12
                    && path.output_format == FourCc::R8
                    && path.path_kind == CvPathKind::Native
            })
    );
}

#[test]
fn background_native_policy_rejects_derived_packed_luma() {
    let frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .format(FixtureFormat::Bgr3)
    .build()
    .expect("frame");
    let mut dst = motion_mask(4, 2, 0);
    let error = RunningAverageBackground::new(RunningAverageBackgroundConfig::default())
        .with_path_policy(CvPathPolicy::RequireNative)
        .apply(RunningAverageBackgroundArgs {
            frame: (&frame).into(),
            dst: &mut dst,
        })
        .expect_err("packed luma must be rejected by native-only policy");
    assert!(matches!(error, EidosError::OperationFailed { .. }));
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
            frame: (&first).into(),
            dst: &mut dst,
        })
        .expect("initialize");
    model
        .apply(RunningAverageBackgroundArgs {
            frame: (&second).into(),
            dst: &mut dst,
        })
        .expect("second");
    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..2], &[255, 255]);
    drop(plane);
    assert_eq!(model.frame_count(), 2);

    model
        .apply(RunningAverageBackgroundArgs {
            frame: (&second).into(),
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
                frame: (&first).into(),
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
                frame: (&second).into(),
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
                frame: (&third).into(),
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
            frame: (&first).into(),
            dst: &mut dst,
        })
        .expect("initialize");
    model
        .apply(RunningAverageBackgroundArgs {
            frame: (&second).into(),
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
                frame: (&first).into(),
                dst: &mut dst,
            })
            .expect("initialize");
        model
            .apply(RunningAverageBackgroundArgs {
                frame: (&second).into(),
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
            frame: (&first).into(),
            dst: &mut dst,
        })
        .expect("initialize");
    assert_eq!(model.dimensions(), Some((2, 1)));

    model.reset();
    let mut dst = motion_mask(3, 1, 0);
    model
        .apply(RunningAverageBackgroundArgs {
            frame: (&second).into(),
            dst: &mut dst,
        })
        .expect("reinitialize");

    assert_eq!(model.dimensions(), Some((3, 1)));
    assert_eq!(model.frame_count(), 1);
}

#[test]
fn running_average_background_rejects_invalid_alpha_and_restart_on_shape_changes() {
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
            frame: (&first).into(),
            dst: &mut dst,
        })
        .expect_err("invalid alpha should fail");
    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));

    let mut model = RunningAverageBackground::new(RunningAverageBackgroundConfig::default());
    model
        .apply(RunningAverageBackgroundArgs {
            frame: (&first).into(),
            dst: &mut dst,
        })
        .expect("initialize");
    // A frame of another size starts the model over (never an error that
    // repeats on every later frame).
    let mut dst = motion_mask(3, 1, 0);
    for _ in 0..2 {
        model
            .apply(RunningAverageBackgroundArgs {
                frame: (&second).into(),
                dst: &mut dst,
            })
            .expect("a new size starts the model over");
    }
    assert_eq!(model.dimensions(), Some((3, 1)));
    assert_eq!(model.frame_count(), 2);
}

#[cfg(feature = "rayon")]
#[test]
fn running_background_models_match_one_and_two_thread_pools_across_luma_sources() {
    const WIDTH: usize = 258;
    // Tall enough for the light model gate on two workers.
    const HEIGHT: usize = 2080;
    const DST_PADDING: usize = 13;
    let serial_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .expect("serial pool");
    let parallel_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("parallel pool");
    let formats = [
        FixtureFormat::R8,
        FixtureFormat::Grey,
        FixtureFormat::Nv12,
        FixtureFormat::Yuyv,
        FixtureFormat::Bgr3,
        FixtureFormat::Rgba,
    ];

    for format in formats {
        let exercises_conditional_update = format == FixtureFormat::Grey;
        let update_policy = if exercises_conditional_update {
            BackgroundUpdatePolicy::AdaptUnchangedOnly
        } else {
            BackgroundUpdatePolicy::AdaptAlways
        };
        let shadow_policy = if exercises_conditional_update {
            BackgroundShadowPolicy::ConservativeDarker
        } else {
            BackgroundShadowPolicy::Disabled
        };
        let frames = [0xBA_C0_01, 0xBA_C0_02, 0xBA_C0_03].map(|seed| {
            FrameFixture::new(FixtureSize {
                width: WIDTH as u32,
                height: HEIGHT as u32,
            })
            .format(format)
            .stride_padding(7)
            .pattern(FixturePattern::DeterministicNoise {
                seed,
                low: 0,
                high: 255,
            })
            .build()
            .expect("background source")
        });

        let average_config = RunningAverageBackgroundConfig {
            alpha: 0.125,
            threshold: 21,
            update_policy,
            shadow_policy,
            ..RunningAverageBackgroundConfig::default()
        };
        let mut serial_average = RunningAverageBackground::new(average_config)
            .with_metrics_level(CvMetricsLevel::Summary);
        let mut parallel_average = RunningAverageBackground::new(average_config)
            .with_metrics_level(CvMetricsLevel::Summary);
        let mut serial_average_dst = motion_mask(WIDTH as u32, HEIGHT as u32, DST_PADDING);
        let mut parallel_average_dst = motion_mask(WIDTH as u32, HEIGHT as u32, DST_PADDING);
        for (step, frame) in frames.iter().enumerate() {
            serial_pool
                .install(|| {
                    serial_average.apply(RunningAverageBackgroundArgs {
                        frame: frame.into(),
                        dst: &mut serial_average_dst,
                    })
                })
                .expect("serial running average");
            parallel_pool
                .install(|| {
                    parallel_average.apply(RunningAverageBackgroundArgs {
                        frame: frame.into(),
                        dst: &mut parallel_average_dst,
                    })
                })
                .expect("parallel running average");
            assert_eq!(
                visible_mask_pixels(&serial_average_dst, WIDTH, HEIGHT),
                visible_mask_pixels(&parallel_average_dst, WIDTH, HEIGHT),
                "running-average mask mismatch for {format:?}"
            );
            assert_eq!(
                serial_average.model, parallel_average.model,
                "running-average model mismatch for {format:?}"
            );
            assert_eq!(
                serial_average.metrics().selected_parallelism,
                CvParallelismKind::Serial
            );
            assert_eq!(serial_average.metrics().worker_threads, 1);
            assert_eq!(
                parallel_average.metrics().selected_parallelism,
                CvParallelismKind::Rayon
            );
            assert_eq!(parallel_average.metrics().worker_threads, 2);
            assert_eq!(
                parallel_average.metrics().selected_backend,
                expected_background_backend(format, step == 0 || !exercises_conditional_update)
            );
            assert_mask_padding(&serial_average_dst, WIDTH, HEIGHT, DST_PADDING);
            assert_mask_padding(&parallel_average_dst, WIDTH, HEIGHT, DST_PADDING);
        }
        assert_eq!(serial_average.frame_count(), frames.len() as u64);
        assert_eq!(parallel_average.frame_count(), frames.len() as u64);

        let variance_config = RunningVarianceBackgroundConfig {
            alpha: 0.125,
            variance_alpha: 0.25,
            threshold: 11,
            sigma_threshold: 1.5,
            initial_variance: 25.0,
            update_policy,
            shadow_policy,
            ..RunningVarianceBackgroundConfig::default()
        };
        let mut serial_variance = RunningVarianceBackground::new(variance_config)
            .with_metrics_level(CvMetricsLevel::Summary);
        let mut parallel_variance = RunningVarianceBackground::new(variance_config)
            .with_metrics_level(CvMetricsLevel::Summary);
        let mut serial_variance_dst = motion_mask(WIDTH as u32, HEIGHT as u32, DST_PADDING);
        let mut parallel_variance_dst = motion_mask(WIDTH as u32, HEIGHT as u32, DST_PADDING);
        for (step, frame) in frames.iter().enumerate() {
            serial_pool
                .install(|| {
                    serial_variance.apply(RunningVarianceBackgroundArgs {
                        frame: frame.into(),
                        dst: &mut serial_variance_dst,
                    })
                })
                .expect("serial running variance");
            parallel_pool
                .install(|| {
                    parallel_variance.apply(RunningVarianceBackgroundArgs {
                        frame: frame.into(),
                        dst: &mut parallel_variance_dst,
                    })
                })
                .expect("parallel running variance");
            assert_eq!(
                visible_mask_pixels(&serial_variance_dst, WIDTH, HEIGHT),
                visible_mask_pixels(&parallel_variance_dst, WIDTH, HEIGHT),
                "running-variance mask mismatch for {format:?}, step {step}"
            );
            assert_eq!(
                serial_variance.mean, parallel_variance.mean,
                "running-variance mean mismatch for {format:?}, step {step}"
            );
            assert_eq!(
                serial_variance.variance, parallel_variance.variance,
                "running-variance variance mismatch for {format:?}, step {step}"
            );
            assert_eq!(
                serial_variance.metrics().selected_parallelism,
                CvParallelismKind::Serial
            );
            assert_eq!(serial_variance.metrics().worker_threads, 1);
            assert_eq!(
                parallel_variance.metrics().selected_parallelism,
                CvParallelismKind::Rayon
            );
            assert_eq!(parallel_variance.metrics().worker_threads, 2);
            assert_eq!(
                parallel_variance.metrics().selected_backend,
                expected_background_backend(format, step == 0 || !exercises_conditional_update)
            );
            assert_mask_padding(&serial_variance_dst, WIDTH, HEIGHT, DST_PADDING);
            assert_mask_padding(&parallel_variance_dst, WIDTH, HEIGHT, DST_PADDING);
        }
        assert_eq!(serial_variance.frame_count(), frames.len() as u64);
        assert_eq!(parallel_variance.frame_count(), frames.len() as u64);
    }
}

/// The backend a model row of `format` reports when it takes the model route
/// (`model_route`: the seeding first frame and always-adapt updates): the
/// one `dispatch` selects, except for native and YUYV luma on `wide` off
/// x86-64, which keep the scalar loops (as do the portable arrays, which
/// report `ScalarSpecialized` either way). Conditional policies stay scalar.
#[cfg(feature = "rayon")]
fn expected_background_backend(format: FixtureFormat, model_route: bool) -> CvBackendKind {
    let backend = eidos_frame::window_stats::dispatched_backend();
    let native = matches!(
        format,
        FixtureFormat::R8 | FixtureFormat::Grey | FixtureFormat::Nv12 | FixtureFormat::Yuyv
    );
    let wide_native = native && backend == CvBackendKind::PortableSimd;
    if !model_route || (wide_native && !cfg!(target_arch = "x86_64")) {
        CvBackendKind::ScalarSpecialized
    } else {
        backend
    }
}

fn grey_frame(width: u32, height: u32, stride_padding: usize, pixels: &[u8]) -> FrameLease {
    let mut frame = FrameFixture::new(FixtureSize { width, height })
        .format(FixtureFormat::Grey)
        .stride_padding(stride_padding)
        .build()
        .expect("grey frame");
    {
        let mut write = frame.write().expect("write");
        let plane = write.plane(0).expect("plane");
        let stride = plane.stride;
        let width = width as usize;
        for (index, value) in pixels.iter().enumerate() {
            let y = index / width;
            let x = index % width;
            plane.data[y * stride + x] = *value;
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
