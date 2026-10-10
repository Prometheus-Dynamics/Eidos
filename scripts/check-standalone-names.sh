#!/usr/bin/env bash
# Fails if a tracked file names a downstream app, board or product. Eidos is a
# standalone library: say "the dev board", "the recorded test video", "rig" or
# "reference frame" instead. Binary fixtures under testing/ are image bytes and
# are skipped; this script is excluded because it spells the names out.
set -euo pipefail

root_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root_dir"

pattern='helios|photonvision|\brobot\b|\bfrc\b|wpilib|alliance|\bfmap\b'
if git grep -IniE "$pattern" -- . ':!testing/' ':!scripts/check-standalone-names.sh'; then
    echo "error: downstream names found above; use generic terms instead" >&2
    exit 1
fi
echo "No downstream names found."
