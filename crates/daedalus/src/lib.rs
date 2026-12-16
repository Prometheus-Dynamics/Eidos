//! Eidos operations as [Daedalus](https://github.com/Prometheus-Dynamics/Daedalus)
//! graph nodes.
//!
//! The optional integration of Eidos with the Daedalus graph runtime; the
//! `eidos` facade re-exports it as `eidos::daedalus` behind its `daedalus`
//! feature. No other Eidos crate depends on Daedalus.
//!
//! - [`register`] registers every hand-written `#[node]` record and every
//!   op-catalog node into a [`daedalus_registry::Registry`].
//! - [`register_serializers`] registers host inspection serializers for all
//!   Eidos hand-off types and catalog kinds into a
//!   [`daedalus::host::ValueSerializers`].
//! - [`catalog`]: a node for every operation of the op crates' catalogs
//!   (`eidos:filter.*`, `eidos:mask.*`, `eidos:contour.*`, ...), generated
//!   from their descriptors: an op added to a catalog is a node without code
//!   here.
//! - [`aruco`]: hand-written nodes for the ArUco/AprilTag stages (mask prep,
//!   candidate quads, decode, validation, sub-pixel corners, tag pose, multi-tag
//!   camera pose, tracked stages), which add pyramid levels and full-frame
//!   coordinates.
//! - [`pnp`]: calibration PnP nodes (square, general, RANSAC, refinement).
//! - [`calibration`]: camera calibration from planar targets (`calibration.camera`):
//!   views kept per frame, the coverage, and a solve with its checks.
//! - [`mapping`]: the live mapper (`mapping.live_map`): pose, map deltas and
//!   snapshots from frames, tags and features.
//! - [`dense`]: the dense reconstruction (`dense.map`): keyframe plane sweeps
//!   from the posed frames, fused into a bounded TSDF with a rate-limited mesh.
//! - [`feature_tracks`]: grid-spread corner detection (`features.detect_points`)
//!   and feature tracks with stable ids that replenish empty cells (`features.track`).
//! - [`sim3`]: the Sim(3) keyframe pose graph (`estimation.sim3_pose_graph`).
//! - [`backend`]: the compute backend a node runs on (its config's
//!   `backend`): the CPU in this build, whose GPU layer is deferred.
//! - [`types`]: the hand-off types and their type keys (`eidos:mask`,
//!   `eidos:runs`, `eidos:quads`, `eidos:detections`, ...).
//! - [`templates`]: ready-made graphs and graph documents.

pub mod aruco;
pub mod atomic_depth;
pub mod atomic_mapping;
pub mod backend;
pub mod calibration;
pub mod catalog;
pub mod dense;
pub mod faults;
pub mod feature_tracks;
pub mod frames;
pub mod ids;
pub mod led;
#[cfg(feature = "lemnos-npu")]
pub mod lemnos_npu;
pub mod localization;
pub mod mapping;
pub mod mesh_export;
pub mod ml;
pub mod ml_depth;
pub mod ml_infer;
pub mod palette;
#[cfg(feature = "dylib")]
pub mod plugin;
pub mod pnp;
pub mod pyramid;
mod retry;
pub mod sim3;
pub mod stereo_export;
mod support;
pub mod templates;
pub mod types;
mod wire_forms;

use daedalus::host::{HostValue, ValueSerializers};
use daedalus::layers::value::Value;
use daedalus_registry::{NodeRecord, RegError, Registry, SourceAt};
#[cfg(feature = "dylib")]
use daedalus_registry::{TypedParts, TypedRule};
use daedalus_types::Typed;

/// Plugin / namespace id of Eidos nodes; every node id starts with `eidos:`.
pub const PLUGIN_ID: &str = "eidos";

// The node attribute accepts a literal label. Fill the exported records from
// the shared palette instead, keeping their static lifetimes and CPU bodies.
macro_rules! palette_nodes {
    ($(&$node:path),+ $(,)?) => {
        &[$(&NodeRecord {
            decl: &daedalus_registry::NodeDecl {
                label: palette::node_label($node.decl.id),
                ..*$node.decl
            },
            ..$node
        }),+]
    };
}

