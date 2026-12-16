//! The node catalog a host or editor sees: node ids, port type keys, config
//! ports with defaults and ranges, the detector groups, and inspection of
//! every hand-off type.

mod common;

use std::sync::Arc;

use common::TestGraph;
use daedalus::host::{Dir, HostValue, ValueSerializers};
use daedalus_registry::{Entry, PortDecl, PortRule, Registry, TypeRef};
use daedalus_types::{Literal, TypeExpr, Typed};
use eidos_aruco::ArucoDictionaryKind;
use eidos_core::FrameLease;
use eidos_daedalus::aruco::{
    APRILTAG_DETECTOR_GROUP_ID, APRILTAG_TRACKED_DETECTOR_GROUP_ID, ARUCO_DETECTOR_GROUP_ID,
    ARUCO_TRACKED_DETECTOR_GROUP_ID, CalibrationUncertainty, Dictionary, TRACK_STATE_TYPE_KEY,
    detector_group_ports, ids, tracked_group_ports,
};
use eidos_daedalus::types;

fn entry<'a>(registry: &'a Registry, id: &str) -> &'a Entry {
    registry
        .entry(id)
        .unwrap_or_else(|| panic!("node {id} is registered"))
}

fn all_inputs(entry: &Entry) -> Vec<&PortDecl> {
    entry
        .decl
        .inputs
        .iter()
        .chain(entry.decl.config.iter().flat_map(|c| c.fields.iter()))
        .collect()
}

fn find_input<'a>(entry: &'a Entry, name: &str) -> &'a PortDecl {
    all_inputs(entry)
        .into_iter()
        .find(|port| port.name == name)
        .unwrap_or_else(|| panic!("{} has no input {name}", entry.decl.id))
}

/// The limits and step of config field `name` (each field carries its own).
fn find_rule<'a>(entry: &'a Entry, name: &str) -> Option<&'a PortRule> {
    entry
        .decl
        .config
        .iter()
        .flat_map(|c| c.fields.iter())
        .find(|field| field.name == name)
        .map(|field| &field.rule)
}

fn port_key(entry: &Entry, ports: &[PortDecl], name: &str) -> String {
    let port = ports
        .iter()
        .find(|port| port.name == name)
        .unwrap_or_else(|| panic!("port {name}"));
    match entry.port_type(port) {
        TypeRef::Key(k) => k.as_str().to_owned(),
        TypeRef::Expr(TypeExpr::Opaque(k)) => k.as_str().to_owned(),
        other => panic!("port {name}: unexpected type {other:?}"),
    }
}

fn host_field<'a>(value: &'a HostValue, name: &str) -> &'a HostValue {
    let HostValue::Struct(fields) = value else {
        panic!("expected struct for field {name} in {value:?}");
    };
    fields
        .iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v)
        .unwrap_or_else(|| panic!("field {name} in {value:?}"))
}

fn serializers() -> ValueSerializers {
    let mut s = ValueSerializers::new();
    eidos_daedalus::register_serializers(&mut s);
    s
}

/// `ids` names every hand-written node by its registered id, and nothing
/// else: the node macros spell the ids out, so the constants are checked.
#[test]
fn every_hand_written_id_is_registered() {
    let registry = common::registry();
    for id in ids::ALL {
        entry(&registry, id);
    }
    let short: Vec<String> = eidos_daedalus::catalog::HAND_WRITTEN
        .iter()
        .chain(eidos_daedalus::catalog::HAND_WRITTEN_ONLY)
        .map(|op| format!("eidos:{op}"))
        .collect();
    for id in ids::ALL {
        assert!(
            short.iter().any(|s| s == id),
            "{id} is in the catalog's hand-written lists"
        );
    }
}

