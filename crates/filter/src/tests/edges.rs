use super::*;

#[test]
fn box_blur_rejects_non_luma_destination() {
    let src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .build()
    .expect("src");
    let mut dst = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 2,
            height: 1,
        })
        .format(FixtureFormat::Bgr3)
        .build()
        .expect("dst"),
    );

    let err = BoxBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: (&src).into(),
        dst: &mut dst,
    })
    .expect_err("non-luma destination should fail");

    assert!(matches!(err, EidosError::InvalidRasterRole { .. }));
}

#[test]
fn box_blur_returns_typed_errors_for_unsupported_sources() {
    let compressed = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .format(FixtureFormat::Mjpg)
    .build()
    .expect("compressed");
    let mut dst = luma_dst(2, 2, 0);

    let err = BoxBlur::new(BlurConfig {
        radius: 0,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: (&compressed).into(),
        dst: &mut dst,
    })
    .expect_err("compressed source should fail");

    assert!(matches!(
        err,
        EidosError::FrameNotReadable { .. } | EidosError::UnsupportedFormat { .. }
    ));
}

#[test]
fn sobel_edges_writes_edge_frame_without_touching_padding() {
    let src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("src");
    let mut dst = edge_dst(4, 2, 2);

    let mut sobel = SobelEdges::new();
    sobel
        .apply(EdgeArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .expect("sobel");
    assert_eq!(
        sobel.retained_capacity_bytes(),
        sobel.scratch_capacity_bytes()
    );

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..4], &[1, 2, 2, 1]);
    assert_eq!(&plane.data()[4..6], &[0xA5, 0xA5]);
    assert_eq!(&plane.data()[6..10], &[1, 2, 2, 1]);
}

#[test]
fn sobel_edges_reads_packed_bgr_luma() {
    let src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("src");
    let mut dst = edge_dst(3, 1, 0);

    SobelEdges::new()
        .apply(EdgeArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .expect("sobel");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..3], &[3, 6, 3]);
}

#[test]
fn sobel_metrics_report_path_backend_executor_io_and_public_operation_id() {
    let source = [3, 17, 29, 43, 61, 71, 83, 97, 109, 127, 139, 149];
    let src = luma_src(4, 3, 5, &source);
    let mut dst = edge_dst(4, 3, 7);
    let mut sobel = SobelEdges::new().with_metrics_level(CvMetricsLevel::Summary);

    sobel
        .apply(EdgeArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .expect("instrumented Sobel");

    let metrics = sobel.metrics();
    assert_eq!(metrics.operation_id, CvOperationId::FilterSobelEdges);
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.selected_backend, expected_sobel_backend(4));
    assert_eq!(metrics.selected_parallelism, CvParallelismKind::Serial);
    assert_eq!(metrics.worker_threads, 1);
    assert_eq!(metrics.counters.input_pixels_read, 12);
    assert_eq!(metrics.counters.output_pixels_written, 12);
    assert_eq!(metrics.counters.input_bytes_read, 12);
    assert_eq!(metrics.counters.output_bytes_written, 12);
    assert_eq!(
        visible_luma_bytes(dst.as_frame(), 4, 3),
        edge_kernel_oracle(&source, 4, 3, EdgeKernel::Sobel)
    );
    assert_luma_padding(dst.as_frame(), 4, 3, 0xA5);

    let path = cv_path_declaration(SobelEdges::supported_paths(), FourCc::R8, FourCc::GREY)
        .expect("Sobel R8->GREY path");
    assert_eq!(path.operation_id, CvOperationId::FilterSobelEdges);
    assert_eq!(path.path_kind, CvPathKind::Native);
}

#[test]
fn sobel_backend_metrics_respect_vector_width_crossovers() {
    for width in [9usize, 10, 17, 18, 33] {
        let src = FrameFixture::new(FixtureSize {
            width: width as u32,
            height: 3,
        })
        .format(FixtureFormat::R8)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0x50BE_1000 + width as u32,
            low: 0,
            high: 255,
        })
        .build()
        .expect("native Sobel fixture");
        let mut dst = edge_dst(width as u32, 3, 5);
        let mut sobel = SobelEdges::new().with_metrics_level(CvMetricsLevel::Summary);
        sobel
            .apply(EdgeArgs {
                src: (&src).into(),
                dst: &mut dst,
            })
            .expect("instrumented Sobel");
        assert_eq!(
            sobel.metrics().selected_backend,
            expected_sobel_backend(width),
            "width {width}"
        );
        assert_luma_padding(dst.as_frame(), width, 3, 0xA5);
    }
}

#[test]
fn edge_luma_rejects_derived_luma_when_native_path_is_required() {
    let src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("packed source");
    let mut dst = edge_dst(3, 2, 0);
    let mut edge = EdgeLuma::new(EdgeConfig::sobel())
        .with_metrics_level(CvMetricsLevel::Summary)
        .with_path_policy(CvPathPolicy::RequireNative);

    assert!(matches!(
        edge.apply(EdgeArgs {
            src: (&src).into(),
            dst: &mut dst,
        }),
        Err(EidosError::OperationFailed { .. })
    ));
    assert_eq!(edge.metrics().operation_id, CvOperationId::FilterEdgeLuma);
    assert_eq!(edge.metrics().selected_path, CvPathKind::Unsupported);
    assert_eq!(edge.metrics().counters.fallback_paths, 1);
}

#[cfg(feature = "rayon")]
#[test]
fn sobel_parallel_native_rows_match_serial_for_tail_stride_and_formats() {
    const WIDTH: usize = 258;
    const HEIGHT: usize = 520;
    let serial_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .expect("serial pool");
    let parallel_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("parallel pool");

    for format in [FixtureFormat::R8, FixtureFormat::Grey, FixtureFormat::Nv12] {
        let src = FrameFixture::new(FixtureSize {
            width: WIDTH as u32,
            height: HEIGHT as u32,
        })
        .format(format)
        .stride_padding(7)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0x0005_0BE1,
            low: 0,
            high: 255,
        })
        .build()
        .expect("native luma source");
        let mut serial_dst = edge_dst(WIDTH as u32, HEIGHT as u32, 13);
        let mut parallel_dst = edge_dst(WIDTH as u32, HEIGHT as u32, 13);
        let mut serial = SobelEdges::new().with_metrics_level(CvMetricsLevel::Summary);
        let mut parallel = SobelEdges::new().with_metrics_level(CvMetricsLevel::Summary);

        serial_pool
            .install(|| {
                serial.apply(EdgeArgs {
                    src: (&src).into(),
                    dst: &mut serial_dst,
                })
            })
            .expect("serial Sobel");
        parallel_pool
            .install(|| {
                parallel.apply(EdgeArgs {
                    src: (&src).into(),
                    dst: &mut parallel_dst,
                })
            })
            .expect("parallel Sobel");

        assert_eq!(
            visible_luma_bytes(parallel_dst.as_frame(), WIDTH, HEIGHT),
            visible_luma_bytes(serial_dst.as_frame(), WIDTH, HEIGHT),
            "format {format:?}"
        );
        assert_eq!(
            serial.metrics().selected_parallelism,
            CvParallelismKind::Serial
        );
        assert_eq!(serial.metrics().worker_threads, 1);
        assert_eq!(
            serial.metrics().selected_backend,
            expected_sobel_backend(WIDTH)
        );
        assert_eq!(
            parallel.metrics().selected_parallelism,
            CvParallelismKind::Rayon
        );
        assert_eq!(parallel.metrics().worker_threads, 2);
        assert_eq!(
            parallel.metrics().selected_backend,
            expected_sobel_backend(WIDTH)
        );
        assert_luma_padding(parallel_dst.as_frame(), WIDTH, HEIGHT, 0xA5);
    }
}

