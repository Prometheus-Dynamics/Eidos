//! `AdaptiveMeanThreshold::apply_compact_runs_with_polarity` emits exactly
//! the runs of the byte mask `apply_with_polarity` writes for the same
//! source: every width across the vector blocks and scalar edges, strided
//! sources, both polarities, the ArUco radius/offset and its neighbours, and
//! every luma layout the run path reads.
use super::*;
use crate::CompactRunImage;

/// Textures that exercise every lane pattern: noise, ramps, flat areas with
/// edges, and dark marker-like squares on a bright background.
pub(super) fn textured_source(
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
                src: src.into(),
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

/// Rows of several 64-pixel words, where the vector kernels emit a word's
/// runs at a time: words with no flip, with more flips than the NEON
/// emitter writes without a branch (pixel noise, one-pixel checkers), runs
/// open across words and into the scalar tail, at the ArUco radius and
/// offsets beside it, into one reused run buffer (shrinking and growing
/// between frames).
#[test]
fn compact_runs_match_mask_runs_on_rows_of_many_words() {
    let mut runs = CompactRunImage::default();
    let mut expected = CompactRunImage::default();
    for (width, height) in [
        (640u32, 9u32),
        (200, 13),
        (131, 7),
        (962, 5),
        (70, 8),
        (71, 8),
    ] {
        for seed in 0..8u32 {
            for offset in [2i16, 7, 10] {
                for polarity in [ThresholdPolarity::Binary, ThresholdPolarity::BinaryInv] {
                    let src = textured_source(
                        FixtureFormat::R8,
                        width,
                        height,
                        (seed % 3) as usize,
                        seed,
                    );
                    assert_runs_match_mask(
                        &src,
                        AdaptiveThresholdConfig { radius: 3, offset },
                        polarity,
                        &mut runs,
                        &mut expected,
                        &format!("{width}x{height} o{offset} {polarity:?} seed {seed}"),
                    );
                }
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
            for offset in [-300i16, -9, 0, 2, 7, 10, 11, 40, 300] {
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

/// The inverted fixed-offset rows (radius 5 at offsets 8 and 9, radius 7 at
/// offset 3) emit the mask route's runs at every width, 1280 and 1920
/// included: no backend merges runs the scalar rule keeps apart.
#[test]
fn fixed_offset_inverted_runs_match_mask_runs_at_every_width() {
    let mut runs = CompactRunImage::default();
    let mut expected = CompactRunImage::default();
    let mut seed = 9000u32;
    for (radius, offset) in [(5usize, 8i16), (5, 9), (6, 3), (7, 3)] {
        let widths = (28u32..=300)
            .step_by(7)
            .chain([639, 640, 641, 1279, 1280, 1281, 1920]);
        for width in widths {
            seed += 1;
            let src = textured_source(FixtureFormat::R8, width, 2 * radius as u32 + 4, 0, seed);
            for polarity in [ThresholdPolarity::Binary, ThresholdPolarity::BinaryInv] {
                // The range entry is the one that runs the hand-written
                // radius 5 and 7 rows; the whole-frame entry takes the window
                // route on x86 and NEON.
                let config = AdaptiveThresholdConfig { radius, offset };
                let label = format!("r{radius} o{offset} width {width} {polarity:?} seed {seed}");
                let height = src.descriptor().height as usize;
                let mut mask = mask_for(width, height as u32, 3);
                let mut threshold = AdaptiveMeanThreshold::new(config);
                threshold
                    .apply_with_polarity(
                        ThresholdArgs {
                            src: (&src).into(),
                            dst: &mut mask,
                        },
                        polarity,
                    )
                    .expect("mask threshold");
                expected.rebuild_from_mask(&mask).expect("mask runs");
                threshold
                    .apply_compact_runs_range_with_polarity(&src, &mut runs, polarity, 0, height)
                    .expect("range threshold");
                assert_eq!(runs.row_offsets(), expected.row_offsets(), "{label}");
                assert_eq!(runs.runs(), expected.runs(), "{label}");
            }
        }
    }
}

/// Packed colour runs take the window route at every radius, the ArUco
/// radius included, on every backend, and emit the mask route's runs.
#[test]
fn compact_runs_match_mask_runs_for_packed_colour_at_every_width() {
    let mut runs = CompactRunImage::default();
    let mut expected = CompactRunImage::default();
    let mut seed = 2000u32;
    for format in [
        FixtureFormat::Rgb3,
        FixtureFormat::Bgr3,
        FixtureFormat::Rgba,
        FixtureFormat::Bgra,
    ] {
        for radius in [1usize, 3, 5] {
            for width in [1u32, 2, 5, 15, 16, 17, 33, 64, 81] {
                for polarity in [ThresholdPolarity::Binary, ThresholdPolarity::BinaryInv] {
                    seed += 1;
                    let src = textured_source(format, width, 9, 3, seed);
                    assert_runs_match_mask(
                        &src,
                        AdaptiveThresholdConfig { radius, offset: 7 },
                        polarity,
                        &mut runs,
                        &mut expected,
                        &format!("{format:?} r{radius} {width}x9 {polarity:?} seed {seed}"),
                    );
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

/// A tight R8 frame holding the luma of `roi` of `src`.
fn luma_copy(src: &FrameLease, roi: eidos_frame::FrameRoi) -> FrameLease {
    let rows = eidos_frame::luma_source(src, eidos_frame::LumaPolicy::PreferNative)
        .expect("source")
        .rows()
        .expect("rows");
    let mut copy = FrameFixture::new(FixtureSize {
        width: roi.width,
        height: roi.height,
    })
    .pattern(FixturePattern::Solid(0))
    .build()
    .expect("copy");
    let mut line = vec![0u8; rows.width()];
    copy.visible_rows_mut(0)
        .expect("copy rows")
        .for_each_row_mut(|y, mut row| {
            rows.row(roi.y as usize + y)
                .expect("row")
                .copy_luma_to(&mut line)
                .expect("luma");
            let x = roi.x as usize;
            row.data()[..roi.width as usize].copy_from_slice(&line[x..x + roi.width as usize]);
        });
    copy
}

#[test]
fn roi_compact_runs_match_the_runs_of_a_copy_of_the_window() {
    let mut runs = CompactRunImage::default();
    let mut expected = CompactRunImage::default();
    let mut seed = 5000u32;
    for format in [FixtureFormat::R8, FixtureFormat::Nv12, FixtureFormat::Yuyv] {
        for radius in [1usize, 3, 5, 7] {
            for (x, y, width, height) in [
                (0u32, 0u32, 96u32, 40u32),
                (1, 2, 1, 1),
                (3, 1, 7, 9),
                (17, 5, 33, 20),
                (31, 11, 65, 29),
                (95, 39, 1, 1),
                (40, 0, 56, 40),
            ] {
                seed += 1;
                let src = textured_source(format, 96, 40, 5, seed);
                let roi = eidos_frame::FrameRoi {
                    x,
                    y,
                    width,
                    height,
                };
                let config = AdaptiveThresholdConfig { radius, offset: 7 };
                for polarity in [ThresholdPolarity::Binary, ThresholdPolarity::BinaryInv] {
                    let label = format!("{format:?} r{radius} {roi:?} {polarity:?} seed {seed}");
                    let mut threshold = AdaptiveMeanThreshold::new(config);
                    threshold
                        .apply_compact_runs_roi_with_polarity(&src, roi, &mut runs, polarity)
                        .expect("roi runs");
                    threshold
                        .apply_compact_runs_with_polarity(
                            &luma_copy(&src, roi),
                            &mut expected,
                            polarity,
                        )
                        .expect("copy runs");
                    assert_eq!(runs.width(), width, "{label}");
                    assert_eq!(runs.height(), height, "{label}");
                    assert_eq!(runs.row_offsets(), expected.row_offsets(), "{label}");
                    assert_eq!(runs.runs(), expected.runs(), "{label}");
                }
            }
        }
    }
    let src = textured_source(FixtureFormat::R8, 16, 8, 0, 1);
    let mut threshold = AdaptiveMeanThreshold::new(AdaptiveThresholdConfig {
        radius: 3,
        offset: 7,
    });
    for roi in [(10u32, 0u32, 7u32, 2u32), (0, 7, 2, 2), (0, 0, 0, 3)] {
        let roi = eidos_frame::FrameRoi {
            x: roi.0,
            y: roi.1,
            width: roi.2,
            height: roi.3,
        };
        assert!(
            threshold
                .apply_compact_runs_roi_with_polarity(
                    &src,
                    roi,
                    &mut runs,
                    ThresholdPolarity::Binary
                )
                .is_err(),
            "{roi:?}"
        );
    }
}
