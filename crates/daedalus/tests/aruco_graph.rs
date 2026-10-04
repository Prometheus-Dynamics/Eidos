//! The detector templates and the detector group, fed frames through a
//! compiled graph, produce exactly what the ArUco stages produce when
//! called directly.

mod common;

use std::sync::Arc;

use common::{
    DirectChain, compile, marker_scene, registry, run_graph, webcam_case, with_half_level,
};
use eidos_aruco::{ArucoDictionaryKind, PoseArgs, RefinedPoseArgs, TagPoseEstimator};
use eidos_core::FrameLease;
use eidos_daedalus::aruco::{Dictionary, PoseConfig};
use eidos_daedalus::templates::{
    DetectorTemplate, MaskRoute, detector_document, detector_graph, detector_group_document,
    detector_group_graph, ports,
};
use eidos_daedalus::types::TagPoses;
use styx_core::buffer::box_downscale_luma;

/// Synthetic frames with markers of `kind` at a few positions, each with
/// its half-size companion.
fn synthetic_frames(kind: ArucoDictionaryKind, ids: &[u32]) -> Vec<Arc<FrameLease>> {
    (0..4)
        .map(|index| {
            Arc::new(with_half_level(marker_scene(
                kind,
                ids,
                640,
                400,
                index * 7,
                100 + index as u64,
            )))
        })
        .collect()
}

fn check_template(
    kind: ArucoDictionaryKind,
    template: DetectorTemplate,
    frames: &[Arc<FrameLease>],
    min_detections: usize,
) {
    let registry = registry();
    let mut host = compile(
        &registry,
        detector_graph(&registry, &template).expect("graph"),
    );
    let mut direct = DirectChain::new(kind);
    let mut detected = 0;
    // Twice over the frames, so pooled outputs and stage scratch are reused.
    for frame in frames.iter().chain(frames) {
        let half = frame.pyramid_level(1).expect("half-size companion");
        let expected = direct.run(frame, half, template.route);
        let actual = run_graph(&mut host, frame);
        assert_eq!(actual, expected, "{kind:?} {:?}", template.route);
        detected += actual.detections.items.len();
    }
    assert!(
        detected >= min_detections,
        "{kind:?}: {detected} detections, expected at least {min_detections}"
    );
}

#[test]
fn aruco_template_matches_direct_stages_on_both_routes() {
    let frames = synthetic_frames(ArucoDictionaryKind::Aruco4x4_50, &[3, 10, 17, 24]);
    for route in [MaskRoute::Runs, MaskRoute::Mask] {
        let template = DetectorTemplate {
            route,
            ..DetectorTemplate::aruco(Dictionary::Aruco4x4_50)
        };
        check_template(ArucoDictionaryKind::Aruco4x4_50, template, &frames, 8 * 3);
    }
}

#[test]
fn apriltag_36h11_template_matches_direct_stages() {
    let frames = synthetic_frames(ArucoDictionaryKind::AprilTag36h11, &[5, 120, 300]);
    check_template(
        ArucoDictionaryKind::AprilTag36h11,
        DetectorTemplate::apriltag(),
        &frames,
        8 * 2,
    );
}

#[test]
fn apriltag_16h5_template_matches_direct_stages_on_camera_frames() {
    let frames: Vec<_> = ["c1", "c2", "c3", "c4"]
        .iter()
        .enumerate()
        .map(|(index, name)| Arc::new(with_half_level(webcam_case(name, index as u64 + 1))))
        .collect();
    check_template(
        ArucoDictionaryKind::AprilTag16h5,
        DetectorTemplate::aruco(Dictionary::AprilTag16h5),
        &frames,
        8,
    );
}

#[test]
fn detector_group_matches_the_stage_template() {
    let registry = registry();
    for (kind, dictionary, ids) in [
        (
            ArucoDictionaryKind::Aruco4x4_50,
            Dictionary::Aruco4x4_50,
            &[3u32, 10, 17][..],
        ),
        (
            ArucoDictionaryKind::AprilTag36h11,
            Dictionary::AprilTag36h11,
            &[5, 120][..],
        ),
    ] {
        let frames = synthetic_frames(kind, ids);
        let mut group = compile(
            &registry,
            detector_group_graph(&registry, dictionary).expect("group graph"),
        );
        let mut stages = compile(
            &registry,
            detector_graph(&registry, &DetectorTemplate::aruco(dictionary)).expect("graph"),
        );
        for frame in &frames {
            let from_group = run_graph(&mut group, frame);
            assert!(!from_group.detections.items.is_empty(), "{kind:?}");
            assert_eq!(from_group, run_graph(&mut stages, frame), "{kind:?}");
        }
    }
}

