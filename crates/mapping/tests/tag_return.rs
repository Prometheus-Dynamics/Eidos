//! The mapper's return to the tags after a stretch without them. A camera
//! slides past two tags in front of a textured wall; one tag is placed from
//! detections biased sideways, the tags then leave the view while the wall's
//! texture slides faster than the camera (the points mapped meanwhile are
//! wrong), and the tags come back with true detections. The frames are
//! synthetic: the tags are given as external detections and the wall is a
//! hashed checker.

use eidos_aruco::{
    ArucoDetection2d, ArucoDetections, ArucoQuad, PointF, PointI, RefinedCorners, RefinedQuad,
    ValidatedDetections,
};
use eidos_calibration::{
    CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel, square_object_corners,
};
use eidos_detectors::aruco::TrackedTagOutput;
use eidos_frame::BorrowedLuma;
use eidos_mapping::{CameraSetup, FrameInput, LiveMapper, MapperConfig};

const W: usize = 640;
const H: usize = 480;
const SIDE: f64 = 0.2;
const FX: f64 = 500.0;
/// The tags leave the view on this frame and come back on `GAP_END`.
const GAP_START: usize = 60;
const GAP_END: usize = 100;
const FRAMES: usize = 180;

fn camera() -> CameraCalibration {
    CameraCalibration {
        intrinsics: CameraIntrinsics {
            fx: FX,
            fy: FX,
            cx: 320.0,
            cy: 240.0,
            skew: 0.0,
        },
        distortion: DistortionCoefficients::default(),
        undistort_iters: 20,
        lens_model: LensModel::Pinhole,
    }
}

/// The camera's x at frame `k` (it looks along +z, the tags 1 m ahead).
fn x_at(k: usize) -> f64 {
    -0.3 + 0.005 * k as f64
}

/// The tags fully in view from `x`, `depth` ahead: id 1 at x 0, id 2 at x
/// `second`, whose corners are moved `bias` px sideways.
fn tags_at(x: f64, bias: f32, side: f64, second: f64, depth: f64) -> TrackedTagOutput {
    let mut kept = Vec::new();
    let mut refined = Vec::new();
    for (id, offset, shift) in [(1u32, 0.0f64, 0.0f32), (2, second, bias)] {
        let corners = square_object_corners(side).map(|c| {
            let (dx, dy, dz) = (c.x + offset - x, c.y, c.z + depth);
            PointF {
                x: (FX * dx / dz + 320.0) as f32 + shift,
                y: (FX * dy / dz + 240.0) as f32,
            }
        });
        let inside = corners
            .iter()
            .all(|p| p.x > 2.0 && p.x < W as f32 - 3.0 && p.y > 2.0 && p.y < H as f32 - 3.0);
        if !inside {
            continue;
        }
        kept.push(ArucoDetection2d {
            id,
            rotation: 0,
            hamming_distance: 0,
            quad: ArucoQuad {
                corners: corners.map(|p| PointI {
                    x: p.x.round() as i32,
                    y: p.y.round() as i32,
                }),
            },
        });
        refined.push(RefinedQuad {
            corners,
            refined: true,
        });
    }
    TrackedTagOutput {
        validated: ValidatedDetections {
            kept: ArucoDetections { items: kept },
            rejected: Vec::new(),
        },
        corners: RefinedCorners::default(),
        refined: RefinedCorners { items: refined },
    }
}

/// A frame with nothing to track.
fn blank() -> Vec<u8> {
    vec![128; W * H]
}

/// A wall 5 m away seen from `x`, its texture moved `extra` px further.
fn wall(x: f64, extra: i64) -> Vec<u8> {
    let shift = (FX * x / 5.0).round() as i64 + extra;
    let cell = |u: i64, y: usize| {
        ((u.div_euclid(16) as usize).wrapping_mul(2_654_435_761) ^ (y / 16).wrapping_mul(40_503))
            >> 7
    };
    (0..H)
        .flat_map(|y| (0..W as i64).map(move |u| cell(u + shift, y) as u8))
        .collect()
}

