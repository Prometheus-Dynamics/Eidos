use super::*;

#[test]
fn box_blur_radius_zero_copies_luma_to_destination() {
    let src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("src");
    let mut dst = luma_dst(4, 1, 2);

    BoxBlur::new(BlurConfig {
        radius: 0,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("blur");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..4], &[0, 1, 2, 3]);
    assert_eq!(&plane.data()[4..6], &[0xA5, 0xA5]);
}

#[test]
fn box_blur_uses_constant_border() {
    let src = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .pattern(FixturePattern::Solid(90))
    .build()
    .expect("src");
    let mut dst = luma_dst(1, 1, 0);

    BoxBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Constant(0),
    })
    .apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("blur");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..1], &[10]);
}

#[test]
fn box_blur_reuses_row_scratch_for_large_radius() {
    let src = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("src");
    let mut dst = luma_dst(5, 5, 0);
    let mut blur = BoxBlur::new(BlurConfig {
        radius: 2,
        border: BorderMode::Clamp,
    });

    blur.apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("first blur");
    assert_eq!(blur.scratch_capacity_pixels(), 5);

    blur.apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("second blur");
    assert_eq!(blur.scratch_capacity_pixels(), 5);
}

#[test]
fn box_blur_metrics_report_native_path_destination_writes_and_scratch() {
    let src = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("src");
    let mut dst = luma_dst(5, 5, 0);
    let mut blur = BoxBlur::new(BlurConfig {
        radius: 2,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Detailed);

    blur.apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("blur");

    let metrics = blur.metrics();
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.selected_backend, CvBackendKind::ScalarSpecialized);
    assert_eq!(metrics.selected_parallelism, CvParallelismKind::Serial);
    assert_eq!(metrics.worker_threads, 1);
    assert_eq!(metrics.input_format, Some(FourCc::R8));
    assert_eq!(metrics.output_format, Some(FourCc::R8));
    assert_eq!(metrics.counters.input_pixels_read, 25);
    assert_eq!(metrics.counters.output_pixels_written, 25);
    assert_eq!(metrics.counters.input_bytes_read, 25);
    assert_eq!(metrics.counters.output_bytes_written, 25);
    assert!(metrics.counters.scratch_high_water_bytes >= 40);
    assert_eq!(metrics.events[0].kind, CvEventKind::SelectedNativePath);
    assert!(
        metrics
            .events
            .iter()
            .any(|event| event.kind == CvEventKind::ReusedScratch)
    );
}

#[test]
fn box_blur_reads_packed_bgr_luma_without_materializing_gray() {
    let src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("src");
    let mut dst = luma_dst(2, 1, 1);

    BoxBlur::new(BlurConfig {
        radius: 0,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("blur");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..2], &[255, 255]);
    assert_eq!(&plane.data()[2..3], &[0xA5]);
}

