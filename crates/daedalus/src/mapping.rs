//! The live mapper as a node: `mapping.live_map`.
//!
//! One node wraps `eidos_mapping::LiveMapper`, the streaming estimator of the
//! camera's pose and of a map from tags and features. Each tick takes a grey
//! frame and gives the pose of that frame, the map changes since the last
//! tick, and, at most `snapshot_hz` times a second, the whole map.
//!
//! Inputs: `frame` (required); `calibration` (`eidos:camera_calibration`),
//! `extrinsics` (`eidos:camera_extrinsics`) and `layout` (the known tag poses,
//! `eidos:known_tag_poses`) are optional. `map` (`eidos:bytes`, a map file of
//! `docs/map-format.md`) starts the mapper from a saved map, with the camera
//! the map holds (no self-calibration runs); `save` (`bool`) written `true`
//! on a tick saves the map as it stands after that tick, on its rising edge. `detections`, `rejected` and
//! `refined_corners` are the outputs of an ArUco detector (a tracked detector
//! group or the detector group): they are taken together, the mapper's own detector
//! runs when none is connected, and `detections` is required when either of the
//! other two is connected (`rejected` and `refined_corners` may be left out
//! then, and count as none).
//!
//! Without a `calibration` the node self-calibrates: the frames feed a
//! `TagCalibrator` and produce no pose (status `bootstrapping`, reason
//! `calibrating k/N frames, t/T s: ...`). The window closes when the tag views
//! are diverse enough (in time, image coverage, tilt and rotation), not after a
//! fixed count: `CALIBRATION_FRAMES` and `CALIBRATION_SECONDS` are its hard caps.
//! A fit that fails its checks (a bound lens coefficient, an uncertain focal
//! length, an fx/fy disagreement, a poor held-out error) is refused: the reason
//! says which check failed and the window keeps collecting. At a cap the fit is
//! tried regardless, and a refusal there starts a new window. The fitted camera
//! is reported as `calibration.estimated` from then on. The mapper starts on
//! the frame that completes the fit.
//!
//! The mapper is built from the config, the frame size, the calibration, the
//! layout and the extrinsics. When any of them changes the mapper is rebuilt:
//! the map starts over with a new `run_id`, and the consumer must drop the
//! state it built from the old run.
//!
//! Outputs, all per tick unless noted:
//! - `pose` (`eidos:map_pose`): the frame's state and reason, the pose with its
//!   covariance and sigma (absent, with `valid: false`, when not posed), the
//!   hypotheses summary, the calibration and the alignment.
//! - `delta` (`eidos:map_delta`): the map changes since the last tick, with the
//!   point buffer packed as little-endian `ids` (u32), `xyz` (f32), `observations`
//!   (u16) and `grey` (u8) byte arrays.
//! - `delta_log` (`eidos:map_delta_log`): the deltas since the last snapshot
//!   merged into one, every tick. A consumer that reads only the latest value
//!   of a port takes the changes it missed from it: applied to the snapshot it
//!   took at `from_seq - 1`, it gives the map at `to_seq`. Once the log holds
//!   `delta_log_max_count` deltas or `delta_log_max_bytes` bytes it is
//!   `truncated` until the next snapshot, and the consumer takes that snapshot.
//! - `snapshot` (`eidos:map_snapshot`): the whole map, at most `snapshot_hz`
//!   times a second on the frame timestamps (`None` between). A snapshot starts
//!   a new log.
//! - `timing` (`eidos:map_timing`): per-frame and per-stage milliseconds.
//! - `saved_map` (`eidos:bytes`): the map file of a save request, on the tick
//!   of the request (absent otherwise, and while the self-calibration runs).
//! - `trajectory` (`eidos:map_trajectory`): the trajectory stream, every tick:
//!   the frames newly posed in the map and the corrections of earlier frames,
//!   over the last `TRAJECTORY_LOG_TICKS` ticks (see [`MapTrajectory`]). The
//!   mapper holds only its recent frames' and keyframes' poses; a consumer that
//!   wants the whole trajectory keeps it from this stream (the snapshot
//!   carries the keyframes' poses only). A frame's `keyframe` flag only goes
//!   from plain to keyframe, never back, and a promoted frame is re-sent under
//!   the same `frame` number (today map keyframes are chosen when their frame
//!   is posed, so the first record carries it; a revisit of a mapped place
//!   adds no keyframes).
//!
//! The node is stateful and not `shareable`: the mapper owns its map.

use eidos_frame::{BorrowedLuma, RESIDENT_SLOTS};
use std::borrow::Cow;
use std::sync::Arc;

use daedalus::data::daedalus_type::DaedalusTypeExpr;
use daedalus::data::model::{StructField, StructFieldValue, TypeExpr, Value, ValueType};
use daedalus::data::to_value::ToValue;
use daedalus::macros::node;
use daedalus::runtime::NodeError;
use daedalus::{DaedalusToValue, NodeConfig};
use eidos_calibration::{Se3Transform, se3_quaternion};
use eidos_core::FrameLease;
use eidos_detectors::aruco::TrackedTagOutput;
use eidos_mapping as mapping;
use serde::{Deserialize, Serialize};

use crate::aruco::{Dictionary, shared_resident};
use crate::retry::Retry;
use crate::support::{OutputPool, frame_size, node_error, wait_complete};
use crate::types::{
    Bytes, CameraCalibration, CameraExtrinsics, Detections, KnownTagPoses, RefinedCorners,
    RejectedMarkers,
};

pub const MAP_POINTS_TYPE_KEY: &str = "eidos:map_points";
pub const MAP_POSE_TYPE_KEY: &str = "eidos:map_pose";
pub const MAP_DELTA_TYPE_KEY: &str = "eidos:map_delta";
pub const MAP_SNAPSHOT_TYPE_KEY: &str = "eidos:map_snapshot";
pub const MAP_TIMING_TYPE_KEY: &str = "eidos:map_timing";
pub const MAP_DELTA_LOG_TYPE_KEY: &str = "eidos:map_delta_log";
pub const MAP_TRAJECTORY_TYPE_KEY: &str = "eidos:map_trajectory";

/// Ticks a `trajectory` output covers (see [`MapTrajectory`]): two seconds
/// at 120 frames a second.
pub const TRAJECTORY_LOG_TICKS: usize = 240;

/// The lens model the self-calibration estimates (`lens_model` of
/// `mapping.live_map`).
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    Hash,
    daedalus::DaedalusTypeExpr,
    DaedalusToValue,
    Serialize,
    Deserialize,
)]
#[daedalus(type_key = "eidos:lens_setting")]
pub enum LensSetting {
    /// The lens of an uncalibrated `calibration` input when it has one (its
    /// `lens` is the hint; `unknown` is no hint), else the model chosen from
    /// the tag views.
    #[default]
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "pinhole")]
    Pinhole,
    #[serde(rename = "fisheye")]
    Fisheye,
}

/// Settings of `mapping.live_map`: the tags, the tracker's knobs, the
/// snapshot rate and the calibration length.
///
/// Self-calibration refits run only when no calibration is supplied (the
/// `calibration` input unconnected): supply one to turn them off. A refit that
/// fails is tried again after a backoff capped at 8 s, never given up.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig, DaedalusToValue)]
pub struct MappingConfig {
    #[port(
        default = 0.1651,
        min = 0.001,
        max = 10.0,
        description = "Side of the tags, in metres (the outer black border).",
        label = "Tag size",
        unit = "m",
        group = "Tags",
        advanced = false,
        meta(step = 0.0001)
    )]
    pub tag_size_m: f64,
    #[port(
        default = "apriltag_36h11",
        description = "Tag family the internal detector looks for (used without detections).",
        label = "Tag family",
        group = "Tags",
        advanced = false
    )]
    pub dictionary: Dictionary,
    #[port(
        default = 250,
        min = 1,
        max = 100000,
        description = "Tracked points kept alive; corners are detected to top them up.",
        label = "Tracks kept",
        group = "Tracking",
        advanced = false
    )]
    pub target_tracks: u32,
    #[port(
        default = 2.0,
        min = 0.0,
        max = 1000.0,
        description = "Snapshots per second at most, on the frame timestamps (0 for none).",
        label = "Snapshot rate",
        unit = "Hz",
        group = "Output",
        advanced = false
    )]
    pub snapshot_hz: f64,
    #[port(
        default = "auto",
        description = "Lens model the self-calibration estimates: auto takes the lens of an uncalibrated calibration input (fx or fy 0) as its hint, unless that lens is unknown, and otherwise chooses pinhole or fisheye from the tag views by held-out error; pinhole or fisheye fix it.",
        label = "Lens model",
        group = "Calibration",
        advanced = false
    )]
    pub lens_model: LensSetting,
    #[port(
        default = 256,
        min = 1,
        max = 100000,
        description = "Deltas the delta log merges since the last snapshot before it truncates (a consumer then takes a snapshot).",
        label = "Delta log entries",
        group = "Output",
        advanced = true
    )]
    pub delta_log_max_count: u32,
    #[port(
        default = 1048576,
        min = 1024,
        max = 1073741824,
        description = "Bytes of deltas the delta log merges since the last snapshot before it truncates.",
        label = "Delta log size",
        unit = "bytes",
        group = "Output",
        advanced = true
    )]
    pub delta_log_max_bytes: u32,
    #[port(
        default = false,
        description = "Refine the camera's intrinsics and lens during the map optimization, from the keyframes chosen by spread (prototype; the calibration input, when connected, is the starting point).",
        label = "Self-calibration",
        group = "Calibration",
        advanced = false
    )]
    pub online_calibration: bool,
}

/// Fixed settings of `mapping.live_map` (not ports): the tracker's LK window
/// (pixels) and pyramid levels, the corners detected to top the tracks up, the
/// self-calibration's caps (frames, and seconds of frame timestamps: whichever
/// comes first), and the chain's per-frame placement random walk (metres and
/// radians; the mapper's defaults).
const LK_WINDOW: u32 = 11;
const LK_LEVELS: u8 = 4;
const MAX_CORNERS: u32 = 450;
const CALIBRATION_FRAMES: u32 = 7200;
const CALIBRATION_SECONDS: f64 = 60.0;
const PLACEMENT_STEP_M: f64 = mapping::DEFAULT_PLACEMENT_STEP_M;
const PLACEMENT_STEP_RAD: f64 = mapping::DEFAULT_PLACEMENT_STEP_RAD;

