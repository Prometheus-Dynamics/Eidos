//! A tag the full search reads with a wrong bit, and the validator turns
//! away, is picked up on the next tracked frame by its probation window
//! instead of waiting for the next full search.

use eidos_aruco::{
    ArucoDictionaryKind, BitGrid, CornerRefiner, MarkerValidationConfig, MarkerValidator,
    QuadDecodePolicy, QuadDetectionDecoder, SUBPIXEL_QUAD_EDGE_OFFSET, dictionary,
};
use eidos_core::FrameLease;
use eidos_core::prelude::*;
use eidos_detectors::aruco::{
    ArucoMaskPrepConfig, CandidateQuadFinderConfig, TagTrackerConfig, TrackedTagArgs,
    TrackedTagConfig, TrackedTagDetector, TrackedTagOutput, TrackedTagStages,
};
use eidos_frame::pyramid::box_downscale_luma;
use eidos_test_fixtures::{FixturePattern, FixtureSize, FrameFixture};

const WIDTH: u32 = 640;
const HEIGHT: u32 = 480;
const ID: u32 = 3;

/// One 4x4_50 marker (12 px cells) on a plain background, with one payload
/// cell inverted when `flipped`, and its half-size pyramid level.
fn frame(flipped: bool) -> (FrameLease, FrameLease) {
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    let grid = BitGrid::from_marker(dict, ID, 0).expect("marker grid");
    let (cell, left, top) = (12usize, 260usize, 180usize);
    let mut frame = FrameFixture::new(FixtureSize {
        width: WIDTH,
        height: HEIGHT,
    })
    .pattern(FixturePattern::Solid(180))
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data()[..WIDTH as usize].iter_mut().enumerate() {
                *value = 180;
                // A white quiet zone of one cell around the marker.
                let (Some(dx), Some(dy)) =
                    ((x + cell).checked_sub(left), (y + cell).checked_sub(top))
                else {
                    continue;
                };
                let (cx, cy) = (dx / cell, dy / cell);
                if cx >= 8 || cy >= 8 {
                    continue;
                }
                if cx == 0 || cy == 0 || cx == 7 || cy == 7 {
                    *value = 235;
                    continue;
                }
                let (cx, cy) = (cx - 1, cy - 1);
                let border = cx == 0 || cy == 0 || cx == 5 || cy == 5;
                let bit = !border && grid.bit(cx - 1, cy - 1);
                let white = bit != (flipped && (cx, cy) == (2, 2));
                *value = if !border && white { 240 } else { 15 };
            }
        });
    let level = box_downscale_luma(&frame, 1).expect("pyramid");
    (frame, level)
}

fn detector() -> TrackedTagDetector {
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    let mut policy = QuadDecodePolicy::ADAPTIVE;
    policy.validation = None;
    TrackedTagDetector::new(
        TrackedTagStages {
            mask: ArucoMaskPrepConfig::default(),
            quads: CandidateQuadFinderConfig::default(),
            decoder: QuadDetectionDecoder::new_with_policy(dict, dict.max_correction_bits, policy),
            validator: MarkerValidator::new(dict, MarkerValidationConfig::DEFAULT),
            refiner: CornerRefiner::default(),
            edge_offset: SUBPIXEL_QUAD_EDGE_OFFSET,
        },
        TrackedTagConfig {
            tracking: TagTrackerConfig {
                full_search_every: 30,
                max_tracks: 8,
                ..TagTrackerConfig::DEFAULT
            },
            // Only the full search, the tracks' windows and the probation
            // windows can find the tag.
            coarse_pass: false,
            fine_pass: false,
            ..TrackedTagConfig::DEFAULT
        },
    )
}

#[test]
fn a_tag_turned_away_by_the_full_search_is_found_on_the_next_tracked_frame() {
    let mut detector = detector();
    let mut out = TrackedTagOutput::default();
    let ids = |out: &TrackedTagOutput| -> Vec<u32> {
        out.validated.kept.items.iter().map(|d| d.id).collect()
    };

    // Frame 0 is a full search: the marker decodes with one correction,
    // which the validator does not allow.
    let (first, level) = frame(true);
    let report = detector
        .apply_into(
            TrackedTagArgs {
                frame: (&first).into(),
                level: (&level).into(),
            },
            &mut out,
        )
        .expect("frame 0");
    assert!(report.plan.full_search.is_some());
    assert!(ids(&out).is_empty(), "frame 0 kept {:?}", ids(&out));
    assert!(
        out.validated.rejected.iter().any(|r| r.detection.id == ID),
        "frame 0 rejected {:?}",
        out.validated.rejected
    );

    // Frame 1 is tracked, with no track yet: the probation window reads it.
    let (second, level) = frame(false);
    let report = detector
        .apply_into(
            TrackedTagArgs {
                frame: (&second).into(),
                level: (&level).into(),
            },
            &mut out,
        )
        .expect("frame 1");
    assert!(report.plan.full_search.is_none(), "{report:?}");
    assert_eq!(report.probation_added, 1, "{report:?}");
    assert_eq!(ids(&out), [ID]);

    // From then on its track holds it; the probation window found it once.
    let report = detector
        .apply_into(
            TrackedTagArgs {
                frame: (&second).into(),
                level: (&level).into(),
            },
            &mut out,
        )
        .expect("frame 2");
    assert!(report.plan.full_search.is_none(), "{report:?}");
    assert_eq!(report.probation_added, 0, "{report:?}");
    assert_eq!(ids(&out), [ID]);
}
