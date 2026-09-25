use super::*;

#[test]
fn min_max_rows_match_expected_values_for_tail_widths() {
    for width in [0usize, 1, 2, 7, 16, 17, 31] {
        let src: Vec<u8> = (0..width + 5)
            .map(|index| ((index * 37 + 19) & 0xff) as u8)
            .collect();
        let expected = if width == 0 {
            None
        } else {
            let visible = &src[..width];
            Some((
                *visible.iter().min().expect("min"),
                *visible.iter().max().expect("max"),
            ))
        };
        assert_eq!(min_max_u8_row(width, &src).expect("min/max"), expected);

        let mut strided = vec![0xAA; width * 3 + 5];
        for x in 0..width {
            strided[x * 3] = src[x];
        }
        assert_eq!(
            min_max_strided_u8_row(3, width, &strided).expect("strided min/max"),
            expected
        );
    }
}

#[test]
fn pack_unpack_rows_match_expected_values_for_tail_widths() {
    for width in [0usize, 1, 2, 7, 16, 17, 31] {
        let src_u8: Vec<u8> = (0..width + 5)
            .map(|index| ((index * 29 + 3) & 0xff) as u8)
            .collect();
        let mut u16_dst = vec![0xDEAD; width + 3];
        let copied = unpack_u8_to_u16_row(width, &src_u8, &mut u16_dst).expect("u16 unpack");
        assert_eq!(copied, width);
        for x in 0..width {
            assert_eq!(u16_dst[x], u16::from(src_u8[x]));
        }
        assert!(u16_dst[width..].iter().all(|value| *value == 0xDEAD));

        let mut i16_dst = vec![-1234; width + 3];
        let copied = unpack_u8_to_i16_row(width, &src_u8, &mut i16_dst).expect("i16 unpack");
        assert_eq!(copied, width);
        for x in 0..width {
            assert_eq!(i16_dst[x], i16::from(src_u8[x]));
        }
        assert!(i16_dst[width..].iter().all(|value| *value == -1234));

        let src_u16: Vec<u16> = (0..width + 5)
            .map(|index| ((index * 97 + 11) & 0x1ff) as u16)
            .collect();
        let mut packed_u16 = vec![0xAA; width + 3];
        let copied =
            pack_u16_to_u8_saturating_row(width, &src_u16, &mut packed_u16).expect("u16 pack");
        assert_eq!(copied, width);
        for x in 0..width {
            assert_eq!(packed_u16[x], src_u16[x].min(255) as u8);
        }
        assert!(packed_u16[width..].iter().all(|value| *value == 0xAA));

        let src_i16: Vec<i16> = (0..width + 5)
            .map(|index| ((index as i16 * 79) - 120) & 0x1ff)
            .collect();
        let mut packed_i16 = vec![0xBB; width + 3];
        let copied =
            pack_i16_to_u8_saturating_row(width, &src_i16, &mut packed_i16).expect("i16 pack");
        assert_eq!(copied, width);
        for x in 0..width {
            assert_eq!(packed_i16[x], src_i16[x].clamp(0, 255) as u8);
        }
        assert!(packed_i16[width..].iter().all(|value| *value == 0xBB));
    }
}

#[test]
fn binary_mask_bit_rows_match_lsb_first_oracle_for_tail_widths() {
    for width in [0usize, 1, 2, 7, 8, 9, 15, 16, 17, 31, 32, 33] {
        let byte_len = binary_mask_bit_row_len(width).expect("bit row len");
        let src: Vec<u8> = (0..width)
            .map(|x| if x % 3 == 0 || x % 7 == 4 { 255 } else { 0 })
            .collect();
        let mut packed = vec![0xA5; byte_len + 2];
        let written = pack_binary_mask_bits_row(width, &src, &mut packed).expect("pack bits");
        assert_eq!(written, byte_len, "written width {width}");

        let mut expected = vec![0u8; byte_len];
        for (x, value) in src.iter().copied().enumerate() {
            if value != 0 {
                expected[x >> 3] |= 1 << (x & 7);
            }
        }
        assert_eq!(&packed[..byte_len], expected, "packed width {width}");
        assert!(
            packed[byte_len..].iter().all(|value| *value == 0xA5),
            "pack touched tail width {width}"
        );

        let mut unpacked = vec![0xCC; width + 3];
        let unpacked_len =
            unpack_binary_mask_bits_row(width, &packed, &mut unpacked).expect("unpack bits");
        assert_eq!(unpacked_len, width, "unpacked width {width}");
        assert_eq!(&unpacked[..width], src, "unpacked width {width}");
        assert!(
            unpacked[width..].iter().all(|value| *value == 0xCC),
            "unpack touched tail width {width}"
        );
    }
}

