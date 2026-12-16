use super::*;

#[test]
fn warp_and_remap_facades_report_native_scalar_execution_and_supported_paths() {
    let src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("src");
    let mut affine_dst = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .build()
    .expect("affine dst");
    let mut warper = FrameWarper::new().with_metrics_level(CvMetricsLevel::Summary);

    warper
        .warp_affine(WarpAffineArgs {
            src: (&src).into(),
            dst: &mut affine_dst,
            dst_to_src: AffineTransform::new([[1.0, 0.125, 0.0], [0.25, 1.0, 0.0]]),
            interpolation: Interpolation::Nearest,
            border: BorderMode::Reflect101,
        })
        .expect("affine warp");

    assert_eq!(warper.operation_id(), CvOperationId::GeometryFrameWarper);
    assert_eq!(warper.metrics().selected_path, CvPathKind::Native);
    assert_eq!(
        warper.metrics().selected_backend,
        CvBackendKind::ScalarSpecialized
    );
    assert_eq!(
        warper.metrics().selected_parallelism,
        CvParallelismKind::Serial
    );
    assert_eq!(warper.metrics().worker_threads, 1);
    assert_eq!(warper.metrics().counters.input_pixels_read, 12);
    assert_eq!(warper.metrics().counters.output_pixels_written, 12);
    assert!(cv_path_declaration(FrameWarper::supported_paths(), FourCc::R8, FourCc::R8).is_some());
    assert!(
        cv_path_declaration(FrameWarper::supported_paths(), FourCc::BGRA, FourCc::BGRA).is_some()
    );

    let mut perspective_dst = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .build()
    .expect("perspective dst");
    warper
        .warp_perspective(WarpPerspectiveArgs {
            src: (&src).into(),
            dst: &mut perspective_dst,
            dst_to_src: PerspectiveTransform::new([
                [1.0, 0.0, 0.25],
                [0.0, 1.0, 0.125],
                [0.025, 0.0, 1.0],
            ]),
            interpolation: Interpolation::Linear,
            border: BorderMode::Clamp,
        })
        .expect("perspective warp");
    assert_eq!(warper.metrics().selected_path, CvPathKind::Native);
    // This transform is not exact in 16.16 fixed point, so its rows are
    // general closures, which sample on the lanes only where every row does.
    assert_eq!(
        warper.metrics().selected_backend,
        if crate::warp::linear_lanes().all {
            super::vector_routes::vector_backend()
        } else {
            CvBackendKind::ScalarSpecialized
        }
    );
    assert_eq!(
        warper.metrics().selected_parallelism,
        CvParallelismKind::Serial
    );

    let map = (0..3)
        .flat_map(|y| {
            (0..4).map(move |x| PointF {
                x: (3 - x) as f32,
                y: y as f32,
            })
        })
        .collect::<Vec<_>>();
    let mut remap_dst = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .build()
    .expect("remap dst");
    let mut remapper = Remapper::new().with_metrics_level(CvMetricsLevel::Summary);
    remapper
        .apply(RemapArgs {
            src: (&src).into(),
            dst: &mut remap_dst,
            map: &map,
            interpolation: Interpolation::Nearest,
            border: BorderMode::Clamp,
        })
        .expect("remap");
    assert_eq!(remapper.operation_id(), CvOperationId::GeometryRemapper);
    assert_eq!(remapper.metrics().selected_path, CvPathKind::Native);
    // Dense nearest maps round on the lanes where float rows do.
    assert_eq!(
        remapper.metrics().selected_backend,
        if crate::warp::nearest_float_lanes() {
            super::vector_routes::vector_backend()
        } else {
            CvBackendKind::ScalarSpecialized
        }
    );
    assert_eq!(
        remapper.metrics().selected_parallelism,
        CvParallelismKind::Serial
    );
    assert!(cv_path_declaration(Remapper::supported_paths(), FourCc::R8, FourCc::R8).is_some());
}

