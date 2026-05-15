use super::*;
use eidos_core::{
    CvEventKind, CvInstrumentedOp, CvMetricsLevel, CvPathKind, CvPathPolicy, EidosError, FourCc,
    FrameLease, MotionMask, Rgb8, cv_path_declaration,
};
use eidos_geometry::{PointF, RectI};
use eidos_test_fixtures::{FixtureFormat, FixturePattern, FixtureSize, FrameFixture};

#[test]
fn frame_difference_identical_frames_produce_empty_mask() {
    let prev = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .pattern(FixturePattern::Solid(42))
    .build()
    .expect("prev");
    let current = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .pattern(FixturePattern::Solid(42))
    .build()
    .expect("current");
    let mut dst = motion_mask(4, 2, 2);

    FrameDifference::new(FrameDifferenceConfig {
        threshold: 0,
        ..FrameDifferenceConfig::default()
    })
    .apply(FrameDifferenceArgs {
        prev: &prev,
        current: &current,
        dst: &mut dst,
    })
    .expect("difference");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..4], &[0, 0, 0, 0]);
    assert_eq!(&plane.data()[4..6], &[0xA5, 0xA5]);
    assert_eq!(&plane.data()[6..10], &[0, 0, 0, 0]);
    assert_eq!(&plane.data()[10..12], &[0xA5, 0xA5]);
}

#[test]
fn frame_difference_marks_changed_region() {
    let prev = FrameFixture::new(FixtureSize {
        width: 5,
        height: 3,
    })
    .build()
    .expect("prev");
    let mut current = FrameFixture::new(FixtureSize {
        width: 5,
        height: 3,
    })
    .build()
    .expect("current");
    current
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 1 {
                row.data()[2..=3].fill(80);
            }
        });
    let mut dst = motion_mask(5, 3, 1);

    FrameDifference::new(FrameDifferenceConfig {
        threshold: 10,
        ..FrameDifferenceConfig::default()
    })
    .apply(FrameDifferenceArgs {
        prev: &prev,
        current: &current,
        dst: &mut dst,
    })
    .expect("difference");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..5], &[0, 0, 0, 0, 0]);
    assert_eq!(&plane.data()[6..11], &[0, 0, 255, 255, 0]);
    assert_eq!(&plane.data()[12..17], &[0, 0, 0, 0, 0]);
    assert_eq!(&plane.data()[5..6], &[0xA5]);
}

#[test]
fn difference_rows_preserve_padding_on_one_column_frames() {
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

    let mut mask = motion_mask(1, 5, 2);
    FrameDifference::new(FrameDifferenceConfig {
        threshold: 30,
        ..FrameDifferenceConfig::default()
    })
    .apply(FrameDifferenceArgs {
        prev: &prev,
        current: &current,
        dst: &mut mask,
    })
    .expect("frame difference one-column");
    let expected_mask = [0, 0, 255, 255, 255];
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    let stride = plane.stride();
    for (y, &expected) in expected_mask.iter().enumerate() {
        assert_eq!(plane.data()[y * stride], expected, "mask row {y}");
        assert_eq!(
            &plane.data()[y * stride + 1..y * stride + stride],
            &[0xA5; 2],
            "mask row {y} padding"
        );
    }

    let mut diff = heatmap(1, 5, 2);
    AbsoluteDifference::new(eidos_frame::LumaPolicy::PreferNative)
        .apply(AbsoluteDifferenceArgs {
            prev: &prev,
            current: &current,
            dst: &mut diff,
        })
        .expect("absolute difference one-column");
    let expected_diff = [0, 30, 50, 40, 60];
    let plane = diff.as_frame().planes().pop().expect("diff plane");
    let stride = plane.stride();
    for (y, &expected) in expected_diff.iter().enumerate() {
        assert_eq!(plane.data()[y * stride], expected, "diff row {y}");
        assert_eq!(
            &plane.data()[y * stride + 1..y * stride + stride],
            &[0xA5; 2],
            "diff row {y} padding"
        );
    }
}

