use crate::row_kernels::simd::{
    GRADIENT_LANES, PortableSimdAcceleration, U8_LANES, absdiff_u8, acceleration,
    binary_morphology_3x3_u8_inner_row, clamp_u8, cross_sharpen_3x3_u8_clamp_interior,
    downscale_area_half_u8_prefix, downscale_nearest_half_u8_prefix, equal_mask,
    gradient_3x3_magnitude_u8_clamp_interior, gradient_is_preferred, greater_than_mask,
    horizontal_binomial_3tap_u16, horizontal_box_3tap_u16, is_hardware_accelerated,
    is_preferred_u8_backend, masked_saturating_add_else_sub_u8_prefix, max_u8,
    median_3x3_u8_clamp_interior, min_u8, packed_luma_is_preferred, packed_luma_row_rounded,
    range_mask, saturating_add_u8, saturating_sub_constant_u8_prefix, saturating_sub_u8,
    threshold_luma, vertical_binomial_3tap_u16_to_u8, vertical_box_3tap_u16_to_u8,
};
use crate::{
    BinaryMorphology3x3Mode, Gradient3x3MagnitudeMode, PackedChannels, packed_rgb_offsets,
};

const WIDTHS: [usize; 14] = [0, 1, 2, 7, 15, 16, 17, 31, 32, 33, 47, 63, 64, 257];
const GUARD: u8 = 0xA5;
type BinaryKernel = fn(&[u8], &[u8], &mut [u8]) -> usize;
type BinaryOracle = fn(u8, u8) -> u8;

fn pattern(len: usize, salt: usize) -> Vec<u8> {
    (0..len)
        .map(|index| {
            index
                .wrapping_mul(73)
                .wrapping_add(index.wrapping_mul(index).wrapping_mul(19))
                .wrapping_add(salt * 41) as u8
        })
        .collect()
}

fn gradient_oracle(
    mode: Gradient3x3MagnitudeMode,
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    x: usize,
) -> u8 {
    let left = x.saturating_sub(1);
    let right = (x + 1).min(row0.len() - 1);
    let tl = i16::from(row0[left]);
    let tc = i16::from(row0[x]);
    let tr = i16::from(row0[right]);
    let ml = i16::from(row1[left]);
    let mr = i16::from(row1[right]);
    let bl = i16::from(row2[left]);
    let bc = i16::from(row2[x]);
    let br = i16::from(row2[right]);
    let (gx, gy, divisor) = match mode {
        Gradient3x3MagnitudeMode::Sobel => (
            tr + 2 * mr + br - tl - 2 * ml - bl,
            bl + 2 * bc + br - tl - 2 * tc - tr,
            4,
        ),
        Gradient3x3MagnitudeMode::Prewitt => {
            (tr + mr + br - tl - ml - bl, bl + bc + br - tl - tc - tr, 3)
        }
        Gradient3x3MagnitudeMode::Scharr => (
            3 * tr + 10 * mr + 3 * br - 3 * tl - 10 * ml - 3 * bl,
            3 * bl + 10 * bc + 3 * br - 3 * tl - 10 * tc - 3 * tr,
            16,
        ),
    };
    ((gx.unsigned_abs() + gy.unsigned_abs()) / divisor).min(255) as u8
}

fn assert_guard(dst: &[u8], width: usize) {
    assert!(
        dst[width..].iter().all(|value| *value == GUARD),
        "kernel wrote beyond visible width {width}"
    );
}

#[test]
fn portable_simd_capability_is_truthful_and_arch_backends_keep_priority() {
    let expected_hardware = cfg!(any(
        target_feature = "sse2",
        target_feature = "simd128",
        all(target_feature = "neon", target_arch = "aarch64")
    ));
    assert_eq!(is_hardware_accelerated(), expected_hardware);
    assert_eq!(
        acceleration(),
        if expected_hardware {
            PortableSimdAcceleration::Hardware
        } else {
            PortableSimdAcceleration::ScalarFallback
        }
    );

    let explicit_backend_has_priority = cfg!(any(
        all(
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64")
        ),
        all(feature = "neon", target_arch = "aarch64")
    ));
    assert_eq!(
        is_preferred_u8_backend(),
        expected_hardware && !explicit_backend_has_priority
    );
    assert_eq!(
        gradient_is_preferred(),
        expected_hardware
            && !explicit_backend_has_priority
            && cfg!(target_endian = "little")
            && !cfg!(any(
                target_feature = "sse2",
                all(target_arch = "aarch64", target_feature = "neon")
            ))
    );
    assert_eq!(U8_LANES, 16);
    assert_eq!(
        packed_luma_is_preferred(),
        cfg!(any(
            target_feature = "ssse3",
            target_feature = "simd128",
            all(target_feature = "neon", target_arch = "aarch64")
        ))
    );
}

