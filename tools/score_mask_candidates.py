#!/usr/bin/env python3
import argparse
import csv
import math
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


def read_manifest(root):
    path = root / "manifest.csv"
    with open(path, newline="") as f:
        rows = {row["id"]: row for row in csv.DictReader(f)}
    return [rows[label] for label in ORDER if label in rows]


def parse_resolution(value):
    width, height = value.lower().split("x", 1)
    return int(width), int(height)


def load_gray(root, row):
    image_path = root / row["image"]
    if image_path.exists():
        image = cv2.imread(str(image_path), cv2.IMREAD_GRAYSCALE)
        if image is not None:
            return image

    pgm_path = root / row["derived_gray_pgm"]
    if pgm_path.exists():
        image = cv2.imread(str(pgm_path), cv2.IMREAD_GRAYSCALE)
        if image is not None:
            return image

    raw_path = root / row["raw_gray"]
    if raw_path.exists():
        width, height = parse_resolution(row["resolution"])
        raw = np.fromfile(raw_path, dtype=np.uint8)
        expected = width * height
        if raw.size != expected:
            raise RuntimeError(f"{raw_path} has {raw.size} bytes, expected {expected}")
        return raw.reshape((height, width))

    raise RuntimeError(f"no readable image for {row['id']}")


def load_mask(path):
    image = cv2.imread(str(path), cv2.IMREAD_GRAYSCALE)
    if image is None:
        raise RuntimeError(f"failed to read {path}")
    return image > 0


def row_run_count(binary):
    total = 0
    for row in binary:
        padded = np.concatenate(([False], row, [False]))
        total += int(((~padded[:-1]) & padded[1:]).sum())
    return total


def percentile(values, p):
    if not values:
        return 0.0
    values = sorted(values)
    idx = min(len(values) - 1, max(0, int(math.ceil(p * len(values)) - 1)))
    return float(values[idx])


def cc(binary):
    count, labels, stats, _ = cv2.connectedComponentsWithStats(
        binary.astype(np.uint8), connectivity=8
    )
    return int(count), labels, stats


def fscore(tp, fp, fn):
    precision = tp / (tp + fp) if tp + fp else 0.0
    recall = tp / (tp + fn) if tp + fn else 0.0
    f1 = 2 * precision * recall / (precision + recall) if precision + recall else 0.0
    return precision, recall, f1


def tile_stats(gray, cell_w, cell_h):
    h, w = gray.shape
    cells_x = (w + cell_w - 1) // cell_w
    cells_y = (h + cell_h - 1) // cell_h
    if w % cell_w == 0 and h % cell_h == 0:
        blocks = gray.reshape(cells_y, cell_h, cells_x, cell_w).transpose(0, 2, 1, 3)
        mins = blocks.min(axis=(2, 3)).astype(np.uint8)
        maxs = blocks.max(axis=(2, 3)).astype(np.uint8)
        means = blocks.mean(axis=(2, 3)).astype(np.int16)
        block16 = blocks.astype(np.int16)
        dark5 = (block16 + 5 < means[:, :, None, None]).sum(axis=(2, 3)).astype(np.uint16)
        bright5 = (block16 > means[:, :, None, None] + 5).sum(axis=(2, 3)).astype(np.uint16)
        dark8 = (block16 + 8 < means[:, :, None, None]).sum(axis=(2, 3)).astype(np.uint16)
        bright8 = (block16 > means[:, :, None, None] + 8).sum(axis=(2, 3)).astype(np.uint16)
        tx = (
            np.abs(np.diff(block16, axis=3)).max(axis=(2, 3))
            if cell_w > 1
            else np.zeros((cells_y, cells_x), np.int16)
        )
        ty = (
            np.abs(np.diff(block16, axis=2)).max(axis=(2, 3))
            if cell_h > 1
            else np.zeros((cells_y, cells_x), np.int16)
        )
        transitions = np.maximum(tx, ty).astype(np.uint8)
        return maxs - mins, dark5, bright5, dark8, bright8, transitions

    ranges = np.zeros((cells_y, cells_x), np.uint8)
    dark5 = np.zeros((cells_y, cells_x), np.uint16)
    bright5 = np.zeros((cells_y, cells_x), np.uint16)
    dark8 = np.zeros((cells_y, cells_x), np.uint16)
    bright8 = np.zeros((cells_y, cells_x), np.uint16)
    transition = np.zeros((cells_y, cells_x), np.uint8)
    for cy in range(cells_y):
        y0 = cy * cell_h
        y1 = min(h, y0 + cell_h)
        for cx in range(cells_x):
            x0 = cx * cell_w
            x1 = min(w, x0 + cell_w)
            block = gray[y0:y1, x0:x1]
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
            transition[cy, cx] = t
    return ranges, dark5, bright5, dark8, bright8, transition


def edge_density_stats(gray, cell_w, cell_h, delta):
    h, w = gray.shape
    cells_x = (w + cell_w - 1) // cell_w
    cells_y = (h + cell_h - 1) // cell_h
    if w % cell_w == 0 and h % cell_h == 0:
        blocks = gray.reshape(cells_y, cell_h, cells_x, cell_w).transpose(0, 2, 1, 3)
        block16 = blocks.astype(np.int16)
        hx = (
            (np.abs(np.diff(block16, axis=3)) >= delta).sum(axis=(2, 3)).astype(np.uint16)
            if cell_w > 1
            else np.zeros((cells_y, cells_x), np.uint16)
        )
        vy = (
            (np.abs(np.diff(block16, axis=2)) >= delta).sum(axis=(2, 3)).astype(np.uint16)
            if cell_h > 1
            else np.zeros((cells_y, cells_x), np.uint16)
        )
        return hx, vy

    hx = np.zeros((cells_y, cells_x), np.uint16)
    vy = np.zeros((cells_y, cells_x), np.uint16)
    for cy in range(cells_y):
        y0 = cy * cell_h
        y1 = min(h, y0 + cell_h)
        for cx in range(cells_x):
            x0 = cx * cell_w
            x1 = min(w, x0 + cell_w)
            block = gray[y0:y1, x0:x1].astype(np.int16)
            if block.shape[1] > 1:
                hx[cy, cx] = int((np.abs(np.diff(block, axis=1)) >= delta).sum())
            if block.shape[0] > 1:
                vy[cy, cx] = int((np.abs(np.diff(block, axis=0)) >= delta).sum())
    return hx, vy


def pixel_edge_mask(gray, delta):
    edge = np.zeros(gray.shape, bool)
    g16 = gray.astype(np.int16)
    if gray.shape[1] > 1:
        h = np.abs(np.diff(g16, axis=1)) >= delta
        edge[:, 1:] |= h
        edge[:, :-1] |= h
    if gray.shape[0] > 1:
        v = np.abs(np.diff(g16, axis=0)) >= delta
        edge[1:, :] |= v
        edge[:-1, :] |= v
    return edge


def tile_means(gray, cell_w, cell_h):
    h, w = gray.shape
    cells_x = (w + cell_w - 1) // cell_w
    cells_y = (h + cell_h - 1) // cell_h
    if w % cell_w == 0 and h % cell_h == 0:
        blocks = gray.reshape(cells_y, cell_h, cells_x, cell_w).transpose(0, 2, 1, 3)
        return blocks.mean(axis=(2, 3)).astype(np.int16)

    means = np.zeros((cells_y, cells_x), np.int16)
    for cy in range(cells_y):
        y0 = cy * cell_h
        y1 = min(h, y0 + cell_h)
        for cx in range(cells_x):
            x0 = cx * cell_w
            x1 = min(w, x0 + cell_w)
            means[cy, cx] = int(gray[y0:y1, x0:x1].mean())
    return means


def local_cell_range(gray, cell_w, cell_h):
    means = tile_means(gray, cell_w, cell_h)
    maxs = cv2.dilate(means, np.ones((3, 3), np.uint8), iterations=1)
    mins = cv2.erode(means, np.ones((3, 3), np.uint8), iterations=1)
    return (maxs - mins).astype(np.int16)


def neighbor_count_cells(active):
    return cv2.filter2D(
        active.astype(np.uint8),
        ddepth=cv2.CV_16S,
        kernel=np.ones((3, 3), np.int16),
        borderType=cv2.BORDER_CONSTANT,
    ) - active.astype(np.int16)


def expand_cells(active, shape, cell_w, cell_h):
    h, w = shape
    out = np.zeros((h, w), bool)
    ys, xs = np.nonzero(active)
    for cy, cx in zip(ys, xs):
        y0 = cy * cell_h
        x0 = cx * cell_w
        out[y0 : min(h, y0 + cell_h), x0 : min(w, x0 + cell_w)] = True
    return out


def dilate_bool(mask, radius):
    if radius <= 0:
        return mask
    kernel = np.ones((radius * 2 + 1, radius * 2 + 1), np.uint8)
    return cv2.dilate(mask.astype(np.uint8), kernel, iterations=1) > 0


def dilate_bool_xy(mask, radius_x, radius_y):
    if radius_x <= 0 and radius_y <= 0:
        return mask
    kernel = np.ones((radius_y * 2 + 1, radius_x * 2 + 1), np.uint8)
    return cv2.dilate(mask.astype(np.uint8), kernel, iterations=1) > 0


def box_count(mask, win_w, win_h):
    return cv2.boxFilter(
        mask.astype(np.uint8),
        ddepth=cv2.CV_16S,
        ksize=(win_w, win_h),
        normalize=False,
        borderType=cv2.BORDER_REPLICATE,
    )


def open_bool(mask, radius):
    if radius <= 0:
        return mask
    kernel = np.ones((radius * 2 + 1, radius * 2 + 1), np.uint8)
    return cv2.morphologyEx(mask.astype(np.uint8), cv2.MORPH_OPEN, kernel) > 0


def close_bool(mask, radius):
    if radius <= 0:
        return mask
    kernel = np.ones((radius * 2 + 1, radius * 2 + 1), np.uint8)
    return cv2.morphologyEx(mask.astype(np.uint8), cv2.MORPH_CLOSE, kernel) > 0


def remove_small_components(mask, min_area):
    if min_area <= 0:
        return mask
    count, labels, stats = cc(mask)
    out = np.zeros(mask.shape, bool)
    for label in range(1, count):
        if int(stats[label, cv2.CC_STAT_AREA]) >= min_area:
            out[labels == label] = True
    return out


def fill_component_boxes(mask, min_area, max_area_ratio, pad):
    count, labels, stats = cc(mask)
    out = np.zeros(mask.shape, bool)
    frame_area = mask.shape[0] * mask.shape[1]
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_area = max(1, w * h)
        if area < min_area:
            continue
        if bbox_area > frame_area * max_area_ratio:
            continue
        aspect = w / max(1, h)
        if aspect < 0.25 or aspect > 4.0:
            continue
        x0 = max(0, x - pad)
        y0 = max(0, y - pad)
        x1 = min(mask.shape[1], x + w + pad)
        y1 = min(mask.shape[0], y + h + pad)
        out[y0:y1, x0:x1] = True
    return out


def fill_component_boxes_bounded(mask, min_area, max_area_ratio, pad, keep_rejected):
    count, labels, stats = cc(mask)
    out = np.zeros(mask.shape, bool)
    frame_area = mask.shape[0] * mask.shape[1]
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_area = max(1, w * h)
        comp = labels[y : y + h, x : x + w] == label
        aspect = w / max(1, h)
        accepted = (
            area >= min_area
            and bbox_area <= frame_area * max_area_ratio
            and 0.25 <= aspect <= 4.0
        )
        if accepted:
            x0 = max(0, x - pad)
            y0 = max(0, y - pad)
            x1 = min(mask.shape[1], x + w + pad)
            y1 = min(mask.shape[0], y + h + pad)
            out[y0:y1, x0:x1] = True
        elif keep_rejected and area >= min_area:
            out[y : y + h, x : x + w] |= comp
    return out


def fill_component_boxes_contact_guarded(
    mask,
    min_area,
    max_area_ratio,
    pad,
    guard_bbox_ratio,
    fallback_pad,
):
    count, labels, stats = cc(mask)
    out = np.zeros(mask.shape, bool)
    frame_area = mask.shape[0] * mask.shape[1]
    boxes = []
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_area = max(1, w * h)
        aspect = w / max(1, h)
        if (
            area < min_area
            or bbox_area > frame_area * max_area_ratio
            or aspect < 0.25
            or aspect > 4.0
        ):
            continue
        x0 = max(0, x - pad)
        y0 = max(0, y - pad)
        x1 = min(mask.shape[1], x + w + pad)
        y1 = min(mask.shape[0], y + h + pad)
        boxes.append((label, x, y, w, h, x0, y0, x1, y1))

    if not boxes:
        return out

    parent = list(range(len(boxes)))

    def find(idx):
        while parent[idx] != idx:
            parent[idx] = parent[parent[idx]]
            idx = parent[idx]
        return idx

    def union(a, b):
        ra = find(a)
        rb = find(b)
        if ra != rb:
            parent[rb] = ra

    for i, left in enumerate(boxes):
        _, _, _, _, _, ax0, ay0, ax1, ay1 = left
        for j in range(i + 1, len(boxes)):
            _, _, _, _, _, bx0, by0, bx1, by1 = boxes[j]
            if ax0 <= bx1 and bx0 <= ax1 and ay0 <= by1 and by0 <= ay1:
                union(i, j)

    groups = {}
    for idx in range(len(boxes)):
        groups.setdefault(find(idx), []).append(idx)

    for members in groups.values():
        gx0 = min(boxes[idx][5] for idx in members)
        gy0 = min(boxes[idx][6] for idx in members)
        gx1 = max(boxes[idx][7] for idx in members)
        gy1 = max(boxes[idx][8] for idx in members)
        guarded = ((gx1 - gx0) * (gy1 - gy0)) / frame_area >= guard_bbox_ratio
        for idx in members:
            label, x, y, w, h, x0, y0, x1, y1 = boxes[idx]
            if guarded:
                if fallback_pad >= 0:
                    fx0 = max(0, x - fallback_pad)
                    fy0 = max(0, y - fallback_pad)
                    fx1 = min(mask.shape[1], x + w + fallback_pad)
                    fy1 = min(mask.shape[0], y + h + fallback_pad)
                    out[fy0:fy1, fx0:fx1] |= labels[fy0:fy1, fx0:fx1] == label
                else:
                    out[y : y + h, x : x + w] |= labels[y : y + h, x : x + w] == label
            else:
                out[y0:y1, x0:x1] = True
    return out


def fill_component_boxes_contact_guarded_rect(
    mask,
    min_area,
    max_area_ratio,
    pad,
    guard_bbox_ratio,
    fallback_pad,
):
    count, labels, stats = cc(mask)
    out = np.zeros(mask.shape, bool)
    frame_area = mask.shape[0] * mask.shape[1]
    boxes = []
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_area = max(1, w * h)
        aspect = w / max(1, h)
        if (
            area < min_area
            or bbox_area > frame_area * max_area_ratio
            or aspect < 0.25
            or aspect > 4.0
        ):
            continue
        x0 = max(0, x - pad)
        y0 = max(0, y - pad)
        x1 = min(mask.shape[1], x + w + pad)
        y1 = min(mask.shape[0], y + h + pad)
        boxes.append((x, y, w, h, x0, y0, x1, y1))

    if not boxes:
        return out

    parent = list(range(len(boxes)))

    def find(idx):
        while parent[idx] != idx:
            parent[idx] = parent[parent[idx]]
            idx = parent[idx]
        return idx

    def union(a, b):
        ra = find(a)
        rb = find(b)
        if ra != rb:
            parent[rb] = ra

    for i, left in enumerate(boxes):
        _, _, _, _, ax0, ay0, ax1, ay1 = left
        for j in range(i + 1, len(boxes)):
            _, _, _, _, bx0, by0, bx1, by1 = boxes[j]
            if ax0 <= bx1 and bx0 <= ax1 and ay0 <= by1 and by0 <= ay1:
                union(i, j)

    groups = {}
    for idx in range(len(boxes)):
        groups.setdefault(find(idx), []).append(idx)

    for members in groups.values():
        gx0 = min(boxes[idx][4] for idx in members)
        gy0 = min(boxes[idx][5] for idx in members)
        gx1 = max(boxes[idx][6] for idx in members)
        gy1 = max(boxes[idx][7] for idx in members)
        guarded = ((gx1 - gx0) * (gy1 - gy0)) / frame_area >= guard_bbox_ratio
        for idx in members:
            x, y, w, h, x0, y0, x1, y1 = boxes[idx]
            if guarded:
                fp = fallback_pad
                fx0 = max(0, x - fp)
                fy0 = max(0, y - fp)
                fx1 = min(mask.shape[1], x + w + fp)
                fy1 = min(mask.shape[0], y + h + fp)
                out[fy0:fy1, fx0:fx1] = True
            else:
                out[y0:y1, x0:x1] = True
    return out


def fill_component_boxes_overlap_guarded(
    mask,
    min_area,
    max_area_ratio,
    pad,
    guard_bbox_ratio,
    overlap_gap,
):
    count, labels, stats = cc(mask)
    out = np.zeros(mask.shape, bool)
    frame_area = mask.shape[0] * mask.shape[1]
    boxes = []
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_area = max(1, w * h)
        aspect = w / max(1, h)
        if (
            area < min_area
            or bbox_area > frame_area * max_area_ratio
            or aspect < 0.25
            or aspect > 4.0
        ):
            continue
        x0 = max(0, x - pad)
        y0 = max(0, y - pad)
        x1 = min(mask.shape[1], x + w + pad)
        y1 = min(mask.shape[0], y + h + pad)
        boxes.append((x0, y0, x1, y1))

    if not boxes:
        return out

    parent = list(range(len(boxes)))

    def find(idx):
        while parent[idx] != idx:
            parent[idx] = parent[parent[idx]]
            idx = parent[idx]
        return idx

    def union(a, b):
        ra = find(a)
        rb = find(b)
        if ra != rb:
            parent[rb] = ra

    for i, (ax0, ay0, ax1, ay1) in enumerate(boxes):
        for j in range(i + 1, len(boxes)):
            bx0, by0, bx1, by1 = boxes[j]
            if ax0 <= bx1 and bx0 <= ax1 and ay0 <= by1 and by0 <= ay1:
                union(i, j)

    groups = {}
    for idx in range(len(boxes)):
        groups.setdefault(find(idx), []).append(idx)

    for members in groups.values():
        gx0 = min(boxes[idx][0] for idx in members)
        gy0 = min(boxes[idx][1] for idx in members)
        gx1 = max(boxes[idx][2] for idx in members)
        gy1 = max(boxes[idx][3] for idx in members)
        guarded = ((gx1 - gx0) * (gy1 - gy0)) / frame_area >= guard_bbox_ratio
        if not guarded:
            for idx in members:
                x0, y0, x1, y1 = boxes[idx]
                out[y0:y1, x0:x1] = True
            continue

        cover = np.zeros((gy1 - gy0, gx1 - gx0), np.uint16)
        for idx in members:
            x0, y0, x1, y1 = boxes[idx]
            cover[y0 - gy0 : y1 - gy0, x0 - gx0 : x1 - gx0] += 1
        conflict = cover > 1
        if overlap_gap > 0:
            conflict = dilate_bool(conflict, overlap_gap)
        out[gy0:gy1, gx0:gx1] |= (cover > 0) & ~conflict
    return out


def fill_component_boxes_midline_guarded(
    mask,
    min_area,
    max_area_ratio,
    pad,
    guard_bbox_ratio,
):
    count, labels, stats = cc(mask)
    out = np.zeros(mask.shape, bool)
    frame_area = mask.shape[0] * mask.shape[1]
    boxes = []
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_area = max(1, w * h)
        aspect = w / max(1, h)
        if (
            area < min_area
            or bbox_area > frame_area * max_area_ratio
            or aspect < 0.25
            or aspect > 4.0
        ):
            continue
        boxes.append(
            (
                max(0, x - pad),
                max(0, y - pad),
                min(mask.shape[1], x + w + pad),
                min(mask.shape[0], y + h + pad),
            )
        )

    if not boxes:
        return out

    parent = list(range(len(boxes)))

    def find(idx):
        while parent[idx] != idx:
            parent[idx] = parent[parent[idx]]
            idx = parent[idx]
        return idx

    def union(a, b):
        ra = find(a)
        rb = find(b)
        if ra != rb:
            parent[rb] = ra

    touching_pairs = []
    for i, (ax0, ay0, ax1, ay1) in enumerate(boxes):
        for j in range(i + 1, len(boxes)):
            bx0, by0, bx1, by1 = boxes[j]
            if ax0 <= bx1 and bx0 <= ax1 and ay0 <= by1 and by0 <= ay1:
                union(i, j)
                touching_pairs.append((i, j))

    groups = {}
    for idx in range(len(boxes)):
        groups.setdefault(find(idx), []).append(idx)

    guarded_roots = set()
    for root, members in groups.items():
        gx0 = min(boxes[idx][0] for idx in members)
        gy0 = min(boxes[idx][1] for idx in members)
        gx1 = max(boxes[idx][2] for idx in members)
        gy1 = max(boxes[idx][3] for idx in members)
        if ((gx1 - gx0) * (gy1 - gy0)) / frame_area >= guard_bbox_ratio:
            guarded_roots.add(root)

    for idx, (x0, y0, x1, y1) in enumerate(boxes):
        out[y0:y1, x0:x1] = True

    for i, j in touching_pairs:
        root = find(i)
        if root not in guarded_roots:
            continue
        ax0, ay0, ax1, ay1 = boxes[i]
        bx0, by0, bx1, by1 = boxes[j]
        ox0 = max(ax0, bx0)
        oy0 = max(ay0, by0)
        ox1 = min(ax1, bx1)
        oy1 = min(ay1, by1)
        if ox0 > ox1 or oy0 > oy1:
            continue
        acx = (ax0 + ax1) * 0.5
        acy = (ay0 + ay1) * 0.5
        bcx = (bx0 + bx1) * 0.5
        bcy = (by0 + by1) * 0.5
        if abs(acx - bcx) >= abs(acy - bcy):
            x = int(round((ox0 + ox1) * 0.5))
            x = min(max(0, x), mask.shape[1] - 1)
            out[oy0:oy1, x] = False
        else:
            y = int(round((oy0 + oy1) * 0.5))
            y = min(max(0, y), mask.shape[0] - 1)
            out[y, ox0:ox1] = False
    return out


def fill_component_boxes_partition_guarded(
    mask,
    min_area,
    max_area_ratio,
    pad,
    guard_bbox_ratio,
    boundary_radius,
):
    count, labels, stats = cc(mask)
    out = np.zeros(mask.shape, bool)
    frame_area = mask.shape[0] * mask.shape[1]
    boxes = []
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_area = max(1, w * h)
        aspect = w / max(1, h)
        if (
            area < min_area
            or bbox_area > frame_area * max_area_ratio
            or aspect < 0.25
            or aspect > 4.0
        ):
            continue
        boxes.append(
            (
                max(0, x - pad),
                max(0, y - pad),
                min(mask.shape[1], x + w + pad),
                min(mask.shape[0], y + h + pad),
            )
        )

    if not boxes:
        return out

    parent = list(range(len(boxes)))

    def find(idx):
        while parent[idx] != idx:
            parent[idx] = parent[parent[idx]]
            idx = parent[idx]
        return idx

    def union(a, b):
        ra = find(a)
        rb = find(b)
        if ra != rb:
            parent[rb] = ra

    for i, (ax0, ay0, ax1, ay1) in enumerate(boxes):
        for j in range(i + 1, len(boxes)):
            bx0, by0, bx1, by1 = boxes[j]
            if ax0 <= bx1 and bx0 <= ax1 and ay0 <= by1 and by0 <= ay1:
                union(i, j)

    groups = {}
    for idx in range(len(boxes)):
        groups.setdefault(find(idx), []).append(idx)

    for members in groups.values():
        gx0 = min(boxes[idx][0] for idx in members)
        gy0 = min(boxes[idx][1] for idx in members)
        gx1 = max(boxes[idx][2] for idx in members)
        gy1 = max(boxes[idx][3] for idx in members)
        guarded = ((gx1 - gx0) * (gy1 - gy0)) / frame_area >= guard_bbox_ratio
        if not guarded or len(members) == 1:
            for idx in members:
                x0, y0, x1, y1 = boxes[idx]
                out[y0:y1, x0:x1] = True
            continue

        cover = np.zeros((gy1 - gy0, gx1 - gx0), bool)
        centers = []
        for local_idx, idx in enumerate(members, start=1):
            x0, y0, x1, y1 = boxes[idx]
            cover[y0 - gy0 : y1 - gy0, x0 - gx0 : x1 - gx0] = True
            centers.append(((x0 + x1 - 1) * 0.5 - gx0, (y0 + y1 - 1) * 0.5 - gy0))

        ys, xs = np.nonzero(cover)
        if xs.size == 0:
            continue
        centers_np = np.asarray(centers, dtype=np.float32)
        labels_crop = np.zeros(cover.shape, np.int16)
        chunk = 32768
        for start in range(0, xs.size, chunk):
            end = min(xs.size, start + chunk)
            xchunk = xs[start:end].astype(np.float32)[:, None]
            ychunk = ys[start:end].astype(np.float32)[:, None]
            dx = xchunk - centers_np[None, :, 0]
            dy = ychunk - centers_np[None, :, 1]
            nearest = np.argmin(dx * dx + dy * dy, axis=1).astype(np.int16) + 1
            labels_crop[ys[start:end], xs[start:end]] = nearest

        boundary = np.zeros(cover.shape, bool)
        horizontal = (labels_crop[:, 1:] != labels_crop[:, :-1]) & (
            labels_crop[:, 1:] > 0
        ) & (labels_crop[:, :-1] > 0)
        vertical = (labels_crop[1:, :] != labels_crop[:-1, :]) & (
            labels_crop[1:, :] > 0
        ) & (labels_crop[:-1, :] > 0)
        boundary[:, 1:] |= horizontal
        boundary[:, :-1] |= horizontal
        boundary[1:, :] |= vertical
        boundary[:-1, :] |= vertical
        if boundary_radius > 0:
            boundary = dilate_bool(boundary, boundary_radius)
        out[gy0:gy1, gx0:gx1] |= cover & ~boundary
    return out


def fill_component_boxes_support_clipped(
    mask,
    min_area,
    max_area_ratio,
    pad,
    clip_radius,
):
    count, labels, stats = cc(mask)
    out = np.zeros(mask.shape, bool)
    support = dilate_bool(mask, clip_radius) if clip_radius > 0 else mask
    frame_area = mask.shape[0] * mask.shape[1]
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_area = max(1, w * h)
        aspect = w / max(1, h)
        if (
            area < min_area
            or bbox_area > frame_area * max_area_ratio
            or aspect < 0.25
            or aspect > 4.0
        ):
            continue
        x0 = max(0, x - pad)
        y0 = max(0, y - pad)
        x1 = min(mask.shape[1], x + w + pad)
        y1 = min(mask.shape[0], y + h + pad)
        out[y0:y1, x0:x1] |= support[y0:y1, x0:x1]
    return out


def fill_component_boxes_seed_partition_guarded(
    mask,
    min_area,
    max_area_ratio,
    pad,
    guard_bbox_ratio,
    boundary_radius,
):
    count, labels, stats = cc(mask)
    out = np.zeros(mask.shape, bool)
    frame_area = mask.shape[0] * mask.shape[1]
    boxes = []
    source_labels = []
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_area = max(1, w * h)
        aspect = w / max(1, h)
        if (
            area < min_area
            or bbox_area > frame_area * max_area_ratio
            or aspect < 0.25
            or aspect > 4.0
        ):
            continue
        boxes.append(
            (
                max(0, x - pad),
                max(0, y - pad),
                min(mask.shape[1], x + w + pad),
                min(mask.shape[0], y + h + pad),
            )
        )
        source_labels.append(label)

    if not boxes:
        return out

    parent = list(range(len(boxes)))

    def find(idx):
        while parent[idx] != idx:
            parent[idx] = parent[parent[idx]]
            idx = parent[idx]
        return idx

    def union(a, b):
        ra = find(a)
        rb = find(b)
        if ra != rb:
            parent[rb] = ra

    for i, (ax0, ay0, ax1, ay1) in enumerate(boxes):
        for j in range(i + 1, len(boxes)):
            bx0, by0, bx1, by1 = boxes[j]
            if ax0 <= bx1 and bx0 <= ax1 and ay0 <= by1 and by0 <= ay1:
                union(i, j)

    groups = {}
    for idx in range(len(boxes)):
        groups.setdefault(find(idx), []).append(idx)

    for members in groups.values():
        gx0 = min(boxes[idx][0] for idx in members)
        gy0 = min(boxes[idx][1] for idx in members)
        gx1 = max(boxes[idx][2] for idx in members)
        gy1 = max(boxes[idx][3] for idx in members)
        guarded = ((gx1 - gx0) * (gy1 - gy0)) / frame_area >= guard_bbox_ratio
        if not guarded or len(members) == 1:
            for idx in members:
                x0, y0, x1, y1 = boxes[idx]
                out[y0:y1, x0:x1] = True
            continue

        cover = np.zeros((gy1 - gy0, gx1 - gx0), bool)
        seed = np.zeros(cover.shape, np.uint8)
        for idx in members:
            x0, y0, x1, y1 = boxes[idx]
            cover[y0 - gy0 : y1 - gy0, x0 - gx0 : x1 - gx0] = True
            crop_labels = labels[y0:y1, x0:x1]
            seed[y0 - gy0 : y1 - gy0, x0 - gx0 : x1 - gx0] |= (
                crop_labels == source_labels[idx]
            ).astype(np.uint8)

        if int(seed.sum()) == 0:
            out[gy0:gy1, gx0:gx1] |= cover
            continue

        inv_seed = (1 - seed).astype(np.uint8)
        _, nearest = cv2.distanceTransformWithLabels(
            inv_seed,
            cv2.DIST_L2,
            3,
            labelType=cv2.DIST_LABEL_CCOMP,
        )
        nearest = nearest.astype(np.int32)
        nearest[~cover] = 0
        boundary = np.zeros(cover.shape, bool)
        horizontal = (nearest[:, 1:] != nearest[:, :-1]) & (
            nearest[:, 1:] > 0
        ) & (nearest[:, :-1] > 0)
        vertical = (nearest[1:, :] != nearest[:-1, :]) & (
            nearest[1:, :] > 0
        ) & (nearest[:-1, :] > 0)
        boundary[:, 1:] |= horizontal
        boundary[:, :-1] |= horizontal
        boundary[1:, :] |= vertical
        boundary[:-1, :] |= vertical
        if boundary_radius > 0:
            boundary = dilate_bool(boundary, boundary_radius)
        out[gy0:gy1, gx0:gx1] |= cover & ~boundary
    return out


