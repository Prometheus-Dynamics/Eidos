//! The tracked groups, now stage nodes (`detectors.track_plan`,
//! `detectors.track_windows`, the ArUco stages, `detectors.track_loss`,
//! `detectors.track_update`), report exactly what
//! `TrackedTagDetector` called directly reports: every detection, sub-pixel
//! corner, refined corner and rejection, bit for bit and in order, frame by
//! frame, on every loss policy.

mod common;

use std::sync::Arc;

use common::{
    compile, marker_scene, registry, thin_tag_scene, uncached, webcam_case, with_half_level,
};
use daedalus::data::model::Value;
use daedalus::engine::HostGraph;
use daedalus::runtime::handler_registry::HandlerRegistry;
use daedalus::runtime::handles::PortHandle;
use daedalus::runtime::plugins::PluginRegistry;
use eidos_aruco::{ArucoDetection2d, ArucoDictionaryKind, RefinedQuad, RejectedMarker};
use eidos_core::FrameLease;
use eidos_daedalus::aruco::{
    APRILTAG_TRACKED_DETECTOR_GROUP_ID, ARUCO_DETECTOR_GROUP_ID, ARUCO_TRACKED_DETECTOR_GROUP_ID,
    Dictionary, LossSearch, TrackedGroupConfig, ids, tracked_group_ports, tracked_group_stages,
};
use eidos_daedalus::templates::ports;
use eidos_daedalus::types::{Detections, RefinedCorners, RejectedMarkers};
use eidos_detectors::aruco::{FullSearchReason, TrackedTagArgs, TrackedTagOutput};
use styx_core::daedalus::shared_frame_payload;

/// Everything one frame reported.
#[derive(Clone, Debug, Default, PartialEq)]
struct Frame {
    detections: Vec<ArucoDetection2d>,
    subpixel: Vec<RefinedQuad>,
    rejected: Vec<RejectedMarker>,
    refined: Vec<RefinedQuad>,
}

impl Frame {
    fn of(out: &TrackedTagOutput) -> Self {
        Self {
            detections: out.validated.kept.items.clone(),
            subpixel: out.corners.items.clone(),
            rejected: out.validated.rejected.clone(),
            refined: out.refined.items.clone(),
        }
    }
}

fn run(host: &mut HostGraph<HandlerRegistry>, frame: &Arc<FrameLease>) -> Frame {
    host.push_payload(ports::FRAME, shared_frame_payload(Arc::clone(frame)));
    let telemetry = host.tick().expect("tick");
    host.recycle_telemetry(telemetry);
    let mut out = Frame::default();
    let detections = host.take_payload(ports::DETECTIONS).expect("detections");
    let detections = detections.get_ref::<Detections>().expect("detections type");
    out.detections = detections.detections.items.clone();
    out.subpixel = detections.subpixel.items.clone();
    let rejected = host.take_payload(ports::REJECTED).expect("rejected");
    out.rejected = rejected
        .get_ref::<RejectedMarkers>()
        .expect("rejected type")
        .items
        .clone();
    let refined = host.take_payload(ports::REFINED_CORNERS).expect("refined");
    out.refined = refined
        .get_ref::<RefinedCorners>()
        .expect("refined type")
        .corners
        .items
        .clone();
    out
}

/// The tracking ports a case sets, as constants.
fn constants(config: &TrackedGroupConfig) -> Vec<(&'static str, Value)> {
    let loss = match config.loss_search {
        LossSearch::Off => "off",
        LossSearch::NextFrame => "next_frame",
        LossSearch::SameFrame => "same_frame",
        LossSearch::Recover => "recover",
    };
    vec![
        ("dictionary", Value::String(config.dictionary.name().into())),
        (
            "full_search_every",
            Value::Int(i64::from(config.full_search_every)),
        ),
        ("max_tracks", Value::Int(config.max_tracks as i64)),
        ("loss_search", Value::String(loss.into())),
        (
            "loss_escalation_change",
            Value::Float(f64::from(config.loss_escalation_change)),
        ),
        (
            "change_threshold",
            Value::Float(f64::from(config.change_threshold)),
        ),
        (
            "loss_full_search_after",
            Value::Int(i64::from(config.loss_full_search_after)),
        ),
        ("downscale_missing", Value::Bool(config.downscale_missing)),
        (
            "window_threshold_offset",
            Value::Int(i64::from(config.window_threshold_offset)),
        ),
    ]
}

