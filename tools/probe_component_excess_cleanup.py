#!/usr/bin/env python3
import argparse
import csv
import hashlib
import importlib.util
from pathlib import Path

import cv2
import numpy as np


ROOT = Path(__file__).resolve().parents[1]


def load_module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


smc = load_module("score_mask_candidates", ROOT / "tools" / "score_mask_candidates.py")
anchor = load_module(
    "probe_mask_anchor_rebuild_variants",
    ROOT / "tools" / "probe_mask_anchor_rebuild_variants.py",
)
dual = load_module(
    "evaluate_dual_golden_mask_quality",
    ROOT / "tools" / "evaluate_dual_golden_mask_quality.py",
)
tgt = load_module("probe_mask_targeted_variants", ROOT / "tools" / "probe_mask_targeted_variants.py")


def support_mask(evidence, kind):
    marker = tgt.marker_core(evidence)
    if kind == "marker":
        return marker
    if kind == "soft":
        return marker | (evidence["dark"] & (evidence["grad8"] | evidence["abs5"])) | (
            evidence["cell"] & (evidence["tb7"] | evidence["grad8"])
        )
    if kind == "strict":
        return (evidence["dark"] & evidence["grad10"] & evidence["abs6"]) | (
            evidence["cell"] & evidence["tb9"] & evidence["grad10"]
        )
    raise ValueError(kind)


def suspicious_component(w, h, area, frame_area, min_area, min_bbox_ratio, min_fill=None):
    bbox_area = max(1, w * h)
    bbox_ratio = bbox_area / frame_area
    if area < min_area or bbox_ratio < min_bbox_ratio:
        return False
    if min_fill is not None and area / bbox_area < min_fill:
        return False
    return True


def support_distance_clamp(
    mask,
    evidence,
    support_kind,
    grow,
    min_area,
    min_bbox_ratio,
    min_keep_fraction,
    min_trim_fraction,
):
    support = support_mask(evidence, support_kind)
    grown_support = smc.dilate_bool(support, grow)
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if not suspicious_component(w, h, area, frame_area, min_area, min_bbox_ratio):
            continue
        comp = labels[y : y + h, x : x + w] == label
        kept = comp & grown_support[y : y + h, x : x + w]
        kept_area = int(kept.sum())
        if kept_area < max(256, int(area * min_keep_fraction)):
            continue
        if kept_area > int(area * (1.0 - min_trim_fraction)):
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[kept] = True
    return smc.remove_small_components(out, 256)


def component_rule_hits(comp, evidence_crop, area, w, h, frame_area):
    bbox_area = max(1, w * h)
    bbox_ratio = bbox_area / frame_area
    fill = area / bbox_area
    aspect = max(w / max(1, h), h / max(1, w))
    dark_density = int((evidence_crop["dark"] & comp).sum()) / max(1, area)
    cell_density = int((evidence_crop["cell"] & comp).sum()) / max(1, area)
    row_runs_per_kpx = smc.row_run_count(comp) * 1000.0 / max(1, area)
    hits = set()
    if area >= 90000 and bbox_ratio >= 0.12:
        hits.add("r1")
    if area >= 5000 and fill <= 0.80 and aspect >= 1.20 and dark_density <= 0.50:
        hits.add("r2")
    if area >= 22000 and fill <= 0.90 and aspect >= 1.20 and dark_density <= 0.50:
        hits.add("r3")
    if area >= 1000 and bbox_ratio >= 0.015 and row_runs_per_kpx >= 15 and dark_density <= 0.50:
        hits.add("r4")
    if area >= 2500 and fill <= 0.95 and row_runs_per_kpx >= 15 and cell_density <= 0.55:
        hits.add("r5")
    return hits


def rule_component_mask(mask, evidence, enabled_rules):
    count, labels, stats = smc.cc(mask)
    selected = np.zeros(mask.shape, bool)
    frame_area = mask.size
    enabled = set(enabled_rules)
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        comp = labels[y : y + h, x : x + w] == label
        evidence_crop = {
            key: value[y : y + h, x : x + w]
            for key, value in evidence.items()
            if isinstance(value, np.ndarray) and value.shape == mask.shape
        }
        if component_rule_hits(comp, evidence_crop, area, w, h, frame_area) & enabled:
            selected[y : y + h, x : x + w] |= comp
    return selected


def rule_gated_projection_cut(mask, evidence, support_kind, enabled_rules, band, trough, support_trough, depth):
    selected = rule_component_mask(mask, evidence, enabled_rules)
    if not selected.any():
        return mask.copy()
    support = support_mask(evidence, support_kind)
    split = smc.projection_grid_split_evidence_gated(
        selected,
        support,
        min_area=512,
        min_extent=32,
        min_bbox_ratio=0.0,
        band=band,
        trough_ratio=trough,
        support_trough_ratio=support_trough,
        depth=depth,
        edge_margin_frac=0.03,
        require_touching_frame=False,
    )
    return smc.remove_small_components((mask & ~selected) | split, 256)


def _valley_centers(proj, support_proj, band, trough_ratio, support_trough_ratio, edge_margin_frac, min_gap, max_cuts):
    extent = int(proj.shape[0])
    lo = max(band + 1, int(round(extent * edge_margin_frac)))
    hi = min(extent - band - 1, int(round(extent * (1.0 - edge_margin_frac))))
    if hi <= lo:
        return []
    proj = proj.astype(np.float32)
    support_proj = support_proj.astype(np.float32)
    if extent >= 32:
        kernel = np.ones(5, np.float32) / 5.0
        proj = np.convolve(proj, kernel, mode="same")
        support_proj = np.convolve(support_proj, kernel, mode="same")
    positives = proj[proj > 0]
    support_positives = support_proj[support_proj > 0]
    if positives.size == 0 or support_positives.size == 0:
        return []
    median = float(np.median(positives))
    support_median = float(np.median(support_positives))
    if median <= 0.0 or support_median <= 0.0:
        return []

    candidates = np.where(
        (np.arange(extent) >= lo)
        & (np.arange(extent) < hi)
        & (proj > 0)
        & (proj <= median * trough_ratio)
        & (support_proj <= support_median * support_trough_ratio)
    )[0]
    if candidates.size == 0:
        return []

    groups = []
    start = int(candidates[0])
    prev = int(candidates[0])
    for value in candidates[1:]:
        value = int(value)
        if value == prev + 1:
            prev = value
            continue
        groups.append((start, prev))
        start = prev = value
    groups.append((start, prev))

    centers = []
    for start, end in groups:
        segment = np.arange(start, end + 1)
        score = (proj[segment] / median) + (support_proj[segment] / support_median)
        centers.append((float(score.min()), int(segment[int(score.argmin())])))
    centers.sort()

    selected = []
    for _score, center in centers:
        if all(abs(center - seen) >= min_gap for seen in selected):
            selected.append(center)
        if len(selected) >= max_cuts:
            break
    return sorted(selected)


def rule_gated_multi_projection_cut(
    mask,
    evidence,
    support_kind,
    enabled_rules,
    band,
    trough_ratio,
    support_trough_ratio,
    max_cuts_per_axis,
    min_gap,
    min_keep_fraction,
    require_split,
    max_result_bbox_ratio=None,
    regrow_radius=0,
):
    selected = rule_component_mask(mask, evidence, enabled_rules)
    if not selected.any():
        return mask.copy()
    support = support_mask(evidence, support_kind)
    count, labels, stats = smc.cc(selected)
    out = mask.copy()
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if w < min_gap * 2 and h < min_gap * 2:
            continue
        comp = labels[y : y + h, x : x + w] == label
        support_comp = support[y : y + h, x : x + w] & comp
        edited = comp.copy()

        x_centers = _valley_centers(
            comp.sum(axis=0),
            support_comp.sum(axis=0),
            band,
            trough_ratio,
            support_trough_ratio,
            0.03,
            min_gap,
            max_cuts_per_axis,
        )
        y_centers = _valley_centers(
            comp.sum(axis=1),
            support_comp.sum(axis=1),
            band,
            trough_ratio,
            support_trough_ratio,
            0.03,
            min_gap,
            max_cuts_per_axis,
        )
        if not x_centers and not y_centers:
            continue
        for center in x_centers:
            edited[:, max(0, center - band) : min(w, center + band + 1)] = False
        for center in y_centers:
            edited[max(0, center - band) : min(h, center + band + 1), :] = False

        if regrow_radius > 0:
            frag_count, frag_labels, frag_stats = smc.cc(edited)
            claims = np.zeros(edited.shape, np.uint16)
            regrown = np.zeros(edited.shape, bool)
            for frag_label in range(1, frag_count):
                frag_area = int(frag_stats[frag_label, cv2.CC_STAT_AREA])
                if frag_area < 256:
                    continue
                frag = frag_labels == frag_label
                expanded = smc.dilate_bool(frag, regrow_radius) & comp
                claims[expanded] += 1
            for frag_label in range(1, frag_count):
                frag_area = int(frag_stats[frag_label, cv2.CC_STAT_AREA])
                if frag_area < 256:
                    continue
                frag = frag_labels == frag_label
                expanded = smc.dilate_bool(frag, regrow_radius) & comp
                regrown |= expanded & (claims == 1)
            if int(regrown.sum()) >= int(edited.sum()):
                edited = regrown

        kept_area = int(edited.sum())
        if kept_area < max(256, int(area * min_keep_fraction)):
            continue
        if require_split:
            old_count, _, _ = smc.cc(comp)
            new_count, _, _ = smc.cc(edited)
            if new_count <= old_count:
                continue
        if max_result_bbox_ratio is not None:
            new_count, _new_labels, new_stats = smc.cc(edited)
            max_bbox_ratio = 0.0
            for new_label in range(1, new_count):
                nw = int(new_stats[new_label, cv2.CC_STAT_WIDTH])
                nh = int(new_stats[new_label, cv2.CC_STAT_HEIGHT])
                narea = int(new_stats[new_label, cv2.CC_STAT_AREA])
                if narea < 256:
                    continue
                max_bbox_ratio = max(max_bbox_ratio, (nw * nh) / mask.size)
            if max_bbox_ratio > max_result_bbox_ratio:
                continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[edited] = True
    return smc.remove_small_components(out, 256)


def rule_gated_distance_clamp(
    mask,
    evidence,
    support_kind,
    enabled_rules,
    grow,
    min_keep_fraction,
    min_trim_fraction,
):
    selected = rule_component_mask(mask, evidence, enabled_rules)
    if not selected.any():
        return mask.copy()
    support = support_mask(evidence, support_kind)
    grown_support = smc.dilate_bool(support, grow)
    count, labels, stats = smc.cc(selected)
    out = mask.copy()
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        comp = labels[y : y + h, x : x + w] == label
        kept = comp & grown_support[y : y + h, x : x + w]
        kept_area = int(kept.sum())
        if kept_area < max(256, int(area * min_keep_fraction)):
            continue
        if kept_area > int(area * (1.0 - min_trim_fraction)):
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[kept] = True
    return smc.remove_small_components(out, 256)


