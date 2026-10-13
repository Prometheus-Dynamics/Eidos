use super::*;
use eidos_core::{FrameLease, MaskFrame};
use eidos_frame::FrameRoi;
use eidos_geometry::{PointF, RectI};
use eidos_test_fixtures::{FixtureFormat, FixturePattern, FixtureSize, FrameFixture};
mod compact_runs;
mod gaussian;
mod histogram;
mod hysteresis;
mod local_statistics;
mod native_mean;
mod row_kernel_reference;
mod sliced_runs;

#[test]
fn adaptive_mean_threshold_uses_local_window() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .pattern(FixturePattern::Solid(10))
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 1 {
                row.data()[1] = 100;
            }
        });
    let mut mask = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .stride_padding(1)
    .build_mask()
    .expect("mask");

    let mut threshold = AdaptiveMeanThreshold::new(AdaptiveThresholdConfig {
        radius: 1,
        offset: 0,
    });
    threshold
        .apply(ThresholdArgs {
            src: &frame,
            dst: &mut mask,
        })
        .expect("adaptive threshold");

    assert_eq!(threshold.scratch_diagnostics().named_regions, 1);
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..3], &[0, 0, 0]);
    assert_eq!(&plane.data()[3..4], &[0xA5]);
    assert_eq!(&plane.data()[4..7], &[0, 255, 0]);
    assert_eq!(&plane.data()[8..11], &[0, 0, 0]);
}

#[test]
fn adaptive_mean_threshold_binary_inv_matches_inverted_binary() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 9,
        height: 7,
    })
    .pattern(FixturePattern::Zero)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data()[..9].iter_mut().enumerate() {
                *value = ((x * 31 + y * 17 + 11) & 0xff) as u8;
            }
        });

    let mut binary = FrameFixture::new(FixtureSize {
        width: 9,
        height: 7,
    })
    .build_mask()
    .expect("binary mask");
    let mut binary_inv = FrameFixture::new(FixtureSize {
        width: 9,
        height: 7,
    })
    .build_mask()
    .expect("binary inv mask");
    let mut threshold = AdaptiveMeanThreshold::new(AdaptiveThresholdConfig {
        radius: 3,
        offset: 5,
    });

    threshold
        .apply(ThresholdArgs {
            src: &frame,
            dst: &mut binary,
        })
        .expect("binary threshold");
    threshold
        .apply_with_polarity(
            ThresholdArgs {
                src: &frame,
                dst: &mut binary_inv,
            },
            ThresholdPolarity::BinaryInv,
        )
        .expect("binary inv threshold");

    let binary_plane = binary.as_frame().planes().pop().expect("binary plane");
    let binary_inv_plane = binary_inv
        .as_frame()
        .planes()
        .pop()
        .expect("binary inv plane");
    for (value, inverted) in binary_plane
        .data()
        .iter()
        .zip(binary_inv_plane.data().iter())
        .take(9 * 7)
    {
        assert_eq!(*inverted, !*value);
    }
}

#[test]
fn box_local_high_pass_matches_adaptive_mean_binary_inv() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 19,
        height: 11,
    })
    .pattern(FixturePattern::Zero)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data()[..19].iter_mut().enumerate() {
                *value = ((x * 23 + y * 41 + (x * y) * 5 + 37) & 0xff) as u8;
            }
        });

    let mut adaptive = FrameFixture::new(FixtureSize {
        width: 19,
        height: 11,
    })
    .build_mask()
    .expect("adaptive mask");
    let mut high_pass = FrameFixture::new(FixtureSize {
        width: 19,
        height: 11,
    })
    .build_mask()
    .expect("high-pass mask");

    let mut adaptive_threshold = AdaptiveMeanThreshold::new(AdaptiveThresholdConfig {
        radius: 3,
        offset: 7,
    });
    let mut high_pass_threshold = BoxLocalHighPassThreshold::new(BoxLocalHighPassThresholdConfig {
        radius: 3,
        dark_contrast: 7,
    });

    adaptive_threshold
        .apply_with_polarity(
            ThresholdArgs {
                src: &frame,
                dst: &mut adaptive,
            },
            ThresholdPolarity::BinaryInv,
        )
        .expect("adaptive threshold");
    high_pass_threshold
        .apply(ThresholdArgs {
            src: &frame,
            dst: &mut high_pass,
        })
        .expect("box-local high-pass threshold");

    assert_eq!(
        adaptive.as_frame().planes().pop().expect("adaptive").data(),
        high_pass
            .as_frame()
            .planes()
            .pop()
            .expect("high-pass")
            .data()
    );
}

