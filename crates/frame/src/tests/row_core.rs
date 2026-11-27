use super::*;

#[test]
fn classifies_first_cut_formats() {
    assert_eq!(
        FrameFormatClass::from_fourcc(FourCc::R8),
        FrameFormatClass::Luma8
    );
    assert_eq!(
        FrameFormatClass::from_fourcc(FourCc::BGR3),
        FrameFormatClass::PackedColor(PackedChannels::Bgr)
    );
    assert_eq!(
        FrameFormatClass::from_fourcc(FourCc::NV12),
        FrameFormatClass::Nv12
    );
    assert_eq!(
        FrameFormatClass::from_fourcc(FourCc::MJPG),
        FrameFormatClass::Compressed
    );
    assert_eq!(
        FrameFormatClass::from_fourcc(FourCc::RGGB),
        FrameFormatClass::Bayer(BayerPattern::Rggb)
    );
}

#[test]
fn byte_scan_helpers_match_scalar_positions_for_tail_widths() {
    for len in [0usize, 1, 2, 7, 15, 16, 17, 31, 32, 33, 47] {
        let mut values = vec![0u8; len];
        assert_eq!(first_nonzero_u8(&values), None, "empty row len {len}");
        assert_eq!(last_nonzero_u8(&values), None, "empty row len {len}");
        assert!(!slice_has_nonzero_u8(&values), "empty row len {len}");
        assert_eq!(slice_has_zero_u8(&values), len != 0, "empty row len {len}");

        for index in 0..len {
            values.fill(0);
            values[index] = 13;
            assert_eq!(first_nonzero_u8(&values), Some(index), "first len {len}");
            assert_eq!(last_nonzero_u8(&values), Some(index), "last len {len}");
            assert!(slice_has_nonzero_u8(&values), "nonzero len {len}");
            assert_eq!(
                slice_has_zero_u8(&values),
                len > 1,
                "single nonzero len {len}"
            );
        }

        values.fill(255);
        assert_eq!(first_nonzero_u8(&values), (len != 0).then_some(0));
        assert_eq!(
            last_nonzero_u8(&values),
            len.checked_sub(1),
            "full row len {len}"
        );
        assert_eq!(slice_has_nonzero_u8(&values), len != 0);
        assert!(!slice_has_zero_u8(&values), "full row len {len}");
    }
}

#[test]
fn row_occupancy_helpers_respect_visible_width() {
    let row = [0, 0, 0, 255];
    assert!(row_all_zero_u8(&row, 3));
    assert!(!row_all_zero_u8(&row, 4));

    let row = [255, 255, 255, 0];
    assert!(row_all_nonzero_u8(&row, 3));
    assert!(!row_all_nonzero_u8(&row, 4));
}

#[test]
fn median_3x3_u8_clamp_row_matches_scalar_oracle_for_tail_widths() {
    for width in [0usize, 1, 2, 3, 15, 16, 17, 18, 31, 32, 33, 49] {
        let row0: Vec<u8> = (0..width)
            .map(|index| ((index * 17 + 3) & 0xff) as u8)
            .collect();
        let row1: Vec<u8> = (0..width)
            .map(|index| ((index * 23 + 91) & 0xff) as u8)
            .collect();
        let row2: Vec<u8> = (0..width)
            .map(|index| ((index * 37 + 11) & 0xff) as u8)
            .collect();
        let mut dst = vec![0u8; width];
        median_3x3_u8_clamp_row(&row0, &row1, &row2, width, &mut dst);
        let expected: Vec<u8> = (0..width)
            .map(|x| {
                let left = x.saturating_sub(1);
                let right = (x + 1).min(width.saturating_sub(1));
                let mut values = [
                    row0[left],
                    row0[x],
                    row0[right],
                    row1[left],
                    row1[x],
                    row1[right],
                    row2[left],
                    row2[x],
                    row2[right],
                ];
                values.sort_unstable();
                values[4]
            })
            .collect();
        assert_eq!(dst, expected, "width {width}");
    }
}