def low_support_component_prune(
    mask,
    evidence,
    support_kind,
    min_area,
    min_bbox_ratio,
    min_marker_density,
    min_support_density,
):
    support = support_mask(evidence, support_kind)
    marker = support_mask(evidence, "marker")
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < min_area or (w * h) / frame_area < min_bbox_ratio:
            continue
        comp = labels[y : y + h, x : x + w] == label
        marker_density = int((marker[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        support_density = int((support[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        if marker_density >= min_marker_density or support_density >= min_support_density:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
    return smc.remove_small_components(out, 256)


def edge_touch_rowrun_prune(
    mask,
    min_bbox_ratio,
    min_row_runs_per_kpx,
    min_touches,
    min_area=256,
):
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < min_area or (w * h) / frame_area < min_bbox_ratio:
            continue
        comp = labels[y : y + h, x : x + w] == label
        row_runs_per_kpx = smc.row_run_count(comp) * 1000.0 / max(1, area)
        touches = (
            int(x == 0)
            + int(y == 0)
            + int(x + w == mask.shape[1])
            + int(y + h == mask.shape[0])
        )
        if row_runs_per_kpx < min_row_runs_per_kpx or touches < min_touches:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
    return smc.remove_small_components(out, 256)


def low_fill_strict_noise_prune(
    mask,
    evidence,
    min_area,
    max_fill,
    max_aspect,
    max_strict_density,
):
    strict = support_mask(evidence, "strict")
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < min_area:
            continue
        bbox_area = max(1, w * h)
        fill = area / bbox_area
        aspect = max(w / max(1, h), h / max(1, w))
        if fill > max_fill or aspect > max_aspect:
            continue
        comp = labels[y : y + h, x : x + w] == label
        strict_density = int((strict[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        if strict_density > max_strict_density:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
    return smc.remove_small_components(out, 256)


def elongated_low_strict_noise_prune(
    mask,
    evidence,
    min_area,
    min_aspect,
    max_strict_density,
):
    strict = support_mask(evidence, "strict")
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < min_area:
            continue
        aspect = max(w / max(1, h), h / max(1, w))
        if aspect < min_aspect:
            continue
        comp = labels[y : y + h, x : x + w] == label
        strict_density = int((strict[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        if strict_density > max_strict_density:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
    return smc.remove_small_components(out, 256)


def low_fill_elongated_shape_prune(mask, min_area, max_fill, min_aspect, min_extent):
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < min_area or max(w, h) < min_extent:
            continue
        fill = area / max(1, w * h)
        aspect = max(w / max(1, h), h / max(1, w))
        if fill <= max_fill and aspect >= min_aspect:
            out[labels == label] = False
    return smc.remove_small_components(out, 256)


def edge_small_low_dark_prune(mask, dark_evidence, max_area, max_dark_density, edge_margin):
    height, width = mask.shape
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area > max_area:
            continue
        touches_edge_band = (
            x <= edge_margin
            or y <= edge_margin
            or x + w >= width - edge_margin
            or y + h >= height - edge_margin
        )
        if not touches_edge_band:
            continue
        comp = labels[y : y + h, x : x + w] == label
        dark_density = int((dark_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        if dark_density > max_dark_density:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
    return smc.remove_small_components(out, 256)


def frame_false_positive_prune(mask, evidence):
    height, width = mask.shape
    frame_area = mask.size
    soft = support_mask(evidence, "soft")
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        touches_frame = x == 0 or y == 0 or x + w == width or y + h == height
        if not touches_frame:
            continue
        comp = labels[y : y + h, x : x + w] == label
        bbox_ratio = (w * h) / frame_area
        aspect = max(w / max(1, h), h / max(1, w))
        dark_density = int((evidence["dark"][y : y + h, x : x + w] & comp).sum()) / max(1, area)
        soft_density = int((soft[y : y + h, x : x + w] & comp).sum()) / max(1, area)

        large_edge_slab = area >= 12000 and 0.012 <= bbox_ratio <= 0.021 and dark_density <= 0.40
        high_bbox_panel = (
            area >= 28000
            and 0.030 <= bbox_ratio <= 0.050
            and aspect <= 1.70
            and soft_density <= 0.65
            and dark_density <= 0.42
        )
        narrow_edge_strip = 8000 <= area <= 12000 and aspect >= 2.50 and dark_density <= 0.30
        if not (large_edge_slab or high_bbox_panel or narrow_edge_strip):
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
    return smc.remove_small_components(out, 256)


def isolated_cell_noise_prune(
    mask,
    evidence,
    max_area,
    max_bbox_ratio,
    min_cell_density,
    max_dark_density,
    min_abs_density,
    min_row_runs_per_kpx,
):
    frame_area = mask.size
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area > max_area or (w * h) / frame_area > max_bbox_ratio:
            continue
        comp = labels[y : y + h, x : x + w] == label
        cell_density = int((evidence["cell"][y : y + h, x : x + w] & comp).sum()) / max(1, area)
        dark_density = int((evidence["dark"][y : y + h, x : x + w] & comp).sum()) / max(1, area)
        abs_density = int((evidence["abs5"][y : y + h, x : x + w] & comp).sum()) / max(1, area)
        row_runs_per_kpx = smc.row_run_count(comp) * 1000.0 / max(1, area)
        if cell_density < min_cell_density:
            continue
        if dark_density > max_dark_density:
            continue
        if abs_density < min_abs_density:
            continue
        if row_runs_per_kpx < min_row_runs_per_kpx:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
    return smc.remove_small_components(out, 256)


def edge_strip_support_clamp(
    mask,
    evidence,
    support_kind,
    grow_radius,
    max_area,
    min_aspect,
    min_trim_fraction,
    min_keep_fraction,
    max_bbox_ratio,
    max_row_runs_per_kpx,
):
    support = support_mask(evidence, support_kind)
    if grow_radius:
        support = smc.dilate_bool(support, grow_radius)
    height, width = mask.shape
    frame_area = mask.size
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area > max_area or (w * h) / frame_area > max_bbox_ratio:
            continue
        touches_frame = x == 0 or y == 0 or x + w == width or y + h == height
        if not touches_frame:
            continue
        aspect = max(w / max(1, h), h / max(1, w))
        if aspect < min_aspect:
            continue
        comp = labels[y : y + h, x : x + w] == label
        row_runs_per_kpx = smc.row_run_count(comp) * 1000.0 / max(1, area)
        if row_runs_per_kpx > max_row_runs_per_kpx:
            continue
        kept = comp & support[y : y + h, x : x + w]
        kept_area = int(kept.sum())
        if kept_area < max(128, int(area * min_keep_fraction)):
            continue
        if kept_area > int(area * (1.0 - min_trim_fraction)):
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[kept] = True
    return smc.remove_small_components(out, 256)


def low_abs_marker_ring_noise_prune(
    mask,
    evidence,
    max_abs_density,
    min_marker_ring_density,
    ring_radius,
):
    marker = support_mask(evidence, "marker")
    height, width = mask.shape
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        comp = labels[y : y + h, x : x + w] == label
        abs_density = int((evidence["abs5"][y : y + h, x : x + w] & comp).sum()) / max(1, area)
        if abs_density > max_abs_density:
            continue

        y0 = max(0, y - ring_radius)
        y1 = min(height, y + h + ring_radius)
        x0 = max(0, x - ring_radius)
        x1 = min(width, x + w + ring_radius)
        ring = np.ones((y1 - y0, x1 - x0), bool)
        ring[y - y0 : y + h - y0, x - x0 : x + w - x0] = False
        if not ring.any():
            continue
        marker_ring_density = float(marker[y0:y1, x0:x1][ring].mean())
        if marker_ring_density < min_marker_ring_density:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
    return smc.remove_small_components(out, 256)


def low_abs_strict_halo_noise_prune(
    mask,
    evidence,
    max_abs6_density,
    min_strict_ring_density,
    ring_radius,
):
    strict = support_mask(evidence, "strict")
    height, width = mask.shape
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        comp = labels[y : y + h, x : x + w] == label
        abs6_density = int((evidence["abs6"][y : y + h, x : x + w] & comp).sum()) / max(1, area)
        if abs6_density > max_abs6_density:
            continue

        y0 = max(0, y - ring_radius)
        y1 = min(height, y + h + ring_radius)
        x0 = max(0, x - ring_radius)
        x1 = min(width, x + w + ring_radius)
        ring = np.ones((y1 - y0, x1 - x0), bool)
        ring[y - y0 : y + h - y0, x - x0 : x + w - x0] = False
        if not ring.any():
            continue
        strict_ring_density = float(strict[y0:y1, x0:x1][ring].mean())
        if strict_ring_density < min_strict_ring_density:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
    return smc.remove_small_components(out, 256)


def low_soft_dark_ring_noise_prune(
    mask,
    evidence,
    max_soft_density,
    min_dark_ring_density,
    ring_radius,
):
    soft = support_mask(evidence, "soft")
    height, width = mask.shape
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        comp = labels[y : y + h, x : x + w] == label
        soft_density = int((soft[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        if soft_density > max_soft_density:
            continue

        y0 = max(0, y - ring_radius)
        y1 = min(height, y + h + ring_radius)
        x0 = max(0, x - ring_radius)
        x1 = min(width, x + w + ring_radius)
        ring = np.ones((y1 - y0, x1 - x0), bool)
        ring[y - y0 : y + h - y0, x - x0 : x + w - x0] = False
        if not ring.any():
            continue
        dark_ring_density = float(evidence["dark"][y0:y1, x0:x1][ring].mean())
        if dark_ring_density < min_dark_ring_density:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
    return smc.remove_small_components(out, 256)


def bright_edge_noise_prune(mask, gray, min_gray_mean):
    height, width = mask.shape
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        touches_frame = x == 0 or y == 0 or x + w == width or y + h == height
        if not touches_frame:
            continue
        comp = labels[y : y + h, x : x + w] == label
        gray_mean = float(gray[y : y + h, x : x + w][comp].mean())
        if gray_mean < min_gray_mean:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
    return smc.remove_small_components(out, 256)


def mined_residual_noise_prune(mask, evidence, gray):
    strict = support_mask(evidence, "strict")
    height, width = mask.shape
    frame_area = mask.size
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        comp = labels[y : y + h, x : x + w] == label
        bbox_ratio = (w * h) / frame_area
        touches = int(x == 0) + int(y == 0) + int(x + w == width) + int(y + h == height)
        ymid = (y + h * 0.5) / height
        gray_mean = float(gray[y : y + h, x : x + w][comp].mean())
        abs6_density = int((evidence["abs6"][y : y + h, x : x + w] & comp).sum()) / max(1, area)

        y0 = max(0, y - 12)
        y1 = min(height, y + h + 12)
        x0 = max(0, x - 12)
        x1 = min(width, x + w + 12)
        ring = np.ones((y1 - y0, x1 - x0), bool)
        ring[y - y0 : y + h - y0, x - x0 : x + w - x0] = False
        strict_ring_density = float(strict[y0:y1, x0:x1][ring].mean()) if ring.any() else 0.0

        edge_small_ring = bbox_ratio <= 0.015 and touches >= 1 and strict_ring_density >= 0.30
        bottom_low_abs_small = bbox_ratio <= 0.005 and abs6_density <= 0.60 and ymid >= 0.85
        dark_tiny_interior = bbox_ratio <= 0.002 and touches == 0 and gray_mean <= 60.0
        if not (edge_small_ring or bottom_low_abs_small or dark_tiny_interior):
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
    return smc.remove_small_components(out, 256)


def low_fill_mid_aspect_noise_prune(mask):
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        fill = area / max(1, w * h)
        aspect = max(w / max(1, h), h / max(1, w))
        if fill > 0.60 or aspect < 1.50 or aspect > 2.50:
            continue
        out[labels == label] = False
    return smc.remove_small_components(out, 256)


def thin_edge_strip_marker_clamp(mask, evidence):
    marker = smc.dilate_bool(support_mask(evidence, "marker"), 4)
    height, width = mask.shape
    frame_area = mask.size
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        touches_frame = x == 0 or y == 0 or x + w == width or y + h == height
        if not touches_frame:
            continue
        bbox_ratio = (w * h) / frame_area
        aspect = max(w / max(1, h), h / max(1, w))
        if area > 8000 or bbox_ratio > 0.010 or aspect < 8.0:
            continue
        comp = labels[y : y + h, x : x + w] == label
        row_runs_per_kpx = smc.row_run_count(comp) * 1000.0 / max(1, area)
        if row_runs_per_kpx < 35.0 or row_runs_per_kpx > 80.0:
            continue
        kept = comp & marker[y : y + h, x : x + w]
        kept_area = int(kept.sum())
        if kept_area < max(128, int(area * 0.05)):
            continue
        if kept_area > int(area * 0.90):
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[kept] = True
    return smc.remove_small_components(out, 256)


def boxy_darkcell_close_clamp(mask, evidence, gray):
    dark_cell = evidence["dark"] | evidence["cell"]
    support = smc.dilate_bool(dark_cell, 6)
    frame_area = mask.size
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < 4096 or area > 20000:
            continue
        if (w * h) / frame_area > 0.035:
            continue
        fill = area / max(1, w * h)
        aspect = max(w / max(1, h), h / max(1, w))
        if fill < 0.80 or aspect > 1.50:
            continue
        comp = labels[y : y + h, x : x + w] == label
        gray_mean = float(gray[y : y + h, x : x + w][comp].mean())
        if gray_mean > 80.0:
            continue
        dark_cell_density = int((dark_cell[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        if dark_cell_density > 0.80:
            continue
        clipped = support[y : y + h, x : x + w] & comp
        clipped = smc.close_bool(clipped, 2) & comp
        clipped_area = int(clipped.sum())
        if clipped_area < max(256, int(area * 0.55)):
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[clipped] = True
    return smc.remove_small_components(out, 256)


def overmask_darkcell_close_clamp(mask, evidence, gray):
    dark_cell = evidence["dark"] | evidence["cell"]
    marker = anchor.tgt.marker_core(evidence)
    strict = evidence["dark"] & evidence["grad10"] & evidence["abs6"]
    support = smc.dilate_bool(dark_cell, 8)
    frame_area = mask.size
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        if area < 20000 or area > 140000:
            continue
        if bbox_ratio < 0.015 or bbox_ratio > 0.18:
            continue
        fill = area / max(1, w * h)
        aspect = max(w / max(1, h), h / max(1, w))
        if fill < 0.65 or aspect > 1.45:
            continue
        comp = labels[y : y + h, x : x + w] == label
        gray_mean = float(gray[y : y + h, x : x + w][comp].mean())
        if gray_mean < 40.0:
            continue
        marker_density = int((marker[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        strict_density = int((strict[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        dark_cell_density = int((dark_cell[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        if bbox_ratio > 0.055 and marker_density < 0.32 and dark_cell_density < 0.62:
            continue
        if marker_density > 0.65 and strict_density > 0.65:
            continue
        clipped = support[y : y + h, x : x + w] & comp
        clipped = smc.close_bool(clipped, 2) & comp
        clipped_area = int(clipped.sum())
        if clipped_area < max(256, int(area * 0.60)):
            continue
        if clipped_area > int(area * 0.985):
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[clipped] = True
    return smc.remove_small_components(out, 256)


def isolated_candidate_noise_prune(mask, evidence, min_area, distance_scale):
    marker = anchor.tgt.marker_core(evidence)
    strict = evidence["dark"] & evidence["grad10"] & evidence["abs6"]
    dark_cell = evidence["dark"] | evidence["cell"]
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    components = []
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        components.append((label, x, y, w, h, area))

    frame_area = mask.size
    for label, x, y, w, h, area in components:
        if area < min_area:
            continue
        bbox_area = max(1, w * h)
        bbox_ratio = bbox_area / frame_area
        if bbox_ratio > 0.035:
            continue
        aspect = max(w / max(1, h), h / max(1, w))
        fill = area / bbox_area
        if aspect > 4.0 or fill < 0.20:
            continue

        gap_limit = max(16.0, max(w, h) * distance_scale)
        nearest = 1e9
        for other_label, ox, oy, ow, oh, _other_area in components:
            if other_label == label:
                continue
            dx = max(ox - (x + w), x - (ox + ow), 0)
            dy = max(oy - (y + h), y - (oy + oh), 0)
            nearest = min(nearest, float((dx * dx + dy * dy) ** 0.5))
            if nearest <= gap_limit:
                break
        if nearest <= gap_limit:
            continue

        comp = labels[y : y + h, x : x + w] == label
        marker_density = int((marker[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        strict_density = int((strict[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        dark_cell_density = int((dark_cell[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        dense_square = aspect <= 1.80 and fill >= 0.55 and (
            marker_density >= 0.64 or strict_density >= 0.55 or dark_cell_density >= 0.78
        )
        if dense_square:
            continue

        crop = out[y : y + h, x : x + w]
        crop[comp] = False
    return smc.remove_small_components(out, 256)


def medium_marker_bbox_trim(mask, evidence):
    support = anchor.tgt.marker_core(evidence)
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        fill = area / max(1, w * h)
        aspect = max(w / max(1, h), h / max(1, w))
        if area < 4096 or area > 22000:
            continue
        if bbox_ratio > 0.04 or fill < 0.78 or aspect > 1.90:
            continue
        comp = labels[y : y + h, x : x + w] == label
        support_comp = support[y : y + h, x : x + w] & comp
        if int(support_comp.sum()) < max(64, int(area * 0.08)):
            continue
        ys, xs = np.where(support_comp)
        sx0 = int(xs.min())
        sx1 = int(xs.max()) + 1
        sy0 = int(ys.min())
        sy1 = int(ys.max()) + 1
        pad_x = int(round((sx1 - sx0) * 0.08))
        pad_y = int(round((sy1 - sy0) * 0.08))
        replacement = np.zeros(comp.shape, bool)
        replacement[
            max(0, sy0 - pad_y) : min(h, sy1 + pad_y),
            max(0, sx0 - pad_x) : min(w, sx1 + pad_x),
        ] = True
        replacement = (replacement & comp) | support_comp
        kept = int(replacement.sum())
        if kept < max(256, int(area * 0.80)) or kept > int(area * 0.995):
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[replacement] = True
    return smc.remove_small_components(out, 256)


def medium_marker_bbox_trim_param(mask, evidence, pad_fraction, min_keep_fraction):
    support = anchor.tgt.marker_core(evidence)
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        fill = area / max(1, w * h)
        aspect = max(w / max(1, h), h / max(1, w))
        if area < 4096 or area > 26000:
            continue
        if bbox_ratio > 0.035 or fill < 0.55 or aspect > 2.20:
            continue

        comp = labels[y : y + h, x : x + w] == label
        support_comp = support[y : y + h, x : x + w] & comp
        support_area = int(support_comp.sum())
        if support_area < max(48, int(area * 0.035)):
            continue
        ys, xs = np.where(support_comp)
        sx0 = int(xs.min())
        sx1 = int(xs.max()) + 1
        sy0 = int(ys.min())
        sy1 = int(ys.max()) + 1
        support_w = sx1 - sx0
        support_h = sy1 - sy0
        if support_w < 8 or support_h < 8:
            continue

        pad_x = max(2, int(round(support_w * pad_fraction)))
        pad_y = max(2, int(round(support_h * pad_fraction)))
        replacement = np.zeros(comp.shape, bool)
        replacement[
            max(0, sy0 - pad_y) : min(h, sy1 + pad_y),
            max(0, sx0 - pad_x) : min(w, sx1 + pad_x),
        ] = True
        replacement = (replacement & comp) | support_comp
        kept = int(replacement.sum())
        if kept < max(256, int(area * min_keep_fraction)) or kept > int(area * 0.990):
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[replacement] = True
    return smc.remove_small_components(out, 256)


def medium_evidence_bbox_trim(
    mask,
    evidence,
    support_key,
    pad_fraction,
    min_keep_fraction,
    min_support_density,
    min_area=4096,
    max_area=30000,
    max_bbox_ratio=0.040,
    min_fill=0.55,
    max_aspect=2.40,
):
    support = evidence[support_key]
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        fill = area / max(1, w * h)
        aspect = max(w / max(1, h), h / max(1, w))
        if area < min_area or area > max_area:
            continue
        if bbox_ratio > max_bbox_ratio or fill < min_fill or aspect > max_aspect:
            continue

        comp = labels[y : y + h, x : x + w] == label
        support_comp = support[y : y + h, x : x + w] & comp
        support_area = int(support_comp.sum())
        if support_area < max(64, int(area * min_support_density)):
            continue
        ys, xs = np.where(support_comp)
        sx0 = int(xs.min())
        sx1 = int(xs.max()) + 1
        sy0 = int(ys.min())
        sy1 = int(ys.max()) + 1
        support_w = sx1 - sx0
        support_h = sy1 - sy0
        if support_w < 8 or support_h < 8:
            continue

        pad_x = max(2, int(round(support_w * pad_fraction)))
        pad_y = max(2, int(round(support_h * pad_fraction)))
        replacement = np.zeros(comp.shape, bool)
        replacement[
            max(0, sy0 - pad_y) : min(h, sy1 + pad_y),
            max(0, sx0 - pad_x) : min(w, sx1 + pad_x),
        ] = True
        replacement &= comp
        kept = int(replacement.sum())
        if kept < max(256, int(area * min_keep_fraction)) or kept > int(area * 0.990):
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[replacement] = True
    return smc.remove_small_components(out, 256)


def evidence_island_box_rebuild(
    mask,
    evidence,
    support_key,
    min_area,
    max_area,
    max_bbox_ratio,
    min_support_density,
    pad_fraction,
    min_keep_fraction,
    max_keep_fraction,
    min_seed_area=64,
    close_radius=0,
    gray=None,
    max_component_gray_mean=None,
):
    support = evidence[support_key]
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        fill = area / max(1, w * h)
        aspect = max(w / max(1, h), h / max(1, w))
        if area < min_area or area > max_area:
            continue
        if bbox_ratio > max_bbox_ratio or fill < 0.35 or aspect > 6.0:
            continue

        comp = labels[y : y + h, x : x + w] == label
        if gray is not None and max_component_gray_mean is not None:
            if float(gray[y : y + h, x : x + w][comp].mean()) > max_component_gray_mean:
                continue
        support_comp = support[y : y + h, x : x + w] & comp
        support_area = int(support_comp.sum())
        if support_area < max(32, int(area * min_support_density)):
            continue
        if close_radius > 0:
            support_comp = smc.close_bool(support_comp, close_radius) & comp
        seed_count, seed_labels, seed_stats = smc.cc(support_comp)
        replacement = np.zeros(comp.shape, bool)
        emitted = 0
        for seed_label in range(1, seed_count):
            sx = int(seed_stats[seed_label, cv2.CC_STAT_LEFT])
            sy = int(seed_stats[seed_label, cv2.CC_STAT_TOP])
            sw = int(seed_stats[seed_label, cv2.CC_STAT_WIDTH])
            sh = int(seed_stats[seed_label, cv2.CC_STAT_HEIGHT])
            seed_area = int(seed_stats[seed_label, cv2.CC_STAT_AREA])
            if seed_area < min_seed_area or sw < 4 or sh < 4:
                continue
            seed_aspect = max(sw / max(1, sh), sh / max(1, sw))
            if seed_aspect > 12.0 or (sw * sh) / frame_area > 0.080:
                continue
            pad = max(2, int(round(max(sw, sh) * pad_fraction)))
            replacement[
                max(0, sy - pad) : min(h, sy + sh + pad),
                max(0, sx - pad) : min(w, sx + sw + pad),
            ] = True
            emitted += 1
        if emitted == 0:
            continue

        replacement &= comp
        kept = int(replacement.sum())
        if kept < max(256, int(area * min_keep_fraction)) or kept > int(area * max_keep_fraction):
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[replacement] = True
    return smc.remove_small_components(out, 256)


def protected_seed_box_split(
    mask,
    evidence,
    min_area,
    max_area,
    min_bbox_ratio,
    close_radius,
    pad_fraction,
    min_keep_fraction,
    max_keep_fraction,
    max_removed_support_density,
    min_seed_area=48,
):
    marker = support_mask(evidence, "marker")
    strict = support_mask(evidence, "strict")
    support = marker | strict
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        if area < min_area or area > max_area or bbox_ratio < min_bbox_ratio:
            continue

        comp = labels[y : y + h, x : x + w] == label
        support_comp = support[y : y + h, x : x + w] & comp
        support_area = int(support_comp.sum())
        if support_area < max(64, int(area * 0.08)):
            continue
        seed = support_comp
        if close_radius > 0:
            seed = smc.close_bool(seed, close_radius) & comp
        seed_count, seed_labels, seed_stats = smc.cc(seed)
        if seed_count <= 2:
            continue

        replacement = np.zeros(comp.shape, bool)
        emitted = 0
        for seed_label in range(1, seed_count):
            sx = int(seed_stats[seed_label, cv2.CC_STAT_LEFT])
            sy = int(seed_stats[seed_label, cv2.CC_STAT_TOP])
            sw = int(seed_stats[seed_label, cv2.CC_STAT_WIDTH])
            sh = int(seed_stats[seed_label, cv2.CC_STAT_HEIGHT])
            seed_area = int(seed_stats[seed_label, cv2.CC_STAT_AREA])
            if seed_area < min_seed_area or sw < 4 or sh < 4:
                continue
            seed_aspect = max(sw / max(1, sh), sh / max(1, sw))
            if seed_aspect > 16.0 or (sw * sh) / frame_area > 0.080:
                continue
            pad = max(2, int(round(max(sw, sh) * pad_fraction)))
            replacement[
                max(0, sy - pad) : min(h, sy + sh + pad),
                max(0, sx - pad) : min(w, sx + sw + pad),
            ] = True
            emitted += 1
        if emitted < 2:
            continue

        replacement = (replacement & comp) | support_comp
        kept = int(replacement.sum())
        if kept < max(256, int(area * min_keep_fraction)) or kept > int(area * max_keep_fraction):
            continue
        removed = comp & ~replacement
        removed_count = int(removed.sum())
        if removed_count == 0:
            continue
        removed_support_density = float((removed & support[y : y + h, x : x + w]).sum()) / removed_count
        if removed_support_density > max_removed_support_density:
            continue

        old_count, _, _ = smc.cc(comp)
        new_count, _, _ = smc.cc(replacement)
        if new_count < old_count:
            continue

        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[replacement] = True
    return smc.remove_small_components(out, 256)


def protected_seed_gutter_prune(
    mask,
    evidence,
    min_area,
    max_area,
    min_bbox_ratio,
    close_radius,
    protect_radius,
    min_seed_area,
    max_gap,
    min_overlap,
    max_removed_support_density,
    max_removed_fraction,
):
    support = support_mask(evidence, "marker") | support_mask(evidence, "strict")
    protected_all = smc.dilate_bool(support, protect_radius)
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        if area < min_area or area > max_area or bbox_ratio < min_bbox_ratio:
            continue

        comp = labels[y : y + h, x : x + w] == label
        support_crop = support[y : y + h, x : x + w]
        protected = protected_all[y : y + h, x : x + w] & comp
        seed = support_crop & comp
        if close_radius > 0:
            seed = smc.close_bool(seed, close_radius) & comp
        seed_count, _seed_labels, seed_stats = smc.cc(seed)
        boxes = []
        for seed_label in range(1, seed_count):
            sx = int(seed_stats[seed_label, cv2.CC_STAT_LEFT])
            sy = int(seed_stats[seed_label, cv2.CC_STAT_TOP])
            sw = int(seed_stats[seed_label, cv2.CC_STAT_WIDTH])
            sh = int(seed_stats[seed_label, cv2.CC_STAT_HEIGHT])
            seed_area = int(seed_stats[seed_label, cv2.CC_STAT_AREA])
            if seed_area < min_seed_area or sw < 4 or sh < 4:
                continue
            if max(sw / max(1, sh), sh / max(1, sw)) > 16.0:
                continue
            boxes.append((sx, sy, sx + sw, sy + sh))
        if len(boxes) < 2:
            continue

        remove = np.zeros(comp.shape, bool)
        for i, a in enumerate(boxes):
            ax0, ay0, ax1, ay1 = a
            for b in boxes[i + 1 :]:
                bx0, by0, bx1, by1 = b
                # Vertical gutter between side-by-side seeds.
                if ax1 <= bx0:
                    gap0, gap1 = ax1, bx0
                elif bx1 <= ax0:
                    gap0, gap1 = bx1, ax0
                else:
                    gap0 = gap1 = 0
                if 0 < gap1 - gap0 <= max_gap:
                    oy0 = max(ay0, by0)
                    oy1 = min(ay1, by1)
                    if oy1 - oy0 >= min_overlap:
                        remove[oy0:oy1, gap0:gap1] = True

                # Horizontal gutter between stacked seeds.
                if ay1 <= by0:
                    gap0, gap1 = ay1, by0
                elif by1 <= ay0:
                    gap0, gap1 = by1, ay0
                else:
                    gap0 = gap1 = 0
                if 0 < gap1 - gap0 <= max_gap:
                    ox0 = max(ax0, bx0)
                    ox1 = min(ax1, bx1)
                    if ox1 - ox0 >= min_overlap:
                        remove[gap0:gap1, ox0:ox1] = True

        remove &= comp & ~protected
        removed = int(remove.sum())
        if removed == 0 or removed > int(area * max_removed_fraction):
            continue
        removed_support_density = float((remove & support_crop).sum()) / removed
        if removed_support_density > max_removed_support_density:
            continue
        replacement = comp & ~remove
        if int(replacement.sum()) < max(256, int(area * (1.0 - max_removed_fraction))):
            continue
        old_count, _, _ = smc.cc(comp)
        new_count, _, _ = smc.cc(replacement)
        if new_count < old_count:
            continue
        crop = out[y : y + h, x : x + w]
        crop[remove] = False
    return smc.remove_small_components(out, 256)


def protected_support_hull_prune(
    mask,
    evidence,
    min_area,
    max_area,
    min_bbox_ratio,
    hull_pad,
    min_keep_fraction,
    max_removed_support_density,
    min_trim_fraction,
):
    support = support_mask(evidence, "marker") | support_mask(evidence, "strict")
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    kernel = np.ones((hull_pad * 2 + 1, hull_pad * 2 + 1), np.uint8)
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        if area < min_area or area > max_area or bbox_ratio < min_bbox_ratio:
            continue

        comp = labels[y : y + h, x : x + w] == label
        support_comp = support[y : y + h, x : x + w] & comp
        sy, sx = np.where(support_comp)
        if len(sx) < 16:
            continue
        points = np.column_stack([sx, sy]).astype(np.int32)
        hull = cv2.convexHull(points)
        hull_mask = np.zeros(comp.shape, np.uint8)
        cv2.fillConvexPoly(hull_mask, hull, 1)
        if hull_pad > 0:
            hull_mask = cv2.dilate(hull_mask, kernel, iterations=1)
        allowed = hull_mask.astype(bool)
        replacement = (comp & allowed) | support_comp
        kept = int(replacement.sum())
        if kept < max(256, int(area * min_keep_fraction)):
            continue
        removed = comp & ~replacement
        removed_count = int(removed.sum())
        if removed_count < max(32, int(area * min_trim_fraction)):
            continue
        removed_support_density = float((removed & support[y : y + h, x : x + w]).sum()) / removed_count
        if removed_support_density > max_removed_support_density:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[replacement] = True
    return smc.remove_small_components(out, 256)


def adaptive_single_island_size_split(
    mask,
    evidence,
    min_ref_components,
    min_split_area,
    min_area_scale,
    band,
    min_keep_fraction,
    max_cuts_per_axis,
    max_marker_islands,
    max_bbox_ratio,
):
    marker = support_mask(evidence, "marker")
    count, labels, stats = smc.cc(mask)
    components = []
    height, width = mask.shape
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        fill = area / max(1, w * h)
        aspect = max(w / max(1, h), h / max(1, w))
        touches_frame = x == 0 or y == 0 or x + w == width or y + h == height
        if area >= 800 and fill >= 0.55 and aspect <= 2.20 and not touches_frame:
            components.append((label, x, y, w, h, area))
    if len(components) < min_ref_components:
        return mask.copy()

    areas = np.array([area for *_rest, area in components], np.float32)
    median_area = float(np.median(areas))
    refs = [component for component in components if component[5] <= median_area * 1.60]
    if len(refs) < min_ref_components:
        refs = components
    ref_w = float(np.median([component[3] for component in refs]))
    ref_h = float(np.median([component[4] for component in refs]))
    ref_area = float(np.median([component[5] for component in refs]))

    out = mask.copy()
    frame_area = mask.size
    for label, x, y, w, h, area in components:
        if area < min_split_area:
            continue
        if area < ref_area * min_area_scale and w < ref_w * 1.45 and h < ref_h * 1.45:
            continue
        if (w * h) / frame_area > max_bbox_ratio:
            continue

        comp = labels[y : y + h, x : x + w] == label
        marker_comp = marker[y : y + h, x : x + w] & comp
        marker_count, _marker_labels, marker_stats = smc.cc(marker_comp)
        marker_islands = sum(
            1 for marker_label in range(1, marker_count)
            if int(marker_stats[marker_label, cv2.CC_STAT_AREA]) >= 64
        )
        if marker_islands > max_marker_islands:
            continue

        edited = comp.copy()
        cuts = 0
        for axis, extent, ref_extent in ((0, w, ref_w), (1, h, ref_h)):
            if extent / max(1.0, ref_extent) < 1.55:
                continue
            projection = comp.sum(axis=0 if axis == 0 else 1)
            occupied = np.where(projection > 0)[0]
            if occupied.size < ref_extent:
                continue
            start = int(occupied.min())
            end = int(occupied.max()) + 1
            span = end - start
            chunks = max(2, min(max_cuts_per_axis + 1, int(round(span / max(1.0, ref_extent)))))
            centers = [int(round(start + span * index / chunks)) for index in range(1, chunks)]
            for center in centers:
                lo = max(0, center - band)
                hi = min(extent, center + band + 1)
                if axis == 0:
                    left = int(edited[:, :lo].sum())
                    right = int(edited[:, hi:].sum())
                    cut_area = int(edited[:, lo:hi].sum())
                else:
                    left = int(edited[:lo, :].sum())
                    right = int(edited[hi:, :].sum())
                    cut_area = int(edited[lo:hi, :].sum())
                if left < max(128, int(area * 0.08)) or right < max(128, int(area * 0.08)):
                    continue
                if cut_area > int(area * 0.18):
                    continue
                if axis == 0:
                    edited[:, lo:hi] = False
                else:
                    edited[lo:hi, :] = False
                cuts += 1

        if cuts == 0:
            continue
        kept = int(edited.sum())
        if kept < max(256, int(area * min_keep_fraction)):
            continue
        if smc.cc(edited)[0] <= smc.cc(comp)[0]:
            continue

        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[edited] = True
    return smc.remove_small_components(out, 256)


def scale_adaptive_small_island_prune(
    mask,
    evidence,
    min_ref_components,
    ref_min_area,
    max_area_ratio,
    max_dim_ratio,
    min_remove_area,
    max_removed_support_density,
    keep_frame_touch=True,
):
    support = support_mask(evidence, "marker") | support_mask(evidence, "strict")
    count, labels, stats = smc.cc(mask)
    if count <= 1:
        return mask.copy()
    refs = []
    comps = []
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_area = max(1, w * h)
        fill = area / bbox_area
        dim = max(w, h)
        comps.append((label, x, y, w, h, area, fill, dim))
        if area >= ref_min_area and fill >= 0.55:
            refs.append((area, dim))
    if len(refs) < min_ref_components:
        return mask.copy()
    ref_area = float(np.median([area for area, _dim in refs]))
    ref_dim = float(np.median([dim for _area, dim in refs]))
    out = mask.copy()
    for label, x, y, w, h, area, fill, dim in comps:
        if area < min_remove_area:
            continue
        if area >= ref_area * max_area_ratio or dim >= ref_dim * max_dim_ratio:
            continue
        if keep_frame_touch and (x == 0 or y == 0 or x + w == mask.shape[1] or y + h == mask.shape[0]):
            continue
        comp = labels[y : y + h, x : x + w] == label
        support_density = float((comp & support[y : y + h, x : x + w]).sum()) / max(1, area)
        if support_density > max_removed_support_density:
            continue
        out[y : y + h, x : x + w][comp] = False
    return smc.remove_small_components(out, 256)


def local_dark_seed_box_rebuild(mask, gray):
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        fill = area / max(1, w * h)
        aspect = max(w / max(1, h), h / max(1, w))
        if area < 6000 or bbox_ratio < 0.006 or bbox_ratio > 0.18:
            continue
        if fill < 0.55 or aspect > 6.50:
            continue

        comp = labels[y : y + h, x : x + w] == label
        gray_crop = gray[y : y + h, x : x + w]
        component_values = gray_crop[comp]
        if float(component_values.mean()) < 60.0:
            continue

        threshold = float(np.percentile(component_values, 60))
        seed = comp & (gray_crop <= threshold)
        seed = smc.close_bool(seed, 4) & comp
        seed_count, seed_labels, seed_stats = smc.cc(seed)
        replacement = np.zeros(comp.shape, bool)
        emitted = 0
        for seed_label in range(1, seed_count):
            sx = int(seed_stats[seed_label, cv2.CC_STAT_LEFT])
            sy = int(seed_stats[seed_label, cv2.CC_STAT_TOP])
            sw = int(seed_stats[seed_label, cv2.CC_STAT_WIDTH])
            sh = int(seed_stats[seed_label, cv2.CC_STAT_HEIGHT])
            seed_area = int(seed_stats[seed_label, cv2.CC_STAT_AREA])
            if seed_area < 64 or sw < 5 or sh < 5:
                continue
            seed_aspect = max(sw / max(1, sh), sh / max(1, sw))
            if seed_aspect > 8.0 or (sw * sh) / frame_area > 0.08:
                continue
            pad = max(2, int(round(max(sw, sh) * 0.35)))
            replacement[
                max(0, sy - pad) : min(h, sy + sh + pad),
                max(0, sx - pad) : min(w, sx + sw + pad),
            ] = True
            emitted += 1
        if emitted == 0:
            continue

        replacement &= comp
        kept = int(replacement.sum())
        if kept < max(256, int(area * 0.55)) or kept > int(area * 0.96):
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[replacement] = True
    return smc.remove_small_components(out, 256)


def low_percentile_component_box_trim(
    mask,
    gray,
    percentile,
    close_radius,
    pad_fraction,
    min_keep_fraction,
    max_keep_fraction,
    max_component_mean=None,
):
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        fill = area / max(1, w * h)
        aspect = max(w / max(1, h), h / max(1, w))
        if area < 6000 or area > 18000:
            continue
        if bbox_ratio < 0.004 or bbox_ratio > 0.030:
            continue
        if fill < 0.50 or aspect > 2.40:
            continue

        comp = labels[y : y + h, x : x + w] == label
        gray_crop = gray[y : y + h, x : x + w]
        component_values = gray_crop[comp]
        if component_values.size < 256:
            continue
        if max_component_mean is not None and float(component_values.mean()) > max_component_mean:
            continue

        threshold = float(np.percentile(component_values, percentile))
        seed = comp & (gray_crop <= threshold)
        if close_radius > 0:
            seed = smc.close_bool(seed, close_radius) & comp

        seed_count, seed_labels, seed_stats = smc.cc(seed)
        support = np.zeros(comp.shape, bool)
        for seed_label in range(1, seed_count):
            sx = int(seed_stats[seed_label, cv2.CC_STAT_LEFT])
            sy = int(seed_stats[seed_label, cv2.CC_STAT_TOP])
            sw = int(seed_stats[seed_label, cv2.CC_STAT_WIDTH])
            sh = int(seed_stats[seed_label, cv2.CC_STAT_HEIGHT])
            seed_area = int(seed_stats[seed_label, cv2.CC_STAT_AREA])
            if seed_area < 24 or sw < 3 or sh < 3:
                continue
            seed_aspect = max(sw / max(1, sh), sh / max(1, sw))
            if seed_aspect > 12.0:
                continue
            support[seed_labels == seed_label] = True
        if not support.any():
            continue

        ys, xs = np.where(support)
        sx0 = int(xs.min())
        sx1 = int(xs.max()) + 1
        sy0 = int(ys.min())
        sy1 = int(ys.max()) + 1
        support_dim = max(sx1 - sx0, sy1 - sy0)
        pad = max(2, int(round(support_dim * pad_fraction)))
        replacement = np.zeros(comp.shape, bool)
        replacement[
            max(0, sy0 - pad) : min(h, sy1 + pad),
            max(0, sx0 - pad) : min(w, sx1 + pad),
        ] = True
        replacement &= comp
        kept = int(replacement.sum())
        if kept < max(256, int(area * min_keep_fraction)) or kept > int(area * max_keep_fraction):
            continue

        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[replacement] = True
    return smc.remove_small_components(out, 256)


def medium_component_hole_fill(
    mask,
    min_area,
    max_area,
    max_bbox_ratio,
    min_fill,
    max_aspect,
    max_hole_area,
    max_added_fraction,
):
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        fill = area / max(1, w * h)
        aspect = max(w / max(1, h), h / max(1, w))
        if area < min_area or area > max_area:
            continue
        if bbox_ratio > max_bbox_ratio or fill < min_fill or aspect > max_aspect:
            continue

        comp = labels[y : y + h, x : x + w] == label
        inv = ~comp
        hole_count, hole_labels, hole_stats = smc.cc(inv)
        fill_mask = np.zeros(comp.shape, bool)
        added = 0
        for hole_label in range(1, hole_count):
            hx = int(hole_stats[hole_label, cv2.CC_STAT_LEFT])
            hy = int(hole_stats[hole_label, cv2.CC_STAT_TOP])
            hw = int(hole_stats[hole_label, cv2.CC_STAT_WIDTH])
            hh = int(hole_stats[hole_label, cv2.CC_STAT_HEIGHT])
            hole_area = int(hole_stats[hole_label, cv2.CC_STAT_AREA])
            if hole_area <= 0 or hole_area > max_hole_area:
                continue
            if hx == 0 or hy == 0 or hx + hw == w or hy + hh == h:
                continue
            if added + hole_area > int(area * max_added_fraction):
                continue
            fill_mask |= hole_labels == hole_label
            added += hole_area
        if added == 0:
            continue
        out[y : y + h, x : x + w][fill_mask] = True
    return smc.remove_small_components(out, 256)


def supportless_component_prune(
    mask,
    evidence,
    min_area,
    max_bbox_ratio,
    max_support_density,
    ring_radius,
    max_ring_support_density,
):
    support = support_mask(evidence, "marker") | support_mask(evidence, "strict")
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        if area < min_area or bbox_ratio > max_bbox_ratio:
            continue

        comp = labels[y : y + h, x : x + w] == label
        support_density = float((support[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        if support_density > max_support_density:
            continue

        py0 = max(0, y - ring_radius)
        py1 = min(mask.shape[0], y + h + ring_radius)
        px0 = max(0, x - ring_radius)
        px1 = min(mask.shape[1], x + w + ring_radius)
        local_comp = labels[py0:py1, px0:px1] == label
        grown = smc.dilate_bool(local_comp, ring_radius)
        ring = grown & ~local_comp
        ring_area = int(ring.sum())
        ring_support_density = (
            float((support[py0:py1, px0:px1] & ring).sum()) / ring_area if ring_area else 0.0
        )
        if ring_support_density > max_ring_support_density:
            continue

        out[y : y + h, x : x + w][comp] = False
    return smc.remove_small_components(out, 256)


def dim_cell_collar_trim(
    mask,
    gray,
    evidence,
    strip_width,
    protect_radius,
    max_side_support_density,
    min_gray_delta,
    min_area,
    max_area,
    min_fill,
    max_aspect,
    max_component_mean,
):
    count, labels, stats = smc.cc(mask)
    component_count = count - 1
    if component_count < 24 or component_count > 36:
        return mask.copy()

    marker = support_mask(evidence, "marker")
    strict = support_mask(evidence, "strict")
    soft = support_mask(evidence, "soft")
    support = marker | strict
    protected = smc.dilate_bool(support, protect_radius) if protect_radius > 0 else support

    frame_area = mask.size
    components = []
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        fill = area / max(1, w * h)
        aspect = max(w / max(1, h), h / max(1, w))
        comp = labels[y : y + h, x : x + w] == label
        gray_crop = gray[y : y + h, x : x + w]
        mean = float(gray_crop[comp].mean()) if area else 255.0
        marker_density = float((marker[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        strict_density = float((strict[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        soft_density = float((soft[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        row_runs_per_kpx = smc.row_run_count(comp) * 1000.0 / max(1, area)
        components.append(
            {
                "label": label,
                "x": x,
                "y": y,
                "w": w,
                "h": h,
                "area": area,
                "bbox_ratio": bbox_ratio,
                "fill": fill,
                "aspect": aspect,
                "mean": mean,
                "marker_density": marker_density,
                "strict_density": strict_density,
                "soft_density": soft_density,
                "row_runs_per_kpx": row_runs_per_kpx,
            }
        )

    if not components:
        return mask.copy()
    areas = np.array([item["area"] for item in components], np.float32)
    fills = np.array([item["fill"] for item in components], np.float32)
    aspects = np.array([item["aspect"] for item in components], np.float32)
    means = np.array([item["mean"] for item in components], np.float32)
    marker_densities = np.array([item["marker_density"] for item in components], np.float32)
    strict_densities = np.array([item["strict_density"] for item in components], np.float32)
    soft_densities = np.array([item["soft_density"] for item in components], np.float32)
    bbox_ratios = np.array([item["bbox_ratio"] for item in components], np.float32)
    if float(bbox_ratios.max()) > 0.0125:
        return mask.copy()
    if not (7500 <= float(np.median(areas)) <= 13000):
        return mask.copy()
    if float(np.median(fills)) < 0.96:
        return mask.copy()
    if float(np.percentile(aspects, 95)) > 1.25:
        return mask.copy()
    if float(np.percentile(means, 95)) > 50.0:
        return mask.copy()
    if float(np.median(marker_densities)) < 0.35:
        return mask.copy()
    if float(np.median(strict_densities)) < 0.20:
        return mask.copy()
    if float(np.median(soft_densities)) < 0.60:
        return mask.copy()

    out = mask.copy()
    total_removed = 0
    for item in components:
        x = item["x"]
        y = item["y"]
        w = item["w"]
        h = item["h"]
        area = item["area"]
        if area < min_area or area > max_area:
            continue
        if item["fill"] < min_fill or item["aspect"] > max_aspect or item["mean"] > max_component_mean:
            continue
        if item["row_runs_per_kpx"] < 7.0 or item["row_runs_per_kpx"] > 14.0:
            continue
        if x == 0 or y == 0 or x + w == mask.shape[1] or y + h == mask.shape[0]:
            continue

        comp = labels[y : y + h, x : x + w] == item["label"]
        crop_support = support[y : y + h, x : x + w]
        crop_protected = protected[y : y + h, x : x + w]
        gray_crop = gray[y : y + h, x : x + w]
        removable = np.zeros(comp.shape, bool)
        sides = [
            comp[:, :strip_width],
            comp[:, w - strip_width :],
            comp[:strip_width, :],
            comp[h - strip_width :, :],
        ]
        side_slices = [
            (slice(None), slice(0, strip_width)),
            (slice(None), slice(w - strip_width, w)),
            (slice(0, strip_width), slice(None)),
            (slice(h - strip_width, h), slice(None)),
        ]
        for side, side_slice in zip(sides, side_slices):
            side_count = int(side.sum())
            if side_count == 0:
                continue
            side_support_density = float(crop_support[side_slice][side].sum()) / side_count
            if side_support_density > max_side_support_density:
                continue
            side_gray_mean = float(gray_crop[side_slice][side].mean())
            if side_gray_mean < item["mean"] + min_gray_delta:
                continue
            candidate = np.zeros(comp.shape, bool)
            candidate[side_slice] = comp[side_slice] & ~crop_protected[side_slice]
            removed_count = int(candidate.sum())
            if removed_count < max(16, int(area * 0.003)):
                continue
            if removed_count > int(area * 0.05):
                continue
            removed_support_density = float((candidate & crop_support).sum()) / max(1, removed_count)
            if removed_support_density > 0.001:
                continue
            removable |= candidate

        removed_count = int(removable.sum())
        if removed_count == 0:
            continue
        if removed_count > int(area * 0.05):
            continue
        crop = out[y : y + h, x : x + w]
        crop[removable] = False
        total_removed += removed_count

    if total_removed == 0:
        return mask.copy()
    if total_removed > int(mask.sum() * 0.03):
        return mask.copy()
    return smc.remove_small_components(out, 256)


def dense_dim_low_evidence_perimeter_trim(
    mask,
    gray,
    evidence,
    boundary_depth,
    protect_radius,
    bright_delta,
    min_keep_fraction,
    max_total_remove_fraction,
    max_removed_marker_density,
    frame_min_median_fill,
    frame_max_aspect_p95,
    frame_max_mean_p95,
    frame_min_marker_density,
    frame_min_strict_density,
    frame_min_soft_density,
    min_area,
    max_area,
    min_fill,
    max_aspect,
    max_component_mean,
):
    count, labels, stats = smc.cc(mask)
    component_count = count - 1
    if component_count < 24 or component_count > 36:
        return mask.copy()

    marker = support_mask(evidence, "marker")
    strict = support_mask(evidence, "strict")
    soft = support_mask(evidence, "soft")
    support = marker | strict
    protected = smc.dilate_bool(support, protect_radius) if protect_radius > 0 else support

    frame_area = mask.size
    components = []
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        fill = area / max(1, w * h)
        aspect = max(w / max(1, h), h / max(1, w))
        comp = labels[y : y + h, x : x + w] == label
        gray_crop = gray[y : y + h, x : x + w]
        mean = float(gray_crop[comp].mean()) if area else 255.0
        marker_density = float((marker[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        strict_density = float((strict[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        soft_density = float((soft[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        components.append(
            {
                "label": label,
                "x": x,
                "y": y,
                "w": w,
                "h": h,
                "area": area,
                "bbox_ratio": bbox_ratio,
                "fill": fill,
                "aspect": aspect,
                "mean": mean,
                "marker_density": marker_density,
                "strict_density": strict_density,
                "soft_density": soft_density,
            }
        )

    if not components:
        return mask.copy()
    areas = np.array([item["area"] for item in components], np.float32)
    fills = np.array([item["fill"] for item in components], np.float32)
    aspects = np.array([item["aspect"] for item in components], np.float32)
    means = np.array([item["mean"] for item in components], np.float32)
    marker_densities = np.array([item["marker_density"] for item in components], np.float32)
    strict_densities = np.array([item["strict_density"] for item in components], np.float32)
    soft_densities = np.array([item["soft_density"] for item in components], np.float32)
    bbox_ratios = np.array([item["bbox_ratio"] for item in components], np.float32)
    if float(bbox_ratios.max()) > 0.014:
        return mask.copy()
    if not (6500 <= float(np.median(areas)) <= 13500):
        return mask.copy()
    if float(np.median(fills)) < frame_min_median_fill:
        return mask.copy()
    if float(np.percentile(aspects, 95)) > frame_max_aspect_p95:
        return mask.copy()
    if float(np.percentile(means, 95)) > frame_max_mean_p95:
        return mask.copy()
    if float(np.median(marker_densities)) < frame_min_marker_density:
        return mask.copy()
    if float(np.median(strict_densities)) < frame_min_strict_density:
        return mask.copy()
    if float(np.median(soft_densities)) < frame_min_soft_density:
        return mask.copy()

    out = mask.copy()
    total_removed = 0
    kernel = np.ones((3, 3), np.uint8)
    for item in components:
        x = item["x"]
        y = item["y"]
        w = item["w"]
        h = item["h"]
        area = item["area"]
        if area < min_area or area > max_area:
            continue
        if item["fill"] < min_fill or item["aspect"] > max_aspect or item["mean"] > max_component_mean:
            continue
        if x == 0 or y == 0 or x + w == mask.shape[1] or y + h == mask.shape[0]:
            continue

        comp = labels[y : y + h, x : x + w] == item["label"]
        eroded = cv2.erode(comp.astype(np.uint8), kernel, iterations=boundary_depth) > 0
        boundary = comp & ~eroded
        if not boundary.any():
            continue
        gray_crop = gray[y : y + h, x : x + w]
        soft_crop = soft[y : y + h, x : x + w]
        support_crop = support[y : y + h, x : x + w]
        protected_crop = protected[y : y + h, x : x + w]
        bright_boundary = gray_crop >= item["mean"] + bright_delta
        removable = boundary & ~protected_crop & (bright_boundary | ~soft_crop)
        removed_count = int(removable.sum())
        if removed_count < max(24, int(area * 0.004)):
            continue
        if removed_count > int(area * (1.0 - min_keep_fraction)):
            continue
        removed_marker_density = float((removable & marker[y : y + h, x : x + w]).sum()) / max(
            1, removed_count
        )
        if removed_marker_density > max_removed_marker_density:
            continue
        edited = comp & ~removable
        new_count, _, _ = smc.cc(edited)
        if new_count != 2:
            continue
        crop = out[y : y + h, x : x + w]
        crop[removable] = False
        total_removed += removed_count

    if total_removed == 0:
        return mask.copy()
    if total_removed > int(mask.sum() * max_total_remove_fraction):
        return mask.copy()
    return smc.remove_small_components(out, 256)


def bright_low_dark_outside_support_hull_trim(
    mask,
    gray,
    evidence,
    min_components,
    max_components,
    min_area,
    max_area,
    min_bbox_ratio,
    max_bbox_ratio,
    min_fill,
    max_fill,
    max_aspect,
    hull_pad,
    bright_delta,
    min_removed_fraction,
    max_removed_fraction,
    min_keep_fraction,
    max_removed_protected_density,
    max_removed_dark_density,
    max_removed_marker_density,
):
    count, labels, stats = smc.cc(mask)
    component_count = count - 1
    if component_count < min_components or component_count > max_components:
        return mask.copy()

    marker = support_mask(evidence, "marker")
    strict = support_mask(evidence, "strict")
    protected = marker | strict
    dark = evidence["dark"]
    out = mask.copy()
    frame_area = mask.size
    height, width = mask.shape
    kernel = np.ones((hull_pad * 2 + 1, hull_pad * 2 + 1), np.uint8)
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        fill = area / max(1, w * h)
        aspect = max(w / max(1, h), h / max(1, w))
        if area < min_area or area > max_area:
            continue
        if bbox_ratio < min_bbox_ratio or bbox_ratio > max_bbox_ratio:
            continue
        if fill < min_fill or fill > max_fill or aspect > max_aspect:
            continue
        if x == 0 or y == 0 or x + w == width or y + h == height:
            continue

        comp = labels[y : y + h, x : x + w] == label
        protected_crop = protected[y : y + h, x : x + w] & comp
        protected_count = int(protected_crop.sum())
        if protected_count < max(256, int(area * 0.25)):
            continue
        sy, sx = np.nonzero(protected_crop)
        if sx.size < 16:
            continue
        points = np.column_stack([sx, sy]).astype(np.int32)
        hull = cv2.convexHull(points)
        hull_mask = np.zeros(comp.shape, np.uint8)
        cv2.fillConvexPoly(hull_mask, hull, 1)
        if hull_pad > 0:
            hull_mask = cv2.dilate(hull_mask, kernel, iterations=1)
        allowed = hull_mask.astype(bool)

        gray_crop = gray[y : y + h, x : x + w]
        dark_crop = dark[y : y + h, x : x + w]
        marker_crop = marker[y : y + h, x : x + w]
        core_mean = float(gray_crop[protected_crop].mean())
        removable = comp & ~allowed & ~dark_crop & (gray_crop >= core_mean + bright_delta)
        removed_count = int(removable.sum())
        if removed_count < max(64, int(area * min_removed_fraction)):
            continue
        if removed_count > int(area * max_removed_fraction):
            continue
        edited = comp & ~removable
        kept = int(edited.sum())
        if kept < max(256, int(area * min_keep_fraction)):
            continue
        old_count, _, _ = smc.cc(comp)
        new_count, _, _ = smc.cc(edited)
        if new_count > old_count + 1:
            continue
        removed_protected_density = float((removable & protected_crop).sum()) / removed_count
        removed_dark_density = float((removable & dark_crop).sum()) / removed_count
        removed_marker_density = float((removable & marker_crop).sum()) / removed_count
        if removed_protected_density > max_removed_protected_density:
            continue
        if removed_dark_density > max_removed_dark_density:
            continue
        if removed_marker_density > max_removed_marker_density:
            continue
        crop = out[y : y + h, x : x + w]
        crop[removable] = False
    return smc.remove_small_components(out, 256)


def isolated_bright_cluster_prune(
    mask,
    gray,
    min_frame_components,
    min_main_cluster_components,
    max_prune_cluster_components,
    link_scale,
    min_component_area,
    min_cluster_mean,
    min_component_fill,
    max_component_bbox_ratio,
):
    count, labels, stats = smc.cc(mask)
    component_count = count - 1
    if component_count < min_frame_components:
        return mask.copy()

    frame_area = mask.size
    components = []
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area <= 0:
            continue
        fill = area / max(1, w * h)
        comp = labels[y : y + h, x : x + w] == label
        mean = float(gray[y : y + h, x : x + w][comp].mean())
        components.append(
            {
                "label": label,
                "x": x,
                "y": y,
                "w": w,
                "h": h,
                "area": area,
                "fill": fill,
                "mean": mean,
                "bbox_ratio": (w * h) / frame_area,
            }
        )
    if len(components) < min_frame_components:
        return mask.copy()

    parent = list(range(len(components)))

    def find(index):
        while parent[index] != index:
            parent[index] = parent[parent[index]]
            index = parent[index]
        return index

    def union(a, b):
        ra = find(a)
        rb = find(b)
        if ra != rb:
            parent[rb] = ra

    for i, a in enumerate(components):
        for j in range(i + 1, len(components)):
            b = components[j]
            dx = max(b["x"] - (a["x"] + a["w"]), a["x"] - (b["x"] + b["w"]), 0)
            dy = max(b["y"] - (a["y"] + a["h"]), a["y"] - (b["y"] + b["h"]), 0)
            gap = float((dx * dx + dy * dy) ** 0.5)
            limit = max(24.0, max(a["w"], a["h"], b["w"], b["h"]) * link_scale)
            if gap <= limit:
                union(i, j)

    clusters = {}
    for index, component in enumerate(components):
        clusters.setdefault(find(index), []).append(component)
    main = max(clusters.values(), key=lambda group: (len(group), sum(item["area"] for item in group)))
    if len(main) < min_main_cluster_components:
        return mask.copy()

    main_x0 = min(item["x"] for item in main)
    main_y0 = min(item["y"] for item in main)
    main_x1 = max(item["x"] + item["w"] for item in main)
    main_y1 = max(item["y"] + item["h"] for item in main)

    out = mask.copy()
    removed_any = False
    for group in clusters.values():
        if group is main:
            continue
        if len(group) > max_prune_cluster_components:
            continue
        if any(item["area"] < min_component_area for item in group):
            continue
        if any(item["fill"] < min_component_fill for item in group):
            continue
        if any(item["bbox_ratio"] > max_component_bbox_ratio for item in group):
            continue
        weighted_mean = sum(item["mean"] * item["area"] for item in group) / max(
            1, sum(item["area"] for item in group)
        )
        if weighted_mean < min_cluster_mean:
            continue
        gx0 = min(item["x"] for item in group)
        gy0 = min(item["y"] for item in group)
        gx1 = max(item["x"] + item["w"] for item in group)
        gy1 = max(item["y"] + item["h"] for item in group)
        dx = max(main_x0 - gx1, gx0 - main_x1, 0)
        dy = max(main_y0 - gy1, gy0 - main_y1, 0)
        if float((dx * dx + dy * dy) ** 0.5) < 40.0:
            continue
        for item in group:
            x = item["x"]
            y = item["y"]
            w = item["w"]
            h = item["h"]
            comp = labels[y : y + h, x : x + w] == item["label"]
            out[y : y + h, x : x + w][comp] = False
            removed_any = True
    if not removed_any:
        return mask.copy()
    return smc.remove_small_components(out, 256)


def bright_lowfill_noise_prune(
    mask,
    gray,
    evidence,
    min_area,
    max_area,
    max_fill,
    max_aspect,
    min_mean,
    min_dark_density,
    max_cell_density,
):
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < min_area or area > max_area:
            continue
        fill = area / max(1, w * h)
        aspect = max(w / max(1, h), h / max(1, w))
        if fill > max_fill or aspect > max_aspect:
            continue
        comp = labels[y : y + h, x : x + w] == label
        mean = float(gray[y : y + h, x : x + w][comp].mean())
        if mean < min_mean:
            continue
        dark_density = float((evidence["dark"][y : y + h, x : x + w] & comp).sum()) / max(1, area)
        cell_density = float((evidence["cell"][y : y + h, x : x + w] & comp).sum()) / max(1, area)
        if dark_density < min_dark_density or cell_density > max_cell_density:
            continue
        out[y : y + h, x : x + w][comp] = False
    return smc.remove_small_components(out, 256)


def compact_strong_evidence_bbox_clamp(
    mask,
    gray,
    evidence,
    pad_fraction,
    min_keep_fraction,
    min_trim_fraction,
    min_area,
    max_area,
    min_fill,
    max_aspect,
    max_bbox_ratio,
    max_component_mean,
    max_removed_support_density,
):
    marker = support_mask(evidence, "marker")
    strict = support_mask(evidence, "strict")
    support = strict | (evidence["dark"] & evidence["grad8"])
    protected = marker | strict
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    height, width = mask.shape
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        fill = area / max(1, w * h)
        aspect = max(w / max(1, h), h / max(1, w))
        bbox_ratio = (w * h) / frame_area
        if area < min_area or area > max_area:
            continue
        if fill < min_fill or aspect > max_aspect or bbox_ratio > max_bbox_ratio:
            continue
        if x == 0 or y == 0 or x + w == width or y + h == height:
            continue

        comp = labels[y : y + h, x : x + w] == label
        gray_crop = gray[y : y + h, x : x + w]
        mean = float(gray_crop[comp].mean())
        if mean > max_component_mean:
            continue
        support_crop = support[y : y + h, x : x + w] & comp
        support_area = int(support_crop.sum())
        if support_area < max(256, int(area * 0.25)):
            continue
        ys, xs = np.nonzero(support_crop)
        sx0 = int(xs.min())
        sx1 = int(xs.max()) + 1
        sy0 = int(ys.min())
        sy1 = int(ys.max()) + 1
        pad_x = max(1, int(round((sx1 - sx0) * pad_fraction)))
        pad_y = max(1, int(round((sy1 - sy0) * pad_fraction)))
        replacement = np.zeros(comp.shape, bool)
        replacement[
            max(0, sy0 - pad_y) : min(h, sy1 + pad_y),
            max(0, sx0 - pad_x) : min(w, sx1 + pad_x),
        ] = True
        replacement = (replacement & comp) | support_crop
        kept = int(replacement.sum())
        if kept < max(256, int(area * min_keep_fraction)):
            continue
        if kept > int(area * (1.0 - min_trim_fraction)):
            continue
        removed = comp & ~replacement
        removed_count = int(removed.sum())
        if removed_count == 0:
            continue
        removed_support_density = float(
            (removed & protected[y : y + h, x : x + w]).sum()
        ) / removed_count
        if removed_support_density > max_removed_support_density:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[replacement] = True
    return smc.remove_small_components(out, 256)


def component_count_gated_support_hull_prune(
    mask,
    evidence,
    min_components,
    max_components,
    min_area,
    max_area,
    hull_pad,
    min_keep_fraction,
    max_removed_support_density,
    min_trim_fraction,
):
    count, _labels, _stats = smc.cc(mask)
    component_count = count - 1
    if component_count < min_components or component_count > max_components:
        return mask.copy()
    return protected_support_hull_prune(
        mask,
        evidence,
        min_area=min_area,
        max_area=max_area,
        min_bbox_ratio=0.0,
        hull_pad=hull_pad,
        min_keep_fraction=min_keep_fraction,
        max_removed_support_density=max_removed_support_density,
        min_trim_fraction=min_trim_fraction,
    )


def adaptive_dense_board_support_hull_prune(
    mask,
    gray,
    evidence,
    min_components,
    max_components,
    min_area,
    max_area,
    min_keep_fraction,
    max_removed_support_density,
    min_trim_fraction,
):
    count, labels, stats = smc.cc(mask)
    component_count = count - 1
    if component_count < min_components or component_count > max_components:
        return mask.copy()

    component_features = []
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < 256:
            continue
        comp = labels[y : y + h, x : x + w] == label
        component_features.append(
            (
                area,
                max(w / max(1, h), h / max(1, w)),
                float(gray[y : y + h, x : x + w][comp].mean()),
            )
        )
    if not component_features:
        return mask.copy()

    median_area = float(np.median([item[0] for item in component_features]))
    median_aspect = float(np.median([item[1] for item in component_features]))
    median_mean = float(np.median([item[2] for item in component_features]))

    # Dark, large, nearly rectangular dense boards are easy to over-trim with a
    # zero-pad hull. Use one pixel of slack there, while keeping the stronger
    # zero-pad trim for small, bright, or perspective-skewed dense boards.
    hull_pad = 0 if median_area < 8000 or median_mean > 140.0 or median_aspect > 1.20 else 1
    return protected_support_hull_prune(
        mask,
        evidence,
        min_area=min_area,
        max_area=max_area,
        min_bbox_ratio=0.0,
        hull_pad=hull_pad,
        min_keep_fraction=min_keep_fraction,
        max_removed_support_density=max_removed_support_density,
        min_trim_fraction=min_trim_fraction,
    )


def limited_medium_marker_lane_cleanup(
    mask,
    evidence,
    band,
    max_marker_ratio,
    min_keep_fraction,
    max_removed_marker_density,
    min_area,
    max_area,
    max_bbox_ratio,
    remove_small_area,
):
    marker = support_mask(evidence, "marker")
    protected = smc.dilate_bool(marker, 1)
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    height, width = mask.shape
    frame_area = mask.size
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < min_area or area > max_area:
            continue
        if (w * h) / frame_area > max_bbox_ratio:
            continue
        if x == 0 or y == 0 or x + w == width or y + h == height:
            continue

        comp = labels[y : y + h, x : x + w] == label
        marker_comp = marker[y : y + h, x : x + w] & comp
        protected_comp = protected[y : y + h, x : x + w] & comp
        edited = comp.copy()
        cuts = 0

        for axis, extent in ((0, w), (1, h)):
            comp_projection = comp.sum(axis=0 if axis == 0 else 1).astype(np.float32)
            marker_projection = marker_comp.sum(axis=0 if axis == 0 else 1).astype(np.float32)
            protect_projection = protected_comp.sum(axis=0 if axis == 0 else 1).astype(np.float32)
            marker_ratio = np.divide(
                marker_projection,
                comp_projection,
                out=np.ones_like(marker_projection),
                where=comp_projection > 0,
            )
            protect_ratio = np.divide(
                protect_projection,
                comp_projection,
                out=np.ones_like(protect_projection),
                where=comp_projection > 0,
            )
            if extent >= 32:
                kernel = np.ones(5, np.float32) / 5.0
                marker_ratio = np.convolve(marker_ratio, kernel, mode="same")
                protect_ratio = np.convolve(protect_ratio, kernel, mode="same")

            occupied = np.where(comp_projection > 0)[0]
            if occupied.size < 48:
                continue
            margin = max(band + 2, int(extent * 0.025))
            interior = occupied[
                (occupied >= occupied.min() + margin) & (occupied <= occupied.max() - margin)
            ]
            if interior.size == 0:
                continue
            candidates = interior[
                (marker_ratio[interior] <= max_marker_ratio)
                & (protect_ratio[interior] <= max_marker_ratio * 2.0)
            ]
            if candidates.size == 0:
                continue

            groups = []
            start = int(candidates[0])
            previous = int(candidates[0])
            for value in candidates[1:]:
                value = int(value)
                if value == previous + 1:
                    previous = value
                    continue
                groups.append((start, previous))
                start = previous = value
            groups.append((start, previous))

            centers = []
            for start, end in groups:
                segment = np.arange(start, end + 1)
                centers.append(int(segment[int(np.argmin(marker_ratio[segment]))]))
            selected = []
            for center in sorted(centers, key=lambda idx: float(marker_ratio[idx])):
                if all(abs(center - seen) >= 24 for seen in selected):
                    selected.append(center)
                if len(selected) >= 4:
                    break

            for center in selected:
                cut = np.zeros_like(comp)
                if axis == 0:
                    cut[:, max(0, center - band) : min(w, center + band + 1)] = True
                else:
                    cut[max(0, center - band) : min(h, center + band + 1), :] = True
                cut &= edited & ~protected_comp
                if not cut.any():
                    continue
                edited[cut] = False
                cuts += 1

        if cuts == 0:
            continue
        kept = int(edited.sum())
        if kept < max(256, int(area * min_keep_fraction)):
            continue
        old_count, _, _ = smc.cc(comp)
        new_count, _, _ = smc.cc(edited)
        if new_count <= old_count or new_count - old_count > 3:
            continue
        removed = comp & ~edited
        removed_count = int(removed.sum())
        if removed_count <= 0:
            continue
        removed_marker_density = float(
            (removed & marker[y : y + h, x : x + w]).sum()
        ) / removed_count
        if removed_marker_density > max_removed_marker_density:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[edited] = True
    return smc.remove_small_components(out, remove_small_area)


def frame_touch_dark_seed_box_rebuild(
    mask,
    gray,
    percentile,
    close_radius,
    pad_fraction,
    min_keep_fraction,
    max_keep_fraction,
):
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    height, width = mask.shape
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        fill = area / max(1, w * h)
        aspect = max(w / max(1, h), h / max(1, w))
        touches = int(x == 0) + int(y == 0) + int(x + w == width) + int(y + h == height)
        if area < 50000 or bbox_ratio < 0.060 or bbox_ratio > 0.35:
            continue
        if touches < 2 or fill < 0.50 or aspect > 5.0:
            continue

        comp = labels[y : y + h, x : x + w] == label
        gray_crop = gray[y : y + h, x : x + w]
        component_values = gray_crop[comp]
        if float(component_values.mean()) < 80.0:
            continue

        threshold = float(np.percentile(component_values, percentile))
        seed = comp & (gray_crop <= threshold)
        if close_radius > 0:
            seed = smc.close_bool(seed, close_radius) & comp
        seed_count, seed_labels, seed_stats = smc.cc(seed)
        replacement = np.zeros(comp.shape, bool)
        emitted = 0
        for seed_label in range(1, seed_count):
            sx = int(seed_stats[seed_label, cv2.CC_STAT_LEFT])
            sy = int(seed_stats[seed_label, cv2.CC_STAT_TOP])
            sw = int(seed_stats[seed_label, cv2.CC_STAT_WIDTH])
            sh = int(seed_stats[seed_label, cv2.CC_STAT_HEIGHT])
            seed_area = int(seed_stats[seed_label, cv2.CC_STAT_AREA])
            if seed_area < 64 or sw < 6 or sh < 6:
                continue
            seed_aspect = max(sw / max(1, sh), sh / max(1, sw))
            seed_bbox_ratio = (sw * sh) / frame_area
            if seed_aspect > 10.0 or seed_bbox_ratio > 0.050:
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


def frame_touch_dark_seed_box_rebuild_preserve_strict(
    mask,
    gray,
    evidence,
    percentile,
    close_radius,
    pad_fraction,
    min_keep_fraction,
    max_keep_fraction,
    min_preserve_area,
    max_preserve_area,
    max_preserve_aspect,
):
    strict = support_mask(evidence, "strict")
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    height, width = mask.shape
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        fill = area / max(1, w * h)
        aspect = max(w / max(1, h), h / max(1, w))
        touches = int(x == 0) + int(y == 0) + int(x + w == width) + int(y + h == height)
        if area < 50000 or bbox_ratio < 0.060 or bbox_ratio > 0.35:
            continue
        if touches < 2 or fill < 0.50 or aspect > 5.0:
            continue

        comp = labels[y : y + h, x : x + w] == label
        gray_crop = gray[y : y + h, x : x + w]
        component_values = gray_crop[comp]
        if float(component_values.mean()) < 80.0:
            continue

        threshold = float(np.percentile(component_values, percentile))
        seed = comp & (gray_crop <= threshold)
        if close_radius > 0:
            seed = smc.close_bool(seed, close_radius) & comp
        seed_count, seed_labels, seed_stats = smc.cc(seed)
        replacement = np.zeros(comp.shape, bool)
        emitted = 0
        for seed_label in range(1, seed_count):
            sx = int(seed_stats[seed_label, cv2.CC_STAT_LEFT])
            sy = int(seed_stats[seed_label, cv2.CC_STAT_TOP])
            sw = int(seed_stats[seed_label, cv2.CC_STAT_WIDTH])
            sh = int(seed_stats[seed_label, cv2.CC_STAT_HEIGHT])
            seed_area = int(seed_stats[seed_label, cv2.CC_STAT_AREA])
            if seed_area < 64 or sw < 6 or sh < 6:
                continue
            seed_aspect = max(sw / max(1, sh), sh / max(1, sw))
            seed_bbox_ratio = (sw * sh) / frame_area
            if seed_aspect > 10.0 or seed_bbox_ratio > 0.050:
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
        replacement_count, _, _ = smc.cc(replacement)
        if replacement_count <= smc.cc(comp)[0]:
            continue

        removed = comp & ~replacement
        strict_removed = removed & strict[y : y + h, x : x + w]
        preserve = np.zeros(comp.shape, bool)
        preserve_count, preserve_labels, preserve_stats = smc.cc(strict_removed)
        for preserve_label in range(1, preserve_count):
            px = int(preserve_stats[preserve_label, cv2.CC_STAT_LEFT])
            py = int(preserve_stats[preserve_label, cv2.CC_STAT_TOP])
            pw = int(preserve_stats[preserve_label, cv2.CC_STAT_WIDTH])
            ph = int(preserve_stats[preserve_label, cv2.CC_STAT_HEIGHT])
            preserve_area = int(preserve_stats[preserve_label, cv2.CC_STAT_AREA])
            if preserve_area < min_preserve_area or preserve_area > max_preserve_area:
                continue
            preserve_aspect = max(pw / max(1, ph), ph / max(1, pw))
            if preserve_aspect > max_preserve_aspect:
                continue
            preserve[preserve_labels == preserve_label] = True

        edited = replacement | preserve
        edited_count, _, _ = smc.cc(edited)
        if edited_count < replacement_count:
            continue

        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[edited] = True
    return smc.remove_small_components(out, 256)


def small_low_strict_band_noise_prune(
    mask,
    evidence,
    max_area,
    max_strict_density,
    max_tb9_density,
    max_abs6_density,
    max_marker_density,
):
    strict = support_mask(evidence, "strict")
    marker = support_mask(evidence, "marker")
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area > max_area:
            continue
        comp = labels[y : y + h, x : x + w] == label
        strict_density = int((strict[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        tb9_density = int((evidence["tb9"][y : y + h, x : x + w] & comp).sum()) / max(1, area)
        abs6_density = int((evidence["abs6"][y : y + h, x : x + w] & comp).sum()) / max(1, area)
        marker_density = int((marker[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        if (
            strict_density <= max_strict_density
            and tb9_density <= max_tb9_density
            and abs6_density <= max_abs6_density
            and marker_density <= max_marker_density
        ):
            out[y : y + h, x : x + w][comp] = False
    return smc.remove_small_components(out, 256)


def large_near_square_bbox_fill(
    mask,
    min_bbox_ratio,
    max_bbox_ratio,
    min_fill,
    max_fill,
    max_aspect,
    max_added_fraction,
):
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_area = max(1, w * h)
        bbox_ratio = bbox_area / frame_area
        fill = area / bbox_area
        aspect = max(w / max(1, h), h / max(1, w))
        if bbox_ratio < min_bbox_ratio or bbox_ratio > max_bbox_ratio:
            continue
        if fill < min_fill or fill > max_fill or aspect > max_aspect:
            continue
        added_fraction = (bbox_area - area) / max(1, area)
        if added_fraction > max_added_fraction:
            continue
        out[y : y + h, x : x + w] = True
    return smc.remove_small_components(out, 256)


def large_near_square_dark_hole_fill(
    mask,
    gray,
    min_bbox_ratio,
    max_bbox_ratio,
    min_fill,
    max_fill,
    max_aspect,
    min_hole_area,
    max_hole_area,
    max_gray_mean,
    max_gray_std,
):
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_area = max(1, w * h)
        bbox_ratio = bbox_area / frame_area
        fill = area / bbox_area
        aspect = max(w / max(1, h), h / max(1, w))
        if bbox_ratio < min_bbox_ratio or bbox_ratio > max_bbox_ratio:
            continue
        if fill < min_fill or fill > max_fill or aspect > max_aspect:
            continue

        comp = labels[y : y + h, x : x + w] == label
        background = ~comp
        hole_count, hole_labels, hole_stats, _centroids = cv2.connectedComponentsWithStats(
            background.astype(np.uint8), 8, cv2.CV_32S
        )
        crop = out[y : y + h, x : x + w]
        gray_crop = gray[y : y + h, x : x + w]
        for hole_label in range(1, hole_count):
            hx = int(hole_stats[hole_label, cv2.CC_STAT_LEFT])
            hy = int(hole_stats[hole_label, cv2.CC_STAT_TOP])
            hw = int(hole_stats[hole_label, cv2.CC_STAT_WIDTH])
            hh = int(hole_stats[hole_label, cv2.CC_STAT_HEIGHT])
            hole_area = int(hole_stats[hole_label, cv2.CC_STAT_AREA])
            if hole_area < min_hole_area or hole_area > max_hole_area:
                continue
            if hx == 0 or hy == 0 or hx + hw == w or hy + hh == h:
                continue
            hole = hole_labels == hole_label
            values = gray_crop[hole]
            if float(values.mean()) > max_gray_mean or float(values.std()) > max_gray_std:
                continue
            crop[hole] = True
    return smc.remove_small_components(out, 256)


def narrow_bright_slot_fill(
    mask,
    gray,
    evidence,
    min_area,
    max_area,
    max_short_side,
    max_gray_std,
    min_gray_mean,
    max_gray_mean,
    touch_radius,
    require_frame_touch=False,
):
    source = (~mask) & evidence["grad8"] & (gray >= min_gray_mean) & (gray <= max_gray_mean)
    source_count, source_labels, source_stats = smc.cc(source)
    candidate_count, candidate_labels, _candidate_stats = smc.cc(mask)
    if candidate_count <= 1:
        return mask.copy()
    out = mask.copy()
    for label in range(1, source_count):
        x = int(source_stats[label, cv2.CC_STAT_LEFT])
        y = int(source_stats[label, cv2.CC_STAT_TOP])
        w = int(source_stats[label, cv2.CC_STAT_WIDTH])
        h = int(source_stats[label, cv2.CC_STAT_HEIGHT])
        area = int(source_stats[label, cv2.CC_STAT_AREA])
        if area < min_area or area > max_area:
            continue
        if require_frame_touch and not (
            x == 0 or y == 0 or x + w == mask.shape[1] or y + h == mask.shape[0]
        ):
            continue
        if min(w, h) > max_short_side:
            continue
        comp = source_labels[y : y + h, x : x + w] == label
        values = gray[y : y + h, x : x + w][comp]
        if float(values.std()) > max_gray_std:
            continue

        touch_crop = np.zeros((h + touch_radius * 2, w + touch_radius * 2), bool)
        touch_crop[touch_radius : touch_radius + h, touch_radius : touch_radius + w] = comp
        touched = smc.dilate_bool(touch_crop, touch_radius)
        y0 = max(0, y - touch_radius)
        x0 = max(0, x - touch_radius)
        y1 = min(mask.shape[0], y + h + touch_radius)
        x1 = min(mask.shape[1], x + w + touch_radius)
        ty0 = y0 - (y - touch_radius)
        tx0 = x0 - (x - touch_radius)
        touched = touched[ty0 : ty0 + (y1 - y0), tx0 : tx0 + (x1 - x0)]
        labels_touched = np.unique(candidate_labels[y0:y1, x0:x1][touched])
        labels_touched = labels_touched[labels_touched != 0]
        if labels_touched.size != 1:
            continue
        out[y : y + h, x : x + w][comp] = True
    return smc.remove_small_components(out, 256)


def bright_excess_protrusion_prune(
    mask,
    gray,
    evidence,
    min_area,
    min_bbox_ratio,
    protect_radius,
    max_removed_marker_density,
    min_removed_gray_mean,
    max_removed_fraction,
):
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    support = support_mask(evidence, "marker") | support_mask(evidence, "strict")
    protected_all = smc.dilate_bool(support, protect_radius)
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < min_area or (w * h) / frame_area < min_bbox_ratio:
            continue

        comp = labels[y : y + h, x : x + w] == label
        protected = protected_all[y : y + h, x : x + w] & comp
        if int(protected.sum()) < 64:
            continue

        gray_crop = gray[y : y + h, x : x + w]
        support_crop = support[y : y + h, x : x + w]
        removable_seed = comp & ~protected & (gray_crop >= min_removed_gray_mean)
        seed_count, seed_labels, seed_stats = smc.cc(removable_seed)
        remove = np.zeros(comp.shape, bool)
        for seed_label in range(1, seed_count):
            sx = int(seed_stats[seed_label, cv2.CC_STAT_LEFT])
            sy = int(seed_stats[seed_label, cv2.CC_STAT_TOP])
            sw = int(seed_stats[seed_label, cv2.CC_STAT_WIDTH])
            sh = int(seed_stats[seed_label, cv2.CC_STAT_HEIGHT])
            seed_area = int(seed_stats[seed_label, cv2.CC_STAT_AREA])
            if seed_area < 32:
                continue
            piece = seed_labels[sy : sy + sh, sx : sx + sw] == seed_label
            marker_density = float((piece & support_crop[sy : sy + sh, sx : sx + sw]).sum()) / seed_area
            if marker_density > max_removed_marker_density:
                continue
            remove[sy : sy + sh, sx : sx + sw] |= piece

        removed = int(remove.sum())
        if removed == 0 or removed > int(area * max_removed_fraction):
            continue
        crop = out[y : y + h, x : x + w]
        crop[remove] = False
    return smc.remove_small_components(out, 256)


def large_gray_seed_box_split(
    mask,
    gray,
    percentile,
    close_radius,
    pad_fraction,
    min_keep_fraction,
    max_keep_fraction,
    require_component_increase=True,
    max_seed_bbox_ratio=0.080,
):
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        fill = area / max(1, w * h)
        aspect = max(w / max(1, h), h / max(1, w))
        if area < 30000 or bbox_ratio < 0.035 or bbox_ratio > 0.20:
            continue
        if fill < 0.45 or aspect > 5.0:
            continue

        comp = labels[y : y + h, x : x + w] == label
        gray_crop = gray[y : y + h, x : x + w]
        component_values = gray_crop[comp]
        if float(component_values.mean()) < 80.0:
            continue

        threshold = float(np.percentile(component_values, percentile))
        seed = comp & (gray_crop <= threshold)
        if close_radius > 0:
            seed = smc.close_bool(seed, close_radius) & comp
        seed_count, seed_labels, seed_stats = smc.cc(seed)
        replacement = np.zeros(comp.shape, bool)
        emitted = 0
        for seed_label in range(1, seed_count):
            sx = int(seed_stats[seed_label, cv2.CC_STAT_LEFT])
            sy = int(seed_stats[seed_label, cv2.CC_STAT_TOP])
            sw = int(seed_stats[seed_label, cv2.CC_STAT_WIDTH])
            sh = int(seed_stats[seed_label, cv2.CC_STAT_HEIGHT])
            seed_area = int(seed_stats[seed_label, cv2.CC_STAT_AREA])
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
        if require_component_increase and smc.cc(replacement)[0] <= smc.cc(comp)[0]:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[replacement] = True
    return smc.remove_small_components(out, 256)


def soft_support_island_box_split(mask, evidence):
    marker = anchor.tgt.marker_core(evidence)
    soft = marker | (evidence["dark"] & (evidence["grad8"] | evidence["abs5"])) | (
        evidence["cell"] & (evidence["tb7"] | evidence["grad8"])
    )
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < 10000 or (w * h) / frame_area < 0.015:
            continue
        comp = labels[y : y + h, x : x + w] == label
        soft_comp = soft[y : y + h, x : x + w] & comp
        seed_count, seed_labels, seed_stats = smc.cc(soft_comp)
        if seed_count <= 2:
            continue
        replacement = np.zeros(comp.shape, bool)
        emitted = 0
        for seed_label in range(1, seed_count):
            sx = int(seed_stats[seed_label, cv2.CC_STAT_LEFT])
            sy = int(seed_stats[seed_label, cv2.CC_STAT_TOP])
            sw = int(seed_stats[seed_label, cv2.CC_STAT_WIDTH])
            sh = int(seed_stats[seed_label, cv2.CC_STAT_HEIGHT])
            seed_area = int(seed_stats[seed_label, cv2.CC_STAT_AREA])
            if seed_area < 64 or sw < 4 or sh < 4:
                continue
            seed_aspect = max(sw / max(1, sh), sh / max(1, sw))
            if seed_aspect > 12.0:
                continue
            pad = max(2, int(round(max(sw, sh) * 0.04)))
            replacement[
                max(0, sy - pad) : min(h, sy + sh + pad),
                max(0, sx - pad) : min(w, sx + sw + pad),
            ] = True
            emitted += 1
        if emitted < 2:
            continue
        replacement &= comp
        kept = int(replacement.sum())
        if kept < max(256, int(area * 0.70)) or kept > int(area * 0.995):
            continue
        before_count = smc.cc(comp)[0]
        after_count = smc.cc(replacement)[0]
        if after_count <= before_count:
            continue
        removed = comp & ~replacement
        removed_count = int(removed.sum())
        if removed_count == 0:
            continue
        removed_marker_density = int((removed & marker[y : y + h, x : x + w]).sum()) / removed_count
        if removed_marker_density > 0.20:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[replacement] = True
    return smc.remove_small_components(out, 256)


def protected_low_support_lane_split(
    mask,
    evidence,
    lane_support_kind,
    protect_support_kind,
    protect_radius,
    band,
    max_support_ratio,
    min_keep_fraction,
    max_removed_marker_density,
    max_cuts,
    min_gap,
    min_area,
    min_bbox_ratio,
):
    lane_support = support_mask(evidence, lane_support_kind)
    marker = support_mask(evidence, "marker")
    protect = support_mask(evidence, protect_support_kind)
    if protect_radius:
        protect = smc.dilate_bool(protect, protect_radius)

    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < min_area or (w * h) / frame_area < min_bbox_ratio:
            continue
        comp = labels[y : y + h, x : x + w] == label
        lane = lane_support[y : y + h, x : x + w] & comp
        protected = protect[y : y + h, x : x + w] & comp
        edited = comp.copy()
        cuts = 0

        for axis, extent in ((0, w), (1, h)):
            comp_projection = comp.sum(axis=0 if axis == 0 else 1).astype(np.float32)
            support_projection = lane.sum(axis=0 if axis == 0 else 1).astype(np.float32)
            support_ratio = np.divide(
                support_projection,
                comp_projection,
                out=np.ones_like(support_projection),
                where=comp_projection > 0,
            )
            if extent >= 32:
                support_ratio = np.convolve(support_ratio, np.ones(5, np.float32) / 5.0, mode="same")
            occupied = np.where(comp_projection > 0)[0]
            if occupied.size < min_gap * 2:
                continue
            margin = max(band + 2, int(extent * 0.04))
            interior = occupied[(occupied >= occupied.min() + margin) & (occupied <= occupied.max() - margin)]
            if interior.size == 0:
                continue
            candidates = interior[support_ratio[interior] <= max_support_ratio]
            if candidates.size == 0:
                continue

            groups = []
            start = int(candidates[0])
            prev = int(candidates[0])
            for value in candidates[1:]:
                value = int(value)
                if value == prev + 1:
                    prev = value
                    continue
                groups.append((start, prev))
                start = prev = value
            groups.append((start, prev))

            centers = []
            for start, end in groups:
                segment = np.arange(start, end + 1)
                centers.append(int(segment[int(np.argmin(support_ratio[segment]))]))
            selected = []
            for center in sorted(centers, key=lambda idx: float(support_ratio[idx])):
                if all(abs(center - seen) >= min_gap for seen in selected):
                    selected.append(center)
                if len(selected) >= max_cuts:
                    break

            for center in selected:
                cut = np.zeros_like(comp)
                if axis == 0:
                    cut[:, max(0, center - band) : min(w, center + band + 1)] = True
                else:
                    cut[max(0, center - band) : min(h, center + band + 1), :] = True
                cut &= edited & ~protected
                if not cut.any():
                    continue
                edited[cut] = False
                cuts += 1

        if cuts == 0:
            continue
        kept = int(edited.sum())
        if kept < max(256, int(area * min_keep_fraction)):
            continue
        old_count, _, _ = smc.cc(comp)
        new_count, _, _ = smc.cc(edited)
        if new_count <= old_count:
            continue
        removed_mask = comp & ~edited
        removed = int(removed_mask.sum())
        removed_marker_density = int((removed_mask & marker[y : y + h, x : x + w]).sum()) / max(1, removed)
        if removed_marker_density > max_removed_marker_density:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[edited] = True
    return smc.remove_small_components(out, 256)


def guarded_marker_lane_split(
    mask,
    evidence,
    band,
    max_marker_ratio,
    min_keep_fraction,
    max_removed_marker_density,
    max_cuts_per_axis,
    min_gap,
    min_area,
    min_bbox_ratio,
):
    marker = support_mask(evidence, "marker")
    protected = smc.dilate_bool(marker, 1)
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < min_area or (w * h) / frame_area < min_bbox_ratio:
            continue

        comp = labels[y : y + h, x : x + w] == label
        marker_comp = marker[y : y + h, x : x + w] & comp
        protected_comp = protected[y : y + h, x : x + w] & comp
        edited = comp.copy()
        cuts = 0

        for axis, extent in ((0, w), (1, h)):
            comp_projection = comp.sum(axis=0 if axis == 0 else 1).astype(np.float32)
            marker_projection = marker_comp.sum(axis=0 if axis == 0 else 1).astype(np.float32)
            protect_projection = protected_comp.sum(axis=0 if axis == 0 else 1).astype(np.float32)
            marker_ratio = np.divide(
                marker_projection,
                comp_projection,
                out=np.ones_like(marker_projection),
                where=comp_projection > 0,
            )
            protect_ratio = np.divide(
                protect_projection,
                comp_projection,
                out=np.ones_like(protect_projection),
                where=comp_projection > 0,
            )
            if extent >= 32:
                kernel = np.ones(5, np.float32) / 5.0
                marker_ratio = np.convolve(marker_ratio, kernel, mode="same")
                protect_ratio = np.convolve(protect_ratio, kernel, mode="same")

            occupied = np.where(comp_projection > 0)[0]
            if occupied.size < min_gap * 2:
                continue
            margin = max(band + 2, int(extent * 0.025))
            interior = occupied[(occupied >= occupied.min() + margin) & (occupied <= occupied.max() - margin)]
            if interior.size == 0:
                continue
            candidates = interior[
                (marker_ratio[interior] <= max_marker_ratio)
                & (protect_ratio[interior] <= max_marker_ratio * 2.0)
            ]
            if candidates.size == 0:
                continue

            groups = []
            start = int(candidates[0])
            prev = int(candidates[0])
            for value in candidates[1:]:
                value = int(value)
                if value == prev + 1:
                    prev = value
                    continue
                groups.append((start, prev))
                start = prev = value
            groups.append((start, prev))

            centers = []
            for start, end in groups:
                segment = np.arange(start, end + 1)
                score = marker_ratio[segment] + protect_ratio[segment]
                centers.append(int(segment[int(score.argmin())]))

            selected = []
            for center in sorted(centers, key=lambda idx: float(marker_ratio[idx] + protect_ratio[idx])):
                if all(abs(center - seen) >= min_gap for seen in selected):
                    selected.append(center)
                if len(selected) >= max_cuts_per_axis:
                    break

            for center in selected:
                if axis == 0:
                    edited[:, max(0, center - band) : min(w, center + band + 1)] = False
                else:
                    edited[max(0, center - band) : min(h, center + band + 1), :] = False
                cuts += 1

        if cuts == 0:
            continue
        kept_area = int(edited.sum())
        if kept_area < max(256, int(area * min_keep_fraction)):
            continue
        removed = comp & ~edited
        removed_count = int(removed.sum())
        removed_marker_density = int((removed & marker_comp).sum()) / max(1, removed_count)
        if removed_marker_density > max_removed_marker_density:
            continue
        old_count, _, _ = smc.cc(comp)
        new_count, _, _ = smc.cc(edited)
        if new_count <= old_count:
            continue

        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[edited] = True
    return smc.remove_small_components(out, 256)


def cell_island_assoc_filter(
    mask,
    evidence,
    support_kind,
    cell,
    pad_cells,
    min_support_px,
    min_active_density,
    min_area,
    min_bbox_ratio,
    min_keep_fraction,
    min_trim_fraction,
    max_group_bbox_ratio,
    enabled_rules,
    min_component_support_density=0.0,
):
    support = support_mask(evidence, support_kind)
    selected = rule_component_mask(mask, evidence, enabled_rules)
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < min_area or (w * h) / frame_area < min_bbox_ratio:
            continue
        comp = labels[y : y + h, x : x + w] == label
        if not (selected[y : y + h, x : x + w] & comp).any():
            continue
        support_crop = support[y : y + h, x : x + w] & comp
        if int(support_crop.sum()) / max(1, area) < min_component_support_density:
            continue

        cells_y = (h + cell - 1) // cell
        cells_x = (w + cell - 1) // cell
        active = np.zeros((cells_y, cells_x), bool)
        for cell_y in range(cells_y):
            y0 = cell_y * cell
            y1 = min(h, y0 + cell)
            for cell_x in range(cells_x):
                x0 = cell_x * cell
                x1 = min(w, x0 + cell)
                comp_block = comp[y0:y1, x0:x1]
                if not comp_block.any():
                    continue
                support_px = int(support_crop[y0:y1, x0:x1].sum())
                comp_px = max(1, int(comp_block.sum()))
                if support_px >= min_support_px or support_px / comp_px >= min_active_density:
                    active[cell_y, cell_x] = True

        active_count, active_labels, active_stats, _ = cv2.connectedComponentsWithStats(
            active.astype(np.uint8), 8, cv2.CV_32S
        )
        replacement = np.zeros(comp.shape, bool)
        for active_label in range(1, active_count):
            ax = int(active_stats[active_label, cv2.CC_STAT_LEFT])
            ay = int(active_stats[active_label, cv2.CC_STAT_TOP])
            aw = int(active_stats[active_label, cv2.CC_STAT_WIDTH])
            ah = int(active_stats[active_label, cv2.CC_STAT_HEIGHT])
            if int(active_stats[active_label, cv2.CC_STAT_AREA]) < 1:
                continue
            x0 = max(0, (ax - pad_cells) * cell)
            y0 = max(0, (ay - pad_cells) * cell)
            x1 = min(w, (ax + aw + pad_cells) * cell)
            y1 = min(h, (ay + ah + pad_cells) * cell)
            if ((x1 - x0) * (y1 - y0)) / frame_area > max_group_bbox_ratio:
                continue
            replacement[y0:y1, x0:x1] |= comp[y0:y1, x0:x1]

        kept_area = int(replacement.sum())
        if kept_area < max(256, int(area * min_keep_fraction)):
            continue
        if kept_area > int(area * (1.0 - min_trim_fraction)):
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[replacement] = True
    return smc.remove_small_components(out, 256)


def rule_gated_open(mask, evidence, enabled_rules, radius, min_keep_fraction, max_keep_fraction=1.02):
    selected = rule_component_mask(mask, evidence, enabled_rules)
    if not selected.any():
        return mask.copy()
    count, labels, stats = smc.cc(selected)
    out = mask.copy()
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        comp = labels[y : y + h, x : x + w] == label
        opened = smc.open_bool(comp, radius)
        opened_area = int(opened.sum())
        if opened_area < max(256, int(area * min_keep_fraction)):
            continue
        if opened_area > int(area * max_keep_fraction):
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[opened] = True
    return smc.remove_small_components(out, 256)


def protected_component_open(
    mask,
    evidence,
    enabled_rules,
    radius,
    protect_radius,
    min_keep_fraction,
    max_removed_marker_density,
):
    selected = rule_component_mask(mask, evidence, enabled_rules)
    if not selected.any():
        return mask.copy()
    marker = support_mask(evidence, "marker")
    protected = smc.dilate_bool(marker, protect_radius) & mask
    count, labels, stats = smc.cc(selected)
    out = mask.copy()
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        comp = labels[y : y + h, x : x + w] == label
        marker_comp = marker[y : y + h, x : x + w] & comp
        edited = smc.open_bool(comp, radius) | (protected[y : y + h, x : x + w] & comp)
        kept_area = int(edited.sum())
        if kept_area < max(256, int(area * min_keep_fraction)):
            continue
        removed = comp & ~edited
        removed_count = int(removed.sum())
        removed_marker_density = int((removed & marker_comp).sum()) / max(1, removed_count)
        if removed_marker_density > max_removed_marker_density:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[edited] = True
    return smc.remove_small_components(out, 256)


def suspicious_support_box_replace(
    mask,
    evidence,
    support_kind,
    enabled_rules,
    close_radius,
    link,
    pad_fraction,
    min_keep_fraction,
    min_trim_fraction,
):
    selected = rule_component_mask(mask, evidence, enabled_rules)
    if not selected.any():
        return mask.copy()
    replacement = component_cluster_boxes(
        selected,
        evidence,
        support_kind,
        close_radius=close_radius,
        link=link,
        pad_fraction=pad_fraction,
        min_area=512,
        min_bbox_ratio=0.0,
        min_blob_area=16,
        max_blob_aspect=10.0,
        max_cluster_bbox_ratio=0.10,
        min_keep_fraction=min_keep_fraction,
        min_trim_fraction=min_trim_fraction,
    )
    return smc.remove_small_components((mask & ~selected) | replacement, 256)


def fragment_unique_regrow(
    mask,
    evidence,
    enabled_rules,
    erode_radius,
    regrow_radius,
    protect_radius,
    min_keep_fraction,
    max_removed_marker_density,
):
    selected = rule_component_mask(mask, evidence, enabled_rules)
    if not selected.any():
        return mask.copy()
    marker = support_mask(evidence, "marker")
    protected = smc.dilate_bool(marker, protect_radius) & mask
    kernel = np.ones((erode_radius * 2 + 1, erode_radius * 2 + 1), np.uint8)
    count, labels, stats = smc.cc(selected)
    out = mask.copy()
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        comp = labels[y : y + h, x : x + w] == label
        marker_comp = marker[y : y + h, x : x + w] & comp
        seed = cv2.erode(comp.astype(np.uint8), kernel, iterations=1) > 0
        seed_count, seed_labels, seed_stats = smc.cc(seed)
        if seed_count <= 2:
            continue

        claims = np.zeros(comp.shape, np.uint16)
        expanded_by_label = []
        for seed_label in range(1, seed_count):
            seed_area = int(seed_stats[seed_label, cv2.CC_STAT_AREA])
            if seed_area < 64:
                continue
            expanded = smc.dilate_bool(seed_labels == seed_label, regrow_radius) & comp
            if not expanded.any():
                continue
            claims[expanded] += 1
            expanded_by_label.append(expanded)
        if len(expanded_by_label) < 2:
            continue

        edited = np.zeros(comp.shape, bool)
        for expanded in expanded_by_label:
            edited |= expanded & (claims == 1)
        edited |= protected[y : y + h, x : x + w] & comp
        kept_area = int(edited.sum())
        if kept_area < max(256, int(area * min_keep_fraction)):
            continue
        old_count, _, _ = smc.cc(comp)
        new_count, _, _ = smc.cc(edited)
        if new_count <= old_count:
            continue
        removed = comp & ~edited
        removed_count = int(removed.sum())
        removed_marker_density = int((removed & marker_comp).sum()) / max(1, removed_count)
        if removed_marker_density > max_removed_marker_density:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[edited] = True
    return smc.remove_small_components(out, 256)


def marker_protected_diagonal_bridge_prune(mask, evidence, protect_radius, min_component_area):
    if not mask.any():
        return mask.copy()
    marker = support_mask(evidence, "marker")
    protected = smc.dilate_bool(marker, protect_radius) & mask
    count, labels, stats = smc.cc(mask)
    sizes = np.zeros(count, np.int32)
    for label in range(1, count):
        sizes[label] = int(stats[label, cv2.CC_STAT_AREA])
    eligible = sizes[labels] >= min_component_area

    remove = np.zeros(mask.shape, bool)
    a = mask[:-1, :-1]
    b = mask[:-1, 1:]
    c = mask[1:, :-1]
    d = mask[1:, 1:]
    pa = protected[:-1, :-1]
    pb = protected[:-1, 1:]
    pc = protected[1:, :-1]
    pd = protected[1:, 1:]
    ea = eligible[:-1, :-1]
    eb = eligible[:-1, 1:]
    ec = eligible[1:, :-1]
    ed = eligible[1:, 1:]

    diag_ad = a & d & ~b & ~c
    remove[:-1, :-1] |= diag_ad & ~pa & ea
    remove[1:, 1:] |= diag_ad & ~pd & ed

    diag_bc = b & c & ~a & ~d
    remove[:-1, 1:] |= diag_bc & ~pb & eb
    remove[1:, :-1] |= diag_bc & ~pc & ec

    return smc.remove_small_components(mask & ~remove, 256)


def rotated_support_rect_rebuild(
    mask,
    evidence,
    close_radius,
    scale,
    add_pad,
    min_keep_fraction,
    min_trim_fraction,
    selected_only,
):
    support = support_mask(evidence, "marker") | support_mask(evidence, "strict")
    selected = (
        rule_component_mask(mask, evidence, ("r1", "r2", "r3", "r4", "r5"))
        if selected_only
        else mask
    )
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < 512:
            continue

        comp = labels[y : y + h, x : x + w] == label
        if selected_only and not (selected[y : y + h, x : x + w] & comp).any():
            continue

        seed = support[y : y + h, x : x + w] & comp
        if close_radius:
            seed = smc.close_bool(seed, close_radius) & comp
        seed_count, seed_labels, seed_stats = smc.cc(seed)
        replacement_u8 = np.zeros(comp.shape, np.uint8)
        built = 0
        for seed_label in range(1, seed_count):
            sx = int(seed_stats[seed_label, cv2.CC_STAT_LEFT])
            sy = int(seed_stats[seed_label, cv2.CC_STAT_TOP])
            sw = int(seed_stats[seed_label, cv2.CC_STAT_WIDTH])
            sh = int(seed_stats[seed_label, cv2.CC_STAT_HEIGHT])
            seed_area = int(seed_stats[seed_label, cv2.CC_STAT_AREA])
            if seed_area < 32:
                continue
            seed_bbox_area = max(1, sw * sh)
            seed_aspect = max(sw / max(1, sh), sh / max(1, sw))
            if seed_bbox_area / frame_area > 0.08 or seed_aspect > 8.0:
                continue
            ys, xs = np.nonzero(seed_labels[sy : sy + sh, sx : sx + sw] == seed_label)
            if xs.size < 5:
                continue
            points = np.column_stack((xs + sx, ys + sy)).astype(np.float32)
            center, size, angle = cv2.minAreaRect(points)
            rect_w = size[0] * scale + add_pad * 2.0
            rect_h = size[1] * scale + add_pad * 2.0
            if rect_w < 4.0 or rect_h < 4.0:
                continue
            box = cv2.boxPoints((center, (rect_w, rect_h), angle)).astype(np.int32)
            cv2.fillConvexPoly(replacement_u8, box, 1)
            built += 1

        if built == 0:
            continue
        replacement = (replacement_u8 > 0) & smc.dilate_bool(comp, 2)
        kept = int((replacement & comp).sum())
        if kept < max(256, int(area * min_keep_fraction)):
            continue
        if int(replacement.sum()) > int(area * 1.10):
            continue
        if kept > int(area * (1.0 - min_trim_fraction)):
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[replacement] = True
    return smc.remove_small_components(out, 256)


def rule_gated_open_then_projection(
    mask,
    evidence,
    support_kind,
    enabled_rules,
    radius,
    min_keep_fraction,
    band,
    trough,
    support_trough,
    depth,
):
    opened = rule_gated_open(mask, evidence, enabled_rules, radius, min_keep_fraction)
    return rule_gated_projection_cut(
        opened,
        evidence,
        support_kind,
        enabled_rules,
        band,
        trough,
        support_trough,
        depth,
    )


def rule_gated_distance_core(
    mask,
    evidence,
    enabled_rules,
    core_dist,
    expand_radius,
    min_keep_fraction,
    max_keep_fraction=1.05,
):
    selected = rule_component_mask(mask, evidence, enabled_rules)
    if not selected.any():
        return mask.copy()
    count, labels, stats = smc.cc(selected)
    out = mask.copy()
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        comp = labels[y : y + h, x : x + w] == label
        dist = cv2.distanceTransform(comp.astype(np.uint8), cv2.DIST_L2, 3)
        core = dist >= core_dist
        if expand_radius:
            core = smc.dilate_bool(core, expand_radius) & comp
        core_area = int(core.sum())
        if core_area < max(256, int(area * min_keep_fraction)):
            continue
        if core_area > int(area * max_keep_fraction):
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[core] = True
    return smc.remove_small_components(out, 256)


def rule_gated_distance_core_then_projection(
    mask,
    evidence,
    support_kind,
    enabled_rules,
    core_dist,
    expand_radius,
    min_keep_fraction,
    band,
    trough,
    support_trough,
    depth,
):
    cored = rule_gated_distance_core(
        mask,
        evidence,
        enabled_rules,
        core_dist,
        expand_radius,
        min_keep_fraction,
    )
    return rule_gated_projection_cut(
        cored,
        evidence,
        support_kind,
        enabled_rules,
        band,
        trough,
        support_trough,
        depth,
    )


def component_cluster_boxes(
    mask,
    evidence,
    support_kind,
    close_radius,
    link,
    pad_fraction,
    min_area,
    min_bbox_ratio,
    min_blob_area,
    max_blob_aspect,
    max_cluster_bbox_ratio,
    min_keep_fraction,
    min_trim_fraction,
):
    support = support_mask(evidence, support_kind)
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if not suspicious_component(w, h, area, frame_area, min_area, min_bbox_ratio):
            continue

        comp = labels[y : y + h, x : x + w] == label
        raw = support[y : y + h, x : x + w] & comp
        if close_radius:
            raw = smc.close_bool(raw, close_radius)
        seed_count, seed_labels, seed_stats = smc.cc(raw)
        items = []
        for seed_label in range(1, seed_count):
            sx = int(seed_stats[seed_label, cv2.CC_STAT_LEFT])
            sy = int(seed_stats[seed_label, cv2.CC_STAT_TOP])
            sw = int(seed_stats[seed_label, cv2.CC_STAT_WIDTH])
            sh = int(seed_stats[seed_label, cv2.CC_STAT_HEIGHT])
            seed_area = int(seed_stats[seed_label, cv2.CC_STAT_AREA])
            if seed_area < min_blob_area:
                continue
            aspect = max(sw / max(1, sh), sh / max(1, sw))
            if aspect > max_blob_aspect:
                continue
            items.append((sx, sy, sx + sw, sy + sh, seed_area, sx + sw * 0.5, sy + sh * 0.5))
        if not items:
            continue

        parent = list(range(len(items)))

        def find(idx):
            while parent[idx] != idx:
                parent[idx] = parent[parent[idx]]
                idx = parent[idx]
            return idx

        def union(a, b):
            ra = find(a)
            rb = find(b)
            if ra != rb:
                parent[rb] = ra

        for i, left in enumerate(items):
            lx0, ly0, lx1, ly1, _, lcx, lcy = left
            lscale = max(lx1 - lx0, ly1 - ly0, 1)
            for j in range(i + 1, len(items)):
                rx0, ry0, rx1, ry1, _, rcx, rcy = items[j]
                rscale = max(rx1 - rx0, ry1 - ry0, 1)
                limit = max(link, max(lscale, rscale) * 1.5)
                if abs(lcx - rcx) <= limit and abs(lcy - rcy) <= limit:
                    union(i, j)

        groups = {}
        for idx in range(len(items)):
            groups.setdefault(find(idx), []).append(idx)

        replacement = np.zeros(comp.shape, bool)
        for group in groups.values():
            members = [items[idx] for idx in group]
            gx0 = min(item[0] for item in members)
            gy0 = min(item[1] for item in members)
            gx1 = max(item[2] for item in members)
            gy1 = max(item[3] for item in members)
            gw = gx1 - gx0
            gh = gy1 - gy0
            if (gw * gh) / frame_area > max_cluster_bbox_ratio:
                continue
            pad = max(4, int(round(max(gw, gh) * pad_fraction)))
            bx0 = max(0, gx0 - pad)
            by0 = max(0, gy0 - pad)
            bx1 = min(w, gx1 + pad)
            by1 = min(h, gy1 + pad)
            replacement[by0:by1, bx0:bx1] = True

        replacement &= comp
        kept_area = int(replacement.sum())
        if kept_area < max(256, int(area * min_keep_fraction)):
            continue
        if kept_area > int(area * (1.0 - min_trim_fraction)):
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[replacement] = True
    return smc.remove_small_components(out, 256)


def distance_then_projection(
    mask,
    evidence,
    support_kind,
    grow,
    min_keep_fraction,
    min_trim_fraction,
    band,
    trough,
    support_trough,
):
    support = support_mask(evidence, support_kind)
    clamped = support_distance_clamp(
        mask,
        evidence,
        support_kind,
        grow,
        min_area=12000,
        min_bbox_ratio=0.025,
        min_keep_fraction=min_keep_fraction,
        min_trim_fraction=min_trim_fraction,
    )
    return smc.remove_small_components(
        smc.projection_grid_split_evidence_gated(
            clamped,
            support,
            min_area=4096,
            min_extent=64,
            min_bbox_ratio=0.020,
            band=band,
            trough_ratio=trough,
            support_trough_ratio=support_trough,
            depth=2,
            edge_margin_frac=0.03,
            require_touching_frame=False,
        ),
        256,
    )


def safe_projection_mask(mask, evidence):
    return rule_gated_projection_cut(
        mask,
        evidence,
        "marker",
        ("r1", "r2", "r3", "r4", "r5"),
        6,
        0.35,
        0.50,
        3,
    )


def anchorbox_with_pad(pruned, evidence, pad_fraction):
    return tgt.large_anchor_box_replace(
        pruned,
        evidence,
        min_bbox_ratio=0.15,
        min_area=50000,
        close_radius=16,
        pad_fraction=pad_fraction,
        min_anchor_area=64,
        min_anchor_fill=0.10,
        max_anchor_aspect=7.0,
        max_anchor_bbox_ratio=0.12,
        min_trim_fraction=0.02,
    )


def _anchor_seed_boxes(
    seed,
    frame_area,
    pad_fraction,
    min_anchor_area,
    min_anchor_fill,
    max_anchor_aspect,
    max_anchor_bbox_ratio,
    width,
    height,
):
    seed_count, seed_labels, seed_stats = smc.cc(seed)
    boxes = []
    for seed_label in range(1, seed_count):
        sx = int(seed_stats[seed_label, cv2.CC_STAT_LEFT])
        sy = int(seed_stats[seed_label, cv2.CC_STAT_TOP])
        sw = int(seed_stats[seed_label, cv2.CC_STAT_WIDTH])
        sh = int(seed_stats[seed_label, cv2.CC_STAT_HEIGHT])
        seed_area = int(seed_stats[seed_label, cv2.CC_STAT_AREA])
        seed_bbox_area = max(1, sw * sh)
        if seed_area < min_anchor_area:
            continue
        seed_fill = seed_area / seed_bbox_area
        seed_aspect = max(sw / max(1, sh), sh / max(1, sw))
        if seed_fill < min_anchor_fill:
            continue
        if seed_aspect > max_anchor_aspect:
            continue
        if seed_bbox_area / frame_area > max_anchor_bbox_ratio:
            continue
        pad = max(4, int(round(max(sw, sh) * pad_fraction)))
        boxes.append(
            {
                "seed_bbox": (sx, sy, sx + sw, sy + sh),
                "box": (
                    max(0, sx - pad),
                    max(0, sy - pad),
                    min(width, sx + sw + pad),
                    min(height, sy + sh + pad),
                ),
                "center": (sx + sw * 0.5, sy + sh * 0.5),
            }
        )
    return boxes


def anchorbox_hybrid_close_seed(pruned, evidence, pad_fraction):
    core = tgt.marker_core(evidence)
    count, labels, stats = smc.cc(pruned)
    out = pruned.copy()
    frame_area = pruned.size
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < 50000 or (w * h) / frame_area < 0.15:
            continue

        comp = labels[y : y + h, x : x + w] == label
        support = core[y : y + h, x : x + w] & comp
        seed8 = smc.close_bool(support, 8)
        seed16 = smc.close_bool(support, 16)
        boxes8 = _anchor_seed_boxes(seed8, frame_area, pad_fraction, 64, 0.10, 7.0, 0.12, w, h)
        boxes16 = _anchor_seed_boxes(seed16, frame_area, pad_fraction, 64, 0.10, 7.0, 0.12, w, h)

        replacement = np.zeros(comp.shape, bool)
        for item in boxes8:
            x0, y0, x1, y1 = item["box"]
            replacement[y0:y1, x0:x1] = True

        for item in boxes16:
            sx0, sy0, sx1, sy1 = item["seed_bbox"]
            contained = 0
            for box8 in boxes8:
                cx, cy = box8["center"]
                if sx0 <= cx <= sx1 and sy0 <= cy <= sy1:
                    contained += 1
            if contained > 1:
                continue
            x0, y0, x1, y1 = item["box"]
            replacement[y0:y1, x0:x1] = True

        kept = int((replacement & comp).sum())
        old = int(comp.sum())
        if kept >= 256 and kept < old * 0.98:
            crop = out[y : y + h, x : x + w]
            crop[comp] = False
            crop[replacement & comp] = True
    return smc.remove_small_components(out, 256)


def anchorbox_split_large_seed_boxes(
    pruned,
    evidence,
    pad_fraction,
    split_bbox_ratio,
    band,
    trough,
    support_trough,
    min_gap,
    max_cuts,
):
    core = tgt.marker_core(evidence)
    count, labels, stats = smc.cc(pruned)
    out = pruned.copy()
    frame_area = pruned.size
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < 50000 or (w * h) / frame_area < 0.15:
            continue

        comp = labels[y : y + h, x : x + w] == label
        support = core[y : y + h, x : x + w] & comp
        seed = smc.close_bool(support, 16)
        seed_count, seed_labels, seed_stats = smc.cc(seed)
        replacement = np.zeros(comp.shape, bool)
        for seed_label in range(1, seed_count):
            sx = int(seed_stats[seed_label, cv2.CC_STAT_LEFT])
            sy = int(seed_stats[seed_label, cv2.CC_STAT_TOP])
            sw = int(seed_stats[seed_label, cv2.CC_STAT_WIDTH])
            sh = int(seed_stats[seed_label, cv2.CC_STAT_HEIGHT])
            seed_area = int(seed_stats[seed_label, cv2.CC_STAT_AREA])
            seed_bbox_area = max(1, sw * sh)
            if seed_area < 64:
                continue
            seed_fill = seed_area / seed_bbox_area
            seed_aspect = max(sw / max(1, sh), sh / max(1, sw))
            if seed_fill < 0.10 or seed_aspect > 7.0 or seed_bbox_area / frame_area > 0.12:
                continue

            sub_seed = seed_labels[sy : sy + sh, sx : sx + sw] == seed_label
            sub_support = support[sy : sy + sh, sx : sx + sw] & sub_seed
            x_cuts = []
            y_cuts = []
            if seed_bbox_area / frame_area >= split_bbox_ratio:
                x_cuts = _valley_centers(
                    sub_seed.sum(axis=0),
                    sub_support.sum(axis=0),
                    band,
                    trough,
                    support_trough,
                    0.03,
                    min_gap,
                    max_cuts,
                )
                y_cuts = _valley_centers(
                    sub_seed.sum(axis=1),
                    sub_support.sum(axis=1),
                    band,
                    trough,
                    support_trough,
                    0.03,
                    min_gap,
                    max_cuts,
                )

            x_edges = [0] + [cut for cut in x_cuts if 0 < cut < sw] + [sw]
            y_edges = [0] + [cut for cut in y_cuts if 0 < cut < sh] + [sh]
            emitted = 0
            for y0_rel, y1_rel in zip(y_edges[:-1], y_edges[1:]):
                for x0_rel, x1_rel in zip(x_edges[:-1], x_edges[1:]):
                    piece = sub_seed[y0_rel:y1_rel, x0_rel:x1_rel]
                    if int(piece.sum()) < 64:
                        continue
                    py, px = np.nonzero(piece)
                    px0 = sx + x0_rel + int(px.min())
                    py0 = sy + y0_rel + int(py.min())
                    px1 = sx + x0_rel + int(px.max()) + 1
                    py1 = sy + y0_rel + int(py.max()) + 1
                    pw = px1 - px0
                    ph = py1 - py0
                    pad = max(4, int(round(max(pw, ph) * pad_fraction)))
                    bx0 = max(0, px0 - pad)
                    by0 = max(0, py0 - pad)
                    bx1 = min(w, px1 + pad)
                    by1 = min(h, py1 + pad)
                    replacement[by0:by1, bx0:bx1] = True
                    emitted += 1

            if emitted == 0:
                pad = max(4, int(round(max(sw, sh) * pad_fraction)))
                replacement[max(0, sy - pad) : min(h, sy + sh + pad), max(0, sx - pad) : min(w, sx + sw + pad)] = True

        kept = int((replacement & comp).sum())
        old = int(comp.sum())
        if kept >= 256 and kept < old * 0.98:
            crop = out[y : y + h, x : x + w]
            crop[comp] = False
            crop[replacement & comp] = True
    return smc.remove_small_components(out, 256)


def anchorbox_seed_grow_replace(pruned, evidence, grow_radius, close_radius=16):
    core = tgt.marker_core(evidence)
    count, labels, stats = smc.cc(pruned)
    out = pruned.copy()
    frame_area = pruned.size
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < 50000 or (w * h) / frame_area < 0.15:
            continue

        comp = labels[y : y + h, x : x + w] == label
        seed = smc.close_bool(core[y : y + h, x : x + w] & comp, close_radius)
        seed_count, seed_labels, seed_stats = smc.cc(seed)
        replacement = np.zeros(comp.shape, bool)
        for seed_label in range(1, seed_count):
            sx = int(seed_stats[seed_label, cv2.CC_STAT_LEFT])
            sy = int(seed_stats[seed_label, cv2.CC_STAT_TOP])
            sw = int(seed_stats[seed_label, cv2.CC_STAT_WIDTH])
            sh = int(seed_stats[seed_label, cv2.CC_STAT_HEIGHT])
            seed_area = int(seed_stats[seed_label, cv2.CC_STAT_AREA])
            seed_bbox_area = max(1, sw * sh)
            if seed_area < 64:
                continue
            seed_fill = seed_area / seed_bbox_area
            seed_aspect = max(sw / max(1, sh), sh / max(1, sw))
            if seed_fill < 0.10 or seed_aspect > 7.0 or seed_bbox_area / frame_area > 0.12:
                continue
            grown = smc.dilate_bool(seed_labels[sy : sy + sh, sx : sx + sw] == seed_label, grow_radius)
            replacement[sy : sy + sh, sx : sx + sw] |= grown

        replacement &= comp
        kept = int(replacement.sum())
        old = int(comp.sum())
        if kept >= 256 and kept < old * 0.98:
            crop = out[y : y + h, x : x + w]
            crop[comp] = False
            crop[replacement] = True
    return smc.remove_small_components(out, 256)


def anchorbox_with_overlap_cuts(
    pruned,
    evidence,
    pad_fraction,
    protect_radius,
    conflict_radius,
    guard_bbox_ratio,
    max_removed_support_density,
):
    core = tgt.marker_core(evidence)
    support = support_mask(evidence, "strict") | support_mask(evidence, "marker")
    count, labels, stats = smc.cc(pruned)
    out = pruned.copy()
    frame_area = pruned.size
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < 50000 or (w * h) / frame_area < 0.15:
            continue

        comp = labels[y : y + h, x : x + w] == label
        seed = smc.close_bool(core[y : y + h, x : x + w] & comp, 16)
        seed_count, _seed_labels, seed_stats = smc.cc(seed)
        boxes = []
        for seed_label in range(1, seed_count):
            sx = int(seed_stats[seed_label, cv2.CC_STAT_LEFT])
            sy = int(seed_stats[seed_label, cv2.CC_STAT_TOP])
            sw = int(seed_stats[seed_label, cv2.CC_STAT_WIDTH])
            sh = int(seed_stats[seed_label, cv2.CC_STAT_HEIGHT])
            seed_area = int(seed_stats[seed_label, cv2.CC_STAT_AREA])
            seed_bbox_area = max(1, sw * sh)
            if seed_area < 64:
                continue
            seed_fill = seed_area / seed_bbox_area
            seed_aspect = max(sw / max(1, sh), sh / max(1, sw))
            if seed_fill < 0.10 or seed_aspect > 7.0 or seed_bbox_area / frame_area > 0.12:
                continue
            pad = max(4, int(round(max(sw, sh) * pad_fraction)))
            boxes.append(
                (
                    max(0, sx - pad),
                    max(0, sy - pad),
                    min(w, sx + sw + pad),
                    min(h, sy + sh + pad),
                )
            )

        if not boxes:
            continue

        parent = list(range(len(boxes)))

        def find(idx):
            while parent[idx] != idx:
                parent[idx] = parent[parent[idx]]
                idx = parent[idx]
            return idx

        def union(a, b):
            ra = find(a)
            rb = find(b)
            if ra != rb:
                parent[rb] = ra

        replacement = np.zeros(comp.shape, bool)
        cover = np.zeros(comp.shape, np.uint16)
        for i, (ax0, ay0, ax1, ay1) in enumerate(boxes):
            replacement[ay0:ay1, ax0:ax1] = True
            cover[ay0:ay1, ax0:ax1] += 1
            for j in range(i + 1, len(boxes)):
                bx0, by0, bx1, by1 = boxes[j]
                if ax0 <= bx1 and bx0 <= ax1 and ay0 <= by1 and by0 <= ay1:
                    union(i, j)

        groups = {}
        for idx in range(len(boxes)):
            groups.setdefault(find(idx), []).append(idx)

        protected = smc.dilate_bool(support[y : y + h, x : x + w], protect_radius) & comp
        conflict = cover > 1
        if conflict_radius:
            conflict = smc.dilate_bool(conflict, conflict_radius)
        for members in groups.values():
            gx0 = min(boxes[idx][0] for idx in members)
            gy0 = min(boxes[idx][1] for idx in members)
            gx1 = max(boxes[idx][2] for idx in members)
            gy1 = max(boxes[idx][3] for idx in members)
            if ((gx1 - gx0) * (gy1 - gy0)) / frame_area < guard_bbox_ratio:
                continue
            group_conflict = np.zeros(comp.shape, bool)
            group_conflict[gy0:gy1, gx0:gx1] = conflict[gy0:gy1, gx0:gx1]
            removable = group_conflict & replacement & comp & ~protected
            removed = int(removable.sum())
            if removed == 0:
                continue
            support_density = int((removable & support[y : y + h, x : x + w]).sum()) / removed
            if support_density > max_removed_support_density:
                continue
            replacement[removable] = False

        replacement &= comp
        kept = int(replacement.sum())
        old = int(comp.sum())
        if kept >= 256 and kept < old * 0.98:
            crop = out[y : y + h, x : x + w]
            crop[comp] = False
            crop[replacement] = True
    return smc.remove_small_components(out, 256)


def chained_guarded_multi_projection(mask, evidence, passes):
    current = safe_projection_mask(mask, evidence)
    for pass_spec in passes:
        current = rule_gated_multi_projection_cut(
            current,
            evidence,
            pass_spec["support_kind"],
            pass_spec["rules"],
            pass_spec["band"],
            pass_spec["trough"],
            pass_spec["support_trough"],
            pass_spec["max_cuts"],
            pass_spec["min_gap"],
            pass_spec["keep"],
            require_split=True,
            max_result_bbox_ratio=pass_spec["max_bbox"],
            regrow_radius=pass_spec.get("regrow", 0),
        )
    return current


def candidate_variants(gray, wanted=None):
    _core, evidence, pruned, anchorbox = anchor.base_pipeline(gray)
    if wanted == "base_pruned":
        yield "base_pruned", pruned
        return
    if wanted == "base_anchorbox":
        yield "base_anchorbox", anchorbox
        return
    anchor_pad_match = None
    emitted_name = wanted
    early_anchor_mode = None
    if wanted is not None:
        import re

        parsed_wanted = wanted
        early_anchor_match = re.fullmatch(
            r"(anchorpad\d+)"
            r"(_pre_rotrect_c2_s130_a4_k74|_pre_rotrectsel_c1_s135_a5_k70|"
            r"_pre_rotrect_c1_s140_a5_k78|_hybridc8c16|_splitseed_b2_t25_g32|"
            r"_splitseed_b2_t45_g24|_seedgrow_r14|_seedgrow_c8_r10|_seedgrow_c8_r12|"
            r"_seedgrow_c12_r10|_seedgrow_c12_r12|_seedgrow_c16_r10|_seedgrow_c20_r10)"
            r"(_rulechain_marker_r1_gentle_then_aggr_rg2.*)",
            wanted,
        )
        if early_anchor_match:
            early_anchor_mode = early_anchor_match.group(2)
            parsed_wanted = early_anchor_match.group(1) + early_anchor_match.group(3)

        anchor_pad_match = re.fullmatch(
            r"anchorpad(\d+)_rulechain_marker_r1_gentle_then_aggr_rg2"
            r"(_prunesoft_a256_md02_sd08)?(_edgeprune_b020_rr8_t2)?"
            r"(_assocstrict_c12_p0_s6_d050_k35_xb04(?:_csd020)?_prunemd040)?"
            r"(_zeronoise_f060_a3_sd040)?(_elongnoise_a20000_ar3_sd040)?"
            r"(_protlane_marker_marker1_b2_r08_k995_m1)?"
            r"(_lane_marker_r18_b2_rm05_k98)?"
            r"(_lane_marker_r16_b2_rm02_k975)?"
            r"(_postlowfill_f55_sd50)?"
            r"(_protopen_r1_pr3_k995_md005)?"
            r"(_protopen_r2_pr4_k990_md010)?"
            r"(_supportbox_marker_c2_l30_p110_k80_t03)?"
            r"(_supportbox_soft_c2_l24_p080_k88_t02)?"
            r"(_trimattach_soft_g12_k970_t01)?"
            r"(_fragregrow_e3_g5_k980_md010)?"
            r"(_fragregrow_e4_g6_k970_md010)?"
            r"(_diagbridge_pr1_a256)?"
            r"(_diagbridge_pr2_a256)?"
            r"(_anchoroverlapcut_pr2_cr1)?"
            r"(_rotrect_c1_s140_a5_k78)?"
            r"(_rotrectsel_c1_s135_a5_k70)?"
            r"(_rotrect_c2_s130_a4_k74)?"
            r"(_shapeprune_a5000_f30_ar25_e160)?"
            r"(_edgesmalldark_a2048_d28_m16)?"
            r"(_framefp_v1)?"
            r"(_isocell_a1024_c60_d20_abs45_rr35)?"
            r"(_edgestripsoft_g8_a4_A10000)?"
            r"(_lowabsring_a515_m10_r12)?"
            r"(_stricthalo_abs6d80_r60_r12)?"
            r"(_softlow_darkring_s50_d05_r12)?"
            r"(_brightedge_g180)?"
            r"(_residualmine_v1)?"
            r"(_lowfillmid_v1)?"
            r"(_thinedge_marker_g4)?"
            r"(_boxydc6close2_v1)?"
            r"(_overmaskdc_g40_a145_v1)?"
            r"(_isonoise_a1024_d20_v1)?"
            r"(_markerbbox_p8_v1)?"
            r"(_localdark_p60_c4_pad35_v1)?"
            r"(_markerbbox2_p12_k65_v1)?"
            r"(_markerbbox2_p18_k70_v1)?"
            r"(_softbox_p04_k70_v1)?"
            r"(_darkbbox_p00_k45_d10_v1)?"
            r"(_darkbbox_p00_k50_d15_v1)?"
            r"(_darkbbox_p00_k55_v1)?"
            r"(_darkbbox_p01_k58_v1)?"
            r"(_darkbbox_p02_k60_v1)?"
            r"(_darkbbox_p04_k65_v1)?"
            r"(_darkbbox_p08_k70_v1)?"
            r"(_darkbboxlarge_p00_k75_d20_a70_v1)?"
            r"(_darkbboxlarge_p02_k80_d20_a70_v1)?"
            r"(_postiso_a512_d15_v1)?"
            r"(_postiso_a1024_d20_v1)?"
            r"(_largegray_p30_c0_p20_k35_96_v1)?"
            r"(_largegray_p30_c3_p20_k35_96_v1)?"
            r"(_largegray_p45_c3_p20_k35_96_v1)?"
            r"(_largegray_p60_c3_p20_k80_96_v1)?"
            r"(_largegraytrim_p60_c3_p20_k80_96_v1)?"
            r"(_largegraytrim_p60_c3_p20_k80_96_s14_v1)?"
            r"(_largegraytrim_p30_c0_p20_k35_96_v1)?"
            r"(_largegray_p55_c4_p25_k45_96_v1)?"
            r"(_darkisland_p18_k55_d18_a70_v1)?"
            r"(_darkisland_p25_k65_d20_a70_v1)?"
            r"(_frametouchdark_p10_c2_k20_pad20_v1)?"
            r"(_frametouchdark_p12_c2_k20_pad25_v1)?"
            r"(_frametouchdark_p18_c2_k25_pad20_v1)?"
            r"(_smalllowstrict_a1024_s06_tb02_abs10_m20_v1)?"
            r"(_smalllowstrict_a1536_s08_tb03_abs12_m22_v1)?"
            r"(_largesquarefill_b12_45_f70_88_a118_add32_v1)?"
            r"(_darkholefill_b12_45_f70_88_a118_h64_20000_g55_s8_v1)?"
            r"(_darkholefill_b12_45_f70_90_a118_h64_20000_g70_s12_v1)?"
            r"(_frametouchdarkpreserve_p12_c2_k20_pad25_pa32_4096_ar12_v1)?"
            r"(_brightslot_a20_1500_s24_g90_150_std8_tr3_v1)?"
            r"(_brightslot_a300_1500_s21_g110_130_std4_tr3_v1)?"
            r"(_brightedgeslot_a300_1500_s24_g110_130_std4_tr3_v1)?"
            r"(_brightexcessclip_a6000_b015_pr4_md02_g145_f18_v1)?"
            r"(_brightexcessclip_a6000_b015_pr8_md005_g180_f08_v1)?"
            r"(_brightexcessclip_a12000_b025_pr8_md005_g190_f06_v1)?"
            r"(_latedarkisland_p18_k70_d18_a70_v1)?"
            r"(_latedarkislandmean70_p18_k70_d18_a70_v1)?"
            r"(_seedboxsplit_a5000_90000_b005_c1_p35_k75_rs015_v1)?"
            r"(_seedboxsplit_a5000_90000_b005_c1_p50_k85_rs010_v1)?"
            r"(_seedboxsplit_a8000_90000_b010_c1_p40_k80_rs010_v1)?"
            r"(_gutterprune_a5000_120000_b005_c1_pr2_s48_g36_o10_md005_f08_v1)?"
            r"(_gutterprune_a5000_120000_b005_c1_pr3_s32_g52_o08_md010_f12_v1)?"
            r"(_supporthull_a8000_140000_b010_p8_k80_md005_t02_v1)?"
            r"(_supporthull_a8000_140000_b010_p16_k82_md005_t02_v1)?"
            r"(_supporthull_a8000_140000_b010_p12_k81_md005_t02_v1)?"
            r"(_scaleprune_ref4_a4096_ar035_dr065_min512_md070_v1)?"
            r"(_scaleprune_ref4_a4096_ar030_dr060_min512_md095_v1)?"
            r"(_scaleprune_ref4_a4096_ar020_dr050_min512_md095_v1)?"
            r"(_scaleprune_ref4_a4096_ar020_dr050_min512_md070_v1)?"
            r"(_lowpctbox_p30_c2_pad10_k55_v1)?"
            r"(_lowpctbox_p35_c2_pad10_k55_v1)?"
            r"(_lowpctbox_p35_c2_pad12_k60_v1)?"
            r"(_lowpctbox_p35_c2_pad10_k55_mean80_v1)?"
            r"(_lowpctbox_p35_c2_pad10_k55_mean70_v1)?"
            r"(_lowpctbox_p35_c2_pad10_k55_mean60_v1)?"
            r"(_postlocaldark_v1)?"
            r"(_brightbig_g180_pr8_md001_f06_v1)?"
            r"(_adaptsplit_mi1_br04_b3_k88_v1)?"
            r"(_adaptsplit_mi1_br04_b3_k88_a12000_v1)?"
            r"(_dimtight_p30_c1_pad08_k50_mean60_v1)?"
            r"(_dimtight_p25_c1_pad08_k48_mean60_v1)?"
            r"(_dimtight_p30_c1_pad06_k50_mean60_v1)?"
            r"(_dimtight_p35_c1_pad08_k55_mean65_v1)?"
            r"(_medholefill_a4096_26000_h1500_f25_v1)?"
            r"(_medholefill_a4096_30000_h2500_f35_v1)?"
            r"(_postlane_marker_b1_m12_k96_rmd005_g24_v1)?"
            r"(_postlane_marker_b2_m14_k94_rmd010_g24_v1)?"
            r"(_supportless_a512_b12_sd002_rd005_r20_v1)?"
            r"(_supportless_a1024_b12_sd001_rd005_r24_v1)?"
            r"(_dimcellcollar_w1_pr1_s10_d15_a6500_14500_f96_ar125_mean50_v1)?"
            r"(_posthull_a12000_220000_b010_p4_k68_md001_t015_v1)?"
            r"(_posthull_a12000_220000_b010_p6_k72_md003_t020_v1)?"
            r"(_posthull_a12000_220000_b010_p8_k76_md005_t030_v1)?"
            r"(_isobrightcluster_f12_main8_c4_l08_a512_m90_b060_v1)?"
            r"(_isobrightcluster_f16_main10_c3_l06_a512_m110_b060_v1)?"
            r"(_isobrightcluster_f12_main8_c4_l08_a512_m90_fill80_b060_v1)?"
            r"(_brightlowfill_a1200_8000_f55_ar16_m135_d60_c85_v1)?"
            r"(_brightlowfill_a1200_8000_f50_ar13_m160_d60_c90_v1)?"
            r"(_compactstrongbbox_sd_p04_k90_v1)?"
            r"(_smallhull_p0_k72_rs10_v1)?"
            r"(_smallhullc30_34_p0_k72_rs10_v1)?"
            r"(_smallhullc30_34_p1_k72_rs10_v1)?"
            r"(_smallhullc30_34_adapt_p0p1_v1)?"
            r"(_limlane_b2_mr16_a50000_rm512_v1)?"
            r"(_dimperim_b1_pr1_d8_k985_mr005_v1)?"
            r"(_dimperim_b1_pr1_d12_k990_mr001_v1)?"
            r"(_dimperimwide_b1_pr1_d12_k985_mr005_v1)?"
            r"(_elongbbox_p03_k75_m220_a32_f65_rd15_v1)?"
            r"(_elongbbox_p00_k72_m220_a32_f65_rd15_v1)?"
            r"(_hullbrightlobe_p2_d12_k96_rd01_mr03_v1)?"
            r"(_hullbrightlobe_p4_d10_k97_rd01_mr05_v1)?"
            r"(_lateholefill_a512_50000_h5000_f12_ar22_v1)?",
            parsed_wanted,
        )
    if anchor_pad_match:
        pad_fraction = int(anchor_pad_match.group(1)) / 100.0
        if early_anchor_mode == "_hybridc8c16":
            tuned_anchorbox = anchorbox_hybrid_close_seed(pruned, evidence, pad_fraction)
        elif early_anchor_mode == "_splitseed_b2_t25_g32":
            tuned_anchorbox = anchorbox_split_large_seed_boxes(
                pruned,
                evidence,
                pad_fraction,
                split_bbox_ratio=0.035,
                band=2,
                trough=0.25,
                support_trough=0.30,
                min_gap=32,
                max_cuts=3,
            )
        elif early_anchor_mode == "_splitseed_b2_t45_g24":
            tuned_anchorbox = anchorbox_split_large_seed_boxes(
                pruned,
                evidence,
                pad_fraction,
                split_bbox_ratio=0.015,
                band=2,
                trough=0.45,
                support_trough=0.50,
                min_gap=24,
                max_cuts=4,
            )
        elif early_anchor_mode == "_seedgrow_r14":
            tuned_anchorbox = anchorbox_seed_grow_replace(pruned, evidence, grow_radius=14)
        elif early_anchor_mode == "_seedgrow_c8_r10":
            tuned_anchorbox = anchorbox_seed_grow_replace(pruned, evidence, grow_radius=10, close_radius=8)
        elif early_anchor_mode == "_seedgrow_c8_r12":
            tuned_anchorbox = anchorbox_seed_grow_replace(pruned, evidence, grow_radius=12, close_radius=8)
        elif early_anchor_mode == "_seedgrow_c12_r10":
            tuned_anchorbox = anchorbox_seed_grow_replace(pruned, evidence, grow_radius=10, close_radius=12)
        elif early_anchor_mode == "_seedgrow_c12_r12":
            tuned_anchorbox = anchorbox_seed_grow_replace(pruned, evidence, grow_radius=12, close_radius=12)
        elif early_anchor_mode == "_seedgrow_c16_r10":
            tuned_anchorbox = anchorbox_seed_grow_replace(pruned, evidence, grow_radius=10, close_radius=16)
        elif early_anchor_mode == "_seedgrow_c20_r10":
            tuned_anchorbox = anchorbox_seed_grow_replace(pruned, evidence, grow_radius=10, close_radius=20)
        elif anchor_pad_match.group(20):
            tuned_anchorbox = anchorbox_with_overlap_cuts(
                pruned,
                evidence,
                pad_fraction,
                protect_radius=2,
                conflict_radius=1,
                guard_bbox_ratio=0.030,
                max_removed_support_density=0.08,
            )
        else:
            tuned_anchorbox = anchorbox_with_pad(pruned, evidence, pad_fraction)
        if early_anchor_mode == "_pre_rotrect_c2_s130_a4_k74":
            tuned_anchorbox = rotated_support_rect_rebuild(
                tuned_anchorbox,
                evidence,
                close_radius=2,
                scale=1.30,
                add_pad=4,
                min_keep_fraction=0.74,
                min_trim_fraction=0.02,
                selected_only=False,
            )
        if early_anchor_mode == "_pre_rotrectsel_c1_s135_a5_k70":
            tuned_anchorbox = rotated_support_rect_rebuild(
                tuned_anchorbox,
                evidence,
                close_radius=1,
                scale=1.35,
                add_pad=5,
                min_keep_fraction=0.70,
                min_trim_fraction=0.02,
                selected_only=True,
            )
        if early_anchor_mode == "_pre_rotrect_c1_s140_a5_k78":
            tuned_anchorbox = rotated_support_rect_rebuild(
                tuned_anchorbox,
                evidence,
                close_radius=1,
                scale=1.40,
                add_pad=5,
                min_keep_fraction=0.78,
                min_trim_fraction=0.02,
                selected_only=False,
            )
        passes = [
            {
                "support_kind": "marker",
                "rules": ("r1",),
                "band": 7,
                "trough": 0.52,
                "support_trough": 0.72,
                "max_cuts": 16,
                "min_gap": 18,
                "keep": 0.60,
                "max_bbox": 0.10,
            },
            {
                "support_kind": "marker",
                "rules": ("r1",),
                "band": 8,
                "trough": 0.60,
                "support_trough": 0.80,
                "max_cuts": 18,
                "min_gap": 18,
                "keep": 0.54,
                "max_bbox": 0.08,
                "regrow": 2,
            },
        ]
        candidate = chained_guarded_multi_projection(tuned_anchorbox, evidence, passes)
        if anchor_pad_match.group(2):
            candidate = low_support_component_prune(
                candidate,
                evidence,
                "soft",
                min_area=256,
                min_bbox_ratio=0.0,
                min_marker_density=0.02,
                min_support_density=0.08,
            )
        if anchor_pad_match.group(3):
            candidate = edge_touch_rowrun_prune(
                candidate,
                min_bbox_ratio=0.020,
                min_row_runs_per_kpx=8.0,
                min_touches=2,
            )
        if anchor_pad_match.group(4):
            candidate = cell_island_assoc_filter(
                candidate,
                evidence,
                support_kind="strict",
                cell=12,
                pad_cells=0,
                min_support_px=6,
                min_active_density=0.050,
                min_area=8000,
                min_bbox_ratio=0.015,
                min_keep_fraction=0.35,
                min_trim_fraction=0.020,
                max_group_bbox_ratio=0.04,
                enabled_rules=("r1", "r2", "r3", "r4", "r5"),
                min_component_support_density=0.20
                if "_csd020_" in anchor_pad_match.group(4)
                else 0.0,
            )
            candidate = low_support_component_prune(
                candidate,
                evidence,
                "soft",
                min_area=256,
                min_bbox_ratio=0.0,
                min_marker_density=0.040,
                min_support_density=0.14,
            )
        if anchor_pad_match.group(5):
            candidate = low_fill_strict_noise_prune(
                candidate,
                evidence,
                min_area=256,
                max_fill=0.60,
                max_aspect=3.0,
                max_strict_density=0.40,
            )
        if anchor_pad_match.group(6):
            candidate = elongated_low_strict_noise_prune(
                candidate,
                evidence,
                min_area=20000,
                min_aspect=3.0,
                max_strict_density=0.40,
            )
        if anchor_pad_match.group(7):
            candidate = protected_low_support_lane_split(
                candidate,
                evidence,
                lane_support_kind="marker",
                protect_support_kind="marker",
                protect_radius=1,
                band=2,
                max_support_ratio=0.08,
                min_keep_fraction=0.995,
                max_removed_marker_density=0.0005,
                max_cuts=1,
                min_gap=48,
                min_area=8000,
                min_bbox_ratio=0.015,
            )
        if anchor_pad_match.group(8):
            candidate = guarded_marker_lane_split(
                candidate,
                evidence,
                band=2,
                max_marker_ratio=0.18,
                min_keep_fraction=0.98,
                max_removed_marker_density=0.05,
                max_cuts_per_axis=4,
                min_gap=36,
                min_area=8000,
                min_bbox_ratio=0.015,
            )
        if anchor_pad_match.group(9):
            candidate = guarded_marker_lane_split(
                candidate,
                evidence,
                band=2,
                max_marker_ratio=0.16,
                min_keep_fraction=0.975,
                max_removed_marker_density=0.02,
                max_cuts_per_axis=4,
                min_gap=36,
                min_area=8000,
                min_bbox_ratio=0.015,
            )
        if anchor_pad_match.group(10):
            candidate = low_fill_strict_noise_prune(
                candidate,
                evidence,
                min_area=256,
                max_fill=0.55,
                max_aspect=3.0,
                max_strict_density=0.50,
            )
        if anchor_pad_match.group(11):
            candidate = protected_component_open(
                candidate,
                evidence,
                enabled_rules=("r1", "r2", "r3", "r4", "r5"),
                radius=1,
                protect_radius=3,
                min_keep_fraction=0.995,
                max_removed_marker_density=0.005,
            )
        if anchor_pad_match.group(12):
            candidate = protected_component_open(
                candidate,
                evidence,
                enabled_rules=("r1", "r2", "r3", "r4", "r5"),
                radius=2,
                protect_radius=4,
                min_keep_fraction=0.990,
                max_removed_marker_density=0.010,
            )
        if anchor_pad_match.group(13):
            candidate = suspicious_support_box_replace(
                candidate,
                evidence,
                support_kind="marker",
                enabled_rules=("r1", "r2", "r3", "r4", "r5"),
                close_radius=2,
                link=30,
                pad_fraction=1.10,
                min_keep_fraction=0.80,
                min_trim_fraction=0.03,
            )
        if anchor_pad_match.group(14):
            candidate = suspicious_support_box_replace(
                candidate,
                evidence,
                support_kind="soft",
                enabled_rules=("r1", "r2", "r3", "r4", "r5"),
                close_radius=2,
                link=24,
                pad_fraction=0.80,
                min_keep_fraction=0.88,
                min_trim_fraction=0.02,
            )
        if anchor_pad_match.group(15):
            candidate = support_distance_clamp(
                candidate,
                evidence,
                support_kind="soft",
                grow=12,
                min_area=8000,
                min_bbox_ratio=0.015,
                min_keep_fraction=0.970,
                min_trim_fraction=0.01,
            )
        if anchor_pad_match.group(16):
            candidate = fragment_unique_regrow(
                candidate,
                evidence,
                enabled_rules=("r1", "r2", "r3", "r4", "r5"),
                erode_radius=3,
                regrow_radius=5,
                protect_radius=3,
                min_keep_fraction=0.980,
                max_removed_marker_density=0.010,
            )
        if anchor_pad_match.group(17):
            candidate = fragment_unique_regrow(
                candidate,
                evidence,
                enabled_rules=("r1", "r2", "r3", "r4", "r5"),
                erode_radius=4,
                regrow_radius=6,
                protect_radius=3,
                min_keep_fraction=0.970,
                max_removed_marker_density=0.010,
            )
        if anchor_pad_match.group(18):
            candidate = marker_protected_diagonal_bridge_prune(
                candidate,
                evidence,
                protect_radius=1,
                min_component_area=256,
            )
        if anchor_pad_match.group(19):
            candidate = marker_protected_diagonal_bridge_prune(
                candidate,
                evidence,
                protect_radius=2,
                min_component_area=256,
            )
        if anchor_pad_match.group(21):
            candidate = rotated_support_rect_rebuild(
                candidate,
                evidence,
                close_radius=1,
                scale=1.40,
                add_pad=5,
                min_keep_fraction=0.78,
                min_trim_fraction=0.02,
                selected_only=False,
            )
        if anchor_pad_match.group(22):
            candidate = rotated_support_rect_rebuild(
                candidate,
                evidence,
                close_radius=1,
                scale=1.35,
                add_pad=5,
                min_keep_fraction=0.70,
                min_trim_fraction=0.02,
                selected_only=True,
            )
        if anchor_pad_match.group(23):
            candidate = rotated_support_rect_rebuild(
                candidate,
                evidence,
                close_radius=2,
                scale=1.30,
                add_pad=4,
                min_keep_fraction=0.74,
                min_trim_fraction=0.02,
                selected_only=False,
            )
        if anchor_pad_match.group(24):
            candidate = low_fill_elongated_shape_prune(
                candidate,
                min_area=5000,
                max_fill=0.30,
                min_aspect=2.50,
                min_extent=160,
            )
        if anchor_pad_match.group(25):
            candidate = edge_small_low_dark_prune(
                candidate,
                evidence["dark"],
                max_area=2048,
                max_dark_density=0.28,
                edge_margin=16,
            )
        if anchor_pad_match.group(26):
            candidate = frame_false_positive_prune(candidate, evidence)
        if anchor_pad_match.group(27):
            candidate = isolated_cell_noise_prune(
                candidate,
                evidence,
                max_area=1024,
                max_bbox_ratio=0.0020,
                min_cell_density=0.60,
                max_dark_density=0.20,
                min_abs_density=0.45,
                min_row_runs_per_kpx=35.0,
            )
        if anchor_pad_match.group(28):
            candidate = edge_strip_support_clamp(
                candidate,
                evidence,
                support_kind="soft",
                grow_radius=8,
                max_area=10000,
                min_aspect=4.0,
                min_trim_fraction=0.08,
                min_keep_fraction=0.18,
                max_bbox_ratio=0.035,
                max_row_runs_per_kpx=20.0,
            )
        if anchor_pad_match.group(29):
            candidate = low_abs_marker_ring_noise_prune(
                candidate,
                evidence,
                max_abs_density=0.514893,
                min_marker_ring_density=0.10,
                ring_radius=12,
            )
        if anchor_pad_match.group(30):
            candidate = low_abs_strict_halo_noise_prune(
                candidate,
                evidence,
                max_abs6_density=0.80,
                min_strict_ring_density=0.60,
                ring_radius=12,
            )
        if anchor_pad_match.group(31):
            candidate = low_soft_dark_ring_noise_prune(
                candidate,
                evidence,
                max_soft_density=0.50,
                min_dark_ring_density=0.05,
                ring_radius=12,
            )
        if anchor_pad_match.group(32):
            candidate = bright_edge_noise_prune(candidate, gray, min_gray_mean=180.0)
        if anchor_pad_match.group(33):
            candidate = mined_residual_noise_prune(candidate, evidence, gray)
        if anchor_pad_match.group(34):
            candidate = low_fill_mid_aspect_noise_prune(candidate)
        if anchor_pad_match.group(35):
            candidate = thin_edge_strip_marker_clamp(candidate, evidence)
        if anchor_pad_match.group(36):
            candidate = boxy_darkcell_close_clamp(candidate, evidence, gray)
        if anchor_pad_match.group(37):
            candidate = overmask_darkcell_close_clamp(candidate, evidence, gray)
        if anchor_pad_match.group(38):
            candidate = isolated_candidate_noise_prune(candidate, evidence, min_area=1024, distance_scale=2.0)
        if anchor_pad_match.group(39):
            candidate = medium_marker_bbox_trim(candidate, evidence)
        if anchor_pad_match.group(40):
            candidate = local_dark_seed_box_rebuild(candidate, gray)
        if anchor_pad_match.group(41):
            candidate = medium_marker_bbox_trim_param(candidate, evidence, pad_fraction=0.12, min_keep_fraction=0.65)
        if anchor_pad_match.group(42):
            candidate = medium_marker_bbox_trim_param(candidate, evidence, pad_fraction=0.18, min_keep_fraction=0.70)
        if anchor_pad_match.group(43):
            candidate = soft_support_island_box_split(candidate, evidence)
        if anchor_pad_match.group(44):
            candidate = medium_evidence_bbox_trim(
                candidate,
                evidence,
                support_key="dark",
                pad_fraction=0.00,
                min_keep_fraction=0.45,
                min_support_density=0.10,
            )
        if anchor_pad_match.group(45):
            candidate = medium_evidence_bbox_trim(
                candidate,
                evidence,
                support_key="dark",
                pad_fraction=0.00,
                min_keep_fraction=0.50,
                min_support_density=0.15,
            )
        if anchor_pad_match.group(46):
            candidate = medium_evidence_bbox_trim(
                candidate,
                evidence,
                support_key="dark",
                pad_fraction=0.00,
                min_keep_fraction=0.55,
                min_support_density=0.22,
            )
        if anchor_pad_match.group(47):
            candidate = medium_evidence_bbox_trim(
                candidate,
                evidence,
                support_key="dark",
                pad_fraction=0.01,
                min_keep_fraction=0.58,
                min_support_density=0.22,
            )
        if anchor_pad_match.group(48):
            candidate = medium_evidence_bbox_trim(
                candidate,
                evidence,
                support_key="dark",
                pad_fraction=0.02,
                min_keep_fraction=0.60,
                min_support_density=0.22,
            )
        if anchor_pad_match.group(49):
            candidate = medium_evidence_bbox_trim(
                candidate,
                evidence,
                support_key="dark",
                pad_fraction=0.04,
                min_keep_fraction=0.65,
                min_support_density=0.22,
            )
        if anchor_pad_match.group(50):
            candidate = medium_evidence_bbox_trim(
                candidate,
                evidence,
                support_key="dark",
                pad_fraction=0.08,
                min_keep_fraction=0.70,
                min_support_density=0.22,
            )
        if anchor_pad_match.group(51):
            candidate = medium_evidence_bbox_trim(
                candidate,
                evidence,
                support_key="dark",
                pad_fraction=0.00,
                min_keep_fraction=0.75,
                min_support_density=0.20,
                min_area=30000,
                max_area=70000,
                max_bbox_ratio=0.090,
                min_fill=0.45,
                max_aspect=2.80,
            )
        if anchor_pad_match.group(52):
            candidate = medium_evidence_bbox_trim(
                candidate,
                evidence,
                support_key="dark",
                pad_fraction=0.02,
                min_keep_fraction=0.80,
                min_support_density=0.20,
                min_area=30000,
                max_area=70000,
                max_bbox_ratio=0.090,
                min_fill=0.45,
                max_aspect=2.80,
            )
        if anchor_pad_match.group(53):
            candidate = isolated_candidate_noise_prune(candidate, evidence, min_area=512, distance_scale=1.5)
        if anchor_pad_match.group(54):
            candidate = isolated_candidate_noise_prune(candidate, evidence, min_area=1024, distance_scale=2.0)
        if anchor_pad_match.group(55):
            candidate = large_gray_seed_box_split(
                candidate,
                gray,
                percentile=30,
                close_radius=0,
                pad_fraction=0.20,
                min_keep_fraction=0.35,
                max_keep_fraction=0.96,
            )
        if anchor_pad_match.group(56):
            candidate = large_gray_seed_box_split(
                candidate,
                gray,
                percentile=30,
                close_radius=3,
                pad_fraction=0.20,
                min_keep_fraction=0.35,
                max_keep_fraction=0.96,
            )
        if anchor_pad_match.group(57):
            candidate = large_gray_seed_box_split(
                candidate,
                gray,
                percentile=45,
                close_radius=3,
                pad_fraction=0.20,
                min_keep_fraction=0.35,
                max_keep_fraction=0.96,
            )
        if anchor_pad_match.group(58):
            candidate = large_gray_seed_box_split(
                candidate,
                gray,
                percentile=60,
                close_radius=3,
                pad_fraction=0.20,
                min_keep_fraction=0.80,
                max_keep_fraction=0.96,
            )
        if anchor_pad_match.group(59):
            candidate = large_gray_seed_box_split(
                candidate,
                gray,
                percentile=60,
                close_radius=3,
                pad_fraction=0.20,
                min_keep_fraction=0.80,
                max_keep_fraction=0.96,
                require_component_increase=False,
            )
        if anchor_pad_match.group(62):
            candidate = large_gray_seed_box_split(
                candidate,
                gray,
                percentile=60,
                close_radius=3,
                pad_fraction=0.20,
                min_keep_fraction=0.80,
                max_keep_fraction=0.96,
                require_component_increase=False,
                max_seed_bbox_ratio=0.14,
            )
        if anchor_pad_match.group(61):
            candidate = large_gray_seed_box_split(
                candidate,
                gray,
                percentile=30,
                close_radius=0,
                pad_fraction=0.20,
                min_keep_fraction=0.35,
                max_keep_fraction=0.96,
                require_component_increase=False,
            )
        if anchor_pad_match.group(60):
            candidate = large_gray_seed_box_split(
                candidate,
                gray,
                percentile=55,
                close_radius=4,
                pad_fraction=0.25,
                min_keep_fraction=0.45,
                max_keep_fraction=0.96,
            )
        if anchor_pad_match.group(63):
            candidate = evidence_island_box_rebuild(
                candidate,
                evidence,
                support_key="dark",
                min_area=1000,
                max_area=70000,
                max_bbox_ratio=0.090,
                min_support_density=0.18,
                pad_fraction=0.18,
                min_keep_fraction=0.55,
                max_keep_fraction=0.985,
                min_seed_area=48,
                close_radius=0,
            )
        if anchor_pad_match.group(64):
            candidate = evidence_island_box_rebuild(
                candidate,
                evidence,
                support_key="dark",
                min_area=1000,
                max_area=70000,
                max_bbox_ratio=0.090,
                min_support_density=0.20,
                pad_fraction=0.25,
                min_keep_fraction=0.65,
                max_keep_fraction=0.990,
                min_seed_area=64,
                close_radius=1,
            )
        if anchor_pad_match.group(65):
            candidate = frame_touch_dark_seed_box_rebuild(
                candidate,
                gray,
                percentile=10,
                close_radius=2,
                pad_fraction=0.20,
                min_keep_fraction=0.20,
                max_keep_fraction=0.90,
            )
        if anchor_pad_match.group(66):
            candidate = frame_touch_dark_seed_box_rebuild(
                candidate,
                gray,
                percentile=12,
                close_radius=2,
                pad_fraction=0.25,
                min_keep_fraction=0.20,
                max_keep_fraction=0.90,
            )
        if anchor_pad_match.group(67):
            candidate = frame_touch_dark_seed_box_rebuild(
                candidate,
                gray,
                percentile=18,
                close_radius=2,
                pad_fraction=0.20,
                min_keep_fraction=0.25,
                max_keep_fraction=0.92,
            )
        if anchor_pad_match.group(68):
            candidate = small_low_strict_band_noise_prune(
                candidate,
                evidence,
                max_area=1024,
                max_strict_density=0.06,
                max_tb9_density=0.02,
                max_abs6_density=0.10,
                max_marker_density=0.20,
            )
        if anchor_pad_match.group(69):
            candidate = small_low_strict_band_noise_prune(
                candidate,
                evidence,
                max_area=1536,
                max_strict_density=0.08,
                max_tb9_density=0.03,
                max_abs6_density=0.12,
                max_marker_density=0.22,
            )
        if anchor_pad_match.group(70):
            candidate = large_near_square_bbox_fill(
                candidate,
                min_bbox_ratio=0.12,
                max_bbox_ratio=0.45,
                min_fill=0.70,
                max_fill=0.88,
                max_aspect=1.18,
                max_added_fraction=0.32,
            )
        if anchor_pad_match.group(71):
            candidate = large_near_square_dark_hole_fill(
                candidate,
                gray,
                min_bbox_ratio=0.12,
                max_bbox_ratio=0.45,
                min_fill=0.70,
                max_fill=0.88,
                max_aspect=1.18,
                min_hole_area=64,
                max_hole_area=20000,
                max_gray_mean=55.0,
                max_gray_std=8.0,
            )
        if anchor_pad_match.group(72):
            candidate = large_near_square_dark_hole_fill(
                candidate,
                gray,
                min_bbox_ratio=0.12,
                max_bbox_ratio=0.45,
                min_fill=0.70,
                max_fill=0.90,
                max_aspect=1.18,
                min_hole_area=64,
                max_hole_area=20000,
                max_gray_mean=70.0,
                max_gray_std=12.0,
            )
        if anchor_pad_match.group(73):
            candidate = frame_touch_dark_seed_box_rebuild_preserve_strict(
                candidate,
                gray,
                evidence,
                percentile=12,
                close_radius=2,
                pad_fraction=0.25,
                min_keep_fraction=0.20,
                max_keep_fraction=0.90,
                min_preserve_area=32,
                max_preserve_area=4096,
                max_preserve_aspect=12.0,
            )
        if anchor_pad_match.group(74):
            candidate = narrow_bright_slot_fill(
                candidate,
                gray,
                evidence,
                min_area=20,
                max_area=1500,
                max_short_side=24,
                max_gray_std=8.0,
                min_gray_mean=90,
                max_gray_mean=150,
                touch_radius=3,
            )
        if anchor_pad_match.group(75):
            candidate = narrow_bright_slot_fill(
                candidate,
                gray,
                evidence,
                min_area=300,
                max_area=1500,
                max_short_side=21,
                max_gray_std=4.0,
                min_gray_mean=110,
                max_gray_mean=130,
                touch_radius=3,
            )
        if anchor_pad_match.group(76):
            candidate = narrow_bright_slot_fill(
                candidate,
                gray,
                evidence,
                min_area=300,
                max_area=1500,
                max_short_side=24,
                max_gray_std=4.0,
                min_gray_mean=110,
                max_gray_mean=130,
                touch_radius=3,
                require_frame_touch=True,
            )
        if anchor_pad_match.group(77):
            candidate = bright_excess_protrusion_prune(
                candidate,
                gray,
                evidence,
                min_area=6000,
                min_bbox_ratio=0.015,
                protect_radius=4,
                max_removed_marker_density=0.02,
                min_removed_gray_mean=145,
                max_removed_fraction=0.18,
            )
        if anchor_pad_match.group(78):
            candidate = bright_excess_protrusion_prune(
                candidate,
                gray,
                evidence,
                min_area=6000,
                min_bbox_ratio=0.015,
                protect_radius=8,
                max_removed_marker_density=0.005,
                min_removed_gray_mean=180,
                max_removed_fraction=0.08,
            )
        if anchor_pad_match.group(79):
            candidate = bright_excess_protrusion_prune(
                candidate,
                gray,
                evidence,
                min_area=12000,
                min_bbox_ratio=0.025,
                protect_radius=8,
                max_removed_marker_density=0.005,
                min_removed_gray_mean=190,
                max_removed_fraction=0.06,
            )
        if anchor_pad_match.group(80):
            candidate = evidence_island_box_rebuild(
                candidate,
                evidence,
                support_key="dark",
                min_area=1000,
                max_area=70000,
                max_bbox_ratio=0.090,
                min_support_density=0.18,
                pad_fraction=0.18,
                min_keep_fraction=0.70,
                max_keep_fraction=0.985,
                min_seed_area=48,
                close_radius=0,
            )
        if anchor_pad_match.group(81):
            candidate = evidence_island_box_rebuild(
                candidate,
                evidence,
                support_key="dark",
                min_area=1000,
                max_area=70000,
                max_bbox_ratio=0.090,
                min_support_density=0.18,
                pad_fraction=0.18,
                min_keep_fraction=0.70,
                max_keep_fraction=0.985,
                min_seed_area=48,
                close_radius=0,
                gray=gray,
                max_component_gray_mean=70.0,
            )
        if anchor_pad_match.group(82):
            candidate = protected_seed_box_split(
                candidate,
                evidence,
                min_area=5000,
                max_area=90000,
                min_bbox_ratio=0.005,
                close_radius=1,
                pad_fraction=0.35,
                min_keep_fraction=0.75,
                max_keep_fraction=0.985,
                max_removed_support_density=0.15,
            )
        if anchor_pad_match.group(83):
            candidate = protected_seed_box_split(
                candidate,
                evidence,
                min_area=5000,
                max_area=90000,
                min_bbox_ratio=0.005,
                close_radius=1,
                pad_fraction=0.50,
                min_keep_fraction=0.85,
                max_keep_fraction=0.990,
                max_removed_support_density=0.10,
            )
        if anchor_pad_match.group(84):
            candidate = protected_seed_box_split(
                candidate,
                evidence,
                min_area=8000,
                max_area=90000,
                min_bbox_ratio=0.010,
                close_radius=1,
                pad_fraction=0.40,
                min_keep_fraction=0.80,
                max_keep_fraction=0.985,
                max_removed_support_density=0.10,
            )
        if anchor_pad_match.group(85):
            candidate = protected_seed_gutter_prune(
                candidate,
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
        if anchor_pad_match.group(86):
            candidate = protected_seed_gutter_prune(
                candidate,
                evidence,
                min_area=5000,
                max_area=120000,
                min_bbox_ratio=0.005,
                close_radius=1,
                protect_radius=3,
                min_seed_area=32,
                max_gap=52,
                min_overlap=8,
                max_removed_support_density=0.010,
                max_removed_fraction=0.12,
            )
        if anchor_pad_match.group(87):
            candidate = protected_support_hull_prune(
                candidate,
                evidence,
                min_area=8000,
                max_area=140000,
                min_bbox_ratio=0.010,
                hull_pad=8,
                min_keep_fraction=0.80,
                max_removed_support_density=0.005,
                min_trim_fraction=0.02,
            )
        if anchor_pad_match.group(88):
            candidate = protected_support_hull_prune(
                candidate,
                evidence,
                min_area=8000,
                max_area=140000,
                min_bbox_ratio=0.010,
                hull_pad=16,
                min_keep_fraction=0.82,
                max_removed_support_density=0.005,
                min_trim_fraction=0.02,
            )
        if anchor_pad_match.group(89):
            candidate = protected_support_hull_prune(
                candidate,
                evidence,
                min_area=8000,
                max_area=140000,
                min_bbox_ratio=0.010,
                hull_pad=12,
                min_keep_fraction=0.81,
                max_removed_support_density=0.005,
                min_trim_fraction=0.02,
            )
        if anchor_pad_match.group(90):
            candidate = scale_adaptive_small_island_prune(
                candidate,
                evidence,
                min_ref_components=4,
                ref_min_area=4096,
                max_area_ratio=0.35,
                max_dim_ratio=0.65,
                min_remove_area=512,
                max_removed_support_density=0.70,
                keep_frame_touch=True,
            )
        if anchor_pad_match.group(91):
            candidate = scale_adaptive_small_island_prune(
                candidate,
                evidence,
                min_ref_components=4,
                ref_min_area=4096,
                max_area_ratio=0.30,
                max_dim_ratio=0.60,
                min_remove_area=512,
                max_removed_support_density=0.95,
                keep_frame_touch=True,
            )
        if anchor_pad_match.group(92):
            candidate = scale_adaptive_small_island_prune(
                candidate,
                evidence,
                min_ref_components=4,
                ref_min_area=4096,
                max_area_ratio=0.20,
                max_dim_ratio=0.50,
                min_remove_area=512,
                max_removed_support_density=0.95,
                keep_frame_touch=True,
            )
        if anchor_pad_match.group(93):
            candidate = scale_adaptive_small_island_prune(
                candidate,
                evidence,
                min_ref_components=4,
                ref_min_area=4096,
                max_area_ratio=0.20,
                max_dim_ratio=0.50,
                min_remove_area=512,
                max_removed_support_density=0.70,
                keep_frame_touch=True,
            )
        if anchor_pad_match.group(94):
            candidate = low_percentile_component_box_trim(
                candidate,
                gray,
                percentile=30,
                close_radius=2,
                pad_fraction=0.10,
                min_keep_fraction=0.55,
                max_keep_fraction=0.995,
            )
        if anchor_pad_match.group(95):
            candidate = low_percentile_component_box_trim(
                candidate,
                gray,
                percentile=35,
                close_radius=2,
                pad_fraction=0.10,
                min_keep_fraction=0.55,
                max_keep_fraction=0.995,
            )
        if anchor_pad_match.group(96):
            candidate = low_percentile_component_box_trim(
                candidate,
                gray,
                percentile=35,
                close_radius=2,
                pad_fraction=0.12,
                min_keep_fraction=0.60,
                max_keep_fraction=0.995,
            )
        if anchor_pad_match.group(97):
            candidate = low_percentile_component_box_trim(
                candidate,
                gray,
                percentile=35,
                close_radius=2,
                pad_fraction=0.10,
                min_keep_fraction=0.55,
                max_keep_fraction=0.995,
                max_component_mean=80.0,
            )
        if anchor_pad_match.group(98):
            candidate = low_percentile_component_box_trim(
                candidate,
                gray,
                percentile=35,
                close_radius=2,
                pad_fraction=0.10,
                min_keep_fraction=0.55,
                max_keep_fraction=0.995,
                max_component_mean=70.0,
            )
        if anchor_pad_match.group(99):
            candidate = low_percentile_component_box_trim(
                candidate,
                gray,
                percentile=35,
                close_radius=2,
                pad_fraction=0.10,
                min_keep_fraction=0.55,
                max_keep_fraction=0.995,
                max_component_mean=60.0,
            )
        if anchor_pad_match.group(100):
            candidate = local_dark_seed_box_rebuild(candidate, gray)
        if anchor_pad_match.group(101):
            candidate = bright_excess_protrusion_prune(
                candidate,
                gray,
                evidence,
                min_area=12000,
                min_bbox_ratio=0.020,
                protect_radius=8,
                max_removed_marker_density=0.001,
                min_removed_gray_mean=180,
                max_removed_fraction=0.06,
            )
        if anchor_pad_match.group(102):
            candidate = adaptive_single_island_size_split(
                candidate,
                evidence,
                min_ref_components=8,
                min_split_area=0,
                min_area_scale=1.8,
                band=3,
                min_keep_fraction=0.88,
                max_cuts_per_axis=3,
                max_marker_islands=1,
                max_bbox_ratio=0.04,
            )
        if anchor_pad_match.group(103):
            candidate = adaptive_single_island_size_split(
                candidate,
                evidence,
                min_ref_components=8,
                min_split_area=12000,
                min_area_scale=1.8,
                band=3,
                min_keep_fraction=0.88,
                max_cuts_per_axis=3,
                max_marker_islands=1,
                max_bbox_ratio=0.04,
            )
        if anchor_pad_match.group(104):
            candidate = low_percentile_component_box_trim(
                candidate,
                gray,
                percentile=30,
                close_radius=1,
                pad_fraction=0.08,
                min_keep_fraction=0.50,
                max_keep_fraction=0.990,
                max_component_mean=60.0,
            )
        if anchor_pad_match.group(105):
            candidate = low_percentile_component_box_trim(
                candidate,
                gray,
                percentile=25,
                close_radius=1,
                pad_fraction=0.08,
                min_keep_fraction=0.48,
                max_keep_fraction=0.990,
                max_component_mean=60.0,
            )
        if anchor_pad_match.group(106):
            candidate = low_percentile_component_box_trim(
                candidate,
                gray,
                percentile=30,
                close_radius=1,
                pad_fraction=0.06,
                min_keep_fraction=0.50,
                max_keep_fraction=0.990,
                max_component_mean=60.0,
            )
        if anchor_pad_match.group(107):
            candidate = low_percentile_component_box_trim(
                candidate,
                gray,
                percentile=35,
                close_radius=1,
                pad_fraction=0.08,
                min_keep_fraction=0.55,
                max_keep_fraction=0.990,
                max_component_mean=65.0,
            )
        if anchor_pad_match.group(108):
            candidate = medium_component_hole_fill(
                candidate,
                min_area=4096,
                max_area=26000,
                max_bbox_ratio=0.035,
                min_fill=0.55,
                max_aspect=2.20,
                max_hole_area=1500,
                max_added_fraction=0.25,
            )
        if anchor_pad_match.group(109):
            candidate = medium_component_hole_fill(
                candidate,
                min_area=4096,
                max_area=30000,
                max_bbox_ratio=0.045,
                min_fill=0.45,
                max_aspect=2.60,
                max_hole_area=2500,
                max_added_fraction=0.35,
            )
        if anchor_pad_match.group(110):
            candidate = guarded_marker_lane_split(
                candidate,
                evidence,
                band=1,
                max_marker_ratio=0.12,
                min_keep_fraction=0.96,
                max_removed_marker_density=0.005,
                max_cuts_per_axis=6,
                min_gap=24,
                min_area=4096,
                min_bbox_ratio=0.004,
            )
        if anchor_pad_match.group(111):
            candidate = guarded_marker_lane_split(
                candidate,
                evidence,
                band=2,
                max_marker_ratio=0.14,
                min_keep_fraction=0.94,
                max_removed_marker_density=0.010,
                max_cuts_per_axis=6,
                min_gap=24,
                min_area=4096,
                min_bbox_ratio=0.004,
            )
        if anchor_pad_match.group(112):
            candidate = supportless_component_prune(
                candidate,
                evidence,
                min_area=512,
                max_bbox_ratio=0.12,
                max_support_density=0.02,
                ring_radius=20,
                max_ring_support_density=0.005,
            )
        if anchor_pad_match.group(113):
            candidate = supportless_component_prune(
                candidate,
                evidence,
                min_area=1024,
                max_bbox_ratio=0.12,
                max_support_density=0.01,
                ring_radius=24,
                max_ring_support_density=0.005,
            )
        if anchor_pad_match.group(114):
            candidate = dim_cell_collar_trim(
                candidate,
                gray,
                evidence,
                strip_width=1,
                protect_radius=1,
                max_side_support_density=0.10,
                min_gray_delta=15,
                min_area=6500,
                max_area=14500,
                min_fill=0.96,
                max_aspect=1.25,
                max_component_mean=50.0,
            )
        if anchor_pad_match.group(115):
            candidate = protected_support_hull_prune(
                candidate,
                evidence,
                min_area=12000,
                max_area=220000,
                min_bbox_ratio=0.010,
                hull_pad=4,
                min_keep_fraction=0.68,
                max_removed_support_density=0.001,
                min_trim_fraction=0.015,
            )
        if anchor_pad_match.group(116):
            candidate = protected_support_hull_prune(
                candidate,
                evidence,
                min_area=12000,
                max_area=220000,
                min_bbox_ratio=0.010,
                hull_pad=6,
                min_keep_fraction=0.72,
                max_removed_support_density=0.003,
                min_trim_fraction=0.020,
            )
        if anchor_pad_match.group(117):
            candidate = protected_support_hull_prune(
                candidate,
                evidence,
                min_area=12000,
                max_area=220000,
                min_bbox_ratio=0.010,
                hull_pad=8,
                min_keep_fraction=0.76,
                max_removed_support_density=0.005,
                min_trim_fraction=0.030,
            )
        if anchor_pad_match.group(118):
            candidate = isolated_bright_cluster_prune(
                candidate,
                gray,
                min_frame_components=12,
                min_main_cluster_components=8,
                max_prune_cluster_components=4,
                link_scale=0.8,
                min_component_area=512,
                min_cluster_mean=90.0,
                min_component_fill=0.0,
                max_component_bbox_ratio=0.060,
            )
        if anchor_pad_match.group(119):
            candidate = isolated_bright_cluster_prune(
                candidate,
                gray,
                min_frame_components=16,
                min_main_cluster_components=10,
                max_prune_cluster_components=3,
                link_scale=0.6,
                min_component_area=512,
                min_cluster_mean=110.0,
                min_component_fill=0.0,
                max_component_bbox_ratio=0.060,
            )
        if anchor_pad_match.group(120):
            candidate = isolated_bright_cluster_prune(
                candidate,
                gray,
                min_frame_components=12,
                min_main_cluster_components=8,
                max_prune_cluster_components=4,
                link_scale=0.8,
                min_component_area=512,
                min_cluster_mean=90.0,
                min_component_fill=0.80,
                max_component_bbox_ratio=0.060,
            )
        if anchor_pad_match.group(121):
            candidate = bright_lowfill_noise_prune(
                candidate,
                gray,
                evidence,
                min_area=1200,
                max_area=8000,
                max_fill=0.55,
                max_aspect=1.60,
                min_mean=135.0,
                min_dark_density=0.60,
                max_cell_density=0.85,
            )
        if anchor_pad_match.group(122):
            candidate = bright_lowfill_noise_prune(
                candidate,
                gray,
                evidence,
                min_area=1200,
                max_area=8000,
                max_fill=0.50,
                max_aspect=1.30,
                min_mean=160.0,
                min_dark_density=0.60,
                max_cell_density=0.90,
            )
        if anchor_pad_match.group(123):
            candidate = compact_strong_evidence_bbox_clamp(
                candidate,
                gray,
                evidence,
                pad_fraction=0.04,
                min_keep_fraction=0.90,
                min_trim_fraction=0.005,
                min_area=4096,
                max_area=18000,
                min_fill=0.94,
                max_aspect=1.45,
                max_bbox_ratio=0.035,
                max_component_mean=80.0,
                max_removed_support_density=0.18,
            )
        if anchor_pad_match.group(124):
            candidate = protected_support_hull_prune(
                candidate,
                evidence,
                min_area=4096,
                max_area=30000,
                min_bbox_ratio=0.0,
                hull_pad=0,
                min_keep_fraction=0.72,
                max_removed_support_density=0.10,
                min_trim_fraction=0.005,
            )
        if anchor_pad_match.group(125):
            candidate = component_count_gated_support_hull_prune(
                candidate,
                evidence,
                min_components=30,
                max_components=34,
                min_area=4096,
                max_area=30000,
                hull_pad=0,
                min_keep_fraction=0.72,
                max_removed_support_density=0.10,
                min_trim_fraction=0.005,
            )
        if anchor_pad_match.group(126):
            candidate = component_count_gated_support_hull_prune(
                candidate,
                evidence,
                min_components=30,
                max_components=34,
                min_area=4096,
                max_area=30000,
                hull_pad=1,
                min_keep_fraction=0.72,
                max_removed_support_density=0.10,
                min_trim_fraction=0.005,
            )
        if anchor_pad_match.group(127):
            candidate = adaptive_dense_board_support_hull_prune(
                candidate,
                gray,
                evidence,
                min_components=30,
                max_components=34,
                min_area=4096,
                max_area=30000,
                min_keep_fraction=0.72,
                max_removed_support_density=0.10,
                min_trim_fraction=0.005,
            )
        if anchor_pad_match.group(128):
            candidate = limited_medium_marker_lane_cleanup(
                candidate,
                evidence,
                band=2,
                max_marker_ratio=0.16,
                min_keep_fraction=0.96,
                max_removed_marker_density=0.35,
                min_area=4000,
                max_area=50000,
                max_bbox_ratio=0.06,
                remove_small_area=512,
            )
        if anchor_pad_match.group(129):
            candidate = dense_dim_low_evidence_perimeter_trim(
                candidate,
                gray,
                evidence,
                boundary_depth=1,
                protect_radius=1,
                bright_delta=8.0,
                min_keep_fraction=0.985,
                max_total_remove_fraction=0.010,
                max_removed_marker_density=0.005,
                frame_min_median_fill=0.94,
                frame_max_aspect_p95=1.32,
                frame_max_mean_p95=65.0,
                frame_min_marker_density=0.30,
                frame_min_strict_density=0.16,
                frame_min_soft_density=0.50,
                min_area=5000,
                max_area=16000,
                min_fill=0.92,
                max_aspect=1.35,
                max_component_mean=65.0,
            )
        if anchor_pad_match.group(130):
            candidate = dense_dim_low_evidence_perimeter_trim(
                candidate,
                gray,
                evidence,
                boundary_depth=1,
                protect_radius=1,
                bright_delta=12.0,
                min_keep_fraction=0.990,
                max_total_remove_fraction=0.008,
                max_removed_marker_density=0.001,
                frame_min_median_fill=0.94,
                frame_max_aspect_p95=1.32,
                frame_max_mean_p95=65.0,
                frame_min_marker_density=0.30,
                frame_min_strict_density=0.16,
                frame_min_soft_density=0.50,
                min_area=5000,
                max_area=16000,
                min_fill=0.92,
                max_aspect=1.35,
                max_component_mean=65.0,
            )
        if anchor_pad_match.group(131):
            candidate = dense_dim_low_evidence_perimeter_trim(
                candidate,
                gray,
                evidence,
                boundary_depth=1,
                protect_radius=1,
                bright_delta=12.0,
                min_keep_fraction=0.985,
                max_total_remove_fraction=0.012,
                max_removed_marker_density=0.005,
                frame_min_median_fill=0.94,
                frame_max_aspect_p95=1.55,
                frame_max_mean_p95=180.0,
                frame_min_marker_density=0.55,
                frame_min_strict_density=0.45,
                frame_min_soft_density=0.78,
                min_area=5000,
                max_area=16000,
                min_fill=0.92,
                max_aspect=1.55,
                max_component_mean=180.0,
            )
        if anchor_pad_match.group(132):
            candidate = compact_strong_evidence_bbox_clamp(
                candidate,
                gray,
                evidence,
                pad_fraction=0.03,
                min_keep_fraction=0.75,
                min_trim_fraction=0.005,
                min_area=4096,
                max_area=30000,
                min_fill=0.65,
                max_aspect=3.20,
                max_bbox_ratio=0.060,
                max_component_mean=220.0,
                max_removed_support_density=0.15,
            )
        if anchor_pad_match.group(133):
            candidate = compact_strong_evidence_bbox_clamp(
                candidate,
                gray,
                evidence,
                pad_fraction=0.00,
                min_keep_fraction=0.72,
                min_trim_fraction=0.005,
                min_area=4096,
                max_area=30000,
                min_fill=0.65,
                max_aspect=3.20,
                max_bbox_ratio=0.060,
                max_component_mean=220.0,
                max_removed_support_density=0.15,
            )
        if anchor_pad_match.group(134):
            candidate = bright_low_dark_outside_support_hull_trim(
                candidate,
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
        if anchor_pad_match.group(135):
            candidate = bright_low_dark_outside_support_hull_trim(
                candidate,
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
                hull_pad=4,
                bright_delta=10.0,
                min_removed_fraction=0.004,
                max_removed_fraction=0.030,
                min_keep_fraction=0.97,
                max_removed_protected_density=0.01,
                max_removed_dark_density=0.01,
                max_removed_marker_density=0.05,
            )
        if anchor_pad_match.group(136):
            candidate = medium_component_hole_fill(
                candidate,
                min_area=512,
                max_area=50000,
                max_bbox_ratio=1.0,
                min_fill=0.0,
                max_aspect=2.20,
                max_hole_area=5000,
                max_added_fraction=0.12,
            )
        yield emitted_name, candidate
        return
    if wanted is None:
        yield "base_pruned", pruned
        yield "base_anchorbox", anchorbox

    for support_kind in ("marker", "soft", "strict"):
        for grow, keep, trim in (
            (8, 0.45, 0.05),
            (12, 0.50, 0.06),
            (16, 0.55, 0.08),
            (24, 0.62, 0.10),
            (32, 0.68, 0.12),
        ):
            name = f"dist_{support_kind}_g{grow}_k{int(keep*100):02d}_t{int(trim*100):02d}"
            if wanted is not None and wanted != name:
                continue
            yield (
                name,
                support_distance_clamp(
                    anchorbox,
                    evidence,
                    support_kind,
                    grow,
                    min_area=12000,
                    min_bbox_ratio=0.025,
                    min_keep_fraction=keep,
                    min_trim_fraction=trim,
                ),
            )
        for close, link, pad, keep, trim in (
            (2, 20, 0.55, 0.35, 0.06),
            (3, 28, 0.65, 0.42, 0.08),
            (4, 36, 0.75, 0.50, 0.10),
            (5, 44, 0.90, 0.58, 0.12),
        ):
            name = f"box_{support_kind}_c{close}_l{link}_p{int(pad*100):02d}_k{int(keep*100):02d}"
            if wanted is not None and wanted != name:
                continue
            yield (
                name,
                component_cluster_boxes(
                    anchorbox,
                    evidence,
                    support_kind,
                    close_radius=close,
                    link=link,
                    pad_fraction=pad,
                    min_area=12000,
                    min_bbox_ratio=0.025,
                    min_blob_area=32,
                    max_blob_aspect=8.0,
                    max_cluster_bbox_ratio=0.12,
                    min_keep_fraction=keep,
                    min_trim_fraction=trim,
                ),
            )
        for grow, keep, trim, band, trough, support_trough in (
            (12, 0.50, 0.06, 4, 0.30, 0.40),
            (16, 0.55, 0.08, 5, 0.32, 0.44),
            (24, 0.62, 0.10, 6, 0.35, 0.50),
        ):
            name = f"distproj_{support_kind}_g{grow}_k{int(keep*100):02d}_b{band}"
            if wanted is not None and wanted != name:
                continue
            yield (
                name,
                distance_then_projection(
                    anchorbox,
                    evidence,
                    support_kind,
                    grow,
                    keep,
                    trim,
                    band,
                    trough,
                    support_trough,
                ),
            )
    rule_sets = {
        "r1": ("r1",),
        "r123": ("r1", "r2", "r3"),
        "r45": ("r4", "r5"),
        "all": ("r1", "r2", "r3", "r4", "r5"),
    }
    for support_kind in ("soft", "marker"):
        for rule_name, rules in rule_sets.items():
            for band, trough, support_trough, depth in (
                (4, 0.28, 0.38, 2),
                (5, 0.30, 0.42, 2),
                (6, 0.35, 0.50, 3),
            ):
                name = f"ruleproj_{support_kind}_{rule_name}_b{band}_d{depth}"
                if wanted is not None and wanted != name:
                    continue
                yield (
                    name,
                    rule_gated_projection_cut(
                        anchorbox,
                        evidence,
                        support_kind,
                        rules,
                        band,
                        trough,
                        support_trough,
                        depth,
                    ),
                )
            for band, trough, support_trough, max_cuts, min_gap, keep in (
                (2, 0.22, 0.30, 6, 18, 0.92),
                (3, 0.26, 0.36, 8, 20, 0.88),
                (4, 0.30, 0.42, 10, 22, 0.82),
                (5, 0.34, 0.48, 12, 24, 0.76),
                (6, 0.45, 0.65, 14, 20, 0.66),
                (8, 0.60, 0.80, 18, 18, 0.54),
            ):
                name = (
                    f"rulemultiproj_{support_kind}_{rule_name}_b{band}"
                    f"_t{int(trough*100):02d}_st{int(support_trough*100):02d}"
                    f"_m{max_cuts}_g{min_gap}_k{int(keep*100):02d}"
                )
                if wanted is not None and wanted != name:
                    continue
                yield (
                    name,
                    rule_gated_multi_projection_cut(
                        anchorbox,
                        evidence,
                        support_kind,
                        rules,
                        band,
                        trough,
                        support_trough,
                        max_cuts,
                        min_gap,
                        keep,
                        require_split=True,
                    ),
                )
            for band, trough, support_trough, max_cuts, min_gap, keep in (
                (6, 0.45, 0.65, 14, 20, 0.66),
                (8, 0.60, 0.80, 18, 18, 0.54),
            ):
                name = (
                    f"rulesafe_then_multiproj_{support_kind}_{rule_name}_b{band}"
                    f"_t{int(trough*100):02d}_st{int(support_trough*100):02d}"
                    f"_m{max_cuts}_g{min_gap}_k{int(keep*100):02d}"
                )
                if wanted is not None and wanted != name:
                    continue
                safe = rule_gated_projection_cut(
                    anchorbox,
                    evidence,
                    "marker",
                    rule_sets["all"],
                    6,
                    0.35,
                    0.50,
                    3,
                )
                yield (
                    name,
                    rule_gated_multi_projection_cut(
                        safe,
                        evidence,
                        support_kind,
                        rules,
                        band,
                        trough,
                        support_trough,
                        max_cuts,
                        min_gap,
                        keep,
                        require_split=True,
                    ),
                )
            for band, trough, support_trough, max_cuts, min_gap, keep, max_bbox in (
                (8, 0.60, 0.80, 18, 18, 0.54, 0.08),
                (8, 0.60, 0.80, 18, 18, 0.54, 0.10),
                (7, 0.52, 0.72, 16, 18, 0.60, 0.08),
                (7, 0.52, 0.72, 16, 18, 0.60, 0.10),
            ):
                name = (
                    f"rulesafe_then_multiprojguard_{support_kind}_{rule_name}_b{band}"
                    f"_t{int(trough*100):02d}_st{int(support_trough*100):02d}"
                    f"_m{max_cuts}_g{min_gap}_k{int(keep*100):02d}"
                    f"_xb{int(max_bbox*100):02d}"
                )
                if wanted is not None and wanted != name:
                    continue
                safe = safe_projection_mask(anchorbox, evidence)
                yield (
                    name,
                    rule_gated_multi_projection_cut(
                        safe,
                        evidence,
                        support_kind,
                        rules,
                        band,
                        trough,
                        support_trough,
                        max_cuts,
                        min_gap,
                        keep,
                        require_split=True,
                        max_result_bbox_ratio=max_bbox,
                    ),
                )
            chain_specs = {
                "gentle_then_aggr": [
                    {
                        "support_kind": "marker",
                        "rules": rule_sets["r1"],
                        "band": 7,
                        "trough": 0.52,
                        "support_trough": 0.72,
                        "max_cuts": 16,
                        "min_gap": 18,
                        "keep": 0.60,
                        "max_bbox": 0.10,
                    },
                    {
                        "support_kind": "marker",
                        "rules": rule_sets["r1"],
                        "band": 8,
                        "trough": 0.60,
                        "support_trough": 0.80,
                        "max_cuts": 18,
                        "min_gap": 18,
                        "keep": 0.54,
                        "max_bbox": 0.08,
                    },
                ],
                "aggr_then_gentle": [
                    {
                        "support_kind": "marker",
                        "rules": rule_sets["r1"],
                        "band": 8,
                        "trough": 0.60,
                        "support_trough": 0.80,
                        "max_cuts": 18,
                        "min_gap": 18,
                        "keep": 0.54,
                        "max_bbox": 0.08,
                    },
                    {
                        "support_kind": "marker",
                        "rules": rule_sets["r1"],
                        "band": 7,
                        "trough": 0.52,
                        "support_trough": 0.72,
                        "max_cuts": 16,
                        "min_gap": 18,
                        "keep": 0.60,
                        "max_bbox": 0.10,
                    },
                ],
                "gentle_then_mid": [
                    {
                        "support_kind": "marker",
                        "rules": rule_sets["r1"],
                        "band": 7,
                        "trough": 0.52,
                        "support_trough": 0.72,
                        "max_cuts": 16,
                        "min_gap": 18,
                        "keep": 0.60,
                        "max_bbox": 0.10,
                    },
                    {
                        "support_kind": "marker",
                        "rules": rule_sets["r1"],
                        "band": 6,
                        "trough": 0.45,
                        "support_trough": 0.65,
                        "max_cuts": 14,
                        "min_gap": 20,
                        "keep": 0.66,
                        "max_bbox": 0.09,
                    },
                ],
                "gentle_then_aggr_rg1": [
                    {
                        "support_kind": "marker",
                        "rules": rule_sets["r1"],
                        "band": 7,
                        "trough": 0.52,
                        "support_trough": 0.72,
                        "max_cuts": 16,
                        "min_gap": 18,
                        "keep": 0.60,
                        "max_bbox": 0.10,
                    },
                    {
                        "support_kind": "marker",
                        "rules": rule_sets["r1"],
                        "band": 8,
                        "trough": 0.60,
                        "support_trough": 0.80,
                        "max_cuts": 18,
                        "min_gap": 18,
                        "keep": 0.54,
                        "max_bbox": 0.08,
                        "regrow": 1,
                    },
                ],
                "gentle_then_aggr_rg2": [
                    {
                        "support_kind": "marker",
                        "rules": rule_sets["r1"],
                        "band": 7,
                        "trough": 0.52,
                        "support_trough": 0.72,
                        "max_cuts": 16,
                        "min_gap": 18,
                        "keep": 0.60,
                        "max_bbox": 0.10,
                    },
                    {
                        "support_kind": "marker",
                        "rules": rule_sets["r1"],
                        "band": 8,
                        "trough": 0.60,
                        "support_trough": 0.80,
                        "max_cuts": 18,
                        "min_gap": 18,
                        "keep": 0.54,
                        "max_bbox": 0.08,
                        "regrow": 2,
                    },
                ],
                "gentle_then_aggr_xb14_rg2": [
                    {
                        "support_kind": "marker",
                        "rules": rule_sets["r1"],
                        "band": 7,
                        "trough": 0.52,
                        "support_trough": 0.72,
                        "max_cuts": 16,
                        "min_gap": 18,
                        "keep": 0.60,
                        "max_bbox": 0.10,
                    },
                    {
                        "support_kind": "marker",
                        "rules": rule_sets["r1"],
                        "band": 8,
                        "trough": 0.60,
                        "support_trough": 0.80,
                        "max_cuts": 18,
                        "min_gap": 18,
                        "keep": 0.54,
                        "max_bbox": 0.14,
                        "regrow": 2,
                    },
                ],
                "gentle_then_aggr_b6_xb14_rg2": [
                    {
                        "support_kind": "marker",
                        "rules": rule_sets["r1"],
                        "band": 7,
                        "trough": 0.52,
                        "support_trough": 0.72,
                        "max_cuts": 16,
                        "min_gap": 18,
                        "keep": 0.60,
                        "max_bbox": 0.10,
                    },
                    {
                        "support_kind": "marker",
                        "rules": rule_sets["r1"],
                        "band": 6,
                        "trough": 0.52,
                        "support_trough": 0.72,
                        "max_cuts": 18,
                        "min_gap": 18,
                        "keep": 0.62,
                        "max_bbox": 0.14,
                        "regrow": 2,
                    },
                ],
                "gentle_then_aggr_b5_xb16_rg2": [
                    {
                        "support_kind": "marker",
                        "rules": rule_sets["r1"],
                        "band": 7,
                        "trough": 0.52,
                        "support_trough": 0.72,
                        "max_cuts": 16,
                        "min_gap": 18,
                        "keep": 0.60,
                        "max_bbox": 0.10,
                    },
                    {
                        "support_kind": "marker",
                        "rules": rule_sets["r1"],
                        "band": 5,
                        "trough": 0.48,
                        "support_trough": 0.68,
                        "max_cuts": 18,
                        "min_gap": 18,
                        "keep": 0.70,
                        "max_bbox": 0.16,
                        "regrow": 2,
                    },
                ],
            }
            for chain_name, passes in chain_specs.items():
                name = f"rulechain_{support_kind}_{rule_name}_{chain_name}"
                prune_name = f"{name}_prunesoft_a256_md02_sd08"
                if wanted is not None and wanted not in (name, prune_name):
                    continue
                chained = chained_guarded_multi_projection(anchorbox, evidence, passes)
                if wanted is None or wanted == name:
                    yield (name, chained)
                if (
                    support_kind == "marker"
                    and rule_name == "r1"
                    and chain_name == "gentle_then_aggr_rg2"
                    and (wanted is None or wanted == prune_name)
                ):
                    yield (
                        prune_name,
                        low_support_component_prune(
                            chained,
                            evidence,
                            "soft",
                            min_area=256,
                            min_bbox_ratio=0.0,
                            min_marker_density=0.02,
                            min_support_density=0.08,
                        ),
                    )
            for grow, keep, trim in (
                (16, 0.52, 0.06),
                (24, 0.58, 0.08),
                (32, 0.64, 0.10),
            ):
                name = f"ruleclamp_{support_kind}_{rule_name}_g{grow}_k{int(keep*100):02d}"
                if wanted is not None and wanted != name:
                    continue
                yield (
                    name,
                    rule_gated_distance_clamp(
                        anchorbox,
                        evidence,
                        support_kind,
                        rules,
                        grow,
                        keep,
                        trim,
                    ),
                )
            for radius, keep in ((1, 0.90), (2, 0.82), (3, 0.72), (4, 0.62)):
                name = f"ruleopen_{support_kind}_{rule_name}_r{radius}_k{int(keep*100):02d}"
                if wanted is not None and wanted != name:
                    continue
                yield (
                    name,
                    rule_gated_open(anchorbox, evidence, rules, radius, keep),
                )
            for radius, keep, band, depth in (
                (2, 0.82, 4, 2),
                (3, 0.72, 5, 2),
                (4, 0.62, 6, 3),
            ):
                name = f"ruleopenproj_{support_kind}_{rule_name}_r{radius}_b{band}_d{depth}"
                if wanted is not None and wanted != name:
                    continue
                yield (
                    name,
                    rule_gated_open_then_projection(
                        anchorbox,
                        evidence,
                        support_kind,
                        rules,
                        radius,
                        keep,
                        band,
                        0.32,
                        0.45,
                        depth,
                    ),
                )
            for core_dist, expand, keep in (
                (2.5, 1, 0.90),
                (2.5, 1, 0.78),
                (3.0, 1, 0.84),
                (3.5, 1, 0.68),
                (4.0, 2, 0.78),
                (4.5, 2, 0.58),
                (5.5, 2, 0.48),
                (6.5, 3, 0.40),
            ):
                name = (
                    f"ruledistcore_{support_kind}_{rule_name}_d{int(core_dist*10):02d}"
                    f"_e{expand}_k{int(keep*100):02d}"
                )
                if wanted is not None and wanted != name:
                    continue
                yield (
                    name,
                    rule_gated_distance_core(
                        anchorbox,
                        evidence,
                        rules,
                        core_dist,
                        expand,
                        keep,
                    ),
                )
            for core_dist, expand, keep, band, depth in (
                (2.5, 1, 0.90, 4, 2),
                (2.5, 1, 0.78, 4, 2),
                (3.0, 1, 0.84, 4, 2),
                (3.5, 1, 0.68, 4, 2),
                (4.0, 2, 0.78, 5, 2),
                (4.5, 2, 0.58, 5, 2),
                (5.5, 2, 0.48, 6, 3),
            ):
                name = (
                    f"ruledistcoreproj_{support_kind}_{rule_name}_d{int(core_dist*10):02d}"
                    f"_e{expand}_k{int(keep*100):02d}_b{band}_d{depth}"
                )
                if wanted is not None and wanted != name:
                    continue
                yield (
                    name,
                    rule_gated_distance_core_then_projection(
                        anchorbox,
                        evidence,
                        support_kind,
                        rules,
                        core_dist,
                        expand,
                        keep,
                        band,
                        0.32,
                        0.45,
                        depth,
                    ),
                )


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
                "score_avg": sum(vals("score")) / len(group),
                "solid_recall_avg": sum(vals("solid_recall")) / len(group),
                "solid_precision_avg": sum(vals("solid_precision")) / len(group),
                "marker_recall_avg": sum(vals("marker_recall")) / len(group),
                "missed_components_sum": sum(vals("missed_components")),
                "weak_components_sum": sum(vals("weak_components")),
                "merged_extra_tags_sum": sum(vals("merged_extra_tags")),
                "slab_component_count_sum": sum(vals("slab_component_count")),
                "large_noise_components_sum": sum(vals("large_noise_components")),
                "overlap_noisy_components_sum": sum(vals("overlap_noisy_components")),
                "overlap_large_fp_components_sum": sum(vals("overlap_large_fp_components")),
                "pure_noise_area_sum": sum(vals("pure_noise_area")),
                "row_run_ratio_p95": smc.percentile(vals("row_run_ratio"), 0.95),
                "pixel_ratio_p95": smc.percentile(vals("pixel_ratio"), 0.95),
            }
        )
    out.sort(
        key=lambda row: (
            -row["strict_score_avg"],
            row["missed_components_sum"],
            row["weak_components_sum"],
            row["merged_extra_tags_sum"],
            row["large_noise_components_sum"],
        )
    )
    return out


def write_csv(path, rows):
    if not rows:
        return
    path.parent.mkdir(parents=True, exist_ok=True)
    with open(path, "w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(rows[0].keys()))
        writer.writeheader()
        writer.writerows(rows)


def sheet_file_stem(variant):
    if len(variant) <= 150:
        return variant
    digest = hashlib.sha1(variant.encode("utf-8")).hexdigest()[:12]
    return f"{variant[:120]}_{digest}"


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--images", type=Path, default=ROOT / "testing/aruco16h5_webcam_cases")
    parser.add_argument(
        "--golden-root",
        type=Path,
        default=ROOT / "target/golden_masks_geometry_darkmodules_20260625_234545",
    )
    parser.add_argument("--out-dir", type=Path, required=True)
    parser.add_argument("--sheet-variant", default=None)
    parser.add_argument("--sheet-worst", type=int, default=18)
    parser.add_argument("--variant-exact", default=None)
    parser.add_argument("--mode", default=None)
    parser.add_argument("--tight-mode", default=None)
    args = parser.parse_args()

    if args.mode:
        anchor.tgt.MODE = args.mode
        tgt.MODE = args.mode
    if args.tight_mode:
        anchor.tgt.TIGHT_MODE = args.tight_mode
        tgt.TIGHT_MODE = args.tight_mode

    args.out_dir.mkdir(parents=True, exist_ok=True)
    rows = []
    sheet_items = []
    for manifest_row in smc.read_manifest(args.images):
        label = manifest_row["id"]
        solid_path = args.golden_root / "solid_masks" / f"{label}_solid.png"
        marker_path = args.golden_root / "expected_marker_masks" / f"{label}_expected_marker.png"
        if not solid_path.exists() or not marker_path.exists():
            continue
        gray = smc.load_gray(args.images, manifest_row)
        solid = smc.load_mask(solid_path)
        marker = smc.load_mask(marker_path)
        solid_count, solid_labels, solid_stats = smc.cc(solid)
        wanted = args.variant_exact or args.sheet_variant
        for variant, candidate in candidate_variants(gray, wanted=wanted):
            metrics = smc.score_candidate(candidate, solid, marker, solid_labels, solid_stats, solid_count)
            metrics["strict_score"] = dual.strict_quality_score(metrics)
            row = {
                "label": label,
                "variant": variant,
                **{key: f"{value:.6f}" if isinstance(value, float) else value for key, value in metrics.items()},
            }
            rows.append(row)
            if args.sheet_variant and variant == args.sheet_variant:
                sheet_items.append((label, gray, solid, marker, candidate, metrics))

    write_csv(args.out_dir / "component_excess_detail.csv", rows)
    summary = summarize(rows)
    write_csv(args.out_dir / "component_excess_summary.csv", summary)
    for row in summary[:20]:
        print(
            "{variant} strict {strict_score_avg:.3f} p05 {strict_score_p05:.3f} "
            "sr {solid_recall_avg:.6f} sp {solid_precision_avg:.6f} mr {marker_recall_avg:.6f} "
            "miss {missed_components_sum:.0f} weak {weak_components_sum:.0f} "
            "merge {merged_extra_tags_sum:.0f} slab {slab_component_count_sum:.0f} "
            "noise {large_noise_components_sum:.0f} overlap_noise {overlap_noisy_components_sum:.0f} "
            "pix95 {pixel_ratio_p95:.3f} row95 {row_run_ratio_p95:.3f}".format(**row)
        )
    if sheet_items:
        ordered = sorted(sheet_items, key=lambda item: item[-1]["strict_score"])
        stem = sheet_file_stem(args.sheet_variant)
        smc.make_sheet(
            ordered[: args.sheet_worst],
            args.out_dir / f"{stem}_worst{args.sheet_worst}_sheet.png",
            cols=3,
            thumb_w=320,
        )
        smc.make_sheet(
            ordered,
            args.out_dir / f"{stem}_all78_sheet.png",
            cols=3,
            thumb_w=280,
        )
    print(args.out_dir)


if __name__ == "__main__":
    main()
