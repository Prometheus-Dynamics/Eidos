#!/usr/bin/env python3

import argparse
import csv
import hashlib
import json
import math
from collections import Counter
from pathlib import Path


def percentile(values, fraction):
    values = sorted(values)
    if not values:
        return 0.0
    position = (len(values) - 1) * fraction
    lower = math.floor(position)
    upper = math.ceil(position)
    if lower == upper:
        return values[lower]
    return values[lower] + (values[upper] - values[lower]) * (position - lower)


def duration_summary(values):
    return {
        "avg_ms": sum(values) / len(values) if values else 0.0,
        "p50_ms": percentile(values, 0.50),
        "p90_ms": percentile(values, 0.90),
        "p95_ms": percentile(values, 0.95),
        "p99_ms": percentile(values, 0.99),
        "max_ms": max(values, default=0.0),
    }


def value_summary(values):
    return {
        "avg": sum(values) / len(values) if values else 0.0,
        "p50": percentile(values, 0.50),
        "p90": percentile(values, 0.90),
        "p95": percentile(values, 0.95),
        "p99": percentile(values, 0.99),
        "max": max(values, default=0.0),
    }


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("result_dir", type=Path)
    parser.add_argument("--expected-frames", type=int, required=True)
    parser.add_argument("--reference-detections", type=int, required=True)
    parser.add_argument("--reference-detection-frames", type=int)
    parser.add_argument("--reference-max-per-frame", type=int)
    parser.add_argument("--reference-sha256")
    args = parser.parse_args()

    timing_path = args.result_dir / "frame_timings.csv"
    detection_path = args.result_dir / "detections.csv"
    work_shape_path = args.result_dir / "work_shape.csv"
    timing_rows = list(csv.DictReader(timing_path.open(newline="")))
    detection_rows = list(csv.DictReader(detection_path.open(newline="")))
    work_shape_rows = list(csv.DictReader(work_shape_path.open(newline="")))
    if len(timing_rows) != args.expected_frames:
        raise SystemExit(
            f"expected {args.expected_frames} timing rows, found {len(timing_rows)}"
        )
    if len(work_shape_rows) != args.expected_frames:
        raise SystemExit(
            f"expected {args.expected_frames} work-shape rows, found {len(work_shape_rows)}"
        )

    stage_columns = [
        column for column in timing_rows[0] if column.endswith("_us")
    ] if timing_rows else []
    stage_summary = {}
    for column in stage_columns:
        values = [float(row[column]) / 1000.0 for row in timing_rows]
        stage_summary[column.removesuffix("_us")] = duration_summary(values)

    work_shape_columns = [
        column for column in work_shape_rows[0] if column != "frame"
    ] if work_shape_rows else []
    work_shape_summary = {}
    for column in work_shape_columns:
        values = [float(row[column]) for row in work_shape_rows]
        work_shape_summary[column] = value_summary(values)

    frame_counts = Counter(int(row["frame"]) for row in detection_rows)
    detection_sha256 = hashlib.sha256(detection_path.read_bytes()).hexdigest()
    payload_match = (
        args.reference_sha256 is None or detection_sha256 == args.reference_sha256
    )
    shape_match = (
        (args.reference_detection_frames is None
         or len(frame_counts) == args.reference_detection_frames)
        and (args.reference_max_per_frame is None
             or max(frame_counts.values(), default=0) == args.reference_max_per_frame)
    )
    summary = {
        "frames": len(timing_rows),
        "detections": len(detection_rows),
        "detection_frames": len(frame_counts),
        "max_detections_per_frame": max(frame_counts.values(), default=0),
        "reference_detections": args.reference_detections,
        "detection_delta": len(detection_rows) - args.reference_detections,
        "reference_match": len(detection_rows) == args.reference_detections,
        "reference_detection_frames": args.reference_detection_frames,
        "reference_max_detections_per_frame": args.reference_max_per_frame,
        "detection_sha256": detection_sha256,
        "reference_sha256": args.reference_sha256,
        "payload_match": payload_match,
        "shape_match": shape_match,
        "exact_match": (
            len(detection_rows) == args.reference_detections
            and shape_match
            and payload_match
        ),
        "timing": stage_summary,
        "work_shape": work_shape_summary,
    }
    (args.result_dir / "summary.json").write_text(
        json.dumps(summary, indent=2) + "\n"
    )

    with (args.result_dir / "timing_stats.csv").open("w", newline="") as output:
        writer = csv.writer(output)
        writer.writerow(
            ["stage", "avg_ms", "p50_ms", "p90_ms", "p95_ms", "p99_ms", "max_ms"]
        )
        for stage, values in stage_summary.items():
            writer.writerow([stage, *[f"{value:.6f}" for value in values.values()]])

    with (args.result_dir / "work_shape_stats.csv").open("w", newline="") as output:
        writer = csv.writer(output)
        writer.writerow(["metric", "avg", "p50", "p90", "p95", "p99", "max"])
        for metric, values in work_shape_summary.items():
            writer.writerow([metric, *[f"{value:.6f}" for value in values.values()]])

    wall = stage_summary.get("wall", {})
    print(
        "frames={frames} detections={detections} detection_frames={detection_frames} "
        "max_per_frame={max_detections_per_frame} delta={detection_delta} "
        "payload_match={payload_match} exact_match={exact_match} "
        "p50_ms={p50:.6f} p95_ms={p95:.6f}".format(
            **summary,
            p50=wall.get("p50_ms", 0.0),
            p95=wall.get("p95_ms", 0.0),
        )
    )


if __name__ == "__main__":
    main()
