#!/usr/bin/env python3
"""Group decoded candidate quads by spatial overlap for duplicate diagnostics.

Diagnostic only. This reads detector source CSVs and reports where multiple
decoded candidates compete for the same image region. It does not use filenames,
expected IDs, board layout, or neighboring tags to select detections.
"""

from __future__ import annotations

import argparse
import csv
from dataclasses import dataclass
from pathlib import Path


@dataclass
class Candidate:
    label: str
    stage: str
    source: str
    id: int
    rotation: int
    hamming: int
    grid_score: float
    area: float
    center_x: float
    center_y: float
    side_ratio: float
    angle_error: float
    bbox: tuple[float, float, float, float]
    corners: str


def parse_float(value: str) -> float:
    try:
        return float(value)
    except ValueError:
        return float("nan")


def parse_candidates(label: str, path: Path, stage: str) -> list[Candidate]:
    candidates: list[Candidate] = []
    with path.open(newline="") as f:
        for row in csv.DictReader(f):
            if row.get("stage") != stage:
                continue
            x = parse_float(row["bbox_x"])
            y = parse_float(row["bbox_y"])
            w = parse_float(row["bbox_width"])
            h = parse_float(row["bbox_height"])
            candidates.append(
                Candidate(
                    label=label,
                    stage=row["stage"],
                    source=row["source"],
                    id=int(row["id"]),
                    rotation=int(row["rotation"]),
                    hamming=int(row["hamming"]),
                    grid_score=parse_float(row["grid_score"]),
                    area=parse_float(row["area"]),
                    center_x=parse_float(row["center_x"]),
                    center_y=parse_float(row["center_y"]),
                    side_ratio=parse_float(row["side_ratio"]),
                    angle_error=parse_float(row["max_angle_error_deg"]),
                    bbox=(x, y, x + w, y + h),
                    corners=row["corners"],
                )
            )
    return candidates


def overlap(a: Candidate, b: Candidate) -> float:
    ax0, ay0, ax1, ay1 = a.bbox
    bx0, by0, bx1, by1 = b.bbox
    ix0 = max(ax0, bx0)
    iy0 = max(ay0, by0)
    ix1 = min(ax1, bx1)
    iy1 = min(ay1, by1)
    iw = max(0.0, ix1 - ix0)
    ih = max(0.0, iy1 - iy0)
    inter = iw * ih
    if inter <= 0.0:
        return 0.0
    area_a = max(1.0, (ax1 - ax0) * (ay1 - ay0))
    area_b = max(1.0, (bx1 - bx0) * (by1 - by0))
    return inter / min(area_a, area_b)


def quality(candidate: Candidate) -> float:
    # A diagnostic ranking only. It rewards bit contrast and penalizes visibly
    # distorted quads without using expected IDs or layout.
    return (
        candidate.grid_score
        - 2.5 * max(0.0, candidate.side_ratio - 1.0)
        - 1.5 * candidate.angle_error
        - 20.0 * candidate.hamming
    )


def groups(candidates: list[Candidate], min_overlap: float) -> list[list[Candidate]]:
    parent = list(range(len(candidates)))

    def find(index: int) -> int:
        while parent[index] != index:
            parent[index] = parent[parent[index]]
            index = parent[index]
        return index

    def union(a: int, b: int) -> None:
        ra = find(a)
        rb = find(b)
        if ra != rb:
            parent[rb] = ra

    for i, a in enumerate(candidates):
        for j in range(i + 1, len(candidates)):
            if overlap(a, candidates[j]) >= min_overlap:
                union(i, j)

    by_root: dict[int, list[Candidate]] = {}
    for index, candidate in enumerate(candidates):
        by_root.setdefault(find(index), []).append(candidate)
    return [items for items in by_root.values() if len(items) > 1]


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--source-dir", required=True, type=Path)
    ap.add_argument("--labels", required=True)
    ap.add_argument("--stage", default="full")
    ap.add_argument("--min-overlap", type=float, default=0.45)
    args = ap.parse_args()

    print(
        "label,group_index,size,ids,best_id,best_quality,best_grid,best_side_ratio,best_angle,items"
    )
    for label in args.labels.split(","):
        path = args.source_dir / f"{label}_source.csv"
        candidates = parse_candidates(label, path, args.stage)
        for group_index, group in enumerate(groups(candidates, args.min_overlap)):
            ids = [candidate.id for candidate in group]
            if len(set(ids)) == len(ids):
                continue
            best = max(group, key=quality)
            item_text = ";".join(
                f"{c.id}@{c.center_x:.1f}:{c.center_y:.1f}:q{quality(c):.1f}:g{c.grid_score:.1f}:sr{c.side_ratio:.2f}:ang{c.angle_error:.1f}"
                for c in sorted(group, key=quality, reverse=True)
            )
            print(
                f"{label},{group_index},{len(group)},{';'.join(map(str, ids))},"
                f"{best.id},{quality(best):.1f},{best.grid_score:.1f},"
                f"{best.side_ratio:.2f},{best.angle_error:.1f},{item_text}"
            )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
