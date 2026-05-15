use super::*;
use crate::tests::helpers::fill_pixels;
use eidos_core::{FrameLease, Rgba8};
use eidos_frame::{FrameFormatClass, PackedChannels};
use eidos_test_fixtures::{FixtureFormat, FixtureSize, FrameFixture};

#[test]
fn color_adjust_mutates_rgb_in_place_without_touching_padding() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .stride_padding(2)
    .build()
    .expect("frame");
    fill_pixels(
        &mut frame,
        &[
            Rgb8 {
                r: 100,
                g: 120,
                b: 140,
            },
            Rgb8 {
                r: 200,
                g: 210,
                b: 220,
            },
        ],
    );

    ColorAdjust::new(ColorAdjustConfig {
        brightness: 10.0,
        contrast: 1.0,
        saturation: 1.0,
        hue_degrees: 0.0,
    })
    .apply(ColorAdjustArgs { frame: &mut frame })
    .expect("adjust");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..6], &[110, 130, 150, 210, 220, 230]);
    assert_eq!(&plane.data()[6..8], &[0xA5, 0xA5]);
}

#[test]
fn color_adjust_handles_bgr_order_and_preserves_alpha() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .format(FixtureFormat::Bgra)
    .build()
    .expect("frame");
    fill_pixels(
        &mut frame,
        &[Rgb8 {
            r: 100,
            g: 128,
            b: 156,
        }],
    );

    ColorAdjust::new(ColorAdjustConfig {
        brightness: 0.0,
        contrast: 2.0,
        saturation: 1.0,
        hue_degrees: 0.0,
    })
    .apply(ColorAdjustArgs { frame: &mut frame })
    .expect("adjust");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..4], &[184, 128, 72, 77]);
}

#[test]
fn color_adjust_applies_hue_and_saturation_in_place() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("frame");
    fill_pixels(
        &mut frame,
        &[
            Rgb8 { r: 255, g: 0, b: 0 },
            Rgb8 {
                r: 160,
                g: 80,
                b: 80,
            },
        ],
    );

    ColorAdjust::new(ColorAdjustConfig {
        brightness: 0.0,
        contrast: 1.0,
        saturation: 0.5,
        hue_degrees: 120.0,
    })
    .apply(ColorAdjustArgs { frame: &mut frame })
    .expect("adjust");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..3], &[128, 255, 128]);
    assert_eq!(&plane.data()[3..6], &[120, 160, 120]);
}

#[test]
fn color_adjust_rejects_luma_frame() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .build()
    .expect("frame");

    let err = ColorAdjust::new(ColorAdjustConfig::default())
        .apply(ColorAdjustArgs { frame: &mut frame })
        .expect_err("luma source should fail");

    assert!(matches!(err, EidosError::UnsupportedFormat { .. }));
}

#[test]
fn color_adjust_rejects_read_only_frame() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .read_only()
    .build()
    .expect("frame");

    let err = ColorAdjust::new(ColorAdjustConfig::default())
        .apply(ColorAdjustArgs { frame: &mut frame })
        .expect_err("read-only source should fail");

    assert!(matches!(err, EidosError::FrameNotWritable { .. }));
}

#[test]
fn channel_swap_copies_rgb_to_bgr_order_without_touching_padding() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("src");
    fill_pixels(
        &mut src,
        &[Rgb8 { r: 1, g: 2, b: 3 }, Rgb8 { r: 4, g: 5, b: 6 }],
    );
    let mut dst = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .stride_padding(2)
    .build()
    .expect("dst");

    ChannelSwap::new()
        .apply(ColorConvertArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("channel swap");

    let plane = dst.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..6], &[3, 2, 1, 6, 5, 4]);
    assert_eq!(&plane.data()[6..8], &[0xA5, 0xA5]);
}

#[test]
fn channel_swap_uses_direct_alpha_add_and_drop_rows() {
    let cases = [
        (
            FixtureFormat::Rgb3,
            FixtureFormat::Rgba,
            vec![1, 2, 3, 255, 4, 5, 6, 255],
        ),
        (
            FixtureFormat::Rgba,
            FixtureFormat::Rgb3,
            vec![1, 2, 3, 4, 5, 6],
        ),
        (
            FixtureFormat::Bgr3,
            FixtureFormat::Bgra,
            vec![3, 2, 1, 255, 6, 5, 4, 255],
        ),
        (
            FixtureFormat::Bgra,
            FixtureFormat::Bgr3,
            vec![3, 2, 1, 6, 5, 4],
        ),
    ];
    for (src_format, dst_format, expected) in cases {
        let mut src = FrameFixture::new(FixtureSize {
            width: 2,
            height: 1,
        })
        .format(src_format)
        .build()
        .expect("src");
        fill_pixels(
            &mut src,
            &[Rgb8 { r: 1, g: 2, b: 3 }, Rgb8 { r: 4, g: 5, b: 6 }],
        );
        let mut dst = FrameFixture::new(FixtureSize {
            width: 2,
            height: 1,
        })
        .format(dst_format)
        .stride_padding(2)
        .build()
        .expect("dst");

        ChannelSwap::new()
            .apply(ColorConvertArgs {
                src: &src,
                dst: &mut dst,
            })
            .expect("channel copy");

        let plane = dst.planes().pop().expect("plane");
        assert_eq!(
            &plane.data()[..expected.len()],
            expected.as_slice(),
            "{src_format:?} -> {dst_format:?}"
        );
        assert_eq!(
            &plane.data()[expected.len()..expected.len() + 2],
            &[0xA5, 0xA5],
            "{src_format:?} -> {dst_format:?} padding"
        );
    }
}

#[test]
fn channel_swap_matches_expected_odd_and_degenerate_shapes() {
    let pixels = [
        Rgba8 {
            r: 1,
            g: 2,
            b: 3,
            a: 4,
        },
        Rgba8 {
            r: 10,
            g: 20,
            b: 30,
            a: 40,
        },
        Rgba8 {
            r: 100,
            g: 110,
            b: 120,
            a: 130,
        },
    ];
    for (width, height) in [(3, 1), (1, 3)] {
        let src = packed_frame(FixtureFormat::Rgba, width, height, 2, &pixels);
        let mut dst = FrameFixture::new(FixtureSize { width, height })
            .format(FixtureFormat::Bgra)
            .stride_padding(3)
            .build()
            .expect("dst");

        ChannelSwap::new()
            .apply(ColorConvertArgs {
                src: &src,
                dst: &mut dst,
            })
            .expect("channel swap");

        assert_eq!(
            visible_packed_pixels(&dst, FixtureFormat::Bgra, width as usize, height as usize),
            pixels,
            "{width}x{height}"
        );
        assert_row_padding(
            &dst,
            width as usize,
            height as usize,
            packed_bpp(FixtureFormat::Bgra),
            3,
        );
    }
}

