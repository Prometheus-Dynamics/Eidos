use super::*;
use eidos_core::{
    BufferPool, FrameMeta, MediaFormat, Resolution, Rgb8, Rgba8, plane_layout_with_stride,
};
use smallvec::smallvec;
use std::sync::Arc;
use styx::core::buffer::ExternalBacking;

struct GpuOnlyBacking;

impl ExternalBacking for GpuOnlyBacking {
    fn plane_data(&self, _index: usize) -> Option<&[u8]> {
        None
    }

    fn residency(&self) -> FrameResidency {
        FrameResidency::GpuTexture
    }
}

fn frame(fourcc: FourCc, width: u32, height: u32, stride: usize) -> FrameLease {
    frame_with_mutability(fourcc, width, height, stride, FrameMutability::Mutable)
}

fn frame_with_mutability(
    fourcc: FourCc,
    width: u32,
    height: u32,
    stride: usize,
    mutability: FrameMutability,
) -> FrameLease {
    let resolution = Resolution::new(width, height).expect("resolution");
    let format = MediaFormat::new(fourcc, resolution, ColorSpace::Srgb);
    let layout = plane_layout_with_stride(resolution.width, resolution.height, stride);
    let pool = BufferPool::with_limits(1, layout.len, 1);
    FrameLease::single_plane(
        FrameMeta::new(format, 0).with_mutability(mutability),
        pool.lease(),
        layout.len,
        stride,
    )
}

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
fn fill_rows_match_expected_values_for_tail_widths() {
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
fn sparse_apply_mask_row_matches_scalar_oracle_for_tail_widths() {
    for len in [0usize, 1, 2, 7, 15, 16, 17, 31, 32, 33, 47] {
        let src: Vec<u8> = (0..len)
            .map(|index| {
                if index % 5 == 0 {
                    0
                } else {
                    ((index * 23 + 19) & 0xff) as u8
                }
            })
            .collect();
        for value in [0u8, 255] {
            let mut dst: Vec<u8> = (0..len)
                .map(|index| ((index * 17 + 3) & 0xff) as u8)
                .collect();
            let mut expected = dst.clone();
            let mut expected_changed = 0u32;
            for (src, dst) in src.iter().copied().zip(expected.iter_mut()) {
                if src != 0 {
                    *dst = value;
                    expected_changed += 1;
                }
            }
            let changed = sparse_apply_mask_row(&src, &mut dst, value);
            assert_eq!(changed, expected_changed, "len {len}, value {value}");
            assert_eq!(dst, expected, "len {len}, value {value}");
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
fn threshold_luma_strided_row_matches_scalar_oracle_for_tail_widths() {
    for width in [0usize, 1, 2, 7, 15, 16, 17, 31, 32, 33, 47] {
        let src: Vec<u8> = (0..width * 2)
            .map(|index| ((index * 19 + 7) & 0xff) as u8)
            .collect();
        for level in [0u8, 1, 127, 128, 255] {
            let mut dst = vec![0xA5; width];
            threshold_luma_strided_row(level, 2, width, &src, &mut dst);
            let expected: Vec<u8> = (0..width)
                .map(|x| 0u8.wrapping_sub((src[x * 2] >= level) as u8))
                .collect();
            assert_eq!(dst, expected, "width {width}, level {level}");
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

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[test]
fn neon_packed4_blend_rows_match_scalar_oracles_for_tail_widths() {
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
        for width in [0usize, 1, 2, 3, 7, 8, 9, 15, 16, 17, 31, 32, 33, 49] {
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

fn gradient_3x3_oracle(
    mode: Gradient3x3MagnitudeMode,
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    x: usize,
    len: usize,
) -> u8 {
    let left = x.saturating_sub(1);
    let right = (x + 1).min(len.saturating_sub(1));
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
            (tr + 2 * mr + br) - (tl + 2 * ml + bl),
            (bl + 2 * bc + br) - (tl + 2 * tc + tr),
            4u16,
        ),
        Gradient3x3MagnitudeMode::Prewitt => (
            (tr + mr + br) - (tl + ml + bl),
            (bl + bc + br) - (tl + tc + tr),
            3u16,
        ),
        Gradient3x3MagnitudeMode::Scharr => (
            (3 * tr + 10 * mr + 3 * br) - (3 * tl + 10 * ml + 3 * bl),
            (3 * bl + 10 * bc + 3 * br) - (3 * tl + 10 * tc + 3 * tr),
            16u16,
        ),
    };
    ((gx.unsigned_abs() + gy.unsigned_abs()) / divisor).min(255) as u8
}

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

fn hysteresis_mask_oracle(prev: &[u8], current: &[u8], next: &[u8], width: usize, x: usize) -> u8 {
    if current[x] == 2 {
        return 255;
    }
    if current[x] != 1 {
        return 0;
    }
    let x0 = x.saturating_sub(1);
    let x1 = x.saturating_add(1).min(width.saturating_sub(1));
    let keep =
        prev[x0..=x1].contains(&2) || current[x0..=x1].contains(&2) || next[x0..=x1].contains(&2);
    0u8.wrapping_sub(keep as u8)
}

fn threshold_state_oracle(delta: u8, low: u8, high: u8) -> u8 {
    if delta >= high {
        2
    } else if delta >= low {
        1
    } else {
        0
    }
}

#[test]
fn sum_abs_diff_native_row_matches_scalar_oracle_for_tail_widths() {
    let prev: Vec<u8> = (0..45)
        .map(|index| ((index * 31 + 13) & 0xff) as u8)
        .collect();
    let current: Vec<u8> = (0..45)
        .map(|index| ((index * 7 + 101) & 0xff) as u8)
        .collect();
    let expected = prev
        .iter()
        .zip(current.iter())
        .map(|(prev, current)| u64::from(current.abs_diff(*prev)))
        .sum::<u64>();
    assert_eq!(sum_abs_diff_native_row(&prev, &current), expected);
}

#[test]
fn sum_abs_diff_packed_luma_row_matches_scalar_oracle_for_tail_widths() {
    for channels in [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ] {
        let bpp = channels.bytes_per_pixel();
        let (r, g, b) = packed_rgb_offsets(channels);
        for width in 0usize..96 {
            let prev: Vec<u8> = (0..width * bpp)
                .map(|index| ((index * 23 + width * 7 + bpp * 11) & 0xff) as u8)
                .collect();
            let current: Vec<u8> = (0..width * bpp)
                .map(|index| ((index * 41 + width * 3 + bpp * 17) & 0xff) as u8)
                .collect();
            let expected = prev
                .chunks_exact(bpp)
                .zip(current.chunks_exact(bpp))
                .map(|(prev, current)| {
                    let prev_luma = packed_luma_rgb(prev[r], prev[g], prev[b]);
                    let current_luma = packed_luma_rgb(current[r], current[g], current[b]);
                    u64::from(current_luma.abs_diff(prev_luma))
                })
                .sum::<u64>();
            assert_eq!(
                sum_abs_diff_packed_luma_row(channels, width, &prev, &current),
                expected,
                "channels {channels:?}, width {width}"
            );
        }
    }
}

#[test]
fn abs_diff_packed_luma_row_matches_scalar_oracle_for_tail_widths() {
    for channels in [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ] {
        let bpp = channels.bytes_per_pixel();
        let (r, g, b) = packed_rgb_offsets(channels);
        for width in 0usize..96 {
            let prev: Vec<u8> = (0..width * bpp)
                .map(|index| ((index * 23 + width * 7 + bpp * 11) & 0xff) as u8)
                .collect();
            let current: Vec<u8> = (0..width * bpp)
                .map(|index| ((index * 41 + width * 3 + bpp * 17) & 0xff) as u8)
                .collect();
            let expected = prev
                .chunks_exact(bpp)
                .zip(current.chunks_exact(bpp))
                .map(|(prev, current)| {
                    let prev_luma = packed_luma_rgb(prev[r], prev[g], prev[b]);
                    let current_luma = packed_luma_rgb(current[r], current[g], current[b]);
                    current_luma.abs_diff(prev_luma)
                })
                .collect::<Vec<u8>>();
            let mut dst = vec![0u8; width];
            abs_diff_packed_luma_row(channels, width, &prev, &current, &mut dst);
            assert_eq!(dst, expected, "channels {channels:?}, width {width}");
        }
    }
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[test]
fn neon_sum_abs_diff_packed_luma_row_matches_scalar_oracle_for_tail_widths() {
    for channels in [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ] {
        let bpp = channels.bytes_per_pixel();
        let (r, g, b) = packed_rgb_offsets(channels);
        for width in [0usize, 1, 2, 7, 15, 16, 17, 31, 32, 33, 47, 95] {
            let prev: Vec<u8> = (0..width * bpp)
                .map(|index| ((index * 23 + width * 7 + bpp * 11) & 0xff) as u8)
                .collect();
            let current: Vec<u8> = (0..width * bpp)
                .map(|index| ((index * 41 + width * 3 + bpp * 17) & 0xff) as u8)
                .collect();
            let expected = prev
                .chunks_exact(bpp)
                .zip(current.chunks_exact(bpp))
                .map(|(prev, current)| {
                    let prev_luma = packed_luma_rgb(prev[r], prev[g], prev[b]);
                    let current_luma = packed_luma_rgb(current[r], current[g], current[b]);
                    u64::from(current_luma.abs_diff(prev_luma))
                })
                .sum::<u64>();
            assert_eq!(
                pixels::test_neon::sum_abs_diff_packed_luma_row(channels, width, &prev, &current),
                Some(expected),
                "channels {channels:?}, width {width}"
            );
        }
    }
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[test]
fn neon_abs_diff_packed_luma_row_matches_scalar_oracle_for_tail_widths() {
    for channels in [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ] {
        let bpp = channels.bytes_per_pixel();
        let (r, g, b) = packed_rgb_offsets(channels);
        for width in [0usize, 1, 2, 7, 15, 16, 17, 31, 32, 33, 47, 95] {
            let prev: Vec<u8> = (0..width * bpp)
                .map(|index| ((index * 23 + width * 7 + bpp * 11) & 0xff) as u8)
                .collect();
            let current: Vec<u8> = (0..width * bpp)
                .map(|index| ((index * 41 + width * 3 + bpp * 17) & 0xff) as u8)
                .collect();
            let expected = prev
                .chunks_exact(bpp)
                .zip(current.chunks_exact(bpp))
                .map(|(prev, current)| {
                    let prev_luma = packed_luma_rgb(prev[r], prev[g], prev[b]);
                    let current_luma = packed_luma_rgb(current[r], current[g], current[b]);
                    current_luma.abs_diff(prev_luma)
                })
                .collect::<Vec<u8>>();
            let mut dst = vec![0u8; width];
            assert!(pixels::test_neon::abs_diff_packed_luma_row(
                channels, width, &prev, &current, &mut dst
            ));
            assert_eq!(dst, expected, "channels {channels:?}, width {width}");
        }
    }
}

#[test]
fn abs_diff_packed_luma_pair_row_matches_scalar_oracle_for_layout_pairs() {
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
                    .map(|index| ((index * 19 + width * 11 + prev_bpp * 7) & 0xff) as u8)
                    .collect();
                let current: Vec<u8> = (0..width * current_bpp)
                    .map(|index| ((index * 31 + width * 5 + current_bpp * 13) & 0xff) as u8)
                    .collect();
                let expected = prev
                    .chunks_exact(prev_bpp)
                    .zip(current.chunks_exact(current_bpp))
                    .map(|(prev, current)| {
                        let prev_luma = packed_luma_fast(prev, prev_offsets);
                        let current_luma = packed_luma_fast(current, current_offsets);
                        current_luma.abs_diff(prev_luma)
                    })
                    .collect::<Vec<u8>>();
                let mut dst = vec![0xAA; width + 3];
                abs_diff_packed_luma_pair_row(
                    prev_channels,
                    current_channels,
                    width,
                    &prev,
                    &current,
                    &mut dst,
                );
                assert_eq!(
                    &dst[..width],
                    expected.as_slice(),
                    "prev {prev_channels:?}, current {current_channels:?}, width {width}"
                );
                assert_eq!(&dst[width..], &[0xAA; 3], "tail was modified");
            }
        }
    }
}

#[test]
fn grayscale_arithmetic_packed_luma_pair_row_matches_scalar_oracle_for_layout_pairs() {
    for lhs_channels in [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ] {
        for rhs_channels in [
            PackedChannels::Rgb,
            PackedChannels::Bgr,
            PackedChannels::Rgba,
            PackedChannels::Bgra,
        ] {
            let lhs_bpp = lhs_channels.bytes_per_pixel();
            let rhs_bpp = rhs_channels.bytes_per_pixel();
            let lhs_offsets = packed_rgb_offsets(lhs_channels);
            let rhs_offsets = packed_rgb_offsets(rhs_channels);
            for width in 0usize..96 {
                let lhs: Vec<u8> = (0..width * lhs_bpp)
                    .map(|index| ((index * 13 + width * 19 + lhs_bpp * 29) & 0xff) as u8)
                    .collect();
                let rhs: Vec<u8> = (0..width * rhs_bpp)
                    .map(|index| ((index * 17 + width * 23 + rhs_bpp * 31) & 0xff) as u8)
                    .collect();
                for mode in [
                    GrayscaleArithmeticMode::AbsDiff,
                    GrayscaleArithmeticMode::SaturatingAdd,
                    GrayscaleArithmeticMode::SaturatingSubtract,
                    GrayscaleArithmeticMode::Min,
                    GrayscaleArithmeticMode::Max,
                ] {
                    for threshold in [None, Some(0), Some(1), Some(127), Some(255)] {
                        let expected = lhs
                            .chunks_exact(lhs_bpp)
                            .zip(rhs.chunks_exact(rhs_bpp))
                            .map(|(lhs, rhs)| {
                                let lhs = packed_luma_fast(lhs, lhs_offsets);
                                let rhs = packed_luma_fast(rhs, rhs_offsets);
                                let value = match mode {
                                    GrayscaleArithmeticMode::AbsDiff => lhs.abs_diff(rhs),
                                    GrayscaleArithmeticMode::SaturatingAdd => {
                                        lhs.saturating_add(rhs)
                                    }
                                    GrayscaleArithmeticMode::SaturatingSubtract => {
                                        lhs.saturating_sub(rhs)
                                    }
                                    GrayscaleArithmeticMode::Min => lhs.min(rhs),
                                    GrayscaleArithmeticMode::Max => lhs.max(rhs),
                                };
                                match threshold {
                                    Some(threshold) => 0u8.wrapping_sub((value >= threshold) as u8),
                                    None => value,
                                }
                            })
                            .collect::<Vec<u8>>();
                        let mut dst = vec![0xAA; width + 3];
                        grayscale_arithmetic_packed_luma_pair_row(
                            mode,
                            threshold,
                            lhs_channels,
                            rhs_channels,
                            width,
                            &lhs,
                            &rhs,
                            &mut dst,
                        );
                        assert_eq!(
                            &dst[..width],
                            expected.as_slice(),
                            "lhs {lhs_channels:?}, rhs {rhs_channels:?}, width {width}, mode {mode:?}, threshold {threshold:?}"
                        );
                        assert_eq!(&dst[width..], &[0xAA; 3], "tail was modified");
                    }
                }
            }
        }
    }
}

#[test]
fn sum_abs_diff_packed_luma_pair_row_matches_scalar_oracle_for_layout_pairs() {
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
                    .map(|index| ((index * 23 + width * 17 + prev_bpp * 3) & 0xff) as u8)
                    .collect();
                let current: Vec<u8> = (0..width * current_bpp)
                    .map(|index| ((index * 37 + width * 7 + current_bpp * 5) & 0xff) as u8)
                    .collect();
                let expected = prev
                    .chunks_exact(prev_bpp)
                    .zip(current.chunks_exact(current_bpp))
                    .map(|(prev, current)| {
                        let prev_luma = packed_luma_fast(prev, prev_offsets);
                        let current_luma = packed_luma_fast(current, current_offsets);
                        u64::from(current_luma.abs_diff(prev_luma))
                    })
                    .sum::<u64>();
                assert_eq!(
                    sum_abs_diff_packed_luma_pair_row(
                        prev_channels,
                        current_channels,
                        width,
                        &prev,
                        &current,
                    ),
                    expected,
                    "prev {prev_channels:?}, current {current_channels:?}, width {width}"
                );
            }
        }
    }
}

#[test]
fn sum_abs_diff_luma_strided_row_matches_scalar_oracle_for_tail_widths() {
    for width in 0..65usize {
        let prev: Vec<u8> = (0..width * 2 + 3)
            .map(|i| (i.wrapping_mul(31).wrapping_add(7) & 0xff) as u8)
            .collect();
        let current: Vec<u8> = (0..width * 2 + 5)
            .map(|i| (i.wrapping_mul(17).wrapping_add(251) & 0xff) as u8)
            .collect();
        let expected = (0..width)
            .map(|x| u64::from(current[x * 2].abs_diff(prev[x * 2])))
            .sum::<u64>();
        assert_eq!(
            sum_abs_diff_luma_strided_row(2, width, &prev, &current),
            expected,
            "width {width}"
        );
    }
}

#[test]
fn sum_abs_diff_luma_strided_row_matches_scalar_oracle_for_odd_strides() {
    for width in [0usize, 1, 5, 16, 29, 48, 65] {
        for stride in [1usize, 3, 5, 7] {
            let len = width.saturating_mul(stride).saturating_add(stride + 5);
            let prev: Vec<u8> = (0..len)
                .map(|i| (i.wrapping_mul(31).wrapping_add(width * 3 + stride) & 0xff) as u8)
                .collect();
            let current: Vec<u8> = (0..len)
                .map(|i| (i.wrapping_mul(17).wrapping_add(width * 7 + stride * 11) & 0xff) as u8)
                .collect();
            let expected = (0..width)
                .map(|x| u64::from(current[x * stride].abs_diff(prev[x * stride])))
                .sum::<u64>();
            assert_eq!(
                sum_abs_diff_luma_strided_row(stride, width, &prev, &current),
                expected,
                "width {width}, stride {stride}"
            );
        }
    }
}

#[test]
fn combine_binary_mask_row_matches_scalar_oracle_for_tail_widths() {
    let lhs: Vec<u8> = (0..39).map(|index| [0, 1, 17, 255][index % 4]).collect();
    let rhs: Vec<u8> = (0..39).map(|index| [0, 255, 3][index % 3]).collect();
    for mode in [
        BinaryMaskCombineMode::And,
        BinaryMaskCombineMode::Or,
        BinaryMaskCombineMode::Xor,
        BinaryMaskCombineMode::Subtract,
        BinaryMaskCombineMode::Replace,
    ] {
        let mut dst = vec![17u8; lhs.len()];
        combine_binary_mask_row(mode, &lhs, &rhs, &mut dst);
        let expected: Vec<u8> = lhs
            .iter()
            .zip(rhs.iter())
            .map(|(lhs, rhs)| {
                let lhs_on = *lhs != 0;
                let rhs_on = *rhs != 0;
                let on = match mode {
                    BinaryMaskCombineMode::And => lhs_on && rhs_on,
                    BinaryMaskCombineMode::Or => lhs_on || rhs_on,
                    BinaryMaskCombineMode::Xor => lhs_on ^ rhs_on,
                    BinaryMaskCombineMode::Subtract => lhs_on && !rhs_on,
                    BinaryMaskCombineMode::Replace => lhs_on,
                };
                0u8.wrapping_sub(on as u8)
            })
            .collect();
        assert_eq!(dst, expected, "mode {mode:?}");
    }
}

#[test]
fn binary_morphology_3x3_inner_row_matches_scalar_oracle_for_tail_widths() {
    for len in [3usize, 7, 16, 17, 18, 31, 32, 33, 49] {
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
            binary_morphology_3x3_inner_row(mode, &prev, &curr, &next, &mut dst);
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

#[test]
fn grayscale_morphology_3x3_inner_row_matches_scalar_oracle_for_tail_widths() {
    for len in [3usize, 7, 16, 17, 18, 31, 32, 33, 49] {
        let prev: Vec<u8> = (0..len)
            .map(|index| ((index * 17 + 5) & 0xff) as u8)
            .collect();
        let curr: Vec<u8> = (0..len)
            .map(|index| ((index * 13 + 7) & 0xff) as u8)
            .collect();
        let next: Vec<u8> = (0..len)
            .map(|index| ((index * 19 + 3) & 0xff) as u8)
            .collect();
        for mode in [
            GrayscaleMorphology3x3Mode::Max,
            GrayscaleMorphology3x3Mode::Min,
            GrayscaleMorphology3x3Mode::Gradient,
        ] {
            let mut dst = vec![17u8; len];
            grayscale_morphology_3x3_inner_row(mode, &prev, &curr, &next, &mut dst);
            let mut expected = vec![17u8; len];
            for x in 1..len - 1 {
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
                let min_value = values.iter().copied().min().expect("min");
                let max_value = values.iter().copied().max().expect("max");
                expected[x] = match mode {
                    GrayscaleMorphology3x3Mode::Max => max_value,
                    GrayscaleMorphology3x3Mode::Min => min_value,
                    GrayscaleMorphology3x3Mode::Gradient => max_value.saturating_sub(min_value),
                };
            }
            assert_eq!(dst, expected, "len {len}, mode {mode:?}");
        }
    }
}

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
            for channel in 0..3 {
                pixel[channel] = if alpha == 0 {
                    0
                } else {
                    ((u16::from(pixel[channel]) * 255 + alpha / 2) / alpha).min(255) as u8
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

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[test]
fn neon_frame_rows_match_scalar_oracles_across_fixture_shapes() {
    fn fixture(name: &str, width: usize, salt: usize) -> Vec<u8> {
        match name {
            "flat" => vec![(salt as u8).wrapping_mul(17).wrapping_add(29); width],
            "gradient" => (0..width)
                .map(|x| ((x * 255 / width.max(1)) as u8).wrapping_add(salt as u8))
                .collect(),
            "sparse" => (0..width)
                .map(|x| if (x + salt) % 23 == 0 { 255 } else { 0 })
                .collect(),
            "dense" => (0..width)
                .map(|x| if (x + salt) % 19 == 0 { 0 } else { 255 })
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
fn equality_and_greater_than_mask_rows_match_expected_values_for_tail_widths() {
    for width in [0usize, 1, 2, 7, 16, 17, 31] {
        let src: Vec<u8> = (0..width + 5)
            .map(|index| ((index * 23 + 13) & 0xff) as u8)
            .collect();
        let mut equal_dst = vec![0xAA; width + 3];
        let copied = equal_mask_u8_row(82, width, &src, &mut equal_dst).expect("equal mask");
        assert_eq!(copied, width);
        for x in 0..width {
            assert_eq!(
                equal_dst[x],
                if src[x] == 82 { 255 } else { 0 },
                "equal width {width}, x {x}"
            );
        }
        assert!(equal_dst[width..].iter().all(|value| *value == 0xAA));

        let mut gt_dst = vec![0xBB; width + 3];
        let copied = greater_than_mask_u8_row(127, width, &src, &mut gt_dst).expect("greater mask");
        assert_eq!(copied, width);
        for x in 0..width {
            assert_eq!(
                gt_dst[x],
                if src[x] > 127 { 255 } else { 0 },
                "greater width {width}, x {x}"
            );
        }
        assert!(gt_dst[width..].iter().all(|value| *value == 0xBB));
    }
}

#[test]
fn byte_math_rows_match_scalar_oracles_for_tail_widths() {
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

        dst.fill(0xBB);
        saturating_add_u8_row(width, &lhs, &rhs, &mut dst).expect("add");
        for x in 0..width {
            assert_eq!(
                dst[x],
                lhs[x].saturating_add(rhs[x]),
                "add width {width}, x {x}"
            );
        }
        assert!(dst[width..].iter().all(|value| *value == 0xBB));

        dst.fill(0xCC);
        saturating_sub_u8_row(width, &lhs, &rhs, &mut dst).expect("sub");
        for x in 0..width {
            assert_eq!(
                dst[x],
                lhs[x].saturating_sub(rhs[x]),
                "sub width {width}, x {x}"
            );
        }
        assert!(dst[width..].iter().all(|value| *value == 0xCC));

        dst.fill(0xDD);
        min_u8_row(width, &lhs, &rhs, &mut dst).expect("min");
        for x in 0..width {
            assert_eq!(dst[x], lhs[x].min(rhs[x]), "min width {width}, x {x}");
        }
        assert!(dst[width..].iter().all(|value| *value == 0xDD));

        dst.fill(0xEE);
        max_u8_row(width, &lhs, &rhs, &mut dst).expect("max");
        for x in 0..width {
            assert_eq!(dst[x], lhs[x].max(rhs[x]), "max width {width}, x {x}");
        }
        assert!(dst[width..].iter().all(|value| *value == 0xEE));

        dst.fill(0x99);
        clamp_u8_row(width, 40, 180, &lhs, &mut dst).expect("clamp");
        for x in 0..width {
            assert_eq!(dst[x], lhs[x].clamp(40, 180), "clamp width {width}, x {x}");
        }
        assert!(dst[width..].iter().all(|value| *value == 0x99));
    }
}

#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
#[test]
fn x86_byte_math_prefixes_match_scalar_oracles_for_tail_widths() {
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
    assert_binary_x86(
        "saturating_add",
        crate::pixels::test_x86::saturating_add_u8_row,
        u8::saturating_add,
    );
    assert_binary_x86(
        "saturating_sub",
        crate::pixels::test_x86::saturating_sub_u8_row,
        u8::saturating_sub,
    );
    assert_binary_x86("min", crate::pixels::test_x86::min_u8_row, u8::min);
    assert_binary_x86("max", crate::pixels::test_x86::max_u8_row, u8::max);
}

#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
#[test]
fn x86_unary_and_compare_prefixes_match_scalar_oracles_for_tail_widths() {
    for width in [0usize, 1, 2, 7, 15, 16, 17, 31, 32, 33, 47] {
        let src: Vec<u8> = (0..width + 9)
            .map(|index| ((index * 29 + 11) & 0xff) as u8)
            .collect();

        let mut clamp_dst = vec![0xA5; width + 5];
        let start =
            crate::pixels::test_x86::clamp_u8_row(40, 180, &src[..width], &mut clamp_dst[..width]);
        assert_eq!(start, width & !15, "clamp width {width}");
        for x in 0..start {
            assert_eq!(clamp_dst[x], src[x].clamp(40, 180), "clamp x {x}");
        }
        assert!(clamp_dst[start..].iter().all(|value| *value == 0xA5));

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

        let mut equal_dst = vec![0xA7; width + 5];
        let start =
            crate::pixels::test_x86::equal_mask_u8_row(127, &src[..width], &mut equal_dst[..width]);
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
        let start = crate::pixels::test_x86::greater_than_mask_u8_row(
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

fn bt601_oracle(value: i32) -> u8 {
    ((value + 32_768) >> 16).clamp(0, 255) as u8
}

#[test]
fn classifies_high_bit_depth_formats_by_readable_shape() {
    assert_eq!(
        FrameFormatClass::from_fourcc(FourCc::R16),
        FrameFormatClass::HighBitDepth(HighBitDepthKind::Luma16)
    );
    assert_eq!(
        FrameFormatClass::from_fourcc(FourCc::D32F),
        FrameFormatClass::HighBitDepth(HighBitDepthKind::DepthF32)
    );
    assert_eq!(
        FrameFormatClass::from_fourcc(FourCc::RG48),
        FrameFormatClass::HighBitDepth(HighBitDepthKind::Rgb16)
    );
    assert_eq!(
        FrameFormatClass::from_fourcc(FourCc::BG48),
        FrameFormatClass::HighBitDepth(HighBitDepthKind::Bgr16)
    );
}

#[test]
fn computes_high_bit_depth_visible_row_bytes() {
    assert_eq!(
        visible_row_bytes(3, FrameFormatClass::HighBitDepth(HighBitDepthKind::Luma16)),
        Some(6)
    );
    assert_eq!(
        visible_row_bytes(
            3,
            FrameFormatClass::HighBitDepth(HighBitDepthKind::DepthF32)
        ),
        Some(12)
    );
    assert_eq!(
        visible_row_bytes(3, FrameFormatClass::HighBitDepth(HighBitDepthKind::Rgb16)),
        Some(18)
    );
}

#[test]
fn high_bit_depth_is_not_a_first_cut_operation_format() {
    let frame = frame(FourCc::R16, 4, 2, 8);
    assert!(matches!(
        validate_readable(&frame),
        Err(EidosError::UnsupportedFormat {
            fourcc: FourCc::R16
        })
    ));
}

#[test]
fn frame_format_failures_can_include_operation_context_labels() {
    let frame = frame(FourCc::R16, 4, 2, 8);
    let context = frame_operation_context("luma_access").with_stage("prepare");

    let err = match validate_readable_with_context(&frame, &context) {
        Ok(_) => panic!("unsupported format should carry context"),
        Err(err) => err,
    };

    let EidosError::OperationFailed { context, reason } = err else {
        panic!("expected operation failure");
    };
    assert_eq!(context, "eidos-frame::luma_access::prepare");
    assert!(reason.starts_with("unsupported frame format: R16"));
}

#[test]
fn raster_role_failures_can_include_operation_context_labels() {
    let mask = MaskFrame::from_frame_unchecked(frame(FourCc::BGR3, 2, 1, 6));
    let context = frame_operation_context("mask_dst");

    let err = validate_mask_dst_with_context(&mask, &context)
        .expect_err("wrong role should carry context");

    assert!(matches!(
        err,
        EidosError::OperationFailed {
            ref context,
            ref reason,
        } if context == "eidos-frame::mask_dst"
            && reason == "invalid raster role Mask for format BGR3"
    ));
}

#[test]
fn exposes_bayer_mosaic_metadata_and_raw_rows_without_demosaic() {
    let mut frame = frame(FourCc::GRBG, 4, 2, 4);
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 0 {
                row.data().copy_from_slice(&[10, 20, 30, 40]);
            } else {
                row.data().copy_from_slice(&[50, 60, 70, 80]);
            }
        });

    let source = bayer_source(&frame).expect("bayer source");
    assert_eq!(
        source.info(),
        BayerInfo {
            pattern: BayerPattern::Grbg,
            bytes_per_sample: 1,
        }
    );

    let rows = source.rows().expect("bayer rows");
    let row0 = rows.row(0).expect("row 0");
    let row1 = rows.row(1).expect("row 1");

    assert_eq!(row0.value(2).expect("sample"), 30);
    assert_eq!(
        row0.sample_color(0).expect("sample color"),
        BayerSampleColor::Green
    );
    assert_eq!(
        row0.sample_color(1).expect("sample color"),
        BayerSampleColor::Red
    );
    assert_eq!(
        row1.sample_color(0).expect("sample color"),
        BayerSampleColor::Blue
    );
}

#[test]
fn bayer_source_rejects_non_bayer_and_gpu_only_frames() {
    let luma = frame(FourCc::R8, 2, 1, 2);
    assert!(matches!(
        bayer_source(&luma),
        Err(EidosError::UnsupportedFormat { fourcc: FourCc::R8 })
    ));

    let format = MediaFormat::new(
        FourCc::RGGB,
        Resolution::new(2, 2).expect("resolution"),
        ColorSpace::Unknown,
    );
    let gpu_only = FrameLease::from_external(
        FrameMeta::new(format, 0),
        smallvec![PlaneLayout {
            offset: 0,
            len: 4,
            stride: 2,
        }],
        Arc::new(GpuOnlyBacking),
    );
    assert!(matches!(
        bayer_source(&gpu_only),
        Err(EidosError::FrameNotReadable {
            residency: FrameResidency::GpuTexture
        })
    ));
}

#[test]
fn validates_host_owned_readable_frame() {
    let frame = frame(FourCc::R8, 4, 2, 4);
    let readable = validate_readable(&frame).expect("readable");
    assert_eq!(readable.format_class(), FrameFormatClass::Luma8);
}

#[test]
fn bandwidth_estimates_visible_bytes_by_format_class() {
    assert_eq!(visible_frame_bytes(4, 2, FrameFormatClass::Luma8), Some(8));
    assert_eq!(
        visible_frame_bytes(4, 2, FrameFormatClass::PackedColor(PackedChannels::Rgba)),
        Some(32)
    );
    assert_eq!(visible_frame_bytes(4, 2, FrameFormatClass::Yuyv), Some(16));
    assert_eq!(
        visible_frame_bytes(5, 3, FrameFormatClass::Nv12),
        Some(15 + 12)
    );
    assert_eq!(
        visible_frame_bytes(
            4,
            2,
            FrameFormatClass::HighBitDepth(HighBitDepthKind::Rgb16)
        ),
        Some(48)
    );
    assert_eq!(
        visible_frame_bytes(4, 2, FrameFormatClass::Compressed),
        None
    );

    let estimate = estimate_row_stream_bandwidth(
        4,
        2,
        &[
            FrameFormatClass::Luma8,
            FrameFormatClass::PackedColor(PackedChannels::Rgb),
        ],
        &[FrameFormatClass::Luma8],
    )
    .expect("bandwidth");
    assert_eq!(estimate.read_bytes, 8 + 24);
    assert_eq!(estimate.written_bytes, 8);
    assert_eq!(estimate.total_bytes(), 40);
}

#[test]
fn output_alias_helpers_report_and_enforce_policy() {
    let src = frame(FourCc::R8, 4, 2, 4);
    let dst = frame(FourCc::R8, 4, 2, 4);
    assert_eq!(
        output_alias_state(&src, &dst).expect("alias state"),
        FrameOutputAliasState::Separate
    );
    assert_eq!(
        validate_output_alias(&src, &dst, FrameOutputAliasPolicy::Disallow).expect("alias policy"),
        FrameOutputAliasState::Separate
    );

    let format = MediaFormat::new(
        FourCc::R8,
        Resolution::new(4, 2).expect("resolution"),
        ColorSpace::Unknown,
    );
    let layouts = smallvec![PlaneLayout {
        offset: 0,
        len: 8,
        stride: 4,
    }];
    let backing: Arc<dyn ExternalBacking> = Arc::new(GpuOnlyBacking);
    let left =
        FrameLease::from_external(FrameMeta::new(format, 0), layouts.clone(), backing.clone());
    let right = FrameLease::from_external(FrameMeta::new(format, 0), layouts, backing);

    assert_eq!(
        output_alias_state(&left, &right).expect("shared backing aliases"),
        FrameOutputAliasState::Aliased
    );
    assert_eq!(
        validate_output_alias(&left, &right, FrameOutputAliasPolicy::Allow).expect("alias allowed"),
        FrameOutputAliasState::Aliased
    );
    assert!(matches!(
        validate_output_alias(&left, &right, FrameOutputAliasPolicy::Disallow),
        Err(EidosError::IncompatibleFrames { .. })
    ));
}

#[test]
fn stride_padding_visible_rows_exclude_padding_for_single_plane_formats() {
    let cases = [
        (FourCc::R8, FrameFormatClass::Luma8),
        (
            FourCc::RG24,
            FrameFormatClass::PackedColor(PackedChannels::Rgb),
        ),
        (
            FourCc::BGR3,
            FrameFormatClass::PackedColor(PackedChannels::Bgr),
        ),
        (
            FourCc::RGBA,
            FrameFormatClass::PackedColor(PackedChannels::Rgba),
        ),
        (
            FourCc::BGRA,
            FrameFormatClass::PackedColor(PackedChannels::Bgra),
        ),
        (FourCc::YUYV, FrameFormatClass::Yuyv),
        (FourCc::RGGB, FrameFormatClass::Bayer(BayerPattern::Rggb)),
    ];

    for (fourcc, format_class) in cases {
        for width in 1..=8 {
            for height in 1..=4 {
                let row_bytes = visible_row_bytes(width, format_class).expect("row bytes");
                for padding in [0usize, 1, 3, 8] {
                    let stride = row_bytes + padding;
                    let mut frame = frame(fourcc, width, height, stride);
                    frame.planes_mut().pop().expect("plane").data().fill(0xA5);

                    let mut rows = frame.visible_rows_mut(0).expect("visible rows");
                    assert_eq!(rows.row_bytes(), row_bytes);
                    assert_eq!(rows.stride(), stride);
                    rows.for_each_row_mut(|y, mut row| {
                        assert_eq!(row.data().len(), row_bytes);
                        for (x, value) in row.data().iter_mut().enumerate() {
                            *value = (x as u8).wrapping_add((y as u8).wrapping_mul(17));
                        }
                    });
                    drop(rows);

                    let plane = frame.planes().pop().expect("plane");
                    for y in 0..height as usize {
                        let row_start = y * stride;
                        let padding_start = row_start + row_bytes;
                        let padding_end = row_start + stride;
                        assert!(
                            plane.data()[padding_start..padding_end]
                                .iter()
                                .all(|value| *value == 0xA5),
                            "padding changed for {fourcc} width {width} height {height} padding {padding}"
                        );
                    }
                    validate_frame_layout(&frame).expect("strided frame layout remains valid");
                }
            }
        }
    }
}

#[test]
fn creates_luma_source_for_packed_color_without_copy() {
    let frame = frame(FourCc::BGR3, 4, 2, 12);
    let source = luma_source(&frame, LumaPolicy::PreferNative).expect("luma source");
    assert_eq!(
        source.kind(),
        LumaSourceKind::PackedColor(PackedChannels::Bgr)
    );
    assert_eq!(source.first_plane().expect("plane").stride(), 12);
}

#[test]
fn creates_luma_sources_for_every_first_class_format() {
    let nv12 = FrameLease::allocate_host_owned(
        MediaFormat::new(
            FourCc::NV12,
            Resolution::new(4, 2).expect("resolution"),
            ColorSpace::Unknown,
        ),
        0,
    )
    .expect("nv12");
    nv12.validate_plane_layouts().expect("nv12 layout");

    let cases = [
        (frame(FourCc::R8, 2, 1, 2), LumaSourceKind::Native),
        (frame(FourCc::GREY, 2, 1, 2), LumaSourceKind::Native),
        (
            frame(FourCc::RG24, 2, 1, 6),
            LumaSourceKind::PackedColor(PackedChannels::Rgb),
        ),
        (
            frame(FourCc::BGR3, 2, 1, 6),
            LumaSourceKind::PackedColor(PackedChannels::Bgr),
        ),
        (
            frame(FourCc::RGBA, 2, 1, 8),
            LumaSourceKind::PackedColor(PackedChannels::Rgba),
        ),
        (
            frame(FourCc::BGRA, 2, 1, 8),
            LumaSourceKind::PackedColor(PackedChannels::Bgra),
        ),
        (frame(FourCc::YUYV, 2, 1, 4), LumaSourceKind::Yuyv),
        (nv12, LumaSourceKind::Nv12),
    ];

    for (frame, expected) in cases {
        let source = luma_source(&frame, LumaPolicy::PreferNative).expect("luma source");
        assert_eq!(source.kind(), expected);
    }
}

#[test]
fn native_gray_and_nv12_luma_rows_borrow_plane_data_without_copy() {
    for fourcc in [FourCc::R8, FourCc::GREY] {
        let mut frame = frame(fourcc, 4, 2, 8);
        frame
            .visible_rows_mut(0)
            .expect("rows")
            .for_each_row_mut(|y, mut row| {
                row.data()
                    .copy_from_slice(&[1 + y as u8, 2 + y as u8, 3 + y as u8, 4 + y as u8]);
            });
        let plane = frame.planes().pop().expect("plane");
        let plane_ptr = plane.data().as_ptr();
        let row = luma_source(&frame, LumaPolicy::PreferNative)
            .expect("source")
            .rows()
            .expect("rows")
            .row(0)
            .expect("row");

        assert_eq!(row.kind(), LumaSourceKind::Native);
        assert_eq!(row.data().as_ptr(), plane_ptr);
        assert_eq!(row.data(), &[1, 2, 3, 4]);
    }

    let mut nv12 = FrameLease::allocate_host_owned(
        MediaFormat::new(
            FourCc::NV12,
            Resolution::new(4, 2).expect("resolution"),
            ColorSpace::Unknown,
        ),
        0,
    )
    .expect("nv12");
    nv12.visible_rows_mut(0)
        .expect("y rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[10, 20, 30, 40]));
    let y_plane = nv12.planes().into_iter().next().expect("y plane");
    let y_ptr = y_plane.data().as_ptr();
    let row = luma_source(&nv12, LumaPolicy::PreferNative)
        .expect("source")
        .rows()
        .expect("rows")
        .row(0)
        .expect("row");

    assert_eq!(row.kind(), LumaSourceKind::Nv12);
    assert_eq!(row.data().as_ptr(), y_ptr);
    assert_eq!(row.data(), &[10, 20, 30, 40]);
}

#[test]
fn packed_and_planar_row_borrow_apis_expose_original_plane_storage() {
    let mut bgr = frame(FourCc::BGR3, 2, 1, 8);
    bgr.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[3, 5, 7, 11, 13, 17]));
    let packed_ptr = bgr
        .planes()
        .into_iter()
        .next()
        .expect("plane")
        .data()
        .as_ptr();
    let packed_rows = packed_color_source(&bgr)
        .expect("source")
        .rows()
        .expect("rows");
    let packed_row = packed_rows.row(0).expect("row");

    assert_eq!(packed_rows.channels(), PackedChannels::Bgr);
    assert_eq!(packed_row.data().as_ptr(), packed_ptr);
    assert_eq!(packed_row.data(), &[3, 5, 7, 11, 13, 17]);

    {
        let sink = packed_color_sink(&mut bgr).expect("sink");
        let mut rows = sink.rows_mut().expect("rows");
        rows.for_each_row_mut(|_, mut row| {
            assert_eq!(row.channels(), PackedChannels::Bgr);
            assert_eq!(row.data_mut().len(), 6);
            row.data_mut()[0] = 23;
        });
    }
    assert_eq!(
        bgr.visible_rows(0)
            .expect("rows")
            .row(0)
            .expect("row")
            .data()[0],
        23
    );
    {
        let mut raw_rows = plane_rows_mut(&mut bgr, 0).expect("raw packed plane rows");
        assert_eq!(raw_rows.width_bytes(), 6);
        raw_rows.for_each_row_mut(|_, mut row| row.data_mut()[1] = 29);
    }
    assert_eq!(
        plane_rows(&bgr, 0)
            .expect("raw packed plane rows")
            .width_bytes(),
        6
    );
    assert_eq!(
        bgr.visible_rows(0)
            .expect("rows")
            .row(0)
            .expect("row")
            .data()[1],
        29
    );

    let mut nv12 = FrameLease::allocate_host_owned(
        MediaFormat::new(
            FourCc::NV12,
            Resolution::new(4, 2).expect("resolution"),
            ColorSpace::Unknown,
        ),
        0,
    )
    .expect("nv12");
    nv12.visible_rows_mut(0)
        .expect("y rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[1, 2, 3, 4]));
    nv12.visible_rows_mut(1)
        .expect("uv rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[90, 91, 92, 93]));
    let (y_ptr, uv_ptr) = {
        let planes = nv12.planes();
        (planes[0].data().as_ptr(), planes[1].data().as_ptr())
    };

    let y_rows = plane_rows(&nv12, 0).expect("y rows");
    let uv_rows = plane_rows(&nv12, 1).expect("uv rows");
    assert_eq!(y_rows.plane_index(), 0);
    assert_eq!(uv_rows.plane_index(), 1);
    assert_eq!(y_rows.row(0).expect("y row").data().as_ptr(), y_ptr);
    assert_eq!(uv_rows.row(0).expect("uv row").data().as_ptr(), uv_ptr);

    {
        let mut uv_rows = plane_rows_mut(&mut nv12, 1).expect("uv rows mut");
        uv_rows.for_each_row_mut(|_, mut row| {
            assert_eq!(row.plane_index(), 1);
            assert_eq!(row.width_bytes(), 4);
            row.data_mut()[1] = 77;
        });
    }
    assert_eq!(
        nv12.visible_rows(1)
            .expect("uv rows")
            .row(0)
            .expect("uv row")
            .data()[1],
        77
    );
}

#[test]
fn luma_row_copy_uses_shared_layout_rules() {
    let mut native = frame(FourCc::R8, 3, 1, 5);
    native
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data().copy_from_slice(&[7, 11, 13]);
        });
    let row = luma_source(&native, LumaPolicy::PreferNative)
        .expect("source")
        .rows()
        .expect("rows")
        .row(0)
        .expect("row");
    let mut dst = [0u8; 5];
    assert_eq!(row.copy_luma_to(&mut dst).expect("copy"), 3);
    assert_eq!(&dst, &[7, 11, 13, 0, 0]);

    let mut yuyv = frame(FourCc::YUYV, 3, 1, 8);
    yuyv.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data().copy_from_slice(&[10, 90, 20, 91, 30, 92]);
        });
    let row = luma_source(&yuyv, LumaPolicy::PreferNative)
        .expect("source")
        .rows()
        .expect("rows")
        .row(0)
        .expect("row");
    let mut dst = [0u8; 4];
    assert_eq!(row.copy_luma_to(&mut dst).expect("copy"), 3);
    assert_eq!(&dst, &[10, 20, 30, 0]);

    let mut bgr = frame(FourCc::BGR3, 2, 1, 8);
    bgr.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data().copy_from_slice(&[3, 5, 7, 11, 13, 17]);
        });
    let row = luma_source(&bgr, LumaPolicy::PreferNative)
        .expect("source")
        .rows()
        .expect("rows")
        .row(0)
        .expect("row");
    let expected = [
        rgb8_luma(Rgb8 { r: 7, g: 5, b: 3 }),
        rgb8_luma(Rgb8 {
            r: 17,
            g: 13,
            b: 11,
        }),
        0,
    ];
    let mut dst = [0u8; 3];
    assert_eq!(row.copy_luma_to(&mut dst).expect("copy"), 2);
    assert_eq!(dst, expected);
}

#[test]
fn luma_row_ring_fill_reuses_tagged_slots_across_formats() {
    let mut bgr = frame(FourCc::BGR3, 2, 3, 8);
    bgr.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            let base = y as u8 * 20;
            row.data().copy_from_slice(&[
                3 + base,
                5 + base,
                7 + base,
                11 + base,
                13 + base,
                17 + base,
            ]);
        });
    let rows = luma_source(&bgr, LumaPolicy::PreferNative)
        .expect("source")
        .rows()
        .expect("rows");
    let mut ring = vec![0u8; rows.width() * 2];
    let mut tags = vec![usize::MAX; 2];

    let expected_row_1 = [
        rgb8_luma(Rgb8 {
            r: 27,
            g: 25,
            b: 23,
        }),
        rgb8_luma(Rgb8 {
            r: 37,
            g: 33,
            b: 31,
        }),
    ];
    let row = ensure_luma_row_ring_row(rows, 1, &mut ring, &mut tags).expect("fill row 1");
    assert_eq!(row, expected_row_1);
    assert_eq!(tags, &[usize::MAX, 1]);

    let row = ensure_luma_row_ring_row(rows, 1, &mut ring, &mut tags).expect("reuse row 1");
    assert_eq!(row, expected_row_1);
    assert_eq!(tags, &[usize::MAX, 1]);

    let expected_row_2 = [
        rgb8_luma(Rgb8 {
            r: 47,
            g: 45,
            b: 43,
        }),
        rgb8_luma(Rgb8 {
            r: 57,
            g: 53,
            b: 51,
        }),
    ];
    let row = ensure_luma_row_ring_row(rows, 2, &mut ring, &mut tags).expect("fill row 2");
    assert_eq!(row, expected_row_2);
    assert_eq!(tags, &[2, 1]);

    assert!(ensure_luma_row_ring_row(rows, 0, &mut [], &mut []).is_err());
    assert!(ensure_luma_row_ring_row(rows, 0, &mut [0], &mut [usize::MAX; 2]).is_err());
}

#[test]
fn packed_luma_helpers_preserve_truncate_and_rounding_policies() {
    let r = 10;
    let g = 20;
    let b = 30;
    let sum = 77u16 * u16::from(r) + 150u16 * u16::from(g) + 29u16 * u16::from(b);
    assert_eq!(packed_luma_sum(r, g, b), sum);
    assert_eq!(packed_luma_rgb(r, g, b), (sum >> 8) as u8);
    assert_eq!(packed_luma_rgb_rounded(r, g, b), ((sum + 128) >> 8) as u8);
    assert_eq!(rgb8_luma(Rgb8 { r, g, b }), packed_luma_rgb(r, g, b));
}

#[test]
fn luma_row_pair_sum_abs_diff_uses_shared_layout_rules() {
    let mut prev = frame(FourCc::R8, 3, 1, 3);
    let mut current = frame(FourCc::R8, 3, 1, 3);
    prev.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[2, 20, 200]));
    current
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[5, 15, 10]));
    let prev_source = luma_source(&prev, LumaPolicy::PreferNative)
        .expect("source")
        .rows()
        .expect("rows");
    let current_source = luma_source(&current, LumaPolicy::PreferNative)
        .expect("source")
        .rows()
        .expect("rows");
    assert_eq!(
        sum_abs_diff_luma_rows(
            prev_source.row(0).expect("prev"),
            current_source.row(0).expect("current")
        )
        .expect("sum"),
        198
    );

    let mut prev = frame(FourCc::YUYV, 2, 1, 4);
    let mut current = frame(FourCc::YUYV, 2, 1, 4);
    prev.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[10, 80, 200, 90]));
    current
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[30, 81, 150, 91]));
    let prev_source = luma_source(&prev, LumaPolicy::PreferNative)
        .expect("source")
        .rows()
        .expect("rows");
    let current_source = luma_source(&current, LumaPolicy::PreferNative)
        .expect("source")
        .rows()
        .expect("rows");
    assert_eq!(
        sum_abs_diff_luma_rows(
            prev_source.row(0).expect("prev"),
            current_source.row(0).expect("current")
        )
        .expect("sum"),
        70
    );

    let mut prev = frame(FourCc::BGR3, 2, 1, 6);
    let mut current = frame(FourCc::RGBA, 2, 1, 8);
    prev.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[3, 5, 7, 11, 13, 17]));
    current
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data().copy_from_slice(&[7, 5, 3, 255, 17, 13, 11, 255]);
        });
    let prev_source = luma_source(&prev, LumaPolicy::PreferNative)
        .expect("source")
        .rows()
        .expect("rows");
    let current_source = luma_source(&current, LumaPolicy::PreferNative)
        .expect("source")
        .rows()
        .expect("rows");
    assert_eq!(
        sum_abs_diff_luma_rows(
            prev_source.row(0).expect("prev"),
            current_source.row(0).expect("current")
        )
        .expect("sum"),
        0
    );
}