#[test]
fn binary_mask_word_rows_match_nonzero_lsb_first_oracle_at_word_boundaries() {
    const WIDTHS: [usize; 18] = [
        0, 1, 2, 7, 8, 9, 15, 16, 17, 31, 32, 33, 63, 64, 65, 127, 128, 129,
    ];

    for width in WIDTHS {
        let word_len = binary_mask_word_row_len(width).expect("word row len");
        let src: Vec<u8> = (0..width)
            .map(|x| [0, 1, 2, 3, 17, 127, 128, 254, 255][(x * 5 + width) % 9])
            .collect();
        let mut packed = vec![0xA5A5_A5A5_A5A5_A5A5; word_len + 2];
        let written = pack_binary_mask_words_row(width, &src, &mut packed).expect("pack words");
        assert_eq!(written, word_len, "written width {width}");

        let mut expected = vec![0u64; word_len];
        for (x, value) in src.iter().copied().enumerate() {
            if value != 0 {
                expected[x >> 6] |= 1u64 << (x & 63);
            }
        }
        assert_eq!(&packed[..word_len], expected, "packed width {width}");
        assert!(
            packed[word_len..]
                .iter()
                .all(|value| *value == 0xA5A5_A5A5_A5A5_A5A5),
            "pack touched tail width {width}"
        );

        let mut unpacked = vec![0xCC; width + 3];
        let unpacked_len =
            unpack_binary_mask_words_row(width, &packed, &mut unpacked).expect("unpack words");
        assert_eq!(unpacked_len, width, "unpacked width {width}");
        let canonical: Vec<u8> = src
            .iter()
            .map(|value| if *value == 0 { 0 } else { 255 })
            .collect();
        assert_eq!(&unpacked[..width], canonical, "unpacked width {width}");
        assert!(
            unpacked[width..].iter().all(|value| *value == 0xCC),
            "unpack touched tail width {width}"
        );
    }

    assert!(binary_mask_word_row_len(usize::MAX).is_err());
    assert!(pack_binary_mask_words_row(65, &[0; 64], &mut [0; 2]).is_err());
    assert!(pack_binary_mask_words_row(65, &[0; 65], &mut [0; 1]).is_err());
    assert!(unpack_binary_mask_words_row(65, &[0; 1], &mut [0; 65]).is_err());
    assert!(unpack_binary_mask_words_row(65, &[0; 2], &mut [0; 64]).is_err());
}

#[test]
fn binary_mask_word_rows_preserve_uniform_fast_paths_and_partial_words() {
    for width in [1usize, 7, 8, 63, 64, 65, 127, 128, 129] {
        let words = binary_mask_word_row_len(width).expect("word count");
        let tail_bits = width & 63;
        let tail_mask = if tail_bits == 0 {
            u64::MAX
        } else {
            (1u64 << tail_bits) - 1
        };
        for source_value in [0u8, 255] {
            let source = vec![source_value; width];
            let mut packed = vec![0xDEAD_BEEF_DEAD_BEEF; words];
            pack_binary_mask_words_row(width, &source, &mut packed).expect("uniform pack");
            let expected_word = if source_value == 0 { 0 } else { u64::MAX };
            for (index, word) in packed.iter().copied().enumerate() {
                let expected = if index + 1 == words {
                    expected_word & tail_mask
                } else {
                    expected_word
                };
                assert_eq!(word, expected, "width={width} value={source_value}");
            }

            let mut unpacked = vec![0xA5; width + 5];
            unpack_binary_mask_words_row(width, &packed, &mut unpacked).expect("uniform unpack");
            assert_eq!(&unpacked[..width], source);
            assert!(unpacked[width..].iter().all(|value| *value == 0xA5));
        }
    }
}

