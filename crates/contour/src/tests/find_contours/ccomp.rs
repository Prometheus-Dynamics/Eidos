use super::*;
use eidos_core::FrameLeaseCompat as _;

#[test]
fn suzuki_abe_ccomp_border_following_reports_hole_hierarchy() {
    crate::accel::conform_scalar(&["eidos.contour.suzuki_abe_ccomp_border_following"], || {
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
    });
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
    eidos_test_fixtures::install_test_clock();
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
    crate::accel::conform_scalar(
        &["eidos.contour.suzuki_abe_ccomp_border_following_release_scratch"],
        || {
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
        },
    );
}

fn ccomp_mask_from_rows(rows: &[&str]) -> eidos_core::MaskFrame {
    let mut mask = FrameFixture::new(FixtureSize {
        width: rows[0].len() as u32,
        height: rows.len() as u32,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, byte) in rows[y].bytes().enumerate() {
                row.data()[x] = if byte == b'#' { 255 } else { 0 };
            }
        });
    mask
}

#[test]
fn suzuki_abe_ccomp_border_following_reports_holes_of_nested_thin_rings() {
    let mask = ccomp_mask_from_rows(&[
        "...........",
        ".#########.",
        ".#.......#.",
        ".#.#####.#.",
        ".#.#...#.#.",
        ".#.#.#.#.#.",
        ".#.#...#.#.",
        ".#.#####.#.",
        ".#.......#.",
        ".#########.",
        "...........",
    ]);
    let mut finder = ContourFinder::new(ContourFinderConfig {
        algorithm: ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing,
        approximation: ContourApproximationMode::ChainApproxSimple,
        ..ContourFinderConfig::default()
    });

    let contours = finder
        .apply(ContourFinderArgs { mask: &mask })
        .expect("contours")
        .clone();
    let hierarchy = finder.hierarchy().to_vec();

    // Ring A, its hole, ring B, its hole, the dot. The zero right neighbour of
    // a ring's left column belongs to the hole, so the outer trace must not
    // mark it as seen or the hole start is skipped.
    assert_eq!(contours.items.len(), 5);
    assert_eq!(finder.external_indices().collect::<Vec<_>>(), vec![0]);
    assert_eq!(finder.hole_indices().collect::<Vec<_>>(), vec![1, 3]);
    assert_eq!(
        hierarchy
            .iter()
            .map(|entry| entry.parent)
            .collect::<Vec<_>>(),
        vec![None, Some(0), Some(1), Some(2), Some(3)]
    );
    assert_eq!(hierarchy[0].first_child, Some(1));
    assert_eq!(hierarchy[2].first_child, Some(3));
    assert!(contours.items[1].points.contains(&PointI { x: 2, y: 1 }));
    assert!(contours.items[3].points.contains(&PointI { x: 4, y: 3 }));
    assert_eq!(contours.items[4].points, vec![PointI { x: 5, y: 5 }]);
    // Outer point order is unchanged by the fix.
    assert_eq!(
        contours.items[0].points,
        vec![
            PointI { x: 1, y: 1 },
            PointI { x: 9, y: 1 },
            PointI { x: 9, y: 9 },
            PointI { x: 1, y: 9 },
            PointI { x: 1, y: 2 },
        ]
    );
}
