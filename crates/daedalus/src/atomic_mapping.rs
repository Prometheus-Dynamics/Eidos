//! Atomic visual-odometry and 3D mapping stages:
//!
//! - `eidos:features.detect`: selectable FAST / GFTT / ORB keypoint detector
//!   with pyramid level selection and annotated preview frame.
//! - `eidos:mapping.vo_pose`: visual-odometry camera pose estimator from
//!   feature tracks (`eidos:feature_tracks`) using epipolar essential-matrix
//!   RANSAC + pose recovery + keyframe promotion + 3D point triangulation.
//! - `eidos:mapping.tag_fuse`: fuses an incoming `eidos:map_pose` with
//!   external AprilTag/ArUco detections (e.g. pulled via `pipeline.subscribe`
//!   with zero duplicate tag detection) and optional known tag layout.
//! - `eidos:mapping.map_update`: incremental keyframe, landmark, and tag-anchor
//!   accumulator emitting a structured `eidos:map_state` value directly
//!   serializable by generic `daedalus:data.to_json`.

use std::collections::HashMap;
use std::sync::Arc;

use daedalus::host::HostValue;
use daedalus::prelude::{NodeConfig, WireForm, node};
use daedalus_cpu_author::Fault;
use daedalus_types::{
    Code, Error as TypeError, FromLiteral, Literal, TypeExpr, TypeKey, Typed, Variant,
};
use eidos_aruco::{MultiTagPoseArgs, MultiTagPoseEstimator, TagCornersArgs};
use eidos_calibration::{
    CalibrationStatus, CameraCalibration as CalibCamera, CameraIntrinsics, DistortionCoefficients,
    EpipolarRansacConfig, LensModel, MultiTagPoseConfig as InnerMultiTagConfig, PixelCoordinate,
    PnpRefineConfig, Point2, Point3, ProjectionMatrix3x4, RECOVER_POSE_DISTANCE, RotationMatrix3,
    Se3Transform, Translation3, estimate_essential_ransac, project_camera_point_checked,
    recover_pose, se3_compose, se3_identity, se3_inverse, so3_exp, so3_log, solve_square_pnp,
    transform_point, triangulate_point, unproject_pixel,
};
use eidos_core::FourCc;
use eidos_depth::downsample_halvings;
use eidos_estimation::PoseSigma;
use eidos_features::{
    FastConfig, FastDetector, FastType, GoodFeatures, GoodFeaturesConfig, KeyPoint, Orb, OrbConfig,
};
use eidos_frame::BorrowedLuma;
use eidos_mapping as mapping;
use serde::{Deserialize, Serialize};

use crate::frames::{StyxFrame, read_frame};
use crate::localization::OrientationSample;
use crate::mapping::MapPose;
use crate::support::{
    CachedStage, OutputPool, SizedFramePool, copy_luma_to_rgb24, draw_rgb24_cross, frame_size,
    node_error,
};
use crate::types::{
    BOOL_TYPE, Bytes, CameraCalibration, CameraExtrinsics, Detections, F32_TYPE, FLOAT_TYPE,
    FeatureTracks, FrameStamp, ImagePoint, ImagePoints, ImageSize, KnownTagPoses, Pose3,
    RefinedCorners, STAMP_SEQUENCE, STAMP_TIMESTAMP, STRING_TYPE, U32_TYPE, U64_TYPE, field,
    field_def,
};

pub const VO_KEYFRAME_TYPE_KEY: &str = "eidos:vo_keyframe";
pub const MAP_STATE_TYPE_KEY: &str = "eidos:map_state";

// ---------------------------------------------------------------------------
// Shared structured types (Typed + WireForm + HostValue -> data.to_json ready)
// ---------------------------------------------------------------------------

const VECTOR3_EXPR: TypeExpr = TypeExpr::Struct(&[
    field_def!("x", FLOAT_TYPE),
    field_def!("y", FLOAT_TYPE),
    field_def!("z", FLOAT_TYPE),
]);

const QUATERNION_EXPR: TypeExpr = TypeExpr::Struct(&[
    field_def!("w", FLOAT_TYPE),
    field_def!("x", FLOAT_TYPE),
    field_def!("y", FLOAT_TYPE),
    field_def!("z", FLOAT_TYPE),
]);

const POSE3_EXPR: TypeExpr = TypeExpr::Struct(&[
    field_def!("translation", VECTOR3_EXPR),
    field_def!("rotation", QUATERNION_EXPR),
]);

const STAMP_EXPR: TypeExpr = TypeExpr::Struct(&[STAMP_TIMESTAMP, STAMP_SEQUENCE]);

/// A triangulated 3D landmark observation attached to a [`VoKeyframe`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, WireForm)]
pub struct VoKeyframePoint {
    pub track_id: u32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub u: f32,
    pub v: f32,
}

const VO_KEYFRAME_POINT_EXPR: TypeExpr = TypeExpr::Struct(&[
    field_def!("track_id", U32_TYPE),
    field_def!("x", F32_TYPE),
    field_def!("y", F32_TYPE),
    field_def!("z", F32_TYPE),
    field_def!("u", F32_TYPE),
    field_def!("v", F32_TYPE),
]);

const VO_KEYFRAME_POINTS_LIST_EXPR: TypeExpr = TypeExpr::List(&VO_KEYFRAME_POINT_EXPR);

/// Promoted visual-odometry keyframe (`eidos:vo_keyframe`) handed from
/// `eidos:mapping.vo_pose` to `eidos:mapping.map_update`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, WireForm)]
pub struct VoKeyframe {
    pub id: u64,
    pub frame: u64,
    pub stamp: FrameStamp,
    pub reference_from_camera: Pose3,
    pub median_parallax_px: f64,
    pub inlier_count: u32,
    pub points: Vec<VoKeyframePoint>,
}

impl Typed for VoKeyframe {
    const KEY: TypeKey = TypeKey::new(VO_KEYFRAME_TYPE_KEY);
    const EXPR: TypeExpr = TypeExpr::Struct(&[
        field_def!("id", U64_TYPE),
        field_def!("frame", U64_TYPE),
        field_def!("stamp", STAMP_EXPR),
        field_def!("reference_from_camera", POSE3_EXPR),
        field_def!("median_parallax_px", FLOAT_TYPE),
        field_def!("inlier_count", U32_TYPE),
        field_def!("points", VO_KEYFRAME_POINTS_LIST_EXPR),
    ]);
}

impl VoKeyframe {
    pub fn to_host_value(&self) -> HostValue {
        HostValue::Struct(vec![
            field("id", HostValue::Int(self.id as i64)),
            field("frame", HostValue::Int(self.frame as i64)),
            field("stamp", stamp_value(&self.stamp)),
            field(
                "reference_from_camera",
                pose3_value(&self.reference_from_camera),
            ),
            field(
                "median_parallax_px",
                HostValue::Float(self.median_parallax_px),
            ),
            field("inlier_count", HostValue::Int(i64::from(self.inlier_count))),
            field(
                "points",
                HostValue::List(
                    self.points
                        .iter()
                        .map(|p| {
                            HostValue::Struct(vec![
                                field("track_id", HostValue::Int(i64::from(p.track_id))),
                                field("x", HostValue::Float(f64::from(p.x))),
                                field("y", HostValue::Float(f64::from(p.y))),
                                field("z", HostValue::Float(f64::from(p.z))),
                                field("u", HostValue::Float(f64::from(p.u))),
                                field("v", HostValue::Float(f64::from(p.v))),
                            ])
                        })
                        .collect(),
                ),
            ),
        ])
    }
}

/// One 3D landmark in [`MapState`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, WireForm)]
pub struct MapPoint3 {
    pub id: u32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub observations: u32,
}

const MAP_POINT3_EXPR: TypeExpr = TypeExpr::Struct(&[
    field_def!("id", U32_TYPE),
    field_def!("x", F32_TYPE),
    field_def!("y", F32_TYPE),
    field_def!("z", F32_TYPE),
    field_def!("observations", U32_TYPE),
]);

const MAP_POINT3_LIST_EXPR: TypeExpr = TypeExpr::List(&MAP_POINT3_EXPR);

/// Compact keyframe record in [`MapState`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, WireForm)]
pub struct MapKeyframeSummary {
    pub id: u64,
    pub frame: u64,
    pub pose: Pose3,
}

const MAP_KEYFRAME_SUMMARY_EXPR: TypeExpr = TypeExpr::Struct(&[
    field_def!("id", U64_TYPE),
    field_def!("frame", U64_TYPE),
    field_def!("pose", POSE3_EXPR),
]);

const MAP_KEYFRAME_SUMMARY_LIST_EXPR: TypeExpr = TypeExpr::List(&MAP_KEYFRAME_SUMMARY_EXPR);

/// One anchored fiducial tag record in [`MapState`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, WireForm)]
pub struct MapTagAnchor {
    pub id: u32,
    pub side_m: f64,
    pub pose: Pose3,
}

const MAP_TAG_ANCHOR_EXPR: TypeExpr = TypeExpr::Struct(&[
    field_def!("id", U32_TYPE),
    field_def!("side_m", FLOAT_TYPE),
    field_def!("pose", POSE3_EXPR),
]);

const MAP_TAG_ANCHOR_LIST_EXPR: TypeExpr = TypeExpr::List(&MAP_TAG_ANCHOR_EXPR);

/// Structured live 3D map state (`eidos:map_state`) emitted by
/// `eidos:mapping.map_update`. Serializable directly by `daedalus:data.to_json`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, WireForm)]
pub struct MapState {
    pub revision: u64,
    pub frame: u64,
    pub stamp: FrameStamp,
    pub tracking_state: String,
    pub anchored: bool,
    pub world_frame: bool,
    pub pose: Pose3,
    pub keyframe_count: u32,
    pub point_count: u32,
    pub tag_count: u32,
    pub keyframes: Vec<MapKeyframeSummary>,
    pub points: Vec<MapPoint3>,
    pub tags: Vec<MapTagAnchor>,
}

impl Typed for MapState {
    const KEY: TypeKey = TypeKey::new(MAP_STATE_TYPE_KEY);
    const EXPR: TypeExpr = TypeExpr::Struct(&[
        field_def!("revision", U64_TYPE),
        field_def!("frame", U64_TYPE),
        field_def!("stamp", STAMP_EXPR),
        field_def!("tracking_state", STRING_TYPE),
        field_def!("anchored", BOOL_TYPE),
        field_def!("world_frame", BOOL_TYPE),
        field_def!("pose", POSE3_EXPR),
        field_def!("keyframe_count", U32_TYPE),
        field_def!("point_count", U32_TYPE),
        field_def!("tag_count", U32_TYPE),
        field_def!("keyframes", MAP_KEYFRAME_SUMMARY_LIST_EXPR),
        field_def!("points", MAP_POINT3_LIST_EXPR),
        field_def!("tags", MAP_TAG_ANCHOR_LIST_EXPR),
    ]);
}

