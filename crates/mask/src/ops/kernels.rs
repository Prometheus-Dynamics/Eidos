use super::*;
pub(super) fn allocate_temp_like(src: &MaskFrame) -> EidosResult<MaskFrame> {
    allocate_mask_like(eidos_frame::AllocateMaskLike {
        src: src.as_frame(),
        timestamp: src.as_frame().meta().timestamp,
        stride_alignment: None,
        plane_alignment: None,
    })
}

pub(super) fn grayscale_arithmetic_rows(
    config: GrayscaleArithmeticConfig,
    lhs: eidos_frame::LumaRows<'_>,
    rhs: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    if lhs.len() != rhs.len()
        || lhs.width() != rhs.width()
        || lhs.len() != dst.len()
        || lhs.width() != dst.row_bytes()
    {
        return Err(EidosError::IncompatibleFrames {
            reason: "grayscale arithmetic source luma and destination mask shapes differ",
        });
    }
    let width = lhs.width();
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let lhs_row = match lhs.row(y) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let rhs_row = match rhs.row(y) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        if grayscale_arithmetic_fast_row(config, lhs_row, rhs_row, &mut dst_row).is_some() {
            return;
        }
        for x in 0..width {
            let lhs_value = match lhs_row.value(x) {
                Ok(value) => value,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            let rhs_value = match rhs_row.value(x) {
                Ok(value) => value,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            let value = grayscale_arithmetic_value(config.op, lhs_value, rhs_value);
            dst_row.data()[x] = match config.threshold {
                Some(threshold) => {
                    if value >= threshold {
                        255
                    } else {
                        0
                    }
                }
                None => value,
            };
        }
    });
    result
}

fn grayscale_arithmetic_fast_row(
    config: GrayscaleArithmeticConfig,
    lhs_row: eidos_frame::LumaRow<'_>,
    rhs_row: eidos_frame::LumaRow<'_>,
    dst_row: &mut eidos_core::VisibleRowMut<'_>,
) -> Option<()> {
    let width = lhs_row.width();
    let dst = dst_row.data().get_mut(..width)?;
    if matches!(
        (lhs_row.kind(), rhs_row.kind()),
        (
            LumaSourceKind::Native | LumaSourceKind::Nv12,
            LumaSourceKind::Native | LumaSourceKind::Nv12
        )
    ) {
        let lhs = lhs_row.data().get(..width)?;
        let rhs = rhs_row.data().get(..width)?;
        grayscale_arithmetic_slices(config, lhs.iter().copied(), rhs.iter().copied(), dst);
        return Some(());
    }
    if matches!(
        (lhs_row.kind(), rhs_row.kind()),
        (LumaSourceKind::Yuyv, LumaSourceKind::Yuyv)
    ) {
        let lhs = lhs_row.data().get(..width.saturating_mul(2))?;
        let rhs = rhs_row.data().get(..width.saturating_mul(2))?;
        grayscale_arithmetic_slices(
            config,
            lhs.chunks_exact(2).map(|pixel| pixel[0]),
            rhs.chunks_exact(2).map(|pixel| pixel[0]),
            dst,
        );
        return Some(());
    }
    if let (LumaSourceKind::PackedColor(lhs_channels), LumaSourceKind::PackedColor(rhs_channels)) =
        (lhs_row.kind(), rhs_row.kind())
    {
        let lhs_bpp = lhs_channels.bytes_per_pixel();
        let rhs_bpp = rhs_channels.bytes_per_pixel();
        let lhs = lhs_row.data().get(..width.saturating_mul(lhs_bpp))?;
        let rhs = rhs_row.data().get(..width.saturating_mul(rhs_bpp))?;
        grayscale_arithmetic_packed_slices(config, lhs, lhs_channels, rhs, rhs_channels, dst);
        return Some(());
    }
    None
}

