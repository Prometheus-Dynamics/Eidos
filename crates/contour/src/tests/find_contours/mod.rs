use super::*;
use crate::find_contours::{mask_foreground_bounds, row_all_nonzero, row_all_zero};
use eidos_core::{
    CvEventKind, CvInstrumentedOp, CvMetricsLevel, CvPathKind, FourCc, cv_path_declaration,
};
use eidos_frame::FrameRoi;
use eidos_test_fixtures::{FixturePattern, FixtureSize, FrameFixture};

#[test]
fn contour_finder_returns_empty_for_empty_mask() {
    let mask = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .stride_padding(2)
    .build_mask()
    .expect("mask");

    let contours = ContourFinder::default()
        .apply(ContourFinderArgs { mask: &mask })
        .expect("contours")
        .clone();

    assert!(contours.items.is_empty());
}

#[test]
fn suzuki_abe_input_scans_use_shared_row_occupancy_semantics() {
    let rows = [
        [0, 0, 0, 0, 0, 0, 0],
        [0, 0, 255, 255, 0, 0, 0],
        [0, 255, 255, 255, 255, 0, 0],
        [0, 0, 0, 0, 0, 0, 0xA5],
    ];
    let row_refs: Vec<&[u8]> = rows.iter().map(|row| &row[..]).collect();

    assert!(row_all_zero(row_refs[0], 7));
    assert!(!row_all_zero(row_refs[1], 7));
    assert!(row_all_nonzero(&[255, 255, 255, 0xA5], 3));
    assert!(!row_all_nonzero(row_refs[2], 7));

    let bounds = mask_foreground_bounds(&row_refs, 6, 4).expect("foreground bounds");
    assert_eq!(bounds.left, 1);
    assert_eq!(bounds.top, 1);
    assert_eq!(bounds.right, 5);
    assert_eq!(bounds.bottom, 3);
}

#[test]
fn contour_finder_extracts_rectangle_boundary_on_padded_mask() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 5,
        height: 4,
    })
    .stride_padding(3)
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

    let contours = ContourFinder::default()
        .apply(ContourFinderArgs { mask: &mask })
        .expect("contours")
        .clone();

    assert_eq!(contours.items.len(), 1);
    assert_eq!(contours.items[0].points.len(), 6);
    let measurements = ContourMeasurer::new().apply(&contours).clone();
    assert_eq!(
        measurements.items[0],
        ContourMeasurement {
            bounds: RectI {
                x: 1,
                y: 1,
                width: 3,
                height: 2,
            },
            point_count: 6,
        }
    );
}

#[test]
fn suzuki_abe_external_chain_approx_simple_keeps_bounds_with_fewer_points() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 8,
        height: 6,
    })
    .stride_padding(2)
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if (1..=4).contains(&y) {
                row.data()[2..=6].fill(255);
            }
        });

    let mut full = ContourFinder::new(ContourFinderConfig {
        external_only: true,
        algorithm: ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
        approximation: ContourApproximationMode::None,
        ..ContourFinderConfig::default()
    });
    let full_contours = full
        .apply(ContourFinderArgs { mask: &mask })
        .expect("full contours")
        .clone();

    let mut simple = ContourFinder::new(ContourFinderConfig {
        external_only: true,
        algorithm: ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
        approximation: ContourApproximationMode::ChainApproxSimple,
        ..ContourFinderConfig::default()
    });
    let simple_contours = simple
        .apply(ContourFinderArgs { mask: &mask })
        .expect("simple contours")
        .clone();

    assert_eq!(full_contours.items.len(), 1);
    assert_eq!(simple_contours.items.len(), 1);
    let full_measurement = ContourMeasurer::new().apply(&full_contours).items[0];
    let simple_measurement = ContourMeasurer::new().apply(&simple_contours).items[0];
    assert_eq!(simple_measurement.bounds, full_measurement.bounds);
    assert!(
        simple_measurement.point_count < full_measurement.point_count,
        "simple {} should be less than full {}",
        simple_measurement.point_count,
        full_measurement.point_count
    );
}

#[test]
fn contour_finder_handles_one_column_vertical_run_on_padded_mask() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 1,
        height: 5,
    })
    .stride_padding(3)
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if (1..=3).contains(&y) {
                row.data()[0] = 255;
            }
        });

    for algorithm in [
        ContourTraceAlgorithm::ConnectedComponentBoundary,
        ContourTraceAlgorithm::RasterBoundaryScan,
        ContourTraceAlgorithm::LinkRunsExternalBoundary,
        ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
        ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing,
    ] {
        let mut finder = ContourFinder::new(ContourFinderConfig {
            algorithm,
            ..ContourFinderConfig::default()
        });
        let contours = finder
            .apply(ContourFinderArgs { mask: &mask })
            .expect("contours")
            .clone();
        let measurements = ContourMeasurer::new().apply(&contours).clone();

        assert_eq!(contours.items.len(), 1, "{algorithm:?}");
        assert_eq!(
            measurements.items[0].bounds,
            RectI {
                x: 0,
                y: 1,
                width: 1,
                height: 3,
            },
            "{algorithm:?}"
        );
        let expected_point_count = match algorithm {
            ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing => 4,
            _ => 3,
        };
        assert_eq!(
            measurements.items[0].point_count, expected_point_count,
            "{algorithm:?}"
        );
    }

    let plane = mask.as_frame().planes().pop().expect("plane");
    let stride = plane.stride();
    for y in 0..5 {
        assert_eq!(
            &plane.data()[y * stride + 1..y * stride + 4],
            &[0xA5, 0xA5, 0xA5],
            "padding row {y}"
        );
    }
}