/// Mirrors `EdgeLuma`'s choice of the vector-layer 3x3 route.
fn edge_vector_route(kernel: EdgeKernel) -> bool {
    match kernel {
        EdgeKernel::Laplacian => cfg!(any(feature = "simd", feature = "x86", feature = "neon")),
        EdgeKernel::Sobel | EdgeKernel::Prewitt | EdgeKernel::Scharr => {
            crate::edges::vector_layer_gradients()
        }
        EdgeKernel::Roberts => false,
    }
}

/// The label of a vector-route edge frame `width` columns wide.
fn expected_edge_vector_backend(width: usize) -> CvBackendKind {
    expected_lane_rows_backend(width, 1, width.saturating_sub(1))
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
fn expected_sobel_backend(width: usize) -> CvBackendKind {
    if width >= 18 {
        eidos_frame::NEON_BACKEND
    } else {
        CvBackendKind::ScalarSpecialized
    }
}

#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
fn expected_sobel_backend(width: usize) -> CvBackendKind {
    if width >= 18 && eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2) {
        return CvBackendKind::X86Avx2;
    }
    if width >= 10 && eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        CvBackendKind::X86Sse2
    } else {
        CvBackendKind::ScalarSpecialized
    }
}

#[cfg(all(
    feature = "simd",
    not(any(
        all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    ))
))]
fn expected_sobel_backend(width: usize) -> CvBackendKind {
    expected_edge_vector_backend(width)
}

#[cfg(not(any(
    feature = "simd",
    all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ),
    all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
)))]
fn expected_sobel_backend(_width: usize) -> CvBackendKind {
    CvBackendKind::ScalarSpecialized
}

