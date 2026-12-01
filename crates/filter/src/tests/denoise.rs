use super::*;

#[cfg(feature = "rayon")]
fn denoise_luma_dst(
    width: u32,
    height: u32,
    stride_padding: usize,
    format: FixtureFormat,
) -> LumaFrame {
    LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize { width, height })
            .format(format)
            .stride_padding(stride_padding)
            .build()
            .expect("denoise destination"),
    )
}

fn speckle_3x3_clamp_oracle(src: &[u8], width: usize, height: usize, threshold: u8) -> Vec<u8> {
    if threshold == 0 {
        return src.to_vec();
    }
    let medians = median_blur_oracle(src, width, height, 1);
    src.iter()
        .zip(medians)
        .map(|(&center, median)| {
            if center.abs_diff(median) >= threshold {
                median
            } else {
                center
            }
        })
        .collect()
}

#[test]
fn median_blur_reads_packed_bgr_luma_through_row_cache() {
    let pixels = [10, 90, 20, 40, 255, 60, 70, 30, 80];
    let mut src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .format(FixtureFormat::Bgr3)
    .stride_padding(1)
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("src rows")
        .for_each_row_mut(|y, mut row| {
            for x in 0..3 {
                let value = pixels[y * 3 + x];
                let start = x * 3;
                row.data()[start..start + 3].copy_from_slice(&[value, value, value]);
            }
        });
    let mut dst = luma_dst(3, 3, 2);

    MedianBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: (&src).into(),
        dst: &mut dst,
    })
    .expect("median blur");

    assert_eq!(
        visible_luma_bytes(dst.as_frame(), 3, 3),
        median_blur_oracle(&pixels, 3, 3, 1)
    );
    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[3..5], &[0xA5, 0xA5]);
}

#[test]
fn median_3x3_matches_luma_oracle_for_every_declared_source_layout() {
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
            seed: 0x3D_1A_90_u32.wrapping_add(index as u32),
            low: 0,
            high: 255,
        })
        .build()
        .expect("median source");
        let luma = materialized_luma_bytes(&src);
        let mut dst = LumaFrame::from_frame_unchecked(
            FrameFixture::new(FixtureSize {
                width: WIDTH as u32,
                height: HEIGHT as u32,
            })
            .format(if index.is_multiple_of(2) {
                FixtureFormat::R8
            } else {
                FixtureFormat::Grey
            })
            .stride_padding(11)
            .build()
            .expect("median destination"),
        );
        MedianBlur::new(BlurConfig {
            radius: 1,
            border: BorderMode::Clamp,
        })
        .apply(FrameToFrameArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .expect("median blur");

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), WIDTH, HEIGHT),
            median_blur_oracle(&luma, WIDTH, HEIGHT, 1),
            "median source format {format:?}"
        );
        assert_luma_padding(dst.as_frame(), WIDTH, HEIGHT, 0xA5);
    }
}

#[test]
fn speckle_3x3_row_pairs_match_oracle_for_exact_formats_tails_strides_and_aliases() {
    crate::accel::conform_scalar_and_neon(
        &["eidos.filter.denoise_speckles", "eidos.frame.speckle_rows"],
        speckle_3x3_row_pair_cases,
    );
}

/// The paired route on RVV (eidos-frame's RVV Speckle leaf), checked by the
/// same cases; their backend assertion proves the leaf ran.
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
#[test]
fn rvv_speckle_row_pairs_match_oracle() {
    crate::accel::conform(
        "eidos.filter.denoise_speckles",
        daedalus_accel::Backend::Rvv,
        speckle_3x3_row_pair_cases,
    );
}

fn speckle_3x3_row_pair_cases() {
    for (format_index, format) in [
        FixtureFormat::R8,
        FixtureFormat::Grey,
        FixtureFormat::Nv12,
        FixtureFormat::Yuyv,
    ]
    .into_iter()
    .enumerate()
    {
        let cases: &[(usize, usize)] = match format {
            FixtureFormat::R8 | FixtureFormat::Grey => &[
                (1, 1),
                (2, 1),
                (3, 2),
                (15, 3),
                (16, 4),
                (17, 5),
                (31, 6),
                (32, 7),
                (33, 8),
                (66, 1),
                (65, 9),
            ],
            FixtureFormat::Nv12 => &[(2, 2), (16, 2), (18, 4), (32, 6), (34, 8), (66, 10)],
            FixtureFormat::Yuyv => &[(2, 1), (16, 2), (18, 3), (32, 4), (34, 5), (66, 7)],
            _ => unreachable!("exact speckle source table"),
        };
        for (case_index, &(width, height)) in cases.iter().enumerate() {
            let src = FrameFixture::new(FixtureSize {
                width: width as u32,
                height: height as u32,
            })
            .format(format)
            .stride_padding(3 + case_index)
            .pattern(FixturePattern::DeterministicNoise {
                seed: 0x5E_3C_1E_u32.wrapping_add((format_index * 37 + case_index) as u32),
                low: 0,
                high: 255,
            })
            .build()
            .expect("speckle row-pair source");
            let source_before = src
                .planes()
                .into_iter()
                .map(|plane| plane.data().to_vec())
                .collect::<Vec<_>>();
            let luma = materialized_luma_bytes(&src);

            for (threshold_index, threshold) in [0, 1, 8, 127, 255].into_iter().enumerate() {
                let expected = speckle_3x3_clamp_oracle(&luma, width, height, threshold);
                for output_format in [FixtureFormat::R8, FixtureFormat::Grey] {
                    let stride_padding = 5 + (case_index + threshold_index) % 9;
                    let mut dst = LumaFrame::from_frame_unchecked(
                        FrameFixture::new(FixtureSize {
                            width: width as u32,
                            height: height as u32,
                        })
                        .format(output_format)
                        .stride_padding(stride_padding)
                        .build()
                        .expect("speckle row-pair destination"),
                    );
                    let mut speckle = SpeckleDenoise::new(SpeckleDenoiseConfig {
                        radius: 1,
                        threshold,
                        border: BorderMode::Clamp,
                    });
                    speckle
                        .apply(FrameToFrameArgs {
                            src: (&src).into(),
                            dst: &mut dst,
                        })
                        .expect("speckle row-pair facade");

                    assert_eq!(
                        visible_luma_bytes(dst.as_frame(), width, height),
                        expected,
                        "source {format:?}, destination {output_format:?}, \
                 {width}x{height}, threshold {threshold}"
                    );
                    assert_luma_padding(dst.as_frame(), width, height, 0xA5);
                    assert_eq!(
                        src.planes()
                            .into_iter()
                            .map(|plane| plane.data().to_vec())
                            .collect::<Vec<_>>(),
                        source_before,
                        "source changed for {format:?}, {width}x{height}, threshold {threshold}"
                    );
                    assert_eq!(
                        speckle.metrics().selected_backend,
                        expected_speckle_3x3_backend(width, height, threshold),
                        "backend metrics for source {format:?}, destination {output_format:?}, \
                 {width}x{height}, threshold {threshold}"
                    );
                }
            }
        }
    }
}

#[test]
fn speckle_packed_aliases_and_luma_outputs_use_the_paired_route() {
    const WIDTH: usize = 66;
    const HEIGHT: usize = 7;

    for (format_index, format) in [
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
        .stride_padding(3 + format_index)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0x5E_3C_C0_u32.wrapping_add(format_index as u32),
            low: 0,
            high: 255,
        })
        .build()
        .expect("packed Speckle source");
        let source_before = src
            .planes()
            .into_iter()
            .map(|plane| plane.data().to_vec())
            .collect::<Vec<_>>();
        let luma = materialized_luma_bytes(&src);
        let expected = speckle_3x3_clamp_oracle(&luma, WIDTH, HEIGHT, 8);

        for output_format in [FixtureFormat::R8, FixtureFormat::Grey] {
            let mut dst = LumaFrame::from_frame_unchecked(
                FrameFixture::new(FixtureSize {
                    width: WIDTH as u32,
                    height: HEIGHT as u32,
                })
                .format(output_format)
                .stride_padding(11)
                .build()
                .expect("packed Speckle destination"),
            );
            let mut speckle = SpeckleDenoise::new(SpeckleDenoiseConfig {
                radius: 1,
                threshold: 8,
                border: BorderMode::Clamp,
            })
            .with_metrics_level(CvMetricsLevel::Summary);

            speckle
                .apply(FrameToFrameArgs {
                    src: (&src).into(),
                    dst: &mut dst,
                })
                .expect("packed Speckle");

            assert_eq!(
                visible_luma_bytes(dst.as_frame(), WIDTH, HEIGHT),
                expected,
                "source {format:?}, destination {output_format:?}"
            );
            assert_eq!(speckle.metrics().selected_path, CvPathKind::DerivedLuma);
            assert_eq!(
                speckle.metrics().selected_backend,
                expected_speckle_3x3_backend(WIDTH, HEIGHT, 8)
            );
            assert_eq!(
                speckle.metrics().selected_parallelism,
                CvParallelismKind::Serial
            );
            assert_eq!(speckle.metrics().worker_threads, 1);
            assert_luma_padding(dst.as_frame(), WIDTH, HEIGHT, 0xA5);
            assert_eq!(
                src.planes()
                    .into_iter()
                    .map(|plane| plane.data().to_vec())
                    .collect::<Vec<_>>(),
                source_before,
                "packed Speckle changed source {format:?}"
            );
        }
    }
}

