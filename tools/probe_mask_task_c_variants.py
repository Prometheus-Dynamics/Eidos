#!/usr/bin/env python3
import argparse
import csv
import importlib.util
from datetime import datetime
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
pcb = load_module("probe_current_best_mask", ROOT / "tools" / "probe_current_best_mask.py")

EXACT_PROMOTED = (
    "focused_splitmerge_guard32seedpart3_m8open5_shadowcliptb20_safearea36_stripedge"
    "_projsplitgated_mb150_smallnonedge_seedwindow_m8_dark"
    "_anchcelltb_a2048_bb15_f35_90_ar60_180_ovf60_darkrr30"
    "_touchsplit_t28_b10_d3_then_t35_b10_d2_em02"
    "_supdelta_st55_a300_1800_f70_98_g94_abs40"
    "_elongrepair_bb085_dark45_abs00_edgelooseclean"
    "_darkgradrefined_mildlocal_touchsplit_lowdarkgradfill_edgefill_stripfill_clean256"
)


def local_dark_delta(gray, radius, min_delta, z_scale):
    mean, std = smc.box_mean_std(gray, radius)
    threshold = mean - min_delta - (std * z_scale)
    return gray.astype(np.float32) < threshold


def blackhat_score(gray, radius):
    kernel = np.ones((radius * 2 + 1, radius * 2 + 1), np.uint8)
    return cv2.morphologyEx(gray, cv2.MORPH_BLACKHAT, kernel)


def evidence_bundle(gray):
    stats_cache = {}
    sau20 = smc.close_bool(smc.dark_sauvola_mask(gray, 20, 0.15, 3), 3)
    sau6 = smc.close_bool(smc.dark_sauvola_mask(gray, 6, 0.35, 0), 3)
    wolf12 = smc.close_bool(smc.dark_wolf_mask(gray, 12, 0.20, 3), 3)
    dark = sau20 | sau6 | wolf12
    cell8 = smc.expand_cells(
        smc.cell_active(gray, stats_cache, 16, 8, "bright16", 8), gray.shape, 16, 8
    )
    cell10 = smc.expand_cells(
        smc.cell_active(gray, stats_cache, 16, 8, "bright16", 10), gray.shape, 16, 8
    )
    cell12 = smc.expand_cells(
        smc.cell_active(gray, stats_cache, 16, 8, "bright16", 12), gray.shape, 16, 8
    )
    grad10 = smc.local_contrast_mask(gray, 8, 10, "gradient")
    grad12 = smc.local_contrast_mask(gray, 8, 12, "gradient")
    abs6 = smc.local_contrast_mask(gray, 8, 6, "absmean")
    abs8 = smc.local_contrast_mask(gray, 8, 8, "absmean")
    tb7 = smc.local_contrast_mask(gray, 8, 7, "tophat_blackhat")
    tb9 = smc.local_contrast_mask(gray, 8, 9, "tophat_blackhat")
    tb11 = smc.local_contrast_mask(gray, 8, 11, "tophat_blackhat")
    ldd12 = local_dark_delta(gray, 12, 3.0, 0.55)
    ldd20 = local_dark_delta(gray, 20, 4.0, 0.45)
    black5_7 = blackhat_score(gray, 5) >= 7
    black8_9 = blackhat_score(gray, 8) >= 9
    support = dark | cell10 | (grad10 & (abs6 | tb9))
    return {
        "dark": dark,
        "cell8": cell8,
        "cell10": cell10,
        "cell12": cell12,
        "grad10": grad10,
        "grad12": grad12,
        "abs6": abs6,
        "abs8": abs8,
        "tb7": tb7,
        "tb9": tb9,
        "tb11": tb11,
        "ldd12": ldd12,
        "ldd20": ldd20,
        "black5_7": black5_7,
        "black8_9": black8_9,
        "support": support,
    }


def anchored_repair(base, source, ev, min_area=512, max_bbox=0.012, anchor_dilate=4):
    return smc.remove_small_components(
        smc.add_anchored_shape_components(
            base,
            smc.remove_small_components(source, 96),
            ev["dark"],
            min_area=min_area,
            max_bbox_ratio=max_bbox,
            min_fill_ratio=0.30,
            max_fill_ratio=0.96,
            min_aspect=0.45,
            max_aspect=2.40,
            min_overlap=24,
            max_overlap_fraction=0.92,
            max_run_guard_runs_per_kpx=48.0,
            anchor_dilate=anchor_dilate,
        ),
        256,
    )


def prune_or_compact_large_low_support(base, evidence, bbox_ratio, density, grow):
    compacted = smc.compact_low_evidence_components(
        base,
        evidence,
        large_bbox_ratio=bbox_ratio,
        min_evidence_density=density,
        evidence_grow=grow,
    )
    return smc.remove_small_components(compacted, 256)


