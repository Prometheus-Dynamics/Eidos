pub(crate) use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

pub(crate) fn ensure_derived_luma_ring_row(
    src: &LumaRows<'_>,
    width: usize,
    y: usize,
    ring: &mut [u8],
    tags: &mut [usize],
) -> EidosResult<()> {
    if tags.is_empty() || ring.len() < width.saturating_mul(tags.len()) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "derived-luma row ring is shorter than its configured dimensions",
        });
    }
    let slot = y % tags.len();
    if tags[slot] == y {
        return Ok(());
    }
    let row = src.row(y)?;
    let out = &mut ring[slot * width..(slot + 1) * width];
    match row.kind() {
        LumaSourceKind::Yuyv => eidos_frame::luma_strided_row(2, width, row.data(), out),
        LumaSourceKind::Uyvy => {
            row.copy_luma_to(out)?;
        }
        LumaSourceKind::PackedColor(channels) => {
            eidos_frame::packed_luma_row(channels, width, row.data(), out)
        }
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "derived-luma row ring received a native luma source",
            });
        }
    }
    tags[slot] = y;
    Ok(())
}

pub(crate) fn derived_luma_ring_row(
    ring: &[u8],
    width: usize,
    y: usize,
    ring_rows: usize,
) -> &[u8] {
    let slot = y % ring_rows;
    &ring[slot * width..(slot + 1) * width]
}
pub(crate) fn prepare_gaussian_integer_kernel(radius: usize, weights: &mut Vec<u32>) {
    if radius == 0 {
        weights.clear();
        weights.push(1);
        return;
    }
    let order = radius.saturating_mul(2);
    weights.clear();
    weights.reserve(order.saturating_add(1));
    let mut value = 1u32;
    weights.push(value);
    for k in 1..=order {
        let numerator = order.saturating_sub(k).saturating_add(1) as u32;
        value = value.saturating_mul(numerator) / k as u32;
        weights.push(value.max(1));
    }
}

pub(crate) fn horizontal_box_sums(
    border: BorderMode,
    src: &LumaRows<'_>,
    width: usize,
    height: usize,
    y: i32,
    radius: i32,
    sums: &mut [u32],
) -> EidosResult<()> {
    if sums.is_empty() {
        return Ok(());
    }
    if border == BorderMode::Clamp {
        return horizontal_box_sums_clamp(src, width, y as usize, radius, sums);
    }
    let mut sum = 0u32;
    for xx in -radius..=radius {
        sum += sample_luma(border, src, width, height, xx, y)? as u32;
    }
    sums[0] = sum;
    for (x, value) in sums.iter_mut().enumerate().take(width).skip(1) {
        sum = sum
            .saturating_sub(
                sample_luma(border, src, width, height, x as i32 - radius - 1, y)? as u32,
            )
            .saturating_add(sample_luma(border, src, width, height, x as i32 + radius, y)? as u32);
        *value = sum;
    }
    Ok(())
}

pub(crate) fn horizontal_box_sums_clamp(
    src: &LumaRows<'_>,
    width: usize,
    y: usize,
    radius: i32,
    sums: &mut [u32],
) -> EidosResult<()> {
    let row = src.row(y)?;
    if row.data().len() < luma_row_required_bytes(row.kind(), width) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "luma row is shorter than the visible width",
        });
    }
    let max_x = width.saturating_sub(1) as i32;
    let mut sum = 0u32;
    for xx in -radius..=radius {
        sum = sum.saturating_add(fast_luma(row, xx.clamp(0, max_x) as usize) as u32);
    }
    sums[0] = sum;
    for (x, value) in sums.iter_mut().enumerate().take(width).skip(1) {
        let left = (x as i32 - radius - 1).clamp(0, max_x) as usize;
        let right = (x as i32 + radius).clamp(0, max_x) as usize;
        sum = sum
            .saturating_sub(fast_luma(row, left) as u32)
            .saturating_add(fast_luma(row, right) as u32);
        *value = sum;
    }
    Ok(())
}

pub(crate) fn horizontal_box_sums_3_clamp(
    src: &LumaRows<'_>,
    width: usize,
    y: usize,
    sums: &mut [u32],
) -> EidosResult<()> {
    let row = src.row(y)?;
    if row.data().len() < luma_row_required_bytes(row.kind(), width) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "luma row is shorter than the visible width",
        });
    }
    match row.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            horizontal_box_sums_3_stride(row.data(), width, 1, sums)
        }
        LumaSourceKind::Yuyv => horizontal_box_sums_3_stride(row.data(), width, 2, sums),
        LumaSourceKind::Uyvy => horizontal_box_sums_3_stride(&row.data()[1..], width, 2, sums),
        LumaSourceKind::PackedColor(eidos_frame::PackedChannels::Rgb)
        | LumaSourceKind::PackedColor(eidos_frame::PackedChannels::Rgba) => {
            horizontal_box_sums_3_rgb(row.data(), width, row.kind(), sums)
        }
        LumaSourceKind::PackedColor(eidos_frame::PackedChannels::Bgr)
        | LumaSourceKind::PackedColor(eidos_frame::PackedChannels::Bgra) => {
            horizontal_box_sums_3_bgr(row.data(), width, row.kind(), sums)
        }
    }
}

