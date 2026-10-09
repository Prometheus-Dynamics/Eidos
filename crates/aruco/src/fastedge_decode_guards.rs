//! Acceptance guards for FastEdge's AprilTag 36h11 decode path.
//!
//! The 16h5 path already gates its decodes (outer-border contrast, fast
//! false-positive gate, a corrected-bit limit). The 36h11 path ran none of
//! those and accepted quads at the dictionary's full correction limit, so a
//! frame-sized quad and a low-contrast blank quad were reported as tags. The
//! guards are typed and apply only to the 36h11 path; the 16h5 path does not
//! use them.
//!
//! Each check runs on the final decode output, before the 16h5 gates and the
//! dedup stages, and allocates nothing: the sampled luma fits a fixed array.

use crate::{ArucoDetections, ArucoDictionary, ArucoQuad};
use eidos_core::FrameLease;
use eidos_frame::{LumaPolicy, luma_source};
use eidos_geometry::{PointI, point_quad_i_sample_bilinear};

use crate::grid_evidence::mean3x3_clamped_u8;

/// Cells across a 36h11 marker: its 6x6 payload plus one black border cell on
/// each side.
const MARKER_CELLS: usize = 8;
const BORDER_CELLS: usize = MARKER_CELLS * MARKER_CELLS - 6 * 6;
const INTERIOR_CELLS: usize = 6 * 6;
const OUTSIDE_SAMPLES: usize = 4 * MARKER_CELLS;
const CONTRAST_SAMPLES: usize = MARKER_CELLS * MARKER_CELLS + OUTSIDE_SAMPLES;

/// Typed acceptance thresholds for FastEdge's 36h11 decodes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct FastedgeDecodeGuards {
    /// Largest accepted mean side, in thousandths of `min(width, height)`.
    pub max_side_per_mille: u32,
    /// Smallest outside-minus-border luma difference, in levels of 255.
    pub min_border_delta: f32,
    /// Smallest border difference, in thousandths of the local luma range.
    pub min_border_range_per_mille: u32,
    /// Smallest interior luma standard deviation, in thousandths of the local
    /// luma range. A blank or uniform interior fails this.
    pub min_interior_spread_per_mille: u32,
    /// Corrected bits allowed, as a percentage of the dictionary's limit.
    pub max_correction_percent: u8,
}

/// The guards the FastEdge 36h11 path uses. The thresholds sit between the
/// measured reference-tag values and the rejected detections on the recorded
/// test video (see the CHANGELOG entry).
pub(crate) const FASTEDGE_36H11_DECODE_GUARDS: FastedgeDecodeGuards = FastedgeDecodeGuards {
    max_side_per_mille: 250,
    min_border_delta: 35.0,
    min_border_range_per_mille: 400,
    min_interior_spread_per_mille: 150,
    max_correction_percent: 60,
};

/// The guards bound to one dictionary: the thresholds plus the corrected-bit
/// limit they imply for that dictionary.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct FastedgeDecodeGate {
    pub guards: FastedgeDecodeGuards,
    pub max_correction_bits: u8,
}

impl FastedgeDecodeGate {
    /// `guards` on `dictionary`, with the decoders' corrected-bit limit set to
    /// `max_correction_percent` of the dictionary's own limit.
    pub(crate) fn for_dictionary(
        guards: FastedgeDecodeGuards,
        dictionary: &ArucoDictionary,
    ) -> Self {
        let max_correction_bits = (u16::from(dictionary.max_correction_bits)
            * u16::from(guards.max_correction_percent)
            / 100) as u8;
        Self {
            guards,
            max_correction_bits,
        }
    }
}

/// Mean edge length of `corners`.
fn mean_side(corners: &[PointI; 4]) -> f32 {
    let mut sum = 0.0f32;
    for i in 0..4 {
        let a = corners[i];
        let b = corners[(i + 1) % 4];
        let dx = (b.x - a.x) as f32;
        let dy = (b.y - a.y) as f32;
        sum += (dx * dx + dy * dy).sqrt();
    }
    sum / 4.0
}

/// Whether the quad is at most `max_side_per_mille` of `min(width, height)`
/// on its mean side.
pub(crate) fn quad_side_passes(
    corners: &[PointI; 4],
    width: usize,
    height: usize,
    guards: FastedgeDecodeGuards,
) -> bool {
    let min_frame = width.min(height) as f32;
    mean_side(corners) * 1000.0 <= guards.max_side_per_mille as f32 * min_frame
}