#[test]
fn in_place_channel_swap_and_alpha_helpers_mutate_supported_layouts() {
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
            r: 100,
            g: 150,
            b: 200,
        }],
    );

    InPlaceChannelSwap::new()
        .apply(ColorAdjustArgs { frame: &mut frame })
        .expect("swap");
    assert_eq!(
        &frame.planes().pop().expect("swapped plane").data()[0..4],
        &[200, 150, 100, 77]
    );

    AlphaPremultiply::new()
        .apply(ColorAdjustArgs { frame: &mut frame })
        .expect("premultiply");
    assert_eq!(
        &frame.planes().pop().expect("premul plane").data()[0..4],
        &[60, 45, 30, 77]
    );

    AlphaUnpremultiply::new()
        .apply(ColorAdjustArgs { frame: &mut frame })
        .expect("unpremultiply");
    assert_eq!(
        &frame.planes().pop().expect("unpremul plane").data()[0..4],
        &[199, 149, 99, 77]
    );
}

#[test]
fn alpha_premultiply_and_unpremultiply_match_edge_value_oracles() {
    let pixels = [
        Rgba8 {
            r: 255,
            g: 128,
            b: 64,
            a: 0,
        },
        Rgba8 {
            r: 255,
            g: 128,
            b: 64,
            a: 1,
        },
        Rgba8 {
            r: 255,
            g: 128,
            b: 64,
            a: 127,
        },
        Rgba8 {
            r: 255,
            g: 128,
            b: 64,
            a: 255,
        },
    ];

    for format in [FixtureFormat::Rgba, FixtureFormat::Bgra] {
        let mut frame = packed_frame(format, 4, 1, 2, &pixels);
        AlphaPremultiply::new()
            .apply(ColorAdjustArgs { frame: &mut frame })
            .expect("premultiply");

        let premultiplied = pixels
            .iter()
            .copied()
            .map(alpha_premultiply_oracle)
            .collect::<Vec<_>>();
        assert_eq!(
            visible_packed_pixels(&frame, format, 4, 1),
            premultiplied,
            "premultiply {format:?}"
        );

        AlphaUnpremultiply::new()
            .apply(ColorAdjustArgs { frame: &mut frame })
            .expect("unpremultiply");
        let unpremultiplied = premultiplied
            .iter()
            .copied()
            .map(alpha_unpremultiply_oracle)
            .collect::<Vec<_>>();
        assert_eq!(
            visible_packed_pixels(&frame, format, 4, 1),
            unpremultiplied,
            "unpremultiply {format:?}"
        );

        let plane = frame.planes().pop().expect("plane");
        assert_eq!(&plane.data()[4 * packed_bpp(format)..], &[0xA5, 0xA5]);
    }
}

#[test]
fn alpha_helpers_match_expected_odd_and_degenerate_shapes() {
    let pixels = [
        Rgba8 {
            r: 255,
            g: 128,
            b: 64,
            a: 32,
        },
        Rgba8 {
            r: 32,
            g: 128,
            b: 255,
            a: 96,
        },
        Rgba8 {
            r: 200,
            g: 100,
            b: 50,
            a: 192,
        },
    ];
    for (format, width, height) in [(FixtureFormat::Rgba, 3, 1), (FixtureFormat::Bgra, 1, 3)] {
        let mut frame = packed_frame(format, width, height, 3, &pixels);
        AlphaPremultiply::new()
            .apply(ColorAdjustArgs { frame: &mut frame })
            .expect("premultiply");
        let premultiplied = pixels
            .iter()
            .copied()
            .map(alpha_premultiply_oracle)
            .collect::<Vec<_>>();
        assert_eq!(
            visible_packed_pixels(&frame, format, width as usize, height as usize),
            premultiplied,
            "premultiply {format:?} {width}x{height}"
        );

        AlphaUnpremultiply::new()
            .apply(ColorAdjustArgs { frame: &mut frame })
            .expect("unpremultiply");
        let unpremultiplied = premultiplied
            .iter()
            .copied()
            .map(alpha_unpremultiply_oracle)
            .collect::<Vec<_>>();
        assert_eq!(
            visible_packed_pixels(&frame, format, width as usize, height as usize),
            unpremultiplied,
            "unpremultiply {format:?} {width}x{height}"
        );

        assert_row_padding(
            &frame,
            width as usize,
            height as usize,
            packed_bpp(format),
            3,
        );
    }
}

#[test]
fn rgb_to_hsv_converts_packed_frame_and_preserves_alpha() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("src");
    fill_pixels(
        &mut src,
        &[Rgb8 { r: 255, g: 0, b: 0 }, Rgb8 { r: 0, g: 0, b: 255 }],
    );
    let mut dst = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("dst");

    RgbToHsvFrame::new()
        .apply(ColorConvertArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("rgb to hsv");

    let plane = dst.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..4], &[0, 255, 255, 77]);
    assert_eq!(&plane.data()[4..8], &[170, 255, 255, 77]);
}

#[test]
fn prepared_rgb_to_hsv_matches_direct_conversion() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .format(FixtureFormat::Rgba)
    .stride_padding(3)
    .build()
    .expect("src");
    fill_pixels(
        &mut src,
        &[
            Rgb8 { r: 255, g: 0, b: 0 },
            Rgb8 { r: 0, g: 255, b: 0 },
            Rgb8 { r: 0, g: 0, b: 255 },
            Rgb8 {
                r: 64,
                g: 128,
                b: 192,
            },
            Rgb8 {
                r: 201,
                g: 44,
                b: 99,
            },
            Rgb8 {
                r: 12,
                g: 34,
                b: 56,
            },
        ],
    );
    let mut direct = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .format(FixtureFormat::Bgra)
    .stride_padding(5)
    .build()
    .expect("direct");
    let mut prepared = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .format(FixtureFormat::Bgra)
    .stride_padding(5)
    .build()
    .expect("prepared");

    let op = RgbToHsvFrame::new();
    let plan = op.prepare(&src, &prepared).expect("plan");
    RgbToHsvFrame::new()
        .apply(ColorConvertArgs {
            src: &src,
            dst: &mut direct,
        })
        .expect("direct");
    RgbToHsvFrame::new()
        .apply_prepared(
            plan,
            ColorConvertArgs {
                src: &src,
                dst: &mut prepared,
            },
        )
        .expect("prepared");

    assert_eq!(
        direct.planes().pop().expect("direct").data(),
        prepared.planes().pop().expect("prepared").data()
    );
}

