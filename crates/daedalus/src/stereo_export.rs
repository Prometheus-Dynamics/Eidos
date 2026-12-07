//! Stereo depth estimation (`eidos:depth.stereo`) and compact stock-IPC JSON
//! export nodes for live 3D mapping (`eidos:export.map_json`) and depth point
//! clouds (`eidos:export.depth_json`).
//!
//! - [`depth_stereo`] (`eidos:depth.stereo`): wraps [`eidos_depth::StereoBm`]
//!   and [`eidos_depth::StereoSgbm`] over a rectified stereo pair (`left`,
//!   `right` `styx:frame`s), writing inverse depth into a pooled
//!   [`DenseDepth`] (`eidos:dense_depth`, the same hand-off type as
//!   `eidos:dense.map`) and an optional colorized RG24 depth preview frame
//!   from a pooled [`FramePool`]. Zero per-frame heap allocations once warm.
//! - [`map_json`] (`eidos:export.map_json`): turns `eidos:mapping.live_map`
//!   outputs (`pose`, optional `snapshot`, optional `delta`) into a compact,
//!   downsampled JSON `str` for stock `daedalusd` IPC streaming.
//! - [`depth_json`] (`eidos:export.depth_json`): unprojects `eidos:dense_depth`
//!   (from either `eidos:depth.stereo` or `eidos:dense.map`) into a compact
//!   downsampled 3D colored point cloud JSON `str`, optionally transformed
//!   into the world/reference frame when a `MapPose` is wired.

use std::fmt::Write as _;
use std::sync::Arc;

use daedalus::prelude::{NodeConfig, Type, node};
use daedalus_cpu_author::{Ctx, Fault, Timed};
use daedalus_types::{Code, Error as TypeError, FromLiteral, Literal};
use eidos_calibration::{Point3, Se3Transform, se3_quaternion, transform_point};
use eidos_core::{
    BufferSize, ColorRange, ColorSpace, EidosError, FourCc, FrameEntry, FramePool, MediaFormat,
    Resolution, allocate_host_frame, eidos_packed_layouts,
};
use eidos_depth::{DISP_SCALE, StereoBm, StereoBmConfig, StereoSgbm, StereoSgbmConfig};
use eidos_frame::BorrowedLuma;
use serde::{Deserialize, Serialize};

use crate::dense::DenseDepth;
use crate::frames::{StyxFrame, read_frame, styx_frame};
use crate::mapping::{MapDelta, MapPose, MapSnapshot};
use crate::support::{OutputPool, node_error};
use crate::types::{CameraCalibration, FrameStamp};

#[inline]
fn finite_f32(v: f32) -> f32 {
    if v.is_finite() { v } else { 0.0 }
}

#[inline]
fn finite_f64(v: f64) -> f64 {
    if v.is_finite() { v } else { 0.0 }
}

fn push_json_str(out: &mut String, s: &str) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

/// Maps normalized inverse depth `t` in `[0, 1]` (`0` = far, `1` = near) to an
/// RGB8 color (blue far -> cyan -> green -> yellow -> red near).
#[inline]
fn depth_colormap_rgb(byte: u8) -> [u8; 3] {
    if byte == 0 {
        return [0, 0, 0];
    }
    let t = (f32::from(byte) - 1.0) / 254.0;
    let r = (1.5 - (4.0 * t - 3.0).abs()).clamp(0.0, 1.0);
    let g = (1.5 - (4.0 * t - 2.0).abs()).clamp(0.0, 1.0);
    let b = (1.5 - (4.0 * t - 1.0).abs()).clamp(0.0, 1.0);
    [
        (r * 255.0).round() as u8,
        (g * 255.0).round() as u8,
        (b * 255.0).round() as u8,
    ]
}

// ---------------------------------------------------------------------------
// 1. eidos:depth.stereo
// ---------------------------------------------------------------------------

/// Stereo matching algorithm for [`depth_stereo`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Type, Serialize, Deserialize)]
#[type_key("eidos:stereo_algorithm")]
pub enum StereoAlgorithm {
    /// OpenCV-compatible Semi-Global Block Matching (`StereoSGBM`).
    #[default]
    #[serde(rename = "sgbm")]
    Sgbm,
    /// OpenCV-compatible Block Matching (`StereoBM`).
    #[serde(rename = "bm")]
    Bm,
}

impl FromLiteral for StereoAlgorithm {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        let name = match value {
            Literal::Str(s) | Literal::Enum(s, None) => *s,
            _ => {
                return Err(TypeError::new(
                    Code::InvalidLiteral,
                    "expected \"sgbm\" or \"bm\"",
                ));
            }
        };
        match name.to_ascii_lowercase().as_str() {
            "sgbm" => Ok(Self::Sgbm),
            "bm" => Ok(Self::Bm),
            _ => Err(TypeError::new(
                Code::InvalidLiteral,
                "unknown StereoAlgorithm variant",
            )),
        }
    }
}