#[test]
fn speckle_facade_rejects_shared_external_backing() {
    use eidos_core::{
        BufferMemory, BufferSize, ColorRange, ColorSpace, FrameEntry, FramePool, HostMemory,
        Layouts, MediaFormat, MemoryKind, PlaneLayout, Resolution,
    };
    use std::sync::Arc;

    struct HostBacking(Arc<HostMemory>);

    // SAFETY: `self.0` is an `Arc<HostMemory>` kept alive by `HostBacking`; used in aliasing tests.
    #[allow(unsafe_code)]
    unsafe impl BufferMemory for HostBacking {
        fn kind(&self) -> MemoryKind {
            MemoryKind::Host
        }

        fn len(&self) -> usize {
            self.0.len()
        }

        fn cpu_ptr(&self) -> Option<core::ptr::NonNull<u8>> {
            self.0.cpu_ptr()
        }

        fn cpu_writable(&self) -> bool {
            true
        }
    }

    const WIDTH: usize = 66;
    const HEIGHT: usize = 5;
    let format = MediaFormat::new(
        FourCc::R8,
        Resolution::new(WIDTH as u32, HEIGHT as u32).expect("Speckle alias resolution"),
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    let layouts = Layouts::new(&[PlaneLayout::new(0, WIDTH, WIDTH * HEIGHT)]).expect("layouts");
    let shared = Arc::new(HostMemory::new(WIDTH * HEIGHT));
    let src_pool: FramePool<()> = FramePool::new(
        BufferSize::new(WIDTH * HEIGHT, 0),
        [Box::new(HostBacking(shared.clone())) as Box<dyn BufferMemory>],
    )
    .expect("src pool");
    let dst_pool: FramePool<()> = FramePool::new(
        BufferSize::new(WIDTH * HEIGHT, 0),
        [Box::new(HostBacking(shared)) as Box<dyn BufferMemory>],
    )
    .expect("dst pool");
    let mut src = src_pool
        .acquire(FrameEntry::new(0, 0, format, layouts))
        .expect("src");
    src.write()
        .expect("write")
        .plane(0)
        .expect("plane")
        .data
        .fill(17);
    let mut dst = LumaFrame::from_frame_unchecked(
        dst_pool
            .acquire(FrameEntry::new(0, 0, format, layouts))
            .expect("dst"),
    );

    let err = SpeckleDenoise::new(SpeckleDenoiseConfig {
        radius: 1,
        threshold: 8,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: (&src).into(),
        dst: &mut dst,
    })
    .expect_err("shared Speckle backing must be rejected");

    assert!(matches!(
        err,
        EidosError::IncompatibleFrames {
            reason: "source and destination frames alias but this operation requires separate storage"
        }
    ));
}

#[test]
fn median_5x5_matches_luma_oracle_for_every_declared_source_layout() {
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
        .stride_padding(9)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0x5D1A_2500_u32.wrapping_add(index as u32),
            low: 0,
            high: 255,
        })
        .build()
        .expect("median 5x5 source");
        let luma = materialized_luma_bytes(&src);
        let mut dst = LumaFrame::from_frame_unchecked(
            FrameFixture::new(FixtureSize {
                width: WIDTH as u32,
                height: HEIGHT as u32,
            })
            .format(if index.is_multiple_of(2) {
                FixtureFormat::R8
            } else {
                FixtureFormat::Grey
            })
            .stride_padding(11)
            .build()
            .expect("median 5x5 destination"),
        );
        MedianBlur::new(BlurConfig {
            radius: 2,
            border: BorderMode::Clamp,
        })
        .apply(FrameToFrameArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .expect("median 5x5 blur");

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), WIDTH, HEIGHT),
            median_blur_oracle(&luma, WIDTH, HEIGHT, 2),
            "median 5x5 source format {format:?}"
        );
        assert_luma_padding(dst.as_frame(), WIDTH, HEIGHT, 0xA5);
    }
}

#[cfg(not(any(feature = "rayon", feature = "simd", feature = "x86", feature = "neon")))]
#[test]
fn median_5x5_tight_native_plane_route_matches_oracle_across_borders_and_tails() {
    for (format_index, format) in [FixtureFormat::R8, FixtureFormat::Grey, FixtureFormat::Nv12]
        .into_iter()
        .enumerate()
    {
        let cases: &[(usize, usize)] = if format == FixtureFormat::Nv12 {
            &[(2, 2), (14, 4), (16, 6), (18, 8), (38, 10)]
        } else {
            &[(1, 1), (15, 4), (16, 5), (17, 6), (17, 7), (38, 9)]
        };
        let mut blur = MedianBlur::new(BlurConfig {
            radius: 2,
            border: BorderMode::Clamp,
        });
        for (case_index, &(width, height)) in cases.iter().enumerate() {
            let src = FrameFixture::new(FixtureSize {
                width: width as u32,
                height: height as u32,
            })
            .format(format)
            .pattern(FixturePattern::DeterministicNoise {
                seed: 0x5D5A_C010_u32.wrapping_add((format_index * 31 + case_index) as u32),
                low: 0,
                high: 255,
            })
            .build()
            .expect("tight median 5x5 source");
            let src_before: Vec<_> = src
                .planes()
                .into_iter()
                .map(|plane| plane.data().to_vec())
                .collect();
            let luma = materialized_luma_bytes(&src);
            assert!(
                luma_source(&src, LumaPolicy::PreferNative)
                    .expect("tight luma source")
                    .rows()
                    .expect("tight luma rows")
                    .contiguous_data()
                    .is_some(),
                "fixture must expose tight native luma for {format:?}, {width}x{height}"
            );

            for output_format in [FixtureFormat::R8, FixtureFormat::Grey] {
                let mut dst = LumaFrame::from_frame_unchecked(
                    FrameFixture::new(FixtureSize {
                        width: width as u32,
                        height: height as u32,
                    })
                    .format(output_format)
                    .build()
                    .expect("tight median 5x5 destination"),
                );
                assert!(
                    dst.as_frame_mut()
                        .try_as_contiguous_visible_plane_mut(0)
                        .expect("inspect tight median destination")
                        .is_some(),
                    "fixture must expose a tight destination"
                );

                blur.apply(FrameToFrameArgs {
                    src: (&src).into(),
                    dst: &mut dst,
                })
                .expect("tight median 5x5 blur");

                assert_eq!(
                    visible_luma_bytes(dst.as_frame(), width, height),
                    median_blur_oracle(&luma, width, height, 2),
                    "source {format:?}, destination {output_format:?}, {width}x{height}"
                );
                assert_eq!(
                    src.planes()
                        .into_iter()
                        .map(|plane| plane.data().to_vec())
                        .collect::<Vec<_>>(),
                    src_before,
                    "source changed for {format:?}, {width}x{height}"
                );
            }
        }
    }
}

#[test]
fn median_5x5_handles_tiny_rows_and_reuses_native_and_derived_scratch() {
    for (format_index, format) in [FixtureFormat::R8, FixtureFormat::Rgba]
        .into_iter()
        .enumerate()
    {
        let mut blur = MedianBlur::new(BlurConfig {
            radius: 2,
            border: BorderMode::Clamp,
        });
        for (case_index, (width, height)) in
            [(1usize, 1usize), (2, 3), (3, 2), (4, 7), (17, 5), (33, 9)]
                .into_iter()
                .enumerate()
        {
            let src = FrameFixture::new(FixtureSize {
                width: width as u32,
                height: height as u32,
            })
            .format(format)
            .stride_padding(5 + case_index)
            .pattern(FixturePattern::DeterministicNoise {
                seed: 0x5D5A_1100_u32.wrapping_add((format_index * 17 + case_index) as u32),
                low: 0,
                high: 255,
            })
            .build()
            .expect("median 5x5 tiny/reuse source");
            let luma = materialized_luma_bytes(&src);
            let mut dst = LumaFrame::from_frame_unchecked(
                FrameFixture::new(FixtureSize {
                    width: width as u32,
                    height: height as u32,
                })
                .format(if case_index.is_multiple_of(2) {
                    FixtureFormat::R8
                } else {
                    FixtureFormat::Grey
                })
                .stride_padding(7 + format_index)
                .build()
                .expect("median 5x5 tiny/reuse destination"),
            );

            blur.apply(FrameToFrameArgs {
                src: (&src).into(),
                dst: &mut dst,
            })
            .expect("median 5x5 tiny/reuse blur");

            assert_eq!(
                visible_luma_bytes(dst.as_frame(), width, height),
                median_blur_oracle(&luma, width, height, 2),
                "median 5x5 source {format:?}, {width}x{height}"
            );
            assert_luma_padding(dst.as_frame(), width, height, 0xA5);
        }
    }
}

