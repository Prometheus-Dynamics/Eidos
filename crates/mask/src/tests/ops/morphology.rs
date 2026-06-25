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