#[test]
fn link_runs_external_boundaries_match_component_bounds_with_lower_scratch() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 1024,
        height: 512,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if (80..=260).contains(&y) {
                row.data()[100..=260].fill(255);
            }
            if (320..=430).contains(&y) {
                row.data()[700..=890].fill(255);
            }
        });

    let mut connected = ContourFinder::new(ContourFinderConfig {
        external_only: true,
        algorithm: ContourTraceAlgorithm::ConnectedComponentBoundary,
        ..ContourFinderConfig::default()
    });
    let connected_contours = connected
        .apply(ContourFinderArgs { mask: &mask })
        .expect("connected contours")
        .clone();

    let mut link_runs = ContourFinder::new(ContourFinderConfig {
        external_only: true,
        algorithm: ContourTraceAlgorithm::LinkRunsExternalBoundary,
        ..ContourFinderConfig::default()
    });
    let link_contours = link_runs
        .apply(ContourFinderArgs { mask: &mask })
        .expect("link-runs contours")
        .clone();

    let mut connected_bounds = ContourMeasurer::new()
        .apply(&connected_contours)
        .items
        .iter()
        .map(|item| item.bounds)
        .collect::<Vec<_>>();
    let mut link_bounds = ContourMeasurer::new()
        .apply(&link_contours)
        .items
        .iter()
        .map(|item| item.bounds)
        .collect::<Vec<_>>();
    connected_bounds.sort_by_key(|rect| (rect.x, rect.y, rect.width, rect.height));
    link_bounds.sort_by_key(|rect| (rect.x, rect.y, rect.width, rect.height));

    assert_eq!(link_bounds, connected_bounds);
    assert!(
        link_runs.hierarchy().iter().all(|entry| {
            !entry.is_hole && entry.parent.is_none() && entry.first_child.is_none()
        })
    );
    assert!(
        link_runs.scratch_capacity_bytes() < connected.scratch_capacity_bytes(),
        "link-runs scratch {} should be lower than connected-component scratch {}",
        link_runs.scratch_capacity_bytes(),
        connected.scratch_capacity_bytes()
    );
}

#[test]
fn link_runs_reports_two_level_hole_hierarchy_without_label_image() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 16,
        height: 12,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if (2..=9).contains(&y) {
                row.data()[3..=12].fill(255);
            }
            if (5..=6).contains(&y) {
                row.data()[7..=8].fill(0);
            }
        });

    let mut finder = ContourFinder::new(ContourFinderConfig {
        algorithm: ContourTraceAlgorithm::LinkRunsExternalBoundary,
        ..ContourFinderConfig::default()
    });
    let contours = finder
        .apply(ContourFinderArgs { mask: &mask })
        .expect("link-runs contours")
        .clone();
    let hierarchy = finder.hierarchy().to_vec();

    assert_eq!(contours.items.len(), 2);
    assert_eq!(hierarchy.len(), 2);
    let external = hierarchy
        .iter()
        .position(|entry| !entry.is_hole)
        .expect("external contour");
    let hole = hierarchy
        .iter()
        .position(|entry| entry.is_hole)
        .expect("hole contour");
    assert_eq!(hierarchy[hole].parent, Some(external));
    assert_eq!(hierarchy[external].first_child, Some(hole));

    let measurements = ContourMeasurer::new().apply(&contours).clone();
    assert_eq!(
        measurements.items[external].bounds,
        RectI {
            x: 3,
            y: 2,
            width: 10,
            height: 8,
        }
    );
    assert_eq!(
        measurements.items[hole].bounds,
        RectI {
            x: 6,
            y: 4,
            width: 4,
            height: 4,
        }
    );
    assert!(
        finder
            .metrics()
            .events
            .iter()
            .all(|event| event.kind != CvEventKind::SelectedLabelStorage)
    );
}

#[test]
fn contour_finder_roi_bounds_scan_and_offsets_points() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 9,
        height: 7,
    })
    .stride_padding(4)
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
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
    let mut full = ContourFinder::default();
    let full_contours = full
        .apply(ContourFinderArgs { mask: &mask })
        .expect("full contours")
        .clone();
    let full_scratch = full.metrics().counters.scratch_high_water_bytes;
    let mut bounded = ContourFinder::default();

    let bounded_contours = bounded
        .apply_roi(ContourFinderRoiArgs { mask: &mask, roi })
        .expect("ROI contours")
        .clone();

    assert_eq!(bounded_contours, full_contours);
    assert!(bounded.metrics().counters.scratch_high_water_bytes < full_scratch);
    let measurements = ContourMeasurer::new().apply(&bounded_contours).clone();
    assert_eq!(
        measurements.items[0].bounds,
        RectI {
            x: 4,
            y: 3,
            width: 3,
            height: 2,
        }
    );
}

#[test]
fn contour_finder_roi_rejects_empty_and_out_of_bounds_windows() {
    let mask = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .build_mask()
    .expect("mask");
    let mut finder = ContourFinder::default();

    let empty = finder
        .apply_roi(ContourFinderRoiArgs {
            mask: &mask,
            roi: FrameRoi {
                x: 0,
                y: 0,
                width: 0,
                height: 1,
            },
        })
        .expect_err("empty ROI");
    assert!(matches!(empty, EidosError::InvalidFrameDescriptor { .. }));

    let out_of_bounds = finder
        .apply_roi(ContourFinderRoiArgs {
            mask: &mask,
            roi: FrameRoi {
                x: 3,
                y: 0,
                width: 2,
                height: 1,
            },
        })
        .expect_err("out-of-bounds ROI");
    assert!(matches!(
        out_of_bounds,
        EidosError::InvalidFrameDescriptor { .. }
    ));
}

