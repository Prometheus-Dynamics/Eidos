#!/bin/sh
# The generated-stills detector gate: renders Eidos's own still corpus (tag_still_corpus,
# exact corner truth) when it is missing, runs the detectors on it and scores them.
#
#   gate_stills.sh BIN_DIR WORK_DIR [DETECTORS]
#
# BIN_DIR holds tag_still_corpus and tag_compare_bench (cargo build --release -p eidos-benches
# --features graph,simd,x86 --bin tag_still_corpus --bin tag_compare_bench), plus build.sh's
# NAPA, AprilTag and OpenCV runners for those detectors. DETECTORS is run_group.sh's list
# [eidos_full]; routine runs add napa napa_m16 at most, and AprilTag and OpenCV need
# NAPA_COMPARE_REFS=1 (the final check). Writes WORK_DIR/inputs/eidos-gate/{gate-1280x720,gate-small-1280x720} (the
# render is deterministic: SHA256SUMS in docs/napa-comparison.md, "Generated stills gate"),
# WORK_DIR/results/gate/<group>/<det>_dets.jsonl and WORK_DIR/results/gate.json, and prints
# found, wrong IDs, false positives and the worst-corner median / p95 per scenario.
# Accuracy only: the timing in these runs is not published. Set CPUS to a taskset list.
set -eu
BIN=$1; W=$2; DETS=${3:-eidos_full}
HERE=$(cd "$(dirname "$0")" && pwd)
IN=$W/inputs/eidos-gate
OUT=$W/results/gate
PIN=${CPUS:+taskset -c $CPUS}
[ -f "$IN/gate-1280x720/truth.jsonl" ] || $PIN "$BIN/tag_still_corpus" --out "$IN/gate-1280x720" \
    --scenarios clean,steep,steep-small,blur,motion-blur,overexposed,underexposed,noise,distortion
[ -f "$IN/gate-small-1280x720/truth.jsonl" ] || $PIN "$BIN/tag_still_corpus" --out "$IN/gate-small-1280x720" \
    --scenarios small
for g in gate-1280x720 gate-small-1280x720; do
    PIN="$PIN" sh "$HERE/run_group.sh" "$BIN" "$IN/$g/frames.raw" 1280 720 "$OUT/$g" "$DETS" 0 r1
done
python3 -I "$HERE/score.py" "$OUT" "$IN" --out "$W/results/gate.json" > /dev/null
python3 -I - "$W/results/gate.json" <<'EOF'
import json, sys
summary = json.load(open(sys.argv[1]))
for group in ("gate-1280x720", "gate-small-1280x720"):
    for name, entry in summary[group].items():
        t = entry["truth"]
        w = t["worst_corner_px"]
        line = f"{group} {name}: found {t['found']}/{t['tags']}, wrong IDs {t['wrong_ids']}, false positives {t['false_positives']}, worst corner median {w['median']:.3f} p95 {w['p95']:.3f} px"
        if group == "gate-small-1280x720":
            line += f", all found from {t['all_found_from_side_px']} px"
        print(line)
        if group == "gate-1280x720":
            for scenario, s in t["per_scenario"].items():
                med, p95 = s["worst_corner_median_px"], s["worst_corner_p95_px"]
                corners = f"{med:.3f} / {p95:.3f}" if med is not None else "n/a"
                print(f"  {scenario}: {s['found']}/{s['tags']}, wrong {s['wrong_ids']}, false {s['false_positives']}, corners {corners}")
        else:
            print("  per side: " + " ".join(f"{k}:{v['found']}/{v['tags']}" for k, v in t["per_side_px"].items()))
EOF
