//! The tracked groups, now stage nodes (`detectors.track_plan`,
//! `detectors.track_windows`, the ArUco stages, `detectors.track_loss`,
//! `detectors.track_update`), report exactly what
//! `TrackedTagDetector` called directly reports: every detection, sub-pixel
//! corner, refined corner and rejection, bit for bit and in order, frame by
//! frame, on every loss policy.

mod common;

use std::sync::Arc;

use common::{
    TestGraph, compile, half_level, marker_scene, registry, thin_tag_scene, uncached, webcam_case,
    with_half_level,
};
use daedalus::host::domain::Domain;
use daedalus::layers::graph::Lit;
use daedalus::prelude::{LoadedHost, Registry};
use eidos_aruco::{ArucoDetection2d, ArucoDictionaryKind, RefinedQuad, RejectedMarker};
use eidos_core::FrameLease;
use eidos_daedalus::aruco::{
    APRILTAG_TRACKED_DETECTOR_GROUP_ID, ARUCO_DETECTOR_GROUP_ID, ARUCO_TRACKED_DETECTOR_GROUP_ID,
    Dictionary, LossSearch, TrackedGroupConfig, ids, tracked_group_ports, tracked_group_stages,
};
use eidos_daedalus::templates::ports;
use eidos_daedalus::types::{Detections, RefinedCorners, RejectedMarkers};
use eidos_detectors::aruco::{FullSearchReason, TrackedTagArgs, TrackedTagOutput};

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

fn run(host: &mut LoadedHost, frame: &Arc<FrameLease>) -> Frame {
    host.host()
        .feed_typed(ports::FRAME, Arc::clone(frame))
        .expect("feed frame");
    let report = host.step().expect("tick");
    assert_eq!(report.faults, 0, "step faulted: {report:?}");
    let mut out = Frame::default();
    let detections = host
        .host()
        .take::<Detections>(ports::DETECTIONS)
        .expect("take detections")
        .expect("detections");
    out.detections = detections.detections.items.clone();
    out.subpixel = detections.subpixel.items.clone();
    let rejected = host
        .host()
        .take::<RejectedMarkers>(ports::REJECTED)
        .expect("take rejected")
        .expect("rejected");
    out.rejected = rejected.items.clone();
    let refined = host
        .host()
        .take::<RefinedCorners>(ports::REFINED_CORNERS)
        .expect("take refined")
        .expect("refined");
    out.refined = refined.corners.items.clone();
    out
}

/// The tracking ports a case sets, as constants.
fn constants(config: &TrackedGroupConfig) -> Vec<(&'static str, Lit)> {
    let loss = match config.loss_search {
        LossSearch::Off => "off",
        LossSearch::NextFrame => "next_frame",
        LossSearch::SameFrame => "same_frame",
        LossSearch::Recover => "recover",
    };
    vec![
        ("dictionary", Lit::Str(config.dictionary.name())),
        (
            "full_search_every",
            Lit::Int(i64::from(config.full_search_every)),
        ),
        ("max_tracks", Lit::Int(config.max_tracks as i64)),
        ("loss_search", Lit::Str(loss.into())),
        (
            "loss_escalation_change",
            Lit::Float(f64::from(config.loss_escalation_change)),
        ),
        (
            "change_threshold",
            Lit::Float(f64::from(config.change_threshold)),
        ),
        (
            "loss_full_search_after",
            Lit::Int(i64::from(config.loss_full_search_after)),
        ),
        ("downscale_missing", Lit::Bool(config.downscale_missing)),
        (
            "window_threshold_offset",
            Lit::Int(i64::from(config.window_threshold_offset)),
        ),
    ]
}