#[test]
fn luma_row_pair_delta_stats_use_shared_layout_rules() {
    let mut prev = frame(FourCc::R8, 3, 1, 3);
    let mut current = frame(FourCc::R8, 3, 1, 3);
    prev.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[2, 20, 200]));
    current
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[5, 15, 10]));
    let prev_source = luma_source(&prev, LumaPolicy::PreferNative)
        .expect("source")
        .rows()
        .expect("rows");
    let current_source = luma_source(&current, LumaPolicy::PreferNative)
        .expect("source")
        .rows()
        .expect("rows");
    let stats = luma_row_pair_delta_histogram_stats(
        prev_source.row(0).expect("prev"),
        current_source.row(0).expect("current"),
        4,
    )
    .expect("stats");
    assert_eq!(
        stats.stats,
        LumaRowPairDeltaStats {
            changed_pixels: 2,
            high_delta_pixels: 1,
            delta_sum: 198,
            max_delta: 190,
        }
    );
    assert_eq!(stats.histogram[0], 2);
    assert_eq!(stats.histogram[11], 1);
    assert_eq!(stats.histogram.iter().sum::<usize>(), 3);
}

#[test]
fn luma_histogram_rows_use_shared_layout_rules() {
    let mut bgr = frame(FourCc::BGR3, 3, 1, 12);
    bgr.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data()
                .copy_from_slice(&[3, 5, 7, 11, 13, 17, 19, 23, 29]);
        });
    let rows = luma_source(&bgr, LumaPolicy::PreferNative)
        .expect("source")
        .rows()
        .expect("rows");
    let mut histogram = [0u32; 256];
    build_luma_histogram_rows(rows, &mut histogram).expect("histogram");
    assert_eq!(histogram.iter().sum::<u32>(), 3);
    assert_eq!(histogram[rgb8_luma(Rgb8 { r: 7, g: 5, b: 3 }) as usize], 1);
    assert_eq!(
        histogram[rgb8_luma(Rgb8 {
            r: 17,
            g: 13,
            b: 11,
        }) as usize],
        1
    );
    assert_eq!(
        histogram[rgb8_luma(Rgb8 {
            r: 29,
            g: 23,
            b: 19,
        }) as usize],
        1
    );
}