/// One node `id` (the tracked group) between
/// the frame input and the three outputs, with `config`'s ports set.
fn graph(
    registry: &PluginRegistry,
    id: &str,
    config: &TrackedGroupConfig,
) -> HostGraph<HandlerRegistry> {
    let node = |port: &str| PortHandle::new("detector", port);
    let mut builder = registry
        .graph_builder()
        .expect("builder")
        .input_typed::<FrameLease>(ports::FRAME)
        .and_then(|builder| builder.try_node_id(id, "detector"))
        .and_then(|builder| builder.try_connect(ports::FRAME, &node("frame")))
        .and_then(|builder| builder.try_connect(&node("detections"), ports::DETECTIONS))
        .and_then(|builder| builder.try_connect(&node("rejected"), ports::REJECTED))
        .and_then(|builder| builder.try_connect(&node("refined_corners"), ports::REFINED_CORNERS))
        .expect("graph");
    for (port, value) in constants(config) {
        builder = builder.const_input(&node(port), Some(value));
    }
    compile(registry, builder.build())
}

fn group_id(dictionary: Dictionary) -> &'static str {
    if dictionary.is_apriltag() {
        APRILTAG_TRACKED_DETECTOR_GROUP_ID
    } else {
        ARUCO_TRACKED_DETECTOR_GROUP_ID
    }
}

/// What the cases went through, from the direct detector's reports.
#[derive(Debug, Default)]
struct Coverage {
    frames: usize,
    full: usize,
    tracked: usize,
    recovery_passes: usize,
    recovered: usize,
    same_frame: usize,
    loss_full: usize,
    detections: usize,
    fine_bands: usize,
    fine_added: usize,
}

/// Runs `frames` through the staged group and `TrackedTagDetector` (on
/// `references`, the same frames with their half-size level, when `frames`
/// have none), asserting identical reports.
fn check(
    registry: &PluginRegistry,
    config: &TrackedGroupConfig,
    frames: &[Arc<FrameLease>],
    references: &[Arc<FrameLease>],
    what: &str,
    coverage: &mut Coverage,
) {
    let mut staged = graph(registry, group_id(config.dictionary), config);
    let mut detector = config.detector();
    let mut out = TrackedTagOutput::default();
    assert_eq!(frames.len(), references.len());
    for (index, (frame, reference)) in frames.iter().zip(references).enumerate() {
        let actual = run(&mut staged, frame);
        let level = reference.pyramid_level(1).expect("half level");
        let report = detector
            .apply_into(
                TrackedTagArgs {
                    frame: reference,
                    level,
                },
                &mut out,
            )
            .expect("direct");
        assert_eq!(
            actual,
            Frame::of(&out),
            "{what}: frame {index}, staged vs TrackedTagDetector"
        );
        coverage.frames += 1;
        coverage.full += usize::from(report.plan.full_search.is_some());
        coverage.tracked += usize::from(report.tracked_pass);
        coverage.recovery_passes += usize::from(report.recovery_pass);
        coverage.recovered += report.recovered;
        coverage.same_frame += usize::from(
            report.tracked_pass && report.plan.full_search == Some(FullSearchReason::TrackLost),
        );
        coverage.loss_full += usize::from(
            !report.tracked_pass && report.plan.full_search == Some(FullSearchReason::TrackLost),
        );
        coverage.fine_bands += usize::from(report.fine_band.is_some());
        coverage.fine_added += report.fine_added;
        coverage.detections += actual.detections.len();
    }
}

/// Markers drifting, jumping a little (recovery finds them), jumping far
/// (missed: a loss), leaving and coming back.
fn drifting_frames(
    kind: ArucoDictionaryKind,
    ids: &[u32],
    companion: bool,
) -> Vec<Arc<FrameLease>> {
    let mut shift = 0usize;
    (0..26usize)
        .map(|index| {
            shift += match index {
                8 => 26,
                14 => 110,
                21 => 60,
                _ => 3,
            };
            if shift > 220 {
                shift -= 200;
            }
            let shown = if (17..19).contains(&index) {
                &ids[..1]
            } else {
                ids
            };
            let frame = marker_scene(kind, shown, 640, 400, shift, 300 + index as u64);
            Arc::new(if companion {
                with_half_level(frame)
            } else {
                frame
            })
        })
        .collect()
}

