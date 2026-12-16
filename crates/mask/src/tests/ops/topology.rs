use super::*;

#[test]
fn hit_or_miss_matches_foreground_background_kernel() {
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
            if y == 2 {
                row.data()[1..=3].fill(255);
            }
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("dst");

    HitOrMiss::new(HitOrMissKernel::new(
        3,
        3,
        1,
        1,
        vec![
            HitOrMissValue::Any,
            HitOrMissValue::Background,
            HitOrMissValue::Any,
            HitOrMissValue::Foreground,
            HitOrMissValue::Foreground,
            HitOrMissValue::Foreground,
            HitOrMissValue::Any,
            HitOrMissValue::Background,
            HitOrMissValue::Any,
        ],
    ))
    .apply(HitOrMissArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("hit or miss");

    let rows = dst.as_frame().visible_rows(0).expect("rows");
    assert_eq!(rows.row(2).unwrap().data(), &[0, 0, 255, 0, 0]);
    assert!(rows.row(1).unwrap().data().iter().all(|value| *value == 0));
}

#[test]
fn morphological_reconstruction_expands_marker_under_mask_connectivity() {
    let mut marker = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("marker");
    marker
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 2 {
                row.data()[1] = 255;
            }
        });
    let mut mask = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 2 {
                row.data()[1..=3].fill(255);
            }
            if y == 3 {
                row.data()[4] = 255;
            }
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("dst");

    MorphologicalReconstruction::new(Connectivity::Four)
        .apply(MorphologicalReconstructionArgs {
            marker: &marker,
            mask: &mask,
            dst: &mut dst,
        })
        .expect("reconstruction");

    let rows = dst.as_frame().visible_rows(0).expect("rows");
    assert_eq!(rows.row(2).unwrap().data(), &[0, 255, 255, 255, 0]);
    assert_eq!(rows.row(3).unwrap().data(), &[0, 0, 0, 0, 0]);
}

