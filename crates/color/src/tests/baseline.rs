use super::helpers::fill_pixels;
use super::*;
use eidos_core::{
    cv_path_declaration, CvEventKind, CvInstrumentedOp, CvMetricsLevel, CvPathKind, CvPathPolicy,
    EidosError, FourCc, LumaFrame,
};
use eidos_test_fixtures::{FixtureFormat, FixturePattern, FixtureSize, FrameFixture};

#[test]
fn bayer_to_luma_and_demosaic_are_owned_by_color() {
    let mut bayer = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .format(FixtureFormat::BayerRggb)
    .pattern(FixturePattern::Zero)
    .build()
    .expect("bayer");
    bayer
        .planes_mut()
        .pop()
        .expect("plane")
        .data()
        .copy_from_slice(&[200, 80, 90, 30]);
    let mut luma = LumaFrame::try_from_frame(
        FrameFixture::new(FixtureSize {
            width: 2,
            height: 2,
        })
        .build()
        .expect("luma"),
    )
    .expect("luma wrapper");
    let mut rgb = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("rgb");

    BayerToLuma::new()
        .apply(ColorToLumaArgs {
            src: &bayer,
            dst: &mut luma,
        })
        .expect("bayer luma");
    let mut demosaic = BayerDemosaicToRgb::new();
    assert_eq!(
        demosaic.algorithm(),
        BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3
    );
    demosaic
        .apply(ColorConvertArgs {
            src: &bayer,
            dst: &mut rgb,
        })
        .expect("demosaic");

    assert_eq!(BayerColorPolicy::current().len(), 2);
    assert_eq!(
        luma.as_frame().planes().pop().expect("luma").data(),
        &[200, 80, 90, 30]
    );
    assert_eq!(
        &rgb.planes().pop().expect("rgb").data()[0..3],
        &[200, 85, 30]
    );
}

#[test]
fn bayer_demosaic_uses_bilinear_neighbors_for_interior_pixels() {
    let mut bayer = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .format(FixtureFormat::BayerRggb)
    .pattern(FixturePattern::Zero)
    .build()
    .expect("bayer");
    bayer
        .planes_mut()
        .pop()
        .expect("plane")
        .data()
        .copy_from_slice(&[
            3, 11, 29, 47, 53, 71, 89, 107, 131, 149, 167, 191, 199, 211, 223, 239,
        ]);
    let mut rgb = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("rgb");

    BayerDemosaicToRgb::new()
        .apply(ColorConvertArgs {
            src: &bayer,
            dst: &mut rgb,
        })
        .expect("demosaic");

    let data = rgb.planes().pop().expect("rgb").data();
    assert_eq!(&data[(1 * 4 + 1) * 3..(1 * 4 + 2) * 3], &[83, 76, 71]);
    assert_eq!(&data[(1 * 4 + 2) * 3..(1 * 4 + 3) * 3], &[98, 97, 89]);
}

#[test]
fn bayer_demosaic_standard_bilinear_keeps_measured_green_sites() {
    let mut bayer = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .format(FixtureFormat::BayerRggb)
    .pattern(FixturePattern::Zero)
    .build()
    .expect("bayer");
    bayer
        .planes_mut()
        .pop()
        .expect("plane")
        .data()
        .copy_from_slice(&[
            3, 11, 29, 47, 53, 71, 89, 107, 131, 149, 167, 191, 199, 211, 223, 239,
        ]);
    let mut rgb = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("rgb");

    BayerDemosaicToRgb::new_with_algorithm(BayerDemosaicAlgorithm::Bilinear3x3)
        .apply(ColorConvertArgs {
            src: &bayer,
            dst: &mut rgb,
        })
        .expect("demosaic");

    let data = rgb.planes().pop().expect("rgb").data();
    assert_eq!(&data[(1 * 4 + 1) * 3..(1 * 4 + 2) * 3], &[83, 76, 71]);
    assert_eq!(&data[(1 * 4 + 2) * 3..(1 * 4 + 3) * 3], &[98, 89, 89]);
}

#[test]
fn bayer_demosaic_handles_repeated_rows_at_edges() {
    let mut bayer = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .format(FixtureFormat::BayerRggb)
    .pattern(FixturePattern::Zero)
    .build()
    .expect("bayer");
    bayer
        .planes_mut()
        .pop()
        .expect("plane")
        .data()
        .copy_from_slice(&[
            10, 20, 30, 40, 10, 20, 30, 40, 10, 20, 30, 40, 10, 20, 30, 40,
        ]);
    let mut rgb = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("rgb");

    BayerDemosaicToRgb::new_with_algorithm(BayerDemosaicAlgorithm::Bilinear3x3)
        .apply(ColorConvertArgs {
            src: &bayer,
            dst: &mut rgb,
        })
        .expect("demosaic");

    let data = rgb.planes().pop().expect("rgb").data();
    assert_eq!(&data[(1 * 4) * 3..(1 * 4 + 1) * 3], &[15, 10, 10]);
    assert_eq!(&data[(1 * 4 + 3) * 3..(1 * 4 + 4) * 3], &[35, 38, 40]);
}

