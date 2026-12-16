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
//! | `eidos:tag_pose_solutions` | [`TagPoseSolutions`] | structured; `status` is the enum `uncalibrated`, `calibrated`, `image_size_mismatch` |
//! | `eidos:known_tag_poses` | [`KnownTagPoses`] | structured; graph constants deserialize into it |
//! | `eidos:camera_calibration` | [`CameraCalibration`] | structured; graph constants deserialize into it |
//! | `eidos:camera_extrinsics` | [`CameraExtrinsics`] | structured; graph constants deserialize into it |
//! | `eidos:multi_tag_pose` | [`MultiTagPose`] | structured; `status` is the enum `uncalibrated`, `calibrated`, `image_size_mismatch` |
//! | `eidos:bytes` | [`Bytes`] | opaque; inspected as its length |
//! | `eidos:lut` | [`LookupTable`] | opaque; inspected as its table |
//! | `eidos:draw_primitives` | [`DrawPrimitives`] | opaque; inspected as its count |
//! | `eidos:image_points` | [`ImagePoints`] | structured; `points` (`{x, y}` pixels) and `image` (`{width, height}`, optional on input) |
//! | `eidos:object_points` | [`ObjectPoints`] | structured; a list of `{x, y, z}` |
//! | `eidos:pnp_pose` | [`PnpPose`] | structured; `valid`, the pose, its error, ambiguity and inliers |
//! | `eidos:tracked_points` | [`TrackedPoints`] | structured; a list of `{x, y, status, error}` |
//! | `eidos:feature_tracks` | [`FeatureTracks`] | structured; a list of `{id, x, y, age, status}`, a `summary` of counts and the `image` size |
//! | `eidos:sim3_graph` | [`Sim3Graph`] | structured; keyframe similarities, edges and anchors |
//! | `eidos:sim3_solution` | [`Sim3Solution`] | structured; the corrected similarities and the solve's report |
//!
//! Frame stamps, one rule: every detection or pose output that comes from a
//! frame carries the frame's [`FrameStamp`] (`timestamp_ns`, the pairing key;
//! `sequence`, the camera's frame sequence), first in its type expression,
//! wire form and host value: [`Mask`] and [`Runs`] (in their
//! [`PyramidPlacement`]), [`Quads`], [`Detections`], [`RejectedMarkers`],
//! [`RefinedCorners`], [`TagPoses`], [`TagPoseSolutions`], [`MultiTagPose`],
//! [`ImagePoints`], [`PnpPose`], [`FeatureTracks`], and the calibration
//! node's view; `eidos:map_pose` keeps `t_ns` and adds `sequence`.
//!
//! A structured type with a wire form (the types a plugin's boundary carries)
//! has a `TypeExpr` that describes that form's bytes exactly, field for field
//! (`u32`s as `u32`, fixed arrays as tuples, enums as their `u32` index): it
//! is what a host's codec, daedalusd's among them, writes and reads. Host
//! inspection (`to_host_value`, `HostGraph::inspect_payload`) is a separate,
//! friendlier view of the same value (names for enums, derived angles). The
//! opaque types get a value serializer that
//! reports what they hold, never the pixels. The catalog nodes' other kinds
//! are Eidos values registered under their own keys
//! ([`crate::catalog::type_key`]).

use daedalus::host::{HostValue, ValueSerializers};
use daedalus::prelude::{Value, WireForm};
use daedalus_types::{
    Code, Error as TypeError, FromLiteral, Literal, Scalar, TypeExpr, TypeKey, Typed,
};
use eidos_aruco::{ArucoDetection2d, ArucoDetections, ArucoQuad, ArucoQuads, CompactRunImage};
use eidos_core::{FrameLeaseCompat, MaskFrame};

/// The key of a frame port: Styx's `styx:frame` ([`crate::frames::StyxFrame`]).
pub const FRAME_TYPE_KEY: &str = crate::frames::FRAME_KEY;
pub const MASK_TYPE_KEY: &str = "eidos:mask";
pub const RUNS_TYPE_KEY: &str = "eidos:runs";
pub const QUADS_TYPE_KEY: &str = "eidos:quads";
pub const DETECTIONS_TYPE_KEY: &str = "eidos:detections";
pub const REJECTED_MARKERS_TYPE_KEY: &str = "eidos:rejected_markers";
pub const REFINED_CORNERS_TYPE_KEY: &str = "eidos:refined_corners";
pub const TAG_POSES_TYPE_KEY: &str = "eidos:tag_poses";
pub const TAG_POSE_SOLUTIONS_TYPE_KEY: &str = "eidos:tag_pose_solutions";
pub const KNOWN_TAG_POSES_TYPE_KEY: &str = "eidos:known_tag_poses";
pub const CAMERA_CALIBRATION_TYPE_KEY: &str = "eidos:camera_calibration";
pub const CAMERA_EXTRINSICS_TYPE_KEY: &str = "eidos:camera_extrinsics";
pub const MULTI_TAG_POSE_TYPE_KEY: &str = "eidos:multi_tag_pose";
pub const BYTES_TYPE_KEY: &str = "eidos:bytes";
pub const LUT_TYPE_KEY: &str = "eidos:lut";
pub const DRAW_PRIMITIVES_TYPE_KEY: &str = "eidos:draw_primitives";

macro_rules! impl_opaque_typed {
    ($($ty:ty => $key:expr),* $(,)?) => {$(
        impl Typed for $ty {
            const KEY: TypeKey = TypeKey::new($key);
            const EXPR: TypeExpr = TypeExpr::Opaque(TypeKey::new($key));
        }
    )*};
}

/// The frame a value was found on: its source `styx:frame`'s capture time
/// and sequence, the numbers the frame's own entry carries
/// ([`crate::frames::StyxFrame::entry`]).
///
/// Every detection or pose found on a frame carries it. `timestamp_ns` is the
/// pairing key: a host pairs the value with that frame (its preview among
/// them, whose envelope carries the same entry field) by an exact match.
/// `sequence` is the camera's frame sequence, for counting dropped frames; it
/// is not a pairing key (a preview's own sequence counts previews). Zero for
/// a value not found on a frame (a graph constant). The wire form and every
/// type expression write it as `timestamp_ns` then `sequence`, both `u64`.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, WireForm,
)]
pub struct FrameStamp {
    /// When the frame was captured, `CLOCK_MONOTONIC` nanoseconds (the
    /// entry's `timestamp_ns`): the pairing key.
    pub timestamp_ns: u64,
    /// The camera's frame sequence (the entry's `id`, a camera's V4L2
    /// sequence): a gap in it counts dropped frames.
    pub sequence: u64,
}

impl FrameStamp {
    /// The stamp of `frame`, from its entry.
    pub fn of(frame: &crate::frames::StyxFrame) -> Self {
        let entry = frame.entry();
        Self {
            timestamp_ns: entry.timestamp_ns,
            sequence: entry.id,
        }
    }

    /// The stamp of a frame read in place: the same entry's numbers
    /// ([`crate::frames::read_frame`] keeps the source frame's entry).
    pub fn of_ref(frame: &eidos_core::FrameRef<'_>) -> Self {
        Self {
            timestamp_ns: frame.timestamp_ns(),
            sequence: frame.id(),
        }
    }

    /// The stamp's two host fields, `timestamp_ns` then `sequence`.
    pub fn fields(&self) -> [(String, HostValue); 2] {
        [
            field("timestamp_ns", HostValue::Int(self.timestamp_ns as i64)),
            field("sequence", HostValue::Int(self.sequence as i64)),
        ]
    }

    /// `fields` followed by `rest`, as one struct.
    pub(crate) fn host_struct(
        &self,
        rest: impl IntoIterator<Item = (String, HostValue)>,
    ) -> HostValue {
        HostValue::Struct(self.fields().into_iter().chain(rest).collect())
    }
}

/// Where a mask or run image sits in its frame's pyramid.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PyramidPlacement {
    /// The frame the plane was computed from.
    pub stamp: FrameStamp,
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
    fn fields(&self) -> [(String, HostValue); 7] {
        let [timestamp_ns, sequence] = self.stamp.fields();
        [
            timestamp_ns,
            sequence,
            field("level", HostValue::Int(i64::from(self.level))),
            field("width", HostValue::Int(i64::from(self.width))),
            field("height", HostValue::Int(i64::from(self.height))),
            field("frame_width", HostValue::Int(i64::from(self.frame_width))),
            field("frame_height", HostValue::Int(i64::from(self.frame_height))),
        ]
    }
}

/// A foreground byte mask (`eidos:mask`): 255 foreground, 0 background, on
/// one pyramid level of a frame.
pub struct Mask {
    pub mask: MaskFrame,
    pub placement: PyramidPlacement,
}

/// Foreground runs (`eidos:runs`): per-row `RowRun`s of the same
/// foreground a [`Mask`] holds, without the mask.
#[derive(Clone, Debug, Default)]
pub struct Runs {
    pub runs: CompactRunImage,
    pub placement: PyramidPlacement,
}

/// Candidate quads (`eidos:quads`) in full-resolution frame pixels: quads
/// found on a pyramid level are already rescaled to level 0.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Quads {
    /// The frame it was found on.
    pub stamp: FrameStamp,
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
    /// The frame it was found on.
    pub stamp: FrameStamp,
    pub detections: ArucoDetections,
    /// Sub-pixel corners of the detections, `subpixel.items[i]` for
    /// `detections.items[i]`, or empty when only the integer corners are
    /// known. Validation and refinement read these when present.
    pub subpixel: eidos_aruco::RefinedCorners,
    /// The detector's best corners: the refined corners, `refined.items[i]`
    /// for `detections.items[i]` (the same values as the detector's
    /// `refined_corners` output), or empty when the producer did not refine.
    /// Pose and mapping nodes read these when no `refined_corners` input is
    /// connected, so a graph that wires only `detections` still solves from
    /// the refined corners.
    pub refined: eidos_aruco::RefinedCorners,
    pub frame_width: u32,
    pub frame_height: u32,
    /// Cells across the markers' black square, border included, for the
    /// dictionary they were decoded with; 0 when unknown. Refinement sizes
    /// its clipping correction from it. In-process only: not part of the
    /// value's inspected shape.
    pub marker_cells: u8,
    /// Tag family / dictionary name (e.g. `"apriltag_36h11"`, `"aruco_4x4_50"`),
    /// empty when unknown.
    pub family: String,
    /// Per-detection decision margin in luma units (`[0.0, 128.0]`), parallel to
    /// `detections.items` (empty when not computed).
    pub decision_margins: Vec<f32>,
}

impl Detections {
    /// The sub-pixel corners, when there is one set per detection.
    pub fn subpixel_corners(&self) -> Option<&eidos_aruco::RefinedCorners> {
        (!self.subpixel.items.is_empty()
            && self.subpixel.items.len() == self.detections.items.len())
        .then_some(&self.subpixel)
    }

    /// Copies `src` into `self`, reusing `self`'s buffers (a pooled output
    /// allocates nothing once it has held a frame's worth).
    pub fn copy_from(&mut self, src: &Self) {
        self.stamp = src.stamp;
        self.detections.items.clear();
        self.detections
            .items
            .extend_from_slice(&src.detections.items);
        self.subpixel.items.clear();
        self.subpixel.items.extend_from_slice(&src.subpixel.items);
        self.refined.items.clear();
        self.refined.items.extend_from_slice(&src.refined.items);
        self.frame_width = src.frame_width;
        self.frame_height = src.frame_height;
        self.marker_cells = src.marker_cells;
        self.family.clear();
        self.family.push_str(&src.family);
        self.decision_margins.clear();
        self.decision_margins
            .extend_from_slice(&src.decision_margins);
    }

    /// The refined corners, when there is one set per detection.
    pub fn refined_corners(&self) -> Option<&eidos_aruco::RefinedCorners> {
        (!self.refined.items.is_empty() && self.refined.items.len() == self.detections.items.len())
            .then_some(&self.refined)
    }

    /// The best corners a pose or map can solve from, and which they are:
    /// `connected` (a `refined_corners` input) when given, else the
    /// detector's refined corners, else its sub-pixel corners, else `None`
    /// (the integer corners).
    pub fn best_corners<'a>(
        &'a self,
        connected: Option<&'a eidos_aruco::RefinedCorners>,
    ) -> (Option<&'a eidos_aruco::RefinedCorners>, CornerSource) {
        if let Some(corners) = connected {
            (Some(corners), CornerSource::Connected)
        } else if let Some(corners) = self.refined_corners() {
            (Some(corners), CornerSource::Refined)
        } else if let Some(corners) = self.subpixel_corners() {
            (Some(corners), CornerSource::Subpixel)
        } else {
            (None, CornerSource::Integer)
        }
    }
}

/// Which corners a pose or map solved from (see [`Detections::best_corners`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CornerSource {
    /// A connected `refined_corners` input.
    Connected,
    /// The detections' own refined corners.
    Refined,
    /// The detections' sub-pixel quad corners (not refined).
    Subpixel,
    /// The integer corners.
    Integer,
    /// No corners of this frame: the pose was not solved from tags here
    /// (coasted, fused from other poses, or not solved).
    #[default]
    None,
}

impl CornerSource {
    /// The name in inspected values and logs.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Connected => "connected",
            Self::Refined => "refined",
            Self::Subpixel => "subpixel",
            Self::Integer => "integer",
            Self::None => "none",
        }
    }
}

/// Detections a validation stage dropped (`eidos:rejected_markers`), with
/// the gate that dropped each.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RejectedMarkers {
    /// The frame it was found on.
    pub stamp: FrameStamp,
    pub items: Vec<eidos_aruco::RejectedMarker>,
}

