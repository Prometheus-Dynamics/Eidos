//! The run seam between ArUco mask prep and candidate quads returns what the
//! byte-mask stages return: `ArucoMaskPrep::apply_runs_into` yields the runs
//! of the mask `ArucoMaskPrep::apply` writes, and
//! `CandidateQuadFinder::apply_runs_into` yields the quads
//! `CandidateQuadFinder::apply` finds on that mask, in the same order, with
//! `solid_max_side` 0; with the default it yields a subset of them, in
//! order.

use eidos_aruco::{ArucoDictionaryKind, ArucoQuads, BitGrid, dictionary};
use eidos_core::{FrameLease, MaskFrame};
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
        frame.meta().format.resolution,
        eidos_core::ColorSpace::Unknown,
    );
    MaskFrame::from_frame_unchecked(FrameLease::allocate_host_owned(format, 0).expect("mask"))
}

#[test]
fn run_seam_matches_byte_mask_stages() {
    let mut mask_prep = ArucoMaskPrep::new(ArucoMaskPrepConfig::default());
    let all_components = CandidateQuadFinderConfig {
        solid_max_side: 0,
        ..CandidateQuadFinderConfig::default()
    };
    let mut mask_finder = CandidateQuadFinder::new(all_components);
    let mut run_finder = CandidateQuadFinder::new(all_components);
    let mut gated_finder = CandidateQuadFinder::new(CandidateQuadFinderConfig::default());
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
                src: &frame,
                dst: &mut mask,
            })
            .expect("mask prep");
        mask_runs.rebuild_from_mask(&mask).expect("mask runs");
        mask_prep
            .apply_runs_into(&frame, &mut runs)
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
    }
}
