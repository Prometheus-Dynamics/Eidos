use super::*;

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
#[test]
fn neon_frame_rows_match_scalar_oracles_across_fixture_shapes() {
    if !crate::neon_ready() {
        return;
    }
    fn fixture(name: &str, width: usize, salt: usize) -> Vec<u8> {
        match name {
            "flat" => vec![(salt as u8).wrapping_mul(17).wrapping_add(29); width],
            "gradient" => (0..width)
                .map(|x| ((x * 255 / width.max(1)) as u8).wrapping_add(salt as u8))
                .collect(),
            "sparse" => (0..width)
                .map(|x| {
                    if (x + salt).is_multiple_of(23) {
                        255
                    } else {
                        0
                    }
                })
                .collect(),
            "dense" => (0..width)
                .map(|x| {
                    if (x + salt).is_multiple_of(19) {
                        0
                    } else {
                        255
                    }
                })
                .collect(),
            "equal_rows" => vec![127; width],
            "random" => (0..width)
                .scan(
                    (salt as u32)
                        .wrapping_mul(747_796_405)
                        .wrapping_add(2_891_336_453),
                    |state, _| {
                        *state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                        Some((*state >> 24) as u8)
                    },
                )
                .collect(),
            "camera_frame" => (0..width)
                .map(|x| {
                    let gradient = (x * 173 / width.max(1)) as u8;
                    let texture = (((x * 37 + salt * 11) ^ (x / 7 * 19)) & 0x3f) as u8;
                    gradient.saturating_add(texture)
                })
                .collect(),
            _ => unreachable!("known fixture"),
        }
    }

    for fixture_name in [
        "flat",
        "gradient",
        "sparse",
        "dense",
        "equal_rows",
        "random",
        "camera_frame",
    ] {
        for width in [0usize, 1, 2, 7, 15, 16, 17, 31, 32, 33, 65, 1920] {
            let lhs = fixture(fixture_name, width, 3);
            let rhs = fixture(fixture_name, width, 11);

            let mut abs_diff = vec![0xA5; width];
            let start =
                crate::pixels::test_neon::abs_diff_u8_row(&lhs, &rhs, &mut abs_diff[..width]);
            for x in start..width {
                abs_diff[x] = lhs[x].abs_diff(rhs[x]);
            }
            let expected_abs_diff: Vec<u8> = lhs
                .iter()
                .zip(rhs.iter())
                .map(|(a, b)| a.abs_diff(*b))
                .collect();
            assert_eq!(
                abs_diff, expected_abs_diff,
                "{fixture_name} absdiff width {width}"
            );

            let mut threshold = vec![0xA5; width];
            assert!(crate::pixels::test_neon::threshold_luma_native_row(
                127,
                &lhs,
                &mut threshold
            ));
            let expected_threshold: Vec<u8> = lhs
                .iter()
                .map(|value| 0u8.wrapping_sub((*value >= 127) as u8))
                .collect();
            assert_eq!(
                threshold, expected_threshold,
                "{fixture_name} threshold width {width}"
            );

            let mut combined = vec![0xA5; width];
            assert!(crate::pixels::test_neon::combine_binary_mask_row(
                BinaryMaskCombineMode::And,
                &threshold,
                &expected_threshold,
                &mut combined,
            ));
            assert_eq!(
                combined, expected_threshold,
                "{fixture_name} combine width {width}"
            );

            let mut packed = vec![0u8; width * 4];
            for (x, pixel) in packed.chunks_exact_mut(4).enumerate() {
                pixel[0] = lhs[x];
                pixel[1] = rhs[x];
                pixel[2] = lhs[x].wrapping_add(rhs[x] / 2);
                pixel[3] = 255u8.wrapping_sub((x & 0xff) as u8);
            }
            let mut luma = vec![0xA5; width];
            assert!(crate::pixels::test_neon::packed_luma_row(
                PackedChannels::Rgba,
                width,
                &packed,
                &mut luma,
            ));
            let expected_luma: Vec<u8> = packed
                .chunks_exact(4)
                .map(|pixel| packed_luma_rgb(pixel[0], pixel[1], pixel[2]))
                .collect();
            assert_eq!(
                luma, expected_luma,
                "{fixture_name} packed luma width {width}"
            );
        }
    }
}

#[test]
fn downscale_2x2_u8_row_matches_scalar_oracle_for_tail_widths() {
    crate::accel::conform_scalar_and_neon(&["eidos.frame.color_downscale_rows"], || {
        for width in [1usize, 2, 7, 15, 16, 17, 31, 32, 33] {
            let row0: Vec<u8> = (0..width * 2)
                .map(|index| ((index * 17 + 9) & 0xff) as u8)
                .collect();
            let row1: Vec<u8> = (0..width * 2)
                .map(|index| ((index * 31 + 13) & 0xff) as u8)
                .collect();
            let mut dst = vec![0u8; width];
            downscale_2x2_u8_row(&row0, &row1, &mut dst);
            let expected: Vec<u8> = (0..width)
                .map(|x| {
                    let offset = x * 2;
                    let sum = u16::from(row0[offset])
                        + u16::from(row0[offset + 1])
                        + u16::from(row1[offset])
                        + u16::from(row1[offset + 1]);
                    (sum >> 2) as u8
                })
                .collect();
            assert_eq!(dst, expected, "width {width}");
        }
    });
}