fn grayscale_arithmetic_packed_slices(
    config: GrayscaleArithmeticConfig,
    lhs: &[u8],
    lhs_channels: PackedChannels,
    rhs: &[u8],
    rhs_channels: PackedChannels,
    dst: &mut [u8],
) {
    let lhs_bpp = lhs_channels.bytes_per_pixel();
    let rhs_bpp = rhs_channels.bytes_per_pixel();
    let lhs_offsets = packed_rgb_offsets(lhs_channels);
    let rhs_offsets = packed_rgb_offsets(rhs_channels);
    match config.threshold {
        Some(threshold) => {
            for ((lhs, rhs), dst) in lhs
                .chunks_exact(lhs_bpp)
                .zip(rhs.chunks_exact(rhs_bpp))
                .zip(dst.iter_mut())
            {
                let value = grayscale_arithmetic_value(
                    config.op,
                    packed_luma_fast(lhs, lhs_offsets),
                    packed_luma_fast(rhs, rhs_offsets),
                );
                *dst = if value >= threshold { 255 } else { 0 };
            }
        }
        None => {
            for ((lhs, rhs), dst) in lhs
                .chunks_exact(lhs_bpp)
                .zip(rhs.chunks_exact(rhs_bpp))
                .zip(dst.iter_mut())
            {
                *dst = grayscale_arithmetic_value(
                    config.op,
                    packed_luma_fast(lhs, lhs_offsets),
                    packed_luma_fast(rhs, rhs_offsets),
                );
            }
        }
    }
}

#[inline]
fn packed_rgb_offsets(channels: PackedChannels) -> (usize, usize, usize) {
    match channels {
        PackedChannels::Rgb | PackedChannels::Rgba => (0, 1, 2),
        PackedChannels::Bgr | PackedChannels::Bgra => (2, 1, 0),
    }
}

#[inline]
fn packed_luma_fast(pixel: &[u8], offsets: (usize, usize, usize)) -> u8 {
    let r = pixel[offsets.0] as u16;
    let g = pixel[offsets.1] as u16;
    let b = pixel[offsets.2] as u16;
    ((77u16 * r + 150u16 * g + 29u16 * b) >> 8) as u8
}

fn grayscale_arithmetic_slices(
    config: GrayscaleArithmeticConfig,
    lhs: impl Iterator<Item = u8>,
    rhs: impl Iterator<Item = u8>,
    dst: &mut [u8],
) {
    match config.threshold {
        Some(threshold) => {
            for ((lhs, rhs), dst) in lhs.zip(rhs).zip(dst.iter_mut()) {
                let value = grayscale_arithmetic_value(config.op, lhs, rhs);
                *dst = if value >= threshold { 255 } else { 0 };
            }
        }
        None => {
            for ((lhs, rhs), dst) in lhs.zip(rhs).zip(dst.iter_mut()) {
                *dst = grayscale_arithmetic_value(config.op, lhs, rhs);
            }
        }
    }
}

fn grayscale_arithmetic_value(op: GrayscaleArithmeticOp, lhs: u8, rhs: u8) -> u8 {
    match op {
        GrayscaleArithmeticOp::AbsDiff => lhs.abs_diff(rhs),
        GrayscaleArithmeticOp::SaturatingAdd => lhs.saturating_add(rhs),
        GrayscaleArithmeticOp::SaturatingSubtract => lhs.saturating_sub(rhs),
        GrayscaleArithmeticOp::Min => lhs.min(rhs),
        GrayscaleArithmeticOp::Max => lhs.max(rhs),
    }
}

pub(super) fn combine_rows(
    op: MaskCombineOp,
    lhs: eidos_core::VisibleRows<'_>,
    rhs: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    if lhs.len() != rhs.len()
        || lhs.len() != dst.len()
        || lhs.row_bytes() != rhs.row_bytes()
        || lhs.row_bytes() != dst.row_bytes()
    {
        return Err(EidosError::IncompatibleFrames {
            reason: "mask combine inputs and destination shapes differ",
        });
    }
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(lhs_row) = lhs.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "left mask row is outside frame data",
            });
            return;
        };
        let Some(rhs_row) = rhs.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "right mask row is outside frame data",
            });
            return;
        };
        for ((lhs, rhs), dst) in lhs_row
            .data()
            .iter()
            .zip(rhs_row.data())
            .zip(dst_row.data().iter_mut())
        {
            *dst = combine_value(op, *lhs, *rhs);
        }
    });
    result
}

