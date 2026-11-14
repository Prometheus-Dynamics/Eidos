//! `AdaptiveMeanThreshold::advance_compact_runs_slices` writes the runs of
//! `apply_compact_runs_with_polarity` however the frame's rows arrive: one
//! row at a time, in fixed or uneven slices, or all at once, on every route
//! (the resumable radius-3 and window rows, and the whole-frame fallback).
//! The frame fills as the slices arrive, with garbage below the ready rows,
//! so a read past them would change the runs.
use super::compact_runs::textured_source;
use super::*;
use crate::{CompactRunImage, CompactRunSlices};

/// Copies source rows `rows` of `from` into `to` (both the same layout).
fn copy_rows(from: &FrameLease, to: &mut FrameLease, rows: core::ops::Range<usize>) {
    let source: Vec<Vec<u8>> = {
        let mut out = Vec::new();
        let visible = from.visible_rows(0).expect("rows");
        for y in 0..visible.len() {
            out.push(visible.row(y).expect("row").data().to_vec());
        }
        out
    };
    to.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if rows.contains(&y) {
                let data = row.data();
                let len = data.len().min(source[y].len());
                data[..len].copy_from_slice(&source[y][..len]);
            }
        });
}

/// Ready-row marks of a frame of `height` rows: each slice ends at the
/// next mark, the last at the height.
fn slicings(height: usize) -> Vec<Vec<usize>> {
    let mut plans: Vec<Vec<usize>> = [1usize, 3, 7, 16]
        .iter()
        .map(|&step| {
            (1..=height.div_ceil(step))
                .map(|k| (k * step).min(height))
                .collect()
        })
        .collect();
    plans.push(vec![height]);
    // Uneven, repeated and backwards marks; the last reaches the height.
    plans.push(vec![
        0,
        2,
        2,
        5,
        4,
        6,
        40,
        height / 2,
        height / 2 + 1,
        height,
    ]);
    plans
}

/// `make` builds the source; it is called again for the frame that fills.
fn assert_slices_match_whole(
    make: impl Fn() -> FrameLease,
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    label: &str,
) {
    let src = &make();
    let mut expected = CompactRunImage::default();
    AdaptiveMeanThreshold::new(config)
        .apply_compact_runs_with_polarity(src, &mut expected, polarity)
        .expect("whole-frame runs");
    let height = src.descriptor().height as usize;
    let mut threshold = AdaptiveMeanThreshold::new(config);
    let mut slices = CompactRunSlices::default();
    let mut runs = CompactRunImage::default();
    for plan in slicings(height) {
        // The frame starts as garbage and fills as the slices arrive.
        let mut filling = make();
        filling
            .visible_rows_mut(0)
            .expect("rows")
            .for_each_row_mut(|y, mut row| {
                for (x, value) in row.data().iter_mut().enumerate() {
                    *value = ((x * 37 + y * 101) % 251) as u8;
                }
            });
        threshold
            .begin_compact_runs_slices(&filling, &mut runs, polarity, &mut slices)
            .expect("begin");
        let mut copied = 0;
        for &mark in &plan {
            let ready = mark.max(copied);
            copy_rows(src, &mut filling, copied..ready);
            copied = ready;
            let done = threshold
                .advance_compact_runs_slices(&filling, mark, &mut runs, &mut slices)
                .expect("advance");
            assert_eq!(done, slices.rows_done(), "{label} plan {plan:?}");
            // Finished rows are final: they match the whole frame's.
            for y in 0..done {
                assert_eq!(
                    runs.row_runs(y as u32),
                    expected.row_runs(y as u32),
                    "{label} plan {plan:?} row {y} after mark {mark}"
                );
            }
            if mark < height && config.radius == 3 && done > 0 {
                assert!(done + 3 >= mark.min(height), "{label}: rows held back");
            }
        }
        assert!(slices.is_finished(), "{label} plan {plan:?}");
        assert_eq!(runs.width(), expected.width(), "{label}");
        assert_eq!(runs.height(), expected.height(), "{label}");
        assert_eq!(
            runs.row_offsets(),
            expected.row_offsets(),
            "{label} plan {plan:?}"
        );
        assert_eq!(runs.runs(), expected.runs(), "{label} plan {plan:?}");
    }
}

