//! The Eidos Daedalus plugin library (`cdylib`, `A7`).
//!
//! `cargo build -p eidos-daedalus-plugin --release` builds
//! `libeidos_daedalus_plugin.so` (`.dylib`, `.dll`), exporting the Daedalus
//! `next` C-ABI plugin entry points (`daedalus_plugin_shapes`,
//! `daedalus_plugin_describe`) via [`daedalus_cpu_plugin::export_nodes!`].
//!
//! A host opens the library with `daedalus_loader::Loader::open`, joins its
//! declarations into a `daedalus_registry::Registry` via `Plugin::join`, and
//! wraps its [`daedalus_loader::PluginBackend`] with
//! `styx_daedalus::with_plugin_frames` so `styx:frame` handles cross the
//! boundary by reference with zero pixel copies. Internal edges between Eidos
//! nodes stay inside the plugin; host-facing types (`Detections`,
//! `RejectedMarkers`, `RefinedCorners`, `Quads`, `TagPoses`,
//! `TagPoseSolutions`, `MultiTagPose`, `CameraCalibration`, `CameraExtrinsics`,
//! `KnownTagPoses`) cross via their packed [`daedalus_types::WireForm`].

use daedalus_registry::NodeRecord;

/// Hand-written Eidos `#[node]` records exported by the `cdylib` plugin.
const PLUGIN_NODES: [&NodeRecord; 29] = [
    &eidos_daedalus::pyramid::PYRAMID_BUILD_NODE,
    &eidos_daedalus::pyramid::PYRAMID_FROM_HARDWARE_NODE,
    &eidos_daedalus::aruco::MASK_PREP_NODE,
    &eidos_daedalus::aruco::MASK_PREP_RUNS_NODE,
    &eidos_daedalus::aruco::QUADS_NODE,
    &eidos_daedalus::aruco::QUADS_FROM_RUNS_NODE,
    &eidos_daedalus::aruco::DECODE_NODE,
    &eidos_daedalus::aruco::VALIDATE_NODE,
    &eidos_daedalus::aruco::REFINE_NODE,
    &eidos_daedalus::aruco::POSE_NODE,
    &eidos_daedalus::aruco::MULTI_TAG_POSE_NODE,
    &eidos_daedalus::aruco::TRACK_PLAN_NODE,
    &eidos_daedalus::aruco::TRACK_WINDOWS_NODE,
    &eidos_daedalus::aruco::TRACK_LOSS_NODE,
    &eidos_daedalus::aruco::TRACK_PROBATION_NODE,
    &eidos_daedalus::aruco::TRACK_COARSE_NODE,
    &eidos_daedalus::aruco::TRACK_FINE_WINDOWS_NODE,
    &eidos_daedalus::aruco::TRACK_FINE_BAND_NODE,
    &eidos_daedalus::aruco::TRACK_UPDATE_NODE,
    &eidos_daedalus::pnp::PNP_SQUARE_NODE,
    &eidos_daedalus::pnp::PNP_NODE,
    &eidos_daedalus::pnp::PNP_RANSAC_NODE,
    &eidos_daedalus::pnp::PNP_REFINE_NODE,
    &eidos_daedalus::sim3::SIM3_POSE_GRAPH_NODE,
    &eidos_daedalus::feature_tracks::FEATURES_DETECT_POINTS_NODE_NODE,
    &eidos_daedalus::feature_tracks::FEATURES_TRACK_NODE_NODE,
    &eidos_daedalus::mapping::MAPPING_LIVE_MAP_NODE,
    &eidos_daedalus::dense::DENSE_MAP_NODE,
    &eidos_daedalus::calibration::CALIBRATION_CAMERA_NODE,
];

// SAFETY: `daedalus_cpu_plugin::export_nodes!` expands to
// `daedalus_loader::export_plugin_spec!`, which emits the two
// `#[unsafe(no_mangle)]` C-ABI entry points (`daedalus_plugin_shapes`,
// `daedalus_plugin_describe`). Expanded once per cdylib.
#[allow(unsafe_code)]
mod __eidos_plugin_export {
    use super::PLUGIN_NODES;

    daedalus_cpu_plugin::export_nodes!(eidos_daedalus::PLUGIN_ID, PLUGIN_NODES);
}