pub(super) fn hit_or_miss_rows(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    kernel: &HitOrMissKernel,
) -> EidosResult<()> {
    validate_hit_or_miss_kernel(kernel)?;
    let rows = src.as_frame().visible_rows(0)?;
    let width = rows.row_bytes();
    let height = rows.len();
    if kernel.width == 3 && kernel.height == 3 && kernel.anchor_x == 1 && kernel.anchor_y == 1 {
        let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
        return hit_or_miss_3x3_rows(rows, &mut dst_rows, kernel);
    }
    let offsets = hit_or_miss_offsets(kernel);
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
                match hit_or_miss_offset_value(rows, x, y, &offsets) {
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

fn hit_or_miss_3x3_rows(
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
        for x in 1..width - 1 {
            dst[x] = if hit_or_miss_sample_matches(values[0], prev[x - 1] != 0)
                && hit_or_miss_sample_matches(values[1], prev[x] != 0)
                && hit_or_miss_sample_matches(values[2], prev[x + 1] != 0)
                && hit_or_miss_sample_matches(values[3], curr[x - 1] != 0)
                && hit_or_miss_sample_matches(values[4], curr[x] != 0)
                && hit_or_miss_sample_matches(values[5], curr[x + 1] != 0)
                && hit_or_miss_sample_matches(values[6], next[x - 1] != 0)
                && hit_or_miss_sample_matches(values[7], next[x] != 0)
                && hit_or_miss_sample_matches(values[8], next[x + 1] != 0)
            {
                255
            } else {
                0
            };
        }
    });
    result
}

#[inline]
fn hit_or_miss_sample_matches(expected: HitOrMissValue, sample_on: bool) -> bool {
    match expected {
        HitOrMissValue::Any => true,
        HitOrMissValue::Foreground => sample_on,
        HitOrMissValue::Background => !sample_on,
    }
}

#[derive(Clone, Copy)]
struct HitOrMissOffset {
    dx: isize,
    dy: isize,
    expected: HitOrMissValue,
}

fn hit_or_miss_offsets(kernel: &HitOrMissKernel) -> Vec<HitOrMissOffset> {
    let mut offsets = Vec::new();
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

fn hit_or_miss_offset_value(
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

pub(super) fn validate_hit_or_miss_kernel(kernel: &HitOrMissKernel) -> EidosResult<()> {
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

fn hit_or_miss_value(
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

pub(super) fn reconstruct_mask_rows(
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

fn reconstruction_neighbors(connectivity: crate::Connectivity) -> &'static [(isize, isize)] {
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

pub(super) fn copy_mask_rows(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    roi: Option<eidos_frame::FrameRoi>,
) -> EidosResult<()> {
    let src_rows = src.as_frame().visible_rows(0)?;
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    let bounds = eidos_frame::FrameRoi {
        x: 0,
        y: 0,
        width: src_rows.row_bytes() as u32,
        height: src_rows.len() as u32,
    };
    let roi = roi.unwrap_or(bounds);
    validate_roi(bounds, roi)?;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() || y < roi.y as usize || y >= (roi.y + roi.height) as usize {
            return;
        }
        let Some(src_row) = src_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "mask copy source row is outside data",
            });
            return;
        };
        let x0 = roi.x as usize;
        let x1 = x0 + roi.width as usize;
        dst_row.data()[x0..x1].copy_from_slice(&src_row.data()[x0..x1]);
    });
    result
}

