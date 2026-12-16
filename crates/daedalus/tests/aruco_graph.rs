//! The detector templates and the detector group, fed frames through a
//! compiled graph, produce exactly what the ArUco stages produce when
//! called directly.

mod common;

use eidos_daedalus::ids;
use std::sync::Arc;

use common::{
    DirectChain, compile, for_each_parallel, half_level, marker_scene, registry, run_graph,
    testing_pgm, webcam_case, with_half_level,
};
use daedalus::layers::graph::{GraphBody, GraphDoc, NodeKindDoc, PortRefDoc};
use daedalus::prelude::LoadedHost;
use eidos_aruco::{
    ArucoDictionaryKind, IntrinsicsSigma, MultiTagPoseArgs, MultiTagPoseEstimator, PoseArgs,
    PoseUncertainty, RefinedPoseArgs, TagCornersArgs, TagPoseEstimator, multi_tag_covariance,
    multi_tag_covariance_with,
};
use eidos_core::{FrameLease, FrameLeaseCompat as _};
use eidos_daedalus::aruco::{
    CalibrationUncertainty, Dictionary, Lens, MultiTagPoseConfig, PoseConfig,
};
use eidos_daedalus::templates::{
    CameraInput, DetectorTemplate, MaskRoute, MultiTagPoseTemplate, SearchMode, StructuredInput,
    TrackedDetectorTemplate, TrackingOverrides, detector_document, detector_graph,
    detector_group_document, detector_group_document_for, detector_group_graph,
    detector_group_graph_for, ports, tracked_detector_graph,
};
use eidos_daedalus::types::{
    CameraCalibration, CameraExtrinsics, KnownTagPoses, KnownTagValue, MultiTagPose, Pose3,
    TagPoseSolutions, TagPoses, UnitQuaternion, Vector3,
};

/// A pinhole camera for the 640x400 synthetic scenes.
fn scene_camera() -> CameraCalibration {
    CameraCalibration {
        fx: 600.0,
        fy: 600.0,
        cx: 320.0,
        cy: 200.0,
        width: 640,
        height: 400,
        ..CameraCalibration::default()
    }
}

/// The scene's markers 3, 10 and 17 as known tags on a wall 2 m away.
fn scene_known_tags() -> KnownTagPoses {
    let tag = |id: u32, x: f64, y: f64| KnownTagValue {
        id,
        side: 0.1,
        reference_from_tag: Pose3 {
            translation: Vector3 { x, y, z: 2.0 },
            rotation: UnitQuaternion::default(),
        },
        placement_covariance: None,
        placement_sigma_m: None,
        placement_sigma_rad: None,
    };
    KnownTagPoses {
        tags: vec![tag(3, -0.6, 0.0), tag(10, -0.2, 0.1), tag(17, 0.2, 0.0)],
    }
}
use eidos_frame::pyramid::box_downscale_luma;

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
    let mut host = compile(&registry, detector_graph(&template).expect("graph"));
    let mut direct = DirectChain::new(kind);
    let mut detected = 0;
    // Twice over the frames, so pooled outputs and stage scratch are reused.
    for frame in frames.iter().chain(frames) {
        let half = half_level(frame);
        let expected = direct.run(frame, &half, template.route);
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
            detector_group_graph(dictionary).expect("group graph"),
        );
        let mut stages = compile(
            &registry,
            detector_graph(&DetectorTemplate::aruco(dictionary)).expect("graph"),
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
    let registry = registry();

    // Default: the node box-downscales the frame itself, like the
    // companion a Styx producer attaches.
    let mut host = compile(
        &registry,
        detector_graph(&DetectorTemplate::default()).expect("graph"),
    );
    let half = box_downscale_luma(&frame, 16).expect("downscale");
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
    let mut host = compile(&registry, detector_graph(&template).expect("graph"));
    let expected = DirectChain::new(kind).run(&frame, &frame, MaskRoute::Runs);
    assert_eq!(run_graph(&mut host, &frame), expected);
}

#[test]
fn pose_template_matches_the_pose_stage() {
    let kind = ArucoDictionaryKind::Aruco4x4_50;
    let pose = PoseConfig::default();
    let template = DetectorTemplate {
        pose: Some(pose),
        camera: CameraInput::Constant(scene_camera()),
        ..DetectorTemplate::default()
    };
    let registry = registry();
    let mut host = compile(&registry, detector_graph(&template).expect("graph"));
    let mut direct = DirectChain::new(kind);
    let mut estimator = TagPoseEstimator::new(pose.tag_size_m as f32);
    for frame in synthetic_frames(kind, &[3, 10, 17]) {
        let half = half_level(&frame);
        let expected = direct.run(&frame, &half, MaskRoute::Runs);
        let mut expected_poses = eidos_aruco::TagPoses::default();
        estimator
            .apply_refined_into(
                RefinedPoseArgs {
                    detections: &expected.detections,
                    corners: &expected.refined,
                    calibration: &scene_camera().calibration(),
                },
                &mut expected_poses,
            )
            .expect("pose");
        let actual = run_graph(&mut host, &frame);
        assert_eq!(actual, expected);
        let poses = host
            .host()
            .take::<TagPoses>(ports::POSES)
            .expect("take poses")
            .expect("poses output")
            .poses;
        assert!(!poses.items.is_empty());
        assert_eq!(poses, expected_poses);
        let solutions = host
            .host()
            .take::<TagPoseSolutions>(ports::POSE_SOLUTIONS)
            .expect("take solutions")
            .expect("solutions output")
            .solutions;
        let mut expected_solutions = eidos_aruco::TagPoseSolutions::default();
        estimator
            .apply_solutions_into(
                TagCornersArgs {
                    detections: &expected.detections,
                    corners: Some(&expected.refined),
                    calibration: &scene_camera().calibration(),
                },
                &mut expected_solutions,
            )
            .expect("solutions");
        assert_eq!(solutions, expected_solutions);
        for (solution, pose) in solutions.items.iter().zip(&poses.items) {
            assert_eq!(solution.tag_pose(), *pose);
        }
    }
}

#[test]
fn multi_tag_pose_template_matches_the_multi_tag_pose_stage() {
    let kind = ArucoDictionaryKind::Aruco4x4_50;
    let known_tags = scene_known_tags();
    let camera = CameraCalibration {
        lens: Lens::Fisheye,
        k1: -0.01,
        ..scene_camera()
    };
    let rig_extrinsics = CameraExtrinsics {
        rig_from_camera: Pose3 {
            translation: Vector3 {
                x: 0.2,
                y: 0.0,
                z: 0.4,
            },
            rotation: UnitQuaternion {
                w: 0.5f64.sqrt(),
                x: 0.0,
                y: 0.5f64.sqrt(),
                z: 0.0,
            },
        },
    };
    let config = MultiTagPoseConfig::default();
    // The camera comes from a held host input, the extrinsics are a
    // constant.
    let template = DetectorTemplate {
        multi_tag_pose: Some(MultiTagPoseTemplate {
            config,
            known_tags: known_tags.clone(),
            extrinsics: StructuredInput::Constant(rig_extrinsics),
        }),
        camera: CameraInput::GraphInput,
        ..DetectorTemplate::default()
    };
    let registry = registry();
    let mut host = compile(&registry, detector_graph(&template).expect("graph"));
    let mut direct = DirectChain::new(kind);
    host.host()
        .feed_typed(ports::CAMERA, Arc::new(camera))
        .expect("feed camera");
    let mut estimator =
        MultiTagPoseEstimator::new(known_tags.to_known_tags(), config.solver_config());
    let extrinsics = rig_extrinsics.extrinsics();
    let mut solved = 0;
    for frame in synthetic_frames(kind, &[3, 10, 17]) {
        let half = half_level(&frame);
        let expected = direct.run(&frame, &half, MaskRoute::Runs);
        let mut expected_pose = eidos_calibration::MultiTagPose::default();
        estimator
            .apply_into(
                MultiTagPoseArgs {
                    tags: TagCornersArgs {
                        detections: &expected.detections,
                        corners: Some(&expected.refined),
                        calibration: &camera.calibration(),
                    },
                    extrinsics: Some(&extrinsics),
                },
                &mut expected_pose,
            )
            .expect("multi-tag pose");
        let actual = run_graph(&mut host, &frame);
        assert_eq!(actual, expected);
        let pose = host
            .host()
            .take::<MultiTagPose>(ports::MULTI_TAG_POSE)
            .expect("take multi-tag pose")
            .expect("multi-tag pose output")
            .pose;
        assert_eq!(pose, expected_pose);
        // The frames place the markers anywhere, not on the known wall: the
        // pose rests on one tag seen head-on, whose mirror fits as well. It
        // is solved, reported with its alternative, and not valid.
        let ambiguous = pose.mirror == eidos_calibration::MirrorStatus::Ambiguous;
        assert_eq!(pose.reference_from_rig.is_some(), pose.valid || ambiguous);
        if ambiguous {
            let alternative = pose.alternative.expect("the mirror");
            assert!(alternative.reference_from_rig.is_some());
            assert!(!pose.valid);
        }
        solved += usize::from(pose.valid || ambiguous);
    }
    assert!(solved > 0, "the scene's tags should give a camera pose");
}

#[test]
fn pose_nodes_without_a_calibration_report_uncalibrated() {
    let kind = ArucoDictionaryKind::Aruco4x4_50;
    let template = DetectorTemplate {
        pose: Some(PoseConfig::default()),
        multi_tag_pose: Some(MultiTagPoseTemplate {
            config: MultiTagPoseConfig::default(),
            known_tags: scene_known_tags(),
            extrinsics: StructuredInput::None,
        }),
        ..DetectorTemplate::default()
    };
    // The same with a camera for another image size.
    let resized = DetectorTemplate {
        camera: CameraInput::Constant(CameraCalibration {
            width: 1280,
            height: 800,
            ..scene_camera()
        }),
        ..template.clone()
    };
    let registry = registry();
    for (template, status, name) in [
        (
            &template,
            eidos_aruco::CalibrationStatus::Uncalibrated,
            "uncalibrated",
        ),
        (
            &resized,
            eidos_aruco::CalibrationStatus::ImageSizeMismatch,
            "image_size_mismatch",
        ),
    ] {
        let mut host = compile(&registry, detector_graph(template).expect("graph"));
        for frame in synthetic_frames(kind, &[3, 10]) {
            let actual = run_graph(&mut host, &frame);
            assert!(!actual.detections.items.is_empty());
            let solutions = host
                .host()
                .take::<TagPoseSolutions>(ports::POSE_SOLUTIONS)
                .expect("take solutions")
                .expect("solutions output");
            assert_eq!(solutions.solutions.status, status);
            assert!(solutions.solutions.items.is_empty());
            let value = solutions.to_host_value();
            assert!(format!("{value:?}").contains(name), "{value:?}");
            let poses = host
                .host()
                .take::<TagPoses>(ports::POSES)
                .expect("take poses")
                .expect("poses output")
                .poses;
            assert!(poses.items.is_empty());
            let camera_pose = host
                .host()
                .take::<MultiTagPose>(ports::MULTI_TAG_POSE)
                .expect("take multi-tag pose")
                .expect("multi-tag pose output")
                .pose;
            assert_eq!(camera_pose.status, status);
            assert!(!camera_pose.valid);
        }
    }
}

