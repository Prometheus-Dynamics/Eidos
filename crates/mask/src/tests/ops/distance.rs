use super::*;

#[test]
fn distance_transform_writes_l1_distances_for_foreground() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("src");
    src.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if (1..=3).contains(&y) {
                row.data()[1..=3].fill(255);
            }
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .stride_padding(1)
    .build_mask()
    .expect("dst");

    let mut distance = DistanceTransform::new();
    distance
        .apply(DistanceTransformArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("distance transform");

    assert_eq!(distance.scratch_diagnostics().named_regions, 1);
    assert_eq!(distance.scratch_diagnostics().peak_capacity_bytes, 25);
    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..5], &[0, 0, 0, 0, 0]);
    assert_eq!(&plane.data()[5..6], &[0xA5]);
    assert_eq!(&plane.data()[6..11], &[0, 1, 1, 1, 0]);
    assert_eq!(&plane.data()[12..17], &[0, 1, 2, 1, 0]);
    assert_eq!(&plane.data()[18..23], &[0, 1, 1, 1, 0]);
    assert_eq!(&plane.data()[24..29], &[0, 0, 0, 0, 0]);
}

#[test]
fn distance_transform_l1_reuses_contiguous_output_as_u8_storage() {
    let source = [
        0, 255, 255, 0, 255, 255, 255, 255, 0, 255, 255, 255, 0, 255, 255, 255, 255, 255, 255, 255,
        0, 255, 255, 255, 255, 255, 255, 0, 255, 255,
    ];
    let src = mask_frame(6, 5, 0, &source);
    let mut dst = mask_frame(6, 5, 0, &[0xA5; 30]);

    let mut distance = DistanceTransform::new();
    distance
        .apply_metric(
            DistanceMetric::L1,
            DistanceTransformArgs {
                src: &src,
                dst: &mut dst,
            },
        )
        .expect("distance transform");

    assert_eq!(distance.scratch_diagnostics().peak_capacity_bytes, 0);
    assert_eq!(
        visible_mask_bytes(&dst, 6, 5),
        distance_transform_oracle(&source, 6, 5, DistanceMetric::L1)
    );
}

#[test]
fn distance_transform_supports_chessboard_and_l2_metrics_and_label_policy() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("src");
    src.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if (1..=3).contains(&y) {
                row.data()[1..=3].fill(255);
            }
        });
    let mut chess = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("chess");
    let mut l2 = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("l2");

    let mut distance = DistanceTransform::new();
    assert_eq!(distance.label_policy(), DistanceLabelPolicy::NotProduced);
    distance
        .apply_metric(
            DistanceMetric::Chessboard,
            DistanceTransformArgs {
                src: &src,
                dst: &mut chess,
            },
        )
        .expect("chessboard");
    distance
        .apply_metric(
            DistanceMetric::L2,
            DistanceTransformArgs {
                src: &src,
                dst: &mut l2,
            },
        )
        .expect("l2");

    assert_eq!(
        chess
            .as_frame()
            .visible_rows(0)
            .unwrap()
            .row(2)
            .unwrap()
            .data()[2],
        2
    );
    assert_eq!(
        l2.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(2)
            .unwrap()
            .data()[2],
        2
    );
}

#[test]
fn distance_transform_uses_zero_scratch_for_constant_masks() {
    for (pattern, expected) in [
        (FixturePattern::Solid(0), 0),
        (FixturePattern::Solid(255), 255),
    ] {
        for metric in [
            DistanceMetric::L1,
            DistanceMetric::Chessboard,
            DistanceMetric::L2,
        ] {
            let src = FrameFixture::new(FixtureSize {
                width: 5,
                height: 4,
            })
            .pattern(pattern)
            .build_mask()
            .expect("src");
            let mut dst = FrameFixture::new(FixtureSize {
                width: 5,
                height: 4,
            })
            .stride_padding(2)
            .build_mask()
            .expect("dst");

            let mut distance = DistanceTransform::new();
            distance
                .apply_metric(
                    metric,
                    DistanceTransformArgs {
                        src: &src,
                        dst: &mut dst,
                    },
                )
                .expect("distance transform");

            assert_eq!(distance.scratch_diagnostics().peak_capacity_bytes, 0);
            assert_eq!(visible_mask_bytes(&dst, 5, 4), vec![expected; 20]);
        }
    }
}

#[test]
fn distance_transform_metrics_match_full_mask_oracles() {
    crate::accel::conform_scalar(
        &[
            "eidos.mask.distance_transform",
            "eidos.mask.distance_transform_chessboard",
            "eidos.mask.distance_transform_cityblock",
            "eidos.mask.distance_transform_l2",
        ],
        || {
            let source = [
                0, 255, 255, 0, 255, 255, 255, 255, 0, 255, 255, 255, 0, 255, 255, 255, 255, 255,
                255, 255, 0, 255, 255, 255, 255, 255, 255, 0, 255, 255,
            ];
            let src = mask_frame(6, 5, 2, &source);
            let mut distance = DistanceTransform::new();

            for metric in [
                DistanceMetric::L1,
                DistanceMetric::Chessboard,
                DistanceMetric::L2,
            ] {
                let mut dst = mask_frame(6, 5, 3, &[0; 30]);
                distance
                    .apply_metric(
                        metric,
                        DistanceTransformArgs {
                            src: &src,
                            dst: &mut dst,
                        },
                    )
                    .expect("distance transform");

                assert_eq!(
                    visible_mask_bytes(&dst, 6, 5),
                    distance_transform_oracle(&source, 6, 5, metric),
                    "metric {metric:?}"
                );
            }
        },
    );
}

