//! The ArUco stages' `apply_into`-style paths make no heap allocations once
//! warmed up on a frame size.
//!
//! A counting global allocator tallies allocation calls made on the test's
//! own thread (other test threads are not counted), and each stage is run a
//! few times after warm-up with the count checked to stay at zero.
#![allow(unsafe_code)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use eidos_aruco::{
    ArucoDictionaryKind, ArucoQuads, BitGrid, CornerRefineCornersArgs, CornerRefiner,
    DecodeSubpixelQuadsArgs, MarkerValidateSubpixelArgs, MarkerValidationConfig, MarkerValidator,
    QuadDetectionDecoder, RefinedCorners, SUBPIXEL_QUAD_EDGE_OFFSET, ValidatedDetections,
    dictionary, rescale_quads_subpixel,
};
use eidos_core::prelude::*;
use eidos_core::{FrameLease, MaskFrame, allocate_host_frame};
use eidos_detectors::aruco::{
    ArucoDetector, ArucoDetectorConfig, ArucoMaskPrep, ArucoMaskPrepArgs, ArucoMaskPrepConfig,
    CandidateQuadFinder, CandidateQuadFinderArgs, CandidateQuadFinderConfig, CompactRunImage,
};
use eidos_test_fixtures::{FixturePattern, FixtureSize, FrameFixture};

struct CountingAllocator;

thread_local! {
    static COUNTING: Cell<bool> = const { Cell::new(false) };
    static ALLOCATIONS: Cell<u64> = const { Cell::new(0) };
}

fn note_allocation() {
    // `try_with` because the allocator also runs while thread-locals are
    // being torn down.
    let _ = COUNTING.try_with(|counting| {
        if counting.get() {
            let _ = ALLOCATIONS.try_with(|count| count.set(count.get() + 1));
        }
    });
}

