//! Atomic unified depth stages for both stereo and monocular depth pipelines:
//!
//! - `eidos:depth.rectify`: Bouguet stereo rectification (`RectifiedStereo`)
//!   with cached undistort/rectify remap tables, rectified `CameraCalibration`
//!   output, and optional side-by-side epipolar-lined preview.
//! - `eidos:depth.stereo_match`: StereoSGBM / StereoBM matcher on a rectified
//!   pair emitting metric `eidos:dense_depth` and optional colorized preview.
//! - `eidos:depth.mono_sweep`: multi-view monocular plane-sweep depth from a
//!   sliding window of posed frames (`eidos:map_pose`) using
//!   `eidos_depth::PlaneSweep` (including `min_perp_baseline_m` parallax gating)
//!   emitting metric `eidos:dense_depth`, `eidos:depth_confidence`, and
//!   optional colorized preview.
//! - `eidos:depth.filter`: shared post-filter for both stereo and mono depth
//!   (range clamp, optional confidence gating, and 4-connected speckle removal)
//!   emitting filtered `eidos:dense_depth`, `valid_ratio`, and preview.
//! - `eidos:depth.to_points`: shared strided 3D point cloud unprojector
//!   (optional pose world transform and optional RGB/luma color sampling)
//!   emitting structured `eidos:depth_point_cloud` directly serializable by
//!   generic `daedalus:data.to_json`.

use std::collections::VecDeque;
use std::sync::Arc;

use daedalus::host::HostValue;
use daedalus::prelude::{NodeConfig, WireForm, node};
use daedalus_cpu_author::Fault;
use daedalus_types::{TypeExpr, TypeKey, Typed};
use eidos_calibration::{
    CalibrationStatus, CameraCalibration as CalibCamera, CameraIntrinsics, DistortionCoefficients,
    LensModel, PixelCoordinate, Se3Transform, StereoCameraModel, StereoRectifyConfig, Translation3,
    se3_identity, unproject_pixel,
};
use eidos_core::FourCc;
use eidos_depth::{
    CensusCost, DISP_SCALE, DepthMap, MAX_SWEEP_DIRECTIONS, PlaneSweep, PlaneSweepConfig,
    RectifiedStereo, SgmPaths, StereoBm, StereoBmConfig, StereoSgbm, StereoSgbmConfig, SweepView,
    downsample_halvings,
};
use eidos_frame::BorrowedLuma;
use serde::{Deserialize, Serialize};

use crate::dense::{DEPTH_KIND_METRIC, DenseDepth, depth_to_mm};
use crate::frames::{StyxFrame, read_frame};
use crate::mapping::MapPose;
use crate::stereo_export::StereoAlgorithm;
use crate::support::{
    OutputPool, SizedFramePool, draw_rgb24_line, frame_size, node_error, render_depth_preview,
};
use crate::types::{
    BOOL_TYPE, CameraCalibration, CameraExtrinsics, F32_LIST_TYPE, F32_TYPE, FrameStamp,
    STAMP_SEQUENCE, STAMP_TIMESTAMP, U8_TYPE, U32_TYPE, U64_TYPE, field, field_def,
};

pub const DEPTH_CONFIDENCE_TYPE_KEY: &str = "eidos:depth_confidence";
pub const DEPTH_POINT_CLOUD_TYPE_KEY: &str = "eidos:depth_point_cloud";

const STAMP_EXPR: TypeExpr = TypeExpr::Struct(&[STAMP_TIMESTAMP, STAMP_SEQUENCE]);

// ---------------------------------------------------------------------------
// Shared structured depth types (Typed + WireForm + HostValue -> data.to_json)
// ---------------------------------------------------------------------------

/// Per-pixel depth confidence map (`eidos:depth_confidence`), normalized to
/// `[0.0, 1.0]`, row-major `width * height`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, WireForm)]
pub struct DepthConfidence {
    pub stamp: FrameStamp,
    pub width: u32,
    pub height: u32,
    pub scores: Vec<f32>,
}

impl Typed for DepthConfidence {
    const KEY: TypeKey = TypeKey::new(DEPTH_CONFIDENCE_TYPE_KEY);
    const EXPR: TypeExpr = TypeExpr::Struct(&[
        field_def!("stamp", STAMP_EXPR),
        field_def!("width", U32_TYPE),
        field_def!("height", U32_TYPE),
        field_def!("scores", F32_LIST_TYPE),
    ]);
}

impl DepthConfidence {
    pub fn to_host_value(&self) -> HostValue {
        HostValue::Struct(vec![
            field(
                "stamp",
                HostValue::Struct(vec![
                    field(
                        "timestamp_ns",
                        HostValue::Int(self.stamp.timestamp_ns as i64),
                    ),
                    field("sequence", HostValue::Int(self.stamp.sequence as i64)),
                ]),
            ),
            field("width", HostValue::Int(i64::from(self.width))),
            field("height", HostValue::Int(i64::from(self.height))),
            field(
                "scores",
                HostValue::List(
                    self.scores
                        .iter()
                        .map(|&s| HostValue::Float(f64::from(s)))
                        .collect(),
                ),
            ),
        ])
    }
}

/// One colored 3D point in [`DepthPointCloud`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, WireForm)]
pub struct ColoredPoint3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

const COLORED_POINT3_EXPR: TypeExpr = TypeExpr::Struct(&[
    field_def!("x", F32_TYPE),
    field_def!("y", F32_TYPE),
    field_def!("z", F32_TYPE),
    field_def!("r", U8_TYPE),
    field_def!("g", U8_TYPE),
    field_def!("b", U8_TYPE),
]);

const COLORED_POINT3_LIST_EXPR: TypeExpr = TypeExpr::List(&COLORED_POINT3_EXPR);

/// Structured 3D colored point cloud (`eidos:depth_point_cloud`) emitted by
/// `eidos:depth.to_points`. Serializable directly by `daedalus:data.to_json`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, WireForm)]
pub struct DepthPointCloud {
    pub frame: u64,
    pub stamp: FrameStamp,
    pub world_frame: bool,
    pub width: u32,
    pub height: u32,
    pub points: Vec<ColoredPoint3>,
}

impl Typed for DepthPointCloud {
    const KEY: TypeKey = TypeKey::new(DEPTH_POINT_CLOUD_TYPE_KEY);
    const EXPR: TypeExpr = TypeExpr::Struct(&[
        field_def!("frame", U64_TYPE),
        field_def!("stamp", STAMP_EXPR),
        field_def!("world_frame", BOOL_TYPE),
        field_def!("width", U32_TYPE),
        field_def!("height", U32_TYPE),
        field_def!("points", COLORED_POINT3_LIST_EXPR),
    ]);
}

impl DepthPointCloud {
    pub fn to_host_value(&self) -> HostValue {
        HostValue::Struct(vec![
            field("frame", HostValue::Int(self.frame as i64)),
            field(
                "stamp",
                HostValue::Struct(vec![
                    field(
                        "timestamp_ns",
                        HostValue::Int(self.stamp.timestamp_ns as i64),
                    ),
                    field("sequence", HostValue::Int(self.stamp.sequence as i64)),
                ]),
            ),
            field("world_frame", HostValue::Bool(self.world_frame)),
            field("width", HostValue::Int(i64::from(self.width))),
            field("height", HostValue::Int(i64::from(self.height))),
            field(
                "points",
                HostValue::List(
                    self.points
                        .iter()
                        .map(|p| {
                            HostValue::Struct(vec![
                                field("x", HostValue::Float(f64::from(p.x))),
                                field("y", HostValue::Float(f64::from(p.y))),
                                field("z", HostValue::Float(f64::from(p.z))),
                                field("r", HostValue::Int(i64::from(p.r))),
                                field("g", HostValue::Int(i64::from(p.g))),
                                field("b", HostValue::Int(i64::from(p.b))),
                            ])
                        })
                        .collect(),
                ),
            ),
        ])
    }
}

