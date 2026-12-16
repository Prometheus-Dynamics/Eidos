//! Every detection and pose found on a frame carries that frame's own stamp:
//! its entry's capture time (`timestamp_ns`, the key a host pairs the value
//! with its frame and preview by, exactly) and the camera's frame sequence
//! (`id`, for counting dropped frames). The frames here carry known numbers
//! past 32 bits; each output of each detector path must give them back.

mod common;

use common::TestGraph;
use daedalus::prelude::LoadedHost;
use eidos_aruco::ArucoDictionaryKind;
use eidos_core::FrameLease;
use eidos_daedalus::aruco::{
    APRILTAG_DETECTOR_GROUP_ID, APRILTAG_TRACKED_DETECTOR_GROUP_ID, ARUCO_DETECTOR_GROUP_ID, Lens,
    PoseConfig,
};
use eidos_daedalus::frames::{StyxFrame, read_frame};
use eidos_daedalus::ids;
use eidos_daedalus::templates::{CameraInput, DetectorTemplate, detector_graph, ports};
use eidos_daedalus::types::{
    CameraCalibration, Detections, FeatureTracks, FrameStamp, ImagePoints, KnownTagPoses,
    KnownTagValue, MultiTagPose, Pose3, RefinedCorners, RejectedMarkers, TagPoseSolutions,
    TagPoses, Vector3,
};

/// The capture time the frames carry: past 2^32, as a board's uptime is.
const TIMESTAMP_NS: u64 = 987_654_321_012_345;
/// The sequence the frames carry: past 2^32 too.
const SEQUENCE: u64 = (1 << 33) + 4_242;
const STAMP: FrameStamp = FrameStamp {
    timestamp_ns: TIMESTAMP_NS,
    sequence: SEQUENCE,
};

/// A scene of `ids` whose entry carries [`STAMP`].
fn stamped_scene(kind: ArucoDictionaryKind, ids: &[u32]) -> FrameLease {
    let mut frame = common::marker_scene(kind, ids, 640, 400, 0, TIMESTAMP_NS);
    let mut entry = *frame.entry();
    entry.id = SEQUENCE;
    frame.set_entry(entry).expect("set the frame's sequence");
    frame
}

fn calibration() -> CameraCalibration {
    CameraCalibration {
        lens: Lens::Pinhole,
        fx: 500.0,
        fy: 500.0,
        cx: 320.0,
        cy: 200.0,
        width: 640,
        height: 400,
        ..CameraCalibration::default()
    }
}

fn take<T: Clone + Send + Sync + 'static>(host: &mut LoadedHost, port: &str) -> T {
    host.host()
        .take::<T>(port)
        .unwrap_or_else(|error| panic!("take `{port}`: {error}"))
        .unwrap_or_else(|| panic!("`{port}` has no value"))
}

fn step(host: &mut LoadedHost, frame: &FrameLease) {
    common::feed_frame(host.host(), ports::FRAME, frame);
    let report = host.step().expect("step");
    assert_eq!(report.faults, 0, "{report:?}");
}

/// The fixture itself: the `styx:frame` a node is given names the numbers.
#[test]
fn the_frame_value_carries_the_numbers_it_was_made_with() {
    let frame = stamped_scene(ArucoDictionaryKind::Aruco4x4_50, &[3]);
    let styx = common::styx_frame(&frame);
    assert_eq!(FrameStamp::of(&styx), STAMP);
    assert_eq!(styx.timestamp_ns(), TIMESTAMP_NS);
    assert_eq!(styx.id(), SEQUENCE);
}