#[test]
fn min_max_luma_rows_use_shared_layout_rules() {
    let mut bgr = frame(FourCc::BGR3, 3, 1, 12);
    bgr.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data()
                .copy_from_slice(&[3, 5, 7, 11, 13, 17, 19, 23, 29]);
        });
    let rows = luma_source(&bgr, LumaPolicy::PreferNative)
        .expect("source")
        .rows()
        .expect("rows");
    let expected = [
        rgb8_luma(Rgb8 { r: 7, g: 5, b: 3 }),
        rgb8_luma(Rgb8 {
            r: 17,
            g: 13,
            b: 11,
        }),
        rgb8_luma(Rgb8 {
            r: 29,
            g: 23,
            b: 19,
        }),
    ];
    assert_eq!(
        min_max_luma_rows(rows).expect("min max"),
        (
            *expected.iter().min().expect("min"),
            *expected.iter().max().expect("max")
        )
    );
}

#[test]
fn packed_channel_histogram_rows_use_shared_layout_rules() {
    let mut bgra = frame(FourCc::BGRA, 2, 1, 12);
    bgra.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data().copy_from_slice(&[3, 5, 7, 11, 13, 17, 19, 23]);
        });
    let rows = bgra.visible_rows(0).expect("rows");
    let mut histogram = [[0u32; 256]; 4];
    let count = packed_channel_histogram_rows(PackedChannels::Bgra, 2, rows, &mut histogram)
        .expect("histogram");

    assert_eq!(count, 2);
    assert_eq!(histogram[0][7], 1);
    assert_eq!(histogram[1][5], 1);
    assert_eq!(histogram[2][3], 1);
    assert_eq!(histogram[3][11], 1);
    assert_eq!(histogram[0][19], 1);
    assert_eq!(histogram[1][17], 1);
    assert_eq!(histogram[2][13], 1);
    assert_eq!(histogram[3][23], 1);
    assert_eq!(histogram[0].iter().sum::<u32>(), 2);
    assert_eq!(histogram[3].iter().sum::<u32>(), 2);
}