/// All hand-written static [`NodeRecord`]s defined in this crate.
pub const STATIC_NODES: &[&NodeRecord] = palette_nodes![
    &pyramid::PYRAMID_BUILD_NODE,
    &pyramid::PYRAMID_FROM_HARDWARE_NODE,
    &aruco::MASK_PREP_NODE,
    &aruco::MASK_PREP_RUNS_NODE,
    &aruco::QUADS_NODE,
    &aruco::QUADS_FROM_RUNS_NODE,
    &aruco::DECODE_NODE,
    &aruco::VALIDATE_NODE,
    &aruco::REFINE_NODE,
    &aruco::POSE_NODE,
    &aruco::MULTI_TAG_POSE_NODE,
    &aruco::TAG_MAP_NODE,
    &aruco::APRILTAG_POSE_NODE,
    &aruco::APRILTAG_JSON_NODE,
    &aruco::TAG_OVERLAY_NODE,
    &aruco::TRACK_PLAN_NODE,
    &aruco::TRACK_WINDOWS_NODE,
    &aruco::TRACK_LOSS_NODE,
    &aruco::TRACK_PROBATION_NODE,
    &aruco::TRACK_COARSE_NODE,
    &aruco::TRACK_FINE_WINDOWS_NODE,
    &aruco::TRACK_FINE_BAND_NODE,
    &aruco::TRACK_UPDATE_NODE,
    &pnp::PNP_SQUARE_NODE,
    &pnp::PNP_NODE,
    &pnp::PNP_RANSAC_NODE,
    &pnp::PNP_REFINE_NODE,
    &sim3::SIM3_POSE_GRAPH_NODE,
    &feature_tracks::FEATURES_DETECT_POINTS_NODE_NODE,
    &feature_tracks::FEATURES_TRACK_NODE_NODE,
    &atomic_mapping::FEATURES_DETECT_NODE,
    &atomic_mapping::MAPPING_VO_POSE_NODE,
    &atomic_mapping::MAPPING_TAG_FUSE_NODE,
    &atomic_mapping::MAPPING_MAP_UPDATE_NODE,
    &mapping::MAPPING_LIVE_MAP_NODE,
    &dense::DENSE_MAP_NODE,
    &atomic_depth::DEPTH_RECTIFY_NODE,
    &atomic_depth::DEPTH_STEREO_MATCH_NODE,
    &atomic_depth::DEPTH_MONO_SWEEP_NODE,
    &atomic_depth::DEPTH_FILTER_NODE,
    &atomic_depth::DEPTH_TO_POINTS_NODE,
    &calibration::CALIBRATION_CAMERA_NODE,
    &stereo_export::DEPTH_STEREO_NODE,
    &stereo_export::MAP_JSON_NODE,
    &mesh_export::MESH_JSON_NODE,
    &stereo_export::DEPTH_JSON_NODE,
    &stereo_export::SPLIT_SBS_NODE,
    &localization::IMU_FUSE_NODE,
    &localization::MULTI_POSE_FUSE_NODE,
    &localization::IMU_ATTITUDE_NODE,
    &ml::YOLO_DETECT_NODE,
    &ml::CLASSIFY_NODE,
    &ml_depth::ML_DEPTH_NODE,
    &ml_infer::ML_INFER_NODE,
    &ml::DETECTIONS_2D_JSON_NODE,
    &led::LED_PLAY_NODE,
];

/// Registers the internal zero-cost copy-conversion nodes used when a value
/// is fanned out or held across ticks.
pub fn register_copy_nodes(registry: &mut Registry) -> Result<(), RegError> {
    for record in COPY_NODES {
        registry.register(record)?;
    }
    Ok(())
}

