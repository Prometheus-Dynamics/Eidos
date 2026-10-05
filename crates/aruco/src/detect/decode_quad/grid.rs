//! Full-grid sampling (border ring plus payload) for the per-quad adaptive
//! decode and for marker validation.

use super::*;
use crate::decode::luma_plane::StridedLuma;

/// Largest sampled grid: a 7x7 payload plus a one-cell border on each side.
pub(crate) const MAX_GRID_CELLS: usize = 81;

/// Where grid cells are sampled from: a one-byte luma plane in place (R8,
/// GREY, NV12 luma; tight or strided) or, for packed sources, the luma row
/// view that converts per pixel.
#[derive(Clone, Copy)]
pub(crate) enum GridSource<'a> {
    Plane(StridedLuma<'a>),
    Rows(LumaRows<'a>),
}

impl<'a> GridSource<'a> {
    /// The one-byte luma plane, when the source is one.
    pub(crate) fn plane(&self) -> Option<StridedLuma<'a>> {
        match self {
            Self::Plane(plane) => Some(*plane),
            Self::Rows(_) => None,
        }
    }

    pub(crate) fn from_frame(frame: &'a FrameLease) -> EidosResult<Self> {
        if let Some(plane) = StridedLuma::from_frame(frame)? {
            return Ok(Self::Plane(plane));
        }
        Ok(Self::Rows(
            luma_source(frame, LumaPolicy::PreferNative)?.rows()?,
        ))
    }

    #[inline(always)]
    fn mean3x3(&self, sx: i32, sy: i32) -> EidosResult<u8> {
        match self {
            Self::Plane(plane) => Ok(plane.mean3x3(sx, sy)),
            Self::Rows(rows) => {
                let mut sum = 0u16;
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        sum += u16::from(sample_luma(
                            BorderMode::Clamp,
                            *rows,
                            rows.width(),
                            rows.len(),
                            sx + dx,
                            sy + dy,
                        )?);
                    }
                }
                Ok(((sum + 4) / 9) as u8)
            }
        }
    }
}

/// Samples every cell of the `sample_size` x `sample_size` grid (border ring
/// included) as the rounded 3x3 mean at the cell centre, row-major into
/// `values`, and returns the cell count. Cell centres are placed exactly as
/// the payload samplers place them.
pub(crate) fn sample_full_grid_mean3x3(
    source: GridSource<'_>,
    quad: &ArucoQuad,
    sample_size: usize,
    values: &mut [u8; MAX_GRID_CELLS],
) -> EidosResult<usize> {
    sample_full_grid_mean3x3_at(source, quad_corners_f32(quad), sample_size, values)
}

/// The corners of `quad` as `f32`.
#[inline(always)]
pub(crate) fn quad_corners_f32(quad: &ArucoQuad) -> [PointF; 4] {
    quad.corners.map(|point| PointF {
        x: point.x as f32,
        y: point.y as f32,
    })
}

/// [`sample_full_grid_mean3x3`] for sub-pixel corners.
pub(crate) fn sample_full_grid_mean3x3_at(
    source: GridSource<'_>,
    corners: [PointF; 4],
    sample_size: usize,
    values: &mut [u8; MAX_GRID_CELLS],
) -> EidosResult<usize> {
    let count = sample_size * sample_size;
    if sample_size == 0 || count > MAX_GRID_CELLS {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "decode grid must be between 1x1 and 9x9 cells",
        });
    }
    let (p00, p10, p11, p01) = (corners[0], corners[1], corners[2], corners[3]);
    let mut top_x = [0.0f32; 9];
    let mut top_y = [0.0f32; 9];
    let mut bottom_x = [0.0f32; 9];
    let mut bottom_y = [0.0f32; 9];
    for gx in 0..sample_size {
        let u = (gx as f32 + 0.5) / sample_size as f32;
        top_x[gx] = lerp(p00.x, p10.x, u);
        top_y[gx] = lerp(p00.y, p10.y, u);
        bottom_x[gx] = lerp(p01.x, p11.x, u);
        bottom_y[gx] = lerp(p01.y, p11.y, u);
    }
    let mut index = 0usize;
    for gy in 0..sample_size {
        let v = (gy as f32 + 0.5) / sample_size as f32;
        for gx in 0..sample_size {
            let sx = lerp(top_x[gx], bottom_x[gx], v).round() as i32;
            let sy = lerp(top_y[gx], bottom_y[gx], v).round() as i32;
            values[index] = source.mean3x3(sx, sy)?;
            index += 1;
        }
    }
    Ok(count)
}