#[test]
fn median_7x7_matches_luma_oracle_for_every_declared_source_layout() {
    const WIDTH: usize = 42;
    const HEIGHT: usize = 12;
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
        .stride_padding(9)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0x7D1A_4900_u32.wrapping_add(index as u32),
            low: 0,
            high: 255,
        })
        .build()
        .expect("median 7x7 source");
        let luma = materialized_luma_bytes(&src);
        let mut dst = LumaFrame::from_frame_unchecked(
            FrameFixture::new(FixtureSize {
                width: WIDTH as u32,
                height: HEIGHT as u32,
            })
            .format(if index.is_multiple_of(2) {
                FixtureFormat::R8
            } else {
                FixtureFormat::Grey
            })
            .stride_padding(11)
            .build()
            .expect("median 7x7 destination"),
        );
        MedianBlur::new(BlurConfig {
            radius: 3,
            border: BorderMode::Clamp,
        })
        .apply(FrameToFrameArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .expect("median 7x7 blur");

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), WIDTH, HEIGHT),
            median_blur_oracle(&luma, WIDTH, HEIGHT, 3),
            "median source format {format:?}"
        );
        assert_luma_padding(dst.as_frame(), WIDTH, HEIGHT, 0xA5);
    }
}

#[test]
fn median_7x7_handles_tiny_rows_and_reuses_native_and_derived_scratch() {
    for (format_index, format) in [FixtureFormat::R8, FixtureFormat::Rgba]
        .into_iter()
        .enumerate()
    {
        let mut blur = MedianBlur::new(BlurConfig {
            radius: 3,
            border: BorderMode::Clamp,
        });
        for (case_index, (width, height)) in [
            (1usize, 1usize),
            (2, 3),
            (3, 2),
            (4, 7),
            (6, 4),
            (17, 5),
            (33, 9),
        ]
        .into_iter()
        .enumerate()
        {
            let src = FrameFixture::new(FixtureSize {
                width: width as u32,
                height: height as u32,
            })
            .format(format)
            .stride_padding(5 + case_index)
            .pattern(FixturePattern::DeterministicNoise {
                seed: 0x7D7A_1300_u32.wrapping_add((format_index * 17 + case_index) as u32),
                low: 0,
                high: 255,
            })
            .build()
            .expect("median 7x7 tiny/reuse source");
            let luma = materialized_luma_bytes(&src);
            let mut dst = LumaFrame::from_frame_unchecked(
                FrameFixture::new(FixtureSize {
                    width: width as u32,
                    height: height as u32,
                })
                .format(if case_index.is_multiple_of(2) {
                    FixtureFormat::R8
                } else {
                    FixtureFormat::Grey
                })
                .stride_padding(7 + format_index)
                .build()
                .expect("median 7x7 tiny/reuse destination"),
            );

            blur.apply(FrameToFrameArgs {
                src: (&src).into(),
                dst: &mut dst,
            })
            .expect("median 7x7 tiny/reuse blur");

            assert_eq!(
                visible_luma_bytes(dst.as_frame(), width, height),
                median_blur_oracle(&luma, width, height, 3),
                "median 7x7 source {format:?}, {width}x{height}"
            );
            assert_luma_padding(dst.as_frame(), width, height, 0xA5);
        }
    }
}

#[test]
fn median_blur_removes_isolated_impulse() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 1 {
                row.data()[1] = 255;
            }
        });
    let mut dst = luma_dst(3, 3, 1);
    let mut blur = MedianBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Clamp,
    });

    blur.apply(FrameToFrameArgs {
        src: (&src).into(),
        dst: &mut dst,
    })
    .expect("median blur");

    assert!(blur.scratch_capacity_pixels() >= 9);
    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..3], &[0, 0, 0]);
    assert_eq!(&plane.data()[3..4], &[0xA5]);
    assert_eq!(&plane.data()[4..7], &[0, 0, 0]);
    assert_eq!(&plane.data()[8..11], &[0, 0, 0]);
}

#[test]
fn median_blur_radius_two_matches_clamp_oracle() {
    crate::accel::conform_scalar(&["eidos.filter.blur_median_radius2"], || {
        let source = [
            7, 11, 23, 41, 89, 13, 251, 29, 37, 43, 19, 31, 127, 47, 53, 59, 61, 67, 241, 71, 73,
            79, 83, 97, 101,
        ];
        let src = luma_src(5, 5, 1, &source);
        let mut dst = luma_dst(5, 5, 2);
        let mut blur = MedianBlur::new(BlurConfig {
            radius: 2,
            border: BorderMode::Clamp,
        });

        blur.apply(FrameToFrameArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .expect("median blur");

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), 5, 5),
            median_blur_oracle(&source, 5, 5, 2)
        );
        assert!(blur.scratch_capacity_pixels() <= 256);
    });
}

/// A 5x5 median over rows wide enough for the row-pair kernels (the NEON
/// pair in a `neon` build), against the clamp oracle.
#[test]
fn median_blur_radius_two_wide_rows_match_clamp_oracle() {
    crate::accel::conform_scalar_and_neon(&["eidos.filter.blur_median_radius2"], || {
        for (width, height) in [(16usize, 4usize), (37, 9), (64, 5), (97, 7)] {
            let source: Vec<u8> = (0..width * height)
                .map(|i| ((i as u64 * 2_654_435_761) >> 11) as u8)
                .collect();
            let src = luma_src(width as u32, height as u32, 1, &source);
            let mut dst = luma_dst(width as u32, height as u32, 2);
            let mut blur = MedianBlur::new(BlurConfig {
                radius: 2,
                border: BorderMode::Clamp,
            });
            blur.apply(FrameToFrameArgs {
                src: (&src).into(),
                dst: &mut dst,
            })
            .expect("median blur");
            assert_eq!(
                visible_luma_bytes(dst.as_frame(), width, height),
                median_blur_oracle(&source, width, height, 2),
                "{width}x{height}"
            );
        }
    });
}

#[test]
fn median_blur_radius_three_matches_clamp_oracle_without_window_scratch() {
    let source = [
        7, 11, 23, 41, 89, 107, 131, 13, 251, 29, 37, 43, 97, 103, 19, 31, 127, 47, 53, 59, 61, 67,
        241, 71, 73, 79, 83, 101, 109, 113, 137, 139, 149, 151, 157, 163, 167, 173, 179, 181, 191,
        193,
    ];
    let src = luma_src(7, 6, 1, &source);
    let mut dst = luma_dst(7, 6, 2);
    let mut blur = MedianBlur::new(BlurConfig {
        radius: 3,
        border: BorderMode::Clamp,
    });

    blur.apply(FrameToFrameArgs {
        src: (&src).into(),
        dst: &mut dst,
    })
    .expect("median blur");

    assert_eq!(
        visible_luma_bytes(dst.as_frame(), 7, 6),
        median_blur_oracle(&source, 7, 6, 3)
    );
    assert_eq!(
        blur.scratch_capacity_pixels(),
        0,
        "clamp radius > 1 should use the stack histogram path, not per-pixel window scratch"
    );
}

#[test]
fn median_blur_metrics_report_derived_luma_path_and_scratch() {
    let src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .format(FixtureFormat::Bgr3)
    .build()
    .expect("src");
    let mut dst = luma_dst(3, 3, 0);
    let mut blur = MedianBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Detailed);

    blur.apply(FrameToFrameArgs {
        src: (&src).into(),
        dst: &mut dst,
    })
    .expect("median blur");

    let metrics = blur.metrics();
    assert_eq!(metrics.operation_id, CvOperationId::FilterMedianBlur);
    assert_eq!(metrics.selected_path, CvPathKind::DerivedLuma);
    assert_eq!(metrics.selected_backend, CvBackendKind::ScalarSpecialized);
    assert_eq!(metrics.selected_parallelism, CvParallelismKind::Serial);
    assert_eq!(metrics.worker_threads, 1);
    assert_eq!(metrics.input_format, Some(FourCc::BGR3));
    assert_eq!(metrics.output_format, Some(FourCc::R8));
    assert_eq!(metrics.counters.input_pixels_read, 9);
    assert_eq!(metrics.counters.output_pixels_written, 9);
    assert_eq!(metrics.counters.input_bytes_read, 27);
    assert_eq!(metrics.counters.output_bytes_written, 9);
    assert_eq!(
        metrics.counters.scratch_high_water_bytes,
        blur.scratch_capacity_bytes()
    );
    assert_eq!(
        blur.retained_capacity_bytes(),
        blur.scratch_capacity_bytes()
    );
    assert_eq!(
        metrics
            .stage_timings
            .iter()
            .map(|stage| stage.stage_id)
            .collect::<Vec<_>>(),
        vec![1, 2]
    );
    let path = cv_path_declaration(MedianBlur::supported_paths(), FourCc::BGR3, FourCc::R8)
        .expect("BGR3 median path");
    assert_eq!(path.operation_id, CvOperationId::FilterMedianBlur);
    assert_eq!(path.path_kind, CvPathKind::DerivedLuma);
}