/// Sub-pixel corners (`eidos:refined_corners`), parallel to the detections
/// they refine: `corners.items[i]` belongs to detection `i`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RefinedCorners {
    /// The frame it was found on.
    pub stamp: FrameStamp,
    pub corners: eidos_aruco::RefinedCorners,
}

/// Tag poses in the camera frame (`eidos:tag_poses`): each entry is the
/// tag's pose `camera_from_tag` (the tag's frame in the camera's optical
/// frame, `x` right, `y` down, `z` forward; translation in metres).
///
/// `covariances` is parallel to `poses.items` (empty entries when not
/// solved). Each covariance is 6 x 6 row-major (36 values) in the order
/// `[rx, ry, rz, tx, ty, tz]`, for the convention every Eidos pose
/// covariance uses: a **left perturbation expressed in the pose's target
/// frame**. For `camera_from_tag` that is the camera's optical frame:
/// `camera_from_tag' = exp([w, v]^) camera_from_tag`, with `w` the rotation
/// increment in radians and `v` the translation increment in metres, both
/// in the camera frame (`exp([w, v]^)` the SE(3) exponential, so the
/// translation moves by `w x t + v`). It is the honest default
/// (`covariance_best_with` with `PoseUncertainty::default()`, converted by
/// `left_perturbation_covariance`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TagPoses {
    /// The frame it was found on.
    pub stamp: FrameStamp,
    pub poses: eidos_aruco::TagPoses,
    pub covariances: Vec<Option<eidos_aruco::PoseCovarianceMatrix>>,
    /// Tag family / dictionary name (e.g. `"apriltag_36h11"`), propagated from
    /// [`Detections::family`].
    pub family: String,
    /// Corner pixel coordinates (`[x, y]` for corners 0..3) used to solve each
    /// pose, parallel to `poses.items`.
    pub corners: Vec<[[f32; 2]; 4]>,
    /// RMS reprojection error (pixels) of each pose, parallel to `poses.items`.
    pub reprojection_errors: Vec<f32>,
    /// IPPE pose ambiguity ratio (`[0.0, 1.0]`), parallel to `poses.items`.
    pub ambiguities: Vec<f32>,
    /// Per-tag detection decision margin in luma units, parallel to `poses.items`.
    pub decision_margins: Vec<f32>,
}

/// An encoded file's bytes (`eidos:bytes`), for the decoders.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Bytes {
    pub bytes: Vec<u8>,
}

/// A 256-entry lookup table (`eidos:lut`).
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
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrawPrimitives {
    pub primitives: Vec<eidos_draw::DrawPrimitive>,
}

impl_opaque_typed! {
    Mask => MASK_TYPE_KEY,
    Runs => RUNS_TYPE_KEY,
    Bytes => BYTES_TYPE_KEY,
    LookupTable => LUT_TYPE_KEY,
    DrawPrimitives => DRAW_PRIMITIVES_TYPE_KEY,
}

pub(crate) fn field(name: &str, value: HostValue) -> (String, HostValue) {
    (name.to_owned(), value)
}

pub(crate) const INT_TYPE: TypeExpr = TypeExpr::Scalar(Scalar::Int);
pub(crate) const FLOAT_TYPE: TypeExpr = TypeExpr::Scalar(Scalar::Float);
pub(crate) const BOOL_TYPE: TypeExpr = TypeExpr::Scalar(Scalar::Bool);
pub(crate) const STRING_TYPE: TypeExpr = TypeExpr::Scalar(Scalar::String);
pub(crate) const FLOAT_LIST_TYPE: TypeExpr = TypeExpr::List(&FLOAT_TYPE);
pub(crate) const INT_LIST_TYPE: TypeExpr = TypeExpr::List(&INT_TYPE);
pub(crate) const STRING_LIST_TYPE: TypeExpr = TypeExpr::List(&STRING_TYPE);
// The scalars a packed wire form writes as they are: a type expression names
// the width its bytes have, so a host's codec reads what the plugin wrote.
pub(crate) const U8_TYPE: TypeExpr = TypeExpr::Scalar(Scalar::U8);
pub(crate) const U32_TYPE: TypeExpr = TypeExpr::Scalar(Scalar::U32);
pub(crate) const I32_TYPE: TypeExpr = TypeExpr::Scalar(Scalar::I32);
pub(crate) const F32_TYPE: TypeExpr = TypeExpr::Scalar(Scalar::F32);
pub(crate) const USIZE_TYPE: TypeExpr = TypeExpr::Scalar(Scalar::USize);
pub(crate) const U16_TYPE: TypeExpr = TypeExpr::Scalar(Scalar::U16);
pub(crate) const U64_TYPE: TypeExpr = TypeExpr::Scalar(Scalar::U64);
pub(crate) const U32_LIST_TYPE: TypeExpr = TypeExpr::List(&U32_TYPE);
pub(crate) const F32_LIST_TYPE: TypeExpr = TypeExpr::List(&F32_TYPE);

macro_rules! field_def {
    ($name:expr, $ty:expr) => {
        ::daedalus_types::Field {
            name: $name,
            ty: $ty,
        }
    };
}
pub(crate) use field_def;

/// A [`FrameStamp`]'s first field in a stamped type's expression.
pub(crate) const STAMP_TIMESTAMP: daedalus_types::Field = field_def!("timestamp_ns", U64_TYPE);
/// A [`FrameStamp`]'s second field in a stamped type's expression.
pub(crate) const STAMP_SEQUENCE: daedalus_types::Field = field_def!("sequence", U64_TYPE);

const FLOAT_POINT_TYPE: TypeExpr =
    TypeExpr::Struct(&[field_def!("x", FLOAT_TYPE), field_def!("y", FLOAT_TYPE)]);

fn int_corners(quad: &ArucoQuad) -> HostValue {
    HostValue::List(
        quad.corners
            .iter()
            .map(|corner| {
                HostValue::Struct(vec![
                    field("x", HostValue::Int(i64::from(corner.x))),
                    field("y", HostValue::Int(i64::from(corner.y))),
                ])
            })
            .collect(),
    )
}

fn float_corners(corners: &[eidos_aruco::PointF; 4]) -> HostValue {
    HostValue::List(
        corners
            .iter()
            .map(|corner| {
                HostValue::Struct(vec![
                    field("x", HostValue::Float(f64::from(corner.x))),
                    field("y", HostValue::Float(f64::from(corner.y))),
                ])
            })
            .collect(),
    )
}

fn float_corner_list(corners: &eidos_aruco::RefinedCorners) -> HostValue {
    HostValue::List(
        corners
            .items
            .iter()
            .map(|quad| float_corners(&quad.corners))
            .collect(),
    )
}

fn detection_value(detection: &ArucoDetection2d) -> HostValue {
    detection_value_with(detection, "", 0.0)
}

fn detection_value_with(
    detection: &ArucoDetection2d,
    family: &str,
    decision_margin: f32,
) -> HostValue {
    HostValue::Struct(vec![
        field("id", HostValue::Int(i64::from(detection.id))),
        field("family", HostValue::Text(family.to_owned())),
        field("rotation", HostValue::Int(i64::from(detection.rotation))),
        field(
            "hamming_distance",
            HostValue::Int(i64::from(detection.hamming_distance)),
        ),
        field(
            "decision_margin",
            HostValue::Float(f64::from(decision_margin)),
        ),
        field("corners", int_corners(&detection.quad)),
    ])
}

impl Typed for Quads {
    const KEY: TypeKey = TypeKey::new(QUADS_TYPE_KEY);
    const EXPR: TypeExpr = crate::wire_forms::QUADS_EXPR;
}

impl Quads {
    pub fn to_host_value(&self) -> HostValue {
        self.stamp.host_struct([
            field("frame_width", HostValue::Int(i64::from(self.frame_width))),
            field("frame_height", HostValue::Int(i64::from(self.frame_height))),
            field(
                "quads",
                HostValue::List(self.quads.items.iter().map(int_corners).collect()),
            ),
            field("subpixel", float_corner_list(&self.subpixel)),
        ])
    }
}

impl Typed for Detections {
    const KEY: TypeKey = TypeKey::new(DETECTIONS_TYPE_KEY);
    const EXPR: TypeExpr = crate::wire_forms::DETECTIONS_EXPR;
}

impl Detections {
    pub fn to_host_value(&self) -> HostValue {
        self.stamp.host_struct([
            field("frame_width", HostValue::Int(i64::from(self.frame_width))),
            field("frame_height", HostValue::Int(i64::from(self.frame_height))),
            field("family", HostValue::Text(self.family.clone())),
            field(
                "detections",
                HostValue::List(
                    self.detections
                        .items
                        .iter()
                        .enumerate()
                        .map(|(i, det)| {
                            let margin = self.decision_margins.get(i).copied().unwrap_or(0.0);
                            detection_value_with(det, &self.family, margin)
                        })
                        .collect(),
                ),
            ),
            field("subpixel", float_corner_list(&self.subpixel)),
            field("refined", float_corner_list(&self.refined)),
        ])
    }
}

impl Typed for RejectedMarkers {
    const KEY: TypeKey = TypeKey::new(REJECTED_MARKERS_TYPE_KEY);
    const EXPR: TypeExpr = crate::wire_forms::REJECTED_MARKERS_EXPR;
}

impl RejectedMarkers {
    pub fn to_host_value(&self) -> HostValue {
        let items = HostValue::List(
            self.items
                .iter()
                .map(|rejected| {
                    HostValue::Struct(vec![
                        field("index", HostValue::Int(rejected.index as i64)),
                        field("reason", HostValue::Text(format!("{:?}", rejected.reason))),
                        field("detection", detection_value(&rejected.detection)),
                    ])
                })
                .collect(),
        );
        self.stamp.host_struct([field("items", items)])
    }
}

impl Typed for RefinedCorners {
    const KEY: TypeKey = TypeKey::new(REFINED_CORNERS_TYPE_KEY);
    const EXPR: TypeExpr = crate::wire_forms::REFINED_CORNERS_EXPR;
}

impl RefinedCorners {
    pub fn to_host_value(&self) -> HostValue {
        let items = HostValue::List(
            self.corners
                .items
                .iter()
                .map(|quad| {
                    HostValue::Struct(vec![
                        field("refined", HostValue::Bool(quad.refined)),
                        field(
                            "corners",
                            HostValue::List(
                                quad.corners
                                    .iter()
                                    .map(|corner| {
                                        HostValue::Struct(vec![
                                            field("x", HostValue::Float(f64::from(corner.x))),
                                            field("y", HostValue::Float(f64::from(corner.y))),
                                        ])
                                    })
                                    .collect(),
                            ),
                        ),
                    ])
                })
                .collect(),
        );
        self.stamp.host_struct([field("items", items)])
    }
}

/// Intrinsic ZYX (roll-X, pitch-Y, yaw-Z) Euler angles in radians from a unit
/// quaternion stored as `[x, y, z, w]`.
pub fn euler_from_quat_xyzw(q: [f32; 4]) -> [f64; 3] {
    let [x, y, z, w] = q.map(f64::from);
    let sinr_cosp = 2.0 * (w * x + y * z);
    let cosr_cosp = 1.0 - 2.0 * (x * x + y * y);
    let roll = sinr_cosp.atan2(cosr_cosp);
    let sinp = (2.0 * (w * y - z * x)).clamp(-1.0, 1.0);
    let pitch = sinp.asin();
    let siny_cosp = 2.0 * (w * z + x * y);
    let cosy_cosp = 1.0 - 2.0 * (y * y + z * z);
    let yaw = siny_cosp.atan2(cosy_cosp);
    [roll, pitch, yaw]
}

impl Typed for TagPoses {
    const KEY: TypeKey = TypeKey::new(TAG_POSES_TYPE_KEY);
    const EXPR: TypeExpr = crate::wire_forms::TAG_POSES_EXPR;
}

impl TagPoses {
    pub fn to_host_value(&self) -> HostValue {
        let floats = |values: &[f32]| {
            HostValue::List(
                values
                    .iter()
                    .map(|value| HostValue::Float(f64::from(*value)))
                    .collect(),
            )
        };
        let poses = HostValue::List(
            self.poses
                .items
                .iter()
                .enumerate()
                .map(|(index, pose)| {
                    let [roll, pitch, yaw] = euler_from_quat_xyzw(pose.rotation);
                    let corners_val = match self.corners.get(index) {
                        Some(cs) => HostValue::List(
                            cs.iter()
                                .map(|c| {
                                    HostValue::Struct(vec![
                                        field("x", HostValue::Float(f64::from(c[0]))),
                                        field("y", HostValue::Float(f64::from(c[1]))),
                                    ])
                                })
                                .collect(),
                        ),
                        None => HostValue::List(Vec::new()),
                    };
                    let pose_3d = HostValue::Struct(vec![
                        field(
                            "translation",
                            HostValue::Struct(vec![
                                field("x", HostValue::Float(f64::from(pose.translation[0]))),
                                field("y", HostValue::Float(f64::from(pose.translation[1]))),
                                field("z", HostValue::Float(f64::from(pose.translation[2]))),
                            ]),
                        ),
                        field(
                            "quaternion",
                            HostValue::Struct(vec![
                                field("w", HostValue::Float(f64::from(pose.rotation[3]))),
                                field("x", HostValue::Float(f64::from(pose.rotation[0]))),
                                field("y", HostValue::Float(f64::from(pose.rotation[1]))),
                                field("z", HostValue::Float(f64::from(pose.rotation[2]))),
                            ]),
                        ),
                        field(
                            "euler_rad",
                            HostValue::Struct(vec![
                                field("roll", HostValue::Float(roll)),
                                field("pitch", HostValue::Float(pitch)),
                                field("yaw", HostValue::Float(yaw)),
                            ]),
                        ),
                        field(
                            "euler_deg",
                            HostValue::Struct(vec![
                                field("roll", HostValue::Float(roll.to_degrees())),
                                field("pitch", HostValue::Float(pitch.to_degrees())),
                                field("yaw", HostValue::Float(yaw.to_degrees())),
                            ]),
                        ),
                    ]);
                    let reproj = self.reprojection_errors.get(index).copied().unwrap_or(0.0);
                    let ambig = self.ambiguities.get(index).copied().unwrap_or(0.0);
                    let margin = self.decision_margins.get(index).copied().unwrap_or(0.0);
                    HostValue::Struct(vec![
                        field("id", HostValue::Int(i64::from(pose.id))),
                        field("family", HostValue::Text(self.family.clone())),
                        field("corners", corners_val),
                        field("translation", floats(&pose.translation)),
                        field("rotation", floats(&pose.rotation)),
                        field("pose_3d", pose_3d),
                        field("reprojection_error", HostValue::Float(f64::from(reproj))),
                        field("ambiguity", HostValue::Float(f64::from(ambig))),
                        field("decision_margin", HostValue::Float(f64::from(margin))),
                        field(
                            "covariance",
                            covariance_value(self.covariances.get(index).and_then(Option::as_ref)),
                        ),
                    ])
                })
                .collect(),
        );
        self.stamp.host_struct([field("poses", poses)])
    }
}

