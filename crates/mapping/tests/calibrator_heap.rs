//! The self-calibrator holds no frame buffers when the caller supplies the
//! detections: none at setup and none per frame (its pools are a lazy
//! fallback for its own detector). Live heap bytes counted by a wrapping
//! allocator, on this thread only.
#![allow(unsafe_code)]
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::{Mutex, MutexGuard, PoisonError};

use eidos_aruco::ArucoDictionaryKind;
use eidos_calibration::{CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel};
use eidos_core::{
    BufferSize, ColorRange, ColorSpace, FourCc, FrameEntry, FramePool, MediaFormat, Resolution,
    packed_layouts,
};
use eidos_detectors::aruco::TrackedTagOutput;
use eidos_frame::BorrowedLuma;
use eidos_mapping::{
    CalibrationConfig, CameraSetup, FrameInput, LiveMapper, MapperConfig, TagCalibrator,
};

struct Counting;

thread_local! {
    static LIVE: Cell<i64> = const { Cell::new(0) };
}

fn add(bytes: i64) {
    let _ = LIVE.try_with(|live| live.set(live.get() + bytes));
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        add(layout.size() as i64);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        add(-(layout.size() as i64));
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        add(layout.size() as i64);
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        add(new_size as i64 - layout.size() as i64);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn live() -> i64 {
    LIVE.with(Cell::get)
}

/// Held by each test while it counts, so the tests of this binary do not run
/// at once. The count is per thread, but a tag decoder's lookup tables (about
/// 387 KB) are shared between the decoders alive in the process: built and
/// counted by the first, free to a second one on another thread. A run that
/// overlaps the other test's decoder would count less than one that does not.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

fn one_at_a_time() -> MutexGuard<'static, ()> {
    ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner)
}

#[test]
#[allow(clippy::print_stderr)]
fn calibrator_with_supplied_detections_holds_no_frame_buffers() {
    let _alone = one_at_a_time();
    const W: usize = 1280;
    const H: usize = 800;
    let pixels = vec![128u8; W * H];
    let tags = TrackedTagOutput::default();
    let before = live();
    let mut calibrator = TagCalibrator::new(CalibrationConfig {
        tag_size_m: 0.1651,
        dictionary: ArucoDictionaryKind::AprilTag36h11,
        lens: None,
        width: W,
        height: H,
        prior: None,
    });
    let setup = live() - before;
    for frame in 0..8 {
        let grey = BorrowedLuma::grey(&pixels, W, H, W).expect("grey view");
        calibrator
            .observe(grey, Some(&tags), frame * 8_333_333)
            .expect("observe");
    }
    let held = live() - before;
    drop(calibrator);
    eprintln!("calibrator live heap: setup {setup} B, after 8 frames {held} B");
    // One frame is 1 MB; the pools used to make six up front (6.1 MB).
    assert!(setup < (W * H) as i64, "setup holds {setup} bytes");
    assert!(held < (W * H) as i64, "after 8 frames holds {held} bytes");
}

/// The mapper's live heap at setup and after 20 borrowed frames of
/// `width` x `height`.
#[allow(clippy::print_stderr)]
fn mapper_heap(width: usize, height: usize) -> (i64, i64) {
    let pool: FramePool<()> = FramePool::host(3, BufferSize::new(width * height, 0)).expect("pool");
    let frame_of = |k: u64| {
        let format = MediaFormat::new(
            FourCc::GREY,
            Resolution::new(width as u32, height as u32).expect("size"),
            ColorSpace::Unknown,
            ColorRange::Unknown,
        );
        let layouts = packed_layouts(FourCc::GREY, width as u32, height as u32, Some(1), None)
            .expect("layouts");
        pool.acquire(FrameEntry::new(0, k, format, layouts))
            .expect("frame")
    };
    // The caller's two frames, made before the count starts.
    let frames = [frame_of(0), frame_of(1)];
    let calibration = CameraCalibration {
        intrinsics: CameraIntrinsics {
            fx: 600.0,
            fy: 600.0,
            cx: width as f64 / 2.0,
            cy: height as f64 / 2.0,
            skew: 0.0,
        },
        distortion: DistortionCoefficients::default(),
        undistort_iters: 20,
        lens_model: LensModel::Pinhole,
    };
    let tags = TrackedTagOutput::default();
    let before = live();
    let mut mapper = LiveMapper::new(
        MapperConfig::new(0.1651, width, height),
        CameraSetup::Known(calibration),
    );
    let setup = live() - before;
    let mut buffers = 0;
    for k in 0..20usize {
        let start = live();
        let input = FrameInput::new(k as i64 * 8_333_333, &frames[k % 2]).with_tags(&tags);
        let input = match k.checked_sub(1) {
            Some(last) => input.with_previous(&frames[last % 2]),
            None => input,
        };
        mapper.process(input).expect("a valid frame");
        buffers = live() - start;
    }
    let held = live() - before;
    drop(mapper);
    eprintln!(
        "mapper live heap at {width}x{height}: setup {setup} B, after 20 frames {held} B, last tick {buffers} B"
    );
    (setup, held)
}

/// Bytes of the Lucas-Kanade pyramid the mapper's flow keeps between ticks
/// at `width` x `height`: levels 1 and up of the previous and the current
/// frame, packed (level 0, the frame itself, is read in place).
fn lk_pyramid_bytes(width: usize, height: usize) -> i64 {
    let levels = MapperConfig::new(0.1651, width, height).tracker.lk_levels as usize;
    let coarse: usize = (1..levels).map(|i| (width >> i) * (height >> i)).sum();
    2 * coarse as i64
}

/// The mapper reading borrowed frames holds no frame of its own: it reads
/// the caller's frame in place, and the caller holds the previous one. The
/// frame-sized buffers it keeps are a half-size level per tick, returned to
/// its pool, and the Lucas-Kanade pyramid of the previous and current frame
/// above full size (`lk_pyramid_bytes`: two thirds of a frame at 4 levels;
/// the mapper builds it from the first frame on, tracks or not). Its
/// setup-sized storage depends on the map's capacity, not on the frame size
/// (the same bytes at both sizes), so a held frame shows as the heap growing
/// with the frame beyond those: from 640x400 to 1280x800 a held full frame
/// would add 768,000 bytes.
#[test]
fn mapper_with_borrowed_frames_holds_no_frame_buffers() {
    let _alone = one_at_a_time();
    let (small_setup, small_held) = mapper_heap(640, 400);
    let (setup, held) = mapper_heap(1280, 800);
    const FRAME_GROWTH: i64 = 1280 * 800 - 640 * 400;
    let pyramid_growth = lk_pyramid_bytes(1280, 800) - lk_pyramid_bytes(640, 400);
    assert!(
        setup - small_setup < FRAME_GROWTH / 2,
        "setup grows {small_setup} -> {setup} bytes with the frame"
    );
    assert!(
        held - small_held - pyramid_growth < FRAME_GROWTH / 2,
        "after 20 frames the heap grows {small_held} -> {held} bytes with the frame \
         ({pyramid_growth} of them the Lucas-Kanade pyramid)"
    );
}
