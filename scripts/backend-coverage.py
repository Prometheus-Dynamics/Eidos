#!/usr/bin/env python3
"""Build the backend coverage ledger from support-harness route observations.

Every support-matrix cell (crate, operation, input/output format, path) is
checked on four axes. `portable-simd`, `x86` and `neon` are vector backends;
`rayon` is the executor. Each axis is judged from one feature profile's
`support_matrix --metrics-dir` output (`route-observations.csv`):

- covered: some observation of the cell in that profile selected the axis;
- missing: the cell was observed and reported telemetry, but never selected it;
- untelemetered: the cell ran without reporting operation telemetry;
- inapplicable: the policy file excludes the cell, with a reason.

Policy rows (`docs/backend-coverage-policy.csv`) are
`crate,operation,input_format,output_format,path,axis,reason`. Every column
but `reason` is an fnmatch pattern (`*A` is the four-byte RGBA/BGRA formats,
`*3` and `*24` the three-byte ones); an empty `input_format`, `output_format`
or `path` (or a file without those columns) means any value, and `axis` may
be `*`. The first matching row decides a cell. Observed coverage always wins,
so a row that matches a covered cell is stale and the ledger warns: scope it
to the formats and paths that are actually inapplicable.

`ledger` merges observation directories into `docs/backend-coverage.csv` and
a Markdown summary. `run` builds and runs the profiles first: the x86 ones
locally, and `neon` on an aarch64 board through a cargo runner. It then
writes the ledger. For the aarch64 board dev board (<board> is its address):

    scripts/backend-coverage.py run --work-dir target/backend-coverage \
        --aarch64-runner scripts/aarch64-remote-runner.sh \
        --aarch64-remote root@<board>:/tmp/eidos-dev
"""

from __future__ import annotations

import argparse
import csv
import fnmatch
import os
import pathlib
import subprocess
import sys
from collections import Counter, defaultdict

ROOT = pathlib.Path(__file__).resolve().parents[1]
DEFAULT_LEDGER = ROOT / "docs/backend-coverage.csv"
DEFAULT_SUMMARY = ROOT / "docs/backend-coverage.md"
DEFAULT_POLICY = ROOT / "docs/backend-coverage-policy.csv"

AXES = ("portable-simd", "x86", "neon", "rayon")
CELL_FIELDS = ("crate", "operation", "input_format", "output_format", "path")
# Policy columns that may be left out or empty to match any value.
POLICY_SCOPE_FIELDS = ("input_format", "output_format", "path")

# Feature profile that proves each axis, and the frame size it runs at.
# Rayon only engages once a frame is large enough for the automatic
# scheduler, so its profile runs at 1080p.
PROFILES = {
    "portable-simd": {"features": "simd", "target": None, "size": "320x240"},
    "x86": {"features": "x86", "target": None, "size": "320x240"},
    "neon": {"features": "neon", "target": "aarch64-unknown-linux-musl", "size": "320x240"},
    "rayon": {"features": "rayon", "target": None, "size": "1920x1080"},
}


def axis_selected(axis: str, row: dict[str, str]) -> bool:
    backend = row["selected_backend"]
    if axis == "x86":
        return backend.startswith("x86")
    if axis == "neon":
        return backend == "neon"
    if axis == "portable-simd":
        return backend == "portable-simd"
    if axis == "rayon":
        return row["selected_parallelism"] == "rayon"
    raise ValueError(f"unknown axis {axis}")


def read_policy(path: pathlib.Path) -> list[dict[str, str]]:
    if not path.exists():
        return []
    with path.open(newline="") as handle:
        rows = [row for row in csv.DictReader(handle) if not row["crate"].startswith("#")]
    for row in rows:
        for field in POLICY_SCOPE_FIELDS:
            row[field] = (row.get(field) or "").strip() or "*"
        if row["axis"] not in (*AXES, "*"):
            raise ValueError(f"policy axis {row['axis']!r} is not one of {AXES} or '*'")
        if not row["reason"].strip():
            raise ValueError(f"policy row {row} needs a reason")
    return rows


def policy_reason(policy: list[dict[str, str]], cell: tuple[str, ...], axis: str) -> str | None:
    for row in policy:
        if row["axis"] in (axis, "*") and all(
            fnmatch.fnmatchcase(value, row.get(field) or "*")
            for field, value in zip(CELL_FIELDS, cell)
        ):
            return row["reason"].strip()
    return None