/// Returns the [`TypedRule`] for an Eidos enum config type key so plugin
/// declarations emit `port::STRUCTURE` (`TypeExpr::Enum`) across the `cdylib`
/// boundary.
#[cfg(feature = "dylib")]
pub(crate) fn enum_typed_rule(key: &str) -> Option<TypedRule> {
    fn of<T: Typed>() -> Option<TypedParts> {
        Some((T::KEY, T::COPY, T::EXPR, None))
    }
    match key {
        "eidos:stereo_algorithm" => Some(TypedRule::new(of::<stereo_export::StereoAlgorithm>)),
        "eidos:aruco_dictionary" => Some(TypedRule::new(of::<aruco::Dictionary>)),
        "eidos:aruco_sampler" => Some(TypedRule::new(of::<aruco::Sampler>)),
        "eidos:loss_search" => Some(TypedRule::new(of::<aruco::LossSearch>)),
        "eidos:aruco_input_transfer" => Some(TypedRule::new(of::<aruco::InputTransferSetting>)),
        "eidos:lens_model" => Some(TypedRule::new(of::<aruco::Lens>)),
        "eidos:calibration_uncertainty" => {
            Some(TypedRule::new(of::<aruco::CalibrationUncertainty>))
        }
        "eidos:pnp_algorithm" => Some(TypedRule::new(of::<pnp::PnpAlgorithm>)),
        "eidos:pnp_ransac_sample" => Some(TypedRule::new(of::<pnp::RansacSample>)),
        "eidos:ml_accelerator" => Some(TypedRule::new(of::<ml::MlAccelerator>)),
        "eidos:ml_task" => Some(TypedRule::new(of::<ml_infer::MlTask>)),
        "eidos:lens_setting" => Some(TypedRule::new(of::<mapping::LensSetting>)),
        "eidos:compute_backend" => Some(TypedRule::new(of::<backend::ComputeBackend>)),
        "eidos:feature_detector" => Some(TypedRule::new(of::<feature_tracks::FeatureDetector>)),
        "eidos:atomic_feature_detector" => {
            Some(TypedRule::new(of::<atomic_mapping::AtomicFeatureDetector>))
        }
        "eidos:calibration_capture" => Some(TypedRule::new(of::<calibration::CaptureMode>)),
        _ => None,
    }
}

/// Registers every Eidos enum config port type's structure (`TypeExpr::Enum`) in
/// `registry` so in-process and `cdylib` registries expose the exact same enum
/// variants for every node parameter.
fn register_enum_types(registry: &mut Registry) -> Result<(), RegError> {
    let at = SourceAt(concat!(file!(), ":", line!()));
    registry.register_type::<stereo_export::StereoAlgorithm>(at)?;
    registry.register_type::<aruco::Dictionary>(at)?;
    registry.register_type::<aruco::Sampler>(at)?;
    registry.register_type::<aruco::LossSearch>(at)?;
    registry.register_type::<aruco::InputTransferSetting>(at)?;
    registry.register_type::<aruco::CalibrationUncertainty>(at)?;
    registry.register_type::<ml::MlAccelerator>(at)?;
    registry.register_type::<ml_infer::MlTask>(at)?;
    registry.register_type::<mapping::LensSetting>(at)?;
    registry.register_type::<backend::ComputeBackend>(at)?;
    registry.register_type::<calibration::CaptureMode>(at)?;
    registry.register_type::<atomic_mapping::AtomicFeatureDetector>(at)?;
    Ok(())
}

/// Registers every Eidos hand-written node and every op-catalog node into
/// `registry`.
pub fn register(registry: &mut Registry) -> Result<(), RegError> {
    register_enum_types(registry)?;
    for record in STATIC_NODES {
        registry.register(record)?;
    }
    aruco::register_detector_groups(registry)?;
    register_copy_nodes(registry)?;
    catalog::register(registry)?;
    Ok(())
}

