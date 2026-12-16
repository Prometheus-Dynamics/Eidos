use super::{
    CLAHE_FULL_SCAN_TILE_PIXELS, CLAHE_HISTOGRAM_SCAN_THRESHOLD, CLAHE_SMALL_EQUALIZE_TABLE,
    CLAHE_SMALL_TOTAL_MAX, ClaheStageTimings,
};
use crate::EidosResult;
use eidos_core::EidosError;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ClaheTile {
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
}

impl ClaheTile {
    pub(super) const fn new(x0: usize, y0: usize, x1: usize, y1: usize) -> Self {
        Self { x0, y0, x1, y1 }
    }

    pub(super) fn is_8x8(self) -> bool {
        self.width() == 8 && self.height() == 8
    }

    pub(super) fn area_pixels_u32(self) -> u32 {
        (self.width() * self.height()) as u32
    }

    fn width(self) -> usize {
        self.x1 - self.x0
    }

    fn height(self) -> usize {
        self.y1 - self.y0
    }

    fn row_start(self, y: usize, stride: usize) -> usize {
        y * stride + self.x0
    }
}

pub(super) fn build_tile_histogram_64(
    data: &[u8],
    stride: usize,
    tile: ClaheTile,
    histogram: &mut [u32; 64],
    touched_bins: &mut Vec<u8>,
) -> EidosResult<()> {
    touched_bins.clear();
    let tile_width = tile.width();
    for y in tile.y0..tile.y1 {
        let row_start = tile.row_start(y, stride);
        let row = data.get(row_start..row_start + tile_width).ok_or(
            EidosError::InvalidFrameDescriptor {
                reason: "CLAHE 64-bin tile source row is outside frame data",
            },
        )?;
        for value in row {
            touch_histogram_64_bin(*value, histogram, touched_bins);
        }
    }
    Ok(())
}

pub(super) fn build_tile_histogram_64_8x8(
    data: &[u8],
    stride: usize,
    tile: ClaheTile,
    histogram: &mut [u32; 64],
    touched_bins: &mut Vec<u8>,
) -> EidosResult<()> {
    debug_assert!(tile.is_8x8());
    let end = tile
        .y0
        .saturating_add(7)
        .saturating_mul(stride)
        .saturating_add(tile.x0)
        .saturating_add(8);
    if end > data.len() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "CLAHE 64-bin 8x8 tile source is outside frame data",
        });
    }
    touched_bins.clear();
    for y in tile.y0..tile.y0 + 8 {
        let start = tile.row_start(y, stride);
        accumulate_histogram_64_row_8(&data[start..start + 8], histogram, touched_bins);
    }
    Ok(())
}

#[inline(always)]
fn accumulate_histogram_64_row_8(
    row: &[u8],
    histogram: &mut [u32; 64],
    touched_bins: &mut Vec<u8>,
) {
    debug_assert_eq!(row.len(), 8);
    touch_histogram_64_bin(row[0], histogram, touched_bins);
    touch_histogram_64_bin(row[1], histogram, touched_bins);
    touch_histogram_64_bin(row[2], histogram, touched_bins);
    touch_histogram_64_bin(row[3], histogram, touched_bins);
    touch_histogram_64_bin(row[4], histogram, touched_bins);
    touch_histogram_64_bin(row[5], histogram, touched_bins);
    touch_histogram_64_bin(row[6], histogram, touched_bins);
    touch_histogram_64_bin(row[7], histogram, touched_bins);
}

#[inline(always)]
fn touch_histogram_64_bin(value: u8, histogram: &mut [u32; 64], touched_bins: &mut Vec<u8>) {
    let bin = value >> 2;
    let count = &mut histogram[bin as usize];
    if *count == 0 {
        touched_bins.push(bin);
    }
    *count += 1;
}