impl Default for MappingConfig {
    fn default() -> Self {
        Self {
            tag_size_m: 0.1651,
            dictionary: Dictionary::AprilTag36h11,
            target_tracks: 250,
            snapshot_hz: 2.0,
            lens_model: LensSetting::Auto,
            delta_log_max_count: mapping::DEFAULT_DELTA_LOG_DELTAS as u32,
            delta_log_max_bytes: mapping::DEFAULT_DELTA_LOG_BYTES as u32,
            online_calibration: false,
        }
    }
}

/// A packed point buffer (`eidos:map_points`): the stable ids, positions,
/// observation counts and grey levels of the points, one row per point.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapPoints {
    pub points: mapping::PointBuffer,
}

/// The pose of one frame (`eidos:map_pose`).
#[derive(Clone, Debug, PartialEq)]
pub struct MapPose {
    pub frame: u64,
    pub t_ns: i64,
    /// `bootstrapping`, `tracking`, `coasting`, `lost` or `relocalized`.
    pub state: &'static str,
    /// Why: how the pose was found, or why there is none.
    pub reason: String,
    /// The pose, when the frame has one.
    pub estimate: Option<mapping::PoseEstimate>,
    /// The weak candidate of the frame (a lone small or ambiguous tag, not
    /// mapped), when there is one. Weighted by its `sigma`; not in the map.
    pub weak: Option<mapping::WeakPose>,
    pub calibration: mapping::CalibrationInfo,
    /// The camera the mapper runs with (known or estimated), from the frame
    /// it was built for on; `None` while the camera is still being calibrated.
    pub camera: Option<eidos_calibration::CameraCalibration>,
    pub alignment: mapping::AlignmentState,
}

impl Default for MapPose {
    fn default() -> Self {
        Self {
            frame: 0,
            t_ns: 0,
            state: "bootstrapping",
            reason: String::new(),
            estimate: None,
            weak: None,
            calibration: mapping::CalibrationInfo::default(),
            camera: None,
            alignment: mapping::AlignmentState {
                aligned: false,
                matched_tags: 0,
                residual_m: 0.0,
            },
        }
    }
}

/// The map changes of one tick (`eidos:map_delta`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapDelta {
    pub run_id: u64,
    pub seq: u64,
    pub points: MapPoints,
    pub removed_point_ids: Vec<u32>,
    /// The keyframes added this tick, each with its trajectory record.
    pub keyframes: Vec<mapping::PosedFrame>,
    /// Trajectory records new or changed this tick.
    pub poses: Vec<mapping::PosedFrame>,
    pub tags: Vec<mapping::TagRecord>,
    pub loop_corrections: Vec<mapping::LoopCorrection>,
}

/// The deltas since the last snapshot, merged (`eidos:map_delta_log`).
///
/// `changes` holds the merged records with `changes.seq == to_seq`; its
/// `run_id` is the log's. A log with `from_seq > to_seq` is empty.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapDeltaLog {
    pub run_id: u64,
    pub from_seq: u64,
    pub to_seq: u64,
    /// The log was cut short: take a snapshot before using it again.
    pub truncated: bool,
    /// The number of deltas merged.
    pub count: u64,
    pub changes: MapDelta,
}

/// The whole map at one moment (`eidos:map_snapshot`). It carries the
/// keyframes' poses; the whole trajectory is the `trajectory` output's
/// stream (see [`MapTrajectory`]).
#[derive(Clone, Debug, PartialEq)]
pub struct MapSnapshot {
    pub snapshot: mapping::MapSnapshot,
}

/// The trajectory stream (`eidos:map_trajectory`): the frames newly posed in
/// the map and the corrections of earlier frames, over the last ticks
/// `from_seq ..= to_seq` (at most [`TRAJECTORY_LOG_TICKS`]), so a consumer
/// that reads only the latest value may miss ticks in between. Applied in
/// order to a whole trajectory (`eidos_mapping::StreamedTrajectory`, which
/// skips what it already holds), it gives every posed frame's pose, as the
/// mapper would have had it with an unbounded history.
///
/// A pose is `{frame, pose, sigma, keyframe, revision}`: the pose the map
/// first held for the frame, in the reference frame, with its sigma then, and
/// the corrections it already includes. `keyframe` only goes from false to
/// true for a frame, never back; a promoted frame is re-sent under the same
/// `frame`. A correction is `{epoch, from_seq,
/// to_seq, transform, revision}`: every pose of frames `from_seq ..= to_seq`
/// whose revision is below this one's moves by the similarity `transform`
/// (`{scale, rotation, translation}`: the camera position `p` goes to
/// `scale * R p + t` and the orientation turns by `R`). A new `epoch` (the
/// mapper rebuilt, a map loaded) starts a new trajectory: drop the old one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapTrajectory {
    pub run_id: u64,
    pub epoch: u64,
    pub from_seq: u64,
    pub to_seq: u64,
    pub changes: mapping::TrajectoryDelta,
}

/// Milliseconds of one tick (`eidos:map_timing`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapTiming {
    pub frame: u64,
    pub t_ns: i64,
    /// Time in the mapper's `process`, all stages.
    pub frame_ms: f64,
    /// The part of `frame_ms` spent on map work.
    pub map_ms: f64,
    pub stages: Vec<(&'static str, f64)>,
}

// ---------------------------------------------------------------- type keys

