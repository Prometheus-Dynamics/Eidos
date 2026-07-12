#![allow(clippy::print_stdout, clippy::print_stderr)]

#[path = "loaded_call_pmu.rs"]
mod loaded_call_pmu;

use eidos::{
    aruco,
    core::{ColorSpace, EidosError, FourCc, FrameLease, MediaFormat, Resolution, Rgba8},
    draw::{DetectionDrawArgs, DetectionDrawer, DrawArgs, DrawConfig, DrawPrimitive},
    io::{WriteDebugImage, write_ppm},
    mask::{
        ComponentRunOnlineBoundsLabelArgs, ComponentRunOnlineBoundsLabeler,
        ComponentRunOnlineLabelConfig, ComponentRunOnlineLabelScratch, ComponentRunRecord,
        ComponentRunSpan,
    },
};
use font8x8::{BASIC_FONTS, UnicodeFonts};
use image::{Rgb, RgbImage, imageops};
use std::{
    collections::{HashMap, hash_map::Entry},
    convert::TryInto,
    env,
    error::Error,
    fs::{self, File},
    io::{BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

const FAILED_LOCAL_SPLIT_KIND_NAMES: [&str; 6] = [
    "parallelogram",
    "side",
    "base",
    "base_translate",
    "scaled",
    "scaled_translate",
];

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse()?;
    #[cfg(feature = "rayon")]
    if env::var_os("EIDOS_RAYON_USE_CURRENT_THREAD").is_none_or(|value| value != "0") {
        let threads = env::var("RAYON_NUM_THREADS")
            .ok()
            .and_then(|value| value.parse::<usize>().ok())
            .unwrap_or(2)
            .max(1);
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .use_current_thread()
            .build_global()?;
    }
    if args.decode_stage_sheets || args.decode_debug_quads_csv {
        aruco::set_live_debug_decode_quads_enabled(true);
    }
    fs::create_dir_all(&args.output_dir)?;

    let inputs = args.inputs()?;
    if inputs.is_empty() {
        return Err("no input frames found".into());
    }

    eidos_fastedge_env::install_live_fastedge_env_defaults();
    let mut loaded_call_pmu = env::var_os("EIDOS_LOADED_CALL_PMU_CSV")
        .map(|path| loaded_call_pmu::LoadedCallPmu::open(Path::new(&path)))
        .transpose()
        .map_err(|error| format!("loaded-call PMU: {error}"))?;

    let detections_dir = args.output_dir.join("detections");
    fs::create_dir_all(&detections_dir)?;
    let overlays_dir = args.output_dir.join("overlays");
    if args.write_overlays {
        fs::create_dir_all(&overlays_dir)?;
    }
    let masks_dir = args.output_dir.join("masks");
    if args.write_mask_images {
        fs::create_dir_all(&masks_dir)?;
    }
    let sparse_gate_dir = args.output_dir.join("sparse_gates");
    if args.sparse_gate_images {
        fs::create_dir_all(&sparse_gate_dir)?;
    }
    let stage_sheets_dir = args.output_dir.join("stage_sheets");
    if args.mask_dir.is_some() || args.stage_sheets {
        fs::create_dir_all(&stage_sheets_dir)?;
    }
    let decode_stage_sheets_dir = args.output_dir.join("decode_stage_sheets");
    if args.decode_stage_sheets {
        fs::create_dir_all(&decode_stage_sheets_dir)?;
    }
    let mut sparse_gate_records = Vec::new();
    let mut chunk_component_records = Vec::new();

    let mut combined = csv::Writer::from_path(args.output_dir.join("detections_all.csv"))?;
    combined.write_record([
        "label",
        "detection_index",
        "id",
        "rotation",
        "hamming",
        "x0",
        "y0",
        "x1",
        "y1",
        "x2",
        "y2",
        "x3",
        "y3",
    ])?;
    let mut family_grid = args
        .family_grid_report
        .then(|| csv::Writer::from_path(args.output_dir.join("family_grid.csv")))
        .transpose()?;
    if let Some(writer) = family_grid.as_mut() {
        writer.write_record([
            "label",
            "detection_index",
            "outcome",
            "configured_error",
            "configured_within_cell_error",
            "configured_contrast",
            "alternative_dictionary",
            "alternative_size",
            "alternative_id",
            "alternative_rotation",
            "alternative_error",
            "alternative_within_cell_error",
            "alternative_contrast",
            "larger_dictionary",
            "larger_size",
            "larger_id",
            "larger_rotation",
            "larger_hamming",
            "larger_threshold",
            "larger_error",
            "larger_within_cell_error",
            "larger_contrast",
            "configured_minus_larger_error",
            "configured_minus_larger_within_cell_error",
            "larger_ambiguous",
            "larger_initial_thresholds_pass",
        ])?;
    }
    let mut candidate_features = if args.candidate_features {
        let mut writer = csv::Writer::from_path(args.output_dir.join("candidate_features.csv"))?;
        writer.write_record([
            "label",
            "candidate_index",
            "source_index",
            "accepted",
            "accepted_id",
            "accepted_iou_x1000",
            "candidate_decodes",
            "candidate_decoded_id",
            "candidate_decoded_rotation",
            "candidate_decoded_hamming",
            "cx_x100",
            "cy_x100",
            "area_x2_abs",
            "bbox_x0",
            "bbox_y0",
            "bbox_x1",
            "bbox_y1",
            "bbox_w",
            "bbox_h",
            "bbox_area",
            "fill_x1000",
            "aspect_x100",
            "side_min_x100",
            "side_max_x100",
            "side_ratio_x100",
            "diag_ratio_x100",
            "edge_min_x100",
            "edge_max_x100",
            "touches_frame",
        ])?;
        Some(writer)
    } else {
        None
    };
    let mut roi_features = if args.candidate_features {
        let mut writer = csv::Writer::from_path(args.output_dir.join("roi_features.csv"))?;
        writer.write_record([
            "label",
            "roi_index",
            "covers_detection",
            "covered_detection_count",
            "x0",
            "y0",
            "x1",
            "y1",
            "w",
            "h",
            "area",
            "frame_coverage_x10000",
            "aspect_x100",
            "touches_frame",
        ])?;
        Some(writer)
    } else {
        None
    };
    let mut decode_debug_quads = if args.decode_debug_quads_csv {
        let mut writer = csv::Writer::from_path(args.output_dir.join("decode_debug_quads.csv"))?;
        writer.write_record([
            "label",
            "pass",
            "quad_index",
            "detection_id",
            "detection_rotation",
            "detection_hamming",
            "x0",
            "y0",
            "x1",
            "y1",
            "x2",
            "y2",
            "x3",
            "y3",
            "cx_x100",
            "cy_x100",
            "area_x2_abs",
            "bbox_x0",
            "bbox_y0",
            "bbox_x1",
            "bbox_y1",
            "bbox_w",
            "bbox_h",
            "fill_x1000",
            "side_min_x100",
            "side_max_x100",
            "side_ratio_x100",
            "touches_frame",
        ])?;
        Some(writer)
    } else {
        None
    };
    let mut cell_features = if args.cell_features {
        let mut writer = csv::Writer::from_path(args.output_dir.join("cell_features_8x8.csv"))?;
        writer.write_record([
            "label",
            "cell_index",
            "cx",
            "cy",
            "x0",
            "y0",
            "x1",
            "y1",
            "range",
            "max",
            "dark_mean5",
            "bright_mean5",
            "dark_mean8",
            "bright_mean8",
            "transition_max",
            "neighbor_range10",
            "neighbor_range14",
            "neighbor_range16",
            "neighbor_range20",
            "current_run_touched",
            "current_run_count",
            "current_run_pixels",
            "overlaps_detection_bbox",
            "center_in_detection_bbox",
            "contains_detection_corner",
            "bbox_cell_for_detection_count",
            "corner_count",
        ])?;
        Some(writer)
    } else {
        None
    };
    let mut component_features = if args.component_features {
        let mut writer = csv::Writer::from_path(args.output_dir.join("component_features.csv"))?;
        writer.write_record([
            "label",
            "root",
            "touched_root",
            "overlaps_detection_bbox",
            "covered_detection_count",
            "contains_detection_corner",
            "corner_count",
            "x0",
            "y0",
            "x1",
            "y1",
            "w",
            "h",
            "bbox_area",
            "pixels",
            "fill_x1000",
            "aspect_x100",
            "touches_frame",
            "run_count",
            "run_pixels",
            "grid8_x0",
            "grid8_y0",
            "grid8_x1",
            "grid8_y1",
            "grid8_w",
            "grid8_h",
            "grid8_cells",
            "grid8_fill_x1000",
            "grid8_run_density_x1000",
            "run_pixels_per_run_x100",
        ])?;
        Some(writer)
    } else {
        None
    };

    let single_input = inputs.len() == 1;
    let mut records = Vec::with_capacity(inputs.len());
    let mut external_prep_records = Vec::new();
    let mut sheet_images = Vec::new();
    let mut stage_sheet_rows = Vec::new();
    let mut decode_stage_sheet_rows = Vec::new();
    let mut detectors = HashMap::<(u32, u32), aruco::LiveFastedgeDetector>::new();
    let family_discriminator = args
        .family_grid_report
        .then(|| {
            let alternatives = all_dictionaries()
                .into_iter()
                .filter(|kind| *kind != args.dictionary)
                .map(aruco::dictionary)
                .collect::<Vec<_>>();
            aruco::FamilyGridDiscriminator::new(aruco::dictionary(args.dictionary), &alternatives)
                .map_err(|error| format!("family discriminator: {error:?}"))
        })
        .transpose()?;
    for item in inputs {
        let mut loaded = load_input_frame(&item.path, item.raw_luma)?;
        let detector = match detectors.entry((loaded.width, loaded.height)) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => {
                entry.insert(aruco::LiveFastedgeDetector::new_current_reviewed(
                    loaded.width as usize,
                    loaded.height as usize,
                    args.dictionary,
                )?)
            }
        };

        let external_mask = if let Some(mask_dir) = args.mask_dir.as_deref() {
            let mask_load_start = Instant::now();
            let mask = load_external_mask_for_label(
                mask_dir,
                &item.label,
                loaded.width as usize,
                loaded.height as usize,
            )?;
            let mask_load = mask_load_start.elapsed();
            let external_cc_start = Instant::now();
            let (external_cc, external_profile) = external_cc_runs_from_mask(
                &mask.bytes,
                loaded.width as usize,
                loaded.height as usize,
            )?;
            let external_cc_prep = external_cc_start.elapsed();
            if external_cc_prep_profile_enabled() {
                eprintln!(
                    "external_cc_prep_us,{},{:.3},runs={},labels={},mask_pixels={}",
                    item.label,
                    external_cc_prep.as_secs_f64() * 1_000_000.0,
                    external_cc.runs.len(),
                    external_cc.parent.len(),
                    external_cc.mask_pixels
                );
            }
            external_prep_records.push(ExternalPrepRecord {
                label: item.label.clone(),
                mask_path: mask.path.clone(),
                mask_load,
                cc_total: external_cc_prep,
                cc_emit_runs: external_profile.emit_runs,
                cc_label_runs: external_profile.label_runs,
                total: mask_load + external_cc_prep,
                runs: external_cc.runs.len(),
                labels: external_cc.parent.len(),
                mask_pixels: external_cc.mask_pixels,
            });
            Some(PreparedExternalMask { external_cc, mask })
        } else {
            None
        };

        let _corner_trace_label = EnvVarGuard::set(&item.label);
        let detector_luma = std::sync::Arc::clone(&loaded.raw_luma);
        if let Some(pmu) = loaded_call_pmu.as_mut() {
            pmu.start()
                .map_err(|error| format!("loaded-call PMU start: {error}"))?;
        }
        let detect_start = Instant::now();
        let output = if let Some(mask) = external_mask.as_ref() {
            detector.detect_luma_arc_with_external_cc_runs(detector_luma, &mask.external_cc)?
        } else {
            detector.detect_luma_arc(detector_luma)?
        };
        let detect_elapsed = detect_start.elapsed();
        if let Some(pmu) = loaded_call_pmu.as_mut() {
            pmu.finish(&item.label)
                .map_err(|error| format!("loaded-call PMU finish: {error}"))?;
        }

        if let (Some(discriminator), Some(writer)) =
            (family_discriminator.as_ref(), family_grid.as_mut())
        {
            for (detection_index, detection) in output.detections.items.iter().enumerate() {
                let result = discriminator
                    .discriminate(aruco::FamilyGridDiscriminatorArgs {
                        data: loaded.raw_luma.as_ref(),
                        width: loaded.width as usize,
                        height: loaded.height as usize,
                        quad: detection.quad,
                        configured_id: detection.id,
                        configured_rotation: detection.rotation,
                    })
                    .map_err(|error| format!("family discriminator: {error:?}"))?;
                let witness = discriminator
                    .larger_lattice_witness(aruco::FamilyGridDiscriminatorArgs {
                        data: loaded.raw_luma.as_ref(),
                        width: loaded.width as usize,
                        height: loaded.height as usize,
                        quad: detection.quad,
                        configured_id: detection.id,
                        configured_rotation: detection.rotation,
                    })
                    .map_err(|error| format!("family discriminator: {error:?}"))?;
                write_family_grid_row(writer, &item.label, detection_index, result, witness)?;
            }
        }

        if args.sparse_gate_report || args.sparse_gate_images {
            let records = profile_sparse_gates(
                &item.label,
                loaded.raw_luma.as_ref(),
                loaded.width as usize,
                loaded.height as usize,
                output.detections,
                args.sparse_gate_images.then_some(sparse_gate_dir.as_path()),
            )?;
            sparse_gate_records.extend(records);
            chunk_component_records.extend(profile_current_run_chunk_components(
                &item.label,
                loaded.width as usize,
                loaded.height as usize,
                output.detections,
                output.cc_runs,
            ));
        }

        let per_frame_csv = detections_dir.join(format!("{}.csv", item.label));
        write_detections_csv(&per_frame_csv, output.detections)?;
        write_combined_detections(&mut combined, &item.label, output.detections)?;
        if let Some(writer) = candidate_features.as_mut() {
            let luma_frame =
                luma_bytes_to_r8_frame(loaded.raw_luma.as_ref(), loaded.width, loaded.height, 0)?;
            write_candidate_features(
                writer,
                &item.label,
                &luma_frame,
                args.dictionary,
                output.quads,
                output.quad_sources,
                output.detections,
                loaded.width as i32,
                loaded.height as i32,
            )?;
        }
        if let Some(writer) = roi_features.as_mut() {
            write_roi_features(
                writer,
                &item.label,
                output.rois,
                output.detections,
                loaded.width as i32,
                loaded.height as i32,
            )?;
        }
        if let Some(writer) = cell_features.as_mut() {
            write_cell_features_8x8(
                writer,
                &item.label,
                loaded.raw_luma.as_ref(),
                loaded.width as usize,
                loaded.height as usize,
                output.detections,
                output.cc_runs,
            )?;
        }
        if let Some(writer) = component_features.as_mut() {
            write_component_features(
                writer,
                &item.label,
                &output.components,
                output.cc_runs,
                output.detections,
                loaded.width as i32,
                loaded.height as i32,
            )?;
        }
        if let Some(writer) = decode_debug_quads.as_mut() {
            write_decode_debug_quads(
                writer,
                &item.label,
                output.quads,
                &output.decode_debug_quads,
                output.detections,
                loaded.width as i32,
                loaded.height as i32,
            )?;
        }
        if args.write_mask_images {
            write_cc_run_mask_image(
                &masks_dir.join(format!("{}.png", item.label)),
                output.cc_runs,
                loaded.width as usize,
                loaded.height as usize,
            )?;
        }
        if let Some(mask) = external_mask.as_ref() {
            write_mask_injection_stage_sheet(
                MaskInjectionStageSheetArgs {
                    input_luma: loaded.raw_luma.as_ref(),
                    external_mask: &mask.mask.bytes,
                    cc_runs: output.cc_runs,
                    component_parent: output.components.parent,
                    rois: output.rois,
                    quads: output.quads,
                    detections: output.detections,
                    width: loaded.width as usize,
                    height: loaded.height as usize,
                    label: &item.label,
                    mask_path: &mask.mask.path,
                },
                &stage_sheets_dir.join(format!("{}.png", item.label)),
            )?;
        }
        if args.stage_sheets {
            let stage_row = build_detector_stage_sheet_row(DetectorStageSheetArgs {
                input_luma: loaded.raw_luma.as_ref(),
                cc_runs: output.cc_runs,
                component_parent: output.components.parent,
                rois: output.rois,
                quads: output.quads,
                detections: output.detections,
                width: loaded.width as usize,
                height: loaded.height as usize,
                label: &item.label,
            })?;
            stage_row.save(stage_sheets_dir.join(format!("{}.png", item.label)))?;
            let preview_height = ((stage_row.height() as f32) * (2400.0 / stage_row.width() as f32))
                .round()
                .max(1.0) as u32;
            stage_sheet_rows.push(imageops::resize(
                &stage_row,
                2400,
                preview_height,
                imageops::FilterType::Lanczos3,
            ));
        }
        if args.decode_stage_sheets {
            let decode_row = build_decode_stage_sheet_row(DecodeStageSheetArgs {
                input_luma: loaded.raw_luma.as_ref(),
                quads: output.quads,
                decode_debug_quads: &output.decode_debug_quads,
                detections: output.detections,
                width: loaded.width as usize,
                height: loaded.height as usize,
                label: &item.label,
            })?;
            decode_row.save(decode_stage_sheets_dir.join(format!("{}.png", item.label)))?;
            let preview_height = ((decode_row.height() as f32)
                * (3600.0 / decode_row.width() as f32))
                .round()
                .max(1.0) as u32;
            decode_stage_sheet_rows.push(imageops::resize(
                &decode_row,
                3600,
                preview_height,
                imageops::FilterType::Lanczos3,
            ));
        }

        draw_detections(&mut loaded.overlay, output.detections)?;
        let overlay_image = frame_to_rgb_image(&loaded.overlay)?;
        if args.write_overlays {
            overlay_image.save(overlays_dir.join(format!("{}.png", item.label)))?;
        }
        if args.sheet {
            sheet_images.push(add_label_bar(
                overlay_image,
                &format!("{} det={}", item.label, output.detections.items.len()),
            ));
        }
        if single_input && !args.write_overlays {
            write_ppm(WriteDebugImage {
                frame: &loaded.overlay,
                path: &args.output_dir.join("overlay.ppm"),
            })?;
        }

        records.push(RunRecord {
            label: item.label,
            input: item.path,
            width: loaded.width,
            height: loaded.height,
            detections: output.detections.items.len(),
            detect: detect_elapsed,
            internal_total: output.timing.total,
            source_setup: output.timing.source_setup,
            mask_prep: output.timing.mask_prep,
            mask_cell_stats: output.timing.mask_cell_stats,
            mask_grid_build: output.timing.mask_grid_build,
            mask_regular_grid: output.timing.mask_regular_grid,
            mask_shifted_grid: output.timing.mask_shifted_grid,
            mask_emit: output.timing.mask_emit,
            ccl_roi_select: output.timing.ccl_roi_select,
            prepare_trace_rois: output.timing.prepare_trace_rois,
            emit_trace_cc_runs: output.timing.emit_trace_cc_runs,
            materialize_compact_runs: output.timing.materialize_compact_runs,
            roi_quads: output.timing.roi_quads,
            trace_compact_quads: output.timing.trace_compact_quads,
            append_hull_dp_quads: output.timing.append_hull_dp_quads,
            append_boundary_extrema_quads: output.timing.append_boundary_extrema_quads,
            trace_publish: output.timing.trace_publish,
            trace_publish_select: output.timing.trace_publish_select,
            trace_publish_row_emit: output.timing.trace_publish_row_emit,
            trace_publish_row_label: output.timing.trace_publish_row_label,
            trace_publish_top: output.timing.trace_publish_top,
            trace_publish_bottom: output.timing.trace_publish_bottom,
            trace_publish_top_select: output.timing.trace_publish_top_select,
            trace_publish_bottom_select: output.timing.trace_publish_bottom_select,
            trace_publish_top_row_emit: output.timing.trace_publish_top_row_emit,
            trace_publish_bottom_row_emit: output.timing.trace_publish_bottom_row_emit,
            trace_publish_top_row_label: output.timing.trace_publish_top_row_label,
            trace_publish_bottom_row_label: output.timing.trace_publish_bottom_row_label,
            trace_slab_clear: output.timing.trace_slab_clear,
            trace_slab_cell_fill: output.timing.trace_slab_cell_fill,
            trace_slab_bit_read: output.timing.trace_slab_bit_read,
            trace_slab_run_push: output.timing.trace_slab_run_push,
            trace_slab_profile: output.timing.trace_slab_profile,
            trace_slab_cell_fill_unaccounted: output.timing.trace_slab_cell_fill_unaccounted,
            trace_slab_scan: output.timing.trace_slab_scan,
            trace_top_slab_clear: output.timing.trace_top_slab_clear,
            trace_bottom_slab_clear: output.timing.trace_bottom_slab_clear,
            trace_top_slab_cell_fill: output.timing.trace_top_slab_cell_fill,
            trace_bottom_slab_cell_fill: output.timing.trace_bottom_slab_cell_fill,
            trace_top_slab_bit_read: output.timing.trace_top_slab_bit_read,
            trace_bottom_slab_bit_read: output.timing.trace_bottom_slab_bit_read,
            trace_top_slab_run_push: output.timing.trace_top_slab_run_push,
            trace_bottom_slab_run_push: output.timing.trace_bottom_slab_run_push,
            trace_top_slab_profile: output.timing.trace_top_slab_profile,
            trace_bottom_slab_profile: output.timing.trace_bottom_slab_profile,
            trace_top_slab_cell_fill_unaccounted: output
                .timing
                .trace_top_slab_cell_fill_unaccounted,
            trace_bottom_slab_cell_fill_unaccounted: output
                .timing
                .trace_bottom_slab_cell_fill_unaccounted,
            trace_top_slab_scan: output.timing.trace_top_slab_scan,
            trace_bottom_slab_scan: output.timing.trace_bottom_slab_scan,
            trace_join: output.timing.trace_join,
            trace_workspace_prepare: output.timing.trace_workspace_prepare,
            trace_relabel: output.timing.trace_relabel,
            trace_root_chain: output.timing.trace_root_chain,
            trace_post_compact: output.timing.trace_post_compact,
            trace_ready_finalize: output.timing.trace_ready_finalize,
            trace_prebuild: output.timing.trace_prebuild,
            selective_trace_predecode: output.timing.selective_trace_predecode,
            prepare_variant_source: output.timing.prepare_variant_source,
            predecode_edge_refine: output.timing.predecode_edge_refine,
            decode_post: output.timing.decode_post,
            quad_dedup: output.timing.quad_dedup,
            build_primary_variants: output.timing.build_primary_variants,
            decode_base: output.timing.decode_base,
            decode_base_primary: output.timing.decode_base_primary,
            decode_base_extra_select: output.timing.decode_base_extra_select,
            decode_base_extra: output.timing.decode_base_extra,
            decode_base_extra_publish: output.timing.decode_base_extra_publish,
            filter_primary_variants: output.timing.filter_primary_variants,
            pregate_primary_variants: output.timing.pregate_primary_variants,
            decode_primary_variants: output.timing.decode_primary_variants,
            decode_primary_core: output.timing.decode_primary_core,
            failed_local_filter_build: output.timing.failed_local_filter_build,
            failed_local_initial_filter: output.timing.failed_local_initial_filter,
            failed_local_edge_refine_build: output.timing.failed_local_edge_refine_build,
            failed_local_split_build: output.timing.failed_local_split_build,
            failed_local_transform_build: output.timing.failed_local_transform_build,
            failed_local_refilter: output.timing.failed_local_refilter,
            failed_local_decode: output.timing.failed_local_decode,
            failed_extra_perspective_build: output.timing.failed_extra_perspective_build,
            failed_extra_perspective_decode: output.timing.failed_extra_perspective_decode,
            failed_fine_filter_build: output.timing.failed_fine_filter_build,
            failed_fine_decode: output.timing.failed_fine_decode,
            lattice_rescue_decode: output.timing.lattice_rescue_decode,
            prepare_supplemental_source: output.timing.prepare_supplemental_source,
            pregate_supplemental_source: output.timing.pregate_supplemental_source,
            build_supplemental_variants: output.timing.build_supplemental_variants,
            pregate_supplemental_variants: output.timing.pregate_supplemental_variants,
            decode_supplemental_variants: output.timing.decode_supplemental_variants,
            final_postprocess: output.timing.final_postprocess,
            final_outer_border_gate: output.timing.final_outer_border_gate,
            final_fast_fp_gate: output.timing.final_fast_fp_gate,
            final_same_id_geom_alt: output.timing.final_same_id_geom_alt,
            final_same_id_evidence_alt: output.timing.final_same_id_evidence_alt,
            final_cross_id_evidence: output.timing.final_cross_id_evidence,
            final_corrected_edge_filter: output.timing.final_corrected_edge_filter,
            final_detection_dedup: output.timing.final_detection_dedup,
            final_corner_postprocess: output.timing.final_corner_postprocess,
            final_geom_cleanup: output.timing.final_geom_cleanup,
            final_source_quad_snap: output.timing.final_source_quad_snap,
            final_input_detection_count: output.timing.final_input_detection_count,
            final_after_outer_border_gate_count: output.timing.final_after_outer_border_gate_count,
            final_after_fast_fp_gate_count: output.timing.final_after_fast_fp_gate_count,
            final_after_same_id_geom_alt_count: output.timing.final_after_same_id_geom_alt_count,
            final_after_same_id_evidence_alt_count: output
                .timing
                .final_after_same_id_evidence_alt_count,
            final_after_cross_id_evidence_count: output.timing.final_after_cross_id_evidence_count,
            final_after_corrected_edge_filter_count: output
                .timing
                .final_after_corrected_edge_filter_count,
            final_after_detection_dedup_count: output.timing.final_after_detection_dedup_count,
            final_after_source_quad_snap_count: output.timing.final_after_source_quad_snap_count,
            final_after_corner_postprocess_count: output
                .timing
                .final_after_corner_postprocess_count,
            final_after_geom_cleanup_count: output.timing.final_after_geom_cleanup_count,
            decode_base_stats: output.timing.decode_base_stats,
            decode_primary_core_stats: output.timing.decode_primary_core_stats,
            failed_local_decode_stats: output.timing.failed_local_decode_stats,
            failed_extra_perspective_decode_stats: output
                .timing
                .failed_extra_perspective_decode_stats,
            failed_fine_decode_stats: output.timing.failed_fine_decode_stats,
            supplemental_decode_stats: output.timing.supplemental_decode_stats,
            lattice_rescue_decode_stats: output.timing.lattice_rescue_decode_stats,
            trace_roi_count: output.timing.trace_roi_count,
            roi_quad_count_before_dedup: output.timing.roi_quad_count_before_dedup,
            roi_quad_count_after_dedup: output.timing.roi_quad_count_after_dedup,
            frame_pixels: output.timing.frame_pixels,
            mask_pixels: output.timing.mask_pixels,
            direct_active_cells: output.timing.direct_active_cells,
            direct_full_active_cells: output.timing.direct_full_active_cells,
            direct_partial_active_cells: output.timing.direct_partial_active_cells,
            direct_active_indices: output.timing.direct_active_indices,
            cc_run_count: output.timing.cc_run_count,
            trace_run_count: output.timing.trace_run_count,
            trace_binary_run_count: output.timing.trace_binary_run_count,
            trace_fused_run_count: output.timing.trace_fused_run_count,
            cc_label_count: output.timing.cc_label_count,
            trace_candidate_root_count: output.timing.trace_candidate_root_count,
            trace_touched_root_count: output.timing.trace_touched_root_count,
            trace_pre_filter_run_count: output.timing.trace_pre_filter_run_count,
            trace_post_filter_run_count: output.timing.trace_post_filter_run_count,
            trace_support_filter_dropped_runs: output.timing.trace_support_filter_dropped_runs,
            trace_support_filter_dropped_pixels: output.timing.trace_support_filter_dropped_pixels,
            trace_same_candidate_rows: output.timing.trace_same_candidate_rows,
            trace_same_hit_rows: output.timing.trace_same_hit_rows,
            trace_same_hit_runs: output.timing.trace_same_hit_runs,
            trace_label_new_count: output.timing.trace_label_new_count,
            trace_label_union_count: output.timing.trace_label_union_count,
            trace_label_find_count: output.timing.trace_label_find_count,
            trace_label_root_canonical_hit_count: output
                .timing
                .trace_label_root_canonical_hit_count,
            trace_label_root_full_walk_count: output.timing.trace_label_root_full_walk_count,
            trace_label_previous_scan_count: output.timing.trace_label_previous_scan_count,
            trace_label_overlap_count: output.timing.trace_label_overlap_count,
            trace_label_bound_update_count: output.timing.trace_label_bound_update_count,
            trace_empty_active_band_skip_count: output.timing.trace_empty_active_band_skip_count,
            trace_empty_active_row_skip_count: output.timing.trace_empty_active_row_skip_count,
            trace_label_event_run_count: output.timing.trace_label_event_run_count,
            trace_label_event_union_count: output.timing.trace_label_event_union_count,
            trace_emit_profile: output.timing.trace_emit_profile,
            trace_roi_scope_requested: output.timing.trace_roi_scope_requested,
            trace_roi_scope_used: output.timing.trace_roi_scope_used,
            trace_roi_scope_full_frame: output.timing.trace_roi_scope_full_frame,
            trace_roi_scope_selected_area_x1000: output.timing.trace_roi_scope_selected_area_x1000,
            trace_roi_scope_union_area_x1000: output.timing.trace_roi_scope_union_area_x1000,
            trace_roi_scope_summed_area_x1000: output.timing.trace_roi_scope_summed_area_x1000,
            trace_candidate_geom_broad_runs_avoided: output
                .timing
                .trace_candidate_geom_broad_runs_avoided,
            trace_candidate_geom_bounds_runs_scanned: output
                .timing
                .trace_candidate_geom_bounds_runs_scanned,
            trace_candidate_geom_touched_roots: output.timing.trace_candidate_geom_touched_roots,
            trace_candidate_geom_considered_roots: output
                .timing
                .trace_candidate_geom_considered_roots,
            trace_candidate_geom_candidate_roots: output
                .timing
                .trace_candidate_geom_candidate_roots,
            trace_candidate_geom_input_root_runs: output
                .timing
                .trace_candidate_geom_input_root_runs,
            trace_candidate_geom_reused_root_runs: output
                .timing
                .trace_candidate_geom_reused_root_runs,
            trace_candidate_geom_skipped_root_runs: output
                .timing
                .trace_candidate_geom_skipped_root_runs,
            trace_candidate_geom_fallback_prebuild_skipped: output
                .timing
                .trace_candidate_geom_fallback_prebuild_skipped,
            trace_candidate_geom_ready: output.timing.trace_candidate_geom_ready,
            compact_run_count: output.timing.compact_run_count,
            trace_roi_area_sum: output.timing.trace_roi_area_sum,
            trace_roi_area_union: frame_roi_union_area(output.rois, loaded.width, loaded.height),
            trace_roi_area_max: output.timing.trace_roi_area_max,
            variant_source_quad_count: output.timing.variant_source_quad_count,
            primary_variant_quad_count: output.timing.primary_variant_quad_count,
            filtered_primary_variant_quad_count: output.timing.filtered_primary_variant_quad_count,
            pregated_primary_variant_quad_count: output.timing.pregated_primary_variant_quad_count,
            base_extra_decode_quad_count: output.timing.base_extra_decode_quad_count,
            failed_local_source_quad_count: output.timing.failed_local_source_quad_count,
            failed_local_variant_quad_count: output.timing.failed_local_variant_quad_count,
            failed_local_split_generated_count: output.timing.failed_local_split_generated_count,
            failed_local_split_pregate_attempt_count: output
                .timing
                .failed_local_split_pregate_attempt_count,
            failed_local_split_pregate_reject_count: output
                .timing
                .failed_local_split_pregate_reject_count,
            failed_local_split_accept_count: output.timing.failed_local_split_accept_count,
            failed_local_split_kind_attempt_counts: output
                .timing
                .failed_local_split_kind_attempt_counts,
            failed_local_split_kind_accept_counts: output
                .timing
                .failed_local_split_kind_accept_counts,
            failed_extra_perspective_quad_count: output.timing.failed_extra_perspective_quad_count,
            failed_fine_source_quad_count: output.timing.failed_fine_source_quad_count,
            failed_fine_variant_quad_count: output.timing.failed_fine_variant_quad_count,
            primary_core_added_detection_count: output.timing.primary_core_added_detection_count,
            failed_local_added_detection_count: output.timing.failed_local_added_detection_count,
            failed_extra_perspective_added_detection_count: output
                .timing
                .failed_extra_perspective_added_detection_count,
            failed_fine_added_detection_count: output.timing.failed_fine_added_detection_count,
            supplemental_source_quad_count: output.timing.supplemental_source_quad_count,
            pregated_supplemental_source_quad_count: output
                .timing
                .pregated_supplemental_source_quad_count,
            supplemental_variant_quad_count: output.timing.supplemental_variant_quad_count,
            pregated_supplemental_variant_quad_count: output
                .timing
                .pregated_supplemental_variant_quad_count,
            supplemental_decode_quad_count: output.timing.supplemental_decode_quad_count,
        });
    }
    combined.flush()?;
    if let Some(mut writer) = family_grid {
        writer.flush()?;
    }
    if let Some(mut writer) = candidate_features {
        writer.flush()?;
    }
    if let Some(mut writer) = roi_features {
        writer.flush()?;
    }
    if let Some(mut writer) = cell_features {
        writer.flush()?;
    }
    if let Some(mut writer) = component_features {
        writer.flush()?;
    }
    if let Some(mut writer) = decode_debug_quads {
        writer.flush()?;
    }
    if let Some(pmu) = loaded_call_pmu.as_mut() {
        pmu.flush()
            .map_err(|error| format!("loaded-call PMU flush: {error}"))?;
    }

    write_summary_csv(&args.output_dir.join("summary.csv"), &records)?;
    write_timing_stats_csv(&args.output_dir.join("timing_stats.csv"), &records)?;
    write_pipeline_frame_stats_csv(&args.output_dir.join("pipeline_frame_stats.csv"), &records)?;
    write_decode_pass_stats_csv(&args.output_dir.join("decode_pass_stats.csv"), &records)?;
    write_work_stats_csv(&args.output_dir.join("work_stats.csv"), &records)?;
    if !external_prep_records.is_empty() {
        write_external_cc_prep_csv(
            &args.output_dir.join("external_cc_prep.csv"),
            &external_prep_records,
        )?;
        write_external_cc_prep_stats_csv(
            &args.output_dir.join("external_cc_prep_stats.csv"),
            &external_prep_records,
        )?;
    }
    if args.sparse_gate_report || args.sparse_gate_images {
        write_sparse_gate_stats_csv(
            &args.output_dir.join("sparse_gate_stats.csv"),
            &sparse_gate_records,
        )?;
        write_sparse_gate_summary_csv(
            &args.output_dir.join("sparse_gate_summary.csv"),
            &sparse_gate_records,
        )?;
        write_chunk_component_stats_csv(
            &args.output_dir.join("chunk_component_stats.csv"),
            &chunk_component_records,
        )?;
        write_chunk_component_summary_csv(
            &args.output_dir.join("chunk_component_summary.csv"),
            &chunk_component_records,
        )?;
    }
    if args.sheet {
        write_contact_sheet(
            &sheet_images,
            4,
            640,
            &args.output_dir.join("detections_sheet.png"),
        )?;
    }
    if args.stage_sheets {
        write_contact_sheet(
            &stage_sheet_rows,
            1,
            2400,
            &args.output_dir.join("stage_sheets_all.png"),
        )?;
    }
    if args.decode_stage_sheets {
        write_contact_sheet(
            &decode_stage_sheet_rows,
            1,
            3600,
            &args.output_dir.join("decode_stage_sheets_all.png"),
        )?;
    }

    print_run_report(&records, &args.output_dir);
    Ok(())
}

