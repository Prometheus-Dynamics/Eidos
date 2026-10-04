#![allow(clippy::print_stdout)]

use std::{
    error::Error,
    fs::File,
    hint::black_box,
    io::Write,
    path::{Path, PathBuf},
    time::Instant,
};

use eidos_core::{ColorSpace, FourCc, FrameLease, MaskFrame, MediaFormat, Resolution};
use eidos_mask::{
    ComponentRunRecord, MorphContrastMode, RawMaskCandidateBackend, RawMaskCandidateKind,
    RawMaskCandidateScratch, TileMeanMaskConfig, TileMeanMaskScratch,
    TraceCachedGridMaskCountRunEmitCleanArgs, TraceCachedGridMaskCountRunEmitCleanConfig,
    TraceCachedGridMaskCountRunEmitCleanScratch, TraceCachedGridMaskCountRunEmitCleaner,
    TraceFastCellGridBuildPrepareCleanArgs, TraceFastCellGridBuildPrepareCleanConfig,
    TraceFastCellGridBuildPrepareCleanScratch, TraceFastCellGridBuildPrepareCleaner,
    raw_mask_candidate_implementation, run_raw_mask_candidate,
    threshold_tile_mean_to_mask_with_scratch,
};
use image::{GrayImage, ImageBuffer, Luma, imageops::FilterType};

#[derive(Clone)]
struct Case {
    label: String,
    width: usize,
    height: usize,
    luma: Vec<u8>,
}

impl Case {
    fn pixels(&self) -> usize {
        self.width.saturating_mul(self.height)
    }
}

#[derive(Clone, Copy)]
struct Candidate {
    family: &'static str,
    kind: RawMaskCandidateKind,
    backend: RawMaskCandidateBackend,
    visual_kind: RawMaskCandidateKind,
}

#[derive(Clone, Copy)]
enum VisualColumn {
    Raw {
        family: &'static str,
        source_kind: RawMaskCandidateKind,
        source_backend: RawMaskCandidateBackend,
        visual_kind: RawMaskCandidateKind,
        visual_backend: RawMaskCandidateBackend,
    },
    FastedgeCellGrid {
        threshold: u8,
        min_range: u8,
    },
    TileMean {
        tile: usize,
        radius: usize,
        threshold: u8,
        min_range: u8,
    },
}

#[derive(Clone, Copy, Debug)]
struct RawVisualCandidateStats {
    checksum: u64,
    active_pixels: u64,
    row_runs: u64,
}

#[derive(Default)]
struct FastedgeVisualScratch {
    prepare: TraceFastCellGridBuildPrepareCleanScratch,
    emit: TraceCachedGridMaskCountRunEmitCleanScratch<ComponentRunRecord>,
    mask: Vec<u8>,
    counts: Vec<u8>,
    active_counts: Vec<u8>,
    cell_sums: Vec<u32>,
    cell_mins: Vec<u8>,
    cell_maxs: Vec<u8>,
    regular_means: Vec<u32>,
    regular_backgrounds: Vec<u32>,
    regular_ranges: Vec<u8>,
    regular_mins: Vec<u8>,
    shifted_means: Vec<u32>,
    shifted_backgrounds: Vec<u32>,
    shifted_ranges: Vec<u8>,
    shifted_mins: Vec<u8>,
    runs: Vec<ComponentRunRecord>,
    row_offsets: Vec<usize>,
    cache_ready: bool,
    cached_mask_pixels: usize,
    runs_ready: bool,
    labels_ready: bool,
    labels_rooted: bool,
    bounds_ready: bool,
    geom_ready: bool,
    chains_ready: bool,
    extrema_ready: bool,
}

#[derive(Default)]
struct TileMeanVisualScratch {
    frame: Option<MaskFrame>,
    mask: TileMeanMaskScratch,
    width: usize,
    height: usize,
}

impl VisualColumn {
    fn family(self) -> &'static str {
        match self {
            Self::Raw { family, .. } => family,
            Self::FastedgeCellGrid { .. } => "fastedge",
            Self::TileMean { .. } => "tile_mean",
        }
    }

    fn source_name(self) -> String {
        match self {
            Self::Raw { source_kind, .. } => source_kind.name(),
            Self::FastedgeCellGrid {
                threshold,
                min_range,
            } => format!("fastedge_cellgrid_mask_t{threshold}_r{min_range}"),
            Self::TileMean {
                tile,
                radius,
                threshold,
                min_range,
            } => format!("tilemean_t{tile}_r{radius}_thr{threshold}_range{min_range}"),
        }
    }

    fn source_backend(self) -> &'static str {
        match self {
            Self::Raw { source_backend, .. } => source_backend.name(),
            Self::FastedgeCellGrid { .. } => "cellgrid",
            Self::TileMean { .. } => {
                #[cfg(all(feature = "neon", target_arch = "aarch64"))]
                {
                    "neon"
                }
                #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
                {
                    "scalar"
                }
            }
        }
    }

    fn source_implementation(self) -> &'static str {
        match self {
            Self::Raw {
                source_kind,
                source_backend,
                ..
            } => raw_mask_candidate_implementation(source_kind, source_backend).name(),
            Self::FastedgeCellGrid { .. } => "native",
            Self::TileMean { .. } => {
                #[cfg(all(feature = "neon", target_arch = "aarch64"))]
                {
                    "tile_mean_neon"
                }
                #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
                {
                    "tile_mean_scalar"
                }
            }
        }
    }

    fn visual_name(self) -> String {
        match self {
            Self::Raw { visual_kind, .. } => visual_kind.name(),
            Self::FastedgeCellGrid {
                threshold,
                min_range,
            } => format!("fastedge_cellgrid_mask_t{threshold}_r{min_range}"),
            Self::TileMean {
                tile,
                radius,
                threshold,
                min_range,
            } => format!("tilemean_t{tile}_r{radius}_thr{threshold}_range{min_range}"),
        }
    }

    fn visual_backend(self) -> &'static str {
        self.source_backend()
    }

    fn visual_implementation(self) -> &'static str {
        match self {
            Self::Raw {
                visual_kind,
                visual_backend,
                ..
            } => raw_mask_candidate_implementation(visual_kind, visual_backend).name(),
            Self::FastedgeCellGrid { .. } => "native",
            Self::TileMean { .. } => self.source_implementation(),
        }
    }

    fn dedupe_key(self) -> String {
        format!("{}:{}", self.family(), self.visual_name())
    }
}

fn raw_visual_column(candidate: &Candidate) -> VisualColumn {
    VisualColumn::Raw {
        family: candidate.family,
        source_kind: candidate.kind,
        source_backend: candidate.backend,
        visual_kind: candidate.visual_kind,
        visual_backend: candidate.backend,
    }
}

fn fastedge_visual_column() -> VisualColumn {
    VisualColumn::FastedgeCellGrid {
        threshold: 5,
        min_range: 10,
    }
}

fn tile_mean_visual_columns() -> Vec<VisualColumn> {
    vec![
        VisualColumn::TileMean {
            tile: 16,
            radius: 2,
            threshold: 8,
            min_range: 0,
        },
        VisualColumn::TileMean {
            tile: 16,
            radius: 2,
            threshold: 8,
            min_range: 10,
        },
        VisualColumn::TileMean {
            tile: 32,
            radius: 1,
            threshold: 8,
            min_range: 12,
        },
    ]
}

fn run_visual_column_into_mask(
    case: &Case,
    column: VisualColumn,
    raw_scratch: &mut RawMaskCandidateScratch,
    fastedge_scratch: &mut FastedgeVisualScratch,
    tilemean_scratch: &mut TileMeanVisualScratch,
    mask: &mut [u8],
) -> Result<RawVisualCandidateStats, Box<dyn Error>> {
    match column {
        VisualColumn::Raw {
            visual_kind,
            visual_backend,
            ..
        } => {
            run_raw_mask_candidate(
                &case.luma,
                case.width,
                case.height,
                visual_kind,
                visual_backend,
                raw_scratch,
                Some(mask),
            );
            Ok(mask_stats(mask))
        }
        VisualColumn::FastedgeCellGrid {
            threshold,
            min_range,
        } => run_fastedge_cellgrid_mask_into(
            &case.luma,
            case.width,
            case.height,
            threshold,
            min_range,
            fastedge_scratch,
            mask,
        ),
        VisualColumn::TileMean {
            tile,
            radius,
            threshold,
            min_range,
        } => run_tilemean_mask_into(
            &case.luma,
            case.width,
            case.height,
            TileMeanMaskConfig {
                tile,
                radius,
                threshold,
                min_range,
            },
            tilemean_scratch,
            mask,
        ),
    }
}

fn run_tilemean_mask_into(
    luma: &[u8],
    width: usize,
    height: usize,
    config: TileMeanMaskConfig,
    scratch: &mut TileMeanVisualScratch,
    dst: &mut [u8],
) -> Result<RawVisualCandidateStats, Box<dyn Error>> {
    ensure_tilemean_frame(scratch, width, height)?;
    let frame = scratch
        .frame
        .as_mut()
        .ok_or("tile-mean frame unavailable")?;
    threshold_tile_mean_to_mask_with_scratch(
        luma,
        width,
        height,
        config,
        frame,
        &mut scratch.mask,
    )?;
    let rows = frame.as_frame().visible_rows(0)?;
    for y in 0..height {
        let row = rows.row(y).ok_or("tile-mean mask row unavailable")?;
        dst[y * width..y * width + width].copy_from_slice(&row.data()[..width]);
    }
    Ok(mask_stats(dst))
}

fn run_tilemean_mask_producer_only(
    luma: &[u8],
    width: usize,
    height: usize,
    config: TileMeanMaskConfig,
    scratch: &mut TileMeanVisualScratch,
) -> Result<u64, Box<dyn Error>> {
    ensure_tilemean_frame(scratch, width, height)?;
    let frame = scratch
        .frame
        .as_mut()
        .ok_or("tile-mean frame unavailable")?;
    threshold_tile_mean_to_mask_with_scratch(
        luma,
        width,
        height,
        config,
        frame,
        &mut scratch.mask,
    )?;
    let rows = frame.as_frame().visible_rows(0)?;
    let mut guard = width as u64 ^ ((height as u64) << 32);
    for y in [0usize, height / 2, height.saturating_sub(1)] {
        if let Some(row) = rows.row(y) {
            guard = guard.wrapping_mul(1_000_003) ^ sample_bytes(&row.data()[..width]);
        }
    }
    Ok(guard)
}