#[test]
fn box_local_high_pass_run_output_matches_mask_output() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 9,
        height: 5,
    })
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data().iter_mut().enumerate().take(9) {
                *value = if (2..=6).contains(&x) && (1..=3).contains(&y) {
                    20
                } else {
                    180
                };
            }
        });

    let mut mask_threshold = BoxLocalHighPassThreshold::new(BoxLocalHighPassThresholdConfig {
        radius: 3,
        dark_contrast: 7,
    });
    let mut run_threshold = BoxLocalHighPassThreshold::new(BoxLocalHighPassThresholdConfig {
        radius: 3,
        dark_contrast: 7,
    });
    let mut expected = FrameFixture::new(FixtureSize {
        width: 9,
        height: 5,
    })
    .build_mask()
    .expect("mask");
    let mut materialized = FrameFixture::new(FixtureSize {
        width: 9,
        height: 5,
    })
    .build_mask()
    .expect("mask");
    let mut runs = RunImage::default();

    mask_threshold
        .apply(ThresholdArgs {
            src: &frame,
            dst: &mut expected,
        })
        .expect("mask threshold");
    run_threshold
        .apply_runs(&frame, &mut runs)
        .expect("run threshold");
    runs.write_mask(&mut materialized)
        .expect("materialize runs");

    assert_eq!(
        visible_mask_bytes(&materialized, 9, 5),
        visible_mask_bytes(&expected, 9, 5)
    );
}

#[test]
fn adaptive_mean_row_ranges_match_full_frame_output() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 37,
        height: 23,
    })
    .pattern(FixturePattern::Zero)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data()[..37].iter_mut().enumerate() {
                *value = ((x * 17 + y * 29 + (x * y) * 3 + 19) & 0xff) as u8;
            }
        });

    let mut full = FrameFixture::new(FixtureSize {
        width: 37,
        height: 23,
    })
    .build_mask()
    .expect("full mask");
    let mut banded = FrameFixture::new(FixtureSize {
        width: 37,
        height: 23,
    })
    .build_mask()
    .expect("banded mask");

    let mut threshold = AdaptiveMeanThreshold::new(AdaptiveThresholdConfig {
        radius: 3,
        offset: 7,
    });
    threshold
        .apply_with_polarity(
            ThresholdArgs {
                src: &frame,
                dst: &mut full,
            },
            ThresholdPolarity::BinaryInv,
        )
        .expect("full threshold");

    for (start, end) in [(0, 5), (5, 11), (11, 17), (17, 23)] {
        threshold
            .apply_row_range_with_polarity(
                ThresholdArgs {
                    src: &frame,
                    dst: &mut banded,
                },
                start,
                end,
                ThresholdPolarity::BinaryInv,
            )
            .expect("band threshold");
    }

    let full_plane = full.as_frame().planes().pop().expect("full plane");
    let banded_plane = banded.as_frame().planes().pop().expect("banded plane");
    assert_eq!(full_plane.data(), banded_plane.data());
}

