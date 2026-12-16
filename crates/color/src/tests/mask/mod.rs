use super::*;
use crate::tests::helpers::{fill_pixels, mask};
use eidos_core::{FrameLeaseCompat as _, LumaFrame};
use eidos_test_fixtures::{FixtureFormat, FixtureSize, FrameFixture};

use eidos_contour::{ContourFinder, ContourFinderArgs};

mod support;

use support::*;

#[test]
fn rgb_range_mask_reads_rgb_channel_order() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("frame");
    fill_pixels(
        &mut frame,
        &[
            Rgb8 { r: 10, g: 90, b: 5 },
            Rgb8 {
                r: 10,
                g: 150,
                b: 5,
            },
            Rgb8 {
                r: 100,
                g: 150,
                b: 5,
            },
        ],
    );
    let mut dst = mask(3, 1, 2);

    ColorMask::new(ColorMaskConfig::RgbRange {
        min: Rgb8 { r: 0, g: 120, b: 0 },
        max: Rgb8 {
            r: 80,
            g: 255,
            b: 80,
        },
    })
    .apply(ColorMaskArgs {
        src: (&frame).into(),
        dst: &mut dst,
    })
    .expect("mask");

    let plane = dst.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..3], &[0, 255, 0]);
    assert_eq!(&plane.data()[3..5], &[0xA5, 0xA5]);
}

#[test]
fn rgb_range_mask_reads_bgr_channel_order_without_swap_buffer() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .build()
    .expect("frame");
    fill_pixels(
        &mut frame,
        &[
            Rgb8 {
                r: 20,
                g: 140,
                b: 20,
            },
            Rgb8 {
                r: 20,
                g: 80,
                b: 20,
            },
        ],
    );
    let mut dst = mask(2, 1, 0);

    ColorMask::new(ColorMaskConfig::RgbRange {
        min: Rgb8 { r: 0, g: 120, b: 0 },
        max: Rgb8 {
            r: 80,
            g: 255,
            b: 80,
        },
    })
    .apply(ColorMaskArgs {
        src: (&frame).into(),
        dst: &mut dst,
    })
    .expect("mask");

    let plane = dst.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..2], &[255, 0]);
}

#[test]
fn rgb_range_mask_reads_yuyv_without_unpacking_frame() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .format(FixtureFormat::Yuyv)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data()
                .copy_from_slice(&[81, 90, 81, 240, 145, 54, 145, 34]);
        });
    let mut dst = mask(4, 1, 0);

    ColorMask::new(ColorMaskConfig::RgbRange {
        min: Rgb8 { r: 150, g: 0, b: 0 },
        max: Rgb8 {
            r: 255,
            g: 90,
            b: 90,
        },
    })
    .apply(ColorMaskArgs {
        src: (&frame).into(),
        dst: &mut dst,
    })
    .expect("mask");

    let plane = dst.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..4], &[255, 255, 0, 0]);
}

#[test]
fn rgb_range_mask_reads_nv12_chroma_directly() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .format(FixtureFormat::Nv12)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("y rows")
        .for_each_row_mut(|_, mut row| {
            row.data().copy_from_slice(&[81, 81, 145, 145]);
        });
    frame
        .visible_rows_mut(1)
        .expect("uv rows")
        .for_each_row_mut(|_, mut row| {
            row.data().copy_from_slice(&[90, 240, 54, 34]);
        });
    let mut dst = mask(4, 2, 0);

    ColorMask::new(ColorMaskConfig::RgbRange {
        min: Rgb8 { r: 150, g: 0, b: 0 },
        max: Rgb8 {
            r: 255,
            g: 90,
            b: 90,
        },
    })
    .apply(ColorMaskArgs {
        src: (&frame).into(),
        dst: &mut dst,
    })
    .expect("mask");

    let plane = dst.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..4], &[255, 255, 0, 0]);
    assert_eq!(&plane.data()[4..8], &[255, 255, 0, 0]);
}

