#!/bin/sh
# Per-stage hardware metrics of the main benches (docs/stage-metrics.md).
# POSIX sh, so the same script runs on the host and on a busybox board.
#
#   BIN=DIR OUT=DIR [PIN="taskset -c 6"] [TAG_REC=REC.raw] [TAG4K_REC=...] [C1080=...] [C4K=...]
#   [REC=REC.raw INTRINSICS=camera.json] [REC=REC.raw DENSE_MAP=map.json]
#   scripts/stage-metrics.sh
#
# BIN holds tag_compare_bench, live_map_replay, dense_map_replay and
# stream_bandwidth, built with `--features stage-metrics,graph` plus the
# machine's backends (x86,simd or neon,simd). PIN is the command prefix that
# pins one core. Inputs (8-bit grey, frames back to back):
#   TAG_REC    1280x800 recording: tracked tags
#   TAG4K_REC  3840x2160 sequence: tracked tags (first TAG4K_FRAMES)
#   REC        1280x800 recording: live_map (with INTRINSICS), dense (with DENSE_MAP)
#   C1080      1920x1080 corpus: full search per image (first C1080_FRAMES)
#   C4K        3840x2160 corpus: full search per image (first C4K_FRAMES)
#   INTRINSICS live_map_replay --intrinsics (fixed camera, fisheye)
#   DENSE_MAP  dense_map_replay's map (a live_map_replay or tag_map_replay JSON)
# An input left unset skips its runs. Each run writes OUT/<run>.csv (the
# metrics), OUT/<run>.txt (the bench's own output), OUT/<run>.md (the table
# by stage) and OUT/<run>.paths.md (by stage path), when python3 is there.
# OUT/stream.txt holds the copy bandwidth.
set -u
: "${BIN:?set BIN}" "${OUT:?set OUT}"
PIN=${PIN:-}
REC_FRAMES=${REC_FRAMES:-2042}
C1080_FRAMES=${C1080_FRAMES:-1000}
C4K_FRAMES=${C4K_FRAMES:-1000}
TAG4K_FRAMES=${TAG4K_FRAMES:-600}
MAP_FRAMES=${MAP_FRAMES:-700}
DENSE_FRAMES=${DENSE_FRAMES:-700}
TAG_SIZE=${TAG_SIZE:-0.1651}
HERE=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$OUT"

table() { # RUN TITLE
    if command -v python3 > /dev/null 2>&1; then
        gbs=$(awk '/^copy/ {print $3}' "$OUT/stream.txt" 2> /dev/null)
        python3 -I "$HERE/stage_metrics_table.py" "$OUT/$1.csv" --stream "${gbs:-0}" \
            --by-leaf --title "$2" > "$OUT/$1.md"
        python3 -I "$HERE/stage_metrics_table.py" "$OUT/$1.csv" --stream "${gbs:-0}" \
            --title "$2" > "$OUT/$1.paths.md"
    fi
}
run() { # RUN TITLE CMD...
    name=$1 title=$2
    shift 2
    t0=$(date +%s)
    $PIN "$@" --stage-metrics "$OUT/$name.csv" > "$OUT/$name.txt" 2>&1
    rc=$?
    echo "$name rc=$rc $(($(date +%s) - t0))s"
    [ $rc = 0 ] && table "$name" "$title"
}

$PIN "$BIN/stream_bandwidth" > "$OUT/stream.txt" 2>&1
echo "stream $(grep '^copy' "$OUT/stream.txt")"
tag() { # RUN TITLE RAW W H MODE FRAMES
    run "$1" "$2" "$BIN/tag_compare_bench" --raw "$3" --width "$4" --height "$5" \
        --mode "$6" --frames "$7" --warmup 1 --jsonl "$OUT/$1.jsonl" --ms-csv "$OUT/$1_ms.csv"
}
if [ -n "${TAG_REC:-}" ]; then
    tag tag_tracked_1280x800 "Tags, tracked recording 1280x800" "$TAG_REC" 1280 800 tracked "$REC_FRAMES"
fi
if [ -n "${TAG4K_REC:-}" ]; then
    tag tag_tracked_3840x2160 "Tags, tracked sequence 3840x2160" "$TAG4K_REC" 3840 2160 tracked "$TAG4K_FRAMES"
fi
if [ -n "${C1080:-}" ]; then
    tag tag_full_1920x1080 "Tags, corpus 1920x1080, full search" "$C1080" 1920 1080 full "$C1080_FRAMES"
fi
if [ -n "${C4K:-}" ]; then
    tag tag_full_3840x2160 "Tags, corpus 3840x2160, full search" "$C4K" 3840 2160 full "$C4K_FRAMES"
fi
if [ -n "${REC:-}" ] && [ -n "${INTRINSICS:-}" ]; then
    run live_map_1280x800 "live_map, recording 1280x800" "$BIN/live_map_replay" "$REC" 1280 800 \
        --tag-size "$TAG_SIZE" --intrinsics "$INTRINSICS" --lens fisheye --frames "$MAP_FRAMES" \
        --out "$OUT/live_map.json"
fi
if [ -n "${REC:-}" ] && [ -n "${DENSE_MAP:-}" ]; then
    run dense_1280x800 "dense, recording 1280x800 (per keyframe)" "$BIN/dense_map_replay" \
        "$DENSE_MAP" "$REC" 1280 800 --end "$DENSE_FRAMES" --out "$OUT/dense.json"
fi
echo STAGE_METRICS_DONE
