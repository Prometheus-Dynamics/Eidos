#!/usr/bin/env python3
import argparse
import csv
import hashlib
import importlib.util
from pathlib import Path

import cv2
import numpy as np


ROOT = Path(__file__).resolve().parents[1]
DEFAULT_MODE = "shadowclip_m08_tb20_hicellguard_r12+guard32b3+m8open5+finalopen3"
DEFAULT_LONG_SUMMARY = ROOT / "target/dim_quality_best_lateholefill_sheet_20260628_093803/component_excess_summary.csv"


def load_module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


smc = load_module("score_mask_candidates", ROOT / "tools" / "score_mask_candidates.py")
dual = load_module("evaluate_dual_golden_mask_quality", ROOT / "tools" / "evaluate_dual_golden_mask_quality.py")
current_probe = load_module("probe_current_best_mask", ROOT / "tools" / "probe_current_best_mask.py")
component_probe = load_module("probe_component_excess_cleanup", ROOT / "tools" / "probe_component_excess_cleanup.py")
bridge_probe = load_module("probe_bridge_slab_cleanup", ROOT / "tools" / "probe_bridge_slab_cleanup.py")
internal_probe = load_module(
    "probe_component_internal_cleanup",
    ROOT / "tools" / "probe_component_internal_cleanup.py",
)


def csv_value(value):
    if isinstance(value, float):
        return f"{value:.6f}"
    return value


def safe_name(text):
    if len(text) <= 120:
        return text
    digest = hashlib.sha1(text.encode("utf-8")).hexdigest()[:12]
    return f"{text[:96]}__{digest}"


def load_long_variant(path):
    with path.open() as f:
        rows = list(csv.DictReader(f))
    if not rows:
        raise RuntimeError(f"no rows in {path}")
    return rows[0]["variant"]


def build_current(gray):
    base_mode, options = current_probe.parse_mode(DEFAULT_MODE)
    return current_probe.build_current_best(gray, current_probe.support_clip_wolf_box(base_mode), options)


def build_component(gray, variant):
    for name, candidate in component_probe.candidate_variants(gray, wanted=variant):
        if name == variant:
            return candidate
    raise RuntimeError(f"component variant not found: {variant}")


def support_mask(evidence, kind):
    if kind == "dark_grad_abs":
        return evidence["dark"] & evidence["grad8"] & evidence["abs5"]
    if kind == "marker":
        return component_probe.support_mask(evidence, "marker")
    if kind == "strict":
        return component_probe.support_mask(evidence, "strict")
    if kind == "soft":
        return component_probe.support_mask(evidence, "soft")
    if kind == "cell_dark":
        return evidence["dark"] & evidence["cell"]
    raise ValueError(kind)


def lane_guarded_support_replace(
    mask,
    support0,
    *,
    close_radius,
    pad_fraction,
    min_area,
    min_bbox_ratio,
    max_bbox_ratio,
    min_aspect,
    max_aspect,
    max_fill,
    min_support_components,
    max_area_ratio,
    support_grow,
):
    support = smc.close_bool(support0, close_radius) if close_radius else support0.copy()
    support = smc.remove_small_components(support, 16)
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    replacements = 0
    replaced_pixels = 0
    emitted_boxes = 0
    for label in range(1, count):
        x = int(stats[label, 0])
        y = int(stats[label, 1])
        w = int(stats[label, 2])
        h = int(stats[label, 3])
        area = int(stats[label, 4])
        bbox_area = max(1, w * h)
        bbox_ratio = bbox_area / frame_area
        fill = area / bbox_area
        aspect = max(w / max(1, h), h / max(1, w))
        if area < min_area or bbox_ratio < min_bbox_ratio or bbox_ratio > max_bbox_ratio:
            continue
        if aspect < min_aspect or aspect > max_aspect or fill > max_fill:
            continue

        comp_crop = labels[y : y + h, x : x + w] == label
        support_gate = smc.dilate_bool(comp_crop, support_grow) if support_grow else comp_crop
        support_crop = support[y : y + h, x : x + w] & support_gate
        support_count, _, support_stats = smc.cc(support_crop)

        boxes = []
        for support_label in range(1, support_count):
            sx = int(support_stats[support_label, 0])
            sy = int(support_stats[support_label, 1])
            sw = int(support_stats[support_label, 2])
            sh = int(support_stats[support_label, 3])
            sa = int(support_stats[support_label, 4])
            support_bbox_area = sw * sh
            if sa < 16 or support_bbox_area < 64:
                continue
            if support_bbox_area > bbox_area * 0.50:
                continue
            grow = int(round(max(sw, sh) * pad_fraction))
            x0 = max(0, sx - grow)
            y0 = max(0, sy - grow)
            x1 = min(w, sx + sw + grow)
            y1 = min(h, sy + sh + grow)
            boxes.append((x0, y0, x1, y1))

        if len(boxes) < min_support_components:
            continue

        replacement = np.zeros((h, w), bool)
        for x0, y0, x1, y1 in boxes:
            replacement[y0:y1, x0:x1] = True
        replacement = smc.remove_small_components(replacement, 128)
        replacement_area = int(replacement.sum())
        if replacement_area < max(256, int(area * 0.20)):
            continue
        if replacement_area > int(area * max_area_ratio):
            continue

        crop = out[y : y + h, x : x + w]
        crop[comp_crop] = False
        crop[replacement] = True
        replacements += 1
        replaced_pixels += area
        emitted_boxes += len(boxes)

    out = smc.remove_small_components(out, 256)
    return out, {
        "lane_replacements": replacements,
        "lane_replaced_pixels": replaced_pixels,
        "lane_emitted_boxes": emitted_boxes,
    }


def prune_skinny_stripe_artifacts(
    mask,
    gray,
    *,
    max_short_side,
    min_aspect,
    max_area,
    max_bbox_ratio,
    min_gray,
    require_inside,
):
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    rows, cols = mask.shape
    frame_area = mask.size
    for label in range(1, count):
        x = int(stats[label, 0])
        y = int(stats[label, 1])
        w = int(stats[label, 2])
        h = int(stats[label, 3])
        area = int(stats[label, 4])
        short_side = min(w, h)
        aspect = max(w / max(1, h), h / max(1, w))
        bbox_ratio = (w * h) / frame_area
        touches_frame = x == 0 or y == 0 or x + w == cols or y + h == rows
        if (
            short_side > max_short_side
            or aspect < min_aspect
            or area > max_area
            or bbox_ratio > max_bbox_ratio
            or (require_inside and touches_frame)
        ):
            continue
        comp = labels[y : y + h, x : x + w] == label
        if float(gray[y : y + h, x : x + w][comp].mean()) < min_gray:
            continue
        out[y : y + h, x : x + w][comp] = False
    return smc.remove_small_components(out, 256)


