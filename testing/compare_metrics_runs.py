#!/usr/bin/env python3
"""Compare two Eidos support-matrix metrics directories.

This is a lightweight noise guard for focused optimization passes. It compares
matching rows by crate, operation, fixture, formats, path, backend, and method,
then reports time and scratch deltas large enough to deserve a rerun before the
change is kept or rejected.
"""

from __future__ import annotations

import argparse
import sys
from dataclasses import dataclass
from pathlib import Path

from summarize_metrics import EidosRow, format_bytes, format_time_ms, load_eidos_rows, table


@dataclass(frozen=True)
class DeltaRow:
    old: EidosRow
    new: EidosRow
    time_delta_ms: float
    time_delta_pct: float
    scratch_delta_bytes: float


def row_key(row: EidosRow) -> tuple[str, str, str, str, str, str, str, str]:
    return (
        row.crate,
        row.operation,
        row.fixture,
        row.method,
        row.input,
        row.output,
        row.path,
        row.backend,
    )


def compare_rows(old_rows: list[EidosRow], new_rows: list[EidosRow]) -> list[DeltaRow]:
    old_by_key = {row_key(row): row for row in old_rows}
    deltas: list[DeltaRow] = []
    for new in new_rows:
        old = old_by_key.get(row_key(new))
        if old is None:
            continue
        time_delta_ms = new.time_ms - old.time_ms
        time_delta_pct = (time_delta_ms / old.time_ms * 100.0) if old.time_ms else 0.0
        deltas.append(
            DeltaRow(
                old=old,
                new=new,
                time_delta_ms=time_delta_ms,
                time_delta_pct=time_delta_pct,
                scratch_delta_bytes=new.scratch_bytes - old.scratch_bytes,
            )
        )
    return deltas


def delta_summary(
    deltas: list[DeltaRow],
    min_time_pct: float,
    min_time_ms: float,
    min_scratch_bytes: float,
    limit: int,
) -> list[str]:
    regressions = [
        delta
        for delta in deltas
        if delta.time_delta_ms >= min_time_ms and delta.time_delta_pct >= min_time_pct
    ]
    improvements = [
        delta
        for delta in deltas
        if delta.time_delta_ms <= -min_time_ms and delta.time_delta_pct <= -min_time_pct
    ]
    scratch_regressions = [
        delta for delta in deltas if delta.scratch_delta_bytes >= min_scratch_bytes
    ]
    lines = [
        "## Metrics Run Comparison",
        "",
        f"- Matched rows: {len(deltas)}",
        f"- Time regressions over `{min_time_pct:g}%` and `{format_time_ms(min_time_ms)}`: {len(regressions)}",
        f"- Time improvements over `{min_time_pct:g}%` and `{format_time_ms(min_time_ms)}`: {len(improvements)}",
        f"- Scratch regressions over `{format_bytes(min_scratch_bytes)}`: {len(scratch_regressions)}",
        "",
        f"## Top {limit} Time Regressions",
        "",
    ]
    lines.extend(
        table(
            [
                "Crate",
                "Operation",
                "Fixture",
                "Input",
                "Output",
                "Old",
                "New",
                "Delta",
                "Delta %",
                "Scratch Delta",
            ],
            [
                [
                    delta.new.crate,
                    delta.new.operation,
                    delta.new.fixture,
                    delta.new.input,
                    delta.new.output,
                    delta.old.time,
                    delta.new.time,
                    format_time_ms(delta.time_delta_ms),
                    f"{delta.time_delta_pct:.2f}%",
                    format_bytes(delta.scratch_delta_bytes),
                ]
                for delta in sorted(
                    regressions,
                    key=lambda item: (item.time_delta_pct, item.time_delta_ms),
                    reverse=True,
                )[:limit]
            ],
        )
    )
    lines.extend(["", f"## Top {limit} Time Improvements", ""])
    lines.extend(
        table(
            [
                "Crate",
                "Operation",
                "Fixture",
                "Input",
                "Output",
                "Old",
                "New",
                "Delta",
                "Delta %",
                "Scratch Delta",
            ],
            [
                [
                    delta.new.crate,
                    delta.new.operation,
                    delta.new.fixture,
                    delta.new.input,
                    delta.new.output,
                    delta.old.time,
                    delta.new.time,
                    format_time_ms(delta.time_delta_ms),
                    f"{delta.time_delta_pct:.2f}%",
                    format_bytes(delta.scratch_delta_bytes),
                ]
                for delta in sorted(
                    improvements,
                    key=lambda item: (item.time_delta_pct, item.time_delta_ms),
                )[:limit]
            ],
        )
    )
    lines.extend(["", f"## Top {limit} Scratch Regressions", ""])
    lines.extend(
        table(
            [
                "Crate",
                "Operation",
                "Fixture",
                "Input",
                "Output",
                "Old Scratch",
                "New Scratch",
                "Scratch Delta",
                "Old Time",
                "New Time",
            ],
            [
                [
                    delta.new.crate,
                    delta.new.operation,
                    delta.new.fixture,
                    delta.new.input,
                    delta.new.output,
                    delta.old.scratch,
                    delta.new.scratch,
                    format_bytes(delta.scratch_delta_bytes),
                    delta.old.time,
                    delta.new.time,
                ]
                for delta in sorted(
                    scratch_regressions,
                    key=lambda item: item.scratch_delta_bytes,
                    reverse=True,
                )[:limit]
            ],
        )
    )
    return lines


