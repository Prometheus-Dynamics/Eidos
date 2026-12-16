use super::*;

#[test]
fn run_length_connected_components_use_compact_retained_runs() {
    assert_eq!(core::mem::size_of::<ComponentRun>(), 12);
}

#[test]
fn connected_components_diagnostics_report_flood_fill_queue_high_water() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 5,
        height: 4,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if (1..=2).contains(&y) {
                row.data()[1..=3].fill(255);
            }
        });
    let mut components =
        ConnectedComponents::with_algorithm(ConnectedComponentsAlgorithm::FloodFill);

    let found = components
        .apply(ConnectedComponentsArgs { mask: &mask })
        .expect("components")
        .clone();

    assert_eq!(found.items.len(), 1);
    assert_eq!(
        components.diagnostics(),
        ConnectedComponentsDiagnostics {
            component_count: 1,
            run_count: 0,
            identical_row_count: 0,
            identical_row_run_count: 0,
            zero_overlap_run_count: 0,
            single_overlap_run_count: 0,
            multi_overlap_run_count: 0,
            union_count: 0,
            previous_index_advance_count: 0,
            overlap_scan_iteration_count: 0,
            root_find_count: 0,
            root_canonical_hit_count: 0,
            root_full_walk_count: 0,
            union_attempt_count: 0,
            parent_rewrite_count: 0,
            queue_high_water: 6,
            label_width_bits: 32,
            label_bytes: components.labels.capacity() * core::mem::size_of::<u32>(),
            scan_ns: components.diagnostics().scan_ns,
            finalize_ns: components.diagnostics().finalize_ns,
            row_scan_ns: components.diagnostics().row_scan_ns,
            run_emit_ns: components.diagnostics().run_emit_ns,
            overlap_resolve_ns: components.diagnostics().overlap_resolve_ns,
            component_stat_update_ns: components.diagnostics().component_stat_update_ns,
            filter_ns: components.diagnostics().filter_ns,
            final_compact_ns: components.diagnostics().final_compact_ns,
        }
    );
}

#[test]
fn connected_components_roi_bounds_scan_and_offsets_components() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 9,
        height: 7,
    })
    .stride_padding(5)
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 0 {
                row.data()[0] = 255;
            }
            if (3..=4).contains(&y) {
                row.data()[4..=6].fill(255);
            }
        });
    let roi = FrameRoi {
        x: 3,
        y: 2,
        width: 5,
        height: 4,
    };
    let mut full = ConnectedComponents::new();
    full.apply(ConnectedComponentsArgs { mask: &mask })
        .expect("full");

    let mut components = ConnectedComponents::new();
    let found = components
        .apply_roi(ConnectedComponentsRoiArgs { mask: &mask, roi })
        .expect("roi")
        .clone();

    assert_eq!(
        found.items,
        vec![Component {
            label: 1,
            area: 6,
            min_x: 4,
            min_y: 3,
            max_x: 6,
            max_y: 4,
        }]
    );
    assert_eq!(components.labels().len(), 20);
    assert_eq!(components.label_at(5, 1, 1), Some(1));
    assert_eq!(components.label_at(5, 0, 0), Some(0));
    assert!(
        components.diagnostics().label_bytes < full.diagnostics().label_bytes,
        "ROI labels should be sized to the requested window"
    );

    let mut features = ComponentFeatures::new();
    let features = features.apply(&components, 1);
    assert_eq!(features[0].bounds, (4, 3, 3, 2));
    assert_eq!(features[0].centroid, (5.0, 3.5));
}

