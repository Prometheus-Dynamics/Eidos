#!/usr/bin/env bash
# Fails if an eidos-daedalus test binary counts allocations without every one
# of its tests holding common::alloc::exclusive() (FRAME-REF-ALLOC-FLAKE).
# A binary that installs a #[global_allocator] must install the shared
# common::alloc::CountingAllocator (no private allocator), and the first
# statement of each of its #[test] functions must be
# `let _exclusive = exclusive();`: a test running beside a counted one can
# drain a process-wide pool (Styx's frame owners, the level cache) and put
# the refill on the counted thread.
set -euo pipefail

root_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root_dir"

python3 -I - crates/daedalus/tests/*.rs <<'PY'
import re
import sys

bad = []
for path in sys.argv[1:]:
    text = open(path, encoding="utf-8").read()
    if "#[global_allocator]" not in text:
        continue
    if "impl GlobalAlloc for" in text:
        bad.append(f"{path}: a private allocator; install common::alloc::CountingAllocator")
    if not re.search(r"use common::alloc::\{[^}]*\bCountingAllocator\b", text):
        bad.append(f"{path}: the global allocator is not common::alloc::CountingAllocator")
    lines = text.split("\n")
    for i, line in enumerate(lines):
        if line.strip() != "#[test]":
            continue
        j = i + 1
        while j < len(lines) and not lines[j].rstrip().endswith("{"):
            j += 1
        name = re.search(r"fn\s+(\w+)", " ".join(lines[i:j + 1]))
        first = lines[j + 1].strip() if j + 1 < len(lines) else ""
        if first != "let _exclusive = exclusive();":
            bad.append(f"{path}:{j + 2}: {name.group(1) if name else '?'} does not start with `let _exclusive = exclusive();`")
for line in bad:
    print(line)
if bad:
    print("error: allocation-counting test binaries must hold common::alloc::exclusive() in every test", file=sys.stderr)
    sys.exit(1)
print("Every allocation-counting test holds exclusive().")
PY