#[test]
fn prepared_rgb_to_lab_plan_reuses_static_tables_across_frames() {
    let pixels_a = [
        Rgb8 { r: 255, g: 0, b: 0 },
        Rgb8 { r: 0, g: 255, b: 0 },
        Rgb8 { r: 0, g: 0, b: 255 },
        Rgb8 {
            r: 64,
            g: 128,
            b: 192,
        },
    ];
    let pixels_b = [
        Rgb8 {
            r: 12,
            g: 34,
            b: 56,
        },
        Rgb8 {
            r: 201,
            g: 44,
            b: 99,
        },
        Rgb8 {
            r: 123,
            g: 222,
            b: 17,
        },
        Rgb8 {
            r: 250,
            g: 240,
            b: 230,
        },
    ];
    let mut src_a = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .format(FixtureFormat::Rgba)
    .stride_padding(2)
    .build()
    .expect("src a");
    fill_pixels(&mut src_a, &pixels_a);
    let mut src_b = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .format(FixtureFormat::Rgba)
    .stride_padding(2)
    .build()
    .expect("src b");
    fill_pixels(&mut src_b, &pixels_b);

    let mut direct_a = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .format(FixtureFormat::Bgra)
    .stride_padding(3)
    .build()
    .expect("direct a");
    let mut direct_b = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .format(FixtureFormat::Bgra)
    .stride_padding(3)
    .build()
    .expect("direct b");
    let mut prepared_a = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .format(FixtureFormat::Bgra)
    .stride_padding(3)
    .build()
    .expect("prepared a");
    let mut prepared_b = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .format(FixtureFormat::Bgra)
    .stride_padding(3)
    .build()
    .expect("prepared b");

    let plan = RgbToLabFrame::new()
        .prepare(&src_a, &prepared_a)
        .expect("plan");
    RgbToLabFrame::new()
        .apply(ColorConvertArgs {
            src: &src_a,
            dst: &mut direct_a,
        })
        .expect("direct a");
    RgbToLabFrame::new()
        .apply(ColorConvertArgs {
            src: &src_b,
            dst: &mut direct_b,
        })
        .expect("direct b");
    let mut op = RgbToLabFrame::new();
    op.apply_prepared(
        plan,
        ColorConvertArgs {
            src: &src_a,
            dst: &mut prepared_a,
        },
    )
    .expect("prepared a");
    op.apply_prepared(
        plan,
        ColorConvertArgs {
            src: &src_b,
            dst: &mut prepared_b,
        },
    )
    .expect("prepared b");

    assert_eq!(
        direct_a.planes().pop().expect("direct a").data(),
        prepared_a.planes().pop().expect("prepared a").data()
    );
    assert_eq!(
        direct_b.planes().pop().expect("direct b").data(),
        prepared_b.planes().pop().expect("prepared b").data()
    );
}

#[test]
fn prepared_conversion_rejects_wrong_algorithm_for_operation() {
    let src = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("src");
    let mut dst = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("dst");

    let plan = PreparedColorConvertPlan::new(ColorConversionAlgorithm::LabToRgb, &src, &dst)
        .expect("plan");
    let err = RgbToHsvFrame::new()
        .apply_prepared(
            plan,
            ColorConvertArgs {
                src: &src,
                dst: &mut dst,
            },
        )
        .expect_err("wrong algorithm");

    assert!(matches!(
        err,
        eidos_core::EidosError::IncompatibleFrames { .. }
    ));
}

#[test]
fn rgb_to_hsv_adds_opaque_alpha_for_rgb_to_rgba_output() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("src");
    fill_pixels(
        &mut src,
        &[Rgb8 { r: 255, g: 0, b: 0 }, Rgb8 { r: 0, g: 255, b: 0 }],
    );
    let mut dst = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("dst");

    RgbToHsvFrame::new()
        .apply(ColorConvertArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("rgb to hsv");

    let plane = dst.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..4], &[0, 255, 255, 255]);
    assert_eq!(&plane.data()[4..8], &[85, 255, 255, 255]);
}

#[test]
fn rgb_to_hsv_drops_alpha_for_rgba_to_rgb_output() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("src");
    fill_pixels(
        &mut src,
        &[Rgb8 { r: 255, g: 0, b: 0 }, Rgb8 { r: 0, g: 0, b: 255 }],
    );
    let mut dst = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("dst");

    RgbToHsvFrame::new()
        .apply(ColorConvertArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("rgb to hsv");

    let plane = dst.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..3], &[0, 255, 255]);
    assert_eq!(&plane.data()[3..6], &[170, 255, 255]);
}

#[test]
fn rgb_to_hsv_roi_matches_encoded_oracle_without_touching_other_pixels() {
    let pixels = [
        Rgb8 { r: 255, g: 0, b: 0 },
        Rgb8 {
            r: 200,
            g: 100,
            b: 50,
        },
        Rgb8 {
            r: 40,
            g: 120,
            b: 200,
        },
        Rgb8 { r: 0, g: 255, b: 0 },
    ];
    let mut src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("src");
    fill_pixels(&mut src, &pixels);
    let mut roi = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("roi");

    RgbToHsvFrame::new()
        .apply_roi(ColorConvertRoiArgs {
            src: &src,
            dst: &mut roi,
            roi: eidos_frame::FrameRoi {
                x: 1,
                y: 0,
                width: 2,
                height: 1,
            },
        })
        .expect("roi hsv");

    let roi_plane = roi.planes().pop().expect("roi plane");
    let expected_left = crate::rows::rgb_to_encoded_hsv(pixels[1]);
    let expected_right = crate::rows::rgb_to_encoded_hsv(pixels[2]);
    assert_eq!(&roi_plane.data()[0..4], &[0, 0, 0, 0]);
    assert_eq!(
        &roi_plane.data()[4..12],
        &[
            expected_left.r,
            expected_left.g,
            expected_left.b,
            77,
            expected_right.r,
            expected_right.g,
            expected_right.b,
            77
        ]
    );
    assert_eq!(&roi_plane.data()[12..16], &[0, 0, 0, 0]);
}

#[test]
fn hsv_to_rgb_converts_encoded_hsv_frame() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data()[0..3].copy_from_slice(&[0, 255, 255]);
            row.data()[3..6].copy_from_slice(&[85, 255, 255]);
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("dst");

    HsvToRgbFrame::new()
        .apply(ColorConvertArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("hsv to rgb");

    let plane = dst.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..3], &[255, 0, 0]);
    assert_eq!(&plane.data()[3..6], &[0, 255, 0]);
}