#[test]
fn stage_nodes_carry_typed_ports_and_config_ranges() {
    let registry = common::registry();
    let stages = [
        (ids::MASK_PREP, "frame", "mask", types::MASK_TYPE_KEY),
        (ids::MASK_PREP_RUNS, "frame", "runs", types::RUNS_TYPE_KEY),
        (ids::QUADS, "mask", "quads", types::QUADS_TYPE_KEY),
        (ids::QUADS_FROM_RUNS, "runs", "quads", types::QUADS_TYPE_KEY),
        (
            ids::DECODE,
            "quads",
            "detections",
            types::DETECTIONS_TYPE_KEY,
        ),
        (
            ids::VALIDATE,
            "detections",
            "rejected",
            types::REJECTED_MARKERS_TYPE_KEY,
        ),
        (
            ids::REFINE,
            "detections",
            "refined_corners",
            types::REFINED_CORNERS_TYPE_KEY,
        ),
        (
            ids::POSE,
            "refined_corners",
            "poses",
            types::TAG_POSES_TYPE_KEY,
        ),
        (
            ids::POSE,
            "detections",
            "solutions",
            types::TAG_POSE_SOLUTIONS_TYPE_KEY,
        ),
        (
            ids::MULTI_TAG_POSE,
            "known_tags",
            "camera_pose",
            types::MULTI_TAG_POSE_TYPE_KEY,
        ),
    ];
    for (id, input, output, output_key) in stages {
        let e = entry(&registry, id);
        assert!(
            port_key(e, e.decl.inputs, input).starts_with(['e', 's']),
            "{id}"
        );
        assert_eq!(port_key(e, e.decl.outputs, output), output_key, "{id}");
    }
    let mask = entry(&registry, ids::MASK_PREP);
    assert_eq!(
        port_key(mask, mask.decl.inputs, "frame"),
        eidos_daedalus::pyramid::FRAME_PYRAMID_TYPE_KEY
    );
    let radius = find_input(mask, "radius");
    assert_eq!(radius.default, Some(Literal::Int(3)));
    let radius_rule = find_rule(mask, "radius").expect("radius rule");
    assert_eq!(radius_rule.min, Some(Literal::Int(1)));
    assert_eq!(radius_rule.max, Some(Literal::Int(15)));
    assert!(!radius.description.is_empty());

    let decode = entry(&registry, ids::DECODE);
    let dictionary = find_input(decode, "dictionary");
    assert!(dictionary.default.is_some());
    assert!(matches!(
        Dictionary::EXPR,
        TypeExpr::Enum(variants) if variants.iter().any(|v| v.name == "apriltag_36h11")
    ));
}

#[test]
fn detector_groups_expose_every_stage_parameter() {
    let registry = common::registry();
    let ports = detector_group_ports();
    for (id, dictionary) in [
        (ARUCO_DETECTOR_GROUP_ID, "aruco_4x4_50"),
        (APRILTAG_DETECTOR_GROUP_ID, "apriltag_36h11"),
    ] {
        let group = entry(&registry, id);
        assert_eq!(port_key(group, group.decl.inputs, "frame"), "styx:frame");
        let inputs = all_inputs(group);
        for (name, _) in &ports.config {
            assert!(
                inputs.iter().any(|port| port.name == *name),
                "{id} exposes {name}"
            );
        }
        for name in ports.outputs {
            assert!(
                group.decl.outputs.iter().any(|port| port.name == name),
                "{id}"
            );
        }
        let default = find_input(group, "dictionary").default;
        assert!(
            matches!(
                default,
                Some(Literal::Str(s)) if s == dictionary
            ) || matches!(
                default,
                Some(Literal::Enum(s, None)) if s == dictionary
            ),
            "{id}: {default:?}"
        );
    }
    let (_, feeds) = ports
        .config
        .iter()
        .find(|(name, _)| name == "dictionary")
        .expect("dictionary");
    assert_eq!(feeds, &["decode", "validate"]);
    assert!(!ports.config.iter().any(|(name, _)| name == "validate"));
}

