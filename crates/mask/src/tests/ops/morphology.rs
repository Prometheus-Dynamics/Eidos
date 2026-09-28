use super::*;

#[test]
fn morphology_erodes_and_dilates_padded_masks() {
    let src = FrameFixture::new(FixtureSize {
        width: 5,
        height: 3,
    })
    .pattern(FixturePattern::Checkerboard {
        tile: 10,
        low: 255,
        high: 255,
    })
    .build_mask()
    .expect("src");
    let mut eroded = FrameFixture::new(FixtureSize {
        width: 5,
        height: 3,
    })
    .stride_padding(2)
    .build_mask()
    .expect("eroded");
    let mut dilated = FrameFixture::new(FixtureSize {
        width: 5,
        height: 3,
    })
    .stride_padding(2)
    .build_mask()
    .expect("dilated");

    Morphology::new(MorphologyConfig {
        op: MorphologyOp::Erode,
        radius: 1,
    })
    .apply(MorphologyArgs {
        src: &src,
        dst: &mut eroded,
    })
    .expect("erode");
    Morphology::new(MorphologyConfig {
        op: MorphologyOp::Dilate,
        radius: 1,
    })
    .apply(MorphologyArgs {
        src: &eroded,
        dst: &mut dilated,
    })
    .expect("dilate");

    let eroded_plane = eroded.as_frame().planes().pop().expect("eroded plane");
    assert_eq!(&eroded_plane.data()[0..5], &[0, 0, 0, 0, 0]);
    assert_eq!(&eroded_plane.data()[7..12], &[0, 255, 255, 255, 0]);
    assert_eq!(&eroded_plane.data()[14..19], &[0, 0, 0, 0, 0]);
    assert_eq!(&eroded_plane.data()[5..7], &[0xA5, 0xA5]);

    let dilated_plane = dilated.as_frame().planes().pop().expect("dilated plane");
    assert_eq!(&dilated_plane.data()[0..5], &[255, 255, 255, 255, 255]);
    assert_eq!(&dilated_plane.data()[7..12], &[255, 255, 255, 255, 255]);
    assert_eq!(&dilated_plane.data()[14..19], &[255, 255, 255, 255, 255]);
    assert_eq!(&dilated_plane.data()[5..7], &[0xA5, 0xA5]);
}

#[test]
fn morphology_supports_cross_ellipse_and_binary_kernels() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("src");
    src.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[2] = 255;
            if y == 2 {
                row.data().fill(255);
            }
        });
    let mut cross = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("cross");
    let mut ellipse = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("ellipse");
    let mut binary = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("binary");

    let mut morph = Morphology::new(MorphologyConfig {
        op: MorphologyOp::Erode,
        radius: 1,
    });
    morph
        .apply_kernel(
            MorphologyArgs {
                src: &src,
                dst: &mut cross,
            },
            &MorphologyKernelConfig {
                op: MorphologyOp::Erode,
                kernel: MorphologyKernel::cross(1),
            },
        )
        .expect("cross erode");
    assert_eq!(
        cross
            .as_frame()
            .visible_rows(0)
            .unwrap()
            .row(2)
            .unwrap()
            .data()[2],
        255
    );
    assert_eq!(
        cross
            .as_frame()
            .visible_rows(0)
            .unwrap()
            .row(1)
            .unwrap()
            .data()[2],
        0
    );

    morph
        .apply_kernel(
            MorphologyArgs {
                src: &src,
                dst: &mut ellipse,
            },
            &MorphologyKernelConfig {
                op: MorphologyOp::Dilate,
                kernel: MorphologyKernel::ellipse(1),
            },
        )
        .expect("ellipse dilate");
    assert_eq!(
        ellipse
            .as_frame()
            .visible_rows(0)
            .unwrap()
            .row(1)
            .unwrap()
            .data()[2],
        255
    );

    morph
        .apply_kernel(
            MorphologyArgs {
                src: &src,
                dst: &mut binary,
            },
            &MorphologyKernelConfig {
                op: MorphologyOp::Erode,
                kernel: MorphologyKernel::Binary {
                    width: 3,
                    height: 3,
                    anchor_x: 1,
                    anchor_y: 1,
                    values: vec![0, 1, 0, 1, 1, 1, 0, 1, 0],
                },
            },
        )
        .expect("binary erode");
    assert_eq!(
        binary
            .as_frame()
            .visible_rows(0)
            .unwrap()
            .row(2)
            .unwrap()
            .data()[2],
        255
    );
}

#[test]
fn configurable_morphology_reuses_kernel_offset_storage() {
    let src = mask_frame(5, 5, 0, &[255; 25]);
    let mut dst = mask_frame(5, 5, 0, &[0; 25]);
    let mut morph = Morphology::new(MorphologyConfig {
        op: MorphologyOp::Erode,
        radius: 1,
    });

    morph
        .apply_kernel(
            MorphologyArgs {
                src: &src,
                dst: &mut dst,
            },
            &MorphologyKernelConfig {
                op: MorphologyOp::Erode,
                kernel: MorphologyKernel::rect(2),
            },
        )
        .expect("large kernel");
    let capacity = morph.kernel_offsets.capacity();

    morph
        .apply_kernel(
            MorphologyArgs {
                src: &src,
                dst: &mut dst,
            },
            &MorphologyKernelConfig {
                op: MorphologyOp::Dilate,
                kernel: MorphologyKernel::cross(1),
            },
        )
        .expect("small kernel");

    assert_eq!(morph.kernel_offsets.capacity(), capacity);
}

#[test]
fn rectangular_morphology_modes_match_full_mask_oracles() {
    let source = [
        0, 0, 255, 0, 0, 0, 0, 0, 255, 255, 255, 0, 255, 0, 255, 255, 255, 255, 255, 0, 0, 0, 255,
        255, 255, 0, 0, 0, 0, 0, 255, 0, 0, 0, 0,
    ];
    let src = mask_frame(7, 5, 2, &source);
    let ops = [
        MorphologyOp::Erode,
        MorphologyOp::Dilate,
        MorphologyOp::Open,
        MorphologyOp::Close,
        MorphologyOp::Gradient,
        MorphologyOp::TopHat,
        MorphologyOp::BlackHat,
    ];

    for op in ops {
        let mut dst = mask_frame(7, 5, 3, &[0; 35]);
        Morphology::new(MorphologyConfig { op, radius: 1 })
            .apply(MorphologyArgs {
                src: &src,
                dst: &mut dst,
            })
            .expect("morphology");

        assert_eq!(
            visible_mask_bytes(&dst, 7, 5),
            morphology_rect_oracle(&source, 7, 5, op, 1),
            "op {op:?}"
        );
    }
}

