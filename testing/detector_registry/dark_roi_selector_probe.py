#!/usr/bin/env python3
"""Probe dark local-contrast ROI selectors for remaining no-quad failures.

Diagnostic only. This script does not use filenames, board layout, expected IDs,
or neighboring tags to choose regions. Optional suppression uses only already
accepted detection polygons from the current detector output to avoid redoing
work in solved regions.
"""

from __future__ import annotations

import argparse
import csv
from dataclasses import dataclass
from pathlib import Path

import cv2
import numpy as np


@dataclass
class Roi:
    x: int
    y: int
    w: int
    h: int
    area: int
    response_sum: int
    response_max: int
    fill: float
    aspect: float
    score: float
    suppressed: bool = False

    def spec(self) -> str:
        return f"{self.x}:{self.y}:{self.w}:{self.h}"

    @property
    def roi_area(self) -> int:
        return self.w * self.h


def parse_manifest(path: Path) -> list[dict[str, str]]:
    with path.open(newline="") as f:
        rows = list(csv.DictReader(f))
    normalized = []
    for row in rows:
        if "label" in row:
            normalized.append(row)
            continue
        if "id" in row and "resolution" in row and "raw_gray" in row:
            width, height = row["resolution"].split("x", 1)
            normalized.append(
                {
                    "label": row["id"],
                    "width": width,
                    "height": height,
                    "raw": row["raw_gray"],
                }
            )
            continue
        raise RuntimeError(f"unsupported manifest schema in {path}: {sorted(row.keys())}")
    return normalized


def parse_detection_polys(path: Path) -> list[np.ndarray]:
    if not path.exists():
        return []
    with path.open(newline="") as f:
        rows = list(csv.DictReader(f))
    if not rows:
        return []
    corners = rows[0].get("corners", "")
    polys = []
    for item in corners.split(";"):
        pts = []
        for pair in item.split("|"):
            if ":" not in pair:
                continue
            x, y = pair.split(":", 1)
            pts.append((int(round(float(x))), int(round(float(y)))))
        if len(pts) == 4:
            polys.append(np.array(pts, dtype=np.int32))
    return polys


def make_solved_mask(width: int, height: int, polys: list[np.ndarray], pad: int) -> np.ndarray:
    mask = np.zeros((height, width), dtype=np.uint8)
    for poly in polys:
        cv2.fillConvexPoly(mask, poly, 255)
    if pad > 0 and polys:
        k = 2 * pad + 1
        mask = cv2.dilate(mask, cv2.getStructuringElement(cv2.MORPH_RECT, (k, k)))
    return mask


