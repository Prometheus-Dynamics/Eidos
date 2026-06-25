use super::*;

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
