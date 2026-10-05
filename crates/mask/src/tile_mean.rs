use crate::EidosResult;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{EidosError, MaskFrame};

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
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
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        tile_mean_neon::threshold_tile_mean_to_mask(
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
    #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
    {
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

#[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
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

    let mut planes = dst.as_frame_mut().planes_mut();
    let plane = planes
        .get_mut(0)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "destination mask has no writable plane",
        })?;
    let stride = plane.stride();
    let data = plane.data();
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
mod tests {
    use super::*;
    use crate::byte_mask_frame;

    fn fill_mask(mask: &mut MaskFrame, value: u8) {
        let mut planes = mask.as_frame_mut().planes_mut();
        let plane = planes.get_mut(0).expect("mask plane");
        plane.data().fill(value);
    }

    fn visible_mask_bytes(mask: &MaskFrame, width: usize, height: usize) -> Vec<u8> {
        let plane = mask.as_frame().planes().pop().expect("mask plane");
        let mut out = Vec::with_capacity(width.saturating_mul(height));
        for y in 0..height {
            let start = y * plane.stride();
            out.extend_from_slice(&plane.data()[start..start + width]);
        }
        out
    }

    #[test]
    fn scratch_path_overwrites_stale_destination_without_extra_clear() {
        let width = 5;
        let height = 3;
        let raw = [
            0, 8, 9, 50, 90, //
            20, 40, 60, 70, 80, //
            7, 6, 30, 1, 100,
        ];
        let config = TileMeanMaskConfig {
            tile: 2,
            radius: 0,
            threshold: 10,
            min_range: 1,
        };
        let mut mask = byte_mask_frame(width, height).expect("mask");
        fill_mask(&mut mask, 0xA5);
        let mut scratch = TileMeanMaskScratch::default();

        threshold_tile_mean_to_mask_with_scratch(
            &raw,
            width,
            height,
            config,
            &mut mask,
            &mut scratch,
        )
        .expect("tile mean mask");

        assert_eq!(
            visible_mask_bytes(&mask, width, height),
            vec![
                255, 0, 255, 0, 0, //
                0, 0, 0, 0, 0, //
                0, 0, 0, 255, 0,
            ]
        );
    }

    #[test]
    fn public_wrapper_matches_reused_scratch_path() {
        let width = 5;
        let height = 3;
        let raw = [
            0, 8, 9, 50, 90, //
            20, 40, 60, 70, 80, //
            7, 6, 30, 1, 100,
        ];
        let config = TileMeanMaskConfig {
            tile: 2,
            radius: 0,
            threshold: 10,
            min_range: 1,
        };
        let mut wrapper_mask = byte_mask_frame(width, height).expect("wrapper mask");
        let mut scratch_mask = byte_mask_frame(width, height).expect("scratch mask");
        fill_mask(&mut wrapper_mask, 0xA5);
        fill_mask(&mut scratch_mask, 0x5A);
        let mut scratch = TileMeanMaskScratch::default();
        scratch.reserve_for_frame(width, height, config.tile);
        let capacity_bytes = scratch.capacity_bytes();

        threshold_tile_mean_to_mask(&raw, width, height, config, &mut wrapper_mask)
            .expect("wrapper tile mean mask");
        threshold_tile_mean_to_mask_with_scratch(
            &raw,
            width,
            height,
            config,
            &mut scratch_mask,
            &mut scratch,
        )
        .expect("scratch tile mean mask");

        assert_eq!(
            visible_mask_bytes(&wrapper_mask, width, height),
            visible_mask_bytes(&scratch_mask, width, height)
        );
        assert_eq!(scratch.capacity_bytes(), capacity_bytes);
    }
}
