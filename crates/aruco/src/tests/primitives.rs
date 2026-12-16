use crate::{
    ArucoMaskPrep, ArucoMaskPrepArgs, ArucoMaskPrepConfig, ArucoQuad, CandidateQuadFinder,
    CandidateQuadFinderArgs, CandidateQuadFinderConfig, CandidateQuadFinderRoiArgs, PointI,
};
use eidos_contour::ContourTraceAlgorithm;
use eidos_core::FrameLeaseCompat as _;
use eidos_frame::FrameRoi;
use eidos_mask::AdaptiveThresholdConfig;
use eidos_test_fixtures::{FixturePattern, FixtureSize, FrameFixture};

#[test]
fn mask_prep_writes_to_caller_provided_mask() {
    let frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .pattern(FixturePattern::Checkerboard {
        tile: 1,
        low: 0,
        high: 255,
    })
    .build()
    .expect("frame");
    let mut mask = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .stride_padding(1)
    .build_mask()
    .expect("mask");

    ArucoMaskPrep::new(ArucoMaskPrepConfig {
        adaptive: AdaptiveThresholdConfig {
            radius: 0,
            offset: 0,
        },
        invert: false,
    })
    .apply(ArucoMaskPrepArgs {
        src: (&frame).into(),
        dst: &mut mask,
    })
    .expect("prep");

    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..3], &[255, 255, 255]);
    assert_eq!(&plane.data()[3..4], &[0xA5]);
}

#[test]
fn candidate_quad_finder_uses_contour_quad_or_bounds() {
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

    let mut finder = CandidateQuadFinder::new(CandidateQuadFinderConfig {
        min_width: 4,
        min_height: 4,
        min_points: 4,
        contour_algorithm: ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
        ..CandidateQuadFinderConfig::default()
    });
    let (quads, report) = finder
        .apply(CandidateQuadFinderArgs { mask: &mask })
        .expect("quads");
    let quads = quads.clone();

    assert_eq!(report.contour_count, 1);
    assert_eq!(report.accepted_count, 1);
    assert_eq!(report.rejected_count, 0);
    assert_eq!(
        quads.items,
        vec![ArucoQuad {
            corners: [
                PointI { x: 2, y: 1 },
                PointI { x: 5, y: 1 },
                PointI { x: 5, y: 4 },
                PointI { x: 2, y: 4 },
            ],
        }]
    );
}

#[test]
fn candidate_quad_finder_limits_scan_to_roi_and_offsets_quads() {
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

    let mut finder = CandidateQuadFinder::new(CandidateQuadFinderConfig {
        min_width: 4,
        min_height: 4,
        min_points: 4,
        contour_algorithm: ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
        ..CandidateQuadFinderConfig::default()
    });
    let (quads, report) = finder
        .apply_roi(CandidateQuadFinderRoiArgs {
            mask: &mask,
            roi: FrameRoi {
                x: 3,
                y: 2,
                width: 4,
                height: 4,
            },
        })
        .expect("roi quads");
    let quads = quads.clone();

    assert_eq!(report.contour_count, 1);
    assert_eq!(report.accepted_count, 1);
    assert_eq!(report.rejected_count, 0);
    assert_eq!(
        quads.items,
        vec![ArucoQuad {
            corners: [
                PointI { x: 3, y: 2 },
                PointI { x: 6, y: 2 },
                PointI { x: 6, y: 5 },
                PointI { x: 3, y: 5 },
            ],
        }]
    );
}