#[test]
fn every_hand_off_type_is_inspectable() {
    let registry = common::registry();
    let serializers = serializers();
    let frame: Arc<FrameLease> = Arc::new(common::with_half_level(common::marker_scene(
        ArucoDictionaryKind::Aruco4x4_50,
        &[3, 10],
        320,
        200,
        0,
        1,
    )));
    let mut b = TestGraph::new();
    b.host_frame_input("frame", false);
    b.add_node(ids::MASK_PREP, "mask_prep");
    b.add_node(ids::MASK_PREP_RUNS, "runs");
    b.add_node(ids::QUADS, "quads");
    b.add_node(ids::DECODE, "decode");
    b.from_host("frame", "mask_prep", "frame");
    b.from_host("frame", "runs", "frame");
    b.from_host("frame", "decode", "frame");
    b.connect("mask_prep", "mask", "quads", "mask");
    b.connect("quads", "quads", "decode", "quads");
    b.to_host("mask_prep", "mask", "mask");
    b.to_host("runs", "runs", "runs");
    b.to_host("quads", "quads", "quads");
    b.to_host("decode", "detections", "detections");
    let mut host = common::compile(&registry, b.build());
    common::feed_frame(host.host(), "frame", &frame);
    let report = host.step().expect("tick");
    assert_eq!(report.faults, 0, "step faulted: {report:?}");
    let mut seen = Vec::new();
    for port in ["mask", "runs", "quads", "detections"] {
        let raw = host
            .host()
            .take_value(port)
            .expect("take")
            .unwrap_or_else(|| panic!("{port} produced no output"));
        let inspection = host.host().inspect_payload(&raw, &serializers);
        let value = inspection
            .value
            .unwrap_or_else(|| panic!("{port} is not inspectable"));
        match port {
            "mask" => {
                assert_eq!(inspection.summary.type_key.as_str(), types::MASK_TYPE_KEY);
                assert_eq!(host_field(&value, "level"), &HostValue::Int(1));
                assert_eq!(host_field(&value, "width"), &HostValue::Int(160));
                assert_eq!(host_field(&value, "frame_width"), &HostValue::Int(320));
                assert!(matches!(
                    host_field(&value, "foreground_pixels"),
                    HostValue::Int(count) if *count > 0
                ));
            }
            "runs" => {
                assert!(matches!(
                    host_field(&value, "run_count"),
                    HostValue::Int(count) if *count > 0
                ));
            }
            "quads" => {
                assert!(matches!(
                    host_field(&value, "quads"),
                    HostValue::List(quads) if !quads.is_empty()
                ));
            }
            "detections" => {
                let HostValue::List(detections) = host_field(&value, "detections") else {
                    panic!("detections list");
                };
                assert_eq!(detections.len(), 2);
                assert!(matches!(
                    host_field(&detections[0], "corners"),
                    HostValue::List(corners) if corners.len() == 4
                ));
            }
            other => panic!("unexpected output {other}"),
        }
        seen.push(port.to_owned());
    }
    seen.sort();
    assert_eq!(seen, ["detections", "mask", "quads", "runs"]);
}

/// A graph that sets no constant builds each config from its port defaults
/// (`from_literals` with nothing found); a caller of the library builds it with
/// `Default`. Both must be the same value, or a stored pipeline and the
/// library run different detectors.
macro_rules! check_defaults {
    ($($config:ty),* $(,)?) => {$(
        let from_ports = <$config>::from_literals(|_| None)
            .unwrap_or_else(|error| panic!("{}: {error:?}", stringify!($config)));
        assert_eq!(
            from_ports,
            <$config as Default>::default(),
            "{}: the port defaults and Default differ",
            stringify!($config)
        );
    )*};
}

#[test]
fn config_defaults_match_their_port_defaults() {
    let registry = common::registry();
    let faults = registry.config_faults();
    assert!(
        faults.is_empty(),
        "registry.config_faults() reported {} fault(s): {faults:#?}",
        faults.len()
    );
    // `TrackedGroupConfig` is expanded into group config ports rather than
    // bound directly to a single node's `config` struct, so check its
    // `Default` parity explicitly too.
    use eidos_daedalus::aruco::TrackedGroupConfig;
    check_defaults!(TrackedGroupConfig);
}

