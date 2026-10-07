//! Hand-off types between Eidos nodes, with stable type keys.
//!
//! Each type wraps the Eidos value a stage reads or writes, so nodes pass
//! them on without converting. The keys are a public contract: graph
//! documents, plans and host code store them.
//!
//! | Key | Type | Schema |
//! | --- | --- | --- |
//! | `eidos:mask` | [`Mask`] | opaque; inspected as its geometry and foreground count |
//! | `eidos:runs` | [`Runs`] | opaque; inspected as its geometry and run count |
//! | `eidos:quads` | [`Quads`] | structured |
//! | `eidos:detections` | [`Detections`] | structured |
//! | `eidos:rejected_markers` | [`RejectedMarkers`] | structured |
//! | `eidos:refined_corners` | [`RefinedCorners`] | structured |
//! | `eidos:tag_poses` | [`TagPoses`] | structured |
//! | `eidos:tag_pose_solutions` | [`TagPoseSolutions`] | structured; `status` is `calibrated` or `uncalibrated` |
//! | `eidos:field_layout` | [`FieldLayout`] | structured; graph constants deserialize into it |
//! | `eidos:field_pose` | [`FieldPose`] | structured; `status` is `calibrated` or `uncalibrated` |
//! | `eidos:bytes` | [`Bytes`] | opaque; inspected as its length |
//! | `eidos:lut` | [`LookupTable`] | opaque; inspected as its table |
//! | `eidos:draw_primitives` | [`DrawPrimitives`] | opaque; inspected as its count |
//!
//! Structured types describe their fields in their `TypeExpr`, and their
//! `ToValue` matches it; host inspection (`HostGraph::inspect_payload`)
//! shows them field by field. The opaque types get a value serializer that
//! reports what they hold, never the pixels. The catalog nodes' other kinds
//! are Eidos values registered under their own keys
//! ([`crate::catalog::type_key`]).

use std::borrow::Cow;

use daedalus::data::daedalus_type::DaedalusTypeExpr;
use daedalus::data::model::{StructField, StructFieldValue, TypeExpr, Value, ValueType};
use daedalus::data::to_value::ToValue;
use daedalus::type_key;
use eidos_aruco::{ArucoDetection2d, ArucoDetections, ArucoQuad, ArucoQuads, CompactRunImage};
use eidos_core::MaskFrame;

pub const MASK_TYPE_KEY: &str = "eidos:mask";
pub const RUNS_TYPE_KEY: &str = "eidos:runs";
pub const QUADS_TYPE_KEY: &str = "eidos:quads";
pub const DETECTIONS_TYPE_KEY: &str = "eidos:detections";
pub const REJECTED_MARKERS_TYPE_KEY: &str = "eidos:rejected_markers";
pub const REFINED_CORNERS_TYPE_KEY: &str = "eidos:refined_corners";
pub const TAG_POSES_TYPE_KEY: &str = "eidos:tag_poses";
pub const TAG_POSE_SOLUTIONS_TYPE_KEY: &str = "eidos:tag_pose_solutions";
pub const FIELD_LAYOUT_TYPE_KEY: &str = "eidos:field_layout";
pub const FIELD_POSE_TYPE_KEY: &str = "eidos:field_pose";
pub const BYTES_TYPE_KEY: &str = "eidos:bytes";
pub const LUT_TYPE_KEY: &str = "eidos:lut";
pub const DRAW_PRIMITIVES_TYPE_KEY: &str = "eidos:draw_primitives";

/// Where a mask or run image sits in its frame's pyramid.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PyramidPlacement {
    /// Pyramid level the plane was computed on: 0 is the full frame, 1 the
    /// half-size level, 2 the quarter-size one.
    pub level: u8,
    /// Size of that plane.
    pub width: u32,
    pub height: u32,
    /// Size of the full-resolution frame (level 0).
    pub frame_width: u32,
    pub frame_height: u32,
}

impl PyramidPlacement {
    fn fields(&self) -> [StructFieldValue; 5] {
        [
            field("level", Value::Int(i64::from(self.level))),
            field("width", Value::Int(i64::from(self.width))),
            field("height", Value::Int(i64::from(self.height))),
            field("frame_width", Value::Int(i64::from(self.frame_width))),
            field("frame_height", Value::Int(i64::from(self.frame_height))),
        ]
    }
}