#[test]
fn morphological_reconstruction_reuses_frontier_buffers_between_frames() {
    let mut marker = mask_frame(4, 4, 0, &[0, 0, 0, 0, 0, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let mut mask = mask_frame(
        4,
        4,
        0,
        &[0, 255, 0, 0, 255, 255, 255, 0, 0, 255, 0, 0, 0, 0, 0, 0],
    );
    let mut dst = mask_frame(4, 4, 0, &[0; 16]);
    let mut reconstruction = MorphologicalReconstruction::new(Connectivity::Four);

    reconstruction
        .apply(MorphologicalReconstructionArgs {
            marker: &marker,
            mask: &mask,
            dst: &mut dst,
        })
        .expect("first reconstruction");
    let current_capacity = reconstruction.current.capacity();
    let queue_capacity = reconstruction.queue.capacity();
    assert!(current_capacity >= 16);
    assert!(queue_capacity >= 4);
    assert_eq!(
        reconstruction.scratch_capacity_bytes(),
        current_capacity + queue_capacity * core::mem::size_of::<u32>()
    );

    marker = mask_frame(4, 4, 0, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 255, 0, 0, 0, 0, 0]);
    mask = mask_frame(4, 4, 0, &[0; 16]);
    reconstruction
        .apply(MorphologicalReconstructionArgs {
            marker: &marker,
            mask: &mask,
            dst: &mut dst,
        })
        .expect("second reconstruction");

    assert_eq!(reconstruction.current.capacity(), current_capacity);
    assert_eq!(reconstruction.queue.capacity(), queue_capacity);
    assert_eq!(visible_mask_bytes(&dst, 4, 4), vec![0; 16]);
}

#[test]
fn morphological_reconstruction_identical_marker_mask_uses_zero_scratch_copy() {
    crate::accel::conform_scalar(&["eidos.mask.reconstruct_morphology"], || {
        let marker = mask_frame(4, 3, 0, &[0, 255, 0, 0, 255, 255, 255, 0, 0, 255, 0, 0]);
        let mask = mask_frame(4, 3, 0, &[0, 255, 0, 0, 255, 255, 255, 0, 0, 255, 0, 0]);
        let mut dst = mask_frame(4, 3, 0, &[0; 12]);
        let mut reconstruction = MorphologicalReconstruction::new(Connectivity::Four);

        reconstruction
            .apply(MorphologicalReconstructionArgs {
                marker: &marker,
                mask: &mask,
                dst: &mut dst,
            })
            .expect("reconstruction");

        assert_eq!(
            visible_mask_bytes(&dst, 4, 3),
            vec![0, 255, 0, 0, 255, 255, 255, 0, 0, 255, 0, 0]
        );
        assert_eq!(reconstruction.scratch_capacity_bytes(), 0);
    });
}

#[test]
fn morphology_open_removes_isolated_pixel() {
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
            if y == 2 {
                row.data()[2] = 255;
            }
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("dst");

    Morphology::new(MorphologyConfig {
        op: MorphologyOp::Open,
        radius: 1,
    })
    .apply(MorphologyArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("open");

    assert!(
        dst.as_frame()
            .planes()
            .pop()
            .expect("dst plane")
            .data()
            .iter()
            .all(|value| *value == 0)
    );
}

#[test]
fn gradient_gate_reuses_work_masks_between_frames() {
    let gray = mask_frame(
        4,
        4,
        0,
        &[0, 0, 0, 0, 0, 255, 255, 0, 0, 255, 255, 0, 0, 0, 0, 0],
    );
    let mut mask = mask_frame(4, 4, 0, &[255; 16]);
    let mut gate = GradientGate::new(GradientGateConfig {
        radius: 2,
        min_gradient: 8,
    });

    gate.apply(GradientGateArgs {
        mask: &mut mask,
        gray: gray.as_frame().into(),
    })
    .expect("gradient gate");
    let gray_ptr = gate
        .gray_mask
        .as_ref()
        .expect("gray mask")
        .as_frame()
        .planes()
        .pop()
        .expect("gray plane")
        .data()
        .as_ptr();
    let gradient_ptr = gate
        .gradient
        .as_ref()
        .expect("gradient")
        .as_frame()
        .planes()
        .pop()
        .expect("gradient plane")
        .data()
        .as_ptr();
    // The radius-2 gradient runs the fused rows, with no temporary masks.
    assert!(gate.morphology.temp_a.is_none());
    assert!(gate.morphology.temp_b.is_none());
    assert!(gate.scratch_capacity_bytes() >= 64);

    let mut next_mask = mask_frame(4, 4, 0, &[255; 16]);
    gate.apply(GradientGateArgs {
        mask: &mut next_mask,
        gray: gray.as_frame().into(),
    })
    .expect("second gradient gate");

    assert_eq!(
        gate.gray_mask
            .as_ref()
            .expect("gray mask")
            .as_frame()
            .planes()
            .pop()
            .expect("gray plane")
            .data()
            .as_ptr(),
        gray_ptr
    );
    assert_eq!(
        gate.gradient
            .as_ref()
            .expect("gradient")
            .as_frame()
            .planes()
            .pop()
            .expect("gradient plane")
            .data()
            .as_ptr(),
        gradient_ptr
    );
}

#[test]
fn gradient_gate_applies_thresholded_local_gradient_mask() {
    let gray = mask_frame(
        5,
        5,
        0,
        &[
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ],
    );
    let mut mask = mask_frame(5, 5, 0, &[255; 25]);

    GradientGate::new(GradientGateConfig {
        radius: 1,
        min_gradient: 8,
    })
    .apply(GradientGateArgs {
        mask: &mut mask,
        gray: gray.as_frame().into(),
    })
    .expect("gradient gate");

    assert_eq!(
        visible_mask_bytes(&mask, 5, 5),
        vec![
            255, 255, 255, 255, 255, 255, 0, 0, 0, 255, 255, 0, 0, 0, 255, 255, 0, 0, 0, 255, 255,
            255, 255, 255, 255,
        ]
    );
}

#[test]
fn hole_fill_fills_enclosed_zero_regions_without_touching_border_background() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .stride_padding(1)
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if (1..=3).contains(&y) {
                row.data()[1..=3].fill(255);
            }
            if y == 2 {
                row.data()[2] = 0;
            }
        });

    let mut fill = HoleFill::new();
    fill.apply(MaskInPlaceArgs { mask: &mut mask })
        .expect("hole fill");

    assert_eq!(fill.scratch_diagnostics().named_regions, 1);
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..5], &[0, 0, 0, 0, 0]);
    assert_eq!(&plane.data()[5..6], &[0xA5]);
    assert_eq!(&plane.data()[6..11], &[0, 255, 255, 255, 0]);
    assert_eq!(&plane.data()[12..17], &[0, 255, 255, 255, 0]);
    assert_eq!(&plane.data()[18..23], &[0, 255, 255, 255, 0]);
    assert_eq!(&plane.data()[24..29], &[0, 0, 0, 0, 0]);
}

