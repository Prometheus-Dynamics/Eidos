use super::*;
#[cfg(not(any(feature = "x86", feature = "neon")))]
use eidos_core::{BufferSize, FrameEntry, FramePool, Layouts, PlaneLayout};
#[cfg(not(any(feature = "x86", feature = "neon")))]
use eidos_frame::FrameRoi;
#[cfg(not(any(feature = "x86", feature = "neon")))]
use eidos_test_fixtures::FixturePattern;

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
            src: (&src).into(),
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
            src: (&src).into(),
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
                src: (&src).into(),
                dst: &mut ycbcr,
            })
            .expect("rgb to ycbcr");
        YcbcrToRgbFrame::new()
            .apply(ColorConvertArgs {
                src: (&ycbcr).into(),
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
            src: (&src).into(),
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
            src: (&ycbcr_src).into(),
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

#[cfg(not(any(feature = "x86", feature = "neon")))]
#[test]
fn feature_off_rgb_to_ycbcr_matches_all_layouts_alpha_padding_and_entry_points() {
    const HEIGHT: u32 = 3;
    const FORMATS: [FixtureFormat; 4] = [
        FixtureFormat::Rgb3,
        FixtureFormat::Bgr3,
        FixtureFormat::Rgba,
        FixtureFormat::Bgra,
    ];

    for src_format in FORMATS {
        for dst_format in FORMATS {
            for width in [1_u32, 2, 3, 7, 15, 16, 17, 31, 32, 33, 67] {
                let src_padding = width as usize % 7 + 1;
                let dst_padding = width as usize * 3 % 11 + 1;
                let pixel_count = width as usize * HEIGHT as usize;
                let pixels = (0..pixel_count)
                    .map(|index| Rgba8 {
                        r: (index * 37 + 11) as u8,
                        g: (index * 71 + 97) as u8,
                        b: (index * 83 + 43) as u8,
                        a: (index * 41 + 23) as u8,
                    })
                    .collect::<Vec<_>>();
                let src = packed_frame(src_format, width, HEIGHT, src_padding, &pixels);
                let src_before = ycbcr_plane_bytes(&src);
                let expected = pixels
                    .iter()
                    .copied()
                    .map(|mut pixel| {
                        if packed_bpp(src_format) == 3 {
                            pixel.a = 255;
                        }
                        rgb_to_ycbcr_oracle(pixel, dst_format)
                    })
                    .collect::<Vec<_>>();
                let mut direct =
                    feature_off_ycbcr_destination(dst_format, width, HEIGHT, dst_padding);
                let mut prepared =
                    feature_off_ycbcr_destination(dst_format, width, HEIGHT, dst_padding);
                let plan = RgbToYcbcrFrame::new()
                    .prepare(&src, &prepared)
                    .expect("all-layout RGB-to-YCbCr plan");

                RgbToYcbcrFrame::new()
                    .apply(ColorConvertArgs {
                        src: (&src).into(),
                        dst: &mut direct,
                    })
                    .expect("all-layout direct RGB-to-YCbCr");
                RgbToYcbcrFrame::new()
                    .apply_prepared(
                        plan,
                        ColorConvertArgs {
                            src: (&src).into(),
                            dst: &mut prepared,
                        },
                    )
                    .expect("all-layout prepared RGB-to-YCbCr");

                assert_eq!(
                    ycbcr_plane_bytes(&direct),
                    ycbcr_plane_bytes(&prepared),
                    "RGB-to-YCbCr direct/prepared {src_format:?}->{dst_format:?} width {width}",
                );
                assert_eq!(
                    visible_packed_pixels(&direct, dst_format, width as usize, HEIGHT as usize,),
                    expected,
                    "RGB-to-YCbCr oracle {src_format:?}->{dst_format:?} width {width}",
                );
                assert_row_padding(
                    &direct,
                    width as usize,
                    HEIGHT as usize,
                    packed_bpp(dst_format),
                    dst_padding,
                );

                let roi = FrameRoi {
                    x: width / 3,
                    y: 1,
                    width: width - 2 * (width / 3),
                    height: 1,
                };
                let mut roi_dst =
                    feature_off_ycbcr_destination(dst_format, width, HEIGHT, dst_padding);
                let roi_before = ycbcr_plane_bytes(&roi_dst);
                RgbToYcbcrFrame::new()
                    .apply_roi(ColorConvertRoiArgs {
                        src: (&src).into(),
                        dst: &mut roi_dst,
                        roi,
                    })
                    .expect("all-layout ROI RGB-to-YCbCr");
                assert_feature_off_ycbcr_roi(
                    &roi_dst,
                    &roi_before,
                    dst_format,
                    width,
                    HEIGHT,
                    roi,
                    &expected,
                    "RGB-to-YCbCr all-layout",
                );
                assert_eq!(src_before, ycbcr_plane_bytes(&src));
            }
        }
    }
}

#[cfg(not(any(feature = "x86", feature = "neon")))]
#[test]
fn feature_off_ycbcr_bpp4_routes_match_all_layouts_padding_and_entry_points() {
    const HEIGHT: u32 = 3;
    const FORMATS: [FixtureFormat; 2] = [FixtureFormat::Rgba, FixtureFormat::Bgra];

    for src_format in FORMATS {
        for dst_format in FORMATS {
            for width in [1_u32, 2, 3, 7, 15, 16, 17, 31, 32, 33, 67] {
                let src_padding = width as usize % 7 + 1;
                let dst_padding = width as usize * 3 % 11 + 1;
                let pixel_count = width as usize * HEIGHT as usize;
                let rgb_pixels = (0..pixel_count)
                    .map(|index| Rgba8 {
                        r: (index * 37 + 11) as u8,
                        g: (index * 71 + 97) as u8,
                        b: (index * 83 + 43) as u8,
                        a: (index * 41 + 23) as u8,
                    })
                    .collect::<Vec<_>>();
                let ycbcr_pixels = (0..pixel_count)
                    .map(|index| Rgba8 {
                        r: (index * 29 + 17) as u8,
                        g: (index * 53 + 131) as u8,
                        b: (index * 89 + 67) as u8,
                        a: (index * 47 + 31) as u8,
                    })
                    .collect::<Vec<_>>();

                let rgb_src = packed_frame(src_format, width, HEIGHT, src_padding, &rgb_pixels);
                let rgb_source_before = ycbcr_plane_bytes(&rgb_src);
                let expected_ycbcr = rgb_pixels
                    .iter()
                    .copied()
                    .map(|pixel| rgb_to_ycbcr_oracle(pixel, dst_format))
                    .collect::<Vec<_>>();
                let mut direct_ycbcr =
                    feature_off_ycbcr_destination(dst_format, width, HEIGHT, dst_padding);
                let mut prepared_ycbcr =
                    feature_off_ycbcr_destination(dst_format, width, HEIGHT, dst_padding);
                let plan = RgbToYcbcrFrame::new()
                    .prepare(&rgb_src, &prepared_ycbcr)
                    .expect("RGB-to-YCbCr plan");
                RgbToYcbcrFrame::new()
                    .apply(ColorConvertArgs {
                        src: (&rgb_src).into(),
                        dst: &mut direct_ycbcr,
                    })
                    .expect("direct RGB-to-YCbCr");
                RgbToYcbcrFrame::new()
                    .apply_prepared(
                        plan,
                        ColorConvertArgs {
                            src: (&rgb_src).into(),
                            dst: &mut prepared_ycbcr,
                        },
                    )
                    .expect("prepared RGB-to-YCbCr");
                assert_eq!(
                    ycbcr_plane_bytes(&direct_ycbcr),
                    ycbcr_plane_bytes(&prepared_ycbcr),
                    "RGB-to-YCbCr direct/prepared {src_format:?}->{dst_format:?} width {width}",
                );
                assert_eq!(
                    visible_packed_pixels(
                        &direct_ycbcr,
                        dst_format,
                        width as usize,
                        HEIGHT as usize,
                    ),
                    expected_ycbcr,
                    "RGB-to-YCbCr oracle {src_format:?}->{dst_format:?} width {width}",
                );
                assert_row_padding(
                    &direct_ycbcr,
                    width as usize,
                    HEIGHT as usize,
                    4,
                    dst_padding,
                );

                let roi = FrameRoi {
                    x: width / 3,
                    y: 1,
                    width: width - 2 * (width / 3),
                    height: 1,
                };
                let mut roi_ycbcr =
                    feature_off_ycbcr_destination(dst_format, width, HEIGHT, dst_padding);
                let roi_ycbcr_before = ycbcr_plane_bytes(&roi_ycbcr);
                RgbToYcbcrFrame::new()
                    .apply_roi(ColorConvertRoiArgs {
                        src: (&rgb_src).into(),
                        dst: &mut roi_ycbcr,
                        roi,
                    })
                    .expect("ROI RGB-to-YCbCr");
                assert_feature_off_ycbcr_roi(
                    &roi_ycbcr,
                    &roi_ycbcr_before,
                    dst_format,
                    width,
                    HEIGHT,
                    roi,
                    &expected_ycbcr,
                    "RGB-to-YCbCr",
                );
                assert_eq!(rgb_source_before, ycbcr_plane_bytes(&rgb_src));

                let ycbcr_src = packed_frame(src_format, width, HEIGHT, src_padding, &ycbcr_pixels);
                let ycbcr_source_before = ycbcr_plane_bytes(&ycbcr_src);
                let expected_rgb = ycbcr_pixels
                    .iter()
                    .copied()
                    .map(ycbcr_to_rgb_oracle)
                    .collect::<Vec<_>>();
                let mut direct_rgb =
                    feature_off_ycbcr_destination(dst_format, width, HEIGHT, dst_padding);
                let mut prepared_rgb =
                    feature_off_ycbcr_destination(dst_format, width, HEIGHT, dst_padding);
                let plan = YcbcrToRgbFrame::new()
                    .prepare(&ycbcr_src, &prepared_rgb)
                    .expect("YCbCr-to-RGB plan");
                YcbcrToRgbFrame::new()
                    .apply(ColorConvertArgs {
                        src: (&ycbcr_src).into(),
                        dst: &mut direct_rgb,
                    })
                    .expect("direct YCbCr-to-RGB");
                YcbcrToRgbFrame::new()
                    .apply_prepared(
                        plan,
                        ColorConvertArgs {
                            src: (&ycbcr_src).into(),
                            dst: &mut prepared_rgb,
                        },
                    )
                    .expect("prepared YCbCr-to-RGB");
                assert_eq!(
                    ycbcr_plane_bytes(&direct_rgb),
                    ycbcr_plane_bytes(&prepared_rgb),
                    "YCbCr-to-RGB direct/prepared {src_format:?}->{dst_format:?} width {width}",
                );
                assert_eq!(
                    visible_packed_pixels(&direct_rgb, dst_format, width as usize, HEIGHT as usize,),
                    expected_rgb,
                    "YCbCr-to-RGB oracle {src_format:?}->{dst_format:?} width {width}",
                );
                assert_row_padding(&direct_rgb, width as usize, HEIGHT as usize, 4, dst_padding);

                let mut roi_rgb =
                    feature_off_ycbcr_destination(dst_format, width, HEIGHT, dst_padding);
                let roi_rgb_before = ycbcr_plane_bytes(&roi_rgb);
                YcbcrToRgbFrame::new()
                    .apply_roi(ColorConvertRoiArgs {
                        src: (&ycbcr_src).into(),
                        dst: &mut roi_rgb,
                        roi,
                    })
                    .expect("ROI YCbCr-to-RGB");
                assert_feature_off_ycbcr_roi(
                    &roi_rgb,
                    &roi_rgb_before,
                    dst_format,
                    width,
                    HEIGHT,
                    roi,
                    &expected_rgb,
                    "YCbCr-to-RGB",
                );
                assert_eq!(ycbcr_source_before, ycbcr_plane_bytes(&ycbcr_src));
            }
        }
    }
}

#[cfg(not(any(feature = "x86", feature = "neon")))]
#[test]
fn feature_off_ycbcr_reverse_cross_layouts_handle_unaligned_tail_rows() {
    const HEIGHT: u32 = 2;
    const CROSS_LAYOUTS: [(FixtureFormat, FixtureFormat); 2] = [
        (FixtureFormat::Rgba, FixtureFormat::Bgra),
        (FixtureFormat::Bgra, FixtureFormat::Rgba),
    ];

    for (src_format, dst_format) in CROSS_LAYOUTS {
        for width in [1_u32, 2, 3, 7, 15, 16, 17, 31, 32, 33, 67] {
            let src_padding = width as usize % 5 + 1;
            let dst_padding = width as usize * 3 % 7 + 1;
            let pixels = (0..width as usize * HEIGHT as usize)
                .map(|index| Rgba8 {
                    r: (index * 29 + 17) as u8,
                    g: (index * 53 + 131) as u8,
                    b: (index * 89 + 67) as u8,
                    a: (index * 47 + 31) as u8,
                })
                .collect::<Vec<_>>();
            let mut src = feature_off_unaligned_ycbcr_frame(src_format, width, HEIGHT, src_padding);
            fill_feature_off_unaligned_pixels(&mut src, src_format, width, &pixels);
            let src_before = ycbcr_plane_bytes(&src);
            let mut dst = feature_off_unaligned_ycbcr_frame(dst_format, width, HEIGHT, dst_padding);

            assert_ne!(
                src.visible_rows(0)
                    .expect("unaligned source rows")
                    .row(0)
                    .expect("unaligned source row")
                    .data()
                    .as_ptr() as usize
                    % 4,
                0,
            );
            assert_ne!(
                dst.visible_rows(0)
                    .expect("unaligned destination rows")
                    .row(0)
                    .expect("unaligned destination row")
                    .data()
                    .as_ptr() as usize
                    % 4,
                0,
            );

            YcbcrToRgbFrame::new()
                .apply(ColorConvertArgs {
                    src: (&src).into(),
                    dst: &mut dst,
                })
                .expect("unaligned YCbCr-to-RGB");

            assert_eq!(
                visible_packed_pixels(&dst, dst_format, width as usize, HEIGHT as usize),
                pixels
                    .iter()
                    .copied()
                    .map(ycbcr_to_rgb_oracle)
                    .collect::<Vec<_>>(),
                "unaligned YCbCr-to-RGB {src_format:?}->{dst_format:?} width {width}",
            );
            assert_row_padding(&dst, width as usize, HEIGHT as usize, 4, dst_padding);
            assert_eq!(src_before, ycbcr_plane_bytes(&src));
        }
    }
}

#[cfg(not(any(feature = "x86", feature = "neon")))]
fn feature_off_ycbcr_destination(
    format: FixtureFormat,
    width: u32,
    height: u32,
    padding: usize,
) -> FrameLease {
    FrameFixture::new(FixtureSize { width, height })
        .format(format)
        .stride_padding(padding)
        .pattern(FixturePattern::Solid(0x3c))
        .build()
        .expect("YCbCr route destination")
}

#[cfg(not(any(feature = "x86", feature = "neon")))]
fn feature_off_unaligned_ycbcr_frame(
    format: FixtureFormat,
    width: u32,
    height: u32,
    padding: usize,
) -> FrameLease {
    let template = FrameFixture::new(FixtureSize { width, height })
        .format(format)
        .build()
        .expect("unaligned frame template");
    let stride = width as usize * 4 + padding;
    let len = stride * height as usize;
    let layouts = Layouts::new(&[PlaneLayout::new(1, stride, len)]).expect("layouts");
    let pool: FramePool<()> = FramePool::host(1, BufferSize::new(len + 1, 0)).expect("pool");
    let mut lease = pool
        .acquire(FrameEntry::new(
            0,
            template.timestamp_ns(),
            *template.format(),
            layouts,
        ))
        .expect("acquire");
    lease.write().expect("write").bytes().fill(0xa5);
    lease
}

#[cfg(not(any(feature = "x86", feature = "neon")))]
fn fill_feature_off_unaligned_pixels(
    frame: &mut FrameLease,
    format: FixtureFormat,
    width: u32,
    pixels: &[Rgba8],
) {
    let mut next = pixels.iter().copied();
    frame
        .visible_rows_mut(0)
        .expect("unaligned mutable rows")
        .for_each_row_mut(|_, mut row| {
            for pixel in row.data().chunks_exact_mut(4).take(width as usize) {
                encode_packed_pixel(format, next.next().expect("unaligned pixel"), pixel);
            }
        });
    assert!(next.next().is_none());
}

#[cfg(not(any(feature = "x86", feature = "neon")))]
fn assert_feature_off_ycbcr_roi(
    dst: &FrameLease,
    before: &[u8],
    format: FixtureFormat,
    width: u32,
    height: u32,
    roi: FrameRoi,
    expected: &[Rgba8],
    operation: &str,
) {
    let plane = dst.planes().pop().expect("destination plane");
    let stride = plane.stride();
    let bpp = packed_bpp(format);
    for y in 0..height as usize {
        for x in 0..width as usize {
            let start = y * stride + x * bpp;
            let inside = y >= roi.y as usize
                && y < (roi.y + roi.height) as usize
                && x >= roi.x as usize
                && x < (roi.x + roi.width) as usize;
            if inside {
                assert_eq!(
                    decode_packed_pixel(format, &plane.data()[start..start + bpp]),
                    expected[y * width as usize + x],
                    "ROI {operation} mismatch at ({x},{y})",
                );
            } else {
                assert_eq!(
                    &plane.data()[start..start + bpp],
                    &before[start..start + bpp],
                    "ROI {operation} touched ({x},{y})",
                );
            }
        }
        let visible = width as usize * bpp;
        assert_eq!(
            &plane.data()[y * stride + visible..(y + 1) * stride],
            &before[y * stride + visible..(y + 1) * stride],
            "ROI {operation} touched padding row {y}",
        );
    }
}

#[cfg(not(any(feature = "x86", feature = "neon")))]
fn ycbcr_plane_bytes(frame: &FrameLease) -> Vec<u8> {
    frame.planes().pop().expect("plane").data().to_vec()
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
            src: (&lab_src).into(),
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
