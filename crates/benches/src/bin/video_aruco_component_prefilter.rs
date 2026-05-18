use std::{
    fs::{self, File},
    io::{BufReader, BufWriter, Read, Write},
    path::PathBuf,
    time::{Duration, Instant},
};

use eidos_aruco::{
    ArucoDetections, ArucoDictionaryKind, ArucoQuad, ArucoQuads, DecodeQuadsArgs, PointI,
    QuadDetectionDecoder, dictionary,
};
use eidos_core::{
    ColorSpace, CvMetricsLevel, FourCc, FrameLease, LumaFrame, MaskFrame, MediaFormat, Resolution,
};
use eidos_detectors::DetectorStage;
use eidos_detectors::aruco::{
    ArucoDetector, ArucoDetectorConfig, ArucoMaskPrep, ArucoMaskPrepArgs, ArucoMaskPrepConfig,
    CandidateQuadFinder, CandidateQuadFinderConfig, CandidateQuadFinderRoiArgs,
};
use eidos_frame::FrameRoi;
use eidos_mask::{
    BoxLocalHighPassThreshold, BoxLocalHighPassThresholdConfig, ComponentFilterConfig,
    ConnectedComponents, ConnectedComponentsAlgorithm, ConnectedComponentsArgs, ThresholdArgs,
};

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

