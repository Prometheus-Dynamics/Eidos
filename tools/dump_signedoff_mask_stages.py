#!/usr/bin/env python3
import argparse
import csv
import hashlib
import importlib.util
from pathlib import Path

import cv2
import numpy as np


ROOT = Path(__file__).resolve().parents[1]
DEFAULT_LONG_SUMMARY = ROOT / "target/dim_quality_best_lateholefill_sheet_20260628_093803/component_excess_summary.csv"
DEFAULT_IMAGES = ROOT / "testing/aruco16h5_webcam_cases"

SIGNED_OFF_CONFIGS = {
    "best_isolated_mined": {
        "base": "long",
        "support": "dark_grad_abs",
        "close": 6,
        "pad": 0.0,
        "br": 0.08,
        "aspect": 2.0,
        "min_area": 8000,
        "max_br": 1.0,
        "min_support_components": 2,
        "max_area_ratio": 1.05,
        "max_aspect": 999.0,
        "max_fill": 1.0,
        "support_grow": 2,
        "post": "hull0+stripeinner1+hullwide2+watershed_guard1+grayseed_touch50+isolated_noise12+mined_residual1",
        "supp": "current_grid1",
    },
    "safe_lane60b1_cc16": {
        "base": "long",
        "support": "dark_grad_abs",
        "close": 6,
        "pad": 0.0,
        "br": 0.08,
        "aspect": 2.0,
        "min_area": 8000,
        "max_br": 1.0,
        "min_support_components": 2,
        "max_area_ratio": 1.05,
        "max_aspect": 999.0,
        "max_fill": 1.0,
        "support_grow": 2,
        "post": "hull0+stripeinner1+hullwide2+watershed_guard1+grayseed_touch50+isolated_noise12+mined_residual1+lane_texture_rel60_b1_cc16",
        "supp": "current_grid1",
    },
}


def load_module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


lane = load_module("probe_lane_guarded_support_replace", ROOT / "tools" / "probe_lane_guarded_support_replace.py")
smc = lane.smc
component_probe = lane.component_probe


def load_long_variant(path):
    with path.open() as f:
        rows = list(csv.DictReader(f))
    if not rows:
        raise RuntimeError(f"no rows in {path}")
    return rows[0]["variant"]


def mask_png(mask):
    return np.where(mask, 255, 0).astype(np.uint8)


def mask_sha(mask):
    return hashlib.sha256(np.ascontiguousarray(mask_png(mask)).tobytes()).hexdigest()


def write_mask(path, mask):
    path.parent.mkdir(parents=True, exist_ok=True)
    cv2.imwrite(str(path), mask_png(mask))


def write_gray(path, gray):
    path.parent.mkdir(parents=True, exist_ok=True)
    cv2.imwrite(str(path), gray)


def row_run_count(mask):
    total = 0
    for row in mask:
        padded = np.concatenate(([False], row, [False]))
        total += int(((~padded[:-1]) & padded[1:]).sum())
    return total


def component_stats(mask):
    count, _labels, stats = smc.cc(mask)
    areas = [int(stats[i, cv2.CC_STAT_AREA]) for i in range(1, count)]
    bboxes = [
        int(stats[i, cv2.CC_STAT_WIDTH]) * int(stats[i, cv2.CC_STAT_HEIGHT])
        for i in range(1, count)
    ]
    return {
        "components": count - 1,
        "pixels": int(mask.sum()),
        "row_runs": row_run_count(mask),
        "max_area": max(areas) if areas else 0,
        "max_bbox_area": max(bboxes) if bboxes else 0,
    }


def dump_stage(rows, out_dir, config_name, label, index, stage, mask, write_images):
    stats = component_stats(mask)
    sha = mask_sha(mask)
    if write_images:
        write_mask(out_dir / config_name / label / f"{index:02d}_{stage}.png", mask)
    rows.append(
        {
            "config": config_name,
            "label": label,
            "stage_index": index,
            "stage": stage,
            "sha256": sha,
            **stats,
        }
    )


