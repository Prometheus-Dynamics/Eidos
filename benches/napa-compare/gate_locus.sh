#!/bin/sh
# The locus-tag-bench detector gate (Hugging Face `NoeFontana/locus-tag-bench`, MIT; not in
# this repo). Skips, with exit 0, when the dataset is absent.
#
#   gate_locus.sh BIN_DIR DATASET_DIR WORK_DIR [DETECTOR]
#
# BIN_DIR holds tag_compare_bench (cargo build --release -p eidos-benches --features
# graph,simd,x86 --bin tag_compare_bench), plus build.sh's runners for other detectors.
# DATASET_DIR is the download (one directory per subset); it is only read. The subsets are
# 36h11 at 640x480, 1280x720, 1920x1080 and 3840x2160, high_iso, low_key, raw_pipeline,
# and the AprilGrid Brown-Conrady and Kannala-Brandt distortion sets. WORK_DIR gets
# inputs/locus/<subset> (prep_locus.py, made when missing), results/locus/<subset> and
# results/locus.json. DETECTOR is a run_group.sh name [eidos_full] (AprilTag and OpenCV
# only with NAPA_COMPARE_REFS=1, the final check); the bounds below are
# eidos_full's, set just outside its values at dev b10dcba7 (docs/napa-comparison.md,
# "locus-tag-bench"): found and wrong IDs per subset, false positives after the ignore
# rule for partial tags and ids the truth leaves out, and the worst-corner median / p95.
# Exits 1 when a bound fails. Accuracy only. Set CPUS to a taskset list.
set -eu
BIN=$1; DS=$2; W=$3; DET=${4:-eidos_full}
HERE=$(cd "$(dirname "$0")" && pwd)
SUBSETS="locus_v1_tag36h11_640x480 locus_v1_tag36h11_1280x720 locus_v1_tag36h11_1920x1080 locus_v1_tag36h11_3840x2160
locus_v1_high_iso_1920x1080 locus_v1_low_key_1920x1080 locus_v1_raw_pipeline_1920x1080
aprilgrid_distortion_brown_conrady_v1_1920x1080 aprilgrid_distortion_kannala_brandt_v1_1920x1080"
for s in $SUBSETS; do
    [ -f "$DS/$s/rich_truth.json" ] || { echo "gate_locus: $DS/$s absent, skipped"; exit 0; }
done
IN=$W/inputs/locus; OUT=$W/results/locus
PIN=${CPUS:+taskset -c $CPUS}
for s in $SUBSETS; do
    [ -f "$IN/$s/truth.jsonl" ] || $PIN python3 -I "$HERE/prep_locus.py" "$DS" "$IN" "$s"
    wh=${s##*_}
    PIN="$PIN" sh "$HERE/run_group.sh" "$BIN" "$IN/$s/frames.raw" "${wh%x*}" "${wh#*x}" "$OUT/$s" "$DET" 0 r1 > /dev/null
done
python3 -I "$HERE/score.py" "$OUT" "$IN" --out "$W/results/locus.json" > /dev/null
python3 -I - "$W/results/locus.json" "$DET" <<'PY'
import json, sys
summary, det = json.load(open(sys.argv[1])), sys.argv[2]
# subset: (found at least, wrong IDs at most, false positives at most, median at most, p95 at most)
BOUNDS = {
    "locus_v1_tag36h11_640x480": (50, 0, 0, 0.70, 0.93),
    "locus_v1_tag36h11_1280x720": (50, 0, 0, 0.70, 0.88),
    "locus_v1_tag36h11_1920x1080": (50, 0, 0, 0.69, 0.90),
    "locus_v1_tag36h11_3840x2160": (50, 0, 0, 0.68, 0.88),
    "locus_v1_high_iso_1920x1080": (50, 0, 0, 0.69, 0.90),
    "locus_v1_low_key_1920x1080": (50, 0, 0, 0.045, 0.095),
    "locus_v1_raw_pipeline_1920x1080": (50, 0, 0, 0.055, 0.28),
    "aprilgrid_distortion_brown_conrady_v1_1920x1080": (1385, 0, 1, 0.145, 15.5),
    "aprilgrid_distortion_kannala_brandt_v1_1920x1080": (1095, 1, 0, 1.20, 29.5),
}
failed = 0
for subset, (found, wrong, false, med, p95) in BOUNDS.items():
    t = summary[subset][det]["truth"]
    w = t["worst_corner_px"]
    bad = [name for name, ok in (
        ("found", t["found"] >= found), ("wrong IDs", t["wrong_ids"] <= wrong),
        ("false positives", t["false_positives"] <= false),
        ("corner median", w["median"] <= med), ("corner p95", w["p95"] <= p95)) if not ok]
    failed += bool(bad)
    print(f"{'FAIL' if bad else 'ok  '} {subset}: found {t['found']}/{t['tags']} (>= {found}), wrong IDs {t['wrong_ids']} (<= {wrong}), "
          f"false positives {t['false_positives']} (<= {false}; raw {t['false_positives_raw']}), "
          f"worst corner {w['median']:.4f} / {w['p95']:.4f} px (<= {med} / {p95})" + (f"  [{', '.join(bad)}]" if bad else ""))
sys.exit(1 if failed else 0)
PY