fn default_pinhole(w: u32, h: u32) -> CalibCamera {
    let f = f64::from(w.max(h).max(1)) * 0.8;
    CalibCamera {
        intrinsics: CameraIntrinsics {
            fx: f,
            fy: f,
            cx: f64::from(w) * 0.5,
            cy: f64::from(h) * 0.5,
            skew: 0.0,
        },
        distortion: DistortionCoefficients::default(),
        undistort_iters: 5,
        lens_model: LensModel::Pinhole,
    }
}

fn write_grey_to_pool(
    pool: &mut SizedFramePool,
    src: &[u8],
    w: usize,
    h: usize,
    stamp: FrameStamp,
) -> Result<StyxFrame, Fault> {
    let mut lease = pool
        .acquire(FourCc::GREY, w as u32, h as u32, stamp)
        .map_err(node_error)?;
    {
        let mut planes = lease.write().ok_or(Fault {
            code: 1,
            reason: "rectified frame is not writable",
        })?;
        let plane = planes.plane(0).ok_or(Fault {
            code: 1,
            reason: "rectified frame missing plane 0",
        })?;
        let stride = plane.stride;
        for y in 0..h {
            plane.data[y * stride..y * stride + w].copy_from_slice(&src[y * w..(y + 1) * w]);
        }
    }
    SizedFramePool::wrap_styx(lease)
}

fn copy_luma_tight(src: &BorrowedLuma<'_>, dst: &mut Vec<u8>) {
    let (w, h) = (src.width(), src.height());
    dst.clear();
    dst.reserve((w * h).saturating_sub(dst.capacity()));
    for y in 0..h {
        dst.extend_from_slice(&src.line(y)[..w]);
    }
}

// ---------------------------------------------------------------------------
// 1. eidos:depth.rectify
// ---------------------------------------------------------------------------

/// Configuration for `eidos:depth.rectify`.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig)]
pub struct DepthRectifyConfig {
    #[port(
        default = 0.06,
        min = 0.001,
        max = 10.0,
        step = 0.001,
        label = "Baseline",
        unit = "m",
        group = "Stereo",
        description = "Nominal stereo baseline in metres used when extrinsics do not specify a non-zero translation."
    )]
    pub baseline_m: f64,
    #[port(
        default = -1.0,
        min = -1.0,
        max = 1.0,
        step = 0.05,
        label = "Rectify alpha",
        group = "Stereo",
        advanced = true,
        description = "OpenCV stereoRectify alpha (-1 keeps mean focal length, 0 crops to valid pixels, 1 retains all source pixels)."
    )]
    pub alpha: f64,
    #[port(
        default = true,
        label = "Preview",
        group = "Preview",
        description = "Emit a side-by-side RGB24 preview of the rectified stereo pair with horizontal epipolar guide lines."
    )]
    pub preview: bool,
}

impl Default for DepthRectifyConfig {
    fn default() -> Self {
        Self {
            baseline_m: 0.06,
            alpha: -1.0,
            preview: true,
        }
    }
}

#[derive(Clone, PartialEq)]
struct RectifyCacheKey {
    model: StereoCameraModel,
    size: (u32, u32),
    alpha_bits: u64,
}

#[derive(Default)]
pub struct DepthRectifyState {
    cached: Option<(RectifyCacheKey, RectifiedStereo)>,
    left_tmp: Vec<u8>,
    right_tmp: Vec<u8>,
    left_pool: SizedFramePool,
    right_pool: SizedFramePool,
    preview_pool: SizedFramePool,
}

/// Bouguet stereo rectification stage (`eidos:depth.rectify`): undistorts and
/// epipolar-aligns a stereo pair (`left`, `right`) using cached remap tables,
/// emitting rectified frames, rectified intrinsics, and an optional
/// side-by-side epipolar preview.
#[node(
    id = "eidos:depth.rectify",
    summary = "Rectify a stereo image pair (Bouguet undistort + epipolar alignment) with cached remap tables and epipolar preview",
    inputs("left", "right", "calibration", "extrinsics", config = DepthRectifyConfig),
    outputs("left_rect", "right_rect", "rect_calibration", "preview"),
    state(DepthRectifyState)
)]
pub fn depth_rectify(
    left: &StyxFrame,
    right: &StyxFrame,
    calibration: Option<&CameraCalibration>,
    extrinsics: Option<&CameraExtrinsics>,
    config: DepthRectifyConfig,
    state: &mut DepthRectifyState,
) -> Result<(StyxFrame, StyxFrame, CameraCalibration, Option<StyxFrame>), Fault> {
    let stamp = FrameStamp::of(left);
    let left_read = read_frame(left).map_err(node_error)?;
    let right_read = read_frame(right).map_err(node_error)?;
    let left_luma = BorrowedLuma::from_frame_ref(left_read.frame_ref()).map_err(node_error)?;
    let right_luma = BorrowedLuma::from_frame_ref(right_read.frame_ref()).map_err(node_error)?;
    let (w, h) = (left_luma.width(), left_luma.height());
    if (w, h) != (right_luma.width(), right_luma.height()) || w == 0 || h == 0 {
        return Err(Fault {
            code: 1,
            reason: "depth.rectify left and right frames must have matching non-zero dimensions",
        });
    }
    let size = (w as u32, h as u32);
    let base_cam = if let Some(cal) = calibration
        && cal.is_calibrated()
        && cal.status_for(size.0, size.1) == CalibrationStatus::Calibrated
    {
        cal.calibration()
    } else {
        default_pinhole(size.0, size.1)
    };

    let right_from_left = if let Some(ext) = extrinsics {
        let se3 = ext.rig_from_camera.to_se3();
        let t = se3.translation;
        let norm = (t.x * t.x + t.y * t.y + t.z * t.z).sqrt();
        if norm > 1e-6 {
            se3
        } else {
            Se3Transform {
                rotation: se3.rotation,
                translation: Translation3 {
                    x: -config.baseline_m.max(0.001),
                    y: 0.0,
                    z: 0.0,
                },
            }
        }
    } else {
        Se3Transform {
            rotation: se3_identity().rotation,
            translation: Translation3 {
                x: -config.baseline_m.max(0.001),
                y: 0.0,
                z: 0.0,
            },
        }
    };

    let model = StereoCameraModel {
        left: base_cam,
        right: base_cam,
        right_from_left,
    };
    let key = RectifyCacheKey {
        model: model.clone(),
        size,
        alpha_bits: config.alpha.to_bits(),
    };

    let need_rebuild = state.cached.as_ref().is_none_or(|(k, _)| *k != key);
    if need_rebuild {
        let rect_cfg = StereoRectifyConfig {
            alpha: (config.alpha >= 0.0).then(|| config.alpha.clamp(0.0, 1.0)),
            new_size: Some(size),
            zero_disparity: true,
        };
        state.cached = RectifiedStereo::new(&model, size, rect_cfg).map(|r| (key, r));
    }

    let (rect_cal_inner, rect_left_frame, rect_right_frame, left_tight_ptr_len): (
        CalibCamera,
        StyxFrame,
        StyxFrame,
        bool,
    ) = if let Some((_, rectifier)) = state.cached.as_mut() {
        rectifier.rectify(left_luma, right_luma);
        let rl = rectifier.left().map_err(node_error)?;
        let rr = rectifier.right().map_err(node_error)?;
        copy_luma_tight(&rl, &mut state.left_tmp);
        copy_luma_tight(&rr, &mut state.right_tmp);
        let lf = write_grey_to_pool(&mut state.left_pool, &state.left_tmp, w, h, stamp)?;
        let rf = write_grey_to_pool(&mut state.right_pool, &state.right_tmp, w, h, stamp)?;
        let rect_k = rectifier.rectification().left_intrinsics();
        let rect_cam = CalibCamera {
            intrinsics: rect_k,
            distortion: DistortionCoefficients::default(),
            undistort_iters: 1,
            lens_model: LensModel::Pinhole,
        };
        (rect_cam, lf, rf, true)
    } else {
        copy_luma_tight(&left_luma, &mut state.left_tmp);
        copy_luma_tight(&right_luma, &mut state.right_tmp);
        let lf = write_grey_to_pool(&mut state.left_pool, &state.left_tmp, w, h, stamp)?;
        let rf = write_grey_to_pool(&mut state.right_pool, &state.right_tmp, w, h, stamp)?;
        (base_cam, lf, rf, false)
    };
    let _ = left_tight_ptr_len;

    let rect_calibration = CameraCalibration::from_calibration(&rect_cal_inner, size.0, size.1);

    let preview = if config.preview {
        let pw = (w * 2) as u32;
        let ph = h as u32;
        let mut lease = state
            .preview_pool
            .acquire(FourCc::RG24, pw, ph, stamp)
            .map_err(node_error)?;
        {
            let mut planes = lease.write().ok_or(Fault {
                code: 1,
                reason: "depth.rectify preview frame is not writable",
            })?;
            let plane = planes.plane(0).ok_or(Fault {
                code: 1,
                reason: "depth.rectify preview missing plane 0",
            })?;
            let stride = plane.stride;
            for y in 0..h {
                let drow = &mut plane.data[y * stride..y * stride + w * 2 * 3];
                let lrow = &state.left_tmp[y * w..(y + 1) * w];
                let rrow = &state.right_tmp[y * w..(y + 1) * w];
                for x in 0..w {
                    let ly = lrow[x];
                    let off_l = x * 3;
                    drow[off_l] = ly;
                    drow[off_l + 1] = ly;
                    drow[off_l + 2] = ly;

                    let ry = rrow[x];
                    let off_r = (w + x) * 3;
                    drow[off_r] = ry;
                    drow[off_r + 1] = ry;
                    drow[off_r + 2] = ry;
                }
            }
            // Draw horizontal epipolar guide lines every 32 rows.
            let step = (h / 8).clamp(8, 32);
            let mut y = step;
            while y < h {
                draw_rgb24_line(
                    plane.data,
                    stride,
                    w * 2,
                    h,
                    0,
                    y as i32,
                    (w * 2 - 1) as i32,
                    y as i32,
                    [40, 235, 90],
                );
                y += step;
            }
            // Vertical divider between left and right eyes.
            draw_rgb24_line(
                plane.data,
                stride,
                w * 2,
                h,
                w as i32,
                0,
                w as i32,
                (h - 1) as i32,
                [255, 220, 40],
            );
        }
        Some(SizedFramePool::wrap_styx(lease)?)
    } else {
        None
    };

    Ok((rect_left_frame, rect_right_frame, rect_calibration, preview))
}

