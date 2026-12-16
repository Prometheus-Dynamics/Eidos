pub(crate) use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

mod packed;
mod vhgw;

pub(crate) use packed::*;
mod separable_bytes;
pub(crate) use separable_bytes::*;
use vhgw::*;

pub(crate) fn morphology_single(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    radius: usize,
    dilate: bool,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
    let src_rows = src.as_frame().visible_rows(0)?;
    let dst_rows = dst.as_frame().visible_rows(0)?;
    if src_rows.len() != dst_rows.len() || src_rows.row_bytes() != dst_rows.row_bytes() {
        return Err(EidosError::IncompatibleFrames {
            reason: "morphology source and destination shapes differ",
        });
    }
    drop(dst_rows);
    let height = src_rows.len();
    let width = src_rows.row_bytes();
    let row_report = eidos_frame::row_execution::for_each_visible_row_mut(
        dst.as_frame_mut(),
        0,
        |y, dst_data| {
            for (x, dst) in dst_data.iter_mut().enumerate().take(width) {
                *dst = morphology_value(&src_rows, width, height, x, y, radius, dilate)?;
            }
            Ok(())
        },
    )?;
    let mut report = eidos_frame::row_execution::ExecutionSummary::default();
    report.merge(row_report);
    Ok(report)
}

pub(crate) fn morphology_rect_van_herk_gil_werman_single(
    src: &MaskFrame,
    tmp: &mut MaskFrame,
    dst: &mut MaskFrame,
    radius: usize,
    dilate: bool,
    scratch: &mut Vec<u8>,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
    let mut report = morphology_rect_horizontal_vhgw(src, tmp, radius, dilate, scratch)?;
    report.merge(morphology_rect_vertical_vhgw(
        tmp, dst, radius, dilate, scratch,
    )?);
    Ok(report)
}

fn morphology_rect_horizontal_vhgw(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    radius: usize,
    dilate: bool,
    scratch: &mut Vec<u8>,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
    vhgw_rect_horizontal(src, dst, radius, dilate, scratch)
}

fn morphology_rect_vertical_vhgw(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    radius: usize,
    dilate: bool,
    scratch: &mut Vec<u8>,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
    vhgw_rect_vertical(src, dst, radius, dilate, scratch)
}

pub(crate) fn morphology_kernel_single(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    offsets: &[(isize, isize)],
    dilate: bool,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
    let src_rows = src.as_frame().visible_rows(0)?;
    let dst_rows = dst.as_frame().visible_rows(0)?;
    if src_rows.len() != dst_rows.len() || src_rows.row_bytes() != dst_rows.row_bytes() {
        return Err(EidosError::IncompatibleFrames {
            reason: "morphology source and destination shapes differ",
        });
    }
    drop(dst_rows);
    let height = src_rows.len();
    let width = src_rows.row_bytes();
    let row_report = eidos_frame::row_execution::for_each_visible_row_mut(
        dst.as_frame_mut(),
        0,
        |y, dst_row| {
            for (x, dst) in dst_row.iter_mut().enumerate().take(width) {
                *dst = morphology_kernel_value(&src_rows, width, height, x, y, offsets, dilate)?;
            }
            Ok(())
        },
    )?;
    let mut report = eidos_frame::row_execution::ExecutionSummary::default();
    report.merge(row_report);
    Ok(report)
}

pub(crate) fn morphology_kernel_value(
    rows: &eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    offsets: &[(isize, isize)],
    dilate: bool,
) -> EidosResult<u8> {
    if dilate {
        for &(dx, dy) in offsets {
            let Some((xx, yy)) = offset_point(x, y, dx, dy, width, height) else {
                continue;
            };
            let row = rows.row(yy).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "morphology row is outside frame data",
            })?;
            if row.data()[xx] != 0 {
                return Ok(255);
            }
        }
        Ok(0)
    } else {
        for &(dx, dy) in offsets {
            let Some((xx, yy)) = offset_point(x, y, dx, dy, width, height) else {
                return Ok(0);
            };
            let row = rows.row(yy).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "morphology row is outside frame data",
            })?;
            if row.data()[xx] == 0 {
                return Ok(0);
            }
        }
        Ok(255)
    }
}

pub(crate) fn offset_point(
    x: usize,
    y: usize,
    dx: isize,
    dy: isize,
    width: usize,
    height: usize,
) -> Option<(usize, usize)> {
    let xx = x.checked_add_signed(dx)?;
    let yy = y.checked_add_signed(dy)?;
    (xx < width && yy < height).then_some((xx, yy))
}

pub(crate) fn kernel_offsets_into(
    kernel: &MorphologyKernel,
    offsets: &mut Vec<(isize, isize)>,
) -> EidosResult<()> {
    offsets.clear();
    match kernel {
        MorphologyKernel::Rect { radius } => {
            let radius = *radius as isize;
            for dy in -radius..=radius {
                for dx in -radius..=radius {
                    offsets.push((dx, dy));
                }
            }
        }
        MorphologyKernel::Cross { radius } => {
            let radius = *radius as isize;
            for delta in -radius..=radius {
                offsets.push((delta, 0));
                if delta != 0 {
                    offsets.push((0, delta));
                }
            }
        }
        MorphologyKernel::Ellipse { radius } => {
            let radius_i = *radius as isize;
            let radius_f = (*radius).max(1) as f32;
            for dy in -radius_i..=radius_i {
                for dx in -radius_i..=radius_i {
                    let nx = dx as f32 / radius_f;
                    let ny = dy as f32 / radius_f;
                    if nx * nx + ny * ny <= 1.0 {
                        offsets.push((dx, dy));
                    }
                }
            }
        }
        MorphologyKernel::Binary {
            width,
            height,
            anchor_x,
            anchor_y,
            values,
        } => {
            if *width == 0
                || *height == 0
                || *anchor_x >= *width
                || *anchor_y >= *height
                || values.len() != width.saturating_mul(*height)
            {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "invalid binary morphology kernel",
                });
            }
            for ky in 0..*height {
                for kx in 0..*width {
                    if values[ky * *width + kx] != 0 {
                        offsets.push((
                            kx as isize - *anchor_x as isize,
                            ky as isize - *anchor_y as isize,
                        ));
                    }
                }
            }
        }
    }
    if offsets.is_empty() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "morphology kernel must contain at least one active sample",
        });
    }
    Ok(())
}

pub(crate) fn morphology_value(
    rows: &eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    radius: usize,
    dilate: bool,
) -> EidosResult<u8> {
    let y_min = y.saturating_sub(radius);
    let y_max = y.saturating_add(radius).min(height.saturating_sub(1));
    let x_min = x.saturating_sub(radius);
    let x_max = x.saturating_add(radius).min(width.saturating_sub(1));
    if dilate {
        for yy in y_min..=y_max {
            let Some(row) = rows.row(yy) else {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "morphology row is outside frame data",
                });
            };
            if row.data()[x_min..=x_max].iter().any(|value| *value != 0) {
                return Ok(255);
            }
        }
        Ok(0)
    } else {
        if x < radius
            || y < radius
            || x.saturating_add(radius) >= width
            || y.saturating_add(radius) >= height
        {
            return Ok(0);
        }
        for yy in y_min..=y_max {
            let Some(row) = rows.row(yy) else {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "morphology row is outside frame data",
                });
            };
            if row.data()[x_min..=x_max].contains(&0) {
                return Ok(0);
            }
        }
        Ok(255)
    }
}
