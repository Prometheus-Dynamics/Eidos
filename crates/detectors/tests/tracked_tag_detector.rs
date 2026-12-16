//! `TrackedTagDetector` on a synthetic stream of moving markers that appear
//! and disappear: tracked frames report exactly what full search reports,
//! and once warmed up no frame allocates, with tracks starting and ending.
//!
//! A counting global allocator tallies allocation calls made on the test's
//! own thread (other test threads are not counted).
#![allow(unsafe_code)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use eidos_aruco::{
    ArucoDictionaryKind, BitGrid, CornerRefiner, MarkerValidationConfig, MarkerValidator,
    QuadDecodePolicy, QuadDetectionDecoder, SUBPIXEL_QUAD_EDGE_OFFSET, dictionary,
};
use eidos_core::FrameLease;
use eidos_core::prelude::*;
use eidos_detectors::aruco::{
    ArucoMaskPrepConfig, CandidateQuadFinderConfig, TagTrackerConfig, TrackRoi, TrackWindowSearch,
    TrackedFrameReport, TrackedTagArgs, TrackedTagConfig, TrackedTagDetector, TrackedTagOutput,
    TrackedTagStages,
};
use eidos_frame::pyramid::box_downscale_luma;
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

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 800;
const FRAMES: usize = 40;

/// Frame `index` of the stream: a textured background and up to four 4x4_50
/// markers drifting right and down, marker `k` visible on the frames of
/// `visible(k, index)`, and its half-size pyramid level.
fn scene(index: usize) -> (FrameLease, FrameLease) {
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    let cell = 12usize;
    let markers: Vec<(BitGrid, usize, usize)> = (0..4)
        .filter(|&k| visible(k, index))
        .map(|k| {
            let grid = BitGrid::from_marker(dict, k as u32 * 7 + 3, 0).expect("marker grid");
            let x = 60 + k * 280 + index * 3;
            let y = 120 + (k % 2) * 300 + index * 2;
            (grid, x, y)
        })
        .collect();
    let mut frame = FrameFixture::new(FixtureSize {
        width: WIDTH,
        height: HEIGHT,
    })
    .pattern(FixturePattern::Solid(180))
    .build()
    .expect("frame");
    let mut state = 0x9e37_79b9_7f4a_7c15u64 ^ index as u64;
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data()[..WIDTH as usize].iter_mut().enumerate() {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                let noise = (state >> 59) as u8;
                let blob = (x / 11 + y / 9) % 7 == 0 && (x % 11) < 4 && (y % 9) < 3;
                *value = if blob { 50 + noise } else { 170 + noise };
                for (grid, left, top) in &markers {
                    // A white quiet zone of one cell around the marker.
                    let (Some(dx), Some(dy)) =
                        ((x + cell).checked_sub(*left), (y + cell).checked_sub(*top))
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
                    let white = !border && grid.bit(cx - 1, cy - 1);
                    *value = if white { 240 } else { 15 };
                }
            }
        });
    let level = box_downscale_luma(&frame, 1).expect("pyramid");
    (frame, level)
}

/// Marker `k` comes and goes: 0 always, 1 on frames 0-14 and 25-39, 2 from
/// frame 6 on, 3 on frames 10-29.
fn visible(k: usize, index: usize) -> bool {
    match k {
        0 => true,
        1 => !(15..25).contains(&index),
        2 => index >= 6,
        _ => (10..30).contains(&index),
    }
}

/// A tracked detector: full search at the mask `mask_offset`, the windows at
/// `window_offset`, with or without the full-search window pass.
fn detector_with(
    every: u32,
    mask_offset: i16,
    window_offset: i16,
    full_window_pass: bool,
) -> TrackedTagDetector {
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    let mut policy = QuadDecodePolicy::ADAPTIVE;
    policy.validation = None;
    let mut mask = ArucoMaskPrepConfig::default();
    mask.adaptive.offset = mask_offset;
    TrackedTagDetector::new(
        TrackedTagStages {
            mask,
            quads: CandidateQuadFinderConfig::default(),
            decoder: QuadDetectionDecoder::new_with_policy(dict, dict.max_correction_bits, policy),
            validator: MarkerValidator::new(dict, MarkerValidationConfig::DEFAULT),
            refiner: CornerRefiner::default(),
            edge_offset: SUBPIXEL_QUAD_EDGE_OFFSET,
        },
        TrackedTagConfig {
            tracking: TagTrackerConfig {
                full_search_every: every,
                max_tracks: 8,
                // Short dormancy, so tracks of markers that leave end.
                max_missed_frames: 2,
                ..TagTrackerConfig::DEFAULT
            },
            window_threshold_offset: window_offset,
            full_window_pass,
            ..TrackedTagConfig::DEFAULT
        },
    )
}