/// `input_transfer` reaches the refiner from the refine node's port and from
/// the tracked group's, and an unset port reads the frame's colour space.
#[test]
fn input_transfer_ports_reach_the_refiner() {
    use eidos_aruco::InputTransfer;
    use eidos_daedalus::aruco::{InputTransferSetting, RefineConfig, TrackedGroupConfig};
    assert_eq!(
        RefineConfig::default().stage_config().input_transfer,
        InputTransfer::FromFrame
    );
    for (name, setting, transfer) in [
        (
            "from_frame",
            InputTransferSetting::FromFrame,
            InputTransfer::FromFrame,
        ),
        (
            "linear",
            InputTransferSetting::Linear,
            InputTransfer::Linear,
        ),
        ("SRGB", InputTransferSetting::Srgb, InputTransfer::Srgb),
        ("bt709", InputTransferSetting::Bt709, InputTransfer::Bt709),
    ] {
        let value = Literal::Str(name);
        let lookup = |port: &str| (port == "input_transfer").then_some(&value);
        let refine = RefineConfig::from_literals(lookup).expect(name);
        assert_eq!(refine.input_transfer, setting);
        assert_eq!(refine.stage_config().input_transfer, transfer);
        let group = TrackedGroupConfig::from_literals(lookup).expect(name);
        assert_eq!(group.refine().stage_config().input_transfer, transfer);
    }
    let value = Literal::Str("gamma");
    assert!(
        RefineConfig::from_literals(|port| (port == "input_transfer").then_some(&value)).is_err()
    );
}

#[test]
fn tracked_groups_expose_the_group_ports_and_the_tracking_ports() {
    let registry = common::registry();
    let full = detector_group_ports();
    let tracked = tracked_group_ports();
    for (id, dictionary) in [
        (ARUCO_TRACKED_DETECTOR_GROUP_ID, "aruco_4x4_50"),
        (APRILTAG_TRACKED_DETECTOR_GROUP_ID, "apriltag_36h11"),
    ] {
        let group = entry(&registry, id);
        assert_eq!(port_key(group, group.decl.inputs, "frame"), "styx:frame");
        let inputs = all_inputs(group);
        for (name, _) in full.config.iter().filter(|(name, _)| name != "subpixel") {
            assert!(tracked.contains(name), "{id} has the group port {name}");
        }
        for name in [
            "full_search_every",
            "roi_margin",
            "roi_margin_side",
            "roi_margin_velocity",
            "max_tracks",
            "max_missed_frames",
            "loss_search",
            "change_threshold",
            "full_search",
        ] {
            assert!(
                inputs.iter().any(|port| port.name == name),
                "{id} exposes {name}"
            );
        }
        for name in &tracked {
            assert!(inputs.iter().any(|port| port.name == *name), "{id} {name}");
        }
        for name in full.outputs {
            assert!(
                group.decl.outputs.iter().any(|port| port.name == name),
                "{id}"
            );
        }
        let default = find_input(group, "dictionary").default;
        assert!(
            matches!(default, Some(Literal::Str(s)) if s == dictionary)
                || matches!(default, Some(Literal::Enum(s, None)) if s == dictionary),
            "{id}: {default:?}"
        );
    }
    let node = entry(&registry, ids::TRACK_PLAN);
    assert_eq!(
        port_key(node, node.decl.outputs, "track"),
        TRACK_STATE_TYPE_KEY
    );
}