def select_rois(
    image: np.ndarray,
    *,
    scale: int,
    kernel: int,
    threshold: int,
    pad: int,
    max_rois: int,
    min_area: int,
    max_area: int,
    max_roi_area: int,
    score_mode: str,
    solved_mask: np.ndarray | None,
    suppress_overlap: float,
) -> list[Roi]:
    small_w = max(1, image.shape[1] // scale)
    small_h = max(1, image.shape[0] // scale)
    small = cv2.resize(image, (small_w, small_h), interpolation=cv2.INTER_AREA)
    k = max(3, kernel | 1)
    close = cv2.morphologyEx(
        small, cv2.MORPH_CLOSE, cv2.getStructuringElement(cv2.MORPH_RECT, (k, k))
    )
    response = cv2.subtract(close, small)
    _, binary = cv2.threshold(response, threshold, 255, cv2.THRESH_BINARY)
    num, labels, stats, _ = cv2.connectedComponentsWithStats(binary, 8)

    rois: list[Roi] = []
    solved_small = None
    if solved_mask is not None:
        solved_small = cv2.resize(solved_mask, (small_w, small_h), interpolation=cv2.INTER_NEAREST)

    for label in range(1, num):
        x, y, w, h, area = [int(v) for v in stats[label]]
        if area < min_area or area > max_area:
            continue
        component = labels[y : y + h, x : x + w] == label
        component_response = response[y : y + h, x : x + w][component]
        if component_response.size == 0:
            continue
        rx = max(0, x * scale - pad)
        ry = max(0, y * scale - pad)
        rw = min(image.shape[1], (x + w) * scale + pad) - rx
        rh = min(image.shape[0], (y + h) * scale + pad) - ry
        roi_area = rw * rh
        if roi_area > max_roi_area:
            continue
        fill = area / float(max(1, w * h))
        aspect = max(w / float(max(1, h)), h / float(max(1, w)))
        response_sum = int(component_response.sum())
        response_max = int(component_response.max())
        shape_penalty = max(1.0, aspect) * max(0.35, min(1.0, fill))
        if score_mode == "sum":
            score = float(response_sum)
        elif score_mode == "mean":
            score = float(response_sum) / float(area)
        elif score_mode == "compact":
            score = float(response_sum) / shape_penalty
        elif score_mode == "weak-dark":
            score = (float(response_sum) / float(area)) * min(1.0, area / 140.0)
        else:
            raise ValueError(score_mode)

        suppressed = False
        if solved_small is not None:
            solved = solved_small[y : y + h, x : x + w][component]
            overlap = float(np.count_nonzero(solved)) / float(area)
            suppressed = overlap >= suppress_overlap

        rois.append(
            Roi(
                x=rx,
                y=ry,
                w=rw,
                h=rh,
                area=area,
                response_sum=response_sum,
                response_max=response_max,
                fill=fill,
                aspect=aspect,
                score=score,
                suppressed=suppressed,
            )
        )

    rois.sort(key=lambda r: r.score, reverse=True)
    kept = [r for r in rois if not r.suppressed]
    return kept[:max_rois]


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--manifest", required=True, type=Path)
    ap.add_argument("--raw-dir", required=True, type=Path)
    ap.add_argument("--det-dir", type=Path)
    ap.add_argument("--labels", required=True)
    ap.add_argument("--out", required=True, type=Path)
    ap.add_argument("--scale", type=int, default=4)
    ap.add_argument("--kernel", type=int, default=7)
    ap.add_argument("--threshold", type=int, default=4)
    ap.add_argument("--pad", type=int, default=16)
    ap.add_argument("--max-rois", type=int, default=6)
    ap.add_argument("--min-area", type=int, default=8)
    ap.add_argument("--max-area", type=int, default=6000)
    ap.add_argument("--max-roi-area", type=int, default=250000)
    ap.add_argument("--score-mode", choices=["sum", "mean", "compact", "weak-dark"], default="compact")
    ap.add_argument("--suppress-solved", action="store_true")
    ap.add_argument("--suppress-pad", type=int, default=12)
    ap.add_argument("--suppress-overlap", type=float, default=0.35)
    args = ap.parse_args()

    wanted = set(args.labels.split(","))
    rows = [r for r in parse_manifest(args.manifest) if r["label"] in wanted]

    args.out.parent.mkdir(parents=True, exist_ok=True)
    with args.out.open("w", newline="") as f:
        writer = csv.writer(f)
        writer.writerow(
            [
                "label",
                "width",
                "height",
                "raw",
                "roi_count",
                "roi_area",
                "score_mode",
                "suppress_solved",
                "rois",
                "scores",
            ]
        )
        for row in rows:
            width = int(row["width"])
            height = int(row["height"])
            raw_name = row["raw"]
            raw_path = args.raw_dir / raw_name
            data = np.fromfile(raw_path, dtype=np.uint8)
            if data.size != width * height:
                raise RuntimeError(f"{raw_path}: got {data.size}, expected {width * height}")
            image = data.reshape((height, width))
            solved_mask = None
            if args.suppress_solved:
                if args.det_dir is None:
                    raise RuntimeError("--suppress-solved requires --det-dir")
                polys = parse_detection_polys(args.det_dir / f"{row['label']}_det.csv")
                solved_mask = make_solved_mask(width, height, polys, args.suppress_pad)
            rois = select_rois(
                image,
                scale=args.scale,
                kernel=args.kernel,
                threshold=args.threshold,
                pad=args.pad,
                max_rois=args.max_rois,
                min_area=args.min_area,
                max_area=args.max_area,
                max_roi_area=args.max_roi_area,
                score_mode=args.score_mode,
                solved_mask=solved_mask,
                suppress_overlap=args.suppress_overlap,
            )
            writer.writerow(
                [
                    row["label"],
                    width,
                    height,
                    raw_name,
                    len(rois),
                    sum(r.roi_area for r in rois),
                    args.score_mode,
                    int(args.suppress_solved),
                    ";".join(r.spec() for r in rois),
                    ";".join(f"{r.score:.1f}" for r in rois),
                ]
            )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
