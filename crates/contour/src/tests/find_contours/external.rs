use super::*;
use eidos_core::FrameLeaseCompat as _;

#[test]
fn connected_component_boundary_reports_exact_non_rectangular_boundary_points() {
    crate::accel::conform_scalar(&["eidos.contour.connected_component_boundaries"], || {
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
    });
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
    crate::accel::conform_scalar(
        &["eidos.contour.suzuki_abe_external_border_following"],
        || {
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
        },
    );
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
