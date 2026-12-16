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
# symbols) and the host `qemu_icount` into CARGO_TARGET_DIR (and, for the
# case-isolation probe, a second op_metrics without the frame rows, and one
# with the Daedalus graph linked for the `daedalus.*` rows). Needs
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
BIN="$T/aarch64-unknown-linux-musl/release/op_metrics"
# build_op_metrics [FEATURES]: the plain build, or one with the features added.
build_op_metrics() {
    cargo build -q --release --target aarch64-unknown-linux-musl -p eidos-benches \
        --bin op_metrics --features "op-metrics,neon,simd${1:+,$1}"
}
cargo build -q --release -p eidos-benches --bin qemu_icount --features op-metrics
export OPM_TMP=${OPM_TMP:-$T}
# The `daedalus.*` rows need the Daedalus graph linked in, and linking it moves
# library ops' counts (LTO inlines the same op differently), so they come from a
# binary of their own (docs/op-metrics.md#case-isolation).
graph=()
case ",${OPS:-daedalus.}" in
*,daedalus.*)
    build_op_metrics graph
    # A run killed after this move leaves `$BIN.graph` as a hard link of
    # `$BIN` (the build links in place), and mv then refuses the same file.
    rm -f "$BIN.graph"
    mv "$BIN" "$BIN.graph"
    graph=(--graph-bin "$BIN.graph")
    ;;
esac
# Case isolation (docs/op-metrics.md#case-isolation): a build that drops the
# frame rows from the dispatcher (EIDOS_ISOLATION_PROBE) must count these
# cases exactly as the full build does. A count that moves when an unrelated
# row goes away measures LTO placement, not the op. Exact equality, no TOL.
# These ops come from six runners and none of them is one of the noisy six.
# ISOLATION=0 skips the probe; UPDATE runs skip it too.
ISOLATION_OPS="temporal.smooth_detections aruco.decode_quad aruco.sample_bit_grid sampling.extract_patch motion.sparse_lucas_kanade motion.dense_block_matching draw.draw_component_labels color.bayer_to_luma"
if [ -z "${UPDATE:-}" ] && [ "${ISOLATION:-1}" != 0 ]; then
    EIDOS_ISOLATION_PROBE=1 build_op_metrics
    rm -f "$BIN.probe"
    mv "$BIN" "$BIN.probe"
    build_op_metrics
    iso_fail=0
    for op in $ISOLATION_OPS; do
        count() {
            "$T/release/qemu_icount" --isa aarch64 -- qemu-aarch64-static -cpu cortex-a76 \
                "$1" marked --op "$op" --size 1280x800 | sed -n 's/^QIC diff insns=\([0-9-]*\) .*/\1/p'
        }
        full=$(count "$BIN")
        probe=$(count "$BIN.probe")
        if [ -n "$full" ] && [ "$full" = "$probe" ]; then
            echo "ISOLATED $op $full"
        else
            echo "NOT-ISOLATED $op full=${full:-error} without-frame-rows=${probe:-error}"
            iso_fail=1
        fi
    done
    rm -f "$BIN.probe"
    if [ "$iso_fail" != 0 ]; then
        echo "OP_ICOUNT_ISOLATION failed: a case's count depends on the frame rows" >&2
        exit 1
    fi
else
    build_op_metrics
fi
python3 -I scripts/op-metrics.py check --backend aarch64 --cpu cortex-a76 \
    --bin "$BIN" "${graph[@]}" \
    --icount "$T/release/qemu_icount" \
    --baseline docs/op-icount-baseline.csv --tol "$TOL" -j "$JOBS" "${args[@]}"