// ---------------------------------------------------------------------------
// 2. eidos:depth.stereo_match
// ---------------------------------------------------------------------------

/// Configuration for `eidos:depth.stereo_match`.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig)]
pub struct DepthStereoMatchConfig {
    #[port(
        default = "sgbm",
        label = "Algorithm",
        group = "Stereo",
        policy = "one_of:sgbm,bm",
        description = "Stereo matching algorithm: StereoSGBM (semi-global) or StereoBM (block matching)."
    )]
    pub algorithm: StereoAlgorithm,
    #[port(
        default = 0,
        min = -256,
        max = 256,
        step = 1,
        label = "Min disparity",
        unit = "px",
        group = "Stereo",
        description = "Minimum disparity searched in whole pixels."
    )]
    pub min_disparity: i32,
    #[port(
        default = 64,
        min = 16,
        max = 256,
        step = 16,
        label = "Disparities",
        unit = "px",
        group = "Stereo",
        description = "Number of disparities searched (rounded up to a multiple of 16)."
    )]
    pub num_disparities: u32,
    #[port(
        default = 5,
        min = 1,
        max = 21,
        step = 2,
        label = "Block size",
        unit = "px",
        group = "Stereo",
        description = "Odd block-matching window side length in pixels."
    )]
    pub block_size: u32,
    #[port(
        default = 0.06,
        min = 0.001,
        max = 10.0,
        step = 0.001,
        label = "Baseline",
        unit = "m",
        group = "Geometry",
        description = "Stereo camera baseline in metres for disparity-to-depth conversion."
    )]
    pub baseline_m: f64,
    #[port(
        default = 0.2,
        min = 0.05,
        max = 50.0,
        step = 0.05,
        label = "Min depth",
        unit = "m",
        group = "Range",
        description = "Near depth bound in metres."
    )]
    pub min_depth_m: f64,
    #[port(
        default = 8.0,
        min = 0.2,
        max = 100.0,
        step = 0.1,
        label = "Max depth",
        unit = "m",
        group = "Range",
        description = "Far depth bound in metres."
    )]
    pub max_depth_m: f64,
    #[port(
        default = true,
        label = "Preview",
        group = "Preview",
        description = "Emit a colorized RGB24 depth/disparity preview image."
    )]
    pub preview: bool,
}

impl Default for DepthStereoMatchConfig {
    fn default() -> Self {
        Self {
            algorithm: StereoAlgorithm::Sgbm,
            min_disparity: 0,
            num_disparities: 64,
            block_size: 5,
            baseline_m: 0.06,
            min_depth_m: 0.2,
            max_depth_m: 8.0,
            preview: true,
        }
    }
}

impl DepthStereoMatchConfig {
    fn normalized_num_disparities(&self) -> usize {
        let clamped = self.num_disparities.clamp(16, 256) as usize;
        clamped.div_ceil(16) * 16
    }

    fn sgbm_config(&self) -> StereoSgbmConfig {
        let mut block = (self.block_size as usize).clamp(1, 11);
        if block.is_multiple_of(2) {
            block = (block + 1).min(11);
        }
        let b2 = (block * block) as i32;
        StereoSgbmConfig {
            min_disparity: self.min_disparity,
            num_disparities: self.normalized_num_disparities(),
            block_size: block,
            p1: 8 * b2,
            p2: 32 * b2,
            uniqueness_ratio: 8,
            speckle_window_size: 0,
            speckle_range: 0,
            ..StereoSgbmConfig::default()
        }
    }

    fn bm_config(&self) -> StereoBmConfig {
        let mut block = (self.block_size as usize).clamp(5, 21);
        if block.is_multiple_of(2) {
            block = (block + 1).min(21);
        }
        StereoBmConfig {
            min_disparity: self.min_disparity,
            num_disparities: self.normalized_num_disparities(),
            block_size: block,
            uniqueness_ratio: 8,
            speckle_window_size: 0,
            speckle_range: 0,
            ..StereoBmConfig::default()
        }
    }
}

#[derive(Default)]
pub struct DepthStereoMatchState {
    sgbm: Option<(StereoSgbmConfig, StereoSgbm)>,
    bm: Option<(StereoBmConfig, StereoBm)>,
    disparity: Vec<i16>,
    depths: OutputPool<DenseDepth>,
    preview_pool: SizedFramePool,
    frame_counter: u64,
}