#[test]
fn sliced_compact_runs_match_the_whole_frame_for_every_slicing() {
    let mut seed = 5000u32;
    for format in [FixtureFormat::R8, FixtureFormat::Nv12, FixtureFormat::Yuyv] {
        for radius in [1usize, 3, 5] {
            for (width, height, padding) in [
                (64u32, 18u32, 0usize),
                (82, 40, 7),
                (6, 6, 2),
                (98, 1, 0),
                (98, 2, 0),
                (34, 4, 3),
                (130, 7, 1),
            ] {
                // NV12 and YUYV subsample chroma by two.
                if format != FixtureFormat::R8 && (width % 2 == 1 || height % 2 == 1) {
                    continue;
                }
                for polarity in [ThresholdPolarity::Binary, ThresholdPolarity::BinaryInv] {
                    seed += 1;
                    assert_slices_match_whole(
                        || textured_source(format, width, height, padding, seed),
                        AdaptiveThresholdConfig { radius, offset: 7 },
                        polarity,
                        &format!(
                            "{format:?} r{radius} {width}x{height} pad {padding} {polarity:?} seed {seed}"
                        ),
                    );
                }
            }
        }
    }
}

/// Radius-3 grey rows wide enough for the NEON row kernel that fuses the
/// steady-state column update (64 pixels a step from `x = 3` while
/// `x + 69 <= width`): one, two and many steps, each step count's last
/// width, tails of every length up to a word, at the ArUco offset and the
/// ends of the range the kernel takes.
#[test]
fn sliced_radius3_rows_match_the_whole_frame_across_fused_widths() {
    let mut seed = 7000u32;
    for width in [
        80u32, 81, 95, 130, 131, 132, 144, 195, 196, 197, 259, 260, 323, 643, 1031,
    ] {
        for offset in [2i16, 7, 10, 11] {
            for polarity in [ThresholdPolarity::Binary, ThresholdPolarity::BinaryInv] {
                seed += 1;
                assert_slices_match_whole(
                    || textured_source(FixtureFormat::R8, width, 19, (seed % 3) as usize, seed),
                    AdaptiveThresholdConfig { radius: 3, offset },
                    polarity,
                    &format!("{width}x19 o{offset} {polarity:?} seed {seed}"),
                );
            }
        }
    }
}

#[test]
fn sliced_compact_runs_match_the_whole_frame_for_packed_colour() {
    let mut seed = 6000u32;
    for format in [FixtureFormat::Rgb3, FixtureFormat::Bgra] {
        for (width, height) in [(17u32, 9u32), (64, 20)] {
            seed += 1;
            assert_slices_match_whole(
                || textured_source(format, width, height, 3, seed),
                AdaptiveThresholdConfig {
                    radius: 3,
                    offset: 7,
                },
                ThresholdPolarity::BinaryInv,
                &format!("{format:?} {width}x{height} seed {seed}"),
            );
        }
    }
}

/// A slicing pass leaves nothing behind: the threshold's other calls and a
/// second frame on the same state give their usual runs.
#[test]
fn sliced_compact_runs_restart_cleanly_and_interleave_with_whole_frames() {
    let config = AdaptiveThresholdConfig {
        radius: 3,
        offset: 7,
    };
    let polarity = ThresholdPolarity::BinaryInv;
    let a = textured_source(FixtureFormat::R8, 96, 30, 0, 7001);
    let b = textured_source(FixtureFormat::R8, 50, 22, 4, 7002);
    let mut threshold = AdaptiveMeanThreshold::new(config);
    let mut slices = CompactRunSlices::default();
    let (mut runs, mut other, mut expected) = (
        CompactRunImage::default(),
        CompactRunImage::default(),
        CompactRunImage::default(),
    );
    for src in [&a, &b, &a] {
        AdaptiveMeanThreshold::new(config)
            .apply_compact_runs_with_polarity(src, &mut expected, polarity)
            .expect("expected");
        threshold
            .begin_compact_runs_slices(src, &mut runs, polarity, &mut slices)
            .expect("begin");
        let height = src.descriptor().height as usize;
        for mark in [5, 11, height] {
            threshold
                .advance_compact_runs_slices(src, mark, &mut runs, &mut slices)
                .expect("advance");
            // A whole-frame call on another frame between slices.
            threshold
                .apply_compact_runs_with_polarity(&b, &mut other, polarity)
                .expect("other");
        }
        assert_eq!(runs.row_offsets(), expected.row_offsets());
        assert_eq!(runs.runs(), expected.runs());
    }
}