#[test]
fn packed_channel_row_helpers_use_shared_layout_rules() {
    let bgra = [3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41];
    let mut red = [0u8; 3];
    let mut alpha_mask = [0u8; 3];

    assert_eq!(
        packed_channel_row(
            PackedChannels::Bgra,
            PackedColorChannel::Red,
            3,
            &bgra,
            &mut red,
        )
        .expect("channel row"),
        3
    );
    assert_eq!(red, [7, 19, 37]);

    assert_eq!(
        packed_channel_range_mask_row(
            PackedChannels::Bgra,
            PackedColorChannel::Alpha,
            20,
            40,
            3,
            &bgra,
            &mut alpha_mask,
        )
        .expect("range mask"),
        3
    );
    assert_eq!(alpha_mask, [0, 255, 0]);
}

#[test]
fn packed_channel_alpha_helpers_treat_rgb_as_opaque() {
    let rgb = [3, 5, 7, 11, 13, 17];
    let mut alpha = [0u8; 2];
    let mut alpha_mask = [0u8; 2];

    packed_channel_row(
        PackedChannels::Rgb,
        PackedColorChannel::Alpha,
        2,
        &rgb,
        &mut alpha,
    )
    .expect("alpha row");
    assert_eq!(alpha, [255, 255]);

    packed_channel_range_mask_row(
        PackedChannels::Rgb,
        PackedColorChannel::Alpha,
        255,
        255,
        2,
        &rgb,
        &mut alpha_mask,
    )
    .expect("alpha mask");
    assert_eq!(alpha_mask, [255, 255]);
}

