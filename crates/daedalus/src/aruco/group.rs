//! The detector as one node group: the stage nodes in an embedded graph
//! behind one node whose config ports are the stages' parameters.
//!
//! The group runs the run route (`mask_prep_runs` then `quads_from_runs`),
//! decode with its built-in validation off, the separate validation stage
//! and corner refinement. A graph can hold the group as one node, edit its
//! parameters in one place, and the planner expands it into the stage
//! nodes, so per-stage telemetry and the zero-copy hand-offs stay.

use std::collections::BTreeMap;

use daedalus::data::model::{TypeExpr, Value};
use daedalus::data::typing::TypeRegistry;
use daedalus::registry::capability::{NodeDecl, PortDecl};
use daedalus::registry::ids::NodeId;
use daedalus::runtime::config::NodeConfig;
use daedalus::runtime::graph_builder::{GraphCtx, graph_to_json};
use daedalus::runtime::plugins::{PluginError, PluginRegistry, PluginResult};
use daedalus::runtime::{EMBEDDED_GRAPH_KEY, EMBEDDED_HOST_KEY};
use eidos_detectors::aruco::LEVEL_MIN_COMPONENT_SIDE;
use styx_core::daedalus::FRAME_TYPE_KEY;

use super::ids;
use super::{
    DecodeConfig, Dictionary, MaskPrepConfig, QuadConfig, RefineConfig, TrackedGroupConfig,
    ValidateConfig,
};

/// The ArUco detector group: frame in, validated detections, rejections
/// and refined corners out; dictionary `aruco_4x4_50` by default.
pub const ARUCO_DETECTOR_GROUP_ID: &str = "eidos:detectors.aruco";
/// The same group with dictionary `apriltag_36h11` by default.
pub const APRILTAG_DETECTOR_GROUP_ID: &str = "eidos:detectors.apriltag";
/// The tracked ArUco detector group (the tracked stage nodes, see
/// [`tracked_group_stages`]): the ports of
/// [`ARUCO_DETECTOR_GROUP_ID`] plus the tracking ports, full search on a
/// schedule and windows around tracked tags in between; dictionary
/// `aruco_4x4_50` by default.
pub const ARUCO_TRACKED_DETECTOR_GROUP_ID: &str = "eidos:detectors.aruco_tracked";
/// The tracked group with dictionary `apriltag_36h11` by default.
pub const APRILTAG_TRACKED_DETECTOR_GROUP_ID: &str = "eidos:detectors.apriltag_tracked";

/// One stage inside the group: its alias, node id and config ports.
struct Stage {
    alias: &'static str,
    id: &'static str,
    ports: Vec<PortDecl>,
    metadata: BTreeMap<String, Value>,
}

impl Stage {
    fn of<C: NodeConfig>(alias: &'static str, id: &'static str, types: &TypeRegistry) -> Self {
        Self {
            alias,
            id,
            ports: C::ports(types),
            metadata: C::metadata(),
        }
    }
}

fn stages() -> [Stage; 5] {
    // The config field types carry their own keys and schemas, so an empty
    // typing registry resolves them.
    let types = TypeRegistry::new();
    [
        Stage::of::<MaskPrepConfig>("mask_prep", ids::MASK_PREP_RUNS, &types),
        Stage::of::<QuadConfig>("quads", ids::QUADS_FROM_RUNS, &types),
        Stage::of::<DecodeConfig>("decode", ids::DECODE, &types),
        Stage::of::<ValidateConfig>("validate", ids::VALIDATE, &types),
        Stage::of::<RefineConfig>("refine", ids::REFINE, &types),
    ]
}

/// Decode config ports the group fixes instead of exposing: validation is
/// the group's separate stage.
const FIXED_DECODE_PORTS: &[&str] = &["validate"];

/// Quad config ports the group fixes instead of exposing: `min_side` is the
/// tracked groups' level floor; the full group keeps every component (0),
/// as `detectors.aruco` does.
const FIXED_QUAD_PORTS: &[&str] = &["min_side"];