#[test]
fn prefix_sum_rows_match_exclusive_oracle_for_tail_widths() {
    for width in [0usize, 1, 2, 7, 8, 9, 15, 16, 17, 31, 32, 33] {
        let src: Vec<u8> = (0..width)
            .map(|x| ((x * 23 + width * 7 + 5) & 0xff) as u8)
            .collect();

        let mut sums = vec![0xDEAD_BEEF; width + 4];
        let total = prefix_sum_u8_row(width, &src, &mut sums).expect("prefix sum");
        let mut expected_sum = 0u32;
        assert_eq!(sums[0], 0, "sentinel width {width}");
        for x in 0..width {
            expected_sum += u32::from(src[x]);
            assert_eq!(sums[x + 1], expected_sum, "prefix width {width}, x {x}");
        }
        assert_eq!(total, expected_sum, "total width {width}");
        assert!(
            sums[width + 1..].iter().all(|value| *value == 0xDEAD_BEEF),
            "prefix touched tail width {width}"
        );

        let mut square_sums = vec![0xCAFE_BABE; width + 4];
        sums.fill(0xDEAD_BEEF);
        let (total, square_total) =
            prefix_sum_u8_square_row(width, &src, &mut sums, &mut square_sums)
                .expect("square prefix sum");
        let mut expected_square_sum = 0u64;
        expected_sum = 0;
        assert_eq!(sums[0], 0, "square sentinel width {width}");
        assert_eq!(square_sums[0], 0, "square-sum sentinel width {width}");
        for x in 0..width {
            let value = u32::from(src[x]);
            expected_sum += value;
            expected_square_sum += u64::from(value * value);
            assert_eq!(
                sums[x + 1],
                expected_sum,
                "square prefix width {width}, x {x}"
            );
            assert_eq!(
                square_sums[x + 1],
                expected_square_sum,
                "square prefix width {width}, x {x}"
            );
        }
        assert_eq!(total, expected_sum, "square total width {width}");
        assert_eq!(
            square_total, expected_square_sum,
            "square total width {width}"
        );
        assert!(
            sums[width + 1..].iter().all(|value| *value == 0xDEAD_BEEF),
            "square prefix touched sum tail width {width}"
        );
        assert!(
            square_sums[width + 1..]
                .iter()
                .all(|value| *value == 0xCAFE_BABE),
            "square prefix touched squared tail width {width}"
        );
    }
}

#[test]
fn sliding_window_sum_rows_match_truncated_edge_oracle_for_tail_widths() {
    for width in [0usize, 1, 2, 7, 8, 9, 15, 16, 17, 31, 32, 33] {
        let sums: Vec<u32> = (0..width)
            .map(|x| ((x * 31 + width * 11 + 7) & 0x3ff) as u32)
            .collect();
        let squared_sums: Vec<u64> = sums
            .iter()
            .map(|value| u64::from(*value) * u64::from(*value))
            .collect();

        for radius in [0usize, 1, 3, 8, 64] {
            let mut sum_dst = vec![0xDEAD_BEEF; width + 3];
            let written = sliding_window_sum_u32_row(width, radius, &sums, &mut sum_dst)
                .expect("sliding sum");
            assert_eq!(written, width, "written width {width}, radius {radius}");

            let mut pair_sum_dst = vec![0xDEAD_BEEF; width + 3];
            let mut pair_square_dst = vec![0xCAFE_BABE; width + 3];
            let pair_written = sliding_window_sum_u32_u64_row(
                width,
                radius,
                &sums,
                &squared_sums,
                &mut pair_sum_dst,
                &mut pair_square_dst,
            )
            .expect("sliding pair sum");
            assert_eq!(
                pair_written, width,
                "pair written width {width}, radius {radius}"
            );

            for x in 0..width {
                let x_min = x.saturating_sub(radius);
                let x_max = x.saturating_add(radius).min(width - 1);
                let expected_sum: u32 = sums[x_min..=x_max].iter().copied().sum();
                let expected_square_sum: u64 = squared_sums[x_min..=x_max].iter().copied().sum();
                assert_eq!(
                    sum_dst[x], expected_sum,
                    "sum width {width}, radius {radius}, x {x}"
                );
                assert_eq!(
                    pair_sum_dst[x], expected_sum,
                    "pair sum width {width}, radius {radius}, x {x}"
                );
                assert_eq!(
                    pair_square_dst[x], expected_square_sum,
                    "pair square width {width}, radius {radius}, x {x}"
                );
            }
            assert!(
                sum_dst[width..].iter().all(|value| *value == 0xDEAD_BEEF),
                "sum touched tail width {width}, radius {radius}"
            );
            assert!(
                pair_sum_dst[width..]
                    .iter()
                    .all(|value| *value == 0xDEAD_BEEF),
                "pair sum touched tail width {width}, radius {radius}"
            );
            assert!(
                pair_square_dst[width..]
                    .iter()
                    .all(|value| *value == 0xCAFE_BABE),
                "pair square touched tail width {width}, radius {radius}"
            );
        }
    }
}

