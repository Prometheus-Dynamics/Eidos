#!/usr/bin/env python3
import argparse
import csv
from pathlib import Path

import cv2
import numpy as np


def read_csv(path):
    with open(path, newline="") as f:
        return list(csv.DictReader(f))


def mask_stats(path):
    mask = cv2.imread(str(path), cv2.IMREAD_GRAYSCALE)
    if mask is None:
        raise RuntimeError(f"failed to read {path}")
    binary = mask > 0
    pixels = int(binary.sum())
    row_runs = 0
    for row in binary:
        if row.size == 0:
            continue
        padded = np.concatenate(([False], row, [False]))
        starts = np.flatnonzero((~padded[:-1]) & padded[1:])
        row_runs += int(len(starts))
    components, labels = cv2.connectedComponents(binary.astype(np.uint8), connectivity=8)
    component_count = max(0, int(components) - 1)
    return {
        "golden_pixels": pixels,
        "golden_row_runs": row_runs,
        "golden_components": component_count,
    }


def fnum(row, key):
    return float(row.get(key, 0) or 0)


def inum(row, key):
    return int(float(row.get(key, 0) or 0))


def percentile(values, p):
    if not values:
        return 0.0
    values = sorted(values)
    idx = min(len(values) - 1, max(0, int(np.ceil(p * len(values)) - 1)))
    return float(values[idx])


def write_summary(rows, out):
    fields = [
        "metric",
        "avg",
        "p50",
        "p90",
        "p95",
        "p99",
        "max",
    ]
    metrics = [
        "mask_prep_us",
        "emit_trace_cc_runs_us",
        "trace_publish_us",
        "detect_us",
        "mask_pixels",
        "golden_pixels",
        "mask_pixel_ratio_x1000",
        "cc_run_count",
        "golden_row_runs",
        "cc_run_ratio_x1000",
        "cc_label_count",
        "golden_components",
        "cc_label_ratio_x1000",
    ]
    with open(out, "w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=fields)
        writer.writeheader()
        for metric in metrics:
            vals = [float(r[metric]) for r in rows if r.get(metric) not in ("", None)]
            writer.writerow(
                {
                    "metric": metric,
                    "avg": f"{(sum(vals) / len(vals)) if vals else 0:.3f}",
                    "p50": f"{percentile(vals, 0.50):.3f}",
                    "p90": f"{percentile(vals, 0.90):.3f}",
                    "p95": f"{percentile(vals, 0.95):.3f}",
                    "p99": f"{percentile(vals, 0.99):.3f}",
                    "max": f"{max(vals) if vals else 0:.3f}",
                }
            )


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--summary", required=True)
    ap.add_argument("--golden-solid-dir", required=True)
    ap.add_argument("--out-dir", required=True)
    args = ap.parse_args()

    out_dir = Path(args.out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)
    golden_dir = Path(args.golden_solid_dir)
    rows = []
    for row in read_csv(args.summary):
        label = row["label"]
        golden = golden_dir / f"{label}_solid.png"
        if not golden.exists():
            continue
        stats = mask_stats(golden)
        mask_pixels = inum(row, "mask_pixels")
        cc_runs = inum(row, "cc_run_count")
        cc_labels = inum(row, "cc_label_count")
        golden_pixels = max(1, stats["golden_pixels"])
        golden_runs = max(1, stats["golden_row_runs"])
        golden_components = max(1, stats["golden_components"])
        out = {
            "label": label,
            "width": row["width"],
            "height": row["height"],
            "detections": row["detections"],
            "detect_us": row["detect_us"],
            "mask_prep_us": row["mask_prep_us"],
            "emit_trace_cc_runs_us": row["emit_trace_cc_runs_us"],
            "trace_publish_us": row.get("trace_publish_us", "0"),
            "mask_pixels": mask_pixels,
            "cc_run_count": cc_runs,
            "cc_label_count": cc_labels,
            **stats,
            "mask_pixel_ratio_x1000": round(mask_pixels * 1000 / golden_pixels),
            "cc_run_ratio_x1000": round(cc_runs * 1000 / golden_runs),
            "cc_label_ratio_x1000": round(cc_labels * 1000 / golden_components),
            "excess_mask_pixels_vs_golden": mask_pixels - stats["golden_pixels"],
            "excess_cc_runs_vs_golden": cc_runs - stats["golden_row_runs"],
        }
        rows.append(out)

    fields = list(rows[0].keys()) if rows else []
    with open(out_dir / "mask_pressure_by_frame.csv", "w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=fields)
        writer.writeheader()
        writer.writerows(rows)
    write_summary(rows, out_dir / "mask_pressure_summary.csv")

    for key in (
        "emit_trace_cc_runs_us",
        "cc_run_count",
        "cc_run_ratio_x1000",
        "mask_pixel_ratio_x1000",
        "cc_label_count",
    ):
        ranked = sorted(rows, key=lambda r: float(r[key]), reverse=True)[:12]
        with open(out_dir / f"top_{key}.csv", "w", newline="") as f:
            writer = csv.DictWriter(f, fieldnames=fields)
            writer.writeheader()
            writer.writerows(ranked)
    print(out_dir)


if __name__ == "__main__":
    main()
