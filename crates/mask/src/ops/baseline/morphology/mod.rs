pub(crate) use super::*;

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

pub(crate) fn morphology_rect_van_herk_gil_werman_single(
    src: &MaskFrame,
    tmp: &mut MaskFrame,
    dst: &mut MaskFrame,
    radius: usize,
    dilate: bool,
    scratch: &mut Vec<u8>,
) -> EidosResult<()> {
    morphology_rect_horizontal_vhgw(src, tmp, radius, dilate, scratch)?;
    morphology_rect_vertical_vhgw(tmp, dst, radius, dilate, scratch)
}

pub(crate) fn morphology_rect_separable_single(
    src: &MaskFrame,
    tmp: &mut MaskFrame,
    dst: &mut MaskFrame,
    radius: usize,
    dilate: bool,
) -> EidosResult<()> {
    morphology_rect_horizontal(src, tmp, radius, dilate)?;
    morphology_rect_vertical(tmp, dst, radius, dilate)
}

fn morphology_rect_horizontal_vhgw(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    radius: usize,
    dilate: bool,
    scratch: &mut Vec<u8>,
) -> EidosResult<()> {
    let src_rows = src.as_frame().visible_rows(0)?;
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    if src_rows.len() != dst_rows.len() || src_rows.row_bytes() != dst_rows.row_bytes() {
        return Err(EidosError::IncompatibleFrames {
            reason: "morphology source and destination shapes differ",
        });
    }
    let width = src_rows.row_bytes();
    let needed = width.saturating_mul(2);
    if scratch.len() < needed {
        scratch.resize(needed, 0);
    }
    let (prefix, suffix) = scratch[..needed].split_at_mut(width);
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "morphology row is outside frame data",
            });
            return;
        };
        van_herk_gil_werman_row(
            src_row.data(),
            dst_row.data(),
            radius,
            dilate,
            true,
            prefix,
            suffix,
        );
    });
    result
}

fn morphology_rect_vertical_vhgw(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    radius: usize,
    dilate: bool,
    scratch: &mut Vec<u8>,
) -> EidosResult<()> {
    let src_rows = src.as_frame().visible_rows(0)?;
    let dst_rows = dst.as_frame().visible_rows(0)?;
    if src_rows.len() != dst_rows.len() || src_rows.row_bytes() != dst_rows.row_bytes() {
        return Err(EidosError::IncompatibleFrames {
            reason: "morphology source and destination shapes differ",
        });
    }
    let height = src_rows.len();
    let width = src_rows.row_bytes();
    let mut dst_planes = dst.as_frame_mut().planes_mut();
    let dst_plane = dst_planes
        .get_mut(0)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "morphology destination has no writable plane",
        })?;
    let dst_stride = dst_plane.stride();
    let dst_data = dst_plane.data();
    let needed = height.saturating_mul(4);
    if scratch.len() < needed {
        scratch.resize(needed, 0);
    }
    let (column, rest) = scratch[..needed].split_at_mut(height);
    let (out_column, rest) = rest.split_at_mut(height);
    let (prefix, suffix) = rest.split_at_mut(height);

    for x in 0..width {
        for (y, value) in column.iter_mut().enumerate().take(height) {
            let row = src_rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "morphology row is outside frame data",
            })?;
            *value = row.data()[x];
        }
        van_herk_gil_werman_row(column, out_column, radius, dilate, true, prefix, suffix);
        for (y, value) in out_column.iter().copied().enumerate().take(height) {
            dst_data[y * dst_stride + x] = value;
        }
    }
    Ok(())
}

fn van_herk_gil_werman_row(
    src: &[u8],
    dst: &mut [u8],
    radius: usize,
    dilate: bool,
    zero_edges_for_erosion: bool,
    prefix: &mut [u8],
    suffix: &mut [u8],
) {
    let len = src.len();
    if len == 0 {
        return;
    }
    let window = radius.saturating_mul(2).saturating_add(1).max(1);
    debug_assert!(dst.len() >= len);
    debug_assert!(prefix.len() >= len);
    debug_assert!(suffix.len() >= len);
    van_herk_gil_werman_row_impl(
        src,
        dst,
        radius,
        window,
        dilate,
        zero_edges_for_erosion,
        prefix,
        suffix,
    );
}