/// Inspection value of a [`Mask`]: its placement and foreground pixel
/// count, never the pixels.
pub fn mask_inspection(mask: &Mask) -> HostValue {
    let mut foreground = 0u64;
    if let Ok(rows) = mask.mask.as_frame().visible_rows(0) {
        for index in 0..rows.len() {
            if let Some(row) = rows.row(index) {
                foreground += row.data().iter().filter(|value| **value != 0).count() as u64;
            }
        }
    }
    let mut fields = mask.placement.fields().to_vec();
    fields.push(field(
        "foreground_pixels",
        HostValue::Int(foreground as i64),
    ));
    HostValue::Struct(fields)
}

/// Inspection value of [`Runs`]: their placement and run count.
pub fn runs_inspection(runs: &Runs) -> HostValue {
    let mut fields = runs.placement.fields().to_vec();
    fields.push(field(
        "run_count",
        HostValue::Int(runs.runs.runs().len() as i64),
    ));
    HostValue::Struct(fields)
}

/// Every detection's full pose solution (`eidos:tag_pose_solutions`): both
/// IPPE poses in the camera frame, their reprojection errors and the
/// ambiguity.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TagPoseSolutions {
    /// The frame it was found on.
    pub stamp: FrameStamp,
    pub solutions: eidos_aruco::TagPoseSolutions,
    /// Each solution's covariance of its better pose
    /// (`covariance_best_with`), parallel to `solutions.items`. Convention as
    /// [`TagPoses`]: `camera_from_tag`, left perturbation in the camera frame,
    /// 6 x 6 row-major.
    pub covariances: Vec<Option<eidos_aruco::PoseCovarianceMatrix>>,
    /// Each solution's covariance of the other IPPE pose (single branch), in
    /// the same convention; empty when there is no alternative.
    pub alternative_covariances: Vec<Option<eidos_aruco::PoseCovarianceMatrix>>,
}

/// A position, in the frame's length unit.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize, WireForm,
)]
#[serde(default)]
pub struct Vector3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

/// A rotation as a unit quaternion (normalized on use).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize, WireForm)]
#[serde(default)]
pub struct UnitQuaternion {
    pub w: f64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Default for UnitQuaternion {
    /// The identity.
    fn default() -> Self {
        Self {
            w: 1.0,
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
    }
}

/// A rigid transform `a_from_b`: a point `p` of frame `b` is
/// `rotation * p + translation` in frame `a`.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize, WireForm,
)]
#[serde(default)]
pub struct Pose3 {
    pub translation: Vector3,
    pub rotation: UnitQuaternion,
}

impl Pose3 {
    pub fn to_se3(&self) -> eidos_calibration::Se3Transform {
        let q = self.rotation;
        eidos_calibration::Se3Transform {
            rotation: eidos_calibration::rotation_matrix_from_quaternion(
                eidos_calibration::Quaternion {
                    w: q.w,
                    x: q.x,
                    y: q.y,
                    z: q.z,
                },
            ),
            translation: eidos_calibration::Translation3 {
                x: self.translation.x,
                y: self.translation.y,
                z: self.translation.z,
            },
        }
    }

    pub fn from_se3(pose: &eidos_calibration::Se3Transform) -> Self {
        let q = eidos_calibration::se3_quaternion(pose);
        let t = pose.translation;
        Self {
            translation: Vector3 {
                x: t.x,
                y: t.y,
                z: t.z,
            },
            rotation: UnitQuaternion {
                w: q.w,
                x: q.x,
                y: q.y,
                z: q.z,
            },
        }
    }
}

/// How the calibration's own uncertainty is known (`uncertainty.kind`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UncertaintyKind {
    /// The sigmas of an estimated calibration (the library's defaults). The
    /// default when no uncertainty is given.
    #[default]
    Estimated,
    /// The calibration is exact.
    Known,
    /// The calibration was solved from views: its sigmas or covariance (when
    /// given), else a conservative mapping of `rms_px` and `views`.
    Solved,
}

/// Most distortion coefficients a calibration's uncertainty can carry (the
/// pinhole model's five).
pub const MAX_DISTORTION_SIGMAS: usize = 5;

/// The calibration's uncertainty (`eidos:camera_calibration`'s
/// `uncertainty`): see [`CameraCalibration::uncertainty`]. The sigmas and the
/// covariance follow the calibration's own distortion order (see
/// [`eidos_calibration::distortion_order`]): pinhole `k1`, `k2`, `p1`, `p2`,
/// `k3`; fisheye `k1` to `k4`. The covariance is `4 + n` square, row-major,
/// in the order `fx`, `fy`, `cx`, `cy`, then the distortion coefficients.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraUncertainty {
    pub kind: UncertaintyKind,
    /// The fit's RMS reprojection error, pixels.
    pub rms_px: f64,
    /// The number of views the calibration was solved from.
    pub views: u32,
    pub sigma_fx: f64,
    pub sigma_fy: f64,
    pub sigma_cx: f64,
    pub sigma_cy: f64,
    /// The distortion sigmas; the first `distortion_count` are used.
    pub sigma_distortion: [f64; MAX_DISTORTION_SIGMAS],
    pub distortion_count: u8,
    /// The covariance, `(4 + distortion_count)` square, row-major; the first
    /// `covariance_count` entries are used (0 when not given).
    pub covariance: [f64; (4 + MAX_DISTORTION_SIGMAS) * (4 + MAX_DISTORTION_SIGMAS)],
    pub covariance_count: u8,
}

impl Default for CameraUncertainty {
    fn default() -> Self {
        Self {
            kind: UncertaintyKind::Estimated,
            rms_px: 0.0,
            views: 0,
            sigma_fx: 0.0,
            sigma_fy: 0.0,
            sigma_cx: 0.0,
            sigma_cy: 0.0,
            sigma_distortion: [0.0; MAX_DISTORTION_SIGMAS],
            distortion_count: 0,
            covariance: [0.0; (4 + MAX_DISTORTION_SIGMAS) * (4 + MAX_DISTORTION_SIGMAS)],
            covariance_count: 0,
        }
    }
}

/// The wire form of [`CameraUncertainty`]: lists, and the covariance as an
/// array or as a JSON string of the array.
#[derive(serde::Serialize, serde::Deserialize, Default)]
#[serde(default)]
struct CameraUncertaintyWire {
    kind: UncertaintyKind,
    rms_px: f64,
    views: u32,
    sigma: CameraSigmaWire,
    #[serde(deserialize_with = "list_or_json_string")]
    covariance: Vec<f64>,
}

#[derive(serde::Serialize, serde::Deserialize, Default)]
#[serde(default)]
struct CameraSigmaWire {
    fx: f64,
    fy: f64,
    cx: f64,
    cy: f64,
    distortion: Vec<f64>,
}

/// A list of numbers, or a JSON string holding one (the consumer's flat
/// context fields pass the covariance that way).
fn list_or_json_string<'de, D>(deserializer: D) -> Result<Vec<f64>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::de::Error;
    #[derive(serde::Deserialize)]
    #[serde(untagged)]
    enum ListOrString {
        List(Vec<f64>),
        Text(String),
    }
    let value: ListOrString = serde::Deserialize::deserialize(deserializer)?;
    match value {
        ListOrString::List(values) => Ok(values),
        ListOrString::Text(text) => {
            // A JSON array of numbers, `[1.0, 2.0]`, possibly empty.
            let inner = text.trim().trim_start_matches('[').trim_end_matches(']');
            inner
                .split(',')
                .map(str::trim)
                .filter(|item| !item.is_empty())
                .map(|item| item.parse::<f64>().map_err(D::Error::custom))
                .collect()
        }
    }
}

impl TryFrom<CameraUncertaintyWire> for CameraUncertainty {
    type Error = String;

    fn try_from(wire: CameraUncertaintyWire) -> Result<Self, String> {
        let distortion = &wire.sigma.distortion;
        if distortion.len() > MAX_DISTORTION_SIGMAS {
            return Err(format!(
                "uncertainty.sigma.distortion has {} entries, at most {MAX_DISTORTION_SIGMAS}",
                distortion.len()
            ));
        }
        let mut sigma_distortion = [0.0; MAX_DISTORTION_SIGMAS];
        sigma_distortion[..distortion.len()].copy_from_slice(distortion);
        let n = 4 + distortion.len();
        if !wire.covariance.is_empty() && wire.covariance.len() != n * n {
            return Err(format!(
                "uncertainty.covariance has {} entries, expected {} ({n} x {n})",
                wire.covariance.len(),
                n * n
            ));
        }
        let mut covariance = [0.0; (4 + MAX_DISTORTION_SIGMAS) * (4 + MAX_DISTORTION_SIGMAS)];
        covariance[..wire.covariance.len()].copy_from_slice(&wire.covariance);
        Ok(Self {
            kind: wire.kind,
            rms_px: wire.rms_px,
            views: wire.views,
            sigma_fx: wire.sigma.fx,
            sigma_fy: wire.sigma.fy,
            sigma_cx: wire.sigma.cx,
            sigma_cy: wire.sigma.cy,
            sigma_distortion,
            distortion_count: distortion.len() as u8,
            covariance,
            covariance_count: wire.covariance.len() as u8,
        })
    }
}

impl From<CameraUncertainty> for CameraUncertaintyWire {
    fn from(value: CameraUncertainty) -> Self {
        let n = 4 + value.distortion_count as usize;
        Self {
            kind: value.kind,
            rms_px: value.rms_px,
            views: value.views,
            sigma: CameraSigmaWire {
                fx: value.sigma_fx,
                fy: value.sigma_fy,
                cx: value.sigma_cx,
                cy: value.sigma_cy,
                distortion: value.sigma_distortion[..value.distortion_count as usize].to_vec(),
            },
            covariance: value.covariance[..if value.covariance_count == 0 {
                0
            } else {
                n * n
            }]
                .to_vec(),
        }
    }
}