fn ensure_tilemean_frame(
    scratch: &mut TileMeanVisualScratch,
    width: usize,
    height: usize,
) -> Result<(), Box<dyn Error>> {
    if scratch.frame.is_some() && scratch.width == width && scratch.height == height {
        return Ok(());
    }
    let resolution = Resolution::new(width as u32, height as u32).ok_or("invalid resolution")?;
    let format = MediaFormat::new(FourCc::R8, resolution, ColorSpace::Unknown);
    scratch.frame = Some(MaskFrame::from_frame_unchecked(
        FrameLease::allocate_host_owned(format, 0)?,
    ));
    scratch.mask.reserve_for_frame(width, height, 16);
    scratch.mask.reserve_for_frame(width, height, 32);
    scratch.width = width;
    scratch.height = height;
    Ok(())
}

fn sample_bytes(bytes: &[u8]) -> u64 {
    if bytes.is_empty() {
        return 0;
    }
    let mid = bytes.len() / 2;
    u64::from(bytes[0])
        | (u64::from(bytes[mid]) << 8)
        | (u64::from(bytes[bytes.len() - 1]) << 16)
        | ((bytes.len() as u64) << 24)
}

fn run_fastedge_cellgrid_mask_into(
    luma: &[u8],
    width: usize,
    height: usize,
    threshold: u8,
    min_range: u8,
    scratch: &mut FastedgeVisualScratch,
    dst: &mut [u8],
) -> Result<RawVisualCandidateStats, Box<dyn Error>> {
    const MASK_TILE: usize = 32;
    const TREE_TILE: usize = 8;

    scratch.runs_ready = false;
    scratch.labels_ready = false;
    scratch.labels_rooted = false;
    scratch.bounds_ready = false;
    scratch.geom_ready = false;
    scratch.chains_ready = false;
    scratch.extrema_ready = false;

    TraceFastCellGridBuildPrepareCleaner::new(TraceFastCellGridBuildPrepareCleanConfig {
        tile_size: MASK_TILE,
        cell_size: 16,
        smooth_radius: 1,
        build_shifted: true,
    })
    .apply(
        TraceFastCellGridBuildPrepareCleanArgs {
            luma,
            width,
            height,
            cell_sums: &mut scratch.cell_sums,
            cell_mins: &mut scratch.cell_mins,
            cell_maxs: &mut scratch.cell_maxs,
            regular_means: &mut scratch.regular_means,
            regular_backgrounds: &mut scratch.regular_backgrounds,
            regular_ranges: &mut scratch.regular_ranges,
            regular_mins: &mut scratch.regular_mins,
            shifted_means: &mut scratch.shifted_means,
            shifted_backgrounds: &mut scratch.shifted_backgrounds,
            shifted_ranges: &mut scratch.shifted_ranges,
            shifted_mins: &mut scratch.shifted_mins,
            count_grid: &mut scratch.counts,
            binary_runs: &mut scratch.runs,
            row_offsets: &mut scratch.row_offsets,
            cache_ready: &mut scratch.cache_ready,
            cached_mask_pixels: &mut scratch.cached_mask_pixels,
            component_runs_ready: Some(&mut scratch.runs_ready),
            component_labels_ready: Some(&mut scratch.labels_ready),
            component_labels_rooted: Some(&mut scratch.labels_rooted),
            component_bounds_ready: Some(&mut scratch.bounds_ready),
            component_geom_ready: Some(&mut scratch.geom_ready),
            component_chains_ready: Some(&mut scratch.chains_ready),
            component_extrema_ready: Some(&mut scratch.extrema_ready),
        },
        &mut scratch.prepare,
    )?;

    TraceCachedGridMaskCountRunEmitCleaner::new(TraceCachedGridMaskCountRunEmitCleanConfig {
        mask_only: true,
        single_grid: false,
        fused_mask_runs: true,
        tile_size: MASK_TILE,
        count_tile_size: TREE_TILE,
        threshold,
        min_range,
        parallel: false,
        parallel_min_pixels: usize::MAX,
    })
    .emit(
        TraceCachedGridMaskCountRunEmitCleanArgs {
            gray: luma,
            mask: &mut scratch.mask,
            counts: &mut scratch.counts,
            active_counts: &mut scratch.active_counts,
            width,
            height,
            tile_backgrounds: &scratch.regular_backgrounds,
            tile_ranges: &scratch.regular_ranges,
            tile_mins: &scratch.regular_mins,
            shifted_backgrounds: &scratch.shifted_backgrounds,
            shifted_ranges: &scratch.shifted_ranges,
            shifted_mins: &scratch.shifted_mins,
            active_cells: None,
            runs: &mut scratch.runs,
            row_offsets: &mut scratch.row_offsets,
            cache_ready: &mut scratch.cache_ready,
            cached_mask_pixels: &mut scratch.cached_mask_pixels,
            runs_ready: &mut scratch.runs_ready,
            labels_ready: &mut scratch.labels_ready,
            labels_rooted: &mut scratch.labels_rooted,
            bounds_ready: &mut scratch.bounds_ready,
            geom_ready: &mut scratch.geom_ready,
            chains_ready: &mut scratch.chains_ready,
            extrema_ready: &mut scratch.extrema_ready,
        },
        &mut scratch.emit,
    )?;

    dst.copy_from_slice(&scratch.mask[..width * height]);
    Ok(mask_stats(dst))
}

fn run_fastedge_cellgrid_mask_producer_only(
    luma: &[u8],
    width: usize,
    height: usize,
    threshold: u8,
    min_range: u8,
    scratch: &mut FastedgeVisualScratch,
) -> Result<u64, Box<dyn Error>> {
    const MASK_TILE: usize = 32;
    const TREE_TILE: usize = 8;

    scratch.runs_ready = false;
    scratch.labels_ready = false;
    scratch.labels_rooted = false;
    scratch.bounds_ready = false;
    scratch.geom_ready = false;
    scratch.chains_ready = false;
    scratch.extrema_ready = false;

    TraceFastCellGridBuildPrepareCleaner::new(TraceFastCellGridBuildPrepareCleanConfig {
        tile_size: MASK_TILE,
        cell_size: 16,
        smooth_radius: 1,
        build_shifted: true,
    })
    .apply(
        TraceFastCellGridBuildPrepareCleanArgs {
            luma,
            width,
            height,
            cell_sums: &mut scratch.cell_sums,
            cell_mins: &mut scratch.cell_mins,
            cell_maxs: &mut scratch.cell_maxs,
            regular_means: &mut scratch.regular_means,
            regular_backgrounds: &mut scratch.regular_backgrounds,
            regular_ranges: &mut scratch.regular_ranges,
            regular_mins: &mut scratch.regular_mins,
            shifted_means: &mut scratch.shifted_means,
            shifted_backgrounds: &mut scratch.shifted_backgrounds,
            shifted_ranges: &mut scratch.shifted_ranges,
            shifted_mins: &mut scratch.shifted_mins,
            count_grid: &mut scratch.counts,
            binary_runs: &mut scratch.runs,
            row_offsets: &mut scratch.row_offsets,
            cache_ready: &mut scratch.cache_ready,
            cached_mask_pixels: &mut scratch.cached_mask_pixels,
            component_runs_ready: Some(&mut scratch.runs_ready),
            component_labels_ready: Some(&mut scratch.labels_ready),
            component_labels_rooted: Some(&mut scratch.labels_rooted),
            component_bounds_ready: Some(&mut scratch.bounds_ready),
            component_geom_ready: Some(&mut scratch.geom_ready),
            component_chains_ready: Some(&mut scratch.chains_ready),
            component_extrema_ready: Some(&mut scratch.extrema_ready),
        },
        &mut scratch.prepare,
    )?;

    TraceCachedGridMaskCountRunEmitCleaner::new(TraceCachedGridMaskCountRunEmitCleanConfig {
        mask_only: true,
        single_grid: false,
        fused_mask_runs: true,
        tile_size: MASK_TILE,
        count_tile_size: TREE_TILE,
        threshold,
        min_range,
        parallel: false,
        parallel_min_pixels: usize::MAX,
    })
    .emit(
        TraceCachedGridMaskCountRunEmitCleanArgs {
            gray: luma,
            mask: &mut scratch.mask,
            counts: &mut scratch.counts,
            active_counts: &mut scratch.active_counts,
            width,
            height,
            tile_backgrounds: &scratch.regular_backgrounds,
            tile_ranges: &scratch.regular_ranges,
            tile_mins: &scratch.regular_mins,
            shifted_backgrounds: &scratch.shifted_backgrounds,
            shifted_ranges: &scratch.shifted_ranges,
            shifted_mins: &scratch.shifted_mins,
            active_cells: None,
            runs: &mut scratch.runs,
            row_offsets: &mut scratch.row_offsets,
            cache_ready: &mut scratch.cache_ready,
            cached_mask_pixels: &mut scratch.cached_mask_pixels,
            runs_ready: &mut scratch.runs_ready,
            labels_ready: &mut scratch.labels_ready,
            labels_rooted: &mut scratch.labels_rooted,
            bounds_ready: &mut scratch.bounds_ready,
            geom_ready: &mut scratch.geom_ready,
            chains_ready: &mut scratch.chains_ready,
            extrema_ready: &mut scratch.extrema_ready,
        },
        &mut scratch.emit,
    )?;

    Ok(
        sample_bytes(&scratch.mask[..width.saturating_mul(height).min(scratch.mask.len())])
            ^ scratch.cached_mask_pixels as u64,
    )
}

fn mask_stats(mask: &[u8]) -> RawVisualCandidateStats {
    let mut checksum = 0u64;
    let mut active_pixels = 0u64;
    let mut row_runs = 0u64;
    let mut in_run = false;
    for (idx, value) in mask.iter().copied().enumerate() {
        if value != 0 {
            active_pixels += 1;
            checksum = checksum.wrapping_add(((idx as u64) + 1).wrapping_mul(value as u64 + 1));
            if !in_run {
                row_runs += 1;
                in_run = true;
            }
        } else {
            in_run = false;
        }
    }
    RawVisualCandidateStats {
        checksum,
        active_pixels,
        row_runs,
    }
}