// SAFETY: every method forwards to `System` with the caller's arguments
// unchanged, so `System`'s guarantees carry over; the bookkeeping only
// touches const-initialised thread-locals, which never allocate.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        note_allocation();
        // SAFETY: forwarded unchanged; the caller upholds `alloc`'s contract.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        note_allocation();
        // SAFETY: forwarded unchanged; the caller upholds `alloc_zeroed`'s
        // contract.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        note_allocation();
        // SAFETY: forwarded unchanged; the caller upholds `realloc`'s
        // contract for `ptr`, which `System` allocated.
        unsafe { System.realloc(ptr, layout, new_size) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: forwarded unchanged; `ptr` came from `System` with
        // `layout`.
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

/// Heap allocation calls made by `call` on this thread.
fn allocations_during(mut call: impl FnMut()) -> u64 {
    ALLOCATIONS.with(|count| count.set(0));
    COUNTING.with(|counting| counting.set(true));
    call();
    COUNTING.with(|counting| counting.set(false));
    ALLOCATIONS.with(Cell::get)
}

/// A textured gray frame with a row of 4x4_50 markers, so every stage has
/// real work: thousands of runs, holes, traced contours and decodes.
fn marker_scene(width: u32, height: u32) -> FrameLease {
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    let mut frame = FrameFixture::new(FixtureSize { width, height })
        .pattern(FixturePattern::Solid(180))
        .build()
        .expect("frame");
    let cell = (width as usize / 80).max(4);
    let markers: Vec<(BitGrid, usize, usize)> = (0..4)
        .map(|index| {
            let grid = BitGrid::from_marker(dict, index * 7 + 3, 0).expect("marker grid");
            let x = cell * 2 + index as usize * cell * 9;
            (grid, x, cell * 3)
        })
        .collect();
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data()[..width as usize].iter_mut().enumerate() {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                let noise = (state >> 59) as u8;
                // Dark blobs every so often so the background has components.
                let blob = (x / 9 + y / 7) % 5 == 0 && (x % 9) < 4 && (y % 7) < 3;
                *value = if blob { 40 + noise } else { 170 + noise };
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

#[test]
fn aruco_stages_make_no_steady_state_allocations() {
    for (width, height) in [(1280, 800), (640, 400)] {
        let frame = marker_scene(width, height);
        let mut mask = mask_frame_for(&frame);
        let mut runs = CompactRunImage::default();
        let mut quads = ArucoQuads::default();
        let mut mask_prep = ArucoMaskPrep::new(ArucoMaskPrepConfig::default());
        let mut quad_finder = CandidateQuadFinder::new(CandidateQuadFinderConfig::default());
        let mut detector = ArucoDetector::new(ArucoDetectorConfig::default());
        let mut detections = eidos_aruco::ArucoDetections::default();
        // The sub-pixel chain of the staged pipeline, on the run quads.
        let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
        let mut decoder =
            QuadDetectionDecoder::new(dict, dict.max_correction_bits).with_validation(None);
        let mut validator = MarkerValidator::new(dict, MarkerValidationConfig::DEFAULT);
        let mut refiner = CornerRefiner::default();
        let (mut subpixel, mut decoded_corners, mut kept_corners, mut refined) = (
            RefinedCorners::default(),
            RefinedCorners::default(),
            RefinedCorners::default(),
            RefinedCorners::default(),
        );
        let mut decoded = eidos_aruco::ArucoDetections::default();
        let mut validated = ValidatedDetections::default();

        let mut run_all = || {
            let mut counts = [0u64; 9];
            counts[0] = allocations_during(|| {
                mask_prep
                    .apply(ArucoMaskPrepArgs {
                        src: (&frame).into(),
                        dst: &mut mask,
                    })
                    .expect("mask prep");
            });
            counts[1] = allocations_during(|| {
                quad_finder
                    .apply(CandidateQuadFinderArgs { mask: &mask })
                    .expect("mask quads");
            });
            counts[2] = allocations_during(|| {
                mask_prep
                    .apply_runs_into((&frame).into(), &mut runs)
                    .expect("runs prep");
            });
            counts[3] = allocations_during(|| {
                quad_finder
                    .apply_runs_into(&runs, &mut quads)
                    .expect("run quads");
            });
            counts[4] = allocations_during(|| {
                detector
                    .apply_into(&frame, &mut detections)
                    .expect("detector");
            });
            counts[5] = allocations_during(|| {
                rescale_quads_subpixel(
                    &quads,
                    (width as usize, height as usize),
                    (width as usize, height as usize),
                    SUBPIXEL_QUAD_EDGE_OFFSET,
                    &mut subpixel,
                );
            });
            counts[6] = allocations_during(|| {
                decoder
                    .apply_subpixel_into(
                        DecodeSubpixelQuadsArgs {
                            frame: (&frame).into(),
                            quads: &subpixel,
                        },
                        &mut decoded,
                        &mut decoded_corners,
                    )
                    .expect("subpixel decode");
            });
            counts[7] = allocations_during(|| {
                validator
                    .apply_subpixel_into(
                        MarkerValidateSubpixelArgs {
                            frame: (&frame).into(),
                            detections: &decoded,
                            corners: &decoded_corners,
                        },
                        &mut validated,
                        &mut kept_corners,
                    )
                    .expect("subpixel validate");
            });
            counts[8] = allocations_during(|| {
                refiner
                    .apply_corners_into(
                        CornerRefineCornersArgs {
                            frame: (&frame).into(),
                            corners: &kept_corners,
                        },
                        &mut refined,
                    )
                    .expect("refine corners");
            });
            (
                counts,
                runs.runs().len(),
                detections.items.len().min(validated.kept.items.len()),
            )
        };
        run_all();
        let (_, run_count, detection_count) = run_all();
        assert!(run_count > 1000, "{width}x{height}: scene too plain");
        assert!(
            detection_count > 0,
            "{width}x{height}: scene decodes no marker"
        );
        for _ in 0..3 {
            let (counts, _, _) = run_all();
            assert_eq!(
                counts, [0; 9],
                "{width}x{height}: allocations per call \
                 [mask prep, mask quads, runs prep, run quads, detector, \
                 subpixel rescale, subpixel decode, subpixel validate, refine]"
            );
        }
    }
}

/// With `stage-timing` the stages' sub-step timers run (and, through the
/// test above, allocate nothing): each stage's sub-steps are non-zero where
/// the stage has work and sum to at most the stage's wall time.
#[cfg(feature = "stage-timing")]
#[test]
fn stage_timers_split_every_stage() {
    use std::time::Instant;

    let frame = marker_scene(1280, 800);
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    let mut mask_prep = ArucoMaskPrep::new(ArucoMaskPrepConfig::default());
    let mut quad_finder = CandidateQuadFinder::new(CandidateQuadFinderConfig::default());
    let mut decoder =
        QuadDetectionDecoder::new(dict, dict.max_correction_bits).with_validation(None);
    let mut refiner = CornerRefiner::default();
    let (mut runs, mut quads) = (CompactRunImage::default(), ArucoQuads::default());
    let (mut subpixel, mut decoded_corners, mut refined) = (
        RefinedCorners::default(),
        RefinedCorners::default(),
        RefinedCorners::default(),
    );
    let mut decoded = eidos_aruco::ArucoDetections::default();
    for _ in 0..2 {
        let t0 = Instant::now();
        mask_prep
            .apply_runs_into((&frame).into(), &mut runs)
            .expect("runs");
        let t1 = Instant::now();
        let report = quad_finder
            .apply_runs_into(&runs, &mut quads)
            .expect("quads");
        let t2 = Instant::now();
        rescale_quads_subpixel(
            &quads,
            (1280, 800),
            (1280, 800),
            SUBPIXEL_QUAD_EDGE_OFFSET,
            &mut subpixel,
        );
        let t3 = Instant::now();
        decoder
            .apply_subpixel_into(
                DecodeSubpixelQuadsArgs {
                    frame: (&frame).into(),
                    quads: &subpixel,
                },
                &mut decoded,
                &mut decoded_corners,
            )
            .expect("decode");
        let t4 = Instant::now();
        refiner
            .apply_corners_into(
                CornerRefineCornersArgs {
                    frame: (&frame).into(),
                    corners: &decoded_corners,
                },
                &mut refined,
            )
            .expect("refine");
        let t5 = Instant::now();
        let ns = |a: Instant, b: Instant| (b - a).as_nanos() as u64;

        let mask = mask_prep.last_substage_ns();
        assert!(mask.box_columns > 0 && mask.threshold > 0, "{mask:?}");
        assert!(mask.box_columns + mask.threshold + mask.runs <= ns(t0, t1));
        let phases = report.substage_ns;
        assert!(phases.join > 0 && phases.trace > 0 && phases.douglas_peucker > 0);
        assert!(phases.total() <= ns(t1, t2), "{phases:?}");
        let decode = decoder.last_report().substage_ns;
        assert!(decode.sample > 0 && decode.otsu > 0 && decode.bit_match > 0);
        let decode_sum =
            decode.sample + decode.otsu + decode.bit_match + decode.weak_refine + decode.emit;
        assert!(decode_sum <= ns(t3, t4), "{decode:?}");
        let refine = refiner.last_report().substage_ns;
        assert!(!decoded.items.is_empty());
        assert_eq!(
            refine.corners,
            4 * refiner.last_report().refined_count as u64
        );
        assert!(refine.edges > 0 && refine.sample_loads > 0);
        assert!(refine.edges + refine.fit + refine.intersect <= ns(t4, t5));
    }
}