#[derive(Clone, Debug)]
struct Args {
    input: Option<PathBuf>,
    input_dir: Option<PathBuf>,
    input_list: Option<PathBuf>,
    manifest: Option<PathBuf>,
    mask_dir: Option<PathBuf>,
    output_dir: PathBuf,
    dictionary: aruco::ArucoDictionaryKind,
    raw_luma: Option<(u32, u32)>,
    sheet: bool,
    stage_sheets: bool,
    decode_stage_sheets: bool,
    decode_debug_quads_csv: bool,
    write_overlays: bool,
    write_mask_images: bool,
    sparse_gate_report: bool,
    sparse_gate_images: bool,
    candidate_features: bool,
    cell_features: bool,
    component_features: bool,
    family_grid_report: bool,
}

impl Args {
    fn parse() -> Result<Self, Box<dyn Error>> {
        let mut args = Self {
            input: None,
            input_dir: None,
            input_list: None,
            manifest: None,
            mask_dir: None,
            output_dir: PathBuf::from("detector-output"),
            dictionary: aruco::ArucoDictionaryKind::AprilTag16h5,
            raw_luma: None,
            sheet: false,
            stage_sheets: false,
            decode_stage_sheets: false,
            decode_debug_quads_csv: false,
            write_overlays: false,
            write_mask_images: false,
            sparse_gate_report: false,
            sparse_gate_images: false,
            candidate_features: false,
            cell_features: false,
            component_features: false,
            family_grid_report: false,
        };

        let mut iter = env::args().skip(1);
        while let Some(arg) = iter.next() {
            match arg.as_str() {
                "--input" => {
                    args.input = Some(PathBuf::from(required_value(&mut iter, "--input")?))
                }
                "--input-dir" => {
                    args.input_dir = Some(PathBuf::from(required_value(&mut iter, "--input-dir")?))
                }
                "--input-list" => {
                    args.input_list =
                        Some(PathBuf::from(required_value(&mut iter, "--input-list")?))
                }
                "--manifest" => {
                    args.manifest = Some(PathBuf::from(required_value(&mut iter, "--manifest")?))
                }
                "--mask-dir" => {
                    args.mask_dir = Some(PathBuf::from(required_value(&mut iter, "--mask-dir")?))
                }
                "--output-dir" => {
                    args.output_dir = PathBuf::from(required_value(&mut iter, "--output-dir")?)
                }
                "--dictionary" => {
                    args.dictionary = parse_dictionary(&required_value(&mut iter, "--dictionary")?)?
                }
                "--raw-luma" => {
                    args.raw_luma =
                        Some(parse_resolution(&required_value(&mut iter, "--raw-luma")?)?)
                }
                "--sheet" => args.sheet = true,
                "--stage-sheets" => args.stage_sheets = true,
                "--decode-stage-sheets" => args.decode_stage_sheets = true,
                "--decode-debug-quads-csv" => args.decode_debug_quads_csv = true,
                "--write-overlays" => args.write_overlays = true,
                "--write-mask-images" => args.write_mask_images = true,
                "--sparse-gate-report" => args.sparse_gate_report = true,
                "--sparse-gate-images" => {
                    args.sparse_gate_report = true;
                    args.sparse_gate_images = true;
                }
                "--candidate-features" => args.candidate_features = true,
                "--cell-features" => args.cell_features = true,
                "--component-features" => args.component_features = true,
                "--family-grid-report" => args.family_grid_report = true,
                "--help" | "-h" => {
                    print_usage();
                    std::process::exit(0);
                }
                _ if args.input.is_none() => args.input = Some(PathBuf::from(arg)),
                _ => return Err(format!("unknown argument: {arg}").into()),
            }
        }
        Ok(args)
    }

    fn inputs(&self) -> Result<Vec<InputItem>, Box<dyn Error>> {
        if let Some(manifest) = &self.manifest {
            return manifest_inputs(
                manifest,
                self.input_dir.as_deref().or_else(|| manifest.parent()),
            );
        }
        if let Some(list) = &self.input_list {
            return list_inputs(list, self.raw_luma);
        }
        if let Some(dir) = &self.input_dir {
            return directory_inputs(dir, self.raw_luma);
        }
        if let Some(input) = &self.input {
            return Ok(vec![InputItem {
                label: file_stem_label(input),
                path: input.clone(),
                raw_luma: self.raw_luma,
            }]);
        }
        Err("missing --input, --input-dir, --input-list, or --manifest".into())
    }
}

#[derive(Clone, Debug)]
struct InputItem {
    label: String,
    path: PathBuf,
    raw_luma: Option<(u32, u32)>,
}

struct LoadedInput {
    raw_luma: std::sync::Arc<[u8]>,
    overlay: FrameLease,
    width: u32,
    height: u32,
}

struct LoadedExternalMask {
    path: PathBuf,
    bytes: Vec<u8>,
}

#[derive(Clone, Debug)]
struct ExternalCcPrepProfile {
    emit_runs: Duration,
    label_runs: Duration,
}

#[derive(Clone, Debug)]
struct ExternalPrepRecord {
    label: String,
    mask_path: PathBuf,
    mask_load: Duration,
    cc_total: Duration,
    cc_emit_runs: Duration,
    cc_label_runs: Duration,
    total: Duration,
    runs: usize,
    labels: usize,
    mask_pixels: usize,
}

struct PreparedExternalMask {
    mask: LoadedExternalMask,
    external_cc: aruco::LiveFastedgeExternalCcRuns,
}

struct EnvVarGuard {
    previous: String,
}

impl EnvVarGuard {
    fn set(value: &str) -> Self {
        Self {
            previous: aruco::set_corner_trace_label(value),
        }
    }
}

impl Drop for EnvVarGuard {
    fn drop(&mut self) {
        aruco::set_corner_trace_label(&self.previous);
    }
}

struct MaskRuns {
    runs: Vec<ComponentRunSpan>,
    row_offsets: Vec<usize>,
    mask_pixels: usize,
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
}

struct MaskInjectionStageSheetArgs<'a> {
    input_luma: &'a [u8],
    external_mask: &'a [u8],
    cc_runs: &'a [ComponentRunRecord],
    component_parent: &'a [usize],
    rois: &'a [eidos::frame::FrameRoi],
    quads: &'a aruco::ArucoQuads,
    detections: &'a aruco::ArucoDetections,
    width: usize,
    height: usize,
    label: &'a str,
    mask_path: &'a Path,
}

struct DetectorStageSheetArgs<'a> {
    input_luma: &'a [u8],
    cc_runs: &'a [ComponentRunRecord],
    component_parent: &'a [usize],
    rois: &'a [eidos::frame::FrameRoi],
    quads: &'a aruco::ArucoQuads,
    detections: &'a aruco::ArucoDetections,
    width: usize,
    height: usize,
    label: &'a str,
}

#[derive(Clone, Copy)]
struct DecodeStageSheetArgs<'a> {
    input_luma: &'a [u8],
    quads: &'a aruco::ArucoQuads,
    decode_debug_quads: &'a aruco::LiveDecodeDebugQuads<'a>,
    detections: &'a aruco::ArucoDetections,
    width: usize,
    height: usize,
    label: &'a str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SparseGateKind {
    BrightMax {
        min_max: u8,
    },
    Range {
        min_range: u8,
    },
    MixedMean {
        min_range: u8,
        delta: u8,
        min_dark: u16,
        min_bright: u16,
    },
    Transition {
        min_delta: u8,
    },
    MixedBridge {
        strong_min_range: u8,
        strong_delta: u8,
        strong_min_dark: u16,
        strong_min_bright: u16,
        weak_min_range: u8,
        bridge_radius: usize,
    },
}

#[derive(Clone, Copy, Debug)]
struct SparseGateProfile {
    name: &'static str,
    cell_width: usize,
    cell_height: usize,
    halo_cells: usize,
    kind: SparseGateKind,
}

#[derive(Clone, Copy, Debug, Default)]
struct SparseBlockStats {
    max: u8,
    range: u8,
    dark_mean5: u16,
    bright_mean5: u16,
    dark_mean8: u16,
    bright_mean8: u16,
    transition_max: u8,
}

#[derive(Clone, Debug)]
struct SparseGateRecord {
    label: String,
    profile: &'static str,
    width: usize,
    height: usize,
    cell_width: usize,
    cell_height: usize,
    halo_cells: usize,
    detections: usize,
    covered_detections: usize,
    corner_covered_detections: usize,
    bbox_cell_coverage_x10000: usize,
    blocks_total: usize,
    active_blocks_raw: usize,
    active_blocks_halo: usize,
    active_blocks_raw_x10000: usize,
    active_blocks_halo_x10000: usize,
    active_area_halo_px: usize,
    active_area_halo_x10000: usize,
    rejected_area_halo_x10000: usize,
    active_row_spans: usize,
    active_span_rows: usize,
    avg_span_cells_x100: usize,
    stats_time: Duration,
    eval_time: Duration,
    total_time: Duration,
}

#[derive(Clone, Debug)]
struct ChunkComponentRecord {
    label: String,
    profile: &'static str,
    width: usize,
    height: usize,
    cell_width: usize,
    cell_height: usize,
    detections: usize,
    detected_components: usize,
    active_cells: usize,
    active_area_x10000: usize,
    components_total: usize,
    components_kept_oracle: usize,
    components_rejected_oracle: usize,
    cells_kept_oracle: usize,
    cells_rejected_oracle: usize,
    kept_area_oracle_x10000: usize,
    rejected_active_area_oracle_x10000: usize,
    corner_covered_detections_oracle: usize,
    bbox_covered_detections_oracle: usize,
    max_component_cells: usize,
    p95_component_cells: usize,
    build_time: Duration,
}

#[derive(Clone, Debug)]
struct RunRecord {
    label: String,
    input: PathBuf,
    width: u32,
    height: u32,
    detections: usize,
    detect: Duration,
    internal_total: Duration,
    source_setup: Duration,
    mask_prep: Duration,
    mask_cell_stats: Duration,
    mask_grid_build: Duration,
    mask_regular_grid: Duration,
    mask_shifted_grid: Duration,
    mask_emit: Duration,
    ccl_roi_select: Duration,
    prepare_trace_rois: Duration,
    emit_trace_cc_runs: Duration,
    materialize_compact_runs: Duration,
    roi_quads: Duration,
    trace_compact_quads: Duration,
    append_hull_dp_quads: Duration,
    append_boundary_extrema_quads: Duration,
    trace_publish: Duration,
    trace_publish_select: Duration,
    trace_publish_row_emit: Duration,
    trace_publish_row_label: Duration,
    trace_publish_top: Duration,
    trace_publish_bottom: Duration,
    trace_publish_top_select: Duration,
    trace_publish_bottom_select: Duration,
    trace_publish_top_row_emit: Duration,
    trace_publish_bottom_row_emit: Duration,
    trace_publish_top_row_label: Duration,
    trace_publish_bottom_row_label: Duration,
    trace_slab_clear: Duration,
    trace_slab_cell_fill: Duration,
    trace_slab_bit_read: Duration,
    trace_slab_run_push: Duration,
    trace_slab_profile: Duration,
    trace_slab_cell_fill_unaccounted: Duration,
    trace_slab_scan: Duration,
    trace_top_slab_clear: Duration,
    trace_bottom_slab_clear: Duration,
    trace_top_slab_cell_fill: Duration,
    trace_bottom_slab_cell_fill: Duration,
    trace_top_slab_bit_read: Duration,
    trace_bottom_slab_bit_read: Duration,
    trace_top_slab_run_push: Duration,
    trace_bottom_slab_run_push: Duration,
    trace_top_slab_profile: Duration,
    trace_bottom_slab_profile: Duration,
    trace_top_slab_cell_fill_unaccounted: Duration,
    trace_bottom_slab_cell_fill_unaccounted: Duration,
    trace_top_slab_scan: Duration,
    trace_bottom_slab_scan: Duration,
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
    decode_base_primary: Duration,
    decode_base_extra_select: Duration,
    decode_base_extra: Duration,
    decode_base_extra_publish: Duration,
    filter_primary_variants: Duration,
    pregate_primary_variants: Duration,
    decode_primary_variants: Duration,
    decode_primary_core: Duration,
    failed_local_filter_build: Duration,
    failed_local_initial_filter: Duration,
    failed_local_edge_refine_build: Duration,
    failed_local_split_build: Duration,
    failed_local_transform_build: Duration,
    failed_local_refilter: Duration,
    failed_local_decode: Duration,
    failed_extra_perspective_build: Duration,
    failed_extra_perspective_decode: Duration,
    failed_fine_filter_build: Duration,
    failed_fine_decode: Duration,
    lattice_rescue_decode: Duration,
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
    final_input_detection_count: usize,
    final_after_outer_border_gate_count: usize,
    final_after_fast_fp_gate_count: usize,
    final_after_same_id_geom_alt_count: usize,
    final_after_same_id_evidence_alt_count: usize,
    final_after_cross_id_evidence_count: usize,
    final_after_corrected_edge_filter_count: usize,
    final_after_detection_dedup_count: usize,
    final_after_source_quad_snap_count: usize,
    final_after_corner_postprocess_count: usize,
    final_after_geom_cleanup_count: usize,
    decode_base_stats: aruco::LiveDecodePassStats,
    decode_primary_core_stats: aruco::LiveDecodePassStats,
    failed_local_decode_stats: aruco::LiveDecodePassStats,
    failed_extra_perspective_decode_stats: aruco::LiveDecodePassStats,
    failed_fine_decode_stats: aruco::LiveDecodePassStats,
    supplemental_decode_stats: aruco::LiveDecodePassStats,
    lattice_rescue_decode_stats: aruco::LiveDecodePassStats,
    trace_roi_count: usize,
    roi_quad_count_before_dedup: usize,
    roi_quad_count_after_dedup: usize,
    frame_pixels: usize,
    mask_pixels: usize,
    direct_active_cells: usize,
    direct_full_active_cells: usize,
    direct_partial_active_cells: usize,
    direct_active_indices: usize,
    cc_run_count: usize,
    trace_run_count: usize,
    trace_binary_run_count: usize,
    trace_fused_run_count: usize,
    cc_label_count: usize,
    trace_candidate_root_count: usize,
    trace_touched_root_count: usize,
    trace_pre_filter_run_count: usize,
    trace_post_filter_run_count: usize,
    trace_support_filter_dropped_runs: usize,
    trace_support_filter_dropped_pixels: usize,
    trace_same_candidate_rows: usize,
    trace_same_hit_rows: usize,
    trace_same_hit_runs: usize,
    trace_label_new_count: usize,
    trace_label_union_count: usize,
    trace_label_find_count: usize,
    trace_label_root_canonical_hit_count: usize,
    trace_label_root_full_walk_count: usize,
    trace_label_previous_scan_count: usize,
    trace_label_overlap_count: usize,
    trace_label_bound_update_count: usize,
    trace_empty_active_band_skip_count: usize,
    trace_empty_active_row_skip_count: usize,
    trace_label_event_run_count: usize,
    trace_label_event_union_count: usize,
    trace_emit_profile: eidos::mask::ThresholdActiveCellBandRunEmitProfile,
    trace_roi_scope_requested: usize,
    trace_roi_scope_used: usize,
    trace_roi_scope_full_frame: usize,
    trace_roi_scope_selected_area_x1000: usize,
    trace_roi_scope_union_area_x1000: usize,
    trace_roi_scope_summed_area_x1000: usize,
    trace_candidate_geom_broad_runs_avoided: usize,
    trace_candidate_geom_bounds_runs_scanned: usize,
    trace_candidate_geom_touched_roots: usize,
    trace_candidate_geom_considered_roots: usize,
    trace_candidate_geom_candidate_roots: usize,
    trace_candidate_geom_input_root_runs: usize,
    trace_candidate_geom_reused_root_runs: usize,
    trace_candidate_geom_skipped_root_runs: usize,
    trace_candidate_geom_fallback_prebuild_skipped: usize,
    trace_candidate_geom_ready: usize,
    compact_run_count: usize,
    trace_roi_area_sum: usize,
    trace_roi_area_union: usize,
    trace_roi_area_max: usize,
    variant_source_quad_count: usize,
    primary_variant_quad_count: usize,
    filtered_primary_variant_quad_count: usize,
    pregated_primary_variant_quad_count: usize,
    base_extra_decode_quad_count: usize,
    failed_local_source_quad_count: usize,
    failed_local_variant_quad_count: usize,
    failed_local_split_generated_count: usize,
    failed_local_split_pregate_attempt_count: usize,
    failed_local_split_pregate_reject_count: usize,
    failed_local_split_accept_count: usize,
    failed_local_split_kind_attempt_counts: [usize; 6],
    failed_local_split_kind_accept_counts: [usize; 6],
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

impl RunRecord {
    fn roi_accounted_children(&self) -> Duration {
        self.trace_compact_quads
            + self.append_hull_dp_quads
            + self.append_boundary_extrema_quads
            + self.selective_trace_predecode
            + self.prepare_variant_source
            + self.predecode_edge_refine
    }

    fn roi_unaccounted(&self) -> Duration {
        self.roi_quads.saturating_sub(self.roi_accounted_children())
    }

    fn mask_prep_unaccounted(&self) -> Duration {
        self.mask_prep.saturating_sub(
            self.mask_cell_stats + self.mask_regular_grid + self.mask_shifted_grid + self.mask_emit,
        )
    }

    fn trace_publish_unaccounted(&self) -> Duration {
        let parallel_children = self.trace_publish_top.max(self.trace_publish_bottom);
        let sequential_children =
            self.trace_publish_select + self.trace_publish_row_emit + self.trace_publish_row_label;
        self.trace_publish
            .saturating_sub(parallel_children.max(sequential_children))
    }

    fn trace_publish_top_unaccounted(&self) -> Duration {
        self.trace_publish_top.saturating_sub(
            self.trace_publish_top_select
                + self.trace_publish_top_row_emit
                + self.trace_publish_top_row_label,
        )
    }

    fn trace_publish_bottom_unaccounted(&self) -> Duration {
        self.trace_publish_bottom.saturating_sub(
            self.trace_publish_bottom_select
                + self.trace_publish_bottom_row_emit
                + self.trace_publish_bottom_row_label,
        )
    }

    fn decode_accounted_children(&self) -> Duration {
        self.quad_dedup
            + self.build_primary_variants
            + self.decode_base
            + self.filter_primary_variants
            + self.pregate_primary_variants
            + self.decode_primary_variants
            + self.prepare_supplemental_source
            + self.pregate_supplemental_source
            + self.build_supplemental_variants
            + self.pregate_supplemental_variants
            + self.decode_supplemental_variants
            + self.final_postprocess
    }

    fn decode_unaccounted(&self) -> Duration {
        self.decode_post
            .saturating_sub(self.decode_accounted_children())
    }

    fn decode_primary_variants_accounted_children(&self) -> Duration {
        self.decode_primary_core
            + self.failed_local_filter_build
            + self.failed_local_decode
            + self.failed_extra_perspective_build
            + self.failed_extra_perspective_decode
            + self.failed_fine_filter_build
            + self.failed_fine_decode
    }

    fn decode_primary_variants_unaccounted(&self) -> Duration {
        self.decode_primary_variants
            .saturating_sub(self.decode_primary_variants_accounted_children())
    }

    fn decode_fallback_total(&self) -> Duration {
        self.failed_local_filter_build
            + self.failed_local_decode
            + self.failed_extra_perspective_build
            + self.failed_extra_perspective_decode
            + self.failed_fine_filter_build
            + self.failed_fine_decode
    }

    fn final_postprocess_accounted_children(&self) -> Duration {
        self.final_outer_border_gate
            + self.final_fast_fp_gate
            + self.final_same_id_geom_alt
            + self.final_same_id_evidence_alt
            + self.final_cross_id_evidence
            + self.final_corrected_edge_filter
            + self.final_detection_dedup
            + self.final_corner_postprocess
            + self.final_geom_cleanup
            + self.final_source_quad_snap
    }

    fn final_postprocess_unaccounted(&self) -> Duration {
        self.final_postprocess
            .saturating_sub(self.final_postprocess_accounted_children())
    }

    fn decode_total_input_count(&self) -> usize {
        self.decode_pass_stats()
            .iter()
            .map(|pass| pass.stats.input_count())
            .sum()
    }

    fn decode_total_estimated_luma_load_count(&self) -> usize {
        self.decode_pass_stats()
            .iter()
            .map(|pass| pass.stats.estimated_mean3x3_luma_load_count())
            .sum()
    }

    fn decode_pass_stats(&self) -> [DecodePassRecord; 7] {
        [
            DecodePassRecord {
                name: "base",
                elapsed: self.decode_base,
                stats: self.decode_base_stats,
                added_detections: self.decode_base_stats.decoded_count(),
            },
            DecodePassRecord {
                name: "lattice_rescue",
                elapsed: self.lattice_rescue_decode,
                stats: self.lattice_rescue_decode_stats,
                added_detections: self.lattice_rescue_decode_stats.decoded_count(),
            },
            DecodePassRecord {
                name: "primary_core",
                elapsed: self.decode_primary_core,
                stats: self.decode_primary_core_stats,
                added_detections: self.primary_core_added_detection_count,
            },
            DecodePassRecord {
                name: "failed_local",
                elapsed: self.failed_local_decode,
                stats: self.failed_local_decode_stats,
                added_detections: self.failed_local_added_detection_count,
            },
            DecodePassRecord {
                name: "failed_extra_perspective",
                elapsed: self.failed_extra_perspective_decode,
                stats: self.failed_extra_perspective_decode_stats,
                added_detections: self.failed_extra_perspective_added_detection_count,
            },
            DecodePassRecord {
                name: "failed_fine",
                elapsed: self.failed_fine_decode,
                stats: self.failed_fine_decode_stats,
                added_detections: self.failed_fine_added_detection_count,
            },
            DecodePassRecord {
                name: "supplemental",
                elapsed: self.decode_supplemental_variants,
                stats: self.supplemental_decode_stats,
                added_detections: self.supplemental_decode_stats.decoded_count(),
            },
        ]
    }

    fn mask_density_x10000(&self) -> usize {
        if self.frame_pixels == 0 {
            return 0;
        }
        self.mask_pixels.saturating_mul(10_000) / self.frame_pixels
    }

    fn trace_roi_area_avg(&self) -> usize {
        if self.trace_roi_count == 0 {
            return 0;
        }
        self.trace_roi_area_sum / self.trace_roi_count
    }

    fn trace_roi_frame_coverage_x10000(&self) -> usize {
        if self.frame_pixels == 0 {
            return 0;
        }
        self.trace_roi_area_sum.saturating_mul(10_000) / self.frame_pixels
    }

    fn trace_roi_area_overlap(&self) -> usize {
        self.trace_roi_area_sum
            .saturating_sub(self.trace_roi_area_union)
    }

    fn trace_roi_union_frame_coverage_x10000(&self) -> usize {
        if self.frame_pixels == 0 {
            return 0;
        }
        self.trace_roi_area_union.saturating_mul(10_000) / self.frame_pixels
    }

    fn trace_roi_overlap_x1000(&self) -> usize {
        if self.trace_roi_area_sum == 0 {
            return 0;
        }
        self.trace_roi_area_overlap().saturating_mul(1000) / self.trace_roi_area_sum
    }

    fn candidate_quads_total(&self) -> usize {
        self.roi_quad_count_after_dedup
            + self.primary_variant_quad_count
            + self.supplemental_decode_quad_count
            + self.base_extra_decode_quad_count
    }

    fn candidate_quads_per_detection_x100(&self) -> usize {
        if self.detections == 0 {
            return self.candidate_quads_total().saturating_mul(100);
        }
        self.candidate_quads_total().saturating_mul(100) / self.detections
    }
}

#[derive(Clone, Copy, Debug)]
struct DecodePassRecord {
    name: &'static str,
    elapsed: Duration,
    stats: aruco::LiveDecodePassStats,
    added_detections: usize,
}

fn sparse_gate_profiles() -> &'static [SparseGateProfile] {
    &[
        SparseGateProfile {
            name: "brightmax180_16x16_h1",
            cell_width: 16,
            cell_height: 16,
            halo_cells: 1,
            kind: SparseGateKind::BrightMax { min_max: 180 },
        },
        SparseGateProfile {
            name: "brightmax220_16x16_h1",
            cell_width: 16,
            cell_height: 16,
            halo_cells: 1,
            kind: SparseGateKind::BrightMax { min_max: 220 },
        },
        SparseGateProfile {
            name: "range10_16x16_h1",
            cell_width: 16,
            cell_height: 16,
            halo_cells: 1,
            kind: SparseGateKind::Range { min_range: 10 },
        },
        SparseGateProfile {
            name: "range14_16x16_h1",
            cell_width: 16,
            cell_height: 16,
            halo_cells: 1,
            kind: SparseGateKind::Range { min_range: 14 },
        },
        SparseGateProfile {
            name: "mixed5_range10_16x16_h1",
            cell_width: 16,
            cell_height: 16,
            halo_cells: 1,
            kind: SparseGateKind::MixedMean {
                min_range: 10,
                delta: 5,
                min_dark: 2,
                min_bright: 2,
            },
        },
        SparseGateProfile {
            name: "mixed8_range14_16x16_h1",
            cell_width: 16,
            cell_height: 16,
            halo_cells: 1,
            kind: SparseGateKind::MixedMean {
                min_range: 14,
                delta: 8,
                min_dark: 2,
                min_bright: 2,
            },
        },
        SparseGateProfile {
            name: "transition12_16x16_h1",
            cell_width: 16,
            cell_height: 16,
            halo_cells: 1,
            kind: SparseGateKind::Transition { min_delta: 12 },
        },
        SparseGateProfile {
            name: "transition18_16x16_h1",
            cell_width: 16,
            cell_height: 16,
            halo_cells: 1,
            kind: SparseGateKind::Transition { min_delta: 18 },
        },
        SparseGateProfile {
            name: "range10_32x8_h1",
            cell_width: 32,
            cell_height: 8,
            halo_cells: 1,
            kind: SparseGateKind::Range { min_range: 10 },
        },
        SparseGateProfile {
            name: "mixed5_range10_32x8_h1",
            cell_width: 32,
            cell_height: 8,
            halo_cells: 1,
            kind: SparseGateKind::MixedMean {
                min_range: 10,
                delta: 5,
                min_dark: 2,
                min_bright: 2,
            },
        },
        SparseGateProfile {
            name: "range10_16x8_h1",
            cell_width: 16,
            cell_height: 8,
            halo_cells: 1,
            kind: SparseGateKind::Range { min_range: 10 },
        },
        SparseGateProfile {
            name: "mixed5_range10_16x8_h1",
            cell_width: 16,
            cell_height: 8,
            halo_cells: 1,
            kind: SparseGateKind::MixedMean {
                min_range: 10,
                delta: 5,
                min_dark: 2,
                min_bright: 2,
            },
        },
        SparseGateProfile {
            name: "range10_8x8_h1",
            cell_width: 8,
            cell_height: 8,
            halo_cells: 1,
            kind: SparseGateKind::Range { min_range: 10 },
        },
        SparseGateProfile {
            name: "mixed5_range10_8x8_h1",
            cell_width: 8,
            cell_height: 8,
            halo_cells: 1,
            kind: SparseGateKind::MixedMean {
                min_range: 10,
                delta: 5,
                min_dark: 2,
                min_bright: 2,
            },
        },
        SparseGateProfile {
            name: "bridge_mixed5r10_weakr8_8x8_h1",
            cell_width: 8,
            cell_height: 8,
            halo_cells: 1,
            kind: SparseGateKind::MixedBridge {
                strong_min_range: 10,
                strong_delta: 5,
                strong_min_dark: 2,
                strong_min_bright: 2,
                weak_min_range: 8,
                bridge_radius: 1,
            },
        },
        SparseGateProfile {
            name: "bridge_mixed5r10_weakr8_8x8_h0",
            cell_width: 8,
            cell_height: 8,
            halo_cells: 0,
            kind: SparseGateKind::MixedBridge {
                strong_min_range: 10,
                strong_delta: 5,
                strong_min_dark: 2,
                strong_min_bright: 2,
                weak_min_range: 8,
                bridge_radius: 1,
            },
        },
        SparseGateProfile {
            name: "bridge_mixed5r10_weakr8_16x8_h1",
            cell_width: 16,
            cell_height: 8,
            halo_cells: 1,
            kind: SparseGateKind::MixedBridge {
                strong_min_range: 10,
                strong_delta: 5,
                strong_min_dark: 2,
                strong_min_bright: 2,
                weak_min_range: 8,
                bridge_radius: 1,
            },
        },
        SparseGateProfile {
            name: "range8_8x8_h1",
            cell_width: 8,
            cell_height: 8,
            halo_cells: 1,
            kind: SparseGateKind::Range { min_range: 8 },
        },
    ]
}

