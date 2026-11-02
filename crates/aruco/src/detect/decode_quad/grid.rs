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
    // Cell centres are convex combinations of the corners, so they round
    // into the corners' rounded bounding box; inside the plane by a pixel,
    // the centres are sampled without clamping.
    if let GridSource::Plane(plane) = source
        && corners
            .iter()
            .all(|corner| corner.x.is_finite() && corner.y.is_finite())
    {
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for corner in &corners {
            x0 = x0.min(corner.x);
            y0 = y0.min(corner.y);
            x1 = x1.max(corner.x);
            y1 = y1.max(corner.y);
        }
        if x0 > -1e6
            && y0 > -1e6
            && x1 < 1e6
            && y1 < 1e6
            && plane.box_is_interior(
                x0.floor() as i32 - 1,
                y0.floor() as i32 - 1,
                x1.ceil() as i32 + 1,
                y1.ceil() as i32 + 1,
            )
        {
            if plane.mean3x3_grid_rows(
                (&top_x[..sample_size], &bottom_x[..sample_size]),
                (&top_y[..sample_size], &bottom_y[..sample_size]),
                &mut values[..count],
            ) {
                return Ok(count);
            }
            let mut index = 0usize;
            for gy in 0..sample_size {
                let v = (gy as f32 + 0.5) / sample_size as f32;
                for gx in 0..sample_size {
                    let sx = lerp(top_x[gx], bottom_x[gx], v).round() as i32;
                    let sy = lerp(top_y[gx], bottom_y[gx], v).round() as i32;
                    values[index] = plane.mean3x3_interior(sx, sy);
                    index += 1;
                }
            }
            return Ok(count);
        }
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

/// Cells narrower than this, in pixels, are read at their exact centres
/// ([`sample_full_grid_point_at`]) where a grid is read again (the decoder's
/// retry) or checked (validation): a 3x3 mean of cells that small reaches
/// into the neighbouring cells.
pub(crate) const POINT_SAMPLE_MAX_CELL_PX: f32 = 4.0;

/// The narrowest cell of a `sample_size`-cell grid on `corners`: the
/// shortest side over the cell count.
pub(crate) fn cell_pitch(corners: [PointF; 4], sample_size: usize) -> f32 {
    (0..4)
        .map(|k| {
            let (a, b) = (corners[k], corners[(k + 1) % 4]);
            (a.x - b.x).hypot(a.y - b.y)
        })
        .fold(f32::MAX, f32::min)
        / sample_size.max(1) as f32
}

/// [`sample_full_grid_mean3x3_at`] reading each cell as the bilinear luma
/// at its exact centre instead of the 3x3 mean at the rounded centre: for
/// cells a few pixels wide, whose 3x3 mean reaches into the neighbours.
pub(crate) fn sample_full_grid_point_at(
    plane: StridedLuma<'_>,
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
    let mut index = 0usize;
    for gy in 0..sample_size {
        let v = (gy as f32 + 0.5) / sample_size as f32;
        for gx in 0..sample_size {
            let u = (gx as f32 + 0.5) / sample_size as f32;
            let (top_x, top_y) = (lerp(p00.x, p10.x, u), lerp(p00.y, p10.y, u));
            let (bottom_x, bottom_y) = (lerp(p01.x, p11.x, u), lerp(p01.y, p11.y, u));
            let value = plane.bilinear(lerp(top_x, bottom_x, v), lerp(top_y, bottom_y, v));
            values[index] = value.round().clamp(0.0, 255.0) as u8;
            index += 1;
        }
    }
    Ok(count)
}

#[inline(always)]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a.mul_add(1.0 - t, b * t)
}

