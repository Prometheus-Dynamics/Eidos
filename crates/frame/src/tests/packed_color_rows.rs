use super::*;

#[test]
fn invert_mask_row_matches_byte_inverse_for_tail_widths() {
    let mut row: Vec<u8> = (0..43)
        .map(|index| ((index * 11 + 5) & 0xff) as u8)
        .collect();
    let expected: Vec<u8> = row
        .iter()
        .map(|value| 255u8.saturating_sub(*value))
        .collect();
    invert_mask_row(&mut row);
    assert_eq!(row, expected);
}

#[test]
fn swap_rgb_bgr_packed_row_matches_scalar_oracle_for_tail_widths() {
    for channels in [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ] {
        let bpp = channels.bytes_per_pixel();
        let width = 11;
        let src: Vec<u8> = (0..width * bpp)
            .map(|index| ((index * 13 + 19) & 0xff) as u8)
            .collect();
        let mut dst = vec![17u8; src.len()];
        swap_rgb_bgr_packed_row(channels, width, &src, &mut dst);
        let mut expected = vec![17u8; src.len()];
        for (src, dst) in src.chunks_exact(bpp).zip(expected.chunks_exact_mut(bpp)) {
            dst[0] = src[2];
            dst[1] = src[1];
            dst[2] = src[0];
            if bpp == 4 {
                dst[3] = src[3];
            }
        }
        assert_eq!(dst, expected, "channels {channels:?}");
    }
}

#[test]
fn alpha_premultiply_packed_row_matches_scalar_oracle_for_tail_widths() {
    for channels in [PackedChannels::Rgba, PackedChannels::Bgra] {
        let width = 13;
        let mut row: Vec<u8> = (0..width * 4)
            .map(|index| ((index * 17 + 23) & 0xff) as u8)
            .collect();
        let mut expected = row.clone();
        for pixel in expected.chunks_exact_mut(4) {
            let alpha = u16::from(pixel[3]);
            pixel[0] = ((u16::from(pixel[0]) * alpha + 127) / 255) as u8;
            pixel[1] = ((u16::from(pixel[1]) * alpha + 127) / 255) as u8;
            pixel[2] = ((u16::from(pixel[2]) * alpha + 127) / 255) as u8;
        }
        assert!(alpha_premultiply_packed_row(channels, width, &mut row));
        assert_eq!(row, expected, "channels {channels:?}");
    }
}

#[test]
fn alpha_unpremultiply_packed_row_matches_scalar_oracle_for_tail_widths() {
    for channels in [PackedChannels::Rgba, PackedChannels::Bgra] {
        let width = 13;
        let mut row: Vec<u8> = (0..width * 4)
            .map(|index| ((index * 17 + 23) & 0xff) as u8)
            .collect();
        let mut expected = row.clone();
        for pixel in expected.chunks_exact_mut(4) {
            let alpha = u16::from(pixel[3]);
            for value in pixel.iter_mut().take(3) {
                *value = match alpha {
                    0 => 0,
                    alpha => ((u16::from(*value) * 255 + alpha / 2) / alpha).min(255) as u8,
                };
            }
        }
        assert!(alpha_unpremultiply_packed_row(channels, width, &mut row));
        assert_eq!(row, expected, "channels {channels:?}");
    }
}

