use super::helpers::fill_pixels;
use super::*;
use eidos_core::{
    CvEventKind, CvInstrumentedOp, CvMetricsLevel, CvPathKind, CvPathPolicy, EidosError, FourCc,
    LumaFrame, cv_path_declaration,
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
    assert_eq!(&data[(1 * 4) * 3..(1 * 4 + 1) * 3], &[10, 10, 20]);
    assert_eq!(&data[(1 * 4 + 3) * 3..(1 * 4 + 4) * 3], &[30, 37, 40]);
}

#[test]
fn bayer_bilinear_matches_full_frame_oracle_for_patterns_and_layouts() {
    let source = [
        3, 11, 29, 47, 59, 67, 83, 97, 109, 127, 131, 149, 163, 181, 191, 199, 211, 223, 229, 239,
        241, 17, 37, 73, 101,
    ];
    let patterns = [
        FixtureFormat::BayerRggb,
        FixtureFormat::BayerBggr,
        FixtureFormat::BayerGbrg,
        FixtureFormat::BayerGrbg,
    ];
    let layouts = [
        FixtureFormat::Rgb3,
        FixtureFormat::Bgr3,
        FixtureFormat::Rgba,
        FixtureFormat::Bgra,
    ];

    for pattern in patterns {
        for layout in layouts {
            let mut bayer = FrameFixture::new(FixtureSize {
                width: 5,
                height: 5,
            })
            .format(pattern)
            .pattern(FixturePattern::Zero)
            .build()
            .expect("bayer");
            bayer
                .planes_mut()
                .pop()
                .expect("plane")
                .data()
                .copy_from_slice(&source);
            let mut rgb = FrameFixture::new(FixtureSize {
                width: 5,
                height: 5,
            })
            .format(layout)
            .build()
            .expect("rgb");

            BayerDemosaicToRgb::new_with_algorithm(BayerDemosaicAlgorithm::Bilinear3x3)
                .apply(ColorConvertArgs {
                    src: &bayer,
                    dst: &mut rgb,
                })
                .expect("demosaic");

            let expected = bayer_bilinear_oracle(&source, 5, 5, pattern, layout);
            assert_eq!(
                rgb.planes().pop().expect("rgb").data(),
                expected.as_slice(),
                "pattern {pattern:?} layout {layout:?}"
            );
        }
    }
}

#[test]
fn bayer_bilinear_equal_rows_match_oracle_for_patterns_and_layouts() {
    let row = [5, 13, 37, 61, 89, 113];
    let mut source = Vec::new();
    for _ in 0..5 {
        source.extend_from_slice(&row);
    }
    let patterns = [
        FixtureFormat::BayerRggb,
        FixtureFormat::BayerBggr,
        FixtureFormat::BayerGbrg,
        FixtureFormat::BayerGrbg,
    ];
    let layouts = [
        FixtureFormat::Rgb3,
        FixtureFormat::Bgr3,
        FixtureFormat::Rgba,
        FixtureFormat::Bgra,
    ];

    for pattern in patterns {
        for layout in layouts {
            let mut bayer = FrameFixture::new(FixtureSize {
                width: 6,
                height: 5,
            })
            .format(pattern)
            .pattern(FixturePattern::Zero)
            .build()
            .expect("bayer");
            bayer
                .planes_mut()
                .pop()
                .expect("plane")
                .data()
                .copy_from_slice(&source);
            let mut rgb = FrameFixture::new(FixtureSize {
                width: 6,
                height: 5,
            })
            .format(layout)
            .build()
            .expect("rgb");

            BayerDemosaicToRgb::new_with_algorithm(BayerDemosaicAlgorithm::Bilinear3x3)
                .apply(ColorConvertArgs {
                    src: &bayer,
                    dst: &mut rgb,
                })
                .expect("demosaic");

            let expected = bayer_bilinear_oracle(&source, 6, 5, pattern, layout);
            assert_eq!(
                rgb.planes().pop().expect("rgb").data(),
                expected.as_slice(),
                "pattern {pattern:?} layout {layout:?}"
            );
        }
    }
}