fn cases(dictionary: Dictionary) -> Vec<(String, TrackedGroupConfig)> {
    let base = TrackedGroupConfig {
        dictionary,
        ..TrackedGroupConfig::default()
    };
    let mut cases = Vec::new();
    for loss_search in [
        LossSearch::Recover,
        LossSearch::NextFrame,
        LossSearch::SameFrame,
        LossSearch::Off,
    ] {
        cases.push((
            format!("{loss_search:?}"),
            TrackedGroupConfig {
                loss_search,
                ..base
            },
        ));
        cases.push((
            format!("{loss_search:?}, no change cue, escalate on every miss"),
            TrackedGroupConfig {
                loss_search,
                change_threshold: 0.0,
                loss_escalation_change: 0.0,
                full_search_every: 1000,
                ..base
            },
        ));
    }
    cases.push((
        "recover, two tracks, K = 2".into(),
        TrackedGroupConfig {
            max_tracks: 2,
            loss_full_search_after: 2,
            loss_escalation_change: 0.0,
            ..base
        },
    ));
    cases
}

#[test]
fn staged_tracked_groups_report_what_the_library_detector_reports() {
    let registry = registry();
    let mut coverage = Coverage::default();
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
        let frames = drifting_frames(kind, ids, true);
        for (name, config) in cases(dictionary) {
            check(
                &registry,
                &config,
                &frames,
                &frames,
                &format!("{dictionary:?} {name}"),
                &mut coverage,
            );
        }
        // No companion: the nodes downscale the level themselves.
        let plain = drifting_frames(kind, ids, false);
        check(
            &registry,
            &TrackedGroupConfig {
                dictionary,
                ..TrackedGroupConfig::default()
            },
            &plain,
            &frames,
            &format!("{dictionary:?} without a companion"),
            &mut coverage,
        );
    }
    // Every path of the staged group ran.
    assert!(coverage.tracked > coverage.frames / 2, "{coverage:?}");
    assert!(coverage.full > 0, "{coverage:?}");
    assert!(coverage.recovery_passes > 0, "{coverage:?}");
    assert!(coverage.recovered > 0, "{coverage:?}");
    assert!(coverage.same_frame > 0, "{coverage:?}");
    assert!(coverage.loss_full > 0, "{coverage:?}");
    assert!(coverage.detections > coverage.frames, "{coverage:?}");
}

/// Frames and levels the CPU reads uncached: the staged group reads them
/// through the one host copy per frame and reports what it reports for the
/// same frames in host memory.
#[test]
fn staged_group_reads_uncached_frames_as_host_frames() {
    let registry = registry();
    let config = TrackedGroupConfig {
        dictionary: Dictionary::AprilTag36h11,
        ..TrackedGroupConfig::default()
    };
    let host = drifting_frames(ArucoDictionaryKind::AprilTag36h11, &[5, 120], true);
    let mapped: Vec<_> = host.iter().map(|frame| Arc::new(uncached(frame))).collect();
    let id = group_id(config.dictionary);
    let mut on_host = graph(&registry, id, &config);
    let mut on_mapped = graph(&registry, id, &config);
    let mut found = 0;
    for (index, (host, mapped)) in host.iter().zip(&mapped).enumerate() {
        let expected = run(&mut on_host, host);
        assert_eq!(run(&mut on_mapped, mapped), expected, "{id}: frame {index}");
        found += expected.detections.len();
    }
    assert!(found > host.len(), "{found} detections");
}

/// The committed 16h5 webcam stills (`testing/aruco16h5_webcam_cases`) as
/// one stream, each still twice: with the change cue off the trackers carry
/// their tracks from one still to the next, so tracked frames miss, recover
/// and lose tags on real camera images.
#[test]
fn staged_tracked_group_matches_on_the_webcam_stills() {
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
    // The stills differ in size: group them by size, one stream each.
    let mut streams: Vec<Vec<Arc<FrameLease>>> = Vec::new();
    for (index, name) in names.iter().enumerate() {
        let frame = Arc::new(with_half_level(webcam_case(name, index as u64 + 1)));
        let size = common::size(&frame);
        let stream = match streams
            .iter_mut()
            .find(|stream| common::size(&stream[0]) == size)
        {
            Some(stream) => stream,
            None => {
                streams.push(Vec::new());
                streams.last_mut().expect("stream")
            }
        };
        stream.push(Arc::clone(&frame));
        stream.push(frame);
    }
    let mut coverage = Coverage::default();
    for frames in &streams {
        for loss_search in [LossSearch::Recover, LossSearch::SameFrame] {
            for change_threshold in [24.0, 0.0] {
                let config = TrackedGroupConfig {
                    dictionary: Dictionary::AprilTag16h5,
                    loss_search,
                    change_threshold,
                    ..TrackedGroupConfig::default()
                };
                check(
                    &registry,
                    &config,
                    frames,
                    frames,
                    &format!("webcam stills {loss_search:?} change {change_threshold}"),
                    &mut coverage,
                );
            }
        }
    }
    assert!(coverage.tracked > 0, "{coverage:?}");
    assert!(coverage.recovery_passes > 0, "{coverage:?}");
    assert!(coverage.detections > names.len(), "{coverage:?}");
}

