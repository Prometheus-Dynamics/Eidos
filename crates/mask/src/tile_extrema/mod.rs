//! Streaming tile-extrema adaptive thresholding (`TileExtremaThreshold`).
//!
//! Computes local `(min, max, mean)` over `T×T` tiles (`T ∈ {2, 4, 8}`),
//! applies a separable `3×3` tile neighborhood filter, and emits compact
//! [`CompactRunImage`] runs in a single streaming pass with `O(W)` ring scratch
//! and zero steady-state heap allocations.

#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
mod neon;
mod pipeline;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod rvv;
mod scalar;
#[cfg(target_pointer_width = "32")]
mod swar32;
#[cfg(test)]
mod tests;
#[cfg(all(feature = "x86", target_arch = "x86_64"))]
mod x86;

use pipeline::{tile_box_downscaled_runs_range, tile_luma_runs_range, tile_plane_runs_range};
use scalar::normalize_tile;

use crate::types::CompactRunImage;
use crate::{EidosResult, ThresholdPolarity};
use eidos_core::BandExecutor;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{EidosError, FrameRef};
use eidos_frame::{DirectLumaFormat, LumaPolicy, luma_source_ref};

/// Cutoff derivation rule for active tiles in [`TileExtremaThreshold`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileCutoffMode {
    /// Proportional extrema cutoff (`nbr_min + frac_16/16 * (nbr_max - nbr_min) + bias`).
    Extrema { frac_16: u8, bias: i8 },
    /// Separable `[1,2,1]/4 × [1,2,1]/4` Gaussian-weighted `3×3` tile mean
    /// minus `offset` (`bg_mean.saturating_sub(offset)`), gated by
    /// `nbr_max - nbr_min >= min_contrast`.
    GaussianMean { offset: u8 },
    /// Separable `[1,2,1]/4 × [1,2,1]/4` Gaussian-weighted `3×3` tile mean
    /// minus an adaptive noise offset `min(offset, range >> range_shift)`,
    /// gated by `nbr_max - nbr_min >= min_contrast`. Matches `GaussianMean`
    /// on normal/high-contrast targets (preserving tiny/blurred edges without
    /// pulling cutoffs toward extrema midpoint) while automatically shrinking
    /// the offset on low-contrast / underexposed targets.
    AdaptiveMean { offset: u8, range_shift: u8 },
    /// Blended midpoint + Gaussian `3×3` tile mean (`ravg(mid, bg_mean)`) minus
    /// an adaptive noise offset `min(offset, range >> range_shift)`, gated by
    /// `nbr_max - nbr_min >= min_contrast`. Combines flat-tile skipping,
    /// noise-percolation immunity, thin-border small-tag recall, and unbroken
    /// low-contrast / large-tag borders in a single streaming pass.
    HybridMeanMid { offset: u8, range_shift: u8 },
}

/// Configuration for streaming tile-extrema contrast thresholding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TileExtremaConfig {
    /// Tile side in working-plane pixels (`4` or `8`; clamped to `4` or `8`).
    pub tile: usize,
    /// Minimum `3×3` tile-neighborhood dynamic range (`nbr_max - nbr_min`)
    /// required for a tile to emit foreground pixels. Tiles below this range
    /// are skipped in bulk.
    pub min_contrast: u8,
    /// Active-tile threshold rule.
    pub mode: TileCutoffMode,
}

impl Default for TileExtremaConfig {
    fn default() -> Self {
        Self {
            tile: 4,
            min_contrast: 12,
            mode: TileCutoffMode::GaussianMean { offset: 7 },
        }
    }
}

/// Reusable L1-sized per-worker scratch buffers.
#[derive(Clone, Debug, Default)]
pub(super) struct TileWork {
    /// Two tile-rows of working-plane pixels (`2 * tile * stride_bytes`),
    /// 4-byte aligned via `u32` backing so MCU 32-bit SWAR loads stay aligned.
    ring_u32: Vec<u32>,
    pub(super) raw_min: Vec<u8>,
    pub(super) raw_max: Vec<u8>,
    pub(super) raw_mean: Vec<u8>,
    pub(super) h_min: Vec<u8>,
    pub(super) h_max: Vec<u8>,
    pub(super) h_mean: Vec<u8>,
    cutoffs: Vec<u8>,
}

