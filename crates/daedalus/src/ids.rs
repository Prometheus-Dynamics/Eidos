//! Full ids (`eidos:` plus the node's own id) of the nodes this crate writes
//! by hand, for graph builders that name them. The node declarations spell
//! the short id out, since `#[node(id = ...)]` takes a literal;
//! `tests/catalog.rs` checks every id here against the installed registry.
//! The generated catalog nodes are named by their catalog operation
//! (`eidos:` plus the operation's name).

pub const PYRAMID_BUILD: &str = "eidos:pyramid.build";
pub const PYRAMID_FROM_HARDWARE: &str = "eidos:pyramid.from_hardware";
pub const MASK_PREP: &str = "eidos:aruco.mask_prep";
pub const MASK_PREP_RUNS: &str = "eidos:aruco.mask_prep_runs";
pub const QUADS: &str = "eidos:aruco.quads";
pub const QUADS_FROM_RUNS: &str = "eidos:aruco.quads_from_runs";
pub const DECODE: &str = "eidos:aruco.decode";
pub const VALIDATE: &str = "eidos:aruco.validate";
pub const REFINE: &str = "eidos:aruco.refine";
pub const POSE: &str = "eidos:aruco.pose";
pub const MULTI_TAG_POSE: &str = "eidos:aruco.multi_tag_pose";
pub const TAG_MAP: &str = "eidos:aruco.tag_map";
pub const APRILTAG_POSE: &str = "eidos:detectors.apriltag_pose";
pub const APRILTAG_JSON: &str = "eidos:export.apriltag_json";
pub const TAG_OVERLAY: &str = "eidos:draw.tag_overlay";
pub const TRACK_PLAN: &str = "eidos:detectors.track_plan";
pub const TRACK_WINDOWS: &str = "eidos:detectors.track_windows";
pub const TRACK_LOSS: &str = "eidos:detectors.track_loss";
pub const TRACK_PROBATION: &str = "eidos:detectors.track_probation";
pub const TRACK_COARSE: &str = "eidos:detectors.track_coarse";
pub const TRACK_FINE_WINDOWS: &str = "eidos:detectors.track_fine_windows";
pub const TRACK_FINE_BAND: &str = "eidos:detectors.track_fine_band";
pub const TRACK_UPDATE: &str = "eidos:detectors.track_update";
pub const CALIBRATION_CAMERA: &str = "eidos:calibration.camera";
pub const PNP_SQUARE: &str = "eidos:calibration.pnp_square";
pub const PNP: &str = "eidos:calibration.pnp";
pub const PNP_RANSAC: &str = "eidos:calibration.pnp_ransac";
pub const PNP_REFINE: &str = "eidos:calibration.pnp_refine";
pub const DETECT_POINTS: &str = "eidos:features.detect_points";
pub const FEATURE_DETECT: &str = "eidos:features.detect";
pub const FEATURE_TRACK: &str = "eidos:features.track";
pub const SIM3_POSE_GRAPH: &str = "eidos:estimation.sim3_pose_graph";
pub const LIVE_MAP: &str = "eidos:mapping.live_map";
pub const VO_POSE: &str = "eidos:mapping.vo_pose";
pub const TAG_FUSE: &str = "eidos:mapping.tag_fuse";
pub const MAP_UPDATE: &str = "eidos:mapping.map_update";
pub const DENSE_MAP: &str = "eidos:dense.map";
pub const DEPTH_STEREO: &str = "eidos:depth.stereo";
pub const DEPTH_RECTIFY: &str = "eidos:depth.rectify";
pub const DEPTH_STEREO_MATCH: &str = "eidos:depth.stereo_match";
pub const DEPTH_MONO_SWEEP: &str = "eidos:depth.mono_sweep";
pub const DEPTH_FILTER: &str = "eidos:depth.filter";
pub const DEPTH_TO_POINTS: &str = "eidos:depth.to_points";
pub const MAP_JSON: &str = "eidos:export.map_json";
pub const DEPTH_JSON: &str = "eidos:export.depth_json";
pub const MESH_JSON: &str = "eidos:export.mesh_json";
pub const STEREO_SPLIT_SBS: &str = "eidos:stereo.split_sbs";
pub const LOCALIZATION_IMU_FUSE: &str = "eidos:localization.imu_fuse";
pub const LOCALIZATION_MULTI_POSE_FUSE: &str = "eidos:localization.multi_pose_fuse";
pub const LOCALIZATION_IMU_ATTITUDE: &str = "eidos:localization.imu_attitude";
pub const ML_YOLO_DETECT: &str = "eidos:ml.yolo_detect";
pub const ML_CLASSIFY: &str = "eidos:ml.classify";
pub const ML_DEPTH: &str = "eidos:ml.depth";
pub const ML_INFER: &str = "eidos:ml.infer";
pub const DETECTIONS_2D_JSON: &str = "eidos:export.detections_2d_json";
pub const LED_PLAY: &str = "eidos:led.play";

/// Every id above.
pub const ALL: &[&str] = &[
    PYRAMID_BUILD,
    PYRAMID_FROM_HARDWARE,
    MASK_PREP,
    MASK_PREP_RUNS,
    QUADS,
    QUADS_FROM_RUNS,
    DECODE,
    VALIDATE,
    REFINE,
    POSE,
    MULTI_TAG_POSE,
    TAG_MAP,
    APRILTAG_POSE,
    APRILTAG_JSON,
    TAG_OVERLAY,
    TRACK_PLAN,
    TRACK_WINDOWS,
    TRACK_LOSS,
    TRACK_PROBATION,
    TRACK_COARSE,
    TRACK_FINE_WINDOWS,
    TRACK_FINE_BAND,
    TRACK_UPDATE,
    CALIBRATION_CAMERA,
    PNP_SQUARE,
    PNP,
    PNP_RANSAC,
    PNP_REFINE,
    DETECT_POINTS,
    FEATURE_DETECT,
    FEATURE_TRACK,
    SIM3_POSE_GRAPH,
    LIVE_MAP,
    VO_POSE,
    TAG_FUSE,
    MAP_UPDATE,
    DENSE_MAP,
    DEPTH_STEREO,
    DEPTH_RECTIFY,
    DEPTH_STEREO_MATCH,
    DEPTH_MONO_SWEEP,
    DEPTH_FILTER,
    DEPTH_TO_POINTS,
    MAP_JSON,
    DEPTH_JSON,
    MESH_JSON,
    STEREO_SPLIT_SBS,
    LOCALIZATION_IMU_FUSE,
    LOCALIZATION_MULTI_POSE_FUSE,
    LOCALIZATION_IMU_ATTITUDE,
    ML_YOLO_DETECT,
    ML_CLASSIFY,
    ML_DEPTH,
    ML_INFER,
    DETECTIONS_2D_JSON,
    LED_PLAY,
];
