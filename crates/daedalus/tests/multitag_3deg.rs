//! The multi-tag pose of a tracked detector graph wired with `detections`
//! alone, on two AprilTag 36h11 tags rendered from a known camera pose
//! (`testing/multitag_3deg`): the camera pose it reports is the truth (to
//! 1 cm and 0.1 degree), it says it read the refined corners, and it equals
//! the pose of the same graph with `refined_corners` wired. With the tags
//! drawn turned half a turn the same graph is far off: the check can fail.
//!
//! The case that set this up: a graph fed `multi_tag_pose` the tracked
//! group's `detections` without its `refined_corners`, and the node solved
//! from the unrefined sub-pixel quads, 3 degrees off on this frame.

mod common;

use std::sync::Arc;

use common::{compile, registry, run_graph, testing_pgm};
use daedalus::layers::graph::GraphBody;
use eidos_daedalus::aruco::{Dictionary, MultiTagPoseConfig};
use eidos_daedalus::templates::{
    CameraInput, MultiTagPoseTemplate, StructuredInput, TrackedDetectorTemplate, ports,
    tracked_detector_graph,
};
use eidos_daedalus::types::{
    CameraCalibration, CameraExtrinsics, CornerSource, KnownTagPoses, KnownTagValue, MultiTagPose,
    Pose3, UnitQuaternion, Vector3,
};

const SIDE_M: f64 = 0.1651;
/// The camera's position in the field frame, metres.
const CAMERA_POSITION: [f64; 3] = [14.1, 3.95, 0.92];
/// The camera's roll, pitch and yaw in the field frame, degrees.
const CAMERA_RPY_DEG: [f64; 3] = [4.0, -6.0, 172.0];

fn camera() -> CameraCalibration {
    CameraCalibration {
        fx: 580.0,
        fy: 580.0,
        cx: 320.0,
        cy: 200.0,
        width: 640,
        height: 400,
        ..CameraCalibration::default()
    }
}

/// The two tags, placed as a field layout places them (centre, and a face
/// whose +X points out of the wall: here roll, pitch and yaw 0). The tag
/// frame of `docs/pose.md` is the layout's turned by one fixed rotation:
/// its x, y and z are the layout's +Y, -Z and -X (the quaternion of that
/// matrix, columns (0, 1, 0), (0, 0, -1), (-1, 0, 0)).
fn known_tags() -> KnownTagPoses {
    let tag = |id: u32, y: f64| KnownTagValue {
        id,
        side: SIDE_M,
        reference_from_tag: Pose3 {
            translation: Vector3 {
                x: 12.519177,
                y,
                z: 1.12395,
            },
            rotation: UnitQuaternion {
                w: 0.5,
                x: -0.5,
                y: -0.5,
                z: 0.5,
            },
        },
        placement_covariance: None,
        placement_sigma_m: None,
        placement_sigma_rad: None,
    };
    KnownTagPoses {
        tags: vec![tag(9, 3.679038), tag(10, 4.034638)],
    }
}

/// The rig is the camera's position in FLU (x forward, y left, z up):
/// `rig_from_camera` turns the optical frame (x right, y down, z forward)
/// into it, no translation (columns (0, -1, 0), (0, 0, -1), (1, 0, 0)).
fn extrinsics() -> CameraExtrinsics {
    CameraExtrinsics {
        rig_from_camera: Pose3 {
            translation: Vector3::default(),
            rotation: UnitQuaternion {
                w: 0.5,
                x: -0.5,
                y: 0.5,
                z: -0.5,
            },
        },
    }
}

fn graph() -> GraphBody {
    tracked_detector_graph(&TrackedDetectorTemplate {
        multi_tag_pose: Some(MultiTagPoseTemplate {
            config: MultiTagPoseConfig::default(),
            known_tags: known_tags(),
            extrinsics: StructuredInput::Constant(extrinsics()),
        }),
        camera: CameraInput::Constant(camera()),
        ..TrackedDetectorTemplate::new(Dictionary::AprilTag36h11, 4)
    })
    .expect("tracked graph")
}

