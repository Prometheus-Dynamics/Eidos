use super::*;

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