/// A foreground byte mask (`eidos:mask`): 255 foreground, 0 background, on
/// one pyramid level of a frame.
#[type_key(MASK_TYPE_KEY)]
pub struct Mask {
    pub mask: MaskFrame,
    pub placement: PyramidPlacement,
}

/// Foreground runs (`eidos:runs`): per-row `RowRun`s of the same
/// foreground a [`Mask`] holds, without the mask.
#[type_key(RUNS_TYPE_KEY)]
#[derive(Clone, Debug, Default)]
pub struct Runs {
    pub runs: CompactRunImage,
    pub placement: PyramidPlacement,
}

/// Candidate quads (`eidos:quads`) in full-resolution frame pixels: quads
/// found on a pyramid level are already rescaled to level 0.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Quads {
    pub quads: ArucoQuads,
    /// Sub-pixel corners of the quads, `subpixel.items[i]` for
    /// `quads.items[i]` (`eidos_aruco::rescale_quads_subpixel`), or empty
    /// when only the integer corners are known. Decode samples at these
    /// when present.
    pub subpixel: eidos_aruco::RefinedCorners,
    pub frame_width: u32,
    pub frame_height: u32,
}

impl Quads {
    /// The sub-pixel corners, when there is one set per quad.
    pub fn subpixel_corners(&self) -> Option<&eidos_aruco::RefinedCorners> {
        (!self.subpixel.items.is_empty() && self.subpixel.items.len() == self.quads.items.len())
            .then_some(&self.subpixel)
    }
}

/// Decoded markers (`eidos:detections`) in full-resolution frame pixels.
///
/// Every detection's corners, integer and sub-pixel, are in marker order:
/// corner 0 is the marker's own top-left corner, then top-right,
/// bottom-right and bottom-left, clockwise on screen, whatever the marker's
/// rotation in the image; `rotation` is relative to those corners, so 0
/// (see `eidos_aruco::marker_order`). [`RefinedCorners`] keep that order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Detections {
    pub detections: ArucoDetections,
    /// Sub-pixel corners of the detections, `subpixel.items[i]` for
    /// `detections.items[i]`, or empty when only the integer corners are
    /// known. Validation and refinement read these when present.
    pub subpixel: eidos_aruco::RefinedCorners,
    pub frame_width: u32,
    pub frame_height: u32,
}

impl Detections {
    /// The sub-pixel corners, when there is one set per detection.
    pub fn subpixel_corners(&self) -> Option<&eidos_aruco::RefinedCorners> {
        (!self.subpixel.items.is_empty()
            && self.subpixel.items.len() == self.detections.items.len())
        .then_some(&self.subpixel)
    }
}

/// Detections a validation stage dropped (`eidos:rejected_markers`), with
/// the gate that dropped each.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RejectedMarkers {
    pub items: Vec<eidos_aruco::RejectedMarker>,
}

/// Sub-pixel corners (`eidos:refined_corners`), parallel to the detections
/// they refine: `corners.items[i]` belongs to detection `i`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RefinedCorners {
    pub corners: eidos_aruco::RefinedCorners,
}

/// Tag poses in the camera frame (`eidos:tag_poses`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TagPoses {
    pub poses: eidos_aruco::TagPoses,
}

/// An encoded file's bytes (`eidos:bytes`), for the decoders.
#[type_key(BYTES_TYPE_KEY)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Bytes {
    pub bytes: Vec<u8>,
}

/// A 256-entry lookup table (`eidos:lut`).
#[type_key(LUT_TYPE_KEY)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LookupTable {
    pub table: [u8; 256],
}

impl Default for LookupTable {
    /// The identity table.
    fn default() -> Self {
        let mut table = [0u8; 256];
        for (index, value) in table.iter_mut().enumerate() {
            *value = index as u8;
        }
        Self { table }
    }
}

/// Shapes to draw (`eidos:draw_primitives`).
#[type_key(DRAW_PRIMITIVES_TYPE_KEY)]
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrawPrimitives {
    pub primitives: Vec<eidos_draw::DrawPrimitive>,
}

fn field(name: &str, value: Value) -> StructFieldValue {
    StructFieldValue {
        name: name.to_owned(),
        value,
    }
}

