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
        for width in 0usize..96 {
            let mut src: Vec<u8> = (0..width * bpp)
                .map(|index| ((index * 37 + width * 11 + bpp * 5) & 0xff) as u8)
                .collect();
            for pixel in src.chunks_exact_mut(bpp).take(2) {
                pixel[r] = 255;
                pixel[g] = 255;
                pixel[b] = 255;
            }
            for level in [0, 1, 2, 63, 127, 128, 254, 255] {
                let mut dst = vec![17u8; width];
                threshold_packed_luma_row(channels, level, width, &src, &mut dst);
                let expected: Vec<u8> = src
                    .chunks_exact(bpp)
                    .map(|pixel| {
                        let sum = 77u16 * u16::from(pixel[r])
                            + 150u16 * u16::from(pixel[g])
                            + 29u16 * u16::from(pixel[b]);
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