#[test]
fn box_blur_metrics_report_derived_luma_and_native_policy_rejection() {
    let src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("src");
    let mut dst = luma_dst(2, 1, 0);
    let mut blur = BoxBlur::new(BlurConfig {
        radius: 0,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Summary);

    blur.apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("blur");

    assert_eq!(blur.metrics().selected_path, CvPathKind::DerivedLuma);
    assert_eq!(
        blur.metrics().events[0].kind,
        CvEventKind::SelectedDerivedLumaPath
    );

    blur.set_path_policy(CvPathPolicy::RequireNative);
    let err = blur
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect_err("derived path should fail when native is required");

    assert!(matches!(err, EidosError::OperationFailed { .. }));
    assert_eq!(blur.metrics().counters.fallback_paths, 1);
    assert_eq!(
        blur.metrics().events[0].kind,
        CvEventKind::PathRejectedByPolicy
    );
}

#[test]
fn box_blur_supported_paths_can_be_queried_without_running() {
    let native =
        cv_path_declaration(BoxBlur::supported_paths(), FourCc::R8, FourCc::R8).expect("native");
    assert_eq!(native.path_kind, CvPathKind::Native);
    assert!(native.expects_scratch);

    let packed =
        cv_path_declaration(BoxBlur::supported_paths(), FourCc::BGR3, FourCc::R8).expect("packed");
    assert_eq!(packed.path_kind, CvPathKind::DerivedLuma);
    assert_eq!(packed.io_shape.input_reads_per_pixel, 3);
    assert_eq!(packed.io_shape.output_writes_per_pixel, 1);
    assert!(!packed.materializes_intermediate);

    assert!(cv_path_declaration(BoxBlur::supported_paths(), FourCc::MJPG, FourCc::R8).is_none());
}

#[test]
fn box_blur_reads_all_first_cut_luma_sources() {
    for format in [
        FixtureFormat::Rgb3,
        FixtureFormat::Rgba,
        FixtureFormat::Bgra,
        FixtureFormat::Nv12,
        FixtureFormat::Yuyv,
    ] {
        let src = FrameFixture::new(FixtureSize {
            width: 2,
            height: 2,
        })
        .format(format)
        .pattern(FixturePattern::Solid(255))
        .build()
        .expect("src");
        let mut dst = luma_dst(2, 2, 1);

        BoxBlur::new(BlurConfig {
            radius: 0,
            border: BorderMode::Clamp,
        })
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("blur");

        let plane = dst.as_frame().planes().pop().expect("dst plane");
        assert_eq!(&plane.data()[0..2], &[255, 255]);
        assert_eq!(&plane.data()[3..5], &[255, 255]);
    }
}

#[test]
fn scalar_block_blurs_match_luma_oracles_for_every_declared_source_layout() {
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
            seed: 0xB1_0C_5A_u32.wrapping_add(index as u32),
            low: 0,
            high: 255,
        })
        .build()
        .expect("blur source");
        let luma = materialized_luma_bytes(&src);
        let destination_format = if index.is_multiple_of(2) {
            FixtureFormat::R8
        } else {
            FixtureFormat::Grey
        };
        let mut box_dst = LumaFrame::from_frame_unchecked(
            FrameFixture::new(FixtureSize {
                width: WIDTH as u32,
                height: HEIGHT as u32,
            })
            .format(destination_format)
            .stride_padding(11)
            .build()
            .expect("box destination"),
        );
        let mut gaussian_dst = LumaFrame::from_frame_unchecked(
            FrameFixture::new(FixtureSize {
                width: WIDTH as u32,
                height: HEIGHT as u32,
            })
            .format(destination_format)
            .stride_padding(13)
            .build()
            .expect("Gaussian destination"),
        );
        let mut box_blur = BoxBlur::new(BlurConfig {
            radius: 1,
            border: BorderMode::Clamp,
        });
        let mut gaussian = GaussianBlur::new(BlurConfig {
            radius: 1,
            border: BorderMode::Clamp,
        });

        box_blur
            .apply(FrameToFrameArgs {
                src: &src,
                dst: &mut box_dst,
            })
            .expect("box blur");
        gaussian
            .apply(FrameToFrameArgs {
                src: &src,
                dst: &mut gaussian_dst,
            })
            .expect("Gaussian blur");

        assert_eq!(
            visible_luma_bytes(box_dst.as_frame(), WIDTH, HEIGHT),
            box_3x3_clamp_oracle(&luma, WIDTH, HEIGHT),
            "box source format {format:?}"
        );
        assert_eq!(
            visible_luma_bytes(gaussian_dst.as_frame(), WIDTH, HEIGHT),
            gaussian_3x3_clamp_oracle(&luma, WIDTH, HEIGHT),
            "Gaussian source format {format:?}"
        );
        assert_luma_padding(box_dst.as_frame(), WIDTH, HEIGHT, 0xA5);
        assert_luma_padding(gaussian_dst.as_frame(), WIDTH, HEIGHT, 0xA5);
    }
}

