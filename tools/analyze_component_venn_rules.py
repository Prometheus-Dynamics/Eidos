#!/usr/bin/env python3
import argparse
import csv
import math
from pathlib import Path


def read_csv(path):
    with open(path, newline="") as f:
        return list(csv.DictReader(f))


def truthy(row, key):
    return str(row.get(key, "")).lower() == "true"


def inum(row, key):
    value = row.get(key, "0") or "0"
    return int(float(value))


def percentile(values, p):
    if not values:
        return 0
    values = sorted(values)
    index = min(len(values) - 1, max(0, math.ceil(p * len(values)) - 1))
    return values[index]


def summarize_numeric(rows, field):
    values = [inum(row, field) for row in rows]
    return {
        "min": min(values) if values else 0,
        "p10": percentile(values, 0.10),
        "p50": percentile(values, 0.50),
        "p90": percentile(values, 0.90),
        "p95": percentile(values, 0.95),
        "p99": percentile(values, 0.99),
        "max": max(values) if values else 0,
    }


def component_class(row):
    touched = truthy(row, "touched_root")
    overlap = truthy(row, "overlaps_detection_bbox")
    corner = truthy(row, "contains_detection_corner")
    if touched and overlap:
        return "touched_overlap"
    if touched:
        return "touched_no_overlap"
    if overlap:
        return "untouched_overlap"
    if corner:
        return "untouched_corner"
    return "dead"


