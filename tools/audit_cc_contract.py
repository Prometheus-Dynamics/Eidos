#!/usr/bin/env python3
import argparse
import csv
import math
from collections import defaultdict
from pathlib import Path


def read_csv(path):
    with open(path, newline="") as f:
        return list(csv.DictReader(f))


def truthy(row, key):
    return str(row.get(key, "")).lower() == "true"


def number(row, key, default=0.0):
    value = row.get(key, "")
    if value == "":
        return default
    return float(value)


def inum(row, key):
    return int(number(row, key, 0.0))


def percentile(values, p):
    if not values:
        return 0
    values = sorted(values)
    index = min(len(values) - 1, max(0, math.ceil(len(values) * p) - 1))
    return values[index]


def rect_intersects(a, b):
    ax0, ay0, ax1, ay1 = a
    bx0, by0, bx1, by1 = b
    return ax0 < bx1 and bx0 < ax1 and ay0 < by1 and by0 < ay1


def component_class(row):
    touched = truthy(row, "touched_root")
    overlap = truthy(row, "overlaps_detection_bbox")
    corner = truthy(row, "contains_detection_corner")
    if touched and overlap:
        return "touched_overlap"
    if touched:
        return "touched_no_detection_overlap"
    if overlap:
        return "untouched_detection_overlap"
    if corner:
        return "untouched_corner"
    return "dead"


def detection_bbox(row):
    xs = [inum(row, f"x{i}") for i in range(4)]
    ys = [inum(row, f"y{i}") for i in range(4)]
    return min(xs), min(ys), max(xs) + 1, max(ys) + 1


