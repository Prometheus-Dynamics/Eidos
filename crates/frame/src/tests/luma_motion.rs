use super::*;

#[test]
fn threshold_luma_native_row_matches_scalar_oracle_for_tail_widths() {
    crate::accel::conform_scalar_and_neon(&["eidos.frame.luma_threshold_rows"], || {
        let src: Vec<u8> = (0..37)
            .map(|index| ((index * 19 + 7) & 0xff) as u8)
            .collect();
        for level in [0, 1, 2, 63, 127, 128, 254, 255] {
            let mut dst = vec![17u8; src.len()];
            threshold_luma_native_row(level, &src, &mut dst);
            let expected: Vec<u8> = src
                .iter()
                .map(|value| 0u8.wrapping_sub((*value >= level) as u8))
                .collect();
            assert_eq!(dst, expected, "level {level}");
        }
    });
}

#[test]
fn threshold_packed_luma_row_matches_scalar_oracle_for_tail_widths() {
    for channels in [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ] {
        let bpp = channels.bytes_per_pixel();
        let (r, g, b) = packed_rgb_offsets(channels);
        for width in 0usize..=129 {
            for level in u8::MIN..=u8::MAX {
                let visible_bytes = width * bpp;
                let mut src: Vec<u8> = (0..visible_bytes + 13)
                    .map(|index| {
                        (index as u8)
                            .wrapping_mul(37)
                            .wrapping_add(width as u8)
                            .wrapping_add(level.wrapping_mul(11))
                            .wrapping_add(bpp as u8)
                    })
                    .collect();
                for (pixel, value) in src[..visible_bytes].chunks_exact_mut(bpp).zip([
                    0,
                    level.saturating_sub(1),
                    level,
                    u8::MAX,
                ]) {
                    pixel[r] = value;
                    pixel[g] = value;
                    pixel[b] = value;
                }
                let mut dst = vec![0xA5; width + 9];
                threshold_packed_luma_row(channels, level, width, &src, &mut dst);
                let expected: Vec<u8> = src[..visible_bytes]
                    .chunks_exact(bpp)
                    .map(|pixel| {
                        let sum = 77u16 * u16::from(pixel[r])
                            + 150u16 * u16::from(pixel[g])
                            + 29u16 * u16::from(pixel[b]);
                        0u8.wrapping_sub((sum >= (u16::from(level) << 8)) as u8)
                    })
                    .collect();
                assert_eq!(
                    &dst[..width],
                    expected,
                    "channels {channels:?}, width {width}, level {level}"
                );
                assert!(
                    dst[width..].iter().all(|value| *value == 0xA5),
                    "destination guard changed for channels {channels:?}, width {width}, level {level}"
                );
            }
        }
    }
}

#[test]
fn threshold_packed_luma_row_clamps_to_shortest_buffer_and_preserves_guards() {
    let requested_width = 47usize;
    let source_pixels = 29usize;
    let destination_pixels = 33usize;
    for channels in [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ] {
        let bpp = channels.bytes_per_pixel();
        let (r, g, b) = packed_rgb_offsets(channels);
        let src: Vec<u8> = (0..source_pixels * bpp + bpp - 1)
            .map(|index| ((index * 43 + bpp * 17 + 5) & 0xff) as u8)
            .collect();
        for level in u8::MIN..=u8::MAX {
            let mut dst = vec![0xA5; destination_pixels + 9];
            threshold_packed_luma_row(
                channels,
                level,
                requested_width,
                &src,
                &mut dst[..destination_pixels],
            );
            for x in 0..source_pixels {
                let pixel = &src[x * bpp..(x + 1) * bpp];
                let sum = 77u16 * u16::from(pixel[r])
                    + 150u16 * u16::from(pixel[g])
                    + 29u16 * u16::from(pixel[b]);
                assert_eq!(
                    dst[x],
                    0u8.wrapping_sub((sum >= (u16::from(level) << 8)) as u8),
                    "channels {channels:?}, level {level}, x {x}"
                );
            }
            assert!(
                dst[source_pixels..].iter().all(|value| *value == 0xA5),
                "destination guard changed for channels {channels:?}, level {level}"
            );
        }
    }
}