impl TileWork {
    fn capacity_bytes(&self) -> usize {
        self.ring_u32.capacity() * core::mem::size_of::<u32>()
            + self.raw_min.capacity()
            + self.raw_max.capacity()
            + self.raw_mean.capacity()
            + self.h_min.capacity()
            + self.h_max.capacity()
            + self.h_mean.capacity()
            + self.cutoffs.capacity()
    }

    fn ensure(&mut self, width: usize, tile: usize) -> (usize, usize) {
        let tw = width.div_ceil(tile);
        let row_stride_bytes = width.div_ceil(32) * 32;
        let ring_words = (2 * tile * row_stride_bytes) / 4;
        if self.ring_u32.len() < ring_words {
            self.ring_u32.resize(ring_words, 0);
        }
        let tw_pad = tw.div_ceil(32) * 32;
        if self.raw_min.len() < 3 * tw_pad {
            self.raw_min.resize(3 * tw_pad, 0);
        }
        if self.raw_max.len() < 3 * tw_pad {
            self.raw_max.resize(3 * tw_pad, 0);
        }
        if self.raw_mean.len() < 3 * tw_pad {
            self.raw_mean.resize(3 * tw_pad, 0);
        }
        if self.h_min.len() < 3 * tw_pad {
            self.h_min.resize(3 * tw_pad, 0);
        }
        if self.h_max.len() < 3 * tw_pad {
            self.h_max.resize(3 * tw_pad, 0);
        }
        if self.h_mean.len() < 3 * tw_pad {
            self.h_mean.resize(3 * tw_pad, 0);
        }
        if self.cutoffs.len() < tw_pad {
            self.cutoffs.resize(tw_pad, 0);
        }
        (tw_pad, row_stride_bytes)
    }
}

#[derive(Clone, Debug, Default)]
struct TileBandWorker {
    work: TileWork,
    runs: CompactRunImage,
    box4: Vec<u8>,
}

/// Reusable L1-sized scratch for [`TileExtremaThreshold`]; zero steady-state
/// heap allocations once warmed to the largest working width.
#[derive(Clone, Debug, Default)]
pub struct TileExtremaScratch {
    work: TileWork,
    band_workers: Vec<TileBandWorker>,
}

impl TileExtremaScratch {
    pub fn capacity_bytes(&self) -> usize {
        self.work.capacity_bytes()
            + self
                .band_workers
                .iter()
                .map(|b| b.work.capacity_bytes() + b.runs.retained_bytes() + b.box4.capacity())
                .sum::<usize>()
    }
}

/// Streaming tile-extrema / Gaussian tile-mean thresholder emitting [`CompactRunImage`].
#[derive(Clone, Debug, Default)]
pub struct TileExtremaThreshold {
    config: TileExtremaConfig,
    scratch: TileExtremaScratch,
}

impl TileExtremaThreshold {
    pub fn new(config: TileExtremaConfig) -> Self {
        Self {
            config,
            scratch: TileExtremaScratch::default(),
        }
    }

    pub fn config(&self) -> TileExtremaConfig {
        self.config
    }

    pub fn scratch_bytes(&self) -> usize {
        self.scratch.capacity_bytes()
    }

    /// Thresholds a raw 1-byte-per-pixel luma slice (`height` rows of `width`
    /// bytes at row stride `stride`) directly into `dst`.
    pub fn apply_luma_plane_compact_runs_into(
        &mut self,
        data: &[u8],
        stride: usize,
        width: usize,
        height: usize,
        dst: &mut CompactRunImage,
        polarity: ThresholdPolarity,
    ) -> EidosResult<()> {
        tile_plane_runs_range(
            self.config,
            polarity,
            data,
            stride,
            width,
            height,
            &mut self.scratch.work,
            dst,
        )
    }