#[test]
fn hsv_range_mask_supports_wraparound_hue() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("frame");
    fill_pixels(
        &mut frame,
        &[Rgb8 { r: 255, g: 0, b: 0 }, Rgb8 { r: 0, g: 255, b: 0 }],
    );
    let mut dst = mask(2, 1, 0);

    ColorMask::new(ColorMaskConfig::HsvRange(HsvRange {
        min_h: 350.0,
        max_h: 10.0,
        min_s: 0.8,
        max_s: 1.0,
        min_v: 0.8,
        max_v: 1.0,
    }))
    .apply(ColorMaskArgs {
        src: (&frame).into(),
        dst: &mut dst,
    })
    .expect("mask");

    let plane = dst.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..2], &[255, 0]);
}

#[test]
fn rgb_ranges_mask_matches_full_frame_bgra_oracle_with_padding() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .format(FixtureFormat::Bgra)
    .build()
    .expect("frame");
    let pixels = [
        Rgb8 {
            r: 220,
            g: 20,
            b: 20,
        },
        Rgb8 {
            r: 20,
            g: 190,
            b: 20,
        },
        Rgb8 {
            r: 20,
            g: 20,
            b: 220,
        },
        Rgb8 {
            r: 90,
            g: 90,
            b: 90,
        },
        Rgb8 {
            r: 250,
            g: 60,
            b: 40,
        },
        Rgb8 {
            r: 40,
            g: 40,
            b: 40,
        },
        Rgb8 {
            r: 30,
            g: 30,
            b: 240,
        },
        Rgb8 {
            r: 180,
            g: 120,
            b: 20,
        },
    ];
    write_packed_pixels(&mut frame, &pixels);
    let mut dst = mask(4, 2, 3);
    let config = ColorMaskConfig::RgbRanges(vec![
        (
            Rgb8 { r: 200, g: 0, b: 0 },
            Rgb8 {
                r: 255,
                g: 80,
                b: 80,
            },
        ),
        (
            Rgb8 { r: 0, g: 0, b: 180 },
            Rgb8 {
                r: 80,
                g: 80,
                b: 255,
            },
        ),
    ]);

    ColorMask::new(config.clone())
        .apply(ColorMaskArgs {
            src: (&frame).into(),
            dst: &mut dst,
        })
        .expect("mask");

    let expected = pixels
        .iter()
        .map(|&rgb| {
            if rgb_matches_any_range(rgb, &config) {
                255
            } else {
                0
            }
        })
        .collect::<Vec<_>>();
    assert_eq!(mask_visible_pixels(&dst), expected);

    let plane = dst.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[4..7], &[0xA5, 0xA5, 0xA5]);
    assert_eq!(&plane.data()[11..14], &[0xA5, 0xA5, 0xA5]);
}

#[test]
fn color_mask_matches_one_column_oracles_without_touching_padding() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 5,
    })
    .format(FixtureFormat::Rgba)
    .stride_padding(3)
    .build()
    .expect("frame");
    let pixels = [
        [220, 20, 20, 10],
        [20, 190, 20, 60],
        [20, 20, 220, 30],
        [90, 90, 90, 90],
        [250, 60, 40, 20],
    ];
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| row.data().copy_from_slice(&pixels[y]));

    let config = ColorMaskConfig::RgbRanges(vec![
        (
            Rgb8 { r: 200, g: 0, b: 0 },
            Rgb8 {
                r: 255,
                g: 80,
                b: 80,
            },
        ),
        (
            Rgb8 { r: 0, g: 0, b: 180 },
            Rgb8 {
                r: 80,
                g: 80,
                b: 255,
            },
        ),
    ]);
    let mut rgb_mask = mask(1, 5, 3);
    ColorMask::new(config)
        .apply(ColorMaskArgs {
            src: (&frame).into(),
            dst: &mut rgb_mask,
        })
        .expect("one-column RGB mask");
    assert_eq!(mask_visible_pixels(&rgb_mask), vec![255, 0, 255, 0, 255]);
    assert_mask_padding(&rgb_mask, 1, 5, 3);

    let mut gate = mask(1, 5, 3);
    gate.as_frame_mut()
        .visible_rows_mut(0)
        .expect("gate rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[0] = if matches!(y, 0 | 2 | 3) { 255 } else { 0 };
        });
    let mut alpha_mask = mask(1, 5, 3);
    ColorMask::new(ColorMaskConfig::AlphaRange { min: 0, max: 50 })
        .apply_masked(ColorMaskMaskedArgs {
            src: (&frame).into(),
            gate: &gate,
            dst: &mut alpha_mask,
        })
        .expect("one-column alpha mask");
    assert_eq!(mask_visible_pixels(&alpha_mask), vec![255, 0, 255, 0, 0]);
    assert_mask_padding(&alpha_mask, 1, 5, 3);
}

