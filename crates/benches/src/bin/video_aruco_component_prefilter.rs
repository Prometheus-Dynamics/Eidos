use std::{
    fs::{self, File},
    io::{BufReader, BufWriter, Read, Write},
    path::PathBuf,
    time::{Duration, Instant},
};

use eidos_aruco::{
    ArucoDetections, ArucoDictionaryKind, ArucoQuad, ArucoQuads, BitGrid, BitGridSampleMode,
    BitGridSamplerConfig, DecodeQuadsArgs, DetectionIdFilterConfig, PointI, QuadDetectionDecoder,
    QuadDetectionDecoderConfig, SpatialMergeConfig, dictionary,
};
use eidos_contour::{
    Contour, ContourApproximationMode, ContourFinder, ContourFinderConfig, ContourFinderRoiArgs,
    ContourOutputFilterConfig, ContourQuadExtractionConfig, ContourQuadExtractor,
    ConvexHullScratch, DouglasPeuckerConfig, DouglasPeuckerEpsilonPolicy,
    DouglasPeuckerQuadScratch, approximate_quad_douglas_peucker, convex_hull_into, min_area_rect,
};
use eidos_core::{
    ColorSpace, CvMetricsLevel, FourCc, FrameLease, LumaFrame, MaskFrame, MediaFormat, Resolution,
};
use eidos_detectors::DetectorStage;
use eidos_detectors::aruco::{
    ArucoDetector, ArucoDetectorConfig, ArucoMaskPrep, ArucoMaskPrepArgs, ArucoMaskPrepConfig,
    CandidateQuadFinder, CandidateQuadFinderCompactRunBandsRoiArgs, CandidateQuadFinderConfig,
    CandidateQuadFinderRoiArgs,
};
use eidos_filter::{EqualizeHistogram, LumaInPlaceArgs};
use eidos_frame::FrameRoi;
use eidos_mask::{
    AreaCleanupConfig, BinaryRun, BitMaskImage, BoxLocalHighPassThreshold,
    BoxLocalHighPassThresholdConfig, CompactRunImage, Component, ComponentFilterConfig, Components,
    ConnectedComponents, ConnectedComponentsAlgorithm, ConnectedComponentsArgs, MajorityFilter,
    MaskInPlaceArgs, Morphology, MorphologyArgs, MorphologyConfig, MorphologyOp,
    NeighborhoodConfig, RemoveSmallNoise, RoiThresholdArgs, RowRun, RunImage, SparsePruner,
    ThresholdArgs, ThresholdPolarity,
};
#[cfg(feature = "rayon")]
use rayon::prelude::*;

const TOP_ROI_AREA_COUNT: usize = 8;
const TOP_ROI_TIMING_COUNT: usize = 8;
const ZERO_QUAD_FRAME_HISTOGRAM_COUNT: usize = 8;
const ROI_AREA_BANDS: [RoiAreaBand; 3] = [
    RoiAreaBand {
        name: "small",
        max_area: 4_096,
    },
    RoiAreaBand {
        name: "medium",
        max_area: 16_384,
    },
    RoiAreaBand {
        name: "large",
        max_area: usize::MAX,
    },
];

type HighPassRunBand = (BoxLocalHighPassThreshold, Vec<BinaryRun>);
type CompactHighPassRunBand = (BoxLocalHighPassThreshold, CompactRunImage, usize);
type BitmaskHighPassBand = (BoxLocalHighPassThreshold, BitMaskImage, usize);
type DualHighPassRunBand = (BoxLocalHighPassThreshold, Vec<BinaryRun>, Vec<BinaryRun>);

#[derive(Default)]
struct TileRoiScratch {
    active: Vec<u8>,
    foreground_pixels: Vec<u16>,
    foreground_rows: Vec<u8>,
    row_seen: Vec<u16>,
    visited: Vec<u8>,
    stack: Vec<usize>,
    component_tiles: Vec<usize>,
    tile_labels: Vec<u32>,
    tile_keep: Vec<u8>,
    components: Components,
    active_tile_count: usize,
}

#[derive(Default)]
struct LumaTileRoiScratch {
    means: Vec<u16>,
    active: Vec<u8>,
    dilated: Vec<u8>,
    visited: Vec<u8>,
    stack: Vec<usize>,
    proposals: Vec<FrameRoi>,
}

struct HighPassRunBandIter<'a> {
    bands: &'a [HighPassRunBand],
    band_index: usize,
    run_index: usize,
}

impl<'a> HighPassRunBandIter<'a> {
    fn new(bands: &'a [HighPassRunBand]) -> Self {
        Self {
            bands,
            band_index: 0,
            run_index: 0,
        }
    }
}

impl Iterator for HighPassRunBandIter<'_> {
    type Item = BinaryRun;

    #[inline(always)]
    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let (_, runs) = self.bands.get(self.band_index)?;
            if let Some(run) = runs.get(self.run_index).copied() {
                self.run_index += 1;
                return Some(run);
            }
            self.band_index += 1;
            self.run_index = 0;
        }
    }
}

struct MergedCompactRunBandIter<'a> {
    bands: &'a [CompactHighPassRunBand],
    band_count: usize,
    max_gap: u16,
    band_index: usize,
    local_y: usize,
    run_index: usize,
}

impl<'a> MergedCompactRunBandIter<'a> {
    fn new(bands: &'a [CompactHighPassRunBand], band_count: usize, max_gap: u16) -> Self {
        Self {
            bands,
            band_count: band_count.min(bands.len()),
            max_gap,
            band_index: 0,
            local_y: 0,
            run_index: 0,
        }
    }
}

impl Iterator for MergedCompactRunBandIter<'_> {
    type Item = BinaryRun;

    #[inline(always)]
    fn next(&mut self) -> Option<Self::Item> {
        while self.band_index < self.band_count {
            let (_, runs, row_start) = &self.bands[self.band_index];
            if self.local_y >= runs.height() as usize {
                self.band_index += 1;
                self.local_y = 0;
                self.run_index = 0;
                continue;
            }

            let row_offsets = runs.row_offsets();
            let row_start_offset = row_offsets[self.local_y];
            let row_end_offset = row_offsets[self.local_y + 1];
            let row_run_count = row_end_offset.saturating_sub(row_start_offset);
            if self.run_index >= row_run_count {
                self.local_y += 1;
                self.run_index = 0;
                continue;
            }

            let row_runs = runs.runs();
            let mut run = row_runs[row_start_offset + self.run_index];
            self.run_index += 1;
            let max_gap = u32::from(self.max_gap);
            while self.run_index < row_run_count {
                let next = row_runs[row_start_offset + self.run_index];
                if u32::from(next.start_x) > u32::from(run.end_x).saturating_add(max_gap) {
                    break;
                }
                run.end_x = run.end_x.max(next.end_x);
                self.run_index += 1;
            }

            return Some(BinaryRun {
                y: (row_start + self.local_y) as u32,
                start_x: run.start_x as u32,
                end_x: run.end_x as u32,
            });
        }
        None
    }
}

struct InverseCompactRunBandIter<'a> {
    bands: &'a [CompactHighPassRunBand],
    band_count: usize,
    width: u32,
    band_index: usize,
    local_y: usize,
    run_index: usize,
    next_x: u32,
}

impl<'a> InverseCompactRunBandIter<'a> {
    fn new(bands: &'a [CompactHighPassRunBand], band_count: usize, width: usize) -> Self {
        Self {
            bands,
            band_count: band_count.min(bands.len()),
            width: width as u32,
            band_index: 0,
            local_y: 0,
            run_index: 0,
            next_x: 0,
        }
    }
}

impl Iterator for InverseCompactRunBandIter<'_> {
    type Item = BinaryRun;

    #[inline(always)]
    fn next(&mut self) -> Option<Self::Item> {
        while self.band_index < self.band_count {
            let (_, runs, row_start) = &self.bands[self.band_index];
            if self.local_y >= runs.height() as usize {
                self.band_index += 1;
                self.local_y = 0;
                self.run_index = 0;
                self.next_x = 0;
                continue;
            }

            let row_offsets = runs.row_offsets();
            let row_start_offset = row_offsets[self.local_y];
            let row_end_offset = row_offsets[self.local_y + 1];
            let row_runs = runs.runs();
            while self.run_index < row_end_offset.saturating_sub(row_start_offset) {
                let run = row_runs[row_start_offset + self.run_index];
                self.run_index += 1;
                let gap_start = self.next_x.min(self.width);
                let run_start = u32::from(run.start_x).min(self.width);
                self.next_x = u32::from(run.end_x).min(self.width);
                if gap_start < run_start {
                    return Some(BinaryRun {
                        y: (row_start + self.local_y) as u32,
                        start_x: gap_start,
                        end_x: run_start,
                    });
                }
            }

            if self.next_x < self.width {
                let gap_start = self.next_x;
                self.next_x = self.width;
                return Some(BinaryRun {
                    y: (row_start + self.local_y) as u32,
                    start_x: gap_start,
                    end_x: self.width,
                });
            }

            self.local_y += 1;
            self.run_index = 0;
            self.next_x = 0;
        }
        None
    }
}

struct PrunedCompactRunBandIter<'a> {
    bands: &'a [CompactHighPassRunBand],
    band_count: usize,
    max_width: u16,
    gap: u16,
    band_index: usize,
    local_y: usize,
    run_index: usize,
}

impl<'a> PrunedCompactRunBandIter<'a> {
    fn new(
        bands: &'a [CompactHighPassRunBand],
        band_count: usize,
        max_width: u16,
        gap: u16,
    ) -> Self {
        Self {
            bands,
            band_count: band_count.min(bands.len()),
            max_width,
            gap,
            band_index: 0,
            local_y: 0,
            run_index: 0,
        }
    }
}

impl Iterator for PrunedCompactRunBandIter<'_> {
    type Item = BinaryRun;

    #[inline(always)]
    fn next(&mut self) -> Option<Self::Item> {
        while self.band_index < self.band_count {
            let (_, runs, row_start) = &self.bands[self.band_index];
            if self.local_y >= runs.height() as usize {
                self.band_index += 1;
                self.local_y = 0;
                self.run_index = 0;
                continue;
            }
            let row_offsets = runs.row_offsets();
            let row_start_offset = row_offsets[self.local_y];
            let row_end_offset = row_offsets[self.local_y + 1];
            if self.run_index >= row_end_offset.saturating_sub(row_start_offset) {
                self.local_y += 1;
                self.run_index = 0;
                continue;
            }
            let run = runs.runs()[row_start_offset + self.run_index];
            self.run_index += 1;
            let y = row_start + self.local_y;
            if run.width() <= self.max_width
                && !compact_run_has_vertical_neighbor(self.bands, self.band_count, y, run, self.gap)
            {
                continue;
            }
            return Some(BinaryRun {
                y: y as u32,
                start_x: run.start_x as u32,
                end_x: run.end_x as u32,
            });
        }
        None
    }
}

struct MinWidthCompactRunBandIter<'a> {
    bands: &'a [CompactHighPassRunBand],
    band_count: usize,
    min_width: u16,
    band_index: usize,
    local_y: usize,
    run_index: usize,
}

impl<'a> MinWidthCompactRunBandIter<'a> {
    fn new(bands: &'a [CompactHighPassRunBand], band_count: usize, min_width: u16) -> Self {
        Self {
            bands,
            band_count: band_count.min(bands.len()),
            min_width,
            band_index: 0,
            local_y: 0,
            run_index: 0,
        }
    }
}

impl Iterator for MinWidthCompactRunBandIter<'_> {
    type Item = BinaryRun;

    #[inline(always)]
    fn next(&mut self) -> Option<Self::Item> {
        while self.band_index < self.band_count {
            let (_, runs, row_start) = &self.bands[self.band_index];
            if self.local_y >= runs.height() as usize {
                self.band_index += 1;
                self.local_y = 0;
                self.run_index = 0;
                continue;
            }
            let row_offsets = runs.row_offsets();
            let row_start_offset = row_offsets[self.local_y];
            let row_end_offset = row_offsets[self.local_y + 1];
            if self.run_index >= row_end_offset.saturating_sub(row_start_offset) {
                self.local_y += 1;
                self.run_index = 0;
                continue;
            }
            let run = runs.runs()[row_start_offset + self.run_index];
            self.run_index += 1;
            if run.width() < self.min_width {
                continue;
            }
            return Some(BinaryRun {
                y: (row_start + self.local_y) as u32,
                start_x: run.start_x as u32,
                end_x: run.end_x as u32,
            });
        }
        None
    }
}

struct DilatedCompactRunBandIter<'a> {
    bands: &'a [CompactHighPassRunBand],
    band_count: usize,
    pad_x: u16,
    width: u16,
    band_index: usize,
    local_y: usize,
    run_index: usize,
}

impl<'a> DilatedCompactRunBandIter<'a> {
    fn new(
        bands: &'a [CompactHighPassRunBand],
        band_count: usize,
        pad_x: u16,
        width: usize,
    ) -> Self {
        Self {
            bands,
            band_count: band_count.min(bands.len()),
            pad_x,
            width: width.min(u16::MAX as usize) as u16,
            band_index: 0,
            local_y: 0,
            run_index: 0,
        }
    }

    #[inline(always)]
    fn expand_run(&self, run: RowRun) -> RowRun {
        RowRun {
            start_x: run.start_x.saturating_sub(self.pad_x),
            end_x: run.end_x.saturating_add(self.pad_x).min(self.width),
        }
    }
}

impl Iterator for DilatedCompactRunBandIter<'_> {
    type Item = BinaryRun;

    #[inline(always)]
    fn next(&mut self) -> Option<Self::Item> {
        while self.band_index < self.band_count {
            let (_, runs, row_start) = &self.bands[self.band_index];
            if self.local_y >= runs.height() as usize {
                self.band_index += 1;
                self.local_y = 0;
                self.run_index = 0;
                continue;
            }
            let row_offsets = runs.row_offsets();
            let row_start_offset = row_offsets[self.local_y];
            let row_end_offset = row_offsets[self.local_y + 1];
            if self.run_index >= row_end_offset.saturating_sub(row_start_offset) {
                self.local_y += 1;
                self.run_index = 0;
                continue;
            }

            let row_runs = runs.runs();
            let mut run = self.expand_run(row_runs[row_start_offset + self.run_index]);
            self.run_index += 1;
            while self.run_index < row_end_offset.saturating_sub(row_start_offset) {
                let next = self.expand_run(row_runs[row_start_offset + self.run_index]);
                if next.start_x > run.end_x {
                    break;
                }
                run.end_x = run.end_x.max(next.end_x);
                self.run_index += 1;
            }

            return Some(BinaryRun {
                y: (row_start + self.local_y) as u32,
                start_x: run.start_x as u32,
                end_x: run.end_x as u32,
            });
        }
        None
    }
}

struct TilePreclipCompactRunBandIter<'a> {
    bands: &'a [CompactHighPassRunBand],
    band_count: usize,
    tile_keep: &'a [u8],
    tile_cols: usize,
    tile_w: usize,
    tile_h: usize,
    width: usize,
    band_index: usize,
    local_y: usize,
    run_index: usize,
}

impl<'a> TilePreclipCompactRunBandIter<'a> {
    fn new(
        bands: &'a [CompactHighPassRunBand],
        band_count: usize,
        scratch: &'a TileRoiScratch,
        args: Args,
    ) -> Self {
        Self {
            bands,
            band_count: band_count.min(bands.len()),
            tile_keep: &scratch.tile_keep,
            tile_cols: args.width.div_ceil(args.ccl_tile_width.max(1)),
            tile_w: args.ccl_tile_width.max(1),
            tile_h: args.ccl_tile_height.max(1),
            width: args.width,
            band_index: 0,
            local_y: 0,
            run_index: 0,
        }
    }

    #[inline(always)]
    fn run_is_kept(&self, y: usize, run: RowRun) -> bool {
        if run.is_empty() || self.tile_cols == 0 {
            return false;
        }
        let x0 = (run.start_x as usize).min(self.width);
        let x1 = (run.end_x as usize).min(self.width);
        if x0 >= x1 {
            return false;
        }
        let tile_y = y / self.tile_h;
        let row_base = tile_y.saturating_mul(self.tile_cols);
        let first_tile = x0 / self.tile_w;
        let last_tile = (x1 - 1) / self.tile_w;
        for tile_x in first_tile..=last_tile.min(self.tile_cols.saturating_sub(1)) {
            if self.tile_keep.get(row_base + tile_x).copied().unwrap_or(0) != 0 {
                return true;
            }
        }
        false
    }
}

impl Iterator for TilePreclipCompactRunBandIter<'_> {
    type Item = BinaryRun;

    #[inline(always)]
    fn next(&mut self) -> Option<Self::Item> {
        while self.band_index < self.band_count {
            let (_, runs, row_start) = &self.bands[self.band_index];
            if self.local_y >= runs.height() as usize {
                self.band_index += 1;
                self.local_y = 0;
                self.run_index = 0;
                continue;
            }
            let row_offsets = runs.row_offsets();
            let row_start_offset = row_offsets[self.local_y];
            let row_end_offset = row_offsets[self.local_y + 1];
            if self.run_index >= row_end_offset.saturating_sub(row_start_offset) {
                self.local_y += 1;
                self.run_index = 0;
                continue;
            }
            let run = runs.runs()[row_start_offset + self.run_index];
            self.run_index += 1;
            let y = row_start + self.local_y;
            if !self.run_is_kept(y, run) {
                continue;
            }
            return Some(BinaryRun {
                y: y as u32,
                start_x: run.start_x as u32,
                end_x: run.end_x as u32,
            });
        }
        None
    }
}

fn compact_run_has_vertical_neighbor(
    bands: &[CompactHighPassRunBand],
    band_count: usize,
    y: usize,
    run: RowRun,
    gap: u16,
) -> bool {
    let gap = gap as usize;
    let start = (run.start_x as usize).saturating_sub(gap);
    let end = (run.end_x as usize).saturating_add(gap);
    if y > 0 && compact_row_has_overlap(bands, band_count, y - 1, start, end) {
        return true;
    }
    compact_row_has_overlap(bands, band_count, y + 1, start, end)
}

fn compact_row_has_overlap(
    bands: &[CompactHighPassRunBand],
    band_count: usize,
    y: usize,
    start: usize,
    end: usize,
) -> bool {
    let band_count = band_count.min(bands.len());
    for (_, runs, row_start) in bands[..band_count].iter() {
        let band_y0 = *row_start;
        let band_y1 = band_y0 + runs.height() as usize;
        if y < band_y0 || y >= band_y1 {
            continue;
        }
        let local_y = y - band_y0;
        for other in runs.row_runs(local_y as u32) {
            if other.end_x as usize > start && (other.start_x as usize) < end {
                return true;
            }
        }
        return false;
    }
    false
}

fn new_high_pass_run_bands(args: &Args) -> Vec<HighPassRunBand> {
    new_high_pass_run_bands_with_contrast(args, args.mask_offset)
}

fn mask_band_range(args: &Args, band_index: usize, band_count: usize) -> (usize, usize) {
    if args.height > 1 {
        if let Some(split_y) = args.mask_split_y {
            let split_y = split_y.clamp(1, args.height.saturating_sub(1));
            if band_count == 2 {
                return if band_index == 0 {
                    (0, split_y)
                } else {
                    (split_y, args.height)
                };
            }
            if args.rayon_threads == Some(2) && band_count > 2 {
                let split_band = band_count / 2;
                if band_index < split_band {
                    let band_height = split_y.div_ceil(split_band).max(1);
                    let row_start = band_index.saturating_mul(band_height).min(split_y);
                    let row_end = row_start.saturating_add(band_height).min(split_y);
                    return (row_start, row_end);
                }
                let lower_bands = band_count - split_band;
                let lower_height = args.height - split_y;
                let local_band = band_index - split_band;
                let band_height = lower_height.div_ceil(lower_bands).max(1);
                let row_start = split_y
                    .saturating_add(local_band.saturating_mul(band_height))
                    .min(args.height);
                let row_end = row_start.saturating_add(band_height).min(args.height);
                return (row_start, row_end);
            }
        }
    }
    let band_height = args.height.div_ceil(band_count).max(1);
    let row_start = band_index.saturating_mul(band_height).min(args.height);
    let row_end = row_start.saturating_add(band_height).min(args.height);
    (row_start, row_end)
}

fn new_compact_high_pass_run_bands(args: &Args) -> Vec<CompactHighPassRunBand> {
    let band_count = args.mask_row_bands.max(1);
    (0..band_count)
        .map(|band_index| {
            let (row_start, row_end) = mask_band_range(args, band_index, band_count);
            (
                BoxLocalHighPassThreshold::new(BoxLocalHighPassThresholdConfig {
                    radius: args.mask_radius,
                    dark_contrast: args.mask_offset,
                }),
                CompactRunImage::new(args.width as u32, row_end.saturating_sub(row_start) as u32),
                row_start,
            )
        })
        .collect()
}

fn new_mask_byte_bands(args: &Args) -> Vec<Vec<u8>> {
    let band_count = args.mask_row_bands.max(1);
    (0..band_count)
        .map(|band_index| {
            let (row_start, row_end) = mask_band_range(args, band_index, band_count);
            vec![0; row_end.saturating_sub(row_start).saturating_mul(args.width)]
        })
        .collect()
}

fn new_bitmask_high_pass_bands(args: &Args) -> Vec<BitmaskHighPassBand> {
    let band_count = args.mask_row_bands.max(1);
    (0..band_count)
        .map(|band_index| {
            let (row_start, row_end) = mask_band_range(args, band_index, band_count);
            (
                BoxLocalHighPassThreshold::new(BoxLocalHighPassThresholdConfig {
                    radius: args.mask_radius,
                    dark_contrast: args.mask_offset,
                }),
                BitMaskImage::new(args.width as u32, row_end.saturating_sub(row_start) as u32),
                row_start,
            )
        })
        .collect()
}

fn new_bright_high_pass_run_bands(args: &Args) -> Vec<HighPassRunBand> {
    new_high_pass_run_bands_with_contrast(args, args.bright_roi_offset.saturating_neg())
}

fn new_dual_high_pass_run_bands(args: &Args) -> Vec<DualHighPassRunBand> {
    let band_count = args.mask_row_bands.max(1);
    (0..band_count)
        .map(|_| {
            (
                BoxLocalHighPassThreshold::new(BoxLocalHighPassThresholdConfig {
                    radius: args.mask_radius,
                    dark_contrast: args.mask_offset,
                }),
                Vec::new(),
                Vec::new(),
            )
        })
        .collect()
}

fn new_high_pass_run_bands_with_contrast(args: &Args, dark_contrast: i16) -> Vec<HighPassRunBand> {
    let band_count = args.mask_row_bands.max(1);
    (0..band_count)
        .map(|_| {
            (
                BoxLocalHighPassThreshold::new(BoxLocalHighPassThresholdConfig {
                    radius: args.mask_radius,
                    dark_contrast,
                }),
                Vec::new(),
            )
        })
        .collect()
}

fn dual_bright_run_count(bands: &[DualHighPassRunBand], band_count: usize) -> usize {
    bands[..band_count]
        .iter()
        .map(|(_, _, runs)| runs.len())
        .sum()
}

fn high_pass_run_count(bands: &[HighPassRunBand], band_count: usize) -> usize {
    bands[..band_count].iter().map(|(_, runs)| runs.len()).sum()
}

fn compact_high_pass_run_count(bands: &[CompactHighPassRunBand], band_count: usize) -> usize {
    bands[..band_count]
        .iter()
        .map(|(_, runs, _)| runs.runs().len())
        .sum()
}

fn tile_roi_proposal_supported(args: Args) -> bool {
    args.binary_path == BinaryPath::CompactRuns && args.run_bands_direct && args.mask_row_bands > 1
}

fn ccl_tile_preclip_supported(args: Args) -> bool {
    args.binary_path == BinaryPath::CompactRuns
        && args.run_bands_direct
        && args.mask_row_bands > 1
        && args.roi_ccl == RoiCcl::RunLength
}

fn ccl_tile_preclip_min_area(args: Args) -> u32 {
    let mut min_area = args.min_area;
    if args.rescue_min_extent_percent.is_some() {
        min_area = min_area.min(args.rescue_min_area);
    }
    min_area
}

fn ccl_tile_preclip_can_drop_components(args: Args) -> bool {
    !args.disable_component_prefilter
        && args.fragment_roi_gap == 0
        && args.fragment_roi_project_x100 == 0
        && !args.bright_roi_deferred
}

fn scratch_tile_roi_capacity_bytes(scratch: &TileRoiScratch) -> usize {
    scratch
        .active
        .capacity()
        .saturating_add(
            scratch
                .foreground_pixels
                .capacity()
                .saturating_mul(std::mem::size_of::<u16>()),
        )
        .saturating_add(scratch.foreground_rows.capacity())
        .saturating_add(
            scratch
                .row_seen
                .capacity()
                .saturating_mul(std::mem::size_of::<u16>()),
        )
        .saturating_add(scratch.visited.capacity())
        .saturating_add(
            scratch
                .stack
                .capacity()
                .saturating_mul(std::mem::size_of::<usize>()),
        )
        .saturating_add(
            scratch
                .component_tiles
                .capacity()
                .saturating_mul(std::mem::size_of::<usize>()),
        )
        .saturating_add(
            scratch
                .tile_labels
                .capacity()
                .saturating_mul(std::mem::size_of::<u32>()),
        )
        .saturating_add(scratch.tile_keep.capacity())
        .saturating_add(
            scratch
                .components
                .items
                .capacity()
                .saturating_mul(std::mem::size_of::<Component>()),
        )
}

#[allow(clippy::too_many_arguments)]
fn push_tile_roi_component(
    args: Args,
    components: &mut Components,
    label: &mut u32,
    min_tx: usize,
    max_tx: usize,
    min_ty: usize,
    max_ty: usize,
    tile_w: usize,
    tile_h: usize,
) {
    let unpadded_x0 = min_tx.saturating_mul(tile_w).min(args.width);
    let unpadded_y0 = min_ty.saturating_mul(tile_h).min(args.height);
    let unpadded_x1 = ((max_tx + 1).saturating_mul(tile_w)).min(args.width);
    let unpadded_y1 = ((max_ty + 1).saturating_mul(tile_h)).min(args.height);
    if unpadded_x0 >= unpadded_x1 || unpadded_y0 >= unpadded_y1 {
        return;
    }
    let pad = args.tile_roi_pad as usize;
    let x0 = unpadded_x0.saturating_sub(pad);
    let y0 = unpadded_y0.saturating_sub(pad);
    let x1 = unpadded_x1.saturating_add(pad).min(args.width);
    let y1 = unpadded_y1.saturating_add(pad).min(args.height);
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    let area = (max_tx - min_tx + 1)
        .saturating_mul(max_ty - min_ty + 1)
        .saturating_mul(tile_w)
        .saturating_mul(tile_h)
        .min(u32::MAX as usize) as u32;
    components.items.push(Component {
        label: *label,
        area: area.max(1),
        min_x: x0 as u32,
        min_y: y0 as u32,
        max_x: x1.saturating_sub(1) as u32,
        max_y: y1.saturating_sub(1) as u32,
    });
    *label = (*label).saturating_add(1);
}

fn reset_tile_roi_scratch(
    args: Args,
    scratch: &mut TileRoiScratch,
) -> (usize, usize, usize, usize) {
    let tile_w = args.tile_roi_width.max(1);
    let tile_h = args.tile_roi_height.max(1);
    let tile_cols = args.width.div_ceil(tile_w);
    let tile_rows = args.height.div_ceil(tile_h);
    let tile_count = tile_cols.saturating_mul(tile_rows);
    scratch.active.clear();
    scratch.active.resize(tile_count, 0);
    scratch.foreground_pixels.clear();
    scratch.foreground_pixels.resize(tile_count, 0);
    scratch.foreground_rows.clear();
    scratch.foreground_rows.resize(tile_count, 0);
    scratch.row_seen.clear();
    scratch.row_seen.resize(tile_count, 0);
    scratch.visited.clear();
    scratch.visited.resize(tile_count, 0);
    scratch.stack.clear();
    scratch.component_tiles.clear();
    scratch.components.items.clear();
    scratch.active_tile_count = 0;
    (tile_w, tile_h, tile_cols, tile_rows)
}

fn accumulate_tile_roi_segment(
    args: Args,
    scratch: &mut TileRoiScratch,
    tile_w: usize,
    tile_h: usize,
    tile_cols: usize,
    global_y: usize,
    x0: usize,
    x1: usize,
) {
    if global_y >= args.height || x0 >= x1 || tile_cols == 0 {
        return;
    }
    let tile_y = global_y / tile_h;
    let row_base = tile_y.saturating_mul(tile_cols);
    let row_marker = (global_y + 1).min(u16::MAX as usize) as u16;
    let first_tile = x0 / tile_w;
    let last_tile = (x1 - 1) / tile_w;
    for tile_x in first_tile..=last_tile.min(tile_cols.saturating_sub(1)) {
        let index = row_base + tile_x;
        let tile_x0 = tile_x.saturating_mul(tile_w);
        let tile_x1 = tile_x0.saturating_add(tile_w).min(args.width);
        let overlap = x1.min(tile_x1).saturating_sub(x0.max(tile_x0));
        if overlap > 0 {
            scratch.foreground_pixels[index] = scratch.foreground_pixels[index]
                .saturating_add(overlap.min(u16::MAX as usize) as u16);
            if scratch.row_seen[index] != row_marker {
                scratch.row_seen[index] = row_marker;
                scratch.foreground_rows[index] = scratch.foreground_rows[index].saturating_add(1);
            }
        }
    }
}

fn prepare_ccl_tile_preclip_from_compact_run_bands(
    args: Args,
    bands: &[CompactHighPassRunBand],
    scratch: &mut TileRoiScratch,
) {
    let tile_w = args.ccl_tile_width.max(1);
    let tile_h = args.ccl_tile_height.max(1);
    let tile_cols = args.width.div_ceil(tile_w);
    let tile_rows = args.height.div_ceil(tile_h);
    let tile_count = tile_cols.saturating_mul(tile_rows);
    scratch.active.clear();
    scratch.active.resize(tile_count, 0);
    scratch.foreground_pixels.clear();
    scratch.foreground_pixels.resize(tile_count, 0);
    scratch.visited.clear();
    scratch.visited.resize(tile_count, 0);
    scratch.tile_labels.clear();
    scratch.tile_labels.resize(tile_count, 0);
    scratch.tile_keep.clear();
    scratch.tile_keep.resize(tile_count, 0);
    scratch.stack.clear();
    scratch.active_tile_count = 0;

    let band_count = args.mask_row_bands.max(1).min(args.height).min(bands.len());
    for (_, runs, row_start) in &bands[..band_count] {
        let row_offsets = runs.row_offsets();
        let row_runs = runs.runs();
        let rows = runs.height() as usize;
        for local_y in 0..rows {
            let global_y = row_start.saturating_add(local_y);
            if global_y >= args.height {
                break;
            }
            let tile_y = global_y / tile_h;
            let row_base = tile_y.saturating_mul(tile_cols);
            let start = row_offsets[local_y];
            let end = row_offsets[local_y + 1];
            for run in &row_runs[start..end] {
                if run.is_empty() {
                    continue;
                }
                let x0 = (run.start_x as usize).min(args.width);
                let x1 = (run.end_x as usize).min(args.width);
                if x0 >= x1 {
                    continue;
                }
                let first_tile = x0 / tile_w;
                let last_tile = (x1 - 1) / tile_w;
                for tile_x in first_tile..=last_tile.min(tile_cols.saturating_sub(1)) {
                    let index = row_base + tile_x;
                    let tile_x0 = tile_x.saturating_mul(tile_w);
                    let tile_x1 = tile_x0.saturating_add(tile_w).min(args.width);
                    let overlap = x1.min(tile_x1).saturating_sub(x0.max(tile_x0));
                    if overlap == 0 {
                        continue;
                    }
                    if scratch.active[index] == 0 {
                        scratch.active[index] = 1;
                        scratch.active_tile_count = scratch.active_tile_count.saturating_add(1);
                    }
                    scratch.foreground_pixels[index] = scratch.foreground_pixels[index]
                        .saturating_add(overlap.min(u16::MAX as usize) as u16);
                }
            }
        }
    }

    if !ccl_tile_preclip_can_drop_components(args) {
        scratch.tile_keep.fill(1);
        return;
    }

    let min_area = u64::from(ccl_tile_preclip_min_area(args));
    let min_width = args.min_width as usize;
    let min_height = args.min_height as usize;
    let pad = args.ccl_tile_pad as usize;
    let mut label = 1u32;
    for index in 0..tile_count {
        if scratch.active[index] == 0 || scratch.visited[index] != 0 {
            continue;
        }
        scratch.visited[index] = 1;
        scratch.stack.clear();
        scratch.component_tiles.clear();
        scratch.stack.push(index);
        let mut min_tx = index % tile_cols;
        let mut max_tx = min_tx;
        let mut min_ty = index / tile_cols;
        let mut max_ty = min_ty;
        let mut foreground = 0u64;

        while let Some(tile_index) = scratch.stack.pop() {
            scratch.tile_labels[tile_index] = label;
            scratch.component_tiles.push(tile_index);
            foreground =
                foreground.saturating_add(u64::from(scratch.foreground_pixels[tile_index]));
            let tx = tile_index % tile_cols;
            let ty = tile_index / tile_cols;
            min_tx = min_tx.min(tx);
            max_tx = max_tx.max(tx);
            min_ty = min_ty.min(ty);
            max_ty = max_ty.max(ty);

            let x_begin = tx.saturating_sub(1);
            let x_end = (tx + 1).min(tile_cols.saturating_sub(1));
            let y_begin = ty.saturating_sub(1);
            let y_end = (ty + 1).min(tile_rows.saturating_sub(1));
            for ny in y_begin..=y_end {
                for nx in x_begin..=x_end {
                    if nx == tx && ny == ty {
                        continue;
                    }
                    let neighbor = ny * tile_cols + nx;
                    if scratch.active[neighbor] != 0 && scratch.visited[neighbor] == 0 {
                        scratch.visited[neighbor] = 1;
                        scratch.stack.push(neighbor);
                    }
                }
            }
        }

        let component_w = (max_tx - min_tx + 1)
            .saturating_mul(tile_w)
            .saturating_add(pad.saturating_mul(2));
        let component_h = (max_ty - min_ty + 1)
            .saturating_mul(tile_h)
            .saturating_add(pad.saturating_mul(2));
        let keep = component_w >= min_width && component_h >= min_height && foreground >= min_area;
        if keep {
            for tile_index in scratch.component_tiles.iter().copied() {
                scratch.tile_keep[tile_index] = 1;
            }
        }
        label = label.saturating_add(1);
    }
}

fn finalize_tile_roi_components(
    args: Args,
    scratch: &mut TileRoiScratch,
    tile_w: usize,
    tile_h: usize,
    tile_cols: usize,
    tile_rows: usize,
) {
    let tile_count = tile_cols.saturating_mul(tile_rows);
    let min_pixels = args.tile_roi_min_pixels.min(u16::MAX as usize) as u16;
    let min_rows = args.tile_roi_min_rows.min(u8::MAX as usize) as u8;
    let max_density_percent = args.tile_roi_max_density_percent.min(100);
    let max_pixels = tile_w
        .saturating_mul(tile_h)
        .saturating_mul(max_density_percent as usize)
        .saturating_add(99)
        / 100;
    let max_pixels = max_pixels.max(1).min(u16::MAX as usize) as u16;
    for index in 0..tile_count {
        if scratch.foreground_pixels[index] >= min_pixels
            && scratch.foreground_pixels[index] <= max_pixels
            && scratch.foreground_rows[index] >= min_rows
        {
            scratch.active[index] = 1;
            scratch.active_tile_count = scratch.active_tile_count.saturating_add(1);
        }
    }

    let mut label = 1u32;
    for index in 0..tile_count {
        if scratch.active[index] == 0 || scratch.visited[index] != 0 {
            continue;
        }
        scratch.visited[index] = 1;
        scratch.stack.push(index);
        scratch.component_tiles.clear();
        let mut min_tx = index % tile_cols;
        let mut max_tx = min_tx;
        let mut min_ty = index / tile_cols;
        let mut max_ty = min_ty;

        while let Some(tile_index) = scratch.stack.pop() {
            let tx = tile_index % tile_cols;
            let ty = tile_index / tile_cols;
            scratch.component_tiles.push(tile_index);
            min_tx = min_tx.min(tx);
            max_tx = max_tx.max(tx);
            min_ty = min_ty.min(ty);
            max_ty = max_ty.max(ty);

            let x_begin = tx.saturating_sub(1);
            let x_end = (tx + 1).min(tile_cols.saturating_sub(1));
            let y_begin = ty.saturating_sub(1);
            let y_end = (ty + 1).min(tile_rows.saturating_sub(1));
            for ny in y_begin..=y_end {
                for nx in x_begin..=x_end {
                    let same_tile = nx == tx && ny == ty;
                    let diagonal = nx != tx && ny != ty;
                    if same_tile || (args.tile_roi_connect4 && diagonal) {
                        continue;
                    }
                    let neighbor = ny * tile_cols + nx;
                    if scratch.active[neighbor] != 0 && scratch.visited[neighbor] == 0 {
                        scratch.visited[neighbor] = 1;
                        scratch.stack.push(neighbor);
                    }
                }
            }
        }

        let component_pixel_width = (max_tx - min_tx + 1).saturating_mul(tile_w);
        let component_pixel_height = (max_ty - min_ty + 1).saturating_mul(tile_h);
        let component_pixel_area = component_pixel_width.saturating_mul(component_pixel_height);
        if args.tile_roi_split_area > 0 && component_pixel_area >= args.tile_roi_split_area {
            let split_tile_w = args.tile_roi_split_width.div_ceil(tile_w).max(1);
            let split_tile_h = args.tile_roi_split_height.div_ceil(tile_h).max(1);
            for chunk_ty in (min_ty..=max_ty).step_by(split_tile_h) {
                let chunk_max_ty = (chunk_ty + split_tile_h - 1).min(max_ty);
                for chunk_tx in (min_tx..=max_tx).step_by(split_tile_w) {
                    let chunk_max_tx = (chunk_tx + split_tile_w - 1).min(max_tx);
                    let mut sub_min_tx = usize::MAX;
                    let mut sub_max_tx = 0usize;
                    let mut sub_min_ty = usize::MAX;
                    let mut sub_max_ty = 0usize;
                    for tile_index in scratch.component_tiles.iter().copied() {
                        let tx = tile_index % tile_cols;
                        let ty = tile_index / tile_cols;
                        if tx < chunk_tx || tx > chunk_max_tx || ty < chunk_ty || ty > chunk_max_ty
                        {
                            continue;
                        }
                        sub_min_tx = sub_min_tx.min(tx);
                        sub_max_tx = sub_max_tx.max(tx);
                        sub_min_ty = sub_min_ty.min(ty);
                        sub_max_ty = sub_max_ty.max(ty);
                    }
                    if sub_min_tx != usize::MAX {
                        push_tile_roi_component(
                            args,
                            &mut scratch.components,
                            &mut label,
                            sub_min_tx,
                            sub_max_tx,
                            sub_min_ty,
                            sub_max_ty,
                            tile_w,
                            tile_h,
                        );
                    }
                }
            }
        } else {
            push_tile_roi_component(
                args,
                &mut scratch.components,
                &mut label,
                min_tx,
                max_tx,
                min_ty,
                max_ty,
                tile_w,
                tile_h,
            );
        }
    }
}

fn propose_tile_roi_components_from_compact_run_bands(
    args: Args,
    bands: &[CompactHighPassRunBand],
    scratch: &mut TileRoiScratch,
) {
    let tile_w = args.tile_roi_width.max(1);
    let tile_h = args.tile_roi_height.max(1);
    let tile_cols = args.width.div_ceil(tile_w);
    let tile_rows = args.height.div_ceil(tile_h);
    let tile_count = tile_cols.saturating_mul(tile_rows);
    scratch.active.clear();
    scratch.active.resize(tile_count, 0);
    scratch.foreground_pixels.clear();
    scratch.foreground_pixels.resize(tile_count, 0);
    scratch.foreground_rows.clear();
    scratch.foreground_rows.resize(tile_count, 0);
    scratch.row_seen.clear();
    scratch.row_seen.resize(tile_count, 0);
    scratch.visited.clear();
    scratch.visited.resize(tile_count, 0);
    scratch.stack.clear();
    scratch.component_tiles.clear();
    scratch.components.items.clear();
    scratch.active_tile_count = 0;

    let band_count = args.mask_row_bands.max(1).min(args.height).min(bands.len());
    for (_, runs, row_start) in &bands[..band_count] {
        let row_offsets = runs.row_offsets();
        let row_runs = runs.runs();
        let rows = runs.height() as usize;
        for local_y in 0..rows {
            let global_y = row_start.saturating_add(local_y);
            if global_y >= args.height {
                break;
            }
            let tile_y = global_y / tile_h;
            let row_base = tile_y.saturating_mul(tile_cols);
            let row_marker = (global_y + 1).min(u16::MAX as usize) as u16;
            let start = row_offsets[local_y];
            let end = row_offsets[local_y + 1];
            for run in &row_runs[start..end] {
                if run.is_empty() {
                    continue;
                }
                let x0 = (run.start_x as usize).min(args.width);
                let x1 = (run.end_x as usize).min(args.width);
                if x0 >= x1 {
                    continue;
                }
                let first_tile = x0 / tile_w;
                let last_tile = (x1 - 1) / tile_w;
                for tile_x in first_tile..=last_tile.min(tile_cols.saturating_sub(1)) {
                    let index = row_base + tile_x;
                    let tile_x0 = tile_x.saturating_mul(tile_w);
                    let tile_x1 = tile_x0.saturating_add(tile_w).min(args.width);
                    let overlap = x1.min(tile_x1).saturating_sub(x0.max(tile_x0));
                    if overlap > 0 {
                        scratch.foreground_pixels[index] = scratch.foreground_pixels[index]
                            .saturating_add(overlap.min(u16::MAX as usize) as u16);
                        if scratch.row_seen[index] != row_marker {
                            scratch.row_seen[index] = row_marker;
                            scratch.foreground_rows[index] =
                                scratch.foreground_rows[index].saturating_add(1);
                        }
                    }
                }
            }
        }
    }

    let min_pixels = args.tile_roi_min_pixels.min(u16::MAX as usize) as u16;
    let min_rows = args.tile_roi_min_rows.min(u8::MAX as usize) as u8;
    let max_density_percent = args.tile_roi_max_density_percent.min(100);
    let max_pixels = tile_w
        .saturating_mul(tile_h)
        .saturating_mul(max_density_percent as usize)
        .saturating_add(99)
        / 100;
    let max_pixels = max_pixels.max(1).min(u16::MAX as usize) as u16;
    for index in 0..tile_count {
        if scratch.foreground_pixels[index] >= min_pixels
            && scratch.foreground_pixels[index] <= max_pixels
            && scratch.foreground_rows[index] >= min_rows
        {
            scratch.active[index] = 1;
            scratch.active_tile_count = scratch.active_tile_count.saturating_add(1);
        }
    }

    let mut label = 1u32;
    for index in 0..tile_count {
        if scratch.active[index] == 0 || scratch.visited[index] != 0 {
            continue;
        }
        scratch.visited[index] = 1;
        scratch.stack.push(index);
        scratch.component_tiles.clear();
        let mut min_tx = index % tile_cols;
        let mut max_tx = min_tx;
        let mut min_ty = index / tile_cols;
        let mut max_ty = min_ty;

        while let Some(tile_index) = scratch.stack.pop() {
            let tx = tile_index % tile_cols;
            let ty = tile_index / tile_cols;
            scratch.component_tiles.push(tile_index);
            min_tx = min_tx.min(tx);
            max_tx = max_tx.max(tx);
            min_ty = min_ty.min(ty);
            max_ty = max_ty.max(ty);

            let x_begin = tx.saturating_sub(1);
            let x_end = (tx + 1).min(tile_cols.saturating_sub(1));
            let y_begin = ty.saturating_sub(1);
            let y_end = (ty + 1).min(tile_rows.saturating_sub(1));
            for ny in y_begin..=y_end {
                for nx in x_begin..=x_end {
                    let same_tile = nx == tx && ny == ty;
                    let diagonal = nx != tx && ny != ty;
                    if same_tile || (args.tile_roi_connect4 && diagonal) {
                        continue;
                    }
                    let neighbor = ny * tile_cols + nx;
                    if scratch.active[neighbor] != 0 && scratch.visited[neighbor] == 0 {
                        scratch.visited[neighbor] = 1;
                        scratch.stack.push(neighbor);
                    }
                }
            }
        }

        let component_pixel_width = (max_tx - min_tx + 1).saturating_mul(tile_w);
        let component_pixel_height = (max_ty - min_ty + 1).saturating_mul(tile_h);
        let component_pixel_area = component_pixel_width.saturating_mul(component_pixel_height);
        if args.tile_roi_split_area > 0 && component_pixel_area >= args.tile_roi_split_area {
            let split_tile_w = args.tile_roi_split_width.div_ceil(tile_w).max(1);
            let split_tile_h = args.tile_roi_split_height.div_ceil(tile_h).max(1);
            for chunk_ty in (min_ty..=max_ty).step_by(split_tile_h) {
                let chunk_max_ty = (chunk_ty + split_tile_h - 1).min(max_ty);
                for chunk_tx in (min_tx..=max_tx).step_by(split_tile_w) {
                    let chunk_max_tx = (chunk_tx + split_tile_w - 1).min(max_tx);
                    let mut sub_min_tx = usize::MAX;
                    let mut sub_max_tx = 0usize;
                    let mut sub_min_ty = usize::MAX;
                    let mut sub_max_ty = 0usize;
                    for tile_index in scratch.component_tiles.iter().copied() {
                        let tx = tile_index % tile_cols;
                        let ty = tile_index / tile_cols;
                        if tx < chunk_tx || tx > chunk_max_tx || ty < chunk_ty || ty > chunk_max_ty
                        {
                            continue;
                        }
                        sub_min_tx = sub_min_tx.min(tx);
                        sub_max_tx = sub_max_tx.max(tx);
                        sub_min_ty = sub_min_ty.min(ty);
                        sub_max_ty = sub_max_ty.max(ty);
                    }
                    if sub_min_tx != usize::MAX {
                        push_tile_roi_component(
                            args,
                            &mut scratch.components,
                            &mut label,
                            sub_min_tx,
                            sub_max_tx,
                            sub_min_ty,
                            sub_max_ty,
                            tile_w,
                            tile_h,
                        );
                    }
                }
            }
        } else {
            push_tile_roi_component(
                args,
                &mut scratch.components,
                &mut label,
                min_tx,
                max_tx,
                min_ty,
                max_ty,
                tile_w,
                tile_h,
            );
        }
    }
}

fn compact_row_runs_at<'a>(
    bands: &'a [CompactHighPassRunBand],
    band_count: usize,
    y: usize,
) -> &'a [RowRun] {
    let band_count = band_count.min(bands.len());
    for (_, runs, row_start) in bands[..band_count].iter() {
        let band_y0 = *row_start;
        let band_y1 = band_y0 + runs.height() as usize;
        if y < band_y0 || y >= band_y1 {
            continue;
        }
        let local_y = y - band_y0;
        return runs.row_runs(local_y as u32);
    }
    &[]
}

fn propose_missing_tile_roi_components_from_compact_run_bands(
    args: Args,
    aux_bands: &[CompactHighPassRunBand],
    primary_bands: &[CompactHighPassRunBand],
    scratch: &mut TileRoiScratch,
) {
    let (tile_w, tile_h, tile_cols, tile_rows) = reset_tile_roi_scratch(args, scratch);
    let aux_band_count = args
        .mask_row_bands
        .max(1)
        .min(args.height)
        .min(aux_bands.len());
    let primary_band_count = args
        .mask_row_bands
        .max(1)
        .min(args.height)
        .min(primary_bands.len());
    for (_, aux_runs, row_start) in &aux_bands[..aux_band_count] {
        let rows = aux_runs.height() as usize;
        for local_y in 0..rows {
            let global_y = row_start.saturating_add(local_y);
            if global_y >= args.height {
                break;
            }
            let primary_runs = compact_row_runs_at(primary_bands, primary_band_count, global_y);
            for aux_run in aux_runs.row_runs(local_y as u32).iter().copied() {
                if aux_run.is_empty() {
                    continue;
                }
                let x0 = (aux_run.start_x as usize).min(args.width);
                let x1 = (aux_run.end_x as usize).min(args.width);
                if x0 >= x1 {
                    continue;
                }
                let mut cursor = x0;
                for primary_run in primary_runs.iter().copied() {
                    let px0 = primary_run.start_x as usize;
                    let px1 = primary_run.end_x as usize;
                    if px1 <= cursor {
                        continue;
                    }
                    if px0 >= x1 {
                        break;
                    }
                    let gap_end = px0.min(x1);
                    if cursor < gap_end {
                        accumulate_tile_roi_segment(
                            args, scratch, tile_w, tile_h, tile_cols, global_y, cursor, gap_end,
                        );
                    }
                    cursor = cursor.max(px1.min(x1));
                    if cursor >= x1 {
                        break;
                    }
                }
                if cursor < x1 {
                    accumulate_tile_roi_segment(
                        args, scratch, tile_w, tile_h, tile_cols, global_y, cursor, x1,
                    );
                }
            }
        }
    }
    finalize_tile_roi_components(args, scratch, tile_w, tile_h, tile_cols, tile_rows);
}

fn propose_edge_tile_roi_components_from_compact_run_bands(
    args: Args,
    bands: &[CompactHighPassRunBand],
    scratch: &mut TileRoiScratch,
) {
    let tile_w = args.tile_roi_width.max(1);
    let tile_h = args.tile_roi_height.max(1);
    let tile_cols = args.width.div_ceil(tile_w);
    let tile_rows = args.height.div_ceil(tile_h);
    let tile_count = tile_cols.saturating_mul(tile_rows);
    scratch.active.clear();
    scratch.active.resize(tile_count, 0);
    scratch.foreground_pixels.clear();
    scratch.foreground_pixels.resize(tile_count, 0);
    scratch.foreground_rows.clear();
    scratch.foreground_rows.resize(tile_count, 0);
    scratch.row_seen.clear();
    scratch.row_seen.resize(tile_count, 0);
    scratch.visited.clear();
    scratch.visited.resize(tile_count, 0);
    scratch.stack.clear();
    scratch.component_tiles.clear();
    scratch.components.items.clear();
    scratch.active_tile_count = 0;

    let band_count = args.mask_row_bands.max(1).min(args.height).min(bands.len());
    for (_, runs, row_start) in &bands[..band_count] {
        let row_offsets = runs.row_offsets();
        let row_runs = runs.runs();
        let rows = runs.height() as usize;
        for local_y in 0..rows {
            let global_y = row_start.saturating_add(local_y);
            if global_y >= args.height {
                break;
            }
            let tile_y = global_y / tile_h;
            let row_base = tile_y.saturating_mul(tile_cols);
            let row_marker = (global_y + 1).min(u16::MAX as usize) as u16;
            let start = row_offsets[local_y];
            let end = row_offsets[local_y + 1];
            for run in &row_runs[start..end] {
                if run.is_empty() {
                    continue;
                }
                let x0 = (run.start_x as usize).min(args.width);
                let x1 = (run.end_x as usize).min(args.width);
                if x0 >= x1 {
                    continue;
                }
                let edge_tiles = [x0 / tile_w, x1.saturating_sub(1) / tile_w];
                for tile_x in edge_tiles {
                    if tile_x >= tile_cols {
                        continue;
                    }
                    let index = row_base + tile_x;
                    scratch.foreground_pixels[index] =
                        scratch.foreground_pixels[index].saturating_add(1);
                    if scratch.row_seen[index] != row_marker {
                        scratch.row_seen[index] = row_marker;
                        scratch.foreground_rows[index] =
                            scratch.foreground_rows[index].saturating_add(1);
                    }
                }
            }
        }
    }

    let min_edges = args.tile_roi_min_pixels.min(u16::MAX as usize) as u16;
    let min_rows = args.tile_roi_min_rows.min(u8::MAX as usize) as u8;
    for index in 0..tile_count {
        if scratch.foreground_pixels[index] >= min_edges
            && scratch.foreground_rows[index] >= min_rows
        {
            scratch.active[index] = 1;
            scratch.active_tile_count = scratch.active_tile_count.saturating_add(1);
        }
    }

    let mut label = 1u32;
    for index in 0..tile_count {
        if scratch.active[index] == 0 || scratch.visited[index] != 0 {
            continue;
        }
        scratch.visited[index] = 1;
        scratch.stack.push(index);
        scratch.component_tiles.clear();
        let mut min_tx = index % tile_cols;
        let mut max_tx = min_tx;
        let mut min_ty = index / tile_cols;
        let mut max_ty = min_ty;

        while let Some(tile_index) = scratch.stack.pop() {
            let tx = tile_index % tile_cols;
            let ty = tile_index / tile_cols;
            scratch.component_tiles.push(tile_index);
            min_tx = min_tx.min(tx);
            max_tx = max_tx.max(tx);
            min_ty = min_ty.min(ty);
            max_ty = max_ty.max(ty);

            let x_begin = tx.saturating_sub(1);
            let x_end = (tx + 1).min(tile_cols.saturating_sub(1));
            let y_begin = ty.saturating_sub(1);
            let y_end = (ty + 1).min(tile_rows.saturating_sub(1));
            for ny in y_begin..=y_end {
                for nx in x_begin..=x_end {
                    let same_tile = nx == tx && ny == ty;
                    let diagonal = nx != tx && ny != ty;
                    if same_tile || (args.tile_roi_connect4 && diagonal) {
                        continue;
                    }
                    let neighbor = ny * tile_cols + nx;
                    if scratch.active[neighbor] != 0 && scratch.visited[neighbor] == 0 {
                        scratch.visited[neighbor] = 1;
                        scratch.stack.push(neighbor);
                    }
                }
            }
        }

        let component_pixel_width = (max_tx - min_tx + 1).saturating_mul(tile_w);
        let component_pixel_height = (max_ty - min_ty + 1).saturating_mul(tile_h);
        let component_pixel_area = component_pixel_width.saturating_mul(component_pixel_height);
        if args.tile_roi_split_area > 0 && component_pixel_area >= args.tile_roi_split_area {
            let split_tile_w = args.tile_roi_split_width.div_ceil(tile_w).max(1);
            let split_tile_h = args.tile_roi_split_height.div_ceil(tile_h).max(1);
            for chunk_ty in (min_ty..=max_ty).step_by(split_tile_h) {
                let chunk_max_ty = (chunk_ty + split_tile_h - 1).min(max_ty);
                for chunk_tx in (min_tx..=max_tx).step_by(split_tile_w) {
                    let chunk_max_tx = (chunk_tx + split_tile_w - 1).min(max_tx);
                    let mut sub_min_tx = usize::MAX;
                    let mut sub_max_tx = 0usize;
                    let mut sub_min_ty = usize::MAX;
                    let mut sub_max_ty = 0usize;
                    for tile_index in scratch.component_tiles.iter().copied() {
                        let tx = tile_index % tile_cols;
                        let ty = tile_index / tile_cols;
                        if tx < chunk_tx || tx > chunk_max_tx || ty < chunk_ty || ty > chunk_max_ty
                        {
                            continue;
                        }
                        sub_min_tx = sub_min_tx.min(tx);
                        sub_max_tx = sub_max_tx.max(tx);
                        sub_min_ty = sub_min_ty.min(ty);
                        sub_max_ty = sub_max_ty.max(ty);
                    }
                    if sub_min_tx != usize::MAX {
                        push_tile_roi_component(
                            args,
                            &mut scratch.components,
                            &mut label,
                            sub_min_tx,
                            sub_max_tx,
                            sub_min_ty,
                            sub_max_ty,
                            tile_w,
                            tile_h,
                        );
                    }
                }
            }
        } else {
            push_tile_roi_component(
                args,
                &mut scratch.components,
                &mut label,
                min_tx,
                max_tx,
                min_ty,
                max_ty,
                tile_w,
                tile_h,
            );
        }
    }
}

#[cfg(feature = "rayon")]
fn apply_high_pass_dark_bright_runs_row_bands(
    args: &Args,
    src: &FrameLease,
    dark_dst: &mut RunImage,
    bright_dst: Option<&mut RunImage>,
    bands: &mut [DualHighPassRunBand],
) -> Result<(), Box<dyn std::error::Error>> {
    let band_count = args.mask_row_bands.max(1).min(args.height).min(bands.len());
    let bright_offset = args.bright_roi_offset.saturating_neg();
    if band_count <= 1 {
        if let Some((threshold, dark_runs, bright_runs)) = bands.first_mut() {
            dark_runs.clear();
            bright_runs.clear();
            threshold.apply_dark_bright_runs_range(
                src,
                dark_runs,
                bright_runs,
                bright_offset,
                0,
                args.height,
            )?;
            dark_dst.rebuild_from_trusted_sorted_runs(
                args.width as u32,
                args.height as u32,
                dark_runs.iter().copied(),
            );
            if let Some(bright_dst) = bright_dst {
                bright_dst.rebuild_from_trusted_sorted_runs(
                    args.width as u32,
                    args.height as u32,
                    bright_runs.iter().copied(),
                );
            }
            return Ok(());
        }
    }

    bands[..band_count]
        .par_iter_mut()
        .enumerate()
        .try_for_each(|(band_index, (threshold, dark_runs, bright_runs))| {
            dark_runs.clear();
            bright_runs.clear();
            let (row_start, row_end) = mask_band_range(args, band_index, band_count);
            if row_start < row_end {
                let reserve = args
                    .width
                    .saturating_mul(row_end - row_start)
                    .saturating_div(32);
                dark_runs.reserve(reserve);
                bright_runs.reserve(reserve);
                threshold.apply_dark_bright_runs_range(
                    src,
                    dark_runs,
                    bright_runs,
                    bright_offset,
                    row_start,
                    row_end,
                )?;
            }
            Ok::<(), eidos_core::EidosError>(())
        })?;

    let dark_total_runs = bands[..band_count]
        .iter()
        .map(|(_, runs, _)| runs.len())
        .sum::<usize>();
    dark_dst.reset_dimensions(args.width as u32, args.height as u32);
    dark_dst.reserve_runs(dark_total_runs);
    dark_dst.rebuild_from_trusted_sorted_runs(
        args.width as u32,
        args.height as u32,
        bands[..band_count]
            .iter()
            .flat_map(|(_, runs, _)| runs.iter().copied()),
    );

    if let Some(bright_dst) = bright_dst {
        let bright_total_runs = bands[..band_count]
            .iter()
            .map(|(_, _, runs)| runs.len())
            .sum::<usize>();
        bright_dst.reset_dimensions(args.width as u32, args.height as u32);
        bright_dst.reserve_runs(bright_total_runs);
        bright_dst.rebuild_from_trusted_sorted_runs(
            args.width as u32,
            args.height as u32,
            bands[..band_count]
                .iter()
                .flat_map(|(_, _, runs)| runs.iter().copied()),
        );
    }
    Ok(())
}

#[cfg(feature = "rayon")]
fn apply_high_pass_runs_row_bands(
    args: &Args,
    src: &FrameLease,
    dst: &mut RunImage,
    bands: &mut [HighPassRunBand],
) -> Result<(), Box<dyn std::error::Error>> {
    apply_high_pass_runs_row_bands_with_polarity(
        args,
        src,
        dst,
        bands,
        ThresholdPolarity::BinaryInv,
    )
}

#[cfg(feature = "rayon")]
fn apply_high_pass_runs_to_row_bands(
    args: &Args,
    src: &FrameLease,
    bands: &mut [HighPassRunBand],
    polarity: ThresholdPolarity,
) -> Result<(), Box<dyn std::error::Error>> {
    let band_count = args.mask_row_bands.max(1).min(args.height).min(bands.len());
    if band_count <= 1 {
        return Err("--run-bands-direct requires more than one mask row band".into());
    }

    bands[..band_count]
        .par_iter_mut()
        .enumerate()
        .try_for_each(|(band_index, (threshold, runs))| {
            runs.clear();
            let (row_start, row_end) = mask_band_range(args, band_index, band_count);
            if row_start < row_end {
                runs.reserve(
                    args.width
                        .saturating_mul(row_end - row_start)
                        .saturating_div(32),
                );
                threshold
                    .apply_runs_range_with_polarity(src, runs, polarity, row_start, row_end)?;
            }
            Ok::<(), eidos_core::EidosError>(())
        })?;
    Ok(())
}

#[cfg(feature = "rayon")]
fn apply_high_pass_compact_runs_row_bands(
    args: &Args,
    src: &FrameLease,
    dst: &mut CompactRunImage,
    bands: &mut [CompactHighPassRunBand],
    polarity: ThresholdPolarity,
) -> Result<(), Box<dyn std::error::Error>> {
    let band_count = args.mask_row_bands.max(1).min(args.height).min(bands.len());
    if band_count <= 1 {
        if let Some((threshold, runs, _)) = bands.first_mut() {
            ensure_box_high_pass_mask_threshold_config(threshold, args);
            threshold.apply_compact_runs_range_with_polarity(
                src,
                runs,
                polarity,
                0,
                args.height,
            )?;
            dst.rebuild_from_compact_row_bands(
                args.width as u32,
                args.height as u32,
                std::iter::once((0, &*runs)),
            )?;
            return Ok(());
        }
    }

    bands[..band_count]
        .par_iter_mut()
        .enumerate()
        .try_for_each(|(band_index, (threshold, runs, row_start))| {
            let (start, end) = mask_band_range(args, band_index, band_count);
            *row_start = start;
            ensure_box_high_pass_mask_threshold_config(threshold, args);
            threshold.apply_compact_runs_range_with_polarity(src, runs, polarity, start, end)?;
            Ok::<(), eidos_core::EidosError>(())
        })?;
    let _total_runs = compact_high_pass_run_count(bands, band_count);
    dst.rebuild_from_compact_row_bands(
        args.width as u32,
        args.height as u32,
        bands[..band_count]
            .iter()
            .map(|(_, runs, row_start)| (*row_start, runs)),
    )?;
    Ok(())
}

#[cfg(feature = "rayon")]
fn apply_high_pass_compact_runs_to_row_bands(
    args: &Args,
    src: &FrameLease,
    bands: &mut [CompactHighPassRunBand],
    polarity: ThresholdPolarity,
) -> Result<(), Box<dyn std::error::Error>> {
    let band_count = args.mask_row_bands.max(1).min(args.height).min(bands.len());
    if band_count <= 1 {
        if let Some((threshold, runs, row_start)) = bands.first_mut() {
            *row_start = 0;
            ensure_box_high_pass_mask_threshold_config(threshold, args);
            threshold.apply_compact_runs_range_with_polarity(
                src,
                runs,
                polarity,
                0,
                args.height,
            )?;
            return Ok(());
        }
    }

    if band_count == 2 {
        let (left, right) = bands.split_at_mut(1);
        let process_band = |band_index: usize,
                            (threshold, runs, row_start): &mut CompactHighPassRunBand|
         -> Result<(), eidos_core::EidosError> {
            let (start, end) = mask_band_range(args, band_index, band_count);
            *row_start = start;
            ensure_box_high_pass_mask_threshold_config(threshold, args);
            threshold.apply_compact_runs_range_with_polarity(src, runs, polarity, start, end)
        };
        let (left_result, right_result) = rayon::join(
            || process_band(0, &mut left[0]),
            || process_band(1, &mut right[0]),
        );
        left_result?;
        right_result?;
        return Ok(());
    }

    if args.rayon_threads == Some(2) && band_count == 4 {
        let (band0, rest) = bands.split_at_mut(1);
        let (band1, rest) = rest.split_at_mut(1);
        let (band2, band3) = rest.split_at_mut(1);
        let process_band = |band_index: usize,
                            (threshold, runs, row_start): &mut CompactHighPassRunBand|
         -> Result<(), eidos_core::EidosError> {
            let (start, end) = mask_band_range(args, band_index, band_count);
            *row_start = start;
            ensure_box_high_pass_mask_threshold_config(threshold, args);
            threshold.apply_compact_runs_range_with_polarity(src, runs, polarity, start, end)
        };
        let (left_result, right_result) = rayon::join(
            || {
                process_band(0, &mut band0[0])?;
                process_band(3, &mut band3[0])
            },
            || {
                process_band(1, &mut band1[0])?;
                process_band(2, &mut band2[0])
            },
        );
        left_result?;
        right_result?;
        return Ok(());
    }

    if args.rayon_threads == Some(2) && band_count > 2 {
        let split = band_count / 2;
        let (left, right) = bands.split_at_mut(split);
        let process_range = |base_index: usize,
                             bands: &mut [CompactHighPassRunBand]|
         -> Result<(), eidos_core::EidosError> {
            for (offset, (threshold, runs, row_start)) in bands.iter_mut().enumerate() {
                let band_index = base_index + offset;
                let (start, end) = mask_band_range(args, band_index, band_count);
                *row_start = start;
                ensure_box_high_pass_mask_threshold_config(threshold, args);
                threshold
                    .apply_compact_runs_range_with_polarity(src, runs, polarity, start, end)?;
            }
            Ok(())
        };
        let (left_result, right_result) =
            rayon::join(|| process_range(0, left), || process_range(split, right));
        left_result?;
        right_result?;
        return Ok(());
    }

    bands[..band_count]
        .par_iter_mut()
        .enumerate()
        .try_for_each(|(band_index, (threshold, runs, row_start))| {
            let (start, end) = mask_band_range(args, band_index, band_count);
            *row_start = start;
            ensure_box_high_pass_mask_threshold_config(threshold, args);
            threshold.apply_compact_runs_range_with_polarity(src, runs, polarity, start, end)?;
            Ok::<(), eidos_core::EidosError>(())
        })?;
    Ok(())
}

#[cfg(feature = "rayon")]
fn apply_high_pass_compact_runs_to_row_bands_timed(
    args: &Args,
    src: &FrameLease,
    bands: &mut [CompactHighPassRunBand],
    polarity: ThresholdPolarity,
    band_ns: &mut [u128],
) -> Result<(), Box<dyn std::error::Error>> {
    band_ns.fill(0);
    let band_count = args
        .mask_row_bands
        .max(1)
        .min(args.height)
        .min(bands.len())
        .min(band_ns.len());
    if band_count <= 1 {
        if let Some((threshold, runs, row_start)) = bands.first_mut() {
            *row_start = 0;
            let start = Instant::now();
            ensure_box_high_pass_mask_threshold_config(threshold, args);
            threshold.apply_compact_runs_range_with_polarity(
                src,
                runs,
                polarity,
                0,
                args.height,
            )?;
            if let Some(ns) = band_ns.first_mut() {
                *ns = start.elapsed().as_nanos();
            }
            return Ok(());
        }
    }

    if band_count == 2 {
        let (left, right) = bands.split_at_mut(1);
        let (left_ns, right_ns) = band_ns.split_at_mut(1);
        let process_band = |band_index: usize,
                            (threshold, runs, row_start): &mut CompactHighPassRunBand,
                            ns: &mut u128|
         -> Result<(), eidos_core::EidosError> {
            let (start_row, end_row) = mask_band_range(args, band_index, band_count);
            *row_start = start_row;
            let start = Instant::now();
            ensure_box_high_pass_mask_threshold_config(threshold, args);
            let result = threshold
                .apply_compact_runs_range_with_polarity(src, runs, polarity, start_row, end_row);
            *ns = start.elapsed().as_nanos();
            result
        };
        let (left_result, right_result) = rayon::join(
            || process_band(0, &mut left[0], &mut left_ns[0]),
            || process_band(1, &mut right[0], &mut right_ns[0]),
        );
        left_result?;
        right_result?;
        return Ok(());
    }

    if args.rayon_threads == Some(2) && band_count == 4 {
        let (band0, rest) = bands.split_at_mut(1);
        let (band1, rest) = rest.split_at_mut(1);
        let (band2, band3) = rest.split_at_mut(1);
        let (ns0, rest_ns) = band_ns.split_at_mut(1);
        let (ns1, rest_ns) = rest_ns.split_at_mut(1);
        let (ns2, ns3) = rest_ns.split_at_mut(1);
        let process_band = |band_index: usize,
                            (threshold, runs, row_start): &mut CompactHighPassRunBand,
                            ns: &mut u128|
         -> Result<(), eidos_core::EidosError> {
            let (start_row, end_row) = mask_band_range(args, band_index, band_count);
            *row_start = start_row;
            let start = Instant::now();
            ensure_box_high_pass_mask_threshold_config(threshold, args);
            let result = threshold
                .apply_compact_runs_range_with_polarity(src, runs, polarity, start_row, end_row);
            *ns = start.elapsed().as_nanos();
            result
        };
        let (left_result, right_result) = rayon::join(
            || {
                process_band(0, &mut band0[0], &mut ns0[0])?;
                process_band(3, &mut band3[0], &mut ns3[0])
            },
            || {
                process_band(1, &mut band1[0], &mut ns1[0])?;
                process_band(2, &mut band2[0], &mut ns2[0])
            },
        );
        left_result?;
        right_result?;
        return Ok(());
    }

    if args.rayon_threads == Some(2) && band_count > 2 {
        let split = band_count / 2;
        let (left, right) = bands.split_at_mut(split);
        let (left_ns, right_ns) = band_ns.split_at_mut(split);
        let process_range = |base_index: usize,
                             bands: &mut [CompactHighPassRunBand],
                             band_ns: &mut [u128]|
         -> Result<(), eidos_core::EidosError> {
            for (offset, ((threshold, runs, row_start), ns)) in
                bands.iter_mut().zip(band_ns.iter_mut()).enumerate()
            {
                let band_index = base_index + offset;
                let (start_row, end_row) = mask_band_range(args, band_index, band_count);
                *row_start = start_row;
                let start = Instant::now();
                ensure_box_high_pass_mask_threshold_config(threshold, args);
                threshold.apply_compact_runs_range_with_polarity(
                    src, runs, polarity, start_row, end_row,
                )?;
                *ns = start.elapsed().as_nanos();
            }
            Ok(())
        };
        let (left_result, right_result) = rayon::join(
            || process_range(0, left, left_ns),
            || process_range(split, right, right_ns),
        );
        left_result?;
        right_result?;
        return Ok(());
    }

    bands[..band_count]
        .par_iter_mut()
        .zip(band_ns[..band_count].par_iter_mut())
        .enumerate()
        .try_for_each(|(band_index, ((threshold, runs, row_start), ns))| {
            let (start_row, end_row) = mask_band_range(args, band_index, band_count);
            *row_start = start_row;
            let start = Instant::now();
            ensure_box_high_pass_mask_threshold_config(threshold, args);
            let result = threshold
                .apply_compact_runs_range_with_polarity(src, runs, polarity, start_row, end_row);
            *ns = start.elapsed().as_nanos();
            result
        })?;
    Ok(())
}

#[cfg(feature = "rayon")]
fn apply_high_pass_compact_runs_to_row_bands_with_mask(
    args: &Args,
    src: &FrameLease,
    bands: &mut [CompactHighPassRunBand],
    mask_bands: &mut [Vec<u8>],
    polarity: ThresholdPolarity,
) -> Result<(), Box<dyn std::error::Error>> {
    let band_count = args
        .mask_row_bands
        .max(1)
        .min(args.height)
        .min(bands.len())
        .min(mask_bands.len());
    if band_count <= 1 {
        if let (Some((threshold, runs, row_start)), Some(mask_band)) =
            (bands.first_mut(), mask_bands.first_mut())
        {
            *row_start = 0;
            ensure_box_high_pass_mask_threshold_config(threshold, args);
            threshold.apply_compact_runs_mask_range_with_polarity(
                src,
                runs,
                mask_band,
                polarity,
                0,
                args.height,
            )?;
            return Ok(());
        }
    }

    bands[..band_count]
        .par_iter_mut()
        .zip(mask_bands[..band_count].par_iter_mut())
        .enumerate()
        .try_for_each(|(band_index, ((threshold, runs, row_start), mask_band))| {
            let (start, end) = mask_band_range(args, band_index, band_count);
            *row_start = start;
            ensure_box_high_pass_mask_threshold_config(threshold, args);
            threshold.apply_compact_runs_mask_range_with_polarity(
                src, runs, mask_band, polarity, start, end,
            )?;
            Ok::<(), eidos_core::EidosError>(())
        })?;
    Ok(())
}

#[cfg(feature = "rayon")]
fn apply_high_pass_bitmask_row_bands(
    args: &Args,
    src: &FrameLease,
    dst: &mut BitMaskImage,
    bands: &mut [BitmaskHighPassBand],
    polarity: ThresholdPolarity,
) -> Result<(), Box<dyn std::error::Error>> {
    let band_count = args.mask_row_bands.max(1).min(args.height).min(bands.len());
    if band_count <= 1 {
        if let Some((threshold, band, row_start)) = bands.first_mut() {
            *row_start = 0;
            ensure_box_high_pass_mask_threshold_config(threshold, args);
            threshold.apply_bitmask_range_with_polarity(src, band, polarity, 0, args.height)?;
            dst.rebuild_from_bitmask_row_bands(
                args.width as u32,
                args.height as u32,
                std::iter::once((0, &*band)),
            )?;
        }
        return Ok(());
    }

    bands[..band_count]
        .par_iter_mut()
        .enumerate()
        .try_for_each(|(band_index, (threshold, band, row_start))| {
            let (start, end) = mask_band_range(args, band_index, band_count);
            *row_start = start;
            ensure_box_high_pass_mask_threshold_config(threshold, args);
            threshold.apply_bitmask_range_with_polarity(src, band, polarity, start, end)?;
            Ok::<(), eidos_core::EidosError>(())
        })?;
    dst.rebuild_from_bitmask_row_bands(
        args.width as u32,
        args.height as u32,
        bands[..band_count]
            .iter()
            .map(|(_, band, row_start)| (*row_start, band)),
    )?;
    Ok(())
}

#[cfg(feature = "rayon")]
fn apply_high_pass_runs_row_bands_with_polarity(
    args: &Args,
    src: &FrameLease,
    dst: &mut RunImage,
    bands: &mut [HighPassRunBand],
    polarity: ThresholdPolarity,
) -> Result<(), Box<dyn std::error::Error>> {
    let band_count = args.mask_row_bands.max(1).min(args.height).min(bands.len());
    if band_count <= 1 {
        if let Some((threshold, _)) = bands.first_mut() {
            threshold.apply_runs_with_polarity(src, dst, polarity)?;
            return Ok(());
        }
    }

    bands[..band_count]
        .par_iter_mut()
        .enumerate()
        .try_for_each(|(band_index, (threshold, runs))| {
            runs.clear();
            let (row_start, row_end) = mask_band_range(args, band_index, band_count);
            if row_start < row_end {
                runs.reserve(
                    args.width
                        .saturating_mul(row_end - row_start)
                        .saturating_div(32),
                );
                threshold
                    .apply_runs_range_with_polarity(src, runs, polarity, row_start, row_end)?;
            }
            Ok::<(), eidos_core::EidosError>(())
        })?;

    let total_runs = bands[..band_count]
        .iter()
        .map(|(_, runs)| runs.len())
        .sum::<usize>();
    dst.reset_dimensions(args.width as u32, args.height as u32);
    dst.reserve_runs(total_runs);
    dst.rebuild_from_trusted_sorted_runs(
        args.width as u32,
        args.height as u32,
        bands[..band_count]
            .iter()
            .flat_map(|(_, runs)| runs.iter().copied()),
    );
    Ok(())
}

#[cfg(not(feature = "rayon"))]
fn apply_high_pass_dark_bright_runs_row_bands(
    _args: &Args,
    _src: &FrameLease,
    _dark_dst: &mut RunImage,
    _bright_dst: Option<&mut RunImage>,
    _bands: &mut [DualHighPassRunBand],
) -> Result<(), Box<dyn std::error::Error>> {
    Err("--bright-roi-single-pass requires the rayon feature".into())
}

#[cfg(not(feature = "rayon"))]
fn apply_high_pass_runs_row_bands(
    args: &Args,
    src: &FrameLease,
    dst: &mut RunImage,
    bands: &mut [HighPassRunBand],
) -> Result<(), Box<dyn std::error::Error>> {
    apply_high_pass_runs_row_bands_with_polarity(
        args,
        src,
        dst,
        bands,
        ThresholdPolarity::BinaryInv,
    )
}

#[cfg(not(feature = "rayon"))]
fn apply_high_pass_runs_to_row_bands(
    _args: &Args,
    _src: &FrameLease,
    _bands: &mut [HighPassRunBand],
    _polarity: ThresholdPolarity,
) -> Result<(), Box<dyn std::error::Error>> {
    Err("--run-bands-direct requires the rayon feature".into())
}

#[cfg(not(feature = "rayon"))]
fn apply_high_pass_runs_row_bands_with_polarity(
    _args: &Args,
    _src: &FrameLease,
    _dst: &mut RunImage,
    _bands: &mut [HighPassRunBand],
    _polarity: ThresholdPolarity,
) -> Result<(), Box<dyn std::error::Error>> {
    Err("--mask-row-bands for box-high-pass runs requires the rayon feature".into())
}

#[derive(Clone, Copy)]
struct Args {
    width: usize,
    height: usize,
    dictionary: ArucoDictionaryKind,
    luma_preprocess: LumaPreprocess,
    max_frames: Option<usize>,
    roi_ccl: RoiCcl,
    compare_full: bool,
    compare_block2x2: bool,
    compare_block_decision_tree: bool,
    compare_bbox_decode: bool,
    component_bbox_quads: bool,
    component_bbox_predecode_skip_rois: bool,
    component_bbox_predecode_gate_only: bool,
    component_bbox_predecode_rescue_only: bool,
    component_bbox_predecode_skip_min_area: u32,
    run_boundary_predecode_skip_rois: bool,
    run_boundary_postdecode_rescue_rois: bool,
    run_boundary_postdecode_rescue_min_rois_after_two_detections: usize,
    disable_weak_rescue: bool,
    weak_rescue_component_boundary_quads: bool,
    weak_rescue_component_boundary_extrema: bool,
    weak_rescue_component_boundary_line_fit: bool,
    weak_rescue_component_boundary_merge_detections: bool,
    weak_rescue_component_boundary_skip_full_min_detections: usize,
    weak_rescue_component_bbox_quads: bool,
    weak_rescue_component_bbox_skip_full_min_detections: usize,
    weak_rescue_component_project_quads: bool,
    weak_rescue_component_project_trace_rois: bool,
    weak_rescue_component_project_multi: bool,
    weak_rescue_component_project_x100: u32,
    weak_rescue_component_project_skip_full_min_detections: usize,
    weak_rescue_component_perimeter_quads: bool,
    weak_rescue_component_perimeter_multi: bool,
    weak_rescue_component_perimeter_skip_full_min_detections: usize,
    weak_rescue_component_pca_quads: bool,
    weak_rescue_component_pca_multi: bool,
    weak_rescue_component_pca_skip_full_min_detections: usize,
    weak_rescue_component_grid_quads: bool,
    weak_rescue_component_grid_multi: bool,
    weak_rescue_component_grid_skip_full_min_detections: usize,
    weak_rescue_component_lattice_quads: bool,
    weak_rescue_component_lattice_multi: bool,
    weak_rescue_component_lattice_preset: u32,
    weak_rescue_component_lattice_skip_full_min_detections: usize,
    weak_rescue_component_neighbor_project_quads: bool,
    weak_rescue_component_neighbor_project_multi: bool,
    weak_rescue_component_neighbor_project_x100: u32,
    weak_rescue_component_neighbor_project_skip_full_min_detections: usize,
    weak_rescue_detection_lattice_quads: bool,
    weak_rescue_detection_lattice_iterations: usize,
    weak_rescue_detection_lattice_max_quads: usize,
    weak_rescue_disable_tile_proposal: bool,
    weak_rescue_force_tile_proposal: bool,
    weak_rescue_sparse_tile_default_proposal: bool,
    weak_rescue_low_evidence_default_proposal: bool,
    weak_rescue_missing_tile_proposal: bool,
    weak_rescue_sparse_tile_merge_gap: Option<u32>,
    weak_rescue_low_evidence_merge_gap: Option<u32>,
    weak_rescue_mask_radius: Option<usize>,
    weak_rescue_mask_offset: Option<i16>,
    weak_rescue_quad_proposal_mode: Option<QuadProposalMode>,
    weak_rescue_disable_merge: bool,
    weak_rescue_merge_gap: Option<u32>,
    weak_rescue_edge_tile_proposal: bool,
    weak_rescue_max_component_roi_area_percent: u32,
    weak_rescue_hole_quads: bool,
    weak_rescue_hole_project_x100: u32,
    weak_rescue_hole_project_multi: bool,
    weak_rescue_hole_extrema_quads: bool,
    weak_rescue_inverse_contour_quads: bool,
    weak_rescue_hole_min_side: u32,
    weak_rescue_hole_min_area: u32,
    weak_rescue_hole_max_area: u32,
    weak_rescue_hole_min_extent_percent: u32,
    weak_rescue_hole_max_extent_percent: u32,
    weak_rescue_hole_max_aspect_x100: u32,
    weak_rescue_hole_skip_full_min_detections: usize,
    weak_rescue_hole_source_normal: bool,
    weak_rescue_hole_rois: bool,
    weak_rescue_hole_cluster_quads: bool,
    weak_rescue_hole_cluster_gap: u32,
    weak_rescue_hole_cluster_max_area: usize,
    weak_rescue_split_full_roi: bool,
    weak_rescue_split_full_roi_overlap: u32,
    weak_rescue_split_full_roi_tile_width: u32,
    weak_rescue_split_full_roi_tile_height: u32,
    weak_rescue_split_full_roi_min_area: usize,
    weak_rescue_skip_sparse_full_when_roi_only_unchanged: bool,
    weak_rescue_trim_frame_rois: bool,
    weak_rescue_trim_edge_rois: bool,
    weak_rescue_trim_row_density_x1000: u32,
    weak_rescue_trim_col_density_x1000: u32,
    weak_rescue_trim_row_edges: u32,
    weak_rescue_trim_col_edges: u32,
    weak_rescue_trim_pad: u32,
    component_bbox_fallback_quads: bool,
    component_bbox_fallback_rescue_only: bool,
    min_width: u32,
    min_height: u32,
    max_width: Option<u32>,
    max_height: Option<u32>,
    min_area: u32,
    max_area: u32,
    min_extent_percent: u32,
    rescue_min_extent_percent: Option<u32>,
    rescue_min_side: u32,
    rescue_min_area: u32,
    max_extent_percent: u32,
    min_aspect_x100: u32,
    max_aspect_x100: u32,
    max_rois: usize,
    disable_component_prefilter: bool,
    ccl_bands: usize,
    roi_pad: u32,
    roi_pad_max: u32,
    roi_pad_divisor: u32,
    rescue_roi_pad: Option<u32>,
    rescue_roi_pad_max: Option<u32>,
    rescue_roi_pad_divisor: Option<u32>,
    final_roi_pad: u32,
    final_roi_pad_max: u32,
    final_roi_pad_divisor: u32,
    fragment_roi_gap: u32,
    fragment_roi_min_side: u32,
    fragment_roi_min_area: u32,
    fragment_roi_min_extent_percent: u32,
    fragment_roi_max_extent_percent: u32,
    fragment_roi_min_fragments: u32,
    fragment_roi_cluster_min_side: u32,
    fragment_roi_cluster_min_area: u32,
    fragment_roi_cluster_max_aspect_x100: u32,
    fragment_roi_project_x100: u32,
    fragment_roi_project_min_area: u32,
    fragment_roi_project_min_side: u32,
    fragment_quad_project_x100: u32,
    fragment_quad_project_min_area: u32,
    fragment_quad_project_min_side: u32,
    bright_roi: bool,
    bright_roi_single_pass: bool,
    bright_roi_offset: i16,
    bright_roi_fixed_threshold: Option<u8>,
    bright_roi_min_side: u32,
    bright_roi_min_area: u32,
    bright_roi_max_area: u32,
    bright_roi_min_extent_percent: u32,
    bright_roi_max_extent_percent: u32,
    bright_roi_max_aspect_x100: u32,
    bright_roi_pad: u32,
    bright_roi_max_overlap_area_ratio_x100: u32,
    bright_roi_deferred: bool,
    bright_roi_trigger_max_detections: Option<usize>,
    bright_roi_trigger_min_prefiltered: Option<usize>,
    merge_gap: u32,
    roi_merge_max_bloat_x100: u32,
    large_roi_split_area: u32,
    large_roi_split_tile: u32,
    large_roi_split_pad: u32,
    large_roi_split_no_merge: bool,
    mask_row_bands: usize,
    mask_split_y: Option<usize>,
    mask_radius: usize,
    mask_offset: i16,
    fixed_threshold: u8,
    roi_mask_radius: Option<usize>,
    roi_mask_offset: Option<i16>,
    roi_mask_mode: RoiMaskMode,
    roi_fill: RoiFill,
    roi_fill_min_area: usize,
    roi_fill_max_area: usize,
    mask_cleanup: MaskCleanup,
    cleanup_max_area: u32,
    mask_mode: MaskMode,
    binary_path: BinaryPath,
    run_bands_direct: bool,
    ccl_parallel_bands: bool,
    ccl_row_merge_gap: u16,
    ccl_min_run_width: u16,
    ccl_run_dilate_x: u16,
    ccl_prune_isolated_run_width: u16,
    ccl_prune_isolated_run_gap: u16,
    ccl_tile_preclip: bool,
    ccl_tile_width: usize,
    ccl_tile_height: usize,
    ccl_tile_pad: u32,
    tile_roi_proposal: bool,
    tile_roi_width: usize,
    tile_roi_height: usize,
    tile_roi_pad: u32,
    tile_roi_min_pixels: usize,
    tile_roi_min_rows: usize,
    tile_roi_max_density_percent: u32,
    tile_roi_connect4: bool,
    tile_roi_split_area: usize,
    tile_roi_split_width: usize,
    tile_roi_split_height: usize,
    aux_tile_roi: bool,
    aux_tile_missing_only: bool,
    aux_tile_mask_radius: Option<usize>,
    aux_tile_mask_offset: Option<i16>,
    aux_tile_trace_aux_mask: bool,
    aux_merge_runs: bool,
    aux_merge_run_gap: u16,
    direct_hole_quads: bool,
    direct_hole_cluster_rois: bool,
    horizontal_edge_rois: bool,
    horizontal_edge_min_run: u32,
    horizontal_edge_max_run: u32,
    horizontal_edge_pad: u32,
    horizontal_edge_x_slop: u32,
    horizontal_edge_max_rois: usize,
    luma_tile_rois: bool,
    luma_tile_width: usize,
    luma_tile_height: usize,
    luma_tile_local_radius: usize,
    luma_tile_dark_delta: u16,
    luma_tile_min_contrast: u16,
    luma_tile_dilate: usize,
    luma_tile_min_tiles: usize,
    luma_tile_min_side: u32,
    luma_tile_pad: u32,
    luma_tile_max_rois: usize,
    tile_roi_rescue: bool,
    tile_roi_rescue_min_rois: usize,
    tile_roi_rescue_min_rois_min_area: usize,
    tile_roi_rescue_max_rois: usize,
    tile_roi_rescue_max_normal_roi_area: usize,
    tile_roi_rescue_band_min_rois: usize,
    tile_roi_rescue_band_max_rois: usize,
    tile_roi_rescue_band_min_area: usize,
    tile_roi_rescue_band_max_area: usize,
    tile_roi_rescue_band_max_single_roi_area: usize,
    tile_roi_rescue_alt_band_min_rois: usize,
    tile_roi_rescue_alt_band_max_rois: usize,
    tile_roi_rescue_alt_band_min_area: usize,
    tile_roi_rescue_alt_band_max_area: usize,
    tile_roi_rescue_alt_band_max_single_roi_area: usize,
    tile_roi_rescue_mask_radius: Option<usize>,
    tile_roi_rescue_mask_offset: Option<i16>,
    roi_contour_algorithm: eidos_contour::ContourTraceAlgorithm,
    roi_contour_hierarchy: bool,
    quad_dp_fraction_x1000: u32,
    quad_dp_min_x100: u32,
    quad_hull_max_roi_area: u32,
    quad_hull_min_points: usize,
    quad_hull_skip_if_dp_quads_ge: usize,
    quad_single_trace_plus_hull: bool,
    quad_preserve_contour_points: bool,
    quad_proposal_mode: QuadProposalMode,
    fallback_extrema_min_roi_area: usize,
    roi_report_mode: RoiReportMode,
    roi_timing_diagnostics: bool,
    roi_quads_parallel: bool,
    roi_quads_local_mask: bool,
    roi_quad_workers: usize,
    roi_quads_parallel_min_count: usize,
    roi_quads_parallel_min_area: usize,
    decode_threshold: u8,
    decode_sample_mode: BitGridSampleMode,
    decode_corrections: Option<u8>,
    decode_border_bits: u8,
    decode_quad_expand_x1000: u32,
    detection_dedup_center_px: f32,
    detection_dedup_area_ratio_x100: u32,
    detection_dedup_corner_px: f32,
    detection_dedup_prefer_first: bool,
    detection_dedup_quality: bool,
    detection_min_id: Option<u32>,
    detection_max_id: Option<u32>,
    detection_edge_margin_px: i32,
    detection_corners_top_left: bool,
    detection_refine_edges: bool,
    detection_refine_outermost: bool,
    detection_refine_closest_strong: bool,
    detection_refine_side_offset: bool,
    detection_refine_corners_local: bool,
    detection_refine_search_px: i32,
    detection_refine_grid: bool,
    detection_refine_border: bool,
    predecode_refine_edges: bool,
    detection_refine_border_mean_min: u8,
    detection_refine_border_max_scale_x100: u32,
    detection_max_hamming: Option<u8>,
    detection_max_border_mean: Option<u8>,
    detection_min_grid_score_x100: Option<i32>,
    detection_output_expand_x1000: u32,
    require_production_comparable: bool,
    rayon_threads: Option<usize>,
    total_only: bool,
    total_stage_timing: bool,
    total_deep_stage_timing: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MaskCleanup {
    None,
    Open3x3,
    SparsePrune,
    Majority3x3,
    RemoveSmallNoise,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LumaPreprocess {
    None,
    Equalize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RoiMaskMode {
    Selected,
    RoiThreshold,
    FrameRoiThreshold,
    RoiMinMaxDark,
    RoiOtsuDark,
    FullWeakRuns,
    RetryFrameWeakIfNoQuad,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct FrameCounts {
    frame: usize,
    components: usize,
    prefiltered: usize,
    pre_merge_rois: usize,
    pre_merge_roi_area: usize,
    pre_merge_max_roi_area: usize,
    merged_rois: usize,
    merged_roi_area: usize,
    merged_max_roi_area: usize,
    merged_top_roi_areas: [usize; TOP_ROI_AREA_COUNT],
    roi_quads: usize,
    roi_detections: usize,
}

#[derive(Default)]
struct CountComparison {
    baseline_path: PathBuf,
    baseline_frames: usize,
    compared_frames: usize,
    mismatches: Vec<CountMismatch>,
}

struct CountMismatch {
    frame: usize,
    field: &'static str,
    baseline: usize,
    current: usize,
}

#[derive(Clone, Copy, Default)]
struct RoiTimingRecord {
    area: usize,
    elapsed_us: u128,
    quads: usize,
    contour_background_us: u128,
    contour_background_clear_us: u128,
    contour_background_scan_us: u128,
    contour_label_setup_us: u128,
    contour_raster_follow_us: u128,
    contour_filter_us: u128,
    empty_rows: usize,
    non_empty_rows: usize,
    foreground_pixels: usize,
    foreground_runs: usize,
    boundary_edges: usize,
}

#[derive(Clone, Copy)]
struct RoiAreaBand {
    name: &'static str,
    max_area: usize,
}

#[derive(Clone, Copy, Default)]
struct RoiAreaBandTotals {
    rois: usize,
    area: usize,
    quads: usize,
    zero_quad_rois: usize,
    zero_quad_elapsed_us: u128,
    zero_quad_background_us: u128,
    zero_quad_background_clear_us: u128,
    zero_quad_background_scan_us: u128,
    zero_quad_label_setup_us: u128,
    zero_quad_raster_follow_us: u128,
    zero_quad_filter_us: u128,
    nonzero_quad_rois: usize,
    nonzero_quad_elapsed_us: u128,
    empty_rows: usize,
    non_empty_rows: usize,
    foreground_pixels: usize,
    foreground_runs: usize,
    boundary_edges: usize,
    elapsed_us: u128,
}

#[derive(Clone, Copy, Default)]
struct RoiQuadCorrelationStats {
    samples: usize,
    sum_quads: f64,
    sum_quads_sq: f64,
    area: CorrelationAccumulator,
    foreground_runs: CorrelationAccumulator,
    boundary_edges: CorrelationAccumulator,
    elapsed_us: CorrelationAccumulator,
}

#[derive(Clone, Copy, Default)]
struct CorrelationAccumulator {
    sum_x: f64,
    sum_x_sq: f64,
    sum_x_quads: f64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RoiCcl {
    RunLength,
    RunLengthBanded,
    Block2x2,
    BlockDecisionTree,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MaskMode {
    AdaptiveMean,
    BoxLocalHighPass,
    FixedDark,
    GradientEdge,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BinaryPath {
    Mask,
    Runs,
    CompactRuns,
    BitMask,
    MaskCompactRuns,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RoiReportMode {
    FastNoReport,
    Reported,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RoiFill {
    None,
    Close3x3,
    Close5x5,
    OpenClose3x3,
    DespeckleClose3x3,
}

#[derive(Default)]
struct RoiMorphScratch {
    src: Vec<u8>,
    tmp: Vec<u8>,
    out: Vec<u8>,
    hull: ConvexHullScratch,
    hull_points: Vec<PointI>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum QuadProposalMode {
    DouglasPeucker,
    MinAreaRect,
    SideLineFit,
    RunBoundaryHullDp,
    RunBoundaryExtrema,
    RoiBox,
    DouglasPeuckerSelectiveRunBoundaryExtrema,
    DouglasPeuckerPlusMinAreaRect,
    DouglasPeuckerPlusSideLineFit,
    DouglasPeuckerPlusHull,
    DouglasPeuckerPlusRunBoundaryHullDp,
    DouglasPeuckerPlusRunBoundaryExtrema,
    DouglasPeuckerPlusSideLineFitPlusMinAreaRect,
    DouglasPeuckerFallbackMinAreaRect,
    DouglasPeuckerFallbackSideLineFit,
    DouglasPeuckerFallbackHull,
    DouglasPeuckerFallbackCloseHull,
    DouglasPeuckerFallbackRunBoundaryHullDp,
    DouglasPeuckerFallbackRunBoundaryExtrema,
}

impl Args {
    fn roi_contour_external_only(self) -> bool {
        !self.roi_contour_hierarchy
    }

    fn effective_roi_mask_mode(self) -> RoiMaskMode {
        match self.roi_mask_mode {
            RoiMaskMode::Selected
                if self.roi_mask_offset.is_some() || self.roi_mask_radius.is_some() =>
            {
                RoiMaskMode::RoiThreshold
            }
            mode => mode,
        }
    }

    fn effective_roi_mask_radius(self) -> usize {
        self.roi_mask_radius.unwrap_or(self.mask_radius)
    }

    fn tile_roi_rescue_args(self) -> Args {
        let mut args = self;
        args.roi_mask_radius = self.tile_roi_rescue_mask_radius.or(self.roi_mask_radius);
        args.roi_mask_offset = self.tile_roi_rescue_mask_offset.or(self.roi_mask_offset);
        args.roi_quads_parallel = false;
        args
    }

    fn tile_roi_rescue_mask_args(self) -> Args {
        let mut args = self;
        if let Some(radius) = self.tile_roi_rescue_mask_radius {
            args.mask_radius = radius;
        }
        if let Some(offset) = self.tile_roi_rescue_mask_offset {
            args.mask_offset = offset;
        }
        args
    }
}

fn roi_area_sum(rois: &[FrameRoi]) -> usize {
    rois.iter()
        .copied()
        .map(roi_area)
        .fold(0usize, usize::saturating_add)
}

fn roi_max_area(rois: &[FrameRoi]) -> usize {
    rois.iter().copied().map(roi_area).max().unwrap_or(0)
}

fn rois_are_only_edge_fragments(args: Args, rois: &[FrameRoi]) -> bool {
    if rois.is_empty() {
        return false;
    }
    let margin = scaled_native_side_threshold(args, 24) as u32;
    let width = args.width as u32;
    let height = args.height as u32;
    rois.iter().copied().all(|roi| {
        roi.x <= margin
            || roi.y <= margin
            || roi.x.saturating_add(roi.width).saturating_add(margin) >= width
            || roi.y.saturating_add(roi.height).saturating_add(margin) >= height
    })
}

fn rois_span_rescue_sheet(args: Args, rois: &[FrameRoi]) -> bool {
    let Some(first) = rois.first().copied() else {
        return false;
    };
    let mut min_x = first.x;
    let mut min_y = first.y;
    let mut max_x = first.x.saturating_add(first.width);
    let mut max_y = first.y.saturating_add(first.height);
    for roi in rois.iter().copied().skip(1) {
        min_x = min_x.min(roi.x);
        min_y = min_y.min(roi.y);
        max_x = max_x.max(roi.x.saturating_add(roi.width));
        max_y = max_y.max(roi.y.saturating_add(roi.height));
    }
    let span_w = max_x.saturating_sub(min_x) as usize;
    let span_h = max_y.saturating_sub(min_y) as usize;
    span_w >= scaled_native_side_threshold(args, 240)
        && span_h >= scaled_native_side_threshold(args, 160)
}

fn rois_span_frame_fraction(
    args: Args,
    rois: &[FrameRoi],
    min_width_x100: usize,
    min_height_x100: usize,
) -> bool {
    let Some(first) = rois.first().copied() else {
        return false;
    };
    let mut min_x = first.x;
    let mut min_y = first.y;
    let mut max_x = first.x.saturating_add(first.width);
    let mut max_y = first.y.saturating_add(first.height);
    for roi in rois.iter().copied().skip(1) {
        min_x = min_x.min(roi.x);
        min_y = min_y.min(roi.y);
        max_x = max_x.max(roi.x.saturating_add(roi.width));
        max_y = max_y.max(roi.y.saturating_add(roi.height));
    }
    let span_w = max_x.saturating_sub(min_x) as usize;
    let span_h = max_y.saturating_sub(min_y) as usize;
    span_w.saturating_mul(100) >= args.width.saturating_mul(min_width_x100)
        && span_h.saturating_mul(100) >= args.height.saturating_mul(min_height_x100)
}

fn tile_roi_rescue_should_trigger(args: Args, normal_rois: &[FrameRoi]) -> bool {
    if !args.tile_roi_rescue || args.tile_roi_proposal {
        return false;
    }
    let roi_count = normal_rois.len();
    if roi_count == 0 {
        return false;
    }
    let area_sum = roi_area_sum(normal_rois);
    let only_edge_fragments = rois_are_only_edge_fragments(args, normal_rois);
    let spans_rescue_sheet = rois_span_rescue_sheet(args, normal_rois);
    let max_normal_roi_area =
        scaled_native_area_threshold(args, args.tile_roi_rescue_max_normal_roi_area);
    if !only_edge_fragments
        && spans_rescue_sheet
        && args.tile_roi_rescue_max_rois > 0
        && roi_count <= args.tile_roi_rescue_max_rois
    {
        if args.tile_roi_rescue_max_normal_roi_area == 0 || area_sum <= max_normal_roi_area {
            return true;
        }
    }
    if args.tile_roi_rescue_min_rois > 0 && roi_count >= args.tile_roi_rescue_min_rois {
        let min_rois_min_area =
            scaled_native_area_threshold(args, args.tile_roi_rescue_min_rois_min_area);
        if args.tile_roi_rescue_min_rois_min_area == 0 || area_sum >= min_rois_min_area {
            return true;
        }
    }
    if !only_edge_fragments
        && spans_rescue_sheet
        && args.tile_roi_rescue_band_min_rois > 0
        && args.tile_roi_rescue_band_max_rois > 0
        && roi_count >= args.tile_roi_rescue_band_min_rois
        && roi_count <= args.tile_roi_rescue_band_max_rois
        && area_sum >= scaled_native_area_threshold(args, args.tile_roi_rescue_band_min_area)
        && (args.tile_roi_rescue_band_max_area == 0
            || area_sum <= scaled_native_area_threshold(args, args.tile_roi_rescue_band_max_area))
    {
        return args.tile_roi_rescue_band_max_single_roi_area == 0
            || roi_max_area(normal_rois)
                <= scaled_native_area_threshold(
                    args,
                    args.tile_roi_rescue_band_max_single_roi_area,
                );
    }
    if !only_edge_fragments
        && spans_rescue_sheet
        && args.tile_roi_rescue_alt_band_min_rois > 0
        && args.tile_roi_rescue_alt_band_max_rois > 0
        && roi_count >= args.tile_roi_rescue_alt_band_min_rois
        && roi_count <= args.tile_roi_rescue_alt_band_max_rois
        && area_sum >= scaled_native_area_threshold(args, args.tile_roi_rescue_alt_band_min_area)
        && (args.tile_roi_rescue_alt_band_max_area == 0
            || area_sum
                <= scaled_native_area_threshold(args, args.tile_roi_rescue_alt_band_max_area))
    {
        return args.tile_roi_rescue_alt_band_max_single_roi_area == 0
            || roi_max_area(normal_rois)
                <= scaled_native_area_threshold(
                    args,
                    args.tile_roi_rescue_alt_band_max_single_roi_area,
                );
    }
    false
}

fn append_tile_roi_rescue_rois(
    args: Args,
    compact_high_pass_run_bands: &[CompactHighPassRunBand],
    tile_roi_scratch: &mut TileRoiScratch,
    normal_rois: &[FrameRoi],
    out: &mut Vec<FrameRoi>,
) {
    out.clear();
    propose_tile_roi_components_from_compact_run_bands(
        args,
        compact_high_pass_run_bands,
        tile_roi_scratch,
    );
    for component in tile_roi_scratch.components.items.iter().copied() {
        let roi = component_roi_unpadded(component, args);
        if normal_rois
            .iter()
            .copied()
            .any(|normal| roi_contains_with_slop(normal, roi, args.merge_gap))
        {
            continue;
        }
        out.push(roi);
    }
    merge_rois(out, args);
    dedupe_rois(out, args);
}

#[derive(Clone, Copy, Debug, Default)]
#[allow(dead_code)]
pub(crate) struct RealtimeComponentPrefilterTiming {
    pub total: Duration,
    pub mask_prep: Duration,
    pub ccl_roi_select: Duration,
    pub roi_quads: Duration,
    pub decode_post: Duration,
}

#[allow(dead_code)]
pub(crate) struct RealtimeComponentPrefilterOutput<'a> {
    pub rois: &'a [FrameRoi],
    pub quads: &'a ArucoQuads,
    pub detections: &'a ArucoDetections,
    pub timing: RealtimeComponentPrefilterTiming,
}

#[allow(dead_code)]
pub(crate) struct RealtimeComponentPrefilterDetector {
    args: Args,
    raw_frame: Vec<u8>,
    src: LumaFrame,
    mask: MaskFrame,
    run_image: RunImage,
    compact_run_image: CompactRunImage,
    bitmask_image: BitMaskImage,
    weak_compact_run_image: CompactRunImage,
    high_pass_run_bands: Vec<HighPassRunBand>,
    compact_high_pass_run_bands: Vec<CompactHighPassRunBand>,
    roi_quad_compact_high_pass_run_bands: Vec<CompactHighPassRunBand>,
    bitmask_high_pass_bands: Vec<BitmaskHighPassBand>,
    high_pass_threshold: BoxLocalHighPassThreshold,
    roi_high_pass_threshold: BoxLocalHighPassThreshold,
    run_length: ConnectedComponents,
    quad_finder: CandidateQuadFinder,
    min_rect_contours: ContourFinder,
    single_trace_contours: ContourFinder,
    single_trace_quad_extractor: ContourQuadExtractor,
    hull_dp_scratch: DouglasPeuckerQuadScratch,
    roi_morph_scratch: RoiMorphScratch,
    large_roi_tiles: Vec<FrameRoi>,
    decoder: QuadDetectionDecoder,
    roi_quads: ArucoQuads,
    detections: ArucoDetections,
    bbox_predecode_quads: ArucoQuads,
    bbox_predecode_detections: ArucoDetections,
    component_rois: Vec<FrameRoi>,
    scored_rois: Vec<(u64, FrameRoi)>,
    tile_rescue_rois: Vec<FrameRoi>,
    tile_rescue_scratch: TileRoiScratch,
    tile_rescue_compact_high_pass_run_bands: Vec<CompactHighPassRunBand>,
    tile_rescue_roi_high_pass_threshold: BoxLocalHighPassThreshold,
    output_rois: Vec<FrameRoi>,
    weak_rescue_run_length: ConnectedComponents,
    weak_rescue_hole_run_length: ConnectedComponents,
    weak_rescue_rois: Vec<FrameRoi>,
    weak_rescue_hole_rois: Vec<FrameRoi>,
    weak_rescue_boundary_points: Vec<PointI>,
    weak_rescue_quads: ArucoQuads,
    weak_rescue_detections: ArucoDetections,
    weak_rescue_hole_detections: ArucoDetections,
    weak_rescue_compact_high_pass_run_bands: Vec<CompactHighPassRunBand>,
    weak_rescue_roi_high_pass_threshold: BoxLocalHighPassThreshold,
    #[cfg(feature = "rayon")]
    roi_quad_parallel_workers: Vec<RoiQuadParallelWorker>,
}

impl RealtimeComponentPrefilterDetector {
    pub(crate) fn new(
        width: usize,
        height: usize,
        dictionary_kind: ArucoDictionaryKind,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let args = realtime_standard_args(width, height, dictionary_kind);
        let dictionary = dictionary(args.dictionary);
        let decoder = QuadDetectionDecoder::new_with_config(
            dictionary,
            QuadDetectionDecoderConfig {
                max_correction_bits: dictionary.max_correction_bits,
                sampler: BitGridSamplerConfig {
                    marker_size: dictionary.marker_size,
                    threshold: args.decode_threshold,
                    border_bits: args.decode_border_bits,
                    sample_mode: args.decode_sample_mode,
                },
            },
        );
        let quad_finder = CandidateQuadFinder::new_with_external_only(
            CandidateQuadFinderConfig {
                min_width: args.min_width,
                min_height: args.min_height,
                min_points: 4,
                contour_algorithm: args.roi_contour_algorithm,
                douglas_peucker_fraction_x1000: args.quad_dp_fraction_x1000,
                douglas_peucker_min_x100: args.quad_dp_min_x100,
                preserve_contour_points: args.quad_preserve_contour_points,
            },
            args.roi_contour_external_only(),
        );
        let min_rect_contours = ContourFinder::new(ContourFinderConfig {
            external_only: args.roi_contour_external_only(),
            algorithm: args.roi_contour_algorithm,
            approximation: ContourApproximationMode::None,
            output_filter: Some(ContourOutputFilterConfig {
                min_width: args.min_width,
                min_height: args.min_height,
                min_points: 4,
            }),
            ..ContourFinderConfig::default()
        });
        let single_trace_contours = ContourFinder::new(ContourFinderConfig {
            external_only: args.roi_contour_external_only(),
            algorithm: args.roi_contour_algorithm,
            approximation: contour_approximation_for_candidate_source(args),
            output_filter: Some(ContourOutputFilterConfig {
                min_width: args.min_width,
                min_height: args.min_height,
                min_points: 4,
            }),
            ..ContourFinderConfig::default()
        });
        let single_trace_quad_extractor = ContourQuadExtractor::new(ContourQuadExtractionConfig {
            min_width: args.min_width,
            min_height: args.min_height,
            min_points: 4,
            douglas_peucker: Some(DouglasPeuckerConfig {
                epsilon: 0.0,
                closed: true,
                epsilon_policy: DouglasPeuckerEpsilonPolicy::PerimeterFraction {
                    fraction: args.quad_dp_fraction_x1000 as f32 / 1000.0,
                    min: args.quad_dp_min_x100 as f32 / 100.0,
                },
            }),
        });
        #[cfg(feature = "rayon")]
        let roi_quad_parallel_workers =
            if args.roi_quads_parallel && roi_quads_parallel_supported(args) {
                new_roi_quad_parallel_workers(args)?
            } else {
                Vec::new()
            };
        let rescue_roi_args = args.tile_roi_rescue_args();
        let tile_rescue_mask_args = args.tile_roi_rescue_mask_args();
        let roi_quad_mask_args = roi_quad_compact_run_args(args);
        let weak_rescue_args = realtime_default_weak_rescue_args(args);

        Ok(Self {
            args,
            raw_frame: vec![0; width.saturating_mul(height)],
            src: luma_frame(width, height)?,
            mask: mask_frame(width, height)?,
            run_image: RunImage::new(width as u32, height as u32),
            compact_run_image: CompactRunImage::new(width as u32, height as u32),
            bitmask_image: BitMaskImage::new(width as u32, height as u32),
            weak_compact_run_image: CompactRunImage::new(width as u32, height as u32),
            high_pass_run_bands: new_high_pass_run_bands(&args),
            compact_high_pass_run_bands: new_compact_high_pass_run_bands(&args),
            roi_quad_compact_high_pass_run_bands: new_compact_high_pass_run_bands(
                &roi_quad_mask_args,
            ),
            bitmask_high_pass_bands: new_bitmask_high_pass_bands(&args),
            high_pass_threshold: BoxLocalHighPassThreshold::new(BoxLocalHighPassThresholdConfig {
                radius: args.mask_radius,
                dark_contrast: args.mask_offset,
            }),
            roi_high_pass_threshold: BoxLocalHighPassThreshold::new(
                BoxLocalHighPassThresholdConfig {
                    radius: args.roi_mask_radius.unwrap_or(args.mask_radius),
                    dark_contrast: args.roi_mask_offset.unwrap_or(args.mask_offset),
                },
            ),
            run_length: ConnectedComponents::with_algorithm(
                ConnectedComponentsAlgorithm::RunLength,
            ),
            quad_finder,
            min_rect_contours,
            single_trace_contours,
            single_trace_quad_extractor,
            hull_dp_scratch: DouglasPeuckerQuadScratch::default(),
            roi_morph_scratch: RoiMorphScratch::default(),
            large_roi_tiles: Vec::new(),
            decoder,
            roi_quads: ArucoQuads::default(),
            detections: ArucoDetections::default(),
            bbox_predecode_quads: ArucoQuads::default(),
            bbox_predecode_detections: ArucoDetections::default(),
            component_rois: Vec::new(),
            scored_rois: Vec::new(),
            tile_rescue_rois: Vec::new(),
            tile_rescue_scratch: TileRoiScratch::default(),
            tile_rescue_compact_high_pass_run_bands: new_compact_high_pass_run_bands(
                &tile_rescue_mask_args,
            ),
            tile_rescue_roi_high_pass_threshold: BoxLocalHighPassThreshold::new(
                BoxLocalHighPassThresholdConfig {
                    radius: rescue_roi_args.effective_roi_mask_radius(),
                    dark_contrast: rescue_roi_args
                        .roi_mask_offset
                        .unwrap_or(rescue_roi_args.mask_offset),
                },
            ),
            output_rois: Vec::new(),
            weak_rescue_run_length: ConnectedComponents::with_algorithm(
                ConnectedComponentsAlgorithm::RunLength,
            ),
            weak_rescue_hole_run_length: ConnectedComponents::with_algorithm(
                ConnectedComponentsAlgorithm::RunLength,
            ),
            weak_rescue_rois: Vec::new(),
            weak_rescue_hole_rois: Vec::new(),
            weak_rescue_boundary_points: Vec::new(),
            weak_rescue_quads: ArucoQuads::default(),
            weak_rescue_detections: ArucoDetections::default(),
            weak_rescue_hole_detections: ArucoDetections::default(),
            weak_rescue_compact_high_pass_run_bands: new_compact_high_pass_run_bands(
                &weak_rescue_args,
            ),
            weak_rescue_roi_high_pass_threshold: BoxLocalHighPassThreshold::new(
                BoxLocalHighPassThresholdConfig {
                    radius: weak_rescue_args.effective_roi_mask_radius(),
                    dark_contrast: weak_rescue_args
                        .roi_mask_offset
                        .unwrap_or(weak_rescue_args.mask_offset),
                },
            ),
            #[cfg(feature = "rayon")]
            roi_quad_parallel_workers,
        })
    }

    pub(crate) fn detect_luma(
        &mut self,
        raw_luma: &[u8],
    ) -> Result<RealtimeComponentPrefilterOutput<'_>, Box<dyn std::error::Error>> {
        if raw_luma.len() != self.raw_frame.len() {
            return Err("live luma frame dimensions do not match detector".into());
        }
        self.raw_frame.copy_from_slice(raw_luma);
        copy_gray_to_frame(&self.raw_frame, &mut self.src)?;

        let total_start = Instant::now();
        let mask_start = total_start;
        apply_high_pass_compact_runs_to_row_bands(
            &self.args,
            self.src.as_frame(),
            &mut self.compact_high_pass_run_bands,
            ThresholdPolarity::BinaryInv,
        )?;
        if roi_quad_uses_alternate_compact_runs(self.args) {
            let roi_quad_mask_args = roi_quad_compact_run_args(self.args);
            apply_high_pass_compact_runs_to_row_bands(
                &roi_quad_mask_args,
                self.src.as_frame(),
                &mut self.roi_quad_compact_high_pass_run_bands,
                ThresholdPolarity::BinaryInv,
            )?;
        }
        let mask_prep = mask_start.elapsed();

        let ccl_start = Instant::now();
        let ccl_filter = component_filter_config(self.args);
        let band_count = self
            .args
            .mask_row_bands
            .max(1)
            .min(self.args.height)
            .min(self.compact_high_pass_run_bands.len());
        let run_count_hint =
            compact_high_pass_run_count(&self.compact_high_pass_run_bands, band_count);
        let bands = self.compact_high_pass_run_bands[..band_count]
            .iter()
            .map(|(_, runs, row_start)| (*row_start, runs));
        self.run_length
            .apply_compact_run_bands_without_label_image_with_component_filter(
                self.args.width as u32,
                self.args.height as u32,
                bands,
                run_count_hint,
                ccl_filter,
            )?;

        self.roi_quads.items.clear();
        self.detections.items.clear();
        self.bbox_predecode_quads.items.clear();
        self.bbox_predecode_detections.items.clear();
        self.component_rois.clear();
        self.scored_rois.clear();

        let roi_components = self.run_length.components();
        if self.args.component_bbox_predecode_skip_rois {
            append_component_bbox_predecode_quads(
                &mut self.bbox_predecode_quads,
                roi_components.items.as_slice(),
                self.args,
            );
            self.decoder.apply_into(
                DecodeQuadsArgs {
                    frame: self.src.as_frame(),
                    quads: &self.bbox_predecode_quads,
                },
                &mut self.bbox_predecode_detections,
            )?;
        }

        let score_rois = self.args.max_rois != usize::MAX;
        let skip_predecoded_components = !self.bbox_predecode_detections.items.is_empty();
        let filter_roi_components = component_roi_proposal_filter_needed(self.args);
        for component in roi_components.items.iter().copied() {
            if filter_roi_components && !component_passes_for_roi_proposal(component, self.args) {
                continue;
            }
            if skip_predecoded_components
                && component.area >= self.args.component_bbox_predecode_skip_min_area
                && component_has_decoded_detection(component, &self.bbox_predecode_detections)
            {
                continue;
            }
            let roi = component_roi(component, self.args);
            self.component_rois.push(roi);
            if score_rois {
                self.scored_rois.push((component_score(component), roi));
            }
        }
        merge_rois(&mut self.component_rois, self.args);
        dedupe_rois(&mut self.component_rois, self.args);
        if score_rois && self.component_rois.len() > self.args.max_rois {
            self.scored_rois
                .sort_by_key(|(score, _)| std::cmp::Reverse(*score));
            self.component_rois.clear();
            for (_, roi) in self.scored_rois.iter().copied().take(self.args.max_rois) {
                self.component_rois.push(roi);
            }
            merge_rois(&mut self.component_rois, self.args);
            dedupe_rois(&mut self.component_rois, self.args);
        }
        append_fragment_cluster_rois(
            &mut self.component_rois,
            roi_components.items.as_slice(),
            self.args,
        );
        expand_final_rois(&mut self.component_rois, self.args);

        self.tile_rescue_rois.clear();
        let rescue_roi_args = self.args.tile_roi_rescue_args();
        if tile_roi_rescue_should_trigger(self.args, &self.component_rois)
            && !realtime_should_defer_low_res_tile_rescue(self.args, self.component_rois.len())
        {
            let tile_rescue_run_bands = if self.args.tile_roi_rescue_mask_radius.is_some()
                || self.args.tile_roi_rescue_mask_offset.is_some()
            {
                let tile_rescue_mask_args = self.args.tile_roi_rescue_mask_args();
                apply_high_pass_compact_runs_to_row_bands(
                    &tile_rescue_mask_args,
                    self.src.as_frame(),
                    &mut self.tile_rescue_compact_high_pass_run_bands,
                    ThresholdPolarity::BinaryInv,
                )?;
                self.tile_rescue_compact_high_pass_run_bands.as_slice()
            } else {
                self.compact_high_pass_run_bands.as_slice()
            };
            append_tile_roi_rescue_rois(
                self.args,
                tile_rescue_run_bands,
                &mut self.tile_rescue_scratch,
                &self.component_rois,
                &mut self.tile_rescue_rois,
            );
        }
        let ccl_roi_select = ccl_start.elapsed();

        let roi_start = Instant::now();
        let roi_quad_compact_high_pass_run_bands =
            if roi_quad_uses_alternate_compact_runs(self.args) {
                self.roi_quad_compact_high_pass_run_bands.as_slice()
            } else {
                self.compact_high_pass_run_bands.as_slice()
            };
        #[cfg(feature = "rayon")]
        if self.args.roi_quads_parallel && !self.roi_quad_parallel_workers.is_empty() {
            let worker_count = if should_process_roi_quads_parallel(
                self.args,
                &self.component_rois,
                !self.roi_quad_parallel_workers.is_empty(),
            ) {
                self.roi_quad_parallel_workers.len()
            } else {
                1
            };
            process_roi_quads_parallel_compact_runs(
                self.args,
                self.src.as_frame(),
                roi_quad_compact_high_pass_run_bands,
                &self.component_rois,
                &mut self.roi_quad_parallel_workers[..worker_count],
                &mut self.roi_quads,
                None,
            )?;
        } else {
            process_roi_quads_serial(
                self.args,
                self.src.as_frame(),
                &self.raw_frame,
                &mut self.mask,
                &mut self.run_image,
                &mut self.high_pass_run_bands,
                &mut self.compact_high_pass_run_bands,
                &mut self.bitmask_image,
                &mut self.compact_run_image,
                &mut self.weak_compact_run_image,
                &mut self.roi_high_pass_threshold,
                &mut self.quad_finder,
                &mut self.min_rect_contours,
                &mut self.single_trace_contours,
                &mut self.single_trace_quad_extractor,
                &mut self.hull_dp_scratch,
                &mut self.large_roi_tiles,
                &self.component_rois,
                &mut self.roi_morph_scratch,
                &mut self.roi_quads,
                None,
            )?;
        }
        if !self.tile_rescue_rois.is_empty() {
            process_roi_quads_serial(
                rescue_roi_args,
                self.src.as_frame(),
                &self.raw_frame,
                &mut self.mask,
                &mut self.run_image,
                &mut self.high_pass_run_bands,
                &mut self.compact_high_pass_run_bands,
                &mut self.bitmask_image,
                &mut self.compact_run_image,
                &mut self.weak_compact_run_image,
                &mut self.tile_rescue_roi_high_pass_threshold,
                &mut self.quad_finder,
                &mut self.min_rect_contours,
                &mut self.single_trace_contours,
                &mut self.single_trace_quad_extractor,
                &mut self.hull_dp_scratch,
                &mut self.large_roi_tiles,
                self.tile_rescue_rois.as_slice(),
                &mut self.roi_morph_scratch,
                &mut self.roi_quads,
                None,
            )?;
        }
        #[cfg(not(feature = "rayon"))]
        process_roi_quads_serial(
            self.args,
            self.src.as_frame(),
            &self.raw_frame,
            &mut self.mask,
            &mut self.run_image,
            &mut self.high_pass_run_bands,
            &mut self.compact_high_pass_run_bands,
            &mut self.bitmask_image,
            &mut self.compact_run_image,
            &mut self.weak_compact_run_image,
            &mut self.roi_high_pass_threshold,
            &mut self.quad_finder,
            &mut self.min_rect_contours,
            &mut self.single_trace_contours,
            &mut self.single_trace_quad_extractor,
            &mut self.hull_dp_scratch,
            &mut self.large_roi_tiles,
            &self.component_rois,
            &mut self.roi_morph_scratch,
            &mut self.roi_quads,
            None,
        )?;
        let roi_quads = roi_start.elapsed();

        let decode_start = Instant::now();
        append_component_bbox_quads(
            &mut self.roi_quads,
            roi_components.items.as_slice(),
            self.args,
        );
        append_component_bbox_fallback_quads(
            &mut self.roi_quads,
            roi_components.items.as_slice(),
            self.args,
        );
        append_fragment_projected_quads(
            &mut self.roi_quads,
            roi_components.items.as_slice(),
            self.args,
        );
        dedup_roi_quads_before_decode(self.args, &mut self.roi_quads);
        expand_quads_before_decode_if_requested(self.args, &mut self.roi_quads);
        self.decoder.apply_into(
            DecodeQuadsArgs {
                frame: self.src.as_frame(),
                quads: &self.roi_quads,
            },
            &mut self.detections,
        )?;
        if self.args.component_bbox_predecode_skip_rois
            && !self.args.component_bbox_predecode_gate_only
        {
            self.detections
                .items
                .extend(self.bbox_predecode_detections.items.iter().copied());
        }
        if should_run_boundary_postdecode_rescue(
            self.args,
            self.detections.items.len(),
            self.component_rois.len(),
        ) {
            self.bbox_predecode_quads.items.clear();
            let postdecode_compact_high_pass_run_bands =
                if roi_quad_uses_alternate_compact_runs(self.args) {
                    self.roi_quad_compact_high_pass_run_bands.as_slice()
                } else {
                    self.compact_high_pass_run_bands.as_slice()
                };
            let band_count = self
                .args
                .mask_row_bands
                .max(1)
                .min(self.args.height)
                .min(postdecode_compact_high_pass_run_bands.len());
            for roi in self.component_rois.iter().copied() {
                if roi_has_decoded_detection(roi, &self.detections) {
                    continue;
                }
                if let Some(quad) = run_boundary_extrema_quad(
                    self.args,
                    postdecode_compact_high_pass_run_bands,
                    band_count,
                    roi,
                ) {
                    self.bbox_predecode_quads.items.push(quad);
                }
            }
            if !self.bbox_predecode_quads.items.is_empty() {
                self.bbox_predecode_detections.items.clear();
                self.decoder.apply_into(
                    DecodeQuadsArgs {
                        frame: self.src.as_frame(),
                        quads: &self.bbox_predecode_quads,
                    },
                    &mut self.bbox_predecode_detections,
                )?;
                self.detections
                    .items
                    .extend(self.bbox_predecode_detections.items.iter().copied());
            }
        }
        postprocess_detections_for_rescue_trigger(self.args, &self.raw_frame, &mut self.detections);
        if !self.args.disable_weak_rescue
            && let Some(weak_rescue_plan) = realtime_weak_rescue_plan(
                self.args,
                &self.raw_frame,
                self.detections.items.len(),
                &self.component_rois,
            )
        {
            let weak_rescue_args = weak_rescue_plan.args;
            ensure_box_high_pass_threshold_config(
                &mut self.weak_rescue_roi_high_pass_threshold,
                weak_rescue_args,
            );
            let sparse_wide_rescue = realtime_sparse_wide_sheet_under_detected(
                self.args,
                self.detections.items.len(),
                &self.component_rois,
            );
            let mut weak_rescue_satisfied = false;
            let weak_rescue_detection_count_before = self.detections.items.len();
            let mut weak_rescue_roi_only_detection_count = 0usize;
            if !self.component_rois.is_empty() {
                let mut roi_only_args = weak_rescue_args;
                roi_only_args.roi_mask_mode = RoiMaskMode::FrameRoiThreshold;
                roi_only_args.roi_quads_local_mask = false;
                roi_only_args.roi_quads_parallel = false;
                if self.component_rois.len() > 8 {
                    roi_only_args.mask_radius = roi_only_args.mask_radius.min(7);
                    roi_only_args.mask_offset = roi_only_args.mask_offset.max(3);
                }

                self.weak_rescue_rois.clear();
                self.weak_rescue_rois
                    .extend(self.component_rois.iter().copied());
                self.weak_rescue_quads.items.clear();
                process_roi_quads_serial(
                    roi_only_args,
                    self.src.as_frame(),
                    &self.raw_frame,
                    &mut self.mask,
                    &mut self.run_image,
                    &mut self.high_pass_run_bands,
                    &mut self.weak_rescue_compact_high_pass_run_bands,
                    &mut self.bitmask_image,
                    &mut self.compact_run_image,
                    &mut self.weak_compact_run_image,
                    &mut self.weak_rescue_roi_high_pass_threshold,
                    &mut self.quad_finder,
                    &mut self.min_rect_contours,
                    &mut self.single_trace_contours,
                    &mut self.single_trace_quad_extractor,
                    &mut self.hull_dp_scratch,
                    &mut self.large_roi_tiles,
                    self.weak_rescue_rois.as_slice(),
                    &mut self.roi_morph_scratch,
                    &mut self.weak_rescue_quads,
                    None,
                )?;
                dedup_roi_quads_before_decode(roi_only_args, &mut self.weak_rescue_quads);
                expand_quads_before_decode_if_requested(roi_only_args, &mut self.weak_rescue_quads);
                if !self.weak_rescue_quads.items.is_empty() {
                    self.weak_rescue_detections.items.clear();
                    self.decoder.apply_into(
                        DecodeQuadsArgs {
                            frame: self.src.as_frame(),
                            quads: &self.weak_rescue_quads,
                        },
                        &mut self.weak_rescue_detections,
                    )?;
                    weak_rescue_roi_only_detection_count =
                        self.weak_rescue_detections.items.len();
                    if !self.weak_rescue_detections.items.is_empty() {
                        let before_roi_only_detections = self.detections.items.len();
                        let mut candidate_detections = self.detections.clone();
                        candidate_detections
                            .items
                            .extend(self.weak_rescue_detections.items.iter().copied());
                        postprocess_detections_for_rescue_trigger(
                            self.args,
                            &self.raw_frame,
                            &mut candidate_detections,
                        );
                        let after_roi_only_detections = candidate_detections.items.len();
                        self.detections = candidate_detections;
                        self.roi_quads
                            .items
                            .extend(self.weak_rescue_quads.items.iter().copied());
                        dedup_roi_quads_before_decode(self.args, &mut self.roi_quads);
                        weak_rescue_satisfied = weak_rescue_roi_only_should_skip_full(
                            self.args,
                            weak_rescue_plan.kind,
                            &self.raw_frame,
                            before_roi_only_detections,
                            after_roi_only_detections,
                            weak_rescue_roi_only_detection_count,
                            &self.component_rois,
                        );
                    }
                }
            }
            if !weak_rescue_satisfied {
                weak_rescue_satisfied = weak_rescue_roi_only_should_skip_full(
                    self.args,
                    weak_rescue_plan.kind,
                    &self.raw_frame,
                    weak_rescue_detection_count_before,
                    self.detections.items.len(),
                    weak_rescue_roi_only_detection_count,
                    &self.component_rois,
                );
            }
            if !weak_rescue_satisfied
                && self.args.weak_rescue_hole_source_normal
                && self.args.weak_rescue_hole_skip_full_min_detections > 0
            {
                self.weak_rescue_quads.items.clear();
                let normal_band_count = self
                    .args
                    .mask_row_bands
                    .max(1)
                    .min(self.args.height)
                    .min(self.compact_high_pass_run_bands.len());
                append_weak_rescue_hole_quads(
                    self.args,
                    &self.compact_high_pass_run_bands,
                    normal_band_count,
                    &mut self.weak_rescue_hole_run_length,
                    &mut self.weak_rescue_quads,
                )?;
                append_weak_rescue_hole_cluster_quads(
                    self.args,
                    &self.compact_high_pass_run_bands,
                    normal_band_count,
                    &mut self.weak_rescue_hole_run_length,
                    &mut self.weak_rescue_quads,
                )?;
                if !self.weak_rescue_quads.items.is_empty() {
                    dedup_roi_quads_before_decode(self.args, &mut self.weak_rescue_quads);
                    expand_quads_before_decode_if_requested(self.args, &mut self.weak_rescue_quads);
                    self.weak_rescue_hole_detections.items.clear();
                    self.decoder.apply_into(
                        DecodeQuadsArgs {
                            frame: self.src.as_frame(),
                            quads: &self.weak_rescue_quads,
                        },
                        &mut self.weak_rescue_hole_detections,
                    )?;
                    if self.weak_rescue_hole_detections.items.len()
                        >= self.args.weak_rescue_hole_skip_full_min_detections
                    {
                        self.detections
                            .items
                            .extend(self.weak_rescue_hole_detections.items.iter().copied());
                        self.roi_quads
                            .items
                            .extend(self.weak_rescue_quads.items.iter().copied());
                        dedup_roi_quads_before_decode(self.args, &mut self.roi_quads);
                        weak_rescue_satisfied = true;
                    } else {
                        self.weak_rescue_quads.items.clear();
                    }
                }
            }
            if !weak_rescue_satisfied && !sparse_wide_rescue {
                apply_high_pass_compact_runs_to_row_bands(
                    &weak_rescue_args,
                    self.src.as_frame(),
                    &mut self.weak_rescue_compact_high_pass_run_bands,
                    ThresholdPolarity::BinaryInv,
                )?;
                let band_count = weak_rescue_args
                    .mask_row_bands
                    .max(1)
                    .min(weak_rescue_args.height)
                    .min(self.weak_rescue_compact_high_pass_run_bands.len());
                self.weak_rescue_rois.clear();
                if weak_rescue_args.weak_rescue_edge_tile_proposal {
                    propose_edge_tile_roi_components_from_compact_run_bands(
                        weak_rescue_args,
                        &self.weak_rescue_compact_high_pass_run_bands,
                        &mut self.tile_rescue_scratch,
                    );
                    for component in self.tile_rescue_scratch.components.items.iter().copied() {
                        if component_passes_for_weak_rescue_roi_proposal(
                            component,
                            weak_rescue_args,
                        ) {
                            self.weak_rescue_rois
                                .push(component_roi(component, weak_rescue_args));
                        }
                    }
                } else if weak_rescue_args.tile_roi_proposal {
                    propose_tile_roi_components_from_compact_run_bands(
                        weak_rescue_args,
                        &self.weak_rescue_compact_high_pass_run_bands,
                        &mut self.tile_rescue_scratch,
                    );
                    for component in self.tile_rescue_scratch.components.items.iter().copied() {
                        if component_passes_for_weak_rescue_roi_proposal(
                            component,
                            weak_rescue_args,
                        ) {
                            self.weak_rescue_rois
                                .push(component_roi(component, weak_rescue_args));
                        }
                    }
                } else if weak_rescue_args.weak_rescue_missing_tile_proposal {
                    propose_missing_tile_roi_components_from_compact_run_bands(
                        weak_rescue_args,
                        &self.weak_rescue_compact_high_pass_run_bands,
                        &self.compact_high_pass_run_bands,
                        &mut self.tile_rescue_scratch,
                    );
                    for component in self.tile_rescue_scratch.components.items.iter().copied() {
                        if component_passes_for_weak_rescue_roi_proposal(
                            component,
                            weak_rescue_args,
                        ) {
                            self.weak_rescue_rois
                                .push(component_roi(component, weak_rescue_args));
                        }
                    }
                } else {
                    let run_count_hint = compact_high_pass_run_count(
                        &self.weak_rescue_compact_high_pass_run_bands,
                        band_count,
                    );
                    let bands = self.weak_rescue_compact_high_pass_run_bands[..band_count]
                        .iter()
                        .map(|(_, runs, row_start)| (*row_start, runs));
                    if weak_rescue_args.ccl_run_dilate_x > 0 {
                        self.weak_rescue_run_length
                            .apply_sorted_binary_runs_without_label_image_with_component_filter(
                                weak_rescue_args.width as u32,
                                weak_rescue_args.height as u32,
                                DilatedCompactRunBandIter::new(
                                    &self.weak_rescue_compact_high_pass_run_bands,
                                    band_count,
                                    weak_rescue_args.ccl_run_dilate_x,
                                    weak_rescue_args.width,
                                ),
                                run_count_hint,
                                component_filter_config(weak_rescue_args),
                            )?;
                    } else if weak_rescue_args.ccl_min_run_width > 1 {
                        self.weak_rescue_run_length
                            .apply_sorted_binary_runs_without_label_image_with_component_filter(
                                weak_rescue_args.width as u32,
                                weak_rescue_args.height as u32,
                                MinWidthCompactRunBandIter::new(
                                    &self.weak_rescue_compact_high_pass_run_bands,
                                    band_count,
                                    weak_rescue_args.ccl_min_run_width,
                                ),
                                run_count_hint,
                                component_filter_config(weak_rescue_args),
                            )?;
                    } else if weak_rescue_args.ccl_row_merge_gap > 0 {
                        self.weak_rescue_run_length
                            .apply_sorted_binary_runs_without_label_image_with_component_filter(
                                weak_rescue_args.width as u32,
                                weak_rescue_args.height as u32,
                                MergedCompactRunBandIter::new(
                                    &self.weak_rescue_compact_high_pass_run_bands,
                                    band_count,
                                    weak_rescue_args.ccl_row_merge_gap,
                                ),
                                run_count_hint,
                                component_filter_config(weak_rescue_args),
                            )?;
                    } else if weak_rescue_args.ccl_prune_isolated_run_width > 0 {
                        self.weak_rescue_run_length
                            .apply_sorted_binary_runs_without_label_image_with_component_filter(
                                weak_rescue_args.width as u32,
                                weak_rescue_args.height as u32,
                                PrunedCompactRunBandIter::new(
                                    &self.weak_rescue_compact_high_pass_run_bands,
                                    band_count,
                                    weak_rescue_args.ccl_prune_isolated_run_width,
                                    weak_rescue_args.ccl_prune_isolated_run_gap,
                                ),
                                run_count_hint,
                                component_filter_config(weak_rescue_args),
                            )?;
                    } else {
                        self.weak_rescue_run_length
                            .apply_compact_run_bands_without_label_image_with_component_filter(
                                weak_rescue_args.width as u32,
                                weak_rescue_args.height as u32,
                                bands,
                                run_count_hint,
                                component_filter_config(weak_rescue_args),
                            )?;
                    }

                    for component in self
                        .weak_rescue_run_length
                        .components()
                        .items
                        .iter()
                        .copied()
                    {
                        if component_passes_for_weak_rescue_roi_proposal(
                            component,
                            weak_rescue_args,
                        ) {
                            self.weak_rescue_rois
                                .push(component_roi(component, weak_rescue_args));
                        }
                    }
                }
                self.weak_rescue_quads.items.clear();
                let mut weak_rescue_hole_skip_full = false;
                if weak_rescue_args.weak_rescue_component_project_quads
                    && weak_rescue_args.weak_rescue_component_project_skip_full_min_detections > 0
                    && !weak_rescue_args.tile_roi_proposal
                    && !weak_rescue_args.weak_rescue_edge_tile_proposal
                    && !weak_rescue_args.weak_rescue_missing_tile_proposal
                {
                    append_weak_rescue_component_project_quads(
                        &mut self.weak_rescue_quads,
                        self.weak_rescue_run_length.components().items.as_slice(),
                        weak_rescue_args,
                    );
                    dedup_roi_quads_before_decode(weak_rescue_args, &mut self.weak_rescue_quads);
                    expand_quads_before_decode_if_requested(
                        weak_rescue_args,
                        &mut self.weak_rescue_quads,
                    );
                    if !self.weak_rescue_quads.items.is_empty() {
                        self.weak_rescue_detections.items.clear();
                        self.decoder.apply_into(
                            DecodeQuadsArgs {
                                frame: self.src.as_frame(),
                                quads: &self.weak_rescue_quads,
                            },
                            &mut self.weak_rescue_detections,
                        )?;
                        let mut candidate_detections = self.detections.clone();
                        candidate_detections
                            .items
                            .extend(self.weak_rescue_detections.items.iter().copied());
                        postprocess_detections_for_rescue_trigger(
                            self.args,
                            &self.raw_frame,
                            &mut candidate_detections,
                        );
                        if candidate_detections.items.len()
                            >= weak_rescue_args
                                .weak_rescue_component_project_skip_full_min_detections
                        {
                            self.detections = candidate_detections;
                            self.roi_quads
                                .items
                                .extend(self.weak_rescue_quads.items.iter().copied());
                            dedup_roi_quads_before_decode(self.args, &mut self.roi_quads);
                            weak_rescue_hole_skip_full = true;
                        }
                    }
                    if !weak_rescue_hole_skip_full {
                        self.weak_rescue_quads.items.clear();
                    }
                }
                if !weak_rescue_hole_skip_full
                    && weak_rescue_args.weak_rescue_component_perimeter_quads
                    && weak_rescue_args.weak_rescue_component_perimeter_skip_full_min_detections > 0
                    && !weak_rescue_args.tile_roi_proposal
                    && !weak_rescue_args.weak_rescue_edge_tile_proposal
                    && !weak_rescue_args.weak_rescue_missing_tile_proposal
                {
                    append_weak_rescue_component_perimeter_quads(
                        &mut self.weak_rescue_quads,
                        self.weak_rescue_run_length.components().items.as_slice(),
                        weak_rescue_args,
                    );
                    dedup_roi_quads_before_decode(weak_rescue_args, &mut self.weak_rescue_quads);
                    expand_quads_before_decode_if_requested(
                        weak_rescue_args,
                        &mut self.weak_rescue_quads,
                    );
                    if !self.weak_rescue_quads.items.is_empty() {
                        self.weak_rescue_detections.items.clear();
                        self.decoder.apply_into(
                            DecodeQuadsArgs {
                                frame: self.src.as_frame(),
                                quads: &self.weak_rescue_quads,
                            },
                            &mut self.weak_rescue_detections,
                        )?;
                        let mut candidate_detections = self.detections.clone();
                        candidate_detections
                            .items
                            .extend(self.weak_rescue_detections.items.iter().copied());
                        postprocess_detections_for_rescue_trigger(
                            self.args,
                            &self.raw_frame,
                            &mut candidate_detections,
                        );
                        if candidate_detections.items.len()
                            >= weak_rescue_args
                                .weak_rescue_component_perimeter_skip_full_min_detections
                        {
                            self.detections = candidate_detections;
                            self.roi_quads
                                .items
                                .extend(self.weak_rescue_quads.items.iter().copied());
                            dedup_roi_quads_before_decode(self.args, &mut self.roi_quads);
                            weak_rescue_hole_skip_full = true;
                        }
                    }
                    if !weak_rescue_hole_skip_full {
                        self.weak_rescue_quads.items.clear();
                    }
                }
                if !weak_rescue_hole_skip_full
                    && weak_rescue_args.weak_rescue_component_pca_quads
                    && weak_rescue_args.weak_rescue_component_pca_skip_full_min_detections > 0
                    && !weak_rescue_args.tile_roi_proposal
                    && !weak_rescue_args.weak_rescue_edge_tile_proposal
                    && !weak_rescue_args.weak_rescue_missing_tile_proposal
                {
                    append_weak_rescue_component_pca_quads(
                        &mut self.weak_rescue_quads,
                        self.weak_rescue_run_length.components().items.as_slice(),
                        weak_rescue_args,
                    );
                    dedup_roi_quads_before_decode(weak_rescue_args, &mut self.weak_rescue_quads);
                    expand_quads_before_decode_if_requested(
                        weak_rescue_args,
                        &mut self.weak_rescue_quads,
                    );
                    if !self.weak_rescue_quads.items.is_empty() {
                        self.weak_rescue_detections.items.clear();
                        self.decoder.apply_into(
                            DecodeQuadsArgs {
                                frame: self.src.as_frame(),
                                quads: &self.weak_rescue_quads,
                            },
                            &mut self.weak_rescue_detections,
                        )?;
                        let mut candidate_detections = self.detections.clone();
                        candidate_detections
                            .items
                            .extend(self.weak_rescue_detections.items.iter().copied());
                        postprocess_detections_for_rescue_trigger(
                            self.args,
                            &self.raw_frame,
                            &mut candidate_detections,
                        );
                        if candidate_detections.items.len()
                            >= weak_rescue_args.weak_rescue_component_pca_skip_full_min_detections
                        {
                            self.detections = candidate_detections;
                            self.roi_quads
                                .items
                                .extend(self.weak_rescue_quads.items.iter().copied());
                            dedup_roi_quads_before_decode(self.args, &mut self.roi_quads);
                            weak_rescue_hole_skip_full = true;
                        }
                    }
                    if !weak_rescue_hole_skip_full {
                        self.weak_rescue_quads.items.clear();
                    }
                }
                if !weak_rescue_hole_skip_full
                    && weak_rescue_args.weak_rescue_component_grid_quads
                    && weak_rescue_args.weak_rescue_component_grid_skip_full_min_detections > 0
                    && !weak_rescue_args.tile_roi_proposal
                    && !weak_rescue_args.weak_rescue_edge_tile_proposal
                    && !weak_rescue_args.weak_rescue_missing_tile_proposal
                {
                    append_weak_rescue_component_grid_quads(
                        &mut self.weak_rescue_quads,
                        self.weak_rescue_run_length.components().items.as_slice(),
                        weak_rescue_args,
                    );
                    dedup_roi_quads_before_decode(weak_rescue_args, &mut self.weak_rescue_quads);
                    expand_quads_before_decode_if_requested(
                        weak_rescue_args,
                        &mut self.weak_rescue_quads,
                    );
                    if !self.weak_rescue_quads.items.is_empty() {
                        self.weak_rescue_detections.items.clear();
                        self.decoder.apply_into(
                            DecodeQuadsArgs {
                                frame: self.src.as_frame(),
                                quads: &self.weak_rescue_quads,
                            },
                            &mut self.weak_rescue_detections,
                        )?;
                        let mut candidate_detections = self.detections.clone();
                        candidate_detections
                            .items
                            .extend(self.weak_rescue_detections.items.iter().copied());
                        postprocess_detections_for_rescue_trigger(
                            self.args,
                            &self.raw_frame,
                            &mut candidate_detections,
                        );
                        if candidate_detections.items.len()
                            >= weak_rescue_args.weak_rescue_component_grid_skip_full_min_detections
                        {
                            self.detections = candidate_detections;
                            self.roi_quads
                                .items
                                .extend(self.weak_rescue_quads.items.iter().copied());
                            dedup_roi_quads_before_decode(self.args, &mut self.roi_quads);
                            weak_rescue_hole_skip_full = true;
                        }
                    }
                    if !weak_rescue_hole_skip_full {
                        self.weak_rescue_quads.items.clear();
                    }
                }
                if !weak_rescue_hole_skip_full
                    && weak_rescue_args.weak_rescue_component_neighbor_project_quads
                    && weak_rescue_args
                        .weak_rescue_component_neighbor_project_skip_full_min_detections
                        > 0
                    && !weak_rescue_args.tile_roi_proposal
                    && !weak_rescue_args.weak_rescue_edge_tile_proposal
                    && !weak_rescue_args.weak_rescue_missing_tile_proposal
                {
                    append_weak_rescue_component_neighbor_project_quads(
                        &mut self.weak_rescue_quads,
                        self.weak_rescue_run_length.components().items.as_slice(),
                        &self.detections,
                        weak_rescue_args,
                    );
                    dedup_roi_quads_before_decode(weak_rescue_args, &mut self.weak_rescue_quads);
                    expand_quads_before_decode_if_requested(
                        weak_rescue_args,
                        &mut self.weak_rescue_quads,
                    );
                    if !self.weak_rescue_quads.items.is_empty() {
                        self.weak_rescue_detections.items.clear();
                        self.decoder.apply_into(
                            DecodeQuadsArgs {
                                frame: self.src.as_frame(),
                                quads: &self.weak_rescue_quads,
                            },
                            &mut self.weak_rescue_detections,
                        )?;
                        let mut candidate_detections = self.detections.clone();
                        candidate_detections
                            .items
                            .extend(self.weak_rescue_detections.items.iter().copied());
                        postprocess_detections_for_rescue_trigger(
                            self.args,
                            &self.raw_frame,
                            &mut candidate_detections,
                        );
                        if candidate_detections.items.len()
                            >= weak_rescue_args
                                .weak_rescue_component_neighbor_project_skip_full_min_detections
                        {
                            self.detections = candidate_detections;
                            self.roi_quads
                                .items
                                .extend(self.weak_rescue_quads.items.iter().copied());
                            dedup_roi_quads_before_decode(self.args, &mut self.roi_quads);
                            weak_rescue_hole_skip_full = true;
                        }
                    }
                    if !weak_rescue_hole_skip_full {
                        self.weak_rescue_quads.items.clear();
                    }
                }
                if !weak_rescue_hole_skip_full
                    && weak_rescue_args.weak_rescue_component_lattice_quads
                    && weak_rescue_args.weak_rescue_component_lattice_skip_full_min_detections > 0
                    && !weak_rescue_args.tile_roi_proposal
                    && !weak_rescue_args.weak_rescue_edge_tile_proposal
                    && !weak_rescue_args.weak_rescue_missing_tile_proposal
                {
                    append_weak_rescue_component_lattice_quads(
                        &mut self.weak_rescue_quads,
                        self.weak_rescue_run_length.components().items.as_slice(),
                        &self.detections,
                        weak_rescue_args,
                    );
                    expand_quads_before_decode_if_requested(
                        weak_rescue_args,
                        &mut self.weak_rescue_quads,
                    );
                    if !self.weak_rescue_quads.items.is_empty() {
                        self.weak_rescue_detections.items.clear();
                        self.decoder.apply_into(
                            DecodeQuadsArgs {
                                frame: self.src.as_frame(),
                                quads: &self.weak_rescue_quads,
                            },
                            &mut self.weak_rescue_detections,
                        )?;
                        let mut candidate_detections = self.detections.clone();
                        candidate_detections
                            .items
                            .extend(self.weak_rescue_detections.items.iter().copied());
                        postprocess_detections_for_rescue_trigger(
                            self.args,
                            &self.raw_frame,
                            &mut candidate_detections,
                        );
                        if candidate_detections.items.len()
                            >= weak_rescue_args
                                .weak_rescue_component_lattice_skip_full_min_detections
                        {
                            self.detections = candidate_detections;
                            self.roi_quads
                                .items
                                .extend(self.weak_rescue_quads.items.iter().copied());
                            dedup_roi_quads_before_decode(self.args, &mut self.roi_quads);
                            weak_rescue_hole_skip_full = true;
                        }
                    }
                    if !weak_rescue_hole_skip_full {
                        self.weak_rescue_quads.items.clear();
                    }
                }
                if weak_rescue_args.weak_rescue_component_boundary_quads
                    && !self.weak_rescue_rois.is_empty()
                {
                    if weak_rescue_args.weak_rescue_component_boundary_line_fit {
                        append_run_boundary_line_fit_quads_for_rois(
                            weak_rescue_args,
                            &self.weak_rescue_compact_high_pass_run_bands,
                            &mut self.weak_rescue_boundary_points,
                            self.weak_rescue_rois.as_slice(),
                            &mut self.weak_rescue_quads,
                        );
                    } else if weak_rescue_args.weak_rescue_component_boundary_extrema {
                        append_run_boundary_rescue_quads_for_rois(
                            weak_rescue_args,
                            &self.weak_rescue_compact_high_pass_run_bands,
                            self.weak_rescue_rois.as_slice(),
                            &mut self.weak_rescue_quads,
                        );
                    } else {
                        append_run_boundary_hull_dp_quads_for_rois(
                            weak_rescue_args,
                            &self.weak_rescue_compact_high_pass_run_bands,
                            &mut self.weak_rescue_boundary_points,
                            &mut self.roi_morph_scratch.hull,
                            &mut self.roi_morph_scratch.hull_points,
                            &mut self.hull_dp_scratch,
                            self.weak_rescue_rois.as_slice(),
                            &mut self.weak_rescue_quads,
                        );
                    }
                    if !self.weak_rescue_quads.items.is_empty() {
                        dedup_roi_quads_before_decode(
                            weak_rescue_args,
                            &mut self.weak_rescue_quads,
                        );
                        expand_quads_before_decode_if_requested(
                            weak_rescue_args,
                            &mut self.weak_rescue_quads,
                        );
                        self.weak_rescue_detections.items.clear();
                        self.decoder.apply_into(
                            DecodeQuadsArgs {
                                frame: self.src.as_frame(),
                                quads: &self.weak_rescue_quads,
                            },
                            &mut self.weak_rescue_detections,
                        )?;
                        if weak_rescue_args.weak_rescue_component_boundary_merge_detections
                            || weak_rescue_args
                                .weak_rescue_component_boundary_skip_full_min_detections
                                > 0
                        {
                            let mut candidate_detections = self.detections.clone();
                            candidate_detections
                                .items
                                .extend(self.weak_rescue_detections.items.iter().copied());
                            postprocess_detections_for_rescue_trigger(
                                self.args,
                                &self.raw_frame,
                                &mut candidate_detections,
                            );
                            let should_skip_full = weak_rescue_args
                                .weak_rescue_component_boundary_skip_full_min_detections
                                > 0
                                && candidate_detections.items.len()
                                    >= weak_rescue_args
                                        .weak_rescue_component_boundary_skip_full_min_detections;
                            if weak_rescue_args.weak_rescue_component_boundary_merge_detections
                                || should_skip_full
                            {
                                self.detections = candidate_detections;
                                self.component_rois
                                    .extend(self.weak_rescue_rois.iter().copied());
                                dedupe_rois(&mut self.component_rois, self.args);
                                self.roi_quads
                                    .items
                                    .extend(self.weak_rescue_quads.items.iter().copied());
                                dedup_roi_quads_before_decode(self.args, &mut self.roi_quads);
                                weak_rescue_hole_skip_full = should_skip_full;
                            }
                        }
                    }
                    if !weak_rescue_hole_skip_full {
                        self.weak_rescue_quads.items.clear();
                    }
                }

                if !weak_rescue_hole_skip_full {
                    if !weak_rescue_args.weak_rescue_disable_merge {
                        merge_rois(&mut self.weak_rescue_rois, weak_rescue_args);
                        dedupe_rois(&mut self.weak_rescue_rois, weak_rescue_args);
                    }
                    expand_final_rois(&mut self.weak_rescue_rois, weak_rescue_args);
                    split_single_full_rescue_roi_if_requested(
                        weak_rescue_args,
                        &mut self.weak_rescue_rois,
                    );
                    trim_frame_like_weak_rescue_rois_from_compact_runs(
                        weak_rescue_args,
                        &self.weak_rescue_compact_high_pass_run_bands,
                        band_count,
                        &mut self.weak_rescue_rois,
                    );
                }

                if !weak_rescue_hole_skip_full {
                    append_weak_rescue_hole_quads(
                        weak_rescue_args,
                        &self.weak_rescue_compact_high_pass_run_bands,
                        band_count,
                        &mut self.weak_rescue_hole_run_length,
                        &mut self.weak_rescue_quads,
                    )?;
                    append_weak_rescue_hole_cluster_quads(
                        weak_rescue_args,
                        &self.weak_rescue_compact_high_pass_run_bands,
                        band_count,
                        &mut self.weak_rescue_hole_run_length,
                        &mut self.weak_rescue_quads,
                    )?;
                    if self.args.weak_rescue_hole_skip_full_min_detections > 0
                        && !self.weak_rescue_quads.items.is_empty()
                    {
                        dedup_roi_quads_before_decode(
                            weak_rescue_args,
                            &mut self.weak_rescue_quads,
                        );
                        expand_quads_before_decode_if_requested(
                            weak_rescue_args,
                            &mut self.weak_rescue_quads,
                        );
                        self.weak_rescue_hole_detections.items.clear();
                        self.decoder.apply_into(
                            DecodeQuadsArgs {
                                frame: self.src.as_frame(),
                                quads: &self.weak_rescue_quads,
                            },
                            &mut self.weak_rescue_hole_detections,
                        )?;
                        if self.weak_rescue_hole_detections.items.len()
                            >= self.args.weak_rescue_hole_skip_full_min_detections
                        {
                            self.detections
                                .items
                                .extend(self.weak_rescue_hole_detections.items.iter().copied());
                            self.component_rois
                                .extend(self.weak_rescue_rois.iter().copied());
                            dedupe_rois(&mut self.component_rois, self.args);
                            self.roi_quads
                                .items
                                .extend(self.weak_rescue_quads.items.iter().copied());
                            dedup_roi_quads_before_decode(self.args, &mut self.roi_quads);
                            weak_rescue_hole_skip_full = true;
                        } else {
                            self.weak_rescue_quads.items.clear();
                        }
                    }
                }
                if !weak_rescue_hole_skip_full
                    && !weak_rescue_run_boundary_only_candidate(
                        self.args,
                        self.detections.items.len(),
                        &self.component_rois,
                        weak_rescue_args,
                    )
                {
                    let trace_args = weak_rescue_args;
                    let trace_rois = self.weak_rescue_rois.as_slice();
                    #[cfg(feature = "rayon")]
                    if trace_args.roi_quads_parallel
                        && !self.roi_quad_parallel_workers.is_empty()
                        && roi_quads_parallel_supported(trace_args)
                    {
                        let worker_count = if should_process_roi_quads_parallel(
                            trace_args,
                            trace_rois,
                            !self.roi_quad_parallel_workers.is_empty(),
                        ) {
                            self.roi_quad_parallel_workers.len()
                        } else {
                            1
                        };
                        process_roi_quads_parallel_compact_runs(
                            trace_args,
                            self.src.as_frame(),
                            &self.weak_rescue_compact_high_pass_run_bands,
                            trace_rois,
                            &mut self.roi_quad_parallel_workers[..worker_count],
                            &mut self.weak_rescue_quads,
                            None,
                        )?;
                    } else {
                        process_roi_quads_serial(
                            trace_args,
                            self.src.as_frame(),
                            &self.raw_frame,
                            &mut self.mask,
                            &mut self.run_image,
                            &mut self.high_pass_run_bands,
                            &mut self.weak_rescue_compact_high_pass_run_bands,
                            &mut self.bitmask_image,
                            &mut self.compact_run_image,
                            &mut self.weak_compact_run_image,
                            &mut self.weak_rescue_roi_high_pass_threshold,
                            &mut self.quad_finder,
                            &mut self.min_rect_contours,
                            &mut self.single_trace_contours,
                            &mut self.single_trace_quad_extractor,
                            &mut self.hull_dp_scratch,
                            &mut self.large_roi_tiles,
                            trace_rois,
                            &mut self.roi_morph_scratch,
                            &mut self.weak_rescue_quads,
                            None,
                        )?;
                    }
                    #[cfg(not(feature = "rayon"))]
                    process_roi_quads_serial(
                        trace_args,
                        self.src.as_frame(),
                        &self.raw_frame,
                        &mut self.mask,
                        &mut self.run_image,
                        &mut self.high_pass_run_bands,
                        &mut self.weak_rescue_compact_high_pass_run_bands,
                        &mut self.bitmask_image,
                        &mut self.compact_run_image,
                        &mut self.weak_compact_run_image,
                        &mut self.weak_rescue_roi_high_pass_threshold,
                        &mut self.quad_finder,
                        &mut self.min_rect_contours,
                        &mut self.single_trace_contours,
                        &mut self.single_trace_quad_extractor,
                        &mut self.hull_dp_scratch,
                        &mut self.large_roi_tiles,
                        trace_rois,
                        &mut self.roi_morph_scratch,
                        &mut self.weak_rescue_quads,
                        None,
                    )?;
                }
                if !weak_rescue_hole_skip_full {
                    append_run_boundary_rescue_quads_for_rois(
                        weak_rescue_args,
                        &self.weak_rescue_compact_high_pass_run_bands,
                        self.weak_rescue_rois.as_slice(),
                        &mut self.weak_rescue_quads,
                    );
                    if !weak_rescue_args.tile_roi_proposal
                        && !weak_rescue_args.weak_rescue_edge_tile_proposal
                        && !weak_rescue_args.weak_rescue_missing_tile_proposal
                    {
                        append_weak_rescue_component_candidate_quads(
                            &mut self.weak_rescue_quads,
                            self.weak_rescue_run_length.components().items.as_slice(),
                            &self.detections,
                            weak_rescue_args,
                        );
                    }
                    dedup_roi_quads_before_decode(weak_rescue_args, &mut self.weak_rescue_quads);
                    expand_quads_before_decode_if_requested(
                        weak_rescue_args,
                        &mut self.weak_rescue_quads,
                    );
                }
                if !weak_rescue_hole_skip_full && !self.weak_rescue_quads.items.is_empty() {
                    self.weak_rescue_detections.items.clear();
                    self.decoder.apply_into(
                        DecodeQuadsArgs {
                            frame: self.src.as_frame(),
                            quads: &self.weak_rescue_quads,
                        },
                        &mut self.weak_rescue_detections,
                    )?;
                    self.detections
                        .items
                        .extend(self.weak_rescue_detections.items.iter().copied());
                    if weak_rescue_args.tile_roi_proposal {
                        postprocess_detections_for_rescue_trigger(
                            weak_rescue_args,
                            &self.raw_frame,
                            &mut self.detections,
                        );
                    }
                    self.component_rois
                        .extend(self.weak_rescue_rois.iter().copied());
                    dedupe_rois(&mut self.component_rois, self.args);
                    self.roi_quads
                        .items
                        .extend(self.weak_rescue_quads.items.iter().copied());
                    dedup_roi_quads_before_decode(self.args, &mut self.roi_quads);
                }
            }
        }
        postprocess_detections(self.args, &self.raw_frame, &mut self.detections);
        let decode_post = decode_start.elapsed();

        self.output_rois.clear();
        self.output_rois.extend(self.component_rois.iter().copied());
        self.output_rois
            .extend(self.tile_rescue_rois.iter().copied());

        Ok(RealtimeComponentPrefilterOutput {
            rois: &self.output_rois,
            quads: &self.roi_quads,
            detections: &self.detections,
            timing: RealtimeComponentPrefilterTiming {
                total: total_start.elapsed(),
                mask_prep,
                ccl_roi_select,
                roi_quads,
                decode_post,
            },
        })
    }

    pub(crate) fn materialize_threshold_mask(
        &mut self,
    ) -> Result<&MaskFrame, Box<dyn std::error::Error>> {
        let band_count = self
            .args
            .mask_row_bands
            .max(1)
            .min(self.args.height)
            .min(self.compact_high_pass_run_bands.len());
        materialize_compact_run_bands_roi(
            &self.compact_high_pass_run_bands,
            band_count,
            self.args.width,
            self.args.height,
            &mut self.mask,
            FrameRoi {
                x: 0,
                y: 0,
                width: self.args.width as u32,
                height: self.args.height as u32,
            },
        )?;
        Ok(&self.mask)
    }
}

#[allow(dead_code)]
fn realtime_standard_args(width: usize, height: usize, dictionary: ArucoDictionaryKind) -> Args {
    Args {
        width,
        height,
        dictionary,
        luma_preprocess: LumaPreprocess::None,
        max_frames: None,
        roi_ccl: RoiCcl::RunLength,
        compare_full: false,
        compare_block2x2: false,
        compare_block_decision_tree: false,
        compare_bbox_decode: false,
        component_bbox_quads: false,
        component_bbox_predecode_skip_rois: false,
        component_bbox_predecode_gate_only: false,
        component_bbox_predecode_rescue_only: false,
        component_bbox_predecode_skip_min_area: 0,
        run_boundary_predecode_skip_rois: false,
        run_boundary_postdecode_rescue_rois: true,
        run_boundary_postdecode_rescue_min_rois_after_two_detections: 4,
        disable_weak_rescue: false,
        weak_rescue_component_boundary_quads: false,
        weak_rescue_component_boundary_extrema: false,
        weak_rescue_component_boundary_line_fit: false,
        weak_rescue_component_boundary_merge_detections: false,
        weak_rescue_component_boundary_skip_full_min_detections: 0,
        weak_rescue_component_bbox_quads: false,
        weak_rescue_component_bbox_skip_full_min_detections: 0,
        weak_rescue_component_project_quads: false,
        weak_rescue_component_project_trace_rois: false,
        weak_rescue_component_project_multi: false,
        weak_rescue_component_project_x100: 150,
        weak_rescue_component_project_skip_full_min_detections: 0,
        weak_rescue_component_perimeter_quads: false,
        weak_rescue_component_perimeter_multi: false,
        weak_rescue_component_perimeter_skip_full_min_detections: 0,
        weak_rescue_component_pca_quads: false,
        weak_rescue_component_pca_multi: false,
        weak_rescue_component_pca_skip_full_min_detections: 0,
        weak_rescue_component_grid_quads: false,
        weak_rescue_component_grid_multi: false,
        weak_rescue_component_grid_skip_full_min_detections: 0,
        weak_rescue_component_lattice_quads: false,
        weak_rescue_component_lattice_multi: false,
        weak_rescue_component_lattice_preset: 0,
        weak_rescue_component_lattice_skip_full_min_detections: 0,
        weak_rescue_component_neighbor_project_quads: false,
        weak_rescue_component_neighbor_project_multi: false,
        weak_rescue_component_neighbor_project_x100: 150,
        weak_rescue_component_neighbor_project_skip_full_min_detections: 0,
        weak_rescue_detection_lattice_quads: false,
        weak_rescue_detection_lattice_iterations: 1,
        weak_rescue_detection_lattice_max_quads: 96,
        weak_rescue_disable_tile_proposal: false,
        weak_rescue_force_tile_proposal: false,
        weak_rescue_sparse_tile_default_proposal: true,
        weak_rescue_low_evidence_default_proposal: true,
        weak_rescue_missing_tile_proposal: false,
        weak_rescue_sparse_tile_merge_gap: None,
        weak_rescue_low_evidence_merge_gap: None,
        weak_rescue_mask_radius: None,
        weak_rescue_mask_offset: None,
        weak_rescue_quad_proposal_mode: None,
        weak_rescue_disable_merge: false,
        weak_rescue_merge_gap: None,
        weak_rescue_edge_tile_proposal: false,
        weak_rescue_max_component_roi_area_percent: 0,
        weak_rescue_hole_quads: false,
        weak_rescue_hole_project_x100: 140,
        weak_rescue_hole_project_multi: false,
        weak_rescue_hole_extrema_quads: false,
        weak_rescue_inverse_contour_quads: false,
        weak_rescue_hole_min_side: 18,
        weak_rescue_hole_min_area: 200,
        weak_rescue_hole_max_area: 240_000,
        weak_rescue_hole_min_extent_percent: 20,
        weak_rescue_hole_max_extent_percent: 98,
        weak_rescue_hole_max_aspect_x100: 260,
        weak_rescue_hole_skip_full_min_detections: 0,
        weak_rescue_hole_source_normal: false,
        weak_rescue_hole_rois: false,
        weak_rescue_hole_cluster_quads: false,
        weak_rescue_hole_cluster_gap: 32,
        weak_rescue_hole_cluster_max_area: 80_000,
        weak_rescue_split_full_roi: false,
        weak_rescue_split_full_roi_overlap: 96,
        weak_rescue_split_full_roi_tile_width: 0,
        weak_rescue_split_full_roi_tile_height: 0,
        weak_rescue_split_full_roi_min_area: 240_000,
        weak_rescue_skip_sparse_full_when_roi_only_unchanged: false,
        weak_rescue_trim_frame_rois: false,
        weak_rescue_trim_edge_rois: false,
        weak_rescue_trim_row_density_x1000: 25,
        weak_rescue_trim_col_density_x1000: 25,
        weak_rescue_trim_row_edges: 4,
        weak_rescue_trim_col_edges: 4,
        weak_rescue_trim_pad: 32,
        component_bbox_fallback_quads: false,
        component_bbox_fallback_rescue_only: false,
        min_width: 25,
        min_height: 18,
        max_width: None,
        max_height: None,
        min_area: 380,
        max_area: u32::MAX,
        min_extent_percent: 22,
        rescue_min_extent_percent: Some(20),
        rescue_min_side: 60,
        rescue_min_area: 1600,
        max_extent_percent: 90,
        min_aspect_x100: 0,
        max_aspect_x100: 240,
        max_rois: usize::MAX,
        disable_component_prefilter: false,
        ccl_bands: 4,
        roi_pad: 0,
        roi_pad_max: 0,
        roi_pad_divisor: 8,
        rescue_roi_pad: None,
        rescue_roi_pad_max: None,
        rescue_roi_pad_divisor: None,
        final_roi_pad: 0,
        final_roi_pad_max: 0,
        final_roi_pad_divisor: 8,
        fragment_roi_gap: 0,
        fragment_roi_min_side: 24,
        fragment_roi_min_area: 300,
        fragment_roi_min_extent_percent: 12,
        fragment_roi_max_extent_percent: 24,
        fragment_roi_min_fragments: 2,
        fragment_roi_cluster_min_side: 70,
        fragment_roi_cluster_min_area: 4000,
        fragment_roi_cluster_max_aspect_x100: 220,
        fragment_roi_project_x100: 0,
        fragment_roi_project_min_area: 450,
        fragment_roi_project_min_side: 32,
        fragment_quad_project_x100: 0,
        fragment_quad_project_min_area: 450,
        fragment_quad_project_min_side: 32,
        bright_roi: false,
        bright_roi_single_pass: false,
        bright_roi_offset: 12,
        bright_roi_fixed_threshold: None,
        bright_roi_min_side: 58,
        bright_roi_min_area: 1800,
        bright_roi_max_area: 160_000,
        bright_roi_min_extent_percent: 35,
        bright_roi_max_extent_percent: 98,
        bright_roi_max_aspect_x100: 200,
        bright_roi_pad: 8,
        bright_roi_max_overlap_area_ratio_x100: 220,
        bright_roi_deferred: false,
        bright_roi_trigger_max_detections: None,
        bright_roi_trigger_min_prefiltered: None,
        merge_gap: 0,
        roi_merge_max_bloat_x100: 0,
        large_roi_split_area: 0,
        large_roi_split_tile: 192,
        large_roi_split_pad: 24,
        large_roi_split_no_merge: false,
        mask_row_bands: 2,
        mask_split_y: Some(376),
        mask_radius: 5,
        mask_offset: 9,
        fixed_threshold: 128,
        roi_mask_radius: None,
        roi_mask_offset: None,
        roi_mask_mode: RoiMaskMode::Selected,
        roi_fill: RoiFill::None,
        roi_fill_min_area: 0,
        roi_fill_max_area: 0,
        mask_cleanup: MaskCleanup::None,
        cleanup_max_area: 1,
        mask_mode: MaskMode::BoxLocalHighPass,
        binary_path: BinaryPath::CompactRuns,
        run_bands_direct: true,
        ccl_parallel_bands: false,
        ccl_row_merge_gap: 0,
        ccl_min_run_width: 0,
        ccl_run_dilate_x: 0,
        ccl_prune_isolated_run_width: 0,
        ccl_prune_isolated_run_gap: 1,
        ccl_tile_preclip: false,
        ccl_tile_width: 32,
        ccl_tile_height: 8,
        ccl_tile_pad: 24,
        tile_roi_proposal: false,
        tile_roi_width: 32,
        tile_roi_height: 8,
        tile_roi_pad: 64,
        tile_roi_min_pixels: 1,
        tile_roi_min_rows: 1,
        tile_roi_max_density_percent: 100,
        tile_roi_connect4: false,
        tile_roi_split_area: 40_000,
        tile_roi_split_width: 256,
        tile_roi_split_height: 160,
        aux_tile_roi: false,
        aux_tile_missing_only: true,
        aux_tile_mask_radius: None,
        aux_tile_mask_offset: None,
        aux_tile_trace_aux_mask: true,
        aux_merge_runs: false,
        aux_merge_run_gap: 0,
        direct_hole_quads: false,
        direct_hole_cluster_rois: false,
        horizontal_edge_rois: false,
        horizontal_edge_min_run: 24,
        horizontal_edge_max_run: 240,
        horizontal_edge_pad: 12,
        horizontal_edge_x_slop: 16,
        horizontal_edge_max_rois: 512,
        luma_tile_rois: false,
        luma_tile_width: 16,
        luma_tile_height: 16,
        luma_tile_local_radius: 2,
        luma_tile_dark_delta: 6,
        luma_tile_min_contrast: 18,
        luma_tile_dilate: 1,
        luma_tile_min_tiles: 2,
        luma_tile_min_side: 24,
        luma_tile_pad: 24,
        luma_tile_max_rois: 512,
        tile_roi_rescue: false,
        tile_roi_rescue_min_rois: 16,
        tile_roi_rescue_min_rois_min_area: 70_000,
        tile_roi_rescue_max_rois: 1,
        tile_roi_rescue_max_normal_roi_area: 5_000,
        tile_roi_rescue_band_min_rois: 10,
        tile_roi_rescue_band_max_rois: 10,
        tile_roi_rescue_band_min_area: 20_000,
        tile_roi_rescue_band_max_area: 30_000,
        tile_roi_rescue_band_max_single_roi_area: 4_000,
        tile_roi_rescue_alt_band_min_rois: 2,
        tile_roi_rescue_alt_band_max_rois: 2,
        tile_roi_rescue_alt_band_min_area: 3_000,
        tile_roi_rescue_alt_band_max_area: 9_000,
        tile_roi_rescue_alt_band_max_single_roi_area: 5_000,
        tile_roi_rescue_mask_radius: Some(11),
        tile_roi_rescue_mask_offset: Some(2),
        roi_contour_algorithm:
            eidos_contour::ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
        roi_contour_hierarchy: false,
        quad_dp_fraction_x1000: 50,
        quad_dp_min_x100: 100,
        quad_hull_max_roi_area: 0,
        quad_hull_min_points: 8,
        quad_hull_skip_if_dp_quads_ge: 0,
        quad_single_trace_plus_hull: false,
        quad_preserve_contour_points: false,
        quad_proposal_mode: QuadProposalMode::DouglasPeuckerFallbackRunBoundaryHullDp,
        fallback_extrema_min_roi_area: 0,
        roi_report_mode: RoiReportMode::FastNoReport,
        roi_timing_diagnostics: false,
        roi_quads_parallel: cfg!(feature = "rayon"),
        roi_quads_local_mask: true,
        roi_quad_workers: 2,
        roi_quads_parallel_min_count: 0,
        roi_quads_parallel_min_area: 0,
        decode_threshold: 128,
        decode_sample_mode: BitGridSampleMode::Mean3x3BestHamming,
        decode_corrections: None,
        decode_border_bits: 1,
        decode_quad_expand_x1000: 0,
        detection_dedup_center_px: 20.0,
        detection_dedup_area_ratio_x100: 40,
        detection_dedup_corner_px: 40.0,
        detection_dedup_prefer_first: true,
        detection_dedup_quality: false,
        detection_min_id: None,
        detection_max_id: None,
        detection_edge_margin_px: 4,
        detection_corners_top_left: true,
        detection_refine_edges: false,
        detection_refine_outermost: false,
        detection_refine_closest_strong: false,
        detection_refine_side_offset: false,
        detection_refine_corners_local: false,
        detection_refine_search_px: 16,
        detection_refine_grid: false,
        detection_refine_border: false,
        predecode_refine_edges: false,
        detection_refine_border_mean_min: 80,
        detection_refine_border_max_scale_x100: 130,
        detection_max_hamming: None,
        detection_max_border_mean: None,
        detection_min_grid_score_x100: None,
        detection_output_expand_x1000: 0,
        require_production_comparable: false,
        rayon_threads: if cfg!(feature = "rayon") {
            Some(2)
        } else {
            None
        },
        total_only: false,
        total_stage_timing: false,
        total_deep_stage_timing: false,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum WeakRescueKind {
    SparseWideSheet,
    NearlyCompleteSheet,
    TileRoiSheet,
    SparseTileRoiSheet,
    LowEvidenceLowContrastBoard,
    ManyFragment,
    PartialSheet,
    CloseOrDimCluster,
    DimLowOffsetCluster,
    LowEvidenceDimFrame,
    LowEvidenceBrightBoard,
    BrightBoardCluster,
    CloseCrop,
    LargeCloseCrop,
    FragmentedSheet,
}

impl WeakRescueKind {
    const ALL: [Self; 15] = [
        Self::SparseWideSheet,
        Self::NearlyCompleteSheet,
        Self::TileRoiSheet,
        Self::SparseTileRoiSheet,
        Self::LowEvidenceLowContrastBoard,
        Self::ManyFragment,
        Self::PartialSheet,
        Self::CloseOrDimCluster,
        Self::DimLowOffsetCluster,
        Self::LowEvidenceDimFrame,
        Self::LowEvidenceBrightBoard,
        Self::BrightBoardCluster,
        Self::CloseCrop,
        Self::LargeCloseCrop,
        Self::FragmentedSheet,
    ];

    fn index(self) -> usize {
        Self::ALL
            .iter()
            .position(|kind| *kind == self)
            .map(|index| index + 1)
            .unwrap_or(0)
    }

    fn name(self) -> &'static str {
        match self {
            Self::SparseWideSheet => "sparse_wide_sheet",
            Self::NearlyCompleteSheet => "nearly_complete_sheet",
            Self::TileRoiSheet => "tile_roi_sheet",
            Self::SparseTileRoiSheet => "sparse_tile_roi_sheet",
            Self::LowEvidenceLowContrastBoard => "low_evidence_low_contrast_board",
            Self::ManyFragment => "many_fragment",
            Self::PartialSheet => "partial_sheet",
            Self::CloseOrDimCluster => "close_or_dim_cluster",
            Self::DimLowOffsetCluster => "dim_low_offset_cluster",
            Self::LowEvidenceDimFrame => "low_evidence_dim_frame",
            Self::LowEvidenceBrightBoard => "low_evidence_bright_board",
            Self::BrightBoardCluster => "bright_board_cluster",
            Self::CloseCrop => "close_crop",
            Self::LargeCloseCrop => "large_close_crop",
            Self::FragmentedSheet => "fragmented_sheet",
        }
    }
}

#[derive(Clone, Copy)]
struct WeakRescuePlan {
    args: Args,
    kind: WeakRescueKind,
}

fn weak_rescue_plan(args: Args, kind: WeakRescueKind) -> WeakRescuePlan {
    WeakRescuePlan { args, kind }
}

fn realtime_weak_rescue_should_trigger(
    args: Args,
    gray: &[u8],
    detections: usize,
    normal_rois: &[FrameRoi],
) -> Option<Args> {
    realtime_weak_rescue_plan(args, gray, detections, normal_rois).map(|plan| plan.args)
}

fn realtime_weak_rescue_plan(
    args: Args,
    gray: &[u8],
    detections: usize,
    normal_rois: &[FrameRoi],
) -> Option<WeakRescuePlan> {
    let roi_count = normal_rois.len();
    let max_roi_area = roi_max_area(normal_rois);
    let area_sum = roi_area_sum(normal_rois);
    let fragmented_sheet_max_roi_area = scaled_frame_area_threshold(args, 4_500);
    let fragmented_sheet_min_area = scaled_frame_area_threshold(args, 20_000);
    let close_crop_min_roi_area = scaled_frame_area_threshold(args, 5_000);

    let fragmented_sheet_under_detected = detections <= 24
        && roi_count >= 24
        && max_roi_area <= fragmented_sheet_max_roi_area
        && area_sum >= fragmented_sheet_min_area
        && rois_span_frame_fraction(args, normal_rois, 55, 40);
    let close_crop_under_detected =
        detections < 9 && (4..=8).contains(&roi_count) && max_roi_area >= close_crop_min_roi_area;
    let large_close_crop_under_detected =
        detections <= 2 && roi_count >= 12 && max_roi_area >= close_crop_min_roi_area;
    let partial_sheet_candidate = detections < 25
        && roi_count >= 8
        && area_sum >= scaled_frame_area_threshold(args, 8_000)
        && rois_span_frame_fraction(args, normal_rois, 25, 20);
    let close_or_dim_cluster_candidate = detections < 9
        && roi_count >= 3
        && area_sum >= scaled_frame_area_threshold(args, 9_000)
        && max_roi_area >= scaled_frame_area_threshold(args, 2_500);
    let dim_low_offset_cluster_candidate = detections < 9
        && roi_count >= 2
        && area_sum >= scaled_frame_area_threshold(args, 3_000)
        && max_roi_area >= scaled_frame_area_threshold(args, 1_500);
    let low_evidence_dim_frame_candidate = detections == 0 && roi_count <= 2;
    let low_evidence_bright_board_candidate =
        detections <= 2 && roi_count <= 2 && area_sum >= scaled_frame_area_threshold(args, 1_800);
    let bright_board_cluster_candidate = detections <= 4
        && (3..=6).contains(&roi_count)
        && area_sum >= scaled_frame_area_threshold(args, 4_000);
    let many_fragment_under_detected =
        detections < 5 && roi_count >= 18 && area_sum >= scaled_frame_area_threshold(args, 8_000);
    let tile_roi_sheet_candidate = (4..15).contains(&detections)
        && roi_count >= 8
        && area_sum >= scaled_frame_area_threshold(args, 8_000);
    let tile_roi_sheet_spans_frame =
        tile_roi_sheet_candidate && rois_span_frame_fraction(args, normal_rois, 20, 15);
    let sparse_tile_roi_sheet_candidate = detections < 3
        && (3..8).contains(&roi_count)
        && area_sum >= scaled_frame_area_threshold(args, 2_500)
        && (detections == 0 || area_sum >= scaled_native_area_threshold(args, 18_000));
    let low_evidence_low_contrast_board_candidate = detections <= 1 && roi_count <= 2;
    let needs_luma_gate = partial_sheet_candidate
        || close_or_dim_cluster_candidate
        || dim_low_offset_cluster_candidate
        || low_evidence_dim_frame_candidate
        || low_evidence_bright_board_candidate
        || bright_board_cluster_candidate
        || tile_roi_sheet_candidate
        || sparse_tile_roi_sheet_candidate
        || low_evidence_low_contrast_board_candidate;
    let luma_stats = needs_luma_gate
        .then(|| sample_frame_luma_stats(args, gray))
        .flatten();
    let dim_or_close_luma = luma_stats.is_some_and(frame_luma_stats_suggests_dim_or_close_tag);
    let bright_board_luma = luma_stats.is_some_and(frame_luma_stats_suggests_bright_board_tag);
    let mixed_contrast_luma = luma_stats.is_some_and(frame_luma_stats_suggests_mixed_contrast_tag);
    let dim_board_luma = luma_stats.is_some_and(frame_luma_stats_suggests_dim_board_tag);
    let low_contrast_board_luma =
        luma_stats.is_some_and(frame_luma_stats_suggests_low_contrast_board_tag);
    let board_rescue_luma = dim_or_close_luma
        || bright_board_luma
        || mixed_contrast_luma
        || dim_board_luma
        || low_contrast_board_luma;
    let partial_sheet_under_detected = partial_sheet_candidate && dim_or_close_luma;
    let close_or_dim_cluster_under_detected =
        close_or_dim_cluster_candidate && (dim_or_close_luma || mixed_contrast_luma);
    let dim_low_offset_cluster_under_detected =
        dim_low_offset_cluster_candidate && dim_or_close_luma;
    let low_evidence_dim_frame_under_detected =
        low_evidence_dim_frame_candidate && dim_or_close_luma;
    let low_evidence_bright_board_under_detected =
        low_evidence_bright_board_candidate && bright_board_luma;
    let bright_board_cluster_under_detected = bright_board_cluster_candidate
        && luma_stats.is_some_and(frame_luma_stats_suggests_strong_bright_board_tag);
    let tile_roi_sheet_under_detected = tile_roi_sheet_candidate
        && (tile_roi_sheet_spans_frame
            || mixed_contrast_luma
            || dim_board_luma
            || low_contrast_board_luma)
        && board_rescue_luma;
    let sparse_tile_roi_sheet_under_detected = sparse_tile_roi_sheet_candidate && board_rescue_luma;
    let low_evidence_low_contrast_board_under_detected =
        low_evidence_low_contrast_board_candidate && board_rescue_luma;
    let sparse_wide_sheet_under_detected =
        realtime_sparse_wide_sheet_under_detected(args, detections, normal_rois);
    let nearly_complete_sheet_under_detected = (27..30).contains(&detections)
        && roi_count >= 25
        && rois_span_rescue_sheet(args, normal_rois);

    if std::env::var_os("EIDOS_WEAK_RESCUE_DEBUG").is_some() {
        eprintln!(
            "weak_rescue_probe detections={} roi_count={} area_sum={} max_roi_area={} close_min={} fragmented={} many_fragment={} partial={} close={} large_close={} close_dim={} dim_low_offset={} low_evidence_dim={} bright_board={} bright_cluster={} tile_sheet={} sparse_tile_sheet={} low_evidence_low_contrast={} sparse={} nearly={}",
            detections,
            roi_count,
            area_sum,
            max_roi_area,
            close_crop_min_roi_area,
            fragmented_sheet_under_detected,
            many_fragment_under_detected,
            partial_sheet_under_detected,
            close_crop_under_detected,
            large_close_crop_under_detected,
            close_or_dim_cluster_under_detected,
            dim_low_offset_cluster_under_detected,
            low_evidence_dim_frame_under_detected,
            low_evidence_bright_board_under_detected,
            bright_board_cluster_under_detected,
            tile_roi_sheet_under_detected,
            sparse_tile_roi_sheet_under_detected,
            low_evidence_low_contrast_board_under_detected,
            sparse_wide_sheet_under_detected,
            nearly_complete_sheet_under_detected
        );
    }

    if sparse_wide_sheet_under_detected {
        let mut rescue = realtime_default_weak_rescue_args(args);
        rescue.mask_radius = 11;
        rescue.mask_offset = -2;
        return Some(weak_rescue_plan(rescue, WeakRescueKind::SparseWideSheet));
    }

    if nearly_complete_sheet_under_detected {
        let mut rescue = realtime_default_weak_rescue_args(args);
        rescue.mask_radius = 15;
        rescue.mask_offset = 4;
        rescue.merge_gap = args.merge_gap;
        return Some(weak_rescue_plan(
            rescue,
            WeakRescueKind::NearlyCompleteSheet,
        ));
    }

    if tile_roi_sheet_under_detected {
        return Some(weak_rescue_plan(
            realtime_tile_proposal_weak_rescue_args(args),
            WeakRescueKind::TileRoiSheet,
        ));
    }

    if sparse_tile_roi_sheet_under_detected {
        let mut rescue = if args.weak_rescue_force_tile_proposal {
            realtime_tile_proposal_weak_rescue_args(args)
        } else if args.weak_rescue_sparse_tile_default_proposal {
            realtime_default_weak_rescue_args(args)
        } else {
            realtime_tile_proposal_weak_rescue_args(args)
        };
        if let Some(merge_gap) = args.weak_rescue_sparse_tile_merge_gap {
            rescue.merge_gap = merge_gap;
        }
        return Some(weak_rescue_plan(rescue, WeakRescueKind::SparseTileRoiSheet));
    }

    if low_evidence_low_contrast_board_under_detected {
        let mut rescue = if args.weak_rescue_force_tile_proposal {
            realtime_tile_proposal_weak_rescue_args(args)
        } else if args.weak_rescue_low_evidence_default_proposal {
            realtime_default_weak_rescue_args(args)
        } else {
            realtime_tile_proposal_weak_rescue_args(args)
        };
        if let Some(merge_gap) = args.weak_rescue_low_evidence_merge_gap {
            rescue.merge_gap = merge_gap;
        }
        return Some(weak_rescue_plan(
            rescue,
            WeakRescueKind::LowEvidenceLowContrastBoard,
        ));
    }

    if many_fragment_under_detected {
        return Some(weak_rescue_plan(
            realtime_low_offset_weak_rescue_args(args),
            WeakRescueKind::ManyFragment,
        ));
    }

    if partial_sheet_under_detected {
        return Some(weak_rescue_plan(
            realtime_default_weak_rescue_args(args),
            WeakRescueKind::PartialSheet,
        ));
    }

    if close_or_dim_cluster_under_detected {
        return Some(weak_rescue_plan(
            realtime_default_weak_rescue_args(args),
            WeakRescueKind::CloseOrDimCluster,
        ));
    }

    if dim_low_offset_cluster_under_detected {
        return Some(weak_rescue_plan(
            realtime_low_offset_weak_rescue_args(args),
            WeakRescueKind::DimLowOffsetCluster,
        ));
    }

    if low_evidence_dim_frame_under_detected {
        return Some(weak_rescue_plan(
            realtime_default_weak_rescue_args(args),
            WeakRescueKind::LowEvidenceDimFrame,
        ));
    }

    if low_evidence_bright_board_under_detected {
        let mut rescue = realtime_default_weak_rescue_args(args);
        if detections == 0 {
            rescue.mask_radius = 11;
            rescue.mask_offset = -2;
        }
        return Some(weak_rescue_plan(
            rescue,
            WeakRescueKind::LowEvidenceBrightBoard,
        ));
    }

    if bright_board_cluster_under_detected {
        let mut rescue = realtime_default_weak_rescue_args(args);
        rescue.mask_radius = 11;
        rescue.mask_offset = -2;
        return Some(weak_rescue_plan(rescue, WeakRescueKind::BrightBoardCluster));
    }

    if close_crop_under_detected {
        let mut rescue = realtime_default_weak_rescue_args(args);
        rescue.mask_radius = 7;
        rescue.mask_offset = 3;
        return Some(weak_rescue_plan(rescue, WeakRescueKind::CloseCrop));
    }

    if large_close_crop_under_detected {
        let mut rescue = realtime_default_weak_rescue_args(args);
        rescue.mask_radius = 7;
        rescue.mask_offset = 3;
        return Some(weak_rescue_plan(rescue, WeakRescueKind::LargeCloseCrop));
    }

    if fragmented_sheet_under_detected {
        return Some(weak_rescue_plan(
            realtime_default_weak_rescue_args(args),
            WeakRescueKind::FragmentedSheet,
        ));
    }

    None
}

fn realtime_sparse_wide_sheet_under_detected(
    args: Args,
    detections: usize,
    normal_rois: &[FrameRoi],
) -> bool {
    let roi_count = normal_rois.len();
    let area_sum = roi_area_sum(normal_rois);
    let sparse_sheet_max_area = scaled_native_area_threshold(args, 90_000);
    detections == 0
        && (2..=12).contains(&roi_count)
        && area_sum <= sparse_sheet_max_area
        && rois_span_frame_fraction(args, normal_rois, 80, 70)
}

fn weak_rescue_roi_only_should_skip_full(
    args: Args,
    weak_rescue_kind: WeakRescueKind,
    gray: &[u8],
    before_detections: usize,
    after_detections: usize,
    roi_only_detection_count: usize,
    normal_rois: &[FrameRoi],
) -> bool {
    if after_detections != before_detections {
        return false;
    }
    if args.weak_rescue_skip_sparse_full_when_roi_only_unchanged
        && before_detections > 0
        && roi_only_detection_count == 0
        && weak_rescue_kind == WeakRescueKind::SparseTileRoiSheet
    {
        return true;
    }
    if weak_rescue_duplicate_roi_only_can_skip_full(args, before_detections, normal_rois) {
        return true;
    }
    weak_rescue_sparse_tile_roi_only_can_skip_full(
        args,
        weak_rescue_kind,
        gray,
        before_detections,
        normal_rois,
    )
}

fn weak_rescue_sparse_tile_roi_only_can_skip_full(
    args: Args,
    weak_rescue_kind: WeakRescueKind,
    gray: &[u8],
    detections: usize,
    normal_rois: &[FrameRoi],
) -> bool {
    if weak_rescue_kind != WeakRescueKind::SparseTileRoiSheet || detections > 2 {
        return false;
    }
    let roi_count = normal_rois.len();
    if !(3..=8).contains(&roi_count) {
        return false;
    }
    let area_sum = roi_area_sum(normal_rois);
    let max_roi_area = roi_max_area(normal_rois);
    if area_sum > scaled_native_area_threshold(args, 45_000)
        || max_roi_area > scaled_frame_area_threshold(args, 12_000)
        || rois_span_frame_fraction(args, normal_rois, 80, 70)
    {
        return false;
    }

    let Some(luma_stats) = sample_frame_luma_stats(args, gray) else {
        return false;
    };
    !frame_luma_stats_suggests_dim_or_close_tag(luma_stats)
        && !frame_luma_stats_suggests_dim_board_tag(luma_stats)
}

fn weak_rescue_run_boundary_only_candidate(
    args: Args,
    detections: usize,
    normal_rois: &[FrameRoi],
    weak_rescue_args: Args,
) -> bool {
    if !weak_rescue_args.tile_roi_proposal || detections > 1 {
        return false;
    }
    let roi_count = normal_rois.len();
    if !(5..=8).contains(&roi_count) {
        return false;
    }
    let area_sum = roi_area_sum(normal_rois);
    let max_roi_area = roi_max_area(normal_rois);
    area_sum >= scaled_frame_area_threshold(args, 9_000)
        && area_sum <= scaled_frame_area_threshold(args, 18_500)
        && max_roi_area <= scaled_frame_area_threshold(args, 8_500)
        && !rois_span_frame_fraction(args, normal_rois, 45, 45)
}

fn weak_rescue_duplicate_roi_only_can_skip_full(
    args: Args,
    detections: usize,
    normal_rois: &[FrameRoi],
) -> bool {
    if detections == 0 || detections > 3 {
        return false;
    }
    let roi_count = normal_rois.len();
    let area_sum = roi_area_sum(normal_rois);
    let max_roi_area = roi_max_area(normal_rois);
    roi_count >= 8
        && area_sum >= scaled_frame_area_threshold(args, 9_000)
        && area_sum <= scaled_frame_area_threshold(args, 22_000)
        && max_roi_area >= scaled_frame_area_threshold(args, 2_500)
}

fn frame_luma_suggests_dim_or_close_tag(args: Args, gray: &[u8]) -> bool {
    sample_frame_luma_stats(args, gray).is_some_and(frame_luma_stats_suggests_dim_or_close_tag)
}

fn frame_luma_stats_suggests_dim_or_close_tag(stats: FrameLumaStats) -> bool {
    (stats.dark_x1000 >= 200 && stats.bright_x1000 <= 60)
        || stats.dark_x1000 >= 520
        || stats.mean <= 70
}

fn frame_luma_suggests_bright_board_tag(args: Args, gray: &[u8]) -> bool {
    sample_frame_luma_stats(args, gray).is_some_and(frame_luma_stats_suggests_bright_board_tag)
}

fn frame_luma_stats_suggests_bright_board_tag(stats: FrameLumaStats) -> bool {
    stats.bright_x1000 >= 120 && stats.dark_x1000 <= 105 && stats.variance >= 35 * 35
}

fn frame_luma_suggests_strong_bright_board_tag(args: Args, gray: &[u8]) -> bool {
    sample_frame_luma_stats(args, gray)
        .is_some_and(frame_luma_stats_suggests_strong_bright_board_tag)
}

fn frame_luma_stats_suggests_strong_bright_board_tag(stats: FrameLumaStats) -> bool {
    stats.bright_x1000 >= 300 && stats.dark_x1000 <= 120 && stats.variance >= 35 * 35
}

fn frame_luma_suggests_mixed_contrast_tag(args: Args, gray: &[u8]) -> bool {
    sample_frame_luma_stats(args, gray).is_some_and(frame_luma_stats_suggests_mixed_contrast_tag)
}

fn frame_luma_stats_suggests_mixed_contrast_tag(stats: FrameLumaStats) -> bool {
    stats.dark_x1000 >= 180 && stats.bright_x1000 >= 80 && stats.variance >= 35 * 35
}

fn frame_luma_suggests_dim_board_tag(args: Args, gray: &[u8]) -> bool {
    sample_frame_luma_stats(args, gray).is_some_and(frame_luma_stats_suggests_dim_board_tag)
}

fn frame_luma_stats_suggests_dim_board_tag(stats: FrameLumaStats) -> bool {
    stats.dark_x1000 >= 300 && stats.bright_x1000 <= 110 && stats.variance >= 30 * 30
}

fn frame_luma_suggests_low_contrast_board_tag(args: Args, gray: &[u8]) -> bool {
    sample_frame_luma_stats(args, gray)
        .is_some_and(frame_luma_stats_suggests_low_contrast_board_tag)
}

fn frame_luma_stats_suggests_low_contrast_board_tag(stats: FrameLumaStats) -> bool {
    stats.mean >= 90
        && stats.mean <= 150
        && stats.dark_x1000 >= 80
        && stats.dark_x1000 <= 260
        && stats.bright_x1000 <= 90
        && stats.variance >= 25 * 25
        && stats.variance <= 45 * 45
}

#[derive(Clone, Copy)]
struct FrameLumaStats {
    mean: usize,
    variance: usize,
    dark_x1000: usize,
    bright_x1000: usize,
}

fn sample_frame_luma_stats(args: Args, gray: &[u8]) -> Option<FrameLumaStats> {
    let pixels = args.width.saturating_mul(args.height);
    if pixels == 0 || gray.len() < pixels {
        return None;
    }

    let step = (pixels / 20_000).max(1);
    let mut count = 0usize;
    let mut sum = 0usize;
    let mut sum_squares = 0usize;
    let mut dark = 0usize;
    let mut bright = 0usize;
    for index in (0..pixels).step_by(step) {
        let value = gray[index] as usize;
        count += 1;
        sum += value;
        sum_squares += value * value;
        dark += usize::from(value < 80);
        bright += usize::from(value > 180);
    }
    if count == 0 {
        return None;
    }

    let mean = sum / count;
    let mean_square = sum_squares / count;
    let variance = mean_square.saturating_sub(mean * mean);
    let dark_x1000 = dark.saturating_mul(1000) / count;
    let bright_x1000 = bright.saturating_mul(1000) / count;
    Some(FrameLumaStats {
        mean,
        variance,
        dark_x1000,
        bright_x1000,
    })
}

fn realtime_should_defer_low_res_tile_rescue(_args: Args, _normal_rois: usize) -> bool {
    false
}

fn realtime_default_weak_rescue_args(args: Args) -> Args {
    let mut rescue = args;
    rescue.mask_radius = args.weak_rescue_mask_radius.unwrap_or(15);
    rescue.mask_offset = args.weak_rescue_mask_offset.unwrap_or(1);
    if let Some(mode) = args.weak_rescue_quad_proposal_mode {
        rescue.quad_proposal_mode = mode;
    }
    rescue.merge_gap = rescue
        .merge_gap
        .max(scaled_frame_side_threshold(rescue, 24) as u32);
    if args.weak_rescue_disable_merge {
        rescue.merge_gap = args.merge_gap;
    }
    if let Some(merge_gap) = args.weak_rescue_merge_gap {
        rescue.merge_gap = merge_gap;
    }
    rescue.tile_roi_rescue = false;
    rescue.tile_roi_rescue_min_rois = usize::MAX;
    rescue.roi_quads_parallel = args.roi_quads_parallel;
    rescue
}

fn realtime_tile_proposal_weak_rescue_args(args: Args) -> Args {
    if args.weak_rescue_disable_tile_proposal {
        return realtime_default_weak_rescue_args(args);
    }

    let mut rescue = realtime_default_weak_rescue_args(args);
    rescue.mask_radius = 15;
    rescue.mask_offset = 4;
    rescue.tile_roi_proposal = true;
    rescue.ccl_run_dilate_x = 0;
    rescue.tile_roi_connect4 = true;
    rescue.large_roi_split_area = rescue.large_roi_split_area.max(40_000);
    rescue.tile_roi_rescue = false;
    rescue.tile_roi_rescue_min_rois = usize::MAX;
    rescue.detection_dedup_center_px = rescue.detection_dedup_center_px.max(50.0);
    rescue.detection_dedup_corner_px = rescue.detection_dedup_corner_px.max(50.0);
    rescue.detection_dedup_quality = true;
    rescue
}

fn realtime_low_offset_weak_rescue_args(args: Args) -> Args {
    let mut rescue = realtime_default_weak_rescue_args(args);
    rescue.mask_radius = 5;
    rescue.mask_offset = 0;
    rescue.merge_gap = args.merge_gap;
    rescue.tile_roi_rescue = args.tile_roi_rescue;
    rescue.tile_roi_rescue_min_rois = args.tile_roi_rescue_min_rois;
    rescue
}

fn scaled_frame_area_threshold(args: Args, base_area: usize) -> usize {
    scaled_area_threshold(args, base_area, 640, 480)
}

fn scaled_native_area_threshold(args: Args, base_area: usize) -> usize {
    scaled_area_threshold(args, base_area, 1280, 800)
}

fn scaled_area_threshold(
    args: Args,
    base_area: usize,
    base_width: usize,
    base_height: usize,
) -> usize {
    if base_area == 0 {
        return 0;
    }
    let base_frame_area = (base_width as u128).saturating_mul(base_height as u128);
    let frame_area = (args.width as u128).saturating_mul(args.height as u128);
    let scaled = (base_area as u128)
        .saturating_mul(frame_area)
        .saturating_add(base_frame_area - 1)
        / base_frame_area;
    scaled.min(usize::MAX as u128) as usize
}

fn scaled_frame_side_threshold(args: Args, base_side: usize) -> usize {
    scaled_side_threshold(args, base_side, 480)
}

fn scaled_native_side_threshold(args: Args, base_side: usize) -> usize {
    scaled_side_threshold(args, base_side, 800)
}

fn scaled_side_threshold(args: Args, base_side: usize, base_min_side: usize) -> usize {
    if base_side == 0 {
        return 0;
    }
    let base_min_side = base_min_side as u128;
    let min_side = args.width.min(args.height) as u128;
    let scaled = (base_side as u128)
        .saturating_mul(min_side)
        .saturating_add(base_min_side - 1)
        / base_min_side;
    scaled.min(usize::MAX as u128) as usize
}

fn ensure_box_high_pass_threshold_config(threshold: &mut BoxLocalHighPassThreshold, args: Args) {
    let config = BoxLocalHighPassThresholdConfig {
        radius: args.effective_roi_mask_radius(),
        dark_contrast: args.roi_mask_offset.unwrap_or(args.mask_offset),
    };
    if threshold.config() != config {
        *threshold = BoxLocalHighPassThreshold::new(config);
    }
}

fn ensure_box_high_pass_mask_threshold_config(
    threshold: &mut BoxLocalHighPassThreshold,
    args: &Args,
) {
    let config = BoxLocalHighPassThresholdConfig {
        radius: args.mask_radius,
        dark_contrast: args.mask_offset,
    };
    if threshold.config() != config {
        *threshold = BoxLocalHighPassThreshold::new(config);
    }
}

fn roi_quad_uses_alternate_compact_runs(args: Args) -> bool {
    args.roi_quads_local_mask
        && args.binary_path == BinaryPath::CompactRuns
        && args.run_bands_direct
        && args.mask_row_bands > 1
        && (args.roi_mask_radius.is_some() || args.roi_mask_offset.is_some())
}

fn roi_quad_compact_run_args(args: Args) -> Args {
    let mut roi_args = args;
    if let Some(radius) = args.roi_mask_radius {
        roi_args.mask_radius = radius;
    }
    if let Some(offset) = args.roi_mask_offset {
        roi_args.mask_offset = offset;
    }
    roi_args
}

fn aux_tile_mask_args(args: Args) -> Args {
    let mut aux_args = args;
    if let Some(radius) = args.aux_tile_mask_radius {
        aux_args.mask_radius = radius;
    }
    if let Some(offset) = args.aux_tile_mask_offset {
        aux_args.mask_offset = offset;
    }
    aux_args.tile_roi_proposal = true;
    aux_args.tile_roi_rescue = false;
    aux_args
}

fn rebuild_union_compact_run_bands(
    primary_bands: &[CompactHighPassRunBand],
    aux_bands: &[CompactHighPassRunBand],
    dst_bands: &mut [CompactHighPassRunBand],
    band_count: usize,
    merge_gap: u16,
    scratch: &mut Vec<BinaryRun>,
) -> Result<(), Box<dyn std::error::Error>> {
    let band_count = band_count
        .min(primary_bands.len())
        .min(aux_bands.len())
        .min(dst_bands.len());
    for band_index in 0..band_count {
        let (_, primary_runs, primary_row_start) = &primary_bands[band_index];
        let (_, aux_runs, aux_row_start) = &aux_bands[band_index];
        if primary_row_start != aux_row_start
            || primary_runs.width() != aux_runs.width()
            || primary_runs.height() != aux_runs.height()
        {
            return Err("aux merged run bands must match primary band geometry".into());
        }
        scratch.clear();
        append_union_compact_runs_local(primary_runs, aux_runs, merge_gap, scratch);
        let (_, dst_runs, dst_row_start) = &mut dst_bands[band_index];
        *dst_row_start = *primary_row_start;
        dst_runs.rebuild_from_sorted_binary_runs(
            primary_runs.width(),
            primary_runs.height(),
            scratch.iter().copied(),
        )?;
    }
    Ok(())
}

fn append_union_compact_runs_local(
    primary: &CompactRunImage,
    aux: &CompactRunImage,
    merge_gap: u16,
    dst: &mut Vec<BinaryRun>,
) {
    let height = primary.height().min(aux.height()) as usize;
    for y in 0..height {
        let primary_row = primary.row_runs(y as u32);
        let aux_row = aux.row_runs(y as u32);
        let mut primary_index = 0usize;
        let mut aux_index = 0usize;
        let mut current: Option<RowRun> = None;
        loop {
            let next = match (
                primary_row.get(primary_index).copied(),
                aux_row.get(aux_index).copied(),
            ) {
                (Some(primary_run), Some(aux_run)) => {
                    if primary_run.start_x <= aux_run.start_x {
                        primary_index += 1;
                        primary_run
                    } else {
                        aux_index += 1;
                        aux_run
                    }
                }
                (Some(primary_run), None) => {
                    primary_index += 1;
                    primary_run
                }
                (None, Some(aux_run)) => {
                    aux_index += 1;
                    aux_run
                }
                (None, None) => break,
            };
            if next.is_empty() {
                continue;
            }
            if let Some(run) = &mut current {
                if next.start_x <= run.end_x.saturating_add(merge_gap) {
                    run.end_x = run.end_x.max(next.end_x);
                    continue;
                }
                dst.push(BinaryRun {
                    y: y as u32,
                    start_x: run.start_x as u32,
                    end_x: run.end_x as u32,
                });
            }
            current = Some(next);
        }
        if let Some(run) = current {
            dst.push(BinaryRun {
                y: y as u32,
                start_x: run.start_x as u32,
                end_x: run.end_x as u32,
            });
        }
    }
}

struct RoiQuadParallelWorker {
    mask: MaskFrame,
    roi_high_pass_threshold: BoxLocalHighPassThreshold,
    local_mask: Vec<u8>,
    local_mask_filled_spans: Vec<(usize, usize)>,
    run_boundary_points: Vec<PointI>,
    run_boundary_hull: ConvexHullScratch,
    run_boundary_hull_points: Vec<PointI>,
    run_boundary_dp_scratch: DouglasPeuckerQuadScratch,
    quad_finder: CandidateQuadFinder,
    roi_quads: ArucoQuads,
    deep_timing: RoiQuadDeepTiming,
}

fn new_roi_quad_parallel_workers(
    args: Args,
) -> Result<Vec<RoiQuadParallelWorker>, Box<dyn std::error::Error>> {
    let worker_count = args.roi_quad_workers.max(1);
    let mut workers = Vec::with_capacity(worker_count);
    for _ in 0..worker_count {
        let mut quad_finder = CandidateQuadFinder::new_with_external_only(
            CandidateQuadFinderConfig {
                min_width: args.min_width,
                min_height: args.min_height,
                min_points: 4,
                contour_algorithm: args.roi_contour_algorithm,
                douglas_peucker_fraction_x1000: args.quad_dp_fraction_x1000,
                douglas_peucker_min_x100: args.quad_dp_min_x100,
                preserve_contour_points: args.quad_preserve_contour_points,
            },
            args.roi_contour_external_only(),
        );
        if args.roi_timing_diagnostics {
            quad_finder.set_contour_metrics_level(CvMetricsLevel::Detailed);
        }
        workers.push(RoiQuadParallelWorker {
            mask: mask_frame(args.width, args.height)?,
            roi_high_pass_threshold: BoxLocalHighPassThreshold::new(
                BoxLocalHighPassThresholdConfig {
                    radius: args.effective_roi_mask_radius(),
                    dark_contrast: args.roi_mask_offset.unwrap_or(args.mask_offset),
                },
            ),
            local_mask: Vec::new(),
            local_mask_filled_spans: Vec::new(),
            run_boundary_points: Vec::new(),
            run_boundary_hull: ConvexHullScratch::default(),
            run_boundary_hull_points: Vec::new(),
            run_boundary_dp_scratch: DouglasPeuckerQuadScratch::default(),
            quad_finder,
            roi_quads: ArucoQuads::default(),
            deep_timing: RoiQuadDeepTiming::default(),
        });
    }
    Ok(workers)
}

#[derive(Clone, Copy, Default)]
struct RoiQuadDeepTiming {
    materialize_ns: u128,
    trace_ns: u128,
    roi_count: usize,
    quad_count: usize,
    trace_roi_count: usize,
    trace_roi_area: usize,
    max_trace_roi_area: usize,
    max_roi_ns: u128,
    max_roi_area: usize,
    max_roi_quads: usize,
}

impl RoiQuadDeepTiming {
    fn clear(&mut self) {
        *self = Self::default();
    }

    fn record_roi(&mut self, materialize_ns: u128, trace_ns: u128, roi: FrameRoi, quads: usize) {
        let total = materialize_ns.saturating_add(trace_ns);
        self.materialize_ns = self.materialize_ns.saturating_add(materialize_ns);
        self.trace_ns = self.trace_ns.saturating_add(trace_ns);
        self.roi_count = self.roi_count.saturating_add(1);
        self.quad_count = self.quad_count.saturating_add(quads);
        if total > self.max_roi_ns {
            self.max_roi_ns = total;
            self.max_roi_area = roi_area(roi);
            self.max_roi_quads = quads;
        }
    }

    fn record_trace_rois(&mut self, rois: &[FrameRoi]) {
        self.trace_roi_count = self.trace_roi_count.saturating_add(rois.len());
        for roi in rois.iter().copied() {
            let area = roi_area(roi);
            self.trace_roi_area = self.trace_roi_area.saturating_add(area);
            self.max_trace_roi_area = self.max_trace_roi_area.max(area);
        }
    }

    fn merge(&mut self, other: Self) {
        self.materialize_ns = self.materialize_ns.saturating_add(other.materialize_ns);
        self.trace_ns = self.trace_ns.saturating_add(other.trace_ns);
        self.roi_count = self.roi_count.saturating_add(other.roi_count);
        self.quad_count = self.quad_count.saturating_add(other.quad_count);
        self.trace_roi_count = self.trace_roi_count.saturating_add(other.trace_roi_count);
        self.trace_roi_area = self.trace_roi_area.saturating_add(other.trace_roi_area);
        self.max_trace_roi_area = self.max_trace_roi_area.max(other.max_trace_roi_area);
        if other.max_roi_ns > self.max_roi_ns {
            self.max_roi_ns = other.max_roi_ns;
            self.max_roi_area = other.max_roi_area;
            self.max_roi_quads = other.max_roi_quads;
        }
    }
}

fn roi_quads_parallel_supported(args: Args) -> bool {
    args.effective_roi_mask_mode() == RoiMaskMode::Selected
        && args.binary_path == BinaryPath::CompactRuns
        && args.run_bands_direct
        && args.mask_row_bands > 1
        && args.roi_fill == RoiFill::None
        && args.large_roi_split_area == 0
        && !args.quad_single_trace_plus_hull
        && matches!(
            args.quad_proposal_mode,
            QuadProposalMode::DouglasPeucker
                | QuadProposalMode::RunBoundaryHullDp
                | QuadProposalMode::RunBoundaryExtrema
                | QuadProposalMode::RoiBox
                | QuadProposalMode::DouglasPeuckerSelectiveRunBoundaryExtrema
                | QuadProposalMode::DouglasPeuckerPlusRunBoundaryHullDp
                | QuadProposalMode::DouglasPeuckerPlusRunBoundaryExtrema
                | QuadProposalMode::DouglasPeuckerFallbackRunBoundaryHullDp
                | QuadProposalMode::DouglasPeuckerFallbackRunBoundaryExtrema
        )
}

fn should_process_roi_quads_parallel(
    args: Args,
    component_rois: &[FrameRoi],
    workers_available: bool,
) -> bool {
    if !args.roi_quads_parallel || !workers_available || component_rois.is_empty() {
        return false;
    }
    if args.roi_quads_parallel_min_count == 0 && args.roi_quads_parallel_min_area == 0 {
        return true;
    }
    if args.roi_quads_parallel_min_count > 0
        && component_rois.len() >= args.roi_quads_parallel_min_count
    {
        return true;
    }
    args.roi_quads_parallel_min_area > 0
        && total_roi_area(component_rois) >= args.roi_quads_parallel_min_area
}

fn area_balanced_roi_ranges(
    component_rois: &[FrameRoi],
    worker_count: usize,
) -> Vec<(usize, usize)> {
    let worker_count = worker_count.max(1).min(component_rois.len().max(1));
    let mut ranges = Vec::with_capacity(worker_count);
    if component_rois.is_empty() {
        return ranges;
    }
    let total_area = component_rois
        .iter()
        .copied()
        .map(|roi| roi_area(roi).max(1))
        .sum::<usize>();
    let target_area = total_area.div_ceil(worker_count).max(1);
    let mut start = 0usize;
    let mut area = 0usize;
    for (index, roi) in component_rois.iter().copied().enumerate() {
        area = area.saturating_add(roi_area(roi).max(1));
        let remaining_workers = worker_count.saturating_sub(ranges.len() + 1);
        let remaining_rois = component_rois.len().saturating_sub(index + 1);
        if remaining_workers > 0
            && remaining_rois >= remaining_workers
            && area >= target_area
            && index + 1 > start
        {
            ranges.push((start, index + 1));
            start = index + 1;
            area = 0;
        }
    }
    if start < component_rois.len() {
        ranges.push((start, component_rois.len()));
    }
    ranges
}

fn area_balanced_two_roi_ranges(
    component_rois: &[FrameRoi],
) -> (Option<(usize, usize)>, Option<(usize, usize)>) {
    match component_rois.len() {
        0 => (None, None),
        1 => (Some((0, 1)), None),
        len => {
            let split = len / 2;
            (Some((0, split)), Some((split, len)))
        }
    }
}

fn contour_approximation_for_candidate_source(args: Args) -> ContourApproximationMode {
    if args.quad_preserve_contour_points {
        return ContourApproximationMode::None;
    }
    ContourApproximationMode::ChainApproxSimple
}

#[derive(Default)]
struct StageStats {
    values: Vec<u128>,
}

#[derive(Default)]
struct CountStats {
    values: Vec<usize>,
}

#[derive(Default)]
struct Stats {
    frames: usize,
    full_detector: StageStats,
    estimated_total: StageStats,
    threshold: StageStats,
    threshold_materialize: StageStats,
    threshold_column_init: StageStats,
    threshold_column_update: StageStats,
    threshold_rows: StageStats,
    run_length: StageStats,
    run_length_scan: StageStats,
    run_length_finalize: StageStats,
    run_length_row_scan: StageStats,
    run_length_run_emit: StageStats,
    run_length_overlap_resolve: StageStats,
    run_length_component_stats: StageStats,
    run_length_filter: StageStats,
    run_length_final_compact: StageStats,
    block2x2: StageStats,
    block2x2_scan: StageStats,
    block2x2_finalize: StageStats,
    block_decision_tree: StageStats,
    block_decision_tree_scan: StageStats,
    block_decision_tree_finalize: StageStats,
    bright_roi_proposal: StageStats,
    roi_contours: StageStats,
    roi_decode: StageStats,
    roi_total: StageStats,
    bbox_decode_total: StageStats,
    full_detector_candidates: CountStats,
    full_detector_detections: CountStats,
    run_length_components: CountStats,
    block2x2_components: CountStats,
    block_decision_tree_components: CountStats,
    run_length_prefiltered: CountStats,
    block2x2_prefiltered: CountStats,
    block_decision_tree_prefiltered: CountStats,
    roi_candidate_quads: CountStats,
    roi_detections: CountStats,
    bbox_candidate_quads: CountStats,
    bbox_detections: CountStats,
    roi_count: CountStats,
    roi_area_pixels: CountStats,
    rejected_width: CountStats,
    rejected_height: CountStats,
    rejected_area_low: CountStats,
    rejected_area_high: CountStats,
    rejected_extent_low: CountStats,
    rejected_extent_high: CountStats,
    rejected_aspect: CountStats,
    run_length_runs: CountStats,
    run_length_zero_overlap_runs: CountStats,
    run_length_single_overlap_runs: CountStats,
    run_length_multi_overlap_runs: CountStats,
    run_length_unions: CountStats,
    run_length_previous_index_advances: CountStats,
    run_length_overlap_scan_iterations: CountStats,
    run_length_root_finds: CountStats,
    run_length_root_canonical_hits: CountStats,
    run_length_root_full_walks: CountStats,
    run_length_union_attempts: CountStats,
    run_length_parent_rewrites: CountStats,
    block2x2_runs: CountStats,
    block_decision_tree_runs: CountStats,
    run_length_scratch_bytes: CountStats,
    block2x2_scratch_bytes: CountStats,
    block_decision_tree_scratch_bytes: CountStats,
    frame_records: Vec<FrameRecord>,
    top_zero_quad_roi_timings: [RoiTimingRecord; TOP_ROI_TIMING_COUNT],
    roi_area_bands: [RoiAreaBandTotals; ROI_AREA_BANDS.len()],
    roi_quad_correlation: RoiQuadCorrelationStats,
    zero_quad_contour_background: StageStats,
    zero_quad_contour_background_clear: StageStats,
    zero_quad_contour_background_scan: StageStats,
    zero_quad_contour_label_setup: StageStats,
    zero_quad_contour_raster_follow: StageStats,
    zero_quad_contour_filter: StageStats,
}

#[derive(Clone, Copy)]
struct FrameRecord {
    frame: usize,
    estimated_total_us: u128,
    threshold_us: u128,
    ccl_us: u128,
    bright_roi_us: u128,
    roi_us: u128,
    total_slack_us: i128,
    mask_slack_us: i128,
    ccl_slack_us: i128,
    roi_slack_us: i128,
    components: usize,
    prefiltered: usize,
    pre_merge_rois: usize,
    pre_merge_roi_area: usize,
    pre_merge_max_roi_area: usize,
    merged_rois: usize,
    merged_roi_area: usize,
    merged_max_roi_area: usize,
    merged_top_roi_areas: [usize; TOP_ROI_AREA_COUNT],
    top_roi_timings: [RoiTimingRecord; TOP_ROI_TIMING_COUNT],
    zero_quad_area_bands: [usize; ROI_AREA_BANDS.len()],
    zero_quad_rois: usize,
    zero_quad_roi_us: u128,
    zero_quad_roi_area: usize,
    roi_quads: usize,
    detections: usize,
    run_count: usize,
    zero_overlap_runs: usize,
    single_overlap_runs: usize,
    multi_overlap_runs: usize,
    previous_index_advances: usize,
    overlap_scan_iterations: usize,
    root_finds: usize,
    root_canonical_hits: usize,
    root_full_walks: usize,
    union_attempts: usize,
    parent_rewrites: usize,
}

fn resolution_step_multiplier(width: usize, height: usize) -> u32 {
    let scale_x1000 = (width.saturating_mul(1000) / 1280).min(height.saturating_mul(1000) / 800);
    if scale_x1000 >= 2500 {
        3
    } else if scale_x1000 >= 1750 {
        2
    } else {
        1
    }
}

fn scaled_u32_arg(
    raw: &[String],
    name: &str,
    default: u32,
    multiplier: u32,
) -> Result<u32, Box<dyn std::error::Error>> {
    let value = arg_value(raw, name)
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(default);
    Ok(value.saturating_mul(multiplier))
}

fn scaled_u32_option_arg(
    raw: &[String],
    name: &str,
    multiplier: u32,
) -> Result<Option<u32>, Box<dyn std::error::Error>> {
    Ok(arg_value(raw, name)
        .map(|value| {
            value
                .parse::<u32>()
                .map(|value| value.saturating_mul(multiplier))
        })
        .transpose()?)
}

fn scaled_area_arg(
    raw: &[String],
    name: &str,
    default: u32,
    multiplier: u32,
) -> Result<u32, Box<dyn std::error::Error>> {
    let value = arg_value(raw, name)
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(default);
    Ok(value.saturating_mul(multiplier).saturating_mul(multiplier))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let raw = expand_profile_args(std::env::args().skip(1).collect::<Vec<_>>())?;
    let raw_gray = arg_value(&raw, "--raw-gray")
        .map(PathBuf::from)
        .ok_or("--raw-gray is required")?;
    let out = arg_value(&raw, "--out").map(PathBuf::from);
    let width = arg_value(&raw, "--width")
        .ok_or("--width is required")?
        .parse()?;
    let height = arg_value(&raw, "--height")
        .ok_or("--height is required")?
        .parse()?;
    let resolution_multiplier = if flag_present(&raw, "--roi-params-auto-scale") {
        resolution_step_multiplier(width, height)
    } else {
        1
    };
    let mask_radius_base = arg_value(&raw, "--mask-radius")
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(ArucoMaskPrepConfig::default().adaptive.radius);
    let mask_radius = if flag_present(&raw, "--mask-radius-auto-scale") {
        mask_radius_base
            .saturating_mul(resolution_step_multiplier(width, height) as usize)
            .max(1)
    } else {
        mask_radius_base
    };
    let min_width = scaled_u32_arg(&raw, "--min-width", 4, resolution_multiplier)?;
    let min_height = scaled_u32_arg(&raw, "--min-height", 4, resolution_multiplier)?;
    let min_area = scaled_area_arg(&raw, "--min-area", 16, resolution_multiplier)?;
    let rescue_min_side = scaled_u32_arg(&raw, "--rescue-min-side", 0, resolution_multiplier)?;
    let rescue_min_area = scaled_area_arg(&raw, "--rescue-min-area", 0, resolution_multiplier)?;
    let roi_pad = scaled_u32_arg(&raw, "--roi-pad", 2, resolution_multiplier)?;
    let roi_pad_max = scaled_u32_arg(&raw, "--roi-pad-max", 2, resolution_multiplier)?;
    let rescue_roi_pad = scaled_u32_option_arg(&raw, "--rescue-roi-pad", resolution_multiplier)?;
    let rescue_roi_pad_max =
        scaled_u32_option_arg(&raw, "--rescue-roi-pad-max", resolution_multiplier)?;
    let args = Args {
        width,
        height,
        dictionary: parse_aruco_dictionary_kind(
            arg_value(&raw, "--dictionary")
                .unwrap_or_else(|| "apriltag36h11".to_string())
                .as_str(),
        )?,
        luma_preprocess: parse_luma_preprocess(
            arg_value(&raw, "--luma-preprocess")
                .or_else(|| arg_value(&raw, "--preprocess"))
                .unwrap_or_else(|| "none".to_string())
                .as_str(),
        )?,
        max_frames: arg_value(&raw, "--max-frames")
            .map(|value| value.parse())
            .transpose()?,
        roi_ccl: match arg_value(&raw, "--roi-ccl")
            .unwrap_or_else(|| "block2x2".to_string())
            .as_str()
        {
            "run-length" | "run_length" | "rle" => RoiCcl::RunLength,
            "run-length-banded" | "run_length_banded" | "rle-banded" | "rle_banded" => {
                RoiCcl::RunLengthBanded
            }
            "block2x2" | "block" => RoiCcl::Block2x2,
            "block-decision-tree" | "block_decision_tree" | "bdt" => RoiCcl::BlockDecisionTree,
            _ => {
                return Err(
                    "--roi-ccl must be run-length, run-length-banded, block2x2, or block-decision-tree".into(),
                );
            }
        },
        compare_full: flag_present(&raw, "--compare-full"),
        compare_block2x2: flag_present(&raw, "--compare-block2x2"),
        compare_block_decision_tree: flag_present(&raw, "--compare-block-decision-tree"),
        compare_bbox_decode: flag_present(&raw, "--compare-bbox-decode"),
        component_bbox_quads: flag_present(&raw, "--component-bbox-quads"),
        component_bbox_predecode_skip_rois: flag_present(
            &raw,
            "--component-bbox-predecode-skip-rois",
        ),
        component_bbox_predecode_gate_only: flag_present(
            &raw,
            "--component-bbox-predecode-gate-only",
        ),
        component_bbox_predecode_rescue_only: flag_present(
            &raw,
            "--component-bbox-predecode-rescue-only",
        ),
        component_bbox_predecode_skip_min_area: arg_value(
            &raw,
            "--component-bbox-predecode-skip-min-area",
        )
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(0),
        run_boundary_predecode_skip_rois: flag_present(&raw, "--run-boundary-predecode-skip-rois"),
        run_boundary_postdecode_rescue_rois: flag_present(
            &raw,
            "--run-boundary-postdecode-rescue-rois",
        ),
        run_boundary_postdecode_rescue_min_rois_after_two_detections: arg_value(
            &raw,
            "--run-boundary-postdecode-rescue-min-rois-after-two-detections",
        )
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(0),
        disable_weak_rescue: flag_present(&raw, "--disable-weak-rescue"),
        weak_rescue_component_boundary_quads: flag_present(
            &raw,
            "--weak-rescue-component-boundary-quads",
        ),
        weak_rescue_component_boundary_extrema: flag_present(
            &raw,
            "--weak-rescue-component-boundary-extrema",
        ),
        weak_rescue_component_boundary_line_fit: flag_present(
            &raw,
            "--weak-rescue-component-boundary-line-fit",
        ),
        weak_rescue_component_boundary_merge_detections: flag_present(
            &raw,
            "--weak-rescue-component-boundary-merge-detections",
        ),
        weak_rescue_component_boundary_skip_full_min_detections: arg_value(
            &raw,
            "--weak-rescue-component-boundary-skip-full-min-detections",
        )
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(0),
        weak_rescue_component_bbox_quads: flag_present(&raw, "--weak-rescue-component-bbox-quads"),
        weak_rescue_component_bbox_skip_full_min_detections: arg_value(
            &raw,
            "--weak-rescue-component-bbox-skip-full-min-detections",
        )
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(0),
        weak_rescue_component_project_quads: flag_present(
            &raw,
            "--weak-rescue-component-project-quads",
        ),
        weak_rescue_component_project_trace_rois: flag_present(
            &raw,
            "--weak-rescue-component-project-trace-rois",
        ),
        weak_rescue_component_project_multi: flag_present(
            &raw,
            "--weak-rescue-component-project-multi",
        ),
        weak_rescue_component_project_x100: arg_value(&raw, "--weak-rescue-component-project-x100")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(150),
        weak_rescue_component_project_skip_full_min_detections: arg_value(
            &raw,
            "--weak-rescue-component-project-skip-full-min-detections",
        )
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(0),
        weak_rescue_component_perimeter_quads: flag_present(
            &raw,
            "--weak-rescue-component-perimeter-quads",
        ),
        weak_rescue_component_perimeter_multi: flag_present(
            &raw,
            "--weak-rescue-component-perimeter-multi",
        ),
        weak_rescue_component_perimeter_skip_full_min_detections: arg_value(
            &raw,
            "--weak-rescue-component-perimeter-skip-full-min-detections",
        )
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(0),
        weak_rescue_component_pca_quads: flag_present(&raw, "--weak-rescue-component-pca-quads"),
        weak_rescue_component_pca_multi: flag_present(&raw, "--weak-rescue-component-pca-multi"),
        weak_rescue_component_pca_skip_full_min_detections: arg_value(
            &raw,
            "--weak-rescue-component-pca-skip-full-min-detections",
        )
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(0),
        weak_rescue_component_grid_quads: flag_present(&raw, "--weak-rescue-component-grid-quads"),
        weak_rescue_component_grid_multi: flag_present(&raw, "--weak-rescue-component-grid-multi"),
        weak_rescue_component_grid_skip_full_min_detections: arg_value(
            &raw,
            "--weak-rescue-component-grid-skip-full-min-detections",
        )
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(0),
        weak_rescue_component_lattice_quads: flag_present(
            &raw,
            "--weak-rescue-component-lattice-quads",
        ),
        weak_rescue_component_lattice_multi: flag_present(
            &raw,
            "--weak-rescue-component-lattice-multi",
        ),
        weak_rescue_component_lattice_preset: arg_value(
            &raw,
            "--weak-rescue-component-lattice-preset",
        )
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(0),
        weak_rescue_component_lattice_skip_full_min_detections: arg_value(
            &raw,
            "--weak-rescue-component-lattice-skip-full-min-detections",
        )
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(0),
        weak_rescue_component_neighbor_project_quads: flag_present(
            &raw,
            "--weak-rescue-component-neighbor-project-quads",
        ),
        weak_rescue_component_neighbor_project_multi: flag_present(
            &raw,
            "--weak-rescue-component-neighbor-project-multi",
        ),
        weak_rescue_component_neighbor_project_x100: arg_value(
            &raw,
            "--weak-rescue-component-neighbor-project-x100",
        )
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(150),
        weak_rescue_component_neighbor_project_skip_full_min_detections: arg_value(
            &raw,
            "--weak-rescue-component-neighbor-project-skip-full-min-detections",
        )
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(0),
        weak_rescue_detection_lattice_quads: flag_present(
            &raw,
            "--weak-rescue-detection-lattice-quads",
        ),
        weak_rescue_detection_lattice_iterations: arg_value(
            &raw,
            "--weak-rescue-detection-lattice-iterations",
        )
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(1),
        weak_rescue_detection_lattice_max_quads: arg_value(
            &raw,
            "--weak-rescue-detection-lattice-max-quads",
        )
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(96),
        weak_rescue_disable_tile_proposal: flag_present(
            &raw,
            "--weak-rescue-disable-tile-proposal",
        ),
        weak_rescue_force_tile_proposal: flag_present(&raw, "--weak-rescue-force-tile-proposal"),
        weak_rescue_sparse_tile_default_proposal: flag_present(
            &raw,
            "--weak-rescue-sparse-tile-default-proposal",
        ),
        weak_rescue_low_evidence_default_proposal: flag_present(
            &raw,
            "--weak-rescue-low-evidence-default-proposal",
        ),
        weak_rescue_missing_tile_proposal: flag_present(
            &raw,
            "--weak-rescue-missing-tile-proposal",
        ),
        weak_rescue_sparse_tile_merge_gap: arg_value(&raw, "--weak-rescue-sparse-tile-merge-gap")
            .map(|value| value.parse())
            .transpose()?,
        weak_rescue_low_evidence_merge_gap: arg_value(&raw, "--weak-rescue-low-evidence-merge-gap")
            .map(|value| value.parse())
            .transpose()?,
        weak_rescue_mask_radius: arg_value(&raw, "--weak-rescue-mask-radius")
            .map(|value| value.parse())
            .transpose()?,
        weak_rescue_mask_offset: arg_value(&raw, "--weak-rescue-mask-offset")
            .map(|value| value.parse())
            .transpose()?,
        weak_rescue_quad_proposal_mode: arg_value(&raw, "--weak-rescue-quad-proposal-mode")
            .map(|value| parse_quad_proposal_mode(value.as_str()))
            .transpose()?,
        weak_rescue_disable_merge: flag_present(&raw, "--weak-rescue-disable-merge"),
        weak_rescue_merge_gap: arg_value(&raw, "--weak-rescue-merge-gap")
            .map(|value| value.parse())
            .transpose()?,
        weak_rescue_edge_tile_proposal: flag_present(&raw, "--weak-rescue-edge-tile-proposal"),
        weak_rescue_max_component_roi_area_percent: arg_value(
            &raw,
            "--weak-rescue-max-component-roi-area-percent",
        )
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(0),
        weak_rescue_hole_quads: flag_present(&raw, "--weak-rescue-hole-quads"),
        weak_rescue_hole_project_x100: arg_value(&raw, "--weak-rescue-hole-project-x100")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(140),
        weak_rescue_hole_project_multi: flag_present(&raw, "--weak-rescue-hole-project-multi"),
        weak_rescue_hole_extrema_quads: flag_present(&raw, "--weak-rescue-hole-extrema-quads"),
        weak_rescue_inverse_contour_quads: flag_present(
            &raw,
            "--weak-rescue-inverse-contour-quads",
        ),
        weak_rescue_hole_min_side: arg_value(&raw, "--weak-rescue-hole-min-side")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(18),
        weak_rescue_hole_min_area: arg_value(&raw, "--weak-rescue-hole-min-area")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(200),
        weak_rescue_hole_max_area: arg_value(&raw, "--weak-rescue-hole-max-area")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(240_000),
        weak_rescue_hole_min_extent_percent: arg_value(
            &raw,
            "--weak-rescue-hole-min-extent-percent",
        )
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(20),
        weak_rescue_hole_max_extent_percent: arg_value(
            &raw,
            "--weak-rescue-hole-max-extent-percent",
        )
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(98),
        weak_rescue_hole_max_aspect_x100: arg_value(&raw, "--weak-rescue-hole-max-aspect-x100")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(260),
        weak_rescue_hole_skip_full_min_detections: arg_value(
            &raw,
            "--weak-rescue-hole-skip-full-min-detections",
        )
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(0),
        weak_rescue_hole_source_normal: flag_present(&raw, "--weak-rescue-hole-source-normal"),
        weak_rescue_hole_rois: flag_present(&raw, "--weak-rescue-hole-rois"),
        weak_rescue_hole_cluster_quads: flag_present(&raw, "--weak-rescue-hole-cluster-quads"),
        weak_rescue_hole_cluster_gap: arg_value(&raw, "--weak-rescue-hole-cluster-gap")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(32),
        weak_rescue_hole_cluster_max_area: arg_value(&raw, "--weak-rescue-hole-cluster-max-area")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(80_000),
        weak_rescue_split_full_roi: flag_present(&raw, "--weak-rescue-split-full-roi"),
        weak_rescue_split_full_roi_overlap: arg_value(&raw, "--weak-rescue-split-full-roi-overlap")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(96),
        weak_rescue_split_full_roi_tile_width: arg_value(
            &raw,
            "--weak-rescue-split-full-roi-tile-width",
        )
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(0),
        weak_rescue_split_full_roi_tile_height: arg_value(
            &raw,
            "--weak-rescue-split-full-roi-tile-height",
        )
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(0),
        weak_rescue_split_full_roi_min_area: arg_value(
            &raw,
            "--weak-rescue-split-full-roi-min-area",
        )
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(240_000),
        weak_rescue_skip_sparse_full_when_roi_only_unchanged: flag_present(
            &raw,
            "--weak-rescue-skip-sparse-full-when-roi-only-unchanged",
        ),
        weak_rescue_trim_frame_rois: flag_present(&raw, "--weak-rescue-trim-frame-rois"),
        weak_rescue_trim_edge_rois: flag_present(&raw, "--weak-rescue-trim-edge-rois"),
        weak_rescue_trim_row_density_x1000: arg_value(
            &raw,
            "--weak-rescue-trim-row-density-x1000",
        )
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(25),
        weak_rescue_trim_col_density_x1000: arg_value(
            &raw,
            "--weak-rescue-trim-col-density-x1000",
        )
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(25),
        weak_rescue_trim_row_edges: arg_value(&raw, "--weak-rescue-trim-row-edges")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(4),
        weak_rescue_trim_col_edges: arg_value(&raw, "--weak-rescue-trim-col-edges")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(4),
        weak_rescue_trim_pad: arg_value(&raw, "--weak-rescue-trim-pad")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(32),
        component_bbox_fallback_quads: flag_present(&raw, "--component-bbox-fallback-quads"),
        component_bbox_fallback_rescue_only: flag_present(
            &raw,
            "--component-bbox-fallback-rescue-only",
        ),
        min_width,
        min_height,
        max_width: arg_value(&raw, "--max-width")
            .map(|value| value.parse())
            .transpose()?,
        max_height: arg_value(&raw, "--max-height")
            .map(|value| value.parse())
            .transpose()?,
        min_area,
        max_area: arg_value(&raw, "--max-area")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(u32::MAX),
        min_extent_percent: arg_value(&raw, "--min-extent-percent")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        rescue_min_extent_percent: arg_value(&raw, "--rescue-min-extent-percent")
            .map(|value| value.parse())
            .transpose()?,
        rescue_min_side,
        rescue_min_area,
        max_extent_percent: arg_value(&raw, "--max-extent-percent")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(100),
        min_aspect_x100: arg_value(&raw, "--min-aspect-x100")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        max_aspect_x100: arg_value(&raw, "--max-aspect-x100")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(u32::MAX),
        max_rois: arg_value(&raw, "--max-rois")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(usize::MAX),
        disable_component_prefilter: flag_present(&raw, "--disable-component-prefilter"),
        ccl_bands: arg_value(&raw, "--ccl-bands")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(4)
            .max(1),
        roi_pad,
        roi_pad_max,
        roi_pad_divisor: arg_value(&raw, "--roi-pad-divisor")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(8),
        rescue_roi_pad,
        rescue_roi_pad_max,
        rescue_roi_pad_divisor: arg_value(&raw, "--rescue-roi-pad-divisor")
            .map(|value| value.parse())
            .transpose()?,
        final_roi_pad: arg_value(&raw, "--final-roi-pad")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        final_roi_pad_max: arg_value(&raw, "--final-roi-pad-max")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        final_roi_pad_divisor: arg_value(&raw, "--final-roi-pad-divisor")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(8)
            .max(1),
        fragment_roi_gap: arg_value(&raw, "--fragment-roi-gap")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        fragment_roi_min_side: arg_value(&raw, "--fragment-roi-min-side")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(24),
        fragment_roi_min_area: arg_value(&raw, "--fragment-roi-min-area")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(300),
        fragment_roi_min_extent_percent: arg_value(&raw, "--fragment-roi-min-extent-percent")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(12),
        fragment_roi_max_extent_percent: arg_value(&raw, "--fragment-roi-max-extent-percent")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(24),
        fragment_roi_min_fragments: arg_value(&raw, "--fragment-roi-min-fragments")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(2),
        fragment_roi_cluster_min_side: arg_value(&raw, "--fragment-roi-cluster-min-side")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(70),
        fragment_roi_cluster_min_area: arg_value(&raw, "--fragment-roi-cluster-min-area")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(4000),
        fragment_roi_cluster_max_aspect_x100: arg_value(
            &raw,
            "--fragment-roi-cluster-max-aspect-x100",
        )
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(220),
        fragment_roi_project_x100: arg_value(&raw, "--fragment-roi-project-x100")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        fragment_roi_project_min_area: arg_value(&raw, "--fragment-roi-project-min-area")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(450),
        fragment_roi_project_min_side: arg_value(&raw, "--fragment-roi-project-min-side")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(32),
        fragment_quad_project_x100: arg_value(&raw, "--fragment-quad-project-x100")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        fragment_quad_project_min_area: arg_value(&raw, "--fragment-quad-project-min-area")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(450),
        fragment_quad_project_min_side: arg_value(&raw, "--fragment-quad-project-min-side")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(32),
        bright_roi: flag_present(&raw, "--bright-roi"),
        bright_roi_single_pass: flag_present(&raw, "--bright-roi-single-pass"),
        bright_roi_offset: arg_value(&raw, "--bright-roi-offset")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(12),
        bright_roi_fixed_threshold: arg_value(&raw, "--bright-roi-fixed-threshold")
            .map(|value| value.parse())
            .transpose()?,
        bright_roi_min_side: arg_value(&raw, "--bright-roi-min-side")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(58),
        bright_roi_min_area: arg_value(&raw, "--bright-roi-min-area")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(1800),
        bright_roi_max_area: arg_value(&raw, "--bright-roi-max-area")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(160_000),
        bright_roi_min_extent_percent: arg_value(&raw, "--bright-roi-min-extent-percent")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(35),
        bright_roi_max_extent_percent: arg_value(&raw, "--bright-roi-max-extent-percent")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(98),
        bright_roi_max_aspect_x100: arg_value(&raw, "--bright-roi-max-aspect-x100")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(200),
        bright_roi_pad: arg_value(&raw, "--bright-roi-pad")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(8),
        bright_roi_max_overlap_area_ratio_x100: arg_value(
            &raw,
            "--bright-roi-max-overlap-area-ratio-x100",
        )
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(220),
        bright_roi_deferred: flag_present(&raw, "--bright-roi-deferred"),
        bright_roi_trigger_max_detections: arg_value(&raw, "--bright-roi-trigger-max-detections")
            .map(|value| value.parse())
            .transpose()?,
        bright_roi_trigger_min_prefiltered: arg_value(&raw, "--bright-roi-trigger-min-prefiltered")
            .map(|value| value.parse())
            .transpose()?,
        merge_gap: arg_value(&raw, "--merge-gap")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        roi_merge_max_bloat_x100: arg_value(&raw, "--roi-merge-max-bloat-x100")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        large_roi_split_area: arg_value(&raw, "--large-roi-split-area")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        large_roi_split_tile: arg_value(&raw, "--large-roi-split-tile")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(192),
        large_roi_split_pad: arg_value(&raw, "--large-roi-split-pad")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(24),
        large_roi_split_no_merge: flag_present(&raw, "--large-roi-split-no-merge"),
        mask_row_bands: arg_value(&raw, "--mask-row-bands")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(1)
            .max(1),
        mask_split_y: arg_value(&raw, "--mask-split-y")
            .map(|value| value.parse())
            .transpose()?,
        mask_radius,
        mask_offset: arg_value(&raw, "--mask-offset")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(ArucoMaskPrepConfig::default().adaptive.offset),
        fixed_threshold: arg_value(&raw, "--fixed-threshold")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(128),
        roi_mask_radius: arg_value(&raw, "--roi-mask-radius")
            .map(|value| value.parse())
            .transpose()?,
        roi_mask_offset: arg_value(&raw, "--roi-mask-offset")
            .map(|value| value.parse())
            .transpose()?,
        roi_mask_mode: parse_roi_mask_mode(
            arg_value(&raw, "--roi-mask-mode")
                .unwrap_or_else(|| "auto".to_string())
                .as_str(),
        )?,
        roi_fill: parse_roi_fill(
            arg_value(&raw, "--roi-fill")
                .unwrap_or_else(|| "none".to_string())
                .as_str(),
        )?,
        roi_fill_min_area: arg_value(&raw, "--roi-fill-min-area")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        roi_fill_max_area: arg_value(&raw, "--roi-fill-max-area")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        mask_cleanup: parse_mask_cleanup(
            arg_value(&raw, "--mask-cleanup")
                .unwrap_or_else(|| "none".to_string())
                .as_str(),
        )?,
        cleanup_max_area: arg_value(&raw, "--cleanup-max-area")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(1),
        mask_mode: match arg_value(&raw, "--mask-mode")
            .unwrap_or_else(|| "adaptive-mean".to_string())
            .as_str()
        {
            "adaptive-mean" | "adaptive_mean" => MaskMode::AdaptiveMean,
            "box-high-pass" | "box_high_pass" | "high-pass" | "high_pass" => {
                MaskMode::BoxLocalHighPass
            }
            "fixed-dark" | "fixed_dark" | "global-dark" | "global_dark" => MaskMode::FixedDark,
            "gradient-edge" | "gradient_edge" | "edge" => MaskMode::GradientEdge,
            _ => return Err(
                "--mask-mode must be adaptive-mean, box-high-pass, fixed-dark, or gradient-edge"
                    .into(),
            ),
        },
        binary_path: match arg_value(&raw, "--binary-path")
            .unwrap_or_else(|| "mask".to_string())
            .as_str()
        {
            "mask" => BinaryPath::Mask,
            "runs" | "run-image" | "run_image" => BinaryPath::Runs,
            "compact-runs" | "compact_runs" | "compact-run-image" | "compact_run_image" => {
                BinaryPath::CompactRuns
            }
            "bitmask" | "bit-mask" | "bit_mask" => BinaryPath::BitMask,
            "mask-compact-runs" | "mask_compact_runs" => BinaryPath::MaskCompactRuns,
            _ => {
                return Err(
                    "--binary-path must be mask, runs, compact-runs, bitmask, or mask-compact-runs"
                        .into(),
                );
            }
        },
        run_bands_direct: flag_present(&raw, "--run-bands-direct"),
        ccl_parallel_bands: flag_present(&raw, "--ccl-parallel-bands"),
        ccl_row_merge_gap: arg_value(&raw, "--ccl-row-merge-gap")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        ccl_min_run_width: arg_value(&raw, "--ccl-min-run-width")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        ccl_run_dilate_x: arg_value(&raw, "--ccl-run-dilate-x")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        ccl_prune_isolated_run_width: arg_value(&raw, "--ccl-prune-isolated-run-width")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        ccl_prune_isolated_run_gap: arg_value(&raw, "--ccl-prune-isolated-run-gap")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(1),
        ccl_tile_preclip: flag_present(&raw, "--ccl-tile-preclip"),
        ccl_tile_width: arg_value(&raw, "--ccl-tile-width")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(32)
            .max(1),
        ccl_tile_height: arg_value(&raw, "--ccl-tile-height")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(8)
            .max(1),
        ccl_tile_pad: arg_value(&raw, "--ccl-tile-pad")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(24),
        tile_roi_proposal: flag_present(&raw, "--tile-roi-proposal"),
        tile_roi_width: arg_value(&raw, "--tile-roi-width")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(32)
            .max(1),
        tile_roi_height: arg_value(&raw, "--tile-roi-height")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(8)
            .max(1),
        tile_roi_pad: arg_value(&raw, "--tile-roi-pad")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(24),
        tile_roi_min_pixels: arg_value(&raw, "--tile-roi-min-pixels")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(1),
        tile_roi_min_rows: arg_value(&raw, "--tile-roi-min-rows")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(1),
        tile_roi_max_density_percent: arg_value(&raw, "--tile-roi-max-density-percent")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(100),
        tile_roi_connect4: flag_present(&raw, "--tile-roi-connect4"),
        tile_roi_split_area: arg_value(&raw, "--tile-roi-split-area")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        tile_roi_split_width: arg_value(&raw, "--tile-roi-split-width")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(256)
            .max(1),
        tile_roi_split_height: arg_value(&raw, "--tile-roi-split-height")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(160)
            .max(1),
        aux_tile_roi: flag_present(&raw, "--aux-tile-roi"),
        aux_tile_missing_only: !flag_present(&raw, "--aux-tile-include-primary"),
        aux_tile_mask_radius: arg_value(&raw, "--aux-tile-mask-radius")
            .map(|value| value.parse())
            .transpose()?,
        aux_tile_mask_offset: arg_value(&raw, "--aux-tile-mask-offset")
            .map(|value| value.parse())
            .transpose()?,
        aux_tile_trace_aux_mask: !flag_present(&raw, "--aux-tile-trace-primary-mask"),
        aux_merge_runs: flag_present(&raw, "--aux-merge-runs"),
        aux_merge_run_gap: arg_value(&raw, "--aux-merge-run-gap")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        direct_hole_quads: flag_present(&raw, "--direct-hole-quads"),
        direct_hole_cluster_rois: flag_present(&raw, "--direct-hole-cluster-rois"),
        horizontal_edge_rois: flag_present(&raw, "--horizontal-edge-rois"),
        horizontal_edge_min_run: arg_value(&raw, "--horizontal-edge-min-run")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(24),
        horizontal_edge_max_run: arg_value(&raw, "--horizontal-edge-max-run")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(240),
        horizontal_edge_pad: arg_value(&raw, "--horizontal-edge-pad")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(12),
        horizontal_edge_x_slop: arg_value(&raw, "--horizontal-edge-x-slop")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(16),
        horizontal_edge_max_rois: arg_value(&raw, "--horizontal-edge-max-rois")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(512),
        luma_tile_rois: flag_present(&raw, "--luma-tile-rois"),
        luma_tile_width: arg_value(&raw, "--luma-tile-width")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(16)
            .max(1),
        luma_tile_height: arg_value(&raw, "--luma-tile-height")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(16)
            .max(1),
        luma_tile_local_radius: arg_value(&raw, "--luma-tile-local-radius")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(2),
        luma_tile_dark_delta: arg_value(&raw, "--luma-tile-dark-delta")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(6),
        luma_tile_min_contrast: arg_value(&raw, "--luma-tile-min-contrast")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(18),
        luma_tile_dilate: arg_value(&raw, "--luma-tile-dilate")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(1),
        luma_tile_min_tiles: arg_value(&raw, "--luma-tile-min-tiles")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(2),
        luma_tile_min_side: arg_value(&raw, "--luma-tile-min-side")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(24),
        luma_tile_pad: arg_value(&raw, "--luma-tile-pad")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(24),
        luma_tile_max_rois: arg_value(&raw, "--luma-tile-max-rois")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(512),
        tile_roi_rescue: flag_present(&raw, "--tile-roi-rescue"),
        tile_roi_rescue_min_rois: arg_value(&raw, "--tile-roi-rescue-min-rois")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        tile_roi_rescue_min_rois_min_area: arg_value(&raw, "--tile-roi-rescue-min-rois-min-area")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        tile_roi_rescue_max_rois: arg_value(&raw, "--tile-roi-rescue-max-rois")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        tile_roi_rescue_max_normal_roi_area: arg_value(
            &raw,
            "--tile-roi-rescue-max-normal-roi-area",
        )
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(0),
        tile_roi_rescue_band_min_rois: arg_value(&raw, "--tile-roi-rescue-band-min-rois")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        tile_roi_rescue_band_max_rois: arg_value(&raw, "--tile-roi-rescue-band-max-rois")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        tile_roi_rescue_band_min_area: arg_value(&raw, "--tile-roi-rescue-band-min-area")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        tile_roi_rescue_band_max_area: arg_value(&raw, "--tile-roi-rescue-band-max-area")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        tile_roi_rescue_band_max_single_roi_area: arg_value(
            &raw,
            "--tile-roi-rescue-band-max-single-roi-area",
        )
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(0),
        tile_roi_rescue_alt_band_min_rois: arg_value(&raw, "--tile-roi-rescue-alt-band-min-rois")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        tile_roi_rescue_alt_band_max_rois: arg_value(&raw, "--tile-roi-rescue-alt-band-max-rois")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        tile_roi_rescue_alt_band_min_area: arg_value(&raw, "--tile-roi-rescue-alt-band-min-area")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        tile_roi_rescue_alt_band_max_area: arg_value(&raw, "--tile-roi-rescue-alt-band-max-area")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        tile_roi_rescue_alt_band_max_single_roi_area: arg_value(
            &raw,
            "--tile-roi-rescue-alt-band-max-single-roi-area",
        )
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(0),
        tile_roi_rescue_mask_radius: arg_value(&raw, "--tile-roi-rescue-mask-radius")
            .map(|value| value.parse())
            .transpose()?,
        tile_roi_rescue_mask_offset: arg_value(&raw, "--tile-roi-rescue-mask-offset")
            .map(|value| value.parse())
            .transpose()?,
        roi_contour_algorithm: parse_roi_contour_algorithm(
            arg_value(&raw, "--roi-contour-algorithm")
                .unwrap_or_else(|| "suzuki-external".to_string())
                .as_str(),
        )?,
        roi_contour_hierarchy: flag_present(&raw, "--roi-contour-hierarchy"),
        quad_dp_fraction_x1000: arg_value(&raw, "--quad-dp-fraction-x1000")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(CandidateQuadFinderConfig::default().douglas_peucker_fraction_x1000),
        quad_dp_min_x100: arg_value(&raw, "--quad-dp-min-x100")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(CandidateQuadFinderConfig::default().douglas_peucker_min_x100),
        quad_hull_max_roi_area: arg_value(&raw, "--quad-hull-max-roi-area")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        quad_hull_min_points: arg_value(&raw, "--quad-hull-min-points")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(8),
        quad_hull_skip_if_dp_quads_ge: arg_value(&raw, "--quad-hull-skip-if-dp-quads-ge")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        quad_single_trace_plus_hull: flag_present(&raw, "--quad-single-trace-plus-hull"),
        quad_preserve_contour_points: flag_present(&raw, "--quad-preserve-contour-points"),
        quad_proposal_mode: parse_quad_proposal_mode(
            arg_value(&raw, "--quad-proposal-mode")
                .unwrap_or_else(|| "dp-fallback-run-boundary-hull-dp".to_string())
                .as_str(),
        )?,
        fallback_extrema_min_roi_area: arg_value(&raw, "--fallback-extrema-min-roi-area")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        roi_report_mode: match arg_value(&raw, "--roi-report-mode")
            .unwrap_or_else(|| "fast-no-report".to_string())
            .as_str()
        {
            "fast-no-report" | "fast_no_report" | "fast" => RoiReportMode::FastNoReport,
            "reported" | "report" => RoiReportMode::Reported,
            _ => return Err("--roi-report-mode must be fast-no-report or reported".into()),
        },
        roi_timing_diagnostics: flag_present(&raw, "--roi-timing-diagnostics"),
        roi_quads_parallel: flag_present(&raw, "--roi-quads-parallel"),
        roi_quads_local_mask: flag_present(&raw, "--roi-quads-local-mask"),
        roi_quad_workers: arg_value(&raw, "--roi-quad-workers")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(2),
        roi_quads_parallel_min_count: arg_value(&raw, "--roi-quads-parallel-min-count")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        roi_quads_parallel_min_area: arg_value(&raw, "--roi-quads-parallel-min-area")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        decode_threshold: arg_value(&raw, "--decode-threshold")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(128),
        decode_sample_mode: parse_decode_sample_mode(
            arg_value(&raw, "--decode-sample-mode")
                .unwrap_or_else(|| "point".to_string())
                .as_str(),
        )?,
        decode_corrections: arg_value(&raw, "--decode-corrections")
            .map(|value| value.parse())
            .transpose()?,
        decode_border_bits: arg_value(&raw, "--decode-border-bits")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(1),
        decode_quad_expand_x1000: arg_value(&raw, "--decode-quad-expand-x1000")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        detection_dedup_center_px: arg_value(&raw, "--detection-dedup-center-px")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0.0),
        detection_dedup_area_ratio_x100: arg_value(&raw, "--detection-dedup-area-ratio-x100")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        detection_dedup_corner_px: arg_value(&raw, "--detection-dedup-corner-px")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0.0),
        detection_dedup_prefer_first: flag_present(&raw, "--detection-dedup-prefer-first"),
        detection_dedup_quality: flag_present(&raw, "--detection-dedup-quality"),
        detection_min_id: arg_value(&raw, "--detection-min-id")
            .map(|value| value.parse())
            .transpose()?,
        detection_max_id: arg_value(&raw, "--detection-max-id")
            .map(|value| value.parse())
            .transpose()?,
        detection_edge_margin_px: arg_value(&raw, "--detection-edge-margin-px")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        detection_corners_top_left: flag_present(&raw, "--detection-corners-top-left"),
        detection_refine_edges: flag_present(&raw, "--detection-refine-edges"),
        detection_refine_outermost: flag_present(&raw, "--detection-refine-outermost"),
        detection_refine_closest_strong: flag_present(&raw, "--detection-refine-closest-strong"),
        detection_refine_side_offset: flag_present(&raw, "--detection-refine-side-offset"),
        detection_refine_corners_local: flag_present(&raw, "--detection-refine-corners-local"),
        detection_refine_search_px: arg_value(&raw, "--detection-refine-search-px")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(16),
        detection_refine_grid: flag_present(&raw, "--detection-refine-grid"),
        detection_refine_border: flag_present(&raw, "--detection-refine-border"),
        predecode_refine_edges: flag_present(&raw, "--predecode-refine-edges"),
        detection_refine_border_mean_min: arg_value(&raw, "--detection-refine-border-mean-min")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(80),
        detection_refine_border_max_scale_x100: arg_value(
            &raw,
            "--detection-refine-border-max-scale-x100",
        )
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(130),
        detection_max_hamming: arg_value(&raw, "--detection-max-hamming")
            .map(|value| value.parse())
            .transpose()?,
        detection_max_border_mean: arg_value(&raw, "--detection-max-border-mean")
            .map(|value| value.parse())
            .transpose()?,
        detection_min_grid_score_x100: arg_value(&raw, "--detection-min-grid-score-x100")
            .map(|value| value.parse())
            .transpose()?,
        detection_output_expand_x1000: arg_value(&raw, "--detection-output-expand-x1000")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        require_production_comparable: flag_present(&raw, "--require-production-comparable"),
        rayon_threads: arg_value(&raw, "--rayon-threads")
            .map(|value| value.parse())
            .transpose()?,
        total_only: flag_present(&raw, "--total-only"),
        total_stage_timing: flag_present(&raw, "--total-stage-timing")
            || flag_present(&raw, "--total-deep-stage-timing"),
        total_deep_stage_timing: flag_present(&raw, "--total-deep-stage-timing"),
    };

    if args.require_production_comparable && diagnostic_features_active(args) {
        return Err(
            "--require-production-comparable was set, but diagnostic timing features are active"
                .into(),
        );
    }
    #[cfg(feature = "rayon")]
    if let Some(threads) = args.rayon_threads {
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads.max(1))
            .use_current_thread()
            .build_global()
            .map_err(|err| {
                std::io::Error::new(
                    std::io::ErrorKind::Other,
                    format!("failed to initialize rayon thread pool: {err}"),
                )
            })?;
    }
    #[cfg(not(feature = "rayon"))]
    if args.rayon_threads.is_some() || args.roi_quads_parallel || args.ccl_parallel_bands {
        return Err(
            "--rayon-threads/--roi-quads-parallel/--ccl-parallel-bands require the rayon feature"
                .into(),
        );
    }

    let frame_bytes = args.width.saturating_mul(args.height);
    if frame_bytes == 0 {
        return Err("width and height must be non-zero".into());
    }
    if args.tile_roi_proposal && !tile_roi_proposal_supported(args) {
        return Err(
            "--tile-roi-proposal currently requires --binary-path compact-runs --run-bands-direct --mask-row-bands > 1"
                .into(),
        );
    }
    if args.tile_roi_rescue && !tile_roi_proposal_supported(args) {
        return Err(
            "--tile-roi-rescue currently requires --binary-path compact-runs --run-bands-direct --mask-row-bands > 1"
                .into(),
        );
    }
    if args.tile_roi_proposal && args.roi_ccl != RoiCcl::RunLength {
        return Err("--tile-roi-proposal currently requires --roi-ccl run-length".into());
    }
    if args.tile_roi_rescue && args.roi_ccl != RoiCcl::RunLength {
        return Err("--tile-roi-rescue currently requires --roi-ccl run-length".into());
    }
    if args.ccl_tile_preclip && !ccl_tile_preclip_supported(args) {
        return Err(
            "--ccl-tile-preclip currently requires --binary-path compact-runs --run-bands-direct --mask-row-bands > 1 --roi-ccl run-length"
                .into(),
        );
    }
    if args.tile_roi_proposal && args.ccl_tile_preclip {
        return Err("--tile-roi-proposal and --ccl-tile-preclip are separate experiments".into());
    }
    if args.tile_roi_proposal && args.tile_roi_rescue {
        return Err(
            "--tile-roi-proposal replaces normal ROIs; --tile-roi-rescue adds to them".into(),
        );
    }

    let mut reader = BufReader::new(File::open(&raw_gray)?);
    let mut raw_frame = vec![0u8; frame_bytes];
    let mut src = luma_frame(args.width, args.height)?;
    let mut equalize = EqualizeHistogram::new();
    let mut mask = mask_frame(args.width, args.height)?;
    let mut cleanup_mask = mask_frame(args.width, args.height)?;
    let mut run_image = RunImage::new(args.width as u32, args.height as u32);
    let mut bright_run_image = RunImage::new(args.width as u32, args.height as u32);
    let mut bright_run_scratch = Vec::new();
    let mut compact_run_image = CompactRunImage::new(args.width as u32, args.height as u32);
    let mut bitmask_image = BitMaskImage::new(args.width as u32, args.height as u32);
    let mut weak_compact_run_image = CompactRunImage::new(args.width as u32, args.height as u32);
    let mut mask_prep = ArucoMaskPrep::new(ArucoMaskPrepConfig::default());
    let mut high_pass_threshold = BoxLocalHighPassThreshold::new(BoxLocalHighPassThresholdConfig {
        radius: args.mask_radius,
        dark_contrast: args.mask_offset,
    });
    let mut high_pass_run_bands = new_high_pass_run_bands(&args);
    let mut compact_high_pass_run_bands = new_compact_high_pass_run_bands(&args);
    let mut compact_high_pass_mask_bands = new_mask_byte_bands(&args);
    let mut bitmask_high_pass_bands = new_bitmask_high_pass_bands(&args);
    let mut bright_high_pass_run_bands = new_bright_high_pass_run_bands(&args);
    let mut dual_high_pass_run_bands = new_dual_high_pass_run_bands(&args);
    let mut roi_high_pass_threshold =
        BoxLocalHighPassThreshold::new(BoxLocalHighPassThresholdConfig {
            radius: args.roi_mask_radius.unwrap_or(args.mask_radius),
            dark_contrast: args.roi_mask_offset.unwrap_or(args.mask_offset),
        });
    let mut bright_high_pass_threshold =
        BoxLocalHighPassThreshold::new(BoxLocalHighPassThresholdConfig {
            radius: args.mask_radius,
            dark_contrast: args.bright_roi_offset.saturating_neg(),
        });
    let mut morphology_open3x3 = Morphology::new(MorphologyConfig {
        op: MorphologyOp::Open,
        radius: 1,
    });
    let neighborhood = NeighborhoodConfig {
        radius: 1,
        threshold: args.cleanup_max_area,
    };
    let mut sparse_pruner = SparsePruner::new(neighborhood);
    let mut majority_filter = MajorityFilter::new(neighborhood);
    let mut remove_small_noise = RemoveSmallNoise::new(AreaCleanupConfig {
        max_area: args.cleanup_max_area,
    });
    let mut full_detector = if args.compare_full {
        let mut full_config = ArucoDetectorConfig::default();
        full_config.dictionary = args.dictionary;
        full_config.max_correction_bits = dictionary(args.dictionary).max_correction_bits;
        full_config.quads.contour_algorithm =
            eidos_contour::ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing;
        Some(ArucoDetector::new(full_config))
    } else {
        None
    };
    let mut run_length =
        ConnectedComponents::with_algorithm(ConnectedComponentsAlgorithm::RunLength);
    let mut tile_roi_scratch = TileRoiScratch::default();
    let mut luma_tile_scratch = LumaTileRoiScratch::default();
    let mut ccl_parallel_workers = (0..args.mask_row_bands.max(1))
        .map(|_| ConnectedComponents::with_algorithm(ConnectedComponentsAlgorithm::RunLength))
        .collect::<Vec<_>>();
    let mut bright_run_length =
        ConnectedComponents::with_algorithm(ConnectedComponentsAlgorithm::RunLength);
    let mut block2x2 =
        ConnectedComponents::with_algorithm(ConnectedComponentsAlgorithm::Block2x2RunLength);
    let mut block_decision_tree =
        ConnectedComponents::with_algorithm(ConnectedComponentsAlgorithm::BlockDecisionTree);
    let mut quad_finder = CandidateQuadFinder::new_with_external_only(
        CandidateQuadFinderConfig {
            min_width: args.min_width,
            min_height: args.min_height,
            min_points: 4,
            contour_algorithm: args.roi_contour_algorithm,
            douglas_peucker_fraction_x1000: args.quad_dp_fraction_x1000,
            douglas_peucker_min_x100: args.quad_dp_min_x100,
            preserve_contour_points: args.quad_preserve_contour_points,
        },
        args.roi_contour_external_only(),
    );
    if args.roi_timing_diagnostics {
        quad_finder.set_contour_metrics_level(CvMetricsLevel::Detailed);
    }
    let mut min_rect_contours = ContourFinder::new(ContourFinderConfig {
        external_only: args.roi_contour_external_only(),
        algorithm: args.roi_contour_algorithm,
        approximation: ContourApproximationMode::None,
        output_filter: Some(ContourOutputFilterConfig {
            min_width: args.min_width,
            min_height: args.min_height,
            min_points: 4,
        }),
        ..ContourFinderConfig::default()
    });
    let mut single_trace_contours = ContourFinder::new(ContourFinderConfig {
        external_only: args.roi_contour_external_only(),
        algorithm: args.roi_contour_algorithm,
        approximation: contour_approximation_for_candidate_source(args),
        output_filter: Some(ContourOutputFilterConfig {
            min_width: args.min_width,
            min_height: args.min_height,
            min_points: 4,
        }),
        ..ContourFinderConfig::default()
    });
    let mut single_trace_quad_extractor = ContourQuadExtractor::new(ContourQuadExtractionConfig {
        min_width: args.min_width,
        min_height: args.min_height,
        min_points: 4,
        douglas_peucker: Some(DouglasPeuckerConfig {
            epsilon: 0.0,
            closed: true,
            epsilon_policy: DouglasPeuckerEpsilonPolicy::PerimeterFraction {
                fraction: args.quad_dp_fraction_x1000 as f32 / 1000.0,
                min: args.quad_dp_min_x100 as f32 / 100.0,
            },
        }),
    });
    let dictionary = dictionary(args.dictionary);
    let mut decoder = QuadDetectionDecoder::new_with_config(
        dictionary,
        QuadDetectionDecoderConfig {
            max_correction_bits: args
                .decode_corrections
                .unwrap_or(dictionary.max_correction_bits),
            sampler: BitGridSamplerConfig {
                marker_size: dictionary.marker_size,
                threshold: args.decode_threshold,
                border_bits: args.decode_border_bits,
                sample_mode: args.decode_sample_mode,
            },
        },
    );
    let mut roi_quads = ArucoQuads::default();
    let mut detections = ArucoDetections::default();
    let mut component_rois = Vec::new();
    let mut scored_rois = Vec::new();
    let mut hull_dp_scratch = DouglasPeuckerQuadScratch::default();
    let mut roi_morph_scratch = RoiMorphScratch::default();
    if args.total_only {
        return run_total_only(
            raw_gray,
            out,
            arg_value(&raw, "--csv").map(PathBuf::from),
            arg_value(&raw, "--detections-csv").map(PathBuf::from),
            arg_value(&raw, "--quads-csv").map(PathBuf::from),
            arg_value(&raw, "--rois-csv").map(PathBuf::from),
            arg_value(&raw, "--components-csv").map(PathBuf::from),
            args,
            &mut reader,
            &mut raw_frame,
            &mut src,
            &mut equalize,
            &mut mask,
            &mut cleanup_mask,
            &mut run_image,
            &mut bright_run_image,
            &mut bright_run_scratch,
            &mut compact_run_image,
            &mut bitmask_image,
            &mut weak_compact_run_image,
            &mut mask_prep,
            &mut high_pass_threshold,
            &mut high_pass_run_bands,
            &mut compact_high_pass_run_bands,
            &mut compact_high_pass_mask_bands,
            &mut bitmask_high_pass_bands,
            &mut bright_high_pass_run_bands,
            &mut dual_high_pass_run_bands,
            &mut roi_high_pass_threshold,
            &mut bright_high_pass_threshold,
            &mut morphology_open3x3,
            &mut sparse_pruner,
            &mut majority_filter,
            &mut remove_small_noise,
            &mut run_length,
            &mut tile_roi_scratch,
            &mut ccl_parallel_workers,
            &mut bright_run_length,
            &mut block2x2,
            &mut block_decision_tree,
            &mut quad_finder,
            &mut decoder,
            &mut roi_quads,
            &mut detections,
            &mut roi_morph_scratch,
            &mut component_rois,
            &mut scored_rois,
        );
    }
    let mut stats = Stats::default();
    let csv_path = arg_value(&raw, "--csv").map(PathBuf::from);
    let count_baseline_csv = arg_value(&raw, "--count-baseline-csv").map(PathBuf::from);
    let fail_on_count_mismatch = flag_present(&raw, "--fail-on-count-mismatch");
    let mask_raw_path = arg_value(&raw, "--mask-raw").map(PathBuf::from);
    let mut csv = if let Some(path) = &csv_path {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut writer = BufWriter::new(File::create(path)?);
        writeln!(
            writer,
            "frame,full_candidates,full_detections,components,prefiltered,pre_merge_rois,pre_merge_roi_area,pre_merge_max_roi_area,merged_rois,merged_roi_area,merged_max_roi_area,roi_quads,roi_detections,bbox_detections,rejected_width,rejected_height,rejected_area_low,rejected_area_high,rejected_extent_low,rejected_extent_high,rejected_aspect,threshold_us,rle_us,block2x2_us,bright_roi_us,roi_us,total_estimated_us,total_slack_us,mask_slack_us,ccl_slack_us,roi_slack_us,run_count,zero_overlap_runs,single_overlap_runs,multi_overlap_runs,previous_index_advances,overlap_scan_iterations,root_finds,root_canonical_hits,root_full_walks,union_attempts,parent_rewrites"
        )?;
        Some(writer)
    } else {
        None
    };
    let mut mask_raw = if let Some(path) = &mask_raw_path {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        Some(BufWriter::new(File::create(path)?))
    } else {
        None
    };

    loop {
        match reader.read_exact(&mut raw_frame) {
            Ok(()) => {}
            Err(err) if err.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(err) => return Err(err.into()),
        }
        copy_gray_to_frame(&raw_frame, &mut src)?;
        apply_luma_preprocess(args, &mut src, &mut raw_frame, &mut equalize)?;

        let mut full_candidates = 0usize;
        let mut full_detections = 0usize;
        if let Some(detector) = &mut full_detector {
            let start = Instant::now();
            let full = detector.apply_with_report(src.as_frame())?;
            stats.full_detector.push(start.elapsed());
            full_detections = full.detections.items.len();
            stats.full_detector_detections.push(full_detections);
            full_candidates = full
                .report
                .stage(DetectorStage::CandidateSource)
                .map(|stage| stage.output_count)
                .unwrap_or(0);
            stats.full_detector_candidates.push(full_candidates);
        }

        let threshold_start = Instant::now();
        let mut bright_roi_runs_prepared = false;
        let mut threshold_diagnostics = eidos_mask::AdaptiveMeanThresholdDiagnostics::default();
        match args.mask_mode {
            MaskMode::AdaptiveMean => {
                if !matches!(
                    args.binary_path,
                    BinaryPath::Mask | BinaryPath::BitMask | BinaryPath::MaskCompactRuns
                ) {
                    return Err(
                        "--binary-path runs/compact-runs currently require --mask-mode box-high-pass"
                            .into(),
                    );
                }
                if args.mask_row_bands == 1 {
                    mask_prep.apply(ArucoMaskPrepArgs {
                        src: src.as_frame(),
                        dst: &mut mask,
                    })?;
                    threshold_diagnostics = mask_prep.diagnostics();
                } else {
                    let band_height = args.height.div_ceil(args.mask_row_bands).max(1);
                    for row_start in (0..args.height).step_by(band_height) {
                        let row_end = row_start.saturating_add(band_height).min(args.height);
                        mask_prep.apply_row_range(
                            ArucoMaskPrepArgs {
                                src: src.as_frame(),
                                dst: &mut mask,
                            },
                            row_start,
                            row_end,
                        )?;
                        let band_diagnostics = mask_prep.diagnostics();
                        threshold_diagnostics.column_init_ns = threshold_diagnostics
                            .column_init_ns
                            .saturating_add(band_diagnostics.column_init_ns);
                        threshold_diagnostics.column_update_ns = threshold_diagnostics
                            .column_update_ns
                            .saturating_add(band_diagnostics.column_update_ns);
                        threshold_diagnostics.threshold_rows_ns = threshold_diagnostics
                            .threshold_rows_ns
                            .saturating_add(band_diagnostics.threshold_rows_ns);
                        threshold_diagnostics.rows_processed = threshold_diagnostics
                            .rows_processed
                            .saturating_add(band_diagnostics.rows_processed);
                    }
                }
                if args.binary_path == BinaryPath::MaskCompactRuns {
                    compact_run_image.rebuild_from_mask(&mask)?;
                } else if args.binary_path == BinaryPath::BitMask {
                    bitmask_image.rebuild_from_mask(&mask)?;
                }
            }
            MaskMode::FixedDark => match args.binary_path {
                BinaryPath::Mask => {
                    threshold_dark_to_mask(
                        &raw_frame,
                        args.width,
                        args.height,
                        args.fixed_threshold,
                        &mut mask,
                    )?;
                }
                BinaryPath::Runs => {
                    emit_fixed_dark_runs(
                        &raw_frame,
                        args.width,
                        args.height,
                        args.fixed_threshold,
                        &mut run_image,
                        &mut bright_run_scratch,
                    )?;
                }
                BinaryPath::CompactRuns | BinaryPath::MaskCompactRuns => {
                    threshold_dark_to_mask(
                        &raw_frame,
                        args.width,
                        args.height,
                        args.fixed_threshold,
                        &mut mask,
                    )?;
                    compact_run_image.rebuild_from_mask(&mask)?;
                }
                BinaryPath::BitMask => {
                    threshold_dark_to_mask(
                        &raw_frame,
                        args.width,
                        args.height,
                        args.fixed_threshold,
                        &mut mask,
                    )?;
                    bitmask_image.rebuild_from_mask(&mask)?;
                }
            },
            MaskMode::GradientEdge => match args.binary_path {
                BinaryPath::Mask => {
                    threshold_gradient_to_mask(
                        &raw_frame,
                        args.width,
                        args.height,
                        args.fixed_threshold,
                        &mut mask,
                    )?;
                }
                BinaryPath::Runs => {
                    emit_gradient_runs(
                        &raw_frame,
                        args.width,
                        args.height,
                        args.fixed_threshold,
                        &mut run_image,
                        &mut bright_run_scratch,
                    )?;
                }
                BinaryPath::CompactRuns | BinaryPath::MaskCompactRuns => {
                    threshold_gradient_to_mask(
                        &raw_frame,
                        args.width,
                        args.height,
                        args.fixed_threshold,
                        &mut mask,
                    )?;
                    compact_run_image.rebuild_from_mask(&mask)?;
                }
                BinaryPath::BitMask => {
                    threshold_gradient_to_mask(
                        &raw_frame,
                        args.width,
                        args.height,
                        args.fixed_threshold,
                        &mut mask,
                    )?;
                    bitmask_image.rebuild_from_mask(&mask)?;
                }
            },
            MaskMode::BoxLocalHighPass => {
                if args.mask_row_bands != 1
                    && !matches!(
                        args.binary_path,
                        BinaryPath::Runs | BinaryPath::CompactRuns | BinaryPath::BitMask
                    )
                {
                    return Err(
                        "--mask-row-bands currently applies only to adaptive-mean or box-high-pass runs/compact-runs/bitmask"
                            .into(),
                    );
                }
                match (args.binary_path, args.mask_cleanup) {
                    (BinaryPath::Runs, cleanup) if cleanup != MaskCleanup::None => {
                        return Err(
                            "--mask-cleanup currently supports --binary-path mask, bitmask, or compact-runs"
                                .into(),
                        );
                    }
                    (BinaryPath::CompactRuns, cleanup) if cleanup != MaskCleanup::None => {
                        high_pass_threshold.apply(ThresholdArgs {
                            src: src.as_frame(),
                            dst: &mut mask,
                        })?;
                    }
                    (BinaryPath::BitMask, cleanup) if cleanup != MaskCleanup::None => {
                        high_pass_threshold.apply(ThresholdArgs {
                            src: src.as_frame(),
                            dst: &mut mask,
                        })?;
                    }
                    _ => match args.binary_path {
                        BinaryPath::Mask => {
                            high_pass_threshold.apply(ThresholdArgs {
                                src: src.as_frame(),
                                dst: &mut mask,
                            })?;
                        }
                        BinaryPath::MaskCompactRuns => {
                            high_pass_threshold.apply(ThresholdArgs {
                                src: src.as_frame(),
                                dst: &mut mask,
                            })?;
                            compact_run_image.rebuild_from_mask(&mask)?;
                        }
                        BinaryPath::Runs => {
                            if args.bright_roi
                                && args.bright_roi_single_pass
                                && !args.bright_roi_deferred
                                && args.bright_roi_fixed_threshold.is_none()
                            {
                                apply_high_pass_dark_bright_runs_row_bands(
                                    &args,
                                    src.as_frame(),
                                    &mut run_image,
                                    None,
                                    &mut dual_high_pass_run_bands,
                                )?;
                                bright_roi_runs_prepared = true;
                            } else if args.run_bands_direct && args.mask_row_bands > 1 {
                                apply_high_pass_runs_to_row_bands(
                                    &args,
                                    src.as_frame(),
                                    &mut high_pass_run_bands,
                                    ThresholdPolarity::BinaryInv,
                                )?;
                            } else if args.mask_row_bands == 1 {
                                high_pass_threshold.apply_runs(src.as_frame(), &mut run_image)?;
                            } else {
                                apply_high_pass_runs_row_bands(
                                    &args,
                                    src.as_frame(),
                                    &mut run_image,
                                    &mut high_pass_run_bands,
                                )?;
                            }
                        }
                        BinaryPath::CompactRuns => {
                            if args.run_bands_direct && args.mask_row_bands > 1 {
                                if mask_raw.is_some() {
                                    apply_high_pass_compact_runs_to_row_bands_with_mask(
                                        &args,
                                        src.as_frame(),
                                        &mut compact_high_pass_run_bands,
                                        &mut compact_high_pass_mask_bands,
                                        ThresholdPolarity::BinaryInv,
                                    )?;
                                } else {
                                    apply_high_pass_compact_runs_to_row_bands(
                                        &args,
                                        src.as_frame(),
                                        &mut compact_high_pass_run_bands,
                                        ThresholdPolarity::BinaryInv,
                                    )?;
                                }
                            } else {
                                high_pass_threshold
                                    .apply_compact_runs(src.as_frame(), &mut compact_run_image)?;
                            }
                        }
                        BinaryPath::BitMask => {
                            high_pass_threshold
                                .apply_bitmask(src.as_frame(), &mut bitmask_image)?;
                        }
                    },
                }
                threshold_diagnostics = high_pass_threshold.diagnostics();
            }
        }
        if args.effective_roi_mask_mode() == RoiMaskMode::FullWeakRuns {
            roi_high_pass_threshold
                .apply_compact_runs(src.as_frame(), &mut weak_compact_run_image)?;
        }
        let threshold_op_elapsed = threshold_start.elapsed();
        stats.threshold_column_init.push(Duration::from_nanos(
            threshold_diagnostics.column_init_ns as u64,
        ));
        stats.threshold_column_update.push(Duration::from_nanos(
            threshold_diagnostics.column_update_ns as u64,
        ));
        stats.threshold_rows.push(Duration::from_nanos(
            threshold_diagnostics.threshold_rows_ns as u64,
        ));
        let ccl_filter = component_filter_config(args);
        let start = Instant::now();
        if args.tile_roi_proposal {
            propose_tile_roi_components_from_compact_run_bands(
                args,
                &compact_high_pass_run_bands,
                &mut tile_roi_scratch,
            );
        } else if args.binary_path == BinaryPath::Runs {
            if args.roi_ccl != RoiCcl::RunLength {
                return Err("--binary-path runs currently requires --roi-ccl run-length".into());
            }
            if args.run_bands_direct
                && args.mask_row_bands > 1
                && args.mask_mode == MaskMode::BoxLocalHighPass
            {
                let band_count = args
                    .mask_row_bands
                    .max(1)
                    .min(args.height)
                    .min(high_pass_run_bands.len());
                run_length.apply_sorted_binary_runs_without_label_image_with_component_filter(
                    args.width as u32,
                    args.height as u32,
                    high_pass_run_bands[..band_count]
                        .iter()
                        .flat_map(|(_, runs)| runs.iter().copied()),
                    high_pass_run_count(&high_pass_run_bands, band_count),
                    ccl_filter,
                )?;
            } else {
                run_length.apply_run_image_without_label_image_with_component_filter(
                    &run_image, ccl_filter,
                )?;
            }
        } else if args.binary_path == BinaryPath::CompactRuns
            && args.run_bands_direct
            && args.mask_row_bands > 1
            && args.mask_mode == MaskMode::BoxLocalHighPass
        {
            if args.roi_ccl != RoiCcl::RunLength {
                return Err(
                    "--binary-path compact-runs currently requires --roi-ccl run-length".into(),
                );
            }
            let band_count = args
                .mask_row_bands
                .max(1)
                .min(args.height)
                .min(compact_high_pass_run_bands.len());
            let bands = compact_high_pass_run_bands[..band_count]
                .iter()
                .map(|(_, runs, row_start)| (*row_start, runs));
            let run_count_hint =
                compact_high_pass_run_count(&compact_high_pass_run_bands, band_count);
            if args.ccl_tile_preclip {
                prepare_ccl_tile_preclip_from_compact_run_bands(
                    args,
                    &compact_high_pass_run_bands,
                    &mut tile_roi_scratch,
                );
                run_length.apply_sorted_binary_runs_without_label_image_with_component_filter(
                    args.width as u32,
                    args.height as u32,
                    TilePreclipCompactRunBandIter::new(
                        &compact_high_pass_run_bands,
                        band_count,
                        &tile_roi_scratch,
                        args,
                    ),
                    run_count_hint,
                    ccl_filter,
                )?;
            } else if args.ccl_run_dilate_x > 0 {
                run_length.apply_sorted_binary_runs_without_label_image_with_component_filter(
                    args.width as u32,
                    args.height as u32,
                    DilatedCompactRunBandIter::new(
                        &compact_high_pass_run_bands,
                        band_count,
                        args.ccl_run_dilate_x,
                        args.width,
                    ),
                    run_count_hint,
                    ccl_filter,
                )?;
            } else if args.ccl_min_run_width > 1 {
                run_length.apply_sorted_binary_runs_without_label_image_with_component_filter(
                    args.width as u32,
                    args.height as u32,
                    MinWidthCompactRunBandIter::new(
                        &compact_high_pass_run_bands,
                        band_count,
                        args.ccl_min_run_width,
                    ),
                    run_count_hint,
                    ccl_filter,
                )?;
            } else if args.ccl_row_merge_gap > 0 {
                run_length.apply_sorted_binary_runs_without_label_image_with_component_filter(
                    args.width as u32,
                    args.height as u32,
                    MergedCompactRunBandIter::new(
                        &compact_high_pass_run_bands,
                        band_count,
                        args.ccl_row_merge_gap,
                    ),
                    run_count_hint,
                    ccl_filter,
                )?;
            } else if args.ccl_prune_isolated_run_width > 0 {
                run_length.apply_sorted_binary_runs_without_label_image_with_component_filter(
                    args.width as u32,
                    args.height as u32,
                    PrunedCompactRunBandIter::new(
                        &compact_high_pass_run_bands,
                        band_count,
                        args.ccl_prune_isolated_run_width,
                        args.ccl_prune_isolated_run_gap,
                    ),
                    run_count_hint,
                    ccl_filter,
                )?;
            } else if args.ccl_parallel_bands {
                #[cfg(feature = "rayon")]
                {
                    let worker_count = args
                        .rayon_threads
                        .unwrap_or(band_count)
                        .max(1)
                        .min(band_count)
                        .min(ccl_parallel_workers.len());
                    run_length
                        .apply_compact_run_bands_parallel_without_label_image_with_component_filter(
                            args.width as u32,
                            args.height as u32,
                            bands,
                            run_count_hint,
                            ccl_filter,
                            &mut ccl_parallel_workers[..worker_count],
                        )?;
                }
                #[cfg(not(feature = "rayon"))]
                unreachable!("--ccl-parallel-bands is rejected without the rayon feature");
            } else {
                run_length.apply_compact_run_bands_without_label_image_with_component_filter(
                    args.width as u32,
                    args.height as u32,
                    bands,
                    run_count_hint,
                    ccl_filter,
                )?;
            }
        } else if matches!(
            args.binary_path,
            BinaryPath::CompactRuns | BinaryPath::MaskCompactRuns
        ) {
            if args.roi_ccl != RoiCcl::RunLength {
                return Err(
                    "--binary-path compact-runs/mask-compact-runs currently requires --roi-ccl run-length"
                        .into(),
                );
            }
            run_length.apply_compact_run_image_without_label_image_with_component_filter(
                &compact_run_image,
                ccl_filter,
            )?;
        } else if args.binary_path == BinaryPath::BitMask {
            if args.roi_ccl != RoiCcl::RunLength {
                return Err("--binary-path bitmask currently requires --roi-ccl run-length".into());
            }
            run_length.apply_bitmask_without_label_image_with_component_filter(
                &bitmask_image,
                ccl_filter,
            )?;
        } else if args.roi_ccl == RoiCcl::RunLengthBanded {
            run_length.apply_run_length_banded_without_label_image_with_component_filter(
                ConnectedComponentsArgs { mask: &mask },
                args.ccl_bands,
                Some(ccl_filter),
            )?;
        } else {
            run_length.apply_without_label_image_with_component_filter(
                ConnectedComponentsArgs { mask: &mask },
                ccl_filter,
            )?;
        }
        let run_elapsed = start.elapsed();
        let run_diagnostics = run_length.diagnostics();
        let component_count = if args.tile_roi_proposal {
            tile_roi_scratch.components.items.len()
        } else {
            run_diagnostics.component_count
        };
        let kept_components = if args.tile_roi_proposal {
            tile_roi_scratch.components.items.len()
        } else {
            run_length.components().items.len()
        };
        let run_filter = filtered_component_stats(kept_components, component_count);
        stats.run_length.push(run_elapsed);
        stats
            .run_length_scan
            .push(Duration::from_nanos(if args.tile_roi_proposal {
                run_elapsed.as_nanos().min(u128::from(u64::MAX)) as u64
            } else {
                run_diagnostics.scan_ns as u64
            }));
        stats
            .run_length_finalize
            .push(Duration::from_nanos(if args.tile_roi_proposal {
                0
            } else {
                run_diagnostics.finalize_ns as u64
            }));
        stats
            .run_length_row_scan
            .push(Duration::from_nanos(if args.tile_roi_proposal {
                0
            } else {
                run_diagnostics.row_scan_ns as u64
            }));
        stats
            .run_length_run_emit
            .push(Duration::from_nanos(if args.tile_roi_proposal {
                0
            } else {
                run_diagnostics.run_emit_ns as u64
            }));
        stats
            .run_length_overlap_resolve
            .push(Duration::from_nanos(if args.tile_roi_proposal {
                0
            } else {
                run_diagnostics.overlap_resolve_ns as u64
            }));
        stats
            .run_length_component_stats
            .push(Duration::from_nanos(if args.tile_roi_proposal {
                0
            } else {
                run_diagnostics.component_stat_update_ns as u64
            }));
        stats
            .run_length_filter
            .push(Duration::from_nanos(if args.tile_roi_proposal {
                0
            } else {
                run_diagnostics.filter_ns as u64
            }));
        stats
            .run_length_final_compact
            .push(Duration::from_nanos(if args.tile_roi_proposal {
                0
            } else {
                run_diagnostics.final_compact_ns as u64
            }));
        stats.run_length_components.push(component_count);
        stats.run_length_prefiltered.push(run_filter.kept);
        stats.run_length_runs.push(if args.tile_roi_proposal {
            tile_roi_scratch.active_tile_count
        } else {
            run_diagnostics.run_count
        });
        stats
            .run_length_zero_overlap_runs
            .push(if args.tile_roi_proposal {
                tile_roi_scratch.active_tile_count
            } else {
                run_diagnostics.zero_overlap_run_count
            });
        stats
            .run_length_single_overlap_runs
            .push(if args.tile_roi_proposal {
                0
            } else {
                run_diagnostics.single_overlap_run_count
            });
        stats
            .run_length_multi_overlap_runs
            .push(if args.tile_roi_proposal {
                0
            } else {
                run_diagnostics.multi_overlap_run_count
            });
        stats.run_length_unions.push(if args.tile_roi_proposal {
            0
        } else {
            run_diagnostics.union_count
        });
        stats
            .run_length_previous_index_advances
            .push(if args.tile_roi_proposal {
                0
            } else {
                run_diagnostics.previous_index_advance_count
            });
        stats
            .run_length_overlap_scan_iterations
            .push(if args.tile_roi_proposal {
                0
            } else {
                run_diagnostics.overlap_scan_iteration_count
            });
        stats.run_length_root_finds.push(if args.tile_roi_proposal {
            0
        } else {
            run_diagnostics.root_find_count
        });
        stats
            .run_length_root_canonical_hits
            .push(if args.tile_roi_proposal {
                0
            } else {
                run_diagnostics.root_canonical_hit_count
            });
        stats
            .run_length_root_full_walks
            .push(if args.tile_roi_proposal {
                0
            } else {
                run_diagnostics.root_full_walk_count
            });
        stats
            .run_length_union_attempts
            .push(if args.tile_roi_proposal {
                0
            } else {
                run_diagnostics.union_attempt_count
            });
        stats
            .run_length_parent_rewrites
            .push(if args.tile_roi_proposal {
                0
            } else {
                run_diagnostics.parent_rewrite_count
            });
        stats
            .run_length_scratch_bytes
            .push(if args.tile_roi_proposal {
                scratch_tile_roi_capacity_bytes(&tile_roi_scratch)
            } else {
                run_length.scratch_capacity_bytes()
            });

        let cleanup_start = Instant::now();
        if args.mask_cleanup != MaskCleanup::None {
            apply_mask_cleanup(
                args.mask_cleanup,
                &mut mask,
                &mut cleanup_mask,
                &mut morphology_open3x3,
                &mut sparse_pruner,
                &mut majority_filter,
                &mut remove_small_noise,
            )?;
            if matches!(
                args.binary_path,
                BinaryPath::CompactRuns | BinaryPath::MaskCompactRuns
            ) {
                compact_run_image.rebuild_from_mask(&mask)?;
            } else if args.binary_path == BinaryPath::BitMask {
                bitmask_image.rebuild_from_mask(&mask)?;
            }
        }
        let cleanup_elapsed = cleanup_start.elapsed();

        let materialize_start = Instant::now();
        if mask_raw.is_some() {
            match args.binary_path {
                BinaryPath::Mask => {}
                BinaryPath::MaskCompactRuns => {}
                BinaryPath::Runs => run_image.write_mask(&mut mask)?,
                BinaryPath::CompactRuns if args.run_bands_direct && args.mask_row_bands > 1 => {}
                BinaryPath::CompactRuns => compact_run_image.write_mask(&mut mask)?,
                BinaryPath::BitMask => bitmask_image.write_mask(&mut mask)?,
            }
        }
        let materialize_elapsed = materialize_start.elapsed();
        let threshold_elapsed = threshold_op_elapsed
            .saturating_add(cleanup_elapsed)
            .saturating_add(materialize_elapsed);
        stats.threshold.push(threshold_elapsed);
        stats.threshold_materialize.push(materialize_elapsed);
        if let Some(writer) = &mut mask_raw {
            if args.binary_path == BinaryPath::CompactRuns
                && args.run_bands_direct
                && args.mask_row_bands > 1
            {
                let band_count = args
                    .mask_row_bands
                    .max(1)
                    .min(args.height)
                    .min(compact_high_pass_mask_bands.len());
                write_mask_byte_bands(
                    writer,
                    args.width,
                    &compact_high_pass_mask_bands[..band_count],
                )?;
            } else {
                write_mask_visible_rows(writer, &mask, args.width)?;
            }
        }

        let start = Instant::now();
        let mut block_filter = FilterStats::default();
        let mut block_elapsed = Duration::ZERO;
        if args.compare_block2x2 || args.roi_ccl == RoiCcl::Block2x2 {
            block2x2.apply_without_label_image_with_component_filter(
                ConnectedComponentsArgs { mask: &mask },
                ccl_filter,
            )?;
            let component_count = block2x2.diagnostics().component_count;
            let kept_components = block2x2.components().items.len();
            block_filter = filtered_component_stats(kept_components, component_count);
            block_elapsed = start.elapsed();
            stats.block2x2.push(block_elapsed);
            let block_diagnostics = block2x2.diagnostics();
            stats
                .block2x2_scan
                .push(Duration::from_nanos(block_diagnostics.scan_ns as u64));
            stats
                .block2x2_finalize
                .push(Duration::from_nanos(block_diagnostics.finalize_ns as u64));
            stats.block2x2_components.push(component_count);
            stats.block2x2_prefiltered.push(block_filter.kept);
            stats.rejected_width.push(block_filter.rejected_width);
            stats.rejected_height.push(block_filter.rejected_height);
            stats.rejected_area_low.push(block_filter.rejected_area_low);
            stats
                .rejected_area_high
                .push(block_filter.rejected_area_high);
            stats
                .rejected_extent_low
                .push(block_filter.rejected_extent_low);
            stats
                .rejected_extent_high
                .push(block_filter.rejected_extent_high);
            stats.rejected_aspect.push(block_filter.rejected_aspect);
            stats.block2x2_runs.push(block_diagnostics.run_count);
            stats
                .block2x2_scratch_bytes
                .push(block2x2.scratch_capacity_bytes());
        } else {
        }

        let start = Instant::now();
        let mut bdt_filter = FilterStats::default();
        let mut bdt_elapsed = Duration::ZERO;
        if args.compare_block_decision_tree || args.roi_ccl == RoiCcl::BlockDecisionTree {
            block_decision_tree.apply_without_label_image_with_component_filter(
                ConnectedComponentsArgs { mask: &mask },
                ccl_filter,
            )?;
            let component_count = block_decision_tree.diagnostics().component_count;
            let kept_components = block_decision_tree.components().items.len();
            bdt_filter = filtered_component_stats(kept_components, component_count);
            bdt_elapsed = start.elapsed();
            stats.block_decision_tree.push(bdt_elapsed);
            let bdt_diagnostics = block_decision_tree.diagnostics();
            stats
                .block_decision_tree_scan
                .push(Duration::from_nanos(bdt_diagnostics.scan_ns as u64));
            stats
                .block_decision_tree_finalize
                .push(Duration::from_nanos(bdt_diagnostics.finalize_ns as u64));
            stats.block_decision_tree_components.push(component_count);
            stats.block_decision_tree_prefiltered.push(bdt_filter.kept);
            stats
                .block_decision_tree_runs
                .push(bdt_diagnostics.run_count);
            stats
                .block_decision_tree_scratch_bytes
                .push(block_decision_tree.scratch_capacity_bytes());
        }
        let bright_roi_start = Instant::now();
        if args.bright_roi && !args.bright_roi_deferred {
            if bright_roi_runs_prepared {
                let band_count = args
                    .mask_row_bands
                    .max(1)
                    .min(args.height)
                    .min(dual_high_pass_run_bands.len());
                bright_run_length
                    .apply_sorted_binary_runs_without_label_image_with_component_filter(
                        args.width as u32,
                        args.height as u32,
                        dual_high_pass_run_bands[..band_count]
                            .iter()
                            .flat_map(|(_, _, runs)| runs.iter().copied()),
                        dual_bright_run_count(&dual_high_pass_run_bands, band_count),
                        bright_component_filter_config(args),
                    )?;
            } else if let Some(threshold) = args.bright_roi_fixed_threshold {
                emit_fixed_bright_runs(
                    &raw_frame,
                    args.width,
                    args.height,
                    threshold,
                    &mut bright_run_image,
                    &mut bright_run_scratch,
                )?;
            } else {
                apply_high_pass_runs_row_bands_with_polarity(
                    &args,
                    src.as_frame(),
                    &mut bright_run_image,
                    &mut bright_high_pass_run_bands,
                    ThresholdPolarity::Binary,
                )?;
            }
            if !bright_roi_runs_prepared {
                bright_run_length.apply_run_image_without_label_image_with_component_filter(
                    &bright_run_image,
                    bright_component_filter_config(args),
                )?;
            }
        }
        let bright_roi_elapsed = if args.bright_roi {
            bright_roi_start.elapsed()
        } else {
            Duration::ZERO
        };
        stats.bright_roi_proposal.push(bright_roi_elapsed);

        let selected_filter = if args.tile_roi_proposal {
            run_filter
        } else {
            match args.roi_ccl {
                RoiCcl::RunLength | RoiCcl::RunLengthBanded => run_filter,
                RoiCcl::Block2x2 => block_filter,
                RoiCcl::BlockDecisionTree => bdt_filter,
            }
        };
        let selected_component_count = if args.tile_roi_proposal {
            component_count
        } else {
            match args.roi_ccl {
                RoiCcl::RunLength | RoiCcl::RunLengthBanded => component_count,
                RoiCcl::Block2x2 => block2x2.diagnostics().component_count,
                RoiCcl::BlockDecisionTree => block_decision_tree.diagnostics().component_count,
            }
        };
        if args.roi_ccl != RoiCcl::Block2x2 {
            stats.rejected_width.push(selected_filter.rejected_width);
            stats.rejected_height.push(selected_filter.rejected_height);
            stats
                .rejected_area_low
                .push(selected_filter.rejected_area_low);
            stats
                .rejected_area_high
                .push(selected_filter.rejected_area_high);
            stats
                .rejected_extent_low
                .push(selected_filter.rejected_extent_low);
            stats
                .rejected_extent_high
                .push(selected_filter.rejected_extent_high);
            stats.rejected_aspect.push(selected_filter.rejected_aspect);
        }

        let roi_total_start = Instant::now();
        let roi_start = Instant::now();
        roi_quads.items.clear();
        component_rois.clear();
        scored_rois.clear();
        let mut frame_zero_quad_rois = 0usize;
        let mut frame_zero_quad_roi_us = 0u128;
        let mut frame_zero_quad_roi_area = 0usize;
        let mut frame_zero_quad_area_bands = [0usize; ROI_AREA_BANDS.len()];
        let roi_components = if args.tile_roi_proposal {
            &tile_roi_scratch.components
        } else {
            match args.roi_ccl {
                RoiCcl::RunLength | RoiCcl::RunLengthBanded => run_length.components(),
                RoiCcl::Block2x2 => block2x2.components(),
                RoiCcl::BlockDecisionTree => block_decision_tree.components(),
            }
        };
        let score_rois = args.max_rois != usize::MAX;
        if args.rescue_min_extent_percent.is_none() {
            for component in roi_components.items.iter().copied() {
                let roi = component_roi(component, args);
                component_rois.push(roi);
                if score_rois {
                    scored_rois.push((component_score(component), roi));
                }
            }
        } else {
            for component in roi_components
                .items
                .iter()
                .copied()
                .filter(|component| component_passes_for_roi_proposal(*component, args))
            {
                let roi = component_roi(component, args);
                component_rois.push(roi);
                if score_rois {
                    scored_rois.push((component_score(component), roi));
                }
            }
        }

        let mut bbox_detections = 0usize;
        if args.compare_bbox_decode {
            let bbox_start = Instant::now();
            roi_quads.items.clear();
            for component in
                roi_components.items.iter().copied().filter(|component| {
                    component_passes_after_component_prefilter(*component, args)
                })
            {
                roi_quads.items.push(component_bbox_quad(component));
            }
            decoder.apply_into(
                DecodeQuadsArgs {
                    frame: src.as_frame(),
                    quads: &roi_quads,
                },
                &mut detections,
            )?;
            postprocess_detections(args, &raw_frame, &mut detections);
            stats.bbox_decode_total.push(bbox_start.elapsed());
            stats.bbox_candidate_quads.push(roi_quads.items.len());
            bbox_detections = detections.items.len();
            stats.bbox_detections.push(bbox_detections);
            roi_quads.items.clear();
        }
        let pre_merge_roi_count = component_rois.len();
        let pre_merge_roi_area = total_roi_area(&component_rois);
        let pre_merge_max_roi_area = max_roi_area(&component_rois);
        merge_rois(&mut component_rois, args);
        dedupe_rois(&mut component_rois, args);
        if score_rois && component_rois.len() > args.max_rois {
            scored_rois.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
            component_rois.clear();
            for (_, roi) in scored_rois.iter().copied().take(args.max_rois) {
                component_rois.push(roi);
            }
            merge_rois(&mut component_rois, args);
            dedupe_rois(&mut component_rois, args);
        }
        append_fragment_cluster_rois(&mut component_rois, roi_components.items.as_slice(), args);
        if args.bright_roi && !args.bright_roi_deferred {
            append_bright_component_rois(
                &mut component_rois,
                bright_run_length.components().items.as_slice(),
                args,
            );
        }
        if args.luma_tile_rois {
            append_luma_tile_rois(
                args,
                &raw_frame,
                &mut luma_tile_scratch,
                &mut component_rois,
            );
            dedupe_rois(&mut component_rois, args);
        }
        expand_final_rois(&mut component_rois, args);
        let merged_roi_count = component_rois.len();
        let merged_roi_area = total_roi_area(&component_rois);
        let merged_max_roi_area = max_roi_area(&component_rois);
        let merged_top_roi_areas = top_roi_areas(&component_rois);
        let mut top_roi_timings = [RoiTimingRecord::default(); TOP_ROI_TIMING_COUNT];
        stats.roi_count.push(merged_roi_count);
        stats.roi_area_pixels.push(merged_roi_area);
        for roi in component_rois.iter().copied() {
            let before_quads = roi_quads.items.len();
            let roi_area = roi_area(roi);
            let mut contour_background_us = 0u128;
            let mut contour_background_clear_us = 0u128;
            let mut contour_background_scan_us = 0u128;
            let mut contour_label_setup_us = 0u128;
            let mut contour_raster_follow_us = 0u128;
            let mut contour_filter_us = 0u128;
            prepare_roi_quad_mask(
                args,
                src.as_frame(),
                &raw_frame,
                &mut mask,
                roi,
                Some(&run_image),
                if args.run_bands_direct && args.mask_row_bands > 1 {
                    Some((
                        &high_pass_run_bands,
                        args.mask_row_bands
                            .max(1)
                            .min(args.height)
                            .min(high_pass_run_bands.len()),
                    ))
                } else {
                    None
                },
                if args.binary_path == BinaryPath::CompactRuns
                    && args.run_bands_direct
                    && args.mask_row_bands > 1
                {
                    Some((
                        &compact_high_pass_run_bands,
                        args.mask_row_bands
                            .max(1)
                            .min(args.height)
                            .min(compact_high_pass_run_bands.len()),
                    ))
                } else {
                    None
                },
                Some(&bitmask_image),
                Some(
                    if args.effective_roi_mask_mode() == RoiMaskMode::FullWeakRuns {
                        &weak_compact_run_image
                    } else {
                        &compact_run_image
                    },
                ),
                &mut roi_high_pass_threshold,
            )?;
            apply_roi_fill_if_requested(args, &mut mask, roi, &mut roi_morph_scratch)?;
            let (empty_rows, non_empty_rows, foreground_pixels, foreground_runs, boundary_edges) =
                if args.roi_timing_diagnostics {
                    roi_activity(&mask, roi)?
                } else {
                    (0, 0, 0, 0, 0)
                };
            let roi_diag_start = args.roi_timing_diagnostics.then(Instant::now);
            match args.roi_report_mode {
                RoiReportMode::FastNoReport => {
                    if args.roi_timing_diagnostics {
                        let (_, report) = quad_finder.apply_roi_quads_into_with_report(
                            CandidateQuadFinderRoiArgs { mask: &mask, roi },
                            &mut roi_quads,
                        )?;
                        contour_background_us = report.contour_background_elapsed.as_micros();
                        contour_background_clear_us =
                            report.contour_background_clear_elapsed.as_micros();
                        contour_background_scan_us =
                            report.contour_background_scan_elapsed.as_micros();
                        contour_label_setup_us = report.contour_label_setup_elapsed.as_micros();
                        contour_raster_follow_us = report.contour_raster_follow_elapsed.as_micros();
                        contour_filter_us = report.filter_elapsed.as_micros();
                    } else {
                        quad_finder.apply_roi_quads_into(
                            CandidateQuadFinderRoiArgs { mask: &mask, roi },
                            &mut roi_quads,
                        )?;
                    }
                }
                RoiReportMode::Reported => {
                    let quads = quad_finder
                        .apply_roi(CandidateQuadFinderRoiArgs { mask: &mask, roi })?
                        .0;
                    roi_quads.items.extend(quads.items.iter().copied());
                }
            }
            match args.quad_proposal_mode {
                QuadProposalMode::DouglasPeucker => {}
                QuadProposalMode::MinAreaRect => {
                    roi_quads.items.truncate(before_quads);
                    apply_roi_min_area_rect_quads_into(
                        args,
                        &mut min_rect_contours,
                        &mask,
                        roi,
                        &mut roi_quads,
                    )?;
                }
                QuadProposalMode::SideLineFit => {
                    roi_quads.items.truncate(before_quads);
                    apply_roi_side_line_fit_quads_into(
                        args,
                        &mut min_rect_contours,
                        &mask,
                        roi,
                        &mut roi_quads,
                    )?;
                }
                QuadProposalMode::RunBoundaryHullDp
                | QuadProposalMode::RunBoundaryExtrema
                | QuadProposalMode::RoiBox
                | QuadProposalMode::DouglasPeuckerSelectiveRunBoundaryExtrema
                | QuadProposalMode::DouglasPeuckerPlusRunBoundaryHullDp
                | QuadProposalMode::DouglasPeuckerPlusRunBoundaryExtrema
                | QuadProposalMode::DouglasPeuckerFallbackRunBoundaryHullDp
                | QuadProposalMode::DouglasPeuckerFallbackRunBoundaryExtrema => {}
                QuadProposalMode::DouglasPeuckerPlusMinAreaRect => {
                    apply_roi_min_area_rect_quads_into(
                        args,
                        &mut min_rect_contours,
                        &mask,
                        roi,
                        &mut roi_quads,
                    )?;
                }
                QuadProposalMode::DouglasPeuckerPlusSideLineFit => {
                    apply_roi_side_line_fit_quads_into(
                        args,
                        &mut min_rect_contours,
                        &mask,
                        roi,
                        &mut roi_quads,
                    )?;
                }
                QuadProposalMode::DouglasPeuckerPlusHull => {
                    let dp_quads = roi_quads.items.len().saturating_sub(before_quads);
                    if should_apply_plus_hull_after_dp(args, roi, dp_quads) {
                        apply_roi_hull_dp_quads_into(
                            args,
                            &mut min_rect_contours,
                            &mut hull_dp_scratch,
                            &mut roi_morph_scratch,
                            &mask,
                            roi,
                            &mut roi_quads,
                        )?;
                    }
                }
                QuadProposalMode::DouglasPeuckerPlusSideLineFitPlusMinAreaRect => {
                    apply_roi_side_line_fit_quads_into(
                        args,
                        &mut min_rect_contours,
                        &mask,
                        roi,
                        &mut roi_quads,
                    )?;
                    apply_roi_min_area_rect_quads_into(
                        args,
                        &mut min_rect_contours,
                        &mask,
                        roi,
                        &mut roi_quads,
                    )?;
                }
                QuadProposalMode::DouglasPeuckerFallbackMinAreaRect => {
                    if roi_quads.items.len() == before_quads {
                        apply_roi_min_area_rect_quads_into(
                            args,
                            &mut min_rect_contours,
                            &mask,
                            roi,
                            &mut roi_quads,
                        )?;
                    }
                }
                QuadProposalMode::DouglasPeuckerFallbackSideLineFit => {
                    if roi_quads.items.len() == before_quads {
                        apply_roi_side_line_fit_quads_into(
                            args,
                            &mut min_rect_contours,
                            &mask,
                            roi,
                            &mut roi_quads,
                        )?;
                    }
                }
                QuadProposalMode::DouglasPeuckerFallbackHull => {
                    if roi_quads.items.len() == before_quads {
                        apply_roi_hull_dp_quads_into(
                            args,
                            &mut min_rect_contours,
                            &mut hull_dp_scratch,
                            &mut roi_morph_scratch,
                            &mask,
                            roi,
                            &mut roi_quads,
                        )?;
                    }
                }
                QuadProposalMode::DouglasPeuckerFallbackCloseHull => {
                    if roi_quads.items.len() == before_quads {
                        close5x5_roi(&mut mask, roi, &mut roi_morph_scratch)?;
                        quad_finder.apply_roi_quads_into(
                            CandidateQuadFinderRoiArgs { mask: &mask, roi },
                            &mut roi_quads,
                        )?;
                        if roi_quads.items.len() == before_quads {
                            apply_roi_hull_dp_quads_into(
                                args,
                                &mut min_rect_contours,
                                &mut hull_dp_scratch,
                                &mut roi_morph_scratch,
                                &mask,
                                roi,
                                &mut roi_quads,
                            )?;
                        }
                    }
                }
            }
            if let Some(start) = roi_diag_start {
                let elapsed_us = start.elapsed().as_micros();
                let quads = roi_quads.items.len().saturating_sub(before_quads);
                add_roi_area_band_sample(
                    &mut stats.roi_area_bands,
                    RoiTimingRecord {
                        area: roi_area,
                        elapsed_us,
                        quads,
                        contour_background_us,
                        contour_background_clear_us,
                        contour_background_scan_us,
                        contour_label_setup_us,
                        contour_raster_follow_us,
                        contour_filter_us,
                        empty_rows,
                        non_empty_rows,
                        foreground_pixels,
                        foreground_runs,
                        boundary_edges,
                    },
                );
                stats.roi_quad_correlation.push(RoiTimingRecord {
                    area: roi_area,
                    elapsed_us,
                    quads,
                    contour_background_us,
                    contour_background_clear_us,
                    contour_background_scan_us,
                    contour_label_setup_us,
                    contour_raster_follow_us,
                    contour_filter_us,
                    empty_rows,
                    non_empty_rows,
                    foreground_pixels,
                    foreground_runs,
                    boundary_edges,
                });
                insert_top_roi_timing(
                    &mut top_roi_timings,
                    RoiTimingRecord {
                        area: roi_area,
                        elapsed_us,
                        quads,
                        contour_background_us,
                        contour_background_clear_us,
                        contour_background_scan_us,
                        contour_label_setup_us,
                        contour_raster_follow_us,
                        contour_filter_us,
                        empty_rows,
                        non_empty_rows,
                        foreground_pixels,
                        foreground_runs,
                        boundary_edges,
                    },
                );
                if quads == 0 {
                    frame_zero_quad_rois = frame_zero_quad_rois.saturating_add(1);
                    frame_zero_quad_roi_us = frame_zero_quad_roi_us.saturating_add(elapsed_us);
                    frame_zero_quad_roi_area = frame_zero_quad_roi_area.saturating_add(roi_area);
                    stats
                        .zero_quad_contour_background
                        .push(duration_from_micros(contour_background_us));
                    stats
                        .zero_quad_contour_background_clear
                        .push(duration_from_micros(contour_background_clear_us));
                    stats
                        .zero_quad_contour_background_scan
                        .push(duration_from_micros(contour_background_scan_us));
                    stats
                        .zero_quad_contour_label_setup
                        .push(duration_from_micros(contour_label_setup_us));
                    stats
                        .zero_quad_contour_raster_follow
                        .push(duration_from_micros(contour_raster_follow_us));
                    stats
                        .zero_quad_contour_filter
                        .push(duration_from_micros(contour_filter_us));
                    add_roi_area_count(&mut frame_zero_quad_area_bands, roi_area);
                    insert_top_roi_timing(
                        &mut stats.top_zero_quad_roi_timings,
                        RoiTimingRecord {
                            area: roi_area,
                            elapsed_us,
                            quads,
                            contour_background_us,
                            contour_background_clear_us,
                            contour_background_scan_us,
                            contour_label_setup_us,
                            contour_raster_follow_us,
                            contour_filter_us,
                            empty_rows,
                            non_empty_rows,
                            foreground_pixels,
                            foreground_runs,
                            boundary_edges,
                        },
                    );
                }
            }
        }
        append_component_bbox_quads(&mut roi_quads, roi_components.items.as_slice(), args);
        append_component_bbox_fallback_quads(&mut roi_quads, roi_components.items.as_slice(), args);
        append_fragment_projected_quads(&mut roi_quads, roi_components.items.as_slice(), args);
        let roi_elapsed = roi_start.elapsed();
        stats.roi_contours.push(roi_elapsed);
        stats.roi_candidate_quads.push(roi_quads.items.len());

        expand_quads_before_decode_if_requested(args, &mut roi_quads);
        let decode_start = Instant::now();
        decoder.apply_into(
            DecodeQuadsArgs {
                frame: src.as_frame(),
                quads: &roi_quads,
            },
            &mut detections,
        )?;
        postprocess_detections(args, &raw_frame, &mut detections);
        stats.roi_decode.push(decode_start.elapsed());
        stats.roi_detections.push(detections.items.len());
        stats.roi_total.push(roi_total_start.elapsed());
        if let Some(writer) = &mut csv {
            let ccl_elapsed = if args.tile_roi_proposal {
                run_elapsed
            } else {
                match args.roi_ccl {
                    RoiCcl::RunLength | RoiCcl::RunLengthBanded => run_elapsed,
                    RoiCcl::Block2x2 => block_elapsed,
                    RoiCcl::BlockDecisionTree => bdt_elapsed,
                }
            };
            let estimated = threshold_elapsed
                .saturating_add(ccl_elapsed)
                .saturating_add(bright_roi_elapsed)
                .saturating_add(roi_elapsed);
            stats.estimated_total.push(estimated);
            let estimated_us = estimated.as_micros();
            let threshold_us = threshold_elapsed.as_micros();
            let ccl_us = ccl_elapsed.as_micros();
            let roi_us = roi_elapsed.as_micros();
            let total_slack_us = stage_slack_us(TOTAL_TARGET_US, estimated_us);
            let mask_slack_us = stage_slack_us(MASK_TARGET_US, threshold_us);
            let ccl_slack_us = stage_slack_us(CCL_TARGET_US, ccl_us);
            let roi_slack_us = stage_slack_us(ROI_TARGET_US, roi_us);
            let selected_run_count = if args.tile_roi_proposal {
                tile_roi_scratch.active_tile_count
            } else {
                match args.roi_ccl {
                    RoiCcl::RunLength | RoiCcl::RunLengthBanded => run_diagnostics.run_count,
                    RoiCcl::Block2x2 => block2x2.diagnostics().run_count,
                    RoiCcl::BlockDecisionTree => block_decision_tree.diagnostics().run_count,
                }
            };
            let selected_zero_overlap_runs = if args.tile_roi_proposal {
                tile_roi_scratch.active_tile_count
            } else {
                match args.roi_ccl {
                    RoiCcl::RunLength | RoiCcl::RunLengthBanded => {
                        run_diagnostics.zero_overlap_run_count
                    }
                    RoiCcl::Block2x2 => block2x2.diagnostics().zero_overlap_run_count,
                    RoiCcl::BlockDecisionTree => {
                        block_decision_tree.diagnostics().zero_overlap_run_count
                    }
                }
            };
            let selected_single_overlap_runs = if args.tile_roi_proposal {
                0
            } else {
                match args.roi_ccl {
                    RoiCcl::RunLength | RoiCcl::RunLengthBanded => {
                        run_diagnostics.single_overlap_run_count
                    }
                    RoiCcl::Block2x2 => block2x2.diagnostics().single_overlap_run_count,
                    RoiCcl::BlockDecisionTree => {
                        block_decision_tree.diagnostics().single_overlap_run_count
                    }
                }
            };
            let selected_multi_overlap_runs = if args.tile_roi_proposal {
                0
            } else {
                match args.roi_ccl {
                    RoiCcl::RunLength | RoiCcl::RunLengthBanded => {
                        run_diagnostics.multi_overlap_run_count
                    }
                    RoiCcl::Block2x2 => block2x2.diagnostics().multi_overlap_run_count,
                    RoiCcl::BlockDecisionTree => {
                        block_decision_tree.diagnostics().multi_overlap_run_count
                    }
                }
            };
            let selected_previous_index_advances = if args.tile_roi_proposal {
                0
            } else {
                match args.roi_ccl {
                    RoiCcl::RunLength | RoiCcl::RunLengthBanded => {
                        run_diagnostics.previous_index_advance_count
                    }
                    RoiCcl::Block2x2 => block2x2.diagnostics().previous_index_advance_count,
                    RoiCcl::BlockDecisionTree => {
                        block_decision_tree
                            .diagnostics()
                            .previous_index_advance_count
                    }
                }
            };
            let selected_overlap_scan_iterations = if args.tile_roi_proposal {
                0
            } else {
                match args.roi_ccl {
                    RoiCcl::RunLength | RoiCcl::RunLengthBanded => {
                        run_diagnostics.overlap_scan_iteration_count
                    }
                    RoiCcl::Block2x2 => block2x2.diagnostics().overlap_scan_iteration_count,
                    RoiCcl::BlockDecisionTree => {
                        block_decision_tree
                            .diagnostics()
                            .overlap_scan_iteration_count
                    }
                }
            };
            let selected_root_finds = if args.tile_roi_proposal {
                0
            } else {
                match args.roi_ccl {
                    RoiCcl::RunLength | RoiCcl::RunLengthBanded => run_diagnostics.root_find_count,
                    RoiCcl::Block2x2 => block2x2.diagnostics().root_find_count,
                    RoiCcl::BlockDecisionTree => block_decision_tree.diagnostics().root_find_count,
                }
            };
            let selected_root_canonical_hits = if args.tile_roi_proposal {
                0
            } else {
                match args.roi_ccl {
                    RoiCcl::RunLength | RoiCcl::RunLengthBanded => {
                        run_diagnostics.root_canonical_hit_count
                    }
                    RoiCcl::Block2x2 => block2x2.diagnostics().root_canonical_hit_count,
                    RoiCcl::BlockDecisionTree => {
                        block_decision_tree.diagnostics().root_canonical_hit_count
                    }
                }
            };
            let selected_root_full_walks = if args.tile_roi_proposal {
                0
            } else {
                match args.roi_ccl {
                    RoiCcl::RunLength | RoiCcl::RunLengthBanded => {
                        run_diagnostics.root_full_walk_count
                    }
                    RoiCcl::Block2x2 => block2x2.diagnostics().root_full_walk_count,
                    RoiCcl::BlockDecisionTree => {
                        block_decision_tree.diagnostics().root_full_walk_count
                    }
                }
            };
            let selected_union_attempts = if args.tile_roi_proposal {
                0
            } else {
                match args.roi_ccl {
                    RoiCcl::RunLength | RoiCcl::RunLengthBanded => {
                        run_diagnostics.union_attempt_count
                    }
                    RoiCcl::Block2x2 => block2x2.diagnostics().union_attempt_count,
                    RoiCcl::BlockDecisionTree => {
                        block_decision_tree.diagnostics().union_attempt_count
                    }
                }
            };
            let selected_parent_rewrites = if args.tile_roi_proposal {
                0
            } else {
                match args.roi_ccl {
                    RoiCcl::RunLength | RoiCcl::RunLengthBanded => {
                        run_diagnostics.parent_rewrite_count
                    }
                    RoiCcl::Block2x2 => block2x2.diagnostics().parent_rewrite_count,
                    RoiCcl::BlockDecisionTree => {
                        block_decision_tree.diagnostics().parent_rewrite_count
                    }
                }
            };
            stats.frame_records.push(FrameRecord {
                frame: stats.frames,
                estimated_total_us: estimated_us,
                threshold_us,
                ccl_us,
                bright_roi_us: bright_roi_elapsed.as_micros(),
                roi_us,
                total_slack_us,
                mask_slack_us,
                ccl_slack_us,
                roi_slack_us,
                components: selected_component_count,
                prefiltered: selected_filter.kept,
                pre_merge_rois: pre_merge_roi_count,
                pre_merge_roi_area,
                pre_merge_max_roi_area,
                merged_rois: merged_roi_count,
                merged_roi_area,
                merged_max_roi_area,
                merged_top_roi_areas,
                top_roi_timings,
                zero_quad_area_bands: frame_zero_quad_area_bands,
                zero_quad_rois: frame_zero_quad_rois,
                zero_quad_roi_us: frame_zero_quad_roi_us,
                zero_quad_roi_area: frame_zero_quad_roi_area,
                roi_quads: roi_quads.items.len(),
                detections: detections.items.len(),
                run_count: selected_run_count,
                zero_overlap_runs: selected_zero_overlap_runs,
                single_overlap_runs: selected_single_overlap_runs,
                multi_overlap_runs: selected_multi_overlap_runs,
                previous_index_advances: selected_previous_index_advances,
                overlap_scan_iterations: selected_overlap_scan_iterations,
                root_finds: selected_root_finds,
                root_canonical_hits: selected_root_canonical_hits,
                root_full_walks: selected_root_full_walks,
                union_attempts: selected_union_attempts,
                parent_rewrites: selected_parent_rewrites,
            });
            writeln!(
                writer,
                "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                stats.frames,
                full_candidates,
                full_detections,
                selected_component_count,
                selected_filter.kept,
                pre_merge_roi_count,
                pre_merge_roi_area,
                pre_merge_max_roi_area,
                merged_roi_count,
                merged_roi_area,
                merged_max_roi_area,
                roi_quads.items.len(),
                detections.items.len(),
                bbox_detections,
                selected_filter.rejected_width,
                selected_filter.rejected_height,
                selected_filter.rejected_area_low,
                selected_filter.rejected_area_high,
                selected_filter.rejected_extent_low,
                selected_filter.rejected_extent_high,
                selected_filter.rejected_aspect,
                threshold_us,
                run_elapsed.as_micros(),
                block_elapsed.as_micros(),
                bright_roi_elapsed.as_micros(),
                roi_us,
                estimated_us,
                total_slack_us,
                mask_slack_us,
                ccl_slack_us,
                roi_slack_us,
                selected_run_count,
                selected_zero_overlap_runs,
                selected_single_overlap_runs,
                selected_multi_overlap_runs,
                selected_previous_index_advances,
                selected_overlap_scan_iterations,
                selected_root_finds,
                selected_root_canonical_hits,
                selected_root_full_walks,
                selected_union_attempts,
                selected_parent_rewrites
            )?;
        } else {
            let ccl_elapsed = if args.tile_roi_proposal {
                run_elapsed
            } else {
                match args.roi_ccl {
                    RoiCcl::RunLength | RoiCcl::RunLengthBanded => run_elapsed,
                    RoiCcl::Block2x2 => block_elapsed,
                    RoiCcl::BlockDecisionTree => bdt_elapsed,
                }
            };
            let estimated = threshold_elapsed
                .saturating_add(ccl_elapsed)
                .saturating_add(bright_roi_elapsed)
                .saturating_add(roi_elapsed);
            stats.estimated_total.push(estimated);
            let estimated_us = estimated.as_micros();
            let threshold_us = threshold_elapsed.as_micros();
            let ccl_us = ccl_elapsed.as_micros();
            let roi_us = roi_elapsed.as_micros();
            let total_slack_us = stage_slack_us(TOTAL_TARGET_US, estimated_us);
            let mask_slack_us = stage_slack_us(MASK_TARGET_US, threshold_us);
            let ccl_slack_us = stage_slack_us(CCL_TARGET_US, ccl_us);
            let roi_slack_us = stage_slack_us(ROI_TARGET_US, roi_us);
            let selected_run_count = if args.tile_roi_proposal {
                tile_roi_scratch.active_tile_count
            } else {
                match args.roi_ccl {
                    RoiCcl::RunLength | RoiCcl::RunLengthBanded => run_diagnostics.run_count,
                    RoiCcl::Block2x2 => block2x2.diagnostics().run_count,
                    RoiCcl::BlockDecisionTree => block_decision_tree.diagnostics().run_count,
                }
            };
            let selected_zero_overlap_runs = if args.tile_roi_proposal {
                tile_roi_scratch.active_tile_count
            } else {
                match args.roi_ccl {
                    RoiCcl::RunLength | RoiCcl::RunLengthBanded => {
                        run_diagnostics.zero_overlap_run_count
                    }
                    RoiCcl::Block2x2 => block2x2.diagnostics().zero_overlap_run_count,
                    RoiCcl::BlockDecisionTree => {
                        block_decision_tree.diagnostics().zero_overlap_run_count
                    }
                }
            };
            let selected_single_overlap_runs = if args.tile_roi_proposal {
                0
            } else {
                match args.roi_ccl {
                    RoiCcl::RunLength | RoiCcl::RunLengthBanded => {
                        run_diagnostics.single_overlap_run_count
                    }
                    RoiCcl::Block2x2 => block2x2.diagnostics().single_overlap_run_count,
                    RoiCcl::BlockDecisionTree => {
                        block_decision_tree.diagnostics().single_overlap_run_count
                    }
                }
            };
            let selected_multi_overlap_runs = if args.tile_roi_proposal {
                0
            } else {
                match args.roi_ccl {
                    RoiCcl::RunLength | RoiCcl::RunLengthBanded => {
                        run_diagnostics.multi_overlap_run_count
                    }
                    RoiCcl::Block2x2 => block2x2.diagnostics().multi_overlap_run_count,
                    RoiCcl::BlockDecisionTree => {
                        block_decision_tree.diagnostics().multi_overlap_run_count
                    }
                }
            };
            let selected_previous_index_advances = if args.tile_roi_proposal {
                0
            } else {
                match args.roi_ccl {
                    RoiCcl::RunLength | RoiCcl::RunLengthBanded => {
                        run_diagnostics.previous_index_advance_count
                    }
                    RoiCcl::Block2x2 => block2x2.diagnostics().previous_index_advance_count,
                    RoiCcl::BlockDecisionTree => {
                        block_decision_tree
                            .diagnostics()
                            .previous_index_advance_count
                    }
                }
            };
            let selected_overlap_scan_iterations = if args.tile_roi_proposal {
                0
            } else {
                match args.roi_ccl {
                    RoiCcl::RunLength | RoiCcl::RunLengthBanded => {
                        run_diagnostics.overlap_scan_iteration_count
                    }
                    RoiCcl::Block2x2 => block2x2.diagnostics().overlap_scan_iteration_count,
                    RoiCcl::BlockDecisionTree => {
                        block_decision_tree
                            .diagnostics()
                            .overlap_scan_iteration_count
                    }
                }
            };
            let selected_root_finds = if args.tile_roi_proposal {
                0
            } else {
                match args.roi_ccl {
                    RoiCcl::RunLength | RoiCcl::RunLengthBanded => run_diagnostics.root_find_count,
                    RoiCcl::Block2x2 => block2x2.diagnostics().root_find_count,
                    RoiCcl::BlockDecisionTree => block_decision_tree.diagnostics().root_find_count,
                }
            };
            let selected_root_canonical_hits = if args.tile_roi_proposal {
                0
            } else {
                match args.roi_ccl {
                    RoiCcl::RunLength | RoiCcl::RunLengthBanded => {
                        run_diagnostics.root_canonical_hit_count
                    }
                    RoiCcl::Block2x2 => block2x2.diagnostics().root_canonical_hit_count,
                    RoiCcl::BlockDecisionTree => {
                        block_decision_tree.diagnostics().root_canonical_hit_count
                    }
                }
            };
            let selected_root_full_walks = if args.tile_roi_proposal {
                0
            } else {
                match args.roi_ccl {
                    RoiCcl::RunLength | RoiCcl::RunLengthBanded => {
                        run_diagnostics.root_full_walk_count
                    }
                    RoiCcl::Block2x2 => block2x2.diagnostics().root_full_walk_count,
                    RoiCcl::BlockDecisionTree => {
                        block_decision_tree.diagnostics().root_full_walk_count
                    }
                }
            };
            let selected_union_attempts = if args.tile_roi_proposal {
                0
            } else {
                match args.roi_ccl {
                    RoiCcl::RunLength | RoiCcl::RunLengthBanded => {
                        run_diagnostics.union_attempt_count
                    }
                    RoiCcl::Block2x2 => block2x2.diagnostics().union_attempt_count,
                    RoiCcl::BlockDecisionTree => {
                        block_decision_tree.diagnostics().union_attempt_count
                    }
                }
            };
            let selected_parent_rewrites = if args.tile_roi_proposal {
                0
            } else {
                match args.roi_ccl {
                    RoiCcl::RunLength | RoiCcl::RunLengthBanded => {
                        run_diagnostics.parent_rewrite_count
                    }
                    RoiCcl::Block2x2 => block2x2.diagnostics().parent_rewrite_count,
                    RoiCcl::BlockDecisionTree => {
                        block_decision_tree.diagnostics().parent_rewrite_count
                    }
                }
            };
            stats.frame_records.push(FrameRecord {
                frame: stats.frames,
                estimated_total_us: estimated_us,
                threshold_us,
                ccl_us,
                bright_roi_us: bright_roi_elapsed.as_micros(),
                roi_us,
                total_slack_us,
                mask_slack_us,
                ccl_slack_us,
                roi_slack_us,
                components: selected_component_count,
                prefiltered: selected_filter.kept,
                pre_merge_rois: pre_merge_roi_count,
                pre_merge_roi_area,
                pre_merge_max_roi_area,
                merged_rois: merged_roi_count,
                merged_roi_area,
                merged_max_roi_area,
                merged_top_roi_areas,
                top_roi_timings,
                zero_quad_area_bands: frame_zero_quad_area_bands,
                zero_quad_rois: frame_zero_quad_rois,
                zero_quad_roi_us: frame_zero_quad_roi_us,
                zero_quad_roi_area: frame_zero_quad_roi_area,
                roi_quads: roi_quads.items.len(),
                detections: detections.items.len(),
                run_count: selected_run_count,
                zero_overlap_runs: selected_zero_overlap_runs,
                single_overlap_runs: selected_single_overlap_runs,
                multi_overlap_runs: selected_multi_overlap_runs,
                previous_index_advances: selected_previous_index_advances,
                overlap_scan_iterations: selected_overlap_scan_iterations,
                root_finds: selected_root_finds,
                root_canonical_hits: selected_root_canonical_hits,
                root_full_walks: selected_root_full_walks,
                union_attempts: selected_union_attempts,
                parent_rewrites: selected_parent_rewrites,
            });
        }

        stats.frames = stats.frames.saturating_add(1);
        if args.max_frames.is_some_and(|max| stats.frames >= max) {
            break;
        }
    }

    let count_comparison = if let Some(path) = count_baseline_csv {
        Some(compare_counts_to_baseline(&path, &stats.frame_records)?)
    } else {
        None
    };
    let report = render_report(&raw_gray, args, &stats, count_comparison.as_ref());
    if let Some(out) = out {
        if let Some(parent) = out.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(out, report)?;
    } else {
        print!("{report}");
    }
    if fail_on_count_mismatch {
        if let Some(mismatch) = count_comparison
            .as_ref()
            .and_then(|comparison| comparison.mismatches.first())
        {
            eprintln!(
                "count mismatch: frame={} field={} baseline={} current={}",
                mismatch.frame, mismatch.field, mismatch.baseline, mismatch.current
            );
            return Err("count comparison mismatched baseline".into());
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn run_total_only(
    raw_gray: PathBuf,
    out: Option<PathBuf>,
    csv_path: Option<PathBuf>,
    detections_csv_path: Option<PathBuf>,
    quads_csv_path: Option<PathBuf>,
    rois_csv_path: Option<PathBuf>,
    components_csv_path: Option<PathBuf>,
    args: Args,
    reader: &mut BufReader<File>,
    raw_frame: &mut [u8],
    src: &mut LumaFrame,
    equalize: &mut EqualizeHistogram,
    mask: &mut MaskFrame,
    cleanup_mask: &mut MaskFrame,
    run_image: &mut RunImage,
    bright_run_image: &mut RunImage,
    bright_run_scratch: &mut Vec<BinaryRun>,
    compact_run_image: &mut CompactRunImage,
    bitmask_image: &mut BitMaskImage,
    weak_compact_run_image: &mut CompactRunImage,
    mask_prep: &mut ArucoMaskPrep,
    high_pass_threshold: &mut BoxLocalHighPassThreshold,
    high_pass_run_bands: &mut [HighPassRunBand],
    compact_high_pass_run_bands: &mut [CompactHighPassRunBand],
    _compact_high_pass_mask_bands: &mut [Vec<u8>],
    bitmask_high_pass_bands: &mut [BitmaskHighPassBand],
    bright_high_pass_run_bands: &mut [HighPassRunBand],
    dual_high_pass_run_bands: &mut [DualHighPassRunBand],
    roi_high_pass_threshold: &mut BoxLocalHighPassThreshold,
    _bright_high_pass_threshold: &mut BoxLocalHighPassThreshold,
    morphology_open3x3: &mut Morphology,
    sparse_pruner: &mut SparsePruner,
    majority_filter: &mut MajorityFilter,
    remove_small_noise: &mut RemoveSmallNoise,
    run_length: &mut ConnectedComponents,
    tile_roi_scratch: &mut TileRoiScratch,
    ccl_parallel_workers: &mut [ConnectedComponents],
    bright_run_length: &mut ConnectedComponents,
    block2x2: &mut ConnectedComponents,
    block_decision_tree: &mut ConnectedComponents,
    quad_finder: &mut CandidateQuadFinder,
    decoder: &mut QuadDetectionDecoder,
    roi_quads: &mut ArucoQuads,
    detections: &mut ArucoDetections,
    roi_morph_scratch: &mut RoiMorphScratch,
    component_rois: &mut Vec<FrameRoi>,
    scored_rois: &mut Vec<(u64, FrameRoi)>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut totals_ns = Vec::new();
    let mut mask_ns = Vec::new();
    let mut ccl_roi_ns = Vec::new();
    let mut quad_ns = Vec::new();
    let mut decode_ns = Vec::new();
    let mut mask_band_ns = (0..args.mask_row_bands.max(1))
        .map(|_| Vec::new())
        .collect::<Vec<Vec<u128>>>();
    let mut frame_mask_band_ns = vec![0u128; args.mask_row_bands.max(1)];
    let mut ccl_scan_ns = Vec::new();
    let mut ccl_finalize_ns = Vec::new();
    let mut ccl_run_counts = Vec::new();
    let mut ccl_component_counts = Vec::new();
    let mut ccl_kept_counts = Vec::new();
    let mut roi_materialize_ns = Vec::new();
    let mut roi_trace_ns = Vec::new();
    let mut roi_counts = Vec::new();
    let mut roi_quad_counts = Vec::new();
    let mut roi_trace_roi_counts = Vec::new();
    let mut roi_trace_roi_area = Vec::new();
    let mut roi_max_trace_roi_area = Vec::new();
    let mut roi_max_single_ns = Vec::new();
    let mut roi_max_single_area = Vec::new();
    let mut roi_max_single_quads = Vec::new();
    let mut weak_rescue_ns = Vec::new();
    let mut weak_rescue_roi_only_ns = Vec::new();
    let mut weak_rescue_mask_ns = Vec::new();
    let mut weak_rescue_proposal_ns = Vec::new();
    let mut weak_rescue_trace_ns = Vec::new();
    let mut weak_rescue_decode_ns = Vec::new();
    let mut weak_rescue_post_ns = Vec::new();
    let mut weak_rescue_triggered = Vec::new();
    let mut weak_rescue_kinds = Vec::new();
    let mut weak_rescue_sparse = Vec::new();
    let mut weak_rescue_added_detections = Vec::new();
    let mut weak_rescue_roi_counts = Vec::new();
    let mut weak_rescue_quad_counts = Vec::new();
    let mut weak_rescue_detection_counts = Vec::new();
    let mut weak_rescue_roi_only_quad_counts = Vec::new();
    let mut weak_rescue_roi_only_detection_counts = Vec::new();
    let mut weak_rescue_trace_roi_counts = Vec::new();
    let mut weak_rescue_trace_roi_area = Vec::new();
    let mut weak_rescue_max_trace_roi_area = Vec::new();
    let mut mask_column_init_ns = Vec::new();
    let mut mask_column_update_ns = Vec::new();
    let mut mask_threshold_rows_ns = Vec::new();
    let mut mask_rows_processed = Vec::new();
    let mut detection_counts = Vec::new();
    let mut bbox_predecode_quads = ArucoQuads::default();
    let mut bbox_predecode_detections = ArucoDetections::default();
    let mut run_boundary_predecode_quads = ArucoQuads::default();
    let mut run_boundary_predecode_detections = ArucoDetections::default();
    let mut run_boundary_trace_rois = Vec::new();
    let mut csv = if let Some(path) = &csv_path {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut writer = BufWriter::new(File::create(path)?);
        writeln!(writer, "frame,total_us,detections")?;
        Some(writer)
    } else {
        None
    };
    let mut detections_csv = if let Some(path) = &detections_csv_path {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut writer = BufWriter::new(File::create(path)?);
        writeln!(writer, "frame,detections,ids,rotations,hamming,corners")?;
        Some(writer)
    } else {
        None
    };
    let mut quads_csv = if let Some(path) = &quads_csv_path {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut writer = BufWriter::new(File::create(path)?);
        writeln!(writer, "frame,quads,corners")?;
        Some(writer)
    } else {
        None
    };
    let mut rois_csv = if let Some(path) = &rois_csv_path {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut writer = BufWriter::new(File::create(path)?);
        writeln!(writer, "frame,rois,boxes")?;
        Some(writer)
    } else {
        None
    };
    let mut components_csv = if let Some(path) = &components_csv_path {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut writer = BufWriter::new(File::create(path)?);
        writeln!(
            writer,
            "frame,index,x,y,width,height,area,extent_percent,aspect_x100,passes,rescue_only,reject"
        )?;
        Some(writer)
    } else {
        None
    };
    let mut min_rect_contours = ContourFinder::new(ContourFinderConfig {
        external_only: args.roi_contour_external_only(),
        algorithm: args.roi_contour_algorithm,
        approximation: ContourApproximationMode::None,
        output_filter: Some(ContourOutputFilterConfig {
            min_width: args.min_width,
            min_height: args.min_height,
            min_points: 4,
        }),
        ..ContourFinderConfig::default()
    });
    let mut single_trace_contours = ContourFinder::new(ContourFinderConfig {
        external_only: args.roi_contour_external_only(),
        algorithm: args.roi_contour_algorithm,
        approximation: contour_approximation_for_candidate_source(args),
        output_filter: Some(ContourOutputFilterConfig {
            min_width: args.min_width,
            min_height: args.min_height,
            min_points: 4,
        }),
        ..ContourFinderConfig::default()
    });
    let mut single_trace_quad_extractor = ContourQuadExtractor::new(ContourQuadExtractionConfig {
        min_width: args.min_width,
        min_height: args.min_height,
        min_points: 4,
        douglas_peucker: Some(DouglasPeuckerConfig {
            epsilon: 0.0,
            closed: true,
            epsilon_policy: DouglasPeuckerEpsilonPolicy::PerimeterFraction {
                fraction: args.quad_dp_fraction_x1000 as f32 / 1000.0,
                min: args.quad_dp_min_x100 as f32 / 100.0,
            },
        }),
    });
    let mut hull_dp_scratch = DouglasPeuckerQuadScratch::default();
    let mut large_roi_tiles = Vec::new();
    let mut tile_rescue_rois = Vec::new();
    let mut tile_rescue_scratch = TileRoiScratch::default();
    let rescue_roi_args = args.tile_roi_rescue_args();
    let tile_rescue_mask_args = args.tile_roi_rescue_mask_args();
    let aux_tile_mask_args = aux_tile_mask_args(args);
    let mut aux_tile_compact_high_pass_run_bands =
        new_compact_high_pass_run_bands(&aux_tile_mask_args);
    let mut aux_merged_compact_high_pass_run_bands = new_compact_high_pass_run_bands(&args);
    let mut aux_merged_run_scratch = Vec::<BinaryRun>::new();
    let mut aux_tile_rois = Vec::new();
    let mut horizontal_edge_rois = Vec::new();
    let mut aux_tile_scratch = TileRoiScratch::default();
    let mut luma_tile_scratch = LumaTileRoiScratch::default();
    let use_roi_quad_alternate_compact_runs = roi_quad_uses_alternate_compact_runs(args);
    let roi_quad_mask_args = roi_quad_compact_run_args(args);
    let mut roi_quad_compact_high_pass_run_bands =
        new_compact_high_pass_run_bands(&roi_quad_mask_args);
    let mut tile_rescue_compact_high_pass_run_bands =
        new_compact_high_pass_run_bands(&tile_rescue_mask_args);
    let mut tile_rescue_roi_high_pass_threshold =
        BoxLocalHighPassThreshold::new(BoxLocalHighPassThresholdConfig {
            radius: rescue_roi_args.effective_roi_mask_radius(),
            dark_contrast: rescue_roi_args
                .roi_mask_offset
                .unwrap_or(rescue_roi_args.mask_offset),
        });
    let weak_rescue_args = realtime_default_weak_rescue_args(args);
    let mut weak_rescue_run_length =
        ConnectedComponents::with_algorithm(ConnectedComponentsAlgorithm::RunLength);
    let mut weak_rescue_hole_run_length =
        ConnectedComponents::with_algorithm(ConnectedComponentsAlgorithm::RunLength);
    let mut weak_rescue_rois = Vec::new();
    let mut weak_rescue_hole_rois = Vec::new();
    let mut weak_rescue_boundary_points = Vec::new();
    let mut weak_rescue_quads = ArucoQuads::default();
    let mut weak_rescue_detections = ArucoDetections::default();
    let mut weak_rescue_hole_detections = ArucoDetections::default();
    let mut weak_rescue_lattice_quads = ArucoQuads::default();
    let mut weak_rescue_lattice_detections = ArucoDetections::default();
    let mut weak_rescue_inverse_contours = ContourFinder::new(ContourFinderConfig {
        external_only: true,
        algorithm: eidos_contour::ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
        approximation: contour_approximation_for_candidate_source(weak_rescue_args),
        output_filter: Some(ContourOutputFilterConfig {
            min_width: weak_rescue_args.weak_rescue_hole_min_side,
            min_height: weak_rescue_args.weak_rescue_hole_min_side,
            min_points: 4,
        }),
        ..ContourFinderConfig::default()
    });
    let mut weak_rescue_inverse_quad_extractor =
        ContourQuadExtractor::new(ContourQuadExtractionConfig {
            min_width: weak_rescue_args.weak_rescue_hole_min_side,
            min_height: weak_rescue_args.weak_rescue_hole_min_side,
            min_points: 4,
            douglas_peucker: Some(DouglasPeuckerConfig {
                epsilon: 0.0,
                closed: true,
                epsilon_policy: DouglasPeuckerEpsilonPolicy::PerimeterFraction {
                    fraction: weak_rescue_args.quad_dp_fraction_x1000 as f32 / 1000.0,
                    min: weak_rescue_args.quad_dp_min_x100 as f32 / 100.0,
                },
            }),
        });
    let mut weak_rescue_compact_high_pass_run_bands =
        new_compact_high_pass_run_bands(&weak_rescue_args);
    let mut weak_rescue_tile_scratch = TileRoiScratch::default();
    let mut weak_rescue_roi_high_pass_threshold =
        BoxLocalHighPassThreshold::new(BoxLocalHighPassThresholdConfig {
            radius: weak_rescue_args.effective_roi_mask_radius(),
            dark_contrast: weak_rescue_args
                .roi_mask_offset
                .unwrap_or(weak_rescue_args.mask_offset),
        });
    #[cfg(feature = "rayon")]
    let mut roi_quad_parallel_workers =
        if args.roi_quads_parallel && roi_quads_parallel_supported(args) {
            new_roi_quad_parallel_workers(args)?
        } else {
            Vec::new()
        };
    #[cfg(not(feature = "rayon"))]
    if args.roi_quads_parallel {
        return Err("--roi-quads-parallel requires the rayon feature".into());
    }
    loop {
        match reader.read_exact(raw_frame) {
            Ok(()) => {}
            Err(err) if err.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(err) => return Err(err.into()),
        }
        copy_gray_to_frame(raw_frame, src)?;

        let total_start = Instant::now();
        apply_luma_preprocess(args, src, raw_frame, equalize)?;
        let mut stage_start = args.total_stage_timing.then_some(total_start);
        if args.total_deep_stage_timing {
            frame_mask_band_ns.fill(0);
        }
        let mut bright_roi_runs_prepared = false;
        match args.mask_mode {
            MaskMode::AdaptiveMean => {
                if !matches!(
                    args.binary_path,
                    BinaryPath::Mask | BinaryPath::BitMask | BinaryPath::MaskCompactRuns
                ) {
                    return Err(
                        "--binary-path runs/compact-runs currently require --mask-mode box-high-pass"
                            .into(),
                    );
                }
                if args.mask_row_bands == 1 {
                    mask_prep.apply(ArucoMaskPrepArgs {
                        src: src.as_frame(),
                        dst: mask,
                    })?;
                } else {
                    let band_height = args.height.div_ceil(args.mask_row_bands).max(1);
                    for row_start in (0..args.height).step_by(band_height) {
                        let row_end = row_start.saturating_add(band_height).min(args.height);
                        mask_prep.apply_row_range(
                            ArucoMaskPrepArgs {
                                src: src.as_frame(),
                                dst: mask,
                            },
                            row_start,
                            row_end,
                        )?;
                    }
                }
                if args.binary_path == BinaryPath::MaskCompactRuns {
                    compact_run_image.rebuild_from_mask(mask)?;
                } else if args.binary_path == BinaryPath::BitMask {
                    bitmask_image.rebuild_from_mask(mask)?;
                }
            }
            MaskMode::FixedDark => match args.binary_path {
                BinaryPath::Mask => {
                    threshold_dark_to_mask(
                        raw_frame,
                        args.width,
                        args.height,
                        args.fixed_threshold,
                        mask,
                    )?;
                }
                BinaryPath::Runs => {
                    emit_fixed_dark_runs(
                        raw_frame,
                        args.width,
                        args.height,
                        args.fixed_threshold,
                        run_image,
                        bright_run_scratch,
                    )?;
                }
                BinaryPath::CompactRuns | BinaryPath::MaskCompactRuns => {
                    threshold_dark_to_mask(
                        raw_frame,
                        args.width,
                        args.height,
                        args.fixed_threshold,
                        mask,
                    )?;
                    compact_run_image.rebuild_from_mask(mask)?;
                }
                BinaryPath::BitMask => {
                    threshold_dark_to_mask(
                        raw_frame,
                        args.width,
                        args.height,
                        args.fixed_threshold,
                        mask,
                    )?;
                    bitmask_image.rebuild_from_mask(mask)?;
                }
            },
            MaskMode::GradientEdge => match args.binary_path {
                BinaryPath::Mask => {
                    threshold_gradient_to_mask(
                        raw_frame,
                        args.width,
                        args.height,
                        args.fixed_threshold,
                        mask,
                    )?;
                }
                BinaryPath::Runs => {
                    emit_gradient_runs(
                        raw_frame,
                        args.width,
                        args.height,
                        args.fixed_threshold,
                        run_image,
                        bright_run_scratch,
                    )?;
                }
                BinaryPath::CompactRuns | BinaryPath::MaskCompactRuns => {
                    threshold_gradient_to_mask(
                        raw_frame,
                        args.width,
                        args.height,
                        args.fixed_threshold,
                        mask,
                    )?;
                    compact_run_image.rebuild_from_mask(mask)?;
                }
                BinaryPath::BitMask => {
                    threshold_gradient_to_mask(
                        raw_frame,
                        args.width,
                        args.height,
                        args.fixed_threshold,
                        mask,
                    )?;
                    bitmask_image.rebuild_from_mask(mask)?;
                }
            },
            MaskMode::BoxLocalHighPass => {
                if args.mask_row_bands != 1
                    && !matches!(
                        args.binary_path,
                        BinaryPath::Runs | BinaryPath::CompactRuns | BinaryPath::BitMask
                    )
                {
                    return Err(
                        "--mask-row-bands currently applies only to adaptive-mean or box-high-pass runs/compact-runs/bitmask"
                            .into(),
                    );
                }
                match (args.binary_path, args.mask_cleanup) {
                    (BinaryPath::Runs, cleanup) if cleanup != MaskCleanup::None => {
                        return Err(
                            "--mask-cleanup currently supports --binary-path mask, bitmask, or compact-runs"
                                .into(),
                        );
                    }
                    (BinaryPath::CompactRuns, cleanup) if cleanup != MaskCleanup::None => {
                        high_pass_threshold.apply(ThresholdArgs {
                            src: src.as_frame(),
                            dst: mask,
                        })?;
                    }
                    (BinaryPath::BitMask, cleanup) if cleanup != MaskCleanup::None => {
                        high_pass_threshold.apply(ThresholdArgs {
                            src: src.as_frame(),
                            dst: mask,
                        })?;
                    }
                    _ => match args.binary_path {
                        BinaryPath::Mask => high_pass_threshold.apply(ThresholdArgs {
                            src: src.as_frame(),
                            dst: mask,
                        })?,
                        BinaryPath::MaskCompactRuns => {
                            high_pass_threshold.apply(ThresholdArgs {
                                src: src.as_frame(),
                                dst: mask,
                            })?;
                            compact_run_image.rebuild_from_mask(mask)?;
                        }
                        BinaryPath::Runs => {
                            if args.bright_roi
                                && args.bright_roi_single_pass
                                && !args.bright_roi_deferred
                                && args.bright_roi_fixed_threshold.is_none()
                            {
                                apply_high_pass_dark_bright_runs_row_bands(
                                    &args,
                                    src.as_frame(),
                                    run_image,
                                    None,
                                    dual_high_pass_run_bands,
                                )?;
                                bright_roi_runs_prepared = true;
                            } else if args.run_bands_direct && args.mask_row_bands > 1 {
                                apply_high_pass_runs_to_row_bands(
                                    &args,
                                    src.as_frame(),
                                    high_pass_run_bands,
                                    ThresholdPolarity::BinaryInv,
                                )?;
                            } else if args.mask_row_bands == 1 {
                                high_pass_threshold.apply_runs(src.as_frame(), run_image)?;
                            } else {
                                apply_high_pass_runs_row_bands(
                                    &args,
                                    src.as_frame(),
                                    run_image,
                                    high_pass_run_bands,
                                )?;
                            }
                        }
                        BinaryPath::CompactRuns => {
                            if args.run_bands_direct && args.mask_row_bands > 1 {
                                if args.total_deep_stage_timing {
                                    apply_high_pass_compact_runs_to_row_bands_timed(
                                        &args,
                                        src.as_frame(),
                                        compact_high_pass_run_bands,
                                        ThresholdPolarity::BinaryInv,
                                        &mut frame_mask_band_ns,
                                    )?;
                                } else {
                                    apply_high_pass_compact_runs_to_row_bands(
                                        &args,
                                        src.as_frame(),
                                        compact_high_pass_run_bands,
                                        ThresholdPolarity::BinaryInv,
                                    )?;
                                }
                            } else {
                                high_pass_threshold
                                    .apply_compact_runs(src.as_frame(), compact_run_image)?;
                            }
                        }
                        BinaryPath::BitMask => {
                            if args.run_bands_direct && args.mask_row_bands > 1 {
                                apply_high_pass_bitmask_row_bands(
                                    &args,
                                    src.as_frame(),
                                    bitmask_image,
                                    bitmask_high_pass_bands,
                                    ThresholdPolarity::BinaryInv,
                                )?;
                            } else {
                                high_pass_threshold.apply_bitmask(src.as_frame(), bitmask_image)?;
                            }
                        }
                    },
                }
            }
        }
        if args.effective_roi_mask_mode() == RoiMaskMode::FullWeakRuns {
            roi_high_pass_threshold.apply_compact_runs(src.as_frame(), weak_compact_run_image)?;
        }
        if use_roi_quad_alternate_compact_runs {
            apply_high_pass_compact_runs_to_row_bands(
                &roi_quad_mask_args,
                src.as_frame(),
                &mut roi_quad_compact_high_pass_run_bands,
                ThresholdPolarity::BinaryInv,
            )?;
        }
        let direct_hole_cluster_uses_aux_tile = args.direct_hole_cluster_rois
            && !args.aux_merge_runs
            && (args.aux_tile_mask_radius.is_some() || args.aux_tile_mask_offset.is_some());
        if args.aux_tile_roi || args.aux_merge_runs || direct_hole_cluster_uses_aux_tile {
            apply_high_pass_compact_runs_to_row_bands(
                &aux_tile_mask_args,
                src.as_frame(),
                &mut aux_tile_compact_high_pass_run_bands,
                ThresholdPolarity::BinaryInv,
            )?;
        }
        if args.aux_merge_runs {
            let band_count = args
                .mask_row_bands
                .max(1)
                .min(args.height)
                .min(compact_high_pass_run_bands.len())
                .min(aux_tile_compact_high_pass_run_bands.len());
            rebuild_union_compact_run_bands(
                compact_high_pass_run_bands,
                &aux_tile_compact_high_pass_run_bands,
                &mut aux_merged_compact_high_pass_run_bands,
                band_count,
                args.aux_merge_run_gap,
                &mut aux_merged_run_scratch,
            )?;
        }

        if args.mask_cleanup != MaskCleanup::None {
            apply_mask_cleanup(
                args.mask_cleanup,
                mask,
                cleanup_mask,
                morphology_open3x3,
                sparse_pruner,
                majority_filter,
                remove_small_noise,
            )?;
            if matches!(
                args.binary_path,
                BinaryPath::CompactRuns | BinaryPath::MaskCompactRuns
            ) {
                compact_run_image.rebuild_from_mask(mask)?;
            } else if args.binary_path == BinaryPath::BitMask {
                bitmask_image.rebuild_from_mask(mask)?;
            }
        }
        if let Some(start) = stage_start {
            let now = Instant::now();
            mask_ns.push(now.duration_since(start).as_nanos());
            stage_start = Some(now);
        }
        if args.total_deep_stage_timing {
            for (dst, value) in mask_band_ns
                .iter_mut()
                .zip(frame_mask_band_ns.iter().copied())
            {
                dst.push(value);
            }
            let mut column_init_ns = 0u128;
            let mut column_update_ns = 0u128;
            let mut threshold_rows_ns = 0u128;
            let mut rows_processed = 0usize;
            if args.binary_path == BinaryPath::CompactRuns
                && args.run_bands_direct
                && args.mask_row_bands > 1
            {
                let band_count = args
                    .mask_row_bands
                    .max(1)
                    .min(args.height)
                    .min(compact_high_pass_run_bands.len());
                for (threshold, _, _) in compact_high_pass_run_bands[..band_count].iter() {
                    let diagnostics = threshold.diagnostics();
                    column_init_ns = column_init_ns.saturating_add(diagnostics.column_init_ns);
                    column_update_ns =
                        column_update_ns.saturating_add(diagnostics.column_update_ns);
                    threshold_rows_ns =
                        threshold_rows_ns.saturating_add(diagnostics.threshold_rows_ns);
                    rows_processed = rows_processed.saturating_add(diagnostics.rows_processed);
                }
            }
            mask_column_init_ns.push(column_init_ns);
            mask_column_update_ns.push(column_update_ns);
            mask_threshold_rows_ns.push(threshold_rows_ns);
            mask_rows_processed.push(rows_processed);
        }

        let ccl_filter = component_filter_config(args);
        if args.tile_roi_proposal {
            propose_tile_roi_components_from_compact_run_bands(
                args,
                compact_high_pass_run_bands,
                tile_roi_scratch,
            );
        } else if args.binary_path == BinaryPath::Runs {
            if args.roi_ccl != RoiCcl::RunLength {
                return Err("--binary-path runs currently requires --roi-ccl run-length".into());
            }
            if args.run_bands_direct
                && args.mask_row_bands > 1
                && args.mask_mode == MaskMode::BoxLocalHighPass
            {
                let band_count = args
                    .mask_row_bands
                    .max(1)
                    .min(args.height)
                    .min(high_pass_run_bands.len());
                run_length.apply_sorted_binary_runs_without_label_image_with_component_filter(
                    args.width as u32,
                    args.height as u32,
                    HighPassRunBandIter::new(&high_pass_run_bands[..band_count]),
                    high_pass_run_count(high_pass_run_bands, band_count),
                    ccl_filter,
                )?;
            } else {
                run_length.apply_run_image_without_label_image_with_component_filter(
                    run_image, ccl_filter,
                )?;
            }
        } else if matches!(
            args.binary_path,
            BinaryPath::CompactRuns | BinaryPath::MaskCompactRuns
        ) {
            if args.roi_ccl != RoiCcl::RunLength {
                return Err(
                    "--binary-path compact-runs/mask-compact-runs currently requires --roi-ccl run-length"
                        .into(),
                );
            }
            if args.binary_path == BinaryPath::CompactRuns
                && args.run_bands_direct
                && args.mask_row_bands > 1
                && args.mask_mode == MaskMode::BoxLocalHighPass
            {
                let ccl_compact_high_pass_run_bands: &[CompactHighPassRunBand] =
                    if args.aux_merge_runs {
                        &aux_merged_compact_high_pass_run_bands
                    } else {
                        &*compact_high_pass_run_bands
                    };
                let band_count = args
                    .mask_row_bands
                    .max(1)
                    .min(args.height)
                    .min(ccl_compact_high_pass_run_bands.len());
                let bands = ccl_compact_high_pass_run_bands[..band_count]
                    .iter()
                    .map(|(_, runs, row_start)| (*row_start, runs));
                let run_count_hint =
                    compact_high_pass_run_count(ccl_compact_high_pass_run_bands, band_count);
                if args.ccl_tile_preclip {
                    prepare_ccl_tile_preclip_from_compact_run_bands(
                        args,
                        ccl_compact_high_pass_run_bands,
                        tile_roi_scratch,
                    );
                    run_length.apply_sorted_binary_runs_without_label_image_with_component_filter(
                        args.width as u32,
                        args.height as u32,
                        TilePreclipCompactRunBandIter::new(
                            ccl_compact_high_pass_run_bands,
                            band_count,
                            tile_roi_scratch,
                            args,
                        ),
                        run_count_hint,
                        ccl_filter,
                    )?;
                } else if args.ccl_run_dilate_x > 0 {
                    run_length.apply_sorted_binary_runs_without_label_image_with_component_filter(
                        args.width as u32,
                        args.height as u32,
                        DilatedCompactRunBandIter::new(
                            ccl_compact_high_pass_run_bands,
                            band_count,
                            args.ccl_run_dilate_x,
                            args.width,
                        ),
                        run_count_hint,
                        ccl_filter,
                    )?;
                } else if args.ccl_min_run_width > 1 {
                    run_length.apply_sorted_binary_runs_without_label_image_with_component_filter(
                        args.width as u32,
                        args.height as u32,
                        MinWidthCompactRunBandIter::new(
                            ccl_compact_high_pass_run_bands,
                            band_count,
                            args.ccl_min_run_width,
                        ),
                        run_count_hint,
                        ccl_filter,
                    )?;
                } else if args.ccl_row_merge_gap > 0 {
                    run_length.apply_sorted_binary_runs_without_label_image_with_component_filter(
                        args.width as u32,
                        args.height as u32,
                        MergedCompactRunBandIter::new(
                            ccl_compact_high_pass_run_bands,
                            band_count,
                            args.ccl_row_merge_gap,
                        ),
                        run_count_hint,
                        ccl_filter,
                    )?;
                } else if args.ccl_prune_isolated_run_width > 0 {
                    run_length.apply_sorted_binary_runs_without_label_image_with_component_filter(
                        args.width as u32,
                        args.height as u32,
                        PrunedCompactRunBandIter::new(
                            ccl_compact_high_pass_run_bands,
                            band_count,
                            args.ccl_prune_isolated_run_width,
                            args.ccl_prune_isolated_run_gap,
                        ),
                        run_count_hint,
                        ccl_filter,
                    )?;
                } else if args.ccl_parallel_bands {
                    #[cfg(feature = "rayon")]
                    {
                        let worker_count = args
                            .rayon_threads
                            .unwrap_or(band_count)
                            .max(1)
                            .min(band_count)
                            .min(ccl_parallel_workers.len());
                        run_length
                            .apply_compact_run_bands_parallel_without_label_image_with_component_filter(
                            args.width as u32,
                            args.height as u32,
                            bands,
                            run_count_hint,
                            ccl_filter,
                            &mut ccl_parallel_workers[..worker_count],
                            )?;
                    }
                    #[cfg(not(feature = "rayon"))]
                    unreachable!("--ccl-parallel-bands is rejected without the rayon feature");
                } else {
                    run_length.apply_compact_run_bands_without_label_image_with_component_filter(
                        args.width as u32,
                        args.height as u32,
                        bands,
                        run_count_hint,
                        ccl_filter,
                    )?;
                }
            } else {
                run_length.apply_compact_run_image_without_label_image_with_component_filter(
                    compact_run_image,
                    ccl_filter,
                )?;
            }
        } else if args.binary_path == BinaryPath::BitMask {
            if args.roi_ccl != RoiCcl::RunLength {
                return Err("--binary-path bitmask currently requires --roi-ccl run-length".into());
            }
            run_length.apply_bitmask_without_label_image_with_component_filter(
                bitmask_image,
                ccl_filter,
            )?;
        } else if args.roi_ccl == RoiCcl::RunLengthBanded {
            run_length.apply_run_length_banded_without_label_image_with_component_filter(
                ConnectedComponentsArgs { mask },
                args.ccl_bands,
                Some(ccl_filter),
            )?;
        } else {
            run_length.apply_without_label_image_with_component_filter(
                ConnectedComponentsArgs { mask },
                ccl_filter,
            )?;
        }

        if args.compare_block2x2 || args.roi_ccl == RoiCcl::Block2x2 {
            block2x2.apply_without_label_image_with_component_filter(
                ConnectedComponentsArgs { mask },
                ccl_filter,
            )?;
        }
        if args.compare_block_decision_tree || args.roi_ccl == RoiCcl::BlockDecisionTree {
            block_decision_tree.apply_without_label_image_with_component_filter(
                ConnectedComponentsArgs { mask },
                ccl_filter,
            )?;
        }
        if args.bright_roi {
            if bright_roi_runs_prepared {
                let band_count = args
                    .mask_row_bands
                    .max(1)
                    .min(args.height)
                    .min(dual_high_pass_run_bands.len());
                bright_run_length
                    .apply_sorted_binary_runs_without_label_image_with_component_filter(
                        args.width as u32,
                        args.height as u32,
                        dual_high_pass_run_bands[..band_count]
                            .iter()
                            .flat_map(|(_, _, runs)| runs.iter().copied()),
                        dual_bright_run_count(dual_high_pass_run_bands, band_count),
                        bright_component_filter_config(args),
                    )?;
            } else if let Some(threshold) = args.bright_roi_fixed_threshold {
                emit_fixed_bright_runs(
                    raw_frame,
                    args.width,
                    args.height,
                    threshold,
                    bright_run_image,
                    bright_run_scratch,
                )?;
            } else {
                apply_high_pass_runs_row_bands_with_polarity(
                    &args,
                    src.as_frame(),
                    bright_run_image,
                    bright_high_pass_run_bands,
                    ThresholdPolarity::Binary,
                )?;
            }
            if !bright_roi_runs_prepared {
                bright_run_length.apply_run_image_without_label_image_with_component_filter(
                    bright_run_image,
                    bright_component_filter_config(args),
                )?;
            }
        }

        roi_quads.items.clear();
        detections.items.clear();
        component_rois.clear();
        scored_rois.clear();
        let roi_components = if args.tile_roi_proposal {
            &tile_roi_scratch.components
        } else {
            match args.roi_ccl {
                RoiCcl::RunLength | RoiCcl::RunLengthBanded => run_length.components(),
                RoiCcl::Block2x2 => block2x2.components(),
                RoiCcl::BlockDecisionTree => block_decision_tree.components(),
            }
        };
        if args.total_deep_stage_timing {
            if args.tile_roi_proposal {
                ccl_scan_ns.push(0);
                ccl_finalize_ns.push(0);
                ccl_run_counts.push(tile_roi_scratch.active_tile_count);
                ccl_component_counts.push(tile_roi_scratch.components.items.len());
            } else {
                let diagnostics = match args.roi_ccl {
                    RoiCcl::RunLength | RoiCcl::RunLengthBanded => run_length.diagnostics(),
                    RoiCcl::Block2x2 => block2x2.diagnostics(),
                    RoiCcl::BlockDecisionTree => block_decision_tree.diagnostics(),
                };
                ccl_scan_ns.push(diagnostics.scan_ns);
                ccl_finalize_ns.push(diagnostics.finalize_ns);
                ccl_run_counts.push(diagnostics.run_count);
                ccl_component_counts.push(diagnostics.component_count);
            }
            ccl_kept_counts.push(roi_components.items.len());
        }
        if let Some(writer) = &mut components_csv {
            for (index, component) in roi_components.items.iter().copied().enumerate() {
                write_component_debug_row(writer, totals_ns.len(), index, component, args)?;
            }
        }
        bbox_predecode_detections.items.clear();
        if args.component_bbox_predecode_skip_rois {
            bbox_predecode_quads.items.clear();
            append_component_bbox_predecode_quads(
                &mut bbox_predecode_quads,
                roi_components.items.as_slice(),
                args,
            );
            decoder.apply_into(
                DecodeQuadsArgs {
                    frame: src.as_frame(),
                    quads: &bbox_predecode_quads,
                },
                &mut bbox_predecode_detections,
            )?;
        }
        let score_rois = args.max_rois != usize::MAX;
        let skip_predecoded_components = !bbox_predecode_detections.items.is_empty();
        let filter_roi_components = component_roi_proposal_filter_needed(args);
        for component in roi_components.items.iter().copied() {
            if filter_roi_components && !component_passes_for_roi_proposal(component, args) {
                continue;
            }
            if skip_predecoded_components
                && component.area >= args.component_bbox_predecode_skip_min_area
                && component_has_decoded_detection(component, &bbox_predecode_detections)
            {
                continue;
            }
            let roi = component_roi(component, args);
            component_rois.push(roi);
            if score_rois {
                scored_rois.push((component_score(component), roi));
            }
        }
        merge_rois(component_rois, args);
        dedupe_rois(component_rois, args);
        if score_rois && component_rois.len() > args.max_rois {
            scored_rois.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
            component_rois.clear();
            for (_, roi) in scored_rois.iter().copied().take(args.max_rois) {
                component_rois.push(roi);
            }
            merge_rois(component_rois, args);
            dedupe_rois(component_rois, args);
        }
        append_fragment_cluster_rois(component_rois, roi_components.items.as_slice(), args);
        let bright_guard_rois = if args.bright_roi_deferred {
            component_rois.clone()
        } else {
            Vec::new()
        };
        if args.bright_roi && !args.bright_roi_deferred {
            append_bright_component_rois(
                component_rois,
                bright_run_length.components().items.as_slice(),
                args,
            );
        }
        expand_final_rois(component_rois, args);
        aux_tile_rois.clear();
        if args.aux_tile_roi {
            if args.aux_tile_missing_only {
                propose_missing_tile_roi_components_from_compact_run_bands(
                    aux_tile_mask_args,
                    &aux_tile_compact_high_pass_run_bands,
                    compact_high_pass_run_bands,
                    &mut aux_tile_scratch,
                );
            } else {
                propose_tile_roi_components_from_compact_run_bands(
                    aux_tile_mask_args,
                    &aux_tile_compact_high_pass_run_bands,
                    &mut aux_tile_scratch,
                );
            }
            for component in aux_tile_scratch.components.items.iter().copied() {
                aux_tile_rois.push(component_roi(component, aux_tile_mask_args));
            }
            merge_rois(&mut aux_tile_rois, aux_tile_mask_args);
            dedupe_rois(&mut aux_tile_rois, aux_tile_mask_args);
        }
        if args.horizontal_edge_rois {
            horizontal_edge_rois.clear();
            append_horizontal_edge_pair_rois(
                args,
                compact_high_pass_run_bands,
                &mut horizontal_edge_rois,
            );
            component_rois.extend(horizontal_edge_rois.iter().copied());
            dedupe_rois(component_rois, args);
        }
        if args.luma_tile_rois {
            append_luma_tile_rois(args, raw_frame, &mut luma_tile_scratch, component_rois);
            dedupe_rois(component_rois, args);
        }
        tile_rescue_rois.clear();
        if tile_roi_rescue_should_trigger(args, component_rois)
            && !realtime_should_defer_low_res_tile_rescue(args, component_rois.len())
        {
            let tile_rescue_run_bands = if args.tile_roi_rescue_mask_radius.is_some()
                || args.tile_roi_rescue_mask_offset.is_some()
            {
                apply_high_pass_compact_runs_to_row_bands(
                    &tile_rescue_mask_args,
                    src.as_frame(),
                    &mut tile_rescue_compact_high_pass_run_bands,
                    ThresholdPolarity::BinaryInv,
                )?;
                tile_rescue_compact_high_pass_run_bands.as_slice()
            } else {
                &*compact_high_pass_run_bands
            };
            append_tile_roi_rescue_rois(
                args,
                tile_rescue_run_bands,
                &mut tile_rescue_scratch,
                component_rois,
                &mut tile_rescue_rois,
            );
        }
        run_boundary_predecode_detections.items.clear();
        let roi_trace_rois: &[FrameRoi] = if args.run_boundary_predecode_skip_rois {
            run_boundary_predecode_quads.items.clear();
            let predecode_compact_high_pass_run_bands = if use_roi_quad_alternate_compact_runs {
                roi_quad_compact_high_pass_run_bands.as_slice()
            } else if args.aux_merge_runs {
                aux_merged_compact_high_pass_run_bands.as_slice()
            } else {
                &*compact_high_pass_run_bands
            };
            let band_count = args
                .mask_row_bands
                .max(1)
                .min(args.height)
                .min(predecode_compact_high_pass_run_bands.len());
            for roi in component_rois.iter().copied() {
                if let Some(quad) = run_boundary_extrema_quad(
                    args,
                    predecode_compact_high_pass_run_bands,
                    band_count,
                    roi,
                ) {
                    run_boundary_predecode_quads.items.push(quad);
                }
            }
            if !run_boundary_predecode_quads.items.is_empty() {
                decoder.apply_into(
                    DecodeQuadsArgs {
                        frame: src.as_frame(),
                        quads: &run_boundary_predecode_quads,
                    },
                    &mut run_boundary_predecode_detections,
                )?;
            }
            run_boundary_trace_rois.clear();
            for roi in component_rois.iter().copied() {
                if !roi_has_decoded_detection(roi, &run_boundary_predecode_detections) {
                    run_boundary_trace_rois.push(roi);
                }
            }
            run_boundary_trace_rois.as_slice()
        } else {
            component_rois.as_slice()
        };
        if let Some(writer) = &mut rois_csv {
            let rescue_debug_rois;
            let rois_for_csv = if tile_rescue_rois.is_empty() {
                component_rois.as_slice()
            } else {
                rescue_debug_rois = component_rois
                    .iter()
                    .copied()
                    .chain(tile_rescue_rois.iter().copied())
                    .collect::<Vec<_>>();
                rescue_debug_rois.as_slice()
            };
            writeln!(
                writer,
                "{},{},{}",
                totals_ns.len(),
                rois_for_csv.len(),
                rois_csv_boxes(rois_for_csv)
            )?;
        }
        if let Some(start) = stage_start {
            let now = Instant::now();
            ccl_roi_ns.push(now.duration_since(start).as_nanos());
            stage_start = Some(now);
        }

        let mut frame_roi_deep_timing = RoiQuadDeepTiming::default();
        #[cfg(feature = "rayon")]
        if args.roi_quads_parallel && !roi_quad_parallel_workers.is_empty() {
            let worker_count = if should_process_roi_quads_parallel(
                args,
                roi_trace_rois,
                !roi_quad_parallel_workers.is_empty(),
            ) {
                roi_quad_parallel_workers.len()
            } else {
                1
            };
            let roi_quad_compact_high_pass_run_bands_ref = if use_roi_quad_alternate_compact_runs {
                roi_quad_compact_high_pass_run_bands.as_slice()
            } else if args.aux_merge_runs {
                aux_merged_compact_high_pass_run_bands.as_slice()
            } else {
                &*compact_high_pass_run_bands
            };
            process_roi_quads_parallel_compact_runs(
                args,
                src.as_frame(),
                roi_quad_compact_high_pass_run_bands_ref,
                roi_trace_rois,
                &mut roi_quad_parallel_workers[..worker_count],
                roi_quads,
                args.total_deep_stage_timing
                    .then_some(&mut frame_roi_deep_timing),
            )?;
        } else {
            let serial_compact_high_pass_run_bands: &mut [CompactHighPassRunBand] =
                if use_roi_quad_alternate_compact_runs {
                    &mut roi_quad_compact_high_pass_run_bands
                } else if args.aux_merge_runs {
                    &mut aux_merged_compact_high_pass_run_bands
                } else {
                    &mut *compact_high_pass_run_bands
                };
            process_roi_quads_serial(
                args,
                src.as_frame(),
                raw_frame,
                mask,
                run_image,
                high_pass_run_bands,
                serial_compact_high_pass_run_bands,
                bitmask_image,
                compact_run_image,
                weak_compact_run_image,
                roi_high_pass_threshold,
                quad_finder,
                &mut min_rect_contours,
                &mut single_trace_contours,
                &mut single_trace_quad_extractor,
                &mut hull_dp_scratch,
                &mut large_roi_tiles,
                roi_trace_rois,
                roi_morph_scratch,
                roi_quads,
                args.total_deep_stage_timing
                    .then_some(&mut frame_roi_deep_timing),
            )?;
        }
        #[cfg(not(feature = "rayon"))]
        {
            let serial_compact_high_pass_run_bands: &mut [CompactHighPassRunBand] =
                if use_roi_quad_alternate_compact_runs {
                    &mut roi_quad_compact_high_pass_run_bands
                } else if args.aux_merge_runs {
                    &mut aux_merged_compact_high_pass_run_bands
                } else {
                    &mut *compact_high_pass_run_bands
                };
            process_roi_quads_serial(
                args,
                src.as_frame(),
                raw_frame,
                mask,
                run_image,
                high_pass_run_bands,
                serial_compact_high_pass_run_bands,
                bitmask_image,
                compact_run_image,
                weak_compact_run_image,
                roi_high_pass_threshold,
                quad_finder,
                &mut min_rect_contours,
                &mut single_trace_contours,
                &mut single_trace_quad_extractor,
                &mut hull_dp_scratch,
                &mut large_roi_tiles,
                roi_trace_rois,
                roi_morph_scratch,
                roi_quads,
                args.total_deep_stage_timing
                    .then_some(&mut frame_roi_deep_timing),
            )?;
        }
        if args.aux_tile_roi && !aux_tile_rois.is_empty() {
            let aux_trace_args = if args.aux_tile_trace_aux_mask {
                aux_tile_mask_args
            } else {
                args
            };
            let aux_trace_bands: &mut [CompactHighPassRunBand] = if args.aux_tile_trace_aux_mask {
                &mut aux_tile_compact_high_pass_run_bands
            } else if use_roi_quad_alternate_compact_runs {
                &mut roi_quad_compact_high_pass_run_bands
            } else {
                &mut *compact_high_pass_run_bands
            };
            #[cfg(feature = "rayon")]
            if aux_trace_args.roi_quads_parallel && !roi_quad_parallel_workers.is_empty() {
                let worker_count = if should_process_roi_quads_parallel(
                    aux_trace_args,
                    aux_tile_rois.as_slice(),
                    !roi_quad_parallel_workers.is_empty(),
                ) {
                    roi_quad_parallel_workers.len()
                } else {
                    1
                };
                process_roi_quads_parallel_compact_runs(
                    aux_trace_args,
                    src.as_frame(),
                    aux_trace_bands,
                    aux_tile_rois.as_slice(),
                    &mut roi_quad_parallel_workers[..worker_count],
                    roi_quads,
                    None,
                )?;
            } else {
                process_roi_quads_serial(
                    aux_trace_args,
                    src.as_frame(),
                    raw_frame,
                    mask,
                    run_image,
                    high_pass_run_bands,
                    aux_trace_bands,
                    bitmask_image,
                    compact_run_image,
                    weak_compact_run_image,
                    roi_high_pass_threshold,
                    quad_finder,
                    &mut min_rect_contours,
                    &mut single_trace_contours,
                    &mut single_trace_quad_extractor,
                    &mut hull_dp_scratch,
                    &mut large_roi_tiles,
                    aux_tile_rois.as_slice(),
                    roi_morph_scratch,
                    roi_quads,
                    None,
                )?;
            }
            #[cfg(not(feature = "rayon"))]
            process_roi_quads_serial(
                aux_trace_args,
                src.as_frame(),
                raw_frame,
                mask,
                run_image,
                high_pass_run_bands,
                aux_trace_bands,
                bitmask_image,
                compact_run_image,
                weak_compact_run_image,
                roi_high_pass_threshold,
                quad_finder,
                &mut min_rect_contours,
                &mut single_trace_contours,
                &mut single_trace_quad_extractor,
                &mut hull_dp_scratch,
                &mut large_roi_tiles,
                aux_tile_rois.as_slice(),
                roi_morph_scratch,
                roi_quads,
                None,
            )?;
        }
        if !tile_rescue_rois.is_empty() {
            process_roi_quads_serial(
                rescue_roi_args,
                src.as_frame(),
                raw_frame,
                mask,
                run_image,
                high_pass_run_bands,
                compact_high_pass_run_bands,
                bitmask_image,
                compact_run_image,
                weak_compact_run_image,
                &mut tile_rescue_roi_high_pass_threshold,
                quad_finder,
                &mut min_rect_contours,
                &mut single_trace_contours,
                &mut single_trace_quad_extractor,
                &mut hull_dp_scratch,
                &mut large_roi_tiles,
                tile_rescue_rois.as_slice(),
                roi_morph_scratch,
                roi_quads,
                args.total_deep_stage_timing
                    .then_some(&mut frame_roi_deep_timing),
            )?;
        }
        if args.direct_hole_quads {
            let mut direct_hole_args = args;
            direct_hole_args.weak_rescue_hole_quads = true;
            let direct_hole_bands = if args.aux_merge_runs {
                aux_merged_compact_high_pass_run_bands.as_slice()
            } else {
                &*compact_high_pass_run_bands
            };
            let band_count = direct_hole_args
                .mask_row_bands
                .max(1)
                .min(direct_hole_args.height)
                .min(direct_hole_bands.len());
            append_weak_rescue_hole_quads(
                direct_hole_args,
                direct_hole_bands,
                band_count,
                &mut weak_rescue_hole_run_length,
                roi_quads,
            )?;
            append_weak_rescue_hole_cluster_quads(
                direct_hole_args,
                direct_hole_bands,
                band_count,
                &mut weak_rescue_hole_run_length,
                roi_quads,
            )?;
        }
        if args.direct_hole_cluster_rois {
            let direct_hole_args = args;
            let direct_hole_bands = if args.aux_merge_runs {
                aux_merged_compact_high_pass_run_bands.as_slice()
            } else if direct_hole_cluster_uses_aux_tile {
                aux_tile_compact_high_pass_run_bands.as_slice()
            } else {
                &*compact_high_pass_run_bands
            };
            let band_count = direct_hole_args
                .mask_row_bands
                .max(1)
                .min(direct_hole_args.height)
                .min(direct_hole_bands.len());
            weak_rescue_hole_rois.clear();
            append_weak_rescue_hole_cluster_rois(
                direct_hole_args,
                direct_hole_bands,
                band_count,
                &mut weak_rescue_hole_run_length,
                &mut weak_rescue_hole_rois,
            )?;
            if !weak_rescue_hole_rois.is_empty() {
                process_roi_quads_serial(
                    direct_hole_args,
                    src.as_frame(),
                    raw_frame,
                    mask,
                    run_image,
                    high_pass_run_bands,
                    direct_hole_bands,
                    bitmask_image,
                    compact_run_image,
                    weak_compact_run_image,
                    &mut weak_rescue_roi_high_pass_threshold,
                    quad_finder,
                    &mut min_rect_contours,
                    &mut single_trace_contours,
                    &mut single_trace_quad_extractor,
                    &mut hull_dp_scratch,
                    &mut large_roi_tiles,
                    weak_rescue_hole_rois.as_slice(),
                    roi_morph_scratch,
                    roi_quads,
                    args.total_deep_stage_timing
                        .then_some(&mut frame_roi_deep_timing),
                )?;
            }
        }
        if args.total_deep_stage_timing {
            roi_materialize_ns.push(frame_roi_deep_timing.materialize_ns);
            roi_trace_ns.push(frame_roi_deep_timing.trace_ns);
            roi_counts.push(frame_roi_deep_timing.roi_count);
            roi_quad_counts.push(frame_roi_deep_timing.quad_count);
            roi_trace_roi_counts.push(frame_roi_deep_timing.trace_roi_count);
            roi_trace_roi_area.push(frame_roi_deep_timing.trace_roi_area);
            roi_max_trace_roi_area.push(frame_roi_deep_timing.max_trace_roi_area);
            roi_max_single_ns.push(frame_roi_deep_timing.max_roi_ns);
            roi_max_single_area.push(frame_roi_deep_timing.max_roi_area);
            roi_max_single_quads.push(frame_roi_deep_timing.max_roi_quads);
        }
        if let Some(start) = stage_start {
            let now = Instant::now();
            quad_ns.push(now.duration_since(start).as_nanos());
            stage_start = Some(now);
        }
        if let Some(writer) = &mut quads_csv {
            append_component_bbox_quads(roi_quads, roi_components.items.as_slice(), args);
            append_component_bbox_fallback_quads(roi_quads, roi_components.items.as_slice(), args);
            append_fragment_projected_quads(roi_quads, roi_components.items.as_slice(), args);
            dedup_roi_quads_before_decode(args, roi_quads);
            writeln!(
                writer,
                "{},{},{}",
                totals_ns.len(),
                roi_quads.items.len(),
                quads_corners_csv(roi_quads)
            )?;
        }
        if quads_csv.is_none() {
            append_component_bbox_quads(roi_quads, roi_components.items.as_slice(), args);
            append_component_bbox_fallback_quads(roi_quads, roi_components.items.as_slice(), args);
            append_fragment_projected_quads(roi_quads, roi_components.items.as_slice(), args);
            dedup_roi_quads_before_decode(args, roi_quads);
        }
        expand_quads_before_decode_if_requested(args, roi_quads);
        predecode_refine_quads_if_requested(args, raw_frame, roi_quads);
        decoder.apply_into(
            DecodeQuadsArgs {
                frame: src.as_frame(),
                quads: roi_quads,
            },
            detections,
        )?;
        if args.component_bbox_predecode_skip_rois && !args.component_bbox_predecode_gate_only {
            detections
                .items
                .extend(bbox_predecode_detections.items.iter().copied());
        }
        if args.run_boundary_predecode_skip_rois {
            detections
                .items
                .extend(run_boundary_predecode_detections.items.iter().copied());
        }
        if should_run_boundary_postdecode_rescue(args, detections.items.len(), roi_trace_rois.len())
        {
            run_boundary_predecode_quads.items.clear();
            let postdecode_compact_high_pass_run_bands = if use_roi_quad_alternate_compact_runs {
                roi_quad_compact_high_pass_run_bands.as_slice()
            } else {
                &*compact_high_pass_run_bands
            };
            let band_count = args
                .mask_row_bands
                .max(1)
                .min(args.height)
                .min(postdecode_compact_high_pass_run_bands.len());
            for roi in roi_trace_rois.iter().copied() {
                if roi_has_decoded_detection(roi, detections) {
                    continue;
                }
                if let Some(quad) = run_boundary_extrema_quad(
                    args,
                    postdecode_compact_high_pass_run_bands,
                    band_count,
                    roi,
                ) {
                    run_boundary_predecode_quads.items.push(quad);
                }
            }
            if !run_boundary_predecode_quads.items.is_empty() {
                run_boundary_predecode_detections.items.clear();
                decoder.apply_into(
                    DecodeQuadsArgs {
                        frame: src.as_frame(),
                        quads: &run_boundary_predecode_quads,
                    },
                    &mut run_boundary_predecode_detections,
                )?;
                detections
                    .items
                    .extend(run_boundary_predecode_detections.items.iter().copied());
            }
        }
        postprocess_detections_for_rescue_trigger(args, raw_frame, detections);
        let weak_rescue_start = Instant::now();
        let weak_rescue_detection_count_before = detections.items.len();
        let mut frame_weak_rescue_triggered = 0usize;
        let mut frame_weak_rescue_kind = 0usize;
        let mut frame_weak_rescue_sparse = 0usize;
        let mut frame_weak_rescue_roi_only_ns = 0u128;
        let mut frame_weak_rescue_mask_ns = 0u128;
        let mut frame_weak_rescue_proposal_ns = 0u128;
        let mut frame_weak_rescue_trace_ns = 0u128;
        let mut frame_weak_rescue_decode_ns = 0u128;
        let mut frame_weak_rescue_post_ns = 0u128;
        let mut frame_weak_rescue_roi_count = 0usize;
        let mut frame_weak_rescue_quad_count = 0usize;
        let mut frame_weak_rescue_detection_count = 0usize;
        let mut frame_weak_rescue_roi_only_quad_count = 0usize;
        let mut frame_weak_rescue_roi_only_detection_count = 0usize;
        let mut frame_weak_rescue_roi_deep_timing = RoiQuadDeepTiming::default();
        if !args.disable_weak_rescue
            && let Some(weak_rescue_plan) =
                realtime_weak_rescue_plan(args, raw_frame, detections.items.len(), component_rois)
        {
            let weak_rescue_args = weak_rescue_plan.args;
            frame_weak_rescue_triggered = 1;
            frame_weak_rescue_kind = weak_rescue_plan.kind.index();
            ensure_box_high_pass_threshold_config(
                &mut weak_rescue_roi_high_pass_threshold,
                weak_rescue_args,
            );
            let sparse_wide_rescue = weak_rescue_plan.kind == WeakRescueKind::SparseWideSheet;
            frame_weak_rescue_sparse = usize::from(sparse_wide_rescue);
            let mut weak_rescue_satisfied = false;
            if !component_rois.is_empty() {
                let roi_only_start = args.total_deep_stage_timing.then(Instant::now);
                let mut roi_only_args = weak_rescue_args;
                roi_only_args.roi_mask_mode = RoiMaskMode::FrameRoiThreshold;
                roi_only_args.roi_quads_local_mask = false;
                roi_only_args.roi_quads_parallel = false;
                if component_rois.len() > 8 {
                    roi_only_args.mask_radius = roi_only_args.mask_radius.min(7);
                    roi_only_args.mask_offset = roi_only_args.mask_offset.max(3);
                }

                weak_rescue_rois.clear();
                weak_rescue_rois.extend(component_rois.iter().copied());
                weak_rescue_quads.items.clear();
                process_roi_quads_serial(
                    roi_only_args,
                    src.as_frame(),
                    raw_frame,
                    mask,
                    run_image,
                    high_pass_run_bands,
                    &mut weak_rescue_compact_high_pass_run_bands,
                    bitmask_image,
                    compact_run_image,
                    weak_compact_run_image,
                    &mut weak_rescue_roi_high_pass_threshold,
                    quad_finder,
                    &mut min_rect_contours,
                    &mut single_trace_contours,
                    &mut single_trace_quad_extractor,
                    &mut hull_dp_scratch,
                    &mut large_roi_tiles,
                    weak_rescue_rois.as_slice(),
                    roi_morph_scratch,
                    &mut weak_rescue_quads,
                    args.total_deep_stage_timing
                        .then_some(&mut frame_weak_rescue_roi_deep_timing),
                )?;
                dedup_roi_quads_before_decode(roi_only_args, &mut weak_rescue_quads);
                expand_quads_before_decode_if_requested(roi_only_args, &mut weak_rescue_quads);
                predecode_refine_quads_if_requested(
                    roi_only_args,
                    raw_frame,
                    &mut weak_rescue_quads,
                );
                frame_weak_rescue_roi_only_quad_count = weak_rescue_quads.items.len();
                if !weak_rescue_quads.items.is_empty() {
                    weak_rescue_detections.items.clear();
                    let decode_start = args.total_deep_stage_timing.then(Instant::now);
                    decoder.apply_into(
                        DecodeQuadsArgs {
                            frame: src.as_frame(),
                            quads: &weak_rescue_quads,
                        },
                        &mut weak_rescue_detections,
                    )?;
                    if let Some(start) = decode_start {
                        frame_weak_rescue_decode_ns =
                            frame_weak_rescue_decode_ns.saturating_add(start.elapsed().as_nanos());
                    }
                    frame_weak_rescue_roi_only_detection_count = weak_rescue_detections.items.len();
                    if !weak_rescue_detections.items.is_empty() {
                        let before_roi_only_detections = detections.items.len();
                        let mut candidate_detections = detections.clone();
                        candidate_detections
                            .items
                            .extend(weak_rescue_detections.items.iter().copied());
                        let post_start = args.total_deep_stage_timing.then(Instant::now);
                        postprocess_detections_for_rescue_trigger(
                            args,
                            raw_frame,
                            &mut candidate_detections,
                        );
                        if let Some(start) = post_start {
                            frame_weak_rescue_post_ns = frame_weak_rescue_post_ns
                                .saturating_add(start.elapsed().as_nanos());
                        }
                        let after_roi_only_detections = candidate_detections.items.len();
                        *detections = candidate_detections;
                        roi_quads
                            .items
                            .extend(weak_rescue_quads.items.iter().copied());
                        dedup_roi_quads_before_decode(args, roi_quads);
                        weak_rescue_satisfied = weak_rescue_roi_only_should_skip_full(
                            args,
                            weak_rescue_plan.kind,
                            raw_frame,
                            before_roi_only_detections,
                            after_roi_only_detections,
                            frame_weak_rescue_roi_only_detection_count,
                            component_rois,
                        );
                    }
                }
                if let Some(start) = roi_only_start {
                    frame_weak_rescue_roi_only_ns = start.elapsed().as_nanos();
                }
            }
            if !weak_rescue_satisfied {
                weak_rescue_satisfied = weak_rescue_roi_only_should_skip_full(
                    args,
                    weak_rescue_plan.kind,
                    raw_frame,
                    weak_rescue_detection_count_before,
                    detections.items.len(),
                    frame_weak_rescue_roi_only_detection_count,
                    component_rois,
                );
            }
            if !weak_rescue_satisfied
                && args.weak_rescue_hole_source_normal
                && args.weak_rescue_hole_skip_full_min_detections > 0
            {
                weak_rescue_quads.items.clear();
                let normal_band_count = args
                    .mask_row_bands
                    .max(1)
                    .min(args.height)
                    .min(compact_high_pass_run_bands.len());
                let proposal_start = args.total_deep_stage_timing.then(Instant::now);
                append_weak_rescue_hole_quads(
                    args,
                    compact_high_pass_run_bands,
                    normal_band_count,
                    &mut weak_rescue_hole_run_length,
                    &mut weak_rescue_quads,
                )?;
                append_weak_rescue_hole_cluster_quads(
                    args,
                    compact_high_pass_run_bands,
                    normal_band_count,
                    &mut weak_rescue_hole_run_length,
                    &mut weak_rescue_quads,
                )?;
                if let Some(start) = proposal_start {
                    frame_weak_rescue_proposal_ns =
                        frame_weak_rescue_proposal_ns.saturating_add(start.elapsed().as_nanos());
                }
                if !weak_rescue_quads.items.is_empty() {
                    dedup_roi_quads_before_decode(args, &mut weak_rescue_quads);
                    expand_quads_before_decode_if_requested(args, &mut weak_rescue_quads);
                    weak_rescue_hole_detections.items.clear();
                    let decode_start = args.total_deep_stage_timing.then(Instant::now);
                    decoder.apply_into(
                        DecodeQuadsArgs {
                            frame: src.as_frame(),
                            quads: &weak_rescue_quads,
                        },
                        &mut weak_rescue_hole_detections,
                    )?;
                    if let Some(start) = decode_start {
                        frame_weak_rescue_decode_ns =
                            frame_weak_rescue_decode_ns.saturating_add(start.elapsed().as_nanos());
                    }
                    if weak_rescue_hole_detections.items.len()
                        >= args.weak_rescue_hole_skip_full_min_detections
                    {
                        frame_weak_rescue_quad_count = weak_rescue_quads.items.len();
                        frame_weak_rescue_detection_count = weak_rescue_hole_detections.items.len();
                        detections
                            .items
                            .extend(weak_rescue_hole_detections.items.iter().copied());
                        roi_quads
                            .items
                            .extend(weak_rescue_quads.items.iter().copied());
                        dedup_roi_quads_before_decode(args, roi_quads);
                        weak_rescue_satisfied = true;
                    } else {
                        weak_rescue_quads.items.clear();
                    }
                }
            }
            if weak_rescue_satisfied {
                if std::env::var_os("EIDOS_WEAK_RESCUE_DEBUG").is_some() {
                    eprintln!(
                        "weak_rescue_roi_only_result rois={} quads={} detections={}",
                        weak_rescue_rois.len(),
                        weak_rescue_quads.items.len(),
                        weak_rescue_detections.items.len()
                    );
                }
            } else if !sparse_wide_rescue {
                let mask_start = args.total_deep_stage_timing.then(Instant::now);
                apply_high_pass_compact_runs_to_row_bands(
                    &weak_rescue_args,
                    src.as_frame(),
                    &mut weak_rescue_compact_high_pass_run_bands,
                    ThresholdPolarity::BinaryInv,
                )?;
                if let Some(start) = mask_start {
                    frame_weak_rescue_mask_ns = start.elapsed().as_nanos();
                }
                let band_count = weak_rescue_args
                    .mask_row_bands
                    .max(1)
                    .min(weak_rescue_args.height)
                    .min(weak_rescue_compact_high_pass_run_bands.len());
                weak_rescue_rois.clear();
                let proposal_start = args.total_deep_stage_timing.then(Instant::now);
                if weak_rescue_args.weak_rescue_edge_tile_proposal {
                    propose_edge_tile_roi_components_from_compact_run_bands(
                        weak_rescue_args,
                        &weak_rescue_compact_high_pass_run_bands,
                        &mut tile_rescue_scratch,
                    );
                    for component in tile_rescue_scratch.components.items.iter().copied() {
                        if component_passes_for_weak_rescue_roi_proposal(
                            component,
                            weak_rescue_args,
                        ) {
                            weak_rescue_rois.push(component_roi(component, weak_rescue_args));
                        }
                    }
                    if std::env::var_os("EIDOS_WEAK_RESCUE_DEBUG").is_some() {
                        eprintln!(
                            "weak_rescue_premerge_edge_tile_components={}",
                            components_csv_boxes(tile_rescue_scratch.components.items.as_slice())
                        );
                        eprintln!(
                            "weak_rescue_premerge_rois={}",
                            rois_csv_boxes(&weak_rescue_rois)
                        );
                    }
                } else if weak_rescue_args.tile_roi_proposal {
                    propose_tile_roi_components_from_compact_run_bands(
                        weak_rescue_args,
                        &weak_rescue_compact_high_pass_run_bands,
                        &mut weak_rescue_tile_scratch,
                    );
                    for component in weak_rescue_tile_scratch.components.items.iter().copied() {
                        if component_passes_for_weak_rescue_roi_proposal(
                            component,
                            weak_rescue_args,
                        ) {
                            weak_rescue_rois.push(component_roi(component, weak_rescue_args));
                        }
                    }
                    if std::env::var_os("EIDOS_WEAK_RESCUE_DEBUG").is_some() {
                        eprintln!(
                            "weak_rescue_premerge_tile_components={}",
                            components_csv_boxes(
                                weak_rescue_tile_scratch.components.items.as_slice()
                            )
                        );
                        eprintln!(
                            "weak_rescue_premerge_rois={}",
                            rois_csv_boxes(&weak_rescue_rois)
                        );
                    }
                } else if weak_rescue_args.weak_rescue_missing_tile_proposal {
                    propose_missing_tile_roi_components_from_compact_run_bands(
                        weak_rescue_args,
                        &weak_rescue_compact_high_pass_run_bands,
                        compact_high_pass_run_bands,
                        &mut weak_rescue_tile_scratch,
                    );
                    for component in weak_rescue_tile_scratch.components.items.iter().copied() {
                        if component_passes_for_weak_rescue_roi_proposal(
                            component,
                            weak_rescue_args,
                        ) {
                            weak_rescue_rois.push(component_roi(component, weak_rescue_args));
                        }
                    }
                    if std::env::var_os("EIDOS_WEAK_RESCUE_DEBUG").is_some() {
                        eprintln!(
                            "weak_rescue_premerge_missing_tile_components={}",
                            components_csv_boxes(
                                weak_rescue_tile_scratch.components.items.as_slice()
                            )
                        );
                        eprintln!(
                            "weak_rescue_premerge_rois={}",
                            rois_csv_boxes(&weak_rescue_rois)
                        );
                    }
                } else {
                    let run_count_hint = compact_high_pass_run_count(
                        &weak_rescue_compact_high_pass_run_bands,
                        band_count,
                    );
                    let bands = weak_rescue_compact_high_pass_run_bands[..band_count]
                        .iter()
                        .map(|(_, runs, row_start)| (*row_start, runs));
                    if weak_rescue_args.ccl_run_dilate_x > 0 {
                        weak_rescue_run_length
                            .apply_sorted_binary_runs_without_label_image_with_component_filter(
                                weak_rescue_args.width as u32,
                                weak_rescue_args.height as u32,
                                DilatedCompactRunBandIter::new(
                                    &weak_rescue_compact_high_pass_run_bands,
                                    band_count,
                                    weak_rescue_args.ccl_run_dilate_x,
                                    weak_rescue_args.width,
                                ),
                                run_count_hint,
                                component_filter_config(weak_rescue_args),
                            )?;
                    } else if weak_rescue_args.ccl_min_run_width > 1 {
                        weak_rescue_run_length
                            .apply_sorted_binary_runs_without_label_image_with_component_filter(
                                weak_rescue_args.width as u32,
                                weak_rescue_args.height as u32,
                                MinWidthCompactRunBandIter::new(
                                    &weak_rescue_compact_high_pass_run_bands,
                                    band_count,
                                    weak_rescue_args.ccl_min_run_width,
                                ),
                                run_count_hint,
                                component_filter_config(weak_rescue_args),
                            )?;
                    } else if weak_rescue_args.ccl_row_merge_gap > 0 {
                        weak_rescue_run_length
                            .apply_sorted_binary_runs_without_label_image_with_component_filter(
                                weak_rescue_args.width as u32,
                                weak_rescue_args.height as u32,
                                MergedCompactRunBandIter::new(
                                    &weak_rescue_compact_high_pass_run_bands,
                                    band_count,
                                    weak_rescue_args.ccl_row_merge_gap,
                                ),
                                run_count_hint,
                                component_filter_config(weak_rescue_args),
                            )?;
                    } else if weak_rescue_args.ccl_prune_isolated_run_width > 0 {
                        weak_rescue_run_length
                            .apply_sorted_binary_runs_without_label_image_with_component_filter(
                                weak_rescue_args.width as u32,
                                weak_rescue_args.height as u32,
                                PrunedCompactRunBandIter::new(
                                    &weak_rescue_compact_high_pass_run_bands,
                                    band_count,
                                    weak_rescue_args.ccl_prune_isolated_run_width,
                                    weak_rescue_args.ccl_prune_isolated_run_gap,
                                ),
                                run_count_hint,
                                component_filter_config(weak_rescue_args),
                            )?;
                    } else {
                        weak_rescue_run_length
                            .apply_compact_run_bands_without_label_image_with_component_filter(
                                weak_rescue_args.width as u32,
                                weak_rescue_args.height as u32,
                                bands,
                                run_count_hint,
                                component_filter_config(weak_rescue_args),
                            )?;
                    }

                    for component in weak_rescue_run_length.components().items.iter().copied() {
                        if component_passes_for_weak_rescue_roi_proposal(
                            component,
                            weak_rescue_args,
                        ) {
                            weak_rescue_rois.push(component_roi(component, weak_rescue_args));
                        }
                    }
                    if std::env::var_os("EIDOS_WEAK_RESCUE_DEBUG").is_some() {
                        eprintln!(
                            "weak_rescue_premerge_components={}",
                            components_csv_boxes(
                                weak_rescue_run_length.components().items.as_slice()
                            )
                        );
                        eprintln!(
                            "weak_rescue_premerge_rois={}",
                            rois_csv_boxes(&weak_rescue_rois)
                        );
                    }
                }
                weak_rescue_quads.items.clear();
                let mut weak_rescue_hole_skip_full = false;
                if weak_rescue_args.weak_rescue_component_bbox_quads
                    && weak_rescue_args.weak_rescue_component_bbox_skip_full_min_detections > 0
                    && !weak_rescue_args.tile_roi_proposal
                    && !weak_rescue_args.weak_rescue_edge_tile_proposal
                    && !weak_rescue_args.weak_rescue_missing_tile_proposal
                {
                    let bbox_start = args.total_deep_stage_timing.then(Instant::now);
                    for component in weak_rescue_run_length.components().items.iter().copied() {
                        if component_passes_for_weak_rescue_roi_proposal(
                            component,
                            weak_rescue_args,
                        ) {
                            weak_rescue_quads.items.push(component_bbox_quad(component));
                        }
                    }
                    dedup_roi_quads_before_decode(weak_rescue_args, &mut weak_rescue_quads);
                    if let Some(start) = bbox_start {
                        frame_weak_rescue_proposal_ns = frame_weak_rescue_proposal_ns
                            .saturating_add(start.elapsed().as_nanos());
                    }
                    if !weak_rescue_quads.items.is_empty() {
                        weak_rescue_detections.items.clear();
                        let decode_start = args.total_deep_stage_timing.then(Instant::now);
                        decoder.apply_into(
                            DecodeQuadsArgs {
                                frame: src.as_frame(),
                                quads: &weak_rescue_quads,
                            },
                            &mut weak_rescue_detections,
                        )?;
                        if let Some(start) = decode_start {
                            frame_weak_rescue_decode_ns = frame_weak_rescue_decode_ns
                                .saturating_add(start.elapsed().as_nanos());
                        }
                        let mut candidate_detections = detections.clone();
                        candidate_detections
                            .items
                            .extend(weak_rescue_detections.items.iter().copied());
                        let post_start = args.total_deep_stage_timing.then(Instant::now);
                        postprocess_detections_for_rescue_trigger(
                            args,
                            raw_frame,
                            &mut candidate_detections,
                        );
                        if let Some(start) = post_start {
                            frame_weak_rescue_post_ns = frame_weak_rescue_post_ns
                                .saturating_add(start.elapsed().as_nanos());
                        }
                        if candidate_detections.items.len()
                            >= weak_rescue_args.weak_rescue_component_bbox_skip_full_min_detections
                        {
                            frame_weak_rescue_quad_count = weak_rescue_quads.items.len();
                            frame_weak_rescue_detection_count = weak_rescue_detections.items.len();
                            *detections = candidate_detections;
                            component_rois.extend(weak_rescue_rois.iter().copied());
                            dedupe_rois(component_rois, args);
                            roi_quads
                                .items
                                .extend(weak_rescue_quads.items.iter().copied());
                            dedup_roi_quads_before_decode(args, roi_quads);
                            weak_rescue_hole_skip_full = true;
                        }
                    }
                    if !weak_rescue_hole_skip_full {
                        weak_rescue_quads.items.clear();
                    }
                }
                if !weak_rescue_hole_skip_full
                    && weak_rescue_args.weak_rescue_component_project_quads
                    && weak_rescue_args.weak_rescue_component_project_skip_full_min_detections > 0
                    && !weak_rescue_args.tile_roi_proposal
                    && !weak_rescue_args.weak_rescue_edge_tile_proposal
                    && !weak_rescue_args.weak_rescue_missing_tile_proposal
                {
                    let project_start = args.total_deep_stage_timing.then(Instant::now);
                    append_weak_rescue_component_project_quads(
                        &mut weak_rescue_quads,
                        weak_rescue_run_length.components().items.as_slice(),
                        weak_rescue_args,
                    );
                    dedup_roi_quads_before_decode(weak_rescue_args, &mut weak_rescue_quads);
                    expand_quads_before_decode_if_requested(
                        weak_rescue_args,
                        &mut weak_rescue_quads,
                    );
                    if let Some(start) = project_start {
                        frame_weak_rescue_proposal_ns = frame_weak_rescue_proposal_ns
                            .saturating_add(start.elapsed().as_nanos());
                    }
                    if !weak_rescue_quads.items.is_empty() {
                        weak_rescue_detections.items.clear();
                        let decode_start = args.total_deep_stage_timing.then(Instant::now);
                        decoder.apply_into(
                            DecodeQuadsArgs {
                                frame: src.as_frame(),
                                quads: &weak_rescue_quads,
                            },
                            &mut weak_rescue_detections,
                        )?;
                        if let Some(start) = decode_start {
                            frame_weak_rescue_decode_ns = frame_weak_rescue_decode_ns
                                .saturating_add(start.elapsed().as_nanos());
                        }
                        let mut candidate_detections = detections.clone();
                        candidate_detections
                            .items
                            .extend(weak_rescue_detections.items.iter().copied());
                        let post_start = args.total_deep_stage_timing.then(Instant::now);
                        postprocess_detections_for_rescue_trigger(
                            args,
                            raw_frame,
                            &mut candidate_detections,
                        );
                        if let Some(start) = post_start {
                            frame_weak_rescue_post_ns = frame_weak_rescue_post_ns
                                .saturating_add(start.elapsed().as_nanos());
                        }
                        if candidate_detections.items.len()
                            >= weak_rescue_args
                                .weak_rescue_component_project_skip_full_min_detections
                        {
                            frame_weak_rescue_quad_count = weak_rescue_quads.items.len();
                            frame_weak_rescue_detection_count = weak_rescue_detections.items.len();
                            *detections = candidate_detections;
                            component_rois.extend(weak_rescue_rois.iter().copied());
                            dedupe_rois(component_rois, args);
                            roi_quads
                                .items
                                .extend(weak_rescue_quads.items.iter().copied());
                            dedup_roi_quads_before_decode(args, roi_quads);
                            weak_rescue_hole_skip_full = true;
                        }
                    }
                    if !weak_rescue_hole_skip_full {
                        weak_rescue_quads.items.clear();
                    }
                }
                if !weak_rescue_hole_skip_full
                    && weak_rescue_args.weak_rescue_component_perimeter_quads
                    && weak_rescue_args.weak_rescue_component_perimeter_skip_full_min_detections > 0
                    && !weak_rescue_args.tile_roi_proposal
                    && !weak_rescue_args.weak_rescue_edge_tile_proposal
                    && !weak_rescue_args.weak_rescue_missing_tile_proposal
                {
                    let perimeter_start = args.total_deep_stage_timing.then(Instant::now);
                    append_weak_rescue_component_perimeter_quads(
                        &mut weak_rescue_quads,
                        weak_rescue_run_length.components().items.as_slice(),
                        weak_rescue_args,
                    );
                    dedup_roi_quads_before_decode(weak_rescue_args, &mut weak_rescue_quads);
                    expand_quads_before_decode_if_requested(
                        weak_rescue_args,
                        &mut weak_rescue_quads,
                    );
                    if let Some(start) = perimeter_start {
                        frame_weak_rescue_proposal_ns = frame_weak_rescue_proposal_ns
                            .saturating_add(start.elapsed().as_nanos());
                    }
                    if !weak_rescue_quads.items.is_empty() {
                        weak_rescue_detections.items.clear();
                        let decode_start = args.total_deep_stage_timing.then(Instant::now);
                        decoder.apply_into(
                            DecodeQuadsArgs {
                                frame: src.as_frame(),
                                quads: &weak_rescue_quads,
                            },
                            &mut weak_rescue_detections,
                        )?;
                        if let Some(start) = decode_start {
                            frame_weak_rescue_decode_ns = frame_weak_rescue_decode_ns
                                .saturating_add(start.elapsed().as_nanos());
                        }
                        let mut candidate_detections = detections.clone();
                        candidate_detections
                            .items
                            .extend(weak_rescue_detections.items.iter().copied());
                        let post_start = args.total_deep_stage_timing.then(Instant::now);
                        postprocess_detections_for_rescue_trigger(
                            args,
                            raw_frame,
                            &mut candidate_detections,
                        );
                        if let Some(start) = post_start {
                            frame_weak_rescue_post_ns = frame_weak_rescue_post_ns
                                .saturating_add(start.elapsed().as_nanos());
                        }
                        if candidate_detections.items.len()
                            >= weak_rescue_args
                                .weak_rescue_component_perimeter_skip_full_min_detections
                        {
                            frame_weak_rescue_quad_count = weak_rescue_quads.items.len();
                            frame_weak_rescue_detection_count = weak_rescue_detections.items.len();
                            *detections = candidate_detections;
                            component_rois.extend(weak_rescue_rois.iter().copied());
                            dedupe_rois(component_rois, args);
                            roi_quads
                                .items
                                .extend(weak_rescue_quads.items.iter().copied());
                            dedup_roi_quads_before_decode(args, roi_quads);
                            weak_rescue_hole_skip_full = true;
                        }
                    }
                    if !weak_rescue_hole_skip_full {
                        weak_rescue_quads.items.clear();
                    }
                }
                if !weak_rescue_hole_skip_full
                    && weak_rescue_args.weak_rescue_component_pca_quads
                    && weak_rescue_args.weak_rescue_component_pca_skip_full_min_detections > 0
                    && !weak_rescue_args.tile_roi_proposal
                    && !weak_rescue_args.weak_rescue_edge_tile_proposal
                    && !weak_rescue_args.weak_rescue_missing_tile_proposal
                {
                    let pca_start = args.total_deep_stage_timing.then(Instant::now);
                    append_weak_rescue_component_pca_quads(
                        &mut weak_rescue_quads,
                        weak_rescue_run_length.components().items.as_slice(),
                        weak_rescue_args,
                    );
                    dedup_roi_quads_before_decode(weak_rescue_args, &mut weak_rescue_quads);
                    expand_quads_before_decode_if_requested(
                        weak_rescue_args,
                        &mut weak_rescue_quads,
                    );
                    if let Some(start) = pca_start {
                        frame_weak_rescue_proposal_ns = frame_weak_rescue_proposal_ns
                            .saturating_add(start.elapsed().as_nanos());
                    }
                    if !weak_rescue_quads.items.is_empty() {
                        weak_rescue_detections.items.clear();
                        let decode_start = args.total_deep_stage_timing.then(Instant::now);
                        decoder.apply_into(
                            DecodeQuadsArgs {
                                frame: src.as_frame(),
                                quads: &weak_rescue_quads,
                            },
                            &mut weak_rescue_detections,
                        )?;
                        if let Some(start) = decode_start {
                            frame_weak_rescue_decode_ns = frame_weak_rescue_decode_ns
                                .saturating_add(start.elapsed().as_nanos());
                        }
                        let mut candidate_detections = detections.clone();
                        candidate_detections
                            .items
                            .extend(weak_rescue_detections.items.iter().copied());
                        let post_start = args.total_deep_stage_timing.then(Instant::now);
                        postprocess_detections_for_rescue_trigger(
                            args,
                            raw_frame,
                            &mut candidate_detections,
                        );
                        if let Some(start) = post_start {
                            frame_weak_rescue_post_ns = frame_weak_rescue_post_ns
                                .saturating_add(start.elapsed().as_nanos());
                        }
                        if candidate_detections.items.len()
                            >= weak_rescue_args.weak_rescue_component_pca_skip_full_min_detections
                        {
                            frame_weak_rescue_quad_count = weak_rescue_quads.items.len();
                            frame_weak_rescue_detection_count = weak_rescue_detections.items.len();
                            *detections = candidate_detections;
                            component_rois.extend(weak_rescue_rois.iter().copied());
                            dedupe_rois(component_rois, args);
                            roi_quads
                                .items
                                .extend(weak_rescue_quads.items.iter().copied());
                            dedup_roi_quads_before_decode(args, roi_quads);
                            weak_rescue_hole_skip_full = true;
                        }
                    }
                    if !weak_rescue_hole_skip_full {
                        weak_rescue_quads.items.clear();
                    }
                }
                if !weak_rescue_hole_skip_full
                    && weak_rescue_args.weak_rescue_component_grid_quads
                    && weak_rescue_args.weak_rescue_component_grid_skip_full_min_detections > 0
                    && !weak_rescue_args.tile_roi_proposal
                    && !weak_rescue_args.weak_rescue_edge_tile_proposal
                    && !weak_rescue_args.weak_rescue_missing_tile_proposal
                {
                    let grid_start = args.total_deep_stage_timing.then(Instant::now);
                    append_weak_rescue_component_grid_quads(
                        &mut weak_rescue_quads,
                        weak_rescue_run_length.components().items.as_slice(),
                        weak_rescue_args,
                    );
                    dedup_roi_quads_before_decode(weak_rescue_args, &mut weak_rescue_quads);
                    expand_quads_before_decode_if_requested(
                        weak_rescue_args,
                        &mut weak_rescue_quads,
                    );
                    if let Some(start) = grid_start {
                        frame_weak_rescue_proposal_ns = frame_weak_rescue_proposal_ns
                            .saturating_add(start.elapsed().as_nanos());
                    }
                    if !weak_rescue_quads.items.is_empty() {
                        weak_rescue_detections.items.clear();
                        let decode_start = args.total_deep_stage_timing.then(Instant::now);
                        decoder.apply_into(
                            DecodeQuadsArgs {
                                frame: src.as_frame(),
                                quads: &weak_rescue_quads,
                            },
                            &mut weak_rescue_detections,
                        )?;
                        if let Some(start) = decode_start {
                            frame_weak_rescue_decode_ns = frame_weak_rescue_decode_ns
                                .saturating_add(start.elapsed().as_nanos());
                        }
                        let mut candidate_detections = detections.clone();
                        candidate_detections
                            .items
                            .extend(weak_rescue_detections.items.iter().copied());
                        let post_start = args.total_deep_stage_timing.then(Instant::now);
                        postprocess_detections_for_rescue_trigger(
                            args,
                            raw_frame,
                            &mut candidate_detections,
                        );
                        if let Some(start) = post_start {
                            frame_weak_rescue_post_ns = frame_weak_rescue_post_ns
                                .saturating_add(start.elapsed().as_nanos());
                        }
                        if candidate_detections.items.len()
                            >= weak_rescue_args.weak_rescue_component_grid_skip_full_min_detections
                        {
                            frame_weak_rescue_quad_count = weak_rescue_quads.items.len();
                            frame_weak_rescue_detection_count = weak_rescue_detections.items.len();
                            *detections = candidate_detections;
                            component_rois.extend(weak_rescue_rois.iter().copied());
                            dedupe_rois(component_rois, args);
                            roi_quads
                                .items
                                .extend(weak_rescue_quads.items.iter().copied());
                            dedup_roi_quads_before_decode(args, roi_quads);
                            weak_rescue_hole_skip_full = true;
                        }
                    }
                    if !weak_rescue_hole_skip_full {
                        weak_rescue_quads.items.clear();
                    }
                }
                if !weak_rescue_hole_skip_full
                    && weak_rescue_args.weak_rescue_component_neighbor_project_quads
                    && weak_rescue_args
                        .weak_rescue_component_neighbor_project_skip_full_min_detections
                        > 0
                    && !weak_rescue_args.tile_roi_proposal
                    && !weak_rescue_args.weak_rescue_edge_tile_proposal
                    && !weak_rescue_args.weak_rescue_missing_tile_proposal
                {
                    let neighbor_start = args.total_deep_stage_timing.then(Instant::now);
                    append_weak_rescue_component_neighbor_project_quads(
                        &mut weak_rescue_quads,
                        weak_rescue_run_length.components().items.as_slice(),
                        detections,
                        weak_rescue_args,
                    );
                    dedup_roi_quads_before_decode(weak_rescue_args, &mut weak_rescue_quads);
                    expand_quads_before_decode_if_requested(
                        weak_rescue_args,
                        &mut weak_rescue_quads,
                    );
                    if let Some(start) = neighbor_start {
                        frame_weak_rescue_proposal_ns = frame_weak_rescue_proposal_ns
                            .saturating_add(start.elapsed().as_nanos());
                    }
                    if !weak_rescue_quads.items.is_empty() {
                        weak_rescue_detections.items.clear();
                        let decode_start = args.total_deep_stage_timing.then(Instant::now);
                        decoder.apply_into(
                            DecodeQuadsArgs {
                                frame: src.as_frame(),
                                quads: &weak_rescue_quads,
                            },
                            &mut weak_rescue_detections,
                        )?;
                        if let Some(start) = decode_start {
                            frame_weak_rescue_decode_ns = frame_weak_rescue_decode_ns
                                .saturating_add(start.elapsed().as_nanos());
                        }
                        let mut candidate_detections = detections.clone();
                        candidate_detections
                            .items
                            .extend(weak_rescue_detections.items.iter().copied());
                        let post_start = args.total_deep_stage_timing.then(Instant::now);
                        postprocess_detections_for_rescue_trigger(
                            args,
                            raw_frame,
                            &mut candidate_detections,
                        );
                        if let Some(start) = post_start {
                            frame_weak_rescue_post_ns = frame_weak_rescue_post_ns
                                .saturating_add(start.elapsed().as_nanos());
                        }
                        if candidate_detections.items.len()
                            >= weak_rescue_args
                                .weak_rescue_component_neighbor_project_skip_full_min_detections
                        {
                            frame_weak_rescue_quad_count = weak_rescue_quads.items.len();
                            frame_weak_rescue_detection_count = weak_rescue_detections.items.len();
                            *detections = candidate_detections;
                            component_rois.extend(weak_rescue_rois.iter().copied());
                            dedupe_rois(component_rois, args);
                            roi_quads
                                .items
                                .extend(weak_rescue_quads.items.iter().copied());
                            dedup_roi_quads_before_decode(args, roi_quads);
                            weak_rescue_hole_skip_full = true;
                        }
                    }
                    if !weak_rescue_hole_skip_full {
                        weak_rescue_quads.items.clear();
                    }
                }
                if !weak_rescue_hole_skip_full
                    && weak_rescue_args.weak_rescue_component_lattice_quads
                    && weak_rescue_args.weak_rescue_component_lattice_skip_full_min_detections > 0
                    && !weak_rescue_args.tile_roi_proposal
                    && !weak_rescue_args.weak_rescue_edge_tile_proposal
                    && !weak_rescue_args.weak_rescue_missing_tile_proposal
                {
                    let lattice_start = args.total_deep_stage_timing.then(Instant::now);
                    append_weak_rescue_component_lattice_quads(
                        &mut weak_rescue_quads,
                        weak_rescue_run_length.components().items.as_slice(),
                        detections,
                        weak_rescue_args,
                    );
                    expand_quads_before_decode_if_requested(
                        weak_rescue_args,
                        &mut weak_rescue_quads,
                    );
                    if let Some(start) = lattice_start {
                        frame_weak_rescue_proposal_ns = frame_weak_rescue_proposal_ns
                            .saturating_add(start.elapsed().as_nanos());
                    }
                    if !weak_rescue_quads.items.is_empty() {
                        weak_rescue_detections.items.clear();
                        let decode_start = args.total_deep_stage_timing.then(Instant::now);
                        decoder.apply_into(
                            DecodeQuadsArgs {
                                frame: src.as_frame(),
                                quads: &weak_rescue_quads,
                            },
                            &mut weak_rescue_detections,
                        )?;
                        if let Some(start) = decode_start {
                            frame_weak_rescue_decode_ns = frame_weak_rescue_decode_ns
                                .saturating_add(start.elapsed().as_nanos());
                        }
                        let mut candidate_detections = detections.clone();
                        candidate_detections
                            .items
                            .extend(weak_rescue_detections.items.iter().copied());
                        let post_start = args.total_deep_stage_timing.then(Instant::now);
                        postprocess_detections_for_rescue_trigger(
                            args,
                            raw_frame,
                            &mut candidate_detections,
                        );
                        if let Some(start) = post_start {
                            frame_weak_rescue_post_ns = frame_weak_rescue_post_ns
                                .saturating_add(start.elapsed().as_nanos());
                        }
                        if candidate_detections.items.len()
                            >= weak_rescue_args
                                .weak_rescue_component_lattice_skip_full_min_detections
                        {
                            frame_weak_rescue_quad_count = weak_rescue_quads.items.len();
                            frame_weak_rescue_detection_count = weak_rescue_detections.items.len();
                            *detections = candidate_detections;
                            component_rois.extend(weak_rescue_rois.iter().copied());
                            dedupe_rois(component_rois, args);
                            roi_quads
                                .items
                                .extend(weak_rescue_quads.items.iter().copied());
                            dedup_roi_quads_before_decode(args, roi_quads);
                            weak_rescue_hole_skip_full = true;
                        }
                    }
                    if !weak_rescue_hole_skip_full {
                        weak_rescue_quads.items.clear();
                    }
                }
                if !weak_rescue_hole_skip_full
                    && weak_rescue_args.weak_rescue_component_project_trace_rois
                    && weak_rescue_args.weak_rescue_component_project_skip_full_min_detections > 0
                    && !weak_rescue_args.tile_roi_proposal
                    && !weak_rescue_args.weak_rescue_edge_tile_proposal
                    && !weak_rescue_args.weak_rescue_missing_tile_proposal
                {
                    let project_trace_proposal_start =
                        args.total_deep_stage_timing.then(Instant::now);
                    weak_rescue_hole_rois.clear();
                    append_weak_rescue_component_project_rois(
                        &mut weak_rescue_hole_rois,
                        weak_rescue_run_length.components().items.as_slice(),
                        detections,
                        weak_rescue_args,
                    );
                    dedupe_rois(&mut weak_rescue_hole_rois, weak_rescue_args);
                    if let Some(start) = project_trace_proposal_start {
                        frame_weak_rescue_proposal_ns = frame_weak_rescue_proposal_ns
                            .saturating_add(start.elapsed().as_nanos());
                    }
                    if !weak_rescue_hole_rois.is_empty() {
                        weak_rescue_quads.items.clear();
                        let trace_start = args.total_deep_stage_timing.then(Instant::now);
                        let trace_rois = weak_rescue_hole_rois.as_slice();
                        #[cfg(feature = "rayon")]
                        if weak_rescue_args.roi_quads_parallel
                            && !roi_quad_parallel_workers.is_empty()
                            && roi_quads_parallel_supported(weak_rescue_args)
                        {
                            let worker_count = if should_process_roi_quads_parallel(
                                weak_rescue_args,
                                trace_rois,
                                !roi_quad_parallel_workers.is_empty(),
                            ) {
                                roi_quad_parallel_workers.len()
                            } else {
                                1
                            };
                            process_roi_quads_parallel_compact_runs(
                                weak_rescue_args,
                                src.as_frame(),
                                &weak_rescue_compact_high_pass_run_bands,
                                trace_rois,
                                &mut roi_quad_parallel_workers[..worker_count],
                                &mut weak_rescue_quads,
                                args.total_deep_stage_timing
                                    .then_some(&mut frame_weak_rescue_roi_deep_timing),
                            )?;
                        } else {
                            process_roi_quads_serial(
                                weak_rescue_args,
                                src.as_frame(),
                                raw_frame,
                                mask,
                                run_image,
                                high_pass_run_bands,
                                &mut weak_rescue_compact_high_pass_run_bands,
                                bitmask_image,
                                compact_run_image,
                                weak_compact_run_image,
                                &mut weak_rescue_roi_high_pass_threshold,
                                quad_finder,
                                &mut min_rect_contours,
                                &mut single_trace_contours,
                                &mut single_trace_quad_extractor,
                                &mut hull_dp_scratch,
                                &mut large_roi_tiles,
                                trace_rois,
                                roi_morph_scratch,
                                &mut weak_rescue_quads,
                                args.total_deep_stage_timing
                                    .then_some(&mut frame_weak_rescue_roi_deep_timing),
                            )?;
                        }
                        #[cfg(not(feature = "rayon"))]
                        process_roi_quads_serial(
                            weak_rescue_args,
                            src.as_frame(),
                            raw_frame,
                            mask,
                            run_image,
                            high_pass_run_bands,
                            &mut weak_rescue_compact_high_pass_run_bands,
                            bitmask_image,
                            compact_run_image,
                            weak_compact_run_image,
                            &mut weak_rescue_roi_high_pass_threshold,
                            quad_finder,
                            &mut min_rect_contours,
                            &mut single_trace_contours,
                            &mut single_trace_quad_extractor,
                            &mut hull_dp_scratch,
                            &mut large_roi_tiles,
                            trace_rois,
                            roi_morph_scratch,
                            &mut weak_rescue_quads,
                            args.total_deep_stage_timing
                                .then_some(&mut frame_weak_rescue_roi_deep_timing),
                        )?;
                        if let Some(start) = trace_start {
                            frame_weak_rescue_trace_ns = frame_weak_rescue_trace_ns
                                .saturating_add(start.elapsed().as_nanos());
                        }
                        append_run_boundary_rescue_quads_for_rois(
                            weak_rescue_args,
                            &weak_rescue_compact_high_pass_run_bands,
                            trace_rois,
                            &mut weak_rescue_quads,
                        );
                        dedup_roi_quads_before_decode(weak_rescue_args, &mut weak_rescue_quads);
                        expand_quads_before_decode_if_requested(
                            weak_rescue_args,
                            &mut weak_rescue_quads,
                        );
                        if !weak_rescue_quads.items.is_empty() {
                            weak_rescue_detections.items.clear();
                            let decode_start = args.total_deep_stage_timing.then(Instant::now);
                            decoder.apply_into(
                                DecodeQuadsArgs {
                                    frame: src.as_frame(),
                                    quads: &weak_rescue_quads,
                                },
                                &mut weak_rescue_detections,
                            )?;
                            if let Some(start) = decode_start {
                                frame_weak_rescue_decode_ns =
                                    frame_weak_rescue_decode_ns.saturating_add(
                                        start.elapsed().as_nanos(),
                                    );
                            }
                            let mut candidate_detections = detections.clone();
                            candidate_detections
                                .items
                                .extend(weak_rescue_detections.items.iter().copied());
                            let post_start = args.total_deep_stage_timing.then(Instant::now);
                            postprocess_detections_for_rescue_trigger(
                                args,
                                raw_frame,
                                &mut candidate_detections,
                            );
                            if let Some(start) = post_start {
                                frame_weak_rescue_post_ns = frame_weak_rescue_post_ns
                                    .saturating_add(start.elapsed().as_nanos());
                            }
                            if candidate_detections.items.len()
                                >= weak_rescue_args
                                    .weak_rescue_component_project_skip_full_min_detections
                            {
                                frame_weak_rescue_quad_count = weak_rescue_quads.items.len();
                                frame_weak_rescue_detection_count =
                                    weak_rescue_detections.items.len();
                                *detections = candidate_detections;
                                component_rois.extend(weak_rescue_hole_rois.iter().copied());
                                dedupe_rois(component_rois, args);
                                roi_quads
                                    .items
                                    .extend(weak_rescue_quads.items.iter().copied());
                                dedup_roi_quads_before_decode(args, roi_quads);
                                weak_rescue_hole_skip_full = true;
                            }
                        }
                    }
                    if !weak_rescue_hole_skip_full {
                        weak_rescue_quads.items.clear();
                    }
                }
                if !weak_rescue_hole_skip_full
                    && weak_rescue_args.weak_rescue_component_boundary_quads
                    && !weak_rescue_rois.is_empty()
                {
                    let boundary_start = args.total_deep_stage_timing.then(Instant::now);
                    if weak_rescue_args.weak_rescue_component_boundary_line_fit {
                        append_run_boundary_line_fit_quads_for_rois(
                            weak_rescue_args,
                            &weak_rescue_compact_high_pass_run_bands,
                            &mut weak_rescue_boundary_points,
                            weak_rescue_rois.as_slice(),
                            &mut weak_rescue_quads,
                        );
                    } else if weak_rescue_args.weak_rescue_component_boundary_extrema {
                        append_run_boundary_rescue_quads_for_rois(
                            weak_rescue_args,
                            &weak_rescue_compact_high_pass_run_bands,
                            weak_rescue_rois.as_slice(),
                            &mut weak_rescue_quads,
                        );
                    } else {
                        append_run_boundary_hull_dp_quads_for_rois(
                            weak_rescue_args,
                            &weak_rescue_compact_high_pass_run_bands,
                            &mut weak_rescue_boundary_points,
                            &mut roi_morph_scratch.hull,
                            &mut roi_morph_scratch.hull_points,
                            &mut hull_dp_scratch,
                            weak_rescue_rois.as_slice(),
                            &mut weak_rescue_quads,
                        );
                    }
                    if let Some(start) = boundary_start {
                        frame_weak_rescue_proposal_ns = frame_weak_rescue_proposal_ns
                            .saturating_add(start.elapsed().as_nanos());
                    }
                    if !weak_rescue_quads.items.is_empty() {
                        dedup_roi_quads_before_decode(weak_rescue_args, &mut weak_rescue_quads);
                        expand_quads_before_decode_if_requested(
                            weak_rescue_args,
                            &mut weak_rescue_quads,
                        );
                        weak_rescue_detections.items.clear();
                        let decode_start = args.total_deep_stage_timing.then(Instant::now);
                        decoder.apply_into(
                            DecodeQuadsArgs {
                                frame: src.as_frame(),
                                quads: &weak_rescue_quads,
                            },
                            &mut weak_rescue_detections,
                        )?;
                        if let Some(start) = decode_start {
                            frame_weak_rescue_decode_ns = frame_weak_rescue_decode_ns
                                .saturating_add(start.elapsed().as_nanos());
                        }
                        if weak_rescue_args.weak_rescue_component_boundary_merge_detections
                            || weak_rescue_args
                                .weak_rescue_component_boundary_skip_full_min_detections
                                > 0
                        {
                            let mut candidate_detections = detections.clone();
                            candidate_detections
                                .items
                                .extend(weak_rescue_detections.items.iter().copied());
                            let post_start = args.total_deep_stage_timing.then(Instant::now);
                            postprocess_detections_for_rescue_trigger(
                                args,
                                raw_frame,
                                &mut candidate_detections,
                            );
                            if let Some(start) = post_start {
                                frame_weak_rescue_post_ns = frame_weak_rescue_post_ns
                                    .saturating_add(start.elapsed().as_nanos());
                            }
                            let should_skip_full = weak_rescue_args
                                .weak_rescue_component_boundary_skip_full_min_detections
                                > 0
                                && candidate_detections.items.len()
                                    >= weak_rescue_args
                                        .weak_rescue_component_boundary_skip_full_min_detections;
                            if weak_rescue_args.weak_rescue_component_boundary_merge_detections
                                || should_skip_full
                            {
                                frame_weak_rescue_quad_count = weak_rescue_quads.items.len();
                                frame_weak_rescue_detection_count =
                                    weak_rescue_detections.items.len();
                                *detections = candidate_detections;
                                component_rois.extend(weak_rescue_rois.iter().copied());
                                dedupe_rois(component_rois, args);
                                roi_quads
                                    .items
                                    .extend(weak_rescue_quads.items.iter().copied());
                                dedup_roi_quads_before_decode(args, roi_quads);
                                weak_rescue_hole_skip_full = should_skip_full;
                            }
                        }
                    }
                    if !weak_rescue_hole_skip_full {
                        weak_rescue_quads.items.clear();
                    }
                }

                if !weak_rescue_hole_skip_full {
                    if !weak_rescue_args.weak_rescue_disable_merge {
                        merge_rois(&mut weak_rescue_rois, weak_rescue_args);
                        dedupe_rois(&mut weak_rescue_rois, weak_rescue_args);
                    }
                    expand_final_rois(&mut weak_rescue_rois, weak_rescue_args);
                    split_single_full_rescue_roi_if_requested(
                        weak_rescue_args,
                        &mut weak_rescue_rois,
                    );
                    trim_frame_like_weak_rescue_rois_from_compact_runs(
                        weak_rescue_args,
                        &weak_rescue_compact_high_pass_run_bands,
                        band_count,
                        &mut weak_rescue_rois,
                    );
                }
                if let Some(start) = proposal_start {
                    frame_weak_rescue_proposal_ns = start.elapsed().as_nanos();
                }
                frame_weak_rescue_roi_count = weak_rescue_rois.len();

                if args.weak_rescue_hole_rois && args.weak_rescue_hole_skip_full_min_detections > 0
                {
                    weak_rescue_hole_rois.clear();
                    let hole_proposal_start = args.total_deep_stage_timing.then(Instant::now);
                    append_weak_rescue_hole_rois(
                        weak_rescue_args,
                        &weak_rescue_compact_high_pass_run_bands,
                        band_count,
                        &mut weak_rescue_hole_run_length,
                        &mut weak_rescue_hole_rois,
                    )?;
                    if let Some(start) = hole_proposal_start {
                        frame_weak_rescue_proposal_ns = frame_weak_rescue_proposal_ns
                            .saturating_add(start.elapsed().as_nanos());
                    }
                    if !weak_rescue_hole_rois.is_empty() {
                        let trace_args = weak_rescue_args;
                        let trace_rois = weak_rescue_hole_rois.as_slice();
                        let trace_start = args.total_deep_stage_timing.then(Instant::now);
                        #[cfg(feature = "rayon")]
                        if trace_args.roi_quads_parallel
                            && !roi_quad_parallel_workers.is_empty()
                            && roi_quads_parallel_supported(trace_args)
                        {
                            let worker_count = if should_process_roi_quads_parallel(
                                trace_args,
                                trace_rois,
                                !roi_quad_parallel_workers.is_empty(),
                            ) {
                                roi_quad_parallel_workers.len()
                            } else {
                                1
                            };
                            process_roi_quads_parallel_compact_runs(
                                trace_args,
                                src.as_frame(),
                                &weak_rescue_compact_high_pass_run_bands,
                                trace_rois,
                                &mut roi_quad_parallel_workers[..worker_count],
                                &mut weak_rescue_quads,
                                args.total_deep_stage_timing
                                    .then_some(&mut frame_weak_rescue_roi_deep_timing),
                            )?;
                        } else {
                            process_roi_quads_serial(
                                trace_args,
                                src.as_frame(),
                                raw_frame,
                                mask,
                                run_image,
                                high_pass_run_bands,
                                &mut weak_rescue_compact_high_pass_run_bands,
                                bitmask_image,
                                compact_run_image,
                                weak_compact_run_image,
                                &mut weak_rescue_roi_high_pass_threshold,
                                quad_finder,
                                &mut min_rect_contours,
                                &mut single_trace_contours,
                                &mut single_trace_quad_extractor,
                                &mut hull_dp_scratch,
                                &mut large_roi_tiles,
                                trace_rois,
                                roi_morph_scratch,
                                &mut weak_rescue_quads,
                                args.total_deep_stage_timing
                                    .then_some(&mut frame_weak_rescue_roi_deep_timing),
                            )?;
                        }
                        #[cfg(not(feature = "rayon"))]
                        process_roi_quads_serial(
                            trace_args,
                            src.as_frame(),
                            raw_frame,
                            mask,
                            run_image,
                            high_pass_run_bands,
                            &mut weak_rescue_compact_high_pass_run_bands,
                            bitmask_image,
                            compact_run_image,
                            weak_compact_run_image,
                            &mut weak_rescue_roi_high_pass_threshold,
                            quad_finder,
                            &mut min_rect_contours,
                            &mut single_trace_contours,
                            &mut single_trace_quad_extractor,
                            &mut hull_dp_scratch,
                            &mut large_roi_tiles,
                            trace_rois,
                            roi_morph_scratch,
                            &mut weak_rescue_quads,
                            args.total_deep_stage_timing
                                .then_some(&mut frame_weak_rescue_roi_deep_timing),
                        )?;
                        if let Some(start) = trace_start {
                            frame_weak_rescue_trace_ns = frame_weak_rescue_trace_ns
                                .saturating_add(start.elapsed().as_nanos());
                        }
                        append_run_boundary_rescue_quads_for_rois(
                            weak_rescue_args,
                            &weak_rescue_compact_high_pass_run_bands,
                            trace_rois,
                            &mut weak_rescue_quads,
                        );
                        dedup_roi_quads_before_decode(weak_rescue_args, &mut weak_rescue_quads);
                        expand_quads_before_decode_if_requested(
                            weak_rescue_args,
                            &mut weak_rescue_quads,
                        );
                        if !weak_rescue_quads.items.is_empty() {
                            weak_rescue_hole_detections.items.clear();
                            let decode_start = args.total_deep_stage_timing.then(Instant::now);
                            decoder.apply_into(
                                DecodeQuadsArgs {
                                    frame: src.as_frame(),
                                    quads: &weak_rescue_quads,
                                },
                                &mut weak_rescue_hole_detections,
                            )?;
                            if let Some(start) = decode_start {
                                frame_weak_rescue_decode_ns = frame_weak_rescue_decode_ns
                                    .saturating_add(start.elapsed().as_nanos());
                            }
                            if weak_rescue_hole_detections.items.len()
                                >= args.weak_rescue_hole_skip_full_min_detections
                            {
                                frame_weak_rescue_detection_count =
                                    weak_rescue_hole_detections.items.len();
                                detections
                                    .items
                                    .extend(weak_rescue_hole_detections.items.iter().copied());
                                component_rois.extend(weak_rescue_hole_rois.iter().copied());
                                dedupe_rois(component_rois, args);
                                roi_quads
                                    .items
                                    .extend(weak_rescue_quads.items.iter().copied());
                                dedup_roi_quads_before_decode(args, roi_quads);
                                weak_rescue_hole_skip_full = true;
                            } else {
                                weak_rescue_quads.items.clear();
                            }
                        }
                    }
                }
                if !weak_rescue_hole_skip_full {
                    append_weak_rescue_hole_quads(
                        weak_rescue_args,
                        &weak_rescue_compact_high_pass_run_bands,
                        band_count,
                        &mut weak_rescue_hole_run_length,
                        &mut weak_rescue_quads,
                    )?;
                    append_weak_rescue_hole_cluster_quads(
                        weak_rescue_args,
                        &weak_rescue_compact_high_pass_run_bands,
                        band_count,
                        &mut weak_rescue_hole_run_length,
                        &mut weak_rescue_quads,
                    )?;
                    append_weak_rescue_inverse_contour_quads(
                        weak_rescue_args,
                        &weak_rescue_compact_high_pass_run_bands,
                        band_count,
                        mask,
                        &mut weak_rescue_inverse_contours,
                        &mut weak_rescue_inverse_quad_extractor,
                        weak_rescue_rois.as_slice(),
                        &mut weak_rescue_quads,
                    )?;
                }
                if args.weak_rescue_hole_skip_full_min_detections > 0
                    && !weak_rescue_quads.items.is_empty()
                {
                    dedup_roi_quads_before_decode(weak_rescue_args, &mut weak_rescue_quads);
                    expand_quads_before_decode_if_requested(
                        weak_rescue_args,
                        &mut weak_rescue_quads,
                    );
                    weak_rescue_hole_detections.items.clear();
                    let decode_start = args.total_deep_stage_timing.then(Instant::now);
                    decoder.apply_into(
                        DecodeQuadsArgs {
                            frame: src.as_frame(),
                            quads: &weak_rescue_quads,
                        },
                        &mut weak_rescue_hole_detections,
                    )?;
                    if let Some(start) = decode_start {
                        frame_weak_rescue_decode_ns =
                            frame_weak_rescue_decode_ns.saturating_add(start.elapsed().as_nanos());
                    }
                    if weak_rescue_hole_detections.items.len()
                        >= args.weak_rescue_hole_skip_full_min_detections
                    {
                        frame_weak_rescue_detection_count = weak_rescue_hole_detections.items.len();
                        detections
                            .items
                            .extend(weak_rescue_hole_detections.items.iter().copied());
                        component_rois.extend(weak_rescue_rois.iter().copied());
                        dedupe_rois(component_rois, args);
                        roi_quads
                            .items
                            .extend(weak_rescue_quads.items.iter().copied());
                        dedup_roi_quads_before_decode(args, roi_quads);
                        weak_rescue_hole_skip_full = true;
                    } else {
                        weak_rescue_quads.items.clear();
                    }
                }
                if !weak_rescue_hole_skip_full
                    && !weak_rescue_run_boundary_only_candidate(
                        args,
                        detections.items.len(),
                        component_rois,
                        weak_rescue_args,
                    )
                {
                    let trace_args = weak_rescue_args;
                    let trace_rois = weak_rescue_rois.as_slice();
                    let trace_start = args.total_deep_stage_timing.then(Instant::now);
                    #[cfg(feature = "rayon")]
                    if trace_args.roi_quads_parallel
                        && !roi_quad_parallel_workers.is_empty()
                        && roi_quads_parallel_supported(trace_args)
                    {
                        let worker_count = if should_process_roi_quads_parallel(
                            trace_args,
                            trace_rois,
                            !roi_quad_parallel_workers.is_empty(),
                        ) {
                            roi_quad_parallel_workers.len()
                        } else {
                            1
                        };
                        process_roi_quads_parallel_compact_runs(
                            trace_args,
                            src.as_frame(),
                            &weak_rescue_compact_high_pass_run_bands,
                            trace_rois,
                            &mut roi_quad_parallel_workers[..worker_count],
                            &mut weak_rescue_quads,
                            args.total_deep_stage_timing
                                .then_some(&mut frame_weak_rescue_roi_deep_timing),
                        )?;
                    } else {
                        process_roi_quads_serial(
                            trace_args,
                            src.as_frame(),
                            raw_frame,
                            mask,
                            run_image,
                            high_pass_run_bands,
                            &mut weak_rescue_compact_high_pass_run_bands,
                            bitmask_image,
                            compact_run_image,
                            weak_compact_run_image,
                            &mut weak_rescue_roi_high_pass_threshold,
                            quad_finder,
                            &mut min_rect_contours,
                            &mut single_trace_contours,
                            &mut single_trace_quad_extractor,
                            &mut hull_dp_scratch,
                            &mut large_roi_tiles,
                            trace_rois,
                            roi_morph_scratch,
                            &mut weak_rescue_quads,
                            args.total_deep_stage_timing
                                .then_some(&mut frame_weak_rescue_roi_deep_timing),
                        )?;
                    }
                    #[cfg(not(feature = "rayon"))]
                    process_roi_quads_serial(
                        trace_args,
                        src.as_frame(),
                        raw_frame,
                        mask,
                        run_image,
                        high_pass_run_bands,
                        &mut weak_rescue_compact_high_pass_run_bands,
                        bitmask_image,
                        compact_run_image,
                        weak_compact_run_image,
                        &mut weak_rescue_roi_high_pass_threshold,
                        quad_finder,
                        &mut min_rect_contours,
                        &mut single_trace_contours,
                        &mut single_trace_quad_extractor,
                        &mut hull_dp_scratch,
                        &mut large_roi_tiles,
                        trace_rois,
                        roi_morph_scratch,
                        &mut weak_rescue_quads,
                        args.total_deep_stage_timing
                            .then_some(&mut frame_weak_rescue_roi_deep_timing),
                    )?;
                    if let Some(start) = trace_start {
                        frame_weak_rescue_trace_ns = start.elapsed().as_nanos();
                    }
                }
                if !weak_rescue_hole_skip_full {
                    append_run_boundary_rescue_quads_for_rois(
                        weak_rescue_args,
                        &weak_rescue_compact_high_pass_run_bands,
                        weak_rescue_rois.as_slice(),
                        &mut weak_rescue_quads,
                    );
                    if !weak_rescue_args.tile_roi_proposal
                        && !weak_rescue_args.weak_rescue_edge_tile_proposal
                        && !weak_rescue_args.weak_rescue_missing_tile_proposal
                    {
                        let component_candidate_start =
                            args.total_deep_stage_timing.then(Instant::now);
                        append_weak_rescue_component_candidate_quads(
                            &mut weak_rescue_quads,
                            weak_rescue_run_length.components().items.as_slice(),
                            detections,
                            weak_rescue_args,
                        );
                        if let Some(start) = component_candidate_start {
                            frame_weak_rescue_proposal_ns = frame_weak_rescue_proposal_ns
                                .saturating_add(start.elapsed().as_nanos());
                        }
                    }
                    dedup_roi_quads_before_decode(weak_rescue_args, &mut weak_rescue_quads);
                    expand_quads_before_decode_if_requested(
                        weak_rescue_args,
                        &mut weak_rescue_quads,
                    );
                    predecode_refine_quads_if_requested(
                        weak_rescue_args,
                        raw_frame,
                        &mut weak_rescue_quads,
                    );
                }
                frame_weak_rescue_quad_count = weak_rescue_quads.items.len();
                if !weak_rescue_hole_skip_full && !weak_rescue_quads.items.is_empty() {
                    weak_rescue_detections.items.clear();
                    let decode_start = args.total_deep_stage_timing.then(Instant::now);
                    decoder.apply_into(
                        DecodeQuadsArgs {
                            frame: src.as_frame(),
                            quads: &weak_rescue_quads,
                        },
                        &mut weak_rescue_detections,
                    )?;
                    if let Some(start) = decode_start {
                        frame_weak_rescue_decode_ns =
                            frame_weak_rescue_decode_ns.saturating_add(start.elapsed().as_nanos());
                    }
                    if weak_rescue_args.weak_rescue_detection_lattice_quads {
                        for _ in 0..weak_rescue_args
                            .weak_rescue_detection_lattice_iterations
                            .clamp(1, 3)
                        {
                            weak_rescue_lattice_quads.items.clear();
                            let lattice_added = append_weak_rescue_detection_lattice_quads(
                                &mut weak_rescue_lattice_quads,
                                &weak_rescue_detections,
                                weak_rescue_args,
                            );
                            if lattice_added == 0 {
                                break;
                            }
                            weak_rescue_lattice_detections.items.clear();
                            let lattice_decode_start =
                                args.total_deep_stage_timing.then(Instant::now);
                            decoder.apply_into(
                                DecodeQuadsArgs {
                                    frame: src.as_frame(),
                                    quads: &weak_rescue_lattice_quads,
                                },
                                &mut weak_rescue_lattice_detections,
                            )?;
                            if let Some(start) = lattice_decode_start {
                                frame_weak_rescue_decode_ns = frame_weak_rescue_decode_ns
                                    .saturating_add(start.elapsed().as_nanos());
                            }
                            if weak_rescue_lattice_detections.items.is_empty() {
                                break;
                            }
                            let before_lattice_merge = weak_rescue_detections.items.len();
                            weak_rescue_detections
                                .items
                                .extend(weak_rescue_lattice_detections.items.iter().copied());
                            postprocess_detections_for_rescue_trigger(
                                weak_rescue_args,
                                raw_frame,
                                &mut weak_rescue_detections,
                            );
                            weak_rescue_quads
                                .items
                                .extend(weak_rescue_lattice_quads.items.iter().copied());
                            dedup_roi_quads_before_decode(
                                weak_rescue_args,
                                &mut weak_rescue_quads,
                            );
                            if weak_rescue_detections.items.len() <= before_lattice_merge {
                                break;
                            }
                        }
                    }
                    frame_weak_rescue_detection_count = weak_rescue_detections.items.len();
                    detections
                        .items
                        .extend(weak_rescue_detections.items.iter().copied());
                    if weak_rescue_args.tile_roi_proposal {
                        let post_start = args.total_deep_stage_timing.then(Instant::now);
                        postprocess_detections_for_rescue_trigger(
                            weak_rescue_args,
                            raw_frame,
                            detections,
                        );
                        if let Some(start) = post_start {
                            frame_weak_rescue_post_ns = frame_weak_rescue_post_ns
                                .saturating_add(start.elapsed().as_nanos());
                        }
                    }
                    component_rois.extend(weak_rescue_rois.iter().copied());
                    dedupe_rois(component_rois, args);
                    roi_quads
                        .items
                        .extend(weak_rescue_quads.items.iter().copied());
                    dedup_roi_quads_before_decode(args, roi_quads);
                }
                if std::env::var_os("EIDOS_WEAK_RESCUE_DEBUG").is_some() {
                    eprintln!(
                        "weak_rescue_result components={} rois={} quads={} detections={}",
                        weak_rescue_run_length.components().items.len(),
                        weak_rescue_rois.len(),
                        weak_rescue_quads.items.len(),
                        weak_rescue_detections.items.len()
                    );
                    eprintln!(
                        "weak_rescue_ids={}",
                        detection_ids_csv(&weak_rescue_detections)
                    );
                    eprintln!("weak_rescue_final_ids={}", detection_ids_csv(detections));
                    eprintln!("weak_rescue_rois={}", rois_csv_boxes(&weak_rescue_rois));
                    eprintln!(
                        "weak_rescue_quads={}",
                        quads_corners_csv(&weak_rescue_quads)
                    );
                }
            }
        }
        if args.total_deep_stage_timing {
            weak_rescue_ns.push(if frame_weak_rescue_triggered == 0 {
                0
            } else {
                weak_rescue_start.elapsed().as_nanos()
            });
            weak_rescue_roi_only_ns.push(frame_weak_rescue_roi_only_ns);
            weak_rescue_mask_ns.push(frame_weak_rescue_mask_ns);
            weak_rescue_proposal_ns.push(frame_weak_rescue_proposal_ns);
            weak_rescue_trace_ns.push(frame_weak_rescue_trace_ns);
            weak_rescue_decode_ns.push(frame_weak_rescue_decode_ns);
            weak_rescue_post_ns.push(frame_weak_rescue_post_ns);
            weak_rescue_triggered.push(frame_weak_rescue_triggered);
            weak_rescue_kinds.push(frame_weak_rescue_kind);
            weak_rescue_sparse.push(frame_weak_rescue_sparse);
            weak_rescue_added_detections.push(
                detections
                    .items
                    .len()
                    .saturating_sub(weak_rescue_detection_count_before),
            );
            weak_rescue_roi_counts.push(frame_weak_rescue_roi_count);
            weak_rescue_quad_counts.push(frame_weak_rescue_quad_count);
            weak_rescue_detection_counts.push(frame_weak_rescue_detection_count);
            weak_rescue_roi_only_quad_counts.push(frame_weak_rescue_roi_only_quad_count);
            weak_rescue_roi_only_detection_counts.push(frame_weak_rescue_roi_only_detection_count);
            weak_rescue_trace_roi_counts.push(frame_weak_rescue_roi_deep_timing.trace_roi_count);
            weak_rescue_trace_roi_area.push(frame_weak_rescue_roi_deep_timing.trace_roi_area);
            weak_rescue_max_trace_roi_area
                .push(frame_weak_rescue_roi_deep_timing.max_trace_roi_area);
        }
        postprocess_detections(args, raw_frame, detections);
        if args.bright_roi
            && args.bright_roi_deferred
            && bright_roi_deferred_should_trigger(
                args,
                detections.items.len(),
                roi_components
                    .items
                    .iter()
                    .copied()
                    .filter(|component| {
                        component_passes_after_component_prefilter(*component, args)
                    })
                    .count(),
            )
        {
            if let Some(threshold) = args.bright_roi_fixed_threshold {
                emit_fixed_bright_runs(
                    raw_frame,
                    args.width,
                    args.height,
                    threshold,
                    bright_run_image,
                    bright_run_scratch,
                )?;
            } else {
                apply_high_pass_runs_row_bands_with_polarity(
                    &args,
                    src.as_frame(),
                    bright_run_image,
                    bright_high_pass_run_bands,
                    ThresholdPolarity::Binary,
                )?;
            }
            bright_run_length.apply_run_image_without_label_image_with_component_filter(
                bright_run_image,
                bright_component_filter_config(args),
            )?;
            let normal_roi_count = bright_guard_rois.len();
            let mut bright_rois = bright_guard_rois.clone();
            append_bright_component_rois(
                &mut bright_rois,
                bright_run_length.components().items.as_slice(),
                args,
            );
            let mut added_bright_rois = bright_rois[normal_roi_count..].to_vec();
            expand_final_rois(&mut added_bright_rois, args);
            for roi in added_bright_rois {
                let before_quads = roi_quads.items.len();
                prepare_roi_quad_mask(
                    args,
                    src.as_frame(),
                    raw_frame,
                    mask,
                    roi,
                    Some(run_image),
                    if args.run_bands_direct && args.mask_row_bands > 1 {
                        Some((
                            high_pass_run_bands,
                            args.mask_row_bands
                                .max(1)
                                .min(args.height)
                                .min(high_pass_run_bands.len()),
                        ))
                    } else {
                        None
                    },
                    if args.binary_path == BinaryPath::CompactRuns
                        && args.run_bands_direct
                        && args.mask_row_bands > 1
                    {
                        Some((
                            compact_high_pass_run_bands,
                            args.mask_row_bands
                                .max(1)
                                .min(args.height)
                                .min(compact_high_pass_run_bands.len()),
                        ))
                    } else {
                        None
                    },
                    Some(bitmask_image),
                    Some(
                        if args.effective_roi_mask_mode() == RoiMaskMode::FullWeakRuns {
                            weak_compact_run_image
                        } else {
                            compact_run_image
                        },
                    ),
                    roi_high_pass_threshold,
                )?;
                apply_roi_fill_if_requested(args, mask, roi, roi_morph_scratch)?;
                quad_finder
                    .apply_roi_quads_into(CandidateQuadFinderRoiArgs { mask, roi }, roi_quads)?;
                if matches!(
                    args.quad_proposal_mode,
                    QuadProposalMode::DouglasPeuckerPlusHull
                ) && should_apply_plus_hull_after_dp(
                    args,
                    roi,
                    roi_quads.items.len().saturating_sub(before_quads),
                ) {
                    apply_roi_hull_dp_quads_into(
                        args,
                        &mut min_rect_contours,
                        &mut hull_dp_scratch,
                        roi_morph_scratch,
                        mask,
                        roi,
                        roi_quads,
                    )?;
                } else if roi_quads.items.len() == before_quads
                    && matches!(
                        args.quad_proposal_mode,
                        QuadProposalMode::DouglasPeuckerFallbackHull
                            | QuadProposalMode::DouglasPeuckerFallbackCloseHull
                    )
                {
                    apply_roi_hull_dp_quads_into(
                        args,
                        &mut min_rect_contours,
                        &mut hull_dp_scratch,
                        roi_morph_scratch,
                        mask,
                        roi,
                        roi_quads,
                    )?;
                }
            }
            dedup_roi_quads_before_decode(args, roi_quads);
            expand_quads_before_decode_if_requested(args, roi_quads);
            decoder.apply_into(
                DecodeQuadsArgs {
                    frame: src.as_frame(),
                    quads: roi_quads,
                },
                detections,
            )?;
            postprocess_detections(args, raw_frame, detections);
        }
        if let Some(start) = stage_start {
            decode_ns.push(start.elapsed().as_nanos());
        }
        let total = total_start.elapsed();
        let detection_count = detections.items.len();
        if let Some(writer) = &mut csv {
            writeln!(
                writer,
                "{},{},{}",
                totals_ns.len(),
                total.as_micros(),
                detection_count
            )?;
        }
        if let Some(writer) = &mut detections_csv {
            writeln!(
                writer,
                "{},{},{},{},{},{}",
                totals_ns.len(),
                detection_count,
                detection_ids_csv(detections),
                detection_rotations_csv(detections),
                detection_hamming_csv(detections),
                detection_corners_csv(detections)
            )?;
        }
        totals_ns.push(total.as_nanos());
        detection_counts.push(detection_count);

        if args.max_frames.is_some_and(|max| totals_ns.len() >= max) {
            break;
        }
    }

    let report = render_total_only_report(
        &raw_gray,
        args,
        &totals_ns,
        &detection_counts,
        &mask_ns,
        &ccl_roi_ns,
        &quad_ns,
        &decode_ns,
        &mask_band_ns,
        &ccl_scan_ns,
        &ccl_finalize_ns,
        &ccl_run_counts,
        &ccl_component_counts,
        &ccl_kept_counts,
        &roi_materialize_ns,
        &roi_trace_ns,
        &roi_counts,
        &roi_quad_counts,
        &roi_trace_roi_counts,
        &roi_trace_roi_area,
        &roi_max_trace_roi_area,
        &roi_max_single_ns,
        &roi_max_single_area,
        &roi_max_single_quads,
        &weak_rescue_ns,
        &weak_rescue_roi_only_ns,
        &weak_rescue_mask_ns,
        &weak_rescue_proposal_ns,
        &weak_rescue_trace_ns,
        &weak_rescue_decode_ns,
        &weak_rescue_post_ns,
        &weak_rescue_triggered,
        &weak_rescue_kinds,
        &weak_rescue_sparse,
        &weak_rescue_added_detections,
        &weak_rescue_roi_counts,
        &weak_rescue_quad_counts,
        &weak_rescue_detection_counts,
        &weak_rescue_roi_only_quad_counts,
        &weak_rescue_roi_only_detection_counts,
        &weak_rescue_trace_roi_counts,
        &weak_rescue_trace_roi_area,
        &weak_rescue_max_trace_roi_area,
        &mask_column_init_ns,
        &mask_column_update_ns,
        &mask_threshold_rows_ns,
        &mask_rows_processed,
    );
    if let Some(out) = out {
        if let Some(parent) = out.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(out, report)?;
    } else {
        print!("{report}");
    }
    Ok(())
}

fn render_total_only_report(
    raw_gray: &PathBuf,
    args: Args,
    totals_ns: &[u128],
    detection_counts: &[usize],
    mask_ns: &[u128],
    ccl_roi_ns: &[u128],
    quad_ns: &[u128],
    decode_ns: &[u128],
    mask_band_ns: &[Vec<u128>],
    ccl_scan_ns: &[u128],
    ccl_finalize_ns: &[u128],
    ccl_run_counts: &[usize],
    ccl_component_counts: &[usize],
    ccl_kept_counts: &[usize],
    roi_materialize_ns: &[u128],
    roi_trace_ns: &[u128],
    roi_counts: &[usize],
    roi_quad_counts: &[usize],
    roi_trace_roi_counts: &[usize],
    roi_trace_roi_area: &[usize],
    roi_max_trace_roi_area: &[usize],
    roi_max_single_ns: &[u128],
    roi_max_single_area: &[usize],
    roi_max_single_quads: &[usize],
    weak_rescue_ns: &[u128],
    weak_rescue_roi_only_ns: &[u128],
    weak_rescue_mask_ns: &[u128],
    weak_rescue_proposal_ns: &[u128],
    weak_rescue_trace_ns: &[u128],
    weak_rescue_decode_ns: &[u128],
    weak_rescue_post_ns: &[u128],
    weak_rescue_triggered: &[usize],
    weak_rescue_kinds: &[usize],
    weak_rescue_sparse: &[usize],
    weak_rescue_added_detections: &[usize],
    weak_rescue_roi_counts: &[usize],
    weak_rescue_quad_counts: &[usize],
    weak_rescue_detection_counts: &[usize],
    weak_rescue_roi_only_quad_counts: &[usize],
    weak_rescue_roi_only_detection_counts: &[usize],
    weak_rescue_trace_roi_counts: &[usize],
    weak_rescue_trace_roi_area: &[usize],
    weak_rescue_max_trace_roi_area: &[usize],
    mask_column_init_ns: &[u128],
    mask_column_update_ns: &[u128],
    mask_threshold_rows_ns: &[u128],
    mask_rows_processed: &[usize],
) -> String {
    let summary = DurationSummary::from_ns(totals_ns);
    let detections = detection_counts.iter().sum::<usize>();
    let detection_frames = detection_counts.iter().filter(|count| **count > 0).count();
    let max_per_frame = detection_counts.iter().copied().max().unwrap_or(0);
    let over_2_5 = totals_ns.iter().filter(|ns| **ns > 2_500_000).count();
    let over_3_0 = totals_ns.iter().filter(|ns| **ns > 3_000_000).count();
    let over_3_5 = totals_ns.iter().filter(|ns| **ns > 3_500_000).count();
    let over_4_0 = totals_ns.iter().filter(|ns| **ns > 4_000_000).count();
    let mut report = format!(
        "# ArUco Component Prefilter Total-Only Metrics\n\n\
         - source: `{}`\n\
         - size: {}x{}\n\
         - frames: {}\n\
         - mode: total-only{}\n\n\
         | Metric | Avg | P50 | P95 | P99 | Max |\n\
         | --- | ---: | ---: | ---: | ---: | ---: |\n\
         | detector_total | {} | {} | {} | {} | {} |\n\n\
         | Count | Value |\n\
         | --- | ---: |\n\
         | detections | {} |\n\
         | detection_frames | {} |\n\
         | max_detections_per_frame | {} |\n\
         | frames_over_2.5ms | {} |\n\
         | frames_over_3.0ms | {} |\n\
         | frames_over_3.5ms | {} |\n\
         | frames_over_4.0ms | {} |\n",
        raw_gray.display(),
        args.width,
        args.height,
        totals_ns.len(),
        if args.total_stage_timing {
            " with lightweight stage timing"
        } else {
            "; no stage timing, no per-stage stats, no frame attribution"
        },
        format_ns(summary.avg),
        format_ns(summary.p50),
        format_ns(summary.p95),
        format_ns(summary.p99),
        format_ns(summary.max),
        detections,
        detection_frames,
        max_per_frame,
        over_2_5,
        over_3_0,
        over_3_5,
        over_4_0
    );
    if args.total_stage_timing {
        report
            .push_str("\n| Stage | Avg | P50 | P95 | P99 | Max |\n| --- | ---: | ---: | ---: | ---: | ---: |\n");
        for (name, values) in [
            ("mask_prep", mask_ns),
            ("ccl_roi_select", ccl_roi_ns),
            ("roi_quads", quad_ns),
            ("decode_post", decode_ns),
        ] {
            let summary = DurationSummary::from_ns(values);
            report.push_str(&format!(
                "| {} | {} | {} | {} | {} | {} |\n",
                name,
                format_ns(summary.avg),
                format_ns(summary.p50),
                format_ns(summary.p95),
                format_ns(summary.p99),
                format_ns(summary.max)
            ));
        }
    }
    if args.total_deep_stage_timing {
        report.push_str(
            "\n## Deep Timing\n\n\
             These are diagnostic timings on the same full-video path. Mask band timings are per-band worker elapsed time, so they explain thread balance but do not add up to the wall-clock mask stage.\n\n\
             | Detail | Avg | P50 | P95 | P99 | Max |\n\
             | --- | ---: | ---: | ---: | ---: | ---: |\n",
        );
        for (index, values) in mask_band_ns.iter().enumerate() {
            if values.iter().any(|value| *value != 0) {
                append_duration_summary_row(&mut report, &format!("mask_band_{index}"), values);
            }
        }
        if mask_column_init_ns.iter().any(|value| *value != 0)
            || mask_column_update_ns.iter().any(|value| *value != 0)
            || mask_threshold_rows_ns.iter().any(|value| *value != 0)
        {
            append_duration_summary_row(&mut report, "mask_column_init", mask_column_init_ns);
            append_duration_summary_row(&mut report, "mask_column_update", mask_column_update_ns);
            append_duration_summary_row(&mut report, "mask_threshold_rows", mask_threshold_rows_ns);
        }
        append_duration_summary_row(&mut report, "ccl_scan", ccl_scan_ns);
        append_duration_summary_row(&mut report, "ccl_finalize", ccl_finalize_ns);
        append_duration_summary_row(&mut report, "roi_materialize", roi_materialize_ns);
        append_duration_summary_row(&mut report, "roi_trace", roi_trace_ns);
        append_duration_summary_row(&mut report, "roi_max_single", roi_max_single_ns);
        append_duration_summary_row(&mut report, "weak_rescue", weak_rescue_ns);
        append_duration_summary_row(&mut report, "weak_rescue_roi_only", weak_rescue_roi_only_ns);
        append_duration_summary_row(&mut report, "weak_rescue_mask", weak_rescue_mask_ns);
        append_duration_summary_row(&mut report, "weak_rescue_proposal", weak_rescue_proposal_ns);
        append_duration_summary_row(&mut report, "weak_rescue_trace", weak_rescue_trace_ns);
        append_duration_summary_row(&mut report, "weak_rescue_decode", weak_rescue_decode_ns);
        append_duration_summary_row(&mut report, "weak_rescue_post", weak_rescue_post_ns);
        append_weak_rescue_kind_summary(
            &mut report,
            weak_rescue_kinds,
            weak_rescue_ns,
            weak_rescue_trace_ns,
            weak_rescue_added_detections,
            weak_rescue_roi_counts,
        );

        report.push_str(
            "\n| Work Count | Avg | P50 | P95 | P99 | Max |\n\
             | --- | ---: | ---: | ---: | ---: | ---: |\n",
        );
        append_count_summary_row(&mut report, "ccl_runs", ccl_run_counts);
        append_count_summary_row(&mut report, "ccl_components", ccl_component_counts);
        append_count_summary_row(&mut report, "ccl_kept_components", ccl_kept_counts);
        append_count_summary_row(&mut report, "roi_count", roi_counts);
        append_count_summary_row(&mut report, "roi_quads", roi_quad_counts);
        append_count_summary_row(&mut report, "roi_trace_rois", roi_trace_roi_counts);
        append_count_summary_row(&mut report, "roi_trace_area", roi_trace_roi_area);
        append_count_summary_row(
            &mut report,
            "roi_max_trace_roi_area",
            roi_max_trace_roi_area,
        );
        append_count_summary_row(&mut report, "roi_max_single_area", roi_max_single_area);
        append_count_summary_row(&mut report, "roi_max_single_quads", roi_max_single_quads);
        append_count_summary_row(&mut report, "weak_rescue_triggered", weak_rescue_triggered);
        append_count_summary_row(&mut report, "weak_rescue_sparse", weak_rescue_sparse);
        append_count_summary_row(
            &mut report,
            "weak_rescue_added_detections",
            weak_rescue_added_detections,
        );
        append_count_summary_row(&mut report, "weak_rescue_rois", weak_rescue_roi_counts);
        append_count_summary_row(&mut report, "weak_rescue_quads", weak_rescue_quad_counts);
        append_count_summary_row(
            &mut report,
            "weak_rescue_detections",
            weak_rescue_detection_counts,
        );
        append_count_summary_row(
            &mut report,
            "weak_rescue_roi_only_quads",
            weak_rescue_roi_only_quad_counts,
        );
        append_count_summary_row(
            &mut report,
            "weak_rescue_roi_only_detections",
            weak_rescue_roi_only_detection_counts,
        );
        append_count_summary_row(
            &mut report,
            "weak_rescue_trace_rois",
            weak_rescue_trace_roi_counts,
        );
        append_count_summary_row(
            &mut report,
            "weak_rescue_trace_area",
            weak_rescue_trace_roi_area,
        );
        append_count_summary_row(
            &mut report,
            "weak_rescue_max_trace_roi_area",
            weak_rescue_max_trace_roi_area,
        );
        if mask_rows_processed.iter().any(|value| *value != 0) {
            append_count_summary_row(&mut report, "mask_rows_processed", mask_rows_processed);
        }

        append_total_deep_top_frames(
            &mut report,
            "Worst Total Frames",
            totals_ns,
            totals_ns,
            mask_ns,
            ccl_roi_ns,
            quad_ns,
            decode_ns,
            ccl_scan_ns,
            ccl_finalize_ns,
            roi_materialize_ns,
            roi_trace_ns,
            weak_rescue_ns,
            weak_rescue_kinds,
            ccl_run_counts,
            ccl_component_counts,
            roi_counts,
        );
        append_total_deep_top_frames(
            &mut report,
            "Worst Mask Frames",
            mask_ns,
            totals_ns,
            mask_ns,
            ccl_roi_ns,
            quad_ns,
            decode_ns,
            ccl_scan_ns,
            ccl_finalize_ns,
            roi_materialize_ns,
            roi_trace_ns,
            weak_rescue_ns,
            weak_rescue_kinds,
            ccl_run_counts,
            ccl_component_counts,
            roi_counts,
        );
        append_total_deep_top_frames(
            &mut report,
            "Worst ROI Frames",
            quad_ns,
            totals_ns,
            mask_ns,
            ccl_roi_ns,
            quad_ns,
            decode_ns,
            ccl_scan_ns,
            ccl_finalize_ns,
            roi_materialize_ns,
            roi_trace_ns,
            weak_rescue_ns,
            weak_rescue_kinds,
            ccl_run_counts,
            ccl_component_counts,
            roi_counts,
        );
    }
    report
}

fn append_duration_summary_row(report: &mut String, name: &str, values: &[u128]) {
    let summary = DurationSummary::from_ns(values);
    report.push_str(&format!(
        "| {} | {} | {} | {} | {} | {} |\n",
        name,
        format_ns(summary.avg),
        format_ns(summary.p50),
        format_ns(summary.p95),
        format_ns(summary.p99),
        format_ns(summary.max)
    ));
}

fn append_count_summary_row(report: &mut String, name: &str, values: &[usize]) {
    let summary = CountSummary::from_values(values);
    report.push_str(&format!(
        "| {} | {:.2} | {} | {} | {} | {} |\n",
        name, summary.avg, summary.p50, summary.p95, summary.p99, summary.max
    ));
}

fn append_weak_rescue_kind_summary(
    report: &mut String,
    weak_rescue_kinds: &[usize],
    weak_rescue_ns: &[u128],
    weak_rescue_trace_ns: &[u128],
    weak_rescue_added_detections: &[usize],
    weak_rescue_roi_counts: &[usize],
) {
    if weak_rescue_kinds.iter().all(|kind| *kind == 0) {
        return;
    }
    report.push_str(
        "\n## Weak Rescue By Trigger\n\n\
         | Trigger | Frames | Total Avg | Total P50 | Total P95 | Total Max | Trace Avg | Trace Max | Added Avg | ROI Avg |\n\
         | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |\n",
    );
    for kind in WeakRescueKind::ALL {
        let kind_index = kind.index();
        let mut totals = Vec::new();
        let mut traces = Vec::new();
        let mut added = Vec::new();
        let mut rois = Vec::new();
        for (frame, frame_kind) in weak_rescue_kinds.iter().copied().enumerate() {
            if frame_kind == kind_index {
                totals.push(weak_rescue_ns.get(frame).copied().unwrap_or(0));
                traces.push(weak_rescue_trace_ns.get(frame).copied().unwrap_or(0));
                added.push(
                    weak_rescue_added_detections
                        .get(frame)
                        .copied()
                        .unwrap_or(0),
                );
                rois.push(weak_rescue_roi_counts.get(frame).copied().unwrap_or(0));
            }
        }
        if totals.is_empty() {
            continue;
        }
        let total_summary = DurationSummary::from_ns(&totals);
        let trace_summary = DurationSummary::from_ns(&traces);
        let added_summary = CountSummary::from_values(&added);
        let roi_summary = CountSummary::from_values(&rois);
        report.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} | {:.2} | {:.2} |\n",
            kind.name(),
            totals.len(),
            format_ns(total_summary.avg),
            format_ns(total_summary.p50),
            format_ns(total_summary.p95),
            format_ns(total_summary.max),
            format_ns(trace_summary.avg),
            format_ns(trace_summary.max),
            added_summary.avg,
            roi_summary.avg,
        ));
    }
}

#[derive(Default)]
struct CountSummary {
    avg: f64,
    p50: usize,
    p95: usize,
    p99: usize,
    max: usize,
}

impl CountSummary {
    fn from_values(values: &[usize]) -> Self {
        if values.is_empty() {
            return Self::default();
        }
        let mut sorted = values.to_vec();
        sorted.sort_unstable();
        let total = sorted.iter().sum::<usize>();
        Self {
            avg: total as f64 / sorted.len() as f64,
            p50: percentile_usize(&sorted, 50),
            p95: percentile_usize(&sorted, 95),
            p99: percentile_usize(&sorted, 99),
            max: *sorted.last().unwrap_or(&0),
        }
    }
}

fn percentile_usize(sorted: &[usize], pct: usize) -> usize {
    if sorted.is_empty() {
        return 0;
    }
    let index = ((sorted.len() - 1) * pct).div_ceil(100);
    sorted[index.min(sorted.len() - 1)]
}

#[allow(clippy::too_many_arguments)]
fn append_total_deep_top_frames(
    report: &mut String,
    title: &str,
    sort_values: &[u128],
    totals_ns: &[u128],
    mask_ns: &[u128],
    ccl_roi_ns: &[u128],
    quad_ns: &[u128],
    decode_ns: &[u128],
    ccl_scan_ns: &[u128],
    ccl_finalize_ns: &[u128],
    roi_materialize_ns: &[u128],
    roi_trace_ns: &[u128],
    weak_rescue_ns: &[u128],
    weak_rescue_kinds: &[usize],
    ccl_run_counts: &[usize],
    ccl_component_counts: &[usize],
    roi_counts: &[usize],
) {
    let mut indices = (0..sort_values.len()).collect::<Vec<_>>();
    indices.sort_unstable_by_key(|index| std::cmp::Reverse(sort_values[*index]));
    indices.truncate(8);
    report.push_str(&format!(
        "\n### {title}\n\n\
         | Frame | Total | Mask | CCL+ROI Select | CCL Scan | CCL Finalize | ROI Quads | ROI Materialize | ROI Trace | Decode | Weak Rescue | Rescue Trigger | CCL Runs | CCL Components | ROIs |\n\
         | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- | ---: | ---: | ---: |\n",
    ));
    for index in indices {
        let trigger = weak_rescue_kinds
            .get(index)
            .copied()
            .and_then(|kind_index| {
                kind_index
                    .checked_sub(1)
                    .and_then(|kind_index| WeakRescueKind::ALL.get(kind_index).copied())
            })
            .map(WeakRescueKind::name)
            .unwrap_or("none");
        report.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
            index,
            format_ns(totals_ns.get(index).copied().unwrap_or(0)),
            format_ns(mask_ns.get(index).copied().unwrap_or(0)),
            format_ns(ccl_roi_ns.get(index).copied().unwrap_or(0)),
            format_ns(ccl_scan_ns.get(index).copied().unwrap_or(0)),
            format_ns(ccl_finalize_ns.get(index).copied().unwrap_or(0)),
            format_ns(quad_ns.get(index).copied().unwrap_or(0)),
            format_ns(roi_materialize_ns.get(index).copied().unwrap_or(0)),
            format_ns(roi_trace_ns.get(index).copied().unwrap_or(0)),
            format_ns(decode_ns.get(index).copied().unwrap_or(0)),
            format_ns(weak_rescue_ns.get(index).copied().unwrap_or(0)),
            trigger,
            ccl_run_counts.get(index).copied().unwrap_or(0),
            ccl_component_counts.get(index).copied().unwrap_or(0),
            roi_counts.get(index).copied().unwrap_or(0),
        ));
    }
}

#[derive(Clone, Copy, Default)]
struct FilterStats {
    kept: usize,
    rejected_width: usize,
    rejected_height: usize,
    rejected_area_low: usize,
    rejected_area_high: usize,
    rejected_extent_low: usize,
    rejected_extent_high: usize,
    rejected_aspect: usize,
}

fn filtered_component_stats(kept: usize, total: usize) -> FilterStats {
    FilterStats {
        kept,
        rejected_width: total.saturating_sub(kept),
        ..FilterStats::default()
    }
}

fn component_filter_config(args: Args) -> ComponentFilterConfig {
    if args.disable_component_prefilter {
        return ComponentFilterConfig::default();
    }
    let min_extent_percent = args
        .rescue_min_extent_percent
        .map(|rescue| rescue.min(args.min_extent_percent))
        .unwrap_or(args.min_extent_percent);
    ComponentFilterConfig {
        min_area: Some(args.min_area),
        max_area: Some(args.max_area),
        min_width: Some(args.min_width),
        max_width: args.max_width,
        min_height: Some(args.min_height),
        max_height: args.max_height,
        min_extent_percent: Some(min_extent_percent),
        max_extent_percent: Some(args.max_extent_percent),
        min_aspect_x100: Some(args.min_aspect_x100),
        max_aspect_x100: Some(args.max_aspect_x100),
    }
}

fn bright_component_filter_config(args: Args) -> ComponentFilterConfig {
    ComponentFilterConfig {
        min_area: Some(args.bright_roi_min_area),
        max_area: Some(args.bright_roi_max_area),
        min_width: Some(args.bright_roi_min_side),
        max_width: None,
        min_height: Some(args.bright_roi_min_side),
        max_height: None,
        min_extent_percent: Some(args.bright_roi_min_extent_percent),
        max_extent_percent: Some(args.bright_roi_max_extent_percent),
        min_aspect_x100: Some(100),
        max_aspect_x100: Some(args.bright_roi_max_aspect_x100),
    }
}

fn weak_rescue_hole_component_filter_config(args: Args) -> ComponentFilterConfig {
    ComponentFilterConfig {
        min_area: Some(args.weak_rescue_hole_min_area),
        max_area: Some(args.weak_rescue_hole_max_area),
        min_width: Some(args.weak_rescue_hole_min_side),
        max_width: None,
        min_height: Some(args.weak_rescue_hole_min_side),
        max_height: None,
        min_extent_percent: Some(args.weak_rescue_hole_min_extent_percent),
        max_extent_percent: Some(args.weak_rescue_hole_max_extent_percent),
        min_aspect_x100: Some(0),
        max_aspect_x100: Some(args.weak_rescue_hole_max_aspect_x100),
    }
}

fn component_passes(component: eidos_mask::Component, args: Args) -> bool {
    component_reject_reason(component, args).is_none()
}

fn component_passes_after_component_prefilter(
    component: eidos_mask::Component,
    args: Args,
) -> bool {
    if args.disable_component_prefilter {
        return true;
    }
    let Some(rescue_min_extent) = args.rescue_min_extent_percent else {
        return true;
    };
    if rescue_min_extent >= args.min_extent_percent {
        return true;
    }

    let width = component.width();
    let height = component.height();
    let bbox_area = width.saturating_mul(height).max(1);
    let scaled_area = u64::from(component.area) * 100;
    let bbox_area = u64::from(bbox_area);
    if scaled_area >= u64::from(args.min_extent_percent) * bbox_area {
        return true;
    }
    component_passes_rescue_scaled(component, args, scaled_area, bbox_area)
}

fn component_passes_for_roi_proposal(component: eidos_mask::Component, args: Args) -> bool {
    if !component_passes_after_component_prefilter(component, args) {
        return false;
    }
    if args.component_bbox_fallback_rescue_only && component_is_rescue_only(component, args) {
        return false;
    }
    true
}

fn component_passes_for_weak_rescue_roi_proposal(
    component: eidos_mask::Component,
    args: Args,
) -> bool {
    if !component_passes_for_roi_proposal(component, args) {
        return false;
    }
    let max_percent = args.weak_rescue_max_component_roi_area_percent;
    if max_percent == 0 {
        return true;
    }
    let bbox_area = u128::from(component.width()).saturating_mul(u128::from(component.height()));
    let frame_area = (args.width as u128).saturating_mul(args.height as u128);
    bbox_area.saturating_mul(100) < frame_area.saturating_mul(u128::from(max_percent))
}

fn component_passes_bbox_predecode(component: eidos_mask::Component, args: Args) -> bool {
    if !component_passes_after_component_prefilter(component, args) {
        return false;
    }
    !args.component_bbox_predecode_rescue_only || component_is_rescue_only(component, args)
}

#[derive(Clone, Copy)]
enum RejectReason {
    Width,
    Height,
    AreaLow,
    AreaHigh,
    ExtentLow,
    ExtentHigh,
    Aspect,
}

fn component_reject_reason(component: eidos_mask::Component, args: Args) -> Option<RejectReason> {
    if args.disable_component_prefilter {
        return None;
    }
    let width = component.width();
    let height = component.height();
    if width < args.min_width {
        return Some(RejectReason::Width);
    }
    if height < args.min_height {
        return Some(RejectReason::Height);
    }
    if component.area < args.min_area {
        return Some(RejectReason::AreaLow);
    }
    if component.area > args.max_area {
        return Some(RejectReason::AreaHigh);
    }
    let bbox_area = width.saturating_mul(height).max(1);
    let scaled_area = u64::from(component.area) * 100;
    let bbox_area_u64 = u64::from(bbox_area);
    if scaled_area < u64::from(args.min_extent_percent) * bbox_area_u64 {
        if !component_passes_rescue_scaled(component, args, scaled_area, bbox_area_u64) {
            return Some(RejectReason::ExtentLow);
        }
    }
    if scaled_area >= u64::from(args.max_extent_percent.saturating_add(1)) * bbox_area_u64 {
        return Some(RejectReason::ExtentHigh);
    }
    let min_side = width.min(height).max(1);
    let max_side = width.max(height);
    let scaled_max_side = u64::from(max_side) * 100;
    let min_side_u64 = u64::from(min_side);
    if scaled_max_side < u64::from(args.min_aspect_x100) * min_side_u64 {
        return Some(RejectReason::Aspect);
    }
    if args.max_aspect_x100 != u32::MAX
        && scaled_max_side >= u64::from(args.max_aspect_x100 + 1) * min_side_u64
    {
        return Some(RejectReason::Aspect);
    }
    None
}

fn component_extent_percent(component: eidos_mask::Component) -> u32 {
    let bbox_area = component.width().saturating_mul(component.height()).max(1);
    component.area.saturating_mul(100) / bbox_area
}

fn component_passes_rescue(
    component: eidos_mask::Component,
    args: Args,
    extent_percent: u32,
) -> bool {
    let Some(rescue_min_extent) = args.rescue_min_extent_percent else {
        return false;
    };
    if extent_percent < rescue_min_extent {
        return false;
    }
    if component.width().min(component.height()) < args.rescue_min_side {
        return false;
    }
    if component.area < args.rescue_min_area {
        return false;
    }
    true
}

fn component_passes_rescue_scaled(
    component: eidos_mask::Component,
    args: Args,
    scaled_area: u64,
    bbox_area: u64,
) -> bool {
    let Some(rescue_min_extent) = args.rescue_min_extent_percent else {
        return false;
    };
    if scaled_area < u64::from(rescue_min_extent) * bbox_area {
        return false;
    }
    if component.width().min(component.height()) < args.rescue_min_side {
        return false;
    }
    if component.area < args.rescue_min_area {
        return false;
    }
    true
}

fn component_is_rescue_only(component: eidos_mask::Component, args: Args) -> bool {
    let extent_percent = component_extent_percent(component);
    extent_percent < args.min_extent_percent
        && component_passes_rescue(component, args, extent_percent)
}

fn compare_counts_to_baseline(
    path: &std::path::Path,
    records: &[FrameRecord],
) -> Result<CountComparison, Box<dyn std::error::Error>> {
    let baseline = parse_count_csv(path)?;
    let current = records
        .iter()
        .map(|record| FrameCounts {
            frame: record.frame,
            components: record.components,
            prefiltered: record.prefiltered,
            pre_merge_rois: record.pre_merge_rois,
            pre_merge_roi_area: record.pre_merge_roi_area,
            pre_merge_max_roi_area: record.pre_merge_max_roi_area,
            merged_rois: record.merged_rois,
            merged_roi_area: record.merged_roi_area,
            merged_max_roi_area: record.merged_max_roi_area,
            merged_top_roi_areas: record.merged_top_roi_areas,
            roi_quads: record.roi_quads,
            roi_detections: record.detections,
        })
        .collect::<Vec<_>>();
    let compared_frames = baseline.len().min(current.len());
    let mut mismatches = Vec::new();
    for (baseline, current) in baseline.iter().zip(current.iter()) {
        compare_count_field(
            &mut mismatches,
            baseline.frame,
            "frame",
            baseline.frame,
            current.frame,
        );
        compare_count_field(
            &mut mismatches,
            baseline.frame,
            "components",
            baseline.components,
            current.components,
        );
        compare_count_field(
            &mut mismatches,
            baseline.frame,
            "prefiltered",
            baseline.prefiltered,
            current.prefiltered,
        );
        compare_count_field(
            &mut mismatches,
            baseline.frame,
            "merged_rois",
            baseline.merged_rois,
            current.merged_rois,
        );
        compare_count_field(
            &mut mismatches,
            baseline.frame,
            "merged_roi_area",
            baseline.merged_roi_area,
            current.merged_roi_area,
        );
        compare_count_field(
            &mut mismatches,
            baseline.frame,
            "roi_quads",
            baseline.roi_quads,
            current.roi_quads,
        );
        compare_count_field(
            &mut mismatches,
            baseline.frame,
            "roi_detections",
            baseline.roi_detections,
            current.roi_detections,
        );
    }
    if baseline.len() != current.len() {
        mismatches.push(CountMismatch {
            frame: compared_frames,
            field: "frame_count",
            baseline: baseline.len(),
            current: current.len(),
        });
    }
    Ok(CountComparison {
        baseline_path: path.to_path_buf(),
        baseline_frames: baseline.len(),
        compared_frames,
        mismatches,
    })
}

fn parse_count_csv(path: &std::path::Path) -> Result<Vec<FrameCounts>, Box<dyn std::error::Error>> {
    let text = fs::read_to_string(path)?;
    let mut lines = text.lines();
    let header = lines.next().ok_or("count baseline csv is empty")?;
    let headers = header.split(',').collect::<Vec<_>>();
    let idx = |name: &str| -> Result<usize, Box<dyn std::error::Error>> {
        headers
            .iter()
            .position(|header| *header == name)
            .ok_or_else(|| format!("count baseline csv missing `{name}` column").into())
    };
    let frame = idx("frame")?;
    let components = idx("components")?;
    let prefiltered = idx("prefiltered")?;
    let merged_rois = idx("merged_rois")?;
    let merged_roi_area = idx("merged_roi_area")?;
    let roi_quads = idx("roi_quads")?;
    let roi_detections = idx("roi_detections")?;

    let mut counts = Vec::new();
    for line in lines.filter(|line| !line.trim().is_empty()) {
        let cols = line.split(',').collect::<Vec<_>>();
        counts.push(FrameCounts {
            frame: parse_csv_usize(&cols, frame, "frame")?,
            components: parse_csv_usize(&cols, components, "components")?,
            prefiltered: parse_csv_usize(&cols, prefiltered, "prefiltered")?,
            pre_merge_rois: parse_optional_csv_usize(&headers, &cols, "pre_merge_rois")?,
            pre_merge_roi_area: parse_optional_csv_usize(&headers, &cols, "pre_merge_roi_area")?,
            pre_merge_max_roi_area: parse_optional_csv_usize(
                &headers,
                &cols,
                "pre_merge_max_roi_area",
            )?,
            merged_rois: parse_csv_usize(&cols, merged_rois, "merged_rois")?,
            merged_roi_area: parse_csv_usize(&cols, merged_roi_area, "merged_roi_area")?,
            merged_max_roi_area: parse_optional_csv_usize(&headers, &cols, "merged_max_roi_area")?,
            merged_top_roi_areas: [0usize; TOP_ROI_AREA_COUNT],
            roi_quads: parse_csv_usize(&cols, roi_quads, "roi_quads")?,
            roi_detections: parse_csv_usize(&cols, roi_detections, "roi_detections")?,
        });
    }
    Ok(counts)
}

fn parse_csv_usize(
    cols: &[&str],
    index: usize,
    name: &str,
) -> Result<usize, Box<dyn std::error::Error>> {
    cols.get(index)
        .ok_or_else(|| format!("count baseline csv missing `{name}` value").into())
        .and_then(|value| value.parse::<usize>().map_err(Into::into))
}

fn parse_optional_csv_usize(
    headers: &[&str],
    cols: &[&str],
    name: &str,
) -> Result<usize, Box<dyn std::error::Error>> {
    let Some(index) = headers.iter().position(|header| *header == name) else {
        return Ok(0);
    };
    parse_csv_usize(cols, index, name)
}

fn compare_count_field(
    mismatches: &mut Vec<CountMismatch>,
    frame: usize,
    field: &'static str,
    baseline: usize,
    current: usize,
) {
    if baseline != current {
        mismatches.push(CountMismatch {
            frame,
            field,
            baseline,
            current,
        });
    }
}

fn render_report(
    raw_gray: &std::path::Path,
    args: Args,
    stats: &Stats,
    count_comparison: Option<&CountComparison>,
) -> String {
    let mut out = String::new();
    out.push_str("# ArUco Component Prefilter Primitive Metrics\n\n");
    out.push_str(&format!(
        "- algorithm: `{}_mask_then_run_length_components`\n",
        args.mask_mode.label()
    ));
    out.push_str("- purpose: measure reusable row-run CCL as a contour-avoidance candidate prefilter, then run existing Suzuki-Abe ROI quad extraction only on surviving components.\n");
    out.push_str(&format!("- source: `{}`\n", raw_gray.display()));
    out.push_str(&format!("- size: {}x{}\n", args.width, args.height));
    out.push_str(&format!("- frames: {}\n", stats.frames));
    out.push_str(&format!(
        "- prefilter: roi_ccl={}, mask_mode={}, binary_path={}, roi_contour_algorithm={}, roi_report_mode={}, roi_timing_diagnostics={}, min_width={}, min_height={}, min_area={}, max_area={}, min_extent_percent={}, max_extent_percent={}, min_aspect_x100={}, max_aspect_x100={}, roi_pad={}, roi_pad_max={}, roi_pad_divisor={}, merge_gap={}, max_rois={}, mask_row_bands={}, ccl_bands={}\n\n",
        args.roi_ccl.label(),
        args.mask_mode.label(),
        args.binary_path.label(),
        contour_algorithm_label(args.roi_contour_algorithm),
        args.roi_report_mode.label(),
        args.roi_timing_diagnostics,
        args.min_width,
        args.min_height,
        args.min_area,
        args.max_area,
        args.min_extent_percent,
        args.max_extent_percent,
        args.min_aspect_x100,
        args.max_aspect_x100,
        args.roi_pad,
        args.roi_pad_max,
        args.roi_pad_divisor,
        args.merge_gap,
        args.max_rois,
        args.mask_row_bands,
        args.ccl_bands
    ));
    render_active_diagnostics(&mut out, args);
    out.push_str("| Stage | Avg | P50 | P95 | Max |\n");
    out.push_str("| --- | ---: | ---: | ---: | ---: |\n");
    out.push_str(&stats.estimated_total.row("estimated_total"));
    out.push_str(&stats.full_detector.row("full_detector_suzuki_external"));
    out.push_str(&stats.threshold.row("mask_prep_adaptive_mean_invert"));
    out.push_str(
        &stats
            .threshold_materialize
            .row("run_image_materialize_mask"),
    );
    out.push_str(&stats.threshold_column_init.row("mask_prep_column_init"));
    out.push_str(&stats.threshold_column_update.row("mask_prep_column_update"));
    out.push_str(&stats.threshold_rows.row("mask_prep_threshold_rows"));
    out.push_str(&stats.bright_roi_proposal.row("bright_roi_proposal"));
    out.push_str(&stats.run_length.row("run_length_ccl_no_label_image"));
    out.push_str(&stats.run_length_scan.row("run_length_ccl_scan"));
    out.push_str(&stats.run_length_finalize.row("run_length_ccl_finalize"));
    out.push_str(&stats.run_length_row_scan.row("run_length_row_scan"));
    out.push_str(&stats.run_length_run_emit.row("run_length_run_emit"));
    out.push_str(
        &stats
            .run_length_overlap_resolve
            .row("run_length_overlap_resolve"),
    );
    out.push_str(
        &stats
            .run_length_component_stats
            .row("run_length_component_stats"),
    );
    out.push_str(&stats.run_length_filter.row("run_length_filter"));
    out.push_str(
        &stats
            .run_length_final_compact
            .row("run_length_final_compact"),
    );
    out.push_str(&stats.block2x2.row("block2x2_run_length_ccl_no_label_image"));
    out.push_str(&stats.block2x2_scan.row("block2x2_ccl_scan"));
    out.push_str(&stats.block2x2_finalize.row("block2x2_ccl_finalize"));
    out.push_str(
        &stats
            .block_decision_tree
            .row("block_decision_tree_ccl_label_image"),
    );
    out.push_str(
        &stats
            .block_decision_tree_scan
            .row("block_decision_tree_ccl_scan"),
    );
    out.push_str(
        &stats
            .block_decision_tree_finalize
            .row("block_decision_tree_ccl_finalize"),
    );
    out.push_str(&stats.roi_contours.row(&format!(
        "roi_{}_quad_candidates",
        contour_algorithm_label(args.roi_contour_algorithm)
    )));
    out.push_str(&stats.roi_decode.row("roi_decode"));
    out.push_str(&stats.roi_total.row("roi_prefilter_candidate_decode_total"));
    out.push_str(&stats.bbox_decode_total.row("bbox_direct_decode_total"));
    out.push_str("\n| Count | Min | Avg | Max |\n");
    out.push_str("| --- | ---: | ---: | ---: |\n");
    out.push_str(
        &stats
            .full_detector_candidates
            .row("full_detector_candidate_quads"),
    );
    out.push_str(
        &stats
            .full_detector_detections
            .row("full_detector_detections"),
    );
    out.push_str(&stats.run_length_components.row("run_length_components"));
    out.push_str(&stats.block2x2_components.row("block2x2_components"));
    out.push_str(
        &stats
            .block_decision_tree_components
            .row("block_decision_tree_components"),
    );
    out.push_str(&stats.run_length_prefiltered.row("run_length_prefiltered"));
    out.push_str(&stats.block2x2_prefiltered.row("block2x2_prefiltered"));
    out.push_str(
        &stats
            .block_decision_tree_prefiltered
            .row("block_decision_tree_prefiltered"),
    );
    out.push_str(&stats.roi_count.row("merged_roi_count"));
    out.push_str(&stats.roi_area_pixels.row("merged_roi_area_pixels"));
    out.push_str(&stats.roi_candidate_quads.row("roi_candidate_quads"));
    out.push_str(&stats.roi_detections.row("roi_detections"));
    out.push_str(&stats.bbox_candidate_quads.row("bbox_candidate_quads"));
    out.push_str(&stats.bbox_detections.row("bbox_detections"));
    out.push_str(&stats.rejected_width.row("rejected_width"));
    out.push_str(&stats.rejected_height.row("rejected_height"));
    out.push_str(&stats.rejected_area_low.row("rejected_area_low"));
    out.push_str(&stats.rejected_area_high.row("rejected_area_high"));
    out.push_str(&stats.rejected_extent_low.row("rejected_extent_low"));
    out.push_str(&stats.rejected_extent_high.row("rejected_extent_high"));
    out.push_str(&stats.rejected_aspect.row("rejected_aspect"));
    out.push_str(&stats.run_length_runs.row("run_length_runs"));
    out.push_str(
        &stats
            .run_length_zero_overlap_runs
            .row("run_length_zero_overlap_runs"),
    );
    out.push_str(
        &stats
            .run_length_single_overlap_runs
            .row("run_length_single_overlap_runs"),
    );
    out.push_str(
        &stats
            .run_length_multi_overlap_runs
            .row("run_length_multi_overlap_runs"),
    );
    out.push_str(&stats.run_length_unions.row("run_length_unions"));
    out.push_str(
        &stats
            .run_length_previous_index_advances
            .row("run_length_previous_index_advances"),
    );
    out.push_str(
        &stats
            .run_length_overlap_scan_iterations
            .row("run_length_overlap_scan_iterations"),
    );
    out.push_str(&stats.run_length_root_finds.row("run_length_root_finds"));
    if cfg!(feature = "ccl-root-hit-diagnostics") {
        out.push_str(
            &stats
                .run_length_root_canonical_hits
                .row("run_length_root_canonical_hits"),
        );
        out.push_str(
            &stats
                .run_length_root_full_walks
                .row("run_length_root_full_walks"),
        );
    }
    out.push_str(
        &stats
            .run_length_union_attempts
            .row("run_length_union_attempts"),
    );
    out.push_str(
        &stats
            .run_length_parent_rewrites
            .row("run_length_parent_rewrites"),
    );
    out.push_str(&stats.block2x2_runs.row("block2x2_runs"));
    out.push_str(
        &stats
            .block_decision_tree_runs
            .row("block_decision_tree_runs"),
    );
    out.push_str(
        &stats
            .run_length_scratch_bytes
            .row("run_length_scratch_bytes"),
    );
    out.push_str(&stats.block2x2_scratch_bytes.row("block2x2_scratch_bytes"));
    out.push_str(
        &stats
            .block_decision_tree_scratch_bytes
            .row("block_decision_tree_scratch_bytes"),
    );
    render_estimated_total_gate(&mut out, &stats.frame_records);
    render_tail_cause_summary(&mut out, &stats.frame_records);
    render_overlap_mix_summary(&mut out, &stats.frame_records);
    render_roi_largest_frames(&mut out, &stats.frame_records);
    render_worst_roi_area_breakdown(&mut out, &stats.frame_records);
    render_worst_roi_timing_breakdown(&mut out, &stats.frame_records);
    render_roi_area_band_report(&mut out, &stats.roi_area_bands);
    render_zero_quad_roi_timing_report(
        &mut out,
        &stats.top_zero_quad_roi_timings,
        &stats.roi_area_bands,
    );
    render_zero_quad_frame_report(&mut out, &stats.frame_records);
    render_zero_quad_frame_histogram_report(&mut out, &stats.frame_records);
    render_zero_quad_roi_count_report(&mut out, &stats.frame_records);
    render_zero_quad_contour_substage_report(&mut out, stats);
    render_roi_quad_correlation_report(&mut out, &stats.roi_quad_correlation);
    if let Some(comparison) = count_comparison {
        render_count_comparison(&mut out, comparison);
    }
    render_aggregate_under_stage_targets(&mut out, &stats.frame_records);
    render_required_reduction_summary(&mut out, &stats.frame_records);
    out.push_str("\n## Worst Frames\n\n");
    render_worst_frames(
        &mut out,
        "estimated_total",
        &stats.frame_records,
        |record| record.estimated_total_us as usize,
    );
    render_worst_frames(&mut out, "mask_time", &stats.frame_records, |record| {
        record.threshold_us as usize
    });
    render_worst_frames(&mut out, "ccl_time", &stats.frame_records, |record| {
        record.ccl_us as usize
    });
    render_worst_frames(&mut out, "roi_time", &stats.frame_records, |record| {
        record.roi_us as usize
    });
    render_worst_frames(
        &mut out,
        "merged_roi_area",
        &stats.frame_records,
        |record| record.merged_roi_area,
    );
    render_worst_frames(
        &mut out,
        "component_count",
        &stats.frame_records,
        |record| record.components,
    );
    render_worst_frames(&mut out, "run_count", &stats.frame_records, |record| {
        record.run_count
    });
    out
}

fn render_active_diagnostics(out: &mut String, args: Args) {
    let ccl_substage = cfg!(feature = "ccl-substage-timing");
    let ccl_root_hit_diagnostics = cfg!(feature = "ccl-root-hit-diagnostics");
    let threshold_substage = cfg!(feature = "threshold-substage-timing");
    let diagnostic_active = diagnostic_features_active(args);
    let production_comparable = !diagnostic_active;
    out.push_str("| Diagnostic Feature | Active |\n");
    out.push_str("| --- | ---: |\n");
    out.push_str(&format!("| ccl-substage-timing | {} |\n", ccl_substage));
    out.push_str(&format!(
        "| ccl-root-hit-diagnostics | {} |\n",
        ccl_root_hit_diagnostics
    ));
    out.push_str(&format!(
        "| threshold-substage-timing | {} |\n",
        threshold_substage
    ));
    out.push_str(&format!(
        "| roi-timing-diagnostics | {} |\n",
        args.roi_timing_diagnostics
    ));
    out.push_str(&format!(
        "| require-production-comparable | {} |\n",
        args.require_production_comparable
    ));
    out.push_str(&format!(
        "| production-comparable | {} |\n\n",
        production_comparable
    ));
    out.push_str("| Acceleration Feature | Active |\n");
    out.push_str("| --- | ---: |\n");
    out.push_str(&format!("| x86 | {} |\n", cfg!(feature = "x86")));
    out.push_str(&format!("| neon | {} |\n", cfg!(feature = "neon")));
    out.push_str(&format!("| simd | {} |\n", cfg!(feature = "simd")));
    out.push_str(&format!("| rayon | {} |\n\n", cfg!(feature = "rayon")));
    if diagnostic_active {
        out.push_str(
            "> Diagnostic features are active; use these timings for attribution, not production gate comparison.\n\n",
        );
    }
}

fn render_estimated_total_gate(out: &mut String, records: &[FrameRecord]) {
    out.push_str("\n## Estimated Total Gate\n\n");
    if records.is_empty() {
        out.push_str("No frame records were captured.\n\n");
        return;
    }
    let mut totals = records
        .iter()
        .map(|record| record.estimated_total_us)
        .collect::<Vec<_>>();
    totals.sort_unstable();
    let max = *totals.last().unwrap_or(&0);
    let max_without_slowest = if totals.len() > 1 {
        totals[totals.len() - 2]
    } else {
        max
    };
    let max_gap = max.saturating_sub(max_without_slowest);
    out.push_str("| Gate | Frames Over |\n");
    out.push_str("| --- | ---: |\n");
    for gate in [2_500u128, 3_000, 3_500, 4_000] {
        let count = totals.iter().filter(|total| **total > gate).count();
        out.push_str(&format!("| > {} | {} |\n", format_us(gate), count));
    }
    out.push_str(&format!("| real max | {} |\n", format_us(max)));
    out.push_str(&format!(
        "| diagnostic max without single slowest frame | {} |\n\n",
        format_us(max_without_slowest)
    ));
    if max_gap >= 500 {
        let slowest = records
            .iter()
            .max_by_key(|record| record.estimated_total_us)
            .expect("records is non-empty");
        out.push_str(&format!(
            "> Outlier note: single slowest frame {} is {} above the diagnostic max without it; treat real max as the gate, but inspect this frame separately before drawing class-level conclusions.\n\n",
            slowest.frame,
            format_us(max_gap)
        ));
    }
}

fn render_tail_cause_summary(out: &mut String, records: &[FrameRecord]) {
    out.push_str("\n## Tail Cause Summary\n\n");
    if records.is_empty() {
        out.push_str("No frame records were captured.\n\n");
        return;
    }
    out.push_str(&format!(
        "- targets: total <= {}, mask <= {}, CCL <= {}, ROI <= {}\n\n",
        format_us(TOTAL_TARGET_US),
        format_us(MASK_TARGET_US),
        format_us(CCL_TARGET_US),
        format_us(ROI_TARGET_US)
    ));
    let mut counts = TailCauseCounts::default();
    for record in records {
        if record.estimated_total_us > TOTAL_TARGET_US {
            counts.push(classify_tail_cause(record));
        }
    }
    out.push_str("| Cause | Frames Over 3 ms |\n");
    out.push_str("| --- | ---: |\n");
    out.push_str(&format!("| mask_bound | {} |\n", counts.mask_bound));
    out.push_str(&format!("| ccl_bound | {} |\n", counts.ccl_bound));
    out.push_str(&format!("| roi_bound | {} |\n", counts.roi_bound));
    out.push_str(&format!("| mixed | {} |\n", counts.mixed));
    out.push_str(&format!(
        "| aggregate_under_stage_targets | {} |\n",
        counts.aggregate_under_stage_targets
    ));
    out.push_str(&format!("| total | {} |\n\n", counts.total()));

    let mut combos = TailCombinationCounts::default();
    for record in records {
        if record.estimated_total_us > TOTAL_TARGET_US {
            combos.push(record);
        }
    }
    out.push_str("| Stage Combination | Frames Over 3 ms |\n");
    out.push_str("| --- | ---: |\n");
    out.push_str(&format!("| mask | {} |\n", combos.mask));
    out.push_str(&format!("| ccl | {} |\n", combos.ccl));
    out.push_str(&format!("| roi | {} |\n", combos.roi));
    out.push_str(&format!("| mask+ccl | {} |\n", combos.mask_ccl));
    out.push_str(&format!("| mask+roi | {} |\n", combos.mask_roi));
    out.push_str(&format!("| ccl+roi | {} |\n", combos.ccl_roi));
    out.push_str(&format!("| mask+ccl+roi | {} |\n", combos.mask_ccl_roi));
    out.push_str(&format!(
        "| aggregate_under_stage_targets | {} |\n\n",
        combos.aggregate_under_stage_targets
    ));

    render_over_budget_zero_quad_summary(out, records);
}

fn render_over_budget_zero_quad_summary(out: &mut String, records: &[FrameRecord]) {
    let over_budget = records
        .iter()
        .filter(|record| record.estimated_total_us > TOTAL_TARGET_US)
        .collect::<Vec<_>>();
    if over_budget.is_empty() {
        return;
    }
    let mut area_share_sum = 0usize;
    let mut time_share_sum = 0usize;
    let mut high_area_share = 0usize;
    let mut high_time_share = 0usize;
    let mut zero_quad_roi_sum = 0usize;
    for record in &over_budget {
        let area_share =
            record.zero_quad_roi_area.saturating_mul(10_000) / record.merged_roi_area.max(1);
        let time_share =
            (record.zero_quad_roi_us.saturating_mul(10_000) / record.roi_us.max(1)) as usize;
        area_share_sum = area_share_sum.saturating_add(area_share);
        time_share_sum = time_share_sum.saturating_add(time_share);
        zero_quad_roi_sum = zero_quad_roi_sum.saturating_add(record.zero_quad_rois);
        if area_share >= 7_500 {
            high_area_share += 1;
        }
        if time_share >= 7_500 {
            high_time_share += 1;
        }
    }
    let frames = over_budget.len().max(1);
    out.push_str("| Over-3ms Zero-Quad ROI Summary | Value |\n");
    out.push_str("| --- | ---: |\n");
    out.push_str(&format!("| frames | {} |\n", over_budget.len()));
    out.push_str(&format!(
        "| avg_zero_quad_area_share | {} |\n",
        format_percent_x100(area_share_sum / frames)
    ));
    out.push_str(&format!(
        "| avg_zero_quad_time_share | {} |\n",
        format_percent_x100(time_share_sum / frames)
    ));
    out.push_str(&format!(
        "| frames_zero_quad_area_ge_75pct | {high_area_share} |\n"
    ));
    out.push_str(&format!(
        "| frames_zero_quad_time_ge_75pct | {high_time_share} |\n"
    ));
    out.push_str(&format!(
        "| avg_zero_quad_rois | {:.2} |\n\n",
        zero_quad_roi_sum as f64 / frames as f64
    ));

    render_over_budget_roi_tail_class_summary(out, &over_budget);

    out.push_str(
        "| Cause | Frames | Avg ROIs | Avg Merged Area | Max Merged Area | Max Area Frame | Avg Zero-Quad ROIs | Avg Zero-Quad Area | Avg Zero-Quad Time | Max Zero-Quad Time | Max Time Frame | Frames Time >= 75% |\n",
    );
    out.push_str(
        "| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |\n",
    );
    for cause in [
        TailCause::MaskBound,
        TailCause::CclBound,
        TailCause::RoiBound,
        TailCause::Mixed,
        TailCause::AggregateUnderStageTargets,
    ] {
        render_over_budget_zero_quad_cause_row(out, &over_budget, cause);
    }
    out.push('\n');
    render_per_cause_max_frame_attribution(out, &over_budget);
    render_tail_work_guidance(out);
}

fn render_over_budget_roi_tail_class_summary(out: &mut String, records: &[&FrameRecord]) {
    out.push_str(&format!(
        "- ROI tail class thresholds: `high_zero_quad` means zero-quad ROI time >= {}; `large_area` means merged ROI area >= {} px.\n\n",
        format_percent_x100(ROI_TAIL_HIGH_ZERO_QUAD_TIME_X100),
        ROI_TAIL_LARGE_AREA_PIXELS
    ));

    let mut high_zero_quad = 0usize;
    let mut large_area = 0usize;
    let mut mixed_high_zero_quad_large_area = 0usize;
    let mut mixed_or_moderate = 0usize;
    for record in records {
        match roi_tail_class_label(record) {
            "high_zero_quad" => high_zero_quad += 1,
            "large_area" => large_area += 1,
            "mixed_high_zero_quad_large_area" => mixed_high_zero_quad_large_area += 1,
            "mixed_or_moderate" => mixed_or_moderate += 1,
            _ => {}
        }
    }
    out.push_str("| ROI Tail Class | Over-3ms Frames |\n");
    out.push_str("| --- | ---: |\n");
    out.push_str(&format!("| high_zero_quad | {high_zero_quad} |\n"));
    out.push_str(&format!("| large_area | {large_area} |\n"));
    out.push_str(&format!(
        "| mixed_high_zero_quad_large_area | {mixed_high_zero_quad_large_area} |\n"
    ));
    out.push_str(&format!("| mixed_or_moderate | {mixed_or_moderate} |\n\n"));

    out.push_str("| ROI Tail Class | mask_bound | ccl_bound | roi_bound | mixed | aggregate_under_stage_targets |\n");
    out.push_str("| --- | ---: | ---: | ---: | ---: | ---: |\n");
    for class in [
        "high_zero_quad",
        "large_area",
        "mixed_high_zero_quad_large_area",
        "mixed_or_moderate",
    ] {
        out.push_str(&format!(
            "| {class} | {} | {} | {} | {} | {} |\n",
            count_tail_class_for_cause(records, class, TailCause::MaskBound),
            count_tail_class_for_cause(records, class, TailCause::CclBound),
            count_tail_class_for_cause(records, class, TailCause::RoiBound),
            count_tail_class_for_cause(records, class, TailCause::Mixed),
            count_tail_class_for_cause(records, class, TailCause::AggregateUnderStageTargets)
        ));
    }
    out.push('\n');

    out.push_str("| ROI Tail Class | Frames | Avg Total | Avg Mask | Avg CCL | Avg ROI |\n");
    out.push_str("| --- | ---: | ---: | ---: | ---: | ---: |\n");
    for class in [
        "high_zero_quad",
        "large_area",
        "mixed_high_zero_quad_large_area",
        "mixed_or_moderate",
    ] {
        render_tail_class_stage_average_row(out, records, class);
    }
    out.push('\n');

    out.push_str("| ROI Tail Class | Frames | P95 Total | P95 Mask | P95 CCL | P95 ROI | Dominant P95 Stage |\n");
    out.push_str("| --- | ---: | ---: | ---: | ---: | ---: | --- |\n");
    for class in [
        "high_zero_quad",
        "large_area",
        "mixed_high_zero_quad_large_area",
        "mixed_or_moderate",
    ] {
        render_tail_class_stage_p95_row(out, records, class);
    }
    out.push('\n');

    out.push_str("| ROI Tail Class | Frames | Max Total | Total Frame | Max Mask | Mask Frame | Max CCL | CCL Frame | Max ROI | ROI Frame | Dominant Max Stage |\n");
    out.push_str("| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |\n");
    for class in [
        "high_zero_quad",
        "large_area",
        "mixed_high_zero_quad_large_area",
        "mixed_or_moderate",
    ] {
        render_tail_class_stage_max_row(out, records, class);
    }
    out.push('\n');

    out.push_str("| Stable Dominant Stage | Matching ROI Tail Classes |\n");
    out.push_str("| --- | --- |\n");
    for stage in ["mask", "ccl", "roi"] {
        render_tail_class_stable_target_row(out, records, stage);
    }
    out.push('\n');

    out.push_str("| ROI Tail Class | Dominant P95 Stage | Dominant Max Stage | Mismatch |\n");
    out.push_str("| --- | --- | --- | --- |\n");
    for class in [
        "high_zero_quad",
        "large_area",
        "mixed_high_zero_quad_large_area",
        "mixed_or_moderate",
    ] {
        render_tail_class_stage_mismatch_row(out, records, class);
    }
    out.push('\n');

    out.push_str("| ROI Tail Class | Diagnostic Implementation Implication |\n");
    out.push_str("| --- | --- |\n");
    out.push_str("| high_zero_quad | Prioritize no-candidate ROI scan/setup reduction; preserve all ROIs and contour outputs. |\n");
    out.push_str("| large_area | Prioritize broad ROI row-scan cost and area-proportional work; do not cap or shrink valid ROI coverage. |\n");
    out.push_str("| mixed_high_zero_quad_large_area | Prioritize reusable ROI scratch/setup plus row-scan reduction before run-list input experiments. |\n");
    out.push_str("| mixed_or_moderate | Treat as distributed pressure; look for common overhead and mask/CCL/ROI shaving rather than class-specific shortcuts. |\n\n");
}

fn count_tail_class_for_cause(records: &[&FrameRecord], class: &str, cause: TailCause) -> usize {
    records
        .iter()
        .filter(|record| classify_tail_cause(record) == cause)
        .filter(|record| roi_tail_class_label(record) == class)
        .count()
}

fn render_tail_class_stable_target_row(out: &mut String, records: &[&FrameRecord], stage: &str) {
    let mut classes = Vec::new();
    for class in [
        "high_zero_quad",
        "large_area",
        "mixed_high_zero_quad_large_area",
        "mixed_or_moderate",
    ] {
        let p95_stage = tail_class_dominant_p95_stage(records, class);
        let max_stage = tail_class_dominant_max_stage(records, class);
        if p95_stage == stage && max_stage == stage {
            classes.push(class);
        }
    }
    let class_list = if classes.is_empty() {
        "none".to_string()
    } else {
        classes.join(", ")
    };
    out.push_str(&format!("| {stage} | {class_list} |\n"));
}

fn render_tail_class_stage_mismatch_row(out: &mut String, records: &[&FrameRecord], class: &str) {
    let p95_stage = tail_class_dominant_p95_stage(records, class);
    let max_stage = tail_class_dominant_max_stage(records, class);
    let mismatch = if p95_stage == max_stage { "no" } else { "yes" };
    out.push_str(&format!(
        "| {class} | {p95_stage} | {max_stage} | {mismatch} |\n"
    ));
}

fn render_tail_class_stage_average_row(out: &mut String, records: &[&FrameRecord], class: &str) {
    let mut frames = 0usize;
    let mut total_us = 0u128;
    let mut mask_us = 0u128;
    let mut ccl_us = 0u128;
    let mut roi_us = 0u128;
    for record in records {
        if roi_tail_class_label(record) != class {
            continue;
        }
        frames += 1;
        total_us = total_us.saturating_add(record.estimated_total_us);
        mask_us = mask_us.saturating_add(record.threshold_us);
        ccl_us = ccl_us.saturating_add(record.ccl_us);
        roi_us = roi_us.saturating_add(record.roi_us);
    }
    if frames == 0 {
        out.push_str(&format!("| {class} | 0 | 0 ns | 0 ns | 0 ns | 0 ns |\n"));
        return;
    }
    let divisor = frames as u128;
    out.push_str(&format!(
        "| {class} | {frames} | {} | {} | {} | {} |\n",
        format_us(total_us / divisor),
        format_us(mask_us / divisor),
        format_us(ccl_us / divisor),
        format_us(roi_us / divisor)
    ));
}

fn render_tail_class_stage_p95_row(out: &mut String, records: &[&FrameRecord], class: &str) {
    let mut totals = Vec::new();
    let mut masks = Vec::new();
    let mut ccls = Vec::new();
    let mut rois = Vec::new();
    for record in records {
        if roi_tail_class_label(record) != class {
            continue;
        }
        totals.push(record.estimated_total_us);
        masks.push(record.threshold_us);
        ccls.push(record.ccl_us);
        rois.push(record.roi_us);
    }
    totals.sort_unstable();
    masks.sort_unstable();
    ccls.sort_unstable();
    rois.sort_unstable();
    out.push_str(&format!(
        "| {class} | {} | {} | {} | {} | {} | {} |\n",
        totals.len(),
        format_us(percentile(&totals, 95)),
        format_us(percentile(&masks, 95)),
        format_us(percentile(&ccls, 95)),
        format_us(percentile(&rois, 95)),
        dominant_stage_label(
            percentile(&masks, 95),
            percentile(&ccls, 95),
            percentile(&rois, 95)
        )
    ));
}

fn dominant_stage_label(mask_us: u128, ccl_us: u128, roi_us: u128) -> &'static str {
    if mask_us >= ccl_us && mask_us >= roi_us {
        "mask"
    } else if ccl_us >= roi_us {
        "ccl"
    } else {
        "roi"
    }
}

fn tail_class_dominant_p95_stage(records: &[&FrameRecord], class: &str) -> &'static str {
    let mut masks = Vec::new();
    let mut ccls = Vec::new();
    let mut rois = Vec::new();
    for record in records {
        if roi_tail_class_label(record) != class {
            continue;
        }
        masks.push(record.threshold_us);
        ccls.push(record.ccl_us);
        rois.push(record.roi_us);
    }
    masks.sort_unstable();
    ccls.sort_unstable();
    rois.sort_unstable();
    dominant_stage_label(
        percentile(&masks, 95),
        percentile(&ccls, 95),
        percentile(&rois, 95),
    )
}

fn tail_class_dominant_max_stage(records: &[&FrameRecord], class: &str) -> &'static str {
    let mut max_mask_us = 0u128;
    let mut max_ccl_us = 0u128;
    let mut max_roi_us = 0u128;
    for record in records {
        if roi_tail_class_label(record) != class {
            continue;
        }
        max_mask_us = max_mask_us.max(record.threshold_us);
        max_ccl_us = max_ccl_us.max(record.ccl_us);
        max_roi_us = max_roi_us.max(record.roi_us);
    }
    dominant_stage_label(max_mask_us, max_ccl_us, max_roi_us)
}

fn render_tail_class_stage_max_row(out: &mut String, records: &[&FrameRecord], class: &str) {
    let mut frames = 0usize;
    let mut max_total_us = 0u128;
    let mut max_total_frame = 0usize;
    let mut max_mask_us = 0u128;
    let mut max_mask_frame = 0usize;
    let mut max_ccl_us = 0u128;
    let mut max_ccl_frame = 0usize;
    let mut max_roi_us = 0u128;
    let mut max_roi_frame = 0usize;
    for record in records {
        if roi_tail_class_label(record) != class {
            continue;
        }
        frames += 1;
        if record.estimated_total_us > max_total_us {
            max_total_us = record.estimated_total_us;
            max_total_frame = record.frame;
        }
        if record.threshold_us > max_mask_us {
            max_mask_us = record.threshold_us;
            max_mask_frame = record.frame;
        }
        if record.ccl_us > max_ccl_us {
            max_ccl_us = record.ccl_us;
            max_ccl_frame = record.frame;
        }
        if record.roi_us > max_roi_us {
            max_roi_us = record.roi_us;
            max_roi_frame = record.frame;
        }
    }
    out.push_str(&format!(
        "| {class} | {frames} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
        format_us(max_total_us),
        max_total_frame,
        format_us(max_mask_us),
        max_mask_frame,
        format_us(max_ccl_us),
        max_ccl_frame,
        format_us(max_roi_us),
        max_roi_frame,
        dominant_stage_label(max_mask_us, max_ccl_us, max_roi_us)
    ));
}

fn render_over_budget_zero_quad_cause_row(
    out: &mut String,
    records: &[&FrameRecord],
    cause: TailCause,
) {
    let mut frames = 0usize;
    let mut area_share_sum = 0usize;
    let mut time_share_sum = 0usize;
    let mut high_time_share = 0usize;
    let mut roi_sum = 0usize;
    let mut merged_area_sum = 0usize;
    let mut max_merged_area = 0usize;
    let mut max_merged_area_frame = 0usize;
    let mut max_time_share = 0usize;
    let mut max_time_share_frame = 0usize;
    let mut zero_quad_roi_sum = 0usize;
    for record in records {
        if classify_tail_cause(record) != cause {
            continue;
        }
        frames += 1;
        roi_sum = roi_sum.saturating_add(record.merged_rois);
        merged_area_sum = merged_area_sum.saturating_add(record.merged_roi_area);
        if record.merged_roi_area > max_merged_area {
            max_merged_area = record.merged_roi_area;
            max_merged_area_frame = record.frame;
        }
        zero_quad_roi_sum = zero_quad_roi_sum.saturating_add(record.zero_quad_rois);
        let area_share =
            record.zero_quad_roi_area.saturating_mul(10_000) / record.merged_roi_area.max(1);
        let time_share =
            (record.zero_quad_roi_us.saturating_mul(10_000) / record.roi_us.max(1)) as usize;
        area_share_sum = area_share_sum.saturating_add(area_share);
        time_share_sum = time_share_sum.saturating_add(time_share);
        if time_share > max_time_share {
            max_time_share = time_share;
            max_time_share_frame = record.frame;
        }
        if time_share >= 7_500 {
            high_time_share += 1;
        }
    }
    if frames == 0 {
        out.push_str(&format!(
            "| {} | 0 | 0.00 | 0.00 | 0 | - | 0.00 | 0.00% | 0.00% | 0.00% | - | 0 |\n",
            cause.label()
        ));
        return;
    }
    out.push_str(&format!(
        "| {} | {} | {:.2} | {:.2} | {} | {} | {:.2} | {} | {} | {} | {} | {} |\n",
        cause.label(),
        frames,
        roi_sum as f64 / frames as f64,
        merged_area_sum as f64 / frames as f64,
        max_merged_area,
        max_merged_area_frame,
        zero_quad_roi_sum as f64 / frames as f64,
        format_percent_x100(area_share_sum / frames),
        format_percent_x100(time_share_sum / frames),
        format_percent_x100(max_time_share),
        max_time_share_frame,
        high_time_share
    ));
}

fn render_tail_work_guidance(out: &mut String) {
    out.push_str("| Tail Shape | Diagnostic Guidance |\n");
    out.push_str("| --- | --- |\n");
    out.push_str("| `roi_bound` with high zero-quad share | Prioritize ROI no-candidate scan/setup reduction; preserve all ROIs and candidate outputs. |\n");
    out.push_str("| `ccl_bound` with high zero-quad share | Prioritize CCL scan/root work and ROI no-candidate cost; the frame has pressure in both full-frame and survivor-ROI work. |\n");
    out.push_str("| `mask_bound` with high zero-quad share | Keep mask row/write optimization separate; ROI work is secondary unless ROI time also approaches target. |\n");
    out.push_str("| `mixed` | Look for broad reductions across mask, CCL, and ROI; avoid single-stage shortcuts unless counts stay identical. |\n");
    out.push_str("| `aggregate_under_stage_targets` | Shave common overhead across stages; no single stage is solely responsible. |\n\n");
}

fn render_per_cause_max_frame_attribution(out: &mut String, records: &[&FrameRecord]) {
    out.push_str("## Per-Cause Max Frame Attribution\n\n");
    out.push_str("| Kind | ROI Tail Class | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Components |\n");
    out.push_str("| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |\n");
    for cause in [
        TailCause::MaskBound,
        TailCause::CclBound,
        TailCause::RoiBound,
        TailCause::Mixed,
        TailCause::AggregateUnderStageTargets,
    ] {
        let cause_records = records
            .iter()
            .copied()
            .filter(|record| classify_tail_cause(record) == cause)
            .collect::<Vec<_>>();
        if cause_records.is_empty() {
            continue;
        }
        let max_area = cause_records
            .iter()
            .copied()
            .max_by_key(|record| record.merged_roi_area);
        let max_zero_quad_time = cause_records.iter().copied().max_by_key(|record| {
            record.zero_quad_roi_us.saturating_mul(10_000) / record.roi_us.max(1)
        });
        render_per_cause_max_frame_attribution_row(
            out,
            &format!("{} max_area", cause.label()),
            max_area,
        );
        if max_zero_quad_time.map(|record| record.frame) != max_area.map(|record| record.frame) {
            render_per_cause_max_frame_attribution_row(
                out,
                &format!("{} max_zero_quad_time", cause.label()),
                max_zero_quad_time,
            );
        }
    }
    out.push('\n');
}

fn render_per_cause_max_frame_attribution_row(
    out: &mut String,
    kind: &str,
    record: Option<&FrameRecord>,
) {
    let Some(record) = record else {
        return;
    };
    let runs = record.run_count.max(1);
    let percent_x100 = |value: usize| value.saturating_mul(10_000) / runs;
    let zero_quad_area_x100 =
        record.zero_quad_roi_area.saturating_mul(10_000) / record.merged_roi_area.max(1);
    let zero_quad_time_x100 =
        (record.zero_quad_roi_us.saturating_mul(10_000) / record.roi_us.max(1)) as usize;
    out.push_str(&format!(
        "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
        kind,
        roi_tail_class_label(record),
        record.frame,
        format_us(record.estimated_total_us),
        format_us(record.threshold_us),
        format_us(record.ccl_us),
        format_us(record.roi_us),
        record.run_count,
        format_percent_x100(percent_x100(record.zero_overlap_runs)),
        format_percent_x100(percent_x100(record.single_overlap_runs)),
        format_percent_x100(percent_x100(record.multi_overlap_runs)),
        record.pre_merge_rois,
        record.pre_merge_roi_area,
        record.merged_rois,
        record.merged_roi_area,
        record.merged_max_roi_area,
        record.zero_quad_rois,
        format_percent_x100(zero_quad_area_x100),
        format_percent_x100(zero_quad_time_x100),
        record.components
    ));
}

fn roi_tail_class_label(record: &FrameRecord) -> &'static str {
    let zero_quad_time_x100 =
        (record.zero_quad_roi_us.saturating_mul(10_000) / record.roi_us.max(1)) as usize;
    let high_zero_quad = zero_quad_time_x100 >= ROI_TAIL_HIGH_ZERO_QUAD_TIME_X100;
    let large_area = record.merged_roi_area >= ROI_TAIL_LARGE_AREA_PIXELS;
    match (high_zero_quad, large_area) {
        (true, true) => "mixed_high_zero_quad_large_area",
        (true, false) => "high_zero_quad",
        (false, true) => "large_area",
        (false, false) => "mixed_or_moderate",
    }
}

fn render_count_comparison(out: &mut String, comparison: &CountComparison) {
    out.push_str("\n## Count Equality Against Baseline CSV\n\n");
    out.push_str(&format!(
        "- baseline: `{}`\n",
        comparison.baseline_path.display()
    ));
    out.push_str(&format!(
        "- baseline_frames: {}\n",
        comparison.baseline_frames
    ));
    out.push_str(&format!(
        "- compared_frames: {}\n",
        comparison.compared_frames
    ));
    out.push_str(&format!(
        "- mismatches: {}\n\n",
        comparison.mismatches.len()
    ));
    if comparison.mismatches.is_empty() {
        out.push_str("Counts match for compared frames.\n\n");
        return;
    }
    if let Some(first) = comparison.mismatches.first() {
        out.push_str(&format!(
            "- first_mismatch: frame={} field={} baseline={} current={}\n\n",
            first.frame, first.field, first.baseline, first.current
        ));
    }
    out.push_str("| Frame | Field | Baseline | Current |\n");
    out.push_str("| ---: | --- | ---: | ---: |\n");
    for mismatch in comparison.mismatches.iter().take(40) {
        out.push_str(&format!(
            "| {} | {} | {} | {} |\n",
            mismatch.frame, mismatch.field, mismatch.baseline, mismatch.current
        ));
    }
    if comparison.mismatches.len() > 40 {
        out.push_str(&format!(
            "| ... | ... | ... | {} more mismatches |\n",
            comparison.mismatches.len() - 40
        ));
    }
    out.push('\n');
}

fn render_overlap_mix_summary(out: &mut String, records: &[FrameRecord]) {
    render_worst_frame_attribution_table(out, records);
    render_one_overlap_mix(
        out,
        "Worst Total Frame Overlap Mix",
        records
            .iter()
            .max_by_key(|record| record.estimated_total_us),
    );
    render_one_overlap_mix(
        out,
        "Worst CCL Frame Overlap Mix",
        records.iter().max_by_key(|record| record.ccl_us),
    );
    render_one_overlap_mix(
        out,
        "Worst ROI Frame Overlap Mix",
        records.iter().max_by_key(|record| record.roi_us),
    );
}

fn render_worst_frame_attribution_table(out: &mut String, records: &[FrameRecord]) {
    let worst_total = records
        .iter()
        .max_by_key(|record| record.estimated_total_us);
    let worst_ccl = records.iter().max_by_key(|record| record.ccl_us);
    let worst_roi = records.iter().max_by_key(|record| record.roi_us);
    if worst_total.is_none() && worst_ccl.is_none() && worst_roi.is_none() {
        return;
    }
    out.push_str("\n## Worst Frame Attribution\n\n");
    out.push_str("| Kind | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Components |\n");
    out.push_str("| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |\n");
    render_worst_frame_attribution_row(out, "total", worst_total);
    render_worst_frame_attribution_row(out, "ccl", worst_ccl);
    render_worst_frame_attribution_row(out, "roi", worst_roi);
    out.push('\n');
}

fn render_worst_frame_attribution_row(out: &mut String, kind: &str, record: Option<&FrameRecord>) {
    let Some(record) = record else {
        return;
    };
    let runs = record.run_count.max(1);
    let percent_x100 = |value: usize| value.saturating_mul(10_000) / runs;
    let zero_quad_area_x100 =
        record.zero_quad_roi_area.saturating_mul(10_000) / record.merged_roi_area.max(1);
    let zero_quad_time_x100 =
        (record.zero_quad_roi_us.saturating_mul(10_000) / record.roi_us.max(1)) as usize;
    out.push_str(&format!(
        "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
        kind,
        record.frame,
        format_us(record.estimated_total_us),
        format_us(record.threshold_us),
        format_us(record.ccl_us),
        format_us(record.roi_us),
        record.run_count,
        format_percent_x100(percent_x100(record.zero_overlap_runs)),
        format_percent_x100(percent_x100(record.single_overlap_runs)),
        format_percent_x100(percent_x100(record.multi_overlap_runs)),
        record.pre_merge_rois,
        record.pre_merge_roi_area,
        record.merged_rois,
        record.merged_roi_area,
        record.merged_max_roi_area,
        record.zero_quad_rois,
        format_percent_x100(zero_quad_area_x100),
        format_percent_x100(zero_quad_time_x100),
        record.components
    ));
}

fn render_one_overlap_mix(out: &mut String, label: &str, record: Option<&FrameRecord>) {
    let Some(record) = record else {
        return;
    };
    out.push_str(&format!("\n## {label}\n\n"));
    out.push_str(
        "| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |\n",
    );
    out.push_str(
        "| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |\n",
    );
    let runs = record.run_count.max(1);
    let percent_x100 = |value: usize| value.saturating_mul(10_000) / runs;
    out.push_str(&format!(
        "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n\n",
        record.frame,
        format_us(record.estimated_total_us),
        format_us(record.ccl_us),
        format_us(record.roi_us),
        record.run_count,
        record.zero_overlap_runs,
        record.single_overlap_runs,
        record.multi_overlap_runs,
        format_percent_x100(percent_x100(record.zero_overlap_runs)),
        format_percent_x100(percent_x100(record.single_overlap_runs)),
        format_percent_x100(percent_x100(record.multi_overlap_runs)),
        record.pre_merge_rois,
        record.pre_merge_roi_area,
        record.merged_rois,
        record.merged_roi_area,
        record.merged_max_roi_area,
        record.roi_quads
    ));
}

fn render_roi_largest_frames(out: &mut String, records: &[FrameRecord]) {
    let mut sorted = records
        .iter()
        .copied()
        .filter(|record| record.roi_us >= record.threshold_us && record.roi_us >= record.ccl_us)
        .collect::<Vec<_>>();
    if sorted.is_empty() {
        return;
    }
    sorted.sort_by_key(|record| std::cmp::Reverse(record.roi_us));
    out.push_str("\n## ROI-Largest Frames\n\n");
    out.push_str("| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |\n");
    out.push_str("| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |\n");
    for record in sorted.iter().take(20) {
        let runs = record.run_count.max(1);
        let percent_x100 = |value: usize| value.saturating_mul(10_000) / runs;
        let avg_roi_area = record.merged_roi_area / record.merged_rois.max(1);
        let zero_quad_area_x100 =
            record.zero_quad_roi_area.saturating_mul(10_000) / record.merged_roi_area.max(1);
        let zero_quad_time_x100 =
            (record.zero_quad_roi_us.saturating_mul(10_000) / record.roi_us.max(1)) as usize;
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
            record.frame,
            format_us(record.estimated_total_us),
            format_us(record.threshold_us),
            format_us(record.ccl_us),
            format_us(record.roi_us),
            record.pre_merge_rois,
            record.pre_merge_roi_area,
            record.merged_rois,
            record.merged_roi_area,
            avg_roi_area,
            record.merged_max_roi_area,
            record.zero_quad_rois,
            format_percent_x100(zero_quad_area_x100),
            format_percent_x100(zero_quad_time_x100),
            record.roi_quads,
            record.components,
            record.run_count,
            format_percent_x100(percent_x100(record.zero_overlap_runs)),
            format_percent_x100(percent_x100(record.single_overlap_runs)),
            format_percent_x100(percent_x100(record.multi_overlap_runs))
        ));
    }
    out.push('\n');
}

fn render_worst_roi_area_breakdown(out: &mut String, records: &[FrameRecord]) {
    let Some(record) = records.iter().max_by_key(|record| record.roi_us) else {
        return;
    };
    out.push_str("\n## Worst ROI Frame Area Breakdown\n\n");
    out.push_str(&format!(
        "- frame: {}\n- roi_time: {}\n- merged_rois: {}\n- merged_roi_area: {}\n- largest_roi_area: {}\n\n",
        record.frame,
        format_us(record.roi_us),
        record.merged_rois,
        record.merged_roi_area,
        record.merged_max_roi_area
    ));
    out.push_str("| Rank | ROI Area | Share |\n");
    out.push_str("| ---: | ---: | ---: |\n");
    let total = record.merged_roi_area.max(1);
    for (index, area) in record
        .merged_top_roi_areas
        .iter()
        .copied()
        .filter(|area| *area != 0)
        .enumerate()
    {
        let share = area.saturating_mul(10_000) / total;
        out.push_str(&format!(
            "| {} | {} | {} |\n",
            index + 1,
            area,
            format_percent_x100(share)
        ));
    }
    out.push('\n');
}

fn render_worst_roi_timing_breakdown(out: &mut String, records: &[FrameRecord]) {
    let Some(record) = records.iter().max_by_key(|record| record.roi_us) else {
        return;
    };
    if record
        .top_roi_timings
        .iter()
        .all(|timing| timing.elapsed_us == 0 && timing.area == 0)
    {
        return;
    }
    out.push_str("\n## Worst ROI Frame Timing Breakdown\n\n");
    out.push_str(&format!(
        "- frame: {}\n- roi_time: {}\n- merged_rois: {}\n- merged_roi_area: {}\n\n",
        record.frame,
        format_us(record.roi_us),
        record.merged_rois,
        record.merged_roi_area
    ));
    out.push_str("| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |\n");
    out.push_str(
        "| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |\n",
    );
    let total_time = record.roi_us.max(1);
    let total_area = record.merged_roi_area.max(1);
    for (index, timing) in record
        .top_roi_timings
        .iter()
        .copied()
        .filter(|timing| timing.elapsed_us != 0 || timing.area != 0)
        .enumerate()
    {
        let time_share = timing
            .elapsed_us
            .saturating_mul(10_000)
            .saturating_div(total_time)
            .min(usize::MAX as u128) as usize;
        let area_share = timing.area.saturating_mul(10_000) / total_area;
        let density = if timing.area == 0 {
            0
        } else {
            timing.foreground_pixels.saturating_mul(10_000) / timing.area
        };
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
            index + 1,
            format_us(timing.elapsed_us),
            timing.area,
            timing.foreground_pixels,
            format_percent_x100(density),
            timing.foreground_runs,
            timing.boundary_edges,
            timing.empty_rows,
            timing.non_empty_rows,
            timing.quads,
            format_percent_x100(time_share),
            format_percent_x100(area_share)
        ));
    }
    out.push('\n');
}

fn render_roi_area_band_report(
    out: &mut String,
    bands: &[RoiAreaBandTotals; ROI_AREA_BANDS.len()],
) {
    if bands.iter().all(|band| band.rois == 0) {
        return;
    }
    out.push_str("\n## ROI Area Band Timing\n\n");
    out.push_str("| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |\n");
    out.push_str(
        "| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |\n",
    );
    let mut lower = 0usize;
    for (band, totals) in ROI_AREA_BANDS.iter().zip(bands.iter()) {
        let range = if band.max_area == usize::MAX {
            format!("{}+", lower)
        } else {
            format!("{}-{}", lower, band.max_area)
        };
        let avg_roi_time = if totals.rois == 0 {
            0
        } else {
            totals.elapsed_us / totals.rois as u128
        };
        let ns_per_px = if totals.area == 0 {
            0
        } else {
            totals.elapsed_us.saturating_mul(1_000) / totals.area as u128
        };
        let quads_per_roi_x100 = if totals.rois == 0 {
            0
        } else {
            totals.quads.saturating_mul(100) / totals.rois
        };
        let total_rows = totals.empty_rows.saturating_add(totals.non_empty_rows);
        let non_empty_percent = if total_rows == 0 {
            0
        } else {
            totals.non_empty_rows.saturating_mul(10_000) / total_rows
        };
        let density = if totals.area == 0 {
            0
        } else {
            totals.foreground_pixels.saturating_mul(10_000) / totals.area
        };
        let runs_per_roi_x100 = if totals.rois == 0 {
            0
        } else {
            totals.foreground_runs.saturating_mul(100) / totals.rois
        };
        let edges_per_roi_x100 = if totals.rois == 0 {
            0
        } else {
            totals.boundary_edges.saturating_mul(100) / totals.rois
        };
        let zero_quad_roi_share = if totals.rois == 0 {
            0
        } else {
            totals.zero_quad_rois.saturating_mul(10_000) / totals.rois
        };
        let zero_quad_time_share = if totals.elapsed_us == 0 {
            0
        } else {
            totals
                .zero_quad_elapsed_us
                .saturating_mul(10_000)
                .saturating_div(totals.elapsed_us)
                .min(usize::MAX as u128) as usize
        };
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
            band.name,
            range,
            totals.rois,
            totals.zero_quad_rois,
            format_percent_x100(zero_quad_roi_share),
            format_us(totals.zero_quad_elapsed_us),
            format_percent_x100(zero_quad_time_share),
            totals.nonzero_quad_rois,
            format_us(totals.nonzero_quad_elapsed_us),
            totals.empty_rows,
            totals.non_empty_rows,
            format_percent_x100(non_empty_percent),
            totals.foreground_pixels,
            format_percent_x100(density),
            totals.foreground_runs,
            format_decimal_x100(runs_per_roi_x100),
            totals.boundary_edges,
            format_decimal_x100(edges_per_roi_x100),
            totals.area,
            totals.quads,
            format_us(totals.elapsed_us),
            format_us(avg_roi_time),
            ns_per_px,
            format_decimal_x100(quads_per_roi_x100)
        ));
        lower = band.max_area.saturating_add(1);
    }
    out.push('\n');
}

fn render_zero_quad_roi_timing_report(
    out: &mut String,
    top_zero_quad_rois: &[RoiTimingRecord; TOP_ROI_TIMING_COUNT],
    bands: &[RoiAreaBandTotals; ROI_AREA_BANDS.len()],
) {
    let total_zero_quad_time = bands
        .iter()
        .map(|band| band.zero_quad_elapsed_us)
        .sum::<u128>();
    if total_zero_quad_time == 0
        || top_zero_quad_rois
            .iter()
            .all(|timing| timing.elapsed_us == 0 && timing.area == 0)
    {
        return;
    }
    out.push_str("\n## Top Zero-Quad ROI Timing\n\n");
    out.push_str("- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.\n\n");
    out.push_str("| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |\n");
    out.push_str(
        "| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |\n",
    );
    let mut cumulative = 0u128;
    for (index, timing) in top_zero_quad_rois
        .iter()
        .copied()
        .filter(|timing| timing.elapsed_us != 0 || timing.area != 0)
        .enumerate()
    {
        cumulative = cumulative.saturating_add(timing.elapsed_us);
        let density = if timing.area == 0 {
            0
        } else {
            timing.foreground_pixels.saturating_mul(10_000) / timing.area
        };
        let time_share = timing
            .elapsed_us
            .saturating_mul(10_000)
            .saturating_div(total_zero_quad_time)
            .min(usize::MAX as u128) as usize;
        let cumulative_share = cumulative
            .saturating_mul(10_000)
            .saturating_div(total_zero_quad_time)
            .min(usize::MAX as u128) as usize;
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
            index + 1,
            format_us(timing.elapsed_us),
            timing.area,
            timing.foreground_pixels,
            format_percent_x100(density),
            timing.foreground_runs,
            timing.boundary_edges,
            timing.empty_rows,
            timing.non_empty_rows,
            format_percent_x100(time_share),
            format_percent_x100(cumulative_share)
        ));
    }
    out.push('\n');
}

fn render_zero_quad_frame_report(out: &mut String, records: &[FrameRecord]) {
    let mut sorted = records
        .iter()
        .copied()
        .filter(|record| record.zero_quad_rois != 0 || record.zero_quad_roi_us != 0)
        .collect::<Vec<_>>();
    if sorted.is_empty() {
        return;
    }
    sorted.sort_unstable_by(|a, b| {
        b.zero_quad_roi_us
            .cmp(&a.zero_quad_roi_us)
            .then_with(|| b.roi_us.cmp(&a.roi_us))
    });
    out.push_str("\n## Top Frames By Zero-Quad ROI Time\n\n");
    out.push_str("- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.\n\n");
    out.push_str("| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |\n");
    out.push_str(
        "| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |\n",
    );
    for (index, record) in sorted.into_iter().take(12).enumerate() {
        let zero_time_share = if record.roi_us == 0 {
            0
        } else {
            record
                .zero_quad_roi_us
                .saturating_mul(10_000)
                .saturating_div(record.roi_us)
                .min(usize::MAX as u128) as usize
        };
        let zero_area_share = if record.merged_roi_area == 0 {
            0
        } else {
            record.zero_quad_roi_area.saturating_mul(10_000) / record.merged_roi_area
        };
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
            index + 1,
            record.frame,
            format_us(record.estimated_total_us),
            format_us(record.roi_us),
            format_us(record.zero_quad_roi_us),
            format_percent_x100(zero_time_share),
            record.zero_quad_roi_area,
            format_percent_x100(zero_area_share),
            record.zero_quad_rois,
            record.merged_rois,
            record.merged_roi_area,
            record.roi_quads
        ));
    }
    out.push('\n');
}

fn render_zero_quad_frame_histogram_report(out: &mut String, records: &[FrameRecord]) {
    let mut sorted = records
        .iter()
        .copied()
        .filter(|record| record.zero_quad_rois != 0 || record.zero_quad_roi_us != 0)
        .collect::<Vec<_>>();
    if sorted.is_empty() {
        return;
    }
    sorted.sort_unstable_by(|a, b| {
        b.zero_quad_roi_us
            .cmp(&a.zero_quad_roi_us)
            .then_with(|| b.roi_us.cmp(&a.roi_us))
    });
    out.push_str("\n## Worst Zero-Quad Frame ROI Size Mix\n\n");
    out.push_str("- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.\n\n");
    out.push_str("| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |\n");
    out.push_str("| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |\n");
    for (index, record) in sorted
        .into_iter()
        .take(ZERO_QUAD_FRAME_HISTOGRAM_COUNT)
        .enumerate()
    {
        let dominant_index = record
            .zero_quad_area_bands
            .iter()
            .enumerate()
            .max_by_key(|(_, count)| *count)
            .map(|(index, _)| index)
            .unwrap_or(0);
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
            index + 1,
            record.frame,
            format_us(record.zero_quad_roi_us),
            record.zero_quad_rois,
            record.zero_quad_roi_area,
            record.zero_quad_area_bands[0],
            record.zero_quad_area_bands[1],
            record.zero_quad_area_bands[2],
            ROI_AREA_BANDS[dominant_index].name
        ));
    }
    out.push('\n');
}

fn render_zero_quad_roi_count_report(out: &mut String, records: &[FrameRecord]) {
    let mut buckets = [
        RoiCountBucket::new("1-3", 1, 3),
        RoiCountBucket::new("4-7", 4, 7),
        RoiCountBucket::new("8-11", 8, 11),
        RoiCountBucket::new("12+", 12, usize::MAX),
    ];
    for record in records
        .iter()
        .copied()
        .filter(|record| record.zero_quad_rois != 0)
    {
        if let Some(bucket) = buckets
            .iter_mut()
            .find(|bucket| bucket.includes(record.zero_quad_rois))
        {
            bucket.frames = bucket.frames.saturating_add(1);
            bucket.zero_quad_rois = bucket.zero_quad_rois.saturating_add(record.zero_quad_rois);
            bucket.zero_quad_area = bucket
                .zero_quad_area
                .saturating_add(record.zero_quad_roi_area);
            bucket.zero_quad_us = bucket.zero_quad_us.saturating_add(record.zero_quad_roi_us);
            bucket.max_frame_us = bucket.max_frame_us.max(record.zero_quad_roi_us);
        }
    }
    if buckets.iter().all(|bucket| bucket.frames == 0) {
        return;
    }
    out.push_str("\n## Zero-Quad ROI Count Cost\n\n");
    out.push_str("- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.\n\n");
    out.push_str("| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |\n");
    out.push_str("| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |\n");
    for bucket in buckets.iter().filter(|bucket| bucket.frames != 0) {
        let avg_frame_us = bucket.zero_quad_us / bucket.frames as u128;
        let avg_roi_us = bucket.zero_quad_us / bucket.zero_quad_rois.max(1) as u128;
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} |\n",
            bucket.name,
            bucket.frames,
            bucket.zero_quad_rois,
            bucket.zero_quad_area,
            format_us(bucket.zero_quad_us),
            format_us(avg_frame_us),
            format_us(avg_roi_us),
            format_us(bucket.max_frame_us)
        ));
    }
    out.push('\n');
}

fn render_zero_quad_contour_substage_report(out: &mut String, stats: &Stats) {
    if stats.zero_quad_contour_background.values.is_empty()
        && stats.zero_quad_contour_label_setup.values.is_empty()
        && stats.zero_quad_contour_raster_follow.values.is_empty()
        && stats.zero_quad_contour_filter.values.is_empty()
    {
        return;
    }
    out.push_str("\n## Zero-Quad Contour Substages\n\n");
    out.push_str("- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.\n");
    out.push_str("- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.\n\n");
    out.push_str("| Substage | Avg | P50 | P95 | Max | Total |\n");
    out.push_str("| --- | ---: | ---: | ---: | ---: | ---: |\n");
    render_stage_total_row(out, "background", &stats.zero_quad_contour_background);
    render_stage_total_row(
        out,
        "background_clear",
        &stats.zero_quad_contour_background_clear,
    );
    render_stage_total_row(
        out,
        "background_scan",
        &stats.zero_quad_contour_background_scan,
    );
    render_stage_total_row(out, "label_setup", &stats.zero_quad_contour_label_setup);
    render_stage_total_row(out, "raster_follow", &stats.zero_quad_contour_raster_follow);
    render_stage_total_row(out, "quad_filter", &stats.zero_quad_contour_filter);
    out.push('\n');
}

fn render_stage_total_row(out: &mut String, name: &str, stats: &StageStats) {
    let summary = DurationSummary::from_ns(&stats.values);
    let total = stats.values.iter().copied().sum::<u128>();
    out.push_str(&format!(
        "| {} | {} | {} | {} | {} | {} |\n",
        name,
        format_ns(summary.avg),
        format_ns(summary.p50),
        format_ns(summary.p95),
        format_ns(summary.max),
        format_ns(total)
    ));
}

struct RoiCountBucket {
    name: &'static str,
    min: usize,
    max: usize,
    frames: usize,
    zero_quad_rois: usize,
    zero_quad_area: usize,
    zero_quad_us: u128,
    max_frame_us: u128,
}

impl RoiCountBucket {
    const fn new(name: &'static str, min: usize, max: usize) -> Self {
        Self {
            name,
            min,
            max,
            frames: 0,
            zero_quad_rois: 0,
            zero_quad_area: 0,
            zero_quad_us: 0,
            max_frame_us: 0,
        }
    }

    fn includes(&self, value: usize) -> bool {
        value >= self.min && value <= self.max
    }
}

fn render_roi_quad_correlation_report(out: &mut String, stats: &RoiQuadCorrelationStats) {
    if stats.samples == 0 {
        return;
    }
    out.push_str("\n## ROI Quad Correlation\n\n");
    out.push_str("- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.\n\n");
    out.push_str("| Signal | Correlation |\n");
    out.push_str("| --- | ---: |\n");
    out.push_str(&format!(
        "| ROI area | {} |\n",
        format_correlation(stats.correlation(stats.area))
    ));
    out.push_str(&format!(
        "| Foreground runs | {} |\n",
        format_correlation(stats.correlation(stats.foreground_runs))
    ));
    out.push_str(&format!(
        "| Boundary edges | {} |\n",
        format_correlation(stats.correlation(stats.boundary_edges))
    ));
    out.push_str(&format!(
        "| ROI time | {} |\n",
        format_correlation(stats.correlation(stats.elapsed_us))
    ));
    out.push('\n');
}

fn render_aggregate_under_stage_targets(out: &mut String, records: &[FrameRecord]) {
    let mut sorted = records
        .iter()
        .copied()
        .filter(|record| {
            record.estimated_total_us > TOTAL_TARGET_US
                && matches!(
                    classify_tail_cause(record),
                    TailCause::AggregateUnderStageTargets
                )
        })
        .collect::<Vec<_>>();
    if sorted.is_empty() {
        return;
    }
    sorted.sort_by_key(|record| record.total_slack_us);
    out.push_str("\n## Aggregate Under-Stage-Target Frames\n\n");
    out.push_str("| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |\n");
    out.push_str(
        "| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |\n",
    );
    for record in sorted.iter().take(12) {
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
            record.frame,
            format_us(record.estimated_total_us),
            format_us(record.total_slack_us.unsigned_abs()),
            format_us(record.threshold_us),
            format_us(record.ccl_us),
            format_us(record.roi_us),
            format_signed_us(record.mask_slack_us),
            format_signed_us(record.ccl_slack_us),
            format_signed_us(record.roi_slack_us),
            record.run_count,
            record.merged_rois,
            record.merged_roi_area
        ));
    }
    out.push('\n');
}

fn render_required_reduction_summary(out: &mut String, records: &[FrameRecord]) {
    let over_target = records
        .iter()
        .filter(|record| record.estimated_total_us > TOTAL_TARGET_US)
        .copied()
        .collect::<Vec<_>>();
    if over_target.is_empty() {
        return;
    }
    let mut total_over = CountStats::default();
    let mut mask_excess = CountStats::default();
    let mut ccl_excess = CountStats::default();
    let mut roi_excess = CountStats::default();
    let mut best_single_stage = RequiredReductionCounts::default();
    for record in over_target {
        let total_excess = record.estimated_total_us.saturating_sub(TOTAL_TARGET_US) as usize;
        total_over.push(total_excess);
        let mask_need = record.threshold_us.saturating_sub(MASK_TARGET_US) as usize;
        let ccl_need = record.ccl_us.saturating_sub(CCL_TARGET_US) as usize;
        let roi_need = record.roi_us.saturating_sub(ROI_TARGET_US) as usize;
        mask_excess.push(mask_need);
        ccl_excess.push(ccl_need);
        roi_excess.push(roi_need);
        best_single_stage.push(record);
    }
    out.push_str("\n## Required Reduction Summary\n\n");
    out.push_str("| Metric | Min | Avg | Max |\n");
    out.push_str("| --- | ---: | ---: | ---: |\n");
    out.push_str(&total_over.row("total_over_3ms_us"));
    out.push_str(&mask_excess.row("mask_excess_over_stage_target_us"));
    out.push_str(&ccl_excess.row("ccl_excess_over_stage_target_us"));
    out.push_str(&roi_excess.row("roi_excess_over_stage_target_us"));
    out.push('\n');
    out.push_str("| Best Single Stage To Reduce | Frames Over 3 ms |\n");
    out.push_str("| --- | ---: |\n");
    out.push_str(&format!("| mask | {} |\n", best_single_stage.mask));
    out.push_str(&format!("| ccl | {} |\n", best_single_stage.ccl));
    out.push_str(&format!("| roi | {} |\n\n", best_single_stage.roi));
}

fn render_worst_frames<F>(out: &mut String, label: &str, records: &[FrameRecord], key: F)
where
    F: Fn(&FrameRecord) -> usize,
{
    let mut sorted = records.to_vec();
    sorted.sort_by_key(|record| std::cmp::Reverse(key(record)));
    out.push_str(&format!("### Top Frames By `{label}`\n\n"));
    out.push_str("| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |\n");
    out.push_str(
        "| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |\n",
    );
    for record in sorted.iter().take(20) {
        let zero_quad_area_x100 =
            record.zero_quad_roi_area.saturating_mul(10_000) / record.merged_roi_area.max(1);
        let zero_quad_time_x100 =
            (record.zero_quad_roi_us.saturating_mul(10_000) / record.roi_us.max(1)) as usize;
        out.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
            record.frame,
            format_us(record.estimated_total_us),
            classify_tail_cause(record).label(),
            format_us(record.threshold_us),
            format_us(record.ccl_us),
            format_us(record.roi_us),
            format_signed_us(record.total_slack_us),
            format_signed_us(record.mask_slack_us),
            format_signed_us(record.ccl_slack_us),
            format_signed_us(record.roi_slack_us),
            record.components,
            record.prefiltered,
            record.merged_rois,
            record.merged_roi_area,
            record.zero_quad_rois,
            format_percent_x100(zero_quad_area_x100),
            format_percent_x100(zero_quad_time_x100),
            record.roi_quads,
            record.detections,
            record.run_count,
            record.zero_overlap_runs,
            record.single_overlap_runs,
            record.multi_overlap_runs,
            record.previous_index_advances,
            record.overlap_scan_iterations,
            record.root_finds,
            record.root_canonical_hits,
            record.root_full_walks,
            record.union_attempts,
            record.parent_rewrites
        ));
    }
    out.push('\n');
}

const TOTAL_TARGET_US: u128 = 3_000;
const MASK_TARGET_US: u128 = 1_100;
const CCL_TARGET_US: u128 = 1_350;
const ROI_TARGET_US: u128 = 1_000;
const ROI_TAIL_HIGH_ZERO_QUAD_TIME_X100: usize = 7_500;
const ROI_TAIL_LARGE_AREA_PIXELS: usize = 40_000;

#[derive(Clone, Copy, PartialEq, Eq)]
enum TailCause {
    OnTarget,
    MaskBound,
    CclBound,
    RoiBound,
    Mixed,
    AggregateUnderStageTargets,
}

impl TailCause {
    fn label(self) -> &'static str {
        match self {
            Self::OnTarget => "on_target",
            Self::MaskBound => "mask_bound",
            Self::CclBound => "ccl_bound",
            Self::RoiBound => "roi_bound",
            Self::Mixed => "mixed",
            Self::AggregateUnderStageTargets => "aggregate_under_stage_targets",
        }
    }
}

#[derive(Default)]
struct TailCauseCounts {
    mask_bound: usize,
    ccl_bound: usize,
    roi_bound: usize,
    mixed: usize,
    aggregate_under_stage_targets: usize,
}

impl TailCauseCounts {
    fn push(&mut self, cause: TailCause) {
        match cause {
            TailCause::OnTarget => {}
            TailCause::MaskBound => self.mask_bound += 1,
            TailCause::CclBound => self.ccl_bound += 1,
            TailCause::RoiBound => self.roi_bound += 1,
            TailCause::Mixed => self.mixed += 1,
            TailCause::AggregateUnderStageTargets => self.aggregate_under_stage_targets += 1,
        }
    }

    fn total(&self) -> usize {
        self.mask_bound
            .saturating_add(self.ccl_bound)
            .saturating_add(self.roi_bound)
            .saturating_add(self.mixed)
            .saturating_add(self.aggregate_under_stage_targets)
    }
}

#[derive(Default)]
struct TailCombinationCounts {
    mask: usize,
    ccl: usize,
    roi: usize,
    mask_ccl: usize,
    mask_roi: usize,
    ccl_roi: usize,
    mask_ccl_roi: usize,
    aggregate_under_stage_targets: usize,
}

impl TailCombinationCounts {
    fn push(&mut self, record: &FrameRecord) {
        let mask = record.threshold_us > MASK_TARGET_US;
        let ccl = record.ccl_us > CCL_TARGET_US;
        let roi = record.roi_us > ROI_TARGET_US;
        match (mask, ccl, roi) {
            (false, false, false) => self.aggregate_under_stage_targets += 1,
            (true, false, false) => self.mask += 1,
            (false, true, false) => self.ccl += 1,
            (false, false, true) => self.roi += 1,
            (true, true, false) => self.mask_ccl += 1,
            (true, false, true) => self.mask_roi += 1,
            (false, true, true) => self.ccl_roi += 1,
            (true, true, true) => self.mask_ccl_roi += 1,
        }
    }
}

#[derive(Default)]
struct RequiredReductionCounts {
    mask: usize,
    ccl: usize,
    roi: usize,
}

impl RequiredReductionCounts {
    fn push(&mut self, record: FrameRecord) {
        let mask_slack = record.mask_slack_us;
        let ccl_slack = record.ccl_slack_us;
        let roi_slack = record.roi_slack_us;
        if mask_slack <= ccl_slack && mask_slack <= roi_slack {
            self.mask += 1;
        } else if ccl_slack <= roi_slack {
            self.ccl += 1;
        } else {
            self.roi += 1;
        }
    }
}

fn classify_tail_cause(record: &FrameRecord) -> TailCause {
    if record.estimated_total_us <= TOTAL_TARGET_US {
        return TailCause::OnTarget;
    }
    let mask = record.threshold_us > MASK_TARGET_US;
    let ccl = record.ccl_us > CCL_TARGET_US;
    let roi = record.roi_us > ROI_TARGET_US;
    match (mask as u8) + (ccl as u8) + (roi as u8) {
        0 => TailCause::AggregateUnderStageTargets,
        1 if mask => TailCause::MaskBound,
        1 if ccl => TailCause::CclBound,
        1 if roi => TailCause::RoiBound,
        _ => TailCause::Mixed,
    }
}

impl RoiCcl {
    fn label(self) -> &'static str {
        match self {
            Self::RunLength => "run_length",
            Self::RunLengthBanded => "run_length_banded",
            Self::Block2x2 => "block2x2",
            Self::BlockDecisionTree => "block_decision_tree",
        }
    }
}

impl MaskMode {
    fn label(self) -> &'static str {
        match self {
            Self::AdaptiveMean => "adaptive_mean",
            Self::BoxLocalHighPass => "box_local_high_pass",
            Self::FixedDark => "fixed_dark",
            Self::GradientEdge => "gradient_edge",
        }
    }
}

impl BinaryPath {
    fn label(self) -> &'static str {
        match self {
            Self::Mask => "mask",
            Self::Runs => "runs",
            Self::CompactRuns => "compact_runs",
            Self::BitMask => "bitmask",
            Self::MaskCompactRuns => "mask_compact_runs",
        }
    }
}

impl RoiReportMode {
    fn label(self) -> &'static str {
        match self {
            Self::FastNoReport => "fast_no_report",
            Self::Reported => "reported",
        }
    }
}

fn component_score(component: eidos_mask::Component) -> u64 {
    let width = component.width() as u64;
    let height = component.height() as u64;
    let bbox_area = width.saturating_mul(height).max(1);
    let extent = (component.area as u64).saturating_mul(100) / bbox_area;
    let square_score = 100u64.saturating_sub(width.max(height).saturating_sub(width.min(height)));
    (component.area as u64)
        .saturating_add(extent.saturating_mul(16))
        .saturating_add(square_score.saturating_mul(8))
}

fn total_roi_area(rois: &[FrameRoi]) -> usize {
    rois.iter().copied().map(roi_area).sum()
}

fn max_roi_area(rois: &[FrameRoi]) -> usize {
    rois.iter().copied().map(roi_area).max().unwrap_or(0)
}

fn top_roi_areas(rois: &[FrameRoi]) -> [usize; TOP_ROI_AREA_COUNT] {
    let mut top = [0usize; TOP_ROI_AREA_COUNT];
    for area in rois.iter().copied().map(roi_area) {
        if area <= top[TOP_ROI_AREA_COUNT - 1] {
            continue;
        }
        let mut index = TOP_ROI_AREA_COUNT - 1;
        while index > 0 && area > top[index - 1] {
            top[index] = top[index - 1];
            index -= 1;
        }
        top[index] = area;
    }
    top
}

fn insert_top_roi_timing(top: &mut [RoiTimingRecord; TOP_ROI_TIMING_COUNT], item: RoiTimingRecord) {
    if item.elapsed_us <= top[TOP_ROI_TIMING_COUNT - 1].elapsed_us {
        return;
    }
    let mut index = TOP_ROI_TIMING_COUNT - 1;
    while index > 0 && item.elapsed_us > top[index - 1].elapsed_us {
        top[index] = top[index - 1];
        index -= 1;
    }
    top[index] = item;
}

fn add_roi_area_count(bands: &mut [usize; ROI_AREA_BANDS.len()], area: usize) {
    let index = ROI_AREA_BANDS
        .iter()
        .position(|band| area <= band.max_area)
        .unwrap_or(ROI_AREA_BANDS.len() - 1);
    bands[index] = bands[index].saturating_add(1);
}

fn add_roi_area_band_sample(
    bands: &mut [RoiAreaBandTotals; ROI_AREA_BANDS.len()],
    sample: RoiTimingRecord,
) {
    let index = ROI_AREA_BANDS
        .iter()
        .position(|band| sample.area <= band.max_area)
        .unwrap_or(ROI_AREA_BANDS.len() - 1);
    let band = &mut bands[index];
    band.rois = band.rois.saturating_add(1);
    band.area = band.area.saturating_add(sample.area);
    band.quads = band.quads.saturating_add(sample.quads);
    if sample.quads == 0 {
        band.zero_quad_rois = band.zero_quad_rois.saturating_add(1);
        band.zero_quad_elapsed_us = band.zero_quad_elapsed_us.saturating_add(sample.elapsed_us);
        band.zero_quad_background_us = band
            .zero_quad_background_us
            .saturating_add(sample.contour_background_us);
        band.zero_quad_background_clear_us = band
            .zero_quad_background_clear_us
            .saturating_add(sample.contour_background_clear_us);
        band.zero_quad_background_scan_us = band
            .zero_quad_background_scan_us
            .saturating_add(sample.contour_background_scan_us);
        band.zero_quad_label_setup_us = band
            .zero_quad_label_setup_us
            .saturating_add(sample.contour_label_setup_us);
        band.zero_quad_raster_follow_us = band
            .zero_quad_raster_follow_us
            .saturating_add(sample.contour_raster_follow_us);
        band.zero_quad_filter_us = band
            .zero_quad_filter_us
            .saturating_add(sample.contour_filter_us);
    } else {
        band.nonzero_quad_rois = band.nonzero_quad_rois.saturating_add(1);
        band.nonzero_quad_elapsed_us = band
            .nonzero_quad_elapsed_us
            .saturating_add(sample.elapsed_us);
    }
    band.empty_rows = band.empty_rows.saturating_add(sample.empty_rows);
    band.non_empty_rows = band.non_empty_rows.saturating_add(sample.non_empty_rows);
    band.foreground_pixels = band
        .foreground_pixels
        .saturating_add(sample.foreground_pixels);
    band.foreground_runs = band.foreground_runs.saturating_add(sample.foreground_runs);
    band.boundary_edges = band.boundary_edges.saturating_add(sample.boundary_edges);
    band.elapsed_us = band.elapsed_us.saturating_add(sample.elapsed_us);
}

impl RoiQuadCorrelationStats {
    fn push(&mut self, sample: RoiTimingRecord) {
        let quads = sample.quads as f64;
        self.samples = self.samples.saturating_add(1);
        self.sum_quads += quads;
        self.sum_quads_sq += quads * quads;
        self.area.push(sample.area as f64, quads);
        self.foreground_runs
            .push(sample.foreground_runs as f64, quads);
        self.boundary_edges
            .push(sample.boundary_edges as f64, quads);
        self.elapsed_us.push(sample.elapsed_us as f64, quads);
    }

    fn correlation(self, accumulator: CorrelationAccumulator) -> Option<f64> {
        let n = self.samples as f64;
        if n < 2.0 {
            return None;
        }
        let numerator = n.mul_add(
            accumulator.sum_x_quads,
            -(accumulator.sum_x * self.sum_quads),
        );
        let x_variance = n.mul_add(
            accumulator.sum_x_sq,
            -(accumulator.sum_x * accumulator.sum_x),
        );
        let y_variance = n.mul_add(self.sum_quads_sq, -(self.sum_quads * self.sum_quads));
        if x_variance <= 0.0 || y_variance <= 0.0 {
            return None;
        }
        Some(numerator / (x_variance.sqrt() * y_variance.sqrt()))
    }
}

impl CorrelationAccumulator {
    fn push(&mut self, x: f64, quads: f64) {
        self.sum_x += x;
        self.sum_x_sq += x * x;
        self.sum_x_quads += x * quads;
    }
}

fn roi_area(roi: FrameRoi) -> usize {
    (roi.width as usize).saturating_mul(roi.height as usize)
}

fn split_single_full_rescue_roi_if_requested(args: Args, rois: &mut Vec<FrameRoi>) {
    if !args.weak_rescue_split_full_roi || rois.len() != 1 {
        return;
    }
    let roi = rois[0];
    if roi_area(roi) < args.weak_rescue_split_full_roi_min_area {
        return;
    }
    let frame_like_width = (args.width as u32).saturating_mul(3) / 4;
    let frame_like_height = (args.height as u32).saturating_mul(3) / 4;
    if roi.width < frame_like_width || roi.height < frame_like_height {
        return;
    }

    if args.weak_rescue_split_full_roi_tile_width > 0
        && args.weak_rescue_split_full_roi_tile_height > 0
    {
        split_large_rescue_roi_into_grid(args, roi, rois);
        return;
    }

    let overlap = args.weak_rescue_split_full_roi_overlap.min(roi.width / 2);
    if overlap == 0 || roi.width < 2 {
        return;
    }
    let mid = roi.x.saturating_add(roi.width / 2);
    let left_end = mid
        .saturating_add(overlap / 2)
        .min(roi.x.saturating_add(roi.width));
    let right_start = mid.saturating_sub((overlap + 1) / 2).max(roi.x);
    if left_end <= roi.x || right_start >= roi.x.saturating_add(roi.width) {
        return;
    }

    rois.clear();
    rois.push(FrameRoi {
        x: roi.x,
        y: roi.y,
        width: left_end.saturating_sub(roi.x),
        height: roi.height,
    });
    rois.push(FrameRoi {
        x: right_start,
        y: roi.y,
        width: roi.x.saturating_add(roi.width).saturating_sub(right_start),
        height: roi.height,
    });
}

fn split_large_rescue_roi_into_grid(args: Args, roi: FrameRoi, rois: &mut Vec<FrameRoi>) {
    let tile_w = args
        .weak_rescue_split_full_roi_tile_width
        .max(1)
        .min(roi.width);
    let tile_h = args
        .weak_rescue_split_full_roi_tile_height
        .max(1)
        .min(roi.height);
    if tile_w >= roi.width && tile_h >= roi.height {
        return;
    }

    let overlap_x = args
        .weak_rescue_split_full_roi_overlap
        .min(tile_w.saturating_sub(1));
    let overlap_y = args
        .weak_rescue_split_full_roi_overlap
        .min(tile_h.saturating_sub(1));
    let step_x = tile_w.saturating_sub(overlap_x).max(1);
    let step_y = tile_h.saturating_sub(overlap_y).max(1);
    let roi_x_end = roi.x.saturating_add(roi.width);
    let roi_y_end = roi.y.saturating_add(roi.height);

    rois.clear();
    let mut y = roi.y;
    loop {
        let mut tile_y = y;
        if tile_y.saturating_add(tile_h) > roi_y_end {
            tile_y = roi_y_end.saturating_sub(tile_h);
        }

        let mut x = roi.x;
        loop {
            let mut tile_x = x;
            if tile_x.saturating_add(tile_w) > roi_x_end {
                tile_x = roi_x_end.saturating_sub(tile_w);
            }
            let next = FrameRoi {
                x: tile_x,
                y: tile_y,
                width: tile_w,
                height: tile_h,
            };
            if rois.last().copied() != Some(next) {
                rois.push(next);
            }

            if x.saturating_add(tile_w) >= roi_x_end {
                break;
            }
            x = x.saturating_add(step_x);
        }

        if y.saturating_add(tile_h) >= roi_y_end {
            break;
        }
        y = y.saturating_add(step_y);
    }
}

fn trim_frame_like_weak_rescue_rois_from_compact_runs(
    args: Args,
    bands: &[CompactHighPassRunBand],
    band_count: usize,
    rois: &mut [FrameRoi],
) {
    if !args.weak_rescue_trim_frame_rois {
        return;
    }
    let frame_like_width = (args.width as u32).saturating_mul(3) / 4;
    let frame_like_height = (args.height as u32).saturating_mul(3) / 4;
    let band_count = band_count.min(bands.len());
    for roi in rois.iter_mut() {
        if roi.width < frame_like_width
            || roi.height < frame_like_height
            || roi_area(*roi) < args.weak_rescue_split_full_roi_min_area
        {
            continue;
        }
        let trimmed = if args.weak_rescue_trim_edge_rois {
            edge_compact_run_roi_bounds(args, bands, band_count, *roi)
        } else {
            dense_compact_run_roi_bounds(args, bands, band_count, *roi)
        };
        let Some(trimmed) = trimmed else {
            continue;
        };
        if roi_area(trimmed).saturating_mul(100) <= roi_area(*roi).saturating_mul(92) {
            *roi = trimmed;
        }
    }
}

fn dense_compact_run_roi_bounds(
    args: Args,
    bands: &[CompactHighPassRunBand],
    band_count: usize,
    roi: FrameRoi,
) -> Option<FrameRoi> {
    let width = roi.width as usize;
    let height = roi.height as usize;
    if width == 0 || height == 0 {
        return None;
    }
    let mut row_counts = vec![0u32; height];
    let mut col_delta = vec![0i32; width + 1];
    let roi_x0 = roi.x as usize;
    let roi_y0 = roi.y as usize;
    let roi_x1 = roi_x0.saturating_add(width);
    let roi_y1 = roi_y0.saturating_add(height);

    for (_, runs, row_start) in bands.iter().take(band_count) {
        let band_y0 = *row_start;
        let band_y1 = band_y0.saturating_add(runs.height() as usize);
        if band_y1 <= roi_y0 || band_y0 >= roi_y1 {
            continue;
        }
        let local_y0 = roi_y0.saturating_sub(band_y0);
        let local_y1 = roi_y1.min(band_y1).saturating_sub(band_y0);
        let row_offsets = runs.row_offsets();
        let all_runs = runs.runs();
        for local_y in local_y0..local_y1 {
            let global_y = band_y0 + local_y;
            let row_index = global_y - roi_y0;
            let start = row_offsets[local_y];
            let end = row_offsets[local_y + 1];
            for run in &all_runs[start..end] {
                let x0 = (run.start_x as usize).max(roi_x0);
                let x1 = (run.end_x as usize).min(roi_x1);
                if x0 >= x1 {
                    continue;
                }
                let local_x0 = x0 - roi_x0;
                let local_x1 = x1 - roi_x0;
                row_counts[row_index] =
                    row_counts[row_index].saturating_add((local_x1 - local_x0) as u32);
                col_delta[local_x0] = col_delta[local_x0].saturating_add(1);
                col_delta[local_x1] = col_delta[local_x1].saturating_sub(1);
            }
        }
    }

    let row_threshold = ((width as u128)
        .saturating_mul(args.weak_rescue_trim_row_density_x1000 as u128)
        / 1000)
        .max(1) as u32;
    let col_threshold = ((height as u128)
        .saturating_mul(args.weak_rescue_trim_col_density_x1000 as u128)
        / 1000)
        .max(1) as i32;
    let y0 = row_counts
        .iter()
        .position(|count| *count >= row_threshold)?;
    let y1 = row_counts
        .iter()
        .rposition(|count| *count >= row_threshold)?
        .saturating_add(1);

    let mut active = 0i32;
    let mut x0 = None;
    let mut x1 = None;
    for (x, delta) in col_delta.iter().take(width).enumerate() {
        active = active.saturating_add(*delta);
        if active >= col_threshold {
            if x0.is_none() {
                x0 = Some(x);
            }
            x1 = Some(x + 1);
        }
    }
    let x0 = x0?;
    let x1 = x1?;
    if x1 <= x0 || y1 <= y0 {
        return None;
    }

    let pad = args.weak_rescue_trim_pad;
    Some(expand_roi(
        FrameRoi {
            x: roi.x.saturating_add(x0 as u32),
            y: roi.y.saturating_add(y0 as u32),
            width: (x1 - x0) as u32,
            height: (y1 - y0) as u32,
        },
        pad,
        args,
    ))
}

fn edge_compact_run_roi_bounds(
    args: Args,
    bands: &[CompactHighPassRunBand],
    band_count: usize,
    roi: FrameRoi,
) -> Option<FrameRoi> {
    let width = roi.width as usize;
    let height = roi.height as usize;
    if width == 0 || height == 0 {
        return None;
    }
    let mut row_edges = vec![0u32; height];
    let mut col_edges = vec![0u32; width];
    let roi_x0 = roi.x as usize;
    let roi_y0 = roi.y as usize;
    let roi_x1 = roi_x0.saturating_add(width);
    let roi_y1 = roi_y0.saturating_add(height);

    for (_, runs, row_start) in bands.iter().take(band_count) {
        let band_y0 = *row_start;
        let band_y1 = band_y0.saturating_add(runs.height() as usize);
        if band_y1 <= roi_y0 || band_y0 >= roi_y1 {
            continue;
        }
        let local_y0 = roi_y0.saturating_sub(band_y0);
        let local_y1 = roi_y1.min(band_y1).saturating_sub(band_y0);
        let row_offsets = runs.row_offsets();
        let all_runs = runs.runs();
        for local_y in local_y0..local_y1 {
            let global_y = band_y0 + local_y;
            let row_index = global_y - roi_y0;
            let start = row_offsets[local_y];
            let end = row_offsets[local_y + 1];
            for run in &all_runs[start..end] {
                let x0 = (run.start_x as usize).max(roi_x0);
                let x1 = (run.end_x as usize).min(roi_x1);
                if x0 >= x1 {
                    continue;
                }
                let local_x0 = x0 - roi_x0;
                let local_x1 = x1 - roi_x0;
                row_edges[row_index] = row_edges[row_index].saturating_add(2);
                col_edges[local_x0] = col_edges[local_x0].saturating_add(1);
                if local_x1 < width {
                    col_edges[local_x1] = col_edges[local_x1].saturating_add(1);
                } else if width > 0 {
                    col_edges[width - 1] = col_edges[width - 1].saturating_add(1);
                }
            }
        }
    }

    let row_threshold = args.weak_rescue_trim_row_edges.max(1);
    let col_threshold = args.weak_rescue_trim_col_edges.max(1);
    let y0 = row_edges
        .iter()
        .position(|count| *count >= row_threshold)?;
    let y1 = row_edges
        .iter()
        .rposition(|count| *count >= row_threshold)?
        .saturating_add(1);
    let x0 = col_edges
        .iter()
        .position(|count| *count >= col_threshold)?;
    let x1 = col_edges
        .iter()
        .rposition(|count| *count >= col_threshold)?
        .saturating_add(1);
    if x1 <= x0 || y1 <= y0 {
        return None;
    }

    Some(expand_roi(
        FrameRoi {
            x: roi.x.saturating_add(x0 as u32),
            y: roi.y.saturating_add(y0 as u32),
            width: (x1 - x0) as u32,
            height: (y1 - y0) as u32,
        },
        args.weak_rescue_trim_pad,
        args,
    ))
}

fn should_split_large_roi(args: Args, roi: FrameRoi) -> bool {
    args.large_roi_split_area > 0
        && roi_area(roi) >= args.large_roi_split_area as usize
        && args.large_roi_split_tile > 0
        && matches!(
            args.quad_proposal_mode,
            QuadProposalMode::DouglasPeucker
                | QuadProposalMode::DouglasPeuckerPlusHull
                | QuadProposalMode::DouglasPeuckerFallbackRunBoundaryHullDp
        )
}

fn collect_large_roi_active_tiles(
    mask: &MaskFrame,
    roi: FrameRoi,
    args: Args,
    out: &mut Vec<FrameRoi>,
) -> Result<(), Box<dyn std::error::Error>> {
    out.clear();
    if !should_split_large_roi(args, roi) {
        out.push(roi);
        return Ok(());
    }

    let tile = args.large_roi_split_tile.max(1);
    let x_end = roi.x.saturating_add(roi.width);
    let y_end = roi.y.saturating_add(roi.height);
    let mut y = roi.y;
    while y < y_end {
        let tile_y_end = y.saturating_add(tile).min(y_end);
        let mut x = roi.x;
        while x < x_end {
            let tile_x_end = x.saturating_add(tile).min(x_end);
            if tile_has_foreground(mask, x, tile_x_end, y, tile_y_end)? {
                out.push(expand_roi(
                    FrameRoi {
                        x,
                        y,
                        width: tile_x_end.saturating_sub(x),
                        height: tile_y_end.saturating_sub(y),
                    },
                    args.large_roi_split_pad,
                    args,
                ));
            }
            x = tile_x_end;
        }
        y = tile_y_end;
    }

    if out.is_empty() {
        out.push(roi);
    } else if !args.large_roi_split_no_merge {
        merge_rois(out, args);
        dedupe_rois(out, args);
    }
    Ok(())
}

fn tile_has_foreground(
    mask: &MaskFrame,
    x0: u32,
    x1: u32,
    y0: u32,
    y1: u32,
) -> Result<bool, Box<dyn std::error::Error>> {
    let rows = mask.as_frame().visible_rows(0)?;
    let x0 = x0 as usize;
    let x1 = x1 as usize;
    let y0 = y0 as usize;
    let y1 = (y1 as usize).min(rows.len());
    for y in y0..y1 {
        let row = rows.row(y).ok_or("mask row missing")?;
        let row_data = row.data();
        let x1 = x1.min(row_data.len());
        if x0 < x1 && row_data[x0..x1].iter().any(|pixel| *pixel != 0) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn roi_activity(
    mask: &MaskFrame,
    roi: FrameRoi,
) -> Result<(usize, usize, usize, usize, usize), Box<dyn std::error::Error>> {
    let rows = mask.as_frame().visible_rows(0)?;
    let x0 = roi.x as usize;
    let width = roi.width as usize;
    let y0 = roi.y as usize;
    let y1 = y0.saturating_add(roi.height as usize).min(rows.len());
    let mut empty_rows = 0usize;
    let mut non_empty_rows = 0usize;
    let mut foreground_pixels = 0usize;
    let mut foreground_runs = 0usize;
    let mut boundary_edges = 0usize;
    for y in y0..y1 {
        let row = rows.row(y).ok_or("mask row missing")?;
        let row_data = row.data();
        let x1 = x0.saturating_add(width).min(row_data.len());
        let prev_row = if y > 0 {
            rows.row(y - 1).map(|row| row.data())
        } else {
            None
        };
        let next_row = rows.row(y + 1).map(|row| row.data());
        let mut row_foreground = 0usize;
        let mut row_runs = 0usize;
        let mut in_run = false;
        if let Some(visible) = row_data.get(x0..x1) {
            for (offset, value) in visible.iter().enumerate() {
                if *value != 0 {
                    let x = x0 + offset;
                    row_foreground = row_foreground.saturating_add(1);
                    if !in_run {
                        row_runs = row_runs.saturating_add(1);
                        in_run = true;
                    }
                    if x == 0 || row_data.get(x - 1).copied().unwrap_or(0) == 0 {
                        boundary_edges = boundary_edges.saturating_add(1);
                    }
                    if row_data.get(x + 1).copied().unwrap_or(0) == 0 {
                        boundary_edges = boundary_edges.saturating_add(1);
                    }
                    if prev_row.and_then(|row| row.get(x)).copied().unwrap_or(0) == 0 {
                        boundary_edges = boundary_edges.saturating_add(1);
                    }
                    if next_row.and_then(|row| row.get(x)).copied().unwrap_or(0) == 0 {
                        boundary_edges = boundary_edges.saturating_add(1);
                    }
                } else {
                    in_run = false;
                }
            }
        }
        foreground_pixels = foreground_pixels.saturating_add(row_foreground);
        foreground_runs = foreground_runs.saturating_add(row_runs);
        if row_foreground != 0 {
            non_empty_rows = non_empty_rows.saturating_add(1);
        } else {
            empty_rows = empty_rows.saturating_add(1);
        }
    }
    Ok((
        empty_rows,
        non_empty_rows,
        foreground_pixels,
        foreground_runs,
        boundary_edges,
    ))
}

fn materialize_run_image_roi(
    runs: &RunImage,
    dst: &mut MaskFrame,
    roi: FrameRoi,
) -> Result<(), Box<dyn std::error::Error>> {
    let shape = dst.as_frame().plane_shape(0)?;
    if shape.width != runs.width() as usize || shape.height != runs.height() as usize {
        return Err("run image dimensions do not match destination mask".into());
    }
    let x0 = roi.x as usize;
    let x1 = roi.x.saturating_add(roi.width).min(runs.width()) as usize;
    let y0 = roi.y as usize;
    let y1 = roi.y.saturating_add(roi.height).min(runs.height()) as usize;
    let mut planes = dst.as_frame_mut().planes_mut();
    let plane = planes
        .get_mut(0)
        .ok_or("destination mask has no writable plane")?;
    let stride = plane.stride();
    let data = plane.data();
    for y in y0..y1 {
        let row_start = y * stride;
        let row = &mut data[row_start..row_start + shape.width];
        row[x0..x1].fill(0);
        for run in runs.row_runs(y as u32) {
            let start_x = (run.start_x as usize).max(x0);
            let end_x = (run.end_x as usize).min(x1);
            if start_x < end_x {
                row[start_x..end_x].fill(255);
            }
        }
    }
    Ok(())
}

fn materialize_run_bands_roi(
    bands: &[HighPassRunBand],
    band_count: usize,
    width: usize,
    height: usize,
    dst: &mut MaskFrame,
    roi: FrameRoi,
) -> Result<(), Box<dyn std::error::Error>> {
    let shape = dst.as_frame().plane_shape(0)?;
    if shape.width != width || shape.height != height {
        return Err("run band dimensions do not match destination mask".into());
    }
    let x0 = roi.x as usize;
    let x1 = roi.x.saturating_add(roi.width).min(width as u32) as usize;
    let y0 = roi.y as usize;
    let y1 = roi.y.saturating_add(roi.height).min(height as u32) as usize;
    let mut planes = dst.as_frame_mut().planes_mut();
    let plane = planes
        .get_mut(0)
        .ok_or("destination mask has no writable plane")?;
    let stride = plane.stride();
    let data = plane.data();
    for y in y0..y1 {
        let row_start = y * stride;
        data[row_start + x0..row_start + x1].fill(0);
    }
    let band_count = band_count.min(bands.len());
    for (_, runs) in bands[..band_count].iter() {
        let start = runs.partition_point(|run| (run.y as usize) < y0);
        for run in runs[start..].iter().copied() {
            let y = run.y as usize;
            if y >= y1 {
                break;
            }
            let start_x = (run.start_x as usize).max(x0);
            let end_x = (run.end_x as usize).min(x1);
            if start_x < end_x {
                let row_start = y * stride;
                data[row_start + start_x..row_start + end_x].fill(255);
            }
        }
    }
    Ok(())
}

fn materialize_compact_run_bands_roi(
    bands: &[CompactHighPassRunBand],
    band_count: usize,
    width: usize,
    height: usize,
    dst: &mut MaskFrame,
    roi: FrameRoi,
) -> Result<(), Box<dyn std::error::Error>> {
    let shape = dst.as_frame().plane_shape(0)?;
    if shape.width != width || shape.height != height {
        return Err("compact run band dimensions do not match destination mask".into());
    }
    let x0 = roi.x as usize;
    let x1 = roi.x.saturating_add(roi.width).min(width as u32) as usize;
    let y0 = roi.y as usize;
    let y1 = roi.y.saturating_add(roi.height).min(height as u32) as usize;
    let mut planes = dst.as_frame_mut().planes_mut();
    let plane = planes
        .get_mut(0)
        .ok_or("destination mask has no writable plane")?;
    let stride = plane.stride();
    let data = plane.data();
    for y in y0..y1 {
        let row_start = y * stride;
        data[row_start + x0..row_start + x1].fill(0);
    }
    let band_count = band_count.min(bands.len());
    if band_count == 0 {
        return Ok(());
    }
    for (_, runs, row_start) in bands[..band_count].iter() {
        let band_y0 = *row_start;
        let band_y1 = band_y0 + runs.height() as usize;
        if band_y1 <= y0 || band_y0 >= y1 {
            continue;
        }
        let row_offsets = runs.row_offsets();
        let all_runs = runs.runs();
        let local_start = y0.saturating_sub(band_y0);
        let local_end = y1.min(band_y1).saturating_sub(band_y0);
        for local_y in local_start..local_end {
            let y = band_y0 + local_y;
            let row_start = y * stride;
            let row_runs = overlapping_compact_row_runs(
                &all_runs[row_offsets[local_y]..row_offsets[local_y + 1]],
                x0,
                x1,
            );
            for run in row_runs.iter().copied() {
                let start_x = (run.start_x as usize).max(x0);
                let end_x = (run.end_x as usize).min(x1);
                if start_x < end_x {
                    data[row_start + start_x..row_start + end_x].fill(255);
                }
            }
        }
    }
    Ok(())
}

fn materialize_inverse_compact_run_bands_roi(
    bands: &[CompactHighPassRunBand],
    band_count: usize,
    width: usize,
    height: usize,
    dst: &mut MaskFrame,
    roi: FrameRoi,
) -> Result<(), Box<dyn std::error::Error>> {
    let shape = dst.as_frame().plane_shape(0)?;
    if shape.width != width || shape.height != height {
        return Err("compact run band dimensions do not match destination mask".into());
    }
    let x0 = roi.x as usize;
    let x1 = roi.x.saturating_add(roi.width).min(width as u32) as usize;
    let y0 = roi.y as usize;
    let y1 = roi.y.saturating_add(roi.height).min(height as u32) as usize;
    let mut planes = dst.as_frame_mut().planes_mut();
    let plane = planes
        .get_mut(0)
        .ok_or("destination mask has no writable plane")?;
    let stride = plane.stride();
    let data = plane.data();
    for y in y0..y1 {
        let row_start = y * stride;
        data[row_start + x0..row_start + x1].fill(255);
    }
    let band_count = band_count.min(bands.len());
    if band_count == 0 {
        return Ok(());
    }
    for (_, runs, row_start) in bands[..band_count].iter() {
        let band_y0 = *row_start;
        let band_y1 = band_y0 + runs.height() as usize;
        if band_y1 <= y0 || band_y0 >= y1 {
            continue;
        }
        let row_offsets = runs.row_offsets();
        let all_runs = runs.runs();
        let local_start = y0.saturating_sub(band_y0);
        let local_end = y1.min(band_y1).saturating_sub(band_y0);
        for local_y in local_start..local_end {
            let y = band_y0 + local_y;
            let row_start = y * stride;
            let row_runs = overlapping_compact_row_runs(
                &all_runs[row_offsets[local_y]..row_offsets[local_y + 1]],
                x0,
                x1,
            );
            for run in row_runs.iter().copied() {
                let start_x = (run.start_x as usize).max(x0);
                let end_x = (run.end_x as usize).min(x1);
                if start_x < end_x {
                    data[row_start + start_x..row_start + end_x].fill(0);
                }
            }
        }
    }
    Ok(())
}

fn materialize_compact_run_bands_roi_local(
    bands: &[CompactHighPassRunBand],
    band_count: usize,
    width: usize,
    height: usize,
    dst: &mut Vec<u8>,
    filled_spans: &mut Vec<(usize, usize)>,
    roi: FrameRoi,
) -> Result<(usize, usize, PointI), Box<dyn std::error::Error>> {
    let x0 = roi.x as usize;
    let x1 = roi.x.saturating_add(roi.width).min(width as u32) as usize;
    let y0 = roi.y as usize;
    let y1 = roi.y.saturating_add(roi.height).min(height as u32) as usize;
    if x0 >= x1 || y0 >= y1 {
        return Err("ROI is empty after clipping".into());
    }
    let local_width = x1 - x0;
    let local_height = y1 - y0;
    for (start, end) in filled_spans.drain(..) {
        let dst_len = dst.len();
        if start >= dst_len {
            continue;
        }
        dst[start..end.min(dst_len)].fill(0);
    }
    let len = local_width.saturating_mul(local_height);
    if dst.len() < len {
        dst.resize(len, 0);
    } else {
        dst.truncate(len);
    }
    let band_count = band_count.min(bands.len());
    if band_count == 0 {
        return Ok((
            local_width,
            local_height,
            PointI {
                x: x0 as i32,
                y: y0 as i32,
            },
        ));
    }
    for (_, runs, row_start) in bands[..band_count].iter() {
        let band_y0 = *row_start;
        let band_y1 = band_y0 + runs.height() as usize;
        if band_y1 <= y0 || band_y0 >= y1 {
            continue;
        }
        let row_offsets = runs.row_offsets();
        let all_runs = runs.runs();
        let local_start = y0.saturating_sub(band_y0);
        let local_end = y1.min(band_y1).saturating_sub(band_y0);
        for local_band_y in local_start..local_end {
            let y = band_y0 + local_band_y;
            let dst_row_start = (y - y0) * local_width;
            let mut filled_start = usize::MAX;
            let mut filled_end = 0usize;
            let row_runs = overlapping_compact_row_runs(
                &all_runs[row_offsets[local_band_y]..row_offsets[local_band_y + 1]],
                x0,
                x1,
            );
            for run in row_runs.iter().copied() {
                let start_x = (run.start_x as usize).max(x0);
                let end_x = (run.end_x as usize).min(x1);
                if start_x < end_x {
                    let start = dst_row_start + start_x - x0;
                    let end = dst_row_start + end_x - x0;
                    dst[start..end].fill(255);
                    filled_start = filled_start.min(start);
                    filled_end = filled_end.max(end);
                }
            }
            if filled_start != usize::MAX {
                filled_spans.push((filled_start, filled_end));
            }
        }
    }
    Ok((
        local_width,
        local_height,
        PointI {
            x: x0 as i32,
            y: y0 as i32,
        },
    ))
}

fn prepare_roi_quad_mask(
    args: Args,
    src: &FrameLease,
    raw_frame: &[u8],
    dst: &mut MaskFrame,
    roi: FrameRoi,
    runs: Option<&RunImage>,
    run_bands: Option<(&[HighPassRunBand], usize)>,
    compact_run_bands: Option<(&[CompactHighPassRunBand], usize)>,
    bitmask: Option<&BitMaskImage>,
    compact_runs: Option<&CompactRunImage>,
    roi_high_pass_threshold: &mut BoxLocalHighPassThreshold,
) -> Result<(), Box<dyn std::error::Error>> {
    if !args.roi_quads_local_mask && args.effective_roi_mask_mode() == RoiMaskMode::RoiThreshold {
        roi_high_pass_threshold.apply_roi(RoiThresholdArgs { src, dst, roi })?;
        return Ok(());
    }
    if args.effective_roi_mask_mode() == RoiMaskMode::FrameRoiThreshold {
        threshold_roi_full_context_from_gray(
            raw_frame,
            args.width,
            args.height,
            args.effective_roi_mask_radius(),
            args.roi_mask_offset.unwrap_or(args.mask_offset),
            dst,
            roi,
        )?;
        return Ok(());
    }
    if args.effective_roi_mask_mode() == RoiMaskMode::RoiMinMaxDark {
        threshold_roi_minmax_dark_from_gray(raw_frame, args.width, args.height, dst, roi)?;
        return Ok(());
    }
    if args.effective_roi_mask_mode() == RoiMaskMode::RoiOtsuDark {
        threshold_roi_otsu_dark_from_gray(raw_frame, args.width, args.height, dst, roi)?;
        return Ok(());
    }

    match args.binary_path {
        BinaryPath::Mask | BinaryPath::MaskCompactRuns => {}
        BinaryPath::Runs => {
            if let Some((bands, band_count)) = run_bands {
                materialize_run_bands_roi(bands, band_count, args.width, args.height, dst, roi)?;
            } else {
                let runs = runs.ok_or("run image missing for ROI materialization")?;
                materialize_run_image_roi(runs, dst, roi)?;
            }
        }
        BinaryPath::CompactRuns => {
            if let Some((bands, band_count)) = compact_run_bands {
                materialize_compact_run_bands_roi(
                    bands,
                    band_count,
                    args.width,
                    args.height,
                    dst,
                    roi,
                )?;
            } else {
                let compact_runs =
                    compact_runs.ok_or("compact run image missing for ROI materialization")?;
                materialize_compact_run_image_roi(compact_runs, dst, roi)?;
            }
        }
        BinaryPath::BitMask => {
            let bitmask = bitmask.ok_or("bit mask image missing for ROI materialization")?;
            materialize_bitmask_roi(bitmask, dst, roi)?;
        }
    }
    Ok(())
}

fn apply_roi_fill_if_requested(
    args: Args,
    mask: &mut MaskFrame,
    roi: FrameRoi,
    scratch: &mut RoiMorphScratch,
) -> Result<(), Box<dyn std::error::Error>> {
    let area = roi_area(roi);
    if area < args.roi_fill_min_area
        || (args.roi_fill_max_area > 0 && area > args.roi_fill_max_area)
    {
        return Ok(());
    }
    match args.roi_fill {
        RoiFill::None => Ok(()),
        RoiFill::Close3x3 => close3x3_roi(mask, roi, scratch),
        RoiFill::Close5x5 => close5x5_roi(mask, roi, scratch),
        RoiFill::OpenClose3x3 => open3x3_close3x3_roi(mask, roi, scratch),
        RoiFill::DespeckleClose3x3 => despeckle_close3x3_roi(mask, roi, scratch),
    }
}

fn close3x3_roi(
    mask: &mut MaskFrame,
    roi: FrameRoi,
    scratch: &mut RoiMorphScratch,
) -> Result<(), Box<dyn std::error::Error>> {
    morph_roi(mask, roi, 1, false, scratch)?;
    morph_roi(mask, roi, 1, true, scratch)
}

fn close5x5_roi(
    mask: &mut MaskFrame,
    roi: FrameRoi,
    scratch: &mut RoiMorphScratch,
) -> Result<(), Box<dyn std::error::Error>> {
    morph_roi(mask, roi, 2, false, scratch)?;
    morph_roi(mask, roi, 2, true, scratch)
}

fn open3x3_close3x3_roi(
    mask: &mut MaskFrame,
    roi: FrameRoi,
    scratch: &mut RoiMorphScratch,
) -> Result<(), Box<dyn std::error::Error>> {
    morph_roi(mask, roi, 1, true, scratch)?;
    morph_roi(mask, roi, 1, false, scratch)?;
    morph_roi(mask, roi, 1, false, scratch)?;
    morph_roi(mask, roi, 1, true, scratch)
}

fn despeckle_close3x3_roi(
    mask: &mut MaskFrame,
    roi: FrameRoi,
    scratch: &mut RoiMorphScratch,
) -> Result<(), Box<dyn std::error::Error>> {
    remove_isolated_foreground_roi(mask, roi, scratch)?;
    close3x3_roi(mask, roi, scratch)
}

fn remove_isolated_foreground_roi(
    mask: &mut MaskFrame,
    roi: FrameRoi,
    scratch: &mut RoiMorphScratch,
) -> Result<(), Box<dyn std::error::Error>> {
    let shape = mask.as_frame().plane_shape(0)?;
    let x0 = roi.x as usize;
    let y0 = roi.y as usize;
    let x1 = roi.x.saturating_add(roi.width).min(shape.width as u32) as usize;
    let y1 = roi.y.saturating_add(roi.height).min(shape.height as u32) as usize;
    if x0 >= x1 || y0 >= y1 {
        return Ok(());
    }

    let halo_x0 = x0.saturating_sub(1);
    let halo_y0 = y0.saturating_sub(1);
    let halo_x1 = x1.saturating_add(1).min(shape.width);
    let halo_y1 = y1.saturating_add(1).min(shape.height);
    let halo_width = halo_x1 - halo_x0;
    let roi_width = x1 - x0;

    let rows = mask.as_frame().visible_rows(0)?;
    let src_len = halo_width * (halo_y1 - halo_y0);
    scratch.src.resize(src_len, 0);
    let src = &mut scratch.src[..src_len];
    for y in halo_y0..halo_y1 {
        let row = rows.row(y).ok_or("mask row outside plane")?;
        let dst_offset = (y - halo_y0) * halo_width;
        src[dst_offset..dst_offset + halo_width].copy_from_slice(&row.data()[halo_x0..halo_x1]);
    }

    let out_len = roi_width * (y1 - y0);
    scratch.out.resize(out_len, 0);
    scratch.out[..out_len].fill(0);
    let out_roi = &mut scratch.out[..out_len];
    for y in y0..y1 {
        let local_y = y - halo_y0;
        let ny0 = local_y.saturating_sub(1);
        let ny1 = local_y.saturating_add(1).min(halo_y1 - halo_y0 - 1);
        for x in x0..x1 {
            let local_x = x - halo_x0;
            let idx = local_y * halo_width + local_x;
            if src[idx] == 0 {
                continue;
            }
            let nx0 = local_x.saturating_sub(1);
            let nx1 = local_x.saturating_add(1).min(halo_width - 1);
            let mut neighbors = 0usize;
            for ny in ny0..=ny1 {
                for nx in nx0..=nx1 {
                    if nx == local_x && ny == local_y {
                        continue;
                    }
                    neighbors += (src[ny * halo_width + nx] != 0) as usize;
                }
            }
            out_roi[(y - y0) * roi_width + (x - x0)] = if neighbors == 0 { 0 } else { 255 };
        }
    }

    let mut planes = mask.as_frame_mut().planes_mut();
    let plane = planes.get_mut(0).ok_or("mask has no writable plane")?;
    let stride = plane.stride();
    let data = plane.data();
    for y in y0..y1 {
        let dst = &mut data[y * stride + x0..y * stride + x1];
        let src = &out_roi[(y - y0) * roi_width..(y - y0 + 1) * roi_width];
        dst.copy_from_slice(src);
    }
    Ok(())
}

fn morph_roi(
    mask: &mut MaskFrame,
    roi: FrameRoi,
    radius: usize,
    erode: bool,
    scratch: &mut RoiMorphScratch,
) -> Result<(), Box<dyn std::error::Error>> {
    let shape = mask.as_frame().plane_shape(0)?;
    let x0 = roi.x as usize;
    let y0 = roi.y as usize;
    let x1 = roi.x.saturating_add(roi.width).min(shape.width as u32) as usize;
    let y1 = roi.y.saturating_add(roi.height).min(shape.height as u32) as usize;
    if x0 >= x1 || y0 >= y1 {
        return Ok(());
    }

    let radius = radius.max(1);
    let halo_x0 = x0.saturating_sub(radius);
    let halo_y0 = y0.saturating_sub(radius);
    let halo_x1 = x1.saturating_add(radius).min(shape.width);
    let halo_y1 = y1.saturating_add(radius).min(shape.height);
    let halo_width = halo_x1 - halo_x0;
    let halo_height = halo_y1 - halo_y0;
    let roi_width = x1 - x0;

    let rows = mask.as_frame().visible_rows(0)?;
    let src_len = halo_width * halo_height;
    scratch.src.resize(src_len, 0);
    let src = &mut scratch.src[..src_len];
    for y in halo_y0..halo_y1 {
        let row = rows.row(y).ok_or("mask row outside plane")?;
        let dst_offset = (y - halo_y0) * halo_width;
        src[dst_offset..dst_offset + halo_width].copy_from_slice(&row.data()[halo_x0..halo_x1]);
    }

    let out_len = roi_width * (y1 - y0);
    scratch.out.resize(out_len, 0);
    scratch.out[..out_len].fill(0);
    let out_roi = &mut scratch.out[..out_len];
    let tmp_len = roi_width * halo_height;
    scratch.tmp.resize(tmp_len, 0);
    let tmp = &mut scratch.tmp[..tmp_len];

    if radius == 1 && x0 > 0 && y0 > 0 && x1 < shape.width && y1 < shape.height {
        for hy in 0..halo_height {
            let src_row = &src[hy * halo_width..(hy + 1) * halo_width];
            let tmp_row = &mut tmp[hy * roi_width..(hy + 1) * roi_width];
            for x_index in 0..roi_width {
                let local_x = x_index + 1;
                let hit = if erode {
                    src_row[local_x - 1] != 0 && src_row[local_x] != 0 && src_row[local_x + 1] != 0
                } else {
                    src_row[local_x - 1] != 0 || src_row[local_x] != 0 || src_row[local_x + 1] != 0
                };
                tmp_row[x_index] = if hit { 255 } else { 0 };
            }
        }
        for y_index in 0..(y1 - y0) {
            let local_y = y_index + 1;
            let out_row = &mut out_roi[y_index * roi_width..(y_index + 1) * roi_width];
            let prev_row = &tmp[(local_y - 1) * roi_width..local_y * roi_width];
            let row = &tmp[local_y * roi_width..(local_y + 1) * roi_width];
            let next_row = &tmp[(local_y + 1) * roi_width..(local_y + 2) * roi_width];
            for x_index in 0..roi_width {
                let hit = if erode {
                    prev_row[x_index] != 0 && row[x_index] != 0 && next_row[x_index] != 0
                } else {
                    prev_row[x_index] != 0 || row[x_index] != 0 || next_row[x_index] != 0
                };
                out_row[x_index] = if hit { 255 } else { 0 };
            }
        }

        let mut planes = mask.as_frame_mut().planes_mut();
        let plane = planes.get_mut(0).ok_or("mask has no writable plane")?;
        let stride = plane.stride();
        let data = plane.data();
        for y in y0..y1 {
            let dst = &mut data[y * stride + x0..y * stride + x1];
            let src = &out_roi[(y - y0) * roi_width..(y - y0 + 1) * roi_width];
            dst.copy_from_slice(src);
        }
        return Ok(());
    }

    for hy in 0..halo_height {
        let src_row = &src[hy * halo_width..(hy + 1) * halo_width];
        let tmp_row = &mut tmp[hy * roi_width..(hy + 1) * roi_width];
        for x in x0..x1 {
            let local_x = x - halo_x0;
            let nx0 = local_x.saturating_sub(radius);
            let nx1 = local_x.saturating_add(radius).min(halo_width - 1);
            let hit = if erode {
                src_row[nx0..=nx1].iter().all(|value| *value != 0)
            } else {
                src_row[nx0..=nx1].iter().any(|value| *value != 0)
            };
            tmp_row[x - x0] = if hit { 255 } else { 0 };
        }
    }

    for y in y0..y1 {
        let local_y = y - halo_y0;
        let ny0 = local_y.saturating_sub(radius);
        let ny1 = local_y.saturating_add(radius).min(halo_height - 1);
        let out_row = &mut out_roi[(y - y0) * roi_width..(y - y0 + 1) * roi_width];
        for x_index in 0..roi_width {
            let mut hit = erode;
            for ny in ny0..=ny1 {
                let on = tmp[ny * roi_width + x_index] != 0;
                if erode {
                    if !on {
                        hit = false;
                        break;
                    }
                } else if on {
                    hit = true;
                    break;
                }
            }
            out_row[x_index] = if hit { 255 } else { 0 };
        }
    }

    let mut planes = mask.as_frame_mut().planes_mut();
    let plane = planes.get_mut(0).ok_or("mask has no writable plane")?;
    let stride = plane.stride();
    let data = plane.data();
    for y in y0..y1 {
        let dst = &mut data[y * stride + x0..y * stride + x1];
        let src = &out_roi[(y - y0) * roi_width..(y - y0 + 1) * roi_width];
        dst.copy_from_slice(src);
    }
    Ok(())
}

fn collect_compact_run_boundary_points(
    bands: &[CompactHighPassRunBand],
    band_count: usize,
    width: usize,
    height: usize,
    roi: FrameRoi,
    out: &mut Vec<PointI>,
) {
    out.clear();
    let x0 = roi.x as usize;
    let x1 = roi.x.saturating_add(roi.width).min(width as u32) as usize;
    let y0 = roi.y as usize;
    let y1 = roi.y.saturating_add(roi.height).min(height as u32) as usize;
    if x0 >= x1 || y0 >= y1 {
        return;
    }

    let band_count = band_count.min(bands.len());
    for (_, runs, row_start) in bands[..band_count].iter() {
        let band_y0 = *row_start;
        let band_y1 = band_y0 + runs.height() as usize;
        if band_y1 <= y0 || band_y0 >= y1 {
            continue;
        }
        let row_offsets = runs.row_offsets();
        let all_runs = runs.runs();
        let local_start = y0.saturating_sub(band_y0);
        let local_end = y1.min(band_y1).saturating_sub(band_y0);
        for local_y in local_start..local_end {
            let y = band_y0 + local_y;
            let row_runs = overlapping_compact_row_runs(
                &all_runs[row_offsets[local_y]..row_offsets[local_y + 1]],
                x0,
                x1,
            );
            for run in row_runs.iter().copied() {
                let start_x = (run.start_x as usize).max(x0);
                let end_x = (run.end_x as usize).min(x1);
                if start_x >= end_x {
                    continue;
                }
                let sx = start_x as i32;
                let ex = end_x as i32;
                let y_top = y as i32;
                let y_bottom = y.saturating_add(1).min(height) as i32;
                out.push(PointI { x: sx, y: y_top });
                out.push(PointI { x: ex, y: y_top });
                if y_bottom != y_top {
                    out.push(PointI { x: sx, y: y_bottom });
                    out.push(PointI { x: ex, y: y_bottom });
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn apply_run_boundary_hull_dp_quads_into(
    args: Args,
    bands: &[CompactHighPassRunBand],
    band_count: usize,
    points: &mut Vec<PointI>,
    hull: &mut ConvexHullScratch,
    hull_points: &mut Vec<PointI>,
    dp_scratch: &mut DouglasPeuckerQuadScratch,
    roi: FrameRoi,
    dst: &mut ArucoQuads,
) -> usize {
    collect_compact_run_boundary_points(bands, band_count, args.width, args.height, roi, points);
    if points.len() < 4 {
        return 0;
    }
    let source_contour = Contour {
        points: std::mem::take(points),
    };
    convex_hull_into(&source_contour, hull, hull_points);
    *points = source_contour.points;
    if hull_points.len() < 4 {
        return 0;
    }

    let config = DouglasPeuckerConfig {
        epsilon: 0.0,
        closed: true,
        epsilon_policy: DouglasPeuckerEpsilonPolicy::PerimeterFraction {
            fraction: args.quad_dp_fraction_x1000 as f32 / 1000.0,
            min: args.quad_dp_min_x100 as f32 / 100.0,
        },
    };
    let hull_contour = Contour {
        points: std::mem::take(hull_points),
    };
    let candidate = approximate_quad_douglas_peucker(&hull_contour, config, dp_scratch);
    *hull_points = hull_contour.points;
    let Some(candidate) = candidate else {
        return 0;
    };
    let quad = ArucoQuad {
        corners: candidate.quad.corners.map(|point| PointI {
            x: point.x.round() as i32,
            y: point.y.round() as i32,
        }),
    };
    if !quad_passes_size_filters(quad, args) {
        return 0;
    }
    dst.items.push(quad);
    1
}

fn run_boundary_extrema_quad(
    args: Args,
    bands: &[CompactHighPassRunBand],
    band_count: usize,
    roi: FrameRoi,
) -> Option<ArucoQuad> {
    let x0 = roi.x as usize;
    let x1 = roi.x.saturating_add(roi.width).min(args.width as u32) as usize;
    let y0 = roi.y as usize;
    let y1 = roi.y.saturating_add(roi.height).min(args.height as u32) as usize;
    if x0 >= x1 || y0 >= y1 {
        return None;
    }

    let mut min_sum = i32::MAX;
    let mut max_sum = i32::MIN;
    let mut min_diff = i32::MAX;
    let mut max_diff = i32::MIN;
    let mut min_sum_point = PointI { x: 0, y: 0 };
    let mut max_sum_point = PointI { x: 0, y: 0 };
    let mut min_diff_point = PointI { x: 0, y: 0 };
    let mut max_diff_point = PointI { x: 0, y: 0 };
    let mut points_seen = 0usize;
    macro_rules! update_extrema {
        ($px:expr, $py:expr) => {{
            let px = $px;
            let py = $py;
            points_seen += 1;
            let sum = px + py;
            let diff = px - py;
            if sum < min_sum {
                min_sum = sum;
                min_sum_point = PointI { x: px, y: py };
            }
            if sum > max_sum {
                max_sum = sum;
                max_sum_point = PointI { x: px, y: py };
            }
            if diff < min_diff {
                min_diff = diff;
                min_diff_point = PointI { x: px, y: py };
            }
            if diff > max_diff {
                max_diff = diff;
                max_diff_point = PointI { x: px, y: py };
            }
        }};
    }

    let band_count = band_count.min(bands.len());
    for (_, runs, row_start) in bands[..band_count].iter() {
        let band_y0 = *row_start;
        let band_y1 = band_y0 + runs.height() as usize;
        if band_y1 <= y0 || band_y0 >= y1 {
            continue;
        }
        let row_offsets = runs.row_offsets();
        let all_runs = runs.runs();
        let local_start = y0.saturating_sub(band_y0);
        let local_end = y1.min(band_y1).saturating_sub(band_y0);
        for local_y in local_start..local_end {
            let y = band_y0 + local_y;
            let row_runs = overlapping_compact_row_runs(
                &all_runs[row_offsets[local_y]..row_offsets[local_y + 1]],
                x0,
                x1,
            );
            for run in row_runs.iter().copied() {
                let start_x = (run.start_x as usize).max(x0);
                let end_x = (run.end_x as usize).min(x1);
                if start_x >= end_x {
                    continue;
                }
                let sx = start_x as i32;
                let ex = end_x as i32;
                let y_top = y as i32;
                let y_bottom = y.saturating_add(1).min(args.height) as i32;
                update_extrema!(sx, y_top);
                update_extrema!(ex, y_top);
                update_extrema!(sx, y_bottom);
                update_extrema!(ex, y_bottom);
            }
        }
    }
    if points_seen < 4 {
        return None;
    }

    let quad = ArucoQuad {
        corners: [min_sum_point, max_diff_point, max_sum_point, min_diff_point],
    };
    if !quad_passes_size_filters(quad, args) {
        return None;
    }
    Some(quad)
}

fn apply_run_boundary_line_fit_quads_into(
    args: Args,
    bands: &[CompactHighPassRunBand],
    band_count: usize,
    points: &mut Vec<PointI>,
    roi: FrameRoi,
    dst: &mut ArucoQuads,
) -> usize {
    collect_compact_run_boundary_points(bands, band_count, args.width, args.height, roi, points);
    if points.len() < 8 {
        return 0;
    }
    let contour = Contour {
        points: std::mem::take(points),
    };
    let quad = contour_side_line_fit_quad(&contour);
    *points = contour.points;
    let Some(quad) = quad else {
        return 0;
    };
    if !quad_passes_size_filters(quad, args) {
        return 0;
    }
    dst.items.push(quad);
    1
}

fn apply_run_boundary_extrema_quads_into(
    args: Args,
    bands: &[CompactHighPassRunBand],
    band_count: usize,
    roi: FrameRoi,
    dst: &mut ArucoQuads,
) -> usize {
    let Some(quad) = run_boundary_extrema_quad(args, bands, band_count, roi) else {
        return 0;
    };
    dst.items.push(quad);
    1
}

fn append_run_boundary_rescue_quads_for_rois(
    args: Args,
    bands: &[CompactHighPassRunBand],
    rois: &[FrameRoi],
    dst: &mut ArucoQuads,
) {
    let band_count = args.mask_row_bands.max(1).min(args.height).min(bands.len());
    for roi in rois.iter().copied() {
        if let Some(quad) = run_boundary_extrema_quad(args, bands, band_count, roi) {
            dst.items.push(quad);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn append_run_boundary_hull_dp_quads_for_rois(
    args: Args,
    bands: &[CompactHighPassRunBand],
    points: &mut Vec<PointI>,
    hull: &mut ConvexHullScratch,
    hull_points: &mut Vec<PointI>,
    dp_scratch: &mut DouglasPeuckerQuadScratch,
    rois: &[FrameRoi],
    dst: &mut ArucoQuads,
) -> usize {
    let before = dst.items.len();
    let band_count = args.mask_row_bands.max(1).min(args.height).min(bands.len());
    for roi in rois.iter().copied() {
        apply_run_boundary_hull_dp_quads_into(
            args,
            bands,
            band_count,
            points,
            hull,
            hull_points,
            dp_scratch,
            roi,
            dst,
        );
    }
    dst.items.len().saturating_sub(before)
}

fn append_run_boundary_line_fit_quads_for_rois(
    args: Args,
    bands: &[CompactHighPassRunBand],
    points: &mut Vec<PointI>,
    rois: &[FrameRoi],
    dst: &mut ArucoQuads,
) -> usize {
    let before = dst.items.len();
    let band_count = args.mask_row_bands.max(1).min(args.height).min(bands.len());
    for roi in rois.iter().copied() {
        apply_run_boundary_line_fit_quads_into(args, bands, band_count, points, roi, dst);
    }
    dst.items.len().saturating_sub(before)
}

fn should_skip_dp_for_obvious_nontag_roi(roi: FrameRoi, quad: ArucoQuad) -> bool {
    roi.width <= 26
        || aspect_ratio_ge_x1000(roi.width, roi.height, 2153)
        || quad_edge_ratio_ge_x1000(quad, 3588)
        || quad_diag_ratio_ge_x1000(quad, 1319)
}

#[inline(always)]
fn aspect_ratio_ge_x1000(width: u32, height: u32, ratio_x1000: u64) -> bool {
    let min_side = u64::from(width.min(height)).max(1);
    let max_side = u64::from(width.max(height));
    max_side.saturating_mul(1000) >= min_side.saturating_mul(ratio_x1000)
}

fn quad_edge_ratio_ge_x1000(quad: ArucoQuad, ratio_x1000: u64) -> bool {
    let mut min_len2 = u64::MAX;
    let mut max_len2 = 0u64;
    for index in 0..4 {
        let len2 = point_distance2_u64(quad.corners[index], quad.corners[(index + 1) & 3]);
        min_len2 = min_len2.min(len2);
        max_len2 = max_len2.max(len2);
    }
    ratio2_ge_x1000(min_len2, max_len2, ratio_x1000)
}

fn quad_diag_ratio_ge_x1000(quad: ArucoQuad, ratio_x1000: u64) -> bool {
    let d0 = point_distance2_u64(quad.corners[0], quad.corners[2]);
    let d1 = point_distance2_u64(quad.corners[1], quad.corners[3]);
    ratio2_ge_x1000(d0.min(d1), d0.max(d1), ratio_x1000)
}

#[inline(always)]
fn ratio2_ge_x1000(min_len2: u64, max_len2: u64, ratio_x1000: u64) -> bool {
    min_len2 > 0
        && max_len2.saturating_mul(1_000_000)
            >= min_len2.saturating_mul(ratio_x1000.saturating_mul(ratio_x1000))
}

#[inline(always)]
fn point_distance2_u64(a: PointI, b: PointI) -> u64 {
    let dx = i64::from(a.x) - i64::from(b.x);
    let dy = i64::from(a.y) - i64::from(b.y);
    (dx * dx + dy * dy) as u64
}

fn apply_local_mask_span_extrema_quad_into(
    args: Args,
    local_width: usize,
    local_height: usize,
    offset: PointI,
    filled_spans: &[(usize, usize)],
    dst: &mut ArucoQuads,
) -> usize {
    if local_width == 0 || local_height == 0 || filled_spans.is_empty() {
        return 0;
    }

    let mut min_sum = i32::MAX;
    let mut max_sum = i32::MIN;
    let mut min_diff = i32::MAX;
    let mut max_diff = i32::MIN;
    let mut min_sum_point = PointI { x: 0, y: 0 };
    let mut max_sum_point = PointI { x: 0, y: 0 };
    let mut min_diff_point = PointI { x: 0, y: 0 };
    let mut max_diff_point = PointI { x: 0, y: 0 };
    let mut points_seen = 0usize;
    macro_rules! update_extrema {
        ($px:expr, $py:expr) => {{
            let px = $px;
            let py = $py;
            points_seen += 1;
            let sum = px + py;
            let diff = px - py;
            if sum < min_sum {
                min_sum = sum;
                min_sum_point = PointI { x: px, y: py };
            }
            if sum > max_sum {
                max_sum = sum;
                max_sum_point = PointI { x: px, y: py };
            }
            if diff < min_diff {
                min_diff = diff;
                min_diff_point = PointI { x: px, y: py };
            }
            if diff > max_diff {
                max_diff = diff;
                max_diff_point = PointI { x: px, y: py };
            }
        }};
    }

    let local_len = local_width.saturating_mul(local_height);
    for (start, end) in filled_spans.iter().copied() {
        if start >= local_len || start >= end {
            continue;
        }
        let local_y = start / local_width;
        if local_y >= local_height {
            continue;
        }
        let row_start = local_y * local_width;
        let row_end = row_start + local_width;
        let end = end.min(row_end).min(local_len);
        if start >= end {
            continue;
        }
        let sx = offset.x + (start - row_start) as i32;
        let ex = offset.x + (end - row_start) as i32;
        let y_top = offset.y + local_y as i32;
        let y_bottom = (offset.y + local_y.saturating_add(1) as i32).min(args.height as i32);
        update_extrema!(sx, y_top);
        update_extrema!(ex, y_top);
        update_extrema!(sx, y_bottom);
        update_extrema!(ex, y_bottom);
    }

    if points_seen < 4 {
        return 0;
    }

    let quad = ArucoQuad {
        corners: [min_sum_point, max_diff_point, max_sum_point, min_diff_point],
    };
    if !quad_passes_size_filters(quad, args) {
        return 0;
    }
    dst.items.push(quad);
    1
}

#[inline(always)]
fn overlapping_compact_row_runs(row_runs: &[RowRun], x0: usize, x1: usize) -> &[RowRun] {
    let start = row_runs.partition_point(|run| run.end_x as usize <= x0);
    let end = start + row_runs[start..].partition_point(|run| (run.start_x as usize) < x1);
    &row_runs[start..end]
}

fn apply_roi_box_quad_into(args: Args, roi: FrameRoi, dst: &mut ArucoQuads) -> usize {
    if roi.width == 0 || roi.height == 0 {
        return 0;
    }
    let x0 = roi.x.min(args.width.saturating_sub(1) as u32) as i32;
    let y0 = roi.y.min(args.height.saturating_sub(1) as u32) as i32;
    let x1 = roi
        .x
        .saturating_add(roi.width.saturating_sub(1))
        .min(args.width.saturating_sub(1) as u32) as i32;
    let y1 = roi
        .y
        .saturating_add(roi.height.saturating_sub(1))
        .min(args.height.saturating_sub(1) as u32) as i32;
    if x0 >= x1 || y0 >= y1 {
        return 0;
    }
    let quad = ArucoQuad {
        corners: [
            PointI { x: x0, y: y0 },
            PointI { x: x1, y: y0 },
            PointI { x: x1, y: y1 },
            PointI { x: x0, y: y1 },
        ],
    };
    if !quad_passes_size_filters(quad, args) {
        return 0;
    }
    dst.items.push(quad);
    1
}

#[allow(clippy::too_many_arguments)]
#[cfg(feature = "rayon")]
fn apply_parallel_worker_compact_run_roi(
    args: Args,
    src: &FrameLease,
    compact_high_pass_run_bands: &[CompactHighPassRunBand],
    band_count: usize,
    worker: &mut RoiQuadParallelWorker,
    roi: FrameRoi,
) -> Result<usize, String> {
    let (_, _, added) = apply_parallel_worker_compact_run_roi_timed(
        args,
        src,
        compact_high_pass_run_bands,
        band_count,
        worker,
        roi,
        false,
    )?;
    Ok(added)
}

#[allow(clippy::too_many_arguments)]
#[cfg(feature = "rayon")]
fn apply_parallel_worker_compact_run_roi_timed(
    args: Args,
    src: &FrameLease,
    compact_high_pass_run_bands: &[CompactHighPassRunBand],
    band_count: usize,
    worker: &mut RoiQuadParallelWorker,
    roi: FrameRoi,
    measure: bool,
) -> Result<(u128, u128, usize), String> {
    let before_quads = worker.roi_quads.items.len();
    if args.quad_proposal_mode == QuadProposalMode::RunBoundaryHullDp {
        let trace_start = measure.then(Instant::now);
        let added = apply_run_boundary_hull_dp_quads_into(
            args,
            compact_high_pass_run_bands,
            band_count,
            &mut worker.run_boundary_points,
            &mut worker.run_boundary_hull,
            &mut worker.run_boundary_hull_points,
            &mut worker.run_boundary_dp_scratch,
            roi,
            &mut worker.roi_quads,
        );
        let trace_ns = trace_start
            .map(|start| start.elapsed().as_nanos())
            .unwrap_or(0);
        return Ok((0, trace_ns, added));
    } else if args.quad_proposal_mode == QuadProposalMode::RoiBox {
        let trace_start = measure.then(Instant::now);
        let added = apply_roi_box_quad_into(args, roi, &mut worker.roi_quads);
        let trace_ns = trace_start
            .map(|start| start.elapsed().as_nanos())
            .unwrap_or(0);
        return Ok((0, trace_ns, added));
    } else if args.quad_proposal_mode == QuadProposalMode::RunBoundaryExtrema {
        let trace_start = measure.then(Instant::now);
        let added = apply_run_boundary_extrema_quads_into(
            args,
            compact_high_pass_run_bands,
            band_count,
            roi,
            &mut worker.roi_quads,
        );
        let trace_ns = trace_start
            .map(|start| start.elapsed().as_nanos())
            .unwrap_or(0);
        return Ok((0, trace_ns, added));
    }

    if args.quad_proposal_mode == QuadProposalMode::DouglasPeuckerSelectiveRunBoundaryExtrema
        && (roi.height <= 40
            || roi.width <= 26
            || aspect_ratio_ge_x1000(roi.width, roi.height, 2153))
    {
        let trace_start = measure.then(Instant::now);
        if let Some(quad) =
            run_boundary_extrema_quad(args, compact_high_pass_run_bands, band_count, roi)
        {
            if should_skip_dp_for_obvious_nontag_roi(roi, quad) {
                worker.roi_quads.items.push(quad);
                let trace_ns = trace_start
                    .map(|start| start.elapsed().as_nanos())
                    .unwrap_or(0);
                return Ok((0, trace_ns, 1));
            }
        }
    }

    let materialize_start = measure.then(Instant::now);
    if args.roi_quads_local_mask
        && args.effective_roi_mask_mode() == RoiMaskMode::Selected
        && args.roi_fill == RoiFill::None
        && args.roi_contour_algorithm
            == eidos_contour::ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing
    {
        let trace_start = measure.then(Instant::now);
        let bands = compact_high_pass_run_bands[..band_count]
            .iter()
            .map(|(_, runs, row_start)| (*row_start, runs));
        match worker
            .quad_finder
            .apply_compact_run_bands_roi_quads_into_no_metrics(
                CandidateQuadFinderCompactRunBandsRoiArgs {
                    frame_width: args.width,
                    frame_height: args.height,
                    bands,
                    roi,
                },
                &mut worker.roi_quads,
            ) {
            Ok(_) => {
                maybe_apply_run_boundary_after_dp(
                    args,
                    compact_high_pass_run_bands,
                    band_count,
                    worker,
                    roi,
                    before_quads,
                );
                let trace_ns = trace_start
                    .map(|start| start.elapsed().as_nanos())
                    .unwrap_or(0);
                return Ok((
                    0,
                    trace_ns,
                    worker.roi_quads.items.len().saturating_sub(before_quads),
                ));
            }
            Err(_) => {
                worker.roi_quads.items.truncate(before_quads);
            }
        }
    }
    if args.effective_roi_mask_mode() == RoiMaskMode::RoiThreshold {
        ensure_box_high_pass_threshold_config(&mut worker.roi_high_pass_threshold, args);
        worker
            .roi_high_pass_threshold
            .apply_roi(RoiThresholdArgs {
                src,
                dst: &mut worker.mask,
                roi,
            })
            .map_err(|err| err.to_string())?;
        let materialize_ns = materialize_start
            .map(|start| start.elapsed().as_nanos())
            .unwrap_or(0);
        let trace_start = measure.then(Instant::now);
        worker
            .quad_finder
            .apply_roi_quads_into(
                CandidateQuadFinderRoiArgs {
                    mask: &worker.mask,
                    roi,
                },
                &mut worker.roi_quads,
            )
            .map_err(|err| err.to_string())?;
        maybe_apply_run_boundary_after_dp(
            args,
            compact_high_pass_run_bands,
            band_count,
            worker,
            roi,
            before_quads,
        );
        let trace_ns = trace_start
            .map(|start| start.elapsed().as_nanos())
            .unwrap_or(0);
        return Ok((
            materialize_ns,
            trace_ns,
            worker.roi_quads.items.len().saturating_sub(before_quads),
        ));
    }

    if args.roi_quads_local_mask {
        let (local_width, local_height, offset) = materialize_compact_run_bands_roi_local(
            compact_high_pass_run_bands,
            band_count,
            args.width,
            args.height,
            &mut worker.local_mask,
            &mut worker.local_mask_filled_spans,
            roi,
        )
        .map_err(|err| err.to_string())?;
        let materialize_ns = materialize_start
            .map(|start| start.elapsed().as_nanos())
            .unwrap_or(0);
        let trace_start = measure.then(Instant::now);
        worker
            .quad_finder
            .apply_contiguous_roi_quads_into_no_metrics(
                &worker.local_mask,
                local_width,
                local_width,
                local_height,
                offset,
                &mut worker.roi_quads,
            )
            .map_err(|err| err.to_string())?;
        match args.quad_proposal_mode {
            QuadProposalMode::DouglasPeuckerPlusRunBoundaryExtrema => {
                apply_local_mask_span_extrema_quad_into(
                    args,
                    local_width,
                    local_height,
                    offset,
                    &worker.local_mask_filled_spans,
                    &mut worker.roi_quads,
                );
            }
            QuadProposalMode::DouglasPeuckerFallbackRunBoundaryExtrema
            | QuadProposalMode::DouglasPeuckerSelectiveRunBoundaryExtrema
                if worker.roi_quads.items.len() == before_quads
                    && roi_area(roi) >= args.fallback_extrema_min_roi_area =>
            {
                apply_local_mask_span_extrema_quad_into(
                    args,
                    local_width,
                    local_height,
                    offset,
                    &worker.local_mask_filled_spans,
                    &mut worker.roi_quads,
                );
            }
            _ => maybe_apply_run_boundary_after_dp(
                args,
                compact_high_pass_run_bands,
                band_count,
                worker,
                roi,
                before_quads,
            ),
        }
        let trace_ns = trace_start
            .map(|start| start.elapsed().as_nanos())
            .unwrap_or(0);
        return Ok((
            materialize_ns,
            trace_ns,
            worker.roi_quads.items.len().saturating_sub(before_quads),
        ));
    }

    materialize_compact_run_bands_roi(
        compact_high_pass_run_bands,
        band_count,
        args.width,
        args.height,
        &mut worker.mask,
        roi,
    )
    .map_err(|err| err.to_string())?;
    let materialize_ns = materialize_start
        .map(|start| start.elapsed().as_nanos())
        .unwrap_or(0);
    let trace_start = measure.then(Instant::now);
    worker
        .quad_finder
        .apply_roi_quads_into(
            CandidateQuadFinderRoiArgs {
                mask: &worker.mask,
                roi,
            },
            &mut worker.roi_quads,
        )
        .map_err(|err| err.to_string())?;
    maybe_apply_run_boundary_after_dp(
        args,
        compact_high_pass_run_bands,
        band_count,
        worker,
        roi,
        before_quads,
    );
    let trace_ns = trace_start
        .map(|start| start.elapsed().as_nanos())
        .unwrap_or(0);
    Ok((
        materialize_ns,
        trace_ns,
        worker.roi_quads.items.len().saturating_sub(before_quads),
    ))
}

#[cfg(feature = "rayon")]
fn maybe_apply_run_boundary_after_dp(
    args: Args,
    compact_high_pass_run_bands: &[CompactHighPassRunBand],
    band_count: usize,
    worker: &mut RoiQuadParallelWorker,
    roi: FrameRoi,
    before_quads: usize,
) {
    match args.quad_proposal_mode {
        QuadProposalMode::DouglasPeuckerPlusRunBoundaryHullDp => {
            apply_run_boundary_hull_dp_quads_into(
                args,
                compact_high_pass_run_bands,
                band_count,
                &mut worker.run_boundary_points,
                &mut worker.run_boundary_hull,
                &mut worker.run_boundary_hull_points,
                &mut worker.run_boundary_dp_scratch,
                roi,
                &mut worker.roi_quads,
            );
        }
        QuadProposalMode::DouglasPeuckerPlusRunBoundaryExtrema => {
            apply_run_boundary_extrema_quads_into(
                args,
                compact_high_pass_run_bands,
                band_count,
                roi,
                &mut worker.roi_quads,
            );
        }
        QuadProposalMode::DouglasPeuckerFallbackRunBoundaryHullDp
            if worker.roi_quads.items.len() == before_quads =>
        {
            apply_run_boundary_hull_dp_quads_into(
                args,
                compact_high_pass_run_bands,
                band_count,
                &mut worker.run_boundary_points,
                &mut worker.run_boundary_hull,
                &mut worker.run_boundary_hull_points,
                &mut worker.run_boundary_dp_scratch,
                roi,
                &mut worker.roi_quads,
            );
        }
        QuadProposalMode::DouglasPeuckerFallbackRunBoundaryExtrema
        | QuadProposalMode::DouglasPeuckerSelectiveRunBoundaryExtrema
            if worker.roi_quads.items.len() == before_quads
                && roi_area(roi) >= args.fallback_extrema_min_roi_area =>
        {
            apply_run_boundary_extrema_quads_into(
                args,
                compact_high_pass_run_bands,
                band_count,
                roi,
                &mut worker.roi_quads,
            );
        }
        _ => {}
    }
}

#[allow(clippy::too_many_arguments)]
#[cfg(feature = "rayon")]
fn process_roi_quads_parallel_compact_runs(
    args: Args,
    src: &FrameLease,
    compact_high_pass_run_bands: &[CompactHighPassRunBand],
    component_rois: &[FrameRoi],
    workers: &mut [RoiQuadParallelWorker],
    roi_quads: &mut ArucoQuads,
    mut deep_timing: Option<&mut RoiQuadDeepTiming>,
) -> Result<(), Box<dyn std::error::Error>> {
    if component_rois.is_empty() {
        return Ok(());
    }
    let worker_count = workers.len().min(component_rois.len()).max(1);
    let band_count = args
        .mask_row_bands
        .max(1)
        .min(args.height)
        .min(compact_high_pass_run_bands.len());

    if worker_count == 1 {
        let worker = &mut workers[0];
        worker.roi_quads.items.clear();
        worker.deep_timing.clear();
        if args.total_deep_stage_timing {
            for roi in component_rois.iter().copied() {
                let (materialize_ns, trace_ns, added) =
                    apply_parallel_worker_compact_run_roi_timed(
                        args,
                        src,
                        compact_high_pass_run_bands,
                        band_count,
                        worker,
                        roi,
                        true,
                    )?;
                worker
                    .deep_timing
                    .record_roi(materialize_ns, trace_ns, roi, added);
                worker
                    .deep_timing
                    .record_trace_rois(std::slice::from_ref(&roi));
            }
        } else {
            for roi in component_rois.iter().copied() {
                apply_parallel_worker_compact_run_roi(
                    args,
                    src,
                    compact_high_pass_run_bands,
                    band_count,
                    worker,
                    roi,
                )
                .map(|_| ())?;
            }
        }
        roi_quads.items.extend_from_slice(&worker.roi_quads.items);
        if let Some(timing) = deep_timing.as_deref_mut() {
            timing.clear();
            timing.merge(worker.deep_timing);
        }
        return Ok(());
    }

    if worker_count == 2 {
        let (left, right) = workers.split_at_mut(1);
        let (left_range, right_range) = area_balanced_two_roi_ranges(component_rois);
        let process_worker = |worker: &mut RoiQuadParallelWorker,
                              range: Option<(usize, usize)>|
         -> Result<(), String> {
            let Some((start, end)) = range else {
                worker.roi_quads.items.clear();
                worker.deep_timing.clear();
                return Ok(());
            };
            worker.roi_quads.items.clear();
            worker.deep_timing.clear();
            if args.total_deep_stage_timing {
                for roi in component_rois[start..end].iter().copied() {
                    let (materialize_ns, trace_ns, added) =
                        apply_parallel_worker_compact_run_roi_timed(
                            args,
                            src,
                            compact_high_pass_run_bands,
                            band_count,
                            worker,
                            roi,
                            true,
                        )?;
                    worker
                        .deep_timing
                        .record_roi(materialize_ns, trace_ns, roi, added);
                    worker
                        .deep_timing
                        .record_trace_rois(std::slice::from_ref(&roi));
                }
            } else {
                for roi in component_rois[start..end].iter().copied() {
                    apply_parallel_worker_compact_run_roi(
                        args,
                        src,
                        compact_high_pass_run_bands,
                        band_count,
                        worker,
                        roi,
                    )
                    .map(|_| ())?;
                }
            }
            Ok(())
        };
        let (left_result, right_result) = rayon::join(
            || process_worker(&mut left[0], left_range),
            || process_worker(&mut right[0], right_range),
        );
        left_result.map_err(|message| std::io::Error::new(std::io::ErrorKind::Other, message))?;
        right_result.map_err(|message| std::io::Error::new(std::io::ErrorKind::Other, message))?;
        roi_quads.items.extend_from_slice(&left[0].roi_quads.items);
        roi_quads.items.extend_from_slice(&right[0].roi_quads.items);
        if let Some(timing) = deep_timing.as_deref_mut() {
            timing.clear();
            timing.merge(left[0].deep_timing);
            timing.merge(right[0].deep_timing);
        }
        return Ok(());
    }

    let ranges = area_balanced_roi_ranges(component_rois, worker_count);
    let results: Vec<Result<(), String>> = workers[..worker_count]
        .par_iter_mut()
        .enumerate()
        .map(|(worker_index, worker)| {
            let Some((start, end)) = ranges.get(worker_index).copied() else {
                worker.roi_quads.items.clear();
                worker.deep_timing.clear();
                return Ok(());
            };
            worker.roi_quads.items.clear();
            worker.deep_timing.clear();
            if args.total_deep_stage_timing {
                for roi in component_rois[start..end].iter().copied() {
                    let (materialize_ns, trace_ns, added) =
                        apply_parallel_worker_compact_run_roi_timed(
                            args,
                            src,
                            compact_high_pass_run_bands,
                            band_count,
                            worker,
                            roi,
                            true,
                        )?;
                    worker
                        .deep_timing
                        .record_roi(materialize_ns, trace_ns, roi, added);
                    worker
                        .deep_timing
                        .record_trace_rois(std::slice::from_ref(&roi));
                }
            } else {
                for roi in component_rois[start..end].iter().copied() {
                    apply_parallel_worker_compact_run_roi(
                        args,
                        src,
                        compact_high_pass_run_bands,
                        band_count,
                        worker,
                        roi,
                    )
                    .map(|_| ())?;
                }
            }
            Ok(())
        })
        .collect();
    for result in results {
        result.map_err(|message| std::io::Error::new(std::io::ErrorKind::Other, message))?;
    }
    for worker in workers[..worker_count].iter() {
        roi_quads.items.extend_from_slice(&worker.roi_quads.items);
    }
    if let Some(timing) = deep_timing.as_deref_mut() {
        timing.clear();
        for worker in workers[..worker_count].iter() {
            timing.merge(worker.deep_timing);
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn process_roi_quads_serial(
    args: Args,
    src: &FrameLease,
    raw_frame: &[u8],
    mask: &mut MaskFrame,
    run_image: &RunImage,
    high_pass_run_bands: &[HighPassRunBand],
    compact_high_pass_run_bands: &[CompactHighPassRunBand],
    bitmask_image: &BitMaskImage,
    compact_run_image: &CompactRunImage,
    weak_compact_run_image: &CompactRunImage,
    roi_high_pass_threshold: &mut BoxLocalHighPassThreshold,
    quad_finder: &mut CandidateQuadFinder,
    min_rect_contours: &mut ContourFinder,
    single_trace_contours: &mut ContourFinder,
    single_trace_quad_extractor: &mut ContourQuadExtractor,
    hull_dp_scratch: &mut DouglasPeuckerQuadScratch,
    large_roi_tiles: &mut Vec<FrameRoi>,
    component_rois: &[FrameRoi],
    roi_morph_scratch: &mut RoiMorphScratch,
    roi_quads: &mut ArucoQuads,
    mut deep_timing: Option<&mut RoiQuadDeepTiming>,
) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(timing) = deep_timing.as_deref_mut() {
        timing.clear();
    }
    let roi_fill_enabled = args.roi_fill != RoiFill::None;
    let large_roi_split_enabled = args.large_roi_split_area > 0
        && args.large_roi_split_tile > 0
        && matches!(
            args.quad_proposal_mode,
            QuadProposalMode::DouglasPeucker
                | QuadProposalMode::DouglasPeuckerPlusHull
                | QuadProposalMode::DouglasPeuckerFallbackRunBoundaryHullDp
        );
    for roi in component_rois.iter().copied() {
        let before_quads = roi_quads.items.len();
        let materialize_start = args.total_deep_stage_timing.then(Instant::now);
        prepare_roi_quad_mask(
            args,
            src,
            raw_frame,
            mask,
            roi,
            Some(run_image),
            if args.run_bands_direct && args.mask_row_bands > 1 {
                Some((
                    high_pass_run_bands,
                    args.mask_row_bands
                        .max(1)
                        .min(args.height)
                        .min(high_pass_run_bands.len()),
                ))
            } else {
                None
            },
            if args.binary_path == BinaryPath::CompactRuns
                && args.run_bands_direct
                && args.mask_row_bands > 1
            {
                Some((
                    compact_high_pass_run_bands,
                    args.mask_row_bands
                        .max(1)
                        .min(args.height)
                        .min(compact_high_pass_run_bands.len()),
                ))
            } else {
                None
            },
            Some(bitmask_image),
            Some(
                if args.effective_roi_mask_mode() == RoiMaskMode::FullWeakRuns {
                    weak_compact_run_image
                } else {
                    compact_run_image
                },
            ),
            roi_high_pass_threshold,
        )?;
        let materialize_ns = materialize_start
            .map(|start| start.elapsed().as_nanos())
            .unwrap_or(0);
        let trace_start = args.total_deep_stage_timing.then(Instant::now);
        if roi_fill_enabled {
            apply_roi_fill_if_requested(args, mask, roi, roi_morph_scratch)?;
        }
        if large_roi_split_enabled && roi_area(roi) >= args.large_roi_split_area as usize {
            collect_large_roi_active_tiles(mask, roi, args, large_roi_tiles)?;
        } else {
            large_roi_tiles.clear();
            large_roi_tiles.push(roi);
        }
        if let Some(timing) = deep_timing.as_deref_mut() {
            timing.record_trace_rois(large_roi_tiles);
        }
        for trace_roi in large_roi_tiles.iter().copied() {
            let trace_before_quads = roi_quads.items.len();
            if args.quad_single_trace_plus_hull
                && matches!(
                    args.quad_proposal_mode,
                    QuadProposalMode::DouglasPeuckerPlusHull
                )
            {
                let added = apply_roi_dp_plus_hull_single_trace_quads_into(
                    args,
                    single_trace_contours,
                    single_trace_quad_extractor,
                    hull_dp_scratch,
                    roi_morph_scratch,
                    mask,
                    trace_roi,
                    roi_quads,
                )?;
                if added == 0
                    && args.effective_roi_mask_mode() == RoiMaskMode::RetryFrameWeakIfNoQuad
                {
                    threshold_roi_full_context_from_gray(
                        raw_frame,
                        args.width,
                        args.height,
                        args.effective_roi_mask_radius(),
                        args.roi_mask_offset.unwrap_or(0),
                        mask,
                        trace_roi,
                    )?;
                    if roi_fill_enabled {
                        apply_roi_fill_if_requested(args, mask, trace_roi, roi_morph_scratch)?;
                    }
                    apply_roi_dp_plus_hull_single_trace_quads_into(
                        args,
                        single_trace_contours,
                        single_trace_quad_extractor,
                        hull_dp_scratch,
                        roi_morph_scratch,
                        mask,
                        trace_roi,
                        roi_quads,
                    )?;
                }
            } else {
                let added = if std::env::var_os("EIDOS_WEAK_RESCUE_DEBUG").is_some()
                    && roi_area(trace_roi) >= 200_000
                {
                    quad_finder.set_contour_metrics_level(CvMetricsLevel::Detailed);
                    let (added, report) = quad_finder.apply_roi_quads_into_with_report(
                        CandidateQuadFinderRoiArgs {
                            mask,
                            roi: trace_roi,
                        },
                        roi_quads,
                    )?;
                    eprintln!(
                        "roi_trace_report roi={}:{}:{}:{} contours={} points={} accepted={} rejected={} contour_us={} label_us={} raster_us={} filter_us={} bg_us={} bg_clear_us={} bg_scan_us={}",
                        trace_roi.x,
                        trace_roi.y,
                        trace_roi.width,
                        trace_roi.height,
                        report.contour_count,
                        report.contour_point_count,
                        report.accepted_count,
                        report.rejected_count,
                        report.contour_elapsed.as_micros(),
                        report.contour_label_setup_elapsed.as_micros(),
                        report.contour_raster_follow_elapsed.as_micros(),
                        report.filter_elapsed.as_micros(),
                        report.contour_background_elapsed.as_micros(),
                        report.contour_background_clear_elapsed.as_micros(),
                        report.contour_background_scan_elapsed.as_micros()
                    );
                    added
                } else {
                    quad_finder.apply_roi_quads_into(
                        CandidateQuadFinderRoiArgs {
                            mask,
                            roi: trace_roi,
                        },
                        roi_quads,
                    )?
                };
                if added == 0
                    && args.effective_roi_mask_mode() == RoiMaskMode::RetryFrameWeakIfNoQuad
                {
                    threshold_roi_full_context_from_gray(
                        raw_frame,
                        args.width,
                        args.height,
                        args.effective_roi_mask_radius(),
                        args.roi_mask_offset.unwrap_or(0),
                        mask,
                        trace_roi,
                    )?;
                    if roi_fill_enabled {
                        apply_roi_fill_if_requested(args, mask, trace_roi, roi_morph_scratch)?;
                    }
                    quad_finder.apply_roi_quads_into(
                        CandidateQuadFinderRoiArgs {
                            mask,
                            roi: trace_roi,
                        },
                        roi_quads,
                    )?;
                }
                apply_quad_proposal_mode(
                    args,
                    min_rect_contours,
                    hull_dp_scratch,
                    quad_finder,
                    mask,
                    trace_roi,
                    trace_before_quads,
                    roi_quads,
                    roi_morph_scratch,
                )?;
            }
        }
        if let Some(timing) = deep_timing.as_deref_mut() {
            timing.record_roi(
                materialize_ns,
                trace_start
                    .map(|start| start.elapsed().as_nanos())
                    .unwrap_or(0),
                roi,
                roi_quads.items.len().saturating_sub(before_quads),
            );
        }
    }
    Ok(())
}

fn apply_roi_min_area_rect_quads_into(
    args: Args,
    contours: &mut ContourFinder,
    mask: &MaskFrame,
    roi: FrameRoi,
    dst: &mut ArucoQuads,
) -> Result<usize, Box<dyn std::error::Error>> {
    let (roi_contours, _) =
        contours.apply_roi_with_measurements(ContourFinderRoiArgs { mask, roi })?;
    let start_len = dst.items.len();
    for contour in &roi_contours.items {
        let Some(rect) = min_area_rect(contour) else {
            continue;
        };
        let width = rect.size.width.abs();
        let height = rect.size.height.abs();
        if width < args.min_width as f32 || height < args.min_height as f32 {
            continue;
        }
        let min_side = width.min(height).max(1.0);
        let max_side = width.max(height);
        let aspect_x100 = (max_side * 100.0 / min_side).round() as u32;
        if aspect_x100 < args.min_aspect_x100 || aspect_x100 > args.max_aspect_x100 {
            continue;
        }
        let area = width * height;
        if area < args.min_area as f32 || area > args.max_area as f32 {
            continue;
        }
        dst.items.push(ArucoQuad {
            corners: rect.corners().map(|point| PointI {
                x: point.x.round() as i32,
                y: point.y.round() as i32,
            }),
        });
    }
    Ok(dst.items.len().saturating_sub(start_len))
}

fn apply_roi_side_line_fit_quads_into(
    args: Args,
    contours: &mut ContourFinder,
    mask: &MaskFrame,
    roi: FrameRoi,
    dst: &mut ArucoQuads,
) -> Result<usize, Box<dyn std::error::Error>> {
    let (roi_contours, _) =
        contours.apply_roi_with_measurements(ContourFinderRoiArgs { mask, roi })?;
    let start_len = dst.items.len();
    for contour in &roi_contours.items {
        let Some(quad) = contour_side_line_fit_quad(contour) else {
            continue;
        };
        if !quad_passes_size_filters(quad, args) {
            continue;
        }
        dst.items.push(quad);
    }
    Ok(dst.items.len().saturating_sub(start_len))
}

fn apply_roi_hull_dp_quads_into(
    args: Args,
    contours: &mut ContourFinder,
    scratch: &mut DouglasPeuckerQuadScratch,
    roi_morph_scratch: &mut RoiMorphScratch,
    mask: &MaskFrame,
    roi: FrameRoi,
    dst: &mut ArucoQuads,
) -> Result<usize, Box<dyn std::error::Error>> {
    let (roi_contours, _) =
        contours.apply_roi_with_measurements(ContourFinderRoiArgs { mask, roi })?;
    let start_len = dst.items.len();
    let config = DouglasPeuckerConfig {
        epsilon: 0.0,
        closed: true,
        epsilon_policy: DouglasPeuckerEpsilonPolicy::PerimeterFraction {
            fraction: args.quad_dp_fraction_x1000 as f32 / 1000.0,
            min: args.quad_dp_min_x100 as f32 / 100.0,
        },
    };
    for contour in &roi_contours.items {
        if contour.points.len() < args.quad_hull_min_points {
            continue;
        }
        convex_hull_into(
            contour,
            &mut roi_morph_scratch.hull,
            &mut roi_morph_scratch.hull_points,
        );
        if roi_morph_scratch.hull_points.len() < 4 {
            continue;
        }
        let hull_contour = Contour {
            points: std::mem::take(&mut roi_morph_scratch.hull_points),
        };
        let candidate = approximate_quad_douglas_peucker(&hull_contour, config, scratch);
        roi_morph_scratch.hull_points = hull_contour.points;
        let Some(candidate) = candidate else {
            continue;
        };
        let quad = ArucoQuad {
            corners: candidate.quad.corners.map(|point| PointI {
                x: point.x.round() as i32,
                y: point.y.round() as i32,
            }),
        };
        if !quad_passes_size_filters(quad, args) {
            continue;
        }
        dst.items.push(quad);
    }
    Ok(dst.items.len().saturating_sub(start_len))
}

fn apply_roi_dp_plus_hull_single_trace_quads_into(
    args: Args,
    contours: &mut ContourFinder,
    extractor: &mut ContourQuadExtractor,
    scratch: &mut DouglasPeuckerQuadScratch,
    roi_morph_scratch: &mut RoiMorphScratch,
    mask: &MaskFrame,
    roi: FrameRoi,
    dst: &mut ArucoQuads,
) -> Result<usize, Box<dyn std::error::Error>> {
    let (roi_contours, measurements) =
        contours.apply_roi_with_measurements(ContourFinderRoiArgs { mask, roi })?;
    let start_len = dst.items.len();
    let (candidates, _) = extractor.apply_with_measurements(roi_contours, measurements)?;
    dst.items.reserve(candidates.items.len());
    for candidate in &candidates.items {
        dst.items.push(ArucoQuad {
            corners: candidate.quad.corners.map(|point| PointI {
                x: point.x.round() as i32,
                y: point.y.round() as i32,
            }),
        });
    }
    let dp_quads = dst.items.len().saturating_sub(start_len);
    if should_apply_plus_hull_after_dp(args, roi, dp_quads) {
        let config = DouglasPeuckerConfig {
            epsilon: 0.0,
            closed: true,
            epsilon_policy: DouglasPeuckerEpsilonPolicy::PerimeterFraction {
                fraction: args.quad_dp_fraction_x1000 as f32 / 1000.0,
                min: args.quad_dp_min_x100 as f32 / 100.0,
            },
        };
        for contour in &roi_contours.items {
            if contour.points.len() < args.quad_hull_min_points {
                continue;
            }
            convex_hull_into(
                contour,
                &mut roi_morph_scratch.hull,
                &mut roi_morph_scratch.hull_points,
            );
            if roi_morph_scratch.hull_points.len() < 4 {
                continue;
            }
            let hull_contour = Contour {
                points: std::mem::take(&mut roi_morph_scratch.hull_points),
            };
            let candidate = approximate_quad_douglas_peucker(&hull_contour, config, scratch);
            roi_morph_scratch.hull_points = hull_contour.points;
            let Some(candidate) = candidate else {
                continue;
            };
            let quad = ArucoQuad {
                corners: candidate.quad.corners.map(|point| PointI {
                    x: point.x.round() as i32,
                    y: point.y.round() as i32,
                }),
            };
            if !quad_passes_size_filters(quad, args) {
                continue;
            }
            dst.items.push(quad);
        }
    }
    Ok(dst.items.len().saturating_sub(start_len))
}

fn contour_side_line_fit_quad(contour: &Contour) -> Option<ArucoQuad> {
    if contour.points.len() < 8 {
        return None;
    }
    let rect = min_area_rect(contour)?;
    let rect_corners = rect.corners();
    let mut side_points: [Vec<(f32, f32)>; 4] = std::array::from_fn(|_| Vec::new());
    for point in &contour.points {
        let p = (point.x as f32, point.y as f32);
        let mut best_side = 0usize;
        let mut best_distance = f32::INFINITY;
        for i in 0..4 {
            let a = rect_corners[i];
            let b = rect_corners[(i + 1) & 3];
            let distance = point_segment_distance2(p, (a.x, a.y), (b.x, b.y));
            if distance < best_distance {
                best_distance = distance;
                best_side = i;
            }
        }
        side_points[best_side].push(p);
    }

    let mut lines = [FitLine::default(); 4];
    for i in 0..4 {
        if side_points[i].len() < 2 {
            return None;
        }
        lines[i] = fit_line_pca(&side_points[i])?;
    }

    let mut corners = [PointI { x: 0, y: 0 }; 4];
    for i in 0..4 {
        let point = intersect_fit_lines(lines[(i + 3) & 3], lines[i])?;
        if !point.0.is_finite() || !point.1.is_finite() {
            return None;
        }
        corners[i] = PointI {
            x: point.0.round() as i32,
            y: point.1.round() as i32,
        };
    }
    Some(ArucoQuad { corners })
}

fn quad_passes_size_filters(quad: ArucoQuad, args: Args) -> bool {
    let mut min_x = i32::MAX;
    let mut min_y = i32::MAX;
    let mut max_x = i32::MIN;
    let mut max_y = i32::MIN;
    for point in quad.corners {
        min_x = min_x.min(point.x);
        min_y = min_y.min(point.y);
        max_x = max_x.max(point.x);
        max_y = max_y.max(point.y);
    }
    let width = max_x.saturating_sub(min_x) as u32;
    let height = max_y.saturating_sub(min_y) as u32;
    if width < args.min_width || height < args.min_height {
        return false;
    }
    let min_side = width.min(height).max(1);
    let max_side = width.max(height);
    let aspect_x100 = max_side.saturating_mul(100) / min_side;
    if aspect_x100 < args.min_aspect_x100 || aspect_x100 > args.max_aspect_x100 {
        return false;
    }
    let area = quad_area(&quad);
    area >= args.min_area as f32 && area <= args.max_area as f32
}

#[derive(Clone, Copy, Default)]
struct FitLine {
    point: (f32, f32),
    dir: (f32, f32),
}

fn point_segment_distance2(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let vx = b.0 - a.0;
    let vy = b.1 - a.1;
    let wx = p.0 - a.0;
    let wy = p.1 - a.1;
    let len2 = vx * vx + vy * vy;
    if len2 <= f32::EPSILON {
        return (p.0 - a.0).powi(2) + (p.1 - a.1).powi(2);
    }
    let t = ((wx * vx + wy * vy) / len2).clamp(0.0, 1.0);
    let q = (a.0 + t * vx, a.1 + t * vy);
    (p.0 - q.0).powi(2) + (p.1 - q.1).powi(2)
}

fn fit_line_pca(points: &[(f32, f32)]) -> Option<FitLine> {
    let inv_len = 1.0 / points.len() as f32;
    let mut cx = 0.0f32;
    let mut cy = 0.0f32;
    for point in points {
        cx += point.0;
        cy += point.1;
    }
    cx *= inv_len;
    cy *= inv_len;

    let mut sxx = 0.0f32;
    let mut sxy = 0.0f32;
    let mut syy = 0.0f32;
    for point in points {
        let x = point.0 - cx;
        let y = point.1 - cy;
        sxx += x * x;
        sxy += x * y;
        syy += y * y;
    }
    let angle = 0.5 * (2.0 * sxy).atan2(sxx - syy);
    let dir = (angle.cos(), angle.sin());
    if !dir.0.is_finite() || !dir.1.is_finite() {
        return None;
    }
    Some(FitLine {
        point: (cx, cy),
        dir,
    })
}

fn intersect_fit_lines(a: FitLine, b: FitLine) -> Option<(f32, f32)> {
    let cross = a.dir.0 * b.dir.1 - a.dir.1 * b.dir.0;
    if cross.abs() <= 1.0e-4 {
        return None;
    }
    let dx = b.point.0 - a.point.0;
    let dy = b.point.1 - a.point.1;
    let t = (dx * b.dir.1 - dy * b.dir.0) / cross;
    Some((a.point.0 + t * a.dir.0, a.point.1 + t * a.dir.1))
}

fn postprocess_detections_for_rescue_trigger(
    args: Args,
    gray: &[u8],
    detections: &mut ArucoDetections,
) {
    let debug = std::env::var_os("EIDOS_POSTPROCESS_DEBUG").is_some();
    if debug {
        eprintln!("post_rescue_start={}", detection_ids_csv(detections));
    }
    dedup_detections_if_requested(args, gray, detections);
    if debug {
        eprintln!("post_rescue_after_dedup={}", detection_ids_csv(detections));
    }
    dedup_near_duplicate_detection_outputs(detections);
    if debug {
        eprintln!(
            "post_rescue_after_near_dedup={}",
            detection_ids_csv(detections)
        );
    }
    filter_edge_clipped_detections(args, gray, detections);
    if debug {
        eprintln!("post_rescue_after_edge={}", detection_ids_csv(detections));
    }
    filter_detection_ids_if_requested(args, detections);
    if debug {
        eprintln!("post_rescue_after_id={}", detection_ids_csv(detections));
    }
    filter_detection_hamming_if_requested(args, detections);
    if debug {
        eprintln!("post_rescue_after_hamming={}", detection_ids_csv(detections));
    }
    filter_detection_grid_score_if_requested(args, gray, detections);
    if debug {
        eprintln!("post_rescue_after_grid={}", detection_ids_csv(detections));
    }
    filter_detection_border_if_requested(args, gray, detections);
    if debug {
        eprintln!("post_rescue_after_border={}", detection_ids_csv(detections));
    }
}

fn postprocess_detections(args: Args, gray: &[u8], detections: &mut ArucoDetections) {
    let debug = std::env::var_os("EIDOS_POSTPROCESS_DEBUG").is_some();
    if debug {
        eprintln!("post_final_start={}", detection_ids_csv(detections));
    }
    postprocess_detections_for_rescue_trigger(args, gray, detections);
    if debug {
        eprintln!("post_final_after_trigger={}", detection_ids_csv(detections));
    }
    refine_detection_border_if_requested(args, gray, detections);
    if debug {
        eprintln!("post_final_after_refine_border={}", detection_ids_csv(detections));
    }
    refine_detection_grid_if_requested(args, gray, detections);
    if debug {
        eprintln!("post_final_after_refine_grid={}", detection_ids_csv(detections));
    }
    refine_detection_edges_if_requested(args, gray, detections);
    if debug {
        eprintln!("post_final_after_refine_edges={}", detection_ids_csv(detections));
    }
    normalize_detection_corners_if_requested(args, detections);
    if debug {
        eprintln!("post_final_after_normalize={}", detection_ids_csv(detections));
    }
    dedup_detections_spatial_if_requested(args, detections);
    if debug {
        eprintln!("post_final_after_spatial={}", detection_ids_csv(detections));
    }
    dedup_near_duplicate_detection_outputs(detections);
    if debug {
        eprintln!("post_final_after_near={}", detection_ids_csv(detections));
    }
    expand_detection_output_quads_if_requested(args, detections);
    if debug {
        eprintln!("post_final_after_expand={}", detection_ids_csv(detections));
    }
}

fn filter_edge_clipped_detections(args: Args, gray: &[u8], detections: &mut ArucoDetections) {
    let margin = args.detection_edge_margin_px.max(0);
    let max_x = args.width.saturating_sub(1) as i32;
    let max_y = args.height.saturating_sub(1) as i32;
    detections.items.retain(|detection| {
        let mut near_margin = false;
        let mut boundary_corners = 0usize;
        for corner in detection.quad.corners {
            if corner.x < 0 || corner.y < 0 || corner.x > max_x || corner.y > max_y {
                return false;
            }
            let on_boundary =
                corner.x == 0 || corner.y == 0 || corner.x == max_x || corner.y == max_y;
            if on_boundary {
                boundary_corners += 1;
            }
            near_margin |= on_boundary
                || (margin > 0
                    && (corner.x <= margin
                        || corner.y <= margin
                        || corner.x >= max_x - margin
                        || corner.y >= max_y - margin));
        }
        if boundary_corners >= 2 {
            return false;
        }

        if !near_margin {
            return true;
        }

        quad_border_mean(detection.quad, gray, args.width, args.height)
            .map(|mean| mean <= 80.0)
            .unwrap_or(false)
    });
}

fn filter_detection_ids_if_requested(args: Args, detections: &mut ArucoDetections) {
    if args.detection_min_id.is_none() && args.detection_max_id.is_none() {
        return;
    }
    detections.filter_ids(DetectionIdFilterConfig {
        min_id: args.detection_min_id,
        max_id: args.detection_max_id,
    });
}

fn filter_detection_hamming_if_requested(args: Args, detections: &mut ArucoDetections) {
    let Some(max_hamming) = args.detection_max_hamming else {
        return;
    };
    detections
        .items
        .retain(|detection| detection.hamming_distance <= max_hamming);
}

fn filter_detection_grid_score_if_requested(
    args: Args,
    gray: &[u8],
    detections: &mut ArucoDetections,
) {
    let Some(min_score_x100) = args.detection_min_grid_score_x100 else {
        return;
    };
    let dict = dictionary(args.dictionary);
    let min_score = min_score_x100 as f32 / 100.0;
    detections.items.retain(|detection| {
        let Some(grid) = BitGrid::from_marker(dict, detection.id, detection.rotation) else {
            return false;
        };
        quad_grid_score(detection.quad, &grid, gray, args.width, args.height)
            .map(|score| score >= min_score)
            .unwrap_or(false)
    });
}

fn filter_detection_border_if_requested(args: Args, gray: &[u8], detections: &mut ArucoDetections) {
    let Some(max_border_mean) = args.detection_max_border_mean else {
        return;
    };
    detections.items.retain(|detection| {
        quad_border_mean(detection.quad, gray, args.width, args.height)
            .map(|mean| mean <= f32::from(max_border_mean))
            .unwrap_or(false)
    });
}

fn refine_detection_border_if_requested(args: Args, gray: &[u8], detections: &mut ArucoDetections) {
    if !args.detection_refine_border {
        return;
    }
    for detection in &mut detections.items {
        if let Some(refined) =
            refine_quad_by_border_darkness(detection.quad, gray, args.width, args.height, args)
        {
            detection.quad = refined;
        }
    }
}

fn refine_detection_grid_if_requested(args: Args, gray: &[u8], detections: &mut ArucoDetections) {
    if !args.detection_refine_grid {
        return;
    }
    let dict = dictionary(args.dictionary);
    for detection in &mut detections.items {
        let Some(grid) = BitGrid::from_marker(dict, detection.id, detection.rotation) else {
            continue;
        };
        if let Some(refined) = refine_quad_by_grid_score(detection.quad, &grid, gray, args) {
            detection.quad = refined;
        }
    }
}

fn refine_quad_by_grid_score(
    quad: ArucoQuad,
    grid: &BitGrid,
    gray: &[u8],
    args: Args,
) -> Option<ArucoQuad> {
    let mut best_quad = quad;
    let mut best_score = quad_grid_score(quad, grid, gray, args.width, args.height)?;
    let center = detection_center(&quad);
    for scale_x100 in [92, 96, 100, 104, 108, 112] {
        let scale = scale_x100 as f32 / 100.0;
        let candidate = scale_quad_about_center(quad, scale);
        if !quad_passes_size_filters(candidate, args) {
            continue;
        }
        if let Some(score) = quad_grid_score(candidate, grid, gray, args.width, args.height) {
            if score > best_score + 8.0 {
                best_score = score;
                best_quad = candidate;
            }
        }
    }

    for step in [3, 2, 1] {
        let mut improved = true;
        while improved {
            improved = false;
            for corner in 0..4 {
                let base = best_quad;
                for dy in [-step, 0, step] {
                    for dx in [-step, 0, step] {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        let mut candidate = base;
                        candidate.corners[corner].x += dx;
                        candidate.corners[corner].y += dy;
                        if !quad_passes_size_filters(candidate, args)
                            || quad_center_distance(candidate, center) > 8.0
                        {
                            continue;
                        }
                        if let Some(score) =
                            quad_grid_score(candidate, grid, gray, args.width, args.height)
                        {
                            if score > best_score + 4.0 {
                                best_score = score;
                                best_quad = candidate;
                                improved = true;
                            }
                        }
                    }
                }
            }
        }
    }
    (best_quad != quad).then_some(best_quad)
}

fn quad_center_distance(quad: ArucoQuad, center: (f32, f32)) -> f32 {
    let next = detection_center(&quad);
    ((next.0 - center.0).powi(2) + (next.1 - center.1).powi(2)).sqrt()
}

fn quad_grid_score(
    quad: ArucoQuad,
    grid: &BitGrid,
    gray: &[u8],
    width: usize,
    height: usize,
) -> Option<f32> {
    if gray.len() < width.saturating_mul(height) {
        return None;
    }
    let marker_size = grid.size() as usize;
    let sample_size = marker_size + 2;
    let mut white_sum = 0u32;
    let mut white_count = 0u32;
    let mut black_sum = 0u32;
    let mut black_count = 0u32;
    for gy in 0..sample_size {
        for gx in 0..sample_size {
            let expected_white =
                if gx == 0 || gy == 0 || gx + 1 == sample_size || gy + 1 == sample_size {
                    false
                } else {
                    grid.bit(gx - 1, gy - 1)
                };
            let u = (gx as f32 + 0.5) / sample_size as f32;
            let v = (gy as f32 + 0.5) / sample_size as f32;
            let point = sample_aruco_quad_point(quad, u, v);
            let value = sample_gray_mean3x3(gray, width, height, point.0, point.1)?;
            if expected_white {
                white_sum += u32::from(value);
                white_count += 1;
            } else {
                black_sum += u32::from(value);
                black_count += 1;
            }
        }
    }
    if white_count == 0 || black_count == 0 {
        return None;
    }
    let white_mean = white_sum as f32 / white_count as f32;
    let black_mean = black_sum as f32 / black_count as f32;
    Some(white_mean - black_mean)
}

fn sample_gray_mean3x3(gray: &[u8], width: usize, height: usize, x: f32, y: f32) -> Option<u8> {
    let cx = x.round() as i32;
    let cy = y.round() as i32;
    let mut sum = 0u32;
    let mut count = 0u32;
    for dy in -1..=1 {
        for dx in -1..=1 {
            let x = cx + dx;
            let y = cy + dy;
            if x < 0 || y < 0 || x >= width as i32 || y >= height as i32 {
                return None;
            }
            sum += u32::from(gray[y as usize * width + x as usize]);
            count += 1;
        }
    }
    Some((sum / count) as u8)
}

fn refine_quad_by_border_darkness(
    quad: ArucoQuad,
    gray: &[u8],
    width: usize,
    height: usize,
    args: Args,
) -> Option<ArucoQuad> {
    let current = quad_border_mean(quad, gray, width, height)?;
    if current < args.detection_refine_border_mean_min as f32 {
        return None;
    }
    let max_scale = (args.detection_refine_border_max_scale_x100.max(100) as f32) / 100.0;
    let mut best_quad = quad;
    let mut best_score = current;
    let mut scale = 1.04f32;
    while scale <= max_scale + 0.001 {
        let candidate = scale_quad_about_center(quad, scale);
        if !quad_passes_size_filters(candidate, args) {
            scale += 0.04;
            continue;
        }
        let Some(score) = quad_border_mean(candidate, gray, width, height) else {
            scale += 0.04;
            continue;
        };
        if score + 2.0 < best_score {
            best_score = score;
            best_quad = candidate;
        }
        scale += 0.04;
    }
    (best_quad != quad).then_some(best_quad)
}

fn scale_quad_about_center(quad: ArucoQuad, scale: f32) -> ArucoQuad {
    let center = detection_center(&quad);
    let mut corners = [PointI { x: 0, y: 0 }; 4];
    for (dst, point) in corners.iter_mut().zip(quad.corners) {
        let x = center.0 + (point.x as f32 - center.0) * scale;
        let y = center.1 + (point.y as f32 - center.1) * scale;
        *dst = PointI {
            x: x.round() as i32,
            y: y.round() as i32,
        };
    }
    ArucoQuad { corners }
}

fn quad_border_mean(quad: ArucoQuad, gray: &[u8], width: usize, height: usize) -> Option<f32> {
    if gray.len() < width.saturating_mul(height) {
        return None;
    }
    let mut sum = 0u32;
    let mut count = 0u32;
    const GRID: usize = 8;
    for gy in 0..GRID {
        for gx in 0..GRID {
            if gx != 0 && gy != 0 && gx + 1 != GRID && gy + 1 != GRID {
                continue;
            }
            let u = (gx as f32 + 0.5) / GRID as f32;
            let v = (gy as f32 + 0.5) / GRID as f32;
            let point = sample_aruco_quad_point(quad, u, v);
            sum += u32::from(sample_gray_nearest(gray, width, height, point.0, point.1)?);
            count += 1;
        }
    }
    (count > 0).then_some(sum as f32 / count as f32)
}

fn sample_aruco_quad_point(quad: ArucoQuad, u: f32, v: f32) -> (f32, f32) {
    let p0 = quad.corners[0];
    let p1 = quad.corners[1];
    let p2 = quad.corners[2];
    let p3 = quad.corners[3];
    let x = (1.0 - u) * (1.0 - v) * p0.x as f32
        + u * (1.0 - v) * p1.x as f32
        + u * v * p2.x as f32
        + (1.0 - u) * v * p3.x as f32;
    let y = (1.0 - u) * (1.0 - v) * p0.y as f32
        + u * (1.0 - v) * p1.y as f32
        + u * v * p2.y as f32
        + (1.0 - u) * v * p3.y as f32;
    (x, y)
}

fn normalize_detection_corners_if_requested(args: Args, detections: &mut ArucoDetections) {
    if !args.detection_corners_top_left {
        return;
    }
    for detection in &mut detections.items {
        detection.quad = quad_start_marker_top_left(detection.quad, detection.rotation);
    }
}

fn refine_detection_edges_if_requested(args: Args, gray: &[u8], detections: &mut ArucoDetections) {
    if !args.detection_refine_edges {
        return;
    }
    for detection in &mut detections.items {
        let refined = if args.detection_refine_side_offset {
            refine_quad_side_offsets_from_gray(detection.quad, gray, args.width, args.height, args)
        } else {
            refine_quad_edges_from_gray(detection.quad, gray, args.width, args.height, args)
        };
        if let Some(refined) = refined {
            detection.quad = refined;
        }
        if args.detection_refine_corners_local {
            if let Some(refined) = refine_quad_corners_local_from_gray(
                detection.quad,
                gray,
                args.width,
                args.height,
                args,
            ) {
                detection.quad = refined;
            }
        }
    }
}

fn predecode_refine_quads_if_requested(args: Args, gray: &[u8], quads: &mut ArucoQuads) {
    if !args.predecode_refine_edges {
        return;
    }
    for quad in &mut quads.items {
        let refined = if args.detection_refine_side_offset {
            refine_quad_side_offsets_from_gray(*quad, gray, args.width, args.height, args)
        } else {
            refine_quad_edges_from_gray(*quad, gray, args.width, args.height, args)
        };
        if let Some(refined) = refined {
            *quad = refined;
        }
    }
}

fn refine_quad_corners_local_from_gray(
    quad: ArucoQuad,
    gray: &[u8],
    width: usize,
    height: usize,
    args: Args,
) -> Option<ArucoQuad> {
    if gray.len() < width.saturating_mul(height) {
        return None;
    }
    let mut points = [(0.0f32, 0.0f32); 4];
    for (dst, src) in points.iter_mut().zip(quad.corners) {
        *dst = (src.x as f32, src.y as f32);
    }
    if signed_area2_points(points).abs() <= f32::EPSILON {
        return None;
    }

    let search = args.detection_refine_search_px.clamp(2, 12);
    let original_center = detection_center(&quad);
    let mut changed = false;
    for corner in 0..4 {
        let original = points[corner];
        let mut best_point = original;
        let mut best_score = corner_border_score(points, corner, gray, width, height)?;
        for dy in -search..=search {
            for dx in -search..=search {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let dist2 = (dx * dx + dy * dy) as f32;
                if dist2 > (search * search) as f32 {
                    continue;
                }
                let candidate_point = (original.0 + dx as f32, original.1 + dy as f32);
                if candidate_point.0 < -2.0
                    || candidate_point.1 < -2.0
                    || candidate_point.0 > width as f32 + 1.0
                    || candidate_point.1 > height as f32 + 1.0
                {
                    continue;
                }
                let mut candidate_points = points;
                candidate_points[corner] = candidate_point;
                let candidate_quad = points_to_quad(candidate_points);
                if !quad_passes_size_filters(candidate_quad, args)
                    || quad_center_distance(candidate_quad, original_center) > 8.0
                {
                    continue;
                }
                let Some(score) =
                    corner_border_score(candidate_points, corner, gray, width, height)
                else {
                    continue;
                };
                let adjusted = score - 0.12 * dist2;
                if adjusted > best_score + 3.0 {
                    best_score = adjusted;
                    best_point = candidate_point;
                }
            }
        }
        if (best_point.0 - original.0).abs() > f32::EPSILON
            || (best_point.1 - original.1).abs() > f32::EPSILON
        {
            points[corner] = best_point;
            changed = true;
        }
    }

    if !changed {
        return None;
    }
    let refined = points_to_quad(points);
    quad_passes_size_filters(refined, args).then_some(refined)
}

fn points_to_quad(points: [(f32, f32); 4]) -> ArucoQuad {
    ArucoQuad {
        corners: points.map(|point| PointI {
            x: point.0.round() as i32,
            y: point.1.round() as i32,
        }),
    }
}

fn corner_border_score(
    points: [(f32, f32); 4],
    corner: usize,
    gray: &[u8],
    width: usize,
    height: usize,
) -> Option<f32> {
    let area2 = signed_area2_points(points);
    if area2.abs() <= f32::EPSILON {
        return None;
    }
    let screen_clockwise = area2 > 0.0;
    let mut score = 0.0f32;
    let mut count = 0usize;
    score += side_segment_border_score(
        points,
        corner,
        0.08,
        0.34,
        screen_clockwise,
        gray,
        width,
        height,
        &mut count,
    )?;
    score += side_segment_border_score(
        points,
        (corner + 3) & 3,
        0.66,
        0.92,
        screen_clockwise,
        gray,
        width,
        height,
        &mut count,
    )?;
    (count >= 4).then_some(score / count as f32)
}

#[allow(clippy::too_many_arguments)]
fn side_segment_border_score(
    points: [(f32, f32); 4],
    side: usize,
    t0: f32,
    t1: f32,
    screen_clockwise: bool,
    gray: &[u8],
    width: usize,
    height: usize,
    count: &mut usize,
) -> Option<f32> {
    let a = points[side];
    let b = points[(side + 1) & 3];
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 8.0 {
        return None;
    }
    let (nx, ny) = if screen_clockwise {
        (dy / len, -dx / len)
    } else {
        (-dy / len, dx / len)
    };
    let samples = ((len * (t1 - t0) / 6.0).round() as usize).clamp(3, 12);
    let mut score = 0.0f32;
    for sample in 0..samples {
        let t = t0 + (t1 - t0) * (sample as f32 + 0.5) / samples as f32;
        let x = a.0 + dx * t;
        let y = a.1 + dy * t;
        let inside = sample_gray_nearest(gray, width, height, x - nx * 2.0, y - ny * 2.0)?;
        let outside = sample_gray_nearest(gray, width, height, x + nx * 2.0, y + ny * 2.0)?;
        score += f32::from(outside) - f32::from(inside);
        *count += 1;
    }
    Some(score)
}

fn refine_quad_side_offsets_from_gray(
    quad: ArucoQuad,
    gray: &[u8],
    width: usize,
    height: usize,
    args: Args,
) -> Option<ArucoQuad> {
    if gray.len() < width.saturating_mul(height) {
        return None;
    }
    let mut points = [(0.0f32, 0.0f32); 4];
    for (dst, src) in points.iter_mut().zip(quad.corners) {
        *dst = (src.x as f32, src.y as f32);
    }
    let area2 = signed_area2_points(points);
    if area2.abs() <= f32::EPSILON {
        return None;
    }
    let screen_clockwise = area2 > 0.0;
    let search = args.detection_refine_search_px.clamp(2, 48);
    let gap = 2.0f32;
    let mut lines = [FitLine::default(); 4];
    for side in 0..4 {
        let a = points[side];
        let b = points[(side + 1) & 3];
        let dx = b.0 - a.0;
        let dy = b.1 - a.1;
        let len = (dx * dx + dy * dy).sqrt();
        if len < 8.0 {
            return None;
        }
        let ux = dx / len;
        let uy = dy / len;
        let (nx, ny) = if screen_clockwise {
            (dy / len, -dx / len)
        } else {
            (-dy / len, dx / len)
        };
        let sample_count = ((len / 5.0).round() as usize).clamp(8, 48);
        let min_valid = (sample_count / 2).max(4);
        let mut best_adjusted = f32::NEG_INFINITY;
        let mut best_score = f32::NEG_INFINITY;
        let mut best_offset = 0i32;
        let mut scored_offsets = Vec::with_capacity((search as usize).saturating_mul(2) + 1);
        for offset in -search..=search {
            let offset_f = offset as f32;
            let mut inside_sum = 0u32;
            let mut outside_sum = 0u32;
            let mut valid = 0usize;
            for sample in 0..sample_count {
                let t = (sample as f32 + 0.5) / sample_count as f32;
                let base_x = a.0 + dx * t + nx * offset_f;
                let base_y = a.1 + dy * t + ny * offset_f;
                let inside =
                    sample_gray_nearest(gray, width, height, base_x - nx * gap, base_y - ny * gap);
                let outside =
                    sample_gray_nearest(gray, width, height, base_x + nx * gap, base_y + ny * gap);
                let (Some(inside), Some(outside)) = (inside, outside) else {
                    continue;
                };
                inside_sum += u32::from(inside);
                outside_sum += u32::from(outside);
                valid += 1;
            }
            if valid < min_valid {
                continue;
            }
            let inside_mean = inside_sum as f32 / valid as f32;
            let outside_mean = outside_sum as f32 / valid as f32;
            let score = outside_mean - inside_mean;
            scored_offsets.push((offset, score));
            let adjusted = score - 0.25 * offset.unsigned_abs() as f32;
            if adjusted > best_adjusted {
                best_adjusted = adjusted;
                best_score = score;
                best_offset = offset;
            }
        }
        if args.detection_refine_closest_strong && best_score >= 8.0 {
            let min_score = (best_score * 0.65).max(8.0);
            if let Some((offset, score)) = scored_offsets
                .iter()
                .copied()
                .filter(|(_, score)| *score >= min_score)
                .min_by_key(|(offset, _)| offset.abs())
            {
                best_offset = offset;
                best_score = score;
            }
        } else if args.detection_refine_outermost && best_score >= 8.0 {
            let min_score = (best_score * 0.65).max(8.0);
            if let Some((offset, score)) = scored_offsets
                .iter()
                .copied()
                .filter(|(offset, score)| *offset >= 0 && *score >= min_score)
                .max_by_key(|(offset, _)| *offset)
            {
                best_offset = offset;
                best_score = score;
            }
        }
        if best_score < 8.0 {
            return None;
        }
        let offset = best_offset as f32;
        lines[side] = FitLine {
            point: (a.0 + nx * offset, a.1 + ny * offset),
            dir: (ux, uy),
        };
    }
    let mut corners = [PointI { x: 0, y: 0 }; 4];
    for index in 0..4 {
        let point = intersect_fit_lines(lines[(index + 3) & 3], lines[index])?;
        if point.0 < -2.0
            || point.1 < -2.0
            || point.0 > width as f32 + 1.0
            || point.1 > height as f32 + 1.0
        {
            return None;
        }
        corners[index] = PointI {
            x: point.0.round() as i32,
            y: point.1.round() as i32,
        };
    }
    let refined = ArucoQuad { corners };
    if !quad_passes_size_filters(refined, args) {
        return None;
    }
    let max_corner_move = search as f32 * 1.5 + 2.0;
    for (before, after) in quad.corners.iter().zip(refined.corners.iter()) {
        let dx = (after.x - before.x) as f32;
        let dy = (after.y - before.y) as f32;
        if (dx * dx + dy * dy).sqrt() > max_corner_move {
            return None;
        }
    }
    Some(refined)
}

fn refine_quad_edges_from_gray(
    quad: ArucoQuad,
    gray: &[u8],
    width: usize,
    height: usize,
    args: Args,
) -> Option<ArucoQuad> {
    if gray.len() < width.saturating_mul(height) {
        return None;
    }
    let mut points = [(0.0f32, 0.0f32); 4];
    for (dst, src) in points.iter_mut().zip(quad.corners) {
        *dst = (src.x as f32, src.y as f32);
    }
    let area2 = signed_area2_points(points);
    if area2.abs() <= f32::EPSILON {
        return None;
    }
    // These quads are stored in screen coordinates. For the observed positive
    // area ordering, the right-hand normal points out of the marker.
    let screen_clockwise = area2 > 0.0;
    let search = args.detection_refine_search_px.clamp(2, 48);
    let mut lines = [FitLine::default(); 4];
    for side in 0..4 {
        let a = points[side];
        let b = points[(side + 1) & 3];
        let dx = b.0 - a.0;
        let dy = b.1 - a.1;
        let len = (dx * dx + dy * dy).sqrt();
        if len < 8.0 {
            return None;
        }
        let (nx, ny) = if screen_clockwise {
            (dy / len, -dx / len)
        } else {
            (-dy / len, dx / len)
        };
        let sample_count = ((len / 8.0).round() as usize).clamp(6, 40);
        let mut edge_points = Vec::with_capacity(sample_count);
        for sample in 0..sample_count {
            let t = (sample as f32 + 0.5) / sample_count as f32;
            let base = (a.0 + dx * t, a.1 + dy * t);
            let mut best_score = -1i32;
            let mut best_point = None::<(f32, f32)>;
            let mut outermost_point = None::<(f32, f32)>;
            let start_offset = if args.detection_refine_closest_strong {
                -search
            } else {
                -2
            };
            let mut samples = Vec::new();
            for offset in start_offset..=search {
                let before = sample_gray_nearest(
                    gray,
                    width,
                    height,
                    base.0 + nx * (offset as f32 - 1.0),
                    base.1 + ny * (offset as f32 - 1.0),
                )?;
                let after = sample_gray_nearest(
                    gray,
                    width,
                    height,
                    base.0 + nx * (offset as f32 + 1.0),
                    base.1 + ny * (offset as f32 + 1.0),
                )?;
                let score = (i32::from(after) - i32::from(before)).abs();
                if score > best_score {
                    best_score = score;
                    best_point = Some((base.0 + nx * offset as f32, base.1 + ny * offset as f32));
                }
                samples.push((offset, score));
                if args.detection_refine_outermost && score >= 12 {
                    outermost_point =
                        Some((base.0 + nx * offset as f32, base.1 + ny * offset as f32));
                }
            }
            if args.detection_refine_closest_strong {
                let min_score = ((best_score.max(0) as f32) * 0.65).round() as i32;
                if let Some((offset, _)) = samples
                    .iter()
                    .copied()
                    .filter(|(_, score)| *score >= 12 && *score >= min_score)
                    .min_by_key(|(offset, _)| offset.abs())
                {
                    edge_points.push((base.0 + nx * offset as f32, base.1 + ny * offset as f32));
                }
            } else if args.detection_refine_outermost {
                if let Some(point) = outermost_point {
                    edge_points.push(point);
                }
            } else if best_score >= 12 {
                if let Some(point) = best_point {
                    edge_points.push(point);
                }
            }
        }
        if edge_points.len() < 4 {
            return None;
        }
        lines[side] = fit_line_pca(&edge_points)?;
    }
    let mut corners = [PointI { x: 0, y: 0 }; 4];
    for index in 0..4 {
        let point = intersect_fit_lines(lines[(index + 3) & 3], lines[index])?;
        if point.0 < -2.0
            || point.1 < -2.0
            || point.0 > width as f32 + 1.0
            || point.1 > height as f32 + 1.0
        {
            return None;
        }
        corners[index] = PointI {
            x: point.0.round() as i32,
            y: point.1.round() as i32,
        };
    }
    let refined = ArucoQuad { corners };
    if !quad_passes_size_filters(refined, args) {
        return None;
    }
    let max_corner_move = search as f32 * 1.5 + 2.0;
    for (before, after) in quad.corners.iter().zip(refined.corners.iter()) {
        let dx = (after.x - before.x) as f32;
        let dy = (after.y - before.y) as f32;
        if (dx * dx + dy * dy).sqrt() > max_corner_move {
            return None;
        }
    }
    Some(refined)
}

fn sample_gray_nearest(gray: &[u8], width: usize, height: usize, x: f32, y: f32) -> Option<u8> {
    let xi = x.round() as i32;
    let yi = y.round() as i32;
    if xi < 0 || yi < 0 || xi >= width as i32 || yi >= height as i32 {
        return None;
    }
    Some(gray[yi as usize * width + xi as usize])
}

fn quad_start_marker_top_left(quad: ArucoQuad, rotation: u8) -> ArucoQuad {
    let corners = quad.corners;
    let top_left_index = (4usize - usize::from(rotation & 3)) & 3;
    ArucoQuad {
        corners: [
            corners[top_left_index],
            corners[(top_left_index + 1) & 3],
            corners[(top_left_index + 2) & 3],
            corners[(top_left_index + 3) & 3],
        ],
    }
}

fn dedup_detections_if_requested(args: Args, gray: &[u8], detections: &mut ArucoDetections) {
    if args.detection_dedup_quality {
        dedup_detections_by_decode_quality(args, gray, detections);
        return;
    }
    dedup_detections_spatial_if_requested(args, detections);
}

fn dedup_detections_spatial_if_requested(args: Args, detections: &mut ArucoDetections) {
    if args.detection_dedup_center_px <= 0.0 {
        return;
    }
    if args.detection_dedup_prefer_first {
        dedup_detections_prefer_first(
            detections,
            args.detection_dedup_center_px,
            args.detection_dedup_area_ratio_x100 as f32 / 100.0,
        );
        return;
    }
    detections.dedup_spatial(SpatialMergeConfig {
        center_dist_px: args.detection_dedup_center_px,
        min_area_ratio: args.detection_dedup_area_ratio_x100 as f32 / 100.0,
        max_corner_dist_px: args.detection_dedup_corner_px,
    });
}

#[derive(Clone, Copy)]
struct DetectionQuality {
    center: (f32, f32),
    area: f32,
    grid_score: f32,
    original_index: usize,
}

fn dedup_detections_by_decode_quality(args: Args, gray: &[u8], detections: &mut ArucoDetections) {
    if args.detection_dedup_center_px <= 0.0 || detections.items.len() <= 1 {
        return;
    }
    let dict = dictionary(args.dictionary);
    let dist2 = args.detection_dedup_center_px.max(0.0).powi(2);
    let min_area_ratio = (args.detection_dedup_area_ratio_x100 as f32 / 100.0).clamp(0.0, 1.0);
    let max_corner_dist2 = args.detection_dedup_corner_px.max(0.0).powi(2);
    let mut kept: Vec<(eidos_aruco::ArucoDetection2d, DetectionQuality)> =
        Vec::with_capacity(detections.items.len());

    'read: for (index, detection) in detections.items.iter().copied().enumerate() {
        let quality = DetectionQuality {
            center: detection_center(&detection.quad),
            area: quad_area(&detection.quad),
            grid_score: BitGrid::from_marker(dict, detection.id, detection.rotation)
                .and_then(|grid| {
                    quad_grid_score(detection.quad, &grid, gray, args.width, args.height)
                })
                .unwrap_or(f32::NEG_INFINITY),
            original_index: index,
        };
        for (existing, existing_quality) in &mut kept {
            if !detections_are_spatial_duplicates(
                detection.quad,
                quality,
                existing.quad,
                *existing_quality,
                dist2,
                min_area_ratio,
                max_corner_dist2,
            ) {
                continue;
            }
            if detection_quality_is_better(detection, quality, *existing, *existing_quality) {
                *existing = detection;
                *existing_quality = quality;
            }
            continue 'read;
        }
        kept.push((detection, quality));
    }

    detections.items.clear();
    detections
        .items
        .extend(kept.into_iter().map(|(detection, _)| detection));
    detections.items.sort_by_key(|detection| detection.id);
}

fn detections_are_spatial_duplicates(
    quad: ArucoQuad,
    quality: DetectionQuality,
    existing_quad: ArucoQuad,
    existing_quality: DetectionQuality,
    dist2: f32,
    min_area_ratio: f32,
    max_corner_dist2: f32,
) -> bool {
    let dx = quality.center.0 - existing_quality.center.0;
    let dy = quality.center.1 - existing_quality.center.1;
    if dx * dx + dy * dy > dist2 {
        return false;
    }
    if min_area_ratio > 0.0 {
        let larger = quality.area.max(existing_quality.area);
        if larger > 0.0 && quality.area.min(existing_quality.area) / larger < min_area_ratio {
            return false;
        }
    }
    max_corner_dist2 <= 0.0
        || quad_min_avg_corner_dist2_any_order(quad, existing_quad) <= max_corner_dist2
}

fn detection_quality_is_better(
    candidate: eidos_aruco::ArucoDetection2d,
    quality: DetectionQuality,
    existing: eidos_aruco::ArucoDetection2d,
    existing_quality: DetectionQuality,
) -> bool {
    if candidate.hamming_distance != existing.hamming_distance {
        return candidate.hamming_distance < existing.hamming_distance;
    }
    if (quality.grid_score - existing_quality.grid_score).abs() > 2.0 {
        return quality.grid_score > existing_quality.grid_score;
    }
    if (quality.area - existing_quality.area).abs() > 32.0 {
        return quality.area > existing_quality.area;
    }
    quality.original_index < existing_quality.original_index
}

fn quad_min_avg_corner_dist2_any_order(a: ArucoQuad, b: ArucoQuad) -> f32 {
    let mut best = f32::INFINITY;
    for shift in 0..4usize {
        let mut sum = 0.0;
        for i in 0..4 {
            let j = (i + shift) & 3;
            let dx = a.corners[i].x - b.corners[j].x;
            let dy = a.corners[i].y - b.corners[j].y;
            sum += (dx * dx + dy * dy) as f32;
        }
        best = best.min(sum * 0.25);

        let mut sum_rev = 0.0;
        for i in 0..4 {
            let j = (shift + 4 - i) & 3;
            let dx = a.corners[i].x - b.corners[j].x;
            let dy = a.corners[i].y - b.corners[j].y;
            sum_rev += (dx * dx + dy * dy) as f32;
        }
        best = best.min(sum_rev * 0.25);
    }
    best
}

fn dedup_near_duplicate_detection_outputs(detections: &mut ArucoDetections) {
    detections.dedup_spatial(SpatialMergeConfig {
        center_dist_px: 4.0,
        min_area_ratio: 0.70,
        max_corner_dist_px: 0.0,
    });
}

fn dedup_roi_quads_before_decode(args: Args, quads: &mut ArucoQuads) {
    const CENTER_DIST_PX: f32 = 4.0;
    const MIN_AREA_RATIO: f32 = 0.70;
    const MAX_CORNER_DIST_PX: f32 = 8.0;

    if quads.items.len() <= 1 {
        return;
    }

    let center_dist2 = CENTER_DIST_PX * CENTER_DIST_PX;
    let max_corner_dist2 = MAX_CORNER_DIST_PX * MAX_CORNER_DIST_PX;
    let prefer_first = roi_quad_dedup_prefers_first(args);
    let mut kept_len = 0usize;
    'read: for read_index in 0..quads.items.len() {
        let quad = quads.items[read_index];
        let center = detection_center(&quad);
        let area = quad_area(&quad);
        for existing_index in 0..kept_len {
            let existing = quads.items[existing_index];
            let existing_center = detection_center(&existing);
            let dx = center.0 - existing_center.0;
            let dy = center.1 - existing_center.1;
            if dx * dx + dy * dy > center_dist2 {
                continue;
            }
            let existing_area = quad_area(&existing);
            let larger = area.max(existing_area);
            if larger > 0.0 && area.min(existing_area) / larger < MIN_AREA_RATIO {
                continue;
            }
            if quad_avg_corner_dist2(&quad, &existing) > max_corner_dist2 {
                continue;
            }
            if !prefer_first && area > existing_area {
                quads.items[existing_index] = quad;
            }
            continue 'read;
        }
        if kept_len != read_index {
            quads.items[kept_len] = quad;
        }
        kept_len += 1;
    }
    quads.items.truncate(kept_len);
}

fn roi_quad_dedup_prefers_first(args: Args) -> bool {
    matches!(
        args.quad_proposal_mode,
        QuadProposalMode::DouglasPeuckerPlusMinAreaRect
            | QuadProposalMode::DouglasPeuckerPlusSideLineFit
            | QuadProposalMode::DouglasPeuckerPlusHull
            | QuadProposalMode::DouglasPeuckerPlusRunBoundaryHullDp
            | QuadProposalMode::DouglasPeuckerPlusRunBoundaryExtrema
            | QuadProposalMode::DouglasPeuckerPlusSideLineFitPlusMinAreaRect
    )
}

fn quad_avg_corner_dist2(a: &ArucoQuad, b: &ArucoQuad) -> f32 {
    let mut total = 0.0f32;
    for index in 0..4 {
        let dx = a.corners[index].x - b.corners[index].x;
        let dy = a.corners[index].y - b.corners[index].y;
        total += (dx * dx + dy * dy) as f32;
    }
    total * 0.25
}

fn dedup_detections_prefer_first(
    detections: &mut ArucoDetections,
    center_dist_px: f32,
    min_area_ratio: f32,
) {
    let dist2 = center_dist_px.max(0.0).powi(2);
    if detections.items.len() <= 1 || dist2 <= 0.0 {
        return;
    }
    let min_area_ratio = min_area_ratio.clamp(0.0, 1.0);
    let mut kept_len = 0usize;
    'read: for read_index in 0..detections.items.len() {
        let detection = detections.items[read_index];
        let center = detection_center(&detection.quad);
        let area = quad_area(&detection.quad);
        for existing in &detections.items[..kept_len] {
            if existing.id != detection.id {
                continue;
            }
            let existing_center = detection_center(&existing.quad);
            let dx = center.0 - existing_center.0;
            let dy = center.1 - existing_center.1;
            if dx * dx + dy * dy > dist2 {
                continue;
            }
            if min_area_ratio > 0.0 {
                let existing_area = quad_area(&existing.quad);
                let larger = area.max(existing_area);
                if larger > 0.0 && area.min(existing_area) / larger < min_area_ratio {
                    continue;
                }
            }
            continue 'read;
        }
        if kept_len != read_index {
            detections.items[kept_len] = detection;
        }
        kept_len += 1;
    }
    detections.items.truncate(kept_len);
}

fn expand_quads_before_decode_if_requested(args: Args, quads: &mut ArucoQuads) {
    if args.decode_quad_expand_x1000 == 0 {
        return;
    }
    let fraction = args.decode_quad_expand_x1000 as f32 / 1000.0;
    for quad in &mut quads.items {
        *quad = expand_quad_edges(*quad, fraction);
    }
}

fn expand_detection_output_quads_if_requested(args: Args, detections: &mut ArucoDetections) {
    if args.detection_output_expand_x1000 == 0 {
        return;
    }
    let fraction = args.detection_output_expand_x1000 as f32 / 1000.0;
    for detection in &mut detections.items {
        detection.quad = expand_quad_edges(detection.quad, fraction);
    }
}

fn expand_quad_edges(quad: ArucoQuad, fraction: f32) -> ArucoQuad {
    let corners = quad.corners;
    let mut points = [(0.0f32, 0.0f32); 4];
    for (dst, src) in points.iter_mut().zip(corners) {
        *dst = (src.x as f32, src.y as f32);
    }

    let mut min_edge = f32::INFINITY;
    for i in 0..4 {
        let a = points[i];
        let b = points[(i + 1) & 3];
        min_edge = min_edge.min(((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt());
    }
    if !min_edge.is_finite() || min_edge <= f32::EPSILON {
        return quad;
    }
    let offset = min_edge * fraction.max(0.0);
    if offset <= f32::EPSILON {
        return quad;
    }

    let area2 = signed_area2_points(points);
    if area2.abs() <= f32::EPSILON {
        return quad;
    }
    // These quads are stored in screen coordinates. For the observed positive
    // area ordering, the right-hand normal points out of the marker.
    let screen_clockwise = area2 > 0.0;
    let mut lines = [OffsetLine::default(); 4];
    for i in 0..4 {
        let a = points[i];
        let b = points[(i + 1) & 3];
        let dx = b.0 - a.0;
        let dy = b.1 - a.1;
        let len = (dx * dx + dy * dy).sqrt();
        if len <= f32::EPSILON {
            return quad;
        }
        let (nx, ny) = if screen_clockwise {
            (dy / len, -dx / len)
        } else {
            (-dy / len, dx / len)
        };
        lines[i] = OffsetLine {
            point: (a.0 + nx * offset, a.1 + ny * offset),
            dir: (dx, dy),
        };
    }

    let mut expanded = [PointI { x: 0, y: 0 }; 4];
    let center = detection_center(&quad);
    for i in 0..4 {
        let prev = lines[(i + 3) & 3];
        let current = lines[i];
        let point = intersect_offset_lines(prev, current).unwrap_or_else(|| {
            let original = points[i];
            let vx = original.0 - center.0;
            let vy = original.1 - center.1;
            let len = (vx * vx + vy * vy).sqrt();
            if len <= f32::EPSILON {
                original
            } else {
                (
                    original.0 + vx / len * offset,
                    original.1 + vy / len * offset,
                )
            }
        });
        expanded[i] = PointI {
            x: point.0.round() as i32,
            y: point.1.round() as i32,
        };
    }
    ArucoQuad { corners: expanded }
}

#[derive(Clone, Copy, Default)]
struct OffsetLine {
    point: (f32, f32),
    dir: (f32, f32),
}

fn signed_area2_points(points: [(f32, f32); 4]) -> f32 {
    let mut area2 = 0.0f32;
    for i in 0..4 {
        let a = points[i];
        let b = points[(i + 1) & 3];
        area2 += a.0 * b.1 - b.0 * a.1;
    }
    area2
}

fn intersect_offset_lines(a: OffsetLine, b: OffsetLine) -> Option<(f32, f32)> {
    let cross = a.dir.0 * b.dir.1 - a.dir.1 * b.dir.0;
    if cross.abs() <= 1.0e-4 {
        return None;
    }
    let dx = b.point.0 - a.point.0;
    let dy = b.point.1 - a.point.1;
    let t = (dx * b.dir.1 - dy * b.dir.0) / cross;
    Some((a.point.0 + t * a.dir.0, a.point.1 + t * a.dir.1))
}

fn detection_center(quad: &ArucoQuad) -> (f32, f32) {
    let mut x = 0i32;
    let mut y = 0i32;
    for corner in quad.corners {
        x = x.saturating_add(corner.x);
        y = y.saturating_add(corner.y);
    }
    (x as f32 * 0.25, y as f32 * 0.25)
}

fn quad_area(quad: &ArucoQuad) -> f32 {
    let corners = quad.corners;
    let mut area2 = 0i64;
    for index in 0..corners.len() {
        let a = corners[index];
        let b = corners[(index + 1) % corners.len()];
        area2 += a.x as i64 * b.y as i64 - b.x as i64 * a.y as i64;
    }
    area2.unsigned_abs() as f32 * 0.5
}

fn materialize_bitmask_roi(
    bitmask: &BitMaskImage,
    dst: &mut MaskFrame,
    roi: FrameRoi,
) -> Result<(), Box<dyn std::error::Error>> {
    let shape = dst.as_frame().plane_shape(0)?;
    if shape.width != bitmask.width() as usize || shape.height != bitmask.height() as usize {
        return Err("bit mask dimensions do not match destination mask".into());
    }
    let x0 = roi.x as usize;
    let x1 = roi.x.saturating_add(roi.width).min(bitmask.width()) as usize;
    let y0 = roi.y as usize;
    let y1 = roi.y.saturating_add(roi.height).min(bitmask.height()) as usize;
    let mut planes = dst.as_frame_mut().planes_mut();
    let plane = planes
        .get_mut(0)
        .ok_or("destination mask has no writable plane")?;
    let stride = plane.stride();
    let data = plane.data();
    for y in y0..y1 {
        let row_start = y * stride;
        let row = &mut data[row_start..row_start + shape.width];
        row[x0..x1].fill(0);
        let words = bitmask.row_words(y as u32);
        let mut x = x0;
        while let Some((start_x, end_x)) = next_bitmask_foreground_run_in_range(words, x, x1) {
            row[start_x..end_x].fill(255);
            x = end_x;
        }
    }
    Ok(())
}

#[inline(always)]
fn next_bitmask_foreground_run_in_range(
    words: &[u64],
    x: usize,
    end_x: usize,
) -> Option<(usize, usize)> {
    if x >= end_x {
        return None;
    }
    let mut word_index = x >> 6;
    let last_word_index = end_x.saturating_sub(1) >> 6;
    let mut word = *words.get(word_index)? & (!0u64 << (x & 63));
    while word == 0 {
        word_index += 1;
        if word_index > last_word_index {
            return None;
        }
        word = *words.get(word_index)?;
    }

    let start = ((word_index << 6) + word.trailing_zeros() as usize).min(end_x);
    if start >= end_x {
        return None;
    }

    let mut end_word = word & (!0u64 << (start & 63));
    let mut valid_mask = !0u64 << (start & 63);
    loop {
        if word_index == last_word_index {
            let last_bits = end_x & 63;
            if last_bits != 0 {
                valid_mask &= (1u64 << last_bits) - 1;
                end_word &= valid_mask;
            }
        }
        let zero_bits = !end_word & valid_mask;
        if zero_bits != 0 {
            let end = ((word_index << 6) + zero_bits.trailing_zeros() as usize).min(end_x);
            return Some((start, end));
        }
        word_index += 1;
        if word_index > last_word_index {
            return Some((start, end_x));
        }
        end_word = *words.get(word_index)?;
        valid_mask = !0u64;
    }
}

fn threshold_roi_full_context_from_gray(
    src: &[u8],
    width: usize,
    height: usize,
    radius: usize,
    offset: i16,
    dst: &mut MaskFrame,
    roi: FrameRoi,
) -> Result<(), Box<dyn std::error::Error>> {
    let shape = dst.as_frame().plane_shape(0)?;
    if shape.width != width || shape.height != height || src.len() < width.saturating_mul(height) {
        return Err("ROI threshold source/destination dimensions mismatch".into());
    }
    let x0 = roi.x as usize;
    let x1 = roi.x.saturating_add(roi.width).min(width as u32) as usize;
    let y0 = roi.y as usize;
    let y1 = roi.y.saturating_add(roi.height).min(height as u32) as usize;
    let mut planes = dst.as_frame_mut().planes_mut();
    let plane = planes
        .get_mut(0)
        .ok_or("destination mask has no writable plane")?;
    let stride = plane.stride();
    let data = plane.data();

    let ctx_x0 = x0.saturating_sub(radius);
    let ctx_x1 = x1.saturating_add(radius).min(width);
    let ctx_width = ctx_x1.saturating_sub(ctx_x0);
    if ctx_width == 0 {
        return Ok(());
    }

    let mut col_sums = vec![0u32; ctx_width];
    let mut sum_y0 = y0.saturating_sub(radius);
    let mut sum_y1 = y0.saturating_add(radius).saturating_add(1).min(height);
    for yy in sum_y0..sum_y1 {
        let row = &src[yy * width + ctx_x0..yy * width + ctx_x1];
        for (sum, value) in col_sums.iter_mut().zip(row.iter().copied()) {
            *sum += u32::from(value);
        }
    }

    for y in y0..y1 {
        let row_start = y * stride;
        let row = &mut data[row_start..row_start + shape.width];
        row[x0..x1].fill(0);

        let wy0 = y.saturating_sub(radius);
        let wy1 = y.saturating_add(radius).saturating_add(1).min(height);
        while sum_y0 < wy0 {
            let row = &src[sum_y0 * width + ctx_x0..sum_y0 * width + ctx_x1];
            for (sum, value) in col_sums.iter_mut().zip(row.iter().copied()) {
                *sum -= u32::from(value);
            }
            sum_y0 += 1;
        }
        while sum_y1 < wy1 {
            let row = &src[sum_y1 * width + ctx_x0..sum_y1 * width + ctx_x1];
            for (sum, value) in col_sums.iter_mut().zip(row.iter().copied()) {
                *sum += u32::from(value);
            }
            sum_y1 += 1;
        }

        let y_count = (sum_y1 - sum_y0) as u32;
        let mut sum_x0 = x0.saturating_sub(radius);
        let mut sum_x1 = x0.saturating_add(radius).saturating_add(1).min(width);
        let mut window_sum = col_sums[sum_x0 - ctx_x0..sum_x1 - ctx_x0]
            .iter()
            .copied()
            .sum::<u32>();

        for x in x0..x1 {
            let wx0 = x.saturating_sub(radius);
            let wx1 = x.saturating_add(radius).saturating_add(1).min(width);
            while sum_x0 < wx0 {
                window_sum -= col_sums[sum_x0 - ctx_x0];
                sum_x0 += 1;
            }
            while sum_x1 < wx1 {
                window_sum += col_sums[sum_x1 - ctx_x0];
                sum_x1 += 1;
            }

            let count = y_count * (sum_x1 - sum_x0) as u32;
            let adjusted = i32::from(src[y * width + x]) + i32::from(offset);
            let foreground = if adjusted < 0 {
                true
            } else {
                let rounded_sum = u64::from(window_sum) + u64::from(count / 2);
                let upper = (adjusted as u64 + 1).saturating_mul(u64::from(count));
                rounded_sum >= upper
            };
            if foreground {
                row[x] = 255;
            }
        }
    }
    Ok(())
}

fn threshold_roi_minmax_dark_from_gray(
    src: &[u8],
    width: usize,
    height: usize,
    dst: &mut MaskFrame,
    roi: FrameRoi,
) -> Result<(), Box<dyn std::error::Error>> {
    let shape = dst.as_frame().plane_shape(0)?;
    if shape.width != width || shape.height != height || src.len() < width.saturating_mul(height) {
        return Err("ROI min/max threshold source/destination dimensions mismatch".into());
    }
    let x0 = roi.x as usize;
    let x1 = roi.x.saturating_add(roi.width).min(width as u32) as usize;
    let y0 = roi.y as usize;
    let y1 = roi.y.saturating_add(roi.height).min(height as u32) as usize;
    if x0 >= x1 || y0 >= y1 {
        return Ok(());
    }

    let mut min_value = u8::MAX;
    let mut max_value = u8::MIN;
    for y in y0..y1 {
        for value in &src[y * width + x0..y * width + x1] {
            min_value = min_value.min(*value);
            max_value = max_value.max(*value);
        }
    }
    let threshold = ((u16::from(min_value) + u16::from(max_value)) / 2) as u8;

    let mut planes = dst.as_frame_mut().planes_mut();
    let plane = planes
        .get_mut(0)
        .ok_or("destination mask has no writable plane")?;
    let stride = plane.stride();
    let data = plane.data();
    for y in y0..y1 {
        let row_start = y * stride;
        let row = &mut data[row_start..row_start + shape.width];
        row[x0..x1].fill(0);
        for x in x0..x1 {
            if src[y * width + x] < threshold {
                row[x] = 255;
            }
        }
    }
    Ok(())
}

fn threshold_roi_otsu_dark_from_gray(
    src: &[u8],
    width: usize,
    height: usize,
    dst: &mut MaskFrame,
    roi: FrameRoi,
) -> Result<(), Box<dyn std::error::Error>> {
    let shape = dst.as_frame().plane_shape(0)?;
    if shape.width != width || shape.height != height || src.len() < width.saturating_mul(height) {
        return Err("ROI Otsu threshold source/destination dimensions mismatch".into());
    }
    let x0 = roi.x as usize;
    let x1 = roi.x.saturating_add(roi.width).min(width as u32) as usize;
    let y0 = roi.y as usize;
    let y1 = roi.y.saturating_add(roi.height).min(height as u32) as usize;
    if x0 >= x1 || y0 >= y1 {
        return Ok(());
    }

    let mut hist = [0u32; 256];
    let mut total = 0u32;
    let mut sum_total = 0u32;
    for y in y0..y1 {
        for value in &src[y * width + x0..y * width + x1] {
            hist[*value as usize] += 1;
            total += 1;
            sum_total += u32::from(*value);
        }
    }
    let mut best_threshold = 128u8;
    let mut best_score = 0u64;
    let mut weight_bg = 0u32;
    let mut sum_bg = 0u32;
    for (threshold, count) in hist.iter().copied().enumerate() {
        weight_bg += count;
        if weight_bg == 0 || weight_bg == total {
            sum_bg += count * threshold as u32;
            continue;
        }
        sum_bg += count * threshold as u32;
        let weight_fg = total - weight_bg;
        let mean_bg_num = sum_bg as u64;
        let mean_fg_num = (sum_total - sum_bg) as u64;
        let diff_num = mean_bg_num
            .saturating_mul(weight_fg as u64)
            .abs_diff(mean_fg_num * weight_bg as u64);
        let score = diff_num.saturating_mul(diff_num)
            / (u64::from(weight_bg)
                .saturating_mul(u64::from(weight_fg))
                .max(1));
        if score > best_score {
            best_score = score;
            best_threshold = threshold as u8;
        }
    }

    let mut planes = dst.as_frame_mut().planes_mut();
    let plane = planes
        .get_mut(0)
        .ok_or("destination mask has no writable plane")?;
    let stride = plane.stride();
    let data = plane.data();
    for y in y0..y1 {
        let row_start = y * stride;
        let row = &mut data[row_start..row_start + shape.width];
        row[x0..x1].fill(0);
        for x in x0..x1 {
            if src[y * width + x] < best_threshold {
                row[x] = 255;
            }
        }
    }
    Ok(())
}

fn materialize_compact_run_image_roi(
    runs: &CompactRunImage,
    dst: &mut MaskFrame,
    roi: FrameRoi,
) -> Result<(), Box<dyn std::error::Error>> {
    let shape = dst.as_frame().plane_shape(0)?;
    if shape.width != runs.width() as usize || shape.height != runs.height() as usize {
        return Err("compact run image dimensions do not match destination mask".into());
    }
    let x0 = roi.x as usize;
    let x1 = roi.x.saturating_add(roi.width).min(runs.width()) as usize;
    let y0 = roi.y as usize;
    let y1 = roi.y.saturating_add(roi.height).min(runs.height()) as usize;
    let mut planes = dst.as_frame_mut().planes_mut();
    let plane = planes
        .get_mut(0)
        .ok_or("destination mask has no writable plane")?;
    let stride = plane.stride();
    let data = plane.data();
    let row_offsets = runs.row_offsets();
    let all_runs = runs.runs();
    for y in y0..y1 {
        let row_start = y * stride;
        let row = &mut data[row_start..row_start + shape.width];
        row[x0..x1].fill(0);
        let row_runs =
            overlapping_compact_row_runs(&all_runs[row_offsets[y]..row_offsets[y + 1]], x0, x1);
        for run in row_runs.iter().copied() {
            let start_x = (run.start_x as usize).max(x0);
            let end_x = (run.end_x as usize).min(x1);
            if start_x < end_x {
                row[start_x..end_x].fill(255);
            }
        }
    }
    Ok(())
}

fn component_roi(component: eidos_mask::Component, args: Args) -> FrameRoi {
    let rescue_min_pad = args.rescue_roi_pad.unwrap_or(args.roi_pad);
    let rescue_max_pad = args
        .rescue_roi_pad_max
        .unwrap_or(args.roi_pad_max)
        .max(rescue_min_pad);
    if args.roi_pad == 0 && args.roi_pad_max == 0 && rescue_min_pad == 0 && rescue_max_pad == 0 {
        return component_roi_unpadded(component, args);
    }
    let pad = component_roi_pad(component, args);
    let x0 = component.min_x.saturating_sub(pad);
    let y0 = component.min_y.saturating_sub(pad);
    let x1 = component
        .max_x
        .saturating_add(pad)
        .min(args.width.saturating_sub(1) as u32);
    let y1 = component
        .max_y
        .saturating_add(pad)
        .min(args.height.saturating_sub(1) as u32);
    FrameRoi {
        x: x0,
        y: y0,
        width: x1.saturating_sub(x0).saturating_add(1),
        height: y1.saturating_sub(y0).saturating_add(1),
    }
}

fn component_roi_pad(component: eidos_mask::Component, args: Args) -> u32 {
    let rescue_only = component_is_rescue_only(component, args);
    let min_pad = if rescue_only {
        args.rescue_roi_pad.unwrap_or(args.roi_pad)
    } else {
        args.roi_pad
    };
    let max_pad = if rescue_only {
        args.rescue_roi_pad_max.unwrap_or(args.roi_pad_max)
    } else {
        args.roi_pad_max
    }
    .max(min_pad);
    let divisor = if rescue_only {
        args.rescue_roi_pad_divisor.unwrap_or(args.roi_pad_divisor)
    } else {
        args.roi_pad_divisor
    }
    .max(1);
    let dynamic = component.width().min(component.height()) / divisor;
    dynamic.clamp(min_pad, max_pad)
}

fn should_apply_plus_hull(args: Args, roi: FrameRoi) -> bool {
    args.quad_hull_max_roi_area == 0 || roi_area(roi) as u32 <= args.quad_hull_max_roi_area
}

fn should_apply_plus_hull_after_dp(args: Args, roi: FrameRoi, dp_quads: usize) -> bool {
    should_apply_plus_hull(args, roi)
        && (args.quad_hull_skip_if_dp_quads_ge == 0
            || dp_quads < args.quad_hull_skip_if_dp_quads_ge)
}

#[allow(clippy::too_many_arguments)]
fn apply_quad_proposal_mode(
    args: Args,
    min_rect_contours: &mut ContourFinder,
    hull_dp_scratch: &mut DouglasPeuckerQuadScratch,
    quad_finder: &mut CandidateQuadFinder,
    mask: &mut MaskFrame,
    roi: FrameRoi,
    before_quads: usize,
    roi_quads: &mut ArucoQuads,
    roi_morph_scratch: &mut RoiMorphScratch,
) -> Result<(), Box<dyn std::error::Error>> {
    match args.quad_proposal_mode {
        QuadProposalMode::DouglasPeucker => {}
        QuadProposalMode::MinAreaRect => {
            roi_quads.items.truncate(before_quads);
            apply_roi_min_area_rect_quads_into(args, min_rect_contours, mask, roi, roi_quads)?;
        }
        QuadProposalMode::SideLineFit => {
            roi_quads.items.truncate(before_quads);
            apply_roi_side_line_fit_quads_into(args, min_rect_contours, mask, roi, roi_quads)?;
        }
        QuadProposalMode::RunBoundaryHullDp
        | QuadProposalMode::RunBoundaryExtrema
        | QuadProposalMode::RoiBox
        | QuadProposalMode::DouglasPeuckerSelectiveRunBoundaryExtrema
        | QuadProposalMode::DouglasPeuckerPlusRunBoundaryHullDp
        | QuadProposalMode::DouglasPeuckerPlusRunBoundaryExtrema
        | QuadProposalMode::DouglasPeuckerFallbackRunBoundaryHullDp
        | QuadProposalMode::DouglasPeuckerFallbackRunBoundaryExtrema => {}
        QuadProposalMode::DouglasPeuckerPlusMinAreaRect => {
            apply_roi_min_area_rect_quads_into(args, min_rect_contours, mask, roi, roi_quads)?;
        }
        QuadProposalMode::DouglasPeuckerPlusSideLineFit => {
            apply_roi_side_line_fit_quads_into(args, min_rect_contours, mask, roi, roi_quads)?;
        }
        QuadProposalMode::DouglasPeuckerPlusHull => {
            let dp_quads = roi_quads.items.len().saturating_sub(before_quads);
            if should_apply_plus_hull_after_dp(args, roi, dp_quads) {
                apply_roi_hull_dp_quads_into(
                    args,
                    min_rect_contours,
                    hull_dp_scratch,
                    roi_morph_scratch,
                    mask,
                    roi,
                    roi_quads,
                )?;
            }
        }
        QuadProposalMode::DouglasPeuckerPlusSideLineFitPlusMinAreaRect => {
            apply_roi_side_line_fit_quads_into(args, min_rect_contours, mask, roi, roi_quads)?;
            apply_roi_min_area_rect_quads_into(args, min_rect_contours, mask, roi, roi_quads)?;
        }
        QuadProposalMode::DouglasPeuckerFallbackMinAreaRect => {
            if roi_quads.items.len() == before_quads {
                apply_roi_min_area_rect_quads_into(args, min_rect_contours, mask, roi, roi_quads)?;
            }
        }
        QuadProposalMode::DouglasPeuckerFallbackSideLineFit => {
            if roi_quads.items.len() == before_quads {
                apply_roi_side_line_fit_quads_into(args, min_rect_contours, mask, roi, roi_quads)?;
            }
        }
        QuadProposalMode::DouglasPeuckerFallbackHull => {
            if roi_quads.items.len() == before_quads {
                apply_roi_hull_dp_quads_into(
                    args,
                    min_rect_contours,
                    hull_dp_scratch,
                    roi_morph_scratch,
                    mask,
                    roi,
                    roi_quads,
                )?;
            }
        }
        QuadProposalMode::DouglasPeuckerFallbackCloseHull => {
            if roi_quads.items.len() == before_quads {
                close5x5_roi(mask, roi, roi_morph_scratch)?;
                quad_finder
                    .apply_roi_quads_into(CandidateQuadFinderRoiArgs { mask, roi }, roi_quads)?;
                if roi_quads.items.len() == before_quads {
                    apply_roi_hull_dp_quads_into(
                        args,
                        min_rect_contours,
                        hull_dp_scratch,
                        roi_morph_scratch,
                        mask,
                        roi,
                        roi_quads,
                    )?;
                }
            }
        }
    }
    Ok(())
}

fn component_bbox_quad(component: eidos_mask::Component) -> ArucoQuad {
    ArucoQuad {
        corners: [
            PointI {
                x: component.min_x as i32,
                y: component.min_y as i32,
            },
            PointI {
                x: component.max_x as i32,
                y: component.min_y as i32,
            },
            PointI {
                x: component.max_x as i32,
                y: component.max_y as i32,
            },
            PointI {
                x: component.min_x as i32,
                y: component.max_y as i32,
            },
        ],
    }
}

fn component_extra_extent_filter_needed(args: Args) -> bool {
    args.rescue_min_extent_percent
        .is_some_and(|rescue| rescue < args.min_extent_percent)
}

fn component_roi_proposal_filter_needed(args: Args) -> bool {
    component_extra_extent_filter_needed(args) || args.component_bbox_fallback_rescue_only
}

fn component_bbox_predecode_filter_needed(args: Args) -> bool {
    component_extra_extent_filter_needed(args) || args.component_bbox_predecode_rescue_only
}

fn append_component_bbox_predecode_quads(
    dst: &mut ArucoQuads,
    components: &[eidos_mask::Component],
    args: Args,
) {
    if component_bbox_predecode_filter_needed(args) {
        for component in components.iter().copied() {
            if component_passes_bbox_predecode(component, args) {
                dst.items.push(component_bbox_quad(component));
            }
        }
        return;
    }

    dst.items
        .extend(components.iter().copied().map(component_bbox_quad));
}

fn append_component_bbox_quads(
    dst: &mut ArucoQuads,
    components: &[eidos_mask::Component],
    args: Args,
) {
    if !args.component_bbox_quads {
        return;
    }
    for component in components.iter().copied() {
        if component_passes_after_component_prefilter(component, args) {
            dst.items.push(component_bbox_quad(component));
        }
    }
}

fn append_component_bbox_fallback_quads(
    dst: &mut ArucoQuads,
    components: &[eidos_mask::Component],
    args: Args,
) {
    if !args.component_bbox_fallback_quads {
        return;
    }
    for component in components.iter().copied() {
        if !component_passes_after_component_prefilter(component, args) {
            continue;
        }
        let rescue_only = component_is_rescue_only(component, args);
        if !rescue_only
            && dst
                .items
                .iter()
                .any(|quad| quad_center_inside_component(*quad, component))
        {
            continue;
        }
        dst.items.push(component_bbox_quad(component));
    }
}

fn append_weak_rescue_component_candidate_quads(
    dst: &mut ArucoQuads,
    components: &[eidos_mask::Component],
    detections: &ArucoDetections,
    args: Args,
) -> usize {
    let before = dst.items.len();
    if args.weak_rescue_component_bbox_quads
        && args.weak_rescue_component_bbox_skip_full_min_detections == 0
    {
        for component in components.iter().copied() {
            if component_passes_for_weak_rescue_roi_proposal(component, args) {
                dst.items.push(component_bbox_quad(component));
            }
        }
    }
    if args.weak_rescue_component_project_quads
        && args.weak_rescue_component_project_skip_full_min_detections == 0
    {
        append_weak_rescue_component_project_quads(dst, components, args);
    }
    if args.weak_rescue_component_perimeter_quads
        && args.weak_rescue_component_perimeter_skip_full_min_detections == 0
    {
        append_weak_rescue_component_perimeter_quads(dst, components, args);
    }
    if args.weak_rescue_component_pca_quads
        && args.weak_rescue_component_pca_skip_full_min_detections == 0
    {
        append_weak_rescue_component_pca_quads(dst, components, args);
    }
    if args.weak_rescue_component_grid_quads
        && args.weak_rescue_component_grid_skip_full_min_detections == 0
    {
        append_weak_rescue_component_grid_quads(dst, components, args);
    }
    if args.weak_rescue_component_neighbor_project_quads
        && args.weak_rescue_component_neighbor_project_skip_full_min_detections == 0
    {
        append_weak_rescue_component_neighbor_project_quads(dst, components, detections, args);
    }
    if args.weak_rescue_component_lattice_quads
        && args.weak_rescue_component_lattice_skip_full_min_detections == 0
    {
        append_weak_rescue_component_lattice_quads(dst, components, detections, args);
    }
    dst.items.len().saturating_sub(before)
}

fn append_weak_rescue_component_project_quads(
    dst: &mut ArucoQuads,
    components: &[eidos_mask::Component],
    args: Args,
) -> usize {
    if !args.weak_rescue_component_project_quads {
        return 0;
    }
    const PROJECT_VARIANTS_X100: [u32; 7] = [110, 130, 150, 170, 200, 240, 300];
    let before = dst.items.len();
    for component in components.iter().copied() {
        if !component_passes_for_weak_rescue_roi_proposal(component, args) {
            continue;
        }
        if args.weak_rescue_component_project_multi {
            for project_x100 in PROJECT_VARIANTS_X100 {
                if let Some(roi) = projected_component_square_roi_with_min(
                    component,
                    args,
                    project_x100,
                    args.rescue_min_area,
                    args.rescue_min_side,
                ) {
                    dst.items.push(roi_quad(roi));
                }
            }
        } else if let Some(roi) = projected_component_square_roi_with_min(
            component,
            args,
            args.weak_rescue_component_project_x100,
            args.rescue_min_area,
            args.rescue_min_side,
        ) {
            dst.items.push(roi_quad(roi));
        }
    }
    dst.items.len().saturating_sub(before)
}

fn append_weak_rescue_component_project_rois(
    dst: &mut Vec<FrameRoi>,
    components: &[eidos_mask::Component],
    detections: &ArucoDetections,
    args: Args,
) -> usize {
    if !args.weak_rescue_component_project_trace_rois {
        return 0;
    }
    const PROJECT_VARIANTS_X100: [u32; 7] = [110, 130, 150, 170, 200, 240, 300];
    let before = dst.len();
    for component in components.iter().copied() {
        if !component_passes_for_weak_rescue_roi_proposal(component, args)
            || component_has_decoded_detection(component, detections)
        {
            continue;
        }
        if args.weak_rescue_component_project_multi {
            for project_x100 in PROJECT_VARIANTS_X100 {
                if let Some(roi) = projected_component_square_roi_with_min(
                    component,
                    args,
                    project_x100,
                    args.rescue_min_area,
                    args.rescue_min_side,
                ) {
                    dst.push(roi);
                }
            }
        } else if let Some(roi) = projected_component_square_roi_with_min(
            component,
            args,
            args.weak_rescue_component_project_x100,
            args.rescue_min_area,
            args.rescue_min_side,
        ) {
            dst.push(roi);
        }
    }
    dst.len().saturating_sub(before)
}

fn append_weak_rescue_component_pca_quads(
    dst: &mut ArucoQuads,
    components: &[eidos_mask::Component],
    args: Args,
) -> usize {
    if !args.weak_rescue_component_pca_quads {
        return 0;
    }

    let mut count = 0usize;
    let mut mean_x = 0.0f32;
    let mut mean_y = 0.0f32;
    for component in components.iter().copied() {
        if !component_passes_for_weak_rescue_roi_proposal(component, args) {
            continue;
        }
        count += 1;
        mean_x += (component.min_x + component.max_x) as f32 * 0.5;
        mean_y += (component.min_y + component.max_y) as f32 * 0.5;
    }
    if count < 2 {
        return 0;
    }
    let inv_count = 1.0 / count as f32;
    mean_x *= inv_count;
    mean_y *= inv_count;

    let mut xx = 0.0f32;
    let mut xy = 0.0f32;
    let mut yy = 0.0f32;
    for component in components.iter().copied() {
        if !component_passes_for_weak_rescue_roi_proposal(component, args) {
            continue;
        }
        let cx = (component.min_x + component.max_x) as f32 * 0.5;
        let cy = (component.min_y + component.max_y) as f32 * 0.5;
        let dx = cx - mean_x;
        let dy = cy - mean_y;
        xx += dx * dx;
        xy += dx * dy;
        yy += dy * dy;
    }

    let angle = 0.5 * (2.0 * xy).atan2(xx - yy);
    let mut ux = angle.cos();
    let mut uy = angle.sin();
    if ux < 0.0 {
        ux = -ux;
        uy = -uy;
    }
    let vx = -uy;
    let vy = ux;
    const SCALES_X100: [u32; 5] = [100, 112, 125, 140, 160];
    let before = dst.items.len();
    for component in components.iter().copied() {
        if !component_passes_for_weak_rescue_roi_proposal(component, args) {
            continue;
        }
        if args.weak_rescue_component_pca_multi {
            for scale_x100 in SCALES_X100 {
                append_component_pca_quad(dst, component, args, ux, uy, vx, vy, scale_x100);
            }
        } else {
            append_component_pca_quad(dst, component, args, ux, uy, vx, vy, 125);
        }
    }
    dst.items.len().saturating_sub(before)
}

fn append_weak_rescue_component_perimeter_quads(
    dst: &mut ArucoQuads,
    components: &[eidos_mask::Component],
    args: Args,
) -> usize {
    if !args.weak_rescue_component_perimeter_quads {
        return 0;
    }
    const INSET_PERCENTS: [u32; 8] = [0, 8, 12, 16, 20, 24, 28, 32];
    let before = dst.items.len();
    for component in components.iter().copied() {
        if !component_passes_for_weak_rescue_roi_proposal(component, args) {
            continue;
        }
        if args.weak_rescue_component_perimeter_multi {
            for percent in INSET_PERCENTS {
                append_component_perimeter_quad(dst, component, args, percent, false);
                append_component_perimeter_quad(dst, component, args, percent, true);
            }
        } else {
            append_component_perimeter_quad(dst, component, args, 16, false);
            append_component_perimeter_quad(dst, component, args, 16, true);
        }
    }
    dst.items.len().saturating_sub(before)
}

fn append_component_perimeter_quad(
    dst: &mut ArucoQuads,
    component: eidos_mask::Component,
    args: Args,
    inset_percent: u32,
    flipped: bool,
) {
    let x0 = component.min_x as f32;
    let y0 = component.min_y as f32;
    let x1 = component.max_x as f32;
    let y1 = component.max_y as f32;
    let width = (x1 - x0).max(1.0);
    let height = (y1 - y0).max(1.0);
    let inset = inset_percent.min(45) as f32 / 100.0;
    let ix = width * inset;
    let iy = height * inset;
    let corners = if flipped {
        [
            PointI {
                x: (x1 - ix).round() as i32,
                y: y0.round() as i32,
            },
            PointI {
                x: x1.round() as i32,
                y: (y1 - iy).round() as i32,
            },
            PointI {
                x: (x0 + ix).round() as i32,
                y: y1.round() as i32,
            },
            PointI {
                x: x0.round() as i32,
                y: (y0 + iy).round() as i32,
            },
        ]
    } else {
        [
            PointI {
                x: (x0 + ix).round() as i32,
                y: y0.round() as i32,
            },
            PointI {
                x: x1.round() as i32,
                y: (y0 + iy).round() as i32,
            },
            PointI {
                x: (x1 - ix).round() as i32,
                y: y1.round() as i32,
            },
            PointI {
                x: x0.round() as i32,
                y: (y1 - iy).round() as i32,
            },
        ]
    };
    let quad = ArucoQuad { corners };
    if quad_passes_size_filters(quad, args) {
        dst.items.push(quad);
    }
}

#[derive(Clone, Copy)]
struct WeakGridComponent {
    component: eidos_mask::Component,
    cx: f32,
    cy: f32,
}

#[derive(Clone, Copy)]
struct WeakNeighborQuadSeed {
    cx: f32,
    cy: f32,
    ux: f32,
    uy: f32,
    vx: f32,
    vy: f32,
}

fn append_weak_rescue_component_neighbor_project_quads(
    dst: &mut ArucoQuads,
    components: &[eidos_mask::Component],
    seeds: &ArucoDetections,
    args: Args,
) -> usize {
    if !args.weak_rescue_component_neighbor_project_quads || seeds.items.is_empty() {
        return 0;
    }

    let mut seed_bases = Vec::with_capacity(seeds.items.len());
    for detection in &seeds.items {
        if let Some(seed) = weak_neighbor_quad_seed(detection.quad) {
            seed_bases.push(seed);
        }
    }
    if seed_bases.is_empty() {
        return 0;
    }

    const NEAREST_SEEDS: usize = 3;
    const MULTI_SCALES_X100: [u32; 7] = [115, 130, 150, 175, 205, 245, 295];
    let before = dst.items.len();
    for component in components.iter().copied() {
        if !component_passes_for_weak_rescue_roi_proposal(component, args)
            || component_has_decoded_detection(component, seeds)
        {
            continue;
        }

        let cx = (component.min_x + component.max_x) as f32 * 0.5;
        let cy = (component.min_y + component.max_y) as f32 * 0.5;
        let mut nearest: [Option<(f32, WeakNeighborQuadSeed)>; NEAREST_SEEDS] =
            [None; NEAREST_SEEDS];
        for seed in seed_bases.iter().copied() {
            let dx = cx - seed.cx;
            let dy = cy - seed.cy;
            let dist2 = dx.mul_add(dx, dy * dy);
            insert_nearest_weak_neighbor_seed(&mut nearest, dist2, seed);
        }

        for (_, seed) in nearest.into_iter().flatten() {
            if args.weak_rescue_component_neighbor_project_multi {
                for scale_x100 in MULTI_SCALES_X100 {
                    append_component_neighbor_project_quad(dst, component, args, seed, scale_x100);
                }
            } else {
                append_component_neighbor_project_quad(
                    dst,
                    component,
                    args,
                    seed,
                    args.weak_rescue_component_neighbor_project_x100,
                );
            }
        }
    }
    dst.items.len().saturating_sub(before)
}

fn weak_neighbor_quad_seed(quad: ArucoQuad) -> Option<WeakNeighborQuadSeed> {
    let center = detection_center(&quad);
    let left_mid_x = (quad.corners[0].x + quad.corners[3].x) as f32 * 0.5;
    let left_mid_y = (quad.corners[0].y + quad.corners[3].y) as f32 * 0.5;
    let right_mid_x = (quad.corners[1].x + quad.corners[2].x) as f32 * 0.5;
    let right_mid_y = (quad.corners[1].y + quad.corners[2].y) as f32 * 0.5;
    let top_mid_x = (quad.corners[0].x + quad.corners[1].x) as f32 * 0.5;
    let top_mid_y = (quad.corners[0].y + quad.corners[1].y) as f32 * 0.5;
    let bottom_mid_x = (quad.corners[2].x + quad.corners[3].x) as f32 * 0.5;
    let bottom_mid_y = (quad.corners[2].y + quad.corners[3].y) as f32 * 0.5;
    let ux = right_mid_x - left_mid_x;
    let uy = right_mid_y - left_mid_y;
    let vx = bottom_mid_x - top_mid_x;
    let vy = bottom_mid_y - top_mid_y;
    let u_len = ux.hypot(uy);
    let v_len = vx.hypot(vy);
    if u_len < 2.0 || v_len < 2.0 {
        return None;
    }
    let ux = ux / u_len;
    let uy = uy / u_len;
    let mut vx = vx / v_len;
    let mut vy = vy / v_len;
    let cross = ux.mul_add(vy, -uy * vx);
    if cross.abs() < 0.20 {
        return None;
    }
    if cross < 0.0 {
        vx = -vx;
        vy = -vy;
    }
    Some(WeakNeighborQuadSeed {
        cx: center.0,
        cy: center.1,
        ux,
        uy,
        vx,
        vy,
    })
}

fn insert_nearest_weak_neighbor_seed(
    nearest: &mut [Option<(f32, WeakNeighborQuadSeed)>],
    dist2: f32,
    seed: WeakNeighborQuadSeed,
) {
    let mut slot = nearest.len();
    for index in 0..nearest.len() {
        if nearest[index].is_none_or(|(best, _)| dist2 < best) {
            slot = index;
            break;
        }
    }
    if slot == nearest.len() {
        return;
    }
    for index in (slot + 1..nearest.len()).rev() {
        nearest[index] = nearest[index - 1];
    }
    nearest[slot] = Some((dist2, seed));
}

fn append_component_neighbor_project_quad(
    dst: &mut ArucoQuads,
    component: eidos_mask::Component,
    args: Args,
    seed: WeakNeighborQuadSeed,
    scale_x100: u32,
) {
    if scale_x100 == 0 {
        return;
    }
    let cx = (component.min_x + component.max_x) as f32 * 0.5;
    let cy = (component.min_y + component.max_y) as f32 * 0.5;
    let bounds = [
        (component.min_x as f32, component.min_y as f32),
        (component.max_x as f32, component.min_y as f32),
        (component.max_x as f32, component.max_y as f32),
        (component.min_x as f32, component.max_y as f32),
    ];
    let mut min_u = f32::INFINITY;
    let mut max_u = f32::NEG_INFINITY;
    let mut min_v = f32::INFINITY;
    let mut max_v = f32::NEG_INFINITY;
    for (x, y) in bounds {
        let dx = x - cx;
        let dy = y - cy;
        let pu = dx.mul_add(seed.ux, dy * seed.uy);
        let pv = dx.mul_add(seed.vx, dy * seed.vy);
        min_u = min_u.min(pu);
        max_u = max_u.max(pu);
        min_v = min_v.min(pv);
        max_v = max_v.max(pv);
    }
    let scale = scale_x100 as f32 / 100.0;
    let half_u = (max_u - min_u).abs() * 0.5 * scale;
    let half_v = (max_v - min_v).abs() * 0.5 * scale;
    if half_u < 1.0 || half_v < 1.0 {
        return;
    }
    let quad = ArucoQuad {
        corners: [
            point_from_basis(cx, cy, seed.ux, seed.uy, seed.vx, seed.vy, -half_u, -half_v),
            point_from_basis(cx, cy, seed.ux, seed.uy, seed.vx, seed.vy, half_u, -half_v),
            point_from_basis(cx, cy, seed.ux, seed.uy, seed.vx, seed.vy, half_u, half_v),
            point_from_basis(cx, cy, seed.ux, seed.uy, seed.vx, seed.vy, -half_u, half_v),
        ],
    };
    if quad_passes_size_filters(quad, args) {
        dst.items.push(quad);
    }
}

fn append_weak_rescue_component_grid_quads(
    dst: &mut ArucoQuads,
    components: &[eidos_mask::Component],
    args: Args,
) -> usize {
    if !args.weak_rescue_component_grid_quads {
        return 0;
    }

    let mut grid_components = Vec::with_capacity(components.len());
    for component in components.iter().copied() {
        if !component_passes_for_weak_rescue_roi_proposal(component, args) {
            continue;
        }
        grid_components.push(WeakGridComponent {
            component,
            cx: (component.min_x + component.max_x) as f32 * 0.5,
            cy: (component.min_y + component.max_y) as f32 * 0.5,
        });
    }
    if grid_components.len() < 3 {
        return 0;
    }

    let Some((ux, uy, vx, vy)) = estimate_component_grid_axes(&grid_components) else {
        return 0;
    };

    const GRID_MULTI_SCALES_X100: [u32; 7] = [105, 118, 132, 150, 175, 210, 250];
    let before = dst.items.len();
    for (component_index, grid_component) in grid_components.iter().copied().enumerate() {
        let (local_ux, local_uy, local_vx, local_vy) =
            estimate_component_local_grid_axes(&grid_components, component_index, ux, uy, vx, vy);
        if args.weak_rescue_component_grid_multi {
            for scale_x100 in GRID_MULTI_SCALES_X100 {
                append_component_skew_basis_quad(
                    dst,
                    grid_component.component,
                    args,
                    local_ux,
                    local_uy,
                    local_vx,
                    local_vy,
                    scale_x100,
                );
            }
        } else {
            append_component_skew_basis_quad(
                dst,
                grid_component.component,
                args,
                local_ux,
                local_uy,
                local_vx,
                local_vy,
                150,
            );
        }
    }
    dst.items.len().saturating_sub(before)
}

fn append_weak_rescue_component_lattice_quads(
    dst: &mut ArucoQuads,
    components: &[eidos_mask::Component],
    detections: &ArucoDetections,
    args: Args,
) -> usize {
    if !args.weak_rescue_component_lattice_quads {
        return 0;
    }

    let mut grid_components = Vec::with_capacity(components.len());
    for component in components.iter().copied() {
        if !component_passes_for_weak_rescue_roi_proposal(component, args) {
            continue;
        }
        grid_components.push(WeakGridComponent {
            component,
            cx: (component.min_x + component.max_x) as f32 * 0.5,
            cy: (component.min_y + component.max_y) as f32 * 0.5,
        });
    }
    if grid_components.len() < 4 {
        return 0;
    }

    let Some((ux, uy, vx, vy)) = estimate_component_grid_axes(&grid_components) else {
        return 0;
    };
    let Some(spacing_u) = estimate_component_axis_spacing(&grid_components, ux, uy, vx, vy, true)
    else {
        return 0;
    };
    let Some(spacing_v) = estimate_component_axis_spacing(&grid_components, ux, uy, vx, vy, false)
    else {
        return 0;
    };

    const LATTICE_FULL_SCALES_X100: [u32; 5] = [60, 70, 80, 90, 102];
    const LATTICE_FULL_SHIFTS_X100: [(i32, i32); 9] = [
        (0, 0),
        (-8, 0),
        (8, 0),
        (0, -8),
        (0, 8),
        (-8, -8),
        (8, -8),
        (-8, 8),
        (8, 8),
    ];
    const LATTICE_FULL_PERIMETER_INSETS: [u32; 8] = [0, 8, 12, 16, 20, 24, 28, 32];
    const LATTICE_COMPACT_SCALES_X100: [u32; 3] = [70, 82, 96];
    const LATTICE_COMPACT_SHIFTS_X100: [(i32, i32); 5] =
        [(0, 0), (-7, 0), (7, 0), (0, -7), (0, 7)];
    const LATTICE_COMPACT_PERIMETER_INSETS: [u32; 3] = [8, 16, 24];
    const LATTICE_CENTER_SCALES_X100: [u32; 5] = [60, 70, 80, 90, 102];
    const LATTICE_CENTER_SHIFTS_X100: [(i32, i32); 1] = [(0, 0)];
    const LATTICE_SHIFT_FIXED_SCALES_X100: [u32; 2] = [74, 90];
    const LATTICE_SHIFT_FIXED_PERIMETER_INSETS: [u32; 1] = [16];
    const LATTICE_NO_PERIMETER_INSETS: [u32; 0] = [];
    let (multi_scales, multi_shifts, perimeter_insets): (&[u32], &[(i32, i32)], &[u32]) =
        match args.weak_rescue_component_lattice_preset {
            1 => (
                &LATTICE_COMPACT_SCALES_X100,
                &LATTICE_COMPACT_SHIFTS_X100,
                &LATTICE_COMPACT_PERIMETER_INSETS,
            ),
            2 => (
                &LATTICE_CENTER_SCALES_X100,
                &LATTICE_CENTER_SHIFTS_X100,
                &LATTICE_COMPACT_PERIMETER_INSETS,
            ),
            3 => (
                &LATTICE_SHIFT_FIXED_SCALES_X100,
                &LATTICE_FULL_SHIFTS_X100,
                &LATTICE_SHIFT_FIXED_PERIMETER_INSETS,
            ),
            4 => (
                &LATTICE_COMPACT_SCALES_X100,
                &LATTICE_COMPACT_SHIFTS_X100,
                &LATTICE_NO_PERIMETER_INSETS,
            ),
            _ => (
                &LATTICE_FULL_SCALES_X100,
                &LATTICE_FULL_SHIFTS_X100,
                &LATTICE_FULL_PERIMETER_INSETS,
            ),
        };
    let before = dst.items.len();
    for (component_index, grid_component) in grid_components.iter().copied().enumerate() {
        if component_has_decoded_detection(grid_component.component, detections) {
            continue;
        }
        if args.weak_rescue_component_lattice_multi {
            for &inset_percent in perimeter_insets {
                append_component_perimeter_quad(
                    dst,
                    grid_component.component,
                    args,
                    inset_percent,
                    false,
                );
                append_component_perimeter_quad(
                    dst,
                    grid_component.component,
                    args,
                    inset_percent,
                    true,
                );
            }
        } else {
            append_component_perimeter_quad(dst, grid_component.component, args, 16, false);
            append_component_perimeter_quad(dst, grid_component.component, args, 16, true);
        }

        let (local_ux, local_uy, local_vx, local_vy) =
            estimate_component_local_grid_axes(&grid_components, component_index, ux, uy, vx, vy);
        let (local_spacing_u, local_spacing_v) = estimate_component_local_axis_spacings(
            &grid_components,
            component_index,
            local_ux,
            local_uy,
            local_vx,
            local_vy,
            spacing_u,
            spacing_v,
        );
        if args.weak_rescue_component_lattice_multi {
            for &scale_x100 in multi_scales {
                for &(shift_u_x100, shift_v_x100) in multi_shifts {
                    append_component_lattice_quad(
                        dst,
                        grid_component,
                        args,
                        local_ux,
                        local_uy,
                        local_vx,
                        local_vy,
                        local_spacing_u,
                        local_spacing_v,
                        scale_x100,
                        shift_u_x100,
                        shift_v_x100,
                    );
                }
            }
        } else {
            append_component_lattice_quad(
                dst,
                grid_component,
                args,
                local_ux,
                local_uy,
                local_vx,
                local_vy,
                local_spacing_u,
                local_spacing_v,
                74,
                0,
                0,
            );
        }
    }
    dst.items.len().saturating_sub(before)
}

fn estimate_component_axis_spacing(
    components: &[WeakGridComponent],
    ux: f32,
    uy: f32,
    vx: f32,
    vy: f32,
    use_u_axis: bool,
) -> Option<f32> {
    let mut spacings = Vec::with_capacity(components.len());
    for (index, component) in components.iter().copied().enumerate() {
        let mut best = f32::INFINITY;
        for (other_index, other) in components.iter().copied().enumerate() {
            if index == other_index {
                continue;
            }
            let dx = other.cx - component.cx;
            let dy = other.cy - component.cy;
            let pu = dx.mul_add(ux, dy * uy).abs();
            let pv = dx.mul_add(vx, dy * vy).abs();
            let (along, across) = if use_u_axis { (pu, pv) } else { (pv, pu) };
            if along <= 4.0 || across * 100.0 > along * 48.0 {
                continue;
            }
            best = best.min(along);
        }
        if best.is_finite() {
            spacings.push(best);
        }
    }
    median_f32(&mut spacings)
}

#[allow(clippy::too_many_arguments)]
fn estimate_component_local_axis_spacings(
    components: &[WeakGridComponent],
    index: usize,
    ux: f32,
    uy: f32,
    vx: f32,
    vy: f32,
    fallback_u: f32,
    fallback_v: f32,
) -> (f32, f32) {
    let component = components[index];
    let mut best_u = f32::INFINITY;
    let mut best_v = f32::INFINITY;
    for (other_index, other) in components.iter().copied().enumerate() {
        if other_index == index {
            continue;
        }
        let dx = other.cx - component.cx;
        let dy = other.cy - component.cy;
        let pu = dx.mul_add(ux, dy * uy).abs();
        let pv = dx.mul_add(vx, dy * vy).abs();
        if pu > 4.0 && pv * 100.0 <= pu * 48.0 {
            best_u = best_u.min(pu);
        }
        if pv > 4.0 && pu * 100.0 <= pv * 48.0 {
            best_v = best_v.min(pv);
        }
    }
    let min_u = fallback_u * 0.55;
    let max_u = fallback_u * 1.85;
    let min_v = fallback_v * 0.55;
    let max_v = fallback_v * 1.85;
    (
        if best_u.is_finite() {
            best_u.clamp(min_u, max_u)
        } else {
            fallback_u
        },
        if best_v.is_finite() {
            best_v.clamp(min_v, max_v)
        } else {
            fallback_v
        },
    )
}

fn median_f32(values: &mut [f32]) -> Option<f32> {
    if values.is_empty() {
        return None;
    }
    values.sort_by(|a, b| a.total_cmp(b));
    Some(values[values.len() / 2])
}

#[allow(clippy::too_many_arguments)]
fn append_component_lattice_quad(
    dst: &mut ArucoQuads,
    component: WeakGridComponent,
    args: Args,
    ux: f32,
    uy: f32,
    vx: f32,
    vy: f32,
    spacing_u: f32,
    spacing_v: f32,
    scale_x100: u32,
    shift_u_x100: i32,
    shift_v_x100: i32,
) {
    if scale_x100 == 0 {
        return;
    }
    let scale = scale_x100 as f32 / 100.0;
    let half_u = spacing_u * scale * 0.5;
    let half_v = spacing_v * scale * 0.5;
    if half_u < 1.0 || half_v < 1.0 {
        return;
    }
    let center_x = component.cx
        + ux * (spacing_u * shift_u_x100 as f32 / 100.0)
        + vx * (spacing_v * shift_v_x100 as f32 / 100.0);
    let center_y = component.cy
        + uy * (spacing_u * shift_u_x100 as f32 / 100.0)
        + vy * (spacing_v * shift_v_x100 as f32 / 100.0);
    let quad = ArucoQuad {
        corners: [
            point_from_basis(center_x, center_y, ux, uy, vx, vy, -half_u, -half_v),
            point_from_basis(center_x, center_y, ux, uy, vx, vy, half_u, -half_v),
            point_from_basis(center_x, center_y, ux, uy, vx, vy, half_u, half_v),
            point_from_basis(center_x, center_y, ux, uy, vx, vy, -half_u, half_v),
        ],
    };
    if quad_passes_size_filters(quad, args) {
        dst.items.push(quad);
    }
}

fn estimate_component_local_grid_axes(
    components: &[WeakGridComponent],
    index: usize,
    ux: f32,
    uy: f32,
    vx: f32,
    vy: f32,
) -> (f32, f32, f32, f32) {
    let component = components[index];
    let mut right = (f32::INFINITY, 0.0f32, 0.0f32);
    let mut left = (f32::INFINITY, 0.0f32, 0.0f32);
    let mut down = (f32::INFINITY, 0.0f32, 0.0f32);
    let mut up = (f32::INFINITY, 0.0f32, 0.0f32);

    for (other_index, other) in components.iter().copied().enumerate() {
        if other_index == index {
            continue;
        }
        let dx = other.cx - component.cx;
        let dy = other.cy - component.cy;
        let pu = dx * ux + dy * uy;
        let pv = dx * vx + dy * vy;
        let abs_u = pu.abs();
        let abs_v = pv.abs();
        let dist2 = dx.mul_add(dx, dy * dy);
        if dist2 <= 1.0 {
            continue;
        }

        if abs_v * 100.0 <= abs_u * 45.0 {
            if pu > 0.0 && dist2 < right.0 {
                right = (dist2, dx, dy);
            } else if pu < 0.0 && dist2 < left.0 {
                left = (dist2, dx, dy);
            }
        }
        if abs_u * 100.0 <= abs_v * 45.0 {
            if pv > 0.0 && dist2 < down.0 {
                down = (dist2, dx, dy);
            } else if pv < 0.0 && dist2 < up.0 {
                up = (dist2, dx, dy);
            }
        }
    }

    let (local_ux, local_uy) = local_axis_from_neighbors(right, left, ux, uy);
    let (mut local_vx, mut local_vy) = local_axis_from_neighbors(down, up, vx, vy);
    let cross = local_ux.mul_add(local_vy, -local_uy * local_vx);
    if cross.abs() < 0.20 {
        return (ux, uy, vx, vy);
    }
    if cross < 0.0 {
        local_vx = -local_vx;
        local_vy = -local_vy;
    }
    (local_ux, local_uy, local_vx, local_vy)
}

fn local_axis_from_neighbors(
    positive: (f32, f32, f32),
    negative: (f32, f32, f32),
    fallback_x: f32,
    fallback_y: f32,
) -> (f32, f32) {
    let mut x = 0.0f32;
    let mut y = 0.0f32;
    if positive.0.is_finite() {
        x += positive.1;
        y += positive.2;
    }
    if negative.0.is_finite() {
        x -= negative.1;
        y -= negative.2;
    }
    let len = x.hypot(y);
    if len > 1.0 {
        return (x / len, y / len);
    }
    (fallback_x, fallback_y)
}

fn estimate_component_grid_axes(components: &[WeakGridComponent]) -> Option<(f32, f32, f32, f32)> {
    const BINS: usize = 36;
    const NEIGHBORS: usize = 4;
    let mut hist = [0.0f32; BINS];
    let mut cos2 = [0.0f32; BINS];
    let mut sin2 = [0.0f32; BINS];

    for (i, component) in components.iter().copied().enumerate() {
        let mut nearest = [(f32::INFINITY, 0.0f32, 0.0f32); NEIGHBORS];
        for (j, other) in components.iter().copied().enumerate() {
            if i == j {
                continue;
            }
            let dx = other.cx - component.cx;
            let dy = other.cy - component.cy;
            let dist2 = dx.mul_add(dx, dy * dy);
            if dist2 <= 1.0 {
                continue;
            }
            let mut slot = NEIGHBORS;
            for index in 0..NEIGHBORS {
                if dist2 < nearest[index].0 {
                    slot = index;
                    break;
                }
            }
            if slot == NEIGHBORS {
                continue;
            }
            for index in (slot + 1..NEIGHBORS).rev() {
                nearest[index] = nearest[index - 1];
            }
            nearest[slot] = (dist2, dx, dy);
        }

        for (dist2, dx, dy) in nearest {
            if !dist2.is_finite() {
                continue;
            }
            let mut angle = dy.atan2(dx);
            if angle < 0.0 {
                angle += std::f32::consts::PI;
            }
            if angle >= std::f32::consts::PI {
                angle -= std::f32::consts::PI;
            }
            let bin = ((angle * BINS as f32 / std::f32::consts::PI).round() as usize) % BINS;
            let weight = 1.0 / dist2.sqrt().max(1.0);
            hist[bin] += weight;
            cos2[bin] += (angle * 2.0).cos() * weight;
            sin2[bin] += (angle * 2.0).sin() * weight;
        }
    }

    let first = hist
        .iter()
        .copied()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(&b.1))?;
    if first.1 <= 0.0 {
        return None;
    }

    let mut second: Option<(usize, f32)> = None;
    for (bin, score) in hist.iter().copied().enumerate() {
        if score <= 0.0 {
            continue;
        }
        let diff = bin.abs_diff(first.0);
        let wrapped = diff.min(BINS - diff);
        if !(7..=29).contains(&wrapped) {
            continue;
        }
        if second.is_none_or(|(_, best)| score > best) {
            second = Some((bin, score));
        }
    }
    let second = second?;

    let angle0 = component_grid_bin_angle(first.0, cos2[first.0], sin2[first.0]);
    let angle1 = component_grid_bin_angle(second.0, cos2[second.0], sin2[second.0]);
    let ux = angle0.cos();
    let uy = angle0.sin();
    let mut vx = angle1.cos();
    let mut vy = angle1.sin();
    let cross = ux.mul_add(vy, -uy * vx);
    if cross.abs() < 0.25 {
        return None;
    }
    if cross < 0.0 {
        vx = -vx;
        vy = -vy;
    }
    Some((ux, uy, vx, vy))
}

fn component_grid_bin_angle(bin: usize, cos2: f32, sin2: f32) -> f32 {
    if cos2 != 0.0 || sin2 != 0.0 {
        let mut angle = 0.5 * sin2.atan2(cos2);
        if angle < 0.0 {
            angle += std::f32::consts::PI;
        }
        angle
    } else {
        (bin as f32 + 0.5) * std::f32::consts::PI / 36.0
    }
}

#[allow(clippy::too_many_arguments)]
fn append_component_skew_basis_quad(
    dst: &mut ArucoQuads,
    component: eidos_mask::Component,
    args: Args,
    ux: f32,
    uy: f32,
    vx: f32,
    vy: f32,
    scale_x100: u32,
) {
    let det = ux.mul_add(vy, -uy * vx);
    if det.abs() < 0.25 {
        return;
    }
    let cx = (component.min_x + component.max_x) as f32 * 0.5;
    let cy = (component.min_y + component.max_y) as f32 * 0.5;
    let bounds = [
        (component.min_x as f32, component.min_y as f32),
        (component.max_x as f32, component.min_y as f32),
        (component.max_x as f32, component.max_y as f32),
        (component.min_x as f32, component.max_y as f32),
    ];
    let mut min_u = f32::INFINITY;
    let mut max_u = f32::NEG_INFINITY;
    let mut min_v = f32::INFINITY;
    let mut max_v = f32::NEG_INFINITY;
    for (x, y) in bounds {
        let dx = x - cx;
        let dy = y - cy;
        let pu = dx.mul_add(vy, -dy * vx) / det;
        let pv = ux.mul_add(dy, -uy * dx) / det;
        min_u = min_u.min(pu);
        max_u = max_u.max(pu);
        min_v = min_v.min(pv);
        max_v = max_v.max(pv);
    }
    let scale = scale_x100 as f32 / 100.0;
    let half_u = (max_u - min_u).abs() * 0.5 * scale;
    let half_v = (max_v - min_v).abs() * 0.5 * scale;
    if half_u < 1.0 || half_v < 1.0 {
        return;
    }
    let quad = ArucoQuad {
        corners: [
            point_from_basis(cx, cy, ux, uy, vx, vy, -half_u, -half_v),
            point_from_basis(cx, cy, ux, uy, vx, vy, half_u, -half_v),
            point_from_basis(cx, cy, ux, uy, vx, vy, half_u, half_v),
            point_from_basis(cx, cy, ux, uy, vx, vy, -half_u, half_v),
        ],
    };
    if quad_passes_size_filters(quad, args) {
        dst.items.push(quad);
    }
}

#[allow(clippy::too_many_arguments)]
fn append_component_pca_quad(
    dst: &mut ArucoQuads,
    component: eidos_mask::Component,
    args: Args,
    ux: f32,
    uy: f32,
    vx: f32,
    vy: f32,
    scale_x100: u32,
) {
    let cx = (component.min_x + component.max_x) as f32 * 0.5;
    let cy = (component.min_y + component.max_y) as f32 * 0.5;
    let bounds = [
        (component.min_x as f32, component.min_y as f32),
        (component.max_x as f32, component.min_y as f32),
        (component.max_x as f32, component.max_y as f32),
        (component.min_x as f32, component.max_y as f32),
    ];
    let mut min_u = f32::INFINITY;
    let mut max_u = f32::NEG_INFINITY;
    let mut min_v = f32::INFINITY;
    let mut max_v = f32::NEG_INFINITY;
    for (x, y) in bounds {
        let dx = x - cx;
        let dy = y - cy;
        let pu = dx * ux + dy * uy;
        let pv = dx * vx + dy * vy;
        min_u = min_u.min(pu);
        max_u = max_u.max(pu);
        min_v = min_v.min(pv);
        max_v = max_v.max(pv);
    }
    let scale = scale_x100 as f32 / 100.0;
    let half_u = (max_u - min_u).abs() * 0.5 * scale;
    let half_v = (max_v - min_v).abs() * 0.5 * scale;
    if half_u < 1.0 || half_v < 1.0 {
        return;
    }
    let quad = ArucoQuad {
        corners: [
            point_from_basis(cx, cy, ux, uy, vx, vy, -half_u, -half_v),
            point_from_basis(cx, cy, ux, uy, vx, vy, half_u, -half_v),
            point_from_basis(cx, cy, ux, uy, vx, vy, half_u, half_v),
            point_from_basis(cx, cy, ux, uy, vx, vy, -half_u, half_v),
        ],
    };
    if quad_passes_size_filters(quad, args) {
        dst.items.push(quad);
    }
}

fn point_from_basis(
    cx: f32,
    cy: f32,
    ux: f32,
    uy: f32,
    vx: f32,
    vy: f32,
    du: f32,
    dv: f32,
) -> PointI {
    PointI {
        x: (cx + ux * du + vx * dv).round() as i32,
        y: (cy + uy * du + vy * dv).round() as i32,
    }
}

fn append_weak_rescue_hole_quads(
    args: Args,
    compact_high_pass_run_bands: &[CompactHighPassRunBand],
    band_count: usize,
    hole_run_length: &mut ConnectedComponents,
    dst: &mut ArucoQuads,
) -> Result<usize, Box<dyn std::error::Error>> {
    if !args.weak_rescue_hole_quads || args.weak_rescue_hole_project_x100 == 0 {
        return Ok(0);
    }
    let run_count_hint = compact_high_pass_run_count(compact_high_pass_run_bands, band_count)
        .saturating_add(args.height);
    let components = hole_run_length
        .apply_sorted_binary_runs_without_label_image_with_component_filter(
            args.width as u32,
            args.height as u32,
            InverseCompactRunBandIter::new(compact_high_pass_run_bands, band_count, args.width),
            run_count_hint,
            weak_rescue_hole_component_filter_config(args),
        )?;
    if std::env::var_os("EIDOS_WEAK_RESCUE_HOLE_DEBUG").is_some() {
        eprintln!(
            "weak_rescue_hole_components={}",
            components_csv_boxes(components.items.as_slice())
        );
    }
    let before = dst.items.len();
    const PROJECT_VARIANTS_X100: [u32; 7] = [130, 150, 170, 190, 220, 260, 300];
    for component in components.items.iter().copied() {
        if component_touches_frame_edge(component, args) {
            continue;
        }
        if args.weak_rescue_hole_extrema_quads {
            if args.weak_rescue_hole_project_multi {
                for project_x100 in PROJECT_VARIANTS_X100 {
                    if let Some(quad) = inverse_component_extrema_projected_quad(
                        args,
                        compact_high_pass_run_bands,
                        band_count,
                        component,
                        project_x100,
                    ) {
                        dst.items.push(quad);
                    }
                }
            } else if let Some(quad) = inverse_component_extrema_projected_quad(
                args,
                compact_high_pass_run_bands,
                band_count,
                component,
                args.weak_rescue_hole_project_x100,
            ) {
                dst.items.push(quad);
            }
        } else if args.weak_rescue_hole_project_multi {
            for project_x100 in PROJECT_VARIANTS_X100 {
                let Some(roi) = projected_component_square_roi_with_min(
                    component,
                    args,
                    project_x100,
                    args.weak_rescue_hole_min_area,
                    args.weak_rescue_hole_min_side,
                ) else {
                    continue;
                };
                dst.items.push(roi_quad(roi));
            }
        } else {
            let Some(roi) = projected_component_square_roi_with_min(
                component,
                args,
                args.weak_rescue_hole_project_x100,
                args.weak_rescue_hole_min_area,
                args.weak_rescue_hole_min_side,
            ) else {
                continue;
            };
            dst.items.push(roi_quad(roi));
        }
    }
    Ok(dst.items.len().saturating_sub(before))
}

#[derive(Clone, Copy)]
struct HoleCluster {
    roi: FrameRoi,
    area: u32,
    members: u32,
}

#[derive(Clone, Copy)]
struct HorizontalEdgeRun {
    x0: u32,
    x1: u32,
    y: u32,
}

fn append_weak_rescue_hole_cluster_quads(
    args: Args,
    compact_high_pass_run_bands: &[CompactHighPassRunBand],
    band_count: usize,
    hole_run_length: &mut ConnectedComponents,
    dst: &mut ArucoQuads,
) -> Result<usize, Box<dyn std::error::Error>> {
    if !args.weak_rescue_hole_cluster_quads || args.weak_rescue_hole_project_x100 == 0 {
        return Ok(0);
    }
    let run_count_hint = compact_high_pass_run_count(compact_high_pass_run_bands, band_count)
        .saturating_add(args.height);
    let components = hole_run_length
        .apply_sorted_binary_runs_without_label_image_with_component_filter(
            args.width as u32,
            args.height as u32,
            InverseCompactRunBandIter::new(compact_high_pass_run_bands, band_count, args.width),
            run_count_hint,
            weak_rescue_hole_component_filter_config(args),
        )?;
    let mut clusters = Vec::<HoleCluster>::new();
    for component in components.items.iter().copied() {
        if component_touches_frame_edge(component, args) {
            continue;
        }
        let roi = component_roi_unpadded(component, args);
        if !hole_cluster_roi_bounds_reasonable(args, roi) {
            continue;
        }
        clusters.push(HoleCluster {
            roi,
            area: component.area,
            members: 1,
        });
    }
    merge_hole_clusters(args, &mut clusters);

    if std::env::var_os("EIDOS_WEAK_RESCUE_HOLE_DEBUG").is_some() {
        eprintln!(
            "weak_rescue_hole_clusters={}",
            hole_clusters_csv_boxes(clusters.as_slice())
        );
    }

    let before = dst.items.len();
    const PROJECT_VARIANTS_X100: [u32; 7] = [130, 150, 170, 190, 220, 260, 300];
    for cluster in clusters.iter().copied() {
        if cluster.members < 2 || !hole_cluster_final_passes(args, cluster) {
            continue;
        }
        if args.weak_rescue_hole_project_multi {
            for project_x100 in PROJECT_VARIANTS_X100 {
                let Some(roi) = projected_square_roi_from_roi(
                    cluster.roi,
                    args,
                    project_x100,
                    args.weak_rescue_hole_min_area,
                    args.weak_rescue_hole_min_side,
                ) else {
                    continue;
                };
                dst.items.push(roi_quad(roi));
            }
        } else {
            let Some(roi) = projected_square_roi_from_roi(
                cluster.roi,
                args,
                args.weak_rescue_hole_project_x100,
                args.weak_rescue_hole_min_area,
                args.weak_rescue_hole_min_side,
            ) else {
                continue;
            };
            dst.items.push(roi_quad(roi));
        }
    }
    Ok(dst.items.len().saturating_sub(before))
}

fn append_luma_tile_rois(
    args: Args,
    gray: &[u8],
    scratch: &mut LumaTileRoiScratch,
    dst: &mut Vec<FrameRoi>,
) -> usize {
    if !args.luma_tile_rois || gray.len() < args.width.saturating_mul(args.height) {
        return 0;
    }
    let tile_w = args.luma_tile_width.max(1);
    let tile_h = args.luma_tile_height.max(1);
    let tile_cols = args.width.div_ceil(tile_w).max(1);
    let tile_rows = args.height.div_ceil(tile_h).max(1);
    let tile_count = tile_cols.saturating_mul(tile_rows);
    scratch.means.resize(tile_count, 0);
    scratch.active.resize(tile_count, 0);
    scratch.dilated.resize(tile_count, 0);
    scratch.visited.resize(tile_count, 0);
    scratch.active.fill(0);
    scratch.dilated.fill(0);
    scratch.visited.fill(0);
    scratch.proposals.clear();

    for ty in 0..tile_rows {
        let y0 = ty.saturating_mul(tile_h);
        let y1 = y0.saturating_add(tile_h).min(args.height);
        for tx in 0..tile_cols {
            let x0 = tx.saturating_mul(tile_w);
            let x1 = x0.saturating_add(tile_w).min(args.width);
            let mut sum = 0u32;
            for y in y0..y1 {
                let start = y.saturating_mul(args.width).saturating_add(x0);
                let end = y.saturating_mul(args.width).saturating_add(x1);
                for value in &gray[start..end] {
                    sum = sum.saturating_add(u32::from(*value));
                }
            }
            let count = (x1 - x0).saturating_mul(y1 - y0).max(1) as u32;
            scratch.means[ty * tile_cols + tx] = (sum / count) as u16;
        }
    }

    let local_radius = args.luma_tile_local_radius;
    for ty in 0..tile_rows {
        let y0 = ty.saturating_sub(local_radius);
        let y1 = ty
            .saturating_add(local_radius)
            .saturating_add(1)
            .min(tile_rows);
        for tx in 0..tile_cols {
            let x0 = tx.saturating_sub(local_radius);
            let x1 = tx
                .saturating_add(local_radius)
                .saturating_add(1)
                .min(tile_cols);
            let idx = ty * tile_cols + tx;
            let mean = scratch.means[idx];
            let mut local_sum = 0u32;
            let mut local_count = 0u32;
            let mut local_max = 0u16;
            for ny in y0..y1 {
                for nx in x0..x1 {
                    if ny == ty && nx == tx {
                        continue;
                    }
                    let neighbor = scratch.means[ny * tile_cols + nx];
                    local_sum = local_sum.saturating_add(u32::from(neighbor));
                    local_count = local_count.saturating_add(1);
                    local_max = local_max.max(neighbor);
                }
            }
            if local_count == 0 {
                continue;
            }
            let local_mean = (local_sum / local_count) as u16;
            let contrast_to_mean = local_mean.saturating_sub(mean);
            let contrast_to_max = local_max.saturating_sub(mean);
            if contrast_to_max >= args.luma_tile_min_contrast
                && (contrast_to_mean >= args.luma_tile_dark_delta
                    || contrast_to_max >= args.luma_tile_min_contrast.saturating_mul(2))
            {
                scratch.active[idx] = 1;
            }
        }
    }

    let dilate = args.luma_tile_dilate;
    if dilate == 0 {
        scratch.dilated.copy_from_slice(&scratch.active);
    } else {
        for ty in 0..tile_rows {
            for tx in 0..tile_cols {
                if scratch.active[ty * tile_cols + tx] == 0 {
                    continue;
                }
                let y0 = ty.saturating_sub(dilate);
                let y1 = ty.saturating_add(dilate).saturating_add(1).min(tile_rows);
                let x0 = tx.saturating_sub(dilate);
                let x1 = tx.saturating_add(dilate).saturating_add(1).min(tile_cols);
                for ny in y0..y1 {
                    for nx in x0..x1 {
                        scratch.dilated[ny * tile_cols + nx] = 1;
                    }
                }
            }
        }
    }

    let min_tiles = args.luma_tile_min_tiles.max(1);
    let before = dst.len();
    for start in 0..tile_count {
        if scratch.dilated[start] == 0 || scratch.visited[start] != 0 {
            continue;
        }
        scratch.stack.clear();
        scratch.stack.push(start);
        scratch.visited[start] = 1;
        let mut min_tx = tile_cols;
        let mut min_ty = tile_rows;
        let mut max_tx = 0usize;
        let mut max_ty = 0usize;
        let mut count = 0usize;
        while let Some(idx) = scratch.stack.pop() {
            let tx = idx % tile_cols;
            let ty = idx / tile_cols;
            min_tx = min_tx.min(tx);
            min_ty = min_ty.min(ty);
            max_tx = max_tx.max(tx);
            max_ty = max_ty.max(ty);
            count += 1;
            let y0 = ty.saturating_sub(1);
            let y1 = ty.saturating_add(2).min(tile_rows);
            let x0 = tx.saturating_sub(1);
            let x1 = tx.saturating_add(2).min(tile_cols);
            for ny in y0..y1 {
                for nx in x0..x1 {
                    let next = ny * tile_cols + nx;
                    if scratch.dilated[next] != 0 && scratch.visited[next] == 0 {
                        scratch.visited[next] = 1;
                        scratch.stack.push(next);
                    }
                }
            }
        }
        if count < min_tiles {
            continue;
        }
        let x0 = min_tx.saturating_mul(tile_w).min(args.width);
        let y0 = min_ty.saturating_mul(tile_h).min(args.height);
        let x1 = (max_tx + 1).saturating_mul(tile_w).min(args.width);
        let y1 = (max_ty + 1).saturating_mul(tile_h).min(args.height);
        let width = x1.saturating_sub(x0);
        let height = y1.saturating_sub(y0);
        if width == 0 || height == 0 || width.min(height) < args.luma_tile_min_side as usize {
            continue;
        }
        scratch.proposals.push(expand_roi(
            FrameRoi {
                x: x0 as u32,
                y: y0 as u32,
                width: width as u32,
                height: height as u32,
            },
            args.luma_tile_pad,
            args,
        ));
    }

    if scratch.proposals.len() > args.luma_tile_max_rois {
        scratch
            .proposals
            .sort_unstable_by_key(|roi| std::cmp::Reverse(roi_area(*roi)));
        scratch.proposals.truncate(args.luma_tile_max_rois);
    }
    dst.extend(scratch.proposals.iter().copied());
    dst.len().saturating_sub(before)
}

fn append_horizontal_edge_pair_rois(
    args: Args,
    compact_high_pass_run_bands: &[CompactHighPassRunBand],
    dst: &mut Vec<FrameRoi>,
) -> usize {
    if !args.horizontal_edge_rois {
        return 0;
    }
    let band_count = args
        .mask_row_bands
        .max(1)
        .min(args.height)
        .min(compact_high_pass_run_bands.len());
    let min_run = args.horizontal_edge_min_run.max(args.min_width);
    let max_run = args.horizontal_edge_max_run.max(min_run);
    let mut edges = Vec::<HorizontalEdgeRun>::new();
    for (_, runs, row_start) in &compact_high_pass_run_bands[..band_count] {
        let row_offsets = runs.row_offsets();
        let all_runs = runs.runs();
        for local_y in 0..runs.height() as usize {
            let global_y = row_start.saturating_add(local_y);
            if global_y >= args.height {
                break;
            }
            let start = row_offsets[local_y];
            let end = row_offsets[local_y + 1];
            for run in all_runs[start..end].iter().copied() {
                let x0 = run.start_x as u32;
                let x1 = run.end_x as u32;
                let len = x1.saturating_sub(x0);
                if len >= min_run && len <= max_run {
                    edges.push(HorizontalEdgeRun {
                        x0,
                        x1: x1.saturating_sub(1),
                        y: global_y as u32,
                    });
                }
            }
        }
    }
    if edges.len() < 2 {
        return 0;
    }
    edges.sort_unstable_by_key(|edge| (edge.y, edge.x0));

    let before = dst.len();
    let x_slop = args.horizontal_edge_x_slop;
    let max_rois = args.horizontal_edge_max_rois;
    for (index, top) in edges.iter().copied().enumerate() {
        if dst.len().saturating_sub(before) >= max_rois {
            break;
        }
        let top_len = top.x1.saturating_sub(top.x0).saturating_add(1);
        for bottom in edges[index + 1..].iter().copied() {
            let dy = bottom.y.saturating_sub(top.y);
            if dy < args.min_height {
                continue;
            }
            let bottom_len = bottom.x1.saturating_sub(bottom.x0).saturating_add(1);
            let avg_len = top_len.saturating_add(bottom_len) / 2;
            let max_dy = avg_len
                .saturating_mul(args.max_aspect_x100.max(100))
                .saturating_add(99)
                / 100;
            if dy > max_dy.max(args.min_height) {
                break;
            }
            let min_len = top_len.min(bottom_len).max(1);
            let max_len = top_len.max(bottom_len);
            if max_len.saturating_mul(100) > min_len.saturating_mul(args.max_aspect_x100.max(100)) {
                continue;
            }
            let overlap_left = top.x0.max(bottom.x0);
            let overlap_right = top.x1.min(bottom.x1);
            let overlap = overlap_right
                .saturating_add(x_slop)
                .saturating_sub(overlap_left.saturating_sub(x_slop));
            if overlap.saturating_mul(2) < min_len {
                continue;
            }
            let x0 = top.x0.min(bottom.x0);
            let x1 = top.x1.max(bottom.x1);
            let width = x1.saturating_sub(x0).saturating_add(1);
            let height = dy.saturating_add(1);
            if width < args.min_width || height < args.min_height {
                continue;
            }
            let side_min = width.min(height).max(1);
            let side_max = width.max(height);
            let aspect_x100 = side_max.saturating_mul(100) / side_min;
            if aspect_x100 > args.max_aspect_x100.max(100) {
                continue;
            }
            let area = width.saturating_mul(height);
            if area < args.min_area || area > args.max_area {
                continue;
            }
            dst.push(expand_roi(
                FrameRoi {
                    x: x0,
                    y: top.y,
                    width,
                    height,
                },
                args.horizontal_edge_pad,
                args,
            ));
            if dst.len().saturating_sub(before) >= max_rois {
                break;
            }
        }
    }
    let mut dedupe_args = args;
    dedupe_args.merge_gap = 0;
    dedupe_rois(dst, dedupe_args);
    dst.len().saturating_sub(before)
}

fn append_weak_rescue_hole_cluster_rois(
    args: Args,
    compact_high_pass_run_bands: &[CompactHighPassRunBand],
    band_count: usize,
    hole_run_length: &mut ConnectedComponents,
    dst: &mut Vec<FrameRoi>,
) -> Result<usize, Box<dyn std::error::Error>> {
    if !args.direct_hole_cluster_rois || args.weak_rescue_hole_project_x100 == 0 {
        return Ok(0);
    }
    let run_count_hint = compact_high_pass_run_count(compact_high_pass_run_bands, band_count)
        .saturating_add(args.height);
    let components = hole_run_length
        .apply_sorted_binary_runs_without_label_image_with_component_filter(
            args.width as u32,
            args.height as u32,
            InverseCompactRunBandIter::new(compact_high_pass_run_bands, band_count, args.width),
            run_count_hint,
            weak_rescue_hole_component_filter_config(args),
        )?;
    let mut clusters = Vec::<HoleCluster>::new();
    for component in components.items.iter().copied() {
        if component_touches_frame_edge(component, args) {
            continue;
        }
        let roi = component_roi_unpadded(component, args);
        if !hole_cluster_roi_bounds_reasonable(args, roi) {
            continue;
        }
        clusters.push(HoleCluster {
            roi,
            area: component.area,
            members: 1,
        });
    }
    merge_hole_clusters(args, &mut clusters);

    if std::env::var_os("EIDOS_WEAK_RESCUE_HOLE_DEBUG").is_some() {
        eprintln!(
            "direct_hole_cluster_rois={}",
            hole_clusters_csv_boxes(clusters.as_slice())
        );
    }

    let before = dst.len();
    const PROJECT_VARIANTS_X100: [u32; 7] = [130, 150, 170, 190, 220, 260, 300];
    for cluster in clusters.iter().copied() {
        if cluster.members < 2 || !hole_cluster_final_passes(args, cluster) {
            continue;
        }
        if args.weak_rescue_hole_project_multi {
            for project_x100 in PROJECT_VARIANTS_X100 {
                let Some(roi) = projected_square_roi_from_roi(
                    cluster.roi,
                    args,
                    project_x100,
                    args.weak_rescue_hole_min_area,
                    args.weak_rescue_hole_min_side,
                ) else {
                    continue;
                };
                dst.push(roi);
            }
        } else {
            let Some(roi) = projected_square_roi_from_roi(
                cluster.roi,
                args,
                args.weak_rescue_hole_project_x100,
                args.weak_rescue_hole_min_area,
                args.weak_rescue_hole_min_side,
            ) else {
                continue;
            };
            dst.push(roi);
        }
    }
    let mut dedupe_args = args;
    dedupe_args.merge_gap = 0;
    dedupe_rois(dst, dedupe_args);
    Ok(dst.len().saturating_sub(before))
}

fn merge_hole_clusters(args: Args, clusters: &mut Vec<HoleCluster>) {
    if clusters.len() < 2 {
        return;
    }
    let gap = args.weak_rescue_hole_cluster_gap;
    let mut index = 0usize;
    while index < clusters.len() {
        let mut scan = index + 1;
        while scan < clusters.len() {
            if !rois_touch_or_nearly_touch(clusters[index].roi, clusters[scan].roi, gap) {
                scan += 1;
                continue;
            }
            let merged_roi = roi_union(clusters[index].roi, clusters[scan].roi, args);
            let merged = HoleCluster {
                roi: merged_roi,
                area: clusters[index].area.saturating_add(clusters[scan].area),
                members: clusters[index]
                    .members
                    .saturating_add(clusters[scan].members),
            };
            if hole_cluster_roi_bounds_reasonable(args, merged_roi) {
                clusters[index] = merged;
                clusters.swap_remove(scan);
                scan = index + 1;
            } else {
                scan += 1;
            }
        }
        index += 1;
    }
}

fn hole_cluster_roi_bounds_reasonable(args: Args, roi: FrameRoi) -> bool {
    let area_limit = scaled_native_area_threshold(args, args.weak_rescue_hole_cluster_max_area);
    if area_limit > 0 && roi_area(roi) > area_limit {
        return false;
    }
    let min_side = roi.width.min(roi.height).max(1);
    let max_side = roi.width.max(roi.height);
    let aspect_x100 = max_side.saturating_mul(100) / min_side;
    aspect_x100 <= args.weak_rescue_hole_max_aspect_x100
}

fn hole_cluster_final_passes(args: Args, cluster: HoleCluster) -> bool {
    if cluster.area < args.weak_rescue_hole_min_area {
        return false;
    }
    if cluster.roi.width.min(cluster.roi.height) < args.weak_rescue_hole_min_side {
        return false;
    }
    hole_cluster_roi_bounds_reasonable(args, cluster.roi)
}

fn hole_clusters_csv_boxes(clusters: &[HoleCluster]) -> String {
    clusters
        .iter()
        .map(|cluster| {
            format!(
                "{}:{}:{}:{}:{}:{}",
                cluster.roi.x,
                cluster.roi.y,
                cluster.roi.width,
                cluster.roi.height,
                cluster.area,
                cluster.members
            )
        })
        .collect::<Vec<_>>()
        .join(";")
}

fn inverse_component_extrema_projected_quad(
    args: Args,
    bands: &[CompactHighPassRunBand],
    band_count: usize,
    component: eidos_mask::Component,
    project_x100: u32,
) -> Option<ArucoQuad> {
    let x0 = component.min_x as usize;
    let x1 = component.max_x.saturating_add(1).min(args.width as u32) as usize;
    let y0 = component.min_y as usize;
    let y1 = component.max_y.saturating_add(1).min(args.height as u32) as usize;
    if x0 >= x1 || y0 >= y1 {
        return None;
    }

    let mut min_sum = i32::MAX;
    let mut max_sum = i32::MIN;
    let mut min_diff = i32::MAX;
    let mut max_diff = i32::MIN;
    let mut min_sum_point = PointI { x: 0, y: 0 };
    let mut max_sum_point = PointI { x: 0, y: 0 };
    let mut min_diff_point = PointI { x: 0, y: 0 };
    let mut max_diff_point = PointI { x: 0, y: 0 };
    let mut points_seen = 0usize;

    macro_rules! update_extrema {
        ($px:expr, $py:expr) => {{
            let px = $px;
            let py = $py;
            points_seen += 1;
            let sum = px + py;
            let diff = px - py;
            if sum < min_sum {
                min_sum = sum;
                min_sum_point = PointI { x: px, y: py };
            }
            if sum > max_sum {
                max_sum = sum;
                max_sum_point = PointI { x: px, y: py };
            }
            if diff < min_diff {
                min_diff = diff;
                min_diff_point = PointI { x: px, y: py };
            }
            if diff > max_diff {
                max_diff = diff;
                max_diff_point = PointI { x: px, y: py };
            }
        }};
    }

    let band_count = band_count.min(bands.len());
    for (_, runs, row_start) in bands[..band_count].iter() {
        let band_y0 = *row_start;
        let band_y1 = band_y0 + runs.height() as usize;
        if band_y1 <= y0 || band_y0 >= y1 {
            continue;
        }
        let row_offsets = runs.row_offsets();
        let all_runs = runs.runs();
        let local_start = y0.saturating_sub(band_y0);
        let local_end = y1.min(band_y1).saturating_sub(band_y0);
        for local_y in local_start..local_end {
            let y = band_y0 + local_y;
            let y_top = y as i32;
            let y_bottom = y.saturating_add(1).min(args.height) as i32;
            let row_runs = overlapping_compact_row_runs(
                &all_runs[row_offsets[local_y]..row_offsets[local_y + 1]],
                x0,
                x1,
            );
            let mut cursor = x0;
            for run in row_runs.iter().copied() {
                let start_x = (run.start_x as usize).max(x0);
                let end_x = (run.end_x as usize).min(x1);
                if cursor < start_x {
                    let sx = cursor as i32;
                    let ex = start_x as i32;
                    update_extrema!(sx, y_top);
                    update_extrema!(ex, y_top);
                    update_extrema!(sx, y_bottom);
                    update_extrema!(ex, y_bottom);
                }
                cursor = cursor.max(end_x);
            }
            if cursor < x1 {
                let sx = cursor as i32;
                let ex = x1 as i32;
                update_extrema!(sx, y_top);
                update_extrema!(ex, y_top);
                update_extrema!(sx, y_bottom);
                update_extrema!(ex, y_bottom);
            }
        }
    }
    if points_seen < 4 {
        return None;
    }

    let center_x2 = i64::from(min_sum_point.x)
        + i64::from(max_diff_point.x)
        + i64::from(max_sum_point.x)
        + i64::from(min_diff_point.x);
    let center_y2 = i64::from(min_sum_point.y)
        + i64::from(max_diff_point.y)
        + i64::from(max_sum_point.y)
        + i64::from(min_diff_point.y);
    let quad = ArucoQuad {
        corners: [
            project_point_from_quad_center(min_sum_point, center_x2, center_y2, project_x100),
            project_point_from_quad_center(max_diff_point, center_x2, center_y2, project_x100),
            project_point_from_quad_center(max_sum_point, center_x2, center_y2, project_x100),
            project_point_from_quad_center(min_diff_point, center_x2, center_y2, project_x100),
        ],
    };
    quad_passes_size_filters(quad, args).then_some(quad)
}

#[inline(always)]
fn project_point_from_quad_center(
    point: PointI,
    center_x4: i64,
    center_y4: i64,
    project_x100: u32,
) -> PointI {
    let scale = i64::from(project_x100);
    let px4 = i64::from(point.x) * 4;
    let py4 = i64::from(point.y) * 4;
    let x4 = center_x4 + (px4 - center_x4).saturating_mul(scale) / 100;
    let y4 = center_y4 + (py4 - center_y4).saturating_mul(scale) / 100;
    PointI {
        x: ((x4 + 2) / 4).clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32,
        y: ((y4 + 2) / 4).clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32,
    }
}

#[allow(clippy::too_many_arguments)]
fn append_weak_rescue_inverse_contour_quads(
    args: Args,
    compact_high_pass_run_bands: &[CompactHighPassRunBand],
    band_count: usize,
    mask: &mut MaskFrame,
    contours: &mut ContourFinder,
    extractor: &mut ContourQuadExtractor,
    rois: &[FrameRoi],
    dst: &mut ArucoQuads,
) -> Result<usize, Box<dyn std::error::Error>> {
    if !args.weak_rescue_inverse_contour_quads {
        return Ok(0);
    }
    const PROJECT_VARIANTS_X100: [u32; 5] = [130, 150, 170, 200, 240];
    let before = dst.items.len();
    let band_count = band_count.min(compact_high_pass_run_bands.len());
    for roi in rois.iter().copied() {
        materialize_inverse_compact_run_bands_roi(
            compact_high_pass_run_bands,
            band_count,
            args.width,
            args.height,
            mask,
            roi,
        )?;
        let (roi_contours, measurements) =
            contours.apply_roi_with_measurements(ContourFinderRoiArgs { mask, roi })?;
        let (candidates, _) = extractor.apply_with_measurements(roi_contours, measurements)?;
        for candidate in &candidates.items {
            let inner = ArucoQuad {
                corners: candidate.quad.corners.map(|point| PointI {
                    x: point.x.round() as i32,
                    y: point.y.round() as i32,
                }),
            };
            if quad_touches_roi_edge(inner, roi, 2) {
                continue;
            }
            if args.weak_rescue_hole_project_multi {
                for project_x100 in PROJECT_VARIANTS_X100 {
                    let quad = project_quad_from_center(inner, project_x100);
                    if quad_passes_size_filters(quad, args) {
                        dst.items.push(quad);
                    }
                }
            } else {
                let quad = project_quad_from_center(inner, args.weak_rescue_hole_project_x100);
                if quad_passes_size_filters(quad, args) {
                    dst.items.push(quad);
                }
            }
        }
    }
    Ok(dst.items.len().saturating_sub(before))
}

fn quad_touches_roi_edge(quad: ArucoQuad, roi: FrameRoi, margin: i32) -> bool {
    let left = roi.x as i32 + margin;
    let top = roi.y as i32 + margin;
    let right = roi.x.saturating_add(roi.width) as i32 - 1 - margin;
    let bottom = roi.y.saturating_add(roi.height) as i32 - 1 - margin;
    quad.corners.iter().any(|corner| {
        corner.x <= left || corner.y <= top || corner.x >= right || corner.y >= bottom
    })
}

fn project_quad_from_center(quad: ArucoQuad, project_x100: u32) -> ArucoQuad {
    let center_x4 = quad
        .corners
        .iter()
        .fold(0i64, |sum, point| sum + i64::from(point.x));
    let center_y4 = quad
        .corners
        .iter()
        .fold(0i64, |sum, point| sum + i64::from(point.y));
    ArucoQuad {
        corners: quad
            .corners
            .map(|point| project_point_from_quad_center(point, center_x4, center_y4, project_x100)),
    }
}

fn append_weak_rescue_hole_rois(
    args: Args,
    compact_high_pass_run_bands: &[CompactHighPassRunBand],
    band_count: usize,
    hole_run_length: &mut ConnectedComponents,
    dst: &mut Vec<FrameRoi>,
) -> Result<usize, Box<dyn std::error::Error>> {
    if !args.weak_rescue_hole_rois || args.weak_rescue_hole_project_x100 == 0 {
        return Ok(0);
    }
    let run_count_hint = compact_high_pass_run_count(compact_high_pass_run_bands, band_count)
        .saturating_add(args.height);
    let components = hole_run_length
        .apply_sorted_binary_runs_without_label_image_with_component_filter(
            args.width as u32,
            args.height as u32,
            InverseCompactRunBandIter::new(compact_high_pass_run_bands, band_count, args.width),
            run_count_hint,
            weak_rescue_hole_component_filter_config(args),
        )?;
    let before = dst.len();
    for component in components.items.iter().copied() {
        if component_touches_frame_edge(component, args) {
            continue;
        }
        let Some(roi) = projected_component_square_roi_with_min(
            component,
            args,
            args.weak_rescue_hole_project_x100,
            args.weak_rescue_hole_min_area,
            args.weak_rescue_hole_min_side,
        ) else {
            continue;
        };
        dst.push(roi);
    }
    let mut dedupe_args = args;
    dedupe_args.merge_gap = 0;
    dedupe_rois(dst, dedupe_args);
    Ok(dst.len().saturating_sub(before))
}

fn component_touches_frame_edge(component: eidos_mask::Component, args: Args) -> bool {
    component.min_x == 0
        || component.min_y == 0
        || component.max_x as usize + 1 >= args.width
        || component.max_y as usize + 1 >= args.height
}

fn quad_center_inside_component(quad: ArucoQuad, component: eidos_mask::Component) -> bool {
    let (cx, cy) = detection_center(&quad);
    let pad = 4.0f32;
    cx >= component.min_x as f32 - pad
        && cx <= component.max_x as f32 + pad
        && cy >= component.min_y as f32 - pad
        && cy <= component.max_y as f32 + pad
}

fn component_has_decoded_detection(
    component: eidos_mask::Component,
    detections: &ArucoDetections,
) -> bool {
    detections
        .items
        .iter()
        .any(|detection| quad_center_inside_component(detection.quad, component))
}

fn append_weak_rescue_detection_lattice_quads(
    dst: &mut ArucoQuads,
    detections: &ArucoDetections,
    args: Args,
) -> usize {
    if !args.weak_rescue_detection_lattice_quads || detections.items.len() < 4 {
        return 0;
    }
    let max_added = args.weak_rescue_detection_lattice_max_quads;
    if max_added == 0 {
        return 0;
    }

    let mut grid_components = Vec::with_capacity(detections.items.len());
    let mut seed_quads = Vec::with_capacity(detections.items.len());
    let mut seed_ids = Vec::with_capacity(detections.items.len());
    for detection in detections.items.iter().copied() {
        if detection.hamming_distance != 0 || !quad_passes_size_filters(detection.quad, args) {
            continue;
        }
        let (cx, cy) = detection_center(&detection.quad);
        if !cx.is_finite()
            || !cy.is_finite()
            || cx < -8.0
            || cy < -8.0
            || cx > args.width as f32 + 8.0
            || cy > args.height as f32 + 8.0
        {
            continue;
        }
        grid_components.push(WeakGridComponent {
            component: component_from_quad_bbox(detection.quad),
            cx,
            cy,
        });
        seed_quads.push(detection.quad);
        seed_ids.push(detection.id);
    }
    if grid_components.len() < 4 {
        return 0;
    }

    let Some((ux, uy, vx, vy)) = estimate_component_grid_axes(&grid_components) else {
        return 0;
    };
    let Some(spacing_u) = estimate_component_axis_spacing(&grid_components, ux, uy, vx, vy, true)
    else {
        return 0;
    };
    let Some(spacing_v) = estimate_component_axis_spacing(&grid_components, ux, uy, vx, vy, false)
    else {
        return 0;
    };
    if spacing_u < args.min_width as f32 || spacing_v < args.min_height as f32 {
        return 0;
    }

    const DIRECTIONS: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    const BASIS_SCALES_X100: [u32; 3] = [86, 100, 114];
    let before = dst.items.len();
    'seed: for index in 0..grid_components.len() {
        let seed = grid_components[index];
        let seed_quad = seed_quads[index];
        let (local_ux, local_uy, local_vx, local_vy) =
            estimate_component_local_grid_axes(&grid_components, index, ux, uy, vx, vy);
        let (local_spacing_u, local_spacing_v) = estimate_component_local_axis_spacings(
            &grid_components,
            index,
            local_ux,
            local_uy,
            local_vx,
            local_vy,
            spacing_u,
            spacing_v,
        );
        let occupied_radius2 =
            (local_spacing_u.min(local_spacing_v).max(1.0) * 0.42).powi(2);
        for (du, dv) in DIRECTIONS {
            let target_x = seed.cx
                + local_ux * local_spacing_u * du as f32
                + local_vx * local_spacing_v * dv as f32;
            let target_y = seed.cy
                + local_uy * local_spacing_u * du as f32
                + local_vy * local_spacing_v * dv as f32;
            if target_x < -16.0
                || target_y < -16.0
                || target_x > args.width as f32 + 16.0
                || target_y > args.height as f32 + 16.0
                || detection_lattice_center_is_occupied(
                    target_x,
                    target_y,
                    occupied_radius2,
                    &grid_components,
                    dst,
                )
            {
                continue;
            }

            let dx = target_x - seed.cx;
            let dy = target_y - seed.cy;
            let translated = translate_quad_f32(seed_quad, dx, dy);
            if quad_passes_size_filters(translated, args)
                && !quad_center_is_occupied_by_quads(
                    target_x,
                    target_y,
                    occupied_radius2,
                    dst,
                )
            {
                dst.items.push(translated);
                if dst.items.len().saturating_sub(before) >= max_added {
                    break 'seed;
                }
            }

            let (half_u, half_v) =
                detection_lattice_half_extents(seed_quad, seed.cx, seed.cy, local_ux, local_uy, local_vx, local_vy);
            for scale_x100 in BASIS_SCALES_X100 {
                let quad = detection_lattice_basis_quad(
                    args,
                    target_x,
                    target_y,
                    local_ux,
                    local_uy,
                    local_vx,
                    local_vy,
                    half_u * scale_x100 as f32 / 100.0,
                    half_v * scale_x100 as f32 / 100.0,
                );
                if quad_passes_size_filters(quad, args) {
                    dst.items.push(quad);
                    if dst.items.len().saturating_sub(before) >= max_added {
                        break 'seed;
                    }
                }
            }
        }
    }
    append_detection_id_grid_lattice_quads(
        dst,
        &grid_components,
        &seed_quads,
        &seed_ids,
        args,
        before,
        max_added,
    );
    dst.items.len().saturating_sub(before)
}

fn append_detection_id_grid_lattice_quads(
    dst: &mut ArucoQuads,
    seeds: &[WeakGridComponent],
    seed_quads: &[ArucoQuad],
    seed_ids: &[u32],
    args: Args,
    global_before: usize,
    max_added: usize,
) {
    let marker_count = dictionary(args.dictionary).marker_count;
    if marker_count == 0 || marker_count > 128 || seeds.len() < 6 || seed_quads.len() != seeds.len()
    {
        return;
    }
    let Some(model) = fit_best_row_major_id_grid_model(seeds, seed_ids, marker_count) else {
        return;
    };
    if model.rmse > 28.0 {
        return;
    }

    const SCALES_X100: [u32; 3] = [92, 100, 108];
    let mut id_present = vec![false; marker_count];
    for id in seed_ids.iter().copied() {
        if let Some(slot) = id_present.get_mut(id as usize) {
            *slot = true;
        }
    }

    for id in 0..marker_count {
        if id_present[id] {
            continue;
        }
        let col = (id % model.columns) as f32;
        let row = (id / model.columns) as f32;
        let target_x = model.ax.mul_add(col, model.bx.mul_add(row, model.cx));
        let target_y = model.ay.mul_add(col, model.by.mul_add(row, model.cy));
        if target_x < -16.0
            || target_y < -16.0
            || target_x > args.width as f32 + 16.0
            || target_y > args.height as f32 + 16.0
        {
            continue;
        }
        let Some((nearest_index, nearest_dist2)) = nearest_lattice_seed(seeds, target_x, target_y)
        else {
            continue;
        };
        if nearest_dist2.sqrt() > model.spacing * 2.75 {
            continue;
        }
        let occupied_radius2 = (model.spacing * 0.42).powi(2);
        if detection_lattice_center_is_occupied(target_x, target_y, occupied_radius2, seeds, dst) {
            continue;
        }
        let seed = seeds[nearest_index];
        let seed_quad = seed_quads[nearest_index];
        for scale_x100 in SCALES_X100 {
            let quad = translate_and_scale_quad_f32(
                seed_quad,
                seed.cx,
                seed.cy,
                target_x,
                target_y,
                scale_x100 as f32 / 100.0,
            );
            if quad_passes_size_filters(quad, args) {
                dst.items.push(quad);
                if dst.items.len().saturating_sub(global_before) >= max_added {
                    return;
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
struct IdGridModel {
    columns: usize,
    ax: f32,
    bx: f32,
    cx: f32,
    ay: f32,
    by: f32,
    cy: f32,
    spacing: f32,
    rmse: f32,
}

fn fit_best_row_major_id_grid_model(
    seeds: &[WeakGridComponent],
    seed_ids: &[u32],
    marker_count: usize,
) -> Option<IdGridModel> {
    let max_columns = marker_count.min(10).max(2);
    let mut best = None::<IdGridModel>;
    for columns in 2..=max_columns {
        let rows = marker_count.div_ceil(columns);
        if rows < 2 {
            continue;
        }
        let Some((ax, bx, cx, ay, by, cy)) =
            fit_affine_id_grid(seeds, seed_ids, columns, marker_count)
        else {
            continue;
        };
        let mut err = 0.0f32;
        let mut samples = 0usize;
        for (seed, id) in seeds.iter().copied().zip(seed_ids.iter().copied()) {
            let id = id as usize;
            if id >= marker_count {
                continue;
            }
            let col = (id % columns) as f32;
            let row = (id / columns) as f32;
            let px = ax.mul_add(col, bx.mul_add(row, cx));
            let py = ay.mul_add(col, by.mul_add(row, cy));
            let dx = px - seed.cx;
            let dy = py - seed.cy;
            err += dx.mul_add(dx, dy * dy);
            samples += 1;
        }
        if samples < 6 {
            continue;
        }
        let rmse = (err / samples as f32).sqrt();
        let spacing = ((ax * ax + ay * ay).sqrt() + (bx * bx + by * by).sqrt()) * 0.5;
        if spacing < 8.0 {
            continue;
        }
        let model = IdGridModel {
            columns,
            ax,
            bx,
            cx,
            ay,
            by,
            cy,
            spacing,
            rmse,
        };
        if best.is_none_or(|best| model.rmse < best.rmse) {
            best = Some(model);
        }
    }
    best
}

fn fit_affine_id_grid(
    seeds: &[WeakGridComponent],
    seed_ids: &[u32],
    columns: usize,
    marker_count: usize,
) -> Option<(f32, f32, f32, f32, f32, f32)> {
    let mut scc = 0.0f32;
    let mut scr = 0.0f32;
    let mut sc = 0.0f32;
    let mut srr = 0.0f32;
    let mut sr = 0.0f32;
    let mut n = 0.0f32;
    let mut sxc = 0.0f32;
    let mut sxr = 0.0f32;
    let mut sx = 0.0f32;
    let mut syc = 0.0f32;
    let mut syr = 0.0f32;
    let mut sy = 0.0f32;

    for (seed, id) in seeds.iter().copied().zip(seed_ids.iter().copied()) {
        let id = id as usize;
        if id >= marker_count {
            continue;
        }
        let col = (id % columns) as f32;
        let row = (id / columns) as f32;
        scc += col * col;
        scr += col * row;
        sc += col;
        srr += row * row;
        sr += row;
        n += 1.0;
        sxc += seed.cx * col;
        sxr += seed.cx * row;
        sx += seed.cx;
        syc += seed.cy * col;
        syr += seed.cy * row;
        sy += seed.cy;
    }
    if n < 6.0 {
        return None;
    }
    let matrix = [[scc, scr, sc], [scr, srr, sr], [sc, sr, n]];
    let x = solve_3x3(matrix, [sxc, sxr, sx])?;
    let y = solve_3x3(matrix, [syc, syr, sy])?;
    Some((x[0], x[1], x[2], y[0], y[1], y[2]))
}

fn solve_3x3(m: [[f32; 3]; 3], b: [f32; 3]) -> Option<[f32; 3]> {
    let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
    if det.abs() <= 1.0e-4 {
        return None;
    }
    let det_x = b[0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (b[1] * m[2][2] - m[1][2] * b[2])
        + m[0][2] * (b[1] * m[2][1] - m[1][1] * b[2]);
    let det_y = m[0][0] * (b[1] * m[2][2] - m[1][2] * b[2])
        - b[0] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * b[2] - b[1] * m[2][0]);
    let det_z = m[0][0] * (m[1][1] * b[2] - b[1] * m[2][1])
        - m[0][1] * (m[1][0] * b[2] - b[1] * m[2][0])
        + b[0] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
    Some([det_x / det, det_y / det, det_z / det])
}

fn nearest_lattice_seed(seeds: &[WeakGridComponent], x: f32, y: f32) -> Option<(usize, f32)> {
    seeds
        .iter()
        .copied()
        .enumerate()
        .map(|(index, seed)| {
            let dx = seed.cx - x;
            let dy = seed.cy - y;
            (index, dx.mul_add(dx, dy * dy))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

fn translate_and_scale_quad_f32(
    quad: ArucoQuad,
    seed_cx: f32,
    seed_cy: f32,
    target_cx: f32,
    target_cy: f32,
    scale: f32,
) -> ArucoQuad {
    ArucoQuad {
        corners: quad.corners.map(|point| PointI {
            x: (target_cx + (point.x as f32 - seed_cx) * scale).round() as i32,
            y: (target_cy + (point.y as f32 - seed_cy) * scale).round() as i32,
        }),
    }
}

fn component_from_quad_bbox(quad: ArucoQuad) -> eidos_mask::Component {
    let mut min_x = i32::MAX;
    let mut min_y = i32::MAX;
    let mut max_x = i32::MIN;
    let mut max_y = i32::MIN;
    for point in quad.corners {
        min_x = min_x.min(point.x);
        min_y = min_y.min(point.y);
        max_x = max_x.max(point.x);
        max_y = max_y.max(point.y);
    }
    let min_x = min_x.max(0) as u32;
    let min_y = min_y.max(0) as u32;
    let max_x = max_x.max(min_x as i32) as u32;
    let max_y = max_y.max(min_y as i32) as u32;
    eidos_mask::Component {
        label: 0,
        area: 0,
        min_x,
        min_y,
        max_x,
        max_y,
    }
}

fn detection_lattice_center_is_occupied(
    x: f32,
    y: f32,
    max_dist2: f32,
    detections: &[WeakGridComponent],
    quads: &ArucoQuads,
) -> bool {
    detections.iter().any(|detection| {
        let dx = detection.cx - x;
        let dy = detection.cy - y;
        dx.mul_add(dx, dy * dy) <= max_dist2
    }) || quad_center_is_occupied_by_quads(x, y, max_dist2, quads)
}

fn quad_center_is_occupied_by_quads(x: f32, y: f32, max_dist2: f32, quads: &ArucoQuads) -> bool {
    quads.items.iter().any(|quad| {
        let (cx, cy) = detection_center(quad);
        let dx = cx - x;
        let dy = cy - y;
        dx.mul_add(dx, dy * dy) <= max_dist2
    })
}

fn translate_quad_f32(quad: ArucoQuad, dx: f32, dy: f32) -> ArucoQuad {
    ArucoQuad {
        corners: quad.corners.map(|point| PointI {
            x: (point.x as f32 + dx).round() as i32,
            y: (point.y as f32 + dy).round() as i32,
        }),
    }
}

fn detection_lattice_half_extents(
    quad: ArucoQuad,
    cx: f32,
    cy: f32,
    ux: f32,
    uy: f32,
    vx: f32,
    vy: f32,
) -> (f32, f32) {
    let mut max_u = 1.0f32;
    let mut max_v = 1.0f32;
    for point in quad.corners {
        let dx = point.x as f32 - cx;
        let dy = point.y as f32 - cy;
        max_u = max_u.max((dx * ux + dy * uy).abs());
        max_v = max_v.max((dx * vx + dy * vy).abs());
    }
    (max_u, max_v)
}

#[allow(clippy::too_many_arguments)]
fn detection_lattice_basis_quad(
    args: Args,
    cx: f32,
    cy: f32,
    ux: f32,
    uy: f32,
    vx: f32,
    vy: f32,
    half_u: f32,
    half_v: f32,
) -> ArucoQuad {
    let half_u = half_u.clamp(args.min_width as f32 * 0.5, args.width as f32);
    let half_v = half_v.clamp(args.min_height as f32 * 0.5, args.height as f32);
    ArucoQuad {
        corners: [
            point_from_basis(cx, cy, ux, uy, vx, vy, -half_u, -half_v),
            point_from_basis(cx, cy, ux, uy, vx, vy, half_u, -half_v),
            point_from_basis(cx, cy, ux, uy, vx, vy, half_u, half_v),
            point_from_basis(cx, cy, ux, uy, vx, vy, -half_u, half_v),
        ],
    }
}

fn should_run_boundary_postdecode_rescue(
    args: Args,
    detection_count: usize,
    roi_count: usize,
) -> bool {
    if !args.run_boundary_postdecode_rescue_rois {
        return false;
    }
    if detection_count < 2 {
        return true;
    }
    detection_count == 2
        && args.run_boundary_postdecode_rescue_min_rois_after_two_detections > 0
        && roi_count >= args.run_boundary_postdecode_rescue_min_rois_after_two_detections
}

fn roi_has_decoded_detection(roi: FrameRoi, detections: &ArucoDetections) -> bool {
    detections.items.iter().any(|detection| {
        let (cx, cy) = detection_center(&detection.quad);
        cx >= roi.x as f32
            && cy >= roi.y as f32
            && cx <= roi.x.saturating_add(roi.width) as f32
            && cy <= roi.y.saturating_add(roi.height) as f32
    })
}

fn merge_rois(rois: &mut Vec<FrameRoi>, args: Args) {
    if args.merge_gap == 0 || rois.len() < 2 {
        return;
    }
    let mut index = 0usize;
    while index < rois.len() {
        let mut scan = index + 1;
        while scan < rois.len() {
            if rois_touch_or_nearly_touch(rois[index], rois[scan], args.merge_gap) {
                if let Some(merged) = roi_union_if_not_bloated(rois[index], rois[scan], args) {
                    rois[index] = merged;
                    rois.swap_remove(scan);
                    scan = index + 1;
                } else {
                    scan += 1;
                }
            } else {
                scan += 1;
            }
        }
        index += 1;
    }
}

fn dedupe_rois(rois: &mut Vec<FrameRoi>, args: Args) {
    if rois.len() < 2 {
        return;
    }
    rois.sort_unstable_by_key(|roi| {
        (
            roi.x,
            roi.y,
            roi.width.saturating_mul(roi.height),
            roi.width,
            roi.height,
        )
    });
    let mut index = 0usize;
    while index < rois.len() {
        let mut scan = index + 1;
        while scan < rois.len() {
            let index_right = rois[index]
                .x
                .saturating_add(rois[index].width)
                .saturating_add(args.merge_gap);
            if rois[scan].x > index_right {
                break;
            }
            if roi_contains_with_slop(rois[index], rois[scan], args.merge_gap)
                || roi_contains_with_slop(rois[scan], rois[index], args.merge_gap)
            {
                rois[index] = roi_union(rois[index], rois[scan], args);
                rois.remove(scan);
                scan = index + 1;
            } else {
                scan += 1;
            }
        }
        index += 1;
    }
}

#[derive(Clone, Copy)]
struct FragmentCluster {
    roi: FrameRoi,
    fragments: u32,
    area: u32,
}

fn append_fragment_cluster_rois(
    rois: &mut Vec<FrameRoi>,
    components: &[eidos_mask::Component],
    args: Args,
) {
    if args.fragment_roi_gap == 0 && args.fragment_roi_project_x100 == 0 {
        return;
    }
    let mut clusters = Vec::new();
    for component in components.iter().copied() {
        if !component_is_fragment_roi_seed(component, args) {
            continue;
        }
        if let Some(roi) = projected_fragment_roi(component, args) {
            rois.push(roi);
        }
        clusters.push(FragmentCluster {
            roi: component_roi_unpadded(component, args),
            fragments: 1,
            area: component.area,
        });
    }
    if args.fragment_roi_gap == 0 {
        return;
    }
    if clusters.len() < args.fragment_roi_min_fragments as usize {
        return;
    }
    merge_fragment_clusters(&mut clusters, args);
    for cluster in clusters {
        if fragment_cluster_passes(cluster, args) {
            rois.push(cluster.roi);
        }
    }
}

fn append_bright_component_rois(
    rois: &mut Vec<FrameRoi>,
    components: &[eidos_mask::Component],
    args: Args,
) {
    let normal_roi_count = rois.len();
    for component in components.iter().copied() {
        if !bright_component_passes(component, args) {
            continue;
        }
        let roi = expand_roi(
            component_roi_unpadded(component, args),
            args.bright_roi_pad,
            args,
        );
        let overlapping_normal_rois = rois[..normal_roi_count]
            .iter()
            .filter(|existing| rois_touch_or_nearly_touch(roi, **existing, args.merge_gap))
            .take(2)
            .count();
        if overlapping_normal_rois >= 2 {
            continue;
        }
        if args.bright_roi_max_overlap_area_ratio_x100 > 0 {
            let bright_area = roi_area(roi) as u32;
            let overlaps_existing_too_broad = rois[..normal_roi_count].iter().any(|existing| {
                if !rois_touch_or_nearly_touch(roi, *existing, args.merge_gap) {
                    return false;
                }
                let existing_area = roi_area(*existing).max(1) as u32;
                bright_area.saturating_mul(100)
                    > existing_area.saturating_mul(args.bright_roi_max_overlap_area_ratio_x100)
            });
            if overlaps_existing_too_broad {
                continue;
            }
        }
        if !rois
            .iter()
            .any(|existing| roi_contains_with_slop(*existing, roi, args.merge_gap))
        {
            rois.push(roi);
        }
    }
}

fn bright_component_passes(component: eidos_mask::Component, args: Args) -> bool {
    let width = component.width();
    let height = component.height();
    if width.min(height) < args.bright_roi_min_side {
        return false;
    }
    if component.area < args.bright_roi_min_area || component.area > args.bright_roi_max_area {
        return false;
    }
    let extent = component_extent_percent(component);
    if extent < args.bright_roi_min_extent_percent || extent > args.bright_roi_max_extent_percent {
        return false;
    }
    let min_side = width.min(height).max(1);
    let max_side = width.max(height);
    let aspect_x100 = max_side.saturating_mul(100) / min_side;
    aspect_x100 <= args.bright_roi_max_aspect_x100
}

fn bright_roi_deferred_should_trigger(
    args: Args,
    detection_count: usize,
    prefiltered_count: usize,
) -> bool {
    args.bright_roi_trigger_max_detections
        .is_some_and(|max_detections| detection_count <= max_detections)
        || args
            .bright_roi_trigger_min_prefiltered
            .is_some_and(|min_prefiltered| prefiltered_count >= min_prefiltered)
}

fn projected_fragment_roi(component: eidos_mask::Component, args: Args) -> Option<FrameRoi> {
    projected_component_square_roi(
        component,
        args,
        args.fragment_roi_project_x100,
        args.fragment_roi_project_min_area,
        args.fragment_roi_project_min_side,
    )
}

fn append_fragment_projected_quads(
    dst: &mut ArucoQuads,
    components: &[eidos_mask::Component],
    args: Args,
) {
    if args.fragment_quad_project_x100 == 0 {
        return;
    }
    for component in components.iter().copied() {
        if !component_is_fragment_roi_seed(component, args) {
            continue;
        }
        let Some(roi) = projected_component_square_roi(
            component,
            args,
            args.fragment_quad_project_x100,
            args.fragment_quad_project_min_area,
            args.fragment_quad_project_min_side,
        ) else {
            continue;
        };
        dst.items.push(roi_quad(roi));
    }
}

fn projected_component_square_roi(
    component: eidos_mask::Component,
    args: Args,
    project_x100: u32,
    min_area: u32,
    min_side: u32,
) -> Option<FrameRoi> {
    if project_x100 == 0 {
        return None;
    }
    if component.area < min_area {
        return None;
    }
    let width = component.width();
    let height = component.height();
    if width.min(height) < min_side {
        return None;
    }
    let side = width
        .max(height)
        .saturating_mul(project_x100)
        .saturating_add(99)
        / 100;
    if side < args.fragment_roi_cluster_min_side {
        return None;
    }
    let cx2 = component.min_x.saturating_add(component.max_x);
    let cy2 = component.min_y.saturating_add(component.max_y);
    let half = side / 2;
    let x0 = (cx2 / 2).saturating_sub(half);
    let y0 = (cy2 / 2).saturating_sub(half);
    let x1 = x0
        .saturating_add(side.saturating_sub(1))
        .min(args.width.saturating_sub(1) as u32);
    let y1 = y0
        .saturating_add(side.saturating_sub(1))
        .min(args.height.saturating_sub(1) as u32);
    Some(FrameRoi {
        x: x0,
        y: y0,
        width: x1.saturating_sub(x0).saturating_add(1),
        height: y1.saturating_sub(y0).saturating_add(1),
    })
}

fn projected_component_square_roi_with_min(
    component: eidos_mask::Component,
    args: Args,
    project_x100: u32,
    min_area: u32,
    min_side: u32,
) -> Option<FrameRoi> {
    if project_x100 == 0 || component.area < min_area {
        return None;
    }
    let width = component.width();
    let height = component.height();
    if width.min(height) < min_side {
        return None;
    }
    let side = width
        .max(height)
        .saturating_mul(project_x100)
        .saturating_add(99)
        / 100;
    if side < min_side {
        return None;
    }
    let cx2 = component.min_x.saturating_add(component.max_x);
    let cy2 = component.min_y.saturating_add(component.max_y);
    let half = side / 2;
    let x0 = (cx2 / 2).saturating_sub(half);
    let y0 = (cy2 / 2).saturating_sub(half);
    let x1 = x0
        .saturating_add(side.saturating_sub(1))
        .min(args.width.saturating_sub(1) as u32);
    let y1 = y0
        .saturating_add(side.saturating_sub(1))
        .min(args.height.saturating_sub(1) as u32);
    Some(FrameRoi {
        x: x0,
        y: y0,
        width: x1.saturating_sub(x0).saturating_add(1),
        height: y1.saturating_sub(y0).saturating_add(1),
    })
}

fn projected_square_roi_from_roi(
    roi: FrameRoi,
    args: Args,
    project_x100: u32,
    min_area: u32,
    min_side: u32,
) -> Option<FrameRoi> {
    if project_x100 == 0 || roi_area(roi) < min_area as usize {
        return None;
    }
    let width = roi.width;
    let height = roi.height;
    if width.min(height) < min_side {
        return None;
    }
    let side = width
        .max(height)
        .saturating_mul(project_x100)
        .saturating_add(99)
        / 100;
    if side < min_side {
        return None;
    }
    let cx2 = roi
        .x
        .saturating_mul(2)
        .saturating_add(width.saturating_sub(1));
    let cy2 = roi
        .y
        .saturating_mul(2)
        .saturating_add(height.saturating_sub(1));
    let half = side / 2;
    let x0 = (cx2 / 2).saturating_sub(half);
    let y0 = (cy2 / 2).saturating_sub(half);
    let x1 = x0
        .saturating_add(side.saturating_sub(1))
        .min(args.width.saturating_sub(1) as u32);
    let y1 = y0
        .saturating_add(side.saturating_sub(1))
        .min(args.height.saturating_sub(1) as u32);
    Some(FrameRoi {
        x: x0,
        y: y0,
        width: x1.saturating_sub(x0).saturating_add(1),
        height: y1.saturating_sub(y0).saturating_add(1),
    })
}

fn roi_quad(roi: FrameRoi) -> ArucoQuad {
    let x0 = roi.x as i32;
    let y0 = roi.y as i32;
    let x1 = roi.x.saturating_add(roi.width.saturating_sub(1)) as i32;
    let y1 = roi.y.saturating_add(roi.height.saturating_sub(1)) as i32;
    ArucoQuad {
        corners: [
            PointI { x: x0, y: y0 },
            PointI { x: x1, y: y0 },
            PointI { x: x1, y: y1 },
            PointI { x: x0, y: y1 },
        ],
    }
}

fn component_is_fragment_roi_seed(component: eidos_mask::Component, args: Args) -> bool {
    let width = component.width();
    let height = component.height();
    if width.min(height) < args.fragment_roi_min_side {
        return false;
    }
    if component.area < args.fragment_roi_min_area {
        return false;
    }
    let extent = component_extent_percent(component);
    if extent < args.fragment_roi_min_extent_percent
        || extent
            > args
                .fragment_roi_max_extent_percent
                .min(args.min_extent_percent)
    {
        return false;
    }
    let min_side = width.min(height).max(1);
    let max_side = width.max(height);
    let aspect_x100 = max_side.saturating_mul(100) / min_side;
    aspect_x100 <= args.fragment_roi_cluster_max_aspect_x100
}

fn merge_fragment_clusters(clusters: &mut Vec<FragmentCluster>, args: Args) {
    let mut index = 0usize;
    while index < clusters.len() {
        let mut scan = index + 1;
        while scan < clusters.len() {
            if rois_touch_or_nearly_touch(
                clusters[index].roi,
                clusters[scan].roi,
                args.fragment_roi_gap,
            ) {
                clusters[index] = FragmentCluster {
                    roi: roi_union(clusters[index].roi, clusters[scan].roi, args),
                    fragments: clusters[index]
                        .fragments
                        .saturating_add(clusters[scan].fragments),
                    area: clusters[index].area.saturating_add(clusters[scan].area),
                };
                clusters.swap_remove(scan);
                scan = index + 1;
            } else {
                scan += 1;
            }
        }
        index += 1;
    }
}

fn fragment_cluster_passes(cluster: FragmentCluster, args: Args) -> bool {
    if cluster.fragments < args.fragment_roi_min_fragments {
        return false;
    }
    if cluster.area < args.fragment_roi_cluster_min_area {
        return false;
    }
    if cluster.roi.width.min(cluster.roi.height) < args.fragment_roi_cluster_min_side {
        return false;
    }
    let min_side = cluster.roi.width.min(cluster.roi.height).max(1);
    let max_side = cluster.roi.width.max(cluster.roi.height);
    let aspect_x100 = max_side.saturating_mul(100) / min_side;
    aspect_x100 <= args.fragment_roi_cluster_max_aspect_x100
}

fn component_roi_unpadded(component: eidos_mask::Component, args: Args) -> FrameRoi {
    FrameRoi {
        x: component.min_x.min(args.width.saturating_sub(1) as u32),
        y: component.min_y.min(args.height.saturating_sub(1) as u32),
        width: component
            .max_x
            .min(args.width.saturating_sub(1) as u32)
            .saturating_sub(component.min_x.min(args.width.saturating_sub(1) as u32))
            .saturating_add(1),
        height: component
            .max_y
            .min(args.height.saturating_sub(1) as u32)
            .saturating_sub(component.min_y.min(args.height.saturating_sub(1) as u32))
            .saturating_add(1),
    }
}

fn expand_final_rois(rois: &mut [FrameRoi], args: Args) {
    let max_pad = args.final_roi_pad_max.max(args.final_roi_pad);
    if max_pad == 0 {
        return;
    }
    for roi in rois {
        let dynamic = roi.width.min(roi.height) / args.final_roi_pad_divisor;
        let pad = dynamic.clamp(args.final_roi_pad, max_pad);
        *roi = expand_roi(*roi, pad, args);
    }
}

fn expand_roi(roi: FrameRoi, pad: u32, args: Args) -> FrameRoi {
    let x0 = roi.x.saturating_sub(pad);
    let y0 = roi.y.saturating_sub(pad);
    let x1 = roi
        .x
        .saturating_add(roi.width.saturating_sub(1))
        .saturating_add(pad)
        .min(args.width.saturating_sub(1) as u32);
    let y1 = roi
        .y
        .saturating_add(roi.height.saturating_sub(1))
        .saturating_add(pad)
        .min(args.height.saturating_sub(1) as u32);
    FrameRoi {
        x: x0,
        y: y0,
        width: x1.saturating_sub(x0).saturating_add(1),
        height: y1.saturating_sub(y0).saturating_add(1),
    }
}

fn roi_contains_with_slop(outer: FrameRoi, inner: FrameRoi, slop: u32) -> bool {
    let outer_x1 = outer.x.saturating_add(outer.width.saturating_sub(1));
    let outer_y1 = outer.y.saturating_add(outer.height.saturating_sub(1));
    let inner_x1 = inner.x.saturating_add(inner.width.saturating_sub(1));
    let inner_y1 = inner.y.saturating_add(inner.height.saturating_sub(1));
    outer.x <= inner.x.saturating_add(slop)
        && outer.y <= inner.y.saturating_add(slop)
        && inner_x1 <= outer_x1.saturating_add(slop)
        && inner_y1 <= outer_y1.saturating_add(slop)
}

fn rois_touch_or_nearly_touch(a: FrameRoi, b: FrameRoi, gap: u32) -> bool {
    let ax1 = a.x.saturating_add(a.width.saturating_sub(1));
    let ay1 = a.y.saturating_add(a.height.saturating_sub(1));
    let bx1 = b.x.saturating_add(b.width.saturating_sub(1));
    let by1 = b.y.saturating_add(b.height.saturating_sub(1));
    a.x <= bx1.saturating_add(gap)
        && b.x <= ax1.saturating_add(gap)
        && a.y <= by1.saturating_add(gap)
        && b.y <= ay1.saturating_add(gap)
}

fn roi_union(a: FrameRoi, b: FrameRoi, args: Args) -> FrameRoi {
    let x0 = a.x.min(b.x);
    let y0 = a.y.min(b.y);
    let x1 =
        a.x.saturating_add(a.width.saturating_sub(1))
            .max(b.x.saturating_add(b.width.saturating_sub(1)))
            .min(args.width.saturating_sub(1) as u32);
    let y1 =
        a.y.saturating_add(a.height.saturating_sub(1))
            .max(b.y.saturating_add(b.height.saturating_sub(1)))
            .min(args.height.saturating_sub(1) as u32);
    FrameRoi {
        x: x0,
        y: y0,
        width: x1.saturating_sub(x0).saturating_add(1),
        height: y1.saturating_sub(y0).saturating_add(1),
    }
}

fn roi_union_if_not_bloated(a: FrameRoi, b: FrameRoi, args: Args) -> Option<FrameRoi> {
    let merged = roi_union(a, b, args);
    if args.roi_merge_max_bloat_x100 == 0 {
        return Some(merged);
    }
    let source_area = roi_area(a).saturating_add(roi_area(b)).max(1);
    let merged_area = roi_area(merged);
    if merged_area.saturating_mul(100)
        <= source_area.saturating_mul(args.roi_merge_max_bloat_x100 as usize)
    {
        Some(merged)
    } else {
        None
    }
}

impl StageStats {
    fn push(&mut self, duration: Duration) {
        self.values.push(duration.as_nanos());
    }

    fn row(&self, name: &str) -> String {
        let summary = DurationSummary::from_ns(&self.values);
        format!(
            "| {name} | {} | {} | {} | {} |\n",
            format_ns(summary.avg),
            format_ns(summary.p50),
            format_ns(summary.p95),
            format_ns(summary.max)
        )
    }
}

impl CountStats {
    fn push(&mut self, value: usize) {
        self.values.push(value);
    }

    fn row(&self, name: &str) -> String {
        if self.values.is_empty() {
            return format!("| {name} | 0 | 0.00 | 0 |\n");
        }
        let min = self.values.iter().copied().min().unwrap_or(0);
        let max = self.values.iter().copied().max().unwrap_or(0);
        let avg = self.values.iter().sum::<usize>() as f64 / self.values.len() as f64;
        format!("| {name} | {min} | {avg:.2} | {max} |\n")
    }
}

#[derive(Default)]
struct DurationSummary {
    avg: u128,
    p50: u128,
    p95: u128,
    p99: u128,
    max: u128,
}

impl DurationSummary {
    fn from_ns(values: &[u128]) -> Self {
        if values.is_empty() {
            return Self::default();
        }
        let mut sorted = values.to_vec();
        sorted.sort_unstable();
        let total = sorted.iter().sum::<u128>();
        Self {
            avg: total / sorted.len() as u128,
            p50: percentile(&sorted, 50),
            p95: percentile(&sorted, 95),
            p99: percentile(&sorted, 99),
            max: *sorted.last().unwrap_or(&0),
        }
    }
}

fn percentile(sorted: &[u128], pct: usize) -> u128 {
    if sorted.is_empty() {
        return 0;
    }
    let index = ((sorted.len() - 1) * pct).div_ceil(100);
    sorted[index.min(sorted.len() - 1)]
}

fn format_ns(ns: u128) -> String {
    if ns >= 1_000_000 {
        format!("{:.2} ms", ns as f64 / 1_000_000.0)
    } else if ns >= 1_000 {
        format!("{:.2} us", ns as f64 / 1_000.0)
    } else {
        format!("{ns} ns")
    }
}

fn format_us(us: u128) -> String {
    format_ns(us.saturating_mul(1_000))
}

fn duration_from_micros(us: u128) -> Duration {
    Duration::from_micros(us.min(u64::MAX as u128) as u64)
}

fn stage_slack_us(target_us: u128, measured_us: u128) -> i128 {
    target_us as i128 - measured_us as i128
}

fn format_signed_us(us: i128) -> String {
    if us < 0 {
        format!("-{}", format_us(us.unsigned_abs()))
    } else {
        format_us(us as u128)
    }
}

fn format_percent_x100(value: usize) -> String {
    format!("{}.{:02}%", value / 100, value % 100)
}

fn format_decimal_x100(value: usize) -> String {
    format!("{}.{:02}", value / 100, value % 100)
}

fn format_correlation(value: Option<f64>) -> String {
    match value {
        Some(value) if value.is_finite() => format!("{value:.4}"),
        _ => "n/a".to_string(),
    }
}

fn luma_frame(width: usize, height: usize) -> Result<LumaFrame, Box<dyn std::error::Error>> {
    let resolution = Resolution::new(width as u32, height as u32).ok_or("invalid resolution")?;
    let format = MediaFormat::new(FourCc::R8, resolution, ColorSpace::Unknown);
    Ok(LumaFrame::from_frame_unchecked(
        FrameLease::allocate_host_owned(format, 0)?,
    ))
}

fn mask_frame(width: usize, height: usize) -> Result<MaskFrame, Box<dyn std::error::Error>> {
    let resolution = Resolution::new(width as u32, height as u32).ok_or("invalid resolution")?;
    let format = MediaFormat::new(FourCc::R8, resolution, ColorSpace::Unknown);
    Ok(MaskFrame::from_frame_unchecked(
        FrameLease::allocate_host_owned(format, 0)?,
    ))
}

fn copy_gray_to_frame(raw: &[u8], frame: &mut LumaFrame) -> Result<(), Box<dyn std::error::Error>> {
    let descriptor = frame.as_frame().descriptor();
    let width = descriptor.width as usize;
    let mut rows = frame.as_frame_mut().visible_rows_mut(0)?;
    rows.for_each_row_mut(|y, mut row| {
        row.data()[..width].copy_from_slice(&raw[y * width..y * width + width]);
    });
    Ok(())
}

fn copy_frame_to_gray(frame: &LumaFrame, raw: &mut [u8]) -> Result<(), Box<dyn std::error::Error>> {
    let descriptor = frame.as_frame().descriptor();
    let width = descriptor.width as usize;
    let rows = frame.as_frame().visible_rows(0)?;
    for y in 0..rows.len() {
        let row = rows.row(y).ok_or("luma row missing")?;
        raw[y * width..y * width + width].copy_from_slice(&row.data()[..width]);
    }
    Ok(())
}

fn apply_luma_preprocess(
    args: Args,
    frame: &mut LumaFrame,
    raw: &mut [u8],
    equalize: &mut EqualizeHistogram,
) -> Result<(), Box<dyn std::error::Error>> {
    match args.luma_preprocess {
        LumaPreprocess::None => {}
        LumaPreprocess::Equalize => {
            equalize.apply(LumaInPlaceArgs { frame })?;
            copy_frame_to_gray(frame, raw)?;
        }
    }
    Ok(())
}

fn write_mask_visible_rows(
    writer: &mut BufWriter<File>,
    mask: &MaskFrame,
    width: usize,
) -> Result<(), Box<dyn std::error::Error>> {
    let rows = mask.as_frame().visible_rows(0)?;
    for y in 0..rows.len() {
        let row = rows.row(y).ok_or("mask row missing")?;
        writer.write_all(&row.data()[..width])?;
    }
    Ok(())
}

fn write_mask_byte_bands(
    writer: &mut BufWriter<File>,
    width: usize,
    bands: &[Vec<u8>],
) -> Result<(), Box<dyn std::error::Error>> {
    for band in bands {
        let len = band.len() / width * width;
        writer.write_all(&band[..len])?;
    }
    Ok(())
}

fn threshold_dark_to_mask(
    raw: &[u8],
    width: usize,
    height: usize,
    threshold: u8,
    dst: &mut MaskFrame,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut rows = dst.as_frame_mut().visible_rows_mut(0)?;
    if rows.row_bytes() < width || rows.len() != height {
        return Err("fixed-dark mask dimensions do not match input".into());
    }
    rows.for_each_row_mut(|y, mut row| {
        let src = &raw[y * width..y * width + width];
        let dst = &mut row.data()[..width];
        for (src, dst) in src.iter().copied().zip(dst.iter_mut()) {
            *dst = if src < threshold { 255 } else { 0 };
        }
    });
    Ok(())
}

fn emit_fixed_dark_runs(
    raw: &[u8],
    width: usize,
    height: usize,
    threshold: u8,
    dst: &mut RunImage,
    scratch: &mut Vec<BinaryRun>,
) -> Result<(), Box<dyn std::error::Error>> {
    scratch.clear();
    scratch.reserve(width.saturating_mul(height).saturating_div(32));
    for y in 0..height {
        let row = &raw[y * width..y * width + width];
        let mut x = 0usize;
        while x < width {
            while x < width && row[x] >= threshold {
                x += 1;
            }
            if x == width {
                break;
            }
            let start_x = x;
            while x < width && row[x] < threshold {
                x += 1;
            }
            scratch.push(BinaryRun {
                y: y as u32,
                start_x: start_x as u32,
                end_x: x as u32,
            });
        }
    }
    dst.rebuild_from_trusted_sorted_runs(width as u32, height as u32, scratch.iter().copied());
    Ok(())
}

fn pixel_gradient_exceeds(raw: &[u8], width: usize, y: usize, x: usize, threshold: u8) -> bool {
    let idx = y * width + x;
    let center = raw[idx];
    center.abs_diff(raw[idx - 1]) >= threshold
        || center.abs_diff(raw[idx + 1]) >= threshold
        || center.abs_diff(raw[idx - width]) >= threshold
        || center.abs_diff(raw[idx + width]) >= threshold
}

fn threshold_gradient_to_mask(
    raw: &[u8],
    width: usize,
    height: usize,
    threshold: u8,
    dst: &mut MaskFrame,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut rows = dst.as_frame_mut().visible_rows_mut(0)?;
    if rows.row_bytes() < width || rows.len() != height {
        return Err("gradient-edge mask dimensions do not match input".into());
    }
    rows.for_each_row_mut(|y, mut row| {
        let dst = &mut row.data()[..width];
        dst.fill(0);
        if y == 0 || y + 1 >= height || width < 3 {
            return;
        }
        for x in 1..width - 1 {
            if pixel_gradient_exceeds(raw, width, y, x, threshold) {
                dst[x] = 255;
            }
        }
    });
    Ok(())
}

fn emit_gradient_runs(
    raw: &[u8],
    width: usize,
    height: usize,
    threshold: u8,
    dst: &mut RunImage,
    scratch: &mut Vec<BinaryRun>,
) -> Result<(), Box<dyn std::error::Error>> {
    scratch.clear();
    scratch.reserve(width.saturating_mul(height).saturating_div(32));
    if width < 3 || height < 3 {
        dst.rebuild_from_trusted_sorted_runs(width as u32, height as u32, scratch.iter().copied());
        return Ok(());
    }
    for y in 1..height - 1 {
        let mut x = 1usize;
        while x + 1 < width {
            while x + 1 < width && !pixel_gradient_exceeds(raw, width, y, x, threshold) {
                x += 1;
            }
            if x + 1 >= width {
                break;
            }
            let start_x = x;
            while x + 1 < width && pixel_gradient_exceeds(raw, width, y, x, threshold) {
                x += 1;
            }
            scratch.push(BinaryRun {
                y: y as u32,
                start_x: start_x as u32,
                end_x: x as u32,
            });
        }
    }
    dst.rebuild_from_trusted_sorted_runs(width as u32, height as u32, scratch.iter().copied());
    Ok(())
}

fn emit_fixed_bright_runs(
    raw: &[u8],
    width: usize,
    height: usize,
    threshold: u8,
    dst: &mut RunImage,
    scratch: &mut Vec<BinaryRun>,
) -> Result<(), Box<dyn std::error::Error>> {
    scratch.clear();
    scratch.reserve(width.saturating_mul(height).saturating_div(64));
    for y in 0..height {
        let row = &raw[y * width..y * width + width];
        let mut x = 0usize;
        while x < width {
            while x < width && row[x] < threshold {
                x += 1;
            }
            let start = x;
            while x < width && row[x] >= threshold {
                x += 1;
            }
            if start < x {
                scratch.push(BinaryRun {
                    y: y as u32,
                    start_x: start as u32,
                    end_x: x as u32,
                });
            }
        }
    }
    dst.reset_dimensions(width as u32, height as u32);
    dst.reserve_runs(scratch.len());
    dst.rebuild_from_sorted_runs(width as u32, height as u32, scratch.iter().copied())?;
    Ok(())
}

fn apply_mask_cleanup(
    cleanup: MaskCleanup,
    mask: &mut MaskFrame,
    cleanup_mask: &mut MaskFrame,
    morphology_open3x3: &mut Morphology,
    sparse_pruner: &mut SparsePruner,
    majority_filter: &mut MajorityFilter,
    remove_small_noise: &mut RemoveSmallNoise,
) -> Result<(), Box<dyn std::error::Error>> {
    match cleanup {
        MaskCleanup::None => {}
        MaskCleanup::Open3x3 => {
            morphology_open3x3.apply(MorphologyArgs {
                src: mask,
                dst: cleanup_mask,
            })?;
            std::mem::swap(mask, cleanup_mask);
        }
        MaskCleanup::SparsePrune => {
            sparse_pruner.apply(MaskInPlaceArgs { mask })?;
        }
        MaskCleanup::Majority3x3 => {
            majority_filter.apply(MaskInPlaceArgs { mask })?;
        }
        MaskCleanup::RemoveSmallNoise => {
            remove_small_noise.apply(MaskInPlaceArgs { mask })?;
        }
    }
    Ok(())
}

fn detection_ids_csv(detections: &ArucoDetections) -> String {
    detections
        .items
        .iter()
        .map(|detection| detection.id.to_string())
        .collect::<Vec<_>>()
        .join(";")
}

fn detection_rotations_csv(detections: &ArucoDetections) -> String {
    detections
        .items
        .iter()
        .map(|detection| detection.rotation.to_string())
        .collect::<Vec<_>>()
        .join(";")
}

fn detection_hamming_csv(detections: &ArucoDetections) -> String {
    detections
        .items
        .iter()
        .map(|detection| detection.hamming_distance.to_string())
        .collect::<Vec<_>>()
        .join(";")
}

fn detection_corners_csv(detections: &ArucoDetections) -> String {
    detections
        .items
        .iter()
        .map(|detection| {
            detection
                .quad
                .corners
                .iter()
                .map(|point| format!("{}:{}", point.x, point.y))
                .collect::<Vec<_>>()
                .join("|")
        })
        .collect::<Vec<_>>()
        .join(";")
}

fn quads_corners_csv(quads: &ArucoQuads) -> String {
    quads
        .items
        .iter()
        .map(|quad| {
            quad.corners
                .iter()
                .map(|point| format!("{}:{}", point.x, point.y))
                .collect::<Vec<_>>()
                .join("|")
        })
        .collect::<Vec<_>>()
        .join(";")
}

fn rois_csv_boxes(rois: &[FrameRoi]) -> String {
    rois.iter()
        .map(|roi| format!("{}:{}:{}:{}", roi.x, roi.y, roi.width, roi.height))
        .collect::<Vec<_>>()
        .join(";")
}

fn components_csv_boxes(components: &[eidos_mask::Component]) -> String {
    components
        .iter()
        .map(|component| {
            format!(
                "{}:{}:{}:{}:{}",
                component.min_x,
                component.min_y,
                component.width(),
                component.height(),
                component.area
            )
        })
        .collect::<Vec<_>>()
        .join(";")
}

fn write_component_debug_row(
    writer: &mut BufWriter<File>,
    frame: usize,
    index: usize,
    component: eidos_mask::Component,
    args: Args,
) -> Result<(), Box<dyn std::error::Error>> {
    let width = component.width();
    let height = component.height();
    let min_side = width.min(height).max(1);
    let max_side = width.max(height);
    let aspect_x100 = max_side.saturating_mul(100) / min_side;
    let extent_percent = component_extent_percent(component);
    let reject = component_reject_reason(component, args);
    writeln!(
        writer,
        "{},{},{},{},{},{},{},{},{},{},{},{}",
        frame,
        index,
        component.min_x,
        component.min_y,
        width,
        height,
        component.area,
        extent_percent,
        aspect_x100,
        reject.is_none(),
        component_is_rescue_only(component, args),
        reject_reason_name(reject)
    )?;
    Ok(())
}

fn reject_reason_name(reason: Option<RejectReason>) -> &'static str {
    match reason {
        None => "",
        Some(RejectReason::Width) => "width",
        Some(RejectReason::Height) => "height",
        Some(RejectReason::AreaLow) => "area_low",
        Some(RejectReason::AreaHigh) => "area_high",
        Some(RejectReason::ExtentLow) => "extent_low",
        Some(RejectReason::ExtentHigh) => "extent_high",
        Some(RejectReason::Aspect) => "aspect",
    }
}

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find_map(|pair| (pair[0] == name).then(|| pair[1].clone()))
}

// Pinned full-video CM5 golden: 3000 detections on recording_7d7ca24f at 1280x800.
// Older higher-count robot runs are treated as suspect until revalidated against false positives.
const CM5_GOLDEN_3000_PROFILE: &[(&str, Option<&str>)] = &[
    ("--roi-ccl", Some("run-length")),
    ("--mask-mode", Some("box-high-pass")),
    ("--binary-path", Some("compact-runs")),
    ("--run-bands-direct", None),
    ("--roi-contour-algorithm", Some("suzuki-external")),
    (
        "--quad-proposal-mode",
        Some("dp-fallback-run-boundary-hull-dp"),
    ),
    ("--max-extent-percent", Some("90")),
    ("--max-aspect-x100", Some("240")),
    ("--roi-pad", Some("0")),
    ("--roi-pad-max", Some("0")),
    ("--roi-pad-divisor", Some("8")),
    ("--mask-row-bands", Some("2")),
    ("--mask-split-y", Some("384")),
    ("--mask-radius", Some("5")),
    ("--mask-offset", Some("4")),
    ("--decode-sample-mode", Some("mean3x3-best-hamming")),
    ("--detection-corners-top-left", None),
    ("--min-width", Some("25")),
    ("--min-height", Some("18")),
    ("--min-area", Some("380")),
    ("--min-extent-percent", Some("25")),
    ("--merge-gap", Some("0")),
    ("--rayon-threads", Some("2")),
    ("--roi-quads-parallel", None),
    ("--roi-quad-workers", Some("2")),
    ("--roi-quads-local-mask", None),
    ("--detection-dedup-center-px", Some("20")),
    ("--detection-dedup-area-ratio-x100", Some("40")),
    ("--detection-dedup-corner-px", Some("20")),
];

// Universal still-image candidate. The robot-video gate is a soft-reset 3000
// detections; higher counts are investigation data until explicitly accepted.
const CM5_UNIVERSAL_3000_PROFILE: &[(&str, Option<&str>)] = &[
    ("--roi-ccl", Some("run-length")),
    ("--mask-mode", Some("box-high-pass")),
    ("--binary-path", Some("compact-runs")),
    ("--run-bands-direct", None),
    ("--roi-contour-algorithm", Some("suzuki-ccomp")),
    (
        "--quad-proposal-mode",
        Some("dp-fallback-run-boundary-hull-dp"),
    ),
    ("--max-extent-percent", Some("90")),
    ("--max-aspect-x100", Some("240")),
    ("--roi-pad", Some("0")),
    ("--roi-pad-max", Some("0")),
    ("--roi-pad-divisor", Some("8")),
    ("--mask-row-bands", Some("2")),
    ("--mask-split-y", Some("376")),
    ("--mask-radius", Some("5")),
    ("--mask-offset", Some("9")),
    ("--decode-sample-mode", Some("mean3x3-best-hamming")),
    ("--detection-corners-top-left", None),
    ("--min-width", Some("25")),
    ("--min-height", Some("18")),
    ("--min-area", Some("380")),
    ("--min-extent-percent", Some("22")),
    ("--rescue-min-extent-percent", Some("20")),
    ("--rescue-min-side", Some("60")),
    ("--rescue-min-area", Some("1600")),
    ("--merge-gap", Some("0")),
    ("--rayon-threads", Some("2")),
    ("--roi-quads-parallel", None),
    ("--roi-quad-workers", Some("2")),
    ("--roi-quads-local-mask", None),
    ("--run-boundary-postdecode-rescue-rois", None),
    (
        "--run-boundary-postdecode-rescue-min-rois-after-two-detections",
        Some("4"),
    ),
    ("--tile-roi-rescue-max-rois", Some("1")),
    ("--tile-roi-rescue-max-normal-roi-area", Some("5000")),
    ("--tile-roi-rescue-min-rois", Some("16")),
    ("--tile-roi-rescue-min-rois-min-area", Some("70000")),
    ("--tile-roi-rescue-band-min-rois", Some("10")),
    ("--tile-roi-rescue-band-max-rois", Some("10")),
    ("--tile-roi-rescue-band-min-area", Some("20000")),
    ("--tile-roi-rescue-band-max-area", Some("30000")),
    ("--tile-roi-rescue-band-max-single-roi-area", Some("4000")),
    ("--tile-roi-rescue-alt-band-min-rois", Some("2")),
    ("--tile-roi-rescue-alt-band-max-rois", Some("2")),
    ("--tile-roi-rescue-alt-band-min-area", Some("3000")),
    ("--tile-roi-rescue-alt-band-max-area", Some("9000")),
    (
        "--tile-roi-rescue-alt-band-max-single-roi-area",
        Some("5000"),
    ),
    ("--tile-roi-width", Some("32")),
    ("--tile-roi-height", Some("8")),
    ("--tile-roi-pad", Some("64")),
    ("--tile-roi-min-pixels", Some("1")),
    ("--tile-roi-min-rows", Some("1")),
    ("--tile-roi-split-area", Some("40000")),
    ("--tile-roi-split-width", Some("256")),
    ("--tile-roi-split-height", Some("160")),
    ("--tile-roi-rescue-mask-radius", Some("11")),
    ("--tile-roi-rescue-mask-offset", Some("2")),
    ("--weak-rescue-sparse-tile-default-proposal", None),
    ("--weak-rescue-low-evidence-default-proposal", None),
    ("--weak-rescue-skip-sparse-full-when-roi-only-unchanged", None),
    ("--detection-dedup-center-px", Some("20")),
    ("--detection-dedup-area-ratio-x100", Some("40")),
    ("--detection-dedup-corner-px", Some("40")),
    ("--detection-dedup-prefer-first", None),
    ("--detection-edge-margin-px", Some("4")),
];

fn expand_profile_args(mut args: Vec<String>) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let Some(profile) = arg_value(&args, "--profile") else {
        return Ok(args);
    };
    let defaults = match profile.as_str() {
        "cm5-universal-3000" | "universal-3000" | "universal" => CM5_UNIVERSAL_3000_PROFILE,
        "cm5-golden-3000" | "golden-3000" | "cm5-native-3000" | "golden" => CM5_GOLDEN_3000_PROFILE,
        _ => {
            return Err(
                "--profile must be cm5-universal-3000, universal-3000, universal, cm5-golden-3000, golden-3000, cm5-native-3000, or golden".into(),
            );
        }
    };
    for (flag, value) in defaults {
        append_profile_default(&mut args, flag, *value);
    }
    Ok(args)
}

fn append_profile_default(args: &mut Vec<String>, flag: &str, value: Option<&str>) {
    if flag_present(args, flag) {
        return;
    }
    args.push(flag.to_string());
    if let Some(value) = value {
        args.push(value.to_string());
    }
}

fn parse_mask_cleanup(value: &str) -> Result<MaskCleanup, Box<dyn std::error::Error>> {
    match value {
        "none" | "off" | "false" => Ok(MaskCleanup::None),
        "open3x3" | "open-3x3" | "open" => Ok(MaskCleanup::Open3x3),
        "sparse-prune" | "sparse_prune" | "prune" => Ok(MaskCleanup::SparsePrune),
        "majority3x3" | "majority-3x3" | "majority" => Ok(MaskCleanup::Majority3x3),
        "remove-small-noise" | "remove_small_noise" | "small-noise" | "small_noise" => {
            Ok(MaskCleanup::RemoveSmallNoise)
        }
        _ => Err(
            "--mask-cleanup must be none, open3x3, sparse-prune, majority3x3, or remove-small-noise"
                .into(),
        ),
    }
}

fn parse_luma_preprocess(value: &str) -> Result<LumaPreprocess, Box<dyn std::error::Error>> {
    match value {
        "none" | "off" | "false" => Ok(LumaPreprocess::None),
        "equalize" | "histogram-equalize" | "histogram_equalize" | "hist-eq" | "hist_eq" => {
            Ok(LumaPreprocess::Equalize)
        }
        _ => Err("--luma-preprocess must be none or equalize".into()),
    }
}

fn parse_aruco_dictionary_kind(
    value: &str,
) -> Result<ArucoDictionaryKind, Box<dyn std::error::Error>> {
    match value.to_ascii_lowercase().replace(['_', '-'], "").as_str() {
        "aruco4x450" => Ok(ArucoDictionaryKind::Aruco4x4_50),
        "aruco4x4100" => Ok(ArucoDictionaryKind::Aruco4x4_100),
        "aruco4x4250" => Ok(ArucoDictionaryKind::Aruco4x4_250),
        "aruco4x41000" => Ok(ArucoDictionaryKind::Aruco4x4_1000),
        "aruco5x550" => Ok(ArucoDictionaryKind::Aruco5x5_50),
        "aruco5x5100" => Ok(ArucoDictionaryKind::Aruco5x5_100),
        "aruco5x5250" => Ok(ArucoDictionaryKind::Aruco5x5_250),
        "aruco5x51000" => Ok(ArucoDictionaryKind::Aruco5x5_1000),
        "aruco6x650" => Ok(ArucoDictionaryKind::Aruco6x6_50),
        "aruco6x6100" => Ok(ArucoDictionaryKind::Aruco6x6_100),
        "aruco6x6250" => Ok(ArucoDictionaryKind::Aruco6x6_250),
        "aruco6x61000" => Ok(ArucoDictionaryKind::Aruco6x6_1000),
        "aruco7x750" => Ok(ArucoDictionaryKind::Aruco7x7_50),
        "aruco7x7100" => Ok(ArucoDictionaryKind::Aruco7x7_100),
        "aruco7x7250" => Ok(ArucoDictionaryKind::Aruco7x7_250),
        "aruco7x71000" => Ok(ArucoDictionaryKind::Aruco7x7_1000),
        "arucooriginal" => Ok(ArucoDictionaryKind::ArucoOriginal),
        "arucomip36h12" | "mip36h12" => Ok(ArucoDictionaryKind::ArucoMip36h12),
        "apriltag16h5" | "tag16h5" | "16h5" => Ok(ArucoDictionaryKind::AprilTag16h5),
        "apriltag25h9" | "tag25h9" | "25h9" => Ok(ArucoDictionaryKind::AprilTag25h9),
        "apriltag36h10" | "tag36h10" | "36h10" => Ok(ArucoDictionaryKind::AprilTag36h10),
        "apriltag36h11" | "tag36h11" | "36h11" => Ok(ArucoDictionaryKind::AprilTag36h11),
        _ => Err("--dictionary must be a known ArUco/AprilTag dictionary, e.g. apriltag16h5 or apriltag36h11".into()),
    }
}

fn parse_decode_sample_mode(value: &str) -> Result<BitGridSampleMode, Box<dyn std::error::Error>> {
    match value {
        "point" | "single" => Ok(BitGridSampleMode::Point),
        "cross5" | "cross-5" | "cross" => Ok(BitGridSampleMode::Cross5Mean),
        "mean3x3" | "mean-3x3" | "3x3" => Ok(BitGridSampleMode::Mean3x3),
        "mean3x3-otsu" | "mean3x3_otsu" | "otsu" => Ok(BitGridSampleMode::Mean3x3Otsu),
        "mean3x3-border" | "mean3x3_border" | "border-adaptive" | "border_adaptive" => {
            Ok(BitGridSampleMode::Mean3x3BorderAdaptive)
        }
        "mean3x3-border-sweep3" | "mean3x3_border_sweep3" | "border-sweep3"
        | "border_sweep3" => Ok(BitGridSampleMode::Mean3x3BorderSweep3),
        "mean3x3-minmax" | "mean3x3_minmax" | "minmax" | "min-max" => {
            Ok(BitGridSampleMode::Mean3x3MinMax)
        }
        "mean3x3-sweep5" | "mean3x3_sweep5" | "sweep5" | "threshold-sweep5" => {
            Ok(BitGridSampleMode::Mean3x3ThresholdSweep5)
        }
        "mean3x3-sweep7" | "mean3x3_sweep7" | "sweep7" | "threshold-sweep7" => {
            Ok(BitGridSampleMode::Mean3x3ThresholdSweep7)
        }
        "mean3x3-best-hamming" | "mean3x3_best_hamming" | "best-hamming" | "best_hamming" => {
            Ok(BitGridSampleMode::Mean3x3BestHamming)
        }
        "mean3x3-best-hamming-perspective"
        | "mean3x3_best_hamming_perspective"
        | "best-hamming-perspective"
        | "best_hamming_perspective"
        | "perspective-best-hamming"
        | "perspective_best_hamming" => Ok(BitGridSampleMode::Mean3x3BestHammingPerspective),
        _ => Err(
            "--decode-sample-mode must be point, cross5, mean3x3, mean3x3-otsu, mean3x3-border, mean3x3-border-sweep3, mean3x3-minmax, mean3x3-sweep5, mean3x3-sweep7, mean3x3-best-hamming, or mean3x3-best-hamming-perspective"
                .into(),
        ),
    }
}

fn parse_quad_proposal_mode(value: &str) -> Result<QuadProposalMode, Box<dyn std::error::Error>> {
    match value {
        "douglas-peucker" | "douglas_peucker" | "dp" | "default" => {
            Ok(QuadProposalMode::DouglasPeucker)
        }
        "min-area-rect" | "min_area_rect" | "minrect" | "rect" => Ok(QuadProposalMode::MinAreaRect),
        "side-line-fit" | "side_line_fit" | "line-fit" | "line_fit" | "fit-lines" => {
            Ok(QuadProposalMode::SideLineFit)
        }
        "run-boundary-hull-dp"
        | "run_boundary_hull_dp"
        | "run-boundary"
        | "run_boundary" => Ok(QuadProposalMode::RunBoundaryHullDp),
        "run-boundary-extrema"
        | "run_boundary_extrema"
        | "run-extrema"
        | "run_extrema" => Ok(QuadProposalMode::RunBoundaryExtrema),
        "dp-selective-run-boundary-extrema"
        | "dp_selective_run_boundary_extrema"
        | "selective-run-boundary-extrema"
        | "selective-run-extrema" => Ok(QuadProposalMode::DouglasPeuckerSelectiveRunBoundaryExtrema),
        "roi-box" | "roi_box" | "component-roi-box" | "component_roi_box" => {
            Ok(QuadProposalMode::RoiBox)
        }
        "dp-plus-min-area-rect" | "dp_plus_min_area_rect" | "dp+minrect" | "both" => {
            Ok(QuadProposalMode::DouglasPeuckerPlusMinAreaRect)
        }
        "dp-plus-side-line-fit" | "dp_plus_side_line_fit" | "dp+linefit" => {
            Ok(QuadProposalMode::DouglasPeuckerPlusSideLineFit)
        }
        "dp-plus-hull" | "dp_plus_hull" | "dp+hull" => {
            Ok(QuadProposalMode::DouglasPeuckerPlusHull)
        }
        "dp-plus-run-boundary-hull-dp" | "dp_plus_run_boundary_hull_dp" | "dp+run-boundary" => {
            Ok(QuadProposalMode::DouglasPeuckerPlusRunBoundaryHullDp)
        }
        "dp-plus-run-boundary-extrema"
        | "dp_plus_run_boundary_extrema"
        | "dp+run-extrema" => Ok(QuadProposalMode::DouglasPeuckerPlusRunBoundaryExtrema),
        "dp-plus-side-line-fit-plus-min-area-rect"
        | "dp_plus_side_line_fit_plus_min_area_rect"
        | "dp+linefit+minrect" => Ok(QuadProposalMode::DouglasPeuckerPlusSideLineFitPlusMinAreaRect),
        "dp-fallback-min-area-rect"
        | "dp_fallback_min_area_rect"
        | "dp-fallback-minrect"
        | "fallback-minrect" => Ok(QuadProposalMode::DouglasPeuckerFallbackMinAreaRect),
        "dp-fallback-side-line-fit"
        | "dp_fallback_side_line_fit"
        | "dp-fallback-linefit"
        | "fallback-linefit" => Ok(QuadProposalMode::DouglasPeuckerFallbackSideLineFit),
        "dp-fallback-hull"
        | "dp_fallback_hull"
        | "fallback-hull"
        | "hull-dp"
        | "hull_dp" => Ok(QuadProposalMode::DouglasPeuckerFallbackHull),
        "dp-fallback-close-hull"
        | "dp_fallback_close_hull"
        | "fallback-close-hull"
        | "close-hull-dp"
        | "close_hull_dp" => Ok(QuadProposalMode::DouglasPeuckerFallbackCloseHull),
        "dp-fallback-run-boundary-hull-dp"
        | "dp_fallback_run_boundary_hull_dp"
        | "fallback-run-boundary" => Ok(QuadProposalMode::DouglasPeuckerFallbackRunBoundaryHullDp),
        "dp-fallback-run-boundary-extrema"
        | "dp_fallback_run_boundary_extrema"
        | "fallback-run-extrema" => Ok(QuadProposalMode::DouglasPeuckerFallbackRunBoundaryExtrema),
        _ => Err(
            "--quad-proposal-mode must be douglas-peucker, min-area-rect, side-line-fit, run-boundary-hull-dp, run-boundary-extrema, dp-selective-run-boundary-extrema, roi-box, dp-plus-min-area-rect, dp-plus-side-line-fit, dp-plus-hull, dp-plus-run-boundary-hull-dp, dp-plus-run-boundary-extrema, dp-plus-side-line-fit-plus-min-area-rect, dp-fallback-min-area-rect, dp-fallback-side-line-fit, dp-fallback-hull, dp-fallback-close-hull, dp-fallback-run-boundary-hull-dp, or dp-fallback-run-boundary-extrema"
                .into(),
        ),
    }
}

fn parse_roi_mask_mode(value: &str) -> Result<RoiMaskMode, Box<dyn std::error::Error>> {
    match value {
        "auto" | "selected" | "selected-runs" | "selected_runs" => Ok(RoiMaskMode::Selected),
        "roi-threshold" | "roi_threshold" | "threshold-roi" | "threshold_roi" => {
            Ok(RoiMaskMode::RoiThreshold)
        }
        "frame-roi-threshold" | "frame_roi_threshold" | "full-context-roi" | "full_context_roi" => {
            Ok(RoiMaskMode::FrameRoiThreshold)
        }
        "roi-minmax-dark" | "roi_minmax_dark" | "minmax-dark" | "minmax_dark" => {
            Ok(RoiMaskMode::RoiMinMaxDark)
        }
        "roi-otsu-dark" | "roi_otsu_dark" | "otsu-dark" | "otsu_dark" => {
            Ok(RoiMaskMode::RoiOtsuDark)
        }
        "full-weak-runs" | "full_weak_runs" | "weak-runs" | "weak_runs" => {
            Ok(RoiMaskMode::FullWeakRuns)
        }
        "retry-frame-weak-if-no-quad"
        | "retry_frame_weak_if_no_quad"
        | "retry-frame-weak"
        | "retry_frame_weak" => Ok(RoiMaskMode::RetryFrameWeakIfNoQuad),
        _ => Err("--roi-mask-mode must be auto, roi-threshold, or full-weak-runs".into()),
    }
}

fn parse_roi_fill(value: &str) -> Result<RoiFill, Box<dyn std::error::Error>> {
    match value {
        "none" | "off" | "false" => Ok(RoiFill::None),
        "close3x3" | "close-3x3" | "close" => Ok(RoiFill::Close3x3),
        "close5x5" | "close-5x5" => Ok(RoiFill::Close5x5),
        "open3x3-close3x3" | "open-close3x3" | "open-close" | "despeckle-close" => {
            Ok(RoiFill::OpenClose3x3)
        }
        "isolated-close3x3" | "isolated-close" | "despeckle1-close" => {
            Ok(RoiFill::DespeckleClose3x3)
        }
        _ => {
            Err("--roi-fill must be none, close3x3, close5x5, open3x3-close3x3, or isolated-close3x3".into())
        }
    }
}

fn parse_roi_contour_algorithm(
    value: &str,
) -> Result<eidos_contour::ContourTraceAlgorithm, Box<dyn std::error::Error>> {
    match value {
        "suzuki-external" | "suzuki_external" | "suzuki" => {
            Ok(eidos_contour::ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing)
        }
        "suzuki-ccomp" | "suzuki_ccomp" | "ccomp" => {
            Ok(eidos_contour::ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing)
        }
        "link-runs-external" | "link_runs_external" | "link-runs" | "link_runs" => {
            Ok(eidos_contour::ContourTraceAlgorithm::LinkRunsExternalBoundary)
        }
        "component-external" | "component_external" => {
            Ok(eidos_contour::ContourTraceAlgorithm::ConnectedComponentBoundary)
        }
        "raster-boundary" | "raster_boundary" | "raster" => {
            Ok(eidos_contour::ContourTraceAlgorithm::RasterBoundaryScan)
        }
        _ => Err(
            "--roi-contour-algorithm must be suzuki-external, suzuki-ccomp, link-runs-external, component-external, or raster-boundary"
                .into(),
        ),
    }
}

fn contour_algorithm_label(algorithm: eidos_contour::ContourTraceAlgorithm) -> &'static str {
    match algorithm {
        eidos_contour::ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing => "suzuki_external",
        eidos_contour::ContourTraceAlgorithm::LinkRunsExternalBoundary => "link_runs_external",
        eidos_contour::ContourTraceAlgorithm::ConnectedComponentBoundary => "connected_component",
        eidos_contour::ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing => "suzuki_ccomp",
        eidos_contour::ContourTraceAlgorithm::RasterBoundaryScan => "raster_boundary",
    }
}

fn flag_present(args: &[String], name: &str) -> bool {
    args.iter().any(|arg| arg == name)
}

fn diagnostic_features_active(args: Args) -> bool {
    cfg!(feature = "ccl-substage-timing")
        || cfg!(feature = "ccl-root-hit-diagnostics")
        || cfg!(feature = "threshold-substage-timing")
        || args.roi_timing_diagnostics
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cm5_golden_3000_profile_expands_current_detector_flags() {
        let args = expand_profile_args(vec![
            "--profile".to_string(),
            "cm5-golden-3000".to_string(),
            "--raw-gray".to_string(),
            "input.raw".to_string(),
            "--width".to_string(),
            "1280".to_string(),
            "--height".to_string(),
            "800".to_string(),
        ])
        .expect("profile expands");

        assert_eq!(
            args[8..].iter().map(String::as_str).collect::<Vec<_>>(),
            golden_3000_expected_profile_defaults()
        );
    }

    #[test]
    fn cm5_golden_3000_profile_allows_explicit_overrides() {
        let args = expand_profile_args(vec![
            "--profile".to_string(),
            "cm5-golden-3000".to_string(),
            "--mask-radius".to_string(),
            "7".to_string(),
        ])
        .expect("profile expands");

        assert_eq!(arg_value(&args, "--mask-radius").as_deref(), Some("7"));
    }

    #[test]
    fn cm5_golden_3000_profile_keeps_core_behavior_flags() {
        let defaults = golden_3000_expected_profile_defaults();

        assert_flag_value(
            &defaults,
            "--quad-proposal-mode",
            "dp-fallback-run-boundary-hull-dp",
        );
        assert_flag_value(&defaults, "--decode-sample-mode", "mean3x3-best-hamming");
        assert_flag_value(&defaults, "--mask-radius", "5");
        assert_flag_value(&defaults, "--mask-offset", "4");
        assert!(defaults.contains(&"--detection-corners-top-left"));
        assert!(!defaults.contains(&"--detection-refine-edges"));
        assert!(!defaults.contains(&"--detection-refine-side-offset"));
        assert_flag_value(&defaults, "--rayon-threads", "2");
        assert!(defaults.contains(&"--roi-quads-local-mask"));
    }

    #[test]
    fn cm5_golden_3000_profile_aliases_are_locked_to_same_defaults() {
        for alias in [
            "cm5-golden-3000",
            "golden-3000",
            "cm5-native-3000",
            "golden",
        ] {
            let args = expand_profile_args(vec!["--profile".to_string(), alias.to_string()])
                .expect("profile expands");

            assert_eq!(
                args[2..].iter().map(String::as_str).collect::<Vec<_>>(),
                golden_3000_expected_profile_defaults()
            );
        }
    }

    #[test]
    fn old_2995_profile_aliases_are_rejected_after_soft_reset() {
        for alias in ["cm5-golden-2995", "golden-2995", "cm5-native-2995"] {
            let result = expand_profile_args(vec!["--profile".to_string(), alias.to_string()]);

            assert!(result.is_err(), "{alias} should not select a baseline");
        }
    }

    #[test]
    fn cm5_universal_3000_profile_locks_rescue_and_speed_flags() {
        let args = expand_profile_args(vec![
            "--profile".to_string(),
            "cm5-universal-3000".to_string(),
        ])
        .expect("profile expands");
        let defaults = args[2..].iter().map(String::as_str).collect::<Vec<_>>();

        assert_flag_value(
            &defaults,
            "--quad-proposal-mode",
            "dp-fallback-run-boundary-hull-dp",
        );
        assert_flag_value(&defaults, "--roi-contour-algorithm", "suzuki-ccomp");
        assert_flag_value(&defaults, "--mask-radius", "5");
        assert_flag_value(&defaults, "--mask-offset", "9");
        assert_flag_value(&defaults, "--max-aspect-x100", "240");
        assert!(defaults.contains(&"--detection-corners-top-left"));
        assert!(!defaults.contains(&"--detection-refine-edges"));
        assert!(!defaults.contains(&"--detection-refine-side-offset"));
        assert_flag_value(&defaults, "--min-extent-percent", "22");
        assert_flag_value(&defaults, "--rescue-min-extent-percent", "20");
        assert_flag_value(&defaults, "--rescue-min-side", "60");
        assert_flag_value(&defaults, "--rescue-min-area", "1600");
        assert!(!defaults.contains(&"--component-bbox-predecode-skip-rois"));
        assert!(defaults.contains(&"--run-boundary-postdecode-rescue-rois"));
        assert_flag_value(
            &defaults,
            "--run-boundary-postdecode-rescue-min-rois-after-two-detections",
            "4",
        );
        assert!(!defaults.contains(&"--tile-roi-rescue"));
        assert_flag_value(&defaults, "--tile-roi-rescue-max-rois", "1");
        assert_flag_value(&defaults, "--tile-roi-rescue-max-normal-roi-area", "5000");
        assert_flag_value(&defaults, "--tile-roi-rescue-min-rois", "16");
        assert_flag_value(&defaults, "--tile-roi-rescue-min-rois-min-area", "70000");
        assert_flag_value(&defaults, "--tile-roi-rescue-band-min-rois", "10");
        assert_flag_value(&defaults, "--tile-roi-rescue-band-max-rois", "10");
        assert_flag_value(&defaults, "--tile-roi-rescue-mask-radius", "11");
        assert_flag_value(&defaults, "--tile-roi-rescue-alt-band-min-rois", "2");
        assert_flag_value(&defaults, "--tile-roi-rescue-alt-band-max-rois", "2");
        assert_flag_value(&defaults, "--tile-roi-rescue-alt-band-max-area", "9000");
        assert_flag_value(
            &defaults,
            "--tile-roi-rescue-alt-band-max-single-roi-area",
            "5000",
        );
        assert_flag_value(&defaults, "--rayon-threads", "2");
        assert!(defaults.contains(&"--detection-dedup-prefer-first"));
    }

    #[test]
    fn realtime_standard_args_use_universal_3000_core_settings() {
        let args = realtime_standard_args(1280, 800, ArucoDictionaryKind::AprilTag16h5);

        assert_eq!(args.dictionary, ArucoDictionaryKind::AprilTag16h5);
        assert_eq!(args.mask_radius, 5);
        assert_eq!(args.mask_offset, 9);
        assert_eq!(args.mask_split_y, Some(376));
        assert_eq!(args.min_extent_percent, 22);
        assert_eq!(args.rescue_min_extent_percent, Some(20));
        assert_eq!(args.rescue_min_side, 60);
        assert_eq!(args.rescue_min_area, 1600);
        assert!(matches!(
            args.quad_proposal_mode,
            QuadProposalMode::DouglasPeuckerFallbackRunBoundaryHullDp
        ));
        assert!(!args.component_bbox_predecode_skip_rois);
        assert!(args.run_boundary_postdecode_rescue_rois);
        assert_eq!(
            args.run_boundary_postdecode_rescue_min_rois_after_two_detections,
            4
        );
        assert!(!args.tile_roi_rescue);
        assert_eq!(args.tile_roi_rescue_max_rois, 1);
        assert_eq!(args.tile_roi_rescue_min_rois, 16);
        assert_eq!(args.tile_roi_rescue_alt_band_max_area, 9000);
        assert_eq!(args.tile_roi_rescue_alt_band_max_single_roi_area, 5000);
        assert_eq!(args.tile_roi_rescue_mask_radius, Some(11));
        assert_eq!(args.tile_roi_rescue_mask_offset, Some(2));
        assert_eq!(args.mask_row_bands, 2);
        assert_eq!(args.rayon_threads, Some(2));
        assert!(args.detection_corners_top_left);
        assert!(args.detection_dedup_prefer_first);
        assert!(!args.detection_refine_edges);
        assert!(!args.detection_refine_side_offset);
        assert_eq!(args.detection_refine_search_px, 16);
        assert!(!args.detection_refine_outermost);
    }

    #[test]
    fn tile_roi_rescue_trigger_avoids_robot_sheet_sweep_tail() {
        let mut args = realtime_standard_args(1280, 800, ArucoDictionaryKind::AprilTag36h11);
        args.tile_roi_rescue = true;
        let rois = [
            FrameRoi {
                x: 751,
                y: 4,
                width: 31,
                height: 52,
            },
            FrameRoi {
                x: 1170,
                y: 5,
                width: 56,
                height: 26,
            },
        ];

        assert!(!tile_roi_rescue_should_trigger(args, &[]));
        assert!(!tile_roi_rescue_should_trigger(args, &rois));
    }

    #[test]
    fn tile_roi_rescue_trigger_keeps_sheet_sweep_from_roi_evidence() {
        let mut args = realtime_standard_args(1280, 960, ArucoDictionaryKind::AprilTag16h5);
        args.tile_roi_rescue = true;
        let rois = [
            FrameRoi {
                x: 818,
                y: 720,
                width: 52,
                height: 66,
            },
            FrameRoi {
                x: 1066,
                y: 443,
                width: 67,
                height: 72,
            },
        ];

        assert!(!tile_roi_rescue_should_trigger(args, &[]));
        assert!(tile_roi_rescue_should_trigger(args, &rois));
    }

    #[test]
    fn tile_roi_rescue_trigger_keeps_many_roi_rescue() {
        let mut args = realtime_standard_args(1280, 800, ArucoDictionaryKind::AprilTag36h11);
        args.tile_roi_rescue = true;
        let rois = (0..16)
            .map(|index| FrameRoi {
                x: (index % 4) * 96,
                y: (index / 4) * 96,
                width: 80,
                height: 80,
            })
            .collect::<Vec<_>>();

        assert!(tile_roi_rescue_should_trigger(args, &rois));
    }

    #[test]
    fn tile_rescue_is_not_deferred_by_resolution_only() {
        let low_res = realtime_standard_args(640, 480, ArucoDictionaryKind::AprilTag16h5);
        let native = realtime_standard_args(1280, 800, ArucoDictionaryKind::AprilTag36h11);

        assert!(!realtime_should_defer_low_res_tile_rescue(low_res, 32));
        assert!(!realtime_should_defer_low_res_tile_rescue(native, 32));
    }

    #[test]
    fn under_detected_uses_large_radius_weak_rescue() {
        let args = realtime_standard_args(640, 480, ArucoDictionaryKind::AprilTag16h5);
        let rois = (0..24)
            .map(|index| FrameRoi {
                x: (index % 6) * 108,
                y: (index / 6) * 64,
                width: 30,
                height: 30,
            })
            .collect::<Vec<_>>();
        let rescue = realtime_weak_rescue_should_trigger(args, &[], 9, &rois)
            .expect("under-detected frame should run weak rescue");

        assert_eq!(rescue.mask_radius, 15);
        assert_eq!(rescue.mask_offset, 1);
        assert_eq!(rescue.merge_gap, 24);
        assert!(!rescue.tile_roi_rescue);
        assert_eq!(rescue.tile_roi_rescue_min_rois, usize::MAX);
    }

    #[test]
    fn fragmented_sheet_at_twenty_four_detections_runs_weak_rescue() {
        let args = realtime_standard_args(640, 480, ArucoDictionaryKind::AprilTag16h5);
        let rois = (0..24)
            .map(|index| FrameRoi {
                x: (index % 6) * 108,
                y: (index / 6) * 64,
                width: 30,
                height: 30,
            })
            .collect::<Vec<_>>();

        assert!(realtime_weak_rescue_should_trigger(args, &[], 24, &rois).is_some());
        assert!(realtime_weak_rescue_should_trigger(args, &[], 25, &rois).is_none());
    }

    #[test]
    fn weak_rescue_scales_to_720p_from_roi_evidence() {
        let args = realtime_standard_args(1280, 720, ArucoDictionaryKind::AprilTag16h5);
        let rois = (0..24)
            .map(|index| FrameRoi {
                x: (index % 8) * 144,
                y: (index / 8) * 128,
                width: 52,
                height: 52,
            })
            .collect::<Vec<_>>();

        let rescue = realtime_weak_rescue_should_trigger(args, &[], 24, &rois)
            .expect("720p fragmented sheet should run weak rescue");

        assert_eq!(rescue.mask_radius, 15);
        assert_eq!(rescue.mask_offset, 1);
        assert_eq!(rescue.merge_gap, 36);
    }

    #[test]
    fn sparse_wide_sheet_uses_low_offset_rescue() {
        let args = realtime_standard_args(1280, 960, ArucoDictionaryKind::AprilTag16h5);
        let rois = [
            FrameRoi {
                x: 0,
                y: 16,
                width: 224,
                height: 260,
            },
            FrameRoi {
                x: 473,
                y: 717,
                width: 26,
                height: 20,
            },
            FrameRoi {
                x: 1227,
                y: 733,
                width: 53,
                height: 27,
            },
        ];

        let rescue = realtime_weak_rescue_should_trigger(args, &[], 0, &rois)
            .expect("sparse wide sheet should run the low-offset rescue");

        assert_eq!(rescue.mask_radius, 11);
        assert_eq!(rescue.mask_offset, -2);
    }

    #[test]
    fn nearly_complete_sheet_uses_fill_in_rescue() {
        let args = realtime_standard_args(640, 480, ArucoDictionaryKind::AprilTag16h5);
        let rois = (0..30)
            .map(|index| FrameRoi {
                x: (index % 6) * 90,
                y: (index / 6) * 80,
                width: 56,
                height: 56,
            })
            .collect::<Vec<_>>();

        let rescue = realtime_weak_rescue_should_trigger(args, &[], 29, &rois)
            .expect("near-complete sheet should run the fill-in rescue");

        assert_eq!(rescue.mask_radius, 15);
        assert_eq!(rescue.mask_offset, 4);
    }

    fn golden_3000_expected_profile_defaults() -> Vec<&'static str> {
        vec![
            "--roi-ccl",
            "run-length",
            "--mask-mode",
            "box-high-pass",
            "--binary-path",
            "compact-runs",
            "--run-bands-direct",
            "--roi-contour-algorithm",
            "suzuki-external",
            "--quad-proposal-mode",
            "dp-fallback-run-boundary-hull-dp",
            "--max-extent-percent",
            "90",
            "--max-aspect-x100",
            "240",
            "--roi-pad",
            "0",
            "--roi-pad-max",
            "0",
            "--roi-pad-divisor",
            "8",
            "--mask-row-bands",
            "2",
            "--mask-split-y",
            "384",
            "--mask-radius",
            "5",
            "--mask-offset",
            "4",
            "--decode-sample-mode",
            "mean3x3-best-hamming",
            "--detection-corners-top-left",
            "--min-width",
            "25",
            "--min-height",
            "18",
            "--min-area",
            "380",
            "--min-extent-percent",
            "25",
            "--merge-gap",
            "0",
            "--rayon-threads",
            "2",
            "--roi-quads-parallel",
            "--roi-quad-workers",
            "2",
            "--roi-quads-local-mask",
            "--detection-dedup-center-px",
            "20",
            "--detection-dedup-area-ratio-x100",
            "40",
            "--detection-dedup-corner-px",
            "20",
        ]
    }

    fn assert_flag_value(args: &[&str], flag: &str, expected: &str) {
        let actual = args
            .windows(2)
            .find_map(|pair| (pair[0] == flag).then_some(pair[1]));
        assert_eq!(actual, Some(expected), "{flag}");
    }

    #[test]
    fn marker_top_left_reorder_uses_decoded_rotation() {
        let quad = ArucoQuad {
            corners: [
                PointI { x: 0, y: 0 },
                PointI { x: 1, y: 0 },
                PointI { x: 2, y: 0 },
                PointI { x: 3, y: 0 },
            ],
        };

        assert_eq!(
            quad_start_marker_top_left(quad, 0).corners,
            [
                PointI { x: 0, y: 0 },
                PointI { x: 1, y: 0 },
                PointI { x: 2, y: 0 },
                PointI { x: 3, y: 0 },
            ]
        );
        assert_eq!(
            quad_start_marker_top_left(quad, 1).corners,
            [
                PointI { x: 3, y: 0 },
                PointI { x: 0, y: 0 },
                PointI { x: 1, y: 0 },
                PointI { x: 2, y: 0 },
            ]
        );
        assert_eq!(
            quad_start_marker_top_left(quad, 2).corners,
            [
                PointI { x: 2, y: 0 },
                PointI { x: 3, y: 0 },
                PointI { x: 0, y: 0 },
                PointI { x: 1, y: 0 },
            ]
        );
        assert_eq!(
            quad_start_marker_top_left(quad, 3).corners,
            [
                PointI { x: 1, y: 0 },
                PointI { x: 2, y: 0 },
                PointI { x: 3, y: 0 },
                PointI { x: 0, y: 0 },
            ]
        );
    }

    #[test]
    fn rescue_trigger_postprocess_does_not_normalize_corners() {
        let args = realtime_standard_args(200, 200, ArucoDictionaryKind::AprilTag16h5);
        let gray = vec![128; args.width * args.height];
        let raw_quad = ArucoQuad {
            corners: [
                PointI { x: 20, y: 20 },
                PointI { x: 70, y: 20 },
                PointI { x: 70, y: 70 },
                PointI { x: 20, y: 70 },
            ],
        };
        let mut detections = ArucoDetections {
            items: vec![eidos_aruco::ArucoDetection2d {
                id: 1,
                rotation: 3,
                hamming_distance: 0,
                quad: raw_quad,
            }],
        };

        postprocess_detections_for_rescue_trigger(args, &gray, &mut detections);
        assert_eq!(detections.items[0].quad, raw_quad);

        postprocess_detections(args, &gray, &mut detections);
        assert_eq!(
            detections.items[0].quad,
            quad_start_marker_top_left(raw_quad, 3)
        );
    }
}
