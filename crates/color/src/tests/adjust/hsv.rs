use super::*;
use eidos_frame::{FrameRoi, read_rgba8, write_rgba8};
use eidos_test_fixtures::FixturePattern;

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
            src: (&src).into(),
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
            src: (&src).into(),
            dst: &mut direct,
        })
        .expect("direct");
    RgbToHsvFrame::new()
        .apply_prepared(
            plan,
            ColorConvertArgs {
                src: (&src).into(),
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
            src: (&src_a).into(),
            dst: &mut direct_a,
        })
        .expect("direct a");
    RgbToLabFrame::new()
        .apply(ColorConvertArgs {
            src: (&src_b).into(),
            dst: &mut direct_b,
        })
        .expect("direct b");
    let mut op = RgbToLabFrame::new();
    op.apply_prepared(
        plan,
        ColorConvertArgs {
            src: (&src_a).into(),
            dst: &mut prepared_a,
        },
    )
    .expect("prepared a");
    op.apply_prepared(
        plan,
        ColorConvertArgs {
            src: (&src_b).into(),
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
                src: (&src).into(),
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
            src: (&src).into(),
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
            src: (&src).into(),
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
            src: (&src).into(),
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
            src: (&src).into(),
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
            src: (&rgb_src).into(),
            dst: &mut hsv_src,
        })
        .expect("rgb to hsv");
    HsvToRgbFrame::new()
        .apply_roi(ColorConvertRoiArgs {
            src: (&hsv_src).into(),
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

const PACKED_COLOR_FORMATS: [(FixtureFormat, PackedChannels); 6] = [
    (FixtureFormat::Rgb3, PackedChannels::Rgb),
    (FixtureFormat::Rgb3FourCc, PackedChannels::Rgb),
    (FixtureFormat::Bgr3, PackedChannels::Bgr),
    (FixtureFormat::Bg24, PackedChannels::Bgr),
    (FixtureFormat::Rgba, PackedChannels::Rgba),
    (FixtureFormat::Bgra, PackedChannels::Bgra),
];

#[test]
fn rgb_to_hsv_static_layouts_match_all_aliases_widths_padding_and_entry_points() {
    const HEIGHT: u32 = 3;

    for &(src_format, src_channels) in &PACKED_COLOR_FORMATS {
        for &(dst_format, dst_channels) in &PACKED_COLOR_FORMATS {
            for width in 1..=67 {
                let src_padding = width as usize % 7 + 1;
                let dst_padding = width as usize * 3 % 11 + 1;
                let mut src = FrameFixture::new(FixtureSize {
                    width,
                    height: HEIGHT,
                })
                .format(src_format)
                .stride_padding(src_padding)
                .pattern(FixturePattern::Solid(0x19))
                .build()
                .expect("RGB-to-HSV source");
                fill_static_rgb_to_hsv_source(&mut src, src_channels, width);
                let source_before = first_plane_bytes(&src);

                let mut direct = FrameFixture::new(FixtureSize {
                    width,
                    height: HEIGHT,
                })
                .format(dst_format)
                .stride_padding(dst_padding)
                .pattern(FixturePattern::Solid(0x3c))
                .build()
                .expect("RGB-to-HSV direct destination");
                let mut prepared = FrameFixture::new(FixtureSize {
                    width,
                    height: HEIGHT,
                })
                .format(dst_format)
                .stride_padding(dst_padding)
                .pattern(FixturePattern::Solid(0x3c))
                .build()
                .expect("RGB-to-HSV prepared destination");
                let mut roi_dst = FrameFixture::new(FixtureSize {
                    width,
                    height: HEIGHT,
                })
                .format(dst_format)
                .stride_padding(dst_padding)
                .pattern(FixturePattern::Solid(0x3c))
                .build()
                .expect("RGB-to-HSV ROI destination");
                let roi_before = first_plane_bytes(&roi_dst);

                let plan = RgbToHsvFrame::new()
                    .prepare(&src, &prepared)
                    .expect("RGB-to-HSV prepared plan");
                RgbToHsvFrame::new()
                    .apply(ColorConvertArgs {
                        src: (&src).into(),
                        dst: &mut direct,
                    })
                    .expect("direct RGB-to-HSV");
                RgbToHsvFrame::new()
                    .apply_prepared(
                        plan,
                        ColorConvertArgs {
                            src: (&src).into(),
                            dst: &mut prepared,
                        },
                    )
                    .expect("prepared RGB-to-HSV");

                assert_eq!(
                    first_plane_bytes(&direct),
                    first_plane_bytes(&prepared),
                    "direct/prepared mismatch for {src_format:?}->{dst_format:?} width {width}"
                );
                assert_full_packed_color_oracle(
                    &src,
                    &direct,
                    src_channels,
                    dst_channels,
                    width,
                    crate::rows::rgb_to_encoded_hsv,
                    "HSV",
                );
                assert_padding_unchanged(&direct, dst_channels, width, 0xa5);

                let roi_x = width / 3;
                let roi = FrameRoi {
                    x: roi_x,
                    y: 1,
                    width: width - 2 * roi_x,
                    height: 1,
                };
                RgbToHsvFrame::new()
                    .apply_roi(ColorConvertRoiArgs {
                        src: (&src).into(),
                        dst: &mut roi_dst,
                        roi,
                    })
                    .expect("ROI RGB-to-HSV");
                assert_roi_packed_color_oracle(
                    &src,
                    &roi_dst,
                    &roi_before,
                    src_channels,
                    dst_channels,
                    width,
                    roi,
                    crate::rows::rgb_to_encoded_hsv,
                    "HSV",
                );
                assert_padding_unchanged(&roi_dst, dst_channels, width, 0xa5);
                assert_eq!(
                    source_before,
                    first_plane_bytes(&src),
                    "source changed for {src_format:?}->{dst_format:?} width {width}"
                );
            }
        }
    }
}

#[test]
fn hsv_to_rgb_static_layouts_match_all_aliases_widths_padding_and_entry_points() {
    const HEIGHT: u32 = 3;

    for &(src_format, src_channels) in &PACKED_COLOR_FORMATS {
        for &(dst_format, dst_channels) in &PACKED_COLOR_FORMATS {
            for width in 1..=67 {
                let src_padding = width as usize % 7 + 1;
                let dst_padding = width as usize * 3 % 11 + 1;
                let mut src = FrameFixture::new(FixtureSize {
                    width,
                    height: HEIGHT,
                })
                .format(src_format)
                .stride_padding(src_padding)
                .pattern(FixturePattern::Solid(0x19))
                .build()
                .expect("HSV-to-RGB source");
                fill_static_hsv_to_rgb_source(&mut src, src_channels, width);
                let source_before = first_plane_bytes(&src);

                let mut direct = FrameFixture::new(FixtureSize {
                    width,
                    height: HEIGHT,
                })
                .format(dst_format)
                .stride_padding(dst_padding)
                .pattern(FixturePattern::Solid(0x3c))
                .build()
                .expect("HSV-to-RGB direct destination");
                let mut prepared = FrameFixture::new(FixtureSize {
                    width,
                    height: HEIGHT,
                })
                .format(dst_format)
                .stride_padding(dst_padding)
                .pattern(FixturePattern::Solid(0x3c))
                .build()
                .expect("HSV-to-RGB prepared destination");
                let mut roi_dst = FrameFixture::new(FixtureSize {
                    width,
                    height: HEIGHT,
                })
                .format(dst_format)
                .stride_padding(dst_padding)
                .pattern(FixturePattern::Solid(0x3c))
                .build()
                .expect("HSV-to-RGB ROI destination");
                let roi_before = first_plane_bytes(&roi_dst);

                let plan = HsvToRgbFrame::new()
                    .prepare(&src, &prepared)
                    .expect("HSV-to-RGB prepared plan");
                HsvToRgbFrame::new()
                    .apply(ColorConvertArgs {
                        src: (&src).into(),
                        dst: &mut direct,
                    })
                    .expect("direct HSV-to-RGB");
                HsvToRgbFrame::new()
                    .apply_prepared(
                        plan,
                        ColorConvertArgs {
                            src: (&src).into(),
                            dst: &mut prepared,
                        },
                    )
                    .expect("prepared HSV-to-RGB");

                assert_eq!(
                    first_plane_bytes(&direct),
                    first_plane_bytes(&prepared),
                    "direct/prepared mismatch for {src_format:?}->{dst_format:?} width {width}"
                );
                assert_full_packed_color_oracle(
                    &src,
                    &direct,
                    src_channels,
                    dst_channels,
                    width,
                    encoded_hsv_channels_to_rgb,
                    "RGB",
                );
                assert_padding_unchanged(&direct, dst_channels, width, 0xa5);

                let roi_x = width / 3;
                let roi = FrameRoi {
                    x: roi_x,
                    y: 1,
                    width: width - 2 * roi_x,
                    height: 1,
                };
                HsvToRgbFrame::new()
                    .apply_roi(ColorConvertRoiArgs {
                        src: (&src).into(),
                        dst: &mut roi_dst,
                        roi,
                    })
                    .expect("ROI HSV-to-RGB");
                assert_roi_packed_color_oracle(
                    &src,
                    &roi_dst,
                    &roi_before,
                    src_channels,
                    dst_channels,
                    width,
                    roi,
                    encoded_hsv_channels_to_rgb,
                    "RGB",
                );
                assert_padding_unchanged(&roi_dst, dst_channels, width, 0xa5);
                assert_eq!(
                    source_before,
                    first_plane_bytes(&src),
                    "source changed for {src_format:?}->{dst_format:?} width {width}"
                );
            }
        }
    }
}

fn fill_static_hsv_to_rgb_source(frame: &mut FrameLease, channels: PackedChannels, width: u32) {
    const HSV_CASES: [(u8, u8, u8); 18] = [
        (0, 0, 0),
        (0, 0, 255),
        (0, 255, 255),
        (42, 255, 201),
        (43, 254, 200),
        (84, 173, 239),
        (85, 255, 255),
        (127, 19, 177),
        (128, 255, 241),
        (169, 211, 99),
        (170, 255, 255),
        (212, 83, 157),
        (213, 249, 231),
        (254, 123, 67),
        (255, 255, 255),
        (73, 1, 1),
        (201, 137, 89),
        (128, 254, 1),
    ];

    frame
        .visible_rows_mut(0)
        .expect("source rows")
        .for_each_row_mut(|y, mut row| {
            for x in 0..width as usize {
                let (h, s, v) = HSV_CASES[(x + y * 7) % HSV_CASES.len()];
                let start = x * channels.bytes_per_pixel();
                write_rgba8(
                    &mut row.data()[start..start + channels.bytes_per_pixel()],
                    channels,
                    Rgba8 {
                        r: h,
                        g: s,
                        b: v,
                        a: (x * 41 + y * 67 + 23) as u8,
                    },
                );
            }
        });
}

fn encoded_hsv_channels_to_rgb(hsv: Rgb8) -> Rgb8 {
    crate::rows::encoded_hsv_to_rgb(hsv.r, hsv.g, hsv.b)
}

fn fill_static_rgb_to_hsv_source(frame: &mut FrameLease, channels: PackedChannels, width: u32) {
    frame
        .visible_rows_mut(0)
        .expect("source rows")
        .for_each_row_mut(|y, mut row| {
            for x in 0..width as usize {
                let (r, g, b) = match x % 8 {
                    0 => (0, 0, 0),
                    1 => (255, 255, 255),
                    2 => (255, 0, 0),
                    3 => (0, 255, 0),
                    4 => (0, 0, 255),
                    _ => (
                        (x * 37 + y * 29 + 11) as u8,
                        (x * 13 + y * 71 + 97) as u8,
                        (x * 83 + y * 17 + 43) as u8,
                    ),
                };
                let start = x * channels.bytes_per_pixel();
                write_rgba8(
                    &mut row.data()[start..start + channels.bytes_per_pixel()],
                    channels,
                    Rgba8 {
                        r,
                        g,
                        b,
                        a: (x * 41 + y * 67 + 23) as u8,
                    },
                );
            }
        });
}

fn assert_full_packed_color_oracle(
    src: &FrameLease,
    dst: &FrameLease,
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: u32,
    convert: fn(Rgb8) -> Rgb8,
    output_name: &str,
) {
    let src_rows = src.visible_rows(0).expect("source rows");
    let dst_rows = dst.visible_rows(0).expect("destination rows");
    for y in 0..3 {
        let src_row = src_rows.row(y).expect("source row");
        let dst_row = dst_rows.row(y).expect("destination row");
        for x in 0..width as usize {
            let src_start = x * src_channels.bytes_per_pixel();
            let dst_start = x * dst_channels.bytes_per_pixel();
            let src_pixel = read_rgba8(
                &src_row.data()[src_start..src_start + src_channels.bytes_per_pixel()],
                src_channels,
            );
            let dst_pixel = read_rgba8(
                &dst_row.data()[dst_start..dst_start + dst_channels.bytes_per_pixel()],
                dst_channels,
            );
            let expected = convert(Rgb8 {
                r: src_pixel.r,
                g: src_pixel.g,
                b: src_pixel.b,
            });
            assert_eq!(
                (dst_pixel.r, dst_pixel.g, dst_pixel.b),
                (expected.r, expected.g, expected.b),
                "{output_name} mismatch at ({x},{y})"
            );
            assert_eq!(
                dst_pixel.a,
                if dst_channels.alpha_info().has_alpha {
                    src_pixel.a
                } else {
                    255
                },
                "alpha mismatch at ({x},{y})"
            );
        }
    }
}

fn assert_roi_packed_color_oracle(
    src: &FrameLease,
    dst: &FrameLease,
    before: &[u8],
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: u32,
    roi: FrameRoi,
    convert: fn(Rgb8) -> Rgb8,
    output_name: &str,
) {
    let src_rows = src.visible_rows(0).expect("source rows");
    let dst_rows = dst.visible_rows(0).expect("destination rows");
    let dst_plane = dst.planes().pop().expect("destination plane");
    let stride = dst_plane.stride();
    for y in 0..3 {
        let src_row = src_rows.row(y).expect("source row");
        let dst_row = dst_rows.row(y).expect("destination row");
        for x in 0..width as usize {
            let dst_start = x * dst_channels.bytes_per_pixel();
            let inside = y >= roi.y as usize
                && y < (roi.y + roi.height) as usize
                && x >= roi.x as usize
                && x < (roi.x + roi.width) as usize;
            if !inside {
                let raw_start = y * stride + dst_start;
                assert_eq!(
                    &dst_row.data()[dst_start..dst_start + dst_channels.bytes_per_pixel()],
                    &before[raw_start..raw_start + dst_channels.bytes_per_pixel()],
                    "ROI touched ({x},{y})"
                );
                continue;
            }
            let src_start = x * src_channels.bytes_per_pixel();
            let src_pixel = read_rgba8(
                &src_row.data()[src_start..src_start + src_channels.bytes_per_pixel()],
                src_channels,
            );
            let dst_pixel = read_rgba8(
                &dst_row.data()[dst_start..dst_start + dst_channels.bytes_per_pixel()],
                dst_channels,
            );
            let expected = convert(Rgb8 {
                r: src_pixel.r,
                g: src_pixel.g,
                b: src_pixel.b,
            });
            assert_eq!(
                (dst_pixel.r, dst_pixel.g, dst_pixel.b, dst_pixel.a),
                (
                    expected.r,
                    expected.g,
                    expected.b,
                    if dst_channels.alpha_info().has_alpha {
                        src_pixel.a
                    } else {
                        255
                    },
                ),
                "ROI {output_name} mismatch at ({x},{y})"
            );
        }
    }
}

fn assert_padding_unchanged(
    frame: &FrameLease,
    channels: PackedChannels,
    width: u32,
    expected: u8,
) {
    let plane = frame.planes().pop().expect("plane");
    let visible = width as usize * channels.bytes_per_pixel();
    let stride = plane.stride();
    for y in 0..3 {
        assert!(
            plane.data()[y * stride + visible..(y + 1) * stride]
                .iter()
                .all(|&byte| byte == expected),
            "padding changed on row {y}"
        );
    }
}

fn first_plane_bytes(frame: &FrameLease) -> Vec<u8> {
    frame.planes().pop().expect("plane").data().to_vec()
}
