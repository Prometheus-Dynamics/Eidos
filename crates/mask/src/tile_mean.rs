use crate::EidosResult;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{EidosError, MaskFrame};

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
mod tile_mean_neon;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TileMeanMaskConfig {
    pub tile: usize,
    pub radius: usize,
    pub threshold: u8,
    pub min_range: u8,
}

impl Default for TileMeanMaskConfig {
    fn default() -> Self {
        Self {
            tile: 32,
            radius: 1,
            threshold: 8,
            min_range: 12,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TileMeanMaskScratch {
    tile_means: Vec<u32>,
    tile_backgrounds: Vec<u32>,
    tile_ranges: Vec<u8>,
}

impl TileMeanMaskScratch {
    pub fn reserve_for_frame(&mut self, width: usize, height: usize, tile: usize) {
        let tile = tile.max(1);
        let tile_count = width.div_ceil(tile).saturating_mul(height.div_ceil(tile));
        self.tile_means
            .reserve(tile_count.saturating_sub(self.tile_means.len()));
        self.tile_backgrounds
            .reserve(tile_count.saturating_sub(self.tile_backgrounds.len()));
        self.tile_ranges
            .reserve(tile_count.saturating_sub(self.tile_ranges.len()));
    }

    pub fn capacity_bytes(&self) -> usize {
        self.tile_means
            .capacity()
            .saturating_mul(core::mem::size_of::<u32>())
            .saturating_add(
                self.tile_backgrounds
                    .capacity()
                    .saturating_mul(core::mem::size_of::<u32>()),
            )
            .saturating_add(self.tile_ranges.capacity())
    }

    fn resize_for_tile_count(&mut self, tile_count: usize) {
        self.tile_means.resize(tile_count, 0);
        self.tile_backgrounds.resize(tile_count, 0);
        self.tile_ranges.resize(tile_count, 0);
    }
}

pub fn threshold_tile_mean_to_mask(
    raw: &[u8],
    width: usize,
    height: usize,
    config: TileMeanMaskConfig,
    dst: &mut MaskFrame,
) -> EidosResult<()> {
    let mut scratch = TileMeanMaskScratch::default();
    threshold_tile_mean_to_mask_with_scratch(raw, width, height, config, dst, &mut scratch)
}

pub fn threshold_tile_mean_to_mask_with_scratch(
    raw: &[u8],
    width: usize,
    height: usize,
    config: TileMeanMaskConfig,
    dst: &mut MaskFrame,
    scratch: &mut TileMeanMaskScratch,
) -> EidosResult<()> {
    if raw.len() < width.saturating_mul(height) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "tile-mean mask input is smaller than frame dimensions",
        });
    }
    let shape = dst.as_frame().plane_shape(0)?;
    if shape.width != width || shape.height != height {
        return Err(EidosError::IncompatibleFrames {
            reason: "tile-mean mask dimensions do not match input",
        });
    }
    let tile = config.tile.max(1);
    let tile_width = width.div_ceil(tile);
    let tile_height = height.div_ceil(tile);
    let tile_count = tile_width.saturating_mul(tile_height);
    scratch.resize_for_tile_count(tile_count);
    let tile_means = &mut scratch.tile_means[..tile_count];
    let tile_backgrounds = &mut scratch.tile_backgrounds[..tile_count];
    let tile_ranges = &mut scratch.tile_ranges[..tile_count];
    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    if eidos_frame::neon_ready() {
        return tile_mean_neon::threshold_tile_mean_to_mask(
            raw,
            width,
            height,
            tile,
            config.radius,
            config.threshold,
            config.min_range,
            dst,
            tile_means,
            tile_backgrounds,
            tile_ranges,
        );
    }
    threshold_tile_mean_to_mask_scalar(
        raw,
        width,
        height,
        tile,
        config.radius,
        config.threshold,
        config.min_range,
        dst,
        tile_means,
        tile_backgrounds,
        tile_ranges,
    )
}

pub(crate) fn compute_tile_mean_backgrounds(
    width: usize,
    height: usize,
    tile: usize,
    radius: usize,
    tile_means: &[u32],
    tile_backgrounds: &mut [u32],
) {
    let tile_width = width.div_ceil(tile);
    let tile_height = height.div_ceil(tile);
    for ty in 0..tile_height {
        let y0 = ty.saturating_sub(radius);
        let y1 = (ty + radius).min(tile_height.saturating_sub(1));
        for tx in 0..tile_width {
            let x0 = tx.saturating_sub(radius);
            let x1 = (tx + radius).min(tile_width.saturating_sub(1));
            let mut sum = 0u32;
            let mut count = 0u32;
            for yy in y0..=y1 {
                let row = yy * tile_width;
                for xx in x0..=x1 {
                    sum = sum.saturating_add(tile_means[row + xx]);
                    count += 1;
                }
            }
            tile_backgrounds[ty * tile_width + tx] = (sum + count / 2) / count.max(1);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn threshold_tile_mean_to_mask_scalar(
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
            let mut count = 0u32;
            let mut tile_min = u8::MAX;
            let mut tile_max = 0u8;
            for y in y0..y1 {
                let row = y * width;
                for x in x0..x1 {
                    let value = raw[row + x];
                    sum = sum.saturating_add(u32::from(value));
                    count += 1;
                    tile_min = tile_min.min(value);
                    tile_max = tile_max.max(value);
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
                    let dst_row = y * stride;
                    data[dst_row + x0..dst_row + x1].fill(0);
                }
                continue;
            }
            let cutoff = (bg - u32::from(threshold)) as u8;
            for y in y0..y1 {
                let src_row = y * width;
                let dst_row = y * stride;
                for x in x0..x1 {
                    data[dst_row + x] = if raw[src_row + x] <= cutoff { 255 } else { 0 };
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {}