/// Marks in `unknown` the grid cells whose centre falls outside the
/// `width` x `height` frame, placed as [`sample_full_grid_mean3x3_at`]
/// places them, and returns how many. Such cells have no pixels to read;
/// they are unknown rather than bright or dark.
pub(crate) fn off_frame_cells(
    corners: [PointF; 4],
    sample_size: usize,
    (width, height): (u32, u32),
    unknown: &mut [bool; MAX_GRID_CELLS],
) -> usize {
    let (p00, p10, p11, p01) = (corners[0], corners[1], corners[2], corners[3]);
    let mut count = 0usize;
    let mut index = 0usize;
    for gy in 0..sample_size {
        let v = (gy as f32 + 0.5) / sample_size as f32;
        for gx in 0..sample_size {
            let u = (gx as f32 + 0.5) / sample_size as f32;
            let top_x = lerp(p00.x, p10.x, u);
            let top_y = lerp(p00.y, p10.y, u);
            let bottom_x = lerp(p01.x, p11.x, u);
            let bottom_y = lerp(p01.y, p11.y, u);
            let sx = lerp(top_x, bottom_x, v).round();
            let sy = lerp(top_y, bottom_y, v).round();
            let off = !(sx >= 0.0 && sy >= 0.0 && sx < width as f32 && sy < height as f32);
            unknown[index] = off;
            count += usize::from(off);
            index += 1;
        }
    }
    count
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
    // A counting sort: the distinct values in ascending order are the set
    // bits of `present`, with their counts in `counts`. The splits, sums and
    // floating-point steps are those of sweeping the sorted values.
    let mut present = [0u64; 4];
    let mut counts = [0u8; 256];
    let mut sum_all = 0u32;
    for value in values {
        present[usize::from(*value >> 6)] |= 1 << (value & 63);
        counts[usize::from(*value)] += 1;
        sum_all += u32::from(*value);
    }
    let total = count as f32;
    let mut sum_dark = 0u32;
    let mut split = 0usize;
    let mut best_level = None;
    let mut best_between = 0f32;
    let mut previous: Option<u8> = None;
    for (word_index, mut word) in present.into_iter().enumerate() {
        while word != 0 {
            let value = (word_index * 64 + word.trailing_zeros() as usize) as u8;
            word &= word - 1;
            // A split between the previous distinct value and this one.
            if let Some(level) = previous {
                let weight_dark = split as f32;
                let weight_bright = total - weight_dark;
                let mean_dark = sum_dark as f32 / weight_dark;
                let mean_bright = (sum_all - sum_dark) as f32 / weight_bright;
                let between = weight_dark
                    * weight_bright
                    * (mean_dark - mean_bright)
                    * (mean_dark - mean_bright);
                if between > best_between {
                    best_between = between;
                    best_level = Some(level);
                }
            }
            let n = usize::from(counts[usize::from(value)]);
            split += n;
            sum_dark += u32::from(value) * n as u32;
            previous = Some(value);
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

#[cfg(test)]
mod tests {
    use super::*;

    /// The sorted-sweep Otsu the counting form replaces.
    fn otsu_by_sorting(values: &[u8]) -> Option<u8> {
        let mut sorted = values.to_vec();
        sorted.sort_unstable();
        let count = sorted.len();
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

    #[test]
    fn counting_otsu_matches_the_sorted_sweep() {
        let mut state = 0x0123_4567_89ab_cdefu64;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        for trial in 0..20_000 {
            let len = [36usize, 64, 81, 1, 2, 17][trial % 6];
            let spread = [255u64, 4, 40, 2][trial % 4];
            let base = (next() % 200) as u8;
            let values: Vec<u8> = (0..len)
                .map(|_| base.saturating_add((next() % (spread + 1)) as u8))
                .collect();
            assert_eq!(
                otsu_dark_level(&values),
                otsu_by_sorting(&values),
                "{values:?}"
            );
        }
        assert_eq!(otsu_dark_level(&[7; 10]), None);
        assert_eq!(otsu_dark_level(&[]), None);
    }

    #[test]
    fn cell_centre_samples_read_two_pixel_cells_that_3x3_means_blur() {
        use eidos_test_fixtures::{FixturePattern, FixtureSize, FrameFixture};
        // A 6x6 checkerboard of 2 px cells (30 and 220) from pixel 4.
        let (origin, cell, cells) = (4usize, 2usize, 6usize);
        let level = |gx: usize, gy: usize| {
            if (gx + gy).is_multiple_of(2) {
                30u8
            } else {
                220
            }
        };
        let mut frame = FrameFixture::new(FixtureSize {
            width: 20,
            height: 20,
        })
        .pattern(FixturePattern::Solid(128))
        .build()
        .expect("frame");
        frame
            .visible_rows_mut(0)
            .expect("rows")
            .for_each_row_mut(|y, mut row| {
                for (x, value) in row.data().iter_mut().enumerate() {
                    let inside = |v: usize| (origin..origin + cell * cells).contains(&v);
                    if inside(x) && inside(y) {
                        *value = level((x - origin) / cell, (y - origin) / cell);
                    }
                }
            });
        let plane = StridedLuma::from_frame(&frame)
            .expect("plane")
            .expect("luma");
        let (lo, hi) = (origin as f32 - 0.5, (origin + cell * cells) as f32 - 0.5);
        let corners = [
            PointF { x: lo, y: lo },
            PointF { x: hi, y: lo },
            PointF { x: hi, y: hi },
            PointF { x: lo, y: hi },
        ];
        let mut point = [0u8; MAX_GRID_CELLS];
        let count = sample_full_grid_point_at(plane, corners, cells, &mut point).expect("point");
        let mut mean = [0u8; MAX_GRID_CELLS];
        sample_full_grid_mean3x3_at(GridSource::Plane(plane), corners, cells, &mut mean)
            .expect("mean");
        let mut blurred = 0;
        for index in 0..count {
            let want = level(index % cells, index / cells);
            assert_eq!(point[index], want, "cell {index}");
            blurred += usize::from(mean[index] != want);
        }
        assert_eq!(
            blurred, count,
            "every 3x3 mean of a 2 px cell mixes in neighbours"
        );
    }
}
