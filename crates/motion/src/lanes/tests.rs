use super::selected_backend as vector_backend;
use super::*;

const LAYOUTS: [LumaLayout; 6] = [
    LumaLayout::Native,
    LumaLayout::Yuyv,
    LumaLayout::Packed(PackedChannels::Rgb),
    LumaLayout::Packed(PackedChannels::Bgr),
    LumaLayout::Packed(PackedChannels::Rgba),
    LumaLayout::Packed(PackedChannels::Bgra),
];

fn widths() -> impl Iterator<Item = usize> {
    (0..70).chain([127, 128, 129, 257, 1000])
}

/// Bytes that hit 0, 255 and a spread of values in between.
fn row(layout: LumaLayout, width: usize, seed: usize) -> Vec<u8> {
    (0..width * layout.bytes_per_pixel())
        .map(|index| match (index + seed) % 11 {
            0 => 0,
            1 => 255,
            _ => (index * 97 + seed * 31 + index / 7) as u8,
        })
        .collect()
}

fn scalar_luma(layout: LumaLayout, data: &[u8], x: usize) -> u8 {
    match layout {
        LumaLayout::Native => data[x],
        LumaLayout::Yuyv => data[2 * x],
        LumaLayout::Packed(channels) => {
            let pixel = &data[x * channels.bytes_per_pixel()..];
            let (r, g, b) = eidos_frame::packed_rgb_offsets(channels);
            eidos_frame::packed_luma_rgb(pixel[r], pixel[g], pixel[b])
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Kind {
    Pair(PairRow),
    State(u8, u8),
}

fn scalar_pair(kind: Kind, prev: u8, current: u8) -> u8 {
    let op = match kind {
        Kind::Pair(op) => op,
        Kind::State(low, high) => {
            let delta = current.abs_diff(prev);
            return u8::from(delta >= low) + u8::from(delta >= high);
        }
    };
    match op {
        PairRow::AbsDiff => current.abs_diff(prev),
        PairRow::Exceeds(mode, threshold) => {
            let delta = match mode {
                DifferenceMode::Absolute => current.abs_diff(prev),
                DifferenceMode::CurrentBrighter => current.saturating_sub(prev),
                DifferenceMode::CurrentDarker => prev.saturating_sub(current),
            };
            if delta > threshold { 255 } else { 0 }
        }
    }
}

#[test]
fn pair_rows_match_scalar_for_every_layout_pair_width_and_edge_threshold() {
    crate::accel::conform_all(
        &[
            (
                "eidos.motion.absolute_difference",
                daedalus_accel::Backend::Neon32,
            ),
            (
                "eidos.motion.absolute_difference",
                daedalus_accel::Backend::Rvv,
            ),
            (
                "eidos.motion.absolute_difference",
                daedalus_accel::Backend::Neon64,
            ),
            (
                "eidos.motion.absolute_difference",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.motion.absolute_difference",
                daedalus_accel::Backend::X86Sse2,
            ),
            ("eidos.motion.difference", daedalus_accel::Backend::Neon32),
            ("eidos.motion.difference", daedalus_accel::Backend::Rvv),
            ("eidos.motion.difference", daedalus_accel::Backend::Neon64),
            ("eidos.motion.difference", daedalus_accel::Backend::X86Avx2),
            ("eidos.motion.difference", daedalus_accel::Backend::X86Sse2),
            (
                "eidos.motion.threshold_difference",
                daedalus_accel::Backend::Neon32,
            ),
            (
                "eidos.motion.threshold_difference",
                daedalus_accel::Backend::Rvv,
            ),
            (
                "eidos.motion.threshold_difference",
                daedalus_accel::Backend::Neon64,
            ),
            (
                "eidos.motion.threshold_difference",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.motion.threshold_difference",
                daedalus_accel::Backend::X86Sse2,
            ),
        ],
        || {
            let mut kinds = vec![Kind::Pair(PairRow::AbsDiff)];
            for threshold in [0, 1, 127, 254, 255] {
                for mode in [
                    DifferenceMode::Absolute,
                    DifferenceMode::CurrentBrighter,
                    DifferenceMode::CurrentDarker,
                ] {
                    kinds.push(Kind::Pair(PairRow::Exceeds(mode, threshold)));
                }
            }
            for (low, high) in [(0, 0), (16, 32), (1, 255), (255, 255), (40, 40)] {
                kinds.push(Kind::State(low, high));
            }
            for prev_layout in LAYOUTS {
                for current_layout in LAYOUTS {
                    for width in widths() {
                        let prev_data = row(prev_layout, width, 3);
                        let current_data = row(current_layout, width, 8);
                        for &kind in &kinds {
                            let mut dst = vec![0xA5; width + 3];
                            let prev = LumaSlice {
                                layout: prev_layout,
                                data: &prev_data,
                            };
                            let current = LumaSlice {
                                layout: current_layout,
                                data: &current_data,
                            };
                            let backend = match kind {
                                Kind::Pair(op) => run_pair_row(op, prev, current, width, &mut dst),
                                Kind::State(low, high) => {
                                    threshold_state_row(low, high, prev, current, width, &mut dst)
                                }
                            };
                            assert_eq!(backend, vector_backend());
                            let expected: Vec<u8> = (0..width)
                                .map(|x| {
                                    scalar_pair(
                                        kind,
                                        scalar_luma(prev_layout, &prev_data, x),
                                        scalar_luma(current_layout, &current_data, x),
                                    )
                                })
                                .chain([0xA5; 3])
                                .collect();
                            assert_eq!(
                                dst, expected,
                                "{prev_layout:?}->{current_layout:?} width {width}"
                            );
                        }
                    }
                }
            }
        },
    );
}

fn scalar_hysteresis(rows: [&[u8]; 3], width: usize, x: usize) -> u8 {
    let (left, right) = (x.saturating_sub(1), (x + 1).min(width - 1));
    let strong = rows
        .iter()
        .any(|row| [left, x, right].iter().any(|&index| row[index] == 2));
    if rows[1][x] != 0 && strong { 255 } else { 0 }
}

#[test]
fn hysteresis_rows_match_scalar_for_every_width() {
    crate::accel::conform_all(
        &[
            (
                "eidos.motion.threshold_difference",
                daedalus_accel::Backend::Neon32,
            ),
            (
                "eidos.motion.threshold_difference",
                daedalus_accel::Backend::Rvv,
            ),
            (
                "eidos.motion.threshold_difference",
                daedalus_accel::Backend::Neon64,
            ),
            (
                "eidos.motion.threshold_difference",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.motion.threshold_difference",
                daedalus_accel::Backend::X86Sse2,
            ),
        ],
        || {
            for width in widths() {
                for seed in 0..4 {
                    let rows: Vec<Vec<u8>> = (0..4)
                        .map(|row| {
                            (0..width)
                                .map(
                                    |x| match (x * 7 + row * 5 + seed * 3 + x / 9) % (5 + seed) {
                                        0 => 2,
                                        1 | 2 => 1,
                                        _ => 0,
                                    },
                                )
                                .collect()
                        })
                        .collect();
                    let rows = [&rows[0][..], &rows[1], &rows[2], &rows[3]];
                    let mut single = vec![0xA5; width + 2];
                    let mut first = vec![0xA5; width + 2];
                    let mut second = vec![0xA5; width + 2];
                    let [a, b, c, _] = rows;
                    assert_eq!(
                        hysteresis_mask_row([a, b, c], width, &mut single),
                        vector_backend()
                    );
                    assert_eq!(
                        hysteresis_mask_row_pair(rows, width, &mut first, &mut second),
                        vector_backend()
                    );
                    let expect = |three: [&[u8]; 3]| -> Vec<u8> {
                        (0..width)
                            .map(|x| scalar_hysteresis(three, width, x))
                            .chain([0xA5; 2])
                            .collect()
                    };
                    assert_eq!(single, expect([rows[0], rows[1], rows[2]]), "width {width}");
                    assert_eq!(first, expect([rows[0], rows[1], rows[2]]), "width {width}");
                    assert_eq!(second, expect([rows[1], rows[2], rows[3]]), "width {width}");
                }
            }
        },
    );
}

#[test]
fn sum_abs_diff_rows_match_scalar_across_accumulator_flushes() {
    crate::accel::conform_all(
        &[
            ("eidos.motion.scene_change", daedalus_accel::Backend::Neon32),
            ("eidos.motion.scene_change", daedalus_accel::Backend::Rvv),
            ("eidos.motion.scene_change", daedalus_accel::Backend::Neon64),
            (
                "eidos.motion.scene_change",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.motion.scene_change",
                daedalus_accel::Backend::X86Sse2,
            ),
        ],
        || {
            for prev_layout in LAYOUTS {
                for current_layout in [LumaLayout::Native, prev_layout] {
                    for width in widths().chain([4095, 4096, 4097, 9000]) {
                        let prev_data = row(prev_layout, width, 5);
                        let current_data = row(current_layout, width, 1);
                        let expected: u64 = (0..width)
                            .map(|x| {
                                let prev = scalar_luma(prev_layout, &prev_data, x);
                                let current = scalar_luma(current_layout, &current_data, x);
                                u64::from(current.abs_diff(prev))
                            })
                            .sum();
                        let (sum, backend) = sum_abs_diff_row(
                            LumaSlice {
                                layout: prev_layout,
                                data: &prev_data,
                            },
                            LumaSlice {
                                layout: current_layout,
                                data: &current_data,
                            },
                            width,
                        );
                        assert_eq!(
                            sum, expected,
                            "{prev_layout:?}->{current_layout:?} width {width}"
                        );
                        assert_eq!(backend, vector_backend());
                    }
                }
            }
            // Every delta at 255 fills the 16-bit accumulators to their limit.
            let zeros = vec![0u8; 9000];
            let full = vec![255u8; 9000];
            let slice = |data| LumaSlice {
                layout: LumaLayout::Native,
                data,
            };
            assert_eq!(
                sum_abs_diff_row(slice(&zeros), slice(&full), 9000).0,
                9000 * 255
            );
        },
    );
}
