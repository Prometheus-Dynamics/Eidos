//! Full-grid sampling (border ring plus payload) for the per-quad adaptive
//! decode and for marker validation.

use super::*;
use crate::decode::luma_plane::{StridedLuma, StridedLumaGuard};
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// Largest sampled grid: a 7x7 payload plus a one-cell border on each side.
pub(crate) const MAX_GRID_CELLS: usize = 81;

/// Where grid cells are sampled from: a one-byte luma plane in place (R8,
/// GREY, NV12 luma; tight or strided) or, for packed sources, the luma row
/// view that converts per pixel.
pub(crate) enum GridSource<'a> {
    Plane(StridedLumaGuard<'a>),
    Rows(LumaRows<'a>),
}

impl<'a> GridSource<'a> {
    /// The one-byte luma plane, when the source is one.
    pub(crate) fn plane(&self) -> Option<StridedLuma<'_>> {
        match self {
            Self::Plane(plane) => Some(plane.as_strided()),
            Self::Rows(_) => None,
        }
    }

    pub(crate) fn from_frame(frame: FrameRef<'a>) -> EidosResult<Self> {
        if let Some(plane) = StridedLumaGuard::from_frame(frame)? {
            return Ok(Self::Plane(plane));
        }
        Ok(Self::Rows(
            luma_source_ref(frame, LumaPolicy::PreferNative)?.rows()?,
        ))
    }

    #[cold]
    #[inline(never)]
    fn mean3x3(&self, sx: i32, sy: i32) -> EidosResult<u8> {
        match self {
            Self::Plane(guard) => Ok(guard.as_strided().mean3x3(sx, sy)),
            Self::Rows(rows) => {
                let mut sum = 0u16;
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        sum += u16::from(sample_luma(
                            BorderMode::Clamp,
                            rows,
                            rows.width(),
                            rows.len(),
                            sx.saturating_add(dx),
                            sy.saturating_add(dy),
                        )?);
                    }
                }
                Ok(((sum + 4) / 9) as u8)
            }
        }
    }
}

/// Where a decode grid's cells are placed on its quad.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CellPlacement {
    /// The bilinear blend of the corners, as the payload samplers place
    /// cells: right for a head-on or small tag.
    Bilinear,
    /// The view's perspective ([`projective_weights`]): on a steep view the
    /// cells bunch towards the far side, where the bilinear blend puts them
    /// half a cell to more than a cell off. A quad without a projection
    /// (degenerate or not convex) is placed bilinearly.
    Perspective,
}

/// The centre shift, in pixels, against which [`projective_weights`]
/// judges a quad's perspective: a quad whose projected centre sits this far
/// from its corners' mean is placed halfway between the bilinear and the
/// projective grid, one with much more perspective (a steep view)
/// projectively, one with much less (a small or head-on tag, whose
/// candidate corners are too rough to show its perspective) nearly
/// bilinearly.
const PERSPECTIVE_SHIFT_PX: f32 = 1.0;

/// Cells narrower than this, in pixels, are read at their exact centres
/// ([`sample_full_grid_point_at`]) instead of as 3x3 means when a grid is
/// read with [`CellPlacement::Perspective`]: the 3x3 window is wider than
/// such a cell.
pub(crate) const PERSPECTIVE_POINT_MAX_CELL_PX: f32 = 3.0;

/// The homogeneous weights of a quad's corners 1 to 3 (corner 0 weighs 1):
/// the bilinear blend of the weighted corners over the blend of the weights
/// places cell `(u, v)` of the unit square (corner 0 at `(0, 0)`, 1 at
/// `(1, 0)`, 2 at `(1, 1)`, 3 at `(0, 1)`). The plane projection's weights
/// are shrunk towards 1 (the bilinear grid) by `d^2 / (d^2 + s^2)`, `d`
/// the projected centre's distance from the corners' mean and `s`
/// [`PERSPECTIVE_SHIFT_PX`]; corners still map to corners. `None` for a
/// degenerate or non-convex quad.
pub(crate) fn projective_weights(corners: [PointF; 4]) -> Option<[f32; 3]> {
    let (p00, p10, p11, p01) = (corners[0], corners[1], corners[2], corners[3]);
    // w1 (p10 - p11) + w3 (p01 - p11) = p00 - p11, with w2 = w1 + w3 - 1.
    let (ax, ay) = (p10.x - p11.x, p10.y - p11.y);
    let (bx, by) = (p01.x - p11.x, p01.y - p11.y);
    let (cx, cy) = (p00.x - p11.x, p00.y - p11.y);
    let det = ax * by - bx * ay;
    if det.is_nan() || det.abs() <= 1.0e-6 {
        return None;
    }
    let inv_det = 1.0 / det;
    let w1 = (cx * by - bx * cy) * inv_det;
    let w3 = (ax * cy - cx * ay) * inv_det;
    let w2 = w1 + w3 - 1.0;
    if !(w1 > 0.0 && w2 > 0.0 && w3 > 0.0) {
        return None;
    }
    let sum = 1.0 + w1 + w2 + w3;
    // Algebraic simplification: `dx = rx / sum`, `dy = ry / sum`, so
    // `d^2 / (s^2 + d^2) = (rx^2 + ry^2) / ((s * sum)^2 + rx^2 + ry^2)` —
    // eliminates both `/ sum` divisions (5 -> 2 divisions total).
    let mean_x = 0.25 * (p00.x + p10.x + p11.x + p01.x);
    let mean_y = 0.25 * (p00.y + p10.y + p11.y + p01.y);
    let rx = (p00.x + w1 * p10.x + w2 * p11.x + w3 * p01.x) - sum * mean_x;
    let ry = (p00.y + w1 * p10.y + w2 * p11.y + w3 * p01.y) - sum * mean_y;
    let r2 = rx * rx + ry * ry;
    let s_sum = PERSPECTIVE_SHIFT_PX * sum;
    let k = r2 / (s_sum * s_sum + r2);
    Some([
        k * (w1 - 1.0) + 1.0,
        k * (w2 - 1.0) + 1.0,
        k * (w3 - 1.0) + 1.0,
    ])
}

/// Cell centres of the `sample_size`-cell grid on `corners` with the corner
/// weights of [`projective_weights`], row-major into `xs` and `ys`.
fn perspective_cell_centres(
    corners: [PointF; 4],
    sample_size: usize,
    weights: [f32; 3],
    xs: &mut [f32; MAX_GRID_CELLS],
    ys: &mut [f32; MAX_GRID_CELLS],
) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    super::grid_neon::perspective_cell_centres(corners, sample_size, weights, xs, ys);
    #[cfg(all(
        target_pointer_width = "64",
        not(all(feature = "neon", target_arch = "aarch64"))
    ))]
    perspective_cell_centres_scalar(corners, sample_size, weights, xs, ys);
    #[cfg(not(target_pointer_width = "64"))]
    perspective_cell_centres_by_row(corners, sample_size, weights, xs, ys);
}

#[cfg(any(test, not(target_pointer_width = "64")))]
#[cold]
#[inline(never)]
fn perspective_row_div_fallback(
    row_nx: &[f32; 9],
    row_ny: &[f32; 9],
    row_w: &[f32; 9],
    sample_size: usize,
    xs_row: &mut [f32],
    ys_row: &mut [f32],
) {
    for gx in 0..sample_size {
        let inv = 1.0 / row_w[gx];
        xs_row[gx] = row_nx[gx] * inv;
        ys_row[gx] = row_ny[gx] * inv;
    }
}

