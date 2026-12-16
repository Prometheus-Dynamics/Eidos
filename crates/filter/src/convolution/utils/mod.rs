pub(crate) use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

pub(crate) fn clamp_window_rows_into<'a>(
    src: &'a LumaRows<'_>,
    y: usize,
    height: usize,
    kernel_height: usize,
    anchor_y: usize,
    rows: &mut Vec<LumaRow<'a>>,
) -> EidosResult<()> {
    rows.clear();
    if rows.capacity() < kernel_height {
        rows.reserve(kernel_height);
    }
    for ky in 0..kernel_height {
        let yy = if ky <= anchor_y {
            y.saturating_sub(anchor_y - ky)
        } else {
            y.saturating_add(ky - anchor_y)
                .min(height.saturating_sub(1))
        };
        rows.push(src.row(yy)?);
    }
    Ok(())
}

pub(crate) fn clamp_kernel_x(x: usize, kx: usize, anchor_x: usize, width: usize) -> usize {
    if kx <= anchor_x {
        x.saturating_sub(anchor_x - kx)
    } else {
        x.saturating_add(kx - anchor_x).min(width.saturating_sub(1))
    }
}

pub(crate) fn prepare_luma_ring(
    width: usize,
    rows: usize,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
) {
    luma_ring.resize(width.saturating_mul(rows), 0);
    luma_tags.clear();
    luma_tags.resize(rows, usize::MAX);
}

pub(crate) fn ensure_luma_ring_row(
    src: &LumaRows<'_>,
    width: usize,
    y: usize,
    luma_ring: &mut [u8],
    luma_tags: &mut [usize],
) -> EidosResult<usize> {
    let slot = y % luma_tags.len();
    if luma_tags[slot] == y {
        return Ok(slot);
    }
    let row = src.row(y)?;
    let out = &mut luma_ring[slot * width..(slot + 1) * width];
    let copied = row.copy_luma_to(out)?;
    if copied != width {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "luma ring row is shorter than visible width",
        });
    }
    luma_tags[slot] = y;
    Ok(slot)
}

pub(crate) fn fast_luma(row: LumaRow<'_>, x: usize) -> u8 {
    match row.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => row.data()[x],
        LumaSourceKind::Yuyv => row.data()[x * 2],
        LumaSourceKind::Uyvy => row.data()[x * 2 + 1],
        LumaSourceKind::PackedColor(channels) => {
            let bpp = channels.bytes_per_pixel();
            let start = x * bpp;
            match channels {
                PackedChannels::Rgb | PackedChannels::Rgba => rgb_luma(
                    row.data()[start],
                    row.data()[start + 1],
                    row.data()[start + 2],
                ),
                PackedChannels::Bgr | PackedChannels::Bgra => rgb_luma(
                    row.data()[start + 2],
                    row.data()[start + 1],
                    row.data()[start],
                ),
            }
        }
    }
}

pub(crate) fn rgb_luma(r: u8, g: u8, b: u8) -> u8 {
    eidos_frame::packed_luma_rgb(r, g, b)
}