def write_csv(path, fields, rows):
    with open(path, "w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=fields)
        writer.writeheader()
        writer.writerows(rows)


def summarize_frame_components(label, components, detections, summary):
    total_roots = len(components)
    total_runs = sum(inum(row, "run_count") for row in components)
    total_pixels = sum(inum(row, "pixels") for row in components)
    classes = defaultdict(list)
    for row in components:
        classes[component_class(row)].append(row)

    per_detection = []
    for detection in detections:
        bbox = detection_bbox(detection)
        overlaps = [
            row
            for row in components
            if rect_intersects(
                bbox,
                (inum(row, "x0"), inum(row, "y0"), inum(row, "x1"), inum(row, "y1")),
            )
        ]
        touched = [row for row in overlaps if truthy(row, "touched_root")]
        dead = [row for row in overlaps if not truthy(row, "touched_root")]
        per_detection.append(
            {
                "label": label,
                "detection_index": detection.get("detection_index", ""),
                "id": detection.get("id", ""),
                "roots_overlap": len(overlaps),
                "touched_roots_overlap": len(touched),
                "dead_roots_overlap": len(dead),
                "runs_overlap": sum(inum(row, "run_count") for row in overlaps),
                "pixels_overlap": sum(inum(row, "pixels") for row in overlaps),
                "component_roots": " ".join(row["root"] for row in overlaps[:32]),
            }
        )

    roots_per_det = [row["roots_overlap"] for row in per_detection]
    touched_roots_per_det = [row["touched_roots_overlap"] for row in per_detection]
    summary_row = {
        "label": label,
        "detections": len(detections),
        "detect_us": round(number(summary, "detect_us")),
        "mask_prep_us": round(number(summary, "mask_prep_us")),
        "emit_trace_cc_runs_us": round(number(summary, "emit_trace_cc_runs_us")),
        "trace_publish_us": round(number(summary, "trace_publish_us")),
        "roi_quads_us": round(number(summary, "roi_quads_us")),
        "decode_post_us": round(number(summary, "decode_post_us")),
        "cc_run_count": round(number(summary, "cc_run_count")),
        "cc_label_count": round(number(summary, "cc_label_count")),
        "trace_roi_count": round(number(summary, "trace_roi_count")),
        "roi_quad_count_after_dedup": round(number(summary, "roi_quad_count_after_dedup")),
        "all_roots": total_roots,
        "all_runs": total_runs,
        "all_pixels": total_pixels,
        "dead_roots": len(classes["dead"]),
        "dead_runs": sum(inum(row, "run_count") for row in classes["dead"]),
        "dead_pixels": sum(inum(row, "pixels") for row in classes["dead"]),
        "touched_overlap_roots": len(classes["touched_overlap"]),
        "touched_overlap_runs": sum(inum(row, "run_count") for row in classes["touched_overlap"]),
        "touched_no_detection_overlap_roots": len(classes["touched_no_detection_overlap"]),
        "touched_no_detection_overlap_runs": sum(
            inum(row, "run_count") for row in classes["touched_no_detection_overlap"]
        ),
        "untouched_detection_overlap_roots": len(classes["untouched_detection_overlap"]),
        "untouched_detection_overlap_runs": sum(
            inum(row, "run_count") for row in classes["untouched_detection_overlap"]
        ),
        "roots_per_detection_avg_x100": round(sum(roots_per_det) * 100 / len(roots_per_det))
        if roots_per_det
        else 0,
        "roots_per_detection_p95": percentile(roots_per_det, 0.95),
        "roots_per_detection_max": max(roots_per_det) if roots_per_det else 0,
        "touched_roots_per_detection_p95": percentile(touched_roots_per_det, 0.95),
        "split_detection_count_roots_gt1": sum(1 for value in roots_per_det if value > 1),
        "heavy_detection_count_roots_gt4": sum(1 for value in roots_per_det if value > 4),
        "zero_component_detection_count": sum(1 for value in roots_per_det if value == 0),
    }
    return summary_row, per_detection


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--component-features", required=True)
    parser.add_argument("--detections", required=True)
    parser.add_argument("--summary", required=True)
    parser.add_argument("--out-dir", required=True)
    args = parser.parse_args()

    out_dir = Path(args.out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)

    components_by_label = defaultdict(list)
    for row in read_csv(args.component_features):
        components_by_label[row["label"]].append(row)

    detections_by_label = defaultdict(list)
    for row in read_csv(args.detections):
        detections_by_label[row["label"]].append(row)

    summary_by_label = {row["label"]: row for row in read_csv(args.summary)}

    frame_rows = []
    detection_rows = []
    for label in sorted(set(components_by_label) | set(detections_by_label)):
        frame, detections = summarize_frame_components(
            label,
            components_by_label.get(label, []),
            detections_by_label.get(label, []),
            summary_by_label.get(label, {}),
        )
        frame_rows.append(frame)
        detection_rows.extend(detections)

    frame_fields = list(frame_rows[0].keys()) if frame_rows else []
    detection_fields = list(detection_rows[0].keys()) if detection_rows else []
    write_csv(out_dir / "cc_frame_contract.csv", frame_fields, frame_rows)
    write_csv(out_dir / "cc_detection_fragmentation.csv", detection_fields, detection_rows)

    top_components = []
    for row in read_csv(args.component_features):
        out = dict(row)
        out["class"] = component_class(row)
        top_components.append(out)
    top_fields = ["class"] + [field for field in top_components[0].keys() if field != "class"]
    for name, key in (
        ("top_components_by_runs.csv", "run_count"),
        ("top_components_by_pixels.csv", "pixels"),
        ("top_components_by_bbox_area.csv", "bbox_area"),
    ):
        write_csv(
            out_dir / name,
            top_fields,
            sorted(top_components, key=lambda row, k=key: inum(row, k), reverse=True)[:250],
        )

    total_runs = sum(row["all_runs"] for row in frame_rows)
    dead_runs = sum(row["dead_runs"] for row in frame_rows)
    touched_no_runs = sum(row["touched_no_detection_overlap_runs"] for row in frame_rows)
    split_detections = sum(row["split_detection_count_roots_gt1"] for row in frame_rows)
    heavy_detections = sum(row["heavy_detection_count_roots_gt4"] for row in frame_rows)
    report = [
        "cc contract audit",
        f"frames={len(frame_rows)} detections={len(detection_rows)} roots={sum(row['all_roots'] for row in frame_rows)} runs={total_runs}",
        f"dead_runs={dead_runs} ({dead_runs * 100 / total_runs:.1f}% of runs)",
        f"touched_no_detection_overlap_runs={touched_no_runs} ({touched_no_runs * 100 / total_runs:.1f}% of runs)",
        f"split_detections_roots_gt1={split_detections} ({split_detections * 100 / max(1, len(detection_rows)):.1f}% of detections)",
        f"heavy_detections_roots_gt4={heavy_detections} ({heavy_detections * 100 / max(1, len(detection_rows)):.1f}% of detections)",
        "",
        "worst_frames_by_emit_us:",
    ]
    for row in sorted(frame_rows, key=lambda item: item["emit_trace_cc_runs_us"], reverse=True)[:12]:
        report.append(
            f"  {row['label']}: emit={row['emit_trace_cc_runs_us']}us runs={row['all_runs']} "
            f"roots={row['all_roots']} dead_runs={row['dead_runs']} roots/det_p95={row['roots_per_detection_p95']}"
        )
    report.extend(["", "worst_frames_by_roots_per_detection_max:"])
    for row in sorted(frame_rows, key=lambda item: item["roots_per_detection_max"], reverse=True)[:12]:
        report.append(
            f"  {row['label']}: max_roots_per_det={row['roots_per_detection_max']} "
            f"split={row['split_detection_count_roots_gt1']} detections={row['detections']} runs={row['all_runs']}"
        )
    (out_dir / "cc_contract_report.txt").write_text("\n".join(report) + "\n")
    print(out_dir)


if __name__ == "__main__":
    main()