#[test]
fn color_mask_supports_hsl_luma_alpha_roi_and_mask_gate() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("frame");
    fill_pixels(
        &mut frame,
        &[
            Rgb8 { r: 255, g: 0, b: 0 },
            Rgb8 { r: 0, g: 255, b: 0 },
            Rgb8 {
                r: 10,
                g: 10,
                b: 10,
            },
        ],
    );
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data()[11] = 10);

    let mut hsl = mask(3, 1, 0);
    ColorMask::new(ColorMaskConfig::HslRange(HslRange {
        min_h: 100.0,
        max_h: 140.0,
        min_s: 0.9,
        max_s: 1.0,
        min_l: 0.4,
        max_l: 0.6,
    }))
    .apply(ColorMaskArgs {
        src: (&frame).into(),
        dst: &mut hsl,
    })
    .expect("hsl");
    assert_eq!(
        hsl.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[0, 255, 0]
    );

    let mut luma = mask(3, 1, 0);
    ColorMask::new(ColorMaskConfig::LumaRange { min: 140, max: 160 })
        .apply_roi(ColorMaskRoiArgs {
            src: (&frame).into(),
            dst: &mut luma,
            roi: eidos_frame::FrameRoi {
                x: 0,
                y: 0,
                width: 2,
                height: 1,
            },
        })
        .expect("luma roi");
    assert_eq!(
        luma.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[0, 255, 0]
    );

    let mut alpha = mask(3, 1, 0);
    let mut gate = mask(3, 1, 0);
    gate.as_frame_mut()
        .visible_rows_mut(0)
        .expect("gate rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[255, 0, 255]));
    ColorMask::new(ColorMaskConfig::AlphaRange { min: 0, max: 20 })
        .apply_masked(ColorMaskMaskedArgs {
            src: (&frame).into(),
            gate: &gate,
            dst: &mut alpha,
        })
        .expect("alpha masked");
    assert_eq!(
        alpha
            .as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[0, 0, 255]
    );
}

#[test]
fn rgb_range_mask_supports_rgba_and_preserves_source_alpha() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("frame");
    fill_pixels(
        &mut frame,
        &[Rgb8 {
            r: 10,
            g: 140,
            b: 10,
        }],
    );
    let mut dst = mask(1, 1, 0);

    ColorMask::new(ColorMaskConfig::RgbRange {
        min: Rgb8 { r: 0, g: 120, b: 0 },
        max: Rgb8 {
            r: 80,
            g: 255,
            b: 80,
        },
    })
    .apply(ColorMaskArgs {
        src: (&frame).into(),
        dst: &mut dst,
    })
    .expect("mask");

    assert_eq!(
        frame.visible_rows(0).expect("rows").row(0).unwrap().data()[3],
        77
    );
    assert_eq!(
        dst.as_frame().planes().pop().expect("mask plane").data()[0],
        255
    );
}

#[test]
fn rgb_range_mask_reads_bgra_without_swap_buffer() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgra)
    .build()
    .expect("frame");
    fill_pixels(
        &mut frame,
        &[
            Rgb8 {
                r: 10,
                g: 140,
                b: 10,
            },
            Rgb8 {
                r: 90,
                g: 140,
                b: 10,
            },
        ],
    );
    let mut dst = mask(2, 1, 2);

    ColorMask::new(ColorMaskConfig::RgbRange {
        min: Rgb8 { r: 0, g: 120, b: 0 },
        max: Rgb8 {
            r: 80,
            g: 255,
            b: 80,
        },
    })
    .apply(ColorMaskArgs {
        src: (&frame).into(),
        dst: &mut dst,
    })
    .expect("mask");

    let dst_plane = dst.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&dst_plane.data()[0..2], &[255, 0]);
    assert_eq!(&dst_plane.data()[2..4], &[0xA5, 0xA5]);
}

