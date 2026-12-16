//! eidos-draw in the op set, through the catalog: primitives, contours,
//! component bounds, a label map, a heat map, and mask and frame overlays,
//! drawn onto an RGBA frame (and the primitives onto the R8 frame too).
//! Integer rasterization and blending (circles and arrows use `sqrt` and
//! `round`, exact without std), so every output is digested. Marker and
//! tag-pose drawing need eidos-aruco, which needs std, so they are not
//! here.

use alloc::vec;
use alloc::vec::Vec;
use core::any::Any;

use eidos_core::catalog::{CatalogOp, OpDescriptor, OpInputs, OpOutputs, ParamValue};
use eidos_core::{EidosResult, FourCc, FrameLease, FrameLeaseCompat as _, MaskFrame, Rgba8};
use eidos_draw::DrawPrimitive;
use eidos_geometry::{PointI, RectI};
use eidos_mask::{Components, LabelImage};

use crate::{Digest, HEIGHT, WIDTH, digest, find};

/// `BlendMode`'s variants by index (`Replace`, `SourceOver`, `Additive`).
const SOURCE_OVER: ParamValue = ParamValue::Enum(1);

/// An RGBA frame from `src` (an R8 frame): the luma, its inverse and a
/// horizontal ramp, opaque.
fn rgba_frame(src: &FrameLease, alpha_ramp: bool) -> EidosResult<FrameLease> {
    let rows: Vec<Vec<u8>> = src
        .visible_rows(0)?
        .iter()
        .map(|row| row.data().to_vec())
        .collect();
    let mut frame = eidos_frame::allocate(FourCc::RGBA, WIDTH, HEIGHT)?;
    frame.visible_rows_mut(0)?.for_each_row_mut(|y, mut row| {
        for (x, pixel) in row.data().as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let luma = rows[y][x];
            let ramp = (x * 4) as u8;
            let alpha = if alpha_ramp { ramp } else { 255 };
            pixel.copy_from_slice(&[luma, 255 - luma, ramp, alpha]);
        }
    });
    Ok(frame)
}

/// Builds `descriptor` with its defaults and `params` over them, and
/// applies it to `inputs`, writing one frame.
fn draw(
    descriptor: &OpDescriptor,
    params: &[(usize, ParamValue)],
    inputs: &[Option<&dyn Any>],
) -> EidosResult<FrameLease> {
    let mut values: Vec<ParamValue> = descriptor.params.iter().map(|spec| spec.default).collect();
    for &(index, value) in params {
        values[index] = value;
    }
    let mut op: alloc::boxed::Box<dyn CatalogOp> = (descriptor.instantiate)(&values)?;
    let mut out = eidos_frame::allocate(FourCc::R8, 1, 1)?;
    {
        let mut outputs: [&mut dyn Any; 1] = [&mut out];
        op.apply(&OpInputs::new(inputs), &mut OpOutputs::new(&mut outputs))?;
    }
    Ok(out)
}

/// One of each primitive family, some clipped by the frame edge.
fn primitives() -> Vec<DrawPrimitive> {
    let color = |r, g, b, a| Rgba8 { r, g, b, a };
    let point = |x, y| PointI { x, y };
    vec![
        DrawPrimitive::Line {
            start: point(-5, 3),
            end: point(70, 40),
            color: color(255, 0, 0, 255),
        },
        DrawPrimitive::Arrow {
            start: point(8, 40),
            end: point(30, 20),
            color: color(0, 255, 0, 200),
            head_len: 5,
        },
        DrawPrimitive::Rect {
            rect: RectI {
                x: 40,
                y: 4,
                width: 18,
                height: 11,
            },
            color: color(0, 0, 255, 160),
            filled: true,
        },
        DrawPrimitive::Circle {
            center: point(50, 34),
            radius: 9,
            color: color(255, 255, 0, 255),
            filled: false,
        },
        DrawPrimitive::Ellipse {
            center: point(14, 12),
            radius_x: 10,
            radius_y: 6,
            color: color(0, 255, 255, 128),
            filled: true,
        },
        DrawPrimitive::Polygon {
            points: vec![point(30, 30), point(44, 46), point(22, 47)],
            color: color(255, 0, 255, 255),
            filled: true,
        },
        DrawPrimitive::Crosshair {
            center: point(62, 2),
            arm: 4,
            color: color(255, 255, 255, 255),
        },
    ]
}

