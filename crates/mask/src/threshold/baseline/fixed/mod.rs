pub(crate) use super::*;
pub(crate) fn threshold_luma_rows(
    level: u8,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Ok(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "source luma row is outside frame data",
            });
            return;
        };
        if threshold_luma_fast_row(level, src_row, &mut dst_row).is_some() {
            return;
        }
        let dst_data = dst_row.data();
        for (x, dst) in dst_data.iter_mut().enumerate().take(src.width()) {
            match src_row.value(x) {
                Ok(value) => *dst = threshold_value(value, level),
                Err(err) => {
                    result = Err(err);
                    return;
                }
            }
        }
    });
    result
}

pub(crate) fn threshold_luma_fast_row(
    level: u8,
    src_row: eidos_frame::LumaRow<'_>,
    dst_row: &mut eidos_core::VisibleRowMut<'_>,
) -> Option<()> {
    let width = src_row.width();
    let dst = dst_row.data().get_mut(..width)?;
    if level == 0 {
        dst.fill(255);
        return Some(());
    }
    match src_row.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            let src = src_row.data().get(..width)?;
            threshold_luma_slices(level, src.iter().copied(), dst);
            Some(())
        }
        LumaSourceKind::Yuyv => {
            let src = src_row.data().get(..width.saturating_mul(2))?;
            threshold_luma_slices(level, src.chunks_exact(2).map(|pixel| pixel[0]), dst);
            Some(())
        }
        LumaSourceKind::PackedColor(channels) => {
            let bpp = channels.bytes_per_pixel();
            let src = src_row.data().get(..width.saturating_mul(bpp))?;
            match channels {
                PackedChannels::Rgb => threshold_packed_rgb_row::<3, 0, 1, 2>(level, src, dst),
                PackedChannels::Bgr => threshold_packed_rgb_row::<3, 2, 1, 0>(level, src, dst),
                PackedChannels::Rgba => threshold_packed_rgb_row::<4, 0, 1, 2>(level, src, dst),
                PackedChannels::Bgra => threshold_packed_rgb_row::<4, 2, 1, 0>(level, src, dst),
            }
            Some(())
        }
    }
}

pub(crate) fn threshold_luma_slices(level: u8, src: impl Iterator<Item = u8>, dst: &mut [u8]) {
    for (src, dst) in src.zip(dst.iter_mut()) {
        *dst = threshold_value(src, level);
    }
}

#[inline]
pub(crate) fn threshold_packed_rgb_row<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    level: u8,
    src: &[u8],
    dst: &mut [u8],
) {
    let threshold_sum = u16::from(level) << 8;
    for (pixel, dst) in src.chunks_exact(BPP).zip(dst.iter_mut()) {
        let sum = LUMA_R[pixel[R] as usize] + LUMA_G[pixel[G] as usize] + LUMA_B[pixel[B] as usize];
        *dst = if sum >= threshold_sum { 255 } else { 0 };
    }
}

#[inline]
pub(crate) fn packed_rgb_offsets(channels: PackedChannels) -> (usize, usize, usize) {
    match channels {
        PackedChannels::Rgb | PackedChannels::Rgba => (0, 1, 2),
        PackedChannels::Bgr | PackedChannels::Bgra => (2, 1, 0),
    }
}

#[inline]
pub(crate) fn packed_luma_fast(pixel: &[u8], offsets: (usize, usize, usize)) -> u8 {
    packed_luma_rgb(pixel[offsets.0], pixel[offsets.1], pixel[offsets.2])
}

#[inline]
pub(crate) fn packed_luma_rgb(r: u8, g: u8, b: u8) -> u8 {
    ((LUMA_R[r as usize] + LUMA_G[g as usize] + LUMA_B[b as usize]) >> 8) as u8
}

pub(crate) const LUMA_R: [u16; 256] = weighted_luma_table(77);
pub(crate) const LUMA_G: [u16; 256] = weighted_luma_table(150);
pub(crate) const LUMA_B: [u16; 256] = weighted_luma_table(29);

pub(crate) const fn weighted_luma_table(weight: u16) -> [u16; 256] {
    let mut table = [0u16; 256];
    let mut index = 0usize;
    while index < 256 {
        table[index] = weight * index as u16;
        index += 1;
    }
    table
}

pub(crate) fn threshold_luma_roi_rows(
    level: u8,
    src: eidos_frame::RoiLumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    roi: eidos_frame::FrameRoi,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() || y < roi.y as usize || y >= (roi.y + roi.height) as usize {
            return;
        }
        let Ok(src_row) = src.row(y - roi.y as usize) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "ROI threshold source row is outside frame data",
            });
            return;
        };
        let dst_data = dst_row.data();
        for x in 0..roi.width as usize {
            let dst_x = roi.x as usize + x;
            match src_row.value(x) {
                Ok(value) => dst_data[dst_x] = threshold_value(value, level),
                Err(err) => {
                    result = Err(err);
                    return;
                }
            }
        }
    });
    result
}