impl MapState {
    pub fn to_host_value(&self) -> HostValue {
        HostValue::Struct(vec![
            field("revision", HostValue::Int(self.revision as i64)),
            field("frame", HostValue::Int(self.frame as i64)),
            field("stamp", stamp_value(&self.stamp)),
            field(
                "tracking_state",
                HostValue::Text(self.tracking_state.clone()),
            ),
            field("anchored", HostValue::Bool(self.anchored)),
            field("world_frame", HostValue::Bool(self.world_frame)),
            field("pose", pose3_value(&self.pose)),
            field(
                "keyframe_count",
                HostValue::Int(i64::from(self.keyframe_count)),
            ),
            field("point_count", HostValue::Int(i64::from(self.point_count))),
            field("tag_count", HostValue::Int(i64::from(self.tag_count))),
            field(
                "keyframes",
                HostValue::List(
                    self.keyframes
                        .iter()
                        .map(|kf| {
                            HostValue::Struct(vec![
                                field("id", HostValue::Int(kf.id as i64)),
                                field("frame", HostValue::Int(kf.frame as i64)),
                                field("pose", pose3_value(&kf.pose)),
                            ])
                        })
                        .collect(),
                ),
            ),
            field(
                "points",
                HostValue::List(
                    self.points
                        .iter()
                        .map(|pt| {
                            HostValue::Struct(vec![
                                field("id", HostValue::Int(i64::from(pt.id))),
                                field("x", HostValue::Float(f64::from(pt.x))),
                                field("y", HostValue::Float(f64::from(pt.y))),
                                field("z", HostValue::Float(f64::from(pt.z))),
                                field("observations", HostValue::Int(i64::from(pt.observations))),
                            ])
                        })
                        .collect(),
                ),
            ),
            field(
                "tags",
                HostValue::List(
                    self.tags
                        .iter()
                        .map(|t| {
                            HostValue::Struct(vec![
                                field("id", HostValue::Int(i64::from(t.id))),
                                field("side_m", HostValue::Float(t.side_m)),
                                field("pose", pose3_value(&t.pose)),
                            ])
                        })
                        .collect(),
                ),
            ),
        ])
    }
}

fn stamp_value(stamp: &FrameStamp) -> HostValue {
    HostValue::Struct(vec![
        field("timestamp_ns", HostValue::Int(stamp.timestamp_ns as i64)),
        field("sequence", HostValue::Int(stamp.sequence as i64)),
    ])
}

fn pose3_value(pose: &Pose3) -> HostValue {
    HostValue::Struct(vec![
        field(
            "translation",
            HostValue::Struct(vec![
                field("x", HostValue::Float(pose.translation.x)),
                field("y", HostValue::Float(pose.translation.y)),
                field("z", HostValue::Float(pose.translation.z)),
            ]),
        ),
        field(
            "rotation",
            HostValue::Struct(vec![
                field("w", HostValue::Float(pose.rotation.w)),
                field("x", HostValue::Float(pose.rotation.x)),
                field("y", HostValue::Float(pose.rotation.y)),
                field("z", HostValue::Float(pose.rotation.z)),
            ]),
        ),
    ])
}

// ---------------------------------------------------------------------------
// 1. eidos:features.detect
// ---------------------------------------------------------------------------

/// Keypoint detector selection for `eidos:features.detect`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, WireForm, Serialize, Deserialize)]
pub enum AtomicFeatureDetector {
    /// FAST 9/16 corners with non-maximum suppression.
    #[default]
    #[serde(rename = "fast")]
    Fast,
    /// Good Features to Track (Shi-Tomasi minimum eigenvalue).
    #[serde(rename = "gftt")]
    Gftt,
    /// Multi-scale oriented ORB keypoints.
    #[serde(rename = "orb")]
    Orb,
}

impl AtomicFeatureDetector {
    /// Canonical `one_of:...` choices policy for `PortRule::policy`.
    pub const CHOICES_POLICY: &'static str = "one_of:fast,gftt,orb";
}

impl Typed for AtomicFeatureDetector {
    const KEY: TypeKey = TypeKey::new("eidos:atomic_feature_detector");
    const EXPR: TypeExpr = TypeExpr::Enum(&[
        Variant {
            name: "fast",
            payload: None,
        },
        Variant {
            name: "gftt",
            payload: None,
        },
        Variant {
            name: "orb",
            payload: None,
        },
    ]);
}

impl FromLiteral for AtomicFeatureDetector {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        let name = match value {
            Literal::Str(s) | Literal::Enum(s, None) => *s,
            _ => {
                return Err(TypeError::new(
                    Code::InvalidLiteral,
                    "expected \"fast\", \"gftt\", or \"orb\"",
                ));
            }
        };
        match name.to_ascii_lowercase().as_str() {
            "fast" => Ok(Self::Fast),
            "gftt" | "shi_tomasi" => Ok(Self::Gftt),
            "orb" => Ok(Self::Orb),
            _ => Err(TypeError::new(
                Code::InvalidLiteral,
                "unknown AtomicFeatureDetector variant",
            )),
        }
    }
}

/// Configuration for `eidos:features.detect`.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig)]
pub struct FeaturesDetectConfig {
    #[port(
        default = "fast",
        label = "Detector",
        group = "Detection",
        policy = "one_of:fast,gftt,orb",
        description = "Keypoint detector algorithm: FAST corners, GFTT (Shi-Tomasi), or ORB."
    )]
    pub detector: AtomicFeatureDetector,
    #[port(
        default = 400,
        min = 1,
        max = 50000,
        label = "Max features",
        group = "Detection",
        description = "Maximum number of strongest keypoints returned per frame."
    )]
    pub max_features: u32,
    #[port(
        default = 20.0,
        min = 0.0,
        max = 255.0,
        step = 1.0,
        label = "Threshold",
        group = "Detection",
        description = "Corner response threshold (intensity difference for FAST/ORB; quality threshold scaled by 0.001 for GFTT)."
    )]
    pub threshold: f64,
    #[port(
        default = 0,
        min = 0,
        max = 3,
        label = "Pyramid level",
        group = "Detection",
        description = "Box-downscale pyramid level to detect on (0 = full resolution, 1 = half, 2 = quarter); coordinates are rescaled back to full frame."
    )]
    pub pyramid_level: u8,
    #[port(
        default = 1,
        min = 1,
        max = 60,
        label = "Detect interval",
        unit = "frames",
        group = "Detection",
        description = "Run full keypoint detection every N frames (1 = every frame); intermediate frames reuse cached keypoints for minimal CPU load."
    )]
    pub detect_interval: u32,
    #[port(
        default = true,
        label = "Preview",
        group = "Preview",
        description = "Emit an annotated RGB24 preview frame with detected keypoints drawn."
    )]
    pub preview: bool,
}

impl Default for FeaturesDetectConfig {
    fn default() -> Self {
        Self {
            detector: AtomicFeatureDetector::Fast,
            max_features: 400,
            threshold: 20.0,
            pyramid_level: 0,
            detect_interval: 1,
            preview: true,
        }
    }
}

enum AtomicDetectorImpl {
    Fast(Box<FastDetector>),
    Gftt(Box<GoodFeatures>),
    Orb(Box<Orb>),
}

impl AtomicDetectorImpl {
    fn new(config: &FeaturesDetectConfig) -> Self {
        match config.detector {
            AtomicFeatureDetector::Fast => Self::Fast(Box::new(FastDetector::new(FastConfig {
                threshold: config.threshold.clamp(1.0, 255.0).round() as u8,
                nonmax_suppression: true,
                kind: FastType::Type9_16,
            }))),
            AtomicFeatureDetector::Gftt => {
                let quality = (config.threshold * 0.001).clamp(0.001, 0.5);
                Self::Gftt(Box::new(GoodFeatures::new(GoodFeaturesConfig {
                    max_corners: config.max_features,
                    quality_level: quality,
                    min_distance: 6.0,
                    block_size: 3,
                    use_harris: false,
                    harris_k: 0.04,
                })))
            }
            AtomicFeatureDetector::Orb => Self::Orb(Box::new(Orb::new(OrbConfig {
                n_features: config.max_features,
                fast_threshold: config.threshold.clamp(1.0, 255.0).round() as u8,
                n_levels: 4,
                edge_threshold: 15,
                patch_size: 15,
                ..OrbConfig::default()
            }))),
        }
    }

