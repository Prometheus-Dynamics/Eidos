use super::*;
use eidos_core::FrameLeaseCompat as _;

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
        hull_fallback_min_side: 0,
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