def apply_post_ops_dump(mask, gray, evidence, post_ops, out_dir, config_name, label, rows, index, write_images):
    out = mask
    for op in [part for part in post_ops.split("+") if part]:
        out, metrics = lane.apply_post_ops(out, gray, evidence, op)
        index += 1
        dump_stage(rows, out_dir, config_name, label, index, f"post_{op}", out, write_images)
        rows[-1].update(metrics)
    return out, index


def run_one(gray, out_dir, config_name, config, label, long_variant, rows, write_images):
    anchor_core, evidence, anchor_pruned, anchor_anchorbox = component_probe.anchor.base_pipeline(gray)
    sau20_closed = smc.close_bool(smc.dark_sauvola_mask(gray, 20, 0.15, 3), 3)
    sau6_closed = smc.close_bool(smc.dark_sauvola_mask(gray, 6, 0.35, 0), 3)
    wolf12_closed = smc.close_bool(smc.dark_wolf_mask(gray, 12, 0.20, 3), 3)
    dump_stage(rows, out_dir, config_name, label, -12, "evidence_sau20_closed", sau20_closed, write_images)
    dump_stage(rows, out_dir, config_name, label, -12, "evidence_sau6_closed", sau6_closed, write_images)
    dump_stage(rows, out_dir, config_name, label, -12, "evidence_wolf12_closed", wolf12_closed, write_images)
    cell_b16_current = evidence["cell"]
    raw_evidence_current = evidence["dark"] | cell_b16_current
    cell_b16_d12_current = smc.dilate_bool(cell_b16_current, 12)
    cell_count_current, _cell_labels_current, cell_stats_current = smc.cc(cell_b16_d12_current)
    cell_max_area_ratio_current = 0.0
    for cell_label_current in range(1, cell_count_current):
        cell_max_area_ratio_current = max(
            cell_max_area_ratio_current,
            int(cell_stats_current[cell_label_current, cv2.CC_STAT_AREA]) / gray.size,
        )
    cell_b16_safe_area36_current = (
        cell_b16_d12_current if cell_max_area_ratio_current < 0.36 else np.zeros(gray.shape, bool)
    )
    cell_b16_active_current = smc.cell_active(gray, {}, 16, 8, "bright16", 10)
    cell_b16_active_frac_current = cell_b16_active_current.sum() / cell_b16_active_current.size
    support_g8_current = smc.dilate_bool(raw_evidence_current, 8)
    sau20_box_current = smc.fill_component_boxes(sau20_closed, 40, 0.08, 2)
    wolf20_grow_current = smc.dilate_bool(smc.dark_wolf_mask(gray, 20, 0.40, 3), 8)
    sau20_frac_current = int(sau20_box_current.sum()) / gray.size
    sau20_low_rescue_current = wolf20_grow_current if int(sau20_box_current.sum()) < gray.size * 0.04 else sau20_box_current
    sau20_tail_rescue_current = (
        sau20_low_rescue_current if (sau20_frac_current < 0.05 or sau20_frac_current > 0.50) else np.zeros(gray.shape, bool)
    )
    dump_stage(rows, out_dir, config_name, label, -11, "current_sau20_box", sau20_box_current, write_images)
    sau6_box_current = smc.fill_component_boxes(sau6_closed, 40, 0.08, 2)
    dump_stage(rows, out_dir, config_name, label, -11, "current_sau6_box", sau6_box_current, write_images)
    wolf_box_seed_guarded = smc.fill_component_boxes_seed_partition_guarded(wolf12_closed, 40, 0.08, 2, 0.32, 3)
    shadow_transform = component_probe.anchor.tgt.probe.support_clip_wolf_box(
        "shadowclip_m08_tb20_hicellguard_r12"
    )
    wolf_box_shadowclip = shadow_transform(
        wolf_box_seed_guarded,
        wolf12_closed,
        evidence["dark"],
        smc.pixel_edge_mask(gray, 12),
        raw_evidence_current,
        gray,
    )
    dump_stage(
        rows,
        out_dir,
        config_name,
        label,
        -11,
        "current_wolf_box_seed_guarded",
        wolf_box_seed_guarded,
        write_images,
    )
    dump_stage(rows, out_dir, config_name, label, -11, "current_wolf_box_shadowclip", wolf_box_shadowclip, write_images)
    wolf_frac_current = int(wolf_box_shadowclip.sum()) / gray.size
    wolf_count_current, _wolf_labels_current, wolf_stats_current = smc.cc(wolf_box_shadowclip)
    wolf_components_current = wolf_count_current - 1
    wolf_areas_current = [int(wolf_stats_current[i, cv2.CC_STAT_AREA]) for i in range(1, wolf_count_current)]
    wolf_max_area_current = max(wolf_areas_current) if wolf_areas_current else 0
    wolf_row_runs_current = smc.row_run_count(wolf_box_shadowclip)
    feature_a_current = (wolf_frac_current < 0.010) or (
        0 < wolf_components_current <= 10 and wolf_max_area_current < 50000
    ) or (wolf_row_runs_current > 2000 and wolf_max_area_current < 30000)
    feature_b_current = feature_a_current or (wolf_components_current <= 12 and cell_b16_active_frac_current < 0.20)
    noisy_mid_component_current = (
        0.14 <= wolf_frac_current <= 0.27
        and wolf_max_area_current >= 50000
        and cell_b16_active_frac_current < 0.24
        and wolf_row_runs_current < 2000
    )
    source_current = ((wolf_box_shadowclip | cell_b16_safe_area36_current) if feature_b_current else wolf_box_shadowclip) | sau20_tail_rescue_current
    noisemid_current = sau6_box_current if noisy_mid_component_current else source_current
    gated_current = smc.gated_shrink_large_components(noisemid_current, support_g8_current, "broad")
    cleaned_current = smc.remove_small_components(gated_current, 256)
    sparse_current = smc.compact_sparse_dark_components(
        cleaned_current,
        evidence["dark"],
        min_bbox_ratio=0.005,
        min_area=2048,
        max_dark_density=0.15,
        min_dark_row_runs_per_kpx=140.0,
        evidence_grow=8,
    )
    strip_current = smc.prune_elongated_dark_weak_strips(
        sparse_current,
        evidence["dark"],
        min_area=2048,
        min_bbox_ratio=0.050,
        min_aspect=3.0,
        max_dark_density=0.35,
    )
    strip_edge_current = smc.drop_low_edge_slab_components(
        strip_current,
        evidence["dark"],
        smc.pixel_edge_mask(gray, 12),
        frame_component_min=46,
        min_area=10000,
        min_bbox_ratio=0.012,
        max_edge_density=0.08,
        max_dark_density=0.28,
        min_weak_interior=0.12,
        max_edge_to_dark=0.40,
    )
    large_split_current = smc.projection_grid_split_evidence_gated(
        strip_edge_current,
        support_g8_current,
        min_area=4096,
        min_extent=96,
        min_bbox_ratio=0.150,
        band=3,
        trough_ratio=0.35,
        support_trough_ratio=0.30,
        depth=2,
    )
    small_nonedge_current = smc.projection_grid_split_evidence_windowed(
        large_split_current,
        support_g8_current,
        min_area=2048,
        min_extent=64,
        min_bbox_ratio=0.025,
        max_bbox_ratio=0.080,
        min_fill_ratio=0.75,
        max_fill_ratio=1.0,
        min_support_density=0.85,
        allow_touching_frame=False,
        band=3,
        trough_ratio=0.30,
        support_trough_ratio=0.30,
        depth=1,
    )
    m8_split_current = smc.seed_partition_windowed_components(
        small_nonedge_current,
        evidence["dark"],
        min_area=2048,
        min_bbox_ratio=0.085,
        max_bbox_ratio=0.110,
        min_fill_ratio=0.80,
        max_fill_ratio=0.90,
        min_support_density=0.20,
        allow_touching_frame=False,
        min_seed_components=3,
        boundary_band=1,
    )
    m8_clean_current = smc.remove_small_components(m8_split_current, 256)
    m8_clean_current = smc.remove_small_components(smc.open_bool(m8_clean_current, 2), 256)
    cell_tb_current = cell_b16_current & evidence["tb9"]
    anchored_current = smc.add_anchored_shape_components(
        m8_clean_current,
        cell_tb_current,
        evidence["dark"],
        min_area=2048,
        max_bbox_ratio=0.015,
        min_fill_ratio=0.35,
        max_fill_ratio=0.90,
        min_aspect=0.60,
        max_aspect=1.80,
        min_overlap=32,
        max_overlap_fraction=0.60,
        max_run_guard_runs_per_kpx=30.0,
        anchor_dilate=0,
    )
    touch_split_b10_current = smc.projection_grid_split(
        anchored_current,
        min_area=4096,
        min_extent=96,
        band=10,
        trough_ratio=0.28,
        depth=3,
        require_touching_frame=True,
    )
    two_stage_border_split_current = smc.projection_grid_split(
        touch_split_b10_current,
        min_area=4096,
        min_extent=96,
        band=10,
        trough_ratio=0.35,
        depth=2,
        edge_margin_frac=0.02,
        require_touching_frame=True,
    )
    support_touch_split_current = smc.projection_grid_split_evidence_gated(
        touch_split_b10_current,
        support_g8_current,
        min_area=4096,
        min_extent=96,
        min_bbox_ratio=0.015,
        band=10,
        trough_ratio=0.35,
        support_trough_ratio=0.55,
        depth=2,
        edge_margin_frac=0.02,
        require_touching_frame=True,
    )
    delta_hybrid_current = smc.add_delta_components_by_shape(
        two_stage_border_split_current,
        support_touch_split_current,
        evidence["grad10"],
        evidence["abs6"],
        min_area=300,
        max_area=1800,
        min_fill=0.70,
        max_fill=0.98,
        max_aspect_long=5.0,
        min_grad_density=0.94,
        min_abs_density=0.40,
        allow_touching_frame=False,
    )
    delta_hybrid_elongated_current = smc.add_elongated_repair_components(
        delta_hybrid_current,
        evidence["dark"],
        evidence["dark"],
        evidence["abs6"],
        evidence["grad10"],
        min_area=512,
        max_area=6000,
        max_bbox_ratio=0.0085,
        min_fill_ratio=0.65,
        min_aspect_long=2.5,
        min_dark_density=0.45,
        min_abs_density=0.0,
        min_grad_density=0.75,
        anchor_dilate=16,
        min_overlap=24,
    )
    edge_repair_source_current = evidence["dark"] & evidence["grad10"]
    edge_repaired_current = smc.add_touching_elongated_components(
        delta_hybrid_elongated_current,
        edge_repair_source_current,
        evidence["dark"],
        evidence["abs6"],
        evidence["grad10"],
        min_area=512,
        max_area=7000,
        min_bbox_ratio=0.0002,
        max_bbox_ratio=0.0120,
        min_fill_ratio=0.65,
        min_aspect_long=2.0,
        max_aspect_long=8.5,
        min_dark_density=0.20,
        min_abs_density=0.35,
        min_grad_density=0.75,
    )
    dark_grad_refined_current = smc.add_refined_dark_gradient_repair(
        edge_repaired_current,
        edge_repair_source_current,
        evidence["dark"],
        evidence["abs6"],
        evidence["grad10"],
        evidence["tb9"],
        cell_b16_current,
    )
    mild_source_current = evidence["grad10"] & evidence["abs6"] & (
        evidence["tb9"] | cell_b16_current | evidence["dark"]
    )
    dark_grad_mild_current = smc.add_mild_local_contrast_repair(
        dark_grad_refined_current,
        mild_source_current,
        evidence["abs6"],
        evidence["grad10"],
        evidence["tb9"],
        cell_b16_current,
    )
    mild_support_current = evidence["dark"] | cell_b16_current | (
        evidence["grad10"] & (evidence["abs6"] | evidence["tb9"])
    )
    final_touch_split_current = smc.projection_grid_split_evidence_gated(
        dark_grad_mild_current,
        mild_support_current,
        min_area=12000,
        min_extent=96,
        min_bbox_ratio=0.020,
        band=6,
        trough_ratio=0.28,
        support_trough_ratio=0.35,
        depth=1,
        edge_margin_frac=0.03,
        require_touching_frame=True,
    )
    low_dark_grad_fill_current = smc.fill_low_dark_high_gradient_taglike_components(
        final_touch_split_current,
        evidence["dark"],
        evidence["abs6"],
        evidence["grad10"],
        evidence["tb9"],
        cell_b16_current,
    )
    edge_fill_current = smc.fill_frame_touching_elongated_tag_strips(
        low_dark_grad_fill_current,
        evidence["dark"],
        evidence["abs6"],
        evidence["grad10"],
        evidence["tb9"],
        cell_b16_current,
    )
    strip_fill_current = smc.fill_internal_elongated_tag_strips(
        edge_fill_current,
        evidence["dark"],
        evidence["abs6"],
        evidence["grad10"],
        evidence["tb9"],
        cell_b16_current,
    )
    current_final_current = smc.remove_small_components(smc.open_bool(strip_fill_current, 1), 256)
    current_core_small = smc.remove_small_components(
        smc.prune_small_low_evidence_components(
            current_final_current,
            evidence["dark"],
            evidence["abs6"],
            evidence["tb9"],
            cell_b16_current,
        ),
        256,
    )
    current_core_manual = smc.remove_small_components(
        component_probe.anchor.tgt.next_probe.selected_core_cleanup(
            current_core_small,
            min_bbox_ratio=0.18,
            min_area=50000,
            core_dist=3.5,
            expand_radius=1,
            require_touch=True,
        ),
        256,
    )
    tight_core_aux, _tight_evidence_aux = component_probe.anchor.tgt.core_for_mode(
        gray, component_probe.anchor.tgt.TIGHT_MODE
    )
    dump_stage(rows, out_dir, config_name, label, -11, "current_source", source_current, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "current_noisemid", noisemid_current, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "current_gated", gated_current, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "current_cleaned", cleaned_current, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "current_sparse", sparse_current, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "current_strip", strip_current, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "current_strip_edge", strip_edge_current, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "current_large_split", large_split_current, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "current_small_nonedge", small_nonedge_current, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "current_m8_split", m8_split_current, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "current_m8_clean", m8_clean_current, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "current_anchored", anchored_current, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "current_touch_split_b10", touch_split_b10_current, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "current_two_stage_border_split", two_stage_border_split_current, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "current_support_touch_split", support_touch_split_current, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "current_delta_hybrid", delta_hybrid_current, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "current_delta_hybrid_elongated", delta_hybrid_elongated_current, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "current_edge_repair_source", edge_repair_source_current, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "current_edge_repaired", edge_repaired_current, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "current_dark_grad_refined", dark_grad_refined_current, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "current_mild_source", mild_source_current, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "current_dark_grad_mild", dark_grad_mild_current, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "current_mild_support", mild_support_current, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "current_final_touch_split", final_touch_split_current, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "current_low_dark_grad_fill", low_dark_grad_fill_current, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "current_edge_fill", edge_fill_current, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "current_strip_fill", strip_fill_current, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "current_final", current_final_current, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "current_core_small", current_core_small, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "current_core", current_core_manual, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "tight_core", tight_core_aux, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "current_wolf20_grow", wolf20_grow_current, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "current_sau20_tail_rescue", sau20_tail_rescue_current, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "current_cell_b16_d12", cell_b16_d12_current, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "current_raw_evidence", raw_evidence_current, write_images)
    dump_stage(rows, out_dir, config_name, label, -11, "current_support_g8", support_g8_current, write_images)
    for evidence_name in ("dark", "cell", "grad8", "grad10", "abs5", "abs6", "tb7", "tb9"):
        dump_stage(
            rows,
            out_dir,
            config_name,
            label,
            -10,
            f"evidence_{evidence_name}",
            evidence[evidence_name],
            write_images,
        )
    dump_stage(
        rows,
        out_dir,
        config_name,
        label,
        -10,
        "evidence_edge12",
        smc.pixel_edge_mask(gray, 12),
        write_images,
    )
    dump_stage(
        rows,
        out_dir,
        config_name,
        label,
        -9,
        "marker_core",
        component_probe.anchor.tgt.marker_core(evidence),
        write_images,
    )
    dump_stage(rows, out_dir, config_name, label, -5, "anchor_core", anchor_core, write_images)
    dump_stage(rows, out_dir, config_name, label, -4, "anchor_pruned", anchor_pruned, write_images)
    dump_stage(rows, out_dir, config_name, label, -3, "anchor_anchorbox", anchor_anchorbox, write_images)
    anchor_seedgrow_r14 = component_probe.anchorbox_seed_grow_replace(anchor_pruned, evidence, grow_radius=14)
    dump_stage(rows, out_dir, config_name, label, -2, "anchor_seedgrow_r14", anchor_seedgrow_r14, write_images)
    current = None
    if config["supp"].startswith("current_"):
        current = lane.build_current(gray)
        dump_stage(rows, out_dir, config_name, label, 1, "current_aux", current, write_images)

    base = lane.build_component(gray, long_variant)
    dump_stage(rows, out_dir, config_name, label, 2, "base_long", base, write_images)

    support = lane.support_mask(evidence, config["support"])
    dump_stage(rows, out_dir, config_name, label, 3, f"support_{config['support']}", support, write_images)

    candidate, lane_metrics = lane.lane_guarded_support_replace(
        base,
        support,
        close_radius=config["close"],
        pad_fraction=config["pad"],
        min_area=config["min_area"],
        min_bbox_ratio=config["br"],
        max_bbox_ratio=config["max_br"],
        min_aspect=config["aspect"],
        max_aspect=config["max_aspect"],
        max_fill=config["max_fill"],
        min_support_components=config["min_support_components"],
        max_area_ratio=config["max_area_ratio"],
        support_grow=config["support_grow"],
    )
    dump_stage(rows, out_dir, config_name, label, 4, "lane_guarded_support_replace", candidate, write_images)
    rows[-1].update(lane_metrics)

    candidate, index = apply_post_ops_dump(
        candidate,
        gray,
        evidence,
        config["post"],
        out_dir,
        config_name,
        label,
        rows,
        4,
        write_images,
    )
    if config["supp"]:
        if current is None:
            current = lane.build_current(gray)
        candidate, supplement_metrics = lane.apply_supplement(candidate, current, config["supp"])
        index += 1
        dump_stage(rows, out_dir, config_name, label, index, f"supp_{config['supp']}", candidate, write_images)
        rows[-1].update(supplement_metrics)

    return candidate