    fn detect(
        &mut self,
        image: BorrowedLuma<'_>,
        out: &mut Vec<KeyPoint>,
    ) -> eidos_core::EidosResult<()> {
        match self {
            Self::Fast(det) => det.detect(image, out),
            Self::Gftt(det) => det.detect(image, out),
            Self::Orb(det) => det.detect(image, out),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct DetectFrameCacheKey {
    detector: AtomicFeatureDetector,
    max_features: u32,
    threshold_x100: u32,
    width: u32,
    height: u32,
    halvings: usize,
}

const GRID_COLS: usize = 8;
const GRID_ROWS: usize = 6;
const GRID_CELLS: usize = GRID_COLS * GRID_ROWS;

#[derive(Default)]
pub struct FeaturesDetectState {
    detector: CachedStage<(AtomicFeatureDetector, u32, u32), AtomicDetectorImpl>,
    down_tmp: Vec<u8>,
    down_buf: Vec<u8>,
    keypoints: Vec<KeyPoint>,
    cell_sorted: Vec<KeyPoint>,
    outputs: OutputPool<ImagePoints>,
    preview_pool: SizedFramePool,
    frame_counter: u64,
    cached_key: Option<DetectFrameCacheKey>,
    cached_points: Option<Arc<ImagePoints>>,
}

/// Spatially uniform `8x6` grid-bucketed keypoint selection: partitions
/// detected corners into `48` spatial cells across `(det_w, det_h)`, sorts each
/// non-empty cell descending by response, and selects corners round-robin
/// across cells until `limit` corners are chosen. Zero steady-state allocations
/// once `cell_sorted` is warm.
fn select_grid_uniform_keypoints(
    keypoints: &mut Vec<KeyPoint>,
    cell_sorted: &mut Vec<KeyPoint>,
    det_w: usize,
    det_h: usize,
    limit: usize,
) {
    let n = keypoints.len();
    if limit == 0 {
        keypoints.clear();
        return;
    }
    if n <= limit {
        keypoints.sort_unstable_by(|a, b| b.response.total_cmp(&a.response));
        return;
    }
    let cell_w = det_w.max(1).div_ceil(GRID_COLS).max(1);
    let cell_h = det_h.max(1).div_ceil(GRID_ROWS).max(1);

    let mut counts = [0usize; GRID_CELLS];
    for kp in keypoints.iter() {
        let cx = ((kp.x.max(0.0) as usize) / cell_w).min(GRID_COLS - 1);
        let cy = ((kp.y.max(0.0) as usize) / cell_h).min(GRID_ROWS - 1);
        counts[cy * GRID_COLS + cx] += 1;
    }
    let mut offsets = [0usize; GRID_CELLS + 1];
    let mut cursor = [0usize; GRID_CELLS];
    let mut sum = 0usize;
    for c in 0..GRID_CELLS {
        offsets[c] = sum;
        cursor[c] = sum;
        sum += counts[c];
    }
    offsets[GRID_CELLS] = sum;

    cell_sorted.resize(n, keypoints[0]);
    for &kp in keypoints.iter() {
        let cx = ((kp.x.max(0.0) as usize) / cell_w).min(GRID_COLS - 1);
        let cy = ((kp.y.max(0.0) as usize) / cell_h).min(GRID_ROWS - 1);
        let c = cy * GRID_COLS + cx;
        let pos = cursor[c];
        cell_sorted[pos] = kp;
        cursor[c] = pos + 1;
    }

    // Sort each small cell descending by response.
    for c in 0..GRID_CELLS {
        let (a, b) = (offsets[c], offsets[c + 1]);
        if b - a > 1 {
            cell_sorted[a..b].sort_unstable_by(|x, y| y.response.total_cmp(&x.response));
        }
    }

    // Round-robin pick strongest remaining corner from each active cell so
    // floor, walls, and wide-FOV perimeter all get balanced track coverage.
    keypoints.clear();
    let mut read_idx = [0usize; GRID_CELLS];
    read_idx.copy_from_slice(&offsets[..GRID_CELLS]);
    let mut active = [0usize; GRID_CELLS];
    let mut active_len = 0usize;
    for c in 0..GRID_CELLS {
        if offsets[c] < offsets[c + 1] {
            active[active_len] = c;
            active_len += 1;
        }
    }
    while keypoints.len() < limit && active_len > 0 {
        let mut next_active = 0usize;
        for i in 0..active_len {
            let c = active[i];
            let pos = read_idx[c];
            if pos < offsets[c + 1] {
                keypoints.push(cell_sorted[pos]);
                read_idx[c] = pos + 1;
                if read_idx[c] < offsets[c + 1] {
                    active[next_active] = c;
                    next_active += 1;
                }
                if keypoints.len() == limit {
                    break;
                }
            }
        }
        active_len = next_active;
    }
    keypoints.sort_unstable_by(|a, b| b.response.total_cmp(&a.response));
}

/// Atomic keypoint detection stage (`eidos:features.detect`): FAST, GFTT, or
/// ORB keypoints with pyramid level selection and annotated RGB24 preview.
#[node(
    id = "eidos:features.detect",
    summary = "Detect image keypoints (FAST, GFTT, or ORB) with pyramid level and annotated preview",
    inputs("frame", config = FeaturesDetectConfig),
    outputs("keypoints", "count", "preview"),
    state(FeaturesDetectState)
)]
pub fn features_detect(
    frame: &StyxFrame,
    config: FeaturesDetectConfig,
    state: &mut FeaturesDetectState,
) -> Result<(Arc<ImagePoints>, u32, Option<StyxFrame>), Fault> {
    let stamp = FrameStamp::of(frame);
    let read = read_frame(frame).map_err(node_error)?;
    let frame_ref = read.frame_ref();
    let (width, height) = frame_size(&frame_ref);
    let luma = BorrowedLuma::from_frame_ref(frame_ref).map_err(node_error)?;

    let threshold_x100 = (config.threshold * 100.0).round() as u32;
    let cache_key = (config.detector, config.max_features, threshold_x100);
    let halvings = usize::from(config.pyramid_level.min(3));
    let full_key = DetectFrameCacheKey {
        detector: config.detector,
        max_features: config.max_features,
        threshold_x100,
        width,
        height,
        halvings,
    };
    let interval = u64::from(config.detect_interval.max(1));
    let tick = state.frame_counter;
    state.frame_counter = state.frame_counter.wrapping_add(1);

    let reuse_cached = interval > 1
        && !tick.is_multiple_of(interval)
        && state.cached_key == Some(full_key)
        && state.cached_points.is_some();

    let out = if reuse_cached {
        Arc::clone(state.cached_points.as_ref().expect("checked above"))
    } else {
        let det = state
            .detector
            .get(cache_key, |_| AtomicDetectorImpl::new(&config));
        let scale = f64::from(1u32 << halvings);
        state.keypoints.clear();
        let (det_w, det_h) = if halvings == 0 {
            det.detect(luma, &mut state.keypoints).map_err(node_error)?;
            (width as usize, height as usize)
        } else {
            let (dw, dh) =
                downsample_halvings(luma, halvings, &mut state.down_tmp, &mut state.down_buf)
                    .map_err(node_error)?;
            let small = BorrowedLuma::tight_grey(&state.down_buf, dw, dh).map_err(node_error)?;
            det.detect(small, &mut state.keypoints)
                .map_err(node_error)?;
            (dw, dh)
        };

        let limit = (config.max_features as usize).min(state.keypoints.len());
        select_grid_uniform_keypoints(
            &mut state.keypoints,
            &mut state.cell_sorted,
            det_w,
            det_h,
            limit,
        );

        let fresh = state.outputs.fill(
            || Ok::<_, Fault>(ImagePoints::default()),
            |pts| {
                pts.stamp = stamp;
                pts.points.clear();
                pts.points
                    .extend(state.keypoints.iter().map(|kp| {
                        ImagePoint {
                            x: (f64::from(kp.x) * scale)
                                .clamp(0.0, f64::from(width.saturating_sub(1))),
                            y: (f64::from(kp.y) * scale)
                                .clamp(0.0, f64::from(height.saturating_sub(1))),
                        }
                    }));
                pts.image = Some(ImageSize { width, height });
                Ok(())
            },
        )?;
        state.cached_key = Some(full_key);
        state.cached_points = Some(Arc::clone(&fresh));
        fresh
    };

    let count = out.points.len() as u32;
    let preview = if config.preview {
        let mut lease = state
            .preview_pool
            .acquire(FourCc::RG24, width, height, stamp)
            .map_err(node_error)?;
        {
            let mut planes = lease.write().ok_or(Fault {
                code: 1,
                reason: "features.detect preview frame is not writable",
            })?;
            let plane = planes.plane(0).ok_or(Fault {
                code: 1,
                reason: "features.detect preview missing plane 0",
            })?;
            let stride = plane.stride;
            let (w, h) = (width as usize, height as usize);
            let luma_again = BorrowedLuma::from_frame_ref(frame_ref).map_err(node_error)?;
            copy_luma_to_rgb24(&luma_again, plane.data, stride);
            for pt in &out.points {
                draw_rgb24_cross(
                    plane.data,
                    stride,
                    w,
                    h,
                    pt.x.round() as i32,
                    pt.y.round() as i32,
                    3,
                    [40, 235, 90],
                );
            }
        }
        Some(SizedFramePool::wrap_styx(lease)?)
    } else {
        None
    };

    Ok((out, count, preview))
}

// ---------------------------------------------------------------------------
// 2. eidos:mapping.vo_pose
// ---------------------------------------------------------------------------

/// Configuration for `eidos:mapping.vo_pose`.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig)]
pub struct VoPoseConfig {
    #[port(
        default = 12.0,
        min = 0.5,
        max = 500.0,
        step = 0.5,
        label = "Keyframe min parallax",
        unit = "px",
        group = "Visual Odometry",
        description = "Minimum median pixel parallax from the active keyframe before solving relative pose and promoting a new keyframe."
    )]
    pub keyframe_min_parallax_px: f64,
    #[port(
        default = 12,
        min = 8,
        max = 10000,
        label = "Min inliers",
        group = "Visual Odometry",
        description = "Minimum matched feature tracks / epipolar inliers required for a valid visual-odometry pose update."
    )]
    pub min_inliers: u32,
    #[port(
        default = 1.5,
        min = 0.1,
        max = 50.0,
        step = 0.1,
        label = "RANSAC threshold",
        unit = "px",
        group = "Visual Odometry",
        advanced = true,
        description = "Epipolar Sampson distance threshold in pixels for essential-matrix RANSAC."
    )]
    pub ransac_threshold_px: f64,
}

impl Default for VoPoseConfig {
    fn default() -> Self {
        Self {
            keyframe_min_parallax_px: 12.0,
            min_inliers: 12,
            ransac_threshold_px: 1.5,
        }
    }
}

fn default_camera_for(width: u32, height: u32) -> CalibCamera {
    let f = f64::from(width.max(height).max(1)) * 0.8;
    CalibCamera {
        intrinsics: CameraIntrinsics {
            fx: f,
            fy: f,
            cx: f64::from(width) * 0.5,
            cy: f64::from(height) * 0.5,
            skew: 0.0,
        },
        distortion: DistortionCoefficients::default(),
        undistort_iters: 5,
        lens_model: LensModel::Pinhole,
    }
}

fn resolve_calib(
    calibration: Option<&CameraCalibration>,
    width: u32,
    height: u32,
) -> (CalibCamera, bool) {
    if let Some(cal) = calibration
        && cal.is_calibrated()
        && cal.status_for(width, height) == CalibrationStatus::Calibrated
    {
        return (cal.calibration(), false);
    }
    (default_camera_for(width, height), true)
}

fn projection_from_se3(pose: &Se3Transform) -> ProjectionMatrix3x4 {
    let r = pose.rotation.m;
    let t = pose.translation;
    ProjectionMatrix3x4::new([
        [r[0][0], r[0][1], r[0][2], t.x],
        [r[1][0], r[1][1], r[1][2], t.y],
        [r[2][0], r[2][1], r[2][2], t.z],
    ])
}

fn rig_pose_for(
    reference_from_camera: &Se3Transform,
    extrinsics: Option<&CameraExtrinsics>,
) -> Option<mapping::RigPose> {
    let ext = extrinsics?;
    let rig_from_camera = ext.rig_from_camera.to_se3();
    let camera_from_rig = se3_inverse(rig_from_camera);
    let reference_from_rig = se3_compose(*reference_from_camera, camera_from_rig);
    Some(mapping::RigPose {
        reference_from_rig,
        covariance: [[0.0; 6]; 6],
    })
}

fn make_pose_estimate(
    reference_from_camera: Se3Transform,
    pose_from: mapping::PoseFrom,
    source: &'static str,
    rms_px: f64,
    points: usize,
    why: String,
    extrinsics: Option<&CameraExtrinsics>,
) -> mapping::PoseEstimate {
    mapping::PoseEstimate {
        reference_from_camera,
        covariance: [[0.0; 6]; 6],
        sigma: PoseSigma {
            position_m: [0.02, 0.02, 0.02],
            rotation_deg: [0.5, 0.5, 0.5],
        },
        pose_from,
        source,
        rms_px,
        points,
        hypotheses: Vec::new(),
        chosen: 0,
        why,
        rig: rig_pose_for(&reference_from_camera, extrinsics),
    }
}

fn rot_mul(a: RotationMatrix3, b: RotationMatrix3) -> RotationMatrix3 {
    let mut m = [[0.0f64; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            m[i][j] = a.m[i][0] * b.m[0][j] + a.m[i][1] * b.m[1][j] + a.m[i][2] * b.m[2][j];
        }
    }
    RotationMatrix3 { m }
}

fn rot_transpose(a: RotationMatrix3) -> RotationMatrix3 {
    RotationMatrix3 {
        m: [
            [a.m[0][0], a.m[1][0], a.m[2][0]],
            [a.m[0][1], a.m[1][1], a.m[2][1]],
            [a.m[0][2], a.m[1][2], a.m[2][2]],
        ],
    }
}

fn rot_point(r: RotationMatrix3, p: Point3) -> Point3 {
    Point3 {
        x: r.m[0][0] * p.x + r.m[0][1] * p.y + r.m[0][2] * p.z,
        y: r.m[1][0] * p.x + r.m[1][1] * p.y + r.m[1][2] * p.z,
        z: r.m[2][0] * p.x + r.m[2][1] * p.y + r.m[2][2] * p.z,
    }
}

fn rot_angle_rad(a: RotationMatrix3, b: RotationMatrix3) -> f64 {
    let mut trace = 0.0f64;
    for k in 0..3 {
        for i in 0..3 {
            trace += a.m[i][k] * b.m[i][k];
        }
    }
    ((trace - 1.0) * 0.5).clamp(-1.0, 1.0).acos()
}