#[test]
fn range_mask_rows_match_expected_values_for_tail_widths() {
    for width in [0usize, 1, 2, 7, 16, 17, 31] {
        let src: Vec<u8> = (0..width + 5)
            .map(|index| ((index * 17 + 11) & 0xff) as u8)
            .collect();
        let mut dst = vec![0xAA; width + 3];
        let copied = range_mask_u8_row(40, 160, width, &src, &mut dst).expect("range mask");
        assert_eq!(copied, width);
        for x in 0..width {
            assert_eq!(
                dst[x],
                if (40..=160).contains(&src[x]) { 255 } else { 0 },
                "width {width}, x {x}"
            );
        }
        assert!(dst[width..].iter().all(|value| *value == 0xAA));

        let strided_src: Vec<u8> = (0..width * 2 + 4)
            .map(|index| ((index * 19 + 7) & 0xff) as u8)
            .collect();
        let mut strided_dst = vec![0xBB; width + 3];
        let copied = range_mask_strided_u8_row(30, 140, 2, width, &strided_src, &mut strided_dst)
            .expect("strided range mask");
        assert_eq!(copied, width);
        for x in 0..width {
            let value = strided_src[x * 2];
            assert_eq!(
                strided_dst[x],
                if (30..=140).contains(&value) { 255 } else { 0 },
                "strided width {width}, x {x}"
            );
        }
        assert!(strided_dst[width..].iter().all(|value| *value == 0xBB));
    }
}

#[test]
fn absdiff_row_matches_scalar_oracle_for_tail_widths() {
    for width in [0usize, 1, 2, 7, 16, 17, 31] {
        let lhs: Vec<u8> = (0..width + 5)
            .map(|index| ((index * 37 + 19) & 0xff) as u8)
            .collect();
        let rhs: Vec<u8> = (0..width + 5)
            .map(|index| ((index * 53 + 7) & 0xff) as u8)
            .collect();
        let mut dst = vec![0xAA; width + 3];

        let copied = abs_diff_u8_row(width, &lhs, &rhs, &mut dst).expect("absdiff");
        assert_eq!(copied, width);
        for x in 0..width {
            assert_eq!(
                dst[x],
                lhs[x].abs_diff(rhs[x]),
                "absdiff width {width}, x {x}"
            );
        }
        assert!(dst[width..].iter().all(|value| *value == 0xAA));
    }
}

#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
#[test]
fn x86_absdiff_prefix_matches_scalar_oracle_for_tail_widths() {
    fn assert_binary_x86(
        name: &str,
        x86: fn(&[u8], &[u8], &mut [u8]) -> usize,
        scalar: fn(u8, u8) -> u8,
    ) {
        for width in [0usize, 1, 2, 7, 15, 16, 17, 31, 32, 33, 47] {
            let lhs: Vec<u8> = (0..width + 9)
                .map(|index| ((index * 37 + 19) & 0xff) as u8)
                .collect();
            let rhs: Vec<u8> = (0..width + 9)
                .map(|index| ((index * 53 + 7) & 0xff) as u8)
                .collect();
            let mut dst = vec![0xA5; width + 5];

            let start = x86(&lhs[..width], &rhs[..width], &mut dst[..width]);
            assert_eq!(start, width & !15, "{name} width {width}");
            for x in 0..start {
                assert_eq!(
                    dst[x],
                    scalar(lhs[x], rhs[x]),
                    "{name} width {width}, x {x}"
                );
            }
            assert!(
                dst[start..].iter().all(|value| *value == 0xA5),
                "{name} tail changed for width {width}"
            );
        }
    }

    assert_binary_x86(
        "absdiff",
        crate::pixels::test_x86::abs_diff_u8_row,
        u8::abs_diff,
    );
}

#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
#[test]
fn x86_range_mask_prefix_matches_scalar_oracle_for_tail_widths() {
    for width in [0usize, 1, 2, 7, 15, 16, 17, 31, 32, 33, 47] {
        let src: Vec<u8> = (0..width + 9)
            .map(|index| ((index * 29 + 11) & 0xff) as u8)
            .collect();

        let mut range_dst = vec![0xA6; width + 5];
        let start = crate::pixels::test_x86::range_mask_u8_row(
            40,
            180,
            &src[..width],
            &mut range_dst[..width],
        );
        assert_eq!(start, width & !15, "range width {width}");
        for x in 0..start {
            assert_eq!(
                range_dst[x],
                if (40..=180).contains(&src[x]) { 255 } else { 0 },
                "range x {x}"
            );
        }
        assert!(range_dst[start..].iter().all(|value| *value == 0xA6));
    }
}