    /// Thresholds a pre-built luma frame `src` directly into `dst`.
    pub fn apply_compact_runs<'a>(
        &mut self,
        src: impl Into<FrameRef<'a>>,
        dst: &mut CompactRunImage,
        polarity: ThresholdPolarity,
    ) -> EidosResult<()> {
        let source = luma_source_ref(src.into(), LumaPolicy::PreferNative)?;
        let rows = source.rows()?;
        let height = rows.len();
        tile_luma_runs_range(
            self.config,
            polarity,
            &rows,
            0,
            height,
            &mut self.scratch.work,
            dst,
            None,
        )
    }

    /// Thresholds a pre-built luma frame `src` across `exec` (bit-exact with
    /// single-core [`Self::apply_compact_runs`]).
    pub fn apply_compact_runs_with_executor<'a>(
        &mut self,
        src: impl Into<FrameRef<'a>>,
        dst: &mut CompactRunImage,
        polarity: ThresholdPolarity,
        exec: &impl BandExecutor,
    ) -> EidosResult<()> {
        self.apply_compact_runs_with_box4_executor(src, dst, polarity, None, exec)
    }

    /// Thresholds a pre-built luma frame `src` across `exec`, optionally also
    /// writing the `2×2` rounded box-mean plane (`(width / 2) × (height / 2)`)
    /// into `box4_out` for free when `config.tile == 2`.
    pub fn apply_compact_runs_with_box4_executor<'a>(
        &mut self,
        src: impl Into<FrameRef<'a>>,
        dst: &mut CompactRunImage,
        polarity: ThresholdPolarity,
        mut box4_out: Option<&mut Vec<u8>>,
        exec: &impl BandExecutor,
    ) -> EidosResult<()> {
        let source = luma_source_ref(src.into(), LumaPolicy::PreferNative)?;
        let rows = source.rows()?;
        let width = rows.width();
        let height = rows.len();
        let tile = normalize_tile(self.config.tile);
        let cw = width / 2;
        let ch = height / 2;
        let want_box4 = tile == 2 && cw > 0 && ch > 0 && box4_out.is_some();
        if let Some(buf) = box4_out.as_deref_mut() {
            if want_box4 {
                buf.resize(cw * ch, 0);
            } else {
                buf.clear();
            }
        }
        let workers = exec.worker_count();
        if workers <= 1 || height < tile * 4 {
            return tile_luma_runs_range(
                self.config,
                polarity,
                &rows,
                0,
                height,
                &mut self.scratch.work,
                dst,
                if want_box4 {
                    box4_out.map(|b| b.as_mut_slice())
                } else {
                    None
                },
            );
        }
        let tile_rows = height.div_ceil(tile);
        let band_count = workers.min(tile_rows);
        if band_count <= 1 || tile_rows < 2 {
            return tile_luma_runs_range(
                self.config,
                polarity,
                &rows,
                0,
                height,
                &mut self.scratch.work,
                dst,
                if want_box4 {
                    box4_out.map(|b| b.as_mut_slice())
                } else {
                    None
                },
            );
        }
        if self.scratch.band_workers.len() < band_count {
            self.scratch
                .band_workers
                .resize_with(band_count, TileBandWorker::default);
        }
        let bands: Vec<eidos_core::sync::Mutex<&mut TileBandWorker>> = self
            .scratch
            .band_workers
            .iter_mut()
            .take(band_count)
            .map(eidos_core::sync::Mutex::new)
            .collect();
        let config = self.config;
        let ranges = eidos_core::sync::Mutex::new(vec![(0usize, 0usize); band_count]);
        let first_err = eidos_core::sync::Mutex::new(None::<EidosError>);

        exec.run_bands(tile_rows, |band_idx, ty_range| {
            let row_start = (ty_range.start * tile).min(height);
            let row_end = (ty_range.end * tile).min(height);
            if let Some(slot) = bands.get(band_idx) {
                let mut guard = match slot.lock() {
                    Ok(g) => g,
                    Err(p) => p.into_inner(),
                };
                let b: &mut TileBandWorker = &mut guard;
                let band_box4 = if want_box4 {
                    let b_ty_start = row_start / 2;
                    let b_ty_end = row_end.div_ceil(2).min(ch);
                    let need = b_ty_end.saturating_sub(b_ty_start) * cw;
                    if b.box4.len() < need {
                        b.box4.resize(need, 0);
                    }
                    Some(&mut b.box4[..need])
                } else {
                    None
                };
                if let Err(err) = tile_luma_runs_range(
                    config,
                    polarity,
                    &rows,
                    row_start,
                    row_end,
                    &mut b.work,
                    &mut b.runs,
                    band_box4,
                ) {
                    let mut g = match first_err.lock() {
                        Ok(g) => g,
                        Err(p) => p.into_inner(),
                    };
                    if g.is_none() {
                        *g = Some(err);
                    }
                } else {
                    let mut rg = match ranges.lock() {
                        Ok(g) => g,
                        Err(p) => p.into_inner(),
                    };
                    if let Some(entry) = rg.get_mut(band_idx) {
                        *entry = (row_start, row_end);
                    }
                }
            }
        });

        drop(bands);
        if let Some(err) = match first_err.into_inner() {
            Ok(e) => e,
            Err(p) => p.into_inner(),
        } {
            return Err(err);
        }
        let ranges = match ranges.into_inner() {
            Ok(v) => v,
            Err(p) => p.into_inner(),
        };
        let mut active: Vec<(usize, usize)> = Vec::with_capacity(band_count);
        for (idx, &(rs, re)) in ranges.iter().enumerate() {
            if re > rs {
                active.push((rs, idx));
            }
        }
        active.sort_unstable_by_key(|&(rs, _)| rs);
        if want_box4 && let Some(buf) = box4_out {
            for &(rs, idx) in &active {
                let re = ranges[idx].1;
                let b_ty_start = rs / 2;
                let b_ty_end = re.div_ceil(2).min(ch);
                let bytes = b_ty_end.saturating_sub(b_ty_start) * cw;
                if bytes > 0 {
                    buf[b_ty_start * cw..b_ty_start * cw + bytes]
                        .copy_from_slice(&self.scratch.band_workers[idx].box4[..bytes]);
                }
            }
        }
        dst.rebuild_from_compact_row_bands(
            width as u32,
            height as u32,
            active
                .iter()
                .map(|&(rs, idx)| (rs, &self.scratch.band_workers[idx].runs)),
        )
    }

    /// Fuses `shift == 1` (2×2 box) or `shift == 2` (4×4 box or strided coarse
    /// 4×) downscaling of direct-luma `src` directly with streaming tile
    /// thresholding across `exec`.
    pub fn apply_box_downscaled_compact_runs_with_executor<'a>(
        &mut self,
        src: impl Into<FrameRef<'a>>,
        shift: u32,
        strided_coarse: bool,
        dst: &mut CompactRunImage,
        polarity: ThresholdPolarity,
        exec: &impl BandExecutor,
    ) -> EidosResult<()> {
        self.apply_box_downscaled_compact_runs_with_box4_executor(
            src,
            shift,
            strided_coarse,
            dst,
            polarity,
            None,
            exec,
        )
    }

    /// Fused downscale + streaming tile threshold, optionally also emitting
    /// the `2×2` rounded box-mean plane (`(level_w / 2) × (level_h / 2)`) into
    /// `box4_out` for free when `config.tile == 2`.
    #[allow(clippy::too_many_arguments)]
    pub fn apply_box_downscaled_compact_runs_with_box4_executor<'a>(
        &mut self,
        src: impl Into<FrameRef<'a>>,
        shift: u32,
        strided_coarse: bool,
        dst: &mut CompactRunImage,
        polarity: ThresholdPolarity,
        mut box4_out: Option<&mut Vec<u8>>,
        exec: &impl BandExecutor,
    ) -> EidosResult<()> {
        let src: FrameRef<'a> = src.into();
        let Some(fmt) = DirectLumaFormat::from_frame(src) else {
            return Err(EidosError::UnsupportedFormat {
                fourcc: src.format().code,
            });
        };
        if !(1..=2).contains(&shift) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "tile-extrema fused downscale supports shift 1 or 2",
            });
        }
        src.validate_plane_layouts()?;
        let shape = src.plane_shape(0)?;
        let width = shape.width >> shift;
        let height = shape.height >> shift;
        let planes = src.planes();
        let Some(plane) = planes.first() else {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "tile-extrema source plane missing",
            });
        };
        let src_data = plane.data();
        let src_stride = plane.stride();
        let tile = normalize_tile(self.config.tile);
        let cw = width / 2;
        let ch = height / 2;
        let want_box4 = tile == 2 && cw > 0 && ch > 0 && box4_out.is_some();
        if let Some(buf) = box4_out.as_deref_mut() {
            if want_box4 {
                buf.resize(cw * ch, 0);
            } else {
                buf.clear();
            }
        }
        let workers = exec.worker_count();
        if workers <= 1 || height < tile * 4 {
            return tile_box_downscaled_runs_range(
                self.config,
                polarity,
                fmt,
                src_data,
                src_stride,
                shift,
                strided_coarse,
                width,
                height,
                0,
                height,
                &mut self.scratch.work,
                dst,
                if want_box4 {
                    box4_out.map(|b| b.as_mut_slice())
                } else {
                    None
                },
            );
        }
        let tile_rows = height.div_ceil(tile);
        let band_count = workers.min(tile_rows);
        if band_count <= 1 || tile_rows < 2 {
            return tile_box_downscaled_runs_range(
                self.config,
                polarity,
                fmt,
                src_data,
                src_stride,
                shift,
                strided_coarse,
                width,
                height,
                0,
                height,
                &mut self.scratch.work,
                dst,
                if want_box4 {
                    box4_out.map(|b| b.as_mut_slice())
                } else {
                    None
                },
            );
        }
        if self.scratch.band_workers.len() < band_count {
            self.scratch
                .band_workers
                .resize_with(band_count, TileBandWorker::default);
        }
        let bands: Vec<eidos_core::sync::Mutex<&mut TileBandWorker>> = self
            .scratch
            .band_workers
            .iter_mut()
            .take(band_count)
            .map(eidos_core::sync::Mutex::new)
            .collect();
        let config = self.config;
        let ranges = eidos_core::sync::Mutex::new(vec![(0usize, 0usize); band_count]);
        let first_err = eidos_core::sync::Mutex::new(None::<EidosError>);

        exec.run_bands(tile_rows, |band_idx, ty_range| {
            let row_start = (ty_range.start * tile).min(height);
            let row_end = (ty_range.end * tile).min(height);
            if let Some(slot) = bands.get(band_idx) {
                let mut guard = match slot.lock() {
                    Ok(g) => g,
                    Err(p) => p.into_inner(),
                };
                let b: &mut TileBandWorker = &mut guard;
                let band_box4 = if want_box4 {
                    let b_ty_start = row_start / 2;
                    let b_ty_end = row_end.div_ceil(2).min(ch);
                    let need = b_ty_end.saturating_sub(b_ty_start) * cw;
                    if b.box4.len() < need {
                        b.box4.resize(need, 0);
                    }
                    Some(&mut b.box4[..need])
                } else {
                    None
                };
                if let Err(err) = tile_box_downscaled_runs_range(
                    config,
                    polarity,
                    fmt,
                    src_data,
                    src_stride,
                    shift,
                    strided_coarse,
                    width,
                    height,
                    row_start,
                    row_end,
                    &mut b.work,
                    &mut b.runs,
                    band_box4,
                ) {
                    let mut g = match first_err.lock() {
                        Ok(g) => g,
                        Err(p) => p.into_inner(),
                    };
                    if g.is_none() {
                        *g = Some(err);
                    }
                } else {
                    let mut rg = match ranges.lock() {
                        Ok(g) => g,
                        Err(p) => p.into_inner(),
                    };
                    if let Some(entry) = rg.get_mut(band_idx) {
                        *entry = (row_start, row_end);
                    }
                }
            }
        });

        drop(bands);
        if let Some(err) = match first_err.into_inner() {
            Ok(e) => e,
            Err(p) => p.into_inner(),
        } {
            return Err(err);
        }
        let ranges = match ranges.into_inner() {
            Ok(v) => v,
            Err(p) => p.into_inner(),
        };
        let mut active: Vec<(usize, usize)> = Vec::with_capacity(band_count);
        for (idx, &(rs, re)) in ranges.iter().enumerate() {
            if re > rs {
                active.push((rs, idx));
            }
        }
        active.sort_unstable_by_key(|&(rs, _)| rs);
        if want_box4 && let Some(buf) = box4_out {
            for &(rs, idx) in &active {
                let re = ranges[idx].1;
                let b_ty_start = rs / 2;
                let b_ty_end = re.div_ceil(2).min(ch);
                let bytes = b_ty_end.saturating_sub(b_ty_start) * cw;
                if bytes > 0 {
                    buf[b_ty_start * cw..b_ty_start * cw + bytes]
                        .copy_from_slice(&self.scratch.band_workers[idx].box4[..bytes]);
                }
            }
        }
        dst.rebuild_from_compact_row_bands(
            width as u32,
            height as u32,
            active
                .iter()
                .map(|&(rs, idx)| (rs, &self.scratch.band_workers[idx].runs)),
        )
    }
}