/// One node `id` (the tracked group) between
/// the frame input and the three outputs, with `config`'s ports set.
fn graph(registry: &Registry, id: &str, config: &TrackedGroupConfig) -> LoadedHost {
    let mut b = TestGraph::new();
    b.host_frame_input(ports::FRAME, false);
    b.add_node(id, "detector");
    b.from_host(ports::FRAME, "detector", "frame");
    b.to_host("detector", "detections", ports::DETECTIONS);
    b.to_host("detector", "rejected", ports::REJECTED);
    b.to_host("detector", "refined_corners", ports::REFINED_CORNERS);
    for (port, value) in constants(config) {
        b.set_const("detector", port, value);
    }
    compile(registry, b.build())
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
    registry: &Registry,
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
        let level = half_level(reference);
        let report = detector
            .apply_into(
                TrackedTagArgs {
                    frame: (&**reference).into(),
                    level: (&level).into(),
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

/// Frames from the `uncached` helper (on Styx `next`, host copies: no
/// uncached mapping to mock, ask B3): the staged group reads them in place
/// and reports what it reports for the same frames in host memory.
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
    let registry = registry();
    let plan = registry.entry(ids::TRACK_PLAN).expect("track_plan");
    let config_count: usize = plan.decl.config.iter().map(|c| c.fields.len()).sum();
    assert_eq!(tracked_group_ports().len(), config_count);
    let stages = tracked_group_stages();
    assert_eq!(stages.first().map(|stage| stage.1), Some(ids::TRACK_PLAN));
    assert_eq!(stages.last().map(|stage| stage.1), Some(ids::TRACK_UPDATE));
}

/// `shareable`: deterministic and side-effect free, so an execution domain
/// may run one instance for several graphs. The ArUco stages and the window
/// search are; the tracker's stages, which keep the track table across
/// frames, are not.
#[test]
fn shareable_marks_follow_the_node_state() {
    let registry = registry();
    let shareable = |id: &str| registry.entry(id).expect(id).decl.shareable;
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

/// Two flat detector graphs on one camera in a `Domain`: each graph reports
/// what it reports on its own.
#[test]
fn flat_detectors_share_mask_prep_and_quads() {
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
    .map(|(name, dictionary)| (name, detector_graph(&template(dictionary)).expect("graph")));
    let mut domain = Domain::new();
    for (name, graph) in &graphs {
        domain
            .add(name, compile(&registry, graph.clone()))
            .expect("add graph");
    }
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
    for (name, _) in &alone {
        domain
            .push_typed(name, ports::FRAME, Arc::clone(&frame))
            .expect("push");
    }
    assert!(domain.tick().is_ok());
    for (name, host) in &mut alone {
        let expected = run(host, &frame);
        let payload = domain
            .take(name, ports::DETECTIONS)
            .expect("take")
            .expect("domain detections");
        let detections = payload.typed::<Detections>().expect("detections");
        assert_eq!(detections.detections.items, expected.detections, "{name}");
    }
}

/// A tracked group next to a full group on one camera: one graph each in
/// a `Domain`, each reporting what it reports alone.
#[test]
fn tracked_and_full_groups_share_a_camera_as_domain_graphs() {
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
            detector_group_graph_for(Dictionary::Aruco4x4_50, mode).expect("graph"),
        )
    });
    let mut domain = Domain::new();
    for (name, graph) in &graphs {
        domain
            .add(name, compile(&registry, graph.clone()))
            .expect("add graph");
    }
    let mut alone: Vec<_> = graphs
        .into_iter()
        .map(|(name, graph)| (name, compile(&registry, graph)))
        .collect();
    for frame in drifting_frames(ArucoDictionaryKind::Aruco4x4_50, &[3, 10, 17], true) {
        for (name, _) in &alone {
            domain
                .push_typed(name, ports::FRAME, Arc::clone(&frame))
                .expect("push");
        }
        assert!(domain.tick().is_ok());
        for (name, host) in &mut alone {
            let expected = run(host, &frame);
            let payload = domain
                .take(name, ports::DETECTIONS)
                .expect("take")
                .expect("domain detections");
            let detections = payload.typed::<Detections>().expect("detections");
            assert_eq!(detections.detections.items, expected.detections, "{name}");
            for port in [ports::REJECTED, ports::REFINED_CORNERS] {
                let _ = domain.take(name, port);
            }
        }
    }
}