fn entry(name: &str, value: Value) -> StructFieldValue {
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

fn bool_type() -> TypeExpr {
    TypeExpr::Scalar(ValueType::Bool)
}

fn string_type() -> TypeExpr {
    TypeExpr::Scalar(ValueType::String)
}

fn bytes_type() -> TypeExpr {
    TypeExpr::Scalar(ValueType::Bytes)
}

fn list(item: TypeExpr) -> TypeExpr {
    TypeExpr::List(Box::new(item))
}

fn vector_type() -> TypeExpr {
    struct_type(&[("x", float()), ("y", float()), ("z", float())])
}

/// `{translation, rotation: {w, x, y, z}}`, like the camera poses of the
/// other nodes.
pub(crate) fn pose_type() -> TypeExpr {
    struct_type(&[
        ("translation", vector_type()),
        (
            "rotation",
            struct_type(&[
                ("w", float()),
                ("x", float()),
                ("y", float()),
                ("z", float()),
            ]),
        ),
    ])
}

pub(crate) fn pose_value(pose: &Se3Transform) -> Value {
    let q = se3_quaternion(pose);
    let t = pose.translation;
    Value::Struct(vec![
        entry(
            "translation",
            Value::Struct(vec![
                entry("x", Value::Float(t.x)),
                entry("y", Value::Float(t.y)),
                entry("z", Value::Float(t.z)),
            ]),
        ),
        entry(
            "rotation",
            Value::Struct(vec![
                entry("w", Value::Float(q.w)),
                entry("x", Value::Float(q.x)),
                entry("y", Value::Float(q.y)),
                entry("z", Value::Float(q.z)),
            ]),
        ),
    ])
}

/// The identity pose, for a rig pose that is not there.
fn identity_pose_value() -> Value {
    Value::Struct(vec![
        entry(
            "translation",
            Value::Struct(vec![
                entry("x", Value::Float(0.0)),
                entry("y", Value::Float(0.0)),
                entry("z", Value::Float(0.0)),
            ]),
        ),
        entry(
            "rotation",
            Value::Struct(vec![
                entry("w", Value::Float(1.0)),
                entry("x", Value::Float(0.0)),
                entry("y", Value::Float(0.0)),
                entry("z", Value::Float(0.0)),
            ]),
        ),
    ])
}

fn sigma_type() -> TypeExpr {
    struct_type(&[
        ("position_m", list(float())),
        ("rotation_deg", list(float())),
    ])
}

fn floats(values: &[f64]) -> Value {
    Value::List(values.iter().map(|v| Value::Float(*v)).collect())
}

fn covariance_value(cov: &[[f64; 6]; 6]) -> Value {
    Value::List(
        cov.iter()
            .flat_map(|row| row.iter())
            .map(|v| Value::Float(*v))
            .collect(),
    )
}

fn posed_frame_type() -> TypeExpr {
    struct_type(&[
        ("frame", int()),
        ("pose", pose_type()),
        ("sigma", sigma_type()),
        ("keyframe", bool_type()),
    ])
}

fn posed_frame_value(p: &mapping::PosedFrame) -> Value {
    Value::Struct(vec![
        entry("frame", Value::Int(p.frame as i64)),
        entry("pose", pose_value(&p.pose)),
        entry(
            "sigma",
            Value::Struct(vec![
                entry("position_m", floats(&p.sigma.position_m)),
                entry("rotation_deg", floats(&p.sigma.rotation_deg)),
            ]),
        ),
        entry("keyframe", Value::Bool(p.keyframe)),
    ])
}

/// A tag of the map: its pose in the reference frame, the frame that placed
/// it, and its placement covariance (36 values, row-major, the left
/// perturbation of `pose`: see `eidos_mapping::TagRecord::covariance`). A
/// layout entry takes `pose` as its `reference_from_tag`, the snapshot's
/// `tag_size_m` as its `side` and this covariance as its
/// `placement_covariance`.
fn tag_type() -> TypeExpr {
    struct_type(&[
        ("id", int()),
        ("pose", pose_type()),
        ("placed", int()),
        ("placement_covariance", list(float())),
    ])
}

fn tag_value(tag: &mapping::TagRecord) -> Value {
    Value::Struct(vec![
        entry("id", Value::Int(i64::from(tag.id))),
        entry("pose", pose_value(&tag.pose)),
        entry("placed", Value::Int(tag.placed as i64)),
        entry("placement_covariance", covariance_value(&tag.covariance)),
    ])
}

fn points_type() -> TypeExpr {
    struct_type(&[
        ("count", int()),
        ("min_xyz", list(float())),
        ("max_xyz", list(float())),
        ("ids", bytes_type()),
        ("xyz", bytes_type()),
        ("observations", bytes_type()),
        ("grey", bytes_type()),
    ])
}

/// The packed point buffer; `summary` counts and bounds come first so an
/// inspection shows them without the bytes.
fn points_value(points: &mapping::PointBuffer) -> Value {
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for row in points.xyz.as_chunks::<3>().0 {
        for axis in 0..3 {
            let v = f64::from(row[axis]);
            min[axis] = min[axis].min(v);
            max[axis] = max[axis].max(v);
        }
    }
    if points.is_empty() {
        min = [0.0; 3];
        max = [0.0; 3];
    }
    Value::Struct(vec![
        entry("count", Value::Int(points.len() as i64)),
        entry("min_xyz", floats(&min)),
        entry("max_xyz", floats(&max)),
        entry(
            "ids",
            Value::Bytes(Cow::Owned(
                points.ids.iter().flat_map(|v| v.to_le_bytes()).collect(),
            )),
        ),
        entry(
            "xyz",
            Value::Bytes(Cow::Owned(
                points.xyz.iter().flat_map(|v| v.to_le_bytes()).collect(),
            )),
        ),
        entry(
            "observations",
            Value::Bytes(Cow::Owned(
                points
                    .observations
                    .iter()
                    .flat_map(|v| v.to_le_bytes())
                    .collect(),
            )),
        ),
        entry("grey", Value::Bytes(Cow::Owned(points.grey.clone()))),
    ])
}

impl DaedalusTypeExpr for MapPoints {
    const TYPE_KEY: &'static str = MAP_POINTS_TYPE_KEY;

    fn type_expr() -> TypeExpr {
        points_type()
    }
}

impl ToValue for MapPoints {
    fn to_value(&self) -> Value {
        points_value(&self.points)
    }
}

fn pose_estimate_type() -> TypeExpr {
    struct_type(&[
        ("reference_from_camera", pose_type()),
        ("covariance", list(float())),
        ("sigma", sigma_type()),
        ("source", string_type()),
        ("rms_px", float()),
        ("points", int()),
        (
            "hypotheses",
            struct_type(&[
                ("count", int()),
                ("chosen", int()),
                ("why", string_type()),
                ("weights", list(float())),
            ]),
        ),
        (
            "rig",
            struct_type(&[
                ("reference_from_rig", pose_type()),
                ("covariance", list(float())),
            ]),
        ),
    ])
}

/// A weak candidate (`eidos:map_pose`'s `weak`): the pose, its covariance and
/// sigma as `pose`, and the tag it is posed from, with why it is weak.
fn weak_pose_type() -> TypeExpr {
    struct_type(&[
        ("reference_from_camera", pose_type()),
        ("covariance", list(float())),
        ("sigma", sigma_type()),
        ("source", string_type()),
        ("tag", int()),
        ("side_px", float()),
        ("view_deg", float()),
        ("rms_px", float()),
        (
            "rig",
            struct_type(&[
                ("reference_from_rig", pose_type()),
                ("covariance", list(float())),
            ]),
        ),
    ])
}

fn weak_pose_value(weak: &mapping::WeakPose) -> Value {
    Value::Struct(vec![
        entry(
            "reference_from_camera",
            pose_value(&weak.reference_from_camera),
        ),
        entry("covariance", covariance_value(&weak.covariance)),
        entry(
            "sigma",
            Value::Struct(vec![
                entry("position_m", floats(&weak.sigma.position_m)),
                entry("rotation_deg", floats(&weak.sigma.rotation_deg)),
            ]),
        ),
        entry("source", Value::String(Cow::Borrowed(weak.source))),
        entry("tag", Value::Int(i64::from(weak.tag))),
        entry("side_px", Value::Float(weak.side_px)),
        entry("view_deg", Value::Float(weak.view_deg)),
        entry("rms_px", Value::Float(weak.rms_px)),
        entry("rig", rig_value(weak.rig.as_ref())),
    ])
}

/// The rig's pose (`rig` of a pose or a weak candidate); the identity with no
/// covariance when the rig's offset is not configured.
fn rig_value(rig: Option<&mapping::RigPose>) -> Value {
    match rig {
        Some(rig) => Value::Struct(vec![
            entry("reference_from_rig", pose_value(&rig.reference_from_rig)),
            entry("covariance", covariance_value(&rig.covariance)),
        ]),
        None => Value::Struct(vec![
            entry("reference_from_rig", identity_pose_value()),
            entry("covariance", Value::List(Vec::new())),
        ]),
    }
}

fn pose_estimate_value(estimate: &mapping::PoseEstimate) -> Value {
    let hypotheses = Value::Struct(vec![
        entry("count", Value::Int(estimate.hypotheses.len() as i64)),
        entry("chosen", Value::Int(estimate.chosen as i64)),
        entry("why", Value::String(Cow::Owned(estimate.why.clone()))),
        entry(
            "weights",
            floats(
                &estimate
                    .hypotheses
                    .iter()
                    .map(|h| h.weight)
                    .collect::<Vec<_>>(),
            ),
        ),
    ]);
    let rig = rig_value(estimate.rig.as_ref());
    Value::Struct(vec![
        entry(
            "reference_from_camera",
            pose_value(&estimate.reference_from_camera),
        ),
        entry("covariance", covariance_value(&estimate.covariance)),
        entry(
            "sigma",
            Value::Struct(vec![
                entry("position_m", floats(&estimate.sigma.position_m)),
                entry("rotation_deg", floats(&estimate.sigma.rotation_deg)),
            ]),
        ),
        entry(
            "source",
            Value::String(Cow::Owned(estimate.source.to_owned())),
        ),
        entry("rms_px", Value::Float(estimate.rms_px)),
        entry("points", Value::Int(estimate.points as i64)),
        entry("hypotheses", hypotheses),
        entry("rig", rig),
    ])
}

/// The lens model name of the camera (`""` before there is one).
fn camera_model(camera: Option<&eidos_calibration::CameraCalibration>) -> &'static str {
    match camera.map(|c| c.lens_model) {
        None => "",
        Some(eidos_calibration::LensModel::Pinhole) => "pinhole",
        Some(eidos_calibration::LensModel::Fisheye) => "fisheye",
    }
}

fn camera_value(
    camera: Option<&eidos_calibration::CameraCalibration>,
    value: impl Fn(&eidos_calibration::CameraCalibration) -> f64,
) -> f64 {
    camera.map_or(0.0, value)
}

/// The distortion in the node's order: k1, k2, k3, k4, k5, k6, p1, p2 (a
/// fisheye uses k1 to k4 and the rest are zero).
fn camera_distortion(camera: Option<&eidos_calibration::CameraCalibration>) -> [f64; 8] {
    camera.map_or([0.0; 8], |c| {
        let d = c.distortion;
        [d.k1, d.k2, d.k3, d.k4, d.k5, d.k6, d.p1, d.p2]
    })
}

impl DaedalusTypeExpr for MapPose {
    const TYPE_KEY: &'static str = MAP_POSE_TYPE_KEY;

    fn type_expr() -> TypeExpr {
        struct_type(&[
            ("frame", int()),
            ("t_ns", int()),
            ("state", string_type()),
            ("reason", string_type()),
            ("valid", bool_type()),
            ("pose", pose_estimate_type()),
            ("weak", TypeExpr::optional(weak_pose_type())),
            (
                "calibration",
                struct_type(&[
                    ("estimated", bool_type()),
                    ("rms_px", float()),
                    ("views", int()),
                    ("frames", int()),
                    ("model", string_type()),
                    ("fx", float()),
                    ("fy", float()),
                    ("cx", float()),
                    ("cy", float()),
                    ("distortion", list(float())),
                ]),
            ),
            (
                "alignment",
                struct_type(&[
                    ("aligned", bool_type()),
                    ("matched_tags", int()),
                    ("residual_m", float()),
                ]),
            ),
        ])
    }
}

impl ToValue for MapPose {
    fn to_value(&self) -> Value {
        // A pose that is not there reads as the identity with `valid: false`,
        // so the shape never changes.
        let pose = match &self.estimate {
            Some(estimate) => pose_estimate_value(estimate),
            None => Value::Struct(vec![]),
        };
        Value::Struct(vec![
            entry("frame", Value::Int(self.frame as i64)),
            entry("t_ns", Value::Int(self.t_ns)),
            entry("state", Value::String(Cow::Borrowed(self.state))),
            entry("reason", Value::String(Cow::Owned(self.reason.clone()))),
            entry("valid", Value::Bool(self.estimate.is_some())),
            entry("pose", pose),
            // Unit (absent) when the frame has no weak candidate.
            entry(
                "weak",
                self.weak.as_ref().map_or(Value::Unit, weak_pose_value),
            ),
            entry(
                "calibration",
                Value::Struct(vec![
                    entry("estimated", Value::Bool(self.calibration.estimated)),
                    entry("rms_px", Value::Float(self.calibration.rms_px)),
                    entry("views", Value::Int(self.calibration.views as i64)),
                    entry("frames", Value::Int(self.calibration.frames as i64)),
                    entry("revision", Value::Int(i64::from(self.calibration.revision))),
                    entry("converged", Value::Bool(self.calibration.converged)),
                    entry("width", Value::Int(self.calibration.width as i64)),
                    entry("height", Value::Int(self.calibration.height as i64)),
                    // The camera: `model` is "" and the values zero before
                    // the mapper has one. `distortion` is k1..k6, p1, p2.
                    entry(
                        "model",
                        Value::String(Cow::Borrowed(camera_model(self.camera.as_ref()))),
                    ),
                    entry(
                        "fx",
                        Value::Float(camera_value(self.camera.as_ref(), |c| c.intrinsics.fx)),
                    ),
                    entry(
                        "fy",
                        Value::Float(camera_value(self.camera.as_ref(), |c| c.intrinsics.fy)),
                    ),
                    entry(
                        "cx",
                        Value::Float(camera_value(self.camera.as_ref(), |c| c.intrinsics.cx)),
                    ),
                    entry(
                        "cy",
                        Value::Float(camera_value(self.camera.as_ref(), |c| c.intrinsics.cy)),
                    ),
                    entry(
                        "distortion",
                        floats(&camera_distortion(self.camera.as_ref())),
                    ),
                ]),
            ),
            entry(
                "alignment",
                Value::Struct(vec![
                    entry("aligned", Value::Bool(self.alignment.aligned)),
                    entry(
                        "matched_tags",
                        Value::Int(self.alignment.matched_tags as i64),
                    ),
                    entry("residual_m", Value::Float(self.alignment.residual_m)),
                ]),
            ),
        ])
    }
}

