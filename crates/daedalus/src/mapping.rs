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
//! other two is connected (`rejected` may be left out and counts as none;
//! without `refined_corners` the mapper reads the detections' own refined
//! corners, else their sub-pixel corners).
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

use eidos_frame::BorrowedLuma;
use std::sync::Arc;

use daedalus::host::HostValue;
use daedalus::prelude::{NodeConfig, WireForm, node};
use daedalus_cpu_author::Fault;
use daedalus_types::{
    Code, Error as TypeError, FromLiteral, Literal, TypeExpr, TypeKey, Typed, Variant,
};
use eidos_calibration::{Se3Transform, se3_quaternion};
use eidos_core::{EidosError, FrameEntry, FrameRef, MemoryKind};
use eidos_detectors::aruco::TrackedTagOutput;
use eidos_mapping as mapping;
use serde::{Deserialize, Serialize};

use crate::aruco::Dictionary;
use crate::frames::{StyxFrame, foreign_entry, read_frame};
use crate::pyramid::PyramidBuilderState;
use crate::retry::Retry;
use crate::support::{OutputPool, frame_size, node_error, pass_advanced, pass_of};
use crate::types::{
    Bytes, CameraCalibration, CameraExtrinsics, Detections, FrameStamp, KnownTagPoses,
    RefinedCorners, RejectedMarkers,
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
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, WireForm, Serialize, Deserialize)]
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

impl LensSetting {
    /// Ordered list of supported lens settings (`one_of:...`) for `PortRule::policy`.
    pub const CHOICES_POLICY: &'static str = "one_of:auto,pinhole,fisheye";
}

impl Typed for LensSetting {
    const KEY: TypeKey = TypeKey::new("eidos:lens_setting");
    const EXPR: TypeExpr = TypeExpr::Enum(&[
        Variant {
            name: "auto",
            payload: None,
        },
        Variant {
            name: "pinhole",
            payload: None,
        },
        Variant {
            name: "fisheye",
            payload: None,
        },
    ]);
}

impl FromLiteral for LensSetting {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        let name = match value {
            Literal::Str(s) | Literal::Enum(s, None) => *s,
            _ => {
                return Err(TypeError::new(
                    Code::InvalidLiteral,
                    "expected \"auto\", \"pinhole\", or \"fisheye\"",
                ));
            }
        };
        match name.to_ascii_lowercase().as_str() {
            "auto" => Ok(Self::Auto),
            "pinhole" => Ok(Self::Pinhole),
            "fisheye" => Ok(Self::Fisheye),
            _ => Err(TypeError::new(
                Code::InvalidLiteral,
                "unknown LensSetting variant",
            )),
        }
    }
}

/// Settings of `mapping.live_map`: the tags, the tracker's knobs, the
/// snapshot rate and the calibration length.
///
/// Self-calibration refits run only when no calibration is supplied (the
/// `calibration` input unconnected): supply one to turn them off. A refit that
/// fails is tried again after a backoff capped at 8 s, never given up.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig)]
pub struct MappingConfig {
    #[port(
        default = 0.1651,
        min = 0.001,
        max = 10.0,
        step = 0.0001,
        description = "Side of the tags, in metres (the outer black border).",
        label = "Tag size",
        unit = "m",
        group = "Tags",
        advanced = false
    )]
    pub tag_size_m: f64,
    #[port(
        default = "apriltag_36h11",
        description = "Tag family the internal detector looks for (used without detections).",
        label = "Tag family",
        group = "Tags",
        policy = "one_of:apriltag_36h11,apriltag_16h5,apriltag_25h9,apriltag_36h10,aruco_4x4_50,aruco_4x4_100,aruco_4x4_250,aruco_4x4_1000,aruco_5x5_50,aruco_5x5_100,aruco_5x5_250,aruco_5x5_1000,aruco_6x6_50,aruco_6x6_100,aruco_6x6_250,aruco_6x6_1000,aruco_7x7_50,aruco_7x7_100,aruco_7x7_250,aruco_7x7_1000,aruco_original,aruco_mip_36h12",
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
        policy = "one_of:auto,pinhole,fisheye",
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
    #[port(
        default = 0,
        min = 0,
        max = 1000000000,
        description = "Start the map over at each new pass of a looping replay camera: a frame whose sequence divided by this is a higher pass than the last one restarts the mapper (a new epoch, bootstrapping). A pass is N consecutive sequence numbers. 0: never restart.",
        label = "Restart every",
        unit = "frames",
        group = "Calibration",
        advanced = true
    )]
    pub restart_every_frames: u64,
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
            restart_every_frames: 0,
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
    /// The mapper's own count of the frames it was given.
    pub frame: u64,
    /// The source frame's capture time, `CLOCK_MONOTONIC` nanoseconds (its
    /// [`crate::types::FrameStamp::timestamp_ns`]): what pairs the pose with
    /// its frame.
    pub t_ns: i64,
    /// The camera's frame sequence ([`crate::types::FrameStamp::sequence`]),
    /// for counting dropped frames.
    pub sequence: u64,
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
    /// The feature tracks the mapper follows in this frame
    /// ([`mapping::FrameOutput::tracked`]): each track's stable id and its
    /// pixel in this frame, in full-size input image coordinates. Empty when
    /// the mapper did not run on the frame.
    pub features: Vec<mapping::TrackedFeature>,
    /// The motion prediction of a coasting frame
    /// ([`mapping::FrameOutput::predicted`]): where the camera is expected
    /// to be, with the frames since the last committed pose. `None` on every
    /// other frame. Never a measurement: `estimate` is `None` when it is set.
    pub predicted: Option<mapping::PredictedPose>,
}

