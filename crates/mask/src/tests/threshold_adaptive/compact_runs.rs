//! `AdaptiveMeanThreshold::apply_compact_runs_with_polarity` emits exactly
//! the runs of the byte mask `apply_with_polarity` writes for the same
//! source: every width across the vector blocks and scalar edges, strided
//! sources, both polarities, the ArUco radius/offset and its neighbours, and
//! every luma layout the run path reads.
use super::*;
use crate::CompactRunImage;

/// Textures that exercise every lane pattern: noise, ramps, flat areas with
/// edges, and dark marker-like squares on a bright background.
fn textured_source(
    format: FixtureFormat,
    width: u32,
    height: u32,
    padding: usize,
    seed: u32,
) -> FrameLease {
    let pattern = match seed % 4 {
        0 => FixturePattern::DeterministicNoise {
            seed,
            low: 0,
            high: 255,
        },
        1 => FixturePattern::DeterministicNoise {
            seed,
            low: 90,
            high: 140,
        },
        2 => FixturePattern::SubpixelGradient {
            origin: (seed % 200) as u8,
            x_step: 3,
            y_step: 5,
        },
        _ => FixturePattern::Checkerboard {
            tile: 1 + seed % 9,
            low: 20,
            high: 230,
        },
    };
    FrameFixture::new(FixtureSize { width, height })
        .format(format)
        .stride_padding(padding)
        .pattern(pattern)
        .build()
        .expect("source")
}

fn mask_for(width: u32, height: u32, padding: usize) -> MaskFrame {
    FrameFixture::new(FixtureSize { width, height })
        .stride_padding(padding)
        .build_mask()
        .expect("mask")
}

fn assert_runs_match_mask(
    src: &FrameLease,
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    runs: &mut CompactRunImage,
    expected: &mut CompactRunImage,
    label: &str,
) {
    let descriptor = src.descriptor();
    let mut mask = mask_for(descriptor.width, descriptor.height, 3);
    let mut threshold = AdaptiveMeanThreshold::new(config);
    threshold
        .apply_with_polarity(
            ThresholdArgs {
                src,
                dst: &mut mask,
            },
            polarity,
        )
        .expect("mask threshold");
    expected.rebuild_from_mask(&mask).expect("mask runs");
    threshold
        .apply_compact_runs_with_polarity(src, runs, polarity)
        .expect("run threshold");
    assert_eq!(runs.width(), expected.width(), "{label}");
    assert_eq!(runs.height(), expected.height(), "{label}");
    assert_eq!(runs.row_offsets(), expected.row_offsets(), "{label}");
    assert_eq!(runs.runs(), expected.runs(), "{label}");
}

#[test]
fn compact_runs_match_mask_runs_for_every_width_and_stride() {
    let mut runs = CompactRunImage::default();
    let mut expected = CompactRunImage::default();
    let mut seed = 1u32;
    for width in 1..=97u32 {
        for (height, padding) in [(1u32, 0usize), (4, 5), (11, 1)] {
            for polarity in [ThresholdPolarity::Binary, ThresholdPolarity::BinaryInv] {
                seed += 1;
                let src = textured_source(FixtureFormat::R8, width, height, padding, seed);
                assert_runs_match_mask(
                    &src,
                    AdaptiveThresholdConfig {
                        radius: 3,
                        offset: 7,
                    },
                    polarity,
                    &mut runs,
                    &mut expected,
                    &format!("{width}x{height} pad {padding} {polarity:?} seed {seed}"),
                );
            }
        }
    }
}

#[test]
fn compact_runs_match_mask_runs_across_radii_offsets_and_layouts() {
    let mut runs = CompactRunImage::default();
    let mut expected = CompactRunImage::default();
    let mut seed = 1000u32;
    for format in [FixtureFormat::R8, FixtureFormat::Nv12, FixtureFormat::Yuyv] {
        for radius in [1usize, 2, 3, 4, 5, 7] {
            for offset in [-9i16, 0, 2, 7, 10, 11, 40] {
                // Even sizes: NV12 and YUYV subsample chroma by two.
                for (width, height, padding) in [(64u32, 18u32, 0usize), (82, 10, 7), (6, 6, 2)] {
                    seed += 1;
                    let src = textured_source(format, width, height, padding, seed);
                    for polarity in [ThresholdPolarity::Binary, ThresholdPolarity::BinaryInv] {
                        assert_runs_match_mask(
                            &src,
                            AdaptiveThresholdConfig { radius, offset },
                            polarity,
                            &mut runs,
                            &mut expected,
                            &format!(
                                "{format:?} r{radius} o{offset} {width}x{height} pad {padding} \
                                 {polarity:?} seed {seed}"
                            ),
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn compact_runs_match_mask_runs_on_a_marker_scene() {
    // A 640x400 half-size camera plane: textured background,
    // dark blobs and marker-sized squares with bright cells.
    let (width, height) = (640u32, 400u32);
    let mut src = FrameFixture::new(FixtureSize { width, height })
        .stride_padding(64)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 77,
            low: 150,
            high: 200,
        })
        .build()
        .expect("scene");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data()[..width as usize].iter_mut().enumerate() {
                let in_marker = (x % 160) < 72 && (y % 130) < 72 && x > 20 && y > 20;
                if in_marker {
                    let (cx, cy) = ((x % 160) / 12, (y % 130) / 12);
                    let border = cx == 0 || cy == 0 || cx == 5 || cy == 5;
                    *value = if !border && (cx * 3 + cy) % 2 == 0 {
                        235
                    } else {
                        20
                    };
                } else if (x / 7 + y / 5) % 6 == 0 {
                    *value = value.saturating_sub(110);
                }
            }
        });
    let mut runs = CompactRunImage::default();
    let mut expected = CompactRunImage::default();
    assert_runs_match_mask(
        &src,
        AdaptiveThresholdConfig {
            radius: 3,
            offset: 7,
        },
        ThresholdPolarity::BinaryInv,
        &mut runs,
        &mut expected,
        "marker scene",
    );
    assert!(runs.runs().len() > 500);
}