#[test]
fn packed_channel_stats_rows_use_shared_layout_rules() {
    let mut bgr = frame(FourCc::BGR3, 2, 1, 8);
    bgr.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data().copy_from_slice(&[3, 5, 7, 11, 13, 17]);
        });
    let rows = bgr.visible_rows(0).expect("rows");
    let stats = packed_channel_stats_rows(PackedChannels::Bgr, 2, rows).expect("stats");

    assert_eq!(stats.channel_count, 3);
    assert_eq!(stats.count, 2);
    assert_eq!(stats.sum[0], 24);
    assert_eq!(stats.sum[1], 18);
    assert_eq!(stats.sum[2], 14);
    assert_eq!(stats.sum_sq[0], 338);
    assert_eq!(stats.min[0], 7);
    assert_eq!(stats.max[2], 11);
}

#[test]
fn packed_channel_joint_histogram_rows_use_shared_layout_rules() {
    let mut rgba = frame(FourCc::RGBA, 2, 1, 8);
    rgba.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data().copy_from_slice(&[3, 5, 7, 11, 13, 17, 19, 23]);
        });
    let rows = rgba.visible_rows(0).expect("rows");
    let mut bins = vec![0u32; 256 * 256];
    packed_channel_joint_histogram_rows(PackedChannels::Rgba, 2, rows, &mut bins)
        .expect("joint histogram");

    assert_eq!(bins[3 * 256 + 5], 1);
    assert_eq!(bins[13 * 256 + 17], 1);
    assert_eq!(bins.iter().sum::<u32>(), 2);
}

