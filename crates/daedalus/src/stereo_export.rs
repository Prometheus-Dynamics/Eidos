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
    BufferSize, ColorRange, ColorSpace, EidosError, FourCc, FrameEntry, FrameLeaseCompat as _,
    FramePool, MediaFormat, Resolution, allocate_host_frame, eidos_packed_layouts,
};
use eidos_depth::{DISP_SCALE, StereoBm, StereoBmConfig, StereoSgbm, StereoSgbmConfig};
use eidos_frame::{
    BorrowedLuma, LumaPolicy, LumaRows, LumaSourceKind, PackedChannels, luma_source_ref,
};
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

/// Encodes `bytes` as standard RFC 4648 base64 directly into `out`.
fn encode_base64_into(bytes: &[u8], out: &mut String) {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut i = 0;
    while i + 3 <= bytes.len() {
        let n =
            (u32::from(bytes[i]) << 16) | (u32::from(bytes[i + 1]) << 8) | u32::from(bytes[i + 2]);
        out.push(TABLE[((n >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((n >> 12) & 0x3F) as usize] as char);
        out.push(TABLE[((n >> 6) & 0x3F) as usize] as char);
        out.push(TABLE[(n & 0x3F) as usize] as char);
        i += 3;
    }
    match bytes.len() - i {
        1 => {
            let n = u32::from(bytes[i]) << 16;
            out.push(TABLE[((n >> 18) & 0x3F) as usize] as char);
            out.push(TABLE[((n >> 12) & 0x3F) as usize] as char);
            out.push('=');
            out.push('=');
        }
        2 => {
            let n = (u32::from(bytes[i]) << 16) | (u32::from(bytes[i + 1]) << 8);
            out.push(TABLE[((n >> 18) & 0x3F) as usize] as char);
            out.push(TABLE[((n >> 12) & 0x3F) as usize] as char);
            out.push(TABLE[((n >> 6) & 0x3F) as usize] as char);
            out.push('=');
        }
        _ => {}
    }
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
        default = true,
        description = "Automatically probe disparity sign and swap left/right inputs when a stereo camera outputs reversed (R|L) eyes.",
        label = "Auto swap eyes",
        group = "Stereo",
        advanced = false
    )]
    pub auto_swap_eyes: bool,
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
            auto_swap_eyes: true,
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
        // Standard OpenCV single-channel smoothness penalties scaled by block^2
        // (leaving p1/p2 at 0 would fall back to 2/5 — 100x too small for 5x5).
        let p1 = (8 * block * block) as i32;
        let p2 = (32 * block * block) as i32;
        StereoSgbmConfig {
            min_disparity: self.min_disparity.max(0),
            num_disparities: self.normalized_num_disparities(),
            block_size: block,
            p1,
            p2,
            disp12_max_diff: 2,
            pre_filter_cap: 63,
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

/// Zero-allocation gradient-SAD disparity-sign probe to detect reversed `(R, L)`
/// stereo pairs.
///
/// Uses a 3-row vertically summed horizontal gradient so it is invariant to
/// left/right camera brightness offsets and tolerant of ±1 px vertical epipolar
/// misalignment. Returns `Some(true)` if negative disparities decisively win
/// (eyes are reversed), `Some(false)` if positive disparities decisively win
/// (normal L/R), or `None` when the frame lacks sufficient texture to decide.
fn probe_reversed_eyes(
    left: &BorrowedLuma<'_>,
    right: &BorrowedLuma<'_>,
    max_disp: usize,
) -> Option<bool> {
    let (w, h) = (left.width(), left.height());
    let d_max = max_disp.min(w / 4).min(48);
    if d_max < 4 || w < 2 * d_max + 12 || h < 12 {
        return None;
    }
    let y_start = (h / 6).max(2);
    let y_end = (h * 5 / 6).min(h - 2);
    let y_step = (h / 20).max(4);
    let x_start = d_max + 4;
    let x_end = w - d_max - 4;
    let x_step = (w / 40).max(4);
    let d_step = if d_max > 28 { 2 } else { 1 };

    let mut pos_votes = 0u32;
    let mut neg_votes = 0u32;

    let mut y = y_start;
    while y < y_end {
        let (Some(l_prev), Some(l_curr), Some(l_next)) =
            (left.row(y - 1), left.row(y), left.row(y + 1))
        else {
            y += y_step;
            continue;
        };
        let (Some(r_prev), Some(r_curr), Some(r_next)) =
            (right.row(y - 1), right.row(y), right.row(y + 1))
        else {
            y += y_step;
            continue;
        };

        let mut x = x_start;
        while x < x_end {
            let tex = (i32::from(l_curr[x + 1]) - i32::from(l_curr[x - 1])).abs()
                + (i32::from(l_curr[x + 2]) - i32::from(l_curr[x - 2])).abs()
                + (i32::from(l_prev[x + 1]) - i32::from(l_prev[x - 1])).abs()
                + (i32::from(l_next[x + 1]) - i32::from(l_next[x - 1])).abs();
            if tex < 32 {
                x += x_step;
                continue;
            }

            let mut gx_l = [0i32; 7];
            for (ki, k) in (-3isize..=3).enumerate() {
                let xx = (x as isize + k) as usize;
                gx_l[ki] = (i32::from(l_prev[xx + 1])
                    + i32::from(l_curr[xx + 1])
                    + i32::from(l_next[xx + 1]))
                    - (i32::from(l_prev[xx - 1])
                        + i32::from(l_curr[xx - 1])
                        + i32::from(l_next[xx - 1]));
            }

            let mut best_pos = i32::MAX;
            let mut best_neg = i32::MAX;
            let mut d = 2usize;
            while d <= d_max {
                let xr_pos = x - d;
                let mut cost_pos = 0i32;
                for (ki, k) in (-3isize..=3).enumerate() {
                    let xx = (xr_pos as isize + k) as usize;
                    let gx_r = (i32::from(r_prev[xx + 1])
                        + i32::from(r_curr[xx + 1])
                        + i32::from(r_next[xx + 1]))
                        - (i32::from(r_prev[xx - 1])
                            + i32::from(r_curr[xx - 1])
                            + i32::from(r_next[xx - 1]));
                    cost_pos += (gx_l[ki] - gx_r).abs();
                }
                if cost_pos < best_pos {
                    best_pos = cost_pos;
                }

                let xr_neg = x + d;
                let mut cost_neg = 0i32;
                for (ki, k) in (-3isize..=3).enumerate() {
                    let xx = (xr_neg as isize + k) as usize;
                    let gx_r = (i32::from(r_prev[xx + 1])
                        + i32::from(r_curr[xx + 1])
                        + i32::from(r_next[xx + 1]))
                        - (i32::from(r_prev[xx - 1])
                            + i32::from(r_curr[xx - 1])
                            + i32::from(r_next[xx - 1]));
                    cost_neg += (gx_l[ki] - gx_r).abs();
                }
                if cost_neg < best_neg {
                    best_neg = cost_neg;
                }

                d += d_step;
            }

            if best_pos.saturating_mul(100) < best_neg.saturating_mul(85) {
                pos_votes += 1;
            } else if best_neg.saturating_mul(100) < best_pos.saturating_mul(85) {
                neg_votes += 1;
            }

            x += x_step;
        }
        y += y_step;
    }

    let total = pos_votes + neg_votes;
    if total < 8 {
        return None;
    }
    if neg_votes * 100 >= total * 60 {
        Some(true)
    } else if pos_votes * 100 >= total * 60 {
        Some(false)
    } else {
        None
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
    eye_order_locked: Option<bool>,
    low_coverage_streak: u32,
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
    metrics(stereo_ns = "ns", valid_pixels = "count", eyes_swapped = "count"),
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

    let swapped = if config.auto_swap_eyes {
        if state.eye_order_locked.is_none()
            && let Some(detected_swap) =
                probe_reversed_eyes(&left_luma, &right_luma, config.normalized_num_disparities())
        {
            state.eye_order_locked = Some(detected_swap);
        }
        state.eye_order_locked.unwrap_or(false)
    } else {
        state.low_coverage_streak = 0;
        false
    };
    let (match_left, match_right) = if swapped {
        (right_luma, left_luma)
    } else {
        (left_luma, right_luma)
    };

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
                    .compute(match_left, match_right, &mut state.disparity)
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
                    .compute(match_left, match_right, &mut state.disparity)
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
    ctx.metric(DepthStereoMetric::EyesSwapped, u64::from(swapped));

    if config.auto_swap_eyes {
        let total_px = (w * h) as u64;
        if valid_pixels.saturating_mul(100) < total_px.saturating_mul(15) {
            state.low_coverage_streak = state.low_coverage_streak.saturating_add(1);
            if state.low_coverage_streak >= 8 {
                if let (Ok(ll), Ok(rl)) = (
                    BorrowedLuma::from_frame_ref(left_read.frame_ref()),
                    BorrowedLuma::from_frame_ref(right_read.frame_ref()),
                ) && let Some(detected_swap) =
                    probe_reversed_eyes(&ll, &rl, config.normalized_num_disparities())
                {
                    state.eye_order_locked = Some(detected_swap);
                }
                state.low_coverage_streak = 0;
            }
        } else {
            state.low_coverage_streak = 0;
        }
    }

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
        default = 1024,
        min = 1,
        max = 4096,
        step = 64,
        description = "Maximum number of 3D points emitted per JSON message (capped to keep total payload under 64 KiB).",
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
            max_points: 1024,
            min_m: 0.2,
            max_m: 6.0,
            focal_px: 600.0,
            world_frame: true,
        }
    }
}

/// Target maximum dimension of the compact 2D inverse-depth overlay grid in
/// `eidos:export.depth_json` (e.g. `64×48` = 3072 u8 bytes -> 4096 base64 chars).
const DEPTH_GRID_MAX_DIM: usize = 64;

/// Hard JSON byte ceiling so `eidos:export.depth_json` stays comfortably under
/// Orion's 64 KiB IPC frame limit even when `grid_b64` is included.
const DEPTH_JSON_MAX_BYTES: usize = 60 * 1024;

/// Downsamples `inverse_depth` (`w × h`, `0` = invalid, `1..=255` = far..near)
/// into a compact aspect-preserving grid (`<= 64×64`) stored in `grid_buf`.
/// Returns `(grid_w, grid_h, total_valid_pixels)`.
fn downsample_depth_grid(
    inverse_depth: &[u8],
    w: usize,
    h: usize,
    grid_buf: &mut [u8; DEPTH_GRID_MAX_DIM * DEPTH_GRID_MAX_DIM],
) -> (usize, usize, usize) {
    if w == 0 || h == 0 || inverse_depth.len() < w * h {
        return (0, 0, 0);
    }
    let (grid_w, grid_h) = if w >= h {
        let gw = w.min(DEPTH_GRID_MAX_DIM);
        let gh = ((h * gw + w / 2) / w).clamp(1, DEPTH_GRID_MAX_DIM);
        (gw, gh)
    } else {
        let gh = h.min(DEPTH_GRID_MAX_DIM);
        let gw = ((w * gh + h / 2) / h).clamp(1, DEPTH_GRID_MAX_DIM);
        (gw, gh)
    };

    let mut total_valid = 0usize;
    for gy in 0..grid_h {
        let sy0 = gy * h / grid_h;
        let sy1 = ((gy + 1) * h / grid_h).max(sy0 + 1).min(h);
        for gx in 0..grid_w {
            let sx0 = gx * w / grid_w;
            let sx1 = ((gx + 1) * w / grid_w).max(sx0 + 1).min(w);
            let mut sum = 0u32;
            let mut count = 0u32;
            for sy in sy0..sy1 {
                let row = &inverse_depth[sy * w..sy * w + w];
                for &v in &row[sx0..sx1] {
                    if v > 0 {
                        sum += u32::from(v);
                        count += 1;
                    }
                }
            }
            total_valid += count as usize;
            grid_buf[gy * grid_w + gx] = if count == 0 {
                0
            } else {
                ((sum + count / 2) / count).clamp(1, 255) as u8
            };
        }
    }
    (grid_w, grid_h, total_valid)
}

/// Unprojects a [`DenseDepth`] (`eidos:dense_depth`) into a compact colored 3D
/// point cloud + 2D inverse-depth overlay grid JSON string for stock `daedalusd`
/// IPC streaming.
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
    let max_points = (config.max_points as usize).clamp(1, 4096);
    let base_stride = (config.stride as usize).max(1);

    let mut grid_buf = [0u8; DEPTH_GRID_MAX_DIM * DEPTH_GRID_MAX_DIM];
    let (grid_w, grid_h, total_valid) =
        downsample_depth_grid(&depth.inverse_depth, w, h, &mut grid_buf);
    let grid_len = grid_w * grid_h;
    let grid_b64_len = grid_len.div_ceil(3) * 4;

    let mut out = String::with_capacity(
        (256 + grid_b64_len + max_points.min(1536) * 34).min(DEPTH_JSON_MAX_BYTES),
    );
    let _ = write!(
        out,
        "{{\"frame\":{},\"width\":{},\"height\":{},\"min_m\":{:.3},\"max_m\":{:.3},\"grid_w\":{},\"grid_h\":{},\"grid_b64\":\"",
        depth.frame,
        depth.width,
        depth.height,
        finite_f64(min_m),
        finite_f64(max_m),
        grid_w,
        grid_h,
    );
    if grid_len > 0 {
        encode_base64_into(&grid_buf[..grid_len], &mut out);
    }
    out.push_str("\",\"points\":[");

    if w > 0 && h > 0 && depth.inverse_depth.len() >= w * h && total_valid > 0 {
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
                    let cx = if cam.cx > 0.0 {
                        cam.cx * sx
                    } else {
                        w as f64 * 0.5
                    };
                    let cy = if cam.cy > 0.0 {
                        cam.cy * sy
                    } else {
                        h as f64 * 0.5
                    };
                    (cam.fx * sx, cam.fy * sy, cx, cy)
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

        // Pick an effective stride that evenly spans the full frame within
        // max_points while never dropping below the configured stride.
        let mut stride = base_stride;
        while total_valid / (stride * stride) > max_points {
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
                if out.len() + 64 >= DEPTH_JSON_MAX_BYTES {
                    break 'rows;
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

// ---------------------------------------------------------------------------
// 4. eidos:stereo.split_sbs
// ---------------------------------------------------------------------------

/// Configuration of `eidos:stereo.split_sbs`.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig)]
pub struct SplitSbsConfig {
    #[port(
        default = false,
        description = "Swap left and right eye outputs.",
        label = "Swap eyes",
        group = "Stereo",
        advanced = false
    )]
    pub swap_eyes: bool,
    #[port(
        default = 1,
        min = 1,
        max = 4,
        step = 1,
        description = "Integer box-downscale factor applied per eye (1 = native per-eye resolution, 2 = 2x2 box downscale).",
        label = "Downscale",
        group = "Stereo",
        advanced = false
    )]
    pub downscale: i64,
}

