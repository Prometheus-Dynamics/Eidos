//! Every Eidos operation as a node, generated from the op crates' catalogs
//! (`eidos_core::catalog`).
//!
//! Each op crate lists its operations next to them
//! (`eidos_filter::catalog::operations()`, ...); this module turns every
//! descriptor into a node `eidos:<name>` (`eidos:filter.gaussian_blur`):
//!
//! - inputs: the op's data ports, typed by their `IoKind` (see
//!   [`type_key`] for the type keys), then one config port per
//!   parameter with its default as a constant, and its description and range
//!   in the node metadata (`inputs.<port>.description`, `.min`, `.max`);
//! - outputs: the op's output ports.
//!
//! The node keeps the op (rebuilt only when a parameter changes) and pooled
//! outputs in its state. An op added to a crate's catalog becomes a node
//! here without code in this crate.
//!
//! The ArUco stages and the detector have hand-written nodes instead
//! ([`HAND_WRITTEN`]): they add pyramid levels and full-frame coordinates on
//! top of the same stages, and the detector is a node group.

pub(crate) mod kinds;
mod node;

use std::any::Any;

use daedalus::runtime::plugins::{PluginError, PluginRegistry, PluginResult};
use daedalus::transport::Payload;
use eidos_core::catalog::{IoKind, OpDescriptor};

pub use kinds::AnyValue;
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

/// The type key of `kind`'s ports and payloads (`eidos:contours`; frames are
/// `styx:framelease`).
pub fn type_key(kind: IoKind) -> &'static str {
    kinds::kind_spec(kind).key
}

/// `value`, an Eidos value of `kind` (a `MaskFrame` for
/// [`IoKind::Mask`]), as a payload for a catalog node's `kind` input: masks
/// and run images cover their whole frame, quads and detections refer to an
/// unknown frame size. A value of another type comes back.
pub fn payload(kind: IoKind, value: AnyValue) -> Result<Payload, AnyValue> {
    kinds::kind_spec(kind).wrap(value)
}

/// The Eidos value of `kind` that `payload` carries (the `MaskFrame` of a
/// mask payload); `None` when it carries another type.
pub fn value(kind: IoKind, payload: &Payload) -> Option<&dyn Any> {
    kinds::kind_spec(kind).read(payload, &mut kinds::Context::default())
}

/// A new payload sharing `payload`'s value, as a node re-emitting it would
/// push it; `None` when it carries no `kind` value.
pub fn share(kind: IoKind, payload: &Payload) -> Option<Payload> {
    kinds::kind_spec(kind).share(payload)
}

/// Operations whose nodes this crate writes by hand rather than generating
/// them: the ArUco stages (`crate::aruco`, which pick a pyramid level and
/// rescale coordinates to the full frame) and the detector (the
/// `eidos:detectors.aruco` node group), and the tracked detector
/// (`eidos:detectors.tracked_detect` and its `eidos:detectors.aruco_tracked`
/// group).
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
    "detectors.tracked_detect",
    "detectors.aruco_tracked",
];

/// Hand-written nodes with no catalog operation behind them: the
/// multi-tag pose node, whose known-tag input and camera pose output are no
/// catalog port kind, and the tracked group's tracking stages, which carry
/// the tracker between them as a shared value; and the calibration PnP
/// nodes, the point tracker and the Sim(3) pose graph, whose structured
/// hand-off types (`eidos:pnp_pose`, `eidos:sim3_graph`, ...) are no catalog
/// port kind (see `crate::pnp`, `crate::tracking` and `crate::sim3`).
pub const HAND_WRITTEN_ONLY: &[&str] = &[
    "aruco.multi_tag_pose",
    "calibration.camera",
    "calibration.pnp_square",
    "calibration.pnp",
    "calibration.pnp_ransac",
    "calibration.pnp_refine",
    "features.detect_points",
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
    "dense.map",
    "gpu.invert",
];

fn install_error(message: impl Into<String>) -> PluginError {
    PluginError::Install {
        message: message.into(),
    }
}

/// Registers the kinds' types and a node for every catalog operation not in
/// [`HAND_WRITTEN`], under the installing plugin's prefix.
pub(crate) fn install(registry: &mut PluginRegistry) -> PluginResult<()> {
    for kind in IoKind::ALL {
        kinds::kind_spec(*kind).register(registry)?;
    }
    for descriptor in descriptors() {
        if HAND_WRITTEN.contains(&descriptor.name) {
            continue;
        }
        if descriptor.inputs.len() > MAX_PORTS || descriptor.outputs.len() > MAX_PORTS {
            return Err(install_error(format!(
                "{} has more than {MAX_PORTS} inputs or outputs",
                descriptor.name
            )));
        }
        let id = match &registry.current_prefix {
            Some(prefix) => daedalus::runtime::apply_node_prefix(prefix, descriptor.name),
            None => descriptor.name.to_owned(),
        };
        registry.register_node_decl(node::node_decl(descriptor, &id))?;
        registry
            .handlers
            .try_on(&id, move |node, ctx, io| {
                node::run(descriptor, node, ctx, io)
            })
            .map_err(|error| install_error(error.to_string()))?;
    }
    Ok(())
}
