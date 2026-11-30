#!/usr/bin/env bash
# The mapper gate's null builds (benches/mapper-gate/nulls) and positive controls
# (benches/mapper-gate/controls) must still apply to this tree, and match their MANIFEST
# sums. A mapper edit that moves a patch's context fails here, in the gate's host lane,
# instead of only when someone runs the mapper gate. On a failure: rebase the patch onto
# the tree (hunks moved only, same perturbation), update its MANIFEST and note it in
# benches/mapper-gate/GATE-CHANGES.md.
set -euo pipefail

root_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root_dir"
fail=0
count=0
for dir in benches/mapper-gate/nulls benches/mapper-gate/controls; do
    n=0
    for patch in "$dir"/[NC]*.patch; do
        [ -e "$patch" ] || continue
        n=$((n + 1))
        if ! git apply --check "$patch"; then
            echo "error: $patch no longer applies to this tree" >&2
            fail=1
        fi
    done
    if [ "$n" = 0 ]; then
        echo "error: no patches under $dir" >&2
        exit 1
    fi
    if ! (cd "$dir" && grep -E '^[0-9a-f]{64}  ' MANIFEST | sha256sum --check --quiet --strict); then
        echo "error: $dir/MANIFEST sums do not match the patches" >&2
        fail=1
    fi
    count=$((count + n))
done
[ "$fail" = 0 ] || exit 1
echo "Mapper gate nulls and controls apply ($count)."
