use super::*;

#[test]
fn cleanup_removes_small_noise_and_small_holes() {
    let mut noise = FrameFixture::new(FixtureSize {
        width: 6,
        height: 3,
    })
    .build_mask()
    .expect("noise");
    noise
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 0 {
                row.data()[0] = 255;
            }
            if y >= 1 {
                row.data()[3..=4].fill(255);
            }
        });
    let mut remove_noise = RemoveSmallNoise::new(AreaCleanupConfig { max_area: 1 });
    remove_noise
        .apply(MaskInPlaceArgs { mask: &mut noise })
        .expect("remove noise");
    let rows = noise.as_frame().visible_rows(0).expect("rows");
    assert_eq!(rows.row(0).unwrap().data(), &[0, 0, 0, 0, 0, 0]);
    assert_eq!(rows.row(1).unwrap().data(), &[0, 0, 0, 255, 255, 0]);
    assert_eq!(remove_noise.components.labels.capacity(), 0);
    assert_eq!(remove_noise.components.diagnostics().label_bytes, 0);
    assert_eq!(remove_noise.selected_labels.capacity(), 0);
    assert!(
        remove_noise.scratch_capacity_bytes()
            >= remove_noise
                .components
                .runs
                .capacity()
                .saturating_mul(core::mem::size_of::<crate::types::ComponentRun>())
    );

    let mut holes = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .pattern(FixturePattern::Solid(255))
    .build_mask()
    .expect("holes");
    holes
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 2 {
                row.data()[2] = 0;
            }
            row.data()[4] = 0;
        });
    let mut remove = RemoveSmallHoles::new(AreaCleanupConfig { max_area: 1 });
    remove
        .apply(MaskInPlaceArgs { mask: &mut holes })
        .expect("remove holes");
    let rows = holes.as_frame().visible_rows(0).expect("rows");
    assert_eq!(rows.row(2).unwrap().data()[2], 255);
    assert_eq!(rows.row(2).unwrap().data()[4], 0);
    let mut next_holes = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .pattern(FixturePattern::Solid(255))
    .build_mask()
    .expect("next holes");
    next_holes
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 1 {
                row.data()[1] = 0;
            }
        });
    remove
        .apply(MaskInPlaceArgs {
            mask: &mut next_holes,
        })
        .expect("remove next holes");
    assert!(remove.background.is_none());
    assert_eq!(remove.components.labels.capacity(), 0);
    assert!(remove.selected_labels.capacity() <= 16);
    assert!(remove.scratch_diagnostics().named_regions >= 1);
    assert!(remove.scratch_capacity_bytes() >= remove.scratch_diagnostics().peak_capacity_bytes);
}

#[test]
fn cleanup_area_thresholds_match_full_mask_component_oracles() {
    crate::accel::conform_scalar(
        &[
            "eidos.mask.remove_small_holes",
            "eidos.mask.remove_small_noise",
        ],
        || {
            let noise_source = [
                255, 0, 0, 255, 255, 255, 0, 255, 0, 255, 255, 255, 0, 255, 0, 0, 0, 255, 255, 0,
                0, 255, 255, 0, 0, 0, 0, 0, 0, 255,
            ];
            let mut noise = mask_frame(6, 5, 2, &noise_source);

            RemoveSmallNoise::new(AreaCleanupConfig { max_area: 2 })
                .apply(MaskInPlaceArgs { mask: &mut noise })
                .expect("remove noise");

            assert_eq!(
                visible_mask_bytes(&noise, 6, 5),
                remove_small_noise_oracle(&noise_source, 6, 5, 2)
            );

            let holes_source = [
                0, 0, 0, 0, 0, 0, 0, 255, 255, 255, 255, 0, 0, 255, 0, 255, 255, 0, 0, 255, 255, 0,
                255, 0, 0, 255, 255, 255, 255, 0, 0, 0, 0, 0, 0, 0,
            ];
            let mut holes = mask_frame(6, 6, 2, &holes_source);

            RemoveSmallHoles::new(AreaCleanupConfig { max_area: 1 })
                .apply(MaskInPlaceArgs { mask: &mut holes })
                .expect("remove holes");

            assert_eq!(
                visible_mask_bytes(&holes, 6, 6),
                remove_small_holes_oracle(&holes_source, 6, 6, 1)
            );
        },
    );
}