#[test]
fn portable_threshold_and_comparison_masks_match_scalar_for_edges_and_tails() {
    for width in WIDTHS {
        let src = pattern(width, 3);

        for level in [0, 1, 17, 127, 128, 254, 255] {
            let mut dst = vec![GUARD; width + 9];
            assert_eq!(threshold_luma(level, &src, &mut dst[..width]), width);
            let expected: Vec<_> = src
                .iter()
                .map(|value| 0u8.wrapping_sub((*value >= level) as u8))
                .collect();
            assert_eq!(
                &dst[..width],
                expected,
                "threshold width={width} level={level}"
            );
            assert_guard(&dst, width);
        }

        for (min_value, max_value) in [(0, 255), (0, 0), (17, 199), (128, 128), (255, 0)] {
            let mut dst = vec![GUARD; width + 9];
            assert_eq!(
                range_mask(min_value, max_value, &src, &mut dst[..width]),
                width
            );
            let expected: Vec<_> = src
                .iter()
                .map(|value| 0u8.wrapping_sub((min_value <= *value && *value <= max_value) as u8))
                .collect();
            assert_eq!(
                &dst[..width],
                expected,
                "range width={width} min={min_value} max={max_value}"
            );
            assert_guard(&dst, width);
        }

        for value in [0, 1, 127, 128, 254, 255] {
            let mut equal_dst = vec![GUARD; width + 9];
            assert_eq!(equal_mask(value, &src, &mut equal_dst[..width]), width);
            let expected_equal: Vec<_> = src
                .iter()
                .map(|src| 0u8.wrapping_sub((*src == value) as u8))
                .collect();
            assert_eq!(
                &equal_dst[..width],
                expected_equal,
                "equal width={width} value={value}"
            );
            assert_guard(&equal_dst, width);

            let mut greater_dst = vec![GUARD; width + 9];
            assert_eq!(
                greater_than_mask(value, &src, &mut greater_dst[..width]),
                width
            );
            let expected_greater: Vec<_> = src
                .iter()
                .map(|src| 0u8.wrapping_sub((*src > value) as u8))
                .collect();
            assert_eq!(
                &greater_dst[..width],
                expected_greater,
                "greater width={width} value={value}"
            );
            assert_guard(&greater_dst, width);
        }
    }
}

#[test]
fn portable_packed_luma_vector_prefix_matches_rounded_rec601() {
    for channels in [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ] {
        let bytes_per_pixel = channels.bytes_per_pixel();
        let (r, g, b) = packed_rgb_offsets(channels);
        for width in WIDTHS {
            let src = pattern(width * bytes_per_pixel, bytes_per_pixel + width);
            let mut dst = vec![GUARD; width + 9];
            let written = packed_luma_row_rounded(channels, width, &src, &mut dst[..width]);
            assert_eq!(written, width / GRADIENT_LANES * GRADIENT_LANES);
            for (x, output) in dst[..written].iter().copied().enumerate() {
                let pixel = &src[x * bytes_per_pixel..(x + 1) * bytes_per_pixel];
                let expected = ((77 * u16::from(pixel[r])
                    + 150 * u16::from(pixel[g])
                    + 29 * u16::from(pixel[b])
                    + 128)
                    >> 8) as u8;
                assert_eq!(
                    output, expected,
                    "channels={channels:?} width={width} x={x}"
                );
            }
            assert!(dst[written..].iter().all(|value| *value == GUARD));
        }
    }
}

