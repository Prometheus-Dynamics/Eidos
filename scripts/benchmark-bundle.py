#!/usr/bin/env python3
"""Merge host and aarch64 board matrix runs and the coverage ledger into one data set.

    scripts/benchmark-bundle.py --run HOST_RUN --run EIDOS_AARCH64_RUN --output-dir BUNDLE

Each `--run` is a multi-pass output directory written by
`bench-myra-opencv5-matrix.py --sizes ...` or `bench-myra-opencv5-aarch64.py`.
The bundle is `bench-bundle.json` plus `bench-rows.csv`, `bench-coverage.csv`
and `bench-platforms.csv`. The schema is documented, and versioned, in
`docs/benchmark-bundle-schema.md`; change both together.
"""

from __future__ import annotations

import argparse
import csv
import json
import math
import pathlib
from collections import defaultdict

ROOT = pathlib.Path(__file__).resolve().parents[1]
SCHEMA_VERSION = 1
AXES = ("portable-simd", "x86", "neon", "rayon")
# Worst status first: an operation cell is only as covered as its worst path.
STATUS_ORDER = ("missing", "untelemetered", "covered", "inapplicable")
ROW_FIELDS = [
    "platform",
    "thread_mode",
    "threads",
    "size_label",
    "input_width",
    "input_height",
    "input_pixels",
    "canonical_size",
    "category",
    "operation",
    "input_format",
    "output_format",
    "status",
    "skip_reason",
    "reference_kind",
    "semantic_status",
    "equivalence_status",
    "output_checksum_match",
    "eidos_implementation",
    "eidos_median_ns",
    "opencv_median_ns",
    "eidos_ns_per_pixel",
    "opencv_ns_per_pixel",
    "opencv_over_eidos_speedup",
    "winner",
    "eidos_backend",
    "eidos_path",
    "support_crate",
    "support_operation",
    "heap_status",
    "eidos_heap_allocs",
    "eidos_heap_alloc_bytes",
    "eidos_heap_peak_extra_bytes",
    "eidos_heap_retained_bytes",
    "eidos_heap_setup_bytes",
    "opencv_heap_allocs",
    "opencv_heap_alloc_bytes",
    "opencv_heap_peak_extra_bytes",
    "opencv_heap_retained_bytes",
    "opencv_heap_setup_bytes",
    *[f"coverage_{axis.replace('-', '_')}" for axis in AXES],
    "coverage_match",
]
COVERAGE_FIELDS = [
    "support_crate",
    "support_operation",
    "input_format",
    "output_format",
    "path",
    "axis",
    "status",
    "reason",
]
PLATFORM_FIELDS = [
    "platform",
    "cpu_model",
    "kernel",
    "machine",
    "cxx",
    "rustc",
    "eidos_commit",
    "eidos_dirty",
    "styx_revision",
    "date_utc",
    "smoke",
    "samples",
    "warmup",
    "min_sample_ms",
    "cpu_affinity",
]
HEAP_SUFFIXES = (
    "heap_allocs",
    "heap_alloc_bytes",
    "heap_peak_extra_bytes",
    "heap_retained_bytes",
    "heap_setup_bytes",
)
Cell = tuple[str, str, str, str]


def read_csv(path: pathlib.Path) -> list[dict[str, str]]:
    if not path.is_file():
        return []
    with path.open(newline="") as source:
        return list(csv.DictReader(source))


def read_variants(runs: list[pathlib.Path]) -> dict[tuple[str, str], tuple[str, str]]:
    """(category, benchmark_operation) -> (support crate, support operation)."""
    for run in runs:
        rows = read_csv(run / "inputs/operation_variants.csv")
        if rows:
            return {
                (row["category"], row["benchmark_operation"]): (
                    row["support_crate"],
                    row["support_operation"],
                )
                for row in rows
            }
    raise SystemExit("no run has inputs/operation_variants.csv; rerun with the current runner")


