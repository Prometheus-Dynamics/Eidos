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
# set just outside its values with the cross-placement re-read and the nested-read rule
# (docs/napa-comparison.md, "FlyingArUco v2"): found at least, wrong IDs and false
# positives at most, worst-corner median / p95 at most. With REF set to an earlier
# eidos_full_dets.jsonl of the same input, the worst-corner p95 over the tags both runs find
# must not exceed REF's on them either (the overall p95 also moves with which tags are found).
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
python3 -I - "$W/results/flyingaruco.json" "$IN/$G/truth.jsonl" "$OUT/eidos_full_dets.jsonl" "${REF:-}" "$HERE" <<'PY'
import json, math, sys
summary, truth_path, dets_path, ref_path, here = sys.argv[1:6]
t = json.load(open(summary))["flyingaruco-640x360"]["eidos_full"]["truth"]
w = t["worst_corner_px"]
# found at least, wrong IDs at most, false positives at most, corner median at most, corner p95 at most
FOUND, WRONG, FALSE, MED, P95 = 9370, 195, 2260, 0.61, 1.32
checks = [("found", t["found"] >= FOUND), ("wrong IDs", t["wrong_ids"] <= WRONG),
          ("false positives", t["false_positives"] <= FALSE),
          ("corner median", w["median"] <= MED), ("corner p95", w["p95"] <= P95)]
common = ""
if ref_path:
    sys.path.insert(0, here)
    from score import corner_error, percentile
    truth = {}
    for line in open(truth_path):
        row = json.loads(line)
        truth[row["frame"]] = row["tags"]
    def centre(c):
        return (sum(p[0] for p in c) / 4, sum(p[1] for p in c) / 4)
    def errors(path):
        out = {}
        for line in open(path):
            row = json.loads(line)
            tags = truth.get(row["frame"], [])
            by_id = {tag["id"]: k for k, tag in enumerate(tags)}
            for m in row["markers"]:
                k = by_id.get(m["id"])
                key = (row["frame"], m["id"])
                if k is not None and key not in out and math.dist(centre(m["corners"]), centre(tags[k]["corners"])) <= tags[k]["side_px"]:
                    out[key] = corner_error(m["corners"], tags[k]["corners"])[0]
        return out
    new, ref = errors(dets_path), errors(ref_path)
    both = sorted(new.keys() & ref.keys())
    p_new = percentile([new[k] for k in both], 0.95)
    p_ref = percentile([ref[k] for k in both], 0.95)
    checks.append(("common-set corner p95", p_new <= p_ref + 1e-9))
    common = f", common-set p95 {p_new:.4f} px on {len(both)} tags (<= REF's {p_ref:.4f})"
bad = [name for name, ok in checks if not ok]
print(f"{'FAIL' if bad else 'ok  '} flyingaruco-640x360: found {t['found']}/{t['tags']} (>= {FOUND}), "
      f"wrong IDs {t['wrong_ids']} (<= {WRONG}), false positives {t['false_positives']} (<= {FALSE}), "
      f"worst corner {w['median']:.4f} / {w['p95']:.4f} px (<= {MED} / {P95}){common}" + (f"  [{', '.join(bad)}]" if bad else ""))
sys.exit(1 if bad else 0)
PY
