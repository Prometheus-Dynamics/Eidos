//! The pose stages make no heap allocation per frame once warmed up, and
//! recover synthetic fisheye poses through the detection types.
//!
//! A counting global allocator tallies allocation calls made on the test's
//! own thread (other test threads are not counted). Each stage runs on a
//! few frames to warm up, then again with the count checked to stay zero.
#![allow(unsafe_code)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use eidos_aruco::{
    ArucoDetection2d, ArucoDetections, ArucoQuad, CalibrationStatus, CameraCalibration,
    CameraExtrinsics, CameraIntrinsics, DistortionCoefficients, KnownTag, KnownTagPoses, LensModel,
    MultiTagPose, MultiTagPoseArgs, MultiTagPoseConfig, MultiTagPoseEstimator, PointF, PointI,
    RefinedCorners, RefinedPoseArgs, RefinedQuad, TagCornersArgs, TagPoseEstimator,
    TagPoseSolutions, TagPoses,
};
use eidos_calibration::{
    RodriguesVector, RotationMatrix3, Se3Transform, Translation3, project_camera_point_checked,
    rodrigues_to_matrix, rotation_angle_between, se3_compose, se3_inverse, square_object_corners,
    transform_point,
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

const SIDE: f64 = 0.165;

fn fisheye() -> CameraCalibration {
    CameraCalibration {
        intrinsics: CameraIntrinsics::new(430.0, 431.0, 641.5, 398.25),
        distortion: DistortionCoefficients {
            k1: -0.035,
            k2: 0.006,
            k3: -0.0021,
            k4: 0.0003,
            ..DistortionCoefficients::default()
        },
        undistort_iters: 5,
        lens_model: LensModel::Fisheye,
    }
}

fn rotation(axis: [f64; 3], angle: f64) -> RotationMatrix3 {
    let n = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    rodrigues_to_matrix(RodriguesVector {
        x: axis[0] / n * angle,
        y: axis[1] / n * angle,
        z: axis[2] / n * angle,
    })
}

/// Four tags on a wall 3 m in front of the reference origin (the reference is the
/// camera frame of a camera at the origin looking along +z).
fn wall_tags() -> KnownTagPoses {
    let tag = |id: u32, x: f64, y: f64| KnownTag {
        id,
        side: SIDE,
        reference_from_tag: Se3Transform {
            rotation: rotation([0.0, 1.0, 0.0], 0.2 * x),
            translation: Translation3 { x, y, z: 3.0 },
        },
        placement: None,
    };
    KnownTagPoses::new(vec![
        tag(0, -1.2, -0.3),
        tag(1, -0.4, 0.4),
        tag(2, 0.5, -0.2),
        tag(3, 1.3, 0.3),
    ])
}

/// One synthetic frame: the camera moved by `step`, every known tag
/// rendered as a detection with float corners.
fn frame(
    known: &KnownTagPoses,
    calibration: &CameraCalibration,
    step: usize,
) -> (Se3Transform, ArucoDetections, RefinedCorners) {
    let reference_from_camera = Se3Transform {
        rotation: rotation([0.1, 1.0, 0.05], 0.05 * step as f64 - 0.1),
        translation: Translation3 {
            x: 0.1 * step as f64 - 0.2,
            y: 0.05,
            z: 0.2,
        },
    };
    let camera_from_reference = se3_inverse(reference_from_camera);
    let mut detections = ArucoDetections::default();
    let mut corners = RefinedCorners::default();
    for tag in &known.tags {
        let camera_from_tag = se3_compose(camera_from_reference, tag.reference_from_tag);
        let pixels = square_object_corners(tag.side).map(|corner| {
            project_camera_point_checked(transform_point(&camera_from_tag, corner), calibration)
                .expect("in front")
        });
        let float = pixels.map(|p| PointF {
            x: p.u as f32,
            y: p.v as f32,
        });
        let integer = pixels.map(|p| PointI {
            x: p.u.round() as i32,
            y: p.v.round() as i32,
        });
        detections.items.push(ArucoDetection2d {
            id: tag.id,
            rotation: 0,
            hamming_distance: 0,
            quad: ArucoQuad { corners: integer },
        });
        corners.items.push(RefinedQuad {
            corners: float,
            refined: true,
        });
    }
    (reference_from_camera, detections, corners)
}

#[test]
fn pose_stages_recover_fisheye_poses_and_allocate_nothing_per_frame() {
    let calibration = fisheye();
    let known = wall_tags();
    let frames: Vec<_> = (0..4)
        .map(|step| frame(&known, &calibration, step))
        .collect();
    let extrinsics = CameraExtrinsics::new(eidos_calibration::se3_identity());

    let mut tags = TagPoseEstimator::new(SIDE as f32);
    let mut multi = MultiTagPoseEstimator::new(known.clone(), MultiTagPoseConfig::default());
    let mut solutions = TagPoseSolutions::default();
    let mut poses = TagPoses::default();
    let mut multi_tag_pose = MultiTagPose::default();

    let mut run = |solutions: &mut TagPoseSolutions,
                   poses: &mut TagPoses,
                   multi_tag_pose: &mut MultiTagPose,
                   check: bool| {
        for (truth, detections, corners) in &frames {
            let args = TagCornersArgs {
                detections,
                corners: Some(corners),
                calibration: &calibration,
            };
            tags.apply_solutions_into(args, solutions)
                .expect("solutions");
            tags.apply_refined_into(
                RefinedPoseArgs {
                    detections,
                    corners,
                    calibration: &calibration,
                },
                poses,
            )
            .expect("poses");
            multi
                .apply_into(
                    MultiTagPoseArgs {
                        tags: args,
                        extrinsics: Some(&extrinsics),
                    },
                    multi_tag_pose,
                )
                .expect("multi-tag pose");
            if check {
                assert_eq!(solutions.items.len(), 4);
                assert_eq!(poses.items.len(), 4);
                assert!(multi_tag_pose.valid);
                assert_eq!(multi_tag_pose.inlier_tags, 4);
                let position = {
                    let a = multi_tag_pose.reference_from_camera.translation;
                    let b = truth.translation;
                    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2) + (a.z - b.z).powi(2)).sqrt()
                };
                // f32 corners: about 1e-4 px of rounding.
                assert!(position < 1e-3, "{position}");
                assert!(
                    rotation_angle_between(
                        &multi_tag_pose.reference_from_camera.rotation,
                        &truth.rotation
                    ) < 1e-3
                );
                let rig = multi_tag_pose.reference_from_rig.expect("rig pose");
                assert!((rig.translation.x - truth.translation.x).abs() < 1e-3);
                for solution in &solutions.items {
                    assert!(solution.reprojection_error_px() < 1e-3);
                    assert!(solution.ambiguity() <= 1.0);
                }
            }
        }
    };
    // Warm-up: outputs and scratch grow to four tags.
    run(&mut solutions, &mut poses, &mut multi_tag_pose, true);
    run(&mut solutions, &mut poses, &mut multi_tag_pose, false);
    let allocations = allocations_during(|| {
        run(&mut solutions, &mut poses, &mut multi_tag_pose, false);
    });
    assert_eq!(allocations, 0, "pose stages allocated per frame");
}

