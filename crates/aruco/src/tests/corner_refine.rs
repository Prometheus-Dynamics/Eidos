use super::decode_policy::MarkerFixture;
use crate::{
    ArucoDetection2d, ArucoDetections, ArucoDictionaryKind, ArucoQuad, ArucoQuads, BitGrid,
    CameraCalibration, CameraIntrinsics, CornerRefineArgs, CornerRefineQuadsArgs, CornerRefiner,
    DistortionCoefficients, LensModel, PointF, PointI, PoseArgs, RefinedCorners, RefinedPoseArgs,
    RefinedQuad, TagPoseEstimator, TagPoses, dictionary,
};
use eidos_core::{FrameLease, FrameLeaseCompat as _};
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
                frame: frame.into(),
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

/// 64x64 frame of a dark 20 px square rotated by 20 degrees about
/// (32.3, 31.7), area-sampled 8x8 per pixel, plus uniform +-6 grey noise
/// from `seed`; returns it with the square's corners.
fn small_tilted_square(seed: u32) -> (FrameLease, [(f32, f32); 4]) {
    let (cx, cy, half) = (32.3f32, 31.7f32, 10.0f32);
    let (sin, cos) = 20f32.to_radians().sin_cos();
    let corners = [(-half, -half), (half, -half), (half, half), (-half, half)]
        .map(|(u, v)| (cx + u * cos - v * sin, cy + u * sin + v * cos));
    let mut frame = FrameFixture::new(FixtureSize {
        width: 64,
        height: 64,
    })
    .pattern(FixturePattern::Solid(0))
    .build()
    .expect("frame");
    let mut seed = seed.wrapping_mul(0x9e37_79b9) ^ 0x2545_f491;
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data().iter_mut().enumerate() {
                let mut inside = 0u32;
                for sy in 0..8 {
                    for sx in 0..8 {
                        let px = x as f32 - 0.5 + (sx as f32 + 0.5) / 8.0 - cx;
                        let py = y as f32 - 0.5 + (sy as f32 + 0.5) / 8.0 - cy;
                        let (u, v) = (px * cos + py * sin, -px * sin + py * cos);
                        inside += u32::from(u.abs() < half && v.abs() < half);
                    }
                }
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let noise = (seed >> 24) as f32 / 255.0 * 12.0 - 6.0;
                *value = (200.0 - 160.0 * inside as f32 / 64.0 + noise).round() as u8;
            }
        });
    (frame, corners)
}

#[test]
fn small_tilted_square_corners_are_accurate_and_steady_under_noise() {
    crate::accel::conform_scalar(&["eidos.aruco.aruco_corner_refine"], || {
        // Sixteen noisy frames of one scene: every corner within a tenth of a
        // pixel, and the rms spread around each corner's mean (the jitter a
        // static tag shows) under 0.03 px.
        let mut sum = [(0.0f32, 0.0f32); 4];
        let mut runs = Vec::new();
        for seed in 0..16 {
            let (frame, truth) = small_tilted_square(seed);
            let input = quad(truth.map(|(x, y)| (x.round() as i32, y.round() as i32)));
            let refined = refine_one(&frame, input);
            assert!(refined.refined);
            for (k, (corner, expected)) in refined.corners.iter().zip(truth).enumerate() {
                assert!(
                    distance(*corner, expected) < 0.1,
                    "seed {seed}: {corner:?} vs {expected:?}"
                );
                sum[k].0 += corner.x;
                sum[k].1 += corner.y;
            }
            runs.push(refined.corners);
        }
        let count = runs.len() as f32;
        let mean = sum.map(|(x, y)| (x / count, y / count));
        let mut squares = 0.0f32;
        for corners in &runs {
            for (corner, centre) in corners.iter().zip(mean) {
                squares += distance(*corner, centre).powi(2);
            }
        }
        let jitter = (squares / (4.0 * count)).sqrt();
        assert!(jitter < 0.03, "jitter {jitter}");
    });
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
                frame: (&frame).into(),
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
                    frame: (&frame).into(),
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
fn steady_state_multiband_mask_decode_and_refine_do_not_allocate() {
    struct SyncMultiBandExecutor(&'static [u32]);
    impl eidos_core::BandExecutor for SyncMultiBandExecutor {
        fn worker_count(&self) -> usize {
            self.0.len()
        }
        fn run_bands<F>(&self, total_rows: usize, f: F)
        where
            F: Fn(usize, core::ops::Range<usize>) + Sync,
        {
            eidos_core::for_each_weighted_band(total_rows, self.0, f);
        }
        fn run_bands_mut<F>(&self, total_rows: usize, dst_stride: usize, dst: &mut [u8], f: F)
        where
            F: Fn(usize, core::ops::Range<usize>, &mut [u8]) + Sync,
        {
            eidos_core::for_each_weighted_band_mut(total_rows, dst_stride, dst, self.0, f);
        }
    }

    let exec = SyncMultiBandExecutor(&[3, 2, 1]);
    let frame = square_frame(160, 20, 140, 9);
    let mut mask_prep = crate::ArucoMaskPrep::new(crate::ArucoMaskPrepConfig::default());
    let mut runs = crate::CompactRunImage::default();
    let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
    let mut decoder = crate::QuadDetectionDecoder::new(dict, dict.max_correction_bits);
    let mut decoded = ArucoDetections::default();
    let mut refiner = CornerRefiner::default();
    let mut refined = RefinedCorners::default();
    let quads = ArucoQuads {
        items: vec![
            quad([(21, 19), (138, 21), (141, 139), (19, 140)]),
            quad([(20, 20), (140, 20), (140, 140), (20, 140)]),
            quad([(19, 21), (141, 19), (139, 141), (21, 139)]),
        ],
    };

    // Warm up persistent worker pools and outputs.
    mask_prep
        .apply_runs_with_executor(&frame, &mut runs, &exec)
        .expect("warmup runs");
    decoder
        .apply_into_with_executor(
            crate::DecodeQuadsArgs {
                frame: (&frame).into(),
                quads: &quads,
            },
            &mut decoded,
            &exec,
        )
        .expect("warmup decode");
    refiner
        .apply_quads_into_with_executor(
            CornerRefineQuadsArgs {
                frame: (&frame).into(),
                quads: &quads,
            },
            &mut refined,
            &exec,
        )
        .expect("warmup refine");

    let before = thread_allocations();
    for _ in 0..4 {
        mask_prep
            .apply_runs_with_executor(&frame, &mut runs, &exec)
            .expect("runs");
        decoder
            .apply_into_with_executor(
                crate::DecodeQuadsArgs {
                    frame: (&frame).into(),
                    quads: &quads,
                },
                &mut decoded,
                &exec,
            )
            .expect("decode");
        refiner
            .apply_quads_into_with_executor(
                CornerRefineQuadsArgs {
                    frame: (&frame).into(),
                    quads: &quads,
                },
                &mut refined,
                &exec,
            )
            .expect("refine");
    }
    assert_eq!(
        thread_allocations(),
        before,
        "steady-state multi-band mask/decode/refine must not allocate"
    );
    assert_eq!(refined.items.len(), 3);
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
