use super::*;
use eidos_core::FrameLeaseCompat as _;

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
    crate::accel::conform_scalar(
        &[
            "eidos.contour.connected_component_external_boundaries",
            "eidos.contour.link_runs_external_boundaries",
            "eidos.contour.link_runs_ccomp_boundaries",
        ],
        || {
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
            assert!(link_runs.hierarchy().iter().all(|entry| {
                !entry.is_hole && entry.parent.is_none() && entry.first_child.is_none()
            }));
            assert!(
                link_runs.scratch_capacity_bytes() < connected.scratch_capacity_bytes(),
                "link-runs scratch {} should be lower than connected-component scratch {}",
                link_runs.scratch_capacity_bytes(),
                connected.scratch_capacity_bytes()
            );
        },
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