def exact_promoted_candidate(gray):
    for variant, candidate in smc.candidate_masks(gray, EXACT_PROMOTED):
        if variant == EXACT_PROMOTED:
            return candidate
    raise RuntimeError(f"exact promoted candidate not generated: {EXACT_PROMOTED}")


def task_c_base_variants(base, ev, prefix):
    yield f"{prefix}_morph_open1", smc.remove_small_components(smc.open_bool(base, 1), 256)
    yield f"{prefix}_morph_close1_open1", smc.remove_small_components(
        smc.open_bool(smc.close_bool(base, 1), 1), 256
    )
    yield f"{prefix}_compact_support_bb012_d10_g4", prune_or_compact_large_low_support(
        base, ev["support"], 0.012, 0.10, 4
    )
    yield f"{prefix}_compact_support_bb020_d12_g6", prune_or_compact_large_low_support(
        base, ev["support"], 0.020, 0.12, 6
    )
    yield f"{prefix}_compact_darktb_bb012_d08_g4", prune_or_compact_large_low_support(
        base, ev["dark"] | ev["tb9"] | ev["abs6"], 0.012, 0.08, 4
    )
    for name, min_area, min_extent, min_bbox, band, trough, support_trough, depth in (
        ("postsplit_support_b6_t28_st35_d2", 4096, 96, 0.015, 6, 0.28, 0.35, 2),
        ("postsplit_support_b8_t30_st45_d2", 4096, 96, 0.015, 8, 0.30, 0.45, 2),
        ("postsplit_support_b10_t35_st55_d2", 4096, 96, 0.015, 10, 0.35, 0.55, 2),
        ("postsplit_loose_b6_t35_st55_d3", 2048, 64, 0.010, 6, 0.35, 0.55, 3),
    ):
        split = smc.projection_grid_split_evidence_gated(
            base,
            ev["support"],
            min_area=min_area,
            min_extent=min_extent,
            min_bbox_ratio=min_bbox,
            band=band,
            trough_ratio=trough,
            support_trough_ratio=support_trough,
            depth=depth,
            edge_margin_frac=0.02,
            require_touching_frame=True,
        )
        yield f"{prefix}_{name}", smc.remove_small_components(split, 256)

    source = ev["cell8"] & ev["grad10"] & (ev["abs6"] | ev["tb9"])
    yield f"{prefix}_tile8_grad_abs_or_tb_anchor", anchored_repair(base, source, ev)

    source = ev["cell12"] & ev["grad12"] & ev["abs8"] & (ev["tb9"] | ev["dark"])
    yield f"{prefix}_tile12_strong_gradabs_anchor", anchored_repair(base, source, ev)

    source = ev["cell10"] & ev["tb7"] & (ev["dark"] | ev["ldd12"])
    yield f"{prefix}_tb7_darkdelta_anchor", anchored_repair(base, source, ev)

    source = ev["cell10"] & ev["tb11"] & ev["grad10"] & (ev["dark"] | ev["ldd20"])
    yield f"{prefix}_tb11_grad_darkdelta_anchor", anchored_repair(base, source, ev)

    source = ev["cell10"] & (ev["black5_7"] | ev["black8_9"]) & ev["grad10"] & ev["abs6"]
    yield f"{prefix}_blackhat_mix_anchor", anchored_repair(base, source, ev)

    source = (ev["ldd12"] | ev["ldd20"]) & ev["grad10"] & (ev["abs6"] | ev["tb9"])
    yield f"{prefix}_local_dark_delta_grad_anchor", anchored_repair(base, source, ev)

    source = ev["cell8"] & (ev["tb9"] | ev["black5_7"]) & (ev["dark"] | ev["ldd12"])
    fused = smc.add_repair_components(
        base,
        smc.close_bool(source, 1),
        ev["support"],
        min_area=512,
        min_new_area=96,
        min_evidence_density=0.16,
        max_bbox_ratio=0.012,
        max_area_ratio=0.008,
        cover_dilate=3,
    )
    yield f"{prefix}_marker_body_fusion_tb_blackhat", smc.remove_small_components(fused, 256)


def task_c_candidates(gray, base_source):
    ev = evidence_bundle(gray)
    if base_source == "exact":
        base = exact_promoted_candidate(gray)
        yield "taskc_exact_reference_promoted", base
        yield from task_c_base_variants(base, ev, "taskc_exact")
        return

    shadow = pcb.support_clip_wolf_box("shadowclip_m08_tb20_r12")
    shadow_options = {"open_m8": 2}
    plain_options = {"open_m8": 2}

    plain = pcb.build_current_best(gray, None, plain_options)
    yield "taskc_reference_plain_m8open5", plain

    base = pcb.build_current_best(gray, shadow, shadow_options)
    yield "taskc_reference_shadowclip_m8open5", base

    for stage in (
        "dark_grad_refined",
        "dark_grad_mild",
        "final_touch_split",
        "low_dark_grad_fill",
        "edge_fill",
    ):
        yield (
            f"taskc_stage_shadow_m8open5_{stage}",
            pcb.build_current_best(gray, shadow, {**shadow_options, "return_stage": stage}),
        )

    yield from task_c_base_variants(base, ev, "taskc")


