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

BASE_MODE = "shadowclip_m08_tb20_hicellguard_r12+guard32b3+m8open5+finalopen3"
BASE_VARIANT = "current_best_small1600weak4_coretouchbb18d35"


def erode_bool(mask, radius):
    if radius <= 0:
        return mask.copy()
    kernel = np.ones((radius * 2 + 1, radius * 2 + 1), np.uint8)
    return cv2.erode(mask.astype(np.uint8), kernel, iterations=1) > 0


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
    grad10 = smc.local_contrast_mask(gray, 8, 10, "gradient")
    grad8 = smc.local_contrast_mask(gray, 8, 8, "gradient")
    abs6 = smc.local_contrast_mask(gray, 8, 6, "absmean")
    tb9 = smc.local_contrast_mask(gray, 8, 9, "tophat_blackhat")
    dark = wolf12 | sau20 | sau6
    return {
        "dark": dark,
        "cell": cell,
        "raw": dark | cell,
        "strict": dark | (cell & grad10) | (tb9 & abs6),
        "soft": dark | cell | (grad8 & (abs6 | tb9)),
        "edge": dark | (grad10 & abs6),
        "grad10": grad10,
        "abs6": abs6,
        "tb9": tb9,
    }


def current_best_mask(gray, evidence):
    base_mode, options = probe.parse_mode(BASE_MODE)
    transform = probe.support_clip_wolf_box(base_mode)
    base = probe.build_current_best(gray, transform, options)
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


def projection_valley_cut(mask, support, min_area, min_bbox_ratio, band, trough, support_trough, depth):
    current = mask
    for _ in range(depth):
        current = smc.projection_grid_split_evidence_gated(
            current,
            support,
            min_area=min_area,
            min_extent=64,
            min_bbox_ratio=min_bbox_ratio,
            band=band,
            trough_ratio=trough,
            support_trough_ratio=support_trough,
            depth=1,
            edge_margin_frac=0.03,
            require_touching_frame=False,
        )
    return smc.remove_small_components(current, 256)


