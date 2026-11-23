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
        let mut write = frame.as_frame_mut().write().expect("write");
        let plane = write.plane(0).expect("clahe plane");
        for (index, value) in plane.data.iter_mut().take(64).enumerate() {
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
        let mut write = dense.as_frame_mut().write().expect("write");
        let plane = write.plane(0).expect("dense plane");
        for (index, value) in plane.data.iter_mut().take(16 * 16).enumerate() {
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
        let mut write = frame.as_frame_mut().write().expect("write");
        let plane = write.plane(0).expect("plane");
        for (index, value) in plane.data.iter_mut().take(16 * 16).enumerate() {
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

/// Textbook clipped equalization of one tile over `bins` bins (256, or 64 of
/// `value >> 2`): clip each bin, spread the excess evenly (the remainder to
/// the first bins), take the CDF of that histogram, and stretch it so the
/// tile's darkest occupied bin maps to 0 and the last to 255.
fn clahe_reference_table(histogram: &[u32], clip_limit: u32) -> Vec<u8> {
    let bins = histogram.len();
    let step = 256 / bins;
    let total: u32 = histogram.iter().sum();
    let identity: Vec<u8> = (0..bins).map(|bin| (bin * step) as u8).collect();
    let Some(first) = histogram.iter().position(|count| *count != 0) else {
        return identity;
    };
    let clip = |count: u32| {
        if clip_limit == 0 {
            count
        } else {
            count.min(clip_limit)
        }
    };
    let excess: u32 = histogram.iter().map(|count| count - clip(*count)).sum();
    let redistributed: Vec<u64> = histogram
        .iter()
        .enumerate()
        .map(|(bin, count)| {
            u64::from(clip(*count))
                + u64::from(excess / bins as u32)
                + u64::from((bin as u32) < excess % bins as u32)
        })
        .collect();
    let cdf: Vec<u64> = redistributed
        .iter()
        .scan(0u64, |sum, count| {
            *sum += count;
            Some(*sum)
        })
        .collect();
    let cdf_min = cdf[first];
    if cdf_min == u64::from(total) {
        return identity;
    }
    let range = u64::from(total) - cdf_min;
    cdf.iter()
        .map(|value| ((value.saturating_sub(cdf_min) * 255 + range / 2) / range).min(255) as u8)
        .collect()
}

fn clahe_reference(
    src: &[u8],
    width: usize,
    height: usize,
    tile: (usize, usize),
    clip_limit: u32,
    bins: usize,
) -> Vec<u8> {
    let shift = if bins == 64 { 2 } else { 0 };
    let mut dst = src.to_vec();
    for y0 in (0..height).step_by(tile.1) {
        for x0 in (0..width).step_by(tile.0) {
            let (x1, y1) = ((x0 + tile.0).min(width), (y0 + tile.1).min(height));
            let mut histogram = vec![0u32; bins];
            for y in y0..y1 {
                for x in x0..x1 {
                    histogram[usize::from(src[y * width + x] >> shift)] += 1;
                }
            }
            let table = clahe_reference_table(&histogram, clip_limit);
            for y in y0..y1 {
                for x in x0..x1 {
                    dst[y * width + x] = table[usize::from(src[y * width + x] >> shift)];
                }
            }
        }
    }
    dst
}

#[test]
fn clipped_clahe_maps_each_tiles_darkest_value_to_zero_like_the_reference() {
    let (width, height) = (37usize, 29usize);
    let patterns = [
        FixturePattern::DeterministicNoise {
            seed: 0xC1A4_E000,
            low: 0,
            high: 255,
        },
        FixturePattern::DeterministicNoise {
            seed: 0x0D00_0D00,
            low: 0,
            high: 40,
        },
        FixturePattern::DeterministicNoise {
            seed: 0xB816_7000,
            low: 90,
            high: 160,
        },
        FixturePattern::Checkerboard {
            tile: 3,
            low: 0,
            high: 240,
        },
        FixturePattern::Solid(0),
        FixturePattern::Solid(200),
    ];
    // The 8x8 route, small tiles, and tiles past the full-scan size; limits
    // that clip a little, a lot, and not at all.
    let tiles = [(8usize, 8usize), (5, 3), (37, 29), (16, 16)];
    for pattern in patterns {
        let frame = FrameFixture::new(FixtureSize {
            width: width as u32,
            height: height as u32,
        })
        .stride_padding(3)
        .pattern(pattern)
        .build()
        .expect("frame");
        let original = visible_luma_bytes(&frame, width, height);
        for tile in tiles {
            for clip_limit in [0u32, 1, 2, 4, 40] {
                let config = ClaheConfig {
                    tile_width: tile.0 as u32,
                    tile_height: tile.1 as u32,
                    clip_limit,
                };
                for bins in [256usize, 64] {
                    let mut frame = luma_frame(width as u32, height as u32, 2, &original);
                    if bins == 256 {
                        Clahe::new(config).apply(LumaInPlaceArgs { frame: &mut frame })
                    } else {
                        Clahe64::new(config).apply(LumaInPlaceArgs { frame: &mut frame })
                    }
                    .expect("clahe");
                    assert_eq!(
                        visible_luma_bytes(frame.as_frame(), width, height),
                        clahe_reference(&original, width, height, tile, clip_limit, bins),
                        "{pattern:?} tile {tile:?} clip {clip_limit} bins {bins}"
                    );
                }
            }
        }
    }
}