#[test]
fn exposes_format_policy_for_chroma_and_alpha() {
    let rgba = frame(FourCc::RGBA, 2, 1, 8);
    let policy = format_policy(&rgba);
    assert_eq!(
        policy.format_class,
        FrameFormatClass::PackedColor(PackedChannels::Rgba)
    );
    assert_eq!(policy.alpha.policy, AlphaPolicy::Straight);
    assert!(policy.alpha.has_alpha);
    assert_eq!(policy.chroma, ChromaPolicy::NONE);

    let nv12 = FrameLease::allocate_host_owned(
        MediaFormat::new(
            FourCc::NV12,
            Resolution::new(4, 4).expect("resolution"),
            ColorSpace::Unknown,
        ),
        0,
    )
    .expect("nv12");
    let policy = format_policy(&nv12);
    assert_eq!(policy.chroma, ChromaPolicy::NV12_420);
    assert_eq!(policy.alpha.policy, AlphaPolicy::None);
}

#[test]
fn creates_packed_color_source_for_first_cut_formats() {
    for (fourcc, channels, bpp) in [
        (FourCc::RG24, PackedChannels::Rgb, 3),
        (FourCc::BGR3, PackedChannels::Bgr, 3),
        (FourCc::RGBA, PackedChannels::Rgba, 4),
        (FourCc::BGRA, PackedChannels::Bgra, 4),
    ] {
        let frame = frame(fourcc, 2, 1, 2 * bpp);
        let source = packed_color_source(&frame).expect("packed source");
        assert_eq!(source.channels(), channels);
        let rows = source.rows().expect("rows");
        assert_eq!(rows.width(), 2);
        assert_eq!(
            rows.row(0).expect("row").pixel(1).expect("pixel").len(),
            bpp
        );
    }
}

#[test]
fn creates_packed_color_sink_and_mutates_pixels_without_touching_padding() {
    let mut frame = frame(FourCc::BGR3, 2, 2, 8);
    {
        let mut rows = packed_color_sink(&mut frame)
            .expect("packed sink")
            .rows_mut()
            .expect("rows");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows.width(), 2);
        assert_eq!(rows.channels(), PackedChannels::Bgr);
        rows.for_each_row_mut(|y, mut row| {
            assert_eq!(row.width(), 2);
            assert_eq!(row.channels(), PackedChannels::Bgr);
            let channels = row.channels();
            for x in 0..row.width() {
                write_rgb8(
                    row.pixel_mut(x).expect("pixel"),
                    channels,
                    Rgb8 {
                        r: x as u8,
                        g: y as u8,
                        b: 9,
                    },
                );
            }
        });
    }

    let rows = frame.visible_rows(0).expect("rows");
    assert_eq!(rows.row(0).expect("row").data(), &[9, 0, 0, 9, 0, 1]);
    assert_eq!(frame.planes().pop().expect("plane").data()[6], 0);
}

#[test]
fn packed_color_sink_rejects_non_packed_and_read_only_frames() {
    let mut luma = frame(FourCc::R8, 2, 1, 2);
    let err = match packed_color_sink(&mut luma) {
        Ok(_) => panic!("luma is not packed color"),
        Err(err) => err,
    };
    assert!(matches!(err, EidosError::UnsupportedFormat { .. }));

    let mut read_only = frame_with_mutability(FourCc::RG24, 2, 1, 6, FrameMutability::ReadOnly);
    let err = match packed_color_sink(&mut read_only) {
        Ok(_) => panic!("read-only should fail"),
        Err(err) => err,
    };
    assert!(matches!(err, EidosError::FrameNotWritable { .. }));
}

#[test]
fn roi_luma_view_preserves_bounds_stride_and_storage() {
    let mut frame = frame(FourCc::R8, 4, 3, 6);
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for x in 0..4 {
                row.data()[x] = (y as u8 * 10) + x as u8;
            }
        });
    let plane_ptr = frame.planes().pop().expect("plane").data().as_ptr();

    let roi = roi_view(
        &frame,
        FrameRoi {
            x: 1,
            y: 1,
            width: 2,
            height: 2,
        },
    )
    .expect("roi");
    assert_eq!(
        roi.frame().planes().pop().expect("plane").data().as_ptr(),
        plane_ptr
    );
    assert_eq!(roi.roi().width, 2);

    let rows = roi.luma_rows(LumaPolicy::PreferNative).expect("roi rows");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows.width(), 2);
    assert_eq!(rows.row(0).expect("row").value(0).expect("value"), 11);
    assert_eq!(rows.row(1).expect("row").value(1).expect("value"), 22);
    let roi_row = rows.row(0).expect("row").as_luma_row().expect("luma row");
    assert_eq!(roi_row.width(), 2);
    assert_eq!(roi_row.data(), &[11, 12]);

    let err = match roi_view(
        &frame,
        FrameRoi {
            x: 3,
            y: 2,
            width: 2,
            height: 1,
        },
    ) {
        Ok(_) => panic!("out-of-bounds ROI should fail"),
        Err(err) => err,
    };
    assert!(matches!(err, EidosError::IncompatibleFrames { .. }));
}

#[test]
fn roi_luma_row_view_slices_packed_and_yuyv_storage() {
    let mut yuyv = frame(FourCc::YUYV, 4, 1, 10);
    yuyv.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data()
                .copy_from_slice(&[10, 90, 20, 91, 30, 92, 40, 93]);
        });
    let roi = roi_view(
        &yuyv,
        FrameRoi {
            x: 1,
            y: 0,
            width: 2,
            height: 1,
        },
    )
    .expect("roi");
    let row = roi
        .luma_rows(LumaPolicy::PreferNative)
        .expect("rows")
        .row(0)
        .expect("row")
        .as_luma_row()
        .expect("luma row");
    assert_eq!(row.kind(), LumaSourceKind::Yuyv);
    assert_eq!(row.data(), &[20, 91, 30, 92]);
    let mut yuyv_luma = [0u8; 2];
    row.copy_luma_to(&mut yuyv_luma).expect("copy");
    assert_eq!(yuyv_luma, [20, 30]);

    let mut bgra = frame(FourCc::BGRA, 3, 1, 16);
    bgra.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data()
                .copy_from_slice(&[3, 5, 7, 255, 11, 13, 17, 255, 19, 23, 29, 255]);
        });
    let roi = roi_view(
        &bgra,
        FrameRoi {
            x: 1,
            y: 0,
            width: 2,
            height: 1,
        },
    )
    .expect("roi");
    let row = roi
        .luma_rows(LumaPolicy::PreferNative)
        .expect("rows")
        .row(0)
        .expect("row")
        .as_luma_row()
        .expect("luma row");
    assert_eq!(
        row.kind(),
        LumaSourceKind::PackedColor(PackedChannels::Bgra)
    );
    assert_eq!(row.data(), &[11, 13, 17, 255, 19, 23, 29, 255]);
    let mut packed_luma = [0u8; 2];
    row.copy_luma_to(&mut packed_luma).expect("copy");
    assert_eq!(
        packed_luma,
        [
            rgb8_luma(Rgb8 {
                r: 17,
                g: 13,
                b: 11,
            }),
            rgb8_luma(Rgb8 {
                r: 29,
                g: 23,
                b: 19,
            }),
        ]
    );
}

#[test]
fn roi_luma_view_reads_subsampled_luma_without_touching_chroma() {
    let mut frame = FrameLease::allocate_host_owned(
        MediaFormat::new(
            FourCc::NV12,
            Resolution::new(4, 4).expect("resolution"),
            ColorSpace::Unknown,
        ),
        0,
    )
    .expect("nv12");
    frame
        .visible_rows_mut(0)
        .expect("y rows")
        .for_each_row_mut(|y, mut row| {
            for x in 0..4 {
                row.data()[x] = y as u8 * 10 + x as u8;
            }
        });

    let roi = aligned_roi_view(
        &frame,
        FrameRoi {
            x: 2,
            y: 2,
            width: 2,
            height: 2,
        },
    )
    .expect("aligned roi");
    let rows = roi.luma_rows(LumaPolicy::PreferNative).expect("rows");
    assert_eq!(rows.row(0).expect("row").value(0).expect("value"), 22);
    assert_eq!(rows.row(1).expect("row").value(1).expect("value"), 33);
}