pub(super) fn build_touched_equalize_table_64(
    histogram: &[u32; 64],
    touched_bins: &mut [u8],
    total: u32,
    clip_limit: u32,
    table: &mut [u8; 64],
) -> bool {
    if touched_bins.is_empty() {
        return false;
    }
    touched_bins.sort_unstable();
    if total == 0 {
        return false;
    }
    let mut excess = 0u32;
    let mut clipped_sum = 0u32;
    for bin in touched_bins.iter() {
        let count = histogram[*bin as usize];
        let clipped = if clip_limit == 0 {
            count
        } else {
            count.min(clip_limit)
        };
        clipped_sum += clipped;
        if clip_limit != 0 && count > clip_limit {
            excess += count - clip_limit;
        }
    }

    let add_each = excess / 64;
    let remainder = excess % 64;
    // The redistributed CDF at the darkest occupied bin, so that bin maps
    // to 0 with or without clipping.
    let first = usize::from(touched_bins[0]);
    let cdf_min = redistributed_cdf(add_each, remainder, 0, first + 1)
        + clipped_count(histogram[first], clip_limit);
    if cdf_min == total {
        for bin in touched_bins.iter().copied() {
            write_clahe_64_table_bin_identity(table, bin);
        }
        return false;
    }

    let denominator = total - cdf_min;
    let mut cdf = 0u32;
    let mut previous_bin = 0usize;
    let mut changed = false;
    for bin in touched_bins.iter().copied() {
        let bin_index = bin as usize;
        cdf += redistributed_cdf(add_each, remainder, previous_bin, bin_index);
        let count = if clip_limit == 0 {
            histogram[bin_index]
        } else {
            histogram[bin_index].min(clip_limit)
        };
        cdf += count + add_each + u32::from((bin_index as u32) < remainder);
        debug_assert!(cdf >= cdf_min);
        let value = equalized_value(cdf - cdf_min, denominator);
        changed |= write_clahe_64_table_bin(table, bin, value);
        previous_bin = bin_index + 1;
    }
    debug_assert_eq!(clipped_sum + excess, total);
    changed
}

fn write_clahe_64_table_bin(table: &mut [u8; 64], bin: u8, value: u8) -> bool {
    let bin = usize::from(bin);
    table[bin] = value;
    true
}

fn write_clahe_64_table_bin_identity(table: &mut [u8; 64], bin: u8) {
    let bin = usize::from(bin);
    table[bin] = (bin * 4) as u8;
}

pub(super) fn clear_touched_histogram_64(histogram: &mut [u32; 64], touched_bins: &[u8]) {
    for bin in touched_bins {
        histogram[*bin as usize] = 0;
    }
}

pub(super) fn apply_tile_table_64(
    data: &mut [u8],
    stride: usize,
    tile: ClaheTile,
    table: &[u8; 64],
) -> EidosResult<()> {
    let tile_width = tile.width();
    for y in tile.y0..tile.y1 {
        let row_start = tile.row_start(y, stride);
        let row = data.get_mut(row_start..row_start + tile_width).ok_or(
            EidosError::InvalidFrameDescriptor {
                reason: "CLAHE 64-bin tile destination row is outside frame data",
            },
        )?;
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        if super::rvv::map_row(row, table, 2) {
            continue;
        }
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        if super::neon::map_row(row, table, 2) {
            continue;
        }
        for value in row {
            *value = table[(*value >> 2) as usize];
        }
    }
    Ok(())
}

pub(super) fn apply_tile_table_64_8x8(
    data: &mut [u8],
    stride: usize,
    tile: ClaheTile,
    table: &[u8; 64],
) -> EidosResult<()> {
    debug_assert!(tile.is_8x8());
    let end = tile
        .y0
        .saturating_add(7)
        .saturating_mul(stride)
        .saturating_add(tile.x0)
        .saturating_add(8);
    if end > data.len() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "CLAHE 64-bin 8x8 tile destination is outside frame data",
        });
    }
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if eidos_frame::rvv::available() {
        for y in tile.y0..tile.y0 + 8 {
            let start = tile.row_start(y, stride);
            super::rvv::map_row(&mut data[start..start + 8], table, 2);
        }
        return Ok(());
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if super::neon::available() {
        for y in tile.y0..tile.y0 + 8 {
            let start = tile.row_start(y, stride);
            super::neon::map_row(&mut data[start..start + 8], table, 2);
        }
        return Ok(());
    }
    for y in tile.y0..tile.y0 + 8 {
        let start = tile.row_start(y, stride);
        apply_table_64_row_8(&mut data[start..start + 8], table);
    }
    Ok(())
}