#[derive(Default)]
struct Timing {
    samples: Vec<f64>,
    checksum: u64,
    active_pixels: u128,
    row_runs: u128,
}

#[derive(Clone)]
struct Args {
    manifest: PathBuf,
    input_dir: PathBuf,
    out_dir: PathBuf,
    golden_dir: Option<PathBuf>,
    repeats: usize,
    warmup: usize,
    cell_width: u32,
    survivor_producer_only: bool,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse()?;
    let cases = load_cases(&args)?;
    if cases.is_empty() {
        return Err("no cases loaded".into());
    }
    std::fs::create_dir_all(&args.out_dir)?;
    let candidates = default_candidates();
    write_case_order(&args, &cases)?;
    write_backend_support(&args, &candidates)?;
    if args.survivor_producer_only {
        write_survivor_producer_only(&args, &cases, &candidates)?;
        return Ok(());
    }
    write_timings(&args, &cases, &candidates)?;
    if let Some(golden_dir) = &args.golden_dir {
        write_quality(&args, &cases, &candidates, golden_dir)?;
    }
    write_sheet(&args, &cases, &candidates)?;
    Ok(())
}

fn write_survivor_producer_only(
    args: &Args,
    cases: &[Case],
    candidates: &[Candidate],
) -> Result<(), Box<dyn Error>> {
    let filtered_columns = filtered_visual_columns(args, cases, candidates, 0.50, 0.95)?;
    write_visual_columns(args, "visual_columns_filtered.csv", &filtered_columns)?;
    write_visual_producer_timings(
        args,
        cases,
        &filtered_columns,
        "survivor_producer_timings.csv",
    )?;
    Ok(())
}

fn default_candidates() -> Vec<Candidate> {
    let backend = RawMaskCandidateBackend::Scalar;
    #[allow(unused_mut)]
    let mut out = vec![
        Candidate {
            family: "bradley_roth",
            kind: RawMaskCandidateKind::BradleyRollingMask {
                window: 127,
                threshold_pct: 18,
            },
            backend,
            visual_kind: RawMaskCandidateKind::BradleyRollingMask {
                window: 127,
                threshold_pct: 18,
            },
        },
        Candidate {
            family: "bradley_roth",
            kind: RawMaskCandidateKind::BradleyRollingRuns {
                window: 127,
                threshold_pct: 18,
            },
            backend,
            visual_kind: RawMaskCandidateKind::BradleyRollingMask {
                window: 127,
                threshold_pct: 18,
            },
        },
        Candidate {
            family: "bradley_roth",
            kind: RawMaskCandidateKind::BradleyRollingRunsFast {
                window: 127,
                threshold_pct: 18,
            },
            backend,
            visual_kind: RawMaskCandidateKind::BradleyRollingMask {
                window: 127,
                threshold_pct: 18,
            },
        },
        Candidate {
            family: "sparse_emit",
            kind: RawMaskCandidateKind::SparseThresholdMask { threshold: 96 },
            backend,
            visual_kind: RawMaskCandidateKind::SparseThresholdMask { threshold: 96 },
        },
        Candidate {
            family: "sparse_emit",
            kind: RawMaskCandidateKind::SparseThresholdRuns { threshold: 96 },
            backend,
            visual_kind: RawMaskCandidateKind::SparseThresholdMask { threshold: 96 },
        },
        Candidate {
            family: "sparse_emit",
            kind: RawMaskCandidateKind::SparseThresholdChunkRuns {
                threshold: 96,
                chunk_width: 16,
            },
            backend,
            visual_kind: RawMaskCandidateKind::SparseThresholdMask { threshold: 96 },
        },
        Candidate {
            family: "sparse_emit",
            kind: RawMaskCandidateKind::SparseThresholdChunkRuns {
                threshold: 96,
                chunk_width: 32,
            },
            backend,
            visual_kind: RawMaskCandidateKind::SparseThresholdMask { threshold: 96 },
        },
        Candidate {
            family: "sparse_emit",
            kind: RawMaskCandidateKind::SparseThresholdChunkRuns {
                threshold: 96,
                chunk_width: 64,
            },
            backend,
            visual_kind: RawMaskCandidateKind::SparseThresholdMask { threshold: 96 },
        },
        Candidate {
            family: "sparse_emit",
            kind: RawMaskCandidateKind::SparseLocalContrastMask {
                contrast: 24,
                radius: 2,
            },
            backend,
            visual_kind: RawMaskCandidateKind::SparseLocalContrastMask {
                contrast: 24,
                radius: 2,
            },
        },
        Candidate {
            family: "sparse_emit",
            kind: RawMaskCandidateKind::SparseLocalContrastChunkRuns {
                contrast: 24,
                radius: 2,
                chunk_width: 32,
            },
            backend,
            visual_kind: RawMaskCandidateKind::SparseLocalContrastMask {
                contrast: 24,
                radius: 2,
            },
        },
        Candidate {
            family: "local_stats",
            kind: RawMaskCandidateKind::LocalStatsNiblackMask {
                window: 45,
                k_milli: -200,
            },
            backend,
            visual_kind: RawMaskCandidateKind::LocalStatsNiblackMask {
                window: 45,
                k_milli: -200,
            },
        },
        Candidate {
            family: "local_stats",
            kind: RawMaskCandidateKind::LocalStatsNiblackRuns {
                window: 45,
                k_milli: -200,
            },
            backend,
            visual_kind: RawMaskCandidateKind::LocalStatsNiblackMask {
                window: 45,
                k_milli: -200,
            },
        },
        Candidate {
            family: "local_stats",
            kind: RawMaskCandidateKind::LocalStatsSauvolaMask {
                window: 45,
                k_milli: 340,
                r: 128,
            },
            backend,
            visual_kind: RawMaskCandidateKind::LocalStatsSauvolaMask {
                window: 45,
                k_milli: 340,
                r: 128,
            },
        },
        Candidate {
            family: "local_stats",
            kind: RawMaskCandidateKind::LocalStatsSauvolaRuns {
                window: 45,
                k_milli: 340,
                r: 128,
            },
            backend,
            visual_kind: RawMaskCandidateKind::LocalStatsSauvolaMask {
                window: 45,
                k_milli: 340,
                r: 128,
            },
        },
        Candidate {
            family: "morphology",
            kind: RawMaskCandidateKind::MorphContrastMask {
                mode: MorphContrastMode::LocalRange,
                window: 63,
                range_threshold: 32,
                contrast_threshold: 32,
            },
            backend,
            visual_kind: RawMaskCandidateKind::MorphContrastMask {
                mode: MorphContrastMode::LocalRange,
                window: 63,
                range_threshold: 32,
                contrast_threshold: 32,
            },
        },
        Candidate {
            family: "morphology",
            kind: RawMaskCandidateKind::MorphContrastMask {
                mode: MorphContrastMode::DarkBlackHat,
                window: 45,
                range_threshold: 28,
                contrast_threshold: 24,
            },
            backend,
            visual_kind: RawMaskCandidateKind::MorphContrastMask {
                mode: MorphContrastMode::DarkBlackHat,
                window: 45,
                range_threshold: 28,
                contrast_threshold: 24,
            },
        },
        Candidate {
            family: "morphology",
            kind: RawMaskCandidateKind::MorphContrastMask {
                mode: MorphContrastMode::BrightTopHat,
                window: 45,
                range_threshold: 28,
                contrast_threshold: 24,
            },
            backend,
            visual_kind: RawMaskCandidateKind::MorphContrastMask {
                mode: MorphContrastMode::BrightTopHat,
                window: 45,
                range_threshold: 28,
                contrast_threshold: 24,
            },
        },
    ];
    #[cfg(feature = "simd")]
    {
        push_non_scalar_candidate_set(&mut out, RawMaskCandidateBackend::Simd);
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        push_non_scalar_candidate_set(&mut out, RawMaskCandidateBackend::Neon);
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        push_non_scalar_candidate_set(&mut out, RawMaskCandidateBackend::X86);
    }
    #[cfg(feature = "rayon")]
    {
        out.push(Candidate {
            family: "bradley_roth",
            kind: RawMaskCandidateKind::BradleyRollingMask {
                window: 127,
                threshold_pct: 18,
            },
            backend: RawMaskCandidateBackend::Rayon,
            visual_kind: RawMaskCandidateKind::BradleyRollingMask {
                window: 127,
                threshold_pct: 18,
            },
        });
        out.push(Candidate {
            family: "bradley_roth",
            kind: RawMaskCandidateKind::BradleyRollingRuns {
                window: 127,
                threshold_pct: 18,
            },
            backend: RawMaskCandidateBackend::Rayon,
            visual_kind: RawMaskCandidateKind::BradleyRollingMask {
                window: 127,
                threshold_pct: 18,
            },
        });
        out.push(Candidate {
            family: "bradley_roth",
            kind: RawMaskCandidateKind::BradleyRollingRunsFast {
                window: 127,
                threshold_pct: 18,
            },
            backend: RawMaskCandidateBackend::Rayon,
            visual_kind: RawMaskCandidateKind::BradleyRollingMask {
                window: 127,
                threshold_pct: 18,
            },
        });
        out.push(Candidate {
            family: "sparse_emit",
            kind: RawMaskCandidateKind::SparseThresholdMask { threshold: 96 },
            backend: RawMaskCandidateBackend::Rayon,
            visual_kind: RawMaskCandidateKind::SparseThresholdMask { threshold: 96 },
        });
        out.push(Candidate {
            family: "sparse_emit",
            kind: RawMaskCandidateKind::SparseThresholdRuns { threshold: 96 },
            backend: RawMaskCandidateBackend::Rayon,
            visual_kind: RawMaskCandidateKind::SparseThresholdMask { threshold: 96 },
        });
        out.push(Candidate {
            family: "sparse_emit",
            kind: RawMaskCandidateKind::SparseThresholdChunkRuns {
                threshold: 96,
                chunk_width: 32,
            },
            backend: RawMaskCandidateBackend::Rayon,
            visual_kind: RawMaskCandidateKind::SparseThresholdMask { threshold: 96 },
        });
        out.push(Candidate {
            family: "sparse_emit",
            kind: RawMaskCandidateKind::SparseLocalContrastMask {
                contrast: 24,
                radius: 2,
            },
            backend: RawMaskCandidateBackend::Rayon,
            visual_kind: RawMaskCandidateKind::SparseLocalContrastMask {
                contrast: 24,
                radius: 2,
            },
        });
        out.push(Candidate {
            family: "sparse_emit",
            kind: RawMaskCandidateKind::SparseLocalContrastChunkRuns {
                contrast: 24,
                radius: 2,
                chunk_width: 32,
            },
            backend: RawMaskCandidateBackend::Rayon,
            visual_kind: RawMaskCandidateKind::SparseLocalContrastMask {
                contrast: 24,
                radius: 2,
            },
        });
        out.push(Candidate {
            family: "local_stats",
            kind: RawMaskCandidateKind::LocalStatsNiblackMask {
                window: 45,
                k_milli: -200,
            },
            backend: RawMaskCandidateBackend::Rayon,
            visual_kind: RawMaskCandidateKind::LocalStatsNiblackMask {
                window: 45,
                k_milli: -200,
            },
        });
        out.push(Candidate {
            family: "local_stats",
            kind: RawMaskCandidateKind::LocalStatsNiblackRuns {
                window: 45,
                k_milli: -200,
            },
            backend: RawMaskCandidateBackend::Rayon,
            visual_kind: RawMaskCandidateKind::LocalStatsNiblackMask {
                window: 45,
                k_milli: -200,
            },
        });
        out.push(Candidate {
            family: "local_stats",
            kind: RawMaskCandidateKind::LocalStatsSauvolaMask {
                window: 45,
                k_milli: 340,
                r: 128,
            },
            backend: RawMaskCandidateBackend::Rayon,
            visual_kind: RawMaskCandidateKind::LocalStatsSauvolaMask {
                window: 45,
                k_milli: 340,
                r: 128,
            },
        });
        out.push(Candidate {
            family: "local_stats",
            kind: RawMaskCandidateKind::LocalStatsSauvolaRuns {
                window: 45,
                k_milli: 340,
                r: 128,
            },
            backend: RawMaskCandidateBackend::Rayon,
            visual_kind: RawMaskCandidateKind::LocalStatsSauvolaMask {
                window: 45,
                k_milli: 340,
                r: 128,
            },
        });
        out.push(Candidate {
            family: "morphology",
            kind: RawMaskCandidateKind::MorphContrastMask {
                mode: MorphContrastMode::LocalRange,
                window: 63,
                range_threshold: 32,
                contrast_threshold: 32,
            },
            backend: RawMaskCandidateBackend::Rayon,
            visual_kind: RawMaskCandidateKind::MorphContrastMask {
                mode: MorphContrastMode::LocalRange,
                window: 63,
                range_threshold: 32,
                contrast_threshold: 32,
            },
        });
        out.push(Candidate {
            family: "morphology",
            kind: RawMaskCandidateKind::MorphContrastMask {
                mode: MorphContrastMode::DarkBlackHat,
                window: 45,
                range_threshold: 28,
                contrast_threshold: 24,
            },
            backend: RawMaskCandidateBackend::Rayon,
            visual_kind: RawMaskCandidateKind::MorphContrastMask {
                mode: MorphContrastMode::DarkBlackHat,
                window: 45,
                range_threshold: 28,
                contrast_threshold: 24,
            },
        });
        out.push(Candidate {
            family: "morphology",
            kind: RawMaskCandidateKind::MorphContrastMask {
                mode: MorphContrastMode::BrightTopHat,
                window: 45,
                range_threshold: 28,
                contrast_threshold: 24,
            },
            backend: RawMaskCandidateBackend::Rayon,
            visual_kind: RawMaskCandidateKind::MorphContrastMask {
                mode: MorphContrastMode::BrightTopHat,
                window: 45,
                range_threshold: 28,
                contrast_threshold: 24,
            },
        });
    }
    out
}