fn profile_sparse_gates(
    label: &str,
    luma: &[u8],
    width: usize,
    height: usize,
    detections: &aruco::ArucoDetections,
    image_dir: Option<&Path>,
) -> Result<Vec<SparseGateRecord>, Box<dyn Error>> {
    let mut records = Vec::new();
    for profile in sparse_gate_profiles() {
        let cells_x = width.div_ceil(profile.cell_width);
        let cells_y = height.div_ceil(profile.cell_height);
        let stats_start = Instant::now();
        let stats = build_sparse_block_stats(luma, width, height, *profile, cells_x, cells_y);
        let stats_time = stats_start.elapsed();

        let eval_start = Instant::now();
        let raw_active = apply_sparse_gate(&stats, cells_x, cells_y, *profile);
        let halo_active = halo_active_cells(&raw_active, cells_x, cells_y, profile.halo_cells);
        let metrics = score_sparse_gate(
            &raw_active,
            &halo_active,
            cells_x,
            cells_y,
            width,
            height,
            *profile,
            detections,
        );
        let eval_time = eval_start.elapsed();
        if let Some(image_dir) = image_dir {
            write_sparse_gate_image(image_dir, label, *profile, &halo_active, cells_x, cells_y)?;
        }
        records.push(SparseGateRecord {
            label: label.to_string(),
            profile: profile.name,
            width,
            height,
            cell_width: profile.cell_width,
            cell_height: profile.cell_height,
            halo_cells: profile.halo_cells,
            detections: detections.items.len(),
            covered_detections: metrics.covered_detections,
            corner_covered_detections: metrics.corner_covered_detections,
            bbox_cell_coverage_x10000: metrics.bbox_cell_coverage_x10000,
            blocks_total: cells_x * cells_y,
            active_blocks_raw: metrics.active_blocks_raw,
            active_blocks_halo: metrics.active_blocks_halo,
            active_blocks_raw_x10000: ratio_x10000(metrics.active_blocks_raw, cells_x * cells_y),
            active_blocks_halo_x10000: ratio_x10000(metrics.active_blocks_halo, cells_x * cells_y),
            active_area_halo_px: metrics.active_area_halo_px,
            active_area_halo_x10000: ratio_x10000(metrics.active_area_halo_px, width * height),
            rejected_area_halo_x10000: 10_000usize
                .saturating_sub(ratio_x10000(metrics.active_area_halo_px, width * height)),
            active_row_spans: metrics.active_row_spans,
            active_span_rows: metrics.active_span_rows,
            avg_span_cells_x100: if metrics.active_row_spans == 0 {
                0
            } else {
                metrics.active_span_cells.saturating_mul(100) / metrics.active_row_spans
            },
            stats_time,
            eval_time,
            total_time: stats_time + eval_time,
        });
    }
    Ok(records)
}

fn current_run_chunk_profiles() -> &'static [(&'static str, usize, usize)] {
    &[
        ("current_runs_8x8", 8, 8),
        ("current_runs_16x8", 16, 8),
        ("current_runs_16x16", 16, 16),
        ("current_runs_32x8", 32, 8),
    ]
}

#[derive(Clone, Copy, Debug, Default)]
struct DetectionBBox {
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
}

#[derive(Clone, Copy, Debug, Default)]
struct ChunkComponent {
    cx0: usize,
    cy0: usize,
    cx1: usize,
    cy1: usize,
    cells: usize,
}

fn profile_current_run_chunk_components(
    label: &str,
    width: usize,
    height: usize,
    detections: &aruco::ArucoDetections,
    runs: &[eidos::mask::ComponentRunRecord],
) -> Vec<ChunkComponentRecord> {
    let mut records = Vec::new();
    for &(profile, cell_width, cell_height) in current_run_chunk_profiles() {
        let start = Instant::now();
        let cells_x = width.div_ceil(cell_width);
        let cells_y = height.div_ceil(cell_height);
        let mut active = vec![false; cells_x.saturating_mul(cells_y)];
        mark_run_chunk_cells(
            runs,
            width,
            height,
            cell_width,
            cell_height,
            cells_x,
            cells_y,
            &mut active,
        );
        let active_cells = active.iter().filter(|&&value| value).count();
        let active_area_px =
            active_cell_area_px(&active, cells_x, width, height, cell_width, cell_height);
        let (components, component_ids) = label_chunk_components(&active, cells_x, cells_y);
        let detection_bboxes = detection_bboxes(detections, width, height);
        let mut kept = vec![false; components.len()];
        for (index, component) in components.iter().copied().enumerate() {
            let (x0, y0, x1, y1) =
                chunk_component_pixel_bbox(component, width, height, cell_width, cell_height);
            if detection_bboxes.iter().any(|bbox| {
                rects_intersect_usize(x0, y0, x1, y1, bbox.x0, bbox.y0, bbox.x1, bbox.y1)
            }) {
                kept[index] = true;
            }
        }
        let components_kept_oracle = kept.iter().filter(|&&value| value).count();
        let components_rejected_oracle = components.len().saturating_sub(components_kept_oracle);
        let cells_kept_oracle = components
            .iter()
            .zip(kept.iter().copied())
            .filter_map(|(component, keep)| keep.then_some(component.cells))
            .sum::<usize>();
        let cells_rejected_oracle = active_cells.saturating_sub(cells_kept_oracle);
        let kept_area_px = kept_component_area_px(
            &component_ids,
            &kept,
            cells_x,
            width,
            height,
            cell_width,
            cell_height,
        );
        let corner_covered_detections_oracle = detections
            .items
            .iter()
            .filter(|detection| {
                detection.quad.corners.iter().all(|corner| {
                    point_in_kept_component(
                        &component_ids,
                        &kept,
                        cells_x,
                        cells_y,
                        cell_width,
                        cell_height,
                        width,
                        height,
                        corner.x,
                        corner.y,
                    )
                })
            })
            .count();
        let bbox_covered_detections_oracle = detection_bboxes
            .iter()
            .filter(|bbox| {
                bbox_intersects_kept_component(
                    &component_ids,
                    &kept,
                    cells_x,
                    cells_y,
                    cell_width,
                    cell_height,
                    **bbox,
                )
            })
            .count();
        let component_sizes = components
            .iter()
            .map(|component| component.cells as u128)
            .collect::<Vec<_>>();
        records.push(ChunkComponentRecord {
            label: label.to_owned(),
            profile,
            width,
            height,
            cell_width,
            cell_height,
            detections: detections.items.len(),
            detected_components: components_kept_oracle,
            active_cells,
            active_area_x10000: ratio_x10000(active_area_px, width.saturating_mul(height)),
            components_total: components.len(),
            components_kept_oracle,
            components_rejected_oracle,
            cells_kept_oracle,
            cells_rejected_oracle,
            kept_area_oracle_x10000: ratio_x10000(kept_area_px, width.saturating_mul(height)),
            rejected_active_area_oracle_x10000: ratio_x10000(
                active_area_px.saturating_sub(kept_area_px),
                width.saturating_mul(height),
            ),
            corner_covered_detections_oracle,
            bbox_covered_detections_oracle,
            max_component_cells: component_sizes.iter().copied().max().unwrap_or(0) as usize,
            p95_component_cells: percentile_u128(component_sizes, 0.95) as usize,
            build_time: start.elapsed(),
        });
    }
    records
}

#[allow(clippy::too_many_arguments)]
fn mark_run_chunk_cells(
    runs: &[eidos::mask::ComponentRunRecord],
    width: usize,
    height: usize,
    cell_width: usize,
    cell_height: usize,
    cells_x: usize,
    cells_y: usize,
    active: &mut [bool],
) {
    if cells_x == 0 || cells_y == 0 {
        return;
    }
    for run in runs.iter().copied() {
        let y = run.y as usize;
        let x0 = (run.x0 as usize).min(width);
        let x1 = (run.x1 as usize).min(width);
        if y >= height || x0 >= x1 {
            continue;
        }
        let cy = (y / cell_height).min(cells_y - 1);
        let cx0 = (x0 / cell_width).min(cells_x - 1);
        let cx1 = ((x1 - 1) / cell_width).min(cells_x - 1);
        let row_base = cy * cells_x;
        for cx in cx0..=cx1 {
            active[row_base + cx] = true;
        }
    }
}

fn label_chunk_components(
    active: &[bool],
    cells_x: usize,
    cells_y: usize,
) -> (Vec<ChunkComponent>, Vec<usize>) {
    let mut component_ids = vec![usize::MAX; active.len()];
    let mut components = Vec::new();
    let mut stack = Vec::<(usize, usize)>::new();
    for cy in 0..cells_y {
        for cx in 0..cells_x {
            let index = cy * cells_x + cx;
            if !active[index] || component_ids[index] != usize::MAX {
                continue;
            }
            let component_id = components.len();
            let mut component = ChunkComponent {
                cx0: cx,
                cy0: cy,
                cx1: cx + 1,
                cy1: cy + 1,
                cells: 0,
            };
            component_ids[index] = component_id;
            stack.clear();
            stack.push((cx, cy));
            while let Some((x, y)) = stack.pop() {
                component.cells += 1;
                component.cx0 = component.cx0.min(x);
                component.cy0 = component.cy0.min(y);
                component.cx1 = component.cx1.max(x + 1);
                component.cy1 = component.cy1.max(y + 1);
                let ny0 = y.saturating_sub(1);
                let ny1 = (y + 2).min(cells_y);
                let nx0 = x.saturating_sub(1);
                let nx1 = (x + 2).min(cells_x);
                for ny in ny0..ny1 {
                    for nx in nx0..nx1 {
                        if nx == x && ny == y {
                            continue;
                        }
                        let next = ny * cells_x + nx;
                        if active[next] && component_ids[next] == usize::MAX {
                            component_ids[next] = component_id;
                            stack.push((nx, ny));
                        }
                    }
                }
            }
            components.push(component);
        }
    }
    (components, component_ids)
}

fn active_cell_area_px(
    active: &[bool],
    cells_x: usize,
    width: usize,
    height: usize,
    cell_width: usize,
    cell_height: usize,
) -> usize {
    active
        .iter()
        .enumerate()
        .filter_map(|(index, &is_active)| {
            if !is_active {
                return None;
            }
            let cx = index % cells_x;
            let cy = index / cells_x;
            let x0 = cx * cell_width;
            let y0 = cy * cell_height;
            let x1 = (x0 + cell_width).min(width);
            let y1 = (y0 + cell_height).min(height);
            Some(x1.saturating_sub(x0) * y1.saturating_sub(y0))
        })
        .sum()
}

fn kept_component_area_px(
    component_ids: &[usize],
    kept: &[bool],
    cells_x: usize,
    width: usize,
    height: usize,
    cell_width: usize,
    cell_height: usize,
) -> usize {
    component_ids
        .iter()
        .enumerate()
        .filter_map(|(index, &component_id)| {
            if component_id == usize::MAX || !kept.get(component_id).copied().unwrap_or(false) {
                return None;
            }
            let cx = index % cells_x;
            let cy = index / cells_x;
            let x0 = cx * cell_width;
            let y0 = cy * cell_height;
            let x1 = (x0 + cell_width).min(width);
            let y1 = (y0 + cell_height).min(height);
            Some(x1.saturating_sub(x0) * y1.saturating_sub(y0))
        })
        .sum()
}

fn detection_bboxes(
    detections: &aruco::ArucoDetections,
    width: usize,
    height: usize,
) -> Vec<DetectionBBox> {
    detections
        .items
        .iter()
        .map(|detection| {
            let mut min_x = i32::MAX;
            let mut min_y = i32::MAX;
            let mut max_x = i32::MIN;
            let mut max_y = i32::MIN;
            for corner in detection.quad.corners {
                min_x = min_x.min(corner.x);
                min_y = min_y.min(corner.y);
                max_x = max_x.max(corner.x);
                max_y = max_y.max(corner.y);
            }
            DetectionBBox {
                x0: (min_x.max(0) as usize).min(width),
                y0: (min_y.max(0) as usize).min(height),
                x1: (max_x.saturating_add(1).max(0) as usize).min(width),
                y1: (max_y.saturating_add(1).max(0) as usize).min(height),
            }
        })
        .collect()
}

fn chunk_component_pixel_bbox(
    component: ChunkComponent,
    width: usize,
    height: usize,
    cell_width: usize,
    cell_height: usize,
) -> (usize, usize, usize, usize) {
    (
        (component.cx0 * cell_width).min(width),
        (component.cy0 * cell_height).min(height),
        (component.cx1 * cell_width).min(width),
        (component.cy1 * cell_height).min(height),
    )
}

#[allow(clippy::too_many_arguments)]
fn point_in_kept_component(
    component_ids: &[usize],
    kept: &[bool],
    cells_x: usize,
    cells_y: usize,
    cell_width: usize,
    cell_height: usize,
    width: usize,
    height: usize,
    x: i32,
    y: i32,
) -> bool {
    if x < 0 || y < 0 || cells_x == 0 || cells_y == 0 {
        return false;
    }
    let x = (x as usize).min(width.saturating_sub(1));
    let y = (y as usize).min(height.saturating_sub(1));
    let cx = (x / cell_width).min(cells_x - 1);
    let cy = (y / cell_height).min(cells_y - 1);
    let component_id = component_ids[cy * cells_x + cx];
    component_id != usize::MAX && kept.get(component_id).copied().unwrap_or(false)
}

fn bbox_intersects_kept_component(
    component_ids: &[usize],
    kept: &[bool],
    cells_x: usize,
    cells_y: usize,
    cell_width: usize,
    cell_height: usize,
    bbox: DetectionBBox,
) -> bool {
    if cells_x == 0 || cells_y == 0 || bbox.x0 >= bbox.x1 || bbox.y0 >= bbox.y1 {
        return false;
    }
    let cx0 = (bbox.x0 / cell_width).min(cells_x - 1);
    let cy0 = (bbox.y0 / cell_height).min(cells_y - 1);
    let cx1 = ((bbox.x1 - 1) / cell_width).min(cells_x - 1);
    let cy1 = ((bbox.y1 - 1) / cell_height).min(cells_y - 1);
    for cy in cy0..=cy1 {
        for cx in cx0..=cx1 {
            let component_id = component_ids[cy * cells_x + cx];
            if component_id != usize::MAX && kept.get(component_id).copied().unwrap_or(false) {
                return true;
            }
        }
    }
    false
}

fn rects_intersect_usize(
    ax0: usize,
    ay0: usize,
    ax1: usize,
    ay1: usize,
    bx0: usize,
    by0: usize,
    bx1: usize,
    by1: usize,
) -> bool {
    ax0 < bx1 && bx0 < ax1 && ay0 < by1 && by0 < ay1
}

fn build_sparse_block_stats(
    luma: &[u8],
    width: usize,
    height: usize,
    profile: SparseGateProfile,
    cells_x: usize,
    cells_y: usize,
) -> Vec<SparseBlockStats> {
    let mut stats = vec![SparseBlockStats::default(); cells_x * cells_y];
    for cy in 0..cells_y {
        let y0 = cy * profile.cell_height;
        let y1 = (y0 + profile.cell_height).min(height);
        for cx in 0..cells_x {
            let x0 = cx * profile.cell_width;
            let x1 = (x0 + profile.cell_width).min(width);
            let mut min_v = u8::MAX;
            let mut max_v = 0u8;
            let mut sum = 0usize;
            let mut count = 0usize;
            let mut transition_max = 0u8;
            for y in y0..y1 {
                let row = &luma[y * width..(y + 1) * width];
                let prev_row = (y > y0).then(|| &luma[(y - 1) * width..y * width]);
                let mut prev = None;
                for x in x0..x1 {
                    let v = row[x];
                    min_v = min_v.min(v);
                    max_v = max_v.max(v);
                    sum += v as usize;
                    count += 1;
                    if let Some(prev) = prev {
                        transition_max = transition_max.max(v.abs_diff(prev));
                    }
                    if let Some(prev_row) = prev_row {
                        transition_max = transition_max.max(v.abs_diff(prev_row[x]));
                    }
                    prev = Some(v);
                }
            }
            let mean = if count == 0 { 0 } else { (sum / count) as u8 };
            let mut dark_mean5 = 0u16;
            let mut bright_mean5 = 0u16;
            let mut dark_mean8 = 0u16;
            let mut bright_mean8 = 0u16;
            for y in y0..y1 {
                let row = &luma[y * width..(y + 1) * width];
                for &v in &row[x0..x1] {
                    if v.saturating_add(5) < mean {
                        dark_mean5 = dark_mean5.saturating_add(1);
                    }
                    if v > mean.saturating_add(5) {
                        bright_mean5 = bright_mean5.saturating_add(1);
                    }
                    if v.saturating_add(8) < mean {
                        dark_mean8 = dark_mean8.saturating_add(1);
                    }
                    if v > mean.saturating_add(8) {
                        bright_mean8 = bright_mean8.saturating_add(1);
                    }
                }
            }
            stats[cy * cells_x + cx] = SparseBlockStats {
                max: max_v,
                range: max_v.saturating_sub(min_v),
                dark_mean5,
                bright_mean5,
                dark_mean8,
                bright_mean8,
                transition_max,
            };
        }
    }
    stats
}

fn apply_sparse_gate(
    stats: &[SparseBlockStats],
    cells_x: usize,
    cells_y: usize,
    profile: SparseGateProfile,
) -> Vec<bool> {
    let base = stats
        .iter()
        .map(|stats| match profile.kind {
            SparseGateKind::BrightMax { min_max } => stats.max >= min_max,
            SparseGateKind::Range { min_range } => stats.range >= min_range,
            SparseGateKind::MixedMean {
                min_range,
                delta,
                min_dark,
                min_bright,
            } => {
                let (dark, bright) = if delta <= 5 {
                    (stats.dark_mean5, stats.bright_mean5)
                } else {
                    (stats.dark_mean8, stats.bright_mean8)
                };
                stats.range >= min_range && dark >= min_dark && bright >= min_bright
            }
            SparseGateKind::Transition { min_delta } => stats.transition_max >= min_delta,
            SparseGateKind::MixedBridge { .. } => false,
        })
        .collect::<Vec<_>>();
    let SparseGateKind::MixedBridge {
        strong_min_range,
        strong_delta,
        strong_min_dark,
        strong_min_bright,
        weak_min_range,
        bridge_radius,
    } = profile.kind
    else {
        return base;
    };
    let strong = stats
        .iter()
        .map(|stats| {
            let (dark, bright) = if strong_delta <= 5 {
                (stats.dark_mean5, stats.bright_mean5)
            } else {
                (stats.dark_mean8, stats.bright_mean8)
            };
            stats.range >= strong_min_range
                && dark >= strong_min_dark
                && bright >= strong_min_bright
        })
        .collect::<Vec<_>>();
    let weak = stats
        .iter()
        .map(|stats| stats.range >= weak_min_range)
        .collect::<Vec<_>>();
    let mut out = strong.clone();
    for cy in 0..cells_y {
        for cx in 0..cells_x {
            let index = cy * cells_x + cx;
            if out[index] || !weak[index] {
                continue;
            }
            let y0 = cy.saturating_sub(bridge_radius);
            let y1 = (cy + bridge_radius + 1).min(cells_y);
            let x0 = cx.saturating_sub(bridge_radius);
            let x1 = (cx + bridge_radius + 1).min(cells_x);
            'neighbors: for yy in y0..y1 {
                for xx in x0..x1 {
                    if strong[yy * cells_x + xx] {
                        out[index] = true;
                        break 'neighbors;
                    }
                }
            }
        }
    }
    out
}

fn halo_active_cells(raw: &[bool], cells_x: usize, cells_y: usize, halo: usize) -> Vec<bool> {
    if halo == 0 {
        return raw.to_vec();
    }
    let mut out = vec![false; raw.len()];
    for cy in 0..cells_y {
        for cx in 0..cells_x {
            if !raw[cy * cells_x + cx] {
                continue;
            }
            let y0 = cy.saturating_sub(halo);
            let y1 = (cy + halo + 1).min(cells_y);
            let x0 = cx.saturating_sub(halo);
            let x1 = (cx + halo + 1).min(cells_x);
            for yy in y0..y1 {
                for xx in x0..x1 {
                    out[yy * cells_x + xx] = true;
                }
            }
        }
    }
    out
}

#[derive(Default)]
struct SparseGateMetrics {
    active_blocks_raw: usize,
    active_blocks_halo: usize,
    active_area_halo_px: usize,
    active_row_spans: usize,
    active_span_rows: usize,
    active_span_cells: usize,
    covered_detections: usize,
    corner_covered_detections: usize,
    bbox_cell_coverage_x10000: usize,
}

fn score_sparse_gate(
    raw_active: &[bool],
    halo_active: &[bool],
    cells_x: usize,
    cells_y: usize,
    width: usize,
    height: usize,
    profile: SparseGateProfile,
    detections: &aruco::ArucoDetections,
) -> SparseGateMetrics {
    let active_blocks_raw = raw_active.iter().filter(|&&active| active).count();
    let active_blocks_halo = halo_active.iter().filter(|&&active| active).count();
    let mut active_area_halo_px = 0usize;
    let mut active_row_spans = 0usize;
    let mut active_span_rows = 0usize;
    let mut active_span_cells = 0usize;
    for cy in 0..cells_y {
        let mut in_span = false;
        let mut row_has_span = false;
        for cx in 0..cells_x {
            let active = halo_active[cy * cells_x + cx];
            if active {
                let x0 = cx * profile.cell_width;
                let y0 = cy * profile.cell_height;
                let x1 = (x0 + profile.cell_width).min(width);
                let y1 = (y0 + profile.cell_height).min(height);
                active_area_halo_px += x1.saturating_sub(x0) * y1.saturating_sub(y0);
                active_span_cells += 1;
                if !in_span {
                    active_row_spans += 1;
                    row_has_span = true;
                    in_span = true;
                }
            } else {
                in_span = false;
            }
        }
        if row_has_span {
            active_span_rows += 1;
        }
    }

    let mut covered_detections = 0usize;
    let mut corner_covered_detections = 0usize;
    let mut bbox_cells_total = 0usize;
    let mut bbox_cells_covered = 0usize;
    for detection in &detections.items {
        let mut min_x = i32::MAX;
        let mut min_y = i32::MAX;
        let mut max_x = i32::MIN;
        let mut max_y = i32::MIN;
        let mut corners_covered = 0usize;
        for corner in detection.quad.corners {
            min_x = min_x.min(corner.x);
            min_y = min_y.min(corner.y);
            max_x = max_x.max(corner.x);
            max_y = max_y.max(corner.y);
            if point_active(
                halo_active,
                cells_x,
                cells_y,
                profile.cell_width,
                profile.cell_height,
                width,
                height,
                corner.x,
                corner.y,
            ) {
                corners_covered += 1;
            }
        }
        if corners_covered == 4 {
            corner_covered_detections += 1;
        }
        let x0 = min_x.max(0) as usize;
        let y0 = min_y.max(0) as usize;
        let x1 = (max_x.max(0) as usize).min(width.saturating_sub(1));
        let y1 = (max_y.max(0) as usize).min(height.saturating_sub(1));
        let cx0 = x0 / profile.cell_width;
        let cy0 = y0 / profile.cell_height;
        let cx1 = (x1 / profile.cell_width).min(cells_x.saturating_sub(1));
        let cy1 = (y1 / profile.cell_height).min(cells_y.saturating_sub(1));
        let mut det_cells = 0usize;
        let mut det_cells_covered = 0usize;
        for cy in cy0..=cy1 {
            for cx in cx0..=cx1 {
                det_cells += 1;
                if halo_active[cy * cells_x + cx] {
                    det_cells_covered += 1;
                }
            }
        }
        bbox_cells_total += det_cells;
        bbox_cells_covered += det_cells_covered;
        if det_cells > 0 && det_cells == det_cells_covered {
            covered_detections += 1;
        }
    }

    SparseGateMetrics {
        active_blocks_raw,
        active_blocks_halo,
        active_area_halo_px,
        active_row_spans,
        active_span_rows,
        active_span_cells,
        covered_detections,
        corner_covered_detections,
        bbox_cell_coverage_x10000: ratio_x10000(bbox_cells_covered, bbox_cells_total),
    }
}

#[allow(clippy::too_many_arguments)]
fn point_active(
    active: &[bool],
    cells_x: usize,
    cells_y: usize,
    cell_width: usize,
    cell_height: usize,
    width: usize,
    height: usize,
    x: i32,
    y: i32,
) -> bool {
    if x < 0 || y < 0 {
        return false;
    }
    let x = (x as usize).min(width.saturating_sub(1));
    let y = (y as usize).min(height.saturating_sub(1));
    let cx = (x / cell_width).min(cells_x.saturating_sub(1));
    let cy = (y / cell_height).min(cells_y.saturating_sub(1));
    active[cy * cells_x + cx]
}

fn write_sparse_gate_image(
    base_dir: &Path,
    label: &str,
    profile: SparseGateProfile,
    active: &[bool],
    cells_x: usize,
    cells_y: usize,
) -> Result<(), Box<dyn Error>> {
    let dir = base_dir.join(profile.name);
    fs::create_dir_all(&dir)?;
    let mut image = RgbImage::new(cells_x as u32, cells_y as u32);
    for cy in 0..cells_y {
        for cx in 0..cells_x {
            let value = if active[cy * cells_x + cx] { 255 } else { 0 };
            image.put_pixel(cx as u32, cy as u32, Rgb([value, value, value]));
        }
    }
    image.save(dir.join(format!("{label}.png")))?;
    Ok(())
}

fn write_sparse_gate_stats_csv(
    path: &Path,
    records: &[SparseGateRecord],
) -> Result<(), Box<dyn Error>> {
    let mut writer = csv::Writer::from_path(path)?;
    writer.write_record([
        "label",
        "profile",
        "width",
        "height",
        "cell_width",
        "cell_height",
        "halo_cells",
        "detections",
        "covered_detections",
        "covered_detections_x10000",
        "corner_covered_detections",
        "corner_covered_detections_x10000",
        "bbox_cell_coverage_x10000",
        "blocks_total",
        "active_blocks_raw",
        "active_blocks_halo",
        "active_blocks_raw_x10000",
        "active_blocks_halo_x10000",
        "active_area_halo_px",
        "active_area_halo_x10000",
        "rejected_area_halo_x10000",
        "active_row_spans",
        "active_span_rows",
        "avg_span_cells_x100",
        "stats_us",
        "eval_us",
        "total_us",
    ])?;
    for record in records {
        writer.write_record([
            record.label.clone(),
            record.profile.to_string(),
            record.width.to_string(),
            record.height.to_string(),
            record.cell_width.to_string(),
            record.cell_height.to_string(),
            record.halo_cells.to_string(),
            record.detections.to_string(),
            record.covered_detections.to_string(),
            ratio_x10000(record.covered_detections, record.detections).to_string(),
            record.corner_covered_detections.to_string(),
            ratio_x10000(record.corner_covered_detections, record.detections).to_string(),
            record.bbox_cell_coverage_x10000.to_string(),
            record.blocks_total.to_string(),
            record.active_blocks_raw.to_string(),
            record.active_blocks_halo.to_string(),
            record.active_blocks_raw_x10000.to_string(),
            record.active_blocks_halo_x10000.to_string(),
            record.active_area_halo_px.to_string(),
            record.active_area_halo_x10000.to_string(),
            record.rejected_area_halo_x10000.to_string(),
            record.active_row_spans.to_string(),
            record.active_span_rows.to_string(),
            record.avg_span_cells_x100.to_string(),
            us(record.stats_time),
            us(record.eval_time),
            us(record.total_time),
        ])?;
    }
    writer.flush()?;
    Ok(())
}

fn write_sparse_gate_summary_csv(
    path: &Path,
    records: &[SparseGateRecord],
) -> Result<(), Box<dyn Error>> {
    let mut by_profile = HashMap::<&'static str, Vec<&SparseGateRecord>>::new();
    for record in records {
        by_profile.entry(record.profile).or_default().push(record);
    }
    let mut profiles = by_profile.keys().copied().collect::<Vec<_>>();
    profiles.sort_unstable();
    let mut writer = csv::Writer::from_path(path)?;
    writer.write_record([
        "profile",
        "frames",
        "detections",
        "covered_detections",
        "covered_detections_x10000",
        "corner_covered_detections",
        "corner_covered_detections_x10000",
        "bbox_cell_coverage_x10000",
        "active_area_halo_avg_x10000",
        "active_area_halo_p95_x10000",
        "rejected_area_halo_avg_x10000",
        "active_blocks_halo_avg_x10000",
        "active_row_spans_avg",
        "active_row_spans_p95",
        "total_avg_ms",
        "total_p50_ms",
        "total_p95_ms",
        "total_max_ms",
    ])?;
    for profile in profiles {
        let rows = &by_profile[profile];
        let detections = rows.iter().map(|row| row.detections).sum::<usize>();
        let covered = rows.iter().map(|row| row.covered_detections).sum::<usize>();
        let corner_covered = rows
            .iter()
            .map(|row| row.corner_covered_detections)
            .sum::<usize>();
        let active_area_values = rows
            .iter()
            .map(|row| row.active_area_halo_x10000 as u128)
            .collect::<Vec<_>>();
        let rejected_area_values = rows
            .iter()
            .map(|row| row.rejected_area_halo_x10000 as u128)
            .collect::<Vec<_>>();
        let active_block_values = rows
            .iter()
            .map(|row| row.active_blocks_halo_x10000 as u128)
            .collect::<Vec<_>>();
        let span_values = rows
            .iter()
            .map(|row| row.active_row_spans as u128)
            .collect::<Vec<_>>();
        writer.write_record([
            profile.to_string(),
            rows.len().to_string(),
            detections.to_string(),
            covered.to_string(),
            ratio_x10000(covered, detections).to_string(),
            corner_covered.to_string(),
            ratio_x10000(corner_covered, detections).to_string(),
            weighted_scaled_mean_x10000(
                rows.iter()
                    .map(|row| (row.bbox_cell_coverage_x10000, row.detections.max(1))),
            )
            .to_string(),
            mean_u128(&active_area_values).to_string(),
            percentile_u128(active_area_values.clone(), 0.95).to_string(),
            mean_u128(&rejected_area_values).to_string(),
            mean_u128(&active_block_values).to_string(),
            mean_u128(&span_values).to_string(),
            percentile_u128(span_values, 0.95).to_string(),
            format!(
                "{:.6}",
                mean_duration_ms(rows.iter().map(|row| row.total_time))
            ),
            format!(
                "{:.6}",
                percentile_duration_ms(rows.iter().map(|row| row.total_time), 0.50)
            ),
            format!(
                "{:.6}",
                percentile_duration_ms(rows.iter().map(|row| row.total_time), 0.95)
            ),
            format!(
                "{:.6}",
                percentile_duration_ms(rows.iter().map(|row| row.total_time), 1.00)
            ),
        ])?;
    }
    writer.flush()?;
    Ok(())
}

