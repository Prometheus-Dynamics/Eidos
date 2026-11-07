#!/bin/sh
# The FlyingArUco v2 detector gate (zenodo.org/records/14053985, base archive; CC BY 4.0, with
# MS COCO backgrounds under their own Flickr licenses, so not in this repo). Skips, with exit 0,
# when the dataset is absent.
#
#   gate_flyingaruco.sh BIN_DIR DATASET_DIR WORK_DIR
#
# BIN_DIR holds tag_compare_bench (cargo build --release -p eidos-benches --features
# graph,simd,x86 --bin tag_compare_bench). DATASET_DIR is the extracted `flyingarucov2/`
# directory (2500 `<coco id>.jpg` + `.json`); it is only read. The markers are ARUCO_MIP_36h12,
# so Eidos runs with `--dictionary aruco_mip_36h12` (NAPA and the AprilTag runners cannot read
# it). WORK_DIR gets inputs/flyingaruco/flyingaruco-640x360 (prep_flyingaruco.py, made when
# missing), results/flyingaruco/ and results/flyingaruco.json. The bounds are Eidos full's,
# set just outside its values at dev fb37e3e8 (docs/napa-comparison.md, "FlyingArUco v2"):
# found at least, wrong IDs and false positives at most, worst-corner median / p95 at most.
# Exits 1 when a bound fails. Accuracy only. Set CPUS to a taskset list.
set -eu
BIN=$1; DS=$2; W=$3
HERE=$(cd "$(dirname "$0")" && pwd)
[ -f "$DS/000000000315.json" ] || { echo "gate_flyingaruco: $DS absent, skipped"; exit 0; }
IN=$W/inputs/flyingaruco; G=flyingaruco-640x360; OUT=$W/results/flyingaruco/$G
PIN=${CPUS:+taskset -c $CPUS}
[ -f "$IN/$G/truth.jsonl" ] || $PIN python3 -I "$HERE/prep_flyingaruco.py" "$DS" "$IN"
mkdir -p "$OUT"
$PIN "$BIN/tag_compare_bench" --raw "$IN/$G/frames.raw" --width 640 --height 360 --mode full \
    --warmup 1 --dictionary aruco_mip_36h12 --jsonl "$OUT/eidos_full_dets.jsonl" \
    --ms-csv "$OUT/eidos_full_r1_ms.csv" > /dev/null
python3 -I "$HERE/score.py" "$W/results/flyingaruco" "$IN" --out "$W/results/flyingaruco.json" > /dev/null
python3 -I - "$W/results/flyingaruco.json" <<'PY'
import json, sys
t = json.load(open(sys.argv[1]))["flyingaruco-640x360"]["eidos_full"]["truth"]
w = t["worst_corner_px"]
# found at least, wrong IDs at most, false positives at most, corner median at most, corner p95 at most
FOUND, WRONG, FALSE, MED, P95 = 8740, 700, 2280, 0.61, 1.24
bad = [name for name, ok in (
    ("found", t["found"] >= FOUND), ("wrong IDs", t["wrong_ids"] <= WRONG),
    ("false positives", t["false_positives"] <= FALSE),
    ("corner median", w["median"] <= MED), ("corner p95", w["p95"] <= P95)) if not ok]
print(f"{'FAIL' if bad else 'ok  '} flyingaruco-640x360: found {t['found']}/{t['tags']} (>= {FOUND}), "
      f"wrong IDs {t['wrong_ids']} (<= {WRONG}), false positives {t['false_positives']} (<= {FALSE}), "
      f"worst corner {w['median']:.4f} / {w['p95']:.4f} px (<= {MED} / {P95})" + (f"  [{', '.join(bad)}]" if bad else ""))
sys.exit(1 if bad else 0)
PY
