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
use eidos_core::{BufferPool, FrameLease};
use eidos_detectors::aruco::{
    ArucoMaskPrepConfig, CandidateQuadFinderConfig, TagTrackerConfig, TrackedFrameReport,
    TrackedTagArgs, TrackedTagConfig, TrackedTagDetector, TrackedTagOutput, TrackedTagStages,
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

const WIDTH: u32 = 1280;
const HEIGHT: u32 = 800;
const FRAMES: usize = 40;

/// Frame `index` of the stream: a textured background and up to four 4x4_50
/// markers drifting right and down, marker `k` visible on the frames of
/// `visible(k, index)`. Carries its half-size pyramid level.
fn scene(index: usize, pool: &BufferPool) -> FrameLease {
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
    frame.with_box_pyramid_in(1, 1, pool).expect("pyramid")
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

fn detector(every: u32) -> TrackedTagDetector {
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
                full_search_every: every,
                max_tracks: 8,
                // Short dormancy, so tracks of markers that leave end.
                max_missed_frames: 2,
                ..TagTrackerConfig::DEFAULT
            },
            ..TrackedTagConfig::DEFAULT
        },
    )
}

fn run(
    detector: &mut TrackedTagDetector,
    frame: &FrameLease,
    out: &mut TrackedTagOutput,
) -> TrackedFrameReport {
    let level = frame.pyramid_level(1).expect("level");
    detector
        .apply_into(TrackedTagArgs { frame, level }, out)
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
fn tracked_frames_report_what_full_search_reports_without_allocating() {
    let pool = BufferPool::lazy(0, FRAMES);
    let frames: Vec<FrameLease> = (0..FRAMES).map(|index| scene(index, &pool)).collect();
    let mut full = detector(1);
    let mut tracked = detector(8);
    let (mut full_out, mut tracked_out) =
        (TrackedTagOutput::default(), TrackedTagOutput::default());

    // Pass 1: tracked against full search, frame by frame.
    let mut tracked_frames = 0;
    let mut seen_tracked = 0;
    let (mut started, mut dropped) = (0, 0);
    let mut recovery_passes = 0;
    for (index, frame) in frames.iter().enumerate() {
        let full_report = run(&mut full, frame, &mut full_out);
        assert!(full_report.plan.full_search.is_some());
        let report = run(&mut tracked, frame, &mut tracked_out);
        let expected = signature(&full_out);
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
            // Every tracked detection is a full-search detection, bit for
            // bit; new markers may wait for the next full search.
            let got = signature(&tracked_out);
            assert!(
                got.iter().all(|item| expected.contains(item)),
                "frame {index}: {got:?} not in {expected:?}"
            );
        } else {
            assert_eq!(signature(&tracked_out), expected, "frame {index}");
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
        for frame in &frames {
            let level = frame.pyramid_level(1).expect("level");
            tracked
                .apply_into(TrackedTagArgs { frame, level }, &mut tracked_out)
                .expect("tracked detector");
        }
    });
    assert_eq!(allocations, 0, "allocations over {FRAMES} frames");
}