/// Configuration of `eidos:depth.stereo`.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig)]
pub struct StereoDepthConfig {
    #[port(
        default = "sgbm",
        description = "Stereo correspondence algorithm: sgbm (higher quality) or bm (faster).",
        label = "Algorithm",
        group = "Stereo",
        advanced = false
    )]
    pub algorithm: StereoAlgorithm,
    #[port(
        default = 0,
        min = 0,
        max = 256,
        step = 1,
        description = "Minimum disparity in pixels.",
        label = "Min disparity",
        unit = "px",
        group = "Stereo",
        advanced = true
    )]
    pub min_disparity: i32,
    #[port(
        default = 64,
        min = 16,
        max = 256,
        step = 16,
        description = "Disparity search range in pixels (rounded to a positive multiple of 16).",
        label = "Num disparities",
        unit = "px",
        group = "Stereo",
        advanced = false
    )]
    pub num_disparities: u32,
    #[port(
        default = 5,
        min = 1,
        max = 31,
        step = 2,
        description = "Matching block side in pixels (coerced to odd; 1..=11 for SGBM, 5..=31 for BM).",
        label = "Block size",
        unit = "px",
        group = "Stereo",
        advanced = true
    )]
    pub block_size: u32,
    #[port(
        default = 10,
        min = 0,
        max = 100,
        step = 1,
        description = "Uniqueness margin percentage.",
        label = "Uniqueness ratio",
        unit = "%",
        group = "Stereo",
        advanced = true
    )]
    pub uniqueness_ratio: i32,
    #[port(
        default = 50,
        min = 0,
        max = 500,
        step = 10,
        description = "Maximum speckle component size to remove (0 disables speckle filtering).",
        label = "Speckle window",
        unit = "px",
        group = "Stereo",
        advanced = true
    )]
    pub speckle_window_size: u32,
    #[port(
        default = 2,
        min = 0,
        max = 64,
        step = 1,
        description = "Maximum disparity variation inside a speckle component (whole pixels).",
        label = "Speckle range",
        unit = "px",
        group = "Stereo",
        advanced = true
    )]
    pub speckle_range: i32,
    #[port(
        default = 0.06,
        min = 0.001,
        max = 10.0,
        step = 0.001,
        description = "Stereo camera baseline in metres.",
        label = "Baseline",
        unit = "m",
        group = "Geometry",
        advanced = false
    )]
    pub baseline_m: f64,
    #[port(
        default = 600.0,
        min = 1.0,
        max = 10000.0,
        step = 1.0,
        description = "Fallback focal length in pixels when no calibrated camera input is connected.",
        label = "Fallback focal length",
        unit = "px",
        group = "Geometry",
        advanced = true
    )]
    pub focal_px: f64,
    #[port(
        default = 0.2,
        min = 0.05,
        max = 50.0,
        step = 0.05,
        description = "Near depth bound in metres encoded as 255 in inverse depth.",
        label = "Min depth",
        unit = "m",
        group = "Range",
        advanced = false
    )]
    pub min_depth_m: f64,
    #[port(
        default = 6.0,
        min = 0.2,
        max = 100.0,
        step = 0.1,
        description = "Far depth bound in metres encoded as 1 in inverse depth.",
        label = "Max depth",
        unit = "m",
        group = "Range",
        advanced = false
    )]
    pub max_depth_m: f64,
    #[port(
        default = false,
        description = "Emit a colorized RGB24 depth preview frame on the preview output.",
        label = "Color preview",
        group = "Preview",
        advanced = false
    )]
    pub preview: bool,
}

impl Default for StereoDepthConfig {
    fn default() -> Self {
        Self {
            algorithm: StereoAlgorithm::Sgbm,
            min_disparity: 0,
            num_disparities: 64,
            block_size: 5,
            uniqueness_ratio: 10,
            speckle_window_size: 50,
            speckle_range: 2,
            baseline_m: 0.06,
            focal_px: 600.0,
            min_depth_m: 0.2,
            max_depth_m: 6.0,
            preview: false,
        }
    }
}

impl StereoDepthConfig {
    fn normalized_num_disparities(&self) -> usize {
        let clamped = self.num_disparities.clamp(16, 256) as usize;
        clamped.div_ceil(16) * 16
    }

    fn sgbm_config(&self) -> StereoSgbmConfig {
        let mut block = (self.block_size as usize).clamp(1, 11);
        if block.is_multiple_of(2) {
            block = (block + 1).min(11);
        }
        StereoSgbmConfig {
            min_disparity: self.min_disparity.max(0),
            num_disparities: self.normalized_num_disparities(),
            block_size: block,
            uniqueness_ratio: self.uniqueness_ratio.max(0),
            speckle_window_size: self.speckle_window_size as usize,
            speckle_range: self.speckle_range.max(0),
            ..StereoSgbmConfig::default()
        }
    }

