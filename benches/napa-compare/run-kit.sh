#!/bin/sh
# The tag-detector comparison on one board (POSIX sh: busybox ash on the Raze, any sh elsewhere).
#
#   run-kit.sh KIT FRAMES OUT [CPU] [ROUNDS] ["DETECTORS"]
#
# KIT: the aarch64 kit (measure, tag_compare_bench, napa_detect_bench, opencv_detect_bench,
# apriltag_detect_bench). FRAMES: one directory per frame set, named NAME-WxH, each with
# frames.raw (headerless 8-bit grey, frames back to back) and, for scoring, truth.jsonl. A set
# may hold `family` (36h11, the default, or 16h5: every detector reads that family) and
# `tag_size_m` (the pose rows' tag side, default 0.1651), one word each.
# OUT: results in run_group.sh's layout, so `score.py OUT FRAMES` scores them:
# OUT/<set>/<det>_dets.jsonl (round 1; later rounds <det>_rN_dets.jsonl), <det>_rN_ms.csv,
# and <det>_rN.txt with the runner's summary and the measure line.
# Every detector runs through `measure CPU` (pinned to that core, one thread; wall, CPU time
# and peak RSS of the run) on the same frames, with one untimed warm-up call; round r1 runs
# the detectors in the given order, r2 in reverse, and so on. Load, clock and temperature are
# logged next to every run. Pose rows solve each tag's 6-DOF pose inside the timed region,
# with the same pinhole camera for every detector (fx = fy = 0.8 W, centre (W-1)/2, (H-1)/2,
# tags 0.1651 m or the set's tag_size_m) and no distortion. LOCK=FILE (the Raze's /run/lock/raze-gpu.lock) holds that
# flock around every run, as board.sh does. Services are left as they are; load is logged.
#
# Detectors (default: all):
#   eidos_full eidos_tracked eidos_full_pose   Eidos (tag_compare_bench, shipping defaults)
#   napa napa_m16                              NAPA v0.6.2 defaults, min_tag_px 22 / 16
#   ocv ocv_pose                               OpenCV 5.0.0 ArUco, DICT_APRILTAG_36h11 (or _16h5), defaults
#   at_d2 at_d2_pose                           AprilTag 3.4.5, decimate 2 (WPILib's default)
# Shell built-ins plus grep, date, cat and sha256sum only: the Raze's busybox has no basename,
# tee, cut, tr, tar or chmod, so the kit ships loose binaries and this script needs none of them.
set -u
KIT=$1; FRAMES=$2; OUT=$3; CPU=${4:-3}; ROUNDS=${5:-2}
DETS=${6:-"eidos_full eidos_tracked eidos_full_pose napa napa_m16 ocv ocv_pose at_d2 at_d2_pose"}
# Files copied by content (a board with no chmod) can lose their modes: name the binary
# before flock or measure fails on it.
for b in measure tag_compare_bench napa_detect_bench opencv_detect_bench apriltag_detect_bench; do
    [ -x "$KIT/$b" ] || { echo "$KIT/$b is missing or not executable (install -m 0755 it)" >&2; exit 2; }