#[test]
fn hsv_to_rgb_roi_matches_encoded_oracle_without_touching_other_pixels() {
    let pixels = [
        Rgb8 { r: 255, g: 0, b: 0 },
        Rgb8 {
            r: 200,
            g: 100,
            b: 50,
        },
        Rgb8 {
            r: 40,
            g: 120,
            b: 200,
        },
        Rgb8 { r: 0, g: 255, b: 0 },
    ];
    let mut rgb_src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("rgb src");
    fill_pixels(&mut rgb_src, &pixels);
    let mut hsv_src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("hsv src");
    let mut roi = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("roi");

    RgbToHsvFrame::new()
        .apply(ColorConvertArgs {
            src: &rgb_src,
            dst: &mut hsv_src,
        })
        .expect("rgb to hsv");
    HsvToRgbFrame::new()
        .apply_roi(ColorConvertRoiArgs {
            src: &hsv_src,
            dst: &mut roi,
            roi: eidos_frame::FrameRoi {
                x: 1,
                y: 0,
                width: 2,
                height: 1,
            },
        })
        .expect("roi hsv to rgb");

    let roi_plane = roi.planes().pop().expect("roi plane");
    let hsv_left = crate::rows::rgb_to_encoded_hsv(pixels[1]);
    let hsv_right = crate::rows::rgb_to_encoded_hsv(pixels[2]);
    let expected_left = crate::rows::encoded_hsv_to_rgb(hsv_left.r, hsv_left.g, hsv_left.b);
    let expected_right = crate::rows::encoded_hsv_to_rgb(hsv_right.r, hsv_right.g, hsv_right.b);
    assert_eq!(&roi_plane.data()[0..4], &[0, 0, 0, 0]);
    assert_eq!(
        &roi_plane.data()[4..12],
        &[
            expected_left.r,
            expected_left.g,
            expected_left.b,
            77,
            expected_right.r,
            expected_right.g,
            expected_right.b,
            77
        ]
    );
    assert_eq!(&roi_plane.data()[12..16], &[0, 0, 0, 0]);
}

#[test]
fn rgb_to_ycbcr_converts_packed_frame_and_preserves_alpha() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("src");
    fill_pixels(
        &mut src,
        &[
            Rgb8 { r: 255, g: 0, b: 0 },
            Rgb8 {
                r: 128,
                g: 128,
                b: 128,
            },
        ],
    );
    let mut dst = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("dst");

    RgbToYcbcrFrame::new()
        .apply(ColorConvertArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("rgb to ycbcr");

    let plane = dst.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..4], &[76, 85, 255, 77]);
    assert_eq!(&plane.data()[4..8], &[128, 128, 128, 77]);
}

#[test]
fn ycbcr_to_rgb_converts_packed_frame() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data()[0..3].copy_from_slice(&[76, 85, 255]);
            row.data()[3..6].copy_from_slice(&[128, 128, 128]);
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("dst");

    YcbcrToRgbFrame::new()
        .apply(ColorConvertArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("ycbcr to rgb");

    let plane = dst.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..3], &[254, 0, 0]);
    assert_eq!(&plane.data()[3..6], &[128, 128, 128]);
}

#[test]
fn ycbcr_round_trip_paths_match_full_frame_packed_oracles() {
    let pixels = [
        Rgba8 {
            r: 255,
            g: 0,
            b: 0,
            a: 17,
        },
        Rgba8 {
            r: 0,
            g: 255,
            b: 0,
            a: 33,
        },
        Rgba8 {
            r: 0,
            g: 0,
            b: 255,
            a: 49,
        },
        Rgba8 {
            r: 64,
            g: 128,
            b: 192,
            a: 65,
        },
        Rgba8 {
            r: 255,
            g: 255,
            b: 255,
            a: 81,
        },
        Rgba8 {
            r: 12,
            g: 34,
            b: 56,
            a: 97,
        },
    ];

    for format in [
        FixtureFormat::Rgb3,
        FixtureFormat::Bgr3,
        FixtureFormat::Rgba,
        FixtureFormat::Bgra,
    ] {
        let src = packed_frame(format, 3, 2, 2, &pixels);
        let mut ycbcr = FrameFixture::new(FixtureSize {
            width: 3,
            height: 2,
        })
        .format(format)
        .stride_padding(2)
        .build()
        .expect("ycbcr");
        let mut round_trip = FrameFixture::new(FixtureSize {
            width: 3,
            height: 2,
        })
        .format(format)
        .stride_padding(2)
        .build()
        .expect("round trip");

        RgbToYcbcrFrame::new()
            .apply(ColorConvertArgs {
                src: &src,
                dst: &mut ycbcr,
            })
            .expect("rgb to ycbcr");
        YcbcrToRgbFrame::new()
            .apply(ColorConvertArgs {
                src: &ycbcr,
                dst: &mut round_trip,
            })
            .expect("ycbcr to rgb");

        let ycbcr_expected = pixels
            .iter()
            .copied()
            .map(|pixel| rgb_to_ycbcr_oracle(pixel, format))
            .collect::<Vec<_>>();
        assert_eq!(
            visible_packed_pixels(&ycbcr, format, 3, 2),
            ycbcr_expected,
            "YCbCr format {format:?}"
        );
        let rgb_expected = ycbcr_expected
            .iter()
            .copied()
            .map(ycbcr_to_rgb_oracle)
            .collect::<Vec<_>>();
        assert_eq!(
            visible_packed_pixels(&round_trip, format, 3, 2),
            rgb_expected,
            "round trip format {format:?}"
        );

        let plane = ycbcr.planes().pop().expect("ycbcr plane");
        let stride = plane.stride();
        assert_eq!(&plane.data()[3 * packed_bpp(format)..stride], &[0xA5, 0xA5]);
    }
}

