#!/usr/bin/env python3
"""Cheap dark-ROI selector diagnostic.

This is not a detector. It tests whether a coarse tile/ring contrast signal can
rank dark missing-tag regions after suppressing already accepted detections.
The selector uses image pixels and final detection corners only; it does not use
filenames, expected IDs, board layout, or neighboring-tag prediction.
"""

from __future__ import annotations

import argparse
import csv
from dataclasses import dataclass
from pathlib import Path


@dataclass(frozen=True)
class Rect:
    x: int
    y: int
    w: int
    h: int

    @property
    def x1(self) -> int:
        return self.x + self.w

    @property
    def y1(self) -> int:
        return self.y + self.h

    @property
    def area(self) -> int:
        return max(0, self.w) * max(0, self.h)

    def overlap_area(self, other: "Rect") -> int:
        x0 = max(self.x, other.x)
        y0 = max(self.y, other.y)
        x1 = min(self.x1, other.x1)
        y1 = min(self.y1, other.y1)
        return max(0, x1 - x0) * max(0, y1 - y0)

    def overlap_frac_min(self, other: "Rect") -> float:
        inter = self.overlap_area(other)
        denom = max(1, min(self.area, other.area))
        return inter / denom


def read_pgm(path: Path) -> tuple[int, int, bytes]:
    with path.open("rb") as f:
        magic = f.readline().strip()
        if magic != b"P5":
            raise ValueError(f"{path} is not binary PGM")
        line = f.readline()
        while line.startswith(b"#"):
            line = f.readline()
        width, height = map(int, line.split())
        max_value = int(f.readline())
        if max_value != 255:
            raise ValueError(f"{path} has unsupported max value {max_value}")
        data = f.read()
    if len(data) != width * height:
        raise ValueError(f"{path} has {len(data)} bytes, expected {width * height}")
    return width, height, data


def parse_detection_bboxes(path: Path) -> list[Rect]:
    if not path.exists():
        return []
    with path.open(newline="") as f:
        rows = list(csv.DictReader(f))
    if not rows:
        return []
    corners_csv = rows[0].get("corners", "")
    rects: list[Rect] = []
    for quad in corners_csv.split(";"):
        points = []
        for item in quad.split("|"):
            if ":" not in item:
                continue
            x, y = item.split(":", 1)
            points.append((float(x), float(y)))
        if len(points) != 4:
            continue
        min_x = int(min(x for x, _ in points))
        max_x = int(max(x for x, _ in points))
        min_y = int(min(y for _, y in points))
        max_y = int(max(y for _, y in points))
        rects.append(Rect(min_x, min_y, max(1, max_x - min_x + 1), max(1, max_y - min_y + 1)))
    return rects


def tile_means(width: int, height: int, data: bytes, tile: int) -> tuple[int, int, list[float]]:
    cols = (width + tile - 1) // tile
    rows = (height + tile - 1) // tile
    means = [0.0] * (cols * rows)
    for ty in range(rows):
        y0 = ty * tile
        y1 = min(height, y0 + tile)
        for tx in range(cols):
            x0 = tx * tile
            x1 = min(width, x0 + tile)
            total = 0
            count = 0
            for y in range(y0, y1):
                row = data[y * width + x0 : y * width + x1]
                total += sum(row)
                count += len(row)
            means[ty * cols + tx] = total / max(1, count)
    return cols, rows, means