/// [`perspective_cell_centres`] in scalar code, one cell at a time, by the
/// NEON lanes' operations in their order: a board and a PC read the same
/// cells. The loop runs over whole rows so it vectorizes.
#[cfg(any(test, target_pointer_width = "64"))]
#[cfg_attr(all(feature = "neon", target_arch = "aarch64"), allow(dead_code))]
fn perspective_cell_centres_scalar(
    corners: [PointF; 4],
    sample_size: usize,
    [w1, w2, w3]: [f32; 3],
    xs: &mut [f32; MAX_GRID_CELLS],
    ys: &mut [f32; MAX_GRID_CELLS],
) {
    let [p00, p10, p11, p01] = corners;
    let n = sample_size as f32;
    let mut us = [0.5f32; 12];
    for (gx, u) in us.iter_mut().enumerate().take(sample_size) {
        *u = (gx as f32 + 0.5) / n;
    }
    for gy in 0..sample_size {
        let v = us[gy];
        let v1 = 1.0 - v;
        let mut row_x = [0.0f32; 12];
        let mut row_y = [0.0f32; 12];
        for ((x, y), &u) in row_x.iter_mut().zip(&mut row_y).zip(&us) {
            let u1 = 1.0 - u;
            let (k00, k10) = (u1 * v1, u * v1 * w1);
            let (k11, k01) = (u * v * w2, u1 * v * w3);
            let inv = 1.0 / (k00 + k10 + k11 + k01);
            *x = (k00 * p00.x + k10 * p10.x + k11 * p11.x + k01 * p01.x) * inv;
            *y = (k00 * p00.y + k10 * p10.y + k11 * p11.y + k01 * p01.y) * inv;
        }
        let row = gy * sample_size..(gy + 1) * sample_size;
        xs[row.clone()].copy_from_slice(&row_x[..sample_size]);
        ys[row].copy_from_slice(&row_y[..sample_size]);
    }
}

/// [`perspective_cell_centres`] on 32-bit targets, where a division costs
/// most: row-linear interpolation and one division a row (Montgomery's
/// batch inversion). Its centres are within 0.001 px of the 64-bit targets'
/// (`the_32_bit_cells_stay_near_the_64_bit_ones`).
#[cfg(any(test, not(target_pointer_width = "64")))]
fn perspective_cell_centres_by_row(
    corners: [PointF; 4],
    sample_size: usize,
    [w1, w2, w3]: [f32; 3],
    xs: &mut [f32; MAX_GRID_CELLS],
    ys: &mut [f32; MAX_GRID_CELLS],
) {
    let (p00, p10, p11, p01) = (corners[0], corners[1], corners[2], corners[3]);
    let inv_n = 1.0 / sample_size as f32;
    let mut us = [0.0f32; 9];
    for (gx, slot) in us.iter_mut().enumerate().take(sample_size) {
        *slot = (gx as f32 + 0.5) * inv_n;
    }
    let mut index = 0usize;
    let mut row_nx = [0.0f32; 9];
    let mut row_ny = [0.0f32; 9];
    let mut row_w = [0.0f32; 9];
    let mut pref = [0.0f32; 9];
    for gy in 0..sample_size {
        let v = us[gy];
        let v1 = 1.0 - v;
        let v1_w1 = v1 * w1;
        let v_w2 = v * w2;
        let v_w3 = v * w3;

        let lw = v1 + v_w3;
        let dw = (v1_w1 + v_w2) - lw;
        let lx = v1 * p00.x + v_w3 * p01.x;
        let dx = (v1_w1 * p10.x + v_w2 * p11.x) - lx;
        let ly = v1 * p00.y + v_w3 * p01.y;
        let dy = (v1_w1 * p10.y + v_w2 * p11.y) - ly;

        let mut prod = 1.0f32;
        for gx in 0..sample_size {
            let u = us[gx];
            let w = lw + u * dw;
            row_nx[gx] = lx + u * dx;
            row_ny[gx] = ly + u * dy;
            row_w[gx] = w;
            pref[gx] = prod;
            prod *= w;
        }
        if prod.is_finite() && prod > 1e-24 && prod < 1e24 {
            let mut inv_tail = 1.0 / prod;
            for gx in (0..sample_size).rev() {
                let inv = pref[gx] * inv_tail;
                inv_tail *= row_w[gx];
                xs[index + gx] = row_nx[gx] * inv;
                ys[index + gx] = row_ny[gx] * inv;
            }
        } else {
            perspective_row_div_fallback(
                &row_nx,
                &row_ny,
                &row_w,
                sample_size,
                &mut xs[index..index + sample_size],
                &mut ys[index..index + sample_size],
            );
        }
        index += sample_size;
    }
}

/// The corner weights a grid on `corners` is placed with: `None` places it
/// bilinearly.
#[inline(always)]
fn placement_weights(placement: CellPlacement, corners: [PointF; 4]) -> Option<[f32; 3]> {
    match placement {
        CellPlacement::Bilinear => None,
        CellPlacement::Perspective => projective_weights(corners),
    }
}

/// Samples every cell of the `sample_size` x `sample_size` grid (border ring
/// included) as the rounded 3x3 mean at the cell centre, row-major into
/// `values`, and returns the cell count. Cell centres are placed exactly as
/// the payload samplers place them.
pub(crate) fn sample_full_grid_mean3x3(
    source: &GridSource<'_>,
    quad: &ArucoQuad,
    sample_size: usize,
    values: &mut [u8; MAX_GRID_CELLS],
) -> EidosResult<usize> {
    sample_full_grid_mean3x3_at(
        source,
        quad_corners_f32(quad),
        sample_size,
        CellPlacement::Bilinear,
        values,
    )
}

/// The corners of `quad` as `f32`.
#[inline(always)]
pub(crate) fn quad_corners_f32(quad: &ArucoQuad) -> [PointF; 4] {
    quad.corners.map(|point| PointF {
        x: point.x as f32,
        y: point.y as f32,
    })
}

/// [`sample_full_grid_mean3x3`] for sub-pixel corners, the cells placed by
/// `placement`.
pub(crate) fn sample_full_grid_mean3x3_at(
    source: &GridSource<'_>,
    corners: [PointF; 4],
    sample_size: usize,
    placement: CellPlacement,
    values: &mut [u8; MAX_GRID_CELLS],
) -> EidosResult<usize> {
    let count = sample_size * sample_size;
    if sample_size == 0 || count > MAX_GRID_CELLS {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "decode grid must be between 1x1 and 9x9 cells",
        });
    }
    if let Some(weights) = placement_weights(placement, corners) {
        return sample_perspective_mean3x3(source, corners, sample_size, weights, values);
    }
    if let GridSource::Plane(guard) = source
        && corners
            .iter()
            .all(|corner| corner.x.is_finite() && corner.y.is_finite())
    {
        let plane = guard.as_strided();
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for corner in &corners {
            x0 = x0.min(corner.x);
            y0 = y0.min(corner.y);
            x1 = x1.max(corner.x);
            y1 = y1.max(corner.y);
        }
        if plane.box_f32_is_interior_3x3(x0, y0, x1, y1) {
            #[cfg(any(
                all(feature = "rvv", target_arch = "riscv64"),
                all(feature = "x86", target_arch = "x86_64"),
                all(feature = "neon", target_arch = "aarch64")
            ))]
            if plane.is_plane_1bpp() {
                let (p00, p10, p11, p01) = (corners[0], corners[1], corners[2], corners[3]);
                let inv_n = 1.0 / sample_size as f32;
                let mut top_x = [0.0f32; 9];
                let mut top_y = [0.0f32; 9];
                let mut bottom_x = [0.0f32; 9];
                let mut bottom_y = [0.0f32; 9];
                for gx in 0..sample_size {
                    let u = (gx as f32 + 0.5) * inv_n;
                    top_x[gx] = lerp(p00.x, p10.x, u);
                    top_y[gx] = lerp(p00.y, p10.y, u);
                    bottom_x[gx] = lerp(p01.x, p11.x, u);
                    bottom_y[gx] = lerp(p01.y, p11.y, u);
                }
                if plane.mean3x3_grid_rows(
                    (&top_x[..sample_size], &bottom_x[..sample_size]),
                    (&top_y[..sample_size], &bottom_y[..sample_size]),
                    &mut values[..count],
                ) {
                    return Ok(count);
                }
            }
            plane.sample_grid_mean3x3_interior_corners_q16(
                corners,
                sample_size,
                &mut values[..count],
            );
            return Ok(count);
        }
    }
    sample_bilinear_mean3x3_fallback(source, corners, sample_size, values)
}