#[test]
fn adaptive_mean_run_ranges_match_full_frame_output() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 37,
        height: 23,
    })
    .pattern(FixturePattern::Zero)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data()[..37].iter_mut().enumerate() {
                *value = ((x * 17 + y * 29 + (x * y) * 3 + 19) & 0xff) as u8;
            }
        });

    let mut full_threshold = BoxLocalHighPassThreshold::new(BoxLocalHighPassThresholdConfig {
        radius: 3,
        dark_contrast: 7,
    });
    let mut full = RunImage::new(37, 23);
    full_threshold
        .apply_runs(&frame, &mut full)
        .expect("full runs");

    let mut banded_threshold = BoxLocalHighPassThreshold::new(BoxLocalHighPassThresholdConfig {
        radius: 3,
        dark_contrast: 7,
    });
    let mut band_runs = Vec::new();
    for (start, end) in [(0, 5), (5, 11), (11, 17), (17, 23)] {
        banded_threshold
            .apply_runs_range(&frame, &mut band_runs, start, end)
            .expect("band runs");
    }
    let mut banded = RunImage::default();
    banded
        .rebuild_from_sorted_runs(37, 23, band_runs)
        .expect("banded runs");

    assert_eq!(full.row_offsets(), banded.row_offsets());
    assert_eq!(full.runs(), banded.runs());
}

#[test]
fn adaptive_threshold_config_names_opencv_block_size_mapping() {
    let config = AdaptiveThresholdConfig::from_opencv_block_size(7, 5).expect("block size");

    assert_eq!(config.radius, 3);
    assert_eq!(config.offset, 5);
    assert_eq!(config.opencv_block_size(), 7);
    assert_eq!(AdaptiveThresholdConfig::from_opencv_block_size(2, 5), None);
    assert_eq!(AdaptiveThresholdConfig::from_opencv_block_size(6, 5), None);
}

#[test]
fn adaptive_mean_threshold_roi_only_writes_roi() {
    const WIDTH: usize = 5;
    const HEIGHT: usize = 3;
    let values = [10, 20, 30, 40, 50, 15, 25, 200, 45, 55, 20, 30, 40, 50, 60];
    let mut frame = FrameFixture::new(FixtureSize {
        width: WIDTH as u32,
        height: HEIGHT as u32,
    })
    .pattern(FixturePattern::Zero)
    .build()
    .expect("frame");
    frame
        .planes_mut()
        .pop()
        .expect("plane")
        .data()
        .copy_from_slice(&values);
    let mut mask = FrameFixture::new(FixtureSize {
        width: WIDTH as u32,
        height: HEIGHT as u32,
    })
    .stride_padding(1)
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data()[..WIDTH].fill(17));

    let roi = FrameRoi {
        x: 1,
        y: 0,
        width: 3,
        height: 3,
    };
    let mut threshold = AdaptiveMeanThreshold::new(AdaptiveThresholdConfig {
        radius: 1,
        offset: 0,
    });
    threshold
        .apply_roi(RoiThresholdArgs {
            src: &frame,
            dst: &mut mask,
            roi,
        })
        .expect("adaptive mean ROI");

    let roi_values = [20, 30, 40, 25, 200, 45, 30, 40, 50];
    let expected = adaptive_mean_oracle(&roi_values, 3, 3, 1, 0);
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    for y in 0..HEIGHT {
        let row = &plane.data()[y * (WIDTH + 1)..y * (WIDTH + 1) + WIDTH];
        assert_eq!(row[0], 17, "left outside ROI row {y}");
        assert_eq!(row[4], 17, "right outside ROI row {y}");
        assert_eq!(&row[1..4], &expected[y * 3..(y + 1) * 3], "ROI row {y}");
        assert_eq!(plane.data()[y * (WIDTH + 1) + WIDTH], 0xA5);
    }
    assert!(threshold.scratch_diagnostics().peak_capacity_bytes >= 3 * core::mem::size_of::<u32>());
}

#[derive(Clone, Copy)]
enum LocalStatisticsOracleMode {
    Sauvola,
    Niblack,
}

