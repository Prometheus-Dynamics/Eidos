#!/usr/bin/env bash
# Fails if a committed Cargo.lock holds one of the org's git crates (Daedalus,
# Styx, Lemnos) at two revisions. A dependency that pins its own revision of
# Daedalus puts a second Daedalus in the graph: its frame and value types are
# then another Daedalus's, and the plugin ABI splits. Move the dependency's pin
# first, then Eidos's (DAEDALUS-PIN-308BC541).
set -euo pipefail

root_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root_dir"

mapfile -t locks < <(git ls-files '*Cargo.lock')
python3 -I - "${locks[@]}" <<'PY'
import re
import sys
import tomllib

ORG = re.compile(r"^git\+https://github\.com/Prometheus-Dynamics/([^.?#/]+)(?:\.git)?\?")
bad = []
for lock in sys.argv[1:]:
    with open(lock, "rb") as f:
        packages = tomllib.load(f).get("package", [])
    revisions = {}
    for package in packages:
        source = package.get("source", "")
        m = ORG.match(source)
        if not m:
            continue
        revisions.setdefault(package["name"], set()).add(source.rsplit("#", 1)[-1])
    for name, revs in sorted(revisions.items()):
        if len(revs) > 1:
            bad.append(f"{lock}: {name} at {len(revs)} revisions: {', '.join(sorted(revs))}")
for line in bad:
    print(line)
if bad:
    print("error: one revision per org git crate; move the dependency that pins the other first", file=sys.stderr)
    sys.exit(1)
print("One revision of each org git crate.")
PY
