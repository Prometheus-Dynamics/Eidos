#!/usr/bin/env python3
import argparse
import csv
import importlib.util
from pathlib import Path

import cv2
import numpy as np


ROOT = Path(__file__).resolve().parents[1]
BASE_VARIANT = (
    "anchorpad75_rulechain_marker_r1_gentle_then_aggr_rg2_prunesoft_a256_md02_sd08"
    "_edgeprune_b020_rr8_t2_assocstrict_c12_p0_s6_d050_k35_xb04_csd020_prunemd040"
)


def load_module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


smc = load_module("score_mask_candidates", ROOT / "tools" / "score_mask_candidates.py")
probe = load_module("probe_component_excess_cleanup", ROOT / "tools" / "probe_component_excess_cleanup.py")
dual = load_module("evaluate_dual_golden_mask_quality", ROOT / "tools" / "evaluate_dual_golden_mask_quality.py")


def csv_value(value):
    return f"{value:.6f}" if isinstance(value, float) else value


def baseline_candidate(gray):
    return next(candidate for name, candidate in probe.candidate_variants(gray, wanted=BASE_VARIANT) if name == BASE_VARIANT)


def component_densities(comp, y, x, h, w, supports):
    area = max(1, int(comp.sum()))
    return {
        key: int((support[y : y + h, x : x + w] & comp).sum()) / area
        for key, support in supports.items()
    }


def high_bbox_low_marker_prune(mask, supports, min_area, min_bbox_ratio, max_marker_density, max_strict_density):
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    edits = 0
    removed = 0
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < min_area or (w * h) / frame_area < min_bbox_ratio:
            continue
        comp = labels[y : y + h, x : x + w] == label
        dens = component_densities(comp, y, x, h, w, supports)
        if dens["marker"] > max_marker_density or dens["strict"] > max_strict_density:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        edits += 1
        removed += area
    return smc.remove_small_components(out, 256), edits, removed


def border_high_bbox_low_marker_prune(
    mask,
    gray,
    supports,
    min_area,
    min_bbox_ratio,
    max_marker_density,
    max_soft_density,
    max_strict_density,
    min_touches,
    min_row_runs_per_kpx,
    min_edge_density,
    max_fill,
):
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    edits = 0
    removed = 0
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        touches = int(x == 0) + int(y == 0) + int(x + w == mask.shape[1]) + int(y + h == mask.shape[0])
        if area < min_area or (w * h) / frame_area < min_bbox_ratio or touches < min_touches:
            continue
        comp = labels[y : y + h, x : x + w] == label
        fill = area / max(1, w * h)
        if fill > max_fill:
            continue
        dens = component_densities(comp, y, x, h, w, supports)
        if (
            dens["marker"] > max_marker_density
            or dens["soft"] > max_soft_density
            or dens["strict"] > max_strict_density
        ):
            continue
        row_runs = smc.row_run_count(comp) * 1000.0 / max(1, area)
        if row_runs < min_row_runs_per_kpx:
            continue
        crop_gray = gray[y : y + h, x : x + w].astype(np.int16)
        edge = np.zeros(comp.shape, bool)
        if w > 1:
            horizontal = np.abs(np.diff(crop_gray, axis=1)) >= 12
            edge[:, 1:] |= horizontal
            edge[:, :-1] |= horizontal
        if h > 1:
            vertical = np.abs(np.diff(crop_gray, axis=0)) >= 12
            edge[1:, :] |= vertical
            edge[:-1, :] |= vertical
        edge_density = int((edge & comp).sum()) / max(1, area)
        if edge_density < min_edge_density:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        edits += 1
        removed += area
    return smc.remove_small_components(out, 256), edits, removed


def low_marker_noise_prune(
    mask,
    supports,
    min_area,
    max_area,
    max_bbox_ratio,
    max_marker_density,
    max_soft_density,
    max_strict_density,
    min_row_runs_per_kpx=0.0,
):
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    edits = 0
    removed = 0
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < min_area or area > max_area or (w * h) / frame_area > max_bbox_ratio:
            continue
        comp = labels[y : y + h, x : x + w] == label
        dens = component_densities(comp, y, x, h, w, supports)
        if (
            dens["marker"] > max_marker_density
            or dens["soft"] > max_soft_density
            or dens["strict"] > max_strict_density
        ):
            continue
        row_runs = smc.row_run_count(comp) * 1000.0 / max(1, area)
        if row_runs < min_row_runs_per_kpx:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        edits += 1
        removed += area
    return smc.remove_small_components(out, 256), edits, removed


