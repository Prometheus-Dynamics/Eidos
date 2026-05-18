use super::*;
use crate::types::ComponentRun;
use eidos_core::MaskFrame;
use eidos_frame::FrameRoi;
use eidos_test_fixtures::{FixturePattern, FixtureSize, FrameFixture};
use std::collections::VecDeque;

#[test]
fn ccl_band_plan_splits_height_without_empty_ranges() {
    let plan = CclBandPlan::new(1280, 800, 3);

    assert_eq!(plan.width, 1280);
    assert_eq!(plan.height, 800);
    assert_eq!(
        plan.bands,
        vec![
            CclBandRange {
                index: 0,
                start_y: 0,
                end_y: 267,
            },
            CclBandRange {
                index: 1,
                start_y: 267,
                end_y: 534,
            },
            CclBandRange {
                index: 2,
                start_y: 534,
                end_y: 800,
            },
        ]
    );
    assert!(plan.bands.iter().all(|range| !range.is_empty()));
    assert!(plan.bands[1].contains_y(400));
    assert!(!plan.bands[1].contains_y(534));
}

#[test]
fn ccl_band_boundary_runs_follow_connectivity_overlap_rules() {
    let upper = CclBandBoundaryRun {
        band_index: 0,
        local_label: 7,
        y: 9,
        start_x: 10,
        end_x: 14,
    };
    let touching = CclBandBoundaryRun {
        band_index: 1,
        local_label: 3,
        y: 10,
        start_x: 15,
        end_x: 18,
    };
    let overlapping = CclBandBoundaryRun {
        band_index: 1,
        local_label: 4,
        y: 10,
        start_x: 13,
        end_x: 16,
    };

    assert!(!upper.overlaps_or_touches(touching, Connectivity::Four));
    assert!(upper.overlaps_or_touches(touching, Connectivity::Eight));
    assert!(upper.overlaps_or_touches(overlapping, Connectivity::Four));
}

#[test]
fn run_length_banded_without_label_image_matches_full_stats() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 12,
        height: 9,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if (1..=7).contains(&y) {
                row.data()[2..=4].fill(255);
            }
            if y >= 4 {
                row.data()[8..=10].fill(255);
            }
            if y == 8 {
                row.data()[0] = 255;
            }
        });

    let mut full = ConnectedComponents::new();
    let full = full
        .apply_without_label_image(ConnectedComponentsArgs { mask: &mask })
        .expect("full")
        .clone();

    let mut banded = ConnectedComponents::new();
    let found = banded
        .apply_run_length_banded_without_label_image(ConnectedComponentsArgs { mask: &mask }, 3)
        .expect("banded")
        .clone();

    assert_eq!(
        component_stats_without_labels(&found.items),
        component_stats_without_labels(&full.items)
    );
    assert!(banded.labels().is_empty());
    assert_eq!(banded.diagnostics().label_bytes, 0);
}

#[test]
fn run_length_banded_component_filter_runs_after_boundary_merge() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 8,
        height: 4,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if (1..=2).contains(&y) {
                row.data()[3..=4].fill(255);
            }
        });

    let mut banded = ConnectedComponents::new();
    let found = banded
        .apply_run_length_banded_without_label_image_with_component_filter(
            ConnectedComponentsArgs { mask: &mask },
            2,
            Some(ComponentFilterConfig {
                min_area: Some(4),
                ..ComponentFilterConfig::default()
            }),
        )
        .expect("banded filtered")
        .clone();

    assert_eq!(found.items.len(), 1);
    assert_eq!(found.items[0].area, 4);
    assert_eq!(
        (
            found.items[0].min_x,
            found.items[0].min_y,
            found.items[0].max_x,
            found.items[0].max_y,
        ),
        (3, 1, 4, 2)
    );
}

#[test]
fn connected_components_empty_mask_ignores_padding() {
    let mask = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .stride_padding(4)
    .build_mask()
    .expect("mask");
    let mut components = ConnectedComponents::new();

    let found = components
        .apply(ConnectedComponentsArgs { mask: &mask })
        .expect("components")
        .clone();

    assert!(found.items.is_empty());
    assert_eq!(components.labels(), &[0, 0, 0, 0, 0, 0]);
}

#[test]
fn connected_components_labels_single_rectangle() {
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

    let found = components
        .apply(ConnectedComponentsArgs { mask: &mask })
        .expect("components")
        .clone();

    assert_eq!(
        found.items,
        vec![Component {
            label: 1,
            area: 6,
            min_x: 1,
            min_y: 1,
            max_x: 3,
            max_y: 2,
        }]
    );
    assert_eq!(found.items[0].width(), 3);
    assert_eq!(found.items[0].height(), 2);
    assert_eq!(components.label_at(5, 0, 0), Some(0));
    assert_eq!(components.label_at(5, 1, 1), Some(1));
    assert_eq!(components.label_at(5, 3, 2), Some(1));
}

