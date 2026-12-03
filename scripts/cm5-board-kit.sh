#!/usr/bin/env bash
# Reproducible CM5 (Cortex-A76, aarch64-unknown-linux-musl) board measurement
# kit (D9). Builds static single-core benches, pins to one A76 core under the
# `performance` governor, runs the mapper/dense/whole-graph/PMU suites, prints
# AVG/P50/P90/P99/MAX summaries, and restores the board governor and `/tmp`.
#
# Usage:
#   scripts/cm5-board-kit.sh build              # cross-compile benches + pincpu
#   scripts/cm5-board-kit.sh summary DIR        # parse fetched CSV/JSON outputs
#   BOARD_CMD="ssh root@<ip>" CLIP=/path/frames.raw CALIB_REPLAY=c1.json \
#     CALIB_GRAPH=c2.json scripts/cm5-board-kit.sh run [OUT_DIR]
#
# Environment knobs:
#   CARGO_WRAPPER  optional wrapper (e.g. "/path/to/run.sh eidos")
#   CPU_CORE       A76 core to pin (default: 3)
#   PAUSE_SERVICES optional space-separated systemd units to pause during quiet runs
#   BOARD_TMP      board scratch directory (default: /tmp/eidos-cm5-kit)
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TARGET="aarch64-unknown-linux-musl"
CPU_CORE="${CPU_CORE:-3}"
BOARD_TMP="${BOARD_TMP:-/tmp/eidos-cm5-kit}"
STAGE_DIR="${STAGE_DIR:-$ROOT_DIR/target/cm5-kit}"

run_cargo() {
    if [[ -n "${CARGO_WRAPPER:-}" ]]; then
        # shellcheck disable=SC2086
        $CARGO_WRAPPER cargo "$@"
    else
        cargo "$@"
    fi
}

build_kit() {
    mkdir -p "$STAGE_DIR"
    export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER="${CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER:-rust-lld}"
    echo "[cm5-kit] building aarch64-unknown-linux-musl release benches..."
    run_cargo build --release --target "$TARGET" -p eidos-benches \
        --features neon,simd,graph,eidos-mapping/stage-trace \
        --bin live_map_replay --bin dense_map_replay \
        --bin whole_graph_bench --bin op_metrics

    local target_dir="${CARGO_TARGET_DIR:-$ROOT_DIR/target}/$TARGET/release"
    for bin in live_map_replay dense_map_replay whole_graph_bench op_metrics; do
        cp "$target_dir/$bin" "$STAGE_DIR/$bin"
    done

    # Minimal static sched_setaffinity wrapper for rootfs images without taskset.
    cat >"$STAGE_DIR/pincpu.c" <<'EOF'
#define _GNU_SOURCE
#include <sched.h>
#include <stdio.h>
#include <stdlib.h>
#include <unistd.h>
int main(int argc, char **argv) {
    if (argc < 3) {
        fprintf(stderr, "usage: pincpu CPU CMD [ARGS...]\n");
        return 2;
    }
    int cpu = atoi(argv[1]);
    cpu_set_t set;
    CPU_ZERO(&set);
    CPU_SET(cpu, &set);
    if (sched_setaffinity(0, sizeof(set), &set) != 0) {
        perror("sched_setaffinity");
        return 1;
    }
    execvp(argv[2], argv + 2);
    perror("execvp");
    return 127;
}
EOF
    if command -v zig >/dev/null 2>&1; then
        zig cc -target aarch64-linux-musl -O2 -static -o "$STAGE_DIR/pincpu" "$STAGE_DIR/pincpu.c"
    elif command -v aarch64-linux-musl-gcc >/dev/null 2>&1; then
        aarch64-linux-musl-gcc -O2 -static -o "$STAGE_DIR/pincpu" "$STAGE_DIR/pincpu.c"
    else
        echo "[cm5-kit] warning: neither zig nor aarch64-linux-musl-gcc found; skipping pincpu" >&2
    fi
    ls -lh "$STAGE_DIR"
}