#[test]
fn median_blur_uses_border_policy() {
    let src = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .pattern(FixturePattern::Solid(90))
    .build()
    .expect("src");
    let mut dst = luma_dst(1, 1, 0);

    MedianBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Constant(0),
    })
    .apply(FrameToFrameArgs {
        src: (&src).into(),
        dst: &mut dst,
    })
    .expect("median blur");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..1], &[0]);
}

#[test]
fn bilateral_and_speckle_denoise_reduce_impulses_without_padding_writes() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .pattern(FixturePattern::Solid(20))
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 1 {
                row.data()[1] = 200;
            }
        });
    let mut bilateral = luma_dst(3, 3, 1);
    let mut speckle = luma_dst(3, 3, 1);

    BilateralFilter::new(BilateralConfig {
        radius: 1,
        spatial_sigma: 1.0,
        range_sigma: 80.0,
        border: BorderMode::Clamp,
        spatial_support: BilateralSpatialSupport::Square,
    })
    .apply(FrameToFrameArgs {
        src: (&src).into(),
        dst: &mut bilateral,
    })
    .expect("bilateral");
    SpeckleDenoise::new(SpeckleDenoiseConfig {
        radius: 1,
        threshold: 80,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: (&src).into(),
        dst: &mut speckle,
    })
    .expect("speckle");

    let bilateral_plane = bilateral
        .as_frame()
        .planes()
        .pop()
        .expect("bilateral plane");
    assert!(bilateral_plane.data()[4] < 200);
    assert_eq!(&bilateral_plane.data()[3..4], &[0xA5]);
    let speckle_plane = speckle.as_frame().planes().pop().expect("speckle plane");
    assert_eq!(speckle_plane.data()[4], 20);
    assert_eq!(&speckle_plane.data()[3..4], &[0xA5]);
}

#[test]
fn speckle_metrics_report_native_path_and_scratch() {
    let src = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .pattern(FixturePattern::Solid(20))
    .build()
    .expect("src");
    let mut dst = luma_dst(3, 3, 0);
    let mut speckle = SpeckleDenoise::new(SpeckleDenoiseConfig {
        radius: 1,
        threshold: 80,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Detailed);

    speckle
        .apply(FrameToFrameArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .expect("speckle");

    let metrics = speckle.metrics();
    assert_eq!(metrics.operation_id, CvOperationId::FilterSpeckleDenoise);
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.selected_backend, CvBackendKind::ScalarSpecialized);
    assert_eq!(metrics.selected_parallelism, CvParallelismKind::Serial);
    assert_eq!(metrics.worker_threads, 1);
    assert_eq!(metrics.input_format, Some(FourCc::R8));
    assert_eq!(metrics.output_format, Some(FourCc::R8));
    assert_eq!(metrics.counters.input_pixels_read, 9);
    assert_eq!(metrics.counters.output_pixels_written, 9);
    assert_eq!(metrics.counters.input_bytes_read, 9);
    assert_eq!(metrics.counters.output_bytes_written, 9);
    assert_eq!(
        metrics.counters.scratch_high_water_bytes,
        speckle.scratch_capacity_pixels()
    );
    assert_eq!(
        metrics
            .stage_timings
            .iter()
            .map(|stage| stage.stage_id)
            .collect::<Vec<_>>(),
        vec![1, 2]
    );
    let path = cv_path_declaration(SpeckleDenoise::supported_paths(), FourCc::R8, FourCc::R8)
        .expect("native speckle path");
    assert_eq!(path.operation_id, CvOperationId::FilterSpeckleDenoise);
    assert_eq!(path.path_kind, CvPathKind::Native);
}

#[cfg(feature = "rayon")]
#[test]
fn median_and_speckle_parallel_rows_match_serial_for_luma_formats_radii_and_borders() {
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
            seed: 0x4D_3D_1A,
            low: 0,
            high: 255,
        })
        .build()
        .expect("neighborhood-filter source");

        for config in [
            BlurConfig {
                radius: 1,
                border: BorderMode::Clamp,
            },
            BlurConfig {
                radius: 2,
                border: BorderMode::Mirror,
            },
        ] {
            let mut serial_dst = luma_dst(WIDTH as u32, HEIGHT as u32, 13);
            let mut parallel_dst = luma_dst(WIDTH as u32, HEIGHT as u32, 13);
            let mut serial = MedianBlur::new(config).with_metrics_level(CvMetricsLevel::Summary);
            let mut parallel = MedianBlur::new(config).with_metrics_level(CvMetricsLevel::Summary);
            serial_pool
                .install(|| {
                    serial.apply(FrameToFrameArgs {
                        src: (&src).into(),
                        dst: &mut serial_dst,
                    })
                })
                .expect("serial median blur");
            parallel_pool
                .install(|| {
                    parallel.apply(FrameToFrameArgs {
                        src: (&src).into(),
                        dst: &mut parallel_dst,
                    })
                })
                .expect("parallel median blur");

            assert_eq!(
                visible_luma_bytes(serial_dst.as_frame(), WIDTH, HEIGHT),
                visible_luma_bytes(parallel_dst.as_frame(), WIDTH, HEIGHT),
                "median mismatch for {format:?}, {config:?}"
            );
            assert_eq!(
                serial.metrics().selected_parallelism,
                CvParallelismKind::Serial
            );
            assert_eq!(serial.metrics().worker_threads, 1);
            assert_eq!(
                parallel.metrics().selected_parallelism,
                CvParallelismKind::Rayon
            );
            assert_eq!(parallel.metrics().worker_threads, 2);
            // A non-Clamp border runs the Clamp route on a padded copy
            // (`border_pad`), so it reports that route's backend.
            let expected_backend = if config.radius == 1 {
                expected_median_3x3_backend()
            } else {
                let pad = config.radius as usize;
                let padded = luma_dst((WIDTH + 2 * pad) as u32, (HEIGHT + 2 * pad) as u32, 13);
                let mut padded_dst =
                    luma_dst((WIDTH + 2 * pad) as u32, (HEIGHT + 2 * pad) as u32, 13);
                let mut clamp = MedianBlur::new(BlurConfig {
                    border: BorderMode::Clamp,
                    ..config
                })
                .with_metrics_level(CvMetricsLevel::Summary);
                parallel_pool
                    .install(|| {
                        clamp.apply(FrameToFrameArgs {
                            src: padded.as_frame().into(),
                            dst: &mut padded_dst,
                        })
                    })
                    .expect("padded clamp median blur");
                clamp.metrics().selected_backend
            };
            assert_eq!(parallel.metrics().selected_backend, expected_backend);
            if format == FixtureFormat::Yuyv && config.radius == 1 {
                assert_eq!(
                    parallel.metrics().counters.scratch_high_water_bytes,
                    9 + (WIDTH * 3 + 3 * std::mem::size_of::<usize>()) * 2
                );
            }
            assert_luma_padding(serial_dst.as_frame(), WIDTH, HEIGHT, 0xA5);
            assert_luma_padding(parallel_dst.as_frame(), WIDTH, HEIGHT, 0xA5);
        }

        for config in [
            SpeckleDenoiseConfig {
                radius: 1,
                threshold: 8,
                border: BorderMode::Clamp,
            },
            SpeckleDenoiseConfig {
                radius: 2,
                threshold: 21,
                border: BorderMode::Reflect101,
            },
        ] {
            let mut serial_dst = luma_dst(WIDTH as u32, HEIGHT as u32, 11);
            let mut parallel_dst = luma_dst(WIDTH as u32, HEIGHT as u32, 11);
            let mut serial =
                SpeckleDenoise::new(config).with_metrics_level(CvMetricsLevel::Summary);
            let mut parallel =
                SpeckleDenoise::new(config).with_metrics_level(CvMetricsLevel::Summary);
            serial_pool
                .install(|| {
                    serial.apply(FrameToFrameArgs {
                        src: (&src).into(),
                        dst: &mut serial_dst,
                    })
                })
                .expect("serial speckle denoise");
            parallel_pool
                .install(|| {
                    parallel.apply(FrameToFrameArgs {
                        src: (&src).into(),
                        dst: &mut parallel_dst,
                    })
                })
                .expect("parallel speckle denoise");

            assert_eq!(
                visible_luma_bytes(serial_dst.as_frame(), WIDTH, HEIGHT),
                visible_luma_bytes(parallel_dst.as_frame(), WIDTH, HEIGHT),
                "speckle mismatch for {format:?}, {config:?}"
            );
            assert_eq!(
                serial.metrics().selected_parallelism,
                CvParallelismKind::Serial
            );
            assert_eq!(serial.metrics().worker_threads, 1);
            assert_eq!(
                parallel.metrics().selected_parallelism,
                CvParallelismKind::Rayon
            );
            assert_eq!(parallel.metrics().worker_threads, 2);
            assert_eq!(
                parallel.metrics().selected_backend,
                if config.radius == 1 {
                    expected_speckle_3x3_backend(WIDTH, HEIGHT, config.threshold)
                } else {
                    CvBackendKind::ScalarSpecialized
                }
            );
            assert_eq!(
                serial.metrics().selected_backend,
                parallel.metrics().selected_backend
            );
            if format == FixtureFormat::Yuyv && config.radius == 1 {
                assert_eq!(
                    parallel.metrics().counters.scratch_high_water_bytes,
                    9 + WIDTH * 4 * 2
                );
            }
            assert_luma_padding(serial_dst.as_frame(), WIDTH, HEIGHT, 0xA5);
            assert_luma_padding(parallel_dst.as_frame(), WIDTH, HEIGHT, 0xA5);
        }
    }
}