/// Shared scalar tail for SIMD `box2_tile_row_stats_*` kernels after the
/// vector loop stops at column `x` / tile `tx`.
#[cfg(any(
    all(feature = "x86", target_arch = "x86_64"),
    all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ),
))]
#[allow(clippy::too_many_arguments)]
pub(super) fn box2_tile_row_stats_tail<const TILE: usize>(
    src_data: &[u8],
    src_stride: usize,
    width: usize,
    y0: usize,
    x: usize,
    mut tx: usize,
    ring_slot: &mut [u8],
    ring_stride: usize,
    raw_min: &mut [u8],
    raw_max: &mut [u8],
    raw_mean: &mut [u8],
    need_mean: bool,
    mut row_min: u8,
    mut row_max: u8,
) -> (u8, u8) {
    if x < width {
        for r in 0..TILE {
            let s0 = ((y0 + r) * 2) * src_stride;
            let s1 = s0 + src_stride;
            let top = &src_data[s0..s0 + width * 2];
            let bot = &src_data[s1..s1 + width * 2];
            let dst = &mut ring_slot[r * ring_stride..r * ring_stride + width];
            for col in x..width {
                let sx = col * 2;
                let sum = u16::from(top[sx])
                    + u16::from(top[sx + 1])
                    + u16::from(bot[sx])
                    + u16::from(bot[sx + 1]);
                dst[col] = ((sum + 2) >> 2) as u8;
            }
        }
        let tw = width.div_ceil(TILE);
        while tx < tw {
            let x0 = tx * TILE;
            let x1 = (x0 + TILE).min(width);
            let mut mn = u8::MAX;
            let mut mx = 0u8;
            let mut sum = 0u32;
            for r in 0..TILE {
                let row = &ring_slot[r * ring_stride..r * ring_stride + width];
                for &px in &row[x0..x1] {
                    mn = mn.min(px);
                    mx = mx.max(px);
                    sum += u32::from(px);
                }
            }
            raw_min[tx] = mn;
            raw_max[tx] = mx;
            row_min = row_min.min(mn);
            row_max = row_max.max(mx);
            if need_mean {
                let count = ((x1 - x0) * TILE) as u32;
                raw_mean[tx] = ((sum + (count >> 1)) / count.max(1)) as u8;
            }
            tx += 1;
        }
    }
    (row_min, row_max)
}
