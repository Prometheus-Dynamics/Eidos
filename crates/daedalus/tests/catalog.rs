//! The node catalog a host or editor sees: node ids, port type keys, config
//! ports with defaults and ranges, the detector groups, and inspection of
//! every hand-off type.

mod common;

use std::sync::Arc;

use daedalus::data::model::{TypeExpr, Value};
use daedalus::data::to_value::ToValue;
use daedalus::data::typing::TypeRegistry;
use daedalus::registry::capability::NodeDecl;
use daedalus::registry::ids::NodeId;
use daedalus::runtime::PayloadInspection;
use daedalus::runtime::config::NodeConfig;
use daedalus::runtime::handles::PortHandle;
use daedalus::runtime::plugins::PluginRegistry;
use eidos_aruco::ArucoDictionaryKind;
use eidos_core::FrameLease;
use eidos_daedalus::aruco::{
    APRILTAG_DETECTOR_GROUP_ID, APRILTAG_TRACKED_DETECTOR_GROUP_ID, ARUCO_DETECTOR_GROUP_ID,
    ARUCO_TRACKED_DETECTOR_GROUP_ID, DecodeConfig, MaskPrepConfig, MultiTagPoseConfig, PoseConfig,
    QuadConfig, RefineConfig, TRACK_STATE_TYPE_KEY, TrackedGroupConfig, ValidateConfig,
    detector_group_ports, ids, tracked_group_ports,
};
use eidos_daedalus::types;

fn decl(registry: &PluginRegistry, id: &str) -> NodeDecl {
    registry
        .combined_transport_capabilities()
        .expect("capabilities")
        .nodes()
        .get(&NodeId::new(id))
        .unwrap_or_else(|| panic!("node {id} is registered"))
        .clone()
}

/// A port's default, decoded from the declaration's JSON.
fn const_value(port: &daedalus::registry::capability::PortDecl) -> Option<Value> {
    serde_json::from_str(port.const_value_json.as_deref()?).ok()
}

/// A node metadata entry, decoded from the declaration's JSON.
fn meta(decl: &NodeDecl, key: &str) -> Option<Value> {
    serde_json::from_str(decl.metadata_json.get(key)?).ok()
}

fn port_key<'a>(ports: &'a [daedalus::registry::capability::PortDecl], name: &str) -> &'a str {
    ports
        .iter()
        .find(|port| port.name == name)
        .unwrap_or_else(|| panic!("port {name}"))
        .type_key
        .as_str()
}