fn write_chunk_component_stats_csv(
    path: &Path,
    records: &[ChunkComponentRecord],
) -> Result<(), Box<dyn Error>> {
    let mut writer = csv::Writer::from_path(path)?;
    writer.write_record([
        "label",
        "profile",
        "width",
        "height",
        "cell_width",
        "cell_height",
        "detections",
        "detected_components",
        "active_cells",
        "active_area_x10000",
        "components_total",
        "components_kept_oracle",
        "components_rejected_oracle",
        "cells_kept_oracle",
        "cells_rejected_oracle",
        "kept_area_oracle_x10000",
        "rejected_active_area_oracle_x10000",
        "corner_covered_detections_oracle",
        "bbox_covered_detections_oracle",
        "max_component_cells",
        "p95_component_cells",
        "build_us",
    ])?;
    for record in records {
        writer.write_record([
            record.label.clone(),
            record.profile.to_string(),
            record.width.to_string(),
            record.height.to_string(),
            record.cell_width.to_string(),
            record.cell_height.to_string(),
            record.detections.to_string(),
            record.detected_components.to_string(),
            record.active_cells.to_string(),
            record.active_area_x10000.to_string(),
            record.components_total.to_string(),
            record.components_kept_oracle.to_string(),
            record.components_rejected_oracle.to_string(),
            record.cells_kept_oracle.to_string(),
            record.cells_rejected_oracle.to_string(),
            record.kept_area_oracle_x10000.to_string(),
            record.rejected_active_area_oracle_x10000.to_string(),
            record.corner_covered_detections_oracle.to_string(),
            record.bbox_covered_detections_oracle.to_string(),
            record.max_component_cells.to_string(),
            record.p95_component_cells.to_string(),
            us(record.build_time),
        ])?;
    }
    writer.flush()?;
    Ok(())
}

fn write_chunk_component_summary_csv(
    path: &Path,
    records: &[ChunkComponentRecord],
) -> Result<(), Box<dyn Error>> {
    let mut by_profile = HashMap::<&'static str, Vec<&ChunkComponentRecord>>::new();
    for record in records {
        by_profile.entry(record.profile).or_default().push(record);
    }
    let mut profiles = by_profile.keys().copied().collect::<Vec<_>>();
    profiles.sort_unstable();
    let mut writer = csv::Writer::from_path(path)?;
    writer.write_record([
        "profile",
        "frames",
        "detections",
        "corner_covered_detections_oracle",
        "corner_covered_detections_oracle_x10000",
        "bbox_covered_detections_oracle",
        "bbox_covered_detections_oracle_x10000",
        "active_area_avg_x10000",
        "active_area_p95_x10000",
        "kept_area_oracle_avg_x10000",
        "kept_area_oracle_p95_x10000",
        "rejected_active_area_oracle_avg_x10000",
        "rejected_active_area_oracle_p95_x10000",
        "components_total_avg",
        "components_total_p95",
        "components_rejected_oracle_avg",
        "components_rejected_oracle_p95",
        "cells_rejected_oracle_avg",
        "cells_rejected_oracle_p95",
        "max_component_cells_p95",
        "build_avg_ms",
        "build_p50_ms",
        "build_p95_ms",
        "build_max_ms",
    ])?;
    for profile in profiles {
        let rows = &by_profile[profile];
        let detections = rows.iter().map(|row| row.detections).sum::<usize>();
        let corner_covered = rows
            .iter()
            .map(|row| row.corner_covered_detections_oracle)
            .sum::<usize>();
        let bbox_covered = rows
            .iter()
            .map(|row| row.bbox_covered_detections_oracle)
            .sum::<usize>();
        let active_area = rows
            .iter()
            .map(|row| row.active_area_x10000 as u128)
            .collect::<Vec<_>>();
        let kept_area = rows
            .iter()
            .map(|row| row.kept_area_oracle_x10000 as u128)
            .collect::<Vec<_>>();
        let rejected_area = rows
            .iter()
            .map(|row| row.rejected_active_area_oracle_x10000 as u128)
            .collect::<Vec<_>>();
        let components_total = rows
            .iter()
            .map(|row| row.components_total as u128)
            .collect::<Vec<_>>();
        let components_rejected = rows
            .iter()
            .map(|row| row.components_rejected_oracle as u128)
            .collect::<Vec<_>>();
        let cells_rejected = rows
            .iter()
            .map(|row| row.cells_rejected_oracle as u128)
            .collect::<Vec<_>>();
        let max_component_cells = rows
            .iter()
            .map(|row| row.max_component_cells as u128)
            .collect::<Vec<_>>();
        writer.write_record([
            profile.to_string(),
            rows.len().to_string(),
            detections.to_string(),
            corner_covered.to_string(),
            ratio_x10000(corner_covered, detections).to_string(),
            bbox_covered.to_string(),
            ratio_x10000(bbox_covered, detections).to_string(),
            mean_u128(&active_area).to_string(),
            percentile_u128(active_area, 0.95).to_string(),
            mean_u128(&kept_area).to_string(),
            percentile_u128(kept_area, 0.95).to_string(),
            mean_u128(&rejected_area).to_string(),
            percentile_u128(rejected_area, 0.95).to_string(),
            mean_u128(&components_total).to_string(),
            percentile_u128(components_total, 0.95).to_string(),
            mean_u128(&components_rejected).to_string(),
            percentile_u128(components_rejected, 0.95).to_string(),
            mean_u128(&cells_rejected).to_string(),
            percentile_u128(cells_rejected, 0.95).to_string(),
            percentile_u128(max_component_cells, 0.95).to_string(),
            format!(
                "{:.6}",
                mean_duration_ms(rows.iter().map(|row| row.build_time))
            ),
            format!(
                "{:.6}",
                percentile_duration_ms(rows.iter().map(|row| row.build_time), 0.50)
            ),
            format!(
                "{:.6}",
                percentile_duration_ms(rows.iter().map(|row| row.build_time), 0.95)
            ),
            format!(
                "{:.6}",
                percentile_duration_ms(rows.iter().map(|row| row.build_time), 1.00)
            ),
        ])?;
    }
    writer.flush()?;
    Ok(())
}

fn ratio_x10000(numerator: usize, denominator: usize) -> usize {
    if denominator == 0 {
        return 0;
    }
    numerator.saturating_mul(10_000) / denominator
}

fn weighted_scaled_mean_x10000(values: impl Iterator<Item = (usize, usize)>) -> usize {
    let mut total = 0usize;
    let mut weight_total = 0usize;
    for (value_x10000, weight) in values {
        total = total.saturating_add(value_x10000.saturating_mul(weight));
        weight_total = weight_total.saturating_add(weight);
    }
    if weight_total == 0 {
        0
    } else {
        total / weight_total
    }
}

fn mean_u128(values: &[u128]) -> u128 {
    if values.is_empty() {
        return 0;
    }
    values.iter().sum::<u128>() / values.len() as u128
}

fn percentile_u128(mut values: Vec<u128>, percentile: f64) -> u128 {
    if values.is_empty() {
        return 0;
    }
    values.sort_unstable();
    let index = percentile_index(values.len(), percentile);
    values[index]
}

fn mean_duration_ms(values: impl Iterator<Item = Duration>) -> f64 {
    let mut count = 0usize;
    let mut total = 0f64;
    for value in values {
        count += 1;
        total += value.as_secs_f64() * 1000.0;
    }
    if count == 0 {
        0.0
    } else {
        total / count as f64
    }
}

fn percentile_duration_ms(values: impl Iterator<Item = Duration>, percentile: f64) -> f64 {
    let mut values = values.collect::<Vec<_>>();
    if values.is_empty() {
        return 0.0;
    }
    values.sort_unstable();
    let index = percentile_index(values.len(), percentile);
    values[index].as_secs_f64() * 1000.0
}

fn percentile_index(len: usize, percentile: f64) -> usize {
    if len <= 1 {
        return 0;
    }
    let percentile = percentile.clamp(0.0, 1.0);
    ((len - 1) as f64 * percentile).ceil() as usize
}

fn required_value(
    args: &mut impl Iterator<Item = String>,
    name: &'static str,
) -> Result<String, Box<dyn Error>> {
    args.next()
        .ok_or_else(|| format!("missing value for {name}").into())
}

fn print_usage() {
    println!(
        "usage:\n  eidos_detect_image --input image.jpg --output-dir out [--sheet]\n  eidos_detect_image --input frame.gray.raw --raw-luma 1280x960 --output-dir out\n  eidos_detect_image --manifest manifest.csv --input-dir frames --output-dir out --sheet\n  eidos_detect_image --input-dir frames --raw-luma 1280x720 --output-dir out --sheet\n  eidos_detect_image --input image.jpg --mask-dir masks --output-dir out\n\nOutputs summary.csv, timing_stats.csv, detections_all.csv, detections/<label>.csv, and optionally detections_sheet.png. Use --stage-sheets to emit input/mask/roi/quads/detections stage_sheets/<label>.png plus stage_sheets_all.png. Use --decode-stage-sheets to emit decode pass input boards in decode_stage_sheets/<label>.png plus decode_stage_sheets_all.png; add --decode-debug-quads-csv to emit exact per-pass decode quad corners without image sheets. Use --mask-dir to inject label-matched masks into the downstream detector path and emit stage_sheets/<label>.png. Mask lookup accepts <label>.png/.pgm/.pnm/.jpg/.jpeg/.bmp/.raw/.bin and <label>_solid.png. Use --sparse-gate-report to emit sparse_gate_stats.csv and sparse_gate_summary.csv; add --sparse-gate-images for black/white gate maps; add --cell-features for cell_features_8x8.csv; add --component-features for component_features.csv; add --family-grid-report for untimed per-detection configured/alternative fits in family_grid.csv."
    );
}

fn parse_resolution(value: &str) -> Result<(u32, u32), Box<dyn Error>> {
    let Some((width, height)) = value.split_once('x') else {
        return Err(format!("resolution must be WIDTHxHEIGHT, got {value}").into());
    };
    Ok((width.parse()?, height.parse()?))
}

fn all_dictionaries() -> [aruco::ArucoDictionaryKind; 22] {
    use aruco::ArucoDictionaryKind::*;

    [
        Aruco4x4_50,
        Aruco4x4_100,
        Aruco4x4_250,
        Aruco4x4_1000,
        Aruco5x5_50,
        Aruco5x5_100,
        Aruco5x5_250,
        Aruco5x5_1000,
        Aruco6x6_50,
        Aruco6x6_100,
        Aruco6x6_250,
        Aruco6x6_1000,
        Aruco7x7_50,
        Aruco7x7_100,
        Aruco7x7_250,
        Aruco7x7_1000,
        ArucoOriginal,
        ArucoMip36h12,
        AprilTag16h5,
        AprilTag25h9,
        AprilTag36h10,
        AprilTag36h11,
    ]
}

fn write_family_grid_row(
    writer: &mut csv::Writer<File>,
    label: &str,
    detection_index: usize,
    result: aruco::FamilyGridDiscrimination,
    witness: Option<aruco::FamilyGridLargerLatticeWitness>,
) -> csv::Result<()> {
    let (outcome, configured, alternative) = match result {
        aruco::FamilyGridDiscrimination::ConfiguredBest { configured } => {
            ("configured_best", Some(configured), None)
        }
        aruco::FamilyGridDiscrimination::AlternativeSizeBetter {
            configured,
            alternative,
        } => ("alternative_size_better", configured, Some(alternative)),
        aruco::FamilyGridDiscrimination::AmbiguousOrInsufficientEvidence {
            configured,
            alternative,
        } => ("ambiguous", configured, alternative),
        aruco::FamilyGridDiscrimination::SameGridAmbiguity {
            configured,
            competing,
        } => ("same_grid_ambiguity", configured, Some(competing)),
    };
    let configured_error = configured
        .map(|item| item.fit.normalized_error.to_string())
        .unwrap_or_default();
    let configured_within_cell_error = configured
        .map(|item| item.fit.within_cell_error.to_string())
        .unwrap_or_default();
    let configured_contrast = configured
        .map(|item| item.fit.contrast.to_string())
        .unwrap_or_default();
    let alternative = alternative
        .map(|item| {
            [
                dictionary_name(item.dictionary).to_string(),
                item.marker_size.to_string(),
                item.id.to_string(),
                item.rotation.to_string(),
                item.fit.normalized_error.to_string(),
                item.fit.within_cell_error.to_string(),
                item.fit.contrast.to_string(),
            ]
        })
        .unwrap_or_default();
    let witness = witness
        .map(|item| {
            [
                dictionary_name(item.dictionary).to_string(),
                item.marker_size.to_string(),
                item.id.to_string(),
                item.rotation.to_string(),
                item.hamming.to_string(),
                item.threshold.to_string(),
                item.fit.normalized_error.to_string(),
                item.fit.within_cell_error.to_string(),
                item.fit.contrast.to_string(),
                item.configured_error_advantage.to_string(),
                item.configured_within_cell_advantage.to_string(),
                item.ambiguous.to_string(),
                item.initial_thresholds_pass.to_string(),
            ]
        })
        .unwrap_or_default();

    writer.write_record([
        label,
        &detection_index.to_string(),
        outcome,
        &configured_error,
        &configured_within_cell_error,
        &configured_contrast,
        &alternative[0],
        &alternative[1],
        &alternative[2],
        &alternative[3],
        &alternative[4],
        &alternative[5],
        &alternative[6],
        &witness[0],
        &witness[1],
        &witness[2],
        &witness[3],
        &witness[4],
        &witness[5],
        &witness[6],
        &witness[7],
        &witness[8],
        &witness[9],
        &witness[10],
        &witness[11],
        &witness[12],
    ])
}

fn dictionary_name(dictionary: aruco::ArucoDictionaryKind) -> &'static str {
    use aruco::ArucoDictionaryKind::*;

    match dictionary {
        Aruco4x4_50 => "aruco4x4_50",
        Aruco4x4_100 => "aruco4x4_100",
        Aruco4x4_250 => "aruco4x4_250",
        Aruco4x4_1000 => "aruco4x4_1000",
        Aruco5x5_50 => "aruco5x5_50",
        Aruco5x5_100 => "aruco5x5_100",
        Aruco5x5_250 => "aruco5x5_250",
        Aruco5x5_1000 => "aruco5x5_1000",
        Aruco6x6_50 => "aruco6x6_50",
        Aruco6x6_100 => "aruco6x6_100",
        Aruco6x6_250 => "aruco6x6_250",
        Aruco6x6_1000 => "aruco6x6_1000",
        Aruco7x7_50 => "aruco7x7_50",
        Aruco7x7_100 => "aruco7x7_100",
        Aruco7x7_250 => "aruco7x7_250",
        Aruco7x7_1000 => "aruco7x7_1000",
        ArucoOriginal => "aruco_original",
        ArucoMip36h12 => "aruco_mip_36h12",
        AprilTag16h5 => "apriltag16h5",
        AprilTag25h9 => "apriltag25h9",
        AprilTag36h10 => "apriltag36h10",
        AprilTag36h11 => "apriltag36h11",
    }
}

fn parse_dictionary(value: &str) -> Result<aruco::ArucoDictionaryKind, Box<dyn Error>> {
    match value.to_ascii_lowercase().replace(['-', '_'], "").as_str() {
        "aruco4x450" => Ok(aruco::ArucoDictionaryKind::Aruco4x4_50),
        "aruco4x4100" => Ok(aruco::ArucoDictionaryKind::Aruco4x4_100),
        "aruco4x4250" => Ok(aruco::ArucoDictionaryKind::Aruco4x4_250),
        "aruco4x41000" => Ok(aruco::ArucoDictionaryKind::Aruco4x4_1000),
        "aruco5x550" => Ok(aruco::ArucoDictionaryKind::Aruco5x5_50),
        "aruco5x5100" => Ok(aruco::ArucoDictionaryKind::Aruco5x5_100),
        "aruco5x5250" => Ok(aruco::ArucoDictionaryKind::Aruco5x5_250),
        "aruco5x51000" => Ok(aruco::ArucoDictionaryKind::Aruco5x5_1000),
        "aruco6x650" => Ok(aruco::ArucoDictionaryKind::Aruco6x6_50),
        "aruco6x6100" => Ok(aruco::ArucoDictionaryKind::Aruco6x6_100),
        "aruco6x6250" => Ok(aruco::ArucoDictionaryKind::Aruco6x6_250),
        "aruco6x61000" => Ok(aruco::ArucoDictionaryKind::Aruco6x6_1000),
        "aruco7x750" => Ok(aruco::ArucoDictionaryKind::Aruco7x7_50),
        "aruco7x7100" => Ok(aruco::ArucoDictionaryKind::Aruco7x7_100),
        "aruco7x7250" => Ok(aruco::ArucoDictionaryKind::Aruco7x7_250),
        "aruco7x71000" => Ok(aruco::ArucoDictionaryKind::Aruco7x7_1000),
        "arucooriginal" => Ok(aruco::ArucoDictionaryKind::ArucoOriginal),
        "arucomip36h12" | "mip36h12" => Ok(aruco::ArucoDictionaryKind::ArucoMip36h12),
        "apriltag16h5" | "tag16h5" | "16h5" => Ok(aruco::ArucoDictionaryKind::AprilTag16h5),
        "apriltag25h9" | "tag25h9" | "25h9" => Ok(aruco::ArucoDictionaryKind::AprilTag25h9),
        "apriltag36h10" | "tag36h10" | "36h10" => Ok(aruco::ArucoDictionaryKind::AprilTag36h10),
        "apriltag36h11" | "tag36h11" | "36h11" => Ok(aruco::ArucoDictionaryKind::AprilTag36h11),
        _ => Err(format!("unsupported dictionary: {value}").into()),
    }
}

fn manifest_inputs(path: &Path, base: Option<&Path>) -> Result<Vec<InputItem>, Box<dyn Error>> {
    let base = base.unwrap_or_else(|| Path::new("."));
    let mut reader = csv::Reader::from_path(path)?;
    let headers = reader.headers()?.clone();
    let mut items = Vec::new();
    for row in reader.records() {
        let row = row?;
        let label = csv_get(&headers, &row, "id")
            .or_else(|| csv_get(&headers, &row, "label"))
            .ok_or("manifest row missing id/label")?
            .to_string();
        let resolution =
            csv_get(&headers, &row, "resolution").ok_or("manifest row missing resolution")?;
        let raw = csv_get(&headers, &row, "raw_gray")
            .or_else(|| csv_get(&headers, &row, "raw"))
            .unwrap_or("");
        let image = csv_get(&headers, &row, "image").unwrap_or("");
        let rel = if !raw.is_empty() { raw } else { image };
        if rel.is_empty() {
            return Err(format!("manifest row {label} has no raw_gray/image").into());
        }
        let path = resolve_path(base, rel);
        let raw_luma = if raw.is_empty() {
            None
        } else {
            Some(parse_resolution(resolution)?)
        };
        items.push(InputItem {
            label,
            path,
            raw_luma,
        });
    }
    Ok(items)
}

fn csv_get<'a>(
    headers: &'a csv::StringRecord,
    row: &'a csv::StringRecord,
    name: &str,
) -> Option<&'a str> {
    headers
        .iter()
        .position(|header| header == name)
        .and_then(|index| row.get(index))
}

fn list_inputs(
    path: &Path,
    raw_luma: Option<(u32, u32)>,
) -> Result<Vec<InputItem>, Box<dyn Error>> {
    let base = path.parent().unwrap_or_else(|| Path::new("."));
    let file = File::open(path)?;
    let mut items = Vec::new();
    for (index, line) in BufReader::new(file).lines().enumerate() {
        let line = line?;
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts = line.split(',').map(str::trim).collect::<Vec<_>>();
        let (label, rel, item_raw_luma) = match parts.as_slice() {
            [rel] => (file_stem_label(Path::new(rel)), *rel, raw_luma),
            [label, rel] => ((*label).to_string(), *rel, raw_luma),
            [label, rel, resolution] => (
                (*label).to_string(),
                *rel,
                Some(parse_resolution(resolution)?),
            ),
            _ => return Err(format!("invalid input-list line {}: {line}", index + 1).into()),
        };
        items.push(InputItem {
            label,
            path: resolve_path(base, rel),
            raw_luma: item_raw_luma,
        });
    }
    Ok(items)
}

fn directory_inputs(
    dir: &Path,
    raw_luma: Option<(u32, u32)>,
) -> Result<Vec<InputItem>, Box<dyn Error>> {
    let mut paths = fs::read_dir(dir)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()?;
    paths.retain(|path| path.is_file() && supported_input(path, raw_luma.is_some()));
    paths.sort();
    Ok(paths
        .into_iter()
        .map(|path| InputItem {
            label: file_stem_label(&path),
            path,
            raw_luma,
        })
        .collect())
}

fn supported_input(path: &Path, allow_raw: bool) -> bool {
    let Some(ext) = path.extension().and_then(|ext| ext.to_str()) else {
        return false;
    };
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "jpg" | "jpeg" | "png" | "pgm" | "pnm"
    ) || (allow_raw && ext.eq_ignore_ascii_case("raw"))
}

fn resolve_path(base: &Path, value: &str) -> PathBuf {
    let path = PathBuf::from(value);
    if path.is_absolute() {
        path
    } else {
        base.join(path)
    }
}

fn file_stem_label(path: &Path) -> String {
    path.file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("frame")
        .to_string()
}

fn load_input_frame(
    path: &Path,
    raw_luma: Option<(u32, u32)>,
) -> Result<LoadedInput, Box<dyn Error>> {
    if let Some((width, height)) = raw_luma {
        let mut bytes = Vec::new();
        File::open(path)?.read_to_end(&mut bytes)?;
        let expected = width as usize * height as usize;
        if bytes.len() != expected {
            return Err(format!(
                "raw luma byte count mismatch for {}: got {}, expected {} for {}x{}",
                path.display(),
                bytes.len(),
                expected,
                width,
                height
            )
            .into());
        }
        let overlay = luma_bytes_to_rgb_frame(&bytes, width, height, 0)?;
        return Ok(LoadedInput {
            raw_luma: std::sync::Arc::from(bytes),
            overlay,
            width,
            height,
        });
    }

    let image = image::open(path)?;
    let luma = image.to_luma8();
    let width = luma.width();
    let height = luma.height();
    let overlay = rgb_image_to_frame(&image.into_rgb8(), 0)?;
    Ok(LoadedInput {
        raw_luma: std::sync::Arc::from(luma.into_raw()),
        overlay,
        width,
        height,
    })
}

fn load_external_mask_for_label(
    mask_dir: &Path,
    label: &str,
    width: usize,
    height: usize,
) -> Result<LoadedExternalMask, Box<dyn Error>> {
    let path = find_external_mask_path(mask_dir, label)
        .ok_or_else(|| format!("no mask found for label {label} in {}", mask_dir.display()))?;
    let expected = width.saturating_mul(height);
    let bytes = if path
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("raw") || ext.eq_ignore_ascii_case("bin"))
    {
        let mut bytes = Vec::new();
        File::open(&path)?.read_to_end(&mut bytes)?;
        if bytes.len() != expected {
            return Err(format!(
                "mask byte count mismatch for {}: got {}, expected {} for {}x{}",
                path.display(),
                bytes.len(),
                expected,
                width,
                height
            )
            .into());
        }
        bytes
    } else {
        let mask = image::open(&path)
            .map_err(|err| format!("failed to load mask {}: {err}", path.display()))?
            .into_luma8();
        if mask.width() as usize != width || mask.height() as usize != height {
            return Err(format!(
                "mask dimensions do not match input for {label}: mask={}x{} input={}x{}",
                mask.width(),
                mask.height(),
                width,
                height
            )
            .into());
        }
        mask.into_raw()
    };
    Ok(LoadedExternalMask { path, bytes })
}

fn find_external_mask_path(mask_dir: &Path, label: &str) -> Option<PathBuf> {
    const EXTENSIONS: &[&str] = &["png", "pgm", "pnm", "jpg", "jpeg", "bmp", "raw", "bin"];
    for suffix in ["", "_solid"] {
        for extension in EXTENSIONS {
            let path = mask_dir.join(format!("{label}{suffix}.{extension}"));
            if path.is_file() {
                return Some(path);
            }
        }
    }
    None
}

fn external_cc_prep_profile_enabled() -> bool {
    std::env::var_os("EIDOS_EXTERNAL_CC_PREP_PROFILE").is_some_and(|value| {
        let value = value.to_string_lossy();
        value == "1" || value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes")
    })
}

fn external_cc_runs_from_mask(
    mask: &[u8],
    width: usize,
    height: usize,
) -> Result<(aruco::LiveFastedgeExternalCcRuns, ExternalCcPrepProfile), Box<dyn Error>> {
    if mask.len() != width.saturating_mul(height) {
        return Err("external mask byte count must match image dimensions".into());
    }
    if width > u16::MAX as usize || height > u16::MAX as usize {
        return Err("external mask dimensions exceed component run coordinate range".into());
    }

    let mut mask_runs = MaskRuns {
        runs: Vec::with_capacity(height.saturating_mul(width / 32 + 1)),
        row_offsets: Vec::with_capacity(height.saturating_add(1)),
        mask_pixels: 0,
    };
    let emit_start = Instant::now();
    emit_external_mask_runs(mask, width, height, &mut mask_runs);
    let emit_runs = emit_start.elapsed();

    let mut scratch = ExternalLabelScratch::new(width);
    let label_start = Instant::now();
    let external = label_external_mask_runs(&mask_runs, &mut scratch)?;
    let label_runs = label_start.elapsed();
    Ok((
        external,
        ExternalCcPrepProfile {
            emit_runs,
            label_runs,
        },
    ))
}

fn emit_external_mask_runs(mask: &[u8], width: usize, height: usize, dst: &mut MaskRuns) {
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

impl ExternalLabelScratch {
    fn new(width: usize) -> Self {
        Self {
            labeler: ComponentRunOnlineBoundsLabeler::new(ComponentRunOnlineLabelConfig {
                merge_gap: 0,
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
        }
    }
}

fn label_external_mask_runs(
    runs: &MaskRuns,
    scratch: &mut ExternalLabelScratch,
) -> Result<aruco::LiveFastedgeExternalCcRuns, Box<dyn Error>> {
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

    let mut external = aruco::LiveFastedgeExternalCcRuns {
        runs: Vec::with_capacity(runs.runs.len()),
        row_offsets: Vec::with_capacity(runs.row_offsets.len()),
        parent: Vec::new(),
        x0: Vec::new(),
        y0: Vec::new(),
        x1: Vec::new(),
        y1: Vec::new(),
        pixels: Vec::new(),
        mask_pixels: runs.mask_pixels,
    };

    for y in 0..runs.row_offsets.len().saturating_sub(1) {
        external.row_offsets.push(external.runs.len());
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
        external.runs.extend(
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
    external.row_offsets.push(external.runs.len());
    external.parent.extend_from_slice(&scratch.parent);
    external.x0.extend_from_slice(&scratch.x0);
    external.y0.extend_from_slice(&scratch.y0);
    external.x1.extend_from_slice(&scratch.x1);
    external.y1.extend_from_slice(&scratch.y1);
    external.pixels.extend_from_slice(&scratch.pixels);
    Ok(external)
}

fn luma_bytes_to_rgb_frame(
    bytes: &[u8],
    width: u32,
    height: u32,
    timestamp: u64,
) -> Result<FrameLease, EidosError> {
    let resolution = Resolution::new(width, height).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "image dimensions must be non-zero",
    })?;
    let format = MediaFormat::new(FourCc::RG24, resolution, ColorSpace::Srgb);
    let mut frame = FrameLease::allocate_host_owned(format, timestamp)?;
    let row_bytes = width as usize;
    {
        let mut rows = frame.visible_rows_mut(0)?;
        rows.for_each_row_mut(|y, mut row| {
            let src_start = y * row_bytes;
            let dst = row.data();
            for (x, value) in bytes[src_start..src_start + row_bytes]
                .iter()
                .copied()
                .enumerate()
            {
                let offset = x * 3;
                dst[offset] = value;
                dst[offset + 1] = value;
                dst[offset + 2] = value;
            }
        });
    }
    Ok(frame)
}

fn luma_bytes_to_r8_frame(
    bytes: &[u8],
    width: u32,
    height: u32,
    timestamp: u64,
) -> Result<FrameLease, EidosError> {
    let expected = width as usize * height as usize;
    if bytes.len() != expected {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "raw luma byte count must match image dimensions",
        });
    }
    let resolution = Resolution::new(width, height).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "image dimensions must be non-zero",
    })?;
    let format = MediaFormat::new(FourCc::R8, resolution, ColorSpace::Unknown);
    let mut frame = FrameLease::allocate_host_owned(format, timestamp)?;
    let row_bytes = width as usize;
    {
        let mut rows = frame.visible_rows_mut(0)?;
        rows.for_each_row_mut(|y, mut row| {
            let src_start = y * row_bytes;
            row.data()
                .copy_from_slice(&bytes[src_start..src_start + row_bytes]);
        });
    }
    Ok(frame)
}

fn rgb_image_to_frame(image: &RgbImage, timestamp: u64) -> Result<FrameLease, EidosError> {
    let resolution = Resolution::new(image.width(), image.height()).ok_or(
        EidosError::InvalidFrameDescriptor {
            reason: "image dimensions must be non-zero",
        },
    )?;
    let format = MediaFormat::new(FourCc::RG24, resolution, ColorSpace::Srgb);
    let mut frame = FrameLease::allocate_host_owned(format, timestamp)?;
    let row_bytes = image.width() as usize * 3;
    {
        let mut rows = frame.visible_rows_mut(0)?;
        rows.for_each_row_mut(|y, mut row| {
            let start = y * row_bytes;
            row.data()[..row_bytes].copy_from_slice(&image.as_raw()[start..start + row_bytes]);
        });
    }
    Ok(frame)
}

fn frame_to_rgb_image(frame: &FrameLease) -> Result<RgbImage, Box<dyn Error>> {
    let shape = frame.plane_shape(0)?;
    let width = shape.width;
    let height = shape.height;
    let mut image = RgbImage::new(width as u32, height as u32);
    let rows = frame.visible_rows(0)?;
    for (y, row) in rows.iter().take(height).enumerate() {
        let start = y * width * 3;
        image.as_mut()[start..start + width * 3].copy_from_slice(&row.data()[..width * 3]);
    }
    Ok(image)
}

fn write_detections_csv(
    path: &Path,
    detections: &aruco::ArucoDetections,
) -> Result<(), Box<dyn Error>> {
    let mut file = File::create(path)?;
    writeln!(
        file,
        "detection_index,id,rotation,hamming,x0,y0,x1,y1,x2,y2,x3,y3"
    )?;
    for (index, detection) in detections.items.iter().enumerate() {
        let c = detection.quad.corners;
        writeln!(
            file,
            "{},{},{},{},{},{},{},{},{},{},{},{}",
            index,
            detection.id,
            detection.rotation,
            detection.hamming_distance,
            c[0].x,
            c[0].y,
            c[1].x,
            c[1].y,
            c[2].x,
            c[2].y,
            c[3].x,
            c[3].y
        )?;
    }
    Ok(())
}

fn write_combined_detections(
    writer: &mut csv::Writer<File>,
    label: &str,
    detections: &aruco::ArucoDetections,
) -> Result<(), Box<dyn Error>> {
    for (index, detection) in detections.items.iter().enumerate() {
        let c = detection.quad.corners;
        writer.write_record([
            label.to_string(),
            index.to_string(),
            detection.id.to_string(),
            detection.rotation.to_string(),
            detection.hamming_distance.to_string(),
            c[0].x.to_string(),
            c[0].y.to_string(),
            c[1].x.to_string(),
            c[1].y.to_string(),
            c[2].x.to_string(),
            c[2].y.to_string(),
            c[3].x.to_string(),
            c[3].y.to_string(),
        ])?;
    }
    Ok(())
}