/// Every frame with the tags back in view is posed, and near the truth: the
/// points mapped without the tags drifted off them, and the tags' pose wins
/// over those points instead of the frame being dropped.
#[test]
fn the_return_to_the_tags_is_posed_on_every_frame() {
    // Tag 2 placed 16 px off; the wall gains 24 px over the 40-frame gap.
    let (bias, drift) = (16.0f32, 24i64);
    let mut mapper = LiveMapper::new(MapperConfig::new(SIDE, W, H), CameraSetup::Known(camera()));
    let none = tags_at(1e9, 0.0, SIDE, 0.4, 1.0);
    let mut unposed = Vec::new();
    let mut worst = 0.0f64;
    for k in 0..FRAMES {
        let x = x_at(k);
        let gap = (GAP_START..GAP_END).contains(&k);
        let extra = if gap {
            drift * (k - GAP_START) as i64 / (GAP_END - GAP_START) as i64
        } else {
            0
        };
        let pixels = wall(x, extra);
        let tags = if gap {
            none.clone()
        } else {
            tags_at(x, if k < GAP_START { bias } else { 0.0 }, SIDE, 0.4, 1.0)
        };
        let view = BorrowedLuma::grey(&pixels, W, H, W).expect("grey view");
        let out = mapper
            .process(FrameInput::copied(k as i64 * 16_666_667, view).with_tags(&tags))
            .expect("a valid frame");
        if k < GAP_END {
            continue;
        }
        match out.pose {
            Some(pose) => {
                worst = worst.max((pose.reference_from_camera.translation.x - x).abs());
            }
            None => unposed.push((k, out.status.reason)),
        }
    }
    assert!(unposed.is_empty(), "unposed after the return: {unposed:?}");
    assert!(worst < 0.1, "worst x error after the return {worst:.3} m");
}

/// Small tags that come back after a stretch with nothing in view longer
/// than a tag-view coast (`COAST`, 10 frames) are posed at once: the
/// prediction carried through the blank stretch is kept as they come into
/// view, so they are not held as small tags seen without a prediction. The
/// camera backs away from two tags on a blank wall: they are mapped at about
/// 50 px and come back at about 20 px.
#[test]
fn small_tags_after_a_blank_stretch_are_posed_from_the_prediction() {
    const SMALL: f64 = 0.05;
    const BLANK_START: usize = 60;
    const BLANK_END: usize = 75;
    let depth = |k: usize| 0.5 + 0.01 * k as f64;
    let mut mapper = LiveMapper::new(MapperConfig::new(SMALL, W, H), CameraSetup::Known(camera()));
    let none = tags_at(1e9, 0.0, SMALL, 0.1, 1.0);
    let pixels = blank();
    let mut unposed = Vec::new();
    let mut worst = 0.0f64;
    // The map's origin is its own: positions are compared with the first
    // frame's pose.
    let mut origin = None;
    for k in 0..110 {
        let x = 0.0005 * k as f64;
        let tags = if (BLANK_START..BLANK_END).contains(&k) {
            none.clone()
        } else {
            tags_at(x, 0.0, SMALL, 0.1, depth(k))
        };
        let view = BorrowedLuma::grey(&pixels, W, H, W).expect("grey view");
        let out = mapper
            .process(FrameInput::copied(k as i64 * 16_666_667, view).with_tags(&tags))
            .expect("a valid frame");
        let at = out.pose.map(|p| {
            let t = p.reference_from_camera.translation;
            (t.x - x, t.z + depth(k))
        });
        if k == 0 {
            origin = Some(at.expect("the first frame is posed"));
        }
        let start = origin.expect("set on the first frame");
        if k < BLANK_END {
            continue;
        }
        match at {
            Some((ex, ez)) => {
                worst = worst.max((ex - start.0).hypot(ez - start.1));
            }
            None => unposed.push((k, out.status.reason)),
        }
    }
    assert!(
        unposed.is_empty(),
        "unposed after the blank stretch: {unposed:?}"
    );
    assert!(
        worst < 0.05,
        "worst position error after the blank stretch {worst:.3} m"
    );
}