def write_class_summary(rows, out_path):
    fields = [
        "class",
        "roots",
        "runs",
        "pixels_sum",
        "bbox_area_sum",
        "pixels_min",
        "pixels_p50",
        "pixels_p95",
        "pixels_max",
        "run_count_min",
        "run_count_p50",
        "run_count_p95",
        "run_count_max",
        "bbox_area_min",
        "bbox_area_p50",
        "bbox_area_p95",
        "bbox_area_max",
        "aspect_x100_p50",
        "aspect_x100_p95",
        "fill_x1000_p50",
        "fill_x1000_p95",
        "grid8_cells_p50",
        "grid8_cells_p95",
        "grid8_fill_x1000_p50",
        "grid8_fill_x1000_p95",
        "grid8_run_density_x1000_p50",
        "grid8_run_density_x1000_p95",
    ]
    grouped = {}
    for row in rows:
        grouped.setdefault(component_class(row), []).append(row)
    with open(out_path, "w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=fields)
        writer.writeheader()
        for name in sorted(grouped):
            group = grouped[name]
            pixels = summarize_numeric(group, "pixels")
            runs = summarize_numeric(group, "run_count")
            bbox = summarize_numeric(group, "bbox_area")
            aspect = summarize_numeric(group, "aspect_x100")
            fill = summarize_numeric(group, "fill_x1000")
            grid8_cells = summarize_numeric(group, "grid8_cells")
            grid8_fill = summarize_numeric(group, "grid8_fill_x1000")
            grid8_run_density = summarize_numeric(group, "grid8_run_density_x1000")
            writer.writerow(
                {
                    "class": name,
                    "roots": len(group),
                    "runs": sum(inum(row, "run_count") for row in group),
                    "pixels_sum": sum(inum(row, "pixels") for row in group),
                    "bbox_area_sum": sum(inum(row, "bbox_area") for row in group),
                    "pixels_min": pixels["min"],
                    "pixels_p50": pixels["p50"],
                    "pixels_p95": pixels["p95"],
                    "pixels_max": pixels["max"],
                    "run_count_min": runs["min"],
                    "run_count_p50": runs["p50"],
                    "run_count_p95": runs["p95"],
                    "run_count_max": runs["max"],
                    "bbox_area_min": bbox["min"],
                    "bbox_area_p50": bbox["p50"],
                    "bbox_area_p95": bbox["p95"],
                    "bbox_area_max": bbox["max"],
                    "aspect_x100_p50": aspect["p50"],
                    "aspect_x100_p95": aspect["p95"],
                    "fill_x1000_p50": fill["p50"],
                    "fill_x1000_p95": fill["p95"],
                    "grid8_cells_p50": grid8_cells["p50"],
                    "grid8_cells_p95": grid8_cells["p95"],
                    "grid8_fill_x1000_p50": grid8_fill["p50"],
                    "grid8_fill_x1000_p95": grid8_fill["p95"],
                    "grid8_run_density_x1000_p50": grid8_run_density["p50"],
                    "grid8_run_density_x1000_p95": grid8_run_density["p95"],
                }
            )


def candidate_rules():
    rules = []
    for field in ("pixels", "run_count", "bbox_area", "w", "h", "grid8_cells", "grid8_w", "grid8_h"):
        for threshold in (2, 3, 4, 5, 8, 10, 16, 24, 32, 48, 64, 96, 128, 192, 256, 384, 512):
            rules.append((f"{field}<{threshold}", lambda row, f=field, t=threshold: inum(row, f) < t))
    for field in ("grid8_fill_x1000", "grid8_run_density_x1000", "run_pixels_per_run_x100"):
        for threshold in (50, 75, 100, 125, 150, 200, 250, 300, 400, 500, 750, 1000):
            rules.append((f"{field}<{threshold}", lambda row, f=field, t=threshold: inum(row, f) < t))
    for threshold in (300, 400, 500, 600, 800, 1000, 1200, 1500, 2000):
        rules.append(
            (
                f"touched_aspect>{threshold}",
                lambda row, t=threshold: truthy(row, "touched_root") and inum(row, "aspect_x100") > t,
            )
        )
    for threshold in (100, 150, 200, 250, 300, 350, 400, 450, 500):
        rules.append(
            (
                f"touched_fill<{threshold}",
                lambda row, t=threshold: truthy(row, "touched_root") and inum(row, "fill_x1000") < t,
            )
        )
    rules.append(
        (
            "oracle_dead_pixels<256_no_detection_overlap",
            lambda row: (not truthy(row, "touched_root"))
            and (not truthy(row, "overlaps_detection_bbox"))
            and (not truthy(row, "contains_detection_corner"))
            and inum(row, "pixels") < 256,
        )
    )
    return rules


def write_rule_summary(rows, out_path):
    fields = [
        "rule",
        "drop_roots",
        "drop_runs",
        "drop_pixels",
        "lost_touched_roots",
        "lost_detection_overlap_roots",
        "lost_corner_roots",
        "drop_dead_roots",
        "drop_touched_no_overlap_roots",
    ]
    with open(out_path, "w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=fields)
        writer.writeheader()
        for name, predicate in candidate_rules():
            dropped = [row for row in rows if predicate(row)]
            if not dropped:
                continue
            writer.writerow(
                {
                    "rule": name,
                    "drop_roots": len(dropped),
                    "drop_runs": sum(inum(row, "run_count") for row in dropped),
                    "drop_pixels": sum(inum(row, "pixels") for row in dropped),
                    "lost_touched_roots": sum(1 for row in dropped if truthy(row, "touched_root")),
                    "lost_detection_overlap_roots": sum(
                        1 for row in dropped if truthy(row, "overlaps_detection_bbox")
                    ),
                    "lost_corner_roots": sum(1 for row in dropped if truthy(row, "contains_detection_corner")),
                    "drop_dead_roots": sum(1 for row in dropped if component_class(row) == "dead"),
                    "drop_touched_no_overlap_roots": sum(
                        1 for row in dropped if component_class(row) == "touched_no_overlap"
                    ),
                }
            )


def write_frame_summary(rows, out_path):
    fields = [
        "label",
        "all_roots",
        "all_runs",
        "dead_roots",
        "dead_runs",
        "touched_roots",
        "touched_runs",
        "touched_no_overlap_roots",
        "touched_no_overlap_runs",
        "detection_overlap_roots",
        "detection_overlap_runs",
        "dead_run_x1000",
        "touched_no_overlap_run_x1000",
    ]
    grouped = {}
    for row in rows:
        grouped.setdefault(row["label"], []).append(row)
    with open(out_path, "w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=fields)
        writer.writeheader()
        for label in sorted(grouped):
            group = grouped[label]
            all_runs = sum(inum(row, "run_count") for row in group)
            dead = [row for row in group if not truthy(row, "touched_root")]
            touched = [row for row in group if truthy(row, "touched_root")]
            touched_no = [row for row in touched if not truthy(row, "overlaps_detection_bbox")]
            overlap = [row for row in group if truthy(row, "overlaps_detection_bbox")]
            dead_runs = sum(inum(row, "run_count") for row in dead)
            touched_no_runs = sum(inum(row, "run_count") for row in touched_no)
            writer.writerow(
                {
                    "label": label,
                    "all_roots": len(group),
                    "all_runs": all_runs,
                    "dead_roots": len(dead),
                    "dead_runs": dead_runs,
                    "touched_roots": len(touched),
                    "touched_runs": sum(inum(row, "run_count") for row in touched),
                    "touched_no_overlap_roots": len(touched_no),
                    "touched_no_overlap_runs": touched_no_runs,
                    "detection_overlap_roots": len(overlap),
                    "detection_overlap_runs": sum(inum(row, "run_count") for row in overlap),
                    "dead_run_x1000": round(dead_runs * 1000 / all_runs) if all_runs else 0,
                    "touched_no_overlap_run_x1000": round(touched_no_runs * 1000 / all_runs)
                    if all_runs
                    else 0,
                }
            )


def write_report(rows, out_path):
    total_runs = sum(inum(row, "run_count") for row in rows)
    total_pixels = sum(inum(row, "pixels") for row in rows)
    dead = [row for row in rows if not truthy(row, "touched_root")]
    touched = [row for row in rows if truthy(row, "touched_root")]
    touched_no = [row for row in touched if not truthy(row, "overlaps_detection_bbox")]
    overlap = [row for row in rows if truthy(row, "overlaps_detection_bbox")]
    oracle_drop = [
        row
        for row in rows
        if (not truthy(row, "touched_root"))
        and (not truthy(row, "overlaps_detection_bbox"))
        and (not truthy(row, "contains_detection_corner"))
        and inum(row, "pixels") < 256
    ]
    lines = [
        "component venn summary",
        f"roots={len(rows)} runs={total_runs} pixels={total_pixels}",
        f"dead_untouched roots={len(dead)} runs={sum(inum(r, 'run_count') for r in dead)}",
        f"touched roots={len(touched)} runs={sum(inum(r, 'run_count') for r in touched)}",
        f"touched_no_detection_overlap roots={len(touched_no)} runs={sum(inum(r, 'run_count') for r in touched_no)}",
        f"detection_overlap roots={len(overlap)} runs={sum(inum(r, 'run_count') for r in overlap)}",
        "",
        "oracle_safe_dead_rule:",
        "  !touched_root && !overlaps_detection_bbox && !contains_detection_corner && pixels < 256",
        f"  drops roots={len(oracle_drop)} runs={sum(inum(r, 'run_count') for r in oracle_drop)} pixels={sum(inum(r, 'pixels') for r in oracle_drop)}",
        "  this is an oracle diagnostic, not a deployable prefilter by itself",
    ]
    out_path.write_text("\n".join(lines) + "\n")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--component-features", required=True)
    parser.add_argument("--out-dir", required=True)
    args = parser.parse_args()

    rows = read_csv(args.component_features)
    out_dir = Path(args.out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)
    write_class_summary(rows, out_dir / "component_venn_classes.csv")
    write_rule_summary(rows, out_dir / "component_venn_rules.csv")
    write_frame_summary(rows, out_dir / "component_venn_by_frame.csv")
    write_report(rows, out_dir / "component_venn_report.txt")
    print(out_dir)


if __name__ == "__main__":
    main()
