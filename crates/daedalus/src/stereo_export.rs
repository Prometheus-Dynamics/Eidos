//! Stereo depth estimation (`eidos:depth.stereo`) and compact stock-IPC JSON
//! export nodes for live 3D mapping (`eidos:export.map_json`) and depth point
//! clouds (`eidos:export.depth_json`).
//!
//! - [`depth_stereo`] (`eidos:depth.stereo`): wraps [`eidos_depth::StereoBm`]
//!   and [`eidos_depth::StereoSgbm`] over a rectified stereo pair (`left`,
//!   `right` `styx:frame`s), writing depth in millimetres into a pooled
//!   [`DenseDepth`] (`eidos:dense_depth`, the same hand-off type as
//!   `eidos:dense.map`) and an optional colorized RG24 depth preview frame
//!   from a pooled [`FramePool`]. Zero per-frame heap allocations once warm.
//! - [`map_json`] (`eidos:export.map_json`): turns `eidos:mapping.live_map`
//!   outputs (`pose`, optional `snapshot`, optional `delta`) into a compact,
//!   downsampled JSON `str` for stock `daedalusd` IPC streaming.
//! - [`depth_json`] (`eidos:export.depth_json`): unprojects `eidos:dense_depth`
//!   (from `eidos:depth.stereo` or `eidos:dense.map`) into a compact
//!   downsampled 3D colored point cloud JSON `str`, optionally transformed
//!   into the world/reference frame when a `MapPose` is wired. Relative depth
//!   (`eidos:ml.depth`) goes out as its grid and `kind`, with no points.

use std::fmt::Write as _;
use std::sync::Arc;

use daedalus::prelude::{NodeConfig, WireForm, node};
use daedalus_cpu_author::{Ctx, Fault, Timed};
use daedalus_types::{
    Code, Error as TypeError, FromLiteral, Literal, TypeExpr, TypeKey, Typed, Variant,
};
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

use crate::dense::{DEPTH_KIND_METRIC, DenseDepth, depth_to_mm};
use crate::frames::{StyxFrame, read_frame, styx_frame};
use crate::mapping::{MapDelta, MapPose, MapSnapshot};
use crate::support::{OutputPool, fast_fmt, node_error};
use crate::types::{CameraCalibration, CameraExtrinsics, FrameStamp};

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

/// Appends an unsigned integer directly to `out` via stack `NumBuffer`.
#[inline]
fn push_u64(out: &mut String, v: u64) {
    let mut num = core::fmt::NumBuffer::new();
    out.push_str(v.format_into(&mut num));
}

/// Appends a `u8` (`0..=255`) directly to `out` via stack `NumBuffer`.
#[inline]
fn push_u8(out: &mut String, v: u8) {
    let mut num = core::fmt::NumBuffer::new();
    out.push_str(v.format_into(&mut num));
}

/// Appends a finite `f64` formatted with 3 fixed decimal digits (`{:.3}`) using
/// stack integer arithmetic + `NumBuffer` instead of `core::fmt::Write`.
#[inline]
fn push_f64_fixed3(out: &mut String, raw: f64) {
    let v = finite_f64(raw);
    if v.abs() > 9.0e12 {
        let _ = write!(out, "{v:.3}");
        return;
    }
    let scaled = (v * 1000.0).round() as i64;
    let abs = if scaled < 0 {
        out.push('-');
        scaled.unsigned_abs()
    } else {
        scaled as u64
    };
    let int_part = abs / 1000;
    let frac = (abs % 1000) as usize;
    let mut num = core::fmt::NumBuffer::new();
    out.push_str(int_part.format_into(&mut num));
    let frac_bytes = [
        b'.',
        b'0' + (frac / 100) as u8,
        b'0' + ((frac / 10) % 10) as u8,
        b'0' + (frac % 10) as u8,
    ];
    if let Ok(s) = core::str::from_utf8(&frac_bytes) {
        out.push_str(s);
    }
}

/// Encodes `bytes` as standard RFC 4648 base64 directly into `out` in batched
/// 256-byte ASCII stack chunks (avoiding per-character `String::push` overhead).
fn encode_base64_into(bytes: &[u8], out: &mut String) {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut chunk = [0u8; 256];
    let mut pos = 0usize;
    let mut i = 0usize;
    while i + 3 <= bytes.len() {
        let n =
            (u32::from(bytes[i]) << 16) | (u32::from(bytes[i + 1]) << 8) | u32::from(bytes[i + 2]);
        chunk[pos] = TABLE[((n >> 18) & 0x3F) as usize];
        chunk[pos + 1] = TABLE[((n >> 12) & 0x3F) as usize];
        chunk[pos + 2] = TABLE[((n >> 6) & 0x3F) as usize];
        chunk[pos + 3] = TABLE[(n & 0x3F) as usize];
        pos += 4;
        if pos == chunk.len() {
            if let Ok(s) = core::str::from_utf8(&chunk) {
                out.push_str(s);
            }
            pos = 0;
        }
        i += 3;
    }
    match bytes.len() - i {
        1 => {
            let n = u32::from(bytes[i]) << 16;
            chunk[pos] = TABLE[((n >> 18) & 0x3F) as usize];
            chunk[pos + 1] = TABLE[((n >> 12) & 0x3F) as usize];
            chunk[pos + 2] = b'=';
            chunk[pos + 3] = b'=';
            pos += 4;
        }
        2 => {
            let n = (u32::from(bytes[i]) << 16) | (u32::from(bytes[i + 1]) << 8);
            chunk[pos] = TABLE[((n >> 18) & 0x3F) as usize];
            chunk[pos + 1] = TABLE[((n >> 12) & 0x3F) as usize];
            chunk[pos + 2] = TABLE[((n >> 6) & 0x3F) as usize];
            chunk[pos + 3] = b'=';
            pos += 4;
        }
        _ => {}
    }
    if pos > 0
        && let Ok(s) = core::str::from_utf8(&chunk[..pos])
    {
        out.push_str(s);
    }
}

/// Precomputed 256-entry RGB8 colormap LUT (blue far -> cyan -> green -> yellow
/// -> red near, `0` = invalid black) eliminating 10 float ops per preview pixel.
const DEPTH_COLORMAP_LUT: [[u8; 3]; 256] = {
    const fn chan(t: f64, center: f64) -> u8 {
        let d = 4.0 * t - center;
        let abs_d = if d < 0.0 { -d } else { d };
        let mut v = 1.5 - abs_d;
        if v < 0.0 {
            v = 0.0;
        } else if v > 1.0 {
            v = 1.0;
        }
        (v * 255.0 + 0.5) as u8
    }
    let mut lut = [[0u8; 3]; 256];
    let mut i = 1usize;
    while i < 256 {
        let t = (i as f64 - 1.0) / 254.0;
        lut[i] = [chan(t, 3.0), chan(t, 2.0), chan(t, 1.0)];
        i += 1;
    }
    lut
};

/// Maps a colour index (`0` = no depth, `1..=255` = far..near) to an RGB8
/// color (blue far -> cyan -> green -> yellow -> red near).
#[inline]
pub(crate) fn depth_colormap_rgb(index: u8) -> [u8; 3] {
    DEPTH_COLORMAP_LUT[usize::from(index)]
}

/// The colour scale of a depth map over `[min_m, max_m]`: inverse depth is
/// normalized between the bounds, so the near end is bright.
#[derive(Clone, Copy, Debug)]
struct DepthScale {
    far: f64,
    span: f64,
}

impl DepthScale {
    fn new(min_m: f64, max_m: f64) -> Self {
        let (far, near) = (1.0 / max_m, 1.0 / min_m);
        Self {
            far,
            span: near - far,
        }
    }

    /// The colour index (`1..=255`) of a depth in millimetres, `0` for no depth.
    #[inline]
    fn index(self, depth_mm: u16) -> u8 {
        if depth_mm == 0 {
            return 0;
        }
        let inv_z = 1000.0 / f64::from(depth_mm);
        let t = ((inv_z - self.far) / self.span).clamp(0.0, 1.0);
        (1.0 + 254.0 * t).round() as u8
    }
}

// ---------------------------------------------------------------------------
// 1. eidos:depth.stereo
// ---------------------------------------------------------------------------

/// Stereo matching algorithm for [`depth_stereo`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, WireForm, Serialize, Deserialize)]
pub enum StereoAlgorithm {
    /// OpenCV-compatible Semi-Global Block Matching (`StereoSGBM`).
    #[default]
    #[serde(rename = "sgbm")]
    Sgbm,
    /// OpenCV-compatible Block Matching (`StereoBM`).
    #[serde(rename = "bm")]
    Bm,
}