    fn bm_config(&self, min_dim: usize) -> StereoBmConfig {
        let max_block = min_dim.saturating_sub(1).clamp(5, 31);
        let mut block = (self.block_size as usize).clamp(5, max_block);
        if block.is_multiple_of(2) {
            block = (block.saturating_sub(1)).max(5);
        }
        StereoBmConfig {
            min_disparity: self.min_disparity.max(0),
            num_disparities: self.normalized_num_disparities(),
            block_size: block,
            uniqueness_ratio: self.uniqueness_ratio.max(0),
            speckle_window_size: self.speckle_window_size as usize,
            speckle_range: self.speckle_range.max(0),
            ..StereoBmConfig::default()
        }
    }
}

/// Persistent scratch and pools of `eidos:depth.stereo`.
#[derive(Default)]
pub struct StereoDepthState {
    sgbm: Option<(StereoSgbmConfig, StereoSgbm)>,
    bm: Option<(StereoBmConfig, StereoBm)>,
    disparity: Vec<i16>,
    depths: OutputPool<DenseDepth>,
    preview_pool: Option<((u32, u32), FramePool<()>)>,
    frame_counter: u64,
}

impl StereoDepthState {
    fn acquire_preview(
        &mut self,
        w: u32,
        h: u32,
        stamp: FrameStamp,
    ) -> Result<eidos_core::FrameLease, EidosError> {
        let res = Resolution::new(w, h).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "stereo depth preview requires non-zero resolution",
        })?;
        let format = MediaFormat::new(FourCc::RG24, res, ColorSpace::Unknown, ColorRange::Full);
        let layouts = eidos_packed_layouts(FourCc::RG24, w, h, None, None)?;
        let span = layouts.span().ok_or(EidosError::InvalidFrameDescriptor {
            reason: "stereo preview layout span overflowed",
        })?;
        let need_new = self
            .preview_pool
            .as_ref()
            .is_none_or(|(size, _)| *size != (w, h));
        if need_new {
            let pool = FramePool::host(4, BufferSize::new(span.max(1), 0))?;
            self.preview_pool = Some(((w, h), pool));
        }
        let entry = FrameEntry::new(stamp.sequence, stamp.timestamp_ns, format, layouts);
        if let Some((_, pool)) = self.preview_pool.as_ref()
            && let Ok(lease) = pool.acquire(entry)
        {
            return Ok(lease);
        }
        allocate_host_frame(format, stamp.timestamp_ns, None, None)
    }
}