#[test]
fn horizontal_3tap_luma_rows_match_scalar_oracle_for_tail_widths() {
    for width in [1usize, 2, 3, 15, 16, 17, 31, 32, 33, 45] {
        let data: Vec<u8> = (0..width)
            .map(|index| ((index * 19 + 37) & 0xff) as u8)
            .collect();
        let mut out_u16 = vec![u16::MAX; width];
        let mut out_u32 = vec![u32::MAX; width];
        horizontal_3tap_luma_row_u16(&data, width, &mut out_u16);
        horizontal_3tap_luma_row_u32(&data, width, &mut out_u32);
        let mut expected = vec![0u32; width];
        if width > 0 {
            expected[0] = 3 * u32::from(data[0]) + u32::from(data[width.min(2) - 1]);
            for x in 1..width.saturating_sub(1) {
                expected[x] =
                    u32::from(data[x - 1]) + 2 * u32::from(data[x]) + u32::from(data[x + 1]);
            }
            if width > 1 {
                expected[width - 1] = u32::from(data[width - 2]) + 3 * u32::from(data[width - 1]);
            }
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

#[test]
fn ycbcr_packed_rows_match_scalar_oracles_for_tail_widths() {
    for src_channels in [PackedChannels::Rgba, PackedChannels::Bgra] {
        for dst_channels in [PackedChannels::Rgba, PackedChannels::Bgra] {
            let width = 13;
            let src: Vec<u8> = (0..width * 4)
                .map(|index| ((index * 23 + 11) & 0xff) as u8)
                .collect();
            let mut ycbcr = vec![17u8; src.len()];
            assert!(rgb_to_ycbcr_packed_row(
                src_channels,
                dst_channels,
                width,
                &src,
                &mut ycbcr
            ));
            let (sr, sg, sb) = packed_rgb_offsets(src_channels);
            let (dy, dcb, dcr) = packed_rgb_offsets(dst_channels);
            let mut expected_ycbcr = vec![17u8; src.len()];
            for x in 0..width {
                let offset = x * 4;
                let r = i32::from(src[offset + sr]);
                let g = i32::from(src[offset + sg]);
                let b = i32::from(src[offset + sb]);
                expected_ycbcr[offset + dy] = bt601_oracle(19_595 * r + 38_470 * g + 7_471 * b);
                expected_ycbcr[offset + dcb] =
                    bt601_oracle(8_388_608 - 11_059 * r - 21_709 * g + 32_768 * b);
                expected_ycbcr[offset + dcr] =
                    bt601_oracle(8_388_608 + 32_768 * r - 27_439 * g - 5_329 * b);
                expected_ycbcr[offset + 3] = src[offset + 3];
            }
            assert_eq!(
                ycbcr, expected_ycbcr,
                "rgb_to_ycbcr {src_channels:?}->{dst_channels:?}"
            );

            let mut rgb = vec![17u8; src.len()];
            assert!(ycbcr_to_rgb_packed_row(
                dst_channels,
                src_channels,
                width,
                &ycbcr,
                &mut rgb
            ));
            let (sy, scb, scr) = packed_rgb_offsets(dst_channels);
            let (dr, dg, db) = packed_rgb_offsets(src_channels);
            let mut expected_rgb = vec![17u8; src.len()];
            for x in 0..width {
                let offset = x * 4;
                let y = i32::from(ycbcr[offset + sy]) << 16;
                let cb = i32::from(ycbcr[offset + scb]) - 128;
                let cr = i32::from(ycbcr[offset + scr]) - 128;
                expected_rgb[offset + dr] = bt601_oracle(y + 91_881 * cr);
                expected_rgb[offset + dg] = bt601_oracle(y - 22_553 * cb - 46_802 * cr);
                expected_rgb[offset + db] = bt601_oracle(y + 116_130 * cb);
                expected_rgb[offset + 3] = ycbcr[offset + 3];
            }
            assert_eq!(
                rgb, expected_rgb,
                "ycbcr_to_rgb {dst_channels:?}->{src_channels:?}"
            );
        }
    }
}

#[test]
fn accelerated_ycbcr_row_attempts_reject_non_bpp4_pairs_without_writing() {
    let width = 13;
    let src = vec![0x17; width * 4];
    for (src_channels, dst_channels) in [
        (PackedChannels::Rgb, PackedChannels::Rgba),
        (PackedChannels::Rgba, PackedChannels::Rgb),
        (PackedChannels::Bgr, PackedChannels::Bgra),
        (PackedChannels::Bgra, PackedChannels::Bgr),
    ] {
        let mut rgb_to_ycbcr = vec![0x5a; width * 4];
        assert!(
            try_rgb_to_ycbcr_packed_row_accelerated(
                src_channels,
                dst_channels,
                width,
                &src,
                &mut rgb_to_ycbcr,
            )
            .is_none()
        );
        assert_eq!(rgb_to_ycbcr, vec![0x5a; width * 4]);

        let mut ycbcr_to_rgb = vec![0xa5; width * 4];
        assert!(
            try_ycbcr_to_rgb_packed_row_accelerated(
                src_channels,
                dst_channels,
                width,
                &src,
                &mut ycbcr_to_rgb,
            )
            .is_none()
        );
        assert_eq!(ycbcr_to_rgb, vec![0xa5; width * 4]);
    }
}

#[cfg(not(any(
    all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
    all(feature = "neon", target_arch = "aarch64")
)))]
#[test]
fn accelerated_ycbcr_row_attempts_report_false_and_do_not_run_without_hardware_features() {
    let width = 13;
    let src: Vec<u8> = (0..width * 4)
        .map(|index| ((index * 23 + 11) & 0xff) as u8)
        .collect();

    for src_channels in [PackedChannels::Rgba, PackedChannels::Bgra] {
        for dst_channels in [PackedChannels::Rgba, PackedChannels::Bgra] {
            let mut rgb_to_ycbcr = vec![0x5a; src.len()];
            assert!(
                try_rgb_to_ycbcr_packed_row_accelerated(
                    src_channels,
                    dst_channels,
                    width,
                    &src,
                    &mut rgb_to_ycbcr,
                )
                .is_none()
            );
            assert_eq!(rgb_to_ycbcr, vec![0x5a; src.len()]);

            let mut ycbcr_to_rgb = vec![0xa5; src.len()];
            assert!(
                try_ycbcr_to_rgb_packed_row_accelerated(
                    src_channels,
                    dst_channels,
                    width,
                    &src,
                    &mut ycbcr_to_rgb,
                )
                .is_none()
            );
            assert_eq!(ycbcr_to_rgb, vec![0xa5; src.len()]);
        }
    }
}