/// Registers host inspection serializers for all Eidos hand-off types,
/// domain-specific outputs, and catalog kinds.
pub fn register_serializers(serializers: &mut ValueSerializers) {
    fn reg<T: Typed + 'static>(serializers: &mut ValueSerializers, f: fn(&T) -> HostValue) {
        serializers.insert_both_for_key(
            &T::KEY,
            Box::new(move |value: &Value| value.read(f)),
            Box::new(|_| None),
        );
    }

    types::register_serializers(serializers);
    catalog::register_serializers(serializers);

    // Calibration types.
    reg::<calibration::CalibrationTarget>(
        serializers,
        calibration::CalibrationTarget::to_host_value,
    );
    reg::<calibration::CalibrationViewIds>(
        serializers,
        calibration::CalibrationViewIds::to_host_value,
    );
    reg::<types::CameraPrior>(serializers, types::CameraPrior::to_host_value);
    reg::<calibration::CalibrationFrameView>(
        serializers,
        calibration::CalibrationFrameView::to_host_value,
    );
    reg::<calibration::CalibrationCoverage>(
        serializers,
        calibration::CalibrationCoverage::to_host_value,
    );
    reg::<calibration::CalibrationReport>(
        serializers,
        calibration::CalibrationReport::to_host_value,
    );

    // Mapping types.
    reg::<mapping::MapPoints>(serializers, mapping::MapPoints::to_host_value);
    reg::<mapping::MapPose>(serializers, mapping::MapPose::to_host_value);
    reg::<mapping::MapDelta>(serializers, mapping::MapDelta::to_host_value);
    reg::<mapping::MapDeltaLog>(serializers, mapping::MapDeltaLog::to_host_value);
    reg::<mapping::MapSnapshot>(serializers, mapping::MapSnapshot::to_host_value);
    reg::<mapping::MapTiming>(serializers, mapping::MapTiming::to_host_value);
    reg::<mapping::MapTrajectory>(serializers, mapping::MapTrajectory::to_host_value);
    reg::<atomic_mapping::VoKeyframe>(serializers, atomic_mapping::VoKeyframe::to_host_value);
    reg::<atomic_mapping::MapState>(serializers, atomic_mapping::MapState::to_host_value);

    // Dense reconstruction & atomic depth types.
    reg::<dense::DenseTiming>(serializers, dense::DenseTiming::to_host_value);
    reg::<dense::DenseDepth>(serializers, dense::DenseDepth::to_host_value);
    reg::<dense::DenseMeshChunks>(serializers, dense::DenseMeshChunks::to_host_value);
    reg::<dense::DenseTransforms>(serializers, dense::DenseTransforms::to_host_value);
    reg::<dense::DenseStatus>(serializers, dense::DenseStatus::to_host_value);
    reg::<atomic_depth::DepthConfidence>(serializers, atomic_depth::DepthConfidence::to_host_value);
    reg::<atomic_depth::DepthPointCloud>(serializers, atomic_depth::DepthPointCloud::to_host_value);

    // Sensor-fused localization types (canonical cross-plugin Lemnos keys).
    reg::<localization::ImuSample>(serializers, localization::ImuSample::to_host_value);
    reg::<localization::OrientationSample>(
        serializers,
        localization::OrientationSample::to_host_value,
    );
    reg::<localization::ImuReading>(serializers, localization::ImuReading::to_host_value);
    reg::<localization::ImuBatch>(serializers, localization::ImuBatch::to_host_value);
    reg::<localization::UpPrior>(serializers, localization::UpPrior::to_host_value);
    reg::<localization::Heading>(serializers, localization::Heading::to_host_value);

    // ML inference types.
    reg::<ml::MlStageTimingUs>(serializers, ml::MlStageTimingUs::to_host_value);
    reg::<ml::MlDetection2d>(serializers, ml::MlDetection2d::to_host_value);
    reg::<ml::Detections2d>(serializers, ml::Detections2d::to_host_value);
    reg::<ml::MlClassScore>(serializers, ml::MlClassScore::to_host_value);
    reg::<ml::Classifications>(serializers, ml::Classifications::to_host_value);
    reg::<ml_infer::MlInferDetection2d>(serializers, ml_infer::MlInferDetection2d::to_host_value);
    reg::<ml_infer::MlInferClassScore>(serializers, ml_infer::MlInferClassScore::to_host_value);
    reg::<ml_infer::MlOutput>(serializers, ml_infer::MlOutput::to_host_value);
}