/// Computes dense stereo depth from a rectified stereo pair (`left`, `right`)
/// using [`StereoSgbm`] or [`StereoBm`], outputting inverse depth as
/// `eidos:dense_depth` and an optional colorized RGB24 depth preview frame.
#[node(
    id = "eidos:depth.stereo",
    summary = "Rectified stereo depth estimation (StereoSGBM / StereoBM) producing inverse depth and optional colorized preview",
    inputs("left", "right", "camera", config = StereoDepthConfig),
    outputs("depth", "preview"),
    metrics(stereo_ns = "ns", valid_pixels = "count"),
    state(StereoDepthState)
)]
pub fn depth_stereo(
    ctx: &Ctx,
    left: &StyxFrame,
    right: &StyxFrame,
    camera: Option<&CameraCalibration>,
    config: StereoDepthConfig,
    state: &mut StereoDepthState,
) -> Result<(Arc<DenseDepth>, Option<StyxFrame>), Fault> {
    let stamp = FrameStamp::of(left);
    let left_read = read_frame(left).map_err(node_error)?;
    let right_read = read_frame(right).map_err(node_error)?;
    let left_luma = BorrowedLuma::from_frame_ref(left_read.frame_ref()).map_err(node_error)?;
    let right_luma = BorrowedLuma::from_frame_ref(right_read.frame_ref()).map_err(node_error)?;
    let (w, h) = (left_luma.width(), left_luma.height());
    if (w, h) != (right_luma.width(), right_luma.height()) || w == 0 || h == 0 {
        return Err(Fault {
            code: 1,
            reason: "stereo left and right frames must have matching non-zero dimensions",
        });
    }

    let min_disp = config.min_disparity.max(0);
    ctx.timed(DepthStereoMetric::StereoNs, || -> Result<(), Fault> {
        match config.algorithm {
            StereoAlgorithm::Sgbm => {
                let want = config.sgbm_config();
                let matcher = match state.sgbm.as_mut() {
                    Some((cfg, m)) if *cfg == want => m,
                    _ => {
                        state.sgbm = Some((want, StereoSgbm::new(want)));
                        &mut state.sgbm.as_mut().expect("just set").1
                    }
                };
                matcher
                    .compute(left_luma, right_luma, &mut state.disparity)
                    .map_err(node_error)
            }
            StereoAlgorithm::Bm => {
                let want = config.bm_config(w.min(h));
                let matcher = match state.bm.as_mut() {
                    Some((cfg, m)) if *cfg == want => m,
                    _ => {
                        state.bm = Some((want, StereoBm::new(want)));
                        &mut state.bm.as_mut().expect("just set").1
                    }
                };
                matcher
                    .compute(left_luma, right_luma, &mut state.disparity)
                    .map_err(node_error)
            }
        }
    })?;

    let fx = match camera {
        Some(cam) if cam.is_calibrated() && cam.fx > 0.0 => {
            if cam.width > 0 && cam.width as usize != w {
                cam.fx * (w as f64 / f64::from(cam.width))
            } else {
                cam.fx
            }
        }
        _ => config.focal_px.max(1.0),
    };
    let baseline = config.baseline_m.max(1e-4);
    let min_d = config.min_depth_m.max(0.05) as f32;
    let max_d = (config.max_depth_m as f32).max(min_d + 0.05);
    let (near, far) = (1.0f32 / min_d, 1.0f32 / max_d);
    let inv_span = 254.0f32 / (near - far);
    // `z = fx * baseline / (d16 / 16) => 1/z = d16 / (16 * fx * baseline)`
    let inv_fx_b_scale = 1.0f32 / ((DISP_SCALE as f64) * fx * baseline) as f32;
    let invalid_thresh = ((min_disp - 1) * DISP_SCALE).max(0);

    state.frame_counter = state.frame_counter.wrapping_add(1);
    let frame_id = if stamp.sequence != 0 {
        stamp.sequence
    } else {
        state.frame_counter
    };

    let mut valid_pixels = 0u64;
    let disp = &state.disparity;
    let depth = state.depths.fill::<Fault>(
        || Ok(DenseDepth::default()),
        |out| {
            out.frame = frame_id;
            out.width = w as u64;
            out.height = h as u64;
            out.inverse_depth.clear();
            out.inverse_depth.resize(w * h, 0);
            for (dst, &d16) in out.inverse_depth.iter_mut().zip(disp.iter()) {
                if i32::from(d16) > invalid_thresh {
                    let inv_z = f32::from(d16) * inv_fx_b_scale;
                    if inv_z >= far && inv_z <= near {
                        *dst = (1.0 + (inv_z - far) * inv_span).clamp(1.0, 255.0) as u8;
                        valid_pixels += 1;
                    }
                }
            }
            Ok(())
        },
    )?;
    ctx.metric(DepthStereoMetric::ValidPixels, valid_pixels);

    let preview = if config.preview {
        let mut lease = state
            .acquire_preview(w as u32, h as u32, stamp)
            .map_err(node_error)?;
        {
            let mut planes = lease.write().ok_or(Fault {
                code: 1,
                reason: "stereo depth preview frame is not writable",
            })?;
            let plane = planes.plane(0).ok_or(Fault {
                code: 1,
                reason: "stereo depth preview missing plane 0",
            })?;
            let stride = plane.stride;
            for y in 0..h {
                let src_row = &depth.inverse_depth[y * w..(y + 1) * w];
                let dst_row = &mut plane.data[y * stride..y * stride + w * 3];
                for (x, &byte) in src_row.iter().enumerate() {
                    let rgb = depth_colormap_rgb(byte);
                    let off = x * 3;
                    dst_row[off] = rgb[0];
                    dst_row[off + 1] = rgb[1];
                    dst_row[off + 2] = rgb[2];
                }
            }
        }
        let styx = styx_frame(lease).ok_or(Fault {
            code: 1,
            reason: "stereo preview could not be wrapped as styx:frame",
        })?;
        Some(styx)
    } else {
        None
    };

    Ok((depth, preview))
}

// ---------------------------------------------------------------------------
// 2. eidos:export.map_json
// ---------------------------------------------------------------------------

/// Configuration of `eidos:export.map_json`.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig)]
pub struct MapJsonConfig {
    #[port(
        default = 2000,
        min = 0,
        max = 50000,
        step = 100,
        description = "Maximum number of 3D map points emitted per JSON message (uniformly subsampled when larger).",
        label = "Max points",
        group = "Export",
        advanced = false
    )]
    pub max_points: u32,
    #[port(
        default = 200,
        min = 0,
        max = 5000,
        step = 10,
        description = "Maximum number of keyframes emitted per JSON message (uniformly subsampled, keeping the latest).",
        label = "Max keyframes",
        group = "Export",
        advanced = false
    )]
    pub max_keyframes: u32,
}

impl Default for MapJsonConfig {
    fn default() -> Self {
        Self {
            max_points: 2000,
            max_keyframes: 200,
        }
    }
}

fn write_se3_fields(out: &mut String, se3: &Se3Transform) {
    let q = se3_quaternion(se3);
    let _ = write!(
        out,
        "\"translation\":[{:.4},{:.4},{:.4}],\"quat\":[{:.5},{:.5},{:.5},{:.5}]",
        finite_f64(se3.translation.x),
        finite_f64(se3.translation.y),
        finite_f64(se3.translation.z),
        finite_f64(q.w),
        finite_f64(q.x),
        finite_f64(q.y),
        finite_f64(q.z),
    );
}

