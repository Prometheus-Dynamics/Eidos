#!/usr/bin/env python3
"""Score and time the napa-compare runs: one JSON per run and a markdown summary.

    python3 -I score.py RESULTS_DIR INPUTS_DIR [--out summary.json] [--md summary.md]

RESULTS_DIR holds `<input>/<detector>_dets.jsonl` and `<input>/<detector>_rN_ms.csv`
(what `run_group.sh` writes; the headline timing is round r1, every round is kept); INPUTS_DIR holds `<input>/truth.jsonl` for the
inputs that have one (`export_napa_corpus.py`, `prep_real.py`). Inputs without
truth (video) are scored by agreement between detectors. When the recording also has
`eidos_tracked_pB` runs (the tracked detector's band sweep started at band B),
`eidos_tracked` gets `phases`: the median, mean, worst and best sightings and consensus
tags found over every start, band 0 included. The start alone moves the tracked count
(by about 60 sightings on the recording), so the median is the number to quote.

Conventions, applied before any scoring:
- Corners are compared in pixel-centre coordinates (a pixel's centre is integer).
  AprilTag reports the pixel's corner as origin, so its corners get -0.5 px
  (`SHIFT`); the signed mean offset of every detector against truth is printed
  in the JSON (`offset_px`) so the shift is checked, not assumed.
- Corner order: each detection is compared under the best of the 8 rotations
  and reflections of its corners (`order_fixed` counts how often the reported
  order was not the truth's); the worst-corner error is the largest of the four
  corner distances.

Truth matching per frame (NAPA's scorer, plus a location check): a detection
whose id is in the frame's truth and not yet matched, with its centre within one
side of that tag's centre, is found. Any other detection is a wrong id when its
centre lies within half a side of a truth tag of another id, else a false
positive (repeats of a found id included). Inputs whose truth is incomplete may list, per
frame, `partial` tags (on the target but not all four corners in view) and `ignore_ids`
(ids on the target that the truth leaves out): a detection of a partial tag (its id, centre
within one side) or of an ignored id is neither found nor false, and is counted in
`ignored_partial` / `ignored_unlisted`; `false_positives_raw` counts them as false. Real-image labels are a detector's output, not truth: the
same rule gives "label recall" and "detections the labels lack".

Percentiles interpolate at (n - 1) * q, as `scripts/run_percentiles.py` does.
"""

import argparse
import csv
import json
import math
import re
import statistics
from collections import defaultdict
from pathlib import Path

SHIFT = {"at_c300": -0.5, "at_d2": -0.5, "at_d1": -0.5, "at_d2_pose": -0.5}
ORDERS = [[(s + k) % 4 for k in range(4)] for s in range(4)] + [[(s - k) % 4 for k in range(4)] for s in range(4)]


def percentile(values, q):
    ordered = sorted(values)
    if not ordered:
        return None
    position = (len(ordered) - 1) * q
    low = int(position)
    high = min(low + 1, len(ordered) - 1)
    return ordered[low] + (ordered[high] - ordered[low]) * (position - low)


def centre(corners):
    return (sum(p[0] for p in corners) / 4, sum(p[1] for p in corners) / 4)


def side(corners):
    return sum(math.dist(corners[i], corners[(i + 1) % 4]) for i in range(4)) / 4


def corner_error(det, truth):
    best = None
    for order in ORDERS:
        d = [math.dist(det[order[i]], truth[i]) for i in range(4)]
        worst = max(d)
        if best is None or worst < best[0]:
            best = (worst, order, [(det[order[i]][0] - truth[i][0], det[order[i]][1] - truth[i][1]) for i in range(4)])
    return best


def load_jsonl(path):
    with open(path) as f:
        return [json.loads(line) for line in f]


def load_ms(path):
    with open(path, newline="") as f:
        return [float(row["ms"]) for row in csv.DictReader(f)]


def detections(path, shift):
    frames = {}
    for row in load_jsonl(path):
        frames[row["frame"]] = [
            (m["id"], [[x + shift, y + shift] for x, y in m["corners"]]) for m in row["markers"]
        ]
    return frames