/// Border and interior contrast of a 36h11 quad, from the luma in `data`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct QuadContrast {
    /// Outside mean minus border mean.
    pub border_delta: f32,
    /// 10th to 90th percentile of the sampled luma.
    pub range: f32,
    /// Standard deviation of the interior luma.
    pub interior_std: f32,
}

/// Samples the 36h11 cell grid, the ring half a cell outside it, and the
/// interior, without allocating.
pub(crate) fn quad_contrast(
    data: &[u8],
    width: usize,
    height: usize,
    corners: [PointI; 4],
) -> QuadContrast {
    let cell = |i: usize| (i as f32 + 0.5) / MARKER_CELLS as f32;
    let mut all = [0u8; CONTRAST_SAMPLES];
    let mut border_sum = 0u32;
    let mut interior_sum = 0.0f32;
    let mut interior_sq = 0.0f32;
    let mut k = 0usize;
    for i in 0..MARKER_CELLS {
        for j in 0..MARKER_CELLS {
            let p = point_quad_i_sample_bilinear(corners, cell(i), cell(j));
            let value =
                mean3x3_clamped_u8(data, width, height, p.x.round() as i32, p.y.round() as i32);
            all[k] = value;
            k += 1;
            if i == 0 || j == 0 || i == MARKER_CELLS - 1 || j == MARKER_CELLS - 1 {
                border_sum += u32::from(value);
            } else {
                let v = f32::from(value);
                interior_sum += v;
                interior_sq += v * v;
            }
        }
    }
    let mut outside_sum = 0u32;
    let offset_lo = -0.5 / MARKER_CELLS as f32;
    let offset_hi = 1.0 + 0.5 / MARKER_CELLS as f32;
    for i in 0..MARKER_CELLS {
        let t = cell(i);
        for (u, v) in [
            (offset_lo, t),
            (offset_hi, t),
            (t, offset_lo),
            (t, offset_hi),
        ] {
            let p = point_quad_i_sample_bilinear(corners, u, v);
            let value =
                mean3x3_clamped_u8(data, width, height, p.x.round() as i32, p.y.round() as i32);
            all[k] = value;
            k += 1;
            outside_sum += u32::from(value);
        }
    }
    all.sort_unstable();
    let p10 = all[CONTRAST_SAMPLES / 10];
    let p90 = all[CONTRAST_SAMPLES * 9 / 10];
    let border_mean = border_sum as f32 / BORDER_CELLS as f32;
    let outside_mean = outside_sum as f32 / OUTSIDE_SAMPLES as f32;
    let interior_mean = interior_sum / INTERIOR_CELLS as f32;
    let variance = (interior_sq / INTERIOR_CELLS as f32 - interior_mean * interior_mean).max(0.0);
    QuadContrast {
        border_delta: outside_mean - border_mean,
        range: f32::from(p90) - f32::from(p10),
        interior_std: variance.sqrt(),
    }
}

/// Whether the contrast of a 36h11 quad is high enough: the border must stand
/// out from the quiet zone by an absolute and a range-relative margin, and
/// the interior must vary.
pub(crate) fn quad_contrast_passes(contrast: &QuadContrast, guards: FastedgeDecodeGuards) -> bool {
    contrast.border_delta >= guards.min_border_delta
        && contrast.border_delta * 1000.0
            >= guards.min_border_range_per_mille as f32 * contrast.range
        && contrast.interior_std * 1000.0
            >= guards.min_interior_spread_per_mille as f32 * contrast.range
}

/// Drops FastEdge 36h11 detections that fail a guard: an oversize quad, a
/// weak border or a flat interior, or more corrected bits than the limit.
pub(crate) fn filter_detections_by_decode_guards(
    frame: &FrameLease,
    detections: &mut ArucoDetections,
    gate: FastedgeDecodeGate,
) -> Result<(), Box<dyn std::error::Error>> {
    let source = luma_source(frame, LumaPolicy::PreferNative)?;
    let rows = source.rows()?;
    let Some(data) = rows.contiguous_data() else {
        return Ok(());
    };
    let width = rows.width();
    let height = rows.len();
    if width == 0 || height == 0 || data.len() < width.saturating_mul(height) {
        return Ok(());
    }
    let FastedgeDecodeGate {
        guards,
        max_correction_bits,
    } = gate;
    detections.items.retain(|detection| {
        let quad: ArucoQuad = detection.quad;
        detection.hamming_distance <= max_correction_bits
            && quad_side_passes(&quad.corners, width, height, guards)
            && quad_contrast_passes(&quad_contrast(data, width, height, quad.corners), guards)
    });
    Ok(())
}