#[test]
fn scalar_box_3x3_row_pairs_cover_odd_heights_short_rows_and_scratch_reuse() {
    let mut blur = BoxBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Clamp,
    });
    for (width, height) in [(1usize, 1usize), (2, 3), (17, 5), (38, 11), (7, 2)] {
        let values = (0..width * height)
            .map(|index| (index.wrapping_mul(79).wrapping_add(23) & 0xff) as u8)
            .collect::<Vec<_>>();
        let src = luma_src(width as u32, height as u32, 5, &values);
        let mut dst = luma_dst(width as u32, height as u32, 7);

        for _ in 0..2 {
            blur.apply(FrameToFrameArgs {
                src: &src,
                dst: &mut dst,
            })
            .expect("row-pair box blur");
        }

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), width, height),
            box_3x3_clamp_oracle(&values, width, height),
            "{width}x{height}"
        );
        assert_luma_padding(dst.as_frame(), width, height, 0xA5);
    }
}

#[test]
fn scalar_box_3x3_row_pairs_cover_tight_destinations_and_all_source_layouts() {
    const WIDTH: usize = 38;
    let mut blur = BoxBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Clamp,
    });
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
        let height = if format == FixtureFormat::Nv12 {
            12
        } else {
            11
        };
        let src = FrameFixture::new(FixtureSize {
            width: WIDTH as u32,
            height: height as u32,
        })
        .format(format)
        .stride_padding(9)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0xB003_7100_u32.wrapping_add(index as u32),
            low: 0,
            high: 255,
        })
        .build()
        .expect("tight-destination box source");
        let source = materialized_luma_bytes(&src);
        let destination_format = if index.is_multiple_of(2) {
            FixtureFormat::R8
        } else {
            FixtureFormat::Grey
        };
        let mut dst = LumaFrame::from_frame_unchecked(
            FrameFixture::new(FixtureSize {
                width: WIDTH as u32,
                height: height as u32,
            })
            .format(destination_format)
            .build()
            .expect("tight box destination"),
        );

        for _ in 0..2 {
            blur.apply(FrameToFrameArgs {
                src: &src,
                dst: &mut dst,
            })
            .expect("tight-destination row-pair box blur");
        }

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), WIDTH, height),
            box_3x3_clamp_oracle(&source, WIDTH, height),
            "source format {format:?}"
        );
    }
}

#[test]
fn radius_two_contiguous_row_pairs_match_oracle_across_layout_transitions() {
    let general_sizes = [(1, 1), (17, 5), (18, 6), (33, 7)];
    let nv12_sizes = [(2, 2), (18, 6), (34, 8)];
    let yuyv_sizes = [(2, 1), (18, 5), (34, 6)];
    let mut blur = BoxBlur::new(BlurConfig {
        radius: 2,
        border: BorderMode::Clamp,
    });

    for (format_index, format) in [
        FixtureFormat::Rgb3,
        FixtureFormat::R8,
        FixtureFormat::Bgra,
        FixtureFormat::Nv12,
        FixtureFormat::Grey,
        FixtureFormat::Yuyv,
        FixtureFormat::Rgb3FourCc,
        FixtureFormat::Rgba,
        FixtureFormat::Bgr3,
        FixtureFormat::Bg24,
    ]
    .into_iter()
    .enumerate()
    {
        let sizes: &[(u32, u32)] = match format {
            FixtureFormat::Nv12 => &nv12_sizes,
            FixtureFormat::Yuyv => &yuyv_sizes,
            _ => &general_sizes,
        };
        for (shape_index, &(width, height)) in sizes.iter().enumerate() {
            let src = FrameFixture::new(FixtureSize { width, height })
                .format(format)
                .stride_padding(3 + shape_index)
                .pattern(FixturePattern::DeterministicNoise {
                    seed: 0xB005_7100_u32
                        .wrapping_add((format_index as u32) << 12)
                        .wrapping_add(shape_index as u32),
                    low: 0,
                    high: 255,
                })
                .build()
                .expect("box 5x5 contiguous-pair source");
            let source = materialized_luma_bytes(&src);
            let expected = box_clamp_oracle(&source, width as usize, height as usize, 2);

            for output_format in [FixtureFormat::R8, FixtureFormat::Grey] {
                let mut dst = LumaFrame::from_frame_unchecked(
                    FrameFixture::new(FixtureSize { width, height })
                        .format(output_format)
                        .build()
                        .expect("box 5x5 contiguous-pair destination"),
                );
                assert!(
                    dst.as_frame_mut()
                        .try_as_contiguous_visible_plane_mut(0)
                        .expect("inspect contiguous destination")
                        .is_some(),
                    "fixture must exercise the contiguous row-pair route"
                );

                blur.apply(FrameToFrameArgs {
                    src: &src,
                    dst: &mut dst,
                })
                .expect("box 5x5 contiguous-pair blur");

                assert_eq!(
                    visible_luma_bytes(dst.as_frame(), width as usize, height as usize),
                    expected,
                    "{format:?} -> {output_format:?} at {width}x{height}"
                );
                // The lane rows keep five `i16` rows; the scalar row pairs
                // keep six `u16` rows.
                let (rows, sums) = if crate::blur::baseline::box_ring_vector_route::<5>() {
                    (5, blur.horizontal_sums_i16.len())
                } else {
                    (6, blur.horizontal_sums_u16.len())
                };
                assert_eq!(sums, width as usize * rows);
                assert_eq!(blur.horizontal_tags.len(), rows);
                if matches!(
                    format,
                    FixtureFormat::Nv12 | FixtureFormat::R8 | FixtureFormat::Grey
                ) {
                    assert!(blur.luma_ring.is_empty());
                    assert!(blur.luma_tags.is_empty());
                } else {
                    assert_eq!(blur.luma_ring.len(), width as usize * rows);
                    assert_eq!(blur.luma_tags.len(), rows);
                }
            }
        }
    }
}