#[inline(always)]
fn apply_table_64_row_8(row: &mut [u8], table: &[u8; 64]) {
    debug_assert_eq!(row.len(), 8);
    row[0] = table[(row[0] >> 2) as usize];
    row[1] = table[(row[1] >> 2) as usize];
    row[2] = table[(row[2] >> 2) as usize];
    row[3] = table[(row[3] >> 2) as usize];
    row[4] = table[(row[4] >> 2) as usize];
    row[5] = table[(row[5] >> 2) as usize];
    row[6] = table[(row[6] >> 2) as usize];
    row[7] = table[(row[7] >> 2) as usize];
}

pub(super) fn build_tile_histogram_8x8(
    data: &[u8],
    stride: usize,
    tile: ClaheTile,
    histogram: &mut [u32; 256],
    touched_bins: &mut Vec<u8>,
) -> EidosResult<()> {
    debug_assert!(tile.is_8x8());
    let end = tile
        .y0
        .saturating_add(7)
        .saturating_mul(stride)
        .saturating_add(tile.x0)
        .saturating_add(8);
    if end > data.len() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "CLAHE 8x8 tile source is outside frame data",
        });
    }
    touched_bins.clear();
    for y in tile.y0..tile.y0 + 8 {
        let start = tile.row_start(y, stride);
        accumulate_histogram_row_8(&data[start..start + 8], histogram, touched_bins);
    }
    Ok(())
}

pub(super) fn build_tile_histogram(
    data: &[u8],
    stride: usize,
    tile: ClaheTile,
    histogram: &mut [u32; 256],
    touched_bins: &mut Vec<u8>,
) -> EidosResult<()> {
    touched_bins.clear();
    let full_scan = tile.width().saturating_mul(tile.height()) >= CLAHE_FULL_SCAN_TILE_PIXELS;
    let tile_width = tile.width();
    for y in tile.y0..tile.y1 {
        let row_start = tile.row_start(y, stride);
        let row = data.get(row_start..row_start + tile_width).ok_or(
            EidosError::InvalidFrameDescriptor {
                reason: "CLAHE tile source row is outside frame data",
            },
        )?;
        if full_scan {
            accumulate_histogram_row_full_scan(row, histogram);
        } else {
            accumulate_histogram_row(row, histogram, touched_bins);
        }
    }
    if full_scan {
        collect_touched_bins_from_histogram(histogram, touched_bins);
    }
    Ok(())
}

#[inline(always)]
fn accumulate_histogram_row(row: &[u8], histogram: &mut [u32; 256], touched_bins: &mut Vec<u8>) {
    for value in row {
        touch_histogram_bin(*value, histogram, touched_bins);
    }
}

#[inline(always)]
fn accumulate_histogram_row_full_scan(row: &[u8], histogram: &mut [u32; 256]) {
    for value in row {
        histogram[*value as usize] += 1;
    }
}

#[inline(always)]
fn accumulate_histogram_row_8(row: &[u8], histogram: &mut [u32; 256], touched_bins: &mut Vec<u8>) {
    debug_assert_eq!(row.len(), 8);
    touch_histogram_bin(row[0], histogram, touched_bins);
    touch_histogram_bin(row[1], histogram, touched_bins);
    touch_histogram_bin(row[2], histogram, touched_bins);
    touch_histogram_bin(row[3], histogram, touched_bins);
    touch_histogram_bin(row[4], histogram, touched_bins);
    touch_histogram_bin(row[5], histogram, touched_bins);
    touch_histogram_bin(row[6], histogram, touched_bins);
    touch_histogram_bin(row[7], histogram, touched_bins);
}