fn orientation_to_rot(sample: &OrientationSample) -> Option<RotationMatrix3> {
    if !sample.valid {
        return None;
    }
    let (w, x, y, z) = (sample.qw, sample.qx, sample.qy, sample.qz);
    if !(w.is_finite() && x.is_finite() && y.is_finite() && z.is_finite()) {
        return None;
    }
    let norm = (w * w + x * x + y * y + z * z).sqrt();
    if !(norm > 1e-6 && norm.is_finite()) {
        return None;
    }
    let (w, x, y, z) = (w / norm, x / norm, y / norm, z / norm);
    let xx = x * x;
    let yy = y * y;
    let zz = z * z;
    let xy = x * y;
    let xz = x * z;
    let yz = y * z;
    let wx = w * x;
    let wy = w * y;
    let wz = w * z;
    Some(RotationMatrix3 {
        m: [
            [1.0 - 2.0 * (yy + zz), 2.0 * (xy - wz), 2.0 * (xz + wy)],
            [2.0 * (xy + wz), 1.0 - 2.0 * (xx + zz), 2.0 * (yz - wx)],
            [2.0 * (xz - wy), 2.0 * (yz + wx), 1.0 - 2.0 * (xx + yy)],
        ],
    })
}

/// Maps an IMU world-frame rotation delta `R_kf_from_curr_imu = R_kf^T * R_curr`
/// into the camera frame using optional `rig_from_camera` extrinsics.
fn camera_rot_delta_from_imu(
    r_kf_imu: RotationMatrix3,
    r_curr_imu: RotationMatrix3,
    extrinsics: Option<&CameraExtrinsics>,
) -> RotationMatrix3 {
    let r_kf_from_curr_imu = rot_mul(rot_transpose(r_kf_imu), r_curr_imu);
    if let Some(ext) = extrinsics {
        let r_rig_from_cam = ext.rig_from_camera.to_se3().rotation;
        let r_cam_from_rig = rot_transpose(r_rig_from_cam);
        rot_mul(r_cam_from_rig, rot_mul(r_kf_from_curr_imu, r_rig_from_cam))
    } else {
        r_kf_from_curr_imu
    }
}

/// Estimates small-angle camera rotation `R_curr_from_kf` from unit-ray
/// correspondences using Kabsch/Procrustes SVD-free Wahba approximation for
/// continuous tagless tracking when no IMU orientation is wired.
fn estimate_rotation_from_rays(
    prev_rays: &[Option<Point2>],
    curr_px: &[PixelCoordinate],
    camera: &CalibCamera,
    unit_prev: &mut Vec<Point3>,
    unit_curr: &mut Vec<Point3>,
) -> Option<RotationMatrix3> {
    unit_prev.clear();
    unit_curr.clear();
    for (&u0_opt, &p1) in prev_rays.iter().zip(curr_px.iter()) {
        let (Some(u0), Some(u1)) = (u0_opt, unproject_pixel(p1, camera)) else {
            continue;
        };
        let n0 = (u0.x * u0.x + u0.y * u0.y + 1.0).sqrt();
        let n1 = (u1.x * u1.x + u1.y * u1.y + 1.0).sqrt();
        unit_prev.push(Point3 {
            x: u0.x / n0,
            y: u0.y / n0,
            z: 1.0 / n0,
        });
        unit_curr.push(Point3 {
            x: u1.x / n1,
            y: u1.y / n1,
            z: 1.0 / n1,
        });
    }
    if unit_prev.len() < 6 {
        return None;
    }
    let mut r_est = se3_identity().rotation;
    // 3 Gauss-Newton steps on SO(3) minimizing sum ||R * u_i - v_i||^2
    // over normalized bearing vectors (robust Huber-like clipping).
    for _iter in 0..3 {
        let mut grad = [0.0f64; 3];
        let mut w_sum = 0.0f64;
        for (&u0, &b) in unit_prev.iter().zip(unit_curr.iter()) {
            let a = rot_point(r_est, u0);
            // Cross product a x b points along the incremental rotation axis from a -> b.
            let cx = a.y * b.z - a.z * b.y;
            let cy = a.z * b.x - a.x * b.z;
            let cz = a.x * b.y - a.y * b.x;
            let err = (cx * cx + cy * cy + cz * cz).sqrt();
            let w = if err > 0.15 { 0.15 / err } else { 1.0 };
            grad[0] += w * cx;
            grad[1] += w * cy;
            grad[2] += w * cz;
            w_sum += w;
        }
        if w_sum < 1e-6 {
            return None;
        }
        // For unit vectors around identity, Hessian ≈ (2/3) * w_sum * I.
        let scale = 1.5 / w_sum;
        let omega = [grad[0] * scale, grad[1] * scale, grad[2] * scale];
        let step_norm = (omega[0] * omega[0] + omega[1] * omega[1] + omega[2] * omega[2]).sqrt();
        if !step_norm.is_finite() {
            return None;
        }
        if step_norm < 1e-6 {
            break;
        }
        r_est = rot_mul(so3_exp(omega), r_est);
    }
    Some(r_est)
}

/// Solves a 3x3 symmetric linear system `A x = b` via Gaussian elimination with
/// partial pivoting (zero heap allocations).
fn solve_3x3(mut a: [[f64; 3]; 3], mut b: [f64; 3]) -> Option<[f64; 3]> {
    for col in 0..3 {
        let mut pivot_row = col;
        let mut pivot_val = a[col][col].abs();
        for (r, row) in a.iter().enumerate().skip(col + 1) {
            let v = row[col].abs();
            if v > pivot_val {
                pivot_val = v;
                pivot_row = r;
            }
        }
        if !(pivot_val > 1e-12 && pivot_val.is_finite()) {
            return None;
        }
        if pivot_row != col {
            a.swap(col, pivot_row);
            b.swap(col, pivot_row);
        }
        let inv_diag = 1.0 / a[col][col];
        for r in (col + 1)..3 {
            let factor = a[r][col] * inv_diag;
            for c in col..3 {
                a[r][c] -= factor * a[col][c];
            }
            b[r] -= factor * b[col];
        }
    }
    let mut x = [0.0f64; 3];
    for i in (0..3).rev() {
        let mut sum = b[i];
        for c in (i + 1)..3 {
            sum -= a[i][c] * x[c];
        }
        let v = sum / a[i][i];
        if !v.is_finite() {
            return None;
        }
        x[i] = v;
    }
    Some(x)
}

/// Estimates camera translation `t_curr_from_kf` (metres, at nominal monocular
/// depth `NOMINAL_DEPTH_M`) from de-rotated bearing correspondences given known
/// `r_curr_from_kf`, using 3-step Huber-reweighted 3x3 normal equations.
///
/// Exact linearized relation for `P_curr = R * P_kf + t` at depth `Z`:
///   `tx - x1 * tz = Z * qz * (x1 - qx / qz)`
///   `ty - y1 * tz = Z * qz * (y1 - qy / qz)`
/// Returns `Some((t_curr_from_kf, residual_parallax_px_median))` when at least
/// 6 valid bearing pairs agree.
fn estimate_translation_from_derotated_rays(
    prev_rays: &[Option<Point2>],
    curr_px: &[PixelCoordinate],
    camera: &CalibCamera,
    r_curr_from_kf: RotationMatrix3,
    scratch: &mut Vec<f64>,
) -> Option<(Translation3, f64)> {
    const NOMINAL_DEPTH_M: f64 = 1.5;
    let focal = camera.intrinsics.fx.abs().max(1.0);
    // Collect median de-rotated pixel residual first to strictly gate pure rotation.
    scratch.clear();
    let mut t = [0.0f64; 3];
    for iter in 0..3 {
        let mut ata = [[1e-4, 0.0, 0.0], [0.0, 1e-4, 0.0], [0.0, 0.0, 4e-4]];
        let mut atb = [0.0f64; 3];
        let mut valid_count = 0usize;
        for (&u0_opt, &p1_px) in prev_rays.iter().zip(curr_px.iter()) {
            let (Some(u0), Some(u1)) = (u0_opt, unproject_pixel(p1_px, camera)) else {
                continue;
            };
            let q = rot_point(
                r_curr_from_kf,
                Point3 {
                    x: u0.x,
                    y: u0.y,
                    z: 1.0,
                },
            );
            if q.z <= 0.1 {
                continue;
            }
            let p0x = q.x / q.z;
            let p0y = q.y / q.z;
            let dx = u1.x - p0x;
            let dy = u1.y - p0y;
            if iter == 0 {
                scratch.push(dx.hypot(dy) * focal);
            }
            let bx = NOMINAL_DEPTH_M * q.z * dx;
            let by = NOMINAL_DEPTH_M * q.z * dy;
            let w = if iter == 0 {
                1.0
            } else {
                let rx = (t[0] - u1.x * t[2]) - bx;
                let ry = (t[1] - u1.y * t[2]) - by;
                let err = rx.hypot(ry);
                if err > 0.08 { 0.08 / err } else { 1.0 }
            };
            // Row 1: [1, 0, -u1.x] * t = bx
            // Row 2: [0, 1, -u1.y] * t = by
            ata[0][0] += w;
            ata[0][2] -= w * u1.x;
            ata[1][1] += w;
            ata[1][2] -= w * u1.y;
            ata[2][2] += w * (u1.x * u1.x + u1.y * u1.y);
            atb[0] += w * bx;
            atb[1] += w * by;
            atb[2] -= w * (u1.x * bx + u1.y * by);
            valid_count += 1;
        }
        if valid_count < 6 {
            return None;
        }
        ata[2][0] = ata[0][2];
        ata[2][1] = ata[1][2];
        t = solve_3x3(ata, atb)?;
    }
    if scratch.len() < 6 {
        return None;
    }
    let mid = scratch.len() / 2;
    let (_, &mut med_px, _) = scratch.select_nth_unstable_by(mid, f64::total_cmp);
    let norm = (t[0] * t[0] + t[1] * t[1] + t[2] * t[2]).sqrt();
    if !norm.is_finite() {
        return None;
    }
    let max_step = 0.45;
    let scale = if norm > max_step {
        max_step / norm
    } else {
        1.0
    };
    Some((
        Translation3 {
            x: t[0] * scale,
            y: t[1] * scale,
            z: t[2] * scale,
        },
        med_px,
    ))
}

#[derive(Default)]
pub struct VoPoseState {
    frame_count: u64,
    next_kf_id: u64,
    initialized: bool,
    prev_reset: bool,
    kf_pose: Option<Se3Transform>,
    curr_pose: Option<Se3Transform>,
    kf_imu_rot: Option<RotationMatrix3>,
    kf_calib: Option<CalibCamera>,
    /// Keyframe track anchor `(u, v, cached_unprojected_ray)`.
    kf_tracks: HashMap<u64, (f64, f64, Option<Point2>)>,
    prev_px: Vec<PixelCoordinate>,
    prev_rays: Vec<Option<Point2>>,
    curr_px: Vec<PixelCoordinate>,
    matched_ids: Vec<u64>,
    parallaxes: Vec<f64>,
    trans_parallaxes: Vec<f64>,
    left_rays: Vec<Point2>,
    right_rays: Vec<Point2>,
    ray_indices: Vec<usize>,
    cos_angles: Vec<f64>,
    unit_prev: Vec<Point3>,
    unit_curr: Vec<Point3>,
    triangulated: Vec<VoKeyframePoint>,
    last_pose_out: Option<Arc<MapPose>>,
    pose_pool: OutputPool<MapPose>,
    kf_pool: OutputPool<VoKeyframe>,
    pts_pool: OutputPool<ImagePoints>,
}