#[cfg(any(
    feature = "simd",
    all(feature = "neon", target_arch = "aarch64"),
    all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
))]
fn push_non_scalar_candidate_set(out: &mut Vec<Candidate>, backend: RawMaskCandidateBackend) {
    for (family, kind, visual_kind) in [
        (
            "bradley_roth",
            RawMaskCandidateKind::BradleyRollingMask {
                window: 127,
                threshold_pct: 18,
            },
            RawMaskCandidateKind::BradleyRollingMask {
                window: 127,
                threshold_pct: 18,
            },
        ),
        (
            "bradley_roth",
            RawMaskCandidateKind::BradleyRollingRuns {
                window: 127,
                threshold_pct: 18,
            },
            RawMaskCandidateKind::BradleyRollingMask {
                window: 127,
                threshold_pct: 18,
            },
        ),
        (
            "bradley_roth",
            RawMaskCandidateKind::BradleyRollingRunsFast {
                window: 127,
                threshold_pct: 18,
            },
            RawMaskCandidateKind::BradleyRollingMask {
                window: 127,
                threshold_pct: 18,
            },
        ),
        (
            "sparse_emit",
            RawMaskCandidateKind::SparseThresholdMask { threshold: 96 },
            RawMaskCandidateKind::SparseThresholdMask { threshold: 96 },
        ),
        (
            "sparse_emit",
            RawMaskCandidateKind::SparseThresholdRuns { threshold: 96 },
            RawMaskCandidateKind::SparseThresholdMask { threshold: 96 },
        ),
        (
            "sparse_emit",
            RawMaskCandidateKind::SparseThresholdChunkRuns {
                threshold: 96,
                chunk_width: 16,
            },
            RawMaskCandidateKind::SparseThresholdMask { threshold: 96 },
        ),
        (
            "sparse_emit",
            RawMaskCandidateKind::SparseThresholdChunkRuns {
                threshold: 96,
                chunk_width: 32,
            },
            RawMaskCandidateKind::SparseThresholdMask { threshold: 96 },
        ),
        (
            "sparse_emit",
            RawMaskCandidateKind::SparseThresholdChunkRuns {
                threshold: 96,
                chunk_width: 64,
            },
            RawMaskCandidateKind::SparseThresholdMask { threshold: 96 },
        ),
        (
            "sparse_emit",
            RawMaskCandidateKind::SparseLocalContrastMask {
                contrast: 24,
                radius: 2,
            },
            RawMaskCandidateKind::SparseLocalContrastMask {
                contrast: 24,
                radius: 2,
            },
        ),
        (
            "sparse_emit",
            RawMaskCandidateKind::SparseLocalContrastChunkRuns {
                contrast: 24,
                radius: 2,
                chunk_width: 32,
            },
            RawMaskCandidateKind::SparseLocalContrastMask {
                contrast: 24,
                radius: 2,
            },
        ),
        (
            "local_stats",
            RawMaskCandidateKind::LocalStatsNiblackMask {
                window: 45,
                k_milli: -200,
            },
            RawMaskCandidateKind::LocalStatsNiblackMask {
                window: 45,
                k_milli: -200,
            },
        ),
        (
            "local_stats",
            RawMaskCandidateKind::LocalStatsNiblackRuns {
                window: 45,
                k_milli: -200,
            },
            RawMaskCandidateKind::LocalStatsNiblackMask {
                window: 45,
                k_milli: -200,
            },
        ),
        (
            "local_stats",
            RawMaskCandidateKind::LocalStatsSauvolaMask {
                window: 45,
                k_milli: 340,
                r: 128,
            },
            RawMaskCandidateKind::LocalStatsSauvolaMask {
                window: 45,
                k_milli: 340,
                r: 128,
            },
        ),
        (
            "local_stats",
            RawMaskCandidateKind::LocalStatsSauvolaRuns {
                window: 45,
                k_milli: 340,
                r: 128,
            },
            RawMaskCandidateKind::LocalStatsSauvolaMask {
                window: 45,
                k_milli: 340,
                r: 128,
            },
        ),
    ] {
        out.push(Candidate {
            family,
            kind,
            backend,
            visual_kind,
        });
    }
    push_morphology_candidates(out, backend);
}

#[cfg(any(
    feature = "simd",
    all(feature = "neon", target_arch = "aarch64"),
    all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
))]
fn push_morphology_candidates(out: &mut Vec<Candidate>, backend: RawMaskCandidateBackend) {
    for kind in [
        RawMaskCandidateKind::MorphContrastMask {
            mode: MorphContrastMode::LocalRange,
            window: 63,
            range_threshold: 32,
            contrast_threshold: 32,
        },
        RawMaskCandidateKind::MorphContrastMask {
            mode: MorphContrastMode::DarkBlackHat,
            window: 45,
            range_threshold: 28,
            contrast_threshold: 24,
        },
        RawMaskCandidateKind::MorphContrastMask {
            mode: MorphContrastMode::BrightTopHat,
            window: 45,
            range_threshold: 28,
            contrast_threshold: 24,
        },
    ] {
        out.push(Candidate {
            family: "morphology",
            kind,
            backend,
            visual_kind: kind,
        });
    }
}