/// Atomic stereo disparity matching stage (`eidos:depth.stereo_match`): runs
/// `StereoSGBM` or `StereoBM` on a rectified stereo pair and emits metric
/// `eidos:dense_depth` (`disparity`) plus an optional colorized preview.
#[node(
    id = "eidos:depth.stereo_match",
    summary = "Stereo block / semi-global matching (SGBM or BM) on a rectified stereo pair with colorized preview",
    inputs("left_rect", "right_rect", "rect_calibration", config = DepthStereoMatchConfig),
    outputs("disparity", "preview"),
    state(DepthStereoMatchState)
)]
pub fn depth_stereo_match(
    left_rect: &StyxFrame,
    right_rect: &StyxFrame,
    rect_calibration: Option<&CameraCalibration>,
    config: DepthStereoMatchConfig,
    state: &mut DepthStereoMatchState,
) -> Result<(Arc<DenseDepth>, Option<StyxFrame>), Fault> {
    let stamp = FrameStamp::of(left_rect);
    let left_read = read_frame(left_rect).map_err(node_error)?;
    let right_read = read_frame(right_rect).map_err(node_error)?;
    let left_luma = BorrowedLuma::from_frame_ref(left_read.frame_ref()).map_err(node_error)?;
    let right_luma = BorrowedLuma::from_frame_ref(right_read.frame_ref()).map_err(node_error)?;
    let (w, h) = (left_luma.width(), left_luma.height());
    if (w, h) != (right_luma.width(), right_luma.height()) || w == 0 || h == 0 {
        return Err(Fault {
            code: 1,
            reason: "depth.stereo_match left and right frames must have matching non-zero dimensions",
        });
    }

    match config.algorithm {
        StereoAlgorithm::Sgbm => {
            let want = config.sgbm_config();
            let matcher = match state.sgbm.as_mut() {
                Some((cfg, m)) if *cfg == want => m,
                _ => {
                    state.sgbm = Some((want, StereoSgbm::new(want)));
                    &mut state.sgbm.as_mut().expect("just inserted").1
                }
            };
            matcher
                .compute(left_luma, right_luma, &mut state.disparity)
                .map_err(node_error)?;
        }
        StereoAlgorithm::Bm => {
            let want = config.bm_config();
            let matcher = match state.bm.as_mut() {
                Some((cfg, m)) if *cfg == want => m,
                _ => {
                    state.bm = Some((want, StereoBm::new(want)));
                    &mut state.bm.as_mut().expect("just inserted").1
                }
            };
            matcher
                .compute(left_luma, right_luma, &mut state.disparity)
                .map_err(node_error)?;
        }
    }

    let fx = rect_calibration
        .filter(|c| c.is_calibrated())
        .map_or_else(|| f64::from(w.max(h) as u32) * 0.8, |c| c.fx);
    let fb = fx * config.baseline_m.max(0.001) * f64::from(DISP_SCALE);
    let min_d = config.min_depth_m.max(0.05) as f32;
    let max_d = (config.max_depth_m as f32).max(min_d + 0.05);
    let invalid_thresh = ((config.min_disparity.max(0) - 1) * DISP_SCALE).max(0);
    let frame_idx = state.frame_counter;
    state.frame_counter += 1;

    let disparity = state.depths.fill(
        || Ok::<_, Fault>(DenseDepth::default()),
        |out| {
            out.frame = frame_idx;
            out.timestamp_ns = stamp.timestamp_ns;
            out.sequence = stamp.sequence;
            out.width = w as u64;
            out.height = h as u64;
            out.kind = DEPTH_KIND_METRIC;
            out.scale = 1.0;
            out.shift = 0.0;
            out.depth_mm.resize(w * h, 0);
            for (dst, &d_raw) in out.depth_mm.iter_mut().zip(state.disparity.iter()) {
                let d = i32::from(d_raw);
                if d <= invalid_thresh || d <= 0 {
                    *dst = 0;
                    continue;
                }
                let z = (fb / f64::from(d)) as f32;
                *dst = if z >= min_d && z <= max_d {
                    depth_to_mm(z)
                } else {
                    0
                };
            }
            Ok(())
        },
    )?;

    let preview = if config.preview {
        render_depth_preview(
            &mut state.preview_pool,
            &disparity.depth_mm,
            w,
            h,
            config.min_depth_m,
            config.max_depth_m,
            stamp,
        )?
    } else {
        None
    };

    Ok((disparity, preview))
}

// ---------------------------------------------------------------------------
// 3. eidos:depth.mono_sweep
// ---------------------------------------------------------------------------

/// Configuration for `eidos:depth.mono_sweep`.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig)]
pub struct DepthMonoSweepConfig {
    #[port(
        default = 0.3,
        min = 0.05,
        max = 50.0,
        step = 0.05,
        label = "Min depth",
        unit = "m",
        group = "Sweep",
        description = "Nearest depth plane swept in metres."
    )]
    pub min_depth_m: f64,
    #[port(
        default = 8.0,
        min = 0.2,
        max = 100.0,
        step = 0.1,
        label = "Max depth",
        unit = "m",
        group = "Sweep",
        description = "Farthest depth plane swept in metres."
    )]
    pub max_depth_m: f64,
    #[port(
        default = 32,
        min = 4,
        max = 128,
        step = 4,
        label = "Depth planes",
        group = "Sweep",
        description = "Number of inverse-depth planes evaluated in the sweep."
    )]
    pub num_planes: u32,
    #[port(
        default = 0.0,
        min = 0.0,
        max = 5.0,
        step = 0.01,
        label = "Min perp baseline",
        unit = "m",
        group = "Sweep",
        description = "Minimum perpendicular baseline in metres for a neighbour view to contribute to a pixel's cost (0 disables gating)."
    )]
    pub min_perp_baseline_m: f64,
    #[port(
        default = 2,
        min = 0,
        max = 3,
        label = "Halvings",
        group = "Sweep",
        description = "2x2 box downscale halvings applied before plane sweep (0 = full, 1 = half, 2 = quarter)."
    )]
    pub halvings: u8,
    #[port(
        default = true,
        label = "Sweep floor plane",
        group = "Sweep",
        description = "Add a horizontal floor slanted plane family with low perpendicular offset (down to 0.06 m) for low-mounted cameras."
    )]
    pub sweep_floor: bool,
    #[port(
        default = true,
        label = "Preview",
        group = "Preview",
        description = "Emit a colorized RGB24 monocular depth preview image."
    )]
    pub preview: bool,
}

impl Default for DepthMonoSweepConfig {
    fn default() -> Self {
        Self {
            min_depth_m: 0.3,
            max_depth_m: 8.0,
            num_planes: 32,
            min_perp_baseline_m: 0.0,
            halvings: 2,
            sweep_floor: true,
            preview: true,
        }
    }
}

/// World-frame downward floor normal for slanted plane sweeping.
///
/// Field-anchored Z-up frames (and any pose whose camera +Y optical axis has
/// a larger world-Z component than world-Y component, including upside-down
/// rolled cameras) use `[0, 0, -1]`. Unanchored Y-down optical-start VO frames
/// use `[0, 1, 0]`.
#[inline]
fn floor_sweep_direction(pose: &Se3Transform, aligned: bool) -> [f64; 3] {
    if aligned || pose.rotation.m[2][1].abs() > pose.rotation.m[1][1].abs() {
        [0.0, 0.0, -1.0]
    } else {
        [0.0, 1.0, 0.0]
    }
}

const MONO_BANK_CAPACITY: usize = 12;
const MONO_KEYFRAME_MIN_ROT_RAD: f64 = 4.0 * std::f64::consts::PI / 180.0;
const MONO_COAST_MAX_NS: u64 = 2_000_000_000;
const MONO_COAST_MAX_FRAMES: u32 = 120;
const MONO_COAST_MAX_MOVE_M: f64 = 0.5;

#[inline]
fn pose_translation_dist(a: &Se3Transform, b: &Se3Transform) -> f64 {
    let dx = a.translation.x - b.translation.x;
    let dy = a.translation.y - b.translation.y;
    let dz = a.translation.z - b.translation.z;
    (dx * dx + dy * dy + dz * dz).sqrt()
}

#[inline]
fn pose_rotation_angle_rad(a: &Se3Transform, b: &Se3Transform) -> f64 {
    let ra = a.rotation.m;
    let rb = b.rotation.m;
    let mut trace = 0.0f64;
    for k in 0..3 {
        for i in 0..3 {
            trace += ra[i][k] * rb[i][k];
        }
    }
    ((trace - 1.0) * 0.5).clamp(-1.0, 1.0).acos()
}