macro_rules! impl_config_typed {
    ($($ty:ty => $key:expr),* $(,)?) => {$(
        impl Typed for $ty {
            const KEY: daedalus_types::TypeKey = daedalus_types::TypeKey::new($key);
            const EXPR: daedalus_types::TypeExpr =
                daedalus_types::TypeExpr::Opaque(daedalus_types::TypeKey::new($key));
        }
    )*};
}

impl_config_typed! {
    aruco::DecodeConfig => "eidos:aruco.decode_config",
    aruco::ValidateConfig => "eidos:aruco.validate_config",
    aruco::RefineConfig => "eidos:aruco.refine_config",
    aruco::MaskPrepConfig => "eidos:aruco.mask_prep_config",
    aruco::PoseConfig => "eidos:aruco.pose_config",
    aruco::MultiTagPoseConfig => "eidos:aruco.multi_tag_pose_config",
    aruco::TagMapConfig => "eidos:aruco.tag_map_config",
    aruco::AprilTagPoseConfig => "eidos:detectors.apriltag_pose_config",
    aruco::TagOverlayConfig => "eidos:draw.tag_overlay_config",
    aruco::QuadConfig => "eidos:aruco.quad_config",
    aruco::TrackedGroupConfig => "eidos:aruco.tracked_group_config",
    aruco::TrackWindowsConfig => "eidos:aruco.track_windows_config",
    calibration::CalibrationConfig => "eidos:calibration.config",
    dense::DenseConfig => "eidos:dense.config",
    feature_tracks::FeatureLkConfig => "eidos:features.lk_config",
    mapping::MappingConfig => "eidos:mapping.config",
    pnp::SquarePnpConfig => "eidos:pnp.square_config",
    pnp::PnpConfig => "eidos:pnp.config",
    pnp::RansacPnpConfig => "eidos:pnp.ransac_config",
    pnp::PoseRefineConfig => "eidos:pnp.refine_config",
    sim3::Sim3SolveConfig => "eidos:sim3.solve_config",
    stereo_export::StereoDepthConfig => "eidos:depth.stereo_config",
    stereo_export::MapJsonConfig => "eidos:export.map_json_config",
    mesh_export::MeshJsonConfig => "eidos:export.mesh_json_config",
    stereo_export::DepthJsonConfig => "eidos:export.depth_json_config",
    stereo_export::SplitSbsConfig => "eidos:stereo.split_sbs_config",
    localization::ImuFuseConfig => "eidos:localization.imu_fuse_config",
    localization::MultiPoseFuseConfig => "eidos:localization.multi_pose_fuse_config",
    localization::ImuAttitudeConfig => "eidos:localization.imu_attitude_config",
    ml::YoloDetectConfig => "eidos:ml.yolo_detect_config",
    ml::ClassifyConfig => "eidos:ml.classify_config",
    ml_depth::MlDepthConfig => "eidos:ml.depth_config",
    ml_infer::MlInferConfig => "eidos:ml.infer_config",
    led::LedPlayConfig => "eidos:led.play_config",
    atomic_mapping::FeaturesDetectConfig => "eidos:features.detect_config",
    atomic_mapping::VoPoseConfig => "eidos:mapping.vo_pose_config",
    atomic_mapping::TagFuseConfig => "eidos:mapping.tag_fuse_config",
    atomic_depth::DepthRectifyConfig => "eidos:depth.rectify_config",
    atomic_depth::DepthStereoMatchConfig => "eidos:depth.stereo_match_config",
    atomic_depth::DepthMonoSweepConfig => "eidos:depth.mono_sweep_config",
    atomic_depth::DepthFilterConfig => "eidos:depth.filter_config",
    atomic_depth::DepthToPointsConfig => "eidos:depth.to_points_config",
}