#[test]
fn median_5x5_u8_clamp_row_matches_oracle_for_borders_blocks_and_tails() {
    crate::accel::conform_scalar(&["eidos.frame.median_rows"], || {
        for width in [
            0usize, 1, 2, 3, 4, 5, 15, 16, 17, 18, 19, 20, 21, 31, 32, 33, 34, 35, 36, 37, 47, 48,
            49, 64, 65,
        ] {
            let rows: [Vec<u8>; 5] = std::array::from_fn(|y| {
                (0..width + 3)
                    .map(|x| ((x * 37 + y * 71 + x * y * 11 + 19) & 0xff) as u8)
                    .collect()
            });
            let row_refs = std::array::from_fn(|y| rows[y].as_slice());
            let mut dst = vec![0xA5; width + 5];
            crate::row_kernels::median_5x5_u8_clamp_row(row_refs, width, &mut dst);

            assert_eq!(
                &dst[..width],
                fixed_median_row_oracle(&rows, width, 2),
                "5x5 width {width}"
            );
            assert_eq!(&dst[width..], &[0xA5; 5], "5x5 guard width {width}");
        }
    });
}

#[test]
fn median_7x7_u8_clamp_row_matches_oracle_for_borders_and_tails() {
    for width in [
        0usize, 1, 2, 3, 4, 5, 6, 7, 15, 16, 17, 18, 31, 32, 33, 49, 64, 65,
    ] {
        let rows: [Vec<u8>; 7] = std::array::from_fn(|y| {
            (0..width + 3)
                .map(|x| ((x * 53 + y * 29 + x * y * 17 + 7) & 0xff) as u8)
                .collect()
        });
        let row_refs = std::array::from_fn(|y| rows[y].as_slice());
        let mut dst = vec![0xA5; width + 5];
        crate::row_kernels::median_7x7_u8_clamp_row(row_refs, width, &mut dst);

        assert_eq!(
            &dst[..width],
            fixed_median_row_oracle(&rows, width, 3),
            "7x7 width {width}"
        );
        assert_eq!(&dst[width..], &[0xA5; 5], "7x7 guard width {width}");
    }
}

fn fixed_median_row_oracle<const ROWS: usize>(
    rows: &[Vec<u8>; ROWS],
    width: usize,
    radius: usize,
) -> Vec<u8> {
    if width == 0 {
        return Vec::new();
    }
    (0..width)
        .map(|x| {
            let mut values = Vec::with_capacity(ROWS * (radius * 2 + 1));
            for row in rows {
                for offset in 0..=radius * 2 {
                    let xx = if offset <= radius {
                        x.saturating_sub(radius - offset)
                    } else {
                        x.saturating_add(offset - radius).min(width - 1)
                    };
                    values.push(row[xx]);
                }
            }
            values.sort_unstable();
            values[values.len() / 2]
        })
        .collect()
}

#[test]
fn fill_rows_match_expected_values_for_tail_widths() {
    crate::accel::conform_scalar_and_neon(&["eidos.frame.packed_pixel_io_rows"], || {
        let color = Rgba8 {
            r: 0x11,
            g: 0x22,
            b: 0x33,
            a: 0x44,
        };
        for width in [0usize, 1, 2, 3, 4, 5, 15, 16, 17, 31, 32, 33] {
            let mut row = vec![0xA5; width];
            fill_u8_row(width, &mut row, 0x5A);
            assert_eq!(row, vec![0x5A; width], "u8 width {width}");

            let mut rgba = vec![0xA5; width * 4];
            fill_rgba8_row(PackedChannels::Rgba, width, &mut rgba, color);
            assert_eq!(
                rgba,
                [0x11, 0x22, 0x33, 0x44].repeat(width),
                "rgba width {width}"
            );

            let mut raw4 = vec![0xA5; width * 4];
            fill_packed4_pattern_row(width, &mut raw4, [0xDE, 0xAD, 0xBE, 0xEF]);
            assert_eq!(
                raw4,
                [0xDE, 0xAD, 0xBE, 0xEF].repeat(width),
                "packed4 width {width}"
            );

            let mut bgra = vec![0xA5; width * 4];
            fill_rgba8_row(PackedChannels::Bgra, width, &mut bgra, color);
            assert_eq!(
                bgra,
                [0x33, 0x22, 0x11, 0x44].repeat(width),
                "bgra width {width}"
            );
        }
    });
}

