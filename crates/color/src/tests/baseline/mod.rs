use super::helpers::fill_pixels;
use super::*;
use eidos_core::{
    CvEventKind, CvInstrumentedOp, CvMetricsLevel, CvParallelismKind, CvPathKind, CvPathPolicy,
    EidosError, FourCc, FrameLeaseCompat as _, LumaFrame, cv_path_declaration,
};
use eidos_test_fixtures::{FixtureFormat, FixturePattern, FixtureSize, FrameFixture};
mod conversions;

#[test]
fn bayer_to_luma_and_demosaic_are_owned_by_color() {
    crate::accel::conform_scalar(&["eidos.color.bayer_to_luma"], || {
        let mut bayer = FrameFixture::new(FixtureSize {
            width: 2,
            height: 2,
        })
        .format(FixtureFormat::BayerRggb)
        .pattern(FixturePattern::Zero)
        .build()
        .expect("bayer");
        bayer
            .write()
            .expect("write")
            .plane(0)
            .expect("plane")
            .data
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
                src: (&bayer).into(),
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
                src: (&bayer).into(),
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
    });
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
        .write()
        .expect("write")
        .plane(0)
        .expect("plane")
        .data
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
            src: (&bayer).into(),
            dst: &mut rgb,
        })
        .expect("demosaic");

    let rgb_plane = rgb.planes().pop().expect("rgb");
    let data = rgb_plane.data();
    assert_eq!(&data[(4 + 1) * 3..(4 + 2) * 3], &[83, 76, 71]);
    assert_eq!(&data[(4 + 2) * 3..(4 + 3) * 3], &[98, 97, 89]);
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
        .write()
        .expect("write")
        .plane(0)
        .expect("plane")
        .data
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
            src: (&bayer).into(),
            dst: &mut rgb,
        })
        .expect("demosaic");

    let rgb_plane = rgb.planes().pop().expect("rgb");
    let data = rgb_plane.data();
    assert_eq!(&data[(4 + 1) * 3..(4 + 2) * 3], &[83, 76, 71]);
    assert_eq!(&data[(4 + 2) * 3..(4 + 3) * 3], &[98, 89, 89]);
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
        .write()
        .expect("write")
        .plane(0)
        .expect("plane")
        .data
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
            src: (&bayer).into(),
            dst: &mut rgb,
        })
        .expect("demosaic");

    let rgb_plane = rgb.planes().pop().expect("rgb");
    let data = rgb_plane.data();
    assert_eq!(&data[4 * 3..(4 + 1) * 3], &[10, 10, 20]);
    assert_eq!(&data[(4 + 3) * 3..(4 + 4) * 3], &[30, 37, 40]);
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
                .write()
                .expect("write")
                .plane(0)
                .expect("plane")
                .data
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
                    src: (&bayer).into(),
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
                .write()
                .expect("write")
                .plane(0)
                .expect("plane")
                .data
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
                    src: (&bayer).into(),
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
                .write()
                .expect("write")
                .plane(0)
                .expect("plane")
                .data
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
                    src: (&bayer).into(),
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
                        src: (&bayer).into(),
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

/// Every width through the vector registers and their scalar tails, both
/// algorithms: interior green sites of the smoothed variant average the
/// center with its four diagonals.
#[test]
fn bayer_demosaic_matches_oracle_at_every_width_for_both_algorithms() {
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
    let height = 5usize;
    // One-pixel-wide mosaics miss a color, which the oracle cannot average.
    for width in (2..70).chain([257, 1000]) {
        let source: Vec<u8> = (0..width * height)
            .map(|i| match i % 7 {
                0 => 0,
                3 => 255,
                _ => ((i * 97 + i / 5 * 31 + width) & 0xff) as u8,
            })
            .collect();
        for pattern in patterns {
            let mut bayer = FrameFixture::new(FixtureSize {
                width: width as u32,
                height: height as u32,
            })
            .format(pattern)
            .stride_padding(3)
            .pattern(FixturePattern::Zero)
            .build()
            .expect("bayer");
            bayer
                .visible_rows_mut(0)
                .expect("rows")
                .for_each_row_mut(|y, mut row| {
                    row.data()[..width].copy_from_slice(&source[y * width..(y + 1) * width]);
                });
            for layout in layouts {
                for algorithm in [
                    BayerDemosaicAlgorithm::Bilinear3x3,
                    BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3,
                ] {
                    let mut rgb = FrameFixture::new(FixtureSize {
                        width: width as u32,
                        height: height as u32,
                    })
                    .format(layout)
                    .stride_padding(5)
                    .build()
                    .expect("rgb");
                    BayerDemosaicToRgb::new_with_algorithm(algorithm)
                        .apply(ColorConvertArgs {
                            src: (&bayer).into(),
                            dst: &mut rgb,
                        })
                        .expect("demosaic");
                    let mut expected =
                        bayer_bilinear_oracle(&source, width, height, pattern, layout);
                    let bpp = expected.len() / (width * height);
                    if algorithm == BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3 {
                        for y in 1..height - 1 {
                            for x in 1..width.saturating_sub(1) {
                                if bayer_oracle_color(pattern, x, y) != BayerOracleColor::Green {
                                    continue;
                                }
                                let at = |xx: usize, yy: usize| u16::from(source[yy * width + xx]);
                                let sum = at(x, y)
                                    + at(x - 1, y - 1)
                                    + at(x + 1, y - 1)
                                    + at(x - 1, y + 1)
                                    + at(x + 1, y + 1);
                                expected[(y * width + x) * bpp + 1] = ((sum + 2) / 5) as u8;
                            }
                        }
                    }
                    let rows = rgb.visible_rows(0).expect("rows");
                    let actual: Vec<u8> = (0..height)
                        .flat_map(|y| rows.row(y).expect("row").data()[..width * bpp].to_vec())
                        .collect();
                    assert!(
                        actual == expected,
                        "pattern {pattern:?} layout {layout:?} {algorithm:?} width {width}"
                    );
                }
            }
        }
    }
}