#[test]
fn frame_difference_metrics_report_native_path_and_roi() {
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
        .for_each_row_mut(|_, mut row| {
            row.data()[2] = 80;
        });
    let mut dst = motion_mask(4, 2, 0);
    let mut op = FrameDifference::new(FrameDifferenceConfig {
        threshold: 20,
        ..FrameDifferenceConfig::default()
    })
    .with_metrics_level(CvMetricsLevel::Summary);

    op.apply_roi(FrameDifferenceRoiArgs {
        prev: &prev,
        current: &current,
        dst: &mut dst,
        roi: eidos_frame::FrameRoi {
            x: 2,
            y: 0,
            width: 2,
            height: 2,
        },
    })
    .expect("roi difference");

    let metrics = op.metrics();
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.roi_dimensions.expect("roi").width, 2);
    assert_eq!(metrics.counters.input_pixels_read, 8);
    assert_eq!(metrics.counters.output_pixels_written, 4);
    assert_eq!(metrics.counters.previous_input_bytes_read, 4);
    assert_eq!(metrics.counters.input_bytes_read, 4);
    assert_eq!(metrics.counters.output_bytes_written, 4);
    assert_eq!(metrics.events[0].kind, CvEventKind::SelectedNativePath);
}

#[test]
fn absolute_roi_threshold_and_heatmap_trail_primitives_work() {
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
                row.data()[1] = 60;
                row.data()[2] = 80;
            }
            if y == 1 {
                row.data()[2] = 40;
            }
        });

    let mut diff = heatmap(4, 2, 1);
    AbsoluteDifference::new(eidos_frame::LumaPolicy::PreferNative)
        .apply(AbsoluteDifferenceArgs {
            prev: &prev,
            current: &current,
            dst: &mut diff,
        })
        .expect("absolute difference");
    let plane = diff.as_frame().planes().pop().expect("diff plane");
    assert_eq!(&plane.data()[0..4], &[0, 50, 70, 0]);

    let mut roi_diff = heatmap(4, 2, 1);
    AbsoluteDifference::new(eidos_frame::LumaPolicy::PreferNative)
        .apply_roi(AbsoluteDifferenceRoiArgs {
            prev: &prev,
            current: &current,
            dst: &mut roi_diff,
            roi: eidos_frame::FrameRoi {
                x: 2,
                y: 0,
                width: 2,
                height: 2,
            },
        })
        .expect("roi absolute difference");
    let plane = roi_diff.as_frame().planes().pop().expect("roi diff plane");
    assert_eq!(&plane.data()[0..4], &[0, 0, 70, 0]);
    assert_eq!(plane.data()[4], 0xA5);
    assert_eq!(&plane.data()[5..9], &[0, 0, 30, 0]);

    let mut roi_mask = motion_mask(4, 2, 0);
    FrameDifference::new(FrameDifferenceConfig {
        threshold: 20,
        ..FrameDifferenceConfig::default()
    })
    .apply_roi(FrameDifferenceRoiArgs {
        prev: &prev,
        current: &current,
        dst: &mut roi_mask,
        roi: eidos_frame::FrameRoi {
            x: 2,
            y: 0,
            width: 2,
            height: 2,
        },
    })
    .expect("roi difference");
    let plane = roi_mask.as_frame().planes().pop().expect("roi plane");
    assert_eq!(&plane.data()[0..8], &[0, 0, 255, 0, 0, 0, 255, 0]);

    let mut hysteresis = motion_mask(4, 2, 0);
    let mut threshold = ThresholdDifference::new(ThresholdDifferenceConfig {
        low: 25,
        high: 60,
        ..ThresholdDifferenceConfig::default()
    });
    threshold
        .apply(FrameDifferenceArgs {
            prev: &prev,
            current: &current,
            dst: &mut hysteresis,
        })
        .expect("hysteresis");
    let scratch_capacity = threshold.scratch_capacity_bytes();
    threshold
        .apply(FrameDifferenceArgs {
            prev: &prev,
            current: &current,
            dst: &mut hysteresis,
        })
        .expect("hysteresis reuse");
    assert_eq!(threshold.scratch_capacity_bytes(), scratch_capacity);
    let plane = hysteresis
        .as_frame()
        .planes()
        .pop()
        .expect("hysteresis plane");
    assert_eq!(&plane.data()[0..8], &[0, 255, 255, 0, 0, 0, 255, 0]);

    let mut trail = heatmap(4, 2, 0);
    MotionTrail::new(MotionTrailConfig {
        active_increment: 10,
        inactive_decay: 1,
    })
    .apply(MotionTrailArgs {
        mask: &hysteresis,
        heatmap: &mut trail,
    })
    .expect("trail");
    HeatMapFade::new(HeatMapFadeConfig { decay: 4 })
        .apply(HeatMapFadeArgs {
            heatmap: &mut trail,
        })
        .expect("fade");
    let plane = trail.as_frame().planes().pop().expect("trail plane");
    assert_eq!(&plane.data()[0..8], &[0, 6, 6, 0, 0, 0, 6, 0]);
}

