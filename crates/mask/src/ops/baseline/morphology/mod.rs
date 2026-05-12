pub(crate) use super::*;
pub(crate) fn combine_value(op: MaskCombineOp, lhs: u8, rhs: u8) -> u8 {
    let lhs_on = lhs != 0;
    let rhs_on = rhs != 0;
    let on = match op {
        MaskCombineOp::And => lhs_on && rhs_on,
        MaskCombineOp::Or => lhs_on || rhs_on,
        MaskCombineOp::Xor => lhs_on ^ rhs_on,
        MaskCombineOp::Subtract => lhs_on && !rhs_on,
        MaskCombineOp::Replace => lhs_on,
    };
    if on { 255 } else { 0 }
}

pub(crate) fn morphology_single(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    radius: usize,
    dilate: bool,
) -> EidosResult<()> {
    let src_rows = src.as_frame().visible_rows(0)?;
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    if src_rows.len() != dst_rows.len() || src_rows.row_bytes() != dst_rows.row_bytes() {
        return Err(EidosError::IncompatibleFrames {
            reason: "morphology source and destination shapes differ",
        });
    }
    let height = src_rows.len();
    let width = src_rows.row_bytes();
    if radius == 1 && width >= 3 && height >= 3 {
        return morphology_rect3x3_single(src_rows, &mut dst_rows, dilate);
    }
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let dst_data = dst_row.data();
        for (x, dst) in dst_data.iter_mut().enumerate().take(width) {
            match morphology_value(src_rows, width, height, x, y, radius, dilate) {
                Ok(value) => *dst = value,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            }
        }
    });
    result
}

pub(crate) fn morphology_rect3x3_single(
    src_rows: eidos_core::VisibleRows<'_>,
    dst_rows: &mut eidos_core::VisibleRowsMut<'_>,
    dilate: bool,
) -> EidosResult<()> {
    let height = src_rows.len();
    let width = src_rows.row_bytes();
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let dst = dst_row.data();
        if !dilate && (y == 0 || y + 1 == height) {
            dst[..width].fill(0);
            return;
        }
        if dilate && (y == 0 || y + 1 == height) {
            for (x, dst) in dst.iter_mut().enumerate().take(width) {
                match morphology_value(src_rows, width, height, x, y, 1, true) {
                    Ok(value) => *dst = value,
                    Err(err) => {
                        result = Err(err);
                        return;
                    }
                }
            }
            return;
        }

        let Some(prev) = src_rows.row(y - 1) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "morphology row is outside frame data",
            });
            return;
        };
        let Some(curr) = src_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "morphology row is outside frame data",
            });
            return;
        };
        let Some(next) = src_rows.row(y + 1) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "morphology row is outside frame data",
            });
            return;
        };
        let prev = prev.data();
        let curr = curr.data();
        let next = next.data();

        if dilate {
            for &x in &[0, width - 1] {
                match morphology_value(src_rows, width, height, x, y, 1, true) {
                    Ok(value) => dst[x] = value,
                    Err(err) => {
                        result = Err(err);
                        return;
                    }
                }
            }
            for x in 1..width - 1 {
                dst[x] = if prev[x - 1] != 0
                    || prev[x] != 0
                    || prev[x + 1] != 0
                    || curr[x - 1] != 0
                    || curr[x] != 0
                    || curr[x + 1] != 0
                    || next[x - 1] != 0
                    || next[x] != 0
                    || next[x + 1] != 0
                {
                    255
                } else {
                    0
                };
            }
        } else {
            dst[0] = 0;
            dst[width - 1] = 0;
            for x in 1..width - 1 {
                dst[x] = if prev[x - 1] != 0
                    && prev[x] != 0
                    && prev[x + 1] != 0
                    && curr[x - 1] != 0
                    && curr[x] != 0
                    && curr[x + 1] != 0
                    && next[x - 1] != 0
                    && next[x] != 0
                    && next[x + 1] != 0
                {
                    255
                } else {
                    0
                };
            }
        }
    });
    result
}

