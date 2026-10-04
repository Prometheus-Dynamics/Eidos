//! Full-grid sampling (border ring plus payload) for the per-quad adaptive
//! decode and for decode verification.

use super::*;

/// Largest sampled grid: a 7x7 payload plus a one-cell border on each side.
pub(crate) const MAX_GRID_CELLS: usize = 81;

/// One-byte luma plane read in place, with its row stride.
#[derive(Clone, Copy)]
pub(crate) struct StridedLuma<'a> {
    data: &'a [u8],
    stride: usize,
    width: usize,
    height: usize,
}

/// Where grid cells are sampled from: a one-byte luma plane in place (R8,
/// GREY, NV12 luma; tight or strided) or, for packed sources, the luma row
/// view that converts per pixel.
#[derive(Clone, Copy)]
pub(crate) enum GridSource<'a> {
    Plane(StridedLuma<'a>),
    Rows(LumaRows<'a>),
}

impl<'a> StridedLuma<'a> {
    pub(crate) fn new(data: &'a [u8], stride: usize, width: usize, height: usize) -> Option<Self> {
        if width == 0 || height == 0 || stride < width {
            return None;
        }
        let required = (height - 1).checked_mul(stride)?.checked_add(width)?;
        (data.len() >= required).then_some(Self {
            data,
            stride,
            width,
            height,
        })
    }

    /// The first plane of `frame` when it holds one byte of luma per pixel.
    pub(crate) fn from_frame(frame: &'a FrameLease) -> EidosResult<Option<Self>> {
        let source = luma_source(frame, LumaPolicy::PreferNative)?;
        if !matches!(
            source.kind(),
            eidos_frame::LumaSourceKind::Native | eidos_frame::LumaSourceKind::Nv12
        ) {
            return Ok(None);
        }
        let rows = source.rows()?;
        let plane = source.first_plane()?;
        Ok(Self::new(
            plane.data(),
            plane.stride(),
            rows.width(),
            rows.len(),
        ))
    }

    /// Rounded 3x3 mean around `(sx, sy)` with edge clamping; the same value
    /// as the contiguous decode sampler on a tight plane.
    #[inline(always)]
    pub(crate) fn mean3x3(&self, sx: i32, sy: i32) -> u8 {
        let max_x = self.width as i32 - 1;
        let max_y = self.height as i32 - 1;
        let x0 = (sx - 1).clamp(0, max_x) as usize;
        let x1 = sx.clamp(0, max_x) as usize;
        let x2 = (sx + 1).clamp(0, max_x) as usize;
        let y0 = (sy - 1).clamp(0, max_y) as usize * self.stride;
        let y1 = sy.clamp(0, max_y) as usize * self.stride;
        let y2 = (sy + 1).clamp(0, max_y) as usize * self.stride;
        let data = self.data;
        let sum = u16::from(data[y0 + x0])
            + u16::from(data[y0 + x1])
            + u16::from(data[y0 + x2])
            + u16::from(data[y1 + x0])
            + u16::from(data[y1 + x1])
            + u16::from(data[y1 + x2])
            + u16::from(data[y2 + x0])
            + u16::from(data[y2 + x1])
            + u16::from(data[y2 + x2]);
        ((sum + 4) / 9) as u8
    }
}

impl<'a> GridSource<'a> {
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
    let count = sample_size * sample_size;
    if sample_size == 0 || count > MAX_GRID_CELLS {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "decode grid must be between 1x1 and 9x9 cells",
        });
    }
    let corners = quad.corners;
    let (p00, p10, p11, p01) = (corners[0], corners[1], corners[2], corners[3]);
    let mut top_x = [0.0f32; 9];
    let mut top_y = [0.0f32; 9];
    let mut bottom_x = [0.0f32; 9];
    let mut bottom_y = [0.0f32; 9];
    for gx in 0..sample_size {
        let u = (gx as f32 + 0.5) / sample_size as f32;
        top_x[gx] = lerp(p00.x as f32, p10.x as f32, u);
        top_y[gx] = lerp(p00.y as f32, p10.y as f32, u);
        bottom_x[gx] = lerp(p01.x as f32, p11.x as f32, u);
        bottom_y[gx] = lerp(p01.y as f32, p11.y as f32, u);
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

/// Checks a decoded marker against the sampled full grid. The cells the
/// decoded code expects bright must be brighter, on average, than the cells
/// it expects dark (the border ring and the code's dark payload cells) by at
/// least `min_contrast`. At the midpoint of those two means, at most
/// `max_border_error_percent` % of the border cells may read bright, and at most
/// `max_payload_errors` payload cells may disagree with the code: the decode
/// has to hold at the grid's own threshold, not only at the one a sweep
/// picked.
pub(crate) fn verify_decoded_grid(
    values: &[u8],
    sample_size: usize,
    border_bits: usize,
    marker_size: usize,
    expected_key: u64,
    max_payload_errors: u8,
    config: DecodeVerificationConfig,
) -> bool {
    let byte_count = packed_marker_bytes(marker_size as u8);
    let expects_bright = |gx: usize, gy: usize| {
        !is_border_cell(gx, gy, sample_size, border_bits) && {
            let index = (gy - border_bits) * marker_size + (gx - border_bits);
            expected_key & key_bit_for_index(index, byte_count) != 0
        }
    };
    let (mut bright_sum, mut bright_count) = (0u64, 0u64);
    let (mut dark_sum, mut dark_count) = (0u64, 0u64);
    for gy in 0..sample_size {
        for gx in 0..sample_size {
            let value = u64::from(values[gy * sample_size + gx]);
            if expects_bright(gx, gy) {
                bright_sum += value;
                bright_count += 1;
            } else {
                dark_sum += value;
                dark_count += 1;
            }
        }
    }
    if bright_count == 0 || dark_count == 0 {
        return false;
    }
    // Class means scaled by both counts, to stay in integers.
    let bright_scaled = bright_sum * dark_count;
    let dark_scaled = dark_sum * bright_count;
    let min_delta = u64::from(config.min_contrast) * bright_count * dark_count;
    if bright_scaled < dark_scaled + min_delta {
        return false;
    }
    // A cell reads bright at or above the class midpoint:
    // 2 * value * bright_count * dark_count >= bright_scaled + dark_scaled.
    let midpoint2 = bright_scaled + dark_scaled;
    let scale2 = 2 * bright_count * dark_count;
    let mut border_cells = 0u32;
    let mut border_errors = 0u32;
    let mut payload_errors = 0u32;
    for gy in 0..sample_size {
        for gx in 0..sample_size {
            let reads_bright = u64::from(values[gy * sample_size + gx]) * scale2 >= midpoint2;
            if is_border_cell(gx, gy, sample_size, border_bits) {
                border_cells += 1;
                border_errors += u32::from(reads_bright);
            } else if reads_bright != expects_bright(gx, gy) {
                payload_errors += 1;
            }
        }
    }
    payload_errors <= u32::from(max_payload_errors)
        && border_errors * 100 <= u32::from(config.max_border_error_percent) * border_cells
}
