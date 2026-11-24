#!/usr/bin/env bash
# Runs a heavy command the way this shared machine needs: in its own user
# scope at CPU weight 100 with nice 10 inside it (the one weight and level
# every dep's heavy work runs at: between scopes the weight decides the share,
# inside one the nice level), with a memory cap and no swap, on cores 6-31,
# with the working area's env.
#
#   scripts/nice-run.sh cargo test -p eidos-mask
#   NICE_RUN_MEM=16G scripts/nice-run.sh scripts/gate.sh
#   CARGO_TARGET_DIR=/elsewhere scripts/nice-run.sh cargo build   # the caller's own dir wins
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/.." && pwd)
AREA=${EIDOS_AREA:-/mnt/nvme-wd/eidos}
[ -f "$AREA/env.sh" ] || "$ROOT/scripts/setup-workarea.sh" >/dev/null
# shellcheck disable=SC1091
. "$AREA/env.sh"
exec systemd-run --user --scope -q -p CPUWeight=100 -p "MemoryMax=${NICE_RUN_MEM:-8G}" -p MemorySwapMax=0 \
    taskset -c "${NICE_RUN_CPUS:-6-31}" nice -n "${NICE_RUN_NICE:-10}" \
    env CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-13}" "$@"
