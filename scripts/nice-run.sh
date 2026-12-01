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
#
# The scope is named eidos-<job>-<pid>.scope: eidos-gate-<pid> when the command
# runs scripts/gate.sh (anywhere in its arguments, e.g. under /usr/bin/time),
# else the first word's basename (eidos-cargo-<pid>). Other machine watches
# tell Eidos work by that eidos- cgroup component.
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/.." && pwd)
AREA=${EIDOS_AREA:-/mnt/nvme-wd/eidos}
[ -f "$AREA/env.sh" ] || "$ROOT/scripts/setup-workarea.sh" >/dev/null
# shellcheck disable=SC1091
. "$AREA/env.sh"
job=$(basename -- "${1:-job}")
for arg in "$@"; do
    [ "$(basename -- "$arg")" = gate.sh ] && job=gate && break
done
job=$(printf '%s' "$job" | tr -c 'A-Za-z0-9_-' '_')
exec systemd-run --user --scope -q --unit "eidos-$job-$$" -p CPUWeight=100 -p "MemoryMax=${NICE_RUN_MEM:-8G}" -p MemorySwapMax=0 \
    taskset -c "${NICE_RUN_CPUS:-6-31}" nice -n "${NICE_RUN_NICE:-10}" \
    env CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-13}" "$@"
