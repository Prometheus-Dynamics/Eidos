//! The run seam between ArUco mask prep and candidate quads returns what the
//! byte-mask stages return: `ArucoMaskPrep::apply_runs_into` yields the runs
//! of the mask `ArucoMaskPrep::apply` writes, and
//! `CandidateQuadFinder::apply_runs_into` yields the quads
//! `CandidateQuadFinder::apply` finds on that mask, in the same order, with
//! `solid_max_side` 0 and the hull fallback (and with it the run proposals)
//! off; with the default `solid_max_side` it yields a subset of them, in
//! order. With the run proposals on (the default) every mask quad has a run
//! quad that stands for it: corners within a few pixels, or the same boundary
//! simplified to other vertices (every mask corner within the two routes'
//! simplification tolerances of the run quad's outline).

use eidos_aruco::{ArucoDictionaryKind, ArucoQuad, ArucoQuads, BitGrid, PointI, dictionary};
use eidos_core::prelude::*;
use eidos_core::{FrameLease, MaskFrame, allocate_host_frame};
use eidos_detectors::aruco::{
    ArucoMaskPrep, ArucoMaskPrepArgs, ArucoMaskPrepConfig, CandidateQuadFinder,
    CandidateQuadFinderArgs, CandidateQuadFinderConfig, CompactRunImage,
};
use eidos_test_fixtures::{FixturePattern, FixtureSize, FrameFixture};

/// Textured background, dark blobs and a row of 4x4_50 markers.
fn marker_scene(width: u32, height: u32, padding: usize, seed: u64) -> FrameLease {
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    let mut frame = FrameFixture::new(FixtureSize { width, height })
        .stride_padding(padding)
        .pattern(FixturePattern::Solid(180))
        .build()
        .expect("frame");
    let cell = (width as usize / 80).max(3);
    let markers: Vec<(BitGrid, usize, usize)> = (0..4)
        .map(|index| {
            let grid =
                BitGrid::from_marker(dict, index * 11 + 1, (index % 4) as u8).expect("marker grid");
            (
                grid,
                cell * 2 + index as usize * cell * 9,
                cell * (3 + index as usize),
            )
        })
        .collect();
    let mut state = seed;
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data()[..width as usize].iter_mut().enumerate() {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                let noise = (state >> 58) as u8;
                let blob = (x / 9 + y / 7) % 5 == 0 && (x % 9) < 4 && (y % 7) < 3;
                *value = if blob { 30 + noise } else { 160 + noise };
                for (grid, left, top) in &markers {
                    if x < *left || y < *top {
                        continue;
                    }
                    let (cx, cy) = ((x - left) / cell, (y - top) / cell);
                    if cx >= 6 || cy >= 6 {
                        continue;
                    }
                    let border = cx == 0 || cy == 0 || cx == 5 || cy == 5;
                    let white = !border && grid.bit(cx - 1, cy - 1);
                    *value = if white { 240 } else { 15 };
                }
            }
        });
    frame
}

fn mask_frame_for(frame: &FrameLease) -> MaskFrame {
    let format = eidos_core::MediaFormat::new(
        eidos_core::FourCc::R8,
        frame.format().resolution,
        eidos_core::ColorSpace::Unknown,
        eidos_core::ColorRange::Unknown,
    );
    MaskFrame::from_frame_unchecked(allocate_host_frame(format, 0, None, None).expect("mask"))
}

/// How far a run proposal's corner may sit from the walked outline's
/// corner on these marker scenes (both are outline pixels of one border).
const CORNER_TOLERANCE_PX: i32 = 2;

/// The largest corner distance (Chebyshev) between `a` and `b`, over the
/// cyclic shifts of `b`'s corners (the best one).
fn corner_distance(a: &ArucoQuad, b: &ArucoQuad) -> i32 {
    (0..4)
        .map(|shift| {
            (0..4)
                .map(|k| {
                    let (p, q) = (a.corners[k], b.corners[(k + shift) % 4]);
                    (p.x - q.x).abs().max((p.y - q.y).abs())
                })
                .max()
                .unwrap_or(0)
        })
        .min()
        .unwrap_or(0)
}