#[test]
fn radius_two_clamp_blurs_match_exact_oracles_for_every_declared_source_layout() {
    const WIDTH: usize = 38;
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
            seed: 0x5A5A_2000_u32.wrapping_add(index as u32),
            low: 0,
            high: 255,
        })
        .build()
        .expect("radius-two blur source");
        let luma = materialized_luma_bytes(&src);
        let destination_format = if index.is_multiple_of(2) {
            FixtureFormat::R8
        } else {
            FixtureFormat::Grey
        };
        let mut box_dst = LumaFrame::from_frame_unchecked(
            FrameFixture::new(FixtureSize {
                width: WIDTH as u32,
                height: HEIGHT as u32,
            })
            .format(destination_format)
            .stride_padding(7)
            .build()
            .expect("box destination"),
        );
        let mut gaussian_dst = LumaFrame::from_frame_unchecked(
            FrameFixture::new(FixtureSize {
                width: WIDTH as u32,
                height: HEIGHT as u32,
            })
            .format(destination_format)
            .stride_padding(13)
            .build()
            .expect("Gaussian destination"),
        );

        BoxBlur::new(BlurConfig {
            radius: 2,
            border: BorderMode::Clamp,
        })
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut box_dst,
        })
        .expect("radius-two box blur");
        GaussianBlur::new(BlurConfig {
            radius: 2,
            border: BorderMode::Clamp,
        })
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut gaussian_dst,
        })
        .expect("radius-two Gaussian blur");

        assert_eq!(
            visible_luma_bytes(box_dst.as_frame(), WIDTH, HEIGHT),
            box_clamp_oracle(&luma, WIDTH, HEIGHT, 2),
            "box source format {format:?}"
        );
        assert_eq!(
            visible_luma_bytes(gaussian_dst.as_frame(), WIDTH, HEIGHT),
            gaussian_clamp_oracle(&luma, WIDTH, HEIGHT, 2),
            "Gaussian source format {format:?}"
        );
        assert_luma_padding(box_dst.as_frame(), WIDTH, HEIGHT, 0xA5);
        assert_luma_padding(gaussian_dst.as_frame(), WIDTH, HEIGHT, 0xA5);
    }
}