#[test]
fn pose_without_refinement_reads_the_decoded_corners() {
    let kind = ArucoDictionaryKind::Aruco4x4_50;
    let pose = PoseConfig::default();
    let template = DetectorTemplate {
        refine: false,
        pose: Some(pose),
        camera: CameraInput::Constant(scene_camera()),
        ..DetectorTemplate::default()
    };
    let registry = registry();
    let graph = detector_graph(&template).expect("graph");
    assert!(
        !graph
            .nodes
            .iter()
            .any(|node| node.id.as_str() == eidos_daedalus::aruco::ids::REFINE),
        "pose alone adds no refine node"
    );
    let mut host = compile(&registry, graph);
    let mut direct = DirectChain::new(kind);
    let mut estimator = TagPoseEstimator::new(pose.tag_size_m as f32);
    for frame in synthetic_frames(kind, &[3, 10, 17]) {
        let half = half_level(&frame);
        let expected = direct.run(&frame, &half, MaskRoute::Runs);
        let expected_poses = estimator
            .apply(PoseArgs {
                detections: &expected.detections,
                calibration: &scene_camera().calibration(),
            })
            .expect("pose")
            .clone();
        let actual = run_graph(&mut host, &frame);
        assert_eq!(actual.detections, expected.detections);
        let poses = host
            .host()
            .take::<TagPoses>(ports::POSES)
            .expect("take poses")
            .expect("poses output")
            .poses;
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
        detector_document(&DetectorTemplate::default()).expect("document"),
        detector_group_document(Dictionary::Aruco4x4_50).expect("document"),
        detector_group_document_for(
            Dictionary::Aruco4x4_50,
            SearchMode::Tracked {
                full_search_every: 8,
            },
        )
        .expect("document"),
    ] {
        assert!(
            document
                .requires
                .iter()
                .any(|requirement| requirement.id == eidos_daedalus::PLUGIN_ID),
            "{:?}",
            document.requires
        );
        let json = serde_json::to_string(&document).expect("json");
        let parsed: GraphDoc = serde_json::from_str(&json).expect("parse");
        let mut host = compile(&registry, parsed.graph);
        let output = run_graph(&mut host, &frame);
        assert_eq!(output.detections.items.len(), output.refined.items.len());
    }
}

/// Markers of `kind` drawn rotated by the given angles (clockwise on
/// screen, 4x4 supersampled), with a white quiet zone on a grey background,
/// and each marker's outer corners in marker order: the marker's own
/// top-left, top-right, bottom-right and bottom-left corners.
fn rotated_marker_scene(
    kind: ArucoDictionaryKind,
    markers: &[(u32, f32, (f32, f32))],
    cell: f32,
) -> (FrameLease, Vec<(u32, [eidos_aruco::PointF; 4])>) {
    use eidos_test_fixtures::{FixtureSize, FrameFixture};
    let (width, height) = (640u32, 400u32);
    let dict = eidos_aruco::dictionary(kind);
    let cells = usize::from(dict.marker_size) + 2;
    let side = cells as f32 * cell;
    let half = side / 2.0;
    let placed: Vec<_> = markers
        .iter()
        .map(|&(id, degrees, centre)| {
            let grid = eidos_aruco::BitGrid::from_marker(dict, id, 0).expect("marker grid");
            let (sin, cos) = degrees.to_radians().sin_cos();
            (id, grid, sin, cos, centre)
        })
        .collect();
    let truth = placed
        .iter()
        .map(|(id, _, sin, cos, (cx, cy))| {
            let corners = [(0.0, 0.0), (side, 0.0), (side, side), (0.0, side)].map(|(u, v)| {
                let (du, dv) = (u - half, v - half);
                eidos_aruco::PointF {
                    x: cx + cos * du - sin * dv,
                    y: cy + sin * du + cos * dv,
                }
            });
            (*id, corners)
        })
        .collect();
    let mut frame = FrameFixture::new(FixtureSize { width, height })
        .build()
        .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data()[..width as usize].iter_mut().enumerate() {
                let mut sum = 0.0f32;
                for sy in 0..4 {
                    for sx in 0..4 {
                        let px = x as f32 + (sx as f32 + 0.5) / 4.0 - 0.5;
                        let py = y as f32 + (sy as f32 + 0.5) / 4.0 - 0.5;
                        let mut sample = 170.0;
                        for (_, grid, sin, cos, (cx, cy)) in &placed {
                            let (dx, dy) = (px - cx, py - cy);
                            let (u, v) = (cos * dx + sin * dy + half, -sin * dx + cos * dy + half);
                            let quiet = 2.0 * cell;
                            if u <= -quiet || v <= -quiet || u >= side + quiet || v >= side + quiet
                            {
                                continue;
                            }
                            sample = if u < 0.0 || v < 0.0 || u >= side || v >= side {
                                235.0
                            } else {
                                let (gx, gy) = ((u / cell) as usize, (v / cell) as usize);
                                let border =
                                    gx == 0 || gy == 0 || gx == cells - 1 || gy == cells - 1;
                                if !border && grid.bit(gx - 1, gy - 1) {
                                    235.0
                                } else {
                                    20.0
                                }
                            };
                        }
                        sum += sample;
                    }
                }
                *value = (sum / 16.0).round() as u8;
            }
        });
    (frame, truth)
}

#[track_caller]
fn assert_marker_order(
    corners: [eidos_aruco::PointF; 4],
    truth: [eidos_aruco::PointF; 4],
    tolerance: f32,
    what: &str,
) {
    for (i, (corner, expected)) in corners.iter().zip(truth).enumerate() {
        let distance = (corner.x - expected.x).hypot(corner.y - expected.y);
        assert!(
            distance <= tolerance,
            "{what}: corner {i} at {corner:?}, the marker's corner {i} is at {expected:?} \
             (all {corners:?}, truth {truth:?})"
        );
    }
}

#[test]
fn detector_outputs_report_corners_in_marker_order() {
    // Corner 0 of every output (the integer quads and sub-pixel corners of
    // `detections`, `refined_corners`) is the marker's own top-left corner,
    // then clockwise, at any rotation in the image.
    let registry = registry();
    for (kind, dictionary, ids) in [
        (
            ArucoDictionaryKind::AprilTag36h11,
            Dictionary::AprilTag36h11,
            [5u32, 120, 300],
        ),
        (
            ArucoDictionaryKind::Aruco4x4_50,
            Dictionary::Aruco4x4_50,
            [3, 10, 17],
        ),
    ] {
        let mut host = compile(
            &registry,
            detector_graph(&DetectorTemplate::aruco(dictionary)).expect("graph"),
        );
        for angles in [
            [0.0f32, 90.0, 180.0],
            [270.0, 23.0, 151.0],
            [45.0, 208.0, 333.0],
            [97.0, 266.0, 3.0],
        ] {
            let placements: Vec<_> = ids
                .iter()
                .zip(angles)
                .zip([(110.0, 200.0), (320.0, 200.0), (530.0, 200.0)])
                .map(|((&id, degrees), centre)| (id, degrees, centre))
                .collect();
            let (frame, truth) = rotated_marker_scene(kind, &placements, 9.0);
            let frame = Arc::new(with_half_level(frame));
            common::feed_frame(host.host(), ports::FRAME, &frame);
            let report = host.step().expect("tick");
            assert_eq!(report.faults, 0, "step faulted: {report:?}");
            let detections = host
                .host()
                .take::<eidos_daedalus::types::Detections>(ports::DETECTIONS)
                .expect("take detections")
                .expect("detections output");
            let refined = host
                .host()
                .take::<eidos_daedalus::types::RefinedCorners>(ports::REFINED_CORNERS)
                .expect("take refined")
                .expect("refined output")
                .corners;
            assert_eq!(
                detections.detections.items.len(),
                truth.len(),
                "{kind:?} {angles:?}: {:?}",
                detections.detections
            );
            let subpixel = detections.subpixel_corners().expect("sub-pixel corners");
            for (k, detection) in detections.detections.items.iter().enumerate() {
                let what = format!("{kind:?} {angles:?} id {}", detection.id);
                let (_, expected) = truth
                    .iter()
                    .find(|(id, _)| *id == detection.id)
                    .expect("a placed id");
                assert_eq!(detection.rotation, 0, "{what}");
                let integer = detection.quad.corners.map(|p| eidos_aruco::PointF {
                    x: p.x as f32,
                    y: p.y as f32,
                });
                // Corners from the half-size search are a pixel or two off at
                // 45 degrees; a wrong order would be a whole side (72 px) off.
                assert_marker_order(integer, *expected, 3.0, &format!("{what} integer"));
                assert_marker_order(
                    subpixel.items[k].corners,
                    *expected,
                    3.0,
                    &format!("{what} sub-pixel"),
                );
                assert_marker_order(
                    refined.items[k].corners,
                    *expected,
                    1.5,
                    &format!("{what} refined"),
                );
                assert_eq!(
                    refined.items[k].marker_order(detection.rotation),
                    refined.items[k].corners
                );
            }
        }
    }
}

/// `(id, refined corners as bits)` of an output, sorted: tracked frames
/// report their detections in window order.
fn detection_set(output: &common::Output) -> Vec<(u32, [[u32; 2]; 4])> {
    let mut set: Vec<_> = output
        .detections
        .items
        .iter()
        .zip(&output.refined.items)
        .map(|(d, r)| (d.id, r.corners.map(|p| [p.x.to_bits(), p.y.to_bits()])))
        .collect();
    set.sort();
    set
}

