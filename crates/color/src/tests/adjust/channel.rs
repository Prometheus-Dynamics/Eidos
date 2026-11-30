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
            src: (&src).into(),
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
                src: (&src).into(),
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
                src: (&src).into(),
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
fn channel_swap_is_byte_exact_for_all_declared_pairs_tails_and_strides() {
    const FORMATS: [FixtureFormat; 6] = [
        FixtureFormat::Rgb3,
        FixtureFormat::Rgb3FourCc,
        FixtureFormat::Bgr3,
        FixtureFormat::Bg24,
        FixtureFormat::Rgba,
        FixtureFormat::Bgra,
    ];
    const WIDTHS: [u32; 17] = [1, 2, 3, 4, 5, 7, 8, 9, 15, 16, 17, 31, 32, 33, 63, 64, 65];
    const PADDINGS: [(usize, usize); 4] = [(0, 0), (1, 3), (5, 7), (17, 2)];
    const HEIGHT: u32 = 3;

    for src_format in FORMATS {
        for dst_format in FORMATS {
            let preserve_alpha = packed_bpp(src_format) == 4 && packed_bpp(dst_format) == 4;
            for width in WIDTHS {
                let pixels = (0..width as usize * HEIGHT as usize)
                    .map(|index| Rgba8 {
                        r: (index as u8).wrapping_mul(17).wrapping_add(3),
                        g: (index as u8).wrapping_mul(29).wrapping_add(5),
                        b: (index as u8).wrapping_mul(43).wrapping_add(7),
                        a: (index as u8).wrapping_mul(61).wrapping_add(11),
                    })
                    .collect::<Vec<_>>();
                let expected = pixels
                    .iter()
                    .copied()
                    .map(|pixel| Rgba8 {
                        a: if preserve_alpha { pixel.a } else { 255 },
                        ..pixel
                    })
                    .collect::<Vec<_>>();

                for (src_padding, dst_padding) in PADDINGS {
                    let src = packed_frame(src_format, width, HEIGHT, src_padding, &pixels);
                    let mut dst = FrameFixture::new(FixtureSize {
                        width,
                        height: HEIGHT,
                    })
                    .format(dst_format)
                    .stride_padding(dst_padding)
                    .build()
                    .expect("dst");

                    ChannelSwap::new()
                        .apply(ColorConvertArgs {
                            src: (&src).into(),
                            dst: &mut dst,
                        })
                        .expect("channel swap");

                    let dst_bpp = packed_bpp(dst_format);
                    let mut expected_bytes = vec![0; expected.len() * dst_bpp];
                    for (pixel, encoded) in expected
                        .iter()
                        .copied()
                        .zip(expected_bytes.chunks_exact_mut(dst_bpp))
                    {
                        encode_packed_pixel(dst_format, pixel, encoded);
                    }
                    {
                        let rows = dst.visible_rows(0).expect("destination rows");
                        for y in 0..HEIGHT as usize {
                            let actual = rows.row(y).expect("destination row");
                            let row_bytes = width as usize * dst_bpp;
                            let expected_start = y * row_bytes;
                            assert_eq!(
                                &actual.data()[..row_bytes],
                                &expected_bytes[expected_start..expected_start + row_bytes],
                                "{src_format:?}->{dst_format:?}, width={width}, src_padding={src_padding}, dst_padding={dst_padding}, row={y}"
                            );
                        }
                    }
                    assert_row_padding(
                        &src,
                        width as usize,
                        HEIGHT as usize,
                        packed_bpp(src_format),
                        src_padding,
                    );
                    assert_row_padding(&dst, width as usize, HEIGHT as usize, dst_bpp, dst_padding);
                }
            }
        }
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
fn color_pointwise_capabilities_and_metrics_report_real_routes() {
    let swap_path = cv_path_declaration(ChannelSwap::supported_paths(), FourCc::RGBA, FourCc::BGRA)
        .expect("RGBA to BGRA channel swap path");
    assert_eq!(swap_path.path_kind, CvPathKind::Converted);
    assert_eq!(swap_path.io_shape.input_reads_per_pixel, 4);
    assert_eq!(swap_path.io_shape.output_writes_per_pixel, 4);
    assert!(
        cv_path_declaration(
            InPlaceChannelSwap::supported_paths(),
            FourCc::BGR3,
            FourCc::BGR3,
        )
        .is_some()
    );
    assert!(
        cv_path_declaration(ColorAdjust::supported_paths(), FourCc::BG24, FourCc::BG24,).is_some()
    );
    assert!(
        cv_path_declaration(
            AlphaPremultiply::supported_paths(),
            FourCc::RGBA,
            FourCc::RGBA,
        )
        .is_some()
    );
    assert!(
        cv_path_declaration(
            AlphaPremultiply::supported_paths(),
            FourCc::RGB3,
            FourCc::RGB3,
        )
        .is_none(),
        "alpha work is only declared for formats carrying alpha"
    );

    let pixels = [
        Rgba8 {
            r: 10,
            g: 20,
            b: 30,
            a: 40,
        },
        Rgba8 {
            r: 90,
            g: 100,
            b: 110,
            a: 120,
        },
    ];
    let src = packed_frame(FixtureFormat::Rgba, 2, 1, 3, &pixels);
    let mut dst = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgra)
    .stride_padding(5)
    .build()
    .expect("dst");
    let mut swap = ChannelSwap::new().with_metrics_level(CvMetricsLevel::Summary);
    swap.apply(ColorConvertArgs {
        src: (&src).into(),
        dst: &mut dst,
    })
    .expect("channel swap");
    assert_eq!(swap.metrics().selected_path, CvPathKind::Converted);
    assert_eq!(
        swap.metrics().selected_backend,
        expected_bpp4_shuffle_backend()
    );
    assert_eq!(
        swap.metrics().selected_parallelism,
        CvParallelismKind::Serial
    );
    assert_eq!(swap.metrics().worker_threads, 1);
    assert_eq!(swap.metrics().counters.input_pixels_read, 2);
    assert_eq!(swap.metrics().counters.output_pixels_written, 2);
    assert_eq!(swap.metrics().counters.input_bytes_read, 8);
    assert_eq!(swap.metrics().counters.output_bytes_written, 8);

    let mut adjusted = packed_frame(FixtureFormat::Bgra, 2, 1, 3, &pixels);
    let mut adjust = ColorAdjust::new(ColorAdjustConfig {
        brightness: 4.0,
        ..ColorAdjustConfig::default()
    })
    .with_metrics_level(CvMetricsLevel::Summary);
    adjust
        .apply(ColorAdjustArgs {
            frame: &mut adjusted,
        })
        .expect("adjust");
    // Two pixels fill no register of the affine lanes, and the other
    // backends map this table with scalar loops.
    assert_eq!(
        adjust.metrics().selected_backend,
        CvBackendKind::ScalarSpecialized
    );
    assert_eq!(adjust.metrics().selected_path, CvPathKind::Native);

    let mut premultiply = AlphaPremultiply::new().with_metrics_level(CvMetricsLevel::Summary);
    premultiply
        .apply(ColorAdjustArgs {
            frame: &mut adjusted,
        })
        .expect("premultiply");
    // The vector rows run on every backend.
    assert_eq!(
        premultiply.metrics().selected_backend,
        crate::rows::lane_backend()
    );
    let mut unpremultiply = AlphaUnpremultiply::new().with_metrics_level(CvMetricsLevel::Summary);
    unpremultiply
        .apply(ColorAdjustArgs {
            frame: &mut adjusted,
        })
        .expect("unpremultiply");
    assert_eq!(
        unpremultiply.metrics().selected_backend,
        super::super::helpers::expected_packed_lanes_backend(false)
    );
}

#[cfg(feature = "rayon")]
#[test]
fn color_pointwise_rayon_matches_serial_on_large_strided_frames_and_preserves_padding() {
    let width = 512u32;
    let height = 256u32;
    let pixels = (0..width as usize * height as usize)
        .map(|index| Rgba8 {
            r: (index as u8).wrapping_mul(17).wrapping_add(3),
            g: (index as u8).wrapping_mul(29).wrapping_add(5),
            b: (index as u8).wrapping_mul(43).wrapping_add(7),
            a: (index as u8).wrapping_mul(61).wrapping_add(11),
        })
        .collect::<Vec<_>>();
    let serial_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .expect("serial pool");
    let parallel_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("parallel pool");

    let src = packed_frame(FixtureFormat::Bgra, width, height, 7, &pixels);
    let mut serial_swap_dst = FrameFixture::new(FixtureSize { width, height })
        .format(FixtureFormat::Rgba)
        .stride_padding(5)
        .build()
        .expect("serial swap dst");
    let mut parallel_swap_dst = FrameFixture::new(FixtureSize { width, height })
        .format(FixtureFormat::Rgba)
        .stride_padding(5)
        .build()
        .expect("parallel swap dst");
    let mut serial_swap = ChannelSwap::new().with_metrics_level(CvMetricsLevel::Summary);
    let mut parallel_swap = ChannelSwap::new().with_metrics_level(CvMetricsLevel::Summary);
    serial_pool
        .install(|| {
            serial_swap.apply(ColorConvertArgs {
                src: (&src).into(),
                dst: &mut serial_swap_dst,
            })
        })
        .expect("serial channel swap");
    parallel_pool
        .install(|| {
            parallel_swap.apply(ColorConvertArgs {
                src: (&src).into(),
                dst: &mut parallel_swap_dst,
            })
        })
        .expect("parallel channel swap");
    assert_eq!(
        serial_swap_dst.planes().pop().expect("serial plane").data(),
        parallel_swap_dst
            .planes()
            .pop()
            .expect("parallel plane")
            .data()
    );
    assert_eq!(
        serial_swap.metrics().selected_parallelism,
        CvParallelismKind::Serial
    );
    assert_eq!(
        parallel_swap.metrics().selected_parallelism,
        CvParallelismKind::Rayon
    );
    assert_eq!(parallel_swap.metrics().worker_threads, 2);
    assert_row_padding(&parallel_swap_dst, width as usize, height as usize, 4, 5);

    let mut serial = packed_frame(FixtureFormat::Bgra, width, height, 7, &pixels);
    let mut parallel = packed_frame(FixtureFormat::Bgra, width, height, 7, &pixels);
    let config = ColorAdjustConfig {
        brightness: 7.0,
        contrast: 1.05,
        saturation: 0.83,
        hue_degrees: 17.0,
    };
    let mut serial_adjust = ColorAdjust::new(config).with_metrics_level(CvMetricsLevel::Summary);
    let mut parallel_adjust = ColorAdjust::new(config).with_metrics_level(CvMetricsLevel::Summary);
    serial_pool
        .install(|| serial_adjust.apply(ColorAdjustArgs { frame: &mut serial }))
        .expect("serial adjust");
    parallel_pool
        .install(|| {
            parallel_adjust.apply(ColorAdjustArgs {
                frame: &mut parallel,
            })
        })
        .expect("parallel adjust");
    assert_eq!(
        serial.planes().pop().expect("serial adjust plane").data(),
        parallel
            .planes()
            .pop()
            .expect("parallel adjust plane")
            .data()
    );
    assert_eq!(
        parallel_adjust.metrics().selected_parallelism,
        CvParallelismKind::Rayon
    );

    let mut serial_swap_in_place =
        InPlaceChannelSwap::new().with_metrics_level(CvMetricsLevel::Summary);
    let mut parallel_swap_in_place =
        InPlaceChannelSwap::new().with_metrics_level(CvMetricsLevel::Summary);
    serial_pool
        .install(|| serial_swap_in_place.apply(ColorAdjustArgs { frame: &mut serial }))
        .expect("serial in-place swap");
    parallel_pool
        .install(|| {
            parallel_swap_in_place.apply(ColorAdjustArgs {
                frame: &mut parallel,
            })
        })
        .expect("parallel in-place swap");

    let mut serial_premultiply =
        AlphaPremultiply::new().with_metrics_level(CvMetricsLevel::Summary);
    let mut parallel_premultiply =
        AlphaPremultiply::new().with_metrics_level(CvMetricsLevel::Summary);
    serial_pool
        .install(|| serial_premultiply.apply(ColorAdjustArgs { frame: &mut serial }))
        .expect("serial premultiply");
    parallel_pool
        .install(|| {
            parallel_premultiply.apply(ColorAdjustArgs {
                frame: &mut parallel,
            })
        })
        .expect("parallel premultiply");

    let mut serial_unpremultiply =
        AlphaUnpremultiply::new().with_metrics_level(CvMetricsLevel::Summary);
    let mut parallel_unpremultiply =
        AlphaUnpremultiply::new().with_metrics_level(CvMetricsLevel::Summary);
    serial_pool
        .install(|| serial_unpremultiply.apply(ColorAdjustArgs { frame: &mut serial }))
        .expect("serial unpremultiply");
    parallel_pool
        .install(|| {
            parallel_unpremultiply.apply(ColorAdjustArgs {
                frame: &mut parallel,
            })
        })
        .expect("parallel unpremultiply");
    assert_eq!(
        serial.planes().pop().expect("serial final plane").data(),
        parallel
            .planes()
            .pop()
            .expect("parallel final plane")
            .data()
    );
    for metrics in [
        parallel_swap_in_place.metrics(),
        parallel_premultiply.metrics(),
        parallel_unpremultiply.metrics(),
    ] {
        assert_eq!(metrics.selected_parallelism, CvParallelismKind::Rayon);
        assert_eq!(metrics.worker_threads, 2);
    }
    assert_row_padding(
        &parallel,
        width as usize,
        height as usize,
        packed_bpp(FixtureFormat::Bgra),
        7,
    );
}

fn expected_bpp4_shuffle_backend() -> CvBackendKind {
    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    if eidos_frame::neon_ready() {
        return eidos_frame::NEON_BACKEND;
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Ssse3) {
        return CvBackendKind::X86Ssse3;
    }
    CvBackendKind::ScalarSpecialized
}