#[test]
fn connected_component_boundary_reports_exact_non_rectangular_boundary_points() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .stride_padding(2)
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| match y {
            1 => row.data()[1..=3].fill(255),
            2 => row.data()[1] = 255,
            3 => row.data()[1..=3].fill(255),
            _ => {}
        });
    let mut finder = ContourFinder::new(ContourFinderConfig {
        algorithm: ContourTraceAlgorithm::ConnectedComponentBoundary,
        ..ContourFinderConfig::default()
    });

    let contours = finder
        .apply(ContourFinderArgs { mask: &mask })
        .expect("contours")
        .clone();

    assert_eq!(contours.items.len(), 1);
    let mut points = contours.items[0].points.clone();
    points.sort_by_key(|point| (point.y, point.x));
    assert_eq!(
        points,
        vec![
            PointI { x: 1, y: 1 },
            PointI { x: 2, y: 1 },
            PointI { x: 3, y: 1 },
            PointI { x: 1, y: 2 },
            PointI { x: 1, y: 3 },
            PointI { x: 2, y: 3 },
            PointI { x: 3, y: 3 },
        ]
    );
    assert_eq!(finder.hierarchy().len(), 1);
    assert!(!finder.hierarchy()[0].is_hole);
}

#[test]
fn raster_boundary_scan_groups_boundary_pixels_without_component_labels() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 5,
        height: 4,
    })
    .stride_padding(3)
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
    let mut finder = ContourFinder::new(ContourFinderConfig {
        algorithm: ContourTraceAlgorithm::RasterBoundaryScan,
        ..ContourFinderConfig::default()
    });

    let contours = finder
        .apply(ContourFinderArgs { mask: &mask })
        .expect("contours")
        .clone();

    assert_eq!(contours.items.len(), 1);
    assert_eq!(contours.items[0].points.len(), 6);
    assert!(finder.labels.is_empty());
    assert!(finder.metrics().counters.scratch_high_water_bytes > 0);
}

#[test]
fn suzuki_abe_external_border_following_traces_rectangle_boundary() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 5,
        height: 4,
    })
    .stride_padding(3)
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
    let mut finder = ContourFinder::new(ContourFinderConfig {
        algorithm: ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
        ..ContourFinderConfig::default()
    });

    let contours = finder
        .apply(ContourFinderArgs { mask: &mask })
        .expect("contours")
        .clone();

    assert_eq!(contours.items.len(), 1);
    assert_eq!(contours.items[0].points.len(), 6);
    assert!(finder.labels.is_empty());
    let measurements = ContourMeasurer::new().apply(&contours).clone();
    assert_eq!(
        measurements.items[0].bounds,
        RectI {
            x: 1,
            y: 1,
            width: 3,
            height: 2,
        }
    );
}

#[test]
fn suzuki_abe_external_border_following_ignores_hole_borders() {
    let donut = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .mask_with_hole(
        RectI {
            x: 0,
            y: 0,
            width: 5,
            height: 5,
        },
        RectI {
            x: 2,
            y: 2,
            width: 1,
            height: 1,
        },
    )
    .build_mask()
    .expect("donut mask");
    let mut finder = ContourFinder::new(ContourFinderConfig {
        algorithm: ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
        ..ContourFinderConfig::default()
    });

    let contours = finder
        .apply(ContourFinderArgs { mask: &donut })
        .expect("contours")
        .clone();

    assert_eq!(contours.items.len(), 1);
    assert_eq!(finder.hierarchy().len(), 1);
    assert!(!finder.hierarchy()[0].is_hole);
}

#[test]
fn suzuki_abe_external_border_following_reports_multiple_external_components() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 9,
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
                row.data()[1..=3].fill(255);
            }
            if (2..=4).contains(&y) {
                row.data()[6..=7].fill(255);
            }
        });
    let mut finder = ContourFinder::new(ContourFinderConfig {
        algorithm: ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
        ..ContourFinderConfig::default()
    });

    let contours = finder
        .apply(ContourFinderArgs { mask: &mask })
        .expect("contours")
        .clone();
    let measurements = ContourMeasurer::new().apply(&contours).clone();
    let mut bounds = measurements
        .items
        .iter()
        .map(|measurement| measurement.bounds)
        .collect::<Vec<_>>();
    bounds.sort_by_key(|bounds| (bounds.x, bounds.y, bounds.width, bounds.height));

    assert_eq!(contours.items.len(), 2);
    assert_eq!(
        bounds,
        vec![
            RectI {
                x: 1,
                y: 1,
                width: 3,
                height: 3,
            },
            RectI {
                x: 6,
                y: 2,
                width: 2,
                height: 3,
            },
        ]
    );
    assert_eq!(finder.hierarchy().len(), 2);
    assert!(finder.hierarchy().iter().all(|entry| !entry.is_hole));
}

#[test]
fn suzuki_abe_external_border_following_merges_edge_touching_components() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 6,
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
                row.data()[3..=4].fill(255);
            }
        });
    let mut finder = ContourFinder::new(ContourFinderConfig {
        algorithm: ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
        ..ContourFinderConfig::default()
    });

    let contours = finder
        .apply(ContourFinderArgs { mask: &mask })
        .expect("contours")
        .clone();
    let measurements = ContourMeasurer::new().apply(&contours).clone();

    assert_eq!(contours.items.len(), 1);
    assert_eq!(
        measurements.items[0].bounds,
        RectI {
            x: 1,
            y: 1,
            width: 4,
            height: 3,
        }
    );
}

#[test]
fn suzuki_abe_external_border_following_uses_compact_background_run_queue() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 7,
        height: 5,
    })
    .stride_padding(2)
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if (1..=3).contains(&y) {
                row.data()[2..=4].fill(255);
            }
        });
    let mut finder = ContourFinder::new(ContourFinderConfig {
        algorithm: ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
        ..ContourFinderConfig::default()
    });

    let contours = finder
        .apply(ContourFinderArgs { mask: &mask })
        .expect("contours");

    assert_eq!(contours.items.len(), 1);
    assert!(finder.suzuki_background_runs_u16.capacity() > 0);
    assert_eq!(finder.suzuki_background_runs_u32.capacity(), 0);
    assert_eq!(finder.queue.capacity(), 0);
}