#[test]
fn yuyv_directional_clamp_matches_tiny_odd_and_tail_oracles_with_stable_ring() {
    for config in [
        EdgeConfig::sobel(),
        EdgeConfig::prewitt(),
        EdgeConfig::scharr(),
    ] {
        for height in [1usize, 2, 5] {
            for width in [1usize, 2, 3, 15, 16, 17, 37] {
                let src = FrameFixture::new(FixtureSize {
                    width: width as u32,
                    height: height as u32,
                })
                .format(FixtureFormat::Yuyv)
                .stride_padding(7)
                .pattern(FixturePattern::DeterministicNoise {
                    seed: 0x7A11_0000_u32
                        .wrapping_add((height * 67 + width * 3 + config.kernel as usize) as u32),
                    low: 0,
                    high: 255,
                })
                .build()
                .expect("tiny YUYV gradient source");
                let luma = materialized_luma_bytes(&src);
                let expected = edge_kernel_oracle(&luma, width, height, config.kernel);

                for output_format in [FixtureFormat::R8, FixtureFormat::Grey] {
                    let mut dst = EdgeFrame::from_frame_unchecked(
                        FrameFixture::new(FixtureSize {
                            width: width as u32,
                            height: height as u32,
                        })
                        .format(output_format)
                        .stride_padding(11)
                        .build()
                        .expect("tiny YUYV gradient destination"),
                    );
                    let mut op = EdgeLuma::new(config).with_metrics_level(CvMetricsLevel::Summary);

                    op.apply(EdgeArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })
                    .expect("tiny YUYV gradient");
                    let retained_after_first = op.retained_capacity_bytes();
                    op.apply(EdgeArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })
                    .expect("reused tiny YUYV gradient");

                    assert_eq!(
                        visible_luma_bytes(dst.as_frame(), width, height),
                        expected,
                        "kernel {:?}, output {output_format:?}, {width}x{height}",
                        config.kernel
                    );
                    assert_luma_padding(dst.as_frame(), width, height, 0xA5);
                    assert_eq!(op.retained_capacity_bytes(), retained_after_first);
                    if !edge_vector_route(config.kernel) {
                        assert!(op.scratch_capacity_bytes() >= width * 3);
                    }

                    let metrics = op.metrics();
                    let pixels = (width * height) as u64;
                    assert_eq!(metrics.selected_path, CvPathKind::DerivedLuma);
                    assert_eq!(metrics.selected_parallelism, CvParallelismKind::Serial);
                    assert_eq!(metrics.worker_threads, 1);
                    assert_eq!(
                        metrics.selected_backend,
                        expected_yuyv_gradient_backend(config.kernel, width)
                    );
                    assert_eq!(metrics.counters.input_pixels_read, pixels);
                    assert_eq!(metrics.counters.output_pixels_written, pixels);
                    assert_eq!(metrics.counters.input_bytes_read, pixels * 2);
                    assert_eq!(metrics.counters.output_bytes_written, pixels);
                    if !edge_vector_route(config.kernel) {
                        assert_eq!(
                            metrics.counters.scratch_high_water_bytes,
                            op.scratch_capacity_bytes()
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn yuyv_directional_backend_metrics_follow_contiguous_kernel_crossovers() {
    for config in [
        EdgeConfig::sobel(),
        EdgeConfig::prewitt(),
        EdgeConfig::scharr(),
    ] {
        for width in [9usize, 10, 17, 18, 33] {
            let src = FrameFixture::new(FixtureSize {
                width: width as u32,
                height: 3,
            })
            .format(FixtureFormat::Yuyv)
            .stride_padding(5)
            .pattern(FixturePattern::DeterministicNoise {
                seed: 0x7ABE_0000_u32.wrapping_add((width * 5 + config.kernel as usize) as u32),
                low: 0,
                high: 255,
            })
            .build()
            .expect("YUYV backend source");
            let mut dst = edge_dst(width as u32, 3, 7);
            let mut op = EdgeLuma::new(config).with_metrics_level(CvMetricsLevel::Summary);

            op.apply(EdgeArgs {
                src: (&src).into(),
                dst: &mut dst,
            })
            .expect("instrumented YUYV gradient");

            assert_eq!(
                op.metrics().selected_backend,
                expected_yuyv_gradient_backend(config.kernel, width),
                "kernel {:?}, width {width}",
                config.kernel
            );
            assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Serial);
            assert_luma_padding(dst.as_frame(), width, 3, 0xA5);
        }
    }
}

#[test]
fn yuyv_directional_materialization_route_is_narrowly_gated() {
    const WIDTH: usize = 38;
    const HEIGHT: usize = 6;

    for kernel in [EdgeKernel::Laplacian, EdgeKernel::Roberts] {
        let src = FrameFixture::new(FixtureSize {
            width: WIDTH as u32,
            height: HEIGHT as u32,
        })
        .format(FixtureFormat::Yuyv)
        .stride_padding(7)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0x7A70_0000 + kernel as u32,
            low: 0,
            high: 255,
        })
        .build()
        .expect("YUYV non-directional source");
        let luma = materialized_luma_bytes(&src);
        let mut dst = edge_dst(WIDTH as u32, HEIGHT as u32, 9);
        let mut op = EdgeLuma::new(EdgeConfig {
            kernel,
            border: BorderMode::Clamp,
        })
        .with_metrics_level(CvMetricsLevel::Summary);
        op.apply(EdgeArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .expect("YUYV non-directional edge");
        assert_eq!(
            visible_luma_bytes(dst.as_frame(), WIDTH, HEIGHT),
            edge_kernel_oracle(&luma, WIDTH, HEIGHT, kernel)
        );
        assert_eq!(op.scratch_capacity_bytes(), 0, "kernel {kernel:?}");
        assert_eq!(
            op.metrics().selected_backend,
            if edge_vector_route(kernel) {
                expected_edge_vector_backend(WIDTH)
            } else {
                CvBackendKind::ScalarSpecialized
            }
        );
    }

    let src = FrameFixture::new(FixtureSize {
        width: WIDTH as u32,
        height: HEIGHT as u32,
    })
    .format(FixtureFormat::Yuyv)
    .stride_padding(7)
    .pattern(FixturePattern::DeterministicNoise {
        seed: 0x7A70_C057,
        low: 0,
        high: 255,
    })
    .build()
    .expect("non-clamp YUYV source");
    let mut dst = edge_dst(WIDTH as u32, HEIGHT as u32, 9);
    let mut op = EdgeLuma::new(EdgeConfig {
        kernel: EdgeKernel::Sobel,
        border: BorderMode::Constant(57),
    })
    .with_metrics_level(CvMetricsLevel::Summary);
    op.apply(EdgeArgs {
        src: (&src).into(),
        dst: &mut dst,
    })
    .expect("non-clamp YUYV gradient");
    assert_eq!(op.scratch_capacity_bytes(), 0);
    assert_eq!(
        op.metrics().selected_backend,
        CvBackendKind::ScalarSpecialized
    );

    for format in [FixtureFormat::R8, FixtureFormat::Nv12, FixtureFormat::Bgr3] {
        for config in [
            EdgeConfig::sobel(),
            EdgeConfig::prewitt(),
            EdgeConfig::scharr(),
        ] {
            let src = FrameFixture::new(FixtureSize {
                width: WIDTH as u32,
                height: HEIGHT as u32,
            })
            .format(format)
            .stride_padding(7)
            .pattern(FixturePattern::DeterministicNoise {
                seed: 0x7A70_1000_u32.wrapping_add(format as u32 * 17 + config.kernel as u32),
                low: 0,
                high: 255,
            })
            .build()
            .expect("route isolation source");
            let luma = materialized_luma_bytes(&src);
            let mut dst = edge_dst(WIDTH as u32, HEIGHT as u32, 9);
            let mut op = EdgeLuma::new(config);
            op.apply(EdgeArgs {
                src: (&src).into(),
                dst: &mut dst,
            })
            .expect("route isolation edge");
            assert_eq!(
                visible_luma_bytes(dst.as_frame(), WIDTH, HEIGHT),
                edge_kernel_oracle(&luma, WIDTH, HEIGHT, config.kernel),
                "format {format:?}, kernel {:?}",
                config.kernel
            );
            if edge_vector_route(config.kernel) {
                assert_eq!(op.scratch_capacity_bytes(), 0);
            } else if format == FixtureFormat::Bgr3 {
                assert!(op.scratch_capacity_bytes() >= WIDTH * 3);
            } else {
                assert_eq!(op.scratch_capacity_bytes(), 0);
            }
        }
    }
}

#[cfg(feature = "rayon")]
#[test]
fn yuyv_directional_clamp_uses_ring_at_one_thread_and_full_plane_at_two() {
    const WIDTH: usize = 258;
    let serial_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .expect("serial pool");
    let parallel_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("parallel pool");
    // Tall enough that the two-thread pool decodes into the full plane on
    // every target, including where the decode is gated to larger frames.
    let height = rayon_route_height(
        &parallel_pool,
        WIDTH,
        520,
        crate::edges::EDGE_DERIVED_DECODE_HINT,
    );
    let src = FrameFixture::new(FixtureSize {
        width: WIDTH as u32,
        height: height as u32,
    })
    .format(FixtureFormat::Yuyv)
    .stride_padding(7)
    .pattern(FixturePattern::DeterministicNoise {
        seed: 0x7A72_2026,
        low: 0,
        high: 255,
    })
    .build()
    .expect("parallel YUYV gradient source");
    let luma = materialized_luma_bytes(&src);
    let pixels = WIDTH * height;

    for config in [
        EdgeConfig::sobel(),
        EdgeConfig::prewitt(),
        EdgeConfig::scharr(),
    ] {
        if edge_vector_route(config.kernel) {
            // The vector route's own Rayon coverage is in
            // `edge_vector_route_matches_oracle_across_widths_and_workers`.
            continue;
        }
        let expected = edge_kernel_oracle(&luma, WIDTH, height, config.kernel);
        for output_format in [FixtureFormat::R8, FixtureFormat::Grey] {
            let make_dst = || {
                EdgeFrame::from_frame_unchecked(
                    FrameFixture::new(FixtureSize {
                        width: WIDTH as u32,
                        height: height as u32,
                    })
                    .format(output_format)
                    .stride_padding(13)
                    .build()
                    .expect("parallel YUYV gradient destination"),
                )
            };
            let mut serial_dst = make_dst();
            let mut parallel_dst = make_dst();
            let mut serial = EdgeLuma::new(config).with_metrics_level(CvMetricsLevel::Summary);
            let mut parallel = EdgeLuma::new(config).with_metrics_level(CvMetricsLevel::Summary);

            serial_pool
                .install(|| {
                    serial.apply(EdgeArgs {
                        src: (&src).into(),
                        dst: &mut serial_dst,
                    })
                })
                .expect("serial YUYV gradient");
            let serial_retained = serial.retained_capacity_bytes();
            serial_pool
                .install(|| {
                    serial.apply(EdgeArgs {
                        src: (&src).into(),
                        dst: &mut serial_dst,
                    })
                })
                .expect("reused serial YUYV gradient");
            parallel_pool
                .install(|| {
                    parallel.apply(EdgeArgs {
                        src: (&src).into(),
                        dst: &mut parallel_dst,
                    })
                })
                .expect("parallel YUYV gradient");
            let parallel_retained = parallel.retained_capacity_bytes();
            parallel_pool
                .install(|| {
                    parallel.apply(EdgeArgs {
                        src: (&src).into(),
                        dst: &mut parallel_dst,
                    })
                })
                .expect("reused parallel YUYV gradient");

            assert_eq!(serial.retained_capacity_bytes(), serial_retained);
            assert_eq!(parallel.retained_capacity_bytes(), parallel_retained);
            assert_eq!(
                visible_luma_bytes(serial_dst.as_frame(), WIDTH, height),
                expected,
                "serial kernel {:?}, output {output_format:?}",
                config.kernel
            );
            assert_eq!(
                visible_luma_bytes(parallel_dst.as_frame(), WIDTH, height),
                expected,
                "parallel kernel {:?}, output {output_format:?}",
                config.kernel
            );
            assert_luma_padding(serial_dst.as_frame(), WIDTH, height, 0xA5);
            assert_luma_padding(parallel_dst.as_frame(), WIDTH, height, 0xA5);
            assert!(serial.scratch_capacity_bytes() >= WIDTH * 3);
            assert!(serial.scratch_capacity_bytes() < pixels);
            assert!(parallel.scratch_capacity_bytes() >= pixels);

            assert_yuyv_gradient_metrics(
                serial.metrics(),
                CvParallelismKind::Serial,
                1,
                WIDTH * 3,
                expected_yuyv_gradient_backend_retained(WIDTH),
                pixels,
            );
            // Under Rayon the YUYV luma is decoded into the op-owned plane
            // and the native gradient rows write the output.
            assert_yuyv_gradient_metrics(
                parallel.metrics(),
                CvParallelismKind::Rayon,
                2,
                pixels,
                expected_sobel_backend(WIDTH),
                pixels,
            );
        }
    }
}

#[cfg(feature = "rayon")]
fn assert_yuyv_gradient_metrics(
    metrics: &eidos_core::CvOperationMetrics,
    parallelism: CvParallelismKind,
    workers: u16,
    minimum_scratch: usize,
    backend: CvBackendKind,
    pixels: usize,
) {
    let pixels = pixels as u64;
    assert_eq!(metrics.selected_path, CvPathKind::DerivedLuma);
    assert_eq!(metrics.selected_backend, backend);
    assert_eq!(metrics.selected_parallelism, parallelism);
    assert_eq!(metrics.worker_threads, workers);
    assert_eq!(metrics.counters.input_pixels_read, pixels);
    assert_eq!(metrics.counters.output_pixels_written, pixels);
    assert_eq!(metrics.counters.input_bytes_read, pixels * 2);
    assert_eq!(metrics.counters.output_bytes_written, pixels);
    assert!(metrics.counters.scratch_high_water_bytes >= minimum_scratch);
}

fn expected_yuyv_gradient_backend(kernel: EdgeKernel, width: usize) -> CvBackendKind {
    if edge_vector_route(kernel) {
        expected_edge_vector_backend(width)
    } else {
        expected_yuyv_gradient_backend_retained(width)
    }
}

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
fn expected_yuyv_gradient_backend_retained(width: usize) -> CvBackendKind {
    if width >= 18 {
        eidos_frame::NEON_BACKEND
    } else {
        CvBackendKind::ScalarSpecialized
    }
}

#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
fn expected_yuyv_gradient_backend_retained(width: usize) -> CvBackendKind {
    if width >= 10 && eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        CvBackendKind::X86Sse2
    } else {
        CvBackendKind::ScalarSpecialized
    }
}

#[cfg(all(
    feature = "simd",
    not(any(
        all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    ))
))]
fn expected_yuyv_gradient_backend_retained(width: usize) -> CvBackendKind {
    if width >= 18 && eidos_frame::row_kernels::simd::gradient_is_preferred() {
        CvBackendKind::PortableSimd
    } else {
        CvBackendKind::ScalarSpecialized
    }
}

