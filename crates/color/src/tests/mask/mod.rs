use super::*;
use crate::tests::helpers::{fill_pixels, mask};
use eidos_core::{FrameLease, LumaFrame};
use eidos_frame::{FrameFormatClass, PackedChannels};
use eidos_test_fixtures::{FixtureFormat, FixtureSize, FrameFixture};

use eidos_contour::{ContourFinder, ContourFinderArgs};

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
        src: &frame,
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
        src: &frame,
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
        src: &frame,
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
        src: &frame,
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
        src: &frame,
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
            src: &frame,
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
            src: &frame,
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
            src: &frame,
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
        src: &frame,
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
            src: &frame,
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
            src: &frame,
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
        src: &frame,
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
        src: &frame,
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
        src: &frame,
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
            src: &frame,
            dst: &mut dst,
        })
        .expect("luma conversion");

    let plane = dst.as_frame().planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..2], &[76, 149]);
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
            src: &frame,
            dst: &mut dst,
        })
        .expect("one-column luma conversion");

    let plane = dst.as_frame().planes().pop().expect("plane");
    let stride = plane.stride();
    for (y, expected) in [76, 149, 28, 255].iter().enumerate() {
        assert_eq!(plane.data()[y * stride], *expected, "row {y}");
        assert_eq!(
            &plane.data()[y * stride + 1..y * stride + stride],
            &[0xA5; 2],
            "row {y} padding"
        );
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
        src: &frame,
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
        src: &frame,
        dst: &mut dst,
    })
    .expect_err("compressed source should fail");

    assert!(matches!(
        err,
        EidosError::UnsupportedFormat { .. } | EidosError::FrameNotReadable { .. }
    ));
}

fn write_packed_pixels(frame: &mut FrameLease, pixels: &[Rgb8]) {
    let channels = match FrameFormatClass::from_fourcc(frame.descriptor().fourcc) {
        FrameFormatClass::PackedColor(channels) => channels,
        other => panic!("expected packed color, got {other:?}"),
    };
    let bpp = channels.bytes_per_pixel();
    let mut next = pixels.iter();
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            for chunk in row.data().chunks_exact_mut(bpp) {
                let pixel = next.next().expect("pixel");
                match channels {
                    PackedChannels::Rgb | PackedChannels::Rgba => {
                        chunk[0] = pixel.r;
                        chunk[1] = pixel.g;
                        chunk[2] = pixel.b;
                    }
                    PackedChannels::Bgr | PackedChannels::Bgra => {
                        chunk[0] = pixel.b;
                        chunk[1] = pixel.g;
                        chunk[2] = pixel.r;
                    }
                }
                if bpp == 4 {
                    chunk[3] = 77;
                }
            }
        });
    assert!(next.next().is_none(), "too many source pixels");
}

fn rgb_matches_any_range(rgb: Rgb8, config: &ColorMaskConfig) -> bool {
    let ColorMaskConfig::RgbRanges(ranges) = config else {
        panic!("expected RGB ranges");
    };
    ranges.iter().any(|(min, max)| {
        (min.r..=max.r).contains(&rgb.r)
            && (min.g..=max.g).contains(&rgb.g)
            && (min.b..=max.b).contains(&rgb.b)
    })
}

fn mask_visible_pixels(mask: &eidos_core::MaskFrame) -> Vec<u8> {
    let rows = mask.as_frame().visible_rows(0).expect("rows");
    let mut pixels = Vec::with_capacity(rows.row_bytes() * rows.len());
    for y in 0..rows.len() {
        pixels.extend_from_slice(rows.row(y).expect("row").data());
    }
    pixels
}

fn assert_mask_padding(
    mask: &eidos_core::MaskFrame,
    visible_row_bytes: usize,
    height: usize,
    padding: usize,
) {
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    let stride = plane.stride();
    for y in 0..height {
        let start = y * stride + visible_row_bytes;
        assert_eq!(
            &plane.data()[start..start + padding],
            vec![0xA5; padding].as_slice(),
            "padding row {y}"
        );
    }
}