impl StereoAlgorithm {
    /// Ordered list of supported stereo algorithms (`one_of:...`) for `PortRule::policy`.
    pub const CHOICES_POLICY: &'static str = "one_of:sgbm,bm";
}

impl Typed for StereoAlgorithm {
    const KEY: TypeKey = TypeKey::new("eidos:stereo_algorithm");
    const EXPR: TypeExpr = TypeExpr::Enum(&[
        Variant {
            name: "sgbm",
            payload: None,
        },
        Variant {
            name: "bm",
            payload: None,
        },
    ]);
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
        policy = "one_of:sgbm,bm",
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
        default = 8,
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
        default = 100,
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
        description = "Near depth bound in metres: the near limit of the valid depth range.",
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
        description = "Far depth bound in metres: the far limit of the valid depth range.",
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
        default = true,
        description = "Apply left-eye-guided disparity post-filtering (3x3 valid-only median, edge-guided hole fill, 5x5 joint bilateral smoothing, and temporal IIR stabilization).",
        label = "Edge-aware post-filter",
        group = "Stereo",
        advanced = true
    )]
    pub post_filter: bool,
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
            uniqueness_ratio: 8,
            speckle_window_size: 100,
            speckle_range: 2,
            baseline_m: 0.06,
            focal_px: 600.0,
            min_depth_m: 0.2,
            max_depth_m: 6.0,
            auto_swap_eyes: true,
            post_filter: true,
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

/// Gaussian luma-range weight LUT (`round(64 * exp(-d^2 / (2 * 14^2)))`) for
/// fast integer joint bilateral filtering without `expf` or branches in inner loops.
const BILATERAL_RANGE_LUT: [i32; 256] = {
    const HEAD: [i32; 46] = [
        64, 64, 63, 63, 61, 60, 58, 56, 54, 52, 50, 47, 44, 42, 39, 36, 33, 31, 28, 26, 23, 21, 19,
        17, 15, 13, 11, 10, 9, 8, 6, 6, 5, 4, 3, 3, 2, 2, 2, 1, 1, 1, 1, 1, 0, 0,
    ];
    let mut lut = [0i32; 256];
    let mut i = 0;
    while i < HEAD.len() {
        lut[i] = HEAD[i];
        i += 1;
    }
    lut
};

/// Branchless 9-element median via optimal 19-comparator sorting network.
#[inline(always)]
fn median9_i16(mut a: [i16; 9]) -> i16 {
    #[inline(always)]
    fn sort2(a: &mut [i16; 9], i: usize, j: usize) {
        let (x, y) = (a[i], a[j]);
        a[i] = x.min(y);
        a[j] = x.max(y);
    }
    sort2(&mut a, 1, 2);
    sort2(&mut a, 4, 5);
    sort2(&mut a, 7, 8);
    sort2(&mut a, 0, 1);
    sort2(&mut a, 3, 4);
    sort2(&mut a, 6, 7);
    sort2(&mut a, 1, 2);
    sort2(&mut a, 4, 5);
    sort2(&mut a, 7, 8);
    sort2(&mut a, 0, 3);
    sort2(&mut a, 5, 8);
    sort2(&mut a, 4, 7);
    sort2(&mut a, 3, 6);
    sort2(&mut a, 1, 4);
    sort2(&mut a, 2, 5);
    sort2(&mut a, 4, 7);
    sort2(&mut a, 4, 2);
    sort2(&mut a, 6, 4);
    sort2(&mut a, 4, 2);
    a[4]
}

/// Pass 1: Valid-only 3x3 median filter on fixed-point (`1/16 px`) disparity.
///
/// Removes isolated 1-2 px outlier speckles without blurring silhouettes or
/// filling invalid pixels. Uses a branchless 9-element median sorting network
/// when all 9 neighbors are valid (the common interior case).
fn median3x3_valid_only(
    src: &[i16],
    w: usize,
    h: usize,
    invalid_thresh: i32,
    invalid_val: i16,
    dst: &mut [i16],
) {
    if w < 3 || h < 3 {
        dst.copy_from_slice(src);
        return;
    }
    let thresh = invalid_thresh.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
    // Copy only the 1-px top and bottom borders instead of the entire buffer.
    dst[..w].copy_from_slice(&src[..w]);
    dst[(h - 1) * w..h * w].copy_from_slice(&src[(h - 1) * w..h * w]);

    for y in 1..(h - 1) {
        let rp = &src[(y - 1) * w..y * w];
        let rc = &src[y * w..(y + 1) * w];
        let rn = &src[(y + 1) * w..(y + 2) * w];
        let out = &mut dst[y * w..(y + 1) * w];
        out[0] = rc[0];
        out[w - 1] = rc[w - 1];
        for x in 1..(w - 1) {
            let center = rc[x];
            if center <= thresh {
                out[x] = invalid_val;
                continue;
            }
            let nb = [
                rp[x - 1],
                rp[x],
                rp[x + 1],
                rc[x - 1],
                center,
                rc[x + 1],
                rn[x - 1],
                rn[x],
                rn[x + 1],
            ];
            let min_nb = nb[0]
                .min(nb[1])
                .min(nb[2])
                .min(nb[3])
                .min(nb[5])
                .min(nb[6])
                .min(nb[7])
                .min(nb[8]);
            if min_nb > thresh {
                out[x] = median9_i16(nb);
                continue;
            }
            let mut vals = [0i16; 9];
            let mut n = 0usize;
            for v in nb {
                if v > thresh {
                    vals[n] = v;
                    n += 1;
                }
            }
            if n < 3 {
                out[x] = invalid_val;
            } else {
                for i in 1..n {
                    let key = vals[i];
                    let mut j = i;
                    while j > 0 && vals[j - 1] > key {
                        vals[j] = vals[j - 1];
                        j -= 1;
                    }
                    vals[j] = key;
                }
                out[x] = vals[n / 2];
            }
        }
    }
}

/// Pass 2: Left-eye-luma-guided small-hole fill (radius 1..=3 px).
///
/// Fills invalid pixels only when at least 2 nearby valid neighbors share
/// similar left-eye luma (`|I(p) - I(q)| <= 20`). When matching neighbors
/// straddle a depth discontinuity, prefers the background (lower-disparity)
/// plane so foreground object boundaries stay razor sharp.
fn edge_guided_hole_fill(
    src: &[i16],
    guide: &[u8],
    w: usize,
    h: usize,
    invalid_thresh: i32,
    dst: &mut [i16],
) {
    const MAX_LUMA_DIFF: i32 = 20;
    const JUMP_GUARD: i32 = 6 * DISP_SCALE;
    const BG_BAND: i32 = 3 * DISP_SCALE;

    dst.copy_from_slice(src);
    if w < 7 || h < 7 {
        return;
    }
    let thresh = invalid_thresh.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
    let wi = w as isize;
    let offsets: [(isize, i32); 20] = [
        // Radius 1 (weight 4 / 3)
        (-1, 4),
        (1, 4),
        (-wi, 4),
        (wi, 4),
        (-wi - 1, 3),
        (-wi + 1, 3),
        (wi - 1, 3),
        (wi + 1, 3),
        // Radius 2 (weight 2)
        (-2, 2),
        (2, 2),
        (-2 * wi, 2),
        (2 * wi, 2),
        (-2 * wi - 2, 2),
        (-2 * wi + 2, 2),
        (2 * wi - 2, 2),
        (2 * wi + 2, 2),
        // Radius 3 cardinals (weight 1)
        (-3, 1),
        (3, 1),
        (-3 * wi, 1),
        (3 * wi, 1),
    ];

    for y in 3..(h - 3) {
        let row = y * w;
        for x in 3..(w - 3) {
            let idx = row + x;
            if src[idx] > thresh {
                continue;
            }
            // Quick skip for interior of large invalid voids (e.g. left blind strip).
            if src[idx - 1] <= thresh
                && src[idx + 1] <= thresh
                && src[idx - w] <= thresh
                && src[idx + w] <= thresh
                && src[idx - 2] <= thresh
                && src[idx + 2] <= thresh
                && src[idx - 2 * w] <= thresh
                && src[idx + 2 * w] <= thresh
                && src[idx - 3] <= thresh
                && src[idx + 3] <= thresh
                && src[idx - 3 * w] <= thresh
                && src[idx + 3 * w] <= thresh
            {
                continue;
            }
            let i0 = i32::from(guide[idx]);
            let mut d_sum = 0i32;
            let mut w_sum = 0i32;
            let mut count = 0u32;
            let mut min_d = i32::MAX;
            let mut max_d = i32::MIN;
            let mut samples = [(0i32, 0i32); 20];
            let mut n_samples = 0usize;

            for &(off, sw) in &offsets {
                let nidx = idx.wrapping_add_signed(off);
                let nd_raw = src[nidx];
                if nd_raw <= thresh {
                    continue;
                }
                let diff = (i32::from(guide[nidx]) - i0).abs();
                if diff <= MAX_LUMA_DIFF {
                    let nd = i32::from(nd_raw);
                    let wt = sw * (24 - diff);
                    d_sum += nd * wt;
                    w_sum += wt;
                    count += 1;
                    min_d = min_d.min(nd);
                    max_d = max_d.max(nd);
                    samples[n_samples] = (nd, wt);
                    n_samples += 1;
                }
            }

            if count >= 2 && w_sum > 0 {
                if max_d - min_d <= JUMP_GUARD {
                    dst[idx] = ((d_sum + w_sum / 2) / w_sum) as i16;
                } else {
                    // Occlusion boundary: select background (smaller disparity) cluster.
                    let mut bg_d = 0i32;
                    let mut bg_w = 0i32;
                    let mut bg_n = 0u32;
                    for &(nd, wt) in &samples[..n_samples] {
                        if nd <= min_d + BG_BAND {
                            bg_d += nd * wt;
                            bg_w += wt;
                            bg_n += 1;
                        }
                    }
                    if bg_n >= 2 && bg_w > 0 {
                        dst[idx] = ((bg_d + bg_w / 2) / bg_w) as i16;
                    }
                }
            }
        }
    }
}