fn loop_correction_type() -> TypeExpr {
    struct_type(&[
        ("from", int()),
        ("to", int()),
        ("miss_m", float()),
        (
            "moved",
            list(struct_type(&[
                ("frame", int()),
                ("from", pose_type()),
                ("to", pose_type()),
                ("scale", float()),
            ])),
        ),
    ])
}

/// The fields of a delta that are not its sequence and run: the records.
fn delta_content_types() -> Vec<(&'static str, TypeExpr)> {
    vec![
        ("points", points_type()),
        ("removed_point_ids", list(int())),
        ("keyframes", list(posed_frame_type())),
        ("poses", list(posed_frame_type())),
        ("tags", list(tag_type())),
        ("loop_corrections", list(loop_correction_type())),
    ]
}

fn delta_content_values(delta: &MapDelta) -> Vec<StructFieldValue> {
    vec![
        entry("points", points_value(&delta.points.points)),
        entry(
            "removed_point_ids",
            Value::List(
                delta
                    .removed_point_ids
                    .iter()
                    .map(|id| Value::Int(i64::from(*id)))
                    .collect(),
            ),
        ),
        entry(
            "keyframes",
            Value::List(delta.keyframes.iter().map(posed_frame_value).collect()),
        ),
        entry(
            "poses",
            Value::List(delta.poses.iter().map(posed_frame_value).collect()),
        ),
        entry(
            "tags",
            Value::List(delta.tags.iter().map(tag_value).collect()),
        ),
        entry(
            "loop_corrections",
            Value::List(
                delta
                    .loop_corrections
                    .iter()
                    .map(|c| {
                        Value::Struct(vec![
                            entry("from", Value::Int(c.from as i64)),
                            entry("to", Value::Int(c.to as i64)),
                            entry("miss_m", Value::Float(c.miss_m)),
                            entry(
                                "moved",
                                Value::List(
                                    c.moved
                                        .iter()
                                        .map(|m| {
                                            Value::Struct(vec![
                                                entry("frame", Value::Int(m.frame as i64)),
                                                entry("from", pose_value(&m.from)),
                                                entry("to", pose_value(&m.to)),
                                                entry("scale", Value::Float(m.scale)),
                                            ])
                                        })
                                        .collect(),
                                ),
                            ),
                        ])
                    })
                    .collect(),
            ),
        ),
    ]
}

impl DaedalusTypeExpr for MapDelta {
    const TYPE_KEY: &'static str = MAP_DELTA_TYPE_KEY;

    fn type_expr() -> TypeExpr {
        let mut fields = vec![("run_id", int()), ("seq", int())];
        fields.extend(delta_content_types());
        struct_type(&fields)
    }
}

impl ToValue for MapDelta {
    fn to_value(&self) -> Value {
        let mut fields = vec![
            entry("run_id", Value::Int(self.run_id as i64)),
            entry("seq", Value::Int(self.seq as i64)),
        ];
        fields.extend(delta_content_values(self));
        Value::Struct(fields)
    }
}

impl DaedalusTypeExpr for MapDeltaLog {
    const TYPE_KEY: &'static str = MAP_DELTA_LOG_TYPE_KEY;

    fn type_expr() -> TypeExpr {
        let mut fields = vec![
            ("run_id", int()),
            ("from_seq", int()),
            ("to_seq", int()),
            ("truncated", bool_type()),
            ("count", int()),
        ];
        fields.extend(delta_content_types());
        struct_type(&fields)
    }
}

impl ToValue for MapDeltaLog {
    fn to_value(&self) -> Value {
        let mut fields = vec![
            entry("run_id", Value::Int(self.run_id as i64)),
            entry("from_seq", Value::Int(self.from_seq as i64)),
            entry("to_seq", Value::Int(self.to_seq as i64)),
            entry("truncated", Value::Bool(self.truncated)),
            entry("count", Value::Int(self.count as i64)),
        ];
        fields.extend(delta_content_values(&self.changes));
        Value::Struct(fields)
    }
}

impl DaedalusTypeExpr for MapSnapshot {
    const TYPE_KEY: &'static str = MAP_SNAPSHOT_TYPE_KEY;

    fn type_expr() -> TypeExpr {
        struct_type(&[
            ("seq", int()),
            ("run_id", int()),
            ("tag_size_m", float()),
            ("aligned", bool_type()),
            ("estimated", bool_type()),
            ("keyframes", list(int())),
            ("keyframe_poses", list(posed_frame_type())),
            ("points", points_type()),
            ("tags", list(tag_type())),
        ])
    }
}

impl ToValue for MapSnapshot {
    fn to_value(&self) -> Value {
        let s = &self.snapshot;
        Value::Struct(vec![
            entry("seq", Value::Int(s.seq as i64)),
            entry("run_id", Value::Int(s.run_id as i64)),
            entry("tag_size_m", Value::Float(s.tag_size_m)),
            entry("aligned", Value::Bool(s.alignment.aligned)),
            entry("estimated", Value::Bool(s.calibration.estimated)),
            entry(
                "keyframes",
                Value::List(s.keyframes.iter().map(|f| Value::Int(*f as i64)).collect()),
            ),
            entry(
                "keyframe_poses",
                Value::List(s.keyframe_poses.iter().map(posed_frame_value).collect()),
            ),
            entry("points", points_value(&s.points)),
            entry("tags", Value::List(s.tags.iter().map(tag_value).collect())),
        ])
    }
}

fn sim3_type() -> TypeExpr {
    struct_type(&[
        ("scale", float()),
        (
            "rotation",
            struct_type(&[
                ("w", float()),
                ("x", float()),
                ("y", float()),
                ("z", float()),
            ]),
        ),
        ("translation", vector_type()),
    ])
}

fn sim3_value(t: &eidos_calibration::Sim3Transform) -> Value {
    let q = eidos_calibration::quaternion_from_rotation_matrix(t.rotation);
    let d = t.translation;
    Value::Struct(vec![
        entry("scale", Value::Float(t.scale)),
        entry(
            "rotation",
            Value::Struct(vec![
                entry("w", Value::Float(q.w)),
                entry("x", Value::Float(q.x)),
                entry("y", Value::Float(q.y)),
                entry("z", Value::Float(q.z)),
            ]),
        ),
        entry(
            "translation",
            Value::Struct(vec![
                entry("x", Value::Float(d.x)),
                entry("y", Value::Float(d.y)),
                entry("z", Value::Float(d.z)),
            ]),
        ),
    ])
}

impl DaedalusTypeExpr for MapTrajectory {
    const TYPE_KEY: &'static str = MAP_TRAJECTORY_TYPE_KEY;

    fn type_expr() -> TypeExpr {
        struct_type(&[
            ("run_id", int()),
            ("epoch", int()),
            ("from_seq", int()),
            ("to_seq", int()),
            (
                "poses",
                list(struct_type(&[
                    ("frame", int()),
                    ("pose", pose_type()),
                    ("sigma", sigma_type()),
                    ("keyframe", bool_type()),
                    ("revision", int()),
                ])),
            ),
            (
                "corrections",
                list(struct_type(&[
                    ("epoch", int()),
                    ("from_seq", int()),
                    ("to_seq", int()),
                    ("transform", sim3_type()),
                    ("revision", int()),
                ])),
            ),
        ])
    }
}

impl ToValue for MapTrajectory {
    fn to_value(&self) -> Value {
        Value::Struct(vec![
            entry("run_id", Value::Int(self.run_id as i64)),
            entry("epoch", Value::Int(self.epoch as i64)),
            entry("from_seq", Value::Int(self.from_seq as i64)),
            entry("to_seq", Value::Int(self.to_seq as i64)),
            entry(
                "poses",
                Value::List(
                    self.changes
                        .poses
                        .iter()
                        .map(|p| {
                            Value::Struct(vec![
                                entry("frame", Value::Int(p.frame as i64)),
                                entry("pose", pose_value(&p.pose)),
                                entry(
                                    "sigma",
                                    Value::Struct(vec![
                                        entry("position_m", floats(&p.sigma.position_m)),
                                        entry("rotation_deg", floats(&p.sigma.rotation_deg)),
                                    ]),
                                ),
                                entry("keyframe", Value::Bool(p.keyframe)),
                                entry("revision", Value::Int(p.revision as i64)),
                            ])
                        })
                        .collect(),
                ),
            ),
            entry(
                "corrections",
                Value::List(
                    self.changes
                        .corrections
                        .iter()
                        .map(|c| {
                            Value::Struct(vec![
                                entry("epoch", Value::Int(self.epoch as i64)),
                                entry("from_seq", Value::Int(c.from_seq as i64)),
                                entry("to_seq", Value::Int(c.to_seq as i64)),
                                entry("transform", sim3_value(&c.transform)),
                                entry("revision", Value::Int(c.revision as i64)),
                            ])
                        })
                        .collect(),
                ),
            ),
        ])
    }
}

impl DaedalusTypeExpr for MapTiming {
    const TYPE_KEY: &'static str = MAP_TIMING_TYPE_KEY;

    fn type_expr() -> TypeExpr {
        struct_type(&[
            ("frame", int()),
            ("t_ns", int()),
            ("frame_ms", float()),
            ("map_ms", float()),
            (
                "stages",
                list(struct_type(&[("name", string_type()), ("ms", float())])),
            ),
        ])
    }
}

impl ToValue for MapTiming {
    fn to_value(&self) -> Value {
        Value::Struct(vec![
            entry("frame", Value::Int(self.frame as i64)),
            entry("t_ns", Value::Int(self.t_ns)),
            entry("frame_ms", Value::Float(self.frame_ms)),
            entry("map_ms", Value::Float(self.map_ms)),
            entry(
                "stages",
                Value::List(
                    self.stages
                        .iter()
                        .map(|(name, ms)| {
                            Value::Struct(vec![
                                entry("name", Value::String(Cow::Borrowed(name))),
                                entry("ms", Value::Float(*ms)),
                            ])
                        })
                        .collect(),
                ),
            ),
        ])
    }
}