#[test]
fn packed_luma_row_matches_scalar_oracle_for_tail_widths() {
    for channels in [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ] {
        let bpp = channels.bytes_per_pixel();
        let (r, g, b) = packed_rgb_offsets(channels);
        for width in 0usize..96 {
            let mut src: Vec<u8> = (0..width * bpp)
                .map(|index| ((index * 41 + width * 13 + bpp * 7) & 0xff) as u8)
                .collect();
            for pixel in src.chunks_exact_mut(bpp).take(2) {
                pixel[r] = 255;
                pixel[g] = 255;
                pixel[b] = 255;
            }
            let mut dst = vec![17u8; width];
            packed_luma_row(channels, width, &src, &mut dst);
            let expected: Vec<u8> = src
                .chunks_exact(bpp)
                .map(|pixel| {
                    ((77u16 * u16::from(pixel[r])
                        + 150u16 * u16::from(pixel[g])
                        + 29u16 * u16::from(pixel[b]))
                        >> 8) as u8
                })
                .collect();
            assert_eq!(dst, expected, "channels {channels:?}, width {width}");
        }
    }
}

#[test]
fn packed_luma_arithmetic_is_exact_for_every_channel_value() {
    for value in u8::MIN..=u8::MAX {
        assert_eq!(packed_luma_sum(value, 0, 0), 77 * u16::from(value));
        assert_eq!(packed_luma_sum(0, value, 0), 150 * u16::from(value));
        assert_eq!(packed_luma_sum(0, 0, value), 29 * u16::from(value));
        assert_eq!(packed_luma_sum(value, value, value), 256 * u16::from(value));
        assert_eq!(packed_luma_rgb(value, value, value), value);
        assert_eq!(packed_luma_rgb_rounded(value, value, value), value);

        let r = value;
        let g = value.wrapping_mul(73).wrapping_add(19);
        let b = value.wrapping_mul(151).wrapping_add(41);
        let decomposed =
            packed_luma_sum(r, 0, 0) + packed_luma_sum(0, g, 0) + packed_luma_sum(0, 0, b);
        assert_eq!(packed_luma_sum(r, g, b), decomposed);
        assert_eq!(packed_luma_rgb(r, g, b), (decomposed >> 8) as u8);
        assert_eq!(
            packed_luma_rgb_rounded(r, g, b),
            ((decomposed + 128) >> 8) as u8
        );
    }
}

