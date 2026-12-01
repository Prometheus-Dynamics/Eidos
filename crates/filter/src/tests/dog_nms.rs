use super::*;

#[test]
fn non_max_suppression_matches_orientation_sector_oracle() {
    let magnitude_values = [
        0, 10, 20, 10, 0, 5, 80, 40, 70, 5, 5, 30, 90, 30, 5, 0, 60, 40, 50, 0,
    ];
    let orientation_values = [
        0, 0, 0, 0, 0, 64, 64, 64, 64, 64, 32, 32, 32, 32, 32, 96, 96, 96, 96, 96,
    ];
    let mut magnitude = edge_dst(5, 4, 2);
    let mut orientation = luma_dst(5, 4, 2);
    {
        let mut rows = magnitude
            .as_frame_mut()
            .visible_rows_mut(0)
            .expect("mag rows");
        rows.for_each_row_mut(|y, mut row| {
            row.data()[0..5].copy_from_slice(&magnitude_values[y * 5..y * 5 + 5]);
        });
    }
    {
        let mut rows = orientation
            .as_frame_mut()
            .visible_rows_mut(0)
            .expect("orientation rows");
        rows.for_each_row_mut(|y, mut row| {
            row.data()[0..5].copy_from_slice(&orientation_values[y * 5..y * 5 + 5]);
        });
    }
    let mut dst = edge_dst(5, 4, 3);

    NonMaxSuppression::new(NonMaxSuppressionConfig { threshold: 20 })
        .apply(EdgeToEdgeArgs {
            magnitude: &magnitude,
            orientation: &orientation,
            dst: &mut dst,
        })
        .expect("nms");

    assert_eq!(
        visible_luma_bytes(dst.as_frame(), 5, 4),
        non_max_suppression_oracle(&magnitude_values, &orientation_values, 5, 4, 20)
    );
}

#[test]
fn non_max_suppression_unrolled_interior_row_matches_oracle() {
    let width = 12usize;
    let height = 3usize;
    let magnitude_values = [
        0, 20, 30, 40, 50, 60, 70, 80, 90, 80, 70, 0, 10, 40, 90, 30, 120, 20, 130, 40, 140, 30,
        150, 10, 0, 25, 35, 45, 55, 65, 75, 85, 95, 85, 75, 0,
    ];
    let orientation_values = [
        0, 0, 32, 64, 96, 128, 160, 192, 224, 16, 48, 0, 0, 32, 64, 96, 128, 160, 192, 224, 16, 48,
        80, 0, 0, 96, 64, 32, 0, 224, 192, 160, 128, 96, 64, 0,
    ];
    let mut magnitude = edge_dst(width as u32, height as u32, 1);
    let mut orientation = luma_dst(width as u32, height as u32, 1);
    {
        let mut rows = magnitude
            .as_frame_mut()
            .visible_rows_mut(0)
            .expect("mag rows");
        rows.for_each_row_mut(|y, mut row| {
            let start = y * width;
            row.data()[0..width].copy_from_slice(&magnitude_values[start..start + width]);
        });
    }
    {
        let mut rows = orientation
            .as_frame_mut()
            .visible_rows_mut(0)
            .expect("orientation rows");
        rows.for_each_row_mut(|y, mut row| {
            let start = y * width;
            row.data()[0..width].copy_from_slice(&orientation_values[start..start + width]);
        });
    }
    let mut dst = edge_dst(width as u32, height as u32, 1);

    NonMaxSuppression::new(NonMaxSuppressionConfig { threshold: 25 })
        .apply(EdgeToEdgeArgs {
            magnitude: &magnitude,
            orientation: &orientation,
            dst: &mut dst,
        })
        .expect("nms");

    assert_eq!(
        visible_luma_bytes(dst.as_frame(), width, height),
        non_max_suppression_oracle(&magnitude_values, &orientation_values, width, height, 25)
    );
    assert_luma_padding(dst.as_frame(), width, height, 0xA5);
}

