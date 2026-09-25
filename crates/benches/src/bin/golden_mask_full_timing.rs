#![allow(clippy::print_stdout, clippy::print_stderr)]

use std::{
    collections::{BTreeMap, BTreeSet},
    convert::TryInto,
    error::Error,
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use eidos_aruco::{
    ArucoDetection2d, ArucoDictionaryKind, ArucoQuad, LiveFastedgeDetector,
    LiveFastedgeExternalCcRuns,
};
use eidos_mask::{
    ComponentRunOnlineBoundsLabelArgs, ComponentRunOnlineBoundsLabeler,
    ComponentRunOnlineLabelConfig, ComponentRunOnlineLabelScratch, ComponentRunRecord,
    ComponentRunSpan,
};

struct Case {
    label: String,
    expected_text: Option<String>,
    width: usize,
    height: usize,
    raw_luma: std::sync::Arc<[u8]>,
    golden_mask: Option<Vec<u8>>,
    compare_mask: Option<Vec<u8>>,
}

struct CaseRuns {
    runs: Vec<ComponentRunSpan>,
    row_offsets: Vec<usize>,
    mask_pixels: usize,
}

impl CaseRuns {
    fn with_capacity(width: usize, height: usize) -> Self {
        Self {
            runs: Vec::with_capacity(height.saturating_mul(width / 32 + 1)),
            row_offsets: Vec::with_capacity(height.saturating_add(1)),
            mask_pixels: 0,
        }
    }
}

struct ExternalLabelScratch {
    labeler: ComponentRunOnlineBoundsLabeler,
    scratch: ComponentRunOnlineLabelScratch,
    parent: Vec<usize>,
    x0: Vec<usize>,
    y0: Vec<usize>,
    x1: Vec<usize>,
    y1: Vec<usize>,
    pixels: Vec<usize>,
    previous: Vec<ComponentRunSpan>,
    current: Vec<ComponentRunSpan>,
    external: LiveFastedgeExternalCcRuns,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RustMaskMode {
    DimSolidV1,
}

impl RustMaskMode {
    fn parse(value: &str) -> Result<Self, Box<dyn Error>> {
        match value {
            "dim-solid-v1" => Ok(Self::DimSolidV1),
            other => Err(format!("unknown --rust-mask mode: {other}").into()),
        }
    }
}

#[derive(Default)]
struct RustMaskScratch {
    mean: Vec<u16>,
    min8: Vec<u8>,
    max8: Vec<u8>,
    dark: Vec<u8>,
    cell: Vec<u8>,
    grad8: Vec<u8>,
    grad10: Vec<u8>,
    abs5: Vec<u8>,
    abs6: Vec<u8>,
    tb7: Vec<u8>,
    tb9: Vec<u8>,
    marker: Vec<u8>,
    tmp: Vec<u8>,
    tmp2: Vec<u8>,
    labels: Vec<u32>,
    parent: Vec<u32>,
    components: Vec<MaskComponent>,
}

#[derive(Clone, Copy, Debug, Default)]
struct MaskComponent {
    label: u32,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
    area: usize,
}

impl ExternalLabelScratch {
    fn new(merge_gap: u32, width: usize, height: usize) -> Self {
        Self {
            labeler: ComponentRunOnlineBoundsLabeler::new(ComponentRunOnlineLabelConfig {
                merge_gap,
                reuse_identical_previous_row: true,
                resolve_first_previous_label: true,
            }),
            scratch: ComponentRunOnlineLabelScratch::default(),
            parent: Vec::with_capacity(512),
            x0: Vec::with_capacity(512),
            y0: Vec::with_capacity(512),
            x1: Vec::with_capacity(512),
            y1: Vec::with_capacity(512),
            pixels: Vec::with_capacity(512),
            previous: Vec::with_capacity(width / 8 + 1),
            current: Vec::with_capacity(width / 8 + 1),
            external: LiveFastedgeExternalCcRuns {
                runs: Vec::with_capacity(height.saturating_mul(width / 32 + 1)),
                row_offsets: Vec::with_capacity(height.saturating_add(1)),
                parent: Vec::with_capacity(512),
                x0: Vec::with_capacity(512),
                y0: Vec::with_capacity(512),
                x1: Vec::with_capacity(512),
                y1: Vec::with_capacity(512),
                pixels: Vec::with_capacity(512),
                mask_pixels: 0,
            },
        }
    }
}

#[derive(Clone)]
#[allow(dead_code)] // some counters are recorded for debugging only
struct Record {
    label: String,
    expected_text: Option<String>,
    repeat_index: usize,
    width: usize,
    height: usize,
    detections: usize,
    detected_items: Vec<ArucoDetection2d>,
    quad_items: Vec<ArucoQuad>,
    roi_items: Vec<eidos_frame::FrameRoi>,
    roi_count: usize,
    output_roi_count: usize,
    trace_roi_area_sum: usize,
    trace_roi_area_max: usize,
    trace_candidate_roots: usize,
    trace_touched_roots: usize,
    quads_before_dedup: usize,
    quads_after_dedup: usize,
    cc_runs: usize,
    cc_labels: usize,
    mask_pixels: usize,
    mask_create: Duration,
    compare_intersection: usize,
    compare_union: usize,
    compare_reference_pixels: usize,
    compare_candidate_pixels: usize,
    golden_emit: Duration,
    golden_label: Duration,
    golden_emit_label: Duration,
    detector_total: Duration,
    total: Duration,
    source_setup: Duration,
    mask_prep: Duration,
    mask_cell_stats: Duration,
    mask_grid_build: Duration,
    mask_emit: Duration,
    ccl_roi_select: Duration,
    prepare_trace_rois: Duration,
    external_cc_inject: Duration,
    materialize_compact_runs: Duration,
    roi_quads: Duration,
    trace_compact_quads: Duration,
    append_hull_dp_quads: Duration,
    append_boundary_extrema_quads: Duration,
    trace_publish: Duration,
    trace_join: Duration,
    trace_workspace_prepare: Duration,
    trace_relabel: Duration,
    trace_root_chain: Duration,
    trace_post_compact: Duration,
    trace_ready_finalize: Duration,
    trace_prebuild: Duration,
    selective_trace_predecode: Duration,
    prepare_variant_source: Duration,
    predecode_edge_refine: Duration,
    decode_post: Duration,
    quad_dedup: Duration,
    build_primary_variants: Duration,
    decode_base: Duration,
    filter_primary_variants: Duration,
    pregate_primary_variants: Duration,
    decode_primary_variants: Duration,
    decode_primary_core: Duration,
    failed_local_filter_build: Duration,
    failed_local_decode: Duration,
    failed_extra_perspective_build: Duration,
    failed_extra_perspective_decode: Duration,
    failed_fine_filter_build: Duration,
    failed_fine_decode: Duration,
    prepare_supplemental_source: Duration,
    pregate_supplemental_source: Duration,
    build_supplemental_variants: Duration,
    pregate_supplemental_variants: Duration,
    decode_supplemental_variants: Duration,
    final_postprocess: Duration,
    final_outer_border_gate: Duration,
    final_fast_fp_gate: Duration,
    final_same_id_geom_alt: Duration,
    final_same_id_evidence_alt: Duration,
    final_cross_id_evidence: Duration,
    final_corrected_edge_filter: Duration,
    final_detection_dedup: Duration,
    final_corner_postprocess: Duration,
    final_geom_cleanup: Duration,
    final_source_quad_snap: Duration,
    variant_source_quad_count: usize,
    primary_variant_quad_count: usize,
    filtered_primary_variant_quad_count: usize,
    pregated_primary_variant_quad_count: usize,
    base_extra_decode_quad_count: usize,
    failed_local_source_quad_count: usize,
    failed_local_variant_quad_count: usize,
    failed_extra_perspective_quad_count: usize,
    failed_fine_source_quad_count: usize,
    failed_fine_variant_quad_count: usize,
    primary_core_added_detection_count: usize,
    failed_local_added_detection_count: usize,
    failed_extra_perspective_added_detection_count: usize,
    failed_fine_added_detection_count: usize,
    supplemental_source_quad_count: usize,
    pregated_supplemental_source_quad_count: usize,
    supplemental_variant_quad_count: usize,
    pregated_supplemental_variant_quad_count: usize,
    supplemental_decode_quad_count: usize,
}

fn main() -> Result<(), Box<dyn Error>> {
    eidos_fastedge_env::install_live_fastedge_env_defaults();

    let args = Args::parse()?;
    let cases = load_cases(&args)?;
    if cases.is_empty() {
        return Err("no cases loaded".into());
    }

    let mut records = Vec::with_capacity(cases.len().saturating_mul(args.repeats));
    for case in &cases {
        let mut detector = LiveFastedgeDetector::new_current_reviewed(
            case.width,
            case.height,
            ArucoDictionaryKind::AprilTag16h5,
        )?;
        let mut runs = CaseRuns::with_capacity(case.width, case.height);
        let mut label_scratch = ExternalLabelScratch::new(args.merge_gap, case.width, case.height);
        let mut rust_mask_scratch = RustMaskScratch::default();
        let mut generated_mask = vec![0u8; case.width.saturating_mul(case.height)];
        let precomputed_external_cc = if args.precompute_external_cc && args.rust_mask.is_none() {
            emit_row_runs_chunk8_flat_into(case, &mut runs);
            Some(clone_external_cc(label_row_runs_external_reuse(
                &runs,
                &mut label_scratch,
            )?))
        } else {
            None
        };
        for iteration in 0..args.warmup.saturating_add(args.repeats) {
            let mask_start = Instant::now();
            let mask = if let Some(mode) = args.rust_mask {
                build_rust_mask(mode, case, &mut rust_mask_scratch, &mut generated_mask);
                generated_mask.as_slice()
            } else {
                case.golden_mask
                    .as_deref()
                    .ok_or("--mask-dir is required when --rust-mask is not set")?
            };
            let mask_create = if args.rust_mask.is_some() {
                mask_start.elapsed()
            } else {
                Duration::ZERO
            };

            if args.write_masks
                && iteration == 0
                && let Some(output_dir) = args.output_dir.as_deref()
            {
                let mask_dir = output_dir.join("rust_masks");
                fs::create_dir_all(&mask_dir)?;
                write_mask_png(
                    &mask_dir.join(format!("{}_solid.png", case.label)),
                    case.width,
                    case.height,
                    mask,
                )?;
            }

            let (golden_emit, golden_label, external_cc) =
                if let Some(external_cc) = precomputed_external_cc.as_ref() {
                    (Duration::ZERO, Duration::ZERO, external_cc)
                } else {
                    let emit_start = Instant::now();
                    emit_row_runs_chunk8_mask_into(case.width, case.height, mask, &mut runs);
                    let golden_emit = emit_start.elapsed();

                    let label_start = Instant::now();
                    let external_cc = label_row_runs_external_reuse(&runs, &mut label_scratch)?;
                    let golden_label = label_start.elapsed();
                    (golden_emit, golden_label, external_cc)
                };

            let output = detector.detect_luma_arc_with_external_cc_runs(
                std::sync::Arc::clone(&case.raw_luma),
                external_cc,
            )?;
            if iteration >= args.warmup {
                let repeat_index = iteration - args.warmup;
                let timing = output.timing;
                let golden_emit_label = golden_emit + golden_label;
                let compare = compare_masks(case.compare_mask.as_deref(), mask);
                records.push(Record {
                    label: case.label.clone(),
                    expected_text: case.expected_text.clone(),
                    repeat_index,
                    width: case.width,
                    height: case.height,
                    detections: output.detections.items.len(),
                    detected_items: output.detections.items.clone(),
                    quad_items: output.quads.items.clone(),
                    roi_items: output.rois.to_vec(),
                    roi_count: timing.trace_roi_count,
                    output_roi_count: output.rois.len(),
                    trace_roi_area_sum: timing.trace_roi_area_sum,
                    trace_roi_area_max: timing.trace_roi_area_max,
                    trace_candidate_roots: timing.trace_candidate_root_count,
                    trace_touched_roots: timing.trace_touched_root_count,
                    quads_before_dedup: timing.roi_quad_count_before_dedup,
                    quads_after_dedup: timing.roi_quad_count_after_dedup,
                    cc_runs: timing.cc_run_count,
                    cc_labels: timing.cc_label_count,
                    mask_pixels: external_cc.mask_pixels,
                    mask_create,
                    compare_intersection: compare.intersection,
                    compare_union: compare.union,
                    compare_reference_pixels: compare.reference_pixels,
                    compare_candidate_pixels: compare.candidate_pixels,
                    golden_emit,
                    golden_label,
                    golden_emit_label,
                    detector_total: timing.total,
                    total: mask_create + golden_emit_label + timing.total,
                    source_setup: timing.source_setup,
                    mask_prep: timing.mask_prep,
                    mask_cell_stats: timing.mask_cell_stats,
                    mask_grid_build: timing.mask_grid_build,
                    mask_emit: timing.mask_emit,
                    ccl_roi_select: timing.ccl_roi_select,
                    prepare_trace_rois: timing.prepare_trace_rois,
                    external_cc_inject: timing.emit_trace_cc_runs,
                    materialize_compact_runs: timing.materialize_compact_runs,
                    roi_quads: timing.roi_quads,
                    trace_compact_quads: timing.trace_compact_quads,
                    append_hull_dp_quads: timing.append_hull_dp_quads,
                    append_boundary_extrema_quads: timing.append_boundary_extrema_quads,
                    trace_publish: timing.trace_publish,
                    trace_join: timing.trace_join,
                    trace_workspace_prepare: timing.trace_workspace_prepare,
                    trace_relabel: timing.trace_relabel,
                    trace_root_chain: timing.trace_root_chain,
                    trace_post_compact: timing.trace_post_compact,
                    trace_ready_finalize: timing.trace_ready_finalize,
                    trace_prebuild: timing.trace_prebuild,
                    selective_trace_predecode: timing.selective_trace_predecode,
                    prepare_variant_source: timing.prepare_variant_source,
                    predecode_edge_refine: timing.predecode_edge_refine,
                    decode_post: timing.decode_post,
                    quad_dedup: timing.quad_dedup,
                    build_primary_variants: timing.build_primary_variants,
                    decode_base: timing.decode_base,
                    filter_primary_variants: timing.filter_primary_variants,
                    pregate_primary_variants: timing.pregate_primary_variants,
                    decode_primary_variants: timing.decode_primary_variants,
                    decode_primary_core: timing.decode_primary_core,
                    failed_local_filter_build: timing.failed_local_filter_build,
                    failed_local_decode: timing.failed_local_decode,
                    failed_extra_perspective_build: timing.failed_extra_perspective_build,
                    failed_extra_perspective_decode: timing.failed_extra_perspective_decode,
                    failed_fine_filter_build: timing.failed_fine_filter_build,
                    failed_fine_decode: timing.failed_fine_decode,
                    prepare_supplemental_source: timing.prepare_supplemental_source,
                    pregate_supplemental_source: timing.pregate_supplemental_source,
                    build_supplemental_variants: timing.build_supplemental_variants,
                    pregate_supplemental_variants: timing.pregate_supplemental_variants,
                    decode_supplemental_variants: timing.decode_supplemental_variants,
                    final_postprocess: timing.final_postprocess,
                    final_outer_border_gate: timing.final_outer_border_gate,
                    final_fast_fp_gate: timing.final_fast_fp_gate,
                    final_same_id_geom_alt: timing.final_same_id_geom_alt,
                    final_same_id_evidence_alt: timing.final_same_id_evidence_alt,
                    final_cross_id_evidence: timing.final_cross_id_evidence,
                    final_corrected_edge_filter: timing.final_corrected_edge_filter,
                    final_detection_dedup: timing.final_detection_dedup,
                    final_corner_postprocess: timing.final_corner_postprocess,
                    final_geom_cleanup: timing.final_geom_cleanup,
                    final_source_quad_snap: timing.final_source_quad_snap,
                    variant_source_quad_count: timing.variant_source_quad_count,
                    primary_variant_quad_count: timing.primary_variant_quad_count,
                    filtered_primary_variant_quad_count: timing.filtered_primary_variant_quad_count,
                    pregated_primary_variant_quad_count: timing.pregated_primary_variant_quad_count,
                    base_extra_decode_quad_count: timing.base_extra_decode_quad_count,
                    failed_local_source_quad_count: timing.failed_local_source_quad_count,
                    failed_local_variant_quad_count: timing.failed_local_variant_quad_count,
                    failed_extra_perspective_quad_count: timing.failed_extra_perspective_quad_count,
                    failed_fine_source_quad_count: timing.failed_fine_source_quad_count,
                    failed_fine_variant_quad_count: timing.failed_fine_variant_quad_count,
                    primary_core_added_detection_count: timing.primary_core_added_detection_count,
                    failed_local_added_detection_count: timing.failed_local_added_detection_count,
                    failed_extra_perspective_added_detection_count: timing
                        .failed_extra_perspective_added_detection_count,
                    failed_fine_added_detection_count: timing.failed_fine_added_detection_count,
                    supplemental_source_quad_count: timing.supplemental_source_quad_count,
                    pregated_supplemental_source_quad_count: timing
                        .pregated_supplemental_source_quad_count,
                    supplemental_variant_quad_count: timing.supplemental_variant_quad_count,
                    pregated_supplemental_variant_quad_count: timing
                        .pregated_supplemental_variant_quad_count,
                    supplemental_decode_quad_count: timing.supplemental_decode_quad_count,
                });
            }
        }
    }

    if let Some(output_dir) = args.output_dir.as_deref() {
        fs::create_dir_all(output_dir)?;
        fs::write(output_dir.join("per_frame.csv"), per_frame_csv(&records))?;
        fs::write(output_dir.join("detections.csv"), detections_csv(&records))?;
        fs::write(output_dir.join("rois.csv"), rois_csv(&records))?;
        fs::write(output_dir.join("quads.csv"), quads_csv(&records))?;
        fs::write(
            output_dir.join("detection_summary.csv"),
            detection_summary_csv(&records),
        )?;
        fs::write(
            output_dir.join("stage_stats.csv"),
            stage_stats_csv(&records),
        )?;
        fs::write(
            output_dir.join("deep_stage_stats.csv"),
            deep_stage_stats_csv(&records),
        )?;
    }
    print_stats(&records);
    Ok(())
}

struct Args {
    manifest: PathBuf,
    input_dir: PathBuf,
    mask_dir: Option<PathBuf>,
    rust_mask: Option<RustMaskMode>,
    compare_mask_dir: Option<PathBuf>,
    write_masks: bool,
    output_dir: Option<PathBuf>,
    repeats: usize,
    warmup: usize,
    merge_gap: u32,
    precompute_external_cc: bool,
}

impl Args {
    fn parse() -> Result<Self, Box<dyn Error>> {
        let mut manifest = None;
        let mut input_dir = None;
        let mut mask_dir = None;
        let mut rust_mask = None;
        let mut compare_mask_dir = None;
        let mut write_masks = false;
        let mut output_dir = None;
        let mut repeats = 1usize;
        let mut warmup = 0usize;
        let mut merge_gap = 5u32;
        let mut precompute_external_cc = false;
        let mut iter = std::env::args_os().skip(1);
        while let Some(arg) = iter.next() {
            match arg.to_string_lossy().as_ref() {
                "--manifest" => manifest = Some(PathBuf::from(required(&mut iter, "--manifest")?)),
                "--input-dir" => {
                    input_dir = Some(PathBuf::from(required(&mut iter, "--input-dir")?));
                }
                "--mask-dir" => mask_dir = Some(PathBuf::from(required(&mut iter, "--mask-dir")?)),
                "--rust-mask" => {
                    rust_mask = Some(RustMaskMode::parse(&required_string(
                        &mut iter,
                        "--rust-mask",
                    )?)?);
                }
                "--compare-mask-dir" => {
                    compare_mask_dir =
                        Some(PathBuf::from(required(&mut iter, "--compare-mask-dir")?));
                }
                "--write-masks" => write_masks = true,
                "--output-dir" => {
                    output_dir = Some(PathBuf::from(required(&mut iter, "--output-dir")?));
                }
                "--repeats" => repeats = required_string(&mut iter, "--repeats")?.parse()?,
                "--warmup" => warmup = required_string(&mut iter, "--warmup")?.parse()?,
                "--merge-gap" => merge_gap = required_string(&mut iter, "--merge-gap")?.parse()?,
                "--precompute-external-cc" => precompute_external_cc = true,
                "-h" | "--help" => {
                    println!(
                        "usage: golden_mask_full_timing --manifest manifest.csv --input-dir stills (--mask-dir solid_masks | --rust-mask dim-solid-v1) [--compare-mask-dir solid_masks] [--write-masks] [--output-dir out] [--repeats N] [--warmup N] [--merge-gap N] [--precompute-external-cc]"
                    );
                    std::process::exit(0);
                }
                other => return Err(format!("unknown argument: {other}").into()),
            }
        }
        let parsed = Self {
            manifest: manifest.ok_or("--manifest is required")?,
            input_dir: input_dir.ok_or("--input-dir is required")?,
            mask_dir,
            rust_mask,
            compare_mask_dir,
            write_masks,
            output_dir,
            repeats,
            warmup,
            merge_gap,
            precompute_external_cc,
        };
        if parsed.rust_mask.is_none() && parsed.mask_dir.is_none() {
            return Err("--mask-dir is required unless --rust-mask is set".into());
        }
        Ok(parsed)
    }
}

fn required(
    iter: &mut impl Iterator<Item = std::ffi::OsString>,
    flag: &str,
) -> Result<std::ffi::OsString, Box<dyn Error>> {
    iter.next()
        .ok_or_else(|| format!("missing value for {flag}").into())
}

fn required_string(
    iter: &mut impl Iterator<Item = std::ffi::OsString>,
    flag: &str,
) -> Result<String, Box<dyn Error>> {
    required(iter, flag)?
        .into_string()
        .map_err(|_| format!("{flag} value must be valid UTF-8").into())
}

fn load_cases(args: &Args) -> Result<Vec<Case>, Box<dyn Error>> {
    let manifest = fs::read_to_string(&args.manifest)?;
    let mut lines = manifest.lines();
    let header = lines
        .next()
        .map(|line| parse_csv_row(line.trim_end_matches('\r')))
        .unwrap_or_default();
    let mut cases = Vec::new();
    for line in lines {
        if line.trim().is_empty() {
            continue;
        }
        let fields = parse_csv_row(line.trim_end_matches('\r'));
        if fields.len() < 7 {
            return Err(format!("bad manifest row: {line}").into());
        }
        let label = fields[0].to_string();
        let expected_text = expected_text_from_manifest(&header, &fields);
        let (width, height) = if fields
            .get(2)
            .and_then(|field| field.parse::<usize>().ok())
            .is_some()
        {
            (fields[2].parse::<usize>()?, fields[3].parse::<usize>()?)
        } else {
            let resolution = fields
                .iter()
                .map(String::as_str)
                .find(|field| field.contains('x') && parse_resolution(field).is_ok())
                .ok_or_else(|| format!("no resolution field in manifest row: {line}"))?;
            parse_resolution(resolution)?
        };
        let raw_field = fields
            .iter()
            .map(String::as_str)
            .find(|field| field.ends_with(".raw"))
            .or_else(|| fields.get(6).map(String::as_str))
            .ok_or_else(|| format!("no raw field in manifest row: {line}"))?;
        let raw_path = args.input_dir.join(raw_field);
        let raw_luma = load_luma(&raw_path, width, height)?;
        let golden_mask = if let Some(mask_dir) = args.mask_dir.as_deref() {
            Some(load_mask_for_label(mask_dir, &label, width, height)?)
        } else {
            None
        };
        let compare_mask = if let Some(mask_dir) = args.compare_mask_dir.as_deref() {
            Some(load_mask_for_label(mask_dir, &label, width, height)?)
        } else {
            None
        };
        cases.push(Case {
            label,
            expected_text,
            width,
            height,
            raw_luma: std::sync::Arc::from(raw_luma),
            golden_mask,
            compare_mask,
        });
    }
    Ok(cases)
}

fn load_mask_for_label(
    mask_dir: &Path,
    label: &str,
    width: usize,
    height: usize,
) -> Result<Vec<u8>, Box<dyn Error>> {
    let mask_path = mask_dir.join(format!("{label}_solid.png"));
    let mask = image::open(&mask_path)
        .map_err(|err| format!("failed to load {}: {err}", mask_path.display()))?
        .into_luma8();
    if mask.width() as usize != width || mask.height() as usize != height {
        return Err(format!(
            "mask dimensions do not match manifest for {label}: mask={}x{} manifest={}x{}",
            mask.width(),
            mask.height(),
            width,
            height
        )
        .into());
    }
    Ok(mask.into_raw())
}

fn parse_csv_row(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut field = String::new();
    let mut chars = line.chars().peekable();
    let mut quoted = false;
    while let Some(ch) = chars.next() {
        match ch {
            '"' if quoted && chars.peek() == Some(&'"') => {
                field.push('"');
                chars.next();
            }
            '"' => quoted = !quoted,
            ',' if !quoted => {
                fields.push(std::mem::take(&mut field));
            }
            _ => field.push(ch),
        }
    }
    fields.push(field);
    fields
}

fn expected_text_from_manifest(header: &[String], fields: &[String]) -> Option<String> {
    const CANDIDATES: &[&str] = &[
        "expectedtext",
        "targettext",
        "decodedtext",
        "messagetext",
        "expectedlabel",
        "text",
    ];
    header
        .iter()
        .position(|name| {
            let normalized = normalize_manifest_name(name);
            CANDIDATES.contains(&normalized.as_str())
        })
        .and_then(|index| nonempty_manifest_field(fields, index))
}

fn normalize_manifest_name(name: &str) -> String {
    name.chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

fn nonempty_manifest_field(fields: &[String], index: usize) -> Option<String> {
    fields
        .get(index)
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn parse_resolution(value: &str) -> Result<(usize, usize), Box<dyn Error>> {
    let Some((width, height)) = value.split_once('x') else {
        return Err(format!("bad resolution: {value}").into());
    };
    Ok((width.parse()?, height.parse()?))
}

fn load_luma(path: &Path, width: usize, height: usize) -> Result<Vec<u8>, Box<dyn Error>> {
    let bytes = fs::read(path)?;
    let pixels = width
        .checked_mul(height)
        .ok_or("raw dimensions overflowed")?;
    if bytes.len() == pixels {
        return Ok(bytes);
    }
    let image = image::load_from_memory(&bytes)
        .map_err(|err| {
            format!(
                "{} is not raw luma or decodable image: {err}",
                path.display()
            )
        })?
        .into_luma8();
    if image.width() as usize != width || image.height() as usize != height {
        return Err(format!(
            "image dimensions do not match manifest for {}: image={}x{} manifest={}x{}",
            path.display(),
            image.width(),
            image.height(),
            width,
            height
        )
        .into());
    }
    Ok(image.into_raw())
}

fn build_rust_mask(mode: RustMaskMode, case: &Case, scratch: &mut RustMaskScratch, dst: &mut [u8]) {
    match mode {
        RustMaskMode::DimSolidV1 => {
            build_dim_solid_v1(case.width, case.height, &case.raw_luma, scratch, dst)
        }
    }
}

fn build_dim_solid_v1(
    width: usize,
    height: usize,
    gray: &[u8],
    scratch: &mut RustMaskScratch,
    dst: &mut [u8],
) {
    let pixels = width.saturating_mul(height);
    resize_zero_u16(&mut scratch.mean, pixels);
    resize_zero_u8(&mut scratch.min8, pixels);
    resize_zero_u8(&mut scratch.max8, pixels);
    resize_zero_u8(&mut scratch.dark, pixels);
    resize_zero_u8(&mut scratch.cell, pixels);
    resize_zero_u8(&mut scratch.grad8, pixels);
    resize_zero_u8(&mut scratch.grad10, pixels);
    resize_zero_u8(&mut scratch.abs5, pixels);
    resize_zero_u8(&mut scratch.abs6, pixels);
    resize_zero_u8(&mut scratch.tb7, pixels);
    resize_zero_u8(&mut scratch.tb9, pixels);
    resize_zero_u8(&mut scratch.marker, pixels);
    resize_zero_u8(&mut scratch.tmp, pixels);
    resize_zero_u8(&mut scratch.tmp2, pixels);
    dst.fill(0);

    local_mean_u8(width, height, gray, 8, &mut scratch.mean);
    local_min_max_u8(
        width,
        height,
        gray,
        8,
        &mut scratch.tmp,
        &mut scratch.tmp2,
        &mut scratch.min8,
        &mut scratch.max8,
    );

    for i in 0..pixels {
        let g = gray[i] as i32;
        let mean = scratch.mean[i] as i32;
        let min_v = scratch.min8[i];
        let max_v = scratch.max8[i];
        let grad = max_v.saturating_sub(min_v);
        let abs = (g - mean).unsigned_abs().min(255) as u8;
        let tb = max_v
            .saturating_sub(gray[i])
            .max(gray[i].saturating_sub(min_v));
        scratch.dark[i] = u8::from(g + 4 < mean);
        scratch.grad8[i] = u8::from(grad >= 8);
        scratch.grad10[i] = u8::from(grad >= 10);
        scratch.abs5[i] = u8::from(abs >= 5);
        scratch.abs6[i] = u8::from(abs >= 6);
        scratch.tb7[i] = u8::from(tb >= 7);
        scratch.tb9[i] = u8::from(tb >= 9);
    }

    build_cell_activity(width, height, gray, 16, 10, &mut scratch.cell);

    for i in 0..pixels {
        let marker = (scratch.dark[i] != 0 && scratch.grad8[i] != 0 && scratch.abs5[i] != 0)
            || (scratch.cell[i] != 0 && scratch.grad10[i] != 0 && scratch.tb7[i] != 0)
            || (scratch.dark[i] != 0 && scratch.cell[i] != 0);
        scratch.marker[i] = u8::from(marker);
    }

    close_mask(
        width,
        height,
        &scratch.marker,
        3,
        &mut scratch.tmp,
        &mut scratch.tmp2,
    );
    remove_small_components_into(
        width,
        height,
        &scratch.tmp2,
        64,
        &mut scratch.labels,
        &mut scratch.parent,
        &mut scratch.components,
        &mut scratch.tmp,
    );
    fill_component_boxes(width, height, &scratch.tmp, 64, 6.0, dst);
    close_mask(width, height, dst, 1, &mut scratch.tmp, &mut scratch.tmp2);
    remove_small_components_into(
        width,
        height,
        &scratch.tmp2,
        256,
        &mut scratch.labels,
        &mut scratch.parent,
        &mut scratch.components,
        dst,
    );
    for value in dst.iter_mut() {
        *value = if *value == 0 { 0 } else { 255 };
    }
}

fn resize_zero_u8(values: &mut Vec<u8>, len: usize) {
    values.clear();
    values.resize(len, 0);
}

fn resize_zero_u16(values: &mut Vec<u16>, len: usize) {
    values.clear();
    values.resize(len, 0);
}

fn local_mean_u8(width: usize, height: usize, gray: &[u8], radius: usize, dst: &mut [u16]) {
    let stride = width + 1;
    let mut integral = vec![0u32; (width + 1).saturating_mul(height + 1)];
    for y in 0..height {
        let mut row_sum = 0u32;
        for x in 0..width {
            row_sum += gray[y * width + x] as u32;
            integral[(y + 1) * stride + x + 1] = integral[y * stride + x + 1] + row_sum;
        }
    }
    for y in 0..height {
        let y0 = y.saturating_sub(radius);
        let y1 = (y + radius + 1).min(height);
        for x in 0..width {
            let x0 = x.saturating_sub(radius);
            let x1 = (x + radius + 1).min(width);
            let sum = integral[y1 * stride + x1]
                .saturating_sub(integral[y0 * stride + x1])
                .saturating_sub(integral[y1 * stride + x0])
                .saturating_add(integral[y0 * stride + x0]);
            let area = (x1 - x0).saturating_mul(y1 - y0).max(1) as u32;
            dst[y * width + x] = (sum / area) as u16;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn local_min_max_u8(
    width: usize,
    height: usize,
    gray: &[u8],
    radius: usize,
    hmin: &mut [u8],
    hmax: &mut [u8],
    dst_min: &mut [u8],
    dst_max: &mut [u8],
) {
    for y in 0..height {
        for x in 0..width {
            let x0 = x.saturating_sub(radius);
            let x1 = (x + radius + 1).min(width);
            let mut lo = u8::MAX;
            let mut hi = u8::MIN;
            for xx in x0..x1 {
                let value = gray[y * width + xx];
                lo = lo.min(value);
                hi = hi.max(value);
            }
            hmin[y * width + x] = lo;
            hmax[y * width + x] = hi;
        }
    }
    for y in 0..height {
        let y0 = y.saturating_sub(radius);
        let y1 = (y + radius + 1).min(height);
        for x in 0..width {
            let mut lo = u8::MAX;
            let mut hi = u8::MIN;
            for yy in y0..y1 {
                lo = lo.min(hmin[yy * width + x]);
                hi = hi.max(hmax[yy * width + x]);
            }
            dst_min[y * width + x] = lo;
            dst_max[y * width + x] = hi;
        }
    }
}

fn build_cell_activity(
    width: usize,
    height: usize,
    gray: &[u8],
    cell: usize,
    min_range: u8,
    dst: &mut [u8],
) {
    dst.fill(0);
    let cells_x = width.div_ceil(cell);
    let cells_y = height.div_ceil(cell);
    for cy in 0..cells_y {
        let y0 = cy * cell;
        let y1 = (y0 + cell).min(height);
        for cx in 0..cells_x {
            let x0 = cx * cell;
            let x1 = (x0 + cell).min(width);
            let mut lo = u8::MAX;
            let mut hi = u8::MIN;
            for y in y0..y1 {
                for x in x0..x1 {
                    let value = gray[y * width + x];
                    lo = lo.min(value);
                    hi = hi.max(value);
                }
            }
            if hi.saturating_sub(lo) < min_range {
                continue;
            }
            for y in y0..y1 {
                dst[y * width + x0..y * width + x1].fill(1);
            }
        }
    }
}

fn dilate_mask(width: usize, height: usize, src: &[u8], radius: usize, dst: &mut [u8]) {
    if radius == 0 {
        dst.copy_from_slice(src);
        return;
    }
    for y in 0..height {
        let y0 = y.saturating_sub(radius);
        let y1 = (y + radius + 1).min(height);
        for x in 0..width {
            let x0 = x.saturating_sub(radius);
            let x1 = (x + radius + 1).min(width);
            let mut active = false;
            'outer: for yy in y0..y1 {
                for xx in x0..x1 {
                    if src[yy * width + xx] != 0 {
                        active = true;
                        break 'outer;
                    }
                }
            }
            dst[y * width + x] = u8::from(active);
        }
    }
}

fn erode_mask(width: usize, height: usize, src: &[u8], radius: usize, dst: &mut [u8]) {
    if radius == 0 {
        dst.copy_from_slice(src);
        return;
    }
    for y in 0..height {
        let y0 = y.saturating_sub(radius);
        let y1 = (y + radius + 1).min(height);
        for x in 0..width {
            let x0 = x.saturating_sub(radius);
            let x1 = (x + radius + 1).min(width);
            let mut active = true;
            'outer: for yy in y0..y1 {
                for xx in x0..x1 {
                    if src[yy * width + xx] == 0 {
                        active = false;
                        break 'outer;
                    }
                }
            }
            dst[y * width + x] = u8::from(active);
        }
    }
}

fn close_mask(
    width: usize,
    height: usize,
    src: &[u8],
    radius: usize,
    tmp: &mut [u8],
    dst: &mut [u8],
) {
    dilate_mask(width, height, src, radius, tmp);
    erode_mask(width, height, tmp, radius, dst);
}

fn remove_small_components_into(
    width: usize,
    height: usize,
    src: &[u8],
    min_area: usize,
    labels: &mut Vec<u32>,
    parent: &mut Vec<u32>,
    components: &mut Vec<MaskComponent>,
    dst: &mut [u8],
) {
    label_components(width, height, src, labels, parent, components);
    dst.fill(0);
    let mut keep = vec![false; components.len().saturating_add(1)];
    for component in components.iter() {
        if component.area >= min_area {
            keep[component.label as usize] = true;
        }
    }
    for i in 0..src.len() {
        let label = labels[i] as usize;
        dst[i] = u8::from(label > 0 && keep.get(label).copied().unwrap_or(false));
    }
}

fn fill_component_boxes(
    width: usize,
    height: usize,
    src: &[u8],
    min_area: usize,
    max_aspect: f32,
    dst: &mut [u8],
) {
    let mut labels = Vec::new();
    let mut parent = Vec::new();
    let mut components = Vec::new();
    label_components(
        width,
        height,
        src,
        &mut labels,
        &mut parent,
        &mut components,
    );
    dst.fill(0);
    for component in components {
        if component.area < min_area {
            continue;
        }
        let w = component.x1.saturating_sub(component.x0).max(1);
        let h = component.y1.saturating_sub(component.y0).max(1);
        let aspect = (w.max(h) as f32) / (w.min(h) as f32);
        if aspect > max_aspect {
            continue;
        }
        for y in component.y0..component.y1.min(height) {
            dst[y * width + component.x0..y * width + component.x1.min(width)].fill(1);
        }
    }
}

fn label_components(
    width: usize,
    height: usize,
    src: &[u8],
    labels: &mut Vec<u32>,
    parent: &mut Vec<u32>,
    components: &mut Vec<MaskComponent>,
) {
    labels.clear();
    labels.resize(width.saturating_mul(height), 0);
    parent.clear();
    parent.push(0);
    let mut next_label = 1u32;
    for y in 0..height {
        for x in 0..width {
            let i = y * width + x;
            if src[i] == 0 {
                continue;
            }
            let left = if x > 0 { labels[i - 1] } else { 0 };
            let up = if y > 0 { labels[i - width] } else { 0 };
            let label = match (left, up) {
                (0, 0) => {
                    parent.push(next_label);
                    let label = next_label;
                    next_label += 1;
                    label
                }
                (a, 0) | (0, a) => find_root(parent, a),
                (a, b) => {
                    let ra = find_root(parent, a);
                    let rb = find_root(parent, b);
                    if ra != rb {
                        let lo = ra.min(rb);
                        let hi = ra.max(rb);
                        parent[hi as usize] = lo;
                    }
                    ra.min(rb)
                }
            };
            labels[i] = label;
        }
    }
    components.clear();
    let mut remap = vec![0u32; parent.len()];
    for label in 1..parent.len() {
        let root = find_root(parent, label as u32);
        let mapped = if remap[root as usize] == 0 {
            let mapped = (components.len() + 1) as u32;
            remap[root as usize] = mapped;
            components.push(MaskComponent {
                label: mapped,
                x0: width,
                y0: height,
                x1: 0,
                y1: 0,
                area: 0,
            });
            mapped
        } else {
            remap[root as usize]
        };
        remap[label] = mapped;
    }
    for y in 0..height {
        for x in 0..width {
            let i = y * width + x;
            let label = labels[i];
            if label == 0 {
                continue;
            }
            let mapped = remap[find_root(parent, label) as usize];
            labels[i] = mapped;
            let component = &mut components[mapped as usize - 1];
            component.x0 = component.x0.min(x);
            component.y0 = component.y0.min(y);
            component.x1 = component.x1.max(x + 1);
            component.y1 = component.y1.max(y + 1);
            component.area += 1;
        }
    }
}

fn find_root(parent: &mut [u32], mut label: u32) -> u32 {
    while parent[label as usize] != label {
        let next = parent[label as usize];
        let root = parent[next as usize];
        parent[label as usize] = root;
        label = next;
    }
    label
}

#[derive(Default)]
struct MaskCompare {
    intersection: usize,
    union: usize,
    reference_pixels: usize,
    candidate_pixels: usize,
}

fn compare_masks(reference: Option<&[u8]>, candidate: &[u8]) -> MaskCompare {
    let Some(reference) = reference else {
        return MaskCompare::default();
    };
    let mut out = MaskCompare::default();
    for (&a, &b) in reference.iter().zip(candidate) {
        let ra = a != 0;
        let cb = b != 0;
        out.reference_pixels += usize::from(ra);
        out.candidate_pixels += usize::from(cb);
        out.intersection += usize::from(ra && cb);
        out.union += usize::from(ra || cb);
    }
    out
}

fn write_mask_png(
    path: &Path,
    width: usize,
    height: usize,
    mask: &[u8],
) -> Result<(), Box<dyn Error>> {
    let image = image::GrayImage::from_raw(width as u32, height as u32, mask.to_vec())
        .ok_or("failed to build mask image")?;
    image.save(path)?;
    Ok(())
}

fn emit_row_runs_chunk8_flat_into(case: &Case, dst: &mut CaseRuns) {
    emit_row_runs_chunk8_mask_into(
        case.width,
        case.height,
        case.golden_mask
            .as_deref()
            .expect("precomputed mask should be loaded"),
        dst,
    );
}

fn emit_row_runs_chunk8_mask_into(width: usize, height: usize, mask: &[u8], dst: &mut CaseRuns) {
    dst.runs.clear();
    dst.row_offsets.clear();
    dst.mask_pixels = 0;
    for y in 0..height {
        dst.row_offsets.push(dst.runs.len());
        let row = &mask[y * width..(y + 1) * width];
        let mut x = 0usize;
        while x < width {
            while x + 16 <= width && load_u128(row, x) == 0 {
                x += 16;
            }
            while x + 8 <= width && load_u64(row, x) == 0 {
                x += 8;
            }
            while x < width && row[x] == 0 {
                x += 1;
            }
            if x >= width {
                break;
            }
            let start = x;
            while x + 16 <= width && load_u128(row, x) == u128::MAX {
                x += 16;
            }
            while x + 8 <= width && load_u64(row, x) == u64::MAX {
                x += 8;
            }
            while x < width && row[x] != 0 {
                x += 1;
            }
            let end = x;
            dst.mask_pixels = dst.mask_pixels.saturating_add(end.saturating_sub(start));
            dst.runs.push(ComponentRunSpan {
                y: y as u32,
                start_x: start as u32,
                end_x: end as u32,
                label: 0,
            });
        }
    }
    dst.row_offsets.push(dst.runs.len());
}

#[inline(always)]
fn load_u64(row: &[u8], x: usize) -> u64 {
    u64::from_ne_bytes(row[x..x + 8].try_into().expect("u64 chunk in bounds"))
}

#[inline(always)]
fn load_u128(row: &[u8], x: usize) -> u128 {
    u128::from_ne_bytes(row[x..x + 16].try_into().expect("u128 chunk in bounds"))
}

fn label_row_runs_external_reuse<'a>(
    runs: &CaseRuns,
    scratch: &'a mut ExternalLabelScratch,
) -> Result<&'a LiveFastedgeExternalCcRuns, Box<dyn Error>> {
    scratch.parent.clear();
    scratch.x0.clear();
    scratch.y0.clear();
    scratch.x1.clear();
    scratch.y1.clear();
    scratch.pixels.clear();
    scratch.parent.push(0);
    scratch.x0.push(0);
    scratch.y0.push(0);
    scratch.x1.push(0);
    scratch.y1.push(0);
    scratch.pixels.push(0);
    scratch.previous.clear();
    scratch.current.clear();
    scratch.external.runs.clear();
    scratch.external.row_offsets.clear();

    for y in 0..runs.row_offsets.len().saturating_sub(1) {
        scratch
            .external
            .row_offsets
            .push(scratch.external.runs.len());
        scratch.current.clear();
        let start = runs.row_offsets[y];
        let end = runs.row_offsets[y + 1];
        scratch.current.extend_from_slice(&runs.runs[start..end]);
        scratch.labeler.apply(
            ComponentRunOnlineBoundsLabelArgs {
                current_runs: scratch.current.as_mut_slice(),
                previous_runs: scratch.previous.as_slice(),
                parent: &mut scratch.parent,
                x0: &mut scratch.x0,
                y0: &mut scratch.y0,
                x1: &mut scratch.x1,
                y1: &mut scratch.y1,
                pixels: &mut scratch.pixels,
            },
            &mut scratch.scratch,
        )?;
        scratch
            .external
            .runs
            .extend(
                scratch
                    .current
                    .iter()
                    .copied()
                    .map(|run| ComponentRunRecord {
                        y: run.y as u16,
                        x0: run.start_x as u16,
                        x1: run.end_x as u16,
                        label: run.label as u16,
                    }),
            );
        scratch.previous.clear();
        scratch.previous.extend_from_slice(&scratch.current);
    }
    scratch
        .external
        .row_offsets
        .push(scratch.external.runs.len());
    scratch.external.parent.clear();
    scratch.external.parent.extend_from_slice(&scratch.parent);
    scratch.external.x0.clear();
    scratch.external.x0.extend_from_slice(&scratch.x0);
    scratch.external.y0.clear();
    scratch.external.y0.extend_from_slice(&scratch.y0);
    scratch.external.x1.clear();
    scratch.external.x1.extend_from_slice(&scratch.x1);
    scratch.external.y1.clear();
    scratch.external.y1.extend_from_slice(&scratch.y1);
    scratch.external.pixels.clear();
    scratch.external.pixels.extend_from_slice(&scratch.pixels);
    scratch.external.mask_pixels = runs.mask_pixels;
    Ok(&scratch.external)
}

fn clone_external_cc(src: &LiveFastedgeExternalCcRuns) -> LiveFastedgeExternalCcRuns {
    LiveFastedgeExternalCcRuns {
        runs: src.runs.clone(),
        row_offsets: src.row_offsets.clone(),
        parent: src.parent.clone(),
        x0: src.x0.clone(),
        y0: src.y0.clone(),
        x1: src.x1.clone(),
        y1: src.y1.clone(),
        pixels: src.pixels.clone(),
        mask_pixels: src.mask_pixels,
    }
}

fn per_frame_csv(records: &[Record]) -> String {
    let mut out = String::new();
    out.push_str(
        "label,expected_text,repeat_index,width,height,detections,roi_count,output_roi_count,trace_roi_area_sum,trace_roi_area_max,trace_candidate_roots,trace_touched_roots,quads_before_dedup,quads_after_dedup,cc_runs,cc_labels,mask_pixels,mask_create_ms,compare_iou,compare_precision,compare_recall,compare_reference_pixels,compare_candidate_pixels,golden_emit_ms,golden_label_ms,golden_emit_label_ms,detector_total_ms,total_ms,source_setup_ms,mask_prep_ms,mask_cell_stats_ms,mask_grid_build_ms,mask_emit_ms,ccl_roi_select_ms,prepare_trace_rois_ms,external_cc_inject_ms,materialize_compact_runs_ms,roi_quads_ms,trace_compact_quads_ms,append_hull_dp_quads_ms,append_boundary_extrema_quads_ms,trace_publish_ms,trace_join_ms,trace_workspace_prepare_ms,trace_relabel_ms,trace_root_chain_ms,trace_post_compact_ms,trace_ready_finalize_ms,trace_prebuild_ms,selective_trace_predecode_ms,prepare_variant_source_ms,predecode_edge_refine_ms,decode_post_ms,quad_dedup_ms,build_primary_variants_ms,decode_base_ms,filter_primary_variants_ms,pregate_primary_variants_ms,decode_primary_variants_ms,prepare_supplemental_source_ms,pregate_supplemental_source_ms,build_supplemental_variants_ms,pregate_supplemental_variants_ms,decode_supplemental_variants_ms,final_postprocess_ms\n",
    );
    for r in records {
        let compare_iou = if r.compare_union == 0 {
            0.0
        } else {
            r.compare_intersection as f64 / r.compare_union as f64
        };
        let compare_precision = if r.compare_candidate_pixels == 0 {
            0.0
        } else {
            r.compare_intersection as f64 / r.compare_candidate_pixels as f64
        };
        let compare_recall = if r.compare_reference_pixels == 0 {
            0.0
        } else {
            r.compare_intersection as f64 / r.compare_reference_pixels as f64
        };
        out.push_str(&format!(
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{:.6},{:.6},{:.6},{:.6},{},{},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6}\n",
            csv_field(&r.label),
            csv_field(r.expected_text.as_deref().unwrap_or("")),
            r.repeat_index,
            r.width,
            r.height,
            r.detections,
            r.roi_count,
            r.output_roi_count,
            r.trace_roi_area_sum,
            r.trace_roi_area_max,
            r.trace_candidate_roots,
            r.trace_touched_roots,
            r.quads_before_dedup,
            r.quads_after_dedup,
            r.cc_runs,
            r.cc_labels,
            r.mask_pixels,
            ms(r.mask_create),
            compare_iou,
            compare_precision,
            compare_recall,
            r.compare_reference_pixels,
            r.compare_candidate_pixels,
            ms(r.golden_emit),
            ms(r.golden_label),
            ms(r.golden_emit_label),
            ms(r.detector_total),
            ms(r.total),
            ms(r.source_setup),
            ms(r.mask_prep),
            ms(r.mask_cell_stats),
            ms(r.mask_grid_build),
            ms(r.mask_emit),
            ms(r.ccl_roi_select),
            ms(r.prepare_trace_rois),
            ms(r.external_cc_inject),
            ms(r.materialize_compact_runs),
            ms(r.roi_quads),
            ms(r.trace_compact_quads),
            ms(r.append_hull_dp_quads),
            ms(r.append_boundary_extrema_quads),
            ms(r.trace_publish),
            ms(r.trace_join),
            ms(r.trace_workspace_prepare),
            ms(r.trace_relabel),
            ms(r.trace_root_chain),
            ms(r.trace_post_compact),
            ms(r.trace_ready_finalize),
            ms(r.trace_prebuild),
            ms(r.selective_trace_predecode),
            ms(r.prepare_variant_source),
            ms(r.predecode_edge_refine),
            ms(r.decode_post),
            ms(r.quad_dedup),
            ms(r.build_primary_variants),
            ms(r.decode_base),
            ms(r.filter_primary_variants),
            ms(r.pregate_primary_variants),
            ms(r.decode_primary_variants),
            ms(r.prepare_supplemental_source),
            ms(r.pregate_supplemental_source),
            ms(r.build_supplemental_variants),
            ms(r.pregate_supplemental_variants),
            ms(r.decode_supplemental_variants),
            ms(r.final_postprocess),
        ));
    }
    out
}

fn detections_csv(records: &[Record]) -> String {
    let mut out = String::from(
        "label,expected_text,repeat_index,width,height,detection_count,unique_id_count,detected_ids,rotations,hamming_distances,corners\n",
    );
    for r in records {
        out.push_str(&format!(
            "{},{},{},{},{},{},{},{},{},{},{}\n",
            csv_field(&r.label),
            csv_field(r.expected_text.as_deref().unwrap_or("")),
            r.repeat_index,
            r.width,
            r.height,
            r.detected_items.len(),
            detection_unique_id_count(&r.detected_items),
            csv_field(&detection_ids_csv(&r.detected_items)),
            csv_field(&detection_rotations_csv(&r.detected_items)),
            csv_field(&detection_hamming_csv(&r.detected_items)),
            csv_field(&detection_corners_csv(&r.detected_items)),
        ));
    }
    out
}

fn quads_csv(records: &[Record]) -> String {
    let mut out = String::from("label,repeat_index,width,height,quad_index,corners\n");
    for r in records {
        for (quad_index, quad) in r.quad_items.iter().enumerate() {
            out.push_str(&format!(
                "{},{},{},{},{},{}\n",
                csv_field(&r.label),
                r.repeat_index,
                r.width,
                r.height,
                quad_index,
                csv_field(&quad_corners_csv(*quad)),
            ));
        }
    }
    out
}

fn rois_csv(records: &[Record]) -> String {
    let mut out = String::from("label,repeat_index,width,height,roi_index,x,y,w,h\n");
    for r in records {
        for (roi_index, roi) in r.roi_items.iter().enumerate() {
            out.push_str(&format!(
                "{},{},{},{},{},{},{},{},{}\n",
                csv_field(&r.label),
                r.repeat_index,
                r.width,
                r.height,
                roi_index,
                roi.x,
                roi.y,
                roi.width,
                roi.height,
            ));
        }
    }
    out
}

fn detection_summary_csv(records: &[Record]) -> String {
    let mut summaries = BTreeMap::<String, DetectionSummary>::new();
    for r in records {
        let summary = summaries.entry(r.label.clone()).or_default();
        summary.expected_text = summary
            .expected_text
            .take()
            .or_else(|| r.expected_text.clone());
        if summary.frames == 0 {
            summary.min_detections = r.detected_items.len();
        } else {
            summary.min_detections = summary.min_detections.min(r.detected_items.len());
        }
        summary.frames = summary.frames.saturating_add(1);
        summary.total_detections = summary
            .total_detections
            .saturating_add(r.detected_items.len());
        summary.max_detections = summary.max_detections.max(r.detected_items.len());
        if r.detected_items.is_empty() {
            summary.zero_detection_frames = summary.zero_detection_frames.saturating_add(1);
        }
        for detection in &r.detected_items {
            summary.unique_ids.insert(detection.id);
        }
    }

    let mut out = String::from(
        "label,expected_text,frames,total_detections,avg_detections,min_detections,max_detections,zero_detection_frames,unique_id_count,unique_ids\n",
    );
    for (label, summary) in summaries {
        let min_detections = if summary.frames == 0 {
            0
        } else {
            summary.min_detections
        };
        let avg_detections = if summary.frames == 0 {
            0.0
        } else {
            summary.total_detections as f64 / summary.frames as f64
        };
        out.push_str(&format!(
            "{},{},{},{},{:.6},{},{},{},{},{}\n",
            csv_field(&label),
            csv_field(summary.expected_text.as_deref().unwrap_or("")),
            summary.frames,
            summary.total_detections,
            avg_detections,
            min_detections,
            summary.max_detections,
            summary.zero_detection_frames,
            summary.unique_ids.len(),
            csv_field(&summary.unique_ids_csv()),
        ));
    }
    out
}

#[derive(Default)]
struct DetectionSummary {
    expected_text: Option<String>,
    frames: usize,
    total_detections: usize,
    min_detections: usize,
    max_detections: usize,
    zero_detection_frames: usize,
    unique_ids: BTreeSet<u32>,
}

impl DetectionSummary {
    fn unique_ids_csv(&self) -> String {
        self.unique_ids
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(";")
    }
}

fn detection_ids_csv(detections: &[ArucoDetection2d]) -> String {
    detections
        .iter()
        .map(|detection| detection.id.to_string())
        .collect::<Vec<_>>()
        .join(";")
}

fn detection_unique_id_count(detections: &[ArucoDetection2d]) -> usize {
    detections
        .iter()
        .map(|detection| detection.id)
        .collect::<BTreeSet<_>>()
        .len()
}

fn detection_rotations_csv(detections: &[ArucoDetection2d]) -> String {
    detections
        .iter()
        .map(|detection| detection.rotation.to_string())
        .collect::<Vec<_>>()
        .join(";")
}

fn detection_hamming_csv(detections: &[ArucoDetection2d]) -> String {
    detections
        .iter()
        .map(|detection| detection.hamming_distance.to_string())
        .collect::<Vec<_>>()
        .join(";")
}

fn detection_corners_csv(detections: &[ArucoDetection2d]) -> String {
    detections
        .iter()
        .map(|detection| quad_corners_csv(detection.quad))
        .collect::<Vec<_>>()
        .join(";")
}

fn quad_corners_csv(quad: eidos_aruco::ArucoQuad) -> String {
    quad.corners
        .iter()
        .map(|point| format!("{}:{}", point.x, point.y))
        .collect::<Vec<_>>()
        .join("|")
}

fn csv_field(value: &str) -> String {
    if value
        .bytes()
        .any(|byte| matches!(byte, b',' | b'"' | b'\n' | b'\r'))
    {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

fn stage_stats_csv(records: &[Record]) -> String {
    let mut out = String::from("metric,avg_ms,p50_ms,p90_ms,p95_ms,p99_ms,max_ms\n");
    push_stage(
        &mut out,
        "mask_create",
        records.iter().map(|r| r.mask_create),
    );
    push_stage(
        &mut out,
        "golden_emit",
        records.iter().map(|r| r.golden_emit),
    );
    push_stage(
        &mut out,
        "golden_label",
        records.iter().map(|r| r.golden_label),
    );
    push_stage(
        &mut out,
        "golden_emit_label",
        records.iter().map(|r| r.golden_emit_label),
    );
    push_stage(
        &mut out,
        "detector_total",
        records.iter().map(|r| r.detector_total),
    );
    push_stage(&mut out, "TOTAL", records.iter().map(|r| r.total));
    push_stage(
        &mut out,
        "source_setup",
        records.iter().map(|r| r.source_setup),
    );
    push_stage(&mut out, "mask_prep", records.iter().map(|r| r.mask_prep));
    push_stage(
        &mut out,
        "mask_cell_stats",
        records.iter().map(|r| r.mask_cell_stats),
    );
    push_stage(
        &mut out,
        "mask_grid_build",
        records.iter().map(|r| r.mask_grid_build),
    );
    push_stage(&mut out, "mask_emit", records.iter().map(|r| r.mask_emit));
    push_stage(
        &mut out,
        "ccl_roi_select",
        records.iter().map(|r| r.ccl_roi_select),
    );
    push_stage(
        &mut out,
        "prepare_trace_rois",
        records.iter().map(|r| r.prepare_trace_rois),
    );
    push_stage(
        &mut out,
        "external_cc_inject",
        records.iter().map(|r| r.external_cc_inject),
    );
    push_stage(
        &mut out,
        "materialize_compact_runs",
        records.iter().map(|r| r.materialize_compact_runs),
    );
    push_stage(&mut out, "roi_quads", records.iter().map(|r| r.roi_quads));
    push_stage(
        &mut out,
        "trace_compact_quads",
        records.iter().map(|r| r.trace_compact_quads),
    );
    push_stage(
        &mut out,
        "append_hull_dp_quads",
        records.iter().map(|r| r.append_hull_dp_quads),
    );
    push_stage(
        &mut out,
        "append_boundary_extrema_quads",
        records.iter().map(|r| r.append_boundary_extrema_quads),
    );
    push_stage(
        &mut out,
        "prepare_variant_source",
        records.iter().map(|r| r.prepare_variant_source),
    );
    push_stage(
        &mut out,
        "predecode_edge_refine",
        records.iter().map(|r| r.predecode_edge_refine),
    );
    push_stage(
        &mut out,
        "decode_post",
        records.iter().map(|r| r.decode_post),
    );
    push_stage(&mut out, "quad_dedup", records.iter().map(|r| r.quad_dedup));
    push_stage(
        &mut out,
        "build_primary_variants",
        records.iter().map(|r| r.build_primary_variants),
    );
    push_stage(
        &mut out,
        "decode_base",
        records.iter().map(|r| r.decode_base),
    );
    push_stage(
        &mut out,
        "filter_primary_variants",
        records.iter().map(|r| r.filter_primary_variants),
    );
    push_stage(
        &mut out,
        "pregate_primary_variants",
        records.iter().map(|r| r.pregate_primary_variants),
    );
    push_stage(
        &mut out,
        "decode_primary_variants",
        records.iter().map(|r| r.decode_primary_variants),
    );
    push_stage(
        &mut out,
        "final_postprocess",
        records.iter().map(|r| r.final_postprocess),
    );
    out
}

fn deep_stage_stats_csv(records: &[Record]) -> String {
    let mut out = String::from("kind,metric,avg,p50,p90,p95,p99,max\n");
    push_deep_stage(
        &mut out,
        "time_ms",
        "decode_primary_core",
        records.iter().map(|r| r.decode_primary_core),
    );
    push_deep_stage(
        &mut out,
        "time_ms",
        "failed_local_filter_build",
        records.iter().map(|r| r.failed_local_filter_build),
    );
    push_deep_stage(
        &mut out,
        "time_ms",
        "failed_local_decode",
        records.iter().map(|r| r.failed_local_decode),
    );
    push_deep_stage(
        &mut out,
        "time_ms",
        "failed_extra_perspective_build",
        records.iter().map(|r| r.failed_extra_perspective_build),
    );
    push_deep_stage(
        &mut out,
        "time_ms",
        "failed_extra_perspective_decode",
        records.iter().map(|r| r.failed_extra_perspective_decode),
    );
    push_deep_stage(
        &mut out,
        "time_ms",
        "failed_fine_filter_build",
        records.iter().map(|r| r.failed_fine_filter_build),
    );
    push_deep_stage(
        &mut out,
        "time_ms",
        "failed_fine_decode",
        records.iter().map(|r| r.failed_fine_decode),
    );
    push_deep_stage(
        &mut out,
        "time_ms",
        "final_outer_border_gate",
        records.iter().map(|r| r.final_outer_border_gate),
    );
    push_deep_stage(
        &mut out,
        "time_ms",
        "final_fast_fp_gate",
        records.iter().map(|r| r.final_fast_fp_gate),
    );
    push_deep_stage(
        &mut out,
        "time_ms",
        "final_same_id_geom_alt",
        records.iter().map(|r| r.final_same_id_geom_alt),
    );
    push_deep_stage(
        &mut out,
        "time_ms",
        "final_same_id_evidence_alt",
        records.iter().map(|r| r.final_same_id_evidence_alt),
    );
    push_deep_stage(
        &mut out,
        "time_ms",
        "final_cross_id_evidence",
        records.iter().map(|r| r.final_cross_id_evidence),
    );
    push_deep_stage(
        &mut out,
        "time_ms",
        "final_corrected_edge_filter",
        records.iter().map(|r| r.final_corrected_edge_filter),
    );
    push_deep_stage(
        &mut out,
        "time_ms",
        "final_detection_dedup",
        records.iter().map(|r| r.final_detection_dedup),
    );
    push_deep_stage(
        &mut out,
        "time_ms",
        "final_corner_postprocess",
        records.iter().map(|r| r.final_corner_postprocess),
    );
    push_deep_stage(
        &mut out,
        "time_ms",
        "final_geom_cleanup",
        records.iter().map(|r| r.final_geom_cleanup),
    );
    push_deep_stage(
        &mut out,
        "time_ms",
        "final_source_quad_snap",
        records.iter().map(|r| r.final_source_quad_snap),
    );
    push_count_stage(
        &mut out,
        "count",
        "roi_quads_after_dedup",
        records.iter().map(|r| r.quads_after_dedup),
    );
    push_count_stage(
        &mut out,
        "count",
        "variant_source_quad_count",
        records.iter().map(|r| r.variant_source_quad_count),
    );
    push_count_stage(
        &mut out,
        "count",
        "primary_variant_quad_count",
        records.iter().map(|r| r.primary_variant_quad_count),
    );
    push_count_stage(
        &mut out,
        "count",
        "pregated_primary_variant_quad_count",
        records
            .iter()
            .map(|r| r.pregated_primary_variant_quad_count),
    );
    push_count_stage(
        &mut out,
        "count",
        "base_extra_decode_quad_count",
        records.iter().map(|r| r.base_extra_decode_quad_count),
    );
    push_count_stage(
        &mut out,
        "count",
        "failed_local_source_quad_count",
        records.iter().map(|r| r.failed_local_source_quad_count),
    );
    push_count_stage(
        &mut out,
        "count",
        "failed_local_variant_quad_count",
        records.iter().map(|r| r.failed_local_variant_quad_count),
    );
    push_count_stage(
        &mut out,
        "count",
        "failed_extra_perspective_quad_count",
        records
            .iter()
            .map(|r| r.failed_extra_perspective_quad_count),
    );
    push_count_stage(
        &mut out,
        "count",
        "failed_fine_source_quad_count",
        records.iter().map(|r| r.failed_fine_source_quad_count),
    );
    push_count_stage(
        &mut out,
        "count",
        "failed_fine_variant_quad_count",
        records.iter().map(|r| r.failed_fine_variant_quad_count),
    );
    push_count_stage(
        &mut out,
        "count",
        "primary_core_added_detection_count",
        records.iter().map(|r| r.primary_core_added_detection_count),
    );
    push_count_stage(
        &mut out,
        "count",
        "failed_local_added_detection_count",
        records.iter().map(|r| r.failed_local_added_detection_count),
    );
    push_count_stage(
        &mut out,
        "count",
        "failed_extra_perspective_added_detection_count",
        records
            .iter()
            .map(|r| r.failed_extra_perspective_added_detection_count),
    );
    push_count_stage(
        &mut out,
        "count",
        "failed_fine_added_detection_count",
        records.iter().map(|r| r.failed_fine_added_detection_count),
    );
    push_count_stage(
        &mut out,
        "count",
        "supplemental_source_quad_count",
        records.iter().map(|r| r.supplemental_source_quad_count),
    );
    push_count_stage(
        &mut out,
        "count",
        "supplemental_variant_quad_count",
        records.iter().map(|r| r.supplemental_variant_quad_count),
    );
    push_count_stage(
        &mut out,
        "count",
        "supplemental_decode_quad_count",
        records.iter().map(|r| r.supplemental_decode_quad_count),
    );
    out
}

fn print_stats(records: &[Record]) {
    eprintln!("metric,avg_ms,p50_ms,p90_ms,p95_ms,p99_ms,max_ms");
    print_stage("mask_create", records.iter().map(|r| r.mask_create));
    print_stage("golden_emit", records.iter().map(|r| r.golden_emit));
    print_stage("golden_label", records.iter().map(|r| r.golden_label));
    print_stage(
        "golden_emit_label",
        records.iter().map(|r| r.golden_emit_label),
    );
    print_stage("detector_total", records.iter().map(|r| r.detector_total));
    print_stage("TOTAL", records.iter().map(|r| r.total));
    print_stage("source_setup", records.iter().map(|r| r.source_setup));
    print_stage("mask_prep", records.iter().map(|r| r.mask_prep));
    print_stage(
        "external_cc_inject",
        records.iter().map(|r| r.external_cc_inject),
    );
    print_stage("ccl_roi_select", records.iter().map(|r| r.ccl_roi_select));
    print_stage(
        "prepare_trace_rois",
        records.iter().map(|r| r.prepare_trace_rois),
    );
    print_stage(
        "materialize_compact_runs",
        records.iter().map(|r| r.materialize_compact_runs),
    );
    print_stage("roi_quads", records.iter().map(|r| r.roi_quads));
    print_stage(
        "trace_compact_quads",
        records.iter().map(|r| r.trace_compact_quads),
    );
    print_stage(
        "append_hull_dp_quads",
        records.iter().map(|r| r.append_hull_dp_quads),
    );
    print_stage(
        "append_boundary_extrema_quads",
        records.iter().map(|r| r.append_boundary_extrema_quads),
    );
    print_stage(
        "prepare_variant_source",
        records.iter().map(|r| r.prepare_variant_source),
    );
    print_stage(
        "predecode_edge_refine",
        records.iter().map(|r| r.predecode_edge_refine),
    );
    print_stage("decode_post", records.iter().map(|r| r.decode_post));
    print_stage("quad_dedup", records.iter().map(|r| r.quad_dedup));
    print_stage(
        "build_primary_variants",
        records.iter().map(|r| r.build_primary_variants),
    );
    print_stage("decode_base", records.iter().map(|r| r.decode_base));
    print_stage(
        "filter_primary_variants",
        records.iter().map(|r| r.filter_primary_variants),
    );
    print_stage(
        "pregate_primary_variants",
        records.iter().map(|r| r.pregate_primary_variants),
    );
    print_stage(
        "decode_primary_variants",
        records.iter().map(|r| r.decode_primary_variants),
    );
    print_stage(
        "prepare_supplemental_source",
        records.iter().map(|r| r.prepare_supplemental_source),
    );
    print_stage(
        "pregate_supplemental_source",
        records.iter().map(|r| r.pregate_supplemental_source),
    );
    print_stage(
        "build_supplemental_variants",
        records.iter().map(|r| r.build_supplemental_variants),
    );
    print_stage(
        "pregate_supplemental_variants",
        records.iter().map(|r| r.pregate_supplemental_variants),
    );
    print_stage(
        "decode_supplemental_variants",
        records.iter().map(|r| r.decode_supplemental_variants),
    );
    print_stage(
        "final_postprocess",
        records.iter().map(|r| r.final_postprocess),
    );
    eprintln!(
        "detections,total={},avg_per_frame={:.3},min={},max={}",
        records.iter().map(|r| r.detections).sum::<usize>(),
        records.iter().map(|r| r.detections).sum::<usize>() as f64 / records.len().max(1) as f64,
        records.iter().map(|r| r.detections).min().unwrap_or(0),
        records.iter().map(|r| r.detections).max().unwrap_or(0),
    );
    let roi_area_pct = records
        .iter()
        .map(|r| {
            let frame = r.width.saturating_mul(r.height).max(1);
            r.trace_roi_area_sum as f64 * 100.0 / frame as f64
        })
        .collect::<Vec<_>>();
    eprintln!(
        "roi_area_pct,avg={:.3},p50={:.3},p95={:.3},max={:.3},full_frame_samples={}",
        avg(&roi_area_pct),
        percentile(roi_area_pct.clone(), 0.50),
        percentile(roi_area_pct.clone(), 0.95),
        roi_area_pct.iter().copied().fold(0.0, f64::max),
        roi_area_pct.iter().filter(|area| **area >= 99.9).count(),
    );
}

fn push_stage(out: &mut String, name: &str, values: impl Iterator<Item = Duration>) {
    let values = values.map(ms).collect::<Vec<_>>();
    out.push_str(&format!(
        "{},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6}\n",
        name,
        avg(&values),
        percentile(values.clone(), 0.50),
        percentile(values.clone(), 0.90),
        percentile(values.clone(), 0.95),
        percentile(values.clone(), 0.99),
        values.iter().copied().fold(0.0, f64::max)
    ));
}

fn push_deep_stage(
    out: &mut String,
    kind: &str,
    name: &str,
    values: impl Iterator<Item = Duration>,
) {
    let values = values.map(ms).collect::<Vec<_>>();
    push_f64_stats(out, kind, name, values);
}

fn push_count_stage(out: &mut String, kind: &str, name: &str, values: impl Iterator<Item = usize>) {
    let values = values.map(|value| value as f64).collect::<Vec<_>>();
    push_f64_stats(out, kind, name, values);
}

fn push_f64_stats(out: &mut String, kind: &str, name: &str, values: Vec<f64>) {
    out.push_str(&format!(
        "{},{},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6}\n",
        kind,
        name,
        avg(&values),
        percentile(values.clone(), 0.50),
        percentile(values.clone(), 0.90),
        percentile(values.clone(), 0.95),
        percentile(values.clone(), 0.99),
        values.iter().copied().fold(0.0, f64::max)
    ));
}

fn print_stage(name: &str, values: impl Iterator<Item = Duration>) {
    let values = values.map(ms).collect::<Vec<_>>();
    eprintln!(
        "{},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6}",
        name,
        avg(&values),
        percentile(values.clone(), 0.50),
        percentile(values.clone(), 0.90),
        percentile(values.clone(), 0.95),
        percentile(values.clone(), 0.99),
        values.iter().copied().fold(0.0, f64::max)
    );
}

fn ms(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1_000.0
}

fn avg(values: &[f64]) -> f64 {
    if values.is_empty() {
        0.0
    } else {
        values.iter().sum::<f64>() / values.len() as f64
    }
}

fn percentile(mut values: Vec<f64>, p: f64) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    values.sort_by(|a, b| a.total_cmp(b));
    let index = ((values.len() as f64 * p).ceil() as usize)
        .saturating_sub(1)
        .min(values.len().saturating_sub(1));
    values[index]
}
