#!/usr/bin/env python3
import argparse
import csv
import importlib.util
from pathlib import Path

import cv2
import numpy as np


ROOT = Path(__file__).resolve().parents[1]
MODE = (
    "shadowclip_m08_tb20_hicellguard_r12+guard32b3+m8open5+finalopen3"
    "+cellslabdarkg18d26e20r6k03+cellslab2darkg58d30e20r6k03"
    "+wolftouchwolfg08x16r2k20m20e20"
)
BEST_VARIANT = (
    "anchorpad90_seedgrow_r14_rulechain_marker_r1_gentle_then_aggr_rg2"
    "_prunesoft_a256_md02_sd08_edgeprune_b020_rr8_t2"
    "_assocstrict_c12_p0_s6_d050_k35_xb04_csd020_prunemd040"
    "_zeronoise_f060_a3_sd040_elongnoise_a20000_ar3_sd040"
    "_protlane_marker_marker1_b2_r08_k995_m1"
    "_lane_marker_r18_b2_rm05_k98"
    "_lane_marker_r16_b2_rm02_k975"
    "_postlowfill_f55_sd50"
    "_rotrect_c2_s130_a4_k74"
    "_shapeprune_a5000_f30_ar25_e160"
    "_edgesmalldark_a2048_d28_m16"
    "_framefp_v1"
    "_isocell_a1024_c60_d20_abs45_rr35"
    "_edgestripsoft_g8_a4_A10000"
    "_lowabsring_a515_m10_r12"
    "_stricthalo_abs6d80_r60_r12"
    "_softlow_darkring_s50_d05_r12"
    "_brightedge_g180"
    "_residualmine_v1"
    "_lowfillmid_v1"
    "_thinedge_marker_g4"
    "_boxydc6close2_v1"
    "_overmaskdc_g40_a145_v1"
    "_isonoise_a1024_d20_v1"
    "_markerbbox_p8_v1"
)
FOCUS_LABELS = {
    "cap016",
    "cap004",
    "cap013",
    "m6",
    "cap006",
    "cap010",
    "j4",
    "j2",
    "n19",
    "n20",
    "cap015",
}


def load_module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


smc = load_module("score_mask_candidates", ROOT / "tools" / "score_mask_candidates.py")
probe = load_module("probe_component_excess_cleanup", ROOT / "tools" / "probe_component_excess_cleanup.py")
dual = load_module("evaluate_dual_golden_mask_quality", ROOT / "tools" / "evaluate_dual_golden_mask_quality.py")
probe.anchor.tgt.MODE = MODE
probe.tgt.MODE = MODE
probe.anchor.tgt.TIGHT_MODE = MODE + "+cell30fb18"
probe.tgt.TIGHT_MODE = MODE + "+cell30fb18"


def csv_value(value):
    return f"{value:.6f}" if isinstance(value, float) else value


def build_best(gray):
    return next(candidate for name, candidate in probe.candidate_variants(gray, wanted=BEST_VARIANT) if name == BEST_VARIANT)


def guarded_marker_lane_split(
    mask,
    evidence,
    *,
    band,
    max_marker_ratio,
    min_keep_fraction,
    max_removed_marker_density,
    max_cuts_per_axis,
    min_gap,
    min_area=8000,
    min_bbox_ratio=0.015,
):
    marker = probe.support_mask(evidence, "marker")
    protected = smc.dilate_bool(marker, 1)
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
        marker_comp = marker[y : y + h, x : x + w] & comp
        protect_comp = protected[y : y + h, x : x + w]
        edited = comp.copy()
        cuts = 0

        for axis, extent in ((0, w), (1, h)):
            proj = comp.sum(axis=0 if axis == 0 else 1).astype(np.float32)
            marker_proj = marker_comp.sum(axis=0 if axis == 0 else 1).astype(np.float32)
            protect_proj = protect_comp.sum(axis=0 if axis == 0 else 1).astype(np.float32)
            marker_ratio = np.divide(marker_proj, proj, out=np.ones_like(marker_proj), where=proj > 0)
            protect_ratio = np.divide(protect_proj, proj, out=np.ones_like(protect_proj), where=proj > 0)
            if extent >= 32:
                kernel = np.ones(5, np.float32) / 5.0
                marker_ratio = np.convolve(marker_ratio, kernel, mode="same")
                protect_ratio = np.convolve(protect_ratio, kernel, mode="same")

            positive = np.where(proj > 0)[0]
            if positive.size < min_gap * 2:
                continue
            margin = max(band + 2, int(extent * 0.025))
            interior = positive[
                (positive >= positive.min() + margin) & (positive <= positive.max() - margin)
            ]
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
        if smc.cc(edited)[0] <= smc.cc(comp)[0]:
            continue

        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[edited] = True
        edits += 1
        removed_pixels += removed_count

    return smc.remove_small_components(out, 256), {"edits": edits, "removed_pixels": removed_pixels}


