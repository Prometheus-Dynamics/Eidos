//! The ArUco/AprilTag stages as nodes, one per stage, and the detector
//! node group.
//!
//! | Node id | Inputs | Outputs |
//! | --- | --- | --- |
//! | `eidos:aruco.mask_prep` | `frame` | `mask` (`eidos:mask`) |
//! | `eidos:aruco.mask_prep_runs` | `frame` | `runs` (`eidos:runs`) |
//! | `eidos:aruco.quads` | `mask` | `quads` (`eidos:quads`) |
//! | `eidos:aruco.quads_from_runs` | `runs` | `quads` |
//! | `eidos:aruco.decode` | `frame`, `quads` | `detections` (`eidos:detections`) |
//! | `eidos:aruco.validate` | `frame`, `detections` | `detections`, `rejected` (`eidos:rejected_markers`) |
//! | `eidos:aruco.refine` | `frame`, `detections` | `refined_corners` (`eidos:refined_corners`) |
//! | `eidos:aruco.pose` | `detections`, `refined_corners` (optional), `camera` (optional, `eidos:camera_calibration`) | `poses` (`eidos:tag_poses`), `solutions` (`eidos:tag_pose_solutions`) |
//! | `eidos:aruco.multi_tag_pose` | `detections`, `refined_corners` (optional), `known_tags` (`eidos:known_tag_poses`), `camera` (optional), `extrinsics` (optional, `eidos:camera_extrinsics`) | `camera_pose` (`eidos:multi_tag_pose`) |
//! | `eidos:detectors.tracked_detect` | `frame` | `detections`, `rejected`, `refined_corners` |
//! | `eidos:detectors.track_plan` | `frame` | `track` (`eidos:track_state`), `full_frame`, `windows` (`eidos:track_windows`), `probation` (`eidos:track_windows`), `search_frame`, `sliced_quads` |
//! | `eidos:detectors.track_windows` | `frame`, `windows`, `full_quads`, `sliced_quads`, `track` | `quads` |
//! | `eidos:detectors.track_probation` | `frame`, `track`, `probation` | `detections`, `rejected`, `refined_corners` |
//! | `eidos:detectors.track_loss` | `frame`, `track`, `windows`, `detections`, `refined_corners`, `probation_*` | `second_frame`, `recovery_windows`, `full_frame` |
//! | `eidos:detectors.track_coarse` | `frame`, `track` | `detections`, `rejected`, `refined_corners` |
//! | `eidos:detectors.track_fine_windows` | `frame`, `track`, `windows`, `full_frame`, `detections`, `rejected`, `refined_corners` | `detections`, `rejected`, `refined_corners` |
//! | `eidos:detectors.track_fine_band` | `frame`, `track`, `windows`, `second_frame` | `detections`, `rejected`, `refined_corners` |
//! | `eidos:detectors.track_update` | `track`, `detections`, `rejected`, `refined_corners`, `second_*`, `probation_*`, `coarse_*`, `band_*`, `full_frame`, `full_rejected` | `detections`, `rejected`, `refined_corners` |
//!
//! `frame` is a Styx `FrameLease` (`styx:framelease`). Mask prep runs on the
//! frame's half-size pyramid companion by default and the quad nodes
//! rescale their quads to the full frame, where decode, validation and
//! refinement read the pixels.
//!
//! `detectors.tracked_detect` is the whole chain with tag tracking in one node
//! (`eidos_detectors::aruco::TrackedTagDetector`, its track table in node
//! state). The tracked groups `eidos:detectors.aruco_tracked` and
//! `eidos:detectors.apriltag_tracked` run the same detector as stage nodes
//! (`detectors.track_*` around the ArUco stages, see `tracked_stages.rs`),
//! with the same outputs.
//!
//! With the `stage-timing` feature every stage node records its stage
//! record (sub-step times, bytes, scratch, copies) as custom node metrics;
//! see `telemetry.rs` and `docs/stage-timing.md`.

mod decode;
mod group;
mod mask;
pub(crate) use mask::{LevelSource, shared_level};
mod params;
mod pose;
mod quads;
mod sliced;
mod telemetry;
mod tracked;
mod tracked_config;
mod tracked_stages;