#[test]
fn ycbcr_roi_conversions_match_oracles_without_touching_other_pixels() {
    let pixels = [
        Rgba8 {
            r: 255,
            g: 0,
            b: 0,
            a: 17,
        },
        Rgba8 {
            r: 12,
            g: 80,
            b: 160,
            a: 33,
        },
        Rgba8 {
            r: 220,
            g: 140,
            b: 30,
            a: 49,
        },
        Rgba8 {
            r: 0,
            g: 255,
            b: 128,
            a: 65,
        },
    ];
    let src = packed_frame(FixtureFormat::Rgba, 4, 1, 0, &pixels);
    let mut roi_ycbcr = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("roi ycbcr");

    RgbToYcbcrFrame::new()
        .apply_roi(ColorConvertRoiArgs {
            src: &src,
            dst: &mut roi_ycbcr,
            roi: eidos_frame::FrameRoi {
                x: 1,
                y: 0,
                width: 2,
                height: 1,
            },
        })
        .expect("roi rgb to ycbcr");

    let roi_ycbcr_plane = roi_ycbcr.planes().pop().expect("roi ycbcr plane");
    let expected_ycbcr_left = rgb_to_ycbcr_oracle(pixels[1], FixtureFormat::Rgba);
    let expected_ycbcr_right = rgb_to_ycbcr_oracle(pixels[2], FixtureFormat::Rgba);
    assert_eq!(&roi_ycbcr_plane.data()[0..4], &[0, 0, 0, 0]);
    assert_eq!(
        &roi_ycbcr_plane.data()[4..12],
        &[
            expected_ycbcr_left.r,
            expected_ycbcr_left.g,
            expected_ycbcr_left.b,
            expected_ycbcr_left.a,
            expected_ycbcr_right.r,
            expected_ycbcr_right.g,
            expected_ycbcr_right.b,
            expected_ycbcr_right.a
        ]
    );
    assert_eq!(&roi_ycbcr_plane.data()[12..16], &[0, 0, 0, 0]);

    let ycbcr_pixels = pixels
        .iter()
        .copied()
        .map(|pixel| rgb_to_ycbcr_oracle(pixel, FixtureFormat::Rgba))
        .collect::<Vec<_>>();
    let ycbcr_src = packed_frame(FixtureFormat::Rgba, 4, 1, 0, &ycbcr_pixels);
    let mut roi_rgb = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("roi rgb");

    YcbcrToRgbFrame::new()
        .apply_roi(ColorConvertRoiArgs {
            src: &ycbcr_src,
            dst: &mut roi_rgb,
            roi: eidos_frame::FrameRoi {
                x: 1,
                y: 0,
                width: 2,
                height: 1,
            },
        })
        .expect("roi ycbcr to rgb");

    let roi_rgb_plane = roi_rgb.planes().pop().expect("roi rgb plane");
    let expected_rgb_left = ycbcr_to_rgb_oracle(expected_ycbcr_left);
    let expected_rgb_right = ycbcr_to_rgb_oracle(expected_ycbcr_right);
    assert_eq!(&roi_rgb_plane.data()[0..4], &[0, 0, 0, 0]);
    assert_eq!(
        &roi_rgb_plane.data()[4..12],
        &[
            expected_rgb_left.r,
            expected_rgb_left.g,
            expected_rgb_left.b,
            expected_rgb_left.a,
            expected_rgb_right.r,
            expected_rgb_right.g,
            expected_rgb_right.b,
            expected_rgb_right.a
        ]
    );
    assert_eq!(&roi_rgb_plane.data()[12..16], &[0, 0, 0, 0]);
}

#[test]
fn lab_to_rgb_roi_matches_encoded_oracle_without_touching_other_pixels() {
    let rgb_pixels = [
        Rgba8 {
            r: 0,
            g: 0,
            b: 0,
            a: 77,
        },
        Rgba8 {
            r: 24,
            g: 180,
            b: 96,
            a: 77,
        },
        Rgba8 {
            r: 120,
            g: 80,
            b: 200,
            a: 77,
        },
        Rgba8 {
            r: 255,
            g: 255,
            b: 255,
            a: 77,
        },
    ];
    let lab_pixels = rgb_pixels
        .iter()
        .copied()
        .map(|pixel| {
            let lab = crate::rows::rgb_to_encoded_lab(Rgb8 {
                r: pixel.r,
                g: pixel.g,
                b: pixel.b,
            });
            Rgba8 {
                r: lab.r,
                g: lab.g,
                b: lab.b,
                a: pixel.a,
            }
        })
        .collect::<Vec<_>>();
    let lab_src = packed_frame(FixtureFormat::Rgba, 4, 1, 0, &lab_pixels);
    let mut roi = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("roi");

    LabToRgbFrame::new()
        .apply_roi(ColorConvertRoiArgs {
            src: &lab_src,
            dst: &mut roi,
            roi: eidos_frame::FrameRoi {
                x: 1,
                y: 0,
                width: 2,
                height: 1,
            },
        })
        .expect("roi lab to rgb");

    let roi_plane = roi.planes().pop().expect("roi plane");
    let expected_left =
        crate::rows::encoded_lab_to_rgb8(lab_pixels[1].r, lab_pixels[1].g, lab_pixels[1].b);
    let expected_right =
        crate::rows::encoded_lab_to_rgb8(lab_pixels[2].r, lab_pixels[2].g, lab_pixels[2].b);
    assert_eq!(&roi_plane.data()[0..4], &[0, 0, 0, 0]);
    assert_eq!(
        &roi_plane.data()[4..12],
        &[
            expected_left.r,
            expected_left.g,
            expected_left.b,
            lab_pixels[1].a,
            expected_right.r,
            expected_right.g,
            expected_right.b,
            lab_pixels[2].a
        ]
    );
    assert_eq!(&roi_plane.data()[12..16], &[0, 0, 0, 0]);
}

#[test]
fn color_histogram_counts_logical_channels() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .build()
    .expect("frame");
    fill_pixels(
        &mut frame,
        &[
            Rgb8 {
                r: 10,
                g: 20,
                b: 30,
            },
            Rgb8 {
                r: 10,
                g: 25,
                b: 30,
            },
            Rgb8 {
                r: 40,
                g: 25,
                b: 30,
            },
        ],
    );

    let histogram = ColorHistogram::new()
        .calculate(ColorHistogramArgs { src: &frame })
        .expect("histogram");

    assert_eq!(histogram.channel_count, 3);
    assert_eq!(histogram.channels[0][10], 2);
    assert_eq!(histogram.channels[0][40], 1);
    assert_eq!(histogram.channels[1][20], 1);
    assert_eq!(histogram.channels[1][25], 2);
    assert_eq!(histogram.channels[2][30], 3);
}

#[test]
fn color_histogram_matches_expected_fixture_shapes() {
    let cases: &[(&str, &[Rgba8])] = &[
        (
            "flat",
            &[Rgba8 {
                r: 42,
                g: 42,
                b: 42,
                a: 255,
            }; 6],
        ),
        (
            "gradient",
            &[
                Rgba8 {
                    r: 0,
                    g: 10,
                    b: 20,
                    a: 30,
                },
                Rgba8 {
                    r: 32,
                    g: 42,
                    b: 52,
                    a: 62,
                },
                Rgba8 {
                    r: 64,
                    g: 74,
                    b: 84,
                    a: 94,
                },
                Rgba8 {
                    r: 96,
                    g: 106,
                    b: 116,
                    a: 126,
                },
                Rgba8 {
                    r: 128,
                    g: 138,
                    b: 148,
                    a: 158,
                },
                Rgba8 {
                    r: 160,
                    g: 170,
                    b: 180,
                    a: 190,
                },
            ],
        ),
        (
            "sparse",
            &[
                Rgba8 {
                    r: 0,
                    g: 0,
                    b: 0,
                    a: 0,
                },
                Rgba8 {
                    r: 0,
                    g: 0,
                    b: 0,
                    a: 0,
                },
                Rgba8 {
                    r: 255,
                    g: 0,
                    b: 0,
                    a: 255,
                },
                Rgba8 {
                    r: 0,
                    g: 255,
                    b: 0,
                    a: 255,
                },
                Rgba8 {
                    r: 0,
                    g: 0,
                    b: 255,
                    a: 255,
                },
                Rgba8 {
                    r: 255,
                    g: 255,
                    b: 255,
                    a: 255,
                },
            ],
        ),
        (
            "random",
            &[
                Rgba8 {
                    r: 13,
                    g: 201,
                    b: 87,
                    a: 4,
                },
                Rgba8 {
                    r: 250,
                    g: 19,
                    b: 33,
                    a: 128,
                },
                Rgba8 {
                    r: 71,
                    g: 92,
                    b: 233,
                    a: 44,
                },
                Rgba8 {
                    r: 8,
                    g: 144,
                    b: 200,
                    a: 255,
                },
                Rgba8 {
                    r: 199,
                    g: 3,
                    b: 111,
                    a: 99,
                },
                Rgba8 {
                    r: 65,
                    g: 65,
                    b: 65,
                    a: 65,
                },
            ],
        ),
    ];

    for (name, pixels) in cases {
        let frame = packed_frame(FixtureFormat::Bgra, 3, 2, 2, pixels);
        let histogram = ColorHistogram::new()
            .calculate(ColorHistogramArgs { src: &frame })
            .expect("histogram");
        assert_eq!(histogram.channel_count, 4, "{name}");
        assert_eq!(
            histogram.channels,
            color_histogram_oracle(pixels, 4),
            "{name}"
        );
    }
}