#[test]
fn rgb_range_mask_rejects_luma_source() {
    let frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .build()
    .expect("frame");
    let mut dst = mask(1, 1, 0);

    let err = ColorMask::new(ColorMaskConfig::RgbRange {
        min: Rgb8 { r: 0, g: 0, b: 0 },
        max: Rgb8 {
            r: 255,
            g: 255,
            b: 255,
        },
    })
    .apply(ColorMaskArgs {
        src: (&frame).into(),
        dst: &mut dst,
    })
    .expect_err("luma source should fail");

    assert!(matches!(err, EidosError::UnsupportedFormat { .. }));
}

#[test]
fn color_to_luma_writes_luma_frame_without_touching_padding() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .build()
    .expect("frame");
    fill_pixels(
        &mut frame,
        &[Rgb8 { r: 255, g: 0, b: 0 }, Rgb8 { r: 0, g: 255, b: 0 }],
    );
    let mut dst = LumaFrame::try_from_frame(
        FrameFixture::new(FixtureSize {
            width: 2,
            height: 1,
        })
        .stride_padding(2)
        .build()
        .expect("luma"),
    )
    .expect("luma wrapper");

    ColorToLuma::new()
        .apply(ColorToLumaArgs {
            src: (&frame).into(),
            dst: &mut dst,
        })
        .expect("luma conversion");

    let plane = dst.as_frame().planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..2], &[77, 149]);
    assert_eq!(&plane.data()[2..4], &[0xA5, 0xA5]);
}

#[test]
fn color_to_luma_preserves_padding_on_one_column_packed_rows() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 4,
    })
    .format(FixtureFormat::Bgra)
    .stride_padding(3)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            let rgb = match y {
                0 => Rgb8 { r: 255, g: 0, b: 0 },
                1 => Rgb8 { r: 0, g: 255, b: 0 },
                2 => Rgb8 { r: 0, g: 0, b: 255 },
                _ => Rgb8 {
                    r: 255,
                    g: 255,
                    b: 255,
                },
            };
            row.data()[..4].copy_from_slice(&[rgb.b, rgb.g, rgb.r, 77]);
        });
    let mut dst = LumaFrame::try_from_frame(
        FrameFixture::new(FixtureSize {
            width: 1,
            height: 4,
        })
        .stride_padding(2)
        .build()
        .expect("luma"),
    )
    .expect("luma wrapper");

    ColorToLuma::new()
        .apply(ColorToLumaArgs {
            src: (&frame).into(),
            dst: &mut dst,
        })
        .expect("one-column luma conversion");

    let plane = dst.as_frame().planes().pop().expect("plane");
    let stride = plane.stride();
    for (y, expected) in [77, 149, 29, 255].iter().enumerate() {
        assert_eq!(plane.data()[y * stride], *expected, "row {y}");
        assert_eq!(
            &plane.data()[y * stride + 1..y * stride + stride],
            &[0xA5; 2],
            "row {y} padding"
        );
    }
}