def read_observations(directory: pathlib.Path) -> dict[tuple[str, ...], list[dict[str, str]]]:
    path = directory / "route-observations.csv"
    cells: dict[tuple[str, ...], list[dict[str, str]]] = defaultdict(list)
    with path.open(newline="") as handle:
        for row in csv.DictReader(handle):
            cells[tuple(row[field] for field in CELL_FIELDS)].append(row)
    return cells


def build_ledger(
    observations: dict[str, dict[tuple[str, ...], list[dict[str, str]]]],
    policy: list[dict[str, str]],
) -> list[dict[str, str]]:
    missing_axes = sorted(set(AXES) - set(observations))
    if missing_axes:
        raise ValueError(f"no observations for axes: {', '.join(missing_axes)}")
    cells = sorted(set().union(*(set(by_cell) for by_cell in observations.values())))
    ledger = []
    for cell in cells:
        for axis in AXES:
            reason = policy_reason(policy, cell, axis)
            rows = observations[axis].get(cell, [])
            # Observed coverage always wins: a policy row must never hide an
            # axis that actually ran. Such rows are stale and reported.
            if any(
                row["metrics_status"] == "reported" and axis_selected(axis, row) for row in rows
            ):
                if reason is not None:
                    print(
                        f"warning: stale policy row, {axis} covers {'/'.join(cell)}",
                        file=sys.stderr,
                    )
                status, reason = "covered", None
            elif reason is not None:
                status = "inapplicable"
            elif not rows:
                status, reason = "missing", "cell not run in this profile"
            elif not any(row["metrics_status"] == "reported" for row in rows):
                status = "untelemetered"
            else:
                status = "missing"
            ledger.append(
                dict(zip(CELL_FIELDS, cell)) | {"axis": axis, "status": status, "reason": reason or ""}
            )
    return ledger


def write_ledger(ledger: list[dict[str, str]], path: pathlib.Path) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("w", newline="") as handle:
        writer = csv.DictWriter(
            handle, fieldnames=(*CELL_FIELDS, "axis", "status", "reason"), lineterminator="\n"
        )
        writer.writeheader()
        writer.writerows(ledger)


def summary_markdown(ledger: list[dict[str, str]]) -> str:
    counts: dict[str, Counter[str]] = defaultdict(Counter)
    ops: dict[tuple[str, str, str], Counter[str]] = defaultdict(Counter)
    for row in ledger:
        counts[row["axis"]][row["status"]] += 1
        ops[(row["crate"], row["operation"], row["axis"])][row["status"]] += 1
    statuses = ("covered", "missing", "untelemetered", "inapplicable")
    lines = [
        "# Backend coverage",
        "",
        "Generated by `scripts/backend-coverage.py` from `support_matrix` route observations;",
        "do not edit by hand. Each row of `backend-coverage.csv` is one operation/format/path",
        "cell on one axis.",
        "",
        "| Axis | " + " | ".join(statuses) + " |",
        "| --- | " + " | ".join("---:" for _ in statuses) + " |",
    ]
    for axis in AXES:
        lines.append(f"| {axis} | " + " | ".join(str(counts[axis][s]) for s in statuses) + " |")
    lines += ["", "## Operations not fully covered", ""]
    lines += ["| Crate | Operation | " + " | ".join(AXES) + " |", "| --- | --- | " + " | ".join("---" for _ in AXES) + " |"]
    operations = sorted({(crate, op) for crate, op, _ in ops})
    for crate, op in operations:
        cells = []
        complete = True
        for axis in AXES:
            tally = ops[(crate, op, axis)]
            total = sum(tally.values())
            if tally["inapplicable"] == total:
                cells.append("n/a")
            elif tally["covered"] + tally["inapplicable"] == total:
                cells.append("yes")
            else:
                complete = False
                cells.append(f"{tally['covered']}/{total - tally['inapplicable']}")
        if not complete:
            lines.append(f"| {crate} | {op} | " + " | ".join(cells) + " |")
    return "\n".join(lines) + "\n"


def aarch64_runner(runner: str | None) -> str | None:
    """A runner script path resolved from the repo, or a bare command such as
    `qemu-aarch64-static` found on PATH."""
    if not runner:
        return None
    path = pathlib.Path(runner)
    return str(path.resolve()) if path.exists() else runner