#[inline(always)]
fn touch_histogram_bin(value: u8, histogram: &mut [u32; 256], touched_bins: &mut Vec<u8>) {
    let count = &mut histogram[value as usize];
    if *count == 0 {
        touched_bins.push(value);
    }
    *count += 1;
}

fn collect_touched_bins_from_histogram(histogram: &[u32; 256], touched_bins: &mut Vec<u8>) {
    touched_bins.clear();
    for (bin, count) in histogram.iter().copied().enumerate() {
        if count != 0 {
            touched_bins.push(bin as u8);
        }
    }
}

pub(super) fn build_touched_equalize_table(
    histogram: &[u32; 256],
    touched_bins: &mut [u8],
    total: u32,
    clip_limit: u32,
    table: &mut [u8; 256],
    timings: &mut ClaheStageTimings,
    collect_stage_timings: bool,
) -> bool {
    if touched_bins.is_empty() {
        return false;
    }
    let stage = collect_stage_timings.then(Instant::now);
    let scan_histogram = touched_bins.len() >= CLAHE_HISTOGRAM_SCAN_THRESHOLD;
    if !scan_histogram {
        touched_bins.sort_unstable();
    }
    if total == 0 {
        if let Some(stage) = stage {
            timings.clip_ns = timings.clip_ns.saturating_add(stage.elapsed().as_nanos());
        }
        return false;
    }

    let mut excess = 0u32;
    let mut clipped_sum = 0u32;
    for bin in touched_bins.iter() {
        let count = histogram[*bin as usize];
        let clipped = if clip_limit == 0 {
            count
        } else {
            count.min(clip_limit)
        };
        clipped_sum += clipped;
        if clip_limit != 0 && count > clip_limit {
            excess += count - clip_limit;
        }
    }

    let add_each = excess / 256;
    let remainder = excess % 256;
    // The redistributed CDF at the darkest occupied bin, so that bin maps
    // to 0 with or without clipping.
    let first = if scan_histogram {
        histogram.iter().position(|count| *count != 0).unwrap_or(0)
    } else {
        usize::from(touched_bins[0])
    };
    let cdf_min = redistributed_cdf(add_each, remainder, 0, first + 1)
        + clipped_count(histogram[first], clip_limit);
    if let Some(stage) = stage {
        timings.clip_ns = timings.clip_ns.saturating_add(stage.elapsed().as_nanos());
    }

    if cdf_min == total {
        let stage = collect_stage_timings.then(Instant::now);
        for bin in touched_bins.iter().copied() {
            table[bin as usize] = bin;
        }
        if let Some(stage) = stage {
            timings.redistribute_ns = timings
                .redistribute_ns
                .saturating_add(stage.elapsed().as_nanos());
        }
        return false;
    }

    let stage = collect_stage_timings.then(Instant::now);
    let denominator = total - cdf_min;
    let mut cdf = 0u32;
    let mut changed = false;
    if excess == 0 {
        if let Some(normalize_row) = small_equalize_row(denominator) {
            if scan_histogram {
                for (bin_index, count) in histogram.iter().copied().enumerate() {
                    if count == 0 {
                        continue;
                    }
                    write_equalized_bin_unclipped_small(
                        table,
                        normalize_row,
                        count,
                        cdf_min,
                        &mut cdf,
                        bin_index,
                        &mut changed,
                    );
                }
            } else {
                for bin in touched_bins.iter().copied() {
                    let bin_index = bin as usize;
                    write_equalized_bin_unclipped_small(
                        table,
                        normalize_row,
                        histogram[bin_index],
                        cdf_min,
                        &mut cdf,
                        bin_index,
                        &mut changed,
                    );
                }
            }
        } else if scan_histogram {
            for (bin_index, count) in histogram.iter().copied().enumerate() {
                if count == 0 {
                    continue;
                }
                write_equalized_bin_unclipped(
                    table,
                    count,
                    cdf_min,
                    denominator,
                    &mut cdf,
                    bin_index,
                    &mut changed,
                );
            }
        } else {
            for bin in touched_bins.iter().copied() {
                let bin_index = bin as usize;
                write_equalized_bin_unclipped(
                    table,
                    histogram[bin_index],
                    cdf_min,
                    denominator,
                    &mut cdf,
                    bin_index,
                    &mut changed,
                );
            }
        }
    } else {
        let mut previous_bin = 0usize;
        if scan_histogram {
            for bin_index in 0..histogram.len() {
                if histogram[bin_index] == 0 {
                    continue;
                }
                write_equalized_bin(
                    histogram,
                    table,
                    clip_limit,
                    add_each,
                    remainder,
                    cdf_min,
                    denominator,
                    &mut cdf,
                    &mut previous_bin,
                    bin_index,
                    &mut changed,
                );
            }
        } else {
            for bin in touched_bins.iter().copied() {
                write_equalized_bin(
                    histogram,
                    table,
                    clip_limit,
                    add_each,
                    remainder,
                    cdf_min,
                    denominator,
                    &mut cdf,
                    &mut previous_bin,
                    bin as usize,
                    &mut changed,
                );
            }
        }
    }
    if let Some(stage) = stage {
        timings.redistribute_ns = timings
            .redistribute_ns
            .saturating_add(stage.elapsed().as_nanos());
    }

    debug_assert_eq!(clipped_sum + excess, total);
    changed
}