/// A tracked template whose windows threshold at the mask offset (7), as
/// full search does: tracked frames then report exactly what the full group
/// reports (the default windows are at offset 3 and may report more).
fn mask_offset_tracked(dictionary: Dictionary, full_search_every: u32) -> TrackedDetectorTemplate {
    TrackedDetectorTemplate {
        tracking: TrackingOverrides {
            window_threshold_offset: Some(7),
            ..TrackingOverrides::default()
        },
        ..TrackedDetectorTemplate::new(dictionary, full_search_every)
    }
}

#[test]
fn tracked_group_reports_what_the_full_group_reports() {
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
        // Markers drifting 3 px a frame: the windows follow them.
        let frames: Vec<Arc<FrameLease>> = (0..10)
            .map(|index| {
                Arc::new(with_half_level(marker_scene(
                    kind,
                    ids,
                    640,
                    400,
                    index * 3,
                    200 + index as u64,
                )))
            })
            .collect();
        let mut full = compile(
            &registry,
            detector_group_graph_for(dictionary, SearchMode::Full).expect("full"),
        );
        let mut tracked = compile(
            &registry,
            tracked_detector_graph(&mask_offset_tracked(dictionary, 4)).expect("tracked"),
        );
        for (index, frame) in frames.iter().enumerate() {
            let expected = run_graph(&mut full, frame);
            let actual = run_graph(&mut tracked, frame);
            assert_eq!(
                expected.detections.items.len(),
                ids.len(),
                "{kind:?} {index}"
            );
            assert_eq!(
                detection_set(&actual),
                detection_set(&expected),
                "{kind:?} frame {index}"
            );
        }
    }
}

/// The committed 16h5 webcam stills (`testing/aruco16h5_webcam_cases`):
/// a fresh tracked group searches the first frame in full and reports what
/// the full group reports; the same still again is a tracked frame (windows
/// only, then the coarse pass) and still reports every detection of the full
/// group. Over the stills the coarse pass adds detections.
#[test]
fn tracked_group_matches_full_search_on_the_webcam_stills() {
    let registry = registry();
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testing/aruco16h5_webcam_cases");
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .expect("webcam cases")
        .filter_map(|entry| {
            let name = entry.ok()?.file_name().into_string().ok()?;
            name.strip_suffix(".pgm").map(str::to_owned)
        })
        .collect();
    names.sort();
    assert!(names.len() >= 70, "{} cases", names.len());
    let mut full = compile(
        &registry,
        detector_group_graph_for(Dictionary::AprilTag16h5, SearchMode::Full).expect("full"),
    );
    // The full group's reports, one still after the other through one graph.
    let cases: Vec<_> = names
        .iter()
        .enumerate()
        .map(|(index, name)| {
            let frame = Arc::new(with_half_level(webcam_case(name, index as u64 + 1)));
            let expected = run_graph(&mut full, &frame);
            (name, frame, expected)
        })
        .collect();
    // Each still gets a fresh tracked group, so the stills are independent.
    let coarse_added = std::sync::atomic::AtomicUsize::new(0);
    for_each_parallel(&cases, |_, (name, frame, expected)| {
        // Room for every tag of a still (some hold more than the default 32
        // tracks), so the tracked frame searches every one.
        let mut template = mask_offset_tracked(Dictionary::AprilTag16h5, 8);
        template.tracking.max_tracks = Some(64);
        let mut tracked = compile(
            &registry,
            tracked_detector_graph(&template).expect("tracked"),
        );
        let expected = detection_set(expected);
        for pass in ["full search", "tracked frame"] {
            let actual = detection_set(&run_graph(&mut tracked, frame));
            for detection in &expected {
                assert!(actual.contains(detection), "{name}: {pass}: {detection:?}");
            }
            // The coarse pass runs on the first tracked frame after a full
            // search: the second pass.
            if pass == "tracked frame" {
                coarse_added.fetch_add(
                    actual.len() - expected.len(),
                    std::sync::atomic::Ordering::Relaxed,
                );
            }
        }
    });
    let coarse_added = coarse_added.into_inner();
    assert!(
        coarse_added > 0,
        "the coarse pass added nothing on the stills"
    );
    let found: usize = cases
        .iter()
        .map(|(_, _, expected)| expected.detections.items.len())
        .sum();
    assert!(found > names.len(), "{found} detections on the stills");
}

/// The tracked graph takes the same pose and multi-tag pose tails as the stage
/// template, and on drifting markers they report what the full-search
/// graph's tails report (detection order aside).
#[test]
fn tracked_template_takes_the_pose_tails() {
    let kind = ArucoDictionaryKind::Aruco4x4_50;
    let pose = PoseConfig::default();
    let multi_tag_pose = MultiTagPoseTemplate {
        config: MultiTagPoseConfig::default(),
        known_tags: scene_known_tags(),
        extrinsics: StructuredInput::None,
    };
    let registry = registry();
    let mut full = compile(
        &registry,
        detector_graph(&DetectorTemplate {
            pose: Some(pose),
            multi_tag_pose: Some(multi_tag_pose.clone()),
            camera: CameraInput::Constant(scene_camera()),
            ..DetectorTemplate::default()
        })
        .expect("full graph"),
    );
    let mut tracked = compile(
        &registry,
        tracked_detector_graph(&TrackedDetectorTemplate {
            pose: Some(pose),
            multi_tag_pose: Some(multi_tag_pose),
            camera: CameraInput::Constant(scene_camera()),
            ..mask_offset_tracked(Dictionary::Aruco4x4_50, 4)
        })
        .expect("tracked graph"),
    );
    let poses_of = |host: &mut LoadedHost| {
        let mut poses = host
            .host()
            .take::<TagPoses>(ports::POSES)
            .expect("take poses")
            .expect("poses output")
            .poses
            .items;
        poses.sort_by_key(|pose| pose.id);
        let camera_pose = host
            .host()
            .take::<MultiTagPose>(ports::MULTI_TAG_POSE)
            .expect("take multi-tag pose")
            .expect("multi-tag pose output")
            .pose;
        (poses, camera_pose)
    };
    let mut solved = 0;
    for index in 0..8 {
        let frame = Arc::new(with_half_level(marker_scene(
            kind,
            &[3, 10, 17],
            640,
            400,
            index * 3,
            300 + index as u64,
        )));
        let expected = run_graph(&mut full, &frame);
        let (expected_poses, expected_camera_pose) = poses_of(&mut full);
        let actual = run_graph(&mut tracked, &frame);
        let (poses, camera_pose) = poses_of(&mut tracked);
        assert_eq!(
            detection_set(&actual),
            detection_set(&expected),
            "frame {index}"
        );
        assert_eq!(poses.len(), expected_poses.len(), "frame {index}");
        for (a, b) in poses.iter().zip(&expected_poses) {
            assert_eq!(a.id, b.id);
            for k in 0..3 {
                assert!(
                    (a.translation[k] - b.translation[k]).abs() < 1e-5,
                    "frame {index}"
                );
            }
        }
        assert_eq!(
            camera_pose.valid, expected_camera_pose.valid,
            "frame {index}"
        );
        let (t, e) = (
            camera_pose.reference_from_camera.translation,
            expected_camera_pose.reference_from_camera.translation,
        );
        assert!(
            (t.x - e.x).abs() < 1e-6 && (t.y - e.y).abs() < 1e-6 && (t.z - e.z).abs() < 1e-6,
            "frame {index}: {t:?} vs {e:?}"
        );
        solved += usize::from(camera_pose.valid);
    }
    assert!(solved > 0, "the scene's tags should give a camera pose");
}

/// `graph` without its `refined_corners` wires into the pose and multi-tag
/// pose nodes: the pose nodes then see `detections` alone.
fn without_refined_wires(mut graph: GraphBody) -> GraphBody {
    let pose_nodes: Vec<u32> = graph
        .nodes
        .iter()
        .enumerate()
        .filter(|(_, node)| {
            let id = node.id.as_str();
            id == eidos_daedalus::ids::POSE || id == eidos_daedalus::ids::MULTI_TAG_POSE
        })
        .map(|(index, _)| index as u32)
        .collect();
    assert_eq!(pose_nodes.len(), 2, "the graph has both pose tails");
    let before = graph.edges.len();
    graph
        .edges
        .retain(|edge| !(pose_nodes.contains(&edge.to.node) && edge.to.port == "refined_corners"));
    assert_eq!(graph.edges.len(), before - 2, "both refined wires removed");
    graph
}

