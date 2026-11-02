use super::*;

#[test]
fn clahe_config_is_destination_required_contract() {
    let clahe = Clahe::new(ClaheConfig {
        tile_width: 8,
        tile_height: 8,
        clip_limit: 2,
    });

    assert_eq!(clahe.config().tile_width, 8);
}

#[test]
fn clahe_equalizes_luma_tiles_in_place() {
    let mut frame = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 4,
            height: 1,
        })
        .pattern(FixturePattern::HorizontalGradient)
        .build()
        .expect("frame"),
    );

    Clahe::new(ClaheConfig {
        tile_width: 4,
        tile_height: 1,
        clip_limit: 0,
    })
    .apply(LumaInPlaceArgs { frame: &mut frame })
    .expect("clahe");

    let plane = frame.as_frame().planes().pop().expect("clahe plane");
    assert_eq!(&plane.data()[0..4], &[0, 85, 170, 255]);
}

#[test]
fn clahe_preserves_tile_padding() {
    let mut frame = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 4,
            height: 1,
        })
        .stride_padding(2)
        .pattern(FixturePattern::HorizontalGradient)
        .build()
        .expect("frame"),
    );

    Clahe::new(ClaheConfig {
        tile_width: 2,
        tile_height: 1,
        clip_limit: 1,
    })
    .apply(LumaInPlaceArgs { frame: &mut frame })
    .expect("clahe");

    let plane = frame.as_frame().planes().pop().expect("clahe plane");
    assert_eq!(&plane.data()[4..6], &[0xA5, 0xA5]);
}

#[test]
fn clahe_exact_8x8_tile_matches_expected_equalization() {
    let mut frame = luma_dst(8, 8, 0);
    {
        let mut planes = frame.as_frame_mut().planes_mut();
        let mut plane = planes.pop().expect("clahe plane");
        for (index, value) in plane.data().iter_mut().take(64).enumerate() {
            *value = index as u8;
        }
    }

    Clahe::new(ClaheConfig {
        tile_width: 8,
        tile_height: 8,
        clip_limit: 0,
    })
    .apply(LumaInPlaceArgs { frame: &mut frame })
    .expect("clahe");

    let plane = frame.as_frame().planes().pop().expect("clahe plane");
    for (index, actual) in plane.data()[0..64].iter().copied().enumerate() {
        let expected = ((index as u64 * 255 + 31) / 63) as u8;
        assert_eq!(actual, expected, "equalized value at index {index}");
    }
}

#[test]
fn clahe_64bin_equalizes_quantized_luma_tiles_in_place() {
    crate::accel::conform_scalar(&["eidos.filter.clahe_64bin"], || {
        let mut frame = LumaFrame::from_frame_unchecked(
            FrameFixture::new(FixtureSize {
                width: 4,
                height: 1,
            })
            .stride_padding(1)
            .build()
            .expect("frame"),
        );
        frame
            .as_frame_mut()
            .visible_rows_mut(0)
            .expect("rows")
            .for_each_row_mut(|_, mut row| row.data()[..4].copy_from_slice(&[0, 4, 8, 12]));

        Clahe64::new(ClaheConfig {
            tile_width: 4,
            tile_height: 1,
            clip_limit: 0,
        })
        .apply(LumaInPlaceArgs { frame: &mut frame })
        .expect("64-bin clahe");

        let plane = frame.as_frame().planes().pop().expect("clahe plane");
        assert_eq!(&plane.data()[0..4], &[0, 85, 170, 255]);
        assert_eq!(&plane.data()[4..5], &[0xA5]);
    });
}

#[test]
fn clahe_matches_oracle_across_bench_fixture_patterns() {
    crate::accel::conform_scalar(&["eidos.filter.clahe"], || {
        let width = 17usize;
        let height = 10usize;
        let tile_width = 8usize;
        let tile_height = 8usize;
        let clip_limit = 4u32;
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
        let formats = [FixtureFormat::R8, FixtureFormat::Grey];

        for (name, pattern) in patterns {
            for format in formats {
                let frame = FrameFixture::new(size)
                    .format(format)
                    .stride_padding(3)
                    .pattern(pattern)
                    .build()
                    .expect("frame");
                let original = visible_luma_bytes(&frame, width, height);
                let expected = clahe_oracle(
                    &original,
                    width,
                    height,
                    tile_width,
                    tile_height,
                    clip_limit,
                );
                let mut frame = LumaFrame::from_frame_unchecked(frame);

                Clahe::new(ClaheConfig {
                    tile_width: tile_width as u32,
                    tile_height: tile_height as u32,
                    clip_limit,
                })
                .apply(LumaInPlaceArgs { frame: &mut frame })
                .expect("clahe");

                assert_eq!(
                    visible_luma_bytes(frame.as_frame(), width, height),
                    expected,
                    "{name} {format:?}"
                );
                assert_luma_padding(frame.as_frame(), width, height, 0xA5);
            }
        }
    });
}