def regression_counts(
    deltas: list[DeltaRow],
    min_time_pct: float,
    min_time_ms: float,
    min_scratch_bytes: float,
) -> tuple[int, int]:
    time_regressions = sum(
        1
        for delta in deltas
        if delta.time_delta_ms >= min_time_ms and delta.time_delta_pct >= min_time_pct
    )
    scratch_regressions = sum(
        1 for delta in deltas if delta.scratch_delta_bytes >= min_scratch_bytes
    )
    return time_regressions, scratch_regressions


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--old", required=True, type=Path, help="baseline metrics directory")
    parser.add_argument("--new", required=True, type=Path, help="candidate metrics directory")
    parser.add_argument("--out", type=Path)
    parser.add_argument("--limit", type=int, default=25)
    parser.add_argument("--min-time-pct", type=float, default=5.0)
    parser.add_argument("--min-time-ms", type=float, default=0.05)
    parser.add_argument("--min-scratch-kib", type=float, default=100.0)
    parser.add_argument(
        "--fail-on-regressions",
        action="store_true",
        help="exit non-zero when any configured time or scratch regression is found",
    )
    args = parser.parse_args()

    deltas = compare_rows(load_eidos_rows(args.old), load_eidos_rows(args.new))
    min_scratch_bytes = args.min_scratch_kib * 1024.0
    lines = [
        "# Metrics Noise Guard",
        "",
        f"- Baseline: `{args.old}`",
        f"- Candidate: `{args.new}`",
        "",
    ]
    lines.extend(
        delta_summary(
            deltas,
            args.min_time_pct,
            args.min_time_ms,
            min_scratch_bytes,
            args.limit,
        )
    )
    text = "\n".join(lines) + "\n"
    if args.out:
        args.out.write_text(text)
    else:
        print(text, end="")
    if args.fail_on_regressions:
        time_regressions, scratch_regressions = regression_counts(
            deltas,
            args.min_time_pct,
            args.min_time_ms,
            min_scratch_bytes,
        )
        if time_regressions or scratch_regressions:
            print(
                "metrics guard failed: "
                f"{time_regressions} time regressions, "
                f"{scratch_regressions} scratch regressions",
                file=sys.stderr,
            )
            sys.exit(1)


if __name__ == "__main__":
    main()