done
mkdir -p "$OUT"
{
    echo "date $(date -u +%Y-%m-%dT%H:%M:%SZ) cpu $CPU rounds $ROUNDS"
    uname -a
    grep -E '^(PRETTY_NAME|ID|BUILD_ID|VERSION_ID)=' /etc/os-release
    grep -m1 -i 'CPU part' /proc/cpuinfo
    echo "cpus $(grep -c ^processor /proc/cpuinfo)"
    echo "governor $(cat /sys/devices/system/cpu/cpu$CPU/cpufreq/scaling_governor 2>/dev/null) max $(cat /sys/devices/system/cpu/cpu$CPU/cpufreq/scaling_max_freq 2>/dev/null)"
    grep -E 'MemTotal|MemAvailable' /proc/meminfo
    echo "loadavg $(cat /proc/loadavg)"
    (cd "$KIT" && sha256sum measure tag_compare_bench napa_detect_bench opencv_detect_bench apriltag_detect_bench)
} > "$OUT/env.txt" 2>&1
cat "$OUT/env.txt"
log() { echo "$1"; echo "$1" >> "$OUT/summary.txt"; }
load1() { read -r l _ < /proc/loadavg; echo "$l"; }
oneline() { o=""; while IFS= read -r x; do o="$o$x "; done < "$1"; echo "$o"; }
reverse() { r=""; for x in $1; do r="$x $r"; done; echo "$r"; }
for set_dir in "$FRAMES"/*/; do
    [ -f "${set_dir%/}/frames.raw" ] || continue   # no sets (the glob stays literal) or not a set
    set_dir=${set_dir%/}; name=${set_dir##*/}; wh=${name##*-}; W=${wh%x*}; H=${wh#*x}
    RAW=$set_dir/frames.raw; O=$OUT/$name; mkdir -p "$O"
    FAMILY=36h11; [ -f "$set_dir/family" ] && read -r FAMILY < "$set_dir/family"
    SIZE=0.1651; [ -f "$set_dir/tag_size_m" ] && read -r SIZE < "$set_dir/tag_size_m"
    case $FAMILY in 36h11|16h5) ;; *) echo "$name: family $FAMILY: 36h11 or 16h5" >&2; exit 2 ;; esac
    export TAG_FAMILY=$FAMILY
    log "$name family tag$FAMILY tag_size_m $SIZE"
    POSE="$((W * 8 / 10)),$((W * 8 / 10)),$(( (W - 1) / 2 )).$(( (W - 1) % 2 * 5 )),$(( (H - 1) / 2 )).$(( (H - 1) % 2 * 5 )),$SIZE"
    r=1
    while [ "$r" -le "$ROUNDS" ]; do
        order=$DETS; [ $((r % 2)) = 0 ] && order=$(reverse "$DETS")
        for d in $order; do
            base=$O/${d}_r$r; ms=${base}_ms.csv; dets=${base}_dets.jsonl
            [ "$r" = 1 ] && dets=$O/${d}_dets.jsonl
            set -- "$KIT/measure" "$CPU"
            [ -n "${LOCK:-}" ] && set -- flock "$LOCK" "$@"
            case $d in
                eidos_full|eidos_tracked) set -- "$@" "$KIT/tag_compare_bench" --raw "$RAW" --width "$W" --height "$H" \
                    --dictionary "apriltag_$FAMILY" --mode "${d#eidos_}" --warmup 1 --jsonl "$dets" --ms-csv "$ms" ;;
                eidos_full_pose) set -- "$@" "$KIT/tag_compare_bench" --raw "$RAW" --width "$W" --height "$H" \
                    --dictionary "apriltag_$FAMILY" --mode full --warmup 1 --pose "$POSE" --jsonl "$dets" --ms-csv "$ms" ;;
                napa) set -- "$@" "$KIT/napa_detect_bench" "$RAW" "$W" "$H" 0 22 "$dets" "$ms" ;;
                napa_m16) set -- "$@" "$KIT/napa_detect_bench" "$RAW" "$W" "$H" 0 16 "$dets" "$ms" ;;
                ocv) set -- "$@" "$KIT/opencv_detect_bench" --raw "$RAW" --width "$W" --height "$H" \
                    --jsonl "$dets" --ms-csv "$ms" ;;
                ocv_pose) set -- "$@" "$KIT/opencv_detect_bench" --raw "$RAW" --width "$W" --height "$H" \
                    --pose "$POSE" --jsonl "$dets" --ms-csv "$ms" ;;
                at_d2) set -- "$@" "$KIT/apriltag_detect_bench" "$RAW" "$W" "$H" 0 2.0 "$dets" "$ms" ;;
                at_d2_pose) set -- "$@" "$KIT/apriltag_detect_bench" "$RAW" "$W" "$H" 0 2.0 "$dets" "$ms" "$POSE" ;;
                *) echo "unknown detector $d" >&2; exit 2 ;;
            esac
            load0=$(load1)
            "$@" > "$base.txt" 2> "$base.err"
            rc=$?
            log "$name $d r$r rc=$rc load=$load0/$(load1) freq_khz=$(cat /sys/devices/system/cpu/cpu$CPU/cpufreq/scaling_cur_freq 2>/dev/null || echo NA) temp_mc=$(cat /sys/class/thermal/thermal_zone0/temp 2>/dev/null || echo NA) | $(oneline "$base.txt")"
            [ "$rc" = 0 ] || exit "$rc"
        done
        r=$((r + 1))
    done
done
log "done $(date -u +%Y-%m-%dT%H:%M:%SZ)"