#[test]
fn radius_two_clamp_blurs_cover_short_rows_columns_and_ring_reuse() {
    for (width, height) in [
        (1usize, 1usize),
        (1, 7),
        (2, 3),
        (3, 2),
        (4, 6),
        (5, 4),
        (17, 9),
    ] {
        let values = (0..width * height)
            .map(|index| (index.wrapping_mul(73).wrapping_add(19) & 0xff) as u8)
            .collect::<Vec<_>>();
        let src = luma_src(width as u32, height as u32, 5, &values);
        let mut box_dst = luma_dst(width as u32, height as u32, 3);
        let mut gaussian_dst = luma_dst(width as u32, height as u32, 7);
        let mut box_blur = BoxBlur::new(BlurConfig {
            radius: 2,
            border: BorderMode::Clamp,
        });
        let mut gaussian = GaussianBlur::new(BlurConfig {
            radius: 2,
            border: BorderMode::Clamp,
        });
        for _ in 0..2 {
            box_blur
                .apply(FrameToFrameArgs {
                    src: &src,
                    dst: &mut box_dst,
                })
                .expect("short-row box blur");
            gaussian
                .apply(FrameToFrameArgs {
                    src: &src,
                    dst: &mut gaussian_dst,
                })
                .expect("short-row Gaussian blur");
        }
        assert_eq!(
            visible_luma_bytes(box_dst.as_frame(), width, height),
            box_clamp_oracle(&values, width, height, 2),
            "box {width}x{height}"
        );
        assert_eq!(
            visible_luma_bytes(gaussian_dst.as_frame(), width, height),
            gaussian_clamp_oracle(&values, width, height, 2),
            "Gaussian {width}x{height}"
        );
        assert_luma_padding(box_dst.as_frame(), width, height, 0xA5);
        assert_luma_padding(gaussian_dst.as_frame(), width, height, 0xA5);
    }
}

#[test]
fn radius_two_box_blur_covers_tiny_strided_layouts_and_cross_shape_scratch_reuse() {
    let mut blur = BoxBlur::new(BlurConfig {
        radius: 2,
        border: BorderMode::Clamp,
    });

    for (format_index, format) in [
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
        // NV12 requires even plane geometry and YUYV requires pixel pairs.
        // The remaining layouts deliberately include widths below the kernel
        // diameter, including the single-column clamp case.
        let sizes: &[(usize, usize)] = match format {
            FixtureFormat::Nv12 => &[(2, 2), (2, 8), (4, 2), (6, 4)],
            FixtureFormat::Yuyv => &[(2, 1), (2, 7), (4, 3), (6, 2)],
            _ => &[(1, 1), (1, 7), (2, 3), (3, 2), (4, 6), (5, 4)],
        };

        for (shape_index, &(width, height)) in sizes.iter().enumerate() {
            let src = FrameFixture::new(FixtureSize {
                width: width as u32,
                height: height as u32,
            })
            .format(format)
            .stride_padding(3 + shape_index)
            .pattern(FixturePattern::DeterministicNoise {
                seed: 0xB005_0000_u32
                    .wrapping_add((format_index as u32) << 8)
                    .wrapping_add(shape_index as u32),
                low: 0,
                high: 255,
            })
            .build()
            .expect("tiny radius-two source");
            let source = materialized_luma_bytes(&src);
            let destination_format = if (format_index + shape_index).is_multiple_of(2) {
                FixtureFormat::R8
            } else {
                FixtureFormat::Grey
            };
            let mut dst = LumaFrame::from_frame_unchecked(
                FrameFixture::new(FixtureSize {
                    width: width as u32,
                    height: height as u32,
                })
                .format(destination_format)
                .stride_padding(5 + shape_index)
                .build()
                .expect("tiny radius-two destination"),
            );

            // Repeating each shape and then moving to a differently sized
            // frame catches stale ring tags as well as grow/shrink reuse.
            for _ in 0..2 {
                blur.apply(FrameToFrameArgs {
                    src: &src,
                    dst: &mut dst,
                })
                .expect("tiny radius-two box blur");
            }

            assert_eq!(
                visible_luma_bytes(dst.as_frame(), width, height),
                box_clamp_oracle(&source, width, height, 2),
                "source format {format:?}, shape {width}x{height}"
            );
            assert_luma_padding(dst.as_frame(), width, height, 0xA5);
        }
    }
}