#[test]
fn copy_rows_match_expected_values_for_tail_widths() {
    for width in [0usize, 1, 2, 7, 16, 17, 31] {
        let src: Vec<u8> = (0..width + 5).map(|x| x as u8).collect();
        let mut dst = vec![0xAA; width + 3];
        let copied = copy_u8_row(width, &src, &mut dst).expect("u8 copy");
        assert_eq!(copied, width);
        assert_eq!(&dst[..width], &src[..width]);
        assert!(dst[width..].iter().all(|value| *value == 0xAA));

        let packed_width = width;
        let packed_src: Vec<u8> = (0..packed_width * 3 + 6).map(|x| x as u8).collect();
        let mut packed_dst = vec![0xBB; packed_width * 3 + 3];
        let copied = copy_packed_row(
            PackedChannels::Rgb,
            packed_width,
            &packed_src,
            &mut packed_dst,
        )
        .expect("packed copy");
        assert_eq!(copied, packed_width);
        assert_eq!(
            &packed_dst[..packed_width * 3],
            &packed_src[..packed_width * 3]
        );
        assert!(
            packed_dst[packed_width * 3..]
                .iter()
                .all(|value| *value == 0xBB)
        );
    }
}

#[test]
fn grayscale_arithmetic_native_abs_diff_matches_scalar_oracle_for_arbitrary_lengths() {
    for len in 0usize..=97 {
        let lhs: Vec<u8> = (0..len + 7)
            .map(|index| ((index * 37 + len * 11 + 19) & 0xff) as u8)
            .collect();
        let rhs: Vec<u8> = (0..len)
            .map(|index| ((index * 53 + len * 17 + 7) & 0xff) as u8)
            .collect();
        let mut dst = vec![0xA5; len + 5];

        grayscale_arithmetic_native_row(
            GrayscaleArithmeticMode::AbsDiff,
            None,
            &lhs,
            &rhs,
            &mut dst,
        );

        for x in 0..len {
            assert_eq!(dst[x], lhs[x].abs_diff(rhs[x]), "len {len}, x {x}");
        }
        assert!(
            dst[len..].iter().all(|value| *value == 0xA5),
            "guard changed for len {len}"
        );
    }
}

#[test]
fn grayscale_arithmetic_native_non_abs_values_match_scalar_oracles_for_arbitrary_lengths() {
    let modes = [
        GrayscaleArithmeticMode::SaturatingAdd,
        GrayscaleArithmeticMode::SaturatingSubtract,
        GrayscaleArithmeticMode::Min,
        GrayscaleArithmeticMode::Max,
    ];

    for len in 0usize..=129 {
        let lhs: Vec<u8> = (0..len + 7)
            .map(|index| ((index * 37 + len * 11 + 19) & 0xff) as u8)
            .collect();
        let rhs: Vec<u8> = (0..len)
            .map(|index| ((index * 53 + len * 17 + 7) & 0xff) as u8)
            .collect();

        for mode in modes {
            let mut dst = vec![0xA5; len + 5];
            grayscale_arithmetic_native_row(mode, None, &lhs, &rhs, &mut dst);

            for x in 0..len {
                let expected = match mode {
                    GrayscaleArithmeticMode::SaturatingAdd => lhs[x].saturating_add(rhs[x]),
                    GrayscaleArithmeticMode::SaturatingSubtract => lhs[x].saturating_sub(rhs[x]),
                    GrayscaleArithmeticMode::Min => lhs[x].min(rhs[x]),
                    GrayscaleArithmeticMode::Max => lhs[x].max(rhs[x]),
                    GrayscaleArithmeticMode::AbsDiff => unreachable!(),
                };
                assert_eq!(dst[x], expected, "len {len}, mode {mode:?}, x {x}");
            }
            assert!(
                dst[len..].iter().all(|value| *value == 0xA5),
                "guard changed for len {len}, mode {mode:?}"
            );
        }
    }
}

