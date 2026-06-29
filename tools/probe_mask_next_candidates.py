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


MODE = "shadowclip_m08_tb20_hicellguard_r12+guard32b3+m8open5+finalopen3"


def evidence_maps(gray):
    dark = (
        smc.close_bool(smc.dark_sauvola_mask(gray, 20, 0.15, 3), 3)
        | smc.close_bool(smc.dark_sauvola_mask(gray, 6, 0.35, 0), 3)
        | smc.close_bool(smc.dark_wolf_mask(gray, 12, 0.20, 3), 3)
    )
    cell = smc.expand_cells(smc.cell_active(gray, {}, 16, 8, "bright16", 10), gray.shape, 16, 8)
    return {
        "dark": dark,
        "cell": cell,
        "grad10": smc.local_contrast_mask(gray, 8, 10, "gradient"),
        "grad8": smc.local_contrast_mask(gray, 8, 8, "gradient"),
        "abs6": smc.local_contrast_mask(gray, 8, 6, "absmean"),
        "abs5": smc.local_contrast_mask(gray, 8, 5, "absmean"),
        "tb9": smc.local_contrast_mask(gray, 8, 9, "tophat_blackhat"),
        "tb7": smc.local_contrast_mask(gray, 8, 7, "tophat_blackhat"),
    }


def selected_core_cleanup(mask, min_bbox_ratio, min_area, core_dist, expand_radius, require_touch):
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    rows, cols = mask.shape
    frame_area = mask.size
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        touches = x == 0 or y == 0 or x + w == cols or y + h == rows
        if require_touch and not touches:
            continue
        if area < min_area or bbox_ratio < min_bbox_ratio:
            continue
        comp = labels[y : y + h, x : x + w] == label
        dist = cv2.distanceTransform(comp.astype(np.uint8), cv2.DIST_L2, 3)
        core = dist >= core_dist
        if int(core.sum()) < 256:
            continue
        kept = smc.dilate_bool(core, expand_radius) & comp
        if int(kept.sum()) < 256:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[kept] = True
    return out


def clip_large_to_support(mask, support, min_bbox_ratio, min_area, grow, require_touch):
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    rows, cols = mask.shape
    frame_area = mask.size
    grown = smc.dilate_bool(support, grow)
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        touches = x == 0 or y == 0 or x + w == cols or y + h == rows
        if require_touch and not touches:
            continue
        if area < min_area or bbox_ratio < min_bbox_ratio:
            continue
        comp = labels[y : y + h, x : x + w] == label
        kept = grown[y : y + h, x : x + w] & comp
        if int(kept.sum()) < 512:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[kept] = True
    return out


def multi_projection_gap_cut(
    mask,
    support,
    min_bbox_ratio,
    min_area,
    min_extent,
    band,
    trough_ratio,
    support_trough_ratio,
    max_cuts_per_axis,
    min_gap,
    require_touch,
):
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    rows, cols = mask.shape
    frame_area = mask.size
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        touches = x == 0 or y == 0 or x + w == cols or y + h == rows
        if require_touch and not touches:
            continue
        if area < min_area or (w * h) / frame_area < min_bbox_ratio:
            continue
        comp = labels[y : y + h, x : x + w] == label
        support_crop = support[y : y + h, x : x + w] & comp
        edited = comp.copy()
        for axis, extent in ((0, w), (1, h)):
            if extent < min_extent:
                continue
            proj = comp.sum(axis=0 if axis == 0 else 1).astype(np.float32)
            support_proj = support_crop.sum(axis=0 if axis == 0 else 1).astype(np.float32)
            if extent >= 64:
                kernel = np.ones(5, np.float32) / 5.0
                proj = np.convolve(proj, kernel, mode="same")
                support_proj = np.convolve(support_proj, kernel, mode="same")
            positives = proj[proj > 0]
            support_positives = support_proj[support_proj > 0]
            if positives.size == 0 or support_positives.size == 0:
                continue
            median = float(np.median(positives))
            support_median = float(np.median(support_positives))
            if median <= 0.0 or support_median <= 0.0:
                continue
            lo = max(band + 1, int(round(extent * 0.03)))
            hi = min(extent - band - 1, int(round(extent * 0.97)))
            if hi <= lo:
                continue
            valley = np.zeros(extent, bool)
            valley[lo:hi] = (proj[lo:hi] <= median * trough_ratio) & (
                support_proj[lo:hi] <= support_median * support_trough_ratio
            )
            runs = []
            idx = lo
            while idx < hi:
                if not valley[idx]:
                    idx += 1
                    continue
                start = idx
                while idx < hi and valley[idx]:
                    idx += 1
                end = idx
                center = (start + end - 1) // 2
                score = float(proj[center] / median + support_proj[center] / support_median)
                runs.append((score, center, start, end))
            if not runs:
                continue
            runs.sort()
            accepted = []
            for _, center, _, _ in runs:
                if all(abs(center - prev) >= min_gap for prev in accepted):
                    accepted.append(center)
                if len(accepted) >= max_cuts_per_axis:
                    break
            for center in accepted:
                cut0 = max(0, center - band)
                cut1 = min(extent, center + band + 1)
                if axis == 0:
                    edited[:, cut0:cut1] = False
                else:
                    edited[cut0:cut1, :] = False
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[edited] = True
    return out