#[test]
fn non_max_suppression_matches_oracle_across_bench_fixture_patterns() {
    let width = 17usize;
    let height = 9usize;
    let threshold = 32u8;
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
            FixturePattern::CalibrationGrid {
                rows: 1,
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
            FixturePattern::HoughLines {
                value: 220,
                background: 24,
            },
        ),
    ];

    for (name, pattern) in patterns {
        let magnitude_frame = FrameFixture::new(size)
            .stride_padding(2)
            .pattern(pattern)
            .build()
            .expect("magnitude");
        let orientation_frame = FrameFixture::new(size)
            .stride_padding(1)
            .pattern(FixturePattern::SubpixelGradient {
                origin: 11,
                x_step: 37,
                y_step: 73,
            })
            .build()
            .expect("orientation");
        let magnitude_values = visible_luma_bytes(&magnitude_frame, width, height);
        let orientation_values = visible_luma_bytes(&orientation_frame, width, height);
        let expected = non_max_suppression_oracle(
            &magnitude_values,
            &orientation_values,
            width,
            height,
            threshold,
        );
        let magnitude = EdgeFrame::from_frame_unchecked(magnitude_frame);
        let orientation = LumaFrame::from_frame_unchecked(orientation_frame);
        let mut dst = edge_dst(width as u32, height as u32, 3);

        NonMaxSuppression::new(NonMaxSuppressionConfig { threshold })
            .apply(EdgeToEdgeArgs {
                magnitude: &magnitude,
                orientation: &orientation,
                dst: &mut dst,
            })
            .expect("nms");

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), width, height),
            expected,
            "{name}"
        );
        assert_luma_padding(dst.as_frame(), width, height, 0xA5);
    }
}

#[test]
fn non_max_suppression_matches_degenerate_orientation_oracles() {
    type DegenerateOrientationCase = (usize, usize, &'static [u8], &'static [u8], usize);
    let cases: &[DegenerateOrientationCase] = &[
        (5, 1, &[0, 90, 140, 90, 0], &[0, 32, 64, 96, 128], 3),
        (1, 5, &[0, 90, 140, 90, 0], &[0, 32, 64, 96, 128], 2),
    ];

    for &(width, height, magnitude_values, orientation_values, padding) in cases {
        let mut magnitude = edge_dst(width as u32, height as u32, padding);
        let mut orientation = luma_dst(width as u32, height as u32, padding);
        {
            let mut rows = magnitude
                .as_frame_mut()
                .visible_rows_mut(0)
                .expect("mag rows");
            rows.for_each_row_mut(|y, mut row| {
                let start = y * width;
                row.data()[0..width].copy_from_slice(&magnitude_values[start..start + width]);
            });
        }
        {
            let mut rows = orientation
                .as_frame_mut()
                .visible_rows_mut(0)
                .expect("orientation rows");
            rows.for_each_row_mut(|y, mut row| {
                let start = y * width;
                row.data()[0..width].copy_from_slice(&orientation_values[start..start + width]);
            });
        }
        let mut dst = edge_dst(width as u32, height as u32, padding);

        NonMaxSuppression::new(NonMaxSuppressionConfig { threshold: 20 })
            .apply(EdgeToEdgeArgs {
                magnitude: &magnitude,
                orientation: &orientation,
                dst: &mut dst,
            })
            .expect("nms");

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), width, height),
            non_max_suppression_oracle(magnitude_values, orientation_values, width, height, 20),
            "width={width} height={height}"
        );
        assert_luma_padding(dst.as_frame(), width, height, 0xA5);
    }
}

#[test]
fn dog_radius_1_2_preserves_repeated_row_binomial_result() {
    let source_row = [0u8, 16, 64, 128, 255];
    let mut src = FrameFixture::new(FixtureSize {
        width: source_row.len() as u32,
        height: 5,
    })
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&source_row));
    let mut dst = luma_dst(source_row.len() as u32, 5, 0);

    DifferenceOfGaussians::new(DifferenceOfGaussiansConfig {
        small_radius: 1,
        large_radius: 2,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: (&src).into(),
        dst: &mut dst,
    })
    .expect("dog");

    let mut expected = [0u8; 5];
    for x in 0..source_row.len() {
        let xm2 = x.saturating_sub(2);
        let xm1 = x.saturating_sub(1);
        let xp1 = (x + 1).min(source_row.len() - 1);
        let xp2 = (x + 2).min(source_row.len() - 1);
        let small_h =
            u16::from(source_row[xm1]) + 2 * u16::from(source_row[x]) + u16::from(source_row[xp1]);
        let large_h = u16::from(source_row[xm2])
            + 4 * u16::from(source_row[xm1])
            + 6 * u16::from(source_row[x])
            + 4 * u16::from(source_row[xp1])
            + u16::from(source_row[xp2]);
        let small = (4 * small_h + 8) >> 4;
        let large = (16 * large_h + 128) >> 8;
        expected[x] = small.abs_diff(large) as u8;
    }

    let rows = dst.as_frame().visible_rows(0).expect("dst rows");
    for y in 0..5 {
        assert_eq!(
            &rows.row(y).expect("row").data()[..source_row.len()],
            &expected
        );
    }
}