#[test]
fn radius1_morphology_matches_nonzero_oracles_at_word_tails_for_native_formats() {
    const OPS: [MorphologyOp; 5] = [
        MorphologyOp::Erode,
        MorphologyOp::Dilate,
        MorphologyOp::Open,
        MorphologyOp::Close,
        MorphologyOp::Gradient,
    ];
    const WIDTHS: [usize; 11] = [3, 7, 9, 10, 17, 18, 19, 31, 32, 33, 49];
    const HEIGHT: usize = 9;

    for src_format in [FixtureFormat::R8, FixtureFormat::Grey] {
        for dst_format in [FixtureFormat::R8, FixtureFormat::Grey] {
            for width in WIDTHS {
                for arbitrary_nonzero in [false, true] {
                    let size = FixtureSize {
                        width: width as u32,
                        height: HEIGHT as u32,
                    };
                    let mut src = native_mask(src_format, size, 3, FixturePattern::Solid(0));
                    src.as_frame_mut()
                        .visible_rows_mut(0)
                        .expect("source rows")
                        .for_each_row_mut(|y, mut row| {
                            for (x, value) in row.data()[..width].iter_mut().enumerate() {
                                let active = (x + y * 3) % 13 != 0
                                    && !((x + 2 * y) % 17 == 0 && x > 1 && y > 1);
                                *value = if !active {
                                    0
                                } else if arbitrary_nonzero {
                                    [1, 2, 3, 17, 127, 128, 254, 255][(x + y * 5) % 8]
                                } else {
                                    255
                                };
                            }
                        });
                    let source = visible_mask_bytes(&src, width, HEIGHT);

                    for op in OPS {
                        let mut dst = native_mask(dst_format, size, 5, FixturePattern::Solid(0x33));
                        Morphology::new(MorphologyConfig { op, radius: 1 })
                            .apply(MorphologyArgs {
                                src: &src,
                                dst: &mut dst,
                            })
                            .expect("radius-1 morphology");

                        assert_eq!(
                            visible_mask_bytes(&dst, width, HEIGHT),
                            morphology_rect_oracle(&source, width, HEIGHT, op, 1),
                            "src={src_format:?} dst={dst_format:?} width={width} arbitrary_nonzero={arbitrary_nonzero} op={op:?}"
                        );
                        assert_mask_padding(&src, width, HEIGHT, 3);
                        assert_mask_padding(&dst, width, HEIGHT, 5);
                    }
                }
            }
        }
    }
}

#[test]
fn separable_rect_radius2_morphology_matches_full_mask_oracles() {
    let source = [
        0, 0, 255, 0, 0, 255, 0, 0, 255, 255, 255, 0, 255, 0, 255, 255, 255, 255, 255, 0, 0, 0,
        255, 255, 255, 0, 0, 255, 0, 255, 255, 0, 0, 0, 0, 255, 0, 255, 255, 0, 0, 0,
    ];
    let src = mask_frame(7, 6, 2, &source);

    for op in [MorphologyOp::Erode, MorphologyOp::Dilate] {
        let mut morphology = Morphology::new(MorphologyConfig { op, radius: 2 });
        let mut dst = mask_frame(7, 6, 3, &[0xA5; 42]);
        morphology
            .apply(MorphologyArgs {
                src: &src,
                dst: &mut dst,
            })
            .expect("separable morphology");

        assert_eq!(
            visible_mask_bytes(&dst, 7, 6),
            morphology_rect_oracle(&source, 7, 6, op, 2),
            "op {op:?}"
        );
        assert_mask_padding(&dst, 7, 6, 3);
        assert!(morphology.scratch_capacity_bytes() >= 7 * 6);
    }
}

