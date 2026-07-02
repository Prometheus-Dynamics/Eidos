#!/usr/bin/env python3
import argparse
import csv
import math
from pathlib import Path

import numpy as np


def parse_args():
    parser = argparse.ArgumentParser()
    parser.add_argument("--baseline", required=True, type=Path, help="name:path or path")
    parser.add_argument("--variant", action="append", default=[], help="name:path")
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--min-max-px", type=float, default=6.0)
    parser.add_argument("--min-score", type=float, default=0.035)
    return parser.parse_args()


def named_path(value):
    value = str(value)
    if ":" in value:
        name, path = value.split(":", 1)
        return name, Path(path)
    path = Path(value)
    return path.stem, path


def read_detections(path):
    by_key = {}
    with path.open(newline="") as handle:
        for row in csv.DictReader(handle):
            quad = np.array(
                [[float(row[f"x{i}"]), float(row[f"y{i}"])] for i in range(4)],
                dtype=np.float32,
            )
            key = (row["label"], int(row["id"]))
            by_key.setdefault(key, []).append(
                {
                    "label": row["label"],
                    "id": int(row["id"]),
                    "index": int(row["detection_index"]),
                    "rotation": int(row["rotation"]),
                    "hamming": int(row["hamming"]),
                    "quad": quad,
                    "center": quad.mean(axis=0),
                }
            )
    return by_key


def order_points(points):
    pts = np.array(points, dtype=np.float32).reshape((-1, 2))
    center = pts.mean(axis=0)
    angles = np.arctan2(pts[:, 1] - center[1], pts[:, 0] - center[0])
    ordered = pts[np.argsort(angles)]
    start = np.lexsort((ordered[:, 0], ordered[:, 1]))[0]
    return np.concatenate([ordered[start:], ordered[:start]], axis=0)


def best_corner_error(left, right):
    exp = order_points(left)
    act = order_points(right)
    best = None
    for pts in (act, act[::-1]):
        for shift in range(4):
            rolled = np.roll(pts, shift, axis=0)
            d = np.linalg.norm(exp - rolled, axis=1)
            item = (float(d.mean()), float(d.max()), d)
            if best is None or item[:2] < best[:2]:
                best = item
    return best


def bbox_diag(quad):
    xs = quad[:, 0]
    ys = quad[:, 1]
    return max(1.0, math.hypot(float(xs.max() - xs.min()), float(ys.max() - ys.min())))


def best_variant_match(base, records):
    best = None
    max_center_dist = max(24.0, bbox_diag(base["quad"]) * 0.55)
    for record in records:
        center_dist = float(np.linalg.norm(base["center"] - record["center"]))
        if center_dist > max_center_dist:
            continue
        mean_px, max_px, distances = best_corner_error(base["quad"], record["quad"])
        score = max_px / bbox_diag(base["quad"])
        item = (mean_px, max_px, score, distances, record)
        if best is None or item[:3] < best[:3]:
            best = item
    return best


def main():
    args = parse_args()
    base_name, base_path = named_path(args.baseline)
    variants = [named_path(entry) for entry in args.variant]
    if not variants:
        raise SystemExit("at least one --variant is required")

    baseline = read_detections(base_path)
    variant_rows = [(name, read_detections(path)) for name, path in variants]
    rows = []
    for key, base_records in baseline.items():
        for base in base_records:
            for variant_name, detections in variant_rows:
                records = detections.get(key)
                if not records:
                    rows.append(
                        {
                            "label": base["label"],
                            "id": base["id"],
                            "baseline": base_name,
                            "variant": variant_name,
                            "baseline_index": base["index"],
                            "variant_index": "",
                            "baseline_hamming": base["hamming"],
                            "variant_hamming": "",
                            "corner_mean_px": "",
                            "corner_max_px": "",
                            "corner_score": "",
                            "corner_distances": "",
                            "reason": "variant_missing",
                        }
                    )
                    continue
                match = best_variant_match(base, records)
                if match is None:
                    rows.append(
                        {
                            "label": base["label"],
                            "id": base["id"],
                            "baseline": base_name,
                            "variant": variant_name,
                            "baseline_index": base["index"],
                            "variant_index": "",
                            "baseline_hamming": base["hamming"],
                            "variant_hamming": "",
                            "corner_mean_px": "",
                            "corner_max_px": "",
                            "corner_score": "",
                            "corner_distances": "",
                            "reason": "variant_missing_near",
                        }
                    )
                    continue
                mean_px, max_px, score, distances, variant = match
                if max_px < args.min_max_px and score < args.min_score:
                    continue
                rows.append(
                    {
                        "label": base["label"],
                        "id": base["id"],
                        "baseline": base_name,
                        "variant": variant_name,
                        "baseline_index": base["index"],
                        "variant_index": variant["index"],
                        "baseline_hamming": base["hamming"],
                        "variant_hamming": variant["hamming"],
                        "corner_mean_px": f"{mean_px:.2f}",
                        "corner_max_px": f"{max_px:.2f}",
                        "corner_score": f"{score:.4f}",
                        "corner_distances": ";".join(f"{value:.2f}" for value in distances),
                        "reason": "corner_disagreement",
                    }
                )

    rows.sort(
        key=lambda row: (
            row["reason"] == "variant_missing",
            -float(row["corner_score"] or 0.0),
            -float(row["corner_max_px"] or 0.0),
            row["label"],
            int(row["id"]),
            row["variant"],
        )
    )
    args.out.parent.mkdir(parents=True, exist_ok=True)
    fields = [
        "label",
        "id",
        "baseline",
        "variant",
        "baseline_index",
        "variant_index",
        "baseline_hamming",
        "variant_hamming",
        "corner_mean_px",
        "corner_max_px",
        "corner_score",
        "corner_distances",
        "reason",
    ]
    with args.out.open("w", newline="") as handle:
        writer = csv.DictWriter(handle, fieldnames=fields)
        writer.writeheader()
        writer.writerows(rows)
    print(args.out)
    print(f"rows={len(rows)}")


if __name__ == "__main__":
    main()
