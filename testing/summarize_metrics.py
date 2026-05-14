#!/usr/bin/env python3
"""Summarize Eidos support-matrix metrics and optional OpenCV joins."""

from __future__ import annotations

import argparse
from collections.abc import Callable, Hashable
from dataclasses import dataclass
from pathlib import Path
import re
from statistics import median


TIME_RE = re.compile(r"^\s*([0-9.]+)\s*(ns|us|ms|s)\s*$")
BYTES_RE = re.compile(r"^\s*([0-9.]+)\s*(B|KiB|MiB|GiB)\s*$")
RATIO_RE = re.compile(r"^\s*([0-9.]+)x\s*$")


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


def parse_bytes(value: str) -> float:
    value = value.strip()
    if value == "0 B":
        return 0.0
    match = BYTES_RE.match(value)
    if not match:
        raise ValueError(f"invalid byte value: {value!r}")
    amount = float(match.group(1))
    unit = match.group(2)
    if unit == "B":
        return amount
    if unit == "KiB":
        return amount * 1024.0
    if unit == "MiB":
        return amount * 1024.0 * 1024.0
    return amount * 1024.0 * 1024.0 * 1024.0


def parse_ratio(value: str) -> float | None:
    match = RATIO_RE.match(value)
    return float(match.group(1)) if match else None


def format_time_ms(value: float) -> str:
    sign = "-" if value < 0.0 else ""
    value = abs(value)
    if value >= 1000.0:
        return f"{sign}{value / 1000.0:.2f} s"
    if value >= 1.0:
        return f"{sign}{value:.2f} ms"
    if value >= 0.001:
        return f"{sign}{value * 1000.0:.2f} us"
    return f"{sign}{value * 1_000_000.0:.0f} ns"


def format_bytes(value: float) -> str:
    sign = "-" if value < 0.0 else ""
    value = abs(value)
    if value >= 1024.0 * 1024.0:
        return f"{sign}{value / (1024.0 * 1024.0):.2f} MiB"
    if value >= 1024.0:
        return f"{sign}{value / 1024.0:.2f} KiB"
    return f"{sign}{value:.0f} B"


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
        if line.startswith("| ---"):
            continue
        cells = [cell.strip() for cell in line.strip("|").split("|")]
        if header is None:
            header = cells
        else:
            rows.append(cells)
    if header is not None:
        tables.append((header, rows))
    return tables


@dataclass(frozen=True)
class EidosRow:
    crate: str
    fixture: str
    operation: str
    method: str
    input: str
    output: str
    path: str
    backend: str
    time: str
    time_ms: float
    scratch: str
    scratch_bytes: float


@dataclass(frozen=True)
class CompareRow:
    crate: str
    operation: str
    fixture: str
    method: str
    input: str
    output: str
    path: str
    time: str
    time_ms: float
    scratch: str
    scratch_bytes: float
    opencv_opt: str
    ratio: float | None


def load_eidos_rows(metrics_dir: Path) -> list[EidosRow]:
    reports: list[EidosRow] = []
    for path in sorted(metrics_dir.glob("*.md")):
        if path.name in {"index.md", "coverage.md"}:
            continue
        for header, rows in markdown_tables(path):
            by_name = {name: index for index, name in enumerate(header)}
            required = [
                "Fixture",
                "Operation",
                "Method",
                "Input",
                "Output",
                "Declared Path",
                "Backend",
                "Time/iter",
                "Scratch",
            ]
            if any(name not in by_name for name in required):
                continue
            for cells in rows:
                time = cells[by_name["Time/iter"]]
                scratch = cells[by_name["Scratch"]]
                reports.append(
                    EidosRow(
                        crate=path.stem,
                        fixture=cells[by_name["Fixture"]],
                        operation=cells[by_name["Operation"]],
                        method=cells[by_name["Method"]],
                        input=cells[by_name["Input"]],
                        output=cells[by_name["Output"]],
                        path=cells[by_name["Declared Path"]],
                        backend=cells[by_name["Backend"]],
                        time=time,
                        time_ms=parse_time_ms(time),
                        scratch=scratch,
                        scratch_bytes=parse_bytes(scratch),
                    )
                )
    return reports


def load_compare_rows(path: Path) -> list[CompareRow]:
    reports: list[CompareRow] = []
    for header, rows in markdown_tables(path):
        by_name = {name: index for index, name in enumerate(header)}
        required = [
            "Crate",
            "Operation",
            "Fixture",
            "Eidos Method",
            "Input",
            "Output",
            "Path",
            "Eidos Time",
            "Scratch",
            "OpenCV Opt",
            "Ratio",
        ]
        if any(name not in by_name for name in required):
            continue
        for cells in rows:
            ratio = parse_ratio(cells[by_name["Ratio"]])
            time = cells[by_name["Eidos Time"]]
            scratch = cells[by_name["Scratch"]]
            reports.append(
                CompareRow(
                    crate=cells[by_name["Crate"]],
                    operation=cells[by_name["Operation"]],
                    fixture=cells[by_name["Fixture"]],
                    method=cells[by_name["Eidos Method"]],
                    input=cells[by_name["Input"]],
                    output=cells[by_name["Output"]],
                    path=cells[by_name["Path"]],
                    time=time,
                    time_ms=parse_time_ms(time),
                    scratch=scratch,
                    scratch_bytes=parse_bytes(scratch),
                    opencv_opt=cells[by_name["OpenCV Opt"]],
                    ratio=ratio,
                )
            )
    return reports


