#!/bin/sh
# The whole NAPA comparison in one command (host side): fetch, build, render, run, score.
#
#   benches/napa-compare/run.sh WORK_DIR [STEP...]
#
# Steps (default: all, in this order):
#   fetch     clone NAPA (pinned) and the real-image set (pinned) under WORK_DIR, each in its
#             own new directory; nothing is installed
#   build     build.sh WORK_DIR/build (see its environment: AprilTag and OpenCV prefixes)
#   inputs    render NAPA's corpus with NAPA's renderer, convert the real images
#   accuracy  detections of every detector on every input on the desktop (accuracy_x86.sh)
#   board     push the kit and each input group to the CM5, time it there (board.sh), pull
#             the results back, delete the group's input on the board
#   score     score.py and make_tables.py for the board results and the desktop results
#
# Environment: BOARD [root@172.31.12.81], VIDEO (the 1280x800 grey recording, 2042 frames,
# sha256 116c24de...; BOARD_VIDEO is its path on the board, pushed when missing), CPUS for
# the desktop runs, STOP_SERVICES (the board's vision service units, stopped for each timed
# group and restarted after; may be empty), NAPA_COMPARE_REFS (1 adds AprilTag and OpenCV:
# the final check, not routine runs) and build.sh's variables. Results: WORK_DIR/results/{x86,cm5}.
set -eu
W=$1; shift
STEPS=${*:-"fetch build inputs accuracy board score"}
HERE=$(cd "$(dirname "$0")" && pwd)
BOARD=${BOARD:-root@172.31.12.81}
VIDEO=${VIDEO:?set VIDEO to the 1280x800 grey recording}
BOARD_VIDEO=${BOARD_VIDEO:-/data/tmp/eidos-napa/in/video-1280x800.raw}
K=/data/tmp/eidos-napa
NAPA_REV=de613adcd5a047e0f9345b7cfebcfd879cac8d98
REAL_REV=527979f5ee524ea769cf1d15a948fa19d389129c
export NAPA_SRC=${NAPA_SRC:-$W/napa-src}
# Routine runs are Eidos against NAPA (and NAPA m16). AprilTag and OpenCV are the final
# check's references: set NAPA_COMPARE_REFS=1 to add them (build.sh then builds their runners).
REFS=""
[ "${NAPA_COMPARE_REFS:-0}" = 1 ] && REFS=" at_c300 at_d2 at_d1 ocv_subpix"
STILL="eidos_full napa napa_m16$REFS"
VID="eidos_full eidos_search eidos_tracked napa napa_m16$REFS"
mkdir -p "$W/results/cm5" "$W/results/x86"

for step in $STEPS; do
    echo "== $step"
    case $step in
    fetch)
        [ -d "$NAPA_SRC/.git" ] || { mkdir "$NAPA_SRC" && git clone -q https://github.com/zwatx/NAPA "$NAPA_SRC"; }
        git -C "$NAPA_SRC" checkout -q "$NAPA_REV"
        if [ ! -d "$W/hf-real/apriltag-dataset/.git" ]; then
            mkdir -p "$W/hf-real"
            git clone -q https://huggingface.co/datasets/wt200999/apriltag-dataset "$W/hf-real/apriltag-dataset"
        fi
        git -C "$W/hf-real/apriltag-dataset" checkout -q "$REAL_REV"
        ;;
    build) sh "$HERE/build.sh" "$W/build" ;;
    inputs)
        python3 -I "$HERE/export_napa_corpus.py" "$NAPA_SRC" "$W/inputs/napa-corpus"
        python3 -I "$HERE/prep_real.py" "$W/hf-real/apriltag-dataset" "$W/inputs"
        ;;
    accuracy)
        sh "$HERE/accuracy_x86.sh" "$W/build/x86" "$W/inputs" "$VIDEO" "$W/results/x86" "${JOBS:-6}"
        ;;
    board)
        : "${STOP_SERVICES?set STOP_SERVICES (may be empty)}"
        kit=$W/build/board
        mkdir -p "$kit/bin"
        cp "$W"/build/a76/tag_compare_bench "$W"/build/a76/napa_detect_bench "$kit/bin/"
        [ -z "$REFS" ] || cp "$W"/build/a76/apriltag_detect_bench "$W"/build/a76/opencv_detect_bench "$kit/bin/"
        cp "${PINCPU:?set PINCPU to the aarch64 pincpu binary}" "$kit/bin/pincpu"
        cp "$HERE/run_group.sh" "$HERE/board.sh" "$kit/"
        (cd "$kit" && sha256sum bin/* ./*.sh > SHA256SUMS)
        ssh "$BOARD" "mkdir -p $K"
        tar -C "$kit" -cf - . | ssh "$BOARD" "tar -C $K -xf - && cd $K && sha256sum -c SHA256SUMS > /dev/null"
        ssh "$BOARD" "[ -f '$BOARD_VIDEO' ]" || sh "$HERE/push_pieces.sh" "$VIDEO" "$BOARD" "$BOARD_VIDEO"
        for g in video-1280x800 main-640x480 main-1280x720 main-1920x1080 range-640x480 \
                 real-sub-640x480 real-sub-1280x720 real-sub-1920x1080; do
            [ -f "$W/results/cm5/$g/SHA256SUMS.out" ] && { echo "   $g done"; continue; }
            case $g in
                video-*) raw=$BOARD_VIDEO; dets=$VID; rounds=2 ;;
                main-*|range-*) raw=$K/in/$g.raw; dets=$STILL; rounds=1
                    sh "$HERE/push_pieces.sh" "$W/inputs/napa-corpus/$g/frames.raw" "$BOARD" "$raw" ;;
                real-*) raw=$K/in/$g.raw; dets=$STILL; rounds=1
                    sh "$HERE/push_pieces.sh" "$W/inputs/$g/frames.raw" "$BOARD" "$raw" ;;
            esac
            wh=${g##*-}
            ssh "$BOARD" "cd $K && exec 9> $K/run.lock && flock 9 && STOP='$STOP_SERVICES' LOCKED=1 NAPA_COMPARE_REFS=${NAPA_COMPARE_REFS:-0} \
                nohup setsid sh board.sh $g $raw ${wh%x*} ${wh#*x} '$dets' $rounds \
                > $K/$g.log 2>&1 < /dev/null &"
            ssh "$BOARD" "flock $K/run.lock true; cat $K/$g.log"
            ssh "$BOARD" "grep -q BOARD_GROUP_DONE $K/$g.log"
            mkdir -p "$W/results/cm5/$g"
            ssh "$BOARD" "tar -C $K/results/$g -cf - ." | tar -C "$W/results/cm5/$g" -xf -
            ssh "$BOARD" "cat $K/$g.log" > "$W/results/cm5/$g.log"
            case $g in video-*) ;; *) ssh "$BOARD" "rm -f $raw" ;; esac
        done
        ;;
    score)
        python3 -I "$HERE/score.py" "$W/results/cm5" "$W/inputs" --out "$W/results/cm5.json"
        python3 -I "$HERE/score.py" "$W/results/x86" "$W/inputs" --out "$W/results/x86.json"
        python3 -I "$HERE/make_tables.py" "$W/results/cm5.json" "$W/results/x86.json" > "$W/results/tables.md"
        cat "$W/results/tables.md"
        ;;
    *) echo "unknown step $step"; exit 2 ;;
    esac
done
