use super::decode_policy::MarkerFixture;
use crate::{
    ArucoDetection2d, ArucoDetections, ArucoDictionaryKind, ArucoQuad, ArucoQuads, BitGrid,
    CameraCalibration, CameraIntrinsics, CornerRefineArgs, CornerRefineQuadsArgs, CornerRefiner,
    DistortionCoefficients, LensModel, PointF, PointI, PoseArgs, RefinedCorners, RefinedPoseArgs,
    RefinedQuad, TagPoseEstimator, TagPoses, dictionary,
};
use eidos_core::FrameLease;
use eidos_test_fixtures::{FixturePattern, FixtureSize, FrameFixture};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

/// Counts allocations made by the current thread, so parallel tests do not
/// disturb each other.
struct ThreadCountingAllocator;

thread_local! {
    static THREAD_ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
}

// SAFETY: every call forwards to `System` with the caller's arguments; the
// thread-local counter is const-initialised and never allocates.
#[allow(unsafe_code)]
unsafe impl GlobalAlloc for ThreadCountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = THREAD_ALLOCATIONS.try_with(|count| count.set(count.get() + 1));
        // SAFETY: forwarded unchanged from the caller, who upholds
        // `GlobalAlloc::alloc`'s contract.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: `ptr` came from `System.alloc` with this `layout`.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let _ = THREAD_ALLOCATIONS.try_with(|count| count.set(count.get() + 1));
        // SAFETY: forwarded unchanged from the caller, who upholds
        // `GlobalAlloc::realloc`'s contract.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: ThreadCountingAllocator = ThreadCountingAllocator;

pub(super) fn thread_allocations() -> usize {
    THREAD_ALLOCATIONS.with(Cell::get)
}

/// 80x80 frame of 220 with a 30 square over pixels 20..60, so its outer
/// edges sit at 19.5 and 59.5.
fn square_frame(extent: u32, lo: usize, hi: usize, stride_padding: usize) -> FrameLease {
    let mut frame = FrameFixture::new(FixtureSize {
        width: extent,
        height: extent,
    })
    .stride_padding(stride_padding)
    .pattern(FixturePattern::Solid(220))
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if (lo..hi).contains(&y) {
                row.data()[lo..hi].fill(30);
            }
        });
    frame
}

fn quad(points: [(i32, i32); 4]) -> ArucoQuad {
    ArucoQuad {
        corners: points.map(|(x, y)| PointI { x, y }),
    }
}

fn refine_one(frame: &FrameLease, input: ArucoQuad) -> RefinedQuad {
    let mut out = RefinedCorners::default();
    CornerRefiner::default()
        .apply_quads_into(
            CornerRefineQuadsArgs {
                frame,
                quads: &ArucoQuads { items: vec![input] },
            },
            &mut out,
        )
        .expect("refine");
    assert_eq!(out.items.len(), 1);
    out.items[0]
}

fn distance(a: PointF, b: (f32, f32)) -> f32 {
    (a.x - b.0).hypot(a.y - b.1)
}

#[test]
fn refines_offset_corners_onto_square_edges() {
    let frame = square_frame(80, 20, 60, 0);
    let refined = refine_one(&frame, quad([(21, 19), (58, 21), (61, 59), (19, 60)]));
    assert!(refined.refined);
    for (corner, expected) in
        refined
            .corners
            .iter()
            .zip([(19.5, 19.5), (59.5, 19.5), (59.5, 59.5), (19.5, 59.5)])
    {
        assert!(
            distance(*corner, expected) < 0.25,
            "{corner:?} vs {expected:?}"
        );
    }
}

#[test]
fn recovers_a_corner_cut_short() {
    let frame = square_frame(160, 20, 140, 0);
    // Corner 1 cut 10 px short along the top edge.
    let refined = refine_one(&frame, quad([(20, 20), (130, 20), (139, 139), (20, 139)]));
    assert!(refined.refined);
    assert!(
        distance(refined.corners[1], (139.5, 19.5)) < 0.3,
        "{:?}",
        refined.corners[1]
    );
}

#[test]
fn flat_frame_keeps_the_input_corners() {
    let frame = FrameFixture::new(FixtureSize {
        width: 80,
        height: 80,
    })
    .pattern(FixturePattern::Solid(128))
    .build()
    .expect("frame");
    let input = quad([(20, 20), (60, 20), (60, 60), (20, 60)]);
    let refined = refine_one(&frame, input);
    assert_eq!(refined, RefinedQuad::unrefined(&input));
    assert!(!refined.refined);
}

#[test]
fn strided_frames_refine_like_tight_frames() {
    let input = quad([(21, 19), (58, 21), (61, 59), (19, 60)]);
    let tight = refine_one(&square_frame(80, 20, 60, 0), input);
    let strided = refine_one(&square_frame(80, 20, 60, 37), input);
    assert_eq!(tight, strided);
}

