#!/bin/sh
# The mapper gate in one command (one box, no board).
#
#   benches/mapper-gate/run.sh runs BIN PREFIX      the five runs of live_map_replay BIN for every seed
#   benches/mapper-gate/run.sh nulls BASE_SRC       build BASE_SRC + each nulls/*.patch, run them (N1..N3)
#   benches/mapper-gate/run.sh controls BASE_SRC    build BASE_SRC + each controls/*.patch, run them (C1..); judge
#                                                   each with `judge BASE C1`: a control must FAIL
#   benches/mapper-gate/run.sh judge BASE NEW       gate v2 (gate10.py) against the nulls; v1 with JUDGE=v1
#
# Environment:
#   MAPGATE_RUNS   directory for PREFIX_sK_RUN.json (created)
#   MAPGATE_VIDEO  the 1280x800 grey recording, as live_map_replay reads it (comma-separated chunks)
#   MAPGATE_REF    the recording's reference map: the offline calibration (`camera`) and path (`smoothed`)
#   MAPGATE_SYNTH_ONLY  1: run and judge the synth cells only, without the recording (MAPGATE_VIDEO and
#                  MAPGATE_REF unset); the real-recording check is skipped and every step says so.
#                  Without it, a missing MAPGATE_VIDEO or MAPGATE_REF refuses to run.
#   MAPGATE_SYNTH  the synth scene directory (synth_scene --scene room --seed 1: frames.raw, scene.json, ...)
#   MAPGATE_SEEDS  seeds per build [10]; seed 0 runs without --noise-seed, seed K with --noise-seed K
#   MAPGATE_CORES  two CPUs, one lane each [0 1]; every run is one process pinned to its lane's CPU
#   MAPGATE_NULLS  the null prefixes for judge [N1,N2,N3]
#   TAG_SIZE       tag side, metres [0.1651]
set -eu
HERE=$(cd "$(dirname "$0")" && pwd)
RUNS=${MAPGATE_RUNS:?set MAPGATE_RUNS}
SEEDS=${MAPGATE_SEEDS:-10}
CORES=${MAPGATE_CORES:-"0 1"}
TAG=${TAG_SIZE:-0.1651}
export MAPGATE_RUNS="$RUNS"
SYNTH_ONLY=${MAPGATE_SYNTH_ONLY:-0}
export MAPGATE_SYNTH_ONLY="$SYNTH_ONLY"
case $SYNTH_ONLY in
1) echo "mapper gate: SYNTH ONLY (MAPGATE_SYNTH_ONLY=1): the real-recording runs (all, off400, off1200, t300) are skipped; only the synth cells are run and judged" ;;
0)
    if [ -z "${MAPGATE_VIDEO:-}" ] || [ -z "${MAPGATE_REF:-}" ]; then
        echo "mapper gate: MAPGATE_VIDEO and MAPGATE_REF must be set (the recording and its reference map);" >&2
        echo "  to judge the synth scene alone, set MAPGATE_SYNTH_ONLY=1 explicitly" >&2
        exit 2
    fi ;;
*) echo "mapper gate: MAPGATE_SYNTH_ONLY is 0 or 1, not '$SYNTH_ONLY'" >&2; exit 2 ;;
esac

one() { # one CPU BIN PREFIX SEED: the five runs of one seed
    cpu=$1; bin=$2; out=$RUNS/${3}_s$4; extra=""
    [ "$4" = 0 ] || extra="--noise-seed $4"
    SYN=${MAPGATE_SYNTH:?set MAPGATE_SYNTH}
    if [ "$SYNTH_ONLY" = 1 ]; then
        taskset -c "$cpu" "$bin" "$SYN/frames.raw" 1280 800 --tag-size "$TAG" --intrinsics "$SYN/scene.json" --out "${out}_synth.json" $extra > "${out}_synth.log" 2>&1
        return
    fi
    V=${MAPGATE_VIDEO:?set MAPGATE_VIDEO}; REF=${MAPGATE_REF:?set MAPGATE_REF}
    K="--intrinsics $REF --lens fisheye"
    taskset -c "$cpu" "$bin" "$V" 1280 800 --tag-size "$TAG" --out "${out}_all.json" $K $extra > "${out}_all.log" 2>&1
    taskset -c "$cpu" "$bin" "$V" 1280 800 --tag-size "$TAG" --out "${out}_off400.json" $K --tags-off 400-1100 $extra > "${out}_off400.log" 2>&1
    taskset -c "$cpu" "$bin" "$V" 1280 800 --tag-size "$TAG" --out "${out}_off1200.json" $K --tags-off 1200-1700 $extra > "${out}_off1200.log" 2>&1
    taskset -c "$cpu" "$bin" "$V" 1280 800 --tag-size "$TAG" --out "${out}_t300.json" $K --tags-until 300 $extra > "${out}_t300.log" 2>&1
    taskset -c "$cpu" "$bin" "$SYN/frames.raw" 1280 800 --tag-size "$TAG" --intrinsics "$SYN/scene.json" --out "${out}_synth.json" $extra > "${out}_synth.log" 2>&1
}

runs() { # runs BIN PREFIX: every seed, two lanes
    mkdir -p "$RUNS"
    set -- "$1" "$2" $CORES
    bin=$1; prefix=$2; c0=$3; c1=$4
    lane() { cpu=$1; first=$2; k=$first
        while [ "$k" -lt "$SEEDS" ]; do one "$cpu" "$bin" "$prefix" "$k"; k=$((k + 2)); done; }
    lane "$c0" 0 & lane "$c1" 1 & wait
}

case ${1:-} in
runs) runs "$2" "$3" ;;
nulls|controls)
    src=$(cd "$2" && pwd); tgt=${CARGO_TARGET_DIR:-$RUNS/target}; mkdir -p "$RUNS/bin"
    if [ "$1" = nulls ]; then set -- "$HERE"/nulls/N*.patch; else set -- "$HERE"/controls/C*.patch; fi
    for p in "$@"; do
        name=$(basename "$p" | cut -d- -f1)
        git -C "$src" apply "$p"
        CARGO_TARGET_DIR=$tgt cargo build --release --manifest-path "$src/Cargo.toml" -p eidos-benches --bin live_map_replay
        git -C "$src" apply -R "$p"
        cp "$tgt/release/live_map_replay" "$RUNS/bin/live_map_replay_$name"
        runs "$RUNS/bin/live_map_replay_$name" "$name"
    done ;;
judge)
    if [ "${JUDGE:-v2}" = v1 ] && [ "$SYNTH_ONLY" = 1 ]; then
        echo "mapper gate: JUDGE=v1 (gate10_v1.py, frozen) judges all 15 cells; use v2 with MAPGATE_SYNTH_ONLY=1" >&2
        exit 2
    fi
    if [ "${JUDGE:-v2}" = v1 ]; then python3 -I "$HERE/gate10_v1.py" "$2" "$3" --seeds "$SEEDS"
    else python3 -I "$HERE/gate10.py" "$2" "$3" --nulls "${MAPGATE_NULLS:-N1,N2,N3}" --seeds "$SEEDS"; fi ;;
*) sed -n 2,19p "$0"; exit 2 ;;
esac