fn cache_kf_tracks(
    kf_tracks: &mut HashMap<u64, (f64, f64, Option<Point2>)>,
    kf_calib: &mut Option<CalibCamera>,
    tracks: &FeatureTracks,
    camera: &CalibCamera,
) {
    kf_tracks.clear();
    *kf_calib = Some(*camera);
    for t in &tracks.tracks {
        let ray = unproject_pixel(PixelCoordinate { u: t.x, v: t.y }, camera)
            .map(|r| Point2 { x: r.x, y: r.y });
        kf_tracks.insert(t.id, (t.x, t.y, ray));
    }
}

/// Atomic visual-odometry pose estimator (`eidos:mapping.vo_pose`): estimates
/// camera motion continuously from `eidos:feature_tracks` + optional IMU
/// `orientation` (`lemnos:orientation`), de-rotates optical flow before
/// translational parallax gating so pure rotation never invents fake
/// translation, promotes keyframes on real translation parallax, and
/// supports live `reset` and `paused` triggers.
#[node(
    id = "eidos:mapping.vo_pose",
    summary = "Visual-odometry camera pose with optional IMU rotation tracking, pure-rotation gating, keyframe promotion, and reset/pause controls",
    inputs("frame", "tracks", "calibration", "extrinsics", "orientation", "reset", "paused", config = VoPoseConfig),
    outputs("pose", "keyframe", "tracking_state", "tracked_2d"),
    state(VoPoseState)
)]
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn mapping_vo_pose(
    frame: &StyxFrame,
    tracks: &FeatureTracks,
    calibration: Option<&CameraCalibration>,
    extrinsics: Option<&CameraExtrinsics>,
    orientation: Option<&OrientationSample>,
    reset: Option<bool>,
    paused: Option<bool>,
    config: VoPoseConfig,
    state: &mut VoPoseState,
) -> Result<
    (
        Arc<MapPose>,
        Option<Arc<VoKeyframe>>,
        String,
        Arc<ImagePoints>,
    ),
    Fault,