#[test]
fn rounded_packed_luma_row_matches_nearest_integer_oracle_for_tail_widths() {
    for channels in [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ] {
        let bpp = channels.bytes_per_pixel();
        let (r, g, b) = packed_rgb_offsets(channels);
        for width in 0usize..96 {
            let visible_bytes = width * bpp;
            let mut src: Vec<u8> = (0..visible_bytes)
                .map(|index| ((index * 43 + width * 17 + bpp * 3) & 0xff) as u8)
                .collect();
            src.extend_from_slice(&[0xa5; 13]);
            let mut dst = vec![17u8; width + 3];
            packed_luma_row_rounded(channels, width, &src, &mut dst);
            let expected: Vec<u8> = src[..visible_bytes]
                .chunks_exact(bpp)
                .map(|pixel| {
                    ((77u16 * u16::from(pixel[r])
                        + 150u16 * u16::from(pixel[g])
                        + 29u16 * u16::from(pixel[b])
                        + 128)
                        >> 8) as u8
                })
                .collect();
            assert_eq!(
                &dst[..width],
                expected,
                "channels {channels:?}, width {width}"
            );
            assert_eq!(&dst[width..], &[17; 3], "tail changed at width {width}");
            assert_eq!(&src[visible_bytes..], &[0xa5; 13]);
        }
    }
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
#[test]
fn neon_packed_luma_row_matches_scalar_oracle_for_tail_widths() {
    if !crate::neon_ready() {
        return;
    }
    for channels in [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ] {
        let bpp = channels.bytes_per_pixel();
        let (r, g, b) = packed_rgb_offsets(channels);
        for width in [0usize, 1, 2, 7, 15, 16, 17, 31, 32, 33, 47, 95] {
            let src: Vec<u8> = (0..width * bpp)
                .map(|index| ((index * 43 + width * 17 + bpp * 3) & 0xff) as u8)
                .collect();
            let mut dst = vec![17u8; width];
            assert!(pixels::test_neon::packed_luma_row(
                channels, width, &src, &mut dst
            ));
            let expected: Vec<u8> = src
                .chunks_exact(bpp)
                .map(|pixel| packed_luma_rgb(pixel[r], pixel[g], pixel[b]))
                .collect();
            assert_eq!(dst, expected, "channels {channels:?}, width {width}");
        }
    }
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
#[test]
fn neon_threshold_packed_luma_row_matches_scalar_oracle_for_tail_widths() {
    if !crate::neon_ready() {
        return;
    }
    for channels in [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ] {
        let bpp = channels.bytes_per_pixel();
        let (r, g, b) = packed_rgb_offsets(channels);
        for width in [0usize, 1, 2, 7, 15, 16, 17, 31, 32, 33, 47, 95] {
            let src: Vec<u8> = (0..width * bpp)
                .map(|index| ((index * 37 + width * 19 + bpp * 11) & 0xff) as u8)
                .collect();
            for level in [1, 2, 63, 127, 128, 254, 255] {
                let mut dst = vec![17u8; width];
                assert!(pixels::test_neon::threshold_packed_luma_row(
                    channels, level, width, &src, &mut dst
                ));
                let expected: Vec<u8> = src
                    .chunks_exact(bpp)
                    .map(|pixel| {
                        let sum = packed_luma_sum(pixel[r], pixel[g], pixel[b]);
                        0u8.wrapping_sub((sum >= (u16::from(level) << 8)) as u8)
                    })
                    .collect();
                assert_eq!(
                    dst, expected,
                    "channels {channels:?}, width {width}, level {level}"
                );
            }
        }
    }
}

#[test]
fn packed_luma_difference_mask_row_matches_scalar_oracle_for_layout_pairs() {
    crate::accel::conform_scalar_and_neon(
        &[
            "eidos.frame.luma_difference_rows",
            "eidos.frame.packed_luma_alpha_rows",
        ],
        || {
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
                            .map(|index| ((index * 23 + width * 7 + prev_bpp * 11) & 0xff) as u8)
                            .collect();
                        let current: Vec<u8> = (0..width * current_bpp)
                            .map(|index| ((index * 41 + width * 3 + current_bpp * 17) & 0xff) as u8)
                            .collect();
                        for mode in [
                            LumaDifferenceMode::Absolute,
                            LumaDifferenceMode::CurrentBrighter,
                            LumaDifferenceMode::CurrentDarker,
                        ] {
                            for threshold in [0, 1, 7, 32, 127, 254, 255] {
                                let mut dst = vec![17u8; width];
                                packed_luma_difference_mask_row(
                                    prev_channels,
                                    current_channels,
                                    width,
                                    mode,
                                    threshold,
                                    &prev,
                                    &current,
                                    &mut dst,
                                );
                                let expected: Vec<u8> = prev
                                    .chunks_exact(prev_bpp)
                                    .zip(current.chunks_exact(current_bpp))
                                    .map(|(prev, current)| {
                                        let prev_luma = packed_luma_fast(prev, prev_offsets);
                                        let current_luma =
                                            packed_luma_fast(current, current_offsets);
                                        let delta = match mode {
                                            LumaDifferenceMode::Absolute => {
                                                current_luma.abs_diff(prev_luma)
                                            }
                                            LumaDifferenceMode::CurrentBrighter => {
                                                current_luma.saturating_sub(prev_luma)
                                            }
                                            LumaDifferenceMode::CurrentDarker => {
                                                prev_luma.saturating_sub(current_luma)
                                            }
                                        };
                                        0u8.wrapping_sub((delta > threshold) as u8)
                                    })
                                    .collect();
                                assert_eq!(
                                    dst, expected,
                                    "prev {prev_channels:?}, current {current_channels:?}, width {width}, mode {mode:?}, threshold {threshold}"
                                );
                            }
                        }
                    }
                }
            }
        },
    );
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
#[test]
fn neon_packed_luma_difference_mask_row_matches_scalar_oracle_for_layout_pairs() {
    if !crate::neon_ready() {
        return;
    }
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
            for width in [0usize, 1, 2, 7, 15, 16, 17, 31, 32, 33, 47, 95] {
                let prev: Vec<u8> = (0..width * prev_bpp)
                    .map(|index| ((index * 23 + width * 7 + prev_bpp * 11) & 0xff) as u8)
                    .collect();
                let current: Vec<u8> = (0..width * current_bpp)
                    .map(|index| ((index * 41 + width * 3 + current_bpp * 17) & 0xff) as u8)
                    .collect();
                for mode in [
                    LumaDifferenceMode::Absolute,
                    LumaDifferenceMode::CurrentBrighter,
                    LumaDifferenceMode::CurrentDarker,
                ] {
                    for threshold in [0, 1, 7, 32, 127, 254, 255] {
                        let mut dst = vec![17u8; width];
                        assert!(pixels::test_neon::packed_luma_difference_mask_row(
                            prev_channels,
                            current_channels,
                            width,
                            mode,
                            threshold,
                            &prev,
                            &current,
                            &mut dst,
                        ));
                        let expected: Vec<u8> = prev
                            .chunks_exact(prev_bpp)
                            .zip(current.chunks_exact(current_bpp))
                            .map(|(prev, current)| {
                                let prev_luma = packed_luma_fast(prev, prev_offsets);
                                let current_luma = packed_luma_fast(current, current_offsets);
                                let delta = match mode {
                                    LumaDifferenceMode::Absolute => {
                                        current_luma.abs_diff(prev_luma)
                                    }
                                    LumaDifferenceMode::CurrentBrighter => {
                                        current_luma.saturating_sub(prev_luma)
                                    }
                                    LumaDifferenceMode::CurrentDarker => {
                                        prev_luma.saturating_sub(current_luma)
                                    }
                                };
                                0u8.wrapping_sub((delta > threshold) as u8)
                            })
                            .collect();
                        assert_eq!(
                            dst, expected,
                            "prev {prev_channels:?}, current {current_channels:?}, width {width}, mode {mode:?}, threshold {threshold}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn threshold_state_native_row_matches_scalar_oracle_for_threshold_pairs() {
    let prev: Vec<u8> = (0..97)
        .map(|index| ((index * 23 + 7) & 0xff) as u8)
        .collect();
    let current: Vec<u8> = (0..97)
        .map(|index| ((index * 31 + 101) & 0xff) as u8)
        .collect();
    for (low, high) in [(0, 0), (1, 2), (7, 32), (32, 127), (127, 200), (255, 255)] {
        let mut state = vec![0xAA; prev.len() + 3];
        threshold_state_native_row(low, high, &prev, &current, &mut state);
        let expected: Vec<u8> = prev
            .iter()
            .zip(current.iter())
            .map(|(prev, current)| threshold_state_oracle(current.abs_diff(*prev), low, high))
            .collect();
        assert_eq!(
            &state[..prev.len()],
            expected.as_slice(),
            "low {low}, high {high}"
        );
        assert_eq!(&state[prev.len()..], &[0xAA; 3], "tail was modified");
    }
}

#[test]
fn threshold_state_strided_row_matches_scalar_oracle_for_odd_strides() {
    for stride in [2usize, 3, 5] {
        for width in 0usize..96 {
            let prev: Vec<u8> = (0..width * stride)
                .map(|index| ((index * 17 + width * 11 + stride * 3) & 0xff) as u8)
                .collect();
            let current: Vec<u8> = (0..width * stride)
                .map(|index| ((index * 37 + width * 5 + stride * 13) & 0xff) as u8)
                .collect();
            for (low, high) in [(0, 0), (1, 2), (7, 32), (32, 127), (127, 200), (255, 255)] {
                let mut state = vec![0xAA; width + 3];
                threshold_state_strided_row(low, high, stride, width, &prev, &current, &mut state);
                let expected = (0..width)
                    .map(|x| {
                        let offset = x * stride;
                        threshold_state_oracle(current[offset].abs_diff(prev[offset]), low, high)
                    })
                    .collect::<Vec<u8>>();
                assert_eq!(
                    &state[..width],
                    expected.as_slice(),
                    "stride {stride}, width {width}, low {low}, high {high}"
                );
                assert_eq!(&state[width..], &[0xAA; 3], "tail was modified");
            }
        }
    }
}

/// The NEON packed-luma difference rows (AArch64 and ARMv7) against the
/// scalar rule, for every layout at lengths around the 16-pixel blocks.
#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
#[test]
fn neon_packed_luma_differences_match_scalar() {
    crate::accel::conform_all(
        &[
            (
                "eidos.frame.luma_difference_rows",
                daedalus_accel::Backend::Neon64,
            ),
            (
                "eidos.frame.luma_difference_rows",
                daedalus_accel::Backend::Neon32,
            ),
        ],
        || {
            for channels in [
                PackedChannels::Rgb,
                PackedChannels::Bgr,
                PackedChannels::Rgba,
                PackedChannels::Bgra,
            ] {
                let bpp = channels.bytes_per_pixel();
                let (r, g, b) = crate::pixels::packed_rgb_offsets(channels);
                for n in [0usize, 1, 7, 15, 16, 17, 31, 32, 33, 63, 64, 65, 255, 1000] {
                    let prev: Vec<u8> = (0..n * bpp + 2)
                        .map(|index| ((index * 23 + n * 7 + 11) & 0xff) as u8)
                        .collect();
                    let current: Vec<u8> = (0..n * bpp + 2)
                        .map(|index| ((index * 41 + n * 3 + 17) & 0xff) as u8)
                        .collect();
                    let luma = |row: &[u8], x: usize| {
                        crate::pixels::packed_luma_rgb(
                            row[x * bpp + r],
                            row[x * bpp + g],
                            row[x * bpp + b],
                        )
                    };
                    let mut want = vec![9u8; n + 1];
                    for (x, out) in want.iter_mut().enumerate().take(n) {
                        *out = luma(&current, x).abs_diff(luma(&prev, x));
                    }
                    let mut got = vec![9u8; n + 1];
                    crate::pixels::abs_diff_packed_luma_row(channels, n, &prev, &current, &mut got);
                    assert_eq!(got, want, "{channels:?} n={n}");
                }
            }
        },
    );
}