impl MapPose {
    /// What the frame's pose rests on, as `map_json` and the host value name
    /// it: `tags`, `tags_and_features` or `features` for a committed pose,
    /// `prediction` for a coasting frame's motion prediction, `None` with
    /// neither.
    pub fn pose_from(&self) -> Option<&'static str> {
        match (&self.estimate, &self.predicted) {
            (Some(estimate), _) => Some(match estimate.pose_from {
                mapping::PoseFrom::Tags => "tags",
                mapping::PoseFrom::TagsAndFeatures => "tags_and_features",
                mapping::PoseFrom::Features => "features",
            }),
            (None, Some(_)) => Some("prediction"),
            (None, None) => None,
        }
    }
}

impl Default for MapPose {
    fn default() -> Self {
        Self {
            frame: 0,
            t_ns: 0,
            sequence: 0,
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
            features: Vec::new(),
            predicted: None,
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

fn entry(name: &str, value: HostValue) -> (String, HostValue) {
    (name.to_owned(), value)
}

fn bytes_val(v: Vec<u8>) -> HostValue {
    HostValue::List(
        v.into_iter()
            .map(|b| HostValue::Int(i64::from(b)))
            .collect(),
    )
}

pub(crate) fn pose_value(pose: &Se3Transform) -> HostValue {
    let q = se3_quaternion(pose);
    let t = pose.translation;
    HostValue::Struct(vec![
        entry(
            "translation",
            HostValue::Struct(vec![
                entry("x", HostValue::Float(t.x)),
                entry("y", HostValue::Float(t.y)),
                entry("z", HostValue::Float(t.z)),
            ]),
        ),
        entry(
            "rotation",
            HostValue::Struct(vec![
                entry("w", HostValue::Float(q.w)),
                entry("x", HostValue::Float(q.x)),
                entry("y", HostValue::Float(q.y)),
                entry("z", HostValue::Float(q.z)),
            ]),
        ),
    ])
}

/// The identity pose, for a rig pose that is not there.
fn identity_pose_value() -> HostValue {
    HostValue::Struct(vec![
        entry(
            "translation",
            HostValue::Struct(vec![
                entry("x", HostValue::Float(0.0)),
                entry("y", HostValue::Float(0.0)),
                entry("z", HostValue::Float(0.0)),
            ]),
        ),
        entry(
            "rotation",
            HostValue::Struct(vec![
                entry("w", HostValue::Float(1.0)),
                entry("x", HostValue::Float(0.0)),
                entry("y", HostValue::Float(0.0)),
                entry("z", HostValue::Float(0.0)),
            ]),
        ),
    ])
}

fn floats(values: &[f64]) -> HostValue {
    HostValue::List(values.iter().map(|v| HostValue::Float(*v)).collect())
}

fn covariance_value(cov: &[[f64; 6]; 6]) -> HostValue {
    HostValue::List(
        cov.iter()
            .flat_map(|row| row.iter())
            .map(|v| HostValue::Float(*v))
            .collect(),
    )
}

fn posed_frame_value(p: &mapping::PosedFrame) -> HostValue {
    HostValue::Struct(vec![
        entry("frame", HostValue::Int(p.frame as i64)),
        entry("pose", pose_value(&p.pose)),
        entry(
            "sigma",
            HostValue::Struct(vec![
                entry("position_m", floats(&p.sigma.position_m)),
                entry("rotation_deg", floats(&p.sigma.rotation_deg)),
            ]),
        ),
        entry("keyframe", HostValue::Bool(p.keyframe)),
    ])
}

fn tag_value(tag: &mapping::TagRecord) -> HostValue {
    HostValue::Struct(vec![
        entry("id", HostValue::Int(i64::from(tag.id))),
        entry("pose", pose_value(&tag.pose)),
        entry("placed", HostValue::Int(tag.placed as i64)),
        entry("placement_covariance", covariance_value(&tag.covariance)),
    ])
}

/// The packed point buffer; `summary` counts and bounds come first so an
/// inspection shows them without the bytes.
fn points_value(points: &mapping::PointBuffer) -> HostValue {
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
    HostValue::Struct(vec![
        entry("count", HostValue::Int(points.len() as i64)),
        entry("min_xyz", floats(&min)),
        entry("max_xyz", floats(&max)),
        entry(
            "ids",
            bytes_val(points.ids.iter().flat_map(|v| v.to_le_bytes()).collect()),
        ),
        entry(
            "xyz",
            bytes_val(points.xyz.iter().flat_map(|v| v.to_le_bytes()).collect()),
        ),
        entry(
            "observations",
            bytes_val(
                points
                    .observations
                    .iter()
                    .flat_map(|v| v.to_le_bytes())
                    .collect(),
            ),
        ),
        entry("grey", bytes_val(points.grey.clone())),
    ])
}

impl Typed for MapPoints {
    const KEY: TypeKey = TypeKey::new(MAP_POINTS_TYPE_KEY);
    const EXPR: TypeExpr = crate::wire_forms::POINT_BUFFER_EXPR;
}

impl MapPoints {
    pub fn to_host_value(&self) -> HostValue {
        points_value(&self.points)
    }
}

fn weak_pose_value(weak: &mapping::WeakPose) -> HostValue {
    HostValue::Struct(vec![
        entry(
            "reference_from_camera",
            pose_value(&weak.reference_from_camera),
        ),
        entry("covariance", covariance_value(&weak.covariance)),
        entry(
            "sigma",
            HostValue::Struct(vec![
                entry("position_m", floats(&weak.sigma.position_m)),
                entry("rotation_deg", floats(&weak.sigma.rotation_deg)),
            ]),
        ),
        entry("source", HostValue::Text(weak.source.to_owned())),
        entry("tag", HostValue::Int(i64::from(weak.tag))),
        entry("side_px", HostValue::Float(weak.side_px)),
        entry("view_deg", HostValue::Float(weak.view_deg)),
        entry("rms_px", HostValue::Float(weak.rms_px)),
        entry("rig", rig_value(weak.rig.as_ref())),
    ])
}

/// The rig's pose (`rig` of a pose or a weak candidate); the identity with no
/// covariance when the rig's offset is not configured.
fn rig_value(rig: Option<&mapping::RigPose>) -> HostValue {
    match rig {
        Some(rig) => HostValue::Struct(vec![
            entry("reference_from_rig", pose_value(&rig.reference_from_rig)),
            entry("covariance", covariance_value(&rig.covariance)),
        ]),
        None => HostValue::Struct(vec![
            entry("reference_from_rig", identity_pose_value()),
            entry("covariance", HostValue::List(Vec::new())),
        ]),
    }
}

fn pose_estimate_value(estimate: &mapping::PoseEstimate) -> HostValue {
    let hypotheses = HostValue::Struct(vec![
        entry("count", HostValue::Int(estimate.hypotheses.len() as i64)),
        entry("chosen", HostValue::Int(estimate.chosen as i64)),
        entry("why", HostValue::Text(estimate.why.clone())),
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
    HostValue::Struct(vec![
        entry(
            "reference_from_camera",
            pose_value(&estimate.reference_from_camera),
        ),
        entry("covariance", covariance_value(&estimate.covariance)),
        entry(
            "sigma",
            HostValue::Struct(vec![
                entry("position_m", floats(&estimate.sigma.position_m)),
                entry("rotation_deg", floats(&estimate.sigma.rotation_deg)),
            ]),
        ),
        entry("source", HostValue::Text(estimate.source.to_owned())),
        entry("rms_px", HostValue::Float(estimate.rms_px)),
        entry("points", HostValue::Int(estimate.points as i64)),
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

impl Typed for MapPose {
    const KEY: TypeKey = TypeKey::new(MAP_POSE_TYPE_KEY);
    const EXPR: TypeExpr = crate::wire_forms::MAP_POSE_EXPR;
}

impl MapPose {
    pub fn to_host_value(&self) -> HostValue {
        // A pose that is not there reads as the identity with `valid: false`,
        // so the shape never changes.
        let pose = match &self.estimate {
            Some(estimate) => pose_estimate_value(estimate),
            None => HostValue::Struct(vec![]),
        };
        HostValue::Struct(vec![
            entry("frame", HostValue::Int(self.frame as i64)),
            entry("t_ns", HostValue::Int(self.t_ns)),
            entry("sequence", HostValue::Int(self.sequence as i64)),
            entry("state", HostValue::Text(self.state.to_owned())),
            entry("reason", HostValue::Text(self.reason.clone())),
            entry("valid", HostValue::Bool(self.estimate.is_some())),
            entry("pose", pose),
            // Unit (absent) when the frame has no weak candidate.
            entry(
                "weak",
                self.weak.as_ref().map_or(HostValue::Unit, weak_pose_value),
            ),
            entry(
                "calibration",
                HostValue::Struct(vec![
                    entry("estimated", HostValue::Bool(self.calibration.estimated)),
                    entry("rms_px", HostValue::Float(self.calibration.rms_px)),
                    entry("views", HostValue::Int(self.calibration.views as i64)),
                    entry("frames", HostValue::Int(self.calibration.frames as i64)),
                    entry(
                        "revision",
                        HostValue::Int(i64::from(self.calibration.revision)),
                    ),
                    entry("converged", HostValue::Bool(self.calibration.converged)),
                    entry("width", HostValue::Int(self.calibration.width as i64)),
                    entry("height", HostValue::Int(self.calibration.height as i64)),
                    entry(
                        "model",
                        HostValue::Text(camera_model(self.camera.as_ref()).to_owned()),
                    ),
                    entry(
                        "fx",
                        HostValue::Float(camera_value(self.camera.as_ref(), |c| c.intrinsics.fx)),
                    ),
                    entry(
                        "fy",
                        HostValue::Float(camera_value(self.camera.as_ref(), |c| c.intrinsics.fy)),
                    ),
                    entry(
                        "cx",
                        HostValue::Float(camera_value(self.camera.as_ref(), |c| c.intrinsics.cx)),
                    ),
                    entry(
                        "cy",
                        HostValue::Float(camera_value(self.camera.as_ref(), |c| c.intrinsics.cy)),
                    ),
                    entry(
                        "distortion",
                        floats(&camera_distortion(self.camera.as_ref())),
                    ),
                ]),
            ),
            entry(
                "alignment",
                HostValue::Struct(vec![
                    entry("aligned", HostValue::Bool(self.alignment.aligned)),
                    entry(
                        "matched_tags",
                        HostValue::Int(self.alignment.matched_tags as i64),
                    ),
                    entry("residual_m", HostValue::Float(self.alignment.residual_m)),
                ]),
            ),
            entry(
                "features",
                HostValue::List(
                    self.features
                        .iter()
                        .map(|f| {
                            HostValue::Struct(vec![
                                entry("id", HostValue::Int(i64::from(f.id))),
                                entry("u", HostValue::Float(f64::from(f.u))),
                                entry("v", HostValue::Float(f64::from(f.v))),
                            ])
                        })
                        .collect(),
                ),
            ),
            // Unit (absent) when the frame has neither a pose nor a prediction.
            entry(
                "pose_from",
                self.pose_from()
                    .map_or(HostValue::Unit, |name| HostValue::Text(name.to_owned())),
            ),
            // Unit (absent) except on a coasting frame.
            entry(
                "predicted",
                self.predicted.as_ref().map_or(HostValue::Unit, |p| {
                    HostValue::Struct(vec![
                        entry(
                            "reference_from_camera",
                            pose_value(&p.reference_from_camera),
                        ),
                        entry("rig", p.rig.as_ref().map_or(HostValue::Unit, pose_value)),
                        entry(
                            "frames_since_pose",
                            HostValue::Int(p.frames_since_pose as i64),
                        ),
                    ])
                }),
            ),
        ])
    }
}

fn delta_content_values(delta: &MapDelta) -> Vec<(String, HostValue)> {
    vec![
        entry("points", points_value(&delta.points.points)),
        entry(
            "removed_point_ids",
            HostValue::List(
                delta
                    .removed_point_ids
                    .iter()
                    .map(|id| HostValue::Int(i64::from(*id)))
                    .collect(),
            ),
        ),
        entry(
            "keyframes",
            HostValue::List(delta.keyframes.iter().map(posed_frame_value).collect()),
        ),
        entry(
            "poses",
            HostValue::List(delta.poses.iter().map(posed_frame_value).collect()),
        ),
        entry(
            "tags",
            HostValue::List(delta.tags.iter().map(tag_value).collect()),
        ),
        entry(
            "loop_corrections",
            HostValue::List(
                delta
                    .loop_corrections
                    .iter()
                    .map(|c| {
                        HostValue::Struct(vec![
                            entry("from", HostValue::Int(c.from as i64)),
                            entry("to", HostValue::Int(c.to as i64)),
                            entry("miss_m", HostValue::Float(c.miss_m)),
                            entry(
                                "moved",
                                HostValue::List(
                                    c.moved
                                        .iter()
                                        .map(|m| {
                                            HostValue::Struct(vec![
                                                entry("frame", HostValue::Int(m.frame as i64)),
                                                entry("from", pose_value(&m.from)),
                                                entry("to", pose_value(&m.to)),
                                                entry("scale", HostValue::Float(m.scale)),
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

impl Typed for MapDelta {
    const KEY: TypeKey = TypeKey::new(MAP_DELTA_TYPE_KEY);
    const EXPR: TypeExpr = crate::wire_forms::MAP_DELTA_EXPR;
}

impl MapDelta {
    pub fn to_host_value(&self) -> HostValue {
        let mut fields = vec![
            entry("run_id", HostValue::Int(self.run_id as i64)),
            entry("seq", HostValue::Int(self.seq as i64)),
        ];
        fields.extend(delta_content_values(self));
        HostValue::Struct(fields)
    }
}

impl Typed for MapDeltaLog {
    const KEY: TypeKey = TypeKey::new(MAP_DELTA_LOG_TYPE_KEY);
    const EXPR: TypeExpr = crate::wire_forms::MAP_DELTA_LOG_EXPR;
}

impl MapDeltaLog {
    pub fn to_host_value(&self) -> HostValue {
        let mut fields = vec![
            entry("run_id", HostValue::Int(self.run_id as i64)),
            entry("from_seq", HostValue::Int(self.from_seq as i64)),
            entry("to_seq", HostValue::Int(self.to_seq as i64)),
            entry("truncated", HostValue::Bool(self.truncated)),
            entry("count", HostValue::Int(self.count as i64)),
        ];
        fields.extend(delta_content_values(&self.changes));
        HostValue::Struct(fields)
    }
}

impl Typed for MapSnapshot {
    const KEY: TypeKey = TypeKey::new(MAP_SNAPSHOT_TYPE_KEY);
    const EXPR: TypeExpr = crate::wire_forms::MAP_SNAPSHOT_EXPR;
}

impl MapSnapshot {
    pub fn to_host_value(&self) -> HostValue {
        let s = &self.snapshot;
        HostValue::Struct(vec![
            entry("seq", HostValue::Int(s.seq as i64)),
            entry("run_id", HostValue::Int(s.run_id as i64)),
            entry("tag_size_m", HostValue::Float(s.tag_size_m)),
            entry("aligned", HostValue::Bool(s.alignment.aligned)),
            entry("estimated", HostValue::Bool(s.calibration.estimated)),
            entry(
                "keyframes",
                HostValue::List(
                    s.keyframes
                        .iter()
                        .map(|f| HostValue::Int(*f as i64))
                        .collect(),
                ),
            ),
            entry(
                "keyframe_poses",
                HostValue::List(s.keyframe_poses.iter().map(posed_frame_value).collect()),
            ),
            entry("points", points_value(&s.points)),
            entry(
                "tags",
                HostValue::List(s.tags.iter().map(tag_value).collect()),
            ),
        ])
    }
}

fn sim3_value(t: &eidos_calibration::Sim3Transform) -> HostValue {
    let q = eidos_calibration::quaternion_from_rotation_matrix(t.rotation);
    let d = t.translation;
    HostValue::Struct(vec![
        entry("scale", HostValue::Float(t.scale)),
        entry(
            "rotation",
            HostValue::Struct(vec![
                entry("w", HostValue::Float(q.w)),
                entry("x", HostValue::Float(q.x)),
                entry("y", HostValue::Float(q.y)),
                entry("z", HostValue::Float(q.z)),
            ]),
        ),
        entry(
            "translation",
            HostValue::Struct(vec![
                entry("x", HostValue::Float(d.x)),
                entry("y", HostValue::Float(d.y)),
                entry("z", HostValue::Float(d.z)),
            ]),
        ),
    ])
}

impl Typed for MapTrajectory {
    const KEY: TypeKey = TypeKey::new(MAP_TRAJECTORY_TYPE_KEY);
    const EXPR: TypeExpr = crate::wire_forms::MAP_TRAJECTORY_EXPR;
}

impl MapTrajectory {
    pub fn to_host_value(&self) -> HostValue {
        HostValue::Struct(vec![
            entry("run_id", HostValue::Int(self.run_id as i64)),
            entry("epoch", HostValue::Int(self.epoch as i64)),
            entry("from_seq", HostValue::Int(self.from_seq as i64)),
            entry("to_seq", HostValue::Int(self.to_seq as i64)),
            entry(
                "poses",
                HostValue::List(
                    self.changes
                        .poses
                        .iter()
                        .map(|p| {
                            HostValue::Struct(vec![
                                entry("frame", HostValue::Int(p.frame as i64)),
                                entry("pose", pose_value(&p.pose)),
                                entry(
                                    "sigma",
                                    HostValue::Struct(vec![
                                        entry("position_m", floats(&p.sigma.position_m)),
                                        entry("rotation_deg", floats(&p.sigma.rotation_deg)),
                                    ]),
                                ),
                                entry("keyframe", HostValue::Bool(p.keyframe)),
                                entry("revision", HostValue::Int(p.revision as i64)),
                            ])
                        })
                        .collect(),
                ),
            ),
            entry(
                "corrections",
                HostValue::List(
                    self.changes
                        .corrections
                        .iter()
                        .map(|c| {
                            HostValue::Struct(vec![
                                entry("epoch", HostValue::Int(self.epoch as i64)),
                                entry("from_seq", HostValue::Int(c.from_seq as i64)),
                                entry("to_seq", HostValue::Int(c.to_seq as i64)),
                                entry("transform", sim3_value(&c.transform)),
                                entry("revision", HostValue::Int(c.revision as i64)),
                            ])
                        })
                        .collect(),
                ),
            ),
        ])
    }
}

impl Typed for MapTiming {
    const KEY: TypeKey = TypeKey::new(MAP_TIMING_TYPE_KEY);
    const EXPR: TypeExpr = crate::wire_forms::MAP_TIMING_EXPR;
}

impl MapTiming {
    pub fn to_host_value(&self) -> HostValue {
        HostValue::Struct(vec![
            entry("frame", HostValue::Int(self.frame as i64)),
            entry("t_ns", HostValue::Int(self.t_ns)),
            entry("frame_ms", HostValue::Float(self.frame_ms)),
            entry("map_ms", HostValue::Float(self.map_ms)),
            entry(
                "stages",
                HostValue::List(
                    self.stages
                        .iter()
                        .map(|(name, ms)| {
                            HostValue::Struct(vec![
                                entry("name", HostValue::Text((*name).to_owned())),
                                entry("ms", HostValue::Float(*ms)),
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
fn load_mapper(key: &BuildKey, map: &Bytes) -> Result<mapping::LiveMapper, Fault> {
    mapping::LiveMapper::with_map(mapper_config(key), &mut map.bytes.as_slice()).map_err(map_error)
}

/// Starts the run over: the mapper is dropped and the next tick builds a new
/// one, which starts a new trajectory epoch (as a new build key does).
fn start_over(state: &mut MappingState, config: MappingConfig) {
    state.phase = Phase::Idle;
    // A new build is tried at once.
    state.rebuild = Retry::new();
    state.frame = 0;
    state.last_snapshot_ns = None;
    state.log = mapping::DeltaLog::new(
        config.delta_log_max_count as usize,
        config.delta_log_max_bytes as usize,
    );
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
    /// The last pass of a looping replay seen (`restart_every_frames`).
    pass: Option<u64>,
    /// The tag outputs rebuilt from the detector ports, reused across ticks.
    tags: TrackedTagOutput,
    /// Timestamp of the last snapshot, nanoseconds.
    last_snapshot_ns: Option<i64>,
    poses: OutputPool<MapPose>,
    deltas: OutputPool<MapDelta>,
    timings: OutputPool<MapTiming>,
    /// Pool-backed level-1 builder (adopts Styx `second()` when present).
    pyramid: PyramidBuilderState,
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
    /// A mapper that failed past recovery (or could not be built): rebuilt
    /// after a capped backoff (`crate::retry`), never given up.
    rebuild: Retry,
    /// Mapper failures still to inject (tests), and the mappers built.
    inject: u32,
    builds: u64,
    /// Holders of frames of another build the mapper keeps (its previous
    /// frame), reused once the mapper lets them go: no allocation per frame.
    foreign: Vec<Arc<ForeignFrame>>,
}

/// A frame of another build (a plugin's host) the mapper holds across ticks
/// ([`mapping::FrameHolder`]): the frame's `styx:frame` value (one count) and
/// its entry rebuilt from the interface record, read in place.
struct ForeignFrame {
    frame: StyxFrame,
    entry: FrameEntry,
    kind: MemoryKind,
}

impl mapping::FrameHolder for ForeignFrame {
    fn frame_ref(&self) -> Result<FrameRef<'_>, EidosError> {
        let bytes = self.frame.bytes().ok_or(EidosError::FrameNotReadable {
            residency: self.kind,
        })?;
        Ok(FrameRef::new(&self.entry, bytes, self.kind))
    }
}

/// `frame` as a frame the mapper may hold, whoever made it, copying nothing:
/// a share of its lease (as the Eidos `FrameLease` when its metadata is `()`,
/// else erased), or for a frame of another build one more count of the value
/// in a holder from `holders` (a free one is reused).
fn map_frame(
    frame: &StyxFrame,
    holders: &mut Vec<Arc<ForeignFrame>>,
) -> Result<mapping::MapFrame, EidosError> {
    if let Some(lease) = frame.lease() {
        return Ok(match lease.share().downcast::<()>() {
            Ok(lease) => mapping::MapFrame::Lease(lease),
            Err(erased) => mapping::MapFrame::Erased(erased),
        });
    }
    let (entry, kind) = foreign_entry(frame)?;
    let held = ForeignFrame {
        frame: frame.clone(),
        entry,
        kind,
    };
    let free = holders.iter().position(|h| Arc::strong_count(h) == 1);
    let holder = match free.and_then(|i| holders.get_mut(i)) {
        Some(free) => {
            // Only `holders` holds it (and no weak count is ever made).
            let slot = Arc::get_mut(free).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "a free frame holder is held elsewhere",
            })?;
            *slot = held;
            Arc::clone(free)
        }
        None => {
            let holder = Arc::new(held);
            holders.push(Arc::clone(&holder));
            holder
        }
    };
    Ok(mapping::MapFrame::Holder(holder))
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

    /// Test hook: the frames the mapper holds past their tick (its tracker's
    /// previous frame, then any deferred commit's), none before it runs.
    #[doc(hidden)]
    pub fn held_frames(&self) -> Vec<&mapping::MapFrame> {
        match &self.phase {
            Phase::Mapping { mapper, .. } => mapper.held_frames(),
            _ => Vec::new(),
        }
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
) -> Result<Arc<MapTrajectory>, Fault> {
    // The oldest tick's buffers are reused for this one; each fresh slot in the
    // ring is pre-sized for a typical window-BA correction burst so sliced BA
    // landing on any phase of the 240-tick ring never reallocates once warm.
    let mut tick = if ticks.len() >= TRAJECTORY_LOG_TICKS {
        ticks.pop_front().map(|(_, d)| d).unwrap_or_default()
    } else {
        let mut fresh = mapping::TrajectoryDelta::default();
        fresh.poses.reserve(2);
        fresh.corrections.reserve(16);
        fresh
    };
    tick.clone_from(delta);
    ticks.push_back((seq, tick));
    let ticks = &*ticks;
    pool.fill(
        || Ok::<_, Fault>(MapTrajectory::default()),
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
            Ok::<(), Fault>(())
        },
    )
}

/// The `trajectory` output of a tick without a mapper: no changes.
fn empty_trajectory(state: &mut MappingState) -> Result<Arc<MapTrajectory>, Fault> {
    let epoch = state.epoch;
    state.trajectories.fill(
        || Ok::<_, Fault>(MapTrajectory::default()),
        |out| {
            *out = MapTrajectory {
                epoch,
                ..MapTrajectory::default()
            };
            Ok::<(), Fault>(())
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
) -> Result<Option<eidos_calibration::CameraPrior>, Fault> {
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
        .map_err(|_| Fault {
            code: 1,
            reason: "invalid self-calibration camera prior",
        })?;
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

fn map_error(_error: mapping::MapError) -> Fault {
    Fault {
        code: 1,
        reason: "mapping operation failed",
    }
}

/// Copies the detector ports into `out`, the tags the mapper takes. Without
/// `detections` the mapper runs its own detector: `false`.
fn fill_tags(
    out: &mut TrackedTagOutput,
    detections: Option<&Detections>,
    rejected: Option<&RejectedMarkers>,
    refined: Option<&RefinedCorners>,
) -> Result<bool, Fault> {
    let Some(detections) = detections else {
        if rejected.is_some() || refined.is_some() {
            return Err(Fault {
                code: 1,
                reason: "rejected and refined_corners need the detections they belong to",
            });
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
    // The mapper reads one refined corner set per detection: the connected
    // `refined_corners`, else the detections' own refined, else their
    // sub-pixel corners (without any, a detection is no sighting).
    out.refined.items.clear();
    if let (Some(best), _) = detections.best_corners(refined.map(|refined| &refined.corners)) {
        out.refined.items.extend_from_slice(&best.items);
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
    stamp: FrameStamp,
    reason: String,
) -> Result<Arc<MapPose>, Fault> {
    poses.fill(
        || Ok::<_, Fault>(MapPose::default()),
        |pose| {
            pose.frame = frame;
            pose.t_ns = stamp.timestamp_ns as i64;
            pose.sequence = stamp.sequence;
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
            pose.features.clear();
            pose.predicted = None;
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
) -> Result<Arc<MapDeltaLog>, Fault> {
    log.write_to(scratch);
    logs.fill(
        || Ok::<_, Fault>(MapDeltaLog::default()),
        |out| {
            out.run_id = log.run_id();
            out.from_seq = log.from_seq();
            out.to_seq = log.to_seq();
            out.truncated = log.truncated();
            out.count = log.deltas() as u64;
            fill_delta(&mut out.changes, scratch);
            Ok::<(), Fault>(())
        },
    )
}

#[node(
    id = "eidos:mapping.live_map",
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
    frame: &StyxFrame,
    calibration: Option<&CameraCalibration>,
    detections: Option<Arc<Detections>>,
    rejected: Option<Arc<RejectedMarkers>>,
    refined_corners: Option<Arc<RefinedCorners>>,
    extrinsics: Option<&CameraExtrinsics>,
    layout: Option<&KnownTagPoses>,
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
    Fault,
> {
    let calibration = calibration.copied();
    let extrinsics = extrinsics.copied();
    let layout = layout.cloned();
    // An uncalibrated camera (`fx` or `fy` 0) is no calibration: the node
    // self-calibrates, with its lens as the hint.
    let lens = self_cal_lens(&config, calibration.as_ref());
    // The frame read in place, whoever made it (see `frames::read_frame`).
    let read = read_frame(frame).map_err(node_error)?;
    let view = read.frame_ref();
    let (width, height) = frame_size(&view);
    let prior = self_cal_prior(calibration.as_ref(), lens, width, height)?;
    let calibration = calibration.filter(CameraCalibration::is_calibrated);
    let (frame_width, frame_height) = {
        let image = BorrowedLuma::from_frame_ref(view).map_err(node_error)?;
        (image.width(), image.height())
    };
    let stamp = FrameStamp::of(frame);
    let t_ns = stamp.timestamp_ns as i64;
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
        start_over(state, config);
        state.built = Some(key);
        state.pass = None;
    }
    // A looping replay's new pass starts the map over (see `restart_every_frames`).
    if pass_advanced(
        &mut state.pass,
        pass_of(stamp.sequence, config.restart_every_frames),
    ) {
        start_over(state, config);
    }
    let key = state.built.clone().expect("built above");
    let frame_index = state.frame;
    state.frame += 1;
    let tags = external.then_some(&state.tags);

    if matches!(state.phase, Phase::Idle) && state.rebuild.due(t_ns) {
        // A new mapper starts a new trajectory, with no previous frame.
        state.builds += 1;
        state.epoch += 1;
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

    // The internal detector (no detections wired in) builds the half-size
    // level itself (on Styx `next` a frame carries no pyramid, see
    // PYRAMID-ONCE in TODO.md); with detections the calibrator does not read
    // the frame.
    if let Phase::Calibrating {
        calibrator, frames, ..
    } = &mut state.phase
    {
        let grey = BorrowedLuma::from_frame_ref(view).map_err(node_error)?;
        calibrator.observe(grey, tags, t_ns).map_err(map_error)?;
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
        let pose = pose_without_mapper(&mut state.poses, frame_index, stamp, reason)?;
        let delta = state.deltas.fill(
            || Ok::<_, Fault>(MapDelta::default()),
            |delta| {
                *delta = MapDelta::default();
                Ok::<(), Fault>(())
            },
        )?;
        let timing = state.timings.fill(
            || Ok::<_, Fault>(MapTiming::default()),
            |timing| {
                *timing = MapTiming {
                    frame: frame_index,
                    t_ns,
                    ..MapTiming::default()
                };
                Ok::<(), Fault>(())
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
        let grey = BorrowedLuma::from_frame_ref(view).map_err(node_error)?;
        calibrator.observe(grey, tags, t_ns).map_err(map_error)?;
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
    let processed = if state.inject > 0 {
        state.inject -= 1;
        Err(mapping::MapError::Internal("injected mapper fault".into()))
    } else {
        // Build (or adopt Styx `second()`) the half-size 2x2 box level in
        // state's fixed pool so `mapping.live_map` reads `styx:frame` in place
        // without a cross-plugin pyramid conversion.
        let pyramid = state.pyramid.build(frame).map_err(node_error)?;
        let held = map_frame(frame, &mut state.foreign).map_err(node_error)?;
        let input = mapping::FrameInput::held(t_ns, held);
        let input = match pyramid.trusted_box_level1() {
            Some(level) => input.with_trusted_half(level),
            None => input,
        };
        let input = match tags {
            Some(tags) => input.with_tags(tags),
            None => input,
        };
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

    let pose = state.poses.fill(
        // Room for every track the tracker keeps (it tops up to 100 past its
        // target), so `features` does not grow once warm.
        || {
            Ok::<_, Fault>(MapPose {
                features: Vec::with_capacity(config.target_tracks as usize + 100),
                ..MapPose::default()
            })
        },
        |pose| {
            pose.frame = frame_index;
            pose.t_ns = t_ns;
            pose.sequence = stamp.sequence;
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
            pose.features.clear();
            pose.features.extend_from_slice(out.tracked);
            pose.predicted = out.predicted;
            Ok::<(), Fault>(())
        },
    )?;
    let delta_in = out.delta;
    let delta = state.deltas.fill(
        || {
            let mut d = MapDelta::default();
            let pb = &mut d.points.points;
            pb.ids.reserve(256);
            pb.xyz.reserve(256 * 3);
            pb.observations.reserve(256);
            pb.grey.reserve(256);
            Ok::<_, Fault>(d)
        },
        |delta| {
            fill_delta(delta, delta_in);
            Ok::<(), Fault>(())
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
        || Ok::<_, Fault>(MapTiming::default()),
        |timing| {
            timing.frame = frame_index;
            timing.t_ns = t_ns;
            timing.frame_ms = out.total_ms;
            timing.map_ms = out.map_ms;
            timing.stages.clear();
            timing.stages.extend_from_slice(out.stage_ms);
            Ok::<(), Fault>(())
        },
    )?;

    // A save request (the rising edge of `save`) takes the map as it stands.
    let saving = save.unwrap_or(false);
    let rising = saving && !state.save_high;
    state.save_high = saving;
    let saved = if rising {
        let mut bytes = Vec::new();
        mapper.save_map(&mut bytes).map_err(|_| Fault {
            code: 1,
            reason: "saving the map failed",
        })?;
        Some(Arc::new(Bytes { bytes }))
    } else {
        None
    };
    // A mapper lost with a map it cannot relocalize against (no point, at
    // most one keyframe and one tag) is started over after this frame.
    let lost_with_empty_map = mapper.lost_with_empty_map();
    // The snapshot is taken once `out` (which borrows the mapper) is done.
    let due = config.snapshot_hz > 0.0
        && state
            .last_snapshot_ns
            .is_none_or(|last| (t_ns - last) as f64 >= 1e9 / config.snapshot_hz);
    let snapshot = if due {
        state.last_snapshot_ns = Some(t_ns);
        Some(state.snapshots.fill(
            || {
                Ok::<_, Fault>(MapSnapshot {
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
    let pose = if lost_with_empty_map {
        log_mapping("mapper lost with an empty map: starting over");
        let restart_reason = if pose.features.is_empty() {
            "waiting for features or tags"
        } else {
            "initializing: move camera slowly for parallax"
        };
        let prev = pose;
        let restarting = state.poses.fill(
            || {
                Ok::<_, Fault>(MapPose {
                    features: Vec::with_capacity(config.target_tracks as usize + 100),
                    ..MapPose::default()
                })
            },
            |out| {
                out.frame = prev.frame;
                out.t_ns = prev.t_ns;
                out.sequence = prev.sequence;
                out.state = "bootstrapping";
                out.reason.clear();
                out.reason.push_str(restart_reason);
                out.estimate = None;
                out.weak = None;
                out.camera = prev.camera;
                out.calibration = prev.calibration;
                out.alignment = prev.alignment;
                out.features.clear();
                out.features.extend_from_slice(&prev.features);
                out.predicted = None;
                Ok::<(), Fault>(())
            },
        )?;
        start_over(state, config);
        restarting
    } else {
        pose
    };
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

    fn field<'a>(value: &'a HostValue, name: &str) -> &'a HostValue {
        match value {
            HostValue::Struct(fields) => &fields.iter().find(|(k, _)| k == name).expect(name).1,
            other => panic!("not a struct: {other:?}"),
        }
    }

    /// `weak` is absent (unit) without a weak candidate, and carries the
    /// candidate's fields with it; the type declares it optional.
    #[test]
    fn map_pose_exposes_the_weak_candidate() {
        let absent = MapPose::default().to_host_value();
        assert!(matches!(field(&absent, "weak"), HostValue::Unit));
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
        .to_host_value();
        let value = field(&pose, "weak");
        assert!(matches!(field(value, "tag"), HostValue::Int(7)));
        assert!(
            matches!(field(value, "source"), HostValue::Text(s) if s == "lone small tag, not mapped")
        );
        assert!(matches!(field(value, "side_px"), HostValue::Float(v) if *v == 22.0));
        let declared = <MapPose as Typed>::EXPR;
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
        let rig_of = |value: &HostValue| field(field(value, "weak"), "rig").clone();
        let with = MapPose {
            weak: Some(weak(Some(mapping::RigPose {
                reference_from_rig: se3_identity_pose(),
                covariance: [[0.25; 6]; 6],
            }))),
            ..MapPose::default()
        }
        .to_host_value();
        let HostValue::Struct(fields) = rig_of(&with) else {
            panic!("rig is a struct")
        };
        assert_eq!(fields.len(), 2);
        assert!(matches!(field(&rig_of(&with), "covariance"), HostValue::List(c) if c.len() == 36));
        let without = MapPose {
            weak: Some(weak(None)),
            ..MapPose::default()
        }
        .to_host_value();
        assert!(
            matches!(field(&rig_of(&without), "covariance"), HostValue::List(c) if c.is_empty())
        );
        let TypeExpr::Struct(pose_fields) = <MapPose as Typed>::EXPR else {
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
        let TypeExpr::Struct(weak_fields) = *inner else {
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