#[cold]
#[inline(never)]
fn sample_bilinear_mean3x3_fallback(
    source: &GridSource<'_>,
    corners: [PointF; 4],
    sample_size: usize,
    values: &mut [u8; MAX_GRID_CELLS],
) -> EidosResult<usize> {
    let count = sample_size * sample_size;
    let (p00, p10, p11, p01) = (corners[0], corners[1], corners[2], corners[3]);
    let inv_n = 1.0 / sample_size as f32;
    let mut top_x = [0.0f32; 9];
    let mut top_y = [0.0f32; 9];
    let mut bottom_x = [0.0f32; 9];
    let mut bottom_y = [0.0f32; 9];
    for gx in 0..sample_size {
        let u = (gx as f32 + 0.5) * inv_n;
        top_x[gx] = lerp(p00.x, p10.x, u);
        top_y[gx] = lerp(p00.y, p10.y, u);
        bottom_x[gx] = lerp(p01.x, p11.x, u);
        bottom_y[gx] = lerp(p01.y, p11.y, u);
    }
    let mut index = 0usize;
    for gy in 0..sample_size {
        let v = (gy as f32 + 0.5) * inv_n;
        for gx in 0..sample_size {
            let sx = lerp(top_x[gx], bottom_x[gx], v).round() as i32;
            let sy = lerp(top_y[gx], bottom_y[gx], v).round() as i32;
            values[index] = source.mean3x3(sx, sy)?;
            index += 1;
        }
    }
    Ok(count)
}

/// [`sample_full_grid_mean3x3_at`] with the cells placed by corner
/// `weights` ([`perspective_cell_centres`]).
#[inline(never)]
fn sample_perspective_mean3x3(
    source: &GridSource<'_>,
    corners: [PointF; 4],
    sample_size: usize,
    weights: [f32; 3],
    values: &mut [u8; MAX_GRID_CELLS],
) -> EidosResult<usize> {
    let count = (sample_size * sample_size).min(MAX_GRID_CELLS);
    let mut xs = [0.0f32; MAX_GRID_CELLS];
    let mut ys = [0.0f32; MAX_GRID_CELLS];
    perspective_cell_centres(corners, sample_size, weights, &mut xs, &mut ys);
    // The centres lie inside the convex quad, so they round into the
    // corners' rounded bounding box; inside the plane by a pixel, they are
    // sampled without clamping. The weights exist only for finite corners.
    if let GridSource::Plane(guard) = source {
        let plane = guard.as_strided();
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for corner in &corners {
            x0 = x0.min(corner.x);
            y0 = y0.min(corner.y);
            x1 = x1.max(corner.x);
            y1 = y1.max(corner.y);
        }
        if plane.box_f32_is_interior_3x3(x0, y0, x1, y1) {
            if plane.mean3x3_cells(&xs[..count], &ys[..count], &mut values[..count]) {
                return Ok(count);
            }
            plane.sample_cells_mean3x3_interior(&xs[..count], &ys[..count], &mut values[..count]);
            return Ok(count);
        }
    }
    sample_perspective_mean3x3_fallback(source, &xs[..count], &ys[..count], &mut values[..count])?;
    Ok(count)
}

#[cold]
#[inline(never)]
fn sample_perspective_mean3x3_fallback(
    source: &GridSource<'_>,
    xs: &[f32],
    ys: &[f32],
    values: &mut [u8],
) -> EidosResult<()> {
    for ((dst, &x), &y) in values.iter_mut().zip(xs).zip(ys) {
        *dst = source.mean3x3(x.round() as i32, y.round() as i32)?;
    }
    Ok(())
}

/// Cells narrower than this, in pixels, are read at their exact centres
/// ([`sample_full_grid_point_at`]) where a grid is read again (the decoder's
/// retry) or checked (validation): a 3x3 mean of cells that small reaches
/// into the neighbouring cells.
pub(crate) const POINT_SAMPLE_MAX_CELL_PX: f32 = 4.0;

/// Minimum squared side length of `corners`, avoiding `sqrtf` and `fdiv.s` on
/// threshold comparisons.
#[inline]
fn min_side_sq(corners: [PointF; 4]) -> f32 {
    let mut min_sq = f32::MAX;
    for k in 0..4 {
        let a = corners[k];
        let b = corners[(k + 1) & 3];
        let dx = a.x - b.x;
        let dy = a.y - b.y;
        min_sq = min_sq.min(dx * dx + dy * dy);
    }
    min_sq
}

/// Whether the narrowest cell of a `sample_size`-cell grid on `corners` is
/// strictly below `max_cell_px` (zero `fsqrt.s`, zero `fdiv.s`).
#[inline]
pub(crate) fn cell_pitch_lt(corners: [PointF; 4], sample_size: usize, max_cell_px: f32) -> bool {
    let limit = max_cell_px * sample_size.max(1) as f32;
    min_side_sq(corners) < limit * limit
}

/// Whether the narrowest cell of a `sample_size`-cell grid on `corners` is at
/// least `min_cell_px` (zero `fsqrt.s`, zero `fdiv.s`).
#[inline]
pub(crate) fn cell_pitch_ge(corners: [PointF; 4], sample_size: usize, min_cell_px: f32) -> bool {
    let limit = min_cell_px * sample_size.max(1) as f32;
    min_side_sq(corners) >= limit * limit
}

