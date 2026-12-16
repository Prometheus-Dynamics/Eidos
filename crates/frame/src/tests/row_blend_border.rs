use super::*;

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
#[test]
fn neon_packed4_blend_rows_match_scalar_oracles_for_tail_widths() {
    if !crate::neon_ready() {
        return;
    }
    for width in [0usize, 1, 2, 7, 15, 16, 17, 31, 32, 33, 47, 95] {
        let src: Vec<u8> = (0..width * 4)
            .map(|index| ((index * 19 + width * 7 + 3) & 0xff) as u8)
            .collect();
        let dst_seed: Vec<u8> = (0..width * 4)
            .map(|index| ((index * 31 + width * 5 + 11) & 0xff) as u8)
            .collect();

        let mut over = dst_seed.clone();
        assert!(pixels::test_neon::source_over_packed4_row(
            width, &src, &mut over
        ));
        let mut expected = dst_seed.clone();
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
        assert_eq!(over, expected, "source-over width {width}");

        let mut add = dst_seed.clone();
        assert!(pixels::test_neon::additive_packed4_row(
            width, &src, &mut add
        ));
        let mut expected = dst_seed;
        for x in 0..width {
            let offset = x * 4;
            let alpha = u16::from(src[offset + 3]);
            for channel in 0..3 {
                let addend = ((u16::from(src[offset + channel]) * alpha + 127) / 255) as u8;
                expected[offset + channel] = expected[offset + channel].saturating_add(addend);
            }
            expected[offset + 3] = 255;
        }
        assert_eq!(add, expected, "additive width {width}");
    }
}

#[test]
fn additive_packed4_row_matches_scalar_oracle_for_tail_widths() {
    for channels in [PackedChannels::Rgba, PackedChannels::Bgra] {
        for width in [0usize, 1, 2, 3, 4, 5, 15, 16, 17, 31, 32, 33] {
            let mut src: Vec<u8> = (0..width * 4)
                .map(|index| ((index * 19 + 7) & 0xff) as u8)
                .collect();
            for x in 0..width {
                src[x * 4 + 3] = ((x * 31 + 13) & 0xff) as u8;
            }
            let mut dst: Vec<u8> = (0..width * 4)
                .map(|index| ((index * 11 + 101) & 0xff) as u8)
                .collect();
            let mut expected = dst.clone();
            for x in 0..width {
                let offset = x * 4;
                let alpha = u16::from(src[offset + 3]);
                for channel in 0..3 {
                    let addend = ((u16::from(src[offset + channel]) * alpha + 127) / 255) as u8;
                    expected[offset + channel] = expected[offset + channel].saturating_add(addend);
                }
                expected[offset + 3] = 255;
            }
            assert!(additive_packed4_row(
                channels, channels, width, &src, &mut dst
            ));
            assert_eq!(dst, expected, "{channels:?} width {width}");
        }
    }
}

#[test]
fn gradient_3x3_magnitude_u8_clamp_row_matches_scalar_oracle_for_tail_widths() {
    for mode in [
        Gradient3x3MagnitudeMode::Sobel,
        Gradient3x3MagnitudeMode::Prewitt,
        Gradient3x3MagnitudeMode::Scharr,
    ] {
        for width in (0usize..=40).chain([47, 48, 49, 63, 64, 65, 257]) {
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
            gradient_3x3_magnitude_u8_clamp_row(mode, &row0, &row1, &row2, width, &mut dst);
            let expected: Vec<u8> = (0..width)
                .map(|x| gradient_3x3_oracle(mode, &row0, &row1, &row2, x, width))
                .collect();
            assert_eq!(dst, expected, "{mode:?} width {width}");
        }
    }
}

#[test]
fn gradient_3x3_magnitude_u8_clamp_row_uses_shortest_buffer_and_preserves_tail() {
    const GUARD: u8 = 0xA5;
    for mode in [
        Gradient3x3MagnitudeMode::Sobel,
        Gradient3x3MagnitudeMode::Prewitt,
        Gradient3x3MagnitudeMode::Scharr,
    ] {
        let row0: Vec<u8> = (0..67).map(|index| (index * 17 + 3) as u8).collect();
        let row1: Vec<u8> = (0..49).map(|index| (index * 23 + 91) as u8).collect();
        let row2: Vec<u8> = (0..61).map(|index| (index * 37 + 11) as u8).collect();
        let mut dst = vec![GUARD; 73];
        gradient_3x3_magnitude_u8_clamp_row(mode, &row0, &row1, &row2, 65, &mut dst);
        let expected: Vec<u8> = (0..row1.len())
            .map(|x| gradient_3x3_oracle(mode, &row0, &row1, &row2, x, row1.len()))
            .collect();
        assert_eq!(&dst[..row1.len()], expected, "{mode:?}");
        assert!(dst[row1.len()..].iter().all(|value| *value == GUARD));
    }
}

#[test]
fn gate_mask_by_threshold_row_matches_scalar_oracle_for_tail_widths() {
    for len in [0usize, 1, 2, 7, 16, 17, 31, 32, 33] {
        let gradient: Vec<u8> = (0..len)
            .map(|index| ((index * 37 + 11) & 0xff) as u8)
            .collect();
        for min_gradient in [0u8, 1, 63, 127, 255] {
            let mut mask: Vec<u8> = (0..len)
                .map(|index| if index % 3 == 0 { 255 } else { 17 })
                .collect();
            let mut expected = mask.clone();
            if min_gradient != 0 {
                for (mask, gradient) in expected.iter_mut().zip(gradient.iter().copied()) {
                    if gradient < min_gradient {
                        *mask = 0;
                    }
                }
            }
            gate_mask_by_threshold_row(&mut mask, &gradient, min_gradient);
            assert_eq!(mask, expected, "len {len}, min_gradient {min_gradient}");
        }
    }
}