#[derive(Clone, Copy)]
struct Args {
    width: usize,
    height: usize,
    max_frames: Option<usize>,
    roi_ccl: RoiCcl,
    compare_full: bool,
    compare_block2x2: bool,
    compare_block_decision_tree: bool,
    compare_bbox_decode: bool,
    min_width: u32,
    min_height: u32,
    min_area: u32,
    max_area: u32,
    min_extent_percent: u32,
    max_extent_percent: u32,
    min_aspect_x100: u32,
    max_aspect_x100: u32,
    max_rois: usize,
    disable_component_prefilter: bool,
    ccl_bands: usize,
    roi_pad: u32,
    roi_pad_max: u32,
    roi_pad_divisor: u32,
    merge_gap: u32,
    mask_row_bands: usize,
    mask_mode: MaskMode,
    roi_contour_algorithm: eidos_contour::ContourTraceAlgorithm,
    roi_report_mode: RoiReportMode,
    roi_timing_diagnostics: bool,
    require_production_comparable: bool,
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
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RoiReportMode {
    FastNoReport,
    Reported,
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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let raw = std::env::args().skip(1).collect::<Vec<_>>();
    let raw_gray = arg_value(&raw, "--raw-gray")
        .map(PathBuf::from)
        .ok_or("--raw-gray is required")?;
    let out = arg_value(&raw, "--out").map(PathBuf::from);
    let args = Args {
        width: arg_value(&raw, "--width")
            .ok_or("--width is required")?
            .parse()?,
        height: arg_value(&raw, "--height")
            .ok_or("--height is required")?
            .parse()?,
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
        min_width: arg_value(&raw, "--min-width")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(4),
        min_height: arg_value(&raw, "--min-height")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(4),
        min_area: arg_value(&raw, "--min-area")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(16),
        max_area: arg_value(&raw, "--max-area")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(u32::MAX),
        min_extent_percent: arg_value(&raw, "--min-extent-percent")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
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
        roi_pad: arg_value(&raw, "--roi-pad")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(2),
        roi_pad_max: arg_value(&raw, "--roi-pad-max")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(2),
        roi_pad_divisor: arg_value(&raw, "--roi-pad-divisor")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(8),
        merge_gap: arg_value(&raw, "--merge-gap")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(0),
        mask_row_bands: arg_value(&raw, "--mask-row-bands")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(1)
            .max(1),
        mask_mode: match arg_value(&raw, "--mask-mode")
            .unwrap_or_else(|| "adaptive-mean".to_string())
            .as_str()
        {
            "adaptive-mean" | "adaptive_mean" => MaskMode::AdaptiveMean,
            "box-high-pass" | "box_high_pass" | "high-pass" | "high_pass" => {
                MaskMode::BoxLocalHighPass
            }
            _ => return Err("--mask-mode must be adaptive-mean or box-high-pass".into()),
        },
        roi_contour_algorithm: parse_roi_contour_algorithm(
            arg_value(&raw, "--roi-contour-algorithm")
                .unwrap_or_else(|| "suzuki-external".to_string())
                .as_str(),
        )?,
        roi_report_mode: match arg_value(&raw, "--roi-report-mode")
            .unwrap_or_else(|| "fast-no-report".to_string())
            .as_str()
        {
            "fast-no-report" | "fast_no_report" | "fast" => RoiReportMode::FastNoReport,
            "reported" | "report" => RoiReportMode::Reported,
            _ => return Err("--roi-report-mode must be fast-no-report or reported".into()),
        },
        roi_timing_diagnostics: flag_present(&raw, "--roi-timing-diagnostics"),
        require_production_comparable: flag_present(&raw, "--require-production-comparable"),
    };

    if args.require_production_comparable && diagnostic_features_active(args) {
        return Err(
            "--require-production-comparable was set, but diagnostic timing features are active"
                .into(),
        );
    }

    let frame_bytes = args.width.saturating_mul(args.height);
    if frame_bytes == 0 {
        return Err("width and height must be non-zero".into());
    }

    let mut reader = BufReader::new(File::open(&raw_gray)?);
    let mut raw_frame = vec![0u8; frame_bytes];
    let mut src = luma_frame(args.width, args.height)?;
    let mut mask = mask_frame(args.width, args.height)?;
    let mut mask_prep = ArucoMaskPrep::new(ArucoMaskPrepConfig::default());
    let mut high_pass_threshold = BoxLocalHighPassThreshold::new(BoxLocalHighPassThresholdConfig {
        radius: ArucoMaskPrepConfig::default().adaptive.radius,
        dark_contrast: ArucoMaskPrepConfig::default().adaptive.offset,
    });
    let mut full_detector = if args.compare_full {
        let mut full_config = ArucoDetectorConfig::default();
        full_config.dictionary = ArucoDictionaryKind::AprilTag36h11;
        full_config.max_correction_bits =
            dictionary(ArucoDictionaryKind::AprilTag36h11).max_correction_bits;
        full_config.quads.contour_algorithm =
            eidos_contour::ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing;
        Some(ArucoDetector::new(full_config))
    } else {
        None
    };
    let mut run_length =
        ConnectedComponents::with_algorithm(ConnectedComponentsAlgorithm::RunLength);
    let mut block2x2 =
        ConnectedComponents::with_algorithm(ConnectedComponentsAlgorithm::Block2x2RunLength);
    let mut block_decision_tree =
        ConnectedComponents::with_algorithm(ConnectedComponentsAlgorithm::BlockDecisionTree);
    let mut quad_finder = CandidateQuadFinder::new(CandidateQuadFinderConfig {
        min_width: args.min_width,
        min_height: args.min_height,
        min_points: 4,
        contour_algorithm: args.roi_contour_algorithm,
    });
    if args.roi_timing_diagnostics {
        quad_finder.set_contour_metrics_level(CvMetricsLevel::Detailed);
    }
    let dictionary = dictionary(ArucoDictionaryKind::AprilTag36h11);
    let mut decoder = QuadDetectionDecoder::new(dictionary, dictionary.max_correction_bits);
    let mut roi_quads = ArucoQuads::default();
    let mut detections = ArucoDetections::default();
    let mut component_rois = Vec::new();
    let mut scored_rois = Vec::new();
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
            "frame,full_candidates,full_detections,components,prefiltered,pre_merge_rois,pre_merge_roi_area,pre_merge_max_roi_area,merged_rois,merged_roi_area,merged_max_roi_area,roi_quads,roi_detections,bbox_detections,rejected_width,rejected_height,rejected_area_low,rejected_area_high,rejected_extent_low,rejected_extent_high,rejected_aspect,threshold_us,rle_us,block2x2_us,roi_us,total_estimated_us,total_slack_us,mask_slack_us,ccl_slack_us,roi_slack_us,run_count,zero_overlap_runs,single_overlap_runs,multi_overlap_runs,previous_index_advances,overlap_scan_iterations,root_finds,root_canonical_hits,root_full_walks,union_attempts,parent_rewrites"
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

        let start = Instant::now();
        let mut threshold_diagnostics = eidos_mask::AdaptiveMeanThresholdDiagnostics::default();
        match args.mask_mode {
            MaskMode::AdaptiveMean => {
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
            }
            MaskMode::BoxLocalHighPass => {
                if args.mask_row_bands != 1 {
                    return Err("--mask-row-bands currently applies only to adaptive-mean".into());
                }
                high_pass_threshold.apply(ThresholdArgs {
                    src: src.as_frame(),
                    dst: &mut mask,
                })?;
                threshold_diagnostics = high_pass_threshold.diagnostics();
            }
        }
        let threshold_elapsed = start.elapsed();
        stats.threshold.push(threshold_elapsed);
        stats.threshold_column_init.push(Duration::from_nanos(
            threshold_diagnostics.column_init_ns as u64,
        ));
        stats.threshold_column_update.push(Duration::from_nanos(
            threshold_diagnostics.column_update_ns as u64,
        ));
        stats.threshold_rows.push(Duration::from_nanos(
            threshold_diagnostics.threshold_rows_ns as u64,
        ));
        if let Some(writer) = &mut mask_raw {
            write_mask_visible_rows(writer, &mask, args.width)?;
        }

        let ccl_filter = component_filter_config(args);
        let start = Instant::now();
        if args.roi_ccl == RoiCcl::RunLengthBanded {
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
        let component_count = run_length.diagnostics().component_count;
        let kept_components = run_length.components().items.len();
        let run_filter = filtered_component_stats(kept_components, component_count);
        let run_elapsed = start.elapsed();
        stats.run_length.push(run_elapsed);
        let run_diagnostics = run_length.diagnostics();
        stats
            .run_length_scan
            .push(Duration::from_nanos(run_diagnostics.scan_ns as u64));
        stats
            .run_length_finalize
            .push(Duration::from_nanos(run_diagnostics.finalize_ns as u64));
        stats
            .run_length_row_scan
            .push(Duration::from_nanos(run_diagnostics.row_scan_ns as u64));
        stats
            .run_length_run_emit
            .push(Duration::from_nanos(run_diagnostics.run_emit_ns as u64));
        stats.run_length_overlap_resolve.push(Duration::from_nanos(
            run_diagnostics.overlap_resolve_ns as u64,
        ));
        stats.run_length_component_stats.push(Duration::from_nanos(
            run_diagnostics.component_stat_update_ns as u64,
        ));
        stats
            .run_length_filter
            .push(Duration::from_nanos(run_diagnostics.filter_ns as u64));
        stats.run_length_final_compact.push(Duration::from_nanos(
            run_diagnostics.final_compact_ns as u64,
        ));
        stats.run_length_components.push(component_count);
        stats.run_length_prefiltered.push(run_filter.kept);
        stats.run_length_runs.push(run_diagnostics.run_count);
        stats
            .run_length_zero_overlap_runs
            .push(run_diagnostics.zero_overlap_run_count);
        stats
            .run_length_single_overlap_runs
            .push(run_diagnostics.single_overlap_run_count);
        stats
            .run_length_multi_overlap_runs
            .push(run_diagnostics.multi_overlap_run_count);
        stats.run_length_unions.push(run_diagnostics.union_count);
        stats
            .run_length_previous_index_advances
            .push(run_diagnostics.previous_index_advance_count);
        stats
            .run_length_overlap_scan_iterations
            .push(run_diagnostics.overlap_scan_iteration_count);
        stats
            .run_length_root_finds
            .push(run_diagnostics.root_find_count);
        stats
            .run_length_root_canonical_hits
            .push(run_diagnostics.root_canonical_hit_count);
        stats
            .run_length_root_full_walks
            .push(run_diagnostics.root_full_walk_count);
        stats
            .run_length_union_attempts
            .push(run_diagnostics.union_attempt_count);
        stats
            .run_length_parent_rewrites
            .push(run_diagnostics.parent_rewrite_count);
        stats
            .run_length_scratch_bytes
            .push(run_length.scratch_capacity_bytes());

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

        let selected_filter = match args.roi_ccl {
            RoiCcl::RunLength | RoiCcl::RunLengthBanded => run_filter,
            RoiCcl::Block2x2 => block_filter,
            RoiCcl::BlockDecisionTree => bdt_filter,
        };
        let selected_component_count = match args.roi_ccl {
            RoiCcl::RunLength | RoiCcl::RunLengthBanded => component_count,
            RoiCcl::Block2x2 => block2x2.diagnostics().component_count,
            RoiCcl::BlockDecisionTree => block_decision_tree.diagnostics().component_count,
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
        let roi_components = match args.roi_ccl {
            RoiCcl::RunLength | RoiCcl::RunLengthBanded => run_length.components(),
            RoiCcl::Block2x2 => block2x2.components(),
            RoiCcl::BlockDecisionTree => block_decision_tree.components(),
        };
        let score_rois = args.max_rois != usize::MAX;
        for component in roi_components
            .items
            .iter()
            .copied()
            .filter(|component| component_passes(*component, args))
        {
            let roi = component_roi(component, args);
            component_rois.push(roi);
            if score_rois {
                scored_rois.push((component_score(component), roi));
            }
        }

        let mut bbox_detections = 0usize;
        if args.compare_bbox_decode {
            let bbox_start = Instant::now();
            roi_quads.items.clear();
            for component in roi_components
                .items
                .iter()
                .copied()
                .filter(|component| component_passes(*component, args))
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
        let roi_elapsed = roi_start.elapsed();
        stats.roi_contours.push(roi_elapsed);
        stats.roi_candidate_quads.push(roi_quads.items.len());

        let decode_start = Instant::now();
        decoder.apply_into(
            DecodeQuadsArgs {
                frame: src.as_frame(),
                quads: &roi_quads,
            },
            &mut detections,
        )?;
        stats.roi_decode.push(decode_start.elapsed());
        stats.roi_detections.push(detections.items.len());
        stats.roi_total.push(roi_total_start.elapsed());
        if let Some(writer) = &mut csv {
            let ccl_elapsed = match args.roi_ccl {
                RoiCcl::RunLength | RoiCcl::RunLengthBanded => run_elapsed,
                RoiCcl::Block2x2 => block_elapsed,
                RoiCcl::BlockDecisionTree => bdt_elapsed,
            };
            let estimated = threshold_elapsed
                .saturating_add(ccl_elapsed)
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
            let selected_run_count = match args.roi_ccl {
                RoiCcl::RunLength | RoiCcl::RunLengthBanded => run_diagnostics.run_count,
                RoiCcl::Block2x2 => block2x2.diagnostics().run_count,
                RoiCcl::BlockDecisionTree => block_decision_tree.diagnostics().run_count,
            };
            let selected_zero_overlap_runs = match args.roi_ccl {
                RoiCcl::RunLength | RoiCcl::RunLengthBanded => {
                    run_diagnostics.zero_overlap_run_count
                }
                RoiCcl::Block2x2 => block2x2.diagnostics().zero_overlap_run_count,
                RoiCcl::BlockDecisionTree => {
                    block_decision_tree.diagnostics().zero_overlap_run_count
                }
            };
            let selected_single_overlap_runs = match args.roi_ccl {
                RoiCcl::RunLength | RoiCcl::RunLengthBanded => {
                    run_diagnostics.single_overlap_run_count
                }
                RoiCcl::Block2x2 => block2x2.diagnostics().single_overlap_run_count,
                RoiCcl::BlockDecisionTree => {
                    block_decision_tree.diagnostics().single_overlap_run_count
                }
            };
            let selected_multi_overlap_runs = match args.roi_ccl {
                RoiCcl::RunLength | RoiCcl::RunLengthBanded => {
                    run_diagnostics.multi_overlap_run_count
                }
                RoiCcl::Block2x2 => block2x2.diagnostics().multi_overlap_run_count,
                RoiCcl::BlockDecisionTree => {
                    block_decision_tree.diagnostics().multi_overlap_run_count
                }
            };
            let selected_previous_index_advances = match args.roi_ccl {
                RoiCcl::RunLength | RoiCcl::RunLengthBanded => {
                    run_diagnostics.previous_index_advance_count
                }
                RoiCcl::Block2x2 => block2x2.diagnostics().previous_index_advance_count,
                RoiCcl::BlockDecisionTree => {
                    block_decision_tree
                        .diagnostics()
                        .previous_index_advance_count
                }
            };
            let selected_overlap_scan_iterations = match args.roi_ccl {
                RoiCcl::RunLength | RoiCcl::RunLengthBanded => {
                    run_diagnostics.overlap_scan_iteration_count
                }
                RoiCcl::Block2x2 => block2x2.diagnostics().overlap_scan_iteration_count,
                RoiCcl::BlockDecisionTree => {
                    block_decision_tree
                        .diagnostics()
                        .overlap_scan_iteration_count
                }
            };
            let selected_root_finds = match args.roi_ccl {
                RoiCcl::RunLength | RoiCcl::RunLengthBanded => run_diagnostics.root_find_count,
                RoiCcl::Block2x2 => block2x2.diagnostics().root_find_count,
                RoiCcl::BlockDecisionTree => block_decision_tree.diagnostics().root_find_count,
            };
            let selected_root_canonical_hits = match args.roi_ccl {
                RoiCcl::RunLength | RoiCcl::RunLengthBanded => {
                    run_diagnostics.root_canonical_hit_count
                }
                RoiCcl::Block2x2 => block2x2.diagnostics().root_canonical_hit_count,
                RoiCcl::BlockDecisionTree => {
                    block_decision_tree.diagnostics().root_canonical_hit_count
                }
            };
            let selected_root_full_walks = match args.roi_ccl {
                RoiCcl::RunLength | RoiCcl::RunLengthBanded => run_diagnostics.root_full_walk_count,
                RoiCcl::Block2x2 => block2x2.diagnostics().root_full_walk_count,
                RoiCcl::BlockDecisionTree => block_decision_tree.diagnostics().root_full_walk_count,
            };
            let selected_union_attempts = match args.roi_ccl {
                RoiCcl::RunLength | RoiCcl::RunLengthBanded => run_diagnostics.union_attempt_count,
                RoiCcl::Block2x2 => block2x2.diagnostics().union_attempt_count,
                RoiCcl::BlockDecisionTree => block_decision_tree.diagnostics().union_attempt_count,
            };
            let selected_parent_rewrites = match args.roi_ccl {
                RoiCcl::RunLength | RoiCcl::RunLengthBanded => run_diagnostics.parent_rewrite_count,
                RoiCcl::Block2x2 => block2x2.diagnostics().parent_rewrite_count,
                RoiCcl::BlockDecisionTree => block_decision_tree.diagnostics().parent_rewrite_count,
            };
            stats.frame_records.push(FrameRecord {
                frame: stats.frames,
                estimated_total_us: estimated_us,
                threshold_us,
                ccl_us,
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
                "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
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
            let ccl_elapsed = match args.roi_ccl {
                RoiCcl::RunLength | RoiCcl::RunLengthBanded => run_elapsed,
                RoiCcl::Block2x2 => block_elapsed,
                RoiCcl::BlockDecisionTree => bdt_elapsed,
            };
            let estimated = threshold_elapsed
                .saturating_add(ccl_elapsed)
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
            let selected_run_count = match args.roi_ccl {
                RoiCcl::RunLength | RoiCcl::RunLengthBanded => run_diagnostics.run_count,
                RoiCcl::Block2x2 => block2x2.diagnostics().run_count,
                RoiCcl::BlockDecisionTree => block_decision_tree.diagnostics().run_count,
            };
            let selected_zero_overlap_runs = match args.roi_ccl {
                RoiCcl::RunLength | RoiCcl::RunLengthBanded => {
                    run_diagnostics.zero_overlap_run_count
                }
                RoiCcl::Block2x2 => block2x2.diagnostics().zero_overlap_run_count,
                RoiCcl::BlockDecisionTree => {
                    block_decision_tree.diagnostics().zero_overlap_run_count
                }
            };
            let selected_single_overlap_runs = match args.roi_ccl {
                RoiCcl::RunLength | RoiCcl::RunLengthBanded => {
                    run_diagnostics.single_overlap_run_count
                }
                RoiCcl::Block2x2 => block2x2.diagnostics().single_overlap_run_count,
                RoiCcl::BlockDecisionTree => {
                    block_decision_tree.diagnostics().single_overlap_run_count
                }
            };
            let selected_multi_overlap_runs = match args.roi_ccl {
                RoiCcl::RunLength | RoiCcl::RunLengthBanded => {
                    run_diagnostics.multi_overlap_run_count
                }
                RoiCcl::Block2x2 => block2x2.diagnostics().multi_overlap_run_count,
                RoiCcl::BlockDecisionTree => {
                    block_decision_tree.diagnostics().multi_overlap_run_count
                }
            };
            let selected_previous_index_advances = match args.roi_ccl {
                RoiCcl::RunLength | RoiCcl::RunLengthBanded => {
                    run_diagnostics.previous_index_advance_count
                }
                RoiCcl::Block2x2 => block2x2.diagnostics().previous_index_advance_count,
                RoiCcl::BlockDecisionTree => {
                    block_decision_tree
                        .diagnostics()
                        .previous_index_advance_count
                }
            };
            let selected_overlap_scan_iterations = match args.roi_ccl {
                RoiCcl::RunLength | RoiCcl::RunLengthBanded => {
                    run_diagnostics.overlap_scan_iteration_count
                }
                RoiCcl::Block2x2 => block2x2.diagnostics().overlap_scan_iteration_count,
                RoiCcl::BlockDecisionTree => {
                    block_decision_tree
                        .diagnostics()
                        .overlap_scan_iteration_count
                }
            };
            let selected_root_finds = match args.roi_ccl {
                RoiCcl::RunLength | RoiCcl::RunLengthBanded => run_diagnostics.root_find_count,
                RoiCcl::Block2x2 => block2x2.diagnostics().root_find_count,
                RoiCcl::BlockDecisionTree => block_decision_tree.diagnostics().root_find_count,
            };
            let selected_root_canonical_hits = match args.roi_ccl {
                RoiCcl::RunLength | RoiCcl::RunLengthBanded => {
                    run_diagnostics.root_canonical_hit_count
                }
                RoiCcl::Block2x2 => block2x2.diagnostics().root_canonical_hit_count,
                RoiCcl::BlockDecisionTree => {
                    block_decision_tree.diagnostics().root_canonical_hit_count
                }
            };
            let selected_root_full_walks = match args.roi_ccl {
                RoiCcl::RunLength | RoiCcl::RunLengthBanded => run_diagnostics.root_full_walk_count,
                RoiCcl::Block2x2 => block2x2.diagnostics().root_full_walk_count,
                RoiCcl::BlockDecisionTree => block_decision_tree.diagnostics().root_full_walk_count,
            };
            let selected_union_attempts = match args.roi_ccl {
                RoiCcl::RunLength | RoiCcl::RunLengthBanded => run_diagnostics.union_attempt_count,
                RoiCcl::Block2x2 => block2x2.diagnostics().union_attempt_count,
                RoiCcl::BlockDecisionTree => block_decision_tree.diagnostics().union_attempt_count,
            };
            let selected_parent_rewrites = match args.roi_ccl {
                RoiCcl::RunLength | RoiCcl::RunLengthBanded => run_diagnostics.parent_rewrite_count,
                RoiCcl::Block2x2 => block2x2.diagnostics().parent_rewrite_count,
                RoiCcl::BlockDecisionTree => block_decision_tree.diagnostics().parent_rewrite_count,
            };
            stats.frame_records.push(FrameRecord {
                frame: stats.frames,
                estimated_total_us: estimated_us,
                threshold_us,
                ccl_us,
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
    ComponentFilterConfig {
        min_area: Some(args.min_area),
        max_area: Some(args.max_area),
        min_width: Some(args.min_width),
        max_width: None,
        min_height: Some(args.min_height),
        max_height: None,
        min_extent_percent: Some(args.min_extent_percent),
        max_extent_percent: Some(args.max_extent_percent),
        min_aspect_x100: Some(args.min_aspect_x100),
        max_aspect_x100: Some(args.max_aspect_x100),
    }
}

fn component_passes(component: eidos_mask::Component, args: Args) -> bool {
    component_reject_reason(component, args).is_none()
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
    let extent_percent = component.area.saturating_mul(100) / bbox_area;
    if extent_percent < args.min_extent_percent {
        return Some(RejectReason::ExtentLow);
    }
    if extent_percent > args.max_extent_percent {
        return Some(RejectReason::ExtentHigh);
    }
    let min_side = width.min(height).max(1);
    let max_side = width.max(height);
    let aspect_x100 = max_side.saturating_mul(100) / min_side;
    if aspect_x100 < args.min_aspect_x100 || aspect_x100 > args.max_aspect_x100 {
        return Some(RejectReason::Aspect);
    }
    None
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
        "- prefilter: roi_ccl={}, mask_mode={}, roi_contour_algorithm={}, roi_report_mode={}, roi_timing_diagnostics={}, min_width={}, min_height={}, min_area={}, max_area={}, min_extent_percent={}, max_extent_percent={}, min_aspect_x100={}, max_aspect_x100={}, roi_pad={}, roi_pad_max={}, roi_pad_divisor={}, merge_gap={}, max_rois={}, mask_row_bands={}, ccl_bands={}\n\n",
        args.roi_ccl.label(),
        args.mask_mode.label(),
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
    out.push_str(&stats.threshold_column_init.row("mask_prep_column_init"));
    out.push_str(&stats.threshold_column_update.row("mask_prep_column_update"));
    out.push_str(&stats.threshold_rows.row("mask_prep_threshold_rows"));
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

fn component_roi(component: eidos_mask::Component, args: Args) -> FrameRoi {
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
    let min_pad = args.roi_pad;
    let max_pad = args.roi_pad_max.max(min_pad);
    let divisor = args.roi_pad_divisor.max(1);
    let dynamic = component.width().min(component.height()) / divisor;
    dynamic.clamp(min_pad, max_pad)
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

fn merge_rois(rois: &mut Vec<FrameRoi>, args: Args) {
    if args.merge_gap == 0 || rois.len() < 2 {
        return;
    }
    let mut index = 0usize;
    while index < rois.len() {
        let mut scan = index + 1;
        while scan < rois.len() {
            if rois_touch_or_nearly_touch(rois[index], rois[scan], args.merge_gap) {
                rois[index] = roi_union(rois[index], rois[scan], args);
                rois.swap_remove(scan);
                scan = index + 1;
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
    rois.sort_by_key(|roi| {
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
            if roi_contains_with_slop(rois[index], rois[scan], args.merge_gap)
                || roi_contains_with_slop(rois[scan], rois[index], args.merge_gap)
            {
                rois[index] = roi_union(rois[index], rois[scan], args);
                rois.swap_remove(scan);
                scan = index + 1;
            } else {
                scan += 1;
            }
        }
        index += 1;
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

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find_map(|pair| (pair[0] == name).then(|| pair[1].clone()))
}

fn parse_roi_contour_algorithm(
    value: &str,
) -> Result<eidos_contour::ContourTraceAlgorithm, Box<dyn std::error::Error>> {
    match value {
        "suzuki-external" | "suzuki_external" | "suzuki" => {
            Ok(eidos_contour::ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing)
        }
        "link-runs-external" | "link_runs_external" | "link-runs" | "link_runs" => {
            Ok(eidos_contour::ContourTraceAlgorithm::LinkRunsExternalBoundary)
        }
        "component-external" | "component_external" => {
            Ok(eidos_contour::ContourTraceAlgorithm::ConnectedComponentBoundary)
        }
        _ => Err(
            "--roi-contour-algorithm must be suzuki-external, link-runs-external, or component-external"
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