#[test]
fn grayscale_arithmetic_strided_row_matches_scalar_oracle_for_tail_widths() {
    let modes = [
        GrayscaleArithmeticMode::AbsDiff,
        GrayscaleArithmeticMode::SaturatingAdd,
        GrayscaleArithmeticMode::SaturatingSubtract,
        GrayscaleArithmeticMode::Min,
        GrayscaleArithmeticMode::Max,
    ];
    let thresholds = [None, Some(0u8), Some(1u8), Some(32u8), Some(255u8)];

    for width in [0usize, 1, 2, 7, 15, 16, 17, 31, 32, 33, 47] {
        let lhs: Vec<u8> = (0..width * 2)
            .map(|index| ((index * 17 + 11) & 0xff) as u8)
            .collect();
        let rhs: Vec<u8> = (0..width * 2)
            .map(|index| ((index * 29 + 5) & 0xff) as u8)
            .collect();
        for mode in modes {
            for threshold in thresholds {
                let mut dst = vec![0xA5; width];
                grayscale_arithmetic_strided_row(mode, threshold, 2, width, &lhs, &rhs, &mut dst);
                let expected: Vec<u8> = (0..width)
                    .map(|x| {
                        let value = match mode {
                            GrayscaleArithmeticMode::AbsDiff => lhs[x * 2].abs_diff(rhs[x * 2]),
                            GrayscaleArithmeticMode::SaturatingAdd => {
                                lhs[x * 2].saturating_add(rhs[x * 2])
                            }
                            GrayscaleArithmeticMode::SaturatingSubtract => {
                                lhs[x * 2].saturating_sub(rhs[x * 2])
                            }
                            GrayscaleArithmeticMode::Min => lhs[x * 2].min(rhs[x * 2]),
                            GrayscaleArithmeticMode::Max => lhs[x * 2].max(rhs[x * 2]),
                        };
                        match threshold {
                            Some(threshold) => 0u8.wrapping_sub((value >= threshold) as u8),
                            None => value,
                        }
                    })
                    .collect();
                assert_eq!(
                    dst, expected,
                    "width {width}, mode {mode:?}, threshold {threshold:?}"
                );
            }
        }
    }
}

#[test]
fn grayscale_arithmetic_stride2_min_values_match_oracle_for_arbitrary_widths_and_guards() {
    for available in 0usize..=129 {
        let lhs: Vec<u8> = (0..(available + 3) * 2 + 1)
            .map(|index| {
                if index & 1 == 0 {
                    ((index * 37 + available * 11 + 19) & 0xff) as u8
                } else {
                    0
                }
            })
            .collect();
        let rhs: Vec<u8> = (0..available * 2 + 1)
            .map(|index| {
                if index & 1 == 0 {
                    ((index * 53 + available * 17 + 7) & 0xff) as u8
                } else {
                    255
                }
            })
            .collect();
        let mut dst = vec![0xA5; available + 5];

        grayscale_arithmetic_strided_row(
            GrayscaleArithmeticMode::Min,
            None,
            2,
            available + 4,
            &lhs,
            &rhs,
            &mut dst,
        );

        for x in 0..available {
            assert_eq!(
                dst[x],
                lhs[x * 2].min(rhs[x * 2]),
                "available {available}, x {x}"
            );
        }
        assert!(
            dst[available..].iter().all(|value| *value == 0xA5),
            "guard changed for available {available}"
        );
    }
}

#[test]
fn grayscale_arithmetic_strided_row_matches_scalar_oracle_for_odd_strides() {
    let modes = [
        GrayscaleArithmeticMode::AbsDiff,
        GrayscaleArithmeticMode::SaturatingAdd,
        GrayscaleArithmeticMode::SaturatingSubtract,
        GrayscaleArithmeticMode::Min,
        GrayscaleArithmeticMode::Max,
    ];
    let thresholds = [None, Some(17u8), Some(128u8), Some(255u8)];

    for width in [0usize, 1, 5, 16, 29, 48] {
        for stride in [1usize, 3, 5, 7] {
            let len = width.saturating_mul(stride).saturating_add(stride + 3);
            let lhs: Vec<u8> = (0..len)
                .map(|index| ((index * 17 + width * 11 + stride * 3) & 0xff) as u8)
                .collect();
            let rhs: Vec<u8> = (0..len)
                .map(|index| ((index * 29 + width * 5 + stride * 13) & 0xff) as u8)
                .collect();
            for mode in modes {
                for threshold in thresholds {
                    let mut dst = vec![0xA5; width + 5];
                    grayscale_arithmetic_strided_row(
                        mode, threshold, stride, width, &lhs, &rhs, &mut dst,
                    );
                    for x in 0..width {
                        let value = match mode {
                            GrayscaleArithmeticMode::AbsDiff => {
                                lhs[x * stride].abs_diff(rhs[x * stride])
                            }
                            GrayscaleArithmeticMode::SaturatingAdd => {
                                lhs[x * stride].saturating_add(rhs[x * stride])
                            }
                            GrayscaleArithmeticMode::SaturatingSubtract => {
                                lhs[x * stride].saturating_sub(rhs[x * stride])
                            }
                            GrayscaleArithmeticMode::Min => lhs[x * stride].min(rhs[x * stride]),
                            GrayscaleArithmeticMode::Max => lhs[x * stride].max(rhs[x * stride]),
                        };
                        let expected = match threshold {
                            Some(threshold) => 0u8.wrapping_sub((value >= threshold) as u8),
                            None => value,
                        };
                        assert_eq!(
                            dst[x], expected,
                            "width {width}, stride {stride}, mode {mode:?}, threshold {threshold:?}, x {x}"
                        );
                    }
                    assert!(
                        dst[width..].iter().all(|value| *value == 0xA5),
                        "tail changed for width {width}, stride {stride}"
                    );
                }
            }
        }
    }
}