def eroded_seed_corridor_cut(
    mask,
    support,
    min_area,
    min_bbox_ratio,
    erode_radius,
    cut_radius,
    max_corridor_support,
    min_seed_area,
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
        seeds = erode_bool(comp, erode_radius)
        seed_count, seed_labels, seed_stats = smc.cc(seeds)
        keep_seed_labels = [
            seed_label
            for seed_label in range(1, seed_count)
            if int(seed_stats[seed_label, cv2.CC_STAT_AREA]) >= min_seed_area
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
        if cut_radius > 0:
            boundary = smc.dilate_bool(boundary, cut_radius)
        corridor = boundary & comp
        if int(corridor.sum()) < 16:
            continue
        support_density = int((support[y : y + h, x : x + w] & corridor).sum()) / max(
            1, int(corridor.sum())
        )
        if support_density > max_corridor_support:
            continue
        crop = out[y : y + h, x : x + w]
        crop[corridor] = False
    return smc.remove_small_components(out, 256)


def distance_watershed_boundary_cut(
    mask,
    support,
    min_area,
    min_bbox_ratio,
    peak_ratio,
    cut_radius,
    max_boundary_support,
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
        peak = float(dist.max())
        if peak < 3.0:
            continue
        seeds = (dist >= peak * peak_ratio) & comp
        seed_count, seed_labels, seed_stats = smc.cc(seeds)
        keep_seed_labels = [
            seed_label
            for seed_label in range(1, seed_count)
            if int(seed_stats[seed_label, cv2.CC_STAT_AREA]) >= 32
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
        boundary[:, 1:] |= (nearest[:, 1:] != nearest[:, :-1]) & (nearest[:, 1:] > 0) & (nearest[:, :-1] > 0)
        boundary[:, :-1] |= (nearest[:, 1:] != nearest[:, :-1]) & (nearest[:, 1:] > 0) & (nearest[:, :-1] > 0)
        boundary[1:, :] |= (nearest[1:, :] != nearest[:-1, :]) & (nearest[1:, :] > 0) & (nearest[:-1, :] > 0)
        boundary[:-1, :] |= (nearest[1:, :] != nearest[:-1, :]) & (nearest[1:, :] > 0) & (nearest[:-1, :] > 0)
        if cut_radius > 0:
            boundary = smc.dilate_bool(boundary, cut_radius)
        corridor = boundary & comp
        support_density = int((support[y : y + h, x : x + w] & corridor).sum()) / max(
            1, int(corridor.sum())
        )
        if support_density > max_boundary_support:
            continue
        crop = out[y : y + h, x : x + w]
        crop[corridor] = False
    return smc.remove_small_components(out, 256)


def runlength_antibridge_cut(
    mask,
    support,
    min_area,
    min_bbox_ratio,
    max_proj_ratio,
    max_support_ratio,
    band,
    min_gap,
    max_cuts_per_axis,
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
        support_crop = support[y : y + h, x : x + w] & comp
        edited = comp.copy()
        for axis, extent in ((0, w), (1, h)):
            proj = comp.sum(axis=0 if axis == 0 else 1).astype(np.float32)
            support_proj = support_crop.sum(axis=0 if axis == 0 else 1).astype(np.float32)
            positive = proj[proj > 0]
            support_positive = support_proj[support_proj > 0]
            if positive.size == 0 or support_positive.size == 0:
                continue
            median = float(np.median(positive))
            support_median = float(np.median(support_positive))
            valleys = np.where(
                (proj > 0)
                & (proj <= median * max_proj_ratio)
                & (support_proj <= support_median * max_support_ratio)
            )[0]
            if valleys.size == 0:
                continue
            centers = []
            start = int(valleys[0])
            prev = int(valleys[0])
            for value in valleys[1:]:
                value = int(value)
                if value == prev + 1:
                    prev = value
                    continue
                centers.append((start + prev) // 2)
                start = prev = value
            centers.append((start + prev) // 2)
            selected = []
            for center in sorted(centers, key=lambda idx: proj[idx]):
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
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[edited] = True
    return smc.remove_small_components(out, 256)


def clip_large_frame_to_support(mask, support, min_area, min_bbox_ratio, grow):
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
        touches = x == 0 or y == 0 or x + w == cols or y + h == rows
        if not touches or area < min_area or (w * h) / frame_area < min_bbox_ratio:
            continue
        comp = labels[y : y + h, x : x + w] == label
        kept = grown[y : y + h, x : x + w] & comp
        if int(kept.sum()) < 256:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[kept] = True
    return smc.remove_small_components(out, 256)


def variants(base, evidence):
    yield BASE_VARIANT, base
    for support_name in ("strict", "soft", "edge"):
        support = evidence[support_name]
        for min_bbox, band, trough, support_trough, depth in (
            (0.020, 3, 0.22, 0.30, 2),
            (0.020, 4, 0.25, 0.35, 2),
            (0.050, 5, 0.30, 0.40, 3),
            (0.080, 6, 0.32, 0.42, 3),
        ):
            name = (
                f"projvalley_{support_name}_bb{int(min_bbox*1000):03d}"
                f"_b{band}_t{int(trough*100):02d}_st{int(support_trough*100):02d}_d{depth}"
            )
            yield name, projection_valley_cut(base, support, 4096, min_bbox, band, trough, support_trough, depth)
    for support_name in ("strict", "soft"):
        support = evidence[support_name]
        for erode_radius, cut_radius, max_support in ((2, 1, 0.25), (3, 1, 0.30), (3, 2, 0.35), (4, 2, 0.40)):
            name = (
                f"erodeseedcorridor_{support_name}_e{erode_radius}_c{cut_radius}"
                f"_s{int(max_support*100):02d}"
            )
            yield name, eroded_seed_corridor_cut(
                base,
                support,
                min_area=4096,
                min_bbox_ratio=0.015,
                erode_radius=erode_radius,
                cut_radius=cut_radius,
                max_corridor_support=max_support,
                min_seed_area=48,
            )
    for support_name in ("strict", "soft"):
        support = evidence[support_name]
        for peak_ratio, cut_radius, max_support in ((0.55, 1, 0.25), (0.50, 1, 0.30), (0.45, 2, 0.35)):
            name = (
                f"distwatershed_{support_name}_p{int(peak_ratio*100):02d}"
                f"_c{cut_radius}_s{int(max_support*100):02d}"
            )
            yield name, distance_watershed_boundary_cut(
                base,
                support,
                min_area=4096,
                min_bbox_ratio=0.015,
                peak_ratio=peak_ratio,
                cut_radius=cut_radius,
                max_boundary_support=max_support,
            )
    for support_name in ("strict", "soft"):
        support = evidence[support_name]
        for proj_ratio, support_ratio, band in ((0.18, 0.25, 2), (0.22, 0.30, 3), (0.28, 0.36, 4)):
            name = (
                f"runanti_{support_name}_p{int(proj_ratio*100):02d}"
                f"_s{int(support_ratio*100):02d}_b{band}"
            )
            yield name, runlength_antibridge_cut(
                base,
                support,
                min_area=4096,
                min_bbox_ratio=0.015,
                max_proj_ratio=proj_ratio,
                max_support_ratio=support_ratio,
                band=band,
                min_gap=max(16, band * 5),
                max_cuts_per_axis=6,
            )
    for support_name, grow in (("strict", 6), ("strict", 10), ("soft", 6), ("soft", 10)):
        name = f"frameclip_{support_name}_g{grow}_bb020"
        yield name, clip_large_frame_to_support(
            base,
            evidence[support_name],
            min_area=10000,
            min_bbox_ratio=0.020,
            grow=grow,
        )


def summarize(rows):
    by_variant = {}
    for row in rows:
        by_variant.setdefault(row["variant"], []).append(row)
    out = []
    for variant, items in by_variant.items():
        def vals(key):
            return [float(item[key]) for item in items]

        out.append(
            {
                "variant": variant,
                "score_avg": sum(vals("score")) / len(items),
                "score_p05": smc.percentile(vals("score"), 0.05),
                "solid_recall_avg": sum(vals("solid_recall")) / len(items),
                "solid_recall_p05": smc.percentile(vals("solid_recall"), 0.05),
                "solid_precision_avg": sum(vals("solid_precision")) / len(items),
                "marker_recall_avg": sum(vals("marker_recall")) / len(items),
                "row_run_ratio_p95": smc.percentile(vals("row_run_ratio"), 0.95),
                "pixel_ratio_p95": smc.percentile(vals("pixel_ratio"), 0.95),
                "far_fp_ratio_p95": smc.percentile(vals("far_fp_ratio"), 0.95),
                "merged_extra_tags_sum": sum(vals("merged_extra_tags")),
                "missed_components_sum": sum(vals("missed_components")),
                "weak_components_sum": sum(vals("weak_components")),
                "large_noise_components_sum": sum(vals("large_noise_components")),
                "overlap_noisy_components_sum": sum(vals("overlap_noisy_components")),
                "overlap_large_fp_components_sum": sum(vals("overlap_large_fp_components")),
                "slab_component_count_sum": sum(vals("slab_component_count")),
                "pure_noise_area_sum": sum(vals("pure_noise_area")),
                "pure_noise_area_ratio_p95": smc.percentile(vals("pure_noise_area_ratio"), 0.95),
                "frames_solid_recall_lt_90": sum(1 for value in vals("solid_recall") if value < 0.90),
            }
        )
    out.sort(
        key=lambda row: (
            -row["score_avg"],
            row["merged_extra_tags_sum"],
            row["slab_component_count_sum"],
            row["missed_components_sum"],
        )
    )
    return out


def format_row(row):
    formatted = {}
    for key, value in row.items():
        if isinstance(value, float):
            formatted[key] = f"{value:.6f}"
        else:
            formatted[key] = value
    return formatted


def select_sheet_variant(summaries, baseline):
    for row in summaries:
        if row["variant"] == BASE_VARIANT:
            continue
        beats_score = row["score_avg"] > baseline["score_avg"]
        no_new_misses = row["missed_components_sum"] <= baseline["missed_components_sum"]
        material_slab_drop = (
            row["merged_extra_tags_sum"] <= baseline["merged_extra_tags_sum"] - 4
            or row["slab_component_count_sum"] <= baseline["slab_component_count_sum"] - 2
            or row["large_noise_components_sum"] <= baseline["large_noise_components_sum"] - 20
        )
        recall_ok = row["solid_recall_avg"] >= baseline["solid_recall_avg"] - 0.001
        if beats_score or (no_new_misses and recall_ok and material_slab_drop):
            return row["variant"]
    return BASE_VARIANT


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--images", default="testing/aruco16h5_webcam_cases")
    parser.add_argument("--golden-root", default="target/golden_masks_geometry_darkmodules_20260625_234545")
    parser.add_argument("--out-dir", required=True)
    parser.add_argument("--sheet-cols", type=int, default=4)
    parser.add_argument("--sheet-thumb-w", type=int, default=240)
    args = parser.parse_args()

    image_root = Path(args.images)
    golden_root = Path(args.golden_root)
    out_dir = Path(args.out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)

    detail_rows = []
    sheet_cache = {}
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
        evidence = evidence_maps(gray)
        base = current_best_mask(gray, evidence)
        for variant, candidate in variants(base, evidence):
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
            if label in smc.ORDER:
                sheet_cache.setdefault(variant, {})[label] = (label, gray, solid, marker, candidate, metrics)

    smc.write_csv(out_dir / "bridge_slab_detail.csv", detail_rows)
    summaries = summarize(detail_rows)
    summary_rows = [format_row(row) for row in summaries]
    smc.write_csv(out_dir / "bridge_slab_summary.csv", summary_rows)

    baseline = next(row for row in summaries if row["variant"] == BASE_VARIANT)
    sheet_variant = select_sheet_variant(summaries, baseline)
    items_by_label = sheet_cache.get(sheet_variant, {})
    sheet_items = [items_by_label[label] for label in smc.ORDER if label in items_by_label]
    sheet_path = out_dir / f"{smc.safe_variant_filename(sheet_variant)}_all78_sheet.png"
    smc.make_sheet(sheet_items, sheet_path, cols=args.sheet_cols, thumb_w=args.sheet_thumb_w)

    print(
        "baseline {variant} score {score_avg:.3f} rec {solid_recall_avg:.6f} "
        "prec {solid_precision_avg:.6f} marker {marker_recall_avg:.6f} miss {missed_components_sum:.0f} "
        "weak {weak_components_sum:.0f} noise {large_noise_components_sum:.0f} "
        "merge {merged_extra_tags_sum:.0f} slabs {slab_component_count_sum:.0f} "
        "pure {pure_noise_area_sum:.0f}".format(**baseline)
    )
    for row in summaries[:20]:
        print(
            "{variant} score {score_avg:.3f} rec {solid_recall_avg:.6f} "
            "prec {solid_precision_avg:.6f} marker {marker_recall_avg:.6f} miss {missed_components_sum:.0f} "
            "weak {weak_components_sum:.0f} noise {large_noise_components_sum:.0f} "
            "overlap {overlap_noisy_components_sum:.0f} merge {merged_extra_tags_sum:.0f} "
            "slabs {slab_component_count_sum:.0f} pure {pure_noise_area_sum:.0f} "
            "row95 {row_run_ratio_p95:.3f} pix95 {pixel_ratio_p95:.3f}".format(**row)
        )
    print(f"sheet_variant {sheet_variant}")
    print(f"out_dir {out_dir}")
    print(f"sheet {sheet_path}")


if __name__ == "__main__":
    main()