#[test]
fn hole_fill_uses_zero_scratch_when_border_has_no_background() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .pattern(FixturePattern::Solid(255))
    .stride_padding(1)
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 2 {
                row.data()[2] = 0;
            }
        });

    let mut fill = HoleFill::new();
    fill.apply(MaskInPlaceArgs { mask: &mut mask })
        .expect("hole fill");

    assert_eq!(fill.scratch_diagnostics().peak_capacity_bytes, 0);
    assert!(
        visible_mask_bytes(&mask, 5, 5)
            .iter()
            .all(|&value| value == 255)
    );
}

#[test]
fn hole_fill_preserves_background_connected_to_border() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 1 {
                row.data()[1..=2].fill(255);
            }
        });

    HoleFill::new()
        .apply(MaskInPlaceArgs { mask: &mut mask })
        .expect("hole fill");

    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(plane.data(), &[0, 0, 0, 0, 0, 255, 255, 0, 0, 0, 0, 0]);
}

#[test]
fn border_clear_removes_foreground_connected_to_border() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 5,
        height: 4,
    })
    .stride_padding(1)
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| match y {
            0 => row.data()[0..=2].fill(255),
            1 => {
                row.data()[1] = 255;
                row.data()[3] = 255;
            }
            2 => row.data()[3] = 255,
            _ => {}
        });

    let mut clear = BorderClear::new();
    clear
        .apply(MaskInPlaceArgs { mask: &mut mask })
        .expect("border clear");

    assert_eq!(clear.scratch_diagnostics().named_regions, 1);
    assert_eq!(
        clear.scratch_capacity_bytes(),
        clear.scratch_diagnostics().peak_capacity_bytes
    );
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..5], &[0, 0, 0, 0, 0]);
    assert_eq!(&plane.data()[5..6], &[0xA5]);
    assert_eq!(&plane.data()[6..11], &[0, 0, 0, 255, 0]);
    assert_eq!(&plane.data()[12..17], &[0, 0, 0, 255, 0]);
    assert_eq!(&plane.data()[18..23], &[0, 0, 0, 0, 0]);
}

#[test]
fn border_clear_uses_four_connected_border_policy() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 0 {
                row.data()[0] = 255;
            }
            if y == 1 {
                row.data()[1] = 255;
            }
        });

    BorderClear::new()
        .apply(MaskInPlaceArgs { mask: &mut mask })
        .expect("border clear");

    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(plane.data(), &[0, 0, 0, 0, 255, 0, 0, 0, 0]);
}

#[test]
fn hole_fill_matches_full_mask_four_connected_oracle() {
    let source = [
        0, 0, 0, 0, 0, 0, 0, 255, 255, 255, 0, 255, 0, 255, 0, 255, 0, 255, 0, 255, 255, 255, 255,
        255, 0, 0, 0, 0, 0, 0,
    ];
    let mut mask = mask_frame(6, 5, 2, &source);

    HoleFill::new()
        .apply(MaskInPlaceArgs { mask: &mut mask })
        .expect("hole fill");

    assert_eq!(
        visible_mask_bytes(&mask, 6, 5),
        hole_fill_oracle(&source, 6, 5)
    );
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[6..8], &[0xA5, 0xA5]);
}

#[test]
fn border_clear_matches_full_mask_four_connected_oracle() {
    crate::accel::conform_scalar(&["eidos.mask.clear_border"], || {
        let source = [
            255, 255, 0, 0, 0, 255, 0, 255, 0, 255, 255, 0, 0, 255, 0, 0, 255, 0, 0, 0, 255, 255,
            255, 0, 255, 0, 0, 0, 0, 0,
        ];
        let mut mask = mask_frame(6, 5, 2, &source);

        BorderClear::new()
            .apply(MaskInPlaceArgs { mask: &mut mask })
            .expect("border clear");

        assert_eq!(
            visible_mask_bytes(&mask, 6, 5),
            border_clear_oracle(&source, 6, 5)
        );
        let plane = mask.as_frame().planes().pop().expect("mask plane");
        assert_eq!(&plane.data()[38..40], &[0xA5, 0xA5]);
    });
}