class Coverage:
    def __init__(self, ledger: list[dict[str, str]]) -> None:
        self.by_cell: dict[tuple[str, str, str, str], list[dict[str, str]]] = defaultdict(list)
        self.by_operation: dict[tuple[str, str], list[dict[str, str]]] = defaultdict(list)
        for row in ledger:
            self.by_cell[(row["crate"], row["operation"], row["input_format"], row["output_format"])].append(row)
            self.by_operation[(row["crate"], row["operation"])].append(row)

    def lookup(self, support: tuple[str, str], input_format: str, output_format: str) -> dict[str, str]:
        rows = self.by_cell.get((*support, input_format, output_format))
        match = "cell"
        if not rows:
            rows = self.by_operation.get(support)
            match = "operation" if rows else "none"
        result = {"coverage_match": match, "eidos_path": ""}
        for axis in AXES:
            statuses = {row["status"] for row in rows or [] if row["axis"] == axis}
            worst = next((status for status in STATUS_ORDER if status in statuses), "not_in_ledger")
            result[f"coverage_{axis.replace('-', '_')}"] = worst
        if match == "cell":
            result["eidos_path"] = "|".join(sorted({row["path"] for row in rows or []}))
        return result


def ns_per_pixel(value: str, pixels: int) -> str:
    return f"{float(value) / pixels:.6f}" if value and pixels else ""


def measured_row(cell: dict[str, str], variants, coverage: Coverage) -> dict[str, object]:
    width, height = int(cell["input_width"]), int(cell["input_height"])
    pixels = width * height
    support = variants.get((cell["category"], cell["operation"]), ("", ""))
    row: dict[str, object] = {
        **{name: cell.get(name, "") for name in ROW_FIELDS},
        "input_pixels": pixels,
        "status": "measured",
        "winner": cell["performance_winner"],
        "eidos_ns_per_pixel": ns_per_pixel(cell["eidos_median_ns"], pixels),
        "opencv_ns_per_pixel": ns_per_pixel(cell["opencv_median_ns"], pixels),
        "support_crate": support[0],
        "support_operation": support[1],
        "heap_status": cell.get("heap_status") or "not_requested",
    }
    row.update(coverage.lookup(support, cell["input_format"], cell["output_format"]))
    return row


def skipped_row(
    skip: dict[str, str],
    sizes: dict[str, tuple[int, int]],
    implementation: dict[str, str],
    variants,
    coverage: Coverage,
) -> dict[str, object]:
    width, height = sizes.get(skip["size_label"], (0, 0))
    support = variants.get((skip["category"], skip["operation"]), ("", ""))
    row: dict[str, object] = {name: "" for name in ROW_FIELDS}
    row.update({name: skip[name] for name in ("platform", "thread_mode", "threads", "size_label", "canonical_size", "category", "operation", "input_format", "output_format")})
    row.update(
        {
            "input_width": width,
            "input_height": height,
            "input_pixels": width * height,
            "status": "skipped",
            "skip_reason": f"{skip['pass_kind']}: {skip['reason']}",
            "eidos_implementation": implementation.get(skip["thread_mode"], ""),
            "support_crate": support[0],
            "support_operation": support[1],
            "heap_status": "skipped",
        }
    )
    row.update(coverage.lookup(support, skip["input_format"], skip["output_format"]))
    return row


def heap_only_skips(rows: list[dict[str, object]], skips: list[dict[str, str]]) -> None:
    """A cell whose timing ran but whose heap pass failed keeps its timing row."""
    reasons = {
        (s["platform"], s["thread_mode"], s["size_label"], s["category"], s["operation"], s["input_format"], s["output_format"]): s["reason"]
        for s in skips
        if s["pass_kind"] == "heap"
    }
    for row in rows:
        key = tuple(str(row[name]) for name in ("platform", "thread_mode", "size_label", "category", "operation", "input_format", "output_format"))
        if key in reasons:
            row["heap_status"] = f"skipped: {reasons[key]}"


def geomean(values: list[float]) -> float | None:
    return math.exp(sum(map(math.log, values)) / len(values)) if values else None


def summaries(rows: list[dict[str, object]]) -> list[dict[str, object]]:
    groups: dict[tuple, list[dict[str, object]]] = defaultdict(list)
    for row in rows:
        if row["status"] == "measured":
            groups[(row["platform"], row["thread_mode"], row["size_label"])].append(row)
    output = []
    for (platform_name, thread_mode, size_label), members in sorted(groups.items()):
        for scope, scoped in (
            ("all_api_work", members),
            ("exact_semantic", [r for r in members if r["equivalence_status"] == "exact_checksum"]),
        ):
            ratios = [float(r["opencv_over_eidos_speedup"]) for r in scoped]
            mean = geomean(ratios)
            output.append(
                {
                    "platform": platform_name,
                    "thread_mode": thread_mode,
                    "size_label": size_label,
                    "scope": scope,
                    "cells": len(scoped),
                    "eidos_wins": sum(r["winner"] == "eidos" for r in scoped),
                    "opencv_wins": sum(r["winner"] == "opencv" for r in scoped),
                    "opencv_over_eidos_geomean": None if mean is None else round(mean, 6),
                }
            )
    return output