#[test]
fn clahe_reuses_tile_histogram_table_and_touched_bins() {
    let mut dense = luma_dst(16, 16, 0);
    {
        let mut planes = dense.as_frame_mut().planes_mut();
        let mut plane = planes.pop().expect("dense plane");
        for (index, value) in plane.data().iter_mut().take(16 * 16).enumerate() {
            *value = index as u8;
        }
    }

    let mut sparse = luma_dst(16, 16, 0);
    let mut clahe = Clahe::new(ClaheConfig {
        tile_width: 16,
        tile_height: 16,
        clip_limit: 2,
    });
    let fixed_scratch = std::mem::size_of::<[u32; 256]>() + std::mem::size_of::<[u8; 256]>();
    assert_eq!(clahe.scratch_capacity_bytes(), fixed_scratch + 256);
    assert_eq!(
        clahe.retained_capacity_bytes(),
        clahe.scratch_capacity_bytes()
    );

    clahe
        .apply(LumaInPlaceArgs { frame: &mut dense })
        .expect("dense clahe");
    let dense_capacity = clahe.scratch_capacity_bytes();
    assert_eq!(dense_capacity, fixed_scratch + 256);
    assert_eq!(clahe.retained_capacity_bytes(), dense_capacity);

    clahe
        .apply(LumaInPlaceArgs { frame: &mut sparse })
        .expect("sparse clahe");
    assert_eq!(clahe.scratch_capacity_bytes(), dense_capacity);
}

#[test]
fn clahe_64bin_preallocates_touched_bins_without_first_call_growth() {
    let mut frame = luma_dst(16, 16, 0);
    {
        let mut planes = frame.as_frame_mut().planes_mut();
        let mut plane = planes.pop().expect("plane");
        for (index, value) in plane.data().iter_mut().take(16 * 16).enumerate() {
            *value = index as u8;
        }
    }
    let mut clahe = Clahe64::new(ClaheConfig {
        tile_width: 16,
        tile_height: 16,
        clip_limit: 2,
    });
    let expected = std::mem::size_of::<[u32; 64]>() + std::mem::size_of::<[u8; 64]>() + 64;
    assert_eq!(clahe.scratch_capacity_bytes(), expected);
    assert_eq!(clahe.retained_capacity_bytes(), expected);

    clahe
        .apply(LumaInPlaceArgs { frame: &mut frame })
        .expect("64-bin clahe");
    assert_eq!(clahe.scratch_capacity_bytes(), expected);
    assert_eq!(clahe.retained_capacity_bytes(), expected);
}

#[test]
fn clahe_metrics_report_tile_stage_breakdown() {
    let mut frame = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 4,
            height: 1,
        })
        .pattern(FixturePattern::HorizontalGradient)
        .build()
        .expect("frame"),
    );
    let mut clahe = Clahe::new(ClaheConfig {
        tile_width: 4,
        tile_height: 1,
        clip_limit: 0,
    })
    .with_metrics_level(CvMetricsLevel::Detailed);

    clahe
        .apply(LumaInPlaceArgs { frame: &mut frame })
        .expect("clahe");

    let metrics = clahe.metrics();
    assert_eq!(metrics.operation_id, CvOperationId::FilterClahe);
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.input_format, Some(FourCc::R8));
    assert_eq!(metrics.output_format, Some(FourCc::R8));
    assert_eq!(metrics.counters.input_pixels_read, 4);
    assert_eq!(metrics.counters.output_pixels_written, 4);
    assert_eq!(metrics.counters.input_bytes_read, 4);
    assert_eq!(metrics.counters.output_bytes_written, 4);
    assert_eq!(
        metrics.counters.scratch_high_water_bytes,
        clahe.scratch_capacity_bytes()
    );
    assert_eq!(metrics.events[0].kind, CvEventKind::SelectedNativePath);
    assert_eq!(
        metrics
            .stage_timings
            .iter()
            .map(|stage| stage.stage_id)
            .collect::<Vec<_>>(),
        vec![1, 2, 3, 4, 5]
    );
}
