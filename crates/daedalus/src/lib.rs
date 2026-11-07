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
//!   candidate quads, decode, validation, sub-pixel corners, tag pose, multi-tag
//!   camera pose), which add
//!   pyramid levels and full-frame coordinates, and the detector groups
//!   `eidos:detectors.aruco` and `eidos:detectors.apriltag`.
//! - [`pnp`]: calibration PnP nodes (square, general, RANSAC, refinement).
//! - [`calibration`]: camera calibration from planar targets (`calibration.camera`):
//!   views kept per frame, the coverage, and a solve with its checks.
//! - [`mapping`]: the live mapper (`mapping.live_map`): pose, map deltas and
//!   snapshots from frames, tags and features.
//! - [`dense`]: the dense reconstruction (`dense.map`): keyframe plane sweeps
//!   from the posed frames, fused into a bounded TSDF with a rate-limited mesh.
//! - [`feature_tracks`]: grid-spread corner detection (`features.detect_points`)
//!   and feature tracks with stable ids that replenish empty cells (`features.track`).
//! - [`sim3`]: the Sim(3) keyframe pose graph (`estimation.sim3_pose_graph`).
//! - [`backend`]: the compute backend a node with GPU kernels runs on (its
//!   config's `backend`, CPU by default), and [`gpu_invert`] (`gpu.invert`),
//!   the smallest such node. The GPU kernels are in `gpu`, behind the `gpu`
//!   feature (wgpu).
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
pub mod backend;
pub mod calibration;
pub mod catalog;
pub mod dense;
pub mod feature_tracks;
#[cfg(feature = "gpu")]
pub mod gpu;
pub mod gpu_invert;
pub mod mapping;
pub mod palette;
pub mod pnp;
pub mod sim3;
mod support;
pub mod templates;
pub mod types;

use backend::ComputeBackend;
use calibration::{
    CalibrationCameraNode, CalibrationCameraNodeHandle, CalibrationCoverage, CalibrationFrameView,
    CalibrationReport, CalibrationTarget, CalibrationViewIds,
};
use daedalus::plugin;
use daedalus::registry::capability::PluginManifest;
use daedalus::runtime::plugins::{Plugin, PluginInstallContext, PluginRegistry, PluginResult};
use dense::{DenseDepth, DenseMeshChunks, DenseStatus, DenseTiming, DenseTransforms};
use dense::{DenseMapNode, DenseMapNodeHandle};
use feature_tracks::{
    FeatureDetector, FeaturesDetectPointsNode, FeaturesDetectPointsNodeHandle, FeaturesTrackNode,
    FeaturesTrackNodeHandle,
};
use gpu_invert::{GpuInvertNode, GpuInvertNodeHandle};
use mapping::{
    LensSetting, MapDelta, MapDeltaLog, MapPoints, MapPose, MapSnapshot, MapTiming, MapTrajectory,
    MappingLiveMapNode, MappingLiveMapNodeHandle,
};
use pnp::{
    PnpAlgorithm, PnpNode, PnpNodeHandle, PnpRansacNode, PnpRansacNodeHandle, PnpRefineNode,
    PnpRefineNodeHandle, PnpSquareNode, PnpSquareNodeHandle, RansacSample,
};
use sim3::{Sim3PoseGraphNode, Sim3PoseGraphNodeHandle};
use styx_core::daedalus::StyxFramesPlugin;

use aruco::{
    CalibrationUncertainty, DecodeNode, DecodeNodeHandle, Dictionary, Lens, LossSearch,
    MaskPrepNode, MaskPrepNodeHandle, MaskPrepRunsNode, MaskPrepRunsNodeHandle, MultiTagPoseNode,
    MultiTagPoseNodeHandle, PoseNode, PoseNodeHandle, QuadsFromRunsNode, QuadsFromRunsNodeHandle,
    QuadsNode, QuadsNodeHandle, RefineNode, RefineNodeHandle, Sampler, TrackCoarseNode,
    TrackCoarseNodeHandle, TrackFineBandNode, TrackFineBandNodeHandle, TrackFineWindowsNode,
    TrackFineWindowsNodeHandle, TrackLossNode, TrackLossNodeHandle, TrackPlanNode,
    TrackPlanNodeHandle, TrackProbationNode, TrackProbationNodeHandle, TrackState, TrackUpdateNode,
    TrackUpdateNodeHandle, TrackWindows, TrackWindowsNode, TrackWindowsNodeHandle,
    TrackedDetectNode, TrackedDetectNodeHandle, ValidateNode, ValidateNodeHandle,
};
use types::{
    Bytes, CameraCalibration, CameraExtrinsics, Detections, DrawPrimitives, FeatureTracks,
    ImagePoints, KnownTagPoses, LookupTable, Mask, MultiTagPose, ObjectPoints, PnpPose, Quads,
    RefinedCorners, RejectedMarkers, Runs, Sim3Graph, Sim3Solution, TagPoseSolutions, TagPoses,
    TrackedPoints,
};

