//! Every depth operation makes no heap allocation per frame once its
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

use eidos_calibration::{
    CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel, RotationMatrix3,
    Se3Transform, Translation3,
};
use eidos_depth::{
    ConsistencyConfig, ConsistencyFilter, DepthMap, PlaneSweep, PlaneSweepConfig, PosedDepth,
    SgbmMode, StereoBm, StereoBmConfig, StereoSgbm, StereoSgbmConfig, SweepView,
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

/// Frames of one size with different content: a ramp with blocks that move
/// from frame to frame.
fn frames(width: usize, height: usize) -> Vec<Vec<u8>> {
    (0..5)
        .map(|f| {
            (0..width * height)
                .map(|i| {
                    let (x, y) = (i % width, i / width);
                    let block = ((x + 7 * f) / 9 + (y + 3 * f) / 7) % 3 == 0;
                    let base = ((x * 3 + y * 5 + f * 11) % 64) as u8 + 60;
                    if block { base / 3 } else { base }
                })
                .collect()
        })
        .collect()
}

fn translation(x: f64) -> Se3Transform {
    Se3Transform {
        rotation: RotationMatrix3 {
            m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        },
        translation: Translation3 { x, y: 0.0, z: 0.0 },
    }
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
fn depth_operations_do_not_allocate_per_frame() {
    let (w, h) = (96, 64);
    let frames = frames(w, h);
    let image = |f: usize| BorrowedLuma::tight_grey(&frames[f], w, h).unwrap();
    let calibration = CameraCalibration {
        intrinsics: CameraIntrinsics {
            fx: 80.0,
            fy: 80.0,
            cx: 47.5,
            cy: 31.5,
            skew: 0.0,
        },
        distortion: DistortionCoefficients {
            k1: 0.01,
            ..DistortionCoefficients::default()
        },
        undistort_iters: 10,
        lens_model: LensModel::Fisheye,
    };
    let mut sweep = PlaneSweep::new(PlaneSweepConfig {
        planes: 16,
        ..PlaneSweepConfig::default()
    });
    let mut map = DepthMap::new();
    check("plane sweep", |f| {
        let views = [
            SweepView {
                image: image((f + 1) % 5),
                reference_from_camera: translation(0.1),
                calibration: None,
            },
            SweepView {
                image: image((f + 2) % 5),
                reference_from_camera: translation(-0.1),
                calibration: None,
            },
        ];
        let reference = SweepView {
            image: image(f),
            reference_from_camera: translation(0.0),
            calibration: None,
        };
        sweep
            .compute(&calibration, reference, &views, &mut map)
            .unwrap();
    });
    let other = map.clone();
    let mut filter = ConsistencyFilter::new(ConsistencyConfig::default());
    let mut agreeing = Vec::new();
    check("consistency", |_| {
        let others = [PosedDepth {
            map: &other,
            reference_from_camera: translation(0.1),
            calibration: None,
        }];
        let mut copy_free = std::mem::take(&mut map);
        filter
            .apply(
                &calibration,
                &mut copy_free,
                translation(0.0),
                &others,
                &mut agreeing,
            )
            .unwrap();
        map = copy_free;
    });
    for mode in [SgbmMode::Sgbm, SgbmMode::Hh] {
        let mut sgbm = StereoSgbm::new(StereoSgbmConfig {
            num_disparities: 16,
            block_size: 5,
            speckle_window_size: 20,
            speckle_range: 2,
            mode,
            ..StereoSgbmConfig::default()
        });
        let mut disparity = Vec::new();
        check("sgbm", |f| {
            sgbm.compute(image(f), image((f + 1) % 5), &mut disparity)
                .unwrap();
        });
    }
    let mut bm = StereoBm::new(StereoBmConfig {
        num_disparities: 16,
        block_size: 9,
        speckle_window_size: 20,
        speckle_range: 2,
        disp12_max_diff: 1,
        ..StereoBmConfig::default()
    });
    let mut disparity = Vec::new();
    check("bm", |f| {
        bm.compute(image(f), image((f + 1) % 5), &mut disparity)
            .unwrap();
    });
}