#[test]
fn bayer_bilinear_wide_rows_match_oracle_for_x86_chunked_paths() {
    let width = 37usize;
    let height = 6usize;
    let source: Vec<u8> = (0..width * height)
        .map(|i| ((i * 37 + i / 3 * 11 + 17) & 0xff) as u8)
        .collect();
    let patterns = [
        FixtureFormat::BayerRggb,
        FixtureFormat::BayerBggr,
        FixtureFormat::BayerGbrg,
        FixtureFormat::BayerGrbg,
    ];
    let layouts = [
        FixtureFormat::Rgb3,
        FixtureFormat::Bgr3,
        FixtureFormat::Rgba,
        FixtureFormat::Bgra,
    ];

    for pattern in patterns {
        for layout in layouts {
            let mut bayer = FrameFixture::new(FixtureSize {
                width: width as u32,
                height: height as u32,
            })
            .format(pattern)
            .pattern(FixturePattern::Zero)
            .build()
            .expect("bayer");
            bayer
                .planes_mut()
                .pop()
                .expect("plane")
                .data()
                .copy_from_slice(&source);
            let mut rgb = FrameFixture::new(FixtureSize {
                width: width as u32,
                height: height as u32,
            })
            .format(layout)
            .build()
            .expect("rgb");

            BayerDemosaicToRgb::new_with_algorithm(BayerDemosaicAlgorithm::Bilinear3x3)
                .apply(ColorConvertArgs {
                    src: &bayer,
                    dst: &mut rgb,
                })
                .expect("demosaic");

            let expected = bayer_bilinear_oracle(&source, width, height, pattern, layout);
            assert_eq!(
                rgb.planes().pop().expect("rgb").data(),
                expected.as_slice(),
                "pattern {pattern:?} layout {layout:?}"
            );
        }
    }
}

