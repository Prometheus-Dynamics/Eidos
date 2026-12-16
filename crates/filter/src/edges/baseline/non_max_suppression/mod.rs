pub(crate) use super::*;

mod vector;
pub(crate) use vector::non_max_suppression_rows_vector;
/// Suppresses every row on the row executor with the scalar pixel rule.
pub(crate) fn non_max_suppression_rows(
    magnitude: &crate::EdgeFrame,
    orientation: &crate::LumaFrame,
    dst: &mut crate::EdgeFrame,
    config: NonMaxSuppressionConfig,
) -> EidosResult<row_execution::RowExecutionReport> {
    let mag_rows = magnitude.as_frame().visible_rows(0)?;
    let ori_rows = orientation.as_frame().visible_rows(0)?;
    let width = mag_rows.row_bytes();
    let height = mag_rows.len();
    let threshold = config.threshold;
    row_execution::for_each_visible_row_mut(dst.as_frame_mut(), 0, |y, dst| {
        let ori = ori_rows
            .row(y)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "NMS orientation row is outside luma data",
            })?
            .data();
        if width >= 3 && height >= 3 {
            non_max_suppression_interior_row(&mag_rows, ori, width, height, threshold, y, dst)
        } else {
            for x in 0..width {
                dst[x] = non_max_suppression_pixel(&mag_rows, ori, width, height, threshold, x, y)?;
            }
            Ok(())
        }
    })
}

/// One output row of a frame at least three pixels wide and tall.
pub(crate) fn non_max_suppression_interior_row(
    mag_rows: &eidos_core::VisibleRows<'_>,
    ori: &[u8],
    width: usize,
    height: usize,
    threshold: u8,
    y: usize,
    dst: &mut [u8],
) -> EidosResult<()> {
    if y == 0 || y + 1 == height {
        for (x, dst_pixel) in dst.iter_mut().enumerate().take(width) {
            *dst_pixel = non_max_suppression_pixel(mag_rows, ori, width, height, threshold, x, y)?;
        }
        return Ok(());
    }
    let row = |yy: usize| {
        mag_rows
            .row(yy)
            .map(|row| row.data())
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "NMS magnitude row is outside edge data",
            })
    };
    let (prev, curr, next) = (row(y - 1)?, row(y)?, row(y + 1)?);

    dst[0] = non_max_suppression_pixel(mag_rows, ori, width, height, threshold, 0, y)?;
    let mut x = 1usize;
    macro_rules! suppress_one {
        ($x:expr) => {{
            let idx = $x;
            let value = curr[idx];
            if value < threshold {
                dst[idx] = 0;
            } else {
                let sector = nms_sector(ori[idx]);
                let (n0, n1) = match sector {
                    0 => (curr[idx - 1], curr[idx + 1]),
                    1 => (prev[idx + 1], next[idx - 1]),
                    2 => (prev[idx], next[idx]),
                    _ => (prev[idx - 1], next[idx + 1]),
                };
                dst[idx] = if value >= n0 && value >= n1 { value } else { 0 };
            }
        }};
    }
    while x + 7 < width - 1 {
        suppress_one!(x);
        suppress_one!(x + 1);
        suppress_one!(x + 2);
        suppress_one!(x + 3);
        suppress_one!(x + 4);
        suppress_one!(x + 5);
        suppress_one!(x + 6);
        suppress_one!(x + 7);
        x += 8;
    }
    while x < width - 1 {
        suppress_one!(x);
        x += 1;
    }
    let x = width - 1;
    dst[x] = non_max_suppression_pixel(mag_rows, ori, width, height, threshold, x, y)?;
    Ok(())
}

// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
pub(crate) fn non_max_suppression_pixel(
    mag_rows: &eidos_core::VisibleRows<'_>,
    orientation_row: &[u8],
    width: usize,
    height: usize,
    threshold: u8,
    x: usize,
    y: usize,
) -> EidosResult<u8> {
    let value = mag_rows
        .row(y)
        .ok_or_else(|| EidosError::InvalidFrameDescriptor {
            reason: "NMS magnitude row is outside edge data",
        })?
        .data()[x];
    if value < threshold {
        return Ok(0);
    }
    let ((x0, y0), (x1, y1)) = nms_neighbors(orientation_row[x], x, y, width, height);
    let n0 = mag_rows
        .row(y0)
        .map(|neighbor| neighbor.data()[x0])
        .unwrap_or(0);
    let n1 = mag_rows
        .row(y1)
        .map(|neighbor| neighbor.data()[x1])
        .unwrap_or(0);
    Ok(if value >= n0 && value >= n1 { value } else { 0 })
}

pub(crate) fn nms_neighbors(
    orientation: u8,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
) -> ((usize, usize), (usize, usize)) {
    let sector = nms_sector(orientation);
    let left = x.saturating_sub(1);
    let right = x.saturating_add(1).min(width.saturating_sub(1));
    let up = y.saturating_sub(1);
    let down = y.saturating_add(1).min(height.saturating_sub(1));
    match sector {
        0 => ((left, y), (right, y)),
        1 => ((right, up), (left, down)),
        2 => ((x, up), (x, down)),
        _ => ((left, up), (right, down)),
    }
}

#[inline]
fn nms_sector(orientation: u8) -> u8 {
    const SECTORS: [u8; 256] = build_nms_sector_table();
    SECTORS[orientation as usize]
}

const fn build_nms_sector_table() -> [u8; 256] {
    let mut sectors = [0u8; 256];
    let mut value = 0usize;
    while value < 256 {
        sectors[value] = (((value as u16 + 16) / 32) & 3) as u8;
        value += 1;
    }
    sectors
}