#[cfg(not(any(
    feature = "simd",
    all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ),
    all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
)))]
fn expected_yuyv_gradient_backend_retained(_width: usize) -> CvBackendKind {
    CvBackendKind::ScalarSpecialized
}

#[test]
fn convolution_applies_static_kernel_to_luma_rows() {
    static SHARPEN: [i16; 9] = [0, -1, 0, -1, 5, -1, 0, -1, 0];
    let src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("src");
    let mut dst = luma_dst(3, 1, 0);

    let mut op = ConvolveLuma::new(ConvolutionConfig {
        kernel: &SHARPEN,
        width: 3,
        height: 3,
        divisor: 1,
        offset: 0,
        border: BorderMode::Clamp,
        normalization: KernelNormalization::None,
    });
    op.apply(FrameToFrameArgs {
        src: (&src).into(),
        dst: &mut dst,
    })
    .expect("convolve");
    assert_eq!(op.retained_capacity_bytes(), op.scratch_capacity_bytes());

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..3], &[0, 1, 3]);
}

#[test]
fn f32_convolution_plan_applies_owned_kernel_anchor_and_border() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[10, 20, 40]));
    let mut dst = luma_dst(3, 1, 1);
    let plan = F32KernelPlan::new(F32KernelConfig {
        kernel: vec![1.0, 1.0, 1.0],
        width: 3,
        height: 1,
        anchor_x: 1,
        anchor_y: 0,
        scale: 1.0 / 3.0,
        offset: 0.0,
        border: BorderMode::Clamp,
    })
    .expect("plan");

    let mut op = ConvolveLumaF32::new(plan);
    op.apply(FrameToFrameArgs {
        src: (&src).into(),
        dst: &mut dst,
    })
    .expect("f32 convolve");
    assert_eq!(op.retained_capacity_bytes(), op.scratch_capacity_bytes());

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..3], &[13, 23, 33]);
    assert_eq!(&plane.data()[3..4], &[0xA5]);
}

#[test]
fn laplacian_edge_config_writes_edges() {
    let src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("src");
    let mut dst = edge_dst(3, 1, 0);

    EdgeLuma::new(EdgeConfig::laplacian())
        .apply(EdgeArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .expect("laplacian");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..3], &[1, 0, 1]);
}

#[test]
fn laplacian_clamp_matches_luma_oracle_for_every_declared_source_layout() {
    const WIDTH: usize = 38;
    const HEIGHT: usize = 10;
    for (index, format) in [
        FixtureFormat::R8,
        FixtureFormat::Grey,
        FixtureFormat::Nv12,
        FixtureFormat::Yuyv,
        FixtureFormat::Rgb3,
        FixtureFormat::Rgb3FourCc,
        FixtureFormat::Bgr3,
        FixtureFormat::Bg24,
        FixtureFormat::Rgba,
        FixtureFormat::Bgra,
    ]
    .into_iter()
    .enumerate()
    {
        let src = FrameFixture::new(FixtureSize {
            width: WIDTH as u32,
            height: HEIGHT as u32,
        })
        .format(format)
        .stride_padding(7)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0x1A_91_AC_u32.wrapping_add(index as u32),
            low: 0,
            high: 255,
        })
        .build()
        .expect("Laplacian source");
        let luma = materialized_luma_bytes(&src);
        let expected = edge_kernel_oracle(&luma, WIDTH, HEIGHT, EdgeKernel::Laplacian);
        let mut op = EdgeLuma::new(EdgeConfig::laplacian());

        for output_format in [FixtureFormat::R8, FixtureFormat::Grey] {
            let mut dst = EdgeFrame::from_frame_unchecked(
                FrameFixture::new(FixtureSize {
                    width: WIDTH as u32,
                    height: HEIGHT as u32,
                })
                .format(output_format)
                .stride_padding(11)
                .build()
                .expect("Laplacian destination"),
            );

            op.apply(EdgeArgs {
                src: (&src).into(),
                dst: &mut dst,
            })
            .expect("Laplacian edge");
            let retained_after_first = op.retained_capacity_bytes();
            op.apply(EdgeArgs {
                src: (&src).into(),
                dst: &mut dst,
            })
            .expect("reused Laplacian edge");

            assert_eq!(
                visible_luma_bytes(dst.as_frame(), WIDTH, HEIGHT),
                expected,
                "Laplacian source {format:?}, output {output_format:?}"
            );
            assert_luma_padding(dst.as_frame(), WIDTH, HEIGHT, 0xA5);
            assert_eq!(op.retained_capacity_bytes(), retained_after_first);
            if matches!(
                format,
                FixtureFormat::Rgb3
                    | FixtureFormat::Rgb3FourCc
                    | FixtureFormat::Bgr3
                    | FixtureFormat::Bg24
                    | FixtureFormat::Rgba
                    | FixtureFormat::Bgra
            ) && !edge_vector_route(EdgeKernel::Laplacian)
            {
                assert!(op.scratch_capacity_bytes() >= WIDTH * 3);
            }
        }
    }
}