#[test]
fn box_radius_three_clamp_matches_oracle_for_short_rows_and_all_sources() {
    const WIDTH: usize = 18;
    const HEIGHT: usize = 12;
    for (index, format) in [
        FixtureFormat::R8,
        FixtureFormat::Grey,
        FixtureFormat::Nv12,
        FixtureFormat::Yuyv,
        FixtureFormat::Rgb3,
        FixtureFormat::Bgr3,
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
            seed: 0xB007_0000_u32.wrapping_add(index as u32),
            low: 0,
            high: 255,
        })
        .build()
        .expect("radius-three box source");
        let source = materialized_luma_bytes(&src);
        let mut dst = luma_dst(WIDTH as u32, HEIGHT as u32, 7);
        let mut blur = BoxBlur::new(BlurConfig {
            radius: 3,
            border: BorderMode::Clamp,
        });

        for _ in 0..2 {
            blur.apply(FrameToFrameArgs {
                src: &src,
                dst: &mut dst,
            })
            .expect("radius-three box blur");
        }

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), WIDTH, HEIGHT),
            box_clamp_oracle(&source, WIDTH, HEIGHT, 3),
            "source format {format:?}"
        );
        assert_luma_padding(dst.as_frame(), WIDTH, HEIGHT, 0xA5);
    }

    for (width, height) in [(1usize, 1usize), (1, 8), (2, 3), (3, 2), (6, 5), (7, 4)] {
        let values = (0..width * height)
            .map(|index| (index.wrapping_mul(67).wrapping_add(29) & 0xff) as u8)
            .collect::<Vec<_>>();
        let src = luma_src(width as u32, height as u32, 5, &values);
        let mut dst = luma_dst(width as u32, height as u32, 3);

        BoxBlur::new(BlurConfig {
            radius: 3,
            border: BorderMode::Clamp,
        })
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("short radius-three box blur");

        assert_eq!(
            visible_luma_bytes(dst.as_frame(), width, height),
            box_clamp_oracle(&values, width, height, 3),
            "{width}x{height}"
        );
        assert_luma_padding(dst.as_frame(), width, height, 0xA5);
    }
}

#[test]
fn blur_filters_match_full_frame_luma_oracles() {
    let source = [
        3, 17, 29, 43, 61, 71, 83, 97, 109, 127, 139, 149, 163, 181, 193, 211, 223, 227, 239, 251,
    ];
    let src = luma_src(5, 4, 3, &source);

    let mut box_dst = luma_dst(5, 4, 2);
    BoxBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Constant(7),
    })
    .apply(FrameToFrameArgs {
        src: &src,
        dst: &mut box_dst,
    })
    .expect("box blur");
    assert_eq!(
        visible_luma_bytes(box_dst.as_frame(), 5, 4),
        box_blur_oracle(&source, 5, 4, 1, 7)
    );

    let mut gaussian_dst = luma_dst(5, 4, 1);
    GaussianBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: &src,
        dst: &mut gaussian_dst,
    })
    .expect("gaussian blur");
    assert_eq!(
        visible_luma_bytes(gaussian_dst.as_frame(), 5, 4),
        gaussian_3x3_clamp_oracle(&source, 5, 4)
    );

    let median_source = [
        40, 40, 80, 90, 100, 40, 250, 80, 5, 100, 60, 60, 70, 90, 120, 60, 10, 70, 90, 120,
    ];
    let median_src = luma_src(5, 4, 4, &median_source);
    let mut median_dst = luma_dst(5, 4, 3);
    MedianBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: &median_src,
        dst: &mut median_dst,
    })
    .expect("median blur");
    assert_eq!(
        visible_luma_bytes(median_dst.as_frame(), 5, 4),
        median_blur_oracle(&median_source, 5, 4, 1)
    );
}

