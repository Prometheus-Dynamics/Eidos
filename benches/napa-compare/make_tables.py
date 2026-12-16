#!/usr/bin/env python3
"""Markdown tables for docs/napa-comparison.md from score.py summaries.

    python3 -I make_tables.py CM5_SUMMARY.json [X86_SUMMARY.json]

CM5_SUMMARY scores the board runs (timing and detections from the board);
X86_SUMMARY, when given, adds the full real-image groups (detections only).
"""

import json
import sys

NAMES = {
    "eidos_full": "Eidos, full search (single image)",
    "eidos_search": "Eidos, search (reset each frame)",
    "eidos_tracked": "Eidos, tracked (default stream path)",
    "napa": "NAPA, defaults (min_tag_px 32)",
    "napa_m16": "NAPA, min_tag_px 16",
    "at_c300": "AprilTag 3.4.5, d2, cluster 300 px, 45°",
    "at_d2": "AprilTag 3.4.5, decimate 2",
    "at_d1": "AprilTag 3.4.5, decimate 1",
    "ocv_subpix": "OpenCV 5.0.0 ArUco, subpixel",
}
ORDER = list(NAMES)
RES = ["640x480", "1280x720", "1920x1080"]


def f(v, digits=3):
    return "n/a" if v is None else f"{v:.{digits}f}"


def pct(found, tags):
    return f"{100 * found / tags:.2f}% ({found}/{tags})" if tags else "n/a"


def side_cell(rng):
    if not rng:
        return "n/a"
    v = rng.get("all_found_from_side_px")
    return "never" if v is None else f"{v} px"


def main_table(s):
    lines = [
        "| Detector | p50 / p99 / max ms, 640x480 | 1280x720 | 1920x1080 | Tags found | Wrong IDs | False pos. | Worst corner median / p95 px | All found from (range) |",
        "| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |",
    ]
    for d in ORDER:
        groups = [s.get(f"main-{r}", {}).get(d) for r in RES]
        if not any(groups):
            continue
        cells = []
        for g in groups:
            t = g and g.get("timing")
            cells.append(f"{f(t['p50_ms'])} / {f(t['p99_ms'])} / {f(t['max_ms'])}" if t else "n/a")
        tags = sum(g["truth"]["tags"] for g in groups if g)
        found = sum(g["truth"]["found"] for g in groups if g)
        wrong = sum(g["truth"]["wrong_ids"] for g in groups if g)
        false = sum(g["truth"]["false_positives"] for g in groups if g)
        # Corner median and p95 pooled over every main group (score.py's _pooled); without
        # it, 1280x720's.
        errs = [g["truth"]["worst_corner_px"] for g in groups if g]
        pooled = s.get("_pooled", {}).get(d, {})
        med = pooled.get("median", errs[1]["median"] if len(errs) > 1 else None)
        p95 = pooled.get("p95", errs[1]["p95"] if len(errs) > 1 else None)
        rng = s.get("range-640x480", {}).get(d, {}).get("truth", {})
        lines.append(
            f"| {NAMES[d]} | {cells[0]} | {cells[1]} | {cells[2]} | {pct(found, tags)} | {wrong} | {false} "
            f"| {f(med)} / {f(p95)} | {side_cell(rng)} |"
        )
    return "\n".join(lines)


def scenario_table(s, metric):
    scen = None
    rows = []
    for d in ORDER:
        merged = {}
        for r in RES:
            g = s.get(f"main-{r}", {}).get(d)
            if not g:
                continue
            for name, v in g["truth"]["per_scenario"].items():
                m = merged.setdefault(name, {"tags": 0, "found": 0, "wrong": 0, "false": 0, "med": []})
                m["tags"] += v["tags"]
                m["found"] += v["found"]
                m["wrong"] += v["wrong_ids"]
                m["false"] += v["false_positives"]
                m["med"].append(v["worst_corner_median_px"])
        if not merged:
            continue
        scen = scen or list(merged)
        rows.append((d, merged))
    lines = ["| Scenario | " + " | ".join(NAMES[d] for d, _ in rows) + " |", "| --- |" + " ---: |" * len(rows)]
    for name in scen or []:
        cells = []
        for _, m in rows:
            v = m[name]
            if metric == "found":
                cells.append(f"{v['found']}/{v['tags']}" + (f", {v['wrong'] + v['false']} bad" if v["wrong"] + v["false"] else ""))
            else:
                meds = [x for x in v["med"] if x is not None]
                cells.append("/".join(f(x) for x in v["med"]) if meds else "n/a")
        lines.append(f"| {name} | " + " | ".join(cells) + " |")
    return "\n".join(lines)