#[test]
fn absolute_difference_matches_oracle_across_bench_fixture_patterns() {
    let width = 17;
    let height = 9;
    let size = FixtureSize { width, height };
    let patterns = [
        (
            "gradient",
            FixturePattern::SubpixelGradient {
                origin: 17,
                x_step: 3,
                y_step: 5,
            },
            FixturePattern::SubpixelGradient {
                origin: 23,
                x_step: 5,
                y_step: 7,
            },
        ),
        (
            "random",
            FixturePattern::DeterministicNoise {
                seed: 0xE1D0_2026,
                low: 0,
                high: 255,
            },
            FixturePattern::DeterministicNoise {
                seed: 0x51CE_2026,
                low: 0,
                high: 255,
            },
        ),
        (
            "sparse",
            FixturePattern::SingleRect {
                rect: RectI {
                    x: 4,
                    y: 2,
                    width: 3,
                    height: 2,
                },
                value: 255,
                background: 0,
            },
            FixturePattern::SingleRect {
                rect: RectI {
                    x: 7,
                    y: 4,
                    width: 4,
                    height: 3,
                },
                value: 192,
                background: 8,
            },
        ),
        (
            "dense",
            FixturePattern::Checkerboard {
                tile: 3,
                low: 16,
                high: 240,
            },
            FixturePattern::Checkerboard {
                tile: 3,
                low: 240,
                high: 16,
            },
        ),
        (
            "equal_rows",
            FixturePattern::SubpixelGradient {
                origin: 31,
                x_step: 0,
                y_step: 7,
            },
            FixturePattern::SubpixelGradient {
                origin: 41,
                x_step: 0,
                y_step: 11,
            },
        ),
        (
            "flat",
            FixturePattern::Solid(127),
            FixturePattern::Solid(191),
        ),
        (
            "camera_frame",
            FixturePattern::BlurSpot {
                center: PointF { x: 7.14, y: 3.42 },
                radius: 7.65,
                high: 224,
                low: 24,
            },
            FixturePattern::BlurSpot {
                center: PointF { x: 9.35, y: 5.22 },
                radius: 6.25,
                high: 208,
                low: 32,
            },
        ),
    ];

    for (name, prev_pattern, current_pattern) in patterns {
        let prev = FrameFixture::new(size)
            .format(FixtureFormat::Bgr3)
            .stride_padding(3)
            .pattern(prev_pattern)
            .build()
            .expect("prev");
        let current = FrameFixture::new(size)
            .format(FixtureFormat::Bgr3)
            .stride_padding(5)
            .pattern(current_pattern)
            .build()
            .expect("current");
        let prev_luma = visible_packed_luma_bytes(&prev, FixtureFormat::Bgr3, width, height);
        let current_luma = visible_packed_luma_bytes(&current, FixtureFormat::Bgr3, width, height);
        let expected = prev_luma
            .iter()
            .zip(&current_luma)
            .map(|(prev, current)| current.abs_diff(*prev))
            .collect::<Vec<_>>();
        let mut dst = heatmap(width, height, 2);

        AbsoluteDifference::new(eidos_frame::LumaPolicy::PreferNative)
            .apply(AbsoluteDifferenceArgs {
                prev: &prev,
                current: &current,
                dst: &mut dst,
            })
            .expect("absolute difference");

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), width as usize, height as usize),
            expected,
            "fixture {name}"
        );
        let plane = dst.as_frame().planes().pop().expect("dst plane");
        for y in 0..height as usize {
            let padding = &plane.data()
                [y * plane.stride() + width as usize..y * plane.stride() + plane.stride()];
            assert_eq!(padding, &[0xA5; 2], "fixture {name} row {y} padding");
        }
    }
}