#[cfg(feature = "rayon")]
#[test]
fn parallel_fast_luma_warp_and_packed_nearest_clamp_remap_match_serial_and_preserve_padding() {
    let luma_size = FixtureSize {
        width: 1024,
        height: 512,
    };
    let luma_src = FrameFixture::new(luma_size)
        .stride_padding(7)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0xa771_2026,
            low: 0,
            high: 255,
        })
        .build()
        .expect("luma src");
    let mut serial_luma = FrameFixture::new(luma_size)
        .stride_padding(5)
        .build()
        .expect("serial luma");
    let mut rayon_luma = FrameFixture::new(luma_size)
        .stride_padding(5)
        .build()
        .expect("rayon luma");
    let transform = AffineTransform::translation(0.5, 0.5);
    let mut serial_warper = FrameWarper::new().with_metrics_level(CvMetricsLevel::Summary);
    let mut rayon_warper = FrameWarper::new().with_metrics_level(CvMetricsLevel::Summary);
    let serial_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .expect("serial pool");
    let parallel_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("parallel pool");

    serial_pool
        .install(|| {
            serial_warper.warp_affine(WarpAffineArgs {
                src: (&luma_src).into(),
                dst: &mut serial_luma,
                dst_to_src: transform,
                interpolation: Interpolation::Linear,
                border: BorderMode::Clamp,
            })
        })
        .expect("serial affine");
    parallel_pool
        .install(|| {
            rayon_warper.warp_affine(WarpAffineArgs {
                src: (&luma_src).into(),
                dst: &mut rayon_luma,
                dst_to_src: transform,
                interpolation: Interpolation::Linear,
                border: BorderMode::Clamp,
            })
        })
        .expect("parallel affine");

    assert_eq!(
        visible_luma_bytes(&serial_luma, 1024, 512),
        visible_luma_bytes(&rayon_luma, 1024, 512)
    );
    assert_padding_bytes(&serial_luma, 1024, 512, 5);
    assert_padding_bytes(&rayon_luma, 1024, 512, 5);
    assert_eq!(
        serial_warper.metrics().selected_parallelism,
        CvParallelismKind::Serial
    );
    assert_eq!(serial_warper.metrics().worker_threads, 1);
    assert_eq!(
        rayon_warper.metrics().selected_parallelism,
        CvParallelismKind::Rayon
    );
    assert_eq!(rayon_warper.metrics().worker_threads, 2);
    assert_eq!(
        rayon_warper.metrics().selected_backend,
        expected_linear_translation_backend()
    );

    let perspective_size = FixtureSize {
        width: 512,
        height: 512,
    };
    let perspective = PerspectiveTransform::new([
        [1.0, 0.03125, 0.25],
        [0.015625, 1.0, 0.125],
        [0.000_125, 0.000_062_5, 1.0],
    ]);
    let mut serial_perspective = FrameFixture::new(perspective_size)
        .stride_padding(5)
        .build()
        .expect("serial perspective");
    let mut rayon_perspective = FrameFixture::new(perspective_size)
        .stride_padding(5)
        .build()
        .expect("rayon perspective");
    serial_pool
        .install(|| {
            serial_warper.warp_perspective(WarpPerspectiveArgs {
                src: (&luma_src).into(),
                dst: &mut serial_perspective,
                dst_to_src: perspective,
                interpolation: Interpolation::Nearest,
                border: BorderMode::Clamp,
            })
        })
        .expect("serial perspective");
    parallel_pool
        .install(|| {
            rayon_warper.warp_perspective(WarpPerspectiveArgs {
                src: (&luma_src).into(),
                dst: &mut rayon_perspective,
                dst_to_src: perspective,
                interpolation: Interpolation::Nearest,
                border: BorderMode::Clamp,
            })
        })
        .expect("parallel perspective");
    assert_eq!(
        visible_luma_bytes(&serial_perspective, 512, 512),
        visible_luma_bytes(&rayon_perspective, 512, 512)
    );
    assert_padding_bytes(&serial_perspective, 512, 512, 5);
    assert_padding_bytes(&rayon_perspective, 512, 512, 5);
    assert_eq!(
        serial_warper.metrics().selected_parallelism,
        CvParallelismKind::Serial
    );
    assert_eq!(
        rayon_warper.metrics().selected_parallelism,
        CvParallelismKind::Rayon
    );
    assert_eq!(
        rayon_warper.metrics().selected_backend,
        CvBackendKind::ScalarSpecialized
    );

    let packed_size = FixtureSize {
        width: 256,
        height: 512,
    };
    let packed_src = FrameFixture::new(packed_size)
        .format(FixtureFormat::Bgra)
        .stride_padding(9)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0xb6aa_2026,
            low: 0,
            high: 255,
        })
        .build()
        .expect("packed src");
    let map = (0..packed_size.height as usize)
        .flat_map(|y| {
            (0..packed_size.width as usize).map(move |x| PointF {
                x: ((x * 37 + y * 11) % packed_size.width as usize) as f32,
                y: ((y * 13 + x / 7) % packed_size.height as usize) as f32,
            })
        })
        .collect::<Vec<_>>();
    let mut serial_packed = FrameFixture::new(packed_size)
        .format(FixtureFormat::Bgra)
        .stride_padding(5)
        .build()
        .expect("serial packed");
    let mut rayon_packed = FrameFixture::new(packed_size)
        .format(FixtureFormat::Bgra)
        .stride_padding(5)
        .build()
        .expect("rayon packed");
    let mut serial_remapper = Remapper::new().with_metrics_level(CvMetricsLevel::Summary);
    let mut rayon_remapper = Remapper::new().with_metrics_level(CvMetricsLevel::Summary);

    serial_pool
        .install(|| {
            serial_remapper.apply(RemapArgs {
                src: (&packed_src).into(),
                dst: &mut serial_packed,
                map: &map,
                interpolation: Interpolation::Nearest,
                border: BorderMode::Clamp,
            })
        })
        .expect("serial remap");
    parallel_pool
        .install(|| {
            rayon_remapper.apply(RemapArgs {
                src: (&packed_src).into(),
                dst: &mut rayon_packed,
                map: &map,
                interpolation: Interpolation::Nearest,
                border: BorderMode::Clamp,
            })
        })
        .expect("parallel remap");

    assert_eq!(
        visible_plane_bytes(&serial_packed, 256 * 4, 512),
        visible_plane_bytes(&rayon_packed, 256 * 4, 512)
    );
    assert_padding_bytes(&serial_packed, 256 * 4, 512, 5);
    assert_padding_bytes(&rayon_packed, 256 * 4, 512, 5);
    assert_eq!(
        serial_remapper.metrics().selected_parallelism,
        CvParallelismKind::Serial
    );
    assert_eq!(serial_remapper.metrics().worker_threads, 1);
    assert_eq!(
        rayon_remapper.metrics().selected_parallelism,
        CvParallelismKind::Rayon
    );
    assert_eq!(rayon_remapper.metrics().worker_threads, 2);
    assert_eq!(
        rayon_remapper.metrics().selected_backend,
        if crate::warp::nearest_float_lanes() {
            super::vector_routes::vector_backend()
        } else {
            CvBackendKind::ScalarSpecialized
        }
    );
}