def low_marker_lane_split(
    mask,
    supports,
    min_area,
    min_bbox_ratio,
    band,
    max_marker_ratio,
    min_keep_fraction,
    max_removed_marker_density,
    max_cuts_per_axis,
    min_gap,
):
    marker = supports["marker"]
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    edits = 0
    removed = 0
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
        edited = comp.copy()
        cuts = 0
        for axis, extent in ((0, w), (1, h)):
            proj = comp.sum(axis=0 if axis == 0 else 1).astype(np.float32)
            marker_proj = marker_comp.sum(axis=0 if axis == 0 else 1).astype(np.float32)
            ratio = np.divide(marker_proj, proj, out=np.ones_like(marker_proj), where=proj > 0)
            if extent >= 32:
                kernel = np.ones(5, np.float32) / 5.0
                ratio = np.convolve(ratio, kernel, mode="same")
            positive = np.where(proj > 0)[0]
            if positive.size < min_gap * 2:
                continue
            margin = max(band + 2, int(extent * 0.04))
            interior = positive[(positive >= positive.min() + margin) & (positive <= positive.max() - margin)]
            candidates = interior[ratio[interior] <= max_marker_ratio]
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
                centers.append(int(segment[int(np.argmin(ratio[segment]))]))
            selected = []
            for center in sorted(centers, key=lambda idx: float(ratio[idx])):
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
        kept = int(edited.sum())
        if kept < max(256, int(area * min_keep_fraction)):
            continue
        removed_mask = comp & ~edited
        removed_count = int(removed_mask.sum())
        removed_marker_density = int((removed_mask & marker_comp).sum()) / max(1, removed_count)
        if removed_marker_density > max_removed_marker_density:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[edited] = True
        edits += 1
        removed += removed_count
    return smc.remove_small_components(out, 256), edits, removed


def guarded_low_marker_lane_split(
    mask,
    supports,
    min_area,
    min_bbox_ratio,
    max_component_strict_density,
    max_component_marker_density,
    max_fill,
    band,
    max_marker_ratio,
    min_keep_fraction,
    max_removed_marker_density,
):
    marker = supports["marker"]
    count, labels, stats = smc.cc(mask)
    out = mask.copy()
    frame_area = mask.size
    edits = 0
    removed = 0
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < min_area or (w * h) / frame_area < min_bbox_ratio:
            continue
        comp = labels[y : y + h, x : x + w] == label
        dens = component_densities(comp, y, x, h, w, supports)
        fill = area / max(1, w * h)
        if (
            dens["strict"] > max_component_strict_density
            or dens["marker"] > max_component_marker_density
            or fill > max_fill
        ):
            continue
        marker_comp = marker[y : y + h, x : x + w] & comp
        edited = comp.copy()
        cuts = 0
        for axis, extent in ((0, w), (1, h)):
            proj = comp.sum(axis=0 if axis == 0 else 1).astype(np.float32)
            marker_proj = marker_comp.sum(axis=0 if axis == 0 else 1).astype(np.float32)
            ratio = np.divide(marker_proj, proj, out=np.ones_like(marker_proj), where=proj > 0)
            if extent >= 32:
                ratio = np.convolve(ratio, np.ones(5, np.float32) / 5.0, mode="same")
            positive = np.where(proj > 0)[0]
            if positive.size < 96:
                continue
            margin = max(band + 2, int(extent * 0.04))
            interior = positive[(positive >= positive.min() + margin) & (positive <= positive.max() - margin)]
            candidates = interior[ratio[interior] <= max_marker_ratio]
            if candidates.size == 0:
                continue
            center = int(candidates[int(np.argmin(ratio[candidates]))])
            if axis == 0:
                edited[:, max(0, center - band) : min(w, center + band + 1)] = False
            else:
                edited[max(0, center - band) : min(h, center + band + 1), :] = False
            cuts += 1
        if cuts == 0:
            continue
        kept = int(edited.sum())
        if kept < max(256, int(area * min_keep_fraction)):
            continue
        removed_mask = comp & ~edited
        removed_count = int(removed_mask.sum())
        removed_marker_density = int((removed_mask & marker_comp).sum()) / max(1, removed_count)
        if removed_marker_density > max_removed_marker_density:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[edited] = True
        edits += 1
        removed += removed_count
    return smc.remove_small_components(out, 256), edits, removed


