#!/usr/bin/env python3
"""Compare visual sanity output checksums between scalar and x86 builds."""

from __future__ import annotations

import argparse
import re
import subprocess
import sys
from pathlib import Path


CHECKSUM_RE = re.compile(r"^(?P<label>[a-z0-9_]+)=.+ checksum=0x(?P<checksum>[0-9a-fA-F]+)$")


def repo_root() -> Path:
    return Path(__file__).resolve().parents[1]


def run_visual_sanity(features: str | None) -> dict[str, str]:
    command = [
        "cargo",
        "run",
        "-p",
        "eidos-examples",
        "--bin",
        "eidos_visual_sanity",
        "--no-default-features",
    ]
    if features:
        command.extend(["--features", features])
    command.append("--quiet")
    completed = subprocess.run(
        command,
        cwd=repo_root(),
        check=True,
        text=True,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
    )
    checksums: dict[str, str] = {}
    for line in completed.stdout.splitlines():
        match = CHECKSUM_RE.match(line.strip())
        if match:
            checksums[match.group("label")] = match.group("checksum").lower()
    if not checksums:
        raise RuntimeError(
            "visual sanity command did not print checksums\n"
            f"stdout:\n{completed.stdout}\n"
            f"stderr:\n{completed.stderr}"
        )
    return checksums


def markdown_table(scalar: dict[str, str], x86: dict[str, str]) -> str:
    labels = sorted(set(scalar) | set(x86))
    lines = [
        "| Output | Scalar Checksum | x86 Checksum | Match |",
        "| --- | --- | --- | --- |",
    ]
    for label in labels:
        scalar_checksum = scalar.get(label, "-")
        x86_checksum = x86.get(label, "-")
        match = "yes" if scalar_checksum == x86_checksum else "no"
        lines.append(f"| {label} | `{scalar_checksum}` | `{x86_checksum}` | {match} |")
    return "\n".join(lines)


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Run visual sanity scalar and x86 builds and compare output checksums."
    )
    parser.add_argument(
        "--out",
        type=Path,
        help="optional markdown report path",
    )
    args = parser.parse_args()

    scalar = run_visual_sanity(None)
    x86 = run_visual_sanity("x86")
    report = markdown_table(scalar, x86)
    if args.out:
        args.out.parent.mkdir(parents=True, exist_ok=True)
        args.out.write_text(report + "\n", encoding="utf-8")
    print(report)

    if scalar != x86:
        print("visual sanity scalar/x86 checksums differ", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