/// The pose inputs and outputs inspect as structured values, the host
/// ports carry their type keys, and graph constants of the documented
/// shapes deserialize into the inputs.
#[test]
fn pose_types_are_inspectable_and_take_constants() {
    use eidos_daedalus::aruco::{MultiTagPoseConfig, PoseConfig};
    use eidos_daedalus::templates::{
        CameraInput, DetectorTemplate, MultiTagPoseTemplate, StructuredInput, detector_graph, ports,
    };
    let registry = common::registry();
    let serializers = serializers();
    let frame: Arc<FrameLease> = Arc::new(common::with_half_level(common::marker_scene(
        ArucoDictionaryKind::Aruco4x4_50,
        &[3, 10],
        320,
        200,
        0,
        1,
    )));
    let known_tags = types::KnownTagPoses {
        tags: vec![types::KnownTagValue {
            id: 3,
            side: 0.1,
            reference_from_tag: types::Pose3::default(),
            placement_covariance: None,
            placement_sigma_m: None,
            placement_sigma_rad: None,
        }],
    };
    let template = DetectorTemplate {
        pose: Some(PoseConfig::default()),
        multi_tag_pose: Some(MultiTagPoseTemplate {
            config: MultiTagPoseConfig::default(),
            known_tags: known_tags.clone(),
            extrinsics: StructuredInput::GraphInput,
        }),
        camera: CameraInput::GraphInput,
        ..DetectorTemplate::default()
    };
    let mut host = common::compile(&registry, detector_graph(&template).expect("graph"));
    let inputs: Vec<(String, String)> = host
        .host()
        .port_infos()
        .filter(|info| info.dir == Dir::Input)
        .map(|info| (info.name.to_owned(), info.type_key.to_owned()))
        .collect();
    for (name, key) in [
        (ports::CAMERA, types::CAMERA_CALIBRATION_TYPE_KEY),
        (ports::EXTRINSICS, types::CAMERA_EXTRINSICS_TYPE_KEY),
    ] {
        assert!(
            inputs
                .iter()
                .any(|(port, port_key)| port == name && port_key == key),
            "{name}: {inputs:?}"
        );
    }
    let camera = types::CameraCalibration {
        fx: 300.0,
        fy: 300.0,
        cx: 160.0,
        cy: 100.0,
        ..types::CameraCalibration::default()
    };
    host.host()
        .feed_typed(ports::CAMERA, Arc::new(camera))
        .expect("feed camera");
    host.host()
        .feed_typed(
            ports::EXTRINSICS,
            Arc::new(types::CameraExtrinsics::default()),
        )
        .expect("feed extrinsics");
    common::feed_frame(host.host(), ports::FRAME, &frame);
    let report = host.step().expect("tick");
    assert_eq!(report.faults, 0, "step faulted: {report:?}");

    let solutions_raw = host
        .host()
        .take_value(ports::POSE_SOLUTIONS)
        .expect("take")
        .expect("pose_solutions");
    let solutions_insp = host.host().inspect_payload(&solutions_raw, &serializers);
    assert_eq!(
        solutions_insp.summary.type_key.as_str(),
        types::TAG_POSE_SOLUTIONS_TYPE_KEY
    );
    let solutions_val = solutions_insp.value.expect("pose_solutions inspectable");
    assert_eq!(
        host_field(&solutions_val, "status"),
        &HostValue::Text("calibrated".into())
    );
    let HostValue::List(tags) = host_field(&solutions_val, "tags") else {
        panic!("tags list");
    };
    assert_eq!(tags.len(), 2);
    assert!(matches!(host_field(&tags[0], "best"), HostValue::Struct(_)));

    let multi_raw = host
        .host()
        .take_value(ports::MULTI_TAG_POSE)
        .expect("take")
        .expect("multi_tag_pose");
    let multi_insp = host.host().inspect_payload(&multi_raw, &serializers);
    assert_eq!(
        multi_insp.summary.type_key.as_str(),
        types::MULTI_TAG_POSE_TYPE_KEY
    );
    let multi_val = multi_insp.value.expect("multi_tag_pose inspectable");
    assert_eq!(
        host_field(&multi_val, "status"),
        &HostValue::Text("calibrated".into())
    );
    assert_eq!(host_field(&multi_val, "valid"), &HostValue::Bool(true));
    assert_eq!(host_field(&multi_val, "has_rig"), &HostValue::Bool(true));
    let rig = host_field(&multi_val, "reference_from_rig");
    assert!(matches!(
        host_field(host_field(rig, "rotation"), "w"),
        HostValue::Float(_)
    ));

    // The input values round-trip through their documented value shapes.
    let camera_value = camera.to_host_value();
    assert_eq!(
        host_field(&camera_value, "lens"),
        &HostValue::Text("pinhole".into())
    );
    let known_value = known_tags.to_host_value();
    assert!(matches!(known_value, HostValue::List(ref tags) if tags.len() == 1));
}