#[cfg(feature = "rayon")]
#[test]
fn box_blur_parallel_bands_match_oracle_at_seams_tails_stride_and_formats() {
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
            seed: 0xB0_3B_1E,
            low: 0,
            high: 255,
        })
        .build()
        .expect("native luma source");
        let source_rows = src.visible_rows(0).expect("source luma rows");
        let mut source = Vec::with_capacity(WIDTH * HEIGHT);
        for row in source_rows.iter() {
            source.extend_from_slice(row.data());
        }
        let expected = box_3x3_clamp_oracle(&source, WIDTH, HEIGHT);
        let mut serial_dst = luma_dst(WIDTH as u32, HEIGHT as u32, 13);
        let mut parallel_dst = luma_dst(WIDTH as u32, HEIGHT as u32, 13);
        let mut serial = BoxBlur::new(BlurConfig {
            radius: 1,
            border: BorderMode::Clamp,
        })
        .with_metrics_level(CvMetricsLevel::Summary);
        let mut parallel = BoxBlur::new(BlurConfig {
            radius: 1,
            border: BorderMode::Clamp,
        })
        .with_metrics_level(CvMetricsLevel::Summary);

        serial_pool
            .install(|| {
                serial.apply(FrameToFrameArgs {
                    src: &src,
                    dst: &mut serial_dst,
                })
            })
            .expect("serial box blur");
        parallel_pool
            .install(|| {
                parallel.apply(FrameToFrameArgs {
                    src: &src,
                    dst: &mut parallel_dst,
                })
            })
            .expect("parallel box blur");

        let serial_bytes = visible_luma_bytes(serial_dst.as_frame(), WIDTH, HEIGHT);
        let parallel_bytes = visible_luma_bytes(parallel_dst.as_frame(), WIDTH, HEIGHT);
        assert_eq!(serial_bytes, expected, "serial format {format:?}");
        assert_eq!(parallel_bytes, expected, "parallel format {format:?}");
        assert_eq!(
            serial.metrics().selected_parallelism,
            CvParallelismKind::Serial
        );
        assert_eq!(serial.metrics().worker_threads, 1);
        assert_eq!(
            serial.metrics().selected_backend,
            expected_parallel_box_backend()
        );
        assert_eq!(
            parallel.metrics().selected_parallelism,
            CvParallelismKind::Rayon
        );
        assert_eq!(parallel.metrics().worker_threads, 2);
        assert_eq!(
            parallel.metrics().selected_backend,
            expected_parallel_box_backend()
        );
        // Rayon bands keep their rings per worker; the retained serial
        // scratch stays empty.
        assert_eq!(parallel.horizontal_sums_u16.len(), 0);
        let retained_scratch_bytes = (parallel.vertical_sums.len()
            + parallel.horizontal_sums.len())
            * std::mem::size_of::<u32>()
            + parallel.horizontal_sums_u16.len() * std::mem::size_of::<u16>();
        let transient_band_bytes = WIDTH * 3 * std::mem::size_of::<u16>() * 2;
        assert_eq!(
            parallel.metrics().counters.scratch_high_water_bytes,
            retained_scratch_bytes + transient_band_bytes
        );
        assert_luma_padding(parallel_dst.as_frame(), WIDTH, HEIGHT, 0xA5);
    }
}

#[cfg(feature = "rayon")]
#[test]
fn box_blur_auto_fallback_keeps_serial_three_row_ring_below_gate() {
    const WIDTH: usize = 67;
    const HEIGHT: usize = 31;
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("pool");
    let src = FrameFixture::new(FixtureSize {
        width: WIDTH as u32,
        height: HEIGHT as u32,
    })
    .stride_padding(5)
    .pattern(FixturePattern::DeterministicNoise {
        seed: 0xB0_3A_11,
        low: 0,
        high: 255,
    })
    .build()
    .expect("source");
    let source = visible_luma_bytes(&src, WIDTH, HEIGHT);
    let mut dst = luma_dst(WIDTH as u32, HEIGHT as u32, 9);
    let mut blur = BoxBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Summary);

    pool.install(|| {
        blur.apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
    })
    .expect("box blur");

    assert_eq!(
        blur.metrics().selected_parallelism,
        CvParallelismKind::Serial
    );
    assert_eq!(blur.metrics().worker_threads, 1);
    // The u16 ring backs the vector-feature route; builds without one take
    // the scalar ring and leave it unallocated.
    let vector_ring = cfg!(any(
        feature = "simd",
        all(
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64")
        ),
        all(feature = "neon", target_arch = "aarch64")
    ));
    assert_eq!(
        blur.horizontal_sums_u16.len(),
        if vector_ring { WIDTH * 3 } else { 0 }
    );
    assert_eq!(
        visible_luma_bytes(dst.as_frame(), WIDTH, HEIGHT),
        box_3x3_clamp_oracle(&source, WIDTH, HEIGHT)
    );
    assert_luma_padding(dst.as_frame(), WIDTH, HEIGHT, 0xA5);
}