> {
    let stamp = FrameStamp::of(frame);
    let read = read_frame(frame).map_err(node_error)?;
    let (width, height) = frame_size(&read.frame_ref());
    let (camera, estimated_cal) = resolve_calib(calibration, width, height);

    let reset_now = reset == Some(true);
    let reset_edge = reset_now && !state.prev_reset;
    state.prev_reset = reset_now;
    if reset_edge {
        state.initialized = false;
        state.next_kf_id = 0;
        state.kf_pose = None;
        state.curr_pose = None;
        state.kf_imu_rot = None;
        state.kf_calib = None;
        state.kf_tracks.clear();
        state.last_pose_out = None;
    }

    let frame_idx = state.frame_count;
    state.frame_count += 1;

    let tracked_2d = state.pts_pool.fill(
        || Ok::<_, Fault>(ImagePoints::default()),
        |out| {
            out.stamp = stamp;
            out.image = Some(ImageSize { width, height });
            out.points.clear();
            out.points
                .extend(tracks.tracks.iter().map(|t| ImagePoint { x: t.x, y: t.y }));
            Ok(())
        },
    )?;

    if paused == Some(true)
        && let Some(frozen) = state.last_pose_out.as_ref()
    {
        return Ok((Arc::clone(frozen), None, "paused".to_owned(), tracked_2d));
    }

    let imu_rot = orientation.and_then(orientation_to_rot);
    let min_inliers = config.min_inliers.max(8) as usize;
    let mut emitted_kf: Option<Arc<VoKeyframe>> = None;
    let state_str: &'static str;
    let reason: String;
    let estimate: Option<mapping::PoseEstimate>;

    if !state.initialized {
        let init_rot = imu_rot.unwrap_or_else(|| se3_identity().rotation);
        let id_pose = Se3Transform {
            rotation: init_rot,
            translation: Translation3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        };
        state.kf_pose = Some(id_pose);
        state.curr_pose = Some(id_pose);
        state.kf_imu_rot = imu_rot;
        cache_kf_tracks(&mut state.kf_tracks, &mut state.kf_calib, tracks, &camera);
        state.initialized = !state.kf_tracks.is_empty() || imu_rot.is_some();
        if state.initialized {
            let kf_id = state.next_kf_id;
            state.next_kf_id += 1;
            let kf = state.kf_pool.fill(
                || Ok::<_, Fault>(VoKeyframe::default()),
                |out| {
                    out.id = kf_id;
                    out.frame = frame_idx;
                    out.stamp = stamp;
                    out.reference_from_camera = Pose3::from_se3(&id_pose);
                    out.median_parallax_px = 0.0;
                    out.inlier_count = tracks.tracks.len() as u32;
                    out.points.clear();
                    Ok(())
                },
            )?;
            emitted_kf = Some(kf);
            state_str = "bootstrapping";
            reason = format!("initialized keyframe 0 with {} tracks", tracks.tracks.len());
            estimate = Some(make_pose_estimate(
                id_pose,
                mapping::PoseFrom::Features,
                "vo_init",
                0.0,
                tracks.tracks.len(),
                reason.clone(),
                extrinsics,
            ));
        } else {
            state_str = "bootstrapping";
            reason = "waiting for initial feature tracks".to_owned();
            estimate = None;
        }
    } else {
        let kf_pose = state.kf_pose.unwrap_or_else(se3_identity);
        // Compute live camera-frame rotation delta from IMU if both keyframe and current IMU are valid.
        let imu_cam_delta = match (state.kf_imu_rot, imu_rot) {
            (Some(r_kf), Some(r_curr)) => Some(camera_rot_delta_from_imu(r_kf, r_curr, extrinsics)),
            _ => None,
        };
        if state.kf_imu_rot.is_none() && imu_rot.is_some() {
            state.kf_imu_rot = imu_rot;
        }
        let imu_live_rot =
            imu_cam_delta.map(|r_kf_from_curr| rot_mul(kf_pose.rotation, r_kf_from_curr));

        state.prev_px.clear();
        state.prev_rays.clear();
        state.curr_px.clear();
        state.matched_ids.clear();
        state.parallaxes.clear();
        state.trans_parallaxes.clear();

        if state.kf_calib != Some(camera) {
            state.kf_calib = Some(camera);
            for (kx, ky, ray) in state.kf_tracks.values_mut() {
                *ray = unproject_pixel(PixelCoordinate { u: *kx, v: *ky }, &camera)
                    .map(|r| Point2 { x: r.x, y: r.y });
            }
        }

        let r_curr_from_kf_imu = imu_cam_delta.map(rot_transpose);
        for t in &tracks.tracks {
            if let Some(&(kx, ky, ray0_opt)) = state.kf_tracks.get(&t.id) {
                let p0 = PixelCoordinate { u: kx, v: ky };
                let p1 = PixelCoordinate { u: t.x, v: t.y };
                let dist = (t.x - kx).hypot(t.y - ky);
                state.prev_px.push(p0);
                state.prev_rays.push(ray0_opt);
                state.curr_px.push(p1);
                state.matched_ids.push(t.id);
                state.parallaxes.push(dist);
                if let Some(r_cfk) = r_curr_from_kf_imu
                    && let Some(ray0) = ray0_opt
                {
                    let ray_rot = rot_point(
                        r_cfk,
                        Point3 {
                            x: ray0.x,
                            y: ray0.y,
                            z: 1.0,
                        },
                    );
                    if let Some(pred) = project_camera_point_checked(ray_rot, &camera) {
                        state
                            .trans_parallaxes
                            .push((p1.u - pred.u).hypot(p1.v - pred.v));
                    }
                }
            }
        }

        if state.matched_ids.len() < min_inliers {
            // Re-anchor keyframe tracks at the live IMU-rotated pose (or held pose) so fast
            // rotations never drop tracking or invent fake translation.
            let anchor = match imu_live_rot {
                Some(r) => Se3Transform {
                    rotation: r,
                    translation: kf_pose.translation,
                },
                None => state.curr_pose.unwrap_or(kf_pose),
            };
            state.kf_pose = Some(anchor);
            state.curr_pose = Some(anchor);
            state.kf_imu_rot = imu_rot;
            cache_kf_tracks(&mut state.kf_tracks, &mut state.kf_calib, tracks, &camera);
            if imu_live_rot.is_some() {
                state_str = "tracking";
                reason = format!(
                    "re-anchored {} tracks with live IMU orientation",
                    state.kf_tracks.len()
                );
                estimate = Some(make_pose_estimate(
                    anchor,
                    mapping::PoseFrom::Features,
                    "vo_imu_rot",
                    0.0,
                    state.kf_tracks.len(),
                    reason.clone(),
                    extrinsics,
                ));
            } else {
                state_str = "lost";
                reason = format!(
                    "matched {} tracks < min_inliers {}",
                    state.matched_ids.len(),
                    min_inliers
                );
                estimate = None;
            }
        } else {
            let mid = state.parallaxes.len() / 2;
            let (_, &mut median_parallax, _) =
                state.parallaxes.select_nth_unstable_by(mid, f64::total_cmp);

            // When IMU orientation is available, gate translation strictly on
            // de-rotated (translational) parallax so pure camera rotation never
            // triggers essential-matrix RANSAC or invents fake outward translation!
            let effective_trans_parallax = if state.trans_parallaxes.len() >= min_inliers {
                let tmid = state.trans_parallaxes.len() / 2;
                let (_, &mut mp, _) = state
                    .trans_parallaxes
                    .select_nth_unstable_by(tmid, f64::total_cmp);
                mp
            } else {
                median_parallax
            };

            if effective_trans_parallax >= config.keyframe_min_parallax_px {
                // Fast, planar-safe IMU-known-rotation keyframe promotion:
                // When live IMU orientation provides `R_curr_from_kf`, solving translation directly
                // via Huber-IRLS de-rotated bearing equations avoids 8-point essential-matrix planar
                // degeneracy on flat walls/floors AND guarantees C0 scale continuity across
                // keyframe promotion (zero backwards snap when crossing `keyframe_min_parallax_px`).
                if let Some(r_imu) = r_curr_from_kf_imu
                    && let Some((t_cfk, res_px)) = estimate_translation_from_derotated_rays(
                        &state.prev_rays,
                        &state.curr_px,
                        &camera,
                        r_imu,
                        &mut state.cos_angles,
                    )
                    && res_px >= 2.0
                {
                    let curr_from_kf = Se3Transform {
                        rotation: r_imu,
                        translation: t_cfk,
                    };
                    let p_kf = projection_from_se3(&se3_identity());
                    let p_curr = projection_from_se3(&curr_from_kf);
                    state.triangulated.clear();
                    for (idx, (&u0_opt, &p1_px)) in
                        state.prev_rays.iter().zip(state.curr_px.iter()).enumerate()
                    {
                        if let (Some(u0), Some(u1)) = (u0_opt, unproject_pixel(p1_px, &camera))
                            && let Ok(tri) =
                                triangulate_point(p_kf, p_curr, u0, Point2 { x: u1.x, y: u1.y })
                            && tri.point.z > 0.05
                            && tri.point.z < 50.0
                        {
                            let world_pt = transform_point(&kf_pose, tri.point);
                            state.triangulated.push(VoKeyframePoint {
                                track_id: state.matched_ids[idx] as u32,
                                x: world_pt.x as f32,
                                y: world_pt.y as f32,
                                z: world_pt.z as f32,
                                u: p1_px.u as f32,
                                v: p1_px.v as f32,
                            });
                        }
                    }
                    let new_pose = se3_compose(kf_pose, se3_inverse(curr_from_kf));
                    state.curr_pose = Some(new_pose);
                    state.kf_pose = Some(new_pose);
                    state.kf_imu_rot = imu_rot;
                    cache_kf_tracks(&mut state.kf_tracks, &mut state.kf_calib, tracks, &camera);

                    let kf_id = state.next_kf_id;
                    state.next_kf_id += 1;
                    let matched_n = state.matched_ids.len() as u32;
                    let triangulated = &state.triangulated;
                    let kf = state.kf_pool.fill(
                        || Ok::<_, Fault>(VoKeyframe::default()),
                        |out| {
                            out.id = kf_id;
                            out.frame = frame_idx;
                            out.stamp = stamp;
                            out.reference_from_camera = Pose3::from_se3(&new_pose);
                            out.median_parallax_px = res_px;
                            out.inlier_count = matched_n;
                            out.points.clear();
                            out.points.extend_from_slice(triangulated);
                            Ok(())
                        },
                    )?;
                    emitted_kf = Some(kf);
                    state_str = "tracking";
                    reason = format!(
                        "keyframe {kf_id} promoted with IMU+flow ({matched_n} tracks, {res_px:.1}px parallax)"
                    );
                    estimate = Some(make_pose_estimate(
                        new_pose,
                        mapping::PoseFrom::Features,
                        "vo_imu_kf",
                        config.ransac_threshold_px * 0.5,
                        matched_n as usize,
                        reason.clone(),
                        extrinsics,
                    ));
                } else {
                    let ransac_cfg = EpipolarRansacConfig {
                        threshold: config.ransac_threshold_px.max(0.1),
                        confidence: 0.99,
                        max_iterations: 400,
                        seed: frame_idx.wrapping_mul(6364136223846793005).wrapping_add(1),
                    };
                    match estimate_essential_ransac(
                        &state.prev_px,
                        &state.curr_px,
                        &camera,
                        &camera,
                        ransac_cfg,
                    ) {
                        Ok(ess) if ess.inliers.len() >= min_inliers => {
                            state.left_rays.clear();
                            state.right_rays.clear();
                            state.ray_indices.clear();
                            for &idx in &ess.inliers {
                                if let (Some(r0), Some(r1)) = (
                                    state.prev_rays[idx],
                                    unproject_pixel(state.curr_px[idx], &camera),
                                ) {
                                    state.left_rays.push(r0);
                                    state.right_rays.push(Point2 { x: r1.x, y: r1.y });
                                    state.ray_indices.push(idx);
                                }
                            }
                            match recover_pose(
                                ess.essential,
                                &state.left_rays,
                                &state.right_rays,
                                RECOVER_POSE_DISTANCE,
                            ) {
                                Ok(rec) if rec.inliers.len() >= 4 => {
                                    // Gate essential-matrix rotation against IMU rotation when available
                                    // to reject degenerate pure-rotation / ambiguous essential flips.
                                    let imu_disagrees = r_curr_from_kf_imu.is_some_and(|r_imu| {
                                        rot_angle_rad(rec.rotation, r_imu) > 25.0_f64.to_radians()
                                    });
                                    // Also check visual ray triangulation angle even without IMU so
                                    // pure camera rotation cannot spray fake outward translation.
                                    let step_scale = (1.5 * effective_trans_parallax
                                        / camera.intrinsics.fx.max(1.0))
                                    .clamp(0.05, 0.5);
                                    let use_rot_curr_from_kf =
                                        r_curr_from_kf_imu.unwrap_or(rec.rotation);
                                    let curr_from_kf = Se3Transform {
                                        rotation: use_rot_curr_from_kf,
                                        translation: Translation3 {
                                            x: rec.translation.x * step_scale,
                                            y: rec.translation.y * step_scale,
                                            z: rec.translation.z * step_scale,
                                        },
                                    };
                                    let p_kf = projection_from_se3(&se3_identity());
                                    let p_curr = projection_from_se3(&curr_from_kf);
                                    state.triangulated.clear();
                                    state.cos_angles.clear();
                                    let r_kf_from_curr = rot_transpose(use_rot_curr_from_kf);
                                    for &ri in &rec.inliers {
                                        if let Ok(tri) = triangulate_point(
                                            p_kf,
                                            p_curr,
                                            state.left_rays[ri],
                                            state.right_rays[ri],
                                        ) && tri.point.z > 0.05
                                            && tri.point.z < 50.0
                                        {
                                            // Ray convergence angle between view 0 and view 1 in kf frame.
                                            let v0 = Point3 {
                                                x: state.left_rays[ri].x,
                                                y: state.left_rays[ri].y,
                                                z: 1.0,
                                            };
                                            let v1 = rot_point(
                                                r_kf_from_curr,
                                                Point3 {
                                                    x: state.right_rays[ri].x,
                                                    y: state.right_rays[ri].y,
                                                    z: 1.0,
                                                },
                                            );
                                            let n0 =
                                                (v0.x * v0.x + v0.y * v0.y + v0.z * v0.z).sqrt();
                                            let n1 =
                                                (v1.x * v1.x + v1.y * v1.y + v1.z * v1.z).sqrt();
                                            if n0 > 1e-9 && n1 > 1e-9 {
                                                let c = ((v0.x * v1.x + v0.y * v1.y + v0.z * v1.z)
                                                    / (n0 * n1))
                                                    .clamp(-1.0, 1.0);
                                                state.cos_angles.push(c);
                                            }
                                            let world_pt = transform_point(&kf_pose, tri.point);
                                            let orig_idx = state.ray_indices[ri];
                                            state.triangulated.push(VoKeyframePoint {
                                                track_id: state.matched_ids[orig_idx] as u32,
                                                x: world_pt.x as f32,
                                                y: world_pt.y as f32,
                                                z: world_pt.z as f32,
                                                u: state.curr_px[orig_idx].u as f32,
                                                v: state.curr_px[orig_idx].v as f32,
                                            });
                                        }
                                    }
                                    // Pure rotation produces near-zero parallax angle (< 0.35 deg) even
                                    // when image flow is large.
                                    let low_tri_angle = if !state.cos_angles.is_empty() {
                                        let cm = state.cos_angles.len() / 2;
                                        let (_, &mut med_cos, _) = state
                                            .cos_angles
                                            .select_nth_unstable_by(cm, f64::total_cmp);
                                        med_cos.acos() < 0.35_f64.to_radians()
                                    } else {
                                        true
                                    };

                                    if imu_disagrees || (imu_live_rot.is_none() && low_tri_angle) {
                                        let pure_rot = imu_live_rot.unwrap_or_else(|| {
                                            rot_mul(kf_pose.rotation, r_kf_from_curr)
                                        });
                                        let rot_pose = Se3Transform {
                                            rotation: pure_rot,
                                            translation: kf_pose.translation,
                                        };
                                        state.curr_pose = Some(rot_pose);
                                        state_str = "tracking";
                                        reason = format!(
                                            "pure rotation / degenerate baseline gated ({effective_trans_parallax:.1}px); holding translation"
                                        );
                                        estimate = Some(make_pose_estimate(
                                            rot_pose,
                                            mapping::PoseFrom::Features,
                                            "vo_rot_only",
                                            0.0,
                                            rec.inliers.len(),
                                            reason.clone(),
                                            extrinsics,
                                        ));
                                    } else {
                                        let kf_from_curr = se3_inverse(curr_from_kf);
                                        let new_pose = se3_compose(kf_pose, kf_from_curr);
                                        state.curr_pose = Some(new_pose);
                                        state.kf_pose = Some(new_pose);
                                        state.kf_imu_rot = imu_rot;
                                        cache_kf_tracks(
                                            &mut state.kf_tracks,
                                            &mut state.kf_calib,
                                            tracks,
                                            &camera,
                                        );

                                        let kf_id = state.next_kf_id;
                                        state.next_kf_id += 1;
                                        let inlier_count = rec.inliers.len() as u32;
                                        let triangulated = &state.triangulated;
                                        let kf = state.kf_pool.fill(
                                            || Ok::<_, Fault>(VoKeyframe::default()),
                                            |out| {
                                                out.id = kf_id;
                                                out.frame = frame_idx;
                                                out.stamp = stamp;
                                                out.reference_from_camera =
                                                    Pose3::from_se3(&new_pose);
                                                out.median_parallax_px = effective_trans_parallax;
                                                out.inlier_count = inlier_count;
                                                out.points.clear();
                                                out.points.extend_from_slice(triangulated);
                                                Ok(())
                                            },
                                        )?;
                                        emitted_kf = Some(kf);
                                        state_str = "tracking";
                                        reason = format!(
                                            "keyframe {kf_id} promoted ({inlier_count} inliers, {effective_trans_parallax:.1}px parallax)"
                                        );
                                        estimate = Some(make_pose_estimate(
                                            new_pose,
                                            mapping::PoseFrom::Features,
                                            "vo_essential",
                                            config.ransac_threshold_px * 0.5,
                                            inlier_count as usize,
                                            reason.clone(),
                                            extrinsics,
                                        ));
                                    }
                                }
                                _ => {
                                    // Essential matrix pose recovery was degenerate on small-baseline
                                    // handheld motion: fall back to de-rotated 3x3 linear translation
                                    // when rotation is well-conditioned and residual parallax is real.
                                    let fallback_rot = r_curr_from_kf_imu.or_else(|| {
                                        estimate_rotation_from_rays(
                                            &state.prev_rays,
                                            &state.curr_px,
                                            &camera,
                                            &mut state.unit_prev,
                                            &mut state.unit_curr,
                                        )
                                    });
                                    if let Some(r_cfk) = fallback_rot
                                        && let Some((t_cfk, res_px)) =
                                            estimate_translation_from_derotated_rays(
                                                &state.prev_rays,
                                                &state.curr_px,
                                                &camera,
                                                r_cfk,
                                                &mut state.cos_angles,
                                            )
                                        && res_px >= 2.0
                                    {
                                        let curr_from_kf = Se3Transform {
                                            rotation: r_cfk,
                                            translation: t_cfk,
                                        };
                                        let new_pose =
                                            se3_compose(kf_pose, se3_inverse(curr_from_kf));
                                        state.curr_pose = Some(new_pose);
                                        state.kf_pose = Some(new_pose);
                                        state.kf_imu_rot = imu_rot;
                                        cache_kf_tracks(
                                            &mut state.kf_tracks,
                                            &mut state.kf_calib,
                                            tracks,
                                            &camera,
                                        );
                                        let kf_id = state.next_kf_id;
                                        state.next_kf_id += 1;
                                        let matched_n = state.matched_ids.len() as u32;
                                        let kf = state.kf_pool.fill(
                                            || Ok::<_, Fault>(VoKeyframe::default()),
                                            |out| {
                                                out.id = kf_id;
                                                out.frame = frame_idx;
                                                out.stamp = stamp;
                                                out.reference_from_camera =
                                                    Pose3::from_se3(&new_pose);
                                                out.median_parallax_px = res_px;
                                                out.inlier_count = matched_n;
                                                out.points.clear();
                                                Ok(())
                                            },
                                        )?;
                                        emitted_kf = Some(kf);
                                        state_str = "tracking";
                                        reason = format!(
                                            "keyframe {kf_id} promoted via de-rotated flow ({matched_n} tracks, {res_px:.1}px parallax)"
                                        );
                                        estimate = Some(make_pose_estimate(
                                            new_pose,
                                            mapping::PoseFrom::Features,
                                            "vo_flow_kf",
                                            config.ransac_threshold_px,
                                            matched_n as usize,
                                            reason.clone(),
                                            extrinsics,
                                        ));
                                    } else {
                                        let held = match imu_live_rot {
                                            Some(r) => Se3Transform {
                                                rotation: r,
                                                translation: kf_pose.translation,
                                            },
                                            None => state.curr_pose.unwrap_or(kf_pose),
                                        };
                                        state.curr_pose = Some(held);
                                        state_str = "tracking";
                                        reason = format!(
                                            "epipolar pose degenerate at {effective_trans_parallax:.1}px parallax; holding translation"
                                        );
                                        estimate = Some(make_pose_estimate(
                                            held,
                                            mapping::PoseFrom::Features,
                                            if imu_live_rot.is_some() {
                                                "vo_imu_rot"
                                            } else {
                                                "vo_hold"
                                            },
                                            0.0,
                                            state.matched_ids.len(),
                                            reason.clone(),
                                            extrinsics,
                                        ));
                                    }
                                }
                            }
                        }
                        _ => {
                            let fallback_rot = r_curr_from_kf_imu.or_else(|| {
                                estimate_rotation_from_rays(
                                    &state.prev_rays,
                                    &state.curr_px,
                                    &camera,
                                    &mut state.unit_prev,
                                    &mut state.unit_curr,
                                )
                            });
                            if let Some(r_cfk) = fallback_rot
                                && let Some((t_cfk, res_px)) =
                                    estimate_translation_from_derotated_rays(
                                        &state.prev_rays,
                                        &state.curr_px,
                                        &camera,
                                        r_cfk,
                                        &mut state.cos_angles,
                                    )
                                && res_px >= 2.0
                            {
                                let curr_from_kf = Se3Transform {
                                    rotation: r_cfk,
                                    translation: t_cfk,
                                };
                                let new_pose = se3_compose(kf_pose, se3_inverse(curr_from_kf));
                                state.curr_pose = Some(new_pose);
                                state.kf_pose = Some(new_pose);
                                state.kf_imu_rot = imu_rot;
                                cache_kf_tracks(
                                    &mut state.kf_tracks,
                                    &mut state.kf_calib,
                                    tracks,
                                    &camera,
                                );
                                let kf_id = state.next_kf_id;
                                state.next_kf_id += 1;
                                let matched_n = state.matched_ids.len() as u32;
                                let kf = state.kf_pool.fill(
                                    || Ok::<_, Fault>(VoKeyframe::default()),
                                    |out| {
                                        out.id = kf_id;
                                        out.frame = frame_idx;
                                        out.stamp = stamp;
                                        out.reference_from_camera = Pose3::from_se3(&new_pose);
                                        out.median_parallax_px = res_px;
                                        out.inlier_count = matched_n;
                                        out.points.clear();
                                        Ok(())
                                    },
                                )?;
                                emitted_kf = Some(kf);
                                state_str = "tracking";
                                reason = format!(
                                    "keyframe {kf_id} promoted via de-rotated flow ({matched_n} tracks, {res_px:.1}px parallax)"
                                );
                                estimate = Some(make_pose_estimate(
                                    new_pose,
                                    mapping::PoseFrom::Features,
                                    "vo_flow_kf",
                                    config.ransac_threshold_px,
                                    matched_n as usize,
                                    reason.clone(),
                                    extrinsics,
                                ));
                            } else {
                                let held = match imu_live_rot {
                                    Some(r) => Se3Transform {
                                        rotation: r,
                                        translation: kf_pose.translation,
                                    },
                                    None => state.curr_pose.unwrap_or(kf_pose),
                                };
                                state.curr_pose = Some(held);
                                state_str = "tracking";
                                reason = format!(
                                    "essential RANSAC below min_inliers ({min_inliers}); holding translation"
                                );
                                estimate = Some(make_pose_estimate(
                                    held,
                                    mapping::PoseFrom::Features,
                                    if imu_live_rot.is_some() {
                                        "vo_imu_rot"
                                    } else {
                                        "vo_hold"
                                    },
                                    0.0,
                                    state.matched_ids.len(),
                                    reason.clone(),
                                    extrinsics,
                                ));
                            }
                        }
                    }
                }
            } else {
                // Below keyframe promotion threshold: track camera rotation AND smooth
                // sub-keyframe translation continuously every frame (pure rotation with
                // < 2.0 px de-rotated flow still holds exact zero fake translation!).
                let mut method = "vo_tracks";
                let live_pose = if let Some(r_live) = imu_live_rot {
                    let r_cfk = r_curr_from_kf_imu.expect("imu_live_rot implies delta");
                    let p = if effective_trans_parallax >= 2.0
                        && let Some((t_cfk, res_px)) = estimate_translation_from_derotated_rays(
                            &state.prev_rays,
                            &state.curr_px,
                            &camera,
                            r_cfk,
                            &mut state.cos_angles,
                        )
                        && res_px >= 2.0
                    {
                        method = "vo_imu_flow";
                        se3_compose(
                            kf_pose,
                            se3_inverse(Se3Transform {
                                rotation: r_cfk,
                                translation: t_cfk,
                            }),
                        )
                    } else {
                        method = "vo_imu_rot";
                        Se3Transform {
                            rotation: r_live,
                            translation: kf_pose.translation,
                        }
                    };
                    // Refresh keyframe track anchor during large pure rotations so 360° spins
                    // stay continuously tracked without ever inventing translation.
                    if imu_cam_delta.is_some_and(|d| {
                        rot_angle_rad(se3_identity().rotation, d) > 20.0_f64.to_radians()
                    }) && state.matched_ids.len() < min_inliers * 2
                    {
                        state.kf_pose = Some(p);
                        state.kf_imu_rot = imu_rot;
                        cache_kf_tracks(&mut state.kf_tracks, &mut state.kf_calib, tracks, &camera);
                    }
                    p
                } else if median_parallax >= 0.5
                    && let Some(r_curr_from_kf) = estimate_rotation_from_rays(
                        &state.prev_rays,
                        &state.curr_px,
                        &camera,
                        &mut state.unit_prev,
                        &mut state.unit_curr,
                    )
                {
                    if median_parallax >= 2.0
                        && let Some((t_cfk, res_px)) = estimate_translation_from_derotated_rays(
                            &state.prev_rays,
                            &state.curr_px,
                            &camera,
                            r_curr_from_kf,
                            &mut state.cos_angles,
                        )
                        && res_px >= 2.0
                    {
                        method = "vo_flow";
                        se3_compose(
                            kf_pose,
                            se3_inverse(Se3Transform {
                                rotation: r_curr_from_kf,
                                translation: t_cfk,
                            }),
                        )
                    } else {
                        Se3Transform {
                            rotation: rot_mul(kf_pose.rotation, rot_transpose(r_curr_from_kf)),
                            translation: kf_pose.translation,
                        }
                    }
                } else {
                    state.curr_pose.unwrap_or(kf_pose)
                };
                state.curr_pose = Some(live_pose);
                state_str = "tracking";
                reason = format!(
                    "tracking {} matches (trans_parallax {effective_trans_parallax:.1}px < {:.1}px)",
                    state.matched_ids.len(),
                    config.keyframe_min_parallax_px
                );
                estimate = Some(make_pose_estimate(
                    live_pose,
                    mapping::PoseFrom::Features,
                    method,
                    0.0,
                    state.matched_ids.len(),
                    reason.clone(),
                    extrinsics,
                ));
            }
        }
    }

    let pose = state.pose_pool.fill(
        || Ok::<_, Fault>(MapPose::default()),
        |out| {
            out.frame = frame_idx;
            out.t_ns = stamp.timestamp_ns as i64;
            out.sequence = stamp.sequence;
            out.state = state_str;
            out.reason.clone_from(&reason);
            out.estimate = estimate.clone();
            out.weak = None;
            out.calibration = mapping::CalibrationInfo {
                estimated: estimated_cal,
                rms_px: 0.0,
                views: 0,
                frames: frame_idx as usize,
                revision: 0,
                converged: !estimated_cal,
                width: width as usize,
                height: height as usize,
                ..mapping::CalibrationInfo::default()
            };
            out.camera = Some(camera);
            out.alignment = mapping::AlignmentState {
                aligned: false,
                matched_tags: 0,
                residual_m: 0.0,
            };
            out.features.clear();
            out.features
                .extend(tracks.tracks.iter().map(|t| mapping::TrackedFeature {
                    id: t.id as u32,
                    u: t.x as f32,
                    v: t.y as f32,
                }));
            out.predicted = None;
            Ok(())
        },
    )?;

    state.last_pose_out = Some(Arc::clone(&pose));
    Ok((pose, emitted_kf, state_str.to_owned(), tracked_2d))
}