#[test]
fn color_stats_reports_mean_stddev_min_max() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgba)
    .build()
    .expect("frame");
    fill_pixels(
        &mut frame,
        &[
            Rgb8 {
                r: 10,
                g: 20,
                b: 30,
            },
            Rgb8 {
                r: 30,
                g: 60,
                b: 90,
            },
        ],
    );

    let stats = ColorStats::new()
        .calculate(ColorStatsArgs { src: &frame })
        .expect("stats");

    assert_eq!(stats.channel_count, 4);
    assert_eq!(stats.count, 2);
    assert_eq!(stats.min, [10, 20, 30, 77]);
    assert_eq!(stats.max, [30, 60, 90, 77]);
    assert_eq!(stats.mean[0], 20.0);
    assert_eq!(stats.mean[1], 40.0);
    assert_eq!(stats.mean[2], 60.0);
    assert_eq!(stats.mean[3], 77.0);
    assert_eq!(stats.stddev[0], 10.0);
    assert_eq!(stats.stddev[1], 20.0);
    assert_eq!(stats.stddev[2], 30.0);
    assert_eq!(stats.stddev[3], 0.0);
}

#[test]
fn color_histogram_stats_and_percentiles_match_full_frame_oracles() {
    let pixels = [
        Rgba8 {
            r: 10,
            g: 40,
            b: 90,
            a: 7,
        },
        Rgba8 {
            r: 20,
            g: 40,
            b: 80,
            a: 17,
        },
        Rgba8 {
            r: 30,
            g: 60,
            b: 70,
            a: 27,
        },
        Rgba8 {
            r: 40,
            g: 80,
            b: 60,
            a: 37,
        },
        Rgba8 {
            r: 50,
            g: 100,
            b: 50,
            a: 47,
        },
        Rgba8 {
            r: 60,
            g: 120,
            b: 40,
            a: 57,
        },
    ];
    let mut frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .format(FixtureFormat::Bgra)
    .stride_padding(2)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for x in 0..3 {
                let pixel = pixels[y * 3 + x];
                let offset = x * 4;
                row.data()[offset..offset + 4]
                    .copy_from_slice(&[pixel.b, pixel.g, pixel.r, pixel.a]);
            }
        });

    let mut owned_histogram = ColorHistogram::new();
    let histogram_scratch = std::mem::size_of::<[[u32; 256]; 4]>();
    assert_eq!(owned_histogram.scratch_capacity_bytes(), histogram_scratch);
    let histogram = owned_histogram
        .calculate(ColorHistogramArgs { src: &frame })
        .expect("histogram");
    let expected_histogram = color_histogram_oracle(&pixels, 4);
    assert_eq!(histogram.channel_count, 4);
    assert_eq!(histogram.channels, expected_histogram);
    assert_eq!(owned_histogram.scratch_capacity_bytes(), histogram_scratch);

    let mut reusable_histogram = [[7u32; 256]; 4];
    let mut color_histogram = ColorHistogram::new();
    let histogram_view = color_histogram
        .calculate_into(ColorHistogramArgs { src: &frame }, &mut reusable_histogram)
        .expect("histogram into");
    assert_eq!(histogram_view.channel_count, 4);
    assert_eq!(histogram_view.channels, &expected_histogram);

    let joint = JointHistogram::new()
        .calculate(JointHistogramArgs { src: &frame })
        .expect("joint");
    assert_eq!(joint.first_channel, 0);
    assert_eq!(joint.second_channel, 1);
    assert_eq!(joint.bins, joint_histogram_rg_oracle(&pixels));

    let mut reusable_bins = vec![7u32; JointHistogram::BIN_COUNT];
    let mut joint_histogram = JointHistogram::new();
    let joint_view = joint_histogram
        .calculate_into(JointHistogramArgs { src: &frame }, &mut reusable_bins)
        .expect("joint into");
    assert_eq!(joint_view.first_channel, 0);
    assert_eq!(joint_view.second_channel, 1);
    assert_eq!(joint_view.bins, joint.bins.as_slice());

    let mut quantized_bins = vec![3u32; 4 * 4];
    let quantized = joint_histogram
        .calculate_quantized_into(JointHistogramArgs { src: &frame }, 4, &mut quantized_bins)
        .expect("quantized joint into");
    assert_eq!(quantized.first_channel, 0);
    assert_eq!(quantized.second_channel, 1);
    assert_eq!(quantized.bins.iter().sum::<u32>(), pixels.len() as u32);
    assert_eq!(quantized.bins[0], 3);
    assert_eq!(quantized.bins[1], 3);
    assert!(quantized.bins[2..].iter().all(|count| *count == 0));

    let owned_quantized = joint_histogram
        .calculate_quantized(JointHistogramArgs { src: &frame }, 4)
        .expect("quantized joint owned");
    assert_eq!(owned_quantized.first_channel, 0);
    assert_eq!(owned_quantized.second_channel, 1);
    assert_eq!(owned_quantized.bins, quantized.bins);

    let stats = ColorStats::new()
        .calculate(ColorStatsArgs { src: &frame })
        .expect("stats");
    assert_color_stats_eq(&stats, &color_stats_oracle(&pixels, 4));

    let mut percentile_stats = ColorPercentileStats::new();
    assert_eq!(percentile_stats.scratch_capacity_bytes(), histogram_scratch);
    let percentiles = percentile_stats
        .calculate(ColorStatsArgs { src: &frame })
        .expect("percentiles");
    assert_eq!(percentiles, color_percentiles_oracle(&pixels, 4));
    assert_eq!(percentile_stats.scratch_capacity_bytes(), histogram_scratch);
}