fn write_timings(
    args: &Args,
    cases: &[Case],
    candidates: &[Candidate],
) -> Result<(), Box<dyn Error>> {
    let max_pixels = cases.iter().map(Case::pixels).max().unwrap_or(0);
    let mut mask = vec![0u8; max_pixels];
    let mut scratch = RawMaskCandidateScratch::new();
    let mut csv = String::from(
        "family,candidate,backend,implementation,avg_ms,p50_ms,p90_ms,p95_ms,p99_ms,max_ms,avg_active_px,avg_row_runs,checksum\n",
    );
    println!(
        "cases={},repeats={},warmup={},decode_included=false",
        cases.len(),
        args.repeats,
        args.warmup
    );
    println!(
        "| family | candidate | backend | implementation | avg | p50 | p90 | p95 | p99 | max | active px | row runs |"
    );
    println!("|---|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|");
    for candidate in candidates {
        let mut timing = Timing::default();
        for repeat in 0..args.repeats + args.warmup {
            for case in cases {
                let dst = if candidate.kind.emits_mask() {
                    Some(&mut mask[..case.pixels()])
                } else {
                    None
                };
                let start = Instant::now();
                let stats = run_raw_mask_candidate(
                    &case.luma,
                    case.width,
                    case.height,
                    candidate.kind,
                    candidate.backend,
                    &mut scratch,
                    dst,
                );
                let elapsed = start.elapsed().as_secs_f64() * 1000.0;
                if repeat >= args.warmup {
                    timing.samples.push(elapsed);
                    timing.checksum = timing.checksum.wrapping_add(stats.checksum);
                    timing.active_pixels += stats.active_pixels as u128;
                    timing.row_runs += stats.row_runs as u128;
                }
            }
        }
        let summary = summarize(&timing.samples);
        let denom = timing.samples.len().max(1) as f64;
        let name = candidate.kind.name();
        let implementation =
            raw_mask_candidate_implementation(candidate.kind, candidate.backend).name();
        println!(
            "| {} | {} | {} | {} | {:.4} | {:.4} | {:.4} | {:.4} | {:.4} | {:.4} | {:.1} | {:.1} |",
            candidate.family,
            name,
            candidate.backend.name(),
            implementation,
            summary.avg,
            summary.p50,
            summary.p90,
            summary.p95,
            summary.p99,
            summary.max,
            timing.active_pixels as f64 / denom,
            timing.row_runs as f64 / denom,
        );
        csv.push_str(&format!(
            "{},{},{},{},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.3},{:.3},{}\n",
            candidate.family,
            name,
            candidate.backend.name(),
            implementation,
            summary.avg,
            summary.p50,
            summary.p90,
            summary.p95,
            summary.p99,
            summary.max,
            timing.active_pixels as f64 / denom,
            timing.row_runs as f64 / denom,
            timing.checksum,
        ));
    }

    let fastedge_column = fastedge_visual_column();
    let mut fastedge_scratch = FastedgeVisualScratch::default();
    let mut tilemean_scratch = TileMeanVisualScratch::default();
    let mut timing = Timing::default();
    for repeat in 0..args.repeats + args.warmup {
        for case in cases {
            let start = Instant::now();
            let stats = run_visual_column_into_mask(
                case,
                fastedge_column,
                &mut scratch,
                &mut fastedge_scratch,
                &mut tilemean_scratch,
                &mut mask[..case.pixels()],
            )?;
            let elapsed = start.elapsed().as_secs_f64() * 1000.0;
            if repeat >= args.warmup {
                timing.samples.push(elapsed);
                timing.checksum = timing.checksum.wrapping_add(stats.checksum);
                timing.active_pixels += stats.active_pixels as u128;
                timing.row_runs += stats.row_runs as u128;
            }
        }
    }
    let summary = summarize(&timing.samples);
    let denom = timing.samples.len().max(1) as f64;
    println!(
        "| {} | {} | {} | {} | {:.4} | {:.4} | {:.4} | {:.4} | {:.4} | {:.4} | {:.1} | {:.1} |",
        fastedge_column.family(),
        fastedge_column.source_name(),
        fastedge_column.source_backend(),
        fastedge_column.source_implementation(),
        summary.avg,
        summary.p50,
        summary.p90,
        summary.p95,
        summary.p99,
        summary.max,
        timing.active_pixels as f64 / denom,
        timing.row_runs as f64 / denom,
    );
    csv.push_str(&format!(
        "{},{},{},{},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.3},{:.3},{}\n",
        fastedge_column.family(),
        fastedge_column.source_name(),
        fastedge_column.source_backend(),
        fastedge_column.source_implementation(),
        summary.avg,
        summary.p50,
        summary.p90,
        summary.p95,
        summary.p99,
        summary.max,
        timing.active_pixels as f64 / denom,
        timing.row_runs as f64 / denom,
        timing.checksum,
    ));

    let mut file = File::create(args.out_dir.join("timings.csv"))?;
    file.write_all(csv.as_bytes())?;
    Ok(())
}

fn write_visual_timings(
    args: &Args,
    cases: &[Case],
    columns: &[VisualColumn],
    file_name: &str,
) -> Result<(), Box<dyn Error>> {
    let max_pixels = cases.iter().map(Case::pixels).max().unwrap_or(0);
    let mut mask = vec![0u8; max_pixels];
    let mut raw_scratch = RawMaskCandidateScratch::new();
    let mut fastedge_scratch = FastedgeVisualScratch::default();
    let mut tilemean_scratch = TileMeanVisualScratch::default();
    let mut csv = String::from(
        "family,candidate,backend,implementation,avg_ms,p50_ms,p90_ms,p95_ms,p99_ms,max_ms,avg_active_px,avg_row_runs,checksum\n",
    );
    for column in columns {
        let mut timing = Timing::default();
        for repeat in 0..args.repeats + args.warmup {
            for case in cases {
                let start = Instant::now();
                let stats = run_visual_column_into_mask(
                    case,
                    *column,
                    &mut raw_scratch,
                    &mut fastedge_scratch,
                    &mut tilemean_scratch,
                    &mut mask[..case.pixels()],
                )?;
                let elapsed = start.elapsed().as_secs_f64() * 1000.0;
                if repeat >= args.warmup {
                    timing.samples.push(elapsed);
                    timing.checksum = timing.checksum.wrapping_add(stats.checksum);
                    timing.active_pixels += stats.active_pixels as u128;
                    timing.row_runs += stats.row_runs as u128;
                }
            }
        }
        let summary = summarize(&timing.samples);
        let denom = timing.samples.len().max(1) as f64;
        csv.push_str(&format!(
            "{},{},{},{},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.3},{:.3},{}\n",
            column.family(),
            column.source_name(),
            column.source_backend(),
            column.source_implementation(),
            summary.avg,
            summary.p50,
            summary.p90,
            summary.p95,
            summary.p99,
            summary.max,
            timing.active_pixels as f64 / denom,
            timing.row_runs as f64 / denom,
            timing.checksum,
        ));
    }
    let mut file = File::create(args.out_dir.join(file_name))?;
    file.write_all(csv.as_bytes())?;
    Ok(())
}

fn write_visual_producer_timings(
    args: &Args,
    cases: &[Case],
    columns: &[VisualColumn],
    file_name: &str,
) -> Result<(), Box<dyn Error>> {
    let max_pixels = cases.iter().map(Case::pixels).max().unwrap_or(0);
    let mut mask = vec![0u8; max_pixels];
    let mut raw_scratch = RawMaskCandidateScratch::new();
    let mut fastedge_scratch = FastedgeVisualScratch::default();
    let mut tilemean_scratch = TileMeanVisualScratch::default();
    let mut csv = String::from(
        "family,candidate,backend,implementation,producer_output,timing_scope,avg_ms,p50_ms,p90_ms,p95_ms,p99_ms,max_ms,guard\n",
    );
    for column in columns {
        let mut samples = Vec::new();
        let mut guard = 0u64;
        let (producer_output, timing_scope) = producer_output_and_scope(*column);
        for repeat in 0..args.repeats + args.warmup {
            for case in cases {
                let start = Instant::now();
                let sample_guard = run_visual_column_producer_only(
                    case,
                    *column,
                    &mut raw_scratch,
                    &mut fastedge_scratch,
                    &mut tilemean_scratch,
                    &mut mask[..case.pixels()],
                )?;
                let elapsed = start.elapsed().as_secs_f64() * 1000.0;
                black_box(sample_guard);
                if repeat >= args.warmup {
                    samples.push(elapsed);
                    guard = guard.wrapping_add(sample_guard);
                }
            }
        }
        let summary = summarize(&samples);
        csv.push_str(&format!(
            "{},{},{},{},{},{},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{}\n",
            column.family(),
            column.source_name(),
            column.source_backend(),
            column.source_implementation(),
            producer_output,
            timing_scope,
            summary.avg,
            summary.p50,
            summary.p90,
            summary.p95,
            summary.p99,
            summary.max,
            guard,
        ));
    }
    let mut file = File::create(args.out_dir.join(file_name))?;
    file.write_all(csv.as_bytes())?;
    Ok(())
}

fn write_tilemean_overhead_timings(
    args: &Args,
    cases: &[Case],
    columns: &[VisualColumn],
    file_name: &str,
) -> Result<(), Box<dyn Error>> {
    let mut csv =
        String::from("candidate,substage,avg_ms,p50_ms,p90_ms,p95_ms,p99_ms,max_ms,guard\n");
    for column in columns {
        let VisualColumn::TileMean {
            tile,
            radius,
            threshold,
            min_range,
        } = *column
        else {
            continue;
        };
        let name = column.source_name();
        let config = TileMeanMaskConfig {
            tile,
            radius,
            threshold,
            min_range,
        };
        let (summary, guard) = time_tilemean_alloc_only(args, cases, config);
        csv.push_str(&format!(
            "{},alloc_tile_buffers,{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{}\n",
            name,
            summary.avg,
            summary.p50,
            summary.p90,
            summary.p95,
            summary.p99,
            summary.max,
            guard,
        ));
        let (summary, guard) = time_tilemean_clear_only(args, cases)?;
        csv.push_str(&format!(
            "{},clear_mask_frame,{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{}\n",
            name,
            summary.avg,
            summary.p50,
            summary.p90,
            summary.p95,
            summary.p99,
            summary.max,
            guard,
        ));
    }
    let mut file = File::create(args.out_dir.join(file_name))?;
    file.write_all(csv.as_bytes())?;
    Ok(())
}

fn time_tilemean_alloc_only(
    args: &Args,
    cases: &[Case],
    config: TileMeanMaskConfig,
) -> (Summary, u64) {
    let mut samples = Vec::new();
    let mut guard = 0u64;
    for repeat in 0..args.repeats + args.warmup {
        for case in cases {
            let start = Instant::now();
            let tile = config.tile.max(1);
            let tile_width = case.width.div_ceil(tile);
            let tile_height = case.height.div_ceil(tile);
            let len = tile_width.saturating_mul(tile_height);
            let means = vec![0u32; len];
            let backgrounds = vec![0u32; len];
            let ranges = vec![0u8; len];
            let sample_guard = means.len() as u64
                ^ ((backgrounds.len() as u64) << 21)
                ^ ((ranges.len() as u64) << 42);
            black_box((&means, &backgrounds, &ranges));
            let elapsed = start.elapsed().as_secs_f64() * 1000.0;
            if repeat >= args.warmup {
                samples.push(elapsed);
                guard = guard.wrapping_add(sample_guard);
            }
        }
    }
    (summarize(&samples), guard)
}

