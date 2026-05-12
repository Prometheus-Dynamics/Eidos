pub(crate) use super::*;
pub(crate) fn blur_rows(
    config: BlurConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    vertical_sums: &mut Vec<u32>,
    horizontal_sums: &mut Vec<u32>,
) -> EidosResult<()> {
    if config.radius == 1 && config.border == BorderMode::Clamp {
        return blur_rows_3x3_clamp(src, dst, vertical_sums, horizontal_sums);
    }
    let radius = config.radius as i32;
    let width = src.width();
    let height = src.len();
    let diameter = config.radius.saturating_mul(2).saturating_add(1);
    let area = diameter.saturating_mul(diameter).max(1);
    let ring_rows = diameter as usize;
    vertical_sums.resize(width, 0);
    horizontal_sums.resize(width.saturating_mul(ring_rows), 0);
    vertical_sums.fill(0);
    for yy in -radius..=radius {
        add_horizontal_sum_row(
            config.border,
            src,
            width,
            height,
            yy,
            radius,
            diameter,
            ring_rows,
            horizontal_sums,
            vertical_sums,
        )?;
    }
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            *dst = ((vertical_sums[x] + area / 2) / area).min(255) as u8;
        }
        if y + 1 < height {
            if let Err(err) = subtract_horizontal_sum_row(
                width,
                y as i32 - radius,
                radius,
                ring_rows,
                horizontal_sums,
                vertical_sums,
            )
            .and_then(|()| {
                add_horizontal_sum_row(
                    config.border,
                    src,
                    width,
                    height,
                    y as i32 + radius + 1,
                    radius,
                    diameter,
                    ring_rows,
                    horizontal_sums,
                    vertical_sums,
                )
            }) {
                result = Err(err);
            }
        }
    });
    result
}

pub(crate) fn blur_rows_3x3_clamp(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    vertical_sums: &mut Vec<u32>,
    horizontal_sums: &mut Vec<u32>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    if width == 0 || height == 0 {
        return Ok(());
    }
    vertical_sums.resize(width, 0);
    horizontal_sums.resize(width.saturating_mul(3), 0);
    vertical_sums.fill(0);

    for logical_y in -1..=1 {
        let slot = horizontal_ring_slot(logical_y, 1, 3)?;
        let row_sums = scratch_row_mut(horizontal_sums, width, slot)?;
        horizontal_box_sums_3_clamp(src, width, clamp_row(logical_y, height), row_sums)?;
        for (sum, row_sum) in vertical_sums.iter_mut().zip(row_sums.iter()) {
            *sum += *row_sum;
        }
    }

    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            *dst = ((vertical_sums[x] + 4) / 9) as u8;
        }
        if y + 1 >= height {
            return;
        }

        let logical_old_y = y as i32 - 1;
        let logical_new_y = y as i32 + 2;
        let slot = match horizontal_ring_slot(logical_old_y, 1, 3) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        {
            let row_sums = match scratch_row(horizontal_sums, width, slot) {
                Ok(row) => row,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            for (sum, row_sum) in vertical_sums.iter_mut().zip(row_sums.iter()) {
                *sum -= *row_sum;
            }
        }
        {
            let row_sums = match scratch_row_mut(horizontal_sums, width, slot) {
                Ok(row) => row,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            if let Err(err) =
                horizontal_box_sums_3_clamp(src, width, clamp_row(logical_new_y, height), row_sums)
            {
                result = Err(err);
                return;
            }
            for (sum, row_sum) in vertical_sums.iter_mut().zip(row_sums.iter()) {
                *sum += *row_sum;
            }
        }
    });
    result
}

pub(crate) fn clamp_row(y: i32, height: usize) -> usize {
    y.clamp(0, height.saturating_sub(1) as i32) as usize
}

pub(crate) fn scratch_row(
    horizontal_sums: &[u32],
    width: usize,
    slot: usize,
) -> EidosResult<&[u32]> {
    let start = slot
        .checked_mul(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row offset overflowed",
        })?;
    let end = start
        .checked_add(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row end overflowed",
        })?;
    horizontal_sums
        .get(start..end)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row is outside buffer",
        })
}