/// The default tracked detector: mask offset 7, windows at 3, with the
/// full-search window pass.
fn detector(every: u32) -> TrackedTagDetector {
    detector_with(every, 7, 3, true)
}

fn run(
    detector: &mut TrackedTagDetector,
    frame: &FrameLease,
    level: &FrameLease,
    out: &mut TrackedTagOutput,
) -> TrackedFrameReport {
    detector
        .apply_into(
            TrackedTagArgs {
                frame: frame.into(),
                level: level.into(),
            },
            out,
        )
        .expect("tracked detector")
}

/// `(id, refined corners as bits)`, sorted.
fn signature(out: &TrackedTagOutput) -> Vec<(u32, [[u32; 2]; 4])> {
    let mut items: Vec<_> = out
        .validated
        .kept
        .items
        .iter()
        .zip(&out.refined.items)
        .map(|(d, r)| (d.id, r.corners.map(|p| [p.x.to_bits(), p.y.to_bits()])))
        .collect();
    items.sort();
    items
}

#[test]
fn still_frame_builds_its_levels_for_the_same_detections_without_allocating() {
    let mut whole = detector(1);
    let mut strips = detector(1);
    let (mut a, mut b) = (TrackedTagOutput::default(), TrackedTagOutput::default());
    let mut found = 0;
    for index in 0..6 {
        let (frame, level) = scene(index);
        let args = TrackedTagArgs {
            frame: (&frame).into(),
            level: (&level).into(),
        };
        let report_a = whole.apply_still_into(args, &mut a).expect("whole");
        let report_b = strips
            .apply_still_frame_into(&frame, &mut b)
            .expect("strips");
        assert_eq!(a, b, "image {index}");
        assert_eq!(
            report_a.level_pixels, report_b.level_pixels,
            "image {index}"
        );
        assert_eq!(
            report_a.coarse_pixels, report_b.coarse_pixels,
            "image {index}"
        );
        found += b.validated.kept.items.len();
    }
    assert!(found > 0, "the scenes hold tags");
    let (frame, _) = scene(0);
    strips.apply_still_frame_into(&frame, &mut b).expect("warm");
    let allocations = allocations_during(|| {
        strips
            .apply_still_frame_into(&frame, &mut b)
            .expect("strips");
    });
    assert_eq!(allocations, 0, "a warm still allocates nothing");
}

#[test]
fn frame_without_level_builds_it_where_read_for_the_same_frames_without_allocating() {
    // A stream through `apply_frame_into` (half level built where the
    // passes read it; debug builds fill the rest of the reused buffer with
    // a poison value first) against the same stream with a whole level.
    let frames: Vec<(FrameLease, FrameLease)> = (0..FRAMES).map(scene).collect();
    for every in [1, 8] {
        let mut whole = detector(every);
        let mut lazy = detector(every);
        let (mut a, mut b) = (TrackedTagOutput::default(), TrackedTagOutput::default());
        let mut found = 0;
        let mut tracked = 0;
        for (index, (frame, level)) in frames.iter().enumerate() {
            let report_a = run(&mut whole, frame, level, &mut a);
            let report_b = lazy.apply_frame_into(frame, &mut b).expect("lazy level");
            assert_eq!(a, b, "every {every} frame {index}");
            assert_eq!(report_a, report_b, "every {every} frame {index}");
            found += b.validated.kept.items.len();
            tracked += usize::from(report_b.tracked_pass);
        }
        assert!(found > 0, "the scenes hold tags");
        assert_eq!(tracked > 0, every > 1, "tracked frames ran");
    }
    let mut lazy = detector(8);
    let mut out = TrackedTagOutput::default();
    for (frame, _) in &frames {
        lazy.apply_frame_into(frame, &mut out).expect("warm");
    }
    lazy.reset();
    let allocations = allocations_during(|| {
        for (frame, _) in &frames {
            lazy.apply_frame_into(frame, &mut out).expect("lazy level");
        }
    });
    assert_eq!(allocations, 0, "allocations over {FRAMES} frames");
}