#[test]
fn mask_highlight_replace_packed_row_matches_scalar_oracle_for_tail_widths() {
    for channels in [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ] {
        let bpp = channels.bytes_per_pixel();
        let width = 17;
        let mut row: Vec<u8> = (0..width * bpp)
            .map(|index| ((index * 23 + 5) & 0xff) as u8)
            .collect();
        let mask: Vec<u8> = (0..width)
            .map(|index| if index % 3 == 0 { 255 } else { 0 })
            .collect();
        let mut expected = row.clone();
        let (r_index, g_index, b_index) = packed_rgb_offsets(channels);
        for (x, mask) in mask.iter().copied().enumerate() {
            if mask != 0 {
                let offset = x * bpp;
                expected[offset + r_index] = 11;
                expected[offset + g_index] = 97;
                expected[offset + b_index] = 203;
            }
        }
        assert!(mask_highlight_replace_packed_row(
            channels, width, &mask, &mut row, 11, 97, 203
        ));
        assert_eq!(row, expected, "channels {channels:?}");
    }
}

#[test]
fn mask_highlight_rows_match_nonbinary_oracles_at_mask_word_and_pixel_tails() {
    const MASK_VALUES: &[u8] = &[0, 1, 2, 17, 127, 128, 254, 255];
    const COLORS: &[(u8, u8, u8)] = &[(255, 0, 0), (0, 255, 254), (11, 97, 203)];

    for channels in [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ] {
        let bpp = channels.bytes_per_pixel();
        let (r_index, g_index, b_index) = packed_rgb_offsets(channels);
        for width in 0usize..=129 {
            for mask_pattern in 0..3usize {
                let mask: Vec<u8> = (0..width + 7)
                    .map(|x| match mask_pattern {
                        0 => 0,
                        1 => 255,
                        _ => MASK_VALUES[(x * 5 + width) % MASK_VALUES.len()],
                    })
                    .collect();
                let mut source = vec![0xA5; width * bpp + bpp * 3 + 1];
                for (index, value) in source[..width * bpp].iter_mut().enumerate() {
                    *value = ((index * 37 + width * 11 + 3) & 0xff) as u8;
                }

                for &(r, g, b) in COLORS {
                    for mode in 0..3usize {
                        let mut row = source.clone();
                        let mut expected = source.clone();
                        for x in 0..width {
                            if mask[x] == 0 {
                                continue;
                            }
                            let offset = x * bpp;
                            match mode {
                                0 => {
                                    expected[offset + r_index] = r;
                                    expected[offset + g_index] = g;
                                    expected[offset + b_index] = b;
                                }
                                1 => {
                                    expected[offset + r_index] = ((u16::from(
                                        expected[offset + r_index],
                                    ) + u16::from(r))
                                        / 2)
                                        as u8;
                                    expected[offset + g_index] = ((u16::from(
                                        expected[offset + g_index],
                                    ) + u16::from(g))
                                        / 2)
                                        as u8;
                                    expected[offset + b_index] = ((u16::from(
                                        expected[offset + b_index],
                                    ) + u16::from(b))
                                        / 2)
                                        as u8;
                                }
                                2 => {
                                    expected[offset + r_index] =
                                        expected[offset + r_index].saturating_add(r);
                                    expected[offset + g_index] =
                                        expected[offset + g_index].saturating_add(g);
                                    expected[offset + b_index] =
                                        expected[offset + b_index].saturating_add(b);
                                }
                                _ => unreachable!(),
                            }
                        }

                        let supported = match mode {
                            0 => mask_highlight_replace_packed_row(
                                channels, width, &mask, &mut row, r, g, b,
                            ),
                            1 => mask_highlight_average_packed_row(
                                channels, width, &mask, &mut row, r, g, b,
                            ),
                            2 => mask_highlight_additive_packed_row(
                                channels, width, &mask, &mut row, r, g, b,
                            ),
                            _ => unreachable!(),
                        };
                        assert!(supported);
                        assert_eq!(
                            row, expected,
                            "channels={channels:?}, width={width}, mask={mask_pattern}, mode={mode}, color=({r},{g},{b})"
                        );

                        let plan = match mode {
                            0 => MaskHighlightPackedRowPlan::replace(channels, width, r, g, b),
                            1 => MaskHighlightPackedRowPlan::average(channels, width, r, g, b),
                            2 => MaskHighlightPackedRowPlan::additive(channels, width, r, g, b),
                            _ => unreachable!(),
                        };
                        let mut planned = source.clone();
                        plan.apply(&mask, &mut planned);
                        assert_eq!(
                            planned, expected,
                            "prepared channels={channels:?}, width={width}, mask={mask_pattern}, mode={mode}, color=({r},{g},{b})"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn mask_highlight_plans_cover_every_activity_word_and_nonzero_lane_value() {
    const WIDTH: usize = 8;
    const MASK_PREFIX: usize = 3;
    const MASK_SUFFIX: usize = 5;
    const ROW_PREFIX: usize = 5;
    const ROW_SUFFIX: usize = 7;
    const COLOR: (u8, u8, u8) = (11, 97, 203);

    for channels in [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ] {
        for mode in 0..3usize {
            for active_bits in 0u16..=u8::MAX as u16 {
                let mut mask = vec![0xD7; MASK_PREFIX + WIDTH + MASK_SUFFIX];
                for lane in 0..WIDTH {
                    mask[MASK_PREFIX + lane] = if active_bits & (1 << lane) == 0 {
                        0
                    } else {
                        ((lane * 37 + usize::from(active_bits) * 11) % 255 + 1) as u8
                    };
                }
                assert_highlight_plan_guarded_case(
                    channels,
                    mode,
                    WIDTH,
                    &mask,
                    MASK_PREFIX..MASK_PREFIX + WIDTH,
                    ROW_PREFIX,
                    ROW_SUFFIX,
                    COLOR,
                    format_args!("active_bits={active_bits:#04x}"),
                );
            }

            for lane in 0..WIDTH {
                for active in 1..=u8::MAX {
                    let mut mask = vec![0xD7; MASK_PREFIX + WIDTH + MASK_SUFFIX];
                    mask[MASK_PREFIX + lane] = active;
                    assert_highlight_plan_guarded_case(
                        channels,
                        mode,
                        WIDTH,
                        &mask,
                        MASK_PREFIX..MASK_PREFIX + WIDTH,
                        ROW_PREFIX,
                        ROW_SUFFIX,
                        COLOR,
                        format_args!("lane={lane}, active={active}"),
                    );
                }
            }
        }
    }
}

#[test]
fn mask_highlight_plans_clamp_to_shortest_input_and_preserve_guards() {
    const WIDTH: usize = 19;
    const MASK_PREFIX: usize = 3;
    const MASK_SUFFIX: usize = 5;
    const ROW_PREFIX: usize = 5;
    const ROW_SUFFIX: usize = 7;
    const COLOR: (u8, u8, u8) = (239, 71, 193);

    for channels in [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ] {
        let bpp = channels.bytes_per_pixel();
        for mode in 0..3usize {
            for (mask_len, row_len) in [(11usize, WIDTH * bpp), (WIDTH, 13usize * bpp + (bpp - 1))]
            {
                let mut mask = vec![0xD7; MASK_PREFIX + mask_len + MASK_SUFFIX];
                for x in 0..mask_len {
                    mask[MASK_PREFIX + x] = if x % 4 == 1 {
                        0
                    } else {
                        ((x * 43 + 1) % 255 + 1) as u8
                    };
                }
                let mask_before = mask.clone();
                let mut row = vec![0xA5; ROW_PREFIX + row_len + ROW_SUFFIX];
                for (index, value) in row[ROW_PREFIX..ROW_PREFIX + row_len].iter_mut().enumerate() {
                    *value = ((index * 29 + mode * 17 + bpp) & 0xff) as u8;
                }
                let mut expected = row.clone();
                apply_highlight_test_oracle(
                    channels,
                    mode,
                    &mask[MASK_PREFIX..MASK_PREFIX + mask_len],
                    &mut expected[ROW_PREFIX..ROW_PREFIX + row_len],
                    COLOR,
                );

                highlight_test_plan(channels, mode, WIDTH, COLOR).apply(
                    &mask[MASK_PREFIX..MASK_PREFIX + mask_len],
                    &mut row[ROW_PREFIX..ROW_PREFIX + row_len],
                );

                assert_eq!(mask, mask_before);
                assert_eq!(
                    row, expected,
                    "channels={channels:?}, mode={mode}, mask_len={mask_len}, row_len={row_len}"
                );
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn assert_highlight_plan_guarded_case(
    channels: PackedChannels,
    mode: usize,
    width: usize,
    mask: &[u8],
    mask_range: core::ops::Range<usize>,
    row_prefix: usize,
    row_suffix: usize,
    color: (u8, u8, u8),
    context: impl core::fmt::Display,
) {
    let mask_before = mask.to_vec();
    let bpp = channels.bytes_per_pixel();
    let row_len = width * bpp;
    let mut row = vec![0xA5; row_prefix + row_len + row_suffix];
    for (index, value) in row[row_prefix..row_prefix + row_len].iter_mut().enumerate() {
        *value = ((index * 37 + mode * 19 + bpp * 7) & 0xff) as u8;
    }
    let mut expected = row.clone();
    apply_highlight_test_oracle(
        channels,
        mode,
        &mask[mask_range.clone()],
        &mut expected[row_prefix..row_prefix + row_len],
        color,
    );

    highlight_test_plan(channels, mode, width, color).apply(
        &mask[mask_range],
        &mut row[row_prefix..row_prefix + row_len],
    );

    assert_eq!(mask, mask_before);
    assert_eq!(
        row, expected,
        "channels={channels:?}, mode={mode}, {context}"
    );
}

fn highlight_test_plan(
    channels: PackedChannels,
    mode: usize,
    width: usize,
    (r, g, b): (u8, u8, u8),
) -> MaskHighlightPackedRowPlan {
    match mode {
        0 => MaskHighlightPackedRowPlan::replace(channels, width, r, g, b),
        1 => MaskHighlightPackedRowPlan::average(channels, width, r, g, b),
        2 => MaskHighlightPackedRowPlan::additive(channels, width, r, g, b),
        _ => unreachable!(),
    }
}

fn apply_highlight_test_oracle(
    channels: PackedChannels,
    mode: usize,
    mask: &[u8],
    row: &mut [u8],
    (r, g, b): (u8, u8, u8),
) {
    let bpp = channels.bytes_per_pixel();
    let (r_index, g_index, b_index) = packed_rgb_offsets(channels);
    for (active, pixel) in mask.iter().copied().zip(row.chunks_exact_mut(bpp)) {
        if active == 0 {
            continue;
        }
        match mode {
            0 => {
                pixel[r_index] = r;
                pixel[g_index] = g;
                pixel[b_index] = b;
            }
            1 => {
                pixel[r_index] = ((u16::from(pixel[r_index]) + u16::from(r)) / 2) as u8;
                pixel[g_index] = ((u16::from(pixel[g_index]) + u16::from(g)) / 2) as u8;
                pixel[b_index] = ((u16::from(pixel[b_index]) + u16::from(b)) / 2) as u8;
            }
            2 => {
                pixel[r_index] = pixel[r_index].saturating_add(r);
                pixel[g_index] = pixel[g_index].saturating_add(g);
                pixel[b_index] = pixel[b_index].saturating_add(b);
            }
            _ => unreachable!(),
        }
    }
}
