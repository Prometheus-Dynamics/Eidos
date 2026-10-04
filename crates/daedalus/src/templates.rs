//! Ready-made graphs.
//!
//! [`detector_graph`] wires the ArUco/AprilTag stage nodes for one frame
//! input; [`detector_group_graph`] holds the same detector as one node
//! group. [`detector_document`] and [`detector_group_document`] wrap them
//! as `GraphDocument`s with their plugin requirements filled in, ready to
//! store, edit and compile with `Engine::compile_document`.
//!
//! Host ports are the same in every template (see [`ports`]): a `frame`
//! input (a Styx `FrameLease`, declared with its type) and the outputs
//! `detections`, `rejected`, `refined_corners` and, with a pose stage,
//! `poses`.

use daedalus::planner::{Graph, GraphDocument};
use daedalus::runtime::graph_builder::{GraphBuildError, GraphBuilder};
use daedalus::runtime::handles::PortHandle;
use daedalus::runtime::plugins::{PluginError, PluginRegistry};
use eidos_core::FrameLease;

use crate::ConfigValue;
use crate::aruco::{
    APRILTAG_DETECTOR_GROUP_ID, ARUCO_DETECTOR_GROUP_ID, Dictionary, PoseConfig, ids,
};

/// Host port names of the templates.
pub mod ports {
    /// Input: the frame, a Styx `FrameLease`.
    pub const FRAME: &str = "frame";
    /// Output: validated detections (`eidos:detections`).
    pub const DETECTIONS: &str = "detections";
    /// Output: rejected markers (`eidos:rejected_markers`); only with a
    /// separate validation stage.
    pub const REJECTED: &str = "rejected";
    /// Output: refined corners (`eidos:refined_corners`).
    pub const REFINED_CORNERS: &str = "refined_corners";
    /// Output: tag poses (`eidos:tag_poses`); only with a pose stage.
    pub const POSES: &str = "poses";
}

/// Why a template could not be built.
#[derive(Debug, thiserror::Error)]
pub enum TemplateError {
    #[error("plugin registry: {0}")]
    Registry(#[from] PluginError),
    #[error("graph: {0}")]
    Graph(#[from] GraphBuildError),
}

/// How the foreground travels from mask prep to the quad search.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MaskRoute {
    /// A byte mask (`aruco.mask_prep`, `aruco.quads`).
    Mask,
    /// Foreground runs (`aruco.mask_prep_runs`, `aruco.quads_from_runs`):
    /// the same quads without writing a mask.
    #[default]
    Runs,
}

/// Shape of a detector graph.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DetectorTemplate {
    pub dictionary: Dictionary,
    pub route: MaskRoute,
    /// Pyramid level of mask prep and the quad search (see
    /// `MaskPrepConfig::pyramid_level`).
    pub pyramid_level: u8,
    /// Validate in an `aruco.validate` node (decode validation off) rather
    /// than in the decoder; adds the `rejected` output.
    pub validate_stage: bool,
    /// Add the `aruco.refine` stage and the `refined_corners` output.
    pub refine: bool,
    /// Add the `aruco.pose` stage, with these parameters, and the `poses`
    /// output. Pose reads refined corners, so it adds the refine node even
    /// when `refine` is false (without the `refined_corners` output).
    pub pose: Option<PoseConfig>,
}

impl Default for DetectorTemplate {
    fn default() -> Self {
        Self::aruco(Dictionary::Aruco4x4_50)
    }
}

impl DetectorTemplate {
    /// The full chain for `dictionary` without pose: runs route on the
    /// half-size level, a separate validation stage and refinement.
    pub fn aruco(dictionary: Dictionary) -> Self {
        Self {
            dictionary,
            route: MaskRoute::Runs,
            pyramid_level: 1,
            validate_stage: true,
            refine: true,
            pose: None,
        }
    }

    /// [`Self::aruco`] with AprilTag 36h11.
    pub fn apriltag() -> Self {
        Self::aruco(Dictionary::AprilTag36h11)
    }
}

fn port(alias: &str, port: &str) -> PortHandle {
    PortHandle::new(alias, port)
}

fn set(builder: GraphBuilder, alias: &str, name: &str, value: impl ConfigValue) -> GraphBuilder {
    builder.const_input(&port(alias, name), Some(value.to_value()))
}