/// Every port of the main nodes carries a label, a group and the expert flag
/// on its `PortDecl`, and the expert ports are the ones marked.
#[test]
fn main_nodes_declare_their_display_metadata() {
    let registry = common::registry();
    let check = |id: &str| {
        let node = entry(&registry, id);
        for cfg in node.decl.config {
            for port in cfg.fields {
                assert!(!port.label.is_empty(), "{id}.{} has a label", port.name);
                assert!(!port.group.is_empty(), "{id}.{} has a group", port.name);
            }
        }
        node
    };
    let tracked = check(ids::TRACK_PLAN);
    let radius = find_input(tracked, "radius");
    assert_eq!(radius.group, "Mask prep");
    assert_eq!(radius.unit, "px");
    assert!(find_input(tracked, "dp_min_x100").advanced);
    assert!(!find_input(tracked, "full_search_every").advanced);
    check(ids::LIVE_MAP);
    check(ids::DENSE_MAP);
    check(ids::CALIBRATION_CAMERA);
}

/// Metre and pixel ports step finely enough to set their values (a tag's
/// 0.1651 m is not reachable in steps of 1.0), and every enum type exposes its
/// variants via `Typed::EXPR`.
#[test]
fn metre_and_pixel_ports_step_finely_and_enums_expose_their_options() {
    let registry = common::registry();
    let step = |id: &str, name: &str| match find_rule(entry(&registry, id), name)
        .and_then(|rule| rule.step)
    {
        Some(Literal::Float(step)) => step,
        other => panic!("{id}.{name} step: {other:?}"),
    };
    assert_eq!(step(ids::POSE, "tag_size_m"), 0.0001);
    assert_eq!(step(ids::POSE, "focal_sigma_px"), 0.1);
    assert_eq!(step(ids::POSE, "principal_sigma_px"), 0.1);
    assert_eq!(step(ids::MULTI_TAG_POSE, "focal_sigma_px"), 0.1);
    assert_eq!(step(ids::MULTI_TAG_POSE, "principal_sigma_px"), 0.1);
    assert_eq!(step(ids::LIVE_MAP, "tag_size_m"), 0.0001);
    assert_eq!(step(ids::PNP_SQUARE, "side"), 0.0001);
    assert_eq!(step(ids::DENSE_MAP, "min_depth_m"), 0.01);
    assert_eq!(step(ids::DENSE_MAP, "max_depth_m"), 0.1);
    assert_eq!(step(ids::TRACK_PLAN, "roi_margin"), 1.0);

    for (name, expr) in [
        ("eidos:aruco_dictionary", Dictionary::EXPR),
        ("eidos:lens_model", eidos_daedalus::aruco::Lens::EXPR),
        (
            "eidos:lens_setting",
            eidos_daedalus::mapping::LensSetting::EXPR,
        ),
        (
            "eidos:calibration_uncertainty",
            CalibrationUncertainty::EXPR,
        ),
    ] {
        assert!(
            matches!(expr, TypeExpr::Enum(variants) if !variants.is_empty()),
            "{name} lists its variants"
        );
    }
}