fn struct_type(fields: &[(&str, TypeExpr)]) -> TypeExpr {
    TypeExpr::Struct(
        fields
            .iter()
            .map(|(name, ty)| StructField {
                name: (*name).to_owned(),
                ty: ty.clone(),
            })
            .collect(),
    )
}

fn int() -> TypeExpr {
    TypeExpr::Scalar(ValueType::Int)
}

fn float() -> TypeExpr {
    TypeExpr::Scalar(ValueType::Float)
}

fn list(item: TypeExpr) -> TypeExpr {
    TypeExpr::List(Box::new(item))
}

fn point_type(component: TypeExpr) -> TypeExpr {
    struct_type(&[("x", component.clone()), ("y", component)])
}

fn corners_type(component: TypeExpr) -> TypeExpr {
    list(point_type(component))
}

fn int_corners(quad: &ArucoQuad) -> Value {
    Value::List(
        quad.corners
            .iter()
            .map(|corner| {
                Value::Struct(vec![
                    field("x", Value::Int(i64::from(corner.x))),
                    field("y", Value::Int(i64::from(corner.y))),
                ])
            })
            .collect(),
    )
}

fn float_corners(corners: &[eidos_aruco::PointF; 4]) -> Value {
    Value::List(
        corners
            .iter()
            .map(|corner| {
                Value::Struct(vec![
                    field("x", Value::Float(f64::from(corner.x))),
                    field("y", Value::Float(f64::from(corner.y))),
                ])
            })
            .collect(),
    )
}

fn float_corner_list(corners: &eidos_aruco::RefinedCorners) -> Value {
    Value::List(
        corners
            .items
            .iter()
            .map(|quad| float_corners(&quad.corners))
            .collect(),
    )
}

fn detection_type() -> TypeExpr {
    struct_type(&[
        ("id", int()),
        ("rotation", int()),
        ("hamming_distance", int()),
        ("corners", corners_type(int())),
    ])
}

fn detection_value(detection: &ArucoDetection2d) -> Value {
    Value::Struct(vec![
        field("id", Value::Int(i64::from(detection.id))),
        field("rotation", Value::Int(i64::from(detection.rotation))),
        field(
            "hamming_distance",
            Value::Int(i64::from(detection.hamming_distance)),
        ),
        field("corners", int_corners(&detection.quad)),
    ])
}

impl DaedalusTypeExpr for Quads {
    const TYPE_KEY: &'static str = QUADS_TYPE_KEY;

    fn type_expr() -> TypeExpr {
        struct_type(&[
            ("frame_width", int()),
            ("frame_height", int()),
            ("quads", list(corners_type(int()))),
            ("subpixel", list(corners_type(float()))),
        ])
    }
}

impl ToValue for Quads {
    fn to_value(&self) -> Value {
        Value::Struct(vec![
            field("frame_width", Value::Int(i64::from(self.frame_width))),
            field("frame_height", Value::Int(i64::from(self.frame_height))),
            field(
                "quads",
                Value::List(self.quads.items.iter().map(int_corners).collect()),
            ),
            field("subpixel", float_corner_list(&self.subpixel)),
        ])
    }
}

impl DaedalusTypeExpr for Detections {
    const TYPE_KEY: &'static str = DETECTIONS_TYPE_KEY;

    fn type_expr() -> TypeExpr {
        struct_type(&[
            ("frame_width", int()),
            ("frame_height", int()),
            ("detections", list(detection_type())),
            ("subpixel", list(corners_type(float()))),
        ])
    }
}

impl ToValue for Detections {
    fn to_value(&self) -> Value {
        Value::Struct(vec![
            field("frame_width", Value::Int(i64::from(self.frame_width))),
            field("frame_height", Value::Int(i64::from(self.frame_height))),
            field(
                "detections",
                Value::List(self.detections.items.iter().map(detection_value).collect()),
            ),
            field("subpixel", float_corner_list(&self.subpixel)),
        ])
    }
}

impl DaedalusTypeExpr for RejectedMarkers {
    const TYPE_KEY: &'static str = REJECTED_MARKERS_TYPE_KEY;

    fn type_expr() -> TypeExpr {
        list(struct_type(&[
            ("index", int()),
            ("reason", TypeExpr::Scalar(ValueType::String)),
            ("detection", detection_type()),
        ]))
    }
}