#[test]
fn color_to_luma_matches_all_packed_layouts_at_scalar_tail_widths() {
    const HEIGHT: usize = 3;
    for format in [
        FixtureFormat::Rgb3,
        FixtureFormat::Bgr3,
        FixtureFormat::Rgba,
        FixtureFormat::Bgra,
    ] {
        for width in [1usize, 2, 3, 7, 8, 9, 15, 16, 17, 31, 32, 33] {
            let size = FixtureSize {
                width: width as u32,
                height: HEIGHT as u32,
            };
            let pixels: Vec<_> = (0..width * HEIGHT)
                .map(|index| Rgb8 {
                    r: (index as u8).wrapping_mul(37).wrapping_add(1),
                    g: (index as u8).wrapping_mul(73).wrapping_add(19),
                    b: (index as u8).wrapping_mul(151).wrapping_add(41),
                })
                .collect();
            let mut src = FrameFixture::new(size)
                .format(format)
                .stride_padding(7)
                .build()
                .expect("packed source");
            let bpp = if matches!(format, FixtureFormat::Rgba | FixtureFormat::Bgra) {
                4
            } else {
                3
            };
            src.visible_rows_mut(0)
                .expect("source rows")
                .for_each_row_mut(|y, mut row| {
                    for (x, packed) in row.data().chunks_exact_mut(bpp).take(width).enumerate() {
                        let pixel = pixels[y * width + x];
                        if matches!(format, FixtureFormat::Rgb3 | FixtureFormat::Rgba) {
                            packed[..3].copy_from_slice(&[pixel.r, pixel.g, pixel.b]);
                        } else {
                            packed[..3].copy_from_slice(&[pixel.b, pixel.g, pixel.r]);
                        }
                        if bpp == 4 {
                            packed[3] = (x as u8).wrapping_add(y as u8).wrapping_mul(29);
                        }
                    }
                });
            let mut dst = LumaFrame::try_from_frame(
                FrameFixture::new(size)
                    .stride_padding(5)
                    .build()
                    .expect("luma destination"),
            )
            .expect("luma wrapper");

            ColorToLuma::new()
                .apply(ColorToLumaArgs {
                    src: (&src).into(),
                    dst: &mut dst,
                })
                .expect("color to luma");

            let src_plane = src.planes().pop().expect("source plane");
            let src_visible_bytes = width * bpp;
            for y in 0..HEIGHT {
                let padding = y * src_plane.stride() + src_visible_bytes;
                assert_eq!(&src_plane.data()[padding..padding + 7], &[0xa5; 7]);
            }

            let dst_plane = dst.as_frame().planes().pop().expect("destination plane");
            for y in 0..HEIGHT {
                for x in 0..width {
                    let pixel = pixels[y * width + x];
                    let sum = 77 * u16::from(pixel.r)
                        + 150 * u16::from(pixel.g)
                        + 29 * u16::from(pixel.b);
                    assert_eq!(
                        dst_plane.data()[y * dst_plane.stride() + x],
                        ((sum + 128) >> 8) as u8,
                        "format={format:?} width={width} x={x} y={y}"
                    );
                }
                let padding = y * dst_plane.stride() + width;
                assert_eq!(&dst_plane.data()[padding..padding + 5], &[0xa5; 5]);
            }
        }
    }
}

#[test]
fn color_mask_output_is_accepted_by_contour_api() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("frame");
    fill_pixels(
        &mut frame,
        &[
            Rgb8 { r: 0, g: 0, b: 0 },
            Rgb8 { r: 255, g: 0, b: 0 },
            Rgb8 { r: 0, g: 0, b: 0 },
        ],
    );
    let mut dst = mask(3, 1, 0);

    ColorMask::new(ColorMaskConfig::RgbRange {
        min: Rgb8 { r: 200, g: 0, b: 0 },
        max: Rgb8 {
            r: 255,
            g: 30,
            b: 30,
        },
    })
    .apply(ColorMaskArgs {
        src: (&frame).into(),
        dst: &mut dst,
    })
    .expect("mask");

    let contours = ContourFinder::default()
        .apply(ContourFinderArgs { mask: &dst })
        .expect("contours")
        .clone();

    assert_eq!(contours.items.len(), 1);
    assert_eq!(contours.items[0].points.len(), 1);
}

#[test]
fn color_mask_rejects_compressed_source() {
    let frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .format(FixtureFormat::Mjpg)
    .build()
    .expect("compressed");
    let mut dst = mask(2, 2, 0);

    let err = ColorMask::new(ColorMaskConfig::RgbRange {
        min: Rgb8 { r: 0, g: 0, b: 0 },
        max: Rgb8 {
            r: 255,
            g: 255,
            b: 255,
        },
    })
    .apply(ColorMaskArgs {
        src: (&frame).into(),
        dst: &mut dst,
    })
    .expect_err("compressed source should fail");

    assert!(matches!(
        err,
        EidosError::UnsupportedFormat { .. } | EidosError::FrameNotReadable { .. }
    ));
}