/// Ports of a detector group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DetectorGroupPorts {
    /// Config ports, in order, each with the stage aliases it feeds
    /// (`dictionary` feeds both decode and validation).
    pub config: Vec<(String, Vec<&'static str>)>,
    pub outputs: [&'static str; 3],
}

/// The ports every detector group exposes.
pub fn detector_group_ports() -> DetectorGroupPorts {
    let mut config: Vec<(String, Vec<&'static str>)> = Vec::new();
    for stage in stages() {
        for port in &stage.ports {
            if stage.id == ids::DECODE && FIXED_DECODE_PORTS.contains(&port.name.as_str()) {
                continue;
            }
            if stage.id == ids::QUADS_FROM_RUNS && FIXED_QUAD_PORTS.contains(&port.name.as_str()) {
                continue;
            }
            match config.iter_mut().find(|(name, _)| *name == port.name) {
                Some((_, feeds)) => feeds.push(stage.alias),
                None => config.push((port.name.clone(), vec![stage.alias])),
            }
        }
    }
    DetectorGroupPorts {
        config,
        outputs: ["detections", "rejected", "refined_corners"],
    }
}

/// Drops from a group's inner graph the stage metadata that only documents
/// the stages (summaries, descriptions, input descriptions and ranges):
/// each stage's own declaration carries it, and the group's embedded copy
/// of the graph is kept in every group declaration.
fn strip_stage_docs(graph: &mut daedalus::planner::Graph) {
    for node in &mut graph.nodes {
        node.metadata.retain(|key, _| {
            let documents = matches!(key.as_str(), "summary" | "description")
                || (key.starts_with("inputs.")
                    && [".description", ".min", ".max", ".step"]
                        .iter()
                        .any(|suffix| key.ends_with(suffix)));
            !documents
        });
    }
}

fn install_error(message: impl Into<String>) -> PluginError {
    PluginError::Install {
        message: message.into(),
    }
}

/// Registers [`ARUCO_DETECTOR_GROUP_ID`], [`APRILTAG_DETECTOR_GROUP_ID`]
/// and their tracked variants [`ARUCO_TRACKED_DETECTOR_GROUP_ID`] and
/// [`APRILTAG_TRACKED_DETECTOR_GROUP_ID`]. The stage nodes, the tracked
/// stage nodes (`detectors.track_*`) must already be registered.
pub fn register_detector_groups(registry: &mut PluginRegistry) -> PluginResult<()> {
    register_group(
        registry,
        ARUCO_DETECTOR_GROUP_ID,
        "ArUco detector",
        Dictionary::Aruco4x4_50,
    )?;
    register_group(
        registry,
        APRILTAG_DETECTOR_GROUP_ID,
        "AprilTag detector",
        Dictionary::AprilTag36h11,
    )?;
    register_tracked_group(
        registry,
        ARUCO_TRACKED_DETECTOR_GROUP_ID,
        "ArUco detector, tracked",
        Dictionary::Aruco4x4_50,
    )?;
    register_tracked_group(
        registry,
        APRILTAG_TRACKED_DETECTOR_GROUP_ID,
        "AprilTag detector, tracked",
        Dictionary::AprilTag36h11,
    )
}

/// Config ports of the tracked groups, in order: those of
/// [`TrackedGroupConfig`].
pub fn tracked_group_ports() -> Vec<String> {
    TrackedGroupConfig::ports(&TypeRegistry::new())
        .into_iter()
        .map(|port| port.name)
        .collect()
}

/// One stage instance of a tracked group: alias, node id and the names of
/// its config ports.
struct TrackedStage {
    alias: &'static str,
    id: &'static str,
    ports: Vec<String>,
}

fn port_names<C: NodeConfig>(types: &TypeRegistry) -> Vec<String> {
    C::ports(types).into_iter().map(|port| port.name).collect()
}

/// The stage nodes of a tracked group, in pipeline order (see
/// `tracked_stages.rs`): the plan, the full search's mask prep and quads,
/// the window search, decode, validation and refinement; the loss stage;
/// the full-resolution fallback windows of the search; the loss stage;
/// the second pass (the same-frame full search's mask prep and quads, the
/// second window search, decode, validation and refinement, and its
/// full-resolution fallback); the coarse pass; the full-resolution band;
/// the update.
/// The second instance of a stage id is downstream of the first (see
/// `tracked_stages.rs` on Daedalus's schedule order).
fn tracked_stages() -> Vec<TrackedStage> {
    let types = TypeRegistry::new();
    let mask = port_names::<MaskPrepConfig>(&types);
    let quads = port_names::<QuadConfig>(&types);
    let windows: Vec<String> = mask.iter().chain(&quads).cloned().collect();
    let decode = port_names::<DecodeConfig>(&types);
    let validate = port_names::<ValidateConfig>(&types);
    let refine = port_names::<RefineConfig>(&types);
    let all = port_names::<TrackedGroupConfig>(&types);
    // The stages on the group's detector read it from the track state.
    let none = Vec::new();
    let stage = |alias, id, ports: &Vec<String>| TrackedStage {
        alias,
        id,
        ports: ports.clone(),
    };
    vec![
        // The plan's detector runs the searches a sliced frame starts as its
        // rows arrive, so the plan has all of the group's settings.
        stage("plan", ids::TRACK_PLAN, &all),
        stage("full_mask_prep", ids::MASK_PREP_RUNS, &mask),
        stage("full_quads", ids::QUADS_FROM_RUNS, &quads),
        stage("windows", ids::TRACK_WINDOWS, &windows),
        stage("decode", ids::DECODE, &decode),
        stage("validate", ids::VALIDATE, &validate),
        stage("refine", ids::REFINE, &refine),
        stage("fine_windows", ids::TRACK_FINE_WINDOWS, &none),
        stage("probation", ids::TRACK_PROBATION, &none),
        stage("loss", ids::TRACK_LOSS, &none),
        stage("same_frame_mask_prep", ids::MASK_PREP_RUNS, &mask),
        stage("same_frame_quads", ids::QUADS_FROM_RUNS, &quads),
        stage("second_windows", ids::TRACK_WINDOWS, &windows),
        stage("second_decode", ids::DECODE, &decode),
        stage("second_validate", ids::VALIDATE, &validate),
        stage("second_refine", ids::REFINE, &refine),
        stage("second_fine_windows", ids::TRACK_FINE_WINDOWS, &none),
        stage("coarse", ids::TRACK_COARSE, &none),
        stage("fine_band", ids::TRACK_FINE_BAND, &none),
        stage("update", ids::TRACK_UPDATE, &none),
    ]
}

/// Config ports of the tracked groups' stages the group fixes instead of
/// exposing: decode's own validation off, sub-pixel quads on, and the level
/// searches' component floor (`min_side`) at the tracked detector's
/// [`LEVEL_MIN_COMPONENT_SIDE`], so the full and window searches trace the
/// components `TrackedTagDetector` traces.
fn tracked_fixed_ports() -> [(&'static str, Value); 3] {
    [
        ("validate", Value::Bool(false)),
        ("subpixel", Value::Bool(true)),
        ("min_side", Value::Int(i64::from(LEVEL_MIN_COMPONENT_SIDE))),
    ]
}

/// Node aliases of a tracked group's stages, in pipeline order, with their
/// node ids; [`register_detector_groups`] builds the groups from them.
pub fn tracked_group_stages() -> Vec<(&'static str, &'static str)> {
    tracked_stages()
        .into_iter()
        .map(|stage| (stage.alias, stage.id))
        .collect()
}

/// A tracked group: the stage nodes of `tracked_stages.rs` behind the
/// ports of [`TrackedGroupConfig`], so a graph holding the group sees
/// one node and the planner expands it into the stages.
fn register_tracked_group(
    registry: &mut PluginRegistry,
    id: &str,
    label: &str,
    dictionary: Dictionary,
) -> PluginResult<()> {
    let capabilities = registry.combined_transport_capabilities()?;
    let ports = TrackedGroupConfig::ports(&TypeRegistry::new());
    let metadata = TrackedGroupConfig::metadata();
    let outputs = ["detections", "rejected", "refined_corners"];
    let mut inputs: Vec<&str> = vec!["frame"];
    inputs.extend(ports.iter().map(|port| port.name.as_str()));
    let mut ctx = GraphCtx::new(capabilities.clone(), &inputs, &outputs);
    let stages = tracked_stages();
    let mut handles = Vec::with_capacity(stages.len());
    for stage in &stages {
        handles.push(
            ctx.try_node_as(stage.id, stage.alias)
                .map_err(|error| install_error(error.to_string()))?,
        );
    }
    let node = |alias: &str| {
        stages
            .iter()
            .position(|stage| stage.alias == alias)
            .map(|index| &handles[index])
            .ok_or_else(|| install_error(format!("tracked group stage {alias}")))
    };
    let frame = ctx.input("frame");
    let mut edges = Vec::new();
    {
        let mut edge = |from: &str, from_port: &str, to: &str, to_port: &str| -> PluginResult<()> {
            let source = if from == "host" {
                frame.clone()
            } else {
                node(from)?.output(from_port)
            };
            edges.push((source, node(to)?.input(to_port)));
            Ok(())
        };
        edge("host", "frame", "plan", "frame")?;
        // Full search.
        edge("plan", "search_frame", "full_mask_prep", "frame")?;
        edge("full_mask_prep", "runs", "full_quads", "runs")?;
        // Window search, or the full search's quads passed on.
        edge("host", "frame", "windows", "frame")?;
        edge("plan", "windows", "windows", "windows")?;
        edge("full_quads", "quads", "windows", "full_quads")?;
        // A sliced frame: the full search the plan ran as the rows arrived,
        // and the searches it began that the windows take.
        edge("plan", "sliced_quads", "windows", "sliced_quads")?;
        edge("plan", "track", "windows", "track")?;
        for (prefix, quads) in [("", "windows"), ("second_", "second_windows")] {
            let decode = format!("{prefix}decode");
            let validate = format!("{prefix}validate");
            let refine = format!("{prefix}refine");
            edge("host", "frame", &decode, "frame")?;
            edge("host", "frame", &validate, "frame")?;
            edge("host", "frame", &refine, "frame")?;
            edge(quads, "quads", &decode, "quads")?;
            edge(&decode, "detections", &validate, "detections")?;
            edge(&validate, "detections", &refine, "detections")?;
        }
        // The full-resolution fallback of each pass: the first on the
        // planned windows or the full search, the second on the recovery
        // windows.
        for (prefix, windows) in [
            ("", ("plan", "windows")),
            ("second_", ("loss", "recovery_windows")),
        ] {
            let fine = format!("{prefix}fine_windows");
            edge("host", "frame", &fine, "frame")?;
            edge("plan", "track", &fine, "track")?;
            edge(windows.0, windows.1, &fine, "windows")?;
            edge(
                &format!("{prefix}validate"),
                "detections",
                &fine,
                "detections",
            )?;
            edge(&format!("{prefix}validate"), "rejected", &fine, "rejected")?;
            edge(
                &format!("{prefix}refine"),
                "refined_corners",
                &fine,
                "refined_corners",
            )?;
        }
        edge("plan", "full_frame", "fine_windows", "full_frame")?;
        // Probation windows: set by the update from a full search's
        // turned-away quads, handed on by the plan on the tracked frames.
        edge("host", "frame", "probation", "frame")?;
        edge("plan", "probation", "probation", "probation")?;
        edge("plan", "track", "probation", "track")?;
        edge("plan", "full_frame", "update", "full_frame")?;
        edge("validate", "rejected", "update", "full_rejected")?;
        edge("probation", "detections", "loss", "probation_detections")?;
        edge(
            "probation",
            "refined_corners",
            "loss",
            "probation_refined_corners",
        )?;
        // Loss: the second pass, recovery windows or the same frame in
        // full.
        edge("host", "frame", "loss", "frame")?;
        edge("plan", "track", "loss", "track")?;
        edge("plan", "windows", "loss", "windows")?;
        edge("fine_windows", "detections", "loss", "detections")?;
        edge("fine_windows", "refined_corners", "loss", "refined_corners")?;
        edge("loss", "full_frame", "same_frame_mask_prep", "frame")?;
        edge("same_frame_mask_prep", "runs", "same_frame_quads", "runs")?;
        edge("loss", "second_frame", "second_windows", "frame")?;
        edge("loss", "recovery_windows", "second_windows", "windows")?;
        edge("same_frame_quads", "quads", "second_windows", "full_quads")?;
        // Coarse pass.
        edge("host", "frame", "coarse", "frame")?;
        edge("plan", "track", "coarse", "track")?;
        edge("plan", "coarse_windows", "coarse", "windows")?;
        edge("loss", "second_frame", "coarse", "second_frame")?;
        edge("fine_windows", "detections", "coarse", "detections")?;
        edge(
            "fine_windows",
            "refined_corners",
            "coarse",
            "refined_corners",
        )?;
        edge("probation", "detections", "coarse", "probation_detections")?;
        edge(
            "probation",
            "refined_corners",
            "coarse",
            "probation_refined_corners",
        )?;
        // Full-resolution band.
        edge("host", "frame", "fine_band", "frame")?;
        edge("plan", "track", "fine_band", "track")?;
        edge("plan", "band_windows", "fine_band", "windows")?;
        edge("loss", "second_frame", "fine_band", "second_frame")?;
        // Update.
        edge("plan", "track", "update", "track")?;
        edge("fine_windows", "detections", "update", "detections")?;
        edge("fine_windows", "rejected", "update", "rejected")?;
        edge(
            "fine_windows",
            "refined_corners",
            "update",
            "refined_corners",
        )?;
        edge("second_windows", "quads", "update", "second_quads")?;
        edge(
            "second_fine_windows",
            "detections",
            "update",
            "second_detections",
        )?;
        edge(
            "second_fine_windows",
            "rejected",
            "update",
            "second_rejected",
        )?;
        edge(
            "second_fine_windows",
            "refined_corners",
            "update",
            "second_refined_corners",
        )?;
        edge("probation", "detections", "update", "probation_detections")?;
        edge("probation", "rejected", "update", "probation_rejected")?;
        edge(
            "probation",
            "refined_corners",
            "update",
            "probation_refined_corners",
        )?;
        edge("coarse", "detections", "update", "coarse_detections")?;
        edge("coarse", "rejected", "update", "coarse_rejected")?;
        edge(
            "coarse",
            "refined_corners",
            "update",
            "coarse_refined_corners",
        )?;
        edge("fine_band", "detections", "update", "band_detections")?;
        edge("fine_band", "rejected", "update", "band_rejected")?;
        edge(
            "fine_band",
            "refined_corners",
            "update",
            "band_refined_corners",
        )?;
    }
    for (from, to) in &edges {
        ctx.try_connect(from, to)
            .map_err(|error| install_error(error.to_string()))?;
    }
    for port in &ports {
        let mut fed = false;
        for (stage, handle) in stages.iter().zip(&handles) {
            if stage.ports.contains(&port.name) {
                ctx.try_connect(&ctx.input(&port.name), &handle.input(port.name.as_str()))
                    .map_err(|error| install_error(error.to_string()))?;
                fed = true;
            }
        }
        if !fed {
            return Err(install_error(format!(
                "tracked group port {} feeds no stage",
                port.name
            )));
        }
    }
    for (stage, handle) in stages.iter().zip(&handles) {
        for (port, value) in tracked_fixed_ports() {
            if stage.ports.iter().any(|name| name == port) {
                ctx.try_const_input(&handle.input(port), value)
                    .map_err(|error| install_error(error.to_string()))?;
            }
        }
    }
    let update = node("update")?;
    for name in outputs {
        ctx.try_bind_output(name, &update.output(name))
            .map_err(|error| install_error(error.to_string()))?;
    }
    let mut graph = ctx
        .try_build()
        .map_err(|error| install_error(error.to_string()))?;
    strip_stage_docs(&mut graph);
    let graph_json = graph_to_json(&graph).map_err(|error| install_error(error.to_string()))?;

    let mut decl = NodeDecl::new(id).label(label).input(
        PortDecl::new("frame", FRAME_TYPE_KEY).schema(TypeExpr::Opaque(FRAME_TYPE_KEY.into())),
    );
    for port in ports {
        let port = if port.name == "dictionary" {
            port.const_value(Value::String(dictionary.name().into()))
        } else {
            port
        };
        decl = decl.input(port);
    }
    let Some(node_decl) = capabilities.nodes().get(&NodeId::new(ids::TRACK_UPDATE)) else {
        return Err(install_error("tracked update node is not registered"));
    };
    for name in outputs {
        let Some(port) = node_decl.outputs.iter().find(|port| port.name == name) else {
            return Err(install_error(format!("tracked update output {name}")));
        };
        decl = decl.output(port.clone());
    }
    for (key, value) in metadata {
        if key.starts_with("inputs.") {
            decl = decl.metadata(key, value);
        }
    }
    decl = decl
        .metadata(EMBEDDED_GRAPH_KEY, Value::String(graph_json.into()))
        .metadata(EMBEDDED_HOST_KEY, Value::String("host".into()));
    registry.register_node_decl(decl)
}

fn register_group(
    registry: &mut PluginRegistry,
    id: &str,
    label: &str,
    dictionary: Dictionary,
) -> PluginResult<()> {
    let capabilities = registry.combined_transport_capabilities()?;
    let ports = detector_group_ports();
    let mut inputs: Vec<&str> = vec!["frame"];
    inputs.extend(ports.config.iter().map(|(name, _)| name.as_str()));
    let mut ctx = GraphCtx::new(capabilities.clone(), &inputs, &ports.outputs);

    let stages = stages();
    let mut handles = Vec::with_capacity(stages.len());
    for stage in &stages {
        handles.push(
            ctx.try_node_as(stage.id, stage.alias)
                .map_err(|error| install_error(error.to_string()))?,
        );
    }
    let [mask_prep, quads, decode, validate, refine] = &handles[..] else {
        return Err(install_error("detector group stages"));
    };
    let edges = [
        (ctx.input("frame"), mask_prep.input("frame")),
        (ctx.input("frame"), decode.input("frame")),
        (ctx.input("frame"), validate.input("frame")),
        (ctx.input("frame"), refine.input("frame")),
        (mask_prep.output("runs"), quads.input("runs")),
        (quads.output("quads"), decode.input("quads")),
        (decode.output("detections"), validate.input("detections")),
        (validate.output("detections"), refine.input("detections")),
    ];
    for (from, to) in &edges {
        ctx.try_connect(from, to)
            .map_err(|error| install_error(error.to_string()))?;
    }
    for (name, feeds) in &ports.config {
        for alias in feeds {
            let Some(handle) = handles
                .iter()
                .zip(&stages)
                .find_map(|(handle, stage)| (stage.alias == *alias).then_some(handle))
            else {
                continue;
            };
            ctx.try_connect(&ctx.input(name), &handle.input(name.as_str()))
                .map_err(|error| install_error(error.to_string()))?;
        }
    }
    for port in FIXED_DECODE_PORTS {
        ctx.try_const_input(&decode.input(*port), Value::Bool(false))
            .map_err(|error| install_error(error.to_string()))?;
    }
    for port in FIXED_QUAD_PORTS {
        ctx.try_const_input(&quads.input(*port), Value::Int(0))
            .map_err(|error| install_error(error.to_string()))?;
    }
    let outputs = [
        ("detections", validate.output("detections")),
        ("rejected", validate.output("rejected")),
        ("refined_corners", refine.output("refined_corners")),
    ];
    for (name, from) in &outputs {
        ctx.try_bind_output(name, from)
            .map_err(|error| install_error(error.to_string()))?;
    }
    let mut graph = ctx
        .try_build()
        .map_err(|error| install_error(error.to_string()))?;
    strip_stage_docs(&mut graph);
    let graph_json = graph_to_json(&graph).map_err(|error| install_error(error.to_string()))?;

    let mut decl = NodeDecl::new(id).label(label).input(
        PortDecl::new("frame", FRAME_TYPE_KEY).schema(TypeExpr::Opaque(FRAME_TYPE_KEY.into())),
    );
    let mut metadata = BTreeMap::new();
    for (name, feeds) in &ports.config {
        let Some(stage) = stages.iter().find(|stage| stage.alias == feeds[0]) else {
            continue;
        };
        let Some(port) = stage.ports.iter().find(|port| port.name == *name) else {
            continue;
        };
        let port = if name == "dictionary" {
            port.clone()
                .const_value(Value::String(dictionary.name().into()))
        } else {
            port.clone()
        };
        decl = decl.input(port);
        let prefix = format!("inputs.{name}.");
        for (key, value) in &stage.metadata {
            if key.starts_with(&prefix) {
                metadata.insert(key.clone(), value.clone());
            }
        }
    }
    for (name, from) in &outputs {
        let Some(port) = capabilities
            .nodes()
            .get(&NodeId::new(stage_id(&stages, from.node_alias())))
            .and_then(|stage| stage.outputs.iter().find(|port| port.name == from.port()))
        else {
            return Err(install_error(format!("detector group output {name}")));
        };
        let mut port = port.clone();
        port.name = (*name).to_owned();
        decl = decl.output(port);
    }
    for (key, value) in metadata {
        decl = decl.metadata(key, value);
    }
    decl = decl
        .metadata(EMBEDDED_GRAPH_KEY, Value::String(graph_json.into()))
        .metadata(EMBEDDED_HOST_KEY, Value::String("host".into()));
    registry.register_node_decl(decl)
}

fn stage_id(stages: &[Stage], alias: &str) -> &'static str {
    stages
        .iter()
        .find(|stage| stage.alias == alias)
        .map_or("", |stage| stage.id)
}