/// The staged detector graph (pyramid, mask, quads, decode, validate,
/// refine) and the pose stage: every output names the frame.
#[test]
fn staged_detections_and_poses_carry_their_frames_stamp() {
    let template = DetectorTemplate {
        camera: CameraInput::Constant(calibration()),
        pose: Some(PoseConfig {
            tag_size_m: 0.1651,
            ..PoseConfig::default()
        }),
        ..DetectorTemplate::default()
    };
    let graph = detector_graph(&template).expect("detector graph");
    let mut host = common::compile(&common::registry(), graph);
    step(
        &mut host,
        &stamped_scene(ArucoDictionaryKind::Aruco4x4_50, &[3, 10, 17]),
    );
    let detections: Detections = take(&mut host, ports::DETECTIONS);
    assert_eq!(detections.detections.items.len(), 3, "the tags are found");
    assert_eq!(detections.stamp, STAMP, "detections");
    let rejected: RejectedMarkers = take(&mut host, ports::REJECTED);
    assert_eq!(rejected.stamp, STAMP, "rejected markers");
    let refined: RefinedCorners = take(&mut host, ports::REFINED_CORNERS);
    assert_eq!(refined.stamp, STAMP, "refined corners");
    let poses: TagPoses = take(&mut host, ports::POSES);
    assert_eq!(poses.poses.items.len(), 3, "the poses are solved");
    assert_eq!(poses.stamp, STAMP, "tag poses");
    let solutions: TagPoseSolutions = take(&mut host, ports::POSE_SOLUTIONS);
    assert_eq!(solutions.stamp, STAMP, "tag pose solutions");

    // The export writes both numbers, and the inspected values hold them.
    let json: serde_json::Value = serde_json::from_str(&eidos_daedalus::aruco::apriltag_json(
        &detections,
        Some(&poses),
        None,
        None,
    ))
    .expect("valid JSON");
    assert_eq!(json["timestamp_ns"], TIMESTAMP_NS, "{json}");
    assert_eq!(json["sequence"], SEQUENCE, "{json}");
    for (name, value) in [
        ("detections", detections.to_host_value()),
        ("poses", poses.to_host_value()),
        ("solutions", solutions.to_host_value()),
    ] {
        let daedalus::host::HostValue::Struct(fields) = value else {
            panic!("{name} inspects as a struct");
        };
        let int = |key: &str| {
            fields.iter().find_map(|(field, value)| match value {
                daedalus::host::HostValue::Int(v) if field == key => Some(*v as u64),
                _ => None,
            })
        };
        assert_eq!(int("timestamp_ns"), Some(TIMESTAMP_NS), "{name}");
        assert_eq!(int("sequence"), Some(SEQUENCE), "{name}");
    }
}

/// The detector groups, untracked and tracked, ArUco and AprilTag.
#[test]
fn detector_groups_carry_their_frames_stamp() {
    let registry = common::registry();
    for (group, kind, ids) in [
        (
            ARUCO_DETECTOR_GROUP_ID,
            ArucoDictionaryKind::Aruco4x4_50,
            &[3u32, 10, 17][..],
        ),
        (
            APRILTAG_DETECTOR_GROUP_ID,
            ArucoDictionaryKind::AprilTag36h11,
            &[1, 4, 9][..],
        ),
        (
            APRILTAG_TRACKED_DETECTOR_GROUP_ID,
            ArucoDictionaryKind::AprilTag36h11,
            &[1, 4, 9][..],
        ),
    ] {
        let mut b = TestGraph::new();
        b.host_frame_input(ports::FRAME, false);
        b.add_node(group, "det");
        b.from_host(ports::FRAME, "det", "frame");
        b.to_host("det", "detections", ports::DETECTIONS);
        b.to_host("det", "rejected", ports::REJECTED);
        b.to_host("det", "refined_corners", ports::REFINED_CORNERS);
        let mut host = common::compile(&registry, b.build());
        step(&mut host, &stamped_scene(kind, ids));
        let detections: Detections = take(&mut host, ports::DETECTIONS);
        assert_eq!(detections.detections.items.len(), 3, "{group}: the tags");
        assert_eq!(detections.stamp, STAMP, "{group}: detections");
        let rejected: RejectedMarkers = take(&mut host, ports::REJECTED);
        assert_eq!(rejected.stamp, STAMP, "{group}: rejected markers");
        let refined: RefinedCorners = take(&mut host, ports::REFINED_CORNERS);
        assert_eq!(refined.stamp, STAMP, "{group}: refined corners");
    }
}

fn known_tags() -> KnownTagPoses {
    let tag = |id: u32, x: f64| KnownTagValue {
        id,
        side: 0.1651,
        reference_from_tag: Pose3 {
            translation: Vector3 { x, y: 0.0, z: 0.0 },
            ..Pose3::default()
        },
        ..KnownTagValue::default()
    };
    KnownTagPoses {
        tags: vec![tag(1, 0.0), tag(4, 0.5), tag(9, 1.0)],
    }
}

