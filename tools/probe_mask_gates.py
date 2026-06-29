#!/usr/bin/env python3
import argparse
import csv
from pathlib import Path

import cv2
import numpy as np


ORDER = (
    [f"j{i}" for i in range(1, 6)]
    + [f"c{i}" for i in range(1, 10)]
    + [f"n{i}" for i in range(1, 26)]
    + [f"m{i}" for i in range(1, 9)]
    + [f"g5-cap{i:03d}" for i in range(1, 10)]
    + [f"cap{i:03d}" for i in range(1, 23)]
)


def image_path(root, label):
    for ext in (".pgm", ".jpg", ".png"):
        p = root / f"{label}{ext}"
        if p.exists():
            return p
    return None


def load_gray(path):
    img = cv2.imread(str(path), cv2.IMREAD_GRAYSCALE)
    if img is None:
        raise RuntimeError(f"failed to read {path}")
    return img


def variants():
    out = []
    for cell_w, cell_h in [(8, 8), (16, 8), (16, 16), (32, 8)]:
        for halo in [0, 1]:
            for min_range in [6, 8, 10, 12, 14, 18]:
                out.append((f"range{min_range}_{cell_w}x{cell_h}_h{halo}", cell_w, cell_h, halo, "range", min_range, 0, 0, 0))
            for min_range, delta, mindark, minbright in [
                (8, 5, 1, 1),
                (10, 5, 1, 1),
                (10, 5, 2, 2),
                (12, 6, 2, 2),
                (14, 8, 2, 2),
                (16, 8, 2, 2),
            ]:
                out.append((f"mixed_r{min_range}_d{delta}_m{mindark}{minbright}_{cell_w}x{cell_h}_h{halo}", cell_w, cell_h, halo, "mixed", min_range, delta, mindark, minbright))
            for min_delta in [8, 10, 12, 16, 20, 24]:
                out.append((f"transition{min_delta}_{cell_w}x{cell_h}_h{halo}", cell_w, cell_h, halo, "transition", min_delta, 0, 0, 0))
    return out


def halo(mask, radius):
    if radius <= 0:
        return mask
    k = np.ones((radius * 2 + 1, radius * 2 + 1), np.uint8)
    return cv2.dilate(mask.astype(np.uint8), k, iterations=1).astype(bool)


def cell_stats(gray, cell_w, cell_h):
    h, w = gray.shape
    cells_x = (w + cell_w - 1) // cell_w
    cells_y = (h + cell_h - 1) // cell_h
    ranges = np.zeros((cells_y, cells_x), np.uint8)
    dark5 = np.zeros((cells_y, cells_x), np.uint16)
    bright5 = np.zeros((cells_y, cells_x), np.uint16)
    dark8 = np.zeros((cells_y, cells_x), np.uint16)
    bright8 = np.zeros((cells_y, cells_x), np.uint16)
    transitions = np.zeros((cells_y, cells_x), np.uint8)
    for cy in range(cells_y):
        y0 = cy * cell_h
        y1 = min(h, y0 + cell_h)
        for cx in range(cells_x):
            x0 = cx * cell_w
            x1 = min(w, x0 + cell_w)
            block = gray[y0:y1, x0:x1]
            if block.size == 0:
                continue
            mn = int(block.min())
            mx = int(block.max())
            mean = int(block.mean())
            ranges[cy, cx] = mx - mn
            dark5[cy, cx] = int((block + 5 < mean).sum())
            bright5[cy, cx] = int((block > mean + 5).sum())
            dark8[cy, cx] = int((block + 8 < mean).sum())
            bright8[cy, cx] = int((block > mean + 8).sum())
            t = 0
            if block.shape[1] > 1:
                t = max(t, int(np.abs(np.diff(block.astype(np.int16), axis=1)).max()))
            if block.shape[0] > 1:
                t = max(t, int(np.abs(np.diff(block.astype(np.int16), axis=0)).max()))
            transitions[cy, cx] = t
    return ranges, dark5, bright5, dark8, bright8, transitions


def active_for_variant(stats, variant):
    name, cell_w, cell_h, halo_cells, kind, a, delta, mindark, minbright = variant
    ranges, dark5, bright5, dark8, bright8, transitions = stats
    if kind == "range":
        active = ranges >= a
    elif kind == "transition":
        active = transitions >= a
    else:
        dark = dark5 if delta <= 5 else dark8
        bright = bright5 if delta <= 5 else bright8
        active = (ranges >= a) & (dark >= mindark) & (bright >= minbright)
    return halo(active, halo_cells)


def expand_cells(active, shape, cell_w, cell_h):
    h, w = shape
    out = np.zeros((h, w), bool)
    for cy, cx in np.argwhere(active):
        y0 = cy * cell_h
        x0 = cx * cell_w
        out[y0:min(h, y0 + cell_h), x0:min(w, x0 + cell_w)] = True
    return out