#[test]
fn dog_radius_modes_match_full_frame_gaussian_oracles() {
    let source = [
        3, 17, 29, 43, 61, 71, 83, 97, 109, 127, 139, 149, 163, 181, 193, 211, 223, 227, 239, 251,
    ];
    let src = luma_src(5, 4, 2, &source);

    for (small_radius, large_radius) in [(0, 1), (1, 2)] {
        let mut dst = luma_dst(5, 4, 3);
        DifferenceOfGaussians::new(DifferenceOfGaussiansConfig {
            small_radius,
            large_radius,
            border: BorderMode::Clamp,
        })
        .apply(FrameToFrameArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .expect("dog");

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), 5, 4),
            dog_clamp_oracle(&source, 5, 4, small_radius as usize, large_radius as usize),
            "DoG radius {small_radius}/{large_radius}"
        );
    }
}

#[test]
fn dog_matches_oracle_across_bench_fixture_patterns() {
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
                seed: 0xD06_2026,
                low: 0,
                high: 255,
            },
        ),
        (
            "sparse",
            FixturePattern::CalibrationGrid {
                rows: 1,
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
            FixturePattern::HoughLines {
                value: 220,
                background: 24,
            },
        ),
    ];

    for (pattern_name, pattern) in patterns {
        let src = FrameFixture::new(size)
            .stride_padding(2)
            .pattern(pattern)
            .build()
            .expect("src");
        let source = visible_luma_bytes(&src, width, height);
        let expected = dog_clamp_oracle(&source, width, height, 1, 2);
        let mut dst = luma_dst(width as u32, height as u32, 3);

        DifferenceOfGaussians::new(DifferenceOfGaussiansConfig {
            small_radius: 1,
            large_radius: 2,
            border: BorderMode::Clamp,
        })
        .apply(FrameToFrameArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .expect("dog");

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), width, height),
            expected,
            "fixture {pattern_name}"
        );
        assert_luma_padding(dst.as_frame(), width, height, 0xA5);
    }
}

#[test]
fn dog_radius_modes_match_one_column_oracles_without_touching_padding() {
    let source = [8, 49, 200, 83, 17];
    let src = luma_src(1, 5, 2, &source);

    for (small_radius, large_radius) in [(0, 1), (1, 2)] {
        let mut dst = luma_dst(1, 5, 3);
        DifferenceOfGaussians::new(DifferenceOfGaussiansConfig {
            small_radius,
            large_radius,
            border: BorderMode::Clamp,
        })
        .apply(FrameToFrameArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .expect("one-column dog");

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), 1, 5),
            dog_clamp_oracle(&source, 1, 5, small_radius as usize, large_radius as usize),
            "DoG radius {small_radius}/{large_radius}"
        );

        let plane = dst.as_frame().planes().pop().expect("dst plane");
        let stride = plane.stride();
        for y in 0..5 {
            assert_eq!(
                &plane.data()[y * stride + 1..y * stride + stride],
                &[0xA5; 3],
                "DoG radius {small_radius}/{large_radius} row {y} padding"
            );
        }
    }
}

#[test]
fn scharr_edge_config_writes_edges() {
    let src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("src");
    let mut dst = edge_dst(4, 2, 1);

    EdgeLuma::new(EdgeConfig::scharr())
        .apply(EdgeArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .expect("scharr");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..4], &[1, 2, 2, 1]);
    assert_eq!(&plane.data()[4..5], &[0xA5]);
    assert_eq!(&plane.data()[5..9], &[1, 2, 2, 1]);
}

#[test]
fn prewitt_edge_config_writes_edges() {
    let src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("src");
    let mut dst = edge_dst(4, 2, 1);

    let mut prewitt = EdgeLuma::new(EdgeConfig::prewitt());
    prewitt
        .apply(EdgeArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .expect("prewitt");
    assert_eq!(
        prewitt.retained_capacity_bytes(),
        prewitt.scratch_capacity_bytes()
    );

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..4], &[1, 2, 2, 1]);
    assert_eq!(&plane.data()[4..5], &[0xA5]);
    assert_eq!(&plane.data()[5..9], &[1, 2, 2, 1]);
}

#[test]
fn gradient_output_writes_magnitude_and_orientation_frames() {
    let src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("src");
    let mut magnitude = edge_dst(4, 2, 1);
    let mut orientation = luma_dst(4, 2, 1);

    let mut gradient = GradientOutput::new(EdgeConfig::sobel());
    gradient
        .apply(GradientOutputArgs {
            src: (&src).into(),
            magnitude: &mut magnitude,
            orientation: Some(&mut orientation),
        })
        .expect("gradient");
    assert_eq!(
        gradient.retained_capacity_bytes(),
        gradient.scratch_capacity_bytes()
    );

    let magnitude_plane = magnitude
        .as_frame()
        .planes()
        .pop()
        .expect("magnitude plane");
    assert_eq!(&magnitude_plane.data()[0..4], &[1, 2, 2, 1]);
    assert_eq!(&magnitude_plane.data()[4..5], &[0xA5]);
    let orientation_plane = orientation
        .as_frame()
        .planes()
        .pop()
        .expect("orientation plane");
    assert_eq!(&orientation_plane.data()[0..4], &[128, 128, 128, 128]);
    assert_eq!(&orientation_plane.data()[4..5], &[0xA5]);
}

