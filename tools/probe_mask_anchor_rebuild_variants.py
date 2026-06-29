#!/usr/bin/env python3
import argparse
import csv
import importlib.util
import re
from pathlib import Path

import numpy as np


ROOT = Path(__file__).resolve().parents[1]


def load_module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


smc = load_module("score_mask_candidates", ROOT / "tools" / "score_mask_candidates.py")
tgt = load_module("probe_mask_targeted_variants", ROOT / "tools" / "probe_mask_targeted_variants.py")


def detector_weighted_score(metrics):
    score = float(metrics["score"])
    score -= float(metrics["merged_extra_tags"]) * 70.0
    score -= float(metrics.get("slab_component_count", 0.0)) * 140.0
    score -= float(metrics["large_noise_components"]) * 35.0
    score -= float(metrics.get("overlap_large_fp_components", 0.0)) * 40.0
    score -= max(0.0, float(metrics["pure_noise_area_ratio"]) - 0.20) * 220.0
    score -= max(0.0, float(metrics["row_run_ratio"]) - 2.00) * 90.0
    score -= max(0.0, float(metrics.get("max_component_excess", 1.0)) - 1.75) * 95.0
    score -= max(0.0, float(metrics.get("max_component_bbox_ratio", 0.0)) - 0.16) * 260.0
    score -= float(metrics["missed_components"]) * 140.0
    score -= float(metrics["weak_components"]) * 35.0
    return score


def strict_quality_score(metrics):
    solid_recall = float(metrics["solid_recall"])
    marker_recall = float(metrics["marker_recall"])
    solid_precision = float(metrics["solid_precision"])
    marker_precision = float(metrics["marker_precision"])
    pixel_ratio = float(metrics["pixel_ratio"])
    row_ratio = float(metrics["row_run_ratio"])
    far_fp_ratio = float(metrics["far_fp_ratio"])
    pure_noise = float(metrics["pure_noise_area_ratio"])
    max_excess = float(metrics["max_component_excess"])
    max_bbox = float(metrics["max_component_bbox_ratio"])
    marker_density = float(metrics["marker_density_ratio"])

    missed = float(metrics["missed_components"])
    weak = float(metrics["weak_components"])
    merged_extra = float(metrics["merged_extra_tags"])
    merged_components = float(metrics["merged_components"])
    slabs = float(metrics["slab_component_count"])
    large_noise = float(metrics["large_noise_components"])
    overlap_large_fp = float(metrics["overlap_large_fp_components"])
    overlap_noisy = float(metrics["overlap_noisy_components"])
    max_overlapped = float(metrics["max_component_overlapped_tags"])

    score = 0.0
    score += solid_recall * 900.0
    score += marker_recall * 260.0
    score += solid_precision * 140.0
    score += marker_precision * 35.0
    score -= missed * 950.0
    score -= weak * 260.0
    score -= max(0.0, 0.985 - solid_recall) ** 2 * 26000.0
    score -= max(0.0, 0.970 - marker_recall) ** 2 * 14000.0
    score -= merged_extra * 260.0
    score -= merged_components * 80.0
    score -= slabs * 650.0
    score -= max(0.0, max_overlapped - 3.0) ** 2 * 55.0
    score -= large_noise * 95.0
    score -= overlap_large_fp * 160.0
    score -= overlap_noisy * 55.0
    score -= far_fp_ratio * 520.0
    score -= pure_noise * 420.0
    score -= max(0.0, pure_noise - 0.20) ** 2 * 900.0
    score -= max(0.0, pixel_ratio - 1.35) ** 2 * 240.0
    score -= max(0.0, row_ratio - 1.40) ** 2 * 120.0
    score -= max(0.0, max_excess - 1.45) ** 2 * 160.0
    score -= max(0.0, max_bbox - 0.10) ** 2 * 1200.0
    score -= max(0.0, marker_density - 7.0) * 10.0
    return score