#[inline(always)]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a.mul_add(1.0 - t, b * t)
}

#[inline(always)]
pub(crate) fn is_border_cell(gx: usize, gy: usize, sample_size: usize, border_bits: usize) -> bool {
    gx < border_bits
        || gy < border_bits
        || gx >= sample_size.saturating_sub(border_bits)
        || gy >= sample_size.saturating_sub(border_bits)
}

/// Otsu split of `values`: the largest level of the dark class. A value is
/// bright when it is strictly greater than the returned level. `None` when
/// every value is equal (no split exists) or `values` holds more than
/// [`MAX_GRID_CELLS`] values.
///
/// Same result as the 256-bin histogram form (the first level with the
/// largest between-class variance), computed by sweeping the splits between
/// distinct sorted values.
pub(crate) fn otsu_dark_level(values: &[u8]) -> Option<u8> {
    let count = values.len();
    if count > MAX_GRID_CELLS {
        return None;
    }
    let mut sorted = [0u8; MAX_GRID_CELLS];
    sorted[..count].copy_from_slice(values);
    let sorted = &mut sorted[..count];
    sorted.sort_unstable();
    let sum_all: u32 = sorted.iter().map(|value| u32::from(*value)).sum();
    let total = count as f32;
    let mut sum_dark = 0u32;
    let mut best_level = None;
    let mut best_between = 0f32;
    for split in 1..count {
        sum_dark += u32::from(sorted[split - 1]);
        if sorted[split] == sorted[split - 1] {
            continue;
        }
        let weight_dark = split as f32;
        let weight_bright = total - weight_dark;
        let mean_dark = sum_dark as f32 / weight_dark;
        let mean_bright = (sum_all - sum_dark) as f32 / weight_bright;
        let between =
            weight_dark * weight_bright * (mean_dark - mean_bright) * (mean_dark - mean_bright);
        if between > best_between {
            best_between = between;
            best_level = Some(sorted[split - 1]);
        }
    }
    best_level
}

/// Packed payload key of a full grid read with one dark level: payload cell
/// `i` (row-major inside the border) is set when it is brighter than
/// `dark_level`.
pub(crate) fn payload_key_above(
    values: &[u8],
    sample_size: usize,
    border_bits: usize,
    marker_size: usize,
    dark_level: i16,
) -> u64 {
    let byte_count = packed_marker_bytes(marker_size as u8);
    let mut key = 0u64;
    for y in 0..marker_size {
        let row = (y + border_bits) * sample_size + border_bits;
        for x in 0..marker_size {
            if i16::from(values[row + x]) > dark_level {
                key |= key_bit_for_index(y * marker_size + x, byte_count);
            }
        }
    }
    key
}

/// Packed payload bytes of a full grid read with one dark level, in the
/// `[u8; 7]` layout of [`BitGridSampler::sample_packed_bytes`].
pub(crate) fn payload_bytes_above(
    values: &[u8],
    sample_size: usize,
    border_bits: usize,
    marker_size: usize,
    dark_level: i16,
) -> [u8; 7] {
    let mut packed = [0u8; 7];
    for y in 0..marker_size {
        let row = (y + border_bits) * sample_size + border_bits;
        for x in 0..marker_size {
            if i16::from(values[row + x]) > dark_level {
                let index = y * marker_size + x;
                packed[index / 8] |= 1 << (7 - (index % 8));
            }
        }
    }
    packed
}

pub(crate) fn key_bit_for_index(index: usize, byte_count: usize) -> u64 {
    let byte_index = index / 8;
    if byte_index >= byte_count {
        return 0;
    }
    let bit_in_byte = 7 - (index & 7);
    1u64 << ((byte_count - 1 - byte_index) * 8 + bit_in_byte)
}