/// The plan node runs on the tracked groups' settings (its detector starts
/// a sliced frame's searches), and the group runs the stage nodes.
#[test]
fn plan_ports_match_the_group_ports() {
    let types = daedalus::data::typing::TypeRegistry::new();
    use daedalus::runtime::config::NodeConfig;
    let group = TrackedGroupConfig::ports(&types);
    assert_eq!(tracked_group_ports().len(), group.len());
    let stages = tracked_group_stages();
    assert_eq!(stages.first().map(|stage| stage.1), Some(ids::TRACK_PLAN));
    assert_eq!(stages.last().map(|stage| stage.1), Some(ids::TRACK_UPDATE));
}

/// `shareable` (Daedalus's `daedalus.node.shareable`: deterministic and
/// side-effect free, so an `ExecutionDomain` may run one instance for
/// several graphs): the ArUco stages and the window search are; the
/// tracker's stages, which keep the track table across frames, are not.
#[test]
fn shareable_marks_follow_the_node_state() {
    use daedalus::planner::descriptor_metadata_value;
    use daedalus::registry::ids::NodeId;
    use daedalus::runtime::NODE_SHAREABLE_META_KEY;
    let registry = registry();
    let shareable = |id: &str| {
        let nodes = registry.transport_capabilities.nodes();
        let decl = nodes.get(&NodeId::new(id)).expect(id);
        descriptor_metadata_value(decl, NODE_SHAREABLE_META_KEY) == Some(Value::Bool(true))
    };
    for id in [
        ids::MASK_PREP,
        ids::MASK_PREP_RUNS,
        ids::QUADS,
        ids::QUADS_FROM_RUNS,
        ids::DECODE,
        ids::VALIDATE,
        ids::REFINE,
        ids::POSE,
        ids::MULTI_TAG_POSE,
        ids::TRACK_WINDOWS,
    ] {
        assert!(shareable(id), "{id} should be shareable");
    }
    for id in [ids::TRACK_PLAN, ids::TRACK_LOSS, ids::TRACK_UPDATE] {
        assert!(!shareable(id), "{id} keeps state across frames");
    }
}

/// Two flat detector graphs on one camera (`load_shared`): mask prep and
/// quads run once for both, decode and the rest per dictionary, and each
/// graph reports what it reports on its own.
#[test]
fn flat_detectors_share_mask_prep_and_quads() {
    use daedalus::engine::{Engine, EngineConfig, ExecutionDomain};
    use eidos_daedalus::templates::{DetectorTemplate, detector_graph};
    let registry = registry();
    let template = |dictionary| DetectorTemplate {
        dictionary,
        ..DetectorTemplate::default()
    };
    let graphs = [
        ("aruco", Dictionary::Aruco4x4_50),
        ("apriltag", Dictionary::AprilTag36h11),
    ]
    .map(|(name, dictionary)| {
        (
            name,
            detector_graph(&registry, &template(dictionary)).expect("graph"),
        )
    });
    let engine = Engine::new(EngineConfig::default()).expect("engine");
    let mut domain =
        ExecutionDomain::load_shared(&engine, &registry, graphs.clone()).expect("load shared");
    let explanation = domain.explain();
    let mut shared: Vec<&str> = explanation
        .shared_nodes
        .iter()
        .map(|node| node.node_id.as_str())
        .collect();
    shared.sort_unstable();
    assert_eq!(
        shared,
        [ids::MASK_PREP_RUNS, ids::QUADS_FROM_RUNS],
        "{explanation}"
    );
    let mut alone: Vec<_> = graphs
        .into_iter()
        .map(|(name, graph)| (name, compile(&registry, graph)))
        .collect();
    let frame = Arc::new(with_half_level(marker_scene(
        ArucoDictionaryKind::AprilTag36h11,
        &[5, 120],
        640,
        400,
        0,
        1,
    )));
    domain
        .push_payload(ports::FRAME, shared_frame_payload(Arc::clone(&frame)))
        .expect("push");
    assert!(domain.tick().is_ok());
    for (name, host) in &mut alone {
        let expected = run(host, &frame);
        let payload = domain
            .take_payload(name, ports::DETECTIONS)
            .expect("domain detections");
        let detections = payload.get_ref::<Detections>().expect("detections");
        assert_eq!(detections.detections.items, expected.detections, "{name}");
    }
}

