#!/usr/bin/env python3
import argparse
import csv
import importlib.util
from pathlib import Path

import cv2
import numpy as np


ROOT = Path(__file__).resolve().parents[1]
DEFAULT_CURRENT_MODE = "shadowclip_m08_tb20_hicellguard_r12+guard32b3+m8open5+finalopen3"


def load_module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


smc = load_module("score_mask_candidates", ROOT / "tools" / "score_mask_candidates.py")
current_probe = load_module("probe_current_best_mask", ROOT / "tools" / "probe_current_best_mask.py")
dual_eval = load_module("evaluate_dual_golden_mask_quality", ROOT / "tools" / "evaluate_dual_golden_mask_quality.py")


def csv_value(value):
    if isinstance(value, float):
        return f"{value:.6f}"
    return value


def build_current(gray):
    base_mode, options = current_probe.parse_mode(DEFAULT_CURRENT_MODE)
    transform = current_probe.support_clip_wolf_box(base_mode)
    return current_probe.build_current_best(gray, transform, options)


def evidence_maps(gray):
    stats_cache = {}
    wolf12 = smc.close_bool(smc.dark_wolf_mask(gray, 12, 0.20, 3), 3)
    sau20 = smc.close_bool(smc.dark_sauvola_mask(gray, 20, 0.15, 3), 3)
    sau6 = smc.close_bool(smc.dark_sauvola_mask(gray, 6, 0.35, 0), 3)
    cell = smc.expand_cells(
        smc.cell_active(gray, stats_cache, 16, 8, "bright16", 10),
        gray.shape,
        16,
        8,
    )
    grad8 = smc.local_contrast_mask(gray, 8, 8, "gradient")
    grad10 = smc.local_contrast_mask(gray, 8, 10, "gradient")
    abs6 = smc.local_contrast_mask(gray, 8, 6, "absmean")
    tb9 = smc.local_contrast_mask(gray, 8, 9, "tophat_blackhat")
    dark = wolf12 | sau20 | sau6
    strong = dark | (grad10 & abs6) | (tb9 & (abs6 | cell))
    soft = dark | cell | (grad8 & (abs6 | tb9))
    return {
        "dark": dark,
        "strong": strong,
        "soft": soft,
        "cell": cell,
        "grad10": grad10,
        "abs6": abs6,
        "tb9": tb9,
    }


def best_base_mask(gray, evidence):
    base = build_current(gray)
    small = smc.remove_small_components(
        smc.prune_small_low_evidence_components(
            base,
            evidence["dark"],
            evidence["abs6"],
            evidence["tb9"],
            evidence["cell"],
            max_area=1600,
            max_dark_density=0.36,
            max_abs_density=0.45,
            max_tb_density=0.30,
            max_cell_density=0.50,
        ),
        256,
    )
    core = smc.core_cleanup_large_frame_components(
        small,
        min_bbox_ratio=0.18,
        min_area=50000,
        core_dist=3.5,
        expand_radius=1,
    )
    return smc.remove_small_components(core, 256)


def fill_cluster_boxes(comp, clustered, support, pad, min_cluster_area):
    cluster_count, cluster_labels, cluster_stats = smc.cc(clustered)
    boxed = np.zeros(comp.shape, bool)
    cluster_boxes = 0
    support_total = int((support & comp).sum())
    for cluster_label in range(1, cluster_count):
        area = int(cluster_stats[cluster_label, cv2.CC_STAT_AREA])
        if area < min_cluster_area:
            continue
        x = int(cluster_stats[cluster_label, cv2.CC_STAT_LEFT])
        y = int(cluster_stats[cluster_label, cv2.CC_STAT_TOP])
        w = int(cluster_stats[cluster_label, cv2.CC_STAT_WIDTH])
        h = int(cluster_stats[cluster_label, cv2.CC_STAT_HEIGHT])
        x0 = max(0, x - pad)
        y0 = max(0, y - pad)
        x1 = min(comp.shape[1], x + w + pad)
        y1 = min(comp.shape[0], y + h + pad)
        boxed[y0:y1, x0:x1] |= comp[y0:y1, x0:x1]
        cluster_boxes += 1

    if cluster_boxes == 0:
        return None, 0, 0.0
    kept_support = int((boxed & support & comp).sum())
    support_keep_ratio = kept_support / max(1, support_total)
    return boxed, cluster_boxes, support_keep_ratio


