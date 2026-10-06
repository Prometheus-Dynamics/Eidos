//! Eidos operations as [Daedalus](https://github.com/Prometheus-Dynamics/Daedalus)
//! graph nodes.
//!
//! The optional integration of Eidos with the Daedalus graph runtime; the
//! `eidos` facade re-exports it as `eidos::daedalus` behind its `daedalus`
//! feature. No other Eidos crate depends on Daedalus.
//!
//! - [`EidosPlugin`] (`"eidos"`) registers every node, the hand-off types
//!   and their inspection serializers, and the detector node groups.
//!   [`install`] installs it together with Styx's frame plugin.
//! - [`catalog`]: a node for every operation of the op crates' catalogs
//!   (`eidos:filter.*`, `eidos:mask.*`, `eidos:contour.*`, ...), generated
//!   from their descriptors: an op added to a catalog is a node without code
//!   here.
//! - [`aruco`]: hand-written nodes for the ArUco/AprilTag stages (mask prep,
//!   candidate quads, decode, validation, sub-pixel corners, pose), which add
//!   pyramid levels and full-frame coordinates, and the detector groups
//!   `eidos:detectors.aruco` and `eidos:detectors.apriltag`.
//! - [`types`]: the hand-off types and their type keys (`eidos:mask`,
//!   `eidos:runs`, `eidos:quads`, `eidos:detections`, ...).
//! - [`templates`]: ready-made graphs and graph documents.
//!
//! Frames are Styx `FrameLease`s (`styx:framelease`), registered by
//! `styx_core::daedalus::StyxFramesPlugin`; nodes read them in place. Every
//! node keeps its op or stage object, scratch and outputs in its node state,
//! so a running graph makes no heap allocation in Eidos code per frame. See
//! `docs/daedalus.md` for the node catalog and parameters.

pub mod aruco;
pub mod catalog;
mod support;
pub mod templates;
pub mod types;

use daedalus::plugin;
use daedalus::registry::capability::PluginManifest;
use daedalus::runtime::plugins::{Plugin, PluginInstallContext, PluginRegistry, PluginResult};
use styx_core::daedalus::StyxFramesPlugin;

use aruco::{
    DecodeNode, DecodeNodeHandle, Dictionary, MaskPrepNode, MaskPrepNodeHandle, MaskPrepRunsNode,
    MaskPrepRunsNodeHandle, PoseNode, PoseNodeHandle, QuadsFromRunsNode, QuadsFromRunsNodeHandle,
    QuadsNode, QuadsNodeHandle, RefineNode, RefineNodeHandle, Sampler, ValidateNode,
    ValidateNodeHandle,
};
use types::{
    Bytes, Detections, DrawPrimitives, LookupTable, Mask, Quads, RefinedCorners, RejectedMarkers,
    Runs, TagPoses,
};

/// Id of [`EidosPlugin`]; every node id starts with `eidos:`.
pub const PLUGIN_ID: &str = "eidos";

fn install_inspection(registry: &mut PluginRegistry) -> PluginResult<()> {
    registry.register_value_serializer::<Mask, _>(types::mask_inspection);
    registry.register_value_serializer::<Runs, _>(types::runs_inspection);
    registry.register_value_serializer::<Bytes, _>(catalog::bytes_inspection);
    registry.register_value_serializer::<LookupTable, _>(catalog::lut_inspection);
    registry.register_value_serializer::<DrawPrimitives, _>(catalog::draw_primitives_inspection);
    Ok(())
}

/// The ArUco stage nodes and the hand-off types; [`EidosPlugin`] adds the
/// catalog nodes and the node groups.
#[plugin(
    id = "eidos",
    deps("styx.frames"),
    crate_build,
    install = install_inspection,
    types(Mask, Runs, Bytes, LookupTable, DrawPrimitives, Dictionary, Sampler),
    values(Quads, Detections, RejectedMarkers, RefinedCorners, TagPoses),
    nodes(
        mask_prep,
        mask_prep_runs,
        quads,
        quads_from_runs,
        decode,
        validate,
        refine,
        pose
    )
)]
pub struct EidosNodes;

/// Every Eidos node, the hand-off types with their inspection serializers,
/// and the detector node groups, under plugin id `eidos`.
///
/// Depends on `styx.frames` (`StyxFramesPlugin`), which registers the frame
/// type; install that first, or use [`install`].
#[derive(Clone, Debug, Default)]
pub struct EidosPlugin {
    /// Typed handles of the ArUco stage nodes, for building graphs in code.
    pub nodes: EidosNodes,
}

impl EidosPlugin {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Plugin for EidosPlugin {
    fn id(&self) -> &'static str {
        PLUGIN_ID
    }

    fn manifest(&self) -> PluginManifest {
        self.nodes.manifest()
    }

    fn install(&self, ctx: &mut PluginInstallContext<'_>) -> PluginResult<()> {
        self.nodes.install(ctx)?;
        catalog::install(ctx)?;
        aruco::register_detector_groups(ctx)
    }
}

/// Installs Styx's frame plugin (unless the registry has it) and
/// [`EidosPlugin`].
pub fn install(registry: &mut PluginRegistry) -> PluginResult<()> {
    if registry.installed_plugin_version("styx.frames").is_none() {
        registry.install(&StyxFramesPlugin::new())?;
    }
    registry.install(&EidosPlugin::new())
}