pub(crate) fn horizontal_box_sums_3_stride(
    data: &[u8],
    width: usize,
    stride: usize,
    sums: &mut [u32],
) -> EidosResult<()> {
    let first = u32::from(data[0]);
    let mut sum = first + first + u32::from(data[usize::from(width > 1) * stride]);
    sums[0] = sum;
    for (x, value) in sums.iter_mut().enumerate().take(width).skip(1) {
        let left = x.saturating_sub(2) * stride;
        let right = (x + 1).min(width - 1) * stride;
        sum = sum - u32::from(data[left]) + u32::from(data[right]);
        *value = sum;
    }
    Ok(())
}

pub(crate) fn horizontal_box_sums_3_rgb(
    data: &[u8],
    width: usize,
    kind: LumaSourceKind,
    sums: &mut [u32],
) -> EidosResult<()> {
    let stride = packed_stride(kind);
    let first = u32::from(rgb_luma(data[0], data[1], data[2]));
    let second = usize::from(width > 1) * stride;
    let mut sum =
        first + first + u32::from(rgb_luma(data[second], data[second + 1], data[second + 2]));
    sums[0] = sum;
    for (x, value) in sums.iter_mut().enumerate().take(width).skip(1) {
        let left = x.saturating_sub(2) * stride;
        let right = (x + 1).min(width - 1) * stride;
        sum = sum - u32::from(rgb_luma(data[left], data[left + 1], data[left + 2]))
            + u32::from(rgb_luma(data[right], data[right + 1], data[right + 2]));
        *value = sum;
    }
    Ok(())
}

pub(crate) fn horizontal_box_sums_3_bgr(
    data: &[u8],
    width: usize,
    kind: LumaSourceKind,
    sums: &mut [u32],
) -> EidosResult<()> {
    let stride = packed_stride(kind);
    let first = u32::from(rgb_luma(data[2], data[1], data[0]));
    let second = usize::from(width > 1) * stride;
    let mut sum =
        first + first + u32::from(rgb_luma(data[second + 2], data[second + 1], data[second]));
    sums[0] = sum;
    for (x, value) in sums.iter_mut().enumerate().take(width).skip(1) {
        let left = x.saturating_sub(2) * stride;
        let right = (x + 1).min(width - 1) * stride;
        sum = sum - u32::from(rgb_luma(data[left + 2], data[left + 1], data[left]))
            + u32::from(rgb_luma(data[right + 2], data[right + 1], data[right]));
        *value = sum;
    }
    Ok(())
}

pub(crate) fn packed_stride(kind: LumaSourceKind) -> usize {
    match kind {
        LumaSourceKind::PackedColor(channels) => channels.bytes_per_pixel(),
        LumaSourceKind::Native
        | LumaSourceKind::Nv12
        | LumaSourceKind::Yuyv
        | LumaSourceKind::Uyvy => 1,
    }
}

pub(crate) fn luma_row_required_bytes(kind: LumaSourceKind, width: usize) -> usize {
    match kind {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => width,
        LumaSourceKind::Yuyv | LumaSourceKind::Uyvy => width.saturating_mul(2),
        LumaSourceKind::PackedColor(channels) => width.saturating_mul(channels.bytes_per_pixel()),
    }
}

pub(crate) fn fast_luma(row: eidos_frame::LumaRow<'_>, x: usize) -> u8 {
    let data = row.data();
    match row.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => data[x],
        LumaSourceKind::Yuyv => data[x * 2],
        LumaSourceKind::Uyvy => data[x * 2 + 1],
        LumaSourceKind::PackedColor(channels) => {
            let start = x * channels.bytes_per_pixel();
            match channels {
                eidos_frame::PackedChannels::Rgb | eidos_frame::PackedChannels::Rgba => {
                    rgb_luma(data[start], data[start + 1], data[start + 2])
                }
                eidos_frame::PackedChannels::Bgr | eidos_frame::PackedChannels::Bgra => {
                    rgb_luma(data[start + 2], data[start + 1], data[start])
                }
            }
        }
    }
}

pub(crate) fn rgb_luma(r: u8, g: u8, b: u8) -> u8 {
    eidos_frame::packed_luma_rgb(r, g, b)
}
