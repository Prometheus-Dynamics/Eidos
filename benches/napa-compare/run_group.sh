#!/bin/sh
# Runs the detectors of the NAPA comparison on one input group (POSIX sh; busybox ash on the board).
#
#   run_group.sh BIN_DIR RAW W H OUT_DIR "DETECTORS" [FRAMES] [ROUND]
#
# BIN_DIR holds napa_detect_bench, apriltag_detect_bench, opencv_detect_bench and
# tag_compare_bench (build.sh). DETECTORS is a space-separated subset of
#   eidos_full eidos_search eidos_tracked eidos_tracked_pB napa napa_m16 at_c300 at_d2 at_d1 ocv_subpix ocv_none
# (eidos_tracked_pB: tracked, with the full-resolution band sweep starting at band B;
# eidos_tracked is band 0). AprilTag (at_*) and OpenCV (ocv_*) are the final check's
# references, not routine detectors: they run only with NAPA_COMPARE_REFS=1.
# Every detector gets the same raw grey frames, one thread, one untimed warm-up call
# on frame 0; only the detect call is timed. FRAMES 0 = all. ROUND (r1, r2, ...) names
# the timing files OUT_DIR/<det>_<round>_ms.csv; the first round also writes
# OUT_DIR/<det>_dets.jsonl. Set PIN to a CPU-pinning prefix (e.g. "pincpu 3") and CPU to that
# CPU's number (its clock is logged after each run, with the load and temperature).
set -u
BIN=$1; RAW=$2; W=$3; H=$4; OUT=$5; DETS=$6; FRAMES=${7:-0}; ROUND=${8:-r1}
PIN=${PIN:-}
mkdir -p "$OUT"
for d in $DETS; do
    case $d in at_*|ocv_*) [ "${NAPA_COMPARE_REFS:-0}" = 1 ] || {
        echo "$d is a final-check reference: set NAPA_COMPARE_REFS=1 to run it" >&2; exit 2; } ;; esac
    ms=$OUT/${d}_${ROUND}_ms.csv
    if [ "$ROUND" = r1 ]; then dets=$OUT/${d}_dets.jsonl; else dets=$OUT/${d}_${ROUND}_dets.jsonl; fi
    t0=$(date +%s)
    case $d in
        eidos_full) $PIN "$BIN/tag_compare_bench" --raw "$RAW" --width "$W" --height "$H" --mode full \
            --frames "$FRAMES" --warmup 1 --jsonl "$dets" --ms-csv "$ms" ;;
        eidos_search) $PIN "$BIN/tag_compare_bench" --raw "$RAW" --width "$W" --height "$H" --mode search \
            --frames "$FRAMES" --warmup 1 --jsonl "$dets" --ms-csv "$ms" ;;
        eidos_tracked) $PIN "$BIN/tag_compare_bench" --raw "$RAW" --width "$W" --height "$H" --mode tracked \
            --frames "$FRAMES" --warmup 1 --jsonl "$dets" --ms-csv "$ms" ;;
        eidos_tracked_p[0-9]*) $PIN "$BIN/tag_compare_bench" --raw "$RAW" --width "$W" --height "$H" --mode tracked \
            --frames "$FRAMES" --warmup 1 --fine-start "${d#eidos_tracked_p}" --jsonl "$dets" --ms-csv "$ms" ;;
        napa) $PIN "$BIN/napa_detect_bench" "$RAW" "$W" "$H" "$FRAMES" 32 "$dets" "$ms" ;;
        napa_m16) $PIN "$BIN/napa_detect_bench" "$RAW" "$W" "$H" "$FRAMES" 16 "$dets" "$ms" ;;
        at_d2) $PIN "$BIN/apriltag_detect_bench" "$RAW" "$W" "$H" "$FRAMES" 2.0 "$dets" "$ms" ;;
        at_d1) $PIN "$BIN/apriltag_detect_bench" "$RAW" "$W" "$H" "$FRAMES" 1.0 "$dets" "$ms" ;;
        at_c300) $PIN "$BIN/apriltag_detect_bench" "$RAW" "$W" "$H" "$FRAMES" c300 "$dets" "$ms" ;;
        ocv_subpix|ocv_none) $PIN "$BIN/opencv_detect_bench" --raw "$RAW" --width "$W" --height "$H" \
            --frames "$FRAMES" --refine "${d#ocv_}" --jsonl "$dets" --ms-csv "$ms" ;;
        *) echo "unknown detector $d"; exit 2 ;;
    esac > "$OUT/${d}_${ROUND}.txt" 2> "$OUT/${d}_${ROUND}.err"
    rc=$?
    temp=$(cat /sys/class/thermal/thermal_zone0/temp 2>/dev/null || echo NA)
    freq=$(cat /sys/devices/system/cpu/cpu${CPU:-0}/cpufreq/scaling_cur_freq 2>/dev/null || echo NA)
    echo "$d $ROUND rc=$rc $(($(date +%s) - t0))s load=$(cut -d' ' -f1 /proc/loadavg) temp_mc=$temp freq_khz=$freq $(cat "$OUT/${d}_${ROUND}.txt")"
    [ $rc = 0 ] || exit $rc
done