#[test]
fn frame_difference_metrics_report_derived_luma_policy_and_supported_paths() {
    let path = cv_path_declaration(FrameDifference::supported_paths(), FourCc::BGR3, FourCc::R8)
        .expect("BGR3 path");
    assert_eq!(path.path_kind, CvPathKind::DerivedLuma);
    assert_eq!(path.io_shape.input_reads_per_pixel, 6);
    assert_eq!(path.io_shape.output_writes_per_pixel, 1);

    let prev = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(0))
    .build()
    .expect("prev");
    let current = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("current");
    let mut dst = motion_mask(2, 1, 0);
    let mut op = FrameDifference::new(FrameDifferenceConfig {
        threshold: 100,
        ..FrameDifferenceConfig::default()
    })
    .with_metrics_level(CvMetricsLevel::Summary);

    op.apply(FrameDifferenceArgs {
        prev: &prev,
        current: &current,
        dst: &mut dst,
    })
    .expect("difference");

    assert_eq!(op.metrics().selected_path, CvPathKind::DerivedLuma);
    assert_eq!(op.metrics().counters.previous_input_bytes_read, 6);
    assert_eq!(op.metrics().counters.input_bytes_read, 6);
    assert_eq!(op.metrics().counters.output_bytes_written, 2);
    assert_eq!(
        op.metrics().events[0].kind,
        CvEventKind::SelectedDerivedLumaPath
    );

    op.set_path_policy(CvPathPolicy::RequireNative);
    let err = op
        .apply(FrameDifferenceArgs {
            prev: &prev,
            current: &current,
            dst: &mut dst,
        })
        .expect_err("derived path should fail when native is required");
    assert!(matches!(err, EidosError::OperationFailed { .. }));
    assert_eq!(op.metrics().counters.fallback_paths, 1);
    assert_eq!(
        op.metrics().events[0].kind,
        CvEventKind::PathRejectedByPolicy
    );
}

#[test]
fn frame_difference_reads_packed_bgr_luma_without_gray_copy() {
    let prev = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(0))
    .build()
    .expect("prev");
    let current = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("current");
    let mut dst = motion_mask(2, 1, 2);

    FrameDifference::new(FrameDifferenceConfig {
        threshold: 100,
        ..FrameDifferenceConfig::default()
    })
    .apply(FrameDifferenceArgs {
        prev: &prev,
        current: &current,
        dst: &mut dst,
    })
    .expect("difference");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..2], &[255, 255]);
    assert_eq!(&plane.data()[2..4], &[0xA5, 0xA5]);
}