#[test]
fn mask_topology_and_morphology_edge_cases_match_oracles() {
    let empty = [0; 12];
    let mut empty_holes = mask_frame(4, 3, 2, &empty);
    HoleFill::new()
        .apply(MaskInPlaceArgs {
            mask: &mut empty_holes,
        })
        .expect("empty hole fill");
    assert_eq!(
        visible_mask_bytes(&empty_holes, 4, 3),
        hole_fill_oracle(&empty, 4, 3)
    );

    let full = [255; 12];
    let mut full_clear = mask_frame(4, 3, 2, &full);
    BorderClear::new()
        .apply(MaskInPlaceArgs {
            mask: &mut full_clear,
        })
        .expect("full border clear");
    assert_eq!(
        visible_mask_bytes(&full_clear, 4, 3),
        border_clear_oracle(&full, 4, 3)
    );

    let one_row = [0, 255, 0, 255, 255];
    let row_src = mask_frame(5, 1, 2, &one_row);
    for op in [MorphologyOp::Dilate, MorphologyOp::Erode] {
        let mut dst = mask_frame(5, 1, 1, &[0; 5]);
        Morphology::new(MorphologyConfig { op, radius: 1 })
            .apply(MorphologyArgs {
                src: &row_src,
                dst: &mut dst,
            })
            .expect("one-row morphology");
        assert_eq!(
            visible_mask_bytes(&dst, 5, 1),
            morphology_rect_oracle(&one_row, 5, 1, op, 1),
            "one-row {op:?}"
        );
    }

    let one_column = [0, 255, 0, 255, 255];
    let column_src = mask_frame(1, 5, 2, &one_column);
    for op in [MorphologyOp::Dilate, MorphologyOp::Erode] {
        let mut dst = mask_frame(1, 5, 1, &[0; 5]);
        Morphology::new(MorphologyConfig { op, radius: 1 })
            .apply(MorphologyArgs {
                src: &column_src,
                dst: &mut dst,
            })
            .expect("one-column morphology");
        assert_eq!(
            visible_mask_bytes(&dst, 1, 5),
            morphology_rect_oracle(&one_column, 1, 5, op, 1),
            "one-column {op:?}"
        );
    }
}

#[test]
fn neighborhood_filters_reuse_output_storage_between_frames() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 8,
        height: 4,
    })
    .pattern(FixturePattern::Checkerboard {
        tile: 1,
        low: 0,
        high: 255,
    })
    .build_mask()
    .expect("mask");
    let mut majority = MajorityFilter::new(NeighborhoodConfig {
        radius: 1,
        threshold: 0,
    });

    majority
        .apply(MaskInPlaceArgs { mask: &mut mask })
        .expect("majority first");
    let integral_capacity = majority.integral.capacity();
    let output_capacity = majority.output.capacity();

    majority
        .apply(MaskInPlaceArgs { mask: &mut mask })
        .expect("majority second");

    assert_eq!(majority.integral.capacity(), integral_capacity);
    assert_eq!(majority.output.capacity(), output_capacity);
    assert_eq!(
        majority.scratch_capacity_bytes(),
        integral_capacity * core::mem::size_of::<u32>() + output_capacity
    );
    assert_eq!(majority.output.len(), 16);

    let mut sparse = SparsePruner::new(NeighborhoodConfig {
        radius: 1,
        threshold: 2,
    });
    sparse
        .apply(MaskInPlaceArgs { mask: &mut mask })
        .expect("sparse pruner");
    assert_eq!(
        sparse.scratch_capacity_bytes(),
        sparse.integral.capacity() * core::mem::size_of::<u32>() + sparse.output.capacity()
    );
    assert_eq!(sparse.output.len(), 16);
}

