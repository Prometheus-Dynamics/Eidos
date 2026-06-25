pub(crate) use super::*;
use crate::types::HitOrMissOffset;
pub(crate) fn hit_or_miss_rows(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    kernel: &HitOrMissKernel,
    offsets: &[HitOrMissOffset],
) -> EidosResult<()> {
    validate_hit_or_miss_kernel(kernel)?;
    let rows = src.as_frame().visible_rows(0)?;
    let width = rows.row_bytes();
    let height = rows.len();
    if kernel.width == 3 && kernel.height == 3 && kernel.anchor_x == 1 && kernel.anchor_y == 1 {
        let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
        return hit_or_miss_3x3_rows(rows, &mut dst_rows, kernel);
    }
    let x_start = kernel.anchor_x.min(width);
    let x_end = width.saturating_sub(kernel.width - kernel.anchor_x - 1);
    let y_start = kernel.anchor_y.min(height);
    let y_end = height.saturating_sub(kernel.height - kernel.anchor_y - 1);
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let dst = dst_row.data();
        for (x, dst) in dst.iter_mut().enumerate().take(width) {
            if x >= x_start && x < x_end && y >= y_start && y < y_end {
                match hit_or_miss_offset_value(rows, x, y, offsets) {
                    Ok(value) => {
                        *dst = value;
                        continue;
                    }
                    Err(err) => {
                        result = Err(err);
                        return;
                    }
                }
            }
            match hit_or_miss_value(rows, width, height, x, y, kernel) {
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

pub(crate) fn hit_or_miss_3x3_rows(
    rows: eidos_core::VisibleRows<'_>,
    dst_rows: &mut eidos_core::VisibleRowsMut<'_>,
    kernel: &HitOrMissKernel,
) -> EidosResult<()> {
    let width = rows.row_bytes();
    let height = rows.len();
    let values: [HitOrMissValue; 9] =
        kernel.values[..9]
            .try_into()
            .map_err(|_| EidosError::InvalidFrameDescriptor {
                reason: "invalid hit-or-miss 3x3 kernel",
            })?;
    let masks = hit_or_miss_3x3_masks(values);
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let dst = dst_row.data();
        if y == 0 || y + 1 == height || width < 3 {
            for (x, dst) in dst.iter_mut().enumerate().take(width) {
                match hit_or_miss_value(rows, width, height, x, y, kernel) {
                    Ok(value) => *dst = value,
                    Err(err) => {
                        result = Err(err);
                        return;
                    }
                }
            }
            return;
        }
        let Some(prev) = rows.row(y - 1) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "hit-or-miss row is outside mask data",
            });
            return;
        };
        let Some(curr) = rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "hit-or-miss row is outside mask data",
            });
            return;
        };
        let Some(next) = rows.row(y + 1) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "hit-or-miss row is outside mask data",
            });
            return;
        };
        let prev = prev.data();
        let curr = curr.data();
        let next = next.data();
        for &x in &[0, width - 1] {
            match hit_or_miss_value(rows, width, height, x, y, kernel) {
                Ok(value) => dst[x] = value,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            }
        }
        for (x, dst) in dst.iter_mut().enumerate().take(width - 1).skip(1) {
            *dst = if hit_or_miss_3x3_mask_matches(prev, curr, next, x, masks) {
                255
            } else {
                0
            };
        }
    });
    result
}

#[inline]
pub(crate) fn hit_or_miss_3x3_masks(values: [HitOrMissValue; 9]) -> (u16, u16) {
    let mut foreground = 0u16;
    let mut background = 0u16;
    for (bit, value) in values.into_iter().enumerate() {
        match value {
            HitOrMissValue::Foreground => foreground |= 1 << bit,
            HitOrMissValue::Background => background |= 1 << bit,
            HitOrMissValue::Any => {}
        }
    }
    (foreground, background)
}

#[inline]
pub(crate) fn hit_or_miss_3x3_mask_matches(
    prev: &[u8],
    curr: &[u8],
    next: &[u8],
    x: usize,
    (foreground, background): (u16, u16),
) -> bool {
    let samples = ((prev[x - 1] != 0) as u16)
        | (((prev[x] != 0) as u16) << 1)
        | (((prev[x + 1] != 0) as u16) << 2)
        | (((curr[x - 1] != 0) as u16) << 3)
        | (((curr[x] != 0) as u16) << 4)
        | (((curr[x + 1] != 0) as u16) << 5)
        | (((next[x - 1] != 0) as u16) << 6)
        | (((next[x] != 0) as u16) << 7)
        | (((next[x + 1] != 0) as u16) << 8);
    (samples & foreground) == foreground && (samples & background) == 0
}

pub(crate) fn hit_or_miss_offsets(kernel: &HitOrMissKernel) -> Vec<HitOrMissOffset> {
    let mut offsets = Vec::new();
    if kernel.width == 0
        || kernel.height == 0
        || kernel.anchor_x >= kernel.width
        || kernel.anchor_y >= kernel.height
        || kernel.values.len() != kernel.width.saturating_mul(kernel.height)
    {
        return offsets;
    }
    for ky in 0..kernel.height {
        for kx in 0..kernel.width {
            let expected = kernel.values[ky * kernel.width + kx];
            if expected == HitOrMissValue::Any {
                continue;
            }
            offsets.push(HitOrMissOffset {
                dx: kx as isize - kernel.anchor_x as isize,
                dy: ky as isize - kernel.anchor_y as isize,
                expected,
            });
        }
    }
    offsets
}

pub(crate) fn hit_or_miss_offset_value(
    rows: eidos_core::VisibleRows<'_>,
    x: usize,
    y: usize,
    offsets: &[HitOrMissOffset],
) -> EidosResult<u8> {
    for offset in offsets {
        let yy = y.wrapping_add_signed(offset.dy);
        let xx = x.wrapping_add_signed(offset.dx);
        let row = rows.row(yy).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "hit-or-miss row is outside mask data",
        })?;
        let sample_on = row.data()[xx] != 0;
        match offset.expected {
            HitOrMissValue::Foreground if !sample_on => return Ok(0),
            HitOrMissValue::Background if sample_on => return Ok(0),
            _ => {}
        }
    }
    Ok(255)
}

pub(crate) fn validate_hit_or_miss_kernel(kernel: &HitOrMissKernel) -> EidosResult<()> {
    if kernel.width == 0
        || kernel.height == 0
        || kernel.anchor_x >= kernel.width
        || kernel.anchor_y >= kernel.height
        || kernel.values.len() != kernel.width.saturating_mul(kernel.height)
    {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "invalid hit-or-miss kernel",
        });
    }
    Ok(())
}

pub(crate) fn hit_or_miss_value(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    kernel: &HitOrMissKernel,
) -> EidosResult<u8> {
    for ky in 0..kernel.height {
        for kx in 0..kernel.width {
            let expected = kernel.values[ky * kernel.width + kx];
            if expected == HitOrMissValue::Any {
                continue;
            }
            let dx = kx as isize - kernel.anchor_x as isize;
            let dy = ky as isize - kernel.anchor_y as isize;
            let sample_on = match offset_point(x, y, dx, dy, width, height) {
                Some((xx, yy)) => {
                    let row = rows.row(yy).ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "hit-or-miss row is outside mask data",
                    })?;
                    row.data()[xx] != 0
                }
                None => false,
            };
            match expected {
                HitOrMissValue::Foreground if !sample_on => return Ok(0),
                HitOrMissValue::Background if sample_on => return Ok(0),
                _ => {}
            }
        }
    }
    Ok(255)
}
