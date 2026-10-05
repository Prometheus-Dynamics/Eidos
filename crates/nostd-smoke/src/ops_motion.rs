//! eidos-motion in the op set: the two-frame differences and backgrounds,
//! the heat map, trail, highlight and regions, each fed the test frame and
//! then a shifted copy, and the scene-change score over the same pair
//! (its values digested directly; the score has no `Default`, so the slot
//! is built here).

use alloc::boxed::Box;
use alloc::format;
use alloc::vec::Vec;
use core::any::Any;

use eidos_core::catalog::{CatalogOp, IoKind, OpDescriptor, OpInputs, OpOutputs, ParamValue};
use eidos_core::{EidosResult, FourCc, FrameLease, MaskFrame, MotionMask};
use eidos_mask::Components;
use eidos_motion::SceneChangeScore;

use crate::{Approx, Digest, digest_bytes, digest_frames, owned_frame, pattern};

/// Motion's only transcendental math (`atan2`) is in the flow plan, which
/// writes no image; every output here is exact.
pub const TOLERANT: &[&str] = &[];

/// One output slot of `kind`.
fn slot(kind: IoKind) -> EidosResult<Option<Box<dyn Any>>> {
    let frame = || eidos_frame::allocate(FourCc::R8, 1, 1);
    Ok(match kind {
        IoKind::Frame => Some(Box::new(frame()?)),
        IoKind::Mask => Some(Box::new(MaskFrame::from_frame_unchecked(frame()?))),
        IoKind::Components => Some(Box::new(Components::default())),
        IoKind::SceneChange => Some(Box::new(SceneChangeScore {
            width: 0,
            height: 0,
            total_pixels: 0,
            changed_pixels: 0,
            changed_fraction: 0.0,
            mean_abs_delta: 0.0,
            normalized_score: 0.0,
            max_delta: 0,
            high_delta_pixels: 0,
        })),
        _ => None,
    })
}

/// Instantiates `descriptor` from its defaults and applies it to each of
/// `inputs` in turn; returns the outputs of the last call.
fn apply_sequence(
    descriptor: &OpDescriptor,
    inputs: &[&[Option<&dyn Any>]],
) -> EidosResult<Option<Vec<Box<dyn Any>>>> {
    let mut slots = Vec::new();
    for port in descriptor.outputs {
        match slot(port.kind)? {
            Some(slot) => slots.push(slot),
            None => return Ok(None),
        }
    }
    let values: Vec<ParamValue> = descriptor.params.iter().map(|spec| spec.default).collect();
    let mut op: Box<dyn CatalogOp> = (descriptor.instantiate)(&values)?;
    for &input in inputs {
        let mut outputs: Vec<&mut dyn Any> = slots.iter_mut().map(|slot| &mut **slot).collect();
        op.apply(&OpInputs::new(input), &mut OpOutputs::new(&mut outputs))?;
    }
    Ok(Some(slots))
}

/// Digests `slots` under `name`: frames and masks by their bytes, the
/// components by their `Debug` form (counts and integer boxes), the
/// scene-change score by its values (`f32`s by their bits).
fn record(
    name: &'static str,
    slots: &[Box<dyn Any>],
    digests: &mut Vec<Digest>,
) -> EidosResult<()> {
    if let Some(components) = slots
        .first()
        .and_then(|slot| slot.downcast_ref::<Components>())
    {
        digests.push(digest_bytes(name, format!("{components:?}").as_bytes()));
        return Ok(());
    }
    if let Some(score) = slots
        .first()
        .and_then(|slot| slot.downcast_ref::<SceneChangeScore>())
    {
        let mut bytes = Vec::new();
        for count in [
            score.width,
            score.height,
            score.total_pixels,
            score.changed_pixels,
            score.high_delta_pixels,
        ] {
            bytes.extend_from_slice(&(count as u64).to_le_bytes());
        }
        for value in [
            score.changed_fraction,
            score.mean_abs_delta,
            score.normalized_score,
        ] {
            bytes.extend_from_slice(&value.to_bits().to_le_bytes());
        }
        bytes.push(score.max_delta);
        digests.push(digest_bytes(name, &bytes));
        return Ok(());
    }
    let frames = slots.iter().filter_map(|slot| {
        slot.downcast_ref::<FrameLease>()
            .or_else(|| slot.downcast_ref::<MaskFrame>().map(MaskFrame::as_frame))
            .or_else(|| slot.downcast_ref::<MotionMask>().map(MotionMask::as_frame))
    });
    digests.push(digest_frames(name, frames)?);
    Ok(())
}

/// Runs the motion ops over `first` and the pattern shifted by (3, 2).
pub(crate) fn run(
    first: &FrameLease,
    digests: &mut Vec<Digest>,
    _approx: &mut Vec<Approx>,
) -> EidosResult<()> {
    let second = owned_frame(FourCc::R8, 1, |x, y, _| {
        pattern(x.wrapping_sub(3), y.wrapping_sub(2))
    })?;
    let catalog = eidos_motion::catalog::operations();
    let frames: [&[Option<&dyn Any>]; 2] = [&[Some(first)], &[Some(&second)]];
    let mut motion = None;
    for descriptor in catalog {
        let one_frame = matches!(descriptor.inputs, [port] if port.kind == IoKind::Frame);
        if !one_frame {
            continue;
        }
        let Some(slots) = apply_sequence(descriptor, &frames)? else {
            continue;
        };
        record(descriptor.name, &slots, digests)?;
        if descriptor.name == "motion.frame_difference" {
            motion = slots.into_iter().next();
        }
    }

    // The mask consumers, over the frame difference's mask; the highlight
    // paints a packed RGBA copy of the second frame.
    let Some(mask) = motion.as_deref() else {
        return Ok(());
    };
    let color = owned_frame(FourCc::RGBA, 4, |x, y, c| {
        let v = pattern(x.wrapping_sub(3), y.wrapping_sub(2));
        if c == 3 { 255 } else { v }
    })?;
    for descriptor in catalog {
        let inputs: Vec<Option<&dyn Any>> = match descriptor.inputs {
            [port] if port.kind == IoKind::Mask => alloc::vec![Some(mask)],
            [frame, port] if frame.kind == IoKind::Frame && port.kind == IoKind::Mask => {
                alloc::vec![Some(&color as &dyn Any), Some(mask)]
            }
            _ => continue,
        };
        if let Some(slots) = apply_sequence(descriptor, &[&inputs])? {
            record(descriptor.name, &slots, digests)?;
        }
    }
    Ok(())
}