impl Default for SplitSbsConfig {
    fn default() -> Self {
        Self {
            swap_eyes: false,
            downscale: 1,
        }
    }
}

/// Persistent pooled `GREY` frame buffers for `eidos:stereo.split_sbs`.
#[derive(Default)]
pub struct SplitSbsState {
    left_pool: Option<((u32, u32), FramePool<()>)>,
    right_pool: Option<((u32, u32), FramePool<()>)>,
}

impl SplitSbsState {
    fn acquire_eye(
        slot: &mut Option<((u32, u32), FramePool<()>)>,
        w: u32,
        h: u32,
        stamp: FrameStamp,
    ) -> Result<eidos_core::FrameLease, EidosError> {
        let res = Resolution::new(w, h).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "split_sbs eye output requires non-zero resolution",
        })?;
        let format = MediaFormat::new(FourCc::GREY, res, ColorSpace::Unknown, ColorRange::Full);
        let layouts = eidos_packed_layouts(FourCc::GREY, w, h, None, None)?;
        let span = layouts.span().ok_or(EidosError::InvalidFrameDescriptor {
            reason: "split_sbs eye layout span overflowed",
        })?;
        let need_new = slot.as_ref().is_none_or(|(size, _)| *size != (w, h));
        if need_new {
            let pool = FramePool::host(4, BufferSize::new(span.max(1), 0))?;
            *slot = Some(((w, h), pool));
        }
        let entry = FrameEntry::new(stamp.sequence, stamp.timestamp_ns, format, layouts);
        if let Some((_, pool)) = slot.as_ref()
            && let Ok(lease) = pool.acquire(entry)
        {
            return Ok(lease);
        }
        allocate_host_frame(format, stamp.timestamp_ns, None, None)
    }
}

