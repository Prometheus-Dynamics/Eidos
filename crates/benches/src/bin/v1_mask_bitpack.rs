#![allow(clippy::print_stdout)]

use std::{
    error::Error,
    fs::{self, File},
    io::Write,
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};

use eidos_aruco::{
    ArucoDictionaryKind, LiveFastedgeDetector, LiveFastedgeExternalCcRuns, LiveFastedgeTiming,
};
use eidos_mask::{
    ComponentRunOnlineBoundsLabelArgs, ComponentRunOnlineBoundsLabeler,
    ComponentRunOnlineLabelConfig, ComponentRunOnlineLabelScratch, ComponentRunRecord,
    ComponentRunSpan, RowThresholdBitmask16Args, RowThresholdBitmask16Reader,
    RowThresholdBitmask16Scratch, RowThresholdBitmask64SameCutoffArgs,
    RowThresholdBitmaskWideReader, RowThresholdBitmaskWideScratch, ThresholdActiveCell,
    TraceCachedGridMaskCountRunEmitCleanArgs, TraceCachedGridMaskCountRunEmitCleanConfig,
    TraceCachedGridMaskCountRunEmitCleanScratch, TraceCachedGridMaskCountRunEmitCleaner,
    TraceDualGridThresholdRunPublishArgs, TraceDualGridThresholdRunPublishConfig,
    TraceDualGridThresholdRunPublishScratch, TraceDualGridThresholdRunPublisher,
    TraceFastCellGridBuildPrepareCleanArgs, TraceFastCellGridBuildPrepareCleanConfig,
    TraceFastCellGridBuildPrepareCleanScratch, TraceFastCellGridBuildPrepareCleaner,
};
use image::{GrayImage, Luma};

const MASK_TILE: usize = 32;
const TREE_TILE: usize = 8;

#[derive(Debug)]
struct Args {
    input: PathBuf,
    output_dir: PathBuf,
    threshold: u8,
    min_range: u8,
    mixed_cell_min_range: u8,
    cell_min_dark: usize,
    merge_gap: u32,
    warmups: usize,
    repeats: usize,
    mode: EmitMode,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum EmitMode {
    BytePack,
    DirectBitpack,
    DirectBitpackCc,
    DirectBitpackImageCc,
    DirectBitpackStreamCc,
    DirectBitpackFusedCc,
    DirectBitpackFusedCcNoBitpack,
    V1Detector,
    Rowrun,
    RowrunCc,
}

impl EmitMode {
    fn as_str(self) -> &'static str {
        match self {
            Self::BytePack => "byte-pack",
            Self::DirectBitpack => "direct-bitpack",
            Self::DirectBitpackCc => "direct-bitpack-cc",
            Self::DirectBitpackImageCc => "direct-bitpack-image-cc",
            Self::DirectBitpackStreamCc => "direct-bitpack-stream-cc",
            Self::DirectBitpackFusedCc => "direct-bitpack-fused-cc",
            Self::DirectBitpackFusedCcNoBitpack => "direct-bitpack-fused-cc-no-bitpack",
            Self::V1Detector => "v1-detector",
            Self::Rowrun => "rowrun",
            Self::RowrunCc => "rowrun-cc",
        }
    }

    fn parse(value: &str) -> Result<Self, Box<dyn Error>> {
        match value {
            "byte-pack" => Ok(Self::BytePack),
            "direct-bitpack" => Ok(Self::DirectBitpack),
            "direct-bitpack-cc" => Ok(Self::DirectBitpackCc),
            "direct-bitpack-image-cc" => Ok(Self::DirectBitpackImageCc),
            "direct-bitpack-stream-cc" => Ok(Self::DirectBitpackStreamCc),
            "direct-bitpack-fused-cc" => Ok(Self::DirectBitpackFusedCc),
            "direct-bitpack-fused-cc-no-bitpack" => Ok(Self::DirectBitpackFusedCcNoBitpack),
            "v1-detector" | "detector" => Ok(Self::V1Detector),
            "rowrun" => Ok(Self::Rowrun),
            "rowrun-cc" => Ok(Self::RowrunCc),
            other => Err(format!(
                "unknown --mode {other}; expected byte-pack, direct-bitpack, direct-bitpack-cc, direct-bitpack-image-cc, direct-bitpack-stream-cc, direct-bitpack-fused-cc, direct-bitpack-fused-cc-no-bitpack, v1-detector, rowrun, or rowrun-cc"
            )
            .into()),
        }
    }
}

