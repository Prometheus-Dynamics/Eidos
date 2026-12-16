#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

use super::compute_tile_mean_backgrounds;
use crate::EidosResult;
#[cfg(target_arch = "aarch64")]
use core::arch::aarch64 as neon_arch;
use eidos_core::FrameLeaseCompat as _;
use eidos_core::{EidosError, MaskFrame};
#[cfg(target_arch = "arm")]
use eidos_frame::armv7::neon as neon_arch;
use neon_arch::{
    vaddlv_u16, vaddlvq_u16, vcleq_u8, vdup_n_u8, vdup_n_u16, vdupq_n_u8, vdupq_n_u16, vld1_u8,
    vld1q_u8, vmax_u8, vmaxq_u8, vmaxv_u8, vmaxvq_u8, vmin_u8, vminq_u8, vminv_u8, vminvq_u8,
    vpadal_u8, vpadalq_u8, vst1q_u8,
};

#[allow(clippy::too_many_arguments)]
pub(crate) fn threshold_tile_mean_to_mask(
    raw: &[u8],
    width: usize,
    height: usize,
    tile: usize,
    radius: usize,
    threshold: u8,
    min_range: u8,
    dst: &mut MaskFrame,
    tile_means: &mut [u32],
    tile_backgrounds: &mut [u32],
    tile_ranges: &mut [u8],
) -> EidosResult<()> {
    unsafe {
        threshold_tile_mean_to_mask_neon(
            raw,
            width,
            height,
            tile,
            radius,
            threshold,
            min_range,
            dst,
            tile_means,
            tile_backgrounds,
            tile_ranges,
        )
    }
}

#[allow(clippy::too_many_arguments)]
unsafe fn threshold_tile_mean_to_mask_neon(
    raw: &[u8],
    width: usize,
    height: usize,
    tile: usize,
    radius: usize,
    threshold: u8,
    min_range: u8,
    dst: &mut MaskFrame,
    tile_means: &mut [u32],
    tile_backgrounds: &mut [u32],
    tile_ranges: &mut [u8],
) -> EidosResult<()> {
    let tile_width = width.div_ceil(tile);
    let tile_height = height.div_ceil(tile);
    for ty in 0..tile_height {
        let y0 = ty * tile;
        let y1 = y0.saturating_add(tile).min(height);
        for tx in 0..tile_width {
            let x0 = tx * tile;
            let x1 = x0.saturating_add(tile).min(width);
            let mut sum = 0u32;
            let mut tile_min = u8::MAX;
            let mut tile_max = 0u8;
            let count = (y1 - y0).saturating_mul(x1 - x0) as u32;
            let mut x = x0;
            while x + 16 <= x1 {
                let mut sum_acc = vdupq_n_u16(0);
                let mut min_acc = vdupq_n_u8(u8::MAX);
                let mut max_acc = vdupq_n_u8(0);
                for y in y0..y1 {
                    let row = y * width;
                    let v = vld1q_u8(raw.as_ptr().add(row + x));
                    sum_acc = vpadalq_u8(sum_acc, v);
                    min_acc = vminq_u8(min_acc, v);
                    max_acc = vmaxq_u8(max_acc, v);
                }
                sum = sum.saturating_add(vaddlvq_u16(sum_acc));
                tile_min = tile_min.min(vminvq_u8(min_acc));
                tile_max = tile_max.max(vmaxvq_u8(max_acc));
                x += 16;
            }
            while x + 8 <= x1 {
                let mut sum_acc = vdup_n_u16(0);
                let mut min_acc = vdup_n_u8(u8::MAX);
                let mut max_acc = vdup_n_u8(0);
                for y in y0..y1 {
                    let row = y * width;
                    let v = vld1_u8(raw.as_ptr().add(row + x));
                    sum_acc = vpadal_u8(sum_acc, v);
                    min_acc = vmin_u8(min_acc, v);
                    max_acc = vmax_u8(max_acc, v);
                }
                sum = sum.saturating_add(vaddlv_u16(sum_acc));
                tile_min = tile_min.min(vminv_u8(min_acc));
                tile_max = tile_max.max(vmaxv_u8(max_acc));
                x += 8;
            }
            if x < x1 {
                for y in y0..y1 {
                    let row = y * width;
                    let mut tail_x = x;
                    while tail_x < x1 {
                        let value = raw[row + tail_x];
                        sum = sum.saturating_add(u32::from(value));
                        tile_min = tile_min.min(value);
                        tile_max = tile_max.max(value);
                        tail_x += 1;
                    }
                }
            }
            let index = ty * tile_width + tx;
            tile_means[index] = (sum + count / 2) / count.max(1);
            tile_ranges[index] = tile_max.saturating_sub(tile_min);
        }
    }
    compute_tile_mean_backgrounds(width, height, tile, radius, tile_means, tile_backgrounds);

    let mutability = dst.as_frame().mutability();
    let mut write = dst
        .as_frame_mut()
        .write()
        .ok_or(EidosError::FrameNotWritable { mutability })?;
    let plane = write.plane(0).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "destination mask has no writable plane",
    })?;
    let stride = plane.stride;
    let data = plane.data;
    for ty in 0..tile_height {
        let y0 = ty * tile;
        let y1 = y0.saturating_add(tile).min(height);
        for tx in 0..tile_width {
            let index = ty * tile_width + tx;
            let bg = tile_backgrounds[index];
            let x0 = tx * tile;
            let x1 = x0.saturating_add(tile).min(width);
            if tile_ranges[index] < min_range || bg < u32::from(threshold) {
                for y in y0..y1 {
                    core::ptr::write_bytes(data.as_mut_ptr().add(y * stride + x0), 0, x1 - x0);
                }
                continue;
            }
            let cutoff = (bg - u32::from(threshold)) as u8;
            let cutv = vdupq_n_u8(cutoff);
            for y in y0..y1 {
                let src_row = y * width;
                let dst_row = y * stride;
                let mut x = x0;
                while x + 16 <= x1 {
                    let v = vld1q_u8(raw.as_ptr().add(src_row + x));
                    let mask = vcleq_u8(v, cutv);
                    vst1q_u8(data.as_mut_ptr().add(dst_row + x), mask);
                    x += 16;
                }
                while x < x1 {
                    data[dst_row + x] = if raw[src_row + x] <= cutoff { 255 } else { 0 };
                    x += 1;
                }
            }
        }
    }
    Ok(())
}
