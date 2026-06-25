#![cfg(all(feature = "neon", target_arch = "aarch64"))]

use super::*;

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[test]
fn neon_fill_and_luma_stride_rows_match_scalar_oracles_for_tail_widths() {
    for width in [0usize, 1, 2, 3, 7, 15, 16, 17, 31, 32, 33, 47] {
        let mut row = vec![0xA5; width + 5];
        let start = crate::pixels::test_neon::fill_u8_row(width, &mut row, 0x5A);
        assert_eq!(start, width & !15, "fill u8 width {width}");
        assert!(row[..start].iter().all(|value| *value == 0x5A));
        assert!(row[start..].iter().all(|value| *value == 0xA5));

        let mut packed = vec![0xA6; width * 4 + 20];
        let start = crate::pixels::test_neon::fill_packed4_row(
            width,
            &mut packed,
            [0xDE, 0xAD, 0xBE, 0xEF],
        );
        assert_eq!(start, width & !3, "fill packed4 width {width}");
        for x in 0..start {
            assert_eq!(
                &packed[x * 4..x * 4 + 4],
                &[0xDE, 0xAD, 0xBE, 0xEF],
                "packed4 x {x}"
            );
        }
        assert!(packed[start * 4..].iter().all(|value| *value == 0xA6));

        let src: Vec<u8> = (0..width * 2 + 32)
            .map(|index| ((index * 23 + 17) & 0xff) as u8)
            .collect();
        let mut luma = vec![0xA7; width + 5];
        assert!(crate::pixels::test_neon::luma_strided_row(
            2,
            width,
            &src,
            &mut luma[..width]
        ));
        for x in 0..width {
            assert_eq!(luma[x], src[x * 2], "luma stride2 x {x}");
        }
        assert!(luma[width..].iter().all(|value| *value == 0xA7));

        let mut threshold = vec![0xA8; width + 5];
        assert!(crate::pixels::test_neon::threshold_luma_strided_row(
            127,
            2,
            width,
            &src,
            &mut threshold[..width]
        ));
        for x in 0..width {
            assert_eq!(
                threshold[x],
                if src[x * 2] >= 127 { 255 } else { 0 },
                "threshold stride2 x {x}"
            );
        }
        assert!(threshold[width..].iter().all(|value| *value == 0xA8));

        let mut unsupported = vec![0u8; width];
        assert!(!crate::pixels::test_neon::luma_strided_row(
            3,
            width,
            &src,
            &mut unsupported
        ));
        assert!(!crate::pixels::test_neon::threshold_luma_strided_row(
            127,
            3,
            width,
            &src,
            &mut unsupported
        ));

        let mask: Vec<u8> = (0..width + 9)
            .map(|index| if index % 5 == 0 { 0 } else { 255 })
            .collect();
        let mut sparse_dst: Vec<u8> = (0..width + 9)
            .map(|index| ((index * 13 + 5) & 0xff) as u8)
            .collect();
        let mut expected = sparse_dst.clone();
        let mut expected_changed = 0u32;
        for x in 0..width {
            if mask[x] != 0 {
                expected[x] = 0x7C;
                expected_changed += 1;
            }
        }
        assert_eq!(
            crate::pixels::test_neon::sparse_apply_mask_row(
                &mask[..width],
                &mut sparse_dst[..width],
                0x7C,
            ),
            Some(expected_changed),
            "sparse apply count width {width}"
        );
        assert_eq!(sparse_dst, expected, "sparse apply width {width}");
    }
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[test]
fn neon_native_threshold_and_mask_rows_match_scalar_oracles_for_tail_widths() {
    for width in [0usize, 1, 2, 7, 15, 16, 17, 31, 32, 33, 47, 63, 64, 65] {
        let lhs: Vec<u8> = (0..width + 9)
            .map(|index| ((index * 37 + 19) & 0xff) as u8)
            .collect();
        let rhs: Vec<u8> = (0..width + 9)
            .map(|index| ((index * 53 + 7) & 0xff) as u8)
            .collect();

        for level in [0u8, 1, 127, 128, 255] {
            let mut dst = vec![0xA5; width + 5];
            assert!(crate::pixels::test_neon::threshold_luma_native_row(
                level,
                &lhs[..width],
                &mut dst[..width],
            ));
            let mut expected = vec![0xA5; width + 5];
            for x in 0..width {
                expected[x] = 0u8.wrapping_sub((lhs[x] >= level) as u8);
            }
            assert_eq!(dst, expected, "threshold width {width}, level {level}");
        }

        for mode in [
            BinaryMaskCombineMode::And,
            BinaryMaskCombineMode::Or,
            BinaryMaskCombineMode::Xor,
            BinaryMaskCombineMode::Subtract,
            BinaryMaskCombineMode::Replace,
        ] {
            let mut dst = vec![0xA6; width + 5];
            assert!(crate::pixels::test_neon::combine_binary_mask_row(
                mode,
                &lhs[..width],
                &rhs[..width],
                &mut dst[..width],
            ));
            let mut expected = vec![0xA6; width + 5];
            for x in 0..width {
                let lhs_on = lhs[x] != 0;
                let rhs_on = rhs[x] != 0;
                let on = match mode {
                    BinaryMaskCombineMode::And => lhs_on && rhs_on,
                    BinaryMaskCombineMode::Or => lhs_on || rhs_on,
                    BinaryMaskCombineMode::Xor => lhs_on ^ rhs_on,
                    BinaryMaskCombineMode::Subtract => lhs_on && !rhs_on,
                    BinaryMaskCombineMode::Replace => lhs_on,
                };
                expected[x] = 0u8.wrapping_sub(on as u8);
            }
            assert_eq!(dst, expected, "combine width {width}, mode {mode:?}");
        }

        let mut inverted = lhs.clone();
        assert!(crate::pixels::test_neon::invert_mask_row(
            &mut inverted[..width]
        ));
        for x in 0..width {
            assert_eq!(inverted[x], 255u8.saturating_sub(lhs[x]), "invert x {x}");
        }
        assert_eq!(&inverted[width..], &lhs[width..]);

        for min_gradient in [0u8, 1, 64, 127, 255] {
            let mut gated = lhs.clone();
            let start = crate::pixels::test_neon::gate_mask_by_threshold_row(
                &mut gated[..width],
                &rhs[..width],
                min_gradient,
            );
            assert_eq!(start, width & !15, "gate prefix width {width}");
            for x in 0..start {
                let expected = if rhs[x] >= min_gradient { lhs[x] } else { 0 };
                assert_eq!(
                    gated[x], expected,
                    "gate width {width}, min_gradient {min_gradient}, x {x}"
                );
            }
            assert_eq!(&gated[start..], &lhs[start..]);
        }
    }
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[test]
fn neon_in_place_byte_update_rows_match_scalar_oracles_for_tail_widths() {
    for width in [0usize, 1, 2, 7, 15, 16, 17, 31, 32, 33, 47] {
        let mut row: Vec<u8> = (0..width + 9)
            .map(|index| ((index * 31 + 23) & 0xff) as u8)
            .collect();
        let original = row.clone();
        let start = crate::pixels::test_neon::saturating_sub_constant_u8_row(&mut row[..width], 37);
        assert_eq!(start, width & !15, "sub constant width {width}");
        for x in 0..start {
            assert_eq!(row[x], original[x].saturating_sub(37), "sub x {x}");
        }
        assert_eq!(&row[start..], &original[start..]);

        let mask: Vec<u8> = (0..width + 9)
            .map(|index| if index % 3 == 0 { 0 } else { 255 })
            .collect();
        let mut trail: Vec<u8> = (0..width + 9)
            .map(|index| ((index * 17 + 41) & 0xff) as u8)
            .collect();
        let original = trail.clone();
        let start = crate::pixels::test_neon::masked_saturating_add_else_sub_u8_row(
            &mask[..width],
            &mut trail[..width],
            19,
            11,
        );
        assert_eq!(start, width & !15, "masked update width {width}");
        for x in 0..start {
            let expected = if mask[x] != 0 {
                original[x].saturating_add(19)
            } else {
                original[x].saturating_sub(11)
            };
            assert_eq!(trail[x], expected, "masked update x {x}");
        }
        assert_eq!(&trail[start..], &original[start..]);
    }
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[test]
fn neon_sum_abs_diff_rows_match_scalar_oracles_for_tail_widths() {
    for width in [0usize, 1, 2, 7, 15, 16, 17, 31, 32, 33, 47, 63, 64, 65] {
        let prev: Vec<u8> = (0..width * 2 + 17)
            .map(|index| ((index * 31 + 13) & 0xff) as u8)
            .collect();
        let current: Vec<u8> = (0..width * 2 + 17)
            .map(|index| ((index * 47 + 29) & 0xff) as u8)
            .collect();

        let expected_native: u64 = prev[..width]
            .iter()
            .zip(current[..width].iter())
            .map(|(prev, current)| u64::from(current.abs_diff(*prev)))
            .sum();
        assert_eq!(
            crate::pixels::test_neon::sum_abs_diff_native_row(&prev[..width], &current[..width]),
            Some(expected_native),
            "native sad width {width}"
        );

        let expected_strided: u64 = (0..width)
            .map(|x| u64::from(current[x * 2].abs_diff(prev[x * 2])))
            .sum();
        assert_eq!(
            crate::pixels::test_neon::sum_abs_diff_luma_strided_row(2, width, &prev, &current),
            Some(expected_strided),
            "strided sad width {width}"
        );
        assert_eq!(
            crate::pixels::test_neon::sum_abs_diff_luma_strided_row(3, width, &prev, &current),
            None,
            "unsupported stride width {width}"
        );
    }
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[test]
fn neon_binary_morphology_row_matches_scalar_oracles_for_tail_widths() {
    for len in [3usize, 7, 15, 16, 17, 31, 32, 33, 49, 63, 64, 65] {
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
            assert!(crate::pixels::test_neon::binary_morphology_3x3_inner_row(
                mode, &prev, &curr, &next, &mut dst
            ));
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

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[test]
fn neon_difference_luma_native_mask_row_matches_scalar_oracles_for_tail_widths() {
    for width in [0usize, 1, 2, 7, 15, 16, 17, 31, 32, 33, 47, 63, 64, 65] {
        let prev: Vec<u8> = (0..width + 9)
            .map(|index| ((index * 31 + 13) & 0xff) as u8)
            .collect();
        let current: Vec<u8> = (0..width + 9)
            .map(|index| ((index * 47 + 29) & 0xff) as u8)
            .collect();
        for mode in [
            LumaDifferenceMode::Absolute,
            LumaDifferenceMode::CurrentBrighter,
            LumaDifferenceMode::CurrentDarker,
        ] {
            for threshold in [0u8, 17, 128, 255] {
                let mut dst = vec![0xA5; width + 5];
                assert!(crate::pixels::test_neon::difference_luma_native_mask_row(
                    mode,
                    threshold,
                    &prev[..width],
                    &current[..width],
                    &mut dst[..width],
                ));
                let mut expected = vec![0xA5; width + 5];
                for x in 0..width {
                    let delta = match mode {
                        LumaDifferenceMode::Absolute => current[x].abs_diff(prev[x]),
                        LumaDifferenceMode::CurrentBrighter => current[x].saturating_sub(prev[x]),
                        LumaDifferenceMode::CurrentDarker => prev[x].saturating_sub(current[x]),
                    };
                    expected[x] = 0u8.wrapping_sub((delta > threshold) as u8);
                }
                assert_eq!(
                    dst, expected,
                    "width {width}, mode {mode:?}, threshold {threshold}"
                );
            }
        }
    }
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[test]
fn neon_horizontal_3tap_luma_rows_match_scalar_oracles_for_tail_widths() {
    for width in [1usize, 2, 3, 7, 15, 16, 17, 31, 32, 33, 45, 63, 64, 65] {
        let data: Vec<u8> = (0..width)
            .map(|index| ((index * 19 + 37) & 0xff) as u8)
            .collect();
        let mut out_u16 = vec![u16::MAX; width];
        let mut out_u32 = vec![u32::MAX; width];
        assert!(crate::pixels::test_neon::horizontal_3tap_luma_row_u16(
            &data,
            &mut out_u16,
        ));
        assert!(crate::pixels::test_neon::horizontal_3tap_luma_row_u32(
            &data,
            &mut out_u32,
        ));
        let mut expected = vec![0u32; width];
        expected[0] = 3 * u32::from(data[0]) + u32::from(data[width.min(2) - 1]);
        for x in 1..width.saturating_sub(1) {
            expected[x] = u32::from(data[x - 1]) + 2 * u32::from(data[x]) + u32::from(data[x + 1]);
        }
        if width > 1 {
            expected[width - 1] = u32::from(data[width - 2]) + 3 * u32::from(data[width - 1]);
        }
        assert_eq!(
            out_u16,
            expected
                .iter()
                .map(|value| *value as u16)
                .collect::<Vec<_>>(),
            "u16 width {width}"
        );
        assert_eq!(out_u32, expected, "u32 width {width}");
    }
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[test]
fn neon_downscale_2x2_u8_row_matches_scalar_oracles_for_tail_widths() {
    for width in [1usize, 2, 7, 15, 16, 17, 31, 32, 33, 47, 63, 64, 65] {
        let row0: Vec<u8> = (0..width * 2)
            .map(|index| ((index * 17 + 9) & 0xff) as u8)
            .collect();
        let row1: Vec<u8> = (0..width * 2)
            .map(|index| ((index * 31 + 13) & 0xff) as u8)
            .collect();
        let mut dst = vec![0xA5; width + 5];
        assert!(crate::pixels::test_neon::downscale_2x2_u8_row(
            &row0,
            &row1,
            &mut dst[..width],
        ));
        let mut expected = vec![0xA5; width + 5];
        for x in 0..width {
            let offset = x * 2;
            let sum = u16::from(row0[offset])
                + u16::from(row0[offset + 1])
                + u16::from(row1[offset])
                + u16::from(row1[offset + 1]);
            expected[x] = (sum >> 2) as u8;
        }
        assert_eq!(dst, expected, "width {width}");
    }
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[test]
fn neon_grayscale_arithmetic_native_row_matches_scalar_oracles_for_tail_widths() {
    let modes = [
        GrayscaleArithmeticMode::AbsDiff,
        GrayscaleArithmeticMode::SaturatingAdd,
        GrayscaleArithmeticMode::SaturatingSubtract,
        GrayscaleArithmeticMode::Min,
        GrayscaleArithmeticMode::Max,
    ];
    let thresholds = [None, Some(1u8), Some(32u8), Some(128u8), Some(255u8)];

    for width in [0usize, 1, 2, 7, 15, 16, 17, 31, 32, 33, 47, 63, 64, 65] {
        let lhs: Vec<u8> = (0..width + 9)
            .map(|index| ((index * 37 + 19) & 0xff) as u8)
            .collect();
        let rhs: Vec<u8> = (0..width + 9)
            .map(|index| ((index * 53 + 7) & 0xff) as u8)
            .collect();
        for mode in modes {
            for threshold in thresholds {
                let mut dst = vec![0xA5; width + 5];
                assert!(crate::pixels::test_neon::grayscale_arithmetic_native_row(
                    mode,
                    threshold,
                    &lhs[..width],
                    &rhs[..width],
                    &mut dst[..width],
                ));
                let mut expected = vec![0xA5; width + 5];
                for x in 0..width {
                    let value = match mode {
                        GrayscaleArithmeticMode::AbsDiff => lhs[x].abs_diff(rhs[x]),
                        GrayscaleArithmeticMode::SaturatingAdd => lhs[x].saturating_add(rhs[x]),
                        GrayscaleArithmeticMode::SaturatingSubtract => {
                            lhs[x].saturating_sub(rhs[x])
                        }
                        GrayscaleArithmeticMode::Min => lhs[x].min(rhs[x]),
                        GrayscaleArithmeticMode::Max => lhs[x].max(rhs[x]),
                    };
                    expected[x] = match threshold {
                        Some(threshold) => 0u8.wrapping_sub((value >= threshold) as u8),
                        None => value,
                    };
                }
                assert_eq!(
                    dst, expected,
                    "width {width}, mode {mode:?}, threshold {threshold:?}"
                );
            }
        }
    }
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[test]
fn neon_grayscale_arithmetic_strided_row_matches_scalar_oracles_for_tail_widths() {
    let modes = [
        GrayscaleArithmeticMode::AbsDiff,
        GrayscaleArithmeticMode::SaturatingAdd,
        GrayscaleArithmeticMode::SaturatingSubtract,
        GrayscaleArithmeticMode::Min,
        GrayscaleArithmeticMode::Max,
    ];
    let thresholds = [None, Some(1u8), Some(32u8), Some(128u8), Some(255u8)];

    for width in [0usize, 1, 2, 7, 15, 16, 17, 31, 32, 33, 47, 63, 64, 65] {
        let lhs: Vec<u8> = (0..width * 2 + 18)
            .map(|index| ((index * 37 + 19) & 0xff) as u8)
            .collect();
        let rhs: Vec<u8> = (0..width * 2 + 18)
            .map(|index| ((index * 53 + 7) & 0xff) as u8)
            .collect();
        for mode in modes {
            for threshold in thresholds {
                let mut dst = vec![0xA5; width + 5];
                assert!(crate::pixels::test_neon::grayscale_arithmetic_strided_row(
                    mode,
                    threshold,
                    2,
                    width,
                    &lhs,
                    &rhs,
                    &mut dst[..width],
                ));
                let mut expected = vec![0xA5; width + 5];
                for x in 0..width {
                    let offset = x * 2;
                    let value = match mode {
                        GrayscaleArithmeticMode::AbsDiff => lhs[offset].abs_diff(rhs[offset]),
                        GrayscaleArithmeticMode::SaturatingAdd => {
                            lhs[offset].saturating_add(rhs[offset])
                        }
                        GrayscaleArithmeticMode::SaturatingSubtract => {
                            lhs[offset].saturating_sub(rhs[offset])
                        }
                        GrayscaleArithmeticMode::Min => lhs[offset].min(rhs[offset]),
                        GrayscaleArithmeticMode::Max => lhs[offset].max(rhs[offset]),
                    };
                    expected[x] = match threshold {
                        Some(threshold) => 0u8.wrapping_sub((value >= threshold) as u8),
                        None => value,
                    };
                }
                assert_eq!(
                    dst, expected,
                    "width {width}, mode {mode:?}, threshold {threshold:?}"
                );
            }
        }

        let mut unsupported = vec![0u8; width];
        assert!(!crate::pixels::test_neon::grayscale_arithmetic_strided_row(
            GrayscaleArithmeticMode::AbsDiff,
            None,
            3,
            width,
            &lhs,
            &rhs,
            &mut unsupported,
        ));
    }
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[test]
fn neon_byte_math_prefixes_match_scalar_oracles_for_tail_widths() {
    fn assert_binary_neon(
        name: &str,
        neon: fn(&[u8], &[u8], &mut [u8]) -> usize,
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

            let start = neon(&lhs[..width], &rhs[..width], &mut dst[..width]);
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

    assert_binary_neon(
        "absdiff",
        crate::pixels::test_neon::abs_diff_u8_row,
        u8::abs_diff,
    );
    assert_binary_neon(
        "saturating_add",
        crate::pixels::test_neon::saturating_add_u8_row,
        u8::saturating_add,
    );
    assert_binary_neon(
        "saturating_sub",
        crate::pixels::test_neon::saturating_sub_u8_row,
        u8::saturating_sub,
    );
    assert_binary_neon("min", crate::pixels::test_neon::min_u8_row, u8::min);
    assert_binary_neon("max", crate::pixels::test_neon::max_u8_row, u8::max);
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[test]
fn neon_unary_and_compare_prefixes_match_scalar_oracles_for_tail_widths() {
    for width in [0usize, 1, 2, 7, 15, 16, 17, 31, 32, 33, 47] {
        let src: Vec<u8> = (0..width + 9)
            .map(|index| ((index * 29 + 11) & 0xff) as u8)
            .collect();

        let mut clamp_dst = vec![0xA5; width + 5];
        let start =
            crate::pixels::test_neon::clamp_u8_row(40, 180, &src[..width], &mut clamp_dst[..width]);
        assert_eq!(start, width & !15, "clamp width {width}");
        for x in 0..start {
            assert_eq!(clamp_dst[x], src[x].clamp(40, 180), "clamp x {x}");
        }
        assert!(clamp_dst[start..].iter().all(|value| *value == 0xA5));

        let mut range_dst = vec![0xA6; width + 5];
        let start = crate::pixels::test_neon::range_mask_u8_row(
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

        let mut equal_dst = vec![0xA7; width + 5];
        let start = crate::pixels::test_neon::equal_mask_u8_row(
            127,
            &src[..width],
            &mut equal_dst[..width],
        );
        assert_eq!(start, width & !15, "equal width {width}");
        for x in 0..start {
            assert_eq!(
                equal_dst[x],
                if src[x] == 127 { 255 } else { 0 },
                "equal x {x}"
            );
        }
        assert!(equal_dst[start..].iter().all(|value| *value == 0xA7));

        let mut greater_dst = vec![0xA8; width + 5];
        let start = crate::pixels::test_neon::greater_than_mask_u8_row(
            127,
            &src[..width],
            &mut greater_dst[..width],
        );
        assert_eq!(start, width & !15, "greater width {width}");
        for x in 0..start {
            assert_eq!(
                greater_dst[x],
                if src[x] > 127 { 255 } else { 0 },
                "greater x {x}"
            );
        }
        assert!(greater_dst[start..].iter().all(|value| *value == 0xA8));
    }
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[test]
fn neon_scan_helpers_match_scalar_oracles_for_tail_widths() {
    for width in [0usize, 1, 2, 7, 15, 16, 17, 31, 32, 33, 47, 63, 64, 65] {
        let mut values: Vec<u8> = (0..width + 9)
            .map(|index| if index % 11 == 3 { 0x80 } else { 0 })
            .collect();
        if width > 0 {
            values[width - 1] = 1;
        }

        let input = &values[..width];
        assert_eq!(
            crate::pixels::test_neon::first_nonzero_u8(input),
            input.iter().position(|value| *value != 0),
            "first nonzero width {width}"
        );
        assert_eq!(
            crate::pixels::test_neon::last_nonzero_u8(input),
            input.iter().rposition(|value| *value != 0),
            "last nonzero width {width}"
        );
        assert_eq!(
            crate::pixels::test_neon::slice_has_nonzero_u8(input),
            input.iter().any(|value| *value != 0),
            "has nonzero width {width}"
        );
        assert_eq!(
            crate::pixels::test_neon::slice_has_zero_u8(input),
            input.contains(&0),
            "has zero width {width}"
        );

        let all_full = vec![0xff; width];
        assert_eq!(
            crate::pixels::test_neon::slice_has_zero_u8(&all_full),
            all_full.contains(&0),
            "has zero all-full width {width}"
        );
    }
}