#[test]
fn connected_components_roi_matches_run_length_and_flood_fill() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 8,
        height: 6,
    })
    .stride_padding(3)
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if (1..=3).contains(&y) {
                row.data()[2] = 255;
            }
            if (2..=4).contains(&y) {
                row.data()[4..=5].fill(255);
            }
        });
    let roi = FrameRoi {
        x: 1,
        y: 1,
        width: 6,
        height: 4,
    };

    let mut run_length = ConnectedComponents::new();
    let run_length_found = run_length
        .apply_roi(ConnectedComponentsRoiArgs { mask: &mask, roi })
        .expect("run length")
        .clone();
    let run_length_labels = run_length.labels().to_vec();

    let mut flood = ConnectedComponents::with_algorithm(ConnectedComponentsAlgorithm::FloodFill);
    let flood_found = flood
        .apply_roi(ConnectedComponentsRoiArgs { mask: &mask, roi })
        .expect("flood")
        .clone();

    assert_eq!(flood_found, run_length_found);
    assert_eq!(flood.labels(), run_length_labels);
    assert_eq!(flood.diagnostics().component_count, 2);
    assert!(flood.diagnostics().queue_high_water > 0);
}

#[test]
fn connected_components_roi_rejects_empty_and_out_of_bounds_windows() {
    let mask = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .build_mask()
    .expect("mask");
    let mut components = ConnectedComponents::new();

    let empty = components
        .apply_roi(ConnectedComponentsRoiArgs {
            mask: &mask,
            roi: FrameRoi {
                x: 0,
                y: 0,
                width: 0,
                height: 1,
            },
        })
        .expect_err("empty ROI");
    assert!(matches!(
        empty,
        eidos_core::EidosError::InvalidFrameDescriptor { .. }
    ));

    let out_of_bounds = components
        .apply_roi(ConnectedComponentsRoiArgs {
            mask: &mask,
            roi: FrameRoi {
                x: 3,
                y: 2,
                width: 2,
                height: 1,
            },
        })
        .expect_err("out of bounds ROI");
    assert!(matches!(
        out_of_bounds,
        eidos_core::EidosError::InvalidFrameDescriptor { .. }
    ));
}

#[test]
fn run_length_connected_components_respects_eight_connectivity() {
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
            row.data()[y] = 255;
        });

    let mut four = ConnectedComponents::with_connectivity(Connectivity::Four);
    assert_eq!(
        four.apply_run_length(ConnectedComponentsArgs { mask: &mask })
            .expect("four")
            .items
            .len(),
        3
    );

    let mut eight = ConnectedComponents::with_connectivity(Connectivity::Eight);
    let found = eight
        .apply_run_length(ConnectedComponentsArgs { mask: &mask })
        .expect("eight")
        .clone();

    assert_eq!(
        found.items,
        vec![Component {
            label: 1,
            area: 3,
            min_x: 0,
            min_y: 0,
            max_x: 2,
            max_y: 2,
        }]
    );
    assert_eq!(eight.labels(), &[1, 0, 0, 0, 1, 0, 0, 0, 1]);
}

#[test]
fn connected_components_exports_u32_label_image() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[y] = 255;
            row.data()[3] = 255;
        });
    let mut components = ConnectedComponents::new();
    components
        .apply(ConnectedComponentsArgs { mask: &mask })
        .expect("components");

    let format = components.label_image_format();
    assert_eq!(format.storage, LabelStorage::U32);
    let labels = components.label_image();
    let mut reused_labels = LabelImage {
        width: 0,
        height: 0,
        labels: Vec::with_capacity(16),
    };
    components.label_image_into(&mut reused_labels);
    assert_eq!(labels.width, 4);
    assert_eq!(labels.height, 2);
    assert_eq!(labels.labels.len(), 8);
    assert_eq!(labels.labels[0], 1);
    assert_eq!(labels.labels[3], 2);
    assert_eq!(reused_labels, labels);
    assert!(reused_labels.labels.capacity() >= 16);
}

#[test]
fn connected_components_can_skip_label_image_for_component_only_queries() {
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
            row.data()[0] = 255;
            if y == 2 {
                row.data()[3] = 255;
            }
        });

    let mut components = ConnectedComponents::new();
    let found = components
        .apply_without_label_image(ConnectedComponentsArgs { mask: &mask })
        .expect("components without labels");

    assert_eq!(found.items.len(), 2);
    assert!(components.labels().is_empty());
    assert_eq!(components.diagnostics().label_bytes, 0);
    assert_eq!(components.label_image().labels.len(), 0);
    assert_eq!(components.label_capacity_bytes(), 0);
    assert!(components.retained_workspace_capacity_bytes() > 0);
}