/// The Bayer oracle of `algorithm`: plain bilinear, or with the interior
/// green sites smoothed over their four diagonals (`(sum + 2) / 5`).
fn bayer_oracle_for(
    src: &[u8],
    width: usize,
    height: usize,
    pattern: FixtureFormat,
    layout: FixtureFormat,
    algorithm: BayerDemosaicAlgorithm,
) -> Vec<u8> {
    let mut out = bayer_bilinear_oracle(src, width, height, pattern, layout);
    if algorithm != BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3 {
        return out;
    }
    let bpp = if matches!(layout, FixtureFormat::Rgb3 | FixtureFormat::Bgr3) {
        3
    } else {
        4
    };
    for y in 1..height.saturating_sub(1) {
        for x in 1..width.saturating_sub(1) {
            if !matches!(bayer_oracle_color(pattern, x, y), BayerOracleColor::Green) {
                continue;
            }
            let at = |xx: usize, yy: usize| u32::from(src[yy * width + xx]);
            let sum = at(x, y)
                + at(x - 1, y - 1)
                + at(x + 1, y - 1)
                + at(x - 1, y + 1)
                + at(x + 1, y + 1);
            out[(y * width + x) * bpp + 1] = ((sum + 2) / 5) as u8;
        }
    }
    out
}

/// Both demosaic algorithms against the oracle over row widths of every
/// lane tail (the interior vector rows run from column 1), odd and even
/// heights, every pattern and output layout.
#[test]
fn bayer_demosaic_rows_match_the_oracle_at_every_width_and_tail() {
    crate::accel::conform_all(
        &[
            (
                "eidos.color.bayer_demosaic_bilinear_3x3_to_rgb",
                daedalus_accel::Backend::Neon32,
            ),
            (
                "eidos.color.bayer_demosaic_bilinear_3x3_to_rgb",
                daedalus_accel::Backend::Rvv,
            ),
            (
                "eidos.color.bayer_demosaic_bilinear_3x3_to_rgb",
                daedalus_accel::Backend::Neon64,
            ),
            (
                "eidos.color.bayer_demosaic_bilinear_3x3_to_rgb",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.color.bayer_demosaic_bilinear_3x3_to_rgb",
                daedalus_accel::Backend::X86Sse2,
            ),
            (
                "eidos.color.bayer_demosaic_to_rgb",
                daedalus_accel::Backend::Neon32,
            ),
            (
                "eidos.color.bayer_demosaic_to_rgb",
                daedalus_accel::Backend::Rvv,
            ),
            (
                "eidos.color.bayer_demosaic_to_rgb",
                daedalus_accel::Backend::Neon64,
            ),
            (
                "eidos.color.bayer_demosaic_to_rgb",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.color.bayer_demosaic_to_rgb",
                daedalus_accel::Backend::X86Sse2,
            ),
        ],
        || {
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
            let algorithms = [
                BayerDemosaicAlgorithm::Bilinear3x3,
                BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3,
            ];
            for width in (2usize..=70).chain([127, 128, 129, 130, 257]) {
                for height in [2usize, 3, 5] {
                    let source: Vec<u8> = (0..width * height)
                        .map(|i| ((i * 37 + i / 3 * 11 + width * 7 + 17) & 0xff) as u8)
                        .collect();
                    for pattern in patterns {
                        let mut bayer = FrameFixture::new(FixtureSize {
                            width: width as u32,
                            height: height as u32,
                        })
                        .format(pattern)
                        .pattern(FixturePattern::Zero)
                        .build()
                        .expect("bayer");
                        bayer
                            .write()
                            .expect("write")
                            .plane(0)
                            .expect("plane")
                            .data
                            .copy_from_slice(&source);
                        for layout in layouts {
                            for algorithm in algorithms {
                                let mut rgb = FrameFixture::new(FixtureSize {
                                    width: width as u32,
                                    height: height as u32,
                                })
                                .format(layout)
                                .build()
                                .expect("rgb");
                                BayerDemosaicToRgb::new_with_algorithm(algorithm)
                                    .apply(ColorConvertArgs {
                                        src: (&bayer).into(),
                                        dst: &mut rgb,
                                    })
                                    .expect("demosaic");
                                let expected = bayer_oracle_for(
                                    &source, width, height, pattern, layout, algorithm,
                                );
                                assert_eq!(
                                    rgb.planes().pop().expect("rgb").data(),
                                    expected.as_slice(),
                                    "{width}x{height} {pattern:?} {layout:?} {algorithm:?}"
                                );
                            }
                        }
                    }
                }
            }
        },
    );
}