/// Runs the drawing ops on frames made from `src` (the R8 region frame).
pub(crate) fn run(src: &FrameLease, digests: &mut Vec<Digest>) -> EidosResult<()> {
    let catalog = eidos_draw::catalog::operations();
    let rgba = rgba_frame(src, false)?;
    let mask: MaskFrame = crate::ops_contour::binary_mask(src)?;

    if let Some(descriptor) = find(catalog, "draw.primitives") {
        let primitives = primitives();
        for (name, frame) in [
            ("draw.primitives.rgba", &rgba),
            ("draw.primitives.luma", src),
        ] {
            let inputs: [Option<&dyn Any>; 2] = [Some(frame), Some(&primitives)];
            let out = draw(descriptor, &[(0, SOURCE_OVER)], &inputs)?;
            digests.push(digest(name, &out)?);
        }
    }

    if let (Some(descriptor), Some(contours)) = (
        find(catalog, "draw.contours"),
        crate::ops_contour::find_contours(&mask)?,
    ) {
        let inputs: [Option<&dyn Any>; 2] = [Some(&rgba), Some(&contours)];
        let out = draw(descriptor, &[], &inputs)?;
        digests.push(digest(descriptor.name, &out)?);
    }

    // Components and labels of the same mask, from eidos-mask's catalog.
    if let Some(components_op) = find(
        eidos_mask::catalog::operations(),
        "mask.connected_components",
    ) {
        let values: Vec<ParamValue> = components_op
            .params
            .iter()
            .map(|spec| spec.default)
            .collect();
        let mut op = (components_op.instantiate)(&values)?;
        let mut components = Components::default();
        let mut labels = LabelImage::default();
        {
            let mut outputs: [&mut dyn Any; 2] = [&mut components, &mut labels];
            let inputs: [Option<&dyn Any>; 1] = [Some(&mask)];
            op.apply(&OpInputs::new(&inputs), &mut OpOutputs::new(&mut outputs))?;
        }
        if let Some(descriptor) = find(catalog, "draw.component_bounds") {
            let inputs: [Option<&dyn Any>; 2] = [Some(&rgba), Some(&components)];
            let out = draw(descriptor, &[], &inputs)?;
            digests.push(digest(descriptor.name, &out)?);
        }
        if let Some(descriptor) = find(catalog, "draw.label_map") {
            let inputs: [Option<&dyn Any>; 2] = [Some(&rgba), Some(&labels)];
            let out = draw(descriptor, &[(0, ParamValue::Int(160))], &inputs)?;
            digests.push(digest(descriptor.name, &out)?);
        }
    }

    if let Some(descriptor) = find(catalog, "draw.heat_map") {
        let inputs: [Option<&dyn Any>; 2] = [Some(&rgba), Some(src)];
        let out = draw(descriptor, &[(3, ParamValue::Int(180))], &inputs)?;
        digests.push(digest(descriptor.name, &out)?);
    }

    for name in [
        "draw.mask_overlay.replace",
        "draw.mask_overlay.source_over",
        "draw.mask_overlay.additive",
    ] {
        if let Some(descriptor) = find(catalog, name) {
            let inputs: [Option<&dyn Any>; 2] = [Some(&rgba), Some(&mask)];
            let out = draw(descriptor, &[], &inputs)?;
            digests.push(digest(name, &out)?);
        }
    }

    let overlay = rgba_frame(&crate::ops_contour::binary_mask(src)?.into_frame(), true)?;
    for name in [
        "draw.frame_overlay.replace",
        "draw.frame_overlay.source_over",
        "draw.frame_overlay.additive",
    ] {
        if let Some(descriptor) = find(catalog, name) {
            let inputs: [Option<&dyn Any>; 2] = [Some(&rgba), Some(&overlay)];
            let out = draw(descriptor, &[], &inputs)?;
            digests.push(digest(name, &out)?);
        }
    }
    Ok(())
}