fn write_cell_features_8x8(
    writer: &mut csv::Writer<File>,
    label: &str,
    luma: &[u8],
    width: usize,
    height: usize,
    detections: &aruco::ArucoDetections,
    cc_runs: &[eidos::mask::ComponentRunRecord],
) -> Result<(), Box<dyn Error>> {
    let profile = SparseGateProfile {
        name: "cell_features_8x8",
        cell_width: 8,
        cell_height: 8,
        halo_cells: 0,
        kind: SparseGateKind::Range { min_range: 0 },
    };
    let cells_x = width.div_ceil(profile.cell_width);
    let cells_y = height.div_ceil(profile.cell_height);
    let all_stats = build_sparse_block_stats(luma, width, height, profile, cells_x, cells_y);
    let mut current_run_count = vec![0u16; cells_x.saturating_mul(cells_y)];
    let mut current_run_pixels = vec![0u32; cells_x.saturating_mul(cells_y)];
    accumulate_current_run_cells(
        cc_runs,
        cells_x,
        cells_y,
        profile.cell_width,
        profile.cell_height,
        width,
        height,
        &mut current_run_count,
        &mut current_run_pixels,
    );
    let bboxes = detections
        .items
        .iter()
        .map(|detection| {
            let mut min_x = i32::MAX;
            let mut min_y = i32::MAX;
            let mut max_x = i32::MIN;
            let mut max_y = i32::MIN;
            for corner in detection.quad.corners {
                min_x = min_x.min(corner.x);
                min_y = min_y.min(corner.y);
                max_x = max_x.max(corner.x);
                max_y = max_y.max(corner.y);
            }
            (min_x, min_y, max_x, max_y)
        })
        .collect::<Vec<_>>();

    for cy in 0..cells_y {
        for cx in 0..cells_x {
            let index = cy * cells_x + cx;
            let x0 = cx * profile.cell_width;
            let y0 = cy * profile.cell_height;
            let x1 = (x0 + profile.cell_width).min(width);
            let y1 = (y0 + profile.cell_height).min(height);
            let center_x = x0 + (x1.saturating_sub(x0) / 2);
            let center_y = y0 + (y1.saturating_sub(y0) / 2);
            let mut bbox_count = 0usize;
            let mut center_in_bbox = false;
            for &(min_x, min_y, max_x, max_y) in &bboxes {
                if rects_intersect_i32(
                    x0 as i32,
                    y0 as i32,
                    x1 as i32,
                    y1 as i32,
                    min_x,
                    min_y,
                    max_x.saturating_add(1),
                    max_y.saturating_add(1),
                ) {
                    bbox_count += 1;
                }
                if (center_x as i32) >= min_x
                    && (center_x as i32) <= max_x
                    && (center_y as i32) >= min_y
                    && (center_y as i32) <= max_y
                {
                    center_in_bbox = true;
                }
            }

            let mut corner_count = 0usize;
            for detection in &detections.items {
                for corner in detection.quad.corners {
                    if corner.x >= x0 as i32
                        && corner.x < x1 as i32
                        && corner.y >= y0 as i32
                        && corner.y < y1 as i32
                    {
                        corner_count += 1;
                    }
                }
            }
            let stats = all_stats[index];
            writer.write_record([
                label.to_string(),
                index.to_string(),
                cx.to_string(),
                cy.to_string(),
                x0.to_string(),
                y0.to_string(),
                x1.to_string(),
                y1.to_string(),
                stats.range.to_string(),
                stats.max.to_string(),
                stats.dark_mean5.to_string(),
                stats.bright_mean5.to_string(),
                stats.dark_mean8.to_string(),
                stats.bright_mean8.to_string(),
                stats.transition_max.to_string(),
                neighbor_range_count(&all_stats, cells_x, cells_y, cx, cy, 10).to_string(),
                neighbor_range_count(&all_stats, cells_x, cells_y, cx, cy, 14).to_string(),
                neighbor_range_count(&all_stats, cells_x, cells_y, cx, cy, 16).to_string(),
                neighbor_range_count(&all_stats, cells_x, cells_y, cx, cy, 20).to_string(),
                (current_run_count[index] > 0).to_string(),
                current_run_count[index].to_string(),
                current_run_pixels[index].to_string(),
                (bbox_count > 0).to_string(),
                center_in_bbox.to_string(),
                (corner_count > 0).to_string(),
                bbox_count.to_string(),
                corner_count.to_string(),
            ])?;
        }
    }
    Ok(())
}

fn accumulate_current_run_cells(
    runs: &[eidos::mask::ComponentRunRecord],
    cells_x: usize,
    cells_y: usize,
    cell_width: usize,
    cell_height: usize,
    width: usize,
    height: usize,
    run_count: &mut [u16],
    run_pixels: &mut [u32],
) {
    if cells_x == 0 || cells_y == 0 || cell_width == 0 || cell_height == 0 {
        return;
    }
    for run in runs.iter().copied() {
        let run_y = run.y as usize;
        let run_x0 = run.x0 as usize;
        let run_x1 = run.x1 as usize;
        if run_y >= height || run_x0 >= width || run_x0 >= run_x1 {
            continue;
        }
        let cy = (run_y / cell_height).min(cells_y - 1);
        let x0 = run_x0.min(width);
        let x1 = run_x1.min(width);
        if x0 >= x1 {
            continue;
        }
        let cx0 = (x0 / cell_width).min(cells_x - 1);
        let cx1 = ((x1 - 1) / cell_width).min(cells_x - 1);
        for cx in cx0..=cx1 {
            let cell_x0 = cx * cell_width;
            let cell_x1 = (cell_x0 + cell_width).min(width);
            let overlap = x1.min(cell_x1).saturating_sub(x0.max(cell_x0));
            if overlap == 0 {
                continue;
            }
            let index = cy * cells_x + cx;
            run_count[index] = run_count[index].saturating_add(1);
            run_pixels[index] = run_pixels[index].saturating_add(overlap as u32);
        }
    }
}

fn write_cc_run_mask_image(
    path: &Path,
    runs: &[eidos::mask::ComponentRunRecord],
    width: usize,
    height: usize,
) -> Result<(), Box<dyn Error>> {
    let mut image = RgbImage::new(width as u32, height as u32);
    for run in runs.iter().copied() {
        let y = run.y as usize;
        if y >= height {
            continue;
        }
        let x0 = (run.x0 as usize).min(width);
        let x1 = (run.x1 as usize).min(width);
        if x0 >= x1 {
            continue;
        }
        for x in x0..x1 {
            image.put_pixel(x as u32, y as u32, Rgb([255, 255, 255]));
        }
    }
    image.save(path)?;
    Ok(())
}

fn write_mask_injection_stage_sheet(
    args: MaskInjectionStageSheetArgs<'_>,
    path: &Path,
) -> Result<(), Box<dyn Error>> {
    let mut input = luma_bytes_to_rgb_image(args.input_luma, args.width, args.height)?;
    let mut mask = external_mask_to_rgb_image(args.external_mask, args.width, args.height)?;
    let mut cc = cc_runs_to_rgb_image(
        args.cc_runs,
        Some(args.component_parent),
        args.width,
        args.height,
    );
    let mut roi = cc.clone();
    let mut quads = luma_bytes_to_rgb_image(args.input_luma, args.width, args.height)?;
    let mut detections = luma_bytes_to_rgb_image(args.input_luma, args.width, args.height)?;

    darken_image(&mut quads, 2);
    darken_image(&mut detections, 2);
    draw_rois_on_image(&mut roi, args.rois, Rgb([0, 220, 120]));
    draw_quads_on_image(&mut quads, args.quads, Rgb([255, 220, 0]));
    draw_detections_on_image(&mut detections, args.detections);

    draw_text(
        &mut input,
        6,
        6,
        &format!("{} {}x{}", args.label, args.width, args.height),
        Rgb([255, 255, 255]),
        1,
    );
    draw_text(
        &mut mask,
        6,
        6,
        &format!(
            "{} px",
            args.external_mask
                .iter()
                .filter(|&&value| value != 0)
                .count()
        ),
        Rgb([255, 255, 255]),
        1,
    );
    draw_text(
        &mut cc,
        6,
        6,
        &format!("runs={}", args.cc_runs.len()),
        Rgb([255, 255, 255]),
        1,
    );
    draw_text(
        &mut roi,
        6,
        6,
        &format!("roi={}", args.rois.len()),
        Rgb([255, 255, 255]),
        1,
    );
    draw_text(
        &mut quads,
        6,
        6,
        &format!("quads={}", args.quads.items.len()),
        Rgb([255, 255, 255]),
        1,
    );
    draw_text(
        &mut detections,
        6,
        6,
        &format!("det={}", args.detections.items.len()),
        Rgb([255, 255, 255]),
        1,
    );

    let mask_name = args
        .mask_path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("mask");
    let columns = [
        add_label_bar(input, "input"),
        add_label_bar(mask, &format!("mask {mask_name}")),
        add_label_bar(cc, "cc"),
        add_label_bar(roi, "roi"),
        add_label_bar(quads, "quads"),
        add_label_bar(detections, "detections"),
    ];
    write_horizontal_stage_sheet(&columns, path)
}

fn build_detector_stage_sheet_row(
    args: DetectorStageSheetArgs<'_>,
) -> Result<RgbImage, Box<dyn Error>> {
    let mut input = luma_bytes_to_rgb_image(args.input_luma, args.width, args.height)?;
    let mut mask = cc_runs_to_binary_rgb_image(args.cc_runs, args.width, args.height);
    let mut cc = cc_runs_to_rgb_image(
        args.cc_runs,
        Some(args.component_parent),
        args.width,
        args.height,
    );
    let mut roi = cc.clone();
    let mut quads = luma_bytes_to_rgb_image(args.input_luma, args.width, args.height)?;
    let mut detections = luma_bytes_to_rgb_image(args.input_luma, args.width, args.height)?;

    darken_image(&mut quads, 2);
    darken_image(&mut detections, 2);
    draw_rois_on_image(&mut roi, args.rois, Rgb([0, 255, 120]));
    draw_quads_on_image(&mut quads, args.quads, Rgb([255, 220, 0]));
    draw_detections_on_image(&mut detections, args.detections);

    let mask_pixels = args
        .cc_runs
        .iter()
        .map(|run| usize::from(run.x1.saturating_sub(run.x0)))
        .sum::<usize>();
    draw_text(
        &mut input,
        6,
        6,
        &format!("{} {}x{}", args.label, args.width, args.height),
        Rgb([255, 255, 255]),
        1,
    );
    draw_text(
        &mut mask,
        6,
        6,
        &format!("runs={} px={mask_pixels}", args.cc_runs.len()),
        Rgb([255, 255, 255]),
        1,
    );
    draw_text(
        &mut cc,
        6,
        6,
        &format!("runs={}", args.cc_runs.len()),
        Rgb([255, 255, 255]),
        1,
    );
    draw_text(
        &mut roi,
        6,
        6,
        &format!("roi={}", args.rois.len()),
        Rgb([255, 255, 255]),
        1,
    );
    draw_text(
        &mut quads,
        6,
        6,
        &format!("quads={}", args.quads.items.len()),
        Rgb([255, 255, 255]),
        1,
    );
    draw_text(
        &mut detections,
        6,
        6,
        &format!("det={}", args.detections.items.len()),
        Rgb([255, 255, 255]),
        1,
    );

    let columns = [
        add_label_bar(input, "input"),
        add_label_bar(mask, "mask"),
        add_label_bar(cc, "cc"),
        add_label_bar(roi, "roi"),
        add_label_bar(quads, "quads"),
        add_label_bar(detections, "detections"),
    ];
    horizontal_stage_sheet_image(&columns)
}

fn build_decode_stage_sheet_row(
    args: DecodeStageSheetArgs<'_>,
) -> Result<RgbImage, Box<dyn Error>> {
    let debug = args.decode_debug_quads;
    let columns = [
        build_decode_input_panel(args)?,
        build_decode_quad_panel(args, args.quads, "roi quads", Rgb([255, 220, 0]))?,
        build_decode_quad_panel(args, debug.base, "base decode", Rgb([80, 180, 255]))?,
        build_decode_quad_panel(args, debug.base_extra, "base extra", Rgb([255, 120, 0]))?,
        build_decode_quad_panel(
            args,
            debug.lattice_rescue,
            "lattice rescue",
            Rgb([140, 220, 255]),
        )?,
        build_decode_quad_panel(
            args,
            debug.primary_core,
            "primary variants",
            Rgb([180, 120, 255]),
        )?,
        build_decode_quad_panel(args, debug.failed_local, "failed local", Rgb([255, 80, 80]))?,
        build_decode_quad_panel(
            args,
            debug.failed_extra_perspective,
            "extra perspective",
            Rgb([255, 80, 200]),
        )?,
        build_decode_quad_panel(args, debug.failed_fine, "failed fine", Rgb([255, 180, 80]))?,
        build_decode_quad_panel(
            args,
            debug.supplemental,
            "supplemental",
            Rgb([80, 255, 160]),
        )?,
        build_decode_detections_panel(args)?,
    ];
    horizontal_stage_sheet_image(&columns)
}

fn build_decode_input_panel(args: DecodeStageSheetArgs<'_>) -> Result<RgbImage, Box<dyn Error>> {
    let mut image = decode_panel_luma_image(args)?;
    draw_text(
        &mut image,
        6,
        6,
        &format!("{} {}x{}", args.label, args.width, args.height),
        Rgb([255, 255, 255]),
        1,
    );
    Ok(add_label_bar(image, "input"))
}

fn build_decode_quad_panel(
    args: DecodeStageSheetArgs<'_>,
    quads: &aruco::ArucoQuads,
    label: &str,
    color: Rgb<u8>,
) -> Result<RgbImage, Box<dyn Error>> {
    let mut image = decode_panel_luma_image(args)?;
    darken_image(&mut image, 2);
    draw_scaled_quads_on_image(&mut image, quads, args.width, args.height, color);
    let unique = exact_unique_quad_count(quads);
    draw_text(
        &mut image,
        6,
        6,
        &format!("n={} unique={unique}", quads.items.len()),
        Rgb([255, 255, 255]),
        1,
    );
    Ok(add_label_bar(image, label))
}

fn build_decode_detections_panel(
    args: DecodeStageSheetArgs<'_>,
) -> Result<RgbImage, Box<dyn Error>> {
    let mut image = decode_panel_luma_image(args)?;
    darken_image(&mut image, 2);
    draw_scaled_detections_on_image(&mut image, args.detections, args.width, args.height);
    draw_text(
        &mut image,
        6,
        6,
        &format!("det={}", args.detections.items.len()),
        Rgb([255, 255, 255]),
        1,
    );
    Ok(add_label_bar(image, "detections"))
}

fn decode_panel_luma_image(args: DecodeStageSheetArgs<'_>) -> Result<RgbImage, Box<dyn Error>> {
    const DECODE_PANEL_WIDTH: u32 = 420;
    let image = luma_bytes_to_rgb_image(args.input_luma, args.width, args.height)?;
    let panel_height =
        ((args.height as f32) * (DECODE_PANEL_WIDTH as f32 / args.width as f32)).round() as u32;
    Ok(imageops::resize(
        &image,
        DECODE_PANEL_WIDTH,
        panel_height.max(1),
        imageops::FilterType::Triangle,
    ))
}

fn draw_scaled_quads_on_image(
    image: &mut RgbImage,
    quads: &aruco::ArucoQuads,
    source_width: usize,
    source_height: usize,
    color: Rgb<u8>,
) {
    for quad in &quads.items {
        draw_quad_corners(
            image,
            scale_corners(
                quad.corners,
                image.width(),
                image.height(),
                source_width,
                source_height,
            ),
            color,
        );
    }
}

fn draw_scaled_detections_on_image(
    image: &mut RgbImage,
    detections: &aruco::ArucoDetections,
    source_width: usize,
    source_height: usize,
) {
    for detection in &detections.items {
        draw_quad_corners(
            image,
            scale_corners(
                detection.quad.corners,
                image.width(),
                image.height(),
                source_width,
                source_height,
            ),
            Rgb([0, 255, 120]),
        );
    }
}

fn scale_corners(
    corners: [aruco::PointI; 4],
    image_width: u32,
    image_height: u32,
    source_width: usize,
    source_height: usize,
) -> [aruco::PointI; 4] {
    corners.map(|point| aruco::PointI {
        x: ((point.x as f32) * (image_width as f32 / source_width.max(1) as f32)).round() as i32,
        y: ((point.y as f32) * (image_height as f32 / source_height.max(1) as f32)).round() as i32,
    })
}

fn exact_unique_quad_count(quads: &aruco::ArucoQuads) -> usize {
    let mut seen = std::collections::HashSet::with_capacity(quads.items.len());
    for quad in &quads.items {
        let key = quad.corners.map(|point| (point.x, point.y));
        seen.insert(key);
    }
    seen.len()
}

fn luma_bytes_to_rgb_image(
    bytes: &[u8],
    width: usize,
    height: usize,
) -> Result<RgbImage, Box<dyn Error>> {
    if bytes.len() != width.saturating_mul(height) {
        return Err("luma byte count must match image dimensions".into());
    }
    let mut image = RgbImage::new(width as u32, height as u32);
    for y in 0..height {
        for x in 0..width {
            let value = bytes[y * width + x];
            image.put_pixel(x as u32, y as u32, Rgb([value, value, value]));
        }
    }
    Ok(image)
}

fn external_mask_to_rgb_image(
    bytes: &[u8],
    width: usize,
    height: usize,
) -> Result<RgbImage, Box<dyn Error>> {
    if bytes.len() != width.saturating_mul(height) {
        return Err("mask byte count must match image dimensions".into());
    }
    let mut image = RgbImage::new(width as u32, height as u32);
    for y in 0..height {
        for x in 0..width {
            let value = if bytes[y * width + x] == 0 { 0 } else { 255 };
            image.put_pixel(x as u32, y as u32, Rgb([value, value, value]));
        }
    }
    Ok(image)
}

fn cc_runs_to_rgb_image(
    runs: &[eidos::mask::ComponentRunRecord],
    parent: Option<&[usize]>,
    width: usize,
    height: usize,
) -> RgbImage {
    let mut image = RgbImage::from_pixel(width as u32, height as u32, Rgb([0, 0, 0]));
    for run in runs.iter().copied() {
        let y = run.y as usize;
        if y >= height {
            continue;
        }
        let label = parent
            .and_then(|parent| {
                let label = run.label as usize;
                (label < parent.len()).then(|| component_root(parent, label) as u32)
            })
            .unwrap_or(u32::from(run.label));
        let color = component_color(label);
        let x0 = (run.x0 as usize).min(width);
        let x1 = (run.x1 as usize).min(width);
        for x in x0..x1 {
            image.put_pixel(x as u32, y as u32, color);
        }
    }
    image
}

fn cc_runs_to_binary_rgb_image(
    runs: &[eidos::mask::ComponentRunRecord],
    width: usize,
    height: usize,
) -> RgbImage {
    let mut image = RgbImage::from_pixel(width as u32, height as u32, Rgb([0, 0, 0]));
    for run in runs.iter().copied() {
        let y = run.y as usize;
        if y >= height {
            continue;
        }
        let x0 = (run.x0 as usize).min(width);
        let x1 = (run.x1 as usize).min(width);
        for x in x0..x1 {
            image.put_pixel(x as u32, y as u32, Rgb([255, 255, 255]));
        }
    }
    image
}

fn component_color(label: u32) -> Rgb<u8> {
    let mut value = label.wrapping_mul(0x45d9f3b);
    value ^= value >> 16;
    Rgb([
        80 + (value as u8 % 176),
        80 + ((value >> 8) as u8 % 176),
        80 + ((value >> 16) as u8 % 176),
    ])
}

fn darken_image(image: &mut RgbImage, divisor: u8) {
    for pixel in image.pixels_mut() {
        pixel.0[0] /= divisor;
        pixel.0[1] /= divisor;
        pixel.0[2] /= divisor;
    }
}

fn draw_rois_on_image(image: &mut RgbImage, rois: &[eidos::frame::FrameRoi], color: Rgb<u8>) {
    for roi in rois.iter().copied() {
        let x0 = roi.x as i32;
        let y0 = roi.y as i32;
        let x1 = roi.x.saturating_add(roi.width).saturating_sub(1) as i32;
        let y1 = roi.y.saturating_add(roi.height).saturating_sub(1) as i32;
        draw_rect_i32(image, x0, y0, x1, y1, color);
    }
}

fn draw_quads_on_image(image: &mut RgbImage, quads: &aruco::ArucoQuads, color: Rgb<u8>) {
    for quad in &quads.items {
        draw_quad_corners(image, quad.corners, color);
    }
}

fn draw_detections_on_image(image: &mut RgbImage, detections: &aruco::ArucoDetections) {
    let corner_colors = [
        Rgb([255, 60, 60]),
        Rgb([60, 255, 60]),
        Rgb([80, 140, 255]),
        Rgb([255, 255, 60]),
    ];
    for detection in &detections.items {
        draw_quad_corners(image, detection.quad.corners, Rgb([0, 255, 120]));
        for (index, corner) in detection.quad.corners.iter().enumerate() {
            draw_filled_square_i32(image, corner.x, corner.y, 2, corner_colors[index]);
        }
        let label_x = detection
            .quad
            .corners
            .iter()
            .map(|point| point.x)
            .min()
            .unwrap_or(0)
            .max(0) as u32;
        let label_y = detection
            .quad
            .corners
            .iter()
            .map(|point| point.y)
            .min()
            .unwrap_or(0)
            .max(0) as u32;
        draw_text(
            image,
            label_x,
            label_y,
            &detection.id.to_string(),
            Rgb([255, 255, 255]),
            1,
        );
    }
}

fn draw_quad_corners(image: &mut RgbImage, corners: [aruco::PointI; 4], color: Rgb<u8>) {
    for index in 0..4 {
        let a = corners[index];
        let b = corners[(index + 1) & 3];
        draw_line_i32(image, a.x, a.y, b.x, b.y, color);
    }
}

fn draw_rect_i32(image: &mut RgbImage, x0: i32, y0: i32, x1: i32, y1: i32, color: Rgb<u8>) {
    draw_line_i32(image, x0, y0, x1, y0, color);
    draw_line_i32(image, x1, y0, x1, y1, color);
    draw_line_i32(image, x1, y1, x0, y1, color);
    draw_line_i32(image, x0, y1, x0, y0, color);
}

