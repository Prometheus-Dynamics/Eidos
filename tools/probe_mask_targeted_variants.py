#!/usr/bin/env python3
import argparse
import csv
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
probe = load_module("probe_current_best_mask", ROOT / "tools" / "probe_current_best_mask.py")
next_probe = load_module(
    "probe_mask_next_candidates", ROOT / "tools" / "probe_mask_next_candidates.py"
)


MODE = "shadowclip_m08_tb20_hicellguard_r12+guard32b3+m8open5+finalopen3"
TIGHT_MODE = MODE + "+cell30fb18"


def evidence_maps(gray):
    return next_probe.evidence_maps(gray)


def core_for_mode(gray, mode):
    base_mode, options = probe.parse_mode(mode)
    transform = probe.support_clip_wolf_box(base_mode)
    base = probe.build_current_best(gray, transform, options)
    evidence = evidence_maps(gray)
    small = smc.remove_small_components(
        smc.prune_small_low_evidence_components(
            base, evidence["dark"], evidence["abs6"], evidence["tb9"], evidence["cell"]
        ),
        256,
    )
    core = smc.remove_small_components(
        next_probe.selected_core_cleanup(
            small,
            min_bbox_ratio=0.18,
            min_area=50000,
            core_dist=3.5,
            expand_radius=1,
            require_touch=True,
        ),
        256,
    )
    return core, evidence


def current_safe_core(gray):
    return core_for_mode(gray, MODE)


def elongated_repair(base, evidence, source_name, max_bbox_ratio, min_fill, min_dark, min_abs):
    if source_name == "dark":
        source = evidence["dark"]
    elif source_name == "dark_grad_abs":
        source = evidence["dark"] & evidence["grad8"] & evidence["abs5"]
    elif source_name == "soft_module":
        source = (evidence["dark"] & evidence["grad8"]) | (
            evidence["grad8"] & evidence["abs5"] & evidence["tb7"] & evidence["cell"]
        )
    elif source_name == "soft_body":
        source = (evidence["dark"] & (evidence["grad8"] | evidence["abs5"])) | (
            evidence["grad8"] & evidence["abs5"] & (evidence["tb7"] | evidence["cell"])
        )
    else:
        raise ValueError(source_name)
    source = smc.remove_small_components(smc.close_bool(source, 1), 64)
    return smc.remove_small_components(
        smc.add_elongated_repair_components(
            base,
            source,
            evidence["dark"],
            evidence["abs5"],
            evidence["grad8"],
            min_area=512,
            max_area=6000,
            max_bbox_ratio=max_bbox_ratio,
            min_fill_ratio=min_fill,
            min_aspect_long=2.5,
            min_dark_density=min_dark,
            min_abs_density=min_abs,
            min_grad_density=0.75,
            anchor_dilate=16,
            min_overlap=24,
        ),
        256,
    )


def marker_core(evidence):
    return (
        (evidence["dark"] & evidence["grad8"] & evidence["abs5"])
        | (evidence["cell"] & evidence["grad10"] & evidence["tb7"])
        | (evidence["dark"] & evidence["cell"])
    )


def selective_tight_component_replacement(
    mask,
    tight_mask,
    min_bbox_ratio,
    min_area,
    min_tight_fraction,
    grow,
):
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    tight = smc.dilate_bool(tight_mask, grow) if grow else tight_mask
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
        kept = tight[y : y + h, x : x + w] & comp
        if int(kept.sum()) / max(1, area) < min_tight_fraction:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[kept] = True
    return smc.remove_small_components(out, 256)