/// Pass 3 (separable 1x5 horizontal + 5x1 vertical): Fast integer joint
/// bilateral filter guided by left-eye luma with a hard disparity-jump guard
/// (`<= 4 px`) — 10 taps/pixel instead of 25 (2.5x fewer ops) with L1-contiguous
/// horizontal filtering and early range-LUT cutoff (`|ΔI| < 44`).
fn joint_bilateral_5x5_sep(
    src: &[i16],
    guide: &[u8],
    w: usize,
    h: usize,
    invalid_thresh: i32,
    tmp: &mut [i16],
    dst: &mut [i16],
) {
    const DISP_GUARD: i32 = 4 * DISP_SCALE;
    const CENTER_W: i32 = 3 * 64;

    if w < 5 || h < 5 {
        dst.copy_from_slice(src);
        return;
    }
    let thresh = invalid_thresh.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;

    // Horizontal 1x5 pass (`src` -> `tmp`): 100% L1-contiguous row reads.
    for y in 0..h {
        let row = y * w;
        let sr = &src[row..row + w];
        let gr = &guide[row..row + w];
        let tr = &mut tmp[row..row + w];
        tr[0] = sr[0];
        tr[1] = sr[1];
        tr[w - 2] = sr[w - 2];
        tr[w - 1] = sr[w - 1];
        for x in 2..(w - 2) {
            let dc_raw = sr[x];
            if dc_raw <= thresh {
                tr[x] = dc_raw;
                continue;
            }
            let dc = i32::from(dc_raw);
            let ic = gr[x];
            let mut d_sum = dc * CENTER_W;
            let mut w_sum = CENTER_W;
            // Taps at x-2, x-1, x+1, x+2 with spatial weights [1, 2, 2, 1].
            for (nx, sw) in [(x - 2, 1), (x - 1, 2), (x + 1, 2), (x + 2, 1)] {
                let diff = usize::from(gr[nx].abs_diff(ic));
                if diff >= 44 {
                    continue;
                }
                let nd_raw = sr[nx];
                if nd_raw <= thresh {
                    continue;
                }
                let nd = i32::from(nd_raw);
                if (nd - dc).abs() > DISP_GUARD {
                    continue;
                }
                let wt = sw * BILATERAL_RANGE_LUT[diff];
                d_sum += nd * wt;
                w_sum += wt;
            }
            tr[x] = ((d_sum + (w_sum >> 1)) / w_sum) as i16;
        }
    }

    // Vertical 5x1 pass (`tmp` -> `dst`).
    dst[..2 * w].copy_from_slice(&tmp[..2 * w]);
    dst[(h - 2) * w..h * w].copy_from_slice(&tmp[(h - 2) * w..h * w]);
    for y in 2..(h - 2) {
        let r0 = &tmp[(y - 2) * w..(y - 1) * w];
        let r1 = &tmp[(y - 1) * w..y * w];
        let r2 = &tmp[y * w..(y + 1) * w];
        let r3 = &tmp[(y + 1) * w..(y + 2) * w];
        let r4 = &tmp[(y + 2) * w..(y + 3) * w];
        let g0 = &guide[(y - 2) * w..(y - 1) * w];
        let g1 = &guide[(y - 1) * w..y * w];
        let g2 = &guide[y * w..(y + 1) * w];
        let g3 = &guide[(y + 1) * w..(y + 2) * w];
        let g4 = &guide[(y + 2) * w..(y + 3) * w];
        let out = &mut dst[y * w..(y + 1) * w];
        out[0] = r2[0];
        out[1] = r2[1];
        out[w - 2] = r2[w - 2];
        out[w - 1] = r2[w - 1];
        for x in 2..(w - 2) {
            let dc_raw = r2[x];
            if dc_raw <= thresh {
                out[x] = dc_raw;
                continue;
            }
            let dc = i32::from(dc_raw);
            let ic = g2[x];
            let mut d_sum = dc * CENTER_W;
            let mut w_sum = CENTER_W;
            for (nd_raw, ng, sw) in [
                (r0[x], g0[x], 1),
                (r1[x], g1[x], 2),
                (r3[x], g3[x], 2),
                (r4[x], g4[x], 1),
            ] {
                let diff = usize::from(ng.abs_diff(ic));
                if diff >= 44 {
                    continue;
                }
                if nd_raw <= thresh {
                    continue;
                }
                let nd = i32::from(nd_raw);
                if (nd - dc).abs() > DISP_GUARD {
                    continue;
                }
                let wt = sw * BILATERAL_RANGE_LUT[diff];
                d_sum += nd * wt;
                w_sum += wt;
            }
            out[x] = ((d_sum + (w_sum >> 1)) / w_sum) as i16;
        }
    }
}

/// Standalone 5x5 joint bilateral wrapper (used by unit tests).
#[cfg(test)]
fn joint_bilateral_5x5(
    src: &[i16],
    guide: &[u8],
    w: usize,
    h: usize,
    invalid_thresh: i32,
    dst: &mut [i16],
) {
    let mut tmp = vec![0i16; src.len()];
    joint_bilateral_5x5_sep(src, guide, w, h, invalid_thresh, &mut tmp, dst);
}

/// Pass 4: Lightweight temporal IIR stabilizer (`alpha = 0.55`, fixed-point
/// `141/256` with zero integer divisions) across consecutive frames when both
/// left-eye luma (`|ΔI| <= 12`) and disparity (`|Δd| <= 3 px`) are stable,
/// with instantaneous reset on motion or scene change.
#[allow(clippy::too_many_arguments)]
fn temporal_iir_stabilize(
    disp: &mut [i16],
    guide: &[u8],
    prev_disp: &mut Vec<i16>,
    prev_luma: &mut Vec<u8>,
    prev_dims: &mut (usize, usize),
    w: usize,
    h: usize,
    invalid_thresh: i32,
) {
    const LUMA_STATIC_MAX: u8 = 12;
    const DISP_STATIC_MAX: i32 = 3 * DISP_SCALE;

    let n = w * h;
    if *prev_dims != (w, h) || prev_disp.len() != n || prev_luma.len() != n {
        prev_disp.clear();
        prev_disp.extend_from_slice(&disp[..n]);
        prev_luma.clear();
        prev_luma.extend_from_slice(&guide[..n]);
        *prev_dims = (w, h);
        return;
    }

    let thresh = invalid_thresh.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
    for (((d_slot, pd_slot), &i_now), pi_slot) in disp[..n]
        .iter_mut()
        .zip(prev_disp[..n].iter_mut())
        .zip(&guide[..n])
        .zip(prev_luma[..n].iter_mut())
    {
        let d_now_raw = *d_slot;
        let d_prev_raw = *pd_slot;
        let d_out = if d_now_raw > thresh
            && d_prev_raw > thresh
            && i_now.abs_diff(*pi_slot) <= LUMA_STATIC_MAX
            && (i32::from(d_now_raw) - i32::from(d_prev_raw)).abs() <= DISP_STATIC_MAX
        {
            ((i32::from(d_now_raw) * 141 + i32::from(d_prev_raw) * 115 + 128) >> 8) as i16
        } else {
            d_now_raw
        };
        *d_slot = d_out;
        *pd_slot = d_out;
        *pi_slot = i_now;
    }
}