def prune_components_by_evidence(
    mask,
    evidence,
    min_area,
    min_evidence_density,
    large_bbox_ratio,
    large_min_evidence_density,
):
    count, labels, stats = cc(mask)
    out = np.zeros(mask.shape, bool)
    frame_area = mask.shape[0] * mask.shape[1]
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < min_area:
            continue
        comp = labels == label
        evidence_pixels = int((evidence & comp).sum())
        density = evidence_pixels / max(1, area)
        bbox_ratio = (w * h) / frame_area
        required = large_min_evidence_density if bbox_ratio >= large_bbox_ratio else min_evidence_density
        if density >= required:
            out[comp] = True
    return out


def prune_component_crops_by_evidence(
    mask,
    evidence,
    min_area,
    min_evidence_density,
    large_bbox_ratio,
    large_min_evidence_density,
):
    count, labels, stats = cc(mask)
    out = np.zeros(mask.shape, bool)
    frame_area = mask.shape[0] * mask.shape[1]
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < min_area:
            continue
        comp = labels[y : y + h, x : x + w] == label
        evidence_pixels = int((evidence[y : y + h, x : x + w] & comp).sum())
        density = evidence_pixels / max(1, area)
        bbox_ratio = (w * h) / frame_area
        required = large_min_evidence_density if bbox_ratio >= large_bbox_ratio else min_evidence_density
        if density >= required:
            out[y : y + h, x : x + w] |= comp
    return out


def shrink_large_components(grown_mask, compact_mask, large_bbox_ratio, large_area_ratio):
    count, labels, stats = cc(grown_mask)
    out = np.zeros(grown_mask.shape, bool)
    frame_area = grown_mask.shape[0] * grown_mask.shape[1]
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        area_ratio = area / frame_area
        comp = labels[y : y + h, x : x + w] == label
        if bbox_ratio >= large_bbox_ratio or area_ratio >= large_area_ratio:
            out[y : y + h, x : x + w] |= comp & compact_mask[y : y + h, x : x + w]
        else:
            out[y : y + h, x : x + w] |= comp
    return out


def compact_low_evidence_components(
    mask,
    evidence,
    large_bbox_ratio,
    min_evidence_density,
    evidence_grow,
):
    count, labels, stats = cc(mask)
    out = np.zeros(mask.shape, bool)
    frame_area = mask.shape[0] * mask.shape[1]
    grown_evidence = dilate_bool(evidence, evidence_grow) if evidence_grow > 0 else evidence
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        comp = labels[y : y + h, x : x + w] == label
        bbox_ratio = (w * h) / frame_area
        evidence_pixels = int((evidence[y : y + h, x : x + w] & comp).sum())
        density = evidence_pixels / max(1, area)
        if bbox_ratio >= large_bbox_ratio and density < min_evidence_density:
            compact = comp & grown_evidence[y : y + h, x : x + w]
            if int(compact.sum()) >= 256:
                out[y : y + h, x : x + w] |= compact
                continue
        out[y : y + h, x : x + w] |= comp
    return out


def add_repair_components(
    base,
    repair,
    evidence,
    min_area,
    min_new_area,
    min_evidence_density,
    max_bbox_ratio,
    max_area_ratio,
    cover_dilate,
):
    base_cover = dilate_bool(base, cover_dilate) if cover_dilate > 0 else base
    count, labels, stats = cc(repair)
    out = base.copy()
    frame_area = base.shape[0] * base.shape[1]
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < min_area:
            continue
        bbox_ratio = (w * h) / frame_area
        area_ratio = area / frame_area
        if bbox_ratio > max_bbox_ratio or area_ratio > max_area_ratio:
            continue
        comp = labels[y : y + h, x : x + w] == label
        new_pixels = comp & ~base_cover[y : y + h, x : x + w]
        if int(new_pixels.sum()) < min_new_area:
            continue
        evidence_pixels = int((evidence[y : y + h, x : x + w] & comp).sum())
        density = evidence_pixels / max(1, area)
        if density < min_evidence_density:
            continue
        out[y : y + h, x : x + w] |= comp
    return out


def add_anchored_shape_components(
    base,
    repair,
    run_guard,
    min_area,
    max_bbox_ratio,
    min_fill_ratio,
    max_fill_ratio,
    min_aspect,
    max_aspect,
    min_overlap,
    max_overlap_fraction,
    max_run_guard_runs_per_kpx,
    anchor_dilate,
):
    count, labels, stats = cc(repair)
    out = base.copy()
    frame_area = base.shape[0] * base.shape[1]
    anchor = dilate_bool(base, anchor_dilate) if anchor_dilate > 0 else base
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_area = max(1, w * h)
        if area < min_area or bbox_area / frame_area > max_bbox_ratio:
            continue
        fill = area / bbox_area
        aspect = w / max(1, h)
        if fill < min_fill_ratio or fill > max_fill_ratio:
            continue
        if aspect < min_aspect or aspect > max_aspect:
            continue
        if run_guard is not None and max_run_guard_runs_per_kpx is not None:
            run_density = row_run_count(run_guard[y : y + h, x : x + w]) * 1000.0 / bbox_area
            if run_density > max_run_guard_runs_per_kpx:
                continue
        comp = labels[y : y + h, x : x + w] == label
        overlap = int((anchor[y : y + h, x : x + w] & comp).sum())
        if overlap < min_overlap:
            continue
        if max_overlap_fraction is not None and overlap / max(1, area) > max_overlap_fraction:
            continue
        out[y : y + h, x : x + w] |= comp
    return out


def add_near_anchor_repair_pixels(
    base,
    repair,
    run_guard,
    min_area,
    max_bbox_ratio,
    min_fill_ratio,
    max_fill_ratio,
    min_aspect,
    max_aspect,
    min_overlap,
    max_run_guard_runs_per_kpx,
    anchor_dilate,
    add_dilate,
    min_new_area,
    max_new_area,
    max_added_fraction,
):
    count, labels, stats = cc(repair)
    out = base.copy()
    frame_area = base.shape[0] * base.shape[1]
    anchor = dilate_bool(base, anchor_dilate) if anchor_dilate > 0 else base
    add_region = dilate_bool(base, add_dilate) if add_dilate > 0 else base
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_area = max(1, w * h)
        if area < min_area or bbox_area / frame_area > max_bbox_ratio:
            continue
        fill = area / bbox_area
        aspect = w / max(1, h)
        if fill < min_fill_ratio or fill > max_fill_ratio:
            continue
        if aspect < min_aspect or aspect > max_aspect:
            continue
        if run_guard is not None and max_run_guard_runs_per_kpx is not None:
            run_density = row_run_count(run_guard[y : y + h, x : x + w]) * 1000.0 / bbox_area
            if run_density > max_run_guard_runs_per_kpx:
                continue
        comp = labels[y : y + h, x : x + w] == label
        overlap = int((anchor[y : y + h, x : x + w] & comp).sum())
        if overlap < min_overlap:
            continue
        new_pixels = comp & ~base[y : y + h, x : x + w] & add_region[y : y + h, x : x + w]
        new_area = int(new_pixels.sum())
        if new_area < min_new_area or new_area > max_new_area:
            continue
        if new_area / max(1, area) > max_added_fraction:
            continue
        out[y : y + h, x : x + w] |= new_pixels
    return out