#[test]
fn color_to_luma_supports_coefficients_and_roi() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("src");
    fill_pixels(
        &mut src,
        &[
            Rgb8 { r: 255, g: 0, b: 0 },
            Rgb8 { r: 0, g: 255, b: 0 },
            Rgb8 { r: 0, g: 0, b: 255 },
        ],
    );
    let mut dst = LumaFrame::try_from_frame(
        FrameFixture::new(FixtureSize {
            width: 3,
            height: 1,
        })
        .build()
        .expect("dst"),
    )
    .expect("luma wrapper");

    ColorToLuma::new()
        .apply_roi_with_coefficients(
            ColorToLumaRoiArgs {
                src: &src,
                dst: &mut dst,
                roi: eidos_frame::FrameRoi {
                    x: 1,
                    y: 0,
                    width: 2,
                    height: 1,
                },
            },
            LumaCoefficients::Rec709,
        )
        .expect("roi luma");

    assert_eq!(LumaCoefficientPolicy::supported().len(), 3);
    let data = dst.as_frame().planes().pop().expect("dst").data().to_vec();
    assert_eq!(data[0], 0);
    assert_eq!(data[1], 182);
    assert_eq!(data[2], 18);
}

#[test]
fn color_to_luma_metrics_report_conversion_roi_and_coefficients() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("src");
    fill_pixels(
        &mut src,
        &[
            Rgb8 { r: 255, g: 0, b: 0 },
            Rgb8 { r: 0, g: 255, b: 0 },
            Rgb8 { r: 0, g: 0, b: 255 },
        ],
    );
    let mut dst = LumaFrame::try_from_frame(
        FrameFixture::new(FixtureSize {
            width: 3,
            height: 1,
        })
        .build()
        .expect("dst"),
    )
    .expect("luma wrapper");
    let mut op = ColorToLuma::new().with_metrics_level(CvMetricsLevel::Summary);

    op.apply_roi_with_coefficients(
        ColorToLumaRoiArgs {
            src: &src,
            dst: &mut dst,
            roi: eidos_frame::FrameRoi {
                x: 1,
                y: 0,
                width: 2,
                height: 1,
            },
        },
        LumaCoefficients::Rec709,
    )
    .expect("roi luma");

    let metrics = op.metrics();
    assert_eq!(metrics.selected_path, CvPathKind::Converted);
    assert_eq!(metrics.input_format, Some(FourCc::RG24));
    assert_eq!(metrics.output_format, Some(FourCc::R8));
    assert_eq!(metrics.roi_dimensions.expect("roi").width, 2);
    assert_eq!(metrics.counters.input_pixels_read, 2);
    assert_eq!(metrics.counters.output_pixels_written, 2);
    assert_eq!(metrics.counters.conversions, 1);
    assert!(metrics
        .events
        .iter()
        .any(|event| event.kind == CvEventKind::ConvertedFormat));
    assert!(metrics
        .events
        .iter()
        .any(|event| event.kind == CvEventKind::CoefficientPolicy && event.a == 2));
}

