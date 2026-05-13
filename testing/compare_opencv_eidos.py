#!/usr/bin/env python3
"""Join OpenCV quick-compare metrics with Eidos support-matrix metrics."""

from __future__ import annotations

import argparse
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


def opencv_operation_name(operation: str) -> str:
    return operation


def write_report(opencv: dict[tuple[str, str, str], dict[str, float]], eidos: list[dict[str, str]], out: Path) -> None:
    lines = [
        "# OpenCV vs Eidos Fixture Parity",
        "",
        "| Crate | Operation | Fixture | Eidos Method | Input | Output | Path | Eidos Time | Scratch | OpenCV Opt | Ratio | OpenCV Scalar-ish | Scalar Ratio | Metrics Source |",
        "| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |",
    ]
    matched = 0
    for row in sorted(eidos, key=lambda item: (item["crate"], item["operation"], item["fixture"], item["input"], item["output"])):
        key = (row["crate"], opencv_operation_name(row["operation"]), row["fixture"])
        modes = opencv.get(key)
        if not modes:
            continue
        eidos_ms = parse_time_ms(row["time"])
        opt_ms = modes.get("opencv_optimized_single_thread")
        scalar_ms = modes.get("opencv_scalarish_single_thread")
        opt_ratio = f"{eidos_ms / opt_ms:.2f}x" if opt_ms and opt_ms > 0 else "n/a"
        scalar_ratio = f"{eidos_ms / scalar_ms:.2f}x" if scalar_ms and scalar_ms > 0 else "n/a"
        opt_text = f"{opt_ms:.3f} ms" if opt_ms is not None else "n/a"
        scalar_text = f"{scalar_ms:.3f} ms" if scalar_ms is not None else "n/a"
        lines.append(
            f"| {row['crate']} | {row['operation']} | {row['fixture']} | {row['method']} | "
            f"{row['input']} | {row['output']} | {row['path']} | {row['time']} | {row['scratch']} | "
            f"{opt_text} | {opt_ratio} | {scalar_text} | {scalar_ratio} | {row['source']} |"
        )
        matched += 1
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