def base_pipeline(gray):
    core, evidence = tgt.current_safe_core(gray)
    tight_core, _ = tgt.core_for_mode(gray, tgt.TIGHT_MODE)
    tightened = tgt.selective_tight_component_replacement(
        core,
        tight_core,
        min_bbox_ratio=0.05,
        min_area=50000,
        min_tight_fraction=0.35,
        grow=4,
    )
    repaired = tgt.elongated_repair(
        tightened,
        evidence,
        "soft_body",
        max_bbox_ratio=0.006,
        min_fill=0.70,
        min_dark=0.45,
        min_abs=0.0,
    )
    pruned = tgt.prune_low_marker_support_components(
        repaired,
        evidence,
        min_area=1024,
        max_bbox_ratio=0.060,
        max_marker_density=0.08,
        max_dark_density=0.20,
        max_cell_density=0.20,
    )
    anchorbox = tgt.large_anchor_box_replace(
        pruned,
        evidence,
        min_bbox_ratio=0.15,
        min_area=50000,
        close_radius=16,
        pad_fraction=1.50,
        min_anchor_area=64,
        min_anchor_fill=0.10,
        max_anchor_aspect=7.0,
        max_anchor_bbox_ratio=0.12,
        min_trim_fraction=0.02,
    )
    return core, evidence, pruned, anchorbox


