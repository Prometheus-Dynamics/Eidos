#!/usr/bin/env python3
"""Join OpenCV quick-compare metrics with Eidos support-matrix metrics."""

from __future__ import annotations

import argparse
from collections import defaultdict
from pathlib import Path
import re


TIME_RE = re.compile(r"^\s*([0-9.]+)\s*(ns|us|ms|s)\s*$")


def parse_time_ms(value: str) -> float:
    match = TIME_RE.match(value)
    if not match:
        raise ValueError(f"invalid time value: {value!r}")
    amount = float(match.group(1))
    unit = match.group(2)
    if unit == "ns":
        return amount / 1_000_000.0
    if unit == "us":
        return amount / 1_000.0
    if unit == "ms":
        return amount
    return amount * 1_000.0


def markdown_rows(path: Path) -> list[list[str]]:
    rows: list[list[str]] = []
    for line in path.read_text().splitlines():
        line = line.strip()
        if not line.startswith("|") or line.startswith("| ---"):
            continue
        cells = [cell.strip() for cell in line.strip("|").split("|")]
        if cells and cells[0] not in {"Crate", "Fixture"}:
            rows.append(cells)
    return rows


def markdown_tables(path: Path) -> list[tuple[list[str], list[list[str]]]]:
    tables: list[tuple[list[str], list[list[str]]]] = []
    header: list[str] | None = None
    rows: list[list[str]] = []
    for line in path.read_text().splitlines():
        line = line.strip()
        if not line.startswith("|"):
            if header is not None:
                tables.append((header, rows))
                header = None
                rows = []
            continue
        cells = [cell.strip() for cell in line.strip("|").split("|")]
        if line.startswith("| ---"):
            continue
        if header is None:
            header = cells
            rows = []
        else:
            rows.append(cells)
    if header is not None:
        tables.append((header, rows))
    return tables


def load_opencv(path: Path) -> dict[tuple[str, str, str], dict[str, float]]:
    results: dict[tuple[str, str, str], dict[str, float]] = {}
    for cells in markdown_rows(path):
        if len(cells) < 7:
            continue
        crate_name, operation, fixture, mode, time_value = cells[:5]
        key = (crate_name, operation, fixture)
        results.setdefault(key, {})[mode] = parse_time_ms(time_value)
    return results


def load_eidos(metrics_dirs: list[Path]) -> list[dict[str, str]]:
    reports: list[dict[str, str]] = []
    for metrics_dir in metrics_dirs:
        for path in sorted(metrics_dir.glob("*.md")):
            if path.name in {"index.md", "coverage.md"}:
                continue
            crate_name = path.stem
            for header, rows in markdown_tables(path):
                by_name = {name: index for index, name in enumerate(header)}
                required = [
                    "Fixture",
                    "Operation",
                    "Method",
                    "Input",
                    "Output",
                    "Declared Path",
                    "Time/iter",
                    "Scratch",
                ]
                if any(name not in by_name for name in required):
                    continue
                for cells in rows:
                    reports.append(
                        {
                            "crate": crate_name,
                            "fixture": cells[by_name["Fixture"]],
                            "operation": cells[by_name["Operation"]],
                            "method": cells[by_name["Method"]],
                            "input": cells[by_name["Input"]],
                            "output": cells[by_name["Output"]],
                            "path": cells[by_name["Declared Path"]],
                            "time": cells[by_name["Time/iter"]],
                            "scratch": cells[by_name["Scratch"]],
                            "source": str(metrics_dir),
                        }
                    )
    return reports


def opencv_operation_name(row: dict[str, str]) -> str:
    operation = row["operation"]
    if operation == "threshold":
        return "threshold_ge"
    if operation == "remap":
        return "remap_identity_nearest"
    if operation.startswith("bayer_demosaic"):
        return f"{operation}:{row['input']}->{row['output']}"
    return operation


PACKED_COLOR_FORMATS = {"RG24", "RGB3", "BGR3", "BG24", "RGBA", "BGRA"}
PACKED_LUMA_FORMATS = {"YUYV"}
NATIVE_LUMA_FORMATS = {"R8", "GREY"}


def gap_bucket(row: dict[str, str]) -> str:
    if row["operation"].startswith("bayer_demosaic"):
        return "bayer"
    if row["path"] == "DerivedLuma" or row["input"] in PACKED_LUMA_FORMATS:
        return "packed-or-derived-luma"
    if row["input"] == "NV12" or row["output"] == "NV12":
        return "native-nv12"
    if row["input"] in PACKED_COLOR_FORMATS or row["output"] in PACKED_COLOR_FORMATS:
        return "packed-color-native"
    if row["input"] in NATIVE_LUMA_FORMATS or row["output"] in NATIVE_LUMA_FORMATS:
        return "native-gray-r8"
    return "native-other"