#[test]
fn laplacian_clamp_handles_tiny_shapes_and_tail_widths_without_touching_padding() {
    let mut op = EdgeLuma::new(EdgeConfig::laplacian());
    for height in [1usize, 2, 5] {
        for width in [1usize, 2, 3, 4, 9, 18, 37] {
            let src = FrameFixture::new(FixtureSize {
                width: width as u32,
                height: height as u32,
            })
            .format(FixtureFormat::R8)
            .stride_padding(5)
            .pattern(FixturePattern::DeterministicNoise {
                seed: 0x71_11_00_u32.wrapping_add((height * 41 + width) as u32),
                low: 0,
                high: 255,
            })
            .build()
            .expect("tiny Laplacian source");
            let luma = materialized_luma_bytes(&src);
            let expected = edge_kernel_oracle(&luma, width, height, EdgeKernel::Laplacian);
            let mut dst = edge_dst(width as u32, height as u32, 13);

            op.apply(EdgeArgs {
                src: (&src).into(),
                dst: &mut dst,
            })
            .expect("tiny Laplacian edge");

            assert_eq!(
                visible_luma_bytes(dst.as_frame(), width, height),
                expected,
                "Laplacian {width}x{height}"
            );
            assert_luma_padding(dst.as_frame(), width, height, 0xA5);
        }
    }
}

#[test]
fn roberts_edge_config_writes_diagonal_gradient() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 0 {
                row.data().copy_from_slice(&[10, 20]);
            } else {
                row.data().copy_from_slice(&[30, 60]);
            }
        });
    let mut dst = edge_dst(2, 2, 1);

    EdgeLuma::new(EdgeConfig::roberts())
        .apply(EdgeArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .expect("roberts");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..2], &[60, 80]);
    assert_eq!(&plane.data()[2..3], &[0xA5]);
}

#[test]
fn roberts_clamp_matches_luma_oracle_for_every_declared_source_layout() {
    const WIDTH: usize = 38;
    const HEIGHT: usize = 10;
    for (index, format) in [
        FixtureFormat::R8,
        FixtureFormat::Grey,
        FixtureFormat::Nv12,
        FixtureFormat::Yuyv,
        FixtureFormat::Rgb3,
        FixtureFormat::Rgb3FourCc,
        FixtureFormat::Bgr3,
        FixtureFormat::Bg24,
        FixtureFormat::Rgba,
        FixtureFormat::Bgra,
    ]
    .into_iter()
    .enumerate()
    {
        let src = FrameFixture::new(FixtureSize {
            width: WIDTH as u32,
            height: HEIGHT as u32,
        })
        .format(format)
        .stride_padding(7)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0xA0_B3_47_u32.wrapping_add(index as u32),
            low: 0,
            high: 255,
        })
        .build()
        .expect("Roberts source");
        let luma = materialized_luma_bytes(&src);
        let expected = edge_kernel_oracle(&luma, WIDTH, HEIGHT, EdgeKernel::Roberts);
        for output_format in [FixtureFormat::R8, FixtureFormat::Grey] {
            let mut dst = EdgeFrame::from_frame_unchecked(
                FrameFixture::new(FixtureSize {
                    width: WIDTH as u32,
                    height: HEIGHT as u32,
                })
                .format(output_format)
                .stride_padding(11)
                .build()
                .expect("Roberts destination"),
            );
            let mut op = EdgeLuma::new(EdgeConfig::roberts());

            op.apply(EdgeArgs {
                src: (&src).into(),
                dst: &mut dst,
            })
            .expect("Roberts edge");

            assert_eq!(
                visible_luma_bytes(dst.as_frame(), WIDTH, HEIGHT),
                expected,
                "Roberts source {format:?}, output {output_format:?}"
            );
            assert_luma_padding(dst.as_frame(), WIDTH, HEIGHT, 0xA5);
            if matches!(
                format,
                FixtureFormat::Rgb3
                    | FixtureFormat::Rgb3FourCc
                    | FixtureFormat::Bgr3
                    | FixtureFormat::Bg24
                    | FixtureFormat::Rgba
                    | FixtureFormat::Bgra
            ) {
                assert!(op.scratch_capacity_bytes() >= WIDTH * 2);
            }
        }
    }
}

#[test]
fn named_edge_kernels_match_full_frame_oracles() {
    let source = [
        3, 17, 29, 43, 61, 71, 83, 97, 109, 127, 139, 149, 163, 181, 193, 211, 223, 227, 239, 251,
    ];
    let src = luma_src(5, 4, 2, &source);

    for config in [
        EdgeConfig::sobel(),
        EdgeConfig::scharr(),
        EdgeConfig::prewitt(),
        EdgeConfig::laplacian(),
        EdgeConfig::roberts(),
    ] {
        let mut dst = edge_dst(5, 4, 3);
        EdgeLuma::new(config)
            .apply(EdgeArgs {
                src: (&src).into(),
                dst: &mut dst,
            })
            .expect("edge luma");

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), 5, 4),
            edge_kernel_oracle(&source, 5, 4, config.kernel),
            "kernel {:?}",
            config.kernel
        );
    }
}

#[test]
fn named_edge_kernels_match_one_column_oracles_without_touching_padding() {
    let source = [9, 80, 12, 200, 33];
    let src = luma_src(1, 5, 2, &source);

    for config in [
        EdgeConfig::sobel(),
        EdgeConfig::scharr(),
        EdgeConfig::prewitt(),
        EdgeConfig::laplacian(),
        EdgeConfig::roberts(),
    ] {
        let mut dst = edge_dst(1, 5, 3);
        EdgeLuma::new(config)
            .apply(EdgeArgs {
                src: (&src).into(),
                dst: &mut dst,
            })
            .expect("one-column edge luma");

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), 1, 5),
            edge_kernel_oracle(&source, 1, 5, config.kernel),
            "kernel {:?}",
            config.kernel
        );

        let plane = dst.as_frame().planes().pop().expect("dst plane");
        let stride = plane.stride();
        for y in 0..5 {
            assert_eq!(
                &plane.data()[y * stride + 1..y * stride + stride],
                &[0xA5; 3],
                "kernel {:?} row {y} padding",
                config.kernel
            );
        }
    }
}

#[test]
fn dog_log_and_non_max_suppression_write_edge_primitives() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 5,
        height: 1,
    })
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[0, 0, 255, 0, 0]));
    let mut dog = luma_dst(5, 1, 0);
    let mut log = edge_dst(5, 1, 0);

    DifferenceOfGaussians::new(DifferenceOfGaussiansConfig {
        small_radius: 0,
        large_radius: 1,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: (&src).into(),
        dst: &mut dog,
    })
    .expect("dog");
    LaplacianOfGaussian::new(LaplacianOfGaussianConfig {
        radius: 1,
        border: BorderMode::Clamp,
    })
    .apply(EdgeArgs {
        src: (&src).into(),
        dst: &mut log,
    })
    .expect("log");

    assert!(
        dog.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data()[2]
            > 0
    );
    assert!(
        log.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data()[2]
            > 0
    );

    let mut magnitude = edge_dst(5, 1, 0);
    magnitude
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("mag rows")
        .for_each_row_mut(|_, mut row| row.data().copy_from_slice(&[0, 20, 50, 20, 0]));
    let mut orientation = luma_dst(5, 1, 0);
    orientation
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("ori rows")
        .for_each_row_mut(|_, mut row| row.data().fill(0));
    let mut nms = edge_dst(5, 1, 0);

    NonMaxSuppression::new(NonMaxSuppressionConfig { threshold: 10 })
        .apply(EdgeToEdgeArgs {
            magnitude: &magnitude,
            orientation: &orientation,
            dst: &mut nms,
        })
        .expect("nms");

    assert_eq!(
        nms.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[0, 0, 50, 0, 0]
    );
}

