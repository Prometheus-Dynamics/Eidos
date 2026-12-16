pub(crate) use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;
pub(crate) fn reconstruct_mask_rows(
    marker: &MaskFrame,
    mask: &MaskFrame,
    dst: &mut MaskFrame,
    connectivity: crate::Connectivity,
    current: &mut Vec<u8>,
    queue: &mut Vec<u32>,
) -> EidosResult<()> {
    let marker_rows = marker.as_frame().visible_rows(0)?;
    let mask_rows = mask.as_frame().visible_rows(0)?;
    let width = marker_rows.row_bytes();
    let height = marker_rows.len();
    let pixels = width.saturating_mul(height);
    if pixels > u32::MAX as usize {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "reconstruction frontier exceeds u32 pixel index capacity",
        });
    }
    if mask_rows_equal(&marker_rows, &mask_rows, width, height)? {
        let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
        dst_rows.for_each_row_mut(|y, mut row| {
            if let Some(marker_row) = marker_rows.row(y) {
                row.data()[..width].copy_from_slice(&marker_row.data()[..width]);
            }
        });
        current.clear();
        queue.clear();
        return Ok(());
    }
    current.clear();
    current.resize(pixels, 0);
    queue.clear();
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if crate::ops::rvv::reconstruct(
        |y| marker_rows.row(y).map(|row| row.data()),
        |y| mask_rows.row(y).map(|row| row.data()),
        width,
        height,
        matches!(connectivity, crate::Connectivity::Eight),
        current,
        queue,
    )
    .is_some()
    {
        let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
        dst_rows.for_each_row_mut(|y, mut row| {
            row.data()[..width].copy_from_slice(&current[y * width..(y + 1) * width]);
        });
        return Ok(());
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if crate::ops::neon::reconstruct(
        |y| marker_rows.row(y).map(|row| row.data()),
        |y| mask_rows.row(y).map(|row| row.data()),
        width,
        height,
        matches!(connectivity, crate::Connectivity::Eight),
        current,
        queue,
    )
    .is_some()
    {
        let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
        dst_rows.for_each_row_mut(|y, mut row| {
            row.data()[..width].copy_from_slice(&current[y * width..(y + 1) * width]);
        });
        return Ok(());
    }
    for y in 0..height {
        let marker_row = marker_rows
            .row(y)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "reconstruction marker row is outside mask data",
            })?;
        let mask_row = mask_rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "reconstruction mask row is outside mask data",
        })?;
        for x in 0..width {
            if marker_row.data()[x] != 0 && mask_row.data()[x] != 0 {
                let index = y * width + x;
                current[index] = 255;
                queue.push(index as u32);
            }
        }
    }

    let mut head = 0usize;
    while head < queue.len() {
        let index = queue[head] as usize;
        head += 1;
        let x = index % width;
        let y = index / width;
        for &(dx, dy) in reconstruction_neighbors(connectivity) {
            let Some((xx, yy)) = offset_point(x, y, dx, dy, width, height) else {
                continue;
            };
            let neighbor_index = yy * width + xx;
            if current[neighbor_index] != 0 {
                continue;
            }
            let mask_row = mask_rows
                .row(yy)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "reconstruction mask row is outside mask data",
                })?;
            if mask_row.data()[xx] == 0 {
                continue;
            }
            current[neighbor_index] = 255;
            queue.push(neighbor_index as u32);
        }
    }

    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    dst_rows.for_each_row_mut(|y, mut row| {
        row.data()[..width].copy_from_slice(&current[y * width..(y + 1) * width]);
    });
    Ok(())
}

// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
fn mask_rows_equal(
    lhs_rows: &eidos_core::VisibleRows<'_>,
    rhs_rows: &eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
) -> EidosResult<bool> {
    for y in 0..height {
        let lhs_row = lhs_rows
            .row(y)
            .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                reason: "reconstruction marker row is outside mask data",
            })?;
        let rhs_row = rhs_rows
            .row(y)
            .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                reason: "reconstruction mask row is outside mask data",
            })?;
        if lhs_row.data()[..width] != rhs_row.data()[..width] {
            return Ok(false);
        }
    }
    Ok(true)
}

pub(crate) fn reconstruction_neighbors(
    connectivity: crate::Connectivity,
) -> &'static [(isize, isize)] {
    match connectivity {
        crate::Connectivity::Four => &[(0, -1), (-1, 0), (1, 0), (0, 1)],
        crate::Connectivity::Eight => &[
            (-1, -1),
            (0, -1),
            (1, -1),
            (-1, 0),
            (1, 0),
            (-1, 1),
            (0, 1),
            (1, 1),
        ],
    }
}
