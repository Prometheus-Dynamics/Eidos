use super::*;
use eidos_core::FrameLeaseCompat as _;
use eidos_frame::FrameRoi;
use eidos_geometry::HalfOpenBoxU;
use eidos_mask::{BinaryRun, CompactRunImage};
use eidos_test_fixtures::{FixtureSize, FrameFixture};

#[test]
fn contour_candidate_quad_finder_uses_contour_quad_or_bounds() {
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
                row.data()[2..=5].fill(255);
            }
        });

    let mut finder = ContourCandidateQuadFinder::new(ContourCandidateQuadFinderConfig {
        min_width: 4,
        min_height: 4,
        min_points: 4,
        contour_algorithm: ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing,
        ..ContourCandidateQuadFinderConfig::default()
    });
    let (quads, report) = finder
        .apply(ContourCandidateQuadFinderArgs { mask: &mask })
        .expect("quads");

    assert_eq!(report.contour_count, 1);
    assert_eq!(report.accepted_count, 1);
    assert_eq!(report.rejected_count, 0);
    assert_eq!(quads.items.len(), 1);
    assert_eq!(
        quads.items[0]
            .quad
            .corners
            .map(|point| (point.x as i32, point.y as i32)),
        [(2, 1), (5, 1), (5, 4), (2, 4)]
    );
}

#[test]
fn contour_candidate_quad_finder_limits_scan_to_roi_and_offsets_quads() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 10,
        height: 8,
    })
    .stride_padding(2)
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if (2..=5).contains(&y) {
                row.data()[3..=6].fill(255);
            }
            if (1..=4).contains(&y) {
                row.data()[0..=3].fill(255);
            }
        });

    let mut finder = ContourCandidateQuadFinder::new(ContourCandidateQuadFinderConfig {
        min_width: 4,
        min_height: 4,
        min_points: 4,
        contour_algorithm: ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing,
        ..ContourCandidateQuadFinderConfig::default()
    });
    let (quads, report) = finder
        .apply_roi(ContourCandidateQuadFinderRoiArgs {
            mask: &mask,
            roi: FrameRoi {
                x: 3,
                y: 2,
                width: 4,
                height: 4,
            },
        })
        .expect("roi quads");

    assert_eq!(report.contour_count, 1);
    assert_eq!(report.accepted_count, 1);
    assert_eq!(report.rejected_count, 0);
    assert_eq!(quads.items.len(), 1);
    assert_eq!(
        quads.items[0]
            .quad
            .corners
            .map(|point| (point.x as i32, point.y as i32)),
        [(3, 2), (6, 2), (6, 5), (3, 5)]
    );
}

#[test]
fn compact_run_roi_quad_tracer_crops_and_traces_selected_rois() {
    let mut runs = CompactRunImage::new(10, 8);
    runs.rebuild_from_sorted_binary_runs(
        10,
        8,
        (2..=5).map(|y| BinaryRun {
            y,
            start_x: 3,
            end_x: 7,
        }),
    )
    .expect("compact runs");

    let mut finder = ContourCandidateQuadFinder::new(ContourCandidateQuadFinderConfig {
        min_width: 4,
        min_height: 4,
        min_points: 4,
        contour_algorithm: ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing,
        ..ContourCandidateQuadFinderConfig::default()
    });
    let tracer = CompactRunRoiQuadTracer::new(CompactRunRoiQuadTraceConfig {
        crop_foreground: true,
        trace_i16: false,
    });
    let mut scratch = CompactRunRoiQuadTraceScratch::default();
    let rois = [
        HalfOpenBoxU {
            x0: 0,
            y0: 0,
            x1: 10,
            y1: 8,
        },
        HalfOpenBoxU {
            x0: 0,
            y0: 0,
            x1: 1,
            y1: 1,
        },
    ];
    let mut quads = Vec::new();

    let report = tracer
        .trace_into(
            &mut finder,
            CompactRunRoiQuadTraceArgs {
                frame_width: 10,
                frame_height: 8,
                runs: &runs,
                rois: &rois,
                min_mask_pixels: 4,
            },
            &mut scratch,
            &mut quads,
        )
        .expect("trace compact run rois");

    assert_eq!(report.input_rois, 2);
    assert_eq!(report.accepted_rois, 1);
    assert_eq!(report.selected_rois, 1);
    assert_eq!(report.quads_added, 1);
    assert_eq!(quads.len(), 1);
    assert_eq!(
        quads[0]
            .quad
            .corners
            .map(|point| (point.x as i32, point.y as i32)),
        [(3, 2), (6, 2), (6, 5), (3, 5)]
    );
}

#[test]
fn compact_run_roi_quad_tracer_traces_frame_foreground_bounds() {
    let mut runs = CompactRunImage::new(10, 8);
    runs.rebuild_from_sorted_binary_runs(
        10,
        8,
        (2..=5).map(|y| BinaryRun {
            y,
            start_x: 3,
            end_x: 7,
        }),
    )
    .expect("compact runs");

    let mut finder = ContourCandidateQuadFinder::new(ContourCandidateQuadFinderConfig {
        min_width: 4,
        min_height: 4,
        min_points: 4,
        contour_algorithm: ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing,
        ..ContourCandidateQuadFinderConfig::default()
    });
    let tracer = CompactRunRoiQuadTracer::new(CompactRunRoiQuadTraceConfig {
        crop_foreground: false,
        trace_i16: false,
    });
    let mut scratch = CompactRunRoiQuadTraceScratch::default();
    let mut quads = Vec::new();

    let report = tracer
        .trace_frame_bounds_into(
            &mut finder,
            CompactRunFrameBoundsQuadTraceArgs {
                frame_width: 10,
                frame_height: 8,
                runs: &runs,
                min_mask_pixels: 4,
            },
            &mut scratch,
            &mut quads,
        )
        .expect("trace foreground bounds");

    assert_eq!(report.input_rois, 1);
    assert_eq!(report.accepted_rois, 1);
    assert_eq!(report.quads_added, 1);
    assert_eq!(quads.len(), 1);
    assert_eq!(
        quads[0]
            .quad
            .corners
            .map(|point| (point.x as i32, point.y as i32)),
        [(3, 2), (6, 2), (6, 5), (3, 5)]
    );
}