#[test]
fn suzuki_abe_ccomp_border_following_reports_hole_hierarchy() {
    let donut = FrameFixture::new(FixtureSize {
        width: 7,
        height: 7,
    })
    .mask_with_hole(
        RectI {
            x: 1,
            y: 1,
            width: 5,
            height: 5,
        },
        RectI {
            x: 3,
            y: 3,
            width: 1,
            height: 1,
        },
    )
    .build_mask()
    .expect("donut mask");
    let mut finder = ContourFinder::new(ContourFinderConfig {
        algorithm: ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing,
        ..ContourFinderConfig::default()
    });

    let contours = finder
        .apply(ContourFinderArgs { mask: &donut })
        .expect("contours")
        .clone();
    let hierarchy = finder.hierarchy().to_vec();

    assert_eq!(contours.items.len(), 2);
    assert_eq!(hierarchy.len(), 2);
    assert_eq!(finder.external_indices().collect::<Vec<_>>(), vec![0]);
    assert_eq!(finder.hole_indices().collect::<Vec<_>>(), vec![1]);
    assert_eq!(hierarchy[0].parent, None);
    assert_eq!(hierarchy[0].first_child, Some(1));
    assert_eq!(hierarchy[1].parent, Some(0));
    assert!(hierarchy[1].is_hole);
    assert!(contours.items[0].points.contains(&PointI { x: 1, y: 1 }));
    assert!(contours.items[1].points.contains(&PointI { x: 3, y: 2 }));
}

#[test]
fn suzuki_abe_ccomp_border_following_handles_border_touching_component_with_hole() {
    let mask = FrameFixture::new(FixtureSize {
        width: 7,
        height: 6,
    })
    .mask_with_hole(
        RectI {
            x: 0,
            y: 1,
            width: 5,
            height: 4,
        },
        RectI {
            x: 2,
            y: 2,
            width: 1,
            height: 1,
        },
    )
    .build_mask()
    .expect("mask");
    let mut finder = ContourFinder::new(ContourFinderConfig {
        algorithm: ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing,
        ..ContourFinderConfig::default()
    });

    let contours = finder
        .apply(ContourFinderArgs { mask: &mask })
        .expect("contours")
        .clone();
    let hierarchy = finder.hierarchy().to_vec();
    let measurements = ContourMeasurer::new().apply(&contours).clone();

    assert_eq!(contours.items.len(), 2);
    assert_eq!(hierarchy.len(), 2);
    assert_eq!(finder.external_indices().collect::<Vec<_>>(), vec![0]);
    assert_eq!(finder.hole_indices().collect::<Vec<_>>(), vec![1]);
    assert_eq!(hierarchy[0].first_child, Some(1));
    assert_eq!(hierarchy[1].parent, Some(0));
    assert!(hierarchy[1].is_hole);
    assert_eq!(
        measurements.items[0].bounds,
        RectI {
            x: 0,
            y: 1,
            width: 5,
            height: 4,
        }
    );
}

#[test]
fn suzuki_abe_ccomp_border_following_can_suppress_hole_outputs() {
    let donut = FrameFixture::new(FixtureSize {
        width: 7,
        height: 7,
    })
    .mask_with_hole(
        RectI {
            x: 1,
            y: 1,
            width: 5,
            height: 5,
        },
        RectI {
            x: 3,
            y: 3,
            width: 1,
            height: 1,
        },
    )
    .build_mask()
    .expect("donut mask");
    let mut finder = ContourFinder::new(ContourFinderConfig {
        external_only: true,
        algorithm: ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing,
        ..ContourFinderConfig::default()
    });

    let contours = finder
        .apply(ContourFinderArgs { mask: &donut })
        .expect("contours")
        .clone();

    assert_eq!(contours.items.len(), 1);
    assert_eq!(finder.hierarchy().len(), 1);
    assert!(!finder.hierarchy()[0].is_hole);
}

#[test]
fn suzuki_abe_ccomp_border_following_preserves_cropped_roi_coordinates() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 11,
        height: 9,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if (3..=6).contains(&y) {
                row.data()[4..=8].fill(255);
            }
            if y == 4 {
                row.data()[6] = 0;
            }
        });
    let mut finder = ContourFinder::new(ContourFinderConfig {
        algorithm: ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing,
        ..ContourFinderConfig::default()
    });

    let contours = finder
        .apply(ContourFinderArgs { mask: &mask })
        .expect("contours")
        .clone();
    let measurements = ContourMeasurer::new().apply(&contours).clone();

    assert_eq!(contours.items.len(), 2);
    assert_eq!(
        measurements.items[0].bounds,
        RectI {
            x: 4,
            y: 3,
            width: 5,
            height: 4,
        }
    );
    assert_eq!(finder.hole_indices().count(), 1);
    assert!(
        contours
            .items
            .iter()
            .flat_map(|contour| contour.points.iter())
            .all(|point| point.x >= 4 && point.y >= 3)
    );
}

