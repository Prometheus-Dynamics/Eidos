pub(crate) use super::*;

#[inline(always)]
pub(crate) fn radius3_horizontal_full_strided_row<const STRIDE: usize>(
    data: &[u8],
    width: usize,
    out: &mut [u16],
) {
    for x in 3..width.saturating_sub(3) {
        let sx = x * STRIDE;
        out[x] = (u32::from(data[(x - 3) * STRIDE])
            + u32::from(data[(x - 2) * STRIDE]) * 6
            + u32::from(data[(x - 1) * STRIDE]) * 15
            + u32::from(data[sx]) * 20
            + u32::from(data[(x + 1) * STRIDE]) * 15
            + u32::from(data[(x + 2) * STRIDE]) * 6
            + u32::from(data[(x + 3) * STRIDE])) as u16;
    }
}

#[inline(always)]
pub(crate) fn radius3_horizontal_ring_row(
    horizontal_sums: &[u16],
    width: usize,
    y: usize,
) -> &[u16] {
    let slot = y % 7;
    &horizontal_sums[slot * width..(slot + 1) * width]
}

#[inline(always)]
pub(crate) fn radius3_strided_edge_window_from_rows<const STRIDE: usize>(
    rows: &[&[u8]; 7],
    width: usize,
    x: usize,
) -> (u32, u32) {
    let x_min = x.saturating_sub(3);
    let x_max = x.saturating_add(3).min(width.saturating_sub(1));
    let mut sum = 0u32;
    let mut horizontal_weight = 0u32;
    for xx in x_min..=x_max {
        let wx = radius3_weight(xx + 3 - x);
        horizontal_weight += wx;
        let sx = xx * STRIDE;
        sum += u32::from(rows[0][sx]) * wx
            + u32::from(rows[1][sx]) * (6 * wx)
            + u32::from(rows[2][sx]) * (15 * wx)
            + u32::from(rows[3][sx]) * (20 * wx)
            + u32::from(rows[4][sx]) * (15 * wx)
            + u32::from(rows[5][sx]) * (6 * wx)
            + u32::from(rows[6][sx]) * wx;
    }
    (sum, horizontal_weight)
}

#[inline(always)]
pub(crate) fn radius3_horizontal_full_window(column_sums: &[u16], x: usize) -> u32 {
    u32::from(column_sums[x - 3])
        + u32::from(column_sums[x - 2]) * 6
        + u32::from(column_sums[x - 1]) * 15
        + u32::from(column_sums[x]) * 20
        + u32::from(column_sums[x + 1]) * 15
        + u32::from(column_sums[x + 2]) * 6
        + u32::from(column_sums[x + 3])
}

#[inline(always)]
pub(crate) fn radius3_horizontal_edge_window(
    column_sums: &[u16],
    width: usize,
    x: usize,
) -> (u32, u32) {
    let x_min = x.saturating_sub(3);
    let x_max = x.saturating_add(3).min(width.saturating_sub(1));
    let mut sum = 0u32;
    let mut weight_sum = 0u32;
    for (offset, &column_sum) in column_sums[x_min..=x_max].iter().enumerate() {
        let xx = x_min + offset;
        let weight = radius3_weight(xx + 3 - x);
        weight_sum += weight;
        sum += u32::from(column_sum) * weight;
    }
    (sum, weight_sum)
}

#[inline(always)]
pub(crate) fn radius3_threshold_value(value: u8, window_sum: u32, count: u32, offset: i16) -> u8 {
    rounded_mean_threshold_value(value, window_sum, count, offset)
}

#[inline(always)]
pub(crate) fn rounded_mean_threshold_value(
    value: u8,
    window_sum: u32,
    count: u32,
    offset: i16,
) -> u8 {
    let adjusted = i32::from(value) + i32::from(offset);
    if adjusted < 0 {
        return 0;
    }
    if count <= 4096 {
        let rounded_numerator = window_sum + (count >> 1);
        let upper = (adjusted as u32 + 1).saturating_mul(count);
        return if rounded_numerator < upper { 255 } else { 0 };
    }
    let rounded_numerator = u64::from(window_sum) + u64::from(count / 2);
    let upper = (adjusted as u64 + 1).saturating_mul(u64::from(count));
    if rounded_numerator < upper { 255 } else { 0 }
}

