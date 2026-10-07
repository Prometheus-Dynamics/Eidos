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
use styx_core::daedalus::FRAME_TYPE_KEY;

use super::ids;
use super::{
    DecodeConfig, Dictionary, MaskPrepConfig, QuadConfig, RefineConfig, TrackedDetectConfig,
    ValidateConfig,
};

/// The ArUco detector group: frame in, validated detections, rejections
/// and refined corners out; dictionary `aruco_4x4_50` by default.
pub const ARUCO_DETECTOR_GROUP_ID: &str = "eidos:detectors.aruco";
/// The same group with dictionary `apriltag_36h11` by default.
pub const APRILTAG_DETECTOR_GROUP_ID: &str = "eidos:detectors.apriltag";
/// The tracked ArUco detector group (`detectors.tracked_detect`): the ports of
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

fn install_error(message: impl Into<String>) -> PluginError {
    PluginError::Install {
        message: message.into(),
    }
}

/// Registers [`ARUCO_DETECTOR_GROUP_ID`], [`APRILTAG_DETECTOR_GROUP_ID`]
/// and their tracked variants [`ARUCO_TRACKED_DETECTOR_GROUP_ID`] and
/// [`APRILTAG_TRACKED_DETECTOR_GROUP_ID`]. The stage nodes and
/// `detectors.tracked_detect` must already be registered.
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
/// `detectors.tracked_detect`.
pub fn tracked_group_ports() -> Vec<String> {
    TrackedDetectConfig::ports(&TypeRegistry::new())
        .into_iter()
        .map(|port| port.name)
        .collect()
}

/// A tracked group: one `detectors.tracked_detect` node behind the group's
/// ports, so the track state lives in that node's state.
fn register_tracked_group(
    registry: &mut PluginRegistry,
    id: &str,
    label: &str,
    dictionary: Dictionary,
) -> PluginResult<()> {
    let capabilities = registry.combined_transport_capabilities()?;
    let ports = TrackedDetectConfig::ports(&TypeRegistry::new());
    let metadata = TrackedDetectConfig::metadata();
    let outputs = ["detections", "rejected", "refined_corners"];
    let mut inputs: Vec<&str> = vec!["frame"];
    inputs.extend(ports.iter().map(|port| port.name.as_str()));
    let mut ctx = GraphCtx::new(capabilities.clone(), &inputs, &outputs);
    let node = ctx
        .try_node_as(ids::TRACKED_DETECT, "detector")
        .map_err(|error| install_error(error.to_string()))?;
    ctx.try_connect(&ctx.input("frame"), &node.input("frame"))
        .map_err(|error| install_error(error.to_string()))?;
    for port in &ports {
        ctx.try_connect(&ctx.input(&port.name), &node.input(port.name.as_str()))
            .map_err(|error| install_error(error.to_string()))?;
    }
    for name in outputs {
        ctx.try_bind_output(name, &node.output(name))
            .map_err(|error| install_error(error.to_string()))?;
    }
    let graph = ctx
        .try_build()
        .map_err(|error| install_error(error.to_string()))?;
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
    let Some(node_decl) = capabilities.nodes().get(&NodeId::new(ids::TRACKED_DETECT)) else {
        return Err(install_error("tracked detector node is not registered"));
    };
    for name in outputs {
        let Some(port) = node_decl.outputs.iter().find(|port| port.name == name) else {
            return Err(install_error(format!("tracked detector output {name}")));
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
    let outputs = [
        ("detections", validate.output("detections")),
        ("rejected", validate.output("rejected")),
        ("refined_corners", refine.output("refined_corners")),
    ];
    for (name, from) in &outputs {
        ctx.try_bind_output(name, from)
            .map_err(|error| install_error(error.to_string()))?;
    }
    let graph = ctx
        .try_build()
        .map_err(|error| install_error(error.to_string()))?;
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