fn write_points_subsampled(out: &mut String, xyz: &[f32], max_points: usize) {
    let n = xyz.len() / 3;
    if n == 0 || max_points == 0 {
        return;
    }
    let step = n.div_ceil(max_points).max(1);
    let mut emitted = 0usize;
    let mut i = 0usize;
    while i < n && emitted < max_points {
        if emitted > 0 {
            out.push(',');
        }
        let off = i * 3;
        let _ = write!(
            out,
            "[{:.4},{:.4},{:.4}]",
            finite_f32(xyz[off]),
            finite_f32(xyz[off + 1]),
            finite_f32(xyz[off + 2]),
        );
        emitted += 1;
        i += step;
    }
}

fn write_keyframes_subsampled(
    out: &mut String,
    keyframes: &[eidos_mapping::PosedFrame],
    max_keyframes: usize,
) {
    let n = keyframes.len();
    if n == 0 || max_keyframes == 0 {
        return;
    }
    let step = n.div_ceil(max_keyframes).max(1);
    let mut emitted = 0usize;
    let mut last_idx = usize::MAX;
    let mut i = 0usize;
    while i < n && emitted < max_keyframes {
        if emitted > 0 {
            out.push(',');
        }
        let kf = &keyframes[i];
        let _ = write!(out, "{{\"frame\":{},", kf.frame);
        write_se3_fields(out, &kf.pose);
        out.push('}');
        last_idx = i;
        emitted += 1;
        i += step;
    }
    if last_idx != n - 1 && emitted < max_keyframes {
        if emitted > 0 {
            out.push(',');
        }
        let kf = &keyframes[n - 1];
        let _ = write!(out, "{{\"frame\":{},", kf.frame);
        write_se3_fields(out, &kf.pose);
        out.push('}');
    }
}

/// Formats `eidos:mapping.live_map` outputs into a compact JSON string for
/// stock `daedalusd` IPC streaming.
pub fn format_map_json(
    pose: &MapPose,
    snapshot: Option<&MapSnapshot>,
    delta: Option<&MapDelta>,
    config: MapJsonConfig,
) -> String {
    let max_pts = config.max_points as usize;
    let max_kfs = config.max_keyframes as usize;
    let mut out = String::with_capacity(256 + max_pts.min(2048) * 28 + max_kfs.min(256) * 80);

    let _ = write!(
        out,
        "{{\"frame\":{},\"t_ns\":{},\"sequence\":{},\"state\":",
        pose.frame, pose.t_ns, pose.sequence,
    );
    push_json_str(&mut out, pose.state);
    out.push_str(",\"pose\":");
    if let Some(est) = &pose.estimate {
        let (frame_name, se3) = match &est.rig {
            Some(rig) => ("rig", &rig.reference_from_rig),
            None => ("camera", &est.reference_from_camera),
        };
        let _ = write!(out, "{{\"valid\":true,\"frame\":\"{frame_name}\",");
        write_se3_fields(&mut out, se3);
        let _ = write!(
            out,
            ",\"rms_px\":{:.4},\"points\":{}}}",
            finite_f64(est.rms_px),
            est.points,
        );
    } else {
        out.push_str("{\"valid\":false,\"state\":");
        push_json_str(&mut out, pose.state);
        out.push('}');
    }

    out.push_str(",\"points\":[");
    if let Some(snap) = snapshot {
        write_points_subsampled(&mut out, &snap.snapshot.points.xyz, max_pts);
    } else if let Some(delta) = delta {
        write_points_subsampled(&mut out, &delta.points.points.xyz, max_pts);
    }
    out.push_str("],\"keyframes\":[");
    if let Some(snap) = snapshot {
        write_keyframes_subsampled(&mut out, &snap.snapshot.keyframe_poses, max_kfs);
    } else if let Some(delta) = delta {
        write_keyframes_subsampled(&mut out, &delta.keyframes, max_kfs);
    }
    out.push_str("],\"tags\":[");
    let tags: &[eidos_mapping::TagRecord] = if let Some(snap) = snapshot {
        &snap.snapshot.tags
    } else if let Some(delta) = delta {
        &delta.tags
    } else {
        &[]
    };
    for (idx, tag) in tags.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        let _ = write!(out, "{{\"id\":{},", tag.id);
        write_se3_fields(&mut out, &tag.pose);
        out.push('}');
    }
    out.push_str("]}");
    out
}

/// Exports `eidos:mapping.live_map` pose, map points, keyframes, and mapped
/// tags as a compact JSON string (`str`) for live 3D streaming over stock
/// `daedalusd` IPC.
#[node(
    id = "eidos:export.map_json",
    summary = "Exports live 3D map pose, points, keyframes, and tags as a compact JSON string",
    inputs("pose", "snapshot", "delta", config = MapJsonConfig),
    outputs("json"),
    shareable
)]
pub fn map_json(
    pose: &MapPose,
    snapshot: Option<&MapSnapshot>,
    delta: Option<&MapDelta>,
    config: MapJsonConfig,
) -> String {
    format_map_json(pose, snapshot, delta, config)
}