pub(crate) fn rounded_threshold_upper_table(count: u32, offset: i16) -> [u32; 256] {
    let mut table = [0u32; 256];
    for (value, upper) in table.iter_mut().enumerate() {
        let adjusted = value as i32 + i32::from(offset);
        if adjusted >= 0 {
            *upper = (adjusted as u32 + 1).saturating_mul(count);
        }
    }
    table
}

#[inline(always)]
pub(crate) fn rounded_mean_threshold_value_with_table(
    value: u8,
    window_sum: u32,
    half_count: u32,
    upper_table: &[u32; 256],
) -> u8 {
    let upper = upper_table[value as usize];
    if upper != 0 && window_sum + half_count < upper {
        255
    } else {
        0
    }
}

pub(crate) fn ensure_luma_ring_row(
    src: &eidos_frame::LumaRows<'_>,
    width: usize,
    y: usize,
    luma_row_ring: &mut [u8],
    luma_row_tags: &mut [usize],
) -> EidosResult<usize> {
    let slot = y % luma_row_tags.len();
    if luma_row_tags[slot] == y {
        return Ok(slot);
    }
    let row = src.row(y)?;
    let out = &mut luma_row_ring[slot * width..(slot + 1) * width];
    match row.kind() {
        LumaSourceKind::Yuyv | LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_) => {
            row.copy_luma_to(out)?;
        }
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "adaptive Gaussian luma row ring requires a derived-luma source row",
            });
        }
    }
    luma_row_tags[slot] = y;
    Ok(slot)
}

#[inline]
pub(crate) fn radius3_weight(index: usize) -> u32 {
    const WEIGHTS: [u32; 7] = [1, 6, 15, 20, 15, 6, 1];
    WEIGHTS[index]
}

#[inline]
pub(crate) fn radius3_luma_value(row: eidos_frame::LumaRow<'_>, x: usize) -> u8 {
    match row.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => row.data()[x],
        LumaSourceKind::Yuyv => row.data()[x * 2],
        LumaSourceKind::Uyvy => row.data()[x * 2 + 1],
        LumaSourceKind::PackedColor(channels) => {
            let bpp = channels.bytes_per_pixel();
            let start = x * bpp;
            packed_luma_fast(
                &row.data()[start..start + bpp],
                packed_rgb_offsets(channels),
            )
        }
    }
}

pub(crate) fn materialize_luma(
    src: eidos_frame::LumaRows<'_>,
    width: usize,
    height: usize,
    dst: &mut [u8],
) -> EidosResult<()> {
    for y in 0..height {
        let row = src.row(y)?;
        let out = &mut dst[y * width..(y + 1) * width];
        match row.kind() {
            LumaSourceKind::Native | LumaSourceKind::Nv12 => {
                out.copy_from_slice(&row.data()[..width]);
            }
            LumaSourceKind::Yuyv => {
                for (dst, pixel) in out.iter_mut().zip(row.data().chunks_exact(2)) {
                    *dst = pixel[0];
                }
            }
            LumaSourceKind::Uyvy => {
                for (dst, pixel) in out.iter_mut().zip(row.data().chunks_exact(2)) {
                    *dst = pixel[1];
                }
            }
            LumaSourceKind::PackedColor(channels) => {
                let bpp = channels.bytes_per_pixel();
                let offsets = packed_rgb_offsets(channels);
                for (dst, pixel) in out.iter_mut().zip(row.data().chunks_exact(bpp)) {
                    *dst = packed_luma_fast(pixel, offsets);
                }
            }
        }
    }
    Ok(())
}