impl ToValue for RejectedMarkers {
    fn to_value(&self) -> Value {
        Value::List(
            self.items
                .iter()
                .map(|rejected| {
                    Value::Struct(vec![
                        field("index", Value::Int(rejected.index as i64)),
                        field(
                            "reason",
                            Value::String(Cow::Owned(format!("{:?}", rejected.reason))),
                        ),
                        field("detection", detection_value(&rejected.detection)),
                    ])
                })
                .collect(),
        )
    }
}

impl DaedalusTypeExpr for RefinedCorners {
    const TYPE_KEY: &'static str = REFINED_CORNERS_TYPE_KEY;

    fn type_expr() -> TypeExpr {
        list(struct_type(&[
            ("refined", TypeExpr::Scalar(ValueType::Bool)),
            ("corners", corners_type(float())),
        ]))
    }
}

impl ToValue for RefinedCorners {
    fn to_value(&self) -> Value {
        Value::List(
            self.corners
                .items
                .iter()
                .map(|quad| {
                    Value::Struct(vec![
                        field("refined", Value::Bool(quad.refined)),
                        field(
                            "corners",
                            Value::List(
                                quad.corners
                                    .iter()
                                    .map(|corner| {
                                        Value::Struct(vec![
                                            field("x", Value::Float(f64::from(corner.x))),
                                            field("y", Value::Float(f64::from(corner.y))),
                                        ])
                                    })
                                    .collect(),
                            ),
                        ),
                    ])
                })
                .collect(),
        )
    }
}

impl DaedalusTypeExpr for TagPoses {
    const TYPE_KEY: &'static str = TAG_POSES_TYPE_KEY;

    fn type_expr() -> TypeExpr {
        list(struct_type(&[
            ("id", int()),
            ("translation", list(float())),
            ("rotation", list(float())),
        ]))
    }
}

impl ToValue for TagPoses {
    fn to_value(&self) -> Value {
        let floats = |values: &[f32]| {
            Value::List(
                values
                    .iter()
                    .map(|value| Value::Float(f64::from(*value)))
                    .collect(),
            )
        };
        Value::List(
            self.poses
                .items
                .iter()
                .map(|pose| {
                    Value::Struct(vec![
                        field("id", Value::Int(i64::from(pose.id))),
                        field("translation", floats(&pose.translation)),
                        field("rotation", floats(&pose.rotation)),
                    ])
                })
                .collect(),
        )
    }
}

/// Inspection value of a [`Mask`]: its placement and foreground pixel
/// count, never the pixels.
pub fn mask_inspection(mask: &Mask) -> Value {
    let mut foreground = 0u64;
    if let Ok(rows) = mask.mask.as_frame().visible_rows(0) {
        for index in 0..rows.len() {
            if let Some(row) = rows.row(index) {
                foreground += row.data().iter().filter(|value| **value != 0).count() as u64;
            }
        }
    }
    let mut fields = mask.placement.fields().to_vec();
    fields.push(field("foreground_pixels", Value::Int(foreground as i64)));
    Value::Struct(fields)
}

/// Inspection value of [`Runs`]: their placement and run count.
pub fn runs_inspection(runs: &Runs) -> Value {
    let mut fields = runs.placement.fields().to_vec();
    fields.push(field(
        "run_count",
        Value::Int(runs.runs.runs().len() as i64),
    ));
    Value::Struct(fields)
}

/// Every detection's full pose solution (`eidos:tag_pose_solutions`): both
/// IPPE poses in the camera frame, their reprojection errors and the
/// ambiguity.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TagPoseSolutions {
    pub solutions: eidos_aruco::TagPoseSolutions,
}

/// One tag of a [`FieldLayout`]: its id, edge length, and pose in the
/// field (`field_from_tag`: translation and unit quaternion).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FieldLayoutTag {
    pub id: u32,
    /// Edge length of the marker's black square, in metres.
    pub side: f64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub qw: f64,
    pub qx: f64,
    pub qy: f64,
    pub qz: f64,
}

/// Where each tag of a field is (`eidos:field_layout`), the graph-side form
/// of [`eidos_calibration::FieldLayout`]. A graph constant
/// (`{"tags": [{"id": 1, "side": 0.165, "x": .., "y": .., "z": .., "qw":
/// .., "qx": .., "qy": .., "qz": ..}, ..]}`) deserializes into it.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FieldLayout {
    pub tags: Vec<FieldLayoutTag>,
}