def score_truth(truth_rows, dets):
    tags = found = wrong = false = order_fixed = ignored_partial = ignored_unlisted = 0
    errors, dx, dy = [], [], []
    per_scenario = defaultdict(lambda: {"tags": 0, "found": 0, "wrong_ids": 0, "false_positives": 0, "errors": []})
    per_side = defaultdict(lambda: [0, 0])
    missed = []
    scored = 0
    for row in truth_rows:
        if row["frame"] not in dets:
            continue
        scored += 1
        frame_tags = row["tags"]
        sc = per_scenario[row["scenario"]]
        tags += len(frame_tags)
        sc["tags"] += len(frame_tags)
        matched = set()
        by_id = {t["id"]: k for k, t in enumerate(frame_tags)}
        for det_id, corners in dets.get(row["frame"], []):
            c = centre(corners)
            k = by_id.get(det_id)
            if k is not None and k not in matched:
                t = frame_tags[k]
                if math.dist(c, centre(t["corners"])) <= t["side_px"]:
                    matched.add(k)
                    err, order, offsets = corner_error(corners, t["corners"])
                    errors.append(err)
                    sc["errors"].append(err)
                    order_fixed += order != [0, 1, 2, 3]
                    dx.extend(o[0] for o in offsets)
                    dy.extend(o[1] for o in offsets)
                    continue
            # Incomplete truth: a partial tag, or an id on the target the truth leaves out.
            if any(p["id"] == det_id and math.dist(c, centre(p["corners"])) <= p["side_px"] for p in row.get("partial", ())):
                ignored_partial += 1
                continue
            if det_id in row.get("ignore_ids", ()) and det_id not in by_id:
                ignored_unlisted += 1
                continue
            # On a truth tag of another id: a misread. Elsewhere, or a repeat of a found id: false.
            inside = any(
                t["id"] != det_id and math.dist(c, centre(t["corners"])) <= 0.5 * t["side_px"] for t in frame_tags
            )
            if inside:
                wrong += 1
                sc["wrong_ids"] += 1
            else:
                false += 1
                sc["false_positives"] += 1
        found += len(matched)
        sc["found"] += len(matched)
        for k, t in enumerate(frame_tags):
            # The range sweep's nominal size (NAPA's range table); measured side elsewhere.
            bucket = per_side[int(row["details"].get("side_px", round(t["side_px"])))]
            bucket[0] += 1
            bucket[1] += k in matched
            if k not in matched:
                missed.append({"frame": row["frame"], "name": row["name"], "id": t["id"], "side_px": round(t["side_px"], 1)})
    result = {
        "frames": scored,
        "tags": tags,
        "found": found,
        "recall": found / tags if tags else None,
        "wrong_ids": wrong,
        "false_positives": false,
        "false_positives_raw": false + ignored_partial + ignored_unlisted,
        "ignored_partial": ignored_partial,
        "ignored_unlisted": ignored_unlisted,
        "worst_corner_px": {
            "median": percentile(errors, 0.5),
            "p95": percentile(errors, 0.95),
            "max": max(errors) if errors else None,
        },
        "order_fixed": order_fixed,
        "offset_px": {"dx": sum(dx) / len(dx) if dx else None, "dy": sum(dy) / len(dy) if dy else None},
        "per_scenario": {
            name: {
                "tags": v["tags"],
                "found": v["found"],
                "wrong_ids": v["wrong_ids"],
                "false_positives": v["false_positives"],
                "worst_corner_median_px": percentile(v["errors"], 0.5),
                "worst_corner_p95_px": percentile(v["errors"], 0.95),
                "worst_corner_max_px": max(v["errors"]) if v["errors"] else None,
            }
            for name, v in sorted(per_scenario.items())
        },
        "per_side_px": {str(s): {"tags": v[0], "found": v[1]} for s, v in sorted(per_side.items())},
        "missed": missed[:200],
        "_errors": errors,
    }
    sides = sorted(per_side)
    full_from = None
    for s in reversed(sides):
        if per_side[s][1] < per_side[s][0]:
            break
        full_from = s
    result["all_found_from_side_px"] = full_from
    return result


def family(name):
    return name.split("_")[0]


def score_agreement(all_dets, name):
    """Video: sightings, and agreement between detector families.

    Per frame, detections of every detector are grouped into tags (same id, centres
    within half a side). A tag reported by at least two families (Eidos, NAPA,
    AprilTag, OpenCV; any configuration) is a consensus tag. Each detector's
    consensus recall is the share of consensus tags it reports; its unconfirmed
    sightings are those in tags only its own family reports.
    """

    frames = sorted(set().union(*[set(v) for v in all_dets.values()]))
    sightings = unconfirmed = consensus_tags = consensus_found = frames_with = 0
    ids = set()
    for f in frames:
        tags = []  # [id, centre, side, families, detectors]
        for det, frames_dets in all_dets.items():
            for det_id, corners in frames_dets.get(f, []):
                c, sd = centre(corners), side(corners)
                for t in tags:
                    if t[0] == det_id and math.dist(c, t[1]) <= 0.5 * max(sd, t[2]):
                        t[3].add(family(det))
                        t[4].add(det)
                        break
                else:
                    tags.append([det_id, c, sd, {family(det)}, {det}])
        own = all_dets[name].get(f, [])
        sightings += len(own)
        frames_with += bool(own)
        ids.update(d for d, _ in own)
        for t in tags:
            if len(t[3]) >= 2:
                consensus_tags += 1
                consensus_found += name in t[4]
            elif t[3] == {family(name)} and name in t[4]:
                unconfirmed += 1
    return {
        "frames": len(frames),
        "sightings": sightings,
        "frames_with_detection": frames_with,
        "distinct_ids": sorted(ids),
        "consensus_tags": consensus_tags,
        "consensus_found": consensus_found,
        "consensus_missed": consensus_tags - consensus_found,
        "unconfirmed_by_other_families": unconfirmed,
    }