#[test]
fn neighborhood_filters_match_oracles_across_bench_fixture_patterns() {
    let width = 16usize;
    let height = 12usize;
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
                rows: 2,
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
    let majority_config = NeighborhoodConfig {
        radius: 1,
        threshold: 0,
    };
    let sparse_config = NeighborhoodConfig {
        radius: 1,
        threshold: 2,
    };

    for (pattern_name, pattern) in patterns {
        let mut majority = FrameFixture::new(size)
            .stride_padding(2)
            .pattern(pattern)
            .build_mask()
            .expect("majority");
        binarize_mask(&mut majority, 128);
        let majority_source = visible_mask_bytes(&majority, width, height);
        let expected_majority =
            neighborhood_oracle(&majority_source, width, height, majority_config, true);

        MajorityFilter::new(majority_config)
            .apply(MaskInPlaceArgs {
                mask: &mut majority,
            })
            .expect("majority");

        assert_eq!(
            visible_mask_bytes(&majority, width, height),
            expected_majority,
            "{pattern_name} majority"
        );
        assert_mask_padding(&majority, width, height, 2);

        let mut sparse = FrameFixture::new(size)
            .stride_padding(3)
            .pattern(pattern)
            .build_mask()
            .expect("sparse");
        binarize_mask(&mut sparse, 128);
        let sparse_source = visible_mask_bytes(&sparse, width, height);
        let expected_sparse =
            neighborhood_oracle(&sparse_source, width, height, sparse_config, false);

        SparsePruner::new(sparse_config)
            .apply(MaskInPlaceArgs { mask: &mut sparse })
            .expect("sparse");

        assert_eq!(
            visible_mask_bytes(&sparse, width, height),
            expected_sparse,
            "{pattern_name} sparse"
        );
        assert_mask_padding(&sparse, width, height, 3);
    }
}

/// Deterministic masks whose foreground density varies by seed. Dense
/// multi-row runs are what exposed the in-place span-fill bug: a queued run
/// was filled in full but only its first pixel was propagated.
fn random_topology_mask(width: usize, height: usize, seed: u32, density: u32) -> Vec<u8> {
    let mut state = seed | 1;
    (0..width * height)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            if state % 100 < density { 255 } else { 0 }
        })
        .collect()
}

fn topology_cases() -> impl Iterator<Item = (usize, usize, Vec<u8>)> {
    let sizes = [
        (1, 1),
        (1, 7),
        (7, 1),
        (3, 3),
        (5, 4),
        (9, 9),
        (16, 5),
        (37, 23),
        (64, 48),
        // Every register tail past one and two 32-lane registers.
        (31, 3),
        (33, 4),
        (63, 2),
        (65, 5),
        (70, 3),
        (129, 3),
    ];
    sizes.into_iter().flat_map(|(width, height)| {
        [20, 45, 55, 70, 90].into_iter().map(move |density| {
            let seed = 0x7A11_0000 ^ (width * 131 + height * 7 + density as usize) as u32;
            (
                width,
                height,
                random_topology_mask(width, height, seed, density),
            )
        })
    })
}

#[test]
fn border_clear_and_hole_fill_match_four_connected_oracles_on_random_masks() {
    crate::accel::conform_all(
        &[
            ("eidos.mask.fill_holes", daedalus_accel::Backend::Neon32),
            ("eidos.mask.fill_holes", daedalus_accel::Backend::Rvv),
            ("eidos.mask.fill_holes", daedalus_accel::Backend::Neon64),
            ("eidos.mask.fill_holes", daedalus_accel::Backend::X86Avx2),
            ("eidos.mask.fill_holes", daedalus_accel::Backend::X86Sse2),
        ],
        || {
            for (width, height, source) in topology_cases() {
                let mut cleared = mask_frame(width as u32, height as u32, 3, &source);
                BorderClear::new()
                    .apply(MaskInPlaceArgs { mask: &mut cleared })
                    .expect("border clear");
                assert_eq!(
                    visible_mask_bytes(&cleared, width, height),
                    border_clear_oracle(&source, width, height),
                    "border clear {width}x{height}"
                );

                let mut filled = mask_frame(width as u32, height as u32, 3, &source);
                HoleFill::new()
                    .apply(MaskInPlaceArgs { mask: &mut filled })
                    .expect("hole fill");
                assert_eq!(
                    visible_mask_bytes(&filled, width, height),
                    hole_fill_oracle(&source, width, height),
                    "hole fill {width}x{height}"
                );
            }
        },
    );
}

