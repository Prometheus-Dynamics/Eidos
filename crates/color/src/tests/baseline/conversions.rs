use super::*;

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
            src: (&src).into(),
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
    assert_eq!(metrics.counters.input_bytes_read, 6);
    assert_eq!(metrics.counters.output_bytes_written, 2);
    assert_eq!(
        metrics.selected_backend,
        eidos_core::CvBackendKind::ScalarSpecialized,
        "sparse ROI writes use the scalar kernel even in SIMD builds"
    );
    assert_eq!(metrics.selected_parallelism, CvParallelismKind::Serial);
    assert_eq!(metrics.worker_threads, 1);
    assert_eq!(metrics.counters.conversions, 1);
    assert!(
        metrics
            .events
            .iter()
            .any(|event| event.kind == CvEventKind::ConvertedFormat)
    );
    assert!(
        metrics
            .events
            .iter()
            .any(|event| event.kind == CvEventKind::CoefficientPolicy && event.a == 2)
    );
}

#[cfg(all(feature = "simd", not(feature = "x86"), not(feature = "neon")))]
#[test]
fn color_to_luma_reports_the_backend_that_really_writes_pixels() {
    let size = FixtureSize {
        width: 32,
        height: 4,
    };
    let src = FrameFixture::new(size)
        .format(FixtureFormat::Rgb3)
        .pattern(FixturePattern::HorizontalGradient)
        .build()
        .expect("src");
    let mut dst = LumaFrame::try_from_frame(FrameFixture::new(size).build().expect("dst"))
        .expect("luma wrapper");
    let mut op = ColorToLuma::new().with_metrics_level(CvMetricsLevel::Summary);

    op.apply(ColorToLumaArgs {
        src: (&src).into(),
        dst: &mut dst,
    })
    .expect("portable luma");

    // The RVV lanes run the lane rows where V is present; else `wide` runs
    // them on x86-64, and elsewhere eidos-frame's preferred row.
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    let rvv = eidos_frame::rvv::available();
    #[cfg(not(all(feature = "rvv", target_arch = "riscv64")))]
    let rvv = false;
    let expected_backend = if rvv {
        eidos_core::CvBackendKind::Rvv
    } else if cfg!(target_arch = "x86_64")
        || eidos_frame::row_kernels::simd::packed_luma_is_preferred()
    {
        eidos_core::CvBackendKind::PortableSimd
    } else {
        eidos_core::CvBackendKind::ScalarSpecialized
    };
    assert_eq!(op.metrics().selected_backend, expected_backend);
    assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Serial);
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
            src: (&src).into(),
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