def row_runs(binary):
    runs = 0
    for row in binary:
        padded = np.concatenate(([False], row, [False]))
        runs += int(((~padded[:-1]) & padded[1:]).sum())
    return runs


def components(binary):
    n, _ = cv2.connectedComponents(binary.astype(np.uint8), connectivity=8)
    return max(0, int(n) - 1)


def score_mask(candidate, golden):
    g = golden > 0
    c = candidate
    tp = int((c & g).sum())
    fp = int((c & ~g).sum())
    fn = int((~c & g).sum())
    precision = tp / (tp + fp) if tp + fp else 0.0
    recall = tp / (tp + fn) if tp + fn else 0.0
    f1 = 2 * precision * recall / (precision + recall) if precision + recall else 0.0
    return tp, fp, fn, precision, recall, f1


def percentile(values, p):
    if not values:
        return 0.0
    values = sorted(values)
    idx = min(len(values) - 1, max(0, int(np.ceil(p * len(values)) - 1)))
    return float(values[idx])


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--images", default="testing/aruco16h5_webcam_cases")
    ap.add_argument("--golden-solid-dir", required=True)
    ap.add_argument("--out-dir", required=True)
    args = ap.parse_args()
    image_root = Path(args.images)
    golden_root = Path(args.golden_solid_dir)
    out_dir = Path(args.out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)

    all_variants = variants()
    detail_rows = []
    for label in ORDER:
        ip = image_path(image_root, label)
        gp = golden_root / f"{label}_solid.png"
        if ip is None or not gp.exists():
            continue
        gray = load_gray(ip)
        golden = load_gray(gp)
        stats_cache = {}
        for variant in all_variants:
            name, cell_w, cell_h, halo_cells, *_ = variant
            key = (cell_w, cell_h)
            if key not in stats_cache:
                stats_cache[key] = cell_stats(gray, cell_w, cell_h)
            active = active_for_variant(stats_cache[key], variant)
            cand = expand_cells(active, gray.shape, cell_w, cell_h)
            tp, fp, fn, precision, recall, f1 = score_mask(cand, golden)
            detail_rows.append(
                {
                    "label": label,
                    "variant": name,
                    "cell_w": cell_w,
                    "cell_h": cell_h,
                    "halo": halo_cells,
                    "active_cells": int(active.sum()),
                    "active_pixels": int(cand.sum()),
                    "tp": tp,
                    "fp": fp,
                    "fn": fn,
                    "precision": f"{precision:.6f}",
                    "recall": f"{recall:.6f}",
                    "f1": f"{f1:.6f}",
                    "row_runs": row_runs(cand),
                    "components": components(cand),
                }
            )

    detail_path = out_dir / "gate_detail.csv"
    with open(detail_path, "w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(detail_rows[0].keys()))
        writer.writeheader()
        writer.writerows(detail_rows)

    by_variant = {}
    for row in detail_rows:
        by_variant.setdefault(row["variant"], []).append(row)
    summary = []
    for name, rows in by_variant.items():
        recall = [float(r["recall"]) for r in rows]
        precision = [float(r["precision"]) for r in rows]
        f1 = [float(r["f1"]) for r in rows]
        row_run = [float(r["row_runs"]) for r in rows]
        active_px = [float(r["active_pixels"]) for r in rows]
        misses_95 = sum(1 for v in recall if v < 0.95)
        misses_98 = sum(1 for v in recall if v < 0.98)
        score = percentile(recall, 0.05) * 1000 + (sum(precision) / len(precision)) * 100 - percentile(row_run, 0.95) / 100
        summary.append(
            {
                "variant": name,
                "recall_avg": f"{sum(recall)/len(recall):.6f}",
                "recall_p05": f"{percentile(recall, 0.05):.6f}",
                "precision_avg": f"{sum(precision)/len(precision):.6f}",
                "f1_avg": f"{sum(f1)/len(f1):.6f}",
                "row_runs_p50": f"{percentile(row_run, 0.50):.1f}",
                "row_runs_p95": f"{percentile(row_run, 0.95):.1f}",
                "active_px_p95": f"{percentile(active_px, 0.95):.1f}",
                "frames_recall_lt_95": misses_95,
                "frames_recall_lt_98": misses_98,
                "score": f"{score:.3f}",
            }
        )
    summary.sort(key=lambda r: float(r["score"]), reverse=True)
    with open(out_dir / "gate_summary.csv", "w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(summary[0].keys()))
        writer.writeheader()
        writer.writerows(summary)
    print(out_dir)


if __name__ == "__main__":
    main()