/// A tracked group next to a full group on one camera: one graph each in
/// an `ExecutionDomain` (the frame routed to both), each reporting what it
/// reports alone. (In one graph the two groups' stage instances of the same
/// id would be scheduled by index, not along their edges: Daedalus's
/// schedule lists node ids. See `docs/daedalus.md`.)
#[test]
fn tracked_and_full_groups_share_a_camera_as_domain_graphs() {
    use daedalus::engine::{Engine, EngineConfig, ExecutionDomain};
    use eidos_daedalus::templates::{SearchMode, detector_group_graph_for};
    let registry = registry();
    let graphs = [
        ("full", SearchMode::Full),
        (
            "tracked",
            SearchMode::Tracked {
                full_search_every: 8,
            },
        ),
    ]
    .map(|(name, mode)| {
        (
            name,
            detector_group_graph_for(&registry, Dictionary::Aruco4x4_50, mode).expect("graph"),
        )
    });
    let engine = Engine::new(EngineConfig::default()).expect("engine");
    let mut domain = ExecutionDomain::new();
    for (name, graph) in graphs.clone() {
        domain
            .add_graph(
                name,
                engine.compile_registry(&registry, graph).expect("compile"),
            )
            .expect("add graph");
        domain
            .route_input(ports::FRAME, name, ports::FRAME)
            .expect("route");
    }
    let mut alone: Vec<_> = graphs
        .into_iter()
        .map(|(name, graph)| (name, compile(&registry, graph)))
        .collect();
    for frame in drifting_frames(ArucoDictionaryKind::Aruco4x4_50, &[3, 10, 17], true) {
        domain
            .push_payload(ports::FRAME, shared_frame_payload(Arc::clone(&frame)))
            .expect("push");
        assert!(domain.tick().is_ok());
        for (name, host) in &mut alone {
            let expected = run(host, &frame);
            let payload = domain
                .take_payload(name, ports::DETECTIONS)
                .expect("domain detections");
            let detections = payload.get_ref::<Detections>().expect("detections");
            assert_eq!(detections.detections.items, expected.detections, "{name}");
            for port in [ports::REJECTED, ports::REFINED_CORNERS] {
                let _ = domain.take_payload(name, port);
            }
        }
    }
}