def add_elongated_repair_components(
    base,
    repair,
    dark_evidence,
    abs_evidence,
    grad_evidence,
    min_area,
    max_area,
    max_bbox_ratio,
    min_fill_ratio,
    min_aspect_long,
    min_dark_density,
    min_abs_density,
    min_grad_density,
    anchor_dilate,
    min_overlap,
):
    count, labels, stats = cc(repair)
    out = base.copy()
    frame_area = base.shape[0] * base.shape[1]
    anchor = dilate_bool(base, anchor_dilate) if anchor_dilate > 0 else base
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < min_area or area > max_area:
            continue
        bbox_area = max(1, w * h)
        if bbox_area / frame_area > max_bbox_ratio:
            continue
        fill = area / bbox_area
        if fill < min_fill_ratio:
            continue
        aspect_long = max(w / max(1, h), h / max(1, w))
        if aspect_long < min_aspect_long:
            continue
        comp = labels[y : y + h, x : x + w] == label
        overlap = int((anchor[y : y + h, x : x + w] & comp).sum())
        if overlap < min_overlap:
            continue
        dark_density = int((dark_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        abs_density = int((abs_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        grad_density = int((grad_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        if dark_density < min_dark_density:
            continue
        if abs_density < min_abs_density or grad_density < min_grad_density:
            continue
        out[y : y + h, x : x + w] |= comp
    return out


def add_cut_band_repair_pixels(
    base,
    repair,
    cut_band,
    dark_evidence,
    abs_evidence,
    grad_evidence,
    min_area,
    max_area,
    max_bbox_ratio,
    min_cut_overlap,
    cut_dilate,
    min_new_area,
    max_new_area,
    max_added_fraction,
    min_dark_density,
    min_abs_density,
    min_grad_density,
):
    count, labels, stats = cc(repair)
    out = base.copy()
    frame_area = base.shape[0] * base.shape[1]
    add_region = dilate_bool(cut_band, cut_dilate) if cut_dilate > 0 else cut_band
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < min_area or area > max_area:
            continue
        bbox_area = max(1, w * h)
        if bbox_area / frame_area > max_bbox_ratio:
            continue
        comp = labels[y : y + h, x : x + w] == label
        cut_overlap = int((cut_band[y : y + h, x : x + w] & comp).sum())
        if cut_overlap < min_cut_overlap:
            continue
        dark_density = int((dark_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        abs_density = int((abs_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        grad_density = int((grad_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        if dark_density < min_dark_density:
            continue
        if abs_density < min_abs_density or grad_density < min_grad_density:
            continue
        new_pixels = comp & ~base[y : y + h, x : x + w] & add_region[y : y + h, x : x + w]
        new_area = int(new_pixels.sum())
        if new_area < min_new_area or new_area > max_new_area:
            continue
        if new_area / max(1, area) > max_added_fraction:
            continue
        out[y : y + h, x : x + w] |= new_pixels
    return out


def add_delta_components_by_shape(
    base,
    alternate,
    grad_evidence,
    abs_evidence,
    min_area,
    max_area,
    min_fill,
    max_fill,
    max_aspect_long,
    min_grad_density,
    min_abs_density,
    allow_touching_frame,
):
    delta = alternate & ~base
    count, labels, stats = cc(delta)
    out = base.copy()
    rows, cols = base.shape
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < min_area or area > max_area:
            continue
        touches_frame = x == 0 or y == 0 or x + w == cols or y + h == rows
        if touches_frame and not allow_touching_frame:
            continue
        bbox_area = max(1, w * h)
        fill = area / bbox_area
        if fill < min_fill or fill > max_fill:
            continue
        aspect_long = max(w / max(1, h), h / max(1, w))
        if aspect_long > max_aspect_long:
            continue
        comp = labels[y : y + h, x : x + w] == label
        grad_density = int((grad_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        abs_density = int((abs_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        if grad_density < min_grad_density or abs_density < min_abs_density:
            continue
        out[y : y + h, x : x + w] |= comp
    return out


def add_touching_elongated_components(
    base,
    repair,
    dark_evidence,
    abs_evidence,
    grad_evidence,
    min_area,
    max_area,
    min_bbox_ratio,
    max_bbox_ratio,
    min_fill_ratio,
    min_aspect_long,
    max_aspect_long,
    min_dark_density,
    min_abs_density,
    min_grad_density,
):
    count, labels, stats = cc(repair)
    out = base.copy()
    rows, cols = base.shape
    frame_area = rows * cols
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < min_area or area > max_area:
            continue
        touches_frame = x == 0 or y == 0 or x + w == cols or y + h == rows
        if not touches_frame:
            continue
        bbox_area = max(1, w * h)
        bbox_ratio = bbox_area / frame_area
        if bbox_ratio < min_bbox_ratio or bbox_ratio > max_bbox_ratio:
            continue
        fill = area / bbox_area
        if fill < min_fill_ratio:
            continue
        aspect_long = max(w / max(1, h), h / max(1, w))
        if aspect_long < min_aspect_long or aspect_long > max_aspect_long:
            continue
        comp = labels[y : y + h, x : x + w] == label
        dark_density = int((dark_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        abs_density = int((abs_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        grad_density = int((grad_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        if dark_density < min_dark_density:
            continue
        if abs_density < min_abs_density or grad_density < min_grad_density:
            continue
        out[y : y + h, x : x + w] |= comp
    return out


def add_inner_shape_components(
    base,
    repair,
    dark_evidence,
    abs_evidence,
    grad_evidence,
    tb_evidence,
    cell_evidence,
    min_area,
    max_area,
    min_bbox_ratio,
    max_bbox_ratio,
    min_fill_ratio,
    max_fill_ratio,
    min_aspect_long,
    max_aspect_long,
    min_dark_density,
    min_abs_density,
    min_grad_density,
    min_tb_density,
    min_cell_density,
    min_new_area,
    max_new_area,
):
    count, labels, stats = cc(repair)
    out = base.copy()
    rows, cols = base.shape
    frame_area = rows * cols
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area < min_area or area > max_area:
            continue
        touches_frame = x == 0 or y == 0 or x + w == cols or y + h == rows
        if touches_frame:
            continue
        bbox_area = max(1, w * h)
        bbox_ratio = bbox_area / frame_area
        if bbox_ratio < min_bbox_ratio or bbox_ratio > max_bbox_ratio:
            continue
        fill = area / bbox_area
        if fill < min_fill_ratio or fill > max_fill_ratio:
            continue
        aspect_long = max(w / max(1, h), h / max(1, w))
        if aspect_long < min_aspect_long or aspect_long > max_aspect_long:
            continue
        comp = labels[y : y + h, x : x + w] == label
        new_pixels = comp & ~base[y : y + h, x : x + w]
        new_area = int(new_pixels.sum())
        if new_area < min_new_area or new_area > max_new_area:
            continue
        dark_density = int((dark_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        abs_density = int((abs_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        grad_density = int((grad_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        tb_density = int((tb_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        cell_density = int((cell_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        if dark_density < min_dark_density:
            continue
        if abs_density < min_abs_density or grad_density < min_grad_density:
            continue
        if tb_density < min_tb_density or cell_density < min_cell_density:
            continue
        out[y : y + h, x : x + w] |= comp
    return out


def add_refined_dark_gradient_repair(
    base,
    repair_source,
    dark_evidence,
    abs_evidence,
    grad_evidence,
    tb_evidence,
    cell_evidence,
):
    split = projection_grid_split(
        repair_source,
        min_area=4096,
        min_extent=64,
        band=8,
        trough_ratio=0.45,
        depth=2,
        edge_margin_frac=0.02,
        min_bbox_ratio=0.006,
    )
    count, labels, stats = cc(split)
    out = base.copy()
    rows, cols = base.shape
    frame_area = rows * cols
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_area = max(1, w * h)
        bbox_ratio = bbox_area / frame_area
        fill = area / bbox_area
        aspect_long = max(w / max(1, h), h / max(1, w))
        touches_frame = x == 0 or y == 0 or x + w == cols or y + h == rows
        comp = labels[y : y + h, x : x + w] == label
        new_pixels = comp & ~base[y : y + h, x : x + w]
        new_area = int(new_pixels.sum())
        dark_density = int((dark_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        abs_density = int((abs_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        grad_density = int((grad_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        tb_density = int((tb_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        cell_density = int((cell_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)

        high_consensus_nonedge = (
            not touches_frame
            and 900 <= area <= 7000
            and 0.0007 <= bbox_ratio <= 0.012
            and 0.45 <= fill <= 0.82
            and 1.0 <= aspect_long <= 5.2
            and 512 <= new_area <= 3000
            and dark_density >= 0.70
            and abs_density >= 0.90
            and grad_density >= 0.95
            and tb_density >= 0.90
            and cell_density >= 0.85
        )
        top_edge_strip = (
            y == 0
            and 800 <= area <= 1800
            and 0.0002 <= bbox_ratio <= 0.008
            and 0.38 <= fill <= 0.75
            and 3.8 <= aspect_long <= 6.5
            and 500 <= new_area <= 1800
            and dark_density >= 0.70
            and grad_density >= 0.90
        )
        if high_consensus_nonedge or top_edge_strip:
            out[y : y + h, x : x + w] |= comp
    return out


def add_mild_local_contrast_repair(
    base,
    repair_source,
    abs_evidence,
    grad_evidence,
    tb_evidence,
    cell_evidence,
):
    count, labels, stats = cc(repair_source)
    out = base.copy()
    rows, cols = base.shape
    frame_area = rows * cols
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        touches_frame = x == 0 or y == 0 or x + w == cols or y + h == rows
        if touches_frame:
            continue
        bbox_area = max(1, w * h)
        bbox_ratio = bbox_area / frame_area
        fill = area / bbox_area
        aspect_long = max(w / max(1, h), h / max(1, w))
        comp = labels[y : y + h, x : x + w] == label
        base_overlap = int((base[y : y + h, x : x + w] & comp).sum())
        new_pixels = comp & ~base[y : y + h, x : x + w]
        new_area = int(new_pixels.sum())
        abs_density = int((abs_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        grad_density = int((grad_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        tb_density = int((tb_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        cell_density = int((cell_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        if (
            1800 <= area <= 5200
            and 0.0025 <= bbox_ratio <= 0.0085
            and 0.40 <= fill <= 0.68
            and 1.0 <= aspect_long <= 1.55
            and 512 <= new_area <= 2200
            and base_overlap >= 384
            and abs_density >= 0.98
            and grad_density >= 0.98
            and tb_density >= 0.72
            and cell_density >= 0.70
        ):
            out[y : y + h, x : x + w] |= comp
    return out


def fill_low_dark_high_gradient_taglike_components(
    base,
    dark_evidence,
    abs_evidence,
    grad_evidence,
    tb_evidence,
    cell_evidence,
):
    count, labels, stats = cc(base)
    out = base.copy()
    rows, cols = base.shape
    frame_area = rows * cols
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if x == 0 or y == 0 or x + w == cols or y + h == rows:
            continue
        if area < 2800 or area > 6000:
            continue
        bbox_area = max(1, w * h)
        bbox_ratio = bbox_area / frame_area
        fill = area / bbox_area
        aspect_long = max(w / max(1, h), h / max(1, w))
        if bbox_ratio > 0.010 or fill < 0.45 or fill > 0.92 or aspect_long > 1.70:
            continue
        comp = labels[y : y + h, x : x + w] == label
        dark_density = int((dark_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        abs_density = int((abs_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        grad_density = int((grad_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        tb_density = int((tb_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        cell_density = int((cell_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        if (
            dark_density <= 0.25
            and abs_density >= 0.45
            and grad_density >= 0.92
            and max(tb_density, cell_density) >= 0.45
        ):
            out[y : y + h, x : x + w] = True
    return out


def fill_frame_touching_elongated_tag_strips(
    base,
    dark_evidence,
    abs_evidence,
    grad_evidence,
    tb_evidence,
    cell_evidence,
):
    count, labels, stats = cc(base)
    out = base.copy()
    rows, cols = base.shape
    frame_area = rows * cols
    max_short_extent = max(rows, cols) * 0.22
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        touches_frame = x == 0 or y == 0 or x + w == cols or y + h == rows
        if not touches_frame:
            continue
        if area < 900 or area > 3500:
            continue
        bbox_area = max(1, w * h)
        bbox_ratio = bbox_area / frame_area
        fill = area / bbox_area
        aspect_long = max(w / max(1, h), h / max(1, w))
        if (
            bbox_ratio > 0.020
            or fill < 0.35
            or aspect_long < 3.5
            or min(w, h) > max_short_extent
        ):
            continue
        comp = labels[y : y + h, x : x + w] == label
        dark_density = int((dark_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        abs_density = int((abs_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        grad_density = int((grad_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        tb_density = int((tb_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        cell_density = int((cell_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        if (
            dark_density >= 0.30
            and grad_density >= 0.90
            and max(abs_density, tb_density, cell_density) >= 0.35
        ):
            out[y : y + h, x : x + w] = True
    return out


def fill_internal_elongated_tag_strips(
    base,
    dark_evidence,
    abs_evidence,
    grad_evidence,
    tb_evidence,
    cell_evidence,
):
    count, labels, stats = cc(base)
    out = base.copy()
    rows, cols = base.shape
    frame_area = rows * cols
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if x == 0 or y == 0 or x + w == cols or y + h == rows:
            continue
        if area < 512 or area > 1800:
            continue
        bbox_area = max(1, w * h)
        fill = area / bbox_area
        aspect_long = max(w / max(1, h), h / max(1, w))
        if bbox_area / frame_area > 0.008 or fill < 0.60 or aspect_long < 2.0 or aspect_long > 6.0:
            continue
        comp = labels[y : y + h, x : x + w] == label
        dark_density = int((dark_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        abs_density = int((abs_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        grad_density = int((grad_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        tb_density = int((tb_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        cell_density = int((cell_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        if (
            dark_density >= 0.35
            and grad_density >= 0.92
            and max(abs_density, tb_density, cell_density) >= 0.45
        ):
            out[y : y + h, x : x + w] = True
    return out


def prune_small_low_evidence_components(
    base,
    dark_evidence,
    abs_evidence,
    tb_evidence,
    cell_evidence,
    max_area=1600,
    max_dark_density=0.36,
    max_abs_density=0.45,
    max_tb_density=0.30,
    max_cell_density=0.50,
):
    count, labels, stats = cc(base)
    out = base.copy()
    for label in range(1, count):
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area >= max_area:
            continue
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        comp = labels[y : y + h, x : x + w] == label
        dark_density = int((dark_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        abs_density = int((abs_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        tb_density = int((tb_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        cell_density = int((cell_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        if (
            dark_density < max_dark_density
            and abs_density < max_abs_density
            and tb_density < max_tb_density
            and cell_density < max_cell_density
        ):
            out[y : y + h, x : x + w][comp] = False
    return out


def core_cleanup_large_frame_components(
    base,
    min_bbox_ratio=0.18,
    min_area=50000,
    core_dist=3.5,
    expand_radius=1,
):
    count, labels, stats = cc(base)
    out = base.copy()
    rows, cols = base.shape
    frame_area = base.size
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        touches_frame = x == 0 or y == 0 or x + w == cols or y + h == rows
        if not touches_frame or area < min_area or (w * h) / frame_area < min_bbox_ratio:
            continue
        comp = labels[y : y + h, x : x + w] == label
        dist = cv2.distanceTransform(comp.astype(np.uint8), cv2.DIST_L2, 3)
        core = dist >= core_dist
        if int(core.sum()) < 256:
            continue
        kept = dilate_bool(core, expand_radius) & comp
        if int(kept.sum()) < 256:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[kept] = True
    return out


def clip_shadow_like_frame_slabs(
    wolf_box,
    gray,
    raw_evidence,
    min_hv_density=0.080,
    min_tb_density=0.20,
    grow=12,
):
    g16 = gray.astype(np.int16)
    h_edge = np.zeros(gray.shape, bool)
    v_edge = np.zeros(gray.shape, bool)
    horizontal = np.abs(np.diff(g16, axis=1)) >= 12
    vertical = np.abs(np.diff(g16, axis=0)) >= 12
    h_edge[:, 1:] |= horizontal
    h_edge[:, :-1] |= horizontal
    v_edge[1:, :] |= vertical
    v_edge[:-1, :] |= vertical
    abs_soft = local_contrast_mask(gray, 8, 6, "absmean")
    tb_soft = local_contrast_mask(gray, 8, 9, "tophat_blackhat")
    grown = dilate_bool(raw_evidence, grow)
    count, labels, stats = cc(wolf_box)
    out = wolf_box.copy()
    frame_area = wolf_box.size
    rows, cols = wolf_box.shape
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        touches_frame = x == 0 or y == 0 or x + w == cols or y + h == rows
        if not touches_frame or area < 10000 or bbox_ratio < 0.018:
            continue
        comp = labels[y : y + h, x : x + w] == label
        h_density = int((h_edge[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        v_density = int((v_edge[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        if min(h_density, v_density) > min_hv_density:
            continue
        abs_density = int((abs_soft[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        tb_density = int((tb_soft[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        raw_density = int((raw_evidence[y : y + h, x : x + w] & comp).sum()) / max(1, area)
        if tb_density >= 0.75 and raw_density >= 0.40:
            continue
        if abs_density < 0.18 or tb_density < min_tb_density:
            continue
        clipped = grown[y : y + h, x : x + w] & comp
        if int(clipped.sum()) < 256:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[clipped] = True
    return out


def mask_shape_summary(mask):
    count, _, stats = cc(mask)
    frame_area = mask.shape[0] * mask.shape[1]
    max_bbox_ratio = 0.0
    max_area_ratio = 0.0
    large_bbox_components = 0
    for label in range(1, count):
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        area_ratio = area / frame_area
        max_bbox_ratio = max(max_bbox_ratio, bbox_ratio)
        max_area_ratio = max(max_area_ratio, area_ratio)
        if bbox_ratio >= 0.22:
            large_bbox_components += 1
    return {
        "component_count": count - 1,
        "area_ratio": int(mask.sum()) / frame_area,
        "row_runs": row_run_count(mask),
        "max_bbox_ratio": max_bbox_ratio,
        "max_area_ratio": max_area_ratio,
        "large_bbox_components": large_bbox_components,
    }


def compact_large_weak_dark_components(
    mask,
    dark_evidence,
    min_bbox_ratio,
    min_area,
    min_dark_density,
    min_dark_row_run_h,
    evidence_grow,
):
    count, labels, stats = cc(mask)
    out = mask.copy()
    grown_dark = dilate_bool(dark_evidence, evidence_grow) if evidence_grow > 0 else dark_evidence
    frame_area = mask.shape[0] * mask.shape[1]
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        if area < min_area or bbox_ratio < min_bbox_ratio:
            continue
        comp = labels[y : y + h, x : x + w] == label
        dark_crop = dark_evidence[y : y + h, x : x + w] & comp
        dark_pixels = int(dark_crop.sum())
        dark_density = dark_pixels / max(1, area)
        dark_row_run_h = row_run_count(dark_crop) / max(1, h)
        if dark_density >= min_dark_density and dark_row_run_h >= min_dark_row_run_h:
            continue
        compact = grown_dark[y : y + h, x : x + w] & comp
        if int(compact.sum()) < 128:
            compact = dark_crop
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[compact] = True
    return out


def compact_sparse_dark_components(
    mask,
    dark_evidence,
    min_bbox_ratio,
    min_area,
    max_dark_density,
    min_dark_row_runs_per_kpx,
    evidence_grow,
):
    count, labels, stats = cc(mask)
    out = mask.copy()
    grown_dark = dilate_bool(dark_evidence, evidence_grow) if evidence_grow > 0 else dark_evidence
    frame_area = mask.shape[0] * mask.shape[1]
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        if area < min_area or bbox_ratio < min_bbox_ratio:
            continue
        comp = labels[y : y + h, x : x + w] == label
        dark_crop = dark_evidence[y : y + h, x : x + w] & comp
        dark_pixels = int(dark_crop.sum())
        if dark_pixels == 0:
            dark_density = 0.0
            dark_row_runs_per_kpx = float("inf")
        else:
            dark_density = dark_pixels / max(1, area)
            dark_row_runs_per_kpx = row_run_count(dark_crop) / dark_pixels * 1000.0
        if dark_density > max_dark_density or dark_row_runs_per_kpx < min_dark_row_runs_per_kpx:
            continue
        compact = grown_dark[y : y + h, x : x + w] & comp
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[compact] = True
    return out


def compact_low_structure_components(
    mask,
    structure_evidence,
    min_bbox_ratio,
    min_area,
    min_structure_density,
    evidence_grow,
):
    count, labels, stats = cc(mask)
    out = mask.copy()
    grown_structure = (
        dilate_bool(structure_evidence, evidence_grow) if evidence_grow > 0 else structure_evidence
    )
    frame_area = mask.shape[0] * mask.shape[1]
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        if area < min_area or bbox_ratio < min_bbox_ratio:
            continue
        comp = labels[y : y + h, x : x + w] == label
        structure_crop = structure_evidence[y : y + h, x : x + w] & comp
        structure_density = int(structure_crop.sum()) / max(1, area)
        if structure_density >= min_structure_density:
            continue
        compact = grown_structure[y : y + h, x : x + w] & comp
        if int(compact.sum()) < 128:
            compact = structure_crop
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[compact] = True
    return out


def compact_edge_risk_components(
    mask,
    dark_evidence,
    edge_evidence,
    structure_evidence,
    min_bbox_ratio,
    min_area,
    max_edge_density,
    max_structure_density,
    max_dark_density,
    min_dark_row_runs_per_kpx,
    min_fill_ratio,
    risk_votes,
    evidence_grow,
):
    count, labels, stats = cc(mask)
    out = mask.copy()
    base_evidence = dark_evidence | edge_evidence | structure_evidence
    grown_evidence = dilate_bool(base_evidence, evidence_grow) if evidence_grow > 0 else base_evidence
    frame_area = mask.shape[0] * mask.shape[1]
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        if area < min_area or bbox_ratio < min_bbox_ratio:
            continue
        comp = labels[y : y + h, x : x + w] == label
        dark_crop = dark_evidence[y : y + h, x : x + w] & comp
        edge_crop = edge_evidence[y : y + h, x : x + w] & comp
        structure_crop = structure_evidence[y : y + h, x : x + w] & comp
        dark_pixels = int(dark_crop.sum())
        edge_density = int(edge_crop.sum()) / max(1, area)
        structure_density = int(structure_crop.sum()) / max(1, area)
        dark_density = dark_pixels / max(1, area)
        if dark_pixels == 0:
            dark_row_runs_per_kpx = float("inf")
        else:
            dark_row_runs_per_kpx = row_run_count(dark_crop) / dark_pixels * 1000.0
        fill_ratio = area / max(1, w * h)

        votes = 0
        votes += int(edge_density <= max_edge_density)
        votes += int(structure_density <= max_structure_density)
        votes += int(dark_density <= max_dark_density and dark_row_runs_per_kpx >= min_dark_row_runs_per_kpx)
        votes += int(fill_ratio >= min_fill_ratio and edge_density <= max_edge_density * 1.25)
        if votes < risk_votes:
            continue

        compact = grown_evidence[y : y + h, x : x + w] & comp
        if int(compact.sum()) < 128:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[compact] = True
    return out


def drop_low_edge_slab_components(
    mask,
    dark_evidence,
    edge_evidence,
    frame_component_min,
    min_area,
    min_bbox_ratio,
    max_edge_density,
    max_dark_density,
    min_weak_interior,
    max_edge_to_dark,
):
    count, labels, stats = cc(mask)
    if count - 1 < frame_component_min:
        return mask
    out = mask.copy()
    frame_area = mask.shape[0] * mask.shape[1]
    strong_support = dark_evidence | dilate_bool(edge_evidence, 2)
    kernel = np.ones((5, 5), np.uint8)
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        if area < min_area or bbox_ratio < min_bbox_ratio:
            continue
        comp = labels[y : y + h, x : x + w] == label
        dark_crop = dark_evidence[y : y + h, x : x + w] & comp
        edge_crop = edge_evidence[y : y + h, x : x + w] & comp
        dark_pixels = int(dark_crop.sum())
        edge_pixels = int(edge_crop.sum())
        edge_density = edge_pixels / max(1, area)
        dark_density = dark_pixels / max(1, area)
        edge_to_dark = edge_pixels / max(1, dark_pixels)
        interior = cv2.erode(comp.astype(np.uint8), kernel, iterations=1) > 0
        weak_interior = int((interior & ~strong_support[y : y + h, x : x + w]).sum()) / max(
            1, int(interior.sum())
        )
        if (
            edge_density <= max_edge_density
            and dark_density <= max_dark_density
            and weak_interior >= min_weak_interior
            and edge_to_dark <= max_edge_to_dark
        ):
            out[y : y + h, x : x + w][comp] = False
    return out


def prune_elongated_dark_weak_strips(
    mask,
    dark_evidence,
    min_area,
    min_bbox_ratio,
    min_aspect,
    max_dark_density,
):
    count, labels, stats = cc(mask)
    out = mask.copy()
    frame_area = mask.shape[0] * mask.shape[1]
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        aspect = max(w / max(1, h), h / max(1, w))
        if area < min_area or bbox_ratio < min_bbox_ratio or aspect < min_aspect:
            continue
        comp = labels[y : y + h, x : x + w] == label
        dark_pixels = int((dark_evidence[y : y + h, x : x + w] & comp).sum())
        dark_density = dark_pixels / max(1, area)
        if dark_density <= max_dark_density:
            out[y : y + h, x : x + w][comp] = False
    return out


def compact_huge_dark_weak_slabs(
    mask,
    dark_evidence,
    min_area,
    min_bbox_ratio,
    max_dark_density,
    evidence_grow,
):
    count, labels, stats = cc(mask)
    out = mask.copy()
    frame_area = mask.shape[0] * mask.shape[1]
    grown_dark = dilate_bool(dark_evidence, evidence_grow) if evidence_grow > 0 else dark_evidence
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        if area < min_area or bbox_ratio < min_bbox_ratio:
            continue
        comp = labels[y : y + h, x : x + w] == label
        dark_pixels = int((dark_evidence[y : y + h, x : x + w] & comp).sum())
        dark_density = dark_pixels / max(1, area)
        if dark_density > max_dark_density:
            continue
        compact = grown_dark[y : y + h, x : x + w] & comp
        if int(compact.sum()) < 128:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[compact] = True
    return out


def compact_huge_dark_weak_slabs_to_evidence(
    mask,
    dark_evidence,
    compact_evidence,
    min_area,
    min_bbox_ratio,
    max_dark_density,
    evidence_grow,
):
    count, labels, stats = cc(mask)
    out = mask.copy()
    frame_area = mask.shape[0] * mask.shape[1]
    grown_evidence = (
        dilate_bool(compact_evidence, evidence_grow) if evidence_grow > 0 else compact_evidence
    )
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        if area < min_area or bbox_ratio < min_bbox_ratio:
            continue
        comp = labels[y : y + h, x : x + w] == label
        dark_pixels = int((dark_evidence[y : y + h, x : x + w] & comp).sum())
        dark_density = dark_pixels / max(1, area)
        if dark_density > max_dark_density:
            continue
        compact = grown_evidence[y : y + h, x : x + w] & comp
        if int(compact.sum()) < 128:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp] = False
        crop[compact] = True
    return out


def gated_shrink_large_components(candidate, support, mode):
    count, _, stats = cc(candidate)
    frame_area = candidate.shape[0] * candidate.shape[1]
    component_count = count - 1
    candidate_area_frac = int(candidate.sum()) / frame_area
    max_area_frac = 0.0
    max_bbox_frac = 0.0
    for label in range(1, count):
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        max_area_frac = max(max_area_frac, area / frame_area)
        max_bbox_frac = max(max_bbox_frac, (w * h) / frame_area)

    high_component_noise = component_count >= 20 and candidate_area_frac >= 0.20
    if mode == "safe":
        dense_slab = component_count <= 10 and max_area_frac >= 0.32 and max_bbox_frac >= 0.45
    elif mode == "broad":
        dense_slab = component_count <= 15 and max_area_frac >= 0.24 and max_bbox_frac >= 0.40
    else:
        raise ValueError(mode)

    if not (high_component_noise or dense_slab):
        return candidate
    return shrink_large_components(
        candidate,
        support,
        large_bbox_ratio=0.08,
        large_area_ratio=0.048,
    )


def seed_partition_large_components(candidate, seed, min_bbox_ratio, min_seed_components, boundary_band):
    count, labels, stats = cc(candidate)
    out = candidate.copy()
    frame_area = candidate.shape[0] * candidate.shape[1]
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area == 0 or (w * h) / frame_area < min_bbox_ratio:
            continue
        comp = labels[y : y + h, x : x + w] == label
        seed_crop = seed[y : y + h, x : x + w] & comp
        seed_count, seed_labels, seed_stats = cc(seed_crop)
        real_seed_labels = [
            seed_label
            for seed_label in range(1, seed_count)
            if int(seed_stats[seed_label, cv2.CC_STAT_AREA]) >= 16
        ]
        if len(real_seed_labels) < min_seed_components:
            continue

        seed_u8 = np.isin(seed_labels, real_seed_labels).astype(np.uint8)
        inv_seed = (1 - seed_u8).astype(np.uint8)
        _, nearest = cv2.distanceTransformWithLabels(
            inv_seed,
            cv2.DIST_L2,
            3,
            labelType=cv2.DIST_LABEL_CCOMP,
        )
        nearest = nearest.astype(np.int32)
        nearest[~comp] = 0

        left_diff = nearest[:, 1:] != nearest[:, :-1]
        left_active = (nearest[:, 1:] > 0) & (nearest[:, :-1] > 0)
        up_diff = nearest[1:, :] != nearest[:-1, :]
        up_active = (nearest[1:, :] > 0) & (nearest[:-1, :] > 0)
        boundary = np.zeros(comp.shape, bool)
        boundary[:, 1:] |= left_diff & left_active
        boundary[:, :-1] |= left_diff & left_active
        boundary[1:, :] |= up_diff & up_active
        boundary[:-1, :] |= up_diff & up_active
        boundary = dilate_bool(boundary, boundary_band) & comp & ~seed_crop
        if int(boundary.sum()) == 0:
            continue
        crop = out[y : y + h, x : x + w]
        crop[boundary] = False
    return out


def seed_partition_windowed_components(
    candidate,
    seed,
    min_area,
    min_bbox_ratio,
    max_bbox_ratio,
    min_fill_ratio,
    max_fill_ratio,
    min_support_density,
    allow_touching_frame,
    min_seed_components,
    boundary_band,
):
    count, labels, stats = cc(candidate)
    out = candidate.copy()
    rows, cols = candidate.shape
    frame_area = rows * cols
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        bbox_ratio = (w * h) / frame_area
        fill_ratio = area / max(1, w * h)
        touches = x == 0 or y == 0 or x + w == cols or y + h == rows
        comp = labels[y : y + h, x : x + w] == label
        seed_crop = seed[y : y + h, x : x + w] & comp
        support_density = int(seed_crop.sum()) / max(1, area)
        if (
            area < min_area
            or bbox_ratio < min_bbox_ratio
            or bbox_ratio > max_bbox_ratio
            or fill_ratio < min_fill_ratio
            or fill_ratio > max_fill_ratio
            or support_density < min_support_density
            or (touches and not allow_touching_frame)
        ):
            continue
        seed_count, seed_labels, seed_stats = cc(seed_crop)
        real_seed_labels = [
            seed_label
            for seed_label in range(1, seed_count)
            if int(seed_stats[seed_label, cv2.CC_STAT_AREA]) >= 16
        ]
        if len(real_seed_labels) < min_seed_components:
            continue

        seed_u8 = np.isin(seed_labels, real_seed_labels).astype(np.uint8)
        inv_seed = (1 - seed_u8).astype(np.uint8)
        _, nearest = cv2.distanceTransformWithLabels(
            inv_seed,
            cv2.DIST_L2,
            3,
            labelType=cv2.DIST_LABEL_CCOMP,
        )
        nearest = nearest.astype(np.int32)
        nearest[~comp] = 0

        left_diff = nearest[:, 1:] != nearest[:, :-1]
        left_active = (nearest[:, 1:] > 0) & (nearest[:, :-1] > 0)
        up_diff = nearest[1:, :] != nearest[:-1, :]
        up_active = (nearest[1:, :] > 0) & (nearest[:-1, :] > 0)
        boundary = np.zeros(comp.shape, bool)
        boundary[:, 1:] |= left_diff & left_active
        boundary[:, :-1] |= left_diff & left_active
        boundary[1:, :] |= up_diff & up_active
        boundary[:-1, :] |= up_diff & up_active
        boundary = dilate_bool(boundary, boundary_band) & comp & ~seed_crop
        if int(boundary.sum()) == 0:
            continue
        crop = out[y : y + h, x : x + w]
        crop[boundary] = False
    return out


def local_occupancy_prune(candidate, seed, evidence, win_w, win_h, occ_frac, ev_frac, protect):
    win_area = win_w * win_h
    occupied = box_count(candidate, win_w, win_h)
    evidence_count = box_count(evidence, win_w, win_h)
    protected = dilate_bool(seed, protect)
    weak_candidate = candidate & ~protected
    drop = (occupied >= int(round(win_area * occ_frac))) & (
        evidence_count < int(round(win_area * ev_frac))
    )
    return candidate & ~(weak_candidate & drop)


def local_weak_cap(candidate, seed, evidence, win_w, win_h, weak_frac, ev_frac, protect):
    win_area = win_w * win_h
    weak = candidate & ~dilate_bool(seed, protect)
    weak_count = box_count(weak, win_w, win_h)
    evidence_count = box_count(evidence, win_w, win_h)
    drop = (weak_count >= int(round(win_area * weak_frac))) & (
        evidence_count < int(round(win_area * ev_frac))
    )
    return candidate & ~drop


def component_occupancy_prune(candidate, seed, evidence, max_bbox_frac, min_evidence_density, protect):
    count, labels, stats = cc(candidate)
    out = candidate.copy()
    frame_area = candidate.shape[0] * candidate.shape[1]
    protected = dilate_bool(seed, protect)
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        area = int(stats[label, cv2.CC_STAT_AREA])
        if area == 0:
            continue
        bbox_frac = (w * h) / frame_area
        if bbox_frac < max_bbox_frac:
            continue
        comp = labels[y : y + h, x : x + w] == label
        ev = int((evidence[y : y + h, x : x + w] & comp).sum())
        density = ev / max(1, area)
        if density >= min_evidence_density:
            continue
        crop = out[y : y + h, x : x + w]
        crop[comp & ~protected[y : y + h, x : x + w]] = False
    return out


def projection_bbox_split(mask, min_area, aspect_threshold, band, depth=1):
    def split_once(source):
        count, labels, stats = cc(source)
        out = np.zeros(source.shape, bool)
        for label in range(1, count):
            x = int(stats[label, cv2.CC_STAT_LEFT])
            y = int(stats[label, cv2.CC_STAT_TOP])
            w = int(stats[label, cv2.CC_STAT_WIDTH])
            h = int(stats[label, cv2.CC_STAT_HEIGHT])
            area = int(stats[label, cv2.CC_STAT_AREA])
            comp = labels[y : y + h, x : x + w] == label
            if area < min_area:
                out[y : y + h, x : x + w] |= comp
                continue
            aspect = w / max(1, h)
            if aspect >= aspect_threshold:
                axis = 0
                proj = comp.sum(axis=0)
                lo, hi = max(band + 1, w // 4), min(w - band - 1, (3 * w) // 4)
            elif aspect <= 1.0 / aspect_threshold:
                axis = 1
                proj = comp.sum(axis=1)
                lo, hi = max(band + 1, h // 4), min(h - band - 1, (3 * h) // 4)
            else:
                out[y : y + h, x : x + w] |= comp
                continue
            if hi <= lo:
                out[y : y + h, x : x + w] |= comp
                continue
            trough = int(lo + np.argmin(proj[lo:hi]))
            positives = proj[proj > 0]
            median = float(np.median(positives)) if positives.size else 0.0
            if median <= 0 or float(proj[trough]) > median * 0.55:
                out[y : y + h, x : x + w] |= comp
                continue
            cut0 = max(0, trough - band)
            cut1 = min(proj.shape[0], trough + band + 1)
            edited = comp.copy()
            if axis == 0:
                edited[:, cut0:cut1] = False
            else:
                edited[cut0:cut1, :] = False
            out[y : y + h, x : x + w] |= edited
        return out

    current = mask
    for _ in range(depth):
        current = split_once(current)
    return current


def projection_grid_split(
    mask,
    min_area,
    min_extent,
    band,
    trough_ratio,
    depth=1,
    edge_margin_frac=0.12,
    require_touching_frame=False,
    min_bbox_ratio=0.015,
):
    def best_cut(comp):
        h, w = comp.shape
        choices = []
        for axis, extent in ((0, w), (1, h)):
            if extent < min_extent:
                continue
            proj = comp.sum(axis=0 if axis == 0 else 1).astype(np.float32)
            lo = max(band + 1, int(round(extent * edge_margin_frac)))
            hi = min(extent - band - 1, int(round(extent * (1.0 - edge_margin_frac))))
            if hi <= lo:
                continue
            if extent >= 64:
                smooth = np.convolve(proj, np.ones(5, np.float32) / 5.0, mode="same")
            else:
                smooth = proj
            positives = smooth[smooth > 0]
            if positives.size == 0:
                continue
            median = float(np.median(positives))
            if median <= 0.0:
                continue
            trough = int(lo + np.argmin(smooth[lo:hi]))
            ratio = float(smooth[trough]) / median
            choices.append((ratio, axis, trough, median))
        if not choices:
            return None
        ratio, axis, trough, _ = min(choices, key=lambda item: item[0])
        if ratio > trough_ratio:
            return None
        return axis, trough

    def split_once(source):
        count, labels, stats = cc(source)
        out = np.zeros(source.shape, bool)
        frame_area = source.shape[0] * source.shape[1]
        for label in range(1, count):
            x = int(stats[label, cv2.CC_STAT_LEFT])
            y = int(stats[label, cv2.CC_STAT_TOP])
            w = int(stats[label, cv2.CC_STAT_WIDTH])
            h = int(stats[label, cv2.CC_STAT_HEIGHT])
            area = int(stats[label, cv2.CC_STAT_AREA])
            comp = labels[y : y + h, x : x + w] == label
            bbox_area = w * h
            if area < min_area or bbox_area < frame_area * min_bbox_ratio:
                out[y : y + h, x : x + w] |= comp
                continue
            if require_touching_frame:
                touches_frame = (
                    x == 0
                    or y == 0
                    or x + w == source.shape[1]
                    or y + h == source.shape[0]
                )
                if not touches_frame:
                    out[y : y + h, x : x + w] |= comp
                    continue
            cut = best_cut(comp)
            if cut is None:
                out[y : y + h, x : x + w] |= comp
                continue
            axis, trough = cut
            cut0 = max(0, trough - band)
            cut1 = min(w if axis == 0 else h, trough + band + 1)
            edited = comp.copy()
            if axis == 0:
                edited[:, cut0:cut1] = False
            else:
                edited[cut0:cut1, :] = False
            out[y : y + h, x : x + w] |= edited
        return out

    current = mask
    for _ in range(depth):
        current = split_once(current)
    return current


def projection_grid_split_evidence(
    mask,
    support,
    min_area,
    min_extent,
    band,
    trough_ratio,
    support_trough_ratio,
    depth=1,
    edge_margin_frac=0.12,
):
    def choose_cut(comp, support_comp):
        h, w = comp.shape
        choices = []
        for axis, extent in ((0, w), (1, h)):
            if extent < min_extent:
                continue
            proj = comp.sum(axis=0 if axis == 0 else 1).astype(np.float32)
            support_proj = support_comp.sum(axis=0 if axis == 0 else 1).astype(np.float32)
            lo = max(band + 1, int(round(extent * edge_margin_frac)))
            hi = min(extent - band - 1, int(round(extent * (1.0 - edge_margin_frac))))
            if hi <= lo:
                continue
            if extent >= 64:
                kernel = np.ones(5, np.float32) / 5.0
                proj = np.convolve(proj, kernel, mode="same")
                support_proj = np.convolve(support_proj, kernel, mode="same")
            positives = proj[proj > 0]
            support_positives = support_proj[support_proj > 0]
            if positives.size == 0 or support_positives.size == 0:
                continue
            median = float(np.median(positives))
            support_median = float(np.median(support_positives))
            if median <= 0.0 or support_median <= 0.0:
                continue
            trough = int(lo + np.argmin(proj[lo:hi]))
            ratio = float(proj[trough]) / median
            support_ratio = float(support_proj[trough]) / support_median
            if ratio <= trough_ratio and support_ratio <= support_trough_ratio:
                choices.append((ratio + support_ratio, axis, trough))
        if not choices:
            return None
        _, axis, trough = min(choices, key=lambda item: item[0])
        return axis, trough

    def split_once(source):
        count, labels, stats = cc(source)
        out = np.zeros(source.shape, bool)
        frame_area = source.shape[0] * source.shape[1]
        for label in range(1, count):
            x = int(stats[label, cv2.CC_STAT_LEFT])
            y = int(stats[label, cv2.CC_STAT_TOP])
            w = int(stats[label, cv2.CC_STAT_WIDTH])
            h = int(stats[label, cv2.CC_STAT_HEIGHT])
            area = int(stats[label, cv2.CC_STAT_AREA])
            comp = labels[y : y + h, x : x + w] == label
            bbox_area = w * h
            if area < min_area or bbox_area < frame_area * 0.015:
                out[y : y + h, x : x + w] |= comp
                continue
            cut = choose_cut(comp, support[y : y + h, x : x + w])
            if cut is None:
                out[y : y + h, x : x + w] |= comp
                continue
            axis, trough = cut
            cut0 = max(0, trough - band)
            cut1 = min(w if axis == 0 else h, trough + band + 1)
            edited = comp.copy()
            if axis == 0:
                edited[:, cut0:cut1] = False
            else:
                edited[cut0:cut1, :] = False
            out[y : y + h, x : x + w] |= edited
        return out

    current = mask
    for _ in range(depth):
        current = split_once(current)
    return current


def projection_grid_split_evidence_gated(
    mask,
    support,
    min_area,
    min_extent,
    min_bbox_ratio,
    band,
    trough_ratio,
    support_trough_ratio,
    depth=1,
    edge_margin_frac=0.12,
    require_touching_frame=False,
):
    def choose_cut(comp, support_comp):
        h, w = comp.shape
        choices = []
        for axis, extent in ((0, w), (1, h)):
            if extent < min_extent:
                continue
            proj = comp.sum(axis=0 if axis == 0 else 1).astype(np.float32)
            support_proj = support_comp.sum(axis=0 if axis == 0 else 1).astype(np.float32)
            lo = max(band + 1, int(round(extent * edge_margin_frac)))
            hi = min(extent - band - 1, int(round(extent * (1.0 - edge_margin_frac))))
            if hi <= lo:
                continue
            if extent >= 64:
                kernel = np.ones(5, np.float32) / 5.0
                proj = np.convolve(proj, kernel, mode="same")
                support_proj = np.convolve(support_proj, kernel, mode="same")
            positives = proj[proj > 0]
            support_positives = support_proj[support_proj > 0]
            if positives.size == 0 or support_positives.size == 0:
                continue
            median = float(np.median(positives))
            support_median = float(np.median(support_positives))
            if median <= 0.0 or support_median <= 0.0:
                continue
            trough = int(lo + np.argmin(proj[lo:hi]))
            ratio = float(proj[trough]) / median
            support_ratio = float(support_proj[trough]) / support_median
            if ratio <= trough_ratio and support_ratio <= support_trough_ratio:
                choices.append((ratio + support_ratio, axis, trough))
        if not choices:
            return None
        _, axis, trough = min(choices, key=lambda item: item[0])
        return axis, trough

    def split_once(source):
        count, labels, stats = cc(source)
        out = np.zeros(source.shape, bool)
        frame_area = source.shape[0] * source.shape[1]
        for label in range(1, count):
            x = int(stats[label, cv2.CC_STAT_LEFT])
            y = int(stats[label, cv2.CC_STAT_TOP])
            w = int(stats[label, cv2.CC_STAT_WIDTH])
            h = int(stats[label, cv2.CC_STAT_HEIGHT])
            area = int(stats[label, cv2.CC_STAT_AREA])
            comp = labels[y : y + h, x : x + w] == label
            bbox_ratio = (w * h) / frame_area
            if area < min_area or bbox_ratio < min_bbox_ratio:
                out[y : y + h, x : x + w] |= comp
                continue
            if require_touching_frame:
                touches_frame = (
                    x == 0
                    or y == 0
                    or x + w == source.shape[1]
                    or y + h == source.shape[0]
                )
                if not touches_frame:
                    out[y : y + h, x : x + w] |= comp
                    continue
            cut = choose_cut(comp, support[y : y + h, x : x + w])
            if cut is None:
                out[y : y + h, x : x + w] |= comp
                continue
            axis, trough = cut
            cut0 = max(0, trough - band)
            cut1 = min(w if axis == 0 else h, trough + band + 1)
            edited = comp.copy()
            if axis == 0:
                edited[:, cut0:cut1] = False
            else:
                edited[cut0:cut1, :] = False
            out[y : y + h, x : x + w] |= edited
        return out

    current = mask
    for _ in range(depth):
        current = split_once(current)
    return current


def projection_grid_split_evidence_windowed(
    mask,
    support,
    min_area,
    min_extent,
    min_bbox_ratio,
    max_bbox_ratio,
    min_fill_ratio,
    max_fill_ratio,
    min_support_density,
    allow_touching_frame,
    band,
    trough_ratio,
    support_trough_ratio,
    depth=1,
    edge_margin_frac=0.12,
):
    def choose_cut(comp, support_comp):
        h, w = comp.shape
        choices = []
        for axis, extent in ((0, w), (1, h)):
            if extent < min_extent:
                continue
            proj = comp.sum(axis=0 if axis == 0 else 1).astype(np.float32)
            support_proj = support_comp.sum(axis=0 if axis == 0 else 1).astype(np.float32)
            lo = max(band + 1, int(round(extent * edge_margin_frac)))
            hi = min(extent - band - 1, int(round(extent * (1.0 - edge_margin_frac))))
            if hi <= lo:
                continue
            if extent >= 64:
                kernel = np.ones(5, np.float32) / 5.0
                proj = np.convolve(proj, kernel, mode="same")
                support_proj = np.convolve(support_proj, kernel, mode="same")
            positives = proj[proj > 0]
            support_positives = support_proj[support_proj > 0]
            if positives.size == 0 or support_positives.size == 0:
                continue
            median = float(np.median(positives))
            support_median = float(np.median(support_positives))
            if median <= 0.0 or support_median <= 0.0:
                continue
            trough = int(lo + np.argmin(proj[lo:hi]))
            ratio = float(proj[trough]) / median
            support_ratio = float(support_proj[trough]) / support_median
            if ratio <= trough_ratio and support_ratio <= support_trough_ratio:
                choices.append((ratio + support_ratio, axis, trough))
        if not choices:
            return None
        _, axis, trough = min(choices, key=lambda item: item[0])
        return axis, trough

    def split_once(source):
        count, labels, stats = cc(source)
        out = np.zeros(source.shape, bool)
        rows, cols = source.shape
        frame_area = rows * cols
        for label in range(1, count):
            x = int(stats[label, cv2.CC_STAT_LEFT])
            y = int(stats[label, cv2.CC_STAT_TOP])
            w = int(stats[label, cv2.CC_STAT_WIDTH])
            h = int(stats[label, cv2.CC_STAT_HEIGHT])
            area = int(stats[label, cv2.CC_STAT_AREA])
            comp = labels[y : y + h, x : x + w] == label
            bbox_ratio = (w * h) / frame_area
            fill_ratio = area / max(1, w * h)
            touches = x == 0 or y == 0 or x + w == cols or y + h == rows
            support_density = int((support[y : y + h, x : x + w] & comp).sum()) / max(1, area)
            if (
                area < min_area
                or bbox_ratio < min_bbox_ratio
                or bbox_ratio > max_bbox_ratio
                or fill_ratio < min_fill_ratio
                or fill_ratio > max_fill_ratio
                or support_density < min_support_density
                or (touches and not allow_touching_frame)
            ):
                out[y : y + h, x : x + w] |= comp
                continue
            cut = choose_cut(comp, support[y : y + h, x : x + w])
            if cut is None:
                out[y : y + h, x : x + w] |= comp
                continue
            axis, trough = cut
            cut0 = max(0, trough - band)
            cut1 = min(w if axis == 0 else h, trough + band + 1)
            edited = comp.copy()
            if axis == 0:
                edited[:, cut0:cut1] = False
            else:
                edited[cut0:cut1, :] = False
            out[y : y + h, x : x + w] |= edited
        return out

    current = mask
    for _ in range(depth):
        current = split_once(current)
    return current


def projection_split_then_regrow(mask, min_area, min_extent, trough_ratio, band, depth, regrow):
    split = projection_grid_split(
        mask,
        min_area=min_area,
        min_extent=min_extent,
        band=band,
        trough_ratio=trough_ratio,
        depth=depth,
    )
    if regrow <= 0:
        return split
    return dilate_bool(split, regrow) & mask


def separated_component_grow(base_mask, radius, mode):
    count, labels, stats = cc(base_mask)
    if count <= 1:
        return base_mask
    cover = np.zeros(base_mask.shape, np.uint16)
    kernel = np.ones((radius * 2 + 1, radius * 2 + 1), np.uint8)
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        x0 = max(0, x - radius)
        y0 = max(0, y - radius)
        x1 = min(base_mask.shape[1], x + w + radius)
        y1 = min(base_mask.shape[0], y + h + radius)
        crop = labels[y0:y1, x0:x1] == label
        grown = cv2.dilate(crop.astype(np.uint8), kernel, iterations=1) > 0
        cover[y0:y1, x0:x1] += grown.astype(np.uint16)
    if mode == "unique":
        return cover == 1
    if mode == "keepbase":
        return (cover == 1) | base_mask
    if mode == "any":
        return cover > 0
    raise ValueError(mode)


def prune_active_components(active, mode, min_bbox_cells):
    count, labels, stats, _ = cv2.connectedComponentsWithStats(
        active.astype(np.uint8), connectivity=8
    )
    out = np.zeros(active.shape, bool)
    rows, cols = active.shape
    for label in range(1, count):
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        bbox_cells = w * h
        touches_edge = x == 0 or y == 0 or x + w == cols or y + h == rows
        aspect = w / max(1, h)
        drop = False
        if mode == "edge_large":
            drop = touches_edge and bbox_cells >= min_bbox_cells
        elif mode == "edge_extreme":
            drop = touches_edge and bbox_cells >= min_bbox_cells and (aspect < 0.35 or aspect > 3.5)
        elif mode == "large_extreme":
            drop = bbox_cells >= min_bbox_cells and (aspect < 0.35 or aspect > 3.5)
        else:
            raise ValueError(mode)
        if not drop:
            out[labels == label] = True
    return out


def bridge_open(mask, kernel_w, kernel_h):
    kernel = np.ones((kernel_h, kernel_w), np.uint8)
    return cv2.morphologyEx(mask.astype(np.uint8), cv2.MORPH_OPEN, kernel) > 0


def opening_by_reconstruction(mask, kernel_w, kernel_h, max_iters=128):
    kernel = np.ones((kernel_h, kernel_w), np.uint8)
    marker = cv2.erode(mask.astype(np.uint8), kernel, iterations=1) > 0
    constraint = mask.astype(bool)
    for _ in range(max_iters):
        grown = cv2.dilate(marker.astype(np.uint8), kernel, iterations=1) > 0
        grown &= constraint
        if np.array_equal(grown, marker):
            return grown
        marker = grown
    return marker


def erode_then_limited_regrow(mask, kernel_w, kernel_h, grow_radius):
    kernel = np.ones((kernel_h, kernel_w), np.uint8)
    eroded = cv2.erode(mask.astype(np.uint8), kernel, iterations=1) > 0
    grown = dilate_bool(eroded, grow_radius)
    return grown & mask


def keep_support_components_touching_seed(support, seed):
    count, labels, stats = cc(support)
    if count <= 1:
        return support & seed
    touched = np.unique(labels[seed & support])
    touched = set(int(v) for v in touched if int(v) != 0)
    out = np.zeros(support.shape, bool)
    for label in touched:
        x = int(stats[label, cv2.CC_STAT_LEFT])
        y = int(stats[label, cv2.CC_STAT_TOP])
        w = int(stats[label, cv2.CC_STAT_WIDTH])
        h = int(stats[label, cv2.CC_STAT_HEIGHT])
        crop = labels[y : y + h, x : x + w] == label
        out[y : y + h, x : x + w] |= crop
    return out


def cell_active(gray, stats_cache, cell_w, cell_h, kind, min_range):
    key = (cell_w, cell_h)
    if key not in stats_cache:
        stats_cache[key] = tile_stats(gray, cell_w, cell_h)
    ranges, dark5, bright5, dark8, bright8, transition = stats_cache[key]
    if kind == "range":
        active = ranges >= min_range
    elif kind == "bright8":
        active = (ranges >= min_range) & (bright8 >= 8)
    elif kind == "bright12":
        active = (ranges >= min_range) & (bright8 >= 12)
    elif kind == "bright16":
        active = (ranges >= min_range) & (bright8 >= 16)
    elif kind == "mixed5":
        active = (ranges >= min_range) & (dark5 >= 1) & (bright5 >= 1)
    elif kind == "mixed8":
        active = (ranges >= min_range) & (dark8 >= 1) & (bright8 >= 1)
    elif kind == "transition":
        active = transition >= min_range
    else:
        raise ValueError(kind)
    return active


def cell_mask(gray, stats_cache, cell_w, cell_h, kind, min_range, halo_cells=0):
    active = cell_active(gray, stats_cache, cell_w, cell_h, kind, min_range)
    active = dilate_bool(active, halo_cells)
    return expand_cells(active, gray.shape, cell_w, cell_h)


def cell_ranges(gray, stats_cache, cell_w, cell_h):
    key = (cell_w, cell_h)
    if key not in stats_cache:
        stats_cache[key] = tile_stats(gray, cell_w, cell_h)
    return stats_cache[key][0]


def edge_cell_mask(
    gray,
    stats_cache,
    edge_cache,
    cell_w,
    cell_h,
    delta,
    min_h_edges,
    min_v_edges,
    min_range,
    halo_cells=0,
):
    key = (cell_w, cell_h, delta)
    if key not in edge_cache:
        edge_cache[key] = edge_density_stats(gray, cell_w, cell_h, delta)
    h_edges, v_edges = edge_cache[key]
    ranges = cell_ranges(gray, stats_cache, cell_w, cell_h)
    active = (ranges >= min_range) & (h_edges >= min_h_edges) & (v_edges >= min_v_edges)
    active = dilate_bool(active, halo_cells)
    return expand_cells(active, gray.shape, cell_w, cell_h)


def local_contrast_mask(gray, radius, threshold, mode):
    kernel = np.ones((radius * 2 + 1, radius * 2 + 1), np.uint8)
    if mode == "gradient":
        score = cv2.dilate(gray, kernel) - cv2.erode(gray, kernel)
    elif mode == "blackhat":
        score = cv2.morphologyEx(gray, cv2.MORPH_BLACKHAT, kernel)
    elif mode == "tophat_blackhat":
        top = cv2.morphologyEx(gray, cv2.MORPH_TOPHAT, kernel)
        black = cv2.morphologyEx(gray, cv2.MORPH_BLACKHAT, kernel)
        score = cv2.max(top, black)
    elif mode == "absmean":
        mean = cv2.boxFilter(gray, ddepth=cv2.CV_16S, ksize=(radius * 2 + 1, radius * 2 + 1))
        score16 = cv2.absdiff(gray.astype(np.int16), mean)
        score = np.clip(score16, 0, 255).astype(np.uint8)
    else:
        raise ValueError(mode)
    return score >= threshold


def box_mean_std(gray, radius):
    ksize = (radius * 2 + 1, radius * 2 + 1)
    gray_f = gray.astype(np.float32)
    mean = cv2.boxFilter(gray_f, ddepth=-1, ksize=ksize, normalize=True)
    sqmean = cv2.boxFilter(gray_f * gray_f, ddepth=-1, ksize=ksize, normalize=True)
    std = np.sqrt(np.maximum(0.0, sqmean - mean * mean))
    return mean, std


def dark_sauvola_mask(gray, radius, k, c, dynamic_range=128.0):
    mean, std = box_mean_std(gray, radius)
    threshold = mean * (1.0 + k * ((std / dynamic_range) - 1.0)) - c
    return gray.astype(np.float32) < threshold


def dark_wolf_mask(gray, radius, k, c):
    mean, std = box_mean_std(gray, radius)
    max_std = max(float(std.max()), 1.0)
    min_gray = float(gray.min())
    threshold = mean + k * ((std / max_std) - 1.0) * (mean - min_gray) - c
    return gray.astype(np.float32) < threshold


def adaptive_threshold_candidate_masks(gray, stats_cache):
    sau20_closed = close_bool(dark_sauvola_mask(gray, 20, 0.15, 3), 3)
    sau6_closed = close_bool(dark_sauvola_mask(gray, 6, 0.35, 0), 3)
    sau12_closed = close_bool(dark_sauvola_mask(gray, 12, 0.15, 3), 3)
    wolf12_raw = dark_wolf_mask(gray, 12, 0.20, 3)
    wolf12_closed1 = close_bool(wolf12_raw, 1)
    wolf12_closed2 = close_bool(wolf12_raw, 2)
    wolf12_closed = close_bool(wolf12_raw, 3)
    sau20_box = fill_component_boxes(sau20_closed, 40, 0.08, 2)
    sau6_box = fill_component_boxes(sau6_closed, 40, 0.08, 2)
    sau12_box = fill_component_boxes(sau12_closed, 40, 0.08, 2)
    wolf12_box = fill_component_boxes(wolf12_closed, 40, 0.08, 2)
    wolf12_box_guard18_p0 = fill_component_boxes_contact_guarded(wolf12_closed, 40, 0.08, 2, 0.18, 0)
    wolf12_box_guard18_raw = fill_component_boxes_contact_guarded(wolf12_closed, 40, 0.08, 2, 0.18, -1)
    wolf12_box_guard30_p0 = fill_component_boxes_contact_guarded(wolf12_closed, 40, 0.08, 2, 0.30, 0)
    wolf12_box_guard18_p1 = fill_component_boxes_contact_guarded(wolf12_closed, 40, 0.08, 2, 0.18, 1)
    wolf12_box_guard30_p1 = fill_component_boxes_contact_guarded(wolf12_closed, 40, 0.08, 2, 0.30, 1)
    wolf12_box_guard45_p1 = fill_component_boxes_contact_guarded(wolf12_closed, 40, 0.08, 2, 0.45, 1)
    wolf12_box_close1 = fill_component_boxes(wolf12_closed1, 40, 0.08, 2)
    wolf12_box_close2 = fill_component_boxes(wolf12_closed2, 40, 0.08, 2)
    wolf12_box_bounded_keep4 = fill_component_boxes_bounded(wolf12_closed, 40, 0.04, 2, True)
    wolf12_box_bounded_keep2 = fill_component_boxes_bounded(wolf12_closed, 40, 0.02, 2, True)
    wolf12_box_bounded_drop4 = fill_component_boxes_bounded(wolf12_closed, 40, 0.04, 2, False)
    wolf20_grow = dilate_bool(dark_wolf_mask(gray, 20, 0.40, 3), 8)
    sau12_grow = dilate_bool(dark_sauvola_mask(gray, 12, 0.15, 0), 8)
    sau20_low_rescue = wolf20_grow if int(sau20_box.sum()) < gray.size * 0.04 else sau20_box
    sau20_frac = int(sau20_box.sum()) / gray.size
    sau20_tail_rescue = sau20_low_rescue if (sau20_frac < 0.05 or sau20_frac > 0.50) else np.zeros(gray.shape, bool)
    yield "adaptive_sau20_box", sau20_box
    yield "adaptive_sau6_box", sau6_box
    yield "adaptive_sau12_box", sau12_box
    yield "adaptive_wolf12_box", wolf12_box
    yield "adaptive_wolf12_box_guard18_p0", wolf12_box_guard18_p0
    yield "adaptive_wolf12_box_guard18_raw", wolf12_box_guard18_raw
    yield "adaptive_wolf12_box_guard30_p0", wolf12_box_guard30_p0
    yield "adaptive_wolf12_box_guard18_p1", wolf12_box_guard18_p1
    yield "adaptive_wolf12_box_guard30_p1", wolf12_box_guard30_p1
    yield "adaptive_wolf12_box_guard45_p1", wolf12_box_guard45_p1
    yield "adaptive_wolf12_box_close1", wolf12_box_close1
    yield "adaptive_wolf12_box_close2", wolf12_box_close2
    yield "adaptive_wolf12_box_bounded_keep4", wolf12_box_bounded_keep4
    yield "adaptive_wolf12_box_bounded_keep2", wolf12_box_bounded_keep2
    yield "adaptive_wolf12_box_bounded_drop4", wolf12_box_bounded_drop4
    yield "adaptive_sau20_box_fallback_wolf20_grow_minfrac004", (
        wolf20_grow if int(sau20_box.sum()) < gray.size * 0.04 else sau20_box
    )
    yield "adaptive_sau20_box_fallback_sau12_grow_minfrac004", (
        sau12_grow if int(sau20_box.sum()) < gray.size * 0.04 else sau20_box
    )
    cell_b16 = expand_cells(cell_active(gray, stats_cache, 16, 8, "bright16", 10), gray.shape, 16, 8)
    cell_b12 = expand_cells(cell_active(gray, stats_cache, 16, 8, "bright12", 10), gray.shape, 16, 8)
    for kind, cell in (("b16", cell_b16), ("b12", cell_b12)):
        for grow in (4, 6, 8, 10, 12):
            hybrid = wolf12_box | dilate_bool(cell, grow)
            yield f"adaptive_wolf12_box_or_cell_{kind}_px{grow}", hybrid
            if kind == "b16" and grow in (6, 8, 10):
                yield (
                    f"adaptive_wolf12_box_or_cell_{kind}_px{grow}_split",
                    projection_bbox_split(hybrid, 2048, 1.5, 4, 2),
                )
    wolf_frac = int(wolf12_box.sum()) / gray.size
    wolf_count, _, wolf_stats = cc(wolf12_box)
    wolf_components = wolf_count - 1
    wolf_areas = [int(wolf_stats[i, cv2.CC_STAT_AREA]) for i in range(1, wolf_count)]
    wolf_max_area = max(wolf_areas) if wolf_areas else 0
    wolf_row_runs = row_run_count(wolf12_box)
    cell_b16_active_frac = cell_active(gray, stats_cache, 16, 8, "bright16", 10).sum() / cell_active(
        gray, stats_cache, 16, 8, "bright16", 10
    ).size
    for grow in (6, 8, 10, 12):
        compact = wolf12_box | dilate_bool(cell_b16, grow)
        for min_frac in (0.010, 0.015, 0.020, 0.030, 0.040):
            yield (
                f"adaptive_select_wolf12_or_b16px{grow}_frac{int(min_frac*1000):03d}",
                compact if wolf_frac < min_frac else wolf12_box,
            )
        for min_components in (2, 4, 6, 8):
            yield (
                f"adaptive_select_wolf12_or_b16px{grow}_cc{min_components}",
                compact if wolf_components < min_components else wolf12_box,
            )
        for min_frac in (0.015, 0.025, 0.040):
            for min_components in (3, 6):
                yield (
                    f"adaptive_select_wolf12_or_b16px{grow}_frac{int(min_frac*1000):03d}_cc{min_components}",
                    compact if (wolf_frac < min_frac or wolf_components < min_components) else wolf12_box,
                )
        feature_a = (wolf_frac < 0.010) or (0 < wolf_components <= 10 and wolf_max_area < 50000) or (
            wolf_row_runs > 2000 and wolf_max_area < 30000
        )
        feature_b = feature_a or (wolf_components <= 12 and cell_b16_active_frac < 0.20)
        feature_c = (
            (0 < wolf_components <= 10 and wolf_max_area < 35000)
            or (wolf_row_runs > 2200 and wolf_max_area < 25000)
            or (wolf_components <= 12 and cell_b16_active_frac < 0.19)
        )
        feature_d = feature_b or (
            wolf_components <= 30 and cell_b16_active_frac < 0.20 and wolf_max_area < 90000
        )
        feature_e = feature_b or (
            wolf_components <= 45 and cell_b16_active_frac < 0.24 and wolf_max_area < 70000
        )
        feature_f = feature_b or (
            wolf_components <= 30
            and cell_b16_active_frac < 0.20
            and wolf_max_area < 90000
            and wolf_frac < 0.20
        )
        noisy_mid_component = (
            0.14 <= wolf_frac <= 0.27
            and wolf_max_area >= 50000
            and cell_b16_active_frac < 0.24
            and wolf_row_runs < 2000
        )
        for feature_name, enabled in (
            ("featA", feature_a),
            ("featB", feature_b),
            ("featC", feature_c),
            ("featD", feature_d),
            ("featE", feature_e),
            ("featF", feature_f),
        ):
            selected = compact if enabled else wolf12_box
            yield f"adaptive_select_wolf12_or_b16px{grow}_{feature_name}", selected
            if feature_name in ("featB", "featF") and grow in (8, 10, 12):
                yield f"adaptive_select_wolf12_or_b16px{grow}_{feature_name}_or_sau20", selected | sau20_box
                yield (
                    f"adaptive_select_wolf12_or_b16px{grow}_{feature_name}_or_sau20low",
                    selected | sau20_low_rescue,
                )
                if feature_name in ("featB", "featF") and grow == 12:
                    support_low = dilate_bool(wolf12_closed | sau20_closed | sau6_closed | cell_b16, 8)
                    for gate_name in ("safe", "broad"):
                        yield (
                            f"adaptive_select_wolf12_or_b16px{grow}_{feature_name}_or_sau20low_gatedshrink_closed8_{gate_name}",
                            gated_shrink_large_components(
                                selected | sau20_low_rescue,
                                support_low,
                                gate_name,
                            ),
                        )
                yield (
                    f"adaptive_select_wolf12_or_b16px{grow}_{feature_name}_or_sau20tail",
                    selected | sau20_tail_rescue,
                )
                yield (
                    f"adaptive_select_wolf12_or_b16px{grow}_{feature_name}_or_sau20tail_noisemid",
                    sau6_box if noisy_mid_component else (selected | sau20_tail_rescue),
                )
                if feature_name in ("featB", "featF") and grow == 12:
                    cell_b16_sepkeep = separated_component_grow(cell_b16, grow, "keepbase")
                    sep_compact = wolf12_box | cell_b16_sepkeep
                    sep_selected = sep_compact if enabled else wolf12_box
                    sep_noisemid = sau6_box if noisy_mid_component else (sep_selected | sau20_tail_rescue)
                    sep_support = dilate_bool(wolf12_closed | sau20_closed | sau6_closed | cell_b16, 8)
                    sep_gated = gated_shrink_large_components(sep_noisemid, sep_support, "broad")
                    yield (
                        f"adaptive_select_wolf12_or_b16sepkeep{grow}_{feature_name}_or_sau20tail_noisemid",
                        sep_noisemid,
                    )
                    yield (
                        f"adaptive_select_wolf12_or_b16sepkeep{grow}_{feature_name}_or_sau20tail_noisemid_gatedshrink_closed8_broad",
                        sep_gated,
                    )
                    yield (
                        f"adaptive_select_wolf12_or_b16sepkeep{grow}_{feature_name}_or_sau20tail_noisemid_gatedshrink_closed8_broad_clean256",
                        remove_small_components(sep_gated, 256),
                    )
                    noisemid_mask = sau6_box if noisy_mid_component else (selected | sau20_tail_rescue)
                    support_sources = {
                        "closed4": dilate_bool(wolf12_closed | sau20_closed | sau6_closed | cell_b16, 4),
                        "closed6": dilate_bool(wolf12_closed | sau20_closed | sau6_closed | cell_b16, 6),
                        "closed8": dilate_bool(wolf12_closed | sau20_closed | sau6_closed | cell_b16, 8),
                    }
                    for support_name, support in support_sources.items():
                        for bbox_ratio in (0.04, 0.06, 0.08):
                            yield (
                                f"adaptive_select_wolf12_or_b16px{grow}_{feature_name}_or_sau20tail_noisemid_shrink_{support_name}_b{int(bbox_ratio*100):02d}",
                                shrink_large_components(
                                    noisemid_mask,
                                    support,
                                    large_bbox_ratio=bbox_ratio,
                                    large_area_ratio=bbox_ratio * 0.60,
                                ),
                            )
                    for gate_name in ("safe", "broad"):
                        gated = gated_shrink_large_components(
                            noisemid_mask,
                            support_sources["closed8"],
                            gate_name,
                        )
                        yield (
                            f"adaptive_select_wolf12_or_b16px{grow}_{feature_name}_or_sau20tail_noisemid_gatedshrink_closed8_{gate_name}",
                            gated,
                        )
                        for min_area in (192, 256, 384):
                            yield (
                                f"adaptive_select_wolf12_or_b16px{grow}_{feature_name}_or_sau20tail_noisemid_gatedshrink_closed8_{gate_name}_clean{min_area}",
                                remove_small_components(gated, min_area),
                            )
                        if gate_name == "broad":
                            seed_base = wolf12_closed | sau20_closed | sau6_closed | cell_b16
                            for min_seeds in (6, 10, 16):
                                for boundary_band in (1, 2, 3):
                                    partitioned = seed_partition_large_components(
                                        gated,
                                        seed_base,
                                        min_bbox_ratio=0.12,
                                        min_seed_components=min_seeds,
                                        boundary_band=boundary_band,
                                    )
                                    yield (
                                        f"adaptive_select_wolf12_or_b16px{grow}_{feature_name}_or_sau20tail_noisemid_gatedshrink_closed8_broad_seedpart_s{min_seeds}_b{boundary_band}",
                                        partitioned,
                                    )
                                    yield (
                                        f"adaptive_select_wolf12_or_b16px{grow}_{feature_name}_or_sau20tail_noisemid_gatedshrink_closed8_broad_seedpart_s{min_seeds}_b{boundary_band}_clean256",
                                        remove_small_components(partitioned, 256),
                                    )
                            for ratio in (0.25, 0.35):
                                split = projection_grid_split_evidence(
                                    gated,
                                    support_sources["closed8"],
                                    min_area=4096,
                                    min_extent=96,
                                    band=4,
                                    trough_ratio=ratio,
                                    support_trough_ratio=0.25,
                                    depth=2,
                                )
                                yield (
                                    f"adaptive_select_wolf12_or_b16px{grow}_{feature_name}_or_sau20tail_noisemid_gatedshrink_closed8_broad_evsplit_r{int(ratio*100):02d}_b4_d2",
                                    split,
                                )
                                yield (
                                    f"adaptive_select_wolf12_or_b16px{grow}_{feature_name}_or_sau20tail_noisemid_gatedshrink_closed8_broad_evsplit_r{int(ratio*100):02d}_b4_d2_clean256",
                                    remove_small_components(split, 256),
                                )
                    for ratio in (0.25, 0.35, 0.45):
                        for split_band in (2, 4):
                            yield (
                                f"adaptive_select_wolf12_or_b16px{grow}_{feature_name}_or_sau20tail_noisemid_gridsplit_r{int(ratio*100):02d}_b{split_band}_d2",
                                projection_grid_split(
                                    noisemid_mask,
                                    min_area=4096,
                                    min_extent=96,
                                    band=split_band,
                                    trough_ratio=ratio,
                                    depth=2,
                                ),
                            )
                    yield (
                        f"adaptive_select_wolf12_or_b16px{grow}_{feature_name}_or_sau20tail_noisemid_gridsplit_r35_b4_d3",
                        projection_grid_split(
                            noisemid_mask,
                            min_area=4096,
                            min_extent=96,
                            band=4,
                            trough_ratio=0.35,
                            depth=3,
                        ),
                    )
            if grow == 8:
                yield (
                    f"adaptive_select_wolf12_or_b16px{grow}_{feature_name}_split",
                    projection_bbox_split(selected, 2048, 1.5, 4, 2),
                )
        for gate_grow in (8, 12, 16, 24):
            gated_wolf = wolf12_box & dilate_bool(cell_b16, gate_grow)
            for feature_name, enabled in (("featA", feature_a), ("featB", feature_b), ("featC", feature_c)):
                selected = compact if enabled else gated_wolf
                yield f"adaptive_cellgate{gate_grow}_wolf12_or_b16px{grow}_{feature_name}", selected
        for bounded_name, bounded in (
            ("keep4", wolf12_box_bounded_keep4),
            ("keep2", wolf12_box_bounded_keep2),
            ("drop4", wolf12_box_bounded_drop4),
            ("guard18p0", wolf12_box_guard18_p0),
            ("guard18raw", wolf12_box_guard18_raw),
            ("guard30p0", wolf12_box_guard30_p0),
            ("guard18p1", wolf12_box_guard18_p1),
            ("guard30p1", wolf12_box_guard30_p1),
            ("guard45p1", wolf12_box_guard45_p1),
        ):
            compact_bounded = bounded | dilate_bool(cell_b16, grow)
            for feature_name, enabled in (("featA", feature_a), ("featB", feature_b), ("featC", feature_c)):
                selected = compact_bounded if enabled else bounded
                yield f"adaptive_select_wolf12_{bounded_name}_or_b16px{grow}_{feature_name}", selected
            if grow == 12:
                bounded_noisemid = bounded | sau20_tail_rescue
                bounded_support = dilate_bool(wolf12_closed | sau20_closed | sau6_closed | cell_b16, 8)
                bounded_gated = gated_shrink_large_components(
                    bounded_noisemid,
                    bounded_support,
                    "broad",
                )
                yield (
                    f"adaptive_select_wolf12_{bounded_name}_or_sau20tail_noisemid_gatedshrink_closed8_broad_clean256",
                    remove_small_components(bounded_gated, 256),
                )

    for close_name, close_box in (("close1", wolf12_box_close1), ("close2", wolf12_box_close2)):
        close_frac = int(close_box.sum()) / gray.size
        close_count, _, close_stats = cc(close_box)
        close_components = close_count - 1
        close_areas = [int(close_stats[i, cv2.CC_STAT_AREA]) for i in range(1, close_count)]
        close_max_area = max(close_areas) if close_areas else 0
        close_row_runs = row_run_count(close_box)
        close_feature_b = (
            (close_frac < 0.010)
            or (0 < close_components <= 10 and close_max_area < 50000)
            or (close_row_runs > 2000 and close_max_area < 30000)
            or (close_components <= 12 and cell_b16_active_frac < 0.20)
        )
        close_noisy_mid = (
            0.14 <= close_frac <= 0.27
            and close_max_area >= 50000
            and cell_b16_active_frac < 0.24
            and close_row_runs < 2000
        )
        for grow in (8, 10, 12):
            compact = close_box | dilate_bool(cell_b16, grow)
            selected = compact if close_feature_b else close_box
            yield f"adaptive_select_wolf12{close_name}_or_b16px{grow}_featB_or_sau20tail", (
                selected | sau20_tail_rescue
            )
            yield f"adaptive_select_wolf12{close_name}_or_b16px{grow}_featB_or_sau20tail_noisemid", (
                sau6_box if close_noisy_mid else (selected | sau20_tail_rescue)
            )


def blackhat_candidate_masks(gray, stats_cache):
    cell = cell_mask(gray, stats_cache, 16, 8, "mixed8", 10, 0)
    cell_h1 = cell_mask(gray, stats_cache, 16, 8, "mixed8", 10, 1)
    black17_lo = local_contrast_mask(gray, 8, 5, "blackhat")
    black17 = local_contrast_mask(gray, 8, 7, "blackhat")
    black25_lo = local_contrast_mask(gray, 12, 5, "blackhat")
    black25 = local_contrast_mask(gray, 12, 8, "blackhat")
    for name, source in (
        ("black17t5", black17_lo),
        ("black17t7", black17),
        ("black25t5", black25_lo),
        ("black25t8", black25),
    ):
        yield f"{name}_raw", source
        for radius in (2, 3, 4, 5):
            closed = close_bool(source, radius)
            yield f"{name}_close{radius}", closed
            yield f"{name}_close{radius}_clean60", remove_small_components(closed, 60)
        for cell_name, cell_source in (("cellh0", cell), ("cellh1", cell_h1)):
            for grow in (2, 4, 6, 8):
                gated = cell_source & dilate_bool(source, grow)
                yield f"{cell_name}_and_{name}_grow{grow}", gated
                yield f"{cell_name}_and_{name}_grow{grow}_close3", close_bool(gated, 3)
                yield f"{cell_name}_and_{name}_grow{grow}_close5", close_bool(gated, 5)
        yield f"cell16x8_or_{name}", cell | source
        yield f"cell16x8_or_{name}_clean40", remove_small_components(cell | source, 40)


def bright_cell_candidate_masks(gray, stats_cache):
    for kind in ("bright8", "bright12", "bright16"):
        for halo_cells in (0, 1, 2):
            yield (
                f"cell16x8_{kind}_r10_h{halo_cells}",
                cell_mask(gray, stats_cache, 16, 8, kind, 10, halo_cells),
            )
            yield (
                f"cell16x16_{kind}_r10_h{halo_cells}",
                cell_mask(gray, stats_cache, 16, 16, kind, 10, halo_cells),
            )


def bright_growth_candidate_masks(gray, stats_cache):
    for kind in ("bright8", "bright12", "bright16"):
        active = cell_active(gray, stats_cache, 16, 8, kind, 10)
        base = expand_cells(active, gray.shape, 16, 8)
        compact4 = dilate_bool(base, 4)
        compact6 = dilate_bool(base, 6)
        for px in (2, 4, 6, 8, 10, 12, 16):
            yield f"cell16x8_{kind}_r10_pxgrow{px}", dilate_bool(base, px)
        for px in (6, 8, 10, 12, 16):
            for mode in ("unique", "keepbase"):
                yield (
                    f"cell16x8_{kind}_r10_sep{mode}{px}",
                    separated_component_grow(base, px, mode),
                )
        for px in (8, 10, 12, 16):
            grown = dilate_bool(base, px)
            for compact_name, compact in (("c4", compact4), ("c6", compact6), ("h0", base)):
                for bbox_ratio in (0.03, 0.06, 0.10):
                    yield (
                        f"cell16x8_{kind}_r10_pxgrow{px}_shrink{compact_name}_b{int(bbox_ratio * 100)}",
                        shrink_large_components(grown, compact, bbox_ratio, bbox_ratio * 0.60),
                    )
        for px, py in (
            (8, 0),
            (16, 0),
            (0, 4),
            (0, 8),
            (8, 4),
            (10, 4),
            (12, 4),
            (14, 4),
            (16, 4),
            (8, 6),
            (10, 6),
            (12, 6),
            (14, 6),
            (16, 6),
            (8, 8),
            (10, 8),
            (12, 8),
            (14, 8),
            (16, 8),
            (4, 8),
            (6, 10),
            (8, 10),
            (10, 10),
            (12, 10),
        ):
            yield f"cell16x8_{kind}_r10_pxgrow{px}x{py}", dilate_bool_xy(base, px, py)
        for hx, hy in ((1, 0), (0, 1), (2, 0), (0, 2), (1, 1), (2, 1), (1, 2)):
            grown = dilate_bool_xy(active, hx, hy)
            yield f"cell16x8_{kind}_r10_cellgrow{hx}x{hy}", expand_cells(
                grown, gray.shape, 16, 8
            )


def active_prune_candidate_masks(gray, stats_cache):
    for kind in ("bright8", "bright12", "bright16"):
        active = cell_active(gray, stats_cache, 16, 8, kind, 10)
        for mode in ("edge_large", "edge_extreme", "large_extreme"):
            for min_bbox_cells in (32, 64, 96, 128, 192, 256):
                pruned = prune_active_components(active, mode, min_bbox_cells)
                base = expand_cells(pruned, gray.shape, 16, 8)
                for grow in (8, 10, 12, 16):
                    yield (
                        f"activeprune_{kind}_{mode}_{min_bbox_cells}_pxgrow{grow}",
                        dilate_bool(base, grow),
                    )


def reconstruction_candidate_masks(gray, stats_cache):
    active8 = cell_active(gray, stats_cache, 16, 8, "bright8", 10)
    active12 = cell_active(gray, stats_cache, 16, 8, "bright12", 10)
    active16 = cell_active(gray, stats_cache, 16, 8, "bright16", 10)
    masks = {
        "b8_h0": expand_cells(active8, gray.shape, 16, 8),
        "b8_h1": expand_cells(dilate_bool(active8, 1), gray.shape, 16, 8),
        "b8_px8": dilate_bool(expand_cells(active8, gray.shape, 16, 8), 8),
        "b8_px10": dilate_bool(expand_cells(active8, gray.shape, 16, 8), 10),
        "b8_px12": dilate_bool(expand_cells(active8, gray.shape, 16, 8), 12),
        "b12_h0": expand_cells(active12, gray.shape, 16, 8),
        "b12_px4": dilate_bool(expand_cells(active12, gray.shape, 16, 8), 4),
        "b12_px8": dilate_bool(expand_cells(active12, gray.shape, 16, 8), 8),
        "b16_h0": expand_cells(active16, gray.shape, 16, 8),
        "b16_px4": dilate_bool(expand_cells(active16, gray.shape, 16, 8), 4),
        "b16_px8": dilate_bool(expand_cells(active16, gray.shape, 16, 8), 8),
    }
    for seed_name in ("b16_h0", "b16_px4", "b12_h0", "b12_px4"):
        for support_name in ("b8_h1", "b8_px8", "b8_px10", "b8_px12"):
            rec = keep_support_components_touching_seed(masks[support_name], masks[seed_name])
            yield f"recon_{seed_name}_in_{support_name}", rec
            for grow in (2, 4, 6):
                yield f"recon_{seed_name}_in_{support_name}_grow{grow}", dilate_bool(rec, grow)
            for shrink_bbox in (0.04, 0.08):
                yield (
                    f"recon_{seed_name}_in_{support_name}_shrink_b{int(shrink_bbox * 100)}",
                    shrink_large_components(rec, masks[seed_name], shrink_bbox, shrink_bbox * 0.6),
                )


def bridge_candidate_masks(gray, stats_cache):
    active8 = cell_active(gray, stats_cache, 16, 8, "bright8", 10)
    active12 = cell_active(gray, stats_cache, 16, 8, "bright12", 10)
    active16 = cell_active(gray, stats_cache, 16, 8, "bright16", 10)
    bases = {
        "b8_px10": dilate_bool(expand_cells(active8, gray.shape, 16, 8), 10),
        "b8_px12": dilate_bool(expand_cells(active8, gray.shape, 16, 8), 12),
        "b12_px10": dilate_bool(expand_cells(active12, gray.shape, 16, 8), 10),
        "b12_px12": dilate_bool(expand_cells(active12, gray.shape, 16, 8), 12),
        "b16_px10": dilate_bool(expand_cells(active16, gray.shape, 16, 8), 10),
        "b16_h1": expand_cells(dilate_bool(active16, 1), gray.shape, 16, 8),
    }
    for base_name, base in bases.items():
        for kw, kh in ((3, 3), (5, 3), (3, 5), (7, 3), (3, 7)):
            yield f"bridge_{base_name}_open{kw}x{kh}", bridge_open(base, kw, kh)
            for grow in (2, 4, 6):
                yield (
                    f"bridge_{base_name}_erode{kw}x{kh}_regrow{grow}",
                    erode_then_limited_regrow(base, kw, kh, grow),
                )


def reconstruction_open_candidate_masks(gray, stats_cache):
    active8 = cell_active(gray, stats_cache, 16, 8, "bright8", 10)
    active12 = cell_active(gray, stats_cache, 16, 8, "bright12", 10)
    active16 = cell_active(gray, stats_cache, 16, 8, "bright16", 10)
    bases = {
        "b8_px10": dilate_bool(expand_cells(active8, gray.shape, 16, 8), 10),
        "b8_px12": dilate_bool(expand_cells(active8, gray.shape, 16, 8), 12),
        "b12_px10": dilate_bool(expand_cells(active12, gray.shape, 16, 8), 10),
        "b12_px12": dilate_bool(expand_cells(active12, gray.shape, 16, 8), 12),
        "b16_px10": dilate_bool(expand_cells(active16, gray.shape, 16, 8), 10),
        "b16_px12": dilate_bool(expand_cells(active16, gray.shape, 16, 8), 12),
        "b16_h1": expand_cells(dilate_bool(active16, 1), gray.shape, 16, 8),
    }
    for base_name, base in bases.items():
        for kw, kh in ((3, 3), (5, 3), (3, 5), (5, 5), (7, 3), (3, 7), (7, 5), (5, 7)):
            yield (
                f"reconopen_{base_name}_{kw}x{kh}",
                opening_by_reconstruction(base, kw, kh),
            )


def occupancy_candidate_masks(gray, stats_cache):
    active12 = cell_active(gray, stats_cache, 16, 8, "bright12", 10)
    active16 = cell_active(gray, stats_cache, 16, 8, "bright16", 10)
    base12 = expand_cells(active12, gray.shape, 16, 8)
    base16 = expand_cells(active16, gray.shape, 16, 8)
    current = dilate_bool(base16, 12)
    recall_heavy = dilate_bool(base12, 12)
    grad9 = local_contrast_mask(gray, 4, 12, "gradient")
    tb17 = local_contrast_mask(gray, 8, 9, "tophat_blackhat")

    evidence_sources = {
        "seed16": base16,
        "seed12": base12,
        "seed16_grad": base16 | (current & dilate_bool(grad9, 3)),
        "seed16_tb": base16 | (current & dilate_bool(tb17, 3)),
        "seed12_grad": base12 | (recall_heavy & dilate_bool(grad9, 3)),
    }
    bases = {
        "b16px12": (current, base16),
        "b12px12": (recall_heavy, base12),
    }

    for base_name, (candidate, seed) in bases.items():
        for ev_name, evidence in evidence_sources.items():
            if base_name.startswith("b16") and ev_name.startswith("seed12"):
                continue
            if base_name.startswith("b12") and ev_name.startswith("seed16"):
                continue
            for win_w, win_h in ((64, 64), (96, 64), (128, 64), (128, 96)):
                for occ_frac, ev_frac in ((0.35, 0.035), (0.45, 0.035), (0.45, 0.055), (0.55, 0.055)):
                    for protect in (4, 8):
                        yield (
                            f"occ_{base_name}_{ev_name}_w{win_w}x{win_h}_o{int(occ_frac*100)}_e{int(ev_frac*1000)}_p{protect}",
                            local_occupancy_prune(
                                candidate,
                                seed,
                                evidence,
                                win_w,
                                win_h,
                                occ_frac,
                                ev_frac,
                                protect,
                            ),
                        )
                for weak_frac, ev_frac in ((0.25, 0.035), (0.35, 0.035), (0.35, 0.055)):
                    for protect in (4, 8):
                        yield (
                            f"weakcap_{base_name}_{ev_name}_w{win_w}x{win_h}_k{int(weak_frac*100)}_e{int(ev_frac*1000)}_p{protect}",
                            local_weak_cap(
                                candidate,
                                seed,
                                evidence,
                                win_w,
                                win_h,
                                weak_frac,
                                ev_frac,
                                protect,
                            ),
                        )
            for bbox_frac in (0.04, 0.07, 0.10):
                for density in (0.08, 0.12, 0.16):
                    for protect in (4, 8):
                        yield (
                            f"compocc_{base_name}_{ev_name}_b{int(bbox_frac*100)}_d{int(density*100)}_p{protect}",
                            component_occupancy_prune(
                                candidate,
                                seed,
                                evidence,
                                bbox_frac,
                                density,
                                protect,
                            ),
                        )


def structural_refine_candidate_masks(gray, stats_cache):
    key = (16, 8)
    if key not in stats_cache:
        stats_cache[key] = tile_stats(gray, 16, 8)
    ranges, dark5, bright5, dark8, bright8, transition = stats_cache[key]
    local_range = local_cell_range(gray, 16, 8)
    variants = {
        "b16": cell_active(gray, stats_cache, 16, 8, "bright16", 10),
        "b12": cell_active(gray, stats_cache, 16, 8, "bright12", 10),
    }
    for base_name, active in variants.items():
        neigh = neighbor_count_cells(active)
        base = expand_cells(active, gray.shape, 16, 8)
        current = dilate_bool(base, 12)
        for n in (2, 3, 4):
            for lr in (12, 16, 20, 24):
                support = (neigh >= n) | (local_range >= lr)
                confirmed = active & support
                weak = active & ~support
                confirmed_mask = expand_cells(confirmed, gray.shape, 16, 8)
                weak_mask = expand_cells(weak, gray.shape, 16, 8)
                yield (
                    f"struct_{base_name}_n{n}_lr{lr}_hard_px12",
                    dilate_bool(confirmed_mask, 12),
                )
                for weak_grow in (0, 2, 4, 6):
                    yield (
                        f"struct_{base_name}_n{n}_lr{lr}_protect{weak_grow}_px12",
                        dilate_bool(confirmed_mask, 12) | dilate_bool(weak_mask, weak_grow),
                    )
            for tr in (10, 14, 18, 22):
                support = (neigh >= n) | (transition >= tr)
                confirmed = active & support
                weak = active & ~support
                confirmed_mask = expand_cells(confirmed, gray.shape, 16, 8)
                weak_mask = expand_cells(weak, gray.shape, 16, 8)
                for weak_grow in (0, 2, 4, 6):
                    yield (
                        f"struct_{base_name}_n{n}_tr{tr}_protect{weak_grow}_px12",
                        dilate_bool(confirmed_mask, 12) | dilate_bool(weak_mask, weak_grow),
                    )
        for lr in (12, 16, 20):
            for tr in (10, 14, 18):
                support = (neigh >= 3) | (local_range >= lr) | (transition >= tr)
                confirmed = active & support
                weak = active & ~support
                confirmed_mask = expand_cells(confirmed, gray.shape, 16, 8)
                weak_mask = expand_cells(weak, gray.shape, 16, 8)
                for weak_grow in (2, 4, 6):
                    yield (
                        f"struct_{base_name}_n3_lr{lr}_tr{tr}_protect{weak_grow}_px12",
                        dilate_bool(confirmed_mask, 12) | dilate_bool(weak_mask, weak_grow),
                    )


def focused_candidate_masks(gray, stats_cache):
    active16 = cell_active(gray, stats_cache, 16, 8, "bright16", 10)
    active12 = cell_active(gray, stats_cache, 16, 8, "bright12", 10)
    base16 = expand_cells(active16, gray.shape, 16, 8)
    base12 = expand_cells(active12, gray.shape, 16, 8)
    current16 = dilate_bool(base16, 12)
    current12 = dilate_bool(base12, 12)

    yield "focus_baseline_b16_px12", current16
    yield "focus_bboxsplit_a1.5_band4_depth2", projection_bbox_split(current16, 2048, 1.5, 4, 2)
    yield "focus_bboxsplit_a1.5_band4_depth1", projection_bbox_split(current16, 2048, 1.5, 4, 1)
    yield "focus_bboxsplit_a1.8_band4_depth2", projection_bbox_split(current16, 2048, 1.8, 4, 2)

    key = (16, 8)
    if key not in stats_cache:
        stats_cache[key] = tile_stats(gray, 16, 8)
    _, _, _, _, _, transition = stats_cache[key]
    local_range = local_cell_range(gray, 16, 8)

    for base_name, active, current in (("b16", active16, current16), ("b12", active12, current12)):
        neigh = neighbor_count_cells(active)
        for n, lr, weak_grow in ((4, 16, 4), (4, 20, 4), (3, 20, 4), (4, 16, 6)):
            support = (neigh >= n) | (local_range >= lr)
            confirmed = active & support
            weak = active & ~support
            refined = dilate_bool(expand_cells(confirmed, gray.shape, 16, 8), 12) | dilate_bool(
                expand_cells(weak, gray.shape, 16, 8), weak_grow
            )
            yield f"focus_struct_{base_name}_n{n}_lr{lr}_protect{weak_grow}_px12", refined
            yield (
                f"focus_struct_{base_name}_n{n}_lr{lr}_protect{weak_grow}_split",
                projection_bbox_split(refined, 2048, 1.5, 4, 2),
            )
        for n, tr, weak_grow in ((3, 18, 4), (3, 20, 4), (4, 14, 4)):
            support = (neigh >= n) | (transition >= tr)
            confirmed = active & support
            weak = active & ~support
            refined = dilate_bool(expand_cells(confirmed, gray.shape, 16, 8), 12) | dilate_bool(
                expand_cells(weak, gray.shape, 16, 8), weak_grow
            )
            yield f"focus_struct_{base_name}_n{n}_tr{tr}_protect{weak_grow}_px12", refined
            yield (
                f"focus_struct_{base_name}_n{n}_tr{tr}_protect{weak_grow}_split",
                projection_bbox_split(refined, 2048, 1.5, 4, 2),
            )


def guarded_wolf_candidate_masks(gray, stats_cache, variant_selector=None):
    sau20_closed = close_bool(dark_sauvola_mask(gray, 20, 0.15, 3), 3)
    sau6_closed = close_bool(dark_sauvola_mask(gray, 6, 0.35, 0), 3)
    wolf12_closed = close_bool(dark_wolf_mask(gray, 12, 0.20, 3), 3)
    sau20_box = fill_component_boxes(sau20_closed, 40, 0.08, 2)
    sau6_box = fill_component_boxes(sau6_closed, 40, 0.08, 2)
    cell_b16 = expand_cells(cell_active(gray, stats_cache, 16, 8, "bright16", 10), gray.shape, 16, 8)
    cell_b16_d12 = dilate_bool(cell_b16, 12)
    cell_count, _, cell_stats = cc(cell_b16_d12)
    frame_area = gray.shape[0] * gray.shape[1]
    cell_max_bbox_ratio = 0.0
    cell_max_area_ratio = 0.0
    for cell_label in range(1, cell_count):
        cell_w = int(cell_stats[cell_label, cv2.CC_STAT_WIDTH])
        cell_h = int(cell_stats[cell_label, cv2.CC_STAT_HEIGHT])
        cell_area = int(cell_stats[cell_label, cv2.CC_STAT_AREA])
        cell_max_bbox_ratio = max(cell_max_bbox_ratio, (cell_w * cell_h) / frame_area)
        cell_max_area_ratio = max(cell_max_area_ratio, cell_area / frame_area)
    cell_b16_safe45 = cell_b16_d12 if (cell_max_bbox_ratio < 0.45 and cell_max_area_ratio < 0.35) else np.zeros(gray.shape, bool)
    cell_b16_safe50 = cell_b16_d12 if (cell_max_bbox_ratio < 0.50 and cell_max_area_ratio < 0.40) else np.zeros(gray.shape, bool)
    cell_b16_safe60 = cell_b16_d12 if (cell_max_bbox_ratio < 0.60 and cell_max_area_ratio < 0.45) else np.zeros(gray.shape, bool)
    cell_b16_safe_area36 = cell_b16_d12 if cell_max_area_ratio < 0.36 else np.zeros(gray.shape, bool)
    cell_b16_active_frac = cell_active(gray, stats_cache, 16, 8, "bright16", 10).sum() / cell_active(
        gray, stats_cache, 16, 8, "bright16", 10
    ).size
    sau20_frac = int(sau20_box.sum()) / gray.size
    wolf20_grow = dilate_bool(dark_wolf_mask(gray, 20, 0.40, 3), 8)
    sau20_low_rescue = wolf20_grow if int(sau20_box.sum()) < gray.size * 0.04 else sau20_box
    sau20_tail_rescue = sau20_low_rescue if (sau20_frac < 0.05 or sau20_frac > 0.50) else np.zeros(gray.shape, bool)
    dark_evidence = wolf12_closed | sau20_closed | sau6_closed
    raw_evidence = dark_evidence | cell_b16
    structure_evidence = local_contrast_mask(gray, 8, 9, "tophat_blackhat")
    edge12_evidence = pixel_edge_mask(gray, 12)
    edge18_evidence = pixel_edge_mask(gray, 18)
    support = dilate_bool(raw_evidence, 8)

    guard_specs = (
        ("guard18p0", fill_component_boxes_contact_guarded, (0.18, 0)),
        ("guard18p1", fill_component_boxes_contact_guarded, (0.18, 1)),
        ("guard30p0", fill_component_boxes_contact_guarded, (0.30, 0)),
        ("guard30p1", fill_component_boxes_contact_guarded, (0.30, 1)),
        ("guard45p1", fill_component_boxes_contact_guarded, (0.45, 1)),
        ("guard60p1", fill_component_boxes_contact_guarded, (0.60, 1)),
        ("guard18gap0", fill_component_boxes_overlap_guarded, (0.18, 0)),
        ("guard18gap1", fill_component_boxes_overlap_guarded, (0.18, 1)),
        ("guard30gap0", fill_component_boxes_overlap_guarded, (0.30, 0)),
        ("guard30gap1", fill_component_boxes_overlap_guarded, (0.30, 1)),
        ("guard38gap0", fill_component_boxes_overlap_guarded, (0.38, 0)),
        ("guard40gap0", fill_component_boxes_overlap_guarded, (0.40, 0)),
        ("guard35gap1", fill_component_boxes_overlap_guarded, (0.35, 1)),
        ("guard40gap1", fill_component_boxes_overlap_guarded, (0.40, 1)),
        ("guard45gap0", fill_component_boxes_overlap_guarded, (0.45, 0)),
        ("guard45gap1", fill_component_boxes_overlap_guarded, (0.45, 1)),
        ("guard38line", fill_component_boxes_midline_guarded, (0.38,)),
        ("guard40line", fill_component_boxes_midline_guarded, (0.40,)),
        ("guard45line", fill_component_boxes_midline_guarded, (0.45,)),
        ("guard38rect0", fill_component_boxes_contact_guarded_rect, (0.38, 0)),
        ("guard38rect1", fill_component_boxes_contact_guarded_rect, (0.38, 1)),
        ("guard40rect0", fill_component_boxes_contact_guarded_rect, (0.40, 0)),
        ("guard40rect1", fill_component_boxes_contact_guarded_rect, (0.40, 1)),
        ("guard45rect0", fill_component_boxes_contact_guarded_rect, (0.45, 0)),
        ("guard45rect1", fill_component_boxes_contact_guarded_rect, (0.45, 1)),
        ("guard38part0", fill_component_boxes_partition_guarded, (0.38, 0)),
        ("guard38part1", fill_component_boxes_partition_guarded, (0.38, 1)),
        ("guard40part0", fill_component_boxes_partition_guarded, (0.40, 0)),
        ("guard40part1", fill_component_boxes_partition_guarded, (0.40, 1)),
        ("guard45part0", fill_component_boxes_partition_guarded, (0.45, 0)),
        ("guard45part1", fill_component_boxes_partition_guarded, (0.45, 1)),
        ("guard32seedpart0", fill_component_boxes_seed_partition_guarded, (0.32, 0)),
        ("guard32seedpart1", fill_component_boxes_seed_partition_guarded, (0.32, 1)),
        ("guard35seedpart0", fill_component_boxes_seed_partition_guarded, (0.35, 0)),
        ("guard35seedpart1", fill_component_boxes_seed_partition_guarded, (0.35, 1)),
        ("guard38seedpart0", fill_component_boxes_seed_partition_guarded, (0.38, 0)),
        ("guard38seedpart1", fill_component_boxes_seed_partition_guarded, (0.38, 1)),
        ("guard40seedpart0", fill_component_boxes_seed_partition_guarded, (0.40, 0)),
        ("guard40seedpart1", fill_component_boxes_seed_partition_guarded, (0.40, 1)),
        ("guardclip8", fill_component_boxes_support_clipped, (8,)),
        ("guardclip12", fill_component_boxes_support_clipped, (12,)),
        ("guardclip16", fill_component_boxes_support_clipped, (16,)),
    )
    guard_filter_active = bool(
        variant_selector and any(guard_name in variant_selector for guard_name, _, _ in guard_specs)
    )
    for guard_name, guard_fn, guard_args in guard_specs:
        if guard_filter_active and guard_name not in variant_selector:
            continue
        wolf_box = guard_fn(wolf12_closed, 40, 0.08, 2, *guard_args)
        wolf_frac = int(wolf_box.sum()) / gray.size
        wolf_count, _, wolf_stats = cc(wolf_box)
        wolf_components = wolf_count - 1
        wolf_areas = [int(wolf_stats[i, cv2.CC_STAT_AREA]) for i in range(1, wolf_count)]
        wolf_max_area = max(wolf_areas) if wolf_areas else 0
        wolf_row_runs = row_run_count(wolf_box)
        feature_a = (wolf_frac < 0.010) or (0 < wolf_components <= 10 and wolf_max_area < 50000) or (
            wolf_row_runs > 2000 and wolf_max_area < 30000
        )
        feature_b = feature_a or (wolf_components <= 12 and cell_b16_active_frac < 0.20)
        noisy_mid_component = (
            0.14 <= wolf_frac <= 0.27
            and wolf_max_area >= 50000
            and cell_b16_active_frac < 0.24
            and wolf_row_runs < 2000
        )

        source_options = (
            ("or_sau20tail", wolf_box | sau20_tail_rescue),
            (
                "or_b16px12_featB_or_sau20tail",
                ((wolf_box | cell_b16_d12) if feature_b else wolf_box) | sau20_tail_rescue,
            ),
            (
                "or_b16safe45px12_featB_or_sau20tail",
                ((wolf_box | cell_b16_safe45) if feature_b else wolf_box) | sau20_tail_rescue,
            ),
            (
                "or_b16safe50px12_featB_or_sau20tail",
                ((wolf_box | cell_b16_safe50) if feature_b else wolf_box) | sau20_tail_rescue,
            ),
            (
                "or_b16safe60px12_featB_or_sau20tail",
                ((wolf_box | cell_b16_safe60) if feature_b else wolf_box) | sau20_tail_rescue,
            ),
            (
                "or_b16safearea36px12_featB_or_sau20tail",
                ((wolf_box | cell_b16_safe_area36) if feature_b else wolf_box) | sau20_tail_rescue,
            ),
            (
                "or_b16safearea36px12_featB_notail",
                (wolf_box | cell_b16_safe_area36) if feature_b else wolf_box,
            ),
        )
        source_filter_active = bool(
            variant_selector and any(source_name in variant_selector for source_name, _ in source_options)
        )
        for source_name, source in source_options:
            if source_filter_active and source_name not in variant_selector:
                continue
            noisemid = sau6_box if noisy_mid_component else source
            gated = gated_shrink_large_components(noisemid, support, "broad")
            base_name = (
                f"adaptive_select_wolf12_{guard_name}_{source_name}_noisemid_gatedshrink_closed8_broad"
            )
            cleaned = remove_small_components(gated, 256)
            yield (f"{base_name}_clean256", cleaned)
            if "seedpart" in guard_name and source_name == "or_b16safearea36px12_featB_or_sau20tail":
                for bbox_ratio, seed_components, band in (
                    (0.08, 3, 1),
                    (0.08, 3, 2),
                    (0.12, 3, 1),
                    (0.12, 5, 1),
                    (0.20, 3, 1),
                ):
                    split_large = seed_partition_large_components(
                        cleaned,
                        raw_evidence,
                        min_bbox_ratio=bbox_ratio,
                        min_seed_components=seed_components,
                        boundary_band=band,
                    )
                    yield (
                        f"{base_name}_postseedpart_b{int(bbox_ratio*100):02d}_s{seed_components}_band{band}_clean256",
                        remove_small_components(split_large, 256),
                    )
                for bbox_ratio, dark_density, dark_row_run_h, grow in (
                    (0.015, 0.25, 0.80, 8),
                    (0.020, 0.30, 0.90, 8),
                    (0.030, 0.35, 1.00, 10),
                    (0.050, 0.35, 1.10, 10),
                    (0.120, 0.28, 1.80, 8),
                    (0.150, 0.28, 1.80, 8),
                    (0.180, 0.28, 1.80, 8),
                    (0.220, 0.28, 1.80, 8),
                    (0.300, 0.28, 1.80, 8),
                ):
                    compact_dark = compact_large_weak_dark_components(
                        cleaned,
                        dark_evidence,
                        min_bbox_ratio=bbox_ratio,
                        min_area=2048,
                        min_dark_density=dark_density,
                        min_dark_row_run_h=dark_row_run_h,
                        evidence_grow=grow,
                    )
                    yield (
                        f"{base_name}_darkcompact_b{int(bbox_ratio*1000):03d}_d{int(dark_density*100):02d}_r{int(dark_row_run_h*100):03d}_g{grow}_clean256",
                        remove_small_components(compact_dark, 256),
                    )
                for bbox_ratio, max_dark_density, rr_kpx, grow in (
                    (0.005, 0.15, 140.0, 8),
                    (0.010, 0.15, 140.0, 8),
                    (0.015, 0.15, 140.0, 8),
                    (0.020, 0.15, 140.0, 8),
                    (0.015, 0.18, 160.0, 8),
                    (0.020, 0.18, 160.0, 8),
                    (0.030, 0.18, 160.0, 8),
                ):
                    compact_sparse = compact_sparse_dark_components(
                        cleaned,
                        dark_evidence,
                        min_bbox_ratio=bbox_ratio,
                        min_area=2048,
                        max_dark_density=max_dark_density,
                        min_dark_row_runs_per_kpx=rr_kpx,
                        evidence_grow=grow,
                    )
                    yield (
                        f"{base_name}_sparsedark_b{int(bbox_ratio*1000):03d}_d{int(max_dark_density*100):02d}_rr{int(rr_kpx)}_g{grow}_clean256",
                        remove_small_components(compact_sparse, 256),
                    )
                for sparse_bbox, sparse_density, sparse_rr, slab_bbox in (
                    (0.005, 0.15, 140.0, 0.300),
                    (0.010, 0.15, 140.0, 0.300),
                    (0.005, 0.15, 140.0, 0.220),
                    (0.010, 0.15, 140.0, 0.220),
                    (0.015, 0.18, 160.0, 0.300),
                ):
                    compact_sparse = compact_sparse_dark_components(
                        cleaned,
                        dark_evidence,
                        min_bbox_ratio=sparse_bbox,
                        min_area=2048,
                        max_dark_density=sparse_density,
                        min_dark_row_runs_per_kpx=sparse_rr,
                        evidence_grow=8,
                    )
                    compact_both = compact_large_weak_dark_components(
                        compact_sparse,
                        dark_evidence,
                        min_bbox_ratio=slab_bbox,
                        min_area=2048,
                        min_dark_density=0.28,
                        min_dark_row_run_h=1.80,
                        evidence_grow=8,
                    )
                    yield (
                        f"{base_name}_sparsedark_b{int(sparse_bbox*1000):03d}_d{int(sparse_density*100):02d}_rr{int(sparse_rr)}_then_darkcompact_b{int(slab_bbox*1000):03d}_clean256",
                        remove_small_components(compact_both, 256),
                    )
                baseline_combo = compact_large_weak_dark_components(
                    compact_sparse_dark_components(
                        cleaned,
                        dark_evidence,
                        min_bbox_ratio=0.005,
                        min_area=2048,
                        max_dark_density=0.15,
                        min_dark_row_runs_per_kpx=140.0,
                        evidence_grow=8,
                    ),
                    dark_evidence,
                    min_bbox_ratio=0.300,
                    min_area=2048,
                    min_dark_density=0.28,
                    min_dark_row_run_h=1.80,
                    evidence_grow=8,
                )
                for component_min, area_min, bbox_ratio, edge_density, dark_density, weak, edge_dark in (
                    (46, 10000, 0.012, 0.08, 0.28, 0.12, 0.40),
                    (46, 8000, 0.012, 0.15, 0.35, 0.08, 0.55),
                    (40, 10000, 0.012, 0.08, 0.28, 0.12, 0.40),
                    (52, 8000, 0.012, 0.12, 0.32, 0.10, 0.50),
                ):
                    slabdrop = drop_low_edge_slab_components(
                        baseline_combo,
                        dark_evidence,
                        edge12_evidence,
                        frame_component_min=component_min,
                        min_area=area_min,
                        min_bbox_ratio=bbox_ratio,
                        max_edge_density=edge_density,
                        max_dark_density=dark_density,
                        min_weak_interior=weak,
                        max_edge_to_dark=edge_dark,
                    )
                    yield (
                        f"{base_name}_sparsedark_b005_d15_rr140_darkcompact_b300_edge12slabdrop_fgcomp{component_min}_b{int(bbox_ratio*1000):03d}_a{area_min}_e{int(edge_density*100):02d}_d{int(dark_density*100):02d}_w{int(weak*100):02d}_r{int(edge_dark*100):02d}_clean256",
                        remove_small_components(slabdrop, 256),
                    )
                strip_source = compact_sparse_dark_components(
                    cleaned,
                    dark_evidence,
                    min_bbox_ratio=0.005,
                    min_area=2048,
                    max_dark_density=0.15,
                    min_dark_row_runs_per_kpx=140.0,
                    evidence_grow=8,
                )
                for bbox_ratio, aspect, dark_density in (
                    (0.050, 3.0, 0.30),
                    (0.040, 3.0, 0.30),
                    (0.050, 2.6, 0.30),
                    (0.050, 3.0, 0.35),
                ):
                    strip_pruned = prune_elongated_dark_weak_strips(
                        strip_source,
                        dark_evidence,
                        min_area=2048,
                        min_bbox_ratio=bbox_ratio,
                        min_aspect=aspect,
                        max_dark_density=dark_density,
                    )
                    yield (
                        f"{base_name}_sparsedark_b005_d15_rr140_stripprune_b{int(bbox_ratio*1000):03d}_a{int(aspect*10):02d}_d{int(dark_density*100):02d}_clean256",
                        remove_small_components(strip_pruned, 256),
                    )
                    huge_compact = compact_huge_dark_weak_slabs(
                        strip_pruned,
                        dark_evidence,
                        min_area=2048,
                        min_bbox_ratio=0.498,
                        max_dark_density=0.35,
                        evidence_grow=8,
                    )
                    yield (
                        f"{base_name}_sparsedark_b005_d15_rr140_stripprune_b{int(bbox_ratio*1000):03d}_a{int(aspect*10):02d}_d{int(dark_density*100):02d}_hugecompact_b498_d35_clean256",
                        remove_small_components(huge_compact, 256),
                    )
                    for support_name, support_evidence, grow in (
                        ("darkedge", dark_evidence | edge12_evidence, 8),
                        ("darkedge", dark_evidence | edge12_evidence, 6),
                        ("darkedgestruct", dark_evidence | edge12_evidence | structure_evidence, 6),
                        ("raw", raw_evidence, 6),
                    ):
                        support_compact = compact_huge_dark_weak_slabs_to_evidence(
                            strip_pruned,
                            dark_evidence,
                            support_evidence,
                            min_area=2048,
                            min_bbox_ratio=0.498,
                            max_dark_density=0.35,
                            evidence_grow=grow,
                        )
                        yield (
                            f"{base_name}_sparsedark_b005_d15_rr140_stripprune_b{int(bbox_ratio*1000):03d}_a{int(aspect*10):02d}_d{int(dark_density*100):02d}_hugecompact_{support_name}_b498_d35_g{grow}_clean256",
                            remove_small_components(support_compact, 256),
                        )
                    for combo_source_name, combo_source in (
                        ("strip", strip_pruned),
                        ("strip_huge", huge_compact),
                    ):
                        for component_min, area_min, edge_density, edge_dark in (
                            (46, 10000, 0.08, 0.40),
                            (46, 8000, 0.12, 0.50),
                        ):
                            slabdrop = drop_low_edge_slab_components(
                                combo_source,
                                dark_evidence,
                                edge12_evidence,
                                frame_component_min=component_min,
                                min_area=area_min,
                                min_bbox_ratio=0.012,
                                max_edge_density=edge_density,
                                max_dark_density=0.28 if edge_density <= 0.08 else 0.32,
                                min_weak_interior=0.12 if edge_density <= 0.08 else 0.10,
                                max_edge_to_dark=edge_dark,
                            )
                            yield (
                                f"{base_name}_sparsedark_b005_d15_rr140_stripprune_b{int(bbox_ratio*1000):03d}_a{int(aspect*10):02d}_d{int(dark_density*100):02d}_{combo_source_name}_edge12slabdrop_fgcomp{component_min}_a{area_min}_e{int(edge_density*100):02d}_r{int(edge_dark*100):02d}_clean256",
                                remove_small_components(slabdrop, 256),
                            )
                            if combo_source_name == "strip" and component_min == 46 and area_min == 10000:
                                for seed_name, seed in (
                                    ("dark", dark_evidence),
                                    ("darkedge", dark_evidence | edge12_evidence),
                                    ("raw", raw_evidence),
                                ):
                                    for split_bbox, seed_components, band in (
                                        (0.020, 2, 1),
                                        (0.030, 2, 1),
                                        (0.050, 2, 1),
                                        (0.080, 3, 1),
                                        (0.080, 3, 2),
                                        (0.120, 3, 1),
                                    ):
                                        split = seed_partition_large_components(
                                            slabdrop,
                                            seed,
                                            min_bbox_ratio=split_bbox,
                                            min_seed_components=seed_components,
                                            boundary_band=band,
                                        )
                                        yield (
                                            f"{base_name}_sparsedark_b005_d15_rr140_stripprune_b{int(bbox_ratio*1000):03d}_a{int(aspect*10):02d}_d{int(dark_density*100):02d}_strip_edge12slabdrop_splitmerge_{seed_name}_b{int(split_bbox*1000):03d}_s{seed_components}_band{band}_clean256",
                                            remove_small_components(split, 256),
                                        )
                edge_inputs = (
                    ("e12", edge12_evidence),
                    ("e18", edge18_evidence),
                )
                edge_sources = (
                    ("base", cleaned),
                    (
                        "sparsedark",
                        compact_sparse_dark_components(
                            cleaned,
                            dark_evidence,
                            min_bbox_ratio=0.005,
                            min_area=2048,
                            max_dark_density=0.15,
                            min_dark_row_runs_per_kpx=140.0,
                            evidence_grow=8,
                        ),
                    ),
                    (
                        "combo",
                        compact_large_weak_dark_components(
                            compact_sparse_dark_components(
                                cleaned,
                                dark_evidence,
                                min_bbox_ratio=0.005,
                                min_area=2048,
                                max_dark_density=0.15,
                                min_dark_row_runs_per_kpx=140.0,
                                evidence_grow=8,
                            ),
                            dark_evidence,
                            min_bbox_ratio=0.300,
                            min_area=2048,
                            min_dark_density=0.28,
                            min_dark_row_run_h=1.80,
                            evidence_grow=8,
                        ),
                    ),
                )
                for edge_name, edge_evidence in edge_inputs:
                    for source_tag, source_mask in edge_sources:
                        for bbox_ratio, edge_density, structure_density, dark_density, rr_kpx, fill, votes in (
                            (0.005, 0.050, 0.35, 0.15, 140.0, 0.82, 2),
                            (0.005, 0.075, 0.40, 0.18, 160.0, 0.78, 2),
                            (0.010, 0.075, 0.40, 0.18, 160.0, 0.78, 2),
                            (0.015, 0.100, 0.45, 0.20, 180.0, 0.74, 3),
                        ):
                            compact_edge = compact_edge_risk_components(
                                source_mask,
                                dark_evidence,
                                edge_evidence,
                                structure_evidence,
                                min_bbox_ratio=bbox_ratio,
                                min_area=2048,
                                max_edge_density=edge_density,
                                max_structure_density=structure_density,
                                max_dark_density=dark_density,
                                min_dark_row_runs_per_kpx=rr_kpx,
                                min_fill_ratio=fill,
                                risk_votes=votes,
                                evidence_grow=8,
                            )
                            yield (
                                f"{base_name}_{source_tag}_edgerisk_{edge_name}_b{int(bbox_ratio*1000):03d}_e{int(edge_density*1000):03d}_s{int(structure_density*100):02d}_d{int(dark_density*100):02d}_rr{int(rr_kpx)}_f{int(fill*100)}_v{votes}_clean256",
                                remove_small_components(compact_edge, 256),
                            )
                for bbox_ratio, structure_density, grow in (
                    (0.005, 0.30, 8),
                    (0.010, 0.30, 8),
                    (0.015, 0.35, 8),
                    (0.020, 0.35, 8),
                    (0.030, 0.40, 8),
                ):
                    compact_structure = compact_low_structure_components(
                        cleaned,
                        structure_evidence,
                        min_bbox_ratio=bbox_ratio,
                        min_area=2048,
                        min_structure_density=structure_density,
                        evidence_grow=grow,
                    )
                    yield (
                        f"{base_name}_structcompact_b{int(bbox_ratio*1000):03d}_d{int(structure_density*100):02d}_g{grow}_clean256",
                        remove_small_components(compact_structure, 256),
                    )
                for sparse_bbox, sparse_density, sparse_rr, slab_bbox, struct_bbox, struct_density in (
                    (0.005, 0.15, 140.0, 0.300, 0.010, 0.30),
                    (0.010, 0.15, 140.0, 0.300, 0.010, 0.30),
                    (0.005, 0.15, 140.0, 0.220, 0.010, 0.30),
                    (0.005, 0.15, 140.0, 0.300, 0.020, 0.35),
                ):
                    compact_sparse = compact_sparse_dark_components(
                        cleaned,
                        dark_evidence,
                        min_bbox_ratio=sparse_bbox,
                        min_area=2048,
                        max_dark_density=sparse_density,
                        min_dark_row_runs_per_kpx=sparse_rr,
                        evidence_grow=8,
                    )
                    compact_both = compact_large_weak_dark_components(
                        compact_sparse,
                        dark_evidence,
                        min_bbox_ratio=slab_bbox,
                        min_area=2048,
                        min_dark_density=0.28,
                        min_dark_row_run_h=1.80,
                        evidence_grow=8,
                    )
                    compact_all = compact_low_structure_components(
                        compact_both,
                        structure_evidence,
                        min_bbox_ratio=struct_bbox,
                        min_area=2048,
                        min_structure_density=struct_density,
                        evidence_grow=8,
                    )
                    yield (
                        f"{base_name}_sparsedark_b{int(sparse_bbox*1000):03d}_d{int(sparse_density*100):02d}_rr{int(sparse_rr)}_darkcompact_b{int(slab_bbox*1000):03d}_struct_b{int(struct_bbox*1000):03d}_d{int(struct_density*100):02d}_clean256",
                        remove_small_components(compact_all, 256),
                    )
            if "part" in guard_name and source_name == "or_b16safearea36px12_featB_or_sau20tail":
                for bbox_ratio, density, grow in (
                    (0.030, 0.10, 10),
                    (0.045, 0.08, 12),
                    (0.060, 0.06, 14),
                ):
                    compact = compact_low_evidence_components(
                        cleaned,
                        raw_evidence,
                        large_bbox_ratio=bbox_ratio,
                        min_evidence_density=density,
                        evidence_grow=grow,
                    )
                    yield (
                        f"{base_name}_compactlowev_b{int(bbox_ratio*1000):03d}_d{int(density*100):02d}_g{grow}_clean256",
                        remove_small_components(compact, 256),
                    )
            if guard_name == "guard45gap1" and source_name == "or_b16safearea36px12_featB_or_sau20tail":
                for ratio in (0.25, 0.35, 0.45):
                    for split_band in (1, 2):
                        split = projection_split_then_regrow(
                            gated,
                            min_area=4096,
                            min_extent=96,
                            trough_ratio=ratio,
                            band=split_band,
                            depth=2,
                            regrow=1,
                        )
                        yield (
                            f"adaptive_select_wolf12_{guard_name}_{source_name}_noisemid_gatedshrink_closed8_broad_projsplit_r{int(ratio*100):02d}_b{split_band}_d2_rg1_clean256",
                            remove_small_components(split, 256),
                        )

    def build_direct_branch(wolf_box, cell_source):
        wolf_frac = int(wolf_box.sum()) / gray.size
        wolf_count, _, wolf_stats = cc(wolf_box)
        wolf_components = wolf_count - 1
        wolf_areas = [int(wolf_stats[i, cv2.CC_STAT_AREA]) for i in range(1, wolf_count)]
        wolf_max_area = max(wolf_areas) if wolf_areas else 0
        wolf_row_runs = row_run_count(wolf_box)
        feature_a = (wolf_frac < 0.010) or (0 < wolf_components <= 10 and wolf_max_area < 50000) or (
            wolf_row_runs > 2000 and wolf_max_area < 30000
        )
        feature_b = feature_a or (wolf_components <= 12 and cell_b16_active_frac < 0.20)
        noisy_mid_component = (
            0.14 <= wolf_frac <= 0.27
            and wolf_max_area >= 50000
            and cell_b16_active_frac < 0.24
            and wolf_row_runs < 2000
        )
        source = ((wolf_box | cell_source) if feature_b else wolf_box) | sau20_tail_rescue
        noisemid = sau6_box if noisy_mid_component else source
        return remove_small_components(
            gated_shrink_large_components(noisemid, support, "broad"), 256
        )

    if (not variant_selector) or "adaptive_select_wolf12_hybridrepair" in variant_selector:
        clean_wolf = fill_component_boxes_overlap_guarded(wolf12_closed, 40, 0.08, 2, 0.35, 1)
        repair_wolf = fill_component_boxes_seed_partition_guarded(wolf12_closed, 40, 0.08, 2, 0.38, 1)
        clean_gated = build_direct_branch(clean_wolf, cell_b16_safe45)
        repair_gated = build_direct_branch(repair_wolf, cell_b16_safe_area36)
        for min_area, min_new, density, bbox_ratio, area_ratio, cover in (
            (256, 96, 0.08, 0.060, 0.035, 3),
            (256, 160, 0.10, 0.045, 0.028, 4),
            (512, 128, 0.08, 0.050, 0.030, 3),
            (512, 192, 0.12, 0.040, 0.025, 4),
        ):
            repaired = add_repair_components(
                clean_gated,
                repair_gated,
                raw_evidence,
                min_area=min_area,
                min_new_area=min_new,
                min_evidence_density=density,
                max_bbox_ratio=bbox_ratio,
                max_area_ratio=area_ratio,
                cover_dilate=cover,
            )
            yield (
                f"adaptive_select_wolf12_hybridrepair_gap35safe45_seed38area36_a{min_area}_n{min_new}_d{int(density*100)}_b{int(bbox_ratio*1000):03d}_ar{int(area_ratio*1000):03d}_c{cover}_clean256",
                remove_small_components(repaired, 256),
            )

    if (not variant_selector) or "adaptive_select_wolf12_adaptivebranch" in variant_selector:
        clean_wolf = fill_component_boxes_overlap_guarded(wolf12_closed, 40, 0.08, 2, 0.35, 1)
        seed_wolf = fill_component_boxes_seed_partition_guarded(wolf12_closed, 40, 0.08, 2, 0.38, 1)
        clean_mask = build_direct_branch(clean_wolf, cell_b16_safe45)
        seed_mask = build_direct_branch(seed_wolf, cell_b16_safe_area36)
        seed_shape = mask_shape_summary(seed_mask)
        clean_shape = mask_shape_summary(clean_mask)
        for bbox_threshold in (0.22, 0.30, 0.38, 0.45):
            use_clean = seed_shape["max_bbox_ratio"] >= bbox_threshold
            yield (
                f"adaptive_select_wolf12_adaptivebranch_seed38area36_else_gap35safe45_maxbbox{int(bbox_threshold*100):02d}_clean256",
                clean_mask if use_clean else seed_mask,
            )
        for bbox_threshold, area_threshold in ((0.30, 0.18), (0.38, 0.18), (0.30, 0.22)):
            use_clean = (
                seed_shape["max_bbox_ratio"] >= bbox_threshold
                and seed_shape["area_ratio"] >= area_threshold
            )
            yield (
                f"adaptive_select_wolf12_adaptivebranch_seed38area36_else_gap35safe45_maxbbox{int(bbox_threshold*100):02d}_area{int(area_threshold*100):02d}_clean256",
                clean_mask if use_clean else seed_mask,
            )
        for bbox_threshold in (0.30, 0.38):
            use_clean = (
                seed_shape["max_bbox_ratio"] >= bbox_threshold
                and clean_shape["max_bbox_ratio"] < seed_shape["max_bbox_ratio"] * 0.90
            )
            yield (
                f"adaptive_select_wolf12_adaptivebranch_seed38area36_else_gap35safe45_maxbbox{int(bbox_threshold*100):02d}_cleanimproves_clean256",
                clean_mask if use_clean else seed_mask,
            )
        for bbox_threshold, small_bbox, area_delta in (
            (0.30, 0.050, 0.015),
            (0.30, 0.060, 0.025),
            (0.38, 0.050, 0.015),
            (0.38, 0.060, 0.025),
        ):
            seed_area_inflated = (
                seed_shape["max_bbox_ratio"] <= small_bbox
                and seed_shape["area_ratio"] >= 0.30
                and seed_shape["area_ratio"] - clean_shape["area_ratio"] >= area_delta
            )
            use_clean = seed_shape["max_bbox_ratio"] >= bbox_threshold or seed_area_inflated
            yield (
                f"adaptive_select_wolf12_adaptivebranch_seed38area36_else_gap35safe45_maxbbox{int(bbox_threshold*100):02d}_smallbbox{int(small_bbox*1000):03d}_darea{int(area_delta*1000):03d}_clean256",
                clean_mask if use_clean else seed_mask,
            )


def focused_splitmerge_candidate_masks(gray, stats_cache):
    sau20_closed = close_bool(dark_sauvola_mask(gray, 20, 0.15, 3), 3)
    sau6_closed = close_bool(dark_sauvola_mask(gray, 6, 0.35, 0), 3)
    wolf12_closed = close_bool(dark_wolf_mask(gray, 12, 0.20, 3), 3)
    sau20_box = fill_component_boxes(sau20_closed, 40, 0.08, 2)
    sau6_box = fill_component_boxes(sau6_closed, 40, 0.08, 2)
    cell_b16 = expand_cells(cell_active(gray, stats_cache, 16, 8, "bright16", 10), gray.shape, 16, 8)
    cell_b16_d12 = dilate_bool(cell_b16, 12)
    cell_count, _, cell_stats = cc(cell_b16_d12)
    frame_area = gray.shape[0] * gray.shape[1]
    cell_max_area_ratio = 0.0
    for cell_label in range(1, cell_count):
        cell_area = int(cell_stats[cell_label, cv2.CC_STAT_AREA])
        cell_max_area_ratio = max(cell_max_area_ratio, cell_area / frame_area)
    cell_b16_safe_area36 = cell_b16_d12 if cell_max_area_ratio < 0.36 else np.zeros(gray.shape, bool)
    cell_b16_active = cell_active(gray, stats_cache, 16, 8, "bright16", 10)
    cell_b16_active_frac = cell_b16_active.sum() / cell_b16_active.size

    sau20_frac = int(sau20_box.sum()) / gray.size
    wolf20_grow = dilate_bool(dark_wolf_mask(gray, 20, 0.40, 3), 8)
    sau20_low_rescue = wolf20_grow if int(sau20_box.sum()) < gray.size * 0.04 else sau20_box
    sau20_tail_rescue = sau20_low_rescue if (sau20_frac < 0.05 or sau20_frac > 0.50) else np.zeros(gray.shape, bool)

    dark_evidence = wolf12_closed | sau20_closed | sau6_closed
    raw_evidence = dark_evidence | cell_b16
    edge12_evidence = pixel_edge_mask(gray, 12)
    support = dilate_bool(raw_evidence, 8)

    wolf_box = fill_component_boxes_seed_partition_guarded(wolf12_closed, 40, 0.08, 2, 0.32, 3)
    wolf_box = clip_shadow_like_frame_slabs(wolf_box, gray, raw_evidence)
    wolf_frac = int(wolf_box.sum()) / gray.size
    wolf_count, _, wolf_stats = cc(wolf_box)
    wolf_components = wolf_count - 1
    wolf_areas = [int(wolf_stats[i, cv2.CC_STAT_AREA]) for i in range(1, wolf_count)]
    wolf_max_area = max(wolf_areas) if wolf_areas else 0
    wolf_row_runs = row_run_count(wolf_box)
    feature_a = (wolf_frac < 0.010) or (0 < wolf_components <= 10 and wolf_max_area < 50000) or (
        wolf_row_runs > 2000 and wolf_max_area < 30000
    )
    feature_b = feature_a or (wolf_components <= 12 and cell_b16_active_frac < 0.20)
    noisy_mid_component = (
        0.14 <= wolf_frac <= 0.27
        and wolf_max_area >= 50000
        and cell_b16_active_frac < 0.24
        and wolf_row_runs < 2000
    )
    source = ((wolf_box | cell_b16_safe_area36) if feature_b else wolf_box) | sau20_tail_rescue
    noisemid = sau6_box if noisy_mid_component else source
    gated = gated_shrink_large_components(noisemid, support, "broad")
    cleaned = remove_small_components(gated, 256)
    sparse = compact_sparse_dark_components(
        cleaned,
        dark_evidence,
        min_bbox_ratio=0.005,
        min_area=2048,
        max_dark_density=0.15,
        min_dark_row_runs_per_kpx=140.0,
        evidence_grow=8,
    )
    strip = prune_elongated_dark_weak_strips(
        sparse,
        dark_evidence,
        min_area=2048,
        min_bbox_ratio=0.050,
        min_aspect=3.0,
        max_dark_density=0.35,
    )
    strip_edge = drop_low_edge_slab_components(
        strip,
        dark_evidence,
        edge12_evidence,
        frame_component_min=46,
        min_area=10000,
        min_bbox_ratio=0.012,
        max_edge_density=0.08,
        max_dark_density=0.28,
        min_weak_interior=0.12,
        max_edge_to_dark=0.40,
    )

    base_name = "focused_splitmerge_guard32seedpart3_m8open5_shadowcliptb20_safearea36_stripedge"
    yield f"{base_name}_base_clean256", remove_small_components(strip_edge, 256)
    seed_options = (
        ("dark", dark_evidence),
        ("darkedge", dark_evidence | edge12_evidence),
        ("raw", raw_evidence),
    )
    for seed_name, seed in seed_options:
        for split_bbox, seed_components, band in (
            (0.030, 2, 1),
            (0.050, 2, 1),
            (0.080, 3, 1),
            (0.120, 3, 1),
        ):
            split = seed_partition_large_components(
                strip_edge,
                seed,
                min_bbox_ratio=split_bbox,
                min_seed_components=seed_components,
                boundary_band=band,
            )
            yield (
                f"{base_name}_{seed_name}_b{int(split_bbox*1000):03d}_s{seed_components}_band{band}_clean256",
                remove_small_components(split, 256),
            )
    for support_name, support_mask in (
        ("support", support),
        ("darkedge", dark_evidence | edge12_evidence),
        ("raw", raw_evidence),
    ):
        for min_area, min_extent, band, trough, support_trough, depth in (
            (4096, 96, 2, 0.25, 0.25, 1),
            (4096, 96, 3, 0.30, 0.30, 1),
            (4096, 96, 3, 0.35, 0.30, 2),
            (2048, 64, 2, 0.25, 0.25, 1),
            (2048, 64, 3, 0.30, 0.30, 1),
        ):
            split = projection_grid_split_evidence(
                strip_edge,
                support_mask,
                min_area=min_area,
                min_extent=min_extent,
                band=band,
                trough_ratio=trough,
                support_trough_ratio=support_trough,
                depth=depth,
            )
            yield (
                f"{base_name}_projsplit_{support_name}_a{min_area}_e{min_extent}_b{band}_t{int(trough*100):02d}_st{int(support_trough*100):02d}_d{depth}_clean256",
                remove_small_components(split, 256),
            )
    for min_bbox in (0.090, 0.120, 0.150, 0.250, 0.350):
        split = projection_grid_split_evidence_gated(
            strip_edge,
            support,
            min_area=4096,
            min_extent=96,
            min_bbox_ratio=min_bbox,
            band=3,
            trough_ratio=0.35,
            support_trough_ratio=0.30,
            depth=2,
        )
        yield (
            f"{base_name}_projsplitgated_support_a4096_e96_mb{int(min_bbox*1000):03d}_b3_t35_st30_d2_clean256",
            remove_small_components(split, 256),
        )
    for min_bbox in (0.090, 0.120, 0.150, 0.250):
        split = projection_grid_split_evidence_gated(
            strip_edge,
            support,
            min_area=2048,
            min_extent=64,
            min_bbox_ratio=min_bbox,
            band=3,
            trough_ratio=0.30,
            support_trough_ratio=0.30,
            depth=1,
        )
        yield (
            f"{base_name}_projsplitgated_support_a2048_e64_mb{int(min_bbox*1000):03d}_b3_t30_st30_d1_clean256",
            remove_small_components(split, 256),
        )
    large_split = projection_grid_split_evidence_gated(
        strip_edge,
        support,
        min_area=4096,
        min_extent=96,
        min_bbox_ratio=0.150,
        band=3,
        trough_ratio=0.35,
        support_trough_ratio=0.30,
        depth=2,
    )
    for min_bbox, max_bbox, fill, support_density in (
        (0.025, 0.080, 0.75, 0.85),
        (0.020, 0.080, 0.80, 0.85),
        (0.025, 0.120, 0.78, 0.86),
        (0.080, 0.140, 0.80, 0.85),
    ):
        small_split = projection_grid_split_evidence_windowed(
            large_split,
            support,
            min_area=2048,
            min_extent=64,
            min_bbox_ratio=min_bbox,
            max_bbox_ratio=max_bbox,
            min_fill_ratio=fill,
            max_fill_ratio=1.0,
            min_support_density=support_density,
            allow_touching_frame=False,
            band=3,
            trough_ratio=0.30,
            support_trough_ratio=0.30,
            depth=1,
        )
        yield (
            f"{base_name}_projsplitgated_mb150_then_smallnonedge_mb{int(min_bbox*1000):03d}_{int(max_bbox*1000):03d}_f{int(fill*100):02d}_s{int(support_density*100):02d}_clean256",
            remove_small_components(small_split, 256),
        )
    small_nonedge = projection_grid_split_evidence_windowed(
        large_split,
        support,
        min_area=2048,
        min_extent=64,
        min_bbox_ratio=0.025,
        max_bbox_ratio=0.080,
        min_fill_ratio=0.75,
        max_fill_ratio=1.0,
        min_support_density=0.85,
        allow_touching_frame=False,
        band=3,
        trough_ratio=0.30,
        support_trough_ratio=0.30,
        depth=1,
    )
    for max_fill, support_trough in ((0.65, 0.45), (0.62, 0.45), (0.65, 0.55)):
        medium_touch = projection_grid_split_evidence_windowed(
            small_nonedge,
            support,
            min_area=2048,
            min_extent=48,
            min_bbox_ratio=0.100,
            max_bbox_ratio=0.150,
            min_fill_ratio=0.52,
            max_fill_ratio=max_fill,
            min_support_density=0.85,
            allow_touching_frame=True,
            band=3,
            trough_ratio=0.45,
            support_trough_ratio=support_trough,
            depth=1,
        )
        yield (
            f"{base_name}_projsplitgated_mb150_smallnonedge_cap002touch_fmax{int(max_fill*100):02d}_st{int(support_trough*100):02d}_clean256",
            remove_small_components(medium_touch, 256),
        )
    for seed_name, seed in (
        ("dark", dark_evidence),
        ("raw", raw_evidence),
    ):
        m8_split = seed_partition_windowed_components(
            small_nonedge,
            seed,
            min_area=2048,
            min_bbox_ratio=0.085,
            max_bbox_ratio=0.110,
            min_fill_ratio=0.80,
            max_fill_ratio=0.90,
            min_support_density=0.20 if seed_name == "dark" else 0.70,
            allow_touching_frame=False,
            min_seed_components=3,
            boundary_band=1,
        )
        m8_clean = remove_small_components(open_bool(m8_split, 2), 256)
        yield (
            f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_clean256",
            m8_clean,
        )
        if seed_name == "dark":
            cell_tb = cell_b16 & local_contrast_mask(gray, 8, 9, "tophat_blackhat")
            anchored = add_anchored_shape_components(
                m8_clean,
                cell_tb,
                dark_evidence,
                min_area=2048,
                max_bbox_ratio=0.015,
                min_fill_ratio=0.35,
                max_fill_ratio=0.90,
                min_aspect=0.60,
                max_aspect=1.80,
                min_overlap=32,
                max_overlap_fraction=0.60,
                max_run_guard_runs_per_kpx=30.0,
                anchor_dilate=0,
            )
            yield (
                f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_anchcelltb_a2048_bb15_f35_90_ar60_180_ovf60_darkrr30_clean256",
                remove_small_components(anchored, 256),
            )
            grad_soft = local_contrast_mask(gray, 8, 10, "gradient")
            abs_soft = local_contrast_mask(gray, 8, 6, "absmean")
            tb_soft = local_contrast_mask(gray, 8, 9, "tophat_blackhat")
            soft_contrast = cell_b16 & (grad_soft | abs_soft | tb_soft)
            soft_anchored = add_anchored_shape_components(
                anchored,
                soft_contrast,
                dark_evidence,
                min_area=2048,
                max_bbox_ratio=0.015,
                min_fill_ratio=0.35,
                max_fill_ratio=0.92,
                min_aspect=0.55,
                max_aspect=1.90,
                min_overlap=32,
                max_overlap_fraction=0.88,
                max_run_guard_runs_per_kpx=42.0,
                anchor_dilate=0,
            )
            yield (
                f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_anchsoft_a2048_bb15_f35_92_ar55_190_ovf88_darkrr42_clean256",
                remove_small_components(soft_anchored, 256),
            )
            soft_touch_split = projection_grid_split(
                soft_anchored,
                min_area=4096,
                min_extent=96,
                band=10,
                trough_ratio=0.28,
                depth=3,
                require_touching_frame=True,
            )
            yield (
                f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_anchsoft_a2048_bb15_f35_92_ar55_190_ovf88_darkrr42_touchsplit_t28_b10_d3_clean256",
                remove_small_components(soft_touch_split, 256),
            )
            for repair_name, repair_mask in (
                ("anchgradabs", cell_b16 & grad_soft & abs_soft),
                ("anchgradtb", cell_b16 & grad_soft & tb_soft),
                ("anchgrad_combo", cell_b16 & grad_soft & (abs_soft | tb_soft)),
            ):
                repaired = add_anchored_shape_components(
                    anchored,
                    repair_mask,
                    dark_evidence,
                    min_area=2048,
                    max_bbox_ratio=0.015,
                    min_fill_ratio=0.35,
                    max_fill_ratio=0.90,
                    min_aspect=0.60,
                    max_aspect=1.80,
                    min_overlap=32,
                    max_overlap_fraction=0.80,
                    max_run_guard_runs_per_kpx=36.0,
                    anchor_dilate=0,
                )
                yield (
                    f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_{repair_name}_a2048_bb15_f35_90_ar60_180_ovf80_darkrr36_clean256",
                    remove_small_components(repaired, 256),
                )
                repaired_touch_split = projection_grid_split(
                    repaired,
                    min_area=4096,
                    min_extent=96,
                    band=10,
                    trough_ratio=0.28,
                    depth=3,
                    require_touching_frame=True,
                )
                yield (
                    f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_{repair_name}_a2048_bb15_f35_90_ar60_180_ovf80_darkrr36_touchsplit_t28_b10_d3_clean256",
                    remove_small_components(repaired_touch_split, 256),
                )
            plain_split = projection_grid_split(
                anchored,
                min_area=4096,
                min_extent=96,
                band=8,
                trough_ratio=0.25,
                depth=3,
            )
            yield (
                f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_anchcelltb_a2048_bb15_f35_90_ar60_180_ovf60_darkrr30_plainsplit_t25_b8_d3_clean256",
                remove_small_components(plain_split, 256),
            )
            touch_split = projection_grid_split(
                anchored,
                min_area=4096,
                min_extent=96,
                band=8,
                trough_ratio=0.25,
                depth=3,
                require_touching_frame=True,
            )
            yield (
                f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_anchcelltb_a2048_bb15_f35_90_ar60_180_ovf60_darkrr30_touchsplit_t25_b8_d3_clean256",
                remove_small_components(touch_split, 256),
            )
            touch_split_b10 = projection_grid_split(
                anchored,
                min_area=4096,
                min_extent=96,
                band=10,
                trough_ratio=0.28,
                depth=3,
                require_touching_frame=True,
            )
            yield (
                f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_anchcelltb_a2048_bb15_f35_90_ar60_180_ovf60_darkrr30_touchsplit_t28_b10_d3_clean256",
                remove_small_components(touch_split_b10, 256),
            )
            first_cut_band = anchored & ~touch_split_b10
            for cut_dilate, max_new_area, max_bbox, min_dark, min_abs in (
                (4, 1536, 0.080, 0.10, 0.35),
                (6, 2048, 0.080, 0.10, 0.35),
                (8, 3072, 0.100, 0.10, 0.35),
                (8, 3072, 0.100, 0.30, 0.20),
            ):
                cut_repaired = add_cut_band_repair_pixels(
                    touch_split_b10,
                    cell_b16 & grad_soft & abs_soft,
                    first_cut_band,
                    dark_evidence,
                    abs_soft,
                    grad_soft,
                    min_area=512,
                    max_area=20000,
                    max_bbox_ratio=max_bbox,
                    min_cut_overlap=24,
                    cut_dilate=cut_dilate,
                    min_new_area=32,
                    max_new_area=max_new_area,
                    max_added_fraction=0.35,
                    min_dark_density=min_dark,
                    min_abs_density=min_abs,
                    min_grad_density=0.75,
                )
                yield (
                    f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_anchcelltb_a2048_bb15_f35_90_ar60_180_ovf60_darkrr30_touchsplit_t28_b10_d3_cutrepair_cd{cut_dilate}_new{max_new_area}_bb{int(max_bbox*1000):03d}_dark{int(min_dark*100):02d}_abs{int(min_abs*100):02d}_clean256",
                    remove_small_components(cut_repaired, 256),
                )
                cut_repaired_border = projection_grid_split(
                    cut_repaired,
                    min_area=4096,
                    min_extent=96,
                    band=10,
                    trough_ratio=0.35,
                    depth=2,
                    edge_margin_frac=0.02,
                    require_touching_frame=True,
                )
                cut_repaired_border_elong = add_elongated_repair_components(
                    cut_repaired_border,
                    dark_evidence,
                    dark_evidence,
                    abs_soft,
                    grad_soft,
                    min_area=512,
                    max_area=6000,
                    max_bbox_ratio=0.0085,
                    min_fill_ratio=0.65,
                    min_aspect_long=2.5,
                    min_dark_density=0.45,
                    min_abs_density=0.0,
                    min_grad_density=0.75,
                    anchor_dilate=16,
                    min_overlap=24,
                )
                yield (
                    f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_anchcelltb_a2048_bb15_f35_90_ar60_180_ovf60_darkrr30_touchsplit_t28_b10_d3_cutrepair_cd{cut_dilate}_new{max_new_area}_bb{int(max_bbox*1000):03d}_dark{int(min_dark*100):02d}_abs{int(min_abs*100):02d}_then_t35_b10_d2_em02_elongrepair_bb085_dark45_abs00_clean256",
                    remove_small_components(cut_repaired_border_elong, 256),
                )
            for max_bbox, min_dark, min_abs in ((0.006, 0.45, 0.00), (0.006, 0.30, 0.35), (0.0085, 0.45, 0.00), (0.0085, 0.30, 0.35)):
                elongated = add_elongated_repair_components(
                    touch_split_b10,
                    dark_evidence,
                    dark_evidence,
                    abs_soft,
                    grad_soft,
                    min_area=512,
                    max_area=6000,
                    max_bbox_ratio=max_bbox,
                    min_fill_ratio=0.65,
                    min_aspect_long=2.5,
                    min_dark_density=min_dark,
                    min_abs_density=min_abs,
                    min_grad_density=0.75,
                    anchor_dilate=16,
                    min_overlap=24,
                )
                yield (
                    f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_anchcelltb_a2048_bb15_f35_90_ar60_180_ovf60_darkrr30_touchsplit_t28_b10_d3_elongrepair_bb{int(max_bbox*10000):03d}_dark{int(min_dark*100):02d}_abs{int(min_abs*100):02d}_clean256",
                    remove_small_components(elongated, 256),
                )
            for edge_margin, trough_ratio in ((0.05, 0.28), (0.05, 0.35), (0.02, 0.28), (0.02, 0.35)):
                border_split = projection_grid_split(
                    anchored,
                    min_area=4096,
                    min_extent=96,
                    band=10,
                    trough_ratio=trough_ratio,
                    depth=3,
                    edge_margin_frac=edge_margin,
                    require_touching_frame=True,
                )
                yield (
                    f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_anchcelltb_a2048_bb15_f35_90_ar60_180_ovf60_darkrr30_touchsplit_t{int(trough_ratio*100):02d}_b10_d3_em{int(edge_margin*100):02d}_clean256",
                    remove_small_components(border_split, 256),
                )
                two_stage_border_split = projection_grid_split(
                    touch_split_b10,
                    min_area=4096,
                    min_extent=96,
                    band=10,
                    trough_ratio=trough_ratio,
                    depth=2,
                    edge_margin_frac=edge_margin,
                    require_touching_frame=True,
                )
                yield (
                    f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_anchcelltb_a2048_bb15_f35_90_ar60_180_ovf60_darkrr30_touchsplit_t28_b10_d3_then_t{int(trough_ratio*100):02d}_b10_d2_em{int(edge_margin*100):02d}_clean256",
                    remove_small_components(two_stage_border_split, 256),
                )
                if edge_margin == 0.02 and trough_ratio == 0.35:
                    for support_trough in (0.20, 0.30, 0.40, 0.55, 0.65, 0.75, 0.90):
                        support_touch_split = projection_grid_split_evidence_gated(
                            touch_split_b10,
                            support,
                            min_area=4096,
                            min_extent=96,
                            min_bbox_ratio=0.015,
                            band=10,
                            trough_ratio=0.35,
                            support_trough_ratio=support_trough,
                            depth=2,
                            edge_margin_frac=0.02,
                            require_touching_frame=True,
                        )
                        yield (
                            f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_anchcelltb_a2048_bb15_f35_90_ar60_180_ovf60_darkrr30_touchsplit_t28_b10_d3_then_supsplit_t35_st{int(support_trough*100):02d}_b10_d2_em02_clean256",
                            remove_small_components(support_touch_split, 256),
                        )
                        support_touch_elongated = add_elongated_repair_components(
                            support_touch_split,
                            dark_evidence,
                            dark_evidence,
                            abs_soft,
                            grad_soft,
                            min_area=512,
                            max_area=6000,
                            max_bbox_ratio=0.0085,
                            min_fill_ratio=0.65,
                            min_aspect_long=2.5,
                            min_dark_density=0.45,
                            min_abs_density=0.0,
                            min_grad_density=0.75,
                            anchor_dilate=16,
                            min_overlap=24,
                        )
                        yield (
                            f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_anchcelltb_a2048_bb15_f35_90_ar60_180_ovf60_darkrr30_touchsplit_t28_b10_d3_then_supsplit_t35_st{int(support_trough*100):02d}_b10_d2_em02_elongrepair_bb085_dark45_abs00_clean256",
                            remove_small_components(support_touch_elongated, 256),
                        )
                        if support_trough in (0.55, 0.65, 0.75):
                            for max_fill, min_abs, max_area in (
                                (0.98, 0.40, 1800),
                                (0.95, 0.40, 1800),
                                (0.98, 0.50, 1800),
                                (0.98, 0.40, 1200),
                            ):
                                delta_hybrid = add_delta_components_by_shape(
                                    two_stage_border_split,
                                    support_touch_split,
                                    grad_soft,
                                    abs_soft,
                                    min_area=300,
                                    max_area=max_area,
                                    min_fill=0.70,
                                    max_fill=max_fill,
                                    max_aspect_long=5.0,
                                    min_grad_density=0.94,
                                    min_abs_density=min_abs,
                                    allow_touching_frame=False,
                                )
                                delta_hybrid_elongated = add_elongated_repair_components(
                                    delta_hybrid,
                                    dark_evidence,
                                    dark_evidence,
                                    abs_soft,
                                    grad_soft,
                                    min_area=512,
                                    max_area=6000,
                                    max_bbox_ratio=0.0085,
                                    min_fill_ratio=0.65,
                                    min_aspect_long=2.5,
                                    min_dark_density=0.45,
                                    min_abs_density=0.0,
                                    min_grad_density=0.75,
                                    anchor_dilate=16,
                                    min_overlap=24,
                                )
                                yield (
                                    f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_anchcelltb_a2048_bb15_f35_90_ar60_180_ovf60_darkrr30_touchsplit_t28_b10_d3_then_t35_b10_d2_em02_supdelta_st{int(support_trough*100):02d}_a300_{max_area}_f70_{int(max_fill*100):02d}_g94_abs{int(min_abs*100):02d}_elongrepair_bb085_dark45_abs00_clean256",
                                    remove_small_components(delta_hybrid_elongated, 256),
                                )
                                if (
                                    support_trough == 0.55
                                    and max_area == 1800
                                    and abs(max_fill - 0.98) < 0.001
                                    and abs(min_abs - 0.40) < 0.001
                                ):
                                    edge_repair_source = dark_evidence & grad_soft
                                    for edge_name, edge_min_area, edge_max_area, edge_min_bbox, edge_max_bbox, edge_min_fill, edge_min_aspect, edge_max_aspect, edge_min_dark, edge_min_abs, edge_min_grad in (
                                        ("edgedarkstrict", 512, 6000, 0.0003, 0.0090, 0.75, 2.2, 8.0, 0.55, 0.00, 0.70),
                                        ("edgedarkabs", 512, 6000, 0.0003, 0.0090, 0.70, 2.2, 8.0, 0.30, 0.35, 0.75),
                                        ("edgelooseabs", 256, 7000, 0.0002, 0.0120, 0.65, 2.0, 9.0, 0.20, 0.35, 0.75),
                                        ("edgelooseclean", 512, 7000, 0.0002, 0.0120, 0.65, 2.0, 8.5, 0.20, 0.35, 0.75),
                                        ("edgelowdark", 256, 5000, 0.0002, 0.0060, 0.80, 2.0, 7.0, 0.10, 0.35, 0.75),
                                    ):
                                        edge_repaired = add_touching_elongated_components(
                                            delta_hybrid_elongated,
                                            edge_repair_source,
                                            dark_evidence,
                                            abs_soft,
                                            grad_soft,
                                            min_area=edge_min_area,
                                            max_area=edge_max_area,
                                            min_bbox_ratio=edge_min_bbox,
                                            max_bbox_ratio=edge_max_bbox,
                                            min_fill_ratio=edge_min_fill,
                                            min_aspect_long=edge_min_aspect,
                                            max_aspect_long=edge_max_aspect,
                                            min_dark_density=edge_min_dark,
                                            min_abs_density=edge_min_abs,
                                            min_grad_density=edge_min_grad,
                                        )
                                        yield (
                                            f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_anchcelltb_a2048_bb15_f35_90_ar60_180_ovf60_darkrr30_touchsplit_t28_b10_d3_then_t35_b10_d2_em02_supdelta_st55_a300_1800_f70_98_g94_abs40_elongrepair_bb085_dark45_abs00_{edge_name}_clean256",
                                            remove_small_components(edge_repaired, 256),
                                        )
                                        if edge_name == "edgelooseclean":
                                            dark_grad_refined = add_refined_dark_gradient_repair(
                                                edge_repaired,
                                                edge_repair_source,
                                                dark_evidence,
                                                abs_soft,
                                                grad_soft,
                                                tb_soft,
                                                cell_b16,
                                            )
                                            yield (
                                                f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_anchcelltb_a2048_bb15_f35_90_ar60_180_ovf60_darkrr30_touchsplit_t28_b10_d3_then_t35_b10_d2_em02_supdelta_st55_a300_1800_f70_98_g94_abs40_elongrepair_bb085_dark45_abs00_edgelooseclean_darkgradrefined_clean256",
                                                remove_small_components(dark_grad_refined, 256),
                                            )
                                            mild_source = grad_soft & abs_soft & (
                                                tb_soft | cell_b16 | dark_evidence
                                            )
                                            dark_grad_mild = add_mild_local_contrast_repair(
                                                dark_grad_refined,
                                                mild_source,
                                                abs_soft,
                                                grad_soft,
                                                tb_soft,
                                                cell_b16,
                                            )
                                            yield (
                                                f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_anchcelltb_a2048_bb15_f35_90_ar60_180_ovf60_darkrr30_touchsplit_t28_b10_d3_then_t35_b10_d2_em02_supdelta_st55_a300_1800_f70_98_g94_abs40_elongrepair_bb085_dark45_abs00_edgelooseclean_darkgradrefined_mildlocal_clean256",
                                                remove_small_components(dark_grad_mild, 256),
                                            )
                                            mild_support = dark_evidence | cell_b16 | (
                                                grad_soft & (abs_soft | tb_soft)
                                            )
                                            dark_grad_mild_touch_split = projection_grid_split_evidence_gated(
                                                dark_grad_mild,
                                                mild_support,
                                                min_area=12000,
                                                min_extent=96,
                                                min_bbox_ratio=0.020,
                                                band=6,
                                                trough_ratio=0.28,
                                                support_trough_ratio=0.35,
                                                depth=1,
                                                edge_margin_frac=0.03,
                                                require_touching_frame=True,
                                            )
                                            yield (
                                                f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_anchcelltb_a2048_bb15_f35_90_ar60_180_ovf60_darkrr30_touchsplit_t28_b10_d3_then_t35_b10_d2_em02_supdelta_st55_a300_1800_f70_98_g94_abs40_elongrepair_bb085_dark45_abs00_edgelooseclean_darkgradrefined_mildlocal_touchsplit_clean256",
                                                remove_small_components(dark_grad_mild_touch_split, 256),
                                            )
                                            low_dark_grad_fill = fill_low_dark_high_gradient_taglike_components(
                                                dark_grad_mild_touch_split,
                                                dark_evidence,
                                                abs_soft,
                                                grad_soft,
                                                tb_soft,
                                                cell_b16,
                                            )
                                            yield (
                                                f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_anchcelltb_a2048_bb15_f35_90_ar60_180_ovf60_darkrr30_touchsplit_t28_b10_d3_then_t35_b10_d2_em02_supdelta_st55_a300_1800_f70_98_g94_abs40_elongrepair_bb085_dark45_abs00_edgelooseclean_darkgradrefined_mildlocal_touchsplit_lowdarkgradfill_clean256",
                                                remove_small_components(low_dark_grad_fill, 256),
                                            )
                                            low_dark_grad_edge_fill = fill_frame_touching_elongated_tag_strips(
                                                low_dark_grad_fill,
                                                dark_evidence,
                                                abs_soft,
                                                grad_soft,
                                                tb_soft,
                                                cell_b16,
                                            )
                                            yield (
                                                f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_anchcelltb_a2048_bb15_f35_90_ar60_180_ovf60_darkrr30_touchsplit_t28_b10_d3_then_t35_b10_d2_em02_supdelta_st55_a300_1800_f70_98_g94_abs40_elongrepair_bb085_dark45_abs00_edgelooseclean_darkgradrefined_mildlocal_touchsplit_lowdarkgradfill_edgefill_clean256",
                                                remove_small_components(low_dark_grad_edge_fill, 256),
                                            )
                                            low_dark_grad_strip_fill = fill_internal_elongated_tag_strips(
                                                low_dark_grad_edge_fill,
                                                dark_evidence,
                                                abs_soft,
                                                grad_soft,
                                                tb_soft,
                                                cell_b16,
                                            )
                                            yield (
                                                f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_anchcelltb_a2048_bb15_f35_90_ar60_180_ovf60_darkrr30_touchsplit_t28_b10_d3_then_t35_b10_d2_em02_supdelta_st55_a300_1800_f70_98_g94_abs40_elongrepair_bb085_dark45_abs00_edgelooseclean_darkgradrefined_mildlocal_touchsplit_lowdarkgradfill_edgefill_stripfill_clean256",
                                                remove_small_components(low_dark_grad_strip_fill, 256),
                                            )
                                            stripfill_open3 = remove_small_components(
                                                open_bool(low_dark_grad_strip_fill, 1), 256
                                            )
                                            yield (
                                                f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_anchcelltb_a2048_bb15_f35_90_ar60_180_ovf60_darkrr30_touchsplit_t28_b10_d3_then_t35_b10_d2_em02_supdelta_st55_a300_1800_f70_98_g94_abs40_elongrepair_bb085_dark45_abs00_edgelooseclean_darkgradrefined_mildlocal_touchsplit_lowdarkgradfill_edgefill_stripfill_open3_clean256",
                                                stripfill_open3,
                                            )
                                            stripfill_open3_small1600 = remove_small_components(
                                                prune_small_low_evidence_components(
                                                    stripfill_open3,
                                                    dark_evidence,
                                                    abs_soft,
                                                    tb_soft,
                                                    cell_b16,
                                                    max_area=1600,
                                                    max_dark_density=0.36,
                                                    max_abs_density=0.45,
                                                    max_tb_density=0.30,
                                                    max_cell_density=0.50,
                                                ),
                                                256,
                                            )
                                            yield (
                                                f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_anchcelltb_a2048_bb15_f35_90_ar60_180_ovf60_darkrr30_touchsplit_t28_b10_d3_then_t35_b10_d2_em02_supdelta_st55_a300_1800_f70_98_g94_abs40_elongrepair_bb085_dark45_abs00_edgelooseclean_darkgradrefined_mildlocal_touchsplit_lowdarkgradfill_edgefill_stripfill_open3_small1600weak4_clean256",
                                                stripfill_open3_small1600,
                                            )
                                            yield (
                                                f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_anchcelltb_a2048_bb15_f35_90_ar60_180_ovf60_darkrr30_touchsplit_t28_b10_d3_then_t35_b10_d2_em02_supdelta_st55_a300_1800_f70_98_g94_abs40_elongrepair_bb085_dark45_abs00_edgelooseclean_darkgradrefined_mildlocal_touchsplit_lowdarkgradfill_edgefill_stripfill_open3_small1600weak4_coretouchbb18d35_clean256",
                                                remove_small_components(
                                                    core_cleanup_large_frame_components(
                                                        stripfill_open3_small1600,
                                                        min_bbox_ratio=0.18,
                                                        min_area=50000,
                                                        core_dist=3.5,
                                                        expand_radius=1,
                                                    ),
                                                    256,
                                                ),
                                            )
                                            inner_source = grad_soft & abs_soft & (tb_soft | cell_b16 | dark_evidence)
                                            inner_strip = add_inner_shape_components(
                                                edge_repaired,
                                                inner_source,
                                                dark_evidence,
                                                abs_soft,
                                                grad_soft,
                                                tb_soft,
                                                cell_b16,
                                                min_area=512,
                                                max_area=2600,
                                                min_bbox_ratio=0.0015,
                                                max_bbox_ratio=0.0035,
                                                min_fill_ratio=0.65,
                                                max_fill_ratio=0.88,
                                                min_aspect_long=3.0,
                                                max_aspect_long=5.0,
                                                min_dark_density=0.65,
                                                min_abs_density=0.85,
                                                min_grad_density=0.95,
                                                min_tb_density=0.90,
                                                min_cell_density=0.80,
                                                min_new_area=256,
                                                max_new_area=2600,
                                            )
                                            yield (
                                                f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_anchcelltb_a2048_bb15_f35_90_ar60_180_ovf60_darkrr30_touchsplit_t28_b10_d3_then_t35_b10_d2_em02_supdelta_st55_a300_1800_f70_98_g94_abs40_elongrepair_bb085_dark45_abs00_edgelooseclean_innerstrip_clean256",
                                                remove_small_components(inner_strip, 256),
                                            )
                                            dark_inner_strip = add_inner_shape_components(
                                                edge_repaired,
                                                edge_repair_source,
                                                dark_evidence,
                                                abs_soft,
                                                grad_soft,
                                                tb_soft,
                                                cell_b16,
                                                min_area=1200,
                                                max_area=2300,
                                                min_bbox_ratio=0.0020,
                                                max_bbox_ratio=0.0035,
                                                min_fill_ratio=0.55,
                                                max_fill_ratio=0.80,
                                                min_aspect_long=3.0,
                                                max_aspect_long=4.6,
                                                min_dark_density=0.90,
                                                min_abs_density=0.90,
                                                min_grad_density=0.95,
                                                min_tb_density=0.90,
                                                min_cell_density=0.85,
                                                min_new_area=256,
                                                max_new_area=2300,
                                            )
                                            yield (
                                                f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_anchcelltb_a2048_bb15_f35_90_ar60_180_ovf60_darkrr30_touchsplit_t28_b10_d3_then_t35_b10_d2_em02_supdelta_st55_a300_1800_f70_98_g94_abs40_elongrepair_bb085_dark45_abs00_edgelooseclean_darkinnerstrip_clean256",
                                                remove_small_components(dark_inner_strip, 256),
                                            )
                                            inner_square = add_inner_shape_components(
                                                edge_repaired,
                                                inner_source,
                                                dark_evidence,
                                                abs_soft,
                                                grad_soft,
                                                tb_soft,
                                                cell_b16,
                                                min_area=2048,
                                                max_area=6500,
                                                min_bbox_ratio=0.0035,
                                                max_bbox_ratio=0.0075,
                                                min_fill_ratio=0.70,
                                                max_fill_ratio=0.90,
                                                min_aspect_long=1.0,
                                                max_aspect_long=1.25,
                                                min_dark_density=0.05,
                                                min_abs_density=0.55,
                                                min_grad_density=0.90,
                                                min_tb_density=0.45,
                                                min_cell_density=0.45,
                                                min_new_area=256,
                                                max_new_area=2500,
                                            )
                                            yield (
                                                f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_anchcelltb_a2048_bb15_f35_90_ar60_180_ovf60_darkrr30_touchsplit_t28_b10_d3_then_t35_b10_d2_em02_supdelta_st55_a300_1800_f70_98_g94_abs40_elongrepair_bb085_dark45_abs00_edgelooseclean_innersquare_clean256",
                                                remove_small_components(inner_square, 256),
                                            )
                                            inner_both = add_inner_shape_components(
                                                inner_strip,
                                                inner_source,
                                                dark_evidence,
                                                abs_soft,
                                                grad_soft,
                                                tb_soft,
                                                cell_b16,
                                                min_area=2048,
                                                max_area=6500,
                                                min_bbox_ratio=0.0035,
                                                max_bbox_ratio=0.0075,
                                                min_fill_ratio=0.70,
                                                max_fill_ratio=0.90,
                                                min_aspect_long=1.0,
                                                max_aspect_long=1.25,
                                                min_dark_density=0.05,
                                                min_abs_density=0.55,
                                                min_grad_density=0.90,
                                                min_tb_density=0.45,
                                                min_cell_density=0.45,
                                                min_new_area=256,
                                                max_new_area=2500,
                                            )
                                            yield (
                                                f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_anchcelltb_a2048_bb15_f35_90_ar60_180_ovf60_darkrr30_touchsplit_t28_b10_d3_then_t35_b10_d2_em02_supdelta_st55_a300_1800_f70_98_g94_abs40_elongrepair_bb085_dark45_abs00_edgelooseclean_innerstrip_square_clean256",
                                                remove_small_components(inner_both, 256),
                                            )
                    for split_min_bbox in (0.08, 0.10, 0.12):
                        large_only_border_split = projection_grid_split(
                            touch_split_b10,
                            min_area=4096,
                            min_extent=96,
                            band=10,
                            trough_ratio=trough_ratio,
                            depth=2,
                            edge_margin_frac=edge_margin,
                            require_touching_frame=True,
                            min_bbox_ratio=split_min_bbox,
                        )
                        yield (
                            f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_anchcelltb_a2048_bb15_f35_90_ar60_180_ovf60_darkrr30_touchsplit_t28_b10_d3_then_t35_b10_d2_em02_mb{int(split_min_bbox*1000):03d}_clean256",
                            remove_small_components(large_only_border_split, 256),
                        )
                        for max_bbox, min_dark, min_abs in ((0.0085, 0.45, 0.00), (0.0085, 0.30, 0.35)):
                            large_only_elongated = add_elongated_repair_components(
                                large_only_border_split,
                                dark_evidence,
                                dark_evidence,
                                abs_soft,
                                grad_soft,
                                min_area=512,
                                max_area=6000,
                                max_bbox_ratio=max_bbox,
                                min_fill_ratio=0.65,
                                min_aspect_long=2.5,
                                min_dark_density=min_dark,
                                min_abs_density=min_abs,
                                min_grad_density=0.75,
                                anchor_dilate=16,
                                min_overlap=24,
                            )
                            yield (
                                f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_anchcelltb_a2048_bb15_f35_90_ar60_180_ovf60_darkrr30_touchsplit_t28_b10_d3_then_t35_b10_d2_em02_mb{int(split_min_bbox*1000):03d}_elongrepair_bb{int(max_bbox*10000):03d}_dark{int(min_dark*100):02d}_abs{int(min_abs*100):02d}_clean256",
                                remove_small_components(large_only_elongated, 256),
                            )
                    for max_bbox, min_dark, min_abs in ((0.006, 0.45, 0.00), (0.006, 0.30, 0.35), (0.0085, 0.45, 0.00), (0.0085, 0.30, 0.35)):
                        elongated_after_border = add_elongated_repair_components(
                            two_stage_border_split,
                            dark_evidence,
                            dark_evidence,
                            abs_soft,
                            grad_soft,
                            min_area=512,
                            max_area=6000,
                            max_bbox_ratio=max_bbox,
                            min_fill_ratio=0.65,
                            min_aspect_long=2.5,
                            min_dark_density=min_dark,
                            min_abs_density=min_abs,
                            min_grad_density=0.75,
                            anchor_dilate=16,
                            min_overlap=24,
                        )
                        yield (
                            f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_anchcelltb_a2048_bb15_f35_90_ar60_180_ovf60_darkrr30_touchsplit_t28_b10_d3_then_t35_b10_d2_em02_elongrepair_bb{int(max_bbox*10000):03d}_dark{int(min_dark*100):02d}_abs{int(min_abs*100):02d}_clean256",
                            remove_small_components(elongated_after_border, 256),
                        )
            post_split_gradabs = add_anchored_shape_components(
                touch_split_b10,
                cell_b16 & grad_soft & abs_soft,
                dark_evidence,
                min_area=2048,
                max_bbox_ratio=0.015,
                min_fill_ratio=0.35,
                max_fill_ratio=0.90,
                min_aspect=0.60,
                max_aspect=1.80,
                min_overlap=32,
                max_overlap_fraction=0.80,
                max_run_guard_runs_per_kpx=36.0,
                anchor_dilate=0,
            )
            yield (
                f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_anchcelltb_a2048_bb15_f35_90_ar60_180_ovf60_darkrr30_touchsplit_t28_b10_d3_postgradabs_a2048_bb15_f35_90_ar60_180_ovf80_darkrr36_clean256",
                remove_small_components(post_split_gradabs, 256),
            )
            for add_dilate, max_new_area, max_added_fraction in (
                (8, 2048, 0.40),
                (12, 3072, 0.48),
                (16, 4096, 0.55),
                (24, 6144, 0.65),
            ):
                near_repair = add_near_anchor_repair_pixels(
                    touch_split_b10,
                    cell_b16 & grad_soft & abs_soft,
                    dark_evidence,
                    min_area=2048,
                    max_bbox_ratio=0.015,
                    min_fill_ratio=0.35,
                    max_fill_ratio=0.90,
                    min_aspect=0.60,
                    max_aspect=1.80,
                    min_overlap=32,
                    max_run_guard_runs_per_kpx=36.0,
                    anchor_dilate=0,
                    add_dilate=add_dilate,
                    min_new_area=64,
                    max_new_area=max_new_area,
                    max_added_fraction=max_added_fraction,
                )
                yield (
                    f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_{seed_name}_anchcelltb_a2048_bb15_f35_90_ar60_180_ovf60_darkrr30_touchsplit_t28_b10_d3_neargradabs_ad{add_dilate}_new{max_new_area}_frac{int(max_added_fraction*100):02d}_clean256",
                    remove_small_components(near_repair, 256),
                )
        cap002_split = seed_partition_windowed_components(
            small_nonedge,
            seed,
            min_area=2048,
            min_bbox_ratio=0.120,
            max_bbox_ratio=0.145,
            min_fill_ratio=0.55,
            max_fill_ratio=0.65,
            min_support_density=0.15 if seed_name == "dark" else 0.70,
            allow_touching_frame=True,
            min_seed_components=3,
            boundary_band=1,
        )
        yield (
            f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_cap002_{seed_name}_clean256",
            remove_small_components(cap002_split, 256),
        )
        both_split = seed_partition_windowed_components(
            m8_split,
            seed,
            min_area=2048,
            min_bbox_ratio=0.120,
            max_bbox_ratio=0.145,
            min_fill_ratio=0.55,
            max_fill_ratio=0.65,
            min_support_density=0.15 if seed_name == "dark" else 0.70,
            allow_touching_frame=True,
            min_seed_components=3,
            boundary_band=1,
        )
        yield (
            f"{base_name}_projsplitgated_mb150_smallnonedge_seedwindow_m8_cap002_{seed_name}_clean256",
            remove_small_components(both_split, 256),
        )


def candidate_masks(gray, variant_contains=None):
    stats_cache = {}
    if variant_contains and (
        "splitmerge" in variant_contains
        or "projsplit" in variant_contains
        or "smallnonedge" in variant_contains
        or "cap002touch" in variant_contains
        or "seedwindow" in variant_contains
    ):
        yield from focused_splitmerge_candidate_masks(gray, stats_cache)
        return
    if variant_contains and (
        "strip_edge12slabdrop" in variant_contains
        or "strip_huge_edge12slabdrop" in variant_contains
        or "stripedge" in variant_contains
    ):
        yield from guarded_wolf_candidate_masks(
            gray,
            stats_cache,
            "guard38seedpart1_or_b16safearea36px12_featB_or_sau20tail_strip_edge12slabdrop",
        )
        return
    if variant_contains and "edgerisk" in variant_contains:
        yield from guarded_wolf_candidate_masks(
            gray,
            stats_cache,
            "guard38seedpart1_or_b16safearea36px12_featB_or_sau20tail_edgerisk",
        )
        return
    if variant_contains and "edge12slabdrop" in variant_contains:
        yield from guarded_wolf_candidate_masks(
            gray,
            stats_cache,
            "guard38seedpart1_or_b16safearea36px12_featB_or_sau20tail_edge12slabdrop",
        )
        return
    if variant_contains and "stripprune" in variant_contains:
        yield from guarded_wolf_candidate_masks(
            gray,
            stats_cache,
            "guard38seedpart1_or_b16safearea36px12_featB_or_sau20tail_stripprune",
        )
        return
    if variant_contains and (
        "hugecompact_darkedge" in variant_contains
        or "hugecompact_darkedgestruct" in variant_contains
        or "hugecompact_raw" in variant_contains
    ):
        yield from guarded_wolf_candidate_masks(
            gray,
            stats_cache,
            "guard38seedpart1_or_b16safearea36px12_featB_or_sau20tail_hugecompact",
        )
        return
    if variant_contains and (
        "adaptive_select_wolf12_guard" in variant_contains
        or "adaptive_select_wolf12_hybridrepair" in variant_contains
        or "adaptive_select_wolf12_adaptivebranch" in variant_contains
    ):
        yield from guarded_wolf_candidate_masks(gray, stats_cache, variant_contains)
        return
    if variant_contains and "adaptive_" in variant_contains:
        yield from adaptive_threshold_candidate_masks(gray, stats_cache)
        return
    if variant_contains and "focus_" in variant_contains:
        yield from focused_candidate_masks(gray, stats_cache)
        return
    if variant_contains and "struct_" in variant_contains:
        yield from structural_refine_candidate_masks(gray, stats_cache)
        return
    if variant_contains and ("occ_" in variant_contains or "weakcap" in variant_contains or "compocc" in variant_contains):
        yield from occupancy_candidate_masks(gray, stats_cache)
        return
    if variant_contains and "reconopen" in variant_contains:
        yield from reconstruction_open_candidate_masks(gray, stats_cache)
        return
    if variant_contains and "bridge" in variant_contains:
        yield from bridge_candidate_masks(gray, stats_cache)
        return
    if variant_contains and "activeprune" in variant_contains:
        yield from active_prune_candidate_masks(gray, stats_cache)
        return
    if variant_contains and "recon" in variant_contains:
        yield from reconstruction_candidate_masks(gray, stats_cache)
        return
    if variant_contains and (
        "grow" in variant_contains or "shrink" in variant_contains or "sep" in variant_contains
    ):
        yield from bright_growth_candidate_masks(gray, stats_cache)
        return
    if variant_contains and "bright" in variant_contains:
        yield from bright_cell_candidate_masks(gray, stats_cache)
        return
    if variant_contains and (
        "black" in variant_contains or "cellh1_and" in variant_contains or "cellh0_and" in variant_contains
    ):
        yield from blackhat_candidate_masks(gray, stats_cache)
        return

    edge_cache = {}
    yield "cell16x8_mixed8_r10_h0", cell_mask(gray, stats_cache, 16, 8, "mixed8", 10, 0)
    yield "cell16x8_mixed8_r10_h1", cell_mask(gray, stats_cache, 16, 8, "mixed8", 10, 1)
    yield "cell16x8_range12_h0", cell_mask(gray, stats_cache, 16, 8, "range", 12, 0)
    yield "cell16x16_mixed8_r10_h0", cell_mask(gray, stats_cache, 16, 16, "mixed8", 10, 0)
    yield "cell32x8_mixed8_r10_h0", cell_mask(gray, stats_cache, 32, 8, "mixed8", 10, 0)
    for kind in ("bright8", "bright12", "bright16"):
        for halo_cells in (0, 1, 2):
            yield (
                f"cell16x8_{kind}_r10_h{halo_cells}",
                cell_mask(gray, stats_cache, 16, 8, kind, 10, halo_cells),
            )
            yield (
                f"cell16x16_{kind}_r10_h{halo_cells}",
                cell_mask(gray, stats_cache, 16, 16, kind, 10, halo_cells),
            )

    for delta in (5, 7, 9):
        for min_h_edges, min_v_edges in ((3, 2), (5, 3), (8, 4), (10, 5)):
            yield (
                f"edge16x8_d{delta}_hv{min_h_edges}_{min_v_edges}_r10_h1",
                edge_cell_mask(
                    gray,
                    stats_cache,
                    edge_cache,
                    16,
                    8,
                    delta,
                    min_h_edges,
                    min_v_edges,
                    10,
                    1,
                ),
            )
        for min_h_edges, min_v_edges in ((8, 8), (12, 10), (18, 14), (24, 18)):
            yield (
                f"edge16x16_d{delta}_hv{min_h_edges}_{min_v_edges}_r10_h1",
                edge_cell_mask(
                    gray,
                    stats_cache,
                    edge_cache,
                    16,
                    16,
                    delta,
                    min_h_edges,
                    min_v_edges,
                    10,
                    1,
                ),
            )

    gradient9 = local_contrast_mask(gray, 4, 12, "gradient")
    gradient17 = local_contrast_mask(gray, 8, 14, "gradient")
    both9 = local_contrast_mask(gray, 4, 7, "tophat_blackhat")
    both17 = local_contrast_mask(gray, 8, 9, "tophat_blackhat")
    abs17 = local_contrast_mask(gray, 8, 7, "absmean")
    yield "gradient9_thr12", gradient9
    yield "gradient17_thr14", gradient17
    yield "tophat_blackhat9_thr7", both9
    yield "tophat_blackhat17_thr9", both17
    yield "absmean17_thr7", abs17

    cell = cell_mask(gray, stats_cache, 16, 8, "mixed8", 10, 0)
    yield "cell16x8_or_tb17", cell | both17
    yield "cell16x8_and_grad17_dilate1", dilate_bool(cell & gradient17, 1)
    yield "tb17_open1", open_bool(both17, 1)
    yield "tb17_open1_close2", close_bool(open_bool(both17, 1), 2)
    yield "tb17_clean20", remove_small_components(both17, 20)
    yield "tb17_clean40_close1", close_bool(remove_small_components(both17, 40), 1)
    yield "grad17_clean40", remove_small_components(gradient17, 40)
    yield "cell16x8_or_tb17_clean40", remove_small_components(cell | both17, 40)

    for radius in (1, 2, 3, 4):
        closed = close_bool(gradient17, radius)
        yield f"grad17_close{radius}", closed
        yield f"grad17_clean40_close{radius}", close_bool(remove_small_components(gradient17, 40), radius)
        yield f"grad17_close{radius}_clean80", remove_small_components(closed, 80)
        for density in (0.25, 0.35, 0.50):
            yield (
                f"grad17_close{radius}_ev{int(density * 100):02d}",
                prune_components_by_evidence(closed, gradient17, 80, density, 0.04, density * 1.50),
            )
    for radius in (2, 3, 4):
        closed = close_bool(both17, radius)
        yield f"tb17_close{radius}_clean80", remove_small_components(closed, 80)
    for radius, min_area, pad in ((2, 40, 1), (3, 60, 2), (4, 80, 2)):
        closed = close_bool(gradient17, radius)
        yield (
            f"grad17_close{radius}_boxes_a{min_area}_p{pad}",
            fill_component_boxes(closed, min_area, 0.08, pad),
        )


def score_candidate(candidate, solid, marker, solid_labels, solid_stats, solid_count):
    candidate = candidate.astype(bool)
    solid = solid.astype(bool)
    # The expected dark-module mask is rasterized independently from the solid tag
    # mask, so clamp it to the solid support before scoring to avoid contradictory
    # marker-true/solid-false pixels.
    marker = marker.astype(bool) & solid

    tp = int((candidate & solid).sum())
    fp = int((candidate & ~solid).sum())
    fn = int((~candidate & solid).sum())
    solid_precision, solid_recall, solid_f1 = fscore(tp, fp, fn)

    mtp = int((candidate & marker).sum())
    mfp = int((candidate & ~marker).sum())
    mfn = int((~candidate & marker).sum())
    marker_precision, marker_recall, marker_f1 = fscore(mtp, mfp, mfn)

    solid_pixels = max(1, int(solid.sum()))
    marker_pixels = max(1, int(marker.sum()))
    candidate_pixels = int(candidate.sum())
    solid_runs = max(1, row_run_count(solid))
    candidate_runs = row_run_count(candidate)
    candidate_count, candidate_labels, candidate_stats = cc(candidate)

    safe_solid = dilate_bool(solid, 3)
    far_fp = int((candidate & ~safe_solid).sum())

    missed_components = 0
    weak_components = 0
    for label in range(1, solid_count):
        area = int(solid_stats[label, cv2.CC_STAT_AREA])
        if area == 0:
            continue
        covered = int((candidate & (solid_labels == label)).sum())
        coverage = covered / area
        if coverage < 0.35:
            missed_components += 1
        elif coverage < 0.70:
            weak_components += 1

    merged_components = 0
    merged_extra_tags = 0
    noise_components = 0
    large_noise_components = 0
    overlap_noisy_components = 0
    overlap_large_fp_components = 0
    overlap_fp_ratio_accum = 0.0
    max_component_fp_fraction = 0.0
    max_component_overlapped_tags = 0
    max_component_excess = 1.0
    max_component_bbox_ratio = 0.0
    max_component_area_ratio = 0.0
    slab_component_count = 0
    pure_noise_area = 0
    excess_area_ratio_accum = 0.0
    excess_area_components = 0
    frame_area = candidate.shape[0] * candidate.shape[1]
    for label in range(1, candidate_count):
        x = int(candidate_stats[label, cv2.CC_STAT_LEFT])
        y = int(candidate_stats[label, cv2.CC_STAT_TOP])
        w = int(candidate_stats[label, cv2.CC_STAT_WIDTH])
        h = int(candidate_stats[label, cv2.CC_STAT_HEIGHT])
        area = int(candidate_stats[label, cv2.CC_STAT_AREA])
        if area == 0:
            continue
        bbox_ratio = (w * h) / frame_area
        area_ratio = area / frame_area
        max_component_bbox_ratio = max(max_component_bbox_ratio, bbox_ratio)
        max_component_area_ratio = max(max_component_area_ratio, area_ratio)
        comp = candidate_labels[y : y + h, x : x + w] == label
        solid_crop = solid_labels[y : y + h, x : x + w]
        solid_bool_crop = solid[y : y + h, x : x + w]
        fp_pixels = int((comp & ~solid_bool_crop).sum())
        fp_fraction = fp_pixels / max(1, area)
        max_component_fp_fraction = max(max_component_fp_fraction, fp_fraction)
        overlapped = np.unique(solid_crop[comp])
        overlapped = overlapped[overlapped != 0]
        if overlapped.size == 0:
            noise_components += 1
            pure_noise_area += area
            if area >= 128:
                large_noise_components += 1
            continue
        max_component_overlapped_tags = max(max_component_overlapped_tags, int(overlapped.size))
        if overlapped.size > 1:
            merged_components += 1
            merged_extra_tags += int(overlapped.size - 1)
        golden_area = sum(int(solid_stats[int(g), cv2.CC_STAT_AREA]) for g in overlapped)
        component_excess = area / max(1, golden_area)
        max_component_excess = max(max_component_excess, component_excess)
        if overlapped.size >= 8 or (
            overlapped.size >= 4 and (bbox_ratio >= 0.12 or component_excess >= 2.0)
        ):
            slab_component_count += 1
        if fp_pixels >= 128 and fp_fraction >= 0.35:
            overlap_noisy_components += 1
        if golden_area > 0:
            fp_to_gold = fp_pixels / golden_area
            overlap_fp_ratio_accum += fp_to_gold
            if fp_to_gold >= 1.0 and fp_pixels >= 256:
                overlap_large_fp_components += 1
        if golden_area > 0 and area > golden_area:
            excess_area_ratio_accum += area / golden_area
            excess_area_components += 1

    avg_component_excess = (
        excess_area_ratio_accum / excess_area_components if excess_area_components else 1.0
    )
    pixel_ratio = candidate_pixels / solid_pixels
    run_ratio = candidate_runs / solid_runs
    component_ratio = max(0, candidate_count - 1) / max(1, solid_count - 1)
    far_fp_ratio = far_fp / solid_pixels
    noise_component_ratio = noise_components / max(1, solid_count - 1)
    marker_density_ratio = candidate_pixels / marker_pixels
    pure_noise_area_ratio = pure_noise_area / solid_pixels

    score = (
        solid_recall * 700.0
        + marker_recall * 180.0
        + solid_precision * 100.0
        - max(0.0, pixel_ratio - 1.25) * 110.0
        - max(0.0, run_ratio - 1.20) * 55.0
        - far_fp_ratio * 180.0
        - noise_component_ratio * 30.0
        - large_noise_components * 8.0
        - pure_noise_area_ratio * 14.0
        - overlap_noisy_components * 10.0
        - overlap_large_fp_components * 18.0
        - slab_component_count * 65.0
        - merged_extra_tags * 18.0
        - max(0, max_component_overlapped_tags - 6) ** 1.25 * 7.0
        - merged_components * 6.0
        - missed_components * 90.0
        - weak_components * 18.0
        - max(0.0, avg_component_excess - 1.60) * 45.0
        - max(0.0, max_component_excess - 2.20) * 25.0
        - max(0.0, max_component_bbox_ratio - 0.22) * 180.0
        - max(0.0, marker_density_ratio - 8.0) * 2.5
    )

    return {
        "score": score,
        "solid_precision": solid_precision,
        "solid_recall": solid_recall,
        "solid_f1": solid_f1,
        "marker_precision": marker_precision,
        "marker_recall": marker_recall,
        "marker_f1": marker_f1,
        "candidate_pixels": candidate_pixels,
        "solid_pixels": solid_pixels,
        "pixel_ratio": pixel_ratio,
        "candidate_row_runs": candidate_runs,
        "solid_row_runs": solid_runs,
        "row_run_ratio": run_ratio,
        "candidate_components": max(0, candidate_count - 1),
        "solid_components": max(0, solid_count - 1),
        "component_ratio": component_ratio,
        "far_fp_pixels": far_fp,
        "far_fp_ratio": far_fp_ratio,
        "noise_components": noise_components,
        "large_noise_components": large_noise_components,
        "overlap_noisy_components": overlap_noisy_components,
        "overlap_large_fp_components": overlap_large_fp_components,
        "overlap_fp_ratio_accum": overlap_fp_ratio_accum,
        "max_component_fp_fraction": max_component_fp_fraction,
        "max_component_overlapped_tags": max_component_overlapped_tags,
        "max_component_excess": max_component_excess,
        "max_component_bbox_ratio": max_component_bbox_ratio,
        "max_component_area_ratio": max_component_area_ratio,
        "slab_component_count": slab_component_count,
        "pure_noise_area": pure_noise_area,
        "pure_noise_area_ratio": pure_noise_area_ratio,
        "merged_components": merged_components,
        "merged_extra_tags": merged_extra_tags,
        "missed_components": missed_components,
        "weak_components": weak_components,
        "avg_component_excess": avg_component_excess,
        "marker_density_ratio": marker_density_ratio,
    }


def bgr_gray(gray):
    return cv2.cvtColor(gray, cv2.COLOR_GRAY2BGR)


def mask_tile(mask):
    return np.where(mask, 255, 0).astype(np.uint8)


def label_strip(text, width, height=28):
    out = np.full((height, width, 3), 255, np.uint8)
    cv2.putText(out, text, (8, 19), cv2.FONT_HERSHEY_SIMPLEX, 0.55, (0, 0, 0), 1, cv2.LINE_AA)
    return out


def make_sheet(items, out_path, cols=4, thumb_w=320):
    cells = []
    for label, gray, solid, marker, candidate, metrics in items:
        scale = thumb_w / gray.shape[1]
        thumb_h = max(1, int(round(gray.shape[0] * scale)))
        panels = [
            ("input", bgr_gray(gray)),
            ("gold solid", bgr_gray(mask_tile(solid))),
            ("gold marker", bgr_gray(mask_tile(marker))),
            ("candidate", bgr_gray(mask_tile(candidate))),
        ]
        resized = []
        for name, image in panels:
            image = cv2.resize(image, (thumb_w, thumb_h), interpolation=cv2.INTER_AREA)
            resized.append(np.vstack([label_strip(name, thumb_w), image]))
        row = np.hstack(resized)
        title = (
            f"{label} score={metrics['score']:.1f} sr={metrics['solid_recall']:.3f} "
            f"sp={metrics['solid_precision']:.3f} runx={metrics['row_run_ratio']:.2f} "
            f"merge={metrics['merged_extra_tags']} noise={metrics['large_noise_components']}"
        )
        cells.append(np.vstack([label_strip(title, row.shape[1], 32), row]))

    if not cells:
        return
    cell_w = max(cell.shape[1] for cell in cells)
    cell_h = max(cell.shape[0] for cell in cells)
    padded = []
    for cell in cells:
        canvas = np.full((cell_h, cell_w, 3), 255, np.uint8)
        canvas[: cell.shape[0], : cell.shape[1]] = cell
        padded.append(canvas)
    rows = []
    for i in range(0, len(padded), cols):
        row_cells = padded[i : i + cols]
        while len(row_cells) < cols:
            row_cells.append(np.full((cell_h, cell_w, 3), 255, np.uint8))
        rows.append(np.hstack(row_cells))
    sheet = np.vstack(rows)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    cv2.imwrite(str(out_path), sheet)


def write_csv(path, rows, fieldnames=None):
    if not rows:
        return
    if fieldnames is None:
        fieldnames = list(rows[0].keys())
    with open(path, "w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=fieldnames)
        writer.writeheader()
        writer.writerows(rows)


def safe_variant_filename(variant):
    if len(variant) <= 120:
        return variant
    return f"{variant[:96]}__{abs(hash(variant)) & 0xffffffff:08x}"


def wanted_variant(variant, variant_contains, variant_exact, sheet_variant):
    if sheet_variant and variant != sheet_variant:
        return False
    if variant_exact and variant != variant_exact:
        return False
    if variant_contains and variant_contains not in variant:
        return False
    return True


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--images", default="testing/aruco16h5_webcam_cases")
    parser.add_argument(
        "--golden-root",
        default="target/golden_masks_geometry_darkmodules_20260625_234545",
    )
    parser.add_argument("--out-dir", required=True)
    parser.add_argument("--sheet-variant", default=None)
    parser.add_argument("--sheet-worst", type=int, default=0)
    parser.add_argument(
        "--variant-contains",
        default=None,
        help="Only score candidates whose name contains this substring.",
    )
    parser.add_argument(
        "--variant-exact",
        default=None,
        help="Only score the candidate whose name exactly matches this value.",
    )
    args = parser.parse_args()

    image_root = Path(args.images)
    golden_root = Path(args.golden_root)
    out_dir = Path(args.out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)

    detail_rows = []
    sheet_candidates = {}
    variant_selector = args.sheet_variant or args.variant_exact or args.variant_contains
    for row in read_manifest(image_root):
        label = row["id"]
        solid_path = golden_root / "solid_masks" / f"{label}_solid.png"
        marker_path = golden_root / "expected_marker_masks" / f"{label}_expected_marker.png"
        if not solid_path.exists() or not marker_path.exists():
            continue
        gray = load_gray(image_root, row)
        solid = load_mask(solid_path)
        marker = load_mask(marker_path)
        solid_count, solid_labels, solid_stats = cc(solid)
        for variant, candidate in candidate_masks(gray, variant_selector):
            if not wanted_variant(variant, args.variant_contains, args.variant_exact, args.sheet_variant):
                continue
            metrics = score_candidate(
                candidate, solid, marker, solid_labels, solid_stats, solid_count
            )
            detail = {
                "label": label,
                "variant": variant,
                **{
                    key: f"{value:.6f}" if isinstance(value, float) else value
                    for key, value in metrics.items()
                },
            }
            detail_rows.append(detail)
            if args.sheet_variant == variant:
                sheet_candidates[label] = (label, gray, solid, marker, candidate, metrics)

    write_csv(out_dir / "mask_candidate_detail.csv", detail_rows)

    by_variant = {}
    for row in detail_rows:
        by_variant.setdefault(row["variant"], []).append(row)

    summary_rows = []
    for variant, rows in by_variant.items():
        def vals(key):
            return [float(row[key]) for row in rows]

        score = vals("score")
        solid_recall = vals("solid_recall")
        solid_precision = vals("solid_precision")
        marker_recall = vals("marker_recall")
        row_ratio = vals("row_run_ratio")
        pixel_ratio = vals("pixel_ratio")
        far_fp = vals("far_fp_ratio")
        merged = vals("merged_extra_tags")
        missed = vals("missed_components")
        weak = vals("weak_components")
        noise = vals("large_noise_components")
        overlap_noise = vals("overlap_noisy_components")
        overlap_large_fp = vals("overlap_large_fp_components")
        max_fp_fraction = vals("max_component_fp_fraction")
        max_overlapped_tags = vals("max_component_overlapped_tags")
        max_component_excess = vals("max_component_excess")
        max_component_bbox = vals("max_component_bbox_ratio")
        max_component_area = vals("max_component_area_ratio")
        slab_components = vals("slab_component_count")
        pure_noise_area = vals("pure_noise_area")
        pure_noise_area_ratio = vals("pure_noise_area_ratio")
        recall_lt_90 = sum(1 for value in solid_recall if value < 0.90)
        recall_lt_80 = sum(1 for value in solid_recall if value < 0.80)
        quality_failures = 0
        quality_failures += int(sum(solid_recall) / len(solid_recall) < 0.925)
        quality_failures += int(percentile(solid_recall, 0.05) < 0.75)
        quality_failures += int(sum(solid_precision) / len(solid_precision) < 0.40)
        quality_failures += int(percentile(pixel_ratio, 0.95) > 3.5)
        quality_failures += int(percentile(far_fp, 0.95) > 2.5)
        quality_failures += int(sum(merged) > 500)
        quality_failures += int(max(max_overlapped_tags) >= 24)
        quality_failures += int(sum(slab_components) > 20)
        quality_failures += int(sum(weak) > 60)
        quality_failures += int(recall_lt_80 > 5)
        summary_rows.append(
            {
                "variant": variant,
                "quality_failures": quality_failures,
                "score_avg": f"{sum(score) / len(score):.3f}",
                "score_p05": f"{percentile(score, 0.05):.3f}",
                "solid_recall_avg": f"{sum(solid_recall) / len(solid_recall):.6f}",
                "solid_recall_p05": f"{percentile(solid_recall, 0.05):.6f}",
                "solid_precision_avg": f"{sum(solid_precision) / len(solid_precision):.6f}",
                "marker_recall_avg": f"{sum(marker_recall) / len(marker_recall):.6f}",
                "row_run_ratio_p50": f"{percentile(row_ratio, 0.50):.3f}",
                "row_run_ratio_p95": f"{percentile(row_ratio, 0.95):.3f}",
                "pixel_ratio_p50": f"{percentile(pixel_ratio, 0.50):.3f}",
                "pixel_ratio_p95": f"{percentile(pixel_ratio, 0.95):.3f}",
                "far_fp_ratio_p95": f"{percentile(far_fp, 0.95):.3f}",
                "merged_extra_tags_sum": f"{sum(merged):.0f}",
                "missed_components_sum": f"{sum(missed):.0f}",
                "weak_components_sum": f"{sum(weak):.0f}",
                "large_noise_components_sum": f"{sum(noise):.0f}",
                "overlap_noisy_components_sum": f"{sum(overlap_noise):.0f}",
                "overlap_large_fp_components_sum": f"{sum(overlap_large_fp):.0f}",
                "max_component_fp_fraction_p95": f"{percentile(max_fp_fraction, 0.95):.3f}",
                "max_component_overlapped_tags_max": f"{max(max_overlapped_tags):.0f}",
                "max_component_excess_p95": f"{percentile(max_component_excess, 0.95):.3f}",
                "max_component_bbox_ratio_p95": f"{percentile(max_component_bbox, 0.95):.3f}",
                "max_component_area_ratio_p95": f"{percentile(max_component_area, 0.95):.3f}",
                "slab_component_count_sum": f"{sum(slab_components):.0f}",
                "pure_noise_area_sum": f"{sum(pure_noise_area):.0f}",
                "pure_noise_area_ratio_avg": f"{sum(pure_noise_area_ratio)/len(pure_noise_area_ratio):.3f}",
                "pure_noise_area_ratio_p95": f"{percentile(pure_noise_area_ratio, 0.95):.3f}",
                "frames_solid_recall_lt_90": recall_lt_90,
                "frames_solid_recall_lt_80": recall_lt_80,
            }
        )
    summary_rows.sort(
        key=lambda row: (
            int(row["quality_failures"]),
            -float(row["solid_recall_avg"]),
            -float(row["solid_recall_p05"]),
            -float(row["score_avg"]),
        )
    )
    write_csv(out_dir / "mask_candidate_summary.csv", summary_rows)

    if args.sheet_variant:
        ordered = [sheet_candidates[label] for label in ORDER if label in sheet_candidates]
        make_sheet(ordered, out_dir / f"{safe_variant_filename(args.sheet_variant)}_all78_sheet.png")

    if args.sheet_worst > 0 and summary_rows:
        best_variant = summary_rows[0]["variant"]
        worst_rows = sorted(
            [row for row in detail_rows if row["variant"] == best_variant],
            key=lambda row: float(row["score"]),
        )[: args.sheet_worst]
        labels = {row["label"] for row in worst_rows}
        worst_items = []
        for row in read_manifest(image_root):
            label = row["id"]
            if label not in labels:
                continue
            gray = load_gray(image_root, row)
            solid = load_mask(golden_root / "solid_masks" / f"{label}_solid.png")
            marker = load_mask(golden_root / "expected_marker_masks" / f"{label}_expected_marker.png")
            solid_count, solid_labels, solid_stats = cc(solid)
            for variant, candidate in candidate_masks(gray, variant_selector):
                if not wanted_variant(variant, args.variant_contains, args.variant_exact, args.sheet_variant):
                    continue
                if variant != best_variant:
                    continue
                metrics = score_candidate(
                    candidate, solid, marker, solid_labels, solid_stats, solid_count
                )
                worst_items.append((label, gray, solid, marker, candidate, metrics))
                break
        make_sheet(
            worst_items,
            out_dir / f"{safe_variant_filename(best_variant)}_worst{args.sheet_worst}_sheet.png",
        )

    print(out_dir)
    if summary_rows:
        print("best", summary_rows[0])


if __name__ == "__main__":
    main()