#[test]
fn cleanup_area_thresholds_match_oracles_across_bench_fixture_patterns() {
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

    for (pattern_name, pattern) in patterns {
        let mut noise = FrameFixture::new(size)
            .stride_padding(2)
            .pattern(pattern)
            .build_mask()
            .expect("noise");
        binarize_mask(&mut noise, 128);
        let noise_source = visible_mask_bytes(&noise, width, height);
        let expected_noise = remove_small_noise_oracle(&noise_source, width, height, 2);

        RemoveSmallNoise::new(AreaCleanupConfig { max_area: 2 })
            .apply(MaskInPlaceArgs { mask: &mut noise })
            .expect("remove noise");

        assert_eq!(
            visible_mask_bytes(&noise, width, height),
            expected_noise,
            "{pattern_name} remove_small_noise"
        );
        assert_mask_padding(&noise, width, height, 2);

        let mut holes = FrameFixture::new(size)
            .stride_padding(3)
            .pattern(pattern)
            .build_mask()
            .expect("holes");
        binarize_mask(&mut holes, 128);
        let holes_source = visible_mask_bytes(&holes, width, height);
        let expected_holes = remove_small_holes_oracle(&holes_source, width, height, 2);

        RemoveSmallHoles::new(AreaCleanupConfig { max_area: 2 })
            .apply(MaskInPlaceArgs { mask: &mut holes })
            .expect("remove holes");

        assert_eq!(
            visible_mask_bytes(&holes, width, height),
            expected_holes,
            "{pattern_name} remove_small_holes"
        );
        assert_mask_padding(&holes, width, height, 3);
    }
}

#[test]
fn watershed_prep_keeps_only_distance_seeds() {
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
            if (1..=3).contains(&y) {
                row.data()[1..=3].fill(255);
            }
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("dst");

    WatershedPrep::new(WatershedPrepConfig::exact_l2(2))
        .apply(DistanceTransformArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("watershed prep");

    let rows = dst.as_frame().visible_rows(0).expect("rows");
    assert_eq!(rows.row(2).unwrap().data(), &[0, 0, 255, 0, 0]);
}

#[test]
fn watershed_prep_uses_zero_scratch_for_constant_masks() {
    for (fill, expected) in [(0, 0), (255, 255)] {
        let mut src = FrameFixture::new(FixtureSize {
            width: 5,
            height: 5,
        })
        .build_mask()
        .expect("src");
        src.as_frame_mut()
            .visible_rows_mut(0)
            .expect("rows")
            .for_each_row_mut(|_, mut row| row.data().fill(fill));
        let mut dst = FrameFixture::new(FixtureSize {
            width: 5,
            height: 5,
        })
        .build_mask()
        .expect("dst");

        let mut prep = WatershedPrep::new(WatershedPrepConfig::exact_l2(2));
        prep.apply(DistanceTransformArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("watershed prep");

        assert_eq!(prep.scratch_diagnostics().peak_capacity_bytes, 0);
        for value in visible_mask_bytes(&dst, 5, 5) {
            assert_eq!(value, expected);
        }
    }
}

#[test]
fn watershed_prep_matches_l2_threshold_oracle_for_mixed_masks() {
    crate::accel::conform_scalar(&["eidos.mask.prepare_watershed"], || {
        let width = 7usize;
        let height = 5usize;
        let source = [
            255, 255, 0, 255, 255, 255, 0, 255, 255, 255, 255, 0, 255, 255, 0, 255, 255, 255, 255,
            255, 255, 255, 255, 255, 0, 255, 255, 255, 255, 0, 255, 255, 255, 0, 255,
        ];
        let src = mask_frame(width as u32, height as u32, 1, &source);
        let mut dst = FrameFixture::new(FixtureSize {
            width: width as u32,
            height: height as u32,
        })
        .build_mask()
        .expect("dst");

        WatershedPrep::new(WatershedPrepConfig::exact_l2(3))
            .apply(DistanceTransformArgs {
                src: &src,
                dst: &mut dst,
            })
            .expect("watershed prep");

        let expected = distance_transform_oracle(&source, width, height, DistanceMetric::L2)
            .into_iter()
            .map(|distance| if distance >= 3 { 255 } else { 0 })
            .collect::<Vec<_>>();
        assert_eq!(visible_mask_bytes(&dst, width, height), expected);
    });
}

/// Widths spanning whole and partial column strips, with seed distances on
/// both sides of the 8-bit squared cutoff, match the oracle.
#[test]
fn watershed_prep_matches_l2_threshold_oracle_across_column_strips() {
    crate::accel::conform_scalar(&["eidos.mask.prepare_watershed"], || {
        for (width, height) in [(17usize, 9usize), (37, 13), (67, 41)] {
            let source: Vec<u8> = (0..width * height)
                .map(|i| {
                    if (i * 7 + i / width * 3) % 11 == 0 {
                        0
                    } else {
                        255
                    }
                })
                .collect();
            let src = mask_frame(width as u32, height as u32, 0, &source);
            let oracle = distance_transform_oracle(&source, width, height, DistanceMetric::L2);
            for seed in [2u8, 3, 20] {
                let mut dst = FrameFixture::new(FixtureSize {
                    width: width as u32,
                    height: height as u32,
                })
                .build_mask()
                .expect("dst");
                WatershedPrep::new(WatershedPrepConfig::exact_l2(seed))
                    .apply(DistanceTransformArgs {
                        src: &src,
                        dst: &mut dst,
                    })
                    .expect("watershed prep");
                let expected = oracle
                    .iter()
                    .map(|&distance| if distance >= seed { 255 } else { 0 })
                    .collect::<Vec<_>>();
                assert_eq!(
                    visible_mask_bytes(&dst, width, height),
                    expected,
                    "width {width} seed {seed}"
                );
            }
        }
    });
}
