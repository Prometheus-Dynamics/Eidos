pub(crate) use super::*;
pub(crate) fn reconstruct_mask_rows(
    marker: &MaskFrame,
    mask: &MaskFrame,
    dst: &mut MaskFrame,
    connectivity: crate::Connectivity,
) -> EidosResult<()> {
    let marker_rows = marker.as_frame().visible_rows(0)?;
    let mask_rows = mask.as_frame().visible_rows(0)?;
    let width = marker_rows.row_bytes();
    let height = marker_rows.len();
    let mut current = vec![0u8; width.saturating_mul(height)];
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
            current[y * width + x] = if marker_row.data()[x] != 0 && mask_row.data()[x] != 0 {
                255
            } else {
                0
            };
        }
    }

    let mut next = current.clone();
    loop {
        let mut changed = false;
        for y in 0..height {
            let mask_row = mask_rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "reconstruction mask row is outside mask data",
            })?;
            for x in 0..width {
                let index = y * width + x;
                if current[index] != 0 || mask_row.data()[x] == 0 {
                    next[index] = current[index];
                    continue;
                }
                let has_neighbor = reconstruction_neighbors(connectivity)
                    .iter()
                    .filter_map(|&(dx, dy)| offset_point(x, y, dx, dy, width, height))
                    .any(|(xx, yy)| current[yy * width + xx] != 0);
                next[index] = if has_neighbor { 255 } else { 0 };
                changed |= next[index] != current[index];
            }
        }
        if !changed {
            break;
        }
        current.copy_from_slice(&next);
    }

    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    dst_rows.for_each_row_mut(|y, mut row| {
        row.data()[..width].copy_from_slice(&current[y * width..(y + 1) * width]);
    });
    Ok(())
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
