//! A frame thresholded and joined as its rows arrive
//! (`ArucoMaskPrep::advance_runs_slices`, `CandidateQuadFinder::advance_runs_slices`,
//! then `finish_runs_slices`) gives the runs and quads of the whole-frame
//! calls exactly, however the rows are split: one row at a time, fixed and
//! uneven slices, three camera-like slices, or all at once. The scenes hold
//! rotated markers across slice boundaries, a ring whose two arms join only
//! at its bottom, components on the last rows, noise, and the empty and
//! all-foreground frames.

use eidos_aruco::{
    ArucoMaskPrep, ArucoMaskPrepConfig, ArucoQuads, CandidateQuadFinder, CandidateQuadFinderConfig,
    CompactRunImage, CompactRunSlices, RunQuadSlices,
};
use eidos_core::{FrameLease, FrameLeaseCompat as _};
use eidos_test_fixtures::{FixturePattern, FixtureSize, FrameFixture};

/// A scene of `width` x `height`: `kind` 0 is markers, a ring and noise, 1
/// is flat (no foreground), 2 is a dark frame with one bright pixel per
/// row (foreground nearly everywhere).
fn scene(width: u32, height: u32, kind: u32, seed: u64) -> FrameLease {
    let mut frame = FrameFixture::new(FixtureSize { width, height })
        .stride_padding(5)
        .pattern(FixturePattern::Solid(170))
        .build()
        .expect("frame");
    let (w, h) = (width as f32, height as f32);
    // Markers: centre, half side, angle, bits.
    let mut state = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let markers: Vec<(f32, f32, f32, f32, u64)> = (0..12)
        .map(|_| {
            let side = 6.0 + (next() % 40) as f32;
            (
                (next() % width as u64) as f32,
                (next() % height as u64) as f32,
                side,
                (next() % 628) as f32 / 100.0,
                next(),
            )
        })
        .collect();
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data()[..width as usize].iter_mut().enumerate() {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                *value = match kind {
                    1 => 170.0,
                    2 => {
                        if x == (y * 7) % width as usize {
                            250.0
                        } else {
                            10.0
                        }
                    }
                    _ => {
                        let mut v = 160.0 + ((x * 31 + y * 17) % 23) as f32;
                        // A ring whose arms meet only at its bottom row.
                        let (rx, ry) = (px - w * 0.3, py - h * 0.55);
                        let r = (rx * rx + ry * ry).sqrt();
                        if (h * 0.18..h * 0.18 + 3.0).contains(&r) && ry > -h * 0.1 {
                            v = 30.0;
                        }
                        for &(cx, cy, side, angle, bits) in &markers {
                            let (dx, dy) = (px - cx, py - cy);
                            let (u, v2) = (
                                dx * angle.cos() + dy * angle.sin(),
                                -dx * angle.sin() + dy * angle.cos(),
                            );
                            if u.abs() < side && v2.abs() < side {
                                let (cu, cv) = (
                                    ((u + side) / (2.0 * side) * 6.0) as u32,
                                    ((v2 + side) / (2.0 * side) * 6.0) as u32,
                                );
                                let border = cu == 0 || cv == 0 || cu >= 5 || cv >= 5;
                                let bit = (bits >> ((cu * 6 + cv) % 64)) & 1 == 1;
                                v = if !border && bit { 230.0 } else { 25.0 };
                            }
                        }
                        // Dark specks on the last rows.
                        if y + 2 >= height as usize && x % 13 < 3 {
                            v = 20.0;
                        }
                        v.clamp(0.0, 255.0)
                    }
                } as u8;
            }
        });
    frame
}

fn whole(src: &FrameLease) -> (CompactRunImage, ArucoQuads) {
    let mut prep = ArucoMaskPrep::new(ArucoMaskPrepConfig::default());
    let mut finder = CandidateQuadFinder::new(CandidateQuadFinderConfig::default());
    let mut runs = CompactRunImage::default();
    let mut quads = ArucoQuads::default();
    prep.apply_runs_into(src.into(), &mut runs).expect("runs");
    finder.apply_runs_into(&runs, &mut quads).expect("quads");
    (runs, quads)
}

fn plans(height: usize) -> Vec<Vec<usize>> {
    let mut plans: Vec<Vec<usize>> = [1usize, 5, 16, 64]
        .iter()
        .map(|&step| {
            (1..=height.div_ceil(step))
                .map(|k| (k * step).min(height))
                .collect()
        })
        .collect();
    plans.push(vec![height]);
    // Three camera-like slices, and uneven ones.
    plans.push(vec![height / 2, height * 86 / 100, height]);
    plans.push(vec![0, 3, 4, 4, 9, height / 3, height - 1, height]);
    plans
}

#[test]
fn sliced_runs_and_quads_match_the_whole_frame_for_every_slicing() {
    let mut prep = ArucoMaskPrep::new(ArucoMaskPrepConfig::default());
    let mut finder = CandidateQuadFinder::new(CandidateQuadFinderConfig::default());
    let mut other_finder_quads = ArucoQuads::default();
    let mut mask_slices = CompactRunSlices::default();
    let mut quad_slices = RunQuadSlices::default();
    let mut runs = CompactRunImage::default();
    let mut quads = ArucoQuads::default();
    let mut checked_quads = 0;
    let mut early_candidates = 0;
    for (width, height, kind, seed) in [
        (320u32, 200u32, 0u32, 1u64),
        (321, 199, 0, 2),
        (640, 400, 0, 3),
        (97, 41, 0, 4),
        (64, 7, 0, 5),
        (200, 120, 1, 6),
        (120, 90, 2, 7),
        (33, 1, 0, 8),
    ] {
        let src = scene(width, height, kind, seed);
        let (expected_runs, expected_quads) = whole(&src);
        let height = height as usize;
        for plan in plans(height) {
            prep.begin_runs_slices((&src).into(), &mut runs, &mut mask_slices)
                .expect("begin");
            finder.begin_runs_slices(&mut quad_slices);
            for &mark in &plan {
                let done = prep
                    .advance_runs_slices((&src).into(), mark, &mut runs, &mut mask_slices)
                    .expect("advance");
                finder
                    .advance_runs_slices(&runs, done, &mut quad_slices)
                    .expect("advance quads");
                assert_eq!(quad_slices.joined_rows(), done.min(height - 1));
                // The finder's own calls between slices leave the pass alone.
                finder
                    .apply_runs_into(&expected_runs, &mut other_finder_quads)
                    .expect("other");
            }
            assert!(mask_slices.is_finished(), "{width}x{height} {plan:?}");
            // Components closed before the last rows were traced early.
            early_candidates += quad_slices.traced_candidates();
            assert_eq!(
                runs.row_offsets(),
                expected_runs.row_offsets(),
                "{width}x{height} {plan:?}"
            );
            assert_eq!(
                runs.runs(),
                expected_runs.runs(),
                "{width}x{height} {plan:?}"
            );
            finder
                .finish_runs_slices(&runs, &mut quad_slices, &mut quads)
                .expect("finish");
            assert_eq!(
                quads.items, expected_quads.items,
                "{width}x{height} kind {kind} {plan:?}"
            );
            checked_quads += quads.items.len();
        }
    }
    assert!(
        checked_quads > 100,
        "the scenes hold quads ({checked_quads})"
    );
    assert!(
        early_candidates > checked_quads / 4,
        "most candidates come before the last row ({early_candidates} of {checked_quads})"
    );
}