#[test]
fn aligned_roi_view_rejects_subsampled_chroma_misalignment() {
    let nv12 = FrameLease::allocate_host_owned(
        MediaFormat::new(
            FourCc::NV12,
            Resolution::new(4, 4).expect("resolution"),
            ColorSpace::Unknown,
        ),
        0,
    )
    .expect("nv12");

    let err = match aligned_roi_view(
        &nv12,
        FrameRoi {
            x: 1,
            y: 0,
            width: 2,
            height: 2,
        },
    ) {
        Ok(_) => panic!("misaligned ROI"),
        Err(err) => err,
    };
    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));

    let yuyv = frame(FourCc::YUYV, 4, 2, 8);
    let err = match aligned_roi_view(
        &yuyv,
        FrameRoi {
            x: 0,
            y: 0,
            width: 3,
            height: 2,
        },
    ) {
        Ok(_) => panic!("YUYV ROI width must preserve chroma macropixels"),
        Err(err) => err,
    };
    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
}

#[test]
fn multi_plane_roi_maps_nv12_chroma_plane_extents() {
    let frame = FrameLease::allocate_host_owned(
        MediaFormat::new(
            FourCc::NV12,
            Resolution::new(8, 6).expect("resolution"),
            ColorSpace::Unknown,
        ),
        0,
    )
    .expect("nv12");

    let roi = multi_plane_roi(
        &frame,
        FrameRoi {
            x: 2,
            y: 2,
            width: 4,
            height: 2,
        },
    )
    .expect("roi");

    assert_eq!(roi.planes.len(), 2);
    assert_eq!(
        roi.planes[1],
        PlaneRoi {
            plane_index: 1,
            x: 2,
            y: 1,
            width: 4,
            height: 1,
        }
    );
}

#[test]
fn roi_packed_color_view_preserves_bounds_stride_and_channels() {
    let mut frame = frame(FourCc::BGR3, 4, 3, 14);
    {
        let mut rows = packed_color_sink(&mut frame)
            .expect("packed sink")
            .rows_mut()
            .expect("rows");
        rows.for_each_row_mut(|y, mut row| {
            let channels = row.channels();
            for x in 0..row.width() {
                write_rgb8(
                    row.pixel_mut(x).expect("pixel"),
                    channels,
                    Rgb8 {
                        r: x as u8,
                        g: y as u8,
                        b: 20,
                    },
                );
            }
        });
    }

    let roi = roi_view(
        &frame,
        FrameRoi {
            x: 1,
            y: 1,
            width: 2,
            height: 2,
        },
    )
    .expect("roi");
    let rows = roi.packed_color_rows().expect("packed roi rows");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows.width(), 2);
    assert_eq!(rows.channels(), PackedChannels::Bgr);

    let row = rows.row(0).expect("row");
    assert_eq!(row.width(), 2);
    assert_eq!(row.channels(), PackedChannels::Bgr);
    assert_eq!(read_rgb8(row.pixel(0).expect("pixel"), row.channels()).r, 1);
    assert_eq!(read_rgb8(row.pixel(1).expect("pixel"), row.channels()).r, 2);
    assert_eq!(read_rgb8(row.pixel(0).expect("pixel"), row.channels()).g, 1);
    assert_eq!(
        read_rgb8(
            rows.row(1).expect("row").pixel(1).expect("pixel"),
            row.channels()
        )
        .g,
        2
    );

    let err = match rows.row(2) {
        Ok(_) => panic!("out-of-bounds ROI row should fail"),
        Err(err) => err,
    };
    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
}

#[test]
fn roi_packed_color_view_rejects_non_packed_frame() {
    let frame = frame(FourCc::R8, 4, 3, 4);
    let roi = roi_view(
        &frame,
        FrameRoi {
            x: 0,
            y: 0,
            width: 2,
            height: 2,
        },
    )
    .expect("roi");

    let err = match roi.packed_color_rows() {
        Ok(_) => panic!("luma ROI is not packed color"),
        Err(err) => err,
    };
    assert!(matches!(err, EidosError::UnsupportedFormat { .. }));
}

#[test]
fn samples_yuyv_chroma_from_shared_macropixels() {
    let mut frame = frame(FourCc::YUYV, 4, 1, 8);
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data()
                .copy_from_slice(&[10, 20, 11, 30, 12, 40, 13, 50]);
        });

    assert_eq!(
        sample_yuyv_chroma(&frame, 0, 0).expect("chroma"),
        YuvChroma { u: 20, v: 30 }
    );
    assert_eq!(
        sample_yuyv_chroma(&frame, 1, 0).expect("chroma"),
        YuvChroma { u: 20, v: 30 }
    );
    assert_eq!(
        sample_yuv_chroma(&frame, 3, 0).expect("chroma"),
        YuvChroma { u: 40, v: 50 }
    );
}

#[test]
fn samples_nv12_chroma_from_subsampled_uv_plane() {
    let mut frame = FrameLease::allocate_host_owned(
        MediaFormat::new(
            FourCc::NV12,
            Resolution::new(4, 4).expect("resolution"),
            ColorSpace::Unknown,
        ),
        0,
    )
    .expect("nv12");
    frame
        .visible_rows_mut(1)
        .expect("uv rows")
        .for_each_row_mut(|y, mut row| {
            if y == 0 {
                row.data().copy_from_slice(&[10, 20, 30, 40]);
            } else {
                row.data().copy_from_slice(&[50, 60, 70, 80]);
            }
        });

    assert_eq!(
        sample_nv12_chroma(&frame, 0, 0).expect("chroma"),
        YuvChroma { u: 10, v: 20 }
    );
    assert_eq!(
        sample_nv12_chroma(&frame, 1, 1).expect("chroma"),
        YuvChroma { u: 10, v: 20 }
    );
    assert_eq!(
        sample_nv12_chroma(&frame, 2, 0).expect("chroma"),
        YuvChroma { u: 30, v: 40 }
    );
    assert_eq!(
        sample_yuv_chroma(&frame, 3, 3).expect("chroma"),
        YuvChroma { u: 70, v: 80 }
    );
}

#[test]
fn chroma_sampling_rejects_wrong_format_and_bounds() {
    let luma = frame(FourCc::R8, 2, 1, 2);
    let err = sample_yuv_chroma(&luma, 0, 0).expect_err("luma has no chroma");
    assert!(matches!(err, EidosError::UnsupportedFormat { .. }));

    let yuyv = frame(FourCc::YUYV, 2, 1, 4);
    let err = sample_yuyv_chroma(&yuyv, 2, 0).expect_err("x outside frame");
    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
}

#[test]
fn output_helper_tracks_borrowed_and_allocated_destinations() {
    let mut borrowed = 3u32;
    let mut borrowed_output = Output::Borrowed(&mut borrowed);
    *borrowed_output.as_mut() = 4;
    assert!(borrowed_output.into_allocated().is_none());
    assert_eq!(borrowed, 4);

    let mut allocated_output = Output::Allocated(7u32);
    *allocated_output.as_mut() = 8;
    assert_eq!(allocated_output.into_allocated(), Some(8));
}

#[test]
fn allocate_frame_like_reuses_resolution_and_allocation_policy() {
    let src = frame(FourCc::R8, 5, 3, 5);
    let dst = allocate_frame_like(AllocateFrameLike {
        src: &src,
        fourcc: FourCc::RGBA,
        color_space: Some(ColorSpace::Srgb),
        timestamp: 42,
        stride_alignment: Some(8),
        plane_alignment: None,
    })
    .expect("allocated frame");

    let descriptor = dst.descriptor();
    assert_eq!(descriptor.width, 5);
    assert_eq!(descriptor.height, 3);
    assert_eq!(descriptor.fourcc, FourCc::RGBA);
    assert!(descriptor.planes[0].stride.is_multiple_of(8));
}

#[test]
fn rejects_read_only_frame_as_writable_destination() {
    let mut frame = frame_with_mutability(FourCc::R8, 2, 1, 2, FrameMutability::ReadOnly);

    let err = match validate_writable(&mut frame) {
        Ok(_) => panic!("read-only frame should fail"),
        Err(err) => err,
    };

    assert!(matches!(err, EidosError::FrameNotWritable { .. }));
}

#[test]
fn rejects_zero_dimensions_before_descriptor_creation() {
    let err = validate_nonzero_dimensions(0, 2).expect_err("zero width should fail");
    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));

    let err = validate_nonzero_dimensions(2, 0).expect_err("zero height should fail");
    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
}

#[test]
fn rejects_plane_count_mismatch_for_claimed_nv12() {
    let resolution = Resolution::new(4, 4).expect("resolution");
    let format = MediaFormat::new(FourCc::NV12, resolution, ColorSpace::Unknown);
    let frame = FrameLease::from_external(
        FrameMeta::new(format, 0),
        smallvec![PlaneLayout {
            offset: 0,
            len: 16,
            stride: 4,
        }],
        Arc::new(GpuOnlyBacking),
    );

    let err = match validate_frame_layout(&frame) {
        Ok(_) => panic!("NV12 with one plane should fail"),
        Err(err) => err,
    };

    assert!(matches!(err, EidosError::InvalidFrameLayout { .. }));
}

#[test]
fn rejects_malformed_nv12_odd_dimensions_or_uv_stride() {
    let resolution = Resolution::new(3, 3).expect("resolution");
    let format = MediaFormat::new(FourCc::NV12, resolution, ColorSpace::Unknown);
    let odd = FrameLease::from_external(
        FrameMeta::new(format, 0),
        smallvec![
            PlaneLayout {
                offset: 0,
                len: 9,
                stride: 3,
            },
            PlaneLayout {
                offset: 9,
                len: 6,
                stride: 3,
            },
        ],
        Arc::new(GpuOnlyBacking),
    );

    let err = match validate_frame_layout(&odd) {
        Ok(_) => panic!("odd NV12 dimensions should fail"),
        Err(err) => err,
    };
    assert!(matches!(err, EidosError::InvalidFrameLayout { .. }));

    let resolution = Resolution::new(4, 4).expect("resolution");
    let format = MediaFormat::new(FourCc::NV12, resolution, ColorSpace::Unknown);
    let bad_uv_stride = FrameLease::from_external(
        FrameMeta::new(format, 0),
        smallvec![
            PlaneLayout {
                offset: 0,
                len: 16,
                stride: 4,
            },
            PlaneLayout {
                offset: 16,
                len: 4,
                stride: 2,
            },
        ],
        Arc::new(GpuOnlyBacking),
    );

    let err = match validate_frame_layout(&bad_uv_stride) {
        Ok(_) => panic!("NV12 UV stride mismatch should fail"),
        Err(err) => err,
    };
    assert!(matches!(err, EidosError::InvalidFrameLayout { .. }));
}

#[test]
fn rejects_gpu_only_frames_as_not_host_readable() {
    let resolution = Resolution::new(2, 2).expect("resolution");
    let format = MediaFormat::new(FourCc::BGR3, resolution, ColorSpace::Srgb);
    let frame = FrameLease::from_external(
        FrameMeta::new(format, 0),
        smallvec![PlaneLayout {
            offset: 0,
            len: 12,
            stride: 6,
        }],
        Arc::new(GpuOnlyBacking),
    );

    let err = match validate_readable(&frame) {
        Ok(_) => panic!("GPU-only frame should fail"),
        Err(err) => err,
    };

    assert!(matches!(
        err,
        EidosError::FrameNotReadable {
            residency: FrameResidency::GpuTexture
        }
    ));
}

