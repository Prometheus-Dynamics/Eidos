use super::*;

#[derive(Clone, Copy)]
struct VhgwRowConfig {
    radius: usize,
    window: usize,
    dilate: bool,
    zero_edges_for_erosion: bool,
}

struct VhgwRowScratch<'a> {
    prefix: &'a mut [u8],
    suffix: &'a mut [u8],
}

pub(super) fn vhgw_rect_horizontal(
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
        vhgw_row(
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

pub(super) fn vhgw_rect_vertical(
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
        vhgw_row(column, out_column, radius, dilate, true, prefix, suffix);
        for (y, value) in out_column.iter().copied().enumerate().take(height) {
            dst_data[y * dst_stride + x] = value;
        }
    }
    Ok(())
}

fn vhgw_row(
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
    let config = VhgwRowConfig {
        radius,
        window: radius.saturating_mul(2).saturating_add(1).max(1),
        dilate,
        zero_edges_for_erosion,
    };
    debug_assert!(dst.len() >= len);
    debug_assert!(prefix.len() >= len);
    debug_assert!(suffix.len() >= len);
    vhgw_row_impl(src, dst, config, VhgwRowScratch { prefix, suffix });
}

fn vhgw_row_impl(src: &[u8], dst: &mut [u8], config: VhgwRowConfig, scratch: VhgwRowScratch<'_>) {
    let len = src.len();
    for (i, &value) in src.iter().enumerate().take(len) {
        if i % config.window == 0 {
            scratch.prefix[i] = value;
        } else {
            scratch.prefix[i] = vhgw_select(scratch.prefix[i - 1], value, config.dilate);
        }
    }
    for i in (0..len).rev() {
        if i + 1 == len || i % config.window == config.window - 1 {
            scratch.suffix[i] = src[i];
        } else {
            scratch.suffix[i] = vhgw_select(scratch.suffix[i + 1], src[i], config.dilate);
        }
    }
    for (x, out) in dst.iter_mut().enumerate().take(len) {
        let start = x.saturating_sub(config.radius);
        let end = x.saturating_add(config.radius).min(len - 1);
        if x < config.radius || x.saturating_add(config.radius) >= len {
            *out = if config.zero_edges_for_erosion && !config.dilate {
                0
            } else {
                vhgw_window_value(&src[start..=end], config.dilate)
            };
            continue;
        }
        *out = vhgw_select(scratch.suffix[start], scratch.prefix[end], config.dilate);
    }
}

#[inline(always)]
fn vhgw_select(lhs: u8, rhs: u8, dilate: bool) -> u8 {
    if dilate { lhs.max(rhs) } else { lhs.min(rhs) }
}

#[inline]
fn vhgw_window_value(values: &[u8], dilate: bool) -> u8 {
    if dilate {
        values.iter().copied().max().unwrap_or(0)
    } else {
        values.iter().copied().min().unwrap_or(0)
    }
}