#[test]
fn color_boundary_policies_are_queryable() {
    assert_eq!(
        BayerColorPolicy::current(),
        [
            BayerColorPolicy::DemosaicBelongsInColor,
            BayerColorPolicy::BayerToLumaBelongsInColor
        ]
    );
    assert_eq!(
        HighBitDepthColorPolicy::current(),
        [
            HighBitDepthColorPolicy::PreservePrecisionAtBoundaries,
            HighBitDepthColorPolicy::ExplicitDownconvertRequired
        ]
    );
    assert_eq!(
        LabConversionPolicy::rgb_to_lab(),
        LabConversionPolicy::AcceptedInColor
    );
    assert_eq!(
        LabConversionPolicy::lab_to_rgb(),
        LabConversionPolicy::AcceptedInColor
    );
    assert_eq!(
        LumaCoefficientPolicy::current(),
        LumaCoefficientPolicy::Rec601Integer
    );
    assert!(ColorAdjustmentBoundaries::current().white_balance_in_color);
    assert!(ColorAdjustmentBoundaries::current().gain_offset_in_color);
    assert!(ColorAdjustmentBoundaries::current().gamma_in_color);
}

#[test]
fn joint_histogram_roi_mask_weighted_and_percentile_stats_are_available() {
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
            Rgb8 { r: 10, g: 20, b: 1 },
            Rgb8 { r: 30, g: 40, b: 2 },
            Rgb8 { r: 50, g: 60, b: 3 },
        ],
    );

    let joint = JointHistogram::new()
        .calculate(JointHistogramArgs { src: &frame })
        .expect("joint");
    assert_eq!(joint.bins[10 * 256 + 20], 1);
    assert_eq!(joint.bins[30 * 256 + 40], 1);

    let roi_stats = ColorStats::new()
        .calculate_roi(ColorStatsRoiArgs {
            src: &frame,
            roi: eidos_frame::FrameRoi {
                x: 1,
                y: 0,
                width: 2,
                height: 1,
            },
        })
        .expect("roi stats");
    assert_eq!(roi_stats.count, 2);
    assert_eq!(roi_stats.min[0], 30);
    assert_eq!(roi_stats.max[0], 50);

    let mut gate = crate::tests::helpers::mask(3, 1, 0);
    gate.as_frame_mut()
        .visible_rows_mut(0)
        .expect("gate rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[0, 255, 255]));
    let masked = ColorStats::new()
        .calculate_masked(ColorStatsMaskedArgs {
            src: &frame,
            mask: &gate,
        })
        .expect("masked stats");
    assert_eq!(masked.count, 2);
    assert_eq!(masked.mean[0], 40.0);

    let weighted = ColorStats::new()
        .calculate_weighted(&[
            WeightedColorSample {
                rgb: Rgb8 { r: 0, g: 0, b: 0 },
                weight: 1,
            },
            WeightedColorSample {
                rgb: Rgb8 {
                    r: 100,
                    g: 50,
                    b: 25,
                },
                weight: 3,
            },
        ])
        .expect("weighted");
    assert_eq!(weighted.count, 4);
    assert_eq!(weighted.mean[0], 75.0);

    let percentiles = ColorPercentileStats::new()
        .calculate(ColorStatsArgs { src: &frame })
        .expect("percentiles");
    assert_eq!(percentiles.p50[0], 30);
    assert_eq!(percentiles.p90[0], 50);

    let roi_histogram = ColorHistogram::new()
        .calculate_roi(ColorHistogramRoiArgs {
            src: &frame,
            roi: eidos_frame::FrameRoi {
                x: 1,
                y: 0,
                width: 1,
                height: 1,
            },
        })
        .expect("roi histogram");
    assert_eq!(roi_histogram.channels[0][30], 1);
    assert_eq!(roi_histogram.channels[0][10], 0);
}

fn color_histogram_oracle(pixels: &[Rgba8], channel_count: usize) -> [[u32; 256]; 4] {
    let mut channels = [[0u32; 256]; 4];
    for pixel in pixels {
        for (channel, value) in [pixel.r, pixel.g, pixel.b, pixel.a]
            .into_iter()
            .enumerate()
            .take(channel_count)
        {
            channels[channel][value as usize] += 1;
        }
    }
    channels
}

fn joint_histogram_rg_oracle(pixels: &[Rgba8]) -> Vec<u32> {
    let mut bins = vec![0u32; 256 * 256];
    for pixel in pixels {
        bins[pixel.r as usize * 256 + pixel.g as usize] += 1;
    }
    bins
}

fn color_stats_oracle(pixels: &[Rgba8], channel_count: usize) -> ColorStatsResult {
    let mut sum = [0u64; 4];
    let mut sum_sq = [0u64; 4];
    let mut min = [u8::MAX; 4];
    let mut max = [u8::MIN; 4];
    for pixel in pixels {
        for (channel, value) in [pixel.r, pixel.g, pixel.b, pixel.a]
            .into_iter()
            .enumerate()
            .take(channel_count)
        {
            let value_u64 = u64::from(value);
            sum[channel] += value_u64;
            sum_sq[channel] += value_u64 * value_u64;
            min[channel] = min[channel].min(value);
            max[channel] = max[channel].max(value);
        }
    }
    let count = pixels.len() as u64;
    let mut mean = [0.0; 4];
    let mut stddev = [0.0; 4];
    for channel in 0..channel_count {
        mean[channel] = sum[channel] as f64 / count as f64;
        let mean_sq = sum_sq[channel] as f64 / count as f64;
        stddev[channel] = (mean_sq - mean[channel] * mean[channel]).max(0.0).sqrt();
    }
    ColorStatsResult {
        channel_count,
        count,
        mean,
        stddev,
        min,
        max,
    }
}

fn color_percentiles_oracle(pixels: &[Rgba8], channel_count: usize) -> ColorPercentiles {
    let mut histograms = color_histogram_oracle(pixels, channel_count);
    let mut p50 = [0u8; 4];
    let mut p90 = [0u8; 4];
    for channel in 0..channel_count {
        p50[channel] = percentile_oracle(&mut histograms[channel], pixels.len() as u64, 50);
        p90[channel] = percentile_oracle(&mut histograms[channel], pixels.len() as u64, 90);
    }
    ColorPercentiles {
        channel_count,
        p50,
        p90,
    }
}

fn percentile_oracle(histogram: &mut [u32; 256], count: u64, percentile: u64) -> u8 {
    let target = ((count.saturating_sub(1) * percentile) + 50) / 100;
    let mut seen = 0u64;
    for (value, frequency) in histogram.iter().enumerate() {
        seen += u64::from(*frequency);
        if seen > target {
            return value as u8;
        }
    }
    255
}