// ---------------------------------------------------------------------------
// 3. eidos:export.depth_json
// ---------------------------------------------------------------------------

/// Configuration of `eidos:export.depth_json`.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig)]
pub struct DepthJsonConfig {
    #[port(
        default = 4,
        min = 1,
        max = 64,
        step = 1,
        description = "Pixel grid stride when sampling the depth map.",
        label = "Stride",
        unit = "px",
        group = "Export",
        advanced = false
    )]
    pub stride: u32,
    #[port(
        default = 2048,
        min = 1,
        max = 20000,
        step = 64,
        description = "Maximum number of 3D points emitted per JSON message.",
        label = "Max points",
        group = "Export",
        advanced = false
    )]
    pub max_points: u32,
    #[port(
        default = 0.2,
        min = 0.05,
        max = 50.0,
        step = 0.05,
        description = "Near depth bound in metres matching the inverse_depth encoding (0.8 m for dense.map, min_depth_m for depth.stereo).",
        label = "Min depth",
        unit = "m",
        group = "Range",
        advanced = false
    )]
    pub min_m: f64,
    #[port(
        default = 6.0,
        min = 0.2,
        max = 100.0,
        step = 0.1,
        description = "Far depth bound in metres matching the inverse_depth encoding.",
        label = "Max depth",
        unit = "m",
        group = "Range",
        advanced = false
    )]
    pub max_m: f64,
    #[port(
        default = 600.0,
        min = 1.0,
        max = 10000.0,
        step = 1.0,
        description = "Fallback focal length in pixels when no calibrated camera input is connected.",
        label = "Fallback focal length",
        unit = "px",
        group = "Geometry",
        advanced = true
    )]
    pub focal_px: f64,
    #[port(
        default = true,
        description = "Transform camera-frame 3D points into the world/reference frame when a valid pose input is connected.",
        label = "World frame",
        group = "Geometry",
        advanced = false
    )]
    pub world_frame: bool,
}

impl Default for DepthJsonConfig {
    fn default() -> Self {
        Self {
            stride: 4,
            max_points: 2048,
            min_m: 0.2,
            max_m: 6.0,
            focal_px: 600.0,
            world_frame: true,
        }
    }
}