#[test]
fn integer_corner_path_matches_the_refined_path_on_integer_corners() {
    let calibration = fisheye();
    let known = wall_tags();
    let (_, detections, _) = frame(&known, &calibration, 1);
    let unrefined = RefinedCorners {
        items: detections
            .items
            .iter()
            .map(|d| RefinedQuad::unrefined(&d.quad))
            .collect(),
    };
    let mut estimator = TagPoseEstimator::new(SIDE as f32);
    let mut from_integer = TagPoseSolutions::default();
    let mut from_refined = TagPoseSolutions::default();
    estimator
        .apply_solutions_into(
            TagCornersArgs {
                detections: &detections,
                corners: None,
                calibration: &calibration,
            },
            &mut from_integer,
        )
        .expect("integer");
    estimator
        .apply_solutions_into(
            TagCornersArgs {
                detections: &detections,
                corners: Some(&unrefined),
                calibration: &calibration,
            },
            &mut from_refined,
        )
        .expect("refined");
    assert_eq!(from_integer, from_refined);
    let mismatched = RefinedCorners::default();
    assert!(
        estimator
            .apply_solutions_into(
                TagCornersArgs {
                    detections: &detections,
                    corners: Some(&mismatched),
                    calibration: &calibration,
                },
                &mut from_refined,
            )
            .is_err()
    );
}

#[test]
fn an_uncalibrated_camera_is_reported_by_status_or_error() {
    let calibrated = fisheye();
    let known = wall_tags();
    let (_, detections, corners) = frame(&known, &calibrated, 0);
    let uncalibrated = CameraCalibration {
        intrinsics: CameraIntrinsics::new(0.0, 0.0, 0.0, 0.0),
        ..calibrated
    };
    let mut estimator = TagPoseEstimator::new(SIDE as f32);
    let mut solutions = TagPoseSolutions::default();
    let args = |calibration| TagCornersArgs {
        detections: &detections,
        corners: Some(&corners),
        calibration,
    };
    estimator
        .apply_solutions_into(args(&calibrated), &mut solutions)
        .expect("calibrated");
    assert_eq!(solutions.status, CalibrationStatus::Calibrated);
    assert_eq!(solutions.items.len(), 4);
    estimator
        .apply_solutions_into(args(&uncalibrated), &mut solutions)
        .expect("uncalibrated is a status, not an error");
    assert_eq!(solutions.status, CalibrationStatus::Uncalibrated);
    assert!(solutions.items.is_empty());
    let mut poses = TagPoses::default();
    assert!(
        estimator
            .apply_refined_into(
                RefinedPoseArgs {
                    detections: &detections,
                    corners: &corners,
                    calibration: &uncalibrated,
                },
                &mut poses,
            )
            .is_err()
    );
    let mut multi = MultiTagPoseEstimator::new(known, MultiTagPoseConfig::default());
    let mut pose = MultiTagPose::default();
    multi
        .apply_into(
            MultiTagPoseArgs {
                tags: args(&uncalibrated),
                extrinsics: None,
            },
            &mut pose,
        )
        .expect("multi-tag");
    assert_eq!(pose.status, CalibrationStatus::Uncalibrated);
    assert!(!pose.valid);
}