#[test]
fn portable_half_downscale_prefixes_match_scalar_for_tail_widths() {
    for width in WIDTHS {
        let row0 = pattern(width * 2, width + 43);
        let row1 = pattern(width * 2, width + 47);

        let mut nearest = vec![GUARD; width + 9];
        let written = downscale_nearest_half_u8_prefix(&row0, &mut nearest[..width]);
        assert_eq!(written, width / U8_LANES * U8_LANES);
        for (x, output) in nearest.iter_mut().enumerate().take(width).skip(written) {
            *output = row0[x * 2];
        }
        let expected_nearest = (0..width).map(|x| row0[x * 2]).collect::<Vec<_>>();
        assert_eq!(&nearest[..width], expected_nearest, "nearest width={width}");
        assert_guard(&nearest, width);

        let mut area = vec![GUARD; width + 9];
        let written = downscale_area_half_u8_prefix(&row0, &row1, &mut area[..width]);
        assert_eq!(written, width / U8_LANES * U8_LANES);
        for (x, output) in area.iter_mut().enumerate().take(width).skip(written) {
            let sx = x * 2;
            let sum = u16::from(row0[sx])
                + u16::from(row0[sx + 1])
                + u16::from(row1[sx])
                + u16::from(row1[sx + 1]);
            *output = ((sum + 2) >> 2) as u8;
        }
        let expected_area = (0..width)
            .map(|x| {
                let sx = x * 2;
                let sum = u16::from(row0[sx])
                    + u16::from(row0[sx + 1])
                    + u16::from(row1[sx])
                    + u16::from(row1[sx + 1]);
                ((sum + 2) >> 2) as u8
            })
            .collect::<Vec<_>>();
        assert_eq!(&area[..width], expected_area, "area width={width}");
        assert_guard(&area, width);
    }
}

#[test]
fn portable_binary_and_clamp_rows_match_scalar_for_edges_and_tails() {
    for width in WIDTHS {
        let lhs = pattern(width, 7);
        let rhs = pattern(width, 11);

        let cases: [(&str, BinaryKernel, BinaryOracle); 5] = [
            ("absdiff", absdiff_u8, u8::abs_diff),
            ("saturating-add", saturating_add_u8, u8::saturating_add),
            ("saturating-sub", saturating_sub_u8, u8::saturating_sub),
            ("min", min_u8, u8::min),
            ("max", max_u8, u8::max),
        ];
        for (name, kernel, oracle) in cases {
            let mut dst = vec![GUARD; width + 9];
            assert_eq!(kernel(&lhs, &rhs, &mut dst[..width]), width);
            let expected: Vec<_> = lhs
                .iter()
                .copied()
                .zip(rhs.iter().copied())
                .map(|(lhs, rhs)| oracle(lhs, rhs))
                .collect();
            assert_eq!(&dst[..width], expected, "{name} width={width}");
            assert_guard(&dst, width);
        }

        for (low, high) in [(0, 255), (20, 211), (128, 128), (240, 17)] {
            let mut dst = vec![GUARD; width + 9];
            assert_eq!(clamp_u8(low, high, &lhs, &mut dst[..width]), width);
            let (normalized_low, normalized_high) = if low <= high {
                (low, high)
            } else {
                (high, low)
            };
            let expected: Vec<_> = lhs
                .iter()
                .map(|value| (*value).clamp(normalized_low, normalized_high))
                .collect();
            assert_eq!(
                &dst[..width],
                expected,
                "clamp width={width} low={low} high={high}"
            );
            assert_guard(&dst, width);
        }
    }
}

#[test]
fn portable_in_place_saturating_rows_match_scalar_for_vector_tails() {
    for len in [0usize, 1, 15, 16, 17, 31, 32, 47, 64, 79] {
        let original: Vec<u8> = (0..len)
            .map(|index| ((index * 37 + 11) & 0xff) as u8)
            .collect();
        let mask: Vec<u8> = (0..len)
            .map(|index| if index % 3 == 0 { 0 } else { (index + 1) as u8 })
            .collect();

        let mut decay = original.clone();
        let start = saturating_sub_constant_u8_prefix(&mut decay, 29);
        for value in &mut decay[start..] {
            *value = value.saturating_sub(29);
        }
        let expected_decay: Vec<u8> = original
            .iter()
            .map(|value| value.saturating_sub(29))
            .collect();
        assert_eq!(decay, expected_decay, "decay length {len}");

        let mut trail = original.clone();
        let start = masked_saturating_add_else_sub_u8_prefix(&mask, &mut trail, 43, 17);
        for (mask, value) in mask[start..].iter().zip(&mut trail[start..]) {
            *value = if *mask == 0 {
                value.saturating_sub(17)
            } else {
                value.saturating_add(43)
            };
        }
        let expected_trail: Vec<u8> = original
            .iter()
            .zip(&mask)
            .map(|(value, mask)| {
                if *mask == 0 {
                    value.saturating_sub(17)
                } else {
                    value.saturating_add(43)
                }
            })
            .collect();
        assert_eq!(trail, expected_trail, "trail length {len}");
    }
}

