//! `TrackedTagDetector`'s full-resolution searches on a distant oblique
//! 16h5 tag, too thin for the half-size level: the band finds it, the
//! fallback windows keep it, and every detection they add is an exact
//! detection of a full-resolution search of that frame.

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
const HEIGHT: u32 = 400;

/// Frame `index`: a noisy background and one dim 16h5 marker (id 6, cells
/// 205 and 140 over a background of 170, with a quiet zone of one cell) of
/// 2.1 x 3.8 px cells (13 x 23 px), drifting a third of a pixel per frame,
/// area-sampled 4x4 per pixel and blurred by a 3x3 box, as a camera images
/// a distant tag.
fn scene(index: usize) -> (FrameLease, FrameLease) {
    let (cell_w, cell_h) = (2.1f32, 3.8f32);
    let dict = dictionary(ArucoDictionaryKind::AprilTag16h5);
    let grid = BitGrid::from_marker(dict, 6, 0).expect("grid");
    let (left, top) = (300.0 + index as f32 / 3.0, 150.0 + index as f32 / 5.0);
    // Luma of the marker plane at a point, or None off the marker.
    let marker = |x: f32, y: f32| -> Option<f32> {
        let (cx, cy) = (
            ((x - left) / cell_w + 1.0).floor(),
            ((y - top) / cell_h + 1.0).floor(),
        );
        if !(0.0..8.0).contains(&cx) || !(0.0..8.0).contains(&cy) {
            return None;
        }
        let (cx, cy) = (cx as usize, cy as usize);
        if cx == 0 || cy == 0 || cx == 7 || cy == 7 {
            return Some(205.0);
        }
        let (cx, cy) = (cx - 1, cy - 1);
        let border = cx == 0 || cy == 0 || cx == 5 || cy == 5;
        Some(if !border && grid.bit(cx - 1, cy - 1) {
            205.0
        } else {
            140.0
        })
    };
    let (w, h) = (WIDTH as usize, HEIGHT as usize);
    let mut sharp = vec![0f32; w * h];
    let mut state = 0x9e37_79b9_7f4a_7c15u64 ^ index as u64;
    for y in 0..h {
        for x in 0..w {
            let mut sum = 0.0;
            let mut n = 0;
            for sy in 0..4 {
                for sx in 0..4 {
                    if let Some(v) = marker(
                        x as f32 + (sx as f32 + 0.5) / 4.0,
                        y as f32 + (sy as f32 + 0.5) / 4.0,
                    ) {
                        sum += v;
                        n += 1;
                    }
                }
            }
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let background = 170.0 + (state >> 59) as f32;
            sharp[y * w + x] = (sum + background * (16 - n) as f32) / 16.0;
        }
    }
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
            for (x, value) in row.data()[..w].iter_mut().enumerate() {
                let mut sum = 0.0;
                for dy in -1i32..=1 {
                    for dx in -1i32..=1 {
                        let (xx, yy) = (
                            (x as i32 + dx).clamp(0, w as i32 - 1) as usize,
                            (y as i32 + dy).clamp(0, h as i32 - 1) as usize,
                        );
                        sum += sharp[yy * w + xx];
                    }
                }
                *value = (sum / 9.0).round() as u8;
            }
        });
    let level = box_downscale_luma(&frame, 1).expect("pyramid");
    (frame, level)
}

fn detector(fine: bool) -> TrackedTagDetector {
    detector_with(8, 7, fine)
}

