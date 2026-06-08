#!/usr/bin/env python3
import argparse
import csv
from pathlib import Path


def parse_boxes(raw):
    boxes = []
    for item in raw.split(";"):
        if not item:
            continue
        x, y, w, h = (int(value) for value in item.split(":"))
        boxes.append((x, y, w, h))
    return boxes


def load_weak_boxes(path):
    with path.open(newline="") as f:
        rows = list(csv.DictReader(f))
    if not rows:
        return []
    return parse_boxes(rows[0].get("boxes", ""))


def cell_mean(raw, width, height, x0, y0, x1, y1):
    x0 = max(0, min(width, x0))
    x1 = max(0, min(width, x1))
    y0 = max(0, min(height, y0))
    y1 = max(0, min(height, y1))
    if x0 >= x1 or y0 >= y1:
        return 0.0
    total = 0
    count = 0
    for y in range(y0, y1):
        start = y * width
        for x in range(x0, x1):
            total += raw[start + x]
            count += 1
    return total / max(1, count)


def grid_means(raw, width, height, box, grid):
    x, y, w, h = box
    values = []
    for gy in range(grid):
        row = []
        cy0 = y + gy * h // grid
        cy1 = y + (gy + 1) * h // grid
        for gx in range(grid):
            cx0 = x + gx * w // grid
            cx1 = x + (gx + 1) * w // grid
            row.append(cell_mean(raw, width, height, cx0, cy0, cx1, cy1))
        values.append(row)
    return values


def transitions(bits):
    total = 0
    for row in bits:
        for a, b in zip(row, row[1:]):
            total += int(a != b)
    for x in range(len(bits[0])):
        for y in range(len(bits) - 1):
            total += int(bits[y][x] != bits[y + 1][x])
    return total


def score_box(raw, width, height, box, grid):
    x, y, w, h = box
    area = w * h
    aspect_x100 = max(w, h) * 100 / max(1, min(w, h))
    means = grid_means(raw, width, height, box, grid)
    flat = [v for row in means for v in row]
    min_v = min(flat)
    max_v = max(flat)
    mean_v = sum(flat) / len(flat)
    range_v = max_v - min_v
    thresh = mean_v
    bits = [[v < thresh for v in row] for row in means]
    border = []
    center = []
    for gy, row in enumerate(means):
        for gx, value in enumerate(row):
            if gx == 0 or gy == 0 or gx == grid - 1 or gy == grid - 1:
                border.append(value)
            elif 2 <= gx < grid - 2 and 2 <= gy < grid - 2:
                center.append(value)
    border_mean = sum(border) / max(1, len(border))
    center_mean = sum(center) / max(1, len(center))
    dark_cells = sum(1 for v in flat if v <= mean_v - range_v / 6)
    bright_cells = sum(1 for v in flat if v >= mean_v + range_v / 6)
    transition_count = transitions(bits)

    score = 0
    if 80 <= aspect_x100 <= 180:
        score += 2
    if area <= width * height * 0.15:
        score += 2
    if range_v >= 24:
        score += 2
    elif range_v >= 14:
        score += 1
    if center_mean - border_mean >= 6:
        score += 2
    elif center_mean - border_mean >= 2:
        score += 1
    if dark_cells >= 8 and bright_cells >= 8:
        score += 2
    if 10 <= transition_count <= 42:
        score += 2
    elif 6 <= transition_count <= 56:
        score += 1
    if area > width * height * 0.25:
        score -= 4
    if aspect_x100 > 260:
        score -= 3

    return {
        "x": x,
        "y": y,
        "w": w,
        "h": h,
        "area": area,
        "aspect_x100": round(aspect_x100, 1),
        "range": round(range_v, 1),
        "border_mean": round(border_mean, 1),
        "center_mean": round(center_mean, 1),
        "border_delta": round(center_mean - border_mean, 1),
        "dark_cells": dark_cells,
        "bright_cells": bright_cells,
        "transitions": transition_count,
        "score": score,
    }


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--raw-gray", type=Path, required=True)
    parser.add_argument("--width", type=int, required=True)
    parser.add_argument("--height", type=int, required=True)
    parser.add_argument("--weak-csv", type=Path, required=True)
    parser.add_argument("--label", required=True)
    parser.add_argument("--grid", type=int, default=8)
    args = parser.parse_args()

    raw = args.raw_gray.read_bytes()
    expected = args.width * args.height
    if len(raw) != expected:
        raise ValueError(f"{args.raw_gray} has {len(raw)} bytes, expected {expected}")
    rows = []
    for index, box in enumerate(load_weak_boxes(args.weak_csv)):
        row = {"label": args.label, "box_index": index}
        row.update(score_box(raw, args.width, args.height, box, args.grid))
        rows.append(row)
    fieldnames = [
        "label",
        "box_index",
        "x",
        "y",
        "w",
        "h",
        "area",
        "aspect_x100",
        "range",
        "border_mean",
        "center_mean",
        "border_delta",
        "dark_cells",
        "bright_cells",
        "transitions",
        "score",
    ]
    writer = csv.DictWriter(__import__("sys").stdout, fieldnames=fieldnames)
    writer.writeheader()
    writer.writerows(rows)


if __name__ == "__main__":
    main()