#[inline(always)]
fn packed_rgb_luma(row: &[u8], x: usize, channels: PackedChannels) -> u8 {
    match channels {
        PackedChannels::Rgb => {
            let o = x * 3;
            ((77 * u16::from(row[o]) + 150 * u16::from(row[o + 1]) + 29 * u16::from(row[o + 2]))
                >> 8) as u8
        }
        PackedChannels::Bgr => {
            let o = x * 3;
            ((29 * u16::from(row[o]) + 150 * u16::from(row[o + 1]) + 77 * u16::from(row[o + 2]))
                >> 8) as u8
        }
        PackedChannels::Rgba => {
            let o = x * 4;
            ((77 * u16::from(row[o]) + 150 * u16::from(row[o + 1]) + 29 * u16::from(row[o + 2]))
                >> 8) as u8
        }
        PackedChannels::Bgra => {
            let o = x * 4;
            ((29 * u16::from(row[o]) + 150 * u16::from(row[o + 1]) + 77 * u16::from(row[o + 2]))
                >> 8) as u8
        }
    }
}

#[inline(always)]
fn sample_luma_kind(kind: LumaSourceKind, row: &[u8], x: usize) -> u8 {
    match kind {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => row[x],
        LumaSourceKind::Yuyv => row[x * 2],
        LumaSourceKind::Uyvy => row[x * 2 + 1],
        LumaSourceKind::PackedColor(channels) => packed_rgb_luma(row, x, channels),
    }
}

