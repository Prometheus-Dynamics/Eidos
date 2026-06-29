#!/usr/bin/env python3
import argparse
import importlib.util
import re
from pathlib import Path

import cv2
import numpy as np


ROOT = Path(__file__).resolve().parents[1]
SMC_PATH = ROOT / "tools" / "score_mask_candidates.py"
spec = importlib.util.spec_from_file_location("score_mask_candidates", SMC_PATH)
smc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(smc)


def support_clip_wolf_box(mode):
    if mode == "baseline":
        return None

    split_modes = {
        "split_dark_b6": ("dark", 6, 0.28, 0.35, 2),
        "split_dark_b10": ("dark", 10, 0.28, 0.35, 2),
        "split_raw_b6": ("raw", 6, 0.28, 0.35, 2),
        "split_raw_b10": ("raw", 10, 0.28, 0.35, 2),
        "split_raw_soft_b10": ("raw", 10, 0.35, 0.45, 1),
        "seedpart_dark_b1": ("dark", 1),
        "seedpart_dark_b2": ("dark", 2),
        "seedpart_raw_b1": ("raw", 1),
    }
    if mode in split_modes:
        split_params = split_modes[mode]

        def transform(wolf_box, wolf_raw, dark_evidence, edge12_evidence, raw_evidence, gray):
            if mode.startswith("seedpart_"):
                source_name, boundary = split_params
                seed = dark_evidence if source_name == "dark" else raw_evidence
                return smc.seed_partition_large_components(
                    wolf_box,
                    seed,
                    min_bbox_ratio=0.020,
                    min_seed_components=2,
                    boundary_band=boundary,
                )

            source_name, band, trough, support_trough, depth = split_params
            support = dark_evidence if source_name == "dark" else raw_evidence
            return smc.projection_grid_split_evidence_gated(
                wolf_box,
                support,
                min_area=4096,
                min_extent=96,
                min_bbox_ratio=0.020,
                band=band,
                trough_ratio=trough,
                support_trough_ratio=support_trough,
                depth=depth,
                edge_margin_frac=0.03,
                require_touching_frame=True,
            )

        return transform

    dir_modes = {
        "dirclip_m04_r12": (0.040, 12, "support"),
        "dirclip_m06_r12": (0.060, 12, "support"),
        "dirclip_m08_r12": (0.080, 12, "support"),
        "dirclip_m04_raw_r12": (0.040, 12, "raw"),
        "dirclip_m06_raw_r12": (0.060, 12, "raw"),
    }
    if mode in dir_modes:
        min_hv_threshold, grow, source_name = dir_modes[mode]

        def transform(wolf_box, wolf_raw, dark_evidence, edge12_evidence, raw_evidence, gray):
            g16 = gray.astype(np.int16)
            h_edge = np.zeros(gray.shape, bool)
            v_edge = np.zeros(gray.shape, bool)
            horizontal = np.abs(np.diff(g16, axis=1)) >= 12
            vertical = np.abs(np.diff(g16, axis=0)) >= 12
            h_edge[:, 1:] |= horizontal
            h_edge[:, :-1] |= horizontal
            v_edge[1:, :] |= vertical
            v_edge[:-1, :] |= vertical
            support = raw_evidence if source_name == "support" else wolf_raw
            grown = smc.dilate_bool(support, grow) if grow > 0 else support
            count, labels, stats = smc.cc(wolf_box)
            out = wolf_box.copy()
            frame_area = wolf_box.size
            for label in range(1, count):
                x = int(stats[label, cv2.CC_STAT_LEFT])
                y = int(stats[label, cv2.CC_STAT_TOP])
                w = int(stats[label, cv2.CC_STAT_WIDTH])
                h = int(stats[label, cv2.CC_STAT_HEIGHT])
                area = int(stats[label, cv2.CC_STAT_AREA])
                bbox_ratio = (w * h) / frame_area
                touches_frame = (
                    x == 0 or y == 0 or x + w == wolf_box.shape[1] or y + h == wolf_box.shape[0]
                )
                if not touches_frame or area < 10000 or bbox_ratio < 0.018:
                    continue
                comp = labels[y : y + h, x : x + w] == label
                h_density = int((h_edge[y : y + h, x : x + w] & comp).sum()) / max(1, area)
                v_density = int((v_edge[y : y + h, x : x + w] & comp).sum()) / max(1, area)
                if min(h_density, v_density) > min_hv_threshold:
                    continue
                clipped = grown[y : y + h, x : x + w] & comp
                if int(clipped.sum()) < 256:
                    continue
                crop = out[y : y + h, x : x + w]
                crop[comp] = False
                crop[clipped] = True
            return out

        return transform

    shadow_modes = {
        "shadowclip_m08_tb15_r12": (0.080, 0.15, 12),
        "shadowclip_m10_tb15_r12": (0.100, 0.15, 12),
        "shadowclip_m08_tb20_r12": (0.080, 0.20, 12),
        "shadowclip_m10_tb20_r12": (0.100, 0.20, 12),
        "shadowclip_m08_tb20_hicellguard_r12": (0.080, 0.20, 12),
        "shadowclip_m10_tb20_hicellguard_r12": (0.100, 0.20, 12),
    }
    if mode in shadow_modes:
        min_hv_threshold, min_tb_density, grow = shadow_modes[mode]

        def transform(wolf_box, wolf_raw, dark_evidence, edge12_evidence, raw_evidence, gray):
            g16 = gray.astype(np.int16)
            h_edge = np.zeros(gray.shape, bool)
            v_edge = np.zeros(gray.shape, bool)
            horizontal = np.abs(np.diff(g16, axis=1)) >= 12
            vertical = np.abs(np.diff(g16, axis=0)) >= 12
            h_edge[:, 1:] |= horizontal
            h_edge[:, :-1] |= horizontal
            v_edge[1:, :] |= vertical
            v_edge[:-1, :] |= vertical
            abs_soft = smc.local_contrast_mask(gray, 8, 6, "absmean")
            tb_soft = smc.local_contrast_mask(gray, 8, 9, "tophat_blackhat")
            grown = smc.dilate_bool(raw_evidence, grow)
            count, labels, stats = smc.cc(wolf_box)
            out = wolf_box.copy()
            frame_area = wolf_box.size
            for label in range(1, count):
                x = int(stats[label, cv2.CC_STAT_LEFT])
                y = int(stats[label, cv2.CC_STAT_TOP])
                w = int(stats[label, cv2.CC_STAT_WIDTH])
                h = int(stats[label, cv2.CC_STAT_HEIGHT])
                area = int(stats[label, cv2.CC_STAT_AREA])
                bbox_ratio = (w * h) / frame_area
                touches_frame = (
                    x == 0 or y == 0 or x + w == wolf_box.shape[1] or y + h == wolf_box.shape[0]
                )
                if not touches_frame or area < 10000 or bbox_ratio < 0.018:
                    continue
                comp = labels[y : y + h, x : x + w] == label
                h_density = int((h_edge[y : y + h, x : x + w] & comp).sum()) / max(1, area)
                v_density = int((v_edge[y : y + h, x : x + w] & comp).sum()) / max(1, area)
                if min(h_density, v_density) > min_hv_threshold:
                    continue
                abs_density = int((abs_soft[y : y + h, x : x + w] & comp).sum()) / max(1, area)
                tb_density = int((tb_soft[y : y + h, x : x + w] & comp).sum()) / max(1, area)
                cell_density = int((raw_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
                if "hicellguard" in mode and tb_density >= 0.75 and cell_density >= 0.40:
                    continue
                if abs_density < 0.18 or tb_density < min_tb_density:
                    continue
                clipped = grown[y : y + h, x : x + w] & comp
                if int(clipped.sum()) < 256:
                    continue
                crop = out[y : y + h, x : x + w]
                crop[comp] = False
                crop[clipped] = True
            return out

        return transform

    params = {
        "clip_slab_r8": (0.020, 0.12, 8, "support"),
        "clip_slab_r12": (0.020, 0.12, 12, "support"),
        "clip_slab_raw_r8": (0.020, 0.12, 8, "raw"),
        "clip_slab_raw_r12": (0.020, 0.12, 12, "raw"),
        "clip_big_r12": (0.040, 0.14, 12, "support"),
        "clip_big_raw_r12": (0.040, 0.14, 12, "raw"),
        "border_weak_r6": (0.020, 0.12, 6, "border_weak"),
        "border_weak_r10": (0.020, 0.12, 10, "border_weak"),
        "border_weak_r14": (0.020, 0.12, 14, "border_weak"),
        "border_weak_r18": (0.020, 0.12, 18, "border_weak"),
        "border_weak_big_r10": (0.040, 0.14, 10, "border_weak"),
        "border_weak_big_r14": (0.040, 0.14, 14, "border_weak"),
        "border_weak_huge_r14": (0.060, 0.16, 14, "border_weak"),
    }[mode]
    min_bbox_ratio, max_edge_density, grow, source_name = params

    def transform(wolf_box, wolf_raw, dark_evidence, edge12_evidence, raw_evidence, gray):
        count, labels, stats = smc.cc(wolf_box)
        out = wolf_box.copy()
        support = raw_evidence if source_name in ("support", "border_weak") else wolf_raw
        grown = smc.dilate_bool(support, grow) if grow > 0 else support
        frame_area = wolf_box.size
        for label in range(1, count):
            x = int(stats[label, cv2.CC_STAT_LEFT])
            y = int(stats[label, cv2.CC_STAT_TOP])
            w = int(stats[label, cv2.CC_STAT_WIDTH])
            h = int(stats[label, cv2.CC_STAT_HEIGHT])
            area = int(stats[label, cv2.CC_STAT_AREA])
            bbox_ratio = (w * h) / frame_area
            touches_frame = x == 0 or y == 0 or x + w == wolf_box.shape[1] or y + h == wolf_box.shape[0]
            if not touches_frame or area < 10000 or bbox_ratio < min_bbox_ratio:
                continue
            comp = labels[y : y + h, x : x + w] == label
            edge_density = int((edge12_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
            if edge_density > max_edge_density:
                continue
            if source_name == "border_weak":
                strong = grown[y : y + h, x : x + w] & comp
                weak = comp & ~strong
                weak_count, weak_labels, _ = smc.cc(weak)
                remove = np.zeros(weak.shape, bool)
                for weak_label in range(1, weak_count):
                    weak_comp = weak_labels == weak_label
                    yy, xx = np.nonzero(weak_comp)
                    if yy.size == 0:
                        continue
                    touches_image_frame = (
                        (x == 0 and int(xx.min()) == 0)
                        or (y == 0 and int(yy.min()) == 0)
                        or (x + w == wolf_box.shape[1] and int(xx.max()) == w - 1)
                        or (y + h == wolf_box.shape[0] and int(yy.max()) == h - 1)
                    )
                    if touches_image_frame:
                        remove |= weak_comp
                clipped = comp & ~remove
            else:
                clipped = grown[y : y + h, x : x + w] & comp
            if int(clipped.sum()) < 256:
                continue
            crop = out[y : y + h, x : x + w]
            crop[comp] = False
            crop[clipped] = True
        return out

    return transform


def filter_cell_slab_components(cell_mask, dark_evidence, edge_evidence, options, prefix=""):
    mode = options.get(f"{prefix}cell_slab_guard")
    if not mode:
        return cell_mask

    count, labels, stats = smc.cc(cell_mask)
    out = cell_mask.copy()
    frame_area = cell_mask.size
    height, width = cell_mask.shape
    min_bbox_ratio = float(options.get(f"{prefix}cell_slab_min_bbox", 0.18))
    min_area = int(options.get(f"{prefix}cell_slab_min_area", 20000))
    max_dark_density = float(options.get(f"{prefix}cell_slab_max_dark_density", 0.22))
    max_edge_density = float(options.get(f"{prefix}cell_slab_max_edge_density", 0.10))
    grow = int(options.get(f"{prefix}cell_slab_regrow", 8))
    min_keep_fraction = float(options.get(f"{prefix}cell_slab_min_keep", 0.08))

    support_kind = options.get(f"{prefix}cell_slab_support", "dark_edge")
    if support_kind == "dark":
        support = dark_evidence
    elif support_kind == "edge":
        support = edge_evidence
    else:
        support = dark_evidence | edge_evidence
    grown_support = smc.dilate_bool(support, grow) if grow > 0 else support
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        touches = x == 0 or y == 0 or x + w == width or y + h == height
        if not touches or area < min_area or bbox_ratio < min_bbox_ratio:
            continue

        comp = labels[y : y + h, x : x + w] == label
        dark_density = int((dark_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        edge_density = int((edge_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        if dark_density > max_dark_density or edge_density > max_edge_density:
            continue

        clipped = grown_support[y : y + h, x : x + w] & comp
        kept = int(clipped.sum())
        if kept < max(256, int(area * min_keep_fraction)):
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[clipped] = True
    return smc.remove_small_components(out, 256)


def rebuild_wolf_touch_components(wolf_box, wolf_raw, dark_evidence, edge_evidence, options):
    if not options.get("wolf_touch_rebuild"):
        return wolf_box

    count, labels, stats = smc.cc(wolf_box)
    out = wolf_box.copy()
    frame_area = wolf_box.size
    height, width = wolf_box.shape
    min_bbox_ratio = float(options.get("wolf_touch_min_bbox", 0.08))
    max_bbox_ratio = float(options.get("wolf_touch_max_bbox", 0.16))
    min_area = int(options.get("wolf_touch_min_area", 20000))
    grow = int(options.get("wolf_touch_regrow", 4))
    min_keep_fraction = float(options.get("wolf_touch_min_keep", 0.20))
    max_keep_fraction = float(options.get("wolf_touch_max_keep", 0.95))
    min_dark_density = float(options.get("wolf_touch_min_dark_density", 0.20))
    min_edge_density = float(options.get("wolf_touch_min_edge_density", 0.0))
    support_kind = options.get("wolf_touch_support", "wolf")
    if support_kind == "dark":
        support = dark_evidence
    elif support_kind == "dark_edge":
        support = dark_evidence | edge_evidence
    else:
        support = wolf_raw
    grown_support = smc.dilate_bool(support, grow) if grow > 0 else support

    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        touches = x == 0 or y == 0 or x + w == width or y + h == height
        if (
            not touches
            or area < min_area
            or bbox_ratio < min_bbox_ratio
            or bbox_ratio > max_bbox_ratio
        ):
            continue

        comp = labels[y : y + h, x : x + w] == label
        dark_density = int((dark_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        edge_density = int((edge_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        if dark_density < min_dark_density:
            continue
        if edge_density < min_edge_density:
            continue

        clipped = grown_support[y : y + h, x : x + w] & comp
        kept = int(clipped.sum())
        if kept < max(256, int(area * min_keep_fraction)):
            continue
        if kept > int(area * max_keep_fraction):
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[clipped] = True
    return smc.remove_small_components(out, 256)


def build_current_best(gray, wolf_transform=None, options=None):
    options = options or {}
    return_stage = options.get("return_stage")
    stats_cache = {}
    sau20_closed = smc.close_bool(smc.dark_sauvola_mask(gray, 20, 0.15, 3), 3)
    sau6_closed = smc.close_bool(smc.dark_sauvola_mask(gray, 6, 0.35, 0), 3)
    wolf12_closed = smc.close_bool(smc.dark_wolf_mask(gray, 12, 0.20, 3), 3)
    sau20_box = smc.fill_component_boxes(sau20_closed, 40, 0.08, 2)
    sau6_box = smc.fill_component_boxes(sau6_closed, 40, 0.08, 2)
    cell_b16 = smc.expand_cells(
        smc.cell_active(gray, stats_cache, 16, 8, "bright16", 10), gray.shape, 16, 8
    )
    cell_b16_d12 = smc.dilate_bool(cell_b16, 12)
    cell_count, _, cell_stats = smc.cc(cell_b16_d12)
    frame_area = gray.size
    cell_max_area_ratio = 0.0
    for cell_label in range(1, cell_count):
        cell_max_area_ratio = max(
            cell_max_area_ratio, int(cell_stats[cell_label, cv2.CC_STAT_AREA]) / frame_area
        )
    cell_safe_area = float(options.get("cell_safe_area", 0.36))
    cell_b16_safe_area36 = (
        cell_b16_d12 if cell_max_area_ratio < cell_safe_area else np.zeros(gray.shape, bool)
    )
    cell_b16_active = smc.cell_active(gray, stats_cache, 16, 8, "bright16", 10)
    cell_b16_active_frac = cell_b16_active.sum() / cell_b16_active.size

    sau20_frac = int(sau20_box.sum()) / gray.size
    wolf20_grow = smc.dilate_bool(smc.dark_wolf_mask(gray, 20, 0.40, 3), 8)
    sau20_low_rescue = wolf20_grow if int(sau20_box.sum()) < gray.size * 0.04 else sau20_box
    sau20_tail_rescue = (
        sau20_low_rescue if (sau20_frac < 0.05 or sau20_frac > 0.50) else np.zeros(gray.shape, bool)
    )

    dark_evidence = wolf12_closed | sau20_closed | sau6_closed
    raw_evidence = dark_evidence | cell_b16
    edge12_evidence = smc.pixel_edge_mask(gray, 12)
    cell_b16_safe_area36 = filter_cell_slab_components(
        cell_b16_safe_area36, dark_evidence, edge12_evidence, options
    )
    cell_b16_safe_area36 = filter_cell_slab_components(
        cell_b16_safe_area36, dark_evidence, edge12_evidence, options, prefix="cell_slab2_"
    )
    support = smc.dilate_bool(raw_evidence, 8)

    wolf_guard_bbox = float(options.get("wolf_guard_bbox", 0.38))
    wolf_boundary = int(options.get("wolf_boundary", 1))
    wolf_box = smc.fill_component_boxes_seed_partition_guarded(
        wolf12_closed, 40, 0.08, 2, wolf_guard_bbox, wolf_boundary
    )
    if wolf_transform is not None:
        wolf_box = wolf_transform(
            wolf_box, wolf12_closed, dark_evidence, edge12_evidence, raw_evidence, gray
        )
    wolf_box = rebuild_wolf_touch_components(
        wolf_box, wolf12_closed, dark_evidence, edge12_evidence, options
    )

    wolf_frac = int(wolf_box.sum()) / gray.size
    wolf_count, _, wolf_stats = smc.cc(wolf_box)
    wolf_components = wolf_count - 1
    wolf_areas = [int(wolf_stats[i, cv2.CC_STAT_AREA]) for i in range(1, wolf_count)]
    wolf_max_area = max(wolf_areas) if wolf_areas else 0
    wolf_row_runs = smc.row_run_count(wolf_box)
    feature_a = (wolf_frac < 0.010) or (
        0 < wolf_components <= 10 and wolf_max_area < 50000
    ) or (wolf_row_runs > 2000 and wolf_max_area < 30000)
    feature_b_cell_frac = float(options.get("feature_b_cell_frac", 0.20))
    feature_b = feature_a or (wolf_components <= 12 and cell_b16_active_frac < feature_b_cell_frac)
    noisy_mid_component = (
        0.14 <= wolf_frac <= 0.27
        and wolf_max_area >= 50000
        and cell_b16_active_frac < 0.24
        and wolf_row_runs < 2000
    )
    source = ((wolf_box | cell_b16_safe_area36) if feature_b else wolf_box) | sau20_tail_rescue
    noisemid = sau6_box if noisy_mid_component else source
    gated = smc.gated_shrink_large_components(noisemid, support, "broad")
    cleaned = smc.remove_small_components(gated, 256)
    sparse = smc.compact_sparse_dark_components(
        cleaned,
        dark_evidence,
        min_bbox_ratio=0.005,
        min_area=2048,
        max_dark_density=0.15,
        min_dark_row_runs_per_kpx=140.0,
        evidence_grow=8,
    )
    strip = smc.prune_elongated_dark_weak_strips(
        sparse,
        dark_evidence,
        min_area=2048,
        min_bbox_ratio=0.050,
        min_aspect=3.0,
        max_dark_density=0.35,
    )
    strip_edge = smc.drop_low_edge_slab_components(
        strip,
        dark_evidence,
        edge12_evidence,
        frame_component_min=46,
        min_area=10000,
        min_bbox_ratio=0.012,
        max_edge_density=0.08,
        max_dark_density=0.28,
        min_weak_interior=0.12,
        max_edge_to_dark=0.40,
    )
    if options.get("open_strip_edge"):
        strip_edge = smc.remove_small_components(
            smc.open_bool(strip_edge, int(options.get("open_strip_edge"))), 256
        )
    if return_stage == "strip_edge":
        return smc.remove_small_components(strip_edge, 256)

    large_split = smc.projection_grid_split_evidence_gated(
        strip_edge,
        support,
        min_area=4096,
        min_extent=96,
        min_bbox_ratio=0.150,
        band=3,
        trough_ratio=0.35,
        support_trough_ratio=0.30,
        depth=2,
    )
    if return_stage == "large_split":
        return smc.remove_small_components(large_split, 256)
    small_nonedge = smc.projection_grid_split_evidence_windowed(
        large_split,
        support,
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
    if return_stage == "small_nonedge":
        return smc.remove_small_components(small_nonedge, 256)
    m8_split = smc.seed_partition_windowed_components(
        small_nonedge,
        dark_evidence,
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
    m8_clean = smc.remove_small_components(m8_split, 256)
    if options.get("open_m8"):
        m8_clean = smc.remove_small_components(
            smc.open_bool(m8_clean, int(options.get("open_m8"))), 256
        )
    if return_stage == "m8_clean":
        return m8_clean
    cell_tb = cell_b16 & smc.local_contrast_mask(gray, 8, 9, "tophat_blackhat")
    anchored = smc.add_anchored_shape_components(
        m8_clean,
        cell_tb,
        dark_evidence,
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
    if options.get("open_anchored"):
        anchored = smc.remove_small_components(
            smc.open_bool(anchored, int(options.get("open_anchored"))), 256
        )
    if return_stage == "anchored":
        return smc.remove_small_components(anchored, 256)
    grad_soft = smc.local_contrast_mask(gray, 8, 10, "gradient")
    abs_soft = smc.local_contrast_mask(gray, 8, 6, "absmean")
    tb_soft = smc.local_contrast_mask(gray, 8, 9, "tophat_blackhat")
    touch_split_b10 = smc.projection_grid_split(
        anchored,
        min_area=int(options.get("touch_split_min_area", 4096)),
        min_extent=int(options.get("touch_split_min_extent", 96)),
        band=int(options.get("touch_split_band", 10)),
        trough_ratio=float(options.get("touch_split_trough", 0.28)),
        depth=int(options.get("touch_split_depth", 3)),
        require_touching_frame=True,
    )
    if options.get("open_touch_split"):
        touch_split_b10 = smc.remove_small_components(
            smc.open_bool(touch_split_b10, int(options.get("open_touch_split"))), 256
        )
    if return_stage == "touch_split_b10":
        return smc.remove_small_components(touch_split_b10, 256)
    two_stage_border_split = smc.projection_grid_split(
        touch_split_b10,
        min_area=int(options.get("two_stage_min_area", 4096)),
        min_extent=int(options.get("two_stage_min_extent", 96)),
        band=int(options.get("two_stage_band", 10)),
        trough_ratio=float(options.get("two_stage_trough", 0.35)),
        depth=int(options.get("two_stage_depth", 2)),
        edge_margin_frac=0.02,
        require_touching_frame=True,
    )
    if options.get("open_two_stage"):
        two_stage_border_split = smc.remove_small_components(
            smc.open_bool(two_stage_border_split, int(options.get("open_two_stage"))), 256
        )
    if return_stage == "two_stage_border_split":
        return smc.remove_small_components(two_stage_border_split, 256)
    support_touch_split = smc.projection_grid_split_evidence_gated(
        touch_split_b10,
        support,
        min_area=int(options.get("support_split_min_area", 4096)),
        min_extent=int(options.get("support_split_min_extent", 96)),
        min_bbox_ratio=float(options.get("support_split_min_bbox", 0.015)),
        band=int(options.get("support_split_band", 10)),
        trough_ratio=float(options.get("support_split_trough", 0.35)),
        support_trough_ratio=float(options.get("support_split_support_trough", 0.55)),
        depth=int(options.get("support_split_depth", 2)),
        edge_margin_frac=0.02,
        require_touching_frame=True,
    )
    if return_stage == "support_touch_split":
        return smc.remove_small_components(support_touch_split, 256)
    delta_hybrid = smc.add_delta_components_by_shape(
        two_stage_border_split,
        support_touch_split,
        grad_soft,
        abs_soft,
        min_area=300,
        max_area=int(options.get("delta_max_area", 1800)),
        min_fill=0.70,
        max_fill=float(options.get("delta_max_fill", 0.98)),
        max_aspect_long=float(options.get("delta_max_aspect", 5.0)),
        min_grad_density=0.94,
        min_abs_density=float(options.get("delta_min_abs", 0.40)),
        allow_touching_frame=False,
    )
    if return_stage == "delta_hybrid":
        return smc.remove_small_components(delta_hybrid, 256)
    delta_hybrid_elongated = smc.add_elongated_repair_components(
        delta_hybrid,
        dark_evidence,
        dark_evidence,
        abs_soft,
        grad_soft,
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
    if return_stage == "delta_hybrid_elongated":
        return smc.remove_small_components(delta_hybrid_elongated, 256)
    edge_repair_source = dark_evidence & grad_soft
    edge_repaired = smc.add_touching_elongated_components(
        delta_hybrid_elongated,
        edge_repair_source,
        dark_evidence,
        abs_soft,
        grad_soft,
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
    if return_stage == "edge_repaired":
        return smc.remove_small_components(edge_repaired, 256)
    dark_grad_refined = smc.add_refined_dark_gradient_repair(
        edge_repaired, edge_repair_source, dark_evidence, abs_soft, grad_soft, tb_soft, cell_b16
    )
    if return_stage == "dark_grad_refined":
        return smc.remove_small_components(dark_grad_refined, 256)
    if options.get("mild_source") == "strong":
        grad_strong = smc.local_contrast_mask(gray, 8, 12, "gradient")
        abs_strong = smc.local_contrast_mask(gray, 8, 8, "absmean")
        mild_source = grad_strong & abs_strong & (tb_soft | (cell_b16 & dark_evidence))
    else:
        mild_source = grad_soft & abs_soft & (tb_soft | cell_b16 | dark_evidence)
    dark_grad_mild = smc.add_mild_local_contrast_repair(
        dark_grad_refined, mild_source, abs_soft, grad_soft, tb_soft, cell_b16
    )
    if return_stage == "dark_grad_mild":
        return smc.remove_small_components(dark_grad_mild, 256)
    mild_support = dark_evidence | cell_b16 | (grad_soft & (abs_soft | tb_soft))
    final = smc.projection_grid_split_evidence_gated(
        dark_grad_mild,
        mild_support,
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
    if return_stage == "final_touch_split":
        return smc.remove_small_components(final, 256)
    final = smc.fill_low_dark_high_gradient_taglike_components(
        final, dark_evidence, abs_soft, grad_soft, tb_soft, cell_b16
    )
    if return_stage == "low_dark_grad_fill":
        return smc.remove_small_components(final, 256)
    final = smc.fill_frame_touching_elongated_tag_strips(
        final, dark_evidence, abs_soft, grad_soft, tb_soft, cell_b16
    )
    if return_stage == "edge_fill":
        return smc.remove_small_components(final, 256)
    final = smc.fill_internal_elongated_tag_strips(
        final, dark_evidence, abs_soft, grad_soft, tb_soft, cell_b16
    )
    if options.get("final_open"):
        final = smc.open_bool(final, int(options.get("final_open")))
    return smc.remove_small_components(final, 256)


def parse_mode(mode):
    parts = mode.split("+")
    base_mode = parts[0]
    options = {}
    for part in parts[1:]:
        if part == "guard32b2":
            options["wolf_guard_bbox"] = 0.32
            options["wolf_boundary"] = 2
        elif part == "guard32b3":
            options["wolf_guard_bbox"] = 0.32
            options["wolf_boundary"] = 3
        elif part == "guard30b2":
            options["wolf_guard_bbox"] = 0.30
            options["wolf_boundary"] = 2
        elif match := re.fullmatch(r"guard(\d+)b(\d+)", part):
            options["wolf_guard_bbox"] = int(match.group(1)) / 100.0
            options["wolf_boundary"] = int(match.group(2))
        elif part == "cell30fb18":
            options["cell_safe_area"] = 0.30
            options["feature_b_cell_frac"] = 0.18
        elif part == "cell28fb18":
            options["cell_safe_area"] = 0.28
            options["feature_b_cell_frac"] = 0.18
        elif match := re.fullmatch(r"cellslabg(\d+)d(\d+)e(\d+)r(\d+)k(\d+)", part):
            options["cell_slab_guard"] = True
            options["cell_slab_min_bbox"] = int(match.group(1)) / 100.0
            options["cell_slab_max_dark_density"] = int(match.group(2)) / 100.0
            options["cell_slab_max_edge_density"] = int(match.group(3)) / 100.0
            options["cell_slab_regrow"] = int(match.group(4))
            options["cell_slab_min_keep"] = int(match.group(5)) / 100.0
        elif match := re.fullmatch(r"cellslabdarkg(\d+)d(\d+)e(\d+)r(\d+)k(\d+)", part):
            options["cell_slab_guard"] = True
            options["cell_slab_support"] = "dark"
            options["cell_slab_min_bbox"] = int(match.group(1)) / 100.0
            options["cell_slab_max_dark_density"] = int(match.group(2)) / 100.0
            options["cell_slab_max_edge_density"] = int(match.group(3)) / 100.0
            options["cell_slab_regrow"] = int(match.group(4))
            options["cell_slab_min_keep"] = int(match.group(5)) / 100.0
        elif match := re.fullmatch(r"cellslab2darkg(\d+)d(\d+)e(\d+)r(\d+)k(\d+)", part):
            options["cell_slab2_cell_slab_guard"] = True
            options["cell_slab2_cell_slab_support"] = "dark"
            options["cell_slab2_cell_slab_min_bbox"] = int(match.group(1)) / 100.0
            options["cell_slab2_cell_slab_max_dark_density"] = int(match.group(2)) / 100.0
            options["cell_slab2_cell_slab_max_edge_density"] = int(match.group(3)) / 100.0
            options["cell_slab2_cell_slab_regrow"] = int(match.group(4))
            options["cell_slab2_cell_slab_min_keep"] = int(match.group(5)) / 100.0
        elif match := re.fullmatch(r"wolftouch(wolf|dark|de)g(\d+)x(\d+)r(\d+)k(\d+)m(\d+)", part):
            options["wolf_touch_rebuild"] = True
            support = match.group(1)
            options["wolf_touch_support"] = "dark_edge" if support == "de" else support
            options["wolf_touch_min_bbox"] = int(match.group(2)) / 100.0
            options["wolf_touch_max_bbox"] = int(match.group(3)) / 100.0
            options["wolf_touch_regrow"] = int(match.group(4))
            options["wolf_touch_min_keep"] = int(match.group(5)) / 100.0
            options["wolf_touch_min_dark_density"] = int(match.group(6)) / 100.0
        elif match := re.fullmatch(r"wolftouch(wolf|dark|de)g(\d+)x(\d+)r(\d+)k(\d+)m(\d+)e(\d+)", part):
            options["wolf_touch_rebuild"] = True
            support = match.group(1)
            options["wolf_touch_support"] = "dark_edge" if support == "de" else support
            options["wolf_touch_min_bbox"] = int(match.group(2)) / 100.0
            options["wolf_touch_max_bbox"] = int(match.group(3)) / 100.0
            options["wolf_touch_regrow"] = int(match.group(4))
            options["wolf_touch_min_keep"] = int(match.group(5)) / 100.0
            options["wolf_touch_min_dark_density"] = int(match.group(6)) / 100.0
            options["wolf_touch_min_edge_density"] = int(match.group(7)) / 100.0
        elif part == "mildstrong":
            options["mild_source"] = "strong"
        elif part == "supbbox10b8d3":
            options["support_split_min_bbox"] = 0.010
            options["support_split_band"] = 8
            options["support_split_depth"] = 3
        elif part == "supbbox12b8d3":
            options["support_split_min_bbox"] = 0.012
            options["support_split_band"] = 8
            options["support_split_depth"] = 3
        elif part == "supbbox10b6d3":
            options["support_split_min_bbox"] = 0.010
            options["support_split_band"] = 6
            options["support_split_depth"] = 3
        elif part == "supst40":
            options["support_split_support_trough"] = 0.40
        elif part == "supst65":
            options["support_split_support_trough"] = 0.65
        elif part == "deltatight":
            options["delta_max_fill"] = 0.95
            options["delta_max_area"] = 1200
            options["delta_max_aspect"] = 3.5
            options["delta_min_abs"] = 0.50
        elif part == "deltamax1200":
            options["delta_max_area"] = 1200
        elif part == "deltaaspect35":
            options["delta_max_aspect"] = 3.5
        elif part == "deltaabs50":
            options["delta_min_abs"] = 0.50
        elif part == "touchb8t25d3":
            options["touch_split_band"] = 8
            options["touch_split_trough"] = 0.25
            options["touch_split_depth"] = 3
        elif part == "touchb8t28d3":
            options["touch_split_band"] = 8
            options["touch_split_trough"] = 0.28
            options["touch_split_depth"] = 3
        elif part == "touchb6t25d3":
            options["touch_split_band"] = 6
            options["touch_split_trough"] = 0.25
            options["touch_split_depth"] = 3
        elif part == "touchb10t35d3":
            options["touch_split_band"] = 10
            options["touch_split_trough"] = 0.35
            options["touch_split_depth"] = 3
        elif part == "touchd4":
            options["touch_split_depth"] = 4
        elif part == "twob8t30d2":
            options["two_stage_band"] = 8
            options["two_stage_trough"] = 0.30
            options["two_stage_depth"] = 2
        elif part == "twob8t35d2":
            options["two_stage_band"] = 8
            options["two_stage_trough"] = 0.35
            options["two_stage_depth"] = 2
        elif part == "twob6t30d3":
            options["two_stage_band"] = 6
            options["two_stage_trough"] = 0.30
            options["two_stage_depth"] = 3
        elif part == "twod3":
            options["two_stage_depth"] = 3
        elif part == "finalopen3":
            options["final_open"] = 1
        elif part == "stripopen3":
            options["open_strip_edge"] = 1
        elif part == "stripopen5":
            options["open_strip_edge"] = 2
        elif part == "m8open3":
            options["open_m8"] = 1
        elif part == "m8open5":
            options["open_m8"] = 2
        elif part == "anchopen3":
            options["open_anchored"] = 1
        elif part == "anchopen5":
            options["open_anchored"] = 2
        elif part == "touchopen3":
            options["open_touch_split"] = 1
        elif part == "twoopen3":
            options["open_two_stage"] = 1
        else:
            raise ValueError(f"unknown mode option: {part}")
    return base_mode, options


def summarize(mode, image_root, golden_root):
    base_mode, options = parse_mode(mode)
    transform = support_clip_wolf_box(base_mode)
    metrics = []
    for row in smc.read_manifest(image_root):
        label = row["id"]
        solid_path = golden_root / "solid_masks" / f"{label}_solid.png"
        marker_path = golden_root / "expected_marker_masks" / f"{label}_expected_marker.png"
        if not solid_path.exists() or not marker_path.exists():
            continue
        gray = smc.load_gray(image_root, row)
        solid = smc.load_mask(solid_path)
        marker = smc.load_mask(marker_path)
        solid_count, solid_labels, solid_stats = smc.cc(solid)
        candidate = build_current_best(gray, transform, options)
        metrics.append(smc.score_candidate(candidate, solid, marker, solid_labels, solid_stats, solid_count))

    def vals(key):
        return [m[key] for m in metrics]

    def avg(key):
        values = vals(key)
        return sum(values) / len(values)

    def total(key):
        return sum(vals(key))

    return {
        "mode": mode,
        "score_avg": avg("score"),
        "solid_recall_avg": avg("solid_recall"),
        "solid_precision_avg": avg("solid_precision"),
        "marker_recall_avg": avg("marker_recall"),
        "missed_components_sum": total("missed_components"),
        "weak_components_sum": total("weak_components"),
        "large_noise_components_sum": total("large_noise_components"),
        "merged_extra_tags_sum": total("merged_extra_tags"),
        "pure_noise_area_sum": total("pure_noise_area"),
        "row_run_ratio_p95": smc.percentile(vals("row_run_ratio"), 0.95),
        "pixel_ratio_p95": smc.percentile(vals("pixel_ratio"), 0.95),
        "far_fp_ratio_p95": smc.percentile(vals("far_fp_ratio"), 0.95),
    }


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--images", default="testing/aruco16h5_webcam_cases")
    parser.add_argument(
        "--golden-root",
        default="target/golden_masks_geometry_darkmodules_20260625_234545",
    )
    parser.add_argument(
        "--modes",
        nargs="+",
        default=[
            "baseline",
            "clip_slab_r8",
            "clip_slab_r12",
            "clip_slab_raw_r8",
            "clip_slab_raw_r12",
            "clip_big_r12",
            "clip_big_raw_r12",
        ],
    )
    args = parser.parse_args()
    image_root = Path(args.images)
    golden_root = Path(args.golden_root)
    for mode in args.modes:
        row = summarize(mode, image_root, golden_root)
        print(
            "{mode} score {score_avg:.3f} rec {solid_recall_avg:.6f} "
            "prec {solid_precision_avg:.6f} marker {marker_recall_avg:.6f} "
            "miss {missed_components_sum:.0f} weak {weak_components_sum:.0f} "
            "noise {large_noise_components_sum:.0f} merge {merged_extra_tags_sum:.0f} "
            "pure {pure_noise_area_sum:.0f} row95 {row_run_ratio_p95:.3f} "
            "pix95 {pixel_ratio_p95:.3f} fp95 {far_fp_ratio_p95:.3f}".format(**row)
        )


if __name__ == "__main__":
    main()