#[test]
fn grayscale_arithmetic_stride2_clamps_to_shortest_row_and_preserves_guards() {
    let modes = [
        GrayscaleArithmeticMode::AbsDiff,
        GrayscaleArithmeticMode::SaturatingAdd,
        GrayscaleArithmeticMode::SaturatingSubtract,
        GrayscaleArithmeticMode::Min,
        GrayscaleArithmeticMode::Max,
    ];
    let thresholds = [None, Some(1u8), Some(127u8), Some(255u8)];
    let lhs: Vec<u8> = (0..35 * 2 + 1)
        .map(|index| ((index * 31 + 17) & 0xff) as u8)
        .collect();
    let rhs: Vec<u8> = (0..29 * 2 + 1)
        .map(|index| ((index * 19 + 73) & 0xff) as u8)
        .collect();

    for mode in modes {
        for threshold in thresholds {
            let mut dst = [0xA5; 41];
            grayscale_arithmetic_strided_row(mode, threshold, 2, 39, &lhs, &rhs, &mut dst[..33]);
            for x in 0..29 {
                let value = match mode {
                    GrayscaleArithmeticMode::AbsDiff => lhs[x * 2].abs_diff(rhs[x * 2]),
                    GrayscaleArithmeticMode::SaturatingAdd => lhs[x * 2].saturating_add(rhs[x * 2]),
                    GrayscaleArithmeticMode::SaturatingSubtract => {
                        lhs[x * 2].saturating_sub(rhs[x * 2])
                    }
                    GrayscaleArithmeticMode::Min => lhs[x * 2].min(rhs[x * 2]),
                    GrayscaleArithmeticMode::Max => lhs[x * 2].max(rhs[x * 2]),
                };
                let expected = threshold.map_or(value, |threshold| {
                    0u8.wrapping_sub((value >= threshold) as u8)
                });
                assert_eq!(
                    dst[x], expected,
                    "mode {mode:?}, threshold {threshold:?}, x {x}"
                );
            }
            assert!(
                dst[29..].iter().all(|value| *value == 0xA5),
                "guard changed for mode {mode:?}, threshold {threshold:?}"
            );
        }
    }
}

#[test]
fn threshold_luma_strided_row_matches_scalar_oracle_for_tail_widths() {
    for width in 0usize..=129 {
        for level in u8::MIN..=u8::MAX {
            let mut src: Vec<u8> = (0..width * 2 + 11)
                .map(|index| {
                    (index as u8)
                        .wrapping_mul(73)
                        .wrapping_add(width as u8)
                        .wrapping_add(level.wrapping_mul(17))
                })
                .collect();
            let available_pixels = width.saturating_sub(width % 5);
            let src_len = available_pixels * 2 + (width % 2);
            for (x, value) in [0, level.saturating_sub(1), level, u8::MAX]
                .into_iter()
                .enumerate()
                .take(available_pixels)
            {
                src[x * 2] = value;
                src[x * 2 + 1] = value.wrapping_mul(29).wrapping_add(113);
            }
            let source_before = src.clone();
            let dst_len = width.saturating_sub(width % 7);
            let mut dst = vec![0xA5; dst_len + 9];
            threshold_luma_strided_row(level, 2, width, &src[..src_len], &mut dst[..dst_len]);
            // An odd width leaves one trailing byte, which is the sample of pixel `available_pixels`.
            let processed = width.min(src_len.div_ceil(2)).min(dst_len);
            for x in 0..processed {
                assert_eq!(
                    dst[x],
                    0u8.wrapping_sub((src[x * 2] >= level) as u8),
                    "width {width}, level {level}, x {x}"
                );
            }
            assert!(
                dst[processed..].iter().all(|value| *value == 0xA5),
                "destination guard changed for width {width}, level {level}"
            );
            assert_eq!(
                src, source_before,
                "source changed for width {width}, level {level}"
            );
        }
    }
}

