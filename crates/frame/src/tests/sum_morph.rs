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
    let lhs: Vec<u8> = (0..39).map(|index| [0, 1, 17, 255][index % 4]).collect();
    let rhs: Vec<u8> = (0..39).map(|index| [0, 255, 3][index % 3]).collect();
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
        assert_eq!(dst, expected, "mode {mode:?}");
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
    for len in [3usize, 7, 16, 17, 18, 31, 32, 33, 49] {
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
            assert_eq!(dst, expected, "len {len}, mode {mode:?}");
        }
    }
}