def variants(base, evidence):
    yield BEST_VARIANT, base, {"edits": 0, "removed_pixels": 0}
    specs = (
        ("lane_marker_r18_b2_rm05_k98", 2, 0.18, 0.98, 0.05, 4, 36),
        ("lane_marker_r18_b2_rm02_k985", 2, 0.18, 0.985, 0.02, 4, 36),
        ("lane_marker_r24_b2_rm05_k97", 2, 0.24, 0.97, 0.05, 4, 36),
        ("lane_marker_r30_b2_rm08_k96", 2, 0.30, 0.96, 0.08, 5, 36),
        ("lane_marker_r35_b2_rm12_k94_g24", 2, 0.35, 0.94, 0.12, 8, 24),
        ("lane_marker_r40_b2_rm15_k92_g24", 2, 0.40, 0.92, 0.15, 8, 24),
        ("lane_marker_r45_b3_rm18_k90_g24", 3, 0.45, 0.90, 0.18, 8, 24),
        ("lane_marker_r50_b3_rm22_k88_g20", 3, 0.50, 0.88, 0.22, 10, 20),
    )
    for name, band, ratio, keep, removed_marker, max_cuts, min_gap in specs:
        candidate, edit_metrics = guarded_marker_lane_split(
            base,
            evidence,
            band=band,
            max_marker_ratio=ratio,
            min_keep_fraction=keep,
            max_removed_marker_density=removed_marker,
            max_cuts_per_axis=max_cuts,
            min_gap=min_gap,
        )
        yield name, candidate, edit_metrics