fn write_eye_luma(
    rows: &LumaRows<'_>,
    x_origin: usize,
    scale: usize,
    out_w: usize,
    out_h: usize,
    dst: &mut [u8],
    dst_stride: usize,
) -> Result<(), Fault> {
    let kind = rows.kind();
    match scale {
        1 => match kind {
            LumaSourceKind::Native | LumaSourceKind::Nv12 => {
                for y in 0..out_h {
                    let src = rows.row(y).map_err(node_error)?.data();
                    let dst_row = &mut dst[y * dst_stride..y * dst_stride + out_w];
                    dst_row.copy_from_slice(&src[x_origin..x_origin + out_w]);
                }
            }
            LumaSourceKind::Yuyv => {
                for y in 0..out_h {
                    let src = rows.row(y).map_err(node_error)?.data();
                    let dst_row = &mut dst[y * dst_stride..y * dst_stride + out_w];
                    for (x, out) in dst_row.iter_mut().enumerate() {
                        *out = src[(x_origin + x) * 2];
                    }
                }
            }
            LumaSourceKind::Uyvy => {
                for y in 0..out_h {
                    let src = rows.row(y).map_err(node_error)?.data();
                    let dst_row = &mut dst[y * dst_stride..y * dst_stride + out_w];
                    for (x, out) in dst_row.iter_mut().enumerate() {
                        *out = src[(x_origin + x) * 2 + 1];
                    }
                }
            }
            LumaSourceKind::PackedColor(channels) => {
                for y in 0..out_h {
                    let src = rows.row(y).map_err(node_error)?.data();
                    let dst_row = &mut dst[y * dst_stride..y * dst_stride + out_w];
                    for (x, out) in dst_row.iter_mut().enumerate() {
                        *out = packed_rgb_luma(src, x_origin + x, channels);
                    }
                }
            }
        },
        2 => match kind {
            LumaSourceKind::Native | LumaSourceKind::Nv12 => {
                for y in 0..out_h {
                    let r0 = rows.row(y * 2).map_err(node_error)?.data();
                    let r1 = rows.row(y * 2 + 1).map_err(node_error)?.data();
                    let dst_row = &mut dst[y * dst_stride..y * dst_stride + out_w];
                    for (x, out) in dst_row.iter_mut().enumerate() {
                        let sx = x_origin + x * 2;
                        let sum = u16::from(r0[sx])
                            + u16::from(r0[sx + 1])
                            + u16::from(r1[sx])
                            + u16::from(r1[sx + 1])
                            + 2;
                        *out = (sum >> 2) as u8;
                    }
                }
            }
            LumaSourceKind::Yuyv | LumaSourceKind::Uyvy => {
                let off = usize::from(matches!(kind, LumaSourceKind::Uyvy));
                for y in 0..out_h {
                    let r0 = rows.row(y * 2).map_err(node_error)?.data();
                    let r1 = rows.row(y * 2 + 1).map_err(node_error)?.data();
                    let dst_row = &mut dst[y * dst_stride..y * dst_stride + out_w];
                    for (x, out) in dst_row.iter_mut().enumerate() {
                        let sx = (x_origin + x * 2) * 2 + off;
                        let sum = u16::from(r0[sx])
                            + u16::from(r0[sx + 2])
                            + u16::from(r1[sx])
                            + u16::from(r1[sx + 2])
                            + 2;
                        *out = (sum >> 2) as u8;
                    }
                }
            }
            LumaSourceKind::PackedColor(channels) => {
                for y in 0..out_h {
                    let r0 = rows.row(y * 2).map_err(node_error)?.data();
                    let r1 = rows.row(y * 2 + 1).map_err(node_error)?.data();
                    let dst_row = &mut dst[y * dst_stride..y * dst_stride + out_w];
                    for (x, out) in dst_row.iter_mut().enumerate() {
                        let sx = x_origin + x * 2;
                        let sum = u16::from(packed_rgb_luma(r0, sx, channels))
                            + u16::from(packed_rgb_luma(r0, sx + 1, channels))
                            + u16::from(packed_rgb_luma(r1, sx, channels))
                            + u16::from(packed_rgb_luma(r1, sx + 1, channels))
                            + 2;
                        *out = (sum >> 2) as u8;
                    }
                }
            }
        },
        _ => {
            let denom = (scale * scale) as u32;
            let half = denom / 2;
            for y in 0..out_h {
                let sy0 = y * scale;
                let dst_row = &mut dst[y * dst_stride..y * dst_stride + out_w];
                for (x, out) in dst_row.iter_mut().enumerate() {
                    let sx0 = x_origin + x * scale;
                    let mut sum = 0u32;
                    for dy in 0..scale {
                        let src = rows.row(sy0 + dy).map_err(node_error)?.data();
                        for dx in 0..scale {
                            sum += u32::from(sample_luma_kind(kind, src, sx0 + dx));
                        }
                    }
                    *out = ((sum + half) / denom) as u8;
                }
            }
        }
    }
    Ok(())
}