def internal_evidence_box_clamp(
    mask,
    support,
    min_area,
    min_bbox_ratio,
    cluster_radius,
    pad,
    min_cluster_area,
    min_support_keep,
    max_area_keep,
    min_removed_unsupported,
):
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    edits = 0
    removed_pixels = 0
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < min_area or (w * h) / frame_area < min_bbox_ratio:
            continue

        comp = labels[y : y + h, x : x + w] == label
        support_crop = support[y : y + h, x : x + w] & comp
        if int(support_crop.sum()) < min_cluster_area:
            continue

        clustered = smc.dilate_bool(support_crop, cluster_radius) & comp
        boxed, cluster_boxes, support_keep_ratio = fill_cluster_boxes(
            comp,
            clustered,
            support_crop,
            pad,
            min_cluster_area,
        )
        if boxed is None:
            continue

        kept_area = int(boxed.sum())
        if kept_area < 256:
            continue
        area_keep = kept_area / max(1, area)
        if support_keep_ratio < min_support_keep or area_keep > max_area_keep:
            continue

        removed = comp & ~boxed
        removed_count = int(removed.sum())
        removed_support = int((removed & support_crop).sum())
        removed_unsupported = (removed_count - removed_support) / max(1, removed_count)
        if removed_unsupported < min_removed_unsupported:
            continue

        # Require either a real split opportunity or a material clamp of a bulky component.
        if cluster_boxes < 2 and area_keep > 0.55:
            continue

        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[boxed] = True
        edits += 1
        removed_pixels += removed_count

    return smc.remove_small_components(out, 256), edits, removed_pixels


def contiguous_groups(indices):
    if len(indices) == 0:
        return []
    groups = []
    start = int(indices[0])
    prev = int(indices[0])
    for value in indices[1:]:
        value = int(value)
        if value == prev + 1:
            prev = value
            continue
        groups.append((start, prev))
        start = prev = value
    groups.append((start, prev))
    return groups


def smooth1d(values, radius):
    if radius <= 0:
        return values.astype(np.float32)
    kernel = np.ones(radius * 2 + 1, np.float32) / float(radius * 2 + 1)
    return np.convolve(values.astype(np.float32), kernel, mode="same")


def internal_low_evidence_lane_split(
    mask,
    support,
    min_area,
    min_bbox_ratio,
    min_relative_scale,
    band,
    max_support_ratio,
    max_removed_support_ratio,
    min_area_keep,
    max_cuts_per_axis,
    min_gap,
):
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    edits = 0
    removed_pixels = 0
    component_areas = []
    component_bbox_areas = []
    for label in range(1, count):
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area >= 256:
            component_areas.append(area)
            component_bbox_areas.append(
                int(stats[label, cv2.CC_STAT_WIDTH]) * int(stats[label, cv2.CC_STAT_HEIGHT])
            )
    median_area = float(np.median(component_areas)) if component_areas else 0.0
    median_bbox_area = float(np.median(component_bbox_areas)) if component_bbox_areas else 0.0
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < min_area or (w * h) / frame_area < min_bbox_ratio:
            continue
        if len(component_areas) < 4:
            continue
        if area < median_area * min_relative_scale and (w * h) < median_bbox_area * min_relative_scale:
            continue

        comp = labels[y : y + h, x : x + w] == label
        support_crop = support[y : y + h, x : x + w] & comp
        edited = comp.copy()
        cuts = 0
        for axis, extent in ((0, w), (1, h)):
            proj = comp.sum(axis=0 if axis == 0 else 1).astype(np.float32)
            support_proj = support_crop.sum(axis=0 if axis == 0 else 1).astype(np.float32)
            ratio = np.divide(
                support_proj,
                proj,
                out=np.ones_like(support_proj, dtype=np.float32),
                where=proj > 0,
            )
            ratio = smooth1d(ratio, band)
            positive = np.where(proj > 0)[0]
            if positive.size < 2 * max(8, band + 1):
                continue
            margin = max(8, int(0.04 * extent), band * 2)
            interior = positive[(positive >= positive.min() + margin) & (positive <= positive.max() - margin)]
            if interior.size == 0:
                continue
            active = interior[ratio[interior] <= max_support_ratio]
            groups = contiguous_groups(active)
            centers = []
            for start, end in groups:
                group = np.arange(start, end + 1)
                if group.size == 0:
                    continue
                center = int(group[np.argmin(ratio[group])])
                centers.append(center)
            selected = []
            for center in sorted(centers, key=lambda idx: float(ratio[idx])):
                if all(abs(center - seen) >= min_gap for seen in selected):
                    selected.append(center)
                if len(selected) >= max_cuts_per_axis:
                    break
            for center in selected:
                cut0 = max(0, center - band)
                cut1 = min(extent, center + band + 1)
                if axis == 0:
                    edited[:, cut0:cut1] = False
                else:
                    edited[cut0:cut1, :] = False
                cuts += 1

        if cuts == 0:
            continue
        removed = comp & ~edited
        removed_count = int(removed.sum())
        kept_area = int(edited.sum())
        if kept_area < 256 or kept_area / max(1, area) < min_area_keep:
            continue
        removed_support_ratio = int((removed & support_crop).sum()) / max(1, removed_count)
        if removed_support_ratio > max_removed_support_ratio:
            continue

        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[edited] = True
        edits += 1
        removed_pixels += removed_count

    return smc.remove_small_components(out, 256), edits, removed_pixels


