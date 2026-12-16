//! Every feature operation makes no heap allocation per frame once its
//! buffers and the caller's outputs have grown to the frame size.
//!
//! A counting global allocator tallies allocation calls made on the test's
//! own thread (other test threads are not counted). Each operation runs on
//! two frames to warm up, then on further frames with the count checked to
//! stay zero.
#![allow(unsafe_code)]

use eidos_frame::BorrowedLuma;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use eidos_features::{
    BinaryDescriptors, Brief, BriefConfig, BruteForceMatcher, CornerSubPix, CornerSubPixConfig,
    FastConfig, FastDetector, FloatDescriptors, GoodFeatures, GoodFeaturesConfig, KeyPoint,
    KnnMatches, Orb, OrbConfig, ratio_test,
};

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

/// Frames of one size with different content: blocks and a moving disk
/// over a ramp, so every frame has corners in other places.
fn frames(width: usize, height: usize) -> Vec<Vec<u8>> {
    (0..5)
        .map(|f| {
            (0..width * height)
                .map(|i| {
                    let (x, y) = (i % width, i / width);
                    let block = ((x + 7 * f) / 23 + (y + 3 * f) / 17) % 3 == 0;
                    let (dx, dy) = (x as i64 - 90 - 9 * f as i64, y as i64 - 70);
                    let disk = dx * dx + dy * dy < 900;
                    let base = ((x * 3 + y * 5 + f * 11) % 64) as u8 + 60;
                    if disk {
                        230
                    } else if block {
                        base / 3
                    } else {
                        base
                    }
                })
                .collect()
        })
        .collect()
}

fn check(name: &str, mut run: impl FnMut(&BorrowedLuma<'_>)) {
    let (w, h) = (320, 240);
    let frames = frames(w, h);
    let images: Vec<BorrowedLuma<'_>> = frames
        .iter()
        .map(|f| BorrowedLuma::tight_grey(f, w, h).unwrap())
        .collect();
    // Warm up on every frame, so each output has seen its largest size.
    for image in &images {
        run(image);
    }
    for image in &images {
        assert_eq!(allocations_during(|| run(image)), 0, "{name} allocated");
    }
}

#[test]
fn feature_operations_do_not_allocate_per_frame() {
    let mut fast = FastDetector::new(FastConfig::default());
    let mut corners = Vec::new();
    check("fast", |image| {
        fast.detect(image.as_borrowed(), &mut corners).unwrap()
    });

    let mut gftt = GoodFeatures::new(GoodFeaturesConfig {
        max_corners: 200,
        min_distance: 6.0,
        ..GoodFeaturesConfig::default()
    });
    let mut subpix = CornerSubPix::new(CornerSubPixConfig::default());
    check("good features + subpix", |image| {
        gftt.detect(image.as_borrowed(), &mut corners).unwrap();
        subpix.refine(image.as_borrowed(), &mut corners).unwrap();
    });

    let mut orb = Orb::new(OrbConfig::default());
    let (mut keypoints, mut descriptors) = (Vec::new(), BinaryDescriptors::default());
    check("orb", |image| {
        orb.detect_and_compute(image.as_borrowed(), &mut keypoints, &mut descriptors)
            .unwrap()
    });

    let mut given: Vec<KeyPoint> = Vec::new();
    check("orb compute", |image| {
        given.clear();
        given.extend((0..60).map(|i| {
            let mut k = KeyPoint::new(60.0 + 3.0 * i as f32, 100.0, 31.0);
            k.angle = 6.0 * i as f32;
            k.octave = i % 3;
            k
        }));
        orb.compute(image.as_borrowed(), &mut given, &mut descriptors)
            .unwrap();
    });

    let mut brief = Brief::new(BriefConfig::default());
    check("brief", |image| {
        fast.detect(image.as_borrowed(), &mut keypoints).unwrap();
        brief
            .compute(image.as_borrowed(), &mut keypoints, &mut descriptors)
            .unwrap();
    });

    let (mut query, mut train) = (BinaryDescriptors::default(), BinaryDescriptors::default());
    let mut matcher = BruteForceMatcher::new(true);
    let (mut matches, mut knn, mut good) = (Vec::new(), KnnMatches::default(), Vec::new());
    let mut previous: Option<Vec<u8>> = None;
    check("hamming matching", |image| {
        orb.detect_and_compute(image.as_borrowed(), &mut keypoints, &mut query)
            .unwrap();
        if previous.is_none() {
            previous = Some(image.data().to_vec());
        }
        let prev = previous.as_ref().unwrap();
        let prev_image = BorrowedLuma::tight_grey(prev, image.width(), image.height()).unwrap();
        orb.detect_and_compute(prev_image, &mut given, &mut train)
            .unwrap();
        matcher.match_hamming(&query, &train, &mut matches).unwrap();
        matcher
            .knn_match_hamming(&query, &train, 2, &mut knn)
            .unwrap();
        ratio_test(&knn, 0.8, &mut good);
    });

    let values: Vec<f32> = (0..64 * 40)
        .map(|i| ((i * 37) % 101) as f32 / 7.0)
        .collect();
    let floats = FloatDescriptors::from_values(64, values).unwrap();
    check("l2 matching", |_| {
        matcher.match_l2(&floats, &floats, &mut matches).unwrap();
        matcher.knn_match_l2(&floats, &floats, 3, &mut knn).unwrap();
    });
}
