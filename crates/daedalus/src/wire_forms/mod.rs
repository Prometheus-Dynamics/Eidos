//! Packed little-endian [`daedalus_types::WireForm`] implementations for Eidos
//! boundary types crossing the `daedalus-loader` plugin boundary (`A7`).
//!
//! A keyed type's form and its type expression (`Typed::EXPR`) are one
//! description of the same bytes: the expression of each type with a form is
//! declared here, beside the form, and a host's codec built from it
//! (daedalusd's `WireCodec::structured`) writes and reads exactly what the
//! form does. The `expression_codec` test walks every keyed type the plugin
//! declares and holds it to that.
//!
//! Every decoder is total: malformed, truncated, or out-of-range tags return
//! `None` without panicking or over-allocating.

mod calibration;
#[cfg(test)]
mod expression_codec;
mod mapping;
mod pose;

pub(crate) use calibration::{
    CALIBRATION_COVERAGE_EXPR, CALIBRATION_FRAME_VIEW_EXPR, CALIBRATION_REPORT_EXPR,
};
pub(crate) use mapping::{
    DENSE_DEPTH_EXPR, DENSE_MESH_CHUNKS_EXPR, DENSE_STATUS_EXPR, DENSE_TIMING_EXPR,
    DENSE_TRANSFORMS_EXPR, MAP_DELTA_EXPR, MAP_DELTA_LOG_EXPR, MAP_POSE_EXPR, MAP_SNAPSHOT_EXPR,
    MAP_TIMING_EXPR, MAP_TRAJECTORY_EXPR, POINT_BUFFER_EXPR,
};
pub(crate) use pose::{
    CAMERA_CALIBRATION_EXPR, MULTI_TAG_POSE_EXPR, TAG_POSE_SOLUTIONS_EXPR, TAG_POSES_EXPR,
};

use daedalus_types::{TypeExpr, Variant, WireForm};
use eidos_aruco::{
    ArucoDetection2d, ArucoDetections, ArucoQuad, ArucoQuads, MarkerRejectReason, PointF, PointI,
    RefinedCorners as InnerRefinedCorners, RefinedQuad, RejectedMarker,
};
use eidos_core::FrameLeaseCompat;

use crate::support::frame_size;
use crate::types::{
    BOOL_TYPE, Bytes, Detections, F32_LIST_TYPE, F32_TYPE, FrameStamp, I32_TYPE, LookupTable, Mask,
    PyramidPlacement, Quads, RefinedCorners, RejectedMarkers, STAMP_SEQUENCE, STAMP_TIMESTAMP,
    STRING_TYPE, U8_TYPE, U32_TYPE, USIZE_TYPE, field_def,
};

pub(super) struct Writer<'a> {
    out: &'a mut [u8],
    at: usize,
}

impl<'a> Writer<'a> {
    pub(super) fn new(out: &'a mut [u8]) -> Self {
        Self { out, at: 0 }
    }

    pub(super) fn write<T: WireForm>(&mut self, value: &T) {
        self.at += value.write_wire(&mut self.out[self.at..]);
    }

    pub(super) fn write_u8(&mut self, v: u8) {
        self.write(&v);
    }

    pub(super) fn write_u32(&mut self, v: u32) {
        self.write(&v);
    }

    pub(super) fn write_len(&mut self, len: usize) {
        self.write_u32(len as u32);
    }

    pub(super) fn write_f32(&mut self, v: f32) {
        self.write(&v);
    }

    pub(super) fn write_f64(&mut self, v: f64) {
        self.write(&v);
    }

    pub(super) fn write_i32(&mut self, v: i32) {
        self.write(&v);
    }

    pub(super) fn write_bool(&mut self, v: bool) {
        self.write(&v);
    }

    pub(super) fn write_bytes(&mut self, bytes: &[u8]) {
        self.out[self.at..self.at + bytes.len()].copy_from_slice(bytes);
        self.at += bytes.len();
    }

    /// A [`FrameStamp`], as every stamped type's form begins.
    pub(super) fn write_stamp(&mut self, stamp: &FrameStamp) {
        self.write(stamp);
    }