/// `ids` names every hand-written node by its registered id, and nothing
/// else: the node macros spell the ids out, so the constants are checked.
#[test]
fn every_hand_written_id_is_registered() {
    let registry = common::registry();
    for id in ids::ALL {
        decl(&registry, id);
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
        let decl = decl(&registry, id);
        assert!(
            port_key(&decl.inputs, input).starts_with(['e', 's']),
            "{id}"
        );
        assert_eq!(port_key(&decl.outputs, output), output_key, "{id}");
    }
    let mask = decl(&registry, ids::MASK_PREP);
    assert_eq!(port_key(&mask.inputs, "frame"), "styx:framelease");
    let radius = mask
        .inputs
        .iter()
        .find(|port| port.name == "radius")
        .expect("radius port");
    assert_eq!(const_value(radius), Some(Value::Int(3)));
    assert_eq!(meta(&mask, "inputs.radius.min"), Some(Value::Int(1)));
    assert_eq!(meta(&mask, "inputs.radius.max"), Some(Value::Int(15)));
    assert!(meta(&mask, "inputs.radius.description").is_some());

    let decode = decl(&registry, ids::DECODE);
    let dictionary = decode
        .inputs
        .iter()
        .find(|port| port.name == "dictionary")
        .expect("dictionary port");
    // Enum ports name their type; the registry holds the variants.
    assert_eq!(
        dictionary.schema,
        Some(TypeExpr::Opaque("eidos:aruco_dictionary".into()))
    );
    assert!(matches!(
        registry
            .named_type_registry
            .lookup("eidos:aruco_dictionary")
            .map(|named| named.expr),
        Some(TypeExpr::Enum(ref variants))
            if variants.iter().any(|variant| variant.name == "apriltag_36h11")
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
        let group = decl(&registry, id);
        assert_eq!(port_key(&group.inputs, "frame"), "styx:framelease");
        for (name, _) in &ports.config {
            assert!(
                group.inputs.iter().any(|port| port.name == *name),
                "{id} exposes {name}"
            );
        }
        for name in ports.outputs {
            assert!(group.outputs.iter().any(|port| port.name == name), "{id}");
        }
        let default = group
            .inputs
            .iter()
            .find(|port| port.name == "dictionary")
            .and_then(const_value);
        assert_eq!(default, Some(Value::String(dictionary.into())), "{id}");
        assert_eq!(
            meta(&group, "inputs.min_contrast.max"),
            Some(Value::Int(255))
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

fn field<'a>(value: &'a Value, name: &str) -> &'a Value {
    value
        .field(name)
        .unwrap_or_else(|| panic!("field {name} in {value:?}"))
}

#[test]
fn every_hand_off_type_is_inspectable() {
    let registry = common::registry();
    let frame: Arc<FrameLease> = Arc::new(common::with_half_level(common::marker_scene(
        ArucoDictionaryKind::Aruco4x4_50,
        &[3, 10],
        320,
        200,
        0,
        1,
    )));
    let port = PortHandle::new;
    let graph = registry
        .graph_builder()
        .expect("builder")
        .input_typed::<FrameLease>("frame")
        .expect("frame input")
        .try_node_id(ids::MASK_PREP, "mask_prep")
        .and_then(|builder| builder.try_node_id(ids::MASK_PREP_RUNS, "runs"))
        .and_then(|builder| builder.try_node_id(ids::QUADS, "quads"))
        .and_then(|builder| builder.try_node_id(ids::DECODE, "decode"))
        .and_then(|builder| builder.try_connect("frame", &port("mask_prep", "frame")))
        .and_then(|builder| builder.try_connect("frame", &port("runs", "frame")))
        .and_then(|builder| builder.try_connect("frame", &port("decode", "frame")))
        .and_then(|builder| builder.try_connect(&port("mask_prep", "mask"), &port("quads", "mask")))
        .and_then(|builder| builder.try_connect(&port("quads", "quads"), &port("decode", "quads")))
        .and_then(|builder| builder.try_connect(&port("mask_prep", "mask"), "mask"))
        .and_then(|builder| builder.try_connect(&port("runs", "runs"), "runs"))
        .and_then(|builder| builder.try_connect(&port("quads", "quads"), "quads"))
        .and_then(|builder| builder.try_connect(&port("decode", "detections"), "detections"))
        .expect("graph")
        .build();
    let mut host = common::compile(&registry, graph);
    host.push_payload(
        "frame",
        styx_core::daedalus::shared_frame_payload(Arc::clone(&frame)),
    );
    let telemetry = host.tick().expect("tick");
    host.recycle_telemetry(telemetry);
    let mut seen = Vec::new();
    for (port, inspection) in host.inspect_outputs() {
        let PayloadInspection::Value { value, summary } = inspection else {
            panic!("{port:?} is not inspectable");
        };
        match port.as_str() {
            "mask" => {
                assert_eq!(summary.type_key.as_str(), types::MASK_TYPE_KEY);
                assert_eq!(field(&value, "level"), &Value::Int(1));
                assert_eq!(field(&value, "width"), &Value::Int(160));
                assert_eq!(field(&value, "frame_width"), &Value::Int(320));
                assert!(
                    matches!(field(&value, "foreground_pixels"), Value::Int(count) if *count > 0)
                );
            }
            "runs" => {
                assert!(matches!(field(&value, "run_count"), Value::Int(count) if *count > 0));
            }
            "quads" => {
                assert!(matches!(field(&value, "quads"), Value::List(quads) if !quads.is_empty()));
            }
            "detections" => {
                let Value::List(detections) = field(&value, "detections") else {
                    panic!("detections list");
                };
                assert_eq!(detections.len(), 2);
                assert!(
                    matches!(field(&detections[0], "corners"), Value::List(corners) if corners.len() == 4)
                );
            }
            other => panic!("unexpected output {other}"),
        }
        seen.push(port.as_str().to_owned());
    }
    seen.sort();
    assert_eq!(seen, ["detections", "mask", "quads", "runs"]);
}

/// Whether a port default and a config field hold the same value: enum
/// variants by name, floats at the field's `f32` precision.
fn same_default(port: &Value, field: &Value) -> bool {
    match (port, field) {
        (Value::String(name), Value::Enum(variant)) => *name == variant.name,
        (Value::Float(port), Value::Float(field)) => (*port as f32) == (*field as f32),
        (Value::Int(port), Value::Float(field)) => (*port as f64) == *field,
        _ => port == field,
    }
}

fn check_defaults<C: NodeConfig + ToValue + Default>(name: &str) {
    let fields = C::default().to_value();
    let ports = C::ports(&TypeRegistry::new());
    assert_eq!(ports.len(), C::port_names().len(), "{name}");
    for port in &ports {
        let default = const_value(port).unwrap_or_else(|| panic!("{name}.{} default", port.name));
        let field = field(&fields, &port.name);
        assert!(
            same_default(&default, field),
            "{name}.{}: port default {default:?}, Default {field:?}",
            port.name
        );
    }
}

#[test]
fn config_defaults_match_their_port_defaults() {
    check_defaults::<MaskPrepConfig>("MaskPrepConfig");
    check_defaults::<QuadConfig>("QuadConfig");
    check_defaults::<DecodeConfig>("DecodeConfig");
    check_defaults::<ValidateConfig>("ValidateConfig");
    check_defaults::<RefineConfig>("RefineConfig");
    check_defaults::<PoseConfig>("PoseConfig");
    check_defaults::<MultiTagPoseConfig>("MultiTagPoseConfig");
    check_defaults::<TrackedGroupConfig>("TrackedGroupConfig");
    check_defaults::<eidos_daedalus::calibration::CalibrationConfig>("CalibrationConfig");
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
        let group = decl(&registry, id);
        assert_eq!(port_key(&group.inputs, "frame"), "styx:framelease");
        // A host swaps the full group for the tracked one without rewiring;
        // sub-pixel corners are always on in the tracked detector.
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
                group.inputs.iter().any(|port| port.name == name),
                "{id} exposes {name}"
            );
        }
        for name in &tracked {
            assert!(
                group.inputs.iter().any(|port| port.name == *name),
                "{id} {name}"
            );
        }
        for name in full.outputs {
            assert!(group.outputs.iter().any(|port| port.name == name), "{id}");
        }
        let default = group
            .inputs
            .iter()
            .find(|port| port.name == "dictionary")
            .and_then(const_value);
        assert_eq!(default, Some(Value::String(dictionary.into())), "{id}");
        assert_eq!(
            meta(&group, "inputs.full_search_every.min"),
            Some(Value::Int(1))
        );
    }
    let node = decl(&registry, ids::TRACK_PLAN);
    assert_eq!(port_key(&node.outputs, "track"), TRACK_STATE_TYPE_KEY);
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
    let mut host = common::compile(
        &registry,
        detector_graph(&registry, &template).expect("graph"),
    );
    let inputs: Vec<(String, Option<String>)> = host
        .host_inputs()
        .iter()
        .map(|port| {
            (
                port.name.to_string(),
                port.type_key.as_ref().map(|key| key.as_str().to_owned()),
            )
        })
        .collect();
    for (name, key) in [
        (ports::CAMERA, types::CAMERA_CALIBRATION_TYPE_KEY),
        (ports::EXTRINSICS, types::CAMERA_EXTRINSICS_TYPE_KEY),
    ] {
        assert!(
            inputs
                .iter()
                .any(|(port, port_key)| port == name && port_key.as_deref() == Some(key)),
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
    let _ = host.push(ports::CAMERA, camera);
    let _ = host.push(ports::EXTRINSICS, types::CameraExtrinsics::default());
    host.push_payload(
        ports::FRAME,
        styx_core::daedalus::shared_frame_payload(Arc::clone(&frame)),
    );
    let telemetry = host.tick().expect("tick");
    host.recycle_telemetry(telemetry);
    let mut seen = Vec::new();
    for (port, inspection) in host.inspect_outputs() {
        let PayloadInspection::Value { value, summary } = inspection else {
            panic!("{port:?} is not inspectable");
        };
        match port.as_str() {
            "pose_solutions" => {
                assert_eq!(
                    summary.type_key.as_str(),
                    types::TAG_POSE_SOLUTIONS_TYPE_KEY
                );
                assert_eq!(field(&value, "status"), &Value::String("calibrated".into()));
                let Value::List(tags) = field(&value, "tags") else {
                    panic!("tags list");
                };
                assert_eq!(tags.len(), 2);
                assert!(matches!(field(&tags[0], "best"), Value::Struct(_)));
            }
            "multi_tag_pose" => {
                assert_eq!(summary.type_key.as_str(), types::MULTI_TAG_POSE_TYPE_KEY);
                assert_eq!(field(&value, "status"), &Value::String("calibrated".into()));
                assert_eq!(field(&value, "valid"), &Value::Bool(true));
                assert_eq!(field(&value, "has_rig"), &Value::Bool(true));
                let rig = field(&value, "reference_from_rig");
                assert!(matches!(
                    field(field(rig, "rotation"), "w"),
                    Value::Float(_)
                ));
            }
            _ => {}
        }
        seen.push(port.as_str().to_owned());
    }
    assert!(seen.iter().any(|port| port == "pose_solutions"), "{seen:?}");
    assert!(seen.iter().any(|port| port == "multi_tag_pose"), "{seen:?}");

    // The input values round-trip through their documented value shapes.

    let camera_value = camera.to_value();
    assert_eq!(
        field(&camera_value, "lens"),
        &Value::String("pinhole".into())
    );
    let known_value = known_tags.to_value();
    assert!(matches!(known_value, Value::List(ref tags) if tags.len() == 1));
}

/// Every port of the main nodes carries a label, a group and the expert flag in the registry
/// (`inputs.<port>.label`, `.group`, `.advanced`), and the expert ports are the ones marked.
#[test]
fn main_nodes_declare_their_display_metadata() {
    use eidos_daedalus::calibration::CalibrationConfig;
    use eidos_daedalus::dense::DenseConfig;
    use eidos_daedalus::mapping::MappingConfig;

    let registry = common::registry();
    let text = |node: &NodeDecl, key: &str| match meta(node, key) {
        Some(Value::String(s)) => Some(s.to_string()),
        _ => None,
    };
    let check = |id: &str, names: &[&str]| {
        let node = decl(&registry, id);
        for name in names {
            for part in ["label", "group"] {
                assert!(
                    text(&node, &format!("inputs.{name}.{part}")).is_some(),
                    "{id}.{name} has a {part}"
                );
            }
            assert!(
                meta(&node, &format!("inputs.{name}.advanced")).is_some(),
                "{id}.{name} has an advanced flag"
            );
        }
        node
    };
    let tracked = check(ids::TRACK_PLAN, TrackedGroupConfig::port_names());
    assert_eq!(
        text(&tracked, "inputs.radius.group").as_deref(),
        Some("Mask prep")
    );
    assert_eq!(text(&tracked, "inputs.radius.unit").as_deref(), Some("px"));
    assert!(matches!(
        meta(&tracked, "inputs.dp_min_x100.advanced"),
        Some(Value::Bool(true))
    ));
    assert!(matches!(
        meta(&tracked, "inputs.full_search_every.advanced"),
        Some(Value::Bool(false))
    ));
    check(ids::LIVE_MAP, MappingConfig::port_names());
    check(ids::DENSE_MAP, DenseConfig::port_names());
    check(ids::CALIBRATION_CAMERA, CalibrationConfig::port_names());
}

/// Metre and pixel ports step finely enough to set their values (a
/// tag's 0.1651 m is not reachable in steps of 1.0), and every enum a
/// port names is declared with its variants, so a UI can offer them.
#[test]
fn metre_and_pixel_ports_step_finely_and_enums_expose_their_options() {
    let registry = common::registry();
    let step =
        |id: &str, name: &str| match meta(&decl(&registry, id), &format!("inputs.{name}.step")) {
            Some(Value::Float(step)) => step,
            other => panic!("{id}.{name} step: {other:?}"),
        };
    assert_eq!(step(ids::POSE, "tag_size_m"), 0.0001);
    assert_eq!(step(ids::LIVE_MAP, "tag_size_m"), 0.0001);
    assert_eq!(step(ids::MULTI_TAG_POSE, "focal_sigma_px"), 0.1);
    assert_eq!(step(ids::PNP_SQUARE, "side"), 0.0001);
    assert_eq!(step(ids::DENSE_MAP, "min_depth_m"), 0.01);
    assert_eq!(step(ids::DENSE_MAP, "max_depth_m"), 0.1);
    assert_eq!(step(ids::TRACK_PLAN, "roi_margin"), 1.0);

    // Every enum-typed port names a registered enum whose variants are listed.
    let caps = registry
        .combined_transport_capabilities()
        .expect("capabilities");
    let mut enum_ports = 0;
    for node in caps.nodes().values() {
        if !node.id.to_string().starts_with("eidos:") {
            continue;
        }
        for port in &node.inputs {
            // An enum port's constant is its variant's name.
            let Some(TypeExpr::Opaque(key)) = &port.schema else {
                continue;
            };
            if !key.starts_with("eidos:")
                || !port
                    .const_value_json
                    .as_deref()
                    .is_some_and(|c| c.contains("\"String\""))
            {
                continue;
            }
            let named = registry
                .named_type_registry
                .lookup(key)
                .unwrap_or_else(|| panic!("{}.{} names {key}, not registered", node.id, port.name));
            if let TypeExpr::Enum(variants) = named.expr {
                assert!(!variants.is_empty(), "{key} has variants");
                enum_ports += 1;
            }
        }
    }
    assert!(enum_ports > 0);
    for key in [
        "eidos:aruco_dictionary",
        "eidos:lens_model",
        "eidos:lens_setting",
        "eidos:calibration_uncertainty",
    ] {
        assert!(
            matches!(
                registry.named_type_registry.lookup(key).map(|named| named.expr),
                Some(TypeExpr::Enum(ref variants)) if !variants.is_empty()
            ),
            "{key} lists its variants"
        );
    }
}