impl serde::Serialize for CameraUncertainty {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        CameraUncertaintyWire::from(*self).serialize(serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CameraUncertainty {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::Error;
        let wire = CameraUncertaintyWire::deserialize(deserializer)?;
        Self::try_from(wire).map_err(D::Error::custom)
    }
}

impl CameraUncertainty {
    /// The intrinsics' uncertainty this gives the pose covariances, for a
    /// calibration of `lens`: `None` for `estimated` (the library's defaults),
    /// `known` for exact, and for `solved` the sigmas or covariance (the fit's
    /// own, in its distortion order), else, with neither, the estimated
    /// defaults scaled by `max(1, rms_px / 0.5) * max(1, sqrt(250 / views))`
    /// (a fit from few views or with a large residual is looser; the factor
    /// is 1 for the 250-view, 0.5 px fit the defaults were measured on, and it
    /// is never below 1, so a solved calibration is never tighter than the
    /// estimated defaults). Errors when the distortion list does not match
    /// the lens.
    pub fn intrinsics(
        &self,
        lens: eidos_calibration::LensModel,
        calibration: &eidos_calibration::CameraCalibration,
    ) -> Result<Option<eidos_calibration::IntrinsicsSigma>, String> {
        use eidos_calibration::IntrinsicsSigma;
        let expected = eidos_calibration::distortion_order(lens).len();
        match self.kind {
            UncertaintyKind::Estimated => Ok(None),
            UncertaintyKind::Known => Ok(Some(IntrinsicsSigma::known())),
            UncertaintyKind::Solved => {
                let given = self.distortion_count as usize;
                let has_sigma = self.sigma_fx > 0.0
                    || self.sigma_fy > 0.0
                    || self.sigma_cx > 0.0
                    || self.sigma_cy > 0.0
                    || self.sigma_distortion[..given].iter().any(|&v| v > 0.0);
                if self.covariance_count == 0 && !has_sigma {
                    // rms and views only.
                    let views = f64::from(self.views.max(1));
                    let factor = (self.rms_px / 0.5).max(1.0) * (250.0 / views).sqrt().max(1.0);
                    let base = IntrinsicsSigma::estimated(calibration);
                    let distortion: Vec<f64> = base.distortion.iter().map(|v| v * factor).collect();
                    let mut sigma = IntrinsicsSigma {
                        fx: base.fx * factor,
                        fy: base.fy * factor,
                        cx: base.cx * factor,
                        cy: base.cy * factor,
                        distortion: [0.0; 8],
                        covariance: None,
                    };
                    sigma.distortion.copy_from_slice(&distortion);
                    return Ok(Some(sigma));
                }
                if given != expected {
                    return Err(format!(
                        "uncertainty.sigma.distortion has {given} entries; this lens's calibration has {expected}"
                    ));
                }
                let n = 4 + given;
                let covariance = (self.covariance_count != 0).then(|| &self.covariance[..n * n]);
                IntrinsicsSigma::from_fit(
                    lens,
                    self.sigma_fx,
                    self.sigma_fy,
                    self.sigma_cx,
                    self.sigma_cy,
                    &self.sigma_distortion[..given],
                    covariance,
                )
                .map(Some)
                .ok_or_else(|| "uncertainty covariance does not match the calibration".to_owned())
            }
        }
    }
}

/// A camera (`eidos:camera_calibration`): lens model, intrinsics,
/// distortion and the image size they are for. The pose nodes read it on
/// their `camera` input, from a host input or a graph constant
/// (`{"lens": "fisheye", "fx": 430.0, "fy": 431.0, "cx": 641.5, "cy":
/// 398.25, "k1": -0.035, ..., "width": 1280, "height": 800}`; omitted
/// fields are 0, the lens `pinhole`).
///
/// - `fx`, `fy`, `cx`, `cy`, `skew`: pixels; `fx` or `fy` 0 (the default)
///   is uncalibrated.
/// - `pinhole`: Brown-Conrady, `k1`, `k2`, `k3` over `k4`, `k5`, `k6`,
///   tangential `p1`, `p2` (OpenCV's 8 coefficients).
/// - `fisheye`: equidistant, `k1` to `k4` (`cv::fisheye`).
/// - `unknown`: a lens the host does not know. Such a camera is not
///   calibrated, even with `fx` and `fy` set (see [`Self::is_calibrated`]):
///   the solvers treat it as uncalibrated and solve nothing, and
///   `mapping.live_map`'s `auto` self-calibration takes no hint from it and
///   chooses the lens from the views. The intrinsics are not applied with a
///   guessed model.
/// - `width`, `height`: the image size the intrinsics are for; frames of
///   another size are not solved (status `image_size_mismatch`). 0 accepts
///   any size.
/// - `prior`: for an uncalibrated camera (`fx` or `fy` 0), the camera
///   `mapping.live_map`'s self-calibration starts from and is pulled toward
///   (see [`CameraPrior`]). A calibrated camera ignores it.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct CameraCalibration {
    pub lens: crate::aruco::Lens,
    pub fx: f64,
    pub fy: f64,
    pub cx: f64,
    pub cy: f64,
    pub skew: f64,
    pub k1: f64,
    pub k2: f64,
    pub k3: f64,
    pub k4: f64,
    pub k5: f64,
    pub k6: f64,
    pub p1: f64,
    pub p2: f64,
    pub width: u32,
    pub height: u32,
    /// The calibration's own uncertainty (see [`CameraUncertainty`]); `None`
    /// is an estimated calibration.
    pub uncertainty: Option<CameraUncertainty>,
    /// The self-calibration's prior (see [`CameraPrior`]); `None` is no prior.
    pub prior: Option<CameraPrior>,
}

/// A prior camera for an uncalibrated `eidos:camera_calibration`, the
/// self-calibration's starting point and its pull (`prior` on the input). It
/// is a camera of the same make and lens, not necessarily this unit: its
/// sigmas say how far this unit may be from it. JSON:
/// `{"fx": 566.5, "fy": 565.4, "cx": 627.3, "cy": 351.8, "k1": -0.0156,
/// "k2": 0.0281, "k3": -0.0134, "k4": 0.0015, "width": 1280, "height":
/// 800, "sigma": 0.05, "sigma_principal": 0.02, "sigma_distortion": 0.05}`.
///
/// - `fx`, `fy`, `cx`, `cy`, `k1` to `k4`, `p1`, `p2`: the prior's intrinsics
///   and lens coefficients, at the image size `width` x `height` (0: the
///   frame's own size, so no scaling). They use the camera's `lens`
///   (`pinhole`: `k1`, `k2`, `k3`, `p1`, `p2`; `fisheye`: `k1` to `k4`).
/// - `sigma`: 1-sigma of `fx` and `fy`, relative (default 0.05).
/// - `sigma_principal`: 1-sigma of `cx` and `cy`, as a fraction of the
///   image size (default 0.02: 2% of the width for `cx`, of the height for
///   `cy`).
/// - `sigma_distortion`: 1-sigma of each lens coefficient, absolute (default
///   0.05).
///
/// The prior is scaled to the frame size (`fx` and `cx` with the width, `fy`
/// and `cy` with the height). With `fx` or `fy` 0 it is no prior.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct CameraPrior {
    pub fx: f64,
    pub fy: f64,
    pub cx: f64,
    pub cy: f64,
    pub k1: f64,
    pub k2: f64,
    pub k3: f64,
    pub k4: f64,
    pub p1: f64,
    pub p2: f64,
    pub width: u32,
    pub height: u32,
    pub sigma: f64,
    pub sigma_principal: f64,
    pub sigma_distortion: f64,
}

impl Default for CameraPrior {
    fn default() -> Self {
        Self {
            fx: 0.0,
            fy: 0.0,
            cx: 0.0,
            cy: 0.0,
            k1: 0.0,
            k2: 0.0,
            k3: 0.0,
            k4: 0.0,
            p1: 0.0,
            p2: 0.0,
            width: 0,
            height: 0,
            sigma: 0.05,
            sigma_principal: 0.02,
            sigma_distortion: 0.05,
        }
    }
}

impl CameraPrior {
    /// The calibration crate's prior for a `lens` camera at a `width` x
    /// `height` frame (see the type's docs). `Err` names what is wrong: a
    /// prior without focal lengths, or a sigma that is not positive.
    pub fn to_calibration_prior(
        &self,
        lens: eidos_calibration::LensModel,
        width: u32,
        height: u32,
    ) -> Result<eidos_calibration::CameraPrior, String> {
        if !(self.fx > 0.0 && self.fy > 0.0) {
            return Err("prior needs fx and fy above 0".to_owned());
        }
        let size = |given: u32, frame: u32| if given == 0 { frame } else { given };
        let (pw, ph) = (size(self.width, width), size(self.height, height));
        let prior = eidos_calibration::CameraPrior {
            calibration: eidos_calibration::CameraCalibration {
                intrinsics: eidos_calibration::CameraIntrinsics {
                    fx: self.fx,
                    fy: self.fy,
                    cx: self.cx,
                    cy: self.cy,
                    skew: 0.0,
                },
                distortion: eidos_calibration::DistortionCoefficients {
                    k1: self.k1,
                    k2: self.k2,
                    k3: self.k3,
                    k4: self.k4,
                    p1: self.p1,
                    p2: self.p2,
                    ..Default::default()
                },
                undistort_iters: 5,
                lens_model: lens,
            },
            focal_sigma: self.sigma,
            principal_sigma: [
                self.sigma_principal * f64::from(pw),
                self.sigma_principal * f64::from(ph),
            ],
            distortion_sigma: self.sigma_distortion,
        };
        if !prior.is_valid() {
            return Err(
                "prior sigmas must be positive (sigma, sigma_principal, sigma_distortion)"
                    .to_owned(),
            );
        }
        Ok(prior.resized(
            (f64::from(pw), f64::from(ph)),
            (f64::from(width), f64::from(height)),
        ))
    }
}

impl CameraCalibration {
    /// The calibration the solvers read.
    /// Whether the calibration is usable: the focal lengths are positive and
    /// finite, with a finite centre and distortion (the calibration crate's
    /// `Calibrated` status), and the lens is known (not `unknown`). An
    /// uncalibrated camera (`fx` or `fy` 0, the default, or an unknown lens)
    /// is absent to the nodes that self-calibrate or need one.
    pub fn is_calibrated(&self) -> bool {
        self.lens != crate::aruco::Lens::Unknown
            && self.calibration().status() == eidos_calibration::CalibrationStatus::Calibrated
    }

    pub fn calibration(&self) -> eidos_calibration::CameraCalibration {
        eidos_calibration::CameraCalibration {
            intrinsics: eidos_calibration::CameraIntrinsics {
                fx: self.fx,
                fy: self.fy,
                cx: self.cx,
                cy: self.cy,
                skew: self.skew,
            },
            distortion: eidos_calibration::DistortionCoefficients {
                k1: self.k1,
                k2: self.k2,
                k3: self.k3,
                k4: self.k4,
                k5: self.k5,
                k6: self.k6,
                p1: self.p1,
                p2: self.p2,
            },
            undistort_iters: 5,
            lens_model: self.lens.lens_model(),
        }
    }

    /// From a solver calibration and its image size (0 for any).
    pub fn from_calibration(
        calibration: &eidos_calibration::CameraCalibration,
        width: u32,
        height: u32,
    ) -> Self {
        let k = calibration.intrinsics;
        let d = calibration.distortion;
        Self {
            uncertainty: None,
            lens: match calibration.lens_model {
                eidos_calibration::LensModel::Pinhole => crate::aruco::Lens::Pinhole,
                eidos_calibration::LensModel::Fisheye => crate::aruco::Lens::Fisheye,
            },
            fx: k.fx,
            fy: k.fy,
            cx: k.cx,
            cy: k.cy,
            skew: k.skew,
            k1: d.k1,
            k2: d.k2,
            k3: d.k3,
            k4: d.k4,
            k5: d.k5,
            k6: d.k6,
            p1: d.p1,
            p2: d.p2,
            width,
            height,
            prior: None,
        }
    }

    /// The status of solving a `frame_width` x `frame_height` frame with
    /// this camera: `ImageSizeMismatch` when the camera names another size,
    /// else [`eidos_calibration::CameraCalibration::status`].
    pub fn status_for(
        &self,
        frame_width: u32,
        frame_height: u32,
    ) -> eidos_calibration::CalibrationStatus {
        let sized = self.width != 0 || self.height != 0;
        if sized && (self.width != frame_width || self.height != frame_height) {
            eidos_calibration::CalibrationStatus::ImageSizeMismatch
        } else {
            self.calibration().status()
        }
    }
}

/// The camera's pose on its rig (`eidos:camera_extrinsics`): the camera's
/// optical frame (`x` right, `y` down, `z` forward) in a rig frame the
/// caller defines. With it, `aruco.multi_tag_pose` also reports the rig in
/// the reference frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct CameraExtrinsics {
    pub rig_from_camera: Pose3,
}

impl CameraExtrinsics {
    /// The solver's extrinsics.
    pub fn extrinsics(&self) -> eidos_calibration::CameraExtrinsics {
        eidos_calibration::CameraExtrinsics::new(self.rig_from_camera.to_se3())
    }
}

/// One known tag: its id, edge length (in the reference frame's unit) and
/// `reference_from_tag` (tag frame: origin at the marker centre, `x` right
/// and `y` down the marker's face, `z` into the marker).
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct KnownTagValue {
    pub id: u32,
    pub side: f64,
    pub reference_from_tag: Pose3,
    /// The placement covariance, 36 values row-major, the 6x6 left
    /// perturbation of `reference_from_tag` in the reference frame
    /// ([`eidos_calibration::KnownTag::placement`]). `None` (or absent): the
    /// tag is exact. A list of any other length is a loud default of 1 m and
    /// 90 degrees (an unknown covariance).
    pub placement_covariance: Option<Vec<f64>>,
    /// Shorthand for the placement covariance of a 1 sigma error about the
    /// tag's own centre and in its axes: the translation's 1 sigma, metres
    /// ([`eidos_calibration::placement_sigma_covariance`]). Used when
    /// `placement_covariance` is absent.
    pub placement_sigma_m: Option<f64>,
    /// The rotation's 1 sigma, radians, about the tag's centre, with
    /// `placement_sigma_m`.
    pub placement_sigma_rad: Option<f64>,
}

impl KnownTagValue {
    /// The tag's placement covariance as the solver takes it, for the tag at
    /// `reference_from_tag` (the shorthand's adjoint needs the pose).
    pub fn placement(
        &self,
        reference_from_tag: eidos_calibration::Se3Transform,
    ) -> Option<[[f64; 6]; 6]> {
        match &self.placement_covariance {
            Some(values) if values.len() == 36 => {
                let mut covariance = [[0.0; 6]; 6];
                for (row, chunk) in covariance.iter_mut().zip(values.as_chunks::<6>().0) {
                    row.copy_from_slice(chunk);
                }
                Some(covariance)
            }
            Some(_) => Some(eidos_calibration::placement_sigma_covariance(
                reference_from_tag,
                1.0,
                90f64.to_radians(),
            )),
            None if self.placement_sigma_m.is_some() || self.placement_sigma_rad.is_some() => {
                Some(eidos_calibration::placement_sigma_covariance(
                    reference_from_tag,
                    self.placement_sigma_m.unwrap_or(0.0),
                    self.placement_sigma_rad.unwrap_or(0.0),
                ))
            }
            None => None,
        }
    }
}

/// The known tag poses (`eidos:known_tag_poses`), the graph-side form of
/// [`eidos_calibration::KnownTagPoses`]: a list of `{id, side,
/// reference_from_tag: {translation: {x, y, z}, rotation: {w, x, y, z}}}`.
/// A graph constant of that list deserializes into it.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct KnownTagPoses {
    pub tags: Vec<KnownTagValue>,
}