/// The tracked detector template sets `EdgePolicyDoc::PerTick` on every
/// conditional/fanned edge that `aruco::group` marks `PerTick`, so skipped
/// optional stages cannot leak stale values into a later tick.
#[test]
fn tracked_template_sets_per_tick_on_fanned_stage_edges() {
    use daedalus::layers::graph::EdgePolicyDoc;
    use eidos_daedalus::templates::{TrackedDetectorTemplate, tracked_detector_graph};

    let graph = tracked_detector_graph(&TrackedDetectorTemplate::new(Dictionary::AprilTag36h11, 8))
        .expect("tracked template");

    let expected: &[(&str, &str)] = &[
        ("windows", "windows"),
        ("fine_windows", "windows"),
        ("fine_windows", "full_frame"),
        ("loss", "windows"),
        ("update", "full_frame"),
        ("second_windows", "windows"),
        ("second_fine_windows", "windows"),
        ("second_fine_windows", "detections"),
        ("second_decode", "quads"),
        ("second_refine", "detections"),
        ("update", "second_quads"),
    ];

    for &(alias, port) in expected {
        let node_idx = graph
            .nodes
            .iter()
            .position(|n| n.label.as_deref() == Some(alias))
            .unwrap_or_else(|| panic!("missing label {alias}"));
        let matching: Vec<_> = graph
            .edges
            .iter()
            .filter(|e| e.to.node as usize == node_idx && e.to.port == port)
            .collect();
        assert_eq!(matching.len(), 1, "expected 1 edge to {alias}.{port}");
        assert_eq!(
            matching[0].policy,
            EdgePolicyDoc::PerTick,
            "{alias}.{port} must use EdgePolicyDoc::PerTick"
        );
    }
}

/// B10 node metrics (`decode`, `validate`, `refine`, `apriltag_pose`) are
/// declared and recorded when `LoadOptions::node_metrics` is enabled.
#[test]
fn stage_nodes_emit_b10_node_metrics() {
    use daedalus::prelude::{Config, LoadOptions, LoadedHost, plan};
    use daedalus_cpu::CpuBackend;
    use eidos_daedalus::templates::{DetectorTemplate, detector_graph, ports};

    let registry = common::registry();
    let body = detector_graph(&DetectorTemplate::apriltag()).expect("detector graph");
    let planned =
        plan(&body, &registry, &[&CpuBackend], &Config::default()).expect("plan detector graph");
    let mut loaded = LoadedHost::load(
        planned,
        LoadOptions {
            node_metrics: true,
            ..LoadOptions::default()
        },
    )
    .expect("load with node_metrics");

    let frame = Arc::new(common::marker_scene(
        ArucoDictionaryKind::AprilTag36h11,
        &[0, 1],
        320,
        240,
        0,
        1,
    ));
    common::feed_frame(loaded.host(), ports::FRAME, &frame);
    let report = loaded.step().expect("step");
    assert_eq!(report.faults, 0, "step faulted: {report:?}");

    let metrics = loaded.metrics();
    for expected in [
        "decode_ns",
        "decoded",
        "validate_ns",
        "kept",
        "rejected",
        "refine_ns",
        "refined",
    ] {
        assert!(
            metrics.iter().any(|m| m.name == expected),
            "missing B10 metric `{expected}` in {metrics:?}"
        );
    }
    assert!(
        !loaded.metric_rows().is_empty(),
        "expected non-empty B10 metric rows after stepping detector_graph"
    );
}