#[test]
fn portable_cross_sharpen_interior_matches_scalar_for_offsets_and_tails() {
    for len in [0usize, 1, 2, 9, 16, 17, 18, 25, 33, 65, 257] {
        let row0 = pattern(len, 3);
        let row1 = pattern(len, 5);
        let row2 = pattern(len, 7);
        for offset in [-1_000, -17, 0, 23, 1_000, 40_000] {
            let mut actual = vec![GUARD; len];
            let start =
                cross_sharpen_3x3_u8_clamp_interior(&row0, &row1, &row2, &mut actual, offset);
            for (x, value) in actual
                .iter_mut()
                .enumerate()
                .take(len.saturating_sub(1))
                .skip(start)
            {
                *value = cross_sharpen_oracle(&row0, &row1, &row2, x, offset);
            }
            if len > 0 {
                assert_eq!(actual[0], GUARD, "left edge length {len}");
                actual[0] = cross_sharpen_oracle(&row0, &row1, &row2, 0, offset);
            }
            if len > 1 {
                assert_eq!(actual[len - 1], GUARD, "right edge length {len}");
                actual[len - 1] = cross_sharpen_oracle(&row0, &row1, &row2, len - 1, offset);
            }
            let expected: Vec<u8> = (0..len)
                .map(|x| cross_sharpen_oracle(&row0, &row1, &row2, x, offset))
                .collect();
            assert_eq!(actual, expected, "length {len} offset {offset}");
        }
    }
}

fn cross_sharpen_oracle(row0: &[u8], row1: &[u8], row2: &[u8], x: usize, offset: i32) -> u8 {
    let left = x.saturating_sub(1);
    let right = x.saturating_add(1).min(row1.len().saturating_sub(1));
    (i32::from(row1[x]) * 5
        - i32::from(row0[x])
        - i32::from(row1[left])
        - i32::from(row1[right])
        - i32::from(row2[x])
        + offset)
        .clamp(0, 255) as u8
}

#[test]
fn portable_median_and_binary_morphology_interiors_match_tail_oracles() {
    for len in [3usize, 17, 18, 19, 31, 34, 35, 49, 66, 67] {
        let row0 = pattern(len, 101);
        let row1 = pattern(len, 103);
        let row2 = pattern(len, 107);

        let mut median = vec![GUARD; len];
        let median_end = median_3x3_u8_clamp_interior(&row0, &row1, &row2, &mut median);
        for x in median_end..len.saturating_sub(1) {
            let mut values = [
                row0[x - 1],
                row0[x],
                row0[x + 1],
                row1[x - 1],
                row1[x],
                row1[x + 1],
                row2[x - 1],
                row2[x],
                row2[x + 1],
            ];
            values.sort_unstable();
            median[x] = values[4];
        }
        for x in 1..len.saturating_sub(1) {
            let mut values = [
                row0[x - 1],
                row0[x],
                row0[x + 1],
                row1[x - 1],
                row1[x],
                row1[x + 1],
                row2[x - 1],
                row2[x],
                row2[x + 1],
            ];
            values.sort_unstable();
            assert_eq!(median[x], values[4], "median len={len} x={x}");
        }
        assert_eq!(median.first().copied(), Some(GUARD));
        assert_eq!(median.last().copied(), Some(GUARD));

        let prev: Vec<u8> = row0
            .iter()
            .enumerate()
            .map(|(x, value)| if x % 3 == 0 { *value } else { 0 })
            .collect();
        let curr: Vec<u8> = row1
            .iter()
            .enumerate()
            .map(|(x, value)| if x % 5 == 0 { *value } else { 0 })
            .collect();
        let next: Vec<u8> = row2
            .iter()
            .enumerate()
            .map(|(x, value)| if x % 7 == 0 { *value } else { 0 })
            .collect();
        for mode in [
            BinaryMorphology3x3Mode::Dilate,
            BinaryMorphology3x3Mode::Erode,
            BinaryMorphology3x3Mode::Gradient,
        ] {
            let mut actual = vec![GUARD; len];
            let end = binary_morphology_3x3_u8_inner_row(mode, &prev, &curr, &next, &mut actual);
            for (x, value) in actual
                .iter_mut()
                .enumerate()
                .take(len.saturating_sub(1))
                .skip(end)
            {
                *value = binary_morphology_oracle(mode, &prev, &curr, &next, x);
            }
            for (x, value) in actual
                .iter()
                .enumerate()
                .take(len.saturating_sub(1))
                .skip(1)
            {
                assert_eq!(
                    *value,
                    binary_morphology_oracle(mode, &prev, &curr, &next, x),
                    "morphology {mode:?} len={len} x={x}"
                );
            }
            assert_eq!(actual.first().copied(), Some(GUARD));
            assert_eq!(actual.last().copied(), Some(GUARD));
        }
    }
}