/// The wiring trap of 2026-12-09 (a tracked detector's `detections` wired
/// to `multi_tag_pose` without its `refined_corners`, which then solved
/// from the unrefined sub-pixel quads, 3 degrees off on a two-tag frame):
/// the detections now carry the detector's refined corners, so a graph
/// wired with `detections` alone gives exactly the poses of the fully wired
/// graph, and `camera_pose.corners` says which corners were read (the
/// staged detector's pose tails read the refine node's detections, so the
/// same holds there).
#[test]
fn pose_tails_wired_with_detections_alone_read_the_refined_corners() {
    use eidos_daedalus::types::CornerSource;
    let kind = ArucoDictionaryKind::Aruco4x4_50;
    let pose = PoseConfig::default();
    let multi_tag_pose = MultiTagPoseTemplate {
        config: MultiTagPoseConfig::default(),
        known_tags: scene_known_tags(),
        extrinsics: StructuredInput::None,
    };
    let tracked_template = TrackedDetectorTemplate {
        pose: Some(pose),
        multi_tag_pose: Some(multi_tag_pose.clone()),
        camera: CameraInput::Constant(scene_camera()),
        ..mask_offset_tracked(Dictionary::Aruco4x4_50, 4)
    };
    let registry = registry();
    let tracked = tracked_detector_graph(&tracked_template).expect("tracked graph");
    let mut wired = compile(&registry, tracked.clone());
    let mut unwired = compile(&registry, without_refined_wires(tracked));
    let mut staged = compile(
        &registry,
        without_refined_wires(
            detector_graph(&DetectorTemplate {
                pose: Some(pose),
                multi_tag_pose: Some(multi_tag_pose),
                camera: CameraInput::Constant(scene_camera()),
                ..DetectorTemplate::default()
            })
            .expect("staged graph"),
        ),
    );
    let outputs_of = |host: &mut LoadedHost| {
        let poses = host
            .host()
            .take::<TagPoses>(ports::POSES)
            .expect("take poses")
            .expect("poses output");
        let camera_pose = host
            .host()
            .take::<MultiTagPose>(ports::MULTI_TAG_POSE)
            .expect("take multi-tag pose")
            .expect("multi-tag pose output");
        (poses, camera_pose)
    };
    let mut solved = 0;
    for index in 0..8 {
        let frame = Arc::new(with_half_level(marker_scene(
            kind,
            &[3, 10, 17],
            640,
            400,
            index * 3,
            500 + index as u64,
        )));
        let expected = run_graph(&mut wired, &frame);
        let (expected_poses, expected_camera_pose) = outputs_of(&mut wired);
        let actual = run_graph(&mut unwired, &frame);
        let (poses, camera_pose) = outputs_of(&mut unwired);
        assert_eq!(actual, expected, "frame {index}");
        assert_eq!(poses.poses, expected_poses.poses, "frame {index}");
        assert_eq!(poses.corners, expected_poses.corners, "frame {index}");
        assert_eq!(camera_pose.pose, expected_camera_pose.pose, "frame {index}");
        assert_eq!(camera_pose.covariance, expected_camera_pose.covariance);
        assert_eq!(expected_camera_pose.corners, CornerSource::Connected);
        assert_eq!(camera_pose.corners, CornerSource::Refined, "frame {index}");
        solved += usize::from(camera_pose.pose.valid);

        run_graph(&mut staged, &frame);
        let (_, staged_camera_pose) = outputs_of(&mut staged);
        assert_eq!(staged_camera_pose.corners, CornerSource::Refined);
    }
    assert!(solved > 0, "the scene's tags should give a camera pose");
}

/// A real frame of 16h5 tags on a wall (`testing/apriltag16h5_wall`): the
/// tracked template, with example tracking settings, reports
/// on a full search and the tracked frames after it exactly what the
/// tracked detector built from its default parameters reports, the three
/// tags of the frame included. With the 36h11 family the same graph reports
/// no detection and no rejection: no quad of another family decodes, so
/// nothing reaches validation, which is how a family mismatch shows.
#[test]
fn tracked_template_matches_the_default_detector_on_a_real_frame() {
    use eidos_core::catalog::OpParams;
    use eidos_detectors::aruco::{TrackedTagArgs, TrackedTagOutput};
    use eidos_detectors::catalog::TrackedDetectorParams;

    let registry = registry();
    let template = |dictionary| TrackedDetectorTemplate {
        tracking: TrackingOverrides {
            loss_full_search_after: Some(0),
            margin_growth_misses: Some(6),
            ..TrackingOverrides::default()
        },
        ..TrackedDetectorTemplate::new(dictionary, 8)
    };
    let mut graph = compile(
        &registry,
        tracked_detector_graph(&template(Dictionary::AprilTag16h5)).expect("16h5"),
    );
    let mut other_family = compile(
        &registry,
        tracked_detector_graph(&template(Dictionary::AprilTag36h11)).expect("36h11"),
    );
    let mut params = TrackedDetectorParams::from_params(&[]);
    params.dictionary = ArucoDictionaryKind::AprilTag16h5;
    params.full_search_every = 8;
    let mut direct = params.detector();
    // Match the staged Daedalus graph's adaptive-mean `aruco.mask_prep_runs` nodes.
    direct.set_full_tile_extrema(None);
    let mut out = TrackedTagOutput::default();
    for pass in 0..4u64 {
        let frame = Arc::new(with_half_level(testing_pgm(
            "apriltag16h5_wall/wall.pgm",
            pass + 1,
        )));
        let level = half_level(&frame);
        direct
            .apply_into(
                TrackedTagArgs {
                    frame: (&*frame).into(),
                    level: (&level).into(),
                },
                &mut out,
            )
            .expect("direct");
        let expected: Vec<(u32, [[u32; 2]; 4])> = out
            .validated
            .kept
            .items
            .iter()
            .zip(&out.refined.items)
            .map(|(detection, refined)| {
                (
                    detection.id,
                    refined
                        .corners
                        .map(|corner| [corner.x.to_bits(), corner.y.to_bits()]),
                )
            })
            .collect();
        let output = run_graph(&mut graph, &frame);
        let actual: Vec<(u32, [[u32; 2]; 4])> = output
            .detections
            .items
            .iter()
            .zip(&output.refined.items)
            .map(|(detection, refined)| {
                (
                    detection.id,
                    refined
                        .corners
                        .map(|corner| [corner.x.to_bits(), corner.y.to_bits()]),
                )
            })
            .collect();
        assert_eq!(actual, expected, "pass {pass}");
        let mut ids: Vec<u32> = actual.iter().map(|(id, _)| *id).collect();
        ids.sort_unstable();
        ids.dedup();
        for id in [1, 3, 5] {
            assert!(ids.contains(&id), "pass {pass}: tag {id} in {ids:?}");
        }
        let other = run_graph(&mut other_family, &frame);
        assert!(
            other.detections.items.is_empty(),
            "pass {pass}: 36h11 detections"
        );
        assert!(other.rejected.is_empty(), "pass {pass}: 36h11 rejections");
    }
}

/// A covariance as the output convention: a left perturbation in the pose's
/// target frame (see `eidos_aruco::left_perturbation_covariance`).
fn left(
    covariance: eidos_aruco::PoseCovarianceMatrix,
    pose: &eidos_calibration::Se3Transform,
) -> eidos_aruco::PoseCovarianceMatrix {
    let t = pose.translation;
    eidos_aruco::left_perturbation_covariance(&covariance, [t.x, t.y, t.z])
}

/// The uncertainty a `calibration_uncertainty` setting means for the tests.
fn uncertainty_for(setting: CalibrationUncertainty) -> PoseUncertainty {
    match setting {
        CalibrationUncertainty::FromCalibration | CalibrationUncertainty::Estimated => {
            PoseUncertainty::default()
        }
        CalibrationUncertainty::Known => PoseUncertainty {
            intrinsics: Some(IntrinsicsSigma::known()),
            ..PoseUncertainty::default()
        },
        CalibrationUncertainty::Custom => PoseUncertainty {
            intrinsics: Some(IntrinsicsSigma {
                fx: 3.0,
                fy: 3.0,
                cx: 5.0,
                cy: 5.0,
                distortion: [0.01; 8],
                covariance: None,
            }),
            ..PoseUncertainty::default()
        },
    }
}

#[test]
fn pose_covariances_are_the_stage_covariances_with_the_configured_uncertainty() {
    let kind = ArucoDictionaryKind::Aruco4x4_50;
    for setting in [
        CalibrationUncertainty::Estimated,
        CalibrationUncertainty::Known,
        CalibrationUncertainty::Custom,
    ] {
        let pose = PoseConfig {
            calibration_uncertainty: setting,
            focal_sigma_px: 3.0,
            principal_sigma_px: 5.0,
            distortion_sigma: 0.01,
            ..PoseConfig::default()
        };
        let uncertainty = uncertainty_for(setting);
        let template = DetectorTemplate {
            pose: Some(pose),
            camera: CameraInput::Constant(scene_camera()),
            ..DetectorTemplate::default()
        };
        let registry = registry();
        let mut host = compile(&registry, detector_graph(&template).expect("graph"));
        let mut direct = DirectChain::new(kind);
        let mut estimator = TagPoseEstimator::new(pose.tag_size_m as f32);
        let calibration = scene_camera().calibration();
        let mut covered = 0;
        for frame in synthetic_frames(kind, &[3, 10, 17]) {
            let half = half_level(&frame);
            let expected = direct.run(&frame, &half, MaskRoute::Runs);
            run_graph(&mut host, &frame);
            let solutions = host
                .host()
                .take::<TagPoseSolutions>(ports::POSE_SOLUTIONS)
                .expect("take solutions")
                .expect("solutions output");
            let mut expected_solutions = eidos_aruco::TagPoseSolutions::default();
            estimator
                .apply_solutions_into(
                    TagCornersArgs {
                        detections: &expected.detections,
                        corners: Some(&expected.refined),
                        calibration: &calibration,
                    },
                    &mut expected_solutions,
                )
                .expect("solutions");
            assert_eq!(solutions.solutions, expected_solutions);
            let expected_covariances: Vec<_> = expected_solutions
                .items
                .iter()
                .map(|item| {
                    item.covariance_best_with(
                        &calibration,
                        pose.tag_size_m as f32,
                        item.residual_corner_sigma_px(),
                        &uncertainty,
                    )
                    .map(|c| left(c, &item.camera_from_tag_best()))
                })
                .collect();
            assert_eq!(solutions.covariances, expected_covariances, "{setting:?}");
            if setting == CalibrationUncertainty::Estimated {
                // The default is the library's own covariance_best.
                for (item, covariance) in
                    expected_solutions.items.iter().zip(&solutions.covariances)
                {
                    assert_eq!(
                        *covariance,
                        item.covariance_best(
                            &calibration,
                            pose.tag_size_m as f32,
                            item.residual_corner_sigma_px()
                        )
                        .map(|c| left(c, &item.camera_from_tag_best()))
                    );
                }
            }
            covered += solutions.covariances.iter().flatten().count();
        }
        assert!(
            covered > 0,
            "{setting:?}: the scene should give covariances"
        );
    }
}