/// One graph holding a full group and two tracked groups with different
/// settings, all fed the same frame: each reports exactly what it reports in
/// a graph of its own.
type GroupSpec = (&'static str, &'static str, Vec<(&'static str, Lit)>);

/// `groups` (alias, group id, constants) in one graph, fed one frame, each
/// checked against a graph of its own.
fn check_one_graph(groups: &[GroupSpec]) {
    let registry = registry();
    let outputs = [ports::DETECTIONS, ports::REJECTED, ports::REFINED_CORNERS];
    let output_port = |alias: &str, port: &str| format!("{alias}_{port}");

    let mut b = TestGraph::new();
    b.host_frame_input(ports::FRAME, false);
    for (alias, id, _) in groups {
        b.add_node(id, alias);
        b.from_host(ports::FRAME, alias, "frame");
        for port in outputs {
            b.to_host(alias, port, output_port(alias, port).as_str());
        }
    }
    for (alias, _, constants) in groups {
        for (port, value) in constants {
            b.set_const(alias, port, value.clone());
        }
    }
    let mut together = compile(&registry, b.build());

    let mut alone: Vec<_> = groups
        .iter()
        .map(|(alias, id, constants)| {
            let mut b = TestGraph::new();
            b.host_frame_input(ports::FRAME, false);
            b.add_node(id, "detector");
            b.from_host(ports::FRAME, "detector", "frame");
            b.to_host("detector", "detections", ports::DETECTIONS);
            b.to_host("detector", "rejected", ports::REJECTED);
            b.to_host("detector", "refined_corners", ports::REFINED_CORNERS);
            for (port, value) in constants {
                b.set_const("detector", port, value.clone());
            }
            (*alias, compile(&registry, b.build()))
        })
        .collect();

    let frames = drifting_frames(ArucoDictionaryKind::Aruco4x4_50, &[3, 10, 17], true);
    let mut detections_seen = 0;
    for (index, frame) in frames.iter().enumerate() {
        together
            .host()
            .feed_typed(ports::FRAME, Arc::clone(frame))
            .expect("feed frame");
        let report = together.step().expect("tick");
        assert_eq!(report.faults, 0, "step faulted: {report:?}");
        for (alias, host) in &mut alone {
            let expected = run(host, frame);
            let detections = together
                .host()
                .take::<Detections>(output_port(alias, ports::DETECTIONS).as_str())
                .expect("take detections")
                .unwrap_or_else(|| panic!("{alias}: frame {index}: no detections"));
            let rejected = together
                .host()
                .take::<RejectedMarkers>(output_port(alias, ports::REJECTED).as_str())
                .expect("take rejected")
                .unwrap_or_else(|| panic!("{alias}: frame {index}: no rejected"));
            let refined = together
                .host()
                .take::<RefinedCorners>(output_port(alias, ports::REFINED_CORNERS).as_str())
                .expect("take refined")
                .unwrap_or_else(|| panic!("{alias}: frame {index}: no refined"));
            let actual = Frame {
                detections: detections.detections.items.clone(),
                subpixel: detections.subpixel.items.clone(),
                rejected: rejected.items.clone(),
                refined: refined.corners.items.clone(),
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
    let full_constants = vec![("dictionary", Lit::Str(dictionary.name()))];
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
    use daedalus::layers::graph::GraphBody;
    use eidos_daedalus::templates::{
        TrackedDetectorTemplate, TrackingOverrides, tracked_detector_graph,
    };
    let registry = registry();
    let plan = registry.entry(ids::TRACK_PLAN).expect("track_plan");
    let names: Vec<&str> = plan
        .decl
        .config
        .iter()
        .flat_map(|c| c.fields.iter().map(|p| p.name))
        .collect();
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
    let graph = tracked_detector_graph(&template).expect("template graph");
    let default_graph = tracked_detector_graph(&TrackedDetectorTemplate::new(dictionary, 8))
        .expect("default template graph");
    let values = |graph: &GraphBody, port: &str| {
        graph
            .nodes
            .iter()
            .filter_map(|node| {
                node.consts.get(port).cloned().or_else(|| {
                    let Some(Lit::Struct(fields)) = node.consts.get("config") else {
                        return None;
                    };
                    fields
                        .iter()
                        .find(|field| field.name == port)
                        .map(|field| field.value.clone())
                })
            })
            .collect::<Vec<_>>()
    };
    for (port, value) in [("loss_full_search_after", 0), ("margin_growth_misses", 6)] {
        let set = values(&graph, port);
        assert!(!set.is_empty(), "{port} is not set");
        assert!(
            set.iter().all(|set| *set == Lit::Int(value)),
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
        let level = half_level(frame);
        detector
            .apply_into(
                TrackedTagArgs {
                    frame: (&**frame).into(),
                    level: (&level).into(),
                },
                &mut out,
            )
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