#[test]
fn luma_range_mask_matches_per_pixel_luma_oracle_for_every_packed_layout_and_tail() {
    use eidos_test_fixtures::FixturePattern;

    let layouts = [
        (FixtureFormat::Rgb3, 3, [0, 1, 2]),
        (FixtureFormat::Rgb3FourCc, 3, [0, 1, 2]),
        (FixtureFormat::Bgr3, 3, [2, 1, 0]),
        (FixtureFormat::Bg24, 3, [2, 1, 0]),
        (FixtureFormat::Rgba, 4, [0, 1, 2]),
        (FixtureFormat::Bgra, 4, [2, 1, 0]),
    ];
    let ranges = [
        (64, 192),
        (0, 255),
        (0, 0),
        (255, 255),
        (200, 100),
        (127, 128),
    ];
    for (format, bpp, [r, g, b]) in layouts {
        for width in 1..=70u32 {
            let height = 3;
            let frame = FrameFixture::new(FixtureSize { width, height })
                .format(format)
                .stride_padding(5)
                .pattern(FixturePattern::DeterministicNoise {
                    seed: 0x1A7E_0000 ^ width,
                    low: 0,
                    high: 255,
                })
                .build()
                .expect("packed source");
            let rows = frame.visible_rows(0).expect("source rows");
            for (min, max) in ranges {
                let mut dst = mask(width, height, 3);
                ColorMask::new(ColorMaskConfig::LumaRange { min, max })
                    .apply(ColorMaskArgs {
                        src: (&frame).into(),
                        dst: &mut dst,
                    })
                    .expect("luma range mask");
                let out = dst.as_frame().visible_rows(0).expect("mask rows");
                for y in 0..height as usize {
                    let src = rows.row(y).expect("source row").data();
                    let actual = out.row(y).expect("mask row").data();
                    for x in 0..width as usize {
                        let pixel = &src[x * bpp..];
                        let luma = eidos_frame::rgb8_luma(Rgb8 {
                            r: pixel[r],
                            g: pixel[g],
                            b: pixel[b],
                        });
                        let expected = if (min..=max).contains(&luma) { 255 } else { 0 };
                        assert_eq!(
                            actual[x], expected,
                            "{format:?} width {width} y {y} x {x} range {min}..={max}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn merge_masks_is_the_bytewise_or_of_every_input() {
    for (width, height) in [(1u32, 1u32), (5, 3), (17, 4), (64, 9)] {
        let pixels = (width * height) as usize;
        let sources: Vec<Vec<u8>> = (0..3u32)
            .map(|seed| {
                (0..pixels)
                    .map(|index| ((index as u32).wrapping_mul(2_654_435_761) ^ (seed * 97)) as u8)
                    .collect()
            })
            .collect();
        let masks: Vec<eidos_core::MaskFrame> = sources
            .iter()
            .enumerate()
            .map(|(index, values)| {
                let mut frame = mask(width, height, index);
                let stride = frame.as_frame().planes()[0].stride();
                {
                    let mut write = frame.as_frame_mut().write().expect("write");
                    let plane = write.plane(0).expect("plane");
                    for y in 0..height as usize {
                        let row = &values[y * width as usize..(y + 1) * width as usize];
                        plane.data[y * stride..y * stride + width as usize].copy_from_slice(row);
                    }
                }
                frame
            })
            .collect();
        for count in 0..=masks.len() {
            let inputs: Vec<&eidos_core::MaskFrame> = masks[..count].iter().collect();
            let mut dst = mask(width, height, 7);
            MergeMasks::new()
                .apply(MergeMasksArgs {
                    masks: &inputs,
                    dst: &mut dst,
                })
                .expect("merge masks");
            let rows = dst.as_frame().visible_rows(0).expect("rows");
            for y in 0..height as usize {
                let actual = &rows.row(y).expect("row").data()[..width as usize];
                let expected: Vec<u8> = (0..width as usize)
                    .map(|x| {
                        sources[..count]
                            .iter()
                            .fold(0u8, |acc, values| acc | values[y * width as usize + x])
                    })
                    .collect();
                assert_eq!(
                    actual,
                    expected.as_slice(),
                    "{count} masks {width}x{height} row {y}"
                );
            }
        }
    }
}