pub(crate) fn morphology_gradient_rect3x3(src: &MaskFrame, dst: &mut MaskFrame) -> EidosResult<()> {
    let src_rows = src.as_frame().visible_rows(0)?;
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    if src_rows.len() != dst_rows.len() || src_rows.row_bytes() != dst_rows.row_bytes() {
        return Err(EidosError::IncompatibleFrames {
            reason: "morphology source and destination shapes differ",
        });
    }
    let height = src_rows.len();
    let width = src_rows.row_bytes();
    if width < 3 || height < 3 {
        return morphology_gradient_generic(src_rows, &mut dst_rows);
    }

    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let dst = dst_row.data();
        if y == 0 || y + 1 == height {
            for (x, dst) in dst.iter_mut().enumerate().take(width) {
                match morphology_value(src_rows, width, height, x, y, 1, true) {
                    Ok(value) => *dst = value,
                    Err(err) => {
                        result = Err(err);
                        return;
                    }
                }
            }
            return;
        }

        let Some(prev) = src_rows.row(y - 1) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "morphology row is outside frame data",
            });
            return;
        };
        let Some(curr) = src_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "morphology row is outside frame data",
            });
            return;
        };
        let Some(next) = src_rows.row(y + 1) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "morphology row is outside frame data",
            });
            return;
        };
        let prev = prev.data();
        let curr = curr.data();
        let next = next.data();

        for &x in &[0, width - 1] {
            match morphology_value(src_rows, width, height, x, y, 1, true) {
                Ok(value) => dst[x] = value,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            }
        }
        for x in 1..width - 1 {
            let dilated = prev[x - 1] != 0
                || prev[x] != 0
                || prev[x + 1] != 0
                || curr[x - 1] != 0
                || curr[x] != 0
                || curr[x + 1] != 0
                || next[x - 1] != 0
                || next[x] != 0
                || next[x + 1] != 0;
            let eroded = prev[x - 1] != 0
                && prev[x] != 0
                && prev[x + 1] != 0
                && curr[x - 1] != 0
                && curr[x] != 0
                && curr[x + 1] != 0
                && next[x - 1] != 0
                && next[x] != 0
                && next[x + 1] != 0;
            dst[x] = if dilated && !eroded { 255 } else { 0 };
        }
    });
    result
}

pub(crate) fn morphology_gradient_generic(
    src_rows: eidos_core::VisibleRows<'_>,
    dst_rows: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let height = src_rows.len();
    let width = src_rows.row_bytes();
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            let dilated = match morphology_value(src_rows, width, height, x, y, 1, true) {
                Ok(value) => value != 0,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            let eroded = match morphology_value(src_rows, width, height, x, y, 1, false) {
                Ok(value) => value != 0,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            *dst = if dilated && !eroded { 255 } else { 0 };
        }
    });
    result
}

pub(crate) fn morphology_kernel_single(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    kernel: &MorphologyKernel,
    dilate: bool,
) -> EidosResult<()> {
    let src_rows = src.as_frame().visible_rows(0)?;
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    if src_rows.len() != dst_rows.len() || src_rows.row_bytes() != dst_rows.row_bytes() {
        return Err(EidosError::IncompatibleFrames {
            reason: "morphology source and destination shapes differ",
        });
    }
    let height = src_rows.len();
    let width = src_rows.row_bytes();
    let offsets = kernel_offsets(kernel)?;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            match morphology_kernel_value(src_rows, width, height, x, y, &offsets, dilate) {
                Ok(value) => *dst = value,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            }
        }
    });
    result
}

pub(crate) fn morphology_kernel_value(
    rows: eidos_core::VisibleRows<'_>,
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

pub(crate) fn kernel_offsets(kernel: &MorphologyKernel) -> EidosResult<Vec<(isize, isize)>> {
    let mut offsets = Vec::new();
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
    Ok(offsets)
}

pub(crate) fn morphology_value(
    rows: eidos_core::VisibleRows<'_>,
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
            if row.data()[x_min..=x_max].iter().any(|value| *value == 0) {
                return Ok(0);
            }
        }
        Ok(255)
    }
}