#[test]
fn enum_parameters_expose_canonical_choices_in_policy_and_schema() {
    let registry = common::registry();

    // Every enum config port exposes `one_of:...` in its `PortRule::policy`.
    let expected_policies: &[(&str, &str, &[&str])] = &[
        (ids::DEPTH_STEREO, "algorithm", &["sgbm", "bm"]),
        (
            ids::LIVE_MAP,
            "dictionary",
            &["apriltag_36h11", "aruco_4x4_50"],
        ),
        (ids::LIVE_MAP, "lens_model", &["auto", "pinhole", "fisheye"]),
        (ids::ML_DEPTH, "accelerator", &["auto", "cpu", "npu"]),
        (ids::ML_YOLO_DETECT, "accelerator", &["auto", "cpu", "npu"]),
        (ids::ML_CLASSIFY, "accelerator", &["auto", "cpu", "npu"]),
        (ids::DENSE_MAP, "backend", &["auto", "cpu", "gpu"]),
        (
            ids::CALIBRATION_CAMERA,
            "lens_model",
            &["auto", "pinhole", "fisheye"],
        ),
        (ids::CALIBRATION_CAMERA, "capture_mode", &["auto", "manual"]),
        (
            ids::DECODE,
            "sampler",
            &["point", "mean3x3_otsu", "mean3x3_best_hamming"],
        ),
        (
            ids::REFINE,
            "input_transfer",
            &["from_frame", "linear", "srgb", "bt709"],
        ),
        (
            ids::POSE,
            "calibration_uncertainty",
            &["from_calibration", "estimated", "known", "custom"],
        ),
        (
            ids::MULTI_TAG_POSE,
            "calibration_uncertainty",
            &["from_calibration", "estimated", "known", "custom"],
        ),
        (
            "eidos:draw.heat_map",
            "color_map",
            &["grayscale", "blue_red"],
        ),
    ];

    for &(node_id, port_name, required_choices) in expected_policies {
        let node = entry(&registry, node_id);
        let rule = find_rule(node, port_name)
            .or_else(|| {
                node.decl
                    .inputs
                    .iter()
                    .find(|p| p.name == port_name)
                    .map(|p| &p.rule)
            })
            .unwrap_or_else(|| panic!("{node_id}.{port_name} missing PortRule"));
        assert!(
            rule.policy.starts_with("one_of:"),
            "{node_id}.{port_name} policy must start with `one_of:`, got `{}`",
            rule.policy
        );
        let choices: Vec<&str> = rule
            .policy
            .trim_start_matches("one_of:")
            .split(',')
            .collect();
        for &choice in required_choices {
            assert!(
                choices.contains(&choice),
                "{node_id}.{port_name} choices `{}` missing `{choice}`",
                rule.policy
            );
        }
        if node_id == "eidos:draw.heat_map" && port_name == "color_map" {
            assert_eq!(rule.options, &["blue_red", "grayscale"]);
        }
    }

    // And every registered enum config port type's TypeExpr::Enum lists exact canonical lowercase variants.
    for (type_key, expected_variants) in [
        ("eidos:stereo_algorithm", &["sgbm", "bm"][..]),
        ("eidos:ml_accelerator", &["auto", "cpu", "npu"][..]),
        ("eidos:lens_setting", &["auto", "pinhole", "fisheye"][..]),
        ("eidos:compute_backend", &["auto", "cpu", "gpu"][..]),
        ("eidos:calibration_capture", &["auto", "manual"][..]),
    ] {
        let record = registry
            .types()
            .records()
            .find(|r| r.key.as_str() == type_key)
            .unwrap_or_else(|| panic!("missing registered enum type `{type_key}`"));
        let TypeExpr::Enum(variants) = record.expr else {
            panic!(
                "expected TypeExpr::Enum for `{type_key}`, got {:?}",
                record.expr
            );
        };
        let names: Vec<&str> = variants.iter().map(|v| v.name).collect();
        assert_eq!(names, expected_variants, "enum variants for `{type_key}`");
    }

    // Helper enums that are not standalone node ports also expose canonical lowercase TypeExpr::Enum variants.
    for (label, expr, expected_variants) in [
        (
            "eidos:lens_model",
            eidos_daedalus::aruco::Lens::EXPR,
            &["pinhole", "fisheye", "unknown"][..],
        ),
        (
            "eidos:pnp_algorithm",
            eidos_daedalus::pnp::PnpAlgorithm::EXPR,
            &["sqpnp", "epnp", "p3p"][..],
        ),
        (
            "eidos:pnp_ransac_sample",
            eidos_daedalus::pnp::RansacSample::EXPR,
            &["p3p", "epnp"][..],
        ),
        (
            "eidos:feature_detector",
            eidos_daedalus::feature_tracks::FeatureDetector::EXPR,
            &["shi_tomasi", "harris", "fast"][..],
        ),
    ] {
        let TypeExpr::Enum(variants) = expr else {
            panic!("expected TypeExpr::Enum for `{label}`, got {expr:?}");
        };
        let names: Vec<&str> = variants.iter().map(|v| v.name).collect();
        assert_eq!(names, expected_variants, "enum variants for `{label}`");
    }
}