fn binary_morphology_oracle(
    mode: BinaryMorphology3x3Mode,
    prev: &[u8],
    curr: &[u8],
    next: &[u8],
    x: usize,
) -> u8 {
    let values = [
        prev[x - 1],
        prev[x],
        prev[x + 1],
        curr[x - 1],
        curr[x],
        curr[x + 1],
        next[x - 1],
        next[x],
        next[x + 1],
    ];
    let dilated = values.iter().any(|value| *value != 0);
    let eroded = values.iter().all(|value| *value != 0);
    0u8.wrapping_sub(match mode {
        BinaryMorphology3x3Mode::Dilate => dilated,
        BinaryMorphology3x3Mode::Erode => eroded,
        BinaryMorphology3x3Mode::Gradient => dilated && !eroded,
    } as u8)
}

#[test]
fn public_pointwise_dispatch_matches_scalar_and_preserves_row_stride_padding() {
    let width = U8_LANES * 2 + 5;
    let stride = width + 13;
    let rows = 7;
    let mut src = vec![0xCC; rows * stride];
    let mut dst = vec![GUARD; rows * stride];
    for row in 0..rows {
        let visible = pattern(width, row + 17);
        src[row * stride..row * stride + width].copy_from_slice(&visible);
    }

    for row in 0..rows {
        let offset = row * stride;
        crate::threshold_luma_native_row(
            123,
            &src[offset..offset + width],
            &mut dst[offset..offset + width],
        );
    }

    for row in 0..rows {
        let offset = row * stride;
        for x in 0..width {
            assert_eq!(
                dst[offset + x],
                0u8.wrapping_sub((src[offset + x] >= 123) as u8),
                "row={row} x={x}"
            );
        }
        assert!(
            dst[offset + width..offset + stride]
                .iter()
                .all(|value| *value == GUARD),
            "row {row} padding was modified"
        );
    }
}

#[test]
fn portable_gradient_interior_matches_public_scalar_oracle_and_preserves_edges() {
    for mode in [
        Gradient3x3MagnitudeMode::Sobel,
        Gradient3x3MagnitudeMode::Prewitt,
        Gradient3x3MagnitudeMode::Scharr,
    ] {
        for width in (0usize..=40).chain([47, 48, 49, 63, 64, 65, 257]) {
            let row0 = pattern(width, 23);
            let row1 = pattern(width, 29);
            let row2 = pattern(width, 31);
            let expected = (0..width)
                .map(|x| gradient_oracle(mode, &row0, &row1, &row2, x))
                .collect::<Vec<_>>();
            let mut actual = vec![GUARD; width];
            let end = gradient_3x3_magnitude_u8_clamp_interior(
                mode,
                &row0,
                &row1,
                &row2,
                width,
                &mut actual,
            );
            assert_eq!(actual.first().copied(), expected.first().map(|_| GUARD));
            if end > 1 {
                assert_eq!(&actual[1..end], &expected[1..end], "{mode:?} width={width}");
            }
            assert!(actual[end..].iter().all(|value| *value == GUARD));
            assert_eq!((end.saturating_sub(1)) % GRADIENT_LANES, 0);
        }
    }
}