struct HeldSweepFrame {
    pixels: Vec<u8>,
    width: usize,
    height: usize,
    pose: Se3Transform,
}

#[derive(Default)]
pub struct DepthMonoSweepState {
    window: VecDeque<HeldSweepFrame>,
    sweep_cfg: Option<PlaneSweepConfig>,
    sweep: Option<PlaneSweep>,
    depth_map: DepthMap,
    down_tmp: Vec<u8>,
    down_buf: Vec<u8>,
    last_depth_mm: Vec<u16>,
    last_scores: Vec<f32>,
    last_dims: (usize, usize),
    last_valid_ns: u64,
    last_valid_pose: Option<Se3Transform>,
    coast_frames: u32,
    prev_reset: bool,
    depth_pool: OutputPool<DenseDepth>,
    conf_pool: OutputPool<DepthConfidence>,
    preview_pool: SizedFramePool,
    frame_counter: u64,
}

/// Atomic monocular multi-view plane-sweep stage (`eidos:depth.mono_sweep`):
/// maintains a sliding window of posed frames (`eidos:map_pose`), sweeps
/// inverse-depth planes via `eidos_depth::PlaneSweep`, and emits metric
/// `eidos:dense_depth`, `eidos:depth_confidence`, and optional colorized preview.
#[node(
    id = "eidos:depth.mono_sweep",
    summary = "Monocular multi-view plane-sweep depth from posed frames with confidence map, colorized preview, and reset/pause controls",
    inputs("frame", "pose", "calibration", "extrinsics", "reset", "paused", config = DepthMonoSweepConfig),
    outputs("depth_map", "confidence", "preview"),
    state(DepthMonoSweepState)
)]
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn depth_mono_sweep(
    frame: &StyxFrame,
    pose: &MapPose,
    calibration: Option<&CameraCalibration>,
    extrinsics: Option<&CameraExtrinsics>,
    reset: Option<bool>,
    paused: Option<bool>,
    config: DepthMonoSweepConfig,
    state: &mut DepthMonoSweepState,
) -> Result<(Arc<DenseDepth>, Arc<DepthConfidence>, Option<StyxFrame>), Fault> {
    let _ = extrinsics;
    let stamp = FrameStamp::of(frame);
    let reset_now = reset == Some(true);
    let reset_edge = reset_now && !state.prev_reset;
    state.prev_reset = reset_now;
    if reset_edge {
        state.window.clear();
        state.last_depth_mm.clear();
        state.last_scores.clear();
        state.last_dims = (0, 0);
        state.last_valid_ns = 0;
        state.last_valid_pose = None;
        state.coast_frames = 0;
    }

    let read = read_frame(frame).map_err(node_error)?;
    let frame_ref = read.frame_ref();
    let (fw, fh) = frame_size(&frame_ref);
    let luma = BorrowedLuma::from_frame_ref(frame_ref).map_err(node_error)?;
    let halvings = usize::from(config.halvings.min(3));
    let (sw, sh) = downsample_halvings(luma, halvings, &mut state.down_tmp, &mut state.down_buf)
        .map_err(node_error)?;

    let full_cam = if let Some(cal) = calibration
        && cal.is_calibrated()
        && cal.status_for(fw, fh) == CalibrationStatus::Calibrated
    {
        cal.calibration()
    } else if let Some(cam) = pose.camera {
        cam
    } else {
        default_pinhole(fw, fh)
    };
    let sweep_cam = if halvings > 0 {
        full_cam.halved(halvings as u32)
    } else {
        full_cam
    };

    let frame_idx = state.frame_counter;
    state.frame_counter += 1;

    let mut ran_sweep = false;
    let mut coasting = false;
    if paused == Some(true) {
        if state.last_dims == (sw, sh) && state.last_depth_mm.len() == sw * sh {
            coasting = true;
        }
    } else if let Some(est) = pose.estimate.as_ref() {
        let curr_pose = est.reference_from_camera;
        // Drop stale-resolution entries if the frame size changed.
        if state
            .window
            .front()
            .is_some_and(|v| v.width != sw || v.height != sh)
        {
            state.window.clear();
        }

        // Pick up to 2 parallax keyframes from the bank with strong usable baseline
        // on the stack (zero per-frame heap allocations).
        let min_base = config.min_perp_baseline_m.max(1e-4);
        let mut cand_arr = [(0usize, 0.0f64); MONO_BANK_CAPACITY];
        let mut cand_len = 0usize;
        for (idx, v) in state.window.iter().enumerate() {
            if v.width == sw && v.height == sh {
                let dist = pose_translation_dist(&curr_pose, &v.pose);
                if dist >= min_base && cand_len < MONO_BANK_CAPACITY {
                    cand_arr[cand_len] = (idx, dist);
                    cand_len += 1;
                }
            }
        }
        // Prefer baselines in the stereo sweet spot (~0.10..=1.20 m) before very distant views.
        let candidates = &mut cand_arr[..cand_len];
        candidates.sort_unstable_by(|a, b| {
            let score = |d: f64| {
                if d <= 1.2 { d } else { 1.2 / (1.0 + (d - 1.2)) }
            };
            score(b.1).total_cmp(&score(a.1))
        });
        let cand_take = cand_len.min(2);
        let candidates = &candidates[..cand_take];

        if !candidates.is_empty() {
            let min_depth = config.min_depth_m.max(0.05);
            let max_depth = config.max_depth_m.max(min_depth + 0.1);
            let mut directions = [None; MAX_SWEEP_DIRECTIONS];
            let (slanted_min_offset, slanted_max_offset) = if config.sweep_floor {
                directions[0] = Some(floor_sweep_direction(&curr_pose, pose.alignment.aligned));
                let s_min = 0.06f64.min(min_depth);
                let s_max = 1.0f64.clamp(s_min + 0.05, max_depth);
                (Some(s_min), Some(s_max))
            } else {
                (None, None)
            };
            // Keep `best_views = 2` constant (`PlaneSweep` clamps to `neighbours.len()`)
            // so cached rays and scratch buffers stay warm across 1-view -> 2-view ramp-up.
            let want_cfg = PlaneSweepConfig {
                min_depth,
                max_depth,
                planes: config.num_planes.clamp(4, 128) as usize,
                min_views: 1,
                best_views: 2,
                paths: Some(SgmPaths::Four),
                grid_step: 8,
                plane_step: 4,
                min_margin: 0.10,
                census_cost: CensusCost::Blend,
                directions,
                opposite: false,
                slanted_min_offset,
                slanted_max_offset,
                min_perp_baseline_m: config.min_perp_baseline_m.max(0.0),
                speckle_max_size: 0,
                ..PlaneSweepConfig::default()
            };
            if state.sweep_cfg != Some(want_cfg) {
                state.sweep_cfg = Some(want_cfg);
                state.sweep = Some(PlaneSweep::new(want_cfg));
            }
            if let Some(sweep) = state.sweep.as_mut() {
                let ref_luma =
                    BorrowedLuma::tight_grey(&state.down_buf, sw, sh).map_err(node_error)?;
                let mut nb_views = [
                    SweepView::new(ref_luma.as_borrowed(), curr_pose),
                    SweepView::new(ref_luma.as_borrowed(), curr_pose),
                ];
                let ref_view = SweepView::new(ref_luma.as_borrowed(), curr_pose);
                let mut nb_count = 0usize;
                for &(idx, _) in candidates {
                    let v = &state.window[idx];
                    if let Ok(vl) = BorrowedLuma::tight_grey(&v.pixels, v.width, v.height) {
                        nb_views[nb_count] = SweepView::new(vl, v.pose);
                        nb_count += 1;
                    }
                }
                let neighbours = &nb_views[..nb_count];
                if !neighbours.is_empty() {
                    let sweep_res = if sw >= 64 && sh >= 64 && want_cfg.planes >= 16 {
                        let coarse_planes = (want_cfg.planes / 2).clamp(8, 16);
                        let coarse_halvings = if sw >= 240 && sh >= 140 { 2 } else { 1 };
                        sweep.compute_coarse_to_fine(
                            &sweep_cam,
                            ref_view,
                            neighbours,
                            &mut state.depth_map,
                            3,
                            coarse_halvings,
                            coarse_planes,
                        )
                    } else {
                        sweep.compute(&sweep_cam, ref_view, neighbours, &mut state.depth_map)
                    };
                    if sweep_res.is_ok() {
                        ran_sweep = true;
                    }
                }
            }
        }

        // Parallax keyframe bank: only push a new keyframe when camera has moved
        // enough in translation or rotation, reusing evicted pixel buffers.
        let min_kf_trans = (config.min_perp_baseline_m * 0.5).max(0.025);
        let should_push = match state.window.back() {
            None => true,
            Some(last) => {
                pose_translation_dist(&curr_pose, &last.pose) >= min_kf_trans
                    || pose_rotation_angle_rad(&curr_pose, &last.pose) >= MONO_KEYFRAME_MIN_ROT_RAD
            }
        };
        if should_push {
            if state.window.len() >= MONO_BANK_CAPACITY {
                if let Some(mut reused) = state.window.pop_front() {
                    reused.pixels.clear();
                    reused.pixels.extend_from_slice(&state.down_buf);
                    reused.width = sw;
                    reused.height = sh;
                    reused.pose = curr_pose;
                    state.window.push_back(reused);
                }
            } else {
                let mut pixels = Vec::with_capacity(state.down_buf.len());
                pixels.extend_from_slice(&state.down_buf);
                state.window.push_back(HeldSweepFrame {
                    pixels,
                    width: sw,
                    height: sh,
                    pose: curr_pose,
                });
            }
        }

        if ran_sweep && state.depth_map.depth.len() == sw * sh {
            let mut any_valid = false;
            state.last_depth_mm.resize(sw * sh, 0);
            for (dst, &z) in state
                .last_depth_mm
                .iter_mut()
                .zip(state.depth_map.depth.iter())
            {
                let mm = if z.is_finite() && z > 0.0 {
                    depth_to_mm(z)
                } else {
                    0
                };
                *dst = mm;
                any_valid |= mm != 0;
            }
            state.last_scores.resize(sw * sh, 0.0);
            if state.depth_map.confidence.len() == sw * sh {
                for (dst, &c) in state
                    .last_scores
                    .iter_mut()
                    .zip(state.depth_map.confidence.iter())
                {
                    *dst = if c.is_finite() && c > 0.0 {
                        (c / 25.0).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                }
            } else {
                state.last_scores.fill(0.0);
            }
            if any_valid {
                state.last_dims = (sw, sh);
                state.last_valid_ns = stamp.timestamp_ns;
                state.last_valid_pose = Some(curr_pose);
                state.coast_frames = 0;
            }
        } else if let Some(last_pose) = state.last_valid_pose
            && state.last_dims == (sw, sh)
            && state.last_depth_mm.len() == sw * sh
        {
            // Short depth coasting when camera slows/pauses while pose stays valid.
            let within_time = if stamp.timestamp_ns > 0 && state.last_valid_ns > 0 {
                stamp.timestamp_ns >= state.last_valid_ns
                    && stamp.timestamp_ns - state.last_valid_ns <= MONO_COAST_MAX_NS
            } else {
                state.coast_frames < MONO_COAST_MAX_FRAMES
            };
            let within_move =
                pose_translation_dist(&curr_pose, &last_pose) <= MONO_COAST_MAX_MOVE_M;
            if within_time && within_move {
                coasting = true;
                state.coast_frames = state.coast_frames.saturating_add(1);
            }
        }
    }

    let depth_map = state.depth_pool.fill(
        || Ok::<_, Fault>(DenseDepth::default()),
        |out| {
            out.frame = frame_idx;
            out.timestamp_ns = stamp.timestamp_ns;
            out.sequence = stamp.sequence;
            out.width = sw as u64;
            out.height = sh as u64;
            out.kind = DEPTH_KIND_METRIC;
            out.scale = 1.0;
            out.shift = 0.0;
            out.depth_mm.resize(sw * sh, 0);
            if (ran_sweep || coasting) && state.last_depth_mm.len() == sw * sh {
                out.depth_mm.copy_from_slice(&state.last_depth_mm);
            } else {
                out.depth_mm.fill(0);
            }
            Ok(())
        },
    )?;

    let confidence = state.conf_pool.fill(
        || Ok::<_, Fault>(DepthConfidence::default()),
        |out| {
            out.stamp = stamp;
            out.width = sw as u32;
            out.height = sh as u32;
            out.scores.resize(sw * sh, 0.0);
            if (ran_sweep || coasting) && state.last_scores.len() == sw * sh {
                out.scores.copy_from_slice(&state.last_scores);
            } else {
                out.scores.fill(0.0);
            }
            Ok(())
        },
    )?;

    let preview = if config.preview {
        render_depth_preview(
            &mut state.preview_pool,
            &depth_map.depth_mm,
            sw,
            sh,
            config.min_depth_m,
            config.max_depth_m,
            stamp,
        )?
    } else {
        None
    };

    Ok((depth_map, confidence, preview))
}

// ---------------------------------------------------------------------------
// 4. eidos:depth.filter
// ---------------------------------------------------------------------------

/// Configuration for `eidos:depth.filter`.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig)]
pub struct DepthFilterConfig {
    #[port(
        default = 0.0,
        min = 0.0,
        max = 1.0,
        step = 0.02,
        label = "Min confidence",
        group = "Filter",
        description = "Minimum confidence score [0, 1] required when a confidence map is wired."
    )]
    pub min_confidence: f64,
    #[port(
        default = 24,
        min = 0,
        max = 4096,
        step = 4,
        label = "Speckle size",
        unit = "px",
        group = "Filter",
        description = "Remove 4-connected depth islands smaller than this many pixels (0 disables speckle filtering)."
    )]
    pub speckle_size: u32,
    #[port(
        default = 0.15,
        min = 0.0,
        max = 100.0,
        step = 0.05,
        label = "Min depth",
        unit = "m",
        group = "Range",
        description = "Reject depths nearer than this bound in metres."
    )]
    pub min_depth_m: f64,
    #[port(
        default = 10.0,
        min = 0.1,
        max = 100.0,
        step = 0.1,
        label = "Max depth",
        unit = "m",
        group = "Range",
        description = "Reject depths farther than this bound in metres."
    )]
    pub max_depth_m: f64,
    #[port(
        default = true,
        label = "Preview",
        group = "Preview",
        description = "Emit a colorized RGB24 filtered depth preview image."
    )]
    pub preview: bool,
}