/// Unprojects a [`DenseDepth`] (`eidos:dense_depth`) into a compact colored 3D
/// point cloud JSON string for stock `daedalusd` IPC streaming.
pub fn format_depth_json(
    depth: &DenseDepth,
    camera: Option<&CameraCalibration>,
    pose: Option<&MapPose>,
    config: DepthJsonConfig,
) -> String {
    let w = depth.width as usize;
    let h = depth.height as usize;
    let min_m = config.min_m.max(0.05);
    let max_m = config.max_m.max(min_m + 0.05);
    let max_points = (config.max_points as usize).max(1);
    let base_stride = (config.stride as usize).max(1);

    let mut out = String::with_capacity(128 + max_points.min(4096) * 34);
    let _ = write!(
        out,
        "{{\"frame\":{},\"width\":{},\"height\":{},\"min_m\":{:.3},\"max_m\":{:.3},\"points\":[",
        depth.frame,
        depth.width,
        depth.height,
        finite_f64(min_m),
        finite_f64(max_m),
    );

    if w > 0 && h > 0 && depth.inverse_depth.len() >= w * h {
        let (fx, fy, cx, cy) =
            match camera.filter(|c| c.is_calibrated() && c.fx > 0.0 && c.fy > 0.0) {
                Some(cam) => {
                    let sx = if cam.width > 0 {
                        w as f64 / f64::from(cam.width)
                    } else {
                        1.0
                    };
                    let sy = if cam.height > 0 {
                        h as f64 / f64::from(cam.height)
                    } else {
                        1.0
                    };
                    (cam.fx * sx, cam.fy * sy, cam.cx * sx, cam.cy * sy)
                }
                None => match pose.and_then(|p| {
                    p.camera
                        .as_ref()
                        .filter(|c| c.intrinsics.fx > 0.0 && c.intrinsics.fy > 0.0)
                        .map(|c| (c, p.calibration.width, p.calibration.height))
                }) {
                    Some((cam, cal_w, cal_h)) => {
                        let sx = if cal_w > 0 {
                            w as f64 / cal_w as f64
                        } else if cam.intrinsics.cx > 0.0 {
                            w as f64 / (cam.intrinsics.cx * 2.0)
                        } else {
                            1.0
                        };
                        let sy = if cal_h > 0 {
                            h as f64 / cal_h as f64
                        } else if cam.intrinsics.cy > 0.0 {
                            h as f64 / (cam.intrinsics.cy * 2.0)
                        } else {
                            1.0
                        };
                        (
                            cam.intrinsics.fx * sx,
                            cam.intrinsics.fy * sy,
                            cam.intrinsics.cx * sx,
                            cam.intrinsics.cy * sy,
                        )
                    }
                    None => {
                        let f = config.focal_px.max(1.0);
                        (f, f, w as f64 * 0.5, h as f64 * 0.5)
                    }
                },
            };
        let inv_fx = 1.0 / fx;
        let inv_fy = 1.0 / fy;
        let far = 1.0 / max_m;
        let near = 1.0 / min_m;
        let span = near - far;

        let world_xform = if config.world_frame {
            pose.and_then(|p| p.estimate.as_ref())
                .map(|e| e.reference_from_camera)
        } else {
            None
        };

        // Pick an effective stride that keeps sampled pixels within max_points
        // while never dropping below the configured stride.
        let mut stride = base_stride;
        while w.div_ceil(stride) * h.div_ceil(stride) > max_points * 4 {
            stride += 1;
        }

        let mut emitted = 0usize;
        'rows: for y in (0..h).step_by(stride) {
            let row = &depth.inverse_depth[y * w..(y + 1) * w];
            let yn = (y as f64 - cy) * inv_fy;
            for x in (0..w).step_by(stride) {
                let byte = row[x];
                if byte == 0 {
                    continue;
                }
                let t = (f64::from(byte) - 1.0) / 254.0;
                let inv_z = far + t * span;
                if inv_z <= 0.0 {
                    continue;
                }
                let zc = 1.0 / inv_z;
                let xc = (x as f64 - cx) * inv_fx * zc;
                let yc = yn * zc;
                let p = match world_xform {
                    Some(xf) => transform_point(
                        &xf,
                        Point3 {
                            x: xc,
                            y: yc,
                            z: zc,
                        },
                    ),
                    None => Point3 {
                        x: xc,
                        y: yc,
                        z: zc,
                    },
                };
                let [r, g, b] = depth_colormap_rgb(byte);
                if emitted > 0 {
                    out.push(',');
                }
                let _ = write!(
                    out,
                    "[{:.3},{:.3},{:.3},{},{},{}]",
                    finite_f64(p.x),
                    finite_f64(p.y),
                    finite_f64(p.z),
                    r,
                    g,
                    b,
                );
                emitted += 1;
                if emitted >= max_points {
                    break 'rows;
                }
            }
        }
    }

    out.push_str("]}");
    out
}

/// Exports `eidos:dense_depth` (from `eidos:depth.stereo` or `eidos:dense.map`)
/// as a compact downsampled 3D colored point cloud JSON string (`str`).
#[node(
    id = "eidos:export.depth_json",
    summary = "Exports dense or stereo depth as a compact downsampled 3D colored point cloud JSON string",
    inputs("depth", "camera", "pose", config = DepthJsonConfig),
    outputs("json"),
    shareable
)]
pub fn depth_json(
    depth: &DenseDepth,
    camera: Option<&CameraCalibration>,
    pose: Option<&MapPose>,
    config: DepthJsonConfig,
) -> String {
    format_depth_json(depth, camera, pose, config)
}

#[cfg(test)]
mod tests {
    use super::*;
    use eidos_calibration::{RotationMatrix3, Translation3};
    use eidos_core::frame_from_visible_bytes;

    fn textured_stereo_pair(w: u32, h: u32, shift_px: usize) -> (StyxFrame, StyxFrame) {
        let format = MediaFormat::new(
            FourCc::GREY,
            Resolution::new(w, h).unwrap(),
            ColorSpace::Unknown,
            ColorRange::Full,
        );
        let mut left = vec![0u8; (w * h) as usize];
        let mut right = vec![0u8; (w * h) as usize];
        for y in 0..h as usize {
            for x in 0..w as usize {
                let mut hash =
                    ((x as u32).wrapping_mul(0x9E37_79B1)) ^ ((y as u32).wrapping_mul(0x85EB_CA77));
                hash ^= hash >> 15;
                hash = hash.wrapping_mul(0x2C1B_3C6D);
                let val = (40 + (hash % 180)) as u8;
                left[y * w as usize + x] = val;
                if x >= shift_px {
                    right[y * w as usize + (x - shift_px)] = val;
                }
            }
        }
        let lf = styx_frame(frame_from_visible_bytes(format, 1000, &left).unwrap()).unwrap();
        let rf = styx_frame(frame_from_visible_bytes(format, 1000, &right).unwrap()).unwrap();
        (lf, rf)
    }