#[test]
fn connected_components_exposes_finalized_run_spans_for_candidate_bridges() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 7,
        height: 5,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if (1..=3).contains(&y) {
                row.data()[1..=2].fill(255);
            }
            if y == 2 {
                row.data()[4..=5].fill(255);
            }
        });
    let mut components = ConnectedComponents::new();

    components
        .apply(ConnectedComponentsArgs { mask: &mask })
        .expect("components");
    let spans = components.run_spans().collect::<Vec<_>>();

    assert_eq!(
        spans,
        vec![
            ComponentRunSpan {
                y: 1,
                start_x: 1,
                end_x: 2,
                label: 1,
            },
            ComponentRunSpan {
                y: 2,
                start_x: 1,
                end_x: 2,
                label: 1,
            },
            ComponentRunSpan {
                y: 2,
                start_x: 4,
                end_x: 5,
                label: 2,
            },
            ComponentRunSpan {
                y: 3,
                start_x: 1,
                end_x: 2,
                label: 1,
            },
        ]
    );
    assert_eq!(components.components().items.len(), 2);
}

#[test]
fn connected_components_assigns_stable_labels_to_separate_blobs() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 6,
        height: 3,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y <= 1 {
                row.data()[0] = 255;
            }
            if y >= 1 {
                row.data()[4..=5].fill(255);
            }
        });
    let mut components = ConnectedComponents::new();

    let found = components
        .apply(ConnectedComponentsArgs { mask: &mask })
        .expect("components")
        .clone();

    assert_eq!(
        found.items,
        vec![
            Component {
                label: 1,
                area: 2,
                min_x: 0,
                min_y: 0,
                max_x: 0,
                max_y: 1,
            },
            Component {
                label: 2,
                area: 4,
                min_x: 4,
                min_y: 1,
                max_x: 5,
                max_y: 2,
            },
        ]
    );
    assert_eq!(components.label_at(6, 0, 0), Some(1));
    assert_eq!(components.label_at(6, 4, 1), Some(2));
    assert_eq!(components.label_at(6, 3, 1), Some(0));
}

#[test]
fn connected_components_treats_diagonal_touch_as_separate() {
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
    let mut components = ConnectedComponents::new();

    let found = components
        .apply(ConnectedComponentsArgs { mask: &mask })
        .expect("components")
        .clone();

    assert_eq!(found.items.len(), 3);
    assert_eq!(found.items[0].label, 1);
    assert_eq!(found.items[1].label, 2);
    assert_eq!(found.items[2].label, 3);
    assert!(found.items.iter().all(|component| component.area == 1));
}

#[test]
fn connected_components_exposes_four_and_eight_connectivity_policy() {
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
    assert_eq!(four.connectivity(), Connectivity::Four);
    assert_eq!(
        four.apply(ConnectedComponentsArgs { mask: &mask })
            .expect("four")
            .items
            .len(),
        3
    );

    let mut eight = ConnectedComponents::with_connectivity(Connectivity::Eight);
    assert_eq!(eight.connectivity(), Connectivity::Eight);
    assert_eq!(
        eight
            .apply(ConnectedComponentsArgs { mask: &mask })
            .expect("eight")
            .items
            .len(),
        1
    );
}

#[test]
fn connected_components_match_independent_label_oracle_for_connectivity_modes() {
    let pixels = [
        255, 0, 0, 0, 255, 255, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 255, 0, 0, 0, 255, 0, 255,
        0, 0, 255, 0, 255, 0, 0, 0, 255, 0, 0,
    ];
    let mask = mask_frame(7, 5, 3, &pixels);

    for connectivity in [Connectivity::Four, Connectivity::Eight] {
        let (expected_components, expected_labels) =
            connected_components_oracle(&pixels, 7, 5, connectivity);

        let mut components = ConnectedComponents::with_connectivity(connectivity);
        let found = components
            .apply(ConnectedComponentsArgs { mask: &mask })
            .expect("components")
            .clone();
        assert_eq!(
            found.items, expected_components,
            "connectivity {connectivity:?}"
        );
        assert_eq!(
            components.labels(),
            expected_labels,
            "connectivity {connectivity:?}"
        );

        let mut rle = ConnectedComponents::with_connectivity(connectivity);
        let rle_found = rle
            .apply_run_length(ConnectedComponentsArgs { mask: &mask })
            .expect("run length")
            .clone();
        assert_eq!(
            rle_found.items, expected_components,
            "run length {connectivity:?}"
        );
        assert_eq!(rle.labels(), expected_labels, "run length {connectivity:?}");

        let mut block = ConnectedComponents::with_algorithm_and_connectivity(
            ConnectedComponentsAlgorithm::Block2x2RunLength,
            connectivity,
        );
        let block_found = block
            .apply(ConnectedComponentsArgs { mask: &mask })
            .expect("block run length")
            .clone();
        assert_eq!(
            block_found.items, expected_components,
            "block run length {connectivity:?}"
        );
        assert_eq!(
            block.labels(),
            expected_labels,
            "block run length {connectivity:?}"
        );

        let mut bdt = ConnectedComponents::with_algorithm_and_connectivity(
            ConnectedComponentsAlgorithm::BlockDecisionTree,
            connectivity,
        );
        let bdt_found = bdt
            .apply(ConnectedComponentsArgs { mask: &mask })
            .expect("block decision tree")
            .clone();
        assert_eq!(
            bdt_found.items, expected_components,
            "block decision tree {connectivity:?}"
        );
        assert_eq!(
            bdt.labels(),
            expected_labels,
            "block decision tree {connectivity:?}"
        );
    }
}