impl Default for DepthFilterConfig {
    fn default() -> Self {
        Self {
            min_confidence: 0.0,
            speckle_size: 24,
            min_depth_m: 0.15,
            max_depth_m: 10.0,
            preview: true,
        }
    }
}

#[derive(Default)]
pub struct DepthFilterState {
    visited: Vec<u32>,
    stamp_gen: u32,
    queue: Vec<usize>,
    component: Vec<usize>,
    depths: OutputPool<DenseDepth>,
    preview_pool: SizedFramePool,
}

/// Removes 4-connected depth islands with fewer than `min_size` pixels
/// (relative depth difference within 5%) using reusable scratch buffers.
fn remove_speckles(
    depth_mm: &mut [u16],
    w: usize,
    h: usize,
    min_size: usize,
    state: &mut DepthFilterState,
) {
    let n = w * h;
    if min_size <= 1 || n == 0 || depth_mm.len() != n {
        return;
    }
    if state.visited.len() != n {
        state.visited.resize(n, 0);
        state.stamp_gen = 0;
    }
    state.stamp_gen = state.stamp_gen.wrapping_add(1);
    if state.stamp_gen == 0 {
        state.visited.fill(0);
        state.stamp_gen = 1;
    }
    let stamp_gen = state.stamp_gen;

    for start in 0..n {
        if depth_mm[start] == 0 || state.visited[start] == stamp_gen {
            continue;
        }
        state.queue.clear();
        state.component.clear();
        state.visited[start] = stamp_gen;
        state.queue.push(start);
        state.component.push(start);

        let mut head = 0usize;
        while head < state.queue.len() {
            let idx = state.queue[head];
            head += 1;
            let d0 = i32::from(depth_mm[idx]);
            let max_diff = (d0 / 20).max(25);
            let x = idx % w;
            let y = idx / w;
            let neighbors = [
                (x > 0).then(|| idx - 1),
                (x + 1 < w).then(|| idx + 1),
                (y > 0).then(|| idx - w),
                (y + 1 < h).then(|| idx + w),
            ];
            for nb in neighbors.into_iter().flatten() {
                if state.visited[nb] == stamp_gen {
                    continue;
                }
                let d1 = i32::from(depth_mm[nb]);
                if d1 == 0 {
                    continue;
                }
                if (d1 - d0).abs() <= max_diff {
                    state.visited[nb] = stamp_gen;
                    state.queue.push(nb);
                    state.component.push(nb);
                }
            }
        }
        if state.component.len() < min_size {
            for &idx in &state.component {
                depth_mm[idx] = 0;
            }
        }
    }
}