def summarize_detail(detail_rows):
    by_variant = {}
    for row in detail_rows:
        by_variant.setdefault(row["variant"], []).append(row)
    summary_rows = []
    for variant, rows in by_variant.items():
        def vals(key):
            return [float(row[key]) for row in rows]

        score = vals("score")
        solid_recall = vals("solid_recall")
        solid_precision = vals("solid_precision")
        marker_recall = vals("marker_recall")
        missed = vals("missed_components")
        weak = vals("weak_components")
        merged = vals("merged_extra_tags")
        slab = vals("slab_component_count")
        noise = vals("large_noise_components")
        overlap_noise = vals("overlap_noisy_components")
        row_ratio = vals("row_run_ratio")
        pixel_ratio = vals("pixel_ratio")
        far_fp = vals("far_fp_ratio")
        summary_rows.append(
            {
                "variant": variant,
                "score_avg": f"{sum(score) / len(score):.3f}",
                "score_p05": f"{smc.percentile(score, 0.05):.3f}",
                "solid_recall_avg": f"{sum(solid_recall) / len(solid_recall):.6f}",
                "solid_precision_avg": f"{sum(solid_precision) / len(solid_precision):.6f}",
                "marker_recall_avg": f"{sum(marker_recall) / len(marker_recall):.6f}",
                "missed_components_sum": f"{sum(missed):.0f}",
                "weak_components_sum": f"{sum(weak):.0f}",
                "merged_extra_tags_sum": f"{sum(merged):.0f}",
                "slab_component_count_sum": f"{sum(slab):.0f}",
                "large_noise_components_sum": f"{sum(noise):.0f}",
                "overlap_noisy_components_sum": f"{sum(overlap_noise):.0f}",
                "row_run_ratio_p95": f"{smc.percentile(row_ratio, 0.95):.3f}",
                "pixel_ratio_p95": f"{smc.percentile(pixel_ratio, 0.95):.3f}",
                "far_fp_ratio_p95": f"{smc.percentile(far_fp, 0.95):.3f}",
            }
        )
    summary_rows.sort(
        key=lambda row: (
            -float(row["score_avg"]),
            float(row["missed_components_sum"]),
            float(row["weak_components_sum"]),
            float(row["merged_extra_tags_sum"]),
            float(row["large_noise_components_sum"]),
        )
    )
    return summary_rows


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--images", default="testing/aruco16h5_webcam_cases")
    parser.add_argument(
        "--golden-root",
        default="target/golden_masks_geometry_darkmodules_20260625_234545",
    )
    parser.add_argument("--out-dir", default=None)
    parser.add_argument("--sheet-worst", type=int, default=0)
    parser.add_argument("--base-source", choices=("helper", "exact"), default="helper")
    args = parser.parse_args()

    image_root = Path(args.images)
    golden_root = Path(args.golden_root)
    if args.out_dir:
        out_dir = Path(args.out_dir)
    else:
        stamp = datetime.now().strftime("%Y%m%d_%H%M%S")
        out_dir = ROOT / "target" / f"task_c_mask_variants_{stamp}"
    out_dir.mkdir(parents=True, exist_ok=True)

    detail_rows = []
    worst_items = {}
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
        for variant, candidate in task_c_candidates(gray, args.base_source):
            metrics = smc.score_candidate(
                candidate, solid, marker, solid_labels, solid_stats, solid_count
            )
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
            if args.sheet_worst > 0:
                worst_items.setdefault(variant, []).append(
                    (metrics["score"], label, gray, solid, marker, candidate, metrics)
                )

    smc.write_csv(out_dir / "mask_candidate_detail.csv", detail_rows)
    summary_rows = summarize_detail(detail_rows)
    smc.write_csv(out_dir / "mask_candidate_summary.csv", summary_rows)

    if args.sheet_worst > 0 and summary_rows:
        best_variant = summary_rows[0]["variant"]
        items = [
            (label, gray, solid, marker, candidate, metrics)
            for _, label, gray, solid, marker, candidate, metrics in sorted(
                worst_items[best_variant], key=lambda item: item[0]
            )[: args.sheet_worst]
        ]
        smc.make_sheet(
            items,
            out_dir / f"{smc.safe_variant_filename(best_variant)}_worst{args.sheet_worst}_sheet.png",
        )

    print(out_dir)
    for row in summary_rows[:8]:
        print(
            "{variant} score {score_avg} miss {missed_components_sum} weak {weak_components_sum} "
            "merge {merged_extra_tags_sum} slab {slab_component_count_sum} "
            "noise {large_noise_components_sum} overlap_noise {overlap_noisy_components_sum} "
            "rec {solid_recall_avg} prec {solid_precision_avg} marker {marker_recall_avg}".format(
                **row
            )
        )


if __name__ == "__main__":
    main()