pub use decode::{
    DecodeConfig, DecodeNode, DecodeNodeHandle, DecodeState, RefineConfig, RefineNode,
    RefineNodeHandle, RefineState, ValidateConfig, ValidateNode, ValidateNodeHandle, ValidateState,
};
pub use group::{
    APRILTAG_DETECTOR_GROUP_ID, APRILTAG_TRACKED_DETECTOR_GROUP_ID, ARUCO_DETECTOR_GROUP_ID,
    ARUCO_TRACKED_DETECTOR_GROUP_ID, DetectorGroupPorts, detector_group_ports,
    register_detector_groups, tracked_group_ports, tracked_group_stages,
};
pub use mask::{
    MaskPrepConfig, MaskPrepNode, MaskPrepNodeHandle, MaskPrepRunsNode, MaskPrepRunsNodeHandle,
    MaskPrepRunsState, MaskPrepState,
};
pub use params::{Dictionary, LossSearch, Sampler};
pub use pose::{
    CalibrationUncertainty, Lens, MultiTagPoseConfig, MultiTagPoseNode, MultiTagPoseNodeHandle,
    MultiTagPoseState, PoseConfig, PoseNode, PoseNodeHandle, PoseState,
};
pub use quads::{
    QuadConfig, QuadsFromRunsNode, QuadsFromRunsNodeHandle, QuadsFromRunsState, QuadsNode,
    QuadsNodeHandle, QuadsState, rescale_quads_to_frame, subpixel_quads_to_frame,
};
pub use telemetry::NodeTelemetry;
pub use tracked::{TrackedDetectNode, TrackedDetectNodeHandle, TrackedDetectState};
pub use tracked_config::TrackedGroupConfig;
pub use tracked_stages::{
    PassOutputs, TRACK_STATE_TYPE_KEY, TRACK_WINDOWS_TYPE_KEY, TrackCoarseNode,
    TrackCoarseNodeHandle, TrackCoarseState, TrackFineBandNode, TrackFineBandNodeHandle,
    TrackFineBandState, TrackFineWindowsNode, TrackFineWindowsNodeHandle, TrackFineWindowsState,
    TrackLossNode, TrackLossNodeHandle, TrackLossState, TrackPlanNode, TrackPlanNodeHandle,
    TrackPlanState, TrackProbationNode, TrackProbationNodeHandle, TrackProbationState, TrackState,
    TrackUpdateNode, TrackUpdateNodeHandle, TrackUpdateState, TrackWindows, TrackWindowsNode,
    TrackWindowsNodeHandle, TrackWindowsState,
};

/// Full node ids of the ArUco stage nodes.
pub mod ids {
    pub const MASK_PREP: &str = "eidos:aruco.mask_prep";
    pub const MASK_PREP_RUNS: &str = "eidos:aruco.mask_prep_runs";
    pub const QUADS: &str = "eidos:aruco.quads";
    pub const QUADS_FROM_RUNS: &str = "eidos:aruco.quads_from_runs";
    pub const DECODE: &str = "eidos:aruco.decode";
    pub const VALIDATE: &str = "eidos:aruco.validate";
    pub const REFINE: &str = "eidos:aruco.refine";
    pub const POSE: &str = "eidos:aruco.pose";
    pub const MULTI_TAG_POSE: &str = "eidos:aruco.multi_tag_pose";
    pub const TRACKED_DETECT: &str = "eidos:detectors.tracked_detect";
    pub const TRACK_PLAN: &str = "eidos:detectors.track_plan";
    pub const TRACK_WINDOWS: &str = "eidos:detectors.track_windows";
    pub const TRACK_LOSS: &str = "eidos:detectors.track_loss";
    pub const TRACK_PROBATION: &str = "eidos:detectors.track_probation";
    pub const TRACK_COARSE: &str = "eidos:detectors.track_coarse";
    pub const TRACK_FINE_WINDOWS: &str = "eidos:detectors.track_fine_windows";
    pub const TRACK_FINE_BAND: &str = "eidos:detectors.track_fine_band";
    pub const TRACK_UPDATE: &str = "eidos:detectors.track_update";
}