def add_mild_variant(base, evidence, variant):
    if variant == "mild_abs5_grad8_tb7":
        source = evidence["grad8"] & evidence["abs5"] & (
            evidence["tb7"] | evidence["cell"] | evidence["dark"]
        )
    elif variant == "mild_abs5_grad8_darkcell":
        source = evidence["grad8"] & evidence["abs5"] & (evidence["cell"] | evidence["dark"])
    elif variant == "mild_grad8_tb7_cell":
        source = evidence["grad8"] & evidence["tb7"] & evidence["cell"]
    else:
        raise ValueError(variant)
    return smc.add_mild_local_contrast_repair(
        base,
        source,
        evidence["abs5"],
        evidence["grad8"],
        evidence["tb7"],
        evidence["cell"],
    )


def build_variants(base, evidence):
    small = smc.remove_small_components(
        smc.prune_small_low_evidence_components(
            base,
            evidence["dark"],
            evidence["abs6"],
            evidence["tb9"],
            evidence["cell"],
        ),
        256,
    )
    yield "base_open3", base
    yield "small1600weak4", small

    for min_bbox in (0.16, 0.18, 0.20, 0.24):
        for core_dist in (2.5, 3.0, 3.5):
            cleaned = selected_core_cleanup(
                small,
                min_bbox_ratio=min_bbox,
                min_area=50000,
                core_dist=core_dist,
                expand_radius=1,
                require_touch=True,
            )
            yield f"small_core_touch_bb{int(min_bbox*100):02d}_d{int(core_dist*10):02d}_e1", smc.remove_small_components(cleaned, 256)

    supports = {
        "strict": evidence["dark"] | (evidence["cell"] & evidence["grad10"]) | (evidence["tb9"] & evidence["abs6"]),
        "soft": evidence["dark"] | evidence["cell"] | (evidence["grad8"] & (evidence["abs5"] | evidence["tb7"])),
    }
    for support_name, support in supports.items():
        for min_bbox in (0.16, 0.20, 0.24):
            for grow in (4, 8, 12):
                clipped = clip_large_to_support(
                    small,
                    support,
                    min_bbox_ratio=min_bbox,
                    min_area=40000,
                    grow=grow,
                    require_touch=True,
                )
                yield f"small_clip_{support_name}_bb{int(min_bbox*100):02d}_g{grow}", smc.remove_small_components(clipped, 256)

    for mild in ("mild_abs5_grad8_tb7", "mild_abs5_grad8_darkcell", "mild_grad8_tb7_cell"):
        repaired = add_mild_variant(small, evidence, mild)
        yield f"small_{mild}", smc.remove_small_components(repaired, 256)

    combo = selected_core_cleanup(
        add_mild_variant(small, evidence, "mild_abs5_grad8_tb7"),
        min_bbox_ratio=0.18,
        min_area=50000,
        core_dist=3.0,
        expand_radius=1,
        require_touch=True,
    )
    yield "small_mild_abs5_grad8_tb7_core_bb18_d30", smc.remove_small_components(combo, 256)

    gap_supports = {
        "soft": evidence["dark"] | evidence["cell"] | (evidence["grad8"] & (evidence["abs5"] | evidence["tb7"])),
        "strict": evidence["dark"] | (evidence["cell"] & evidence["grad10"]) | (evidence["tb9"] & evidence["abs6"]),
    }
    core = smc.remove_small_components(
        selected_core_cleanup(
            small,
            min_bbox_ratio=0.18,
            min_area=50000,
            core_dist=3.5,
            expand_radius=1,
            require_touch=True,
        ),
        256,
    )
    for source_name, source_mask in (("small", small), ("core", core)):
        for support_name, support in gap_supports.items():
            for band, trough, support_trough, max_cuts in (
                (2, 0.18, 0.25, 6),
                (3, 0.22, 0.30, 6),
                (4, 0.25, 0.35, 8),
                (5, 0.30, 0.40, 8),
            ):
                cut = multi_projection_gap_cut(
                    source_mask,
                    support,
                    min_bbox_ratio=0.020,
                    min_area=4096,
                    min_extent=64,
                    band=band,
                    trough_ratio=trough,
                    support_trough_ratio=support_trough,
                    max_cuts_per_axis=max_cuts,
                    min_gap=max(16, band * 4),
                    require_touch=False,
                )
                yield (
                    f"{source_name}_multigap_{support_name}_b{band}_t{int(trough*100):02d}_st{int(support_trough*100):02d}_c{max_cuts}",
                    smc.remove_small_components(cut, 256),
                )

    seed_sources = {
        "dark": evidence["dark"],
        "raw": evidence["dark"] | evidence["cell"],
        "edge": evidence["dark"] | (evidence["grad10"] & evidence["abs6"]),
        "soft": evidence["dark"] | evidence["cell"] | (evidence["grad8"] & evidence["abs5"] & evidence["tb7"]),
    }
    for source_name, source_mask in (("small", small), ("core", core)):
        for seed_name, seed in seed_sources.items():
            for min_bbox, seed_components, band in (
                (0.012, 2, 1),
                (0.012, 2, 2),
                (0.020, 2, 1),
                (0.020, 2, 2),
                (0.030, 2, 2),
                (0.050, 3, 2),
                (0.080, 3, 2),
                (0.100, 3, 1),
                (0.100, 3, 2),
                (0.120, 3, 1),
                (0.120, 3, 2),
                (0.150, 3, 1),
                (0.150, 3, 2),
                (0.180, 3, 1),
                (0.180, 3, 2),
            ):
                split = smc.seed_partition_large_components(
                    source_mask,
                    seed,
                    min_bbox_ratio=min_bbox,
                    min_seed_components=seed_components,
                    boundary_band=band,
                )
                yield (
                    f"{source_name}_seedpart_{seed_name}_bb{int(min_bbox*1000):03d}_s{seed_components}_b{band}",
                    smc.remove_small_components(split, 256),
                )