fn box_3x3_clamp_oracle(src: &[u8], width: usize, height: usize) -> Vec<u8> {
    let mut out = vec![0; width * height];
    for y in 0..height {
        for x in 0..width {
            let mut sum = 0u16;
            for dy in -1isize..=1 {
                let yy = (y as isize + dy).clamp(0, height as isize - 1) as usize;
                for dx in -1isize..=1 {
                    let xx = (x as isize + dx).clamp(0, width as isize - 1) as usize;
                    sum += u16::from(src[yy * width + xx]);
                }
            }
            out[y * width + x] = ((sum + 4) / 9) as u8;
        }
    }
    out
}

/// The vertical pass writes the output, so it sets the backend; the AVX2/SSE2
/// horizontal pass on x86 is auxiliary.
#[cfg(all(feature = "rayon", feature = "neon", target_arch = "aarch64"))]
fn expected_parallel_box_backend() -> CvBackendKind {
    CvBackendKind::Neon
}

#[cfg(all(feature = "rayon", not(all(feature = "neon", target_arch = "aarch64"))))]
fn expected_parallel_box_backend() -> CvBackendKind {
    #[cfg(feature = "simd")]
    if eidos_frame::row_kernels::simd::is_hardware_accelerated() {
        return CvBackendKind::PortableSimd;
    }
    CvBackendKind::ScalarSpecialized
}

#[test]
fn box_3x3_derived_luma_matches_oracle_for_every_width_and_reports_its_backend() {
    let formats = [
        FixtureFormat::Yuyv,
        FixtureFormat::Rgb3,
        FixtureFormat::Bgr3,
        FixtureFormat::Bg24,
        FixtureFormat::Rgba,
        FixtureFormat::Bgra,
    ];
    let sizes =
        (1..=70u32)
            .map(|width| (width, 1 + width % 5))
            .chain([(1, 6), (130, 7), (1037, 4)]);
    for (width, height) in sizes {
        for (format_index, format) in formats.into_iter().enumerate() {
            if format == FixtureFormat::Yuyv && width % 2 == 1 {
                continue;
            }
            for pattern in [
                FixturePattern::DeterministicNoise {
                    seed: 0xB0C5_0000 ^ width << 4 ^ height ^ format_index as u32,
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
                    .expect("derived box source");
                let luma = materialized_luma_bytes(&src);
                let mut dst = luma_dst(width, height, 5);
                let mut blur = BoxBlur::new(BlurConfig {
                    radius: 1,
                    border: BorderMode::Clamp,
                })
                .with_metrics_level(CvMetricsLevel::Summary);
                blur.apply(FrameToFrameArgs {
                    src: &src,
                    dst: &mut dst,
                })
                .expect("derived box blur");
                assert_eq!(
                    visible_luma_bytes(dst.as_frame(), width as usize, height as usize),
                    box_clamp_oracle(&luma, width as usize, height as usize, 1),
                    "{format:?} {width}x{height}"
                );
                assert_luma_padding(dst.as_frame(), width as usize, height as usize, 0xA5);
                let expected = if cfg!(any(feature = "simd", feature = "x86", feature = "neon")) {
                    expected_lane_rows_backend(
                        width as usize,
                        1,
                        (width as usize).saturating_sub(1),
                    )
                } else {
                    CvBackendKind::ScalarSpecialized
                };
                assert_eq!(
                    blur.metrics().selected_backend,
                    expected,
                    "{format:?} {width}x{height} backend"
                );
            }
        }
    }
}