summarize_dir() {
    local dir="$1"
    python3 - "$dir" <<'PY'
import csv, json, math, os, re, sys

out_dir = sys.argv[1]

def stats(vals):
    if not vals:
        return None
    s = sorted(vals)
    n = len(s)
    pct = lambda p: s[min(n - 1, max(0, int(math.ceil(p * n)) - 1))]
    return dict(n=n, avg=sum(s) / n, p50=pct(0.50), p90=pct(0.90), p99=pct(0.99), max=s[-1])

def load_json(path):
    raw = re.sub(r"\s*\[exit \d+\]\s*$", "", open(path).read())
    return json.loads(raw)

def clean_csv_rows(path):
    lines = [ln for ln in open(path) if not re.match(r"^\[exit \d+\]\s*$", ln)]
    return list(csv.DictReader(lines))

stages_csv = os.path.join(out_dir, "stages.csv")
if os.path.exists(stages_csv):
    by_stage = {}
    for row in clean_csv_rows(stages_csv):
        by_stage.setdefault(row["stage"], []).append(float(row["ms"]))
    print("=== live_map_replay stages (ms) ===")
    for st, vals in sorted(by_stage.items(), key=lambda kv: -sorted(kv[1])[len(kv[1]) // 2]):
        s = stats(vals)
        print(f"  {st:20s} n={s['n']:4d}  avg={s['avg']:7.3f}  p50={s['p50']:7.3f}  p90={s['p90']:7.3f}  p99={s['p99']:7.3f}  max={s['max']:7.3f}")

dense_json = os.path.join(out_dir, "dense.json")
if os.path.exists(dense_json):
    dj = load_json(dense_json)
    kfs = dj["keyframes"]
    print(f"\n=== dense_map_replay ({len(kfs)} keyframes, mesh={dj['timing_ms']['mesh']:.2f} ms) ===")
    for name, fn in [
        ("sweep_ms", lambda k: k["sweep_ms"]),
        ("integrate_ms", lambda k: k["integrate_ms"]),
    ] + [(f"stage:{k}", lambda kf, k=k: kf["cpu_stages_ms"][k]) for k in sorted(kfs[0]["cpu_stages_ms"])]:
        s = stats([fn(kf) for kf in kfs])
        print(f"  {name:18s} avg={s['avg']:7.2f}  p50={s['p50']:7.2f}  p90={s['p90']:7.2f}  p99={s['p99']:7.2f}  max={s['max']:7.2f}")

whole_csv = os.path.join(out_dir, "whole_ticks.csv")
if os.path.exists(whole_csv):
    rows = clean_csv_rows(whole_csv)
    ticks = [float(r["tick_ms"]) for r in rows]
    over = sum(1 for t in ticks if t > 8.33)
    kfs = sum(int(r["dense_processed"]) for r in rows)
    s = stats(ticks)
    print(f"\n=== whole_graph_bench ({len(ticks)} frames, over 8.33ms: {over}, dense keyframes: {kfs}) ===")
    print(f"  tick_ms  avg={s['avg']:.3f}  p50={s['p50']:.3f}  p90={s['p90']:.3f}  p99={s['p99']:.3f}  max={s['max']:.3f}")
PY
}

run_board() {
    local out_dir="${1:-$STAGE_DIR/results}"
    mkdir -p "$out_dir"
    : "${BOARD_CMD:?set BOARD_CMD (e.g. 'ssh root@<ip>' or 'orion-run orion+tcp://<ip>:9200 root')}"
    : "${CLIP:?set CLIP to a raw 1280x800 GREY clip}"
    : "${CALIB_REPLAY:?set CALIB_REPLAY to live_map_replay intrinsics JSON}"
    : "${CALIB_GRAPH:?set CALIB_GRAPH to whole_graph_bench CameraCalibration JSON}"

    echo "[cm5-kit] running on board ($BOARD_CMD), core=$CPU_CORE, scratch=$BOARD_TMP"
    local pause_cmd=""
    local resume_cmd=""
    if [[ -n "${PAUSE_SERVICES:-}" ]]; then
        pause_cmd="systemctl stop $PAUSE_SERVICES || true"
        resume_cmd="systemctl start $PAUSE_SERVICES || true"
    fi

    local remote_script="
set -euo pipefail
cleanup() {
    for c in /sys/devices/system/cpu/cpu*/cpufreq/scaling_governor; do echo ondemand > \"\$c\" || true; done
    $resume_cmd
}
trap cleanup EXIT
$pause_cmd
for c in /sys/devices/system/cpu/cpu*/cpufreq/scaling_governor; do echo performance > \"\$c\"; done
$BOARD_TMP/pincpu $CPU_CORE $BOARD_TMP/live_map_replay $BOARD_TMP/frames.raw 1280 800 --tag-size 0.1651 --intrinsics $BOARD_TMP/calib_replay.json --out $BOARD_TMP/live.json
$BOARD_TMP/pincpu $CPU_CORE $BOARD_TMP/live_map_replay $BOARD_TMP/frames.raw,$BOARD_TMP/frames.raw,$BOARD_TMP/frames.raw 1280 800 --tag-size 0.1651 --intrinsics $BOARD_TMP/calib_replay.json --stage-csv $BOARD_TMP/stages.csv --save-map $BOARD_TMP/saved.map --out $BOARD_TMP/live_900.json
$BOARD_TMP/pincpu $CPU_CORE $BOARD_TMP/dense_map_replay $BOARD_TMP/live.json $BOARD_TMP/frames.raw 1280 800 --key-every 20 --halvings 2 --min-depth 0.3 --max-depth 12.0 --planes 96 --views 2 --coarse-band 3 --coarse-halvings 2 --coarse-planes 24 --census-radius 3 --cost-radius 2 --p2 240 --min-margin 0.25 --sweep-dirs up --fill-planes --depth-dir $BOARD_TMP/depth --out $BOARD_TMP/dense.json
sha256sum $BOARD_TMP/depth/*.pgm | sha256sum
$BOARD_TMP/pincpu $CPU_CORE $BOARD_TMP/whole_graph_bench $BOARD_TMP/frames.raw 1280 800 --tag-size 0.1651 --calibration $BOARD_TMP/calib_graph.json --ticks $BOARD_TMP/whole_ticks.csv
"
    # shellcheck disable=SC2086
    $BOARD_CMD "$remote_script"
    echo "[cm5-kit] fetch $BOARD_TMP/{stages.csv,dense.json,whole_ticks.csv} into $out_dir, then run:"
    echo "  $0 summary $out_dir"
    echo "and remove $BOARD_TMP on the board."
}

case "${1:-}" in
    build) build_kit ;;
    summary) summarize_dir "${2:?missing results directory}" ;;
    run) run_board "${2:-}" ;;
    *)
        echo "usage: $0 {build|run [OUT_DIR]|summary DIR}" >&2
        exit 2
        ;;
esac