#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
#[test]
fn accelerated_ycbcr_row_attempts_report_x86_kernel_selection_exactly() {
    let expected =
        std::is_x86_feature_detected!("ssse3") && std::is_x86_feature_detected!("sse4.1");
    let expected_backend = expected.then_some(eidos_core::CvBackendKind::X86Sse41);
    for src_channels in [PackedChannels::Rgba, PackedChannels::Bgra] {
        for dst_channels in [PackedChannels::Rgba, PackedChannels::Bgra] {
            for width in [0usize, 1, 2, 3, 7, 15, 16, 17, 31, 32, 33, 65] {
                let src_storage: Vec<u8> = (0..width * 4 + 5)
                    .map(|index| ((index * 23 + width * 11 + 17) & 0xff) as u8)
                    .collect();
                let src = &src_storage[1..1 + width * 4];
                let (sr, sg, sb) = packed_rgb_offsets(src_channels);
                let (dy, dcb, dcr) = packed_rgb_offsets(dst_channels);

                let mut ycbcr_storage = vec![0x5a; width * 4 + 7];
                let ycbcr = &mut ycbcr_storage[3..3 + width * 4];
                assert_eq!(
                    try_rgb_to_ycbcr_packed_row_accelerated(
                        src_channels,
                        dst_channels,
                        width,
                        src,
                        ycbcr,
                    ),
                    expected_backend,
                );
                let mut expected_ycbcr = vec![0x5a; width * 4];
                if expected {
                    for x in 0..width {
                        let offset = x * 4;
                        let r = i32::from(src[offset + sr]);
                        let g = i32::from(src[offset + sg]);
                        let b = i32::from(src[offset + sb]);
                        expected_ycbcr[offset + dy] =
                            bt601_oracle(19_595 * r + 38_470 * g + 7_471 * b);
                        expected_ycbcr[offset + dcb] =
                            bt601_oracle(8_388_608 - 11_059 * r - 21_709 * g + 32_768 * b);
                        expected_ycbcr[offset + dcr] =
                            bt601_oracle(8_388_608 + 32_768 * r - 27_439 * g - 5_329 * b);
                        expected_ycbcr[offset + 3] = src[offset + 3];
                    }
                }
                assert_eq!(
                    ycbcr, expected_ycbcr,
                    "x86 RGB-to-YCbCr {src_channels:?}->{dst_channels:?} width {width}",
                );

                let (sy, scb, scr) = packed_rgb_offsets(src_channels);
                let (dr, dg, db) = packed_rgb_offsets(dst_channels);
                let mut rgb_storage = vec![0xa5; width * 4 + 9];
                let rgb = &mut rgb_storage[2..2 + width * 4];
                assert_eq!(
                    try_ycbcr_to_rgb_packed_row_accelerated(
                        src_channels,
                        dst_channels,
                        width,
                        src,
                        rgb,
                    ),
                    expected_backend,
                );
                let mut expected_rgb = vec![0xa5; width * 4];
                if expected {
                    for x in 0..width {
                        let offset = x * 4;
                        let y = i32::from(src[offset + sy]) << 16;
                        let cb = i32::from(src[offset + scb]) - 128;
                        let cr = i32::from(src[offset + scr]) - 128;
                        expected_rgb[offset + dr] = bt601_oracle(y + 91_881 * cr);
                        expected_rgb[offset + dg] = bt601_oracle(y - 22_553 * cb - 46_802 * cr);
                        expected_rgb[offset + db] = bt601_oracle(y + 116_130 * cb);
                        expected_rgb[offset + 3] = src[offset + 3];
                    }
                }
                assert_eq!(
                    rgb, expected_rgb,
                    "x86 YCbCr-to-RGB {src_channels:?}->{dst_channels:?} width {width}",
                );
            }
        }
    }
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[test]
fn accelerated_ycbcr_row_attempts_report_neon_kernel_selection() {
    let width = 13;
    let src: Vec<u8> = (0..width * 4)
        .map(|index| ((index * 23 + 11) & 0xff) as u8)
        .collect();

    for src_channels in [PackedChannels::Rgba, PackedChannels::Bgra] {
        for dst_channels in [PackedChannels::Rgba, PackedChannels::Bgra] {
            assert!(
                try_rgb_to_ycbcr_packed_row_accelerated(
                    src_channels,
                    dst_channels,
                    width,
                    &src,
                    &mut vec![0x5a; src.len()],
                ) == Some(eidos_core::CvBackendKind::Neon)
            );
            assert!(
                try_ycbcr_to_rgb_packed_row_accelerated(
                    src_channels,
                    dst_channels,
                    width,
                    &src,
                    &mut vec![0xa5; src.len()],
                ) == Some(eidos_core::CvBackendKind::Neon)
            );
        }
    }
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[test]
fn neon_packed4_rows_cover_channel_orders_unaligned_and_in_place_oracles() {
    for channels in [PackedChannels::Rgba, PackedChannels::Bgra] {
        let bpp = channels.bytes_per_pixel();
        let (r_index, g_index, b_index) = packed_rgb_offsets(channels);
        for width in [0usize, 1, 2, 3, 7, 15, 16, 17, 31, 32, 33, 65] {
            let mask: Vec<u8> = (0..width)
                .map(|x| if x % 2 == 0 || x % 5 == 1 { 255 } else { 0 })
                .collect();
            let mut row_storage: Vec<u8> = (0..width * bpp + 3)
                .map(|index| ((index * 29 + width * 7 + bpp) & 0xff) as u8)
                .collect();
            let mut expected = row_storage[1..1 + width * bpp].to_vec();
            let row = &mut row_storage[1..1 + width * bpp];

            assert!(crate::pixels::test_neon::alpha_premultiply_packed_row(
                channels, width, row
            ));
            for pixel in expected.chunks_exact_mut(bpp) {
                let alpha = u16::from(pixel[3]);
                pixel[0] = ((u16::from(pixel[0]) * alpha + 127) / 255) as u8;
                pixel[1] = ((u16::from(pixel[1]) * alpha + 127) / 255) as u8;
                pixel[2] = ((u16::from(pixel[2]) * alpha + 127) / 255) as u8;
            }
            assert_eq!(row, expected, "premultiply {channels:?} width {width}");

            let mut replace = row.to_vec();
            let mut expected_replace = replace.clone();
            assert!(crate::pixels::test_neon::mask_highlight_replace_packed_row(
                channels,
                width,
                &mask,
                &mut replace,
                11,
                97,
                203,
            ));
            for (x, &mask) in mask.iter().enumerate() {
                if mask != 0 {
                    let offset = x * bpp;
                    expected_replace[offset + r_index] = 11;
                    expected_replace[offset + g_index] = 97;
                    expected_replace[offset + b_index] = 203;
                }
            }
            assert_eq!(
                replace, expected_replace,
                "replace {channels:?} width {width}"
            );

            let mut apply = row.to_vec();
            let mut expected_apply = apply.clone();
            let color = Rgba8 {
                r: 23,
                g: 151,
                b: 211,
                a: 73,
            };
            assert!(
                crate::pixels::test_neon::mask_apply_rgba_replace_packed_row(
                    channels, width, &mask, &mut apply, color,
                )
            );
            for (x, &mask) in mask.iter().enumerate() {
                if mask != 0 {
                    write_rgba8(&mut expected_apply[x * bpp..(x + 1) * bpp], channels, color);
                }
            }
            assert_eq!(apply, expected_apply, "apply {channels:?} width {width}");
        }
    }
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[test]
fn neon_packed4_ycbcr_rows_match_scalar_oracles_for_unaligned_channel_orders() {
    for src_channels in [PackedChannels::Rgba, PackedChannels::Bgra] {
        for dst_channels in [PackedChannels::Rgba, PackedChannels::Bgra] {
            let bpp = 4;
            for width in [0usize, 1, 2, 3, 7, 15, 16, 17, 31, 32, 33, 65] {
                let src_storage: Vec<u8> = (0..width * bpp + 5)
                    .map(|index| ((index * 23 + width * 11 + 17) & 0xff) as u8)
                    .collect();
                let src = &src_storage[1..1 + width * bpp];
                let mut ycbcr_storage = vec![17u8; width * bpp + 7];
                let ycbcr = &mut ycbcr_storage[3..3 + width * bpp];
                assert!(crate::pixels::test_neon::rgb_to_ycbcr_packed_row(
                    src_channels,
                    dst_channels,
                    width,
                    src,
                    ycbcr,
                ));
                let (sr, sg, sb) = packed_rgb_offsets(src_channels);
                let (dy, dcb, dcr) = packed_rgb_offsets(dst_channels);
                let mut expected_ycbcr = vec![17u8; width * bpp];
                for x in 0..width {
                    let offset = x * bpp;
                    let r = i32::from(src[offset + sr]);
                    let g = i32::from(src[offset + sg]);
                    let b = i32::from(src[offset + sb]);
                    expected_ycbcr[offset + dy] = bt601_oracle(19_595 * r + 38_470 * g + 7_471 * b);
                    expected_ycbcr[offset + dcb] =
                        bt601_oracle(8_388_608 - 11_059 * r - 21_709 * g + 32_768 * b);
                    expected_ycbcr[offset + dcr] =
                        bt601_oracle(8_388_608 + 32_768 * r - 27_439 * g - 5_329 * b);
                    expected_ycbcr[offset + 3] = src[offset + 3];
                }
                assert_eq!(
                    ycbcr, expected_ycbcr,
                    "rgb_to_ycbcr {src_channels:?}->{dst_channels:?} width {width}"
                );

                let mut rgb_storage = vec![19u8; width * bpp + 9];
                let rgb = &mut rgb_storage[2..2 + width * bpp];
                assert!(crate::pixels::test_neon::ycbcr_to_rgb_packed_row(
                    dst_channels,
                    src_channels,
                    width,
                    ycbcr,
                    rgb,
                ));
                let (sy, scb, scr) = packed_rgb_offsets(dst_channels);
                let (dr, dg, db) = packed_rgb_offsets(src_channels);
                let mut expected_rgb = vec![19u8; width * bpp];
                for x in 0..width {
                    let offset = x * bpp;
                    let y = i32::from(ycbcr[offset + sy]) << 16;
                    let cb = i32::from(ycbcr[offset + scb]) - 128;
                    let cr = i32::from(ycbcr[offset + scr]) - 128;
                    expected_rgb[offset + dr] = bt601_oracle(y + 91_881 * cr);
                    expected_rgb[offset + dg] = bt601_oracle(y - 22_553 * cb - 46_802 * cr);
                    expected_rgb[offset + db] = bt601_oracle(y + 116_130 * cb);
                    expected_rgb[offset + 3] = ycbcr[offset + 3];
                }
                assert_eq!(
                    rgb, expected_rgb,
                    "ycbcr_to_rgb {dst_channels:?}->{src_channels:?} width {width}"
                );
            }
        }
    }
}