/// A tight destination takes the byte-distance route (the backend passes);
/// its output is the oracle's on widths past every lane.
#[test]
fn distance_transform_metrics_on_tight_frames_match_full_mask_oracles() {
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    for (width, height) in [(17usize, 9usize), (37, 13), (67, 23)] {
        let source: Vec<u8> = (0..width * height)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                if state.is_multiple_of(11) { 0 } else { 255 }
            })
            .collect();
        let src = mask_frame(width as u32, height as u32, 0, &source);
        let mut distance = DistanceTransform::new();
        for metric in [
            DistanceMetric::L1,
            DistanceMetric::Chessboard,
            DistanceMetric::L2,
        ] {
            let mut dst = mask_frame(width as u32, height as u32, 0, &vec![0; width * height]);
            distance
                .apply_metric(
                    metric,
                    DistanceTransformArgs {
                        src: &src,
                        dst: &mut dst,
                    },
                )
                .expect("distance transform");
            assert_eq!(
                visible_mask_bytes(&dst, width, height),
                distance_transform_oracle(&source, width, height, metric),
                "metric {metric:?} width {width}"
            );
        }
    }
}

#[test]
fn distance_transform_l2_rounds_exact_euclidean_distances() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .pattern(FixturePattern::Solid(255))
    .build_mask()
    .expect("src");
    src.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 2 {
                row.data()[2] = 0;
            }
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("dst");

    DistanceTransform::new()
        .apply_metric(
            DistanceMetric::L2,
            DistanceTransformArgs {
                src: &src,
                dst: &mut dst,
            },
        )
        .expect("l2");

    let rows = dst.as_frame().visible_rows(0).expect("rows");
    assert_eq!(rows.row(0).unwrap().data(), &[3, 2, 2, 2, 3]);
    assert_eq!(rows.row(1).unwrap().data(), &[2, 1, 1, 1, 2]);
    assert_eq!(rows.row(2).unwrap().data(), &[2, 1, 0, 1, 2]);
    assert_eq!(rows.row(3).unwrap().data(), &[2, 1, 1, 1, 2]);
    assert_eq!(rows.row(4).unwrap().data(), &[3, 2, 2, 2, 3]);
}

#[test]
fn signed_distance_transform_l2_bias128_encodes_inside_and_outside() {
    crate::accel::conform_scalar(&["eidos.mask.distance_transform_signed_l2_bias128"], || {
        let source = [
            0, 0, 0, 0, 0, 0, 255, 255, 255, 0, 0, 255, 255, 255, 0, 0, 255, 255, 255, 0, 0, 0, 0,
            0, 0,
        ];
        let src = mask_frame(5, 5, 0, &source);
        let mut dst = mask_frame(5, 5, 2, &[0xA5; 25]);

        let mut distance = DistanceTransform::new();
        distance
            .apply_metric(
                DistanceMetric::SignedL2Bias128,
                DistanceTransformArgs {
                    src: &src,
                    dst: &mut dst,
                },
            )
            .expect("signed l2");

        assert!(distance.signed_inverted.is_some());
        assert!(distance.signed_inside.is_some());
        assert_eq!(distance.retained_temp_capacity_bytes(), 50);
        assert_eq!(
            visible_mask_bytes(&dst, 5, 5),
            signed_l2_bias128_oracle(&source, 5, 5)
        );
        let plane = dst.as_frame().planes().pop().expect("dst plane");
        for y in 0..5 {
            let padding = y * 7 + 5;
            assert_eq!(&plane.data()[padding..padding + 2], &[0xA5, 0xA5]);
        }
    });
}

#[test]
fn distance_transform_l2_matches_oracle_across_bench_fixture_patterns() {
    let width = 15usize;
    let height = 11usize;
    let size = FixtureSize {
        width: width as u32,
        height: height as u32,
    };
    let patterns = [
        (
            "gradient",
            FixturePattern::SubpixelGradient {
                origin: 17,
                x_step: 19,
                y_step: 23,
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
            FixturePattern::CalibrationGrid {
                rows: 2,
                cols: 2,
                spacing: 5,
                dot_radius: 1,
                foreground: 255,
                background: 0,
            },
        ),
        (
            "dense",
            FixturePattern::Checkerboard {
                tile: 2,
                low: 0,
                high: 255,
            },
        ),
        (
            "equal_rows",
            FixturePattern::SubpixelGradient {
                origin: 31,
                x_step: 0,
                y_step: 29,
            },
        ),
        ("flat", FixturePattern::Solid(127)),
        (
            "camera_frame",
            FixturePattern::HoughLines {
                value: 220,
                background: 24,
            },
        ),
    ];

    for (pattern_name, pattern) in patterns {
        let mut src = FrameFixture::new(size)
            .stride_padding(2)
            .pattern(pattern)
            .build_mask()
            .expect("src");
        binarize_mask(&mut src, 128);
        let source = visible_mask_bytes(&src, width, height);
        let expected = distance_transform_oracle(&source, width, height, DistanceMetric::L2);
        let mut dst = FrameFixture::new(size)
            .stride_padding(3)
            .build_mask()
            .expect("dst");

        DistanceTransform::new()
            .apply_metric(
                DistanceMetric::L2,
                DistanceTransformArgs {
                    src: &src,
                    dst: &mut dst,
                },
            )
            .expect("l2");

        assert_eq!(
            visible_mask_bytes(&dst, width, height),
            expected,
            "{pattern_name}"
        );
        assert_mask_padding(&dst, width, height, 3);
    }
}
