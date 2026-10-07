//! The detector templates and the detector group, fed frames through a
//! compiled graph, produce exactly what the ArUco stages produce when
//! called directly.

mod common;

use std::sync::Arc;

use common::{
    DirectChain, compile, marker_scene, registry, run_graph, webcam_case, with_half_level,
};
use eidos_aruco::{
    ArucoDictionaryKind, FieldPoseArgs, FieldPoseEstimator, PoseArgs, RefinedPoseArgs,
    TagCornersArgs, TagPoseEstimator,
};
use eidos_core::FrameLease;
use eidos_daedalus::aruco::{Dictionary, FieldPoseConfig, Lens, Mount, PoseConfig};
use eidos_daedalus::templates::{
    DetectorTemplate, FieldPoseTemplate, MaskRoute, SearchMode, TrackedDetectorTemplate,
    detector_document, detector_graph, detector_group_document, detector_group_document_for,
    detector_group_graph, detector_group_graph_for, ports, tracked_detector_graph,
};
use eidos_daedalus::types::{FieldLayout, FieldPose, TagPoseSolutions, TagPoses};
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
        let solutions = host
            .take_payload(ports::POSE_SOLUTIONS)
            .expect("solutions output")
            .get_ref::<TagPoseSolutions>()
            .expect("solutions payload")
            .solutions
            .clone();
        let mut expected_solutions = eidos_aruco::TagPoseSolutions::default();
        estimator
            .apply_solutions_into(
                TagCornersArgs {
                    detections: &expected.detections,
                    corners: Some(&expected.refined),
                    calibration: &pose.calibration(),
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
fn field_pose_template_matches_the_field_pose_stage() {
    let kind = ArucoDictionaryKind::Aruco4x4_50;
    // The scene's markers as a layout read from text: on a wall 2 m away.
    let layout = FieldLayout::parse_text(
        "tag 3  0.1 -0.6 0.0 2.0  1 0 0 0\n\
         tag 10 0.1 -0.2 0.1 2.0  1 0 0 0\n\
         tag 17 0.1  0.2 0.0 2.0  1 0 0 0\n",
    )
    .expect("layout");
    let config = FieldPoseConfig {
        fx: 600.0,
        fy: 600.0,
        cx: 320.0,
        cy: 200.0,
        lens: Lens::Fisheye,
        k1: -0.01,
        mount: Mount::Body,
        mount_x: 0.2,
        mount_z: 0.4,
        mount_pitch: 0.1,
        ..FieldPoseConfig::default()
    };
    let template = DetectorTemplate {
        field_pose: Some(FieldPoseTemplate {
            config,
            layout: layout.clone(),
        }),
        ..DetectorTemplate::default()
    };
    let registry = registry();
    let mut host = compile(
        &registry,
        detector_graph(&registry, &template).expect("graph"),
    );
    let mut direct = DirectChain::new(kind);
    let mut estimator = FieldPoseEstimator::new(layout.to_layout(), config.solver_config());
    let extrinsics = config.extrinsics().expect("mount");
    let mut solved = 0;
    for frame in synthetic_frames(kind, &[3, 10, 17]) {
        let expected = direct.run(
            &frame,
            frame.pyramid_level(1).expect("half"),
            MaskRoute::Runs,
        );
        let mut expected_pose = eidos_calibration::FieldPose::default();
        estimator
            .apply_into(
                FieldPoseArgs {
                    tags: TagCornersArgs {
                        detections: &expected.detections,
                        corners: Some(&expected.refined),
                        calibration: &config.calibration(),
                    },
                    extrinsics: Some(&extrinsics),
                },
                &mut expected_pose,
            )
            .expect("field pose");
        let actual = run_graph(&mut host, &frame);
        assert_eq!(actual, expected);
        let pose = host
            .take_payload(ports::FIELD_POSE)
            .expect("field pose output")
            .get_ref::<FieldPose>()
            .expect("field pose payload")
            .pose
            .clone();
        assert_eq!(pose, expected_pose);
        assert_eq!(pose.field_from_robot.is_some(), pose.valid);
        solved += usize::from(pose.valid);
    }
    assert!(solved > 0, "the scene's tags should give a field pose");
}

#[test]
fn pose_nodes_without_a_calibration_report_uncalibrated() {
    let kind = ArucoDictionaryKind::Aruco4x4_50;
    let template = DetectorTemplate {
        pose: Some(PoseConfig::default()),
        field_pose: Some(FieldPoseTemplate {
            config: FieldPoseConfig::default(),
            layout: FieldLayout::parse_text("tag 3 0.1 0 0 2 1 0 0 0").expect("layout"),
        }),
        ..DetectorTemplate::default()
    };
    let registry = registry();
    let mut host = compile(
        &registry,
        detector_graph(&registry, &template).expect("graph"),
    );
    for frame in synthetic_frames(kind, &[3, 10]) {
        let actual = run_graph(&mut host, &frame);
        assert!(!actual.detections.items.is_empty());
        let solutions = host
            .take_payload(ports::POSE_SOLUTIONS)
            .expect("solutions output")
            .get_ref::<TagPoseSolutions>()
            .expect("solutions payload")
            .clone();
        assert_eq!(
            solutions.solutions.status,
            eidos_aruco::CalibrationStatus::Uncalibrated
        );
        assert!(solutions.solutions.items.is_empty());
        let value = daedalus::data::to_value::ToValue::to_value(&solutions);
        assert!(format!("{value:?}").contains("uncalibrated"), "{value:?}");
        let poses = host
            .take_payload(ports::POSES)
            .expect("poses output")
            .get_ref::<TagPoses>()
            .expect("poses payload")
            .poses
            .clone();
        assert!(poses.items.is_empty());
        let field = host
            .take_payload(ports::FIELD_POSE)
            .expect("field pose output")
            .get_ref::<FieldPose>()
            .expect("field pose payload")
            .pose
            .clone();
        assert_eq!(field.status, eidos_aruco::CalibrationStatus::Uncalibrated);
        assert!(!field.valid);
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
        detector_group_document_for(
            &registry,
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
            detector_graph(&registry, &DetectorTemplate::aruco(dictionary)).expect("graph"),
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
            host.push_payload(
                ports::FRAME,
                styx_core::daedalus::shared_frame_payload(Arc::clone(&frame)),
            );
            host.tick().expect("tick");
            let detections = host
                .take_payload(ports::DETECTIONS)
                .expect("detections output")
                .get_ref::<eidos_daedalus::types::Detections>()
                .expect("detections payload")
                .clone();
            let refined = host
                .take_payload(ports::REFINED_CORNERS)
                .expect("refined output")
                .get_ref::<eidos_daedalus::types::RefinedCorners>()
                .expect("refined payload")
                .corners
                .clone();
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
            detector_group_graph_for(&registry, dictionary, SearchMode::Full).expect("full"),
        );
        let mut tracked = compile(
            &registry,
            detector_group_graph_for(
                &registry,
                dictionary,
                SearchMode::Tracked {
                    full_search_every: 4,
                },
            )
            .expect("tracked"),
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
/// only) and still reports exactly that.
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
        detector_group_graph_for(&registry, Dictionary::AprilTag16h5, SearchMode::Full)
            .expect("full"),
    );
    let mut found = 0;
    for (index, name) in names.iter().enumerate() {
        let frame = Arc::new(with_half_level(webcam_case(name, index as u64 + 1)));
        let expected = run_graph(&mut full, &frame);
        let mut tracked = compile(
            &registry,
            detector_group_graph_for(
                &registry,
                Dictionary::AprilTag16h5,
                SearchMode::Tracked {
                    full_search_every: 8,
                },
            )
            .expect("tracked"),
        );
        for pass in ["full search", "tracked frame"] {
            let actual = run_graph(&mut tracked, &frame);
            assert_eq!(
                detection_set(&actual),
                detection_set(&expected),
                "{name}: {pass}"
            );
        }
        found += expected.detections.items.len();
    }
    assert!(found > names.len(), "{found} detections on the stills");
}

/// The tracked graph takes the same pose and field pose tails as the stage
/// template, and on drifting markers they report what the full-search
/// graph's tails report (detection order aside).
#[test]
fn tracked_template_takes_the_pose_tails() {
    let kind = ArucoDictionaryKind::Aruco4x4_50;
    let layout = FieldLayout::parse_text(
        "tag 3  0.1 -0.6 0.0 2.0  1 0 0 0\n\
         tag 10 0.1 -0.2 0.1 2.0  1 0 0 0\n\
         tag 17 0.1  0.2 0.0 2.0  1 0 0 0\n",
    )
    .expect("layout");
    let pose = PoseConfig {
        fx: 600.0,
        fy: 600.0,
        cx: 320.0,
        cy: 200.0,
        ..PoseConfig::default()
    };
    let field_pose = FieldPoseTemplate {
        config: FieldPoseConfig {
            fx: 600.0,
            fy: 600.0,
            cx: 320.0,
            cy: 200.0,
            ..FieldPoseConfig::default()
        },
        layout,
    };
    let registry = registry();
    let mut full = compile(
        &registry,
        detector_graph(
            &registry,
            &DetectorTemplate {
                pose: Some(pose),
                field_pose: Some(field_pose.clone()),
                ..DetectorTemplate::default()
            },
        )
        .expect("full graph"),
    );
    let mut tracked = compile(
        &registry,
        tracked_detector_graph(
            &registry,
            &TrackedDetectorTemplate {
                pose: Some(pose),
                field_pose: Some(field_pose),
                ..TrackedDetectorTemplate::new(Dictionary::Aruco4x4_50, 4)
            },
        )
        .expect("tracked graph"),
    );
    let poses_of = |host: &mut daedalus::engine::HostGraph<_>| {
        let mut poses = host
            .take_payload(ports::POSES)
            .expect("poses output")
            .get_ref::<TagPoses>()
            .expect("poses payload")
            .poses
            .items
            .clone();
        poses.sort_by_key(|pose| pose.id);
        let field = host
            .take_payload(ports::FIELD_POSE)
            .expect("field pose output")
            .get_ref::<FieldPose>()
            .expect("field pose payload")
            .pose
            .clone();
        (poses, field)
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
        let (expected_poses, expected_field) = poses_of(&mut full);
        let actual = run_graph(&mut tracked, &frame);
        let (poses, field) = poses_of(&mut tracked);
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
        assert_eq!(field.valid, expected_field.valid, "frame {index}");
        let (t, e) = (
            field.field_from_camera.translation,
            expected_field.field_from_camera.translation,
        );
        assert!(
            (t.x - e.x).abs() < 1e-6 && (t.y - e.y).abs() < 1e-6 && (t.z - e.z).abs() < 1e-6,
            "frame {index}: {t:?} vs {e:?}"
        );
        solved += usize::from(field.valid);
    }
    assert!(solved > 0, "the scene's tags should give a field pose");
}
