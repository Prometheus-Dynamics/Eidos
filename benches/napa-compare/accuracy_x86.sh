#!/bin/sh
# Detections of every detector on every input, on the desktop (accuracy only: no timing
# from these runs is published). One process per (input, detector), JOBS at a time.
#
#   accuracy_x86.sh BIN_DIR INPUTS_DIR VIDEO_RAW OUT_DIR [JOBS] [INPUTS...]
#
# INPUTS_DIR is what export_napa_corpus.py and prep_real.py wrote (napa-corpus/main-*,
# napa-corpus/range-640x480, real-WxH); VIDEO_RAW is the 1280x800 recording. Set
# CPUS to a taskset list to keep the runs off timing cores.
set -eu
BIN=$1; IN=$2; VIDEO=$3; OUT=$4; JOBS=${5:-6}
shift 5 2>/dev/null || shift $#
HERE=$(cd "$(dirname "$0")" && pwd)
# Routine runs are Eidos against NAPA (and NAPA m16). AprilTag and OpenCV are the final
# check's references: set NAPA_COMPARE_REFS=1 to add them (build.sh then builds their runners).
REFS=""
[ "${NAPA_COMPARE_REFS:-0}" = 1 ] && REFS=" at_c300 at_d2 at_d1 ocv_subpix"
STILL="eidos_full napa napa_m16$REFS"
VID="eidos_full eidos_search eidos_tracked napa napa_m16$REFS"
# The tracked count moves with the band sweep's starting band alone, so the recording
# also runs every start (12 bands at 800 rows); score.py reports their median.
PHASES="eidos_tracked_p1 eidos_tracked_p2 eidos_tracked_p3 eidos_tracked_p4 eidos_tracked_p5 eidos_tracked_p6"
PHASES="$PHASES eidos_tracked_p7 eidos_tracked_p8 eidos_tracked_p9 eidos_tracked_p10 eidos_tracked_p11"
jobs=$(mktemp)
add() {  # GROUP RAW W H DETS
    for d in $5; do echo "$1 $2 $3 $4 $d" >> "$jobs"; done
}
SETS=${*:-"main-640x480 main-1280x720 main-1920x1080 range-640x480 real-640x480 real-1280x720 real-1920x1080 video-1280x800"}
for g in $SETS; do
    case $g in
        main-*|range-*) wh=${g#*-}; add "$g" "$IN/napa-corpus/$g/frames.raw" "${wh%x*}" "${wh#*x}" "$STILL" ;;
        real-*) wh=${g#real-}; add "$g" "$IN/$g/frames.raw" "${wh%x*}" "${wh#*x}" "$STILL" ;;
        video-1280x800) add "$g" "$VIDEO" 1280 800 "$VID $PHASES" ;;
        *) echo "unknown group $g"; exit 2 ;;
    esac
done
CPUS=${CPUS:-}
PIN=${CPUS:+taskset -c $CPUS}
export HERE BIN OUT PIN
xargs -P "$JOBS" -L 1 sh -c 'PIN="$PIN" sh "$HERE/run_group.sh" "$BIN" "$1" "$2" "$3" "$OUT/$0" "$4" 0 r1' < "$jobs"
rm -f "$jobs"