pub(super) fn fill_mask_rows(
    mask: &mut MaskFrame,
    value: u8,
    roi: Option<eidos_frame::FrameRoi>,
) -> EidosResult<()> {
    let mut rows = mask.as_frame_mut().visible_rows_mut(0)?;
    let bounds = eidos_frame::FrameRoi {
        x: 0,
        y: 0,
        width: rows.row_bytes() as u32,
        height: rows.len() as u32,
    };
    let roi = roi.unwrap_or(bounds);
    validate_roi(bounds, roi)?;
    let value = if value == 0 { 0 } else { 255 };
    rows.for_each_row_mut(|y, mut row| {
        if y >= roi.y as usize && y < (roi.y + roi.height) as usize {
            let x0 = roi.x as usize;
            let x1 = x0 + roi.width as usize;
            row.data()[x0..x1].fill(value);
        }
    });
    Ok(())
}

pub(super) fn sparse_apply_mask_rows(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    value: u8,
) -> EidosResult<u32> {
    let src_rows = src.as_frame().visible_rows(0)?;
    let width = src_rows.row_bytes();
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    let value = if value == 0 { 0 } else { 255 };
    let mut changed = 0u32;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "sparse apply source row is outside data",
            });
            return;
        };
        for x in 0..width {
            if src_row.data()[x] != 0 {
                dst_row.data()[x] = value;
                changed = changed.saturating_add(1);
            }
        }
    });
    result.map(|()| changed)
}

fn validate_roi(bounds: eidos_frame::FrameRoi, roi: eidos_frame::FrameRoi) -> EidosResult<()> {
    if roi.width == 0 || roi.height == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "mask ROI must have non-zero dimensions",
        });
    }
    if roi.x.saturating_add(roi.width) > bounds.width
        || roi.y.saturating_add(roi.height) > bounds.height
    {
        return Err(EidosError::IncompatibleFrames {
            reason: "mask ROI is outside mask bounds",
        });
    }
    Ok(())
}

fn combine_value(op: MaskCombineOp, lhs: u8, rhs: u8) -> u8 {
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

pub(crate) fn morphology_erode_rect3x3_single_with_any(
    src: &MaskFrame,
    dst: &mut MaskFrame,
) -> EidosResult<bool> {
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
        return morphology_erode_generic_with_any(src_rows, &mut dst_rows, width, height);
    }

    let mut result = Ok(());
    let mut any = false;
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let dst = dst_row.data();
        if y == 0 || y + 1 == height {
            dst[..width].fill(0);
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
        dst[0] = 0;
        dst[width - 1] = 0;
        for x in 1..width - 1 {
            let eroded = prev[x - 1] != 0
                && prev[x] != 0
                && prev[x + 1] != 0
                && curr[x - 1] != 0
                && curr[x] != 0
                && curr[x + 1] != 0
                && next[x - 1] != 0
                && next[x] != 0
                && next[x + 1] != 0;
            dst[x] = if eroded {
                any = true;
                255
            } else {
                0
            };
        }
    });
    result.map(|()| any)
}

fn morphology_erode_generic_with_any(
    src_rows: eidos_core::VisibleRows<'_>,
    dst_rows: &mut eidos_core::VisibleRowsMut<'_>,
    width: usize,
    height: usize,
) -> EidosResult<bool> {
    let mut result = Ok(());
    let mut any = false;
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            match morphology_value(src_rows, width, height, x, y, 1, false) {
                Ok(value) => {
                    *dst = value;
                    any |= value != 0;
                }
                Err(err) => {
                    result = Err(err);
                    return;
                }
            }
        }
    });
    result.map(|()| any)
}

fn morphology_rect3x3_single(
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

pub(super) fn morphology_gradient_rect3x3(src: &MaskFrame, dst: &mut MaskFrame) -> EidosResult<()> {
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

fn morphology_gradient_generic(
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

pub(super) fn morphology_kernel_single(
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

fn morphology_kernel_value(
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

fn offset_point(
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

fn kernel_offsets(kernel: &MorphologyKernel) -> EidosResult<Vec<(isize, isize)>> {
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

fn morphology_value(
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