def run_profile(axis: str, out_dir: pathlib.Path, runner: str | None, remote: str | None) -> None:
    profile = PROFILES[axis]
    command = [
        "cargo", "run", "-q", "--release", "-p", "eidos-benches", "--no-default-features",
        "--features", profile["features"], "--bin", "support_matrix",
    ]
    env = dict(os.environ)
    # A remote profile runs on the board in the runner's working directory, so
    # it writes a relative report directory there and this copies it back. A
    # local runner (an emulator such as qemu-aarch64-static, without
    # --aarch64-remote) shares this filesystem and writes the report in place.
    report_dir = str(out_dir)
    if profile["target"]:
        if not runner:
            raise SystemExit(f"axis {axis} needs --aarch64-runner (and --aarch64-remote for a board)")
        target_env = profile["target"].upper().replace("-", "_")
        env.setdefault(f"CARGO_TARGET_{target_env}_LINKER", "rust-lld")
        env[f"CARGO_TARGET_{target_env}_RUNNER"] = runner
        command += ["--target", profile["target"]]
        if remote:
            report_dir = f"coverage-{axis}"
    command += [
        "--", "--metrics-dir", report_dir, "--iterations", "1", "--sizes", profile["size"],
    ]
    print(f"[{axis}] {' '.join(command)}", file=sys.stderr)
    subprocess.run(command, cwd=ROOT, env=env, check=True)
    if profile["target"] and remote:
        host, _, remote_dir = remote.partition(":")
        out_dir.mkdir(parents=True, exist_ok=True)
        fetch = subprocess.Popen(
            ["ssh", "-o", "BatchMode=yes", host, f"tar -C {remote_dir}/{report_dir} -cf - . && rm -rf {remote_dir}/{report_dir}"],
            stdout=subprocess.PIPE, stdin=subprocess.DEVNULL,
        )
        subprocess.run(["tar", "-C", str(out_dir), "-xf", "-"], stdin=fetch.stdout, check=True)
        if fetch.wait() != 0:
            raise SystemExit(f"could not fetch the {axis} report from {remote}")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = parser.add_subparsers(dest="command", required=True)
    ledger_cmd = sub.add_parser("ledger", help="merge observation directories into the ledger")
    ledger_cmd.add_argument(
        "--obs", action="append", required=True, metavar="AXIS=DIR",
        help="support_matrix --metrics-dir output proving AXIS (repeat for every axis)",
    )
    run_cmd = sub.add_parser("run", help="run every profile, then write the ledger")
    run_cmd.add_argument("--work-dir", type=pathlib.Path, required=True)
    run_cmd.add_argument("--aarch64-runner", help="cargo runner that executes aarch64 binaries on a board")
    run_cmd.add_argument(
        "--aarch64-remote", metavar="HOST:DIR",
        help="ssh host and the directory the runner executes in, to fetch the report from",
    )
    for cmd in (ledger_cmd, run_cmd):
        cmd.add_argument("--policy", type=pathlib.Path, default=DEFAULT_POLICY)
        cmd.add_argument("--ledger", type=pathlib.Path, default=DEFAULT_LEDGER)
        cmd.add_argument("--summary", type=pathlib.Path, default=DEFAULT_SUMMARY)
    args = parser.parse_args()

    if args.command == "run":
        obs_dirs = {}
        for axis in AXES:
            out_dir = args.work_dir.resolve() / axis
            run_profile(axis, out_dir, aarch64_runner(args.aarch64_runner), args.aarch64_remote)
            obs_dirs[axis] = out_dir
    else:
        obs_dirs = {}
        for item in args.obs:
            axis, _, directory = item.partition("=")
            if axis not in AXES:
                parser.error(f"--obs axis {axis!r} is not one of {AXES}")
            obs_dirs[axis] = pathlib.Path(directory)

    observations = {axis: read_observations(directory) for axis, directory in obs_dirs.items()}
    ledger = build_ledger(observations, read_policy(args.policy))
    write_ledger(ledger, args.ledger)
    args.summary.write_text(summary_markdown(ledger))
    totals = Counter(row["status"] for row in ledger)
    print(", ".join(f"{status}={count}" for status, count in sorted(totals.items())))
    return 0


if __name__ == "__main__":
    sys.exit(main())