#[test]
fn border_row_policies_match_documented_coordinate_semantics() {
    let row = [10u8, 20, 30, 40];
    let coords = [-5isize, -2, -1, 0, 1, 2, 3, 4, 5, 8];

    let clamp_expected = [0, 0, 0, 0, 1, 2, 3, 3, 3, 3];
    for (coord, expected) in coords.into_iter().zip(clamp_expected) {
        assert_eq!(
            border_sample_1d(BorderRowPolicy::Clamp, coord, row.len()),
            BorderSample::Index(expected),
            "clamp coord {coord}"
        );
        assert_eq!(
            border_sample_1d(BorderRowPolicy::Replicate, coord, row.len()),
            BorderSample::Index(expected),
            "replicate coord {coord}"
        );
    }

    let reflect_expected = [1, 2, 1, 0, 1, 2, 3, 2, 1, 2];
    for (coord, expected) in coords.into_iter().zip(reflect_expected) {
        assert_eq!(
            border_sample_1d(BorderRowPolicy::Reflect, coord, row.len()),
            BorderSample::Index(expected),
            "reflect coord {coord}"
        );
    }

    for coord in [-2isize, -1, 4, 5] {
        assert_eq!(
            border_sample_1d(BorderRowPolicy::Constant(77), coord, row.len()),
            BorderSample::Constant(77),
            "constant coord {coord}"
        );
        assert_eq!(
            border_sample_1d(BorderRowPolicy::Skip, coord, row.len()),
            BorderSample::Skip,
            "skip coord {coord}"
        );
    }
    assert_eq!(
        border_value_u8(BorderRowPolicy::Reflect, -1, &row),
        Some(20)
    );
    assert_eq!(
        border_value_u8(BorderRowPolicy::Constant(77), -1, &row),
        Some(77)
    );
    assert_eq!(border_value_u8(BorderRowPolicy::Skip, -1, &row), None);
    assert_eq!(
        border_index_1d(BorderRowPolicy::Constant(77), -1, row.len()),
        None
    );
    assert_eq!(
        border_sample_1d(BorderRowPolicy::Clamp, 0, 0),
        BorderSample::Skip
    );
    assert_eq!(
        border_sample_1d(BorderRowPolicy::Constant(77), 0, 0),
        BorderSample::Constant(77)
    );
}

#[test]
fn border_row_policies_match_scalar_reference_for_supported_widths() {
    fn reflect_index_scalar(mut coord: isize, len: usize) -> usize {
        if len <= 1 {
            return 0;
        }
        let max_coord = len as isize - 1;
        while coord < 0 || coord > max_coord {
            if coord < 0 {
                coord = -coord;
            }
            if coord > max_coord {
                coord = max_coord * 2 - coord;
            }
        }
        coord as usize
    }

    fn value_scalar(policy: BorderRowPolicy, coord: isize, row: &[u8]) -> Option<u8> {
        if row.is_empty() {
            return match policy {
                BorderRowPolicy::Constant(value) => Some(value),
                BorderRowPolicy::Clamp
                | BorderRowPolicy::Reflect
                | BorderRowPolicy::Replicate
                | BorderRowPolicy::Skip => None,
            };
        }
        if (0..row.len() as isize).contains(&coord) {
            return Some(row[coord as usize]);
        }
        match policy {
            BorderRowPolicy::Clamp | BorderRowPolicy::Replicate => {
                Some(row[coord.clamp(0, row.len() as isize - 1) as usize])
            }
            BorderRowPolicy::Constant(value) => Some(value),
            BorderRowPolicy::Reflect => Some(row[reflect_index_scalar(coord, row.len())]),
            BorderRowPolicy::Skip => None,
        }
    }

    let policies = [
        BorderRowPolicy::Clamp,
        BorderRowPolicy::Constant(77),
        BorderRowPolicy::Reflect,
        BorderRowPolicy::Replicate,
        BorderRowPolicy::Skip,
    ];
    for width in [0usize, 1, 2, 3, 4, 7] {
        let row: Vec<u8> = (0..width)
            .map(|index| ((index * 31 + 17) & 0xff) as u8)
            .collect();
        for policy in policies {
            for coord in -12isize..=12 {
                assert_eq!(
                    border_value_u8(policy, coord, &row),
                    value_scalar(policy, coord, &row),
                    "policy {policy:?}, width {width}, coord {coord}"
                );
            }
        }
    }
}

#[test]
fn neighborhood_3x3_u8_clamp_matches_edge_replicated_oracle() {
    for width in [0usize, 1, 2, 3, 7, 16, 17] {
        let row0: Vec<u8> = (0..width).map(|x| (x as u8).wrapping_mul(3)).collect();
        let row1: Vec<u8> = (0..width)
            .map(|x| (x as u8).wrapping_mul(5).wrapping_add(1))
            .collect();
        let row2: Vec<u8> = (0..width)
            .map(|x| (x as u8).wrapping_mul(7).wrapping_add(2))
            .collect();
        if width == 0 {
            assert_eq!(
                neighborhood_3x3_u8_clamp(&row0, &row1, &row2, 0, width),
                None
            );
            continue;
        }
        for x in 0..width {
            let left = x.saturating_sub(1);
            let right = (x + 1).min(width - 1);
            let expected = Neighborhood3x3U8 {
                values: [
                    row0[left],
                    row0[x],
                    row0[right],
                    row1[left],
                    row1[x],
                    row1[right],
                    row2[left],
                    row2[x],
                    row2[right],
                ],
            };
            assert_eq!(
                neighborhood_3x3_u8_clamp(&row0, &row1, &row2, x, width),
                Some(expected),
                "width {width}, x {x}"
            );
        }
    }
}