fn split_luma_rows_into_eyes(
    rows: LumaRows<'_>,
    stamp: FrameStamp,
    config: SplitSbsConfig,
    state: &mut SplitSbsState,
) -> Result<(StyxFrame, StyxFrame), Fault> {
    let src_w = rows.width();
    let src_h = rows.len();
    let eye_w = src_w / 2;
    let scale = (config.downscale.clamp(1, 4)) as usize;
    let out_w = eye_w / scale;
    let out_h = src_h / scale;
    if out_w == 0 || out_h == 0 {
        return Err(Fault {
            code: 1,
            reason: "split_sbs input frame is too small for requested downscale",
        });
    }

    let (left_x, right_x) = if config.swap_eyes {
        (eye_w, 0)
    } else {
        (0, eye_w)
    };

    let mut left_lease =
        SplitSbsState::acquire_eye(&mut state.left_pool, out_w as u32, out_h as u32, stamp)
            .map_err(node_error)?;
    let mut right_lease =
        SplitSbsState::acquire_eye(&mut state.right_pool, out_w as u32, out_h as u32, stamp)
            .map_err(node_error)?;

    {
        let mut planes = left_lease.write().ok_or(Fault {
            code: 1,
            reason: "split_sbs left output frame is not writable",
        })?;
        let plane = planes.plane(0).ok_or(Fault {
            code: 1,
            reason: "split_sbs left output missing plane 0",
        })?;
        write_eye_luma(&rows, left_x, scale, out_w, out_h, plane.data, plane.stride)?;
    }
    {
        let mut planes = right_lease.write().ok_or(Fault {
            code: 1,
            reason: "split_sbs right output frame is not writable",
        })?;
        let plane = planes.plane(0).ok_or(Fault {
            code: 1,
            reason: "split_sbs right output missing plane 0",
        })?;
        write_eye_luma(
            &rows,
            right_x,
            scale,
            out_w,
            out_h,
            plane.data,
            plane.stride,
        )?;
    }

    let left_styx = styx_frame(left_lease).ok_or(Fault {
        code: 1,
        reason: "split_sbs left frame could not be wrapped as styx:frame",
    })?;
    let right_styx = styx_frame(right_lease).ok_or(Fault {
        code: 1,
        reason: "split_sbs right frame could not be wrapped as styx:frame",
    })?;
    Ok((left_styx, right_styx))
}