#[cfg(feature = "rayon")]
#[test]
fn speckle_exact_backends_compose_with_serial_and_rayon_for_both_luma_outputs() {
    const WIDTH: usize = 258;
    const HEIGHT: usize = 520;
    let serial_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .expect("serial Speckle pool");
    let parallel_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("parallel Speckle pool");

    for (format_index, format) in [
        FixtureFormat::R8,
        FixtureFormat::Grey,
        FixtureFormat::Nv12,
        FixtureFormat::Yuyv,
    ]
    .into_iter()
    .enumerate()
    {
        let src = FrameFixture::new(FixtureSize {
            width: WIDTH as u32,
            height: HEIGHT as u32,
        })
        .format(format)
        .stride_padding(5 + format_index)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0x5E_3C_BA_u32.wrapping_add(format_index as u32),
            low: 0,
            high: 255,
        })
        .build()
        .expect("parallel Speckle source");
        let source_before = src
            .planes()
            .into_iter()
            .map(|plane| plane.data().to_vec())
            .collect::<Vec<_>>();
        let luma = materialized_luma_bytes(&src);

        for output_format in [FixtureFormat::R8, FixtureFormat::Grey] {
            for threshold in [1, 255] {
                let expected = speckle_3x3_clamp_oracle(&luma, WIDTH, HEIGHT, threshold);
                let mut serial_dst =
                    denoise_luma_dst(WIDTH as u32, HEIGHT as u32, 9, output_format);
                let mut parallel_dst =
                    denoise_luma_dst(WIDTH as u32, HEIGHT as u32, 9, output_format);
                let config = SpeckleDenoiseConfig {
                    radius: 1,
                    threshold,
                    border: BorderMode::Clamp,
                };
                let mut serial =
                    SpeckleDenoise::new(config).with_metrics_level(CvMetricsLevel::Summary);
                let mut parallel =
                    SpeckleDenoise::new(config).with_metrics_level(CvMetricsLevel::Summary);

                serial_pool
                    .install(|| {
                        serial.apply(FrameToFrameArgs {
                            src: (&src).into(),
                            dst: &mut serial_dst,
                        })
                    })
                    .expect("serial exact Speckle");
                parallel_pool
                    .install(|| {
                        parallel.apply(FrameToFrameArgs {
                            src: (&src).into(),
                            dst: &mut parallel_dst,
                        })
                    })
                    .expect("parallel exact Speckle");

                assert_eq!(
                    visible_luma_bytes(serial_dst.as_frame(), WIDTH, HEIGHT),
                    expected,
                    "serial source {format:?}, destination {output_format:?}, threshold {threshold}"
                );
                assert_eq!(
                    visible_luma_bytes(parallel_dst.as_frame(), WIDTH, HEIGHT),
                    expected,
                    "parallel source {format:?}, destination {output_format:?}, threshold {threshold}"
                );
                let expected_backend = expected_speckle_3x3_backend(WIDTH, HEIGHT, threshold);
                assert_eq!(serial.metrics().selected_backend, expected_backend);
                assert_eq!(parallel.metrics().selected_backend, expected_backend);
                assert_eq!(
                    serial.metrics().selected_parallelism,
                    CvParallelismKind::Serial
                );
                assert_eq!(
                    parallel.metrics().selected_parallelism,
                    CvParallelismKind::Rayon
                );
                assert_eq!(serial.metrics().worker_threads, 1);
                assert_eq!(parallel.metrics().worker_threads, 2);
                assert_luma_padding(serial_dst.as_frame(), WIDTH, HEIGHT, 0xA5);
                assert_luma_padding(parallel_dst.as_frame(), WIDTH, HEIGHT, 0xA5);
                assert_eq!(
                    src.planes()
                        .into_iter()
                        .map(|plane| plane.data().to_vec())
                        .collect::<Vec<_>>(),
                    source_before,
                    "parallel execution changed source {format:?}"
                );
            }
        }
    }
}