def range_table(s):
    g = s.get("range-640x480", {})
    if not g:
        return "(no range results)"
    sides = None
    lines = []
    for d in ORDER:
        if d not in g:
            continue
        per = g[d]["truth"]["per_side_px"]
        sides = sides or sorted(per, key=int)
        lines.append(f"| {NAMES[d]} | " + " | ".join(f"{per[k]['found']}" for k in sides) + " |")
    head = ["| Detector (of 50 per size) | " + " | ".join(f"{k} px" for k in sides) + " |", "| --- |" + " ---: |" * len(sides)]
    return "\n".join(head + lines)


def real_table(s, prefix):
    lines = [
        "| Detector | " + " | ".join(f"{r}: label recall / not in labels" for r in RES) + " |",
        "| --- |" + " ---: |" * len(RES),
    ]
    for d in ORDER:
        cells = []
        for r in RES:
            g = s.get(f"{prefix}{r}", {}).get(d)
            if not g:
                cells.append("n/a")
                continue
            t = g["truth"]
            cells.append(f"{pct(t['found'], t['tags'])} / {t['wrong_ids'] + t['false_positives']}")
        if any(c != "n/a" for c in cells):
            lines.append(f"| {NAMES[d]} | " + " | ".join(cells) + " |")
    return "\n".join(lines)


def timing_table(s, prefix):
    lines = ["| Detector | " + " | ".join(f"{r} p50 / p99 / max ms" for r in RES) + " |", "| --- |" + " ---: |" * len(RES)]
    for d in ORDER:
        cells = []
        for r in RES:
            g = s.get(f"{prefix}{r}", {}).get(d)
            t = g and g.get("timing")
            cells.append(f"{f(t['p50_ms'])} / {f(t['p99_ms'])} / {f(t['max_ms'])}" if t else "n/a")
        if any(c != "n/a" for c in cells):
            lines.append(f"| {NAMES[d]} | " + " | ".join(cells) + " |")
    return "\n".join(lines)


def video_table(s):
    g = s.get("video-1280x800", {})
    lines = [
        "| Detector | p50 / p99 / max ms (r1) | p50 / p99 / max ms (r2) | Sightings | Frames with a tag | Consensus tags found | Sightings no other family has |",
        "| --- | ---: | ---: | ---: | ---: | ---: | ---: |",
    ]
    for d in ORDER:
        if d not in g:
            continue
        rounds = g[d].get("timing_rounds", {})
        cells = [
            f"{f(t['p50_ms'])} / {f(t['p99_ms'])} / {f(t['max_ms'])}" for _, t in sorted(rounds.items())
        ] + ["n/a"] * (2 - len(rounds))
        a = g[d]["agreement"]
        sightings = a["sightings"]
        found = pct(a["consensus_found"], a["consensus_tags"])
        if "phases" in g[d]:
            # The median over the band sweep's starts, with the worst and best.
            p = g[d]["phases"]
            s = p["sightings"]
            sightings = f"{s['median']:g} ({s['worst']}-{s['best']}, {p['starts']} starts)"
            found = pct(p["consensus_found"]["median"], p["consensus_tags"])
        lines.append(
            f"| {NAMES[d]} | {cells[0]} | {cells[1]} | {sightings} | {a['frames_with_detection']} "
            f"| {found} | {a['unconfirmed_by_other_families']} |"
        )
    return "\n".join(lines)


def main() -> int:
    cm5 = json.load(open(sys.argv[1]))
    x86 = json.load(open(sys.argv[2])) if len(sys.argv) > 2 else {}
    print("## Main\n")
    print(main_table(cm5))
    print("\n## Found per scenario (all three sizes)\n")
    print(scenario_table(cm5, "found"))
    print("\n## Worst-corner median per scenario, px (640x480/1280x720/1920x1080)\n")
    print(scenario_table(cm5, "corner"))
    print("\n## Range\n")
    print(range_table(cm5))
    print("\n## Video\n")
    print(video_table(cm5))
    print("\n## Real subset timing (CM5)\n")
    print(timing_table(cm5, "real-sub-"))
    print("\n## Real subset labels (CM5 dumps)\n")
    print(real_table(cm5, "real-sub-"))
    if x86:
        print("\n## Real full set labels (desktop dumps)\n")
        print(real_table(x86, "real-"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