// ---------------------------------------------------------------- the node

/// What the node builds the mapper from. A change of any of them rebuilds
/// the mapper (a new run).
#[derive(Clone, Debug, PartialEq)]
struct BuildKey {
    config: MappingConfig,
    width: u32,
    height: u32,
    calibration: Option<CameraCalibration>,
    /// The lens the self-calibration estimates (`None`: chosen from the
    /// views); unused once there is a calibration.
    lens: Option<eidos_calibration::LensModel>,
    /// The self-calibration's prior at the frame size (`None`: no prior);
    /// unused once there is a calibration.
    prior: Option<eidos_calibration::CameraPrior>,
    layout: Option<KnownTagPoses>,
    extrinsics: Option<CameraExtrinsics>,
    /// A saved map to start from (compared by identity: a new map is a new run).
    map: Option<Arc<Bytes>>,
}

/// Whether two optional maps are the same input (the same buffer, not equal bytes).
fn same_map(a: &Option<Arc<Bytes>>, b: &Option<Arc<Bytes>>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
        _ => false,
    }
}

/// The mapper a saved map starts (`LiveMapper::with_map`): the camera and the
/// map come from the file, the settings from the node's config.
fn load_mapper(key: &BuildKey, map: &Bytes) -> Result<mapping::LiveMapper, NodeError> {
    mapping::LiveMapper::with_map(mapper_config(key), &mut map.bytes.as_slice()).map_err(map_error)
}

/// Where the node is in its run.
#[derive(Default)]
enum Phase {
    /// Nothing built yet, or a rebuild is due.
    #[default]
    Idle,
    /// Feeding the self-calibration; `frames` frames so far, the first one
    /// taken at `started_ns`.
    Calibrating {
        calibrator: Box<mapping::TagCalibrator>,
        frames: u32,
        started_ns: i64,
    },
    /// The mapper runs. `refiner` keeps the self-calibration fed with the
    /// tags while it may still refit (until it converges); `revision` and
    /// `converged` are its state, reported with each pose.
    Mapping {
        mapper: Box<mapping::LiveMapper>,
        refiner: Option<Box<mapping::TagCalibrator>>,
        revision: u32,
        converged: bool,
    },
}

/// `mapping.live_map`'s state: the mapper, its build key and the reused
/// outputs.
#[derive(Default)]
pub struct MappingState {
    phase: Phase,
    /// The `save` input on the last tick, for its rising edge.
    save_high: bool,
    built: Option<BuildKey>,
    /// Frames since the last build.
    frame: u64,
    /// The tag outputs rebuilt from the detector ports, reused across ticks.
    tags: TrackedTagOutput,
    /// Timestamp of the last snapshot, nanoseconds.
    last_snapshot_ns: Option<i64>,
    poses: OutputPool<MapPose>,
    deltas: OutputPool<MapDelta>,
    timings: OutputPool<MapTiming>,
    /// The deltas since the last snapshot, merged, and the buffer the merged
    /// records are written to before they are copied to the output.
    log: mapping::DeltaLog,
    log_scratch: mapping::MapDelta,
    logs: OutputPool<MapDeltaLog>,
    /// The trajectory: its epoch (one per mapper built) and the last ticks'
    /// changes for the `trajectory` output.
    epoch: u64,
    trajectory_ticks: std::collections::VecDeque<(u64, mapping::TrajectoryDelta)>,
    trajectories: OutputPool<MapTrajectory>,
    snapshots: OutputPool<MapSnapshot>,
    /// The frame and its levels as the mapper reads them: an uncached one
    /// as its host copy, made once per frame and shared with the other
    /// stages; read in place otherwise.
    resident: ResidentLevels,
    /// A mapper that failed past recovery (or could not be built): rebuilt
    /// after a capped backoff (`crate::retry`), never given up.
    rebuild: Retry,
    /// Mapper failures still to inject (tests), and the mappers built.
    inject: u32,
    builds: u64,
    /// The last frame the mapper took, which its tracker reads on the next
    /// tick: held when read in place, or as its copy in `previous_resident`
    /// (`previous_copied`) when the CPU reads it uncached.
    previous: Option<Arc<FrameLease>>,
    previous_resident: ResidentLevels,
    previous_copied: bool,
}

impl MappingState {
    /// Test hook: the next `failures` frames the mapper processes fail past
    /// recovery (as an internal error would), the ones after succeed.
    #[doc(hidden)]
    pub fn inject_mapper_faults(&mut self, failures: u32) {
        self.inject = failures;
    }

    /// Mappers built so far (the first one, and each rebuild).
    #[doc(hidden)]
    pub fn mapper_builds(&self) -> u64 {
        self.builds
    }
}

/// The host copies of the frame (slot 0) and its pyramid levels (slot
/// `level`) the CPU reads uncached, for this tick; `None` for the ones read
/// in place.
#[derive(Default)]
struct ResidentLevels {
    copies: [Option<Arc<FrameLease>>; RESIDENT_SLOTS],
}

impl ResidentLevels {
    /// The plane to read for slot `level` (`plane` being the frame or that
    /// level): its copy when staged uncached, else `plane`.
    fn get<'a>(&'a self, level: usize, plane: &'a FrameLease) -> &'a FrameLease {
        self.copies
            .get(level)
            .and_then(Option::as_deref)
            .unwrap_or(plane)
    }
}

/// The `trajectory` output: this tick's changes (`delta`, of sequence
/// `seq`) and those of the ticks before it, up to `TRAJECTORY_LOG_TICKS`.
fn trajectory_output(
    (ticks, pool, epoch): (
        &mut std::collections::VecDeque<(u64, mapping::TrajectoryDelta)>,
        &mut OutputPool<MapTrajectory>,
        u64,
    ),
    run_id: u64,
    seq: u64,
    delta: &mapping::TrajectoryDelta,
) -> Result<Arc<MapTrajectory>, NodeError> {
    // The oldest tick's buffers are reused for this one.
    let mut tick = if ticks.len() >= TRAJECTORY_LOG_TICKS {
        ticks.pop_front().map(|(_, d)| d).unwrap_or_default()
    } else {
        mapping::TrajectoryDelta::default()
    };
    tick.clone_from(delta);
    ticks.push_back((seq, tick));
    let ticks = &*ticks;
    pool.fill(
        || Ok::<_, NodeError>(MapTrajectory::default()),
        |out| {
            out.run_id = run_id;
            out.epoch = epoch;
            out.from_seq = ticks.front().map_or(seq, |t| t.0);
            out.to_seq = seq;
            out.changes.poses.clear();
            out.changes.corrections.clear();
            for (_, d) in ticks {
                out.changes.poses.extend_from_slice(&d.poses);
                out.changes.corrections.extend_from_slice(&d.corrections);
            }
            Ok::<(), NodeError>(())
        },
    )
}

/// The `trajectory` output of a tick without a mapper: no changes.
fn empty_trajectory(state: &mut MappingState) -> Result<Arc<MapTrajectory>, NodeError> {
    let epoch = state.epoch;
    state.trajectories.fill(
        || Ok::<_, NodeError>(MapTrajectory::default()),
        |out| {
            *out = MapTrajectory {
                epoch,
                ..MapTrajectory::default()
            };
            Ok::<(), NodeError>(())
        },
    )
}

/// The prior the self-calibration starts from: the uncalibrated camera's
/// `prior`, at the frame size. `None` when there is none, or when the prior's
/// lens is not the one the self-calibration estimates (`lens`).
fn self_cal_prior(
    calibration: Option<&CameraCalibration>,
    lens: Option<eidos_calibration::LensModel>,
    width: u32,
    height: u32,
) -> Result<Option<eidos_calibration::CameraPrior>, NodeError> {
    let Some(camera) = calibration.filter(|camera| !camera.is_calibrated()) else {
        return Ok(None);
    };
    let Some(spec) = camera.prior else {
        return Ok(None);
    };
    if camera.lens == crate::aruco::Lens::Unknown {
        return Ok(None);
    }
    let prior = spec
        .to_calibration_prior(camera.lens.lens_model(), width, height)
        .map_err(NodeError::Handler)?;
    Ok((lens == Some(prior.calibration.lens_model)).then_some(prior))
}

/// The lens model the self-calibration estimates: the config's when it fixes
/// one, else the lens of an uncalibrated `calibration` input (its hint, unless
/// that lens is `unknown`), else `None` (chosen from the views). `None` once
/// there is a calibration.
fn self_cal_lens(
    config: &MappingConfig,
    calibration: Option<&CameraCalibration>,
) -> Option<eidos_calibration::LensModel> {
    if calibration.is_some_and(CameraCalibration::is_calibrated) {
        return None;
    }
    match config.lens_model {
        LensSetting::Auto => calibration
            .filter(|camera| camera.lens != crate::aruco::Lens::Unknown)
            .map(|camera| camera.lens.lens_model()),
        LensSetting::Pinhole => Some(eidos_calibration::LensModel::Pinhole),
        LensSetting::Fisheye => Some(eidos_calibration::LensModel::Fisheye),
    }
}

fn tracker_config(config: &MappingConfig) -> mapping::TrackerConfig {
    mapping::TrackerConfig {
        dictionary: config.dictionary.kind(),
        lk_window: LK_WINDOW,
        lk_levels: LK_LEVELS,
        target_tracks: config.target_tracks as usize,
        max_corners: MAX_CORNERS,
    }
}

fn mapper_config(key: &BuildKey) -> mapping::MapperConfig {
    let mut config = mapping::MapperConfig::new(
        key.config.tag_size_m,
        key.width as usize,
        key.height as usize,
    );
    config.tracker = tracker_config(&key.config);
    config.reference = key.layout.as_ref().map(KnownTagPoses::to_known_tags);
    config.placement_step_m = PLACEMENT_STEP_M;
    config.placement_step_rad = PLACEMENT_STEP_RAD;
    config.online_calibration = key.config.online_calibration;
    config.rig_from_camera = key
        .extrinsics
        .as_ref()
        .map(|extrinsics| extrinsics.rig_from_camera.to_se3());
    config
}

