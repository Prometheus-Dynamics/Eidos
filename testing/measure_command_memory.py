#!/usr/bin/env python3
"""Run a command and report wall time plus child max RSS.

Use this around long focused support-matrix runs or future chain benchmarks to
capture process-level memory pressure that per-operation scratch counters cannot
see. On Linux, max RSS is reported from wait4 resource usage in KiB.
"""

from __future__ import annotations

import argparse
from dataclasses import dataclass
from pathlib import Path
import os
import subprocess
import time


@dataclass(frozen=True)
class RunResult:
    index: int
    status: int
    wall_seconds: float
    max_rss_kib: int


def run_command(command: list[str], index: int) -> RunResult:
    start = time.perf_counter()
    process = subprocess.Popen(command)
    _, status, usage = os.wait4(process.pid, 0)
    wall_seconds = time.perf_counter() - start
    if os.WIFEXITED(status):
        code = os.WEXITSTATUS(status)
    elif os.WIFSIGNALED(status):
        code = 128 + os.WTERMSIG(status)
    else:
        code = status
    return RunResult(
        index=index,
        status=code,
        wall_seconds=wall_seconds,
        max_rss_kib=usage.ru_maxrss,
    )


def markdown(command: list[str], results: list[RunResult]) -> str:
    rows = "\n".join(
        "| {} | {} | {:.3f} s | {:.2f} MiB |".format(
            result.index,
            result.status,
            result.wall_seconds,
            result.max_rss_kib / 1024.0,
        )
        for result in results
    )
    worst = max(results, key=lambda result: result.max_rss_kib)
    slowest = max(results, key=lambda result: result.wall_seconds)
    return "\n".join(
        [
            "# Command Memory Measurement",
            "",
            f"- Command: `{' '.join(command)}`",
            f"- Runs: `{len(results)}`",
            f"- Peak max RSS: `{worst.max_rss_kib / 1024.0:.2f} MiB` on run `{worst.index}`",
            f"- Slowest wall time: `{slowest.wall_seconds:.3f} s` on run `{slowest.index}`",
            "",
            "| Run | Status | Wall Time | Max RSS |",
            "| --- | ---: | ---: | ---: |",
            rows,
            "",
        ]
    )


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repeat", type=int, default=1)
    parser.add_argument("--out", type=Path)
    parser.add_argument("command", nargs=argparse.REMAINDER)
    args = parser.parse_args()
    command = args.command
    if command and command[0] == "--":
        command = command[1:]
    if not command:
        parser.error("a command is required after --")
    if args.repeat < 1:
        parser.error("--repeat must be at least 1")

    results = [run_command(command, index + 1) for index in range(args.repeat)]
    text = markdown(command, results)
    if args.out:
        args.out.write_text(text)
    else:
        print(text, end="")
    failed = next((result.status for result in results if result.status != 0), 0)
    raise SystemExit(failed)


if __name__ == "__main__":
    main()