#[test]
fn luma_strided_row_matches_scalar_oracle_for_tail_widths() {
    for width in [0usize, 1, 2, 7, 15, 16, 17, 31, 32, 33, 47] {
        let mut src = vec![0u8; width * 2 + 8];
        for x in 0..width {
            src[x * 2] = (x as u8).wrapping_mul(19).wrapping_add(3);
            src[x * 2 + 1] = 200u8.wrapping_sub(x as u8);
        }
        let mut dst = vec![0u8; width + 4];
        luma_strided_row(2, width, &src, &mut dst);
        let expected: Vec<u8> = (0..width).map(|x| src[x * 2]).collect();
        assert_eq!(&dst[..width], expected.as_slice(), "width {width}");
        assert_eq!(&dst[width..], &[0; 4], "width {width}");
    }
}

#[test]
fn luma_strided_rows_match_scalar_oracles_for_odd_strides() {
    for width in [0usize, 1, 5, 16, 29, 48] {
        for stride in [1usize, 3, 5, 7] {
            let len = width.saturating_mul(stride).saturating_add(stride + 3);
            let src: Vec<u8> = (0..len)
                .map(|index| ((index * 19 + width * 7 + stride * 23) & 0xff) as u8)
                .collect();
            let mut luma_dst = vec![0xCC; width + 5];
            luma_strided_row(stride, width, &src, &mut luma_dst);
            for x in 0..width {
                assert_eq!(
                    luma_dst[x],
                    src[x * stride],
                    "luma width {width}, stride {stride}, x {x}"
                );
            }
            assert!(
                luma_dst[width..].iter().all(|value| *value == 0xCC),
                "luma tail changed for width {width}, stride {stride}"
            );

            for level in [0u8, 1, 63, 127, 128, 254, 255] {
                let mut threshold_dst = vec![0xDD; width + 5];
                threshold_luma_strided_row(level, stride, width, &src, &mut threshold_dst);
                for x in 0..width {
                    assert_eq!(
                        threshold_dst[x],
                        0u8.wrapping_sub((src[x * stride] >= level) as u8),
                        "threshold width {width}, stride {stride}, level {level}, x {x}"
                    );
                }
                assert!(
                    threshold_dst[width..].iter().all(|value| *value == 0xDD),
                    "threshold tail changed for width {width}, stride {stride}, level {level}"
                );
            }
        }
    }
}

#[test]
fn mask_apply_rgba_replace_packed_row_matches_scalar_oracle_for_tail_widths() {
    let color = Rgba8 {
        r: 0x11,
        g: 0x22,
        b: 0x33,
        a: 0x44,
    };
    for channels in [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ] {
        let bpp = channels.bytes_per_pixel();
        for width in [0usize, 1, 2, 3, 4, 5, 15, 16, 17, 31, 32, 33] {
            let mask: Vec<u8> = (0..width)
                .map(|index| if index % 3 == 0 { 255 } else { 0 })
                .collect();
            let mut row: Vec<u8> = (0..width * bpp)
                .map(|index| ((index * 13 + 7) & 0xff) as u8)
                .collect();
            let mut expected = row.clone();
            for (x, &mask) in mask.iter().enumerate() {
                if mask == 0 {
                    continue;
                }
                let pixel = &mut expected[x * bpp..(x + 1) * bpp];
                write_rgba8(pixel, channels, color);
            }
            mask_apply_rgba_replace_packed_row(channels, width, &mask, &mut row, color);
            assert_eq!(row, expected, "{channels:?} width {width}");
        }
    }
}