/// `graph` without the `refined_corners` wire into `multi_tag_pose`.
fn detections_only(mut graph: GraphBody) -> GraphBody {
    let node = graph
        .nodes
        .iter()
        .position(|node| node.id.as_str() == eidos_daedalus::ids::MULTI_TAG_POSE)
        .expect("multi_tag_pose node") as u32;
    let before = graph.edges.len();
    graph
        .edges
        .retain(|edge| !(edge.to.node == node && edge.to.port == "refined_corners"));
    assert_eq!(graph.edges.len(), before - 1, "one refined_corners wire");
    graph
}

/// The camera pose each graph reports on `fixture`, over a few ticks (a
/// full search, then tracked frames).
fn poses(graph: GraphBody, fixture: &str) -> Vec<MultiTagPose> {
    let registry = registry();
    let mut host = compile(&registry, graph);
    let frame = Arc::new(testing_pgm(fixture, 1_000_000));
    (0..6)
        .map(|_| {
            run_graph(&mut host, &frame);
            host.host()
                .take::<MultiTagPose>(ports::MULTI_TAG_POSE)
                .expect("take multi-tag pose")
                .expect("multi-tag pose output")
        })
        .collect()
}

/// `Rz(yaw) Ry(pitch) Rx(roll)`.
fn rpy(roll_deg: f64, pitch_deg: f64, yaw_deg: f64) -> [[f64; 3]; 3] {
    let (sr, cr) = roll_deg.to_radians().sin_cos();
    let (sp, cp) = pitch_deg.to_radians().sin_cos();
    let (sy, cy) = yaw_deg.to_radians().sin_cos();
    [
        [cy * cp, cy * sp * sr - sy * cr, cy * sp * cr + sy * sr],
        [sy * cp, sy * sp * sr + cy * cr, sy * sp * cr - cy * sr],
        [-sp, cp * sr, cp * cr],
    ]
}

/// Position error (metres) and rotation error (degrees) of a pose's rig
/// against the truth.
fn rig_error(pose: &MultiTagPose) -> (f64, f64) {
    let rig = pose.pose.reference_from_rig.expect("rig pose");
    let t = rig.translation;
    let position = ((t.x - CAMERA_POSITION[0]).powi(2)
        + (t.y - CAMERA_POSITION[1]).powi(2)
        + (t.z - CAMERA_POSITION[2]).powi(2))
    .sqrt();
    let truth = rpy(CAMERA_RPY_DEG[0], CAMERA_RPY_DEG[1], CAMERA_RPY_DEG[2]);
    // trace(truth^T R) = 1 + 2 cos(angle).
    let r = rig.rotation.m;
    let trace: f64 = (0..3)
        .map(|i| (0..3).map(|k| truth[k][i] * r[k][i]).sum::<f64>())
        .sum();
    let angle = ((trace - 1.0) / 2.0).clamp(-1.0, 1.0).acos().to_degrees();
    (position, angle)
}

#[test]
fn multi_tag_pose_wired_with_detections_alone_is_the_truth() {
    let wired = poses(graph(), "multitag_3deg/upright.pgm");
    let unwired = poses(detections_only(graph()), "multitag_3deg/upright.pgm");
    for (tick, (unwired, wired)) in unwired.iter().zip(&wired).enumerate() {
        assert!(unwired.pose.valid, "tick {tick}: no pose");
        assert_eq!(
            unwired.pose.inlier_tags, 2,
            "tick {tick}: both tags inliers"
        );
        assert_eq!(unwired.corners, CornerSource::Refined, "tick {tick}");
        assert_eq!(wired.corners, CornerSource::Connected, "tick {tick}");
        assert_eq!(
            unwired.pose, wired.pose,
            "tick {tick}: wired and unwired alike"
        );
        let (position, angle) = rig_error(unwired);
        assert!(
            position < 0.01 && angle < 0.1,
            "tick {tick}: {position:.4} m, {angle:.3} deg from the truth"
        );
    }
}

#[test]
fn tags_drawn_turned_half_a_turn_are_far_from_the_truth() {
    for (tick, pose) in poses(detections_only(graph()), "multitag_3deg/turned.pgm")
        .iter()
        .enumerate()
    {
        if !pose.pose.valid {
            continue;
        }
        let (position, angle) = rig_error(pose);
        assert!(
            position > 0.1 || angle > 10.0,
            "tick {tick}: {position:.4} m, {angle:.3} deg: the turned tags should not give the truth"
        );
    }
}