impl FieldLayout {
    /// The typed layout the solver reads.
    pub fn to_layout(&self) -> eidos_calibration::FieldLayout {
        eidos_calibration::FieldLayout::new(
            self.tags
                .iter()
                .map(|tag| eidos_calibration::FieldTag {
                    id: tag.id,
                    side: tag.side,
                    field_from_tag: eidos_calibration::Se3Transform {
                        rotation: eidos_calibration::rotation_matrix_from_quaternion(
                            eidos_calibration::Quaternion {
                                w: tag.qw,
                                x: tag.qx,
                                y: tag.qy,
                                z: tag.qz,
                            },
                        ),
                        translation: eidos_calibration::Translation3 {
                            x: tag.x,
                            y: tag.y,
                            z: tag.z,
                        },
                    },
                })
                .collect(),
        )
    }

    /// From the typed layout.
    pub fn from_layout(layout: &eidos_calibration::FieldLayout) -> Self {
        Self {
            tags: layout
                .tags
                .iter()
                .map(|tag| {
                    let q = eidos_calibration::se3_quaternion(&tag.field_from_tag);
                    let t = tag.field_from_tag.translation;
                    FieldLayoutTag {
                        id: tag.id,
                        side: tag.side,
                        x: t.x,
                        y: t.y,
                        z: t.z,
                        qw: q.w,
                        qx: q.x,
                        qy: q.y,
                        qz: q.z,
                    }
                })
                .collect(),
        }
    }

    /// Parses [`eidos_calibration::FieldLayout::parse_text`]'s plain-text
    /// layout (`tag <id> <side> <x> <y> <z> <qw> <qx> <qy> <qz>` per line).
    pub fn parse_text(text: &str) -> Result<Self, eidos_calibration::FieldLayoutParseError> {
        eidos_calibration::FieldLayout::parse_text(text).map(|layout| Self::from_layout(&layout))
    }
}

/// The camera (and robot) pose in a field of tags (`eidos:field_pose`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FieldPose {
    pub pose: eidos_calibration::FieldPose,
}

fn bool_type() -> TypeExpr {
    TypeExpr::Scalar(ValueType::Bool)
}

/// `{translation: [x, y, z], rotation: [x, y, z, w]}`, the quaternion in
/// [`TagPoses`]' order.
fn pose_type() -> TypeExpr {
    struct_type(&[("translation", list(float())), ("rotation", list(float()))])
}

fn floats(values: &[f64]) -> Value {
    Value::List(values.iter().map(|value| Value::Float(*value)).collect())
}

fn pose_value(pose: &eidos_calibration::Se3Transform) -> Value {
    let q = eidos_calibration::se3_quaternion(pose);
    let t = pose.translation;
    Value::Struct(vec![
        field("translation", floats(&[t.x, t.y, t.z])),
        field("rotation", floats(&[q.x, q.y, q.z, q.w])),
    ])
}

fn status_value(status: eidos_calibration::CalibrationStatus) -> Value {
    Value::String(Cow::Borrowed(status.name()))
}

impl DaedalusTypeExpr for TagPoseSolutions {
    const TYPE_KEY: &'static str = TAG_POSE_SOLUTIONS_TYPE_KEY;

    fn type_expr() -> TypeExpr {
        struct_type(&[
            ("status", TypeExpr::Scalar(ValueType::String)),
            (
                "tags",
                list(struct_type(&[
                    ("id", int()),
                    ("best", pose_type()),
                    ("best_error_px", float()),
                    ("has_alternative", bool_type()),
                    ("alternative", pose_type()),
                    ("alternative_error_px", float()),
                    ("ambiguity", float()),
                ])),
            ),
        ])
    }
}

impl ToValue for TagPoseSolutions {
    fn to_value(&self) -> Value {
        let tags = Value::List(
            self.solutions
                .items
                .iter()
                .map(|item| {
                    let solution = &item.solution;
                    let alternative = solution.alternative.unwrap_or(solution.best);
                    Value::Struct(vec![
                        field("id", Value::Int(i64::from(item.id))),
                        field("best", pose_value(&solution.best.camera_from_object)),
                        field("best_error_px", Value::Float(solution.best.rms_px)),
                        field(
                            "has_alternative",
                            Value::Bool(solution.alternative.is_some()),
                        ),
                        field("alternative", pose_value(&alternative.camera_from_object)),
                        field("alternative_error_px", Value::Float(alternative.rms_px)),
                        field("ambiguity", Value::Float(solution.ambiguity)),
                    ])
                })
                .collect(),
        );
        Value::Struct(vec![
            field("status", status_value(self.solutions.status)),
            field("tags", tags),
        ])
    }
}