def write_csv(path, rows):
    if not rows:
        return
    keys = []
    for row in rows:
        for key in row:
            if key not in keys:
                keys.append(key)
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=keys)
        writer.writeheader()
        writer.writerows(rows)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--images", type=Path, default=DEFAULT_IMAGES)
    parser.add_argument("--long-summary", type=Path, default=DEFAULT_LONG_SUMMARY)
    parser.add_argument("--out-dir", type=Path, required=True)
    parser.add_argument("--ids", default=None, help="Comma-separated image ids. Defaults to all manifest images.")
    parser.add_argument("--config", action="append", choices=sorted(SIGNED_OFF_CONFIGS), default=None)
    parser.add_argument("--no-images", action="store_true")
    parser.add_argument("--write-inputs", action="store_true", help="Write exact grayscale inputs even when --no-images is set.")
    args = parser.parse_args()

    long_variant = load_long_variant(args.long_summary)
    configs = args.config or ["best_isolated_mined", "safe_lane60b1_cc16"]
    wanted = set(args.ids.split(",")) if args.ids else None
    args.out_dir.mkdir(parents=True, exist_ok=True)

    rows = []
    final_rows = []
    for manifest_row in smc.read_manifest(args.images):
        label = manifest_row["id"]
        if wanted and label not in wanted:
            continue
        gray = smc.load_gray(args.images, manifest_row)
        if not args.no_images or args.write_inputs:
            write_gray(args.out_dir / "_input" / f"{label}.png", gray)
        for config_name in configs:
            final = run_one(
                gray,
                args.out_dir,
                config_name,
                SIGNED_OFF_CONFIGS[config_name],
                label,
                long_variant,
                rows,
                not args.no_images,
            )
            final_rows.append(
                {
                    "config": config_name,
                    "label": label,
                    "final_sha256": mask_sha(final),
                    **component_stats(final),
                }
            )
    write_csv(args.out_dir / "stage_hashes.csv", rows)
    write_csv(args.out_dir / "final_hashes.csv", final_rows)
    print(args.out_dir)


if __name__ == "__main__":
    main()