/// [`sample_full_grid_mean3x3_at`] reading each cell as the bilinear luma
/// at its exact centre instead of the 3x3 mean at the rounded centre: for
/// cells a few pixels wide, whose 3x3 mean reaches into the neighbours.
#[inline(never)]
pub(crate) fn sample_full_grid_point_at(
    plane: StridedLuma<'_>,
    corners: [PointF; 4],
    sample_size: usize,
    placement: CellPlacement,
    values: &mut [u8; MAX_GRID_CELLS],
) -> EidosResult<usize> {
    let count = sample_size * sample_size;
    if sample_size == 0 || count > MAX_GRID_CELLS {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "decode grid must be between 1x1 and 9x9 cells",
        });
    }
    if let Some(weights) = placement_weights(placement, corners) {
        let mut xs = [0.0f32; MAX_GRID_CELLS];
        let mut ys = [0.0f32; MAX_GRID_CELLS];
        perspective_cell_centres(corners, sample_size, weights, &mut xs, &mut ys);
        bilinear_cells(plane, &xs[..count], &ys[..count], &mut values[..count]);
        return Ok(count);
    }
    // Integer steps and weights, on targets where the division-free read is
    // worth being up to two grey levels away from the 64-bit targets' cells
    // (`the_32_bit_cells_stay_near_the_64_bit_ones`).
    #[cfg(not(target_pointer_width = "64"))]
    if plane.is_plane_1bpp()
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
        if plane.box_f32_is_interior_bilinear(x0, y0, x1, y1) {
            plane.sample_grid_bilinear_interior_corners_q16(
                corners,
                sample_size,
                &mut values[..count],
            );
            return Ok(count);
        }
    }
    sample_bilinear_points(plane, corners, sample_size, values);
    Ok(count)
}

#[inline(never)]
fn sample_bilinear_points(
    plane: StridedLuma<'_>,
    corners: [PointF; 4],
    sample_size: usize,
    values: &mut [u8; MAX_GRID_CELLS],
) {
    let count = sample_size * sample_size;
    let (p00, p10, p11, p01) = (corners[0], corners[1], corners[2], corners[3]);
    let inv_n = 1.0 / sample_size as f32;
    let mut top_x = [0.0f32; 9];
    let mut top_y = [0.0f32; 9];
    let mut bottom_x = [0.0f32; 9];
    let mut bottom_y = [0.0f32; 9];
    for gx in 0..sample_size {
        let u = (gx as f32 + 0.5) * inv_n;
        top_x[gx] = lerp(p00.x, p10.x, u);
        top_y[gx] = lerp(p00.y, p10.y, u);
        bottom_x[gx] = lerp(p01.x, p11.x, u);
        bottom_y[gx] = lerp(p01.y, p11.y, u);
    }
    let mut xs = [0.0f32; MAX_GRID_CELLS];
    let mut ys = [0.0f32; MAX_GRID_CELLS];
    let mut index = 0usize;
    for gy in 0..sample_size {
        let v = (gy as f32 + 0.5) * inv_n;
        for gx in 0..sample_size {
            xs[index] = lerp(top_x[gx], bottom_x[gx], v);
            ys[index] = lerp(top_y[gx], bottom_y[gx], v);
            index += 1;
        }
    }
    bilinear_cells(plane, &xs[..count], &ys[..count], &mut values[..count]);
}

/// Bandwidth-reduced 1-tap nearest-pixel grid sampler: reads 1 single pixel
/// (1 cache line) per cell center instead of a 3×3 neighborhood (9 taps across
/// 3 rows). Used as the fast first attempt in direct corner relock before
/// falling back to [`sample_full_grid_mean3x3_at`] on any decode/validation
/// miss.
pub(crate) fn sample_full_grid_nearest_at(
    plane: StridedLuma<'_>,
    corners: [PointF; 4],
    sample_size: usize,
    placement: CellPlacement,
    values: &mut [u8; MAX_GRID_CELLS],
) -> EidosResult<usize> {
    let count = sample_size * sample_size;
    if sample_size == 0 || count > MAX_GRID_CELLS {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "decode grid must be between 1x1 and 9x9 cells",
        });
    }
    if let Some(weights) = placement_weights(placement, corners) {
        return Ok(sample_perspective_nearest(
            plane,
            corners,
            sample_size,
            weights,
            values,
        ));
    }
    if corners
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
        if plane.box_f32_is_interior_1tap(x0, y0, x1, y1) {
            plane.sample_grid_nearest_interior_corners_q16(
                corners,
                sample_size,
                &mut values[..count],
            );
            return Ok(count);
        }
    }
    Ok(sample_bilinear_nearest_fallback(
        plane,
        corners,
        sample_size,
        values,
    ))
}

#[cold]
#[inline(never)]
fn sample_bilinear_nearest_fallback(
    plane: StridedLuma<'_>,
    corners: [PointF; 4],
    sample_size: usize,
    values: &mut [u8; MAX_GRID_CELLS],
) -> usize {
    let count = sample_size * sample_size;
    let (p00, p10, p11, p01) = (corners[0], corners[1], corners[2], corners[3]);
    let inv_s = 1.0 / sample_size as f32;
    let mut top_x = [0.0f32; 9];
    let mut top_y = [0.0f32; 9];
    let mut bottom_x = [0.0f32; 9];
    let mut bottom_y = [0.0f32; 9];
    for gx in 0..sample_size {
        let u = (gx as f32 + 0.5) * inv_s;
        top_x[gx] = lerp(p00.x, p10.x, u);
        top_y[gx] = lerp(p00.y, p10.y, u);
        bottom_x[gx] = lerp(p01.x, p11.x, u);
        bottom_y[gx] = lerp(p01.y, p11.y, u);
    }
    let mut index = 0usize;
    for gy in 0..sample_size {
        let v = (gy as f32 + 0.5) * inv_s;
        for gx in 0..sample_size {
            let x = lerp(top_x[gx], bottom_x[gx], v);
            let y = lerp(top_y[gx], bottom_y[gx], v);
            values[index] = plane.sample_nearest_u8(x, y);
            index += 1;
        }
    }
    count
}

#[cold]
#[inline(never)]
fn sample_perspective_nearest(
    plane: StridedLuma<'_>,
    corners: [PointF; 4],
    sample_size: usize,
    weights: [f32; 3],
    values: &mut [u8; MAX_GRID_CELLS],
) -> usize {
    let count = sample_size * sample_size;
    let mut xs = [0.0f32; MAX_GRID_CELLS];
    let mut ys = [0.0f32; MAX_GRID_CELLS];
    perspective_cell_centres(corners, sample_size, weights, &mut xs, &mut ys);
    for i in 0..count {
        values[i] = plane.sample_nearest_u8(xs[i], ys[i]);
    }
    count
}

/// Each cell's bilinear luma at its centre, rounded: `values[i]` from
/// `(xs[i], ys[i])`; NEON lanes where they run, the scalar sample
/// elsewhere, bit for bit the same.
fn bilinear_cells(plane: StridedLuma<'_>, xs: &[f32], ys: &[f32], values: &mut [u8]) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if plane.is_plane_1bpp() && super::grid_neon::bilinear_cells(plane, xs, ys, values) {
        return;
    }
    bilinear_cells_scalar(plane, xs, ys, values);
}

/// [`bilinear_cells`] in scalar code.
fn bilinear_cells_scalar(plane: StridedLuma<'_>, xs: &[f32], ys: &[f32], values: &mut [u8]) {
    for ((value, &x), &y) in values.iter_mut().zip(xs).zip(ys) {
        // `round()` of a sample in `[0, 255]`, without the library call.
        let sample = plane.bilinear(x, y);
        let whole = sample as u8;
        *value = whole + u8::from(sample - f32::from(whole) >= 0.5);
    }
}

#[inline(always)]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    #[cfg(all(feature = "std", any(target_arch = "x86_64", target_arch = "aarch64")))]
    {
        a.mul_add(1.0 - t, b * t)
    }
    #[cfg(not(all(feature = "std", any(target_arch = "x86_64", target_arch = "aarch64"))))]
    {
        a * (1.0 - t) + b * t
    }
}

