use super::*;
use eidos_core::{EidosError, FrameLease, Rgb8};
use eidos_test_fixtures::{FixtureFormat, FixturePattern, FixtureSize, FrameFixture};

#[test]
fn scene_change_score_reports_identical_frames() {
    let prev = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .pattern(FixturePattern::Solid(42))
    .build()
    .expect("prev");
    let current = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .pattern(FixturePattern::Solid(42))
    .build()
    .expect("current");

    let score = score_scene_change(&prev, &current, SceneChangeConfig::default()).expect("score");

    assert_eq!(score.width, 3);
    assert_eq!(score.height, 2);
    assert_eq!(score.total_pixels, 6);
    assert_eq!(score.changed_pixels, 0);
    assert_eq!(score.changed_fraction, 0.0);
    assert_eq!(score.mean_abs_delta, 0.0);
    assert_eq!(score.normalized_score, 0.0);
    assert_eq!(score.max_delta, 0);
}

#[test]
fn scene_change_score_counts_global_luma_delta() {
    let prev = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .pattern(FixturePattern::Solid(10))
    .build()
    .expect("prev");
    let mut current = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .pattern(FixturePattern::Solid(10))
    .build()
    .expect("current");
    current
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 0 {
                row.data()[0] = 30;
                row.data()[1] = 50;
            }
            if y == 1 {
                row.data()[3] = 110;
            }
        });

    let score = score_scene_change(
        &prev,
        &current,
        SceneChangeConfig {
            threshold: 25,
            ..SceneChangeConfig::default()
        },
    )
    .expect("score");

    assert_eq!(score.total_pixels, 8);
    assert_eq!(score.changed_pixels, 2);
    assert_eq!(score.max_delta, 100);
    assert!((score.changed_fraction - 0.25).abs() < 1e-6);
    assert!((score.mean_abs_delta - 20.0).abs() < 1e-6);
    assert!((score.normalized_score - (20.0 / 255.0)).abs() < 1e-6);

    let report = report_scene_change(
        &prev,
        &current,
        SceneChangeConfig {
            threshold: 25,
            ..SceneChangeConfig::default()
        },
    )
    .expect("report");
    assert_eq!(report.score.high_delta_pixels, 0);
    assert_eq!(report.histogram[0], 5);
    assert_eq!(report.histogram[2], 1);
    assert_eq!(report.histogram[6], 1);

    let sum_only = score_scene_change(
        &prev,
        &current,
        SceneChangeConfig {
            mode: SceneChangeMode::SumOnly,
            ..SceneChangeConfig::default()
        },
    )
    .expect("sum-only score");
    assert_eq!(sum_only.total_pixels, 8);
    assert_eq!(sum_only.changed_pixels, 0);
    assert_eq!(sum_only.max_delta, 0);
    assert!((sum_only.mean_abs_delta - 20.0).abs() < 1e-6);
    assert!((sum_only.normalized_score - (20.0 / 255.0)).abs() < 1e-6);
}

#[test]
fn scene_change_one_column_native_matches_expected_score_and_histogram() {
    let prev_values = [10, 80, 200, 60, 30];
    let current_values = [10, 110, 150, 100, 90];
    let mut prev = FrameFixture::new(FixtureSize {
        width: 1,
        height: 5,
    })
    .stride_padding(3)
    .pattern(FixturePattern::Zero)
    .build()
    .expect("prev");
    prev.visible_rows_mut(0)
        .expect("prev rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[0] = prev_values[y];
        });
    let mut current = FrameFixture::new(FixtureSize {
        width: 1,
        height: 5,
    })
    .stride_padding(4)
    .pattern(FixturePattern::Zero)
    .build()
    .expect("current");
    current
        .visible_rows_mut(0)
        .expect("current rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[0] = current_values[y];
        });

    let report = report_scene_change(
        &prev,
        &current,
        SceneChangeConfig {
            threshold: 30,
            mode: SceneChangeMode::FullReport,
            ..SceneChangeConfig::default()
        },
    )
    .expect("one-column scene report");

    assert_eq!(report.score.width, 1);
    assert_eq!(report.score.height, 5);
    assert_eq!(report.score.total_pixels, 5);
    assert_eq!(report.score.changed_pixels, 3);
    assert_eq!(report.score.max_delta, 60);
    assert_eq!(report.score.high_delta_pixels, 0);
    assert!((report.score.changed_fraction - 0.6).abs() < 1e-6);
    assert!((report.score.mean_abs_delta - 36.0).abs() < 1e-6);
    assert!((report.score.normalized_score - (36.0 / 255.0)).abs() < 1e-6);
    assert_eq!(report.histogram[0], 1);
    assert_eq!(report.histogram[1], 1);
    assert_eq!(report.histogram[2], 1);
    assert_eq!(report.histogram[3], 2);
    assert_eq!(report.histogram.iter().sum::<usize>(), 5);
}