#[cfg(feature = "rayon")]
#[test]
fn speckle_yuyv_odd_height_runs_vector_tail_under_rayon() {
    const WIDTH: usize = 258;
    const HEIGHT: usize = 521;
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("odd-height Speckle pool");
    let src = FrameFixture::new(FixtureSize {
        width: WIDTH as u32,
        height: HEIGHT as u32,
    })
    .format(FixtureFormat::Yuyv)
    .stride_padding(7)
    .pattern(FixturePattern::DeterministicNoise {
        seed: 0x5E_3C_0D,
        low: 0,
        high: 255,
    })
    .build()
    .expect("odd-height YUYV Speckle source");
    let source_before = src
        .planes()
        .into_iter()
        .map(|plane| plane.data().to_vec())
        .collect::<Vec<_>>();
    let luma = materialized_luma_bytes(&src);
    let expected = speckle_3x3_clamp_oracle(&luma, WIDTH, HEIGHT, 255);
    let mut dst = denoise_luma_dst(WIDTH as u32, HEIGHT as u32, 9, FixtureFormat::Grey);
    let mut speckle = SpeckleDenoise::new(SpeckleDenoiseConfig {
        radius: 1,
        threshold: 255,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Summary);

    pool.install(|| {
        speckle.apply(FrameToFrameArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
    })
    .expect("odd-height parallel Speckle");

    assert_eq!(visible_luma_bytes(dst.as_frame(), WIDTH, HEIGHT), expected);
    assert_eq!(speckle.metrics().selected_path, CvPathKind::DerivedLuma);
    assert_eq!(
        speckle.metrics().selected_backend,
        expected_speckle_3x3_backend(WIDTH, HEIGHT, 255)
    );
    assert_eq!(
        speckle.metrics().selected_parallelism,
        CvParallelismKind::Rayon
    );
    assert_eq!(speckle.metrics().worker_threads, 2);
    assert_luma_padding(dst.as_frame(), WIDTH, HEIGHT, 0xA5);
    assert_eq!(
        src.planes()
            .into_iter()
            .map(|plane| plane.data().to_vec())
            .collect::<Vec<_>>(),
        source_before
    );
}

/// The 3x3 median rows run on the dispatched vector backend, except the
/// portable arrays, which report scalar code either way.
#[cfg(feature = "rayon")]
fn expected_median_3x3_backend() -> CvBackendKind {
    crate::lanes::dispatched_lanes().1
}

fn expected_speckle_3x3_backend(width: usize, height: usize, threshold: u8) -> CvBackendKind {
    if height < 2 || threshold == 0 {
        return CvBackendKind::ScalarSpecialized;
    }
    #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
    if let Some(plan) = eidos_frame::row_kernels::Speckle3x3RowPairInteriorPlan::detect(width) {
        use eidos_frame::row_kernels::Speckle3x3RowPairBackend;

        return match plan.backend() {
            Speckle3x3RowPairBackend::X86Sse2 => CvBackendKind::X86Sse2,
            Speckle3x3RowPairBackend::X86Avx2 => CvBackendKind::X86Avx2,
            Speckle3x3RowPairBackend::Neon => eidos_frame::NEON_BACKEND,
            Speckle3x3RowPairBackend::Rvv => CvBackendKind::Rvv,
            Speckle3x3RowPairBackend::PortableSimd => CvBackendKind::PortableSimd,
        };
    }
    let _ = width;
    CvBackendKind::ScalarSpecialized
}

#[cfg(feature = "rayon")]
#[test]
fn packed_neighborhood_luma_caches_on_large_frames() {
    const WIDTH: usize = 258;
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("parallel pool");
    // Tall enough that the two-thread pool decodes packed luma into the
    // op-owned plane on every target, including where the 3x3 decode is
    // gated to larger frames.
    let height = rayon_route_height(
        &pool,
        WIDTH,
        520,
        crate::blur::window_derived_decode_hint(1),
    );
    let src = FrameFixture::new(FixtureSize {
        width: WIDTH as u32,
        height: height as u32,
    })
    .format(FixtureFormat::Bgr3)
    .stride_padding(7)
    .pattern(FixturePattern::DeterministicNoise {
        seed: 0xCA_C4_ED,
        low: 0,
        high: 255,
    })
    .build()
    .expect("packed source");

    let mut median_dst = luma_dst(WIDTH as u32, height as u32, 11);
    let mut median = MedianBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Summary);
    pool.install(|| {
        median.apply(FrameToFrameArgs {
            src: (&src).into(),
            dst: &mut median_dst,
        })
    })
    .expect("packed median");

    let mut local_dst = luma_dst(WIDTH as u32, height as u32, 11);
    let mut local = LocalFilter::new(LocalFilterConfig {
        radius: 1,
        mode: LocalFilterMode::Median,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Summary);
    pool.install(|| {
        local.apply(FrameToFrameArgs {
            src: (&src).into(),
            dst: &mut local_dst,
        })
    })
    .expect("packed local median");

    let mut speckle_dst = luma_dst(WIDTH as u32, height as u32, 11);
    let mut speckle = SpeckleDenoise::new(SpeckleDenoiseConfig {
        radius: 1,
        threshold: 9,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Summary);
    pool.install(|| {
        speckle.apply(FrameToFrameArgs {
            src: (&src).into(),
            dst: &mut speckle_dst,
        })
    })
    .expect("packed speckle");

    let luma = materialized_luma_bytes(&src);
    let median_expected = median_blur_oracle(&luma, WIDTH, height, 1);
    assert_eq!(
        visible_luma_bytes(median_dst.as_frame(), WIDTH, height),
        median_expected
    );
    assert_eq!(
        visible_luma_bytes(local_dst.as_frame(), WIDTH, height),
        median_expected
    );
    assert_eq!(
        visible_luma_bytes(speckle_dst.as_frame(), WIDTH, height),
        speckle_3x3_clamp_oracle(&luma, WIDTH, height, 9)
    );
    // The median and local median decode packed luma into their op-owned
    // plane and speckle into a worker-local ring, so all three run in
    // parallel like the native sources.
    for metrics in [median.metrics(), local.metrics()] {
        assert_eq!(metrics.selected_path, CvPathKind::DerivedLuma);
        assert_eq!(metrics.selected_parallelism, CvParallelismKind::Rayon);
        assert_eq!(metrics.worker_threads, 2);
    }
    assert_eq!(speckle.metrics().selected_path, CvPathKind::DerivedLuma);
    assert_eq!(
        speckle.metrics().selected_parallelism,
        CvParallelismKind::Rayon
    );
    assert_eq!(speckle.metrics().worker_threads, 2);
    assert_eq!(
        median.metrics().selected_backend,
        expected_median_3x3_backend()
    );
    assert_eq!(
        local.metrics().selected_backend,
        expected_median_3x3_backend()
    );
    assert_eq!(
        speckle.metrics().selected_backend,
        expected_speckle_3x3_backend(WIDTH, height, 9)
    );
    assert_luma_padding(median_dst.as_frame(), WIDTH, height, 0xA5);
    assert_luma_padding(local_dst.as_frame(), WIDTH, height, 0xA5);
    assert_luma_padding(speckle_dst.as_frame(), WIDTH, height, 0xA5);
}

#[test]
fn bilateral_filter_radius_one_matches_clamp_gaussian_oracle() {
    let source = [
        10, 30, 60, 90, 120, 20, 50, 200, 95, 130, 30, 45, 85, 110, 140, 25, 70, 100, 150, 180,
    ];
    let src = luma_src(5, 4, 2, &source);
    let mut dst = luma_dst(5, 4, 3);
    let config = BilateralConfig {
        radius: 1,
        spatial_sigma: 1.25,
        range_sigma: 32.0,
        border: BorderMode::Clamp,
        spatial_support: BilateralSpatialSupport::Square,
    };

    BilateralFilter::new(config)
        .apply(FrameToFrameArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .expect("bilateral");

    let actual = visible_luma_bytes(dst.as_frame(), 5, 4);
    let expected = bilateral_clamp_oracle(&source, 5, 4, config);
    for (index, (&actual, &expected)) in actual.iter().zip(&expected).enumerate() {
        assert!(
            actual.abs_diff(expected) <= 1,
            "bilateral pixel {index}: actual {actual}, expected {expected}"
        );
    }
}

#[test]
fn bilateral_filter_radius_one_unrolled_interior_row_matches_clamp_oracle() {
    let width = 12usize;
    let height = 3usize;
    let source = [
        10, 18, 26, 45, 90, 120, 160, 190, 210, 180, 96, 40, 20, 34, 80, 210, 75, 55, 200, 45, 225,
        85, 60, 30, 15, 28, 50, 100, 130, 170, 205, 220, 190, 120, 70, 35,
    ];
    let src = luma_src(width as u32, height as u32, 1, &source);
    let mut dst = luma_dst(width as u32, height as u32, 1);
    let config = BilateralConfig {
        radius: 1,
        spatial_sigma: 1.25,
        range_sigma: 32.0,
        border: BorderMode::Clamp,
        spatial_support: BilateralSpatialSupport::Square,
    };

    BilateralFilter::new(config)
        .apply(FrameToFrameArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .expect("bilateral");

    let actual = visible_luma_bytes(dst.as_frame(), width, height);
    let expected = bilateral_clamp_oracle(&source, width, height, config);
    for (index, (&actual, &expected)) in actual.iter().zip(&expected).enumerate() {
        assert!(
            actual.abs_diff(expected) <= 1,
            "unrolled bilateral pixel {index}: actual {actual}, expected {expected}"
        );
    }
    assert_luma_padding(dst.as_frame(), width, height, 0xA5);
}

#[test]
fn bilateral_filter_matches_oracle_across_bench_fixture_patterns() {
    let width = 17usize;
    let height = 9usize;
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
    let configs = [
        (
            "square",
            BilateralConfig {
                radius: 1,
                spatial_sigma: 1.25,
                range_sigma: 32.0,
                border: BorderMode::Clamp,
                spatial_support: BilateralSpatialSupport::Square,
            },
        ),
        (
            "disc",
            BilateralConfig {
                radius: 1,
                spatial_sigma: 1.25,
                range_sigma: 32.0,
                border: BorderMode::Clamp,
                spatial_support: BilateralSpatialSupport::Disc,
            },
        ),
    ];

    for (pattern_name, pattern) in patterns {
        for (support_name, config) in configs {
            let src = FrameFixture::new(size)
                .stride_padding(2)
                .pattern(pattern)
                .build()
                .expect("src");
            let source = visible_luma_bytes(&src, width, height);
            let expected = bilateral_clamp_oracle(&source, width, height, config);
            let mut dst = luma_dst(width as u32, height as u32, 3);

            BilateralFilter::new(config)
                .apply(FrameToFrameArgs {
                    src: (&src).into(),
                    dst: &mut dst,
                })
                .expect("bilateral");

            let actual = visible_luma_bytes(dst.as_frame(), width, height);
            for (index, (&actual, &expected)) in actual.iter().zip(&expected).enumerate() {
                assert!(
                    actual.abs_diff(expected) <= 1,
                    "{pattern_name} {support_name} bilateral pixel {index}: actual {actual}, expected {expected}"
                );
            }
            assert_luma_padding(dst.as_frame(), width, height, 0xA5);
        }
    }
}

#[test]
fn fast_guided_filter_preserves_constant_luma() {
    let source = [96u8; 25];
    let src = luma_src(5, 5, 2, &source);
    let mut dst = luma_dst(5, 5, 3);
    let config = FastGuidedFilterConfig {
        radius: 2,
        epsilon: 64.0,
        subsampling: 1,
        border: BorderMode::Clamp,
    };

    FastGuidedFilter::new(config)
        .apply(FrameToFrameArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .expect("fast guided filter");

    assert_eq!(visible_luma_bytes(dst.as_frame(), 5, 5), source);
    assert_luma_padding(dst.as_frame(), 5, 5, 0xA5);
}

#[test]
fn fast_guided_filter_smooths_impulse_without_flattening_edges() {
    let source = [
        10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 240, 10, 10, 10, 10, 10, 10, 10, 10, 10,
        10, 10, 10,
    ];
    let src = luma_src(5, 5, 1, &source);
    let mut dst = luma_dst(5, 5, 2);
    let config = FastGuidedFilterConfig {
        radius: 2,
        epsilon: 512.0,
        subsampling: 1,
        border: BorderMode::Clamp,
    };

    FastGuidedFilter::new(config)
        .apply(FrameToFrameArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .expect("fast guided filter");

    let actual = visible_luma_bytes(dst.as_frame(), 5, 5);
    assert!(
        actual[12] < 240,
        "center impulse was not reduced: {actual:?}"
    );
    assert!(
        actual[12] > actual[11],
        "guided response should preserve the impulse as a local maximum: {actual:?}"
    );
    assert!(
        actual[11] > 10,
        "neighboring pixels should receive some smoothing contribution: {actual:?}"
    );
    assert_luma_padding(dst.as_frame(), 5, 5, 0xA5);
}

#[test]
fn fast_guided_filter_metrics_report_native_path_and_retained_scratch() {
    let source = [
        10, 30, 60, 90, 120, 20, 50, 200, 95, 130, 30, 45, 85, 110, 140, 25, 70, 100, 150, 180,
    ];
    let src = luma_src(5, 4, 2, &source);
    let mut dst = luma_dst(5, 4, 3);
    let mut filter = FastGuidedFilter::new(FastGuidedFilterConfig {
        radius: 2,
        epsilon: 64.0,
        subsampling: 2,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Detailed);

    filter
        .apply(FrameToFrameArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .expect("fast guided filter");

    let metrics = filter.metrics();
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.operation_id, CvOperationId::FilterFastGuided);
    assert_eq!(metrics.counters.input_pixels_read, 20);
    assert_eq!(metrics.counters.output_pixels_written, 20);
    assert_eq!(
        metrics.counters.scratch_high_water_bytes,
        filter.scratch_capacity_bytes()
    );
    assert!(filter.retained_capacity_bytes() > 20);
}

#[test]
fn bilateral_metrics_report_path_io_scratch_and_stages() {
    let source = [
        10, 30, 60, 90, 120, 20, 50, 200, 95, 130, 30, 45, 85, 110, 140, 25, 70, 100, 150, 180,
    ];
    let src = luma_src(5, 4, 2, &source);
    let mut dst = luma_dst(5, 4, 3);
    let config = BilateralConfig {
        radius: 1,
        spatial_sigma: 1.25,
        range_sigma: 32.0,
        border: BorderMode::Clamp,
        spatial_support: BilateralSpatialSupport::Square,
    };
    let mut filter = BilateralFilter::new(config).with_metrics_level(CvMetricsLevel::Detailed);

    filter
        .apply(FrameToFrameArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .expect("bilateral");

    let metrics = filter.metrics();
    assert_eq!(
        metrics.operation_id,
        eidos_core::CvOperationId::FilterBilateral
    );
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.input_format, Some(FourCc::R8));
    assert_eq!(metrics.output_format, Some(FourCc::R8));
    assert_eq!(metrics.counters.input_pixels_read, 20);
    assert_eq!(metrics.counters.output_pixels_written, 20);
    assert_eq!(metrics.counters.input_bytes_read, 20);
    assert_eq!(metrics.counters.output_bytes_written, 20);
    assert_eq!(
        metrics.counters.scratch_high_water_bytes,
        filter.scratch_capacity_bytes()
    );
    assert_eq!(
        filter.retained_capacity_bytes(),
        filter.scratch_capacity_bytes()
    );
    assert_eq!(metrics.events[0].kind, CvEventKind::SelectedNativePath);
    assert_eq!(
        metrics
            .stage_timings
            .iter()
            .map(|stage| stage.stage_id)
            .collect::<Vec<_>>(),
        vec![1, 2, 3, 4]
    );
}

#[test]
fn bilateral_rejects_derived_luma_when_native_path_required() {
    let src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("src");
    let mut dst = luma_dst(2, 1, 1);
    let mut filter = BilateralFilter::new(BilateralConfig {
        radius: 1,
        spatial_sigma: 1.0,
        range_sigma: 32.0,
        border: BorderMode::Clamp,
        spatial_support: BilateralSpatialSupport::Square,
    })
    .with_metrics_level(CvMetricsLevel::Summary)
    .with_path_policy(CvPathPolicy::RequireNative);

    assert!(matches!(
        filter.apply(FrameToFrameArgs {
            src: (&src).into(),
            dst: &mut dst,
        }),
        Err(EidosError::OperationFailed { .. })
    ));
    assert_eq!(filter.metrics().selected_path, CvPathKind::Unsupported);
    assert_eq!(filter.metrics().counters.fallback_paths, 1);
    assert_eq!(
        filter.metrics().events[0].kind,
        CvEventKind::PathRejectedByPolicy
    );
}

#[test]
fn bilateral_filter_radius_one_disc_support_matches_clamp_oracle() {
    let source = [
        10, 30, 60, 90, 120, 20, 50, 200, 95, 130, 30, 45, 85, 110, 140, 25, 70, 100, 150, 180,
    ];
    let src = luma_src(5, 4, 2, &source);
    let mut dst = luma_dst(5, 4, 3);
    let config = BilateralConfig {
        radius: 1,
        spatial_sigma: 1.25,
        range_sigma: 32.0,
        border: BorderMode::Clamp,
        spatial_support: BilateralSpatialSupport::Disc,
    };

    BilateralFilter::new(config)
        .apply(FrameToFrameArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .expect("bilateral");

    let actual = visible_luma_bytes(dst.as_frame(), 5, 4);
    let expected = bilateral_clamp_oracle(&source, 5, 4, config);
    for (index, (&actual, &expected)) in actual.iter().zip(&expected).enumerate() {
        assert!(
            actual.abs_diff(expected) <= 1,
            "disc bilateral pixel {index}: actual {actual}, expected {expected}"
        );
    }
}

#[test]
fn bilateral_cached_derived_luma_matches_native_luma() {
    const VALUES: [[u8; 4]; 3] = [[10, 40, 80, 120], [20, 200, 90, 130], [30, 50, 100, 140]];

    let mut native_src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .pattern(FixturePattern::Solid(0))
    .build()
    .expect("native src");
    native_src
        .visible_rows_mut(0)
        .expect("native rows")
        .for_each_row_mut(|y, mut row| row.data().copy_from_slice(&VALUES[y]));
    let mut native_dst = luma_dst(4, 3, 0);
    BilateralFilter::new(BilateralConfig {
        radius: 1,
        spatial_sigma: 1.5,
        range_sigma: 16.0,
        border: BorderMode::Clamp,
        spatial_support: BilateralSpatialSupport::Square,
    })
    .apply(FrameToFrameArgs {
        src: (&native_src).into(),
        dst: &mut native_dst,
    })
    .expect("native bilateral");
    let expected = native_dst
        .as_frame()
        .planes()
        .pop()
        .expect("native dst")
        .data()
        .to_vec();

    for format in [
        FixtureFormat::Yuyv,
        FixtureFormat::Bgr3,
        FixtureFormat::Rgba,
    ] {
        let mut src = FrameFixture::new(FixtureSize {
            width: 4,
            height: 3,
        })
        .format(format)
        .pattern(FixturePattern::Solid(0))
        .build()
        .expect("derived src");
        src.visible_rows_mut(0)
            .expect("derived rows")
            .for_each_row_mut(|y, mut row| match format {
                FixtureFormat::Yuyv => {
                    for (pixel, value) in row.data().chunks_exact_mut(2).zip(VALUES[y]) {
                        pixel[0] = value;
                        pixel[1] = 128;
                    }
                }
                FixtureFormat::Bgr3 => {
                    for (pixel, value) in row.data().chunks_exact_mut(3).zip(VALUES[y]) {
                        pixel.copy_from_slice(&[value, value, value]);
                    }
                }
                FixtureFormat::Rgba => {
                    for (pixel, value) in row.data().chunks_exact_mut(4).zip(VALUES[y]) {
                        pixel.copy_from_slice(&[value, value, value, 255]);
                    }
                }
                _ => unreachable!("test only covers cached derived-luma formats"),
            });
        let mut dst = luma_dst(4, 3, 0);
        let mut op = BilateralFilter::new(BilateralConfig {
            radius: 1,
            spatial_sigma: 1.5,
            range_sigma: 16.0,
            border: BorderMode::Clamp,
            spatial_support: BilateralSpatialSupport::Square,
        });

        op.apply(FrameToFrameArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .expect("derived bilateral");

        let plane = dst.as_frame().planes().pop().expect("derived dst");
        assert_eq!(plane.data(), expected.as_slice());
        assert!(op.scratch_capacity_bytes() >= 3 * 256 * std::mem::size_of::<u32>());
    }
}

#[cfg(feature = "rayon")]
#[test]
fn bilateral_parallel_rows_match_serial_across_supported_luma_sources() {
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
    let config = BilateralConfig {
        radius: 1,
        spatial_sigma: 1.5,
        range_sigma: 16.0,
        border: BorderMode::Clamp,
        spatial_support: BilateralSpatialSupport::Square,
    };
    let formats = [
        (FixtureFormat::R8, CvPathKind::Native),
        (FixtureFormat::Grey, CvPathKind::Native),
        (FixtureFormat::Nv12, CvPathKind::Native),
        (FixtureFormat::Yuyv, CvPathKind::DerivedLuma),
        (FixtureFormat::Rgb3, CvPathKind::DerivedLuma),
        (FixtureFormat::Rgb3FourCc, CvPathKind::DerivedLuma),
        (FixtureFormat::Bgr3, CvPathKind::DerivedLuma),
        (FixtureFormat::Bg24, CvPathKind::DerivedLuma),
        (FixtureFormat::Rgba, CvPathKind::DerivedLuma),
        (FixtureFormat::Bgra, CvPathKind::DerivedLuma),
    ];

    for (index, (format, expected_path)) in formats.into_iter().enumerate() {
        let src = FrameFixture::new(FixtureSize {
            width: WIDTH as u32,
            height: HEIGHT as u32,
        })
        .format(format)
        .stride_padding(7)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0xB1_1A_7E,
            low: 0,
            high: 255,
        })
        .build()
        .expect("bilateral source");
        let source_before = src
            .planes()
            .iter()
            .map(|plane| plane.data().to_vec())
            .collect::<Vec<_>>();
        let output_format = if index % 2 == 0 {
            FixtureFormat::R8
        } else {
            FixtureFormat::Grey
        };
        let mut serial_dst = denoise_luma_dst(WIDTH as u32, HEIGHT as u32, 13, output_format);
        let mut parallel_dst = denoise_luma_dst(WIDTH as u32, HEIGHT as u32, 13, output_format);
        let mut serial = BilateralFilter::new(config).with_metrics_level(CvMetricsLevel::Summary);
        let mut parallel = BilateralFilter::new(config).with_metrics_level(CvMetricsLevel::Summary);

        serial_pool
            .install(|| {
                serial.apply(FrameToFrameArgs {
                    src: (&src).into(),
                    dst: &mut serial_dst,
                })
            })
            .expect("serial bilateral");
        parallel_pool
            .install(|| {
                parallel.apply(FrameToFrameArgs {
                    src: (&src).into(),
                    dst: &mut parallel_dst,
                })
            })
            .expect("parallel bilateral");

        assert_eq!(
            visible_luma_bytes(serial_dst.as_frame(), WIDTH, HEIGHT),
            visible_luma_bytes(parallel_dst.as_frame(), WIDTH, HEIGHT),
            "bilateral mismatch for {format:?}"
        );
        assert_eq!(serial.metrics().selected_path, expected_path);
        assert_eq!(parallel.metrics().selected_path, expected_path);
        // Both executors run the same rows, so they report the same backend.
        assert_eq!(
            parallel.metrics().selected_backend,
            serial.metrics().selected_backend
        );
        assert_eq!(
            serial.metrics().selected_parallelism,
            CvParallelismKind::Serial
        );
        assert_eq!(serial.metrics().worker_threads, 1);
        assert_eq!(
            parallel.metrics().selected_parallelism,
            CvParallelismKind::Rayon
        );
        assert_eq!(parallel.metrics().worker_threads, 2);
        if expected_path == CvPathKind::DerivedLuma {
            let per_worker = WIDTH
                .saturating_mul(3)
                .saturating_add(3usize.saturating_mul(std::mem::size_of::<usize>()));
            assert_eq!(
                parallel.metrics().counters.scratch_high_water_bytes,
                parallel
                    .scratch_capacity_bytes()
                    .saturating_add(per_worker.saturating_mul(2))
            );
        } else {
            assert_eq!(
                parallel.metrics().counters.scratch_high_water_bytes,
                parallel.scratch_capacity_bytes()
            );
        }
        for output_fourcc in [FourCc::R8, FourCc::GREY] {
            let declared = cv_path_declaration(
                BilateralFilter::supported_paths(),
                format.fourcc(),
                output_fourcc,
            )
            .expect("executed bilateral format must be declared");
            assert_eq!(declared.path_kind, expected_path);
            assert_eq!(declared.operation_id, CvOperationId::FilterBilateral);
        }
        let source_after = src
            .planes()
            .iter()
            .map(|plane| plane.data().to_vec())
            .collect::<Vec<_>>();
        assert_eq!(source_after, source_before, "source changed for {format:?}");
        assert_luma_padding(serial_dst.as_frame(), WIDTH, HEIGHT, 0xA5);
        assert_luma_padding(parallel_dst.as_frame(), WIDTH, HEIGHT, 0xA5);
    }
}

#[cfg(feature = "rayon")]
#[test]
fn bilateral_parallel_general_kernel_matches_serial() {
    const WIDTH: usize = 258;
    const HEIGHT: usize = 520;
    let src = FrameFixture::new(FixtureSize {
        width: WIDTH as u32,
        height: HEIGHT as u32,
    })
    .format(FixtureFormat::R8)
    .stride_padding(9)
    .pattern(FixturePattern::DeterministicNoise {
        seed: 0xB1_1A_7F,
        low: 0,
        high: 255,
    })
    .build()
    .expect("general bilateral source");
    let config = BilateralConfig {
        radius: 2,
        spatial_sigma: 2.0,
        range_sigma: 24.0,
        border: BorderMode::Reflect101,
        spatial_support: BilateralSpatialSupport::Disc,
    };
    let mut serial_dst = luma_dst(WIDTH as u32, HEIGHT as u32, 13);
    let mut parallel_dst = luma_dst(WIDTH as u32, HEIGHT as u32, 13);
    let mut serial = BilateralFilter::new(config).with_metrics_level(CvMetricsLevel::Summary);
    let mut parallel = BilateralFilter::new(config).with_metrics_level(CvMetricsLevel::Summary);
    rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .expect("serial pool")
        .install(|| {
            serial.apply(FrameToFrameArgs {
                src: (&src).into(),
                dst: &mut serial_dst,
            })
        })
        .expect("serial general bilateral");
    rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("parallel pool")
        .install(|| {
            parallel.apply(FrameToFrameArgs {
                src: (&src).into(),
                dst: &mut parallel_dst,
            })
        })
        .expect("parallel general bilateral");

    assert_eq!(
        visible_luma_bytes(serial_dst.as_frame(), WIDTH, HEIGHT),
        visible_luma_bytes(parallel_dst.as_frame(), WIDTH, HEIGHT)
    );
    assert_eq!(serial.metrics().selected_backend, CvBackendKind::Scalar);
    assert_eq!(parallel.metrics().selected_backend, CvBackendKind::Scalar);
    assert_eq!(
        serial.metrics().selected_parallelism,
        CvParallelismKind::Serial
    );
    assert_eq!(
        parallel.metrics().selected_parallelism,
        CvParallelismKind::Rayon
    );
    assert_eq!(parallel.metrics().worker_threads, 2);
    assert_luma_padding(serial_dst.as_frame(), WIDTH, HEIGHT, 0xA5);
    assert_luma_padding(parallel_dst.as_frame(), WIDTH, HEIGHT, 0xA5);
}

#[cfg(feature = "rayon")]
#[test]
fn fast_guided_parallel_rows_match_serial_for_native_formats_and_subsampling() {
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

    for (index, format) in [FixtureFormat::R8, FixtureFormat::Grey, FixtureFormat::Nv12]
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
            seed: 0xFA_57_6D,
            low: 0,
            high: 255,
        })
        .build()
        .expect("guided source");
        let source_before = src
            .planes()
            .iter()
            .map(|plane| plane.data().to_vec())
            .collect::<Vec<_>>();

        for subsampling in [1, 3] {
            let config = FastGuidedFilterConfig {
                radius: 6,
                epsilon: 96.0,
                subsampling,
                border: BorderMode::Clamp,
            };
            let output_format = if index % 2 == 0 {
                FixtureFormat::R8
            } else {
                FixtureFormat::Grey
            };
            let mut serial_dst = denoise_luma_dst(WIDTH as u32, HEIGHT as u32, 13, output_format);
            let mut parallel_dst = denoise_luma_dst(WIDTH as u32, HEIGHT as u32, 13, output_format);
            let mut serial =
                FastGuidedFilter::new(config).with_metrics_level(CvMetricsLevel::Summary);
            let mut parallel =
                FastGuidedFilter::new(config).with_metrics_level(CvMetricsLevel::Summary);

            serial_pool
                .install(|| {
                    serial.apply(FrameToFrameArgs {
                        src: (&src).into(),
                        dst: &mut serial_dst,
                    })
                })
                .expect("serial fast guided filter");
            parallel_pool
                .install(|| {
                    parallel.apply(FrameToFrameArgs {
                        src: (&src).into(),
                        dst: &mut parallel_dst,
                    })
                })
                .expect("parallel fast guided filter");

            assert_eq!(
                visible_luma_bytes(serial_dst.as_frame(), WIDTH, HEIGHT),
                visible_luma_bytes(parallel_dst.as_frame(), WIDTH, HEIGHT),
                "guided mismatch for {format:?}, subsampling {subsampling}"
            );
            assert_eq!(serial.metrics().selected_path, CvPathKind::Native);
            assert_eq!(parallel.metrics().selected_path, CvPathKind::Native);
            // The output pass runs full registers over every row.
            let expected_backend = expected_lane_rows_backend(WIDTH, 0, WIDTH);
            assert_eq!(serial.metrics().selected_backend, expected_backend);
            assert_eq!(parallel.metrics().selected_backend, expected_backend);
            assert_eq!(
                serial.metrics().selected_parallelism,
                CvParallelismKind::Serial
            );
            assert_eq!(serial.metrics().worker_threads, 1);
            assert_eq!(
                parallel.metrics().selected_parallelism,
                CvParallelismKind::Rayon
            );
            assert_eq!(parallel.metrics().worker_threads, 2);
            assert_eq!(
                serial.metrics().counters.scratch_high_water_bytes,
                serial.scratch_capacity_bytes()
            );
            assert_eq!(
                parallel.metrics().counters.scratch_high_water_bytes,
                parallel.scratch_capacity_bytes()
            );
            for output_fourcc in [FourCc::R8, FourCc::GREY] {
                let declared = cv_path_declaration(
                    FastGuidedFilter::supported_paths(),
                    format.fourcc(),
                    output_fourcc,
                )
                .expect("executed guided format must be declared");
                assert_eq!(declared.path_kind, CvPathKind::Native);
                assert_eq!(declared.operation_id, CvOperationId::FilterFastGuided);
            }
            assert_luma_padding(serial_dst.as_frame(), WIDTH, HEIGHT, 0xA5);
            assert_luma_padding(parallel_dst.as_frame(), WIDTH, HEIGHT, 0xA5);
        }

        let source_after = src
            .planes()
            .iter()
            .map(|plane| plane.data().to_vec())
            .collect::<Vec<_>>();
        assert_eq!(source_after, source_before, "source changed for {format:?}");
    }
}