/// Marks in `unknown` the grid cells whose centre falls outside the
/// `width` x `height` frame, placed as [`sample_full_grid_mean3x3_at`]
/// places them, and returns how many. Such cells have no pixels to read;
/// they are unknown rather than bright or dark.
pub(crate) fn off_frame_cells(
    corners: [PointF; 4],
    sample_size: usize,
    placement: CellPlacement,
    (width, height): (u32, u32),
    unknown: &mut [bool; MAX_GRID_CELLS],
) -> usize {
    if let Some(weights) = placement_weights(placement, corners) {
        let mut xs = [0.0f32; MAX_GRID_CELLS];
        let mut ys = [0.0f32; MAX_GRID_CELLS];
        perspective_cell_centres(corners, sample_size, weights, &mut xs, &mut ys);
        let mut count = 0usize;
        for index in 0..sample_size * sample_size {
            let (sx, sy) = (xs[index].round(), ys[index].round());
            let off = !(sx >= 0.0 && sy >= 0.0 && sx < width as f32 && sy < height as f32);
            unknown[index] = off;
            count += usize::from(off);
        }
        return count;
    }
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

/// Border-ring cells of an `n x n` grid ([`is_border_cell`]) and how many
/// of them are brighter than `dark_level`, as `(cells, bright)`: the ring's
/// rows are read whole and the other rows by their two ends, so no cell is
/// tested for membership. `grid` holds at least `n * n` values.
#[inline]
pub(crate) fn border_bright_count(
    grid: &[u8],
    sample_size: usize,
    border_bits: usize,
    dark_level: u8,
) -> (u32, u32) {
    let n = sample_size;
    let band = border_bits.min(n);
    let Some(grid) = grid.get(..n * n) else {
        return (0, 0);
    };
    let mut bright = 0u32;
    let mut add = |cells: &[u8]| {
        for &value in cells {
            bright += u32::from(value > dark_level);
        }
    };
    if band * 2 >= n {
        // Every cell is on the ring.
        add(grid);
        return ((n * n) as u32, bright);
    }
    add(&grid[..band * n]);
    add(&grid[(n - band) * n..]);
    let middle = &grid[band * n..(n - band) * n];
    if band == 1 {
        // The usual one-cell border: each middle row's first and last cell.
        for row in middle.chunks_exact(n) {
            bright += u32::from(row[0] > dark_level) + u32::from(row[n - 1] > dark_level);
        }
    } else {
        for row in middle.chunks_exact(n) {
            add(&row[..band]);
            add(&row[n - band..]);
        }
    }
    ((n * n - (n - 2 * band) * (n - 2 * band)) as u32, bright)
}

/// Single-pass branch-free `(border_min, border_max, pay_min, pay_max)` over
/// an `n x n` sampled grid with `border_bits` border ring, avoiding per-cell
/// ring membership tests so flat patches, hollow frames, and bright-bordered
/// dark clutter can reject before running Otsu.
#[inline]
pub(crate) fn grid_border_payload_extrema(
    grid: &[u8],
    sample_size: usize,
    border_bits: usize,
) -> (u8, u8, u8, u8) {
    let n = sample_size;
    let band = border_bits.min(n);
    let Some(grid) = grid.get(..n * n) else {
        return (u8::MAX, 0, u8::MAX, 0);
    };
    let (mut bmin, mut bmax) = (u8::MAX, 0u8);
    let (mut pmin, mut pmax) = (u8::MAX, 0u8);
    if band * 2 >= n {
        for &v in grid {
            bmin = bmin.min(v);
            bmax = bmax.max(v);
        }
        return (bmin, bmax, pmin, pmax);
    }
    for &v in &grid[..band * n] {
        bmin = bmin.min(v);
        bmax = bmax.max(v);
    }
    for &v in &grid[(n - band) * n..] {
        bmin = bmin.min(v);
        bmax = bmax.max(v);
    }
    let mid_end = (n - band) * n;
    let mut row_off = band * n;
    while row_off < mid_end {
        let row = &grid[row_off..row_off + n];
        for &v in &row[..band] {
            bmin = bmin.min(v);
            bmax = bmax.max(v);
        }
        for &v in &row[band..n - band] {
            pmin = pmin.min(v);
            pmax = pmax.max(v);
        }
        for &v in &row[n - band..] {
            bmin = bmin.min(v);
            bmax = bmax.max(v);
        }
        row_off += n;
    }
    (bmin, bmax, pmin, pmax)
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
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        super::grid_neon::otsu_dark_level(values)
    }
    #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
    {
        otsu_dark_level_scalar(values)
    }
}