#[test]
fn frames_without_a_companion_fall_back() {
    let kind = ArucoDictionaryKind::Aruco4x4_50;
    let frame = Arc::new(marker_scene(kind, &[3, 10, 17], 640, 400, 0, 1));
    assert!(frame.pyramid_level(1).is_none());
    let registry = registry();

    // Default: the node box-downscales the frame itself, like the
    // companion a Styx producer attaches.
    let mut host = compile(
        &registry,
        detector_graph(&registry, &DetectorTemplate::default()).expect("graph"),
    );
    let half = box_downscale_luma(&frame, 1).expect("downscale");
    let expected = DirectChain::new(kind).run(&frame, &half, MaskRoute::Runs);
    assert!(!expected.detections.items.is_empty());
    for _ in 0..2 {
        assert_eq!(run_graph(&mut host, &frame), expected);
    }

    // Level 0: the full frame.
    let template = DetectorTemplate {
        pyramid_level: 0,
        ..DetectorTemplate::default()
    };
    let mut host = compile(
        &registry,
        detector_graph(&registry, &template).expect("graph"),
    );
    let expected = DirectChain::new(kind).run(&frame, &frame, MaskRoute::Runs);
    assert_eq!(run_graph(&mut host, &frame), expected);
}

#[test]
fn pose_template_matches_the_pose_stage() {
    let kind = ArucoDictionaryKind::Aruco4x4_50;
    let pose = PoseConfig {
        fx: 600.0,
        fy: 600.0,
        cx: 320.0,
        cy: 200.0,
        ..PoseConfig::default()
    };
    let template = DetectorTemplate {
        pose: Some(pose),
        ..DetectorTemplate::default()
    };
    let registry = registry();
    let mut host = compile(
        &registry,
        detector_graph(&registry, &template).expect("graph"),
    );
    let mut direct = DirectChain::new(kind);
    let mut estimator = TagPoseEstimator::new(pose.tag_size_m as f32);
    for frame in synthetic_frames(kind, &[3, 10, 17]) {
        let expected = direct.run(
            &frame,
            frame.pyramid_level(1).expect("half"),
            MaskRoute::Runs,
        );
        let mut expected_poses = eidos_aruco::TagPoses::default();
        estimator
            .apply_refined_into(
                RefinedPoseArgs {
                    detections: &expected.detections,
                    corners: &expected.refined,
                    calibration: &pose.calibration(),
                },
                &mut expected_poses,
            )
            .expect("pose");
        let actual = run_graph(&mut host, &frame);
        assert_eq!(actual, expected);
        let poses = host
            .take_payload(ports::POSES)
            .expect("poses output")
            .get_ref::<TagPoses>()
            .expect("poses payload")
            .poses
            .clone();
        assert!(!poses.items.is_empty());
        assert_eq!(poses, expected_poses);
    }
}

#[test]
fn pose_without_refinement_reads_the_decoded_corners() {
    let kind = ArucoDictionaryKind::Aruco4x4_50;
    let pose = PoseConfig {
        fx: 600.0,
        fy: 600.0,
        cx: 320.0,
        cy: 200.0,
        ..PoseConfig::default()
    };
    let template = DetectorTemplate {
        refine: false,
        pose: Some(pose),
        ..DetectorTemplate::default()
    };
    let registry = registry();
    let graph = detector_graph(&registry, &template).expect("graph");
    assert!(
        !graph
            .nodes
            .iter()
            .any(|node| node.id.0 == eidos_daedalus::aruco::ids::REFINE),
        "pose alone adds no refine node"
    );
    let mut host = compile(&registry, graph);
    let mut direct = DirectChain::new(kind);
    let mut estimator = TagPoseEstimator::new(pose.tag_size_m as f32);
    for frame in synthetic_frames(kind, &[3, 10, 17]) {
        let expected = direct.run(
            &frame,
            frame.pyramid_level(1).expect("half"),
            MaskRoute::Runs,
        );
        let expected_poses = estimator
            .apply(PoseArgs {
                detections: &expected.detections,
                calibration: &pose.calibration(),
            })
            .expect("pose")
            .clone();
        let actual = run_graph(&mut host, &frame);
        assert_eq!(actual.detections, expected.detections);
        let poses = host
            .take_payload(ports::POSES)
            .expect("poses output")
            .get_ref::<TagPoses>()
            .expect("poses payload")
            .poses
            .clone();
        assert!(!poses.items.is_empty());
        assert_eq!(poses, expected_poses);
    }
}

#[test]
fn templates_are_documents_that_compile() {
    let registry = registry();
    let frame = Arc::new(with_half_level(marker_scene(
        ArucoDictionaryKind::Aruco4x4_50,
        &[3, 10],
        320,
        200,
        0,
        1,
    )));
    for document in [
        detector_document(&registry, &DetectorTemplate::default()).expect("document"),
        detector_group_document(&registry, Dictionary::Aruco4x4_50).expect("document"),
    ] {
        assert!(
            document
                .requires
                .iter()
                .any(|requirement| requirement.id == eidos_daedalus::PLUGIN_ID),
            "{:?}",
            document.requires
        );
        let json = document.to_json().expect("json");
        let parsed = daedalus::GraphDocument::from_json(&json).expect("parse");
        let mut host = daedalus::engine::Engine::new(daedalus::engine::EngineConfig::default())
            .expect("engine")
            .compile_document(&registry, parsed)
            .expect("compile document");
        let output = run_graph(&mut host, &frame);
        assert_eq!(output.detections.items.len(), output.refined.items.len());
    }
}