#[test]
fn tracked_frames_report_what_full_search_reports_without_allocating() {
    // The scalar lane's evidence for detectors.tracked_window_masks.
    let check = || {
        let frames: Vec<(FrameLease, FrameLease)> = (0..FRAMES).map(scene).collect();
        // Full search at the mask offset, and at the window offset.
        let mut full = detector_with(1, 7, 3, false);
        let mut full_window = detector_with(1, 3, 3, false);
        let mut tracked = detector(8);
        // The coarse pass's own detections, which tracked frames also report.
        let mut coarse = detector(8);
        let (mut full_out, mut tracked_out, mut window_out, mut coarse_out) = (
            TrackedTagOutput::default(),
            TrackedTagOutput::default(),
            TrackedTagOutput::default(),
            TrackedTagOutput::default(),
        );

        // Pass 1: tracked against full search, frame by frame.
        let mut tracked_frames = 0;
        let mut seen_tracked = 0;
        let (mut started, mut dropped) = (0, 0);
        let mut recovery_passes = 0;
        for (index, (frame, level)) in frames.iter().enumerate() {
            let full_report = run(&mut full, frame, level, &mut full_out);
            assert!(full_report.plan.full_search.is_some());
            run(&mut full_window, frame, level, &mut window_out);
            let report = run(&mut tracked, frame, level, &mut tracked_out);
            let expected = signature(&full_out);
            let expected_window = signature(&window_out);
            let visible_count = (0..4).filter(|&k| visible(k, index)).count();
            assert_eq!(expected.len(), visible_count, "frame {index}: scene");
            if report.plan.full_search.is_none() {
                tracked_frames += 1;
                assert!(report.rois > 0, "frame {index}");
                // Windows only: less than the level, also with a recovery pass
                // and the dormant windows of markers that left.
                assert!(report.level_pixels < u64::from(WIDTH * HEIGHT / 4));
                recovery_passes += usize::from(report.recovery_pass);
                seen_tracked += tracked_out.validated.kept.items.len();
                // Every tracked detection is a full search's at the window
                // offset, or the coarse pass's, bit for bit; new markers may wait
                // for the next full search.
                coarse
                    .coarse_detections_into(
                        TrackedTagArgs {
                            frame: frame.into(),
                            level: level.into(),
                        },
                        &mut coarse_out,
                    )
                    .expect("coarse pass");
                let expected_coarse = signature(&coarse_out);
                // A coarse quad over a tag the frame holds is not decoded.
                let known = coarse_out.refined.items.clone();
                coarse
                    .coarse_new_detections_into(
                        TrackedTagArgs {
                            frame: frame.into(),
                            level: level.into(),
                        },
                        &known,
                        None,
                        &mut coarse_out,
                    )
                    .expect("coarse pass beside known quads");
                assert!(
                    coarse_out.validated.kept.items.is_empty(),
                    "frame {index}: a coarse quad over a known tag was decoded"
                );
                let got = signature(&tracked_out);
                assert!(
                    got.iter().all(
                        |item| expected_window.contains(item) || expected_coarse.contains(item)
                    ),
                    "frame {index}: {got:?} not in {expected_window:?} or {expected_coarse:?}"
                );
            } else {
                // A full search keeps every full-search detection; the window
                // pass adds only detections of the window offset's full search.
                let got = signature(&tracked_out);
                assert!(
                    expected.iter().all(|item| got.contains(item)),
                    "frame {index}: {expected:?} not in {got:?}"
                );
                assert!(
                    got.iter()
                        .all(|item| expected.contains(item) || expected_window.contains(item)),
                    "frame {index}: {got:?} is neither full search's"
                );
            }
            started += report.update.started;
            dropped += report.update.dropped;
        }
        assert!(tracked_frames > FRAMES / 2, "{tracked_frames}");
        assert!(seen_tracked > tracked_frames, "{seen_tracked}");
        assert!(started >= 4 && dropped >= 2, "{started} {dropped}");
        // Markers that leave are searched for in widened windows first.
        assert!(recovery_passes > 0, "{recovery_passes}");

        // Pass 2, warmed up: the same stream again, tracks starting and ending,
        // tracked and full frames, without one allocation.
        tracked.reset();
        let allocations = allocations_during(|| {
            for (frame, level) in &frames {
                tracked
                    .apply_into(
                        TrackedTagArgs {
                            frame: frame.into(),
                            level: level.into(),
                        },
                        &mut tracked_out,
                    )
                    .expect("tracked detector");
            }
        });
        assert_eq!(allocations, 0, "allocations over {FRAMES} frames");
    };
    let recorded = std::env::var_os("ACCEL_SCALAR_LANE").is_some()
        && ["eidos.detectors.tracked_window_masks"].iter().all(|op| {
            daedalus_accel::conform(op, daedalus_accel::Backend::Scalar, || {
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(&check)).is_ok()
            })
        });
    if !recorded {
        check();
    }
}

