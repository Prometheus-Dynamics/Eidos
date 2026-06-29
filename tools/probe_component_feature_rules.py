#!/usr/bin/env python3
import argparse
import csv
import importlib.util
from itertools import combinations
from pathlib import Path

import cv2
import numpy as np


ROOT = Path(__file__).resolve().parents[1]
BEST_VARIANT = "anchorpad75_rulechain_marker_r1_gentle_then_aggr_rg2_prunesoft_a256_md02_sd08"


def load_module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


smc = load_module("score_mask_candidates", ROOT / "tools" / "score_mask_candidates.py")
probe = load_module("probe_component_excess_cleanup", ROOT / "tools" / "probe_component_excess_cleanup.py")


def write_csv(path, rows):
    path.parent.mkdir(parents=True, exist_ok=True)
    if not rows:
        return
    with open(path, "w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(rows[0].keys()))
        writer.writeheader()
        writer.writerows(rows)


def build_features(images, golden_root, out_csv):
    rows = []
    for manifest_row in smc.read_manifest(images):
        label = manifest_row["id"]
        solid_path = golden_root / "solid_masks" / f"{label}_solid.png"
        marker_path = golden_root / "expected_marker_masks" / f"{label}_expected_marker.png"
        if not solid_path.exists() or not marker_path.exists():
            continue
        gray = smc.load_gray(images, manifest_row)
        solid = smc.load_mask(solid_path)
        marker = smc.load_mask(marker_path)
        solid_count, solid_labels, solid_stats = smc.cc(solid)
        marker_count, marker_labels, marker_stats = smc.cc(marker)
        _core, evidence, _pruned, _anchorbox = probe.anchor.base_pipeline(gray)
        candidate = next(
            candidate
            for name, candidate in probe.candidate_variants(gray, wanted=BEST_VARIANT)
            if name == BEST_VARIANT
        )
        supports = {kind: probe.support_mask(evidence, kind) for kind in ("marker", "soft", "strict")}
        count, labels, stats = smc.cc(candidate)
        for component_label in range(1, count):
            x = int(stats[component_label, cv2.CC_STAT_LEFT])
            y = int(stats[component_label, cv2.CC_STAT_TOP])
            w = int(stats[component_label, cv2.CC_STAT_WIDTH])
            h = int(stats[component_label, cv2.CC_STAT_HEIGHT])
            area = int(stats[component_label, cv2.CC_STAT_AREA])
            if area < 256:
                continue
            comp = labels[y : y + h, x : x + w] == component_label
            bbox_area = max(1, w * h)
            frame_area = candidate.size
            solid_crop = solid_labels[y : y + h, x : x + w]
            marker_crop = marker_labels[y : y + h, x : x + w]
            solid_overlapped = np.unique(solid_crop[comp])
            marker_overlapped = np.unique(marker_crop[comp])
            solid_overlapped = solid_overlapped[solid_overlapped != 0]
            marker_overlapped = marker_overlapped[marker_overlapped != 0]
            solid_overlap_px = int((solid[y : y + h, x : x + w] & comp).sum())
            marker_overlap_px = int((marker[y : y + h, x : x + w] & comp).sum())
            solid_area = sum(int(solid_stats[int(idx), cv2.CC_STAT_AREA]) for idx in solid_overlapped)
            marker_area = sum(int(marker_stats[int(idx), cv2.CC_STAT_AREA]) for idx in marker_overlapped)
            row = {
                "label": label,
                "x": x,
                "y": y,
                "w": w,
                "h": h,
                "area": area,
                "bbox_ratio": bbox_area / frame_area,
                "fill": area / bbox_area,
                "aspect": max(w / max(1, h), h / max(1, w)),
                "row_runs_per_kpx": smc.row_run_count(comp) * 1000.0 / area,
                "touches": int(x == 0)
                + int(y == 0)
                + int(x + w == candidate.shape[1])
                + int(y + h == candidate.shape[0]),
                "marker_density": int((supports["marker"][y : y + h, x : x + w] & comp).sum()) / area,
                "soft_density": int((supports["soft"][y : y + h, x : x + w] & comp).sum()) / area,
                "strict_density": int((supports["strict"][y : y + h, x : x + w] & comp).sum()) / area,
                "solid_overlap_count": len(solid_overlapped),
                "marker_overlap_count": len(marker_overlapped),
                "solid_overlap_px": solid_overlap_px,
                "marker_overlap_px": marker_overlap_px,
                "solid_fp_fraction": (area - solid_overlap_px) / area,
                "marker_fp_fraction": (area - marker_overlap_px) / area,
                "solid_excess": area / max(1, solid_area) if solid_area else 999.0,
                "marker_excess": area / max(1, marker_area) if marker_area else 999.0,
            }
            rows.append(row)
    write_csv(out_csv, rows)
    print(f"wrote {len(rows)} components to {out_csv}")


def load_rows(path):
    with open(path, newline="") as f:
        rows = list(csv.DictReader(f))
    for row in rows:
        for key, value in list(row.items()):
            if key == "label":
                continue
            row[key] = float(value)
    return rows


def predicate(row, condition):
    key, op, value = condition
    return row[key] >= value if op == ">=" else row[key] <= value


def search_rules(feature_csv, min_noise_area, max_conditions, top):
    rows = load_rows(feature_csv)
    conditions = []
    specs = [
        ("area", ">=", (512, 1024, 2048, 4096, 8192, 12000, 16000, 24000, 32000)),
        ("bbox_ratio", ">=", (0.002, 0.005, 0.010, 0.015, 0.020, 0.030, 0.050, 0.080)),
        ("fill", ">=", (0.40, 0.60, 0.75, 0.90, 0.98)),
        ("fill", "<=", (0.40, 0.60, 0.75, 0.90, 0.98)),
        ("aspect", ">=", (1.5, 2.0, 3.0, 4.0, 5.0, 7.0, 9.0)),
        ("row_runs_per_kpx", ">=", (8, 12, 16, 24, 32, 48)),
        ("marker_density", "<=", (0.05, 0.10, 0.20, 0.30, 0.40, 0.50, 0.60)),
        ("soft_density", "<=", (0.20, 0.30, 0.40, 0.50, 0.60, 0.70, 0.80)),
        ("strict_density", "<=", (0.05, 0.10, 0.20, 0.30, 0.40, 0.50, 0.60)),
        ("touches", ">=", (1, 2)),
    ]
    for key, op, values in specs:
        conditions.extend((key, op, float(value)) for value in values)

    found = []
    for length in range(1, max_conditions + 1):
        for combo in combinations(conditions, length):
            hits = [row for row in rows if all(predicate(row, condition) for condition in combo)]
            if not hits:
                continue
            true_hits = [row for row in hits if row["solid_overlap_count"] > 0]
            if true_hits:
                continue
            noise_hits = [row for row in hits if row["solid_overlap_count"] == 0]
            noise_area = sum(row["area"] for row in noise_hits)
            if noise_area < min_noise_area:
                continue
            found.append((noise_area, len(noise_hits), combo, noise_hits))
    found.sort(key=lambda item: (item[0], item[1]), reverse=True)
    for noise_area, count, combo, hits in found[:top]:
        rule = " AND ".join(f"{key}{op}{value:g}" for key, op, value in combo)
        examples = ", ".join(
            f"{row['label']}:{int(row['area'])}:asp{row['aspect']:.1f}:md{row['marker_density']:.2f}:sd{row['soft_density']:.2f}:t{int(row['touches'])}"
            for row in hits[:8]
        )
        print(f"area={int(noise_area)} components={count} rule={rule}")
        print(f"  {examples}")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--images", type=Path, default=ROOT / "testing/aruco16h5_webcam_cases")
    parser.add_argument(
        "--golden-root",
        type=Path,
        default=ROOT / "target/golden_masks_geometry_darkmodules_20260625_234545",
    )
    parser.add_argument("--features", type=Path, default=ROOT / "target/component_feature_rules_20260627/features.csv")
    parser.add_argument("--build", action="store_true")
    parser.add_argument("--search", action="store_true")
    parser.add_argument("--min-noise-area", type=float, default=10000.0)
    parser.add_argument("--max-conditions", type=int, default=3)
    parser.add_argument("--top", type=int, default=50)
    args = parser.parse_args()
    if args.build:
        build_features(args.images, args.golden_root, args.features)
    if args.search:
        search_rules(args.features, args.min_noise_area, args.max_conditions, args.top)


if __name__ == "__main__":
    main()