/// Shared depth post-filter stage (`eidos:depth.filter`): applies range
/// bounds, optional confidence gating, and 4-connected speckle removal to
/// either stereo or monocular `eidos:dense_depth`.
#[node(
    id = "eidos:depth.filter",
    summary = "Filter metric depth map by range, confidence, and speckle size with valid-ratio metric and colorized preview",
    inputs("depth", "confidence", config = DepthFilterConfig),
    outputs("filtered_depth", "valid_ratio", "preview"),
    state(DepthFilterState)
)]
pub fn depth_filter(
    depth: &DenseDepth,
    confidence: Option<&DepthConfidence>,
    config: DepthFilterConfig,
    state: &mut DepthFilterState,
) -> Result<(Arc<DenseDepth>, f64, Option<StyxFrame>), Fault> {
    let w = depth.width as usize;
    let h = depth.height as usize;
    let min_mm = depth_to_mm(config.min_depth_m.max(0.0) as f32);
    let max_mm = depth_to_mm(config.max_depth_m.max(config.min_depth_m + 0.05) as f32);
    let min_conf = config.min_confidence.clamp(0.0, 1.0) as f32;
    let conf_slice = confidence
        .filter(|c| c.scores.len() == depth.depth_mm.len() && min_conf > 0.0)
        .map(|c| c.scores.as_slice());

    let mut scratch_visited = std::mem::take(&mut state.visited);
    let mut scratch_queue = std::mem::take(&mut state.queue);
    let mut scratch_comp = std::mem::take(&mut state.component);
    let mut stamp_gen = state.stamp_gen;

    let mut valid_count = 0usize;
    let filtered = state.depths.fill(
        || Ok::<_, Fault>(DenseDepth::default()),
        |out| {
            out.frame = depth.frame;
            out.timestamp_ns = depth.timestamp_ns;
            out.sequence = depth.sequence;
            out.width = depth.width;
            out.height = depth.height;
            out.kind = depth.kind;
            out.scale = depth.scale;
            out.shift = depth.shift;
            out.depth_mm.resize(depth.depth_mm.len(), 0);
            for (i, &mm) in depth.depth_mm.iter().enumerate() {
                let keep_range = mm != 0 && mm >= min_mm && mm <= max_mm;
                let keep_conf = conf_slice.is_none_or(|scores| scores[i] >= min_conf);
                out.depth_mm[i] = if keep_range && keep_conf { mm } else { 0 };
            }
            if config.speckle_size > 1 && w > 0 && h > 0 && out.depth_mm.len() == w * h {
                let mut tmp_state = DepthFilterState {
                    visited: std::mem::take(&mut scratch_visited),
                    stamp_gen,
                    queue: std::mem::take(&mut scratch_queue),
                    component: std::mem::take(&mut scratch_comp),
                    depths: OutputPool::default(),
                    preview_pool: SizedFramePool::default(),
                };
                remove_speckles(
                    &mut out.depth_mm,
                    w,
                    h,
                    config.speckle_size as usize,
                    &mut tmp_state,
                );
                scratch_visited = tmp_state.visited;
                scratch_queue = tmp_state.queue;
                scratch_comp = tmp_state.component;
                stamp_gen = tmp_state.stamp_gen;
            }
            valid_count = out.depth_mm.iter().filter(|&&mm| mm != 0).count();
            Ok(())
        },
    )?;

    state.visited = scratch_visited;
    state.queue = scratch_queue;
    state.component = scratch_comp;
    state.stamp_gen = stamp_gen;

    let total = filtered.depth_mm.len().max(1);
    let valid_ratio = valid_count as f64 / total as f64;
    let stamp = FrameStamp {
        timestamp_ns: depth.timestamp_ns,
        sequence: depth.sequence,
    };
    let preview = if config.preview {
        render_depth_preview(
            &mut state.preview_pool,
            &filtered.depth_mm,
            w,
            h,
            config.min_depth_m,
            config.max_depth_m,
            stamp,
        )?
    } else {
        None
    };

    Ok((filtered, valid_ratio, preview))
}

// ---------------------------------------------------------------------------
// 5. eidos:depth.to_points
// ---------------------------------------------------------------------------

/// Configuration for `eidos:depth.to_points`.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig)]
pub struct DepthToPointsConfig {
    #[port(
        default = 4,
        min = 1,
        max = 64,
        step = 1,
        label = "Stride",
        unit = "px",
        group = "Unprojection",
        description = "Pixel step between sampled depth pixels."
    )]
    pub stride: u32,
    #[port(
        default = 8192,
        min = 1,
        max = 500000,
        step = 256,
        label = "Max points",
        group = "Unprojection",
        description = "Upper bound on 3D points emitted per frame."
    )]
    pub max_points: u32,
    #[port(
        default = true,
        label = "Transform to world",
        group = "Unprojection",
        description = "Transform points into world coordinates when an explicitly field-anchored pose is provided; unanchored local VO poses stay in camera optical frame."
    )]
    pub transform_to_world: bool,
}

impl Default for DepthToPointsConfig {
    fn default() -> Self {
        Self {
            stride: 4,
            max_points: 8192,
            transform_to_world: true,
        }
    }
}

#[derive(Clone, PartialEq)]
struct RayLutKey {
    width: usize,
    height: usize,
    stride: usize,
    cam: CalibCamera,
}

#[derive(Default)]
pub struct DepthToPointsState {
    outputs: OutputPool<DepthPointCloud>,
    ray_key: Option<RayLutKey>,
    /// Precomputed normalized rays `(rx, ry)` for each strided `(x, y)` grid
    /// sample (`NaN` when invalid), eliminating per-pixel Newton/trig calls.
    ray_lut: Vec<[f32; 2]>,
    lut_cols: usize,
}

#[inline]
fn sample_color_from_row(data: &[u8], x: usize, fourcc: FourCc) -> [u8; 3] {
    match fourcc {
        FourCc::RG24 | FourCc::RGB3 => {
            let off = x * 3;
            if off + 2 < data.len() {
                [data[off], data[off + 1], data[off + 2]]
            } else {
                [200, 200, 200]
            }
        }
        FourCc::BG24 | FourCc::BGR3 => {
            let off = x * 3;
            if off + 2 < data.len() {
                [data[off + 2], data[off + 1], data[off]]
            } else {
                [200, 200, 200]
            }
        }
        FourCc::RGBA => {
            let off = x * 4;
            if off + 2 < data.len() {
                [data[off], data[off + 1], data[off + 2]]
            } else {
                [200, 200, 200]
            }
        }
        FourCc::BGRA => {
            let off = x * 4;
            if off + 2 < data.len() {
                [data[off + 2], data[off + 1], data[off]]
            } else {
                [200, 200, 200]
            }
        }
        _ => {
            let l = data.get(x).copied().unwrap_or(200);
            [l, l, l]
        }
    }
}

