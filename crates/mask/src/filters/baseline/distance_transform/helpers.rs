pub(crate) use super::*;

pub(crate) fn horizontal_binary_squared_distance_row_capped_u8(
    src: &[u8],
    width: usize,
    out: &mut [u8],
    cap: u8,
) -> bool {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if let Some(background) = crate::filters::neon::squared_distance_row(src, width, out, cap) {
        return background;
    }
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if let Some(background) = crate::filters::rvv::squared_distance_row(src, width, out, cap) {
        return background;
    }
    let src = &src[..width];
    if src.iter().all(|&pixel| pixel != 0) {
        out[..width].fill(cap);
        return false;
    }
    if src.iter().all(|&pixel| pixel == 0) {
        out[..width].fill(0);
        return true;
    }

    let mut has_background = false;
    let mut distance = u16::from(cap);
    for x in 0..width {
        if src[x] == 0 {
            distance = 0;
            has_background = true;
        } else if distance < u16::from(cap) {
            distance += 1;
        }
        out[x] = capped_square_u8(distance, cap);
    }

    distance = u16::from(cap);
    for x in (0..width).rev() {
        if src[x] == 0 {
            distance = 0;
        } else if distance < u16::from(cap) {
            distance += 1;
        }
        out[x] = out[x].min(capped_square_u8(distance, cap));
    }
    has_background
}

#[inline(always)]
pub(crate) fn capped_square_u8(distance: u16, cap: u8) -> u8 {
    distance.saturating_mul(distance).min(u16::from(cap)) as u8
}

pub(crate) fn distance_start(input: &[u32], q: usize, source: usize) -> i64 {
    distance_start_values(input[q], q, input[source], source)
}

pub(crate) fn distance_start_values(
    q_value: u32,
    q: usize,
    source_value: u32,
    source: usize,
) -> i64 {
    let q_i = q as i64;
    let source_i = source as i64;
    let q_value = q_value as i64 + q_i * q_i;
    let source_value = source_value as i64 + source_i * source_i;
    let numerator = q_value - source_value;
    let denominator = 2 * (q_i - source_i);
    div_floor_i64(numerator, denominator) + 1
}

pub(crate) fn div_floor_i64(numerator: i64, denominator: i64) -> i64 {
    let quotient = numerator / denominator;
    let remainder = numerator % denominator;
    if remainder != 0 && ((remainder < 0) != (denominator < 0)) {
        quotient - 1
    } else {
        quotient
    }
}

pub(crate) fn rounded_l2_distance_table() -> &'static [u8; 255 * 255] {
    static TABLE: eidos_core::sync::OnceLock<[u8; 255 * 255]> = eidos_core::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table = [0; 255 * 255];
        for (squared, distance) in table.iter_mut().enumerate() {
            *distance = (squared as f32).sqrt().round().min(255.0) as u8;
        }
        table
    })
}

pub(crate) const MAX_U8_DISTANCE_SQUARED: u32 = 255 * 255;
pub(crate) const SQUARED_U8: [u32; 256] = squared_u8_table();

const fn squared_u8_table() -> [u32; 256] {
    let mut table = [0; 256];
    let mut value = 0;
    while value < 256 {
        table[value] = (value as u32) * (value as u32);
        value += 1;
    }
    table
}

#[inline]
pub(crate) fn capped_distance_increment(distance: u32) -> u32 {
    if distance < 255 { distance + 1 } else { 255 }
}

pub(crate) fn fill_constant_distance_output_if_trivial(
    rows: &eidos_core::VisibleRows<'_>,
    dst: &mut MaskFrame,
    width: usize,
) -> EidosResult<bool> {
    let Some((has_background, _has_foreground)) = constant_mask_occupancy(
        rows,
        width,
        "distance transform source row is outside mask data",
    )?
    else {
        return Ok(false);
    };

    let fill = if has_background { 0 } else { 255 };
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    dst_rows.for_each_row_mut(|_, mut row| {
        row.data()[..width].fill(fill);
    });
    Ok(true)
}

pub(crate) fn fill_constant_l2_seed_output_if_trivial(
    rows: &eidos_core::VisibleRows<'_>,
    dst: &mut MaskFrame,
    width: usize,
    min_seed_distance: u8,
) -> EidosResult<bool> {
    let Some((has_background, _has_foreground)) = constant_mask_occupancy(
        rows,
        width,
        "watershed seed source row is outside mask data",
    )?
    else {
        return Ok(false);
    };

    let fill = if !has_background || min_seed_distance == 0 {
        255
    } else {
        0
    };
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    dst_rows.for_each_row_mut(|_, mut row| {
        row.data()[..width].fill(fill);
    });
    Ok(true)
}

fn constant_mask_occupancy(
    rows: &eidos_core::VisibleRows<'_>,
    width: usize,
    error_reason: &'static str,
) -> EidosResult<Option<(bool, bool)>> {
    let mut has_background = false;
    let mut has_foreground = false;
    for y in 0..rows.len() {
        let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: error_reason,
        })?;
        let data = &row.data()[..width];
        if data.is_empty() {
            continue;
        }
        if data[0] == 0 {
            has_background = true;
            if !has_foreground && !eidos_frame::row_all_zero_u8(data, width) {
                has_foreground = true;
            }
        } else {
            has_foreground = true;
            if !has_background && !eidos_frame::row_all_nonzero_u8(data, width) {
                has_background = true;
            }
        }
        if has_background && has_foreground {
            return Ok(None);
        }
    }
    Ok(Some((has_background, has_foreground)))
}

pub(crate) fn initialize_distance_buffer(
    rows: &eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    distances: &mut [u32],
    foreground_value: u32,
) -> EidosResult<()> {
    for y in 0..height {
        let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "distance transform source row is outside mask data",
        })?;
        for x in 0..width {
            distances[y * width + x] = if row.data()[x] == 0 {
                0
            } else {
                foreground_value
            };
        }
    }
    Ok(())
}

// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
pub(crate) fn initialize_distance_buffer_u8(
    rows: &eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    distances: &mut [u8],
) -> EidosResult<()> {
    for y in 0..height {
        let row = rows
            .row(y)
            .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                reason: "distance transform source row is outside mask data",
            })?;
        let dst = &mut distances[y * width..(y + 1) * width];
        for (dst, &src) in dst.iter_mut().zip(row.data()[..width].iter()) {
            *dst = if src == 0 { 0 } else { 255 };
        }
    }
    Ok(())
}

pub(crate) fn write_distance_buffer(
    dst: &mut MaskFrame,
    width: usize,
    distances: &[u32],
) -> EidosResult<()> {
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    dst_rows.for_each_row_mut(|y, mut row| {
        for x in 0..width {
            row.data()[x] = distances[y * width + x].min(255) as u8;
        }
    });
    Ok(())
}

pub(crate) fn write_distance_buffer_u8(
    dst: &mut MaskFrame,
    width: usize,
    distances: &[u8],
) -> EidosResult<()> {
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    dst_rows.for_each_row_mut(|y, mut row| {
        let src = &distances[y * width..(y + 1) * width];
        row.data()[..width].copy_from_slice(src);
    });
    Ok(())
}
