#!/usr/bin/env bash
# Deterministic instruction-count regression check of the ops a change can
# reach (docs/op-metrics.md#regression-check). No wall time: qemu counts the
# aarch64 NEON build's guest instructions of one steady-state call per op at
# 1280x800, as the Cortex-A76 runs it, against docs/op-icount-baseline.csv.
#
#   scripts/op-icount-check.sh CRATE...          # ops of these crates and their dependents
#   OPS=crate.op,... scripts/op-icount-check.sh  # these ops
#   UPDATE=1 scripts/op-icount-check.sh CRATE... # rewrite their baseline rows
#
# Exit 3: none of the crates (or their dependents) has an op in the baseline,
# so there is nothing to count (scripts/gate.sh records the step as not run).
# A selection that reaches the counter but matches no case fails (exit 1).
#
# A case more than TOL (default 0.02, 2%) above its baseline fails; one
# below it passes and says BETTER (refresh the baseline with UPDATE=1 when
# that is the intended change). Cases missing from the baseline print NEW.
# Builds `op_metrics` (aarch64-unknown-linux-musl, neon,simd, release with
# symbols) and the host `qemu_icount` into CARGO_TARGET_DIR. Needs
# qemu-aarch64-static. JOBS cases run at once (default 4); OPM_TMP holds the
# trace FIFOs (default: the target dir).
set -euo pipefail
ROOT=$(cd "$(dirname "$0")/.." && pwd)
cd "$ROOT"
T=${CARGO_TARGET_DIR:-$ROOT/target}
TOL=${TOL:-0.02}
JOBS=${JOBS:-4}
args=()
if [ -n "${OPS:-}" ]; then
    args+=(--ops "$OPS")
elif [ $# -gt 0 ]; then
    crates=$(IFS=,; echo "$*")
    args+=(--crates "$crates")
else
    echo "usage: op-icount-check.sh CRATE... (or OPS=crate.op,...)" >&2
    exit 2
fi
[ -n "${UPDATE:-}" ] && args+=(--update)
# Nothing to count when no baseline op lives in a crate the change reaches
# (bench-only or tooling crates): skip the aarch64 build.
if [ -z "${OPS:-}" ] && [ -z "${UPDATE:-}" ] && [ -f docs/op-icount-baseline.csv ]; then
    reach=$(python3 -I scripts/op-metrics.py crates "$@")
    have=$(cut -d, -f2 docs/op-icount-baseline.csv | cut -d. -f1 | sort -u)
    if [ -z "$(comm -12 <(printf '%s\n' $reach | sort -u) <(printf '%s\n' "$have"))" ]; then
        # Nothing to count here: exit 3, which scripts/gate.sh records as not run (never passed).
        echo "OP_ICOUNT_NOTHING cases=0 (no baseline op in: $*)"
        exit 3
    fi
fi
export CARGO_PROFILE_RELEASE_STRIP=none
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=${CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER:-rust-lld}
cargo build -q --release --target aarch64-unknown-linux-musl -p eidos-benches \
    --bin op_metrics --features op-metrics,neon,simd
cargo build -q --release -p eidos-benches --bin qemu_icount --features op-metrics
export OPM_TMP=${OPM_TMP:-$T}
python3 -I scripts/op-metrics.py check --backend aarch64 --cpu cortex-a76 \
    --bin "$T/aarch64-unknown-linux-musl/release/op_metrics" \
    --icount "$T/release/qemu_icount" \
    --baseline docs/op-icount-baseline.csv --tol "$TOL" -j "$JOBS" "${args[@]}"