#[test]
fn frame_difference_modes_match_packed_luma_oracle_for_layout_pairs() {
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
    let modes = [
        DifferenceMode::Absolute,
        DifferenceMode::CurrentBrighter,
        DifferenceMode::CurrentDarker,
    ];

    for (prev_format, current_format) in cases {
        let mut prev = packed_frame(prev_format, 4, 3, 3, &prev_pixels);
        let mut current = packed_frame(current_format, 4, 3, 5, &current_pixels);
        for mode in modes {
            let mut dst = motion_mask(4, 3, 2);

            FrameDifference::new(FrameDifferenceConfig {
                threshold: 24,
                mode,
                ..FrameDifferenceConfig::default()
            })
            .apply(FrameDifferenceArgs {
                prev: &prev,
                current: &current,
                dst: &mut dst,
            })
            .expect("difference");

            let expected = frame_difference_oracle(&prev_pixels, &current_pixels, mode, 24);
            assert_eq!(
                visible_luma_bytes(dst.as_frame(), 4, 3),
                expected,
                "prev {prev_format:?} current {current_format:?} mode {mode:?}"
            );
        }

        // Keep the frames mutable within the loop so this test fails if the
        // operation accidentally mutates either source.
        write_packed_pixels(&mut prev, prev_format, 4, &prev_pixels);
        write_packed_pixels(&mut current, current_format, 4, &current_pixels);
    }
}

#[test]
fn frame_difference_handles_padded_non_native_luma_sources() {
    let prev = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .format(FixtureFormat::Rgba)
    .stride_padding(5)
    .pattern(FixturePattern::Solid(0))
    .build()
    .expect("prev");
    let current = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .format(FixtureFormat::Rgba)
    .stride_padding(7)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("current");
    let mut dst = motion_mask(3, 2, 1);

    FrameDifference::new(FrameDifferenceConfig {
        threshold: 100,
        mode: DifferenceMode::CurrentBrighter,
        ..FrameDifferenceConfig::default()
    })
    .apply(FrameDifferenceArgs {
        prev: &prev,
        current: &current,
        dst: &mut dst,
    })
    .expect("difference");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..3], &[255, 255, 255]);
    assert_eq!(&plane.data()[3..4], &[0xA5]);
    assert_eq!(&plane.data()[4..7], &[255, 255, 255]);
    assert_eq!(&plane.data()[7..8], &[0xA5]);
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

fn frame_difference_oracle(
    prev: &[Rgb8],
    current: &[Rgb8],
    mode: DifferenceMode,
    threshold: u8,
) -> Vec<u8> {
    prev.iter()
        .zip(current)
        .map(|(prev, current)| {
            let prev = rec601_luma(*prev);
            let current = rec601_luma(*current);
            let delta = match mode {
                DifferenceMode::Absolute => current.abs_diff(prev),
                DifferenceMode::CurrentBrighter => current.saturating_sub(prev),
                DifferenceMode::CurrentDarker => prev.saturating_sub(current),
            };
            if delta > threshold { 255 } else { 0 }
        })
        .collect()
}

fn rec601_luma(rgb: Rgb8) -> u8 {
    ((77u16 * u16::from(rgb.r) + 150u16 * u16::from(rgb.g) + 29u16 * u16::from(rgb.b)) >> 8) as u8
}

fn visible_luma_bytes(frame: &FrameLease, width: usize, height: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(width * height);
    let plane = frame.planes().pop().expect("plane");
    let stride = plane.stride();
    for y in 0..height {
        let start = y * stride;
        out.extend_from_slice(&plane.data()[start..start + width]);
    }
    out
}

fn visible_packed_luma_bytes(
    frame: &FrameLease,
    format: FixtureFormat,
    width: u32,
    height: u32,
) -> Vec<u8> {
    let width = width as usize;
    let height = height as usize;
    let bpp = packed_bpp(format);
    let plane = frame.planes().pop().expect("plane");
    let stride = plane.stride();
    let mut out = Vec::with_capacity(width.saturating_mul(height));
    for y in 0..height {
        for x in 0..width {
            let offset = y * stride + x * bpp;
            let data = plane.data();
            let rgb = match format {
                FixtureFormat::Rgb3 => Rgb8 {
                    r: data[offset],
                    g: data[offset + 1],
                    b: data[offset + 2],
                },
                FixtureFormat::Bgr3 => Rgb8 {
                    r: data[offset + 2],
                    g: data[offset + 1],
                    b: data[offset],
                },
                FixtureFormat::Rgba => Rgb8 {
                    r: data[offset],
                    g: data[offset + 1],
                    b: data[offset + 2],
                },
                FixtureFormat::Bgra => Rgb8 {
                    r: data[offset + 2],
                    g: data[offset + 1],
                    b: data[offset],
                },
                _ => panic!("unsupported packed test format"),
            };
            out.push(rec601_luma(rgb));
        }
    }
    out
}

