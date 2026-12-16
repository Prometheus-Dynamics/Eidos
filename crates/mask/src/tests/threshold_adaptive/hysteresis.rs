use super::*;

#[test]
fn hysteresis_threshold_keeps_weak_pixels_connected_to_strong_pixels() {
    eidos_test_fixtures::install_test_clock();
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
            src: (&frame).into(),
            dst: &mut mask,
        })
        .expect("hysteresis threshold");

    assert_eq!(threshold.scratch_diagnostics().named_regions, 1);
    let diagnostics = threshold.diagnostics();
    assert_eq!(diagnostics.classified_pixels, 18);
    assert_eq!(diagnostics.initial_strong_pixels, 1);
    assert_eq!(diagnostics.initial_weak_pixels, 3);
    assert_eq!(diagnostics.promoted_weak_pixels, 2);
    assert_eq!(diagnostics.queue_high_water, 2);
    assert!(diagnostics.classify_time_ns > 0);
    assert!(diagnostics.propagation_time_ns > 0);
    assert!(diagnostics.finalize_time_ns > 0);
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
        src: (&frame).into(),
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
fn hysteresis_threshold_clears_reused_destination_state() {
    let frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .pattern(FixturePattern::Zero)
    .build()
    .expect("frame");
    let mut mask = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .stride_padding(1)
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data()[..4].fill(255));

    HysteresisThreshold::new(HysteresisThresholdConfig { low: 64, high: 128 })
        .apply(ThresholdArgs {
            src: (&frame).into(),
            dst: &mut mask,
        })
        .expect("hysteresis threshold");

    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..4], &[0, 0, 0, 0]);
    assert_eq!(plane.data()[4], 0xA5);
    assert_eq!(&plane.data()[5..9], &[0, 0, 0, 0]);
    assert_eq!(plane.data()[9], 0xA5);
}

#[test]
fn hysteresis_threshold_has_expected_outputs_for_degenerate_shapes() {
    for (name, width, height, values, expected) in [
        (
            "one row connected weak run",
            5usize,
            1usize,
            vec![0, 80, 90, 200, 80],
            vec![0, 255, 255, 255, 255],
        ),
        (
            "one column connected weak run",
            1,
            5,
            vec![0, 80, 90, 200, 80],
            vec![0, 255, 255, 255, 255],
        ),
        ("empty odd mask", 5, 3, vec![0; 15], vec![0; 15]),
        ("full odd mask", 5, 3, vec![255; 15], vec![255; 15]),
        (
            "border touching diagonal weak chain",
            3,
            3,
            vec![
                200, 80, 0, //
                0, 80, 0, //
                0, 0, 80,
            ],
            vec![
                255, 255, 0, //
                0, 255, 0, //
                0, 0, 255,
            ],
        ),
    ] {
        let mut frame = FrameFixture::new(FixtureSize {
            width: width as u32,
            height: height as u32,
        })
        .build()
        .expect("frame");
        frame
            .visible_rows_mut(0)
            .expect("rows")
            .for_each_row_mut(|y, mut row| {
                let start = y * width;
                row.data().copy_from_slice(&values[start..start + width]);
            });

        let mut mask = FrameFixture::new(FixtureSize {
            width: width as u32,
            height: height as u32,
        })
        .stride_padding(2)
        .build_mask()
        .expect("mask");

        HysteresisThreshold::new(HysteresisThresholdConfig { low: 64, high: 128 })
            .apply(ThresholdArgs {
                src: (&frame).into(),
                dst: &mut mask,
            })
            .expect("hysteresis threshold");

        let plane = mask.as_frame().planes().pop().expect("mask plane");
        let stride = plane.stride();
        let mut actual = Vec::with_capacity(width * height);
        for y in 0..height {
            actual.extend_from_slice(&plane.data()[y * stride..y * stride + width]);
            assert!(
                plane.data()[y * stride + width..(y + 1) * stride]
                    .iter()
                    .all(|value| *value == 0xA5),
                "{name} padding changed"
            );
        }
        assert_eq!(actual, expected, "{name}");
    }
}

#[test]
fn hysteresis_threshold_matches_oracle_across_bench_fixture_patterns() {
    crate::accel::conform_scalar(&["eidos.mask.threshold_hysteresis"], || {
        let width = 17usize;
        let height = 9usize;
        let size = FixtureSize {
            width: width as u32,
            height: height as u32,
        };
        let patterns = [
            (
                "gradient",
                FixturePattern::SubpixelGradient {
                    origin: 17,
                    x_step: 3,
                    y_step: 5,
                },
            ),
            (
                "random",
                FixturePattern::DeterministicNoise {
                    seed: 0xE1D0_2026,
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
            ),
            (
                "dense",
                FixturePattern::Checkerboard {
                    tile: 3,
                    low: 16,
                    high: 240,
                },
            ),
            (
                "equal_rows",
                FixturePattern::SubpixelGradient {
                    origin: 31,
                    x_step: 0,
                    y_step: 7,
                },
            ),
            ("flat", FixturePattern::Solid(127)),
            (
                "camera_frame",
                FixturePattern::BlurSpot {
                    center: PointF { x: 7.14, y: 3.42 },
                    radius: 7.65,
                    high: 224,
                    low: 24,
                },
            ),
        ];

        for (name, pattern) in patterns {
            let frame = FrameFixture::new(size)
                .format(FixtureFormat::R8)
                .stride_padding(3)
                .pattern(pattern)
                .build()
                .expect("frame");
            let expected = hysteresis_threshold_oracle(
                &visible_frame_bytes(&frame, width, height),
                width,
                height,
                64,
                128,
            );
            let mut mask = FrameFixture::new(size)
                .stride_padding(2)
                .build_mask()
                .expect("mask");

            HysteresisThreshold::new(HysteresisThresholdConfig { low: 64, high: 128 })
                .apply(ThresholdArgs {
                    src: (&frame).into(),
                    dst: &mut mask,
                })
                .expect("hysteresis threshold");

            assert_eq!(visible_mask_bytes(&mask, width, height), expected, "{name}");
            let plane = mask.as_frame().planes().pop().expect("mask plane");
            for y in 0..height {
                let row_padding =
                    &plane.data()[y * plane.stride() + width..(y + 1) * plane.stride()];
                assert!(
                    row_padding.iter().all(|value| *value == 0xA5),
                    "{name} padding changed"
                );
            }
        }
    });
}
