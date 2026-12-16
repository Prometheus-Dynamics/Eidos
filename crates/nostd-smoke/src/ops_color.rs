//! eidos-color in the op set: every catalog entry from a packed RGBA frame
//! to a frame or a mask, the mask application and merge, the Bayer entries
//! over an RGGB frame, and the statistics (histograms, stats, percentiles),
//! whose result values are digested directly (their types have no
//! `Default`, so the slots are built here).

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::any::Any;

use eidos_color::{ColorHistogramResult, ColorPercentiles, ColorStatsResult, JointHistogramResult};
use eidos_core::catalog::{CatalogOp, IoKind, OpDescriptor, OpInputs, OpOutputs, ParamValue};
use eidos_core::{EidosResult, FourCc, FrameLease, FrameLeaseCompat as _, MaskFrame};

use crate::{Approx, Digest, digest_bytes, digest_frames, frame_bytes, owned_frame, pattern};

/// The color ops whose tables come from transcendental math: the sRGB
/// transfer (`powf`) and Lab's and Luv's `cbrt`. Compared within tolerance.
pub const TOLERANT: &[&str] = &[
    "color.rgb_to_lab",
    "color.lab_to_rgb",
    "color.rgb_to_luv",
    "color.luv_to_rgb",
];

/// One output slot of `kind`, or `None` for a kind this set does not run.
fn slot(kind: IoKind) -> EidosResult<Option<Box<dyn Any>>> {
    let frame = || eidos_frame::allocate(FourCc::R8, 1, 1);
    Ok(match kind {
        IoKind::Frame => Some(Box::new(frame()?)),
        IoKind::Mask => Some(Box::new(MaskFrame::from_frame_unchecked(frame()?))),
        IoKind::Histogram => Some(Box::new(ColorHistogramResult {
            channel_count: 0,
            channels: [[0; 256]; 4],
        })),
        IoKind::JointHistogram => Some(Box::new(JointHistogramResult {
            first_channel: 0,
            second_channel: 0,
            bins: Vec::new(),
        })),
        IoKind::ColorStats => Some(Box::new(ColorStatsResult {
            channel_count: 0,
            count: 0,
            mean: [0.0; 4],
            stddev: [0.0; 4],
            min: [0; 4],
            max: [0; 4],
        })),
        IoKind::ColorPercentiles => Some(Box::new(ColorPercentiles {
            channel_count: 0,
            p50: [0; 4],
            p90: [0; 4],
        })),
        _ => None,
    })
}

/// `value` as eight little-endian bytes.
fn push_count(bytes: &mut Vec<u8>, value: usize) {
    bytes.extend_from_slice(&(value as u64).to_le_bytes());
}