def timing(ms):
    return {
        "frames": len(ms),
        "p50_ms": percentile(ms, 0.5),
        "p99_ms": percentile(ms, 0.99),
        "max_ms": max(ms) if ms else None,
        "mean_ms": sum(ms) / len(ms) if ms else None,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("results", type=Path)
    parser.add_argument("inputs", type=Path)
    parser.add_argument("--out", type=Path)
    parser.add_argument("--timing-results", type=Path, help="take timing from here instead (board runs)")
    args = parser.parse_args()
    summary = {}
    pooled = defaultdict(list)
    for group in sorted(p for p in args.results.iterdir() if p.is_dir() and not p.name.startswith("_")):
        truth_path = args.inputs / group.name / "truth.jsonl"
        if not truth_path.exists():
            truth_path = args.inputs / "napa-corpus" / group.name / "truth.jsonl"
        truth = load_jsonl(truth_path) if truth_path.exists() else None
        # Later rounds' dumps (<det>_rN_dets.jsonl) are only checked against round 1's.
        names = sorted(
            p.name[: -len("_dets.jsonl")]
            for p in group.glob("*_dets.jsonl")
            if not re.search(r"_r[0-9]+_dets\.jsonl$", p.name)
        )
        all_dets = {n: detections(group / f"{n}_dets.jsonl", SHIFT.get(n, 0.0)) for n in names}
        out = {}
        for n in names:
            entry = {}
            tdir = (args.timing_results / group.name) if args.timing_results else group
            rounds = sorted(tdir.glob(f"{n}_r[0-9]*_ms.csv"))
            if rounds:
                entry["timing"] = timing(load_ms(rounds[0]))
                entry["timing_rounds"] = {p.name[len(n) + 1 : -len("_ms.csv")]: timing(load_ms(p)) for p in rounds}
            if truth is not None:
                entry["truth"] = score_truth(truth, all_dets[n])
                errors = entry["truth"].pop("_errors")
                if group.name.startswith("main-"):
                    pooled[n].extend(errors)
            else:
                entry["agreement"] = score_agreement(all_dets, n)
            later = sorted(group.glob(f"{n}_r[0-9]*_dets.jsonl"))
            if later:
                first = (group / f"{n}_dets.jsonl").read_bytes()
                entry["later_rounds_identical"] = all(p.read_bytes() == first for p in later)
            out[n] = entry
        phases = sorted(n for n in names if re.fullmatch(r"eidos_tracked_p[0-9]+", n))
        if phases and "eidos_tracked" in out and "agreement" in out["eidos_tracked"]:
            # eidos_tracked is the sweep's band 0; the other starts are eidos_tracked_pB.
            runs = [out["eidos_tracked"]["agreement"]] + [out[n]["agreement"] for n in phases]
            out["eidos_tracked"]["phases"] = {
                "starts": len(runs),
                **{
                    key: {
                        "median": statistics.median(r[key] for r in runs),
                        "mean": statistics.fmean(r[key] for r in runs),
                        "worst": min(r[key] for r in runs),
                        "best": max(r[key] for r in runs),
                    }
                    for key in ("sightings", "consensus_found")
                },
                "consensus_tags": statistics.median(r["consensus_tags"] for r in runs),
            }
        summary[group.name] = out
        print(f"{group.name}: {', '.join(names)}", flush=True)
    # Worst-corner error over the whole main corpus (all three sizes), per detector.
    summary["_pooled"] = {
        n: {"median": percentile(e, 0.5), "p95": percentile(e, 0.95), "max": max(e) if e else None, "tags_found": len(e)}
        for n, e in pooled.items()
    }
    text = json.dumps(summary, indent=1)
    if args.out:
        args.out.write_text(text + "\n")
    else:
        print(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