def supplement_from_aux_islands(
    mask,
    aux_mask,
    *,
    min_area,
    max_area,
    min_bbox_ratio,
    max_bbox_ratio,
    max_aspect,
    min_fill,
    max_existing_overlap,
    allow_touching_frame,
    min_row_neighbors,
    min_col_neighbors,
    min_near_neighbors,
):
    count, labels, stats = smc.cc(aux_mask)
    out = mask.copy()
    rows, cols = mask.shape
    frame_area = mask.size
    base_count, _base_labels, base_stats = smc.cc(mask)
    base_boxes = []
    for base_label in range(1, base_count):
        bx = int(base_stats[base_label, 0])
        by = int(base_stats[base_label, 1])
        bw = int(base_stats[base_label, 2])
        bh = int(base_stats[base_label, 3])
        ba = int(base_stats[base_label, 4])
        if ba >= 1000:
            base_boxes.append((bx, by, bw, bh))
    added = 0
    added_pixels = 0
    for label in range(1, count):
        x = int(stats[label, 0])
        y = int(stats[label, 1])
        w = int(stats[label, 2])
        h = int(stats[label, 3])
        area = int(stats[label, 4])
        bbox_area = max(1, w * h)
        bbox_ratio = bbox_area / frame_area
        aspect = max(w / max(1, h), h / max(1, w))
        fill = area / bbox_area
        touches_frame = x == 0 or y == 0 or x + w == cols or y + h == rows
        if (
            area < min_area
            or area > max_area
            or bbox_ratio < min_bbox_ratio
            or bbox_ratio > max_bbox_ratio
            or aspect > max_aspect
            or fill < min_fill
            or (touches_frame and not allow_touching_frame)
        ):
            continue
        comp = labels[y : y + h, x : x + w] == label
        existing_overlap = int((out[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        if existing_overlap > max_existing_overlap:
            continue
        row_neighbors = 0
        col_neighbors = 0
        near_neighbors = 0
        for bx, by, bw, bh in base_boxes:
            size_ratio = bbox_area / max(1, bw * bh)
            if size_ratio < 0.35 or size_ratio > 2.80:
                continue
            vertical_overlap = max(0, min(y + h, by + bh) - max(y, by)) / max(1, min(h, bh))
            horizontal_overlap = max(0, min(x + w, bx + bw) - max(x, bx)) / max(1, min(w, bw))
            gap_x = max(0, max(bx - x - w, x - bx - bw))
            gap_y = max(0, max(by - y - h, y - by - bh))
            if vertical_overlap >= 0.45 and gap_x <= max(w, bw) * 2.20:
                row_neighbors += 1
            if horizontal_overlap >= 0.45 and gap_y <= max(h, bh) * 2.20:
                col_neighbors += 1
            if gap_x <= max(w, bw) * 1.40 and gap_y <= max(h, bh) * 1.40:
                near_neighbors += 1
        if (
            row_neighbors < min_row_neighbors
            or col_neighbors < min_col_neighbors
            or near_neighbors < min_near_neighbors
        ):
            continue
        crop = out[y : y + h, x : x + w]
        before = int(crop.sum())
        crop[comp] = True
        added += 1
        added_pixels += int(crop.sum()) - before
    return out, {"supplement_added_components": added, "supplement_added_pixels": added_pixels}


def component_neighbor_counts(box, base_boxes):
    x, y, w, h = box
    row_neighbors = 0
    col_neighbors = 0
    near_neighbors = 0
    bbox_area = max(1, w * h)
    for bx, by, bw, bh in base_boxes:
        if bx == x and by == y and bw == w and bh == h:
            continue
        size_ratio = bbox_area / max(1, bw * bh)
        if size_ratio < 0.35 or size_ratio > 2.80:
            continue
        vertical_overlap = max(0, min(y + h, by + bh) - max(y, by)) / max(1, min(h, bh))
        horizontal_overlap = max(0, min(x + w, bx + bw) - max(x, bx)) / max(1, min(w, bw))
        gap_x = max(0, max(bx - x - w, x - bx - bw))
        gap_y = max(0, max(by - y - h, y - by - bh))
        if vertical_overlap >= 0.45 and gap_x <= max(w, bw) * 2.20:
            row_neighbors += 1
        if horizontal_overlap >= 0.45 and gap_y <= max(h, bh) * 2.20:
            col_neighbors += 1
        if gap_x <= max(w, bw) * 1.40 and gap_y <= max(h, bh) * 1.40:
            near_neighbors += 1
    return row_neighbors, col_neighbors, near_neighbors


def prune_orphan_components(
    mask,
    *,
    min_area,
    max_area,
    max_bbox_ratio,
    max_aspect,
    min_fill,
    require_inside,
    max_row_neighbors,
    max_col_neighbors,
    max_near_neighbors,
):
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    rows, cols = mask.shape
    frame_area = mask.size
    boxes = []
    for label in range(1, count):
        x = int(stats[label, 0])
        y = int(stats[label, 1])
        w = int(stats[label, 2])
        h = int(stats[label, 3])
        area = int(stats[label, 4])
        if area >= min_area:
            boxes.append((x, y, w, h))
    for label in range(1, count):
        x = int(stats[label, 0])
        y = int(stats[label, 1])
        w = int(stats[label, 2])
        h = int(stats[label, 3])
        area = int(stats[label, 4])
        bbox_area = max(1, w * h)
        bbox_ratio = bbox_area / frame_area
        aspect = max(w / max(1, h), h / max(1, w))
        fill = area / bbox_area
        touches_frame = x == 0 or y == 0 or x + w == cols or y + h == rows
        if (
            area < min_area
            or area > max_area
            or bbox_ratio > max_bbox_ratio
            or aspect > max_aspect
            or fill < min_fill
            or (require_inside and touches_frame)
        ):
            continue
        row_neighbors, col_neighbors, near_neighbors = component_neighbor_counts((x, y, w, h), boxes)
        if (
            row_neighbors > max_row_neighbors
            or col_neighbors > max_col_neighbors
            or near_neighbors > max_near_neighbors
        ):
            continue
        comp = labels[y : y + h, x : x + w] == label
        out[y : y + h, x : x + w][comp] = False
    return smc.remove_small_components(out, 256)


def guarded_watershed_cut(
    mask,
    support,
    *,
    min_area,
    min_bbox_ratio,
    max_bbox_ratio,
    min_fill,
    max_fill,
    min_aspect,
    max_aspect,
    min_support_density,
    require_inside,
    peak_ratio,
    cut_radius,
    max_boundary_support,
):
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    rows, cols = mask.shape
    frame_area = mask.size
    for label in range(1, count):
        x = int(stats[label, 0])
        y = int(stats[label, 1])
        w = int(stats[label, 2])
        h = int(stats[label, 3])
        area = int(stats[label, 4])
        bbox_area = max(1, w * h)
        bbox_ratio = bbox_area / frame_area
        fill = area / bbox_area
        aspect = max(w / max(1, h), h / max(1, w))
        touches = x == 0 or y == 0 or x + w == cols or y + h == rows
        if (
            area < min_area
            or bbox_ratio < min_bbox_ratio
            or bbox_ratio > max_bbox_ratio
            or fill < min_fill
            or fill > max_fill
            or aspect < min_aspect
            or aspect > max_aspect
            or (require_inside and touches)
        ):
            continue
        comp = labels[y : y + h, x : x + w] == label
        support_crop = support[y : y + h, x : x + w] & comp
        support_density = int(support_crop.sum()) / max(1, area)
        if support_density < min_support_density:
            continue
        dist = cv2.distanceTransform(comp.astype(np.uint8), cv2.DIST_L2, 3)
        peak = float(dist.max())
        if peak < 3.0:
            continue
        seeds = (dist >= peak * peak_ratio) & comp
        seed_count, seed_labels, seed_stats = smc.cc(seeds)
        keep_seed_labels = [
            seed_label
            for seed_label in range(1, seed_count)
            if int(seed_stats[seed_label, 4]) >= 32
        ]
        if len(keep_seed_labels) < 2:
            continue
        seed_mask = np.isin(seed_labels, keep_seed_labels)
        inv_seed = (~seed_mask).astype(np.uint8)
        _, nearest = cv2.distanceTransformWithLabels(
            inv_seed,
            cv2.DIST_L2,
            3,
            labelType=cv2.DIST_LABEL_CCOMP,
        )
        nearest = nearest.astype(np.int32)
        nearest[~comp] = 0
        boundary = np.zeros(comp.shape, bool)
        horizontal = (nearest[:, 1:] != nearest[:, :-1]) & (nearest[:, 1:] > 0) & (nearest[:, :-1] > 0)
        vertical = (nearest[1:, :] != nearest[:-1, :]) & (nearest[1:, :] > 0) & (nearest[:-1, :] > 0)
        boundary[:, 1:] |= horizontal
        boundary[:, :-1] |= horizontal
        boundary[1:, :] |= vertical
        boundary[:-1, :] |= vertical
        if cut_radius:
            boundary = smc.dilate_bool(boundary, cut_radius)
        corridor = boundary & comp
        corridor_count = int(corridor.sum())
        if corridor_count == 0:
            continue
        corridor_support = int((support_crop & corridor).sum()) / corridor_count
        if corridor_support > max_boundary_support:
            continue
        edited = comp & ~corridor
        if smc.cc(edited)[0] <= smc.cc(comp)[0]:
            continue
        crop = out[y : y + h, x : x + w]
        crop[corridor] = False
    return smc.remove_small_components(out, 256)


def guarded_gray_seed_box_split(
    mask,
    gray,
    *,
    percentile,
    close_radius,
    pad_fraction,
    min_area,
    min_bbox_ratio,
    max_bbox_ratio,
    min_fill,
    max_fill,
    max_aspect,
    min_gray_mean,
    max_gray_std,
    require_touching_frame,
    min_keep_fraction,
    max_keep_fraction,
    max_seed_bbox_ratio,
):
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    rows, cols = mask.shape
    frame_area = mask.size
    for label in range(1, count):
        x = int(stats[label, 0])
        y = int(stats[label, 1])
        w = int(stats[label, 2])
        h = int(stats[label, 3])
        area = int(stats[label, 4])
        bbox_area = max(1, w * h)
        bbox_ratio = bbox_area / frame_area
        fill = area / bbox_area
        aspect = max(w / max(1, h), h / max(1, w))
        touches = x == 0 or y == 0 or x + w == cols or y + h == rows
        if (
            area < min_area
            or bbox_ratio < min_bbox_ratio
            or bbox_ratio > max_bbox_ratio
            or fill < min_fill
            or fill > max_fill
            or aspect > max_aspect
            or (require_touching_frame and not touches)
        ):
            continue
        comp = labels[y : y + h, x : x + w] == label
        gray_crop = gray[y : y + h, x : x + w]
        values = gray_crop[comp]
        if float(values.mean()) < min_gray_mean or float(values.std()) > max_gray_std:
            continue
        threshold = float(np.percentile(values, percentile))
        seed = comp & (gray_crop <= threshold)
        if close_radius:
            seed = smc.close_bool(seed, close_radius) & comp
        seed_count, seed_labels, seed_stats = smc.cc(seed)
        replacement = np.zeros(comp.shape, bool)
        emitted = 0
        for seed_label in range(1, seed_count):
            sx = int(seed_stats[seed_label, 0])
            sy = int(seed_stats[seed_label, 1])
            sw = int(seed_stats[seed_label, 2])
            sh = int(seed_stats[seed_label, 3])
            seed_area = int(seed_stats[seed_label, 4])
            if seed_area < 96 or sw < 6 or sh < 6:
                continue
            seed_aspect = max(sw / max(1, sh), sh / max(1, sw))
            if seed_aspect > 10.0 or (sw * sh) / frame_area > max_seed_bbox_ratio:
                continue
            pad = max(2, int(round(max(sw, sh) * pad_fraction)))
            replacement[
                max(0, sy - pad) : min(h, sy + sh + pad),
                max(0, sx - pad) : min(w, sx + sw + pad),
            ] = True
            emitted += 1
        if emitted < 2:
            continue
        replacement &= comp
        kept = int(replacement.sum())
        if kept < max(512, int(area * min_keep_fraction)) or kept > int(area * max_keep_fraction):
            continue
        if smc.cc(replacement)[0] <= smc.cc(comp)[0]:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[replacement] = True
    return smc.remove_small_components(out, 256)


def apply_supplement(mask, aux_mask, mode):
    if not mode:
        return mask, {"supplement_added_components": 0, "supplement_added_pixels": 0}
    if mode == "current_island1":
        return supplement_from_aux_islands(
            mask,
            aux_mask,
            min_area=1200,
            max_area=24000,
            min_bbox_ratio=0.001,
            max_bbox_ratio=0.030,
            max_aspect=2.30,
            min_fill=0.45,
            max_existing_overlap=0.35,
            allow_touching_frame=False,
            min_row_neighbors=0,
            min_col_neighbors=0,
            min_near_neighbors=0,
        )
    if mode == "current_island2":
        return supplement_from_aux_islands(
            mask,
            aux_mask,
            min_area=900,
            max_area=30000,
            min_bbox_ratio=0.0008,
            max_bbox_ratio=0.040,
            max_aspect=2.80,
            min_fill=0.35,
            max_existing_overlap=0.45,
            allow_touching_frame=False,
            min_row_neighbors=0,
            min_col_neighbors=0,
            min_near_neighbors=0,
        )
    if mode == "current_island_touch":
        return supplement_from_aux_islands(
            mask,
            aux_mask,
            min_area=1200,
            max_area=24000,
            min_bbox_ratio=0.001,
            max_bbox_ratio=0.030,
            max_aspect=2.30,
            min_fill=0.45,
            max_existing_overlap=0.35,
            allow_touching_frame=True,
            min_row_neighbors=0,
            min_col_neighbors=0,
            min_near_neighbors=0,
        )
    if mode == "current_grid1":
        return supplement_from_aux_islands(
            mask,
            aux_mask,
            min_area=1200,
            max_area=16000,
            min_bbox_ratio=0.001,
            max_bbox_ratio=0.030,
            max_aspect=2.30,
            min_fill=0.45,
            max_existing_overlap=0.35,
            allow_touching_frame=False,
            min_row_neighbors=2,
            min_col_neighbors=1,
            min_near_neighbors=3,
        )
    if mode == "current_grid2":
        return supplement_from_aux_islands(
            mask,
            aux_mask,
            min_area=1200,
            max_area=30000,
            min_bbox_ratio=0.001,
            max_bbox_ratio=0.040,
            max_aspect=2.80,
            min_fill=0.35,
            max_existing_overlap=0.45,
            allow_touching_frame=False,
            min_row_neighbors=1,
            min_col_neighbors=1,
            min_near_neighbors=3,
        )
    if mode == "current_touch_small1":
        return supplement_from_aux_islands(
            mask,
            aux_mask,
            min_area=300,
            max_area=1400,
            min_bbox_ratio=0.0002,
            max_bbox_ratio=0.0030,
            max_aspect=2.80,
            min_fill=0.65,
            max_existing_overlap=0.35,
            allow_touching_frame=True,
            min_row_neighbors=0,
            min_col_neighbors=0,
            min_near_neighbors=0,
        )
    if mode == "current_grid_touch_small1":
        supplemented, metrics = supplement_from_aux_islands(
            mask,
            aux_mask,
            min_area=1200,
            max_area=16000,
            min_bbox_ratio=0.001,
            max_bbox_ratio=0.030,
            max_aspect=2.30,
            min_fill=0.45,
            max_existing_overlap=0.35,
            allow_touching_frame=False,
            min_row_neighbors=2,
            min_col_neighbors=1,
            min_near_neighbors=3,
        )
        supplemented, small_metrics = supplement_from_aux_islands(
            supplemented,
            aux_mask,
            min_area=300,
            max_area=1400,
            min_bbox_ratio=0.0002,
            max_bbox_ratio=0.0030,
            max_aspect=2.80,
            min_fill=0.65,
            max_existing_overlap=0.35,
            allow_touching_frame=True,
            min_row_neighbors=0,
            min_col_neighbors=0,
            min_near_neighbors=0,
        )
        return supplemented, {
            "supplement_added_components": metrics["supplement_added_components"]
            + small_metrics["supplement_added_components"],
            "supplement_added_pixels": metrics["supplement_added_pixels"]
            + small_metrics["supplement_added_pixels"],
        }
    raise ValueError(f"unknown supplement mode: {mode}")


def apply_post_ops(mask, gray, evidence, post_ops):
    out = mask
    applied = []
    for op in [part for part in post_ops.split("+") if part]:
        before = out
        if op == "hull0":
            out = component_probe.protected_support_hull_prune(
                out,
                evidence,
                min_area=4096,
                max_area=30000,
                min_bbox_ratio=0.0,
                hull_pad=0,
                min_keep_fraction=0.72,
                max_removed_support_density=0.10,
                min_trim_fraction=0.005,
            )
        elif op == "hull1":
            out = component_probe.protected_support_hull_prune(
                out,
                evidence,
                min_area=4096,
                max_area=30000,
                min_bbox_ratio=0.0,
                hull_pad=1,
                min_keep_fraction=0.72,
                max_removed_support_density=0.10,
                min_trim_fraction=0.005,
            )
        elif op == "hullwide1":
            out = component_probe.protected_support_hull_prune(
                out,
                evidence,
                min_area=6000,
                max_area=140000,
                min_bbox_ratio=0.006,
                hull_pad=1,
                min_keep_fraction=0.82,
                max_removed_support_density=0.005,
                min_trim_fraction=0.020,
            )
        elif op == "hullwide2":
            out = component_probe.protected_support_hull_prune(
                out,
                evidence,
                min_area=6000,
                max_area=140000,
                min_bbox_ratio=0.006,
                hull_pad=2,
                min_keep_fraction=0.82,
                max_removed_support_density=0.005,
                min_trim_fraction=0.020,
            )
        elif op == "bright145":
            out = component_probe.bright_excess_protrusion_prune(
                out,
                gray,
                evidence,
                min_area=6000,
                min_bbox_ratio=0.015,
                protect_radius=4,
                max_removed_marker_density=0.02,
                min_removed_gray_mean=145,
                max_removed_fraction=0.18,
            )
        elif op == "bright180":
            out = component_probe.bright_excess_protrusion_prune(
                out,
                gray,
                evidence,
                min_area=6000,
                min_bbox_ratio=0.015,
                protect_radius=8,
                max_removed_marker_density=0.005,
                min_removed_gray_mean=180,
                max_removed_fraction=0.08,
            )
        elif op == "bright190":
            out = component_probe.bright_excess_protrusion_prune(
                out,
                gray,
                evidence,
                min_area=12000,
                min_bbox_ratio=0.025,
                protect_radius=8,
                max_removed_marker_density=0.005,
                min_removed_gray_mean=190,
                max_removed_fraction=0.06,
            )
        elif op == "brightlow":
            out = component_probe.bright_low_dark_outside_support_hull_trim(
                out,
                gray,
                evidence,
                min_components=24,
                max_components=40,
                min_area=8000,
                max_area=40000,
                min_bbox_ratio=0.006,
                max_bbox_ratio=0.060,
                min_fill=0.40,
                max_fill=0.995,
                max_aspect=3.50,
                hull_pad=2,
                bright_delta=12.0,
                min_removed_fraction=0.006,
                max_removed_fraction=0.040,
                min_keep_fraction=0.96,
                max_removed_protected_density=0.01,
                max_removed_dark_density=0.01,
                max_removed_marker_density=0.03,
            )
        elif op == "blockdga":
            out, _metrics = lane_guarded_support_replace(
                out,
                support_mask(evidence, "dark_grad_abs"),
                close_radius=6,
                pad_fraction=0.0,
                min_area=8000,
                min_bbox_ratio=0.030,
                max_bbox_ratio=0.180,
                min_aspect=1.0,
                max_aspect=2.0,
                max_fill=0.90,
                min_support_components=2,
                max_area_ratio=1.05,
                support_grow=2,
            )
        elif op == "blockdga_p05":
            out, _metrics = lane_guarded_support_replace(
                out,
                support_mask(evidence, "dark_grad_abs"),
                close_radius=6,
                pad_fraction=0.05,
                min_area=8000,
                min_bbox_ratio=0.030,
                max_bbox_ratio=0.180,
                min_aspect=1.0,
                max_aspect=2.0,
                max_fill=0.90,
                min_support_components=2,
                max_area_ratio=1.30,
                support_grow=2,
            )
        elif op == "blockdga_p10":
            out, _metrics = lane_guarded_support_replace(
                out,
                support_mask(evidence, "dark_grad_abs"),
                close_radius=6,
                pad_fraction=0.10,
                min_area=8000,
                min_bbox_ratio=0.030,
                max_bbox_ratio=0.180,
                min_aspect=1.0,
                max_aspect=2.0,
                max_fill=0.90,
                min_support_components=2,
                max_area_ratio=1.50,
                support_grow=2,
            )
        elif op == "blockdga_wide":
            out, _metrics = lane_guarded_support_replace(
                out,
                support_mask(evidence, "dark_grad_abs"),
                close_radius=6,
                pad_fraction=0.0,
                min_area=8000,
                min_bbox_ratio=0.020,
                max_bbox_ratio=0.200,
                min_aspect=1.0,
                max_aspect=2.6,
                max_fill=0.92,
                min_support_components=2,
                max_area_ratio=1.05,
                support_grow=2,
            )
        elif op == "blockmarker":
            out, _metrics = lane_guarded_support_replace(
                out,
                support_mask(evidence, "marker"),
                close_radius=6,
                pad_fraction=0.0,
                min_area=8000,
                min_bbox_ratio=0.030,
                max_bbox_ratio=0.180,
                min_aspect=1.0,
                max_aspect=2.0,
                max_fill=0.90,
                min_support_components=2,
                max_area_ratio=1.05,
                support_grow=2,
            )
        elif op == "gutter1":
            out = component_probe.protected_seed_gutter_prune(
                out,
                evidence,
                min_area=5000,
                max_area=120000,
                min_bbox_ratio=0.005,
                close_radius=1,
                protect_radius=2,
                min_seed_area=48,
                max_gap=36,
                min_overlap=10,
                max_removed_support_density=0.005,
                max_removed_fraction=0.08,
            )
        elif op == "gutter2":
            out = component_probe.protected_seed_gutter_prune(
                out,
                evidence,
                min_area=5000,
                max_area=140000,
                min_bbox_ratio=0.005,
                close_radius=1,
                protect_radius=3,
                min_seed_area=32,
                max_gap=52,
                min_overlap=8,
                max_removed_support_density=0.010,
                max_removed_fraction=0.12,
            )
        elif op == "partition_marker_b1":
            seed = component_probe.support_mask(evidence, "marker") | component_probe.support_mask(evidence, "strict")
            out = smc.seed_partition_windowed_components(
                out,
                seed,
                min_area=5000,
                min_bbox_ratio=0.020,
                max_bbox_ratio=0.180,
                min_fill_ratio=0.40,
                max_fill_ratio=0.92,
                min_support_density=0.06,
                allow_touching_frame=True,
                min_seed_components=3,
                boundary_band=1,
            )
        elif op == "partition_marker_b2":
            seed = component_probe.support_mask(evidence, "marker") | component_probe.support_mask(evidence, "strict")
            out = smc.seed_partition_windowed_components(
                out,
                seed,
                min_area=5000,
                min_bbox_ratio=0.020,
                max_bbox_ratio=0.180,
                min_fill_ratio=0.35,
                max_fill_ratio=0.94,
                min_support_density=0.045,
                allow_touching_frame=True,
                min_seed_components=3,
                boundary_band=2,
            )
        elif op == "partition_dga_b1":
            out = smc.seed_partition_windowed_components(
                out,
                support_mask(evidence, "dark_grad_abs"),
                min_area=5000,
                min_bbox_ratio=0.020,
                max_bbox_ratio=0.180,
                min_fill_ratio=0.35,
                max_fill_ratio=0.94,
                min_support_density=0.025,
                allow_touching_frame=True,
                min_seed_components=3,
                boundary_band=1,
            )
        elif op == "proj_marker":
            seed = component_probe.support_mask(evidence, "marker") | component_probe.support_mask(evidence, "strict")
            out = smc.projection_grid_split_evidence_windowed(
                out,
                seed,
                min_area=5000,
                min_extent=64,
                min_bbox_ratio=0.020,
                max_bbox_ratio=0.180,
                min_fill_ratio=0.35,
                max_fill_ratio=0.92,
                min_support_density=0.06,
                allow_touching_frame=True,
                band=2,
                trough_ratio=0.28,
                support_trough_ratio=0.18,
                depth=1,
                edge_margin_frac=0.08,
            )
        elif op == "proj_dga":
            out = smc.projection_grid_split_evidence_windowed(
                out,
                support_mask(evidence, "dark_grad_abs"),
                min_area=5000,
                min_extent=64,
                min_bbox_ratio=0.020,
                max_bbox_ratio=0.180,
                min_fill_ratio=0.35,
                max_fill_ratio=0.92,
                min_support_density=0.025,
                allow_touching_frame=True,
                band=2,
                trough_ratio=0.30,
                support_trough_ratio=0.20,
                depth=1,
                edge_margin_frac=0.08,
            )
        elif op == "lowlane1":
            out = component_probe.protected_low_support_lane_split(
                out,
                evidence,
                lane_support_kind="marker",
                protect_support_kind="strict",
                protect_radius=2,
                band=1,
                max_support_ratio=0.025,
                min_keep_fraction=0.88,
                max_removed_marker_density=0.005,
                max_cuts=2,
                min_gap=28,
                min_area=5000,
                min_bbox_ratio=0.020,
            )
        elif op == "lowlane2":
            out = component_probe.protected_low_support_lane_split(
                out,
                evidence,
                lane_support_kind="soft",
                protect_support_kind="marker",
                protect_radius=2,
                band=1,
                max_support_ratio=0.020,
                min_keep_fraction=0.84,
                max_removed_marker_density=0.010,
                max_cuts=3,
                min_gap=24,
                min_area=5000,
                min_bbox_ratio=0.020,
            )
        elif op == "stripe1":
            out = prune_skinny_stripe_artifacts(
                out,
                gray,
                max_short_side=20,
                min_aspect=6.0,
                max_area=4000,
                max_bbox_ratio=0.010,
                min_gray=55.0,
                require_inside=False,
            )
        elif op == "stripe2":
            out = prune_skinny_stripe_artifacts(
                out,
                gray,
                max_short_side=24,
                min_aspect=5.0,
                max_area=5000,
                max_bbox_ratio=0.012,
                min_gray=65.0,
                require_inside=False,
            )
        elif op == "stripeinner1":
            out = prune_skinny_stripe_artifacts(
                out,
                gray,
                max_short_side=20,
                min_aspect=6.0,
                max_area=4000,
                max_bbox_ratio=0.010,
                min_gray=55.0,
                require_inside=True,
            )
        elif op == "orphan_inner1":
            out = prune_orphan_components(
                out,
                min_area=512,
                max_area=9000,
                max_bbox_ratio=0.025,
                max_aspect=4.50,
                min_fill=0.50,
                require_inside=True,
                max_row_neighbors=0,
                max_col_neighbors=0,
                max_near_neighbors=1,
            )
        elif op == "orphan_inner2":
            out = prune_orphan_components(
                out,
                min_area=512,
                max_area=14000,
                max_bbox_ratio=0.035,
                max_aspect=5.00,
                min_fill=0.45,
                require_inside=True,
                max_row_neighbors=0,
                max_col_neighbors=0,
                max_near_neighbors=1,
            )
        elif op == "orphan_edge1":
            out = prune_orphan_components(
                out,
                min_area=512,
                max_area=9000,
                max_bbox_ratio=0.025,
                max_aspect=4.50,
                min_fill=0.50,
                require_inside=False,
                max_row_neighbors=0,
                max_col_neighbors=0,
                max_near_neighbors=1,
            )
        elif op == "orphan_inner_compact":
            out = prune_orphan_components(
                out,
                min_area=512,
                max_area=9000,
                max_bbox_ratio=0.025,
                max_aspect=3.20,
                min_fill=0.50,
                require_inside=True,
                max_row_neighbors=0,
                max_col_neighbors=0,
                max_near_neighbors=1,
            )
        elif op == "protopen1":
            out = component_probe.protected_component_open(
                out,
                evidence,
                enabled_rules={"large_slab", "merged", "overlap_noisy", "low_fill_mid"},
                radius=1,
                protect_radius=3,
                min_keep_fraction=0.94,
                max_removed_marker_density=0.03,
            )
        elif op == "protopen2":
            out = component_probe.protected_component_open(
                out,
                evidence,
                enabled_rules={"large_slab", "merged", "overlap_noisy", "low_fill_mid"},
                radius=2,
                protect_radius=4,
                min_keep_fraction=0.90,
                max_removed_marker_density=0.02,
            )
        elif op == "fragregrow1":
            out = component_probe.fragment_unique_regrow(
                out,
                evidence,
                enabled_rules={"large_slab", "merged", "overlap_noisy", "low_fill_mid"},
                erode_radius=2,
                regrow_radius=2,
                protect_radius=3,
                min_keep_fraction=0.86,
                max_removed_marker_density=0.03,
            )
        elif op == "fragregrow2":
            out = component_probe.fragment_unique_regrow(
                out,
                evidence,
                enabled_rules={"large_slab", "merged", "overlap_noisy", "low_fill_mid"},
                erode_radius=3,
                regrow_radius=3,
                protect_radius=4,
                min_keep_fraction=0.82,
                max_removed_marker_density=0.02,
            )
        elif op == "diagbridge1":
            out = component_probe.marker_protected_diagonal_bridge_prune(
                out,
                evidence,
                protect_radius=2,
                min_component_area=5000,
            )
        elif op == "protopen_rules1":
            out = component_probe.protected_component_open(
                out,
                evidence,
                enabled_rules={"r1", "r2", "r3", "r4", "r5"},
                radius=1,
                protect_radius=3,
                min_keep_fraction=0.94,
                max_removed_marker_density=0.03,
            )
        elif op == "protopen_rules2":
            out = component_probe.protected_component_open(
                out,
                evidence,
                enabled_rules={"r1", "r2", "r3", "r4", "r5"},
                radius=2,
                protect_radius=4,
                min_keep_fraction=0.90,
                max_removed_marker_density=0.02,
            )
        elif op == "fragregrow_rules1":
            out = component_probe.fragment_unique_regrow(
                out,
                evidence,
                enabled_rules={"r1", "r2", "r3", "r4", "r5"},
                erode_radius=2,
                regrow_radius=2,
                protect_radius=3,
                min_keep_fraction=0.86,
                max_removed_marker_density=0.03,
            )
        elif op == "fragregrow_rules2":
            out = component_probe.fragment_unique_regrow(
                out,
                evidence,
                enabled_rules={"r1", "r2", "r3", "r4", "r5"},
                erode_radius=3,
                regrow_radius=3,
                protect_radius=4,
                min_keep_fraction=0.82,
                max_removed_marker_density=0.02,
            )
        elif op == "runanti_strict1":
            out = bridge_probe.runlength_antibridge_cut(
                out,
                component_probe.support_mask(evidence, "strict"),
                min_area=4096,
                min_bbox_ratio=0.015,
                max_proj_ratio=0.18,
                max_support_ratio=0.25,
                band=2,
                min_gap=16,
                max_cuts_per_axis=6,
            )
        elif op == "runanti_soft1":
            out = bridge_probe.runlength_antibridge_cut(
                out,
                component_probe.support_mask(evidence, "soft"),
                min_area=4096,
                min_bbox_ratio=0.015,
                max_proj_ratio=0.18,
                max_support_ratio=0.25,
                band=2,
                min_gap=16,
                max_cuts_per_axis=6,
            )
        elif op == "runanti_strict2":
            out = bridge_probe.runlength_antibridge_cut(
                out,
                component_probe.support_mask(evidence, "strict"),
                min_area=4096,
                min_bbox_ratio=0.015,
                max_proj_ratio=0.22,
                max_support_ratio=0.30,
                band=3,
                min_gap=16,
                max_cuts_per_axis=6,
            )
        elif op == "erodeseed_strict1":
            out = bridge_probe.eroded_seed_corridor_cut(
                out,
                component_probe.support_mask(evidence, "strict"),
                min_area=4096,
                min_bbox_ratio=0.015,
                erode_radius=2,
                cut_radius=1,
                max_corridor_support=0.25,
                min_seed_area=48,
            )
        elif op == "watershed_strict1":
            out = bridge_probe.distance_watershed_boundary_cut(
                out,
                component_probe.support_mask(evidence, "strict"),
                min_area=4096,
                min_bbox_ratio=0.015,
                peak_ratio=0.55,
                cut_radius=1,
                max_boundary_support=0.25,
            )
        elif op == "watershed_guard1":
            out = guarded_watershed_cut(
                out,
                component_probe.support_mask(evidence, "strict"),
                min_area=20000,
                min_bbox_ratio=0.020,
                max_bbox_ratio=0.090,
                min_fill=0.50,
                max_fill=0.90,
                min_aspect=1.20,
                max_aspect=2.40,
                min_support_density=0.35,
                require_inside=True,
                peak_ratio=0.55,
                cut_radius=1,
                max_boundary_support=0.25,
            )
        elif op == "watershed_guard2":
            out = guarded_watershed_cut(
                out,
                component_probe.support_mask(evidence, "strict"),
                min_area=15000,
                min_bbox_ratio=0.015,
                max_bbox_ratio=0.100,
                min_fill=0.45,
                max_fill=0.92,
                min_aspect=1.10,
                max_aspect=2.80,
                min_support_density=0.30,
                require_inside=True,
                peak_ratio=0.50,
                cut_radius=1,
                max_boundary_support=0.30,
            )
        elif op == "watershed_smallmerge1":
            out = guarded_watershed_cut(
                out,
                component_probe.support_mask(evidence, "strict"),
                min_area=4500,
                min_bbox_ratio=0.010,
                max_bbox_ratio=0.050,
                min_fill=0.62,
                max_fill=0.92,
                min_aspect=1.00,
                max_aspect=1.80,
                min_support_density=0.25,
                require_inside=True,
                peak_ratio=0.50,
                cut_radius=1,
                max_boundary_support=0.30,
            )
        elif op == "watershed_smallmerge2":
            out = guarded_watershed_cut(
                out,
                component_probe.support_mask(evidence, "soft"),
                min_area=3500,
                min_bbox_ratio=0.006,
                max_bbox_ratio=0.060,
                min_fill=0.55,
                max_fill=0.94,
                min_aspect=1.00,
                max_aspect=2.10,
                min_support_density=0.25,
                require_inside=True,
                peak_ratio=0.45,
                cut_radius=1,
                max_boundary_support=0.35,
            )
        elif op == "softbox1":
            out = component_probe.soft_support_island_box_split(out, evidence)
        elif op == "grayseed50":
            out = component_probe.large_gray_seed_box_split(
                out,
                gray,
                percentile=50,
                close_radius=3,
                pad_fraction=0.04,
                min_keep_fraction=0.65,
                max_keep_fraction=0.995,
                require_component_increase=True,
                max_seed_bbox_ratio=0.080,
            )
        elif op == "grayseed65":
            out = component_probe.large_gray_seed_box_split(
                out,
                gray,
                percentile=65,
                close_radius=4,
                pad_fraction=0.05,
                min_keep_fraction=0.70,
                max_keep_fraction=0.995,
                require_component_increase=True,
                max_seed_bbox_ratio=0.090,
            )
        elif op == "clusterbox_marker1":
            selected = component_probe.rule_component_mask(out, evidence, {"r1", "r2", "r3", "r4", "r5"})
            replacement = component_probe.component_cluster_boxes(
                selected,
                evidence,
                support_kind="marker",
                close_radius=4,
                link=24,
                pad_fraction=0.05,
                min_area=4096,
                min_bbox_ratio=0.010,
                min_blob_area=32,
                max_blob_aspect=8.0,
                max_cluster_bbox_ratio=0.080,
                min_keep_fraction=0.60,
                min_trim_fraction=0.02,
            )
            out = smc.remove_small_components((out & ~selected) | replacement, 256)
        elif op == "clusterbox_soft1":
            selected = component_probe.rule_component_mask(out, evidence, {"r1", "r2", "r3", "r4", "r5"})
            replacement = component_probe.component_cluster_boxes(
                selected,
                evidence,
                support_kind="soft",
                close_radius=4,
                link=24,
                pad_fraction=0.05,
                min_area=4096,
                min_bbox_ratio=0.010,
                min_blob_area=32,
                max_blob_aspect=8.0,
                max_cluster_bbox_ratio=0.080,
                min_keep_fraction=0.60,
                min_trim_fraction=0.02,
            )
            out = smc.remove_small_components((out & ~selected) | replacement, 256)
        elif op == "grayseed_touch50":
            out = guarded_gray_seed_box_split(
                out,
                gray,
                percentile=50,
                close_radius=3,
                pad_fraction=0.04,
                min_area=30000,
                min_bbox_ratio=0.035,
                max_bbox_ratio=0.145,
                min_fill=0.45,
                max_fill=0.78,
                max_aspect=5.0,
                min_gray_mean=140.0,
                max_gray_std=52.0,
                require_touching_frame=True,
                min_keep_fraction=0.65,
                max_keep_fraction=0.995,
                max_seed_bbox_ratio=0.080,
            )
        elif op == "mined_residual1":
            out = component_probe.mined_residual_noise_prune(out, evidence, gray)
        elif op == "isolated_noise12":
            out = component_probe.isolated_candidate_noise_prune(
                out,
                evidence,
                min_area=256,
                distance_scale=1.2,
            )
        elif op == "dense_hull1":
            out = component_probe.adaptive_dense_board_support_hull_prune(
                out,
                gray,
                evidence,
                min_components=20,
                max_components=80,
                min_area=2000,
                max_area=120000,
                min_keep_fraction=0.70,
                max_removed_support_density=0.08,
                min_trim_fraction=0.03,
            )
        elif op == "lane_texture_rel50_b1":
            texture = (evidence["grad10"] & evidence["abs6"]) | (
                evidence["tb9"] & evidence["abs6"]
            ) | (evidence["cell"] & evidence["grad10"])
            out, _edits, _removed = internal_probe.internal_low_evidence_lane_split(
                out,
                texture,
                min_area=30000,
                min_bbox_ratio=0.050,
                min_relative_scale=5.0,
                band=1,
                max_support_ratio=0.20,
                max_removed_support_ratio=0.24,
                min_area_keep=0.82,
                max_cuts_per_axis=1,
                min_gap=48,
            )
        elif op == "lane_texture_rel60_b1":
            texture = (evidence["grad10"] & evidence["abs6"]) | (
                evidence["tb9"] & evidence["abs6"]
            ) | (evidence["cell"] & evidence["grad10"])
            out, _edits, _removed = internal_probe.internal_low_evidence_lane_split(
                out,
                texture,
                min_area=30000,
                min_bbox_ratio=0.050,
                min_relative_scale=6.0,
                band=1,
                max_support_ratio=0.20,
                max_removed_support_ratio=0.24,
                min_area_keep=0.82,
                max_cuts_per_axis=1,
                min_gap=48,
            )
        elif op == "lane_texture_rel60_b2":
            texture = (evidence["grad10"] & evidence["abs6"]) | (
                evidence["tb9"] & evidence["abs6"]
            ) | (evidence["cell"] & evidence["grad10"])
            out, _edits, _removed = internal_probe.internal_low_evidence_lane_split(
                out,
                texture,
                min_area=30000,
                min_bbox_ratio=0.050,
                min_relative_scale=6.0,
                band=2,
                max_support_ratio=0.28,
                max_removed_support_ratio=0.32,
                min_area_keep=0.82,
                max_cuts_per_axis=2,
                min_gap=48,
            )
        elif op == "lane_texture_rel60_b1_cc16":
            count, _labels, _stats = smc.cc(out)
            if count - 1 >= 16:
                texture = (evidence["grad10"] & evidence["abs6"]) | (
                    evidence["tb9"] & evidence["abs6"]
                ) | (evidence["cell"] & evidence["grad10"])
                out, _edits, _removed = internal_probe.internal_low_evidence_lane_split(
                    out,
                    texture,
                    min_area=30000,
                    min_bbox_ratio=0.050,
                    min_relative_scale=6.0,
                    band=1,
                    max_support_ratio=0.20,
                    max_removed_support_ratio=0.24,
                    min_area_keep=0.82,
                    max_cuts_per_axis=1,
                    min_gap=48,
                )
        else:
            raise ValueError(f"unknown post op: {op}")
        if not np.array_equal(out, before):
            applied.append(op)
    return out, {"post_changed": int(bool(applied)), "post_applied_count": len(applied)}


def parse_configs(configs):
    parsed = []
    for config in configs:
        fields = dict(part.split("=", 1) for part in config.split(",") if part)
        parsed.append(
            {
                "name": fields.get("name")
                or (
                    f"lane_{fields.get('base', 'long')}_{fields.get('support', 'dark_grad_abs')}"
                    f"_c{fields.get('close', '6')}_p{fields.get('pad', '0')}"
                    f"_br{fields.get('br', '0.08')}_a{fields.get('aspect', '2.0')}"
                    f"{('_post_' + fields['post']) if fields.get('post') else ''}"
                ),
                "base": fields.get("base", "long"),
                "support": fields.get("support", "dark_grad_abs"),
                "close": int(fields.get("close", "6")),
                "pad": float(fields.get("pad", "0")),
                "br": float(fields.get("br", "0.08")),
                "aspect": float(fields.get("aspect", "2.0")),
                "min_area": int(fields.get("min_area", "8000")),
                "max_br": float(fields.get("max_br", "1.0")),
                "min_support_components": int(fields.get("min_support_components", "2")),
                "max_area_ratio": float(fields.get("max_area_ratio", "1.05")),
                "max_aspect": float(fields.get("max_aspect", "999")),
                "max_fill": float(fields.get("max_fill", "1.0")),
                "support_grow": int(fields.get("support_grow", "2")),
                "post": fields.get("post", ""),
                "supp": fields.get("supp", ""),
            }
        )
    return parsed


def summarize(rows):
    def vals(key):
        return [float(row[key]) for row in rows]

    def total(key):
        return sum(vals(key))

    def avg(key):
        values = vals(key)
        return sum(values) / len(values) if values else 0.0

    return {
        "frames": len(rows),
        "strict_score_avg": avg("strict_score"),
        "strict_score_p05": smc.percentile(vals("strict_score"), 0.05),
        "solid_recall_avg": avg("solid_recall"),
        "solid_precision_avg": avg("solid_precision"),
        "marker_recall_avg": avg("marker_recall"),
        "missed_components_sum": total("missed_components"),
        "weak_components_sum": total("weak_components"),
        "merged_extra_tags_sum": total("merged_extra_tags"),
        "slab_component_count_sum": total("slab_component_count"),
        "large_noise_components_sum": total("large_noise_components"),
        "overlap_large_fp_components_sum": total("overlap_large_fp_components"),
        "candidate_pixels_sum": total("candidate_pixels"),
        "candidate_row_runs_sum": total("candidate_row_runs"),
        "pixel_ratio_p95": smc.percentile(vals("pixel_ratio"), 0.95),
        "row_run_ratio_p95": smc.percentile(vals("row_run_ratio"), 0.95),
        "lane_replacements_sum": total("lane_replacements"),
        "lane_replaced_pixels_sum": total("lane_replaced_pixels"),
        "lane_emitted_boxes_sum": total("lane_emitted_boxes"),
        "post_changed_sum": total("post_changed"),
        "post_applied_count_sum": total("post_applied_count"),
        "supplement_added_components_sum": total("supplement_added_components"),
        "supplement_added_pixels_sum": total("supplement_added_pixels"),
    }


def write_csv(path, rows):
    if not rows:
        return
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(rows[0].keys()))
        writer.writeheader()
        writer.writerows(rows)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--images", type=Path, default=ROOT / "testing/aruco16h5_webcam_cases")
    parser.add_argument("--golden-root", type=Path, default=ROOT / "target/golden_masks_geometry_darkmodules_20260625_234545")
    parser.add_argument("--out-dir", type=Path, required=True)
    parser.add_argument("--long-summary", type=Path, default=DEFAULT_LONG_SUMMARY)
    parser.add_argument("--ids", default=None, help="Comma-separated image ids to evaluate.")
    parser.add_argument("--sheet", action="store_true")
    parser.add_argument("--worst", type=int, default=24)
    parser.add_argument(
        "--config",
        action="append",
        default=None,
        help="Comma-separated key=value config. Keys: base,support,close,pad,br,aspect,min_area,min_support_components,max_area_ratio,support_grow,name.",
    )
    args = parser.parse_args()

    long_variant = load_long_variant(args.long_summary)
    configs = parse_configs(
        args.config
        or [
            "base=long,support=dark_grad_abs,close=6,pad=0,br=0.08,aspect=1.8",
            "base=long,support=dark_grad_abs,close=6,pad=0,br=0.08,aspect=2.0",
            "base=long,support=dark_grad_abs,close=6,pad=0,br=0.08,aspect=2.5",
            "base=long,support=dark_grad_abs,close=6,pad=0,br=0.08,aspect=3.0",
        ]
    )
    wanted_ids = set(args.ids.split(",")) if args.ids else None
    args.out_dir.mkdir(parents=True, exist_ok=True)

    detail_by_config = {config["name"]: [] for config in configs}
    sheet_by_config = {config["name"]: [] for config in configs}

    for manifest_row in smc.read_manifest(args.images):
        label = manifest_row["id"]
        if wanted_ids and label not in wanted_ids:
            continue
        solid_path = args.golden_root / "solid_masks" / f"{label}_solid.png"
        marker_path = args.golden_root / "expected_marker_masks" / f"{label}_expected_marker.png"
        if not solid_path.exists() or not marker_path.exists():
            continue

        gray = smc.load_gray(args.images, manifest_row)
        _core, evidence, _, _ = component_probe.anchor.base_pipeline(gray)
        bases = {}
        if any(config["base"] == "current" or config["supp"].startswith("current_") for config in configs):
            bases["current"] = build_current(gray)
        if any(config["base"] == "long" for config in configs):
            bases["long"] = build_component(gray, long_variant)
        supports = {kind: support_mask(evidence, kind) for kind in {config["support"] for config in configs}}

        solid = smc.load_mask(solid_path)
        marker = smc.load_mask(marker_path)
        solid_count, solid_labels, solid_stats = smc.cc(solid)

        for config in configs:
            candidate, lane_metrics = lane_guarded_support_replace(
                bases[config["base"]],
                supports[config["support"]],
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
            candidate, post_metrics = apply_post_ops(candidate, gray, evidence, config["post"])
            candidate, supplement_metrics = apply_supplement(candidate, bases["current"], config["supp"])
            metrics = smc.score_candidate(candidate, solid, marker, solid_labels, solid_stats, solid_count)
            metrics["strict_score"] = dual.strict_quality_score(metrics)
            row = {
                "label": label,
                "variant": config["name"],
                **{key: csv_value(value) for key, value in metrics.items()},
                **lane_metrics,
                **post_metrics,
                **supplement_metrics,
            }
            detail_by_config[config["name"]].append(row)
            if args.sheet:
                sheet_by_config[config["name"]].append((label, gray, solid, marker, candidate, metrics))

    summary_rows = []
    for config in configs:
        name = config["name"]
        rows = detail_by_config[name]
        write_csv(args.out_dir / f"{safe_name(name)}_detail.csv", rows)
        if rows:
            summary_rows.append({"variant": name, **{key: csv_value(value) for key, value in summarize(rows).items()}})
        if args.sheet and sheet_by_config[name]:
            ordered = sorted(sheet_by_config[name], key=lambda item: item[-1]["strict_score"])
            smc.make_sheet(ordered[: args.worst], args.out_dir / f"{safe_name(name)}_worst{args.worst}_sheet.png", cols=3, thumb_w=320)
            smc.make_sheet(ordered, args.out_dir / f"{safe_name(name)}_all_sheet.png", cols=3, thumb_w=280)

    summary_rows.sort(key=lambda row: float(row["strict_score_avg"]), reverse=True)
    write_csv(args.out_dir / "summary.csv", summary_rows)
    for row in summary_rows:
        print(
            "{variant} strict {strict_score_avg} p05 {strict_score_p05} "
            "sr {solid_recall_avg} sp {solid_precision_avg} mr {marker_recall_avg} "
            "miss {missed_components_sum} weak {weak_components_sum} merge {merged_extra_tags_sum} "
            "slab {slab_component_count_sum} noise {large_noise_components_sum} "
            "pix95 {pixel_ratio_p95} row95 {row_run_ratio_p95} repl {lane_replacements_sum} "
            "post {post_changed_sum} supp {supplement_added_components_sum}".format(**row)
        )
    print(args.out_dir)


if __name__ == "__main__":
    main()