fn map_error(error: mapping::MapError) -> NodeError {
    NodeError::Handler(error.to_string())
}

/// Copies the detector ports into `out`, the tags the mapper takes. Without
/// `detections` the mapper runs its own detector: `false`.
fn fill_tags(
    out: &mut TrackedTagOutput,
    detections: Option<&Detections>,
    rejected: Option<&RejectedMarkers>,
    refined: Option<&RefinedCorners>,
) -> Result<bool, NodeError> {
    let Some(detections) = detections else {
        if rejected.is_some() || refined.is_some() {
            return Err(NodeError::Handler(
                "rejected and refined_corners need the detections they belong to".to_owned(),
            ));
        }
        return Ok(false);
    };
    out.validated.kept.items.clear();
    out.validated
        .kept
        .items
        .extend_from_slice(&detections.detections.items);
    out.corners.items.clear();
    out.corners
        .items
        .extend_from_slice(&detections.subpixel.items);
    out.validated.rejected.clear();
    if let Some(rejected) = rejected {
        out.validated.rejected.extend_from_slice(&rejected.items);
    }
    out.refined.items.clear();
    if let Some(refined) = refined {
        out.refined.items.extend_from_slice(&refined.corners.items);
    }
    Ok(true)
}

/// The pose output of a tick the mapper has no pose for, or of a
/// calibrating tick.
/// A calibrating phase for `key`, its window opened at `t_ns`.
fn calibrating(key: &BuildKey, t_ns: i64) -> Phase {
    Phase::Calibrating {
        calibrator: Box::new(mapping::TagCalibrator::new(mapping::CalibrationConfig {
            tag_size_m: key.config.tag_size_m,
            dictionary: key.config.dictionary.kind(),
            lens: key.lens,
            width: key.width as usize,
            height: key.height as usize,
            prior: key.prior,
        })),
        frames: 0,
        started_ns: t_ns,
    }
}

/// A transition of the mapper's health (failed, recovered): one line each.
fn log_mapping(detail: &str) {
    #[allow(clippy::print_stderr)]
    {
        eprintln!("eidos mapping.live_map: {detail}");
    }
}

fn pose_without_mapper(
    poses: &mut OutputPool<MapPose>,
    frame: u64,
    t_ns: i64,
    reason: String,
) -> Result<Arc<MapPose>, NodeError> {
    poses.fill(
        || Ok::<_, NodeError>(MapPose::default()),
        |pose| {
            pose.frame = frame;
            pose.t_ns = t_ns;
            pose.state = "bootstrapping";
            pose.reason = reason;
            pose.estimate = None;
            pose.weak = None;
            pose.camera = None;
            pose.calibration = mapping::CalibrationInfo::default();
            pose.alignment = mapping::AlignmentState {
                aligned: false,
                matched_tags: 0,
                residual_m: 0.0,
            };
            Ok(())
        },
    )
}

fn state_name(state: mapping::TrackingState) -> &'static str {
    match state {
        mapping::TrackingState::Bootstrapping => "bootstrapping",
        mapping::TrackingState::Tracking => "tracking",
        mapping::TrackingState::Coasting => "coasting",
        mapping::TrackingState::Lost => "lost",
        mapping::TrackingState::Relocalized => "relocalized",
    }
}

/// Copies the records of a mapper delta into `out` (`seq` and `run_id` too).
/// The keyframes are the records of the new keyframe frames.
fn fill_delta(out: &mut MapDelta, src: &mapping::MapDelta) {
    out.run_id = src.run_id;
    out.seq = src.seq;
    let points = &mut out.points.points;
    points.ids.clear();
    points.ids.extend_from_slice(&src.points.ids);
    points.xyz.clear();
    points.xyz.extend_from_slice(&src.points.xyz);
    points.observations.clear();
    points
        .observations
        .extend_from_slice(&src.points.observations);
    points.grey.clear();
    points.grey.extend_from_slice(&src.points.grey);
    out.removed_point_ids.clear();
    out.removed_point_ids
        .extend_from_slice(&src.removed_point_ids);
    out.keyframes.clear();
    for &frame in &src.new_keyframes {
        if let Some(record) = src.poses.iter().find(|p| p.frame == frame) {
            out.keyframes.push(*record);
        }
    }
    out.poses.clear();
    out.poses.extend_from_slice(&src.poses);
    out.tags.clear();
    out.tags.extend_from_slice(&src.tags);
    out.loop_corrections.clear();
    out.loop_corrections
        .extend(src.loop_corrections.iter().cloned());
}

/// The delta log's output: the merged deltas since the last snapshot.
fn log_output(
    logs: &mut OutputPool<MapDeltaLog>,
    log: &mapping::DeltaLog,
    scratch: &mut mapping::MapDelta,
) -> Result<Arc<MapDeltaLog>, NodeError> {
    log.write_to(scratch);
    logs.fill(
        || Ok::<_, NodeError>(MapDeltaLog::default()),
        |out| {
            out.run_id = log.run_id();
            out.from_seq = log.from_seq();
            out.to_seq = log.to_seq();
            out.truncated = log.truncated();
            out.count = log.deltas() as u64;
            fill_delta(&mut out.changes, scratch);
            Ok::<(), NodeError>(())
        },
    )
}

/// `mapping.live_map`: the live mapper of the frames, with the pose, map
/// delta, snapshot and timing of each tick.
/// The frame's attached pyramid levels (companions at levels 1, 2, ...,
/// finest first), as views for the mapper: each from `resident` (staged by
/// [`stage_resident`]). The levels stop at the first one missing.
fn host_pyramid<'a>(
    frame: &'a FrameLease,
    resident: &'a ResidentLevels,
) -> Result<Vec<BorrowedLuma<'a>>, NodeError> {
    let mut levels = Vec::new();
    for level in 1..=u8::MAX {
        let Some(companion) = frame.pyramid_level(level) else {
            break;
        };
        let read = resident.get(usize::from(level), companion);
        levels.push(BorrowedLuma::from_frame(read).map_err(node_error)?);
    }
    Ok(levels)
}

/// Stages the frame (slot 0) and its pyramid levels (slot `level`) in
/// `resident`: the mapper reads each many times (calibration, LK, corners),
/// so an uncached one is read through its host copy, made once per frame
/// and shared with the other stages; the others are read in place.
fn stage_resident(frame: &Arc<FrameLease>, resident: &mut ResidentLevels) -> Result<(), NodeError> {
    let mut copies = eidos_core::stage_timing::CopyStats::default();
    let [first, rest @ ..] = &mut resident.copies;
    *first = shared_resident(frame, 0, frame, &mut copies).map_err(node_error)?;
    for (index, slot) in rest.iter_mut().enumerate() {
        let level = index as u8 + 1;
        *slot = match frame.pyramid_level(level) {
            Some(companion) => {
                shared_resident(frame, level, companion, &mut copies).map_err(node_error)?
            }
            None => None,
        };
    }
    Ok(())
}

#[node(
    id = "mapping.live_map",
    summary = "Live mapper: camera pose and a growing map from tags and features, with per-tick deltas and rate-limited snapshots",
    inputs(
        "frame",
        "calibration",
        "detections",
        "rejected",
        "refined_corners",
        "extrinsics",
        "layout",
        "map",
        "save",
        config = MappingConfig
    ),
    outputs(
        "pose",
        "delta",
        "snapshot",
        "timing",
        "delta_log",
        "saved_map",
        "trajectory"
    ),
    state(MappingState)
)]
#[allow(clippy::type_complexity)]
pub fn mapping_live_map(
    frame: Arc<FrameLease>,
    calibration: Option<CameraCalibration>,
    detections: Option<Arc<Detections>>,
    rejected: Option<Arc<RejectedMarkers>>,
    refined_corners: Option<Arc<RefinedCorners>>,
    extrinsics: Option<CameraExtrinsics>,
    layout: Option<KnownTagPoses>,
    map: Option<Arc<Bytes>>,
    save: Option<bool>,
    config: MappingConfig,
    state: &mut MappingState,
) -> Result<
    (
        Arc<MapPose>,
        Arc<MapDelta>,
        Option<Arc<MapSnapshot>>,
        Arc<MapTiming>,
        Arc<MapDeltaLog>,
        Option<Arc<Bytes>>,
        Arc<MapTrajectory>,
    ),
    NodeError,