def parity_class(row: dict[str, str]) -> str:
    if row["operation"].startswith("bayer_demosaic"):
        return "strict-pattern-output"
    if row["input"] == "NV12" or row["output"] == "NV12":
        return "source-format-cost-mismatch"
    if row["path"] == "DerivedLuma" or row["input"] in PACKED_LUMA_FORMATS:
        return "source-format-cost-mismatch"
    if row["input"] in PACKED_COLOR_FORMATS or row["output"] in PACKED_COLOR_FORMATS:
        return "format-layout-mismatch"
    if row["operation"] == "threshold":
        return "strict-ge"
    if row["operation"] == "remap":
        return "identity-map"
    return "strict"


def ratio_text(eidos_ms: float, other_ms: float | None) -> tuple[str, float | None]:
    if other_ms and other_ms > 0:
        ratio = eidos_ms / other_ms
        return f"{ratio:.2f}x", ratio
    return "n/a", None


def write_report(opencv: dict[tuple[str, str, str], dict[str, float]], eidos: list[dict[str, str]], out: Path) -> None:
    rows: list[dict[str, str | float | None]] = []
    matched = 0
    for row in sorted(eidos, key=lambda item: (item["crate"], item["operation"], item["fixture"], item["input"], item["output"])):
        key = (row["crate"], opencv_operation_name(row), row["fixture"])
        modes = opencv.get(key)
        if not modes:
            continue
        eidos_ms = parse_time_ms(row["time"])
        opt_ms = modes.get("opencv_optimized_single_thread")
        scalar_ms = modes.get("opencv_scalarish_single_thread")
        opt_ratio, opt_ratio_value = ratio_text(eidos_ms, opt_ms)
        scalar_ratio, _ = ratio_text(eidos_ms, scalar_ms)
        rows.append(
            {
                **row,
                "bucket": gap_bucket(row),
                "parity": parity_class(row),
                "opencv_operation": key[1],
                "opencv_opt": f"{opt_ms:.3f} ms" if opt_ms is not None else "n/a",
                "ratio": opt_ratio,
                "ratio_value": opt_ratio_value,
                "opencv_scalar": f"{scalar_ms:.3f} ms" if scalar_ms is not None else "n/a",
                "scalar_ratio": scalar_ratio,
            }
        )
        matched += 1

    by_bucket: dict[str, list[dict[str, str | float | None]]] = defaultdict(list)
    for row in rows:
        by_bucket[str(row["bucket"])].append(row)

    lines = [
        "# OpenCV vs Eidos Fixture Parity",
        "",
        "## Gap Buckets",
        "",
        "| Bucket | Rows | >1.50x OpenCV | Worst Ratio | Worst Sample |",
        "| --- | ---: | ---: | ---: | --- |",
    ]
    for bucket in [
        "native-gray-r8",
        "native-nv12",
        "native-other",
        "bayer",
        "packed-color-native",
        "packed-or-derived-luma",
    ]:
        bucket_rows = by_bucket.get(bucket, [])
        over = [
            row
            for row in bucket_rows
            if isinstance(row["ratio_value"], float) and row["ratio_value"] > 1.5
        ]
        worst = max(
            (row for row in bucket_rows if isinstance(row["ratio_value"], float)),
            key=lambda row: row["ratio_value"],
            default=None,
        )
        if worst is None:
            worst_ratio = "n/a"
            worst_sample = "n/a"
        else:
            worst_ratio = str(worst["ratio"])
            worst_sample = (
                f"{worst['crate']}::{worst['operation']} {worst['fixture']} "
                f"{worst['input']}->{worst['output']}"
            )
        lines.append(
            f"| {bucket} | {len(bucket_rows)} | {len(over)} | {worst_ratio} | {worst_sample} |"
        )
    lines.extend(
        [
            "",
            "## Rows",
            "",
        "| Crate | Operation | OpenCV Operation | Fixture | Parity | Eidos Method | Input | Output | Path | Bucket | Eidos Time | Scratch | OpenCV Opt | Ratio | OpenCV Scalar-ish | Scalar Ratio | Metrics Source |",
        "| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |",
        ]
    )
    for row in rows:
        lines.append(
            f"| {row['crate']} | {row['operation']} | {row['opencv_operation']} | {row['fixture']} | "
            f"{row['parity']} | {row['method']} | {row['input']} | {row['output']} | {row['path']} | "
            f"{row['bucket']} | {row['time']} | {row['scratch']} | "
            f"{row['opencv_opt']} | {row['ratio']} | {row['opencv_scalar']} | {row['scalar_ratio']} | {row['source']} |"
        )
    lines.insert(2, f"- Matched rows: {matched}")
    lines.insert(3, "")
    out.write_text("\n".join(lines) + "\n")


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--opencv", required=True, type=Path)
    parser.add_argument("--eidos", required=True, nargs="+", type=Path)
    parser.add_argument("--out", required=True, type=Path)
    args = parser.parse_args()
    write_report(load_opencv(args.opencv), load_eidos(args.eidos), args.out)


if __name__ == "__main__":
    main()
