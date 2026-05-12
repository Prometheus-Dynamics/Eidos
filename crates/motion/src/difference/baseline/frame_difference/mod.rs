pub(crate) use super::*;
pub(crate) use eidos_frame::{LumaSourceKind, PackedChannels};

pub(crate) fn difference_rows(
    config: FrameDifferenceConfig,
    prev: LumaRows<'_>,
    current: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<()> {
    let width = prev.width();
    let height = prev.len();
    let cleanup_len = config.cleanup.map(|_| width.saturating_mul(height));
    let mut cleanup = cleanup_len.map(|len| vec![0u8; len]);
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let prev_row = match prev.row(y) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let current_row = match current.row(y) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        if difference_fast_row(config, prev_row, current_row, &mut dst_row).is_some() {
            if let Some(cleanup) = cleanup.as_mut() {
                cleanup[y * width..(y + 1) * width].copy_from_slice(&dst_row.data()[..width]);
            }
            return;
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(prev.width()) {
            let value = match difference_pixel(config, prev_row, current_row, x) {
                Ok(value) => value,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            *dst = value;
            if let Some(cleanup) = cleanup.as_mut() {
                cleanup[y * width + x] = value;
            }
        }
    });
    result?;
    if let (Some(config), Some(cleanup)) = (config.cleanup, cleanup) {
        cleanup_motion_rows(config, width, height, &cleanup, dst)?;
    }
    Ok(())
}

pub(crate) fn difference_fast_row(
    config: FrameDifferenceConfig,
    prev_row: LumaRow<'_>,
    current_row: LumaRow<'_>,
    dst_row: &mut eidos_core::VisibleRowMut<'_>,
) -> Option<()> {
    let width = prev_row.width();
    let dst = dst_row.data().get_mut(..width)?;
    if matches!(
        (prev_row.kind(), current_row.kind()),
        (
            LumaSourceKind::Native | LumaSourceKind::Nv12,
            LumaSourceKind::Native | LumaSourceKind::Nv12
        )
    ) {
        let prev = prev_row.data().get(..width)?;
        let current = current_row.data().get(..width)?;
        difference_native_slices(config, prev, current, dst);
        return Some(());
    }
    if matches!(
        (prev_row.kind(), current_row.kind()),
        (LumaSourceKind::Yuyv, LumaSourceKind::Yuyv)
    ) {
        let prev = prev_row.data().get(..width.saturating_mul(2))?;
        let current = current_row.data().get(..width.saturating_mul(2))?;
        difference_yuyv_slices(config, prev, current, dst);
        return Some(());
    }
    if let (
        LumaSourceKind::PackedColor(prev_channels),
        LumaSourceKind::PackedColor(current_channels),
    ) = (prev_row.kind(), current_row.kind())
    {
        let prev_bpp = prev_channels.bytes_per_pixel();
        let current_bpp = current_channels.bytes_per_pixel();
        let prev = prev_row.data().get(..width.saturating_mul(prev_bpp))?;
        let current = current_row
            .data()
            .get(..width.saturating_mul(current_bpp))?;
        difference_packed_slices(config, prev, prev_channels, current, current_channels, dst);
        return Some(());
    }
    None
}

pub(crate) fn difference_packed_slices(
    config: FrameDifferenceConfig,
    prev: &[u8],
    prev_channels: PackedChannels,
    current: &[u8],
    current_channels: PackedChannels,
    dst: &mut [u8],
) {
    if prev_channels == current_channels {
        match prev_channels {
            PackedChannels::Rgb => {
                difference_packed_same_layout::<3, 0, 1, 2>(config, prev, current, dst);
                return;
            }
            PackedChannels::Bgr => {
                difference_packed_same_layout::<3, 2, 1, 0>(config, prev, current, dst);
                return;
            }
            PackedChannels::Rgba => {
                difference_packed_same_layout::<4, 0, 1, 2>(config, prev, current, dst);
                return;
            }
            PackedChannels::Bgra => {
                difference_packed_same_layout::<4, 2, 1, 0>(config, prev, current, dst);
                return;
            }
        }
    }
    let prev_bpp = prev_channels.bytes_per_pixel();
    let current_bpp = current_channels.bytes_per_pixel();
    let prev_offsets = packed_rgb_offsets(prev_channels);
    let current_offsets = packed_rgb_offsets(current_channels);
    match config.mode {
        DifferenceMode::Absolute => {
            for ((prev, current), dst) in prev
                .chunks_exact(prev_bpp)
                .zip(current.chunks_exact(current_bpp))
                .zip(dst.iter_mut())
            {
                let prev = packed_luma_fast(prev, prev_offsets);
                let current = packed_luma_fast(current, current_offsets);
                *dst = mask_if_gt(current.abs_diff(prev), config.threshold);
            }
        }
        DifferenceMode::CurrentBrighter => {
            for ((prev, current), dst) in prev
                .chunks_exact(prev_bpp)
                .zip(current.chunks_exact(current_bpp))
                .zip(dst.iter_mut())
            {
                let prev = packed_luma_fast(prev, prev_offsets);
                let current = packed_luma_fast(current, current_offsets);
                *dst = mask_if_gt(current.saturating_sub(prev), config.threshold);
            }
        }
        DifferenceMode::CurrentDarker => {
            for ((prev, current), dst) in prev
                .chunks_exact(prev_bpp)
                .zip(current.chunks_exact(current_bpp))
                .zip(dst.iter_mut())
            {
                let prev = packed_luma_fast(prev, prev_offsets);
                let current = packed_luma_fast(current, current_offsets);
                *dst = mask_if_gt(prev.saturating_sub(current), config.threshold);
            }
        }
    }
}

pub(crate) fn difference_packed_same_layout<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    config: FrameDifferenceConfig,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    match config.mode {
        DifferenceMode::Absolute => {
            for ((prev, current), dst) in prev
                .chunks_exact(BPP)
                .zip(current.chunks_exact(BPP))
                .zip(dst.iter_mut())
            {
                let prev = packed_luma_rgb(prev[R], prev[G], prev[B]);
                let current = packed_luma_rgb(current[R], current[G], current[B]);
                *dst = mask_if_gt(current.abs_diff(prev), config.threshold);
            }
        }
        DifferenceMode::CurrentBrighter => {
            for ((prev, current), dst) in prev
                .chunks_exact(BPP)
                .zip(current.chunks_exact(BPP))
                .zip(dst.iter_mut())
            {
                let prev = packed_luma_rgb(prev[R], prev[G], prev[B]);
                let current = packed_luma_rgb(current[R], current[G], current[B]);
                *dst = mask_if_gt(current.saturating_sub(prev), config.threshold);
            }
        }
        DifferenceMode::CurrentDarker => {
            for ((prev, current), dst) in prev
                .chunks_exact(BPP)
                .zip(current.chunks_exact(BPP))
                .zip(dst.iter_mut())
            {
                let prev = packed_luma_rgb(prev[R], prev[G], prev[B]);
                let current = packed_luma_rgb(current[R], current[G], current[B]);
                *dst = mask_if_gt(prev.saturating_sub(current), config.threshold);
            }
        }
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

#[inline(always)]
pub(crate) fn mask_if_gt(value: u8, threshold: u8) -> u8 {
    0u8.wrapping_sub((value > threshold) as u8)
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
