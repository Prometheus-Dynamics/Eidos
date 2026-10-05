//! eidos-filter in the op set: every catalog entry that maps one frame to
//! frames, plus the pyramid and non-maximum suppression.

use alloc::vec::Vec;
use core::any::Any;

use eidos_core::catalog::{CatalogOp, IoKind, OpDescriptor, OpInputs, OpOutputs, ParamValue};
use eidos_core::{EidosResult, FourCc, FrameLease};

use crate::{Approx, Digest, digest_frames, frame_bytes};

/// The filter ops whose tables come from transcendental math (`powf`,
/// `ln`/`ln_1p`, `exp`, `atan2`). Without std that math is libm's, which
/// may differ from std's in the last bit, so an output byte may differ by
/// one level: these are compared within tolerance ([`Approx`]), not by digest.
pub const TOLERANT: &[&str] = &[
    "filter.gamma",
    "filter.log_intensity",
    "filter.bilateral",
    "filter.recursive_gaussian",
    // The orientation plane is quantized from `atan2`.
    "filter.gradient",
    "filter.non_max_suppression",
];

/// Parameters over the defaults, where a default would skip the math
/// worth checking (gamma 1 is the identity).
fn overrides(name: &str) -> &'static [(usize, ParamValue)] {
    match name {
        "filter.gamma" => &[(0, ParamValue::Float(2.2))],
        "filter.log_intensity" => &[(0, ParamValue::Float(4.0))],
        _ => &[],
    }
}

/// Builds `descriptor` from its defaults and [`overrides`], and applies it
/// to `inputs`, writing `outputs.len()` frames.
fn apply(descriptor: &OpDescriptor, inputs: &[Option<&dyn Any>]) -> EidosResult<Vec<FrameLease>> {
    let mut values: Vec<ParamValue> = descriptor.params.iter().map(|spec| spec.default).collect();
    for &(index, value) in overrides(descriptor.name) {
        values[index] = value;
    }
    let mut op: alloc::boxed::Box<dyn CatalogOp> = (descriptor.instantiate)(&values)?;
    let mut frames = Vec::with_capacity(descriptor.outputs.len());
    for _ in descriptor.outputs {
        frames.push(eidos_frame::allocate(FourCc::R8, 1, 1)?);
    }
    {
        let mut outputs: Vec<&mut dyn Any> = frames
            .iter_mut()
            .map(|frame| frame as &mut dyn Any)
            .collect();
        op.apply(&OpInputs::new(inputs), &mut OpOutputs::new(&mut outputs))?;
    }
    Ok(frames)
}

fn frame_to_frames(descriptor: &OpDescriptor) -> bool {
    matches!(descriptor.inputs, [port] if port.kind == IoKind::Frame)
        && descriptor
            .outputs
            .iter()
            .all(|port| port.kind == IoKind::Frame)
}

/// Runs the filter ops on `src`: exact outputs into `digests`, the
/// [`TOLERANT`] ones into `approx`.
pub(crate) fn run(
    src: &FrameLease,
    digests: &mut Vec<Digest>,
    approx: &mut Vec<Approx>,
) -> EidosResult<()> {
    let catalog = eidos_filter::catalog::operations();
    let input: [Option<&dyn Any>; 1] = [Some(src)];
    let mut gradient = None;
    for descriptor in catalog
        .iter()
        .filter(|descriptor| frame_to_frames(descriptor))
    {
        let frames = apply(descriptor, &input)?;
        if TOLERANT.contains(&descriptor.name) {
            approx.push(Approx::Bytes(descriptor.name, frame_bytes(&frames)?));
        } else {
            digests.push(digest_frames(descriptor.name, &frames)?);
        }
        if descriptor.name == "filter.gradient" {
            gradient = Some(frames);
        }
    }

    // Non-maximum suppression over the gradient's magnitude and orientation.
    if let (Some(nms), Some(gradient)) = (
        catalog
            .iter()
            .find(|d| d.name == "filter.non_max_suppression"),
        gradient.as_deref(),
    ) {
        let inputs: Vec<Option<&dyn Any>> = gradient
            .iter()
            .map(|frame| Some(frame as &dyn Any))
            .collect();
        let frames = apply(nms, &inputs)?;
        approx.push(Approx::Bytes(nms.name, frame_bytes(&frames)?));
    }

    // The pyramid: every level.
    if let Some(pyramid) = catalog.iter().find(|d| d.name == "filter.pyramid") {
        let values: Vec<ParamValue> = pyramid.params.iter().map(|spec| spec.default).collect();
        let mut op = (pyramid.instantiate)(&values)?;
        let mut out = eidos_filter::ImagePyramidOutput::default();
        {
            let mut outputs: [&mut dyn Any; 1] = [&mut out];
            op.apply(&OpInputs::new(&input), &mut OpOutputs::new(&mut outputs))?;
        }
        let levels = out.levels.iter().map(|level| level.as_frame());
        digests.push(digest_frames(pyramid.name, levels)?);
    }
    Ok(())
}
