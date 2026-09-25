use super::*;

#[test]
fn sum_abs_diff_native_row_matches_scalar_oracle_for_tail_widths() {
    let prev: Vec<u8> = (0..45)
        .map(|index| ((index * 31 + 13) & 0xff) as u8)
        .collect();
    let current: Vec<u8> = (0..45)
        .map(|index| ((index * 7 + 101) & 0xff) as u8)
        .collect();
    let expected = prev
        .iter()
        .zip(current.iter())
        .map(|(prev, current)| u64::from(current.abs_diff(*prev)))
        .sum::<u64>();
    assert_eq!(sum_abs_diff_native_row(&prev, &current), expected);
}

#[test]
fn sum_abs_diff_packed_luma_row_matches_scalar_oracle_for_tail_widths() {
    for channels in [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ] {
        let bpp = channels.bytes_per_pixel();
        let (r, g, b) = packed_rgb_offsets(channels);
        for width in 0usize..96 {
            let prev: Vec<u8> = (0..width * bpp)
                .map(|index| ((index * 23 + width * 7 + bpp * 11) & 0xff) as u8)
                .collect();
            let current: Vec<u8> = (0..width * bpp)
                .map(|index| ((index * 41 + width * 3 + bpp * 17) & 0xff) as u8)
                .collect();
            let expected = prev
                .chunks_exact(bpp)
                .zip(current.chunks_exact(bpp))
                .map(|(prev, current)| {
                    let prev_luma = packed_luma_rgb(prev[r], prev[g], prev[b]);
                    let current_luma = packed_luma_rgb(current[r], current[g], current[b]);
                    u64::from(current_luma.abs_diff(prev_luma))
                })
                .sum::<u64>();
            assert_eq!(
                sum_abs_diff_packed_luma_row(channels, width, &prev, &current),
                expected,
                "channels {channels:?}, width {width}"
            );
        }
    }
}