def component_rows(label, candidate, solid_labels, evidence):
    supports = {kind: probe.support_mask(evidence, kind) for kind in ("marker", "soft", "strict")}
    count, labels, stats = smc.cc(candidate)
    rows = []
    for component_label in range(1, count):
        x = int(stats[component_label, cv2.CC_STAT_LEFT])
        y = int(stats[component_label, cv2.CC_STAT_TOP])
        w = int(stats[component_label, cv2.CC_STAT_WIDTH])
        h = int(stats[component_label, cv2.CC_STAT_HEIGHT])
        area = int(stats[component_label, cv2.CC_STAT_AREA])
        comp = labels[y : y + h, x : x + w] == component_label
        overlapped = np.unique(solid_labels[y : y + h, x : x + w][comp])
        overlapped = overlapped[overlapped != 0]
        if overlapped.size <= 1:
            continue
        row = {
            "label": label,
            "component_label": component_label,
            "overlapped_solid_components": int(overlapped.size),
            "area": area,
            "x": x,
            "y": y,
            "w": w,
            "h": h,
            "bbox_ratio": (w * h) / candidate.size,
            "fill": area / max(1, w * h),
            "row_runs_per_kpx": smc.row_run_count(comp) * 1000.0 / max(1, area),
        }
        for kind, support in supports.items():
            crop = support[y : y + h, x : x + w] & comp
            support_count, support_labels, support_stats = smc.cc(crop)
            row[f"{kind}_density"] = int(crop.sum()) / max(1, area)
            row[f"{kind}_cc64"] = sum(
                1
                for support_label in range(1, support_count)
                if int(support_stats[support_label, cv2.CC_STAT_AREA]) >= 64
            )
        rows.append(row)
    return rows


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
                "frames": len(group),
                "strict_score_avg": sum(vals("strict_score")) / len(group),
                "strict_score_p05": smc.percentile(vals("strict_score"), 0.05),
                "score_avg": sum(vals("score")) / len(group),
                "solid_recall_avg": sum(vals("solid_recall")) / len(group),
                "marker_recall_avg": sum(vals("marker_recall")) / len(group),
                "solid_precision_avg": sum(vals("solid_precision")) / len(group),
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
                "edits_sum": sum(vals("edits")),
                "removed_pixels_sum": sum(vals("removed_pixels")),
            }
        )
    out.sort(key=lambda row: (-row["strict_score_avg"], row["missed_components_sum"], row["weak_components_sum"]))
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
    parser.add_argument("--sheet-worst", type=int, default=18)
    args = parser.parse_args()

    args.out_dir.mkdir(parents=True, exist_ok=True)
    detail_rows = []
    component_detail = []
    sheet_items = {}
    focus_sheet_items = {}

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
        _core, evidence, _pruned, _anchorbox = probe.anchor.base_pipeline(gray)
        base = build_best(gray)
        for variant, candidate, edit_metrics in variants(base, evidence):
            metrics = smc.score_candidate(candidate, solid, marker, solid_labels, solid_stats, solid_count)
            metrics["strict_score"] = dual.strict_quality_score(metrics)
            detail_rows.append(
                {
                    "label": label,
                    "variant": variant,
                    **{key: csv_value(value) for key, value in metrics.items()},
                    **edit_metrics,
                }
            )
            sheet_items.setdefault(variant, []).append((label, gray, solid, marker, candidate, metrics))
            if label in FOCUS_LABELS:
                focus_sheet_items.setdefault(variant, []).append((label, gray, solid, marker, candidate, metrics))
                for row in component_rows(label, candidate, solid_labels, evidence):
                    component_detail.append(
                        {
                            "variant": variant,
                            **{key: csv_value(value) for key, value in row.items()},
                        }
                    )

    write_csv(args.out_dir / "remaining_slab_split_detail.csv", detail_rows)
    summary = summarize(detail_rows)
    write_csv(args.out_dir / "remaining_slab_split_summary.csv", summary)
    write_csv(args.out_dir / "remaining_slab_focus_components.csv", component_detail)

    for row in summary:
        print(
            "{variant} strict {strict_score_avg:.3f} sr {solid_recall_avg:.6f} "
            "mr {marker_recall_avg:.6f} sp {solid_precision_avg:.6f} "
            "miss {missed_components_sum:.0f} weak {weak_components_sum:.0f} "
            "merge {merged_extra_tags_sum:.0f} slab {slab_component_count_sum:.0f} "
            "noise {large_noise_components_sum:.0f} overlap_noise {overlap_noisy_components_sum:.0f} "
            "edits {edits_sum:.0f} removed {removed_pixels_sum:.0f} "
            "pix95 {pixel_ratio_p95:.3f} row95 {row_run_ratio_p95:.3f}".format(**row)
        )

    for variant, items in sheet_items.items():
        ordered = sorted(items, key=lambda item: item[-1]["strict_score"])
        safe = variant.replace("/", "_").replace(":", "_").replace("+", "_")
        smc.make_sheet(
            ordered[: args.sheet_worst],
            args.out_dir / f"{safe}_worst{args.sheet_worst}_sheet.png",
            cols=3,
            thumb_w=320,
        )
        smc.make_sheet(
            focus_sheet_items.get(variant, []),
            args.out_dir / f"{safe}_focus_sheet.png",
            cols=2,
            thumb_w=380,
        )
    print(args.out_dir)


if __name__ == "__main__":
    main()