#[test]
fn suzuki_abe_ccomp_border_following_falls_back_after_byte_label_budget() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 48,
        height: 48,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y % 3 == 1 {
                for x in (1..48).step_by(3) {
                    row.data()[x] = 255;
                }
            }
        });
    let mut finder = ContourFinder::new(ContourFinderConfig {
        algorithm: ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing,
        ..ContourFinderConfig::default()
    })
    .with_metrics_level(CvMetricsLevel::Detailed);

    let contours = finder
        .apply(ContourFinderArgs { mask: &mask })
        .expect("contours")
        .clone();

    assert!(contours.items.len() > 127);
    assert_eq!(finder.hierarchy().len(), contours.items.len());
    assert!(finder.hierarchy().iter().all(|entry| !entry.is_hole));
    assert!(finder.metrics().counters.borders_followed >= contours.items.len() as u64);
    assert!(
        finder.metrics().counters.border_pixels_visited >= finder.metrics().counters.points_emitted
    );
    assert!(finder.metrics().events.iter().any(|event| {
        event.kind == CvEventKind::SelectedLabelStorage && event.a == 16 && event.b > 0
    }));
}

#[test]
fn suzuki_abe_ccomp_reports_byte_label_storage_metrics() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 6,
        height: 5,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if (1..=3).contains(&y) {
                row.data()[1..=4].fill(255);
            }
            if y == 2 {
                row.data()[2] = 0;
            }
        });
    let mut finder = ContourFinder::new(ContourFinderConfig {
        algorithm: ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing,
        ..ContourFinderConfig::default()
    })
    .with_metrics_level(CvMetricsLevel::Detailed);

    let contours = finder
        .apply(ContourFinderArgs { mask: &mask })
        .expect("contours")
        .clone();

    assert!(!contours.items.is_empty());
    assert!(finder.metrics().counters.borders_followed >= contours.items.len() as u64);
    assert!(
        finder.metrics().counters.border_pixels_visited >= finder.metrics().counters.points_emitted
    );
    assert!(finder.metrics().events.iter().any(|event| {
        event.kind == CvEventKind::SelectedLabelStorage && event.a == 8 && event.b > 0
    }));
    assert!(
        finder
            .metrics()
            .stage_timings
            .iter()
            .any(|timing| timing.stage_id == 2 && timing.elapsed_ns > 0)
    );
    assert!(
        finder
            .metrics()
            .stage_timings
            .iter()
            .any(|timing| timing.stage_id == 3 && timing.elapsed_ns > 0)
    );
}

#[test]
fn suzuki_abe_ccomp_border_following_handles_all_foreground_frame() {
    let mask = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .pattern(FixturePattern::Solid(255))
    .build_mask()
    .expect("mask");
    let mut finder = ContourFinder::new(ContourFinderConfig {
        algorithm: ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing,
        ..ContourFinderConfig::default()
    });

    let contours = finder
        .apply(ContourFinderArgs { mask: &mask })
        .expect("contours")
        .clone();

    assert_eq!(contours.items.len(), 1);
    assert_eq!(contours.items[0].points.len(), 8);
    assert_eq!(finder.hierarchy().len(), 1);
    assert!(!finder.hierarchy()[0].is_hole);
}

#[test]
fn suzuki_abe_ccomp_releases_label_scratch_for_trivial_frames() {
    let mut noisy = FrameFixture::new(FixtureSize {
        width: 48,
        height: 48,
    })
    .build_mask()
    .expect("noisy mask");
    noisy
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y % 3 == 1 {
                for x in (1..48).step_by(3) {
                    row.data()[x] = 255;
                }
            }
        });
    let all_foreground = FrameFixture::new(FixtureSize {
        width: 48,
        height: 48,
    })
    .pattern(FixturePattern::Solid(255))
    .build_mask()
    .expect("all foreground mask");
    let empty = FrameFixture::new(FixtureSize {
        width: 48,
        height: 48,
    })
    .build_mask()
    .expect("empty mask");
    let mut finder = ContourFinder::new(ContourFinderConfig {
        algorithm: ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing,
        ..ContourFinderConfig::default()
    })
    .with_metrics_level(CvMetricsLevel::Summary);

    let noisy_contours = finder
        .apply(ContourFinderArgs { mask: &noisy })
        .expect("noisy contours")
        .clone();
    assert!(noisy_contours.items.len() > 127);
    let noisy_scratch_capacity = finder.scratch_capacity_bytes();
    assert!(finder.metrics().events.iter().any(|event| {
        event.kind == CvEventKind::SelectedLabelStorage && event.a == 16 && event.b > 0
    }));

    let foreground_contours = finder
        .apply(ContourFinderArgs {
            mask: &all_foreground,
        })
        .expect("all foreground contours")
        .clone();
    let foreground_scratch_capacity = finder.scratch_capacity_bytes();

    assert_eq!(foreground_contours.items.len(), 1);
    assert!(
        foreground_scratch_capacity < noisy_scratch_capacity,
        "all-foreground CCOMP Suzuki-Abe should not retain an unused label plane"
    );
    assert!(
        !finder
            .metrics()
            .events
            .iter()
            .any(|event| { event.kind == CvEventKind::SelectedLabelStorage && event.b > 0 })
    );

    assert!(
        finder
            .apply(ContourFinderArgs { mask: &noisy })
            .expect("noisy contours again")
            .items
            .len()
            > 127
    );
    let noisy_scratch_capacity_again = finder.scratch_capacity_bytes();
    assert!(noisy_scratch_capacity_again >= noisy_scratch_capacity);

    let empty_contours = finder
        .apply(ContourFinderArgs { mask: &empty })
        .expect("empty contours")
        .clone();

    assert!(empty_contours.items.is_empty());
    assert!(
        finder.scratch_capacity_bytes() < noisy_scratch_capacity_again,
        "empty CCOMP Suzuki-Abe should not retain an unused label plane"
    );
}