    #[test]
    fn stereo_depth_and_depth_json_recover_known_plane_depth() {
        let (left, right) = textured_stereo_pair(160, 120, 12);
        let ctx = Ctx::new();
        let mut state = StereoDepthState::default();
        let cfg = StereoDepthConfig {
            algorithm: StereoAlgorithm::Sgbm,
            num_disparities: 32,
            block_size: 5,
            baseline_m: 0.1,
            focal_px: 240.0,
            min_depth_m: 0.2,
            max_depth_m: 6.0,
            preview: true,
            ..StereoDepthConfig::default()
        };
        let (depth, preview) =
            depth_stereo(&ctx, &left, &right, None, cfg, &mut state).expect("stereo");
        assert_eq!((depth.width, depth.height), (160, 120));
        assert_eq!(depth.inverse_depth.len(), 160 * 120);
        let valid = depth.inverse_depth.iter().filter(|&&b| b > 0).count();
        assert!(valid > 1000, "expected valid stereo pixels, got {valid}");
        assert!(preview.is_some(), "expected RG24 depth preview frame");

        // Expected depth: z = fx * B / d = 240 * 0.1 / 12 = 2.0 m.
        let dj = depth_json(
            &depth,
            None,
            None,
            DepthJsonConfig {
                stride: 4,
                max_points: 512,
                min_m: 0.2,
                max_m: 6.0,
                focal_px: 240.0,
                world_frame: false,
            },
        );
        let parsed: serde_json::Value = serde_json::from_str(&dj).expect("valid depth json");
        assert_eq!(parsed["width"], 160);
        assert_eq!(parsed["height"], 120);
        let pts = parsed["points"].as_array().expect("points array");
        assert!(!pts.is_empty() && pts.len() <= 512);
        let zs: Vec<f64> = pts.iter().map(|p| p[2].as_f64().unwrap()).collect();
        let mean_z = zs.iter().sum::<f64>() / zs.len() as f64;
        assert!(
            (mean_z - 2.0).abs() < 0.25,
            "expected stereo plane depth near 2.0 m, got {mean_z:.3} m"
        );
    }

    #[test]
    fn map_json_serializes_pose_points_keyframes_and_tags_with_caps() {
        let id_rot = RotationMatrix3 {
            m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        };
        let pose = MapPose {
            frame: 42,
            t_ns: 999_000,
            sequence: 42,
            state: "tracking",
            reason: String::new(),
            estimate: Some(eidos_mapping::PoseEstimate {
                reference_from_camera: Se3Transform {
                    rotation: id_rot,
                    translation: Translation3 {
                        x: 1.0,
                        y: 2.0,
                        z: 3.0,
                    },
                },
                covariance: [[0.0; 6]; 6],
                sigma: eidos_estimation::PoseSigma {
                    position_m: [0.01; 3],
                    rotation_deg: [0.1; 3],
                },
                source: "map",
                rms_px: 0.45,
                points: 100,
                hypotheses: Vec::new(),
                chosen: 0,
                why: String::new(),
                rig: None,
            }),
            weak: None,
            calibration: eidos_mapping::CalibrationInfo::default(),
            camera: None,
            alignment: eidos_mapping::AlignmentState {
                aligned: true,
                matched_tags: 1,
                residual_m: 0.01,
            },
        };
        let mut delta = MapDelta::default();
        for i in 0..50u32 {
            delta.points.points.ids.push(i);
            delta
                .points
                .points
                .xyz
                .extend_from_slice(&[i as f32 * 0.1, 0.5, 2.0]);
            delta.points.points.observations.push(3);
            delta.points.points.grey.push(128);
        }
        for f in 0..20usize {
            delta.keyframes.push(eidos_mapping::PosedFrame {
                frame: f,
                pose: Se3Transform {
                    rotation: id_rot,
                    translation: Translation3 {
                        x: f as f64 * 0.2,
                        y: 0.0,
                        z: 0.0,
                    },
                },
                sigma: eidos_estimation::PoseSigma {
                    position_m: [0.01; 3],
                    rotation_deg: [0.1; 3],
                },
                keyframe: true,
            });
        }
        delta.tags.push(eidos_mapping::TagRecord {
            id: 7,
            pose: Se3Transform {
                rotation: id_rot,
                translation: Translation3 {
                    x: 0.0,
                    y: 0.0,
                    z: 2.0,
                },
            },
            placed: 0,
            covariance: [[0.0; 6]; 6],
        });

        let js = map_json(
            &pose,
            None,
            Some(&delta),
            MapJsonConfig {
                max_points: 10,
                max_keyframes: 5,
            },
        );
        let parsed: serde_json::Value = serde_json::from_str(&js).expect("valid map json");
        assert_eq!(parsed["frame"], 42);
        assert_eq!(parsed["state"], "tracking");
        assert_eq!(parsed["pose"]["valid"], true);
        assert_eq!(parsed["pose"]["frame"], "camera");
        assert_eq!(parsed["points"].as_array().unwrap().len(), 10);
        assert_eq!(parsed["keyframes"].as_array().unwrap().len(), 5);
        assert_eq!(parsed["tags"].as_array().unwrap().len(), 1);
        assert_eq!(parsed["tags"][0]["id"], 7);
    }
}