/// The stage nodes wired for `template`.
pub fn detector_graph(
    registry: &PluginRegistry,
    template: &DetectorTemplate,
) -> Result<Graph, TemplateError> {
    let (prep_id, quads_id, prep_out, quads_in) = match template.route {
        MaskRoute::Mask => (ids::MASK_PREP, ids::QUADS, "mask", "mask"),
        MaskRoute::Runs => (ids::MASK_PREP_RUNS, ids::QUADS_FROM_RUNS, "runs", "runs"),
    };
    let mut builder = registry
        .graph_builder()?
        .input_typed::<FrameLease>(ports::FRAME)
        .try_node_id(prep_id, "mask_prep")?
        .try_node_id(quads_id, "quads")?
        .try_node_id(ids::DECODE, "decode")?
        .try_connect(ports::FRAME, &port("mask_prep", "frame"))?
        .try_connect(&port("mask_prep", prep_out), &port("quads", quads_in))?
        .try_connect(ports::FRAME, &port("decode", "frame"))?
        .try_connect(&port("quads", "quads"), &port("decode", "quads"))?;
    builder = set(
        builder,
        "mask_prep",
        "pyramid_level",
        template.pyramid_level,
    );
    builder = set(builder, "decode", "dictionary", template.dictionary);
    builder = set(builder, "decode", "validate", !template.validate_stage);

    let mut detections = port("decode", "detections");
    if template.validate_stage {
        builder = builder
            .try_node_id(ids::VALIDATE, "validate")?
            .try_connect(ports::FRAME, &port("validate", "frame"))?
            .try_connect(&detections, &port("validate", "detections"))?
            .try_connect(&port("validate", "rejected"), ports::REJECTED)?;
        builder = set(builder, "validate", "dictionary", template.dictionary);
        detections = port("validate", "detections");
    }
    builder = builder.try_connect(&detections, ports::DETECTIONS)?;
    // Pose reads the refined corners, so a pose stage brings refinement.
    if template.refine || template.pose.is_some() {
        builder = builder
            .try_node_id(ids::REFINE, "refine")?
            .try_connect(ports::FRAME, &port("refine", "frame"))?
            .try_connect(&detections, &port("refine", "detections"))?;
    }
    if template.refine {
        builder =
            builder.try_connect(&port("refine", "refined_corners"), ports::REFINED_CORNERS)?;
    }
    if let Some(pose) = &template.pose {
        builder = builder
            .try_node_id(ids::POSE, "pose")?
            .try_connect(&detections, &port("pose", "detections"))?
            .try_connect(
                &port("refine", "refined_corners"),
                &port("pose", "refined_corners"),
            )?
            .try_connect(&port("pose", "poses"), ports::POSES)?;
        builder = set_pose(builder, pose);
    }
    Ok(builder.build())
}

fn set_pose(mut builder: GraphBuilder, pose: &PoseConfig) -> GraphBuilder {
    let fields = [
        ("tag_size_m", pose.tag_size_m),
        ("fx", pose.fx),
        ("fy", pose.fy),
        ("cx", pose.cx),
        ("cy", pose.cy),
        ("k1", pose.k1),
        ("k2", pose.k2),
        ("k3", pose.k3),
        ("p1", pose.p1),
        ("p2", pose.p2),
    ];
    for (name, value) in fields {
        builder = set(builder, "pose", name, value);
    }
    builder
}

/// One detector group node (`eidos:detectors.aruco`, or
/// `eidos:detectors.apriltag` for the AprilTag families) for `dictionary`:
/// the [`DetectorTemplate::aruco`] chain as one editable unit.
pub fn detector_group_graph(
    registry: &PluginRegistry,
    dictionary: Dictionary,
) -> Result<Graph, TemplateError> {
    let group = if dictionary.is_apriltag() {
        APRILTAG_DETECTOR_GROUP_ID
    } else {
        ARUCO_DETECTOR_GROUP_ID
    };
    let builder = registry
        .graph_builder()?
        .input_typed::<FrameLease>(ports::FRAME)
        .try_node_id(group, "detector")?
        .try_connect(ports::FRAME, &port("detector", "frame"))?
        .try_connect(&port("detector", "detections"), ports::DETECTIONS)?
        .try_connect(&port("detector", "rejected"), ports::REJECTED)?
        .try_connect(&port("detector", "refined_corners"), ports::REFINED_CORNERS)?;
    Ok(set(builder, "detector", "dictionary", dictionary).build())
}

fn document(registry: &PluginRegistry, graph: Graph, title: &str) -> GraphDocument {
    let mut document = registry.graph_document(graph);
    document
        .metadata
        .insert("title".to_owned(), title.to_owned().into());
    document
}

/// [`detector_graph`] as a graph document.
pub fn detector_document(
    registry: &PluginRegistry,
    template: &DetectorTemplate,
) -> Result<GraphDocument, TemplateError> {
    let title = format!("Eidos {} detector", template.dictionary.name());
    Ok(document(
        registry,
        detector_graph(registry, template)?,
        &title,
    ))
}

/// [`detector_group_graph`] as a graph document.
pub fn detector_group_document(
    registry: &PluginRegistry,
    dictionary: Dictionary,
) -> Result<GraphDocument, TemplateError> {
    let title = format!("Eidos {} detector group", dictionary.name());
    Ok(document(
        registry,
        detector_group_graph(registry, dictionary)?,
        &title,
    ))
}