def variants(gray, direct_only=False, wanted=None):
    core, evidence, pruned, anchorbox = base_pipeline(gray)
    if wanted is not None:
        bases = {
            "current_safe_core": core,
            "pruned": pruned,
            "anchorbox": anchorbox,
        }
        if wanted in bases:
            yield wanted, bases[wanted]
            return

        marker_support = tgt.marker_core(evidence)
        match = re.fullmatch(r"(core|anchorbox)_markerclamp_r(\d+)", wanted)
        if match:
            source = core if match.group(1) == "core" else anchorbox
            radius = int(match.group(2))
            grown_marker = smc.dilate_bool(marker_support, radius)
            yield wanted, smc.remove_small_components(source & grown_marker, 256)
            return

        match = re.fullmatch(r"(core|anchorbox)_erode_r(\d+)", wanted)
        if match:
            source = core if match.group(1) == "core" else anchorbox
            yield wanted, smc.remove_small_components(erode_bool(source, int(match.group(2))), 256)
            return

        match = re.fullmatch(r"anchorbox_seedregrow(_big)?_e(\d+)_b(\d+)", wanted)
        if match:
            big = bool(match.group(1))
            yield (
                wanted,
                seed_regrow_separator(
                    anchorbox,
                    erode_radius=int(match.group(2)),
                    boundary_band=int(match.group(3)),
                    min_bbox_ratio=0.030 if big else 0.010,
                    min_area=4096 if big else 2048,
                    min_seed_area=96 if big else 64,
                    min_seed_count=2,
                ),
            )
            return

        match = re.fullmatch(r"anchorbox_select_erode_r(\d+)_bb(\d{3})(_split)?", wanted)
        if match:
            radius = int(match.group(1))
            min_bbox = int(match.group(2)) / 1000.0
            candidate = selective_erode_large_components(
                anchorbox,
                radius=radius,
                min_bbox_ratio=min_bbox,
                min_area=4096,
                min_keep_fraction=0.25,
            )
            if match.group(3):
                support = evidence["dark"] | evidence["cell"] | (
                    evidence["grad8"] & (evidence["abs5"] | evidence["tb7"])
                )
                candidate = smc.remove_small_components(
                    smc.projection_grid_split_evidence_gated(
                        candidate,
                        support,
                        min_area=4096,
                        min_extent=64,
                        min_bbox_ratio=0.020,
                        band=4,
                        trough_ratio=0.32,
                        support_trough_ratio=0.40,
                        depth=2,
                        edge_margin_frac=0.03,
                        require_touching_frame=False,
                    ),
                    256,
                )
            yield wanted, candidate
            return

        match = re.fullmatch(r"anchorbox_distcore_d(\d{2})_e(\d+)_bb030", wanted)
        if match:
            yield (
                wanted,
                distance_core_replace_large_components(
                    anchorbox,
                    core_dist=int(match.group(1)) / 10.0,
                    expand_radius=int(match.group(2)),
                    min_bbox_ratio=0.030,
                    min_area=4096,
                    min_keep_fraction=0.20,
                ),
            )
            return

        match = re.fullmatch(r"anchorbox_erode_r(\d+)_or_marker_r(\d+)", wanted)
        if match:
            eroded = smc.remove_small_components(erode_bool(anchorbox, int(match.group(1))), 256)
            grown_marker = smc.dilate_bool(marker_support, int(match.group(2)))
            yield wanted, smc.remove_small_components(eroded | (anchorbox & grown_marker), 256)
            return

        match = re.fullmatch(r"(core|anchorbox)_open_r(\d+)", wanted)
        if match:
            source = core if match.group(1) == "core" else anchorbox
            yield wanted, smc.remove_small_components(smc.open_bool(source, int(match.group(2))), 256)
            return

        support = evidence["dark"] | evidence["cell"] | (evidence["grad8"] & (evidence["abs5"] | evidence["tb7"]))
        match = re.fullmatch(r"frame_proj_b(\d+)_t(\d{2})_st(\d{2})_d(\d+)", wanted)
        if match:
            yield (
                wanted,
                smc.remove_small_components(
                    smc.projection_grid_split_evidence_gated(
                        core,
                        support,
                        min_area=4096,
                        min_extent=64,
                        min_bbox_ratio=0.020,
                        band=int(match.group(1)),
                        trough_ratio=int(match.group(2)) / 100.0,
                        support_trough_ratio=int(match.group(3)) / 100.0,
                        depth=int(match.group(4)),
                        edge_margin_frac=0.03,
                        require_touching_frame=True,
                    ),
                    256,
                ),
            )
            return

        match = re.fullmatch(r"markerbox_c(\d+)_p(\d{2})_a(\d+)", wanted)
        if match:
            yield (
                wanted,
                marker_cluster_box_mask(
                    evidence,
                    gray.shape,
                    close_radius=int(match.group(1)),
                    pad_fraction=int(match.group(2)) / 100.0,
                    min_area=int(match.group(3)),
                ),
            )
            return

        # Unsupported exact names deliberately fall through to no result rather
        # than running the full sweep. This makes missing parser support obvious.
        return

    yield "current_safe_core", core
    yield "pruned", pruned
    yield "anchorbox", anchorbox
    marker_support = tgt.marker_core(evidence)
    for radius in (8, 12, 16, 24, 32, 48):
        grown_marker = smc.dilate_bool(marker_support, radius)
        yield f"core_markerclamp_r{radius}", smc.remove_small_components(core & grown_marker, 256)
        yield f"anchorbox_markerclamp_r{radius}", smc.remove_small_components(anchorbox & grown_marker, 256)
    for radius in (1, 2, 3, 4):
        core_eroded = smc.remove_small_components(erode_bool(core, radius), 256)
        anchorbox_eroded = smc.remove_small_components(erode_bool(anchorbox, radius), 256)
        yield f"core_erode_r{radius}", core_eroded
        yield f"anchorbox_erode_r{radius}", anchorbox_eroded
        for boundary in (0, 1, 2, 3):
            yield (
                f"anchorbox_seedregrow_e{radius}_b{boundary}",
                seed_regrow_separator(
                    anchorbox,
                    erode_radius=radius,
                    boundary_band=boundary,
                    min_bbox_ratio=0.010,
                    min_area=2048,
                    min_seed_area=64,
                    min_seed_count=2,
                ),
            )
            yield (
                f"anchorbox_seedregrow_big_e{radius}_b{boundary}",
                seed_regrow_separator(
                    anchorbox,
                    erode_radius=radius,
                    boundary_band=boundary,
                    min_bbox_ratio=0.030,
                    min_area=4096,
                    min_seed_area=96,
                    min_seed_count=2,
                ),
            )
        for min_bbox in (0.015, 0.030, 0.060):
            selective = selective_erode_large_components(
                anchorbox,
                radius=radius,
                min_bbox_ratio=min_bbox,
                min_area=4096,
                min_keep_fraction=0.25,
            )
            yield (
                f"anchorbox_select_erode_r{radius}_bb{int(min_bbox*1000):03d}",
                selective,
            )
            split_selective = smc.projection_grid_split_evidence_gated(
                selective,
                evidence["dark"] | evidence["cell"] | (evidence["grad8"] & (evidence["abs5"] | evidence["tb7"])),
                min_area=4096,
                min_extent=64,
                min_bbox_ratio=0.020,
                band=4,
                trough_ratio=0.32,
                support_trough_ratio=0.40,
                depth=2,
                edge_margin_frac=0.03,
                require_touching_frame=False,
            )
            yield (
                f"anchorbox_select_erode_r{radius}_bb{int(min_bbox*1000):03d}_split",
                smc.remove_small_components(split_selective, 256),
            )
        for core_dist, expand in ((2.5, 0), (2.5, 1), (3.5, 1), (4.5, 2)):
            yield (
                f"anchorbox_distcore_d{int(core_dist*10):02d}_e{expand}_bb030",
                distance_core_replace_large_components(
                    anchorbox,
                    core_dist=core_dist,
                    expand_radius=expand,
                    min_bbox_ratio=0.030,
                    min_area=4096,
                    min_keep_fraction=0.20,
                ),
            )
        for marker_radius in (8, 12, 16, 24):
            grown_marker = smc.dilate_bool(marker_support, marker_radius)
            yield (
                f"anchorbox_erode_r{radius}_or_marker_r{marker_radius}",
                smc.remove_small_components(anchorbox_eroded | (anchorbox & grown_marker), 256),
            )
        yield f"core_open_r{radius}", smc.remove_small_components(smc.open_bool(core, radius), 256)
        yield f"anchorbox_open_r{radius}", smc.remove_small_components(smc.open_bool(anchorbox, radius), 256)

    slab_dropped = drop_frame_touch_weak_slabs(core, evidence)
    body_filled = fill_squareish_tag_bodies(core, evidence)
    sparse_body_filled = fill_squareish_tag_bodies_sparse(core, evidence)
    slab_body = fill_squareish_tag_bodies_sparse(slab_dropped, evidence)
    body_slab = drop_frame_touch_weak_slabs(body_filled, evidence)
    yield "slabdrop", slab_dropped
    yield "bodyfill", body_filled
    yield "sparse_bodyfill", sparse_body_filled
    yield "slabdrop_bodyfill", slab_body
    yield "bodyfill_slabdrop", body_slab
    for close_radius, pad_fraction, min_area in (
        (3, 0.45, 32),
        (5, 0.55, 48),
        (7, 0.65, 64),
        (9, 0.75, 80),
        (12, 0.85, 96),
    ):
        yield (
            f"markerbox_c{close_radius}_p{int(pad_fraction*100):02d}_a{min_area}",
            marker_cluster_box_mask(evidence, gray.shape, close_radius, pad_fraction, min_area),
        )
    support = evidence["dark"] | evidence["cell"] | (evidence["grad8"] & (evidence["abs5"] | evidence["tb7"]))
    for band, trough, support_trough, depth in (
        (4, 0.24, 0.30, 2),
        (6, 0.24, 0.30, 3),
        (8, 0.28, 0.35, 3),
    ):
        yield (
            f"frame_proj_b{band}_t{int(trough*100):02d}_st{int(support_trough*100):02d}_d{depth}",
            smc.remove_small_components(
                smc.projection_grid_split_evidence_gated(
                    core,
                    support,
                    min_area=4096,
                    min_extent=64,
                    min_bbox_ratio=0.020,
                    band=band,
                    trough_ratio=trough,
                    support_trough_ratio=support_trough,
                    depth=depth,
                    edge_margin_frac=0.03,
                    require_touching_frame=True,
                ),
                256,
            ),
        )
    for seed_name, seed, min_bbox, boundary in (
        ("dark", evidence["dark"], 0.020, 1),
        ("dark", evidence["dark"], 0.020, 2),
        ("raw", evidence["dark"] | evidence["cell"], 0.020, 1),
        ("raw", evidence["dark"] | evidence["cell"], 0.020, 2),
        ("support", support, 0.020, 2),
    ):
        seedpart = smc.remove_small_components(
            smc.seed_partition_large_components(
                core,
                seed,
                min_bbox_ratio=min_bbox,
                min_seed_components=2,
                boundary_band=boundary,
            ),
            256,
        )
        yield (
            f"seedpart_{seed_name}_bb020_b{boundary}",
            seedpart,
        )
        for area, marker_density, dark_density, cell_density in (
            (1024, 0.08, 0.20, 0.20),
            (2048, 0.10, 0.25, 0.25),
            (4096, 0.12, 0.30, 0.30),
        ):
            yield (
                f"seedpart_{seed_name}_bb020_b{boundary}_prune{area}",
                tgt.prune_low_marker_support_components(
                    seedpart,
                    evidence,
                    min_area=area,
                    max_bbox_ratio=0.080,
                    max_marker_density=marker_density,
                    max_dark_density=dark_density,
                    max_cell_density=cell_density,
                ),
            )
    if direct_only:
        return

    for source_name, source in (("pruned", pruned), ("anchorbox", anchorbox)):
        for strict_kind in ("dark_grad_abs", "dark_cell_grad", "cell_tb_grad"):
            for min_bbox in (0.020, 0.050, 0.100, 0.150):
                for link, link_scale, pad, keep in (
                    (24, 0.0, 0.75, 0.10),
                    (32, 0.0, 0.90, 0.12),
                    (40, 1.0, 1.00, 0.15),
                    (48, 1.5, 1.15, 0.20),
                ):
                    candidate = tgt.large_clustered_anchor_box_replace(
                        source,
                        evidence,
                        min_bbox_ratio=min_bbox,
                        min_area=8000,
                        strict_kind=strict_kind,
                        open_radius=0,
                        min_blob_area=8,
                        max_blob_bbox_ratio=0.020,
                        link_x=link,
                        link_y=link,
                        link_scale=link_scale,
                        min_cluster_area=32,
                        max_cluster_bbox_ratio=0.075,
                        pad_fraction=pad,
                        min_trim_fraction=0.01,
                        min_keep_fraction=keep,
                    )
                    name = (
                        f"{source_name}_cluster_{strict_kind}_bb{int(min_bbox*1000):03d}"
                        f"_l{link}_s{int(link_scale*10):02d}_p{int(pad*100):03d}"
                    )
                    yield name, candidate