fn assert_color_stats_eq(actual: &ColorStatsResult, expected: &ColorStatsResult) {
    assert_eq!(actual.channel_count, expected.channel_count);
    assert_eq!(actual.count, expected.count);
    assert_eq!(actual.min, expected.min);
    assert_eq!(actual.max, expected.max);
    for channel in 0..actual.channel_count {
        assert!(
            (actual.mean[channel] - expected.mean[channel]).abs() < 1e-12,
            "mean channel {channel}"
        );
        assert!(
            (actual.stddev[channel] - expected.stddev[channel]).abs() < 1e-12,
            "stddev channel {channel}"
        );
    }
}

fn packed_frame(
    format: FixtureFormat,
    width: u32,
    height: u32,
    stride_padding: usize,
    pixels: &[Rgba8],
) -> FrameLease {
    let mut frame = FrameFixture::new(FixtureSize { width, height })
        .format(format)
        .stride_padding(stride_padding)
        .build()
        .expect("frame");
    let mut next = pixels.iter().copied();
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            for chunk in row
                .data()
                .chunks_exact_mut(packed_bpp(format))
                .take(width as usize)
            {
                encode_packed_pixel(format, next.next().expect("pixel"), chunk);
            }
        });
    assert!(next.next().is_none(), "too many source pixels");
    frame
}

fn visible_packed_pixels(
    frame: &FrameLease,
    format: FixtureFormat,
    width: usize,
    height: usize,
) -> Vec<Rgba8> {
    let rows = frame.visible_rows(0).expect("rows");
    let bpp = packed_bpp(format);
    let mut out = Vec::with_capacity(width * height);
    for y in 0..height {
        let row = rows.row(y).expect("row");
        for chunk in row.data().chunks_exact(bpp).take(width) {
            out.push(decode_packed_pixel(format, chunk));
        }
    }
    out
}

fn assert_row_padding(
    frame: &FrameLease,
    width: usize,
    height: usize,
    bytes_per_pixel: usize,
    padding: usize,
) {
    let shape = frame.plane_shape(0).expect("shape");
    let plane = frame.planes().pop().expect("plane");
    let visible = width * bytes_per_pixel;
    for y in 0..height {
        let start = y * shape.stride + visible;
        assert_eq!(
            &plane.data()[start..start + padding],
            vec![0xA5; padding].as_slice(),
            "padding row {y}"
        );
    }
}

fn encode_packed_pixel(format: FixtureFormat, pixel: Rgba8, dst: &mut [u8]) {
    match packed_channels(format) {
        PackedChannels::Rgb => dst.copy_from_slice(&[pixel.r, pixel.g, pixel.b]),
        PackedChannels::Bgr => dst.copy_from_slice(&[pixel.b, pixel.g, pixel.r]),
        PackedChannels::Rgba => dst.copy_from_slice(&[pixel.r, pixel.g, pixel.b, pixel.a]),
        PackedChannels::Bgra => dst.copy_from_slice(&[pixel.b, pixel.g, pixel.r, pixel.a]),
    }
}

fn decode_packed_pixel(format: FixtureFormat, src: &[u8]) -> Rgba8 {
    match packed_channels(format) {
        PackedChannels::Rgb => Rgba8 {
            r: src[0],
            g: src[1],
            b: src[2],
            a: 255,
        },
        PackedChannels::Bgr => Rgba8 {
            r: src[2],
            g: src[1],
            b: src[0],
            a: 255,
        },
        PackedChannels::Rgba => Rgba8 {
            r: src[0],
            g: src[1],
            b: src[2],
            a: src[3],
        },
        PackedChannels::Bgra => Rgba8 {
            r: src[2],
            g: src[1],
            b: src[0],
            a: src[3],
        },
    }
}

fn packed_bpp(format: FixtureFormat) -> usize {
    packed_channels(format).bytes_per_pixel()
}

fn packed_channels(format: FixtureFormat) -> PackedChannels {
    let frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .format(format)
    .build()
    .expect("frame");
    match FrameFormatClass::from_fourcc(frame.descriptor().fourcc) {
        FrameFormatClass::PackedColor(channels) => channels,
        other => panic!("expected packed color, got {other:?}"),
    }
}

fn rgb_to_ycbcr_oracle(pixel: Rgba8, format: FixtureFormat) -> Rgba8 {
    Rgba8 {
        r: bt601_fixed_to_u8(
            19_595 * i32::from(pixel.r) + 38_470 * i32::from(pixel.g) + 7_471 * i32::from(pixel.b),
        ),
        g: bt601_fixed_to_u8(
            8_388_608 - 11_059 * i32::from(pixel.r) - 21_709 * i32::from(pixel.g)
                + 32_768 * i32::from(pixel.b),
        ),
        b: bt601_fixed_to_u8(
            8_388_608 + 32_768 * i32::from(pixel.r)
                - 27_439 * i32::from(pixel.g)
                - 5_329 * i32::from(pixel.b),
        ),
        a: if packed_bpp(format) == 4 {
            pixel.a
        } else {
            255
        },
    }
}

fn ycbcr_to_rgb_oracle(pixel: Rgba8) -> Rgba8 {
    let y = i32::from(pixel.r) << 16;
    let cb = i32::from(pixel.g) - 128;
    let cr = i32::from(pixel.b) - 128;
    Rgba8 {
        r: bt601_fixed_to_u8(y + 91_881 * cr),
        g: bt601_fixed_to_u8(y - 22_553 * cb - 46_802 * cr),
        b: bt601_fixed_to_u8(y + 116_130 * cb),
        a: pixel.a,
    }
}

fn bt601_fixed_to_u8(value: i32) -> u8 {
    ((value + 32_768) >> 16).clamp(0, 255) as u8
}

fn alpha_premultiply_oracle(pixel: Rgba8) -> Rgba8 {
    Rgba8 {
        r: alpha_premultiply_channel(pixel.r, pixel.a),
        g: alpha_premultiply_channel(pixel.g, pixel.a),
        b: alpha_premultiply_channel(pixel.b, pixel.a),
        a: pixel.a,
    }
}

fn alpha_unpremultiply_oracle(pixel: Rgba8) -> Rgba8 {
    Rgba8 {
        r: alpha_unpremultiply_channel(pixel.r, pixel.a),
        g: alpha_unpremultiply_channel(pixel.g, pixel.a),
        b: alpha_unpremultiply_channel(pixel.b, pixel.a),
        a: pixel.a,
    }
}

fn alpha_premultiply_channel(value: u8, alpha: u8) -> u8 {
    ((u16::from(value) * u16::from(alpha) + 127) / 255) as u8
}

fn alpha_unpremultiply_channel(value: u8, alpha: u8) -> u8 {
    if alpha == 0 {
        value
    } else {
        ((u16::from(value) * 255 + u16::from(alpha) / 2) / u16::from(alpha)).min(255) as u8
    }
}
