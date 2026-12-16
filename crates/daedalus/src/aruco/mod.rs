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
//! | `eidos:detectors.track_plan` | `frame` | `track` (`eidos:track_state`), `full_frame`, `windows` (`eidos:track_windows`), `probation` (`eidos:track_windows`), `search_frame`, `sliced_quads` (inactive on next until Styx row progress, B2) |
//! | `eidos:detectors.track_windows` | `frame`, `windows`, `full_quads`, `sliced_quads`, `track` (both inactive on next until B2) | `quads` |
//! | `eidos:detectors.track_probation` | `frame`, `track`, `probation` | `detections`, `rejected`, `refined_corners` |
//! | `eidos:detectors.track_loss` | `frame`, `track`, `windows`, `detections`, `refined_corners`, `probation_*` | `second_frame`, `recovery_windows`, `full_frame`, `second_pass` |
//! | `eidos:detectors.track_coarse` | `frame`, `track`, `windows`, `second_pass`, `detections`, `refined_corners`, `probation_*` | `detections`, `rejected`, `refined_corners` |
//! | `eidos:detectors.track_fine_windows` | `frame`, `track`, `windows`, `full_frame`, `detections`, `rejected`, `refined_corners` | `detections`, `rejected`, `refined_corners` |
//! | `eidos:detectors.track_fine_band` | `frame`, `track`, `windows`, `second_pass` | `detections`, `rejected`, `refined_corners` |
//! | `eidos:detectors.track_update` | `track`, `detections`, `rejected`, `refined_corners`, `second_*`, `probation_*`, `coarse_*`, `band_*`, `full_frame`, `full_rejected` | `detections`, `rejected`, `refined_corners` |
//!
//! `frame` is a Styx frame (`styx:frame`, [`crate::frames::StyxFrame`]). Mask prep runs on the
//! frame's half-size pyramid companion by default and the quad nodes
//! rescale their quads to the full frame, where decode, validation and
//! refinement read the pixels.
//!
//! The tracked groups `eidos:detectors.aruco_tracked` and
//! `eidos:detectors.apriltag_tracked` are the whole chain with tag tracking
//! (`eidos_detectors::aruco::TrackedTagDetector`) as stage nodes
//! (`detectors.track_*` around the ArUco stages, see `tracked_stages.rs`),
//! with the outputs of the detector groups.

mod decode;
mod group;
mod mask;
pub(crate) use mask::LevelSource;
mod params;
mod pose;
mod quads;
mod tag_map;
mod tracked_config;
mod tracked_stages;
mod unified;

/// Zero-allocation band executor for atomic ArUco/AprilTag stages: uses
/// Rayon's pool when built with `rayon`, otherwise inline single-threaded.
#[cfg(feature = "rayon")]
#[inline]
pub(crate) fn stage_band_executor() -> eidos_aruco::RayonBandExecutor {
    eidos_aruco::RayonBandExecutor::current_pool()
}

#[cfg(not(feature = "rayon"))]
#[inline]
pub(crate) fn stage_band_executor() -> eidos_core::InlineExecutor {
    eidos_core::InlineExecutor
}

#[cfg(feature = "dylib")]
pub(crate) use decode::compute_decision_margins;
pub use decode::{
    DECODE_NODE, DecodeConfig, DecodeState, REFINE_NODE, RefineConfig, RefineState, VALIDATE_NODE,
    ValidateConfig, ValidateState, decode, refine, validate,
};
#[cfg(feature = "dylib")]
pub(crate) use group::detector_group_records;
pub use group::{
    APRILTAG_DETECTOR_GROUP_ID, APRILTAG_TRACKED_DETECTOR_GROUP_ID, ARUCO_DETECTOR_GROUP_ID,
    ARUCO_TRACKED_DETECTOR_GROUP_ID, DetectorGroupPorts, detector_group_ports,
    register_detector_groups, tracked_group_ports, tracked_group_stages,
};
pub use mask::{
    MASK_PREP_NODE, MASK_PREP_RUNS_NODE, MaskPrepConfig, MaskPrepRunsState, MaskPrepState,
    WRONG_LEVEL_SIZE, mask_prep, mask_prep_runs,
};
pub use params::{Dictionary, InputTransferSetting, LossSearch, Sampler};
pub use pose::{
    CalibrationUncertainty, Lens, MULTI_TAG_POSE_NODE, MultiTagPoseConfig, MultiTagPoseState,
    POSE_NODE, PoseConfig, PoseState, UP_PRIOR_MAX_SKEW_NS, multi_tag_pose, pose, resolve_up_prior,
};
pub use quads::{
    QUADS_FROM_RUNS_NODE, QUADS_NODE, QuadConfig, QuadsFromRunsState, QuadsState, quads,
    quads_from_runs, rescale_quads_to_frame, subpixel_quads_to_frame,
};
pub use tag_map::{TAG_MAP_NODE, TagMapConfig, TagMapState, parse_tag_map_json, tag_map};
pub use tracked_config::TrackedGroupConfig;
pub use tracked_stages::{
    PassOutputs, TRACK_COARSE_NODE, TRACK_FINE_BAND_NODE, TRACK_FINE_WINDOWS_NODE, TRACK_LOSS_NODE,
    TRACK_PLAN_NODE, TRACK_PROBATION_NODE, TRACK_STATE_TYPE_KEY, TRACK_UPDATE_NODE,
    TRACK_WINDOWS_NODE, TRACK_WINDOWS_TYPE_KEY, TrackCoarseState, TrackFineBandState,
    TrackFineWindowsState, TrackLossState, TrackPlanState, TrackProbationState, TrackState,
    TrackUpdateState, TrackWindows, TrackWindowsConfig, TrackWindowsState, track_coarse,
    track_fine_band, track_fine_windows, track_loss, track_plan, track_probation, track_update,
    track_windows,
};
pub(crate) use unified::OverlayFramePool;
pub use unified::{
    APRILTAG_JSON_NODE, APRILTAG_POSE_NODE, AprilTagPoseConfig, AprilTagPoseState,
    TAG_OVERLAY_NODE, TagOverlayConfig, TagOverlayState, apriltag_json, apriltag_pose,
    format_apriltag_json, format_apriltag_json_with_camera_pose,
    format_apriltag_json_with_fusion_status, tag_overlay,
};

/// Full node ids of the ArUco stage nodes (and every other hand-written
/// node, [`crate::ids`]).
pub use crate::ids;
