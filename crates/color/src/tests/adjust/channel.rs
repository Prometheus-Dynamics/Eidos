use super::*;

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