impl KnownTagPoses {
    /// The typed known tags the solver reads.
    pub fn to_known_tags(&self) -> eidos_calibration::KnownTagPoses {
        eidos_calibration::KnownTagPoses::new(
            self.tags
                .iter()
                .map(|tag| {
                    let reference_from_tag = tag.reference_from_tag.to_se3();
                    eidos_calibration::KnownTag {
                        id: tag.id,
                        side: tag.side,
                        reference_from_tag,
                        placement: tag.placement(reference_from_tag),
                    }
                })
                .collect(),
        )
    }

    /// From the typed known tags.
    pub fn from_known_tags(known: &eidos_calibration::KnownTagPoses) -> Self {
        Self {
            tags: known
                .tags
                .iter()
                .map(|tag| KnownTagValue {
                    id: tag.id,
                    side: tag.side,
                    reference_from_tag: Pose3::from_se3(&tag.reference_from_tag),
                    placement_covariance: tag
                        .placement
                        .map(|covariance| covariance.iter().flatten().copied().collect()),
                    placement_sigma_m: None,
                    placement_sigma_rad: None,
                })
                .collect(),
        }
    }
}

/// The camera (and rig) pose in the reference frame of the known tags
/// (`eidos:multi_tag_pose`); `pose.reference_from_camera` is the camera's
/// optical frame in the reference frame, translation in metres.
///
/// `covariance` is for `reference_from_camera`, in the same convention as
/// [`TagPoses`]: 6 x 6 row-major in the order `[rx, ry, rz, tx, ty, tz]`, the
/// left perturbation `reference_from_camera' = exp([w, v]^)
/// reference_from_camera` with `w` (radians) and `v` (metres) in the
/// **reference frame**. It is the honest default (`multi_tag_covariance_with`
/// with `PoseUncertainty::default()`, mapped to `reference_from_camera` and
/// then converted to this convention). Empty (`None`) when the pose is not
/// valid, but for an ambiguous one (`pose.mirror` `ambiguous`), whose
/// covariance is the mixture of both candidates.
///
/// `pose.mirror`, `pose.mirror_ratio` and `pose.alternative` are the
/// coplanar mirror check (`eidos_calibration::MirrorStatus`): an
/// `ambiguous` pose is not valid, a `disambiguated` one was chosen by the up
/// prior, and the alternative is the other minimum whenever there was one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MultiTagPose {
    /// The frame it was found on.
    pub stamp: FrameStamp,
    pub pose: eidos_calibration::MultiTagPose,
    pub covariance: Option<eidos_aruco::PoseCovarianceMatrix>,
    /// Which corners the pose was solved from: `refined` or `connected` for
    /// a refined solve; `subpixel` or `integer` mean no refined corners
    /// reached the node (see [`Detections::best_corners`]).
    pub corners: CornerSource,
}

const VEC3_TYPE: TypeExpr = TypeExpr::Struct(&[
    field_def!("x", FLOAT_TYPE),
    field_def!("y", FLOAT_TYPE),
    field_def!("z", FLOAT_TYPE),
]);
const QUAT_TYPE: TypeExpr = TypeExpr::Struct(&[
    field_def!("w", FLOAT_TYPE),
    field_def!("x", FLOAT_TYPE),
    field_def!("y", FLOAT_TYPE),
    field_def!("z", FLOAT_TYPE),
]);

/// `{translation: {x, y, z}, rotation: {w, x, y, z}}`.
pub(crate) const POSE_TYPE: TypeExpr = TypeExpr::Struct(&[
    field_def!("translation", VEC3_TYPE),
    field_def!("rotation", QUAT_TYPE),
]);

pub(crate) fn pose3_value(pose: &Pose3) -> HostValue {
    let t = pose.translation;
    let q = pose.rotation;
    HostValue::Struct(vec![
        field(
            "translation",
            HostValue::Struct(vec![
                field("x", HostValue::Float(t.x)),
                field("y", HostValue::Float(t.y)),
                field("z", HostValue::Float(t.z)),
            ]),
        ),
        field(
            "rotation",
            HostValue::Struct(vec![
                field("w", HostValue::Float(q.w)),
                field("x", HostValue::Float(q.x)),
                field("y", HostValue::Float(q.y)),
                field("z", HostValue::Float(q.z)),
            ]),
        ),
    ])
}

fn pose_value(pose: &eidos_calibration::Se3Transform) -> HostValue {
    pose3_value(&Pose3::from_se3(pose))
}

fn status_value(status: eidos_calibration::CalibrationStatus) -> HostValue {
    HostValue::Text(status.name().to_owned())
}

/// The type of a [`CameraPrior`] (`prior`, and `eidos:camera_prior`): its
/// wire form's bytes, the sizes as the `u32`s they are.
pub(crate) const CAMERA_PRIOR_TYPE: TypeExpr = TypeExpr::Struct(&[
    field_def!("fx", FLOAT_TYPE),
    field_def!("fy", FLOAT_TYPE),
    field_def!("cx", FLOAT_TYPE),
    field_def!("cy", FLOAT_TYPE),
    field_def!("k1", FLOAT_TYPE),
    field_def!("k2", FLOAT_TYPE),
    field_def!("k3", FLOAT_TYPE),
    field_def!("k4", FLOAT_TYPE),
    field_def!("p1", FLOAT_TYPE),
    field_def!("p2", FLOAT_TYPE),
    field_def!("width", U32_TYPE),
    field_def!("height", U32_TYPE),
    field_def!("sigma", FLOAT_TYPE),
    field_def!("sigma_principal", FLOAT_TYPE),
    field_def!("sigma_distortion", FLOAT_TYPE),
]);

impl Typed for CameraCalibration {
    const KEY: TypeKey = TypeKey::new(CAMERA_CALIBRATION_TYPE_KEY);
    const EXPR: TypeExpr = crate::wire_forms::CAMERA_CALIBRATION_EXPR;
}

/// The prior as a value; an absent one has no focal lengths (the defaults
/// of [`CameraPrior`] for the sigmas).
pub(crate) fn prior_value(prior: Option<CameraPrior>) -> HostValue {
    let p = prior.unwrap_or_default();
    HostValue::Struct(vec![
        field("fx", HostValue::Float(p.fx)),
        field("fy", HostValue::Float(p.fy)),
        field("cx", HostValue::Float(p.cx)),
        field("cy", HostValue::Float(p.cy)),
        field("k1", HostValue::Float(p.k1)),
        field("k2", HostValue::Float(p.k2)),
        field("k3", HostValue::Float(p.k3)),
        field("k4", HostValue::Float(p.k4)),
        field("p1", HostValue::Float(p.p1)),
        field("p2", HostValue::Float(p.p2)),
        field("width", HostValue::Int(i64::from(p.width))),
        field("height", HostValue::Int(i64::from(p.height))),
        field("sigma", HostValue::Float(p.sigma)),
        field("sigma_principal", HostValue::Float(p.sigma_principal)),
        field("sigma_distortion", HostValue::Float(p.sigma_distortion)),
    ])
}

/// The uncertainty as a value; an absent one is estimated, with no sigmas.
fn uncertainty_value(uncertainty: Option<CameraUncertainty>) -> HostValue {
    let u = uncertainty.unwrap_or_default();
    let distortion: Vec<HostValue> = u.sigma_distortion[..u.distortion_count as usize]
        .iter()
        .map(|&v| HostValue::Float(v))
        .collect();
    let n = 4 + u.distortion_count as usize;
    let covariance: Vec<HostValue> = if u.covariance_count == 0 {
        Vec::new()
    } else {
        u.covariance[..n * n]
            .iter()
            .map(|&v| HostValue::Float(v))
            .collect()
    };
    let kind = match u.kind {
        UncertaintyKind::Estimated => "estimated",
        UncertaintyKind::Known => "known",
        UncertaintyKind::Solved => "solved",
    };
    HostValue::Struct(vec![
        field("kind", HostValue::Text(kind.to_owned())),
        field("rms_px", HostValue::Float(u.rms_px)),
        field("views", HostValue::Int(i64::from(u.views))),
        field(
            "sigma",
            HostValue::Struct(vec![
                field("fx", HostValue::Float(u.sigma_fx)),
                field("fy", HostValue::Float(u.sigma_fy)),
                field("cx", HostValue::Float(u.sigma_cx)),
                field("cy", HostValue::Float(u.sigma_cy)),
                field("distortion", HostValue::List(distortion)),
            ]),
        ),
        field("covariance", HostValue::List(covariance)),
    ])
}

impl CameraCalibration {
    pub fn to_host_value(&self) -> HostValue {
        let float_fields = [
            ("fx", self.fx),
            ("fy", self.fy),
            ("cx", self.cx),
            ("cy", self.cy),
            ("skew", self.skew),
            ("k1", self.k1),
            ("k2", self.k2),
            ("k3", self.k3),
            ("k4", self.k4),
            ("k5", self.k5),
            ("k6", self.k6),
            ("p1", self.p1),
            ("p2", self.p2),
        ];
        let mut fields = vec![field("lens", HostValue::Text(self.lens.name().to_owned()))];
        fields.extend(
            float_fields
                .into_iter()
                .map(|(name, value)| field(name, HostValue::Float(value))),
        );
        fields.push(field("width", HostValue::Int(i64::from(self.width))));
        fields.push(field("height", HostValue::Int(i64::from(self.height))));
        fields.push(field("uncertainty", uncertainty_value(self.uncertainty)));
        fields.push(field("prior", prior_value(self.prior)));
        HostValue::Struct(fields)
    }
}

impl Typed for CameraExtrinsics {
    const KEY: TypeKey = TypeKey::new(CAMERA_EXTRINSICS_TYPE_KEY);
    const EXPR: TypeExpr = TypeExpr::Struct(&[field_def!("rig_from_camera", POSE_TYPE)]);
}

impl CameraExtrinsics {
    pub fn to_host_value(&self) -> HostValue {
        HostValue::Struct(vec![field(
            "rig_from_camera",
            pose3_value(&self.rig_from_camera),
        )])
    }
}

impl Typed for TagPoseSolutions {
    const KEY: TypeKey = TypeKey::new(TAG_POSE_SOLUTIONS_TYPE_KEY);
    const EXPR: TypeExpr = crate::wire_forms::TAG_POSE_SOLUTIONS_EXPR;
}

/// A covariance as 36 row-major values, empty when there is none.
fn covariance_value(covariance: Option<&eidos_aruco::PoseCovarianceMatrix>) -> HostValue {
    HostValue::List(match covariance {
        Some(matrix) => matrix
            .iter()
            .flatten()
            .map(|&value| HostValue::Float(value))
            .collect(),
        None => Vec::new(),
    })
}

impl TagPoseSolutions {
    pub fn to_host_value(&self) -> HostValue {
        let tags = HostValue::List(
            self.solutions
                .items
                .iter()
                .enumerate()
                .map(|(index, item)| {
                    let solution = &item.solution;
                    let alternative = solution.alternative.unwrap_or(solution.best);
                    HostValue::Struct(vec![
                        field("id", HostValue::Int(i64::from(item.id))),
                        field("best", pose_value(&solution.best.camera_from_object)),
                        field("best_error_px", HostValue::Float(solution.best.rms_px)),
                        field(
                            "has_alternative",
                            HostValue::Bool(solution.alternative.is_some()),
                        ),
                        field("alternative", pose_value(&alternative.camera_from_object)),
                        field("alternative_error_px", HostValue::Float(alternative.rms_px)),
                        field("ambiguity", HostValue::Float(solution.ambiguity)),
                        field(
                            "covariance",
                            covariance_value(self.covariances.get(index).and_then(Option::as_ref)),
                        ),
                        field(
                            "alternative_covariance",
                            covariance_value(
                                self.alternative_covariances
                                    .get(index)
                                    .and_then(Option::as_ref),
                            ),
                        ),
                    ])
                })
                .collect(),
        );
        self.stamp.host_struct([
            field("status", status_value(self.solutions.status)),
            field("tags", tags),
        ])
    }
}

/// A known tag as its wire form writes it: the id is the `u32` it is.
const KNOWN_TAG_ITEM_TYPE: TypeExpr = TypeExpr::Struct(&[
    field_def!("id", U32_TYPE),
    field_def!("side", FLOAT_TYPE),
    field_def!("reference_from_tag", POSE_TYPE),
    field_def!("placement_covariance", TypeExpr::Optional(&FLOAT_LIST_TYPE)),
    field_def!("placement_sigma_m", TypeExpr::Optional(&FLOAT_TYPE)),
    field_def!("placement_sigma_rad", TypeExpr::Optional(&FLOAT_TYPE)),
]);

impl Typed for KnownTagPoses {
    const KEY: TypeKey = TypeKey::new(KNOWN_TAG_POSES_TYPE_KEY);
    const EXPR: TypeExpr = TypeExpr::List(&KNOWN_TAG_ITEM_TYPE);
}

impl KnownTagPoses {
    pub fn to_host_value(&self) -> HostValue {
        HostValue::List(
            self.tags
                .iter()
                .map(|tag| {
                    HostValue::Struct(vec![
                        field("id", HostValue::Int(i64::from(tag.id))),
                        field("side", HostValue::Float(tag.side)),
                        field("reference_from_tag", pose3_value(&tag.reference_from_tag)),
                        field(
                            "placement_covariance",
                            tag.placement_covariance
                                .as_ref()
                                .map_or(HostValue::Unit, |values| {
                                    HostValue::List(
                                        values.iter().map(|v| HostValue::Float(*v)).collect(),
                                    )
                                }),
                        ),
                        field(
                            "placement_sigma_m",
                            tag.placement_sigma_m
                                .map_or(HostValue::Unit, HostValue::Float),
                        ),
                        field(
                            "placement_sigma_rad",
                            tag.placement_sigma_rad
                                .map_or(HostValue::Unit, HostValue::Float),
                        ),
                    ])
                })
                .collect(),
        )
    }
}