#[test]
fn dog_metrics_report_path_io_scratch_and_stage_breakdown() {
    let src = luma_src(5, 1, 0, &[0, 0, 255, 0, 0]);
    let mut dst = luma_dst(5, 1, 0);
    let mut dog = DifferenceOfGaussians::new(DifferenceOfGaussiansConfig {
        small_radius: 0,
        large_radius: 1,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Detailed);

    dog.apply(FrameToFrameArgs {
        src: (&src).into(),
        dst: &mut dst,
    })
    .expect("dog");

    let metrics = dog.metrics();
    assert_eq!(
        metrics.operation_id,
        eidos_core::CvOperationId::FilterDifferenceOfGaussians
    );
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.input_format, Some(FourCc::R8));
    assert_eq!(metrics.output_format, Some(FourCc::R8));
    assert_eq!(metrics.counters.input_pixels_read, 5);
    assert_eq!(metrics.counters.output_pixels_written, 5);
    assert_eq!(metrics.counters.input_bytes_read, 5);
    assert_eq!(metrics.counters.output_bytes_written, 5);
    assert_eq!(
        metrics.counters.scratch_high_water_bytes,
        dog.scratch_capacity_bytes()
    );
    assert_eq!(dog.retained_capacity_bytes(), dog.scratch_capacity_bytes());
    assert_eq!(metrics.events[0].kind, CvEventKind::SelectedNativePath);
    assert_eq!(
        metrics
            .stage_timings
            .iter()
            .map(|stage| stage.stage_id)
            .collect::<Vec<_>>(),
        vec![1, 2, 3, 4, 5]
    );
}

#[test]
fn dog_rejects_derived_luma_when_native_path_required() {
    let src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("src");
    let mut dst = luma_dst(2, 1, 0);
    let mut dog = DifferenceOfGaussians::new(DifferenceOfGaussiansConfig {
        small_radius: 0,
        large_radius: 1,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Summary)
    .with_path_policy(CvPathPolicy::RequireNative);

    assert!(matches!(
        dog.apply(FrameToFrameArgs {
            src: (&src).into(),
            dst: &mut dst,
        }),
        Err(EidosError::OperationFailed { .. })
    ));
    assert_eq!(dog.metrics().selected_path, CvPathKind::Unsupported);
    assert_eq!(dog.metrics().counters.fallback_paths, 1);
    assert_eq!(
        dog.metrics().events[0].kind,
        CvEventKind::PathRejectedByPolicy
    );
}

#[test]
fn log_metrics_report_path_io_scratch_and_stage_breakdown() {
    let src = luma_src(5, 1, 0, &[0, 0, 255, 0, 0]);
    let mut dst = edge_dst(5, 1, 0);
    let mut log = LaplacianOfGaussian::new(LaplacianOfGaussianConfig {
        radius: 2,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Detailed);

    log.apply(EdgeArgs {
        src: (&src).into(),
        dst: &mut dst,
    })
    .expect("log");

    let metrics = log.metrics();
    assert_eq!(
        metrics.operation_id,
        eidos_core::CvOperationId::FilterLaplacianOfGaussian
    );
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.input_format, Some(FourCc::R8));
    assert_eq!(metrics.output_format, Some(FourCc::R8));
    assert_eq!(metrics.counters.input_pixels_read, 5);
    assert_eq!(metrics.counters.output_pixels_written, 5);
    assert_eq!(metrics.counters.input_bytes_read, 5);
    assert_eq!(metrics.counters.output_bytes_written, 5);
    assert_eq!(
        metrics.counters.scratch_high_water_bytes,
        log.scratch_capacity_bytes()
    );
    assert_eq!(log.retained_capacity_bytes(), log.scratch_capacity_bytes());
    assert_eq!(metrics.events[0].kind, CvEventKind::SelectedNativePath);
    assert_eq!(
        metrics
            .stage_timings
            .iter()
            .map(|stage| stage.stage_id)
            .collect::<Vec<_>>(),
        vec![1, 2, 3]
    );
}

#[test]
fn log_rejects_derived_luma_when_native_path_required() {
    let src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("src");
    let mut dst = edge_dst(2, 1, 0);
    let mut log = LaplacianOfGaussian::new(LaplacianOfGaussianConfig {
        radius: 1,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Summary)
    .with_path_policy(CvPathPolicy::RequireNative);

    assert!(matches!(
        log.apply(EdgeArgs {
            src: (&src).into(),
            dst: &mut dst,
        }),
        Err(EidosError::OperationFailed { .. })
    ));
    assert_eq!(log.metrics().selected_path, CvPathKind::Unsupported);
    assert_eq!(log.metrics().counters.fallback_paths, 1);
    assert_eq!(
        log.metrics().events[0].kind,
        CvEventKind::PathRejectedByPolicy
    );
}

#[cfg(feature = "rayon")]
#[test]
fn dog_and_log_match_between_serial_and_rayon_for_native_and_derived_luma() {
    const WIDTH: usize = 258;
    const HEIGHT: usize = 520;
    let serial_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .expect("serial pool");
    let parallel_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("parallel pool");

    for format in [
        FixtureFormat::R8,
        FixtureFormat::Grey,
        FixtureFormat::Nv12,
        FixtureFormat::Yuyv,
    ] {
        let src = FrameFixture::new(FixtureSize {
            width: WIDTH as u32,
            height: HEIGHT as u32,
        })
        .format(format)
        .stride_padding(7)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0xD06_2026,
            low: 0,
            high: 255,
        })
        .build()
        .expect("Gaussian edge source");
        let expected_input_bytes = if format == FixtureFormat::Yuyv {
            (WIDTH * HEIGHT * 2) as u64
        } else {
            (WIDTH * HEIGHT) as u64
        };

        let mut serial_dst = luma_dst(WIDTH as u32, HEIGHT as u32, 13);
        let mut parallel_dst = luma_dst(WIDTH as u32, HEIGHT as u32, 13);
        let mut serial = DifferenceOfGaussians::new(DifferenceOfGaussiansConfig {
            small_radius: 1,
            large_radius: 2,
            border: BorderMode::Clamp,
        })
        .with_metrics_level(CvMetricsLevel::Summary);
        let mut parallel = DifferenceOfGaussians::new(DifferenceOfGaussiansConfig {
            small_radius: 1,
            large_radius: 2,
            border: BorderMode::Clamp,
        })
        .with_metrics_level(CvMetricsLevel::Summary);
        serial_pool
            .install(|| {
                serial.apply(FrameToFrameArgs {
                    src: (&src).into(),
                    dst: &mut serial_dst,
                })
            })
            .expect("serial DoG");
        parallel_pool
            .install(|| {
                parallel.apply(FrameToFrameArgs {
                    src: (&src).into(),
                    dst: &mut parallel_dst,
                })
            })
            .expect("parallel DoG");
        assert_eq!(
            visible_luma_bytes(serial_dst.as_frame(), WIDTH, HEIGHT),
            visible_luma_bytes(parallel_dst.as_frame(), WIDTH, HEIGHT),
            "DoG format {format:?}"
        );
        let kind = luma_source(&src, LumaPolicy::PreferNative)
            .expect("luma source")
            .kind();
        assert_gaussian_edge_parallel_metrics(
            serial.metrics(),
            parallel.metrics(),
            planned_in(
                &parallel_pool,
                crate::edges::dog_work_hint(kind),
                WIDTH,
                HEIGHT,
            ),
            expected_input_bytes,
            // Full intermediate planes.
            258 * 520,
        );
        assert_luma_padding(parallel_dst.as_frame(), WIDTH, HEIGHT, 0xA5);

        let mut serial_dst = edge_dst(WIDTH as u32, HEIGHT as u32, 13);
        let mut parallel_dst = edge_dst(WIDTH as u32, HEIGHT as u32, 13);
        let mut serial = LaplacianOfGaussian::new(LaplacianOfGaussianConfig {
            radius: 1,
            border: BorderMode::Clamp,
        })
        .with_metrics_level(CvMetricsLevel::Summary);
        let mut parallel = LaplacianOfGaussian::new(LaplacianOfGaussianConfig {
            radius: 1,
            border: BorderMode::Clamp,
        })
        .with_metrics_level(CvMetricsLevel::Summary);
        serial_pool
            .install(|| {
                serial.apply(EdgeArgs {
                    src: (&src).into(),
                    dst: &mut serial_dst,
                })
            })
            .expect("serial LoG");
        parallel_pool
            .install(|| {
                parallel.apply(EdgeArgs {
                    src: (&src).into(),
                    dst: &mut parallel_dst,
                })
            })
            .expect("parallel LoG");
        assert_eq!(
            visible_luma_bytes(serial_dst.as_frame(), WIDTH, HEIGHT),
            visible_luma_bytes(parallel_dst.as_frame(), WIDTH, HEIGHT),
            "LoG format {format:?}"
        );
        assert_gaussian_edge_parallel_metrics(
            serial.metrics(),
            parallel.metrics(),
            planned_in(
                &parallel_pool,
                eidos_frame::row_execution::RowExecutionWorkHint::Balanced,
                WIDTH,
                HEIGHT,
            ),
            expected_input_bytes,
            // Per-worker rings of three blurred rows.
            258 * 3,
        );
        assert_luma_padding(parallel_dst.as_frame(), WIDTH, HEIGHT, 0xA5);
    }
}