impl DaedalusTypeExpr for FieldLayout {
    const TYPE_KEY: &'static str = FIELD_LAYOUT_TYPE_KEY;

    fn type_expr() -> TypeExpr {
        struct_type(&[(
            "tags",
            list(struct_type(&[
                ("id", int()),
                ("side", float()),
                ("x", float()),
                ("y", float()),
                ("z", float()),
                ("qw", float()),
                ("qx", float()),
                ("qy", float()),
                ("qz", float()),
            ])),
        )])
    }
}

impl ToValue for FieldLayout {
    fn to_value(&self) -> Value {
        Value::Struct(vec![field(
            "tags",
            Value::List(
                self.tags
                    .iter()
                    .map(|tag| {
                        Value::Struct(vec![
                            field("id", Value::Int(i64::from(tag.id))),
                            field("side", Value::Float(tag.side)),
                            field("x", Value::Float(tag.x)),
                            field("y", Value::Float(tag.y)),
                            field("z", Value::Float(tag.z)),
                            field("qw", Value::Float(tag.qw)),
                            field("qx", Value::Float(tag.qx)),
                            field("qy", Value::Float(tag.qy)),
                            field("qz", Value::Float(tag.qz)),
                        ])
                    })
                    .collect(),
            ),
        )])
    }
}

impl DaedalusTypeExpr for FieldPose {
    const TYPE_KEY: &'static str = FIELD_POSE_TYPE_KEY;

    fn type_expr() -> TypeExpr {
        struct_type(&[
            ("status", TypeExpr::Scalar(ValueType::String)),
            ("valid", bool_type()),
            ("camera_in_field", pose_type()),
            ("has_robot", bool_type()),
            ("robot_in_field", pose_type()),
            ("rms_px", float()),
            ("inlier_tags", int()),
            ("ambiguity", float()),
            ("unknown_tags", int()),
            ("unsolved_tags", int()),
            (
                "tags",
                list(struct_type(&[
                    ("id", int()),
                    ("inlier", bool_type()),
                    ("field_rms_px", float()),
                    ("camera_from_tag", pose_type()),
                    ("single", pose_type()),
                    ("single_error_px", float()),
                    ("single_ambiguity", float()),
                ])),
            ),
        ])
    }
}

impl ToValue for FieldPose {
    fn to_value(&self) -> Value {
        let pose = &self.pose;
        let robot = pose.field_from_robot.unwrap_or(pose.field_from_camera);
        Value::Struct(vec![
            field("status", status_value(pose.status)),
            field("valid", Value::Bool(pose.valid)),
            field("camera_in_field", pose_value(&pose.field_from_camera)),
            field("has_robot", Value::Bool(pose.field_from_robot.is_some())),
            field("robot_in_field", pose_value(&robot)),
            field("rms_px", Value::Float(pose.rms_px)),
            field("inlier_tags", Value::Int(i64::from(pose.inlier_tags))),
            field("ambiguity", Value::Float(pose.ambiguity)),
            field("unknown_tags", Value::Int(i64::from(pose.unknown_tags))),
            field("unsolved_tags", Value::Int(i64::from(pose.unsolved_tags))),
            field(
                "tags",
                Value::List(
                    pose.tags
                        .iter()
                        .map(|tag| {
                            Value::Struct(vec![
                                field("id", Value::Int(i64::from(tag.id))),
                                field("inlier", Value::Bool(tag.inlier)),
                                field("field_rms_px", Value::Float(tag.field_rms_px)),
                                field("camera_from_tag", pose_value(&tag.camera_from_tag)),
                                field("single", pose_value(&tag.single.best.camera_from_object)),
                                field("single_error_px", Value::Float(tag.single.best.rms_px)),
                                field("single_ambiguity", Value::Float(tag.single.ambiguity)),
                            ])
                        })
                        .collect(),
                ),
            ),
        ])
    }
}