impl Typed for MultiTagPose {
    const KEY: TypeKey = TypeKey::new(MULTI_TAG_POSE_TYPE_KEY);
    const EXPR: TypeExpr = crate::wire_forms::MULTI_TAG_POSE_EXPR;
}

impl MultiTagPose {
    pub fn to_host_value(&self) -> HostValue {
        let pose = &self.pose;
        let rig = pose
            .reference_from_rig
            .unwrap_or(pose.reference_from_camera);
        // Without a mirror the alternative fields repeat the pose, error 0.
        let alternative = pose
            .alternative
            .unwrap_or(eidos_calibration::MultiTagAlternative {
                camera_from_reference: pose.camera_from_reference,
                reference_from_camera: pose.reference_from_camera,
                reference_from_rig: pose.reference_from_rig,
                rms_px: 0.0,
            });
        self.stamp.host_struct([
            field("status", status_value(pose.status)),
            field("valid", HostValue::Bool(pose.valid)),
            field(
                "camera_from_reference",
                pose_value(&pose.camera_from_reference),
            ),
            field(
                "reference_from_camera",
                pose_value(&pose.reference_from_camera),
            ),
            field(
                "has_rig",
                HostValue::Bool(pose.reference_from_rig.is_some()),
            ),
            field("reference_from_rig", pose_value(&rig)),
            field("rms_px", HostValue::Float(pose.rms_px)),
            field("inlier_tags", HostValue::Int(i64::from(pose.inlier_tags))),
            field("ambiguity", HostValue::Float(pose.ambiguity)),
            field("unknown_tags", HostValue::Int(i64::from(pose.unknown_tags))),
            field(
                "unsolved_tags",
                HostValue::Int(i64::from(pose.unsolved_tags)),
            ),
            field(
                "tags",
                HostValue::List(
                    pose.tags
                        .iter()
                        .map(|tag| {
                            HostValue::Struct(vec![
                                field("id", HostValue::Int(i64::from(tag.id))),
                                field("inlier", HostValue::Bool(tag.inlier)),
                                field("rms_px", HostValue::Float(tag.rms_px)),
                                field("camera_from_tag", pose_value(&tag.camera_from_tag)),
                                field("single", pose_value(&tag.single.best.camera_from_object)),
                                field("single_error_px", HostValue::Float(tag.single.best.rms_px)),
                                field("single_ambiguity", HostValue::Float(tag.single.ambiguity)),
                            ])
                        })
                        .collect(),
                ),
            ),
            field("covariance", covariance_value(self.covariance.as_ref())),
            field("corners", HostValue::Text(self.corners.as_str().to_owned())),
            field("mirror", HostValue::Text(pose.mirror.name().to_owned())),
            field("mirror_ratio", HostValue::Float(pose.mirror_ratio)),
            field(
                "has_alternative",
                HostValue::Bool(pose.alternative.is_some()),
            ),
            field(
                "alternative_reference_from_camera",
                pose_value(&alternative.reference_from_camera),
            ),
            field(
                "alternative_reference_from_rig",
                pose_value(
                    &alternative
                        .reference_from_rig
                        .unwrap_or(alternative.reference_from_camera),
                ),
            ),
            field("alternative_rms_px", HostValue::Float(alternative.rms_px)),
        ])
    }
}

// ---------------------------------------------------------------- PnP, tracking, pose graphs

pub const IMAGE_POINTS_TYPE_KEY: &str = "eidos:image_points";
pub const OBJECT_POINTS_TYPE_KEY: &str = "eidos:object_points";
pub const PNP_POSE_TYPE_KEY: &str = "eidos:pnp_pose";
pub const TRACKED_POINTS_TYPE_KEY: &str = "eidos:tracked_points";
pub const SIM3_GRAPH_TYPE_KEY: &str = "eidos:sim3_graph";
pub const SIM3_SOLUTION_TYPE_KEY: &str = "eidos:sim3_solution";
pub const FEATURE_TRACKS_TYPE_KEY: &str = "eidos:feature_tracks";

/// A point in image pixels (`x` right, `y` down).
#[derive(
    Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize, WireForm,
)]
#[serde(default)]
pub struct ImagePoint {
    pub x: f64,
    pub y: f64,
}

/// The size of an image, in pixels (`{width, height}`).
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize, WireForm,
)]
pub struct ImageSize {
    pub width: u32,
    pub height: u32,
}

/// Points in an image (`eidos:image_points`): detected corners, features,
/// or the points a tracker follows. `image` is the size of the image they are
/// in: detection always sets it, a graph constant may leave it out.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, WireForm)]
pub struct ImagePoints {
    /// The frame the points were found on; zero for a graph constant.
    #[serde(flatten)]
    pub stamp: FrameStamp,
    pub points: Vec<ImagePoint>,
    pub image: Option<ImageSize>,
}

/// The two shapes of an `ImagePoints` constant: the list of points every
/// graph written so far uses, and the struct with `image`.
#[derive(serde::Deserialize)]
#[serde(untagged)]
enum ImagePointsWire {
    List(Vec<ImagePoint>),
    Full {
        points: Vec<ImagePoint>,
        #[serde(default)]
        image: Option<ImageSize>,
    },
}

impl<'de> serde::Deserialize<'de> for ImagePoints {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(match ImagePointsWire::deserialize(deserializer)? {
            ImagePointsWire::List(points) => Self {
                points,
                ..Self::default()
            },
            ImagePointsWire::Full { points, image } => Self {
                points,
                image,
                ..Self::default()
            },
        })
    }
}

/// A point in the caller's reference frame, or in a camera's frame.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize, WireForm,
)]
#[serde(default)]
pub struct ObjectPoint {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

/// Points of an object (`eidos:object_points`), parallel to an
/// [`ImagePoints`] of the same length. A graph constant is a list of
/// `{x, y, z}`.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize, WireForm)]
#[serde(transparent)]
pub struct ObjectPoints {
    pub points: Vec<ObjectPoint>,
}

/// A pose a PnP stage solved (`eidos:pnp_pose`): `pose` maps object
/// coordinates to the camera frame (`camera_from_object`). `valid` is false
/// when the solver found no pose. `inliers` are the indices of the points the
/// pose explains (every point for the non-robust solvers, the consensus set
/// for RANSAC). `ambiguity` is 0 unless the square solver has a second pose
/// (see `SquarePoseSolution::ambiguity`).
#[derive(Clone, Debug, Default, PartialEq, WireForm)]
pub struct PnpPose {
    /// The frame it was found on.
    pub stamp: FrameStamp,
    pub valid: bool,
    pub pose: Pose3,
    pub rms_px: f64,
    pub ambiguity: f64,
    pub inliers: Vec<u32>,
}

/// The state of a tracked point (`eidos:tracked_points`), as the tracker
/// reports it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackStatus {
    /// No previous frame yet, so nothing was tracked.
    Pending,
    /// The input is not a finite position (NaN or infinite).
    Invalid,
    Tracked,
    /// Moved outside the frame.
    OutOfBounds,
    /// Its window has too little texture to follow.
    LowTexture,
    /// Did not converge within the iteration limit.
    NotConverged,
}

impl TrackStatus {
    /// `pending`, `invalid`, `tracked`, `out_of_bounds`, `low_texture` or
    /// `not_converged`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Invalid => "invalid",
            Self::Tracked => "tracked",
            Self::OutOfBounds => "out_of_bounds",
            Self::LowTexture => "low_texture",
            Self::NotConverged => "not_converged",
        }
    }
}

/// One tracked point: where it is in this frame (`x`, `y`), its status and
/// the tracker's residual error (of the last window comparison).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrackedPoint {
    pub x: f64,
    pub y: f64,
    pub status: TrackStatus,
    pub error: f64,
}

/// Points tracked into this frame (`eidos:tracked_points`), one per input
/// point, in input order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TrackedPoints {
    pub points: Vec<TrackedPoint>,
}

/// How a feature track stands in this frame (`eidos:feature_tracks`):
/// `new` when it was detected this tick, `tracked` when it followed the
/// previous frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq, WireForm)]
pub enum FeatureTrackStatus {
    New,
    Tracked,
}

impl FeatureTrackStatus {
    /// `new` or `tracked`.
    pub fn name(self) -> &'static str {
        match self {
            Self::New => "new",
            Self::Tracked => "tracked",
        }
    }
}

/// One feature track: its id (assigned once, never reused), where it is in
/// this frame, its age in ticks (0 when detected this tick) and its status.
#[derive(Clone, Copy, Debug, PartialEq, WireForm)]
pub struct FeatureTrack {
    pub id: u64,
    pub x: f64,
    pub y: f64,
    pub age: u32,
    pub status: FeatureTrackStatus,
}

/// Counts of one tick's feature tracks: `count` tracks are output, of which
/// `tracked` followed the previous frame and `new` were detected now; `lost`
/// counts the previous tick's tracks that did not follow into this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, WireForm)]
pub struct FeatureTrackSummary {
    pub count: u32,
    pub tracked: u32,
    pub new: u32,
    pub lost: u32,
}

/// The feature tracks of one tick (`eidos:feature_tracks`): the live tracks
/// in order (tracks that followed first, then the new ones) and the summary.
#[derive(Clone, Debug, Default, PartialEq, WireForm)]
pub struct FeatureTracks {
    /// The frame it was found on.
    pub stamp: FrameStamp,
    pub tracks: Vec<FeatureTrack>,
    pub summary: FeatureTrackSummary,
    /// The size of the frame the tracks are in.
    pub image: ImageSize,
}

/// An isotropic standard deviation per Sim(3) component: translation
/// (length unit), rotation (radians) and log-scale (dimensionless).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize, WireForm)]
#[serde(default)]
pub struct Sigma3 {
    pub translation: f64,
    pub rotation: f64,
    pub scale: f64,
}

impl Default for Sigma3 {
    /// One unit, one radian, one log-scale unit.
    fn default() -> Self {
        Self {
            translation: 1.0,
            rotation: 1.0,
            scale: 1.0,
        }
    }
}

/// A similarity: a point `p` of the node's frame is `scale * R * p + t` in
/// the reference frame. The identity by default.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize, WireForm)]
#[serde(default)]
pub struct Sim3Pose {
    pub scale: f64,
    pub rotation: UnitQuaternion,
    pub translation: Vector3,
}

impl Default for Sim3Pose {
    fn default() -> Self {
        Self {
            scale: 1.0,
            rotation: UnitQuaternion::default(),
            translation: Vector3::default(),
        }
    }
}

impl Sim3Pose {
    pub fn to_transform(&self) -> eidos_calibration::Sim3Transform {
        let q = self.rotation;
        eidos_calibration::Sim3Transform {
            rotation: eidos_calibration::rotation_matrix_from_quaternion(
                eidos_calibration::Quaternion {
                    w: q.w,
                    x: q.x,
                    y: q.y,
                    z: q.z,
                },
            ),
            translation: eidos_calibration::Translation3 {
                x: self.translation.x,
                y: self.translation.y,
                z: self.translation.z,
            },
            scale: self.scale,
        }
    }

    pub fn from_transform(transform: &eidos_calibration::Sim3Transform) -> Self {
        let q = eidos_calibration::quaternion_from_rotation_matrix(transform.rotation);
        let t = transform.translation;
        Self {
            scale: transform.scale,
            rotation: UnitQuaternion {
                w: q.w,
                x: q.x,
                y: q.y,
                z: q.z,
            },
            translation: Vector3 {
                x: t.x,
                y: t.y,
                z: t.z,
            },
        }
    }
}

/// A relative similarity between two nodes of a [`Sim3Graph`]: node `to`
/// seen from node `from`, with its isotropic uncertainty.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize, WireForm,
)]
#[serde(default)]
pub struct Sim3Edge {
    pub from: u32,
    pub to: u32,
    pub measurement: Sim3Pose,
    pub sigma: Sigma3,
}

/// A node held near a known similarity in the reference frame.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize, WireForm,
)]
#[serde(default)]
pub struct Sim3Anchor {
    pub node: u32,
    pub pose: Sim3Pose,
    pub sigma: Sigma3,
}

/// A keyframe similarity pose graph (`eidos:sim3_graph`). `nodes` are the
/// initial similarities in node order (node `i` is `nodes[i]`); `edges` and
/// `anchors` refer to them by index. Constraints are isotropic.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize, WireForm)]
#[serde(default)]
pub struct Sim3Graph {
    pub nodes: Vec<Sim3Pose>,
    pub edges: Vec<Sim3Edge>,
    pub anchors: Vec<Sim3Anchor>,
}

/// The result of a Sim(3) pose graph solve (`eidos:sim3_solution`): the
/// corrected node poses in node order and how the solve ended.
#[derive(Clone, Debug, Default, PartialEq, WireForm)]
pub struct Sim3Solution {
    pub converged: bool,
    pub iterations: u32,
    pub accepted_steps: u32,
    pub initial_cost: f64,
    pub final_cost: f64,
    pub poses: Vec<Sim3Pose>,
}

const SIGMA_TYPE: TypeExpr = TypeExpr::Struct(&[
    field_def!("translation", FLOAT_TYPE),
    field_def!("rotation", FLOAT_TYPE),
    field_def!("scale", FLOAT_TYPE),
]);

const SIM3_POSE_TYPE: TypeExpr = TypeExpr::Struct(&[
    field_def!("scale", FLOAT_TYPE),
    field_def!("rotation", QUAT_TYPE),
    field_def!("translation", VEC3_TYPE),
]);