/// FNV-1a digest of the window search's output on the stream: for every
/// fourth frame, windows around the visible markers (and one empty
/// window), with the window mask and with the full search's mask, the
/// pixels searched and every kept quad's integer corners in order.
fn window_masks_digest() -> u64 {
    let mut window_mask = ArucoMaskPrepConfig::default();
    window_mask.adaptive.offset = TrackedTagConfig::DEFAULT.window_threshold_offset;
    let mut search = TrackWindowSearch::new(
        ArucoMaskPrepConfig::default(),
        window_mask,
        CandidateQuadFinderConfig::default(),
        8,
    );
    let mut quads = eidos_aruco::ArucoQuads::default();
    let mut found = 0usize;
    let mut digest = 0xcbf2_9ce4_8422_2325u64;
    let mut eat = |value: u64| {
        for byte in value.to_le_bytes() {
            digest = (digest ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
        }
    };
    for index in (0..FRAMES).step_by(4) {
        let (_frame, level) = scene(index);
        let level = &level;
        let mut windows: Vec<TrackRoi> = (0..4)
            .filter(|&k| visible(k, index))
            .map(|k| {
                let x = (60 + k * 280 + index * 3) as f32;
                let y = (120 + (k % 2) * 300 + index * 2) as f32;
                TrackRoi {
                    x0: x - 20.0,
                    y0: y - 20.0,
                    x1: x + 100.0,
                    y1: y + 100.0,
                    track: k,
                }
            })
            .collect();
        windows.push(TrackRoi {
            x0: 1000.0,
            y0: 600.0,
            x1: 1100.0,
            y1: 700.0,
            track: 7,
        });
        for full_mask in [false, true] {
            let pixels = search
                .apply_windows_mask_into(
                    level.into(),
                    &windows,
                    (WIDTH, HEIGHT),
                    full_mask,
                    &mut quads,
                )
                .expect("window search");
            eat(pixels);
            eat(quads.items.len() as u64);
            found += quads.items.len();
            for quad in &quads.items {
                for corner in quad.corners {
                    eat(u64::from(corner.x as u32) << 32 | u64::from(corner.y as u32));
                }
            }
        }
    }
    assert!(found >= 20, "the windows hold the markers: {found} quads");
    digest
}

/// The digest the scalar build gives (x86_64, no backend feature).
const WINDOW_MASKS_DIGEST: u64 = 0xa380_ab69_9688_e9e5;

/// The window search (the adaptive mean masks and the run quad tracer
/// over each window) gives the scalar build's output, bit for bit, on
/// whatever backend this build runs: the scalar lane records it for the
/// scalar backend, an rvv build with V for RVV, a neon build for NEON.
#[test]
fn window_masks_match_the_scalar_build() {
    let check = || {
        assert_eq!(
            window_masks_digest(),
            WINDOW_MASKS_DIGEST,
            "{:#x}",
            window_masks_digest()
        )
    };
    let backend = if std::env::var_os("ACCEL_SCALAR_LANE").is_some() {
        Some(daedalus_accel::Backend::Scalar)
    } else if cfg!(all(feature = "rvv", target_arch = "riscv64")) && rvv_available() {
        Some(daedalus_accel::Backend::Rvv)
    } else if cfg!(all(feature = "neon", target_arch = "aarch64")) {
        Some(daedalus_accel::Backend::Neon64)
    } else {
        None
    };
    // eidos-accel-conform records a NEON64 check under the in-order core
    // class in the a53/a55 lanes (`neon64[inorder]`).
    match backend {
        Some(backend) => {
            eidos_accel_conform::conform("eidos.detectors.tracked_window_masks", backend, check)
        }
        None => check(),
    }
}

fn rvv_available() -> bool {
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    {
        eidos_frame::rvv::available()
    }
    #[cfg(not(all(feature = "rvv", target_arch = "riscv64")))]
    {
        false
    }
}