fn mask_frame(width: u32, height: u32, stride_padding: usize, pixels: &[u8]) -> MaskFrame {
    let mut mask = FrameFixture::new(FixtureSize { width, height })
        .stride_padding(stride_padding)
        .build_mask()
        .expect("mask");
    {
        let mut planes = mask.as_frame_mut().planes_mut();
        let mut plane = planes.pop().expect("plane");
        let stride = plane.stride();
        let width = width as usize;
        for (index, value) in pixels.iter().enumerate() {
            let y = index / width;
            let x = index % width;
            plane.data()[y * stride + x] = *value;
        }
    }
    mask
}

fn visible_mask_bytes(mask: &MaskFrame, width: usize, height: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(width * height);
    let plane = mask.as_frame().planes().pop().expect("plane");
    let stride = plane.stride();
    for y in 0..height {
        let start = y * stride;
        out.extend_from_slice(&plane.data()[start..start + width]);
    }
    out
}

fn binarize_mask(mask: &mut MaskFrame, threshold: u8) {
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            for byte in row.data() {
                *byte = if *byte >= threshold { 255 } else { 0 };
            }
        });
}

fn connected_components_oracle(
    src: &[u8],
    width: usize,
    height: usize,
    connectivity: Connectivity,
) -> (Vec<Component>, Vec<u32>) {
    let mut labels = vec![0u32; width * height];
    let mut components = Vec::new();
    let mut next_label = 1u32;
    let mut queue = VecDeque::new();
    for y in 0..height {
        for x in 0..width {
            let index = y * width + x;
            if src[index] == 0 || labels[index] != 0 {
                continue;
            }
            labels[index] = next_label;
            queue.push_back((x, y));
            let mut component = Component {
                label: next_label,
                area: 0,
                min_x: x as u32,
                min_y: y as u32,
                max_x: x as u32,
                max_y: y as u32,
            };
            while let Some((cx, cy)) = queue.pop_front() {
                component.area += 1;
                component.min_x = component.min_x.min(cx as u32);
                component.min_y = component.min_y.min(cy as u32);
                component.max_x = component.max_x.max(cx as u32);
                component.max_y = component.max_y.max(cy as u32);
                for (nx, ny) in component_neighbors(cx, cy, width, height, connectivity) {
                    let neighbor_index = ny * width + nx;
                    if src[neighbor_index] != 0 && labels[neighbor_index] == 0 {
                        labels[neighbor_index] = next_label;
                        queue.push_back((nx, ny));
                    }
                }
            }
            components.push(component);
            next_label += 1;
        }
    }
    (components, labels)
}

fn component_stats_without_labels(components: &[Component]) -> Vec<(u32, u32, u32, u32, u32)> {
    let mut stats = components
        .iter()
        .map(|component| {
            (
                component.area,
                component.min_x,
                component.min_y,
                component.max_x,
                component.max_y,
            )
        })
        .collect::<Vec<_>>();
    stats.sort_unstable();
    stats
}

fn component_neighbors(
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    connectivity: Connectivity,
) -> Vec<(usize, usize)> {
    let mut neighbors = Vec::with_capacity(8);
    for dy in -1isize..=1 {
        for dx in -1isize..=1 {
            if dx == 0 && dy == 0 {
                continue;
            }
            if connectivity == Connectivity::Four && dx.unsigned_abs() + dy.unsigned_abs() != 1 {
                continue;
            }
            let nx = x as isize + dx;
            let ny = y as isize + dy;
            if nx >= 0 && ny >= 0 && (nx as usize) < width && (ny as usize) < height {
                neighbors.push((nx as usize, ny as usize));
            }
        }
    }
    neighbors
}