#[cfg(feature = "rayon")]
#[test]
fn integer_translation_auto_route_matches_serial_and_reports_selected_executor() {
    let size = FixtureSize {
        width: 512,
        height: 512,
    };
    let src = FrameFixture::new(size)
        .stride_padding(7)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0x7a11_2026,
            low: 0,
            high: 255,
        })
        .build()
        .expect("source");
    let mut serial_dst = FrameFixture::new(size)
        .stride_padding(5)
        .build()
        .expect("serial destination");
    let mut auto_dst = FrameFixture::new(size)
        .stride_padding(5)
        .build()
        .expect("auto destination");
    let mut serial = FrameWarper::new().with_metrics_level(CvMetricsLevel::Summary);
    let mut auto = FrameWarper::new().with_metrics_level(CvMetricsLevel::Summary);
    let serial_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .expect("serial pool");
    let parallel_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("parallel pool");
    let transform = AffineTransform::translation(7.0, -5.0);

    serial_pool
        .install(|| {
            serial.warp_affine(WarpAffineArgs {
                src: (&src).into(),
                dst: &mut serial_dst,
                dst_to_src: transform,
                interpolation: Interpolation::Nearest,
                border: BorderMode::Clamp,
            })
        })
        .expect("serial translation");
    parallel_pool
        .install(|| {
            auto.warp_affine(WarpAffineArgs {
                src: (&src).into(),
                dst: &mut auto_dst,
                dst_to_src: transform,
                interpolation: Interpolation::Nearest,
                border: BorderMode::Clamp,
            })
        })
        .expect("automatic translation");

    assert_eq!(
        visible_luma_bytes(&auto_dst, 512, 512),
        visible_luma_bytes(&serial_dst, 512, 512)
    );
    assert_padding_bytes(&auto_dst, 512, 512, 5);
    assert_eq!(
        auto.metrics().selected_backend,
        CvBackendKind::ScalarSpecialized
    );
    if cfg!(target_arch = "aarch64") {
        assert_eq!(
            auto.metrics().selected_parallelism,
            CvParallelismKind::Serial
        );
        assert_eq!(auto.metrics().worker_threads, 1);
    } else {
        assert_eq!(
            auto.metrics().selected_parallelism,
            CvParallelismKind::Rayon
        );
        assert_eq!(auto.metrics().worker_threads, 2);
    }
}

