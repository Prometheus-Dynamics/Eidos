//! Every Eidos operation as a node, generated from the op crates' catalogs
//! (`eidos_core::catalog`).
//!
//! Each op crate lists its operations next to them
//! (`eidos_filter::catalog::operations()`, ...); this module turns every
//! descriptor into a node `eidos:<name>` (`eidos:filter.gaussian_blur`):
//!
//! - inputs: the op's data ports, typed by their `IoKind` (see [`type_key`]
//!   for the type keys), then one optional config port per parameter;
//! - outputs: the op's output ports.
//!
//! Each step keeps the op (rebuilt only when a parameter changes) and pooled
//! outputs in its state. An op added to a crate's catalog becomes a node here
//! without code in this crate.
//!
//! The ArUco stages and the detector have hand-written nodes instead
//! ([`HAND_WRITTEN`]): they add pyramid levels and full-frame coordinates on
//! top of the same stages.

pub(crate) mod kinds;
pub(crate) mod node;

use std::sync::OnceLock;

use daedalus::host::ValueSerializers;
use daedalus::layers::value::Value;
use daedalus_registry::{OwnedDecl, RegError, Registry};
use eidos_core::catalog::{IoKind, OpDescriptor};

pub use kinds::{AnyValue, FrameValue, ValueRef};
pub(crate) use kinds::{bytes_inspection, draw_primitives_inspection, lut_inspection};
pub use node::MAX_PORTS;

/// The op crates' catalogs.
pub fn catalogs() -> [&'static [OpDescriptor]; 13] {
    [
        eidos_filter::catalog::operations(),
        eidos_mask::catalog::operations(),
        eidos_color::catalog::operations(),
        eidos_geometry::catalog::operations(),
        eidos_motion::catalog::operations(),
        eidos_features::catalog::operations(),
        eidos_contour::catalog::operations(),
        eidos_sampling::catalog::operations(),
        eidos_draw::catalog::operations(),
        eidos_calibration::catalog::operations(),
        eidos_io::catalog::operations(),
        eidos_aruco::catalog::operations(),
        eidos_detectors::catalog::operations(),
    ]
}

/// Every operation of every catalog.
pub fn descriptors() -> impl Iterator<Item = &'static OpDescriptor> {
    catalogs().into_iter().flatten()
}

/// The descriptor named `name` (`filter.gaussian_blur`).
pub fn descriptor(name: &str) -> Option<&'static OpDescriptor> {
    descriptors().find(|descriptor| descriptor.name == name)
}

/// The type key of `kind`'s ports and values (`eidos:contours`; frames are
/// `styx:frame`).
pub fn type_key(kind: IoKind) -> &'static str {
    kinds::kind_spec(kind).key
}

/// `value`, an Eidos value of `kind` (a `MaskFrame` for [`IoKind::Mask`]), as
/// a Daedalus [`Value`] for a catalog node's `kind` input: masks and run
/// images cover their whole frame, quads and detections refer to an unknown
/// frame size. A value of another type comes back.
pub fn payload(kind: IoKind, value: AnyValue) -> Result<Value, AnyValue> {
    kinds::kind_spec(kind).wrap(value)
}

/// The Eidos value of `kind` that `value` carries (the `MaskFrame` of a mask
/// value, the [`eidos_core::FrameLease`] of a frame of this build with `()`
/// metadata), read with [`ValueRef::get`] (a frame of any build with
/// [`ValueRef::frame`]); `None` when it carries another type.
pub fn value(kind: IoKind, value: &Value) -> Option<ValueRef<'_>> {
    kinds::kind_spec(kind).read_value(value, &mut kinds::Context::default())
}

/// A new [`Value`] sharing `value`'s carrier, as a node re-emitting it would
/// push it; `None` when it carries no `kind` value.
pub fn share(kind: IoKind, value: &Value) -> Option<Value> {
    kinds::kind_spec(kind).share(value)
}

/// Feeds `value` (carrying `kind`) into `host` on input `port` using the typed feed (the foreign
/// one for a frame).
pub fn feed_host(
    kind: IoKind,
    host: &mut daedalus::host::Host<'_>,
    port: &str,
    value: &Value,
) -> Result<(), String> {
    kinds::kind_spec(kind).feed_host(host, port, value)
}