fn local_statistics_threshold_oracle(
    src: &[u8],
    width: usize,
    height: usize,
    radius: usize,
    k_milli: i16,
    mode: LocalStatisticsOracleMode,
) -> Vec<u8> {
    let mut out = vec![0u8; width * height];
    for y in 0..height {
        for x in 0..width {
            let y0 = y.saturating_sub(radius);
            let y1 = y.saturating_add(radius).min(height - 1);
            let x0 = x.saturating_sub(radius);
            let x1 = x.saturating_add(radius).min(width - 1);
            let mut sum = 0u32;
            let mut squared_sum = 0u64;
            let mut count = 0u32;
            for yy in y0..=y1 {
                for xx in x0..=x1 {
                    let value = u32::from(src[yy * width + xx]);
                    sum += value;
                    squared_sum += u64::from(value * value);
                    count += 1;
                }
            }
            out[y * width + x] = local_statistics_threshold_value_oracle(
                src[y * width + x],
                sum,
                squared_sum,
                count,
                k_milli,
                mode,
            );
        }
    }
    out
}

fn mean_sauvola_cascade_threshold_oracle(
    src: &[u8],
    width: usize,
    height: usize,
    config: MeanSauvolaCascadeThresholdConfig,
) -> Vec<u8> {
    let mut out = vec![0u8; width * height];
    for y in 0..height {
        for x in 0..width {
            let y0 = y.saturating_sub(config.radius);
            let y1 = y.saturating_add(config.radius).min(height - 1);
            let x0 = x.saturating_sub(config.radius);
            let x1 = x.saturating_add(config.radius).min(width - 1);
            let mut sum = 0u32;
            let mut squared_sum = 0u64;
            let mut count = 0u32;
            for yy in y0..=y1 {
                for xx in x0..=x1 {
                    let value = u32::from(src[yy * width + xx]);
                    sum += value;
                    squared_sum += u64::from(value * value);
                    count += 1;
                }
            }
            let value = src[y * width + x];
            let adjusted = i32::from(value) + i32::from(config.mean_offset);
            out[y * width + x] = if adjusted < 0 {
                0
            } else {
                let value_scaled = (adjusted as i64) * i64::from(count);
                let mean_scaled = i64::from(sum);
                let margin_scaled = i64::from(config.confidence_margin) * i64::from(count);
                if value_scaled.saturating_sub(mean_scaled).abs() > margin_scaled {
                    if value_scaled >= mean_scaled { 255 } else { 0 }
                } else {
                    local_statistics_threshold_value_oracle(
                        value,
                        sum,
                        squared_sum,
                        count,
                        config.sauvola_k_milli,
                        LocalStatisticsOracleMode::Sauvola,
                    )
                }
            };
        }
    }
    out
}

fn local_statistics_threshold_value_oracle(
    value: u8,
    window_sum: u32,
    window_squared_sum: u64,
    count: u32,
    k_milli: i16,
    mode: LocalStatisticsOracleMode,
) -> u8 {
    let count = count.max(1) as f32;
    let mean = window_sum as f32 / count;
    let variance = (window_squared_sum as f32 / count - mean * mean).max(0.0);
    let stddev = variance.sqrt();
    let k = k_milli as f32 / 1000.0;
    let threshold = match mode {
        LocalStatisticsOracleMode::Sauvola => mean * (1.0 + k * (stddev / 128.0 - 1.0)),
        LocalStatisticsOracleMode::Niblack => mean + k * stddev,
    };
    if value as f32 >= threshold { 255 } else { 0 }
}

fn test_luma(r: u8, g: u8, b: u8) -> u8 {
    ((77u16 * u16::from(r) + 150u16 * u16::from(g) + 29u16 * u16::from(b)) >> 8) as u8
}

fn adaptive_gaussian_radius3_oracle(
    src: &[u8],
    width: usize,
    height: usize,
    offset: i16,
) -> Vec<u8> {
    const KERNEL: [u32; 7] = [1, 6, 15, 20, 15, 6, 1];
    let mut out = vec![0u8; width * height];
    for y in 0..height {
        for x in 0..width {
            let y0 = y.saturating_sub(3);
            let y1 = y.saturating_add(3).min(height - 1);
            let x0 = x.saturating_sub(3);
            let x1 = x.saturating_add(3).min(width - 1);
            let mut weighted_sum = 0u32;
            let mut weight_sum = 0u32;
            for yy in y0..=y1 {
                let wy = KERNEL[yy + 3 - y];
                for xx in x0..=x1 {
                    let weight = wy * KERNEL[xx + 3 - x];
                    weighted_sum += u32::from(src[yy * width + xx]) * weight;
                    weight_sum += weight;
                }
            }
            out[y * width + x] =
                rounded_mean_threshold_oracle(src[y * width + x], weighted_sum, weight_sum, offset);
        }
    }
    out
}