#[test]
fn mask_apply_rgba_blend_packed_rows_match_scalar_oracles_for_tail_widths() {
    let color = Rgba8 {
        r: 0x31,
        g: 0x79,
        b: 0xB3,
        a: 0x80,
    };
    for channels in [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ] {
        let bpp = channels.bytes_per_pixel();
        for width in [0usize, 1, 2, 3, 4, 5, 15, 16, 17, 31, 32, 33] {
            let mask: Vec<u8> = (0..width)
                .map(|index| if index % 3 == 1 { 255 } else { 0 })
                .collect();
            let row: Vec<u8> = (0..width * bpp)
                .map(|index| ((index * 17 + 13) & 0xff) as u8)
                .collect();

            let mut source_over = row.clone();
            let mut expected_source_over = row.clone();
            for (x, &mask) in mask.iter().enumerate() {
                if mask == 0 {
                    continue;
                }
                let pixel = &mut expected_source_over[x * bpp..(x + 1) * bpp];
                let current = read_rgba8(pixel, channels);
                let alpha = u16::from(color.a);
                let inv = 255u16.saturating_sub(alpha);
                write_rgba8(
                    pixel,
                    channels,
                    Rgba8 {
                        r: (((u16::from(color.r) * alpha) + (u16::from(current.r) * inv) + 127)
                            / 255) as u8,
                        g: (((u16::from(color.g) * alpha) + (u16::from(current.g) * inv) + 127)
                            / 255) as u8,
                        b: (((u16::from(color.b) * alpha) + (u16::from(current.b) * inv) + 127)
                            / 255) as u8,
                        a: 255,
                    },
                );
            }
            assert!(mask_apply_rgba_source_over_packed_row(
                channels,
                width,
                &mask,
                &mut source_over,
                color,
            ));
            assert_eq!(
                source_over, expected_source_over,
                "source-over {channels:?} width {width}"
            );

            let mut additive = row.clone();
            let mut expected_additive = row.clone();
            let add_r = ((u16::from(color.r) * u16::from(color.a) + 127) / 255) as u8;
            let add_g = ((u16::from(color.g) * u16::from(color.a) + 127) / 255) as u8;
            let add_b = ((u16::from(color.b) * u16::from(color.a) + 127) / 255) as u8;
            for (x, &mask) in mask.iter().enumerate() {
                if mask == 0 {
                    continue;
                }
                let pixel = &mut expected_additive[x * bpp..(x + 1) * bpp];
                let current = read_rgba8(pixel, channels);
                write_rgba8(
                    pixel,
                    channels,
                    Rgba8 {
                        r: current.r.saturating_add(add_r),
                        g: current.g.saturating_add(add_g),
                        b: current.b.saturating_add(add_b),
                        a: 255,
                    },
                );
            }
            assert!(mask_apply_rgba_additive_packed_row(
                channels,
                width,
                &mask,
                &mut additive,
                color,
            ));
            assert_eq!(
                additive, expected_additive,
                "additive {channels:?} width {width}"
            );
        }
    }
}

#[test]
fn rgba_blend_packed_rows_match_scalar_oracles_for_tail_widths() {
    let color = Rgba8 {
        r: 0x21,
        g: 0x67,
        b: 0xC3,
        a: 0x80,
    };
    for channels in [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ] {
        let bpp = channels.bytes_per_pixel();
        for width in [0usize, 1, 2, 3, 4, 5, 15, 16, 17, 31, 32, 33] {
            let row: Vec<u8> = (0..width * bpp)
                .map(|index| ((index * 19 + 23) & 0xff) as u8)
                .collect();

            let mut source_over = row.clone();
            let mut expected_source_over = row.clone();
            for pixel in expected_source_over.chunks_exact_mut(bpp).take(width) {
                let current = read_rgba8(pixel, channels);
                let alpha = u16::from(color.a);
                let inv = 255u16.saturating_sub(alpha);
                write_rgba8(
                    pixel,
                    channels,
                    Rgba8 {
                        r: (((u16::from(color.r) * alpha) + (u16::from(current.r) * inv) + 127)
                            / 255) as u8,
                        g: (((u16::from(color.g) * alpha) + (u16::from(current.g) * inv) + 127)
                            / 255) as u8,
                        b: (((u16::from(color.b) * alpha) + (u16::from(current.b) * inv) + 127)
                            / 255) as u8,
                        a: 255,
                    },
                );
            }
            assert!(source_over_rgba_packed_row(
                channels,
                width,
                &mut source_over,
                color,
            ));
            assert_eq!(
                source_over, expected_source_over,
                "source-over {channels:?} width {width}"
            );

            let mut additive = row.clone();
            let mut expected_additive = row.clone();
            let add_r = ((u16::from(color.r) * u16::from(color.a) + 127) / 255) as u8;
            let add_g = ((u16::from(color.g) * u16::from(color.a) + 127) / 255) as u8;
            let add_b = ((u16::from(color.b) * u16::from(color.a) + 127) / 255) as u8;
            for pixel in expected_additive.chunks_exact_mut(bpp).take(width) {
                let current = read_rgba8(pixel, channels);
                write_rgba8(
                    pixel,
                    channels,
                    Rgba8 {
                        r: current.r.saturating_add(add_r),
                        g: current.g.saturating_add(add_g),
                        b: current.b.saturating_add(add_b),
                        a: 255,
                    },
                );
            }
            assert!(additive_rgba_packed_row(
                channels,
                width,
                &mut additive,
                color,
            ));
            assert_eq!(
                additive, expected_additive,
                "additive {channels:?} width {width}"
            );
        }
    }
}