// ---------------------------------------------------------------------------
// 3. eidos:mapping.tag_fuse
// ---------------------------------------------------------------------------

/// Configuration for `eidos:mapping.tag_fuse`.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig)]
pub struct TagFuseConfig {
    #[port(
        default = 0.7,
        min = 0.0,
        max = 1.0,
        step = 0.05,
        label = "Tag weight",
        group = "Fusion",
        description = "Blend weight [0, 1] of the fiducial tag pose constraint relative to the incoming visual-odometry pose (1.0 snaps fully to tag pose)."
    )]
    pub tag_weight: f64,
    #[port(
        default = 4.0,
        min = 0.1,
        max = 100.0,
        step = 0.1,
        label = "Max reprojection error",
        unit = "px",
        group = "Fusion",
        description = "Reject tag pose constraints whose RMS corner reprojection error exceeds this threshold."
    )]
    pub max_reproj_px: f64,
    #[port(
        default = 0.1651,
        min = 0.001,
        max = 10.0,
        step = 0.0001,
        label = "Tag size",
        unit = "m",
        group = "Tags",
        description = "Fallback tag side length in metres when no known tag layout is connected."
    )]
    pub tag_size_m: f64,
}

impl Default for TagFuseConfig {
    fn default() -> Self {
        Self {
            tag_weight: 0.7,
            max_reproj_px: 4.0,
            tag_size_m: 0.1651,
        }
    }
}

/// Geodesic SE(3) blend between `base` (`alpha = 0`) and `target` (`alpha = 1`).
fn blend_se3(base: &Se3Transform, target: &Se3Transform, alpha: f64) -> Se3Transform {
    let a = alpha.clamp(0.0, 1.0);
    if a <= 0.0 {
        return *base;
    }
    if a >= 1.0 {
        return *target;
    }
    // Rotation: R_out = R_base * exp(a * log(R_base^T * R_target)).
    let rel_se3 = se3_compose(se3_inverse(*base), *target);
    let omega = so3_log(rel_se3.rotation);
    let step_r = so3_exp([omega[0] * a, omega[1] * a, omega[2] * a]).m;
    let r_base = base.rotation.m;
    let mut r_out = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            for k in 0..3 {
                r_out[i][j] += r_base[i][k] * step_r[k][j];
            }
        }
    }
    let t_out = Translation3 {
        x: base.translation.x + a * (target.translation.x - base.translation.x),
        y: base.translation.y + a * (target.translation.y - base.translation.y),
        z: base.translation.z + a * (target.translation.z - base.translation.z),
    };
    Se3Transform {
        rotation: eidos_calibration::RotationMatrix3 { m: r_out },
        translation: t_out,
    }
}

#[derive(Default)]
pub struct TagFuseState {
    cached_layout: Option<KnownTagPoses>,
    estimator: Option<MultiTagPoseEstimator>,
    multi_pose: eidos_calibration::MultiTagPose,
    outputs: OutputPool<MapPose>,
}