fn van_herk_gil_werman_row_impl(
    src: &[u8],
    dst: &mut [u8],
    radius: usize,
    window: usize,
    dilate: bool,
    zero_edges_for_erosion: bool,
    prefix: &mut [u8],
    suffix: &mut [u8],
) {
    let len = src.len();
    for i in 0..len {
        if i % window == 0 {
            prefix[i] = src[i];
        } else {
            prefix[i] = morphology_select(prefix[i - 1], src[i], dilate);
        }
    }
    for i in (0..len).rev() {
        if i + 1 == len || i % window == window - 1 {
            suffix[i] = src[i];
        } else {
            suffix[i] = morphology_select(suffix[i + 1], src[i], dilate);
        }
    }
    for (x, out) in dst.iter_mut().enumerate().take(len) {
        let start = x.saturating_sub(radius);
        let end = x.saturating_add(radius).min(len - 1);
        if x < radius || x.saturating_add(radius) >= len {
            *out = if zero_edges_for_erosion && !dilate {
                0
            } else {
                morphology_window_value(&src[start..=end], dilate)
            };
            continue;
        }
        *out = morphology_select(suffix[start], prefix[end], dilate);
    }
}

#[inline(always)]
fn morphology_select(lhs: u8, rhs: u8, dilate: bool) -> u8 {
    if dilate { lhs.max(rhs) } else { lhs.min(rhs) }
}

#[inline]
fn morphology_window_value(values: &[u8], dilate: bool) -> u8 {
    if dilate {
        values.iter().copied().max().unwrap_or(0)
    } else {
        values.iter().copied().min().unwrap_or(0)
    }
}

fn morphology_rect_horizontal(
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
    let width = src_rows.row_bytes();
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "morphology row is outside frame data",
            });
            return;
        };
        let src = src_row.data();
        let dst = dst_row.data();
        for (x, out) in dst.iter_mut().enumerate().take(width) {
            *out = morphology_horizontal_value(src, width, x, radius, dilate);
        }
    });
    result
}

fn morphology_rect_vertical(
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
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let dst = dst_row.data();
        for (x, out) in dst.iter_mut().enumerate().take(width) {
            match morphology_vertical_value(src_rows, height, x, y, radius, dilate) {
                Ok(value) => *out = value,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            }
        }
    });
    result
}

#[inline]
fn morphology_horizontal_value(
    row: &[u8],
    width: usize,
    x: usize,
    radius: usize,
    dilate: bool,
) -> u8 {
    if dilate {
        let x_min = x.saturating_sub(radius);
        let x_max = x.saturating_add(radius).min(width.saturating_sub(1));
        for value in &row[x_min..=x_max] {
            if *value != 0 {
                return 255;
            }
        }
        0
    } else {
        if x < radius || x.saturating_add(radius) >= width {
            return 0;
        }
        for value in &row[x - radius..=x + radius] {
            if *value == 0 {
                return 0;
            }
        }
        255
    }
}

fn morphology_vertical_value(
    rows: eidos_core::VisibleRows<'_>,
    height: usize,
    x: usize,
    y: usize,
    radius: usize,
    dilate: bool,
) -> EidosResult<u8> {
    if dilate {
        let y_min = y.saturating_sub(radius);
        let y_max = y.saturating_add(radius).min(height.saturating_sub(1));
        for yy in y_min..=y_max {
            let row = rows.row(yy).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "morphology row is outside frame data",
            })?;
            if row.data()[x] != 0 {
                return Ok(255);
            }
        }
        Ok(0)
    } else {
        if y < radius || y.saturating_add(radius) >= height {
            return Ok(0);
        }
        for yy in y - radius..=y + radius {
            let row = rows.row(yy).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "morphology row is outside frame data",
            })?;
            if row.data()[x] == 0 {
                return Ok(0);
            }
        }
        Ok(255)
    }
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
            eidos_frame::binary_morphology_3x3_inner_row(
                eidos_frame::BinaryMorphology3x3Mode::Dilate,
                prev,
                curr,
                next,
                dst,
            );
        } else {
            dst[0] = 0;
            dst[width - 1] = 0;
            eidos_frame::binary_morphology_3x3_inner_row(
                eidos_frame::BinaryMorphology3x3Mode::Erode,
                prev,
                curr,
                next,
                dst,
            );
        }
    });
    result
}