#[test]
fn mask_clear_rgb_packed_row_matches_scalar_oracle_for_tail_widths() {
    for channels in [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ] {
        let bpp = channels.bytes_per_pixel();
        let offsets = packed_channel_offsets(channels);
        for width in [0usize, 1, 2, 3, 4, 5, 15, 16, 17, 31, 32, 33] {
            let mask: Vec<u8> = (0..width)
                .map(|index| if index % 4 == 1 { 0 } else { 255 })
                .collect();
            let mut row: Vec<u8> = (0..width * bpp)
                .map(|index| ((index * 17 + 11) & 0xff) as u8)
                .collect();
            let mut expected = row.clone();
            for (x, &mask) in mask.iter().enumerate() {
                if mask != 0 {
                    continue;
                }
                let offset = x * bpp;
                expected[offset + offsets.r] = 0;
                expected[offset + offsets.g] = 0;
                expected[offset + offsets.b] = 0;
            }
            let cleared =
                mask_clear_rgb_packed_row(channels, width, &mask, &mut row).expect("mask clear");
            assert_eq!(cleared, width, "{channels:?} width {width}");
            assert_eq!(row, expected, "{channels:?} width {width}");
        }
    }
}

#[test]
fn source_over_packed4_row_matches_scalar_oracle_for_tail_widths() {
    for channels in [PackedChannels::Rgba, PackedChannels::Bgra] {
        for width in [0usize, 1, 2, 3, 4, 5, 15, 16, 17, 31, 32, 33] {
            let mut src: Vec<u8> = (0..width * 4)
                .map(|index| ((index * 17 + 5) & 0xff) as u8)
                .collect();
            for x in 0..width {
                src[x * 4 + 3] = ((x * 29 + 11) & 0xff) as u8;
            }
            let mut dst: Vec<u8> = (0..width * 4)
                .map(|index| ((index * 13 + 91) & 0xff) as u8)
                .collect();
            let mut expected = dst.clone();
            for x in 0..width {
                let offset = x * 4;
                let alpha = u16::from(src[offset + 3]);
                let inv = 255u16.saturating_sub(alpha);
                for channel in 0..3 {
                    expected[offset + channel] = (((u16::from(src[offset + channel]) * alpha)
                        + (u16::from(expected[offset + channel]) * inv)
                        + 127)
                        / 255) as u8;
                }
                expected[offset + 3] = 255;
            }
            assert!(source_over_packed4_row(
                channels, channels, width, &src, &mut dst
            ));
            assert_eq!(dst, expected, "{channels:?} width {width}");
        }
    }
}

#[test]
fn threshold_luma_u32_swar_matches_scalar_across_all_levels_and_alignments() {
    let all_bytes: Vec<u8> = (0u8..=255).collect();
    for align in 0..4 {
        let mut src = vec![0u8; align];
        src.extend_from_slice(&all_bytes);
        let mut dst = vec![0xAAu8; src.len()];
        for level in 0u8..=255 {
            crate::pixels::threshold_luma_native_row_u32_swar(
                level,
                &src[align..],
                &mut dst[align..],
            );
            for (i, &b) in all_bytes.iter().enumerate() {
                let want = if b >= level { 255 } else { 0 };
                assert_eq!(dst[align + i], want, "align={align} level={level} b={b}");
            }
        }
    }
    // Misaligned src/dst fallback and short lengths.
    let mut dst = [0u8; 32];
    for len in 0..=20 {
        crate::pixels::threshold_luma_native_row_u32_swar(
            128,
            &all_bytes[1..1 + len],
            &mut dst[..len],
        );
        for i in 0..len {
            let want = if all_bytes[1 + i] >= 128 { 255 } else { 0 };
            assert_eq!(dst[i], want, "misaligned len={len} i={i}");
        }
    }
}