fn sim3_pose_value(pose: &Sim3Pose) -> HostValue {
    let q = pose.rotation;
    let t = pose.translation;
    HostValue::Struct(vec![
        field("scale", HostValue::Float(pose.scale)),
        field(
            "rotation",
            HostValue::Struct(vec![
                field("w", HostValue::Float(q.w)),
                field("x", HostValue::Float(q.x)),
                field("y", HostValue::Float(q.y)),
                field("z", HostValue::Float(q.z)),
            ]),
        ),
        field(
            "translation",
            HostValue::Struct(vec![
                field("x", HostValue::Float(t.x)),
                field("y", HostValue::Float(t.y)),
                field("z", HostValue::Float(t.z)),
            ]),
        ),
    ])
}

fn sigma_value(sigma: &Sigma3) -> HostValue {
    HostValue::Struct(vec![
        field("translation", HostValue::Float(sigma.translation)),
        field("rotation", HostValue::Float(sigma.rotation)),
        field("scale", HostValue::Float(sigma.scale)),
    ])
}

const IMAGE_SIZE_TYPE: TypeExpr = TypeExpr::Struct(&[
    field_def!("width", U32_TYPE),
    field_def!("height", U32_TYPE),
]);

fn image_size_value(size: ImageSize) -> HostValue {
    HostValue::Struct(vec![
        field("width", HostValue::Int(i64::from(size.width))),
        field("height", HostValue::Int(i64::from(size.height))),
    ])
}

impl Typed for ImagePoints {
    const KEY: TypeKey = TypeKey::new(IMAGE_POINTS_TYPE_KEY);
    const EXPR: TypeExpr = TypeExpr::Struct(&[
        STAMP_TIMESTAMP,
        STAMP_SEQUENCE,
        field_def!("points", TypeExpr::List(&FLOAT_POINT_TYPE)),
        field_def!("image", TypeExpr::Optional(&IMAGE_SIZE_TYPE)),
    ]);
}

impl ImagePoints {
    pub fn to_host_value(&self) -> HostValue {
        self.stamp.host_struct([
            field(
                "points",
                HostValue::List(
                    self.points
                        .iter()
                        .map(|p| {
                            HostValue::Struct(vec![
                                field("x", HostValue::Float(p.x)),
                                field("y", HostValue::Float(p.y)),
                            ])
                        })
                        .collect(),
                ),
            ),
            field(
                "image",
                self.image.map_or(HostValue::Unit, image_size_value),
            ),
        ])
    }
}

impl Typed for ObjectPoints {
    const KEY: TypeKey = TypeKey::new(OBJECT_POINTS_TYPE_KEY);
    const EXPR: TypeExpr = TypeExpr::List(&VEC3_TYPE);
}

impl ObjectPoints {
    pub fn to_host_value(&self) -> HostValue {
        HostValue::List(
            self.points
                .iter()
                .map(|p| {
                    HostValue::Struct(vec![
                        field("x", HostValue::Float(p.x)),
                        field("y", HostValue::Float(p.y)),
                        field("z", HostValue::Float(p.z)),
                    ])
                })
                .collect(),
        )
    }
}

impl Typed for PnpPose {
    const KEY: TypeKey = TypeKey::new(PNP_POSE_TYPE_KEY);
    const EXPR: TypeExpr = TypeExpr::Struct(&[
        STAMP_TIMESTAMP,
        STAMP_SEQUENCE,
        field_def!("valid", BOOL_TYPE),
        field_def!("pose", POSE_TYPE),
        field_def!("rms_px", FLOAT_TYPE),
        field_def!("ambiguity", FLOAT_TYPE),
        field_def!("inliers", U32_LIST_TYPE),
    ]);
}

impl PnpPose {
    pub fn to_host_value(&self) -> HostValue {
        self.stamp.host_struct([
            field("valid", HostValue::Bool(self.valid)),
            field("pose", pose3_value(&self.pose)),
            field("rms_px", HostValue::Float(self.rms_px)),
            field("ambiguity", HostValue::Float(self.ambiguity)),
            field(
                "inliers",
                HostValue::List(
                    self.inliers
                        .iter()
                        .map(|i| HostValue::Int(i64::from(*i)))
                        .collect(),
                ),
            ),
        ])
    }
}

const TRACKED_POINT_ITEM_TYPE: TypeExpr = TypeExpr::Struct(&[
    field_def!("x", FLOAT_TYPE),
    field_def!("y", FLOAT_TYPE),
    field_def!("status", STRING_TYPE),
    field_def!("error", FLOAT_TYPE),
]);

impl Typed for TrackedPoints {
    const KEY: TypeKey = TypeKey::new(TRACKED_POINTS_TYPE_KEY);
    const EXPR: TypeExpr = TypeExpr::List(&TRACKED_POINT_ITEM_TYPE);
}

impl TrackedPoints {
    pub fn to_host_value(&self) -> HostValue {
        HostValue::List(
            self.points
                .iter()
                .map(|p| {
                    HostValue::Struct(vec![
                        field("x", HostValue::Float(p.x)),
                        field("y", HostValue::Float(p.y)),
                        field("status", HostValue::Text(p.status.name().to_owned())),
                        field("error", HostValue::Float(p.error)),
                    ])
                })
                .collect(),
        )
    }
}

/// A [`FeatureTrackStatus`], by its variant's index.
const FEATURE_TRACK_STATUS_TYPE: TypeExpr = TypeExpr::Enum(&[
    daedalus_types::Variant {
        name: "new",
        payload: None,
    },
    daedalus_types::Variant {
        name: "tracked",
        payload: None,
    },
]);

const FEATURE_TRACK_ITEM_TYPE: TypeExpr = TypeExpr::Struct(&[
    field_def!("id", U64_TYPE),
    field_def!("x", FLOAT_TYPE),
    field_def!("y", FLOAT_TYPE),
    field_def!("age", U32_TYPE),
    field_def!("status", FEATURE_TRACK_STATUS_TYPE),
]);

const FEATURE_TRACK_SUMMARY_TYPE: TypeExpr = TypeExpr::Struct(&[
    field_def!("count", U32_TYPE),
    field_def!("tracked", U32_TYPE),
    field_def!("new", U32_TYPE),
    field_def!("lost", U32_TYPE),
]);

impl Typed for FeatureTracks {
    const KEY: TypeKey = TypeKey::new(FEATURE_TRACKS_TYPE_KEY);
    const EXPR: TypeExpr = TypeExpr::Struct(&[
        STAMP_TIMESTAMP,
        STAMP_SEQUENCE,
        field_def!("tracks", TypeExpr::List(&FEATURE_TRACK_ITEM_TYPE)),
        field_def!("summary", FEATURE_TRACK_SUMMARY_TYPE),
        field_def!("image", IMAGE_SIZE_TYPE),
    ]);
}

impl FeatureTracks {
    pub fn to_host_value(&self) -> HostValue {
        self.stamp.host_struct([
            field(
                "tracks",
                HostValue::List(
                    self.tracks
                        .iter()
                        .map(|t| {
                            HostValue::Struct(vec![
                                field("id", HostValue::Int(t.id as i64)),
                                field("x", HostValue::Float(t.x)),
                                field("y", HostValue::Float(t.y)),
                                field("age", HostValue::Int(i64::from(t.age))),
                                field("status", HostValue::Text(t.status.name().to_owned())),
                            ])
                        })
                        .collect(),
                ),
            ),
            field(
                "summary",
                HostValue::Struct(vec![
                    field("count", HostValue::Int(i64::from(self.summary.count))),
                    field("tracked", HostValue::Int(i64::from(self.summary.tracked))),
                    field("new", HostValue::Int(i64::from(self.summary.new))),
                    field("lost", HostValue::Int(i64::from(self.summary.lost))),
                ]),
            ),
            field("image", image_size_value(self.image)),
        ])
    }
}

const SIM3_EDGE_TYPE: TypeExpr = TypeExpr::Struct(&[
    field_def!("from", U32_TYPE),
    field_def!("to", U32_TYPE),
    field_def!("measurement", SIM3_POSE_TYPE),
    field_def!("sigma", SIGMA_TYPE),
]);

const SIM3_ANCHOR_TYPE: TypeExpr = TypeExpr::Struct(&[
    field_def!("node", U32_TYPE),
    field_def!("pose", SIM3_POSE_TYPE),
    field_def!("sigma", SIGMA_TYPE),
]);

impl Typed for Sim3Graph {
    const KEY: TypeKey = TypeKey::new(SIM3_GRAPH_TYPE_KEY);
    const EXPR: TypeExpr = TypeExpr::Struct(&[
        field_def!("nodes", TypeExpr::List(&SIM3_POSE_TYPE)),
        field_def!("edges", TypeExpr::List(&SIM3_EDGE_TYPE)),
        field_def!("anchors", TypeExpr::List(&SIM3_ANCHOR_TYPE)),
    ]);
}

impl Sim3Graph {
    pub fn to_host_value(&self) -> HostValue {
        HostValue::Struct(vec![
            field(
                "nodes",
                HostValue::List(self.nodes.iter().map(sim3_pose_value).collect()),
            ),
            field(
                "edges",
                HostValue::List(
                    self.edges
                        .iter()
                        .map(|e| {
                            HostValue::Struct(vec![
                                field("from", HostValue::Int(i64::from(e.from))),
                                field("to", HostValue::Int(i64::from(e.to))),
                                field("measurement", sim3_pose_value(&e.measurement)),
                                field("sigma", sigma_value(&e.sigma)),
                            ])
                        })
                        .collect(),
                ),
            ),
            field(
                "anchors",
                HostValue::List(
                    self.anchors
                        .iter()
                        .map(|a| {
                            HostValue::Struct(vec![
                                field("node", HostValue::Int(i64::from(a.node))),
                                field("pose", sim3_pose_value(&a.pose)),
                                field("sigma", sigma_value(&a.sigma)),
                            ])
                        })
                        .collect(),
                ),
            ),
        ])
    }
}

impl Typed for Sim3Solution {
    const KEY: TypeKey = TypeKey::new(SIM3_SOLUTION_TYPE_KEY);
    const EXPR: TypeExpr = TypeExpr::Struct(&[
        field_def!("converged", BOOL_TYPE),
        field_def!("iterations", U32_TYPE),
        field_def!("accepted_steps", U32_TYPE),
        field_def!("initial_cost", FLOAT_TYPE),
        field_def!("final_cost", FLOAT_TYPE),
        field_def!("poses", TypeExpr::List(&SIM3_POSE_TYPE)),
    ]);
}

impl Sim3Solution {
    pub fn to_host_value(&self) -> HostValue {
        HostValue::Struct(vec![
            field("converged", HostValue::Bool(self.converged)),
            field("iterations", HostValue::Int(i64::from(self.iterations))),
            field(
                "accepted_steps",
                HostValue::Int(i64::from(self.accepted_steps)),
            ),
            field("initial_cost", HostValue::Float(self.initial_cost)),
            field("final_cost", HostValue::Float(self.final_cost)),
            field(
                "poses",
                HostValue::List(self.poses.iter().map(sim3_pose_value).collect()),
            ),
        ])
    }
}

// ---------------------------------------------------------------- FromLiteral for graph constants

pub(crate) fn literal_opt_field<T: FromLiteral>(
    fields: &[(&str, Literal)],
    name: &str,
) -> Result<Option<T>, TypeError> {
    for (k, v) in fields {
        if *k == name {
            if matches!(v, Literal::Unit) {
                return Ok(None);
            }
            return T::from_literal(v).map(Some);
        }
    }
    Ok(None)
}

fn literal_list<T: FromLiteral>(value: &Literal) -> Result<Vec<T>, TypeError> {
    let Literal::List(items) = value else {
        return Err(TypeError::new(Code::InvalidLiteral, "expected a list"));
    };
    items.iter().map(T::from_literal).collect()
}

impl FromLiteral for Vector3 {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        let Literal::Struct(fields) = value else {
            return Err(TypeError::new(
                Code::InvalidLiteral,
                "expected a Vector3 struct",
            ));
        };
        Ok(Self {
            x: literal_opt_field(fields, "x")?.unwrap_or(0.0),
            y: literal_opt_field(fields, "y")?.unwrap_or(0.0),
            z: literal_opt_field(fields, "z")?.unwrap_or(0.0),
        })
    }
}

impl FromLiteral for UnitQuaternion {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        let Literal::Struct(fields) = value else {
            return Err(TypeError::new(
                Code::InvalidLiteral,
                "expected a UnitQuaternion struct",
            ));
        };
        Ok(Self {
            w: literal_opt_field(fields, "w")?.unwrap_or(1.0),
            x: literal_opt_field(fields, "x")?.unwrap_or(0.0),
            y: literal_opt_field(fields, "y")?.unwrap_or(0.0),
            z: literal_opt_field(fields, "z")?.unwrap_or(0.0),
        })
    }
}

impl FromLiteral for Pose3 {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        let Literal::Struct(fields) = value else {
            return Err(TypeError::new(
                Code::InvalidLiteral,
                "expected a Pose3 struct",
            ));
        };
        Ok(Self {
            translation: literal_opt_field(fields, "translation")?.unwrap_or_default(),
            rotation: literal_opt_field(fields, "rotation")?.unwrap_or_default(),
        })
    }
}