#[test]
fn rejects_compressed_frames_as_not_host_readable() {
    let frame = frame(FourCc::MJPG, 2, 2, 0);

    let err = match validate_readable(&frame) {
        Ok(_) => panic!("compressed frame should fail"),
        Err(err) => err,
    };

    assert!(matches!(
        err,
        EidosError::FrameNotReadable {
            residency: FrameResidency::CompressedPacket
        }
    ));
}

#[test]
fn row_kernel_scalar_facade_matches_frame_owned_helpers() {
    let src = [1, 9, 17, 25, 33];
    let mut copied = [0; 7];
    let copied_len = crate::row_kernels::scalar::copy_u8(5, &src, &mut copied).expect("copy");
    assert_eq!(copied_len, 5);
    assert_eq!(&copied[..5], &src);
    assert_eq!(copied[5], 0);

    crate::row_kernels::scalar::fill_u8(4, &mut copied, 3);
    assert_eq!(&copied[..4], &[3, 3, 3, 3]);
    assert_eq!(copied[4], 33);

    crate::row_kernels::scalar::saturating_sub_constant_u8(5, &mut copied, 2);
    assert_eq!(&copied[..5], &[1, 1, 1, 1, 31]);

    let mask = [0, 255, 0, 255, 255];
    crate::row_kernels::scalar::masked_saturating_add_else_sub_u8(5, &mask, &mut copied, 4, 3);
    assert_eq!(&copied[..5], &[0, 5, 0, 5, 35]);

    let mut threshold = [0; 5];
    crate::row_kernels::scalar::threshold_luma(16, &src, &mut threshold);
    assert_eq!(threshold, [0, 0, 255, 255, 255]);

    let mut diff = [0; 5];
    crate::row_kernels::scalar::absdiff_u8(5, &src, &[5, 5, 20, 20, 40], &mut diff)
        .expect("absdiff");
    assert_eq!(diff, [4, 4, 3, 5, 7]);
}

#[test]
fn row_prefix_helpers_validate_visible_width_and_packed_bytes() {
    let row = [1, 2, 3, 4, 5, 6];
    assert_eq!(row_prefix(&row, 3, "short").expect("prefix"), &[1, 2, 3]);
    assert!(matches!(
        row_prefix(&row, 7, "short"),
        Err(EidosError::InvalidFrameDescriptor { reason: "short" })
    ));
    assert_eq!(
        packed_row_prefix(&row, 2, 3, "packed").expect("packed"),
        &[1, 2, 3, 4, 5, 6]
    );
    assert!(matches!(
        packed_row_prefix(&row, 3, 3, "packed"),
        Err(EidosError::InvalidFrameDescriptor { reason: "packed" })
    ));
}

#[test]
fn row_kernel_scalar_facade_exposes_blend_and_mask_writes() {
    let mask = [0, 255, 255];
    let mut row = [10, 20, 30, 40, 50, 60, 70, 80, 90];
    assert!(crate::row_kernels::scalar::mask_highlight_replace_packed(
        PackedChannels::Rgb,
        3,
        &mask,
        &mut row,
        1,
        2,
        3
    ));
    assert_eq!(row, [10, 20, 30, 1, 2, 3, 1, 2, 3]);

    assert!(crate::row_kernels::scalar::mask_highlight_average_packed(
        PackedChannels::Rgb,
        3,
        &mask,
        &mut row,
        9,
        8,
        7
    ));
    assert_eq!(row, [10, 20, 30, 5, 5, 5, 5, 5, 5]);

    assert!(crate::row_kernels::scalar::mask_highlight_additive_packed(
        PackedChannels::Rgb,
        3,
        &mask,
        &mut row,
        250,
        8,
        7
    ));
    assert_eq!(row, [10, 20, 30, 255, 13, 12, 255, 13, 12]);

    let src = [200, 0, 0, 128, 0, 200, 0, 255];
    let mut dst = [0, 100, 0, 255, 0, 0, 100, 255];
    assert!(crate::row_kernels::scalar::source_over_packed4(
        PackedChannels::Rgba,
        PackedChannels::Rgba,
        2,
        &src,
        &mut dst,
    ));
    assert_eq!(&dst[4..8], &[0, 200, 0, 255]);
}

#[test]
fn packed_overlay_row_matches_expected_layout_and_blend_semantics() {
    let src_rgb = [10, 20, 30, 40, 50, 60];
    let mut dst_bgra = [1, 2, 3, 4, 5, 6, 7, 8];
    overlay_packed_row(
        PackedChannels::Rgb,
        PackedChannels::Bgra,
        2,
        &src_rgb,
        &mut dst_bgra,
        PackedOverlayBlendMode::Replace,
    )
    .expect("replace");
    assert_eq!(dst_bgra, [30, 20, 10, 255, 60, 50, 40, 255]);

    let src_rgba = [100, 40, 20, 128, 5, 10, 15, 255];
    let mut dst_rgba = [10, 20, 30, 40, 10, 20, 30, 40];
    overlay_packed_row(
        PackedChannels::Rgba,
        PackedChannels::Rgba,
        2,
        &src_rgba,
        &mut dst_rgba,
        PackedOverlayBlendMode::SourceOver,
    )
    .expect("source-over");
    assert_eq!(dst_rgba, [55, 30, 25, 255, 5, 10, 15, 255]);

    let src_bgr = [30, 20, 10, 60, 50, 40];
    let mut dst_bgr = [1, 2, 3, 250, 250, 250];
    crate::row_kernels::scalar::overlay_packed(
        PackedChannels::Bgr,
        PackedChannels::Bgr,
        2,
        &src_bgr,
        &mut dst_bgr,
        PackedOverlayBlendMode::Additive,
    )
    .expect("additive");
    assert_eq!(dst_bgr, [31, 22, 13, 255, 255, 255]);
}

#[test]
fn temporal_byte_rows_match_scalar_oracles_for_tail_widths() {
    for width in [0usize, 1, 2, 3, 4, 5, 15, 16, 17, 31, 32, 33, 63, 64, 65] {
        let mut decay: Vec<u8> = (0..width).map(|x| ((x * 17 + 9) & 0xff) as u8).collect();
        let mut expected_decay = decay.clone();
        saturating_sub_constant_u8_row(width, &mut decay, 21);
        for value in &mut expected_decay {
            *value = value.saturating_sub(21);
        }
        assert_eq!(decay, expected_decay, "decay width {width}");

        let mask: Vec<u8> = (0..width)
            .map(|x| if x % 2 == 0 || x % 7 == 0 { 255 } else { 0 })
            .collect();
        let mut trail: Vec<u8> = (0..width).map(|x| ((x * 29 + 3) & 0xff) as u8).collect();
        let mut expected_trail = trail.clone();
        masked_saturating_add_else_sub_u8_row(width, &mask, &mut trail, 19, 11);
        for (value, &mask) in expected_trail.iter_mut().zip(mask.iter()) {
            if mask != 0 {
                *value = value.saturating_add(19);
            } else {
                *value = value.saturating_sub(11);
            }
        }
        assert_eq!(trail, expected_trail, "trail width {width}");
    }
}

#[test]
fn mask_highlight_blend_packed_rows_match_scalar_oracles_for_tail_widths() {
    for channels in [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ] {
        for width in [0usize, 1, 2, 3, 4, 5, 15, 16, 17, 31, 32, 33] {
            let bpp = channels.bytes_per_pixel();
            let mut average: Vec<u8> = (0..width * bpp)
                .map(|index| ((index * 23 + 5) & 0xff) as u8)
                .collect();
            let mut additive = average.clone();
            let mut expected_average = average.clone();
            let mut expected_additive = additive.clone();
            let mask: Vec<u8> = (0..width)
                .map(|x| if x % 3 == 1 || x % 5 == 0 { 255 } else { 0 })
                .collect();
            let color = Rgba8 {
                r: 29,
                g: 71,
                b: 193,
                a: 255,
            };

            mask_highlight_average_packed_row(
                channels,
                width,
                &mask,
                &mut average,
                color.r,
                color.g,
                color.b,
            );
            mask_highlight_additive_packed_row(
                channels,
                width,
                &mask,
                &mut additive,
                color.r,
                color.g,
                color.b,
            );

            for (x, &mask) in mask.iter().enumerate() {
                if mask == 0 {
                    continue;
                }
                let offset = x * bpp;
                let current = read_rgba8(&expected_average[offset..offset + bpp], channels);
                write_rgba8(
                    &mut expected_average[offset..offset + bpp],
                    channels,
                    Rgba8 {
                        r: ((u16::from(current.r) + u16::from(color.r)) / 2) as u8,
                        g: ((u16::from(current.g) + u16::from(color.g)) / 2) as u8,
                        b: ((u16::from(current.b) + u16::from(color.b)) / 2) as u8,
                        a: current.a,
                    },
                );
                let current = read_rgba8(&expected_additive[offset..offset + bpp], channels);
                write_rgba8(
                    &mut expected_additive[offset..offset + bpp],
                    channels,
                    Rgba8 {
                        r: current.r.saturating_add(color.r),
                        g: current.g.saturating_add(color.g),
                        b: current.b.saturating_add(color.b),
                        a: current.a,
                    },
                );
            }

            assert_eq!(
                average, expected_average,
                "{channels:?} average width {width}"
            );
            assert_eq!(
                additive, expected_additive,
                "{channels:?} additive width {width}"
            );
        }
    }
}

#[test]
fn row_kernel_scalar_facade_exposes_packed_pair_motion_rows() {
    let prev = [10, 20, 30, 100, 110, 120];
    let current = [30, 20, 10, 120, 110, 100, 255, 30];
    let expected = [
        packed_luma_rgb(current[2], current[1], current[0])
            .abs_diff(packed_luma_rgb(prev[0], prev[1], prev[2])),
        packed_luma_rgb(current[6], current[5], current[4])
            .abs_diff(packed_luma_rgb(prev[3], prev[4], prev[5])),
    ];
    let mut diff = [0; 2];
    crate::row_kernels::scalar::absdiff_packed_luma_pair(
        PackedChannels::Rgb,
        PackedChannels::Bgra,
        2,
        &prev,
        &current,
        &mut diff,
    );
    assert_eq!(diff, expected);
    assert_eq!(
        crate::row_kernels::scalar::sum_absdiff_packed_luma_pair(
            PackedChannels::Rgb,
            PackedChannels::Bgra,
            2,
            &prev,
            &current,
        ),
        u64::from(expected[0]) + u64::from(expected[1])
    );
    let mut state = [0; 2];
    crate::row_kernels::scalar::threshold_state_packed_luma_pair(
        3,
        4,
        PackedChannels::Rgb,
        PackedChannels::Bgra,
        2,
        &prev,
        &current,
        &mut state,
    );
    assert_eq!(
        state,
        expected.map(|delta| {
            if delta >= 4 {
                2
            } else if delta >= 3 {
                1
            } else {
                0
            }
        })
    );
}