#[test]
fn multi_tag_covariance_is_the_stage_covariance_with_the_configured_uncertainty() {
    let kind = ArucoDictionaryKind::Aruco4x4_50;
    let known_tags = scene_known_tags();
    let camera = CameraCalibration {
        lens: Lens::Fisheye,
        k1: -0.01,
        ..scene_camera()
    };
    let calibration = camera.calibration();
    let rig = CameraExtrinsics {
        rig_from_camera: Pose3 {
            translation: Vector3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            rotation: UnitQuaternion {
                w: 1.0,
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        },
    };
    let extrinsics = rig.extrinsics();
    for setting in [
        CalibrationUncertainty::Estimated,
        CalibrationUncertainty::Known,
    ] {
        // The markers are not on the known wall (one head-on inlier tag):
        // odds of 1 keep the pose whose mirror fits as well.
        let config = MultiTagPoseConfig {
            calibration_uncertainty: setting,
            mirror_odds: 1.0,
            ..MultiTagPoseConfig::default()
        };
        let template = DetectorTemplate {
            multi_tag_pose: Some(MultiTagPoseTemplate {
                config,
                known_tags: known_tags.clone(),
                extrinsics: StructuredInput::Constant(rig),
            }),
            camera: CameraInput::GraphInput,
            ..DetectorTemplate::default()
        };
        let registry = registry();
        let mut host = compile(&registry, detector_graph(&template).expect("graph"));
        host.host()
            .feed_typed(ports::CAMERA, Arc::new(camera))
            .expect("feed camera");
        let mut direct = DirectChain::new(kind);
        let mut estimator =
            MultiTagPoseEstimator::new(known_tags.to_known_tags(), config.solver_config());
        let mut solved = 0;
        for frame in synthetic_frames(kind, &[3, 10, 17]) {
            let half = half_level(&frame);
            let expected = direct.run(&frame, &half, MaskRoute::Runs);
            let mut expected_pose = eidos_calibration::MultiTagPose::default();
            estimator
                .apply_into(
                    MultiTagPoseArgs {
                        tags: TagCornersArgs {
                            detections: &expected.detections,
                            corners: Some(&expected.refined),
                            calibration: &calibration,
                        },
                        extrinsics: Some(&extrinsics),
                    },
                    &mut expected_pose,
                )
                .expect("multi-tag pose");
            run_graph(&mut host, &frame);
            let output = host
                .host()
                .take::<MultiTagPose>(ports::MULTI_TAG_POSE)
                .expect("take multi-tag pose")
                .expect("multi-tag pose output");
            assert_eq!(output.pose, expected_pose);
            let known =
                eidos_calibration::KnownTagPoses::new(known_tags.to_known_tags().tags.clone());
            let expected_covariance = if expected_pose.valid {
                let sigma = expected_pose.corner_sigma_px();
                let camera_from_reference = match setting {
                    CalibrationUncertainty::Known => multi_tag_covariance_with(
                        &expected_pose,
                        &known,
                        &calibration,
                        sigma,
                        &uncertainty_for(setting),
                    ),
                    _ => multi_tag_covariance(&expected_pose, &known, &calibration, sigma),
                };
                // The output is reference_from_camera's.
                camera_from_reference.map(|covariance| {
                    left(
                        eidos_estimation::reference_pose_covariance(
                            &covariance,
                            &expected_pose.reference_from_camera,
                        ),
                        &expected_pose.reference_from_camera,
                    )
                })
            } else {
                None
            };
            assert_eq!(output.covariance, expected_covariance, "{setting:?}");
            solved += usize::from(expected_pose.valid);
        }
        assert!(solved > 0, "the scene should give a joint pose");
    }
}

/// The camera's own uncertainty drives the covariance: absent is estimated,
/// `known` is exact, and a `solved` camera's covariance (given as a JSON
/// string, the consumer's form) is the one the fit reported.
#[test]
fn camera_uncertainty_drives_the_pose_covariance() {
    let kind = ArucoDictionaryKind::Aruco4x4_50;
    let base = CameraCalibration {
        lens: Lens::Fisheye,
        ..scene_camera()
    };
    let n = 8;
    let mut covariance_values = vec![0.0f64; n * n];
    for k in 0..n {
        covariance_values[k * n + k] = 1.0 + k as f64;
    }
    // The solved camera: fx and fy sigmas, the covariance (as a string).
    let mut solved_covariance = [0.0f64; 64];
    solved_covariance.copy_from_slice(&covariance_values);
    let solved = CameraCalibration {
        uncertainty: Some(eidos_daedalus::types::CameraUncertainty {
            kind: eidos_daedalus::types::UncertaintyKind::Solved,
            rms_px: 0.3,
            views: 60,
            sigma_fx: 1.0,
            sigma_fy: 1.0,
            sigma_cx: 2.0,
            sigma_cy: 2.0,
            sigma_distortion: [0.1, 0.1, 0.1, 0.1, 0.0],
            distortion_count: 4,
            covariance: {
                let mut full = [0.0f64; 81];
                full[..n * n].copy_from_slice(&covariance_values);
                full
            },
            covariance_count: 64,
        }),
        ..base
    };
    let known = CameraCalibration {
        uncertainty: Some(eidos_daedalus::types::CameraUncertainty {
            kind: eidos_daedalus::types::UncertaintyKind::Known,
            ..Default::default()
        }),
        ..base
    };
    let calibration = base.calibration();
    let solved_sigma = IntrinsicsSigma::from_fit(
        eidos_aruco::LensModel::Fisheye,
        1.0,
        1.0,
        2.0,
        2.0,
        &[0.1, 0.1, 0.1, 0.1],
        Some(&covariance_values),
    )
    .expect("a sigma");
    let cases: [(Option<CameraCalibration>, PoseUncertainty); 3] = [
        (Some(base), PoseUncertainty::default()),
        (
            Some(known),
            PoseUncertainty {
                intrinsics: Some(IntrinsicsSigma::known()),
                ..PoseUncertainty::default()
            },
        ),
        (
            Some(solved),
            PoseUncertainty {
                intrinsics: Some(solved_sigma),
                ..PoseUncertainty::default()
            },
        ),
    ];
    for (case, (camera, uncertainty)) in cases.into_iter().enumerate() {
        let camera = camera.expect("a camera");
        let pose = PoseConfig::default();
        let template = DetectorTemplate {
            pose: Some(pose),
            camera: CameraInput::Constant(camera),
            ..DetectorTemplate::default()
        };
        let registry = registry();
        let mut host = compile(&registry, detector_graph(&template).expect("graph"));
        let mut direct = DirectChain::new(kind);
        let mut estimator = TagPoseEstimator::new(pose.tag_size_m as f32);
        let mut covered = 0;
        for frame in synthetic_frames(kind, &[3, 10, 17]) {
            let half = half_level(&frame);
            let expected = direct.run(&frame, &half, MaskRoute::Runs);
            run_graph(&mut host, &frame);
            let solutions = host
                .host()
                .take::<TagPoseSolutions>(ports::POSE_SOLUTIONS)
                .expect("take solutions")
                .expect("solutions output");
            let mut expected_solutions = eidos_aruco::TagPoseSolutions::default();
            estimator
                .apply_solutions_into(
                    TagCornersArgs {
                        detections: &expected.detections,
                        corners: Some(&expected.refined),
                        calibration: &calibration,
                    },
                    &mut expected_solutions,
                )
                .expect("solutions");
            let expected_covariances: Vec<_> = expected_solutions
                .items
                .iter()
                .map(|item| {
                    item.covariance_best_with(
                        &calibration,
                        pose.tag_size_m as f32,
                        item.residual_corner_sigma_px(),
                        &uncertainty,
                    )
                    .map(|c| left(c, &item.camera_from_tag_best()))
                })
                .collect();
            assert_eq!(solutions.covariances, expected_covariances, "case {case}");
            covered += solutions.covariances.iter().flatten().count();
        }
        assert!(covered > 0);
    }
}

/// The calibration's JSON: the old form (no `uncertainty`) parses as an
/// estimated camera, and the consumer's form, with the covariance as an
/// array or as a JSON string of the array, parses to the same value.
#[test]
fn camera_calibration_json_accepts_the_uncertainty_forms() {
    let old: CameraCalibration = serde_json::from_str(
        r#"{"lens": "fisheye", "fx": 600.0, "fy": 600.0, "cx": 320.0, "cy": 200.0,
            "k1": -0.01, "width": 640, "height": 400}"#,
    )
    .expect("old form");
    assert!(old.uncertainty.is_none());
    // An 8 x 8 diagonal covariance, row-major (4 intrinsics, 4 coefficients).
    let cov = {
        let mut values = vec!["0.0".to_owned(); 64];
        for k in 0..8 {
            values[k * 8 + k] = "1.0".to_owned();
        }
        format!("[{}]", values.join(","))
    };
    let array_form = format!(
        r#"{{"lens": "fisheye", "fx": 600.0, "fy": 600.0, "cx": 320.0, "cy": 200.0,
            "k1": -0.01, "width": 640, "height": 400,
            "uncertainty": {{"kind": "solved", "rms_px": 0.3, "views": 60,
              "sigma": {{"fx": 1.0, "fy": 1.0, "cx": 2.0, "cy": 2.0, "distortion": [0.1, 0.1, 0.1, 0.1]}},
              "covariance": {cov}}}}}"#
    );
    let string_form = format!(
        r#"{{"lens": "fisheye", "fx": 600.0, "fy": 600.0, "cx": 320.0, "cy": 200.0,
            "k1": -0.01, "width": 640, "height": 400,
            "uncertainty": {{"kind": "solved", "rms_px": 0.3, "views": 60,
              "sigma": {{"fx": 1.0, "fy": 1.0, "cx": 2.0, "cy": 2.0, "distortion": [0.1, 0.1, 0.1, 0.1]}},
              "covariance": "{cov}"}}}}"#
    );
    let from_array: CameraCalibration = serde_json::from_str(&array_form).expect("array form");
    let from_string: CameraCalibration = serde_json::from_str(&string_form).expect("string form");
    assert_eq!(from_array, from_string);
    assert_eq!(
        from_array
            .uncertainty
            .expect("uncertainty")
            .covariance_count,
        64
    );
    // A distortion list of the wrong length for the lens is an error.
    let wrong = array_form
        .replace(
            r#""distortion": [0.1, 0.1, 0.1, 0.1]"#,
            r#""distortion": [0.1, 0.1]"#,
        )
        .replace(&format!(r#""covariance": {cov}"#), r#""covariance": []"#);
    let parsed: CameraCalibration = serde_json::from_str(&wrong).expect("parses");
    assert!(
        parsed
            .uncertainty
            .expect("uncertainty")
            .intrinsics(eidos_aruco::LensModel::Fisheye, &parsed.calibration())
            .is_err()
    );
}

/// The pose output's covariances: each pose carries its solution's
/// `camera_from_tag` covariance, and the alternative's, at the library's
/// defaults.
#[test]
fn pose_output_covariances_are_the_library_defaults() {
    let kind = ArucoDictionaryKind::Aruco4x4_50;
    let pose = PoseConfig::default();
    let calibration = scene_camera().calibration();
    let template = DetectorTemplate {
        pose: Some(pose),
        camera: CameraInput::Constant(scene_camera()),
        ..DetectorTemplate::default()
    };
    let registry = registry();
    let mut host = compile(&registry, detector_graph(&template).expect("graph"));
    let mut direct = DirectChain::new(kind);
    let mut estimator = TagPoseEstimator::new(pose.tag_size_m as f32);
    let mut covered = 0;
    for frame in synthetic_frames(kind, &[3, 10, 17]) {
        let half = half_level(&frame);
        let expected = direct.run(&frame, &half, MaskRoute::Runs);
        run_graph(&mut host, &frame);
        let poses = host
            .host()
            .take::<TagPoses>(ports::POSES)
            .expect("take poses")
            .expect("poses output");
        let mut expected_solutions = eidos_aruco::TagPoseSolutions::default();
        estimator
            .apply_solutions_into(
                TagCornersArgs {
                    detections: &expected.detections,
                    corners: Some(&expected.refined),
                    calibration: &calibration,
                },
                &mut expected_solutions,
            )
            .expect("solutions");
        assert_eq!(poses.covariances.len(), poses.poses.items.len());
        for (index, item) in expected_solutions.items.iter().enumerate() {
            let sigma = item.residual_corner_sigma_px();
            assert_eq!(
                poses.covariances[index],
                item.covariance_best(&calibration, pose.tag_size_m as f32, sigma)
                    .map(|c| left(c, &item.camera_from_tag_best())),
                "tag {index}"
            );
        }
        covered += poses.covariances.iter().flatten().count();
    }
    assert!(covered > 0, "the scene should give pose covariances");
}

/// Camera calibrations round-trip through their JSON form, with and without
/// an uncertainty.
#[test]
fn camera_calibration_round_trips_through_json() {
    let mut camera = scene_camera();
    let text = serde_json::to_string(&camera).expect("serialize");
    let back: CameraCalibration = serde_json::from_str(&text).expect("parse");
    assert_eq!(back, camera);
    camera.uncertainty = Some(eidos_daedalus::types::CameraUncertainty {
        kind: eidos_daedalus::types::UncertaintyKind::Known,
        ..Default::default()
    });
    let text = serde_json::to_string(&camera).expect("serialize");
    let back: CameraCalibration = serde_json::from_str(&text).expect("parse");
    assert_eq!(back, camera);
}

#[test]
fn a_layout_tags_placement_reaches_the_joint_covariance_through_the_node() {
    // The node's joint covariance with the layout's placement covariance
    // (the sigma shorthand on every tag) is larger in translation than with
    // the exact layout, and the same frame gives the same pose.
    let kind = ArucoDictionaryKind::Aruco4x4_50;
    let camera = CameraCalibration {
        lens: Lens::Fisheye,
        k1: -0.01,
        ..scene_camera()
    };
    let rig = CameraExtrinsics {
        rig_from_camera: Pose3 {
            translation: Vector3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            rotation: UnitQuaternion {
                w: 1.0,
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        },
    };
    let exact = scene_known_tags();
    let mut placed = scene_known_tags();
    for tag in &mut placed.tags {
        tag.placement_sigma_m = Some(0.05);
    }
    let mut covariances = Vec::new();
    for known_tags in [exact, placed] {
        // One head-on inlier tag (the markers are not on the known wall):
        // odds of 1 keep the pose whose mirror fits as well.
        let config = MultiTagPoseConfig {
            mirror_odds: 1.0,
            ..MultiTagPoseConfig::default()
        };
        let template = DetectorTemplate {
            multi_tag_pose: Some(MultiTagPoseTemplate {
                config,
                known_tags,
                extrinsics: StructuredInput::Constant(rig),
            }),
            camera: CameraInput::GraphInput,
            ..DetectorTemplate::default()
        };
        let registry = registry();
        let mut host = compile(&registry, detector_graph(&template).expect("graph"));
        host.host()
            .feed_typed(ports::CAMERA, Arc::new(camera))
            .expect("feed camera");
        let frame = synthetic_frames(kind, &[3]).remove(0);
        run_graph(&mut host, &frame);
        let output = host
            .host()
            .take::<MultiTagPose>(ports::MULTI_TAG_POSE)
            .expect("take multi-tag pose")
            .expect("multi-tag pose output");
        assert!(output.pose.valid, "the frame should be posed");
        covariances.push(output.covariance.expect("a covariance"));
    }
    let (exact, placed) = (covariances[0], covariances[1]);
    // The tag's 5 cm placement sigma adds to each translation variance
    // (absolutely: the head-on tag's covariance is mostly its mirror's
    // spread, the mixture of the two poses).
    for k in 3..6 {
        assert!(
            placed[k][k] > exact[k][k] + 0.25 * 0.05 * 0.05,
            "translation {k}: placed {} not above exact {}",
            placed[k][k],
            exact[k][k]
        );
    }
}

/// `"lens": "unknown"` parses to `Lens::Unknown` (no hint to the
/// self-calibration), reads as pinhole to the solvers, and keeps its name.
#[test]
fn camera_calibration_json_accepts_an_unknown_lens() {
    let camera: CameraCalibration =
        serde_json::from_str(r#"{"fx": 0, "fy": 0, "lens": "unknown"}"#).expect("unknown lens");
    assert_eq!(camera.lens, Lens::Unknown);
    assert_eq!(camera.lens.name(), "unknown");
    assert_eq!(camera.lens.lens_model(), eidos_aruco::LensModel::Pinhole);
    assert!(!camera.is_calibrated());
    // Intrinsics do not make an unknown lens calibrated: the model is a guess.
    let intrinsics: CameraCalibration = serde_json::from_str(
        r#"{"fx": 600, "fy": 600, "cx": 320, "cy": 200, "lens": "unknown", "width": 640, "height": 400}"#,
    )
    .expect("calibrated intrinsics, unknown lens");
    assert!(!intrinsics.is_calibrated());
    let known: CameraCalibration = serde_json::from_str(
        r#"{"fx": 600, "fy": 600, "cx": 320, "cy": 200, "lens": "fisheye", "width": 640, "height": 400}"#,
    )
    .expect("calibrated fisheye");
    assert!(known.is_calibrated());
    // The default is still pinhole.
    let default: CameraCalibration =
        serde_json::from_str(r#"{"fx": 0, "fy": 0}"#).expect("default");
    assert_eq!(default.lens, Lens::Pinhole);
}

/// `"from -> to"` for every edge of `graph`, sorted, each end `node.port`;
/// the host bridge's ports read as `host:port`.
fn wiring(graph: &GraphBody) -> Vec<String> {
    let end = |port: &PortRefDoc| {
        let node = graph.nodes.get(port.node as usize);
        match node {
            Some(node) if node.kind == NodeKindDoc::HostBridge => format!("host:{}", port.port),
            None => format!("host:{}", port.port),
            Some(node) => format!("{}.{}", node.id, port.port),
        }
    };
    let mut edges: Vec<String> = graph
        .edges
        .iter()
        .map(|edge| format!("{} -> {}", end(&edge.from), end(&edge.to)))
        .collect();
    edges.sort();
    edges
}

#[test]
fn mapper_tails_wire_the_live_map_and_the_dense_map_to_the_tracked_tags() {
    use eidos_daedalus::dense::DenseConfig;
    use eidos_daedalus::mapping::MappingConfig;
    use eidos_daedalus::templates::TemplateError;

    let registry = registry();
    let base = TrackedDetectorTemplate::new(Dictionary::AprilTag36h11, 8);
    let nodes = |graph: &GraphBody| {
        let mut ids: Vec<String> = graph
            .nodes
            .iter()
            .filter(|node| node.kind != NodeKindDoc::HostBridge)
            .map(|node| node.id.clone())
            .collect();
        ids.sort();
        ids
    };

    // Without mapper tails: the tracked stages alone.
    let plain = tracked_detector_graph(&base).expect("plain graph");
    let plain_nodes = nodes(&plain);
    assert!(plain_nodes.contains(&String::from("eidos:detectors.track_update")));
    assert!(!plain_nodes.contains(&String::from(ids::LIVE_MAP)));
    assert!(!plain_nodes.contains(&String::from(ids::DENSE_MAP)));

    // The live mapper on the tracked tags, with its outputs on the host ports.
    let live = tracked_detector_graph(&base.clone().with_live_map(MappingConfig::default()))
        .expect("live map graph");
    let mut expected_live = plain_nodes.clone();
    expected_live.push(ids::LIVE_MAP.to_owned());
    expected_live.sort();
    assert_eq!(nodes(&live), expected_live);
    let live_wiring = wiring(&live);
    for edge in [
        "host:frame -> eidos:mapping.live_map.frame",
        "eidos:detectors.track_update.detections -> eidos:mapping.live_map.detections",
        "eidos:detectors.track_update.rejected -> eidos:mapping.live_map.rejected",
        "eidos:detectors.track_update.refined_corners -> eidos:mapping.live_map.refined_corners",
        "eidos:mapping.live_map.pose -> host:map_pose",
        "eidos:mapping.live_map.snapshot -> host:map_snapshot",
        "eidos:mapping.live_map.timing -> host:map_timing",
        "eidos:mapping.live_map.trajectory -> host:map_trajectory",
    ] {
        assert!(
            live_wiring.iter().any(|e| e == edge),
            "missing {edge}: {live_wiring:#?}"
        );
    }
    assert!(
        !live_wiring.iter().any(|e| e.contains("dense")),
        "{live_wiring:#?}"
    );

    // The dense reconstruction on the live mapper's pose.
    let dense = tracked_detector_graph(
        &base
            .clone()
            .with_live_map(MappingConfig::default())
            .with_dense_map(DenseConfig::default()),
    )
    .expect("dense map graph");
    let mut expected_dense = expected_live;
    expected_dense.push(ids::DENSE_MAP.to_owned());
    expected_dense.sort();
    assert_eq!(nodes(&dense), expected_dense);
    let dense_wiring = wiring(&dense);
    for edge in [
        "eidos:mapping.live_map.pose -> eidos:dense.map.pose",
        "host:frame -> eidos:dense.map.frame",
        "eidos:dense.map.timing -> host:dense_timing",
        "eidos:dense.map.mesh_chunk -> host:dense_mesh_chunk",
        "eidos:dense.map.transforms -> host:dense_transforms",
        "eidos:dense.map.status -> host:dense_status",
    ] {
        assert!(
            dense_wiring.iter().any(|e| e == edge),
            "missing {edge}: {dense_wiring:#?}"
        );
    }
    // The live mapper's wiring is the same with the dense map added.
    for edge in &live_wiring {
        assert!(dense_wiring.contains(edge), "lost {edge}");
    }
    // The delta and depth outputs are opt-in: off by default, nothing is wired
    // to their host ports.
    for wiring in [&live_wiring, &dense_wiring] {
        assert!(
            !wiring
                .iter()
                .any(|e| e.contains("host:map_delta") || e.contains("host:dense_depth")),
            "{wiring:#?}"
        );
    }

    // Switched on, the delta and delta log reach the host, and the depth
    // preview too; the rest of the wiring is unchanged.
    let mut outputs = base
        .clone()
        .with_live_map(MappingConfig::default())
        .with_dense_map(DenseConfig::default());
    if let Some(live) = outputs.live_map.as_mut() {
        live.delta_outputs = true;
    }
    if let Some(dense) = outputs.dense_map.as_mut() {
        dense.depth_output = true;
    }
    let on = tracked_detector_graph(&outputs).expect("opt-in outputs graph");
    assert_eq!(nodes(&on), nodes(&dense));
    let on_wiring = wiring(&on);
    for edge in [
        "eidos:mapping.live_map.delta -> host:map_delta",
        "eidos:mapping.live_map.delta_log -> host:map_delta_log",
        "eidos:dense.map.depth -> host:dense_depth",
    ] {
        assert!(
            on_wiring.iter().any(|e| e == edge),
            "missing {edge}: {on_wiring:#?}"
        );
    }
    assert_eq!(on_wiring.len(), dense_wiring.len() + 3, "{on_wiring:#?}");
    for edge in &dense_wiring {
        assert!(on_wiring.contains(edge), "lost {edge}");
    }
    let _host = compile(&registry, on);

    // The dense map needs the live map for its pose.
    let orphan = tracked_detector_graph(&base.clone().with_dense_map(DenseConfig::default()));
    assert!(matches!(orphan, Err(TemplateError::DenseWithoutLiveMap)));

    // Held host inputs for the camera, layout and extrinsics, and the whole
    // mapper chain, compile to a runnable graph (the port types agree).
    let mut held = base
        .with_live_map(MappingConfig::default())
        .with_dense_map(DenseConfig::default());
    held.camera = CameraInput::GraphInput;
    if let Some(live) = held.live_map.as_mut() {
        live.layout = StructuredInput::GraphInput;
        live.extrinsics = StructuredInput::GraphInput;
    }
    let graph = tracked_detector_graph(&held).expect("held inputs graph");
    let _host = compile(&registry, graph);
}

/// `robot_pose.covariance` of `export.apriltag_json`: the pose's 36 values,
/// row-major.
fn assert_covariance_json(json: &serde_json::Value, pose: &MultiTagPose) {
    let covariance = pose.covariance.expect("a valid pose has a covariance");
    let values = json.as_array().expect("covariance array");
    assert_eq!(values.len(), 36);
    for (i, value) in values.iter().enumerate() {
        let (got, want) = (value.as_f64().expect("number"), covariance[i / 6][i % 6]);
        assert!(
            (got - want).abs() <= want.abs() * 1e-15,
            "covariance[{i}]: {got} != {want}"
        );
    }
}

/// End-to-end localization graph: `eidos:detectors.apriltag_pose` ->
/// `eidos:aruco.multi_tag_pose` (without wiring `refined_corners`: the
/// detections carry the refined corners) -> `eidos:export.apriltag_json`
/// (with and without `camera_pose` wired, and with and without rig extrinsics).
#[test]
fn apriltag_pose_to_multi_tag_pose_and_apriltag_json_round_trips_robot_pose() {
    use daedalus::layers::graph::Lit;
    use eidos_daedalus::ids;
    use eidos_daedalus::types::Detections;

    let registry = registry();
    let camera = scene_camera();
    let known = scene_known_tags();
    let extrinsics = CameraExtrinsics {
        rig_from_camera: Pose3 {
            translation: Vector3 {
                x: 0.2,
                y: -0.1,
                z: 0.3,
            },
            rotation: UnitQuaternion::default(),
        },
    };
    let frame = Arc::new(common::marker_scene(
        ArucoDictionaryKind::AprilTag36h11,
        &[3, 10, 17],
        640,
        400,
        0,
        123_456_789,
    ));

    let run_localization = |wire_refined: bool, with_extrinsics: bool, wire_camera_pose: bool| {
        let mut b = common::TestGraph::new();
        b.host_frame_input("frame", false);
        b.add_node(ids::APRILTAG_POSE, "det");
        b.from_host("frame", "det", "frame");
        b.set_const(
            "det",
            "camera",
            common::host_value_to_lit(camera.to_host_value()),
        );
        b.set_const("det", "family", Lit::Str("apriltag_36h11".to_owned()));
        b.set_const("det", "draw_overlay", Lit::Bool(false));

        b.add_node(ids::MULTI_TAG_POSE, "mp");
        b.connect("det", "detections", "mp", "detections");
        if wire_refined {
            b.connect("det", "refined_corners", "mp", "refined_corners");
        }
        b.set_const(
            "mp",
            "known_tags",
            common::host_value_to_lit(known.to_host_value()),
        );
        b.set_const(
            "mp",
            "camera",
            common::host_value_to_lit(camera.to_host_value()),
        );
        if with_extrinsics {
            b.set_const(
                "mp",
                "extrinsics",
                common::host_value_to_lit(extrinsics.to_host_value()),
            );
        }

        b.add_node(ids::APRILTAG_JSON, "json");
        b.connect("det", "detections", "json", "detections");
        b.connect("det", "poses", "json", "poses");
        if wire_camera_pose {
            b.connect("mp", "camera_pose", "json", "camera_pose");
        }
        b.to_host("det", "detections", "detections");
        b.to_host("mp", "camera_pose", "camera_pose");
        b.to_host("json", "json", "json");

        let mut host = compile(&registry, b.build());
        common::feed_frame(host.host(), "frame", &frame);
        let report = host.step().expect("step");
        assert_eq!(report.faults, 0, "graph faulted: {report:?}");

        let dets = host
            .host()
            .take::<Detections>("detections")
            .expect("take detections")
            .expect("detections");
        let mp = host
            .host()
            .take::<MultiTagPose>("camera_pose")
            .expect("take camera_pose")
            .expect("camera_pose");
        let json_str = host
            .host()
            .take::<String>("json")
            .expect("take json")
            .expect("json");
        (dets, mp, json_str)
    };

    // 1. Subpixel fallback (refined_corners unwired) + camera frame robot_pose JSON.
    let (dets_fb, mp_fb, json_cam) = run_localization(false, false, true);
    assert!(
        !dets_fb.subpixel.items.is_empty(),
        "apriltag_pose must populate detections.subpixel"
    );
    assert_eq!(
        dets_fb.refined.items.len(),
        dets_fb.detections.items.len(),
        "apriltag_pose must populate detections.refined"
    );
    assert!(mp_fb.pose.valid, "multi_tag_pose should solve valid pose");
    assert!(
        mp_fb.pose.inlier_tags >= 1,
        "expected >= 1 inlier tag, got {}",
        mp_fb.pose.inlier_tags
    );

    // Verify the unwired multi_tag_pose node solved from `detections.refined`
    // (bit-exact match with calling MultiTagPoseEstimator directly with
    // `Some(&dets_fb.refined)`, and distinct from coarse integer corners).
    let mut direct_estimator = eidos_aruco::MultiTagPoseEstimator::new(
        known.to_known_tags(),
        MultiTagPoseConfig::default().solver_config(),
    );
    let mut expected_refined = eidos_calibration::MultiTagPose::default();
    direct_estimator
        .apply_into(
            eidos_aruco::MultiTagPoseArgs {
                tags: eidos_aruco::TagCornersArgs {
                    detections: &dets_fb.detections,
                    corners: Some(&dets_fb.refined),
                    calibration: &camera.calibration(),
                },
                extrinsics: None,
            },
            &mut expected_refined,
        )
        .expect("direct refined solve");
    assert_eq!(
        mp_fb.pose, expected_refined,
        "unwired refined_corners must read detections.refined"
    );
    assert_eq!(mp_fb.corners, eidos_daedalus::types::CornerSource::Refined);

    let mut integer_only = eidos_calibration::MultiTagPose::default();
    direct_estimator
        .apply_into(
            eidos_aruco::MultiTagPoseArgs {
                tags: eidos_aruco::TagCornersArgs {
                    detections: &dets_fb.detections,
                    corners: None,
                    calibration: &camera.calibration(),
                },
                extrinsics: None,
            },
            &mut integer_only,
        )
        .expect("direct integer solve");
    assert_ne!(
        mp_fb.pose.reference_from_camera, integer_only.reference_from_camera,
        "fallback should use refined corners rather than coarse integer corners"
    );

    // Explicit refined_corners wiring gives the same pose on the same frame.
    let (_dets_ref, mp_ref, _) = run_localization(true, false, true);
    assert!(mp_ref.pose.valid);
    assert_eq!(mp_ref.pose, mp_fb.pose, "wired and unwired solve alike");
    assert_eq!(
        mp_ref.corners,
        eidos_daedalus::types::CornerSource::Connected
    );
    let t_fb = mp_fb.pose.reference_from_camera.translation;

    // Verify camera-frame robot_pose JSON fields and unit-quaternion norm.
    let parsed_cam: serde_json::Value =
        serde_json::from_str(&json_cam).expect("valid apriltag_json with camera_pose");
    let rp = &parsed_cam["robot_pose"];
    assert_eq!(rp["valid"], true);
    assert_eq!(rp["frame"], "camera");
    let tr = rp["translation"].as_array().expect("translation array");
    assert_eq!(tr.len(), 3);
    assert!((tr[0].as_f64().unwrap() - t_fb.x).abs() < 1e-6);
    assert!((tr[1].as_f64().unwrap() - t_fb.y).abs() < 1e-6);
    assert!((tr[2].as_f64().unwrap() - t_fb.z).abs() < 1e-6);
    let q = rp["quat"].as_array().expect("quat array");
    assert_eq!(q.len(), 4);
    let q_norm = q
        .iter()
        .map(|v| v.as_f64().unwrap().powi(2))
        .sum::<f64>()
        .sqrt();
    assert!((q_norm - 1.0).abs() < 1e-6, "quat must be unit norm: {q:?}");
    assert!(rp["rms_px"].as_f64().unwrap().is_finite());
    assert!(rp["ambiguity"].as_f64().unwrap().is_finite());
    assert_eq!(
        rp["inlier_tags"].as_u64().unwrap(),
        u64::from(mp_fb.pose.inlier_tags)
    );
    assert_eq!(
        rp["inlier_ids"].as_array().unwrap().len(),
        mp_fb.pose.inlier_tags as usize
    );
    assert!(rp["outlier_ids"].is_array());
    assert_covariance_json(&rp["covariance"], &mp_fb);

    // 2. With extrinsics wired, robot_pose prefers reference_from_rig ("rig").
    let (_dets_rig, mp_rig, json_rig) = run_localization(false, true, true);
    let parsed_rig: serde_json::Value =
        serde_json::from_str(&json_rig).expect("valid apriltag_json with rig pose");
    assert_eq!(parsed_rig["robot_pose"]["valid"], true);
    assert_eq!(parsed_rig["robot_pose"]["frame"], "rig");
    let rig_t = mp_rig
        .pose
        .reference_from_rig
        .expect("reference_from_rig")
        .translation;
    let tr_rig = parsed_rig["robot_pose"]["translation"].as_array().unwrap();
    assert!((tr_rig[0].as_f64().unwrap() - rig_t.x).abs() < 1e-6);
    assert!((tr_rig[1].as_f64().unwrap() - rig_t.y).abs() < 1e-6);
    assert!((tr_rig[2].as_f64().unwrap() - rig_t.z).abs() < 1e-6);
    // The rig carries the camera's covariance (a left perturbation in the
    // reference frame is unchanged by the fixed camera_from_rig).
    assert_covariance_json(&parsed_rig["robot_pose"]["covariance"], &mp_rig);
    assert_eq!(mp_rig.covariance, mp_fb.covariance);

    // 3. Backwards-compat: 2-input export.apriltag_json (camera_pose unwired) omits robot_pose.
    let (_dets_compat, _mp_compat, json_compat) = run_localization(false, false, false);
    let parsed_compat: serde_json::Value =
        serde_json::from_str(&json_compat).expect("valid backwards-compat json");
    assert!(
        parsed_compat.get("robot_pose").is_none(),
        "unwired camera_pose must omit robot_pose: {parsed_compat}"
    );
    assert!(!parsed_compat["detections"].as_array().unwrap().is_empty());
}

/// `detectors.apriltag_pose` with `known_tags` (in a graph with no config
/// set) gives `camera_pose` the covariance `aruco.multi_tag_pose` gives the
/// same pose on the same corners, with and without rig extrinsics, and
/// `export.apriltag_json` writes it.
#[test]
fn apriltag_pose_camera_pose_has_the_multi_tag_pose_covariance() {
    let registry = registry();
    let camera = scene_camera();
    let known = scene_known_tags();
    let extrinsics = CameraExtrinsics {
        rig_from_camera: Pose3 {
            translation: Vector3 {
                x: 0.2,
                y: -0.1,
                z: 0.3,
            },
            rotation: UnitQuaternion::default(),
        },
    };
    let frame = Arc::new(common::marker_scene(
        ArucoDictionaryKind::AprilTag36h11,
        &[3, 10, 17],
        640,
        400,
        0,
        987_654,
    ));
    for with_extrinsics in [false, true] {
        let mut b = common::TestGraph::new();
        b.host_frame_input("frame", false);
        b.add_node(ids::APRILTAG_POSE, "det");
        b.from_host("frame", "det", "frame");
        b.add_node(ids::MULTI_TAG_POSE, "mp");
        b.connect("det", "detections", "mp", "detections");
        for node in ["det", "mp"] {
            b.set_const(
                node,
                "camera",
                common::host_value_to_lit(camera.to_host_value()),
            );
            b.set_const(
                node,
                "known_tags",
                common::host_value_to_lit(known.to_host_value()),
            );
            if with_extrinsics {
                b.set_const(
                    node,
                    "extrinsics",
                    common::host_value_to_lit(extrinsics.to_host_value()),
                );
            }
        }
        b.add_node(ids::APRILTAG_JSON, "json");
        b.connect("det", "detections", "json", "detections");
        b.connect("det", "camera_pose", "json", "camera_pose");
        b.to_host("det", "camera_pose", "unified");
        b.to_host("mp", "camera_pose", "standalone");
        b.to_host("json", "json", "json");

        let mut host = compile(&registry, b.build());
        common::feed_frame(host.host(), "frame", &frame);
        let report = host.step().expect("step");
        assert_eq!(report.faults, 0, "graph faulted: {report:?}");
        let take = |host: &mut LoadedHost, port: &str| {
            host.host()
                .take::<MultiTagPose>(port)
                .expect("take camera_pose")
                .expect("camera_pose")
        };
        let unified = take(&mut host, "unified");
        let standalone = take(&mut host, "standalone");
        let json = host
            .host()
            .take::<String>("json")
            .expect("take json")
            .expect("json");

        assert!(
            unified.pose.valid,
            "unified pose: {:?}",
            unified.pose.status
        );
        assert!(unified.pose.inlier_tags >= 1);
        assert_eq!(unified.pose, standalone.pose, "same corners, same pose");
        assert_eq!(unified.pose.reference_from_rig.is_some(), with_extrinsics);
        let covariance = unified.covariance.expect("valid pose has a covariance");
        assert_eq!(unified.covariance, standalone.covariance);
        for (r, row) in covariance.iter().enumerate() {
            assert!(row[r] > 0.0, "variance {r}: {}", row[r]);
            for (c, value) in row.iter().enumerate() {
                assert!(value.is_finite());
                // Symmetric, not bit for bit: the library's chain of
                // Jacobians rounds the two triangles apart.
                let scale = (row[r] * covariance[c][c]).sqrt();
                assert!(
                    (value - covariance[c][r]).abs() <= 1e-6 * scale,
                    "asymmetric at ({r}, {c}): {value} vs {}",
                    covariance[c][r]
                );
            }
        }
        let parsed: serde_json::Value = serde_json::from_str(&json).expect("valid JSON");
        assert_eq!(
            parsed["robot_pose"]["frame"],
            if with_extrinsics { "rig" } else { "camera" }
        );
        assert_covariance_json(&parsed["robot_pose"]["covariance"], &unified);
    }
}

/// A camera uncertainty that does not match its lens (one distortion sigma
/// for a pinhole camera) makes the covariance impossible: the unified node
/// still outputs the pose, with no covariance and no fault, and the JSON has
/// no `covariance` key. `aruco.multi_tag_pose` keeps faulting on it.
#[test]
fn apriltag_pose_camera_pose_without_a_computable_covariance_still_poses() {
    use eidos_daedalus::types::{CameraUncertainty, UncertaintyKind};

    let registry = registry();
    let good = scene_camera();
    let bad = CameraCalibration {
        uncertainty: Some(CameraUncertainty {
            kind: UncertaintyKind::Solved,
            sigma_fx: 0.5,
            distortion_count: 1,
            ..CameraUncertainty::default()
        }),
        ..good
    };
    let known = scene_known_tags();
    let frame = Arc::new(common::marker_scene(
        ArucoDictionaryKind::AprilTag36h11,
        &[3, 10, 17],
        640,
        400,
        0,
        424_242,
    ));
    let run_unified = |camera: &CameraCalibration| {
        let mut b = common::TestGraph::new();
        b.host_frame_input("frame", false);
        b.add_node(ids::APRILTAG_POSE, "det");
        b.from_host("frame", "det", "frame");
        b.set_const(
            "det",
            "camera",
            common::host_value_to_lit(camera.to_host_value()),
        );
        b.set_const(
            "det",
            "known_tags",
            common::host_value_to_lit(known.to_host_value()),
        );
        b.add_node(ids::APRILTAG_JSON, "json");
        b.connect("det", "detections", "json", "detections");
        b.connect("det", "camera_pose", "json", "camera_pose");
        b.to_host("det", "camera_pose", "camera_pose");
        b.to_host("json", "json", "json");
        let mut host = compile(&registry, b.build());
        common::feed_frame(host.host(), "frame", &frame);
        let report = host.step().expect("step");
        assert_eq!(report.faults, 0, "graph faulted: {report:?}");
        let pose = host
            .host()
            .take::<MultiTagPose>("camera_pose")
            .expect("take camera_pose")
            .expect("camera_pose");
        let json = host
            .host()
            .take::<String>("json")
            .expect("take json")
            .expect("json");
        (pose, json)
    };

    let (with_good, _) = run_unified(&good);
    assert!(with_good.pose.valid);
    assert!(with_good.covariance.is_some());
    let (with_bad, json) = run_unified(&bad);
    assert_eq!(
        with_bad.pose, with_good.pose,
        "the pose does not depend on it"
    );
    assert_eq!(with_bad.covariance, None);
    let parsed: serde_json::Value = serde_json::from_str(&json).expect("valid JSON");
    assert_eq!(parsed["robot_pose"]["valid"], true);
    assert!(
        parsed["robot_pose"].get("covariance").is_none(),
        "{}",
        parsed["robot_pose"]
    );

    // multi_tag_pose is unchanged: the same camera is a node error there.
    let mut b = common::TestGraph::new();
    b.host_frame_input("frame", false);
    b.add_node(ids::APRILTAG_POSE, "det");
    b.from_host("frame", "det", "frame");
    b.set_const(
        "det",
        "camera",
        common::host_value_to_lit(good.to_host_value()),
    );
    b.add_node(ids::MULTI_TAG_POSE, "mp");
    b.connect("det", "detections", "mp", "detections");
    b.set_const(
        "mp",
        "camera",
        common::host_value_to_lit(bad.to_host_value()),
    );
    b.set_const(
        "mp",
        "known_tags",
        common::host_value_to_lit(known.to_host_value()),
    );
    b.to_host("mp", "camera_pose", "camera_pose");
    let mut host = compile(&registry, b.build());
    common::feed_frame(host.host(), "frame", &frame);
    let faults = host.step().map_or(1, |report| report.faults);
    assert!(faults > 0, "multi_tag_pose should still fault on it");
}