#[test]
fn portable_horizontal_three_tap_rows_match_clamped_scalar_oracles() {
    for width in WIDTHS {
        let src = pattern(width, 37);
        for (center_weight, kernel) in [
            (
                1u16,
                horizontal_box_3tap_u16 as fn(&[u8], &mut [u16]) -> usize,
            ),
            (2u16, horizontal_binomial_3tap_u16),
        ] {
            let mut dst = vec![u16::MAX; width + 9];
            assert_eq!(kernel(&src, &mut dst[..width]), width);
            let expected = (0..width)
                .map(|x| {
                    let left = x.saturating_sub(1);
                    let right = (x + 1).min(width - 1);
                    u16::from(src[left]) + center_weight * u16::from(src[x]) + u16::from(src[right])
                })
                .collect::<Vec<_>>();
            assert_eq!(
                &dst[..width],
                expected,
                "weight={center_weight} width={width}"
            );
            assert!(dst[width..].iter().all(|value| *value == u16::MAX));
        }
    }
}

#[test]
fn portable_vertical_three_tap_rows_match_exact_division_oracles() {
    for width in WIDTHS {
        let row0 = (0..width)
            .map(|x| (x.wrapping_mul(137).wrapping_add(11) % 766) as u16)
            .collect::<Vec<_>>();
        let row1 = (0..width)
            .map(|x| (x.wrapping_mul(251).wrapping_add(73) % 766) as u16)
            .collect::<Vec<_>>();
        let row2 = (0..width)
            .map(|x| (x.wrapping_mul(89).wrapping_add(193) % 766) as u16)
            .collect::<Vec<_>>();
        for (binomial, kernel) in [
            (
                false,
                vertical_box_3tap_u16_to_u8 as fn(&[u16], &[u16], &[u16], &mut [u8]) -> usize,
            ),
            (true, vertical_binomial_3tap_u16_to_u8),
        ] {
            let mut dst = vec![GUARD; width + 9];
            assert_eq!(kernel(&row0, &row1, &row2, &mut dst[..width]), width);
            let expected = (0..width)
                .map(|x| {
                    if binomial {
                        ((row0[x] + 2 * row1[x] + row2[x] + 8) >> 4) as u8
                    } else {
                        ((row0[x] + row1[x] + row2[x] + 4) / 9).min(255) as u8
                    }
                })
                .collect::<Vec<_>>();
            assert_eq!(&dst[..width], expected, "binomial={binomial} width={width}");
            assert_guard(&dst, width);
        }
    }
}

#[test]
fn public_mask_and_absdiff_dispatches_cover_non_vector_tail_widths() {
    let width = U8_LANES * 3 + 7;
    let lhs = pattern(width, 23);
    let rhs = pattern(width, 29);

    let mut range = vec![GUARD; width + 5];
    assert_eq!(
        crate::range_mask_u8_row(31, 201, width, &lhs, &mut range).expect("range mask"),
        width
    );
    for x in 0..width {
        assert_eq!(
            range[x],
            0u8.wrapping_sub((31 <= lhs[x] && lhs[x] <= 201) as u8)
        );
    }
    assert_guard(&range, width);

    let mut equal = vec![GUARD; width + 5];
    assert_eq!(
        crate::equal_mask_u8_row(127, width, &lhs, &mut equal).expect("equality mask"),
        width
    );
    for x in 0..width {
        assert_eq!(equal[x], 0u8.wrapping_sub((lhs[x] == 127) as u8));
    }
    assert_guard(&equal, width);

    let mut greater = vec![GUARD; width + 5];
    assert_eq!(
        crate::greater_than_mask_u8_row(127, width, &lhs, &mut greater).expect("greater-than mask"),
        width
    );
    for x in 0..width {
        assert_eq!(greater[x], 0u8.wrapping_sub((lhs[x] > 127) as u8));
    }
    assert_guard(&greater, width);

    let mut diff = vec![GUARD; width + 5];
    assert_eq!(
        crate::abs_diff_u8_row(width, &lhs, &rhs, &mut diff).expect("absdiff"),
        width
    );
    for x in 0..width {
        assert_eq!(diff[x], lhs[x].abs_diff(rhs[x]));
    }
    assert_guard(&diff, width);
}