def variants(base, evidence):
    yield "best_base", base, {"cleanup_edits": 0, "cleanup_removed_pixels": 0}
    texture = (evidence["grad10"] & evidence["abs6"]) | (evidence["tb9"] & evidence["abs6"]) | (
        evidence["cell"] & evidence["grad10"]
    )
    for relative_scale in (2.4, 3.0, 4.0):
        for band, max_support_ratio, max_removed_support_ratio, max_cuts in (
            (2, 0.28, 0.32, 2),
            (2, 0.36, 0.40, 2),
            (3, 0.45, 0.48, 3),
            (4, 0.55, 0.58, 3),
        ):
            candidate, edits, removed = internal_low_evidence_lane_split(
                base,
                texture,
                min_area=30000,
                min_bbox_ratio=0.050,
                min_relative_scale=relative_scale,
                band=band,
                max_support_ratio=max_support_ratio,
                max_removed_support_ratio=max_removed_support_ratio,
                min_area_keep=0.82,
                max_cuts_per_axis=max_cuts,
                min_gap=max(48, band * 16),
            )
            name = (
                f"lane_texture_rel{int(relative_scale*10):02d}_b{band}"
                f"_sr{int(max_support_ratio*100):02d}_rs{int(max_removed_support_ratio*100):02d}_c{max_cuts}"
            )
            yield name, candidate, {"cleanup_edits": edits, "cleanup_removed_pixels": removed}
    for support_name in ("strong", "soft"):
        support = evidence[support_name]
        for cluster_radius, pad, max_area_keep, min_support_keep in (
            (7, 9, 0.72, 0.90),
            (9, 12, 0.75, 0.92),
            (11, 14, 0.78, 0.94),
            (13, 16, 0.82, 0.95),
        ):
            candidate, edits, removed = internal_evidence_box_clamp(
                base,
                support,
                min_area=4096,
                min_bbox_ratio=0.012,
                cluster_radius=cluster_radius,
                pad=pad,
                min_cluster_area=64,
                min_support_keep=min_support_keep,
                max_area_keep=max_area_keep,
                min_removed_unsupported=0.70,
            )
            name = (
                f"evidencebox_{support_name}_cr{cluster_radius}_pad{pad}"
                f"_keep{int(max_area_keep*100):02d}_sk{int(min_support_keep*100):02d}"
            )
            yield name, candidate, {"cleanup_edits": edits, "cleanup_removed_pixels": removed}


