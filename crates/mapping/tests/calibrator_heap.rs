//! The self-calibrator holds no frame buffers when the caller supplies the
//! detections: none at setup and none per frame (its pools are a lazy
//! fallback for its own detector). Live heap bytes counted by a wrapping
//! allocator, on this thread only.
#![allow(unsafe_code)]
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use eidos_aruco::ArucoDictionaryKind;
use eidos_calibration::{CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel};
use eidos_core::{BufferPool, ColorSpace, FourCc, FrameLease, FrameMeta, MediaFormat, Resolution};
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

#[test]
#[allow(clippy::print_stderr)]
fn calibrator_with_supplied_detections_holds_no_frame_buffers() {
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

/// The mapper reading borrowed frames holds no frame of its own: its only
/// frame-sized buffers are a half-size level per tick, returned to its pool.
#[test]
#[allow(clippy::print_stderr)]
fn mapper_with_borrowed_frames_holds_no_frame_buffers() {
    const W: usize = 1280;
    const H: usize = 800;
    let pool = BufferPool::lazy(W * H, 3);
    let frame_of = |k: u64| {
        let buffer = pool.lease_sized(W * H);
        let format = MediaFormat::new(
            FourCc::GREY,
            Resolution::new(W as u32, H as u32).expect("size"),
            ColorSpace::Unknown,
        );
        FrameLease::single_plane(FrameMeta::new(format, k), buffer, W * H, W)
    };
    // The caller's two frames, made before the count starts.
    let frames = [frame_of(0), frame_of(1)];
    let calibration = CameraCalibration {
        intrinsics: CameraIntrinsics {
            fx: 600.0,
            fy: 600.0,
            cx: 640.0,
            cy: 400.0,
            skew: 0.0,
        },
        distortion: DistortionCoefficients::default(),
        undistort_iters: 20,
        lens_model: LensModel::Pinhole,
    };
    let tags = TrackedTagOutput::default();
    let before = live();
    let mut mapper = LiveMapper::new(
        MapperConfig::new(0.1651, W, H),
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
    eprintln!("mapper live heap: setup {setup} B, after 20 frames {held} B, last tick {buffers} B");
    assert!(setup < (W * H) as i64, "setup holds {setup} bytes");
    assert!(held < (W * H) as i64, "after 20 frames holds {held} bytes");
}