#[test]
fn bayer_bilinear_matches_oracle_across_bench_fixture_patterns() {
    let width = 19usize;
    let height = 11usize;
    let size = FixtureSize {
        width: width as u32,
        height: height as u32,
    };
    let patterns = [
        (
            "gradient",
            FixturePattern::SubpixelGradient {
                origin: 17,
                x_step: 3,
                y_step: 5,
            },
        ),
        (
            "random",
            FixturePattern::DeterministicNoise {
                seed: 0xE1D0_2026,
                low: 0,
                high: 255,
            },
        ),
        (
            "sparse",
            FixturePattern::CalibrationGrid {
                rows: 1,
                cols: 2,
                spacing: 5,
                dot_radius: 1,
                foreground: 255,
                background: 0,
            },
        ),
        (
            "dense",
            FixturePattern::Checkerboard {
                tile: 3,
                low: 16,
                high: 240,
            },
        ),
        (
            "equal_rows",
            FixturePattern::SubpixelGradient {
                origin: 31,
                x_step: 0,
                y_step: 7,
            },
        ),
        ("flat", FixturePattern::Solid(127)),
        (
            "camera_frame",
            FixturePattern::HoughLines {
                value: 220,
                background: 24,
            },
        ),
    ];
    let bayer_formats = [
        FixtureFormat::BayerRggb,
        FixtureFormat::BayerBggr,
        FixtureFormat::BayerGbrg,
        FixtureFormat::BayerGrbg,
    ];
    let layouts = [FixtureFormat::Rgb3, FixtureFormat::Bgra];

    for (name, pattern) in patterns {
        for bayer_format in bayer_formats {
            for layout in layouts {
                let bayer = FrameFixture::new(size)
                    .format(bayer_format)
                    .stride_padding(3)
                    .pattern(pattern)
                    .build()
                    .expect("bayer");
                let source = visible_plane_bytes(&bayer, width, height);
                let expected = bayer_bilinear_oracle(&source, width, height, bayer_format, layout);
                let mut rgb = FrameFixture::new(size).format(layout).build().expect("rgb");

                BayerDemosaicToRgb::new_with_algorithm(BayerDemosaicAlgorithm::Bilinear3x3)
                    .apply(ColorConvertArgs {
                        src: &bayer,
                        dst: &mut rgb,
                    })
                    .expect("demosaic");

                assert_eq!(
                    rgb.planes().pop().expect("rgb").data(),
                    expected.as_slice(),
                    "{name} {bayer_format:?} {layout:?}"
                );
            }
        }
    }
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum BayerOracleColor {
    Red,
    Green,
    Blue,
}

fn bayer_bilinear_oracle(
    src: &[u8],
    width: usize,
    height: usize,
    pattern: FixtureFormat,
    layout: FixtureFormat,
) -> Vec<u8> {
    let bpp = match layout {
        FixtureFormat::Rgb3 | FixtureFormat::Bgr3 => 3,
        FixtureFormat::Rgba | FixtureFormat::Bgra => 4,
        _ => panic!("unsupported oracle layout"),
    };
    let mut out = vec![0u8; width * height * bpp];
    for y in 0..height {
        for x in 0..width {
            let rgb = bayer_bilinear_pixel(src, width, height, pattern, x, y);
            let offset = (y * width + x) * bpp;
            match layout {
                FixtureFormat::Rgb3 => {
                    out[offset..offset + 3].copy_from_slice(&[rgb.r, rgb.g, rgb.b])
                }
                FixtureFormat::Bgr3 => {
                    out[offset..offset + 3].copy_from_slice(&[rgb.b, rgb.g, rgb.r])
                }
                FixtureFormat::Rgba => {
                    out[offset..offset + 4].copy_from_slice(&[rgb.r, rgb.g, rgb.b, 255])
                }
                FixtureFormat::Bgra => {
                    out[offset..offset + 4].copy_from_slice(&[rgb.b, rgb.g, rgb.r, 255])
                }
                _ => unreachable!(),
            }
        }
    }
    out
}

fn bayer_bilinear_pixel(
    src: &[u8],
    width: usize,
    height: usize,
    pattern: FixtureFormat,
    x: usize,
    y: usize,
) -> Rgb8 {
    let mut sums = [0u16; 3];
    let mut counts = [0u16; 3];
    let x0 = x.saturating_sub(1);
    let y0 = y.saturating_sub(1);
    let x1 = x.saturating_add(1).min(width - 1);
    let y1 = y.saturating_add(1).min(height - 1);
    for yy in y0..=y1 {
        for xx in x0..=x1 {
            let color_index = match bayer_oracle_color(pattern, xx, yy) {
                BayerOracleColor::Red => 0,
                BayerOracleColor::Green => 1,
                BayerOracleColor::Blue => 2,
            };
            sums[color_index] += u16::from(src[yy * width + xx]);
            counts[color_index] += 1;
        }
    }
    let measured = src[y * width + x];
    Rgb8 {
        r: channel_or_measured(
            BayerOracleColor::Red,
            pattern,
            x,
            y,
            sums[0],
            counts[0],
            measured,
        ),
        g: channel_or_measured(
            BayerOracleColor::Green,
            pattern,
            x,
            y,
            sums[1],
            counts[1],
            measured,
        ),
        b: channel_or_measured(
            BayerOracleColor::Blue,
            pattern,
            x,
            y,
            sums[2],
            counts[2],
            measured,
        ),
    }
}

fn bayer_oracle_color(pattern: FixtureFormat, x: usize, y: usize) -> BayerOracleColor {
    match (pattern, y & 1, x & 1) {
        (FixtureFormat::BayerRggb, 0, 0) | (FixtureFormat::BayerGrbg, 0, 1) => {
            BayerOracleColor::Red
        }
        (FixtureFormat::BayerRggb, 1, 1) | (FixtureFormat::BayerGrbg, 1, 0) => {
            BayerOracleColor::Blue
        }
        (FixtureFormat::BayerBggr, 1, 1) | (FixtureFormat::BayerGbrg, 1, 0) => {
            BayerOracleColor::Red
        }
        (FixtureFormat::BayerBggr, 0, 0) | (FixtureFormat::BayerGbrg, 0, 1) => {
            BayerOracleColor::Blue
        }
        _ => BayerOracleColor::Green,
    }
}

fn rounded_average(sum: u16, count: u16) -> u8 {
    ((sum + count / 2) / count) as u8
}

fn channel_or_measured(
    channel: BayerOracleColor,
    pattern: FixtureFormat,
    x: usize,
    y: usize,
    sum: u16,
    count: u16,
    measured: u8,
) -> u8 {
    if bayer_oracle_color(pattern, x, y) == channel {
        measured
    } else {
        rounded_average(sum, count)
    }
}

fn visible_plane_bytes(frame: &eidos_core::FrameLease, width: usize, height: usize) -> Vec<u8> {
    let plane = frame.planes().pop().expect("plane");
    let mut out = Vec::with_capacity(width.saturating_mul(height));
    for y in 0..height {
        let start = y * plane.stride();
        out.extend_from_slice(&plane.data()[start..start + width]);
    }
    out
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
    assert_eq!(metrics.counters.input_bytes_read, 6);
    assert_eq!(metrics.counters.output_bytes_written, 2);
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
            src: &src,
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