#[test]
fn in_place_seeded_flood_fill_matches_four_connected_oracle_on_random_masks() {
    for (width, height, source) in topology_cases() {
        let seeds = [
            (0, 0),
            (width / 2, height / 2),
            (width - 1, height - 1),
            (width / 3, height.saturating_sub(1)),
        ];
        for (seed_x, seed_y) in seeds {
            for fill in [0u8, 255] {
                let target_on = source[seed_y * width + seed_x] != 0;
                let mut expected = source.clone();
                if target_on != (fill != 0) {
                    let mut visited = vec![false; width * height];
                    for (x, y) in four_connected_region(
                        &source,
                        width,
                        height,
                        seed_x,
                        seed_y,
                        target_on,
                        &mut visited,
                    ) {
                        expected[y * width + x] = fill;
                    }
                }
                let mut mask = mask_frame(width as u32, height as u32, 3, &source);
                SeededFloodFill::new(SeededFloodFillConfig { fill })
                    .apply(SeededFloodFillArgs {
                        mask: &mut mask,
                        seed_x: seed_x as u32,
                        seed_y: seed_y as u32,
                    })
                    .expect("seeded flood fill");
                assert_eq!(
                    visible_mask_bytes(&mask, width, height),
                    expected,
                    "flood fill {width}x{height} seed ({seed_x}, {seed_y}) fill {fill}"
                );
            }
        }
    }
}

#[test]
fn hit_or_miss_3x3_matches_brute_force_with_background_outside_on_random_masks() {
    use HitOrMissValue::{Any, Background, Foreground};

    let kernels = [
        [
            Any, Foreground, Any, Background, Foreground, Background, Any, Foreground, Any,
        ],
        [Foreground; 9],
        [
            Background, Background, Background, Any, Foreground, Any, Any, Any, Any,
        ],
        [
            Any, Any, Any, Any, Foreground, Any, Background, Foreground, Background,
        ],
        [Any; 9],
    ];
    for (width, height, source) in topology_cases() {
        for values in kernels {
            let mut expected = vec![0u8; width * height];
            for y in 0..height {
                for x in 0..width {
                    let hit = values.iter().enumerate().all(|(cell, value)| {
                        let sx = x as isize + (cell % 3) as isize - 1;
                        let sy = y as isize + (cell / 3) as isize - 1;
                        let on = sx >= 0
                            && sy >= 0
                            && (sx as usize) < width
                            && (sy as usize) < height
                            && source[sy as usize * width + sx as usize] != 0;
                        match value {
                            Foreground => on,
                            Background => !on,
                            Any => true,
                        }
                    });
                    expected[y * width + x] = if hit { 255 } else { 0 };
                }
            }
            let src = mask_frame(width as u32, height as u32, 3, &source);
            let mut dst = mask_frame(width as u32, height as u32, 5, &vec![0x5A; width * height]);
            HitOrMiss::new(HitOrMissKernel::new(3, 3, 1, 1, values.to_vec()))
                .apply(HitOrMissArgs {
                    src: &src,
                    dst: &mut dst,
                })
                .expect("hit or miss");
            assert_eq!(
                visible_mask_bytes(&dst, width, height),
                expected,
                "hit-or-miss {width}x{height} kernel {values:?}"
            );
        }
    }
}

#[test]
fn mask_output_seeded_flood_fill_matches_four_connected_oracle_on_random_masks() {
    for (width, height, source) in topology_cases() {
        let src = mask_frame(width as u32, height as u32, 3, &source);
        for (seed_x, seed_y) in [(0, 0), (width / 2, height / 2), (width - 1, height / 3)] {
            let target_on = source[seed_y * width + seed_x] != 0;
            let mut expected = vec![0u8; width * height];
            let mut visited = vec![false; width * height];
            for (x, y) in four_connected_region(
                &source,
                width,
                height,
                seed_x,
                seed_y,
                target_on,
                &mut visited,
            ) {
                expected[y * width + x] = 255;
            }
            let mut dst = mask_frame(width as u32, height as u32, 5, &vec![0x33; width * height]);
            let filled = SeededFloodFill::new(SeededFloodFillConfig { fill: 255 })
                .apply_output(
                    FloodFillOutputMode::Mask,
                    FloodFillOutputArgs {
                        src: &src,
                        dst: &mut dst,
                        seed_x: seed_x as u32,
                        seed_y: seed_y as u32,
                    },
                )
                .expect("mask-output flood fill");
            assert_eq!(
                visible_mask_bytes(&dst, width, height),
                expected,
                "mask-output flood fill {width}x{height} seed ({seed_x}, {seed_y})"
            );
            assert_eq!(
                filled as usize,
                expected.iter().filter(|&&value| value != 0).count(),
                "filled count {width}x{height}"
            );
        }
    }
}