#[test]
fn connected_components_can_handoff_stats_and_release_workspace() {
    crate::accel::conform_scalar(
        &[
            "eidos.mask.component_stats_quad_like_candidates",
            "eidos.mask.component_stats_run_length_release_workspace",
        ],
        || {
            let mut mask = FrameFixture::new(FixtureSize {
                width: 8,
                height: 6,
            })
            .build_mask()
            .expect("mask");
            mask.as_frame_mut()
                .visible_rows_mut(0)
                .expect("rows")
                .for_each_row_mut(|y, mut row| {
                    if (1..=4).contains(&y) {
                        row.data()[1..=3].fill(255);
                    }
                    if y == 3 {
                        row.data()[6] = 255;
                    }
                });

            let mut components = ConnectedComponents::new();
            let found = components
                .apply_without_label_image(ConnectedComponentsArgs { mask: &mask })
                .expect("components")
                .clone();

            assert_eq!(found.items.len(), 2);
            assert_eq!(components.label_capacity_bytes(), 0);
            assert!(components.retained_workspace_capacity_bytes() > 0);

            let output = components.take_components_and_release_retained_workspace();

            assert_eq!(output, found);
            assert!(components.components().items.is_empty());
            assert_eq!(components.label_capacity_bytes(), 0);
            assert_eq!(components.retained_workspace_capacity_bytes(), 0);
            assert_eq!(components.scratch_capacity_bytes(), 0);
        },
    );
}

#[test]
fn connected_components_without_label_image_matches_oracle_across_bench_fixture_patterns() {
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
        let mut mask = FrameFixture::new(size)
            .stride_padding(3)
            .pattern(pattern)
            .build_mask()
            .expect("mask");
        binarize_mask(&mut mask, 128);
        let source = visible_mask_bytes(&mask, width, height);

        for connectivity in [Connectivity::Four, Connectivity::Eight] {
            let (expected_components, _) =
                connected_components_oracle(&source, width, height, connectivity);
            let mut components = ConnectedComponents::with_connectivity(connectivity);
            let found = components
                .apply_without_label_image(ConnectedComponentsArgs { mask: &mask })
                .expect("components without labels")
                .clone();

            assert_eq!(
                found.items, expected_components,
                "{pattern_name} {connectivity:?}"
            );
            assert!(
                components.labels().is_empty(),
                "{pattern_name} {connectivity:?}"
            );
            assert_eq!(
                components.diagnostics().label_bytes,
                0,
                "{pattern_name} {connectivity:?}"
            );

            let mut block = ConnectedComponents::with_connectivity(connectivity);
            let found = block
                .apply_block2x2_run_length_without_label_image(ConnectedComponentsArgs {
                    mask: &mask,
                })
                .expect("block components without labels")
                .clone();
            assert_eq!(
                found.items, expected_components,
                "{pattern_name} block {connectivity:?}"
            );
            assert!(
                block.labels().is_empty(),
                "{pattern_name} block {connectivity:?}"
            );

            let mut bdt = ConnectedComponents::with_algorithm_and_connectivity(
                ConnectedComponentsAlgorithm::BlockDecisionTree,
                connectivity,
            );
            let found = bdt
                .apply_without_label_image(ConnectedComponentsArgs { mask: &mask })
                .expect("block decision tree components")
                .clone();
            assert_eq!(
                found.items, expected_components,
                "{pattern_name} block decision tree {connectivity:?}"
            );
        }
    }
}

