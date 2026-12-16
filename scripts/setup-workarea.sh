#!/usr/bin/env bash
# Builds the Eidos working area from nothing, and checks the tools the gate
# and its lanes need. Everything else the work relies on lives in this repo.
#
#   scripts/setup-workarea.sh                 # dirs, tool check, env file
#   source "$EIDOS_AREA/env.sh"               # then: CARGO_TARGET_DIR and the gate's dirs
#
# Layout (EIDOS_AREA, default /mnt/nvme-wd/agy/target/eidos). The area is the
# one warm build output itself, a btrfs subvolume of its own, with the gate's
# directories beside cargo's:
#   (the area)  build output of the host steps, op-icount and the emulated lanes
#               (CARGO_TARGET_DIR, EIDOS_LANES_TARGET_DIR); inlined-intrinsics/
#               is a subvolume of its own
#   wt/gate   the gate's one checkout (EIDOS_GATE_CHECKOUT; the gate makes it)
#   cache/    disposable caches (safe to delete; rebuilt on demand)
#   cache/cargo-home  the gate's own CARGO_HOME (EIDOS_CARGO_HOME; scripts/cargo-home.sh):
#                     offline, no automatic cleaning; the gate fills it before it starts
#   logs/     gate and lane logs (EIDOS_GATE_LOGS)
# A whole `cargo clean` removes the area with the build output: clean with -p.
# The gate's green-run records stay in ~/.local/state/eidos-gate
# (EIDOS_GATE_RECORDS): commits carry their trailers, the records back them.
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/.." && pwd)
AREA=${EIDOS_AREA:-/mnt/nvme-wd/agy/target/eidos}

# Build output in btrfs subvolumes of its own: compilers writing into the
# shared tree queue on its b-tree lock (btrfs_tree_read_lock), which io
# pressure does not show. Styx measured a one-line core edit's rebuild at
# 62.7 s in the shared tree and 18.9 s in a subvolume (median of 6, load
# 90-137). No sudo and no mount change: `btrfs subvolume create` needs
# only write access, and `rm -rf` removes one. Elsewhere, plain dirs.
# They start empty: never seed them from an old target. rustc lists deps/ on
# every invocation, and an old target's deps/ (tens of thousands of stale
# entries) costs more than the subvolume saves (Orion: a reflink-seeded
# subvolume 66 s, a fresh one 46 s, the shared tree 178 s; load 91-192).
subvol() {
    [ -e "$1" ] && return 0
    if [ "$(stat -f -c %T "$(dirname "$1")")" = btrfs ] && command -v btrfs >/dev/null 2>&1; then
        btrfs subvolume create "$1" >/dev/null
    else
        mkdir -p "$1"
    fi
}
mkdir -p "$(dirname "$AREA")"
subvol "$AREA"
subvol "$AREA/inlined-intrinsics"
mkdir -p "$AREA"/{wt,cache,logs}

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
# Defaults only: a caller's own setting wins (an experiment's own target dir).
export EIDOS_AREA="\${EIDOS_AREA:-$AREA}"
export CARGO_TARGET_DIR="\${CARGO_TARGET_DIR:-$AREA}"
export EIDOS_LANES_TARGET_DIR="\${EIDOS_LANES_TARGET_DIR:-$AREA}"
export EIDOS_GATE_LOGS="\${EIDOS_GATE_LOGS:-$AREA/logs/gate}"
export OPM_TMP="\${OPM_TMP:-$AREA/cache/opm}"
export EIDOS_CARGO_HOME="\${EIDOS_CARGO_HOME:-$AREA/cache/cargo-home}"
EOF
mkdir -p "$AREA/logs/gate" "$AREA/cache/opm" "$AREA/cache/cargo-home"
printf '%s\n' "# Written by scripts/setup-workarea.sh: the gate's own CARGO_HOME (scripts/cargo-home.sh)." \
    "[net]" "offline = true" "[cache]" 'auto-clean-frequency = "never"' >"$AREA/cache/cargo-home/config.toml"

if [ ${#missing[@]} -gt 0 ]; then
    printf 'missing: %s\n' "${missing[@]}" >&2
    exit 1
fi
# Every push to dev or main goes through the landing gate's check
# (scripts/hooks/pre-push runs `scripts/gate.py verify-push`). The path is
# relative, so each worktree runs its own copy of the hook and the gate.
git -C "$ROOT" config core.hooksPath scripts/hooks

echo "working area ready: $AREA (source $AREA/env.sh)"