impl FromLiteral for CameraPrior {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        let Literal::Struct(fields) = value else {
            return Err(TypeError::new(
                Code::InvalidLiteral,
                "expected a CameraPrior struct",
            ));
        };
        let d = Self::default();
        Ok(Self {
            fx: literal_opt_field(fields, "fx")?.unwrap_or(d.fx),
            fy: literal_opt_field(fields, "fy")?.unwrap_or(d.fy),
            cx: literal_opt_field(fields, "cx")?.unwrap_or(d.cx),
            cy: literal_opt_field(fields, "cy")?.unwrap_or(d.cy),
            k1: literal_opt_field(fields, "k1")?.unwrap_or(d.k1),
            k2: literal_opt_field(fields, "k2")?.unwrap_or(d.k2),
            k3: literal_opt_field(fields, "k3")?.unwrap_or(d.k3),
            k4: literal_opt_field(fields, "k4")?.unwrap_or(d.k4),
            p1: literal_opt_field(fields, "p1")?.unwrap_or(d.p1),
            p2: literal_opt_field(fields, "p2")?.unwrap_or(d.p2),
            width: literal_opt_field(fields, "width")?.unwrap_or(d.width),
            height: literal_opt_field(fields, "height")?.unwrap_or(d.height),
            sigma: literal_opt_field(fields, "sigma")?.unwrap_or(d.sigma),
            sigma_principal: literal_opt_field(fields, "sigma_principal")?
                .unwrap_or(d.sigma_principal),
            sigma_distortion: literal_opt_field(fields, "sigma_distortion")?
                .unwrap_or(d.sigma_distortion),
        })
    }
}

impl FromLiteral for CameraUncertainty {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        let Literal::Struct(fields) = value else {
            return Err(TypeError::new(
                Code::InvalidLiteral,
                "expected a CameraUncertainty struct",
            ));
        };
        let mut out = Self::default();
        if let Some(kind) = literal_opt_field::<String>(fields, "kind")? {
            out.kind = match kind.as_str() {
                "estimated" => UncertaintyKind::Estimated,
                "known" => UncertaintyKind::Known,
                "solved" => UncertaintyKind::Solved,
                _ => {
                    return Err(TypeError::new(
                        Code::InvalidLiteral,
                        "unknown CameraUncertainty kind",
                    ));
                }
            };
        }
        out.rms_px = literal_opt_field(fields, "rms_px")?.unwrap_or(0.0);
        out.views = literal_opt_field(fields, "views")?.unwrap_or(0);
        if let Some((_, Literal::Struct(sigma))) = fields.iter().find(|(k, _)| *k == "sigma") {
            out.sigma_fx = literal_opt_field(sigma, "fx")?.unwrap_or(0.0);
            out.sigma_fy = literal_opt_field(sigma, "fy")?.unwrap_or(0.0);
            out.sigma_cx = literal_opt_field(sigma, "cx")?.unwrap_or(0.0);
            out.sigma_cy = literal_opt_field(sigma, "cy")?.unwrap_or(0.0);
            if let Some((_, v)) = sigma.iter().find(|(k, _)| *k == "distortion") {
                let list = literal_list::<f64>(v)?;
                let n = list.len().min(MAX_DISTORTION_SIGMAS);
                out.sigma_distortion[..n].copy_from_slice(&list[..n]);
                out.distortion_count = n as u8;
            }
        }
        if let Some((_, v)) = fields.iter().find(|(k, _)| *k == "covariance") {
            let list = literal_list::<f64>(v)?;
            let n = list.len().min(out.covariance.len());
            out.covariance[..n].copy_from_slice(&list[..n]);
            out.covariance_count = n as u8;
        }
        Ok(out)
    }
}

impl FromLiteral for CameraCalibration {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        let Literal::Struct(fields) = value else {
            return Err(TypeError::new(
                Code::InvalidLiteral,
                "expected a CameraCalibration struct",
            ));
        };
        let d = Self::default();
        let uncertainty = literal_opt_field::<CameraUncertainty>(fields, "uncertainty")?
            .filter(|u| *u != CameraUncertainty::default());
        Ok(Self {
            lens: literal_opt_field(fields, "lens")?.unwrap_or(d.lens),
            fx: literal_opt_field(fields, "fx")?.unwrap_or(d.fx),
            fy: literal_opt_field(fields, "fy")?.unwrap_or(d.fy),
            cx: literal_opt_field(fields, "cx")?.unwrap_or(d.cx),
            cy: literal_opt_field(fields, "cy")?.unwrap_or(d.cy),
            skew: literal_opt_field(fields, "skew")?.unwrap_or(d.skew),
            k1: literal_opt_field(fields, "k1")?.unwrap_or(d.k1),
            k2: literal_opt_field(fields, "k2")?.unwrap_or(d.k2),
            k3: literal_opt_field(fields, "k3")?.unwrap_or(d.k3),
            k4: literal_opt_field(fields, "k4")?.unwrap_or(d.k4),
            k5: literal_opt_field(fields, "k5")?.unwrap_or(d.k5),
            k6: literal_opt_field(fields, "k6")?.unwrap_or(d.k6),
            p1: literal_opt_field(fields, "p1")?.unwrap_or(d.p1),
            p2: literal_opt_field(fields, "p2")?.unwrap_or(d.p2),
            width: literal_opt_field(fields, "width")?.unwrap_or(d.width),
            height: literal_opt_field(fields, "height")?.unwrap_or(d.height),
            uncertainty,
            prior: literal_opt_field(fields, "prior")?,
        })
    }
}

impl FromLiteral for CameraExtrinsics {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        let Literal::Struct(fields) = value else {
            return Err(TypeError::new(
                Code::InvalidLiteral,
                "expected a CameraExtrinsics struct",
            ));
        };
        Ok(Self {
            rig_from_camera: literal_opt_field(fields, "rig_from_camera")?.unwrap_or_default(),
        })
    }
}

impl FromLiteral for KnownTagValue {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        let Literal::Struct(fields) = value else {
            return Err(TypeError::new(
                Code::InvalidLiteral,
                "expected a KnownTagValue struct",
            ));
        };
        let placement_covariance = match fields.iter().find(|(k, _)| *k == "placement_covariance") {
            Some((_, Literal::Unit)) | None => None,
            Some((_, v)) => Some(literal_list::<f64>(v)?),
        };
        Ok(Self {
            id: literal_opt_field(fields, "id")?.unwrap_or(0),
            side: literal_opt_field(fields, "side")?.unwrap_or(0.0),
            reference_from_tag: literal_opt_field(fields, "reference_from_tag")?
                .unwrap_or_default(),
            placement_covariance,
            placement_sigma_m: literal_opt_field(fields, "placement_sigma_m")?,
            placement_sigma_rad: literal_opt_field(fields, "placement_sigma_rad")?,
        })
    }
}

impl FromLiteral for KnownTagPoses {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        Ok(Self {
            tags: literal_list(value)?,
        })
    }
}

impl FromLiteral for ImagePoint {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        let Literal::Struct(fields) = value else {
            return Err(TypeError::new(
                Code::InvalidLiteral,
                "expected an ImagePoint struct",
            ));
        };
        Ok(Self {
            x: literal_opt_field(fields, "x")?.unwrap_or(0.0),
            y: literal_opt_field(fields, "y")?.unwrap_or(0.0),
        })
    }
}

impl FromLiteral for ImageSize {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        let Literal::Struct(fields) = value else {
            return Err(TypeError::new(
                Code::InvalidLiteral,
                "expected an ImageSize struct",
            ));
        };
        Ok(Self {
            width: literal_opt_field(fields, "width")?.unwrap_or(0),
            height: literal_opt_field(fields, "height")?.unwrap_or(0),
        })
    }
}

impl FromLiteral for ImagePoints {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        match value {
            Literal::List(_) => Ok(Self {
                points: literal_list(value)?,
                ..Self::default()
            }),
            Literal::Struct(fields) => {
                let points = match fields.iter().find(|(k, _)| *k == "points") {
                    Some((_, v)) => literal_list(v)?,
                    None => Vec::new(),
                };
                Ok(Self {
                    points,
                    image: literal_opt_field(fields, "image")?,
                    ..Self::default()
                })
            }
            _ => Err(TypeError::new(
                Code::InvalidLiteral,
                "expected ImagePoints list or struct",
            )),
        }
    }
}

impl FromLiteral for ObjectPoint {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        let Literal::Struct(fields) = value else {
            return Err(TypeError::new(
                Code::InvalidLiteral,
                "expected an ObjectPoint struct",
            ));
        };
        Ok(Self {
            x: literal_opt_field(fields, "x")?.unwrap_or(0.0),
            y: literal_opt_field(fields, "y")?.unwrap_or(0.0),
            z: literal_opt_field(fields, "z")?.unwrap_or(0.0),
        })
    }
}

impl FromLiteral for ObjectPoints {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        Ok(Self {
            points: literal_list(value)?,
        })
    }
}

impl FromLiteral for Sigma3 {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        let Literal::Struct(fields) = value else {
            return Err(TypeError::new(
                Code::InvalidLiteral,
                "expected a Sigma3 struct",
            ));
        };
        let d = Self::default();
        Ok(Self {
            translation: literal_opt_field(fields, "translation")?.unwrap_or(d.translation),
            rotation: literal_opt_field(fields, "rotation")?.unwrap_or(d.rotation),
            scale: literal_opt_field(fields, "scale")?.unwrap_or(d.scale),
        })
    }
}

impl FromLiteral for Sim3Pose {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        let Literal::Struct(fields) = value else {
            return Err(TypeError::new(
                Code::InvalidLiteral,
                "expected a Sim3Pose struct",
            ));
        };
        let d = Self::default();
        Ok(Self {
            scale: literal_opt_field(fields, "scale")?.unwrap_or(d.scale),
            rotation: literal_opt_field(fields, "rotation")?.unwrap_or(d.rotation),
            translation: literal_opt_field(fields, "translation")?.unwrap_or(d.translation),
        })
    }
}

impl FromLiteral for Sim3Edge {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        let Literal::Struct(fields) = value else {
            return Err(TypeError::new(
                Code::InvalidLiteral,
                "expected a Sim3Edge struct",
            ));
        };
        Ok(Self {
            from: literal_opt_field(fields, "from")?.unwrap_or(0),
            to: literal_opt_field(fields, "to")?.unwrap_or(0),
            measurement: literal_opt_field(fields, "measurement")?.unwrap_or_default(),
            sigma: literal_opt_field(fields, "sigma")?.unwrap_or_default(),
        })
    }
}

impl FromLiteral for Sim3Anchor {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        let Literal::Struct(fields) = value else {
            return Err(TypeError::new(
                Code::InvalidLiteral,
                "expected a Sim3Anchor struct",
            ));
        };
        Ok(Self {
            node: literal_opt_field(fields, "node")?.unwrap_or(0),
            pose: literal_opt_field(fields, "pose")?.unwrap_or_default(),
            sigma: literal_opt_field(fields, "sigma")?.unwrap_or_default(),
        })
    }
}

impl FromLiteral for Sim3Graph {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        let Literal::Struct(fields) = value else {
            return Err(TypeError::new(
                Code::InvalidLiteral,
                "expected a Sim3Graph struct",
            ));
        };
        let nodes = match fields.iter().find(|(k, _)| *k == "nodes") {
            Some((_, v)) => literal_list(v)?,
            None => Vec::new(),
        };
        let edges = match fields.iter().find(|(k, _)| *k == "edges") {
            Some((_, v)) => literal_list(v)?,
            None => Vec::new(),
        };
        let anchors = match fields.iter().find(|(k, _)| *k == "anchors") {
            Some((_, v)) => literal_list(v)?,
            None => Vec::new(),
        };
        Ok(Self {
            nodes,
            edges,
            anchors,
        })
    }
}

/// Registers host inspection serializers for all Eidos hand-off types.
pub fn register_serializers(serializers: &mut ValueSerializers) {
    fn reg<T: Typed + 'static>(serializers: &mut ValueSerializers, f: fn(&T) -> HostValue) {
        serializers.insert_both_for_key(
            &T::KEY,
            Box::new(move |value: &Value| value.read(f)),
            Box::new(|_| None),
        );
    }

    reg::<Mask>(serializers, mask_inspection);
    reg::<Runs>(serializers, runs_inspection);
    reg::<Bytes>(serializers, crate::catalog::bytes_inspection);
    reg::<LookupTable>(serializers, crate::catalog::lut_inspection);
    reg::<DrawPrimitives>(serializers, crate::catalog::draw_primitives_inspection);
    reg::<Quads>(serializers, Quads::to_host_value);
    reg::<Detections>(serializers, Detections::to_host_value);
    reg::<RejectedMarkers>(serializers, RejectedMarkers::to_host_value);
    reg::<RefinedCorners>(serializers, RefinedCorners::to_host_value);
    reg::<TagPoses>(serializers, TagPoses::to_host_value);
    reg::<TagPoseSolutions>(serializers, TagPoseSolutions::to_host_value);
    reg::<KnownTagPoses>(serializers, KnownTagPoses::to_host_value);
    reg::<CameraCalibration>(serializers, CameraCalibration::to_host_value);
    reg::<CameraExtrinsics>(serializers, CameraExtrinsics::to_host_value);
    reg::<MultiTagPose>(serializers, MultiTagPose::to_host_value);
    reg::<ImagePoints>(serializers, ImagePoints::to_host_value);
    reg::<ObjectPoints>(serializers, ObjectPoints::to_host_value);
    reg::<PnpPose>(serializers, PnpPose::to_host_value);
    reg::<TrackedPoints>(serializers, TrackedPoints::to_host_value);
    reg::<FeatureTracks>(serializers, FeatureTracks::to_host_value);
    reg::<Sim3Graph>(serializers, Sim3Graph::to_host_value);
    reg::<Sim3Solution>(serializers, Sim3Solution::to_host_value);
}
