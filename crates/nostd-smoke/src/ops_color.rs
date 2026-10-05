//! eidos-color in the op set: every catalog entry from a packed RGBA frame
//! to a frame or a mask, plus the mask application and merge. (The Bayer
//! entries need a Bayer source and the statistics entries write result
//! types without a default; they are left out.)

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::any::Any;

use eidos_core::catalog::{CatalogOp, IoKind, OpDescriptor, OpInputs, OpOutputs, ParamValue};
use eidos_core::{EidosResult, FourCc, FrameLease, MaskFrame};

use crate::{Approx, Digest, digest_frames, frame_bytes, owned_frame, pattern};

/// The color ops whose tables come from transcendental math: the sRGB
/// transfer (`powf`) and Lab's `cbrt`. Compared within tolerance.
pub const TOLERANT: &[&str] = &["color.rgb_to_lab", "color.lab_to_rgb"];

/// One output slot of `kind`, or `None` for a kind this set does not run.
fn slot(kind: IoKind) -> EidosResult<Option<Box<dyn Any>>> {
    let frame = || eidos_frame::allocate(FourCc::R8, 1, 1);
    Ok(match kind {
        IoKind::Frame => Some(Box::new(frame()?)),
        IoKind::Mask => Some(Box::new(MaskFrame::from_frame_unchecked(frame()?))),
        _ => None,
    })
}

/// The frame an output slot holds.
fn slot_frame(slot: &dyn Any) -> Option<&FrameLease> {
    slot.downcast_ref::<FrameLease>()
        .or_else(|| slot.downcast_ref::<MaskFrame>().map(MaskFrame::as_frame))
}

/// Builds `descriptor` from its defaults and applies it to `inputs`; `None`
/// when one of its outputs is a kind this set does not run.
pub(crate) fn apply(
    descriptor: &OpDescriptor,
    params: &[(usize, ParamValue)],
    inputs: &[Option<&dyn Any>],
) -> EidosResult<Option<Vec<Box<dyn Any>>>> {
    let mut slots = Vec::new();
    for port in descriptor.outputs {
        match slot(port.kind)? {
            Some(slot) => slots.push(slot),
            None => return Ok(None),
        }
    }
    let mut values: Vec<ParamValue> = descriptor.params.iter().map(|spec| spec.default).collect();
    for &(index, value) in params {
        values[index] = value;
    }
    let mut op: Box<dyn CatalogOp> = (descriptor.instantiate)(&values)?;
    {
        let mut outputs: Vec<&mut dyn Any> = slots.iter_mut().map(|slot| &mut **slot).collect();
        op.apply(&OpInputs::new(inputs), &mut OpOutputs::new(&mut outputs))?;
    }
    Ok(Some(slots))
}

/// The output frames' bytes and digest under `name`, into `digests` or,
/// for a name in `tolerant`, into `approx`.
pub(crate) fn record(
    name: &'static str,
    slots: &[Box<dyn Any>],
    tolerant: &[&str],
    digests: &mut Vec<Digest>,
    approx: &mut Vec<Approx>,
) -> EidosResult<()> {
    let frames = slots.iter().filter_map(|slot| slot_frame(&**slot));
    if tolerant.contains(&name) {
        approx.push(Approx::Bytes(name, frame_bytes(frames)?));
    } else {
        digests.push(digest_frames(name, frames)?);
    }
    Ok(())
}

/// Runs the color ops on a packed RGBA frame made from the test pattern.
pub(crate) fn run(digests: &mut Vec<Digest>, approx: &mut Vec<Approx>) -> EidosResult<()> {
    let rgba = owned_frame(FourCc::RGBA, 4, |x, y, c| {
        let v = pattern(x, y);
        match c {
            0 => v,
            1 => 255 - v,
            2 => v.wrapping_mul(7).wrapping_add((x * 5) as u8),
            _ => 128 + (y as u8),
        }
    })?;
    let catalog = eidos_color::catalog::operations();
    let input: [Option<&dyn Any>; 1] = [Some(&rgba)];
    let mut mask = None;
    for descriptor in catalog {
        let one_frame = matches!(descriptor.inputs, [port] if port.kind == IoKind::Frame);
        if !one_frame || descriptor.name.starts_with("color.bayer") {
            continue;
        }
        let Some(slots) = apply(descriptor, &[], &input)? else {
            continue;
        };
        record(descriptor.name, &slots, TOLERANT, digests, approx)?;
        if descriptor.name == "color.mask" {
            mask = slots.into_iter().next();
        }
    }

    // The color mask applied to the frame, and merged with itself.
    if let Some(mask) = mask.as_deref() {
        if let Some(apply_mask) = catalog.iter().find(|d| d.name == "color.mask_apply") {
            let inputs: [Option<&dyn Any>; 2] = [Some(&rgba), Some(mask)];
            if let Some(slots) = apply(apply_mask, &[], &inputs)? {
                record(apply_mask.name, &slots, TOLERANT, digests, approx)?;
            }
        }
        if let Some(merge) = catalog.iter().find(|d| d.name == "color.merge_masks") {
            let inputs: [Option<&dyn Any>; 4] = [Some(mask), Some(mask), None, None];
            if let Some(slots) = apply(merge, &[], &inputs)? {
                record(merge.name, &slots, TOLERANT, digests, approx)?;
            }
        }
    }
    Ok(())
}