fn adaptive_mean_radius3_oracle(src: &[u8], width: usize, height: usize, offset: i16) -> Vec<u8> {
    adaptive_mean_oracle(src, width, height, 3, offset)
}

fn adaptive_mean_oracle(
    src: &[u8],
    width: usize,
    height: usize,
    radius: usize,
    offset: i16,
) -> Vec<u8> {
    let mut out = vec![0u8; width * height];
    for y in 0..height {
        for x in 0..width {
            let y0 = y.saturating_sub(radius);
            let y1 = y.saturating_add(radius).min(height - 1);
            let x0 = x.saturating_sub(radius);
            let x1 = x.saturating_add(radius).min(width - 1);
            let mut sum = 0u32;
            let mut count = 0u32;
            for yy in y0..=y1 {
                for xx in x0..=x1 {
                    sum += u32::from(src[yy * width + xx]);
                    count += 1;
                }
            }
            out[y * width + x] =
                rounded_mean_threshold_oracle(src[y * width + x], sum, count, offset);
        }
    }
    out
}

fn rounded_mean_threshold_oracle(value: u8, window_sum: u32, count: u32, offset: i16) -> u8 {
    let adjusted = i32::from(value) + i32::from(offset);
    if adjusted < 0 {
        return 0;
    }
    let rounded_mean = (u64::from(window_sum) + u64::from(count / 2)) / u64::from(count);
    if u64::from(adjusted as u32) >= rounded_mean {
        255
    } else {
        0
    }
}

fn hysteresis_threshold_oracle(
    source: &[u8],
    width: usize,
    height: usize,
    low: u8,
    high: u8,
) -> Vec<u8> {
    let mut state = source
        .iter()
        .map(|value| {
            if *value >= high {
                2u8
            } else if *value >= low {
                1u8
            } else {
                0u8
            }
        })
        .collect::<Vec<_>>();
    let mut queue = Vec::new();
    for (index, value) in state.iter().enumerate() {
        if *value == 2 {
            queue.push(index);
        }
    }
    let mut head = 0usize;
    while head < queue.len() {
        let index = queue[head];
        head += 1;
        let x = index % width;
        let y = index / width;
        let y_min = y.saturating_sub(1);
        let y_max = y.saturating_add(1).min(height.saturating_sub(1));
        let x_min = x.saturating_sub(1);
        let x_max = x.saturating_add(1).min(width.saturating_sub(1));
        for yy in y_min..=y_max {
            for xx in x_min..=x_max {
                let neighbor = yy * width + xx;
                if state[neighbor] == 1 {
                    state[neighbor] = 2;
                    queue.push(neighbor);
                }
            }
        }
    }
    state
        .into_iter()
        .map(|value| if value == 2 { 255 } else { 0 })
        .collect()
}

fn visible_frame_bytes(frame: &FrameLease, width: usize, height: usize) -> Vec<u8> {
    let plane = frame.planes().pop().expect("plane");
    let mut out = Vec::with_capacity(width.saturating_mul(height));
    for y in 0..height {
        let start = y * plane.stride();
        out.extend_from_slice(&plane.data()[start..start + width]);
    }
    out
}

fn visible_mask_bytes(mask: &MaskFrame, width: usize, height: usize) -> Vec<u8> {
    let plane = mask.as_frame().planes().pop().expect("plane");
    let mut out = Vec::with_capacity(width.saturating_mul(height));
    for y in 0..height {
        let start = y * plane.stride();
        out.extend_from_slice(&plane.data()[start..start + width]);
    }
    out
}