#[test]
fn gradient_output_can_write_magnitude_only() {
    let src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("src");
    let mut magnitude = edge_dst(3, 1, 0);

    GradientOutput::new(EdgeConfig::prewitt())
        .apply(GradientOutputArgs {
            src: (&src).into(),
            magnitude: &mut magnitude,
            orientation: None,
        })
        .expect("gradient");

    let plane = magnitude
        .as_frame()
        .planes()
        .pop()
        .expect("magnitude plane");
    assert_eq!(&plane.data()[0..3], &[1, 2, 1]);
}

#[test]
fn non_max_suppression_matches_oracle_for_every_width_orientation_and_threshold() {
    crate::accel::conform_all(
        &[
            (
                "eidos.filter.non_max_suppression",
                daedalus_accel::Backend::Neon32,
            ),
            (
                "eidos.filter.non_max_suppression",
                daedalus_accel::Backend::Rvv,
            ),
            (
                "eidos.filter.non_max_suppression",
                daedalus_accel::Backend::Neon64,
            ),
            (
                "eidos.filter.non_max_suppression",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.filter.non_max_suppression",
                daedalus_accel::Backend::X86Sse2,
            ),
            ("eidos.filter.canny", daedalus_accel::Backend::Neon32),
            ("eidos.filter.canny", daedalus_accel::Backend::Rvv),
            ("eidos.filter.canny", daedalus_accel::Backend::Neon64),
            ("eidos.filter.canny", daedalus_accel::Backend::X86Avx2),
            ("eidos.filter.canny", daedalus_accel::Backend::X86Sse2),
        ],
        || {
            let fill = |frame: &mut FrameLease, values: &[u8], width: usize| {
                let mut rows = frame.visible_rows_mut(0).expect("rows");
                rows.for_each_row_mut(|y, mut row| {
                    row.data()[..width].copy_from_slice(&values[y * width..(y + 1) * width]);
                });
            };
            let sizes = (1..=70usize)
                .map(|width| (width, 1 + width % 5))
                .chain([(130, 6), (1037, 4)]);
            for (width, height) in sizes {
                let pixels = width * height;
                // Orientation walks every byte so each sector boundary is hit; the
                // magnitude mixes noise with runs of equal values and the extremes.
                let orientation: Vec<u8> = (0..pixels).map(|i| (i * 37 + width) as u8).collect();
                let magnitude: Vec<u8> = (0..pixels)
                    .map(|i| match i % 11 {
                        0 => 0,
                        1 => 255,
                        2 | 3 => 128,
                        _ => (i.wrapping_mul(2_654_435_761) >> 13) as u8,
                    })
                    .collect();
                let mut magnitude_frame = edge_dst(width as u32, height as u32, 3);
                let mut orientation_frame = luma_dst(width as u32, height as u32, 2);
                fill(magnitude_frame.as_frame_mut(), &magnitude, width);
                fill(orientation_frame.as_frame_mut(), &orientation, width);
                for threshold in [0u8, 1, 128, 255] {
                    let mut dst = edge_dst(width as u32, height as u32, 5);
                    let mut op = NonMaxSuppression::new(NonMaxSuppressionConfig { threshold })
                        .with_metrics_level(CvMetricsLevel::Summary);
                    op.apply(EdgeToEdgeArgs {
                        magnitude: &magnitude_frame,
                        orientation: &orientation_frame,
                        dst: &mut dst,
                    })
                    .expect("NMS");
                    assert_eq!(
                        visible_luma_bytes(dst.as_frame(), width, height),
                        non_max_suppression_oracle(
                            &magnitude,
                            &orientation,
                            width,
                            height,
                            threshold
                        ),
                        "{width}x{height} threshold {threshold}"
                    );
                    assert_luma_padding(dst.as_frame(), width, height, 0xA5);
                    // Interior rows run `width - 2` vector columns; border rows and
                    // frames under three rows are scalar.
                    let interior_rows = height.saturating_sub(2);
                    let (backend, lanes) = dispatched_vector_backend();
                    let vector = if width >= 3 {
                        (width - 2) / lanes * lanes * interior_rows
                    } else {
                        0
                    };
                    let expected = if cfg!(any(feature = "simd", feature = "x86", feature = "neon"))
                        && vector * 2 > pixels
                    {
                        backend
                    } else {
                        CvBackendKind::ScalarSpecialized
                    };
                    assert_eq!(
                        op.metrics().selected_backend,
                        expected,
                        "{width}x{height} backend"
                    );
                }
            }
        },
    );
}
