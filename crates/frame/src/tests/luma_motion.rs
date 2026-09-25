use super::*;

#[test]
fn threshold_luma_native_row_matches_scalar_oracle_for_tail_widths() {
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

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[test]
fn neon_packed_luma_row_matches_scalar_oracle_for_tail_widths() {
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

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[test]
fn neon_threshold_packed_luma_row_matches_scalar_oracle_for_tail_widths() {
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
fn difference_luma_native_mask_row_matches_scalar_oracle_for_tail_widths() {
    let prev: Vec<u8> = (0..41)
        .map(|index| ((index * 23 + 3) & 0xff) as u8)
        .collect();
    let current: Vec<u8> = (0..41)
        .map(|index| ((index * 17 + 91) & 0xff) as u8)
        .collect();
    for mode in [
        LumaDifferenceMode::Absolute,
        LumaDifferenceMode::CurrentBrighter,
        LumaDifferenceMode::CurrentDarker,
    ] {
        for threshold in [0, 1, 7, 32, 127, 254, 255] {
            let mut dst = vec![17u8; prev.len()];
            difference_luma_native_mask_row(mode, threshold, &prev, &current, &mut dst);
            let expected: Vec<u8> = prev
                .iter()
                .zip(current.iter())
                .map(|(prev, current)| {
                    let delta = match mode {
                        LumaDifferenceMode::Absolute => current.abs_diff(*prev),
                        LumaDifferenceMode::CurrentBrighter => current.saturating_sub(*prev),
                        LumaDifferenceMode::CurrentDarker => prev.saturating_sub(*current),
                    };
                    0u8.wrapping_sub((delta > threshold) as u8)
                })
                .collect();
            assert_eq!(dst, expected, "mode {mode:?} threshold {threshold}");
        }
    }
}

#[test]
fn packed_luma_difference_mask_row_matches_scalar_oracle_for_layout_pairs() {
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

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[test]
fn neon_packed_luma_difference_mask_row_matches_scalar_oracle_for_layout_pairs() {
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

#[test]
fn threshold_state_packed_luma_pair_row_matches_scalar_oracle_for_layout_pairs() {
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
                for (low, high) in [(0, 0), (1, 2), (7, 32), (32, 127), (127, 200), (255, 255)] {
                    let mut state = vec![0xAA; width + 3];
                    threshold_state_packed_luma_pair_row(
                        low,
                        high,
                        prev_channels,
                        current_channels,
                        width,
                        &prev,
                        &current,
                        &mut state,
                    );
                    let expected = prev
                        .chunks_exact(prev_bpp)
                        .zip(current.chunks_exact(current_bpp))
                        .map(|(prev, current)| {
                            let prev_luma = packed_luma_fast(prev, prev_offsets);
                            let current_luma = packed_luma_fast(current, current_offsets);
                            threshold_state_oracle(current_luma.abs_diff(prev_luma), low, high)
                        })
                        .collect::<Vec<u8>>();
                    assert_eq!(
                        &state[..width],
                        expected.as_slice(),
                        "prev {prev_channels:?}, current {current_channels:?}, width {width}, low {low}, high {high}"
                    );
                    assert_eq!(&state[width..], &[0xAA; 3], "tail was modified");
                }
            }
        }
    }
}

#[test]
fn hysteresis_state_to_mask_row_matches_scalar_oracle_for_tail_widths() {
    for width in 0usize..96 {
        let prev: Vec<u8> = (0..width)
            .map(|index| ((index * 7 + width * 3) % 3) as u8)
            .collect();
        let current: Vec<u8> = (0..width)
            .map(|index| ((index * 11 + width * 5 + 1) % 3) as u8)
            .collect();
        let next: Vec<u8> = (0..width)
            .map(|index| ((index * 13 + width * 17 + 2) % 3) as u8)
            .collect();
        let mut dst = vec![0xAA; width + 3];
        hysteresis_state_to_mask_row(1, 2, &prev, &current, &next, width, &mut dst);
        let expected = (0..width)
            .map(|x| hysteresis_mask_oracle(&prev, &current, &next, width, x))
            .collect::<Vec<u8>>();
        assert_eq!(&dst[..width], expected.as_slice(), "width {width}");
        assert_eq!(&dst[width..], &[0xAA; 3], "tail was modified");
    }
}

#[test]
fn hysteresis_state_row_matches_every_ternary_3x3_neighborhood_with_clamp() {
    for encoded in 0..3usize.pow(9) {
        let mut states = [[0u8; 3]; 3];
        let mut remaining = encoded;
        for row in &mut states {
            for state in row {
                *state = (remaining % 3) as u8;
                remaining /= 3;
            }
        }
        let mut dst = [0xA5; 6];
        hysteresis_state_to_mask_row(1, 2, &states[0], &states[1], &states[2], 3, &mut dst);
        let expected = core::array::from_fn::<_, 3, _>(|x| {
            hysteresis_mask_oracle_generic(&states[0], &states[1], &states[2], 3, x, 1, 2)
        });
        assert_eq!(&dst[..3], &expected, "encoded neighborhood {encoded}");
        assert_eq!(&dst[3..], &[0xA5; 3]);
    }
}

#[test]
fn hysteresis_state_row_matches_generic_state_oracle_at_word_boundaries() {
    const WIDTHS: &[usize] = &[
        0, 1, 2, 3, 7, 8, 9, 10, 11, 15, 16, 17, 18, 31, 32, 33, 63, 64, 65,
    ];
    const STATE_VALUES: &[u8] = &[0, 1, 2, 3, 17, 127, 203, 254, 255];

    for &(weak, strong) in &[(1, 2), (17, 203), (2, 2), (255, 0)] {
        for &width in WIDTHS {
            let prev: Vec<u8> = (0..width + 5)
                .map(|x| STATE_VALUES[(x * 5 + width) % STATE_VALUES.len()])
                .collect();
            let current: Vec<u8> = (0..width + 7)
                .map(|x| STATE_VALUES[(x * 7 + width * 3 + 1) % STATE_VALUES.len()])
                .collect();
            let next: Vec<u8> = (0..width + 9)
                .map(|x| STATE_VALUES[(x * 2 + width * 5 + 2) % STATE_VALUES.len()])
                .collect();
            let prev_before = prev.clone();
            let current_before = current.clone();
            let next_before = next.clone();
            let mut dst = vec![0xA5; width + 11];
            let mut expected = dst.clone();
            for (x, value) in expected[..width].iter_mut().enumerate() {
                *value =
                    hysteresis_mask_oracle_generic(&prev, &current, &next, width, x, weak, strong);
            }

            hysteresis_state_to_mask_row(weak, strong, &prev, &current, &next, width, &mut dst);

            assert_eq!(dst, expected, "weak={weak}, strong={strong}, width={width}");
            assert_eq!(prev, prev_before);
            assert_eq!(current, current_before);
            assert_eq!(next, next_before);
        }
    }
}

#[test]
fn hysteresis_state_row_pair_matches_two_scalar_oracles_at_word_boundaries() {
    const WIDTHS: &[usize] = &[
        0, 1, 2, 3, 7, 8, 9, 10, 11, 15, 16, 17, 18, 31, 32, 33, 63, 64, 65,
    ];
    const STATE_VALUES: &[u8] = &[0, 1, 2, 3, 17, 127, 203, 254, 255];

    for &(weak, strong) in &[(1, 2), (17, 203), (2, 2), (255, 0)] {
        for &width in WIDTHS {
            let rows: [Vec<u8>; 4] = core::array::from_fn(|row| {
                (0..width + 5 + row)
                    .map(|x| {
                        STATE_VALUES
                            [(x * (row * 2 + 3) + width * (row + 1) + row) % STATE_VALUES.len()]
                    })
                    .collect()
            });
            let rows_before = rows.clone();
            let mut current_dst = vec![0xA5; width + 7];
            let mut next_dst = vec![0x5A; width + 9];
            let mut expected_current = current_dst.clone();
            let mut expected_next = next_dst.clone();
            for x in 0..width {
                expected_current[x] = hysteresis_mask_oracle_generic(
                    &rows[0], &rows[1], &rows[2], width, x, weak, strong,
                );
                expected_next[x] = hysteresis_mask_oracle_generic(
                    &rows[1], &rows[2], &rows[3], width, x, weak, strong,
                );
            }

            hysteresis_state_to_mask_row_pair(
                weak,
                strong,
                &rows[0],
                &rows[1],
                &rows[2],
                &rows[3],
                width,
                &mut current_dst,
                &mut next_dst,
            );

            assert_eq!(
                current_dst, expected_current,
                "current weak={weak}, strong={strong}, width={width}"
            );
            assert_eq!(
                next_dst, expected_next,
                "next weak={weak}, strong={strong}, width={width}"
            );
            assert_eq!(rows, rows_before);
        }
    }
}

#[test]
fn hysteresis_ternary_state_row_pair_matches_generic_route_and_preserves_tails() {
    for width in 0usize..=129 {
        let rows: [Vec<u8>; 4] = core::array::from_fn(|row| {
            (0..width + 11 + row)
                .map(|x| ((x * (row * 11 + 7) + width * (row + 3) + row) % 3) as u8)
                .collect()
        });
        let rows_before = rows.clone();
        let mut expected_current = vec![0xA5; width + 13];
        let mut expected_next = vec![0x5A; width + 15];
        let mut actual_current = expected_current.clone();
        let mut actual_next = expected_next.clone();

        hysteresis_state_to_mask_row_pair(
            1,
            2,
            &rows[0],
            &rows[1],
            &rows[2],
            &rows[3],
            width,
            &mut expected_current,
            &mut expected_next,
        );
        hysteresis_ternary_state_to_mask_row_pair(
            &rows[0],
            &rows[1],
            &rows[2],
            &rows[3],
            width,
            &mut actual_current,
            &mut actual_next,
        );

        assert_eq!(actual_current, expected_current, "current width={width}");
        assert_eq!(actual_next, expected_next, "next width={width}");
        assert_eq!(rows, rows_before, "source rows changed at width={width}");
        assert_eq!(&actual_current[width..], &vec![0xA5; 13]);
        assert_eq!(&actual_next[width..], &vec![0x5A; 15]);
    }
}

#[test]
fn hysteresis_ternary_state_row_pair_exhausts_every_eight_lane_state_word() {
    const WIDTH: usize = 10;

    for varied_row in 0..4 {
        for encoded in 0..3usize.pow(8) {
            let mut rows = [[0u8; WIDTH]; 4];
            let mut remaining = encoded;
            for lane in 0..8 {
                rows[varied_row][lane + 1] = (remaining % 3) as u8;
                remaining /= 3;
            }
            let mut expected_current = [0xA5; WIDTH + 3];
            let mut expected_next = [0x5A; WIDTH + 5];
            let mut actual_current = expected_current;
            let mut actual_next = expected_next;

            hysteresis_state_to_mask_row_pair(
                1,
                2,
                &rows[0],
                &rows[1],
                &rows[2],
                &rows[3],
                WIDTH,
                &mut expected_current,
                &mut expected_next,
            );
            hysteresis_ternary_state_to_mask_row_pair(
                &rows[0],
                &rows[1],
                &rows[2],
                &rows[3],
                WIDTH,
                &mut actual_current,
                &mut actual_next,
            );

            assert_eq!(
                actual_current, expected_current,
                "current varied_row={varied_row}, encoded={encoded}"
            );
            assert_eq!(
                actual_next, expected_next,
                "next varied_row={varied_row}, encoded={encoded}"
            );
        }
    }
}

#[test]
fn hysteresis_ternary_state_row_pair_clamps_to_shortest_buffer() {
    let rows: [Vec<u8>; 4] = core::array::from_fn(|row| {
        let len = [23, 19, 17, 21][row];
        (0..len)
            .map(|x| ((x * (row * 5 + 3) + row) % 3) as u8)
            .collect()
    });
    let rows_before = rows.clone();
    let mut expected_current = vec![0xA5; 22];
    let mut expected_next = vec![0x5A; 20];
    let mut actual_current = expected_current.clone();
    let mut actual_next = expected_next.clone();

    hysteresis_state_to_mask_row_pair(
        1,
        2,
        &rows[0],
        &rows[1],
        &rows[2],
        &rows[3],
        25,
        &mut expected_current,
        &mut expected_next,
    );
    hysteresis_ternary_state_to_mask_row_pair(
        &rows[0],
        &rows[1],
        &rows[2],
        &rows[3],
        25,
        &mut actual_current,
        &mut actual_next,
    );

    assert_eq!(actual_current, expected_current);
    assert_eq!(actual_next, expected_next);
    assert_eq!(&actual_current[17..], &[0xA5; 5]);
    assert_eq!(&actual_next[17..], &[0x5A; 3]);
    assert_eq!(rows, rows_before);
}

#[test]
fn hysteresis_state_row_keeps_only_one_hop_weak_neighbors() {
    let prev = [0u8; 12];
    let mut current = [0u8; 12];
    let next = [0u8; 12];
    current[0] = 2;
    current[1] = 1;
    current[2] = 1;
    current[10] = 1;
    current[11] = 2;
    let mut dst = [0xA5; 15];

    hysteresis_state_to_mask_row(1, 2, &prev, &current, &next, 12, &mut dst);

    assert_eq!(&dst[..12], &[255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 255, 255]);
    assert_eq!(&dst[12..], &[0xA5; 3]);
}

fn hysteresis_mask_oracle_generic(
    prev: &[u8],
    current: &[u8],
    next: &[u8],
    width: usize,
    x: usize,
    weak: u8,
    strong: u8,
) -> u8 {
    let x0 = x.saturating_sub(1);
    let x1 = x.saturating_add(1).min(width - 1);
    let low = current[x] == weak || current[x] == strong;
    let strong_neighborhood = prev[x0..=x1].contains(&strong)
        || current[x0..=x1].contains(&strong)
        || next[x0..=x1].contains(&strong);
    0u8.wrapping_sub((low && strong_neighborhood) as u8)
}