def variants(gray):
    _core, evidence, _pruned, _anchorbox = probe.anchor.base_pipeline(gray)
    base = baseline_candidate(gray)
    supports = {kind: probe.support_mask(evidence, kind) for kind in ("marker", "soft", "strict")}
    yield BASE_VARIANT, base, {"edits": 0, "removed_pixels": 0}

    for max_marker, max_strict in ((0.30, 0.25), (0.35, 0.30), (0.40, 0.35), (0.45, 0.40)):
        candidate, edits, removed = high_bbox_low_marker_prune(
            base,
            supports,
            min_area=12000,
            min_bbox_ratio=0.050,
            max_marker_density=max_marker,
            max_strict_density=max_strict,
        )
        yield (
            f"big_lowmarker_prune_md{int(max_marker*100):02d}_st{int(max_strict*100):02d}",
            candidate,
            {"edits": edits, "removed_pixels": removed},
        )

    for max_marker, max_soft, max_strict, touches, min_edge, max_fill in (
        (0.30, 0.55, 0.25, 1, 0.030, 0.90),
        (0.36, 0.62, 0.32, 1, 0.030, 0.90),
        (0.40, 0.66, 0.36, 1, 0.030, 0.90),
        (0.40, 0.66, 0.36, 1, 0.060, 0.90),
        (0.40, 0.66, 0.36, 1, 0.030, 0.75),
        (0.36, 0.62, 0.32, 2, 0.030, 0.90),
    ):
        candidate, edits, removed = border_high_bbox_low_marker_prune(
            base,
            gray,
            supports,
            min_area=12000,
            min_bbox_ratio=0.050,
            max_marker_density=max_marker,
            max_soft_density=max_soft,
            max_strict_density=max_strict,
            min_touches=touches,
            min_row_runs_per_kpx=10.0,
            min_edge_density=min_edge,
            max_fill=max_fill,
        )
        yield (
            f"border_big_prune_md{int(max_marker*100):02d}_sd{int(max_soft*100):02d}"
            f"_st{int(max_strict*100):02d}_t{touches}_e{int(min_edge*1000):03d}_f{int(max_fill*100):02d}",
            candidate,
            {"edits": edits, "removed_pixels": removed},
        )

    for max_marker, max_soft, max_strict in (
        (0.06, 0.25, 0.04),
        (0.10, 0.32, 0.08),
        (0.14, 0.36, 0.10),
        (0.18, 0.40, 0.12),
        (0.25, 0.55, 0.20),
        (0.32, 0.62, 0.28),
        (0.40, 0.70, 0.35),
    ):
        candidate, edits, removed = low_marker_noise_prune(
            base,
            supports,
            min_area=256,
            max_area=8000,
            max_bbox_ratio=0.012,
            max_marker_density=max_marker,
            max_soft_density=max_soft,
            max_strict_density=max_strict,
            min_row_runs_per_kpx=10.0,
        )
        yield (
            f"small_noise_prune_md{int(max_marker*100):02d}_sd{int(max_soft*100):02d}_st{int(max_strict*100):02d}",
            candidate,
            {"edits": edits, "removed_pixels": removed},
        )

    for band, max_marker_ratio, removed_marker, keep in (
        (2, 0.18, 0.22, 0.96),
        (2, 0.24, 0.28, 0.94),
        (3, 0.30, 0.34, 0.92),
    ):
        candidate, edits, removed = low_marker_lane_split(
            base,
            supports,
            min_area=30000,
            min_bbox_ratio=0.050,
            band=band,
            max_marker_ratio=max_marker_ratio,
            min_keep_fraction=keep,
            max_removed_marker_density=removed_marker,
            max_cuts_per_axis=2,
            min_gap=48,
        )
        yield (
            f"lane_marker_b{band}_mr{int(max_marker_ratio*100):02d}_rm{int(removed_marker*100):02d}_k{int(keep*100):02d}",
            candidate,
            {"edits": edits, "removed_pixels": removed},
        )

    for max_strict, max_marker, max_fill, ratio in (
        (0.43, 0.55, 0.75, 0.18),
        (0.43, 0.55, 0.80, 0.18),
        (0.46, 0.58, 0.75, 0.18),
        (0.43, 0.55, 0.75, 0.24),
    ):
        candidate, edits, removed = guarded_low_marker_lane_split(
            base,
            supports,
            min_area=30000,
            min_bbox_ratio=0.050,
            max_component_strict_density=max_strict,
            max_component_marker_density=max_marker,
            max_fill=max_fill,
            band=2,
            max_marker_ratio=ratio,
            min_keep_fraction=0.96,
            max_removed_marker_density=ratio + 0.04,
        )
        yield (
            f"lane_guard_st{int(max_strict*100):02d}_md{int(max_marker*100):02d}"
            f"_f{int(max_fill*100):02d}_mr{int(ratio*100):02d}",
            candidate,
            {"edits": edits, "removed_pixels": removed},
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
    args = parser.parse_args()

    args.out_dir.mkdir(parents=True, exist_ok=True)
    rows = []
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
        for variant, candidate, edit_metrics in variants(gray):
            metrics = smc.score_candidate(candidate, solid, marker, solid_labels, solid_stats, solid_count)
            metrics["strict_score"] = dual.strict_quality_score(metrics)
            rows.append(
                {
                    "label": label,
                    "variant": variant,
                    **{key: csv_value(value) for key, value in metrics.items()},
                    **edit_metrics,
                }
            )

    write_csv(args.out_dir / "topology_postfilter_detail.csv", rows)
    summary = summarize(rows)
    write_csv(args.out_dir / "topology_postfilter_summary.csv", summary)
    for row in summary[:20]:
        print(
            "{variant} strict {strict_score_avg:.3f} sr {solid_recall_avg:.6f} "
            "mr {marker_recall_avg:.6f} sp {solid_precision_avg:.6f} miss {missed_components_sum:.0f} "
            "weak {weak_components_sum:.0f} merge {merged_extra_tags_sum:.0f} slab {slab_component_count_sum:.0f} "
            "noise {large_noise_components_sum:.0f} overlap_noise {overlap_noisy_components_sum:.0f} "
            "pure {pure_noise_area_sum:.0f} edits {edits_sum:.0f} removed {removed_pixels_sum:.0f} "
            "row95 {row_run_ratio_p95:.3f}".format(**row)
        )
    print(args.out_dir)


if __name__ == "__main__":
    main()