#[test]
fn color_to_luma_supported_paths_and_native_policy_rejection_are_reported() {
    let path = cv_path_declaration(ColorToLuma::supported_paths(), FourCc::BGR3, FourCc::GREY)
        .expect("BGR3 to GREY");
    assert_eq!(path.path_kind, CvPathKind::Converted);
    assert_eq!(path.io_shape.input_reads_per_pixel, 3);
    assert_eq!(path.io_shape.output_writes_per_pixel, 1);
    assert!(!path.materializes_intermediate);

    let src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("src");
    let mut dst = LumaFrame::try_from_frame(
        FrameFixture::new(FixtureSize {
            width: 2,
            height: 1,
        })
        .build()
        .expect("dst"),
    )
    .expect("luma wrapper");
    let mut op = ColorToLuma::new()
        .with_metrics_level(CvMetricsLevel::Summary)
        .with_path_policy(CvPathPolicy::RequireNative);

    let err = op
        .apply(ColorToLumaArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect_err("converted path should fail when native is required");

    assert!(matches!(err, EidosError::OperationFailed { .. }));
    assert_eq!(op.metrics().counters.fallback_paths, 1);
    assert_eq!(
        op.metrics().events[0].kind,
        CvEventKind::PathRejectedByPolicy
    );
}

#[test]
fn lab_pixel_and_frame_conversions_round_trip() {
    let rgb = Rgb8 {
        r: 120,
        g: 80,
        b: 200,
    };
    let lab = rgb8_to_lab(rgb);
    let round_trip = lab_to_rgb8(lab);

    assert!((round_trip.r as i16 - rgb.r as i16).abs() <= 1);
    assert!((round_trip.g as i16 - rgb.g as i16).abs() <= 1);
    assert!((round_trip.b as i16 - rgb.b as i16).abs() <= 1);

    let mut src = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("src");
    fill_pixels(&mut src, &[rgb]);
    let mut lab_frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("lab");
    let mut dst = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("dst");

    RgbToLabFrame::new()
        .apply(ColorConvertArgs {
            src: &src,
            dst: &mut lab_frame,
        })
        .expect("to lab");
    LabToRgbFrame::new()
        .apply(ColorConvertArgs {
            src: &lab_frame,
            dst: &mut dst,
        })
        .expect("to rgb");

    let out = dst.planes().pop().expect("dst").data().to_vec();
    assert!((out[0] as i16 - rgb.r as i16).abs() <= 3);
    assert!((out[1] as i16 - rgb.g as i16).abs() <= 3);
    assert!((out[2] as i16 - rgb.b as i16).abs() <= 3);
}

#[test]
fn encoded_lab_paths_track_exact_lab_math() {
    for rgb in [
        Rgb8 { r: 0, g: 0, b: 0 },
        Rgb8 {
            r: 24,
            g: 180,
            b: 96,
        },
        Rgb8 {
            r: 120,
            g: 80,
            b: 200,
        },
        Rgb8 {
            r: 255,
            g: 255,
            b: 255,
        },
    ] {
        let exact = rgb8_to_lab(rgb);
        let mut src = FrameFixture::new(FixtureSize {
            width: 1,
            height: 1,
        })
        .format(FixtureFormat::Rgb3)
        .build()
        .expect("src");
        fill_pixels(&mut src, &[rgb]);
        let mut lab_frame = FrameFixture::new(FixtureSize {
            width: 1,
            height: 1,
        })
        .format(FixtureFormat::Rgb3)
        .build()
        .expect("lab");
        RgbToLabFrame::new()
            .apply(ColorConvertArgs {
                src: &src,
                dst: &mut lab_frame,
            })
            .expect("to lab");
        let encoded = lab_frame.planes().pop().expect("lab").data().to_vec();
        let expected = Rgb8 {
            r: ((exact.l / 100.0) * 255.0).round().clamp(0.0, 255.0) as u8,
            g: (exact.a + 128.0).round().clamp(0.0, 255.0) as u8,
            b: (exact.b + 128.0).round().clamp(0.0, 255.0) as u8,
        };
        assert!((encoded[0] as i16 - expected.r as i16).abs() <= 1);
        assert!((encoded[1] as i16 - expected.g as i16).abs() <= 1);
        assert!((encoded[2] as i16 - expected.b as i16).abs() <= 1);
    }

    for lab in [
        Rgb8 {
            r: 0,
            g: 128,
            b: 128,
        },
        Rgb8 {
            r: 104,
            g: 168,
            b: 76,
        },
        Rgb8 {
            r: 255,
            g: 128,
            b: 128,
        },
    ] {
        let exact = lab_to_rgb8(LabF32 {
            l: lab.r as f32 * 100.0 / 255.0,
            a: lab.g as f32 - 128.0,
            b: lab.b as f32 - 128.0,
        });
        let mut lab_frame = FrameFixture::new(FixtureSize {
            width: 1,
            height: 1,
        })
        .format(FixtureFormat::Rgb3)
        .build()
        .expect("lab");
        fill_pixels(&mut lab_frame, &[lab]);
        let mut dst = FrameFixture::new(FixtureSize {
            width: 1,
            height: 1,
        })
        .format(FixtureFormat::Rgb3)
        .build()
        .expect("dst");
        LabToRgbFrame::new()
            .apply(ColorConvertArgs {
                src: &lab_frame,
                dst: &mut dst,
            })
            .expect("to rgb");
        let encoded = dst.planes().pop().expect("dst").data().to_vec();
        assert!((encoded[0] as i16 - exact.r as i16).abs() <= 1);
        assert!((encoded[1] as i16 - exact.g as i16).abs() <= 1);
        assert!((encoded[2] as i16 - exact.b as i16).abs() <= 1);
    }
}

#[test]
fn packed_color_conversion_can_be_roi_limited() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Rgb3)
    .build()
    .expect("src");
    fill_pixels(
        &mut src,
        &[
            Rgb8 {
                r: 10,
                g: 20,
                b: 30,
            },
            Rgb8 {
                r: 200,
                g: 100,
                b: 50,
            },
        ],
    );
    let mut dst = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .build()
    .expect("dst");

    ChannelSwap::new()
        .apply_roi(ColorConvertRoiArgs {
            src: &src,
            dst: &mut dst,
            roi: eidos_frame::FrameRoi {
                x: 1,
                y: 0,
                width: 1,
                height: 1,
            },
        })
        .expect("roi swap");

    assert_eq!(
        dst.planes().pop().expect("dst").data(),
        &[0, 0, 0, 50, 100, 200]
    );
}