/// Operations whose nodes this crate writes by hand rather than generating
/// them: the ArUco stages (`crate::aruco`, which pick a pyramid level and
/// rescale coordinates to the full frame) and the detector pipelines.
pub const HAND_WRITTEN: &[&str] = &[
    "aruco.mask_prep",
    "aruco.mask_prep_runs",
    "aruco.quads",
    "aruco.quads_from_runs",
    "aruco.decode",
    "aruco.validate",
    "aruco.refine",
    "aruco.pose",
    "detectors.aruco",
    "detectors.aruco_tracked",
];

/// Hand-written nodes with no catalog operation behind them: the
/// multi-tag pose node, whose known-tag input and camera pose output are no
/// catalog port kind, and the tracked group's tracking stages, which carry
/// the tracker between them as a shared value; and the calibration PnP
/// nodes, the point tracker and the Sim(3) pose graph, whose structured
/// hand-off types (`eidos:pnp_pose`, `eidos:sim3_graph`, ...) are no catalog
/// port kind (see `crate::pnp`, `crate::feature_tracks` and `crate::sim3`).
pub const HAND_WRITTEN_ONLY: &[&str] = &[
    "pyramid.build",
    "pyramid.from_hardware",
    "aruco.multi_tag_pose",
    "aruco.tag_map",
    "detectors.apriltag_pose",
    "export.apriltag_json",
    "draw.tag_overlay",
    "calibration.camera",
    "calibration.pnp_square",
    "calibration.pnp",
    "calibration.pnp_ransac",
    "calibration.pnp_refine",
    "features.detect_points",
    "features.detect",
    "features.track",
    "estimation.sim3_pose_graph",
    "detectors.track_plan",
    "detectors.track_windows",
    "detectors.track_loss",
    "detectors.track_probation",
    "detectors.track_coarse",
    "detectors.track_fine_windows",
    "detectors.track_fine_band",
    "detectors.track_update",
    "mapping.live_map",
    "mapping.vo_pose",
    "mapping.tag_fuse",
    "mapping.map_update",
    "dense.map",
    "depth.stereo",
    "depth.rectify",
    "depth.stereo_match",
    "depth.mono_sweep",
    "depth.filter",
    "depth.to_points",
    "stereo.split_sbs",
    "export.map_json",
    "export.depth_json",
    "export.mesh_json",
    "localization.imu_fuse",
    "localization.multi_pose_fuse",
    "localization.imu_attitude",
    "ml.yolo_detect",
    "ml.classify",
    "ml.depth",
    "ml.infer",
    "export.detections_2d_json",
    "led.play",
];

/// Registers a node (`eidos:<name>`) for every catalog operation not in
/// [`HAND_WRITTEN`].
///
/// The [`OwnedDecl`] list is built once per process so repeated registrations
/// reuse the same [`Arc`](std::sync::Arc) step-body pointers and hit
/// [`Registry::register_owned`]'s promoted-declaration cache instead of
/// leaking fresh `'static` records on every registry build.
pub fn register(registry: &mut Registry) -> Result<(), RegError> {
    static DECLS: OnceLock<Vec<OwnedDecl>> = OnceLock::new();
    let decls = DECLS.get_or_init(|| {
        descriptors()
            .filter(|descriptor| !HAND_WRITTEN.contains(&descriptor.name))
            .map(|descriptor| {
                assert!(
                    descriptor.inputs.len() <= MAX_PORTS && descriptor.outputs.len() <= MAX_PORTS,
                    "{} has more than {MAX_PORTS} inputs or outputs",
                    descriptor.name
                );
                let id = format!("{}:{}", crate::PLUGIN_ID, descriptor.name);
                node::owned_decl(descriptor, id)
            })
            .collect()
    });
    for decl in decls {
        registry.register_owned(decl.clone())?;
    }
    Ok(())
}

/// Registers host inspection serializers for all bare catalog kinds.
pub fn register_serializers(serializers: &mut ValueSerializers) {
    for kind in IoKind::ALL {
        kinds::kind_spec(*kind).register_serializer(serializers);
    }
}