#[test]
fn scene_change_score_reads_first_class_luma_sources() {
    for format in [
        FixtureFormat::Rgb3,
        FixtureFormat::Bgr3,
        FixtureFormat::Rgba,
        FixtureFormat::Bgra,
        FixtureFormat::Yuyv,
        FixtureFormat::Nv12,
    ] {
        let prev = FrameFixture::new(FixtureSize {
            width: 2,
            height: 2,
        })
        .format(format)
        .pattern(FixturePattern::Solid(0))
        .build()
        .expect("prev");
        let current = FrameFixture::new(FixtureSize {
            width: 2,
            height: 2,
        })
        .format(format)
        .pattern(FixturePattern::Solid(255))
        .build()
        .expect("current");

        let score = score_scene_change(
            &prev,
            &current,
            SceneChangeConfig {
                threshold: 100,
                ..SceneChangeConfig::default()
            },
        )
        .expect("score");

        assert_eq!(score.changed_pixels, 4);
        assert_eq!(score.max_delta, 255);
        assert_eq!(score.normalized_score, 1.0);
    }
}

#[test]
fn scene_change_report_matches_packed_luma_oracle_for_layout_pairs() {
    let prev_pixels = [
        Rgb8 {
            r: 10,
            g: 20,
            b: 30,
        },
        Rgb8 {
            r: 90,
            g: 10,
            b: 40,
        },
        Rgb8 {
            r: 30,
            g: 160,
            b: 80,
        },
        Rgb8 {
            r: 220,
            g: 70,
            b: 15,
        },
        Rgb8 {
            r: 80,
            g: 90,
            b: 100,
        },
        Rgb8 {
            r: 5,
            g: 180,
            b: 220,
        },
        Rgb8 {
            r: 140,
            g: 30,
            b: 210,
        },
        Rgb8 {
            r: 240,
            g: 240,
            b: 10,
        },
        Rgb8 {
            r: 12,
            g: 34,
            b: 56,
        },
        Rgb8 {
            r: 200,
            g: 120,
            b: 30,
        },
        Rgb8 {
            r: 60,
            g: 220,
            b: 90,
        },
        Rgb8 {
            r: 180,
            g: 25,
            b: 75,
        },
    ];
    let current_pixels = [
        Rgb8 {
            r: 60,
            g: 20,
            b: 30,
        },
        Rgb8 {
            r: 70,
            g: 10,
            b: 40,
        },
        Rgb8 {
            r: 30,
            g: 120,
            b: 80,
        },
        Rgb8 {
            r: 230,
            g: 180,
            b: 15,
        },
        Rgb8 {
            r: 20,
            g: 90,
            b: 100,
        },
        Rgb8 {
            r: 5,
            g: 220,
            b: 220,
        },
        Rgb8 {
            r: 180,
            g: 30,
            b: 210,
        },
        Rgb8 {
            r: 200,
            g: 240,
            b: 10,
        },
        Rgb8 {
            r: 12,
            g: 80,
            b: 56,
        },
        Rgb8 {
            r: 200,
            g: 60,
            b: 30,
        },
        Rgb8 {
            r: 90,
            g: 220,
            b: 90,
        },
        Rgb8 {
            r: 130,
            g: 25,
            b: 75,
        },
    ];
    let cases = [
        (FixtureFormat::Rgb3, FixtureFormat::Rgb3),
        (FixtureFormat::Bgr3, FixtureFormat::Bgr3),
        (FixtureFormat::Rgba, FixtureFormat::Bgra),
        (FixtureFormat::Bgra, FixtureFormat::Rgba),
    ];

    for (prev_format, current_format) in cases {
        let prev = packed_frame(prev_format, 4, 3, 3, &prev_pixels);
        let current = packed_frame(current_format, 4, 3, 5, &current_pixels);
        let expected = scene_change_oracle(&prev_pixels, &current_pixels, 24, 4, 3);

        let report = report_scene_change(
            &prev,
            &current,
            SceneChangeConfig {
                threshold: 24,
                mode: SceneChangeMode::FullReport,
                ..SceneChangeConfig::default()
            },
        )
        .expect("report");
        assert_scene_score_eq(&report.score, &expected.score, prev_format, current_format);
        assert_eq!(
            report.histogram, expected.histogram,
            "prev {prev_format:?} current {current_format:?}"
        );

        let sum_only = score_scene_change(
            &prev,
            &current,
            SceneChangeConfig {
                mode: SceneChangeMode::SumOnly,
                ..SceneChangeConfig::default()
            },
        )
        .expect("sum only");
        assert_eq!(sum_only.changed_pixels, 0);
        assert_eq!(sum_only.max_delta, 0);
        assert!((sum_only.mean_abs_delta - expected.score.mean_abs_delta).abs() < 1e-6);
    }
}