fn draw_line_i32(image: &mut RgbImage, mut x0: i32, mut y0: i32, x1: i32, y1: i32, color: Rgb<u8>) {
    let dx = (x1 - x0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let dy = -(y1 - y0).abs();
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    loop {
        put_pixel_i32(image, x0, y0, color);
        if x0 == x1 && y0 == y1 {
            break;
        }
        let e2 = err.saturating_mul(2);
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
    }
}

fn draw_filled_square_i32(image: &mut RgbImage, x: i32, y: i32, radius: i32, color: Rgb<u8>) {
    for yy in y - radius..=y + radius {
        for xx in x - radius..=x + radius {
            put_pixel_i32(image, xx, yy, color);
        }
    }
}

fn put_pixel_i32(image: &mut RgbImage, x: i32, y: i32, color: Rgb<u8>) {
    if x >= 0 && y >= 0 && x < image.width() as i32 && y < image.height() as i32 {
        image.put_pixel(x as u32, y as u32, color);
    }
}

fn write_horizontal_stage_sheet(images: &[RgbImage], path: &Path) -> Result<(), Box<dyn Error>> {
    let sheet = horizontal_stage_sheet_image(images)?;
    sheet.save(path)?;
    Ok(())
}

fn horizontal_stage_sheet_image(images: &[RgbImage]) -> Result<RgbImage, Box<dyn Error>> {
    if images.is_empty() {
        return Err("stage sheet requires at least one image".into());
    }
    let gap = 4u32;
    let width = images
        .iter()
        .map(RgbImage::width)
        .sum::<u32>()
        .saturating_add(gap.saturating_mul(images.len().saturating_sub(1) as u32));
    let height = images.iter().map(RgbImage::height).max().unwrap_or(1);
    let mut sheet = RgbImage::from_pixel(width, height, Rgb([20, 20, 20]));
    let mut x = 0u32;
    for image in images {
        imageops::replace(&mut sheet, image, x as i64, 0);
        x = x.saturating_add(image.width()).saturating_add(gap);
    }
    Ok(sheet)
}

fn rects_intersect_i32(
    ax0: i32,
    ay0: i32,
    ax1: i32,
    ay1: i32,
    bx0: i32,
    by0: i32,
    bx1: i32,
    by1: i32,
) -> bool {
    ax0 < bx1 && bx0 < ax1 && ay0 < by1 && by0 < ay1
}

fn frame_roi_union_area(rois: &[eidos::frame::FrameRoi], width: u32, height: u32) -> usize {
    let width = width as usize;
    let height = height as usize;
    if rois.is_empty() || width == 0 || height == 0 {
        return 0;
    }
    let mut boxes = Vec::<(usize, usize, usize, usize)>::with_capacity(rois.len());
    let mut y_edges = Vec::<usize>::with_capacity(rois.len().saturating_mul(2));
    for roi in rois.iter().copied() {
        let x0 = (roi.x as usize).min(width);
        let y0 = (roi.y as usize).min(height);
        let x1 = (roi.x as usize)
            .saturating_add(roi.width as usize)
            .min(width);
        let y1 = (roi.y as usize)
            .saturating_add(roi.height as usize)
            .min(height);
        if x0 >= x1 || y0 >= y1 {
            continue;
        }
        boxes.push((x0, y0, x1, y1));
        y_edges.push(y0);
        y_edges.push(y1);
    }
    if boxes.is_empty() {
        return 0;
    }
    y_edges.sort_unstable();
    y_edges.dedup();
    let mut intervals = Vec::<(usize, usize)>::with_capacity(boxes.len());
    let mut area = 0usize;
    for y_pair in y_edges.windows(2) {
        let y0 = y_pair[0];
        let y1 = y_pair[1];
        if y0 >= y1 {
            continue;
        }
        intervals.clear();
        for &(x0, box_y0, x1, box_y1) in &boxes {
            if box_y0 < y1 && y0 < box_y1 {
                intervals.push((x0, x1));
            }
        }
        if intervals.is_empty() {
            continue;
        }
        intervals.sort_unstable();
        let mut covered = 0usize;
        let mut current = intervals[0];
        for interval in intervals.iter().copied().skip(1) {
            if interval.0 <= current.1 {
                current.1 = current.1.max(interval.1);
            } else {
                covered = covered.saturating_add(current.1.saturating_sub(current.0));
                current = interval;
            }
        }
        covered = covered.saturating_add(current.1.saturating_sub(current.0));
        area = area.saturating_add(covered.saturating_mul(y1.saturating_sub(y0)));
    }
    area
}

fn neighbor_range_count(
    stats: &[SparseBlockStats],
    cells_x: usize,
    cells_y: usize,
    cx: usize,
    cy: usize,
    min_range: u8,
) -> usize {
    let y0 = cy.saturating_sub(1);
    let y1 = (cy + 2).min(cells_y);
    let x0 = cx.saturating_sub(1);
    let x1 = (cx + 2).min(cells_x);
    let mut count = 0usize;
    for yy in y0..y1 {
        for xx in x0..x1 {
            if yy == cy && xx == cx {
                continue;
            }
            if stats[yy * cells_x + xx].range >= min_range {
                count += 1;
            }
        }
    }
    count
}

fn write_candidate_features(
    writer: &mut csv::Writer<File>,
    label: &str,
    frame: &FrameLease,
    dictionary_kind: aruco::ArucoDictionaryKind,
    quads: &aruco::ArucoQuads,
    quad_sources: &[u8],
    detections: &aruco::ArucoDetections,
    frame_width: i32,
    frame_height: i32,
) -> Result<(), Box<dyn Error>> {
    let dictionary = aruco::dictionary(dictionary_kind);
    let mut decoder = aruco::QuadDetectionDecoder::new(dictionary, dictionary.max_correction_bits);
    let mut single_quad = aruco::ArucoQuads {
        items: Vec::with_capacity(1),
    };
    let mut decoded = aruco::ArucoDetections::default();
    for (candidate_index, quad) in quads.items.iter().copied().enumerate() {
        let features = quad_features(quad, frame_width, frame_height);
        let accepted = best_detection_overlap(quad, detections);
        single_quad.items.clear();
        single_quad.items.push(quad);
        decoder.apply_into(
            aruco::DecodeQuadsArgs {
                frame,
                quads: &single_quad,
            },
            &mut decoded,
        )?;
        let direct_decode = decoded.items.first().copied();
        writer.write_record([
            label.to_string(),
            candidate_index.to_string(),
            quad_sources
                .get(candidate_index)
                .copied()
                .unwrap_or(0)
                .to_string(),
            accepted.is_some().to_string(),
            accepted
                .map(|(detection, _)| detection.id.to_string())
                .unwrap_or_default(),
            accepted
                .map(|(_, iou)| iou.to_string())
                .unwrap_or_else(|| "0".to_string()),
            direct_decode.is_some().to_string(),
            direct_decode
                .map(|detection| detection.id.to_string())
                .unwrap_or_default(),
            direct_decode
                .map(|detection| detection.rotation.to_string())
                .unwrap_or_default(),
            direct_decode
                .map(|detection| detection.hamming_distance.to_string())
                .unwrap_or_default(),
            features.cx_x100.to_string(),
            features.cy_x100.to_string(),
            features.area_x2_abs.to_string(),
            features.bbox_x0.to_string(),
            features.bbox_y0.to_string(),
            features.bbox_x1.to_string(),
            features.bbox_y1.to_string(),
            features.bbox_w.to_string(),
            features.bbox_h.to_string(),
            features.bbox_area.to_string(),
            features.fill_x1000.to_string(),
            features.aspect_x100.to_string(),
            features.side_min_x100.to_string(),
            features.side_max_x100.to_string(),
            features.side_ratio_x100.to_string(),
            features.diag_ratio_x100.to_string(),
            features.edge_min_x100.to_string(),
            features.edge_max_x100.to_string(),
            features.touches_frame.to_string(),
        ])?;
    }
    Ok(())
}

fn write_decode_debug_quads(
    writer: &mut csv::Writer<File>,
    label: &str,
    quads: &aruco::ArucoQuads,
    debug: &aruco::LiveDecodeDebugQuads<'_>,
    detections: &aruco::ArucoDetections,
    frame_width: i32,
    frame_height: i32,
) -> Result<(), Box<dyn Error>> {
    write_decode_debug_quad_rows(
        writer,
        label,
        "roi_quads",
        quads.items.iter().copied().map(|quad| (quad, None)),
        frame_width,
        frame_height,
    )?;
    write_decode_debug_quad_rows(
        writer,
        label,
        "base",
        debug.base.items.iter().copied().map(|quad| (quad, None)),
        frame_width,
        frame_height,
    )?;
    write_decode_debug_quad_rows(
        writer,
        label,
        "base_extra",
        debug
            .base_extra
            .items
            .iter()
            .copied()
            .map(|quad| (quad, None)),
        frame_width,
        frame_height,
    )?;
    write_decode_debug_quad_rows(
        writer,
        label,
        "lattice_rescue",
        debug
            .lattice_rescue
            .items
            .iter()
            .copied()
            .map(|quad| (quad, None)),
        frame_width,
        frame_height,
    )?;
    write_decode_debug_quad_rows(
        writer,
        label,
        "primary_core",
        debug
            .primary_core
            .items
            .iter()
            .copied()
            .map(|quad| (quad, None)),
        frame_width,
        frame_height,
    )?;
    write_decode_debug_quad_rows(
        writer,
        label,
        "failed_local",
        debug
            .failed_local
            .items
            .iter()
            .copied()
            .map(|quad| (quad, None)),
        frame_width,
        frame_height,
    )?;
    write_decode_debug_quad_rows(
        writer,
        label,
        "failed_extra_perspective",
        debug
            .failed_extra_perspective
            .items
            .iter()
            .copied()
            .map(|quad| (quad, None)),
        frame_width,
        frame_height,
    )?;
    write_decode_debug_quad_rows(
        writer,
        label,
        "failed_fine",
        debug
            .failed_fine
            .items
            .iter()
            .copied()
            .map(|quad| (quad, None)),
        frame_width,
        frame_height,
    )?;
    write_decode_debug_quad_rows(
        writer,
        label,
        "supplemental",
        debug
            .supplemental
            .items
            .iter()
            .copied()
            .map(|quad| (quad, None)),
        frame_width,
        frame_height,
    )?;
    write_decode_debug_quad_rows(
        writer,
        label,
        "pre_final_detections",
        debug
            .pre_final_detections
            .items
            .iter()
            .copied()
            .map(|detection| {
                (
                    detection.quad,
                    Some((detection.id, detection.rotation, detection.hamming_distance)),
                )
            }),
        frame_width,
        frame_height,
    )?;
    write_decode_debug_quad_rows(
        writer,
        label,
        "detections",
        detections.items.iter().copied().map(|detection| {
            (
                detection.quad,
                Some((detection.id, detection.rotation, detection.hamming_distance)),
            )
        }),
        frame_width,
        frame_height,
    )
}

fn write_decode_debug_quad_rows<I>(
    writer: &mut csv::Writer<File>,
    label: &str,
    pass: &str,
    quads: I,
    frame_width: i32,
    frame_height: i32,
) -> Result<(), Box<dyn Error>>
where
    I: IntoIterator<Item = (aruco::ArucoQuad, Option<(u32, u8, u8)>)>,
{
    for (quad_index, (quad, detection)) in quads.into_iter().enumerate() {
        let features = quad_features(quad, frame_width, frame_height);
        let (detection_id, detection_rotation, detection_hamming) = detection
            .map(|(id, rotation, hamming)| {
                (id.to_string(), rotation.to_string(), hamming.to_string())
            })
            .unwrap_or_else(|| (String::new(), String::new(), String::new()));
        writer.write_record([
            label.to_string(),
            pass.to_string(),
            quad_index.to_string(),
            detection_id,
            detection_rotation,
            detection_hamming,
            quad.corners[0].x.to_string(),
            quad.corners[0].y.to_string(),
            quad.corners[1].x.to_string(),
            quad.corners[1].y.to_string(),
            quad.corners[2].x.to_string(),
            quad.corners[2].y.to_string(),
            quad.corners[3].x.to_string(),
            quad.corners[3].y.to_string(),
            features.cx_x100.to_string(),
            features.cy_x100.to_string(),
            features.area_x2_abs.to_string(),
            features.bbox_x0.to_string(),
            features.bbox_y0.to_string(),
            features.bbox_x1.to_string(),
            features.bbox_y1.to_string(),
            features.bbox_w.to_string(),
            features.bbox_h.to_string(),
            features.fill_x1000.to_string(),
            features.side_min_x100.to_string(),
            features.side_max_x100.to_string(),
            features.side_ratio_x100.to_string(),
            features.touches_frame.to_string(),
        ])?;
    }
    Ok(())
}

fn write_roi_features(
    writer: &mut csv::Writer<File>,
    label: &str,
    rois: &[eidos::frame::FrameRoi],
    detections: &aruco::ArucoDetections,
    frame_width: i32,
    frame_height: i32,
) -> Result<(), Box<dyn Error>> {
    let frame_area = i64::from(frame_width.max(0))
        .saturating_mul(i64::from(frame_height.max(0)))
        .max(1);
    for (roi_index, roi) in rois.iter().copied().enumerate() {
        let x0 = roi.x as i32;
        let y0 = roi.y as i32;
        let x1 = x0.saturating_add(roi.width as i32);
        let y1 = y0.saturating_add(roi.height as i32);
        let w = x1.saturating_sub(x0).max(0);
        let h = y1.saturating_sub(y0).max(0);
        let area = i64::from(w).saturating_mul(i64::from(h));
        let min_dim = i64::from(w.min(h)).max(1);
        let max_dim = i64::from(w.max(h));
        let covered_detection_count = detections
            .items
            .iter()
            .copied()
            .filter(|detection| roi_detection_overlap_x1000(x0, y0, x1, y1, detection.quad) >= 500)
            .count();
        writer.write_record([
            label.to_string(),
            roi_index.to_string(),
            (covered_detection_count > 0).to_string(),
            covered_detection_count.to_string(),
            x0.to_string(),
            y0.to_string(),
            x1.to_string(),
            y1.to_string(),
            w.to_string(),
            h.to_string(),
            area.to_string(),
            (area.saturating_mul(10_000) / frame_area).to_string(),
            (max_dim.saturating_mul(100) / min_dim).to_string(),
            (x0 <= 0 || y0 <= 0 || x1 >= frame_width || y1 >= frame_height).to_string(),
        ])?;
    }
    Ok(())
}

fn write_component_features(
    writer: &mut csv::Writer<File>,
    label: &str,
    components: &aruco::LiveFastedgeComponents<'_>,
    runs: &[eidos::mask::ComponentRunRecord],
    detections: &aruco::ArucoDetections,
    frame_width: i32,
    frame_height: i32,
) -> Result<(), Box<dyn Error>> {
    let label_count = components
        .parent
        .len()
        .min(components.x0.len())
        .min(components.y0.len())
        .min(components.x1.len())
        .min(components.y1.len())
        .min(components.pixels.len());
    let mut run_count = vec![0usize; label_count];
    let mut run_pixels = vec![0usize; label_count];
    for run in runs.iter().copied() {
        let root = component_root(components.parent, run.label as usize);
        if root >= label_count {
            continue;
        }
        run_count[root] = run_count[root].saturating_add(1);
        run_pixels[root] =
            run_pixels[root].saturating_add((run.x1 as usize).saturating_sub(run.x0 as usize));
    }

    let mut touched = vec![false; label_count];
    for root in components.touched_roots.iter().copied() {
        if root < label_count {
            touched[root] = true;
        }
    }

    let mut is_root = vec![false; label_count];
    for label_index in 0..label_count {
        let root = component_root(components.parent, label_index);
        if root < label_count {
            is_root[root] = true;
        }
    }

    for root in 0..label_count {
        if !is_root[root] {
            continue;
        }
        let x0 = components.x0[root].min(frame_width.max(0) as usize) as i32;
        let y0 = components.y0[root].min(frame_height.max(0) as usize) as i32;
        let x1 = components.x1[root].min(frame_width.max(0) as usize) as i32;
        let y1 = components.y1[root].min(frame_height.max(0) as usize) as i32;
        let w = x1.saturating_sub(x0).max(0);
        let h = y1.saturating_sub(y0).max(0);
        let bbox_area = i64::from(w).saturating_mul(i64::from(h));
        if bbox_area == 0 && components.pixels[root] == 0 && run_count[root] == 0 {
            continue;
        }
        let pixels = components.pixels[root];
        let fill_x1000 = if bbox_area > 0 {
            ((pixels as i64).saturating_mul(1000) / bbox_area).clamp(0, i64::MAX) as usize
        } else {
            0
        };
        let min_dim = i64::from(w.min(h)).max(1);
        let aspect_x100 = (i64::from(w.max(h)).saturating_mul(100) / min_dim) as usize;
        let touches_frame = x0 <= 0 || y0 <= 0 || x1 >= frame_width || y1 >= frame_height;
        let grid8_x0 = (x0.max(0) as usize) / 8;
        let grid8_y0 = (y0.max(0) as usize) / 8;
        let grid8_x1 = (x1.max(0) as usize).div_ceil(8);
        let grid8_y1 = (y1.max(0) as usize).div_ceil(8);
        let grid8_w = grid8_x1.saturating_sub(grid8_x0);
        let grid8_h = grid8_y1.saturating_sub(grid8_y0);
        let grid8_cells = grid8_w.saturating_mul(grid8_h);
        let grid8_capacity = grid8_cells.saturating_mul(64).max(1);
        let grid8_fill_x1000 = pixels.saturating_mul(1000) / grid8_capacity;
        let grid8_run_density_x1000 = if grid8_cells == 0 {
            0
        } else {
            run_count[root].saturating_mul(1000) / grid8_cells
        };
        let run_pixels_per_run_x100 = if run_count[root] == 0 {
            0
        } else {
            run_pixels[root].saturating_mul(100) / run_count[root]
        };
        let mut covered_detection_count = 0usize;
        let mut corner_count = 0usize;
        for detection in &detections.items {
            let mut dx0 = i32::MAX;
            let mut dy0 = i32::MAX;
            let mut dx1 = i32::MIN;
            let mut dy1 = i32::MIN;
            for corner in detection.quad.corners {
                dx0 = dx0.min(corner.x);
                dy0 = dy0.min(corner.y);
                dx1 = dx1.max(corner.x);
                dy1 = dy1.max(corner.y);
                if corner.x >= x0 && corner.x < x1 && corner.y >= y0 && corner.y < y1 {
                    corner_count += 1;
                }
            }
            if rects_intersect_i32(
                x0,
                y0,
                x1,
                y1,
                dx0,
                dy0,
                dx1.saturating_add(1),
                dy1.saturating_add(1),
            ) {
                covered_detection_count += 1;
            }
        }
        writer.write_record([
            label.to_string(),
            root.to_string(),
            touched[root].to_string(),
            (covered_detection_count > 0).to_string(),
            covered_detection_count.to_string(),
            (corner_count > 0).to_string(),
            corner_count.to_string(),
            x0.to_string(),
            y0.to_string(),
            x1.to_string(),
            y1.to_string(),
            w.to_string(),
            h.to_string(),
            bbox_area.to_string(),
            pixels.to_string(),
            fill_x1000.to_string(),
            aspect_x100.to_string(),
            touches_frame.to_string(),
            run_count[root].to_string(),
            run_pixels[root].to_string(),
            grid8_x0.to_string(),
            grid8_y0.to_string(),
            grid8_x1.to_string(),
            grid8_y1.to_string(),
            grid8_w.to_string(),
            grid8_h.to_string(),
            grid8_cells.to_string(),
            grid8_fill_x1000.to_string(),
            grid8_run_density_x1000.to_string(),
            run_pixels_per_run_x100.to_string(),
        ])?;
    }
    Ok(())
}

fn component_root(parent: &[usize], mut label: usize) -> usize {
    if label >= parent.len() {
        return label;
    }
    let mut guard = 0usize;
    while parent[label] != label && parent[label] < parent.len() && guard < parent.len() {
        label = parent[label];
        guard += 1;
    }
    label
}

#[derive(Clone, Copy, Debug)]
struct CandidateQuadFeatures {
    cx_x100: i64,
    cy_x100: i64,
    area_x2_abs: i64,
    bbox_x0: i32,
    bbox_y0: i32,
    bbox_x1: i32,
    bbox_y1: i32,
    bbox_w: i32,
    bbox_h: i32,
    bbox_area: i64,
    fill_x1000: i64,
    aspect_x100: i64,
    side_min_x100: i64,
    side_max_x100: i64,
    side_ratio_x100: i64,
    diag_ratio_x100: i64,
    edge_min_x100: i64,
    edge_max_x100: i64,
    touches_frame: bool,
}

fn quad_features(
    quad: aruco::ArucoQuad,
    frame_width: i32,
    frame_height: i32,
) -> CandidateQuadFeatures {
    let (bbox_x0, bbox_y0, bbox_x1, bbox_y1) = quad_bbox(quad);
    let bbox_w = bbox_x1.saturating_sub(bbox_x0).max(0);
    let bbox_h = bbox_y1.saturating_sub(bbox_y0).max(0);
    let bbox_area = i64::from(bbox_w).saturating_mul(i64::from(bbox_h)).max(1);
    let area_x2_abs = quad_area_x2(quad).abs();
    let fill_x1000 = area_x2_abs.saturating_mul(500) / bbox_area;
    let min_dim = i64::from(bbox_w.min(bbox_h)).max(1);
    let max_dim = i64::from(bbox_w.max(bbox_h));
    let aspect_x100 = max_dim.saturating_mul(100) / min_dim;
    let side_lengths = quad_side_lengths_x100(quad);
    let side_min_x100 = side_lengths.iter().copied().min().unwrap_or(0);
    let side_max_x100 = side_lengths.iter().copied().max().unwrap_or(0);
    let side_ratio_x100 = if side_min_x100 > 0 {
        side_max_x100.saturating_mul(100) / side_min_x100
    } else {
        0
    };
    let diag0 = point_distance_x100(quad.corners[0], quad.corners[2]);
    let diag1 = point_distance_x100(quad.corners[1], quad.corners[3]);
    let diag_min = diag0.min(diag1);
    let diag_ratio_x100 = if diag_min > 0 {
        diag0.max(diag1).saturating_mul(100) / diag_min
    } else {
        0
    };
    let edge_min_x100 = distance_to_frame_edge_x100(quad, frame_width, frame_height, true);
    let edge_max_x100 = distance_to_frame_edge_x100(quad, frame_width, frame_height, false);
    CandidateQuadFeatures {
        cx_x100: quad
            .corners
            .iter()
            .map(|point| i64::from(point.x))
            .sum::<i64>()
            * 25,
        cy_x100: quad
            .corners
            .iter()
            .map(|point| i64::from(point.y))
            .sum::<i64>()
            * 25,
        area_x2_abs,
        bbox_x0,
        bbox_y0,
        bbox_x1,
        bbox_y1,
        bbox_w,
        bbox_h,
        bbox_area,
        fill_x1000,
        aspect_x100,
        side_min_x100,
        side_max_x100,
        side_ratio_x100,
        diag_ratio_x100,
        edge_min_x100,
        edge_max_x100,
        touches_frame: bbox_x0 <= 0
            || bbox_y0 <= 0
            || bbox_x1 >= frame_width
            || bbox_y1 >= frame_height,
    }
}

fn best_detection_overlap(
    quad: aruco::ArucoQuad,
    detections: &aruco::ArucoDetections,
) -> Option<(aruco::ArucoDetection2d, i64)> {
    let mut best = None;
    for detection in detections.items.iter().copied() {
        let iou = quad_bbox_iou_x1000(quad, detection.quad);
        if iou >= 450 && best.is_none_or(|(_, best_iou)| iou > best_iou) {
            best = Some((detection, iou));
        }
    }
    best
}

fn quad_bbox(quad: aruco::ArucoQuad) -> (i32, i32, i32, i32) {
    let mut x0 = i32::MAX;
    let mut y0 = i32::MAX;
    let mut x1 = i32::MIN;
    let mut y1 = i32::MIN;
    for point in quad.corners {
        x0 = x0.min(point.x);
        y0 = y0.min(point.y);
        x1 = x1.max(point.x);
        y1 = y1.max(point.y);
    }
    (x0, y0, x1, y1)
}

fn quad_area_x2(quad: aruco::ArucoQuad) -> i64 {
    let mut sum = 0i64;
    for index in 0..4 {
        let a = quad.corners[index];
        let b = quad.corners[(index + 1) & 3];
        sum += i64::from(a.x) * i64::from(b.y) - i64::from(b.x) * i64::from(a.y);
    }
    sum
}

fn quad_side_lengths_x100(quad: aruco::ArucoQuad) -> [i64; 4] {
    [
        point_distance_x100(quad.corners[0], quad.corners[1]),
        point_distance_x100(quad.corners[1], quad.corners[2]),
        point_distance_x100(quad.corners[2], quad.corners[3]),
        point_distance_x100(quad.corners[3], quad.corners[0]),
    ]
}

fn point_distance_x100(a: aruco::PointI, b: aruco::PointI) -> i64 {
    let dx = f64::from(a.x - b.x);
    let dy = f64::from(a.y - b.y);
    ((dx * dx + dy * dy).sqrt() * 100.0).round() as i64
}

fn distance_to_frame_edge_x100(
    quad: aruco::ArucoQuad,
    frame_width: i32,
    frame_height: i32,
    minimum: bool,
) -> i64 {
    let mut best = if minimum { i32::MAX } else { i32::MIN };
    for point in quad.corners {
        let distance = point
            .x
            .min(point.y)
            .min(frame_width.saturating_sub(1).saturating_sub(point.x))
            .min(frame_height.saturating_sub(1).saturating_sub(point.y));
        if minimum {
            best = best.min(distance);
        } else {
            best = best.max(distance);
        }
    }
    i64::from(best) * 100
}

fn quad_bbox_iou_x1000(a: aruco::ArucoQuad, b: aruco::ArucoQuad) -> i64 {
    let (ax0, ay0, ax1, ay1) = quad_bbox(a);
    let (bx0, by0, bx1, by1) = quad_bbox(b);
    let ix0 = ax0.max(bx0);
    let iy0 = ay0.max(by0);
    let ix1 = ax1.min(bx1);
    let iy1 = ay1.min(by1);
    let iw = ix1.saturating_sub(ix0).max(0);
    let ih = iy1.saturating_sub(iy0).max(0);
    let intersection = i64::from(iw).saturating_mul(i64::from(ih));
    if intersection == 0 {
        return 0;
    }
    let area_a = i64::from(ax1.saturating_sub(ax0).max(0))
        .saturating_mul(i64::from(ay1.saturating_sub(ay0).max(0)));
    let area_b = i64::from(bx1.saturating_sub(bx0).max(0))
        .saturating_mul(i64::from(by1.saturating_sub(by0).max(0)));
    let union = area_a.saturating_add(area_b).saturating_sub(intersection);
    if union <= 0 {
        0
    } else {
        intersection.saturating_mul(1000) / union
    }
}

fn roi_detection_overlap_x1000(
    rx0: i32,
    ry0: i32,
    rx1: i32,
    ry1: i32,
    detection_quad: aruco::ArucoQuad,
) -> i64 {
    let (dx0, dy0, dx1, dy1) = quad_bbox(detection_quad);
    let ix0 = rx0.max(dx0);
    let iy0 = ry0.max(dy0);
    let ix1 = rx1.min(dx1);
    let iy1 = ry1.min(dy1);
    let iw = ix1.saturating_sub(ix0).max(0);
    let ih = iy1.saturating_sub(iy0).max(0);
    let intersection = i64::from(iw).saturating_mul(i64::from(ih));
    let detection_area = i64::from(dx1.saturating_sub(dx0).max(0))
        .saturating_mul(i64::from(dy1.saturating_sub(dy0).max(0)))
        .max(1);
    intersection.saturating_mul(1000) / detection_area
}

fn draw_detections(
    frame: &mut FrameLease,
    detections: &aruco::ArucoDetections,
) -> Result<(), Box<dyn Error>> {
    let mut detection_drawer = DetectionDrawer::new(Rgba8::GREEN, DrawConfig::default());
    detection_drawer.apply(DetectionDrawArgs { frame, detections })?;
    let mut primitives = Vec::new();
    let colors = [
        Rgba8::RED,
        Rgba8::GREEN,
        Rgba8::BLUE,
        Rgba8 {
            r: 255,
            g: 255,
            b: 0,
            a: 255,
        },
    ];
    for detection in &detections.items {
        for (index, corner) in detection.quad.corners.iter().enumerate() {
            primitives.push(DrawPrimitive::Circle {
                center: *corner,
                radius: 3,
                color: colors[index],
                filled: true,
            });
        }
    }
    eidos::draw::PrimitiveDrawer::default().apply(DrawArgs {
        frame,
        primitives: &primitives,
    })?;
    Ok(())
}

fn write_summary_csv(path: &Path, records: &[RunRecord]) -> Result<(), Box<dyn Error>> {
    let mut writer = csv::Writer::from_path(path)?;
    writer.write_record([
        "label",
        "input",
        "width",
        "height",
        "detections",
        "detect_us",
        "internal_total_us",
        "source_setup_us",
        "mask_prep_us",
        "mask_cell_stats_us",
        "mask_grid_build_us",
        "mask_regular_grid_us",
        "mask_shifted_grid_us",
        "mask_emit_us",
        "mask_prep_unaccounted_us",
        "ccl_roi_select_us",
        "prepare_trace_rois_us",
        "emit_trace_cc_runs_us",
        "materialize_compact_runs_us",
        "roi_quads_us",
        "trace_compact_quads_us",
        "append_hull_dp_quads_us",
        "append_boundary_extrema_quads_us",
        "trace_publish_us",
        "trace_publish_select_us",
        "trace_publish_row_emit_us",
        "trace_publish_row_label_us",
        "trace_publish_top_us",
        "trace_publish_bottom_us",
        "trace_publish_top_select_us",
        "trace_publish_bottom_select_us",
        "trace_publish_top_row_emit_us",
        "trace_publish_bottom_row_emit_us",
        "trace_publish_top_row_label_us",
        "trace_publish_bottom_row_label_us",
        "trace_slab_clear_us",
        "trace_slab_cell_fill_us",
        "trace_slab_bit_read_us",
        "trace_slab_run_push_us",
        "trace_slab_profile_us",
        "trace_slab_cell_fill_unaccounted_us",
        "trace_slab_scan_us",
        "trace_top_slab_clear_us",
        "trace_bottom_slab_clear_us",
        "trace_top_slab_cell_fill_us",
        "trace_bottom_slab_cell_fill_us",
        "trace_top_slab_bit_read_us",
        "trace_bottom_slab_bit_read_us",
        "trace_top_slab_run_push_us",
        "trace_bottom_slab_run_push_us",
        "trace_top_slab_profile_us",
        "trace_bottom_slab_profile_us",
        "trace_top_slab_cell_fill_unaccounted_us",
        "trace_bottom_slab_cell_fill_unaccounted_us",
        "trace_top_slab_scan_us",
        "trace_bottom_slab_scan_us",
        "trace_publish_top_unaccounted_us",
        "trace_publish_bottom_unaccounted_us",
        "trace_publish_unaccounted_us",
        "trace_join_us",
        "trace_workspace_prepare_us",
        "trace_relabel_us",
        "trace_root_chain_us",
        "trace_post_compact_us",
        "trace_ready_finalize_us",
        "trace_prebuild_us",
        "selective_trace_predecode_us",
        "prepare_variant_source_us",
        "predecode_edge_refine_us",
        "roi_accounted_children_us",
        "roi_unaccounted_us",
        "decode_post_us",
        "quad_dedup_us",
        "build_primary_variants_us",
        "decode_base_us",
        "decode_base_primary_us",
        "decode_base_extra_select_us",
        "decode_base_extra_us",
        "decode_base_extra_publish_us",
        "filter_primary_variants_us",
        "pregate_primary_variants_us",
        "decode_primary_variants_us",
        "decode_primary_core_us",
        "failed_local_filter_build_us",
        "failed_local_initial_filter_us",
        "failed_local_edge_refine_build_us",
        "failed_local_split_build_us",
        "failed_local_transform_build_us",
        "failed_local_refilter_us",
        "failed_local_decode_us",
        "failed_extra_perspective_build_us",
        "failed_extra_perspective_decode_us",
        "failed_fine_filter_build_us",
        "failed_fine_decode_us",
        "lattice_rescue_decode_us",
        "decode_primary_variants_accounted_children_us",
        "decode_primary_variants_unaccounted_us",
        "decode_fallback_total_us",
        "prepare_supplemental_source_us",
        "pregate_supplemental_source_us",
        "build_supplemental_variants_us",
        "pregate_supplemental_variants_us",
        "decode_supplemental_variants_us",
        "final_postprocess_us",
        "final_outer_border_gate_us",
        "final_fast_fp_gate_us",
        "final_same_id_geom_alt_us",
        "final_same_id_evidence_alt_us",
        "final_cross_id_evidence_us",
        "final_corrected_edge_filter_us",
        "final_detection_dedup_us",
        "final_corner_postprocess_us",
        "final_geom_cleanup_us",
        "final_source_quad_snap_us",
        "final_input_detection_count",
        "final_after_outer_border_gate_count",
        "final_after_fast_fp_gate_count",
        "final_after_same_id_geom_alt_count",
        "final_after_same_id_evidence_alt_count",
        "final_after_cross_id_evidence_count",
        "final_after_corrected_edge_filter_count",
        "final_after_detection_dedup_count",
        "final_after_source_quad_snap_count",
        "final_after_corner_postprocess_count",
        "final_after_geom_cleanup_count",
        "final_postprocess_accounted_children_us",
        "final_postprocess_unaccounted_us",
        "decode_accounted_children_us",
        "decode_unaccounted_us",
        "decode_total_input_quads",
        "decode_total_estimated_mean3x3_luma_loads",
        "trace_roi_count",
        "roi_quad_count_before_dedup",
        "roi_quad_count_after_dedup",
        "frame_pixels",
        "mask_pixels",
        "mask_density_x10000",
        "direct_active_cells",
        "direct_full_active_cells",
        "direct_partial_active_cells",
        "direct_active_indices",
        "cc_run_count",
        "trace_run_count",
        "trace_binary_run_count",
        "trace_fused_run_count",
        "cc_label_count",
        "trace_candidate_root_count",
        "trace_touched_root_count",
        "trace_pre_filter_run_count",
        "trace_post_filter_run_count",
        "trace_support_filter_dropped_runs",
        "trace_support_filter_dropped_pixels",
        "trace_same_candidate_rows",
        "trace_same_hit_rows",
        "trace_same_hit_runs",
        "trace_label_new_count",
        "trace_label_union_count",
        "trace_label_find_count",
        "trace_label_root_canonical_hit_count",
        "trace_label_root_full_walk_count",
        "trace_label_previous_scan_count",
        "trace_label_overlap_count",
        "trace_label_bound_update_count",
        "trace_empty_active_band_skip_count",
        "trace_empty_active_row_skip_count",
        "trace_label_event_run_count",
        "trace_label_event_union_count",
        "trace_emit_band_rows",
        "trace_emit_active_cells",
        "trace_emit_full_cells",
        "trace_emit_partial_cells",
        "trace_emit_max_active_cells",
        "trace_emit_dispatch_full",
        "trace_emit_dispatch_quad3",
        "trace_emit_dispatch_quad4",
        "trace_emit_dispatch_oct",
        "trace_emit_dispatch_pair_same",
        "trace_emit_dispatch_pair_any",
        "trace_emit_dispatch_single_partial",
        "trace_emit_dispatch_cached_mask",
        "trace_emit_planned_bands",
        "trace_emit_planned_active_cells",
        "trace_emit_planned_row_runs",
        "trace_emit_slab_vec_bands",
        "trace_emit_slab_vec_active_cells",
        "trace_emit_slab_vec_row_runs",
        "trace_emit_slab_vec_row_capacity_hint_total",
        "trace_emit_slab_vec_row_capacity_hint_max",
        "trace_emit_slab_vec_row_reserve_rows",
        "trace_emit_slab_vec_row_reserve_extra",
        "trace_emit_slab_vec_row_capacity_growth_rows",
        "trace_emit_slab_vec_row_capacity_growth_extra",
        "trace_emit_slab_bitset_bands",
        "trace_emit_slab_bitset_active_cells",
        "trace_emit_slab_bitset_row_runs",
        "trace_emit_band_bucket_0_32_bands",
        "trace_emit_band_bucket_0_32_active_cells",
        "trace_emit_band_bucket_0_32_row_runs",
        "trace_emit_band_bucket_33_64_bands",
        "trace_emit_band_bucket_33_64_active_cells",
        "trace_emit_band_bucket_33_64_row_runs",
        "trace_emit_band_bucket_65_96_bands",
        "trace_emit_band_bucket_65_96_active_cells",
        "trace_emit_band_bucket_65_96_row_runs",
        "trace_emit_band_bucket_97_128_bands",
        "trace_emit_band_bucket_97_128_active_cells",
        "trace_emit_band_bucket_97_128_row_runs",
        "trace_emit_band_bucket_129_plus_bands",
        "trace_emit_band_bucket_129_plus_active_cells",
        "trace_emit_band_bucket_129_plus_row_runs",
        "trace_emit_group_probe_attempts",
        "trace_emit_group_probe_successes",
        "trace_emit_single_bitmask16_rows",
        "trace_emit_single_bitmask8_rows",
        "trace_emit_single_marker_rows",
        "trace_emit_single_marker_runs",
        "trace_emit_single_marker_pixels",
        "trace_emit_grouped_mask_rows",
        "trace_emit_grouped_zero_masks",
        "trace_emit_grouped_full_masks",
        "trace_emit_grouped_mixed_masks",
        "trace_emit_single16_zero_masks",
        "trace_emit_single16_full_masks",
        "trace_emit_single16_mixed_masks",
        "trace_emit_raw_zero_masks",
        "trace_emit_raw_full_masks",
        "trace_emit_raw_mixed_masks",
        "trace_emit_popcnt_le4_masks",
        "trace_emit_row_runs",
        "trace_emit_max_row_runs",
        "trace_emit_rows_over_32_runs",
        "trace_roi_scope_requested",
        "trace_roi_scope_used",
        "trace_roi_scope_full_frame",
        "trace_roi_scope_selected_area_x1000",
        "trace_roi_scope_union_area_x1000",
        "trace_roi_scope_summed_area_x1000",
        "trace_candidate_geom_broad_runs_avoided",
        "trace_candidate_geom_bounds_runs_scanned",
        "trace_candidate_geom_touched_roots",
        "trace_candidate_geom_considered_roots",
        "trace_candidate_geom_candidate_roots",
        "trace_candidate_geom_input_root_runs",
        "trace_candidate_geom_reused_root_runs",
        "trace_candidate_geom_skipped_root_runs",
        "trace_candidate_geom_fallback_prebuild_skipped",
        "trace_candidate_geom_ready",
        "compact_run_count",
        "trace_roi_area_sum",
        "trace_roi_area_avg",
        "trace_roi_area_union",
        "trace_roi_area_overlap",
        "trace_roi_overlap_x1000",
        "trace_roi_area_max",
        "trace_roi_frame_coverage_x10000",
        "trace_roi_union_frame_coverage_x10000",
        "variant_source_quad_count",
        "primary_variant_quad_count",
        "filtered_primary_variant_quad_count",
        "pregated_primary_variant_quad_count",
        "base_extra_decode_quad_count",
        "failed_local_source_quad_count",
        "failed_local_variant_quad_count",
        "failed_local_split_generated_count",
        "failed_local_split_pregate_attempt_count",
        "failed_local_split_pregate_reject_count",
        "failed_local_split_accept_count",
        "failed_local_split_parallelogram_attempt_count",
        "failed_local_split_parallelogram_accept_count",
        "failed_local_split_side_attempt_count",
        "failed_local_split_side_accept_count",
        "failed_local_split_base_attempt_count",
        "failed_local_split_base_accept_count",
        "failed_local_split_base_translate_attempt_count",
        "failed_local_split_base_translate_accept_count",
        "failed_local_split_scaled_attempt_count",
        "failed_local_split_scaled_accept_count",
        "failed_local_split_scaled_translate_attempt_count",
        "failed_local_split_scaled_translate_accept_count",
        "failed_extra_perspective_quad_count",
        "failed_fine_source_quad_count",
        "failed_fine_variant_quad_count",
        "primary_core_added_detection_count",
        "failed_local_added_detection_count",
        "failed_extra_perspective_added_detection_count",
        "failed_fine_added_detection_count",
        "supplemental_source_quad_count",
        "pregated_supplemental_source_quad_count",
        "supplemental_variant_quad_count",
        "pregated_supplemental_variant_quad_count",
        "supplemental_decode_quad_count",
        "candidate_quads_total",
        "candidate_quads_per_detection_x100",
    ])?;
    for record in records {
        writer.write_record([
            record.label.clone(),
            record.input.display().to_string(),
            record.width.to_string(),
            record.height.to_string(),
            record.detections.to_string(),
            us(record.detect),
            us(record.internal_total),
            us(record.source_setup),
            us(record.mask_prep),
            us(record.mask_cell_stats),
            us(record.mask_grid_build),
            us(record.mask_regular_grid),
            us(record.mask_shifted_grid),
            us(record.mask_emit),
            us(record.mask_prep_unaccounted()),
            us(record.ccl_roi_select),
            us(record.prepare_trace_rois),
            us(record.emit_trace_cc_runs),
            us(record.materialize_compact_runs),
            us(record.roi_quads),
            us(record.trace_compact_quads),
            us(record.append_hull_dp_quads),
            us(record.append_boundary_extrema_quads),
            us(record.trace_publish),
            us(record.trace_publish_select),
            us(record.trace_publish_row_emit),
            us(record.trace_publish_row_label),
            us(record.trace_publish_top),
            us(record.trace_publish_bottom),
            us(record.trace_publish_top_select),
            us(record.trace_publish_bottom_select),
            us(record.trace_publish_top_row_emit),
            us(record.trace_publish_bottom_row_emit),
            us(record.trace_publish_top_row_label),
            us(record.trace_publish_bottom_row_label),
            us(record.trace_slab_clear),
            us(record.trace_slab_cell_fill),
            us(record.trace_slab_bit_read),
            us(record.trace_slab_run_push),
            us(record.trace_slab_profile),
            us(record.trace_slab_cell_fill_unaccounted),
            us(record.trace_slab_scan),
            us(record.trace_top_slab_clear),
            us(record.trace_bottom_slab_clear),
            us(record.trace_top_slab_cell_fill),
            us(record.trace_bottom_slab_cell_fill),
            us(record.trace_top_slab_bit_read),
            us(record.trace_bottom_slab_bit_read),
            us(record.trace_top_slab_run_push),
            us(record.trace_bottom_slab_run_push),
            us(record.trace_top_slab_profile),
            us(record.trace_bottom_slab_profile),
            us(record.trace_top_slab_cell_fill_unaccounted),
            us(record.trace_bottom_slab_cell_fill_unaccounted),
            us(record.trace_top_slab_scan),
            us(record.trace_bottom_slab_scan),
            us(record.trace_publish_top_unaccounted()),
            us(record.trace_publish_bottom_unaccounted()),
            us(record.trace_publish_unaccounted()),
            us(record.trace_join),
            us(record.trace_workspace_prepare),
            us(record.trace_relabel),
            us(record.trace_root_chain),
            us(record.trace_post_compact),
            us(record.trace_ready_finalize),
            us(record.trace_prebuild),
            us(record.selective_trace_predecode),
            us(record.prepare_variant_source),
            us(record.predecode_edge_refine),
            us(record.roi_accounted_children()),
            us(record.roi_unaccounted()),
            us(record.decode_post),
            us(record.quad_dedup),
            us(record.build_primary_variants),
            us(record.decode_base),
            us(record.decode_base_primary),
            us(record.decode_base_extra_select),
            us(record.decode_base_extra),
            us(record.decode_base_extra_publish),
            us(record.filter_primary_variants),
            us(record.pregate_primary_variants),
            us(record.decode_primary_variants),
            us(record.decode_primary_core),
            us(record.failed_local_filter_build),
            us(record.failed_local_initial_filter),
            us(record.failed_local_edge_refine_build),
            us(record.failed_local_split_build),
            us(record.failed_local_transform_build),
            us(record.failed_local_refilter),
            us(record.failed_local_decode),
            us(record.failed_extra_perspective_build),
            us(record.failed_extra_perspective_decode),
            us(record.failed_fine_filter_build),
            us(record.failed_fine_decode),
            us(record.lattice_rescue_decode),
            us(record.decode_primary_variants_accounted_children()),
            us(record.decode_primary_variants_unaccounted()),
            us(record.decode_fallback_total()),
            us(record.prepare_supplemental_source),
            us(record.pregate_supplemental_source),
            us(record.build_supplemental_variants),
            us(record.pregate_supplemental_variants),
            us(record.decode_supplemental_variants),
            us(record.final_postprocess),
            us(record.final_outer_border_gate),
            us(record.final_fast_fp_gate),
            us(record.final_same_id_geom_alt),
            us(record.final_same_id_evidence_alt),
            us(record.final_cross_id_evidence),
            us(record.final_corrected_edge_filter),
            us(record.final_detection_dedup),
            us(record.final_corner_postprocess),
            us(record.final_geom_cleanup),
            us(record.final_source_quad_snap),
            record.final_input_detection_count.to_string(),
            record.final_after_outer_border_gate_count.to_string(),
            record.final_after_fast_fp_gate_count.to_string(),
            record.final_after_same_id_geom_alt_count.to_string(),
            record.final_after_same_id_evidence_alt_count.to_string(),
            record.final_after_cross_id_evidence_count.to_string(),
            record.final_after_corrected_edge_filter_count.to_string(),
            record.final_after_detection_dedup_count.to_string(),
            record.final_after_source_quad_snap_count.to_string(),
            record.final_after_corner_postprocess_count.to_string(),
            record.final_after_geom_cleanup_count.to_string(),
            us(record.final_postprocess_accounted_children()),
            us(record.final_postprocess_unaccounted()),
            us(record.decode_accounted_children()),
            us(record.decode_unaccounted()),
            record.decode_total_input_count().to_string(),
            record.decode_total_estimated_luma_load_count().to_string(),
            record.trace_roi_count.to_string(),
            record.roi_quad_count_before_dedup.to_string(),
            record.roi_quad_count_after_dedup.to_string(),
            record.frame_pixels.to_string(),
            record.mask_pixels.to_string(),
            record.mask_density_x10000().to_string(),
            record.direct_active_cells.to_string(),
            record.direct_full_active_cells.to_string(),
            record.direct_partial_active_cells.to_string(),
            record.direct_active_indices.to_string(),
            record.cc_run_count.to_string(),
            record.trace_run_count.to_string(),
            record.trace_binary_run_count.to_string(),
            record.trace_fused_run_count.to_string(),
            record.cc_label_count.to_string(),
            record.trace_candidate_root_count.to_string(),
            record.trace_touched_root_count.to_string(),
            record.trace_pre_filter_run_count.to_string(),
            record.trace_post_filter_run_count.to_string(),
            record.trace_support_filter_dropped_runs.to_string(),
            record.trace_support_filter_dropped_pixels.to_string(),
            record.trace_same_candidate_rows.to_string(),
            record.trace_same_hit_rows.to_string(),
            record.trace_same_hit_runs.to_string(),
            record.trace_label_new_count.to_string(),
            record.trace_label_union_count.to_string(),
            record.trace_label_find_count.to_string(),
            record.trace_label_root_canonical_hit_count.to_string(),
            record.trace_label_root_full_walk_count.to_string(),
            record.trace_label_previous_scan_count.to_string(),
            record.trace_label_overlap_count.to_string(),
            record.trace_label_bound_update_count.to_string(),
            record.trace_empty_active_band_skip_count.to_string(),
            record.trace_empty_active_row_skip_count.to_string(),
            record.trace_label_event_run_count.to_string(),
            record.trace_label_event_union_count.to_string(),
            record.trace_emit_profile.band_rows.to_string(),
            record.trace_emit_profile.active_cells.to_string(),
            record.trace_emit_profile.full_cells.to_string(),
            record.trace_emit_profile.partial_cells.to_string(),
            record.trace_emit_profile.max_active_cells.to_string(),
            record.trace_emit_profile.dispatch_full.to_string(),
            record.trace_emit_profile.dispatch_quad3.to_string(),
            record.trace_emit_profile.dispatch_quad4.to_string(),
            record.trace_emit_profile.dispatch_oct.to_string(),
            record.trace_emit_profile.dispatch_pair_same.to_string(),
            record.trace_emit_profile.dispatch_pair_any.to_string(),
            record
                .trace_emit_profile
                .dispatch_single_partial
                .to_string(),
            record.trace_emit_profile.dispatch_cached_mask.to_string(),
            record.trace_emit_profile.planned_bands.to_string(),
            record.trace_emit_profile.planned_active_cells.to_string(),
            record.trace_emit_profile.planned_row_runs.to_string(),
            record.trace_emit_profile.slab_vec_bands.to_string(),
            record.trace_emit_profile.slab_vec_active_cells.to_string(),
            record.trace_emit_profile.slab_vec_row_runs.to_string(),
            record
                .trace_emit_profile
                .slab_vec_row_capacity_hint_total
                .to_string(),
            record
                .trace_emit_profile
                .slab_vec_row_capacity_hint_max
                .to_string(),
            record
                .trace_emit_profile
                .slab_vec_row_reserve_rows
                .to_string(),
            record
                .trace_emit_profile
                .slab_vec_row_reserve_extra
                .to_string(),
            record
                .trace_emit_profile
                .slab_vec_row_capacity_growth_rows
                .to_string(),
            record
                .trace_emit_profile
                .slab_vec_row_capacity_growth_extra
                .to_string(),
            record.trace_emit_profile.slab_bitset_bands.to_string(),
            record
                .trace_emit_profile
                .slab_bitset_active_cells
                .to_string(),
            record.trace_emit_profile.slab_bitset_row_runs.to_string(),
            record.trace_emit_profile.band_bucket_0_32_bands.to_string(),
            record
                .trace_emit_profile
                .band_bucket_0_32_active_cells
                .to_string(),
            record
                .trace_emit_profile
                .band_bucket_0_32_row_runs
                .to_string(),
            record
                .trace_emit_profile
                .band_bucket_33_64_bands
                .to_string(),
            record
                .trace_emit_profile
                .band_bucket_33_64_active_cells
                .to_string(),
            record
                .trace_emit_profile
                .band_bucket_33_64_row_runs
                .to_string(),
            record
                .trace_emit_profile
                .band_bucket_65_96_bands
                .to_string(),
            record
                .trace_emit_profile
                .band_bucket_65_96_active_cells
                .to_string(),
            record
                .trace_emit_profile
                .band_bucket_65_96_row_runs
                .to_string(),
            record
                .trace_emit_profile
                .band_bucket_97_128_bands
                .to_string(),
            record
                .trace_emit_profile
                .band_bucket_97_128_active_cells
                .to_string(),
            record
                .trace_emit_profile
                .band_bucket_97_128_row_runs
                .to_string(),
            record
                .trace_emit_profile
                .band_bucket_129_plus_bands
                .to_string(),
            record
                .trace_emit_profile
                .band_bucket_129_plus_active_cells
                .to_string(),
            record
                .trace_emit_profile
                .band_bucket_129_plus_row_runs
                .to_string(),
            record.trace_emit_profile.group_probe_attempts.to_string(),
            record.trace_emit_profile.group_probe_successes.to_string(),
            record.trace_emit_profile.single_bitmask16_rows.to_string(),
            record.trace_emit_profile.single_bitmask8_rows.to_string(),
            record.trace_emit_profile.single_marker_rows.to_string(),
            record.trace_emit_profile.single_marker_runs.to_string(),
            record.trace_emit_profile.single_marker_pixels.to_string(),
            record.trace_emit_profile.grouped_mask_rows.to_string(),
            record.trace_emit_profile.grouped_zero_masks.to_string(),
            record.trace_emit_profile.grouped_full_masks.to_string(),
            record.trace_emit_profile.grouped_mixed_masks.to_string(),
            record.trace_emit_profile.single16_zero_masks.to_string(),
            record.trace_emit_profile.single16_full_masks.to_string(),
            record.trace_emit_profile.single16_mixed_masks.to_string(),
            record.trace_emit_profile.raw_zero_masks.to_string(),
            record.trace_emit_profile.raw_full_masks.to_string(),
            record.trace_emit_profile.raw_mixed_masks.to_string(),
            record.trace_emit_profile.popcnt_le4_masks.to_string(),
            record.trace_emit_profile.row_runs.to_string(),
            record.trace_emit_profile.max_row_runs.to_string(),
            record.trace_emit_profile.rows_over_32_runs.to_string(),
            record.trace_roi_scope_requested.to_string(),
            record.trace_roi_scope_used.to_string(),
            record.trace_roi_scope_full_frame.to_string(),
            record.trace_roi_scope_selected_area_x1000.to_string(),
            record.trace_roi_scope_union_area_x1000.to_string(),
            record.trace_roi_scope_summed_area_x1000.to_string(),
            record.trace_candidate_geom_broad_runs_avoided.to_string(),
            record.trace_candidate_geom_bounds_runs_scanned.to_string(),
            record.trace_candidate_geom_touched_roots.to_string(),
            record.trace_candidate_geom_considered_roots.to_string(),
            record.trace_candidate_geom_candidate_roots.to_string(),
            record.trace_candidate_geom_input_root_runs.to_string(),
            record.trace_candidate_geom_reused_root_runs.to_string(),
            record.trace_candidate_geom_skipped_root_runs.to_string(),
            record
                .trace_candidate_geom_fallback_prebuild_skipped
                .to_string(),
            record.trace_candidate_geom_ready.to_string(),
            record.compact_run_count.to_string(),
            record.trace_roi_area_sum.to_string(),
            record.trace_roi_area_avg().to_string(),
            record.trace_roi_area_union.to_string(),
            record.trace_roi_area_overlap().to_string(),
            record.trace_roi_overlap_x1000().to_string(),
            record.trace_roi_area_max.to_string(),
            record.trace_roi_frame_coverage_x10000().to_string(),
            record.trace_roi_union_frame_coverage_x10000().to_string(),
            record.variant_source_quad_count.to_string(),
            record.primary_variant_quad_count.to_string(),
            record.filtered_primary_variant_quad_count.to_string(),
            record.pregated_primary_variant_quad_count.to_string(),
            record.base_extra_decode_quad_count.to_string(),
            record.failed_local_source_quad_count.to_string(),
            record.failed_local_variant_quad_count.to_string(),
            record.failed_local_split_generated_count.to_string(),
            record.failed_local_split_pregate_attempt_count.to_string(),
            record.failed_local_split_pregate_reject_count.to_string(),
            record.failed_local_split_accept_count.to_string(),
            record.failed_local_split_kind_attempt_counts[0].to_string(),
            record.failed_local_split_kind_accept_counts[0].to_string(),
            record.failed_local_split_kind_attempt_counts[1].to_string(),
            record.failed_local_split_kind_accept_counts[1].to_string(),
            record.failed_local_split_kind_attempt_counts[2].to_string(),
            record.failed_local_split_kind_accept_counts[2].to_string(),
            record.failed_local_split_kind_attempt_counts[3].to_string(),
            record.failed_local_split_kind_accept_counts[3].to_string(),
            record.failed_local_split_kind_attempt_counts[4].to_string(),
            record.failed_local_split_kind_accept_counts[4].to_string(),
            record.failed_local_split_kind_attempt_counts[5].to_string(),
            record.failed_local_split_kind_accept_counts[5].to_string(),
            record.failed_extra_perspective_quad_count.to_string(),
            record.failed_fine_source_quad_count.to_string(),
            record.failed_fine_variant_quad_count.to_string(),
            record.primary_core_added_detection_count.to_string(),
            record.failed_local_added_detection_count.to_string(),
            record
                .failed_extra_perspective_added_detection_count
                .to_string(),
            record.failed_fine_added_detection_count.to_string(),
            record.supplemental_source_quad_count.to_string(),
            record.pregated_supplemental_source_quad_count.to_string(),
            record.supplemental_variant_quad_count.to_string(),
            record.pregated_supplemental_variant_quad_count.to_string(),
            record.supplemental_decode_quad_count.to_string(),
            record.candidate_quads_total().to_string(),
            record.candidate_quads_per_detection_x100().to_string(),
        ])?;
    }
    writer.flush()?;
    Ok(())
}

fn write_timing_stats_csv(path: &Path, records: &[RunRecord]) -> Result<(), Box<dyn Error>> {
    let mut writer = csv::Writer::from_path(path)?;
    writer.write_record([
        "stage", "avg_ms", "p50_ms", "p90_ms", "p95_ms", "p99_ms", "max_ms",
    ])?;
    write_stage_stats(
        &mut writer,
        "detect_wall",
        records.iter().map(|record| record.detect),
    )?;
    write_stage_stats(
        &mut writer,
        "internal_total",
        records.iter().map(|record| record.internal_total),
    )?;
    write_stage_stats(
        &mut writer,
        "source_setup",
        records.iter().map(|record| record.source_setup),
    )?;
    write_stage_stats(
        &mut writer,
        "mask_prep",
        records.iter().map(|record| record.mask_prep),
    )?;
    write_stage_stats(
        &mut writer,
        "mask_cell_stats",
        records.iter().map(|record| record.mask_cell_stats),
    )?;
    write_stage_stats(
        &mut writer,
        "mask_grid_build",
        records.iter().map(|record| record.mask_grid_build),
    )?;
    write_stage_stats(
        &mut writer,
        "mask_regular_grid",
        records.iter().map(|record| record.mask_regular_grid),
    )?;
    write_stage_stats(
        &mut writer,
        "mask_shifted_grid",
        records.iter().map(|record| record.mask_shifted_grid),
    )?;
    write_stage_stats(
        &mut writer,
        "mask_emit",
        records.iter().map(|record| record.mask_emit),
    )?;
    write_stage_stats(
        &mut writer,
        "mask_prep_unaccounted",
        records.iter().map(|record| record.mask_prep_unaccounted()),
    )?;
    write_stage_stats(
        &mut writer,
        "ccl_roi_select",
        records.iter().map(|record| record.ccl_roi_select),
    )?;
    write_stage_stats(
        &mut writer,
        "prepare_trace_rois",
        records.iter().map(|record| record.prepare_trace_rois),
    )?;
    write_stage_stats(
        &mut writer,
        "emit_trace_cc_runs",
        records.iter().map(|record| record.emit_trace_cc_runs),
    )?;
    write_stage_stats(
        &mut writer,
        "materialize_compact_runs",
        records.iter().map(|record| record.materialize_compact_runs),
    )?;
    write_stage_stats(
        &mut writer,
        "roi_quads",
        records.iter().map(|record| record.roi_quads),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_compact_quads",
        records.iter().map(|record| record.trace_compact_quads),
    )?;
    write_stage_stats(
        &mut writer,
        "append_hull_dp_quads",
        records.iter().map(|record| record.append_hull_dp_quads),
    )?;
    write_stage_stats(
        &mut writer,
        "append_boundary_extrema_quads",
        records
            .iter()
            .map(|record| record.append_boundary_extrema_quads),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_publish",
        records.iter().map(|record| record.trace_publish),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_publish_select",
        records.iter().map(|record| record.trace_publish_select),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_publish_row_emit",
        records.iter().map(|record| record.trace_publish_row_emit),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_publish_row_label",
        records.iter().map(|record| record.trace_publish_row_label),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_publish_top",
        records.iter().map(|record| record.trace_publish_top),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_publish_bottom",
        records.iter().map(|record| record.trace_publish_bottom),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_publish_top_select",
        records.iter().map(|record| record.trace_publish_top_select),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_publish_bottom_select",
        records
            .iter()
            .map(|record| record.trace_publish_bottom_select),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_publish_top_row_emit",
        records
            .iter()
            .map(|record| record.trace_publish_top_row_emit),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_publish_bottom_row_emit",
        records
            .iter()
            .map(|record| record.trace_publish_bottom_row_emit),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_publish_top_row_label",
        records
            .iter()
            .map(|record| record.trace_publish_top_row_label),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_publish_bottom_row_label",
        records
            .iter()
            .map(|record| record.trace_publish_bottom_row_label),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_slab_clear",
        records.iter().map(|record| record.trace_slab_clear),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_slab_cell_fill",
        records.iter().map(|record| record.trace_slab_cell_fill),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_slab_bit_read",
        records.iter().map(|record| record.trace_slab_bit_read),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_slab_run_push",
        records.iter().map(|record| record.trace_slab_run_push),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_slab_profile",
        records.iter().map(|record| record.trace_slab_profile),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_slab_cell_fill_unaccounted",
        records
            .iter()
            .map(|record| record.trace_slab_cell_fill_unaccounted),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_slab_scan",
        records.iter().map(|record| record.trace_slab_scan),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_top_slab_clear",
        records.iter().map(|record| record.trace_top_slab_clear),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_bottom_slab_clear",
        records.iter().map(|record| record.trace_bottom_slab_clear),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_top_slab_cell_fill",
        records.iter().map(|record| record.trace_top_slab_cell_fill),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_bottom_slab_cell_fill",
        records
            .iter()
            .map(|record| record.trace_bottom_slab_cell_fill),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_top_slab_bit_read",
        records.iter().map(|record| record.trace_top_slab_bit_read),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_bottom_slab_bit_read",
        records
            .iter()
            .map(|record| record.trace_bottom_slab_bit_read),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_top_slab_run_push",
        records.iter().map(|record| record.trace_top_slab_run_push),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_bottom_slab_run_push",
        records
            .iter()
            .map(|record| record.trace_bottom_slab_run_push),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_top_slab_profile",
        records.iter().map(|record| record.trace_top_slab_profile),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_bottom_slab_profile",
        records
            .iter()
            .map(|record| record.trace_bottom_slab_profile),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_top_slab_cell_fill_unaccounted",
        records
            .iter()
            .map(|record| record.trace_top_slab_cell_fill_unaccounted),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_bottom_slab_cell_fill_unaccounted",
        records
            .iter()
            .map(|record| record.trace_bottom_slab_cell_fill_unaccounted),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_top_slab_scan",
        records.iter().map(|record| record.trace_top_slab_scan),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_bottom_slab_scan",
        records.iter().map(|record| record.trace_bottom_slab_scan),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_publish_top_unaccounted",
        records
            .iter()
            .map(|record| record.trace_publish_top_unaccounted()),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_publish_bottom_unaccounted",
        records
            .iter()
            .map(|record| record.trace_publish_bottom_unaccounted()),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_publish_unaccounted",
        records
            .iter()
            .map(|record| record.trace_publish_unaccounted()),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_join",
        records.iter().map(|record| record.trace_join),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_workspace_prepare",
        records.iter().map(|record| record.trace_workspace_prepare),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_relabel",
        records.iter().map(|record| record.trace_relabel),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_root_chain",
        records.iter().map(|record| record.trace_root_chain),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_post_compact",
        records.iter().map(|record| record.trace_post_compact),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_ready_finalize",
        records.iter().map(|record| record.trace_ready_finalize),
    )?;
    write_stage_stats(
        &mut writer,
        "trace_prebuild",
        records.iter().map(|record| record.trace_prebuild),
    )?;
    write_stage_stats(
        &mut writer,
        "selective_trace_predecode",
        records
            .iter()
            .map(|record| record.selective_trace_predecode),
    )?;
    write_stage_stats(
        &mut writer,
        "prepare_variant_source",
        records.iter().map(|record| record.prepare_variant_source),
    )?;
    write_stage_stats(
        &mut writer,
        "predecode_edge_refine",
        records.iter().map(|record| record.predecode_edge_refine),
    )?;
    write_stage_stats(
        &mut writer,
        "roi_accounted_children",
        records.iter().map(|record| record.roi_accounted_children()),
    )?;
    write_stage_stats(
        &mut writer,
        "roi_unaccounted",
        records.iter().map(|record| record.roi_unaccounted()),
    )?;
    write_stage_stats(
        &mut writer,
        "decode_post",
        records.iter().map(|record| record.decode_post),
    )?;
    write_stage_stats(
        &mut writer,
        "quad_dedup",
        records.iter().map(|record| record.quad_dedup),
    )?;
    write_stage_stats(
        &mut writer,
        "build_primary_variants",
        records.iter().map(|record| record.build_primary_variants),
    )?;
    write_stage_stats(
        &mut writer,
        "decode_base",
        records.iter().map(|record| record.decode_base),
    )?;
    write_stage_stats(
        &mut writer,
        "decode_base_primary",
        records.iter().map(|record| record.decode_base_primary),
    )?;
    write_stage_stats(
        &mut writer,
        "decode_base_extra_select",
        records.iter().map(|record| record.decode_base_extra_select),
    )?;
    write_stage_stats(
        &mut writer,
        "decode_base_extra",
        records.iter().map(|record| record.decode_base_extra),
    )?;
    write_stage_stats(
        &mut writer,
        "decode_base_extra_publish",
        records
            .iter()
            .map(|record| record.decode_base_extra_publish),
    )?;
    write_stage_stats(
        &mut writer,
        "filter_primary_variants",
        records.iter().map(|record| record.filter_primary_variants),
    )?;
    write_stage_stats(
        &mut writer,
        "pregate_primary_variants",
        records.iter().map(|record| record.pregate_primary_variants),
    )?;
    write_stage_stats(
        &mut writer,
        "decode_primary_variants",
        records.iter().map(|record| record.decode_primary_variants),
    )?;
    write_stage_stats(
        &mut writer,
        "decode_primary_core",
        records.iter().map(|record| record.decode_primary_core),
    )?;
    write_stage_stats(
        &mut writer,
        "failed_local_filter_build",
        records
            .iter()
            .map(|record| record.failed_local_filter_build),
    )?;
    write_stage_stats(
        &mut writer,
        "failed_local_initial_filter",
        records
            .iter()
            .map(|record| record.failed_local_initial_filter),
    )?;
    write_stage_stats(
        &mut writer,
        "failed_local_edge_refine_build",
        records
            .iter()
            .map(|record| record.failed_local_edge_refine_build),
    )?;
    write_stage_stats(
        &mut writer,
        "failed_local_split_build",
        records.iter().map(|record| record.failed_local_split_build),
    )?;
    write_stage_stats(
        &mut writer,
        "failed_local_transform_build",
        records
            .iter()
            .map(|record| record.failed_local_transform_build),
    )?;
    write_stage_stats(
        &mut writer,
        "failed_local_refilter",
        records.iter().map(|record| record.failed_local_refilter),
    )?;
    write_stage_stats(
        &mut writer,
        "failed_local_decode",
        records.iter().map(|record| record.failed_local_decode),
    )?;
    write_stage_stats(
        &mut writer,
        "failed_extra_perspective_build",
        records
            .iter()
            .map(|record| record.failed_extra_perspective_build),
    )?;
    write_stage_stats(
        &mut writer,
        "failed_extra_perspective_decode",
        records
            .iter()
            .map(|record| record.failed_extra_perspective_decode),
    )?;
    write_stage_stats(
        &mut writer,
        "failed_fine_filter_build",
        records.iter().map(|record| record.failed_fine_filter_build),
    )?;
    write_stage_stats(
        &mut writer,
        "failed_fine_decode",
        records.iter().map(|record| record.failed_fine_decode),
    )?;
    write_stage_stats(
        &mut writer,
        "lattice_rescue_decode",
        records.iter().map(|record| record.lattice_rescue_decode),
    )?;
    write_stage_stats(
        &mut writer,
        "decode_primary_variants_accounted_children",
        records
            .iter()
            .map(|record| record.decode_primary_variants_accounted_children()),
    )?;
    write_stage_stats(
        &mut writer,
        "decode_primary_variants_unaccounted",
        records
            .iter()
            .map(|record| record.decode_primary_variants_unaccounted()),
    )?;
    write_stage_stats(
        &mut writer,
        "decode_fallback_total",
        records.iter().map(|record| record.decode_fallback_total()),
    )?;
    write_stage_stats(
        &mut writer,
        "prepare_supplemental_source",
        records
            .iter()
            .map(|record| record.prepare_supplemental_source),
    )?;
    write_stage_stats(
        &mut writer,
        "pregate_supplemental_source",
        records
            .iter()
            .map(|record| record.pregate_supplemental_source),
    )?;
    write_stage_stats(
        &mut writer,
        "build_supplemental_variants",
        records
            .iter()
            .map(|record| record.build_supplemental_variants),
    )?;
    write_stage_stats(
        &mut writer,
        "pregate_supplemental_variants",
        records
            .iter()
            .map(|record| record.pregate_supplemental_variants),
    )?;
    write_stage_stats(
        &mut writer,
        "decode_supplemental_variants",
        records
            .iter()
            .map(|record| record.decode_supplemental_variants),
    )?;
    write_stage_stats(
        &mut writer,
        "final_postprocess",
        records.iter().map(|record| record.final_postprocess),
    )?;
    write_stage_stats(
        &mut writer,
        "final_outer_border_gate",
        records.iter().map(|record| record.final_outer_border_gate),
    )?;
    write_stage_stats(
        &mut writer,
        "final_fast_fp_gate",
        records.iter().map(|record| record.final_fast_fp_gate),
    )?;
    write_stage_stats(
        &mut writer,
        "final_same_id_geom_alt",
        records.iter().map(|record| record.final_same_id_geom_alt),
    )?;
    write_stage_stats(
        &mut writer,
        "final_same_id_evidence_alt",
        records
            .iter()
            .map(|record| record.final_same_id_evidence_alt),
    )?;
    write_stage_stats(
        &mut writer,
        "final_cross_id_evidence",
        records.iter().map(|record| record.final_cross_id_evidence),
    )?;
    write_stage_stats(
        &mut writer,
        "final_corrected_edge_filter",
        records
            .iter()
            .map(|record| record.final_corrected_edge_filter),
    )?;
    write_stage_stats(
        &mut writer,
        "final_detection_dedup",
        records.iter().map(|record| record.final_detection_dedup),
    )?;
    write_stage_stats(
        &mut writer,
        "final_corner_postprocess",
        records.iter().map(|record| record.final_corner_postprocess),
    )?;
    write_stage_stats(
        &mut writer,
        "final_geom_cleanup",
        records.iter().map(|record| record.final_geom_cleanup),
    )?;
    write_stage_stats(
        &mut writer,
        "final_source_quad_snap",
        records.iter().map(|record| record.final_source_quad_snap),
    )?;
    write_stage_stats(
        &mut writer,
        "final_postprocess_accounted_children",
        records
            .iter()
            .map(|record| record.final_postprocess_accounted_children()),
    )?;
    write_stage_stats(
        &mut writer,
        "final_postprocess_unaccounted",
        records
            .iter()
            .map(|record| record.final_postprocess_unaccounted()),
    )?;
    write_stage_stats(
        &mut writer,
        "decode_accounted_children",
        records
            .iter()
            .map(|record| record.decode_accounted_children()),
    )?;
    write_stage_stats(
        &mut writer,
        "decode_unaccounted",
        records.iter().map(|record| record.decode_unaccounted()),
    )?;
    writer.flush()?;
    Ok(())
}

fn write_pipeline_frame_stats_csv(
    path: &Path,
    records: &[RunRecord],
) -> Result<(), Box<dyn Error>> {
    let mut writer = csv::Writer::from_path(path)?;
    writer.write_record([
        "label",
        "stage",
        "elapsed_us",
        "input_count",
        "output_count",
        "work_count",
        "note",
    ])?;
    for record in records {
        write_pipeline_row(
            &mut writer,
            record,
            "source_setup",
            record.source_setup,
            record.frame_pixels,
            record.frame_pixels,
            record.frame_pixels,
            "",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "mask_prep",
            record.mask_prep,
            record.frame_pixels,
            record.mask_pixels,
            record.frame_pixels,
            "",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "mask_cell_stats",
            record.mask_cell_stats,
            record.mask_pixels,
            record.direct_active_cells,
            record.direct_active_indices,
            "",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "mask_grid_build",
            record.mask_grid_build,
            record.direct_active_cells,
            record.direct_active_indices,
            record.direct_active_cells,
            "",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "mask_regular_grid",
            record.mask_regular_grid,
            record.direct_active_cells,
            record.direct_active_indices,
            record.direct_active_cells,
            "",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "mask_shifted_grid",
            record.mask_shifted_grid,
            record.direct_active_cells,
            record.direct_active_indices,
            record.direct_active_cells,
            "",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "mask_emit",
            record.mask_emit,
            record.direct_active_indices,
            record.cc_run_count,
            record.mask_pixels,
            "",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "mask_prep_unaccounted",
            record.mask_prep_unaccounted(),
            record.frame_pixels,
            record.mask_pixels,
            record.frame_pixels,
            "",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "ccl_roi_select",
            record.ccl_roi_select,
            record.cc_run_count,
            record.cc_label_count,
            record.cc_run_count,
            "",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "prepare_trace_rois",
            record.prepare_trace_rois,
            record.cc_label_count,
            record.trace_roi_count,
            record.trace_roi_area_union,
            "",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "emit_trace_cc_runs",
            record.emit_trace_cc_runs,
            record.trace_roi_count,
            record.trace_run_count,
            record.trace_roi_area_sum,
            "",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "trace_publish",
            record.trace_publish,
            record.trace_roi_count,
            record.trace_post_filter_run_count,
            record.trace_roi_area_sum,
            "",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "trace_publish_select",
            record.trace_publish_select,
            record.trace_roi_count,
            record.direct_active_cells,
            record.trace_roi_area_union,
            "",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "trace_publish_row_emit",
            record.trace_publish_row_emit,
            record.direct_active_cells,
            record.trace_pre_filter_run_count,
            record.mask_pixels,
            "",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "trace_publish_row_label",
            record.trace_publish_row_label,
            record.trace_pre_filter_run_count,
            record.trace_post_filter_run_count,
            record.trace_same_candidate_rows,
            "",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "trace_publish_top",
            record.trace_publish_top,
            record.trace_roi_count,
            record.trace_post_filter_run_count,
            record.trace_roi_area_sum,
            "top half wall time when row-stage profile is enabled",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "trace_publish_bottom",
            record.trace_publish_bottom,
            record.trace_roi_count,
            record.trace_post_filter_run_count,
            record.trace_roi_area_sum,
            "bottom half wall time when row-stage profile is enabled",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "trace_publish_unaccounted",
            record.trace_publish_unaccounted(),
            record.trace_roi_count,
            record.trace_post_filter_run_count,
            record.trace_roi_area_sum,
            "",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "materialize_compact_runs",
            record.materialize_compact_runs,
            record.trace_run_count,
            record.compact_run_count,
            record.trace_roi_area_sum,
            "",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "roi_quads",
            record.roi_quads,
            record.trace_roi_count,
            record.roi_quad_count_before_dedup,
            record.compact_run_count,
            "",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "quad_dedup",
            record.quad_dedup,
            record.roi_quad_count_before_dedup,
            record.roi_quad_count_after_dedup,
            record.roi_quad_count_before_dedup,
            "",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "build_primary_variants",
            record.build_primary_variants,
            record.roi_quad_count_after_dedup,
            record.primary_variant_quad_count,
            record.primary_variant_quad_count,
            "",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "filter_primary_variants",
            record.filter_primary_variants,
            record.primary_variant_quad_count,
            record.filtered_primary_variant_quad_count,
            record.primary_variant_quad_count,
            "",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "pregate_primary_variants",
            record.pregate_primary_variants,
            record.filtered_primary_variant_quad_count,
            record.pregated_primary_variant_quad_count,
            record.filtered_primary_variant_quad_count,
            "",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "decode_base",
            record.decode_base,
            record.decode_base_stats.input_count(),
            record.decode_base_stats.decoded_count(),
            record.decode_base_stats.estimated_mean3x3_luma_load_count(),
            "estimated work is 16 payload samples * 9 luma loads per decode input",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "decode_primary_core",
            record.decode_primary_core,
            record.decode_primary_core_stats.input_count(),
            record.decode_primary_core_stats.decoded_count(),
            record
                .decode_primary_core_stats
                .estimated_mean3x3_luma_load_count(),
            "estimated work is 16 payload samples * 9 luma loads per decode input",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "failed_local_build",
            record.failed_local_filter_build,
            record.failed_local_source_quad_count,
            record.failed_local_variant_quad_count,
            record.failed_local_variant_quad_count,
            "",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "failed_local_decode",
            record.failed_local_decode,
            record.failed_local_decode_stats.input_count(),
            record.failed_local_decode_stats.decoded_count(),
            record
                .failed_local_decode_stats
                .estimated_mean3x3_luma_load_count(),
            "estimated work is 16 payload samples * 9 luma loads per decode input",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "failed_extra_perspective_build",
            record.failed_extra_perspective_build,
            record.failed_local_source_quad_count,
            record.failed_extra_perspective_quad_count,
            record.failed_extra_perspective_quad_count,
            "",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "failed_extra_perspective_decode",
            record.failed_extra_perspective_decode,
            record.failed_extra_perspective_decode_stats.input_count(),
            record.failed_extra_perspective_decode_stats.decoded_count(),
            record
                .failed_extra_perspective_decode_stats
                .estimated_mean3x3_luma_load_count(),
            "estimated work is 16 payload samples * 9 luma loads per decode input",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "failed_fine_build",
            record.failed_fine_filter_build,
            record.failed_fine_source_quad_count,
            record.failed_fine_variant_quad_count,
            record.failed_fine_variant_quad_count,
            "",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "failed_fine_decode",
            record.failed_fine_decode,
            record.failed_fine_decode_stats.input_count(),
            record.failed_fine_decode_stats.decoded_count(),
            record
                .failed_fine_decode_stats
                .estimated_mean3x3_luma_load_count(),
            "estimated work is 16 payload samples * 9 luma loads per decode input",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "lattice_rescue_decode",
            record.lattice_rescue_decode,
            record.lattice_rescue_decode_stats.input_count(),
            record.lattice_rescue_decode_stats.decoded_count(),
            record
                .lattice_rescue_decode_stats
                .estimated_mean3x3_luma_load_count(),
            "estimated work is 16 payload samples * 9 luma loads per decode input",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "prepare_supplemental_source",
            record.prepare_supplemental_source,
            record.roi_quad_count_after_dedup,
            record.supplemental_source_quad_count,
            record.roi_quad_count_after_dedup,
            "",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "decode_supplemental_variants",
            record.decode_supplemental_variants,
            record.supplemental_decode_stats.input_count(),
            record.supplemental_decode_stats.decoded_count(),
            record
                .supplemental_decode_stats
                .estimated_mean3x3_luma_load_count(),
            "estimated work is 16 payload samples * 9 luma loads per decode input",
        )?;
        write_pipeline_row(
            &mut writer,
            record,
            "final_postprocess",
            record.final_postprocess,
            record.detections,
            record.detections,
            record.detections,
            "",
        )?;
    }
    writer.flush()?;
    Ok(())
}

fn write_pipeline_row(
    writer: &mut csv::Writer<File>,
    record: &RunRecord,
    stage: &str,
    elapsed: Duration,
    input_count: usize,
    output_count: usize,
    work_count: usize,
    note: &str,
) -> Result<(), Box<dyn Error>> {
    writer.write_record([
        record.label.clone(),
        stage.to_string(),
        us(elapsed),
        input_count.to_string(),
        output_count.to_string(),
        work_count.to_string(),
        note.to_string(),
    ])?;
    Ok(())
}

fn write_decode_pass_stats_csv(path: &Path, records: &[RunRecord]) -> Result<(), Box<dyn Error>> {
    let mut writer = csv::Writer::from_path(path)?;
    writer.write_record([
        "label",
        "pass",
        "elapsed_us",
        "primary_input_quads",
        "primary_decoded",
        "primary_rejected",
        "primary_oob",
        "primary_correction_reject",
        "primary_empty_dictionary_reject",
        "primary_wrong_size_reject",
        "extra_input_quads",
        "extra_decoded",
        "extra_rejected",
        "extra_oob",
        "extra_correction_reject",
        "extra_empty_dictionary_reject",
        "extra_wrong_size_reject",
        "extra_pregate_rejected",
        "total_input_quads",
        "total_decoded",
        "total_rejected",
        "total_oob",
        "total_correction_reject",
        "total_empty_dictionary_reject",
        "total_wrong_size_reject",
        "estimated_payload_samples",
        "estimated_mean3x3_luma_loads",
        "added_detections",
    ])?;
    for record in records {
        for pass in record.decode_pass_stats() {
            let stats = pass.stats;
            if stats.input_count() == 0
                && stats.extra_pregate_rejected_count == 0
                && pass.elapsed.is_zero()
                && pass.added_detections == 0
            {
                continue;
            }
            writer.write_record([
                record.label.clone(),
                pass.name.to_string(),
                us(pass.elapsed),
                stats.primary_input_count.to_string(),
                stats.primary_decoded_count.to_string(),
                stats.primary_rejected_count.to_string(),
                stats.primary_sampler_out_of_bounds_count.to_string(),
                stats.primary_correction_reject_count.to_string(),
                stats.primary_empty_dictionary_reject_count.to_string(),
                stats.primary_wrong_size_reject_count.to_string(),
                stats.extra_input_count.to_string(),
                stats.extra_decoded_count.to_string(),
                stats.extra_rejected_count.to_string(),
                stats.extra_sampler_out_of_bounds_count.to_string(),
                stats.extra_correction_reject_count.to_string(),
                stats.extra_empty_dictionary_reject_count.to_string(),
                stats.extra_wrong_size_reject_count.to_string(),
                stats.extra_pregate_rejected_count.to_string(),
                stats.input_count().to_string(),
                stats.decoded_count().to_string(),
                stats.rejected_count().to_string(),
                stats.sampler_out_of_bounds_count().to_string(),
                stats.correction_reject_count().to_string(),
                stats.empty_dictionary_reject_count().to_string(),
                stats.wrong_size_reject_count().to_string(),
                stats.estimated_payload_sample_count().to_string(),
                stats.estimated_mean3x3_luma_load_count().to_string(),
                pass.added_detections.to_string(),
            ])?;
        }
    }
    writer.flush()?;
    Ok(())
}

fn write_external_cc_prep_csv(
    path: &Path,
    records: &[ExternalPrepRecord],
) -> Result<(), Box<dyn Error>> {
    let mut writer = csv::Writer::from_path(path)?;
    writer.write_record([
        "label",
        "mask_path",
        "mask_load_us",
        "cc_total_us",
        "cc_emit_runs_us",
        "cc_label_runs_us",
        "total_us",
        "runs",
        "labels",
        "mask_pixels",
    ])?;
    for record in records {
        writer.write_record([
            record.label.clone(),
            record.mask_path.display().to_string(),
            us(record.mask_load),
            us(record.cc_total),
            us(record.cc_emit_runs),
            us(record.cc_label_runs),
            us(record.total),
            record.runs.to_string(),
            record.labels.to_string(),
            record.mask_pixels.to_string(),
        ])?;
    }
    writer.flush()?;
    Ok(())
}

fn write_external_cc_prep_stats_csv(
    path: &Path,
    records: &[ExternalPrepRecord],
) -> Result<(), Box<dyn Error>> {
    let mut writer = csv::Writer::from_path(path)?;
    writer.write_record([
        "stage", "avg_ms", "p50_ms", "p90_ms", "p95_ms", "p99_ms", "max_ms",
    ])?;
    write_stage_stats(
        &mut writer,
        "external_mask_load",
        records.iter().map(|record| record.mask_load),
    )?;
    write_stage_stats(
        &mut writer,
        "external_cc_total",
        records.iter().map(|record| record.cc_total),
    )?;
    write_stage_stats(
        &mut writer,
        "external_cc_emit_runs",
        records.iter().map(|record| record.cc_emit_runs),
    )?;
    write_stage_stats(
        &mut writer,
        "external_cc_label_runs",
        records.iter().map(|record| record.cc_label_runs),
    )?;
    write_stage_stats(
        &mut writer,
        "external_prep_total",
        records.iter().map(|record| record.total),
    )?;
    writer.flush()?;
    Ok(())
}

fn write_stage_stats(
    writer: &mut csv::Writer<File>,
    name: &str,
    values: impl Iterator<Item = Duration>,
) -> Result<(), Box<dyn Error>> {
    let values = values.map(ms).collect::<Vec<_>>();
    writer.write_record([
        name.to_string(),
        format!("{:.6}", avg(&values)),
        format!("{:.6}", percentile(values.clone(), 0.50)),
        format!("{:.6}", percentile(values.clone(), 0.90)),
        format!("{:.6}", percentile(values.clone(), 0.95)),
        format!("{:.6}", percentile(values.clone(), 0.99)),
        format!("{:.6}", values.iter().copied().fold(0.0, f64::max)),
    ])?;
    Ok(())
}

fn write_work_stats_csv(path: &Path, records: &[RunRecord]) -> Result<(), Box<dyn Error>> {
    let mut writer = csv::Writer::from_path(path)?;
    writer.write_record(["metric", "avg", "p50", "p90", "p95", "p99", "max"])?;
    write_usize_stats(
        &mut writer,
        "mask_pixels",
        records.iter().map(|record| record.mask_pixels),
    )?;
    write_usize_stats(
        &mut writer,
        "mask_density_x10000",
        records.iter().map(|record| record.mask_density_x10000()),
    )?;
    write_usize_stats(
        &mut writer,
        "direct_active_cells",
        records.iter().map(|record| record.direct_active_cells),
    )?;
    write_usize_stats(
        &mut writer,
        "direct_full_active_cells",
        records.iter().map(|record| record.direct_full_active_cells),
    )?;
    write_usize_stats(
        &mut writer,
        "direct_partial_active_cells",
        records
            .iter()
            .map(|record| record.direct_partial_active_cells),
    )?;
    write_usize_stats(
        &mut writer,
        "direct_active_indices",
        records.iter().map(|record| record.direct_active_indices),
    )?;
    write_usize_stats(
        &mut writer,
        "cc_run_count",
        records.iter().map(|record| record.cc_run_count),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_run_count",
        records.iter().map(|record| record.trace_run_count),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_binary_run_count",
        records.iter().map(|record| record.trace_binary_run_count),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_fused_run_count",
        records.iter().map(|record| record.trace_fused_run_count),
    )?;
    write_usize_stats(
        &mut writer,
        "cc_label_count",
        records.iter().map(|record| record.cc_label_count),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_candidate_root_count",
        records
            .iter()
            .map(|record| record.trace_candidate_root_count),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_touched_root_count",
        records.iter().map(|record| record.trace_touched_root_count),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_candidate_geom_broad_runs_avoided",
        records
            .iter()
            .map(|record| record.trace_candidate_geom_broad_runs_avoided),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_candidate_geom_bounds_runs_scanned",
        records
            .iter()
            .map(|record| record.trace_candidate_geom_bounds_runs_scanned),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_candidate_geom_touched_roots",
        records
            .iter()
            .map(|record| record.trace_candidate_geom_touched_roots),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_candidate_geom_considered_roots",
        records
            .iter()
            .map(|record| record.trace_candidate_geom_considered_roots),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_candidate_geom_candidate_roots",
        records
            .iter()
            .map(|record| record.trace_candidate_geom_candidate_roots),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_candidate_geom_input_root_runs",
        records
            .iter()
            .map(|record| record.trace_candidate_geom_input_root_runs),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_candidate_geom_reused_root_runs",
        records
            .iter()
            .map(|record| record.trace_candidate_geom_reused_root_runs),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_candidate_geom_skipped_root_runs",
        records
            .iter()
            .map(|record| record.trace_candidate_geom_skipped_root_runs),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_candidate_geom_fallback_prebuild_skipped",
        records
            .iter()
            .map(|record| record.trace_candidate_geom_fallback_prebuild_skipped),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_candidate_geom_ready",
        records
            .iter()
            .map(|record| record.trace_candidate_geom_ready),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_pre_filter_run_count",
        records
            .iter()
            .map(|record| record.trace_pre_filter_run_count),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_post_filter_run_count",
        records
            .iter()
            .map(|record| record.trace_post_filter_run_count),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_support_filter_dropped_runs",
        records
            .iter()
            .map(|record| record.trace_support_filter_dropped_runs),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_support_filter_dropped_pixels",
        records
            .iter()
            .map(|record| record.trace_support_filter_dropped_pixels),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_same_candidate_rows",
        records
            .iter()
            .map(|record| record.trace_same_candidate_rows),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_same_hit_rows",
        records.iter().map(|record| record.trace_same_hit_rows),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_same_hit_runs",
        records.iter().map(|record| record.trace_same_hit_runs),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_label_new_count",
        records.iter().map(|record| record.trace_label_new_count),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_label_union_count",
        records.iter().map(|record| record.trace_label_union_count),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_label_find_count",
        records.iter().map(|record| record.trace_label_find_count),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_label_root_canonical_hit_count",
        records
            .iter()
            .map(|record| record.trace_label_root_canonical_hit_count),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_label_root_full_walk_count",
        records
            .iter()
            .map(|record| record.trace_label_root_full_walk_count),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_label_previous_scan_count",
        records
            .iter()
            .map(|record| record.trace_label_previous_scan_count),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_label_overlap_count",
        records
            .iter()
            .map(|record| record.trace_label_overlap_count),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_label_bound_update_count",
        records
            .iter()
            .map(|record| record.trace_label_bound_update_count),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_empty_active_band_skip_count",
        records
            .iter()
            .map(|record| record.trace_empty_active_band_skip_count),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_empty_active_row_skip_count",
        records
            .iter()
            .map(|record| record.trace_empty_active_row_skip_count),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_label_event_run_count",
        records
            .iter()
            .map(|record| record.trace_label_event_run_count),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_label_event_union_count",
        records
            .iter()
            .map(|record| record.trace_label_event_union_count),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_band_rows",
        records
            .iter()
            .map(|record| record.trace_emit_profile.band_rows),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_active_cells",
        records
            .iter()
            .map(|record| record.trace_emit_profile.active_cells),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_full_cells",
        records
            .iter()
            .map(|record| record.trace_emit_profile.full_cells),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_partial_cells",
        records
            .iter()
            .map(|record| record.trace_emit_profile.partial_cells),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_max_active_cells",
        records
            .iter()
            .map(|record| record.trace_emit_profile.max_active_cells),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_dispatch_full",
        records
            .iter()
            .map(|record| record.trace_emit_profile.dispatch_full),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_dispatch_quad3",
        records
            .iter()
            .map(|record| record.trace_emit_profile.dispatch_quad3),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_dispatch_quad4",
        records
            .iter()
            .map(|record| record.trace_emit_profile.dispatch_quad4),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_dispatch_oct",
        records
            .iter()
            .map(|record| record.trace_emit_profile.dispatch_oct),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_dispatch_pair_same",
        records
            .iter()
            .map(|record| record.trace_emit_profile.dispatch_pair_same),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_dispatch_pair_any",
        records
            .iter()
            .map(|record| record.trace_emit_profile.dispatch_pair_any),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_dispatch_single_partial",
        records
            .iter()
            .map(|record| record.trace_emit_profile.dispatch_single_partial),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_dispatch_cached_mask",
        records
            .iter()
            .map(|record| record.trace_emit_profile.dispatch_cached_mask),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_planned_bands",
        records
            .iter()
            .map(|record| record.trace_emit_profile.planned_bands),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_planned_active_cells",
        records
            .iter()
            .map(|record| record.trace_emit_profile.planned_active_cells),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_planned_row_runs",
        records
            .iter()
            .map(|record| record.trace_emit_profile.planned_row_runs),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_slab_vec_bands",
        records
            .iter()
            .map(|record| record.trace_emit_profile.slab_vec_bands),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_slab_vec_active_cells",
        records
            .iter()
            .map(|record| record.trace_emit_profile.slab_vec_active_cells),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_slab_vec_row_runs",
        records
            .iter()
            .map(|record| record.trace_emit_profile.slab_vec_row_runs),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_slab_vec_row_capacity_hint_total",
        records
            .iter()
            .map(|record| record.trace_emit_profile.slab_vec_row_capacity_hint_total),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_slab_vec_row_capacity_hint_max",
        records
            .iter()
            .map(|record| record.trace_emit_profile.slab_vec_row_capacity_hint_max),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_slab_vec_row_reserve_rows",
        records
            .iter()
            .map(|record| record.trace_emit_profile.slab_vec_row_reserve_rows),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_slab_vec_row_reserve_extra",
        records
            .iter()
            .map(|record| record.trace_emit_profile.slab_vec_row_reserve_extra),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_slab_vec_row_capacity_growth_rows",
        records
            .iter()
            .map(|record| record.trace_emit_profile.slab_vec_row_capacity_growth_rows),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_slab_vec_row_capacity_growth_extra",
        records
            .iter()
            .map(|record| record.trace_emit_profile.slab_vec_row_capacity_growth_extra),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_slab_bitset_bands",
        records
            .iter()
            .map(|record| record.trace_emit_profile.slab_bitset_bands),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_slab_bitset_active_cells",
        records
            .iter()
            .map(|record| record.trace_emit_profile.slab_bitset_active_cells),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_slab_bitset_row_runs",
        records
            .iter()
            .map(|record| record.trace_emit_profile.slab_bitset_row_runs),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_band_bucket_0_32_bands",
        records
            .iter()
            .map(|record| record.trace_emit_profile.band_bucket_0_32_bands),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_band_bucket_0_32_active_cells",
        records
            .iter()
            .map(|record| record.trace_emit_profile.band_bucket_0_32_active_cells),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_band_bucket_0_32_row_runs",
        records
            .iter()
            .map(|record| record.trace_emit_profile.band_bucket_0_32_row_runs),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_band_bucket_33_64_bands",
        records
            .iter()
            .map(|record| record.trace_emit_profile.band_bucket_33_64_bands),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_band_bucket_33_64_active_cells",
        records
            .iter()
            .map(|record| record.trace_emit_profile.band_bucket_33_64_active_cells),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_band_bucket_33_64_row_runs",
        records
            .iter()
            .map(|record| record.trace_emit_profile.band_bucket_33_64_row_runs),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_band_bucket_65_96_bands",
        records
            .iter()
            .map(|record| record.trace_emit_profile.band_bucket_65_96_bands),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_band_bucket_65_96_active_cells",
        records
            .iter()
            .map(|record| record.trace_emit_profile.band_bucket_65_96_active_cells),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_band_bucket_65_96_row_runs",
        records
            .iter()
            .map(|record| record.trace_emit_profile.band_bucket_65_96_row_runs),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_band_bucket_97_128_bands",
        records
            .iter()
            .map(|record| record.trace_emit_profile.band_bucket_97_128_bands),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_band_bucket_97_128_active_cells",
        records
            .iter()
            .map(|record| record.trace_emit_profile.band_bucket_97_128_active_cells),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_band_bucket_97_128_row_runs",
        records
            .iter()
            .map(|record| record.trace_emit_profile.band_bucket_97_128_row_runs),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_band_bucket_129_plus_bands",
        records
            .iter()
            .map(|record| record.trace_emit_profile.band_bucket_129_plus_bands),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_band_bucket_129_plus_active_cells",
        records
            .iter()
            .map(|record| record.trace_emit_profile.band_bucket_129_plus_active_cells),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_band_bucket_129_plus_row_runs",
        records
            .iter()
            .map(|record| record.trace_emit_profile.band_bucket_129_plus_row_runs),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_group_probe_attempts",
        records
            .iter()
            .map(|record| record.trace_emit_profile.group_probe_attempts),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_group_probe_successes",
        records
            .iter()
            .map(|record| record.trace_emit_profile.group_probe_successes),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_single_bitmask16_rows",
        records
            .iter()
            .map(|record| record.trace_emit_profile.single_bitmask16_rows),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_single_bitmask8_rows",
        records
            .iter()
            .map(|record| record.trace_emit_profile.single_bitmask8_rows),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_single_marker_rows",
        records
            .iter()
            .map(|record| record.trace_emit_profile.single_marker_rows),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_single_marker_runs",
        records
            .iter()
            .map(|record| record.trace_emit_profile.single_marker_runs),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_single_marker_pixels",
        records
            .iter()
            .map(|record| record.trace_emit_profile.single_marker_pixels),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_grouped_mask_rows",
        records
            .iter()
            .map(|record| record.trace_emit_profile.grouped_mask_rows),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_grouped_zero_masks",
        records
            .iter()
            .map(|record| record.trace_emit_profile.grouped_zero_masks),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_grouped_full_masks",
        records
            .iter()
            .map(|record| record.trace_emit_profile.grouped_full_masks),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_grouped_mixed_masks",
        records
            .iter()
            .map(|record| record.trace_emit_profile.grouped_mixed_masks),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_single16_zero_masks",
        records
            .iter()
            .map(|record| record.trace_emit_profile.single16_zero_masks),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_single16_full_masks",
        records
            .iter()
            .map(|record| record.trace_emit_profile.single16_full_masks),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_single16_mixed_masks",
        records
            .iter()
            .map(|record| record.trace_emit_profile.single16_mixed_masks),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_raw_zero_masks",
        records
            .iter()
            .map(|record| record.trace_emit_profile.raw_zero_masks),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_raw_full_masks",
        records
            .iter()
            .map(|record| record.trace_emit_profile.raw_full_masks),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_raw_mixed_masks",
        records
            .iter()
            .map(|record| record.trace_emit_profile.raw_mixed_masks),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_popcnt_le4_masks",
        records
            .iter()
            .map(|record| record.trace_emit_profile.popcnt_le4_masks),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_row_runs",
        records
            .iter()
            .map(|record| record.trace_emit_profile.row_runs),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_max_row_runs",
        records
            .iter()
            .map(|record| record.trace_emit_profile.max_row_runs),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_emit_rows_over_32_runs",
        records
            .iter()
            .map(|record| record.trace_emit_profile.rows_over_32_runs),
    )?;
    write_usize_stats(
        &mut writer,
        "compact_run_count",
        records.iter().map(|record| record.compact_run_count),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_roi_count",
        records.iter().map(|record| record.trace_roi_count),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_roi_scope_requested",
        records
            .iter()
            .map(|record| record.trace_roi_scope_requested),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_roi_scope_used",
        records.iter().map(|record| record.trace_roi_scope_used),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_roi_scope_full_frame",
        records
            .iter()
            .map(|record| record.trace_roi_scope_full_frame),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_roi_scope_selected_area_x1000",
        records
            .iter()
            .map(|record| record.trace_roi_scope_selected_area_x1000),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_roi_scope_union_area_x1000",
        records
            .iter()
            .map(|record| record.trace_roi_scope_union_area_x1000),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_roi_scope_summed_area_x1000",
        records
            .iter()
            .map(|record| record.trace_roi_scope_summed_area_x1000),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_roi_area_sum",
        records.iter().map(|record| record.trace_roi_area_sum),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_roi_area_avg",
        records.iter().map(|record| record.trace_roi_area_avg()),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_roi_area_union",
        records.iter().map(|record| record.trace_roi_area_union),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_roi_area_overlap",
        records.iter().map(|record| record.trace_roi_area_overlap()),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_roi_overlap_x1000",
        records
            .iter()
            .map(|record| record.trace_roi_overlap_x1000()),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_roi_area_max",
        records.iter().map(|record| record.trace_roi_area_max),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_roi_frame_coverage_x10000",
        records
            .iter()
            .map(|record| record.trace_roi_frame_coverage_x10000()),
    )?;
    write_usize_stats(
        &mut writer,
        "trace_roi_union_frame_coverage_x10000",
        records
            .iter()
            .map(|record| record.trace_roi_union_frame_coverage_x10000()),
    )?;
    write_usize_stats(
        &mut writer,
        "roi_quad_count_after_dedup",
        records
            .iter()
            .map(|record| record.roi_quad_count_after_dedup),
    )?;
    write_usize_stats(
        &mut writer,
        "primary_variant_quad_count",
        records
            .iter()
            .map(|record| record.primary_variant_quad_count),
    )?;
    write_usize_stats(
        &mut writer,
        "failed_local_source_quad_count",
        records
            .iter()
            .map(|record| record.failed_local_source_quad_count),
    )?;
    write_usize_stats(
        &mut writer,
        "failed_local_variant_quad_count",
        records
            .iter()
            .map(|record| record.failed_local_variant_quad_count),
    )?;
    write_usize_stats(
        &mut writer,
        "failed_local_split_generated_count",
        records
            .iter()
            .map(|record| record.failed_local_split_generated_count),
    )?;
    write_usize_stats(
        &mut writer,
        "failed_local_split_pregate_attempt_count",
        records
            .iter()
            .map(|record| record.failed_local_split_pregate_attempt_count),
    )?;
    write_usize_stats(
        &mut writer,
        "failed_local_split_pregate_reject_count",
        records
            .iter()
            .map(|record| record.failed_local_split_pregate_reject_count),
    )?;
    write_usize_stats(
        &mut writer,
        "failed_local_split_accept_count",
        records
            .iter()
            .map(|record| record.failed_local_split_accept_count),
    )?;
    for (kind_index, kind_name) in FAILED_LOCAL_SPLIT_KIND_NAMES.iter().enumerate() {
        write_usize_stats(
            &mut writer,
            &format!("failed_local_split_{kind_name}_attempt_count"),
            records
                .iter()
                .map(|record| record.failed_local_split_kind_attempt_counts[kind_index]),
        )?;
        write_usize_stats(
            &mut writer,
            &format!("failed_local_split_{kind_name}_accept_count"),
            records
                .iter()
                .map(|record| record.failed_local_split_kind_accept_counts[kind_index]),
        )?;
    }
    write_usize_stats(
        &mut writer,
        "base_extra_decode_quad_count",
        records
            .iter()
            .map(|record| record.base_extra_decode_quad_count),
    )?;
    write_usize_stats(
        &mut writer,
        "supplemental_decode_quad_count",
        records
            .iter()
            .map(|record| record.supplemental_decode_quad_count),
    )?;
    write_usize_stats(
        &mut writer,
        "decode_total_input_quads",
        records
            .iter()
            .map(|record| record.decode_total_input_count()),
    )?;
    write_usize_stats(
        &mut writer,
        "decode_total_estimated_mean3x3_luma_loads",
        records
            .iter()
            .map(|record| record.decode_total_estimated_luma_load_count()),
    )?;
    write_usize_stats(
        &mut writer,
        "candidate_quads_total",
        records.iter().map(|record| record.candidate_quads_total()),
    )?;
    write_usize_stats(
        &mut writer,
        "candidate_quads_per_detection_x100",
        records
            .iter()
            .map(|record| record.candidate_quads_per_detection_x100()),
    )?;
    writer.flush()?;
    Ok(())
}

fn write_usize_stats(
    writer: &mut csv::Writer<File>,
    name: &str,
    values: impl Iterator<Item = usize>,
) -> Result<(), Box<dyn Error>> {
    let values = values.map(|value| value as f64).collect::<Vec<_>>();
    writer.write_record([
        name.to_string(),
        format!("{:.3}", avg(&values)),
        format!("{:.3}", percentile(values.clone(), 0.50)),
        format!("{:.3}", percentile(values.clone(), 0.90)),
        format!("{:.3}", percentile(values.clone(), 0.95)),
        format!("{:.3}", percentile(values.clone(), 0.99)),
        format!("{:.3}", values.iter().copied().fold(0.0, f64::max)),
    ])?;
    Ok(())
}

fn print_run_report(records: &[RunRecord], output_dir: &Path) {
    println!("frames={}", records.len());
    println!(
        "total_detections={}",
        records
            .iter()
            .map(|record| record.detections)
            .sum::<usize>()
    );
    println!("output_dir={}", output_dir.display());
    for record in records.iter().take(10) {
        println!(
            "frame,{},{},{:.3}",
            record.label,
            record.detections,
            ms(record.detect)
        );
    }
}

fn add_label_bar(image: RgbImage, label: &str) -> RgbImage {
    let bar_h = 24;
    let mut out = RgbImage::from_pixel(image.width(), image.height() + bar_h, Rgb([20, 20, 20]));
    imageops::replace(&mut out, &image, 0, bar_h as i64);
    draw_text(&mut out, 6, 6, label, Rgb([255, 255, 255]), 1);
    out
}

fn write_contact_sheet(
    images: &[RgbImage],
    columns: u32,
    thumb_width: u32,
    path: &Path,
) -> Result<(), Box<dyn Error>> {
    if images.is_empty() {
        return Ok(());
    }
    let thumbs = images
        .iter()
        .map(|image| {
            let height = ((image.height() as f32) * (thumb_width as f32 / image.width() as f32))
                .round()
                .max(1.0) as u32;
            imageops::resize(image, thumb_width, height, imageops::FilterType::Lanczos3)
        })
        .collect::<Vec<_>>();
    let row_count = (thumbs.len() as u32).div_ceil(columns);
    let mut row_heights = Vec::with_capacity(row_count as usize);
    for row in 0..row_count {
        let start = (row * columns) as usize;
        let end = ((row + 1) * columns).min(thumbs.len() as u32) as usize;
        row_heights.push(
            thumbs[start..end]
                .iter()
                .map(RgbImage::height)
                .max()
                .unwrap_or(1),
        );
    }
    let sheet_height = row_heights.iter().sum::<u32>();
    let mut sheet = RgbImage::from_pixel(columns * thumb_width, sheet_height, Rgb([20, 20, 20]));
    let mut y = 0;
    for (row, row_h) in row_heights.iter().copied().enumerate() {
        for col in 0..columns as usize {
            let index = row * columns as usize + col;
            if let Some(thumb) = thumbs.get(index) {
                imageops::replace(
                    &mut sheet,
                    thumb,
                    (col as u32 * thumb_width) as i64,
                    y as i64,
                );
            }
        }
        y += row_h;
    }
    sheet.save(path)?;
    Ok(())
}

fn draw_text(image: &mut RgbImage, x: u32, y: u32, text: &str, color: Rgb<u8>, scale: u32) {
    let mut cursor_x = x;
    for ch in text.chars() {
        if let Some(glyph) = BASIC_FONTS.get(ch) {
            for (gy, row) in glyph.iter().enumerate() {
                for gx in 0..8 {
                    if (row >> gx) & 1 == 1 {
                        fill_rect(
                            image,
                            cursor_x + gx * scale,
                            y + gy as u32 * scale,
                            scale,
                            scale,
                            color,
                        );
                    }
                }
            }
        }
        cursor_x += 8 * scale + scale;
    }
}

fn fill_rect(image: &mut RgbImage, x: u32, y: u32, width: u32, height: u32, color: Rgb<u8>) {
    for yy in y..(y + height).min(image.height()) {
        for xx in x..(x + width).min(image.width()) {
            image.put_pixel(xx, yy, color);
        }
    }
}

fn us(duration: Duration) -> String {
    format!("{:.3}", duration.as_secs_f64() * 1_000_000.0)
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

fn percentile(mut values: Vec<f64>, percentile: f64) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    values.sort_by(f64::total_cmp);
    if values.len() == 1 {
        return values[0];
    }
    let pos = (values.len() - 1) as f64 * percentile;
    let lo = pos.floor() as usize;
    let hi = pos.ceil() as usize;
    if lo == hi {
        values[lo]
    } else {
        values[lo] * (hi as f64 - pos) + values[hi] * (pos - lo as f64)
    }
}