#[inline(always)]
fn small_equalize_row(denominator: u32) -> Option<&'static [u8; CLAHE_SMALL_TOTAL_MAX + 1]> {
    if denominator as usize <= CLAHE_SMALL_TOTAL_MAX {
        Some(&CLAHE_SMALL_EQUALIZE_TABLE[denominator as usize])
    } else {
        None
    }
}

#[allow(clippy::too_many_arguments)]
#[inline(always)]
fn write_equalized_bin(
    histogram: &[u32; 256],
    table: &mut [u8; 256],
    clip_limit: u32,
    add_each: u32,
    remainder: u32,
    cdf_min: u32,
    denominator: u32,
    cdf: &mut u32,
    previous_bin: &mut usize,
    bin_index: usize,
    changed: &mut bool,
) {
    *cdf += redistributed_cdf(add_each, remainder, *previous_bin, bin_index);
    let count = if clip_limit == 0 {
        histogram[bin_index]
    } else {
        histogram[bin_index].min(clip_limit)
    };
    *cdf += count + add_each + u32::from((bin_index as u32) < remainder);
    debug_assert!(*cdf >= cdf_min);
    let value = equalized_value(*cdf - cdf_min, denominator);
    *changed |= value != bin_index as u8;
    table[bin_index] = value;
    *previous_bin = bin_index + 1;
}

#[inline(always)]
fn write_equalized_bin_unclipped(
    table: &mut [u8; 256],
    count: u32,
    cdf_min: u32,
    denominator: u32,
    cdf: &mut u32,
    bin_index: usize,
    changed: &mut bool,
) {
    *cdf += count;
    debug_assert!(*cdf >= cdf_min);
    let value = equalized_value(*cdf - cdf_min, denominator);
    *changed |= value != bin_index as u8;
    table[bin_index] = value;
}

#[inline(always)]
fn write_equalized_bin_unclipped_small(
    table: &mut [u8; 256],
    normalize_row: &[u8; CLAHE_SMALL_TOTAL_MAX + 1],
    count: u32,
    cdf_min: u32,
    cdf: &mut u32,
    bin_index: usize,
    changed: &mut bool,
) {
    *cdf += count;
    debug_assert!(*cdf >= cdf_min);
    let delta = (*cdf - cdf_min) as usize;
    debug_assert!(delta <= CLAHE_SMALL_TOTAL_MAX);
    let value = normalize_row[delta];
    *changed |= value != bin_index as u8;
    table[bin_index] = value;
}