/// Re-exports [`export_eidos_plugin!`] expands to.
#[doc(hidden)]
pub mod __private {
    pub use daedalus;
    pub use styx_core;
}

/// Exports [`EidosPlugin`] from a `cdylib` crate as a native Daedalus
/// plugin, with Styx's frame plugin (`styx.frames`) as its dependency: the
/// whole body of a product's leaf plugin crate.
///
/// ```ignore
/// // src/lib.rs of the leaf crate (crate-type = ["cdylib"])
/// eidos_daedalus::export_eidos_plugin!();
/// ```
///
/// It expands to `daedalus::export_plugin!(eidos_daedalus::EidosPlugin,
/// deps[styx_core::daedalus::StyxFramesPlugin])` inside a module that
/// allows `unsafe_code` for the two `#[unsafe(no_mangle)]` entry points the
/// loader looks up (`daedalus_plugin_abi_version`,
/// `daedalus_plugin_descriptor`), so the leaf crate may `deny` unsafe code
/// but not `forbid` it. Expand it once per library. Needs the `dylib`
/// feature of this crate (Daedalus's `dylib-plugins`).
///
/// Build the library in the same `cargo build` as the host that loads it
/// (one workspace, lockfile and toolchain, the same Daedalus and Eidos
/// features); `docs/daedalus.md` has the leaf-crate template.
#[macro_export]
macro_rules! export_eidos_plugin {
    () => {
        // SAFETY: `export_plugin!` emits the two `#[unsafe(no_mangle)]`
        // entry points Daedalus's loader looks up. This macro is expanded
        // once per library, so no other symbol of those names can clash.
        #[allow(unsafe_code)]
        mod __eidos_daedalus_plugin_export {
            $crate::__private::daedalus::export_plugin!(
                $crate::EidosPlugin,
                deps[$crate::__private::styx_core::daedalus::StyxFramesPlugin]
            );
        }
    };
}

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
    types(
        Mask,
        Runs,
        Bytes,
        LookupTable,
        DrawPrimitives,
        Dictionary,
        Sampler,
        Lens,
        LensSetting,
        CalibrationUncertainty,
        LossSearch,
        TrackState,
        TrackWindows,
        PnpAlgorithm,
        RansacSample,
        FeatureDetector,
        ComputeBackend
    ),
    values(
        Quads,
        Detections,
        RejectedMarkers,
        RefinedCorners,
        TagPoses,
        TagPoseSolutions,
        KnownTagPoses,
        CameraCalibration,
        CameraExtrinsics,
        MultiTagPose,
        ImagePoints,
        ObjectPoints,
        PnpPose,
        TrackedPoints,
        Sim3Graph,
        Sim3Solution,
        FeatureTracks,
        MapPoints,
        MapPose,
        MapDelta,
        MapDeltaLog,
        MapSnapshot,
        MapTiming,
        MapTrajectory,
        DenseTiming,
        DenseDepth,
        DenseMeshChunks,
        DenseTransforms,
        DenseStatus,
        CalibrationTarget,
        CalibrationViewIds,
        CalibrationFrameView,
        CalibrationCoverage,
        CalibrationReport
    ),
    nodes(
        mask_prep,
        mask_prep_runs,
        quads,
        quads_from_runs,
        decode,
        validate,
        refine,
        pose,
        multi_tag_pose,
        tracked_detect,
        track_plan,
        track_windows,
        track_loss,
        track_probation,
        track_coarse,
        track_fine_windows,
        track_fine_band,
        track_update,
        pnp_square,
        pnp,
        pnp_ransac,
        pnp_refine,
        sim3_pose_graph,
        features_detect_points_node,
        features_track_node,
        mapping_live_map,
        dense_map,
        gpu_invert,
        calibration_camera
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
        aruco::register_detector_groups(ctx)?;
        palette::apply(ctx);
        Ok(())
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