> {
    wait_complete(&frame)?;
    // An uncalibrated camera (`fx` or `fy` 0) is no calibration: the node
    // self-calibrates, with its lens as the hint.
    let lens = self_cal_lens(&config, calibration.as_ref());
    let (width, height) = frame_size(&frame);
    let prior = self_cal_prior(calibration.as_ref(), lens, width, height)?;
    let calibration = calibration.filter(CameraCalibration::is_calibrated);
    stage_resident(&frame, &mut state.resident)?;
    let image = BorrowedLuma::from_frame(state.resident.get(0, &frame)).map_err(node_error)?;
    let grey = image;
    let t_ns = frame.meta().timestamp as i64;
    let external = fill_tags(
        &mut state.tags,
        detections.as_deref(),
        rejected.as_deref(),
        refined_corners.as_deref(),
    )?;

    // Rebuild when an input the mapper is built from has changed.
    let same = state.built.as_ref().is_some_and(|key| {
        key.config == config
            && key.width == width
            && key.height == height
            && key.calibration == calibration
            && key.lens == lens
            && key.prior == prior
            && key.layout == layout
            && key.extrinsics == extrinsics
            && same_map(&key.map, &map)
    });
    if !same {
        let key = BuildKey {
            config,
            width,
            height,
            calibration,
            lens,
            prior,
            layout,
            extrinsics,
            map: map.clone(),
        };
        state.phase = Phase::Idle;
        // A new build is tried at once.
        state.rebuild = Retry::new();
        state.built = Some(key);
        state.frame = 0;
        state.last_snapshot_ns = None;
        state.log = mapping::DeltaLog::new(
            config.delta_log_max_count as usize,
            config.delta_log_max_bytes as usize,
        );
    }
    let key = state.built.clone().expect("built above");
    let frame_index = state.frame;
    state.frame += 1;
    let tags = external.then_some(&state.tags);

    if matches!(state.phase, Phase::Idle) && state.rebuild.due(t_ns) {
        // A new mapper starts a new trajectory, with no previous frame.
        state.builds += 1;
        state.epoch += 1;
        state.previous = None;
        state.previous_copied = false;
        state.trajectory_ticks.clear();
        state.phase = match (&key.map, key.calibration) {
            (Some(map), _) => Phase::Mapping {
                mapper: Box::new(load_mapper(&key, map).inspect_err(|error| {
                    let wait = state.rebuild.failed(t_ns);
                    log_mapping(&format!(
                        "mapper not built (try {}): {error}; built again in {wait} ms",
                        state.rebuild.failures()
                    ));
                })?),
                refiner: None,
                revision: 0,
                converged: false,
            },
            (None, Some(calibration)) => Phase::Mapping {
                mapper: Box::new(mapping::LiveMapper::new(
                    mapper_config(&key),
                    mapping::CameraSetup::Known(calibration.calibration()),
                )),
                refiner: None,
                revision: 0,
                converged: false,
            },
            (None, None) => calibrating(&key, t_ns),
        };
    }

    // The internal detector (no detections wired in) reads the frame's own
    // half-size level when the host attaches one and it is a box reduction
    // (checked); with detections the calibrator does not read the frame.
    let calibration_levels = if tags.is_none() {
        host_pyramid(&frame, &state.resident)?
    } else {
        Vec::new()
    };
    if let Phase::Calibrating {
        calibrator, frames, ..
    } = &mut state.phase
    {
        calibrator
            .observe_with_pyramid(grey, &calibration_levels, tags, t_ns)
            .map_err(map_error)?;
        *frames += 1;
    }
    let step = match &mut state.phase {
        Phase::Calibrating {
            calibrator,
            frames,
            started_ns,
        } => {
            let seconds = (t_ns - *started_ns) as f64 * 1e-9;
            let cap = *frames >= CALIBRATION_FRAMES || seconds >= CALIBRATION_SECONDS;
            Some((calibrator.step(cap), *frames, seconds))
        }
        _ => None,
    };
    // The window's status while it waits; `None` once the mapper runs.
    let waiting = match step {
        // A failed mapper waiting out its backoff.
        None if matches!(state.phase, Phase::Idle) => {
            Some(String::from("mapper failed: rebuilt after its backoff"))
        }
        None => None,
        Some((Ok(mapping::CalibrationStep::Fitted(fit)), _, _)) => {
            let refiner = match std::mem::take(&mut state.phase) {
                Phase::Calibrating { calibrator, .. } => Some(calibrator),
                _ => None,
            };
            state.epoch += 1;
            state.trajectory_ticks.clear();
            state.phase = Phase::Mapping {
                mapper: Box::new(mapping::LiveMapper::new(
                    mapper_config(&key),
                    mapping::CameraSetup::Estimated(fit),
                )),
                refiner,
                revision: 0,
                converged: false,
            };
            None
        }
        Some((Ok(mapping::CalibrationStep::Collecting { status }), frames, seconds)) => {
            Some(format!(
                "calibrating {frames}/{} frames, {seconds:.1}/{:.0} s: {status}",
                CALIBRATION_FRAMES, CALIBRATION_SECONDS
            ))
        }
        Some((Err(error), _, _)) => {
            state.phase = calibrating(&key, t_ns);
            Some(format!("calibration failed, retrying: {error}"))
        }
    };
    if let Some(reason) = waiting {
        let pose = pose_without_mapper(&mut state.poses, frame_index, t_ns, reason)?;
        let delta = state.deltas.fill(
            || Ok::<_, NodeError>(MapDelta::default()),
            |delta| {
                *delta = MapDelta::default();
                Ok::<(), NodeError>(())
            },
        )?;
        let timing = state.timings.fill(
            || Ok::<_, NodeError>(MapTiming::default()),
            |timing| {
                *timing = MapTiming {
                    frame: frame_index,
                    t_ns,
                    ..MapTiming::default()
                };
                Ok::<(), NodeError>(())
            },
        )?;
        let delta_log = log_output(&mut state.logs, &state.log, &mut state.log_scratch)?;
        let trajectory = empty_trajectory(state)?;
        return Ok((pose, delta, None, timing, delta_log, None, trajectory));
    }

    let Phase::Mapping {
        mapper,
        refiner,
        revision,
        converged,
    } = &mut state.phase
    else {
        unreachable!("calibration is done or not needed");
    };
    // The self-calibration keeps its views while it may still refit: a refit
    // due this frame replaces the mapper's camera, and once it has converged
    // the refiner is dropped.
    if let Some(calibrator) = refiner.as_mut() {
        calibrator
            .observe_with_pyramid(grey, &calibration_levels, tags, t_ns)
            .map_err(map_error)?;
        if calibrator.refit_due() {
            if let Some(fit) = calibrator.refit().map_err(map_error)? {
                mapper.update_calibration(fit.calibration);
            }
            *revision = calibrator.revision();
        }
        *converged = calibrator.converged();
        if *converged {
            *refiner = None;
        }
    }
    // The camera this frame is mapped with (online calibration may refine it
    // within the frame, which the next frame reports).
    let camera = mapper.camera();
    let (frame_width, frame_height) = (grey.width(), grey.height());
    // Without a companion, the half-size level a tag stage of this graph
    // built for the frame (the same box reduction the mapper would build)
    // is taken instead of building it again.
    let shared_half = if frame.pyramid_level(1).is_none() {
        crate::aruco::shared_level(&frame, 1)
    } else {
        None
    };
    // The frame is read in place (or from its copy, when uncached), and the
    // tracker reads the last tick's the same way.
    let input = mapping::FrameInput::new(t_ns, state.resident.get(0, &frame));
    let previous = if state.previous_copied {
        Some(state.previous_resident.get(0, &frame))
    } else {
        state.previous.as_deref()
    };
    let input = match previous {
        Some(previous) => input.with_previous(previous),
        None => input,
    };
    // The half-size level the mapper reads as a box reduction: the host's
    // (the frame's pyramid companion) passes the sampled check only when it
    // is one, and an ISP scaler's level (its own filter, or a truncating box)
    // makes the mapper build its own. The shared level is a box built here.
    let input = match (frame.pyramid_level(1), shared_half.as_deref()) {
        (Some(companion), _) => input.with_half(state.resident.get(1, companion)),
        (None, Some(level)) => input.with_trusted_half(level),
        (None, None) => input,
    };
    let input = match tags {
        Some(tags) => input.with_tags(tags),
        None => input,
    };
    let processed = if state.inject > 0 {
        state.inject -= 1;
        Err(mapping::MapError::Internal("injected mapper fault".into()))
    } else {
        mapper.process(input)
    };
    let out = match processed {
        Ok(out) => out,
        Err(error) => {
            if !error.is_recoverable() {
                // Dropped, and rebuilt after the backoff.
                state.phase = Phase::Idle;
                let wait = state.rebuild.failed(t_ns);
                log_mapping(&format!(
                    "mapper failed (try {}): {error}; rebuilt in {wait} ms",
                    state.rebuild.failures()
                ));
            }
            return Err(map_error(error));
        }
    };
    if state.rebuild.recovered() {
        log_mapping("mapper recovered");
    }
    // The frame is the tracker's previous one on the next tick.
    std::mem::swap(&mut state.resident, &mut state.previous_resident);
    state.previous_copied = eidos_frame::ResidentLuma::is_uncached(&frame);
    state.previous = (!state.previous_copied).then(|| Arc::clone(&frame));

    let pose = state.poses.fill(
        || Ok::<_, NodeError>(MapPose::default()),
        |pose| {
            pose.frame = frame_index;
            pose.t_ns = t_ns;
            pose.state = state_name(out.status.state);
            pose.reason.clear();
            pose.reason.push_str(out.status.reason);
            match (&mut pose.estimate, out.pose) {
                (Some(estimate), Some(source)) => estimate.clone_from(source),
                (estimate, source) => *estimate = source.cloned(),
            }
            pose.weak = out.weak.clone();
            pose.camera = Some(camera);
            pose.calibration = out.calibration;
            pose.calibration.revision = *revision;
            pose.calibration.converged = *converged;
            pose.calibration.width = frame_width;
            pose.calibration.height = frame_height;
            pose.alignment = out.alignment;
            Ok::<(), NodeError>(())
        },
    )?;
    let delta_in = out.delta;
    let delta = state.deltas.fill(
        || Ok::<_, NodeError>(MapDelta::default()),
        |delta| {
            fill_delta(delta, delta_in);
            Ok::<(), NodeError>(())
        },
    )?;
    state.log.push(delta_in);
    let trajectory = trajectory_output(
        (
            &mut state.trajectory_ticks,
            &mut state.trajectories,
            state.epoch,
        ),
        delta_in.run_id,
        delta_in.seq,
        out.trajectory,
    )?;
    let timing = state.timings.fill(
        || Ok::<_, NodeError>(MapTiming::default()),
        |timing| {
            timing.frame = frame_index;
            timing.t_ns = t_ns;
            timing.frame_ms = out.total_ms;
            timing.map_ms = out.map_ms;
            timing.stages.clear();
            timing.stages.extend_from_slice(out.stage_ms);
            Ok::<(), NodeError>(())
        },
    )?;

    // A save request (the rising edge of `save`) takes the map as it stands.
    let saving = save.unwrap_or(false);
    let rising = saving && !state.save_high;
    state.save_high = saving;
    let saved = if rising {
        let mut bytes = Vec::new();
        mapper
            .save_map(&mut bytes)
            .map_err(|e| NodeError::Handler(format!("saving the map: {e}")))?;
        Some(Arc::new(Bytes { bytes }))
    } else {
        None
    };
    // The snapshot is taken once `out` (which borrows the mapper) is done.
    let due = config.snapshot_hz > 0.0
        && state
            .last_snapshot_ns
            .is_none_or(|last| (t_ns - last) as f64 >= 1e9 / config.snapshot_hz);
    let snapshot = if due {
        state.last_snapshot_ns = Some(t_ns);
        Some(state.snapshots.fill(
            || {
                Ok::<_, NodeError>(MapSnapshot {
                    snapshot: mapping::MapSnapshot::empty(
                        mapping::CalibrationInfo::default(),
                        camera,
                        0.0,
                    ),
                })
            },
            |out| {
                mapper.snapshot_into(&mut out.snapshot);
                Ok(())
            },
        )?)
    } else {
        None
    };
    // The log is read before a snapshot starts a new one.
    let delta_log = log_output(&mut state.logs, &state.log, &mut state.log_scratch)?;
    if let Some(snapshot) = &snapshot {
        state.log.reset(snapshot.snapshot.seq);
    }
    Ok((pose, delta, snapshot, timing, delta_log, saved, trajectory))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(config: MappingConfig) -> BuildKey {
        BuildKey {
            config,
            width: 640,
            height: 400,
            calibration: None,
            lens: None,
            prior: None,
            layout: None,
            extrinsics: None,
            map: None,
        }
    }

    /// An uncalibrated fisheye input with a prior taken at 1280 x 800, read
    /// as the node reads it.
    fn prior_input(json: &str) -> CameraCalibration {
        serde_json::from_str(json).expect("a camera calibration")
    }

    /// The self-calibration's prior: the input's prior at the frame's size,
    /// with the defaults of its sigmas, and only when its lens is the one
    /// the self-calibration estimates.
    #[test]
    fn a_prior_is_scaled_to_the_frame_when_its_lens_is_estimated() {
        let input = prior_input(
            r#"{"lens": "fisheye", "fx": 0, "fy": 0,
                "prior": {"fx": 566.0, "fy": 565.0, "cx": 627.0, "cy": 352.0,
                          "k1": -0.0156, "width": 1280, "height": 800}}"#,
        );
        let lens = Some(eidos_calibration::LensModel::Fisheye);
        let prior = self_cal_prior(Some(&input), lens, 640, 400)
            .expect("a prior")
            .expect("the prior is used");
        let k = prior.calibration.intrinsics;
        assert!(
            (k.fx - 283.0).abs() < 1e-9 && (k.cx - 313.5).abs() < 1e-9,
            "{k:?}"
        );
        assert!(
            (k.fy - 282.5).abs() < 1e-9 && (k.cy - 176.0).abs() < 1e-9,
            "{k:?}"
        );
        assert_eq!(prior.calibration.distortion.k1, -0.0156);
        assert_eq!(prior.focal_sigma, 0.05);
        assert_eq!(prior.principal_sigma, [0.02 * 640.0, 0.02 * 400.0]);
        assert_eq!(prior.distortion_sigma, 0.05);

        let pinhole = Some(eidos_calibration::LensModel::Pinhole);
        assert!(
            self_cal_prior(Some(&input), pinhole, 640, 400)
                .unwrap()
                .is_none()
        );
        assert!(
            self_cal_prior(Some(&input), None, 640, 400)
                .unwrap()
                .is_none()
        );
    }

    /// A calibrated camera, or a prior without focal lengths, has no prior
    /// for the self-calibration to use; a prior with a zero sigma is an error.
    #[test]
    fn a_calibrated_camera_or_a_broken_prior_gives_no_prior() {
        let lens = Some(eidos_calibration::LensModel::Fisheye);
        let calibrated = prior_input(
            r#"{"lens": "fisheye", "fx": 500, "fy": 500, "cx": 320, "cy": 200,
                "width": 640, "height": 400,
                "prior": {"fx": 566.0, "fy": 565.0, "cx": 627.0, "cy": 352.0}}"#,
        );
        assert!(
            self_cal_prior(Some(&calibrated), lens, 640, 400)
                .unwrap()
                .is_none()
        );
        let no_focal = prior_input(r#"{"lens": "fisheye", "prior": {"cx": 627.0}}"#);
        assert!(self_cal_prior(Some(&no_focal), lens, 640, 400).is_err());
        let zero_sigma = prior_input(
            r#"{"lens": "fisheye", "prior": {"fx": 566.0, "fy": 565.0, "sigma": 0.0}}"#,
        );
        assert!(self_cal_prior(Some(&zero_sigma), lens, 640, 400).is_err());
    }

    fn field<'a>(value: &'a Value, name: &str) -> &'a Value {
        match value {
            Value::Struct(fields) => &fields.iter().find(|f| f.name == name).expect(name).value,
            other => panic!("not a struct: {other:?}"),
        }
    }

    /// `weak` is absent (unit) without a weak candidate, and carries the
    /// candidate's fields with it; the type declares it optional.
    #[test]
    fn map_pose_exposes_the_weak_candidate() {
        let absent = MapPose::default().to_value();
        assert!(matches!(field(&absent, "weak"), Value::Unit));
        let weak = mapping::WeakPose {
            reference_from_camera: se3_identity_pose(),
            covariance: [[0.0; 6]; 6],
            sigma: eidos_estimation::PoseSigma {
                position_m: [0.3, 0.3, 0.3],
                rotation_deg: [1.0, 1.0, 1.0],
            },
            source: "lone small tag, not mapped",
            tag: 7,
            side_px: 22.0,
            view_deg: 61.0,
            rms_px: 0.8,
            rig: None,
        };
        let pose = MapPose {
            weak: Some(weak),
            ..MapPose::default()
        }
        .to_value();
        let value = field(&pose, "weak");
        assert!(matches!(field(value, "tag"), Value::Int(7)));
        assert!(
            matches!(field(value, "source"), Value::String(s) if s == "lone small tag, not mapped")
        );
        assert!(matches!(field(value, "side_px"), Value::Float(v) if *v == 22.0));
        let declared = MapPose::type_expr();
        let TypeExpr::Struct(fields) = declared else {
            panic!("map_pose is a struct")
        };
        let weak_ty = &fields.iter().find(|f| f.name == "weak").expect("weak").ty;
        assert!(matches!(weak_ty, TypeExpr::Optional(_)));
    }

    /// `weak.rig` has the shape of `pose.rig`: the rig's pose and the camera's
    /// covariance when the rig's offset is configured, else the identity with
    /// no covariance.
    #[test]
    fn map_pose_weak_carries_the_rig_pose() {
        let weak = |rig| mapping::WeakPose {
            reference_from_camera: se3_identity_pose(),
            covariance: [[0.25; 6]; 6],
            sigma: eidos_estimation::PoseSigma {
                position_m: [0.5, 0.5, 0.5],
                rotation_deg: [2.0, 2.0, 2.0],
            },
            source: "small tags, not mapped",
            tag: 3,
            side_px: 20.0,
            view_deg: 40.0,
            rms_px: 0.6,
            rig,
        };
        let rig_of = |value: &Value| field(field(value, "weak"), "rig").clone();
        let with = MapPose {
            weak: Some(weak(Some(mapping::RigPose {
                reference_from_rig: se3_identity_pose(),
                covariance: [[0.25; 6]; 6],
            }))),
            ..MapPose::default()
        }
        .to_value();
        let Value::Struct(fields) = rig_of(&with) else {
            panic!("rig is a struct")
        };
        assert_eq!(fields.len(), 2);
        assert!(matches!(field(&rig_of(&with), "covariance"), Value::List(c) if c.len() == 36));
        let without = MapPose {
            weak: Some(weak(None)),
            ..MapPose::default()
        }
        .to_value();
        assert!(matches!(field(&rig_of(&without), "covariance"), Value::List(c) if c.is_empty()));
        let TypeExpr::Struct(pose_fields) = MapPose::type_expr() else {
            panic!("map_pose is a struct")
        };
        let weak_ty = &pose_fields
            .iter()
            .find(|f| f.name == "weak")
            .expect("weak")
            .ty;
        let TypeExpr::Optional(inner) = weak_ty else {
            panic!("weak is optional")
        };
        let TypeExpr::Struct(weak_fields) = inner.as_ref() else {
            panic!("weak is a struct")
        };
        assert!(weak_fields.iter().any(|f| f.name == "rig"));
    }

    fn se3_identity_pose() -> Se3Transform {
        eidos_calibration::se3_identity()
    }

    /// The self-calibration's lens: the config's when it fixes one, else the
    /// hint of an uncalibrated calibration input, else chosen from the views.
    #[test]
    fn self_cal_lens_takes_the_config_or_the_hint() {
        let uncalibrated = CameraCalibration {
            lens: crate::aruco::Lens::Fisheye,
            width: 1280,
            height: 800,
            ..CameraCalibration::default()
        };
        let calibrated = CameraCalibration {
            fx: 566.0,
            fy: 565.0,
            ..uncalibrated
        };
        let with = |lens_model| MappingConfig {
            lens_model,
            ..MappingConfig::default()
        };
        let model = eidos_calibration::LensModel::Fisheye;
        let unknown = CameraCalibration {
            lens: crate::aruco::Lens::Unknown,
            ..uncalibrated
        };
        assert_eq!(self_cal_lens(&with(LensSetting::Auto), None), None);
        assert_eq!(
            self_cal_lens(&with(LensSetting::Auto), Some(&unknown)),
            None
        );
        assert_eq!(
            self_cal_lens(&with(LensSetting::Pinhole), Some(&unknown)),
            Some(eidos_calibration::LensModel::Pinhole)
        );
        assert_eq!(
            self_cal_lens(&with(LensSetting::Auto), Some(&uncalibrated)),
            Some(model)
        );
        assert_eq!(
            self_cal_lens(&with(LensSetting::Auto), Some(&calibrated)),
            None
        );
        assert_eq!(
            self_cal_lens(&with(LensSetting::Pinhole), Some(&uncalibrated)),
            Some(eidos_calibration::LensModel::Pinhole)
        );
        assert_eq!(
            self_cal_lens(&with(LensSetting::Fisheye), None),
            Some(model)
        );
    }

    /// `online_calibration` is off by default and reaches the mapper's config.
    #[test]
    fn online_calibration_reaches_the_mapper_config() {
        assert!(!MappingConfig::default().online_calibration);
        let on = MappingConfig {
            online_calibration: true,
            ..MappingConfig::default()
        };
        assert!(mapper_config(&key(on)).online_calibration);
        assert!(!mapper_config(&key(MappingConfig::default())).online_calibration);
    }
}
