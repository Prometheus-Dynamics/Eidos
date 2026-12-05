//! The Eidos Daedalus plugin library (`cdylib`, `A7`).
//!
//! `cargo build -p eidos-daedalus-plugin --release` builds
//! `libeidos_daedalus_plugin.so` (`.dylib`, `.dll`), exporting the Daedalus
//! `next` C-ABI plugin entry points (`daedalus_plugin_shapes`,
//! `daedalus_plugin_describe`) via [`daedalus_loader::export_plugin_spec!`].
//!
//! Exports Eidos's full node catalog from [`eidos_daedalus::plugin::definition`]:
//! all hand-written stages (`STATIC_NODES`), copy conversions (`eidos_copy:*`),
//! the four composed detector groups (`eidos:detectors.{aruco,apriltag,
//! aruco_tracked,apriltag_tracked}`), and every non-hand-written catalog
//! operation across all 13 op crates (`eidos:filter.*`, `eidos:mask.*`,
//! `eidos:color.*`, `eidos:geometry.*`, `eidos:motion.*`, `eidos:features.*`,
//! `eidos:contour.*`, `eidos:sampling.*`, `eidos:draw.*`, `eidos:calibration.*`,
//! `eidos:io.*`, `eidos:aruco.*`).
//!
//! A host opens the library with `daedalus_loader::Loader::open`, joins its
//! declarations into a `daedalus_registry::Registry` via `Plugin::join`, and
//! wraps its [`daedalus_loader::PluginBackend`] with
//! `styx_daedalus::with_plugin_frames` so `styx:frame` handles cross the
//! boundary by reference with zero pixel copies. Internal edges between Eidos
//! nodes stay inside the plugin via zero-copy `hand_inside` hand-overs;
//! host-facing types (`Detections`, `RejectedMarkers`, `RefinedCorners`,
//! `Quads`, `TagPoses`, `TagPoseSolutions`, `MultiTagPose`,
//! `CameraCalibration`, `CameraExtrinsics`, `KnownTagPoses`, `Mask`,
//! `LookupTable`, `Bytes`, and the calibration graph's `CalibrationTarget`,
//! `CameraPrior`, `CalibrationViewIds`, `CalibrationFrameView`,
//! `CalibrationCoverage`, `CalibrationReport`) cross via their packed
//! [`daedalus_types::WireForm`].

// SAFETY: `daedalus_loader::export_plugin_spec!` emits the two
// `#[unsafe(no_mangle)]` C-ABI entry points (`daedalus_plugin_shapes`,
// `daedalus_plugin_describe`). Expanded once per cdylib. Delegating to
// `eidos_daedalus::plugin::definition()` keeps the static crate and `cdylib`
// plugin node tables in lockstep from a single source of truth.
#[allow(unsafe_code)]
mod __eidos_plugin_export {
    struct EidosPlugin;

    impl daedalus_loader::export::PluginSpec for EidosPlugin {
        fn def() -> Result<&'static daedalus_loader::export::PluginDef, &'static str> {
            eidos_daedalus::plugin::definition()
        }
    }

    daedalus_loader::export_plugin_spec!(EidosPlugin);
}