/// [`otsu_dark_level`] in scalar code, one split at a time.
///
/// Integer arithmetic only, no division: maximizing `w_d * w_b * (S_d / w_d - (S - S_d) / w_b)^2` is
/// algebraically identical to maximizing `(S_d * N - S * w_d)^2 / (w_d * (N - w_d))`.
/// For `N <= 81`, `num <= 6.83e11`, `denom <= 1640`, and
/// `num * best_denom <= 1.12e15 << u64::MAX`.
#[cfg_attr(all(feature = "neon", target_arch = "aarch64"), allow(dead_code))]
pub(crate) fn otsu_dark_level_scalar(values: &[u8]) -> Option<u8> {
    let count = values.len();
    if count > MAX_GRID_CELLS {
        return None;
    }
    const WORD_BITS: usize = usize::BITS as usize;
    const WORD_SHIFT: u32 = WORD_BITS.trailing_zeros();
    const WORD_MASK: u8 = (WORD_BITS - 1) as u8;
    let mut present = [0usize; 256 / WORD_BITS];
    let mut counts = [0u8; 256];
    let mut sum_all = 0u32;
    for &value in values {
        present[usize::from(value >> WORD_SHIFT)] |= 1usize << (value & WORD_MASK);
        counts[usize::from(value)] += 1;
        sum_all += u32::from(value);
    }
    let total = count as u32;
    let mut sum_dark = 0u32;
    let mut split = 0u32;
    let mut best_level = None;
    let mut best_num = 0u64;
    let mut best_denom = 1u64;
    let mut has_prev = false;
    let mut prev_val = 0u8;
    for (word_index, mut word) in present.into_iter().enumerate() {
        let base = word_index * WORD_BITS;
        while word != 0 {
            let value = (base + word.trailing_zeros() as usize) as u8;
            word &= word - 1;
            if has_prev {
                // Values are visited in strictly ascending order, so the dark
                // class mean never exceeds the overall mean:
                // `sum_all * split >= sum_dark * total`.
                let diff = sum_all * split - sum_dark * total;
                let num = u64::from(diff) * u64::from(diff);
                let denom = u64::from(split * (total - split));
                if num * best_denom > best_num * denom {
                    best_num = num;
                    best_denom = denom;
                    best_level = Some(prev_val);
                }
            }
            let n = u32::from(counts[usize::from(value)]);
            split += n;
            sum_dark += u32::from(value) * n;
            prev_val = value;
            has_prev = true;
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
    if byte_count == 0
        || marker_size == 0
        || sample_size == 0
        || border_bits.saturating_add(marker_size) > sample_size
    {
        return 0;
    }
    let start_row = border_bits.saturating_mul(sample_size);
    let end_row = border_bits
        .saturating_add(marker_size)
        .saturating_mul(sample_size);
    let Some(rows_slice) = values.get(start_row..end_row) else {
        return 0;
    };
    let mut key = 0u64;
    let mut bit = 1u64 << (byte_count * 8 - 1);
    let mut row_off = 0usize;
    while row_off < rows_slice.len() {
        if let Some(payload_row) =
            rows_slice.get(row_off + border_bits..row_off + border_bits + marker_size)
        {
            for &v in payload_row {
                if i16::from(v) > dark_level {
                    key |= bit;
                }
                bit >>= 1;
            }
        }
        row_off += sample_size;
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
    use eidos_core::FrameLease;

    /// The sorted-sweep Otsu the counting form replaces, by exact integer
    /// cross-multiplication.
    fn otsu_by_sorting(values: &[u8]) -> Option<u8> {
        let mut sorted = values.to_vec();
        sorted.sort_unstable();
        let count = sorted.len();
        let sum_all: u32 = sorted.iter().map(|value| u32::from(*value)).sum();
        let total = count as u32;
        let mut sum_dark = 0u32;
        let mut best_level = None;
        let mut best_num = 0u64;
        let mut best_denom = 1u64;
        for split in 1..count {
            sum_dark += u32::from(sorted[split - 1]);
            if sorted[split] == sorted[split - 1] {
                continue;
            }
            let diff = (sum_dark * total).abs_diff(sum_all * split as u32);
            let num = u64::from(diff) * u64::from(diff);
            let denom = u64::from(split as u32 * (total - split as u32));
            if num * best_denom > best_num * denom {
                best_num = num;
                best_denom = denom;
                best_level = Some(sorted[split - 1]);
            }
        }
        best_level
    }

    /// The ring count reads the same cells as testing every cell with
    /// [`is_border_cell`], for every grid and border width.
    #[test]
    fn border_ring_count_matches_the_per_cell_test() {
        let mut state = 0x2545_f491_4f6c_dd1du64;
        for n in 0..=9usize {
            for border in 0..=5usize {
                for _ in 0..40 {
                    let grid: Vec<u8> = (0..n * n)
                        .map(|_| {
                            state ^= state << 13;
                            state ^= state >> 7;
                            state ^= state << 17;
                            state as u8
                        })
                        .collect();
                    let level = grid.first().copied().unwrap_or(0);
                    let (mut cells, mut bright) = (0u32, 0u32);
                    for gy in 0..n {
                        for gx in 0..n {
                            if is_border_cell(gx, gy, n, border) {
                                cells += 1;
                                bright += u32::from(grid[gy * n + gx] > level);
                            }
                        }
                    }
                    assert_eq!(
                        border_bright_count(&grid, n, border, level),
                        (cells, bright),
                        "n {n} border {border}"
                    );
                }
            }
        }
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
        assert_eq!(otsu_dark_level(&[3, 9]), Some(3));
    }

    /// The dispatched Otsu level (NEON lanes on AArch64) is the scalar
    /// sweep's on every grid, ties and near-ties of the split variance
    /// included.
    #[test]
    fn dispatched_otsu_matches_the_scalar_sweep() {
        let mut state = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        for trial in 0..200_000 {
            let len = [64usize, 81, 49, 36, 1, 2, 3, 5, 16, 63][trial % 10];
            let spread = [255u64, 4, 40, 2, 1, 128][trial % 6];
            let base = (next() % 256) as u8;
            let mut values: Vec<u8> = (0..len)
                .map(|_| base.saturating_add((next() % (spread + 1)) as u8))
                .collect();
            if trial % 7 == 0 {
                // Two-level grids: exact ties between splits are common.
                let (a, b) = ((next() % 256) as u8, (next() % 256) as u8);
                for v in &mut values {
                    *v = if next() & 1 == 0 { a } else { b };
                }
            }
            assert_eq!(
                otsu_dark_level(&values),
                otsu_dark_level_scalar(&values),
                "{values:?}"
            );
        }
    }

    /// The NEON cell centres and bilinear cell reads are the scalar ones
    /// bit for bit, over random quads on a random plane (edges and clamped
    /// positions included).
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    #[test]
    fn neon_cells_match_the_scalar_cells() {
        let mut state = 0x2545_f491_4f6c_dd1du64;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let (w, h) = (97usize, 61usize);
        let data: Vec<u8> = (0..w * h).map(|_| next() as u8).collect();
        let plane = StridedLuma::new(&data, w, w, h).expect("plane");
        let mut unit = move || (next() % 1_000_000) as f32 / 1_000_000.0;
        for trial in 0..20_000 {
            let n = [8usize, 6, 9, 3, 1][trial % 5];
            let corners = [(); 4].map(|_| PointF {
                x: unit() * 120.0 - 10.0,
                y: unit() * 80.0 - 10.0,
            });
            let weights = [
                unit() * 3.0 + 0.05,
                unit() * 3.0 + 0.05,
                unit() * 3.0 + 0.05,
            ];
            let (mut xa, mut ya) = ([0.0f32; MAX_GRID_CELLS], [0.0f32; MAX_GRID_CELLS]);
            let (mut xb, mut yb) = ([0.0f32; MAX_GRID_CELLS], [0.0f32; MAX_GRID_CELLS]);
            super::super::grid_neon::perspective_cell_centres(
                corners, n, weights, &mut xa, &mut ya,
            );
            perspective_cell_centres_scalar(corners, n, weights, &mut xb, &mut yb);
            for i in 0..n * n {
                assert_eq!(
                    xa[i].to_bits(),
                    xb[i].to_bits(),
                    "x {i} {corners:?} {weights:?}"
                );
                assert_eq!(
                    ya[i].to_bits(),
                    yb[i].to_bits(),
                    "y {i} {corners:?} {weights:?}"
                );
            }
            let mut fast = [0u8; MAX_GRID_CELLS];
            assert!(super::super::grid_neon::bilinear_cells(
                plane,
                &xa[..n * n],
                &ya[..n * n],
                &mut fast[..n * n]
            ));
            let mut slow = [0u8; MAX_GRID_CELLS];
            bilinear_cells_scalar(plane, &xa[..n * n], &ya[..n * n], &mut slow[..n * n]);
            assert_eq!(fast, slow, "{corners:?} {weights:?}");
        }
    }

    /// What a 32-bit target reads differs from a 64-bit one's by at most this:
    /// a perspective cell's centre by 0.001 px, and a point-sampled cell by
    /// two grey levels, over tag-shaped quads on a plane of noise (the worst
    /// plane there is: each grey level of a smooth one is nearer).
    #[test]
    fn the_32_bit_cells_stay_near_the_64_bit_ones() {
        const CENTRE_PX: f32 = 0.001;
        const GREY: u8 = 2;
        let mut state = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let (w, h) = (1280usize, 800usize);
        let data: Vec<u8> = (0..w * h).map(|_| next() as u8).collect();
        let plane = StridedLuma::new(&data, w, w, h).expect("plane");
        let mut unit = move || (next() % 1_000_000) as f32 / 1_000_000.0;
        let (mut centre, mut grey, mut seen) = (0.0f32, 0u8, (0u32, 0u32));
        for trial in 0..20_000 {
            let n = [8usize, 6, 9, 7][trial % 4];
            // A square seen at any turn, up to 400 px a side, leaning so
            // that its sides differ by up to 40%.
            let side = 12.0 + unit() * if trial % 2 == 0 { 24.0 } else { 388.0 };
            let (x, y) = (300.0 + unit() * 680.0, 300.0 + unit() * 200.0);
            let turn = unit() * core::f32::consts::TAU;
            let corners: [PointF; 4] = core::array::from_fn(|k| {
                let a = turn + (k as f32) * core::f32::consts::FRAC_PI_2;
                let r = side * 0.5 * (1.0 + 0.4 * (unit() - 0.5));
                PointF {
                    x: x + a.cos() * r,
                    y: y + a.sin() * r,
                }
            });
            if let Some(weights) = placement_weights(CellPlacement::Perspective, corners) {
                seen.0 += 1;
                let (mut xa, mut ya) = ([0.0f32; MAX_GRID_CELLS], [0.0f32; MAX_GRID_CELLS]);
                let (mut xb, mut yb) = (xa, ya);
                perspective_cell_centres_scalar(corners, n, weights, &mut xa, &mut ya);
                perspective_cell_centres_by_row(corners, n, weights, &mut xb, &mut yb);
                for i in 0..n * n {
                    centre = centre.max((xa[i] - xb[i]).abs()).max((ya[i] - yb[i]).abs());
                }
            }
            let bounds = corners.iter().fold(
                (f32::MAX, f32::MAX, f32::MIN, f32::MIN),
                |(x0, y0, x1, y1), c| (x0.min(c.x), y0.min(c.y), x1.max(c.x), y1.max(c.y)),
            );
            if plane.box_f32_is_interior_bilinear(bounds.0, bounds.1, bounds.2, bounds.3) {
                seen.1 += 1;
                let (mut main, mut q16) = ([0u8; MAX_GRID_CELLS], [0u8; MAX_GRID_CELLS]);
                sample_bilinear_points(plane, corners, n, &mut main);
                plane.sample_grid_bilinear_interior_corners_q16(corners, n, &mut q16[..n * n]);
                for (&a, &b) in main[..n * n].iter().zip(&q16) {
                    grey = grey.max(a.abs_diff(b));
                }
            }
        }
        assert!(seen.0 > 10_000 && seen.1 > 10_000, "{seen:?} quads read");
        assert!(centre <= CENTRE_PX, "centres {centre} px apart");
        assert!(grey <= GREY, "cells {grey} grey levels apart");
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
        let guard = StridedLumaGuard::from_frame((&frame).into())
            .expect("plane")
            .expect("luma");
        let plane = guard.as_strided();
        let (lo, hi) = (origin as f32 - 0.5, (origin + cell * cells) as f32 - 0.5);
        let corners = [
            PointF { x: lo, y: lo },
            PointF { x: hi, y: lo },
            PointF { x: hi, y: hi },
            PointF { x: lo, y: hi },
        ];
        let mut point = [0u8; MAX_GRID_CELLS];
        let count =
            sample_full_grid_point_at(plane, corners, cells, CellPlacement::Bilinear, &mut point)
                .expect("point");
        let mut mean = [0u8; MAX_GRID_CELLS];
        sample_full_grid_mean3x3_at(
            &GridSource::Plane(guard),
            corners,
            cells,
            CellPlacement::Bilinear,
            &mut mean,
        )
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

    /// A unit square seen at a steep angle (`x / (1 + 2 y)` foreshortening,
    /// far side a third as wide), `scale` px on the near side.
    fn steep_view(scale: f32) -> impl Fn(f32, f32) -> PointF {
        move |u: f32, v: f32| {
            let w = 1.0 + 2.0 * v;
            PointF {
                x: 10.0 + scale * 0.5 + scale * (u - 0.5) / w,
                y: 10.0 + scale * v / w,
            }
        }
    }

    /// A steep view's cells sit where the plane projection puts them; a
    /// parallelogram's (no perspective) where the bilinear blend does, and a
    /// quad without a projection has no perspective placement.
    #[test]
    fn perspective_cells_follow_the_view_and_parallelograms_stay_bilinear() {
        let project = steep_view(100.0);
        let corners = [
            project(0.0, 0.0),
            project(1.0, 0.0),
            project(1.0, 1.0),
            project(0.0, 1.0),
        ];
        let weights = projective_weights(corners).expect("a convex quad has a projection");
        let (mut xs, mut ys) = ([0.0f32; MAX_GRID_CELLS], [0.0f32; MAX_GRID_CELLS]);
        perspective_cell_centres(corners, 8, weights, &mut xs, &mut ys);
        let (mut worst, mut worst_bilinear) = (0.0f32, 0.0f32);
        for gy in 0..8 {
            for gx in 0..8 {
                let (u, v) = ((gx as f32 + 0.5) / 8.0, (gy as f32 + 0.5) / 8.0);
                let want = project(u, v);
                let k = gy * 8 + gx;
                worst = worst.max((xs[k] - want.x).hypot(ys[k] - want.y));
                let blend = |a: f32, b: f32, c: f32, d: f32| {
                    (1.0 - u) * (1.0 - v) * a + u * (1.0 - v) * b + u * v * c + (1.0 - u) * v * d
                };
                let bx = blend(corners[0].x, corners[1].x, corners[2].x, corners[3].x);
                let by = blend(corners[0].y, corners[1].y, corners[2].y, corners[3].y);
                worst_bilinear = worst_bilinear.max((bx - want.x).hypot(by - want.y));
            }
        }
        // The bilinear blend is about 9 px off; the shrink leaves about 1 %.
        assert!(worst_bilinear > 5.0, "bilinear {worst_bilinear} px");
        assert!(worst < 0.2, "worst cell {worst} px off the projection");

        let parallelogram = [
            PointF { x: 10.0, y: 10.0 },
            PointF { x: 50.0, y: 14.0 },
            PointF { x: 56.0, y: 54.0 },
            PointF { x: 16.0, y: 50.0 },
        ];
        let weights = projective_weights(parallelogram).expect("projection");
        for w in weights {
            assert!((w - 1.0).abs() < 1e-5, "{weights:?}");
        }
        perspective_cell_centres(parallelogram, 4, weights, &mut xs, &mut ys);
        let (u, v) = (0.375f32, 0.625f32);
        let k = 2 * 4 + 1;
        assert!(
            (xs[k] - (10.0 + 40.0 * u + 6.0 * v)).abs() < 1e-4,
            "{}",
            xs[k]
        );
        assert!(
            (ys[k] - (10.0 + 4.0 * u + 40.0 * v)).abs() < 1e-4,
            "{}",
            ys[k]
        );

        let p = PointF { x: 0.0, y: 0.0 };
        assert_eq!(projective_weights([p, p, p, p]), None, "degenerate");
        let dart = [
            PointF { x: 0.0, y: 0.0 },
            PointF { x: 40.0, y: 0.0 },
            PointF { x: 10.0, y: 10.0 },
            PointF { x: 0.0, y: 40.0 },
        ];
        assert_eq!(projective_weights(dart), None, "not convex");
        assert_eq!(placement_weights(CellPlacement::Bilinear, corners), None);
    }

    /// A 36h11 tag (one-cell black border) rendered through [`steep_view`],
    /// 4x4 supersampled on a 200 background, and its integer corners.
    fn steep_tag_frame(id: usize) -> (FrameLease, ArucoQuad, [u8; 7]) {
        steep_tag_frame_of(crate::ArucoDictionaryKind::AprilTag36h11, id)
    }

    /// [`steep_tag_frame`] for a 6x6 tag of `kind`.
    fn steep_tag_frame_of(
        kind: crate::ArucoDictionaryKind,
        id: usize,
    ) -> (FrameLease, ArucoQuad, [u8; 7]) {
        use eidos_test_fixtures::{FixturePattern, FixtureSize, FrameFixture};
        let scale = 100.0f32;
        let project = steep_view(scale);
        let dict = crate::dictionary(kind);
        let bytes = dict.marker_iter().nth(id).expect("marker").rotations[0];
        let cell = |u: f32, v: f32| -> u32 {
            if !(0.0..1.0).contains(&u) || !(0.0..1.0).contains(&v) {
                return 200;
            }
            let (gx, gy) = ((u * 8.0) as usize, (v * 8.0) as usize);
            if gx == 0 || gy == 0 || gx == 7 || gy == 7 {
                30
            } else if crate::marker_bit(bytes, (gy - 1) * 6 + (gx - 1)) {
                230
            } else {
                30
            }
        };
        let mut frame = FrameFixture::new(FixtureSize {
            width: 128,
            height: 64,
        })
        .pattern(FixturePattern::Solid(200))
        .build()
        .expect("frame");
        frame
            .visible_rows_mut(0)
            .expect("rows")
            .for_each_row_mut(|y, mut row| {
                for (x, value) in row.data().iter_mut().enumerate() {
                    let mut sum = 0u32;
                    for s in 0..16 {
                        let px = x as f32 - 0.375 + 0.25 * (s % 4) as f32;
                        let py = y as f32 - 0.375 + 0.25 * (s / 4) as f32;
                        // Inverse of `steep_view`: v from y, then u from x.
                        let dy = (py - 10.0) / scale;
                        let v = dy / (1.0 - 2.0 * dy);
                        let u = 0.5 + (px - 10.0 - scale * 0.5) * (1.0 + 2.0 * v) / scale;
                        sum += cell(u, v);
                    }
                    *value = ((sum + 8) / 16) as u8;
                }
            });
        let quad = ArucoQuad {
            corners: [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].map(|(u, v)| {
                let p = project(u, v);
                crate::PointI {
                    x: p.x.round() as i32,
                    y: p.y.round() as i32,
                }
            }),
        };
        (frame, quad, bytes)
    }

    /// The steep tag's payload: the bilinear grid misreads it past what the
    /// 36h11 code corrects, the perspective grid reads it whole, and the
    /// decoder (bilinear first, perspective on a near miss) finds the tag.
    #[test]
    fn a_steep_tag_decodes_on_the_perspective_retry() {
        let id = 31;
        let (frame, quad, bytes) = steep_tag_frame(id);
        let source = GridSource::Plane(
            StridedLumaGuard::from_frame((&frame).into())
                .expect("plane")
                .expect("luma"),
        );
        let corners = quad_corners_f32(&quad);
        let misread = |placement| {
            let mut values = [0u8; MAX_GRID_CELLS];
            sample_full_grid_mean3x3_at(&source, corners, 8, placement, &mut values)
                .expect("sample");
            let mut wrong = 0;
            for gy in 1..7 {
                for gx in 1..7 {
                    let bright = values[gy * 8 + gx] > 130;
                    wrong +=
                        usize::from(bright != crate::marker_bit(bytes, (gy - 1) * 6 + (gx - 1)));
                }
            }
            wrong
        };
        let dict = crate::dictionary(crate::ArucoDictionaryKind::AprilTag36h11);
        let (bilinear, perspective) = (
            misread(CellPlacement::Bilinear),
            misread(CellPlacement::Perspective),
        );
        assert!(
            bilinear > usize::from(dict.max_correction_bits),
            "bilinear misreads {bilinear} bits"
        );
        assert_eq!(perspective, 0, "perspective misreads {perspective} bits");

        let mut decoder = crate::QuadDetectionDecoder::new(dict, dict.max_correction_bits);
        let quads = crate::ArucoQuads { items: vec![quad] };
        let detections = decoder
            .apply(crate::DecodeQuadsArgs {
                frame: (&frame).into(),
                quads: &quads,
            })
            .expect("decode");
        let ids: Vec<u32> = detections.items.iter().map(|d| d.id).collect();
        assert_eq!(ids, [id as u32]);

        // The validator re-reads the grid the same way: bilinear first, then
        // perspective, so it keeps the tag.
        let detections = detections.clone();
        let mut validator =
            crate::MarkerValidator::new(dict, crate::MarkerValidationConfig::DEFAULT);
        let mut out = crate::ValidatedDetections::default();
        validator
            .apply_into(
                crate::MarkerValidateArgs {
                    frame: (&frame).into(),
                    detections: &detections,
                },
                &mut out,
            )
            .expect("validate");
        assert_eq!(out.kept.items, detections.items, "{:?}", out.rejected);
    }

    /// Nearest code (id, corrections) of the payload of `values` (an 8x8
    /// grid) read at its Otsu level, over every code and rotation of `dict`.
    fn nearest_code(dict: &crate::ArucoDictionary, values: &[u8]) -> (u32, u32) {
        let level = i16::from(otsu_dark_level(values).expect("split"));
        let key = payload_key_above(values, 8, 1, 6, level);
        let mut best = (u32::MAX, u32::MAX);
        for marker in dict.marker_iter() {
            for bytes in marker.rotations {
                let code = bytes
                    .iter()
                    .take(5)
                    .fold(0u64, |key, byte| (key << 8) | u64::from(*byte));
                let d = (code ^ key).count_ones();
                if d < best.1 {
                    best = (marker.id, d);
                }
            }
        }
        best
    }

    /// A steep 36h12 tag whose bilinear grid lands nearest another code,
    /// within the decoder's corrections: the decoder reads the quad again
    /// with perspective cells, and reports the tag, not the bilinear code.
    #[test]
    fn a_steep_misread_is_replaced_by_the_perspective_reading() {
        let kind = crate::ArucoDictionaryKind::ArucoMip36h12;
        let dict = crate::dictionary(kind);
        let id = 0;
        let (frame, quad, _) = steep_tag_frame_of(kind, id);
        let source = GridSource::Plane(
            StridedLumaGuard::from_frame((&frame).into())
                .expect("plane")
                .expect("luma"),
        );
        let read = |placement| {
            let mut values = [0u8; MAX_GRID_CELLS];
            sample_full_grid_mean3x3_at(
                &source,
                quad_corners_f32(&quad),
                8,
                placement,
                &mut values,
            )
            .expect("sample");
            nearest_code(dict, &values[..64])
        };
        let (bilinear_id, bilinear_bits) = read(CellPlacement::Bilinear);
        assert_ne!(bilinear_id, id as u32, "the bilinear grid reads the tag");
        assert!(
            bilinear_bits <= u32::from(dict.max_correction_bits),
            "the bilinear code {bilinear_id} is {bilinear_bits} bits off"
        );
        assert_eq!(read(CellPlacement::Perspective), (id as u32, 0));

        // As the tracked detector decodes: validation is a later stage.
        let policy = crate::QuadDecodePolicy {
            validation: None,
            ..crate::QuadDecodePolicy::default()
        };
        let mut decoder =
            crate::QuadDetectionDecoder::new_with_policy(dict, dict.max_correction_bits, policy);
        let quads = crate::ArucoQuads { items: vec![quad] };
        let detections = decoder
            .apply(crate::DecodeQuadsArgs {
                frame: (&frame).into(),
                quads: &quads,
            })
            .expect("decode");
        let found: Vec<(u32, u8)> = detections
            .items
            .iter()
            .map(|d| (d.id, d.hamming_distance))
            .collect();
        assert_eq!(found, [(id as u32, 0)]);
    }
}