mod copy_nodes {
    use std::sync::Arc;

    use daedalus::prelude::node;

    use crate::aruco::{TrackState, TrackWindows};
    use crate::dense::DenseDepth;
    use crate::mapping::{MapDelta, MapPose, MapSnapshot};
    use crate::types::{
        Bytes, CameraCalibration, CameraExtrinsics, Detections, KnownTagPoses, Mask, MultiTagPose,
        Quads, RefinedCorners, RejectedMarkers, Runs, TagPoseSolutions, TagPoses,
    };

    macro_rules! arc_copy_node {
        ($fn_name:ident, $id:literal, $ty:ty) => {
            #[node(id = $id, inputs("value"), outputs("value"), conversion(cost = 0))]
            pub fn $fn_name(value: &Arc<$ty>) -> Arc<$ty> {
                Arc::clone(value)
            }
        };
    }

    macro_rules! clone_copy_node {
        ($fn_name:ident, $id:literal, $ty:ty) => {
            #[node(id = $id, inputs("value"), outputs("value"), conversion(cost = 0))]
            pub fn $fn_name(value: &$ty) -> $ty {
                value.clone()
            }
        };
    }

    arc_copy_node!(copy_mask, "eidos_copy:mask", Mask);
    arc_copy_node!(copy_runs, "eidos_copy:runs", Runs);
    arc_copy_node!(copy_quads, "eidos_copy:quads", Quads);
    arc_copy_node!(copy_detections, "eidos_copy:detections", Detections);
    arc_copy_node!(
        copy_rejected,
        "eidos_copy:rejected_markers",
        RejectedMarkers
    );
    arc_copy_node!(copy_refined, "eidos_copy:refined_corners", RefinedCorners);
    arc_copy_node!(copy_tag_poses, "eidos_copy:tag_poses", TagPoses);
    arc_copy_node!(
        copy_tag_pose_solutions,
        "eidos_copy:tag_pose_solutions",
        TagPoseSolutions
    );
    arc_copy_node!(
        copy_multi_tag_pose,
        "eidos_copy:multi_tag_pose",
        MultiTagPose
    );
    arc_copy_node!(copy_bytes, "eidos_copy:bytes", Bytes);
    arc_copy_node!(copy_map_pose, "eidos_copy:map_pose", MapPose);
    arc_copy_node!(copy_map_snapshot, "eidos_copy:map_snapshot", MapSnapshot);
    arc_copy_node!(copy_map_delta, "eidos_copy:map_delta", MapDelta);
    arc_copy_node!(copy_dense_depth, "eidos_copy:dense_depth", DenseDepth);
    arc_copy_node!(copy_track_state, "eidos_copy:track_state", TrackState);
    arc_copy_node!(copy_track_windows, "eidos_copy:track_windows", TrackWindows);

