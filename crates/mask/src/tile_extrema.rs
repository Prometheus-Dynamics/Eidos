//! Streaming tile-extrema / Gaussian tile-mean contrast thresholding directly
//! into [`CompactRunImage`].
//!
//! Computes per-tile `(min, max, mean)` over small power-of-two tiles (`4×4` or
//! `8×8` pixels on the working plane) while streaming 1 tile-row at a time
//! through an L1-resident ring buffer, applies a separable `3×3` tile filter,
//! skips flat / low-contrast tiles in bulk (`nbr_max - nbr_min < min_contrast`,
//! emitting zero runs and avoiding pixel reloads), and thresholds active tiles
//! directly into foreground runs.
//!
//! Works identically on pre-built luma planes (`shift == 0`) and fused
//! direct-luma downscaling (`shift == 1` 2×2 box, `shift == 2` 4×4 box or
//! bandwidth-reduced coarse 4×), eliminating intermediate downscaled frame
//! writeback traffic and preserving thick dark borders without hollowing.

#[cfg(any(
    all(feature = "x86", target_arch = "x86_64"),
    all(feature = "neon", target_arch = "aarch64")
))]
use crate::types::append_bit_runs;
use crate::types::{CompactRunImage, RowRun};
use crate::{EidosResult, ThresholdPolarity};
use eidos_core::BandExecutor;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{EidosError, FrameLease};
use eidos_frame::{DirectLumaFormat, LumaPolicy, LumaRows, luma_source};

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
struct TileWork {
    /// Two tile-rows of working-plane pixels (`2 * tile * stride_bytes`),
    /// 4-byte aligned via `u32` backing so MCU 32-bit SWAR loads stay aligned.
    ring_u32: Vec<u32>,
    raw_min: Vec<u8>,
    raw_max: Vec<u8>,
    raw_mean: Vec<u8>,
    h_min: Vec<u8>,
    h_max: Vec<u8>,
    h_mean: Vec<u8>,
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
    pub fn apply_compact_runs(
        &mut self,
        src: &FrameLease,
        dst: &mut CompactRunImage,
        polarity: ThresholdPolarity,
    ) -> EidosResult<()> {
        let source = luma_source(src, LumaPolicy::PreferNative)?;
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
    pub fn apply_compact_runs_with_executor(
        &mut self,
        src: &FrameLease,
        dst: &mut CompactRunImage,
        polarity: ThresholdPolarity,
        exec: &impl BandExecutor,
    ) -> EidosResult<()> {
        self.apply_compact_runs_with_box4_executor(src, dst, polarity, None, exec)
    }

    /// Thresholds a pre-built luma frame `src` across `exec`, optionally also
    /// writing the `2×2` rounded box-mean plane (`(width / 2) × (height / 2)`)
    /// into `box4_out` for free when `config.tile == 2`.
    pub fn apply_compact_runs_with_box4_executor(
        &mut self,
        src: &FrameLease,
        dst: &mut CompactRunImage,
        polarity: ThresholdPolarity,
        mut box4_out: Option<&mut Vec<u8>>,
        exec: &impl BandExecutor,
    ) -> EidosResult<()> {
        let source = luma_source(src, LumaPolicy::PreferNative)?;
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
    pub fn apply_box_downscaled_compact_runs_with_executor(
        &mut self,
        src: &FrameLease,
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
    pub fn apply_box_downscaled_compact_runs_with_box4_executor(
        &mut self,
        src: &FrameLease,
        shift: u32,
        strided_coarse: bool,
        dst: &mut CompactRunImage,
        polarity: ThresholdPolarity,
        mut box4_out: Option<&mut Vec<u8>>,
        exec: &impl BandExecutor,
    ) -> EidosResult<()> {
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

#[inline(always)]
fn normalize_tile(tile: usize) -> usize {
    if tile >= 8 {
        8
    } else if tile >= 4 {
        4
    } else {
        2
    }
}

#[inline(always)]
fn ravg_u8(a: u8, b: u8) -> u8 {
    ((u16::from(a) + u16::from(b) + 1) >> 1) as u8
}

#[inline(always)]
fn prop_cutoff_u8(nmin: u8, nmax: u8, frac_16: u8) -> u8 {
    let p8 = ravg_u8(nmin, nmax);
    if frac_16 >= 8 {
        return p8;
    }
    let p4 = ravg_u8(nmin, p8);
    if frac_16 <= 4 {
        return p4;
    }
    let p6 = ravg_u8(p4, p8);
    match frac_16 {
        5 => ravg_u8(p4, p6),
        6 => p6,
        _ => ravg_u8(p6, p8),
    }
}

/// 1D horizontal 3-tap min/max (+ `[1,2,1]/4` mean when `need_mean`) over `0..tw`.
/// When the tile row is uniform (`row_range.0 == row_range.1`), fills output
/// buffers directly without touching `raw_*` or running the 3-tap filter.
#[inline]
#[allow(clippy::too_many_arguments)]
fn h3_filter(
    raw_min: &[u8],
    raw_max: &[u8],
    raw_mean: &[u8],
    h_min: &mut [u8],
    h_max: &mut [u8],
    h_mean: &mut [u8],
    tw: usize,
    need_mean: bool,
    row_range: (u8, u8),
) {
    if tw == 0 {
        return;
    }
    if row_range.0 == row_range.1 {
        let v = row_range.0;
        h_min[..tw].fill(v);
        h_max[..tw].fill(v);
        if need_mean {
            h_mean[..tw].fill(v);
        }
        return;
    }
    if tw == 1 {
        h_min[0] = raw_min[0];
        h_max[0] = raw_max[0];
        if need_mean {
            h_mean[0] = raw_mean[0];
        }
        return;
    }
    h_min[0] = raw_min[0].min(raw_min[1]);
    h_max[0] = raw_max[0].max(raw_max[1]);
    if need_mean {
        h_mean[0] = ravg_u8(ravg_u8(raw_mean[0], raw_mean[1]), raw_mean[0]);
    }
    let mut x = 1usize;
    #[cfg(all(feature = "x86", target_arch = "x86_64"))]
    if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2) && tw >= 34 {
        #[allow(unsafe_code)]
        unsafe {
            x = h3_filter_avx2(
                raw_min, raw_max, raw_mean, h_min, h_max, h_mean, tw, need_mean,
            );
        }
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if tw >= 18 {
        #[allow(unsafe_code)]
        unsafe {
            x = h3_filter_neon(
                raw_min, raw_max, raw_mean, h_min, h_max, h_mean, tw, need_mean,
            );
        }
    }
    let last = tw - 1;
    if x < last {
        let mut mn_p = raw_min[x - 1];
        let mut mn_c = raw_min[x];
        let mut mx_p = raw_max[x - 1];
        let mut mx_c = raw_max[x];
        if need_mean {
            let mut m_p = raw_mean[x - 1];
            let mut m_c = raw_mean[x];
            while x < last {
                let mn_n = raw_min[x + 1];
                let mx_n = raw_max[x + 1];
                let m_n = raw_mean[x + 1];
                h_min[x] = mn_p.min(mn_c).min(mn_n);
                h_max[x] = mx_p.max(mx_c).max(mx_n);
                h_mean[x] = ravg_u8(ravg_u8(m_p, m_n), m_c);
                mn_p = mn_c;
                mn_c = mn_n;
                mx_p = mx_c;
                mx_c = mx_n;
                m_p = m_c;
                m_c = m_n;
                x += 1;
            }
        } else {
            while x < last {
                let mn_n = raw_min[x + 1];
                let mx_n = raw_max[x + 1];
                h_min[x] = mn_p.min(mn_c).min(mn_n);
                h_max[x] = mx_p.max(mx_c).max(mx_n);
                mn_p = mn_c;
                mn_c = mn_n;
                mx_p = mx_c;
                mx_c = mx_n;
                x += 1;
            }
        }
    }
    if need_mean {
        h_mean[last] = ravg_u8(ravg_u8(raw_mean[last - 1], raw_mean[last]), raw_mean[last]);
    }
    h_min[last] = raw_min[last - 1].min(raw_min[last]);
    h_max[last] = raw_max[last - 1].max(raw_max[last]);
}

/// 1D vertical 3-tap min/max + contrast gate + strict upper cutoff `cut[..tw]`.
#[inline]
#[allow(clippy::too_many_arguments)]
fn v3_cutoffs(
    h_min_a: &[u8],
    h_min_b: &[u8],
    h_min_c: &[u8],
    h_max_a: &[u8],
    h_max_b: &[u8],
    h_max_c: &[u8],
    h_mean_a: &[u8],
    h_mean_b: &[u8],
    h_mean_c: &[u8],
    cut: &mut [u8],
    tw: usize,
    min_contrast: u8,
    mode: TileCutoffMode,
) -> bool {
    let mut any_active = false;
    let mut x = 0usize;
    #[cfg(all(feature = "x86", target_arch = "x86_64"))]
    if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2) && tw >= 32 {
        #[allow(unsafe_code)]
        unsafe {
            let (done, active) = v3_cutoffs_avx2(
                h_min_a,
                h_min_b,
                h_min_c,
                h_max_a,
                h_max_b,
                h_max_c,
                h_mean_a,
                h_mean_b,
                h_mean_c,
                cut,
                tw,
                min_contrast,
                mode,
            );
            x = done;
            any_active = active;
        }
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if tw >= 16 {
        #[allow(unsafe_code)]
        unsafe {
            let (done, active) = v3_cutoffs_neon(
                h_min_a,
                h_min_b,
                h_min_c,
                h_max_a,
                h_max_b,
                h_max_c,
                h_mean_a,
                h_mean_b,
                h_mean_c,
                cut,
                tw,
                min_contrast,
                mode,
            );
            x = done;
            any_active = active;
        }
    }
    let min_c = min_contrast.max(1);
    if x < tw {
        match mode {
            TileCutoffMode::AdaptiveMean {
                offset,
                range_shift,
            } => {
                let rs = range_shift.min(7);
                while x < tw {
                    let nmin = h_min_a[x].min(h_min_b[x]).min(h_min_c[x]);
                    let nmax = h_max_a[x].max(h_max_b[x]).max(h_max_c[x]);
                    if nmax.wrapping_sub(nmin) >= min_c {
                        let bg = ravg_u8(ravg_u8(h_mean_a[x], h_mean_c[x]), h_mean_b[x]);
                        let eff_off = offset.min(bg >> rs);
                        let c = if bg >= eff_off {
                            bg.saturating_sub(eff_off).saturating_add(1)
                        } else {
                            0
                        };
                        cut[x] = c;
                        if c != 0 {
                            any_active = true;
                        }
                    } else {
                        cut[x] = 0;
                    }
                    x += 1;
                }
            }
            TileCutoffMode::GaussianMean { offset } => {
                while x < tw {
                    let nmin = h_min_a[x].min(h_min_b[x]).min(h_min_c[x]);
                    let nmax = h_max_a[x].max(h_max_b[x]).max(h_max_c[x]);
                    if nmax.wrapping_sub(nmin) >= min_c {
                        let bg = ravg_u8(ravg_u8(h_mean_a[x], h_mean_c[x]), h_mean_b[x]);
                        let c = if bg >= offset {
                            bg.saturating_sub(offset).saturating_add(1)
                        } else {
                            0
                        };
                        cut[x] = c;
                        if c != 0 {
                            any_active = true;
                        }
                    } else {
                        cut[x] = 0;
                    }
                    x += 1;
                }
            }
            TileCutoffMode::HybridMeanMid {
                offset,
                range_shift,
            } => {
                let rs = range_shift.min(7);
                while x < tw {
                    let nmin = h_min_a[x].min(h_min_b[x]).min(h_min_c[x]);
                    let nmax = h_max_a[x].max(h_max_b[x]).max(h_max_c[x]);
                    let range = nmax.wrapping_sub(nmin);
                    if range >= min_c {
                        let mid = ravg_u8(nmin, nmax);
                        let bg = ravg_u8(ravg_u8(h_mean_a[x], h_mean_c[x]), h_mean_b[x]);
                        let base = ravg_u8(mid, bg);
                        let eff_off = offset.min(range >> rs);
                        let c = if base >= eff_off {
                            base.saturating_sub(eff_off).saturating_add(1)
                        } else {
                            0
                        };
                        cut[x] = c;
                        if c != 0 {
                            any_active = true;
                        }
                    } else {
                        cut[x] = 0;
                    }
                    x += 1;
                }
            }
            TileCutoffMode::Extrema { frac_16, bias } => {
                while x < tw {
                    let nmin = h_min_a[x].min(h_min_b[x]).min(h_min_c[x]);
                    let nmax = h_max_a[x].max(h_max_b[x]).max(h_max_c[x]);
                    if nmax.wrapping_sub(nmin) >= min_c {
                        let base = prop_cutoff_u8(nmin, nmax, frac_16);
                        let c = if bias > 0 {
                            base.saturating_add(bias as u8)
                        } else if bias < 0 {
                            base.saturating_sub(bias.unsigned_abs()).max(1)
                        } else {
                            base.max(1)
                        };
                        cut[x] = c;
                        if c != 0 {
                            any_active = true;
                        }
                    } else {
                        cut[x] = 0;
                    }
                    x += 1;
                }
            }
        }
    }
    let pad_end = tw.div_ceil(8) * 8;
    cut[tw..pad_end].fill(0);
    any_active
}

/// Computes per-tile `(min, max, mean)` across `rows` (`1..=TILE` rows),
/// returning the tile row's overall `(row_min, row_max)`.
fn reduce_rows_stats<const TILE: usize>(
    rows: &[&[u8]],
    width: usize,
    raw_min: &mut [u8],
    raw_max: &mut [u8],
    raw_mean: &mut [u8],
    need_mean: bool,
) -> (u8, u8) {
    let tw = width.div_ceil(TILE);
    let mut tx = 0usize;
    let mut row_min = u8::MAX;
    let mut row_max = 0u8;
    #[cfg(all(feature = "x86", target_arch = "x86_64"))]
    if rows.len() == TILE
        && eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2)
        && width >= 32
    {
        #[allow(unsafe_code)]
        unsafe {
            let (done, rmin, rmax) = reduce_full_tile_rows_stats_avx2::<TILE>(
                rows, width, raw_min, raw_max, raw_mean, need_mean,
            );
            tx = done;
            row_min = rmin;
            row_max = rmax;
        }
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if rows.len() == TILE && width >= 16 {
        #[allow(unsafe_code)]
        unsafe {
            let (done, rmin, rmax) = reduce_full_tile_rows_stats_neon::<TILE>(
                rows, width, raw_min, raw_max, raw_mean, need_mean,
            );
            tx = done;
            row_min = rmin;
            row_max = rmax;
        }
    }
    #[cfg(target_pointer_width = "32")]
    if rows.len() == TILE && width >= 4 {
        let (done, rmin, rmax) = reduce_full_tile_rows_stats_swar32::<TILE>(
            rows, width, raw_min, raw_max, raw_mean, need_mean,
        );
        tx = done;
        row_min = rmin;
        row_max = rmax;
    }
    let n_rows = rows.len() as u32;
    while tx < tw {
        let x0 = tx * TILE;
        let x1 = (x0 + TILE).min(width);
        let mut mn = u8::MAX;
        let mut mx = 0u8;
        let mut sum = 0u32;
        for row in rows {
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
            let count = (x1 - x0) as u32 * n_rows;
            raw_mean[tx] = ((sum + (count >> 1)) / count.max(1)) as u8;
        }
        tx += 1;
    }
    (row_min, row_max)
}

/// Fused downscale of `n_rows` (`1..=TILE`) directly into `ring_slot`,
/// simultaneously reducing per-tile `(min, max, mean)` and returning the
/// tile row's overall `(row_min, row_max)`.
#[allow(clippy::too_many_arguments)]
fn produce_tile_row_downscaled<const TILE: usize>(
    fmt: DirectLumaFormat,
    src_data: &[u8],
    src_stride: usize,
    shift: u32,
    strided_coarse: bool,
    width: usize,
    y0: usize,
    n_rows: usize,
    ring_slot: &mut [u8],
    ring_stride: usize,
    raw_min: &mut [u8],
    raw_max: &mut [u8],
    raw_mean: &mut [u8],
    need_mean: bool,
) -> (u8, u8) {
    #[cfg(all(feature = "x86", target_arch = "x86_64"))]
    if shift == 1
        && fmt == DirectLumaFormat::Plane1Bpp
        && n_rows == TILE
        && eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2)
        && width >= 32
    {
        #[allow(unsafe_code)]
        unsafe {
            return box2_tile_row_stats_avx2::<TILE>(
                src_data,
                src_stride,
                width,
                y0,
                ring_slot,
                ring_stride,
                raw_min,
                raw_max,
                raw_mean,
                need_mean,
            );
        }
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if shift == 1 && fmt == DirectLumaFormat::Plane1Bpp && n_rows == TILE && width >= 16 {
        #[allow(unsafe_code)]
        unsafe {
            return box2_tile_row_stats_neon::<TILE>(
                src_data,
                src_stride,
                width,
                y0,
                ring_slot,
                ring_stride,
                raw_min,
                raw_max,
                raw_mean,
                need_mean,
            );
        }
    }
    #[cfg(target_pointer_width = "32")]
    if shift == 1
        && fmt == DirectLumaFormat::Plane1Bpp
        && TILE == 2
        && n_rows == 2
        && width >= 4
        && (src_data.as_ptr() as usize & 3) == 0
        && (src_stride & 3) == 0
    {
        return box2_tile_row_stats_swar32(
            src_data,
            src_stride,
            width,
            y0,
            ring_slot,
            ring_stride,
            raw_min,
            raw_max,
            raw_mean,
            need_mean,
        );
    }

    let src_row_bytes = (width << shift) * fmt.bytes_per_pixel();
    for r in 0..n_rows {
        let y = y0 + r;
        let dst_row = &mut ring_slot[r * ring_stride..r * ring_stride + width];
        if shift == 1 {
            let s0 = (y * 2) * src_stride;
            let s1 = s0 + src_stride;
            if let (Some(r0), Some(r1)) = (
                src_data.get(s0..s0 + src_row_bytes),
                src_data.get(s1..s1 + src_row_bytes),
            ) {
                eidos_frame::box2_row_direct(fmt, r0, r1, dst_row, width);
            }
        } else if strided_coarse {
            let (s0, s1) = match fmt {
                DirectLumaFormat::Bayer8 => {
                    let r2 = (y * 4 + 2) * src_stride;
                    (r2, r2 + src_stride)
                }
                _ => {
                    let r2 = (y * 4 + 2) * src_stride;
                    (r2, r2)
                }
            };
            if let (Some(r0), Some(r1)) = (
                src_data.get(s0..s0 + src_row_bytes),
                src_data.get(s1..s1 + src_row_bytes),
            ) {
                eidos_frame::box4_coarse_row_direct(fmt, r0, r1, dst_row, width);
            }
        } else {
            let s0 = (y * 4) * src_stride;
            let s1 = s0 + src_stride;
            let s2 = s1 + src_stride;
            let s3 = s2 + src_stride;
            if let (Some(r0), Some(r1), Some(r2), Some(r3)) = (
                src_data.get(s0..s0 + src_row_bytes),
                src_data.get(s1..s1 + src_row_bytes),
                src_data.get(s2..s2 + src_row_bytes),
                src_data.get(s3..s3 + src_row_bytes),
            ) {
                eidos_frame::box4_row_direct(fmt, r0, r1, r2, r3, dst_row, width);
            }
        }
    }
    let mut row_ptrs: [&[u8]; 8] = [&[]; 8];
    for (r, slot) in row_ptrs.iter_mut().enumerate().take(n_rows) {
        *slot = &ring_slot[r * ring_stride..r * ring_stride + width];
    }
    reduce_rows_stats::<TILE>(
        &row_ptrs[..n_rows],
        width,
        raw_min,
        raw_max,
        raw_mean,
        need_mean,
    )
}

/// Emits foreground runs for one row `row[..width]` using per-tile cutoffs.
#[inline]
fn threshold_row_with_cutoffs<const TILE: usize>(
    row: &[u8],
    cut: &[u8],
    width: usize,
    polarity: ThresholdPolarity,
    runs: &mut CompactRunImage,
) {
    const NO_RUN: usize = usize::MAX;
    let invert = polarity == ThresholdPolarity::BinaryInv;
    let mut run_start = NO_RUN;
    #[allow(unused_mut)]
    let mut x = 0usize;

    #[cfg(all(feature = "x86", target_arch = "x86_64"))]
    if invert
        && eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2)
        && width >= 32
    {
        #[allow(unsafe_code)]
        unsafe {
            x = threshold_row_inv_avx2::<TILE>(row, cut, width, &mut run_start, runs);
        }
    }

    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if invert && width >= 16 {
        #[allow(unsafe_code)]
        unsafe {
            x = threshold_row_inv_neon::<TILE>(row, cut, width, &mut run_start, runs);
        }
    }

    let tw = width.div_ceil(TILE);
    let mut tx = x / TILE;
    if tx < tw {
        let row_aligned = (row.as_ptr() as usize) & 3 == 0;
        let cut_aligned = (cut.as_ptr() as usize) & 3 == 0;
        runs.with_reserved_row(width / 2 + 2, |writer| {
            let mut local_start = run_start;
            while tx < tw {
                // Bulk-skip 4 flat tiles (`4 * TILE` pixels) in a single 32-bit load.
                if cut_aligned && (tx & 3) == 0 && tx + 4 <= tw {
                    #[allow(unsafe_code)]
                    let c4 = unsafe { core::ptr::read(cut.as_ptr().add(tx).cast::<u32>()) };
                    if c4 == 0 {
                        if local_start != NO_RUN {
                            writer.push(RowRun {
                                start_x: local_start as u16,
                                end_x: (tx * TILE) as u16,
                            });
                            local_start = NO_RUN;
                        }
                        tx += 4;
                        continue;
                    }
                    // Fast aligned 32-bit 4-pixel word threshold for TILE == 2 (2 tiles per u32).
                    if TILE == 2 && invert && row_aligned && (tx * 2 + 8) <= width {
                        let x0 = tx * 2;
                        let c0 = (c4 & 0xFF) as u8;
                        let c1 = ((c4 >> 8) & 0xFF) as u8;
                        let c2 = ((c4 >> 16) & 0xFF) as u8;
                        let c3 = (c4 >> 24) as u8;
                        #[allow(unsafe_code)]
                        let (w0, w1) = unsafe {
                            let p = row.as_ptr().add(x0).cast::<u32>();
                            (
                                u32::from_le(core::ptr::read(p)),
                                u32::from_le(core::ptr::read(p.add(1))),
                            )
                        };
                        let bits = u32::from(((w0 & 0xFF) as u8) < c0)
                            | (u32::from((((w0 >> 8) & 0xFF) as u8) < c0) << 1)
                            | (u32::from((((w0 >> 16) & 0xFF) as u8) < c1) << 2)
                            | (u32::from(((w0 >> 24) as u8) < c1) << 3)
                            | (u32::from(((w1 & 0xFF) as u8) < c2) << 4)
                            | (u32::from((((w1 >> 8) & 0xFF) as u8) < c2) << 5)
                            | (u32::from((((w1 >> 16) & 0xFF) as u8) < c3) << 6)
                            | (u32::from(((w1 >> 24) as u8) < c3) << 7);
                        local_start = append_bit_runs_reserved(bits, 8, x0, local_start, writer);
                        tx += 4;
                        continue;
                    }
                }
                let c = cut[tx];
                let x0 = tx * TILE;
                let x1 = (x0 + TILE).min(width);
                if c == 0 {
                    if local_start != NO_RUN {
                        writer.push(RowRun {
                            start_x: local_start as u16,
                            end_x: x0 as u16,
                        });
                        local_start = NO_RUN;
                    }
                    tx += 1;
                    continue;
                }
                let mut bits = 0u32;
                if invert {
                    for (i, &px) in row[x0..x1].iter().enumerate() {
                        bits |= u32::from(px < c) << i;
                    }
                } else {
                    for (i, &px) in row[x0..x1].iter().enumerate() {
                        bits |= u32::from(px >= c) << i;
                    }
                }
                local_start = append_bit_runs_reserved(bits, x1 - x0, x0, local_start, writer);
                tx += 1;
            }
            run_start = local_start;
        });
    }

    if run_start != NO_RUN {
        runs.push_run_reserved(RowRun {
            start_x: run_start as u16,
            end_x: width as u16,
        });
    }
}

#[inline(always)]
fn append_bit_runs_reserved(
    mut bits: u32,
    len: usize,
    base_x: usize,
    mut run_start: usize,
    writer: &mut crate::types::ReservedRowRuns<'_>,
) -> usize {
    const NO_RUN: usize = usize::MAX;
    if bits == 0 {
        if run_start != NO_RUN {
            writer.push(RowRun {
                start_x: run_start as u16,
                end_x: base_x as u16,
            });
            return NO_RUN;
        }
        return NO_RUN;
    }
    let full_mask = if len >= 32 {
        u32::MAX
    } else {
        (1u32 << len) - 1
    };
    if bits == full_mask {
        if run_start == NO_RUN {
            run_start = base_x;
        }
        return run_start;
    }
    let mut pos = 0usize;
    if run_start != NO_RUN {
        let ones = bits.trailing_ones() as usize;
        if ones == len {
            return run_start;
        }
        writer.push(RowRun {
            start_x: run_start as u16,
            end_x: (base_x + ones) as u16,
        });
        bits >>= ones;
        pos += ones;
    }
    while bits != 0 {
        let zeros = bits.trailing_zeros() as usize;
        pos += zeros;
        bits >>= zeros;
        let ones = bits.trailing_ones() as usize;
        let start = base_x + pos;
        if pos + ones == len {
            return start;
        }
        writer.push(RowRun {
            start_x: start as u16,
            end_x: (start + ones) as u16,
        });
        pos += ones;
        bits >>= ones;
    }
    NO_RUN
}

#[cfg(target_pointer_width = "32")]
fn reduce_full_tile_rows_stats_swar32<const TILE: usize>(
    rows: &[&[u8]],
    width: usize,
    raw_min: &mut [u8],
    raw_max: &mut [u8],
    raw_mean: &mut [u8],
    need_mean: bool,
) -> (usize, u8, u8) {
    let mut row_min = u8::MAX;
    let mut row_max = 0u8;
    if TILE == 2 {
        let r0 = rows[0];
        let r1 = rows[1];
        if ((r0.as_ptr() as usize) & 3) != 0 || ((r1.as_ptr() as usize) & 3) != 0 {
            return (0, row_min, row_max);
        }
        let words = width / 4;
        let mut tx = 0usize;
        for w in 0..words {
            #[allow(unsafe_code)]
            let (a, b) = unsafe {
                (
                    u32::from_le(core::ptr::read(r0.as_ptr().cast::<u32>().add(w))),
                    u32::from_le(core::ptr::read(r1.as_ptr().cast::<u32>().add(w))),
                )
            };
            let a0 = (a & 0xFF) as u8;
            let a1 = ((a >> 8) & 0xFF) as u8;
            let b0 = (b & 0xFF) as u8;
            let b1 = ((b >> 8) & 0xFF) as u8;
            let mn0 = a0.min(a1).min(b0.min(b1));
            let mx0 = a0.max(a1).max(b0.max(b1));
            raw_min[tx] = mn0;
            raw_max[tx] = mx0;
            if need_mean {
                let s0 = u32::from(a0) + u32::from(a1) + u32::from(b0) + u32::from(b1);
                raw_mean[tx] = ((s0 + 2) >> 2) as u8;
            }
            let a2 = ((a >> 16) & 0xFF) as u8;
            let a3 = (a >> 24) as u8;
            let b2 = ((b >> 16) & 0xFF) as u8;
            let b3 = (b >> 24) as u8;
            let mn1 = a2.min(a3).min(b2.min(b3));
            let mx1 = a2.max(a3).max(b2.max(b3));
            raw_min[tx + 1] = mn1;
            raw_max[tx + 1] = mx1;
            row_min = row_min.min(mn0.min(mn1));
            row_max = row_max.max(mx0.max(mx1));
            if need_mean {
                let s1 = u32::from(a2) + u32::from(a3) + u32::from(b2) + u32::from(b3);
                raw_mean[tx + 1] = ((s1 + 2) >> 2) as u8;
            }
            tx += 2;
        }
        return (tx, row_min, row_max);
    }
    if TILE == 4 {
        if rows.iter().any(|r| ((r.as_ptr() as usize) & 3) != 0) {
            return (0, row_min, row_max);
        }
        let words = width / 4;
        for tx in 0..words {
            let mut mn = u8::MAX;
            let mut mx = 0u8;
            let mut sum = 0u32;
            for r in rows {
                #[allow(unsafe_code)]
                let v = unsafe { u32::from_le(core::ptr::read(r.as_ptr().cast::<u32>().add(tx))) };
                let p0 = (v & 0xFF) as u8;
                let p1 = ((v >> 8) & 0xFF) as u8;
                let p2 = ((v >> 16) & 0xFF) as u8;
                let p3 = (v >> 24) as u8;
                mn = mn.min(p0.min(p1).min(p2.min(p3)));
                mx = mx.max(p0.max(p1).max(p2.max(p3)));
                if need_mean {
                    let pair = (v & 0x00FF_00FF) + ((v >> 8) & 0x00FF_00FF);
                    sum += (pair & 0xFFFF) + (pair >> 16);
                }
            }
            raw_min[tx] = mn;
            raw_max[tx] = mx;
            row_min = row_min.min(mn);
            row_max = row_max.max(mx);
            if need_mean {
                raw_mean[tx] = ((sum + 8) >> 4) as u8;
            }
        }
        return (words, row_min, row_max);
    }
    (0, row_min, row_max)
}

/// Fused 32-bit SWAR 2x2 box downscale + `TILE = 2` tile `(min, max, mean)`
/// reduction for aligned 1-bpp source planes on 32-bit MCUs, eliminating the
/// second pass over `ring_slot`.
#[cfg(target_pointer_width = "32")]
#[allow(clippy::too_many_arguments)]
fn box2_tile_row_stats_swar32(
    src_data: &[u8],
    src_stride: usize,
    width: usize,
    y0: usize,
    ring_slot: &mut [u8],
    ring_stride: usize,
    raw_min: &mut [u8],
    raw_max: &mut [u8],
    raw_mean: &mut [u8],
    need_mean: bool,
) -> (u8, u8) {
    #[inline(always)]
    fn box2_pair_swar(top: u32, bot: u32) -> (u8, u8) {
        let sum = (top & 0x00FF_00FF)
            + ((top >> 8) & 0x00FF_00FF)
            + (bot & 0x00FF_00FF)
            + ((bot >> 8) & 0x00FF_00FF)
            + 0x0002_0002;
        (((sum >> 2) & 0xFF) as u8, ((sum >> 18) & 0xFF) as u8)
    }

    let s0 = (y0 * 2) * src_stride;
    let s1 = s0 + src_stride;
    let s2 = s1 + src_stride;
    let s3 = s2 + src_stride;
    let mut row_min = u8::MAX;
    let mut row_max = 0u8;
    let groups = width / 4;
    let src_ptr = src_data.as_ptr();
    let dst0_ptr = ring_slot.as_mut_ptr();
    let dst1_ptr = ring_slot[ring_stride..].as_mut_ptr();

    let mut tx = 0usize;
    for g in 0..groups {
        let w = g * 2;
        #[allow(unsafe_code)]
        let (t0a, t0b, b0a, b0b, t1a, t1b, b1a, b1b) = unsafe {
            let p0 = src_ptr.add(s0).cast::<u32>();
            let p1 = src_ptr.add(s1).cast::<u32>();
            let p2 = src_ptr.add(s2).cast::<u32>();
            let p3 = src_ptr.add(s3).cast::<u32>();
            (
                u32::from_le(core::ptr::read(p0.add(w))),
                u32::from_le(core::ptr::read(p0.add(w + 1))),
                u32::from_le(core::ptr::read(p1.add(w))),
                u32::from_le(core::ptr::read(p1.add(w + 1))),
                u32::from_le(core::ptr::read(p2.add(w))),
                u32::from_le(core::ptr::read(p2.add(w + 1))),
                u32::from_le(core::ptr::read(p3.add(w))),
                u32::from_le(core::ptr::read(p3.add(w + 1))),
            )
        };
        let (a0, a1) = box2_pair_swar(t0a, b0a);
        let (a2, a3) = box2_pair_swar(t0b, b0b);
        let (c0, c1) = box2_pair_swar(t1a, b1a);
        let (c2, c3) = box2_pair_swar(t1b, b1b);
        let out0 =
            u32::from(a0) | (u32::from(a1) << 8) | (u32::from(a2) << 16) | (u32::from(a3) << 24);
        let out1 =
            u32::from(c0) | (u32::from(c1) << 8) | (u32::from(c2) << 16) | (u32::from(c3) << 24);
        #[allow(unsafe_code)]
        unsafe {
            core::ptr::write(dst0_ptr.cast::<u32>().add(g), out0.to_le());
            core::ptr::write(dst1_ptr.cast::<u32>().add(g), out1.to_le());
        }
        let mn0 = a0.min(a1).min(c0.min(c1));
        let mx0 = a0.max(a1).max(c0.max(c1));
        raw_min[tx] = mn0;
        raw_max[tx] = mx0;
        if need_mean {
            let m0 = (u32::from(a0) + u32::from(a1) + u32::from(c0) + u32::from(c1) + 2) >> 2;
            raw_mean[tx] = m0 as u8;
        }
        let mn1 = a2.min(a3).min(c2.min(c3));
        let mx1 = a2.max(a3).max(c2.max(c3));
        raw_min[tx + 1] = mn1;
        raw_max[tx + 1] = mx1;
        if need_mean {
            let m1 = (u32::from(a2) + u32::from(a3) + u32::from(c2) + u32::from(c3) + 2) >> 2;
            raw_mean[tx + 1] = m1 as u8;
        }
        row_min = row_min.min(mn0.min(mn1));
        row_max = row_max.max(mx0.max(mx1));
        tx += 2;
    }

    let x = groups * 4;
    if x < width {
        for r in 0..2 {
            let r_top = ((y0 + r) * 2) * src_stride;
            let r_bot = r_top + src_stride;
            let dst = &mut ring_slot[r * ring_stride..r * ring_stride + width];
            for col in x..width {
                let sx = col * 2;
                let sum = u16::from(src_data[r_top + sx])
                    + u16::from(src_data[r_top + sx + 1])
                    + u16::from(src_data[r_bot + sx])
                    + u16::from(src_data[r_bot + sx + 1]);
                dst[col] = ((sum + 2) >> 2) as u8;
            }
        }
        let tw = width.div_ceil(2);
        while tx < tw {
            let x0 = tx * 2;
            let x1 = (x0 + 2).min(width);
            let mut mn = u8::MAX;
            let mut mx = 0u8;
            let mut sum = 0u32;
            for r in 0..2 {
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
                let count = ((x1 - x0) * 2) as u32;
                raw_mean[tx] = ((sum + (count >> 1)) / count.max(1)) as u8;
            }
            tx += 1;
        }
    }
    (row_min, row_max)
}

#[inline(always)]
fn ensure_slot_h3(
    work: &mut TileWork,
    slot: usize,
    tw: usize,
    tw_pad: usize,
    need_mean: bool,
    slot_range: &[(u8, u8); 3],
    slot_h3_ready: &mut [bool; 3],
) {
    if !slot_h3_ready[slot] {
        let off = slot * tw_pad;
        h3_filter(
            &work.raw_min[off..off + tw],
            &work.raw_max[off..off + tw],
            &work.raw_mean[off..off + tw],
            &mut work.h_min[off..off + tw],
            &mut work.h_max[off..off + tw],
            &mut work.h_mean[off..off + tw],
            tw,
            need_mean,
            slot_range[slot],
        );
        slot_h3_ready[slot] = true;
    }
}

#[allow(clippy::too_many_arguments)]
fn tile_plane_runs_range(
    config: TileExtremaConfig,
    polarity: ThresholdPolarity,
    data: &[u8],
    stride: usize,
    width: usize,
    height: usize,
    work: &mut TileWork,
    dst: &mut CompactRunImage,
) -> EidosResult<()> {
    match normalize_tile(config.tile) {
        8 => tile_plane_runs_range_const::<8>(
            config, polarity, data, stride, width, height, work, dst,
        ),
        4 => tile_plane_runs_range_const::<4>(
            config, polarity, data, stride, width, height, work, dst,
        ),
        _ => tile_plane_runs_range_const::<2>(
            config, polarity, data, stride, width, height, work, dst,
        ),
    }
}

#[allow(clippy::too_many_arguments)]
fn tile_plane_runs_range_const<const TILE: usize>(
    config: TileExtremaConfig,
    polarity: ThresholdPolarity,
    data: &[u8],
    stride: usize,
    width: usize,
    height: usize,
    work: &mut TileWork,
    dst: &mut CompactRunImage,
) -> EidosResult<()> {
    dst.reset_dimensions(width as u32, height as u32)?;
    dst.reserve_runs(width.saturating_mul(height).saturating_div(32));
    if height == 0 || width == 0 {
        return Ok(());
    }
    if stride < width || data.len() < (height - 1) * stride + width {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "tile-extrema plane buffer shorter than width x height",
        });
    }

    let need_mean = matches!(
        config.mode,
        TileCutoffMode::GaussianMean { .. }
            | TileCutoffMode::AdaptiveMean { .. }
            | TileCutoffMode::HybridMeanMid { .. }
    );
    let tw = width.div_ceil(TILE);
    let th = height.div_ceil(TILE);
    let (tw_pad, _) = work.ensure(width, TILE);

    let compute_tile_row_raw = |ty: usize, slot: usize, work: &mut TileWork| -> (u8, u8) {
        let y0 = ty * TILE;
        let y1 = (y0 + TILE).min(height);
        let n_rows = y1 - y0;
        let mut row_refs: [&[u8]; 8] = [&[]; 8];
        for (r, rref) in row_refs.iter_mut().enumerate().take(n_rows) {
            let off = (y0 + r) * stride;
            *rref = &data[off..off + width];
        }
        let off = slot * tw_pad;
        reduce_rows_stats::<TILE>(
            &row_refs[..n_rows],
            width,
            &mut work.raw_min[off..off + tw_pad],
            &mut work.raw_max[off..off + tw_pad],
            &mut work.raw_mean[off..off + tw_pad],
            need_mean,
        )
    };

    let min_c = config.min_contrast.max(1);
    let mut slot_range = [(0u8, 0u8); 3];
    let mut slot_h3_ready = [false; 3];
    slot_range[1] = compute_tile_row_raw(0, 1, work);

    let mut prev_slot = 0usize;
    let mut curr_slot = 1usize;
    let mut next_slot = 2usize;

    for ty in 0..th {
        let p_slot = if ty == 0 { curr_slot } else { prev_slot };
        let next_ty = (ty + 1).min(th - 1);
        let n_slot = if next_ty == ty {
            curr_slot
        } else {
            slot_range[next_slot] = compute_tile_row_raw(next_ty, next_slot, work);
            slot_h3_ready[next_slot] = false;
            next_slot
        };

        let band_min = slot_range[p_slot]
            .0
            .min(slot_range[curr_slot].0)
            .min(slot_range[n_slot].0);
        let band_max = slot_range[p_slot]
            .1
            .max(slot_range[curr_slot].1)
            .max(slot_range[n_slot].1);
        let any_active = if band_max.wrapping_sub(band_min) < min_c {
            false
        } else {
            ensure_slot_h3(
                work,
                p_slot,
                tw,
                tw_pad,
                need_mean,
                &slot_range,
                &mut slot_h3_ready,
            );
            ensure_slot_h3(
                work,
                curr_slot,
                tw,
                tw_pad,
                need_mean,
                &slot_range,
                &mut slot_h3_ready,
            );
            ensure_slot_h3(
                work,
                n_slot,
                tw,
                tw_pad,
                need_mean,
                &slot_range,
                &mut slot_h3_ready,
            );
            let p_off = p_slot * tw_pad;
            let c_off = curr_slot * tw_pad;
            let n_off = n_slot * tw_pad;
            v3_cutoffs(
                &work.h_min[p_off..p_off + tw],
                &work.h_min[c_off..c_off + tw],
                &work.h_min[n_off..n_off + tw],
                &work.h_max[p_off..p_off + tw],
                &work.h_max[c_off..c_off + tw],
                &work.h_max[n_off..n_off + tw],
                &work.h_mean[p_off..p_off + tw],
                &work.h_mean[c_off..c_off + tw],
                &work.h_mean[n_off..n_off + tw],
                &mut work.cutoffs,
                tw,
                config.min_contrast,
                config.mode,
            )
        };

        let y0 = ty * TILE;
        let y1 = (y0 + TILE).min(height);
        if !any_active {
            for y in y0..y1 {
                dst.begin_row(y);
                dst.end_row(y);
            }
        } else {
            for y in y0..y1 {
                dst.begin_row(y);
                let off = y * stride;
                threshold_row_with_cutoffs::<TILE>(
                    &data[off..off + width],
                    &work.cutoffs,
                    width,
                    polarity,
                    dst,
                );
                dst.end_row(y);
            }
        }

        let tmp = prev_slot;
        prev_slot = curr_slot;
        curr_slot = next_slot;
        next_slot = tmp;
    }

    dst.finish_rows();
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn tile_luma_runs_range(
    config: TileExtremaConfig,
    polarity: ThresholdPolarity,
    rows: &LumaRows<'_>,
    row_start: usize,
    row_end: usize,
    work: &mut TileWork,
    dst: &mut CompactRunImage,
    box4_out: Option<&mut [u8]>,
) -> EidosResult<()> {
    match normalize_tile(config.tile) {
        8 => tile_luma_runs_range_const::<8>(
            config, polarity, rows, row_start, row_end, work, dst, box4_out,
        ),
        4 => tile_luma_runs_range_const::<4>(
            config, polarity, rows, row_start, row_end, work, dst, box4_out,
        ),
        _ => tile_luma_runs_range_const::<2>(
            config, polarity, rows, row_start, row_end, work, dst, box4_out,
        ),
    }
}

#[allow(clippy::too_many_arguments)]
fn tile_luma_runs_range_const<const TILE: usize>(
    config: TileExtremaConfig,
    polarity: ThresholdPolarity,
    rows: &LumaRows<'_>,
    row_start: usize,
    row_end: usize,
    work: &mut TileWork,
    dst: &mut CompactRunImage,
    mut box4_out: Option<&mut [u8]>,
) -> EidosResult<()> {
    let height = rows.len();
    let width = rows.width();
    let row_start = row_start.min(height);
    let row_end = row_end.min(height);
    let band_height = row_end.saturating_sub(row_start);
    dst.reset_dimensions(width as u32, band_height as u32)?;
    dst.reserve_runs(width.saturating_mul(band_height).saturating_div(32));
    if band_height == 0 || width == 0 {
        return Ok(());
    }

    let cw = width / 2;
    let ch = height / 2;
    let emit_box4 = TILE == 2 && cw > 0 && ch > 0 && box4_out.is_some();
    let need_mean = emit_box4
        || matches!(
            config.mode,
            TileCutoffMode::GaussianMean { .. }
                | TileCutoffMode::AdaptiveMean { .. }
                | TileCutoffMode::HybridMeanMid { .. }
        );
    let tw = width.div_ceil(TILE);
    let th = height.div_ceil(TILE);
    let (tw_pad, _) = work.ensure(width, TILE);

    let ty_start = row_start / TILE;
    let ty_end = row_end.div_ceil(TILE);
    let direct_1bpp = matches!(
        rows.kind(),
        eidos_frame::LumaSourceKind::Native | eidos_frame::LumaSourceKind::Nv12
    );
    let mut row_scratch: [Vec<u8>; 8] = Default::default();
    if !direct_1bpp {
        for buf in row_scratch.iter_mut().take(TILE) {
            buf.resize(width, 0);
        }
    }

    let compute_tile_row_raw = |ty: usize,
                                slot: usize,
                                row_scratch: &mut [Vec<u8>; 8],
                                work: &mut TileWork|
     -> EidosResult<(u8, u8)> {
        let y0 = ty * TILE;
        let y1 = (y0 + TILE).min(height);
        let n_rows = y1 - y0;
        let off = slot * tw_pad;
        let range = if direct_1bpp {
            let mut row_refs: [&[u8]; 8] = [&[]; 8];
            for (r, rref) in row_refs.iter_mut().enumerate().take(n_rows) {
                *rref = &rows.row(y0 + r)?.data()[..width];
            }
            reduce_rows_stats::<TILE>(
                &row_refs[..n_rows],
                width,
                &mut work.raw_min[off..off + tw_pad],
                &mut work.raw_max[off..off + tw_pad],
                &mut work.raw_mean[off..off + tw_pad],
                need_mean,
            )
        } else {
            for (r, buf) in row_scratch.iter_mut().enumerate().take(n_rows) {
                rows.row(y0 + r)?.copy_luma_to(&mut buf[..width])?;
            }
            let mut row_refs: [&[u8]; 8] = [&[]; 8];
            for (r, rref) in row_refs.iter_mut().enumerate().take(n_rows) {
                *rref = &row_scratch[r][..width];
            }
            reduce_rows_stats::<TILE>(
                &row_refs[..n_rows],
                width,
                &mut work.raw_min[off..off + tw_pad],
                &mut work.raw_max[off..off + tw_pad],
                &mut work.raw_mean[off..off + tw_pad],
                need_mean,
            )
        };
        Ok(range)
    };

    let mut store_box4 = |ty: usize, raw_mean: &[u8]| {
        if emit_box4
            && ty >= ty_start
            && ty < ty_end
            && ty < ch
            && let Some(buf) = box4_out.as_deref_mut()
        {
            let row_off = (ty - ty_start) * cw;
            if let Some(dst_row) = buf.get_mut(row_off..row_off + cw) {
                dst_row.copy_from_slice(&raw_mean[..cw]);
            }
        }
    };

    let min_c = config.min_contrast.max(1);
    let mut slot_range = [(0u8, 0u8); 3];
    let mut slot_h3_ready = [false; 3];
    if ty_start > 0 {
        slot_range[0] = compute_tile_row_raw(ty_start - 1, 0, &mut row_scratch, work)?;
    }
    slot_range[1] = compute_tile_row_raw(ty_start, 1, &mut row_scratch, work)?;
    store_box4(ty_start, &work.raw_mean[tw_pad..tw_pad + tw]);

    let mut prev_slot = 0usize;
    let mut curr_slot = 1usize;
    let mut next_slot = 2usize;

    for ty in ty_start..ty_end {
        let p_slot = if ty == 0 { curr_slot } else { prev_slot };
        let next_ty = (ty + 1).min(th - 1);
        let n_slot = if next_ty == ty {
            curr_slot
        } else {
            slot_range[next_slot] =
                compute_tile_row_raw(next_ty, next_slot, &mut row_scratch, work)?;
            slot_h3_ready[next_slot] = false;
            let n_off = next_slot * tw_pad;
            store_box4(next_ty, &work.raw_mean[n_off..n_off + tw]);
            next_slot
        };

        let band_min = slot_range[p_slot]
            .0
            .min(slot_range[curr_slot].0)
            .min(slot_range[n_slot].0);
        let band_max = slot_range[p_slot]
            .1
            .max(slot_range[curr_slot].1)
            .max(slot_range[n_slot].1);
        let any_active = if band_max.wrapping_sub(band_min) < min_c {
            false
        } else {
            ensure_slot_h3(
                work,
                p_slot,
                tw,
                tw_pad,
                need_mean,
                &slot_range,
                &mut slot_h3_ready,
            );
            ensure_slot_h3(
                work,
                curr_slot,
                tw,
                tw_pad,
                need_mean,
                &slot_range,
                &mut slot_h3_ready,
            );
            ensure_slot_h3(
                work,
                n_slot,
                tw,
                tw_pad,
                need_mean,
                &slot_range,
                &mut slot_h3_ready,
            );
            let p_off = p_slot * tw_pad;
            let c_off = curr_slot * tw_pad;
            let n_off = n_slot * tw_pad;
            v3_cutoffs(
                &work.h_min[p_off..p_off + tw],
                &work.h_min[c_off..c_off + tw],
                &work.h_min[n_off..n_off + tw],
                &work.h_max[p_off..p_off + tw],
                &work.h_max[c_off..c_off + tw],
                &work.h_max[n_off..n_off + tw],
                &work.h_mean[p_off..p_off + tw],
                &work.h_mean[c_off..c_off + tw],
                &work.h_mean[n_off..n_off + tw],
                &mut work.cutoffs,
                tw,
                config.min_contrast,
                config.mode,
            )
        };

        let y0 = (ty * TILE).max(row_start);
        let y1 = ((ty + 1) * TILE).min(row_end);
        if !any_active {
            for y in y0..y1 {
                let local_y = y - row_start;
                dst.begin_row(local_y);
                dst.end_row(local_y);
            }
        } else {
            for y in y0..y1 {
                let local_y = y - row_start;
                dst.begin_row(local_y);
                if direct_1bpp {
                    let row = &rows.row(y)?.data()[..width];
                    threshold_row_with_cutoffs::<TILE>(row, &work.cutoffs, width, polarity, dst);
                } else {
                    rows.row(y)?.copy_luma_to(&mut row_scratch[0][..width])?;
                    threshold_row_with_cutoffs::<TILE>(
                        &row_scratch[0][..width],
                        &work.cutoffs,
                        width,
                        polarity,
                        dst,
                    );
                }
                dst.end_row(local_y);
            }
        }

        let tmp = prev_slot;
        prev_slot = curr_slot;
        curr_slot = next_slot;
        next_slot = tmp;
    }

    dst.finish_rows();
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn tile_box_downscaled_runs_range(
    config: TileExtremaConfig,
    polarity: ThresholdPolarity,
    fmt: DirectLumaFormat,
    src_data: &[u8],
    src_stride: usize,
    shift: u32,
    strided_coarse: bool,
    width: usize,
    height: usize,
    row_start: usize,
    row_end: usize,
    work: &mut TileWork,
    dst: &mut CompactRunImage,
    box4_out: Option<&mut [u8]>,
) -> EidosResult<()> {
    match normalize_tile(config.tile) {
        8 => tile_box_downscaled_runs_range_const::<8>(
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
            work,
            dst,
            box4_out,
        ),
        4 => tile_box_downscaled_runs_range_const::<4>(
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
            work,
            dst,
            box4_out,
        ),
        _ => tile_box_downscaled_runs_range_const::<2>(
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
            work,
            dst,
            box4_out,
        ),
    }
}

#[allow(clippy::too_many_arguments)]
fn tile_box_downscaled_runs_range_const<const TILE: usize>(
    config: TileExtremaConfig,
    polarity: ThresholdPolarity,
    fmt: DirectLumaFormat,
    src_data: &[u8],
    src_stride: usize,
    shift: u32,
    strided_coarse: bool,
    width: usize,
    height: usize,
    row_start: usize,
    row_end: usize,
    work: &mut TileWork,
    dst: &mut CompactRunImage,
    mut box4_out: Option<&mut [u8]>,
) -> EidosResult<()> {
    let row_start = row_start.min(height);
    let row_end = row_end.min(height);
    let band_height = row_end.saturating_sub(row_start);
    dst.reset_dimensions(width as u32, band_height as u32)?;
    dst.reserve_runs(width.saturating_mul(band_height).saturating_div(32));
    if band_height == 0 || width == 0 {
        return Ok(());
    }

    let cw = width / 2;
    let ch = height / 2;
    let emit_box4 = TILE == 2 && cw > 0 && ch > 0 && box4_out.is_some();
    let need_mean = emit_box4
        || matches!(
            config.mode,
            TileCutoffMode::GaussianMean { .. }
                | TileCutoffMode::AdaptiveMean { .. }
                | TileCutoffMode::HybridMeanMid { .. }
        );
    let tw = width.div_ceil(TILE);
    let th = height.div_ceil(TILE);
    let (tw_pad, ring_stride) = work.ensure(width, TILE);
    let slot_bytes = TILE * ring_stride;

    #[allow(unsafe_code)]
    let ring: &mut [u8] = unsafe {
        core::slice::from_raw_parts_mut(work.ring_u32.as_mut_ptr().cast::<u8>(), 2 * slot_bytes)
    };

    let ty_start = row_start / TILE;
    let ty_end = row_end.div_ceil(TILE);

    let mut store_box4 = |ty: usize, raw_mean: &[u8]| {
        if emit_box4
            && ty >= ty_start
            && ty < ty_end
            && ty < ch
            && let Some(buf) = box4_out.as_deref_mut()
        {
            let row_off = (ty - ty_start) * cw;
            if let Some(dst_row) = buf.get_mut(row_off..row_off + cw) {
                dst_row.copy_from_slice(&raw_mean[..cw]);
            }
        }
    };

    let min_c = config.min_contrast.max(1);
    let mut slot_range = [(0u8, 0u8); 3];
    let mut slot_h3_ready = [false; 3];
    if ty_start > 0 {
        let prev_ty = ty_start - 1;
        let py0 = prev_ty * TILE;
        let pn = (py0 + TILE).min(height) - py0;
        slot_range[0] = produce_tile_row_downscaled::<TILE>(
            fmt,
            src_data,
            src_stride,
            shift,
            strided_coarse,
            width,
            py0,
            pn,
            &mut ring[0..slot_bytes],
            ring_stride,
            &mut work.raw_min[0..tw_pad],
            &mut work.raw_max[0..tw_pad],
            &mut work.raw_mean[0..tw_pad],
            need_mean,
        );
    }

    let cy0 = ty_start * TILE;
    let cn = (cy0 + TILE).min(height) - cy0;
    slot_range[1] = produce_tile_row_downscaled::<TILE>(
        fmt,
        src_data,
        src_stride,
        shift,
        strided_coarse,
        width,
        cy0,
        cn,
        &mut ring[0..slot_bytes],
        ring_stride,
        &mut work.raw_min[tw_pad..2 * tw_pad],
        &mut work.raw_max[tw_pad..2 * tw_pad],
        &mut work.raw_mean[tw_pad..2 * tw_pad],
        need_mean,
    );
    store_box4(ty_start, &work.raw_mean[tw_pad..tw_pad + tw]);

    let mut curr_ring = 0usize;
    let mut prev_slot = 0usize;
    let mut curr_slot = 1usize;
    let mut next_slot = 2usize;

    for ty in ty_start..ty_end {
        let next_ring = curr_ring ^ 1;
        let p_slot = if ty == 0 { curr_slot } else { prev_slot };
        let next_ty = (ty + 1).min(th - 1);
        let n_slot = if next_ty == ty {
            curr_slot
        } else {
            let ny0 = next_ty * TILE;
            let nn = (ny0 + TILE).min(height) - ny0;
            let n_off = next_slot * tw_pad;
            slot_range[next_slot] = produce_tile_row_downscaled::<TILE>(
                fmt,
                src_data,
                src_stride,
                shift,
                strided_coarse,
                width,
                ny0,
                nn,
                &mut ring[next_ring * slot_bytes..(next_ring + 1) * slot_bytes],
                ring_stride,
                &mut work.raw_min[n_off..n_off + tw_pad],
                &mut work.raw_max[n_off..n_off + tw_pad],
                &mut work.raw_mean[n_off..n_off + tw_pad],
                need_mean,
            );
            slot_h3_ready[next_slot] = false;
            store_box4(next_ty, &work.raw_mean[n_off..n_off + tw]);
            next_slot
        };

        let band_min = slot_range[p_slot]
            .0
            .min(slot_range[curr_slot].0)
            .min(slot_range[n_slot].0);
        let band_max = slot_range[p_slot]
            .1
            .max(slot_range[curr_slot].1)
            .max(slot_range[n_slot].1);
        let any_active = if band_max.wrapping_sub(band_min) < min_c {
            false
        } else {
            ensure_slot_h3(
                work,
                p_slot,
                tw,
                tw_pad,
                need_mean,
                &slot_range,
                &mut slot_h3_ready,
            );
            ensure_slot_h3(
                work,
                curr_slot,
                tw,
                tw_pad,
                need_mean,
                &slot_range,
                &mut slot_h3_ready,
            );
            ensure_slot_h3(
                work,
                n_slot,
                tw,
                tw_pad,
                need_mean,
                &slot_range,
                &mut slot_h3_ready,
            );
            let p_off = p_slot * tw_pad;
            let c_off = curr_slot * tw_pad;
            let n_off = n_slot * tw_pad;
            v3_cutoffs(
                &work.h_min[p_off..p_off + tw],
                &work.h_min[c_off..c_off + tw],
                &work.h_min[n_off..n_off + tw],
                &work.h_max[p_off..p_off + tw],
                &work.h_max[c_off..c_off + tw],
                &work.h_max[n_off..n_off + tw],
                &work.h_mean[p_off..p_off + tw],
                &work.h_mean[c_off..c_off + tw],
                &work.h_mean[n_off..n_off + tw],
                &mut work.cutoffs,
                tw,
                config.min_contrast,
                config.mode,
            )
        };

        let y0_tile = ty * TILE;
        let y0 = y0_tile.max(row_start);
        let y1 = (y0_tile + TILE).min(row_end);
        if !any_active {
            for y in y0..y1 {
                let local_y = y - row_start;
                dst.begin_row(local_y);
                dst.end_row(local_y);
            }
        } else {
            let curr_buf = &ring[curr_ring * slot_bytes..(curr_ring + 1) * slot_bytes];
            for y in y0..y1 {
                let local_y = y - row_start;
                let r = y - y0_tile;
                let row = &curr_buf[r * ring_stride..r * ring_stride + width];
                dst.begin_row(local_y);
                threshold_row_with_cutoffs::<TILE>(row, &work.cutoffs, width, polarity, dst);
                dst.end_row(local_y);
            }
        }

        curr_ring = next_ring;
        let tmp = prev_slot;
        prev_slot = curr_slot;
        curr_slot = next_slot;
        next_slot = tmp;
    }

    dst.finish_rows();
    Ok(())
}

// ============================================================================
// x86_64 AVX2 SIMD kernels
// ============================================================================
#[cfg(all(feature = "x86", target_arch = "x86_64"))]
#[allow(unsafe_code, clippy::too_many_arguments)]
#[target_feature(enable = "avx2")]
unsafe fn h3_filter_avx2(
    raw_min: &[u8],
    raw_max: &[u8],
    raw_mean: &[u8],
    h_min: &mut [u8],
    h_max: &mut [u8],
    h_mean: &mut [u8],
    tw: usize,
    need_mean: bool,
) -> usize {
    use core::arch::x86_64::*;
    let mut x = 1usize;
    let end = tw - 1;
    let rmin = raw_min.as_ptr();
    let rmax = raw_max.as_ptr();
    let rmean = raw_mean.as_ptr();
    let dmin = h_min.as_mut_ptr();
    let dmax = h_max.as_mut_ptr();
    let dmean = h_mean.as_mut_ptr();
    while x + 32 <= end {
        unsafe {
            let mn_l = _mm256_loadu_si256(rmin.add(x - 1).cast());
            let mn_c = _mm256_loadu_si256(rmin.add(x).cast());
            let mn_r = _mm256_loadu_si256(rmin.add(x + 1).cast());
            _mm256_storeu_si256(
                dmin.add(x).cast(),
                _mm256_min_epu8(_mm256_min_epu8(mn_l, mn_c), mn_r),
            );

            let mx_l = _mm256_loadu_si256(rmax.add(x - 1).cast());
            let mx_c = _mm256_loadu_si256(rmax.add(x).cast());
            let mx_r = _mm256_loadu_si256(rmax.add(x + 1).cast());
            _mm256_storeu_si256(
                dmax.add(x).cast(),
                _mm256_max_epu8(_mm256_max_epu8(mx_l, mx_c), mx_r),
            );

            if need_mean {
                let m_l = _mm256_loadu_si256(rmean.add(x - 1).cast());
                let m_c = _mm256_loadu_si256(rmean.add(x).cast());
                let m_r = _mm256_loadu_si256(rmean.add(x + 1).cast());
                let hm = _mm256_avg_epu8(_mm256_avg_epu8(m_l, m_r), m_c);
                _mm256_storeu_si256(dmean.add(x).cast(), hm);
            }
        }
        x += 32;
    }
    x
}

#[cfg(all(feature = "x86", target_arch = "x86_64"))]
#[allow(unsafe_code, clippy::too_many_arguments)]
#[target_feature(enable = "avx2")]
unsafe fn v3_cutoffs_avx2(
    h_min_a: &[u8],
    h_min_b: &[u8],
    h_min_c: &[u8],
    h_max_a: &[u8],
    h_max_b: &[u8],
    h_max_c: &[u8],
    h_mean_a: &[u8],
    h_mean_b: &[u8],
    h_mean_c: &[u8],
    cut: &mut [u8],
    tw: usize,
    min_contrast: u8,
    mode: TileCutoffMode,
) -> (usize, bool) {
    use core::arch::x86_64::*;
    let min_c = min_contrast.max(1);
    let sign = _mm256_set1_epi8(-128i8);
    let min_c_minus1_s = _mm256_set1_epi8(min_c.wrapping_sub(1).wrapping_sub(128) as i8);
    let ones = _mm256_set1_epi8(1);
    let zero = _mm256_setzero_si256();
    let mut any_vec = zero;
    let mut x = 0usize;
    match mode {
        TileCutoffMode::GaussianMean { offset } => {
            let off_v = _mm256_set1_epi8(offset as i8);
            let off_m1_s = if offset == 0 {
                zero
            } else {
                _mm256_set1_epi8(offset.wrapping_sub(1).wrapping_sub(128) as i8)
            };
            while x + 32 <= tw {
                unsafe {
                    let nmin = _mm256_min_epu8(
                        _mm256_min_epu8(
                            _mm256_loadu_si256(h_min_a.as_ptr().add(x).cast()),
                            _mm256_loadu_si256(h_min_b.as_ptr().add(x).cast()),
                        ),
                        _mm256_loadu_si256(h_min_c.as_ptr().add(x).cast()),
                    );
                    let nmax = _mm256_max_epu8(
                        _mm256_max_epu8(
                            _mm256_loadu_si256(h_max_a.as_ptr().add(x).cast()),
                            _mm256_loadu_si256(h_max_b.as_ptr().add(x).cast()),
                        ),
                        _mm256_loadu_si256(h_max_c.as_ptr().add(x).cast()),
                    );
                    let range = _mm256_sub_epi8(nmax, nmin);
                    let active = _mm256_cmpgt_epi8(_mm256_xor_si256(range, sign), min_c_minus1_s);
                    if _mm256_testz_si256(active, active) != 0 {
                        _mm256_storeu_si256(cut.as_mut_ptr().add(x).cast(), zero);
                        x += 32;
                        continue;
                    }

                    let ma = _mm256_loadu_si256(h_mean_a.as_ptr().add(x).cast());
                    let mb = _mm256_loadu_si256(h_mean_b.as_ptr().add(x).cast());
                    let mc = _mm256_loadu_si256(h_mean_c.as_ptr().add(x).cast());
                    let bg = _mm256_avg_epu8(_mm256_avg_epu8(ma, mc), mb);
                    let ge_off = if offset == 0 {
                        _mm256_set1_epi8(-1)
                    } else {
                        _mm256_cmpgt_epi8(_mm256_xor_si256(bg, sign), off_m1_s)
                    };
                    let c = _mm256_adds_epu8(_mm256_subs_epu8(bg, off_v), ones);
                    let out = _mm256_and_si256(_mm256_and_si256(c, active), ge_off);
                    any_vec = _mm256_or_si256(any_vec, out);
                    _mm256_storeu_si256(cut.as_mut_ptr().add(x).cast(), out);
                }
                x += 32;
            }
        }
        TileCutoffMode::AdaptiveMean {
            offset,
            range_shift,
        } => {
            let off_v = _mm256_set1_epi8(offset as i8);
            let rs = range_shift.min(5);
            let mask_r = _mm256_set1_epi8((0xFFu8 >> rs) as i8);
            while x + 32 <= tw {
                unsafe {
                    let nmin = _mm256_min_epu8(
                        _mm256_min_epu8(
                            _mm256_loadu_si256(h_min_a.as_ptr().add(x).cast()),
                            _mm256_loadu_si256(h_min_b.as_ptr().add(x).cast()),
                        ),
                        _mm256_loadu_si256(h_min_c.as_ptr().add(x).cast()),
                    );
                    let nmax = _mm256_max_epu8(
                        _mm256_max_epu8(
                            _mm256_loadu_si256(h_max_a.as_ptr().add(x).cast()),
                            _mm256_loadu_si256(h_max_b.as_ptr().add(x).cast()),
                        ),
                        _mm256_loadu_si256(h_max_c.as_ptr().add(x).cast()),
                    );
                    let range = _mm256_sub_epi8(nmax, nmin);
                    let active = _mm256_cmpgt_epi8(_mm256_xor_si256(range, sign), min_c_minus1_s);
                    if _mm256_testz_si256(active, active) != 0 {
                        _mm256_storeu_si256(cut.as_mut_ptr().add(x).cast(), zero);
                        x += 32;
                        continue;
                    }

                    let ma = _mm256_loadu_si256(h_mean_a.as_ptr().add(x).cast());
                    let mb = _mm256_loadu_si256(h_mean_b.as_ptr().add(x).cast());
                    let mc = _mm256_loadu_si256(h_mean_c.as_ptr().add(x).cast());
                    let bg = _mm256_avg_epu8(_mm256_avg_epu8(ma, mc), mb);
                    let r_scaled = match rs {
                        0 => bg,
                        1 => _mm256_and_si256(_mm256_srli_epi16::<1>(bg), mask_r),
                        2 => _mm256_and_si256(_mm256_srli_epi16::<2>(bg), mask_r),
                        3 => _mm256_and_si256(_mm256_srli_epi16::<3>(bg), mask_r),
                        4 => _mm256_and_si256(_mm256_srli_epi16::<4>(bg), mask_r),
                        _ => _mm256_and_si256(_mm256_srli_epi16::<5>(bg), mask_r),
                    };
                    let eff_off = _mm256_min_epu8(off_v, r_scaled);
                    let ge_off = _mm256_cmpeq_epi8(_mm256_min_epu8(bg, eff_off), eff_off);
                    let c = _mm256_adds_epu8(_mm256_subs_epu8(bg, eff_off), ones);
                    let out = _mm256_and_si256(_mm256_and_si256(c, active), ge_off);
                    any_vec = _mm256_or_si256(any_vec, out);
                    _mm256_storeu_si256(cut.as_mut_ptr().add(x).cast(), out);
                }
                x += 32;
            }
        }
        TileCutoffMode::HybridMeanMid {
            offset,
            range_shift,
        } => {
            let off_v = _mm256_set1_epi8(offset as i8);
            let rs = range_shift.min(5);
            let mask_r = _mm256_set1_epi8((0xFFu8 >> rs) as i8);
            while x + 32 <= tw {
                unsafe {
                    let nmin = _mm256_min_epu8(
                        _mm256_min_epu8(
                            _mm256_loadu_si256(h_min_a.as_ptr().add(x).cast()),
                            _mm256_loadu_si256(h_min_b.as_ptr().add(x).cast()),
                        ),
                        _mm256_loadu_si256(h_min_c.as_ptr().add(x).cast()),
                    );
                    let nmax = _mm256_max_epu8(
                        _mm256_max_epu8(
                            _mm256_loadu_si256(h_max_a.as_ptr().add(x).cast()),
                            _mm256_loadu_si256(h_max_b.as_ptr().add(x).cast()),
                        ),
                        _mm256_loadu_si256(h_max_c.as_ptr().add(x).cast()),
                    );
                    let range = _mm256_sub_epi8(nmax, nmin);
                    let active = _mm256_cmpgt_epi8(_mm256_xor_si256(range, sign), min_c_minus1_s);
                    if _mm256_testz_si256(active, active) != 0 {
                        _mm256_storeu_si256(cut.as_mut_ptr().add(x).cast(), zero);
                        x += 32;
                        continue;
                    }

                    let ma = _mm256_loadu_si256(h_mean_a.as_ptr().add(x).cast());
                    let mb = _mm256_loadu_si256(h_mean_b.as_ptr().add(x).cast());
                    let mc = _mm256_loadu_si256(h_mean_c.as_ptr().add(x).cast());
                    let bg = _mm256_avg_epu8(_mm256_avg_epu8(ma, mc), mb);
                    let mid = _mm256_avg_epu8(nmin, nmax);
                    let base = _mm256_avg_epu8(mid, bg);
                    let r_scaled = match rs {
                        0 => range,
                        1 => _mm256_and_si256(_mm256_srli_epi16::<1>(range), mask_r),
                        2 => _mm256_and_si256(_mm256_srli_epi16::<2>(range), mask_r),
                        3 => _mm256_and_si256(_mm256_srli_epi16::<3>(range), mask_r),
                        4 => _mm256_and_si256(_mm256_srli_epi16::<4>(range), mask_r),
                        _ => _mm256_and_si256(_mm256_srli_epi16::<5>(range), mask_r),
                    };
                    let eff_off = _mm256_min_epu8(off_v, r_scaled);
                    // `base >= eff_off` iff `min_epu8(base, eff_off) == eff_off`!
                    let ge_off = _mm256_cmpeq_epi8(_mm256_min_epu8(base, eff_off), eff_off);
                    let c = _mm256_adds_epu8(_mm256_subs_epu8(base, eff_off), ones);
                    let out = _mm256_and_si256(_mm256_and_si256(c, active), ge_off);
                    any_vec = _mm256_or_si256(any_vec, out);
                    _mm256_storeu_si256(cut.as_mut_ptr().add(x).cast(), out);
                }
                x += 32;
            }
        }
        TileCutoffMode::Extrema { frac_16, bias } => {
            let bias_pos = _mm256_set1_epi8(bias.max(0));
            let bias_neg = _mm256_set1_epi8(bias.unsigned_abs() as i8);
            while x + 32 <= tw {
                unsafe {
                    let nmin = _mm256_min_epu8(
                        _mm256_min_epu8(
                            _mm256_loadu_si256(h_min_a.as_ptr().add(x).cast()),
                            _mm256_loadu_si256(h_min_b.as_ptr().add(x).cast()),
                        ),
                        _mm256_loadu_si256(h_min_c.as_ptr().add(x).cast()),
                    );
                    let nmax = _mm256_max_epu8(
                        _mm256_max_epu8(
                            _mm256_loadu_si256(h_max_a.as_ptr().add(x).cast()),
                            _mm256_loadu_si256(h_max_b.as_ptr().add(x).cast()),
                        ),
                        _mm256_loadu_si256(h_max_c.as_ptr().add(x).cast()),
                    );
                    let range = _mm256_sub_epi8(nmax, nmin);
                    let active = _mm256_cmpgt_epi8(_mm256_xor_si256(range, sign), min_c_minus1_s);
                    if _mm256_testz_si256(active, active) != 0 {
                        _mm256_storeu_si256(cut.as_mut_ptr().add(x).cast(), zero);
                        x += 32;
                        continue;
                    }
                    let p8 = _mm256_avg_epu8(nmin, nmax);
                    let mut c = if frac_16 >= 8 {
                        p8
                    } else {
                        let p4 = _mm256_avg_epu8(nmin, p8);
                        if frac_16 <= 4 {
                            p4
                        } else {
                            let p6 = _mm256_avg_epu8(p4, p8);
                            match frac_16 {
                                5 => _mm256_avg_epu8(p4, p6),
                                6 => p6,
                                _ => _mm256_avg_epu8(p6, p8),
                            }
                        }
                    };
                    if bias > 0 {
                        c = _mm256_adds_epu8(c, bias_pos);
                    } else if bias < 0 {
                        c = _mm256_max_epu8(_mm256_subs_epu8(c, bias_neg), ones);
                    } else {
                        c = _mm256_max_epu8(c, ones);
                    }
                    let out = _mm256_and_si256(c, active);
                    any_vec = _mm256_or_si256(any_vec, out);
                    _mm256_storeu_si256(cut.as_mut_ptr().add(x).cast(), out);
                }
                x += 32;
            }
        }
    }
    let any_active = _mm256_testz_si256(any_vec, any_vec) == 0;
    (x, any_active)
}

#[cfg(all(feature = "x86", target_arch = "x86_64"))]
#[allow(unsafe_code)]
#[target_feature(enable = "avx2")]
#[inline]
unsafe fn pack_tile_u8_avx2<const TILE: usize>(v: core::arch::x86_64::__m256i, dst: *mut u8) {
    use core::arch::x86_64::*;
    if TILE == 2 {
        let shuf = _mm256_setr_epi8(
            0, 2, 4, 6, 8, 10, 12, 14, -1, -1, -1, -1, -1, -1, -1, -1, 0, 2, 4, 6, 8, 10, 12, 14,
            -1, -1, -1, -1, -1, -1, -1, -1,
        );
        let p = _mm256_permute4x64_epi64::<0xD8>(_mm256_shuffle_epi8(v, shuf));
        unsafe {
            _mm_storeu_si128(dst.cast(), _mm256_castsi256_si128(p));
        }
    } else if TILE == 4 {
        let shuf = _mm256_setr_epi8(
            0, 4, 8, 12, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 0, 4, 8, 12, -1, -1, -1,
            -1, -1, -1, -1, -1, -1, -1, -1, -1,
        );
        let p = _mm256_shuffle_epi8(v, shuf);
        let lo = _mm_cvtsi128_si32(_mm256_castsi256_si128(p)) as u32;
        let hi = _mm_cvtsi128_si32(_mm256_extracti128_si256::<1>(p)) as u32;
        unsafe {
            core::ptr::write_unaligned(dst.cast::<u64>(), u64::from(lo) | (u64::from(hi) << 32));
        }
    } else {
        let shuf = _mm256_setr_epi8(
            0, 8, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 0, 8, -1, -1, -1, -1, -1,
            -1, -1, -1, -1, -1, -1, -1, -1, -1,
        );
        let p = _mm256_shuffle_epi8(v, shuf);
        let lo = _mm_cvtsi128_si32(_mm256_castsi256_si128(p)) as u32 & 0xFFFF;
        let hi = _mm_cvtsi128_si32(_mm256_extracti128_si256::<1>(p)) as u32 & 0xFFFF;
        unsafe {
            core::ptr::write_unaligned(dst.cast::<u32>(), lo | (hi << 16));
        }
    }
}

#[cfg(all(feature = "x86", target_arch = "x86_64"))]
#[allow(unsafe_code)]
#[target_feature(enable = "avx2")]
#[inline]
unsafe fn hmin_hmax_u8_avx2(
    vmin: core::arch::x86_64::__m256i,
    vmax: core::arch::x86_64::__m256i,
) -> (u8, u8) {
    use core::arch::x86_64::*;
    let mn128 = _mm_min_epu8(
        _mm256_castsi256_si128(vmin),
        _mm256_extracti128_si256::<1>(vmin),
    );
    let mn64 = _mm_min_epu8(mn128, _mm_srli_si128::<8>(mn128));
    let mn32 = _mm_min_epu8(mn64, _mm_srli_si128::<4>(mn64));
    let mn16 = _mm_min_epu8(mn32, _mm_srli_si128::<2>(mn32));
    let mn8 = _mm_min_epu8(mn16, _mm_srli_si128::<1>(mn16));

    let mx128 = _mm_max_epu8(
        _mm256_castsi256_si128(vmax),
        _mm256_extracti128_si256::<1>(vmax),
    );
    let mx64 = _mm_max_epu8(mx128, _mm_srli_si128::<8>(mx128));
    let mx32 = _mm_max_epu8(mx64, _mm_srli_si128::<4>(mx64));
    let mx16 = _mm_max_epu8(mx32, _mm_srli_si128::<2>(mx32));
    let mx8 = _mm_max_epu8(mx16, _mm_srli_si128::<1>(mx16));

    (_mm_cvtsi128_si32(mn8) as u8, _mm_cvtsi128_si32(mx8) as u8)
}

#[cfg(all(feature = "x86", target_arch = "x86_64"))]
#[allow(unsafe_code)]
#[target_feature(enable = "avx2")]
#[inline]
unsafe fn reduce_tile_minmax_avx2<const TILE: usize>(
    vmin: core::arch::x86_64::__m256i,
    vmax: core::arch::x86_64::__m256i,
    dst_min: *mut u8,
    dst_max: *mut u8,
) {
    use core::arch::x86_64::*;
    if TILE == 2 {
        let mask_lo = _mm256_set1_epi16(0x00FF);
        let mn1 = _mm256_and_si256(_mm256_min_epu8(vmin, _mm256_srli_epi16::<8>(vmin)), mask_lo);
        let mx1 = _mm256_and_si256(_mm256_max_epu8(vmax, _mm256_srli_epi16::<8>(vmax)), mask_lo);
        let both = _mm256_permute4x64_epi64::<0xD8>(_mm256_packus_epi16(mn1, mx1));
        unsafe {
            _mm_storeu_si128(dst_min.cast(), _mm256_castsi256_si128(both));
            _mm_storeu_si128(dst_max.cast(), _mm256_extracti128_si256::<1>(both));
        }
    } else if TILE == 4 {
        let mn1 = _mm256_min_epu8(vmin, _mm256_srli_epi32::<8>(vmin));
        let mn2 = _mm256_min_epu8(mn1, _mm256_srli_epi32::<16>(mn1));
        let mx1 = _mm256_max_epu8(vmax, _mm256_srli_epi32::<8>(vmax));
        let mx2 = _mm256_max_epu8(mx1, _mm256_srli_epi32::<16>(mx1));
        unsafe {
            pack_tile_u8_avx2::<4>(mn2, dst_min);
            pack_tile_u8_avx2::<4>(mx2, dst_max);
        }
    } else {
        let mn1 = _mm256_min_epu8(vmin, _mm256_srli_epi64::<8>(vmin));
        let mn2 = _mm256_min_epu8(mn1, _mm256_srli_epi64::<16>(mn1));
        let mn3 = _mm256_min_epu8(mn2, _mm256_srli_epi64::<32>(mn2));
        let mx1 = _mm256_max_epu8(vmax, _mm256_srli_epi64::<8>(vmax));
        let mx2 = _mm256_max_epu8(mx1, _mm256_srli_epi64::<16>(mx1));
        let mx3 = _mm256_max_epu8(mx2, _mm256_srli_epi64::<32>(mx2));
        unsafe {
            pack_tile_u8_avx2::<8>(mn3, dst_min);
            pack_tile_u8_avx2::<8>(mx3, dst_max);
        }
    }
}

#[cfg(all(feature = "x86", target_arch = "x86_64"))]
#[allow(unsafe_code)]
#[target_feature(enable = "avx2")]
unsafe fn reduce_full_tile_rows_stats_avx2<const TILE: usize>(
    rows: &[&[u8]],
    width: usize,
    raw_min: &mut [u8],
    raw_max: &mut [u8],
    raw_mean: &mut [u8],
    need_mean: bool,
) -> (usize, u8, u8) {
    use core::arch::x86_64::*;
    let ones_u8 = _mm256_set1_epi8(1);
    let ones_i16 = _mm256_set1_epi16(1);
    let twos = _mm256_set1_epi16(2);
    let zero = _mm256_setzero_si256();
    let r4 = _mm256_set1_epi32(8);
    let r8 = _mm256_set1_epi64x(32);
    let mut row_min_v = _mm256_set1_epi8(-1);
    let mut row_max_v = zero;
    let tiles_per_vec = 32 / TILE;
    let mut x = 0usize;
    let mut tx = 0usize;
    while x + 32 <= width {
        unsafe {
            let v0 = _mm256_loadu_si256(rows[0].as_ptr().add(x).cast());
            let mut vmin = v0;
            let mut vmax = v0;
            if !need_mean {
                for row in &rows[1..TILE] {
                    let v = _mm256_loadu_si256(row.as_ptr().add(x).cast());
                    vmin = _mm256_min_epu8(vmin, v);
                    vmax = _mm256_max_epu8(vmax, v);
                }
            } else if TILE == 2 {
                let v1 = _mm256_loadu_si256(rows[1].as_ptr().add(x).cast());
                vmin = _mm256_min_epu8(vmin, v1);
                vmax = _mm256_max_epu8(vmax, v1);
                let p0 = _mm256_maddubs_epi16(v0, ones_u8);
                let p1 = _mm256_maddubs_epi16(v1, ones_u8);
                let m16 = _mm256_srli_epi16::<2>(_mm256_add_epi16(_mm256_add_epi16(p0, p1), twos));
                let m8 = _mm256_permute4x64_epi64::<0xD8>(_mm256_packus_epi16(m16, zero));
                _mm_storeu_si128(
                    raw_mean.as_mut_ptr().add(tx).cast(),
                    _mm256_castsi256_si128(m8),
                );
            } else if TILE == 4 {
                let mut sum_pairs = _mm256_maddubs_epi16(v0, ones_u8);
                for row in &rows[1..4] {
                    let v = _mm256_loadu_si256(row.as_ptr().add(x).cast());
                    vmin = _mm256_min_epu8(vmin, v);
                    vmax = _mm256_max_epu8(vmax, v);
                    sum_pairs = _mm256_add_epi16(sum_pairs, _mm256_maddubs_epi16(v, ones_u8));
                }
                let sums32 = _mm256_madd_epi16(sum_pairs, ones_i16);
                let means32 = _mm256_srli_epi32::<4>(_mm256_add_epi32(sums32, r4));
                pack_tile_u8_avx2::<4>(means32, raw_mean.as_mut_ptr().add(tx));
            } else {
                let mut sums64 = _mm256_sad_epu8(v0, zero);
                for row in &rows[1..8] {
                    let v = _mm256_loadu_si256(row.as_ptr().add(x).cast());
                    vmin = _mm256_min_epu8(vmin, v);
                    vmax = _mm256_max_epu8(vmax, v);
                    sums64 = _mm256_add_epi64(sums64, _mm256_sad_epu8(v, zero));
                }
                let means64 = _mm256_srli_epi64::<6>(_mm256_add_epi64(sums64, r8));
                pack_tile_u8_avx2::<8>(means64, raw_mean.as_mut_ptr().add(tx));
            }
            row_min_v = _mm256_min_epu8(row_min_v, vmin);
            row_max_v = _mm256_max_epu8(row_max_v, vmax);
            reduce_tile_minmax_avx2::<TILE>(
                vmin,
                vmax,
                raw_min.as_mut_ptr().add(tx),
                raw_max.as_mut_ptr().add(tx),
            );
        }
        x += 32;
        tx += tiles_per_vec;
    }
    let (row_min, row_max) = unsafe { hmin_hmax_u8_avx2(row_min_v, row_max_v) };
    (tx, row_min, row_max)
}

#[cfg(all(feature = "x86", target_arch = "x86_64"))]
#[allow(unsafe_code, clippy::too_many_arguments)]
#[target_feature(enable = "avx2")]
unsafe fn box2_tile_row_stats_avx2<const TILE: usize>(
    src_data: &[u8],
    src_stride: usize,
    width: usize,
    y0: usize,
    ring_slot: &mut [u8],
    ring_stride: usize,
    raw_min: &mut [u8],
    raw_max: &mut [u8],
    raw_mean: &mut [u8],
    need_mean: bool,
) -> (u8, u8) {
    use core::arch::x86_64::*;
    let ones_u8 = _mm256_set1_epi8(1);
    let ones_i16 = _mm256_set1_epi16(1);
    let twos = _mm256_set1_epi16(2);
    let zero = _mm256_setzero_si256();
    let r4 = _mm256_set1_epi32(8);
    let r8 = _mm256_set1_epi64x(32);
    let mut row_min_v = _mm256_set1_epi8(-1);
    let mut row_max_v = zero;
    let tiles_per_vec = 32 / TILE;

    #[inline(always)]
    unsafe fn box2_32_avx2(
        top: *const u8,
        bot: *const u8,
        ones: __m256i,
        twos: __m256i,
    ) -> __m256i {
        unsafe {
            let t0 = _mm256_maddubs_epi16(_mm256_loadu_si256(top.cast()), ones);
            let b0 = _mm256_maddubs_epi16(_mm256_loadu_si256(bot.cast()), ones);
            let s0 = _mm256_srli_epi16::<2>(_mm256_add_epi16(_mm256_add_epi16(t0, b0), twos));

            let t1 = _mm256_maddubs_epi16(_mm256_loadu_si256(top.add(32).cast()), ones);
            let b1 = _mm256_maddubs_epi16(_mm256_loadu_si256(bot.add(32).cast()), ones);
            let s1 = _mm256_srli_epi16::<2>(_mm256_add_epi16(_mm256_add_epi16(t1, b1), twos));

            let packed = _mm256_packus_epi16(s0, s1);
            _mm256_permute4x64_epi64::<0xD8>(packed)
        }
    }

    let mut x = 0usize;
    let mut tx = 0usize;
    let src_base = src_data.as_ptr();
    let dst_base = ring_slot.as_mut_ptr();
    while x + 32 <= width {
        unsafe {
            let sx = x * 2;
            let s0 = (y0 * 2) * src_stride + sx;
            let v0 = box2_32_avx2(
                src_base.add(s0),
                src_base.add(s0 + src_stride),
                ones_u8,
                twos,
            );
            _mm256_storeu_si256(dst_base.add(x).cast(), v0);
            let mut vmin = v0;
            let mut vmax = v0;
            if !need_mean {
                for r in 1..TILE {
                    let sr = ((y0 + r) * 2) * src_stride + sx;
                    let vr = box2_32_avx2(
                        src_base.add(sr),
                        src_base.add(sr + src_stride),
                        ones_u8,
                        twos,
                    );
                    _mm256_storeu_si256(dst_base.add(r * ring_stride + x).cast(), vr);
                    vmin = _mm256_min_epu8(vmin, vr);
                    vmax = _mm256_max_epu8(vmax, vr);
                }
            } else if TILE == 2 {
                let sr = ((y0 + 1) * 2) * src_stride + sx;
                let v1 = box2_32_avx2(
                    src_base.add(sr),
                    src_base.add(sr + src_stride),
                    ones_u8,
                    twos,
                );
                _mm256_storeu_si256(dst_base.add(ring_stride + x).cast(), v1);
                vmin = _mm256_min_epu8(vmin, v1);
                vmax = _mm256_max_epu8(vmax, v1);
                let p0 = _mm256_maddubs_epi16(v0, ones_u8);
                let p1 = _mm256_maddubs_epi16(v1, ones_u8);
                let m16 = _mm256_srli_epi16::<2>(_mm256_add_epi16(_mm256_add_epi16(p0, p1), twos));
                let m8 = _mm256_permute4x64_epi64::<0xD8>(_mm256_packus_epi16(m16, zero));
                _mm_storeu_si128(
                    raw_mean.as_mut_ptr().add(tx).cast(),
                    _mm256_castsi256_si128(m8),
                );
            } else if TILE == 4 {
                let mut sum_pairs = _mm256_maddubs_epi16(v0, ones_u8);
                for r in 1..4 {
                    let sr = ((y0 + r) * 2) * src_stride + sx;
                    let vr = box2_32_avx2(
                        src_base.add(sr),
                        src_base.add(sr + src_stride),
                        ones_u8,
                        twos,
                    );
                    _mm256_storeu_si256(dst_base.add(r * ring_stride + x).cast(), vr);
                    vmin = _mm256_min_epu8(vmin, vr);
                    vmax = _mm256_max_epu8(vmax, vr);
                    sum_pairs = _mm256_add_epi16(sum_pairs, _mm256_maddubs_epi16(vr, ones_u8));
                }
                let sums32 = _mm256_madd_epi16(sum_pairs, ones_i16);
                let means32 = _mm256_srli_epi32::<4>(_mm256_add_epi32(sums32, r4));
                pack_tile_u8_avx2::<4>(means32, raw_mean.as_mut_ptr().add(tx));
            } else {
                let mut sums64 = _mm256_sad_epu8(v0, zero);
                for r in 1..8 {
                    let sr = ((y0 + r) * 2) * src_stride + sx;
                    let vr = box2_32_avx2(
                        src_base.add(sr),
                        src_base.add(sr + src_stride),
                        ones_u8,
                        twos,
                    );
                    _mm256_storeu_si256(dst_base.add(r * ring_stride + x).cast(), vr);
                    vmin = _mm256_min_epu8(vmin, vr);
                    vmax = _mm256_max_epu8(vmax, vr);
                    sums64 = _mm256_add_epi64(sums64, _mm256_sad_epu8(vr, zero));
                }
                let means64 = _mm256_srli_epi64::<6>(_mm256_add_epi64(sums64, r8));
                pack_tile_u8_avx2::<8>(means64, raw_mean.as_mut_ptr().add(tx));
            }
            row_min_v = _mm256_min_epu8(row_min_v, vmin);
            row_max_v = _mm256_max_epu8(row_max_v, vmax);
            reduce_tile_minmax_avx2::<TILE>(
                vmin,
                vmax,
                raw_min.as_mut_ptr().add(tx),
                raw_max.as_mut_ptr().add(tx),
            );
        }
        x += 32;
        tx += tiles_per_vec;
    }

    let (mut row_min, mut row_max) = unsafe { hmin_hmax_u8_avx2(row_min_v, row_max_v) };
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

#[cfg(all(feature = "x86", target_arch = "x86_64"))]
#[allow(unsafe_code)]
#[target_feature(enable = "avx2")]
unsafe fn threshold_row_inv_avx2<const TILE: usize>(
    row: &[u8],
    cut: &[u8],
    width: usize,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) -> usize {
    use core::arch::x86_64::*;
    const NO_RUN: usize = usize::MAX;
    let sign = _mm256_set1_epi8(-128i8);
    let bcast_shuf = if TILE == 4 {
        _mm256_setr_epi8(
            0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 6, 6, 6, 6, 7,
            7, 7, 7,
        )
    } else {
        _mm256_setr_epi8(
            0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3,
            3, 3, 3,
        )
    };
    let tiles_per_vec = 32 / TILE;
    let mut x = 0usize;
    let mut tx = 0usize;
    let row_ptr = row.as_ptr();
    let cut_ptr = cut.as_ptr();
    while x + 32 <= width {
        if TILE == 2 {
            let cut128 = unsafe { _mm_loadu_si128(cut_ptr.add(tx).cast()) };
            if _mm_testz_si128(cut128, cut128) != 0 {
                if *run_start != NO_RUN {
                    runs.push_run_reserved(RowRun {
                        start_x: *run_start as u16,
                        end_x: x as u16,
                    });
                    *run_start = NO_RUN;
                }
            } else {
                let cut_lo = _mm_unpacklo_epi8(cut128, cut128);
                let cut_hi = _mm_unpackhi_epi8(cut128, cut128);
                let cut_v = _mm256_inserti128_si256::<1>(_mm256_castsi128_si256(cut_lo), cut_hi);
                let px_v = unsafe { _mm256_loadu_si256(row_ptr.add(x).cast()) };
                let cmp =
                    _mm256_cmpgt_epi8(_mm256_xor_si256(cut_v, sign), _mm256_xor_si256(px_v, sign));
                let bits = _mm256_movemask_epi8(cmp) as u32;
                append_bit_runs(u64::from(bits), 32, x, run_start, runs);
            }
        } else {
            let cut_word = if TILE == 4 {
                unsafe { core::ptr::read_unaligned(cut_ptr.add(tx).cast::<u64>()) }
            } else {
                u64::from(unsafe { core::ptr::read_unaligned(cut_ptr.add(tx).cast::<u32>()) })
            };
            if cut_word == 0 {
                if *run_start != NO_RUN {
                    runs.push_run_reserved(RowRun {
                        start_x: *run_start as u16,
                        end_x: x as u16,
                    });
                    *run_start = NO_RUN;
                }
            } else {
                let cut_raw = _mm256_broadcastq_epi64(_mm_cvtsi64_si128(cut_word as i64));
                let cut_v = _mm256_shuffle_epi8(cut_raw, bcast_shuf);
                let px_v = unsafe { _mm256_loadu_si256(row_ptr.add(x).cast()) };
                let cmp =
                    _mm256_cmpgt_epi8(_mm256_xor_si256(cut_v, sign), _mm256_xor_si256(px_v, sign));
                let bits = _mm256_movemask_epi8(cmp) as u32;
                append_bit_runs(u64::from(bits), 32, x, run_start, runs);
            }
        }
        x += 32;
        tx += tiles_per_vec;
    }
    x
}

// ============================================================================
// aarch64 NEON SIMD kernels
// ============================================================================
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[allow(unsafe_code, clippy::too_many_arguments)]
unsafe fn h3_filter_neon(
    raw_min: &[u8],
    raw_max: &[u8],
    raw_mean: &[u8],
    h_min: &mut [u8],
    h_max: &mut [u8],
    h_mean: &mut [u8],
    tw: usize,
    need_mean: bool,
) -> usize {
    use core::arch::aarch64::*;
    let mut x = 1usize;
    let end = tw - 1;
    let rmin = raw_min.as_ptr();
    let rmax = raw_max.as_ptr();
    let rmean = raw_mean.as_ptr();
    let dmin = h_min.as_mut_ptr();
    let dmax = h_max.as_mut_ptr();
    let dmean = h_mean.as_mut_ptr();
    while x + 16 <= end {
        unsafe {
            let mn_l = vld1q_u8(rmin.add(x - 1));
            let mn_c = vld1q_u8(rmin.add(x));
            let mn_r = vld1q_u8(rmin.add(x + 1));
            vst1q_u8(dmin.add(x), vminq_u8(vminq_u8(mn_l, mn_c), mn_r));

            let mx_l = vld1q_u8(rmax.add(x - 1));
            let mx_c = vld1q_u8(rmax.add(x));
            let mx_r = vld1q_u8(rmax.add(x + 1));
            vst1q_u8(dmax.add(x), vmaxq_u8(vmaxq_u8(mx_l, mx_c), mx_r));

            if need_mean {
                let m_l = vld1q_u8(rmean.add(x - 1));
                let m_c = vld1q_u8(rmean.add(x));
                let m_r = vld1q_u8(rmean.add(x + 1));
                vst1q_u8(dmean.add(x), vrhaddq_u8(vrhaddq_u8(m_l, m_r), m_c));
            }
        }
        x += 16;
    }
    x
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[allow(unsafe_code, clippy::too_many_arguments)]
unsafe fn v3_cutoffs_neon(
    h_min_a: &[u8],
    h_min_b: &[u8],
    h_min_c: &[u8],
    h_max_a: &[u8],
    h_max_b: &[u8],
    h_max_c: &[u8],
    h_mean_a: &[u8],
    h_mean_b: &[u8],
    h_mean_c: &[u8],
    cut: &mut [u8],
    tw: usize,
    min_contrast: u8,
    mode: TileCutoffMode,
) -> (usize, bool) {
    use core::arch::aarch64::*;
    let min_c = vdupq_n_u8(min_contrast.max(1));
    let ones = vdupq_n_u8(1);
    let mut any_vec = vdupq_n_u8(0);
    let mut x = 0usize;
    match mode {
        TileCutoffMode::GaussianMean { offset } => {
            let off_v = vdupq_n_u8(offset);
            while x + 16 <= tw {
                unsafe {
                    let nmin = vminq_u8(
                        vminq_u8(
                            vld1q_u8(h_min_a.as_ptr().add(x)),
                            vld1q_u8(h_min_b.as_ptr().add(x)),
                        ),
                        vld1q_u8(h_min_c.as_ptr().add(x)),
                    );
                    let nmax = vmaxq_u8(
                        vmaxq_u8(
                            vld1q_u8(h_max_a.as_ptr().add(x)),
                            vld1q_u8(h_max_b.as_ptr().add(x)),
                        ),
                        vld1q_u8(h_max_c.as_ptr().add(x)),
                    );
                    let range = vsubq_u8(nmax, nmin);
                    let active = vcgeq_u8(range, min_c);
                    let ma = vld1q_u8(h_mean_a.as_ptr().add(x));
                    let mb = vld1q_u8(h_mean_b.as_ptr().add(x));
                    let mc = vld1q_u8(h_mean_c.as_ptr().add(x));
                    let bg = vrhaddq_u8(vrhaddq_u8(ma, mc), mb);
                    let ge_off = vcgeq_u8(bg, off_v);
                    let c = vqaddq_u8(vqsubq_u8(bg, off_v), ones);
                    let out = vandq_u8(vandq_u8(c, active), ge_off);
                    any_vec = vorrq_u8(any_vec, out);
                    vst1q_u8(cut.as_mut_ptr().add(x), out);
                }
                x += 16;
            }
        }
        TileCutoffMode::AdaptiveMean {
            offset,
            range_shift,
        } => {
            let off_v = vdupq_n_u8(offset);
            let rs = range_shift.min(5);
            while x + 16 <= tw {
                unsafe {
                    let nmin = vminq_u8(
                        vminq_u8(
                            vld1q_u8(h_min_a.as_ptr().add(x)),
                            vld1q_u8(h_min_b.as_ptr().add(x)),
                        ),
                        vld1q_u8(h_min_c.as_ptr().add(x)),
                    );
                    let nmax = vmaxq_u8(
                        vmaxq_u8(
                            vld1q_u8(h_max_a.as_ptr().add(x)),
                            vld1q_u8(h_max_b.as_ptr().add(x)),
                        ),
                        vld1q_u8(h_max_c.as_ptr().add(x)),
                    );
                    let range = vsubq_u8(nmax, nmin);
                    let active = vcgeq_u8(range, min_c);
                    let ma = vld1q_u8(h_mean_a.as_ptr().add(x));
                    let mb = vld1q_u8(h_mean_b.as_ptr().add(x));
                    let mc = vld1q_u8(h_mean_c.as_ptr().add(x));
                    let bg = vrhaddq_u8(vrhaddq_u8(ma, mc), mb);
                    let r_scaled = match rs {
                        0 => bg,
                        1 => vshrq_n_u8::<1>(bg),
                        2 => vshrq_n_u8::<2>(bg),
                        3 => vshrq_n_u8::<3>(bg),
                        4 => vshrq_n_u8::<4>(bg),
                        _ => vshrq_n_u8::<5>(bg),
                    };
                    let eff_off = vminq_u8(off_v, r_scaled);
                    let ge_off = vcgeq_u8(bg, eff_off);
                    let c = vqaddq_u8(vqsubq_u8(bg, eff_off), ones);
                    let out = vandq_u8(vandq_u8(c, active), ge_off);
                    any_vec = vorrq_u8(any_vec, out);
                    vst1q_u8(cut.as_mut_ptr().add(x), out);
                }
                x += 16;
            }
        }
        TileCutoffMode::HybridMeanMid {
            offset,
            range_shift,
        } => {
            let off_v = vdupq_n_u8(offset);
            let rs = range_shift.min(5);
            while x + 16 <= tw {
                unsafe {
                    let nmin = vminq_u8(
                        vminq_u8(
                            vld1q_u8(h_min_a.as_ptr().add(x)),
                            vld1q_u8(h_min_b.as_ptr().add(x)),
                        ),
                        vld1q_u8(h_min_c.as_ptr().add(x)),
                    );
                    let nmax = vmaxq_u8(
                        vmaxq_u8(
                            vld1q_u8(h_max_a.as_ptr().add(x)),
                            vld1q_u8(h_max_b.as_ptr().add(x)),
                        ),
                        vld1q_u8(h_max_c.as_ptr().add(x)),
                    );
                    let range = vsubq_u8(nmax, nmin);
                    let active = vcgeq_u8(range, min_c);
                    let ma = vld1q_u8(h_mean_a.as_ptr().add(x));
                    let mb = vld1q_u8(h_mean_b.as_ptr().add(x));
                    let mc = vld1q_u8(h_mean_c.as_ptr().add(x));
                    let bg = vrhaddq_u8(vrhaddq_u8(ma, mc), mb);
                    let mid = vrhaddq_u8(nmin, nmax);
                    let base = vrhaddq_u8(mid, bg);
                    let r_scaled = match rs {
                        0 => range,
                        1 => vshrq_n_u8::<1>(range),
                        2 => vshrq_n_u8::<2>(range),
                        3 => vshrq_n_u8::<3>(range),
                        4 => vshrq_n_u8::<4>(range),
                        _ => vshrq_n_u8::<5>(range),
                    };
                    let eff_off = vminq_u8(off_v, r_scaled);
                    let ge_off = vcgeq_u8(base, eff_off);
                    let c = vqaddq_u8(vqsubq_u8(base, eff_off), ones);
                    let out = vandq_u8(vandq_u8(c, active), ge_off);
                    any_vec = vorrq_u8(any_vec, out);
                    vst1q_u8(cut.as_mut_ptr().add(x), out);
                }
                x += 16;
            }
        }
        TileCutoffMode::Extrema { frac_16, bias } => {
            while x + 16 <= tw {
                unsafe {
                    let nmin = vminq_u8(
                        vminq_u8(
                            vld1q_u8(h_min_a.as_ptr().add(x)),
                            vld1q_u8(h_min_b.as_ptr().add(x)),
                        ),
                        vld1q_u8(h_min_c.as_ptr().add(x)),
                    );
                    let nmax = vmaxq_u8(
                        vmaxq_u8(
                            vld1q_u8(h_max_a.as_ptr().add(x)),
                            vld1q_u8(h_max_b.as_ptr().add(x)),
                        ),
                        vld1q_u8(h_max_c.as_ptr().add(x)),
                    );
                    let range = vsubq_u8(nmax, nmin);
                    let active = vcgeq_u8(range, min_c);
                    let p8 = vrhaddq_u8(nmin, nmax);
                    let mut c = if frac_16 >= 8 {
                        p8
                    } else {
                        let p4 = vrhaddq_u8(nmin, p8);
                        if frac_16 <= 4 {
                            p4
                        } else {
                            let p6 = vrhaddq_u8(p4, p8);
                            match frac_16 {
                                5 => vrhaddq_u8(p4, p6),
                                6 => p6,
                                _ => vrhaddq_u8(p6, p8),
                            }
                        }
                    };
                    if bias > 0 {
                        c = vqaddq_u8(c, vdupq_n_u8(bias as u8));
                    } else if bias < 0 {
                        c = vmaxq_u8(vqsubq_u8(c, vdupq_n_u8(bias.unsigned_abs())), ones);
                    } else {
                        c = vmaxq_u8(c, ones);
                    }
                    let out = vandq_u8(c, active);
                    any_vec = vorrq_u8(any_vec, out);
                    vst1q_u8(cut.as_mut_ptr().add(x), out);
                }
                x += 16;
            }
        }
    }
    let any_active = vmaxvq_u8(any_vec) != 0;
    (x, any_active)
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[allow(unsafe_code)]
#[inline(always)]
unsafe fn reduce_tile_minmax_neon<const TILE: usize>(
    vmin: core::arch::aarch64::uint8x16_t,
    vmax: core::arch::aarch64::uint8x16_t,
    dst_min: *mut u8,
    dst_max: *mut u8,
) {
    use core::arch::aarch64::*;
    if TILE == 2 {
        let mn1 = vpminq_u8(vmin, vmin);
        let mx1 = vpmaxq_u8(vmax, vmax);
        unsafe {
            vst1_u8(dst_min, vget_low_u8(mn1));
            vst1_u8(dst_max, vget_low_u8(mx1));
        }
    } else if TILE == 4 {
        let mn1 = vpminq_u8(vmin, vmin);
        let mn2 = vpminq_u8(mn1, mn1);
        let mx1 = vpmaxq_u8(vmax, vmax);
        let mx2 = vpmaxq_u8(mx1, mx1);
        unsafe {
            core::ptr::write_unaligned(
                dst_min.cast::<u32>(),
                vgetq_lane_u32::<0>(vreinterpretq_u32_u8(mn2)),
            );
            core::ptr::write_unaligned(
                dst_max.cast::<u32>(),
                vgetq_lane_u32::<0>(vreinterpretq_u32_u8(mx2)),
            );
        }
    } else {
        let mn1 = vpminq_u8(vmin, vmin);
        let mn2 = vpminq_u8(mn1, mn1);
        let mn3 = vpminq_u8(mn2, mn2);
        let mx1 = vpmaxq_u8(vmax, vmax);
        let mx2 = vpmaxq_u8(mx1, mx1);
        let mx3 = vpmaxq_u8(mx2, mx2);
        unsafe {
            core::ptr::write_unaligned(
                dst_min.cast::<u16>(),
                vgetq_lane_u16::<0>(vreinterpretq_u16_u8(mn3)),
            );
            core::ptr::write_unaligned(
                dst_max.cast::<u16>(),
                vgetq_lane_u16::<0>(vreinterpretq_u16_u8(mx3)),
            );
        }
    }
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[allow(unsafe_code)]
#[inline(always)]
unsafe fn store_tile_means_neon<const TILE: usize>(
    sum_u16: core::arch::aarch64::uint16x8_t,
    dst_mean: *mut u8,
) {
    use core::arch::aarch64::*;
    if TILE == 2 {
        let m8 = vrshrn_n_u16::<2>(sum_u16);
        unsafe {
            vst1_u8(dst_mean, m8);
        }
    } else if TILE == 4 {
        let sum32 = vpaddlq_u16(sum_u16);
        let m16 = vrshrn_n_u32::<4>(sum32);
        let m8 = vmovn_u16(vcombine_u16(m16, m16));
        unsafe {
            core::ptr::write_unaligned(
                dst_mean.cast::<u32>(),
                vget_lane_u32::<0>(vreinterpret_u32_u8(m8)),
            );
        }
    } else {
        let sum32 = vpaddlq_u16(sum_u16);
        let sum64 = vpaddlq_u32(sum32);
        let lo = ((vgetq_lane_u64::<0>(sum64) + 32) >> 6) as u8;
        let hi = ((vgetq_lane_u64::<1>(sum64) + 32) >> 6) as u8;
        unsafe {
            *dst_mean = lo;
            *dst_mean.add(1) = hi;
        }
    }
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[allow(unsafe_code)]
unsafe fn reduce_full_tile_rows_stats_neon<const TILE: usize>(
    rows: &[&[u8]],
    width: usize,
    raw_min: &mut [u8],
    raw_max: &mut [u8],
    raw_mean: &mut [u8],
    need_mean: bool,
) -> (usize, u8, u8) {
    use core::arch::aarch64::*;
    let tiles_per_vec = 16 / TILE;
    let mut row_min_v = vdupq_n_u8(u8::MAX);
    let mut row_max_v = vdupq_n_u8(0);
    let mut x = 0usize;
    let mut tx = 0usize;
    while x + 16 <= width {
        unsafe {
            let v0 = vld1q_u8(rows[0].as_ptr().add(x));
            let mut vmin = v0;
            let mut vmax = v0;
            if need_mean {
                let mut sum_u16 = vpaddlq_u8(v0);
                for row in &rows[1..TILE] {
                    let v = vld1q_u8(row.as_ptr().add(x));
                    vmin = vminq_u8(vmin, v);
                    vmax = vmaxq_u8(vmax, v);
                    sum_u16 = vpadalq_u8(sum_u16, v);
                }
                store_tile_means_neon::<TILE>(sum_u16, raw_mean.as_mut_ptr().add(tx));
            } else {
                for row in &rows[1..TILE] {
                    let v = vld1q_u8(row.as_ptr().add(x));
                    vmin = vminq_u8(vmin, v);
                    vmax = vmaxq_u8(vmax, v);
                }
            }
            row_min_v = vminq_u8(row_min_v, vmin);
            row_max_v = vmaxq_u8(row_max_v, vmax);
            reduce_tile_minmax_neon::<TILE>(
                vmin,
                vmax,
                raw_min.as_mut_ptr().add(tx),
                raw_max.as_mut_ptr().add(tx),
            );
        }
        x += 16;
        tx += tiles_per_vec;
    }
    (tx, vminvq_u8(row_min_v), vmaxvq_u8(row_max_v))
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[allow(unsafe_code, clippy::too_many_arguments)]
unsafe fn box2_tile_row_stats_neon<const TILE: usize>(
    src_data: &[u8],
    src_stride: usize,
    width: usize,
    y0: usize,
    ring_slot: &mut [u8],
    ring_stride: usize,
    raw_min: &mut [u8],
    raw_max: &mut [u8],
    raw_mean: &mut [u8],
    need_mean: bool,
) -> (u8, u8) {
    use core::arch::aarch64::*;
    let tiles_per_vec = 16 / TILE;
    let mut row_min_v = vdupq_n_u8(u8::MAX);
    let mut row_max_v = vdupq_n_u8(0);

    #[inline(always)]
    unsafe fn box2_16_neon(top: *const u8, bot: *const u8) -> uint8x16_t {
        unsafe {
            let s0 = vpadalq_u8(vpaddlq_u8(vld1q_u8(top)), vld1q_u8(bot));
            let s1 = vpadalq_u8(vpaddlq_u8(vld1q_u8(top.add(16))), vld1q_u8(bot.add(16)));
            vcombine_u8(vrshrn_n_u16::<2>(s0), vrshrn_n_u16::<2>(s1))
        }
    }

    let mut x = 0usize;
    let mut tx = 0usize;
    let src_base = src_data.as_ptr();
    let dst_base = ring_slot.as_mut_ptr();
    while x + 16 <= width {
        unsafe {
            let sx = x * 2;
            let s0 = (y0 * 2) * src_stride + sx;
            let v0 = box2_16_neon(src_base.add(s0), src_base.add(s0 + src_stride));
            vst1q_u8(dst_base.add(x), v0);
            let mut vmin = v0;
            let mut vmax = v0;
            if need_mean {
                let mut sum_u16 = vpaddlq_u8(v0);
                for r in 1..TILE {
                    let sr = ((y0 + r) * 2) * src_stride + sx;
                    let vr = box2_16_neon(src_base.add(sr), src_base.add(sr + src_stride));
                    vst1q_u8(dst_base.add(r * ring_stride + x), vr);
                    vmin = vminq_u8(vmin, vr);
                    vmax = vmaxq_u8(vmax, vr);
                    sum_u16 = vpadalq_u8(sum_u16, vr);
                }
                store_tile_means_neon::<TILE>(sum_u16, raw_mean.as_mut_ptr().add(tx));
            } else {
                for r in 1..TILE {
                    let sr = ((y0 + r) * 2) * src_stride + sx;
                    let vr = box2_16_neon(src_base.add(sr), src_base.add(sr + src_stride));
                    vst1q_u8(dst_base.add(r * ring_stride + x), vr);
                    vmin = vminq_u8(vmin, vr);
                    vmax = vmaxq_u8(vmax, vr);
                }
            }
            row_min_v = vminq_u8(row_min_v, vmin);
            row_max_v = vmaxq_u8(row_max_v, vmax);
            reduce_tile_minmax_neon::<TILE>(
                vmin,
                vmax,
                raw_min.as_mut_ptr().add(tx),
                raw_max.as_mut_ptr().add(tx),
            );
        }
        x += 16;
        tx += tiles_per_vec;
    }

    let mut row_min = vminvq_u8(row_min_v);
    let mut row_max = vmaxvq_u8(row_max_v);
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

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
#[allow(unsafe_code)]
unsafe fn threshold_row_inv_neon<const TILE: usize>(
    row: &[u8],
    cut: &[u8],
    width: usize,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) -> usize {
    use core::arch::aarch64::*;
    const NO_RUN: usize = usize::MAX;
    let idx_arr: [u8; 16] = if TILE == 2 {
        [0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7]
    } else if TILE == 4 {
        [0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3]
    } else {
        [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1]
    };
    let idx = unsafe { vld1q_u8(idx_arr.as_ptr()) };
    let bit_weights_arr: [u8; 16] = [1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128];
    let bit_weights = unsafe { vld1q_u8(bit_weights_arr.as_ptr()) };
    let tiles_per_vec = 16 / TILE;
    let mut x = 0usize;
    let mut tx = 0usize;
    let row_ptr = row.as_ptr();
    let cut_ptr = cut.as_ptr();
    while x + 16 <= width {
        let cut_word = if TILE == 2 {
            unsafe { core::ptr::read_unaligned(cut_ptr.add(tx).cast::<u64>()) }
        } else if TILE == 4 {
            u64::from(unsafe { core::ptr::read_unaligned(cut_ptr.add(tx).cast::<u32>()) })
        } else {
            u64::from(unsafe { core::ptr::read_unaligned(cut_ptr.add(tx).cast::<u16>()) })
        };
        if cut_word == 0 {
            if *run_start != NO_RUN {
                runs.push_run_reserved(RowRun {
                    start_x: *run_start as u16,
                    end_x: x as u16,
                });
                *run_start = NO_RUN;
            }
        } else {
            let cut_raw = vreinterpretq_u8_u64(vdupq_n_u64(cut_word));
            let cut_v = vqtbl1q_u8(cut_raw, idx);
            let px_v = unsafe { vld1q_u8(row_ptr.add(x)) };
            let mask = vcltq_u8(px_v, cut_v);
            let weighted = vandq_u8(mask, bit_weights);
            let lo = u64::from(vaddv_u8(vget_low_u8(weighted)));
            let hi = u64::from(vaddv_u8(vget_high_u8(weighted)));
            let bits = lo | (hi << 8);
            append_bit_runs(bits, 16, x, run_start, runs);
        }
        x += 16;
        tx += tiles_per_vec;
    }
    x
}

#[cfg(test)]
mod tests {
    use super::*;
    use eidos_core::{
        BufferSize, ColorRange, ColorSpace, FourCc, FrameEntry, FramePool, MediaFormat, Resolution,
        packed_layouts,
    };

    fn make_grey(w: usize, h: usize, data: &[u8]) -> FrameLease {
        let format = MediaFormat::new(
            FourCc::GREY,
            Resolution::new(w as u32, h as u32).unwrap(),
            ColorSpace::Unknown,
            ColorRange::Unknown,
        );
        let layouts = packed_layouts(FourCc::GREY, w as u32, h as u32, None, None).unwrap();
        let pool = FramePool::host(1, BufferSize::new(w * h, 0)).unwrap();
        let mut frame = pool
            .acquire(FrameEntry::new(0, 0, format, layouts))
            .unwrap();
        frame.write().unwrap().plane(0).unwrap().data[..w * h].copy_from_slice(data);
        frame
    }

    #[test]
    fn fused_box2_matches_downscaled_luma_bit_for_bit() {
        let mut seed = 0x1234_5678u32;
        let mut next = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 24) as u8
        };
        for (w, h) in [(136, 98), (320, 240), (194, 130)] {
            let mut pixels = vec![0u8; w * h];
            for y in 0..h {
                for x in 0..w {
                    pixels[y * w + x] = if x < w / 3 {
                        120 + (next() & 3)
                    } else if ((x / 16) ^ (y / 16)) & 1 == 0 {
                        30 + (next() & 15)
                    } else {
                        210 + (next() & 15)
                    };
                }
            }
            let src = make_grey(w, h, &pixels);
            let half = eidos_frame::pyramid::box_downscale_luma(&src, 1).unwrap();
            for tile in [2usize, 4, 8] {
                for mode in [
                    TileCutoffMode::Extrema {
                        frac_16: 6,
                        bias: -2,
                    },
                    TileCutoffMode::GaussianMean { offset: 7 },
                    TileCutoffMode::GaussianMean { offset: 5 },
                    TileCutoffMode::AdaptiveMean {
                        offset: 7,
                        range_shift: 3,
                    },
                ] {
                    let cfg = TileExtremaConfig {
                        tile,
                        min_contrast: 12,
                        mode,
                    };
                    let mut a = TileExtremaThreshold::new(cfg);
                    let mut b = TileExtremaThreshold::new(cfg);
                    let mut c = TileExtremaThreshold::new(cfg);
                    let mut runs_a = CompactRunImage::default();
                    let mut runs_b = CompactRunImage::default();
                    let mut runs_c = CompactRunImage::default();
                    a.apply_compact_runs(&half, &mut runs_a, ThresholdPolarity::BinaryInv)
                        .unwrap();
                    b.apply_box_downscaled_compact_runs_with_executor(
                        &src,
                        1,
                        false,
                        &mut runs_b,
                        ThresholdPolarity::BinaryInv,
                        &eidos_core::InlineExecutor,
                    )
                    .unwrap();
                    assert_eq!(runs_a, runs_b, "w={w} h={h} tile={tile} mode={mode:?}");

                    struct SplitBandExec(usize);
                    impl eidos_core::BandExecutor for SplitBandExec {
                        fn worker_count(&self) -> usize {
                            self.0
                        }
                        fn run_bands<F>(&self, total: usize, f: F)
                        where
                            F: Fn(usize, core::ops::Range<usize>) + Sync,
                        {
                            let bands = self.0.min(total).max(1);
                            for b in 0..bands {
                                let s = (b * total) / bands;
                                let e = ((b + 1) * total) / bands;
                                f(b, s..e);
                            }
                        }
                        fn run_bands_mut<F>(
                            &self,
                            total: usize,
                            dst_stride: usize,
                            dst: &mut [u8],
                            f: F,
                        ) where
                            F: Fn(usize, core::ops::Range<usize>, &mut [u8]) + Sync,
                        {
                            let bands = self.0.min(total).max(1);
                            let mut rest = dst;
                            let mut start = 0usize;
                            for b in 0..bands {
                                let end = ((b + 1) * total) / bands;
                                let bytes = (end - start) * dst_stride;
                                let (chunk, tail) = rest.split_at_mut(bytes);
                                f(b, start..end, chunk);
                                rest = tail;
                                start = end;
                            }
                        }
                    }
                    c.apply_box_downscaled_compact_runs_with_executor(
                        &src,
                        1,
                        false,
                        &mut runs_c,
                        ThresholdPolarity::BinaryInv,
                        &SplitBandExec(4),
                    )
                    .unwrap();
                    assert_eq!(
                        (
                            runs_b.width(),
                            runs_b.height(),
                            runs_b.runs(),
                            runs_b.row_offsets(),
                        ),
                        (
                            runs_c.width(),
                            runs_c.height(),
                            runs_c.runs(),
                            runs_c.row_offsets(),
                        ),
                        "4-band parity mismatch w={w} h={h} tile={tile} mode={mode:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn empty_uniform_frame_produces_zero_runs() {
        let pixels = vec![128u8; 320 * 240];
        let src = make_grey(320, 240, &pixels);
        let mut t = TileExtremaThreshold::new(TileExtremaConfig::default());
        let mut runs = CompactRunImage::default();
        t.apply_box_downscaled_compact_runs_with_executor(
            &src,
            1,
            false,
            &mut runs,
            ThresholdPolarity::BinaryInv,
            &eidos_core::InlineExecutor,
        )
        .unwrap();
        assert!(runs.runs().is_empty());
    }
}