#[test]
fn run_length_connected_components_matches_flood_fill_labels() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 8,
        height: 4,
    })
    .stride_padding(3)
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| match y {
            0 => {
                row.data()[1..=3].fill(255);
                row.data()[6] = 255;
            }
            1 => {
                row.data()[2..=4].fill(255);
                row.data()[6] = 255;
            }
            2 => {
                row.data()[0] = 255;
                row.data()[7] = 255;
            }
            3 => {
                row.data()[0..=1].fill(255);
            }
            _ => {}
        });

    let mut flood = ConnectedComponents::new();
    let flood_found = flood
        .apply(ConnectedComponentsArgs { mask: &mask })
        .expect("flood")
        .clone();
    let flood_labels = flood.labels().to_vec();

    let mut rle = ConnectedComponents::new();
    let rle_found = rle
        .apply_run_length(ConnectedComponentsArgs { mask: &mask })
        .expect("rle")
        .clone();

    assert_eq!(rle_found, flood_found);
    assert_eq!(rle.labels(), flood_labels);
    assert_eq!(
        rle.diagnostics(),
        ConnectedComponentsDiagnostics {
            component_count: rle_found.items.len(),
            run_count: 7,
            zero_overlap_run_count: rle.diagnostics().zero_overlap_run_count,
            single_overlap_run_count: rle.diagnostics().single_overlap_run_count,
            multi_overlap_run_count: rle.diagnostics().multi_overlap_run_count,
            union_count: rle.diagnostics().union_count,
            previous_index_advance_count: rle.diagnostics().previous_index_advance_count,
            overlap_scan_iteration_count: rle.diagnostics().overlap_scan_iteration_count,
            root_find_count: rle.diagnostics().root_find_count,
            root_canonical_hit_count: rle.diagnostics().root_canonical_hit_count,
            root_full_walk_count: rle.diagnostics().root_full_walk_count,
            union_attempt_count: rle.diagnostics().union_attempt_count,
            parent_rewrite_count: rle.diagnostics().parent_rewrite_count,
            queue_high_water: 0,
            label_width_bits: 32,
            label_bytes: rle.labels.capacity() * std::mem::size_of::<u32>(),
            scan_ns: rle.diagnostics().scan_ns,
            finalize_ns: rle.diagnostics().finalize_ns,
            row_scan_ns: rle.diagnostics().row_scan_ns,
            run_emit_ns: rle.diagnostics().run_emit_ns,
            overlap_resolve_ns: rle.diagnostics().overlap_resolve_ns,
            component_stat_update_ns: rle.diagnostics().component_stat_update_ns,
            filter_ns: rle.diagnostics().filter_ns,
            final_compact_ns: rle.diagnostics().final_compact_ns,
        }
    );
}

#[test]
fn run_length_connected_components_reuses_work_buffers() {
    let mut noisy = FrameFixture::new(FixtureSize {
        width: 16,
        height: 8,
    })
    .build_mask()
    .expect("noisy mask");
    noisy
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for x in 0..16 {
                if (x + y) % 3 == 0 {
                    row.data()[x] = 255;
                }
            }
        });
    let mut sparse = FrameFixture::new(FixtureSize {
        width: 16,
        height: 8,
    })
    .build_mask()
    .expect("sparse mask");
    sparse
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data()[1..3].fill(255);
        });

    let mut components = ConnectedComponents::new();
    components
        .apply(ConnectedComponentsArgs { mask: &noisy })
        .expect("noisy components");
    let capacities = (
        components.runs.capacity(),
        components.previous_runs.capacity(),
        components.current_runs.capacity(),
        components.parent_labels.capacity(),
        components.final_labels.capacity(),
    );

    components
        .apply(ConnectedComponentsArgs { mask: &sparse })
        .expect("sparse components");

    assert_eq!(components.runs.capacity(), capacities.0);
    assert_eq!(components.previous_runs.capacity(), capacities.1);
    assert_eq!(components.current_runs.capacity(), capacities.2);
    assert_eq!(components.parent_labels.capacity(), capacities.3);
    assert_eq!(components.final_labels.capacity(), capacities.4);
    assert!(
        components.scratch_capacity_bytes()
            >= components
                .labels
                .capacity()
                .saturating_mul(std::mem::size_of::<u32>())
    );
    assert_eq!(
        components.scratch_capacity_bytes(),
        components
            .label_capacity_bytes()
            .saturating_add(components.retained_workspace_capacity_bytes())
    );
}

#[test]
fn run_length_connected_components_use_compact_retained_runs() {
    assert_eq!(std::mem::size_of::<ComponentRun>(), 12);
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
            label_bytes: components.labels.capacity() * std::mem::size_of::<u32>(),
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