fn time_tilemean_clear_only(args: &Args, cases: &[Case]) -> Result<(Summary, u64), Box<dyn Error>> {
    let mut samples = Vec::new();
    let mut scratch = TileMeanVisualScratch::default();
    let mut guard = 0u64;
    for repeat in 0..args.repeats + args.warmup {
        for case in cases {
            ensure_tilemean_frame(&mut scratch, case.width, case.height)?;
            let frame = scratch
                .frame
                .as_mut()
                .ok_or("tile-mean frame unavailable")?;
            let start = Instant::now();
            let sample_guard = clear_mask_frame_for_timing(frame, case.width, case.height)?;
            let elapsed = start.elapsed().as_secs_f64() * 1000.0;
            black_box(sample_guard);
            if repeat >= args.warmup {
                samples.push(elapsed);
                guard = guard.wrapping_add(sample_guard);
            }
        }
    }
    Ok((summarize(&samples), guard))
}

fn clear_mask_frame_for_timing(
    frame: &mut MaskFrame,
    width: usize,
    height: usize,
) -> Result<u64, Box<dyn Error>> {
    let mut planes = frame.as_frame_mut().planes_mut();
    let plane = planes
        .get_mut(0)
        .ok_or("destination mask has no writable plane")?;
    let stride = plane.stride();
    let data = plane.data();
    if stride == width {
        data[..width.saturating_mul(height)].fill(0);
    } else {
        for y in 0..height {
            data[y * stride..y * stride + width].fill(0);
        }
    }
    Ok((width as u64) ^ ((height as u64) << 32) ^ sample_bytes(&data[..width.min(data.len())]))
}

fn producer_output_and_scope(column: VisualColumn) -> (&'static str, &'static str) {
    match column {
        VisualColumn::FastedgeCellGrid { .. } => ("byte_mask_vec", "producer_only_no_stats"),
        VisualColumn::TileMean { .. } => ("mask_frame_byte_mask", "producer_only_no_stats"),
        VisualColumn::Raw { .. } => ("byte_mask_or_runs", "producer_api_includes_inline_stats"),
    }
}

fn run_visual_column_producer_only(
    case: &Case,
    column: VisualColumn,
    raw_scratch: &mut RawMaskCandidateScratch,
    fastedge_scratch: &mut FastedgeVisualScratch,
    tilemean_scratch: &mut TileMeanVisualScratch,
    mask: &mut [u8],
) -> Result<u64, Box<dyn Error>> {
    match column {
        VisualColumn::Raw {
            visual_kind,
            visual_backend,
            ..
        } => {
            let dst = if visual_kind.emits_mask() {
                Some(mask)
            } else {
                None
            };
            let stats = run_raw_mask_candidate(
                &case.luma,
                case.width,
                case.height,
                visual_kind,
                visual_backend,
                raw_scratch,
                dst,
            );
            Ok(stats.checksum)
        }
        VisualColumn::FastedgeCellGrid {
            threshold,
            min_range,
        } => run_fastedge_cellgrid_mask_producer_only(
            &case.luma,
            case.width,
            case.height,
            threshold,
            min_range,
            fastedge_scratch,
        ),
        VisualColumn::TileMean {
            tile,
            radius,
            threshold,
            min_range,
        } => run_tilemean_mask_producer_only(
            &case.luma,
            case.width,
            case.height,
            TileMeanMaskConfig {
                tile,
                radius,
                threshold,
                min_range,
            },
            tilemean_scratch,
        ),
    }
}

