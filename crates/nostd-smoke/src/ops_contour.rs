//! eidos-contour in the op set: tracing (component boundaries with holes,
//! and Suzuki-Abe with its hierarchy), then simplification, convex hulls and
//! enclosing circles, through the catalog. Integer tracing plus `sqrt`,
//! which is exact without std, so every output is digested.

use alloc::vec::Vec;
use core::any::Any;

use eidos_contour::Contours;
use eidos_contour::catalog::EnclosingCircles;
use eidos_core::catalog::{CatalogOp, OpDescriptor, OpInputs, OpOutputs, ParamValue};
use eidos_core::{EidosResult, FrameLease, FrameLeaseCompat as _, MaskFrame};

use crate::{Digest, digest_bytes, find};

/// A binary mask of `src` (an owned R8 frame): 255 where the gradient
/// lies in 151..=189 (diagonal stripes, several touching the frame edge)
/// and on the bright square with an 8 x 8 hole cut out of it, else 0.
pub(crate) fn binary_mask(src: &FrameLease) -> EidosResult<MaskFrame> {
    let mut frame = crate::owned_copy(src)?;
    frame.visible_rows_mut(0)?.for_each_row_mut(|y, mut row| {
        for (x, value) in row.data().iter_mut().enumerate() {
            let hole = (24..32).contains(&x) && (16..24).contains(&y);
            let on = (151..190).contains(value) || (*value == 230 && !hole);
            *value = if on { 255 } else { 0 };
        }
    });
    MaskFrame::try_from_frame(frame)
}

/// Every point of `contours`, little-endian, each contour preceded by its
/// length.
pub(crate) fn contour_bytes(contours: &Contours) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&(contours.items.len() as u32).to_le_bytes());
    for contour in &contours.items {
        bytes.extend_from_slice(&(contour.points.len() as u32).to_le_bytes());
        for point in &contour.points {
            bytes.extend_from_slice(&point.x.to_le_bytes());
            bytes.extend_from_slice(&point.y.to_le_bytes());
        }
    }
    bytes
}

/// Builds `descriptor` with its defaults and `params` over them, and
/// applies it to `inputs`, writing `out`.
fn apply_into<T: Any>(
    descriptor: &OpDescriptor,
    params: &[(usize, ParamValue)],
    inputs: &[Option<&dyn Any>],
    out: &mut T,
) -> EidosResult<()> {
    let mut values: Vec<ParamValue> = descriptor.params.iter().map(|spec| spec.default).collect();
    for &(index, value) in params {
        values[index] = value;
    }
    let mut op: alloc::boxed::Box<dyn CatalogOp> = (descriptor.instantiate)(&values)?;
    let mut outputs: [&mut dyn Any; 1] = [out];
    op.apply(&OpInputs::new(inputs), &mut OpOutputs::new(&mut outputs))
}

/// Traces `mask`'s contours with `contour.find`'s defaults (holes
/// included); `None` if the catalog has no such entry.
pub(crate) fn find_contours(mask: &MaskFrame) -> EidosResult<Option<Contours>> {
    let Some(descriptor) = find(eidos_contour::catalog::operations(), "contour.find") else {
        return Ok(None);
    };
    let mut contours = Contours::default();
    apply_into(descriptor, &[], &[Some(mask)], &mut contours)?;
    Ok(Some(contours))
}

/// Runs the contour ops on a mask of `src` and digests their outputs.
pub(crate) fn run(src: &FrameLease, digests: &mut Vec<Digest>) -> EidosResult<()> {
    let catalog = eidos_contour::catalog::operations();
    let mask = binary_mask(src)?;
    let Some(contours) = find_contours(&mask)? else {
        return Ok(());
    };
    digests.push(digest_bytes("contour.find", &contour_bytes(&contours)));

    let mask_input: [Option<&dyn Any>; 1] = [Some(&mask)];
    // Suzuki-Abe with outer/hole hierarchy, storing run endpoints only.
    if let Some(descriptor) = find(catalog, "contour.find") {
        let mut out = Contours::default();
        let params = [(2, ParamValue::Enum(2)), (3, ParamValue::Enum(1))];
        apply_into(descriptor, &params, &mask_input, &mut out)?;
        digests.push(digest_bytes(
            "contour.find.suzuki_abe_simple",
            &contour_bytes(&out),
        ));
    }
    if let Some(boundaries) = find(catalog, "contour.component_boundaries") {
        let mut out = Contours::default();
        apply_into(boundaries, &[], &mask_input, &mut out)?;
        digests.push(digest_bytes(boundaries.name, &contour_bytes(&out)));
    }

    let contour_input: [Option<&dyn Any>; 1] = [Some(&contours)];
    for name in ["contour.simplify", "contour.convex_hull"] {
        if let Some(descriptor) = find(catalog, name) {
            let mut out = contours.clone();
            apply_into(descriptor, &[], &contour_input, &mut out)?;
            digests.push(digest_bytes(name, &contour_bytes(&out)));
        }
    }

    if let Some(circles) = find(catalog, "contour.enclosing_circle") {
        let mut out = EnclosingCircles::default();
        apply_into(circles, &[], &contour_input, &mut out)?;
        let mut bytes = Vec::new();
        for circle in &out.items {
            match circle {
                Some(circle) => {
                    for value in [circle.center.x, circle.center.y, circle.radius] {
                        bytes.extend_from_slice(&value.to_bits().to_le_bytes());
                    }
                }
                None => bytes.push(0),
            }
        }
        digests.push(digest_bytes(circles.name, &bytes));
    }
    Ok(())
}
