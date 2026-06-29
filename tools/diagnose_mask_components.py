#!/usr/bin/env python3
import argparse
import csv
import importlib.util
from pathlib import Path

import cv2
import numpy as np


ROOT = Path(__file__).resolve().parents[1]
DEFAULT_CURRENT_MODE = "shadowclip_m08_tb20_hicellguard_r12+guard32b3+m8open5+finalopen3"
DEFAULT_BEST_VARIANT = (
    "tightreplace_bb05_tf35_g4_elong_softbody_prune1024_anchorbox_cluster_"
    "dark_grad_abs_o0_bb15_lx40_s20_p114"
)


def load_module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


smc = load_module("score_mask_candidates", ROOT / "tools" / "score_mask_candidates.py")
probe = load_module("probe_current_best_mask", ROOT / "tools" / "probe_current_best_mask.py")
targeted = load_module(
    "probe_mask_targeted_variants", ROOT / "tools" / "probe_mask_targeted_variants.py"
)


def write_csv(path, rows, fieldnames):
    path.parent.mkdir(parents=True, exist_ok=True)
    with open(path, "w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=fieldnames)
        writer.writeheader()
        writer.writerows(rows)


def col_run_count(binary):
    return smc.row_run_count(binary.T)


def ids_touched(labels_crop, mask):
    ids = np.unique(labels_crop[mask])
    return [int(v) for v in ids if int(v) != 0]


def evidence_density(evidence, key, y, h, x, w, comp, area):
    if key not in evidence:
        return 0.0
    return int((evidence[key][y : y + h, x : x + w] & comp).sum()) / max(1, area)


def build_current(gray, mode):
    base_mode, options = probe.parse_mode(mode)
    transform = probe.support_clip_wolf_box(base_mode)
    return probe.build_current_best(gray, transform, options), targeted.evidence_maps(gray)


def build_targeted_variant(gray, variant):
    core, evidence = targeted.current_safe_core(gray)
    tight_core, _ = targeted.core_for_mode(gray, targeted.TIGHT_MODE)
    for name, candidate in targeted.build_focused_cluster_variants(core, evidence, tight_core):
        if name == variant:
            return candidate, evidence
    for name, candidate in targeted.build_variants(core, evidence, tight_core):
        if name == variant:
            return candidate, evidence
    raise RuntimeError(f"targeted variant not found: {variant}")


def component_rows(
    image_id,
    variant,
    candidate,
    solid,
    marker,
    solid_labels,
    solid_stats,
    marker_labels,
    marker_stats,
    evidence,
):
    count, labels, stats = smc.cc(candidate)
    frame_area = candidate.size
    rows = []
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area <= 0:
            continue
        bbox_area = max(1, w * h)
        comp = labels[y : y + h, x : x + w] == label

        solid_crop = solid[y : y + h, x : x + w]
        marker_crop = marker[y : y + h, x : x + w]
        solid_ids = ids_touched(solid_labels[y : y + h, x : x + w], comp)
        marker_ids = ids_touched(marker_labels[y : y + h, x : x + w], comp)
        solid_overlap = int((solid_crop & comp).sum())
        marker_overlap = int((marker_crop & comp).sum())
        fp_pixels = area - solid_overlap
        marker_fp_pixels = area - marker_overlap

        golden_area = sum(int(solid_stats[i, cv2.CC_STAT_AREA]) for i in solid_ids)
        marker_golden_area = sum(int(marker_stats[i, cv2.CC_STAT_AREA]) for i in marker_ids)
        component_excess = area / max(1, golden_area)
        marker_component_excess = area / max(1, marker_golden_area)
        bbox_ratio = bbox_area / frame_area
        fill = area / bbox_area
        aspect = w / max(1, h)
        aspect_long = max(aspect, 1.0 / max(aspect, 1e-9))
        row_runs = smc.row_run_count(comp)
        col_runs = col_run_count(comp)
        row_runs_per_kpx = row_runs * 1000.0 / max(1, area)
        col_runs_per_kpx = col_runs * 1000.0 / max(1, area)
        solid_overlap_fraction = solid_overlap / max(1, area)
        marker_overlap_fraction = marker_overlap / max(1, area)
        solid_coverage_of_touched = solid_overlap / max(1, golden_area)
        marker_coverage_of_touched = marker_overlap / max(1, marker_golden_area)

        slab_flag = int(
            len(solid_ids) >= 8
            or (len(solid_ids) >= 4 and (bbox_ratio >= 0.12 or component_excess >= 2.0))
        )
        merge_flag = int(len(solid_ids) > 1)
        marker_merge_flag = int(len(marker_ids) > 1)
        pure_noise_flag = int(len(solid_ids) == 0)
        large_noise_flag = int(pure_noise_flag and area >= 128)
        overlap_noisy_flag = int(fp_pixels >= 128 and fp_pixels / max(1, area) >= 0.35)
        overlap_large_fp_flag = int(golden_area > 0 and fp_pixels / golden_area >= 1.0 and fp_pixels >= 256)

        rows.append(
            {
                "image_id": image_id,
                "variant": variant,
                "component_label": label,
                "x": x,
                "y": y,
                "width": w,
                "height": h,
                "area": area,
                "bbox_area": bbox_area,
                "bbox_ratio": bbox_ratio,
                "fill": fill,
                "aspect": aspect,
                "aspect_long": aspect_long,
                "row_runs": row_runs,
                "col_runs": col_runs,
                "row_runs_per_kpx": row_runs_per_kpx,
                "col_runs_per_kpx": col_runs_per_kpx,
                "dark_density": evidence_density(evidence, "dark", y, h, x, w, comp, area),
                "cell_density": evidence_density(evidence, "cell", y, h, x, w, comp, area),
                "grad8_density": evidence_density(evidence, "grad8", y, h, x, w, comp, area),
                "grad10_density": evidence_density(evidence, "grad10", y, h, x, w, comp, area),
                "abs5_density": evidence_density(evidence, "abs5", y, h, x, w, comp, area),
                "abs6_density": evidence_density(evidence, "abs6", y, h, x, w, comp, area),
                "tb7_density": evidence_density(evidence, "tb7", y, h, x, w, comp, area),
                "tb9_density": evidence_density(evidence, "tb9", y, h, x, w, comp, area),
                "solid_overlap_pixels": solid_overlap,
                "solid_overlap_fraction": solid_overlap_fraction,
                "solid_touched_components": len(solid_ids),
                "solid_touched_ids": ";".join(str(i) for i in solid_ids),
                "solid_touched_area": golden_area,
                "solid_coverage_of_touched": solid_coverage_of_touched,
                "marker_overlap_pixels": marker_overlap,
                "marker_overlap_fraction": marker_overlap_fraction,
                "marker_touched_components": len(marker_ids),
                "marker_touched_ids": ";".join(str(i) for i in marker_ids),
                "marker_touched_area": marker_golden_area,
                "marker_coverage_of_touched": marker_coverage_of_touched,
                "fp_pixels": fp_pixels,
                "fp_fraction": fp_pixels / max(1, area),
                "marker_fp_pixels": marker_fp_pixels,
                "marker_fp_fraction": marker_fp_pixels / max(1, area),
                "component_excess_vs_solid": component_excess,
                "component_excess_vs_marker": marker_component_excess,
                "merge_flag": merge_flag,
                "marker_merge_flag": marker_merge_flag,
                "slab_flag": slab_flag,
                "pure_noise_flag": pure_noise_flag,
                "large_noise_flag": large_noise_flag,
                "overlap_noisy_flag": overlap_noisy_flag,
                "overlap_large_fp_flag": overlap_large_fp_flag,
            }
        )
    return rows


def golden_component_rows(image_id, variant, candidate, solid_labels, solid_stats, marker):
    rows = []
    for label in range(1, solid_stats.shape[0]):
        area = int(solid_stats[label, cv2.CC_STAT_AREA])
        if area <= 0:
            continue
        x = int(solid_stats[label, cv2.CC_STAT_LEFT])
        y = int(solid_stats[label, cv2.CC_STAT_TOP])
        w = int(solid_stats[label, cv2.CC_STAT_WIDTH])
        h = int(solid_stats[label, cv2.CC_STAT_HEIGHT])
        comp = solid_labels[y : y + h, x : x + w] == label
        cand_crop = candidate[y : y + h, x : x + w]
        marker_crop = marker[y : y + h, x : x + w]
        covered = int((cand_crop & comp).sum())
        marker_pixels = int((marker_crop & comp).sum())
        coverage = covered / max(1, area)
        rows.append(
            {
                "image_id": image_id,
                "variant": variant,
                "solid_component_label": label,
                "x": x,
                "y": y,
                "width": w,
                "height": h,
                "area": area,
                "fill": area / max(1, w * h),
                "aspect": w / max(1, h),
                "covered_pixels": covered,
                "coverage": coverage,
                "missed_flag": int(coverage < 0.35),
                "weak_flag": int(0.35 <= coverage < 0.70),
                "marker_pixels_inside_solid": marker_pixels,
                "marker_fraction_inside_solid": marker_pixels / max(1, area),
            }
        )
    return rows


def metric_row(image_id, variant, candidate, solid, marker, solid_labels, solid_stats, solid_count):
    metrics = smc.score_candidate(candidate, solid, marker, solid_labels, solid_stats, solid_count)
    row = {"image_id": image_id, "variant": variant}
    row.update(metrics)
    return row


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--images", type=Path, default=ROOT / "testing/aruco16h5_webcam_cases")
    parser.add_argument(
        "--golden-root",
        type=Path,
        default=ROOT / "target/golden_masks_geometry_darkmodules_20260625_234545",
    )
    parser.add_argument(
        "--out-dir",
        type=Path,
        default=ROOT / "target/mask_component_diagnostics",
    )
    parser.add_argument("--current-mode", default=DEFAULT_CURRENT_MODE)
    parser.add_argument("--best-variant", default=DEFAULT_BEST_VARIANT)
    args = parser.parse_args()

    component_rows_out = []
    golden_rows_out = []
    metric_rows_out = []

    for manifest_row in smc.read_manifest(args.images):
        image_id = manifest_row["id"]
        solid_path = args.golden_root / "solid_masks" / f"{image_id}_solid.png"
        marker_path = args.golden_root / "expected_marker_masks" / f"{image_id}_expected_marker.png"
        if not solid_path.exists() or not marker_path.exists():
            continue

        gray = smc.load_gray(args.images, manifest_row)
        solid = smc.load_mask(solid_path)
        marker = smc.load_mask(marker_path)
        solid_count, solid_labels, solid_stats = smc.cc(solid)
        _, marker_labels, marker_stats = smc.cc(marker)

        variants = [
            ("current", *build_current(gray, args.current_mode)),
            ("best", *build_targeted_variant(gray, args.best_variant)),
        ]
        for variant_name, candidate, evidence in variants:
            metric_rows_out.append(
                metric_row(
                    image_id,
                    variant_name,
                    candidate,
                    solid,
                    marker,
                    solid_labels,
                    solid_stats,
                    solid_count,
                )
            )
            component_rows_out.extend(
                component_rows(
                    image_id,
                    variant_name,
                    candidate,
                    solid,
                    marker,
                    solid_labels,
                    solid_stats,
                    marker_labels,
                    marker_stats,
                    evidence,
                )
            )
            golden_rows_out.extend(
                golden_component_rows(
                    image_id, variant_name, candidate, solid_labels, solid_stats, marker
                )
            )

    component_fields = [
        "image_id",
        "variant",
        "component_label",
        "x",
        "y",
        "width",
        "height",
        "area",
        "bbox_area",
        "bbox_ratio",
        "fill",
        "aspect",
        "aspect_long",
        "row_runs",
        "col_runs",
        "row_runs_per_kpx",
        "col_runs_per_kpx",
        "dark_density",
        "cell_density",
        "grad8_density",
        "grad10_density",
        "abs5_density",
        "abs6_density",
        "tb7_density",
        "tb9_density",
        "solid_overlap_pixels",
        "solid_overlap_fraction",
        "solid_touched_components",
        "solid_touched_ids",
        "solid_touched_area",
        "solid_coverage_of_touched",
        "marker_overlap_pixels",
        "marker_overlap_fraction",
        "marker_touched_components",
        "marker_touched_ids",
        "marker_touched_area",
        "marker_coverage_of_touched",
        "fp_pixels",
        "fp_fraction",
        "marker_fp_pixels",
        "marker_fp_fraction",
        "component_excess_vs_solid",
        "component_excess_vs_marker",
        "merge_flag",
        "marker_merge_flag",
        "slab_flag",
        "pure_noise_flag",
        "large_noise_flag",
        "overlap_noisy_flag",
        "overlap_large_fp_flag",
    ]
    golden_fields = [
        "image_id",
        "variant",
        "solid_component_label",
        "x",
        "y",
        "width",
        "height",
        "area",
        "fill",
        "aspect",
        "covered_pixels",
        "coverage",
        "missed_flag",
        "weak_flag",
        "marker_pixels_inside_solid",
        "marker_fraction_inside_solid",
    ]
    metric_fields = ["image_id", "variant"] + [
        key for key in metric_rows_out[0].keys() if key not in ("image_id", "variant")
    ]

    write_csv(args.out_dir / "candidate_component_diagnostics.csv", component_rows_out, component_fields)
    write_csv(args.out_dir / "solid_component_coverage.csv", golden_rows_out, golden_fields)
    write_csv(args.out_dir / "image_quality_summary.csv", metric_rows_out, metric_fields)
    print(args.out_dir)
    print(f"candidate components: {len(component_rows_out)}")
    print(f"solid component rows: {len(golden_rows_out)}")


if __name__ == "__main__":
    main()