def drop_frame_touch_weak_slabs(mask, evidence):
    core = tgt.marker_core(evidence)
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    rows, cols = mask.shape
    frame_area = mask.size
    for label in range(1, count):
        x = int(stats[label, smc.cv2.CC_STAT_LEFT])
        y = int(stats[label, smc.cv2.CC_STAT_TOP])
        w = int(stats[label, smc.cv2.CC_STAT_WIDTH])
        h = int(stats[label, smc.cv2.CC_STAT_HEIGHT])
        area = int(stats[label, smc.cv2.CC_STAT_AREA])
        touches = x == 0 or y == 0 or x + w == cols or y + h == rows
        if not touches or area < 2048:
            continue
        bbox_ratio = (w * h) / frame_area
        aspect = max(w / max(1, h), h / max(1, w))
        comp = labels[y : y + h, x : x + w] == label
        core_density = int((core[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        dark_density = int((evidence["dark"][y : y + h, x : x + w] & comp).sum()) / max(1, area)
        cell_density = int((evidence["cell"][y : y + h, x : x + w] & comp).sum()) / max(1, area)
        grad_density = int((evidence["grad8"][y : y + h, x : x + w] & comp).sum()) / max(1, area)
        weak_support = core_density < 0.035 and dark_density < 0.18 and cell_density < 0.20
        slab_shape = bbox_ratio >= 0.020 or aspect >= 3.5 or area >= 10000
        edge_like_noise = grad_density < 0.55 or core_density < 0.020
        if slab_shape and weak_support and edge_like_noise:
            out[y : y + h, x : x + w][comp] = False
    return smc.remove_small_components(out, 256)


def erode_bool(mask, radius):
    if radius <= 0:
        return mask
    kernel = np.ones((radius * 2 + 1, radius * 2 + 1), np.uint8)
    return smc.cv2.erode(mask.astype(np.uint8), kernel, iterations=1) > 0


def selective_erode_large_components(mask, radius, min_bbox_ratio, min_area, min_keep_fraction):
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    rows, cols = mask.shape
    for label in range(1, count):
        x = int(stats[label, smc.cv2.CC_STAT_LEFT])
        y = int(stats[label, smc.cv2.CC_STAT_TOP])
        w = int(stats[label, smc.cv2.CC_STAT_WIDTH])
        h = int(stats[label, smc.cv2.CC_STAT_HEIGHT])
        area = int(stats[label, smc.cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        touches = x == 0 or y == 0 or x + w == cols or y + h == rows
        if area < min_area or (bbox_ratio < min_bbox_ratio and not touches):
            continue
        comp = labels[y : y + h, x : x + w] == label
        eroded = erode_bool(comp, radius)
        kept = int(eroded.sum())
        if kept < max(128, area * min_keep_fraction):
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[eroded] = True
    return smc.remove_small_components(out, 256)


def distance_core_replace_large_components(
    mask,
    core_dist,
    expand_radius,
    min_bbox_ratio,
    min_area,
    min_keep_fraction,
):
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    rows, cols = mask.shape
    for label in range(1, count):
        x = int(stats[label, smc.cv2.CC_STAT_LEFT])
        y = int(stats[label, smc.cv2.CC_STAT_TOP])
        w = int(stats[label, smc.cv2.CC_STAT_WIDTH])
        h = int(stats[label, smc.cv2.CC_STAT_HEIGHT])
        area = int(stats[label, smc.cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        touches = x == 0 or y == 0 or x + w == cols or y + h == rows
        if area < min_area or (bbox_ratio < min_bbox_ratio and not touches):
            continue
        comp = labels[y : y + h, x : x + w] == label
        dist = smc.cv2.distanceTransform(comp.astype(np.uint8), smc.cv2.DIST_L2, 3)
        kept_mask = dist >= core_dist
        if expand_radius:
            kept_mask = smc.dilate_bool(kept_mask, expand_radius) & comp
        kept = int(kept_mask.sum())
        if kept < max(128, area * min_keep_fraction):
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[kept_mask] = True
    return smc.remove_small_components(out, 256)


def seed_regrow_separator(
    mask,
    erode_radius,
    boundary_band,
    min_bbox_ratio,
    min_area,
    min_seed_area,
    min_seed_count,
):
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    for label in range(1, count):
        x = int(stats[label, smc.cv2.CC_STAT_LEFT])
        y = int(stats[label, smc.cv2.CC_STAT_TOP])
        w = int(stats[label, smc.cv2.CC_STAT_WIDTH])
        h = int(stats[label, smc.cv2.CC_STAT_HEIGHT])
        area = int(stats[label, smc.cv2.CC_STAT_AREA])
        if area < min_area or (w * h) / frame_area < min_bbox_ratio:
            continue
        comp = labels[y : y + h, x : x + w] == label
        seed = erode_bool(comp, erode_radius)
        seed = smc.remove_small_components(seed, min_seed_area)
        seed_count, seed_labels, seed_stats = smc.cc(seed)
        real_seed_labels = [
            seed_label
            for seed_label in range(1, seed_count)
            if int(seed_stats[seed_label, smc.cv2.CC_STAT_AREA]) >= min_seed_area
        ]
        if len(real_seed_labels) < min_seed_count:
            continue

        seed_u8 = np.isin(seed_labels, real_seed_labels).astype(np.uint8)
        inv_seed = (1 - seed_u8).astype(np.uint8)
        _, nearest = smc.cv2.distanceTransformWithLabels(
            inv_seed,
            smc.cv2.DIST_L2,
            3,
            labelType=smc.cv2.DIST_LABEL_CCOMP,
        )
        nearest = nearest.astype(np.int32)
        nearest[~comp] = 0

        assigned = comp & (nearest > 0)
        boundary = np.zeros(comp.shape, bool)
        lr_diff = (nearest[:, 1:] != nearest[:, :-1]) & assigned[:, 1:] & assigned[:, :-1]
        ud_diff = (nearest[1:, :] != nearest[:-1, :]) & assigned[1:, :] & assigned[:-1, :]
        boundary[:, 1:] |= lr_diff
        boundary[:, :-1] |= lr_diff
        boundary[1:, :] |= ud_diff
        boundary[:-1, :] |= ud_diff
        if boundary_band:
            boundary = smc.dilate_bool(boundary, boundary_band) & comp
        replacement = comp & ~boundary
        if int(replacement.sum()) < max(256, area * 0.45):
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[replacement] = True
    return smc.remove_small_components(out, 256)


def fill_squareish_tag_bodies(mask, evidence):
    support = evidence["dark"] | evidence["cell"] | (evidence["grad8"] & (evidence["abs5"] | evidence["tb7"]))
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    rows, cols = mask.shape
    frame_area = mask.size
    for label in range(1, count):
        x = int(stats[label, smc.cv2.CC_STAT_LEFT])
        y = int(stats[label, smc.cv2.CC_STAT_TOP])
        w = int(stats[label, smc.cv2.CC_STAT_WIDTH])
        h = int(stats[label, smc.cv2.CC_STAT_HEIGHT])
        area = int(stats[label, smc.cv2.CC_STAT_AREA])
        bbox_area = max(1, w * h)
        bbox_ratio = bbox_area / frame_area
        fill = area / bbox_area
        aspect = max(w / max(1, h), h / max(1, w))
        if area < 512 or bbox_ratio > 0.14 or aspect > 2.25 or fill > 0.92:
            continue
        comp = labels[y : y + h, x : x + w] == label
        support_density = int((support[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        dark_density = int((evidence["dark"][y : y + h, x : x + w] & comp).sum()) / max(1, area)
        cell_density = int((evidence["cell"][y : y + h, x : x + w] & comp).sum()) / max(1, area)
        if support_density < 0.20 or max(dark_density, cell_density) < 0.08:
            continue
        pad = max(1, int(round(max(w, h) * 0.04)))
        x0 = max(0, x - pad)
        y0 = max(0, y - pad)
        x1 = min(cols, x + w + pad)
        y1 = min(rows, y + h + pad)
        out[y0:y1, x0:x1] = True
    return smc.remove_small_components(out, 256)


def fill_squareish_tag_bodies_sparse(mask, evidence):
    count, _, _ = smc.cc(mask)
    if count - 1 > 18:
        return mask
    support = evidence["dark"] | evidence["cell"] | (evidence["grad8"] & (evidence["abs5"] | evidence["tb7"]))
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    rows, cols = mask.shape
    frame_area = mask.size
    for label in range(1, count):
        x = int(stats[label, smc.cv2.CC_STAT_LEFT])
        y = int(stats[label, smc.cv2.CC_STAT_TOP])
        w = int(stats[label, smc.cv2.CC_STAT_WIDTH])
        h = int(stats[label, smc.cv2.CC_STAT_HEIGHT])
        area = int(stats[label, smc.cv2.CC_STAT_AREA])
        bbox_area = max(1, w * h)
        bbox_ratio = bbox_area / frame_area
        fill = area / bbox_area
        aspect = max(w / max(1, h), h / max(1, w))
        if area < 1800 or bbox_ratio < 0.006 or bbox_ratio > 0.18 or aspect > 2.0 or fill > 0.82:
            continue
        comp = labels[y : y + h, x : x + w] == label
        support_density = int((support[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        dark_density = int((evidence["dark"][y : y + h, x : x + w] & comp).sum()) / max(1, area)
        cell_density = int((evidence["cell"][y : y + h, x : x + w] & comp).sum()) / max(1, area)
        if support_density < 0.28 or max(dark_density, cell_density) < 0.12:
            continue
        out[y : y + h, x : x + w] = True
    return smc.remove_small_components(out, 256)


def marker_cluster_box_mask(evidence, shape, close_radius, pad_fraction, min_area):
    marker = tgt.marker_core(evidence)
    marker = smc.close_bool(marker, close_radius)
    marker = smc.remove_small_components(marker, min_area)
    count, labels, stats = smc.cc(marker)
    rows, cols = shape
    frame_area = rows * cols
    out = np.zeros(shape, bool)
    for label in range(1, count):
        x = int(stats[label, smc.cv2.CC_STAT_LEFT])
        y = int(stats[label, smc.cv2.CC_STAT_TOP])
        w = int(stats[label, smc.cv2.CC_STAT_WIDTH])
        h = int(stats[label, smc.cv2.CC_STAT_HEIGHT])
        area = int(stats[label, smc.cv2.CC_STAT_AREA])
        bbox_area = max(1, w * h)
        aspect = max(w / max(1, h), h / max(1, w))
        fill = area / bbox_area
        if bbox_area / frame_area > 0.12 or aspect > 4.5 or fill < 0.04:
            continue
        pad = max(3, int(round(max(w, h) * pad_fraction)))
        x0 = max(0, x - pad)
        y0 = max(0, y - pad)
        x1 = min(cols, x + w + pad)
        y1 = min(rows, y + h + pad)
        out[y0:y1, x0:x1] = True
    return smc.remove_small_components(out, 256)


def summarize(rows):
    grouped = {}
    for row in rows:
        grouped.setdefault(row["variant"], []).append(row)
    out = []
    for variant, group in grouped.items():
        def vals(key):
            return [float(row[key]) for row in group]

        out.append(
            {
                "variant": variant,
                "strict_score_avg": sum(vals("strict_score")) / len(group),
                "strict_score_p05": smc.percentile(vals("strict_score"), 0.05),
                "weighted_score_avg": sum(vals("weighted_score")) / len(group),
                "score_avg": sum(vals("score")) / len(group),
                "solid_recall_avg": sum(vals("solid_recall")) / len(group),
                "solid_precision_avg": sum(vals("solid_precision")) / len(group),
                "marker_recall_avg": sum(vals("marker_recall")) / len(group),
                "missed_components_sum": sum(vals("missed_components")),
                "weak_components_sum": sum(vals("weak_components")),
                "merged_extra_tags_sum": sum(vals("merged_extra_tags")),
                "large_noise_components_sum": sum(vals("large_noise_components")),
                "overlap_large_fp_components_sum": sum(vals("overlap_large_fp_components")),
                "slab_component_count_sum": sum(vals("slab_component_count")),
                "pure_noise_area_sum": sum(vals("pure_noise_area")),
                "row_run_ratio_p95": smc.percentile(vals("row_run_ratio"), 0.95),
                "pixel_ratio_p95": smc.percentile(vals("pixel_ratio"), 0.95),
                }
        )
    out.sort(key=lambda row: (-row["strict_score_avg"], row["missed_components_sum"], row["weak_components_sum"]))
    return out


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--images", type=Path, default=ROOT / "testing/aruco16h5_webcam_cases")
    parser.add_argument(
        "--golden-root",
        type=Path,
        default=ROOT / "target/golden_masks_geometry_darkmodules_20260625_234545",
    )
    parser.add_argument("--out-dir", type=Path, required=True)
    parser.add_argument("--labels", nargs="*", default=None)
    parser.add_argument("--sheet-variant", default=None)
    parser.add_argument("--variant-exact", default=None)
    parser.add_argument("--direct-only", action="store_true")
    args = parser.parse_args()

    args.out_dir.mkdir(parents=True, exist_ok=True)
    label_filter = set(args.labels) if args.labels else None
    rows = []
    sheet_items = []
    for manifest_row in smc.read_manifest(args.images):
        label = manifest_row["id"]
        if label_filter and label not in label_filter:
            continue
        solid_path = args.golden_root / "solid_masks" / f"{label}_solid.png"
        marker_path = args.golden_root / "expected_marker_masks" / f"{label}_expected_marker.png"
        if not solid_path.exists() or not marker_path.exists():
            continue
        gray = smc.load_gray(args.images, manifest_row)
        solid = smc.load_mask(solid_path)
        marker = smc.load_mask(marker_path)
        solid_count, solid_labels, solid_stats = smc.cc(solid)
        for variant, candidate in variants(gray, args.direct_only, wanted=args.variant_exact):
            if args.variant_exact and variant != args.variant_exact:
                continue
            metrics = smc.score_candidate(candidate, solid, marker, solid_labels, solid_stats, solid_count)
            metrics["weighted_score"] = detector_weighted_score(metrics)
            metrics["strict_score"] = strict_quality_score(metrics)
            row = {
                "label": label,
                "variant": variant,
                **{
                    key: f"{value:.6f}" if isinstance(value, float) else value
                    for key, value in metrics.items()
                },
            }
            rows.append(row)
            if args.sheet_variant and variant == args.sheet_variant:
                sheet_items.append((label, gray, solid, marker, candidate, metrics))

    if rows:
        with open(args.out_dir / "anchor_rebuild_detail.csv", "w", newline="") as f:
            writer = csv.DictWriter(f, fieldnames=list(rows[0].keys()))
            writer.writeheader()
            writer.writerows(rows)
    summary = summarize(rows)
    if summary:
        with open(args.out_dir / "anchor_rebuild_summary.csv", "w", newline="") as f:
            writer = csv.DictWriter(f, fieldnames=list(summary[0].keys()))
            writer.writeheader()
            writer.writerows(summary)
    for row in summary[:20]:
        print(
            "{variant} strict {strict_score_avg:.3f} p05 {strict_score_p05:.3f} "
            "w {weighted_score_avg:.3f} score {score_avg:.3f} "
            "rec {solid_recall_avg:.6f} prec {solid_precision_avg:.6f} "
            "miss {missed_components_sum:.0f} weak {weak_components_sum:.0f} "
            "merge {merged_extra_tags_sum:.0f} noise {large_noise_components_sum:.0f} "
            "slab {slab_component_count_sum:.0f} row95 {row_run_ratio_p95:.3f}".format(**row)
        )
    if sheet_items:
        smc.make_sheet(sheet_items, args.out_dir / f"{args.sheet_variant}_sheet.png", cols=3, thumb_w=320)


if __name__ == "__main__":
    main()