#[test]
fn refines_decoded_marker_corners_in_detection_order() {
    let dict = dictionary(ArucoDictionaryKind::AprilTag36h11);
    let grid = BitGrid::from_marker(dict, 5, 1).expect("grid");
    let fixture = MarkerFixture {
        cell: 10,
        quiet: 20,
        ..MarkerFixture::default()
    };
    let frame = fixture.build(&grid);
    let coarse = fixture.quad(&grid);
    // Pull every corner 2 px inwards, as a 2x-downscaled candidate does.
    let shrunk = quad([
        (coarse.corners[0].x + 2, coarse.corners[0].y + 2),
        (coarse.corners[1].x - 2, coarse.corners[1].y + 2),
        (coarse.corners[2].x - 2, coarse.corners[2].y - 2),
        (coarse.corners[3].x + 2, coarse.corners[3].y - 2),
    ]);
    let detections = ArucoDetections {
        items: vec![ArucoDetection2d {
            id: 5,
            rotation: 1,
            hamming_distance: 0,
            quad: shrunk,
        }],
    };
    let mut refiner = CornerRefiner::default();
    let mut out = RefinedCorners::default();
    refiner
        .apply_into(
            CornerRefineArgs {
                frame: &frame,
                detections: &detections,
            },
            &mut out,
        )
        .expect("refine");
    let lo = fixture.quiet as f32 - 0.5;
    let hi = (fixture.quiet + fixture.side(&grid)) as f32 - 0.5;
    for (corner, expected) in
        out.items[0]
            .corners
            .iter()
            .zip([(lo, lo), (hi, lo), (hi, hi), (lo, hi)])
    {
        assert!(
            distance(*corner, expected) < 0.25,
            "{corner:?} vs {expected:?}"
        );
    }
    let report = refiner.last_report();
    assert_eq!(report.input_count, 1);
    assert_eq!(report.refined_count, 1);
    assert_eq!(report.unrefined_count, 0);
}

#[test]
fn steady_state_refine_does_not_allocate() {
    let frame = square_frame(160, 20, 140, 9);
    let detections = ArucoDetections {
        items: vec![
            ArucoDetection2d {
                id: 1,
                rotation: 0,
                hamming_distance: 0,
                quad: quad([(21, 19), (138, 21), (141, 139), (19, 140)]),
            };
            3
        ],
    };
    let mut refiner = CornerRefiner::default();
    let mut out = RefinedCorners::default();
    let mut poses = TagPoses::default();
    let mut estimator = TagPoseEstimator::new(0.1);
    let calibration = CameraCalibration {
        intrinsics: CameraIntrinsics::new(500.0, 500.0, 80.0, 80.0),
        distortion: DistortionCoefficients::default(),
        undistort_iters: 5,
        lens_model: LensModel::Pinhole,
    };
    let mut run = |out: &mut RefinedCorners, poses: &mut TagPoses| {
        refiner
            .apply_into(
                CornerRefineArgs {
                    frame: &frame,
                    detections: &detections,
                },
                out,
            )
            .expect("refine");
        estimator
            .apply_refined_into(
                RefinedPoseArgs {
                    detections: &detections,
                    corners: out,
                    calibration: &calibration,
                },
                poses,
            )
            .expect("poses");
    };
    run(&mut out, &mut poses);
    let before = thread_allocations();
    for _ in 0..4 {
        run(&mut out, &mut poses);
    }
    assert_eq!(thread_allocations(), before);
    assert_eq!(out.items.len(), 3);
    assert_eq!(poses.items.len(), 3);
}

#[test]
fn refined_pose_matches_integer_pose_for_unrefined_corners() {
    let detections = ArucoDetections {
        items: vec![ArucoDetection2d {
            id: 7,
            rotation: 0,
            hamming_distance: 0,
            quad: quad([(10, 20), (60, 20), (60, 70), (10, 70)]),
        }],
    };
    let corners = RefinedCorners {
        items: vec![RefinedQuad::unrefined(&detections.items[0].quad)],
    };
    let calibration = CameraCalibration {
        intrinsics: CameraIntrinsics::new(100.0, 100.0, 10.0, 20.0),
        distortion: DistortionCoefficients::default(),
        undistort_iters: 5,
        lens_model: LensModel::Pinhole,
    };
    let mut estimator = TagPoseEstimator::new(1.0);
    let integer = estimator
        .apply(PoseArgs {
            detections: &detections,
            calibration: &calibration,
        })
        .expect("poses")
        .clone();
    let mut refined = TagPoses::default();
    estimator
        .apply_refined_into(
            RefinedPoseArgs {
                detections: &detections,
                corners: &corners,
                calibration: &calibration,
            },
            &mut refined,
        )
        .expect("refined poses");
    assert_eq!(integer, refined);

    let mismatched = RefinedCorners::default();
    assert!(
        estimator
            .apply_refined_into(
                RefinedPoseArgs {
                    detections: &detections,
                    corners: &mismatched,
                    calibration: &calibration,
                },
                &mut refined,
            )
            .is_err()
    );
}

#[test]
fn marker_order_undoes_the_decoded_rotation() {
    let corners = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].map(|(x, y)| PointF { x, y });
    let refined = RefinedQuad {
        corners,
        refined: true,
    };
    assert_eq!(refined.marker_order(0), corners);
    assert_eq!(
        refined.marker_order(1),
        [corners[3], corners[0], corners[1], corners[2]]
    );
    assert_eq!(
        refined.marker_order(3),
        [corners[1], corners[2], corners[3], corners[0]]
    );
}