/// Half-pixel translations average on the vector layer.
#[cfg(feature = "rayon")]
fn expected_linear_translation_backend() -> CvBackendKind {
    super::vector_routes::vector_backend()
}

/// Half-size area and linear downscales run on Rayon with the serial route's
/// bytes. The nearest integer downscale weighs its source, so a single-byte
/// source whose output alone is below the automatic gate still goes to
/// Rayon.
#[cfg(feature = "rayon")]
#[test]
fn downscales_gate_rayon_on_the_source_they_read() {
    // Over a megabyte of luma: nearest downscales are copies, which run on
    // Rayon only from there.
    let src_size = FixtureSize {
        width: 1016,
        height: 1100,
    };
    let cases = [
        (Interpolation::Area, 2),
        (Interpolation::Linear, 2),
        (Interpolation::Nearest, 2),
        (Interpolation::Nearest, 4),
    ];
    for format in [FixtureFormat::R8, FixtureFormat::Rgb3, FixtureFormat::Rgba] {
        let src = FrameFixture::new(src_size)
            .format(format)
            .stride_padding(3)
            .pattern(FixturePattern::DeterministicNoise {
                seed: 41,
                low: 0,
                high: 255,
            })
            .build()
            .expect("src");
        for (interpolation, factor) in cases {
            let [(serial, serial_kind), (parallel, parallel_kind)] = [1, 2].map(|threads| {
                rayon::ThreadPoolBuilder::new()
                    .num_threads(threads)
                    .build()
                    .expect("pool")
                    .install(|| {
                        let mut dst = FrameFixture::new(FixtureSize {
                            width: src_size.width / factor,
                            height: src_size.height / factor,
                        })
                        .format(format)
                        .stride_padding(5)
                        .build()
                        .expect("dst");
                        let mut resizer =
                            NearestResizer::new().with_metrics_level(CvMetricsLevel::Summary);
                        resizer
                            .apply(ResizeArgs {
                                src: (&src).into(),
                                dst: &mut dst,
                                interpolation,
                            })
                            .expect("resize");
                        (
                            dst.planes().pop().expect("plane").data().to_vec(),
                            resizer.metrics().selected_parallelism,
                        )
                    })
            });
            let what = format!("{format:?} {interpolation:?} 1/{factor}");
            assert_eq!(serial_kind, CvParallelismKind::Serial, "{what}");
            // AArch64 keeps these bandwidth-bound rows serial at this size.
            let expected = if cfg!(target_arch = "aarch64") {
                CvParallelismKind::Serial
            } else {
                CvParallelismKind::Rayon
            };
            assert_eq!(parallel_kind, expected, "{what}");
            assert!(serial == parallel, "{what} output differs");
        }
    }
}
