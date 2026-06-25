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
