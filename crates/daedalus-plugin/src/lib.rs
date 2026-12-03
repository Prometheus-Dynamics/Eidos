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

// SAFETY: `daedalus_cpu_plugin::export_nodes!` expands to
// `daedalus_loader::export_plugin_spec!`, which emits the two
// `#[unsafe(no_mangle)]` C-ABI entry points (`daedalus_plugin_shapes`,
// `daedalus_plugin_describe`). Expanded once per cdylib. Exporting
// `eidos_daedalus::STATIC_NODES` keeps the static crate and `cdylib` plugin
// node tables in lockstep from a single source of truth.
#[allow(unsafe_code)]
mod __eidos_plugin_export {
    daedalus_cpu_plugin::export_nodes!(eidos_daedalus::PLUGIN_ID, eidos_daedalus::STATIC_NODES);
}