#[test]
fn frame_difference_cleanup_removes_isolated_motion() {
    let prev = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .build()
    .expect("prev");
    let mut current = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .build()
    .expect("current");
    current
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 1 {
                row.data()[1] = 255;
            }
        });
    let mut dst = motion_mask(3, 3, 0);

    let mut op = FrameDifference::new(FrameDifferenceConfig {
        threshold: 1,
        cleanup: Some(MotionCleanupConfig { min_neighbors: 1 }),
        ..FrameDifferenceConfig::default()
    })
    .with_metrics_level(CvMetricsLevel::Summary);

    op.apply(FrameDifferenceArgs {
        prev: &prev,
        current: &current,
        dst: &mut dst,
    })
    .expect("difference");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..9], &[0; 9]);
    assert_eq!(op.metrics().counters.materializations, 1);
    assert_eq!(op.metrics().counters.temporary_bytes_allocated, 9);
    assert_eq!(op.metrics().counters.fallback_paths, 1);
    assert!(
        op.metrics()
            .events
            .iter()
            .any(|event| event.kind == CvEventKind::AllocatedTemporary)
    );
    assert!(
        op.metrics()
            .events
            .iter()
            .any(|event| event.kind == CvEventKind::FallbackPath)
    );
}

#[test]
fn frame_difference_reads_first_class_luma_sources() {
    for format in [
        FixtureFormat::Rgb3,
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
        let mut dst = motion_mask(2, 2, 0);

        FrameDifference::new(FrameDifferenceConfig {
            threshold: 100,
            ..FrameDifferenceConfig::default()
        })
        .apply(FrameDifferenceArgs {
            prev: &prev,
            current: &current,
            dst: &mut dst,
        })
        .expect("difference");

        let plane = dst.as_frame().planes().pop().expect("dst plane");
        assert_eq!(&plane.data()[0..4], &[255, 255, 255, 255]);
    }
}

#[test]
fn frame_difference_rejects_mismatched_sizes_and_compressed_sources() {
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
    let mut dst = motion_mask(2, 1, 0);

    let err = FrameDifference::new(FrameDifferenceConfig {
        threshold: 1,
        ..FrameDifferenceConfig::default()
    })
    .apply(FrameDifferenceArgs {
        prev: &prev,
        current: &current,
        dst: &mut dst,
    })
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
    let mut dst = motion_mask(2, 1, 0);
    let err = FrameDifference::new(FrameDifferenceConfig {
        threshold: 1,
        ..FrameDifferenceConfig::default()
    })
    .apply(FrameDifferenceArgs {
        prev: &compressed,
        current: &current,
        dst: &mut dst,
    })
    .expect_err("compressed source should fail");
    assert!(matches!(err, EidosError::FrameNotReadable { .. }));
}

#[test]
fn frame_difference_rejects_wrong_destination_format() {
    let prev = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .build()
    .expect("prev");
    let current = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .build()
    .expect("current");
    let mut dst = MotionMask::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 2,
            height: 1,
        })
        .format(FixtureFormat::Bgr3)
        .build()
        .expect("dst"),
    );

    let err = FrameDifference::new(FrameDifferenceConfig {
        threshold: 1,
        ..FrameDifferenceConfig::default()
    })
    .apply(FrameDifferenceArgs {
        prev: &prev,
        current: &current,
        dst: &mut dst,
    })
    .expect_err("destination format should fail");

    assert!(matches!(
        err,
        EidosError::InvalidRasterRole {
            fourcc: FourCc::BGR3,
            ..
        }
    ));
}