fn write_backend_support(args: &Args, candidates: &[Candidate]) -> Result<(), Box<dyn Error>> {
    let mut rows = String::from("family,candidate,visual_candidate,backend,implementation,timed\n");
    let mut seen = Vec::<(&'static str, RawMaskCandidateKind, RawMaskCandidateKind)>::new();
    for candidate in candidates {
        let key = (candidate.family, candidate.kind, candidate.visual_kind);
        if seen.contains(&key) {
            continue;
        }
        seen.push(key);
        for backend in available_backends() {
            let timed = candidates
                .iter()
                .any(|timed| timed.kind == candidate.kind && timed.backend == backend);
            rows.push_str(&format!(
                "{},{},{},{},{},{}\n",
                candidate.family,
                candidate.kind.name(),
                candidate.visual_kind.name(),
                backend.name(),
                raw_mask_candidate_implementation(candidate.kind, backend).name(),
                timed,
            ));
        }
    }
    let mut file = File::create(args.out_dir.join("backend_support.csv"))?;
    file.write_all(rows.as_bytes())?;
    Ok(())
}

fn available_backends() -> Vec<RawMaskCandidateBackend> {
    #[allow(unused_mut)]
    let mut out = vec![RawMaskCandidateBackend::Scalar];
    #[cfg(feature = "simd")]
    out.push(RawMaskCandidateBackend::Simd);
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    out.push(RawMaskCandidateBackend::Neon);
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    out.push(RawMaskCandidateBackend::X86);
    #[cfg(feature = "rayon")]
    out.push(RawMaskCandidateBackend::Rayon);
    out
}

fn write_case_order(args: &Args, cases: &[Case]) -> Result<(), Box<dyn Error>> {
    let mut out = String::from("row,label,width,height\n");
    for (idx, case) in cases.iter().enumerate() {
        out.push_str(&format!(
            "{},{},{},{}\n",
            idx, case.label, case.width, case.height
        ));
    }
    let mut file = File::create(args.out_dir.join("case_order.csv"))?;
    file.write_all(out.as_bytes())?;
    Ok(())
}

#[derive(Default)]
struct QualityTotals {
    intersection: u128,
    union: u128,
    predicted: u128,
    golden: u128,
    missing: usize,
}

fn write_quality(
    args: &Args,
    cases: &[Case],
    candidates: &[Candidate],
    golden_dir: &Path,
) -> Result<(), Box<dyn Error>> {
    let max_pixels = cases.iter().map(Case::pixels).max().unwrap_or(0);
    let mut mask = vec![0u8; max_pixels];
    let mut scratch = RawMaskCandidateScratch::new();
    let mut csv = String::from(
        "family,candidate,backend,implementation,visual_candidate,visual_backend,visual_implementation,iou,precision,recall,f1,intersection,union,predicted,golden,missing_goldens\n",
    );
    println!(
        "| family | candidate | backend | implementation | visual candidate | visual backend | visual implementation | IoU | precision | recall | F1 | missing goldens |"
    );
    println!("|---|---|---|---|---|---|---|---:|---:|---:|---:|---:|");
    for candidate in candidates {
        let mut totals = QualityTotals::default();
        for case in cases {
            let golden_path = golden_dir.join(format!("{}_solid.png", case.label));
            let Ok(golden) = image::open(&golden_path) else {
                totals.missing += 1;
                continue;
            };
            let golden = golden.to_luma8();
            if golden.width() as usize != case.width || golden.height() as usize != case.height {
                totals.missing += 1;
                continue;
            }
            run_raw_mask_candidate(
                &case.luma,
                case.width,
                case.height,
                candidate.visual_kind,
                candidate.backend,
                &mut scratch,
                Some(&mut mask[..case.pixels()]),
            );
            accumulate_quality(&mask[..case.pixels()], golden.as_raw(), &mut totals);
        }
        let iou = ratio(totals.intersection, totals.union);
        let precision = ratio(totals.intersection, totals.predicted);
        let recall = ratio(totals.intersection, totals.golden);
        let f1 = if precision + recall > 0.0 {
            2.0 * precision * recall / (precision + recall)
        } else {
            0.0
        };
        let name = candidate.kind.name();
        let implementation =
            raw_mask_candidate_implementation(candidate.kind, candidate.backend).name();
        let visual_name = candidate.visual_kind.name();
        let visual_implementation =
            raw_mask_candidate_implementation(candidate.visual_kind, candidate.backend).name();
        println!(
            "| {} | {} | {} | {} | {} | {} | {} | {:.4} | {:.4} | {:.4} | {:.4} | {} |",
            candidate.family,
            name,
            candidate.backend.name(),
            implementation,
            visual_name,
            candidate.backend.name(),
            visual_implementation,
            iou,
            precision,
            recall,
            f1,
            totals.missing,
        );
        csv.push_str(&format!(
            "{},{},{},{},{},{},{},{:.6},{:.6},{:.6},{:.6},{},{},{},{},{}\n",
            candidate.family,
            name,
            candidate.backend.name(),
            implementation,
            visual_name,
            candidate.backend.name(),
            visual_implementation,
            iou,
            precision,
            recall,
            f1,
            totals.intersection,
            totals.union,
            totals.predicted,
            totals.golden,
            totals.missing,
        ));
    }
    let mut file = File::create(args.out_dir.join("quality.csv"))?;
    file.write_all(csv.as_bytes())?;
    Ok(())
}

fn accumulate_quality(mask: &[u8], golden: &[u8], totals: &mut QualityTotals) {
    for (pred, gold) in mask.iter().zip(golden) {
        let pred = *pred != 0;
        let gold = *gold != 0;
        totals.intersection += u128::from(pred && gold);
        totals.union += u128::from(pred || gold);
        totals.predicted += u128::from(pred);
        totals.golden += u128::from(gold);
    }
}

fn ratio(num: u128, den: u128) -> f64 {
    if den == 0 {
        0.0
    } else {
        num as f64 / den as f64
    }
}

fn write_sheet(
    args: &Args,
    cases: &[Case],
    candidates: &[Candidate],
) -> Result<(), Box<dyn Error>> {
    let visual_columns = select_visual_columns(candidates);
    write_visual_columns(args, "visual_columns.csv", &visual_columns)?;
    render_sheet(
        args,
        cases,
        &visual_columns,
        "mask_candidate_sheet.png",
        "sheet",
    )?;

    let all_columns = all_visual_columns(candidates);
    write_visual_columns(args, "visual_columns_all.csv", &all_columns)?;
    render_sheet(
        args,
        cases,
        &all_columns,
        "mask_candidate_all_sheet.png",
        "all_sheet",
    )?;

    let filtered_columns = filtered_visual_columns(args, cases, candidates, 0.50, 0.95)?;
    write_visual_columns(args, "visual_columns_filtered.csv", &filtered_columns)?;
    write_visual_timings(args, cases, &filtered_columns, "survivor_timings.csv")?;
    write_visual_producer_timings(
        args,
        cases,
        &filtered_columns,
        "survivor_producer_timings.csv",
    )?;
    write_tilemean_overhead_timings(
        args,
        cases,
        &filtered_columns,
        "tilemean_overhead_timings.csv",
    )?;
    render_sheet(
        args,
        cases,
        &filtered_columns,
        "mask_candidate_filtered_sheet.png",
        "filtered_sheet",
    )?;
    Ok(())
}

fn render_sheet(
    args: &Args,
    cases: &[Case],
    visual_columns: &[VisualColumn],
    file_name: &str,
    label: &str,
) -> Result<(), Box<dyn Error>> {
    let columns = visual_columns.len() + 1;
    let header_height = label_header_height(args.cell_width);
    let row_heights: Vec<u32> = cases
        .iter()
        .map(|case| scaled_height(case.width as u32, case.height as u32, args.cell_width))
        .collect();
    let sheet_width = args.cell_width.saturating_mul(columns as u32);
    let sheet_height = header_height.saturating_add(row_heights.iter().copied().sum::<u32>());
    let mut sheet = GrayImage::from_pixel(sheet_width, sheet_height, Luma([0u8]));
    draw_column_labels(&mut sheet, args.cell_width, header_height, visual_columns);
    let max_pixels = cases.iter().map(Case::pixels).max().unwrap_or(0);
    let mut mask = vec![0u8; max_pixels];
    let mut raw_scratch = RawMaskCandidateScratch::new();
    let mut fastedge_scratch = FastedgeVisualScratch::default();
    let mut tilemean_scratch = TileMeanVisualScratch::default();
    let mut y_offset = header_height;
    for (case, row_height) in cases.iter().zip(row_heights.iter().copied()) {
        let input = GrayImage::from_raw(case.width as u32, case.height as u32, case.luma.clone())
            .ok_or("invalid input image dimensions")?;
        paste_scaled(&mut sheet, &input, 0, y_offset, args.cell_width, row_height);
        for (idx, column) in visual_columns.iter().enumerate() {
            run_visual_column_into_mask(
                case,
                *column,
                &mut raw_scratch,
                &mut fastedge_scratch,
                &mut tilemean_scratch,
                &mut mask[..case.pixels()],
            )?;
            let mask_image = ImageBuffer::from_raw(
                case.width as u32,
                case.height as u32,
                mask[..case.pixels()].to_vec(),
            )
            .ok_or("invalid mask image dimensions")?;
            paste_scaled(
                &mut sheet,
                &mask_image,
                args.cell_width.saturating_mul((idx + 1) as u32),
                y_offset,
                args.cell_width,
                row_height,
            );
        }
        y_offset += row_height;
    }
    let path = args.out_dir.join(file_name);
    sheet.save(&path)?;
    println!("{label}={}", path.display());
    Ok(())
}

fn all_visual_columns(candidates: &[Candidate]) -> Vec<VisualColumn> {
    let mut out = vec![fastedge_visual_column()];
    let mut seen = vec![fastedge_visual_column().dedupe_key()];
    for column in tile_mean_visual_columns() {
        seen.push(column.dedupe_key());
        out.push(column);
    }
    for candidate in candidates {
        let column = raw_visual_column(candidate);
        let key = column.dedupe_key();
        if seen.contains(&key) {
            continue;
        }
        seen.push(key);
        out.push(column);
    }
    out
}

fn filtered_visual_columns(
    args: &Args,
    cases: &[Case],
    candidates: &[Candidate],
    max_white_ratio: f64,
    max_black_ratio: f64,
) -> Result<Vec<VisualColumn>, Box<dyn Error>> {
    let columns = all_visual_columns(candidates);
    let max_pixels = cases.iter().map(Case::pixels).max().unwrap_or(0);
    let mut mask = vec![0u8; max_pixels];
    let mut raw_scratch = RawMaskCandidateScratch::new();
    let mut fastedge_scratch = FastedgeVisualScratch::default();
    let mut tilemean_scratch = TileMeanVisualScratch::default();
    let mut kept = Vec::new();
    let mut csv = String::from(
        "column,family,source_candidate,source_backend,source_implementation,visual_candidate,visual_backend,visual_implementation,max_frame_white_ratio,max_frame_black_ratio,kept\n",
    );
    csv.push_str("0,input,input,raw,native,input,raw,native,0.000000,0.000000,true\n");

    for (idx, column) in columns.iter().enumerate() {
        let mut max_frame_white_ratio = 0.0f64;
        let mut max_frame_black_ratio = 0.0f64;
        for case in cases {
            run_visual_column_into_mask(
                case,
                *column,
                &mut raw_scratch,
                &mut fastedge_scratch,
                &mut tilemean_scratch,
                &mut mask[..case.pixels()],
            )?;
            let active = count_active_pixels(&mask[..case.pixels()]) as u128;
            let pixels = case.pixels() as u128;
            let white_ratio = ratio(active, pixels);
            max_frame_white_ratio = max_frame_white_ratio.max(white_ratio);
            max_frame_black_ratio = max_frame_black_ratio.max(1.0 - white_ratio);
        }
        let is_baseline = matches!(column, VisualColumn::FastedgeCellGrid { .. });
        let is_kept = is_baseline
            || (max_frame_white_ratio < max_white_ratio && max_frame_black_ratio < max_black_ratio);
        csv.push_str(&format!(
            "{},{},{},{},{},{},{},{},{:.6},{:.6},{}\n",
            idx + 1,
            column.family(),
            column.source_name(),
            column.source_backend(),
            column.source_implementation(),
            column.visual_name(),
            column.visual_backend(),
            column.visual_implementation(),
            max_frame_white_ratio,
            max_frame_black_ratio,
            is_kept,
        ));
        if is_kept {
            kept.push(*column);
        }
    }

    let mut file = File::create(args.out_dir.join("visual_filter_report.csv"))?;
    file.write_all(csv.as_bytes())?;
    Ok(kept)
}

fn count_active_pixels(mask: &[u8]) -> u64 {
    mask.iter().filter(|value| **value != 0).count() as u64
}

fn select_visual_columns(candidates: &[Candidate]) -> Vec<VisualColumn> {
    let mut out = vec![fastedge_visual_column()];
    out.extend(tile_mean_visual_columns());
    push_visual_column(
        &mut out,
        candidates,
        "bradley_roth",
        RawMaskCandidateKind::BradleyRollingRunsFast {
            window: 127,
            threshold_pct: 18,
        },
        preferred_backend_order(),
    );
    push_visual_column(
        &mut out,
        candidates,
        "sparse_emit",
        RawMaskCandidateKind::SparseThresholdMask { threshold: 96 },
        preferred_backend_order(),
    );
    push_visual_column(
        &mut out,
        candidates,
        "local_stats",
        RawMaskCandidateKind::LocalStatsSauvolaMask {
            window: 45,
            k_milli: 340,
            r: 128,
        },
        preferred_backend_order(),
    );
    push_visual_column(
        &mut out,
        candidates,
        "morphology",
        RawMaskCandidateKind::MorphContrastMask {
            mode: MorphContrastMode::DarkBlackHat,
            window: 45,
            range_threshold: 28,
            contrast_threshold: 24,
        },
        preferred_backend_order(),
    );
    out
}

fn push_visual_column(
    out: &mut Vec<VisualColumn>,
    candidates: &[Candidate],
    family: &'static str,
    kind: RawMaskCandidateKind,
    backend_order: Vec<RawMaskCandidateBackend>,
) {
    for backend in backend_order {
        if let Some(candidate) = candidates.iter().find(|candidate| {
            candidate.family == family && candidate.kind == kind && candidate.backend == backend
        }) {
            out.push(raw_visual_column(candidate));
            return;
        }
    }
}

#[allow(clippy::vec_init_then_push)] // cfg-selected backend list
fn preferred_backend_order() -> Vec<RawMaskCandidateBackend> {
    #[allow(unused_mut)]
    let mut out = Vec::new();
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    out.push(RawMaskCandidateBackend::Neon);
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    out.push(RawMaskCandidateBackend::X86);
    #[cfg(feature = "rayon")]
    out.push(RawMaskCandidateBackend::Rayon);
    #[cfg(feature = "simd")]
    out.push(RawMaskCandidateBackend::Simd);
    out.push(RawMaskCandidateBackend::Scalar);
    out
}

fn write_visual_columns(
    args: &Args,
    file_name: &str,
    columns: &[VisualColumn],
) -> Result<(), Box<dyn Error>> {
    let mut rows = String::from(
        "column,family,source_candidate,source_backend,source_implementation,visual_candidate,visual_backend,visual_implementation\n",
    );
    rows.push_str("0,input,input,raw,native,input,raw,native\n");
    for (idx, column) in columns.iter().enumerate() {
        rows.push_str(&format!(
            "{},{},{},{},{},{},{},{}\n",
            idx + 1,
            column.family(),
            column.source_name(),
            column.source_backend(),
            column.source_implementation(),
            column.visual_name(),
            column.visual_backend(),
            column.visual_implementation(),
        ));
    }
    let mut file = File::create(args.out_dir.join(file_name))?;
    file.write_all(rows.as_bytes())?;
    Ok(())
}

fn label_header_height(cell_width: u32) -> u32 {
    if cell_width >= 160 { 70 } else { 48 }
}

fn draw_column_labels(
    sheet: &mut GrayImage,
    cell_width: u32,
    header_height: u32,
    columns: &[VisualColumn],
) {
    for column_idx in 0..=columns.len() {
        let x_offset = cell_width.saturating_mul(column_idx as u32);
        for y in 0..header_height {
            for x in 0..cell_width {
                sheet.put_pixel(x_offset + x, y, Luma([28u8]));
            }
        }
        let label_lines = if column_idx == 0 {
            vec!["00 INPUT".to_string(), "RAW IMAGE".to_string()]
        } else {
            column_label(column_idx, columns[column_idx - 1])
        };
        draw_label_lines(sheet, x_offset, cell_width, &label_lines);
    }
}

fn column_label(column_idx: usize, column: VisualColumn) -> Vec<String> {
    vec![
        format!(
            "{column_idx:02} {} {}",
            compact_family(column.family()),
            column.visual_backend()
        ),
        compact_kind_name(&column.visual_name()),
        format!("SRC {}", compact_kind_name(&column.source_name())),
    ]
}

fn compact_family(family: &str) -> &'static str {
    match family {
        "bradley_roth" => "BRADLEY",
        "sparse_emit" => "SPARSE",
        "local_stats" => "LSTATS",
        "morphology" => "MORPH",
        "fastedge" => "FASTEDGE",
        "tile_mean" => "TILEMEAN",
        _ => "MASK",
    }
}