def prune_low_marker_support_components(
    mask,
    evidence,
    min_area,
    max_bbox_ratio,
    max_marker_density,
    max_dark_density,
    max_cell_density,
):
    core = marker_core(evidence)
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < min_area or (w * h) / frame_area > max_bbox_ratio:
            continue
        comp = labels[y : y + h, x : x + w] == label
        core_density = int((core[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        dark_density = int((evidence["dark"][y : y + h, x : x + w] & comp).sum()) / max(1, area)
        cell_density = int((evidence["cell"][y : y + h, x : x + w] & comp).sum()) / max(1, area)
        if (
            core_density <= max_marker_density
            and dark_density <= max_dark_density
            and cell_density <= max_cell_density
        ):
            out[y : y + h, x : x + w][comp] = False
    return smc.remove_small_components(out, 256)


def large_anchor_box_replace(
    mask,
    evidence,
    min_bbox_ratio,
    min_area,
    close_radius,
    pad_fraction,
    min_anchor_area,
    min_anchor_fill,
    max_anchor_aspect,
    max_anchor_bbox_ratio,
    min_trim_fraction,
):
    core = marker_core(evidence)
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
            x0 = max(0, sx - pad)
            y0 = max(0, sy - pad)
            x1 = min(w, sx + sw + pad)
            y1 = min(h, sy + sh + pad)
            replacement[y0:y1, x0:x1] = True

        kept = int((replacement & comp).sum())
        old = int(comp.sum())
        if kept >= 256 and kept < old * (1.0 - min_trim_fraction):
            crop = out[y : y + h, x : x + w]
            crop[comp] = False
            crop[replacement & comp] = True
    return smc.remove_small_components(out, 256)


def strict_marker_core(evidence, kind):
    if kind == "dark_grad_abs":
        return evidence["dark"] & evidence["grad10"] & evidence["abs6"]
    if kind == "dark_cell_grad":
        return (evidence["dark"] & evidence["cell"] & evidence["grad8"]) | (
            evidence["dark"] & evidence["grad10"] & evidence["abs6"]
        )
    if kind == "cell_tb_grad":
        return (evidence["cell"] & evidence["tb9"] & evidence["grad10"]) | (
            evidence["dark"] & evidence["grad10"] & evidence["abs6"]
        )
    raise ValueError(kind)


def _cluster_items(items, link_x, link_y, scale_mult=2.0):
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
        _, _, _, _, lw, lh, lcx, lcy = left
        lscale = max(1.0, max(lw, lh))
        for j in range(i + 1, len(items)):
            _, _, _, _, rw, rh, rcx, rcy = items[j]
            scale = max(lscale, max(rw, rh), 1.0)
            dx = abs(lcx - rcx)
            dy = abs(lcy - rcy)
            # Fixed limit catches small tags; scale limit lets large in-frame tags stay intact.
            if dx <= max(link_x, scale * scale_mult) and dy <= max(link_y, scale * scale_mult):
                union(i, j)

    groups = {}
    for idx in range(len(items)):
        groups.setdefault(find(idx), []).append(idx)
    return groups.values()


def large_clustered_anchor_box_replace(
    mask,
    evidence,
    min_bbox_ratio,
    min_area,
    strict_kind,
    open_radius,
    min_blob_area,
    max_blob_bbox_ratio,
    link_x,
    link_y,
    link_scale,
    min_cluster_area,
    max_cluster_bbox_ratio,
    pad_fraction,
    min_trim_fraction,
    min_keep_fraction,
):
    core = strict_marker_core(evidence, strict_kind)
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
        raw = core[y : y + h, x : x + w] & comp
        if open_radius:
            raw = smc.open_bool(raw, open_radius)
        anchor_labels, anchors = _component_centroids(raw, min_blob_area)
        if len(anchors) < 2:
            continue

        usable = []
        for item in anchors:
            _, blob_area, bx, by, bw, bh, bcx, bcy = item
            bbox_area = max(1, bw * bh)
            if bbox_area / frame_area > max_blob_bbox_ratio:
                continue
            aspect = max(bw / max(1, bh), bh / max(1, bw))
            if aspect > 8.0:
                continue
            usable.append((len(usable), blob_area, bx, by, bw, bh, bcx, bcy))
        if len(usable) < 2:
            continue

        replacement = np.zeros(comp.shape, bool)
        for group in _cluster_items(usable, link_x, link_y, link_scale):
            members = [usable[idx] for idx in group]
            cluster_area = sum(int(item[1]) for item in members)
            if cluster_area < min_cluster_area:
                continue
            gx0 = min(int(item[2]) for item in members)
            gy0 = min(int(item[3]) for item in members)
            gx1 = max(int(item[2] + item[4]) for item in members)
            gy1 = max(int(item[3] + item[5]) for item in members)
            gw = gx1 - gx0
            gh = gy1 - gy0
            if (gw * gh) / frame_area > max_cluster_bbox_ratio:
                continue
            pad = max(4, int(round(max(gw, gh) * pad_fraction)))
            x0 = max(0, gx0 - pad)
            y0 = max(0, gy0 - pad)
            x1 = min(w, gx1 + pad)
            y1 = min(h, gy1 + pad)
            replacement[y0:y1, x0:x1] = True

        kept = int((replacement & comp).sum())
        old = int(comp.sum())
        if kept < old * min_keep_fraction:
            continue
        if kept < old * (1.0 - min_trim_fraction):
            crop = out[y : y + h, x : x + w]
            crop[comp] = False
            crop[replacement & comp] = True
    return smc.remove_small_components(out, 256)


def distance_core_large_replace(
    mask,
    min_bbox_ratio,
    min_area,
    core_dist,
    expand_radius,
    min_keep_fraction,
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
        dist = cv2.distanceTransform(comp.astype(np.uint8), cv2.DIST_L2, 3)
        core = dist >= core_dist
        if int(core.sum()) < 256:
            continue
        kept_mask = smc.dilate_bool(core, expand_radius) & comp
        kept = int(kept_mask.sum())
        if kept < area * min_keep_fraction:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[kept_mask] = True
    return smc.remove_small_components(out, 256)


def seed_partition_large_components(
    mask,
    min_bbox_ratio,
    min_area,
    erode_radius,
    min_seed_area,
    boundary_radius,
    min_keep_fraction,
):
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    erode_kernel = np.ones((erode_radius * 2 + 1, erode_radius * 2 + 1), np.uint8)
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < min_area or (w * h) / frame_area < min_bbox_ratio:
            continue

        comp = labels[y : y + h, x : x + w] == label
        seed = cv2.erode(comp.astype(np.uint8), erode_kernel, iterations=1) > 0
        seed = smc.remove_small_components(seed, min_seed_area)
        seed_count, seed_labels, seed_stats = smc.cc(seed)
        if seed_count <= 2:
            continue

        # cv2 labels each pixel by nearest zero component, so zeros are the eroded seeds.
        source = np.where(seed, 0, 255).astype(np.uint8)
        _, nearest = cv2.distanceTransformWithLabels(
            source,
            cv2.DIST_L2,
            3,
            labelType=cv2.DIST_LABEL_CCOMP,
        )
        nearest = nearest.astype(np.int32)
        assigned = comp & (nearest > 0)
        boundary = np.zeros(comp.shape, bool)
        boundary[:, 1:] |= assigned[:, 1:] & assigned[:, :-1] & (nearest[:, 1:] != nearest[:, :-1])
        boundary[:, :-1] |= assigned[:, 1:] & assigned[:, :-1] & (nearest[:, 1:] != nearest[:, :-1])
        boundary[1:, :] |= assigned[1:, :] & assigned[:-1, :] & (nearest[1:, :] != nearest[:-1, :])
        boundary[:-1, :] |= assigned[1:, :] & assigned[:-1, :] & (nearest[1:, :] != nearest[:-1, :])
        if boundary_radius:
            boundary = smc.dilate_bool(boundary, boundary_radius)
        replacement = comp & ~boundary
        kept = int(replacement.sum())
        if kept < area * min_keep_fraction:
            continue

        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[replacement] = True
    return smc.remove_small_components(out, 256)


def _component_centroids(mask, min_area):
    count, labels, stats, centroids = cv2.connectedComponentsWithStats(
        mask.astype(np.uint8), 8, cv2.CV_32S
    )
    items = []
    for label in range(1, count):
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < min_area:
            continue
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        cx, cy = centroids[label]
        items.append((label, area, x, y, w, h, float(cx), float(cy)))
    return labels, items


def _split_accepts(edited, anchor):
    count, labels, stats = smc.cc(edited)
    major = 0
    anchored = 0
    for label in range(1, count):
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < 256:
            continue
        major += 1
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        comp = labels[y : y + h, x : x + w] == label
        if int((anchor[y : y + h, x : x + w] & comp).sum()) >= 16:
            anchored += 1
    return major >= 2 and anchored >= 2


def anchor_pair_separator_bands(
    mask,
    evidence,
    min_bbox_ratio,
    min_area,
    band_frac,
    protect_frac,
    max_pairs,
):
    module_core = marker_core(evidence)
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    rows, cols = mask.shape
    frame_area = rows * cols
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        fill = area / max(1, w * h)
        if area < min_area or bbox_ratio < min_bbox_ratio or fill < 0.45 or fill > 0.92:
            continue

        comp = labels[y : y + h, x : x + w] == label
        anchor_raw = smc.open_bool(module_core[y : y + h, x : x + w] & comp, 1)
        anchor_labels, anchors = _component_centroids(anchor_raw, 12)
        if len(anchors) < 2:
            continue

        centers = np.array([(a[6], a[7]) for a in anchors], dtype=np.float32)
        areas = np.array([a[1] for a in anchors], dtype=np.float32)
        diam = np.sqrt(np.maximum(1.0, areas))
        median_diam = float(np.median(diam))
        if median_diam <= 0:
            continue

        pairs = []
        for i in range(len(anchors)):
            deltas = centers - centers[i]
            dists = np.sqrt(np.sum(deltas * deltas, axis=1))
            order = np.argsort(dists)
            for j in order[1:5]:
                dist = float(dists[j])
                ratio = dist / median_diam
                if 1.4 <= ratio <= 8.0:
                    pairs.append((dist, i, int(j)))
        if not pairs:
            continue
        pairs.sort()

        edited = comp.copy()
        anchor_protect = smc.dilate_bool(anchor_raw, max(2, int(round(protect_frac * median_diam))))
        yy, xx = np.indices(comp.shape, dtype=np.float32)
        accepted = 0
        used = set()
        for dist, i, j in pairs:
            pair_key = tuple(sorted((i, j)))
            if pair_key in used:
                continue
            used.add(pair_key)
            c0 = centers[i]
            c1 = centers[j]
            vec = c1 - c0
            norm = float(np.linalg.norm(vec))
            if norm < 1.0:
                continue
            unit = vec / norm
            mid = (c0 + c1) * 0.5
            signed = (xx - mid[0]) * unit[0] + (yy - mid[1]) * unit[1]
            band = max(2, min(10, int(round(band_frac * norm))))
            cut = (np.abs(signed) <= band) & edited & ~anchor_protect
            if int(cut.sum()) < 24:
                continue
            trial = edited.copy()
            trial[cut] = False
            if _split_accepts(trial, anchor_raw):
                edited = trial
                accepted += 1
                if accepted >= max_pairs:
                    break

        if accepted:
            crop = out[y : y + h, x : x + w]
            crop[comp] = False
            crop[edited] = True
    return smc.remove_small_components(out, 256)


def build_variants(core, evidence, tight_core=None):
    yield "core", core
    for source in ("dark", "dark_grad_abs", "soft_module", "soft_body"):
        for max_bbox, min_fill, min_dark, min_abs in (
            (0.0060, 0.70, 0.45, 0.00),
            (0.0085, 0.65, 0.30, 0.35),
            (0.0060, 0.65, 0.10, 0.35),
        ):
            yield (
                f"elong_{source}_bb{int(max_bbox*10000):03d}_f{int(min_fill*100):02d}_d{int(min_dark*100):02d}_a{int(min_abs*100):02d}",
                elongated_repair(core, evidence, source, max_bbox, min_fill, min_dark, min_abs),
            )
    for band_frac, protect_frac, max_pairs in (
        (0.04, 0.18, 4),
        (0.06, 0.18, 4),
        (0.04, 0.24, 4),
    ):
        yield (
            f"anchorpair_b{int(band_frac*100):02d}_p{int(protect_frac*100):02d}_m{max_pairs}",
            anchor_pair_separator_bands(
                core,
                evidence,
                min_bbox_ratio=0.025,
                min_area=8000,
                band_frac=band_frac,
                protect_frac=protect_frac,
                max_pairs=max_pairs,
            ),
        )
    if tight_core is not None:
        for min_bbox, min_tight_fraction, grow in (
            (0.05, 0.35, 4),
            (0.05, 0.45, 4),
            (0.08, 0.35, 4),
            (0.05, 0.35, 2),
        ):
            tightened = selective_tight_component_replacement(
                core,
                tight_core,
                min_bbox_ratio=min_bbox,
                min_area=50000,
                min_tight_fraction=min_tight_fraction,
                grow=grow,
            )
            name = f"tightreplace_bb{int(min_bbox*100):02d}_tf{int(min_tight_fraction*100):02d}_g{grow}"
            yield name, tightened
            yield (
                f"{name}_elong_softbody",
                elongated_repair(tightened, evidence, "soft_body", 0.006, 0.70, 0.45, 0.00),
            )
            repaired = elongated_repair(
                tightened, evidence, "soft_body", 0.006, 0.70, 0.45, 0.00
            )
            yield (
                f"{name}_elong_softbody_prune1024",
                prune_low_marker_support_components(
                    repaired,
                    evidence,
                    min_area=1024,
                    max_bbox_ratio=0.060,
                    max_marker_density=0.08,
                    max_dark_density=0.20,
                    max_cell_density=0.20,
                ),
            )
            pruned = prune_low_marker_support_components(
                repaired,
                evidence,
                min_area=1024,
                max_bbox_ratio=0.060,
                max_marker_density=0.08,
                max_dark_density=0.20,
                max_cell_density=0.20,
            )
            yield (
                f"{name}_elong_softbody_prune1024_anchorbox",
                large_anchor_box_replace(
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
                ),
            )
            anchorbox = large_anchor_box_replace(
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
            for strict_kind, open_radius, link_x, link_y, link_scale, pad_fraction, min_keep in (
                ("dark_grad_abs", 0, 48, 48, 2.0, 1.25, 0.35),
                ("dark_grad_abs", 1, 56, 56, 2.0, 1.35, 0.30),
                ("dark_cell_grad", 0, 56, 56, 2.0, 1.25, 0.35),
                ("dark_cell_grad", 1, 72, 72, 2.0, 1.35, 0.30),
                ("cell_tb_grad", 0, 56, 56, 2.0, 1.25, 0.35),
                ("cell_tb_grad", 1, 72, 72, 2.0, 1.35, 0.30),
            ):
                yield (
                    f"{name}_elong_softbody_prune1024_anchorbox_cluster_{strict_kind}_o{open_radius}_lx{link_x}_p{int(pad_fraction*100):03d}",
                    large_clustered_anchor_box_replace(
                        anchorbox,
                        evidence,
                        min_bbox_ratio=0.15,
                        min_area=50000,
                        strict_kind=strict_kind,
                        open_radius=open_radius,
                        min_blob_area=12,
                        max_blob_bbox_ratio=0.020,
                        link_x=link_x,
                        link_y=link_y,
                        link_scale=link_scale,
                        min_cluster_area=64,
                        max_cluster_bbox_ratio=0.10,
                        pad_fraction=pad_fraction,
                        min_trim_fraction=0.02,
                        min_keep_fraction=min_keep,
                    ),
                )
    for min_area, marker_density, dark_density, cell_density in (
        (1024, 0.08, 0.20, 0.20),
        (2048, 0.10, 0.25, 0.25),
        (4096, 0.12, 0.30, 0.30),
        (8192, 0.15, 0.35, 0.35),
    ):
        pruned = prune_low_marker_support_components(
            core,
            evidence,
            min_area=min_area,
            max_bbox_ratio=0.060,
            max_marker_density=marker_density,
            max_dark_density=dark_density,
            max_cell_density=cell_density,
        )
        yield (
            f"prune_lowsupport_a{min_area}_m{int(marker_density*100):02d}_d{int(dark_density*100):02d}_c{int(cell_density*100):02d}",
            pruned,
        )


def build_focused_cluster_variants(core, evidence, tight_core):
    tightened = selective_tight_component_replacement(
        core,
        tight_core,
        min_bbox_ratio=0.05,
        min_area=50000,
        min_tight_fraction=0.35,
        grow=4,
    )
    name = "tightreplace_bb05_tf35_g4"
    repaired = elongated_repair(tightened, evidence, "soft_body", 0.006, 0.70, 0.45, 0.00)
    pruned = prune_low_marker_support_components(
        repaired,
        evidence,
        min_area=1024,
        max_bbox_ratio=0.060,
        max_marker_density=0.08,
        max_dark_density=0.20,
        max_cell_density=0.20,
    )
    anchorbox = large_anchor_box_replace(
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
    yield f"{name}_elong_softbody_prune1024_anchorbox", anchorbox
    for target_name, target in (
        ("prune1024", pruned),
        ("anchorbox", anchorbox),
    ):
        for min_bbox, erode_radius, min_seed_area, boundary_radius, min_keep in (
            (0.10, 2, 64, 0, 0.82),
            (0.10, 3, 64, 0, 0.78),
            (0.10, 3, 96, 0, 0.78),
            (0.10, 4, 128, 0, 0.72),
            (0.13, 3, 96, 0, 0.78),
            (0.15, 4, 128, 0, 0.72),
            (0.10, 3, 96, 1, 0.70),
        ):
            yield (
                f"{name}_elong_softbody_{target_name}_seedpart_bb{int(min_bbox*100):02d}_e{erode_radius}_a{min_seed_area}_b{boundary_radius}",
                seed_partition_large_components(
                    target,
                    min_bbox_ratio=min_bbox,
                    min_area=50000,
                    erode_radius=erode_radius,
                    min_seed_area=min_seed_area,
                    boundary_radius=boundary_radius,
                    min_keep_fraction=min_keep,
                ),
            )
    for target_name, target in (
        ("prune1024", pruned),
        ("anchorbox", anchorbox),
    ):
        for min_bbox, core_dist, expand_radius, min_keep in (
            (0.10, 3.5, 2, 0.35),
            (0.10, 4.5, 3, 0.30),
            (0.10, 5.5, 4, 0.25),
            (0.13, 4.5, 3, 0.30),
            (0.15, 5.5, 4, 0.25),
        ):
            yield (
                f"{name}_elong_softbody_{target_name}_distcore_bb{int(min_bbox*100):02d}_d{int(core_dist*10):02d}_e{expand_radius}",
                distance_core_large_replace(
                    target,
                    min_bbox_ratio=min_bbox,
                    min_area=50000,
                    core_dist=core_dist,
                    expand_radius=expand_radius,
                    min_keep_fraction=min_keep,
                ),
            )
    for strict_kind, open_radius, min_bbox, link_x, link_y, link_scale, pad_fraction, min_keep in (
        ("dark_grad_abs", 0, 0.15, 40, 40, 2.0, 1.15, 0.40),
        ("dark_grad_abs", 0, 0.15, 48, 48, 2.0, 1.25, 0.35),
        ("dark_grad_abs", 1, 0.15, 56, 56, 2.0, 1.35, 0.30),
        ("dark_cell_grad", 0, 0.15, 48, 48, 2.0, 1.15, 0.40),
        ("dark_cell_grad", 0, 0.15, 56, 56, 2.0, 1.25, 0.35),
        ("dark_cell_grad", 1, 0.15, 72, 72, 2.0, 1.35, 0.30),
        ("cell_tb_grad", 0, 0.15, 48, 48, 2.0, 1.15, 0.40),
        ("cell_tb_grad", 0, 0.15, 56, 56, 2.0, 1.25, 0.35),
        ("cell_tb_grad", 1, 0.15, 72, 72, 2.0, 1.35, 0.30),
        ("cell_tb_grad", 0, 0.10, 32, 32, 0.0, 1.50, 0.45),
        ("cell_tb_grad", 0, 0.10, 40, 40, 0.0, 1.50, 0.40),
        ("cell_tb_grad", 0, 0.10, 48, 48, 0.0, 1.60, 0.35),
        ("dark_grad_abs", 0, 0.10, 32, 32, 0.0, 1.50, 0.45),
        ("dark_cell_grad", 0, 0.10, 40, 40, 0.0, 1.50, 0.40),
    ):
        yield (
            f"{name}_elong_softbody_prune1024_anchorbox_cluster_{strict_kind}_o{open_radius}_bb{int(min_bbox*100):02d}_lx{link_x}_s{int(link_scale*10):02d}_p{int(pad_fraction*100):03d}",
            large_clustered_anchor_box_replace(
                anchorbox,
                evidence,
                min_bbox_ratio=min_bbox,
                min_area=50000,
                strict_kind=strict_kind,
                open_radius=open_radius,
                min_blob_area=12,
                max_blob_bbox_ratio=0.020,
                link_x=link_x,
                link_y=link_y,
                link_scale=link_scale,
                min_cluster_area=64,
                max_cluster_bbox_ratio=0.10,
                pad_fraction=pad_fraction,
                min_trim_fraction=0.02,
                min_keep_fraction=min_keep,
            ),
        )


def percentile(values, p):
    return smc.percentile(values, p)


def summarize(rows):
    grouped = {}
    for row in rows:
        grouped.setdefault(row["variant"], []).append(row)
    out = []
    for variant, group in grouped.items():
        def vals(key):
            return [float(r[key]) for r in group]

        out.append(
            {
                "variant": variant,
                "score_avg": sum(vals("score")) / len(group),
                "score_p05": percentile(vals("score"), 0.05),
                "solid_recall_avg": sum(vals("solid_recall")) / len(group),
                "solid_recall_p05": percentile(vals("solid_recall"), 0.05),
                "solid_precision_avg": sum(vals("solid_precision")) / len(group),
                "marker_recall_avg": sum(vals("marker_recall")) / len(group),
                "merged_extra_tags_sum": sum(vals("merged_extra_tags")),
                "missed_components_sum": sum(vals("missed_components")),
                "weak_components_sum": sum(vals("weak_components")),
                "large_noise_components_sum": sum(vals("large_noise_components")),
                "overlap_noisy_components_sum": sum(vals("overlap_noisy_components")),
                "pure_noise_area_sum": sum(vals("pure_noise_area")),
                "row_run_ratio_p95": percentile(vals("row_run_ratio"), 0.95),
                "pixel_ratio_p95": percentile(vals("pixel_ratio"), 0.95),
                "far_fp_ratio_p95": percentile(vals("far_fp_ratio"), 0.95),
            }
        )
    out.sort(
        key=lambda r: (
            r["missed_components_sum"],
            r["weak_components_sum"],
            -r["score_avg"],
        )
    )
    return out


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--images", default="testing/aruco16h5_webcam_cases")
    parser.add_argument(
        "--golden-root",
        default="target/golden_masks_geometry_darkmodules_20260625_234545",
    )
    parser.add_argument("--out-dir", required=True)
    parser.add_argument("--sheet-variant", default=None)
    parser.add_argument("--sheet-worst", type=int, default=16)
    parser.add_argument("--focused-best-cluster", action="store_true")
    args = parser.parse_args()

    image_root = Path(args.images)
    golden_root = Path(args.golden_root)
    out_dir = Path(args.out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)

    rows = []
    sheet_items = []
    for manifest_row in smc.read_manifest(image_root):
        label = manifest_row["id"]
        solid_path = golden_root / "solid_masks" / f"{label}_solid.png"
        marker_path = golden_root / "expected_marker_masks" / f"{label}_expected_marker.png"
        if not solid_path.exists() or not marker_path.exists():
            continue
        gray = smc.load_gray(image_root, manifest_row)
        solid = smc.load_mask(solid_path)
        marker = smc.load_mask(marker_path)
        solid_count, solid_labels, solid_stats = smc.cc(solid)
        core, evidence = current_safe_core(gray)
        tight_core, _ = core_for_mode(gray, TIGHT_MODE)
        variants = (
            build_focused_cluster_variants(core, evidence, tight_core)
            if args.focused_best_cluster
            else build_variants(core, evidence, tight_core)
        )
        for variant, candidate in variants:
            metrics = smc.score_candidate(candidate, solid, marker, solid_labels, solid_stats, solid_count)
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
        with open(out_dir / "targeted_detail.csv", "w", newline="") as f:
            writer = csv.DictWriter(f, fieldnames=list(rows[0].keys()))
            writer.writeheader()
            writer.writerows(rows)
    summaries = summarize(rows)
    if summaries:
        with open(out_dir / "targeted_summary.csv", "w", newline="") as f:
            writer = csv.DictWriter(f, fieldnames=list(summaries[0].keys()))
            writer.writeheader()
            writer.writerows(summaries)

    for row in summaries[:20]:
        print(
            "{variant} score {score_avg:.3f} p05 {score_p05:.3f} rec {solid_recall_avg:.6f} "
            "prec {solid_precision_avg:.6f} marker {marker_recall_avg:.6f} miss {missed_components_sum:.0f} "
            "weak {weak_components_sum:.0f} noise {large_noise_components_sum:.0f} "
            "overlap {overlap_noisy_components_sum:.0f} merge {merged_extra_tags_sum:.0f} "
            "pure {pure_noise_area_sum:.0f} row95 {row_run_ratio_p95:.3f} pix95 {pixel_ratio_p95:.3f}".format(
                **row
            )
        )

    if args.sheet_variant and sheet_items:
        scored = sorted(sheet_items, key=lambda item: item[5]["score"])
        smc.make_sheet(scored, out_dir / f"{args.sheet_variant}_all78_sheet.png", cols=3, thumb_w=300)
        smc.make_sheet(
            scored[: args.sheet_worst],
            out_dir / f"{args.sheet_variant}_worst{args.sheet_worst}_sheet.png",
            cols=2,
            thumb_w=380,
        )


if __name__ == "__main__":
    main()