#[test]
fn l1_and_chessboard_distances_match_brute_force_on_random_masks() {
    for (width, height, source) in topology_cases() {
        let background = (0..width * height)
            .filter(|&index| source[index] == 0)
            .map(|index| (index % width, index / width))
            .collect::<Vec<_>>();
        for metric in [DistanceMetric::L1, DistanceMetric::Chessboard] {
            let expected = (0..width * height)
                .map(|index| {
                    let (x, y) = (index % width, index / width);
                    background
                        .iter()
                        .map(|&(bx, by)| {
                            let (dx, dy) = (x.abs_diff(bx), y.abs_diff(by));
                            match metric {
                                DistanceMetric::L1 => dx + dy,
                                _ => dx.max(dy),
                            }
                        })
                        .min()
                        .unwrap_or(255)
                        .min(255) as u8
                })
                .collect::<Vec<_>>();
            let src = mask_frame(width as u32, height as u32, 3, &source);
            // A tight destination takes the in-place u8 passes; a padded one
            // takes the scratch-buffer path.
            for dst_padding in [0, 5] {
                let mut dst = mask_frame(
                    width as u32,
                    height as u32,
                    dst_padding,
                    &vec![0x77; width * height],
                );
                DistanceTransform::new()
                    .apply_metric(
                        metric,
                        DistanceTransformArgs {
                            src: &src,
                            dst: &mut dst,
                        },
                    )
                    .expect("distance transform");
                assert_eq!(
                    visible_mask_bytes(&dst, width, height),
                    expected,
                    "{metric:?} {width}x{height} dst padding {dst_padding}"
                );
            }
        }
    }
}

#[test]
fn separable_byte_rect_morphology_matches_brute_force_on_random_masks() {
    let mut cases: Vec<(usize, usize, Vec<u8>)> = topology_cases().collect();
    // Frames narrower or shorter than a radius-2 window.
    for (width, height) in [(1, 9), (2, 9), (4, 9), (9, 1), (9, 3), (4, 4)] {
        cases.push((
            width,
            height,
            random_topology_mask(width, height, 0xB17E, 60),
        ));
    }
    // Frames at least 64 wide with 16K pixels take the separable byte route.
    for (width, height, density) in [(160, 120, 55), (131, 127, 80), (257, 64, 35)] {
        cases.push((
            width,
            height,
            random_topology_mask(width, height, 0x5E9A ^ width as u32, density),
        ));
    }
    for (width, height, source) in cases {
        for radius in [1usize, 2] {
            for dilate in [false, true] {
                let expected: Vec<u8> = (0..width * height)
                    .map(|index| {
                        let (x, y) = ((index % width) as isize, (index / width) as isize);
                        let r = radius as isize;
                        let mut all = true;
                        let mut any = false;
                        for dy in -r..=r {
                            for dx in -r..=r {
                                let (sx, sy) = (x + dx, y + dy);
                                let on = sx >= 0
                                    && sy >= 0
                                    && (sx as usize) < width
                                    && (sy as usize) < height
                                    && source[sy as usize * width + sx as usize] != 0;
                                all &= on;
                                any |= on;
                            }
                        }
                        if (dilate && any) || (!dilate && all) {
                            255
                        } else {
                            0
                        }
                    })
                    .collect();
                let src = mask_frame(width as u32, height as u32, 3, &source);
                let mut dst =
                    mask_frame(width as u32, height as u32, 5, &vec![0x4D; width * height]);
                Morphology::new(MorphologyConfig {
                    op: if dilate {
                        MorphologyOp::Dilate
                    } else {
                        MorphologyOp::Erode
                    },
                    radius,
                })
                .apply(MorphologyArgs {
                    src: &src,
                    dst: &mut dst,
                })
                .expect("rect morphology");
                assert_eq!(
                    visible_mask_bytes(&dst, width, height),
                    expected,
                    "{width}x{height} radius {radius} dilate {dilate}"
                );
            }
        }
    }
}