#[test]
fn suzuki_abe_ccomp_border_following_reuses_scratch_with_stale_empty_rows() {
    let noisy = FrameFixture::new(FixtureSize {
        width: 9,
        height: 7,
    })
    .pattern(FixturePattern::Checkerboard {
        tile: 1,
        low: 255,
        high: 0,
    })
    .build_mask()
    .expect("noisy mask");
    let mut sparse = FrameFixture::new(FixtureSize {
        width: 9,
        height: 7,
    })
    .build_mask()
    .expect("sparse mask");
    sparse
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if (3..=4).contains(&y) {
                row.data()[4..=5].fill(255);
            }
        });
    let mut finder = ContourFinder::new(ContourFinderConfig {
        algorithm: ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing,
        ..ContourFinderConfig::default()
    });

    assert!(
        finder
            .apply(ContourFinderArgs { mask: &noisy })
            .expect("noisy contours")
            .items
            .len()
            > 1
    );
    let noisy_scratch_capacity = finder.scratch_capacity_bytes();
    assert!(noisy_scratch_capacity > 0);
    let contours = finder
        .apply(ContourFinderArgs { mask: &sparse })
        .expect("sparse contours")
        .clone();
    let sparse_scratch_capacity = finder.scratch_capacity_bytes();

    assert_eq!(contours.items.len(), 1);
    assert!(
        sparse_scratch_capacity >= noisy_scratch_capacity,
        "ContourFinder should retain caller-owned scratch for reuse instead of shrinking between frames"
    );
    let measurements = ContourMeasurer::new().apply(&contours).clone();
    assert_eq!(
        measurements.items[0].bounds,
        RectI {
            x: 4,
            y: 3,
            width: 2,
            height: 2,
        }
    );
}

#[test]
fn contour_finder_can_release_retained_scratch_without_dropping_results() {
    let noisy = FrameFixture::new(FixtureSize {
        width: 64,
        height: 64,
    })
    .pattern(FixturePattern::Checkerboard {
        tile: 1,
        low: 255,
        high: 0,
    })
    .build_mask()
    .expect("noisy mask");
    let mut finder = ContourFinder::new(ContourFinderConfig {
        algorithm: ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing,
        ..ContourFinderConfig::default()
    });

    let contours_before_release = finder
        .apply(ContourFinderArgs { mask: &noisy })
        .expect("contours")
        .clone();
    let hierarchy_before_release = finder.hierarchy().to_vec();
    let scratch_before_release = finder.scratch_capacity_bytes();

    assert!(!contours_before_release.items.is_empty());
    assert!(scratch_before_release > 64 * 64);

    finder.release_retained_scratch();

    assert_eq!(finder.contours, contours_before_release);
    assert_eq!(finder.hierarchy(), hierarchy_before_release);
    assert!(
        finder.scratch_capacity_bytes() < scratch_before_release,
        "explicit release should drop transient label/mark storage while preserving contour output"
    );
}

#[test]
fn contour_finder_can_handoff_output_and_release_workspace_memory() {
    let noisy = FrameFixture::new(FixtureSize {
        width: 64,
        height: 64,
    })
    .pattern(FixturePattern::Checkerboard {
        tile: 1,
        low: 255,
        high: 0,
    })
    .build_mask()
    .expect("noisy mask");
    let mut finder = ContourFinder::new(ContourFinderConfig {
        algorithm: ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing,
        ..ContourFinderConfig::default()
    });

    let borrowed_contours = finder
        .apply(ContourFinderArgs { mask: &noisy })
        .expect("contours")
        .clone();
    let borrowed_hierarchy = finder.hierarchy().to_vec();
    let retained_before_handoff = finder
        .scratch_capacity_bytes()
        .saturating_add(finder.retained_point_capacity_bytes());

    let output = finder.take_output_and_release_retained_scratch();

    assert_eq!(output.contours, borrowed_contours);
    assert_eq!(output.hierarchy, borrowed_hierarchy);
    assert!(finder.contours.items.is_empty());
    assert!(finder.hierarchy().is_empty());
    assert_eq!(finder.scratch_capacity_bytes(), 0);
    assert_eq!(finder.retained_point_capacity_bytes(), 0);
    assert!(
        retained_before_handoff > output.contours.items.len(),
        "test should exercise non-trivial retained workspace before handoff"
    );
}

#[test]
fn contour_finder_metrics_report_native_path_and_scratch() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 5,
        height: 4,
    })
    .stride_padding(3)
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
    let mut finder = ContourFinder::default().with_metrics_level(CvMetricsLevel::Detailed);

    let contours = finder
        .apply(ContourFinderArgs { mask: &mask })
        .expect("contours")
        .clone();

    assert_eq!(contours.items.len(), 1);
    assert_eq!(finder.metrics().selected_path, CvPathKind::Native);
    assert_eq!(finder.metrics().input_format, Some(FourCc::R8));
    assert_eq!(finder.metrics().counters.input_pixels_read, 20);
    assert_eq!(finder.metrics().counters.output_items, 1);
    assert_eq!(finder.metrics().counters.hierarchy_nodes, 1);
    assert_eq!(
        finder.metrics().counters.points_emitted,
        contours.items[0].points.len() as u64
    );
    assert!(finder.metrics().counters.scratch_high_water_bytes > 0);
    assert_eq!(
        finder.metrics().events[0].kind,
        CvEventKind::SelectedNativePath
    );
    assert!(
        finder
            .metrics()
            .events
            .iter()
            .any(|event| event.kind == CvEventKind::ReusedScratch)
    );

    let path = cv_path_declaration(ContourFinder::supported_paths(), FourCc::R8, FourCc::R8)
        .expect("path");
    assert_eq!(path.path_kind, CvPathKind::Native);
    assert!(path.expects_scratch);
}