#[test]
fn scene_change_score_rejects_mismatched_and_unsupported_sources() {
    let prev = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .build()
    .expect("prev");
    let current = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .build()
    .expect("current");
    let err = score_scene_change(&prev, &current, SceneChangeConfig::default())
        .expect_err("mismatched size should fail");
    assert!(matches!(err, EidosError::IncompatibleFrames { .. }));

    let compressed = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Mjpg)
    .build()
    .expect("compressed");
    let current = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .build()
    .expect("current");
    let err = score_scene_change(&compressed, &current, SceneChangeConfig::default())
        .expect_err("compressed source should fail");
    assert!(matches!(err, EidosError::FrameNotReadable { .. }));
}

fn packed_frame(
    format: FixtureFormat,
    width: u32,
    height: u32,
    stride_padding: usize,
    pixels: &[Rgb8],
) -> FrameLease {
    let mut frame = FrameFixture::new(FixtureSize { width, height })
        .format(format)
        .stride_padding(stride_padding)
        .pattern(FixturePattern::Zero)
        .build()
        .expect("packed frame");
    write_packed_pixels(&mut frame, format, width as usize, pixels);
    frame
}

fn write_packed_pixels(
    frame: &mut FrameLease,
    format: FixtureFormat,
    width: usize,
    pixels: &[Rgb8],
) {
    let bpp = packed_bpp(format);
    let mut planes = frame.planes_mut();
    let mut plane = planes.pop().expect("plane");
    let stride = plane.stride();
    for (index, rgb) in pixels.iter().enumerate() {
        let y = index / width;
        let x = index % width;
        let offset = y * stride + x * bpp;
        match format {
            FixtureFormat::Rgb3 => {
                plane.data()[offset..offset + 3].copy_from_slice(&[rgb.r, rgb.g, rgb.b]);
            }
            FixtureFormat::Bgr3 => {
                plane.data()[offset..offset + 3].copy_from_slice(&[rgb.b, rgb.g, rgb.r]);
            }
            FixtureFormat::Rgba => {
                plane.data()[offset..offset + 4].copy_from_slice(&[rgb.r, rgb.g, rgb.b, 0xE1]);
            }
            FixtureFormat::Bgra => {
                plane.data()[offset..offset + 4].copy_from_slice(&[rgb.b, rgb.g, rgb.r, 0xE1]);
            }
            _ => panic!("unsupported packed test format"),
        }
    }
}

fn packed_bpp(format: FixtureFormat) -> usize {
    match format {
        FixtureFormat::Rgb3 | FixtureFormat::Bgr3 => 3,
        FixtureFormat::Rgba | FixtureFormat::Bgra => 4,
        _ => panic!("unsupported packed test format"),
    }
}

fn scene_change_oracle(
    prev: &[Rgb8],
    current: &[Rgb8],
    threshold: u8,
    width: usize,
    height: usize,
) -> SceneChangeReport {
    let mut changed_pixels = 0usize;
    let mut high_delta_pixels = 0usize;
    let mut histogram = [0usize; 16];
    let mut delta_sum = 0u64;
    let mut max_delta = 0u8;
    for (prev, current) in prev.iter().zip(current) {
        let delta = rec601_luma(*current).abs_diff(rec601_luma(*prev));
        if delta > threshold {
            changed_pixels += 1;
        }
        if delta >= 128 {
            high_delta_pixels += 1;
        }
        histogram[(delta / 16) as usize] += 1;
        delta_sum += u64::from(delta);
        max_delta = max_delta.max(delta);
    }
    let total_pixels = width * height;
    let mean_abs_delta = delta_sum as f32 / total_pixels as f32;
    SceneChangeReport {
        score: SceneChangeScore {
            width,
            height,
            total_pixels,
            changed_pixels,
            changed_fraction: changed_pixels as f32 / total_pixels as f32,
            mean_abs_delta,
            normalized_score: mean_abs_delta / 255.0,
            max_delta,
            high_delta_pixels,
        },
        histogram,
    }
}