/// A detector searching in full every `every` frames, at mask offset
/// `offset`.
fn detector_with(every: u32, offset: i16, fine: bool) -> TrackedTagDetector {
    let dict = dictionary(ArucoDictionaryKind::AprilTag16h5);
    let mut policy = QuadDecodePolicy::ADAPTIVE;
    policy.validation = None;
    TrackedTagDetector::new(
        TrackedTagStages {
            mask: {
                let mut mask = ArucoMaskPrepConfig::default();
                mask.adaptive.offset = offset;
                mask
            },
            quads: CandidateQuadFinderConfig::default(),
            decoder: QuadDetectionDecoder::new_with_policy(dict, dict.max_correction_bits, policy),
            validator: MarkerValidator::new(dict, MarkerValidationConfig::DEFAULT),
            refiner: CornerRefiner::default(),
            edge_offset: SUBPIXEL_QUAD_EDGE_OFFSET,
        },
        TrackedTagConfig {
            tracking: TagTrackerConfig {
                full_search_every: every,
                ..TagTrackerConfig::DEFAULT
            },
            fine_pass: fine,
            ..TrackedTagConfig::DEFAULT
        },
    )
}

const FRAMES: usize = 40;

/// `(id, refined corners as bits)` of the kept detections.
fn signature(out: &TrackedTagOutput) -> Vec<(u32, [[u32; 2]; 4])> {
    out.validated
        .kept
        .items
        .iter()
        .zip(&out.refined.items)
        .map(|(d, r)| (d.id, r.corners.map(|p| [p.x.to_bits(), p.y.to_bits()])))
        .collect()
}

#[test]
fn full_resolution_searches_find_and_keep_a_tag_too_thin_for_the_level() {
    let frames: Vec<(FrameLease, FrameLease)> = (0..FRAMES).map(scene).collect();
    let (mut level_only, mut fine) = (detector(false), detector(true));
    // For checking: full searches of the level at the mask offset and at
    // the window offset (3), and the coarse pass's and the full-resolution
    // searches' detections of the whole frame.
    let (mut full, mut full_window, mut reference) = (
        detector_with(1, 7, false),
        detector_with(1, 3, false),
        detector(true),
    );
    let (mut level_out, mut fine_out, mut reference_out) = (
        TrackedTagOutput::default(),
        TrackedTagOutput::default(),
        TrackedTagOutput::default(),
    );
    let (mut level_seen, mut fine_seen, mut first, mut added, mut bands) = (0, 0, None, 0, 0);
    for (index, (frame, level)) in frames.iter().enumerate() {
        let args = TrackedTagArgs {
            frame: frame.into(),
            level: level.into(),
        };
        level_only
            .apply_into(args, &mut level_out)
            .expect("level only");
        let report = fine
            .apply_into(args, &mut fine_out)
            .expect("full resolution");
        added += report.fine_added;
        bands += usize::from(report.fine_band.is_some());
        let found = |out: &TrackedTagOutput| out.validated.kept.items.iter().any(|d| d.id == 6);
        level_seen += usize::from(found(&level_out));
        if found(&fine_out) {
            fine_seen += 1;
            first.get_or_insert(index);
        }
        // Every detection is an exact detection of a search of the frame.
        let mut known = Vec::new();
        full.apply_into(args, &mut reference_out)
            .expect("full search");
        known.extend(signature(&reference_out));
        full_window
            .apply_into(args, &mut reference_out)
            .expect("full search");
        known.extend(signature(&reference_out));
        reference
            .coarse_detections_into(args, &mut reference_out)
            .expect("coarse");
        known.extend(signature(&reference_out));
        reference
            .fine_detections_into(args, &mut reference_out)
            .expect("full resolution");
        known.extend(signature(&reference_out));
        for detection in signature(&fine_out) {
            assert!(
                known.contains(&detection),
                "frame {index}: {detection:?} is no exact detection of a search of the frame"
            );
        }
        assert!(
            fine_out.validated.kept.items.iter().all(|d| d.id == 6),
            "frame {index}: only id 6 is in the scene"
        );
    }
    assert!(bands > FRAMES / 8, "bands {bands}");
    assert!(added > 0, "added {added}");
    assert!(
        first.is_some_and(|first| first < 8),
        "first sighting {first:?}"
    );
    assert!(fine_seen > level_seen, "{fine_seen} vs {level_seen}");
}