    pub(super) fn finish(self) -> usize {
        self.at
    }
}

pub(super) struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    pub(super) fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, at: 0 }
    }

    pub(super) fn read<T: WireForm>(&mut self) -> Option<T> {
        let (value, used) = T::read_wire(&self.bytes[self.at..])?;
        self.at += used;
        Some(value)
    }

    pub(super) fn read_u8(&mut self) -> Option<u8> {
        self.read()
    }

    pub(super) fn read_u32(&mut self) -> Option<u32> {
        self.read()
    }

    pub(super) fn read_len(&mut self) -> Option<usize> {
        Some(self.read_u32()? as usize)
    }

    pub(super) fn read_f32(&mut self) -> Option<f32> {
        self.read()
    }

    pub(super) fn read_f64(&mut self) -> Option<f64> {
        self.read()
    }

    pub(super) fn read_i32(&mut self) -> Option<i32> {
        self.read()
    }

    pub(super) fn read_bool(&mut self) -> Option<bool> {
        self.read()
    }

    pub(super) fn read_stamp(&mut self) -> Option<FrameStamp> {
        self.read()
    }

    pub(super) fn read_bytes(&mut self, len: usize) -> Option<&'a [u8]> {
        let end = self.at.checked_add(len)?;
        let slice = self.bytes.get(self.at..end)?;
        self.at = end;
        Some(slice)
    }

    pub(super) fn remaining(&self) -> usize {
        self.bytes.len().saturating_sub(self.at)
    }

    pub(super) fn consumed(&self) -> usize {
        self.at
    }
}