#[test]
fn radius2_morphology_matches_nonzero_oracles_at_word_tails_for_native_formats() {
    const OPS: [MorphologyOp; 5] = [
        MorphologyOp::Erode,
        MorphologyOp::Dilate,
        MorphologyOp::Open,
        MorphologyOp::Close,
        MorphologyOp::Gradient,
    ];
    const WIDTHS: [usize; 17] = [1, 2, 3, 4, 5, 7, 9, 10, 11, 12, 13, 17, 18, 19, 31, 32, 33];
    const HEIGHTS: [usize; 7] = [1, 2, 3, 4, 5, 6, 9];

    for src_format in [FixtureFormat::R8, FixtureFormat::Grey] {
        for dst_format in [FixtureFormat::R8, FixtureFormat::Grey] {
            for height in HEIGHTS {
                for width in WIDTHS {
                    for arbitrary_nonzero in [false, true] {
                        let size = FixtureSize {
                            width: width as u32,
                            height: height as u32,
                        };
                        let mut src = native_mask(src_format, size, 3, FixturePattern::Solid(0));
                        src.as_frame_mut()
                            .visible_rows_mut(0)
                            .expect("source rows")
                            .for_each_row_mut(|y, mut row| {
                                for (x, value) in row.data()[..width].iter_mut().enumerate() {
                                    let active = (x * 7 + y * 3) % 11 != 0
                                        && !((x + 5 * y) % 17 == 0 && x > 1 && y > 1);
                                    *value = if !active {
                                        0
                                    } else if arbitrary_nonzero {
                                        [1, 2, 3, 17, 127, 128, 254, 255][(x * 3 + y * 5) % 8]
                                    } else {
                                        255
                                    };
                                }
                            });
                        let source = visible_mask_bytes(&src, width, height);

                        for op in OPS {
                            let mut dst =
                                native_mask(dst_format, size, 5, FixturePattern::Solid(0x33));
                            Morphology::new(MorphologyConfig { op, radius: 2 })
                                .apply(MorphologyArgs {
                                    src: &src,
                                    dst: &mut dst,
                                })
                                .expect("radius-2 morphology");

                            assert_eq!(
                                visible_mask_bytes(&dst, width, height),
                                morphology_rect_oracle(&source, width, height, op, 2),
                                "src={src_format:?} dst={dst_format:?} width={width} height={height} arbitrary_nonzero={arbitrary_nonzero} op={op:?}"
                            );
                            assert_mask_padding(&src, width, height, 3);
                            assert_mask_padding(&dst, width, height, 5);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn packed_radius2_morphology_matches_all_op_oracles_formats_and_route_metrics() {
    assert_packed_rect_morphology(2);
}

#[cfg(not(any(feature = "rayon", feature = "simd", feature = "neon", feature = "x86")))]
#[test]
fn packed_radius1_morphology_matches_all_op_oracles_formats_and_route_metrics() {
    assert_packed_rect_morphology(1);
}

fn assert_packed_rect_morphology(radius: usize) {
    const OPS: [MorphologyOp; 7] = [
        MorphologyOp::Erode,
        MorphologyOp::Dilate,
        MorphologyOp::Open,
        MorphologyOp::Close,
        MorphologyOp::Gradient,
        MorphologyOp::TopHat,
        MorphologyOp::BlackHat,
    ];
    const WIDTH: usize = 129;
    const HEIGHT: usize = 129;
    let size = FixtureSize {
        width: WIDTH as u32,
        height: HEIGHT as u32,
    };

    for src_format in [FixtureFormat::R8, FixtureFormat::Grey] {
        let mut src = native_mask(src_format, size, 3, FixturePattern::Solid(0));
        src.as_frame_mut()
            .visible_rows_mut(0)
            .expect("source rows")
            .for_each_row_mut(|y, mut row| {
                for (x, value) in row.data()[..WIDTH].iter_mut().enumerate() {
                    let active = (x * 17 + y * 31) % 19 != 0
                        && !((x * 5 + y * 7) % 23 == 3 && x > 1 && y > 1);
                    *value = if active {
                        [1, 2, 3, 17, 127, 128, 254, 255][(x * 3 + y * 5) % 8]
                    } else {
                        0
                    };
                }
            });
        let source = visible_mask_bytes(&src, WIDTH, HEIGHT);

        for op in OPS {
            let expected = morphology_rect_oracle(&source, WIDTH, HEIGHT, op, radius);
            for dst_format in [FixtureFormat::R8, FixtureFormat::Grey] {
                let mut dst = native_mask(dst_format, size, 5, FixturePattern::Solid(0x33));
                let mut morphology = Morphology::new(MorphologyConfig { op, radius })
                    .with_metrics_level(CvMetricsLevel::Summary);
                morphology
                    .apply(MorphologyArgs {
                        src: &src,
                        dst: &mut dst,
                    })
                    .expect("packed scalar morphology");

                assert_eq!(
                    visible_mask_bytes(&dst, WIDTH, HEIGHT),
                    expected,
                    "src={src_format:?} dst={dst_format:?} radius={radius} op={op:?}"
                );
                assert_mask_padding(&src, WIDTH, HEIGHT, 3);
                assert_mask_padding(&dst, WIDTH, HEIGHT, 5);
                assert!(morphology.temp_a.is_none());
                assert!(morphology.temp_b.is_none());
                if matches!(op, MorphologyOp::Erode | MorphologyOp::Dilate) {
                    // Single rect passes use the separable byte route.
                    assert_eq!(morphology.packed_src.width(), 0);
                    assert_eq!(morphology.scratch_capacity_bytes(), 0);
                } else {
                    assert_eq!(morphology.packed_src.width(), WIDTH as u32);
                    assert_eq!(morphology.packed_src.height(), HEIGHT as u32);
                    assert!(morphology.scratch_capacity_bytes() >= WIDTH * HEIGHT / 8 * 2);
                }
                // Separable byte rows run on the vector layer; packed ops
                // are scalar.
                let expected_backend = if matches!(op, MorphologyOp::Erode | MorphologyOp::Dilate) {
                    crate::luma_vector::native_or_scalar_backend()
                } else {
                    eidos_core::CvBackendKind::ScalarSpecialized
                };
                assert_eq!(morphology.metrics().selected_backend, expected_backend);
                assert_eq!(
                    morphology.metrics().selected_parallelism,
                    CvParallelismKind::Serial
                );
                assert_eq!(morphology.metrics().worker_threads, 1);
            }
        }
    }
}

#[test]
fn packed_radius2_route_obeys_geometry_thresholds_in_all_feature_profiles() {
    let cases = [
        (63usize, 261usize, 2usize, false),
        (64, 255, 2, false),
        (64, 256, 2, true),
        (64, 256, 3, false),
    ];

    for (width, height, radius, expect_packed) in cases {
        let size = FixtureSize {
            width: width as u32,
            height: height as u32,
        };
        let mut src = native_mask(
            FixtureFormat::R8,
            size,
            3,
            FixturePattern::DeterministicNoise {
                seed: 0x5032_524f,
                low: 0,
                high: 255,
            },
        );
        binarize_mask(&mut src, 128);
        let mut dst = native_mask(FixtureFormat::Grey, size, 5, FixturePattern::Solid(0x33));
        let mut morphology = Morphology::new(MorphologyConfig {
            op: MorphologyOp::Open,
            radius,
        })
        .with_metrics_level(CvMetricsLevel::Summary);

        morphology
            .apply(MorphologyArgs {
                src: &src,
                dst: &mut dst,
            })
            .expect("geometry-gated morphology");

        assert_eq!(
            morphology.packed_src.width() != 0,
            expect_packed,
            "width={width} height={height} radius={radius}"
        );
        assert_eq!(
            morphology.temp_a.is_none(),
            expect_packed,
            "width={width} height={height} radius={radius}"
        );
        if expect_packed {
            assert_eq!(morphology.packed_src.width(), width as u32);
            assert_eq!(morphology.packed_src.height(), height as u32);
            assert_eq!(
                morphology.metrics().selected_backend,
                eidos_core::CvBackendKind::ScalarSpecialized
            );
            assert_eq!(
                morphology.metrics().selected_parallelism,
                CvParallelismKind::Serial
            );
            assert_eq!(morphology.metrics().worker_threads, 1);
        }
    }
}

#[test]
fn configurable_rect_radius2_uses_the_packed_scalar_route() {
    const WIDTH: usize = 129;
    const HEIGHT: usize = 129;
    let size = FixtureSize {
        width: WIDTH as u32,
        height: HEIGHT as u32,
    };
    let mut src = native_mask(
        FixtureFormat::Grey,
        size,
        3,
        FixturePattern::DeterministicNoise {
            seed: 0x5245_4354,
            low: 0,
            high: 255,
        },
    );
    binarize_mask(&mut src, 128);
    let source = visible_mask_bytes(&src, WIDTH, HEIGHT);
    let mut dst = native_mask(FixtureFormat::R8, size, 5, FixturePattern::Solid(0x33));
    let mut morphology = Morphology::new(MorphologyConfig {
        op: MorphologyOp::Gradient,
        radius: 2,
    })
    .with_metrics_level(CvMetricsLevel::Summary);
    let config = MorphologyKernelConfig {
        op: MorphologyOp::Gradient,
        kernel: MorphologyKernel::rect(2),
    };

    morphology
        .apply_kernel(
            MorphologyArgs {
                src: &src,
                dst: &mut dst,
            },
            &config,
        )
        .expect("configurable packed radius-2 morphology");

    assert_eq!(
        visible_mask_bytes(&dst, WIDTH, HEIGHT),
        morphology_rect_oracle(&source, WIDTH, HEIGHT, MorphologyOp::Gradient, 2)
    );
    assert_eq!(morphology.packed_src.width(), WIDTH as u32);
    assert!(morphology.temp_a.is_none());
    assert!(morphology.temp_b.is_none());
    assert_eq!(
        morphology.metrics().selected_backend,
        eidos_core::CvBackendKind::ScalarSpecialized
    );
    assert_eq!(
        morphology.metrics().selected_parallelism,
        CvParallelismKind::Serial
    );
    assert_eq!(morphology.metrics().worker_threads, 1);
}

#[test]
fn van_herk_gil_werman_rect_morphology_matches_oracles_across_fixture_patterns() {
    let width = 17usize;
    let height = 13usize;
    let size = FixtureSize {
        width: width as u32,
        height: height as u32,
    };
    let patterns = [
        (
            "gradient",
            FixturePattern::SubpixelGradient {
                origin: 17,
                x_step: 19,
                y_step: 23,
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
                rows: 3,
                cols: 3,
                spacing: 5,
                dot_radius: 1,
                foreground: 255,
                background: 0,
            },
        ),
        (
            "dense",
            FixturePattern::Checkerboard {
                tile: 2,
                low: 0,
                high: 255,
            },
        ),
        (
            "equal_rows",
            FixturePattern::SubpixelGradient {
                origin: 31,
                x_step: 0,
                y_step: 29,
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

    for radius in [2usize, 3, 4] {
        for op in [MorphologyOp::Erode, MorphologyOp::Dilate] {
            for (pattern_name, pattern) in patterns {
                let mut src = FrameFixture::new(size)
                    .stride_padding(2)
                    .pattern(pattern)
                    .build_mask()
                    .expect("source");
                binarize_mask(&mut src, 128);
                let source = visible_mask_bytes(&src, width, height);
                let mut dst = FrameFixture::new(size)
                    .stride_padding(3)
                    .pattern(FixturePattern::Solid(0xA5))
                    .build_mask()
                    .expect("dst");
                let mut morphology = Morphology::new(MorphologyConfig { op, radius });

                morphology
                    .apply(MorphologyArgs {
                        src: &src,
                        dst: &mut dst,
                    })
                    .expect("morphology");

                assert_eq!(
                    visible_mask_bytes(&dst, width, height),
                    morphology_rect_oracle(&source, width, height, op, radius),
                    "{pattern_name} {op:?} radius {radius}"
                );
                assert_mask_padding(&dst, width, height, 3);
                assert!(morphology.scratch_capacity_bytes() >= width * height);
            }
        }
    }
}

#[test]
fn compound_morphology_reuses_temp_masks_between_frames() {
    let first = mask_frame(
        7,
        5,
        2,
        &[
            0, 0, 255, 0, 0, 0, 0, 0, 255, 255, 255, 0, 255, 0, 255, 255, 255, 255, 255, 0, 0, 0,
            255, 255, 255, 0, 0, 0, 0, 0, 255, 0, 0, 0, 0,
        ],
    );
    let second = mask_frame(
        7,
        5,
        2,
        &[
            0, 0, 0, 0, 0, 0, 0, 0, 255, 255, 255, 0, 0, 0, 0, 255, 255, 255, 0, 0, 0, 0, 255, 255,
            255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ],
    );
    let mut dst = mask_frame(7, 5, 2, &[0; 35]);
    let mut morphology = Morphology::new(MorphologyConfig {
        op: MorphologyOp::BlackHat,
        radius: 1,
    });

    morphology
        .apply(MorphologyArgs {
            src: &first,
            dst: &mut dst,
        })
        .expect("first blackhat");
    let temp_a_ptr = morphology
        .temp_a
        .as_ref()
        .and_then(|mask| mask.as_frame().planes().pop())
        .map(|plane| plane.data().as_ptr())
        .expect("temp a");
    let temp_b_ptr = morphology
        .temp_b
        .as_ref()
        .and_then(|mask| mask.as_frame().planes().pop())
        .map(|plane| plane.data().as_ptr())
        .expect("temp b");

    morphology
        .apply(MorphologyArgs {
            src: &second,
            dst: &mut dst,
        })
        .expect("second blackhat");

    assert_eq!(
        morphology
            .temp_a
            .as_ref()
            .and_then(|mask| mask.as_frame().planes().pop())
            .map(|plane| plane.data().as_ptr()),
        Some(temp_a_ptr)
    );
    assert_eq!(
        morphology
            .temp_b
            .as_ref()
            .and_then(|mask| mask.as_frame().planes().pop())
            .map(|plane| plane.data().as_ptr()),
        Some(temp_b_ptr)
    );
}

#[test]
fn morphology_declares_native_mask_formats_and_reports_scalar_serial_route() {
    let paths = Morphology::supported_paths();
    assert_eq!(paths.len(), 4);
    for input in [eidos_core::FourCc::R8, eidos_core::FourCc::GREY] {
        for output in [eidos_core::FourCc::R8, eidos_core::FourCc::GREY] {
            assert!(paths.iter().any(|path| {
                path.input_format == input
                    && path.output_format == output
                    && path.path_kind == CvPathKind::Native
            }));
        }
    }

    let src = native_mask(
        FixtureFormat::Grey,
        FixtureSize {
            width: 17,
            height: 7,
        },
        3,
        FixturePattern::Checkerboard {
            tile: 2,
            low: 0,
            high: 255,
        },
    );
    let mut dst = native_mask(
        FixtureFormat::R8,
        FixtureSize {
            width: 17,
            height: 7,
        },
        5,
        FixturePattern::Solid(0),
    );
    let mut morphology = Morphology::new(MorphologyConfig {
        op: MorphologyOp::Dilate,
        radius: 1,
    })
    .with_metrics_level(CvMetricsLevel::Summary);
    morphology
        .apply(MorphologyArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("morphology");

    assert_eq!(morphology.metrics().selected_path, CvPathKind::Native);
    assert_eq!(
        morphology.metrics().selected_backend,
        eidos_core::CvBackendKind::ScalarSpecialized
    );
    assert_eq!(
        morphology.metrics().selected_parallelism,
        CvParallelismKind::Serial
    );
    assert_eq!(morphology.metrics().worker_threads, 1);
}

#[test]
fn grayscale_morphology_3x3_preserves_extrema_and_border_contract() {
    let size = FixtureSize {
        width: 19,
        height: 11,
    };
    let src = FrameFixture::new(size)
        .format(FixtureFormat::Grey)
        .stride_padding(3)
        .pattern(FixturePattern::SubpixelGradient {
            origin: 17,
            x_step: 19,
            y_step: 23,
        })
        .build()
        .expect("src");
    let source = visible_frame_values(&src, size.width as usize, size.height as usize);

    for op in [
        GrayscaleMorphology3x3Op::Erode,
        GrayscaleMorphology3x3Op::Dilate,
        GrayscaleMorphology3x3Op::Gradient,
    ] {
        let mut dst = FrameFixture::new(size)
            .format(FixtureFormat::R8)
            .stride_padding(7)
            .pattern(FixturePattern::Solid(0))
            .build()
            .expect("dst");
        let mut morphology = GrayscaleMorphology3x3::new(GrayscaleMorphology3x3Config { op })
            .with_metrics_level(CvMetricsLevel::Summary);
        morphology
            .apply(GrayscaleMorphology3x3Args {
                src: &src,
                dst: &mut dst,
            })
            .expect("grayscale morphology");

        assert_eq!(
            visible_frame_values(&dst, size.width as usize, size.height as usize),
            grayscale_morphology_oracle(&source, size.width as usize, size.height as usize, op,),
            "op {op:?}"
        );
        assert_eq!(
            morphology.metrics().selected_backend,
            eidos_core::CvBackendKind::ScalarSpecialized
        );
        assert_eq!(
            morphology.metrics().selected_parallelism,
            CvParallelismKind::Serial
        );
    }
}

#[test]
fn grayscale_morphology_3x3_matches_tiny_padded_aliases_and_preserves_source() {
    const FORMATS: [FixtureFormat; 2] = [FixtureFormat::R8, FixtureFormat::Grey];
    const OPS: [GrayscaleMorphology3x3Op; 3] = [
        GrayscaleMorphology3x3Op::Erode,
        GrayscaleMorphology3x3Op::Dilate,
        GrayscaleMorphology3x3Op::Gradient,
    ];

    for width in 1..=7 {
        for height in 1..=7 {
            let size = FixtureSize { width, height };
            for src_format in FORMATS {
                let src_padding = (width as usize + 2 * height as usize) % 7 + 1;
                let src = FrameFixture::new(size)
                    .format(src_format)
                    .stride_padding(src_padding)
                    .pattern(FixturePattern::SubpixelGradient {
                        origin: 13,
                        x_step: 37,
                        y_step: 71,
                    })
                    .build()
                    .expect("tiny grayscale source");
                let source = visible_frame_values(&src, width as usize, height as usize);
                let source_before = src.planes().pop().expect("source plane").data().to_vec();

                for dst_format in FORMATS {
                    for op in OPS {
                        let dst_padding =
                            (3 * width as usize + height as usize + op as usize) % 9 + 1;
                        let mut dst = FrameFixture::new(size)
                            .format(dst_format)
                            .stride_padding(dst_padding)
                            .pattern(FixturePattern::Solid(0x3c))
                            .build()
                            .expect("tiny grayscale destination");
                        GrayscaleMorphology3x3::new(GrayscaleMorphology3x3Config { op })
                            .apply(GrayscaleMorphology3x3Args {
                                src: &src,
                                dst: &mut dst,
                            })
                            .expect("tiny grayscale morphology");

                        assert_eq!(
                            visible_frame_values(&dst, width as usize, height as usize),
                            grayscale_morphology_oracle(
                                &source,
                                width as usize,
                                height as usize,
                                op,
                            ),
                            "{src_format:?}->{dst_format:?} {width}x{height} {op:?}",
                        );
                        assert_padding_bytes(&dst, width as usize, height as usize, dst_padding);
                        assert_eq!(
                            src.planes().pop().expect("source plane").data(),
                            source_before,
                            "source changed for {src_format:?}->{dst_format:?} \
                             {width}x{height} {op:?}",
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn grayscale_morphology_3x3_separable_exhausts_binary_neighborhoods_and_reuses_scratch() {
    let size = FixtureSize {
        width: 3,
        height: 3,
    };
    let mut src = FrameFixture::new(size)
        .format(FixtureFormat::R8)
        .stride_padding(5)
        .pattern(FixturePattern::Solid(0))
        .build()
        .expect("binary-neighborhood source");

    for op in [
        GrayscaleMorphology3x3Op::Erode,
        GrayscaleMorphology3x3Op::Dilate,
        GrayscaleMorphology3x3Op::Gradient,
    ] {
        let mut dst = FrameFixture::new(size)
            .format(FixtureFormat::Grey)
            .stride_padding(7)
            .pattern(FixturePattern::Solid(0xa5))
            .build()
            .expect("binary-neighborhood destination");
        let mut morphology = GrayscaleMorphology3x3::new(GrayscaleMorphology3x3Config { op });
        assert_eq!(morphology.scratch_capacity_bytes(), 0);
        let mut warmed_capacity = None;

        for bits in 0u16..512 {
            let mut source = vec![0; 9];
            {
                let mut rows = src
                    .visible_rows_mut(0)
                    .expect("binary-neighborhood source rows");
                rows.for_each_row_mut(|y, mut row| {
                    for (x, value) in row.data().iter_mut().enumerate() {
                        let index = y * 3 + x;
                        *value = if bits & (1 << index) == 0 { 0 } else { 255 };
                        source[index] = *value;
                    }
                });
            }

            morphology
                .apply(GrayscaleMorphology3x3Args {
                    src: &src,
                    dst: &mut dst,
                })
                .expect("exhaustive separable grayscale morphology");
            assert_eq!(
                visible_frame_values(&dst, 3, 3),
                grayscale_morphology_oracle(&source, 3, 3, op),
                "bits {bits:#05x}, op {op:?}",
            );
            assert_padding_bytes(&dst, 3, 3, 7);

            let capacity = morphology.scratch_capacity_bytes();
            assert!(
                capacity
                    >= if op == GrayscaleMorphology3x3Op::Gradient {
                        18
                    } else {
                        9
                    }
            );
            if let Some(warmed_capacity) = warmed_capacity {
                assert_eq!(capacity, warmed_capacity, "scratch grew after warmup");
            } else {
                warmed_capacity = Some(capacity);
            }
        }
    }
}

#[test]
fn grayscale_morphology_3x3_separable_matches_tail_widths_and_retains_padding() {
    const FORMATS: [(FixtureFormat, FixtureFormat); 4] = [
        (FixtureFormat::R8, FixtureFormat::R8),
        (FixtureFormat::R8, FixtureFormat::Grey),
        (FixtureFormat::Grey, FixtureFormat::R8),
        (FixtureFormat::Grey, FixtureFormat::Grey),
    ];
    for width in 3..=65 {
        let height = 3 + width % 7;
        let size = FixtureSize { width, height };
        for (src_format, dst_format) in FORMATS {
            let src = FrameFixture::new(size)
                .format(src_format)
                .stride_padding(width as usize % 11 + 1)
                .pattern(FixturePattern::SubpixelGradient {
                    origin: (width * 13 + height * 7) as u8,
                    x_step: 29,
                    y_step: 43,
                })
                .build()
                .expect("tail-width source");
            let source = visible_frame_values(&src, width as usize, height as usize);
            for op in [
                GrayscaleMorphology3x3Op::Erode,
                GrayscaleMorphology3x3Op::Dilate,
                GrayscaleMorphology3x3Op::Gradient,
            ] {
                let padding = (width as usize * 3 + height as usize) % 13 + 1;
                let mut dst = FrameFixture::new(size)
                    .format(dst_format)
                    .stride_padding(padding)
                    .pattern(FixturePattern::Solid(0x6d))
                    .build()
                    .expect("tail-width destination");
                let mut morphology =
                    GrayscaleMorphology3x3::new(GrayscaleMorphology3x3Config { op });
                morphology
                    .apply(GrayscaleMorphology3x3Args {
                        src: &src,
                        dst: &mut dst,
                    })
                    .expect("tail-width separable grayscale morphology");
                assert_eq!(
                    visible_frame_values(&dst, width as usize, height as usize),
                    grayscale_morphology_oracle(&source, width as usize, height as usize, op,),
                    "{src_format:?}->{dst_format:?} {width}x{height} {op:?}",
                );
                assert_padding_bytes(&dst, width as usize, height as usize, padding);
            }
        }
    }
}

#[test]
fn grayscale_morphology_3x3_preserves_validation_errors_including_alias_rejection() {
    let size = FixtureSize {
        width: 5,
        height: 4,
    };
    let rgb = FrameFixture::new(size)
        .format(FixtureFormat::Rgb3)
        .build()
        .expect("RGB source");
    let mut luma = FrameFixture::new(size)
        .format(FixtureFormat::R8)
        .build()
        .expect("luma destination");
    let mut morphology = GrayscaleMorphology3x3::new(GrayscaleMorphology3x3Config {
        op: GrayscaleMorphology3x3Op::Erode,
    });
    assert!(matches!(
        morphology.apply(GrayscaleMorphology3x3Args {
            src: &rgb,
            dst: &mut luma,
        }),
        Err(eidos_core::EidosError::UnsupportedFormat { .. })
    ));

    let luma_src = FrameFixture::new(size)
        .format(FixtureFormat::Grey)
        .build()
        .expect("luma source");
    let mut rgb_dst = FrameFixture::new(size)
        .format(FixtureFormat::Rgb3)
        .build()
        .expect("RGB destination");
    assert!(matches!(
        morphology.apply(GrayscaleMorphology3x3Args {
            src: &luma_src,
            dst: &mut rgb_dst,
        }),
        Err(eidos_core::EidosError::UnsupportedFormat { .. })
    ));

    let mut wrong_shape = FrameFixture::new(FixtureSize {
        width: size.width + 1,
        height: size.height,
    })
    .format(FixtureFormat::R8)
    .build()
    .expect("wrong-shape destination");
    assert!(matches!(
        morphology.apply(GrayscaleMorphology3x3Args {
            src: &luma_src,
            dst: &mut wrong_shape,
        }),
        Err(eidos_core::EidosError::IncompatibleFrames { .. })
    ));

    let resolution = eidos_core::Resolution::new(size.width, size.height).expect("resolution");
    let format = eidos_core::MediaFormat::new(
        eidos_core::FourCc::R8,
        resolution,
        eidos_core::ColorSpace::Unknown,
    );
    let stride = size.width as usize;
    let len = stride * size.height as usize;
    let backing: std::sync::Arc<dyn eidos_core::ExternalBacking> =
        std::sync::Arc::new(GrayscaleAliasBacking(vec![17; len]));
    let layout = eidos_core::PlaneLayout {
        offset: 0,
        len,
        stride,
    };
    let alias_src = eidos_core::FrameLease::from_external(
        eidos_core::FrameMeta::new(format, 0),
        [layout].into_iter().collect(),
        backing.clone(),
    );
    let mut alias_dst = eidos_core::FrameLease::from_external(
        eidos_core::FrameMeta::new(format, 0),
        [layout].into_iter().collect(),
        backing,
    );
    assert!(matches!(
        morphology.apply(GrayscaleMorphology3x3Args {
            src: &alias_src,
            dst: &mut alias_dst,
        }),
        Err(eidos_core::EidosError::IncompatibleFrames { .. })
    ));
}

struct GrayscaleAliasBacking(Vec<u8>);

impl eidos_core::ExternalBacking for GrayscaleAliasBacking {
    fn plane_data(&self, index: usize) -> Option<&[u8]> {
        (index == 0).then_some(self.0.as_slice())
    }
}

#[cfg(feature = "rayon")]
#[test]
fn binary_morphology_parallel_routes_match_serial_and_preserve_padding_for_native_formats() {
    let size = FixtureSize {
        width: 512,
        height: 512,
    };
    let serial_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .expect("serial pool");
    let parallel_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(4)
        .build()
        .expect("parallel pool");
    let cases = [
        (MorphologyOp::Erode, 1),
        (MorphologyOp::Dilate, 1),
        (MorphologyOp::Open, 1),
        (MorphologyOp::Close, 1),
        (MorphologyOp::Gradient, 1),
        (MorphologyOp::TopHat, 1),
        (MorphologyOp::BlackHat, 1),
        (MorphologyOp::Erode, 2),
        (MorphologyOp::Dilate, 3),
        (MorphologyOp::Erode, 4),
    ];

    for format in [FixtureFormat::R8, FixtureFormat::Grey] {
        let mut src = native_mask(
            format,
            size,
            9,
            FixturePattern::DeterministicNoise {
                seed: 0x4d4f_5250,
                low: 0,
                high: 255,
            },
        );
        binarize_mask(&mut src, 128);
        for (op, radius) in cases {
            let mut serial_dst = native_mask(format, size, 11, FixturePattern::Solid(0));
            let mut parallel_dst = native_mask(format, size, 11, FixturePattern::Solid(0));
            let mut serial = Morphology::new(MorphologyConfig { op, radius })
                .with_metrics_level(CvMetricsLevel::Summary);
            let mut parallel = Morphology::new(MorphologyConfig { op, radius })
                .with_metrics_level(CvMetricsLevel::Summary);

            serial_pool
                .install(|| {
                    serial.apply(MorphologyArgs {
                        src: &src,
                        dst: &mut serial_dst,
                    })
                })
                .expect("serial morphology");
            parallel_pool
                .install(|| {
                    parallel.apply(MorphologyArgs {
                        src: &src,
                        dst: &mut parallel_dst,
                    })
                })
                .expect("parallel morphology");

            assert_eq!(
                visible_mask_bytes(&parallel_dst, 512, 512),
                visible_mask_bytes(&serial_dst, 512, 512),
                "format {format:?}, op {op:?}, radius {radius}"
            );
            assert_padding_bytes(parallel_dst.as_frame(), 512, 512, 11);
            assert_eq!(
                serial.metrics().selected_parallelism,
                CvParallelismKind::Serial
            );
            assert_eq!(serial.metrics().worker_threads, 1);
            // The accelerated radius-1 open materializes in parallel only
            // where Auto plans its work hint on Rayon.
            let serial_accelerated_open = op == MorphologyOp::Open
                && radius == 1
                && matches!(
                    parallel.metrics().selected_backend,
                    eidos_core::CvBackendKind::Neon | eidos_core::CvBackendKind::PortableSimd
                )
                && parallel_pool.install(|| {
                    eidos_frame::row_execution::planned_parallelism(
                        eidos_frame::row_execution::RowExecutionPolicy::Auto,
                        crate::ops::parallel_open_work_hint(parallel.metrics().selected_backend),
                        512,
                        512 * 512,
                    )
                    .expect("plan")
                }) == CvParallelismKind::Serial;
            // Radius 2 compound ops stay on the serial packed route; single
            // erode/dilate passes use the separable byte route, which runs
            // across Rayon workers.
            let packed_radius2 =
                radius == 2 && !matches!(op, MorphologyOp::Erode | MorphologyOp::Dilate);
            if packed_radius2 || serial_accelerated_open {
                assert_eq!(
                    parallel.metrics().selected_parallelism,
                    CvParallelismKind::Serial
                );
                assert_eq!(parallel.metrics().worker_threads, 1);
            } else {
                assert_eq!(
                    parallel.metrics().selected_parallelism,
                    CvParallelismKind::Rayon
                );
                assert_eq!(parallel.metrics().worker_threads, 4);
            }

            // With native lanes, top-hat and black-hat write their output with
            // the vector combine rows, as do radius-2 separable erode and dilate.
            let vector_output = (radius == 1
                && matches!(op, MorphologyOp::TopHat | MorphologyOp::BlackHat))
                || (radius == 2 && matches!(op, MorphologyOp::Erode | MorphologyOp::Dilate));
            if vector_output && crate::luma_vector::native_lanes() {
                assert_eq!(
                    parallel.metrics().selected_backend,
                    crate::luma_vector::selected_backend()
                );
            } else if radius == 1 {
                assert_binary_3x3_backend(parallel.metrics().selected_backend);
            } else {
                assert_eq!(
                    parallel.metrics().selected_backend,
                    eidos_core::CvBackendKind::ScalarSpecialized
                );
            }
        }
    }
}

#[cfg(feature = "rayon")]
#[test]
fn configurable_kernel_and_grayscale_morphology_use_rayon_without_touching_padding() {
    let size = FixtureSize {
        width: 640,
        height: 448,
    };
    let mut binary_src = native_mask(
        FixtureFormat::Grey,
        size,
        5,
        FixturePattern::DeterministicNoise {
            seed: 0x4352_4f53,
            low: 0,
            high: 255,
        },
    );
    binarize_mask(&mut binary_src, 150);
    let mut binary_serial = native_mask(FixtureFormat::R8, size, 13, FixturePattern::Solid(0));
    let mut binary_parallel = native_mask(FixtureFormat::R8, size, 13, FixturePattern::Solid(0));
    let kernel = MorphologyKernelConfig {
        op: MorphologyOp::Erode,
        kernel: MorphologyKernel::cross(2),
    };
    let serial_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .expect("serial pool");
    let parallel_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(4)
        .build()
        .expect("parallel pool");
    let mut serial = Morphology::new(MorphologyConfig {
        op: MorphologyOp::Erode,
        radius: 2,
    });
    let mut parallel = Morphology::new(MorphologyConfig {
        op: MorphologyOp::Erode,
        radius: 2,
    })
    .with_metrics_level(CvMetricsLevel::Summary);
    serial_pool
        .install(|| {
            serial.apply_kernel(
                MorphologyArgs {
                    src: &binary_src,
                    dst: &mut binary_serial,
                },
                &kernel,
            )
        })
        .expect("serial configurable morphology");
    parallel_pool
        .install(|| {
            parallel.apply_kernel(
                MorphologyArgs {
                    src: &binary_src,
                    dst: &mut binary_parallel,
                },
                &kernel,
            )
        })
        .expect("parallel configurable morphology");
    assert_eq!(
        visible_mask_bytes(&binary_parallel, 640, 448),
        visible_mask_bytes(&binary_serial, 640, 448)
    );
    assert_padding_bytes(binary_parallel.as_frame(), 640, 448, 13);
    assert_eq!(
        parallel.metrics().selected_backend,
        eidos_core::CvBackendKind::ScalarSpecialized
    );
    assert_eq!(
        parallel.metrics().selected_parallelism,
        CvParallelismKind::Rayon
    );

    let grayscale_src = FrameFixture::new(size)
        .format(FixtureFormat::R8)
        .stride_padding(7)
        .pattern(FixturePattern::SubpixelGradient {
            origin: 11,
            x_step: 17,
            y_step: 29,
        })
        .build()
        .expect("grayscale src");
    for op in [
        GrayscaleMorphology3x3Op::Erode,
        GrayscaleMorphology3x3Op::Dilate,
        GrayscaleMorphology3x3Op::Gradient,
    ] {
        let mut grayscale_serial = FrameFixture::new(size)
            .format(FixtureFormat::Grey)
            .stride_padding(15)
            .build()
            .expect("grayscale serial dst");
        let mut grayscale_parallel = FrameFixture::new(size)
            .format(FixtureFormat::Grey)
            .stride_padding(15)
            .build()
            .expect("grayscale parallel dst");
        let mut serial = GrayscaleMorphology3x3::new(GrayscaleMorphology3x3Config { op });
        let mut parallel = GrayscaleMorphology3x3::new(GrayscaleMorphology3x3Config { op })
            .with_metrics_level(CvMetricsLevel::Summary);
        serial_pool
            .install(|| {
                serial.apply(GrayscaleMorphology3x3Args {
                    src: &grayscale_src,
                    dst: &mut grayscale_serial,
                })
            })
            .expect("serial grayscale morphology");
        parallel_pool
            .install(|| {
                parallel.apply(GrayscaleMorphology3x3Args {
                    src: &grayscale_src,
                    dst: &mut grayscale_parallel,
                })
            })
            .expect("parallel grayscale morphology");
        assert_eq!(
            visible_frame_values(&grayscale_parallel, 640, 448),
            visible_frame_values(&grayscale_serial, 640, 448),
            "serial/Rayon mismatch for {op:?}",
        );
        assert_padding_bytes(&grayscale_parallel, 640, 448, 15);
        assert_eq!(
            parallel.metrics().selected_backend,
            eidos_core::CvBackendKind::ScalarSpecialized
        );
        assert_eq!(
            parallel.metrics().selected_parallelism,
            CvParallelismKind::Rayon
        );
        assert_eq!(parallel.metrics().worker_threads, 4);
    }
}

fn native_mask(
    format: FixtureFormat,
    size: FixtureSize,
    stride_padding: usize,
    pattern: FixturePattern,
) -> MaskFrame {
    let frame = FrameFixture::new(size)
        .format(format)
        .stride_padding(stride_padding)
        .pattern(pattern)
        .build()
        .expect("native mask frame");
    MaskFrame::try_from_frame(frame).expect("native mask")
}

fn visible_frame_values(frame: &eidos_core::FrameLease, width: usize, height: usize) -> Vec<u8> {
    let rows = frame.visible_rows(0).expect("visible rows");
    let mut values = Vec::with_capacity(width * height);
    for y in 0..height {
        values.extend_from_slice(&rows.row(y).expect("row").data()[..width]);
    }
    values
}

fn grayscale_morphology_oracle(
    src: &[u8],
    width: usize,
    height: usize,
    op: GrayscaleMorphology3x3Op,
) -> Vec<u8> {
    let mut out = vec![0; width * height];
    for y in 0..height {
        for x in 0..width {
            let border = x == 0 || y == 0 || x + 1 == width || y + 1 == height;
            let mut min_value = u8::MAX;
            let mut max_value = u8::MIN;
            for yy in y.saturating_sub(1)..=y.saturating_add(1).min(height - 1) {
                for xx in x.saturating_sub(1)..=x.saturating_add(1).min(width - 1) {
                    min_value = min_value.min(src[yy * width + xx]);
                    max_value = max_value.max(src[yy * width + xx]);
                }
            }
            if border {
                min_value = 0;
            }
            out[y * width + x] = match op {
                GrayscaleMorphology3x3Op::Erode => min_value,
                GrayscaleMorphology3x3Op::Dilate => max_value,
                GrayscaleMorphology3x3Op::Gradient => max_value.saturating_sub(min_value),
            };
        }
    }
    out
}

#[cfg(feature = "rayon")]
fn assert_binary_3x3_backend(backend: eidos_core::CvBackendKind) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if eidos_core::detected_neon_features().supports(eidos_core::NeonFeature::Neon) {
        assert_eq!(backend, eidos_core::CvBackendKind::Neon);
        return;
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        assert_eq!(backend, eidos_core::CvBackendKind::X86Sse2);
        return;
    }
    #[cfg(all(
        feature = "simd",
        not(any(
            all(feature = "neon", target_arch = "aarch64"),
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
        ))
    ))]
    if eidos_frame::row_kernels::simd::is_preferred_u8_backend() {
        assert_eq!(backend, eidos_core::CvBackendKind::PortableSimd);
        return;
    }
    assert_eq!(backend, eidos_core::CvBackendKind::ScalarSpecialized);
}