/// Shared depth-to-point-cloud unprojection stage (`eidos:depth.to_points`):
/// unprojects a metric `eidos:dense_depth` map into a structured
/// `eidos:depth_point_cloud` (directly serializable by `daedalus:data.to_json`),
/// optionally transformed into world coordinates via `pose` and colored from `frame`.
#[node(
    id = "eidos:depth.to_points",
    summary = "Unproject a metric depth map into a structured colored 3D point cloud",
    inputs("depth", "calibration", "pose", "frame", config = DepthToPointsConfig),
    outputs("point_cloud", "point_count"),
    state(DepthToPointsState)
)]
pub fn depth_to_points(
    depth: &DenseDepth,
    calibration: Option<&CameraCalibration>,
    pose: Option<&MapPose>,
    frame: Option<&StyxFrame>,
    config: DepthToPointsConfig,
    state: &mut DepthToPointsState,
) -> Result<(Arc<DepthPointCloud>, u32), Fault> {
    let w = depth.width as usize;
    let h = depth.height as usize;
    let frame_read = frame.map(read_frame).transpose().map_err(node_error)?;
    let frame_ref = frame_read.as_ref().map(|r| r.frame_ref());

    // Resolve intrinsics scaled to the depth map's `(w, h)`.
    let cam = if let Some(cal) = calibration
        && cal.is_calibrated()
    {
        let mut c = cal.calibration();
        if cal.width > 0 && cal.height > 0 && (cal.width as usize != w || cal.height as usize != h)
        {
            let sx = w as f64 / f64::from(cal.width);
            let sy = h as f64 / f64::from(cal.height);
            c.intrinsics.fx *= sx;
            c.intrinsics.fy *= sy;
            c.intrinsics.cx *= sx;
            c.intrinsics.cy *= sy;
        }
        c
    } else if let Some(p) = pose
        && let Some(mut c) = p.camera
    {
        if p.calibration.width > 0
            && p.calibration.height > 0
            && (p.calibration.width != w || p.calibration.height != h)
        {
            let sx = w as f64 / p.calibration.width as f64;
            let sy = h as f64 / p.calibration.height as f64;
            c.intrinsics.fx *= sx;
            c.intrinsics.fy *= sy;
            c.intrinsics.cx *= sx;
            c.intrinsics.cy *= sy;
        }
        c
    } else {
        default_pinhole(w.max(1) as u32, h.max(1) as u32)
    };

    let world_from_cam = if config.transform_to_world {
        pose.filter(|p| p.alignment.aligned)
            .and_then(|p| p.estimate.as_ref())
            .map(|e| e.reference_from_camera)
    } else {
        None
    };
    let stride = (config.stride.max(1)) as usize;
    let max_points = config.max_points.max(1) as usize;

    // Rebuild the strided ray-LUT only when `(w, h, stride, cam)` changes.
    if w > 0 && h > 0 {
        let want_key = RayLutKey {
            width: w,
            height: h,
            stride,
            cam,
        };
        if state.ray_key.as_ref() != Some(&want_key) {
            let cols = w.div_ceil(stride);
            let rows_cnt = h.div_ceil(stride);
            state.ray_lut.clear();
            state.ray_lut.reserve(cols * rows_cnt);
            let mut y = 0usize;
            while y < h {
                let mut x = 0usize;
                while x < w {
                    let ray = unproject_pixel(
                        PixelCoordinate {
                            u: x as f64,
                            v: y as f64,
                        },
                        &cam,
                    );
                    match ray {
                        Some(r) if r.x.is_finite() && r.y.is_finite() => {
                            state.ray_lut.push([r.x as f32, r.y as f32]);
                        }
                        _ => state.ray_lut.push([f32::NAN, f32::NAN]),
                    }
                    x += stride;
                }
                y += stride;
            }
            state.lut_cols = cols;
            state.ray_key = Some(want_key);
        }
    }

    // Hoist frame row access & pixel format outside the per-point loop.
    let color_src = frame_ref.as_ref().and_then(|f| {
        let (fw, fh) = frame_size(f);
        if fw == 0 || fh == 0 {
            return None;
        }
        let rows = f.visible_rows(0).ok()?;
        let fourcc = f.descriptor().fourcc;
        Some((rows, fw as usize, fh as usize, fourcc))
    });
    let ray_lut = &state.ray_lut;
    let lut_cols = state.lut_cols;
    let world_mat = world_from_cam.as_ref().map(|se3| {
        let m = se3.rotation.m;
        let t = se3.translation;
        (
            [
                [m[0][0] as f32, m[0][1] as f32, m[0][2] as f32],
                [m[1][0] as f32, m[1][1] as f32, m[1][2] as f32],
                [m[2][0] as f32, m[2][1] as f32, m[2][2] as f32],
            ],
            [t.x as f32, t.y as f32, t.z as f32],
        )
    });

    let cloud = state.outputs.fill(
        || Ok::<_, Fault>(DepthPointCloud::default()),
        |out| {
            out.frame = depth.frame;
            out.stamp = FrameStamp {
                timestamp_ns: depth.timestamp_ns,
                sequence: depth.sequence,
            };
            out.world_frame = world_from_cam.is_some();
            out.width = w as u32;
            out.height = h as u32;
            out.points.clear();
            if !depth.is_metric() || w == 0 || h == 0 || depth.depth_mm.len() != w * h {
                return Ok(());
            }
            let inv_w = 1.0 / w as f64;
            let inv_h = 1.0 / h as f64;
            let mut y = 0usize;
            let mut gy = 0usize;
            while y < h && out.points.len() < max_points {
                let row_off = y * w;
                let lut_row = gy * lut_cols;
                let color_row = color_src.as_ref().and_then(|(rows, fw, fh, fourcc)| {
                    let cy =
                        (((y as f64 + 0.5) * inv_h * *fh as f64).floor() as usize).min(*fh - 1);
                    rows.row(cy).map(|r| (r.data(), *fw, *fourcc))
                });
                let mut x = 0usize;
                let mut gx = 0usize;
                while x < w && out.points.len() < max_points {
                    let mm = depth.depth_mm[row_off + x];
                    if mm != 0 {
                        let ray = ray_lut[lut_row + gx];
                        if ray[0].is_finite() {
                            let z = f32::from(mm) * 0.001;
                            let cx = ray[0] * z;
                            let cy = ray[1] * z;
                            let (px, py, pz) = match world_mat {
                                Some((r, t)) => (
                                    r[0][0] * cx + r[0][1] * cy + r[0][2] * z + t[0],
                                    r[1][0] * cx + r[1][1] * cy + r[1][2] * z + t[1],
                                    r[2][0] * cx + r[2][1] * cy + r[2][2] * z + t[2],
                                ),
                                None => (cx, cy, z),
                            };
                            let rgb = match color_row {
                                Some((data, fw, fourcc)) => {
                                    let cx_px = (((x as f64 + 0.5) * inv_w * fw as f64).floor()
                                        as usize)
                                        .min(fw - 1);
                                    sample_color_from_row(data, cx_px, fourcc)
                                }
                                None => [200, 200, 200],
                            };
                            out.points.push(ColoredPoint3 {
                                x: px,
                                y: py,
                                z: pz,
                                r: rgb[0],
                                g: rgb[1],
                                b: rgb[2],
                            });
                        }
                    }
                    x += stride;
                    gx += 1;
                }
                y += stride;
                gy += 1;
            }
            Ok(())
        },
    )?;

    let count = cloud.points.len() as u32;
    Ok((cloud, count))
}