fn compact_kind_name(name: &str) -> String {
    name.replace("sparse_threshold_", "THRESH_")
        .replace("sparse_local_contrast_", "LCON_")
        .replace("local_stats_", "")
        .replace("bradley_rolling_", "ROLL_")
        .replace("fastedge_cellgrid_", "CELLGRID_")
        .replace("morph_", "")
        .replace("_mask", "_M")
        .replace("_runs_fast", "_RF")
        .replace("_runs", "_R")
        .replace("_chunk", "_C")
        .replace('_', " ")
        .to_uppercase()
}

fn draw_label_lines(sheet: &mut GrayImage, x_offset: u32, cell_width: u32, lines: &[String]) {
    let scale = if cell_width >= 160 { 2 } else { 1 };
    let char_width = 6 * scale;
    let max_chars = ((cell_width.saturating_sub(8)) / char_width).max(1) as usize;
    let mut y = 6u32;
    for line in lines {
        let text = truncate_chars(line, max_chars);
        draw_text(sheet, x_offset + 5, y, &text, scale, 235);
        y += 9 * scale;
    }
}

fn truncate_chars(text: &str, max_chars: usize) -> String {
    let mut out = String::new();
    for ch in text.chars().take(max_chars) {
        out.push(ch);
    }
    out
}

fn draw_text(sheet: &mut GrayImage, x: u32, y: u32, text: &str, scale: u32, value: u8) {
    let mut cursor = x;
    for ch in text.chars() {
        draw_char(sheet, cursor, y, ch, scale, value);
        cursor += 6 * scale;
    }
}

fn draw_char(sheet: &mut GrayImage, x: u32, y: u32, ch: char, scale: u32, value: u8) {
    let glyph = glyph_5x7(ch);
    for (row_idx, row) in glyph.iter().enumerate() {
        for col_idx in 0..5 {
            if (row >> (4 - col_idx)) & 1 == 0 {
                continue;
            }
            let px = x + col_idx * scale;
            let py = y + row_idx as u32 * scale;
            for sy in 0..scale {
                for sx in 0..scale {
                    if px + sx < sheet.width() && py + sy < sheet.height() {
                        sheet.put_pixel(px + sx, py + sy, Luma([value]));
                    }
                }
            }
        }
    }
}

fn glyph_5x7(ch: char) -> [u32; 7] {
    match ch {
        '0' => [
            0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110,
        ],
        '1' => [
            0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        '2' => [
            0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111,
        ],
        '3' => [
            0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        '4' => [
            0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010,
        ],
        '5' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b00001, 0b00001, 0b11110,
        ],
        '6' => [
            0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110,
        ],
        '7' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000,
        ],
        '8' => [
            0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110,
        ],
        '9' => [
            0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100,
        ],
        'A' => [
            0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        'B' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110,
        ],
        'C' => [
            0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110,
        ],
        'D' => [
            0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110,
        ],
        'E' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111,
        ],
        'F' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
        'G' => [
            0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110,
        ],
        'H' => [
            0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        'I' => [
            0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        'J' => [
            0b00001, 0b00001, 0b00001, 0b00001, 0b10001, 0b10001, 0b01110,
        ],
        'K' => [
            0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001,
        ],
        'L' => [
            0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111,
        ],
        'M' => [
            0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001,
        ],
        'N' => [
            0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001,
        ],
        'O' => [
            0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'P' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
        'Q' => [
            0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101,
        ],
        'R' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001,
        ],
        'S' => [
            0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        'T' => [
            0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
        'U' => [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'V' => [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100,
        ],
        'W' => [
            0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b10101, 0b01010,
        ],
        'X' => [
            0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001,
        ],
        'Y' => [
            0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
        'Z' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111,
        ],
        '-' => [
            0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000,
        ],
        '_' => [
            0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b11111,
        ],
        ' ' => [0; 7],
        _ => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b00100, 0b00000, 0b00100,
        ],
    }
}

fn paste_scaled(
    sheet: &mut GrayImage,
    image: &GrayImage,
    x_offset: u32,
    y_offset: u32,
    width: u32,
    height: u32,
) {
    let scaled = image::imageops::resize(image, width, height, FilterType::Nearest);
    for y in 0..height {
        for x in 0..width {
            sheet.put_pixel(x_offset + x, y_offset + y, *scaled.get_pixel(x, y));
        }
    }
}

fn scaled_height(width: u32, height: u32, cell_width: u32) -> u32 {
    (((height as u64) * (cell_width as u64) + (width as u64 / 2)) / width as u64)
        .max(1)
        .min(u32::MAX as u64) as u32
}

#[derive(Clone, Copy, Debug, Default)]
struct Summary {
    avg: f64,
    p50: f64,
    p90: f64,
    p95: f64,
    p99: f64,
    max: f64,
}

fn summarize(samples: &[f64]) -> Summary {
    if samples.is_empty() {
        return Summary::default();
    }
    let mut sorted = samples.to_vec();
    sorted.sort_by(f64::total_cmp);
    let avg = sorted.iter().sum::<f64>() / sorted.len() as f64;
    Summary {
        avg,
        p50: percentile(&sorted, 50.0),
        p90: percentile(&sorted, 90.0),
        p95: percentile(&sorted, 95.0),
        p99: percentile(&sorted, 99.0),
        max: *sorted.last().unwrap_or(&0.0),
    }
}

fn percentile(sorted: &[f64], pct: f64) -> f64 {
    let rank = ((pct / 100.0) * (sorted.len().saturating_sub(1) as f64)).ceil() as usize;
    sorted[rank.min(sorted.len() - 1)]
}

impl Args {
    fn parse() -> Result<Self, Box<dyn Error>> {
        let mut manifest = None;
        let mut input_dir = None;
        let mut out_dir = PathBuf::from("target/mask_candidate_suite");
        let mut golden_dir = None;
        let mut repeats = 10usize;
        let mut warmup = 2usize;
        let mut cell_width = 320u32;
        let mut survivor_producer_only = false;
        let mut iter = std::env::args_os().skip(1);
        while let Some(arg) = iter.next() {
            match arg.to_string_lossy().as_ref() {
                "--manifest" => manifest = Some(PathBuf::from(required(&mut iter, "--manifest")?)),
                "--input-dir" => {
                    input_dir = Some(PathBuf::from(required(&mut iter, "--input-dir")?))
                }
                "--out-dir" => out_dir = PathBuf::from(required(&mut iter, "--out-dir")?),
                "--golden-dir" => {
                    golden_dir = Some(PathBuf::from(required(&mut iter, "--golden-dir")?))
                }
                "--repeats" => repeats = required_string(&mut iter, "--repeats")?.parse()?,
                "--warmup" => warmup = required_string(&mut iter, "--warmup")?.parse()?,
                "--cell-width" => {
                    cell_width = required_string(&mut iter, "--cell-width")?.parse()?
                }
                "--survivor-producer-only" => survivor_producer_only = true,
                "-h" | "--help" => {
                    println!(
                        "usage: mask_candidate_suite --manifest manifest.csv --input-dir stills --out-dir target/mask_candidate_suite [--repeats N] [--warmup N] [--cell-width PX] [--survivor-producer-only]"
                    );
                    std::process::exit(0);
                }
                other => return Err(format!("unknown argument: {other}").into()),
            }
        }
        Ok(Self {
            manifest: manifest.ok_or("--manifest is required")?,
            input_dir: input_dir.ok_or("--input-dir is required")?,
            out_dir,
            golden_dir,
            repeats,
            warmup,
            cell_width,
            survivor_producer_only,
        })
    }
}

fn load_cases(args: &Args) -> Result<Vec<Case>, Box<dyn Error>> {
    let mut reader = csv::Reader::from_path(&args.manifest)?;
    let headers = reader.headers()?.clone();
    let id_idx = index_of(&headers, "id")?;
    let resolution_idx = index_of(&headers, "resolution")?;
    let raw_gray_idx = index_of(&headers, "raw_gray")?;
    let mut cases = Vec::new();
    for row in reader.records() {
        let row = row?;
        let label = row.get(id_idx).ok_or("missing id")?.to_string();
        let (width, height) =
            parse_resolution(row.get(resolution_idx).ok_or("missing resolution")?)?;
        let raw_path = args
            .input_dir
            .join(row.get(raw_gray_idx).ok_or("missing raw_gray")?);
        let luma = read_raw_luma(&raw_path, width, height)?;
        cases.push(Case {
            label,
            width,
            height,
            luma,
        });
    }
    Ok(cases)
}

fn index_of(headers: &csv::StringRecord, name: &str) -> Result<usize, Box<dyn Error>> {
    headers
        .iter()
        .position(|header| header == name)
        .ok_or_else(|| format!("missing column {name}").into())
}

fn parse_resolution(value: &str) -> Result<(usize, usize), Box<dyn Error>> {
    let (width, height) = value
        .split_once('x')
        .ok_or_else(|| format!("invalid resolution: {value}"))?;
    Ok((width.parse()?, height.parse()?))
}

fn read_raw_luma(path: &Path, width: usize, height: usize) -> Result<Vec<u8>, Box<dyn Error>> {
    let bytes = std::fs::read(path)?;
    let pixels = width
        .checked_mul(height)
        .ok_or_else(|| format!("image dimensions overflow for {}", path.display()))?;
    if bytes.len() != pixels {
        return Err(format!(
            "raw image {} has {} bytes, expected {} for {}x{}",
            path.display(),
            bytes.len(),
            pixels,
            width,
            height
        )
        .into());
    }
    Ok(bytes)
}

fn required(
    iter: &mut impl Iterator<Item = std::ffi::OsString>,
    name: &str,
) -> Result<std::ffi::OsString, Box<dyn Error>> {
    iter.next()
        .ok_or_else(|| format!("{name} requires a value").into())
}

fn required_string(
    iter: &mut impl Iterator<Item = std::ffi::OsString>,
    name: &str,
) -> Result<String, Box<dyn Error>> {
    Ok(required(iter, name)?.to_string_lossy().into_owned())
}