def suppress_tiles(
    width: int,
    height: int,
    tile: int,
    cols: int,
    rows: int,
    detections: list[Rect],
    pad: int,
) -> list[bool]:
    suppressed = [False] * (cols * rows)
    for rect in detections:
        x0 = max(0, rect.x - pad)
        y0 = max(0, rect.y - pad)
        x1 = min(width, rect.x1 + pad)
        y1 = min(height, rect.y1 + pad)
        tx0 = max(0, x0 // tile)
        ty0 = max(0, y0 // tile)
        tx1 = min(cols - 1, max(0, (x1 - 1) // tile))
        ty1 = min(rows - 1, max(0, (y1 - 1) // tile))
        for ty in range(ty0, ty1 + 1):
            for tx in range(tx0, tx1 + 1):
                suppressed[ty * cols + tx] = True
    return suppressed


def rect_mean(means: list[float], cols: int, rows: int, x0: int, y0: int, x1: int, y1: int) -> float:
    x0 = max(0, min(cols, x0))
    y0 = max(0, min(rows, y0))
    x1 = max(0, min(cols, x1))
    y1 = max(0, min(rows, y1))
    total = 0.0
    count = 0
    for ty in range(y0, y1):
        for tx in range(x0, x1):
            total += means[ty * cols + tx]
            count += 1
    return total / max(1, count)


def score_candidates(
    width: int,
    height: int,
    tile: int,
    cols: int,
    rows: int,
    means: list[float],
    suppressed: list[bool],
    inner: int,
    ring: int,
    threshold: float,
    pad: int,
) -> list[tuple[float, Rect, float, float]]:
    out: list[tuple[float, Rect, float, float]] = []
    radius = inner // 2
    for cy in range(radius, rows - radius):
        for cx in range(radius, cols - radius):
            if suppressed[cy * cols + cx]:
                continue
            ix0 = cx - radius
            iy0 = cy - radius
            ix1 = ix0 + inner
            iy1 = iy0 + inner
            suppressed_count = 0
            for ty in range(iy0, iy1):
                for tx in range(ix0, ix1):
                    if suppressed[ty * cols + tx]:
                        suppressed_count += 1
            if suppressed_count:
                continue
            inner_mean = rect_mean(means, cols, rows, ix0, iy0, ix1, iy1)
            outer_mean = rect_mean(
                means,
                cols,
                rows,
                ix0 - ring,
                iy0 - ring,
                ix1 + ring,
                iy1 + ring,
            )
            contrast = outer_mean - inner_mean
            if contrast < threshold:
                continue
            x = max(0, ix0 * tile - pad)
            y = max(0, iy0 * tile - pad)
            x1 = min(width, ix1 * tile + pad)
            y1 = min(height, iy1 * tile + pad)
            rect = Rect(x, y, x1 - x, y1 - y)
            score = contrast * rect.area
            out.append((score, rect, contrast, inner_mean))
    out.sort(key=lambda item: item[0], reverse=True)
    return out


def merge_top(candidates: list[tuple[float, Rect, float, float]], max_rois: int, overlap: float) -> list[tuple[float, Rect, float, float]]:
    selected: list[tuple[float, Rect, float, float]] = []
    for candidate in candidates:
        _, rect, _, _ = candidate
        if any(rect.overlap_frac_min(existing) >= overlap for _, existing, _, _ in selected):
            continue
        selected.append(candidate)
        if len(selected) >= max_rois:
            break
    return selected


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--case-dir", type=Path, default=Path("testing/aruco16h5_webcam_cases"))
    ap.add_argument("--det-dir", type=Path, required=True)
    ap.add_argument("--labels", required=True)
    ap.add_argument("--tile", type=int, default=8)
    ap.add_argument("--inner", type=int, default=13)
    ap.add_argument("--ring", type=int, default=4)
    ap.add_argument("--threshold", type=float, default=6.0)
    ap.add_argument("--pad", type=int, default=12)
    ap.add_argument("--suppress-pad", type=int, default=12)
    ap.add_argument("--max-rois", type=int, default=3)
    ap.add_argument("--merge-overlap", type=float, default=0.35)
    ap.add_argument(
        "--rank-mode",
        choices=[
            "score",
            "contrast-edge",
            "contrast-edge-dark",
            "score-edge",
            "score-edge-near",
        ],
        default="score",
    )
    args = ap.parse_args()

    cap010_expected = Rect(704, 376, 104, 104)
    print(
        "label,width,height,candidates,selected,selected_area,top_score,top_contrast,top_inner,top_roi,cap010_expected_hit,cap010_target_rank,cap010_target_best,selected_rois,selected_features"
    )
    for label in args.labels.split(","):
        pgm = args.case_dir / f"{label}.pgm"
        width, height, data = read_pgm(pgm)
        detections = parse_detection_bboxes(args.det_dir / f"{label}_detections.csv")
        cols, rows, means = tile_means(width, height, data, args.tile)
        suppressed = suppress_tiles(
            width, height, args.tile, cols, rows, detections, args.suppress_pad
        )
        candidates = score_candidates(
            width,
            height,
            args.tile,
            cols,
            rows,
            means,
            suppressed,
            args.inner,
            args.ring,
            args.threshold,
            args.pad,
        )
        candidates.sort(
            key=lambda item: rank_value(
                args.rank_mode, width, height, detections, item[0], item[1], item[2], item[3]
            ),
            reverse=True,
        )
        selected = merge_top(candidates, args.max_rois, args.merge_overlap)
        selected_area = sum(rect.area for _, rect, _, _ in selected)
        top = selected[0] if selected else (0.0, Rect(0, 0, 0, 0), 0.0, 0.0)
        hit = ""
        target_rank = ""
        target_best = ""
        if label == "cap010":
            hit = str(
                any(rect.overlap_frac_min(cap010_expected) >= 0.50 for _, rect, _, _ in selected)
            ).lower()
            for rank, (score, rect, contrast, inner_mean) in enumerate(candidates, start=1):
                if rect.overlap_frac_min(cap010_expected) >= 0.50:
                    target_rank = str(rank)
                    target_best = (
                        f"{rect.x}:{rect.y}:{rect.w}:{rect.h}:"
                        f"s{score:.1f}:c{contrast:.1f}:i{inner_mean:.1f}"
                    )
                    break
        rois = ";".join(
            f"{rect.x}:{rect.y}:{rect.w}:{rect.h}:c{contrast:.1f}:i{inner_mean:.1f}"
            for _, rect, contrast, inner_mean in selected
        )
        features = ";".join(
            candidate_features(width, height, detections, score, rect, contrast, inner_mean)
            for score, rect, contrast, inner_mean in selected
        )
        print(
            f"{label},{width},{height},{len(candidates)},{len(selected)},{selected_area},"
            f"{top[0]:.1f},{top[2]:.2f},{top[3]:.2f},"
            f"{top[1].x}:{top[1].y}:{top[1].w}:{top[1].h},{hit},{target_rank},{target_best},{rois},{features}"
        )
    return 0


def candidate_features(
    width: int,
    height: int,
    detections: list[Rect],
    score: float,
    rect: Rect,
    contrast: float,
    inner_mean: float,
) -> str:
    center_x = rect.x + rect.w / 2.0
    center_y = rect.y + rect.h / 2.0
    edge = min(center_x, center_y, width - center_x, height - center_y)
    nearest = min(
        (
            abs(center_x - (det.x + det.w / 2.0)) + abs(center_y - (det.y + det.h / 2.0))
            for det in detections
        ),
        default=99999.0,
    )
    max_overlap = max((rect.overlap_frac_min(det) for det in detections), default=0.0)
    density = score / max(1, rect.area)
    return (
        f"{rect.x}:{rect.y}:{rect.w}:{rect.h}:"
        f"score={score:.1f}:contrast={contrast:.1f}:inner={inner_mean:.1f}:"
        f"density={density:.2f}:edge={edge:.1f}:nearest={nearest:.1f}:overlap={max_overlap:.2f}"
    )


def rank_value(
    mode: str,
    width: int,
    height: int,
    detections: list[Rect],
    score: float,
    rect: Rect,
    contrast: float,
    inner_mean: float,
) -> float:
    center_x = rect.x + rect.w / 2.0
    center_y = rect.y + rect.h / 2.0
    edge = min(center_x, center_y, width - center_x, height - center_y)
    nearest = min(
        (
            abs(center_x - (det.x + det.w / 2.0)) + abs(center_y - (det.y + det.h / 2.0))
            for det in detections
        ),
        default=99999.0,
    )
    if mode == "contrast-edge":
        return contrast * edge
    if mode == "contrast-edge-dark":
        return contrast * edge / (1.0 + inner_mean)
    if mode == "score-edge":
        return score * edge
    if mode == "score-edge-near":
        return score * edge / (1.0 + nearest)
    return score


if __name__ == "__main__":
    raise SystemExit(main())