#[test]
fn abs_diff_packed_luma_row_matches_scalar_oracle_for_tail_widths() {
    for channels in [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ] {
        let bpp = channels.bytes_per_pixel();
        let (r, g, b) = packed_rgb_offsets(channels);
        for width in 0usize..96 {
            let prev: Vec<u8> = (0..width * bpp)
                .map(|index| ((index * 23 + width * 7 + bpp * 11) & 0xff) as u8)
                .collect();
            let current: Vec<u8> = (0..width * bpp)
                .map(|index| ((index * 41 + width * 3 + bpp * 17) & 0xff) as u8)
                .collect();
            let expected = prev
                .chunks_exact(bpp)
                .zip(current.chunks_exact(bpp))
                .map(|(prev, current)| {
                    let prev_luma = packed_luma_rgb(prev[r], prev[g], prev[b]);
                    let current_luma = packed_luma_rgb(current[r], current[g], current[b]);
                    current_luma.abs_diff(prev_luma)
                })
                .collect::<Vec<u8>>();
            let mut dst = vec![0u8; width];
            abs_diff_packed_luma_row(channels, width, &prev, &current, &mut dst);
            assert_eq!(dst, expected, "channels {channels:?}, width {width}");
        }
    }
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[test]
fn neon_sum_abs_diff_packed_luma_row_matches_scalar_oracle_for_tail_widths() {
    for channels in [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ] {
        let bpp = channels.bytes_per_pixel();
        let (r, g, b) = packed_rgb_offsets(channels);
        for width in [0usize, 1, 2, 7, 15, 16, 17, 31, 32, 33, 47, 95] {
            let prev: Vec<u8> = (0..width * bpp)
                .map(|index| ((index * 23 + width * 7 + bpp * 11) & 0xff) as u8)
                .collect();
            let current: Vec<u8> = (0..width * bpp)
                .map(|index| ((index * 41 + width * 3 + bpp * 17) & 0xff) as u8)
                .collect();
            let expected = prev
                .chunks_exact(bpp)
                .zip(current.chunks_exact(bpp))
                .map(|(prev, current)| {
                    let prev_luma = packed_luma_rgb(prev[r], prev[g], prev[b]);
                    let current_luma = packed_luma_rgb(current[r], current[g], current[b]);
                    u64::from(current_luma.abs_diff(prev_luma))
                })
                .sum::<u64>();
            assert_eq!(
                pixels::test_neon::sum_abs_diff_packed_luma_row(channels, width, &prev, &current),
                Some(expected),
                "channels {channels:?}, width {width}"
            );
        }
    }
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[test]
fn neon_abs_diff_packed_luma_row_matches_scalar_oracle_for_tail_widths() {
    for channels in [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ] {
        let bpp = channels.bytes_per_pixel();
        let (r, g, b) = packed_rgb_offsets(channels);
        for width in [0usize, 1, 2, 7, 15, 16, 17, 31, 32, 33, 47, 95] {
            let prev: Vec<u8> = (0..width * bpp)
                .map(|index| ((index * 23 + width * 7 + bpp * 11) & 0xff) as u8)
                .collect();
            let current: Vec<u8> = (0..width * bpp)
                .map(|index| ((index * 41 + width * 3 + bpp * 17) & 0xff) as u8)
                .collect();
            let expected = prev
                .chunks_exact(bpp)
                .zip(current.chunks_exact(bpp))
                .map(|(prev, current)| {
                    let prev_luma = packed_luma_rgb(prev[r], prev[g], prev[b]);
                    let current_luma = packed_luma_rgb(current[r], current[g], current[b]);
                    current_luma.abs_diff(prev_luma)
                })
                .collect::<Vec<u8>>();
            let mut dst = vec![0u8; width];
            assert!(pixels::test_neon::abs_diff_packed_luma_row(
                channels, width, &prev, &current, &mut dst
            ));
            assert_eq!(dst, expected, "channels {channels:?}, width {width}");
        }
    }
}

#[test]
fn abs_diff_packed_luma_pair_row_matches_scalar_oracle_for_layout_pairs() {
    for prev_channels in [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ] {
        for current_channels in [
            PackedChannels::Rgb,
            PackedChannels::Bgr,
            PackedChannels::Rgba,
            PackedChannels::Bgra,
        ] {
            let prev_bpp = prev_channels.bytes_per_pixel();
            let current_bpp = current_channels.bytes_per_pixel();
            let prev_offsets = packed_rgb_offsets(prev_channels);
            let current_offsets = packed_rgb_offsets(current_channels);
            for width in 0usize..96 {
                let prev: Vec<u8> = (0..width * prev_bpp)
                    .map(|index| ((index * 19 + width * 11 + prev_bpp * 7) & 0xff) as u8)
                    .collect();
                let current: Vec<u8> = (0..width * current_bpp)
                    .map(|index| ((index * 31 + width * 5 + current_bpp * 13) & 0xff) as u8)
                    .collect();
                let expected = prev
                    .chunks_exact(prev_bpp)
                    .zip(current.chunks_exact(current_bpp))
                    .map(|(prev, current)| {
                        let prev_luma = packed_luma_fast(prev, prev_offsets);
                        let current_luma = packed_luma_fast(current, current_offsets);
                        current_luma.abs_diff(prev_luma)
                    })
                    .collect::<Vec<u8>>();
                let mut dst = vec![0xAA; width + 3];
                abs_diff_packed_luma_pair_row(
                    prev_channels,
                    current_channels,
                    width,
                    &prev,
                    &current,
                    &mut dst,
                );
                assert_eq!(
                    &dst[..width],
                    expected.as_slice(),
                    "prev {prev_channels:?}, current {current_channels:?}, width {width}"
                );
                assert_eq!(&dst[width..], &[0xAA; 3], "tail was modified");
            }
        }
    }
}

#[test]
fn grayscale_arithmetic_packed_luma_pair_row_matches_scalar_oracle_for_layout_pairs() {
    for lhs_channels in [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ] {
        for rhs_channels in [
            PackedChannels::Rgb,
            PackedChannels::Bgr,
            PackedChannels::Rgba,
            PackedChannels::Bgra,
        ] {
            let lhs_bpp = lhs_channels.bytes_per_pixel();
            let rhs_bpp = rhs_channels.bytes_per_pixel();
            let lhs_offsets = packed_rgb_offsets(lhs_channels);
            let rhs_offsets = packed_rgb_offsets(rhs_channels);
            for width in 0usize..96 {
                let lhs: Vec<u8> = (0..width * lhs_bpp)
                    .map(|index| ((index * 13 + width * 19 + lhs_bpp * 29) & 0xff) as u8)
                    .collect();
                let rhs: Vec<u8> = (0..width * rhs_bpp)
                    .map(|index| ((index * 17 + width * 23 + rhs_bpp * 31) & 0xff) as u8)
                    .collect();
                for mode in [
                    GrayscaleArithmeticMode::AbsDiff,
                    GrayscaleArithmeticMode::SaturatingAdd,
                    GrayscaleArithmeticMode::SaturatingSubtract,
                    GrayscaleArithmeticMode::Min,
                    GrayscaleArithmeticMode::Max,
                ] {
                    for threshold in [None, Some(0), Some(1), Some(127), Some(255)] {
                        let expected = lhs
                            .chunks_exact(lhs_bpp)
                            .zip(rhs.chunks_exact(rhs_bpp))
                            .map(|(lhs, rhs)| {
                                let lhs = packed_luma_fast(lhs, lhs_offsets);
                                let rhs = packed_luma_fast(rhs, rhs_offsets);
                                let value = match mode {
                                    GrayscaleArithmeticMode::AbsDiff => lhs.abs_diff(rhs),
                                    GrayscaleArithmeticMode::SaturatingAdd => {
                                        lhs.saturating_add(rhs)
                                    }
                                    GrayscaleArithmeticMode::SaturatingSubtract => {
                                        lhs.saturating_sub(rhs)
                                    }
                                    GrayscaleArithmeticMode::Min => lhs.min(rhs),
                                    GrayscaleArithmeticMode::Max => lhs.max(rhs),
                                };
                                match threshold {
                                    Some(threshold) => 0u8.wrapping_sub((value >= threshold) as u8),
                                    None => value,
                                }
                            })
                            .collect::<Vec<u8>>();
                        let mut dst = vec![0xAA; width + 3];
                        grayscale_arithmetic_packed_luma_pair_row(
                            mode,
                            threshold,
                            lhs_channels,
                            rhs_channels,
                            width,
                            &lhs,
                            &rhs,
                            &mut dst,
                        );
                        assert_eq!(
                            &dst[..width],
                            expected.as_slice(),
                            "lhs {lhs_channels:?}, rhs {rhs_channels:?}, width {width}, mode {mode:?}, threshold {threshold:?}"
                        );
                        assert_eq!(&dst[width..], &[0xAA; 3], "tail was modified");
                    }
                }
            }
        }
    }
}

#[test]
fn grayscale_arithmetic_packed_luma_ignores_row_padding_and_preserves_dst_guard() {
    const WIDTH: usize = 17;
    for lhs_channels in [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ] {
        for rhs_channels in [
            PackedChannels::Rgb,
            PackedChannels::Bgr,
            PackedChannels::Rgba,
            PackedChannels::Bgra,
        ] {
            let lhs_bpp = lhs_channels.bytes_per_pixel();
            let rhs_bpp = rhs_channels.bytes_per_pixel();
            let lhs_offsets = packed_rgb_offsets(lhs_channels);
            let rhs_offsets = packed_rgb_offsets(rhs_channels);
            let lhs: Vec<u8> = (0..WIDTH * lhs_bpp + 11)
                .map(|index| ((index * 43 + lhs_bpp * 7 + 3) & 0xff) as u8)
                .collect();
            let rhs: Vec<u8> = (0..WIDTH * rhs_bpp + 13)
                .map(|index| ((index * 61 + rhs_bpp * 11 + 5) & 0xff) as u8)
                .collect();
            for mode in [
                GrayscaleArithmeticMode::AbsDiff,
                GrayscaleArithmeticMode::SaturatingAdd,
                GrayscaleArithmeticMode::SaturatingSubtract,
                GrayscaleArithmeticMode::Min,
                GrayscaleArithmeticMode::Max,
            ] {
                for threshold in [None, Some(127u8)] {
                    let mut dst = vec![0xA5; WIDTH + 9];
                    grayscale_arithmetic_packed_luma_pair_row(
                        mode,
                        threshold,
                        lhs_channels,
                        rhs_channels,
                        WIDTH,
                        &lhs,
                        &rhs,
                        &mut dst,
                    );
                    for x in 0..WIDTH {
                        let lhs_offset = x * lhs_bpp;
                        let rhs_offset = x * rhs_bpp;
                        let lhs_luma =
                            packed_luma_fast(&lhs[lhs_offset..lhs_offset + lhs_bpp], lhs_offsets);
                        let rhs_luma =
                            packed_luma_fast(&rhs[rhs_offset..rhs_offset + rhs_bpp], rhs_offsets);
                        let value = match mode {
                            GrayscaleArithmeticMode::AbsDiff => lhs_luma.abs_diff(rhs_luma),
                            GrayscaleArithmeticMode::SaturatingAdd => {
                                lhs_luma.saturating_add(rhs_luma)
                            }
                            GrayscaleArithmeticMode::SaturatingSubtract => {
                                lhs_luma.saturating_sub(rhs_luma)
                            }
                            GrayscaleArithmeticMode::Min => lhs_luma.min(rhs_luma),
                            GrayscaleArithmeticMode::Max => lhs_luma.max(rhs_luma),
                        };
                        let expected = threshold.map_or(value, |threshold| {
                            0u8.wrapping_sub((value >= threshold) as u8)
                        });
                        assert_eq!(
                            dst[x], expected,
                            "lhs {lhs_channels:?}, rhs {rhs_channels:?}, mode {mode:?}, threshold {threshold:?}, x {x}"
                        );
                    }
                    assert!(dst[WIDTH..].iter().all(|value| *value == 0xA5));
                }
            }
        }
    }
}

#[test]
fn sum_abs_diff_packed_luma_pair_row_matches_scalar_oracle_for_layout_pairs() {
    for prev_channels in [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ] {
        for current_channels in [
            PackedChannels::Rgb,
            PackedChannels::Bgr,
            PackedChannels::Rgba,
            PackedChannels::Bgra,
        ] {
            let prev_bpp = prev_channels.bytes_per_pixel();
            let current_bpp = current_channels.bytes_per_pixel();
            let prev_offsets = packed_rgb_offsets(prev_channels);
            let current_offsets = packed_rgb_offsets(current_channels);
            for width in 0usize..96 {
                let prev: Vec<u8> = (0..width * prev_bpp)
                    .map(|index| ((index * 23 + width * 17 + prev_bpp * 3) & 0xff) as u8)
                    .collect();
                let current: Vec<u8> = (0..width * current_bpp)
                    .map(|index| ((index * 37 + width * 7 + current_bpp * 5) & 0xff) as u8)
                    .collect();
                let expected = prev
                    .chunks_exact(prev_bpp)
                    .zip(current.chunks_exact(current_bpp))
                    .map(|(prev, current)| {
                        let prev_luma = packed_luma_fast(prev, prev_offsets);
                        let current_luma = packed_luma_fast(current, current_offsets);
                        u64::from(current_luma.abs_diff(prev_luma))
                    })
                    .sum::<u64>();
                assert_eq!(
                    sum_abs_diff_packed_luma_pair_row(
                        prev_channels,
                        current_channels,
                        width,
                        &prev,
                        &current,
                    ),
                    expected,
                    "prev {prev_channels:?}, current {current_channels:?}, width {width}"
                );
            }
        }
    }
}

#[test]
fn sum_abs_diff_luma_strided_row_matches_scalar_oracle_for_tail_widths() {
    for width in 0..65usize {
        let prev: Vec<u8> = (0..width * 2 + 3)
            .map(|i| (i.wrapping_mul(31).wrapping_add(7) & 0xff) as u8)
            .collect();
        let current: Vec<u8> = (0..width * 2 + 5)
            .map(|i| (i.wrapping_mul(17).wrapping_add(251) & 0xff) as u8)
            .collect();
        let expected = (0..width)
            .map(|x| u64::from(current[x * 2].abs_diff(prev[x * 2])))
            .sum::<u64>();
        assert_eq!(
            sum_abs_diff_luma_strided_row(2, width, &prev, &current),
            expected,
            "width {width}"
        );
    }
}

#[test]
fn sum_abs_diff_luma_strided_row_matches_scalar_oracle_for_odd_strides() {
    for width in [0usize, 1, 5, 16, 29, 48, 65] {
        for stride in [1usize, 3, 5, 7] {
            let len = width.saturating_mul(stride).saturating_add(stride + 5);
            let prev: Vec<u8> = (0..len)
                .map(|i| (i.wrapping_mul(31).wrapping_add(width * 3 + stride) & 0xff) as u8)
                .collect();
            let current: Vec<u8> = (0..len)
                .map(|i| (i.wrapping_mul(17).wrapping_add(width * 7 + stride * 11) & 0xff) as u8)
                .collect();
            let expected = (0..width)
                .map(|x| u64::from(current[x * stride].abs_diff(prev[x * stride])))
                .sum::<u64>();
            assert_eq!(
                sum_abs_diff_luma_strided_row(stride, width, &prev, &current),
                expected,
                "width {width}, stride {stride}"
            );
        }
    }
}

#[test]
fn combine_binary_mask_row_matches_scalar_oracle_for_tail_widths() {
    for len in 0usize..=96 {
        let lhs: Vec<u8> = (0..len)
            .map(|index| [0, 1, 2, 17, 127, 128, 254, 255][(index * 5 + len) % 8])
            .collect();
        let rhs: Vec<u8> = (0..len)
            .map(|index| [255, 0, 3, 64, 0, 200, 1][(index * 3 + len * 2) % 7])
            .collect();
        for mode in [
            BinaryMaskCombineMode::And,
            BinaryMaskCombineMode::Or,
            BinaryMaskCombineMode::Xor,
            BinaryMaskCombineMode::Subtract,
            BinaryMaskCombineMode::Replace,
        ] {
            let mut dst = vec![17u8; lhs.len()];
            combine_binary_mask_row(mode, &lhs, &rhs, &mut dst);
            let expected: Vec<u8> = lhs
                .iter()
                .zip(rhs.iter())
                .map(|(lhs, rhs)| {
                    let lhs_on = *lhs != 0;
                    let rhs_on = *rhs != 0;
                    let on = match mode {
                        BinaryMaskCombineMode::And => lhs_on && rhs_on,
                        BinaryMaskCombineMode::Or => lhs_on || rhs_on,
                        BinaryMaskCombineMode::Xor => lhs_on ^ rhs_on,
                        BinaryMaskCombineMode::Subtract => lhs_on && !rhs_on,
                        BinaryMaskCombineMode::Replace => lhs_on,
                    };
                    0u8.wrapping_sub(on as u8)
                })
                .collect();
            assert_eq!(dst, expected, "len {len}, mode {mode:?}");
        }
    }
}

#[test]
fn combine_binary_mask_row_normalizes_all_input_byte_pairs() {
    let lhs: Vec<u8> = (u8::MIN..=u8::MAX)
        .flat_map(|lhs| std::iter::repeat_n(lhs, 256))
        .collect();
    let rhs: Vec<u8> = (u8::MIN..=u8::MAX)
        .cycle()
        .take(usize::from(u16::MAX) + 1)
        .collect();

    for mode in [
        BinaryMaskCombineMode::And,
        BinaryMaskCombineMode::Or,
        BinaryMaskCombineMode::Xor,
        BinaryMaskCombineMode::Subtract,
    ] {
        let mut dst = vec![17u8; lhs.len()];
        combine_binary_mask_row(mode, &lhs, &rhs, &mut dst);
        for (index, ((lhs, rhs), actual)) in lhs.iter().zip(&rhs).zip(&dst).enumerate() {
            let lhs_on = *lhs != 0;
            let rhs_on = *rhs != 0;
            let expected_on = match mode {
                BinaryMaskCombineMode::And => lhs_on && rhs_on,
                BinaryMaskCombineMode::Or => lhs_on || rhs_on,
                BinaryMaskCombineMode::Xor => lhs_on ^ rhs_on,
                BinaryMaskCombineMode::Subtract => lhs_on && !rhs_on,
                BinaryMaskCombineMode::Replace => unreachable!("Replace is not a binary op"),
            };
            assert_eq!(
                *actual,
                0u8.wrapping_sub(expected_on as u8),
                "index {index}, lhs {lhs}, rhs {rhs}, mode {mode:?}"
            );
        }
    }
}

#[test]
fn combine_binary_mask_row_preserves_tail_guards_for_widths_zero_through_seventeen() {
    const GUARD: u8 = 0x5a;
    let lhs: Vec<u8> = (0usize..17)
        .map(|index| [0, 1, 2, 17, 63, 127, 128, 200, 254, 255][(index * 7 + 3) % 10])
        .collect();
    let rhs: Vec<u8> = (0usize..17)
        .map(|index| [255, 0, 3, 64, 129, 0, 201, 1, 33][(index * 5 + 1) % 9])
        .collect();

    for width in 0usize..=17 {
        for mode in [
            BinaryMaskCombineMode::And,
            BinaryMaskCombineMode::Or,
            BinaryMaskCombineMode::Xor,
            BinaryMaskCombineMode::Subtract,
        ] {
            let mut dst = [GUARD; 20];
            combine_binary_mask_row(mode, &lhs[..width], &rhs[..width], &mut dst);
            for x in 0..width {
                let lhs_on = lhs[x] != 0;
                let rhs_on = rhs[x] != 0;
                let expected_on = match mode {
                    BinaryMaskCombineMode::And => lhs_on && rhs_on,
                    BinaryMaskCombineMode::Or => lhs_on || rhs_on,
                    BinaryMaskCombineMode::Xor => lhs_on ^ rhs_on,
                    BinaryMaskCombineMode::Subtract => lhs_on && !rhs_on,
                    BinaryMaskCombineMode::Replace => unreachable!("Replace is not a binary op"),
                };
                assert_eq!(
                    dst[x],
                    0u8.wrapping_sub(expected_on as u8),
                    "width {width}, x {x}, mode {mode:?}"
                );
            }
            assert_eq!(&dst[width..], &[GUARD; 20][width..]);
        }
    }
}

#[test]
fn binary_morphology_3x3_inner_row_matches_scalar_oracle_for_tail_widths() {
    for len in [3usize, 7, 16, 17, 18, 31, 32, 33, 49] {
        let prev: Vec<u8> = (0..len)
            .map(|index| if (index * 17 + 5) % 11 == 0 { 3 } else { 0 })
            .collect();
        let curr: Vec<u8> = (0..len)
            .map(|index| if (index * 13 + 7) % 5 == 0 { 128 } else { 0 })
            .collect();
        let next: Vec<u8> = (0..len)
            .map(|index| if (index * 19 + 3) % 7 == 0 { 255 } else { 0 })
            .collect();
        for mode in [
            BinaryMorphology3x3Mode::Dilate,
            BinaryMorphology3x3Mode::Erode,
            BinaryMorphology3x3Mode::Gradient,
        ] {
            let mut dst = vec![17u8; len];
            binary_morphology_3x3_inner_row(mode, &prev, &curr, &next, &mut dst);
            let mut expected = vec![17u8; len];
            for x in 1..len - 1 {
                let dilated = prev[x - 1] != 0
                    || prev[x] != 0
                    || prev[x + 1] != 0
                    || curr[x - 1] != 0
                    || curr[x] != 0
                    || curr[x + 1] != 0
                    || next[x - 1] != 0
                    || next[x] != 0
                    || next[x + 1] != 0;
                let eroded = prev[x - 1] != 0
                    && prev[x] != 0
                    && prev[x + 1] != 0
                    && curr[x - 1] != 0
                    && curr[x] != 0
                    && curr[x + 1] != 0
                    && next[x - 1] != 0
                    && next[x] != 0
                    && next[x + 1] != 0;
                expected[x] = match mode {
                    BinaryMorphology3x3Mode::Dilate => 0u8.wrapping_sub(dilated as u8),
                    BinaryMorphology3x3Mode::Erode => 0u8.wrapping_sub(eroded as u8),
                    BinaryMorphology3x3Mode::Gradient => {
                        0u8.wrapping_sub((dilated && !eroded) as u8)
                    }
                };
            }
            assert_eq!(dst, expected, "len {len}, mode {mode:?}");
        }
    }
}

#[test]
fn grayscale_morphology_3x3_inner_row_matches_scalar_oracle_for_tail_widths() {
    for len in 0usize..=65 {
        let prev: Vec<u8> = (0..len)
            .map(|index| ((index * 17 + 5) & 0xff) as u8)
            .collect();
        let curr: Vec<u8> = (0..len)
            .map(|index| ((index * 13 + 7) & 0xff) as u8)
            .collect();
        let next: Vec<u8> = (0..len)
            .map(|index| ((index * 19 + 3) & 0xff) as u8)
            .collect();
        for mode in [
            GrayscaleMorphology3x3Mode::Max,
            GrayscaleMorphology3x3Mode::Min,
            GrayscaleMorphology3x3Mode::Gradient,
        ] {
            let mut dst = vec![17u8; len];
            grayscale_morphology_3x3_inner_row(mode, &prev, &curr, &next, &mut dst);
            let mut expected = vec![17u8; len];
            if len >= 3 {
                for x in 1..len - 1 {
                    let values = [
                        prev[x - 1],
                        prev[x],
                        prev[x + 1],
                        curr[x - 1],
                        curr[x],
                        curr[x + 1],
                        next[x - 1],
                        next[x],
                        next[x + 1],
                    ];
                    let min_value = values.iter().copied().min().expect("min");
                    let max_value = values.iter().copied().max().expect("max");
                    expected[x] = match mode {
                        GrayscaleMorphology3x3Mode::Max => max_value,
                        GrayscaleMorphology3x3Mode::Min => min_value,
                        GrayscaleMorphology3x3Mode::Gradient => max_value.saturating_sub(min_value),
                    };
                }
            }
            assert_eq!(dst, expected, "len {len}, mode {mode:?}");
        }
    }
}

#[test]
fn grayscale_morphology_3x3_inner_row_exhausts_binary_neighborhoods() {
    for bits in 0u16..512 {
        let mut values = [0u8; 9];
        for (index, value) in values.iter_mut().enumerate() {
            *value = if bits & (1 << index) == 0 { 0 } else { 255 };
        }
        let prev = [values[0], values[1], values[2]];
        let curr = [values[3], values[4], values[5]];
        let next = [values[6], values[7], values[8]];
        for (mode, expected) in [
            (
                GrayscaleMorphology3x3Mode::Min,
                if bits == 0x1ff { 255 } else { 0 },
            ),
            (
                GrayscaleMorphology3x3Mode::Max,
                if bits == 0 { 0 } else { 255 },
            ),
            (
                GrayscaleMorphology3x3Mode::Gradient,
                if bits == 0 || bits == 0x1ff { 0 } else { 255 },
            ),
        ] {
            let mut dst = [0x5a; 3];
            grayscale_morphology_3x3_inner_row(mode, &prev, &curr, &next, &mut dst);
            assert_eq!(
                dst,
                [0x5a, expected, 0x5a],
                "bits {bits:#05x}, mode {mode:?}"
            );
        }
    }
}

#[test]
fn grayscale_morphology_3x3_inner_row_uses_shortest_prefix_and_preserves_guards() {
    let prev = [9, 11, 7, 19, 3, 17, 13];
    let curr = [5, 23, 2, 29, 31, 4, 37, 0, 0];
    let next = [41, 6, 43, 8, 47, 10, 53, 0];
    for mode in [
        GrayscaleMorphology3x3Mode::Max,
        GrayscaleMorphology3x3Mode::Min,
        GrayscaleMorphology3x3Mode::Gradient,
    ] {
        let mut dst = [0xa5; 10];
        grayscale_morphology_3x3_inner_row(mode, &prev, &curr, &next, &mut dst);
        let mut expected = [0xa5; 10];
        for x in 1..prev.len() - 1 {
            let values = [
                prev[x - 1],
                prev[x],
                prev[x + 1],
                curr[x - 1],
                curr[x],
                curr[x + 1],
                next[x - 1],
                next[x],
                next[x + 1],
            ];
            let min_value = values.iter().copied().min().expect("min");
            let max_value = values.iter().copied().max().expect("max");
            expected[x] = match mode {
                GrayscaleMorphology3x3Mode::Max => max_value,
                GrayscaleMorphology3x3Mode::Min => min_value,
                GrayscaleMorphology3x3Mode::Gradient => max_value.saturating_sub(min_value),
            };
        }
        assert_eq!(dst, expected, "mode {mode:?}");
    }
}