/// Splits a wide side-by-side stereo `styx:frame` (`2W x H`, Left in `0..W` and
/// Right in `W..2W`) into pooled `GREY` `left` and `right` `styx:frame`s,
/// preserving exact source `timestamp_ns` and `sequence`.
///
/// Supports `GREY`/`R8`, `NV12`/`I420`, `YUYV`/`UYVY`, `RGB3`/`RG24`/`BGR3`,
/// `RGBA`/`BGRA` with **zero steady-state heap allocations once warm**, and
/// automatically decodes compressed `MJPG` streams via pure-Rust `zune-jpeg`.
#[node(
    id = "eidos:stereo.split_sbs",
    summary = "Splits a side-by-side (2W x H) stereo frame into pooled GREY left and right eye frames with optional swap and box downscale",
    inputs("frame", config = SplitSbsConfig),
    outputs("left", "right"),
    metrics(split_ns = "ns"),
    state(SplitSbsState)
)]
pub fn split_sbs(
    ctx: &Ctx,
    frame: &StyxFrame,
    config: SplitSbsConfig,
    state: &mut SplitSbsState,
) -> Result<(StyxFrame, StyxFrame), Fault> {
    let stamp = FrameStamp::of(frame);
    ctx.timed(SplitSbsMetric::SplitNs, || {
        let read = read_frame(frame).map_err(node_error)?;
        let fref = read.frame_ref();
        if fref.format().code == FourCc::MJPG {
            let planes = fref.planes();
            let plane = planes.first().ok_or(Fault {
                code: 1,
                reason: "split_sbs MJPG frame missing plane 0",
            })?;
            let decoded = eidos_io::decode_jpeg(plane.data()).map_err(node_error)?;
            let rows = luma_source_ref(decoded.frame_ref(), LumaPolicy::PreferNative)
                .and_then(|s| s.rows())
                .map_err(node_error)?;
            return split_luma_rows_into_eyes(rows, stamp, config, state);
        }
        let rows = luma_source_ref(fref, LumaPolicy::PreferNative)
            .and_then(|s| s.rows())
            .map_err(node_error)?;
        split_luma_rows_into_eyes(rows, stamp, config, state)
    })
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
        assert_eq!(parsed["grid_w"], 64);
        assert_eq!(parsed["grid_h"], 48);
        let grid_b64 = parsed["grid_b64"].as_str().expect("grid_b64 string");
        assert_eq!(grid_b64.len(), 4096);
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
    fn auto_swap_eyes_recovers_reversed_stereo_pair() {
        // Feed (right, left) in reversed order to simulate an R|L SBS camera.
        let (true_left, true_right) = textured_stereo_pair(160, 120, 12);
        let ctx = Ctx::new();
        let base_cfg = StereoDepthConfig {
            algorithm: StereoAlgorithm::Sgbm,
            num_disparities: 32,
            block_size: 5,
            baseline_m: 0.1,
            focal_px: 240.0,
            min_depth_m: 0.2,
            max_depth_m: 6.0,
            ..StereoDepthConfig::default()
        };

        // Without auto_swap_eyes, reversed eyes yield almost no valid depth.
        let mut no_swap_state = StereoDepthState::default();
        let (bad_depth, _) = depth_stereo(
            &ctx,
            &true_right,
            &true_left,
            None,
            StereoDepthConfig {
                auto_swap_eyes: false,
                ..base_cfg
            },
            &mut no_swap_state,
        )
        .expect("no-swap stereo");
        let bad_valid = bad_depth.inverse_depth.iter().filter(|&&b| b > 0).count();

        // With default auto_swap_eyes = true, eye order is automatically flipped.
        let mut auto_state = StereoDepthState::default();
        let (good_depth, _) = depth_stereo(
            &ctx,
            &true_right,
            &true_left,
            None,
            base_cfg,
            &mut auto_state,
        )
        .expect("auto-swap stereo");
        let good_valid = good_depth.inverse_depth.iter().filter(|&&b| b > 0).count();
        assert_eq!(auto_state.eye_order_locked, Some(true));
        assert!(
            good_valid > 10_000 && good_valid > bad_valid * 5,
            "auto_swap_eyes should recover dense depth: good={good_valid}, bad={bad_valid}"
        );
    }

    #[test]
    fn depth_json_base64_and_orion_64kib_budget() {
        // RFC 4648 base64 vectors.
        for (input, expected) in [
            (&b""[..], ""),
            (b"f", "Zg=="),
            (b"fo", "Zm8="),
            (b"foo", "Zm9v"),
            (b"foob", "Zm9vYg=="),
            (b"fooba", "Zm9vYmE="),
            (b"foobar", "Zm9vYmFy"),
        ] {
            let mut out = String::new();
            encode_base64_into(input, &mut out);
            assert_eq!(out, expected);
        }

        // Dense 640x480 depth map stays well under Orion's 64 KiB IPC frame limit
        // even with max_points = 4096 and full 64x48 base64 grid included.
        let mut inv = vec![128u8; 640 * 480];
        // Mark top-left 10x10 corner invalid (0) to verify zero preservation.
        for y in 0..10 {
            for x in 0..10 {
                inv[y * 640 + x] = 0;
            }
        }
        let dense = DenseDepth {
            frame: 7,
            width: 640,
            height: 480,
            inverse_depth: inv,
        };
        let default_json = format_depth_json(&dense, None, None, DepthJsonConfig::default());
        assert!(
            default_json.len() < 48 * 1024,
            "default depth_json should be well under 48 KiB, got {} bytes",
            default_json.len()
        );
        let parsed: serde_json::Value =
            serde_json::from_str(&default_json).expect("valid default depth json");
        assert_eq!(parsed["grid_w"], 64);
        assert_eq!(parsed["grid_h"], 48);
        let b64 = parsed["grid_b64"].as_str().expect("grid_b64");
        assert_eq!(b64.len(), 4096);
        // Cell (0,0) covers x=0..10, y=0..10 which is all 0 -> first byte is 0 -> starts with 'A'.
        assert!(
            b64.starts_with('A'),
            "expected invalid cell (0,0) == 0, got {}",
            &b64[..4]
        );
        assert!(parsed["points"].as_array().unwrap().len() <= 1024);

        // Even with max_points cranked to 4096, hard ceiling keeps payload < 60 KiB.
        let huge_cfg = DepthJsonConfig {
            stride: 1,
            max_points: 4096,
            ..DepthJsonConfig::default()
        };
        let capped_json = format_depth_json(&dense, None, None, huge_cfg);
        assert!(
            capped_json.len() <= DEPTH_JSON_MAX_BYTES,
            "capped depth_json exceeded 60 KiB: {} bytes",
            capped_json.len()
        );
        let _: serde_json::Value =
            serde_json::from_str(&capped_json).expect("capped depth json must remain valid JSON");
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