pub(super) const fn build_small_equalize_table()
-> [[u8; CLAHE_SMALL_TOTAL_MAX + 1]; CLAHE_SMALL_TOTAL_MAX + 1] {
    let mut table = [[0u8; CLAHE_SMALL_TOTAL_MAX + 1]; CLAHE_SMALL_TOTAL_MAX + 1];
    let mut denominator = 1usize;
    while denominator <= CLAHE_SMALL_TOTAL_MAX {
        let mut delta = 0usize;
        while delta <= CLAHE_SMALL_TOTAL_MAX {
            let numerator = delta * 255;
            table[denominator][delta] = ((numerator + denominator / 2) / denominator) as u8;
            delta += 1;
        }
        denominator += 1;
    }
    table
}

#[inline(always)]
fn equalized_value(delta: u32, denominator: u32) -> u8 {
    if denominator as usize <= CLAHE_SMALL_TOTAL_MAX && delta as usize <= CLAHE_SMALL_TOTAL_MAX {
        return CLAHE_SMALL_EQUALIZE_TABLE[denominator as usize][delta as usize];
    }
    let numerator = u64::from(delta) * 255;
    let denominator = u64::from(denominator);
    ((numerator + denominator / 2) / denominator).min(255) as u8
}

#[inline(always)]
fn clipped_count(count: u32, clip_limit: u32) -> u32 {
    if clip_limit == 0 {
        count
    } else {
        count.min(clip_limit)
    }
}

#[inline(always)]
fn redistributed_cdf(add_each: u32, remainder: u32, start: usize, end: usize) -> u32 {
    if end <= start {
        return 0;
    }
    let len = (end - start) as u32;
    let remainder_before_end = remainder.min(end as u32);
    let remainder_before_start = remainder.min(start as u32);
    add_each * len + (remainder_before_end - remainder_before_start)
}

pub(super) fn clear_touched_histogram(histogram: &mut [u32; 256], touched_bins: &[u8]) {
    for bin in touched_bins {
        histogram[*bin as usize] = 0;
    }
}

pub(super) fn apply_tile_table(
    data: &mut [u8],
    stride: usize,
    tile: ClaheTile,
    table: &[u8; 256],
) -> EidosResult<()> {
    let tile_width = tile.width();
    for y in tile.y0..tile.y1 {
        let row_start = tile.row_start(y, stride);
        let row = data.get_mut(row_start..row_start + tile_width).ok_or(
            EidosError::InvalidFrameDescriptor {
                reason: "CLAHE tile destination row is outside frame data",
            },
        )?;
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        if super::rvv::map_row(row, table, 0) {
            continue;
        }
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        if super::neon::map_row(row, table, 0) {
            continue;
        }
        for value in row {
            *value = table[*value as usize];
        }
    }
    Ok(())
}

pub(super) fn apply_tile_table_8x8(
    data: &mut [u8],
    stride: usize,
    tile: ClaheTile,
    table: &[u8; 256],
) -> EidosResult<()> {
    debug_assert!(tile.is_8x8());
    let end = tile
        .y0
        .saturating_add(7)
        .saturating_mul(stride)
        .saturating_add(tile.x0)
        .saturating_add(8);
    if end > data.len() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "CLAHE 8x8 tile destination is outside frame data",
        });
    }
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if eidos_frame::rvv::available() {
        for y in tile.y0..tile.y0 + 8 {
            let start = tile.row_start(y, stride);
            super::rvv::map_row(&mut data[start..start + 8], table, 0);
        }
        return Ok(());
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if super::neon::available() {
        for y in tile.y0..tile.y0 + 8 {
            let start = tile.row_start(y, stride);
            super::neon::map_row(&mut data[start..start + 8], table, 0);
        }
        return Ok(());
    }
    for y in tile.y0..tile.y0 + 8 {
        let start = tile.row_start(y, stride);
        let row = &mut data[start..start + 8];
        row[0] = table[row[0] as usize];
        row[1] = table[row[1] as usize];
        row[2] = table[row[2] as usize];
        row[3] = table[row[3] as usize];
        row[4] = table[row[4] as usize];
        row[5] = table[row[5] as usize];
        row[6] = table[row[6] as usize];
        row[7] = table[row[7] as usize];
    }
    Ok(())
}