/// A statistics result's values as little-endian bytes (`f64`s by their
/// bits), or `None` for a slot that is not one.
fn result_bytes(slot: &dyn Any) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    if let Some(histogram) = slot.downcast_ref::<ColorHistogramResult>() {
        push_count(&mut bytes, histogram.channel_count);
        for bin in histogram.channels.iter().flatten() {
            bytes.extend_from_slice(&bin.to_le_bytes());
        }
    } else if let Some(joint) = slot.downcast_ref::<JointHistogramResult>() {
        push_count(&mut bytes, joint.first_channel);
        push_count(&mut bytes, joint.second_channel);
        for bin in &joint.bins {
            bytes.extend_from_slice(&bin.to_le_bytes());
        }
    } else if let Some(stats) = slot.downcast_ref::<ColorStatsResult>() {
        push_count(&mut bytes, stats.channel_count);
        bytes.extend_from_slice(&stats.count.to_le_bytes());
        for value in stats.mean.iter().chain(&stats.stddev) {
            bytes.extend_from_slice(&value.to_bits().to_le_bytes());
        }
        bytes.extend_from_slice(&stats.min);
        bytes.extend_from_slice(&stats.max);
    } else {
        let percentiles = slot.downcast_ref::<ColorPercentiles>()?;
        push_count(&mut bytes, percentiles.channel_count);
        bytes.extend_from_slice(&percentiles.p50);
        bytes.extend_from_slice(&percentiles.p90);
    }
    Some(bytes)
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
    if let Some(bytes) = slots.first().and_then(|slot| result_bytes(&**slot)) {
        digests.push(digest_bytes(name, &bytes));
        return Ok(());
    }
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
        // One frame in, any further inputs optional (left out).
        let one_frame = matches!(descriptor.inputs, [port, rest @ ..]
            if port.kind == IoKind::Frame && rest.iter().all(|port| port.optional));
        // Bayer and YUV entries read their own layouts (below).
        if !one_frame
            || descriptor.name.starts_with("color.bayer")
            || descriptor.name == "color.yuv_to_rgb"
        {
            continue;
        }
        let mut inputs: Vec<Option<&dyn Any>> = alloc::vec![None; descriptor.inputs.len()];
        inputs[0] = input[0];
        // 32 x 32 joint bins: the default 256 x 256 is a quarter megabyte.
        let params: &[(usize, ParamValue)] = if descriptor.name == "color.joint_histogram" {
            &[(0, ParamValue::Int(32))]
        } else {
            &[]
        };
        let Some(slots) = apply(descriptor, params, &inputs)? else {
            continue;
        };
        record(descriptor.name, &slots, TOLERANT, digests, approx)?;
        if descriptor.name == "color.mask" {
            mask = slots.into_iter().next();
        }
    }

    // The stats again, over the pixels a mask of the brighter half selects
    // (the color mask's defaults select every pixel).
    if let Some(stats) = catalog.iter().find(|d| d.name == "color.stats") {
        let half = MaskFrame::from_frame_unchecked(owned_frame(FourCc::R8, 1, |x, y, _| {
            if pattern(x, y) > 100 { 255 } else { 0 }
        })?);
        let inputs: [Option<&dyn Any>; 2] = [Some(&rgba), Some(&half)];
        if let Some(slots) = apply(stats, &[], &inputs)? {
            record("color.stats.masked", &slots, TOLERANT, digests, approx)?;
        }
    }

    // The Bayer entries over an RGGB frame of the pattern (each site its
    // channel's value), with both demosaic algorithms.
    let bayer = owned_frame(FourCc::RGGB, 1, |x, y, _| {
        let v = pattern(x, y);
        match (x % 2, y % 2) {
            (0, 0) => v,
            (1, 1) => 255 - v,
            _ => v / 2 + (x as u8),
        }
    })?;
    let bayer_input: [Option<&dyn Any>; 1] = [Some(&bayer)];
    if let Some(luma) = catalog.iter().find(|d| d.name == "color.bayer_to_luma")
        && let Some(slots) = apply(luma, &[], &bayer_input)?
    {
        record(luma.name, &slots, TOLERANT, digests, approx)?;
    }
    if let Some(demosaic) = catalog.iter().find(|d| d.name == "color.bayer_demosaic") {
        // DemosaicParams: format (default RGB3), then the algorithm.
        for (name, algorithm) in [
            ("color.bayer_demosaic.bilinear", 0),
            ("color.bayer_demosaic.green_smoothed", 1),
        ] {
            let params = [(1, ParamValue::Enum(algorithm))];
            if let Some(slots) = apply(demosaic, &params, &bayer_input)? {
                record(name, &slots, TOLERANT, digests, approx)?;
            }
        }
    }

    // YUV to RGB over an NV12 frame of the pattern (chroma from the
    // pattern's mirror), and over a YUYV one in BT.709 full range.
    if let Some(yuv) = catalog.iter().find(|d| d.name == "color.yuv_to_rgb") {
        let mut nv12 = eidos_frame::allocate(FourCc::NV12, crate::WIDTH, crate::HEIGHT)?;
        nv12.visible_rows_mut(0)?.for_each_row_mut(|y, mut row| {
            for (x, byte) in row.data().iter_mut().enumerate() {
                *byte = pattern(x, y);
            }
        });
        nv12.visible_rows_mut(1)?.for_each_row_mut(|y, mut row| {
            for (x, byte) in row.data().iter_mut().enumerate() {
                *byte = 255 - pattern(x, 2 * y);
            }
        });
        let input: [Option<&dyn Any>; 1] = [Some(&nv12)];
        if let Some(slots) = apply(yuv, &[], &input)? {
            record(yuv.name, &slots, TOLERANT, digests, approx)?;
        }
        let yuyv = owned_frame(FourCc::YUYV, 2, |x, y, c| {
            if c == 0 {
                pattern(x, y)
            } else {
                255 - pattern(x, y)
            }
        })?;
        let input: [Option<&dyn Any>; 1] = [Some(&yuyv)];
        // YuvToRgbParams: format, matrix (BT.709 = 1), range (full = 1).
        let params = [(1, ParamValue::Enum(1)), (2, ParamValue::Enum(1))];
        if let Some(slots) = apply(yuv, &params, &input)? {
            record(
                "color.yuv_to_rgb.yuyv_709_full",
                &slots,
                TOLERANT,
                digests,
                approx,
            )?;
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