def summarize(rows):
    by_variant = {}
    for row in rows:
        by_variant.setdefault(row["variant"], []).append(row)
    out = []
    for variant, items in by_variant.items():
        def vals(key):
            return [float(item[key]) for item in items]

        def avg(key):
            values = vals(key)
            return sum(values) / len(values) if values else 0.0

        def total(key):
            return sum(vals(key))

        out.append(
            {
                "variant": variant,
                "frames": len(items),
                "strict_score_avg": avg("strict_score"),
                "strict_score_p05": smc.percentile(vals("strict_score"), 0.05),
                "score_avg": avg("score"),
                "solid_recall_avg": avg("solid_recall"),
                "solid_recall_p05": smc.percentile(vals("solid_recall"), 0.05),
                "solid_precision_avg": avg("solid_precision"),
                "marker_recall_avg": avg("marker_recall"),
                "marker_precision_avg": avg("marker_precision"),
                "pixel_ratio_p95": smc.percentile(vals("pixel_ratio"), 0.95),
                "row_run_ratio_p95": smc.percentile(vals("row_run_ratio"), 0.95),
                "far_fp_ratio_p95": smc.percentile(vals("far_fp_ratio"), 0.95),
                "pure_noise_area_ratio_p95": smc.percentile(vals("pure_noise_area_ratio"), 0.95),
                "max_component_excess_p95": smc.percentile(vals("max_component_excess"), 0.95),
                "max_component_bbox_ratio_p95": smc.percentile(vals("max_component_bbox_ratio"), 0.95),
                "missed_components_sum": total("missed_components"),
                "weak_components_sum": total("weak_components"),
                "merged_extra_tags_sum": total("merged_extra_tags"),
                "slab_component_count_sum": total("slab_component_count"),
                "large_noise_components_sum": total("large_noise_components"),
                "overlap_large_fp_components_sum": total("overlap_large_fp_components"),
                "pure_noise_area_sum": total("pure_noise_area"),
                "candidate_pixels_sum": total("candidate_pixels"),
                "candidate_row_runs_sum": total("candidate_row_runs"),
                "cleanup_edits_sum": total("cleanup_edits"),
                "cleanup_removed_pixels_sum": total("cleanup_removed_pixels"),
            }
        )
    out.sort(key=lambda row: float(row["strict_score_avg"]), reverse=True)
    return out


def write_csv(path, rows):
    if not rows:
        return
    path.parent.mkdir(parents=True, exist_ok=True)
    with open(path, "w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(rows[0].keys()))
        writer.writeheader()
        writer.writerows(rows)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--images", type=Path, default=ROOT / "testing/aruco16h5_webcam_cases")
    parser.add_argument(
        "--golden-root",
        type=Path,
        default=ROOT / "target/golden_masks_geometry_darkmodules_20260625_234545",
    )
    parser.add_argument("--out-dir", type=Path, required=True)
    args = parser.parse_args()

    args.out_dir.mkdir(parents=True, exist_ok=True)
    detail_rows = []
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
        evidence = evidence_maps(gray)
        base = best_base_mask(gray, evidence)
        for variant, candidate, cleanup_metrics in variants(base, evidence):
            metrics = smc.score_candidate(candidate, solid, marker, solid_labels, solid_stats, solid_count)
            metrics["strict_score"] = dual_eval.strict_quality_score(metrics)
            detail_rows.append(
                {
                    "label": label,
                    "variant": variant,
                    **{key: csv_value(value) for key, value in metrics.items()},
                    **cleanup_metrics,
                }
            )

    summaries = summarize(detail_rows)
    summary_rows = [{key: csv_value(value) for key, value in row.items()} for row in summaries]
    write_csv(args.out_dir / "component_internal_cleanup_detail.csv", detail_rows)
    write_csv(args.out_dir / "component_internal_cleanup_summary.csv", summary_rows)

    baseline = next(row for row in summaries if row["variant"] == "best_base")
    print(
        "baseline {variant} strict {strict_score_avg:.3f} score {score_avg:.3f} "
        "sr {solid_recall_avg:.6f} sp {solid_precision_avg:.6f} mr {marker_recall_avg:.6f} "
        "miss {missed_components_sum:.0f} weak {weak_components_sum:.0f} "
        "merge {merged_extra_tags_sum:.0f} slab {slab_component_count_sum:.0f} "
        "noise {large_noise_components_sum:.0f} pure {pure_noise_area_sum:.0f} "
        "pix95 {pixel_ratio_p95:.3f} row95 {row_run_ratio_p95:.3f}".format(**baseline)
    )
    for row in summaries[:12]:
        delta = row["strict_score_avg"] - baseline["strict_score_avg"]
        print(
            "{variant} strict {strict_score_avg:.3f} dstrict {delta:.3f} score {score_avg:.3f} "
            "sr {solid_recall_avg:.6f} sp {solid_precision_avg:.6f} mr {marker_recall_avg:.6f} "
            "miss {missed_components_sum:.0f} weak {weak_components_sum:.0f} "
            "merge {merged_extra_tags_sum:.0f} slab {slab_component_count_sum:.0f} "
            "noise {large_noise_components_sum:.0f} pure {pure_noise_area_sum:.0f} "
            "edits {cleanup_edits_sum:.0f} removed {cleanup_removed_pixels_sum:.0f}".format(
                **row,
                delta=delta,
            )
        )
    print(f"out_dir {args.out_dir}")


if __name__ == "__main__":
    main()