def table(headers: list[str], rows: list[list[str]]) -> list[str]:
    out = [
        "| " + " | ".join(headers) + " |",
        "| " + " | ".join("---" for _ in headers) + " |",
    ]
    out.extend("| " + " | ".join(row) + " |" for row in rows)
    return out


def eidos_summary(rows: list[EidosRow], limit: int, slow_ms: float, scratch_bytes: float) -> list[str]:
    lines = ["## Eidos Summary", ""]
    lines.extend(
        table(
            ["Crate", "Rows", "Worst Time", "Worst Row", "Peak Scratch", "Peak Scratch Row", f">{slow_ms:g} ms", f">{format_bytes(scratch_bytes)}"],
            [
                [
                    crate,
                    str(len(crate_rows)),
                    worst.time,
                    f"{worst.operation} {worst.fixture} {worst.input}->{worst.output}",
                    peak.scratch,
                    f"{peak.operation} {peak.fixture} {peak.input}->{peak.output}",
                    str(sum(1 for row in crate_rows if row.time_ms > slow_ms)),
                    str(sum(1 for row in crate_rows if row.scratch_bytes > scratch_bytes)),
                ]
                for crate, crate_rows in sorted(group_by(rows, lambda row: row.crate).items())
                for worst in [max(crate_rows, key=lambda row: row.time_ms)]
                for peak in [max(crate_rows, key=lambda row: row.scratch_bytes)]
            ],
        )
    )
    lines.extend(["", "## Fixture Summary", ""])
    lines.extend(
        table(
            ["Fixture", "Rows", "Worst Time", "Worst Row", "Peak Scratch", "Peak Scratch Row", f">{slow_ms:g} ms", f">{format_bytes(scratch_bytes)}"],
            [
                [
                    fixture,
                    str(len(fixture_rows)),
                    worst.time,
                    f"{worst.crate}::{worst.operation} {worst.input}->{worst.output}",
                    peak.scratch,
                    f"{peak.crate}::{peak.operation} {peak.input}->{peak.output}",
                    str(sum(1 for row in fixture_rows if row.time_ms > slow_ms)),
                    str(sum(1 for row in fixture_rows if row.scratch_bytes > scratch_bytes)),
                ]
                for fixture, fixture_rows in sorted(group_by(rows, lambda row: row.fixture).items())
                for worst in [max(fixture_rows, key=lambda row: row.time_ms)]
                for peak in [max(fixture_rows, key=lambda row: row.scratch_bytes)]
            ],
        )
    )
    lines.extend(["", f"## Top {limit} Slow Rows", ""])
    lines.extend(
        table(
            ["Crate", "Operation", "Fixture", "Input", "Output", "Backend", "Time", "Scratch"],
            [
                [row.crate, row.operation, row.fixture, row.input, row.output, row.backend, row.time, row.scratch]
                for row in sorted(rows, key=lambda row: row.time_ms, reverse=True)[:limit]
            ],
        )
    )
    lines.extend(["", f"## Top {limit} Operation Fixture Worst Cases", ""])
    operation_fixture_rows = []
    for (crate, operation), operation_rows in sorted(
        group_by(rows, lambda row: (row.crate, row.operation)).items()
    ):
        worst = max(operation_rows, key=lambda row: row.time_ms)
        camera_rows = [row for row in operation_rows if row.fixture == "camera_frame"]
        camera_worst = max(camera_rows, key=lambda row: row.time_ms) if camera_rows else None
        operation_fixture_rows.append((worst.time_ms, crate, operation, worst, camera_worst, len(operation_rows)))
    lines.extend(
        table(
            ["Crate", "Operation", "Rows", "Worst Fixture", "Worst Time", "Camera Worst", "Camera Time", "Worst Sample"],
            [
                [
                    crate,
                    operation,
                    str(count),
                    worst.fixture,
                    worst.time,
                    camera_worst.fixture if camera_worst else "n/a",
                    camera_worst.time if camera_worst else "n/a",
                    f"{worst.input}->{worst.output} {worst.backend}",
                ]
                for _, crate, operation, worst, camera_worst, count in sorted(
                    operation_fixture_rows, reverse=True
                )[:limit]
            ],
        )
    )
    lines.extend(["", f"## Top {limit} Scratch Rows", ""])
    lines.extend(
        table(
            ["Crate", "Operation", "Fixture", "Input", "Output", "Time", "Scratch"],
            [
                [row.crate, row.operation, row.fixture, row.input, row.output, row.time, row.scratch]
                for row in sorted(rows, key=lambda row: row.scratch_bytes, reverse=True)[:limit]
            ],
        )
    )
    flagged = [row for row in rows if row.time_ms > slow_ms or row.scratch_bytes > scratch_bytes]
    lines.extend(["", f"## Rows Over {slow_ms:g} ms Or {format_bytes(scratch_bytes)} Scratch", ""])
    lines.extend(
        table(
            ["Crate", "Operation", "Fixture", "Input", "Output", "Backend", "Time", "Scratch"],
            [
                [row.crate, row.operation, row.fixture, row.input, row.output, row.backend, row.time, row.scratch]
                for row in sorted(flagged, key=lambda row: (max(row.time_ms / slow_ms, row.scratch_bytes / scratch_bytes), row.time_ms), reverse=True)[: limit * 4]
            ],
        )
    )
    return lines