#[derive(Default)]
struct MaskScratch {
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
    active_cells: Vec<ThresholdActiveCell>,
    cc_runs: Vec<ComponentRunSpan>,
    cc_row_offsets: Vec<usize>,
    cc_current: Vec<ComponentRunSpan>,
    cc_previous: Vec<ComponentRunSpan>,
    cc_label: ComponentRunOnlineLabelScratch,
    cc_parent: Vec<usize>,
    cc_x0: Vec<usize>,
    cc_y0: Vec<usize>,
    cc_x1: Vec<usize>,
    cc_y1: Vec<usize>,
    cc_pixels: Vec<usize>,
    cc_current_labels: Vec<usize>,
    cc_previous_labels: Vec<usize>,
    cc_final_x0: Vec<usize>,
    cc_final_y0: Vec<usize>,
    cc_final_x1: Vec<usize>,
    cc_final_y1: Vec<usize>,
    cc_final_pixels: Vec<usize>,
    cc_band_rows: Vec<Vec<ComponentRunSpan>>,
    packed: Vec<u8>,
    bitmask16: RowThresholdBitmask16Scratch,
    bitmask_wide: RowThresholdBitmaskWideScratch,
    rowrun_publish: TraceDualGridThresholdRunPublishScratch<ComponentRunRecord>,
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

#[derive(Debug, Clone, Copy)]
struct MaskReport {
    mask_pixels: usize,
    row_runs: usize,
    prepare: Duration,
    prepare_cell_stats: Duration,
    prepare_regular_grid: Duration,
    prepare_shifted_grid: Duration,
    emit: Duration,
    pack: Duration,
    total: Duration,
    active_cells: usize,
    candidate_pixels: usize,
    threshold_chunks16: usize,
    full_cells: usize,
    mixed_cells: usize,
    cleared_bytes: usize,
    cc_emit_runs: Duration,
    cc_label: Duration,
    cc_run_count: usize,
    cc_labels: usize,
    cc_unions: usize,
    cc_finds: usize,
    cc_prev_scans: usize,
    cc_same_hit_rows: usize,
    detections: usize,
    detector: LiveFastedgeTiming,
    detector_total: Duration,
    detector_emit_trace_cc_runs: Duration,
    detector_roi_quads: Duration,
    detector_decode_post: Duration,
}

#[derive(Debug, Clone, Copy)]
struct DurationStats {
    avg: Duration,
    p50: Duration,
    p90: Duration,
    p95: Duration,
    max: Duration,
}

fn main() -> Result<(), Box<dyn Error>> {
    eidos_fastedge_env::install_live_fastedge_env_defaults();

    let args = Args::parse()?;
    fs::create_dir_all(&args.output_dir)?;

    let load_start = Instant::now();
    let image = image::open(&args.input)
        .map_err(|err| format!("failed to load {}: {err}", args.input.display()))?
        .into_luma8();
    let load_once = load_start.elapsed();
    let width = image.width() as usize;
    let height = image.height() as usize;
    let luma = image.into_raw();
    let luma_arc: Arc<[u8]> = Arc::from(luma.clone().into_boxed_slice());
    let row_stride_bytes = width.div_ceil(8);

    let mut scratch = MaskScratch::default();
    let mut detector =
        if std::env::var("V1_DETECTOR_CONSTRUCTOR").ok().as_deref() == Some("current") {
            LiveFastedgeDetector::new_current_reviewed(
                width,
                height,
                ArucoDictionaryKind::AprilTag16h5,
            )?
        } else {
            LiveFastedgeDetector::new_v1_reviewed(width, height, ArucoDictionaryKind::AprilTag16h5)?
        };
    let mut external_cc = empty_live_external_cc();
    let mut reports = Vec::with_capacity(args.repeats);
    let mut packed = Vec::new();
    for sample_index in 0..args.warmups.saturating_add(args.repeats) {
        let iter_start = Instant::now();
        let mut report = match args.mode {
            EmitMode::BytePack => {
                let mut report = run_mask_only(
                    &luma,
                    width,
                    height,
                    args.threshold,
                    args.min_range,
                    args.mixed_cell_min_range,
                    args.cell_min_dark,
                    &mut scratch,
                )?;
                let pack_start = Instant::now();
                packed = pack_mask_bits(
                    &scratch.mask[..width * height],
                    width,
                    height,
                    row_stride_bytes,
                );
                report.pack = pack_start.elapsed();
                report
            }
            EmitMode::DirectBitpack => {
                let report = run_direct_bitpack_only(
                    &luma,
                    width,
                    height,
                    row_stride_bytes,
                    args.threshold,
                    args.min_range,
                    args.mixed_cell_min_range,
                    args.cell_min_dark,
                    &mut scratch,
                )?;
                packed.clear();
                packed.extend_from_slice(&scratch.packed);
                report
            }
            EmitMode::DirectBitpackCc => {
                let report = run_direct_bitpack_cc_only(
                    &luma,
                    width,
                    height,
                    row_stride_bytes,
                    args.threshold,
                    args.min_range,
                    args.mixed_cell_min_range,
                    args.cell_min_dark,
                    args.merge_gap,
                    &mut scratch,
                )?;
                packed.clear();
                packed.extend_from_slice(&scratch.packed);
                report
            }
            EmitMode::DirectBitpackImageCc => {
                let report = run_direct_bitpack_image_cc_only(
                    &luma,
                    width,
                    height,
                    row_stride_bytes,
                    args.threshold,
                    args.min_range,
                    args.mixed_cell_min_range,
                    args.cell_min_dark,
                    &mut scratch,
                )?;
                packed.clear();
                packed.extend_from_slice(&scratch.packed);
                report
            }
            EmitMode::DirectBitpackStreamCc => {
                let report = run_direct_bitpack_stream_cc_only(
                    &luma,
                    width,
                    height,
                    row_stride_bytes,
                    args.threshold,
                    args.min_range,
                    args.mixed_cell_min_range,
                    args.cell_min_dark,
                    args.merge_gap,
                    &mut scratch,
                )?;
                packed.clear();
                packed.extend_from_slice(&scratch.packed);
                report
            }
            EmitMode::DirectBitpackFusedCc => {
                let report = run_direct_bitpack_fused_cc_only(
                    &luma,
                    width,
                    height,
                    row_stride_bytes,
                    args.threshold,
                    args.min_range,
                    args.mixed_cell_min_range,
                    args.cell_min_dark,
                    args.merge_gap,
                    true,
                    &mut scratch,
                )?;
                packed.clear();
                packed.extend_from_slice(&scratch.packed);
                report
            }
            EmitMode::DirectBitpackFusedCcNoBitpack => {
                let report = run_direct_bitpack_fused_cc_only(
                    &luma,
                    width,
                    height,
                    row_stride_bytes,
                    args.threshold,
                    args.min_range,
                    args.mixed_cell_min_range,
                    args.cell_min_dark,
                    args.merge_gap,
                    false,
                    &mut scratch,
                )?;
                packed.clear();
                report
            }
            EmitMode::V1Detector => {
                let mut report = run_direct_bitpack_fused_cc_only(
                    &luma,
                    width,
                    height,
                    row_stride_bytes,
                    args.threshold,
                    args.min_range,
                    args.mixed_cell_min_range,
                    args.cell_min_dark,
                    args.merge_gap,
                    false,
                    &mut scratch,
                )?;
                fill_live_external_cc_from_v1_scratch(&scratch, &mut external_cc);
                external_cc.mask_pixels = report.mask_pixels;
                let detector_start = Instant::now();
                let output = detector
                    .detect_luma_arc_with_external_cc_runs(Arc::clone(&luma_arc), &external_cc)?;
                report.detector = output.timing;
                report.detector_total = detector_start.elapsed();
                report.detector_emit_trace_cc_runs = output.timing.emit_trace_cc_runs;
                report.detector_roi_quads = output.timing.roi_quads;
                report.detector_decode_post = output.timing.decode_post;
                report.detections = output.detections.items.len();
                packed.clear();
                report
            }
            EmitMode::Rowrun => {
                let report = run_rowrun_only(
                    &luma,
                    width,
                    height,
                    args.threshold,
                    args.min_range,
                    args.mixed_cell_min_range,
                    args.cell_min_dark,
                    &mut scratch,
                )?;
                packed.clear();
                report
            }
            EmitMode::RowrunCc => {
                let report = run_rowrun_cc_only(
                    &luma,
                    width,
                    height,
                    args.threshold,
                    args.min_range,
                    args.mixed_cell_min_range,
                    args.cell_min_dark,
                    args.merge_gap,
                    &mut scratch,
                )?;
                packed.clear();
                report
            }
        };
        report.total = iter_start.elapsed();
        if sample_index >= args.warmups {
            reports.push(report);
        }
    }
    let mut report = *reports.last().ok_or("--repeats must be greater than 0")?;
    if args.mode == EmitMode::BytePack {
        report.row_runs = count_row_runs_from_mask(&scratch.mask[..width * height], width, height);
    }

    let bitmask_path = args.output_dir.join("mask.bitmask");
    File::create(&bitmask_path)?.write_all(&packed)?;
    match args.mode {
        EmitMode::BytePack => write_debug_png(
            &args.output_dir.join("mask.png"),
            &scratch.mask[..width * height],
            width,
            height,
        )?,
        EmitMode::DirectBitpack => {
            write_debug_png_from_bitpack(&args.output_dir.join("mask.png"), &packed, width, height)?
        }
        EmitMode::DirectBitpackCc => {
            write_debug_png_from_bitpack(&args.output_dir.join("mask.png"), &packed, width, height)?
        }
        EmitMode::DirectBitpackImageCc => {
            write_debug_png_from_bitpack(&args.output_dir.join("mask.png"), &packed, width, height)?
        }
        EmitMode::DirectBitpackStreamCc => {
            write_debug_png_from_bitpack(&args.output_dir.join("mask.png"), &packed, width, height)?
        }
        EmitMode::DirectBitpackFusedCc => {
            write_debug_png_from_bitpack(&args.output_dir.join("mask.png"), &packed, width, height)?
        }
        EmitMode::DirectBitpackFusedCcNoBitpack | EmitMode::V1Detector => {
            let empty_mask = vec![0u8; width.saturating_mul(height)];
            write_debug_png(
                &args.output_dir.join("mask.png"),
                &empty_mask,
                width,
                height,
            )?;
        }
        EmitMode::Rowrun | EmitMode::RowrunCc => {
            let empty_mask = vec![0u8; width.saturating_mul(height)];
            write_debug_png(
                &args.output_dir.join("mask.png"),
                &empty_mask,
                width,
                height,
            )?;
        }
    }
    write_meta(
        &args,
        &bitmask_path,
        width,
        height,
        row_stride_bytes,
        packed.len(),
        &report,
        load_once,
        &reports,
    )?;
    write_timing_samples(&args.output_dir.join("timing_samples.csv"), &reports)?;

    println!("input={}", args.input.display());
    println!("output={}", bitmask_path.display());
    println!("width={width}");
    println!("height={height}");
    println!("row_stride_bytes={row_stride_bytes}");
    println!("packed_bytes={}", packed.len());
    println!("mask_pixels={}", report.mask_pixels);
    println!("row_runs={}", report.row_runs);
    println!("mode={}", args.mode.as_str());
    println!("warmups={}", args.warmups);
    println!("repeats={}", args.repeats);
    println!("load_once_ms={:.6}", ms(load_once));
    print_stats("prepare", duration_stats(&reports, |report| report.prepare));
    print_stats(
        "prepare_cell_stats",
        duration_stats(&reports, |report| report.prepare_cell_stats),
    );
    print_stats(
        "prepare_regular_grid",
        duration_stats(&reports, |report| report.prepare_regular_grid),
    );
    print_stats(
        "prepare_shifted_grid",
        duration_stats(&reports, |report| report.prepare_shifted_grid),
    );
    print_stats("emit", duration_stats(&reports, |report| report.emit));
    print_stats("pack_bits", duration_stats(&reports, |report| report.pack));
    print_stats(
        "v1_frontend_total",
        duration_stats(&reports, v1_frontend_total),
    );
    print_stats(
        "image_in_to_data_out",
        duration_stats(&reports, |report| report.total),
    );
    println!("active_cells={}", report.active_cells);
    println!("candidate_pixels={}", report.candidate_pixels);
    println!("threshold_chunks16={}", report.threshold_chunks16);
    println!("full_cells={}", report.full_cells);
    println!("mixed_cells={}", report.mixed_cells);
    println!("cleared_bytes={}", report.cleared_bytes);
    println!("cc_run_count={}", report.cc_run_count);
    println!("cc_labels={}", report.cc_labels);
    println!("cc_unions={}", report.cc_unions);
    println!("cc_finds={}", report.cc_finds);
    println!("cc_prev_scans={}", report.cc_prev_scans);
    println!("cc_same_hit_rows={}", report.cc_same_hit_rows);
    println!("detections={}", report.detections);
    print_stats(
        "detector_total",
        duration_stats(&reports, |report| report.detector_total),
    );
    print_stats(
        "detector_emit_trace_cc_runs",
        duration_stats(&reports, |report| report.detector_emit_trace_cc_runs),
    );
    print_stats(
        "detector_roi_quads",
        duration_stats(&reports, |report| report.detector_roi_quads),
    );
    print_stats(
        "detector_decode_post",
        duration_stats(&reports, |report| report.detector_decode_post),
    );
    print_stats(
        "detector_timing_total",
        duration_stats(&reports, |report| report.detector.total),
    );
    print_stats(
        "detector_source_setup",
        duration_stats(&reports, |report| report.detector.source_setup),
    );
    print_stats(
        "detector_mask_prep",
        duration_stats(&reports, |report| report.detector.mask_prep),
    );
    print_stats(
        "detector_ccl_roi_select",
        duration_stats(&reports, |report| report.detector.ccl_roi_select),
    );
    print_stats(
        "detector_prepare_trace_rois",
        duration_stats(&reports, |report| report.detector.prepare_trace_rois),
    );
    print_stats(
        "detector_external_cc_ingest_prebuild",
        duration_stats(&reports, |report| report.detector.emit_trace_cc_runs),
    );
    print_stats(
        "detector_trace_prebuild",
        duration_stats(&reports, |report| report.detector.trace_prebuild),
    );
    print_stats(
        "detector_materialize_compact_runs",
        duration_stats(&reports, |report| report.detector.materialize_compact_runs),
    );
    print_stats(
        "detector_trace_compact_quads",
        duration_stats(&reports, |report| report.detector.trace_compact_quads),
    );
    print_stats(
        "detector_append_hull_dp_quads",
        duration_stats(&reports, |report| report.detector.append_hull_dp_quads),
    );
    print_stats(
        "detector_append_boundary_extrema_quads",
        duration_stats(&reports, |report| {
            report.detector.append_boundary_extrema_quads
        }),
    );
    print_stats(
        "detector_predecode_edge_refine",
        duration_stats(&reports, |report| report.detector.predecode_edge_refine),
    );
    print_stats(
        "detector_quad_dedup",
        duration_stats(&reports, |report| report.detector.quad_dedup),
    );
    print_stats(
        "detector_decode_base",
        duration_stats(&reports, |report| report.detector.decode_base),
    );
    print_stats(
        "detector_build_primary_variants",
        duration_stats(&reports, |report| report.detector.build_primary_variants),
    );
    print_stats(
        "detector_decode_primary_variants",
        duration_stats(&reports, |report| report.detector.decode_primary_variants),
    );
    print_stats(
        "detector_decode_primary_core",
        duration_stats(&reports, |report| report.detector.decode_primary_core),
    );
    print_stats(
        "detector_filter_primary_variants",
        duration_stats(&reports, |report| report.detector.filter_primary_variants),
    );
    print_stats(
        "detector_pregate_primary_variants",
        duration_stats(&reports, |report| report.detector.pregate_primary_variants),
    );
    print_stats(
        "detector_failed_local_filter_build",
        duration_stats(&reports, |report| report.detector.failed_local_filter_build),
    );
    print_stats(
        "detector_failed_local_initial_filter",
        duration_stats(&reports, |report| {
            report.detector.failed_local_initial_filter
        }),
    );
    print_stats(
        "detector_failed_local_edge_refine_build",
        duration_stats(&reports, |report| {
            report.detector.failed_local_edge_refine_build
        }),
    );
    print_stats(
        "detector_failed_local_split_build",
        duration_stats(&reports, |report| report.detector.failed_local_split_build),
    );
    print_stats(
        "detector_failed_local_transform_build",
        duration_stats(&reports, |report| {
            report.detector.failed_local_transform_build
        }),
    );
    print_stats(
        "detector_failed_local_refilter",
        duration_stats(&reports, |report| report.detector.failed_local_refilter),
    );
    print_stats(
        "detector_failed_local_decode",
        duration_stats(&reports, |report| report.detector.failed_local_decode),
    );
    print_stats(
        "detector_failed_extra_perspective_build",
        duration_stats(&reports, |report| {
            report.detector.failed_extra_perspective_build
        }),
    );
    print_stats(
        "detector_failed_extra_perspective_decode",
        duration_stats(&reports, |report| {
            report.detector.failed_extra_perspective_decode
        }),
    );
    print_stats(
        "detector_failed_fine_filter_build",
        duration_stats(&reports, |report| report.detector.failed_fine_filter_build),
    );
    print_stats(
        "detector_failed_fine_decode",
        duration_stats(&reports, |report| report.detector.failed_fine_decode),
    );
    print_stats(
        "detector_lattice_rescue_decode",
        duration_stats(&reports, |report| report.detector.lattice_rescue_decode),
    );
    print_stats(
        "detector_prepare_supplemental_source",
        duration_stats(&reports, |report| {
            report.detector.prepare_supplemental_source
        }),
    );
    print_stats(
        "detector_pregate_supplemental_source",
        duration_stats(&reports, |report| {
            report.detector.pregate_supplemental_source
        }),
    );
    print_stats(
        "detector_build_supplemental_variants",
        duration_stats(&reports, |report| {
            report.detector.build_supplemental_variants
        }),
    );
    print_stats(
        "detector_pregate_supplemental_variants",
        duration_stats(&reports, |report| {
            report.detector.pregate_supplemental_variants
        }),
    );
    print_stats(
        "detector_decode_supplemental_variants",
        duration_stats(&reports, |report| {
            report.detector.decode_supplemental_variants
        }),
    );
    print_stats(
        "detector_final_postprocess",
        duration_stats(&reports, |report| report.detector.final_postprocess),
    );
    print_stats(
        "detector_final_outer_border_gate",
        duration_stats(&reports, |report| report.detector.final_outer_border_gate),
    );
    print_stats(
        "detector_final_fast_fp_gate",
        duration_stats(&reports, |report| report.detector.final_fast_fp_gate),
    );
    print_stats(
        "detector_final_same_id_geom_alt",
        duration_stats(&reports, |report| report.detector.final_same_id_geom_alt),
    );
    print_stats(
        "detector_final_same_id_evidence_alt",
        duration_stats(&reports, |report| {
            report.detector.final_same_id_evidence_alt
        }),
    );
    print_stats(
        "detector_final_cross_id_evidence",
        duration_stats(&reports, |report| report.detector.final_cross_id_evidence),
    );
    print_stats(
        "detector_final_corrected_edge_filter",
        duration_stats(&reports, |report| {
            report.detector.final_corrected_edge_filter
        }),
    );
    print_stats(
        "detector_final_detection_dedup",
        duration_stats(&reports, |report| report.detector.final_detection_dedup),
    );
    print_stats(
        "detector_final_corner_postprocess",
        duration_stats(&reports, |report| report.detector.final_corner_postprocess),
    );
    print_stats(
        "detector_final_geom_cleanup",
        duration_stats(&reports, |report| report.detector.final_geom_cleanup),
    );
    print_stats(
        "detector_final_source_quad_snap",
        duration_stats(&reports, |report| report.detector.final_source_quad_snap),
    );
    print_stats(
        "cc_emit_runs",
        duration_stats(&reports, |report| report.cc_emit_runs),
    );
    print_stats(
        "cc_label",
        duration_stats(&reports, |report| report.cc_label),
    );
    println!(
        "detector_trace_roi_count={}",
        report.detector.trace_roi_count
    );
    println!(
        "detector_roi_quad_count_before_dedup={}",
        report.detector.roi_quad_count_before_dedup
    );
    println!(
        "detector_roi_quad_count_after_dedup={}",
        report.detector.roi_quad_count_after_dedup
    );
    println!("detector_cc_run_count={}", report.detector.cc_run_count);
    println!("detector_cc_label_count={}", report.detector.cc_label_count);
    println!(
        "detector_trace_touched_root_count={}",
        report.detector.trace_touched_root_count
    );
    println!(
        "detector_trace_candidate_root_count={}",
        report.detector.trace_candidate_root_count
    );
    println!(
        "detector_compact_run_count={}",
        report.detector.compact_run_count
    );
    println!(
        "detector_trace_run_count={}",
        report.detector.trace_run_count
    );
    println!(
        "detector_trace_fused_run_count={}",
        report.detector.trace_fused_run_count
    );
    println!(
        "detector_final_input_detection_count={}",
        report.detector.final_input_detection_count
    );
    println!(
        "detector_base_extra_decode_quad_count={}",
        report.detector.base_extra_decode_quad_count
    );
    println!(
        "detector_primary_variant_quad_count={}",
        report.detector.primary_variant_quad_count
    );
    println!(
        "detector_filtered_primary_variant_quad_count={}",
        report.detector.filtered_primary_variant_quad_count
    );
    println!(
        "detector_pregated_primary_variant_quad_count={}",
        report.detector.pregated_primary_variant_quad_count
    );
    println!(
        "detector_failed_local_source_quad_count={}",
        report.detector.failed_local_source_quad_count
    );
    println!(
        "detector_failed_local_variant_quad_count={}",
        report.detector.failed_local_variant_quad_count
    );
    println!(
        "detector_failed_local_split_generated_count={}",
        report.detector.failed_local_split_generated_count
    );
    println!(
        "detector_failed_local_split_pregate_attempt_count={}",
        report.detector.failed_local_split_pregate_attempt_count
    );
    println!(
        "detector_failed_local_split_pregate_reject_count={}",
        report.detector.failed_local_split_pregate_reject_count
    );
    println!(
        "detector_failed_local_split_accept_count={}",
        report.detector.failed_local_split_accept_count
    );
    println!(
        "detector_failed_extra_perspective_quad_count={}",
        report.detector.failed_extra_perspective_quad_count
    );
    println!(
        "detector_failed_fine_source_quad_count={}",
        report.detector.failed_fine_source_quad_count
    );
    println!(
        "detector_failed_fine_variant_quad_count={}",
        report.detector.failed_fine_variant_quad_count
    );
    println!(
        "detector_primary_core_added_detection_count={}",
        report.detector.primary_core_added_detection_count
    );
    println!(
        "detector_failed_local_added_detection_count={}",
        report.detector.failed_local_added_detection_count
    );
    println!(
        "detector_failed_extra_perspective_added_detection_count={}",
        report
            .detector
            .failed_extra_perspective_added_detection_count
    );
    println!(
        "detector_failed_fine_added_detection_count={}",
        report.detector.failed_fine_added_detection_count
    );
    println!(
        "detector_supplemental_source_quad_count={}",
        report.detector.supplemental_source_quad_count
    );
    println!(
        "detector_supplemental_decode_quad_count={}",
        report.detector.supplemental_decode_quad_count
    );
    println!(
        "detector_final_after_detection_dedup_count={}",
        report.detector.final_after_detection_dedup_count
    );
    println!(
        "detector_final_after_geom_cleanup_count={}",
        report.detector.final_after_geom_cleanup_count
    );
    Ok(())
}

fn empty_live_external_cc() -> LiveFastedgeExternalCcRuns {
    LiveFastedgeExternalCcRuns {
        runs: Vec::new(),
        row_offsets: Vec::new(),
        parent: Vec::new(),
        x0: Vec::new(),
        y0: Vec::new(),
        x1: Vec::new(),
        y1: Vec::new(),
        pixels: Vec::new(),
        mask_pixels: 0,
    }
}

fn fill_live_external_cc_from_v1_scratch(
    scratch: &MaskScratch,
    external: &mut LiveFastedgeExternalCcRuns,
) {
    external.runs.clear();
    external.runs.reserve(scratch.cc_runs.len());
    external.runs.extend(
        scratch
            .cc_runs
            .iter()
            .copied()
            .map(|run| ComponentRunRecord {
                y: run.y as u16,
                x0: run.start_x as u16,
                x1: run.end_x as u16,
                label: run.label as u16,
            }),
    );
    external.row_offsets.clear();
    external
        .row_offsets
        .extend_from_slice(scratch.cc_row_offsets.as_slice());
    external.parent.clear();
    external
        .parent
        .extend_from_slice(scratch.cc_parent.as_slice());
    external.x0.clear();
    external.x0.extend_from_slice(scratch.cc_x0.as_slice());
    external.y0.clear();
    external.y0.extend_from_slice(scratch.cc_y0.as_slice());
    external.x1.clear();
    external.x1.extend_from_slice(scratch.cc_x1.as_slice());
    external.y1.clear();
    external.y1.extend_from_slice(scratch.cc_y1.as_slice());
    external.pixels.clear();
    external
        .pixels
        .extend_from_slice(scratch.cc_final_pixels.as_slice());
}

fn run_mask_only(
    luma: &[u8],
    width: usize,
    height: usize,
    threshold: u8,
    min_range: u8,
    _mixed_cell_min_range: u8,
    _cell_min_dark: usize,
    scratch: &mut MaskScratch,
) -> Result<MaskReport, Box<dyn Error>> {
    reset_mask_scratch_flags(scratch);

    let prepare_start = Instant::now();
    let prepare_report =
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
    let prepare = prepare_start.elapsed();

    let emit_start = Instant::now();
    let emit_report =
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
    let emit = emit_start.elapsed();

    Ok(MaskReport {
        mask_pixels: emit_report.mask_pixels,
        row_runs: 0,
        prepare,
        prepare_cell_stats: us(prepare_report.cell_stats_us),
        prepare_regular_grid: us(prepare_report.regular_grid_us),
        prepare_shifted_grid: us(prepare_report.shifted_grid_us),
        emit,
        pack: Duration::ZERO,
        total: prepare + emit,
        active_cells: 0,
        candidate_pixels: 0,
        threshold_chunks16: 0,
        full_cells: 0,
        mixed_cells: 0,
        cleared_bytes: 0,
        cc_emit_runs: Duration::ZERO,
        cc_label: Duration::ZERO,
        cc_run_count: 0,
        cc_labels: 0,
        cc_unions: 0,
        cc_finds: 0,
        cc_prev_scans: 0,
        cc_same_hit_rows: 0,
        detections: 0,
        detector: LiveFastedgeTiming::default(),
        detector_total: Duration::ZERO,
        detector_emit_trace_cc_runs: Duration::ZERO,
        detector_roi_quads: Duration::ZERO,
        detector_decode_post: Duration::ZERO,
    })
}

fn run_direct_bitpack_only(
    luma: &[u8],
    width: usize,
    height: usize,
    row_stride_bytes: usize,
    threshold: u8,
    min_range: u8,
    mixed_cell_min_range: u8,
    cell_min_dark: usize,
    scratch: &mut MaskScratch,
) -> Result<MaskReport, Box<dyn Error>> {
    reset_mask_scratch_flags(scratch);

    let prepare_start = Instant::now();
    let prepare_report =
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
    let prepare = prepare_start.elapsed();

    let emit_start = Instant::now();
    let emit_report = emit_dual_grid_direct_bitpack(
        luma,
        width,
        height,
        row_stride_bytes,
        threshold,
        min_range,
        mixed_cell_min_range,
        cell_min_dark,
        &scratch.regular_backgrounds,
        &scratch.regular_ranges,
        &scratch.regular_mins,
        &scratch.shifted_backgrounds,
        &scratch.shifted_ranges,
        &scratch.shifted_mins,
        &scratch.cell_mins,
        &scratch.cell_maxs,
        &mut scratch.packed,
        &mut scratch.bitmask16,
        &mut scratch.bitmask_wide,
    )?;
    let emit = emit_start.elapsed();

    Ok(MaskReport {
        mask_pixels: emit_report.mask_pixels,
        row_runs: 0,
        prepare,
        prepare_cell_stats: us(prepare_report.cell_stats_us),
        prepare_regular_grid: us(prepare_report.regular_grid_us),
        prepare_shifted_grid: us(prepare_report.shifted_grid_us),
        emit,
        pack: Duration::ZERO,
        total: prepare + emit,
        active_cells: emit_report.active_cells,
        candidate_pixels: emit_report.candidate_pixels,
        threshold_chunks16: emit_report.threshold_chunks16,
        full_cells: emit_report.full_cells,
        mixed_cells: emit_report.mixed_cells,
        cleared_bytes: emit_report.cleared_bytes,
        cc_emit_runs: Duration::ZERO,
        cc_label: Duration::ZERO,
        cc_run_count: 0,
        cc_labels: 0,
        cc_unions: 0,
        cc_finds: 0,
        cc_prev_scans: 0,
        cc_same_hit_rows: 0,
        detections: 0,
        detector: LiveFastedgeTiming::default(),
        detector_total: Duration::ZERO,
        detector_emit_trace_cc_runs: Duration::ZERO,
        detector_roi_quads: Duration::ZERO,
        detector_decode_post: Duration::ZERO,
    })
}

fn run_direct_bitpack_cc_only(
    luma: &[u8],
    width: usize,
    height: usize,
    row_stride_bytes: usize,
    threshold: u8,
    min_range: u8,
    mixed_cell_min_range: u8,
    cell_min_dark: usize,
    merge_gap: u32,
    scratch: &mut MaskScratch,
) -> Result<MaskReport, Box<dyn Error>> {
    let mut report = run_direct_bitpack_only(
        luma,
        width,
        height,
        row_stride_bytes,
        threshold,
        min_range,
        mixed_cell_min_range,
        cell_min_dark,
        scratch,
    )?;

    let cc_emit_start = Instant::now();
    let mask_pixels = emit_row_runs_from_bitpack(
        &scratch.packed,
        width,
        height,
        row_stride_bytes,
        &mut scratch.cc_runs,
        &mut scratch.cc_row_offsets,
    );
    report.cc_emit_runs = cc_emit_start.elapsed();
    report.row_runs = scratch.cc_runs.len();
    report.cc_run_count = scratch.cc_runs.len();
    report.mask_pixels = mask_pixels;

    let cc_label_start = Instant::now();
    let cc_report = label_component_span_runs(
        &scratch.cc_runs,
        &scratch.cc_row_offsets,
        merge_gap,
        &mut scratch.cc_current,
        &mut scratch.cc_previous,
        &mut scratch.cc_label,
        &mut scratch.cc_parent,
        &mut scratch.cc_x0,
        &mut scratch.cc_y0,
        &mut scratch.cc_x1,
        &mut scratch.cc_y1,
        &mut scratch.cc_pixels,
        &mut scratch.cc_final_pixels,
    )?;
    report.cc_label = cc_label_start.elapsed();
    report.cc_labels = cc_report.labels;
    report.cc_unions = cc_report.unions;
    report.cc_finds = cc_report.finds;
    report.cc_prev_scans = cc_report.prev_scans;
    report.cc_same_hit_rows = cc_report.same_hit_rows;
    report.total = report
        .prepare
        .saturating_add(report.emit)
        .saturating_add(report.cc_emit_runs)
        .saturating_add(report.cc_label);
    Ok(report)
}

fn run_direct_bitpack_image_cc_only(
    luma: &[u8],
    width: usize,
    height: usize,
    row_stride_bytes: usize,
    threshold: u8,
    min_range: u8,
    mixed_cell_min_range: u8,
    cell_min_dark: usize,
    scratch: &mut MaskScratch,
) -> Result<MaskReport, Box<dyn Error>> {
    let mut report = run_direct_bitpack_only(
        luma,
        width,
        height,
        row_stride_bytes,
        threshold,
        min_range,
        mixed_cell_min_range,
        cell_min_dark,
        scratch,
    )?;

    let cc_label_start = Instant::now();
    let cc_report = label_bitpacked_image_components(
        &scratch.packed,
        width,
        height,
        row_stride_bytes,
        &mut scratch.cc_current_labels,
        &mut scratch.cc_previous_labels,
        &mut scratch.cc_parent,
        &mut scratch.cc_x0,
        &mut scratch.cc_y0,
        &mut scratch.cc_x1,
        &mut scratch.cc_y1,
        &mut scratch.cc_pixels,
        &mut scratch.cc_final_x0,
        &mut scratch.cc_final_y0,
        &mut scratch.cc_final_x1,
        &mut scratch.cc_final_y1,
        &mut scratch.cc_final_pixels,
    )?;
    report.cc_label = cc_label_start.elapsed();
    report.cc_labels = cc_report.labels;
    report.cc_unions = cc_report.unions;
    report.cc_finds = cc_report.finds;
    report.cc_prev_scans = cc_report.prev_scans;
    report.cc_same_hit_rows = cc_report.same_hit_rows;
    report.total = report
        .prepare
        .saturating_add(report.emit)
        .saturating_add(report.cc_label);
    Ok(report)
}

fn run_direct_bitpack_stream_cc_only(
    luma: &[u8],
    width: usize,
    height: usize,
    row_stride_bytes: usize,
    threshold: u8,
    min_range: u8,
    mixed_cell_min_range: u8,
    cell_min_dark: usize,
    merge_gap: u32,
    scratch: &mut MaskScratch,
) -> Result<MaskReport, Box<dyn Error>> {
    let mut report = run_direct_bitpack_only(
        luma,
        width,
        height,
        row_stride_bytes,
        threshold,
        min_range,
        mixed_cell_min_range,
        cell_min_dark,
        scratch,
    )?;

    let cc_label_start = Instant::now();
    let cc_report = label_bitpacked_streaming_runs(
        &scratch.packed,
        width,
        height,
        row_stride_bytes,
        merge_gap,
        &mut scratch.cc_current,
        &mut scratch.cc_previous,
        &mut scratch.cc_label,
        &mut scratch.cc_parent,
        &mut scratch.cc_x0,
        &mut scratch.cc_y0,
        &mut scratch.cc_x1,
        &mut scratch.cc_y1,
        &mut scratch.cc_pixels,
        &mut scratch.cc_final_pixels,
    )?;
    report.cc_label = cc_label_start.elapsed();
    report.row_runs = cc_report.run_count;
    report.cc_run_count = cc_report.run_count;
    report.mask_pixels = cc_report.mask_pixels;
    report.cc_labels = cc_report.labels;
    report.cc_unions = cc_report.unions;
    report.cc_finds = cc_report.finds;
    report.cc_prev_scans = cc_report.prev_scans;
    report.cc_same_hit_rows = cc_report.same_hit_rows;
    report.total = report
        .prepare
        .saturating_add(report.emit)
        .saturating_add(report.cc_label);
    Ok(report)
}

#[allow(clippy::too_many_arguments)]
fn run_direct_bitpack_fused_cc_only(
    luma: &[u8],
    width: usize,
    height: usize,
    row_stride_bytes: usize,
    threshold: u8,
    min_range: u8,
    mixed_cell_min_range: u8,
    cell_min_dark: usize,
    merge_gap: u32,
    write_packed: bool,
    scratch: &mut MaskScratch,
) -> Result<MaskReport, Box<dyn Error>> {
    reset_mask_scratch_flags(scratch);

    let prepare_start = Instant::now();
    let prepare_report =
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
    let prepare = prepare_start.elapsed();
    let emit_min_range = adaptive_v1_emit_min_range(
        width,
        height,
        threshold,
        min_range,
        mixed_cell_min_range,
        &scratch.regular_backgrounds,
        &scratch.regular_ranges,
        &scratch.regular_mins,
        &scratch.shifted_backgrounds,
        &scratch.shifted_ranges,
        &scratch.shifted_mins,
        &scratch.cell_mins,
        &scratch.cell_maxs,
    );

    let emit_start = Instant::now();
    let (emit_report, cc_report) = emit_dual_grid_direct_bitpack_fused_stream_cc(
        luma,
        width,
        height,
        row_stride_bytes,
        threshold,
        emit_min_range,
        mixed_cell_min_range,
        cell_min_dark,
        merge_gap,
        write_packed,
        &scratch.regular_backgrounds,
        &scratch.regular_ranges,
        &scratch.regular_mins,
        &scratch.shifted_backgrounds,
        &scratch.shifted_ranges,
        &scratch.shifted_mins,
        &scratch.cell_mins,
        &scratch.cell_maxs,
        &mut scratch.packed,
        &mut scratch.bitmask16,
        &mut scratch.bitmask_wide,
        &mut scratch.cc_band_rows,
        &mut scratch.cc_previous,
        &mut scratch.cc_label,
        &mut scratch.cc_parent,
        &mut scratch.cc_x0,
        &mut scratch.cc_y0,
        &mut scratch.cc_x1,
        &mut scratch.cc_y1,
        &mut scratch.cc_pixels,
        &mut scratch.cc_final_pixels,
        &mut scratch.cc_runs,
        &mut scratch.cc_row_offsets,
    )?;
    let emit = emit_start.elapsed();

    Ok(MaskReport {
        mask_pixels: emit_report.mask_pixels,
        row_runs: cc_report.run_count,
        prepare,
        prepare_cell_stats: us(prepare_report.cell_stats_us),
        prepare_regular_grid: us(prepare_report.regular_grid_us),
        prepare_shifted_grid: us(prepare_report.shifted_grid_us),
        emit,
        pack: Duration::ZERO,
        total: prepare + emit,
        active_cells: emit_report.active_cells,
        candidate_pixels: emit_report.candidate_pixels,
        threshold_chunks16: emit_report.threshold_chunks16,
        full_cells: emit_report.full_cells,
        mixed_cells: emit_report.mixed_cells,
        cleared_bytes: emit_report.cleared_bytes,
        cc_emit_runs: Duration::ZERO,
        cc_label: Duration::ZERO,
        cc_run_count: cc_report.run_count,
        cc_labels: cc_report.labels,
        cc_unions: cc_report.unions,
        cc_finds: cc_report.finds,
        cc_prev_scans: cc_report.prev_scans,
        cc_same_hit_rows: cc_report.same_hit_rows,
        detections: 0,
        detector: LiveFastedgeTiming::default(),
        detector_total: Duration::ZERO,
        detector_emit_trace_cc_runs: Duration::ZERO,
        detector_roi_quads: Duration::ZERO,
        detector_decode_post: Duration::ZERO,
    })
}

fn run_rowrun_only(
    luma: &[u8],
    width: usize,
    height: usize,
    threshold: u8,
    min_range: u8,
    mixed_cell_min_range: u8,
    cell_min_dark: usize,
    scratch: &mut MaskScratch,
) -> Result<MaskReport, Box<dyn Error>> {
    reset_mask_scratch_flags(scratch);

    let prepare_start = Instant::now();
    let prepare_report =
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
    let prepare = prepare_start.elapsed();

    let emit_start = Instant::now();
    let rowrun_report =
        TraceDualGridThresholdRunPublisher::new(TraceDualGridThresholdRunPublishConfig {
            tile_size: MASK_TILE,
            threshold,
            min_range,
            merge_gap: 0,
            min_dark_pixels: cell_min_dark,
            min_mixed_cell_range: mixed_cell_min_range,
            count_pixels: true,
        })
        .publish(
            TraceDualGridThresholdRunPublishArgs {
                gray: luma,
                width,
                height,
                y_start: 0,
                y_end: height,
                active_cells_source: None,
                tile_backgrounds: &scratch.regular_backgrounds,
                tile_ranges: &scratch.regular_ranges,
                tile_mins: &scratch.regular_mins,
                shifted_backgrounds: &scratch.shifted_backgrounds,
                shifted_ranges: &scratch.shifted_ranges,
                shifted_mins: &scratch.shifted_mins,
                cell_mins: &scratch.cell_mins,
                cell_maxs: &scratch.cell_maxs,
                runs: &mut scratch.runs,
                row_offsets: &mut scratch.row_offsets,
                active_cells: &mut scratch.active_cells,
            },
            &mut scratch.rowrun_publish,
        )?;
    let emit = emit_start.elapsed();
    let full_cells = scratch
        .active_cells
        .iter()
        .filter(|cell| cell.full_cell)
        .count();
    let active_cells = scratch.active_cells.len();

    Ok(MaskReport {
        mask_pixels: rowrun_report.mask_pixels,
        row_runs: rowrun_report.run_count,
        prepare,
        prepare_cell_stats: us(prepare_report.cell_stats_us),
        prepare_regular_grid: us(prepare_report.regular_grid_us),
        prepare_shifted_grid: us(prepare_report.shifted_grid_us),
        emit,
        pack: Duration::ZERO,
        total: prepare + emit,
        active_cells,
        candidate_pixels: 0,
        threshold_chunks16: 0,
        full_cells,
        mixed_cells: active_cells.saturating_sub(full_cells),
        cleared_bytes: 0,
        cc_emit_runs: Duration::ZERO,
        cc_label: Duration::ZERO,
        cc_run_count: 0,
        cc_labels: 0,
        cc_unions: 0,
        cc_finds: 0,
        cc_prev_scans: 0,
        cc_same_hit_rows: 0,
        detections: 0,
        detector: LiveFastedgeTiming::default(),
        detector_total: Duration::ZERO,
        detector_emit_trace_cc_runs: Duration::ZERO,
        detector_roi_quads: Duration::ZERO,
        detector_decode_post: Duration::ZERO,
    })
}

fn run_rowrun_cc_only(
    luma: &[u8],
    width: usize,
    height: usize,
    threshold: u8,
    min_range: u8,
    mixed_cell_min_range: u8,
    cell_min_dark: usize,
    merge_gap: u32,
    scratch: &mut MaskScratch,
) -> Result<MaskReport, Box<dyn Error>> {
    let mut report = run_rowrun_only(
        luma,
        width,
        height,
        threshold,
        min_range,
        mixed_cell_min_range,
        cell_min_dark,
        scratch,
    )?;

    let cc_emit_start = Instant::now();
    copy_record_runs_to_span_runs(
        &scratch.runs,
        &scratch.row_offsets,
        &mut scratch.cc_runs,
        &mut scratch.cc_row_offsets,
    );
    report.cc_emit_runs = cc_emit_start.elapsed();
    report.cc_run_count = scratch.cc_runs.len();

    let cc_label_start = Instant::now();
    let cc_report = label_component_span_runs(
        &scratch.cc_runs,
        &scratch.cc_row_offsets,
        merge_gap,
        &mut scratch.cc_current,
        &mut scratch.cc_previous,
        &mut scratch.cc_label,
        &mut scratch.cc_parent,
        &mut scratch.cc_x0,
        &mut scratch.cc_y0,
        &mut scratch.cc_x1,
        &mut scratch.cc_y1,
        &mut scratch.cc_pixels,
        &mut scratch.cc_final_pixels,
    )?;
    report.cc_label = cc_label_start.elapsed();
    report.cc_labels = cc_report.labels;
    report.cc_unions = cc_report.unions;
    report.cc_finds = cc_report.finds;
    report.cc_prev_scans = cc_report.prev_scans;
    report.cc_same_hit_rows = cc_report.same_hit_rows;
    report.total = report
        .prepare
        .saturating_add(report.emit)
        .saturating_add(report.cc_emit_runs)
        .saturating_add(report.cc_label);
    Ok(report)
}

#[derive(Clone, Copy, Debug, Default)]
struct DirectBitpackEmitReport {
    mask_pixels: usize,
    active_cells: usize,
    candidate_pixels: usize,
    threshold_chunks16: usize,
    full_cells: usize,
    mixed_cells: usize,
    cleared_bytes: usize,
}

#[allow(clippy::too_many_arguments)]
fn emit_dual_grid_direct_bitpack(
    luma: &[u8],
    width: usize,
    height: usize,
    row_stride_bytes: usize,
    threshold: u8,
    min_range: u8,
    mixed_cell_min_range: u8,
    cell_min_dark: usize,
    tile_backgrounds: &[u32],
    tile_ranges: &[u8],
    tile_mins: &[u8],
    shifted_backgrounds: &[u32],
    shifted_ranges: &[u8],
    shifted_mins: &[u8],
    cell_mins: &[u8],
    cell_maxs: &[u8],
    packed: &mut Vec<u8>,
    bitmask16_scratch: &mut RowThresholdBitmask16Scratch,
    wide_scratch: &mut RowThresholdBitmaskWideScratch,
) -> Result<DirectBitpackEmitReport, Box<dyn Error>> {
    let pixels = width.saturating_mul(height);
    if luma.len() < pixels {
        return Err("luma source is smaller than dimensions".into());
    }
    packed.resize(row_stride_bytes.saturating_mul(height), 0);
    let mut report = DirectBitpackEmitReport {
        cleared_bytes: packed.len(),
        ..DirectBitpackEmitReport::default()
    };
    packed.fill(0);
    if width == 0 || height == 0 {
        return Ok(DirectBitpackEmitReport::default());
    }

    let tile_size = MASK_TILE;
    let shift = tile_size / 2;
    let tile_cols = width.div_ceil(tile_size);
    let tile_rows = height.div_ceil(tile_size);
    let shifted_tile_cols = (width + shift).div_ceil(tile_size);
    let shifted_tile_rows = (height + shift).div_ceil(tile_size);
    let cell_cols = width.div_ceil(shift);
    let cell_rows = height.div_ceil(shift);
    if tile_backgrounds.len() < tile_cols.saturating_mul(tile_rows)
        || tile_ranges.len() < tile_cols.saturating_mul(tile_rows)
        || tile_mins.len() < tile_cols.saturating_mul(tile_rows)
        || shifted_backgrounds.len() < shifted_tile_cols.saturating_mul(shifted_tile_rows)
        || shifted_ranges.len() < shifted_tile_cols.saturating_mul(shifted_tile_rows)
        || shifted_mins.len() < shifted_tile_cols.saturating_mul(shifted_tile_rows)
        || cell_mins.len() < cell_cols.saturating_mul(cell_rows)
        || cell_maxs.len() < cell_cols.saturating_mul(cell_rows)
    {
        return Err("cached grid arrays are smaller than dimensions".into());
    }

    let wide_reader = RowThresholdBitmaskWideReader::default();
    let bitmask16_reader = RowThresholdBitmask16Reader::default();
    let threshold_u32 = u32::from(threshold);
    let mut y0 = 0usize;
    while y0 < height {
        let y1 = (y0 + shift).min(height);
        let tile_y = (y0 / tile_size).min(tile_rows - 1);
        let shifted_tile_y = ((y0 + shift) / tile_size).min(shifted_tile_rows - 1);
        let cell_row = y0 / shift;
        let cell_row_base = cell_row * cell_cols;
        let mut x0 = 0usize;
        while x0 < width {
            let x1 = (x0 + shift).min(width);
            let cell_index = x0 / shift;
            let Some(active) = direct_bitpack_cell_activity(
                cell_index,
                cell_row_base,
                tile_y,
                shifted_tile_y,
                tile_cols,
                shifted_tile_cols,
                threshold_u32,
                min_range,
                mixed_cell_min_range,
                tile_backgrounds,
                tile_ranges,
                tile_mins,
                shifted_backgrounds,
                shifted_ranges,
                shifted_mins,
                cell_mins,
                cell_maxs,
            ) else {
                x0 += shift;
                continue;
            };

            report.active_cells += 1;
            report.candidate_pixels += (x1 - x0).saturating_mul(y1 - y0);
            if active.full_cell {
                report.full_cells += 1;
                let row_mask = bit_mask_u16(x1 - x0);
                for y in y0..y1 {
                    let packed_base = y * row_stride_bytes;
                    let dst = packed_base + (x0 >> 3);
                    packed[dst] |= row_mask as u8;
                    if x1 - x0 > 8 {
                        packed[dst + 1] |= (row_mask >> 8) as u8;
                    }
                    report.mask_pixels += x1 - x0;
                }
                x0 += shift;
                continue;
            }

            if cell_min_dark > 0
                && !cell_has_min_dark_pixels(
                    luma,
                    width,
                    x0,
                    x1,
                    y0,
                    y1,
                    active.cutoff,
                    cell_min_dark,
                )
            {
                x0 += shift;
                continue;
            }

            report.mixed_cells += 1;
            if x1 - x0 == 16 && x0 + 16 <= width {
                let mut group_count = 1usize;
                while group_count < 4 {
                    let next_x0 = x0 + group_count * shift;
                    let next_x1 = (next_x0 + shift).min(width);
                    if next_x1 - next_x0 != 16 || next_x0 + 16 > width {
                        break;
                    }
                    let next_cell_index = cell_index + group_count;
                    let Some(next) = direct_bitpack_cell_activity(
                        next_cell_index,
                        cell_row_base,
                        tile_y,
                        shifted_tile_y,
                        tile_cols,
                        shifted_tile_cols,
                        threshold_u32,
                        min_range,
                        mixed_cell_min_range,
                        tile_backgrounds,
                        tile_ranges,
                        tile_mins,
                        shifted_backgrounds,
                        shifted_ranges,
                        shifted_mins,
                        cell_mins,
                        cell_maxs,
                    ) else {
                        break;
                    };
                    if next.full_cell || next.cutoff != active.cutoff {
                        break;
                    }
                    if cell_min_dark > 0
                        && !cell_has_min_dark_pixels(
                            luma,
                            width,
                            next_x0,
                            next_x1,
                            y0,
                            y1,
                            next.cutoff,
                            cell_min_dark,
                        )
                    {
                        break;
                    }
                    group_count += 1;
                }
                report.mixed_cells += group_count - 1;
                report.active_cells += group_count - 1;
                report.candidate_pixels += (group_count - 1) * 16 * (y1 - y0);
                for y in y0..y1 {
                    let row_base = y * width;
                    let packed_base = y * row_stride_bytes;
                    report.threshold_chunks16 += group_count;
                    let bits = if group_count == 1 {
                        u64::from(bitmask16_reader.read_bits(
                            RowThresholdBitmask16Args {
                                row: &luma[row_base..],
                                x0,
                                cutoff: active.cutoff,
                            },
                            bitmask16_scratch,
                        ))
                    } else {
                        wide_reader.read_same_cutoff_bits_u64(
                            RowThresholdBitmask64SameCutoffArgs {
                                gray: luma,
                                row_base,
                                x0,
                                cutoff: active.cutoff,
                                count: group_count,
                            },
                            wide_scratch,
                        )
                    };
                    if bits != 0 {
                        let dst = packed_base + (x0 >> 3);
                        for byte_index in 0..group_count * 2 {
                            let byte = (bits >> (byte_index * 8)) as u8;
                            if byte != 0 {
                                packed[dst + byte_index] |= byte;
                            }
                        }
                        report.mask_pixels += bits.count_ones() as usize;
                    }
                }
                x0 += group_count * shift;
                continue;
            }

            for y in y0..y1 {
                let row_base = y * width;
                let packed_base = y * row_stride_bytes;
                for x in x0..x1 {
                    if luma[row_base + x] <= active.cutoff {
                        let packed_index = packed_base + (x >> 3);
                        packed[packed_index] |= 1 << (x & 7);
                        report.mask_pixels += 1;
                    }
                }
            }
            x0 += shift;
        }
        y0 += shift;
    }
    Ok(report)
}

#[allow(clippy::too_many_arguments)]
fn adaptive_v1_emit_min_range(
    width: usize,
    height: usize,
    threshold: u8,
    min_range: u8,
    mixed_cell_min_range: u8,
    tile_backgrounds: &[u32],
    tile_ranges: &[u8],
    tile_mins: &[u8],
    shifted_backgrounds: &[u32],
    shifted_ranges: &[u8],
    shifted_mins: &[u8],
    cell_mins: &[u8],
    cell_maxs: &[u8],
) -> u8 {
    if min_range != 10 || width == 0 || height == 0 {
        return min_range;
    }
    let tile_size = MASK_TILE;
    let shift = tile_size / 2;
    let tile_cols = width.div_ceil(tile_size);
    let tile_rows = height.div_ceil(tile_size);
    let shifted_tile_cols = (width + shift).div_ceil(tile_size);
    let shifted_tile_rows = (height + shift).div_ceil(tile_size);
    let cell_cols = width.div_ceil(shift);
    let cell_rows = height.div_ceil(shift);
    if tile_backgrounds.len() < tile_cols.saturating_mul(tile_rows)
        || tile_ranges.len() < tile_cols.saturating_mul(tile_rows)
        || tile_mins.len() < tile_cols.saturating_mul(tile_rows)
        || shifted_backgrounds.len() < shifted_tile_cols.saturating_mul(shifted_tile_rows)
        || shifted_ranges.len() < shifted_tile_cols.saturating_mul(shifted_tile_rows)
        || shifted_mins.len() < shifted_tile_cols.saturating_mul(shifted_tile_rows)
        || cell_mins.len() < cell_cols.saturating_mul(cell_rows)
        || cell_maxs.len() < cell_cols.saturating_mul(cell_rows)
    {
        return min_range;
    }

    let threshold_u32 = u32::from(threshold);
    let mut active_cells = 0usize;
    let mut full_cells = 0usize;
    let mut y0 = 0usize;
    while y0 < height {
        let tile_y = (y0 / tile_size).min(tile_rows - 1);
        let shifted_tile_y = ((y0 + shift) / tile_size).min(shifted_tile_rows - 1);
        let cell_row = y0 / shift;
        let cell_row_base = cell_row * cell_cols;
        let mut x0 = 0usize;
        while x0 < width {
            let cell_index = x0 / shift;
            if let Some(active) = direct_bitpack_cell_activity(
                cell_index,
                cell_row_base,
                tile_y,
                shifted_tile_y,
                tile_cols,
                shifted_tile_cols,
                threshold_u32,
                min_range,
                mixed_cell_min_range,
                tile_backgrounds,
                tile_ranges,
                tile_mins,
                shifted_backgrounds,
                shifted_ranges,
                shifted_mins,
                cell_mins,
                cell_maxs,
            ) {
                active_cells += 1;
                full_cells += usize::from(active.full_cell);
            }
            x0 += shift;
        }
        y0 += shift;
    }

    if active_cells > 1000 && full_cells < 200 {
        14
    } else {
        min_range
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_dual_grid_direct_bitpack_fused_stream_cc(
    luma: &[u8],
    width: usize,
    height: usize,
    row_stride_bytes: usize,
    threshold: u8,
    min_range: u8,
    mixed_cell_min_range: u8,
    cell_min_dark: usize,
    merge_gap: u32,
    write_packed: bool,
    tile_backgrounds: &[u32],
    tile_ranges: &[u8],
    tile_mins: &[u8],
    shifted_backgrounds: &[u32],
    shifted_ranges: &[u8],
    shifted_mins: &[u8],
    cell_mins: &[u8],
    cell_maxs: &[u8],
    packed: &mut Vec<u8>,
    bitmask16_scratch: &mut RowThresholdBitmask16Scratch,
    wide_scratch: &mut RowThresholdBitmaskWideScratch,
    band_rows: &mut Vec<Vec<ComponentRunSpan>>,
    previous: &mut Vec<ComponentRunSpan>,
    label_scratch: &mut ComponentRunOnlineLabelScratch,
    parent: &mut Vec<usize>,
    x0_bounds: &mut Vec<usize>,
    y0_bounds: &mut Vec<usize>,
    x1_bounds: &mut Vec<usize>,
    y1_bounds: &mut Vec<usize>,
    pixels: &mut Vec<usize>,
    final_pixels: &mut Vec<usize>,
    output_runs: &mut Vec<ComponentRunSpan>,
    output_row_offsets: &mut Vec<usize>,
) -> Result<(DirectBitpackEmitReport, CcReport), Box<dyn Error>> {
    let pixels_len = width.saturating_mul(height);
    if luma.len() < pixels_len {
        return Err("luma source is smaller than dimensions".into());
    }
    if write_packed {
        packed.resize(row_stride_bytes.saturating_mul(height), 0);
    } else {
        packed.clear();
    }
    let mut report = DirectBitpackEmitReport {
        cleared_bytes: packed.len(),
        ..DirectBitpackEmitReport::default()
    };
    if write_packed {
        packed.fill(0);
    }
    if width == 0 || height == 0 {
        return Ok((DirectBitpackEmitReport::default(), CcReport::default()));
    }

    let tile_size = MASK_TILE;
    let shift = tile_size / 2;
    let tile_cols = width.div_ceil(tile_size);
    let tile_rows = height.div_ceil(tile_size);
    let shifted_tile_cols = (width + shift).div_ceil(tile_size);
    let shifted_tile_rows = (height + shift).div_ceil(tile_size);
    let cell_cols = width.div_ceil(shift);
    let cell_rows = height.div_ceil(shift);
    if tile_backgrounds.len() < tile_cols.saturating_mul(tile_rows)
        || tile_ranges.len() < tile_cols.saturating_mul(tile_rows)
        || tile_mins.len() < tile_cols.saturating_mul(tile_rows)
        || shifted_backgrounds.len() < shifted_tile_cols.saturating_mul(shifted_tile_rows)
        || shifted_ranges.len() < shifted_tile_cols.saturating_mul(shifted_tile_rows)
        || shifted_mins.len() < shifted_tile_cols.saturating_mul(shifted_tile_rows)
        || cell_mins.len() < cell_cols.saturating_mul(cell_rows)
        || cell_maxs.len() < cell_cols.saturating_mul(cell_rows)
    {
        return Err("cached grid arrays are smaller than dimensions".into());
    }

    let wide_reader = RowThresholdBitmaskWideReader::default();
    let bitmask16_reader = RowThresholdBitmask16Reader::default();
    let threshold_u32 = u32::from(threshold);
    let labeler = ComponentRunOnlineBoundsLabeler::new(ComponentRunOnlineLabelConfig {
        merge_gap,
        reuse_identical_previous_row: true,
        resolve_first_previous_label: true,
    });
    parent.clear();
    x0_bounds.clear();
    y0_bounds.clear();
    x1_bounds.clear();
    y1_bounds.clear();
    pixels.clear();
    parent.push(0);
    x0_bounds.push(0);
    y0_bounds.push(0);
    x1_bounds.push(0);
    y1_bounds.push(0);
    pixels.push(0);
    previous.clear();
    output_runs.clear();
    output_row_offsets.clear();
    output_row_offsets.resize(height.saturating_add(1), 0);
    let mut cc_report = CcReport::default();

    let mut y_block = 0usize;
    while y_block < height {
        let y_end = (y_block + shift).min(height);
        let band_height = y_end - y_block;
        ensure_band_rows(band_rows, band_height);
        for row in band_rows.iter_mut().take(band_height) {
            row.clear();
        }

        let tile_y = (y_block / tile_size).min(tile_rows - 1);
        let shifted_tile_y = ((y_block + shift) / tile_size).min(shifted_tile_rows - 1);
        let cell_row = y_block / shift;
        let cell_row_base = cell_row * cell_cols;
        let mut x = 0usize;
        while x < width {
            let x_end = (x + shift).min(width);
            let cell_index = x / shift;
            let Some(active) = direct_bitpack_cell_activity(
                cell_index,
                cell_row_base,
                tile_y,
                shifted_tile_y,
                tile_cols,
                shifted_tile_cols,
                threshold_u32,
                min_range,
                mixed_cell_min_range,
                tile_backgrounds,
                tile_ranges,
                tile_mins,
                shifted_backgrounds,
                shifted_ranges,
                shifted_mins,
                cell_mins,
                cell_maxs,
            ) else {
                x += shift;
                continue;
            };

            report.active_cells += 1;
            report.candidate_pixels += (x_end - x).saturating_mul(band_height);
            if active.full_cell {
                report.full_cells += 1;
                let row_mask = bit_mask_u16(x_end - x);
                for y in y_block..y_end {
                    if write_packed {
                        let packed_base = y * row_stride_bytes;
                        let dst = packed_base + (x >> 3);
                        packed[dst] |= row_mask as u8;
                        if x_end - x > 8 {
                            packed[dst + 1] |= (row_mask >> 8) as u8;
                        }
                    }
                    push_component_run_merged(&mut band_rows[y - y_block], y, x, x_end);
                    report.mask_pixels += x_end - x;
                }
                x += shift;
                continue;
            }

            if cell_min_dark > 0
                && !cell_has_min_dark_pixels(
                    luma,
                    width,
                    x,
                    x_end,
                    y_block,
                    y_end,
                    active.cutoff,
                    cell_min_dark,
                )
            {
                x += shift;
                continue;
            }

            report.mixed_cells += 1;
            if x_end - x == 16 && x + 16 <= width {
                let mut group_count = 1usize;
                while group_count < 4 {
                    let next_x = x + group_count * shift;
                    let next_x_end = (next_x + shift).min(width);
                    if next_x_end - next_x != 16 || next_x + 16 > width {
                        break;
                    }
                    let next_cell_index = cell_index + group_count;
                    let Some(next) = direct_bitpack_cell_activity(
                        next_cell_index,
                        cell_row_base,
                        tile_y,
                        shifted_tile_y,
                        tile_cols,
                        shifted_tile_cols,
                        threshold_u32,
                        min_range,
                        mixed_cell_min_range,
                        tile_backgrounds,
                        tile_ranges,
                        tile_mins,
                        shifted_backgrounds,
                        shifted_ranges,
                        shifted_mins,
                        cell_mins,
                        cell_maxs,
                    ) else {
                        break;
                    };
                    if next.full_cell || next.cutoff != active.cutoff {
                        break;
                    }
                    if cell_min_dark > 0
                        && !cell_has_min_dark_pixels(
                            luma,
                            width,
                            next_x,
                            next_x_end,
                            y_block,
                            y_end,
                            next.cutoff,
                            cell_min_dark,
                        )
                    {
                        break;
                    }
                    group_count += 1;
                }
                report.mixed_cells += group_count - 1;
                report.active_cells += group_count - 1;
                report.candidate_pixels += (group_count - 1) * 16 * band_height;
                for y in y_block..y_end {
                    let row_base = y * width;
                    report.threshold_chunks16 += group_count;
                    let bits = if group_count == 1 {
                        u64::from(bitmask16_reader.read_bits(
                            RowThresholdBitmask16Args {
                                row: &luma[row_base..],
                                x0: x,
                                cutoff: active.cutoff,
                            },
                            bitmask16_scratch,
                        ))
                    } else {
                        wide_reader.read_same_cutoff_bits_u64(
                            RowThresholdBitmask64SameCutoffArgs {
                                gray: luma,
                                row_base,
                                x0: x,
                                cutoff: active.cutoff,
                                count: group_count,
                            },
                            wide_scratch,
                        )
                    };
                    if bits != 0 {
                        if write_packed {
                            let packed_base = y * row_stride_bytes;
                            let dst = packed_base + (x >> 3);
                            for byte_index in 0..group_count * 2 {
                                let byte = (bits >> (byte_index * 8)) as u8;
                                if byte != 0 {
                                    packed[dst + byte_index] |= byte;
                                }
                            }
                        }
                        push_bits_as_component_runs(
                            &mut band_rows[y - y_block],
                            y,
                            x,
                            bits,
                            group_count * 16,
                        );
                        report.mask_pixels += bits.count_ones() as usize;
                    }
                }
                x += group_count * shift;
                continue;
            }

            for y in y_block..y_end {
                let row_base = y * width;
                let mut bits = 0u64;
                for xx in x..x_end {
                    if luma[row_base + xx] <= active.cutoff {
                        let local_x = xx - x;
                        if write_packed {
                            packed[y * row_stride_bytes + (xx >> 3)] |= 1 << (xx & 7);
                        }
                        bits |= 1u64 << local_x;
                    }
                }
                if bits != 0 {
                    push_bits_as_component_runs(&mut band_rows[y - y_block], y, x, bits, x_end - x);
                    report.mask_pixels += bits.count_ones() as usize;
                }
            }
            x += shift;
        }

        for (local_y, current) in band_rows.iter_mut().take(band_height).enumerate() {
            let y = y_block + local_y;
            output_row_offsets[y] = output_runs.len();
            cc_report.run_count = cc_report.run_count.saturating_add(current.len());
            cc_report.mask_pixels = cc_report.mask_pixels.saturating_add(
                current
                    .iter()
                    .map(|run| run.end_x.saturating_sub(run.start_x) as usize)
                    .sum::<usize>(),
            );
            if current.is_empty() {
                previous.clear();
                continue;
            }
            let report = labeler.apply(
                ComponentRunOnlineBoundsLabelArgs {
                    current_runs: current.as_mut_slice(),
                    previous_runs: previous.as_slice(),
                    parent,
                    x0: x0_bounds,
                    y0: y0_bounds,
                    x1: x1_bounds,
                    y1: y1_bounds,
                    pixels,
                },
                label_scratch,
            )?;
            cc_report.unions = cc_report.unions.saturating_add(report.union_count);
            cc_report.finds = cc_report.finds.saturating_add(report.find_count);
            cc_report.prev_scans = cc_report
                .prev_scans
                .saturating_add(report.previous_scan_count);
            cc_report.same_hit_rows = cc_report
                .same_hit_rows
                .saturating_add(usize::from(report.same_hit_row));
            previous.clear();
            previous.extend_from_slice(current);
            output_runs.extend_from_slice(current);
        }
        y_block += shift;
    }
    if let Some(last) = output_row_offsets.last_mut() {
        *last = output_runs.len();
    }

    cc_report.labels = count_rooted_components(parent, pixels, final_pixels, &mut cc_report);
    Ok((report, cc_report))
}

fn ensure_band_rows(rows: &mut Vec<Vec<ComponentRunSpan>>, len: usize) {
    if rows.len() < len {
        rows.resize_with(len, Vec::new);
    }
}

fn push_component_run_merged(
    runs: &mut Vec<ComponentRunSpan>,
    y: usize,
    start_x: usize,
    end_x: usize,
) {
    if start_x >= end_x {
        return;
    }
    if let Some(last) = runs.last_mut()
        && last.end_x as usize >= start_x
    {
        last.end_x = last.end_x.max(end_x as u32);
        return;
    }
    runs.push(ComponentRunSpan {
        y: y as u32,
        start_x: start_x as u32,
        end_x: end_x as u32,
        label: 0,
    });
}

fn push_bits_as_component_runs(
    runs: &mut Vec<ComponentRunSpan>,
    y: usize,
    base_x: usize,
    bits: u64,
    bit_count: usize,
) {
    let valid_mask = if bit_count >= 64 {
        u64::MAX
    } else {
        (1u64 << bit_count) - 1
    };
    let mut remaining = bits & valid_mask;
    while remaining != 0 {
        let start = remaining.trailing_zeros() as usize;
        let shifted = remaining >> start;
        let len = (!shifted).trailing_zeros() as usize;
        let end = (start + len).min(bit_count);
        push_component_run_merged(runs, y, base_x + start, base_x + end);
        let run_len = end - start;
        let run_mask = if run_len >= 64 {
            u64::MAX
        } else {
            ((1u64 << run_len) - 1) << start
        };
        remaining &= !run_mask;
    }
}

#[derive(Clone, Copy, Debug)]
struct DirectBitpackCellActivity {
    cutoff: u8,
    full_cell: bool,
}

#[allow(clippy::too_many_arguments)]
fn direct_bitpack_cell_activity(
    cell_index: usize,
    cell_row_base: usize,
    tile_y: usize,
    shifted_tile_y: usize,
    tile_cols: usize,
    shifted_tile_cols: usize,
    threshold_u32: u32,
    min_range: u8,
    mixed_cell_min_range: u8,
    tile_backgrounds: &[u32],
    tile_ranges: &[u8],
    tile_mins: &[u8],
    shifted_backgrounds: &[u32],
    shifted_ranges: &[u8],
    shifted_mins: &[u8],
    cell_mins: &[u8],
    cell_maxs: &[u8],
) -> Option<DirectBitpackCellActivity> {
    let tile_col = cell_index / 2;
    let shifted_tile_col = cell_index.div_ceil(2);
    let tile_index = tile_y * tile_cols + tile_col.min(tile_cols.saturating_sub(1));
    let shifted_index = shifted_tile_y * shifted_tile_cols
        + shifted_tile_col.min(shifted_tile_cols.saturating_sub(1));
    let tile_bg = tile_backgrounds[tile_index];
    let shifted_bg = shifted_backgrounds[shifted_index];
    if tile_ranges[tile_index] < min_range
        || shifted_ranges[shifted_index] < min_range
        || tile_bg < threshold_u32
        || shifted_bg < threshold_u32
    {
        return None;
    }
    let cutoff = tile_bg
        .saturating_sub(threshold_u32)
        .min(shifted_bg.saturating_sub(threshold_u32))
        .min(255) as u8;
    if tile_mins[tile_index] > cutoff || shifted_mins[shifted_index] > cutoff {
        return None;
    }

    let cell_stat_index = cell_row_base + cell_index;
    let cell_min = cell_mins[cell_stat_index];
    if cell_min > cutoff {
        return None;
    }
    let cell_max = cell_maxs[cell_stat_index];
    let full_cell = cell_max <= cutoff;
    if !full_cell && cell_max.saturating_sub(cell_min) < mixed_cell_min_range {
        return None;
    }
    Some(DirectBitpackCellActivity { cutoff, full_cell })
}

fn cell_has_min_dark_pixels(
    luma: &[u8],
    width: usize,
    x0: usize,
    x1: usize,
    y0: usize,
    y1: usize,
    cutoff: u8,
    min_dark: usize,
) -> bool {
    let mut count = 0usize;
    for y in y0..y1 {
        let row_base = y * width;
        for x in x0..x1 {
            count += usize::from(luma[row_base + x] <= cutoff);
            if count >= min_dark {
                return true;
            }
        }
    }
    false
}

fn bit_mask_u16(bits: usize) -> u16 {
    if bits >= 16 {
        u16::MAX
    } else {
        (1u16 << bits) - 1
    }
}

fn emit_row_runs_from_bitpack(
    packed: &[u8],
    width: usize,
    height: usize,
    row_stride_bytes: usize,
    runs: &mut Vec<ComponentRunSpan>,
    row_offsets: &mut Vec<usize>,
) -> usize {
    runs.clear();
    row_offsets.clear();
    row_offsets.reserve(height.saturating_add(1));
    let mut mask_pixels = 0usize;
    for y in 0..height {
        row_offsets.push(runs.len());
        let row_base = y.saturating_mul(row_stride_bytes);
        let row = &packed[row_base..row_base + row_stride_bytes];
        let mut x = 0usize;
        while x < width {
            let start = loop {
                let byte_index = x >> 3;
                if byte_index >= row_stride_bytes {
                    break width;
                }
                let bit_offset = x & 7;
                let byte = row[byte_index] & !low_bits_u8(bit_offset);
                if byte != 0 {
                    break byte_index * 8 + byte.trailing_zeros() as usize;
                }
                x = (byte_index + 1) * 8;
            };
            if start >= width {
                break;
            }
            x = start;
            let end = loop {
                let byte_index = x >> 3;
                if byte_index >= row_stride_bytes || x >= width {
                    break width;
                }
                let bit_offset = x & 7;
                let valid_bits = (width.saturating_sub(byte_index * 8)).min(8);
                let valid_mask = low_bits_u8(valid_bits);
                let byte = (row[byte_index] & valid_mask) | low_bits_u8(bit_offset);
                if byte != valid_mask {
                    let zero_bits = (!byte) & valid_mask;
                    break byte_index * 8 + zero_bits.trailing_zeros() as usize;
                }
                x = (byte_index + 1) * 8;
            };
            let end = end.min(width);
            mask_pixels = mask_pixels.saturating_add(end.saturating_sub(start));
            runs.push(ComponentRunSpan {
                y: y as u32,
                start_x: start as u32,
                end_x: end as u32,
                label: 0,
            });
            x = end;
        }
    }
    row_offsets.push(runs.len());
    mask_pixels
}

fn low_bits_u8(bits: usize) -> u8 {
    if bits >= 8 {
        u8::MAX
    } else {
        (1u8 << bits) - 1
    }
}

fn copy_record_runs_to_span_runs(
    source_runs: &[ComponentRunRecord],
    source_row_offsets: &[usize],
    runs: &mut Vec<ComponentRunSpan>,
    row_offsets: &mut Vec<usize>,
) {
    runs.clear();
    row_offsets.clear();
    row_offsets.extend_from_slice(source_row_offsets);
    runs.extend(source_runs.iter().map(|run| ComponentRunSpan {
        y: run.y as u32,
        start_x: run.x0 as u32,
        end_x: run.x1 as u32,
        label: 0,
    }));
}

#[derive(Clone, Copy, Debug, Default)]
struct CcReport {
    labels: usize,
    run_count: usize,
    mask_pixels: usize,
    unions: usize,
    finds: usize,
    prev_scans: usize,
    same_hit_rows: usize,
}

#[allow(clippy::too_many_arguments)]
fn label_component_span_runs(
    runs: &[ComponentRunSpan],
    row_offsets: &[usize],
    merge_gap: u32,
    current: &mut Vec<ComponentRunSpan>,
    previous: &mut Vec<ComponentRunSpan>,
    scratch: &mut ComponentRunOnlineLabelScratch,
    parent: &mut Vec<usize>,
    x0: &mut Vec<usize>,
    y0: &mut Vec<usize>,
    x1: &mut Vec<usize>,
    y1: &mut Vec<usize>,
    pixels: &mut Vec<usize>,
    final_pixels: &mut Vec<usize>,
) -> Result<CcReport, Box<dyn Error>> {
    let labeler = ComponentRunOnlineBoundsLabeler::new(ComponentRunOnlineLabelConfig {
        merge_gap,
        reuse_identical_previous_row: true,
        resolve_first_previous_label: true,
    });
    parent.clear();
    x0.clear();
    y0.clear();
    x1.clear();
    y1.clear();
    pixels.clear();
    parent.push(0);
    x0.push(0);
    y0.push(0);
    x1.push(0);
    y1.push(0);
    pixels.push(0);
    current.clear();
    previous.clear();
    let mut out = CcReport::default();
    for y in 0..row_offsets.len().saturating_sub(1) {
        current.clear();
        current.extend_from_slice(&runs[row_offsets[y]..row_offsets[y + 1]]);
        let report = labeler.apply(
            ComponentRunOnlineBoundsLabelArgs {
                current_runs: current.as_mut_slice(),
                previous_runs: previous.as_slice(),
                parent,
                x0,
                y0,
                x1,
                y1,
                pixels,
            },
            scratch,
        )?;
        out.unions = out.unions.saturating_add(report.union_count);
        out.finds = out.finds.saturating_add(report.find_count);
        out.prev_scans = out.prev_scans.saturating_add(report.previous_scan_count);
        out.same_hit_rows = out
            .same_hit_rows
            .saturating_add(usize::from(report.same_hit_row));
        previous.clear();
        previous.extend_from_slice(current);
    }
    out.labels = count_rooted_components(parent, pixels, final_pixels, &mut out);
    Ok(out)
}

#[allow(clippy::too_many_arguments)]
fn label_bitpacked_streaming_runs(
    packed: &[u8],
    width: usize,
    height: usize,
    row_stride_bytes: usize,
    merge_gap: u32,
    current: &mut Vec<ComponentRunSpan>,
    previous: &mut Vec<ComponentRunSpan>,
    scratch: &mut ComponentRunOnlineLabelScratch,
    parent: &mut Vec<usize>,
    x0: &mut Vec<usize>,
    y0: &mut Vec<usize>,
    x1: &mut Vec<usize>,
    y1: &mut Vec<usize>,
    pixels: &mut Vec<usize>,
    final_pixels: &mut Vec<usize>,
) -> Result<CcReport, Box<dyn Error>> {
    if packed.len() < row_stride_bytes.saturating_mul(height) {
        return Err("packed mask is smaller than dimensions".into());
    }

    let labeler = ComponentRunOnlineBoundsLabeler::new(ComponentRunOnlineLabelConfig {
        merge_gap,
        reuse_identical_previous_row: true,
        resolve_first_previous_label: true,
    });
    parent.clear();
    x0.clear();
    y0.clear();
    x1.clear();
    y1.clear();
    pixels.clear();
    parent.push(0);
    x0.push(0);
    y0.push(0);
    x1.push(0);
    y1.push(0);
    pixels.push(0);
    current.clear();
    previous.clear();

    let mut out = CcReport::default();
    for y in 0..height {
        current.clear();
        let mask_pixels = emit_row_runs_from_bitpack_row(
            &packed[y * row_stride_bytes..(y + 1) * row_stride_bytes],
            width,
            y,
            current,
        );
        out.mask_pixels = out.mask_pixels.saturating_add(mask_pixels);
        out.run_count = out.run_count.saturating_add(current.len());
        let report = labeler.apply(
            ComponentRunOnlineBoundsLabelArgs {
                current_runs: current.as_mut_slice(),
                previous_runs: previous.as_slice(),
                parent,
                x0,
                y0,
                x1,
                y1,
                pixels,
            },
            scratch,
        )?;
        out.unions = out.unions.saturating_add(report.union_count);
        out.finds = out.finds.saturating_add(report.find_count);
        out.prev_scans = out.prev_scans.saturating_add(report.previous_scan_count);
        out.same_hit_rows = out
            .same_hit_rows
            .saturating_add(usize::from(report.same_hit_row));
        previous.clear();
        previous.extend_from_slice(current);
    }
    out.labels = count_rooted_components(parent, pixels, final_pixels, &mut out);
    Ok(out)
}

fn emit_row_runs_from_bitpack_row(
    row: &[u8],
    width: usize,
    y: usize,
    runs: &mut Vec<ComponentRunSpan>,
) -> usize {
    let mut mask_pixels = 0usize;
    let row_stride_bytes = width.div_ceil(8);
    let mut x = 0usize;
    while x < width {
        let start = loop {
            let byte_index = x >> 3;
            if byte_index >= row_stride_bytes {
                break width;
            }
            let bit_offset = x & 7;
            let byte = row[byte_index] & !low_bits_u8(bit_offset);
            if byte != 0 {
                break byte_index * 8 + byte.trailing_zeros() as usize;
            }
            x = (byte_index + 1) * 8;
        };
        if start >= width {
            break;
        }
        x = start;
        let end = loop {
            let byte_index = x >> 3;
            if byte_index >= row_stride_bytes || x >= width {
                break width;
            }
            let bit_offset = x & 7;
            let valid_bits = (width.saturating_sub(byte_index * 8)).min(8);
            let valid_mask = low_bits_u8(valid_bits);
            let byte = (row[byte_index] & valid_mask) | low_bits_u8(bit_offset);
            if byte != valid_mask {
                let zero_bits = (!byte) & valid_mask;
                break byte_index * 8 + zero_bits.trailing_zeros() as usize;
            }
            x = (byte_index + 1) * 8;
        };
        let end = end.min(width);
        mask_pixels = mask_pixels.saturating_add(end.saturating_sub(start));
        runs.push(ComponentRunSpan {
            y: y as u32,
            start_x: start as u32,
            end_x: end as u32,
            label: 0,
        });
        x = end;
    }
    mask_pixels
}

#[allow(clippy::too_many_arguments)]
fn label_bitpacked_image_components(
    packed: &[u8],
    width: usize,
    height: usize,
    row_stride_bytes: usize,
    current_labels: &mut Vec<usize>,
    previous_labels: &mut Vec<usize>,
    parent: &mut Vec<usize>,
    x0: &mut Vec<usize>,
    y0: &mut Vec<usize>,
    x1: &mut Vec<usize>,
    y1: &mut Vec<usize>,
    pixels: &mut Vec<usize>,
    final_x0: &mut Vec<usize>,
    final_y0: &mut Vec<usize>,
    final_x1: &mut Vec<usize>,
    final_y1: &mut Vec<usize>,
    final_pixels: &mut Vec<usize>,
) -> Result<CcReport, Box<dyn Error>> {
    if packed.len() < row_stride_bytes.saturating_mul(height) {
        return Err("packed mask is smaller than dimensions".into());
    }

    current_labels.resize(width, 0);
    previous_labels.resize(width, 0);
    current_labels.fill(0);
    previous_labels.fill(0);
    parent.clear();
    x0.clear();
    y0.clear();
    x1.clear();
    y1.clear();
    pixels.clear();
    parent.push(0);
    x0.push(0);
    y0.push(0);
    x1.push(0);
    y1.push(0);
    pixels.push(0);

    let mut out = CcReport::default();
    let mut mask_pixels = 0usize;
    for y in 0..height {
        current_labels.fill(0);
        let row_base = y.saturating_mul(row_stride_bytes);
        let row = &packed[row_base..row_base + row_stride_bytes];
        for (byte_index, byte) in row.iter().copied().enumerate() {
            let byte_x = byte_index * 8;
            if byte_x >= width {
                break;
            }
            let valid_bits = width.saturating_sub(byte_x).min(8);
            let mut bits = byte & low_bits_u8(valid_bits);
            while bits != 0 {
                let bit = bits.trailing_zeros() as usize;
                let x = byte_x + bit;
                bits &= bits - 1;
                mask_pixels += 1;

                let left = if x > 0 { current_labels[x - 1] } else { 0 };
                let up_left = if x > 0 { previous_labels[x - 1] } else { 0 };
                let up = previous_labels[x];
                let up_right = if x + 1 < width {
                    previous_labels[x + 1]
                } else {
                    0
                };

                let label = if left != 0 {
                    left
                } else if up_left != 0 {
                    up_left
                } else if up != 0 {
                    up
                } else if up_right != 0 {
                    up_right
                } else {
                    let label = parent.len();
                    parent.push(label);
                    x0.push(x);
                    y0.push(y);
                    x1.push(x);
                    y1.push(y);
                    pixels.push(0);
                    label
                };

                if left != 0 && left != label {
                    bitpack_cc_union(parent, label, left, &mut out);
                }
                if up_left != 0 && up_left != label {
                    bitpack_cc_union(parent, label, up_left, &mut out);
                }
                if up != 0 && up != label {
                    bitpack_cc_union(parent, label, up, &mut out);
                }
                if up_right != 0 && up_right != label {
                    bitpack_cc_union(parent, label, up_right, &mut out);
                }

                current_labels[x] = label;
                x0[label] = x0[label].min(x);
                y0[label] = y0[label].min(y);
                x1[label] = x1[label].max(x);
                y1[label] = y1[label].max(y);
                pixels[label] = pixels[label].saturating_add(1);
            }
        }
        std::mem::swap(current_labels, previous_labels);
    }

    final_x0.clear();
    final_y0.clear();
    final_x1.clear();
    final_y1.clear();
    final_pixels.clear();
    final_x0.resize(parent.len(), usize::MAX);
    final_y0.resize(parent.len(), usize::MAX);
    final_x1.resize(parent.len(), 0);
    final_y1.resize(parent.len(), 0);
    final_pixels.resize(parent.len(), 0);

    for label in 1..parent.len() {
        if pixels[label] == 0 {
            continue;
        }
        let root = bitpack_cc_find(parent, label, &mut out);
        final_x0[root] = final_x0[root].min(x0[label]);
        final_y0[root] = final_y0[root].min(y0[label]);
        final_x1[root] = final_x1[root].max(x1[label]);
        final_y1[root] = final_y1[root].max(y1[label]);
        final_pixels[root] = final_pixels[root].saturating_add(pixels[label]);
    }
    out.labels = final_pixels
        .iter()
        .skip(1)
        .filter(|pixels| **pixels != 0)
        .count();
    out.prev_scans = mask_pixels;
    Ok(out)
}

fn bitpack_cc_union(parent: &mut [usize], a: usize, b: usize, out: &mut CcReport) {
    out.unions = out.unions.saturating_add(1);
    let root_a = bitpack_cc_find(parent, a, out);
    let root_b = bitpack_cc_find(parent, b, out);
    if root_a == root_b {
        return;
    }
    let (keep, drop) = if root_a < root_b {
        (root_a, root_b)
    } else {
        (root_b, root_a)
    };
    parent[drop] = keep;
}

fn count_rooted_components(
    parent: &mut [usize],
    pixels: &[usize],
    final_pixels: &mut Vec<usize>,
    out: &mut CcReport,
) -> usize {
    final_pixels.clear();
    final_pixels.resize(parent.len(), 0);
    for label in 1..parent.len() {
        if pixels.get(label).copied().unwrap_or(0) == 0 {
            continue;
        }
        let root = bitpack_cc_find(parent, label, out);
        final_pixels[root] = final_pixels[root].saturating_add(pixels[label]);
    }
    final_pixels
        .iter()
        .skip(1)
        .filter(|pixels| **pixels != 0)
        .count()
}

fn bitpack_cc_find(parent: &mut [usize], mut label: usize, out: &mut CcReport) -> usize {
    out.finds = out.finds.saturating_add(1);
    let mut root = label;
    while parent[root] != root {
        root = parent[root];
    }
    while parent[label] != label {
        let next = parent[label];
        parent[label] = root;
        label = next;
    }
    root
}

fn reset_mask_scratch_flags(scratch: &mut MaskScratch) {
    scratch.runs_ready = false;
    scratch.labels_ready = false;
    scratch.labels_rooted = false;
    scratch.bounds_ready = false;
    scratch.geom_ready = false;
    scratch.chains_ready = false;
    scratch.extrema_ready = false;
}

fn pack_mask_bits(mask: &[u8], width: usize, height: usize, row_stride_bytes: usize) -> Vec<u8> {
    let mut packed = vec![0u8; row_stride_bytes.saturating_mul(height)];
    for y in 0..height {
        let row_base = y * width;
        let packed_base = y * row_stride_bytes;
        for x in 0..width {
            if mask[row_base + x] != 0 {
                packed[packed_base + (x >> 3)] |= 1 << (x & 7);
            }
        }
    }
    packed
}

fn count_row_runs_from_mask(mask: &[u8], width: usize, height: usize) -> usize {
    let mut runs = 0usize;
    for y in 0..height {
        let mut in_run = false;
        for value in &mask[y * width..(y + 1) * width] {
            if *value != 0 {
                if !in_run {
                    runs += 1;
                    in_run = true;
                }
            } else {
                in_run = false;
            }
        }
    }
    runs
}

fn write_debug_png(
    path: &PathBuf,
    mask: &[u8],
    width: usize,
    height: usize,
) -> Result<(), Box<dyn Error>> {
    let mut image = GrayImage::new(width as u32, height as u32);
    for y in 0..height {
        for x in 0..width {
            let value = if mask[y * width + x] == 0 { 0 } else { 255 };
            image.put_pixel(x as u32, y as u32, Luma([value]));
        }
    }
    image.save(path)?;
    Ok(())
}

fn write_debug_png_from_bitpack(
    path: &PathBuf,
    packed: &[u8],
    width: usize,
    height: usize,
) -> Result<(), Box<dyn Error>> {
    let row_stride_bytes = width.div_ceil(8);
    let mut image = GrayImage::new(width as u32, height as u32);
    for y in 0..height {
        let row_base = y * row_stride_bytes;
        for x in 0..width {
            let bit = packed[row_base + (x >> 3)] & (1 << (x & 7));
            let value = if bit == 0 { 0 } else { 255 };
            image.put_pixel(x as u32, y as u32, Luma([value]));
        }
    }
    image.save(path)?;
    Ok(())
}

#[allow(clippy::ptr_arg)]
fn write_meta(
    args: &Args,
    bitmask_path: &PathBuf,
    width: usize,
    height: usize,
    row_stride_bytes: usize,
    packed_bytes: usize,
    report: &MaskReport,
    load_once: Duration,
    reports: &[MaskReport],
) -> Result<(), Box<dyn Error>> {
    let mut file = File::create(args.output_dir.join("mask_meta.txt"))?;
    writeln!(file, "format=v1_row_major_lsb_bitpack")?;
    writeln!(file, "input={}", args.input.display())?;
    writeln!(file, "bitmask={}", bitmask_path.display())?;
    writeln!(file, "width={width}")?;
    writeln!(file, "height={height}")?;
    writeln!(file, "row_stride_bytes={row_stride_bytes}")?;
    writeln!(file, "packed_bytes={packed_bytes}")?;
    writeln!(file, "threshold={}", args.threshold)?;
    writeln!(file, "min_range={}", args.min_range)?;
    writeln!(file, "mixed_cell_min_range={}", args.mixed_cell_min_range)?;
    writeln!(file, "cell_min_dark={}", args.cell_min_dark)?;
    writeln!(file, "merge_gap={}", args.merge_gap)?;
    writeln!(file, "mode={}", args.mode.as_str())?;
    writeln!(file, "warmups={}", args.warmups)?;
    writeln!(file, "repeats={}", args.repeats)?;
    writeln!(file, "mask_pixels={}", report.mask_pixels)?;
    writeln!(file, "row_runs={}", report.row_runs)?;
    writeln!(file, "active_cells={}", report.active_cells)?;
    writeln!(file, "candidate_pixels={}", report.candidate_pixels)?;
    writeln!(file, "threshold_chunks16={}", report.threshold_chunks16)?;
    writeln!(file, "full_cells={}", report.full_cells)?;
    writeln!(file, "mixed_cells={}", report.mixed_cells)?;
    writeln!(file, "cleared_bytes={}", report.cleared_bytes)?;
    writeln!(file, "cc_run_count={}", report.cc_run_count)?;
    writeln!(file, "cc_labels={}", report.cc_labels)?;
    writeln!(file, "cc_unions={}", report.cc_unions)?;
    writeln!(file, "cc_finds={}", report.cc_finds)?;
    writeln!(file, "cc_prev_scans={}", report.cc_prev_scans)?;
    writeln!(file, "cc_same_hit_rows={}", report.cc_same_hit_rows)?;
    writeln!(file, "load_once_ms={:.6}", ms(load_once))?;
    write_stats(
        &mut file,
        "prepare",
        duration_stats(reports, |report| report.prepare),
    )?;
    write_stats(
        &mut file,
        "prepare_cell_stats",
        duration_stats(reports, |report| report.prepare_cell_stats),
    )?;
    write_stats(
        &mut file,
        "prepare_regular_grid",
        duration_stats(reports, |report| report.prepare_regular_grid),
    )?;
    write_stats(
        &mut file,
        "prepare_shifted_grid",
        duration_stats(reports, |report| report.prepare_shifted_grid),
    )?;
    write_stats(
        &mut file,
        "emit",
        duration_stats(reports, |report| report.emit),
    )?;
    write_stats(
        &mut file,
        "pack_bits",
        duration_stats(reports, |report| report.pack),
    )?;
    write_stats(
        &mut file,
        "cc_emit_runs",
        duration_stats(reports, |report| report.cc_emit_runs),
    )?;
    write_stats(
        &mut file,
        "cc_label",
        duration_stats(reports, |report| report.cc_label),
    )?;
    write_stats(
        &mut file,
        "v1_frontend_total",
        duration_stats(reports, v1_frontend_total),
    )?;
    write_stats(
        &mut file,
        "image_in_to_data_out",
        duration_stats(reports, |report| report.total),
    )?;
    Ok(())
}

fn write_timing_samples(path: &PathBuf, reports: &[MaskReport]) -> Result<(), Box<dyn Error>> {
    let mut file = File::create(path)?;
    writeln!(
        file,
        "sample,prepare_ms,prepare_cell_stats_ms,prepare_regular_grid_ms,prepare_shifted_grid_ms,emit_ms,pack_bits_ms,cc_emit_runs_ms,cc_label_ms,v1_frontend_total_ms,image_in_to_data_out_ms,detector_total_ms,detector_timing_total_ms,detector_source_setup_ms,detector_external_cc_ingest_prebuild_ms,detector_materialize_compact_runs_ms,detector_roi_quads_ms,detector_trace_compact_quads_ms,detector_append_hull_dp_quads_ms,detector_append_boundary_extrema_quads_ms,detector_predecode_edge_refine_ms,detector_quad_dedup_ms,detector_decode_base_ms,detector_build_primary_variants_ms,detector_filter_primary_variants_ms,detector_pregate_primary_variants_ms,detector_decode_primary_variants_ms,detector_decode_primary_core_ms,detector_failed_local_filter_build_ms,detector_failed_local_initial_filter_ms,detector_failed_local_edge_refine_build_ms,detector_failed_local_split_build_ms,detector_failed_local_transform_build_ms,detector_failed_local_refilter_ms,detector_failed_local_decode_ms,detector_failed_extra_perspective_build_ms,detector_failed_extra_perspective_decode_ms,detector_failed_fine_filter_build_ms,detector_failed_fine_decode_ms,detector_lattice_rescue_decode_ms,detector_prepare_supplemental_source_ms,detector_pregate_supplemental_source_ms,detector_build_supplemental_variants_ms,detector_pregate_supplemental_variants_ms,detector_decode_supplemental_variants_ms,detector_decode_post_ms,detector_final_postprocess_ms,detector_final_detection_dedup_ms,detector_final_geom_cleanup_ms,mask_pixels,row_runs,active_cells,candidate_pixels,threshold_chunks16,full_cells,mixed_cells,cleared_bytes,cc_run_count,cc_labels,cc_unions,cc_finds,cc_prev_scans,cc_same_hit_rows,detections,detector_trace_roi_count,detector_roi_quad_count_before_dedup,detector_roi_quad_count_after_dedup,detector_cc_run_count,detector_cc_label_count,detector_compact_run_count,detector_base_extra_decode_quad_count,detector_primary_variant_quad_count,detector_primary_core_added_detection_count,detector_failed_local_source_quad_count,detector_failed_local_variant_quad_count,detector_failed_local_split_generated_count,detector_failed_local_split_pregate_attempt_count,detector_failed_local_split_pregate_reject_count,detector_failed_local_split_accept_count,detector_failed_local_added_detection_count,detector_final_after_detection_dedup_count,detector_final_after_geom_cleanup_count"
    )?;
    for (index, report) in reports.iter().enumerate() {
        let fields = [
            index.to_string(),
            format!("{:.6}", ms(report.prepare)),
            format!("{:.6}", ms(report.prepare_cell_stats)),
            format!("{:.6}", ms(report.prepare_regular_grid)),
            format!("{:.6}", ms(report.prepare_shifted_grid)),
            format!("{:.6}", ms(report.emit)),
            format!("{:.6}", ms(report.pack)),
            format!("{:.6}", ms(report.cc_emit_runs)),
            format!("{:.6}", ms(report.cc_label)),
            format!("{:.6}", ms(v1_frontend_total(report))),
            format!("{:.6}", ms(report.total)),
            format!("{:.6}", ms(report.detector_total)),
            format!("{:.6}", ms(report.detector.total)),
            format!("{:.6}", ms(report.detector.source_setup)),
            format!("{:.6}", ms(report.detector.emit_trace_cc_runs)),
            format!("{:.6}", ms(report.detector.materialize_compact_runs)),
            format!("{:.6}", ms(report.detector.roi_quads)),
            format!("{:.6}", ms(report.detector.trace_compact_quads)),
            format!("{:.6}", ms(report.detector.append_hull_dp_quads)),
            format!("{:.6}", ms(report.detector.append_boundary_extrema_quads)),
            format!("{:.6}", ms(report.detector.predecode_edge_refine)),
            format!("{:.6}", ms(report.detector.quad_dedup)),
            format!("{:.6}", ms(report.detector.decode_base)),
            format!("{:.6}", ms(report.detector.build_primary_variants)),
            format!("{:.6}", ms(report.detector.filter_primary_variants)),
            format!("{:.6}", ms(report.detector.pregate_primary_variants)),
            format!("{:.6}", ms(report.detector.decode_primary_variants)),
            format!("{:.6}", ms(report.detector.decode_primary_core)),
            format!("{:.6}", ms(report.detector.failed_local_filter_build)),
            format!("{:.6}", ms(report.detector.failed_local_initial_filter)),
            format!("{:.6}", ms(report.detector.failed_local_edge_refine_build)),
            format!("{:.6}", ms(report.detector.failed_local_split_build)),
            format!("{:.6}", ms(report.detector.failed_local_transform_build)),
            format!("{:.6}", ms(report.detector.failed_local_refilter)),
            format!("{:.6}", ms(report.detector.failed_local_decode)),
            format!("{:.6}", ms(report.detector.failed_extra_perspective_build)),
            format!("{:.6}", ms(report.detector.failed_extra_perspective_decode)),
            format!("{:.6}", ms(report.detector.failed_fine_filter_build)),
            format!("{:.6}", ms(report.detector.failed_fine_decode)),
            format!("{:.6}", ms(report.detector.lattice_rescue_decode)),
            format!("{:.6}", ms(report.detector.prepare_supplemental_source)),
            format!("{:.6}", ms(report.detector.pregate_supplemental_source)),
            format!("{:.6}", ms(report.detector.build_supplemental_variants)),
            format!("{:.6}", ms(report.detector.pregate_supplemental_variants)),
            format!("{:.6}", ms(report.detector.decode_supplemental_variants)),
            format!("{:.6}", ms(report.detector.decode_post)),
            format!("{:.6}", ms(report.detector.final_postprocess)),
            format!("{:.6}", ms(report.detector.final_detection_dedup)),
            format!("{:.6}", ms(report.detector.final_geom_cleanup)),
            report.mask_pixels.to_string(),
            report.row_runs.to_string(),
            report.active_cells.to_string(),
            report.candidate_pixels.to_string(),
            report.threshold_chunks16.to_string(),
            report.full_cells.to_string(),
            report.mixed_cells.to_string(),
            report.cleared_bytes.to_string(),
            report.cc_run_count.to_string(),
            report.cc_labels.to_string(),
            report.cc_unions.to_string(),
            report.cc_finds.to_string(),
            report.cc_prev_scans.to_string(),
            report.cc_same_hit_rows.to_string(),
            report.detections.to_string(),
            report.detector.trace_roi_count.to_string(),
            report.detector.roi_quad_count_before_dedup.to_string(),
            report.detector.roi_quad_count_after_dedup.to_string(),
            report.detector.cc_run_count.to_string(),
            report.detector.cc_label_count.to_string(),
            report.detector.compact_run_count.to_string(),
            report.detector.base_extra_decode_quad_count.to_string(),
            report.detector.primary_variant_quad_count.to_string(),
            report
                .detector
                .primary_core_added_detection_count
                .to_string(),
            report.detector.failed_local_source_quad_count.to_string(),
            report.detector.failed_local_variant_quad_count.to_string(),
            report
                .detector
                .failed_local_split_generated_count
                .to_string(),
            report
                .detector
                .failed_local_split_pregate_attempt_count
                .to_string(),
            report
                .detector
                .failed_local_split_pregate_reject_count
                .to_string(),
            report.detector.failed_local_split_accept_count.to_string(),
            report
                .detector
                .failed_local_added_detection_count
                .to_string(),
            report
                .detector
                .final_after_detection_dedup_count
                .to_string(),
            report.detector.final_after_geom_cleanup_count.to_string(),
        ];
        writeln!(file, "{}", fields.join(","))?;
    }
    Ok(())
}

impl Args {
    fn parse() -> Result<Self, Box<dyn Error>> {
        let mut input = None;
        let mut output_dir = PathBuf::from("metrics/current/v1_mask_bitpack_cap012");
        let mut threshold = 5u8;
        let mut min_range = 10u8;
        let mut mixed_cell_min_range = 0u8;
        let mut cell_min_dark = 0usize;
        let mut merge_gap = 5u32;
        let mut warmups = 0usize;
        let mut repeats = 1usize;
        let mut mode = EmitMode::DirectBitpack;
        let mut iter = std::env::args_os().skip(1);
        while let Some(arg) = iter.next() {
            match arg.to_string_lossy().as_ref() {
                "--input" => input = Some(PathBuf::from(required(&mut iter, "--input")?)),
                "--output-dir" => output_dir = PathBuf::from(required(&mut iter, "--output-dir")?),
                "--threshold" => threshold = required_string(&mut iter, "--threshold")?.parse()?,
                "--min-range" => min_range = required_string(&mut iter, "--min-range")?.parse()?,
                "--mixed-cell-min-range" => {
                    mixed_cell_min_range =
                        required_string(&mut iter, "--mixed-cell-min-range")?.parse()?
                }
                "--cell-min-dark" => {
                    cell_min_dark = required_string(&mut iter, "--cell-min-dark")?.parse()?
                }
                "--merge-gap" => merge_gap = required_string(&mut iter, "--merge-gap")?.parse()?,
                "--warmups" => warmups = required_string(&mut iter, "--warmups")?.parse()?,
                "--repeats" => repeats = required_string(&mut iter, "--repeats")?.parse()?,
                "--mode" => mode = EmitMode::parse(&required_string(&mut iter, "--mode")?)?,
                "-h" | "--help" => {
                    println!(
                        "usage: v1_mask_bitpack --input image.pgm --output-dir out [--mode byte-pack|direct-bitpack|direct-bitpack-cc|direct-bitpack-image-cc|direct-bitpack-stream-cc|direct-bitpack-fused-cc|direct-bitpack-fused-cc-no-bitpack|v1-detector|rowrun|rowrun-cc] [--threshold 5] [--min-range 10] [--mixed-cell-min-range 10] [--cell-min-dark 0] [--warmups 10] [--repeats 100]"
                    );
                    std::process::exit(0);
                }
                other => return Err(format!("unknown argument: {other}").into()),
            }
        }
        Ok(Self {
            input: input.ok_or("--input is required")?,
            output_dir,
            threshold,
            min_range,
            mixed_cell_min_range,
            cell_min_dark,
            merge_gap,
            warmups,
            repeats,
            mode,
        })
    }
}

fn duration_stats(reports: &[MaskReport], get: impl Fn(&MaskReport) -> Duration) -> DurationStats {
    let mut values = reports.iter().map(get).collect::<Vec<_>>();
    values.sort_unstable();
    let total = values
        .iter()
        .copied()
        .fold(Duration::ZERO, |sum, value| sum + value);
    DurationStats {
        avg: total / values.len() as u32,
        p50: percentile(&values, 50),
        p90: percentile(&values, 90),
        p95: percentile(&values, 95),
        max: *values.last().unwrap_or(&Duration::ZERO),
    }
}

fn v1_frontend_total(report: &MaskReport) -> Duration {
    report
        .prepare
        .saturating_add(report.emit)
        .saturating_add(report.pack)
        .saturating_add(report.cc_emit_runs)
        .saturating_add(report.cc_label)
}

fn percentile(sorted_values: &[Duration], percentile: usize) -> Duration {
    if sorted_values.is_empty() {
        return Duration::ZERO;
    }
    let index = sorted_values
        .len()
        .saturating_sub(1)
        .saturating_mul(percentile)
        / 100;
    sorted_values[index]
}

fn print_stats(name: &str, stats: DurationStats) {
    println!("{name}_avg_ms={:.6}", ms(stats.avg));
    println!("{name}_p50_ms={:.6}", ms(stats.p50));
    println!("{name}_p90_ms={:.6}", ms(stats.p90));
    println!("{name}_p95_ms={:.6}", ms(stats.p95));
    println!("{name}_max_ms={:.6}", ms(stats.max));
}

fn write_stats(file: &mut File, name: &str, stats: DurationStats) -> Result<(), Box<dyn Error>> {
    writeln!(file, "{name}_avg_ms={:.6}", ms(stats.avg))?;
    writeln!(file, "{name}_p50_ms={:.6}", ms(stats.p50))?;
    writeln!(file, "{name}_p90_ms={:.6}", ms(stats.p90))?;
    writeln!(file, "{name}_p95_ms={:.6}", ms(stats.p95))?;
    writeln!(file, "{name}_max_ms={:.6}", ms(stats.max))?;
    Ok(())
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

fn ms(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1_000.0
}

fn us(micros: u64) -> Duration {
    Duration::from_micros(micros)
}