def load_run(run: pathlib.Path, variants, coverage: Coverage) -> tuple[dict[str, object], list[dict[str, object]], list[dict[str, str]]]:
    platform_path = run / "platform.json"
    if not platform_path.is_file():
        raise SystemExit(f"{run} has no platform.json; it is not a multi-pass run")
    info = json.loads(platform_path.read_text())
    build_info = run / "opencv_build_info.txt"
    info["opencv_build_info"] = build_info.read_text() if build_info.is_file() else ""
    sizes = {size["label"]: (size["width"], size["height"]) for size in info.get("sizes", [])}
    implementation = dict(info.get("eidos_implementations", {}))
    rows = [measured_row(cell, variants, coverage) for cell in read_csv(run / "cell_summary.csv")]
    skips = read_csv(run / "skipped_cells.csv")
    heap_only_skips(rows, skips)
    measured = {
        tuple(str(row[name]) for name in ("thread_mode", "size_label", "category", "operation", "input_format", "output_format"))
        for row in rows
    }
    seen: set[tuple[str, ...]] = set()
    for skip in skips:
        key = tuple(skip[name] for name in ("thread_mode", "size_label", "category", "operation", "input_format", "output_format"))
        if skip["pass_kind"] == "timing" and key not in measured and key not in seen:
            seen.add(key)
            rows.append(skipped_row(skip, sizes, implementation, variants, coverage))
    runs = read_csv(run / "runs.csv")
    return info, rows, runs


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--run", type=pathlib.Path, action="append", required=True)
    parser.add_argument("--coverage", type=pathlib.Path, default=ROOT / "docs/backend-coverage.csv")
    parser.add_argument("--output-dir", type=pathlib.Path, required=True)
    args = parser.parse_args()
    runs = [run.resolve() for run in args.run]
    variants = read_variants(runs)
    ledger = read_csv(args.coverage)
    coverage = Coverage(ledger)

    platforms: list[dict[str, object]] = []
    rows: list[dict[str, object]] = []
    processes: list[dict[str, str]] = []
    for run in runs:
        info, run_rows, run_processes = load_run(run, variants, coverage)
        if any(p["platform"] == info["platform"] for p in platforms):
            raise SystemExit(f"two runs for platform {info['platform']}")
        info["run_dir"] = str(run)
        platforms.append(info)
        rows += run_rows
        processes += run_processes
    rows.sort(key=lambda r: tuple(str(r[name]) for name in ("platform", "thread_mode", "size_label", "category", "operation", "input_format", "output_format")))

    supports = {(row["support_crate"], row["support_operation"]) for row in rows}
    coverage_rows = [
        {
            "support_crate": row["crate"],
            "support_operation": row["operation"],
            **{name: row[name] for name in ("input_format", "output_format", "path", "axis", "status", "reason")},
        }
        for row in ledger
        if (row["crate"], row["operation"]) in supports
    ]
    output = args.output_dir.resolve()
    output.mkdir(parents=True, exist_ok=True)
    bundle = {
        "schema": "eidos-benchmark-bundle",
        "schema_version": SCHEMA_VERSION,
        "row_fields": ROW_FIELDS,
        "platforms": platforms,
        "rows": rows,
        "summaries": summaries(rows),
        "processes": processes,
        "coverage": coverage_rows,
        "coverage_source": str(args.coverage.resolve()),
    }
    (output / "bench-bundle.json").write_text(json.dumps(bundle, indent=1, sort_keys=False) + "\n")
    for name, fields, data in (
        ("bench-rows.csv", ROW_FIELDS, rows),
        ("bench-coverage.csv", COVERAGE_FIELDS, coverage_rows),
        ("bench-platforms.csv", PLATFORM_FIELDS, platforms),
    ):
        with (output / name).open("w", newline="") as target:
            writer = csv.DictWriter(target, fieldnames=fields, extrasaction="ignore", lineterminator="\n")
            writer.writeheader()
            writer.writerows(data)
    print(f"Bundle: {output / 'bench-bundle.json'} ({len(rows)} rows, {len(platforms)} platforms)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