/// Persistent scratch and pools of `eidos:depth.stereo`.
#[derive(Default)]
pub struct StereoDepthState {
    sgbm: Option<(StereoSgbmConfig, StereoSgbm)>,
    bm: Option<(StereoBmConfig, StereoBm)>,
    disparity: Vec<i16>,
    guide_luma: Vec<u8>,
    disp_a: Vec<i16>,
    disp_b: Vec<i16>,
    prev_disp: Vec<i16>,
    prev_luma: Vec<u8>,
    prev_dims: (usize, usize),
    prev_swapped: bool,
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
/// using [`StereoSgbm`] or [`StereoBm`], outputting depth in millimetres as
/// `eidos:dense_depth` and an optional colorized RGB24 depth preview frame.
#[node(
    id = "eidos:depth.stereo",
    summary = "Stereo depth from an already-rectified pair (StereoSGBM / StereoBM; no rectification here) producing depth in millimetres and optional colorized preview",
    inputs("left", "right", "calibration", "extrinsics", config = StereoDepthConfig),
    outputs("depth", "preview"),
    metrics(stereo_ns = "ns", valid_pixels = "count", eyes_swapped = "count"),
    state(StereoDepthState)
)]
pub fn depth_stereo(
    ctx: &Ctx,
    left: &StyxFrame,
    right: &StyxFrame,
    calibration: Option<&CameraCalibration>,
    extrinsics: Option<&CameraExtrinsics>,
    config: StereoDepthConfig,
    state: &mut StereoDepthState,
) -> Result<(Arc<DenseDepth>, Option<StyxFrame>), Fault> {
    let _ = extrinsics;
    let camera = calibration;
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
    let invalid_thresh = ((min_disp - 1) * DISP_SCALE).max(0);
    let invalid_val = ((min_disp - 1) * DISP_SCALE) as i16;
    if swapped != state.prev_swapped {
        state.prev_dims = (0, 0);
        state.prev_swapped = swapped;
    }

    ctx.timed(DepthStereoMetric::StereoNs, || -> Result<(), Fault> {
        if config.post_filter {
            // Copy tight left-eye luma guide before matcher consumes BorrowedLuma.
            let n = w * h;
            state.guide_luma.clear();
            state
                .guide_luma
                .reserve(n.saturating_sub(state.guide_luma.capacity()));
            for y in 0..h {
                if let Some(row) = match_left.row(y) {
                    state.guide_luma.extend_from_slice(&row[..w]);
                } else {
                    state.guide_luma.resize(state.guide_luma.len() + w, 0);
                }
            }
        }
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
                    .map_err(node_error)?;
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
                    .map_err(node_error)?;
            }
        }
        if config.post_filter && state.disparity.len() == w * h && state.guide_luma.len() == w * h {
            let n = w * h;
            state.disp_a.resize(n, invalid_val);
            state.disp_b.resize(n, invalid_val);
            median3x3_valid_only(
                &state.disparity,
                w,
                h,
                invalid_thresh,
                invalid_val,
                &mut state.disp_a,
            );
            edge_guided_hole_fill(
                &state.disp_a,
                &state.guide_luma,
                w,
                h,
                invalid_thresh,
                &mut state.disp_b,
            );
            joint_bilateral_5x5_sep(
                &state.disp_b,
                &state.guide_luma,
                w,
                h,
                invalid_thresh,
                &mut state.disp_a,
                &mut state.disparity,
            );
            temporal_iir_stabilize(
                &mut state.disparity,
                &state.guide_luma,
                &mut state.prev_disp,
                &mut state.prev_luma,
                &mut state.prev_dims,
                w,
                h,
                invalid_thresh,
            );
        } else if !config.post_filter {
            state.prev_dims = (0, 0);
        }
        Ok(())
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
    // `z = fx * baseline / (d16 / 16) => 1/z = d16 / (16 * fx * baseline)`
    let inv_fx_b_scale = 1.0f32 / ((DISP_SCALE as f64) * fx * baseline) as f32;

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
            out.timestamp_ns = stamp.timestamp_ns;
            out.sequence = stamp.sequence;
            out.width = w as u64;
            out.height = h as u64;
            out.kind = DEPTH_KIND_METRIC;
            out.scale = 1.0;
            out.shift = 0.0;
            out.depth_mm.clear();
            out.depth_mm.resize(w * h, 0);
            for (dst, &d16) in out.depth_mm.iter_mut().zip(disp.iter()) {
                if i32::from(d16) > invalid_thresh {
                    let inv_z = f32::from(d16) * inv_fx_b_scale;
                    if inv_z >= far && inv_z <= near {
                        *dst = depth_to_mm(1.0 / inv_z);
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
            let scale = DepthScale::new(f64::from(min_d), f64::from(max_d));
            for y in 0..h {
                let src_row = &depth.depth_mm[y * w..(y + 1) * w];
                let dst_row = &mut plane.data[y * stride..y * stride + w * 3];
                for (x, &mm) in src_row.iter().enumerate() {
                    let rgb = depth_colormap_rgb(scale.index(mm));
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

/// A pose's `sigma` object: the position sigmas in metres along the
/// reference frame's axes and `yaw_rad`, the rotation sigma about the
/// reference frame's `z` axis in radians (the reference frame has no other
/// up axis; see `eidos_mapping`'s module docs), from the exported
/// covariance (with the mapper's floors).
fn write_pose_sigma(out: &mut String, sigma: &eidos_estimation::PoseSigma) {
    let [x, y, z] = sigma.position_m;
    out.push_str("\"sigma\":{\"x_m\":");
    fast_fmt::push_f64_fixed(out, x, 5);
    out.push_str(",\"y_m\":");
    fast_fmt::push_f64_fixed(out, y, 5);
    out.push_str(",\"z_m\":");
    fast_fmt::push_f64_fixed(out, z, 5);
    out.push_str(",\"yaw_rad\":");
    fast_fmt::push_f64_fixed(out, sigma.rotation_deg[2].to_radians(), 5);
    out.push('}');
}

pub(crate) fn write_se3_fields(out: &mut String, se3: &Se3Transform) {
    let q = se3_quaternion(se3);
    out.push_str("\"translation\":[");
    fast_fmt::push_f64_fixed(out, se3.translation.x, 4);
    out.push(',');
    fast_fmt::push_f64_fixed(out, se3.translation.y, 4);
    out.push(',');
    fast_fmt::push_f64_fixed(out, se3.translation.z, 4);
    out.push_str("],\"quat\":[");
    fast_fmt::push_f64_fixed(out, q.w, 5);
    out.push(',');
    fast_fmt::push_f64_fixed(out, q.x, 5);
    out.push(',');
    fast_fmt::push_f64_fixed(out, q.y, 5);
    out.push(',');
    fast_fmt::push_f64_fixed(out, q.z, 5);
    out.push(']');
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
        out.push('[');
        fast_fmt::push_f32_fixed(out, xyz[off], 4);
        out.push(',');
        fast_fmt::push_f32_fixed(out, xyz[off + 1], 4);
        out.push(',');
        fast_fmt::push_f32_fixed(out, xyz[off + 2], 4);
        out.push(']');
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

/// Maximum number of 2D tracked SLAM features emitted in `map_json.tracked_2d`
/// for live camera-preview overlays.
const MAX_TRACKED_2D: usize = 200;

fn write_tracked_2d_subsampled(
    out: &mut String,
    features: &[eidos_mapping::TrackedFeature],
    max_features: usize,
) {
    let n = features.len();
    if n == 0 || max_features == 0 {
        return;
    }
    let step = n.div_ceil(max_features).max(1);
    let mut emitted = 0usize;
    let mut i = 0usize;
    while i < n && emitted < max_features {
        if emitted > 0 {
            out.push(',');
        }
        let f = &features[i];
        out.push_str("{\"x\":");
        fast_fmt::push_f32_fixed(out, f.u, 1);
        out.push_str(",\"y\":");
        fast_fmt::push_f32_fixed(out, f.v, 1);
        out.push_str(",\"id\":");
        push_u64(out, u64::from(f.id));
        out.push('}');
        emitted += 1;
        i += step;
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
    let tracked_count = pose.features.len();
    let map_points_count = if let Some(snap) = snapshot {
        snap.snapshot.points.len()
    } else if let Some(delta) = delta {
        delta.points.points.len()
    } else {
        0
    };
    let tags: &[eidos_mapping::TagRecord] = if let Some(snap) = snapshot {
        &snap.snapshot.tags
    } else if let Some(delta) = delta {
        &delta.tags
    } else {
        &[]
    };
    let mut out = String::with_capacity(
        512 + tracked_count.min(MAX_TRACKED_2D) * 32
            + max_pts.min(2048) * 28
            + max_kfs.min(256) * 80,
    );

    let _ = write!(
        out,
        "{{\"frame\":{},\"t_ns\":{},\"timestamp_ns\":{},\"sequence\":{},\"state\":",
        pose.frame, pose.t_ns, pose.t_ns, pose.sequence,
    );
    push_json_str(&mut out, pose.state);
    out.push_str(",\"reason\":");
    push_json_str(&mut out, &pose.reason);
    out.push_str(",\"tracked_count\":");
    push_u64(&mut out, tracked_count as u64);
    out.push_str(",\"tracked_2d\":[");
    write_tracked_2d_subsampled(&mut out, &pose.features, MAX_TRACKED_2D);
    out.push_str("],\"map_points\":");
    push_u64(&mut out, map_points_count as u64);
    out.push_str(",\"tags_seen\":");
    push_u64(&mut out, tags.len() as u64);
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
            ",\"rms_px\":{:.4},\"points\":{},",
            finite_f64(est.rms_px),
            est.points,
        );
        write_pose_sigma(&mut out, &est.sigma);
        out.push('}');
    } else {
        out.push_str("{\"valid\":false,\"state\":");
        push_json_str(&mut out, pose.state);
        out.push('}');
    }
    out.push_str(",\"pose_from\":");
    match pose.pose_from() {
        Some(name) => push_json_str(&mut out, name),
        None => out.push_str("null"),
    }
    // A coasting frame's motion prediction: a guess, never in `pose`.
    out.push_str(",\"predicted\":");
    match (&pose.estimate, &pose.predicted) {
        (None, Some(p)) => {
            let (frame_name, se3) = match &p.rig {
                Some(rig) => ("rig", rig),
                None => ("camera", &p.reference_from_camera),
            };
            let _ = write!(out, "{{\"frame\":\"{frame_name}\",");
            write_se3_fields(&mut out, se3);
            out.push_str(",\"frames_since_pose\":");
            push_u64(&mut out, p.frames_since_pose as u64);
            out.push('}');
        }
        _ => out.push_str("null"),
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
        description = "Near colour bound in metres: depths at or nearer than this take the near end of the colour map (0.8 m for dense.map, min_depth_m for depth.stereo).",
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
        description = "Far colour bound in metres: depths at or beyond this take the far end of the colour map.",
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

/// Target maximum dimension of the compact 2D depth overlay grid in
/// `eidos:export.depth_json`. Each cell is a `u16` (millimetres, 2 bytes), so a
/// `144×108` grid is 31,104 bytes -> 41,472 base64 chars, the same budget as the
/// former 200×150 8-bit grid (40,000 chars) under Orion's 64 KiB IPC limit. A
/// 200×150 `u16` grid would be 80,000 base64 chars on its own.
const DEPTH_GRID_MAX_DIM: usize = 144;

/// Hard JSON byte ceiling so `eidos:export.depth_json` stays comfortably under
/// Orion's 64 KiB IPC frame limit even when the `grid_b64` is included.
const DEPTH_JSON_MAX_BYTES: usize = 60 * 1024;

/// Largest deviation, in percent of the reference depth, a sample may have from
/// its cell's nearer surface and still be averaged with it. A wider jump is a
/// depth discontinuity, whose arithmetic average would create mid-air "flying
/// pixels" when unprojected. Relative, so a far surface tolerates the same
/// relative spread as a near one.
const DEPTH_GRID_INLIER_PERCENT: u32 = 10;

/// Whether `value` lies within the inlier tolerance of `reference` (millimetres).
#[inline]
fn depth_inlier(value: u16, reference: u16) -> bool {
    u32::from(value.abs_diff(reference)) * 100 <= u32::from(reference) * DEPTH_GRID_INLIER_PERCENT
}

/// Combines valid (`1..`, millimetres) depth samples inside one downsampling
/// cell without averaging across foreground/background depth discontinuities.
#[inline]
fn reduce_depth_cell(vals: &mut [u16], n: usize) -> u16 {
    match n {
        0 => 0,
        1 => vals[0],
        2 => {
            let (near, far) = (vals[0].min(vals[1]), vals[0].max(vals[1]));
            if depth_inlier(far, near) {
                (u32::from(near) + u32::from(far)).div_ceil(2) as u16
            } else {
                // Depth discontinuity: keep the nearer (foreground) surface to
                // avoid generating a mid-air flying pixel.
                near
            }
        }
        _ => {
            // Insertion sort on small cell slices (<= 64 samples, typically 3..16).
            for i in 1..n {
                let key = vals[i];
                let mut j = i;
                while j > 0 && vals[j - 1] > key {
                    vals[j] = vals[j - 1];
                    j -= 1;
                }
                vals[j] = key;
            }
            // Lower median (`(n - 1) / 2`) picks the nearer cluster on an even
            // 50/50 split instead of blending across the discontinuity.
            let median = vals[(n - 1) / 2];
            let mut sum = 0u32;
            let mut count = 0u32;
            for &v in &vals[..n] {
                if depth_inlier(v, median) {
                    sum += u32::from(v);
                    count += 1;
                }
            }
            ((sum + count / 2) / count).clamp(1, 65535) as u16
        }
    }
}

/// Downsamples `depth_mm` (`w × h`, `0` = no depth, else millimetres) into a
/// compact aspect-preserving grid (`<= DEPTH_GRID_MAX_DIM` on each side) stored
/// in `grid_buf`, using bilateral-safe median-consistent averaging to prevent
/// flying pixels across depth discontinuities.
/// Returns `(grid_w, grid_h, total_valid_pixels)`.
fn downsample_depth_grid(
    depth_mm: &[u16],
    w: usize,
    h: usize,
    grid_buf: &mut [u16; DEPTH_GRID_MAX_DIM * DEPTH_GRID_MAX_DIM],
) -> (usize, usize, usize) {
    if w == 0 || h == 0 || depth_mm.len() < w * h {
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

    if grid_w == w && grid_h == h {
        let len = w * h;
        grid_buf[..len].copy_from_slice(&depth_mm[..len]);
        let total_valid = depth_mm[..len].iter().filter(|&&v| v > 0).count();
        return (grid_w, grid_h, total_valid);
    }

    let mut total_valid = 0usize;
    let mut samples = [0u16; 64];
    for gy in 0..grid_h {
        let sy0 = gy * h / grid_h;
        let sy1 = ((gy + 1) * h / grid_h).max(sy0 + 1).min(h);
        let step_y = (sy1 - sy0).div_ceil(8).max(1);
        for gx in 0..grid_w {
            let sx0 = gx * w / grid_w;
            let sx1 = ((gx + 1) * w / grid_w).max(sx0 + 1).min(w);
            let step_x = (sx1 - sx0).div_ceil(8).max(1);
            let mut n = 0usize;
            if step_x == 1 && step_y == 1 {
                for sy in sy0..sy1 {
                    let row = &depth_mm[sy * w..sy * w + w];
                    for &v in &row[sx0..sx1] {
                        if v > 0 {
                            samples[n] = v;
                            n += 1;
                        }
                    }
                }
                total_valid += n;
            } else {
                for sy in sy0..sy1 {
                    let row = &depth_mm[sy * w..sy * w + w];
                    let sample_row = (sy - sy0).is_multiple_of(step_y);
                    for (dx, &v) in row[sx0..sx1].iter().enumerate() {
                        if v > 0 {
                            total_valid += 1;
                            if sample_row && dx.is_multiple_of(step_x) && n < samples.len() {
                                samples[n] = v;
                                n += 1;
                            }
                        }
                    }
                }
            }
            grid_buf[gy * grid_w + gx] = reduce_depth_cell(&mut samples, n);
        }
    }
    (grid_w, grid_h, total_valid)
}

/// Resolves `(fx, fy, cx, cy)` scaled to the `w × h` depth map resolution.
fn resolve_depth_intrinsics(
    w: usize,
    h: usize,
    camera: Option<&CameraCalibration>,
    pose: Option<&MapPose>,
    config: DepthJsonConfig,
) -> (f64, f64, f64, f64) {
    if w == 0 || h == 0 {
        let f = config.focal_px.max(1.0);
        return (f, f, 0.0, 0.0);
    }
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
    }
}

/// Unprojects a [`DenseDepth`] (`eidos:dense_depth`) into a compact colored 3D
/// point cloud + 2D depth overlay grid JSON string for stock `daedalusd` IPC
/// streaming. `grid_b64` is the grid's `u16` little-endian values (0 = no
/// depth), base64 encoded; `points` are `[x, y, z, r, g, b]`-style rows in metres.
/// `kind`, `scale` and `shift` are the depth's own ([`DenseDepth`]): for
/// `metric` the grid is millimetres; for `relative_inverse` it is the relative
/// inverse depth, and `points` is empty (no metric scale to unproject with).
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

    let (fx, fy, cx, cy) = resolve_depth_intrinsics(w, h, camera, pose, config);
    let world_xform = if config.world_frame {
        pose.and_then(|p| p.estimate.as_ref())
            .map(|e| e.reference_from_camera)
    } else {
        None
    };

    let scale = DepthScale::new(min_m, max_m);
    let mut grid_buf = [0u16; DEPTH_GRID_MAX_DIM * DEPTH_GRID_MAX_DIM];
    let (grid_w, grid_h, total_valid) = downsample_depth_grid(&depth.depth_mm, w, h, &mut grid_buf);
    let grid_len = grid_w * grid_h;
    let grid_b64_len = grid_len.div_ceil(3) * 4;

    let mut out = String::with_capacity(
        (384 + grid_b64_len + max_points.min(1536) * 34).min(DEPTH_JSON_MAX_BYTES),
    );
    out.push_str("{\"frame\":");
    push_u64(&mut out, depth.frame);
    out.push_str(",\"timestamp_ns\":");
    push_u64(&mut out, depth.timestamp_ns);
    out.push_str(",\"sequence\":");
    push_u64(&mut out, depth.sequence);
    out.push_str(",\"width\":");
    push_u64(&mut out, depth.width);
    out.push_str(",\"height\":");
    push_u64(&mut out, depth.height);
    out.push_str(",\"min_m\":");
    push_f64_fixed3(&mut out, min_m);
    out.push_str(",\"max_m\":");
    push_f64_fixed3(&mut out, max_m);
    out.push_str(",\"fx\":");
    push_f64_fixed3(&mut out, fx);
    out.push_str(",\"fy\":");
    push_f64_fixed3(&mut out, fy);
    out.push_str(",\"cx\":");
    push_f64_fixed3(&mut out, cx);
    out.push_str(",\"cy\":");
    push_f64_fixed3(&mut out, cy);
    if let Some(xf) = world_xform {
        let m = xf.rotation.m;
        let t = xf.translation;
        out.push_str(",\"world_from_cam\":[");
        fast_fmt::push_f64_fixed(&mut out, m[0][0], 5);
        out.push(',');
        fast_fmt::push_f64_fixed(&mut out, m[0][1], 5);
        out.push(',');
        fast_fmt::push_f64_fixed(&mut out, m[0][2], 5);
        out.push(',');
        fast_fmt::push_f64_fixed(&mut out, t.x, 4);
        out.push(',');
        fast_fmt::push_f64_fixed(&mut out, m[1][0], 5);
        out.push(',');
        fast_fmt::push_f64_fixed(&mut out, m[1][1], 5);
        out.push(',');
        fast_fmt::push_f64_fixed(&mut out, m[1][2], 5);
        out.push(',');
        fast_fmt::push_f64_fixed(&mut out, t.y, 4);
        out.push(',');
        fast_fmt::push_f64_fixed(&mut out, m[2][0], 5);
        out.push(',');
        fast_fmt::push_f64_fixed(&mut out, m[2][1], 5);
        out.push(',');
        fast_fmt::push_f64_fixed(&mut out, m[2][2], 5);
        out.push(',');
        fast_fmt::push_f64_fixed(&mut out, t.z, 4);
        out.push(']');
    }
    out.push_str(",\"kind\":");
    push_json_str(&mut out, depth.kind);
    out.push_str(",\"depth_kind\":");
    push_json_str(&mut out, depth.kind);
    // Shortest round-trip decimals: a fit's scale may be far below 0.001.
    let _ = write!(
        out,
        ",\"scale\":{},\"shift\":{}",
        finite_f64(depth.scale),
        finite_f64(depth.shift)
    );
    out.push_str(",\"grid_w\":");
    push_u64(&mut out, grid_w as u64);
    out.push_str(",\"grid_h\":");
    push_u64(&mut out, grid_h as u64);
    out.push_str(",\"grid_b64\":\"");
    if grid_len > 0 {
        let mut grid_bytes = Vec::with_capacity(grid_len * 2);
        for mm in &grid_buf[..grid_len] {
            grid_bytes.extend_from_slice(&mm.to_le_bytes());
        }
        encode_base64_into(&grid_bytes, &mut out);
    }
    out.push_str("\",\"points\":[");

    // Relative depth has no metres to unproject: its grid goes out, marked by `kind`, and no
    // points.
    if depth.is_metric() && w > 0 && h > 0 && depth.depth_mm.len() >= w * h && total_valid > 0 {
        let inv_fx = 1.0 / fx;
        let inv_fy = 1.0 / fy;

        // Dynamically bound emitted 3D points so `grid_b64` + `points` always
        // span the full frame evenly and stay strictly under `DEPTH_JSON_MAX_BYTES`.
        let remaining_bytes = DEPTH_JSON_MAX_BYTES.saturating_sub(out.len() + 64);
        let byte_capped_points = (remaining_bytes / 36).max(1);
        let effective_max_points = max_points.min(byte_capped_points);

        // Pick an effective stride that evenly spans the full frame within
        // effective_max_points while never dropping below the configured stride.
        let mut stride = base_stride;
        while total_valid / (stride * stride) > effective_max_points {
            stride += 1;
        }

        let mut emitted = 0usize;
        'rows: for y in (0..h).step_by(stride) {
            let row = &depth.depth_mm[y * w..(y + 1) * w];
            let yn = (y as f64 - cy) * inv_fy;
            for x in (0..w).step_by(stride) {
                let mm = row[x];
                if mm == 0 {
                    continue;
                }
                if out.len() + 64 >= DEPTH_JSON_MAX_BYTES {
                    break 'rows;
                }
                let zc = f64::from(mm) / 1000.0;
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
                let [r, g, b] = depth_colormap_rgb(scale.index(mm));
                if emitted > 0 {
                    out.push(',');
                }
                out.push('[');
                push_f64_fixed3(&mut out, p.x);
                out.push(',');
                push_f64_fixed3(&mut out, p.y);
                out.push(',');
                push_f64_fixed3(&mut out, p.z);
                out.push(',');
                push_u8(&mut out, r);
                out.push(',');
                push_u8(&mut out, g);
                out.push(',');
                push_u8(&mut out, b);
                out.push(']');
                emitted += 1;
                if emitted >= effective_max_points {
                    break 'rows;
                }
            }
        }
    }

    out.push_str("]}");
    out
}

/// Exports `eidos:dense_depth` (from `eidos:depth.stereo`, `eidos:dense.map` or
/// `eidos:ml.depth`) as a compact downsampled 3D colored point cloud JSON
/// string (`str`); relative depth has no points (see [`format_depth_json`]).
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
            depth_stereo(&ctx, &left, &right, None, None, cfg, &mut state).expect("stereo");
        assert_eq!((depth.width, depth.height), (160, 120));
        assert_eq!(depth.depth_mm.len(), 160 * 120);
        let valid = depth.depth_mm.iter().filter(|&&b| b > 0).count();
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
        assert_eq!(parsed["grid_w"], 144);
        assert_eq!(parsed["grid_h"], 108);
        let grid_b64 = parsed["grid_b64"].as_str().expect("grid_b64 string");
        assert_eq!(grid_b64.len(), 41472);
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
            None,
            StereoDepthConfig {
                auto_swap_eyes: false,
                ..base_cfg
            },
            &mut no_swap_state,
        )
        .expect("no-swap stereo");
        let bad_valid = bad_depth.depth_mm.iter().filter(|&&b| b > 0).count();

        // With default auto_swap_eyes = true, eye order is automatically flipped.
        let mut auto_state = StereoDepthState::default();
        let (good_depth, _) = depth_stereo(
            &ctx,
            &true_right,
            &true_left,
            None,
            None,
            base_cfg,
            &mut auto_state,
        )
        .expect("auto-swap stereo");
        let good_valid = good_depth.depth_mm.iter().filter(|&&b| b > 0).count();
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

        // Dense 640x480 depth map stays strictly under Orion's 60 KiB JSON budget
        // even with the full 144x108 base64 grid (41,472 chars) and max_points = 4096.
        let mut mm = vec![2000u16; 640 * 480];
        // Mark top-left 10x10 corner invalid (0) to verify zero preservation.
        for y in 0..10 {
            for x in 0..10 {
                mm[y * 640 + x] = 0;
            }
        }
        let dense = DenseDepth {
            frame: 7,
            width: 640,
            height: 480,
            depth_mm: mm,
            ..DenseDepth::default()
        };
        let default_json = format_depth_json(&dense, None, None, DepthJsonConfig::default());
        assert!(
            default_json.len() <= DEPTH_JSON_MAX_BYTES,
            "default 144x108 depth_json must stay <= 60 KiB, got {} bytes",
            default_json.len()
        );
        let parsed: serde_json::Value =
            serde_json::from_str(&default_json).expect("valid default depth json");
        assert_eq!(parsed["grid_w"], 144);
        assert_eq!(parsed["grid_h"], 108);
        assert_eq!(parsed["fx"].as_f64(), Some(600.0));
        assert_eq!(parsed["fy"].as_f64(), Some(600.0));
        assert_eq!(parsed["cx"].as_f64(), Some(320.0));
        assert_eq!(parsed["cy"].as_f64(), Some(240.0));
        assert!(
            parsed.get("world_from_cam").is_none(),
            "world_from_cam should be omitted when pose is None"
        );
        let b64 = parsed["grid_b64"].as_str().expect("grid_b64");
        assert_eq!(b64.len(), 41472);
        // Cell (0,0) covers x=0..3, y=0..3 which is all 0 -> first byte is 0 -> starts with 'A'.
        assert!(
            b64.starts_with('A'),
            "expected invalid cell (0,0) == 0, got {}",
            &b64[..4]
        );
        let pts = parsed["points"].as_array().unwrap();
        assert!(
            !pts.is_empty() && pts.len() <= 1024,
            "expected backward-compat points within budget, got {}",
            pts.len()
        );

        // Even with max_points cranked to 4096, hard ceiling keeps payload <= 60 KiB.
        let huge_cfg = DepthJsonConfig {
            stride: 1,
            max_points: 4096,
            ..DepthJsonConfig::default()
        };
        let capped_json = format_depth_json(&dense, None, None, huge_cfg);
        assert!(
            capped_json.len() <= DEPTH_JSON_MAX_BYTES,
            "capped 144x108 depth_json exceeded 60 KiB: {} bytes",
            capped_json.len()
        );
        let _: serde_json::Value =
            serde_json::from_str(&capped_json).expect("capped depth json must remain valid JSON");
    }

    #[test]
    fn depth_json_exports_scaled_intrinsics_and_world_from_cam_matching_points() {
        let dense = DenseDepth {
            frame: 9,
            width: 320,
            height: 240,
            depth_mm: vec![2000u16; 320 * 240],
            ..DenseDepth::default()
        };
        // Calibration authored at 640x480 must scale by 0.5x to match 320x240 depth.
        let cam = CameraCalibration {
            fx: 640.0,
            fy: 620.0,
            cx: 310.0,
            cy: 230.0,
            width: 640,
            height: 480,
            ..CameraCalibration::default()
        };
        let xf = Se3Transform {
            rotation: RotationMatrix3 {
                m: [[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
            },
            translation: Translation3 {
                x: 1.25,
                y: -0.5,
                z: 0.75,
            },
        };
        let pose = MapPose {
            frame: 9,
            t_ns: 0,
            sequence: 9,
            state: "tracking",
            reason: String::new(),
            estimate: Some(eidos_mapping::PoseEstimate {
                reference_from_camera: xf,
                covariance: [[0.0; 6]; 6],
                sigma: eidos_estimation::PoseSigma {
                    position_m: [0.01; 3],
                    rotation_deg: [0.1; 3],
                },
                pose_from: eidos_mapping::PoseFrom::TagsAndFeatures,
                source: "map",
                rms_px: 0.2,
                points: 50,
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
            features: Vec::new(),
            predicted: None,
        };

        let js = format_depth_json(
            &dense,
            Some(&cam),
            Some(&pose),
            DepthJsonConfig {
                stride: 32,
                max_points: 64,
                min_m: 0.2,
                max_m: 6.0,
                focal_px: 999.0,
                world_frame: true,
            },
        );
        let parsed: serde_json::Value = serde_json::from_str(&js).expect("valid depth json");
        assert_eq!(parsed["grid_w"], 144);
        assert_eq!(parsed["grid_h"], 108);
        assert_eq!(parsed["fx"].as_f64(), Some(320.0));
        assert_eq!(parsed["fy"].as_f64(), Some(310.0));
        assert_eq!(parsed["cx"].as_f64(), Some(155.0));
        assert_eq!(parsed["cy"].as_f64(), Some(115.0));

        let mat: Vec<f64> = parsed["world_from_cam"]
            .as_array()
            .expect("world_from_cam array")
            .iter()
            .map(|v| v.as_f64().unwrap())
            .collect();
        assert_eq!(mat.len(), 12);
        assert!((mat[0] - 0.0).abs() < 1e-5);
        assert!((mat[1] - (-1.0)).abs() < 1e-5);
        assert!((mat[3] - 1.25).abs() < 1e-4);
        assert!((mat[4] - 1.0).abs() < 1e-5);
        assert!((mat[7] - (-0.5)).abs() < 1e-4);
        assert!((mat[10] - 1.0).abs() < 1e-5);
        assert!((mat[11] - 0.75).abs() < 1e-4);

        // Unproject pixel (0, 0) using exported intrinsics + world_from_cam and verify
        // it matches the first emitted 3D point in `points`.
        let fx = parsed["fx"].as_f64().unwrap();
        let fy = parsed["fy"].as_f64().unwrap();
        let cx = parsed["cx"].as_f64().unwrap();
        let cy = parsed["cy"].as_f64().unwrap();
        // Every pixel is 2000 mm deep.
        let zc = 2.0;
        let xc = (0.0 - cx) / fx * zc;
        let yc = (0.0 - cy) / fy * zc;
        let wx = mat[0] * xc + mat[1] * yc + mat[2] * zc + mat[3];
        let wy = mat[4] * xc + mat[5] * yc + mat[6] * zc + mat[7];
        let wz = mat[8] * xc + mat[9] * yc + mat[10] * zc + mat[11];
        let pt0 = parsed["points"][0].as_array().expect("first point");
        assert!((pt0[0].as_f64().unwrap() - wx).abs() < 2e-3);
        assert!((pt0[1].as_f64().unwrap() - wy).abs() < 2e-3);
        assert!((pt0[2].as_f64().unwrap() - wz).abs() < 2e-3);

        // When world_frame is false, world_from_cam must be omitted.
        let cam_only = format_depth_json(
            &dense,
            Some(&cam),
            Some(&pose),
            DepthJsonConfig {
                world_frame: false,
                ..DepthJsonConfig::default()
            },
        );
        let parsed_cam: serde_json::Value = serde_json::from_str(&cam_only).unwrap();
        assert!(parsed_cam.get("world_from_cam").is_none());
    }

    #[test]
    fn downsample_depth_grid_prevents_flying_pixels_and_smooths_continuous_surfaces() {
        let (w, h) = (320usize, 240usize);
        let mut mm = vec![8000u16; w * h];
        // Sharp vertical foreground/background boundary at x = 159 (straddles a 2-pixel cell
        // when downsampling 320 -> 144) and sharp horizontal boundary at y = 119.
        for y in 0..119 {
            for x in 0..159 {
                mm[y * w + x] = 2000;
            }
        }
        let mut grid_buf = [0u16; DEPTH_GRID_MAX_DIM * DEPTH_GRID_MAX_DIM];
        let (gw, gh, valid) = downsample_depth_grid(&mm, w, h, &mut grid_buf);
        assert_eq!((gw, gh), (144, 108));
        assert_eq!(valid, w * h);
        for &v in &grid_buf[..gw * gh] {
            assert!(
                v == 2000 || v == 8000,
                "flying pixel detected across sharp depth edge: got {v} (expected 2000 or 8000)"
            );
        }

        // On a smooth continuous surface within the 10 % tolerance, samples average cleanly.
        let mut smooth = vec![5000u16; w * h];
        for y in 0..h {
            for x in 0..w {
                smooth[y * w + x] = 5000 + ((x + y) % 5) as u16; // 5000..=5004
            }
        }
        let (gw2, gh2, _) = downsample_depth_grid(&smooth, w, h, &mut grid_buf);
        assert_eq!((gw2, gh2), (144, 108));
        for &v in &grid_buf[..gw2 * gh2] {
            assert!(
                (5000..=5004).contains(&v),
                "smooth surface value out of range: {v}"
            );
        }
    }

    #[test]
    fn disparity_post_filter_removes_speckles_fills_holes_preserves_edges_and_stabilizes() {
        let (w, h) = (40usize, 30usize);
        let invalid_val = -DISP_SCALE as i16;
        let invalid_thresh = 0i32;

        // Sharp vertical edge at x = 20: left half foreground (luma=40, disp=24 px),
        // right half background (luma=200, disp=8 px).
        let mut guide = vec![0u8; w * h];
        let mut disp = vec![invalid_val; w * h];
        for y in 0..h {
            for x in 0..w {
                if x < 20 {
                    guide[y * w + x] = 40;
                    disp[y * w + x] = (24 * DISP_SCALE) as i16;
                } else {
                    guide[y * w + x] = 200;
                    disp[y * w + x] = (8 * DISP_SCALE) as i16;
                }
            }
        }
        // Inject a 1-pixel outlier speckle inside background.
        disp[15 * w + 30] = (50 * DISP_SCALE) as i16;
        // Inject a small 2x2 hole inside the background (same luma 200).
        for dy in 0..2 {
            for dx in 0..2 {
                disp[(10 + dy) * w + (28 + dx)] = invalid_val;
            }
        }
        // Inject a 1-pixel hole right on the background side of the edge (x=20, luma=200):
        // must fill from background (8 px), NOT bleed foreground (24 px)!
        disp[15 * w + 20] = invalid_val;

        let mut buf_a = vec![invalid_val; w * h];
        let mut buf_b = vec![invalid_val; w * h];
        median3x3_valid_only(&disp, w, h, invalid_thresh, invalid_val, &mut buf_a);
        assert_eq!(
            buf_a[15 * w + 30],
            (8 * DISP_SCALE) as i16,
            "3x3 median must wipe isolated outlier speckle"
        );

        edge_guided_hole_fill(&buf_a, &guide, w, h, invalid_thresh, &mut buf_b);
        assert_eq!(
            buf_b[10 * w + 28],
            (8 * DISP_SCALE) as i16,
            "edge-guided hole fill must close small same-luma hole"
        );
        assert_eq!(
            buf_b[15 * w + 20],
            (8 * DISP_SCALE) as i16,
            "edge-guided hole fill must not bleed foreground disparity across visual edge"
        );

        joint_bilateral_5x5(&buf_b, &guide, w, h, invalid_thresh, &mut buf_a);
        // Edge must remain razor-sharp on both sides of x = 20!
        assert_eq!(
            buf_a[15 * w + 19],
            (24 * DISP_SCALE) as i16,
            "joint bilateral must preserve foreground side of edge"
        );
        assert_eq!(
            buf_a[15 * w + 20],
            (8 * DISP_SCALE) as i16,
            "joint bilateral must preserve background side of edge"
        );

        // Temporal IIR: small jitter (+1 px) on static pixel blends by alpha=0.55;
        // big jump (+10 px) or motion resets instantaneously.
        let mut prev_disp = Vec::new();
        let mut prev_luma = Vec::new();
        let mut prev_dims = (0, 0);
        temporal_iir_stabilize(
            &mut buf_a,
            &guide,
            &mut prev_disp,
            &mut prev_luma,
            &mut prev_dims,
            w,
            h,
            invalid_thresh,
        );
        let mut frame2 = buf_a.clone();
        frame2[15 * w + 30] = (9 * DISP_SCALE) as i16; // +1 px shimmer on static background
        frame2[15 * w + 32] = (18 * DISP_SCALE) as i16; // +10 px sudden scene change
        temporal_iir_stabilize(
            &mut frame2,
            &guide,
            &mut prev_disp,
            &mut prev_luma,
            &mut prev_dims,
            w,
            h,
            invalid_thresh,
        );
        // Expected blended value: (144*55 + 128*45 + 50)/100 = 137 (8.56 px).
        assert_eq!(frame2[15 * w + 30], 137);
        // Expected instant reset on +10 px jump: 288 (18.0 px).
        assert_eq!(frame2[15 * w + 32], (18 * DISP_SCALE) as i16);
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
                pose_from: eidos_mapping::PoseFrom::TagsAndFeatures,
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
            features: Vec::new(),
            predicted: None,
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

    /// `map_json` says what each frame's pose rests on: a valid pose carries
    /// its sigma (position per axis, yaw about the reference `z`) and
    /// `pose_from`; a coasting frame keeps `pose` invalid and carries the
    /// motion prediction in `predicted`, with `pose_from` "prediction"; a lost
    /// frame has neither (`pose_from` and `predicted` null).
    #[test]
    fn map_json_says_what_the_pose_rests_on_and_carries_the_coasting_prediction() {
        let at = |x: f64| Se3Transform {
            rotation: RotationMatrix3 {
                m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            },
            translation: Translation3 { x, y: 0.5, z: 1.5 },
        };
        let parse = |pose: &MapPose| -> serde_json::Value {
            let js = format_map_json(pose, None, None, MapJsonConfig::default());
            serde_json::from_str(&js).expect("valid map json")
        };
        let posed = |pose_from| MapPose {
            frame: 10,
            state: "tracking",
            estimate: Some(eidos_mapping::PoseEstimate {
                reference_from_camera: at(1.0),
                covariance: [[0.0; 6]; 6],
                sigma: eidos_estimation::PoseSigma {
                    position_m: [0.02, 0.25, 0.5],
                    rotation_deg: [1.0, 2.0, 3.0],
                },
                pose_from,
                source: "tags and features",
                rms_px: 0.5,
                points: 40,
                hypotheses: Vec::new(),
                chosen: 0,
                why: String::new(),
                rig: None,
            }),
            ..MapPose::default()
        };

        let tags = parse(&posed(eidos_mapping::PoseFrom::TagsAndFeatures));
        assert_eq!(tags["pose"]["valid"], true);
        let sigma = tags["pose"]["sigma"].as_object().expect("pose.sigma");
        let keys: Vec<&str> = sigma.keys().map(String::as_str).collect();
        assert_eq!(keys.len(), 4, "{keys:?}");
        for key in ["x_m", "y_m", "z_m", "yaw_rad"] {
            assert!(sigma.contains_key(key), "no {key} in {sigma:?}");
        }
        assert_eq!(sigma["x_m"].as_f64(), Some(0.02));
        assert_eq!(sigma["y_m"].as_f64(), Some(0.25));
        assert_eq!(sigma["z_m"].as_f64(), Some(0.5));
        let yaw = sigma["yaw_rad"].as_f64().expect("yaw_rad");
        assert!((yaw - 3.0f64.to_radians()).abs() < 1e-5, "{yaw}");
        assert_eq!(tags["pose_from"], "tags_and_features");
        assert!(tags["predicted"].is_null());
        assert_eq!(
            parse(&posed(eidos_mapping::PoseFrom::Tags))["pose_from"],
            "tags"
        );
        assert_eq!(
            parse(&posed(eidos_mapping::PoseFrom::Features))["pose_from"],
            "features"
        );

        let coasting = parse(&MapPose {
            frame: 11,
            state: "coasting",
            predicted: Some(eidos_mapping::PredictedPose {
                reference_from_camera: at(1.25),
                rig: None,
                frames_since_pose: 2,
            }),
            ..MapPose::default()
        });
        assert_eq!(coasting["pose"]["valid"], false);
        assert_eq!(coasting["pose"]["state"], "coasting");
        assert!(coasting["pose"].get("translation").is_none());
        assert_eq!(coasting["pose_from"], "prediction");
        let predicted = &coasting["predicted"];
        assert_eq!(predicted["frame"], "camera");
        assert_eq!(predicted["frames_since_pose"], 2);
        assert_eq!(predicted["translation"][0].as_f64(), Some(1.25));
        assert_eq!(predicted["quat"].as_array().map(Vec::len), Some(4));

        let lost = parse(&MapPose {
            frame: 40,
            state: "lost",
            ..MapPose::default()
        });
        assert_eq!(lost["pose"]["valid"], false);
        assert!(lost["pose_from"].is_null());
        assert!(lost["predicted"].is_null());
    }
}