def percentile(values, p):
    return smc.percentile(values, p)


def summarize(detail_rows):
    by_variant = {}
    for row in detail_rows:
        by_variant.setdefault(row["variant"], []).append(row)
    summaries = []
    for variant, rows in by_variant.items():
        def vals(key):
            return [float(row[key]) for row in rows]

        summaries.append(
            {
                "variant": variant,
                "score_avg": sum(vals("score")) / len(rows),
                "solid_recall_avg": sum(vals("solid_recall")) / len(rows),
                "solid_precision_avg": sum(vals("solid_precision")) / len(rows),
                "marker_recall_avg": sum(vals("marker_recall")) / len(rows),
                "missed_components_sum": sum(vals("missed_components")),
                "weak_components_sum": sum(vals("weak_components")),
                "large_noise_components_sum": sum(vals("large_noise_components")),
                "overlap_noisy_components_sum": sum(vals("overlap_noisy_components")),
                "merged_extra_tags_sum": sum(vals("merged_extra_tags")),
                "pure_noise_area_sum": sum(vals("pure_noise_area")),
                "row_run_ratio_p95": percentile(vals("row_run_ratio"), 0.95),
                "pixel_ratio_p95": percentile(vals("pixel_ratio"), 0.95),
                "far_fp_ratio_p95": percentile(vals("far_fp_ratio"), 0.95),
                "solid_recall_p05": percentile(vals("solid_recall"), 0.05),
            }
        )
    summaries.sort(
        key=lambda row: (
            row["missed_components_sum"],
            row["weak_components_sum"],
            -row["score_avg"],
        )
    )
    return summaries


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--images", default="testing/aruco16h5_webcam_cases")
    parser.add_argument("--golden-root", default="target/golden_masks_geometry_darkmodules_20260625_234545")
    parser.add_argument("--out-dir", required=True)
    args = parser.parse_args()

    image_root = Path(args.images)
    golden_root = Path(args.golden_root)
    out_dir = Path(args.out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)

    base_mode, options = probe.parse_mode(MODE)
    transform = probe.support_clip_wolf_box(base_mode)
    detail_rows = []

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
        base = probe.build_current_best(gray, transform, options)
        evidence = evidence_maps(gray)
        for variant, candidate in build_variants(base, evidence):
            metrics = smc.score_candidate(candidate, solid, marker, solid_labels, solid_stats, solid_count)
            detail_rows.append(
                {
                    "label": label,
                    "variant": variant,
                    **{
                        key: f"{value:.6f}" if isinstance(value, float) else value
                        for key, value in metrics.items()
                    },
                }
            )

    if detail_rows:
        with open(out_dir / "mask_next_detail.csv", "w", newline="") as f:
            writer = csv.DictWriter(f, fieldnames=list(detail_rows[0].keys()))
            writer.writeheader()
            writer.writerows(detail_rows)

    summaries = summarize(detail_rows)
    if summaries:
        with open(out_dir / "mask_next_summary.csv", "w", newline="") as f:
            writer = csv.DictWriter(f, fieldnames=list(summaries[0].keys()))
            writer.writeheader()
            writer.writerows(summaries)

    for row in summaries[:20]:
        print(
            "{variant} score {score_avg:.3f} rec {solid_recall_avg:.6f} "
            "prec {solid_precision_avg:.6f} marker {marker_recall_avg:.6f} "
            "miss {missed_components_sum:.0f} weak {weak_components_sum:.0f} "
            "noise {large_noise_components_sum:.0f} overlap {overlap_noisy_components_sum:.0f} "
            "merge {merged_extra_tags_sum:.0f} pure {pure_noise_area_sum:.0f} "
            "row95 {row_run_ratio_p95:.3f} pix95 {pixel_ratio_p95:.3f} fp95 {far_fp_ratio_p95:.3f}".format(
                **row
            )
        )
    print(out_dir)


if __name__ == "__main__":
    main()
