#!/usr/bin/env python3
"""Markdown table of a `--stage-metrics` CSV (docs/stage-metrics.md).

usage: stage_metrics_table.py METRICS.csv [--scope self|incl] [--by-leaf]
                              [--stream GBPS] [--min-share 0.5] [--title TEXT]

One row per stage path, per frame (the bench's frames: video frames, corpus
images or dense keyframes): wall ms, instructions, IPC, bytes into L1 and L2,
DRAM bytes read and L2 write-backs, the analytic bytes the bench declared,
DRAM GB/s and its share of `--stream` (a `stream_bandwidth` copy GB/s of the
same machine), allocations and allocated bytes. Stages under `--min-share`
percent of the run's wall time (and without analytic bytes) are folded into
one "other" row. Columns the
machine does not count print "-". `--by-leaf` sums the `self` rows of every
path ending in the same stage (`tag.mask` under the full search, the windows
and the coarse pass) into one row.
"""

import argparse
import csv
import sys


def load(path):
    meta, rows = {}, []
    with open(path, newline="") as f:
        lines = []
        for line in f:
            if line.startswith("# "):
                key, _, value = line[2:].strip().partition(" ")
                meta[key] = value
            else:
                lines.append(line)
    for row in csv.DictReader(lines):
        rows.append(row)
    return meta, rows


def human(b):
    for unit, scale in (("GB", 1e9), ("MB", 1e6), ("kB", 1e3)):
        if abs(b) >= scale:
            return f"{b / scale:.2f} {unit}"
    return f"{b:.0f} B"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("csv")
    ap.add_argument("--scope", default="self", choices=["self", "incl"])
    ap.add_argument("--stream", type=float, default=0.0)
    ap.add_argument("--min-share", type=float, default=0.5)
    ap.add_argument("--title", default="")
    ap.add_argument("--by-leaf", action="store_true")
    args = ap.parse_args()
    meta, rows = load(args.csv)
    counted = set(meta.get("counted", "").split())
    frames = max(int(meta.get("frames", "1")), 1)
    rows = [r for r in rows if r["scope"] == args.scope]
    if args.by_leaf:
        merged = {}
        for r in rows:
            leaf = r["stage"].rsplit("/", 1)[-1]
            m = merged.setdefault(leaf, {"stage": leaf, "scope": r["scope"]})
            for k, v in r.items():
                if k not in ("stage", "scope"):
                    m[k] = float(m.get(k, 0.0)) + float(v or 0)
        rows = list(merged.values())
    total_ns = sum(float(r["wall_ns"]) for r in load(args.csv)[1] if r["scope"] == "self")
    total_ns = max(total_ns, 1.0)

    def num(r, k):
        v = r.get(k)
        return float(v) if v not in (None, "") else 0.0

    keep, other = [], None
    for r in rows:
        share = 100.0 * num(r, "wall_ns") / total_ns
        declared = num(r, "needed_read_bytes") + num(r, "needed_written_bytes")
        if args.scope == "self" and share < args.min_share and not declared:
            if other is None:
                other = {k: 0.0 for k in r if k not in ("stage", "scope")}
                other["stage"] = "(stages under %.1f%% of the run)" % args.min_share
                other["scope"] = args.scope
            for k in other:
                if k not in ("stage", "scope"):
                    other[k] += num(r, k)
            continue
        keep.append(r)
    if other is not None:
        keep.append(other)

    if args.title:
        print(f"**{args.title}** ({meta.get('arch', '?')}, {frames} frames, {args.scope})\n")
    has = lambda m: m in counted
    cols = ["stage", "ms", "share", "instr", "IPC", "L1 fill"]
    if has("l2_fill_lines"):
        cols.append("L2 fill")
    cols += ["DRAM rd"]
    if has("l2_wb_lines"):
        cols.append("L2 wb")
    cols += ["needed rd / wr", "DRAM GB/s"]
    if args.stream > 0:
        cols.append("of stream")
    cols += ["allocs", "alloc B"]
    print("| " + " | ".join(cols) + " |")
    print("| " + " | ".join(["---"] + ["---:"] * (len(cols) - 1)) + " |")
    for r in keep:
        f = lambda k: num(r, k) / frames
        ns = num(r, "wall_ns")
        cyc, ins = num(r, "cycles"), num(r, "instructions")
        dram = (num(r, "dram_read_lines") + num(r, "l2_wb_lines")) * 64.0
        gbs = dram / ns if ns > 0 else 0.0
        need_r, need_w = f("needed_read_bytes"), f("needed_written_bytes")
        cells = [
            r["stage"],
            f"{ns / 1e6 / frames:.4f}",
            f"{100.0 * ns / total_ns:.1f}%",
            f"{ins / frames:,.0f}",
            f"{ins / cyc:.2f}" if cyc > 0 else "-",
            human(f("l1d_fill_lines") * 64) if has("l1d_fill_lines") else "-",
        ]
        if has("l2_fill_lines"):
            cells.append(human(f("l2_fill_lines") * 64))
        cells.append(human(f("dram_read_lines") * 64) if has("dram_read_lines") else "-")
        if has("l2_wb_lines"):
            cells.append(human(f("l2_wb_lines") * 64))
        cells.append(f"{human(need_r)} / {human(need_w)}" if need_r or need_w else "-")
        cells.append(f"{gbs:.2f}" if has("dram_read_lines") else "-")
        if args.stream > 0:
            cells.append(f"{100.0 * gbs / args.stream:.0f}%" if has("dram_read_lines") else "-")
        cells += [f"{f('allocs'):.1f}", human(f("alloc_bytes"))]
        print("| " + " | ".join(cells) + " |")
    pair = meta.get("probe_pair", "")
    if pair:
        print(f"\nOne probe enter/leave pair: {pair}.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