fn rec601_luma(rgb: Rgb8) -> u8 {
    ((77u16 * u16::from(rgb.r) + 150u16 * u16::from(rgb.g) + 29u16 * u16::from(rgb.b)) >> 8) as u8
}

fn assert_scene_score_eq(
    actual: &SceneChangeScore,
    expected: &SceneChangeScore,
    prev_format: FixtureFormat,
    current_format: FixtureFormat,
) {
    assert_eq!(
        actual.width, expected.width,
        "prev {prev_format:?} current {current_format:?}"
    );
    assert_eq!(
        actual.height, expected.height,
        "prev {prev_format:?} current {current_format:?}"
    );
    assert_eq!(
        actual.total_pixels, expected.total_pixels,
        "prev {prev_format:?} current {current_format:?}"
    );
    assert_eq!(
        actual.changed_pixels, expected.changed_pixels,
        "prev {prev_format:?} current {current_format:?}"
    );
    assert_eq!(
        actual.max_delta, expected.max_delta,
        "prev {prev_format:?} current {current_format:?}"
    );
    assert_eq!(
        actual.high_delta_pixels, expected.high_delta_pixels,
        "prev {prev_format:?} current {current_format:?}"
    );
    assert!(
        (actual.changed_fraction - expected.changed_fraction).abs() < 1e-6,
        "prev {prev_format:?} current {current_format:?}"
    );
    assert!(
        (actual.mean_abs_delta - expected.mean_abs_delta).abs() < 1e-6,
        "prev {prev_format:?} current {current_format:?}"
    );
    assert!(
        (actual.normalized_score - expected.normalized_score).abs() < 1e-6,
        "prev {prev_format:?} current {current_format:?}"
    );
}

#[test]
fn scene_change_scorer_reports_the_kernel_each_mode_runs() {
    use eidos_core::{CvBackendKind, CvInstrumentedOp, CvMetricsLevel, CvOperationId, CvPathKind};

    let frame = |format: FixtureFormat, level: u8| {
        FrameFixture::new(FixtureSize {
            width: 24,
            height: 3,
        })
        .format(format)
        .pattern(FixturePattern::Solid(level))
        .build()
        .expect("frame")
    };
    let prev = frame(FixtureFormat::R8, 10);
    let current = frame(FixtureFormat::R8, 30);
    let packed = frame(FixtureFormat::Rgb3, 30);
    let sum_only = SceneChangeConfig {
        mode: SceneChangeMode::SumOnly,
        ..SceneChangeConfig::default()
    };

    let mut scorer = SceneChangeScorer::new(sum_only).with_metrics_level(CvMetricsLevel::Summary);
    let score = scorer.score(&prev, &current).expect("sum-only score");
    assert_eq!(
        score,
        score_scene_change(&prev, &current, sum_only).expect("free score")
    );
    let metrics = scorer.metrics();
    assert_eq!(metrics.operation_id, CvOperationId::MotionSceneChange);
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    // Native sums run on the lanes except where x86 and NEON keep their
    // sum-of-absolute-differences rows.
    let vector = super::vector_backend();
    let native_on_lanes = matches!(
        vector,
        CvBackendKind::PortableSimd | CvBackendKind::ScalarSpecialized
    );
    assert_eq!(
        metrics.selected_backend,
        if native_on_lanes {
            vector
        } else {
            eidos_frame::sum_abs_diff_luma_rows_backend(
                eidos_frame::LumaSourceKind::Native,
                eidos_frame::LumaSourceKind::Native,
            )
        }
    );
    assert_ne!(metrics.selected_backend, CvBackendKind::Scalar);

    // A mixed native/packed pair runs on the lanes where they split packed
    // channels well, else reads pixel by pixel.
    let mixed = scorer.score(&prev, &packed).expect("mixed score");
    assert_eq!(scorer.metrics().selected_path, CvPathKind::DerivedLuma);
    let packed_on_lanes =
        eidos_frame::vector::fast_channel_split() || vector == CvBackendKind::PortableSimd;
    assert_eq!(
        scorer.metrics().selected_backend,
        if packed_on_lanes {
            vector
        } else {
            CvBackendKind::Scalar
        }
    );
    assert_eq!(mixed.mean_abs_delta, 20.0);

    let mut reporter = SceneChangeScorer::new(SceneChangeConfig::default())
        .with_metrics_level(CvMetricsLevel::Summary);
    let report = reporter.report(&prev, &current).expect("report");
    assert_eq!(
        report,
        report_scene_change(&prev, &current, SceneChangeConfig::default()).expect("free report")
    );
    assert_eq!(
        reporter.metrics().selected_backend,
        CvBackendKind::ScalarSpecialized
    );
}