pub(super) fn read_vec_capped<T>(
    r: &mut Reader<'_>,
    min_item_bytes: usize,
    mut read_one: impl FnMut(&mut Reader<'_>) -> Option<T>,
) -> Option<Vec<T>> {
    let len = r.read_len()?;
    let cap = if min_item_bytes > 0 {
        len.min(r.remaining() / min_item_bytes)
    } else {
        len.min(r.remaining())
    };
    let mut out = Vec::with_capacity(cap);
    for _ in 0..len {
        out.push(read_one(r)?);
    }
    Some(out)
}

// The type expressions of the forms below. Each describes its form's bytes
// exactly, field for field, so a host that builds a codec from the expression
// (daedalusd) reads what the plugin wrote and writes what it reads: a number
// is its own width, a fixed array a tuple, a `Vec` a list (a `u32` count),
// an `Option` an optional (a presence byte), an enum its `u32` index.
// `expression_codec`'s test holds every keyed type to that.

const POINT_I32: TypeExpr =
    TypeExpr::Struct(&[field_def!("x", I32_TYPE), field_def!("y", I32_TYPE)]);
const POINT_F32: TypeExpr =
    TypeExpr::Struct(&[field_def!("x", F32_TYPE), field_def!("y", F32_TYPE)]);
const CORNERS_I32: [TypeExpr; 4] = [POINT_I32; 4];
const CORNERS_F32: [TypeExpr; 4] = [POINT_F32; 4];
/// An [`ArucoQuad`]: its four integer corners.
const QUAD: TypeExpr = TypeExpr::Struct(&[field_def!("corners", TypeExpr::Tuple(&CORNERS_I32))]);
/// A [`RefinedQuad`]: its four sub-pixel corners and whether they were refined.
const REFINED_QUAD: TypeExpr = TypeExpr::Struct(&[
    field_def!("corners", TypeExpr::Tuple(&CORNERS_F32)),
    field_def!("refined", BOOL_TYPE),
]);
/// An [`ArucoDetection2d`].
const DETECTION: TypeExpr = TypeExpr::Struct(&[
    field_def!("id", U32_TYPE),
    field_def!("rotation", U8_TYPE),
    field_def!("hamming_distance", U8_TYPE),
    field_def!("quad", QUAD),
]);
const fn unit(name: &'static str) -> Variant {
    Variant {
        name,
        payload: None,
    }
}
/// A [`MarkerRejectReason`], by its index in [`reason_index`]'s order.
const REJECT_REASON: TypeExpr = TypeExpr::Enum(&[
    unit("NotConvex"),
    unit("PerimeterTooSmall"),
    unit("CornersTooClose"),
    unit("TooManyOffFrameCells"),
    unit("TooManyCorrections"),
    unit("UnknownMarker"),
    unit("LowContrast"),
    unit("BorderNotDark"),
    unit("PayloadMismatch"),
]);

/// `eidos:quads`.
pub(crate) const QUADS_EXPR: TypeExpr = TypeExpr::Struct(&[
    STAMP_TIMESTAMP,
    STAMP_SEQUENCE,
    field_def!("frame_width", U32_TYPE),
    field_def!("frame_height", U32_TYPE),
    field_def!("quads", TypeExpr::List(&QUAD)),
    field_def!("subpixel", TypeExpr::List(&REFINED_QUAD)),
]);
/// `eidos:detections`.
pub(crate) const DETECTIONS_EXPR: TypeExpr = TypeExpr::Struct(&[
    STAMP_TIMESTAMP,
    STAMP_SEQUENCE,
    field_def!("frame_width", U32_TYPE),
    field_def!("frame_height", U32_TYPE),
    field_def!("marker_cells", U8_TYPE),
    field_def!("detections", TypeExpr::List(&DETECTION)),
    field_def!("subpixel", TypeExpr::List(&REFINED_QUAD)),
    field_def!("refined", TypeExpr::List(&REFINED_QUAD)),
    field_def!("family", STRING_TYPE),
    field_def!("decision_margins", F32_LIST_TYPE),
]);
const REJECTED_MARKER: TypeExpr = TypeExpr::Struct(&[
    field_def!("index", USIZE_TYPE),
    field_def!("reason", REJECT_REASON),
    field_def!("detection", DETECTION),
]);
/// `eidos:rejected_markers`.
pub(crate) const REJECTED_MARKERS_EXPR: TypeExpr = TypeExpr::Struct(&[
    STAMP_TIMESTAMP,
    STAMP_SEQUENCE,
    field_def!("items", TypeExpr::List(&REJECTED_MARKER)),
]);
/// `eidos:refined_corners`.
pub(crate) const REFINED_CORNERS_EXPR: TypeExpr = TypeExpr::Struct(&[
    STAMP_TIMESTAMP,
    STAMP_SEQUENCE,
    field_def!("items", TypeExpr::List(&REFINED_QUAD)),
]);

/// A [`FrameStamp`]'s bytes: `timestamp_ns` and `sequence`, `u64` each.
pub(super) const STAMP_BYTES: usize = 8 + 8;
const QUAD_BYTES: usize = 4 * 8;
const DETECTION_BYTES: usize = 4 + 1 + 1 + QUAD_BYTES;
const REFINED_QUAD_BYTES: usize = 4 * 8 + 1;
const REJECTED_MARKER_BYTES: usize = 8 + 4 + DETECTION_BYTES;

fn write_quad(w: &mut Writer<'_>, q: &ArucoQuad) {
    for c in q.corners {
        w.write_i32(c.x);
        w.write_i32(c.y);
    }
}

fn read_quad(r: &mut Reader<'_>) -> Option<ArucoQuad> {
    let mut corners = [PointI { x: 0, y: 0 }; 4];
    for c in &mut corners {
        c.x = r.read_i32()?;
        c.y = r.read_i32()?;
    }
    Some(ArucoQuad { corners })
}

fn write_refined_quad(w: &mut Writer<'_>, q: &RefinedQuad) {
    for c in q.corners {
        w.write_f32(c.x);
        w.write_f32(c.y);
    }
    w.write_bool(q.refined);
}

fn read_refined_quad(r: &mut Reader<'_>) -> Option<RefinedQuad> {
    let mut corners = [PointF { x: 0.0, y: 0.0 }; 4];
    for c in &mut corners {
        c.x = r.read_f32()?;
        c.y = r.read_f32()?;
    }
    let refined = r.read_bool()?;
    Some(RefinedQuad { corners, refined })
}

fn write_detection(w: &mut Writer<'_>, d: &ArucoDetection2d) {
    w.write_u32(d.id);
    w.write_u8(d.rotation);
    w.write_u8(d.hamming_distance);
    write_quad(w, &d.quad);
}

fn read_detection(r: &mut Reader<'_>) -> Option<ArucoDetection2d> {
    let id = r.read_u32()?;
    let rotation = r.read_u8()?;
    let hamming_distance = r.read_u8()?;
    let quad = read_quad(r)?;
    Some(ArucoDetection2d {
        id,
        rotation,
        hamming_distance,
        quad,
    })
}

fn reason_index(reason: MarkerRejectReason) -> u32 {
    match reason {
        MarkerRejectReason::NotConvex => 0,
        MarkerRejectReason::PerimeterTooSmall => 1,
        MarkerRejectReason::CornersTooClose => 2,
        MarkerRejectReason::TooManyOffFrameCells => 3,
        MarkerRejectReason::TooManyCorrections => 4,
        MarkerRejectReason::UnknownMarker => 5,
        MarkerRejectReason::LowContrast => 6,
        MarkerRejectReason::BorderNotDark => 7,
        MarkerRejectReason::PayloadMismatch => 8,
    }
}

fn reason_from_index(index: u32) -> Option<MarkerRejectReason> {
    match index {
        0 => Some(MarkerRejectReason::NotConvex),
        1 => Some(MarkerRejectReason::PerimeterTooSmall),
        2 => Some(MarkerRejectReason::CornersTooClose),
        3 => Some(MarkerRejectReason::TooManyOffFrameCells),
        4 => Some(MarkerRejectReason::TooManyCorrections),
        5 => Some(MarkerRejectReason::UnknownMarker),
        6 => Some(MarkerRejectReason::LowContrast),
        7 => Some(MarkerRejectReason::BorderNotDark),
        8 => Some(MarkerRejectReason::PayloadMismatch),
        _ => None,
    }
}

impl WireForm for Bytes {
    fn wire_len(&self) -> usize {
        self.bytes.wire_len()
    }
    fn write_wire(&self, out: &mut [u8]) -> usize {
        self.bytes.write_wire(out)
    }
    fn read_wire(bytes: &[u8]) -> Option<(Self, usize)> {
        let (bytes, used) = Vec::<u8>::read_wire(bytes)?;
        Some((Self { bytes }, used))
    }
    fn cell_len(&self) -> usize {
        self.bytes.cell_len()
    }
    fn write_cell(&self, out: &mut [u8]) -> usize {
        self.bytes.write_cell(out)
    }
    fn read_cell(bytes: &[u8]) -> Option<Self> {
        Vec::<u8>::read_cell(bytes).map(|bytes| Self { bytes })
    }
}

impl WireForm for Quads {
    fn wire_len(&self) -> usize {
        STAMP_BYTES
            + 4
            + 4
            + 4
            + self.quads.items.len() * QUAD_BYTES
            + 4
            + self.subpixel.items.len() * REFINED_QUAD_BYTES
    }

    fn write_wire(&self, out: &mut [u8]) -> usize {
        let mut w = Writer::new(out);
        w.write_stamp(&self.stamp);
        w.write_u32(self.frame_width);
        w.write_u32(self.frame_height);
        w.write_len(self.quads.items.len());
        for q in &self.quads.items {
            write_quad(&mut w, q);
        }
        w.write_len(self.subpixel.items.len());
        for q in &self.subpixel.items {
            write_refined_quad(&mut w, q);
        }
        w.finish()
    }

    fn read_wire(bytes: &[u8]) -> Option<(Self, usize)> {
        let mut r = Reader::new(bytes);
        let stamp = r.read_stamp()?;
        let frame_width = r.read_u32()?;
        let frame_height = r.read_u32()?;
        let quads = read_vec_capped(&mut r, QUAD_BYTES, read_quad)?;
        let subpixel = read_vec_capped(&mut r, REFINED_QUAD_BYTES, read_refined_quad)?;
        Some((
            Self {
                stamp,
                quads: ArucoQuads { items: quads },
                subpixel: InnerRefinedCorners { items: subpixel },
                frame_width,
                frame_height,
            },
            r.consumed(),
        ))
    }
}

impl WireForm for Detections {
    fn wire_len(&self) -> usize {
        STAMP_BYTES
            + 4
            + 4
            + 1
            + 4
            + self.detections.items.len() * DETECTION_BYTES
            + 4
            + self.subpixel.items.len() * REFINED_QUAD_BYTES
            + 4
            + self.refined.items.len() * REFINED_QUAD_BYTES
            + 4
            + self.family.len()
            + 4
            + self.decision_margins.len() * 4
    }

    fn write_wire(&self, out: &mut [u8]) -> usize {
        let mut w = Writer::new(out);
        w.write_stamp(&self.stamp);
        w.write_u32(self.frame_width);
        w.write_u32(self.frame_height);
        w.write_u8(self.marker_cells);
        w.write_len(self.detections.items.len());
        for d in &self.detections.items {
            write_detection(&mut w, d);
        }
        w.write_len(self.subpixel.items.len());
        for q in &self.subpixel.items {
            write_refined_quad(&mut w, q);
        }
        w.write_len(self.refined.items.len());
        for q in &self.refined.items {
            write_refined_quad(&mut w, q);
        }
        w.write_len(self.family.len());
        w.write_bytes(self.family.as_bytes());
        w.write_len(self.decision_margins.len());
        for &m in &self.decision_margins {
            w.write_f32(m);
        }
        w.finish()
    }

    fn read_wire(bytes: &[u8]) -> Option<(Self, usize)> {
        let mut r = Reader::new(bytes);
        let stamp = r.read_stamp()?;
        let frame_width = r.read_u32()?;
        let frame_height = r.read_u32()?;
        let marker_cells = r.read_u8()?;
        let detections = read_vec_capped(&mut r, DETECTION_BYTES, read_detection)?;
        let subpixel = read_vec_capped(&mut r, REFINED_QUAD_BYTES, read_refined_quad)?;
        let refined = read_vec_capped(&mut r, REFINED_QUAD_BYTES, read_refined_quad)?;
        let family_len = r.read_len()?;
        let family_bytes = r.read_bytes(family_len)?;
        let family = std::str::from_utf8(family_bytes).ok()?.to_owned();
        let decision_margins = read_vec_capped(&mut r, 4, |r| r.read_f32())?;
        Some((
            Self {
                stamp,
                detections: ArucoDetections { items: detections },
                subpixel: InnerRefinedCorners { items: subpixel },
                refined: InnerRefinedCorners { items: refined },
                frame_width,
                frame_height,
                marker_cells,
                family,
                decision_margins,
            },
            r.consumed(),
        ))
    }
}

impl WireForm for RejectedMarkers {
    fn wire_len(&self) -> usize {
        STAMP_BYTES + 4 + self.items.len() * REJECTED_MARKER_BYTES
    }

    fn write_wire(&self, out: &mut [u8]) -> usize {
        let mut w = Writer::new(out);
        w.write_stamp(&self.stamp);
        w.write_len(self.items.len());
        for item in &self.items {
            w.write(&item.index);
            w.write_u32(reason_index(item.reason));
            write_detection(&mut w, &item.detection);
        }
        w.finish()
    }

    fn read_wire(bytes: &[u8]) -> Option<(Self, usize)> {
        let mut r = Reader::new(bytes);
        let stamp = r.read_stamp()?;
        let items = read_vec_capped(&mut r, REJECTED_MARKER_BYTES, |r| {
            let index: usize = r.read()?;
            let reason = reason_from_index(r.read_u32()?)?;
            let detection = read_detection(r)?;
            Some(RejectedMarker {
                index,
                detection,
                reason,
            })
        })?;
        Some((Self { stamp, items }, r.consumed()))
    }
}

impl WireForm for RefinedCorners {
    fn wire_len(&self) -> usize {
        STAMP_BYTES + 4 + self.corners.items.len() * REFINED_QUAD_BYTES
    }

    fn write_wire(&self, out: &mut [u8]) -> usize {
        let mut w = Writer::new(out);
        w.write_stamp(&self.stamp);
        w.write_len(self.corners.items.len());
        for q in &self.corners.items {
            write_refined_quad(&mut w, q);
        }
        w.finish()
    }

    fn read_wire(bytes: &[u8]) -> Option<(Self, usize)> {
        let mut r = Reader::new(bytes);
        let stamp = r.read_stamp()?;
        let items = read_vec_capped(&mut r, REFINED_QUAD_BYTES, read_refined_quad)?;
        Some((
            Self {
                stamp,
                corners: InnerRefinedCorners { items },
            },
            r.consumed(),
        ))
    }
}

impl WireForm for LookupTable {
    fn wire_len(&self) -> usize {
        256
    }

    fn write_wire(&self, out: &mut [u8]) -> usize {
        let mut w = Writer::new(out);
        w.write_bytes(&self.table);
        w.finish()
    }

    fn read_wire(bytes: &[u8]) -> Option<(Self, usize)> {
        let mut r = Reader::new(bytes);
        let slice = r.read_bytes(256)?;
        let mut table = [0u8; 256];
        table.copy_from_slice(slice);
        Some((Self { table }, r.consumed()))
    }
}

const MASK_HEADER_BYTES: usize = STAMP_BYTES + 1 + 4 * 4 + 2 * 4;

impl WireForm for Mask {
    fn wire_len(&self) -> usize {
        let (width, height) = frame_size(self.mask.as_frame());
        MASK_HEADER_BYTES + (width as usize).saturating_mul(height as usize)
    }

    fn write_wire(&self, out: &mut [u8]) -> usize {
        let (width, height) = frame_size(self.mask.as_frame());
        let mut w = Writer::new(out);
        w.write_stamp(&self.placement.stamp);
        w.write_u8(self.placement.level);
        w.write_u32(self.placement.width);
        w.write_u32(self.placement.height);
        w.write_u32(self.placement.frame_width);
        w.write_u32(self.placement.frame_height);
        w.write_u32(width);
        w.write_u32(height);
        let row_len = width as usize;
        if let Ok(rows) = self.mask.as_frame().visible_rows(0) {
            for y in 0..height as usize {
                if let Some(row) = rows.row(y) {
                    let bytes = row.data();
                    if bytes.len() >= row_len {
                        w.write_bytes(&bytes[..row_len]);
                    }
                }
            }
        }
        w.finish()
    }

    fn read_wire(bytes: &[u8]) -> Option<(Self, usize)> {
        let mut r = Reader::new(bytes);
        let stamp = r.read_stamp()?;
        let level = r.read_u8()?;
        let placement_width = r.read_u32()?;
        let placement_height = r.read_u32()?;
        let frame_width = r.read_u32()?;
        let frame_height = r.read_u32()?;
        let width = r.read_u32()?;
        let height = r.read_u32()?;
        if width == 0 || height == 0 {
            return None;
        }
        let row_len = usize::try_from(width).ok()?;
        let height_usize = usize::try_from(height).ok()?;
        let pixel_len = row_len.checked_mul(height_usize)?;
        let pixels = r.read_bytes(pixel_len)?;
        let mut mask = eidos_frame::allocate_mask(width, height).ok()?;
        {
            let mut rows = mask.as_frame_mut().visible_rows_mut(0).ok()?;
            for (y, mut row) in rows.iter_mut().enumerate() {
                let dst = row.data();
                if dst.len() < row_len {
                    return None;
                }
                let src = &pixels[y * row_len..(y + 1) * row_len];
                dst[..row_len].copy_from_slice(src);
            }
        }
        Some((
            Self {
                mask,
                placement: PyramidPlacement {
                    stamp,
                    level,
                    width: placement_width,
                    height: placement_height,
                    frame_width,
                    frame_height,
                },
            },
            r.consumed(),
        ))
    }
}

#[cfg(test)]
pub(super) fn assert_round_trip<T: WireForm + PartialEq + std::fmt::Debug>(value: &T) {
    let mut buf = vec![0u8; value.cell_len()];
    let written = value.write_cell(&mut buf);
    assert_eq!(written, buf.len());
    let decoded = T::read_cell(&buf).expect("decode cell");
    assert_eq!(&decoded, value);
    if !buf.is_empty() {
        assert!(
            T::read_cell(&buf[..buf.len() - 1]).is_none(),
            "truncated cell must be refused"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detections_rejected_and_refined_round_trip() {
        let quad = ArucoQuad {
            corners: [
                PointI { x: 10, y: 20 },
                PointI { x: 50, y: 20 },
                PointI { x: 50, y: 60 },
                PointI { x: 10, y: 60 },
            ],
        };
        let refined = RefinedQuad {
            corners: [
                PointF { x: 10.25, y: 20.5 },
                PointF { x: 49.75, y: 20.5 },
                PointF { x: 49.75, y: 59.5 },
                PointF { x: 10.25, y: 59.5 },
            ],
            refined: true,
        };
        let det = ArucoDetection2d {
            id: 17,
            rotation: 0,
            hamming_distance: 1,
            quad,
        };
        let stamp = FrameStamp {
            timestamp_ns: 1_764_892_800_123_456_789,
            sequence: 4_321,
        };
        assert_round_trip(&Quads {
            stamp,
            quads: ArucoQuads { items: vec![quad] },
            subpixel: InnerRefinedCorners {
                items: vec![refined],
            },
            frame_width: 640,
            frame_height: 400,
        });
        assert_round_trip(&Detections {
            stamp,
            detections: ArucoDetections { items: vec![det] },
            subpixel: InnerRefinedCorners {
                items: vec![refined],
            },
            refined: InnerRefinedCorners {
                items: vec![refined],
            },
            frame_width: 640,
            frame_height: 400,
            marker_cells: 6,
            family: "apriltag_36h11".to_owned(),
            decision_margins: vec![42.5],
        });
        assert_round_trip(&RejectedMarkers {
            stamp,
            items: vec![RejectedMarker {
                index: 2,
                detection: det,
                reason: MarkerRejectReason::LowContrast,
            }],
        });
        assert_round_trip(&RefinedCorners {
            stamp,
            corners: InnerRefinedCorners {
                items: vec![refined],
            },
        });
        let raw = Bytes {
            bytes: vec![1, 2, 3, 4],
        };
        let mut buf = vec![0u8; raw.cell_len()];
        assert_eq!(raw.write_cell(&mut buf), 4);
        assert_eq!(Bytes::read_cell(&buf), Some(raw));

        assert_round_trip(&LookupTable::default());

        let mut mask_frame = eidos_frame::allocate_mask(4, 3).expect("allocate mask");
        {
            let mut rows = mask_frame.as_frame_mut().visible_rows_mut(0).expect("rows");
            for (y, mut row) in rows.iter_mut().enumerate() {
                for (x, px) in row.data().iter_mut().take(4).enumerate() {
                    *px = if (x + y) % 2 == 0 { 255 } else { 0 };
                }
            }
        }
        let mask = Mask {
            mask: mask_frame,
            placement: PyramidPlacement {
                stamp,
                level: 1,
                width: 4,
                height: 3,
                frame_width: 8,
                frame_height: 6,
            },
        };
        let mut mbuf = vec![0u8; mask.cell_len()];
        assert_eq!(mask.write_cell(&mut mbuf), mbuf.len());
        let decoded = Mask::read_cell(&mbuf).expect("decode mask");
        assert_eq!(decoded.placement, mask.placement);
        assert_eq!(
            decoded.mask.as_frame().to_visible_vec().expect("decoded"),
            mask.mask.as_frame().to_visible_vec().expect("orig")
        );
        assert!(Mask::read_cell(&mbuf[..mbuf.len() - 1]).is_none());
    }
}