def compare_summary(rows: list[CompareRow], limit: int, ratio_threshold: float) -> list[str]:
    comparable = [row for row in rows if row.ratio is not None]
    over = [row for row in comparable if row.ratio and row.ratio > ratio_threshold]
    at_or_better = [row for row in comparable if row.ratio and row.ratio <= 1.0]
    lines = [
        "## OpenCV Comparison Summary",
        "",
        f"- Matched rows: {len(comparable)}",
        f"- Rows over {ratio_threshold:.2f}x optimized OpenCV: {len(over)}",
        f"- Rows at or faster than optimized OpenCV: {len(at_or_better)}",
        "",
        f"## Top {limit} OpenCV Gaps",
        "",
    ]
    lines.extend(
        table(
            ["Crate", "Operation", "Fixture", "Input", "Output", "Path", "Eidos", "Scratch", "OpenCV", "Ratio"],
            [
                [
                    row.crate,
                    row.operation,
                    row.fixture,
                    row.input,
                    row.output,
                    row.path,
                    row.time,
                    row.scratch,
                    row.opencv_opt,
                    f"{row.ratio:.2f}x" if row.ratio is not None else "n/a",
                ]
                for row in sorted(comparable, key=lambda row: row.ratio or 0.0, reverse=True)[:limit]
            ],
        )
    )
    lines.extend(["", "## Operation-Level OpenCV Gaps", ""])
    operation_rows = []
    for (crate, operation), group in sorted(group_by(comparable, lambda row: (row.crate, row.operation)).items()):
        ratios = [row.ratio for row in group if row.ratio is not None]
        if not ratios:
            continue
        worst = max(group, key=lambda row: row.ratio or 0.0)
        operation_rows.append((max(ratios), median(ratios), min(ratios), crate, operation, worst, len(group)))
    lines.extend(
        table(
            ["Crate", "Operation", "Rows", "Worst", "Median", "Best", "Worst Sample"],
            [
                [
                    crate,
                    operation,
                    str(count),
                    f"{worst_ratio:.2f}x",
                    f"{median_ratio:.2f}x",
                    f"{best_ratio:.2f}x",
                    f"{worst.fixture} {worst.input}->{worst.output} {worst.time} vs {worst.opencv_opt}",
                ]
                for worst_ratio, median_ratio, best_ratio, crate, operation, worst, count in sorted(operation_rows, reverse=True)[:limit]
            ],
        )
    )
    return lines


def group_by(items: list, key_fn: Callable[[object], Hashable]) -> dict[Hashable, list]:
    grouped: dict[Hashable, list] = {}
    for item in items:
        grouped.setdefault(key_fn(item), []).append(item)
    return grouped


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--metrics-dir", required=True, type=Path)
    parser.add_argument("--opencv-join", type=Path)
    parser.add_argument("--out", type=Path)
    parser.add_argument("--limit", type=int, default=25)
    parser.add_argument("--slow-ms", type=float, default=10.0)
    parser.add_argument("--scratch-kib", type=float, default=100.0)
    parser.add_argument("--ratio", type=float, default=1.5)
    args = parser.parse_args()

    lines = [
        "# Metrics Gap Summary",
        "",
        f"- Metrics directory: `{args.metrics_dir}`",
        f"- Slow threshold: `{args.slow_ms:g} ms`",
        f"- Scratch threshold: `{args.scratch_kib:g} KiB`",
        f"- OpenCV ratio threshold: `{args.ratio:.2f}x`",
        "",
    ]
    eidos_rows = load_eidos_rows(args.metrics_dir)
    lines.extend(eidos_summary(eidos_rows, args.limit, args.slow_ms, args.scratch_kib * 1024.0))
    if args.opencv_join:
        lines.extend([""])
        lines.extend(compare_summary(load_compare_rows(args.opencv_join), args.limit, args.ratio))
    text = "\n".join(lines) + "\n"
    if args.out:
        args.out.write_text(text)
    else:
        print(text, end="")


if __name__ == "__main__":
    main()