#[cfg(feature = "rayon")]
fn assert_gaussian_edge_parallel_metrics(
    serial: &eidos_core::CvOperationMetrics,
    parallel: &eidos_core::CvOperationMetrics,
    planned: CvParallelismKind,
    expected_input_bytes: u64,
    min_scratch_bytes: usize,
) {
    let pixels = 258u64 * 520;
    assert_eq!(serial.selected_parallelism, CvParallelismKind::Serial);
    assert_eq!(serial.worker_threads, 1);
    assert_eq!(parallel.selected_parallelism, planned);
    assert_eq!(parallel.counters.input_pixels_read, pixels);
    assert_eq!(parallel.counters.output_pixels_written, pixels);
    assert_eq!(parallel.counters.input_bytes_read, expected_input_bytes);
    assert_eq!(parallel.counters.output_bytes_written, pixels);
    if planned == CvParallelismKind::Rayon {
        assert_eq!(parallel.worker_threads, 2);
        // The Rayon rows take the serial rows' route.
        assert_eq!(parallel.selected_backend, serial.selected_backend);
        assert!(parallel.counters.scratch_high_water_bytes >= min_scratch_bytes);
    }
}

#[test]
fn edge_vector_route_matches_oracle_across_widths_and_workers() {
    crate::accel::conform_all(
        &[
            ("eidos.filter.edge_luma", daedalus_accel::Backend::Neon32),
            ("eidos.filter.edge_luma", daedalus_accel::Backend::Rvv),
            ("eidos.filter.edge_luma", daedalus_accel::Backend::Neon64),
            ("eidos.filter.edge_luma", daedalus_accel::Backend::X86Avx2),
            ("eidos.filter.edge_luma", daedalus_accel::Backend::X86Sse2),
            ("eidos.filter.sobel_edges", daedalus_accel::Backend::Neon32),
            ("eidos.filter.sobel_edges", daedalus_accel::Backend::Rvv),
            ("eidos.filter.sobel_edges", daedalus_accel::Backend::Neon64),
            ("eidos.filter.sobel_edges", daedalus_accel::Backend::X86Avx2),
            ("eidos.filter.sobel_edges", daedalus_accel::Backend::X86Sse2),
            (
                "eidos.filter.prewitt_edges",
                daedalus_accel::Backend::Neon32,
            ),
            ("eidos.filter.prewitt_edges", daedalus_accel::Backend::Rvv),
            (
                "eidos.filter.prewitt_edges",
                daedalus_accel::Backend::Neon64,
            ),
            (
                "eidos.filter.prewitt_edges",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.filter.prewitt_edges",
                daedalus_accel::Backend::X86Sse2,
            ),
            ("eidos.filter.scharr_edges", daedalus_accel::Backend::Neon32),
            ("eidos.filter.scharr_edges", daedalus_accel::Backend::Rvv),
            ("eidos.filter.scharr_edges", daedalus_accel::Backend::Neon64),
            (
                "eidos.filter.scharr_edges",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.filter.scharr_edges",
                daedalus_accel::Backend::X86Sse2,
            ),
            (
                "eidos.filter.compute_gradient",
                daedalus_accel::Backend::Neon32,
            ),
            (
                "eidos.filter.compute_gradient",
                daedalus_accel::Backend::Rvv,
            ),
            (
                "eidos.filter.compute_gradient",
                daedalus_accel::Backend::Neon64,
            ),
            (
                "eidos.filter.compute_gradient",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.filter.compute_gradient",
                daedalus_accel::Backend::X86Sse2,
            ),
            ("eidos.filter.canny", daedalus_accel::Backend::Neon32),
            ("eidos.filter.canny", daedalus_accel::Backend::Rvv),
            ("eidos.filter.canny", daedalus_accel::Backend::Neon64),
            ("eidos.filter.canny", daedalus_accel::Backend::X86Avx2),
            ("eidos.filter.canny", daedalus_accel::Backend::X86Sse2),
        ],
        || {
            let formats = [
                FixtureFormat::R8,
                FixtureFormat::Nv12,
                FixtureFormat::Yuyv,
                FixtureFormat::Rgb3,
                FixtureFormat::Bgra,
            ];
            let sizes = (1..=70u32)
                .map(|width| (width, 1 + width % 4))
                .chain([(130, 5), (1036, 3)]);
            for (width, height) in sizes {
                for (format_index, format) in formats.into_iter().enumerate() {
                    let even = width % 2 == 0 && height % 2 == 0;
                    if (format == FixtureFormat::Nv12 && !even)
                        || (format == FixtureFormat::Yuyv && width % 2 == 1)
                    {
                        continue;
                    }
                    for pattern in [
                        FixturePattern::DeterministicNoise {
                            seed: 0xED6E_0000 ^ width << 3 ^ height ^ format_index as u32,
                            low: 0,
                            high: 255,
                        },
                        FixturePattern::Solid(255),
                    ] {
                        let src = FrameFixture::new(FixtureSize { width, height })
                            .format(format)
                            .stride_padding(3)
                            .pattern(pattern)
                            .build()
                            .expect("edge source");
                        let luma = materialized_luma_bytes(&src);
                        for config in [
                            EdgeConfig::sobel(),
                            EdgeConfig::prewitt(),
                            EdgeConfig::scharr(),
                            EdgeConfig::laplacian(),
                        ] {
                            let mut dst = edge_dst(width, height, 5);
                            let mut op =
                                EdgeLuma::new(config).with_metrics_level(CvMetricsLevel::Summary);
                            op.apply(EdgeArgs {
                                src: (&src).into(),
                                dst: &mut dst,
                            })
                            .expect("edge");
                            assert_eq!(
                                visible_luma_bytes(dst.as_frame(), width as usize, height as usize),
                                edge_kernel_oracle(
                                    &luma,
                                    width as usize,
                                    height as usize,
                                    config.kernel
                                ),
                                "{:?} {format:?} {width}x{height}",
                                config.kernel
                            );
                            assert_luma_padding(
                                dst.as_frame(),
                                width as usize,
                                height as usize,
                                0xA5,
                            );
                            if edge_vector_route(config.kernel) {
                                assert_eq!(
                                    op.metrics().selected_backend,
                                    expected_edge_vector_backend(width as usize),
                                    "{:?} {format:?} {width}x{height} backend",
                                    config.kernel
                                );
                            }
                        }
                    }
                }
            }

            #[cfg(feature = "rayon")]
            {
                const WIDTH: usize = 258;
                const HEIGHT: usize = 520;
                let pool = rayon::ThreadPoolBuilder::new()
                    .num_threads(2)
                    .build()
                    .expect("parallel pool");
                for format in [FixtureFormat::R8, FixtureFormat::Yuyv, FixtureFormat::Rgb3] {
                    let src = FrameFixture::new(FixtureSize {
                        width: WIDTH as u32,
                        height: HEIGHT as u32,
                    })
                    .format(format)
                    .pattern(FixturePattern::DeterministicNoise {
                        seed: 0xED6E_2000 + format as u32,
                        low: 0,
                        high: 255,
                    })
                    .build()
                    .expect("parallel edge source");
                    let luma = materialized_luma_bytes(&src);
                    for config in [EdgeConfig::sobel(), EdgeConfig::laplacian()] {
                        if !edge_vector_route(config.kernel) {
                            continue;
                        }
                        let mut dst = edge_dst(WIDTH as u32, HEIGHT as u32, 5);
                        let mut op =
                            EdgeLuma::new(config).with_metrics_level(CvMetricsLevel::Summary);
                        pool.install(|| {
                            op.apply(EdgeArgs {
                                src: (&src).into(),
                                dst: &mut dst,
                            })
                        })
                        .expect("parallel edge");
                        assert_eq!(
                            visible_luma_bytes(dst.as_frame(), WIDTH, HEIGHT),
                            edge_kernel_oracle(&luma, WIDTH, HEIGHT, config.kernel)
                        );
                        let metrics = op.metrics();
                        assert_eq!(metrics.selected_parallelism, CvParallelismKind::Rayon);
                        assert_eq!(metrics.worker_threads, 2);
                        assert_eq!(
                            metrics.selected_backend,
                            expected_edge_vector_backend(WIDTH)
                        );
                    }
                }
            }
        },
    );
}

