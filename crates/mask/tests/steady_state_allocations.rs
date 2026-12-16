//! The signed L2 distance transform and the morphological skeleton make no
//! heap allocation per frame once their scratch masks exist, for a grey
//! source as for an R8 one: the scratch masks are R8, and comparing their
//! whole format with the source's used to reallocate them on every call.
//!
//! A counting global allocator tallies allocation calls made on the test's
//! own thread (other test threads are not counted).
#![allow(unsafe_code)]

use eidos_core::{FourCc, MaskFrame};
use eidos_mask::{
    DistanceMetric, DistanceTransform, DistanceTransformArgs, MorphologyArgs, Skeletonize,
};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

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

const WIDTH: u32 = 96;
const HEIGHT: u32 = 64;

/// A mask of `fourcc` with blocks that move from frame to frame.
fn mask(fourcc: FourCc, frame: usize) -> MaskFrame {
    let (width, height) = (WIDTH as usize, HEIGHT as usize);
    let bytes: Vec<u8> = (0..width * height)
        .map(|i| {
            let (x, y) = (i % width, i / width);
            let block = !((x + 5 * frame) / 11 + (y + 3 * frame) / 9).is_multiple_of(3);
            if block { 255 } else { 0 }
        })
        .collect();
    let frame = eidos_frame::from_bytes(fourcc, WIDTH, HEIGHT, &bytes).expect("mask frame");
    MaskFrame::try_from_frame(frame).expect("mask")
}

/// Runs `run` on frames 0 and 1 to warm up, then checks frames 2 to 4
/// allocate nothing.
fn check(name: &str, mut run: impl FnMut(usize)) {
    run(0);
    run(1);
    for f in 2..5 {
        assert_eq!(allocations_during(|| run(f)), 0, "{name}, frame {f}");
    }
}

#[test]
fn signed_distance_and_skeleton_do_not_allocate_per_frame() {
    for fourcc in [FourCc::GREY, FourCc::R8] {
        let sources: Vec<MaskFrame> = (0..5).map(|f| mask(fourcc, f)).collect();
        let mut dst = mask(fourcc, 0);
        let mut distance = DistanceTransform::new();
        check(&format!("signed L2 distance, {fourcc:?}"), |f| {
            distance
                .apply_metric(
                    DistanceMetric::SignedL2Bias128,
                    DistanceTransformArgs {
                        src: &sources[f],
                        dst: &mut dst,
                    },
                )
                .expect("signed distance");
        });
        let mut skeleton = Skeletonize::new();
        check(&format!("skeletonize, {fourcc:?}"), |f| {
            skeleton
                .apply(MorphologyArgs {
                    src: &sources[f],
                    dst: &mut dst,
                })
                .expect("skeletonize");
        });
    }
}