/// The distance from `p` to the outline of `quad`.
fn outline_distance(p: PointI, quad: &ArucoQuad) -> f32 {
    let (px, py) = (p.x as f32, p.y as f32);
    (0..4)
        .map(|k| {
            let (a, b) = (quad.corners[k], quad.corners[(k + 1) % 4]);
            let (ax, ay) = (a.x as f32, a.y as f32);
            let (dx, dy) = (b.x as f32 - ax, b.y as f32 - ay);
            let l2 = dx * dx + dy * dy;
            let t = if l2 > 0.0 {
                (((px - ax) * dx + (py - ay) * dy) / l2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            ((ax + t * dx - px).powi(2) + (ay + t * dy - py).powi(2)).sqrt()
        })
        .fold(f32::INFINITY, f32::min)
}

/// The perimeter of `quad`.
fn perimeter(quad: &ArucoQuad) -> f32 {
    (0..4)
        .map(|k| {
            let (a, b) = (quad.corners[k], quad.corners[(k + 1) % 4]);
            ((b.x - a.x) as f32).hypot((b.y - a.y) as f32)
        })
        .sum()
}

/// `got` stands for `want`: the same corners up to [`CORNER_TOLERANCE_PX`],
/// or every corner of `want` within the two simplification tolerances (5%
/// of each perimeter, at least 1 px, the finder's default) of `got`'s
/// outline: the same boundary, simplified twice to other vertices.
fn stands_for(got: &ArucoQuad, want: &ArucoQuad) -> bool {
    let tolerance = (0.05 * perimeter(got)).max(1.0) + (0.05 * perimeter(want)).max(1.0);
    corner_distance(want, got) <= CORNER_TOLERANCE_PX
        || want
            .corners
            .iter()
            .all(|&corner| outline_distance(corner, got) <= tolerance)
}

#[test]
fn run_seam_matches_byte_mask_stages() {
    let mut mask_prep = ArucoMaskPrep::new(ArucoMaskPrepConfig::default());
    let all_components = CandidateQuadFinderConfig {
        solid_max_side: 0,
        dp_hull_fallback_min_side: 0,
        ..CandidateQuadFinderConfig::default()
    };
    let proposals = CandidateQuadFinderConfig {
        solid_max_side: 0,
        ..CandidateQuadFinderConfig::default()
    };
    let mut mask_finder = CandidateQuadFinder::new(all_components);
    let mut run_finder = CandidateQuadFinder::new(all_components);
    let mut gated_finder = CandidateQuadFinder::new(CandidateQuadFinderConfig {
        dp_hull_fallback_min_side: 0,
        ..CandidateQuadFinderConfig::default()
    });
    let mut proposal_mask_finder = CandidateQuadFinder::new(proposals);
    let mut proposal_finder = CandidateQuadFinder::new(proposals);
    let mut proposed = ArucoQuads::default();
    let mut gated = ArucoQuads::default();
    let mut runs = CompactRunImage::default();
    let mut mask_runs = CompactRunImage::default();
    let mut quads = ArucoQuads::default();
    let cases = [
        (1280, 800, 0, 1),
        (640, 400, 0, 2),
        (640, 400, 96, 3),
        (321, 203, 13, 4),
        (77, 61, 5, 5),
    ];
    for (width, height, padding, seed) in cases {
        let frame = marker_scene(width, height, padding, seed);
        let mut mask = mask_frame_for(&frame);
        mask_prep
            .apply(ArucoMaskPrepArgs {
                src: (&frame).into(),
                dst: &mut mask,
            })
            .expect("mask prep");
        mask_runs.rebuild_from_mask(&mask).expect("mask runs");
        mask_prep
            .apply_runs_into((&frame).into(), &mut runs)
            .expect("run prep");
        assert_eq!(
            runs.row_offsets(),
            mask_runs.row_offsets(),
            "{width}x{height}"
        );
        assert_eq!(runs.runs(), mask_runs.runs(), "{width}x{height}");

        let (expected, _) = mask_finder
            .apply(CandidateQuadFinderArgs { mask: &mask })
            .expect("mask quads");
        let report = run_finder
            .apply_runs_into(&runs, &mut quads)
            .expect("run quads");
        assert_eq!(&quads, expected, "{width}x{height} pad {padding}");
        assert_eq!(report.accepted_count, quads.items.len());
        gated_finder
            .apply_runs_into(&runs, &mut gated)
            .expect("gated run quads");
        let mut rest = quads.items.iter();
        for quad in &gated.items {
            assert!(
                rest.any(|candidate| candidate == quad),
                "{width}x{height}: gated quads are an ordered subset"
            );
        }
        if width >= 640 {
            assert!(
                quads.items.len() >= 4,
                "{width}x{height}: markers not found"
            );
        }

        let (expected, _) = proposal_mask_finder
            .apply(CandidateQuadFinderArgs { mask: &mask })
            .expect("mask quads");
        proposal_finder
            .apply_runs_into(&runs, &mut proposed)
            .expect("proposed run quads");
        for want in &expected.items {
            assert!(
                proposed.items.iter().any(|got| stands_for(got, want)),
                "{width}x{height}: no run quad stands for mask quad {want:?}"
            );
        }
    }
}