/// The one-node AprilTag detector: its detections, poses, solutions, camera
/// pose, its JSON export and its annotated frame, untracked and tracked.
#[test]
fn the_apriltag_pose_node_carries_its_frames_stamp() {
    let registry = common::registry();
    for tracked in [false, true] {
        let mut b = TestGraph::new();
        b.host_frame_input(ports::FRAME, false);
        b.add_node(ids::APRILTAG_POSE, "ap");
        b.set_const(
            "ap",
            "family",
            daedalus::layers::graph::Lit::Str("apriltag_36h11".to_owned()),
        );
        b.set_const("ap", "tracked", daedalus::layers::graph::Lit::Bool(tracked));
        b.set_const(
            "ap",
            "tag_size_m",
            daedalus::layers::graph::Lit::Float(0.1651),
        );
        b.set_const(
            "ap",
            "draw_overlay",
            daedalus::layers::graph::Lit::Bool(true),
        );
        b.set_const(
            "ap",
            "camera",
            common::host_value_to_lit(calibration().to_host_value()),
        );
        b.set_const(
            "ap",
            "known_tags",
            common::host_value_to_lit(known_tags().to_host_value()),
        );
        b.from_host(ports::FRAME, "ap", "frame");
        b.add_node(ids::APRILTAG_JSON, "json_out");
        b.connect("ap", "detections", "json_out", "detections");
        b.connect("ap", "poses", "json_out", "poses");
        b.to_host("ap", "annotated_frame", "overlay");
        b.to_host("ap", "detections", "detections");
        b.to_host("ap", "refined_corners", "refined_corners");
        b.to_host("ap", "poses", "poses");
        b.to_host("ap", "solutions", "solutions");
        b.to_host("ap", "camera_pose", "camera_pose");
        b.to_host("json_out", "json", "json");
        let mut host = common::compile(&registry, b.build());
        step(
            &mut host,
            &stamped_scene(ArucoDictionaryKind::AprilTag36h11, &[1, 4, 9]),
        );
        let detections: Detections = take(&mut host, "detections");
        assert_eq!(detections.detections.items.len(), 3, "tracked {tracked}");
        assert_eq!(detections.stamp, STAMP, "tracked {tracked}: detections");
        let refined: RefinedCorners = take(&mut host, "refined_corners");
        assert_eq!(refined.stamp, STAMP, "tracked {tracked}: refined corners");
        let poses: TagPoses = take(&mut host, "poses");
        assert_eq!(poses.stamp, STAMP, "tracked {tracked}: poses");
        let solutions: TagPoseSolutions = take(&mut host, "solutions");
        assert_eq!(solutions.stamp, STAMP, "tracked {tracked}: solutions");
        let camera: MultiTagPose = take(&mut host, "camera_pose");
        assert!(camera.pose.valid, "tracked {tracked}: the camera pose");
        assert_eq!(camera.stamp, STAMP, "tracked {tracked}: camera pose");
        let json: String = take(&mut host, "json");
        let json: serde_json::Value = serde_json::from_str(&json).expect("valid JSON");
        assert_eq!(json["timestamp_ns"], TIMESTAMP_NS, "{json}");
        assert_eq!(json["sequence"], SEQUENCE, "{json}");

        // The annotated frame names the frame it was drawn on.
        let value = host
            .host()
            .take_value("overlay")
            .expect("take overlay")
            .expect("overlay present");
        let daedalus::layers::value::Owner::Foreign(shared) = &value.owner else {
            panic!("the overlay is a frame: {value:?}");
        };
        let overlay = StyxFrame::checked(shared.clone()).expect("styx:frame");
        assert_eq!(
            FrameStamp::of(&overlay),
            STAMP,
            "tracked {tracked}: overlay"
        );
        let read = read_frame(&overlay).expect("read the overlay");
        assert_eq!(FrameStamp::of_ref(&read.frame_ref()), STAMP);
    }
}

/// Feature points and tracks found on a frame.
#[test]
fn feature_points_and_tracks_carry_their_frames_stamp() {
    let registry = common::registry();
    let frame = stamped_scene(ArucoDictionaryKind::AprilTag36h11, &[1, 4, 9]);
    for (id, output) in [
        (ids::FEATURE_TRACK, "tracks"),
        (ids::DETECT_POINTS, "points"),
    ] {
        let mut b = TestGraph::new();
        b.host_frame_input(ports::FRAME, false);
        b.add_node(id, "node");
        b.from_host(ports::FRAME, "node", "frame");
        b.to_host("node", output, output);
        let mut host = common::compile(&registry, b.build());
        step(&mut host, &frame);
        let stamp = if id == ids::FEATURE_TRACK {
            let tracks: FeatureTracks = take(&mut host, output);
            assert!(!tracks.tracks.is_empty(), "{id}: tracks");
            tracks.stamp
        } else {
            let points: ImagePoints = take(&mut host, output);
            assert!(!points.points.is_empty(), "{id}: points");
            points.stamp
        };
        assert_eq!(stamp, STAMP, "{id}");
    }
}