pub(crate) fn scratch_row_mut(
    horizontal_sums: &mut [u32],
    width: usize,
    slot: usize,
) -> EidosResult<&mut [u32]> {
    let start = slot
        .checked_mul(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row offset overflowed",
        })?;
    let end = start
        .checked_add(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row end overflowed",
        })?;
    horizontal_sums
        .get_mut(start..end)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row is outside buffer",
        })
}

pub(crate) fn horizontal_sum_row_into(
    border: BorderMode,
    src: LumaRows<'_>,
    width: usize,
    height: usize,
    y: i32,
    radius: i32,
    diameter: u32,
    out: &mut [u32],
) -> EidosResult<()> {
    if y >= 0 && y < height as i32 {
        return horizontal_box_sums(border, src, width, height, y, radius, out);
    }
    match border {
        BorderMode::Constant(value) => {
            out.fill(u32::from(value).saturating_mul(diameter));
            Ok(())
        }
        BorderMode::Transparent => {
            out.fill(0);
            Ok(())
        }
        BorderMode::Skip => Err(EidosError::InvalidFrameDescriptor {
            reason: "sample skipped by border policy",
        }),
        BorderMode::Clamp | BorderMode::Mirror | BorderMode::Repeat | BorderMode::Reflect101 => {
            let Some((_, mapped_y)) = border_coord(border, 1, height, 0, y) else {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "source frame has no sampleable rows",
                });
            };
            horizontal_box_sums(border, src, width, height, mapped_y as i32, radius, out)
        }
    }
}

pub(crate) fn add_horizontal_sum_row(
    border: BorderMode,
    src: LumaRows<'_>,
    width: usize,
    height: usize,
    y: i32,
    radius: i32,
    diameter: u32,
    ring_rows: usize,
    horizontal_sums: &mut [u32],
    vertical_sums: &mut [u32],
) -> EidosResult<()> {
    {
        let row = horizontal_ring_row_mut(horizontal_sums, width, y, radius, ring_rows)?;
        horizontal_sum_row_into(border, src, width, height, y, radius, diameter, row)?;
    }
    let row = horizontal_ring_row(horizontal_sums, width, y, radius, ring_rows)?;
    for (sum, row_sum) in vertical_sums.iter_mut().zip(row.iter()) {
        *sum = sum.saturating_add(*row_sum);
    }
    Ok(())
}

pub(crate) fn subtract_horizontal_sum_row(
    width: usize,
    y: i32,
    radius: i32,
    ring_rows: usize,
    horizontal_sums: &mut [u32],
    vertical_sums: &mut [u32],
) -> EidosResult<()> {
    let row = horizontal_ring_row(horizontal_sums, width, y, radius, ring_rows)?;
    for (sum, row_sum) in vertical_sums.iter_mut().zip(row.iter()) {
        *sum = sum.saturating_sub(*row_sum);
    }
    Ok(())
}

pub(crate) fn horizontal_ring_row<'a>(
    horizontal_sums: &'a [u32],
    width: usize,
    y: i32,
    radius: i32,
    ring_rows: usize,
) -> EidosResult<&'a [u32]> {
    let slot = horizontal_ring_slot(y, radius, ring_rows)?;
    let start = slot
        .checked_mul(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row offset overflowed",
        })?;
    let end = start
        .checked_add(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row end overflowed",
        })?;
    horizontal_sums
        .get(start..end)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row is outside buffer",
        })
}

pub(crate) fn horizontal_ring_row_mut<'a>(
    horizontal_sums: &'a mut [u32],
    width: usize,
    y: i32,
    radius: i32,
    ring_rows: usize,
) -> EidosResult<&'a mut [u32]> {
    let slot = horizontal_ring_slot(y, radius, ring_rows)?;
    let start = slot
        .checked_mul(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row offset overflowed",
        })?;
    let end = start
        .checked_add(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row end overflowed",
        })?;
    horizontal_sums
        .get_mut(start..end)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row is outside buffer",
        })
}

pub(crate) fn horizontal_ring_slot(y: i32, radius: i32, ring_rows: usize) -> EidosResult<usize> {
    if ring_rows == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row ring is empty",
        });
    }
    Ok((y + radius).rem_euclid(ring_rows as i32) as usize)
}