#[test]
fn contour_finder_applies_roi_offset_to_points_and_measurements() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if (1..=2).contains(&y) {
                row.data()[1..=2].fill(255);
            }
        });
    let mut finder = ContourFinder::new(ContourFinderConfig {
        external_only: false,
        roi_offset: PointI { x: 10, y: 20 },
        ..ContourFinderConfig::default()
    });

    let contours = finder
        .apply(ContourFinderArgs { mask: &mask })
        .expect("contours")
        .clone();

    assert_eq!(contours.items.len(), 1);
    let measurements = ContourMeasurer::new().apply(&contours).clone();
    assert_eq!(
        measurements.items[0].bounds,
        RectI {
            x: 11,
            y: 21,
            width: 2,
            height: 2,
        }
    );
}

#[test]
fn contour_finder_reuses_owned_point_buffers_between_extractions() {
    let mask = FrameFixture::new(FixtureSize {
        width: 5,
        height: 1,
    })
    .pattern(FixturePattern::Checkerboard {
        tile: 1,
        low: 255,
        high: 0,
    })
    .build_mask()
    .expect("mask");
    let mut finder = ContourFinder::default();

    let first = finder
        .apply(ContourFinderArgs { mask: &mask })
        .expect("contours");
    assert_eq!(first.items.len(), 3);
    let first_capacities = first
        .items
        .iter()
        .map(|contour| contour.points.capacity())
        .collect::<Vec<_>>();
    assert_eq!(finder.reusable_point_buffers(), 0);

    let second = finder
        .apply(ContourFinderArgs { mask: &mask })
        .expect("contours");
    assert_eq!(second.items.len(), 3);
    assert_eq!(
        second
            .items
            .iter()
            .map(|contour| contour.points.capacity())
            .collect::<Vec<_>>(),
        first_capacities
    );
    assert_eq!(
        finder.retained_point_capacity_bytes(),
        first_capacities
            .iter()
            .copied()
            .sum::<usize>()
            .saturating_mul(std::mem::size_of::<PointI>())
    );
    assert_eq!(finder.reusable_point_buffers(), 0);
}

#[test]
fn suzuki_abe_reuses_many_small_contour_buffers_without_capacity_growth() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 96,
        height: 96,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y % 3 == 1 {
                for x in (1..96).step_by(3) {
                    row.data()[x] = 255;
                }
            }
        });
    let mut finder = ContourFinder::new(ContourFinderConfig {
        external_only: true,
        algorithm: ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
        approximation: ContourApproximationMode::ChainApproxSimple,
        ..ContourFinderConfig::default()
    });

    let first_count = finder
        .apply(ContourFinderArgs { mask: &mask })
        .expect("first contours")
        .items
        .len();
    assert!(first_count > 1_000);
    let first_capacity = finder.retained_point_capacity_bytes();
    assert_eq!(
        finder.metrics().counters.retained_buffer_high_water_bytes,
        first_capacity
    );

    let second_count = finder
        .apply(ContourFinderArgs { mask: &mask })
        .expect("second contours")
        .items
        .len();
    let second_capacity = finder.retained_point_capacity_bytes();
    assert_eq!(second_count, first_count);
    assert_eq!(finder.reusable_point_buffers(), 0);
    assert_eq!(second_capacity, first_capacity);
    assert_eq!(
        finder.metrics().counters.retained_buffer_high_water_bytes,
        first_capacity
    );

    let third_count = finder
        .apply(ContourFinderArgs { mask: &mask })
        .expect("third contours")
        .items
        .len();
    assert_eq!(third_count, first_count);
    assert_eq!(finder.retained_point_capacity_bytes(), first_capacity);
}

#[test]
fn suzuki_abe_exposes_trace_measurements_aligned_with_contours() {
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
                row.data()[2..=6].fill(255);
            }
        });
    let mut finder = ContourFinder::new(ContourFinderConfig {
        external_only: true,
        algorithm: ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
        approximation: ContourApproximationMode::ChainApproxSimple,
        ..ContourFinderConfig::default()
    });

    let output = finder
        .apply_with_metrics(ContourFinderArgs { mask: &mask })
        .expect("contours");
    let measured = ContourMeasurer::new().apply(output.contours).clone();

    assert_eq!(output.contours.items.len(), 1);
    assert_eq!(output.measurements, &measured);

    let mut extractor = ContourQuadExtractor::new(ContourQuadExtractionConfig {
        min_width: 3,
        min_height: 3,
        min_points: 4,
        douglas_peucker: Some(DouglasPeuckerConfig {
            epsilon: 1.0,
            closed: true,
            epsilon_policy: Default::default(),
        }),
    });
    let (candidates, report) = extractor
        .apply_with_measurements(output.contours, output.measurements)
        .expect("quad extraction");

    assert_eq!(report.contour_count, 1);
    assert_eq!(report.accepted_count, 1);
    assert_eq!(candidates.items.len(), 1);
}

#[test]
fn contour_finder_release_retained_scratch_drops_pooled_point_buffers() {
    let mask = FrameFixture::new(FixtureSize {
        width: 5,
        height: 1,
    })
    .pattern(FixturePattern::Checkerboard {
        tile: 1,
        low: 255,
        high: 0,
    })
    .build_mask()
    .expect("mask");
    let empty = FrameFixture::new(FixtureSize {
        width: 5,
        height: 1,
    })
    .pattern(FixturePattern::Zero)
    .build_mask()
    .expect("empty mask");
    let mut finder = ContourFinder::default();

    finder
        .apply(ContourFinderArgs { mask: &mask })
        .expect("contours");
    finder
        .apply(ContourFinderArgs { mask: &empty })
        .expect("empty contours");

    assert!(finder.reusable_point_buffers() > 0);
    assert!(finder.retained_point_capacity_bytes() > 0);

    finder.release_retained_scratch();

    assert_eq!(finder.reusable_point_buffers(), 0);
    assert_eq!(finder.retained_point_capacity_bytes(), 0);
}