#[test]
fn component_filter_removes_noise_in_place() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 5,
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
            if (1..=2).contains(&y) {
                row.data()[2..=3].fill(255);
            }
        });
    let before_ptr = mask
        .as_frame()
        .planes()
        .pop()
        .expect("plane")
        .data()
        .as_ptr();
    let mut components = ConnectedComponents::new();
    components
        .apply(ConnectedComponentsArgs { mask: &mask })
        .expect("components");

    components
        .filter_mask(
            ComponentFilterConfig {
                min_area: Some(2),
                ..ComponentFilterConfig::default()
            },
            ComponentFilterArgs { mask: &mut mask },
        )
        .expect("filter");

    let plane = mask.as_frame().planes().pop().expect("plane");
    assert_eq!(plane.data().as_ptr(), before_ptr);
    assert_eq!(&plane.data()[0..5], &[0, 0, 0, 0, 0]);
    assert_eq!(&plane.data()[5..10], &[0, 0, 255, 255, 0]);
    assert_eq!(&plane.data()[10..15], &[0, 0, 255, 255, 0]);
}

#[test]
fn component_features_include_moments_and_shape_metrics() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 5,
        height: 4,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if (1..=2).contains(&y) {
                row.data()[1..=3].fill(255);
            }
        });
    let mut components = ConnectedComponents::new();
    components
        .apply(ConnectedComponentsArgs { mask: &mask })
        .expect("components");

    let mut features = ComponentFeatures::new();
    let features = features.apply(&components, 1);
    assert_eq!(features.len(), 1);
    let feature = features[0];
    assert_eq!(feature.area, 6);
    assert_eq!(feature.bounds, (1, 1, 3, 2));
    assert_eq!(feature.centroid, (2.0, 1.5));
    assert_eq!(feature.raw_moments.m00, 6);
    assert_eq!(feature.raw_moments.m10, 12);
    assert_eq!(feature.raw_moments.m01, 9);
    assert_eq!(feature.extent, 1.0);
    assert_eq!(feature.aspect_ratio, 1.5);
    assert!(feature.normalized_moments.mu20 > 0.0);
}

#[test]
fn component_filters_can_keep_remove_labels_and_keep_top_n() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 7,
        height: 3,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[0] = 255;
            if y >= 1 {
                row.data()[3..=4].fill(255);
            }
            row.data()[6] = 255;
        });
    let mut components = ConnectedComponents::new();
    components
        .apply(ConnectedComponentsArgs { mask: &mask })
        .expect("components");
    assert_eq!(components.label_at(7, 0, 0), Some(1));
    assert_eq!(components.label_at(7, 6, 0), Some(2));
    assert_eq!(components.label_at(7, 3, 1), Some(3));

    let mut keep = mask;
    components
        .keep_labels(&[3], ComponentFilterArgs { mask: &mut keep })
        .expect("keep labels");
    let rows = keep.as_frame().visible_rows(0).expect("rows");
    assert_eq!(rows.row(0).unwrap().data(), &[0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(rows.row(1).unwrap().data(), &[0, 0, 0, 255, 255, 0, 0]);

    let mut remove = FrameFixture::new(FixtureSize {
        width: 7,
        height: 3,
    })
    .build_mask()
    .expect("remove");
    MaskCopy::new()
        .apply(MaskCopyArgs {
            src: &keep,
            dst: &mut remove,
            roi: None,
        })
        .expect("copy");
    components
        .remove_labels(&[3], ComponentFilterArgs { mask: &mut remove })
        .expect("remove labels");
    assert!(
        remove
            .as_frame()
            .planes()
            .pop()
            .unwrap()
            .data()
            .iter()
            .all(|value| *value == 0)
    );

    let mut top = FrameFixture::new(FixtureSize {
        width: 7,
        height: 3,
    })
    .build_mask()
    .expect("top");
    top.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[0] = 255;
            if y >= 1 {
                row.data()[3..=4].fill(255);
            }
            row.data()[6] = 255;
        });
    components
        .keep_top_n_by_area(1, ComponentFilterArgs { mask: &mut top })
        .expect("top n");
    let rows = top.as_frame().visible_rows(0).expect("rows");
    assert_eq!(rows.row(1).unwrap().data(), &[0, 0, 0, 255, 255, 0, 0]);
    assert_eq!(rows.row(2).unwrap().data(), &[0, 0, 0, 255, 255, 0, 0]);
}