pub(crate) fn morphology_open_rect3x3_streaming(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    row_ring: &mut Vec<u8>,
) -> EidosResult<()> {
    let src_rows = src.as_frame().visible_rows(0)?;
    let dst_rows = dst.as_frame().visible_rows(0)?;
    let height = src_rows.len();
    let width = src_rows.row_bytes();
    if height != dst_rows.len() || width != dst_rows.row_bytes() {
        return Err(EidosError::IncompatibleFrames {
            reason: "morphology source and destination shapes differ",
        });
    }
    let mut dst_planes = dst.as_frame_mut().planes_mut();
    let dst_plane = dst_planes
        .get_mut(0)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "morphology destination has no writable plane",
        })?;
    let stride = dst_plane.stride();
    let dst_data = dst_plane.data();
    if width < 3 || height < 3 {
        for y in 0..height {
            let start = y * stride;
            dst_data[start..start + width].fill(0);
        }
        return Ok(());
    }

    let needed = width * 4;
    if row_ring.len() < needed {
        row_ring.resize(needed, 0);
    }
    row_ring[3 * width..4 * width].fill(0);

    for y in 0..height {
        let ring_slot = y % 3;
        let eroded = &mut row_ring[ring_slot * width..(ring_slot + 1) * width];
        erode_rect3x3_row(src_rows, width, height, y, eroded)?;
        if y >= 1 {
            write_dilated_ring_row(row_ring, width, height, y - 1, dst_data, stride);
        }
    }
    write_dilated_ring_row(row_ring, width, height, height - 1, dst_data, stride);
    Ok(())
}

fn erode_rect3x3_row(
    src_rows: eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    y: usize,
    dst: &mut [u8],
) -> EidosResult<()> {
    if y == 0 || y + 1 == height {
        dst[..width].fill(0);
        return Ok(());
    }
    dst[0] = 0;
    dst[width - 1] = 0;
    let prev = src_rows
        .row(y - 1)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "morphology row is outside frame data",
        })?
        .data();
    let curr = src_rows
        .row(y)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "morphology row is outside frame data",
        })?
        .data();
    let next = src_rows
        .row(y + 1)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "morphology row is outside frame data",
        })?
        .data();
    eidos_frame::binary_morphology_3x3_inner_row(
        eidos_frame::BinaryMorphology3x3Mode::Erode,
        prev,
        curr,
        next,
        dst,
    );
    Ok(())
}

fn write_dilated_ring_row(
    row_ring: &[u8],
    width: usize,
    height: usize,
    y: usize,
    dst_data: &mut [u8],
    dst_stride: usize,
) {
    let dst = &mut dst_data[y * dst_stride..y * dst_stride + width];
    let zero = ring_row(row_ring, width, 3);
    let prev = if y > 0 {
        ring_row(row_ring, width, (y - 1) % 3)
    } else {
        zero
    };
    let curr = ring_row(row_ring, width, y % 3);
    let next = if y + 1 < height {
        ring_row(row_ring, width, (y + 1) % 3)
    } else {
        zero
    };
    dst[0] = ((prev[0] | prev[1] | curr[0] | curr[1] | next[0] | next[1]) != 0) as u8;
    dst[0] = dst[0].wrapping_neg();
    let last = width - 1;
    dst[last] =
        ((prev[last - 1] | prev[last] | curr[last - 1] | curr[last] | next[last - 1] | next[last])
            != 0) as u8;
    dst[last] = dst[last].wrapping_neg();
    eidos_frame::binary_morphology_3x3_inner_row(
        eidos_frame::BinaryMorphology3x3Mode::Dilate,
        prev,
        curr,
        next,
        dst,
    );
}

#[inline(always)]
fn ring_row(row_ring: &[u8], width: usize, slot: usize) -> &[u8] {
    &row_ring[slot * width..(slot + 1) * width]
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
        eidos_frame::binary_morphology_3x3_inner_row(
            eidos_frame::BinaryMorphology3x3Mode::Gradient,
            prev,
            curr,
            next,
            dst,
        );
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
    offsets: &[(isize, isize)],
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