    clone_copy_node!(
        copy_camera_calibration,
        "eidos_copy:camera_calibration",
        CameraCalibration
    );
    clone_copy_node!(
        copy_camera_extrinsics,
        "eidos_copy:camera_extrinsics",
        CameraExtrinsics
    );
    clone_copy_node!(
        copy_known_tag_poses,
        "eidos_copy:known_tag_poses",
        KnownTagPoses
    );
    clone_copy_node!(
        copy_calibration_view_ids,
        "eidos_copy:calibration_view_ids",
        crate::calibration::CalibrationViewIds
    );
    clone_copy_node!(
        copy_imu_sample,
        "eidos_copy:imu_sample",
        crate::localization::ImuSample
    );
    arc_copy_node!(
        copy_imu_batch,
        "eidos_copy:imu_batch",
        crate::localization::ImuBatch
    );
    clone_copy_node!(
        copy_up_prior,
        "eidos_copy:up_prior",
        crate::localization::UpPrior
    );
    clone_copy_node!(
        copy_heading,
        "eidos_copy:heading",
        crate::localization::Heading
    );
    clone_copy_node!(
        copy_orientation_sample,
        "eidos_copy:orientation_sample",
        crate::localization::OrientationSample
    );
    arc_copy_node!(
        copy_detections_2d,
        "eidos_copy:detections_2d",
        crate::ml::Detections2d
    );
    arc_copy_node!(
        copy_classifications,
        "eidos_copy:classifications",
        crate::ml::Classifications
    );
    arc_copy_node!(
        copy_ml_output,
        "eidos_copy:ml_output",
        crate::ml_infer::MlOutput
    );
    arc_copy_node!(
        copy_vo_keyframe,
        "eidos_copy:vo_keyframe",
        crate::atomic_mapping::VoKeyframe
    );
    arc_copy_node!(
        copy_map_state,
        "eidos_copy:map_state",
        crate::atomic_mapping::MapState
    );
    arc_copy_node!(
        copy_depth_confidence,
        "eidos_copy:depth_confidence",
        crate::atomic_depth::DepthConfidence
    );
    arc_copy_node!(
        copy_depth_point_cloud,
        "eidos_copy:depth_point_cloud",
        crate::atomic_depth::DepthPointCloud
    );
    arc_copy_node!(
        copy_image_points,
        "eidos_copy:image_points",
        crate::types::ImagePoints
    );
    arc_copy_node!(
        copy_feature_tracks,
        "eidos_copy:feature_tracks",
        crate::types::FeatureTracks
    );
}

pub(crate) const COPY_NODES: &[&NodeRecord] = &[
    &copy_nodes::COPY_MASK_NODE,
    &copy_nodes::COPY_RUNS_NODE,
    &copy_nodes::COPY_QUADS_NODE,
    &copy_nodes::COPY_DETECTIONS_NODE,
    &copy_nodes::COPY_REJECTED_NODE,
    &copy_nodes::COPY_REFINED_NODE,
    &copy_nodes::COPY_TAG_POSES_NODE,
    &copy_nodes::COPY_TAG_POSE_SOLUTIONS_NODE,
    &copy_nodes::COPY_MULTI_TAG_POSE_NODE,
    &copy_nodes::COPY_BYTES_NODE,
    &copy_nodes::COPY_MAP_POSE_NODE,
    &copy_nodes::COPY_MAP_SNAPSHOT_NODE,
    &copy_nodes::COPY_MAP_DELTA_NODE,
    &copy_nodes::COPY_DENSE_DEPTH_NODE,
    &copy_nodes::COPY_TRACK_STATE_NODE,
    &copy_nodes::COPY_TRACK_WINDOWS_NODE,
    &copy_nodes::COPY_CAMERA_CALIBRATION_NODE,
    &copy_nodes::COPY_CAMERA_EXTRINSICS_NODE,
    &copy_nodes::COPY_KNOWN_TAG_POSES_NODE,
    &copy_nodes::COPY_CALIBRATION_VIEW_IDS_NODE,
    &copy_nodes::COPY_IMU_SAMPLE_NODE,
    &copy_nodes::COPY_ORIENTATION_SAMPLE_NODE,
    &copy_nodes::COPY_UP_PRIOR_NODE,
    &copy_nodes::COPY_HEADING_NODE,
    &copy_nodes::COPY_DETECTIONS_2D_NODE,
    &copy_nodes::COPY_CLASSIFICATIONS_NODE,
    &copy_nodes::COPY_ML_OUTPUT_NODE,
    &copy_nodes::COPY_VO_KEYFRAME_NODE,
    &copy_nodes::COPY_MAP_STATE_NODE,
    &copy_nodes::COPY_DEPTH_CONFIDENCE_NODE,
    &copy_nodes::COPY_DEPTH_POINT_CLOUD_NODE,
    &copy_nodes::COPY_IMAGE_POINTS_NODE,
    &copy_nodes::COPY_FEATURE_TRACKS_NODE,
];