/// The serial radius-1 clamp LoG against a blur-then-Laplacian oracle over
/// every format family, the register tails and edge values.
#[test]
fn log_radius1_rows_match_oracle_across_formats_and_widths() {
    crate::accel::conform_all(
        &[
            (
                "eidos.filter.laplacian_of_gaussian",
                daedalus_accel::Backend::Neon32,
            ),
            (
                "eidos.filter.laplacian_of_gaussian",
                daedalus_accel::Backend::Rvv,
            ),
            (
                "eidos.filter.laplacian_of_gaussian",
                daedalus_accel::Backend::Neon64,
            ),
            (
                "eidos.filter.laplacian_of_gaussian",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.filter.laplacian_of_gaussian",
                daedalus_accel::Backend::X86Sse2,
            ),
        ],
        || {
            let formats = [
                FixtureFormat::R8,
                FixtureFormat::Nv12,
                FixtureFormat::Yuyv,
                FixtureFormat::Rgb3,
                FixtureFormat::Bgr3,
                FixtureFormat::Rgba,
                FixtureFormat::Bgra,
            ];
            let sizes = (0..=70u32).map(|width| (width, 1 + width % 5)).chain([
                (130, 5),
                (1036, 3),
                (1920, 2),
            ]);
            for (width, height) in sizes {
                for (format_index, format) in formats.into_iter().enumerate() {
                    if (format == FixtureFormat::Nv12 && (width % 2 == 1 || height % 2 == 1))
                        || (format == FixtureFormat::Yuyv && width % 2 == 1)
                        || width == 0
                    {
                        continue;
                    }
                    for pattern in [
                        FixturePattern::DeterministicNoise {
                            seed: 0x1060_0000 ^ width << 3 ^ height ^ format_index as u32,
                            low: 0,
                            high: 255,
                        },
                        FixturePattern::Solid(255),
                        FixturePattern::Zero,
                    ] {
                        let src = FrameFixture::new(FixtureSize { width, height })
                            .format(format)
                            .stride_padding(3)
                            .pattern(pattern)
                            .build()
                            .expect("LoG source");
                        let (w, h) = (width as usize, height as usize);
                        let luma = materialized_luma_bytes(&src);
                        let mut blurred = vec![0u8; w * h];
                        for y in 0..h {
                            for x in 0..w {
                                let mut sum = 8u32;
                                for (dy, wy) in [(-1isize, 1u32), (0, 2), (1, 1)] {
                                    for (dx, wx) in [(-1isize, 1u32), (0, 2), (1, 1)] {
                                        let yy =
                                            (y as isize + dy).clamp(0, h as isize - 1) as usize;
                                        let xx =
                                            (x as isize + dx).clamp(0, w as isize - 1) as usize;
                                        sum += wy * wx * u32::from(luma[yy * w + xx]);
                                    }
                                }
                                blurred[y * w + x] = (sum / 16).min(255) as u8;
                            }
                        }
                        let expected = edge_kernel_oracle(&blurred, w, h, EdgeKernel::Laplacian);
                        let mut dst = edge_dst(width, height, 5);
                        LaplacianOfGaussian::new(LaplacianOfGaussianConfig {
                            radius: 1,
                            border: BorderMode::Clamp,
                        })
                        .apply(EdgeArgs {
                            src: (&src).into(),
                            dst: &mut dst,
                        })
                        .expect("LoG");
                        assert_eq!(
                            visible_luma_bytes(dst.as_frame(), w, h),
                            expected,
                            "{format:?} {width}x{height} {pattern:?}"
                        );
                        assert_luma_padding(dst.as_frame(), w, h, 0xA5);
                    }
                }
            }
        },
    );
}