#[test]
fn contour_finder_keeps_separated_components_distinct() {
    let mask = FrameFixture::new(FixtureSize {
        width: 5,
        height: 1,
    })
    .pattern(FixturePattern::Checkerboard {
        tile: 1,
        low: 255,
        high: 0,
    })
    .build_mask()
    .expect("mask");

    let contours = ContourFinder::default()
        .apply(ContourFinderArgs { mask: &mask })
        .expect("contours")
        .clone();

    assert_eq!(contours.items.len(), 3);
    assert!(
        contours
            .items
            .iter()
            .all(|contour| contour.points.len() == 1)
    );
}

#[test]
fn contour_finder_defines_four_and_eight_connectivity() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[y] = 255;
        });

    let four = ContourFinder::default()
        .apply(ContourFinderArgs { mask: &mask })
        .expect("four-connected contours")
        .clone();
    assert_eq!(four.items.len(), 2);

    let eight = ContourFinder::new(ContourFinderConfig {
        connectivity: ContourConnectivity::Eight,
        ..ContourFinderConfig::default()
    })
    .apply(ContourFinderArgs { mask: &mask })
    .expect("eight-connected contours")
    .clone();
    assert_eq!(eight.items.len(), 1);
}

#[test]
fn solid_mask_and_hole_shape_are_explicit() {
    let solid = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .pattern(FixturePattern::Solid(255))
    .build_mask()
    .expect("solid mask");
    let solid_contours = ContourFinder::default()
        .apply(ContourFinderArgs { mask: &solid })
        .expect("solid contours")
        .clone();
    assert_eq!(solid_contours.items.len(), 1);
    assert_eq!(solid_contours.items[0].points.len(), 8);

    let donut = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .mask_with_hole(
        RectI {
            x: 0,
            y: 0,
            width: 5,
            height: 5,
        },
        RectI {
            x: 2,
            y: 2,
            width: 1,
            height: 1,
        },
    )
    .build_mask()
    .expect("donut mask");
    let mut finder = ContourFinder::default();
    let donut_contours = finder
        .apply(ContourFinderArgs { mask: &donut })
        .expect("donut contours")
        .clone();
    let hierarchy = finder.hierarchy().to_vec();
    assert_eq!(donut_contours.items.len(), 2);
    assert_eq!(hierarchy.len(), 2);
    assert_eq!(finder.external_indices().collect::<Vec<_>>(), vec![0]);
    assert_eq!(finder.hole_indices().collect::<Vec<_>>(), vec![1]);
    assert_eq!(hierarchy[0].parent, None);
    assert_eq!(hierarchy[0].first_child, Some(1));
    assert_eq!(hierarchy[1].parent, Some(0));
    assert!(hierarchy[1].is_hole);
    assert!(
        donut_contours.items[0]
            .points
            .contains(&PointI { x: 2, y: 1 })
    );
    assert!(
        donut_contours.items[0]
            .points
            .contains(&PointI { x: 1, y: 2 })
    );
    assert_eq!(donut_contours.items[1].points.len(), 4);
}

#[test]
fn contour_finder_reports_multi_component_hole_hierarchy() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 8,
        height: 5,
    })
    .stride_padding(2)
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| match y {
            1 => {
                row.data()[1..=3].fill(255);
                row.data()[6] = 255;
            }
            2 => {
                row.data()[1] = 255;
                row.data()[3] = 255;
                row.data()[6] = 255;
            }
            3 => {
                row.data()[1..=3].fill(255);
                row.data()[6] = 255;
            }
            _ => {}
        });
    let mut finder = ContourFinder::default();

    let contours = finder
        .apply(ContourFinderArgs { mask: &mask })
        .expect("contours")
        .clone();
    let hierarchy = finder.hierarchy().to_vec();
    let measurements = ContourMeasurer::new().apply(&contours).clone();
    let external = finder.external_indices().collect::<Vec<_>>();
    let holes = finder.hole_indices().collect::<Vec<_>>();

    assert_eq!(contours.items.len(), 3);
    assert_eq!(external.len(), 2);
    assert_eq!(holes.len(), 1);
    let hole = holes[0];
    let parent = hierarchy[hole].parent.expect("hole parent");
    assert!(external.contains(&parent));
    assert_eq!(hierarchy[parent].first_child, Some(hole));
    assert!(hierarchy[hole].is_hole);
    assert_eq!(
        measurements.items[parent].bounds,
        RectI {
            x: 1,
            y: 1,
            width: 3,
            height: 3,
        }
    );
    assert!(
        external
            .iter()
            .any(|&index| measurements.items[index].bounds
                == RectI {
                    x: 6,
                    y: 1,
                    width: 1,
                    height: 3,
                })
    );
}

#[test]
fn contour_finder_can_return_external_contours_only() {
    let donut = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .mask_with_hole(
        RectI {
            x: 0,
            y: 0,
            width: 5,
            height: 5,
        },
        RectI {
            x: 2,
            y: 2,
            width: 1,
            height: 1,
        },
    )
    .build_mask()
    .expect("donut mask");
    let mut finder = ContourFinder::new(ContourFinderConfig {
        external_only: true,
        ..ContourFinderConfig::default()
    });

    let contours = finder
        .apply(ContourFinderArgs { mask: &donut })
        .expect("contours")
        .clone();

    assert_eq!(contours.items.len(), 1);
    assert_eq!(finder.hierarchy().len(), 1);
    assert_eq!(finder.hierarchy()[0].first_child, None);
}

#[test]
fn diagonal_touching_pixels_use_four_connectivity() {
    let mask = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .pattern(FixturePattern::Checkerboard {
        tile: 1,
        low: 255,
        high: 0,
    })
    .build_mask()
    .expect("mask");

    let contours = ContourFinder::default()
        .apply(ContourFinderArgs { mask: &mask })
        .expect("contours")
        .clone();

    assert_eq!(contours.items.len(), 2);
}