/// One graph holding a full group and two tracked groups with different
/// settings, all fed the same frame: each reports exactly what it reports in
/// a graph of its own. The groups' stage instances share node ids, so this
/// holds only while Daedalus schedules instances along the edges rather
/// than by id.
/// A group in a test graph: its alias, group id and constant ports.
type GroupSpec = (&'static str, &'static str, Vec<(&'static str, Value)>);

/// `groups` (alias, group id, constants) in one graph, fed one frame, each
/// checked against a graph of its own.
fn check_one_graph(groups: &[GroupSpec]) {
    let registry = registry();
    let outputs = [ports::DETECTIONS, ports::REJECTED, ports::REFINED_CORNERS];
    let output_port = |alias: &str, port: &str| format!("{alias}_{port}");

    let mut builder = registry
        .graph_builder()
        .expect("builder")
        .input_typed::<FrameLease>(ports::FRAME)
        .expect("frame input");
    for (alias, id, _) in groups {
        builder = builder
            .try_node_id(id, alias)
            .and_then(|builder| {
                builder.try_connect(ports::FRAME, &PortHandle::new(*alias, "frame"))
            })
            .expect("group");
        for port in outputs {
            builder = builder
                .try_connect(
                    &PortHandle::new(*alias, port),
                    output_port(alias, port).as_str(),
                )
                .expect("output");
        }
    }
    for (alias, _, constants) in groups {
        for (port, value) in constants {
            builder = builder.const_input(&PortHandle::new(*alias, *port), Some(value.clone()));
        }
    }
    let mut together = compile(&registry, builder.build());

    let mut alone: Vec<_> = groups
        .iter()
        .map(|(alias, id, constants)| {
            let node = |port: &str| PortHandle::new("detector", port);
            let mut builder = registry
                .graph_builder()
                .expect("builder")
                .input_typed::<FrameLease>(ports::FRAME)
                .and_then(|builder| builder.try_node_id(id, "detector"))
                .and_then(|builder| builder.try_connect(ports::FRAME, &node("frame")))
                .and_then(|builder| builder.try_connect(&node("detections"), ports::DETECTIONS))
                .and_then(|builder| builder.try_connect(&node("rejected"), ports::REJECTED))
                .and_then(|builder| {
                    builder.try_connect(&node("refined_corners"), ports::REFINED_CORNERS)
                })
                .expect("graph");
            for (port, value) in constants {
                builder = builder.const_input(&node(port), Some(value.clone()));
            }
            (*alias, compile(&registry, builder.build()))
        })
        .collect();

    let frames = drifting_frames(ArucoDictionaryKind::Aruco4x4_50, &[3, 10, 17], true);
    let mut detections_seen = 0;
    for (index, frame) in frames.iter().enumerate() {
        together.push_payload(ports::FRAME, shared_frame_payload(Arc::clone(frame)));
        let telemetry = together.tick().expect("tick");
        together.recycle_telemetry(telemetry);
        for (alias, host) in &mut alone {
            let expected = run(host, frame);
            let take = |host: &mut HostGraph<HandlerRegistry>, port: &str| {
                host.take_payload(output_port(alias, port).as_str())
                    .unwrap_or_else(|| panic!("{alias}: frame {index}: no {port}"))
            };
            let detections = take(&mut together, ports::DETECTIONS);
            let detections = detections.get_ref::<Detections>().expect("detections type");
            let rejected = take(&mut together, ports::REJECTED);
            let refined = take(&mut together, ports::REFINED_CORNERS);
            let actual = Frame {
                detections: detections.detections.items.clone(),
                subpixel: detections.subpixel.items.clone(),
                rejected: rejected
                    .get_ref::<RejectedMarkers>()
                    .expect("rejected type")
                    .items
                    .clone(),
                refined: refined
                    .get_ref::<RefinedCorners>()
                    .expect("refined type")
                    .corners
                    .items
                    .clone(),
            };
            assert_eq!(
                actual, expected,
                "{alias}: frame {index}, one graph vs alone"
            );
            detections_seen += actual.detections.len();
        }
    }
    assert!(detections_seen > 0, "the frames held no markers");
}

fn groups_under_test() -> [GroupSpec; 3] {
    let dictionary = Dictionary::Aruco4x4_50;
    let mut configs = cases(dictionary).into_iter().map(|(_, config)| config);
    let first = configs.next().expect("recover case");
    let second = TrackedGroupConfig {
        full_search_every: 3,
        loss_search: LossSearch::SameFrame,
        ..first
    };
    let full_constants = vec![("dictionary", Value::String(dictionary.name().into()))];
    [
        ("full", ARUCO_DETECTOR_GROUP_ID, full_constants),
        (
            "tracked_a",
            ARUCO_TRACKED_DETECTOR_GROUP_ID,
            constants(&first),
        ),
        (
            "tracked_b",
            ARUCO_TRACKED_DETECTOR_GROUP_ID,
            constants(&second),
        ),
    ]
}

#[test]
fn full_and_tracked_groups_in_one_graph_report_what_each_reports_alone() {
    check_one_graph(&groups_under_test());
}

#[test]
fn one_full_and_one_tracked_group_in_one_graph() {
    let [full, tracked_a, _] = groups_under_test();
    check_one_graph(&[full, tracked_a]);
}

#[test]
fn two_tracked_groups_in_one_graph() {
    let [_, tracked_a, tracked_b] = groups_under_test();
    check_one_graph(&[tracked_a, tracked_b]);
}

/// `TrackingOverrides` names every tracking port of the group but the
/// template's own `full_search_every` and the on-demand `full_search`, and a
/// template with overrides runs as the detector with those settings.
#[test]
fn template_tracking_overrides_cover_the_tracking_ports_and_apply() {
    use daedalus::runtime::config::NodeConfig;
    use eidos_daedalus::templates::{
        TrackedDetectorTemplate, TrackingOverrides, tracked_detector_graph,
    };
    // The tracking ports: the mask level's two and those from
    // `full_search_every` on.
    let names = TrackedGroupConfig::port_names();
    let first = names
        .iter()
        .position(|name| *name == "full_search_every")
        .expect("tracking ports");
    let mut expected: Vec<&str> = ["pyramid_level", "downscale_missing"]
        .into_iter()
        .chain(names[first..].iter().copied())
        .filter(|name| !matches!(*name, "full_search_every" | "full_search"))
        .collect();
    let mut covered = TrackingOverrides::PORTS.to_vec();
    expected.sort_unstable();
    covered.sort_unstable();
    assert_eq!(covered, expected);

    let registry = registry();
    let dictionary = Dictionary::Aruco4x4_50;
    let template = TrackedDetectorTemplate {
        tracking: TrackingOverrides {
            loss_full_search_after: Some(0),
            margin_growth_misses: Some(6),
            ..TrackingOverrides::default()
        },
        ..TrackedDetectorTemplate::new(dictionary, 8)
    };
    // Every node of the expanded group carries its ports as constants: the
    // overridden ones hold the new values, and every other port is what the
    // default template sets.
    let graph = tracked_detector_graph(&registry, &template).expect("template graph");
    let default_graph =
        tracked_detector_graph(&registry, &TrackedDetectorTemplate::new(dictionary, 8))
            .expect("default template graph");
    let values = |graph: &daedalus::planner::Graph, port: &str| {
        graph
            .nodes
            .iter()
            .flat_map(|node| node.const_inputs.iter())
            .filter(|(name, _)| name == port)
            .map(|(_, value)| value.clone())
            .collect::<Vec<_>>()
    };
    for (port, value) in [("loss_full_search_after", 0), ("margin_growth_misses", 6)] {
        let set = values(&graph, port);
        assert!(!set.is_empty(), "{port} is not set");
        assert!(
            set.iter().all(|set| *set == Value::Int(value)),
            "{port}: {set:?}"
        );
        assert_ne!(set, values(&default_graph, port), "{port}");
    }
    for port in TrackingOverrides::PORTS
        .iter()
        .filter(|port| !matches!(**port, "loss_full_search_after" | "margin_growth_misses"))
    {
        assert_eq!(values(&graph, port), values(&default_graph, port), "{port}");
    }
    let mut host = compile(&registry, graph);
    let config = TrackedGroupConfig {
        dictionary,
        full_search_every: 8,
        loss_full_search_after: 0,
        margin_growth_misses: 6,
        ..TrackedGroupConfig::default()
    };
    let mut detector = config.detector();
    let mut out = TrackedTagOutput::default();
    let mut detections = 0;
    for (index, frame) in drifting_frames(ArucoDictionaryKind::Aruco4x4_50, &[3, 10, 17], true)
        .iter()
        .enumerate()
    {
        let actual = run(&mut host, frame);
        let level = frame.pyramid_level(1).expect("half level");
        detector
            .apply_into(TrackedTagArgs { frame, level }, &mut out)
            .expect("direct");
        assert_eq!(
            actual,
            Frame::of(&out),
            "frame {index}, template vs detector"
        );
        detections += actual.detections.len();
    }
    assert!(detections > 0, "the frames held no markers");
}

/// A tag too thin for the half-size level: the full-resolution band finds
/// it, the full-resolution windows (`detectors.track_fine_windows`) and
/// bands (`detectors.track_fine_band`) of the staged group report what the
/// detector reports.
#[test]
fn staged_tracked_group_matches_on_a_tag_too_thin_for_the_level() {
    let registry = registry();
    let frames: Vec<Arc<FrameLease>> = (0..40)
        .map(|index| Arc::new(thin_tag_scene(index)))
        .collect();
    let mut coverage = Coverage::default();
    for (name, config) in cases(Dictionary::AprilTag16h5) {
        check(
            &registry,
            &config,
            &frames,
            &frames,
            &format!("thin tag, {name}"),
            &mut coverage,
        );
    }
    assert!(coverage.fine_bands > 0, "{coverage:?}");
    assert!(coverage.fine_added > 0, "{coverage:?}");
    assert!(coverage.detections > 0, "{coverage:?}");
}
