#!/usr/bin/env bash
# Builds the Eidos working area from nothing, and checks the tools the gate
# and its lanes need. Everything else the work relies on lives in this repo.
#
#   scripts/setup-workarea.sh                 # dirs, tool check, env file
#   scripts/setup-workarea.sh worktree NAME [REV]   # also wt/NAME at REV (default HEAD), on branch NAME
#   source "$EIDOS_AREA/env.sh"               # then: CARGO_TARGET_DIR and the gate's dirs
#
# Layout (EIDOS_AREA, default /mnt/nvme-wd/eidos):
#   wt/       worktrees (one stable path per line of work: cargo keys builds by path)
#   target/   build output (CARGO_TARGET_DIR)
#   cache/    disposable caches (safe to delete; rebuilt on demand)
#   logs/     gate and lane logs (EIDOS_GATE_LOGS)
# The gate's green-run records stay in ~/.local/state/eidos-gate
# (EIDOS_GATE_RECORDS): commits carry their trailers, the records back them.
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/.." && pwd)
AREA=${EIDOS_AREA:-/mnt/nvme-wd/eidos}

mkdir -p "$AREA"/{wt,target,cache,logs}

missing=()
need() { command -v "$1" >/dev/null 2>&1 || missing+=("$1 ($2)"); }
need cargo "rustup"
need cargo-nextest "cargo install cargo-nextest --locked"
need qemu-aarch64-static "the distro's qemu-user-static"
need qemu-arm-static "the distro's qemu-user-static"
need qemu-riscv64-static "the distro's qemu-user-static"
need python3 "the distro"
need systemd-run "systemd (scripts/nice-run.sh)"

targets=(aarch64-unknown-linux-musl armv7-unknown-linux-musleabihf riscv64gc-unknown-linux-musl
         thumbv7em-none-eabihf aarch64-unknown-none riscv32imc-unknown-none-elf)
if command -v rustup >/dev/null 2>&1; then
    have=$(cd "$ROOT" && rustup target list --installed)
    for t in "${targets[@]}"; do
        grep -qx "$t" <<<"$have" || (cd "$ROOT" && rustup target add "$t")
    done
fi

cat >"$AREA/env.sh" <<EOF
# Written by scripts/setup-workarea.sh; source it.
export EIDOS_AREA="$AREA"
export CARGO_TARGET_DIR="$AREA/target"
export EIDOS_GATE_LOGS="$AREA/logs/gate"
export OPM_TMP="$AREA/cache/opm"
EOF
mkdir -p "$AREA/logs/gate" "$AREA/cache/opm"

if [ "${1:-}" = worktree ]; then
    name=${2:?worktree NAME [REV]}
    rev=${3:-HEAD}
    if [ ! -d "$AREA/wt/$name" ]; then
        git -C "$ROOT" worktree add -b "$name" "$AREA/wt/$name" "$rev"
    fi
    echo "worktree: $AREA/wt/$name"
fi

if [ ${#missing[@]} -gt 0 ]; then
    printf 'missing: %s\n' "${missing[@]}" >&2
    exit 1
fi
echo "working area ready: $AREA (source $AREA/env.sh)"