/// Atomic fiducial tag fusion stage (`eidos:mapping.tag_fuse`): fuses an
/// incoming visual-odometry `eidos:map_pose` with external AprilTag/ArUco
/// detections (such as those subscribed from an `apriltag-live` pipeline) and
/// optional known tag layout without running any duplicate AprilTag detection.
#[node(
    id = "eidos:mapping.tag_fuse",
    summary = "Fuse VO camera pose with external AprilTag/ArUco detections and optional known tag layout",
    inputs("pose", "detections", "refined_corners", "layout", "extrinsics", "calibration", config = TagFuseConfig),
    outputs("fused_pose", "tag_count", "constraint_active"),
    state(TagFuseState)
)]
#[allow(clippy::too_many_arguments)]
pub fn mapping_tag_fuse(
    pose: &MapPose,
    detections: Option<&Detections>,
    refined_corners: Option<&RefinedCorners>,
    layout: Option<&KnownTagPoses>,
    extrinsics: Option<&CameraExtrinsics>,
    calibration: Option<&CameraCalibration>,
    config: TagFuseConfig,
    state: &mut TagFuseState,
) -> Result<(Arc<MapPose>, u32, bool), Fault> {
    let mut tag_count = 0u32;
    let mut constraint_active = false;
    let mut solved_pose: Option<(Se3Transform, f64, u32, bool)> = None;

    if let Some(dets) = detections
        && !dets.detections.items.is_empty()
    {
        let camera = if let Some(cal) = calibration
            && cal.is_calibrated()
        {
            cal.calibration()
        } else if let Some(cam) = pose.camera {
            cam
        } else {
            default_camera_for(dets.frame_width.max(640), dets.frame_height.max(480))
        };

        let (corners_opt, _) = dets.best_corners(refined_corners.map(|r| &r.corners));

        if let Some(known) = layout
            && !known.tags.is_empty()
        {
            let stale = state.cached_layout.as_ref() != Some(known);
            if stale {
                state.cached_layout = Some(known.clone());
                state.estimator = Some(MultiTagPoseEstimator::new(
                    known.to_known_tags(),
                    InnerMultiTagConfig::default(),
                ));
            }
            if let Some(est) = state.estimator.as_mut() {
                let ext = extrinsics.map(CameraExtrinsics::extrinsics);
                if est
                    .apply_into(
                        MultiTagPoseArgs {
                            tags: TagCornersArgs {
                                detections: &dets.detections,
                                corners: corners_opt,
                                calibration: &camera,
                            },
                            extrinsics: ext.as_ref(),
                        },
                        &mut state.multi_pose,
                    )
                    .is_ok()
                    && state.multi_pose.valid
                {
                    let used = state.multi_pose.inlier_tags;
                    let rms = state.multi_pose.rms_px;
                    tag_count = used;
                    if used > 0 && rms.is_finite() && rms <= config.max_reproj_px {
                        solved_pose =
                            Some((state.multi_pose.reference_from_camera, rms, used, true));
                    }
                }
            }
        } else {
            // No known layout: solve the first detected tag via square PnP and
            // treat that tag's frame as the reference anchor (`reference_from_camera = inv(camera_from_tag)`).
            let det = &dets.detections.items[0];
            let img_pts = if let Some(rc) = corners_opt
                && let Some(q) = rc.items.first()
            {
                [
                    PixelCoordinate {
                        u: f64::from(q.corners[0].x),
                        v: f64::from(q.corners[0].y),
                    },
                    PixelCoordinate {
                        u: f64::from(q.corners[1].x),
                        v: f64::from(q.corners[1].y),
                    },
                    PixelCoordinate {
                        u: f64::from(q.corners[2].x),
                        v: f64::from(q.corners[2].y),
                    },
                    PixelCoordinate {
                        u: f64::from(q.corners[3].x),
                        v: f64::from(q.corners[3].y),
                    },
                ]
            } else {
                [
                    PixelCoordinate {
                        u: f64::from(det.quad.corners[0].x),
                        v: f64::from(det.quad.corners[0].y),
                    },
                    PixelCoordinate {
                        u: f64::from(det.quad.corners[1].x),
                        v: f64::from(det.quad.corners[1].y),
                    },
                    PixelCoordinate {
                        u: f64::from(det.quad.corners[2].x),
                        v: f64::from(det.quad.corners[2].y),
                    },
                    PixelCoordinate {
                        u: f64::from(det.quad.corners[3].x),
                        v: f64::from(det.quad.corners[3].y),
                    },
                ]
            };
            tag_count = dets.detections.items.len() as u32;
            if let Some(sol) = solve_square_pnp(
                &img_pts,
                config.tag_size_m,
                &camera,
                PnpRefineConfig::default(),
            ) && sol.best.rms_px.is_finite()
                && sol.best.rms_px <= config.max_reproj_px
            {
                let ref_from_cam = se3_inverse(sol.best.camera_from_object);
                solved_pose = Some((ref_from_cam, sol.best.rms_px, tag_count, false));
            }
        }
    }

    let fused = state.outputs.fill(
        || Ok::<_, Fault>(MapPose::default()),
        |out| {
            out.clone_from(pose);
            if let Some((tag_pose, rms_px, used, layout_anchored)) = solved_pose {
                constraint_active = true;
                let (merged_se3, pose_from) = match pose.estimate.as_ref() {
                    Some(vo) => (
                        blend_se3(&vo.reference_from_camera, &tag_pose, config.tag_weight),
                        mapping::PoseFrom::TagsAndFeatures,
                    ),
                    None => (tag_pose, mapping::PoseFrom::Tags),
                };
                out.state = "tracking";
                out.reason = format!("fused {used} tag(s) (rms {rms_px:.2}px)");
                out.alignment = mapping::AlignmentState {
                    aligned: layout_anchored,
                    matched_tags: used as usize,
                    residual_m: 0.0,
                };
                out.estimate = Some(make_pose_estimate(
                    merged_se3,
                    pose_from,
                    "tag_fuse",
                    rms_px,
                    pose.estimate
                        .as_ref()
                        .map_or(used as usize, |v| v.points + used as usize),
                    out.reason.clone(),
                    extrinsics,
                ));
            }
            Ok(())
        },
    )?;

    Ok((fused, tag_count, constraint_active))
}

// ---------------------------------------------------------------------------
// 4. eidos:mapping.map_update
// ---------------------------------------------------------------------------

#[derive(Default)]
pub struct MapUpdateState {
    revision: u64,
    prev_reset: bool,
    keyframes: Vec<MapKeyframeSummary>,
    points: HashMap<u32, MapPoint3>,
    tags: HashMap<u32, MapTagAnchor>,
    last_loaded_len: usize,
    last_out: Option<Arc<MapState>>,
    outputs: OutputPool<MapState>,
}

/// Atomic incremental 3D map accumulator (`eidos:mapping.map_update`): merges
/// promoted [`VoKeyframe`]s, triangulated 3D landmarks, and tag constraints
/// into a structured [`MapState`] (`eidos:map_state`) that can be serialized
/// directly by generic `daedalus:data.to_json`, with live `reset` & `paused`
/// controls.
#[node(
    id = "eidos:mapping.map_update",
    summary = "Accumulate VO keyframes, 3D landmarks, and tag anchors into structured MapState with reset/pause controls",
    inputs(
        "frame",
        "pose",
        "keyframe",
        "tag_constraints",
        "map",
        "save",
        "reset",
        "paused"
    ),
    outputs("map_state", "keyframe_count", "point_count"),
    state(MapUpdateState)
)]
#[allow(clippy::too_many_arguments)]
pub fn mapping_map_update(
    frame: &StyxFrame,
    pose: &MapPose,
    keyframe: Option<&VoKeyframe>,
    tag_constraints: Option<&KnownTagPoses>,
    map: Option<&Bytes>,
    save: Option<bool>,
    reset: Option<bool>,
    paused: Option<bool>,
    state: &mut MapUpdateState,
) -> Result<(Arc<MapState>, u32, u32), Fault> {
    let stamp = FrameStamp::of(frame);
    let _ = save;

    let reset_now = reset == Some(true);
    let reset_edge = reset_now && !state.prev_reset;
    state.prev_reset = reset_now;
    if reset_edge {
        state.keyframes.clear();
        state.points.clear();
        state.tags.clear();
        state.last_loaded_len = 0;
        state.last_out = None;
        state.revision = state.revision.wrapping_add(1);
    }

    if paused == Some(true)
        && let Some(frozen) = state.last_out.as_ref()
    {
        return Ok((
            Arc::clone(frozen),
            frozen.keyframe_count,
            frozen.point_count,
        ));
    }

    if let Some(loaded) = map
        && !loaded.bytes.is_empty()
        && loaded.bytes.len() != state.last_loaded_len
    {
        // Reset incremental state when a new serialized map blob is loaded.
        state.last_loaded_len = loaded.bytes.len();
        state.keyframes.clear();
        state.points.clear();
        state.tags.clear();
        state.revision = state.revision.wrapping_add(1);
    }

    if let Some(kf) = keyframe {
        state.keyframes.push(MapKeyframeSummary {
            id: kf.id,
            frame: kf.frame,
            pose: kf.reference_from_camera,
        });
        for pt in &kf.points {
            state
                .points
                .entry(pt.track_id)
                .and_modify(|existing| {
                    let n = existing.observations as f32;
                    let denom = n + 1.0;
                    existing.x = (existing.x * n + pt.x) / denom;
                    existing.y = (existing.y * n + pt.y) / denom;
                    existing.z = (existing.z * n + pt.z) / denom;
                    existing.observations = existing.observations.saturating_add(1);
                })
                .or_insert(MapPoint3 {
                    id: pt.track_id,
                    x: pt.x,
                    y: pt.y,
                    z: pt.z,
                    observations: 1,
                });
        }
        state.revision = state.revision.wrapping_add(1);
    }

    if let Some(tags) = tag_constraints {
        for tag in &tags.tags {
            state.tags.insert(
                tag.id,
                MapTagAnchor {
                    id: tag.id,
                    side_m: tag.side,
                    pose: tag.reference_from_tag,
                },
            );
        }
    }

    let current_pose = pose.estimate.as_ref().map_or_else(Pose3::default, |e| {
        Pose3::from_se3(&e.reference_from_camera)
    });
    let keyframe_count = state.keyframes.len() as u32;
    let point_count = state.points.len() as u32;
    let tag_count = state.tags.len() as u32;

    let anchored = pose.alignment.aligned;
    let out = state.outputs.fill(
        || Ok::<_, Fault>(MapState::default()),
        |out| {
            out.revision = state.revision;
            out.frame = pose.frame;
            out.stamp = stamp;
            out.tracking_state.clear();
            out.tracking_state.push_str(pose.state);
            out.anchored = anchored;
            out.world_frame = anchored;
            out.pose = current_pose;
            out.keyframe_count = keyframe_count;
            out.point_count = point_count;
            out.tag_count = tag_count;
            out.keyframes.clear();
            out.keyframes.extend_from_slice(&state.keyframes);
            out.points.clear();
            out.points.extend(state.points.values().copied());
            out.points.sort_unstable_by_key(|p| p.id);
            out.tags.clear();
            out.tags.extend(state.tags.values().copied());
            out.tags.sort_unstable_by_key(|t| t.id);
            Ok(())
        },
    )?;

    state.last_out = Some(Arc::clone(&out));
    Ok((out, keyframe_count, point_count))
}