#[cfg(feature = "rayon")]
#[test]
fn color_to_luma_auto_parallelizes_large_strided_frames_without_touching_padding() {
    let size = FixtureSize {
        width: 512,
        height: 512,
    };
    let src = FrameFixture::new(size)
        .format(FixtureFormat::Bgra)
        .stride_padding(7)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0xc010_2026,
            low: 0,
            high: 255,
        })
        .build()
        .expect("src");
    let src_rows = src.visible_rows(0).expect("source rows");
    let mut expected = Vec::with_capacity(512 * 512);
    for y in 0..512 {
        let row = src_rows.row(y).expect("source row");
        expected.extend(row.data().chunks_exact(4).take(512).map(|pixel| {
            rgb8_to_luma(
                eidos_frame::read_rgb8(pixel, eidos_frame::PackedChannels::Bgra),
                LumaCoefficients::Rec601,
            )
        }));
    }
    let mut dst = LumaFrame::try_from_frame(
        FrameFixture::new(size)
            .stride_padding(5)
            .build()
            .expect("dst"),
    )
    .expect("luma wrapper");
    let mut op = ColorToLuma::new().with_metrics_level(CvMetricsLevel::Summary);
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("pool");

    pool.install(|| {
        op.apply(ColorToLumaArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
    })
    .expect("color to luma");

    let plane = dst.as_frame().planes().pop().expect("luma plane");
    let mut actual = Vec::with_capacity(expected.len());
    for row in plane.data().chunks_exact(517) {
        actual.extend_from_slice(&row[..512]);
        assert_eq!(&row[512..], &[0xa5; 5]);
    }
    let mismatch = actual
        .iter()
        .zip(&expected)
        .enumerate()
        .find(|(_, (actual, expected))| actual != expected);
    assert!(mismatch.is_none(), "first luma mismatch: {mismatch:?}");
    if cfg!(target_arch = "aarch64")
        && op.metrics().selected_backend == eidos_core::CvBackendKind::Neon
    {
        assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Serial);
        assert_eq!(op.metrics().worker_threads, 1);
    } else {
        assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Rayon);
        assert_eq!(op.metrics().worker_threads, 2);
    }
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
            src: (&src).into(),
            dst: &mut lab_frame,
        })
        .expect("to lab");
    LabToRgbFrame::new()
        .apply(ColorConvertArgs {
            src: (&lab_frame).into(),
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
                src: (&src).into(),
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
                src: (&lab_frame).into(),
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
fn rgb_to_lab_roi_matches_encoded_oracle_without_touching_other_pixels() {
    let pixels = [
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

    RgbToLabFrame::new()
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
        .expect("roi lab");

    let roi_plane = roi.planes().pop().expect("roi plane");
    let expected_left = crate::rows::rgb_to_encoded_lab(pixels[1]);
    let expected_right = crate::rows::rgb_to_encoded_lab(pixels[2]);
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

    let mut op = ChannelSwap::new().with_metrics_level(CvMetricsLevel::Summary);
    op.apply_roi(ColorConvertRoiArgs {
        src: (&src).into(),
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
    assert_eq!(op.metrics().selected_path, CvPathKind::Converted);
    assert_eq!(
        op.metrics().selected_backend,
        eidos_core::CvBackendKind::ScalarSpecialized
    );
    assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Serial);
    assert_eq!(op.metrics().worker_threads, 1);
    assert_eq!(op.metrics().counters.input_pixels_read, 1);
    assert_eq!(op.metrics().counters.output_pixels_written, 1);
    assert_eq!(op.metrics().counters.input_bytes_read, 3);
    assert_eq!(op.metrics().counters.output_bytes_written, 3);
}

#[cfg(feature = "rayon")]
#[test]
fn packed_colorspace_rows_run_on_rayon_and_match_single_thread_output() {
    let size = FixtureSize {
        width: 512,
        height: 512,
    };
    let src = FrameFixture::new(size)
        .format(FixtureFormat::Bgra)
        .stride_padding(7)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0xc010_2027,
            low: 0,
            high: 255,
        })
        .build()
        .expect("src");
    let dst_frame = || {
        FrameFixture::new(size)
            .format(FixtureFormat::Rgb3)
            .stride_padding(5)
            .build()
            .expect("dst")
    };
    let pool = |threads| {
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .expect("pool")
    };
    type Convert = fn(&eidos_core::FrameLease, &mut eidos_core::FrameLease) -> CvParallelismKind;
    let converts: [Convert; 4] = [
        |src, dst| {
            let mut op = RgbToHsvFrame::new();
            op.apply(ColorConvertArgs {
                src: src.into(),
                dst,
            })
            .expect("hsv");
            op.metrics().selected_parallelism
        },
        |src, dst| {
            let mut op = HsvToRgbFrame::new();
            op.apply(ColorConvertArgs {
                src: src.into(),
                dst,
            })
            .expect("from hsv");
            op.metrics().selected_parallelism
        },
        |src, dst| {
            let mut op = RgbToLabFrame::new();
            op.apply(ColorConvertArgs {
                src: src.into(),
                dst,
            })
            .expect("lab");
            op.metrics().selected_parallelism
        },
        |src, dst| {
            let mut op = LabToRgbFrame::new();
            op.apply(ColorConvertArgs {
                src: src.into(),
                dst,
            })
            .expect("from lab");
            op.metrics().selected_parallelism
        },
    ];
    for (index, convert) in converts.into_iter().enumerate() {
        let mut single = dst_frame();
        pool(1).install(|| convert(&src, &mut single));
        let mut parallel = dst_frame();
        let parallelism = pool(4).install(|| convert(&src, &mut parallel));
        assert_eq!(parallelism, CvParallelismKind::Rayon, "op {index}");
        assert!(
            single.planes().pop().expect("plane").data()
                == parallel.planes().pop().expect("plane").data(),
            "op {index}"
        );
    }
}
