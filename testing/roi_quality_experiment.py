#!/usr/bin/env python3
import argparse
import csv
import math
import time
from dataclasses import dataclass, replace
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw


@dataclass(frozen=True)
class FrameInfo:
    label: str
    width: int
    height: int


@dataclass(frozen=True)
class MaskVariant:
    name: str
    tile: int
    radius: int
    threshold: int
    min_range: int = 0


@dataclass(frozen=True)
class RoiVariant:
    name: str
    method: str
    mask: MaskVariant
    post: str = "none"
    pad: int = 8
    min_area: int = 8
    min_side: int = 3
    merge_gap: int = 0
    max_box_area: int = 0
    supplement_post: str = "none"
    supplement_min_area: int = 0
    supplement_min_side: int = 0
    supplement_max_box_area: int = 0
    limited_merge_gap: int = 0
    limited_merge_max_area: int = 0
    tile_w: int = 16
    tile_h: int = 16
    tile_min_pixels: int = 4
    tile_dilate: int = 0
    connect8: bool = True


DEFAULT_MASK = MaskVariant("tilemean_t32_r1_thr8_range12", 32, 1, 8, 12)

DEFAULT_VARIANTS = [
    RoiVariant("pixel_cc_pad8_area8", "pixel_cc", DEFAULT_MASK, pad=8, min_area=8, min_side=3),
    RoiVariant("pixel_cc_pad12_area8", "pixel_cc", DEFAULT_MASK, pad=12, min_area=8, min_side=3),
    RoiVariant("pixel_cc_pad16_area8", "pixel_cc", DEFAULT_MASK, pad=16, min_area=8, min_side=3),
    RoiVariant("pixel_cc_pad24_area8", "pixel_cc", DEFAULT_MASK, pad=24, min_area=8, min_side=3),
    RoiVariant("pixel_cc_pad12_area32", "pixel_cc", DEFAULT_MASK, pad=12, min_area=32, min_side=3),
    RoiVariant("pixel_cc_pad16_area32", "pixel_cc", DEFAULT_MASK, pad=16, min_area=32, min_side=3),
    RoiVariant("pixel_cc_pad16_area64", "pixel_cc", DEFAULT_MASK, pad=16, min_area=64, min_side=4),
    RoiVariant(
        "pixel_cc_close3_pad8_area16",
        "pixel_cc",
        DEFAULT_MASK,
        post="close3",
        pad=8,
        min_area=16,
        min_side=3,
    ),
    RoiVariant(
        "pixel_cc_openclose3_pad8_area16",
        "pixel_cc",
        DEFAULT_MASK,
        post="openclose3",
        pad=8,
        min_area=16,
        min_side=3,
    ),
    RoiVariant(
        "pixel_cc_dilate2_pad6_area32",
        "pixel_cc",
        DEFAULT_MASK,
        post="dilate2",
        pad=6,
        min_area=32,
        min_side=4,
    ),
    RoiVariant(
        "pixel_cc_dilate4_pad4_area64",
        "pixel_cc",
        DEFAULT_MASK,
        post="dilate4",
        pad=4,
        min_area=64,
        min_side=5,
    ),
    RoiVariant(
        "pixel_cc_dilate6_pad2_area96",
        "pixel_cc",
        DEFAULT_MASK,
        post="dilate6",
        pad=2,
        min_area=96,
        min_side=6,
    ),
    RoiVariant(
        "pixel_cc_dilate8_pad0_area128",
        "pixel_cc",
        DEFAULT_MASK,
        post="dilate8",
        pad=0,
        min_area=128,
        min_side=8,
    ),
    RoiVariant(
        "pixel_cc_dilate8_pad0_area128_max80k",
        "pixel_cc",
        DEFAULT_MASK,
        post="dilate8",
        pad=0,
        min_area=128,
        min_side=8,
        max_box_area=80_000,
    ),
    RoiVariant(
        "pixel_cc_dilate8_pad0_area128_max160k",
        "pixel_cc",
        DEFAULT_MASK,
        post="dilate8",
        pad=0,
        min_area=128,
        min_side=8,
        max_box_area=160_000,
    ),
    RoiVariant(
        "pixel_cc_dilate8_pad0_area128_max240k",
        "pixel_cc",
        DEFAULT_MASK,
        post="dilate8",
        pad=0,
        min_area=128,
        min_side=8,
        max_box_area=240_000,
    ),
    RoiVariant(
        "pixel_cc_close5_pad6_area32",
        "pixel_cc",
        DEFAULT_MASK,
        post="close5",
        pad=6,
        min_area=32,
        min_side=4,
    ),
    RoiVariant(
        "pixel_cc_close7_pad4_area64",
        "pixel_cc",
        DEFAULT_MASK,
        post="close7",
        pad=4,
        min_area=64,
        min_side=5,
    ),
    RoiVariant(
        "hybrid_close7_d8le30k_lmgap2_lim30k",
        "hybrid_pixel_cc",
        DEFAULT_MASK,
        post="close7",
        pad=4,
        min_area=64,
        min_side=5,
        supplement_post="dilate8",
        supplement_min_area=128,
        supplement_min_side=8,
        supplement_max_box_area=30_000,
        limited_merge_gap=2,
        limited_merge_max_area=30_000,
    ),
    RoiVariant(
        "hybrid_close7_d8le30k_lmgap8_lim50k",
        "hybrid_pixel_cc",
        DEFAULT_MASK,
        post="close7",
        pad=4,
        min_area=64,
        min_side=5,
        supplement_post="dilate8",
        supplement_min_area=128,
        supplement_min_side=8,
        supplement_max_box_area=30_000,
        limited_merge_gap=8,
        limited_merge_max_area=50_000,
    ),
    RoiVariant(
        "hybrid_close7_d8le30k_lmgap12_lim50k",
        "hybrid_pixel_cc",
        DEFAULT_MASK,
        post="close7",
        pad=4,
        min_area=64,
        min_side=5,
        supplement_post="dilate8",
        supplement_min_area=128,
        supplement_min_side=8,
        supplement_max_box_area=30_000,
        limited_merge_gap=12,
        limited_merge_max_area=50_000,
    ),
    RoiVariant(
        "hybrid_close7_d8le30k_lmgap12_lim120k",
        "hybrid_pixel_cc",
        DEFAULT_MASK,
        post="close7",
        pad=4,
        min_area=64,
        min_side=5,
        supplement_post="dilate8",
        supplement_min_area=128,
        supplement_min_side=8,
        supplement_max_box_area=30_000,
        limited_merge_gap=12,
        limited_merge_max_area=120_000,
    ),
    RoiVariant(
        "raw_cc_pad8_area8_gap4",
        "pixel_cc",
        DEFAULT_MASK,
        pad=8,
        min_area=8,
        min_side=1,
        merge_gap=4,
    ),
    RoiVariant(
        "raw_cc_pad14_area8_gap0",
        "pixel_cc",
        DEFAULT_MASK,
        pad=14,
        min_area=8,
        min_side=1,
    ),
    RoiVariant(
        "raw_cc_pad12_area16_gap0",
        "pixel_cc",
        DEFAULT_MASK,
        pad=12,
        min_area=16,
        min_side=1,
    ),
    RoiVariant(
        "pixel_cc_merge4_pad8_area16",
        "pixel_cc",
        DEFAULT_MASK,
        pad=8,
        min_area=16,
        min_side=3,
        merge_gap=4,
    ),
    RoiVariant(
        "pixel_cc_merge8_pad8_area16",
        "pixel_cc",
        DEFAULT_MASK,
        pad=8,
        min_area=16,
        min_side=3,
        merge_gap=8,
    ),
    RoiVariant(
        "pixel_cc_merge12_pad8_area16",
        "pixel_cc",
        DEFAULT_MASK,
        pad=8,
        min_area=16,
        min_side=3,
        merge_gap=12,
    ),
    RoiVariant(
        "pixel_cc_merge24_pad8_area16",
        "pixel_cc",
        DEFAULT_MASK,
        pad=8,
        min_area=16,
        min_side=3,
        merge_gap=24,
    ),
    RoiVariant(
        "tile8x8_count2_d0_pad8",
        "tile_cc",
        DEFAULT_MASK,
        pad=8,
        tile_w=8,
        tile_h=8,
        tile_min_pixels=2,
        tile_dilate=0,
    ),
    RoiVariant(
        "tile8x8_count2_d1_pad8",
        "tile_cc",
        DEFAULT_MASK,
        pad=8,
        tile_w=8,
        tile_h=8,
        tile_min_pixels=2,
        tile_dilate=1,
    ),
    RoiVariant(
        "tile16x16_count4_d0_pad12",
        "tile_cc",
        DEFAULT_MASK,
        pad=12,
        tile_w=16,
        tile_h=16,
        tile_min_pixels=4,
        tile_dilate=0,
    ),
    RoiVariant(
        "tile16x16_count4_d1_pad8",
        "tile_cc",
        DEFAULT_MASK,
        pad=8,
        tile_w=16,
        tile_h=16,
        tile_min_pixels=4,
        tile_dilate=1,
    ),
    RoiVariant(
        "tile16x16_count8_d1_pad8",
        "tile_cc",
        DEFAULT_MASK,
        pad=8,
        tile_w=16,
        tile_h=16,
        tile_min_pixels=8,
        tile_dilate=1,
    ),
    RoiVariant(
        "tile16x8_count3_d1_pad8",
        "tile_cc",
        DEFAULT_MASK,
        pad=8,
        tile_w=16,
        tile_h=8,
        tile_min_pixels=3,
        tile_dilate=1,
    ),
    RoiVariant(
        "tile32x16_count8_d1_pad8",
        "tile_cc",
        DEFAULT_MASK,
        pad=8,
        tile_w=32,
        tile_h=16,
        tile_min_pixels=8,
        tile_dilate=1,
    ),
    RoiVariant(
        "tile32x32_count16_d1_pad8",
        "tile_cc",
        DEFAULT_MASK,
        pad=8,
        tile_w=32,
        tile_h=32,
        tile_min_pixels=16,
        tile_dilate=1,
    ),
    RoiVariant(
        "tile_active_min16_d0_pad0_gap0",
        "tile_cc",
        DEFAULT_MASK,
        pad=0,
        tile_w=32,
        tile_h=32,
        tile_min_pixels=16,
        tile_dilate=0,
    ),
    RoiVariant(
        "tile_runs_8x8_min32_d3",
        "tile_runs",
        DEFAULT_MASK,
        tile_w=8,
        tile_h=8,
        tile_min_pixels=32,
        tile_dilate=3,
    ),
    RoiVariant(
        "tile_runs_8x8_min22_d4",
        "tile_runs",
        DEFAULT_MASK,
        tile_w=8,
        tile_h=8,
        tile_min_pixels=22,
        tile_dilate=4,
    ),
    RoiVariant(
        "tile_runs_16x16_min64_d2",
        "tile_runs",
        DEFAULT_MASK,
        tile_w=16,
        tile_h=16,
        tile_min_pixels=64,
        tile_dilate=2,
    ),
    RoiVariant("all_active_bbox", "all_bbox", DEFAULT_MASK, pad=0),
]


def load_frame_summary(path: Path) -> dict[str, FrameInfo]:
    frames: dict[str, FrameInfo] = {}
    with path.open(newline="") as f:
        for row in csv.DictReader(f):
            frames[row["label"]] = FrameInfo(
                label=row["label"],
                width=int(row["width"]),
                height=int(row["height"]),
            )
    return frames


def parse_corners(corners: str) -> list[list[tuple[int, int]]]:
    out = []
    if not corners:
        return out
    for quad_text in corners.split(";"):
        points = []
        for point_text in quad_text.split("|"):
            x_text, y_text = point_text.split(":")
            points.append((int(x_text), int(y_text)))
        if len(points) == 4:
            out.append(points)
    return out


def point_in_quad(px: float, py: float, quad: list[tuple[int, int]]) -> bool:
    has_positive = False
    has_negative = False
    for i in range(4):
        ax, ay = quad[i]
        bx, by = quad[(i + 1) & 3]
        cross = (bx - ax) * (py - ay) - (by - ay) * (px - ax)
        if cross > 0.0:
            has_positive = True
        elif cross < 0.0:
            has_negative = True
        if has_positive and has_negative:
            return False
    return True


def build_oracle(
    width: int,
    height: int,
    detections_csv: Path,
) -> tuple[np.ndarray, np.ndarray, np.ndarray, np.ndarray]:
    with detections_csv.open(newline="") as f:
        rows = list(csv.DictReader(f))
    if not rows:
        return (
            np.zeros((height, width), dtype=bool),
            np.zeros((height, width), dtype=bool),
            np.zeros((height, width), dtype=np.uint16),
            np.zeros((0,), dtype=np.int64),
        )
    quads = parse_corners(rows[0].get("corners", ""))
    oracle = np.zeros((height, width), dtype=bool)
    expected_boxes = np.zeros((height, width), dtype=bool)
    labels = np.zeros((height, width), dtype=np.uint16)
    tag_pixels = np.zeros((len(quads),), dtype=np.int64)
    for index, quad in enumerate(quads):
        label = min(index + 1, np.iinfo(np.uint16).max)
        min_x = max(0, min(x for x, _ in quad))
        max_x = min(width - 1, max(x for x, _ in quad))
        min_y = max(0, min(y for _, y in quad))
        max_y = min(height - 1, max(y for _, y in quad))
        if min_x > max_x or min_y > max_y:
            continue
        expected_boxes[min_y : max_y + 1, min_x : max_x + 1] = True
        for y in range(min_y, max_y + 1):
            for x in range(min_x, max_x + 1):
                if oracle[y, x]:
                    continue
                if point_in_quad(x + 0.5, y + 0.5, quad):
                    oracle[y, x] = True
                    labels[y, x] = label
                    tag_pixels[index] += 1
    return oracle, expected_boxes, labels, tag_pixels


def tile_stats_with_min(
    gray: np.ndarray,
    tile: int,
    radius: int,
) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    height, width = gray.shape
    tile = max(1, tile)
    tile_w = math.ceil(width / tile)
    tile_h = math.ceil(height / tile)
    means = np.zeros((tile_h, tile_w), dtype=np.uint32)
    backgrounds = np.zeros((tile_h, tile_w), dtype=np.uint32)
    ranges = np.zeros((tile_h, tile_w), dtype=np.uint8)
    mins = np.zeros((tile_h, tile_w), dtype=np.uint8)

    for ty in range(tile_h):
        y0 = ty * tile
        y1 = min(y0 + tile, height)
        for tx in range(tile_w):
            x0 = tx * tile
            x1 = min(x0 + tile, width)
            block = gray[y0:y1, x0:x1].astype(np.uint32)
            count = block.size
            means[ty, tx] = (int(block.sum()) + count // 2) // max(1, count)
            if count:
                mn = int(block.min())
                mins[ty, tx] = mn
                ranges[ty, tx] = int(block.max()) - mn

    radius = max(0, radius)
    for ty in range(tile_h):
        y0 = max(0, ty - radius)
        y1 = min(tile_h - 1, ty + radius)
        for tx in range(tile_w):
            x0 = max(0, tx - radius)
            x1 = min(tile_w - 1, tx + radius)
            block = means[y0 : y1 + 1, x0 : x1 + 1]
            count = block.size
            backgrounds[ty, tx] = (int(block.sum()) + count // 2) // max(1, count)

    return backgrounds, ranges, mins


def shifted_fastedge_stats_with_min(
    gray: np.ndarray,
    tile: int,
    radius: int,
    shift_x: int,
    shift_y: int,
) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    height, width = gray.shape
    padded_width = width + shift_x
    padded_height = height + shift_y
    tile_w = math.ceil(padded_width / tile)
    tile_h = math.ceil(padded_height / tile)
    means = np.zeros((tile_h, tile_w), dtype=np.uint32)
    backgrounds = np.zeros((tile_h, tile_w), dtype=np.uint32)
    ranges = np.zeros((tile_h, tile_w), dtype=np.uint8)
    mins = np.zeros((tile_h, tile_w), dtype=np.uint8)

    for ty in range(tile_h):
        y0 = ty * tile
        y1 = min(y0 + tile, padded_height)
        for tx in range(tile_w):
            x0 = tx * tile
            x1 = min(x0 + tile, padded_width)
            sx0 = min(max(0, x0 - shift_x), width - 1)
            sx1 = min(max(sx0 + 1, x1 - shift_x), width)
            sy0 = min(max(0, y0 - shift_y), height - 1)
            sy1 = min(max(sy0 + 1, y1 - shift_y), height)
            block = gray[sy0:sy1, sx0:sx1].astype(np.uint32)
            count = block.size
            means[ty, tx] = (int(block.sum()) + count // 2) // max(1, count)
            if count:
                mn = int(block.min())
                mins[ty, tx] = mn
                ranges[ty, tx] = int(block.max()) - mn

    radius = max(0, radius)
    for ty in range(tile_h):
        y0 = max(0, ty - radius)
        y1 = min(tile_h - 1, ty + radius)
        for tx in range(tile_w):
            x0 = max(0, tx - radius)
            x1 = min(tile_w - 1, tx + radius)
            block = means[y0 : y1 + 1, x0 : x1 + 1]
            count = block.size
            backgrounds[ty, tx] = (int(block.sum()) + count // 2) // max(1, count)

    return backgrounds, ranges, mins


def tilemean_shift2_fastedge_mask(gray: np.ndarray, variant: MaskVariant) -> np.ndarray:
    tile = max(1, variant.tile)
    shift = max(1, tile // 2)
    height, width = gray.shape
    bg_a, range_a, min_a = tile_stats_with_min(gray, tile, variant.radius)
    bg_b, range_b, min_b = shifted_fastedge_stats_with_min(gray, tile, variant.radius, shift, shift)
    out = np.zeros((height, width), dtype=bool)
    threshold = max(0, variant.threshold)
    min_range = max(0, variant.min_range)
    for y0 in range(0, height, shift):
        y1 = min(y0 + shift, height)
        tya = min(y0 // tile, bg_a.shape[0] - 1)
        tyb = min((y0 + shift) // tile, bg_b.shape[0] - 1)
        for x0 in range(0, width, shift):
            x1 = min(x0 + shift, width)
            txa = min(x0 // tile, bg_a.shape[1] - 1)
            txb = min((x0 + shift) // tile, bg_b.shape[1] - 1)
            a_bg = int(bg_a[tya, txa])
            b_bg = int(bg_b[tyb, txb])
            if (
                int(range_a[tya, txa]) < min_range
                or int(range_b[tyb, txb]) < min_range
                or a_bg < threshold
                or b_bg < threshold
            ):
                continue
            cutoff = min(a_bg - threshold, b_bg - threshold, 255)
            if int(min_a[tya, txa]) > cutoff or int(min_b[tyb, txb]) > cutoff:
                continue
            out[y0:y1, x0:x1] = gray[y0:y1, x0:x1] <= cutoff
    return out


def tilemean_mask(gray: np.ndarray, variant: MaskVariant) -> np.ndarray:
    if "fastedge" in variant.name:
        return tilemean_shift2_fastedge_mask(gray, variant)

    height, width = gray.shape
    tile = max(1, variant.tile)
    tile_w = math.ceil(width / tile)
    tile_h = math.ceil(height / tile)
    means = np.zeros((tile_h, tile_w), dtype=np.uint32)
    backgrounds = np.zeros((tile_h, tile_w), dtype=np.uint32)
    ranges = np.zeros((tile_h, tile_w), dtype=np.uint8)

    for ty in range(tile_h):
        y0 = ty * tile
        y1 = min(y0 + tile, height)
        for tx in range(tile_w):
            x0 = tx * tile
            x1 = min(x0 + tile, width)
            block = gray[y0:y1, x0:x1].astype(np.uint32)
            count = block.size
            means[ty, tx] = (int(block.sum()) + count // 2) // max(1, count)
            if count:
                ranges[ty, tx] = int(block.max()) - int(block.min())

    radius = max(0, variant.radius)
    for ty in range(tile_h):
        y0 = max(0, ty - radius)
        y1 = min(tile_h - 1, ty + radius)
        for tx in range(tile_w):
            x0 = max(0, tx - radius)
            x1 = min(tile_w - 1, tx + radius)
            block = means[y0 : y1 + 1, x0 : x1 + 1]
            count = block.size
            backgrounds[ty, tx] = (int(block.sum()) + count // 2) // max(1, count)

    out = np.zeros((height, width), dtype=bool)
    threshold = max(0, variant.threshold)
    for ty in range(tile_h):
        y0 = ty * tile
        y1 = min(y0 + tile, height)
        for tx in range(tile_w):
            bg = int(backgrounds[ty, tx])
            if ranges[ty, tx] < variant.min_range or bg < threshold:
                continue
            cutoff = bg - threshold
            x0 = tx * tile
            x1 = min(x0 + tile, width)
            out[y0:y1, x0:x1] = gray[y0:y1, x0:x1] <= cutoff
    return out


def dilate(mask: np.ndarray, iterations: int = 1) -> np.ndarray:
    out = mask
    for _ in range(iterations):
        padded = np.pad(out, 1, mode="constant", constant_values=False)
        acc = np.zeros_like(out, dtype=bool)
        for dy in range(3):
            for dx in range(3):
                acc |= padded[dy : dy + out.shape[0], dx : dx + out.shape[1]]
        out = acc
    return out


def erode(mask: np.ndarray, iterations: int = 1) -> np.ndarray:
    out = mask
    for _ in range(iterations):
        padded = np.pad(out, 1, mode="constant", constant_values=False)
        acc = np.ones_like(out, dtype=bool)
        for dy in range(3):
            for dx in range(3):
                acc &= padded[dy : dy + out.shape[0], dx : dx + out.shape[1]]
        out = acc
    return out


def postprocess_mask(mask: np.ndarray, post: str) -> np.ndarray:
    if post == "none":
        return mask
    if post == "close3":
        return erode(dilate(mask, 1), 1)
    if post == "close5":
        return erode(dilate(mask, 2), 2)
    if post == "close7":
        return erode(dilate(mask, 3), 3)
    if post == "openclose3":
        opened = dilate(erode(mask, 1), 1)
        return erode(dilate(opened, 1), 1)
    if post.startswith("dilate"):
        return dilate(mask, int(post.removeprefix("dilate")))
    raise ValueError(f"unknown postprocess {post}")


def clamp_box(box: tuple[int, int, int, int], width: int, height: int, pad: int) -> tuple[int, int, int, int]:
    x0, y0, x1, y1 = box
    return (
        max(0, x0 - pad),
        max(0, y0 - pad),
        min(width, x1 + pad),
        min(height, y1 + pad),
    )


def boxes_touch_or_overlap(a: tuple[int, int, int, int], b: tuple[int, int, int, int], gap: int) -> bool:
    return not (
        a[2] + gap < b[0]
        or b[2] + gap < a[0]
        or a[3] + gap < b[1]
        or b[3] + gap < a[1]
    )


def merge_boxes(boxes: list[tuple[int, int, int, int]], gap: int) -> list[tuple[int, int, int, int]]:
    if gap <= 0 or len(boxes) <= 1:
        return boxes
    pending = boxes[:]
    changed = True
    while changed:
        changed = False
        merged: list[tuple[int, int, int, int]] = []
        used = [False] * len(pending)
        for i, box in enumerate(pending):
            if used[i]:
                continue
            current = box
            used[i] = True
            grew = True
            while grew:
                grew = False
                for j, other in enumerate(pending):
                    if used[j] or not boxes_touch_or_overlap(current, other, gap):
                        continue
                    current = (
                        min(current[0], other[0]),
                        min(current[1], other[1]),
                        max(current[2], other[2]),
                        max(current[3], other[3]),
                    )
                    used[j] = True
                    grew = True
                    changed = True
            merged.append(current)
        pending = merged
    return pending


def merge_boxes_limited(
    boxes: list[tuple[int, int, int, int]],
    gap: int,
    max_merged_area: int,
) -> list[tuple[int, int, int, int]]:
    if gap <= 0 or max_merged_area <= 0 or len(boxes) <= 1:
        return boxes
    pending = boxes[:]
    changed = True
    while changed:
        changed = False
        merged: list[tuple[int, int, int, int]] = []
        used = [False] * len(pending)
        for i, box in enumerate(pending):
            if used[i]:
                continue
            current = box
            used[i] = True
            grew = True
            while grew:
                grew = False
                for j, other in enumerate(pending):
                    if used[j] or not boxes_touch_or_overlap(current, other, gap):
                        continue
                    candidate = (
                        min(current[0], other[0]),
                        min(current[1], other[1]),
                        max(current[2], other[2]),
                        max(current[3], other[3]),
                    )
                    area = (candidate[2] - candidate[0]) * (candidate[3] - candidate[1])
                    if area > max_merged_area:
                        continue
                    current = candidate
                    used[j] = True
                    grew = True
                    changed = True
            merged.append(current)
        pending = merged
    return pending


class UnionFind:
    def __init__(self) -> None:
        self.parent: list[int] = []

    def add(self) -> int:
        index = len(self.parent)
        self.parent.append(index)
        return index

    def find(self, index: int) -> int:
        parent = self.parent
        while parent[index] != index:
            parent[index] = parent[parent[index]]
            index = parent[index]
        return index

    def union(self, a: int, b: int) -> None:
        ra = self.find(a)
        rb = self.find(b)
        if ra != rb:
            self.parent[rb] = ra


def row_runs(row: np.ndarray) -> list[tuple[int, int]]:
    if not row.any():
        return []
    padded = np.empty(row.size + 2, dtype=np.int8)
    padded[0] = 0
    padded[-1] = 0
    padded[1:-1] = row.astype(np.int8, copy=False)
    edges = np.diff(padded)
    starts = np.flatnonzero(edges == 1)
    ends = np.flatnonzero(edges == -1)
    return list(zip(starts.tolist(), ends.tolist()))


def pixel_cc_boxes(mask: np.ndarray, variant: RoiVariant) -> list[tuple[int, int, int, int]]:
    height, width = mask.shape
    uf = UnionFind()
    runs: list[tuple[int, int, int, int]] = []
    previous: list[tuple[int, int, int]] = []

    for y in range(height):
        current: list[tuple[int, int, int]] = []
        for x0, x1 in row_runs(mask[y]):
            label = uf.add()
            current.append((x0, x1, label))
            for px0, px1, plabel in previous:
                if px1 >= x0 - 1 and x1 >= px0 - 1:
                    uf.union(label, plabel)
        for x0, x1, label in current:
            runs.append((y, x0, x1, label))
        previous = current

    boxes: dict[int, list[int]] = {}
    for y, x0, x1, label in runs:
        root = uf.find(label)
        if root not in boxes:
            boxes[root] = [x0, y, x1, y + 1, x1 - x0]
        else:
            box = boxes[root]
            box[0] = min(box[0], x0)
            box[1] = min(box[1], y)
            box[2] = max(box[2], x1)
            box[3] = max(box[3], y + 1)
            box[4] += x1 - x0

    out = []
    for x0, y0, x1, y1, area in boxes.values():
        if area < variant.min_area:
            continue
        if (x1 - x0) < variant.min_side or (y1 - y0) < variant.min_side:
            continue
        box = clamp_box((x0, y0, x1, y1), width, height, variant.pad)
        box_area = (box[2] - box[0]) * (box[3] - box[1])
        if variant.max_box_area and box_area > variant.max_box_area:
            continue
        out.append(box)
    return merge_boxes(out, variant.merge_gap)


def active_tile_grid(mask: np.ndarray, variant: RoiVariant) -> np.ndarray:
    height, width = mask.shape
    cols = math.ceil(width / variant.tile_w)
    rows = math.ceil(height / variant.tile_h)
    active = np.zeros((rows, cols), dtype=bool)
    for ty in range(rows):
        y0 = ty * variant.tile_h
        y1 = min(y0 + variant.tile_h, height)
        for tx in range(cols):
            x0 = tx * variant.tile_w
            x1 = min(x0 + variant.tile_w, width)
            active[ty, tx] = int(mask[y0:y1, x0:x1].sum()) >= variant.tile_min_pixels
    if variant.tile_dilate:
        active = dilate(active, variant.tile_dilate)
    return active


def tile_cc_boxes(mask: np.ndarray, variant: RoiVariant) -> list[tuple[int, int, int, int]]:
    height, width = mask.shape
    active = active_tile_grid(mask, variant)
    rows, cols = active.shape
    visited = np.zeros_like(active, dtype=bool)
    boxes: list[tuple[int, int, int, int]] = []
    if variant.connect8:
        neighbors = [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)]
    else:
        neighbors = [(0, -1), (-1, 0), (1, 0), (0, 1)]

    for ty in range(rows):
        for tx in range(cols):
            if not active[ty, tx] or visited[ty, tx]:
                continue
            stack = [(tx, ty)]
            visited[ty, tx] = True
            min_tx = max_tx = tx
            min_ty = max_ty = ty
            count = 0
            while stack:
                cx, cy = stack.pop()
                count += 1
                min_tx = min(min_tx, cx)
                max_tx = max(max_tx, cx)
                min_ty = min(min_ty, cy)
                max_ty = max(max_ty, cy)
                for dx, dy in neighbors:
                    nx = cx + dx
                    ny = cy + dy
                    if nx < 0 or ny < 0 or nx >= cols or ny >= rows:
                        continue
                    if active[ny, nx] and not visited[ny, nx]:
                        visited[ny, nx] = True
                        stack.append((nx, ny))
            if count <= 0:
                continue
            box = (
                min_tx * variant.tile_w,
                min_ty * variant.tile_h,
                min((max_tx + 1) * variant.tile_w, width),
                min((max_ty + 1) * variant.tile_h, height),
            )
            boxes.append(clamp_box(box, width, height, variant.pad))
    return merge_boxes(boxes, variant.merge_gap)


def tile_run_boxes(mask: np.ndarray, variant: RoiVariant) -> list[tuple[int, int, int, int]]:
    height, width = mask.shape
    active = active_tile_grid(mask, variant)
    rows, cols = active.shape
    boxes: list[tuple[int, int, int, int]] = []
    for ty in range(rows):
        tx = 0
        while tx < cols:
            while tx < cols and not active[ty, tx]:
                tx += 1
            if tx >= cols:
                break
            start = tx
            while tx < cols and active[ty, tx]:
                tx += 1
            boxes.append(
                clamp_box(
                    (
                        start * variant.tile_w,
                        ty * variant.tile_h,
                        min(tx * variant.tile_w, width),
                        min((ty + 1) * variant.tile_h, height),
                    ),
                    width,
                    height,
                    variant.pad,
                )
            )
    return merge_boxes(boxes, variant.merge_gap)


def all_active_bbox(mask: np.ndarray, variant: RoiVariant) -> list[tuple[int, int, int, int]]:
    ys, xs = np.nonzero(mask)
    if xs.size == 0:
        return []
    height, width = mask.shape
    box = (int(xs.min()), int(ys.min()), int(xs.max()) + 1, int(ys.max()) + 1)
    return [clamp_box(box, width, height, variant.pad)]


def propose_rois(mask: np.ndarray, variant: RoiVariant) -> list[tuple[int, int, int, int]]:
    prepared = postprocess_mask(mask, variant.post)
    if variant.method == "pixel_cc":
        return pixel_cc_boxes(prepared, variant)
    if variant.method == "hybrid_pixel_cc":
        boxes = pixel_cc_boxes(prepared, variant)
        supplement_variant = RoiVariant(
            name=f"{variant.name}_supplement",
            method="pixel_cc",
            mask=variant.mask,
            post=variant.supplement_post,
            pad=0,
            min_area=variant.supplement_min_area,
            min_side=variant.supplement_min_side,
            max_box_area=variant.supplement_max_box_area,
        )
        supplement = pixel_cc_boxes(postprocess_mask(mask, variant.supplement_post), supplement_variant)
        boxes.extend(supplement)
        boxes = merge_boxes_limited(boxes, variant.limited_merge_gap, variant.limited_merge_max_area)
        return merge_boxes(boxes, variant.merge_gap)
    if variant.method == "tile_cc":
        return tile_cc_boxes(prepared, variant)
    if variant.method == "tile_runs":
        return tile_run_boxes(prepared, variant)
    if variant.method == "all_bbox":
        return all_active_bbox(prepared, variant)
    raise ValueError(f"unknown ROI method {variant.method}")


def boxes_to_mask(width: int, height: int, boxes: list[tuple[int, int, int, int]]) -> np.ndarray:
    out = np.zeros((height, width), dtype=bool)
    for x0, y0, x1, y1 in boxes:
        if x0 < x1 and y0 < y1:
            out[y0:y1, x0:x1] = True
    return out


def score_roi(
    roi_mask: np.ndarray,
    oracle: np.ndarray,
    expected_boxes: np.ndarray,
    labels: np.ndarray,
    tag_pixels: np.ndarray,
    roi_count: int,
) -> dict[str, float]:
    roi_pixels = int(roi_mask.sum())
    oracle_pixels = int(oracle.sum())
    expected_box_pixels = int(expected_boxes.sum())
    true_positive_pixels = int(np.logical_and(roi_mask, oracle).sum())
    false_positive_pixels = roi_pixels - true_positive_pixels
    expected_box_hit_pixels = int(np.logical_and(roi_mask, expected_boxes).sum())
    outside_expected_box_pixels = roi_pixels - expected_box_hit_pixels
    union_pixels = oracle_pixels + roi_pixels - true_positive_pixels
    tag_hits = np.zeros_like(tag_pixels)
    if tag_pixels.size:
        hit_labels = labels[np.logical_and(roi_mask, oracle)]
        hit_labels = hit_labels[hit_labels > 0].astype(np.int64) - 1
        if hit_labels.size:
            tag_hits += np.bincount(hit_labels, minlength=tag_pixels.size)[: tag_pixels.size]
    cover = np.zeros_like(tag_pixels)
    nonzero = tag_pixels > 0
    cover[nonzero] = (tag_hits[nonzero] * 1000) // tag_pixels[nonzero]
    tags_total = int(nonzero.sum())
    tags_50 = int((cover[nonzero] >= 500).sum()) if tags_total else 0
    tags_90 = int((cover[nonzero] >= 900).sum()) if tags_total else 0
    tags_99 = int((cover[nonzero] >= 990).sum()) if tags_total else 0
    avg_cover = float(cover[nonzero].mean() / 1000.0) if tags_total else 0.0
    min_cover = float(cover[nonzero].min() / 1000.0) if tags_total else 0.0
    precision = true_positive_pixels / roi_pixels if roi_pixels else 0.0
    recall = true_positive_pixels / oracle_pixels if oracle_pixels else 0.0
    iou = true_positive_pixels / union_pixels if union_pixels else 0.0
    f1 = (2 * true_positive_pixels) / (oracle_pixels + roi_pixels) if oracle_pixels + roi_pixels else 0.0
    fp_density = false_positive_pixels / roi_mask.size if roi_mask.size else 0.0
    area_ratio = roi_pixels / oracle_pixels if oracle_pixels else 0.0
    expected_box_precision = expected_box_hit_pixels / roi_pixels if roi_pixels else 0.0
    expected_box_recall = expected_box_hit_pixels / expected_box_pixels if expected_box_pixels else 0.0
    outside_expected_box_ratio = (
        outside_expected_box_pixels / expected_box_pixels if expected_box_pixels else 0.0
    )
    tag90_rate = tags_90 / tags_total if tags_total else 0.0
    # Full tag coverage is still important, but area outside the expected tag
    # boxes is deliberately expensive. Whole-frame ROIs should collapse here.
    strict_score = (
        (tag90_rate**16)
        * avg_cover
        * (expected_box_precision**2)
        / (1.0 + outside_expected_box_ratio)
    )
    weighted_score = int(strict_score * 1_000_000_000)
    return {
        "oracle_pixels": oracle_pixels,
        "expected_box_pixels": expected_box_pixels,
        "roi_pixels": roi_pixels,
        "true_positive_pixels": true_positive_pixels,
        "false_positive_pixels": false_positive_pixels,
        "expected_box_hit_pixels": expected_box_hit_pixels,
        "outside_expected_box_pixels": outside_expected_box_pixels,
        "precision": precision,
        "recall": recall,
        "iou": iou,
        "f1": f1,
        "fp_density": fp_density,
        "area_ratio": area_ratio,
        "expected_box_precision": expected_box_precision,
        "expected_box_recall": expected_box_recall,
        "outside_expected_box_ratio": outside_expected_box_ratio,
        "tags_covered50": tags_50,
        "tags_covered90": tags_90,
        "tags_covered99": tags_99,
        "tags_total": tags_total,
        "avg_tag_cover": avg_cover,
        "min_tag_cover": min_cover,
        "roi_count": roi_count,
        "strict_score": strict_score,
        "weighted_score": weighted_score,
    }


def mask_image(mask: np.ndarray) -> Image.Image:
    return Image.fromarray(np.where(mask, 255, 0).astype(np.uint8), mode="L")


def draw_boxes(width: int, height: int, boxes: list[tuple[int, int, int, int]]) -> Image.Image:
    out = Image.new("L", (width, height), 0)
    draw = ImageDraw.Draw(out)
    for x0, y0, x1, y1 in boxes:
        draw.rectangle((x0, y0, max(x0, x1 - 1), max(y0, y1 - 1)), outline=255, width=2)
    return out


def make_triplet(
    gray: np.ndarray,
    oracle: np.ndarray,
    roi_mask: np.ndarray,
    label: str,
    variant: str,
    scale_width: int,
) -> Image.Image:
    h, w = gray.shape
    scale = scale_width / w
    panel_w = scale_width
    panel_h = max(1, round(h * scale))
    strip_h = 24
    panels = [
        Image.fromarray(gray, mode="L"),
        mask_image(oracle),
        mask_image(roi_mask),
    ]
    titles = [label, "golden tags", variant]
    out = Image.new("L", (panel_w * 3, panel_h + strip_h), 255)
    draw = ImageDraw.Draw(out)
    for i, (panel, title) in enumerate(zip(panels, titles)):
        panel = panel.resize((panel_w, panel_h), Image.Resampling.NEAREST)
        x = i * panel_w
        out.paste(panel, (x, strip_h))
        draw.text((x + 4, 5), title, fill=0)
    return out


def write_contact_sheet(triplets: list[Image.Image], out_path: Path) -> None:
    if not triplets:
        return
    w = max(img.width for img in triplets)
    h = max(img.height for img in triplets)
    sheet = Image.new("L", (w, h * len(triplets)), 255)
    y = 0
    for img in triplets:
        sheet.paste(img, (0, y))
        y += h
    out_path.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(out_path)


def variant_by_name(variants: list[RoiVariant], name: str) -> RoiVariant:
    for variant in variants:
        if variant.name == name:
            return variant
    raise ValueError(f"unknown visual variant {name}")


def parse_mask_variant(spec: str) -> MaskVariant:
    parts = spec.split(":")
    if len(parts) != 5:
        raise ValueError("mask variant must be name:tile:radius:threshold:min_range")
    return MaskVariant(parts[0], int(parts[1]), int(parts[2]), int(parts[3]), int(parts[4]))


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--suite", type=Path, default=Path("testing/detector_registry/mask_oracle_suite_20260605"))
    parser.add_argument("--raw-root", type=Path, default=Path("testing/aruco16h5_webcam_cases"))
    parser.add_argument("--out", type=Path, default=Path("testing/detector_registry/mask_oracle_suite_20260605/roi_quality_20260605"))
    parser.add_argument("--labels", nargs="*", default=None)
    parser.add_argument("--group", choices=["cap-g5", "all"], default="cap-g5")
    parser.add_argument("--visual-variant", default=None)
    parser.add_argument("--variants", nargs="*", default=None)
    parser.add_argument("--mask-override", default=None)
    parser.add_argument("--panel-width", type=int, default=320)
    args = parser.parse_args()

    variants = DEFAULT_VARIANTS
    if args.variants:
        variants = [variant_by_name(DEFAULT_VARIANTS, name) for name in args.variants]
    if args.mask_override:
        mask_override = parse_mask_variant(args.mask_override)
        variants = [replace(variant, mask=mask_override) for variant in variants]
    frames = load_frame_summary(args.suite / "frame_summary.csv")
    labels = args.labels
    if labels is None:
        if args.group == "cap-g5":
            labels = [f"cap{i:03}" for i in range(1, 23)] + [f"g5-cap{i:03}" for i in range(1, 10)]
        else:
            labels = list(frames.keys())

    visual_variant_name = args.visual_variant or variants[0].name
    visual_variant = variant_by_name(variants, visual_variant_name)
    args.out.mkdir(parents=True, exist_ok=True)

    totals = {
        variant.name: {
            "frames": 0,
            "oracle_pixels": 0,
            "expected_box_pixels": 0,
            "roi_pixels": 0,
            "true_positive_pixels": 0,
            "false_positive_pixels": 0,
            "expected_box_hit_pixels": 0,
            "outside_expected_box_pixels": 0,
            "tags_total": 0,
            "tags_covered50": 0,
            "tags_covered90": 0,
            "tags_covered99": 0,
            "roi_counts": [],
            "ious": [],
            "fp_densities": [],
            "area_ratios": [],
            "expected_box_precisions": [],
            "expected_box_recalls": [],
            "outside_expected_box_ratios": [],
            "min_tag_covers": [],
            "strict_scores": [],
            "weighted_scores": [],
            "roi_ms": [],
            "mask_ms": [],
            "total_ms": [],
        }
        for variant in variants
    }

    mask_cache: dict[tuple[str, str], tuple[np.ndarray, float]] = {}
    visual_triplets: list[Image.Image] = []
    per_frame_path = args.out / "roi_scores_per_frame.csv"
    summary_path = args.out / "roi_scores_summary.csv"

    with per_frame_path.open("w", newline="") as f:
        fieldnames = [
            "label",
            "variant",
            "method",
            "post",
            "width",
            "height",
            "mask_ms",
            "roi_ms",
            "total_ms",
            "oracle_pixels",
            "expected_box_pixels",
            "roi_pixels",
            "true_positive_pixels",
            "false_positive_pixels",
            "expected_box_hit_pixels",
            "outside_expected_box_pixels",
            "precision",
            "recall",
            "iou",
            "f1",
            "fp_density",
            "area_ratio",
            "expected_box_precision",
            "expected_box_recall",
            "outside_expected_box_ratio",
            "tags_covered50",
            "tags_covered90",
            "tags_covered99",
            "tags_total",
            "avg_tag_cover",
            "min_tag_cover",
            "roi_count",
            "strict_score",
            "weighted_score",
        ]
        writer = csv.DictWriter(f, fieldnames=fieldnames)
        writer.writeheader()

        for label in labels:
            info = frames[label]
            raw_path = args.raw_root / f"{label}.gray.raw"
            gray = np.fromfile(raw_path, dtype=np.uint8)
            expected = info.width * info.height
            if gray.size != expected:
                raise ValueError(f"{raw_path} has {gray.size} bytes, expected {expected}")
            gray = gray.reshape((info.height, info.width))
            oracle, expected_boxes, oracle_labels, tag_pixels = build_oracle(
                info.width,
                info.height,
                args.suite / "frames" / label / "detections.csv",
            )
            for variant in variants:
                cache_key = (label, variant.mask.name)
                if cache_key not in mask_cache:
                    start = time.perf_counter_ns()
                    mask = tilemean_mask(gray, variant.mask)
                    mask_ms = (time.perf_counter_ns() - start) / 1_000_000.0
                    mask_cache[cache_key] = (mask, mask_ms)
                else:
                    mask, mask_ms = mask_cache[cache_key]

                start = time.perf_counter_ns()
                boxes = propose_rois(mask, variant)
                roi_mask = boxes_to_mask(info.width, info.height, boxes)
                roi_ms = (time.perf_counter_ns() - start) / 1_000_000.0
                score = score_roi(roi_mask, oracle, expected_boxes, oracle_labels, tag_pixels, len(boxes))
                row = {
                    "label": label,
                    "variant": variant.name,
                    "method": variant.method,
                    "post": variant.post,
                    "width": info.width,
                    "height": info.height,
                    "mask_ms": mask_ms,
                    "roi_ms": roi_ms,
                    "total_ms": mask_ms + roi_ms,
                    **score,
                }
                writer.writerow(row)

                total = totals[variant.name]
                total["frames"] += 1
                for key in [
                    "oracle_pixels",
                    "expected_box_pixels",
                    "roi_pixels",
                    "true_positive_pixels",
                    "false_positive_pixels",
                    "expected_box_hit_pixels",
                    "outside_expected_box_pixels",
                    "tags_total",
                    "tags_covered50",
                    "tags_covered90",
                    "tags_covered99",
                ]:
                    total[key] += int(score[key])
                total["roi_counts"].append(int(score["roi_count"]))
                total["ious"].append(float(score["iou"]))
                total["fp_densities"].append(float(score["fp_density"]))
                total["area_ratios"].append(float(score["area_ratio"]))
                total["expected_box_precisions"].append(float(score["expected_box_precision"]))
                total["expected_box_recalls"].append(float(score["expected_box_recall"]))
                total["outside_expected_box_ratios"].append(float(score["outside_expected_box_ratio"]))
                total["min_tag_covers"].append(float(score["min_tag_cover"]))
                total["strict_scores"].append(float(score["strict_score"]))
                total["weighted_scores"].append(float(score["weighted_score"]))
                total["roi_ms"].append(roi_ms)
                total["mask_ms"].append(mask_ms)
                total["total_ms"].append(mask_ms + roi_ms)

                if variant == visual_variant:
                    frame_dir = args.out / "visuals" / visual_variant.name
                    frame_dir.mkdir(parents=True, exist_ok=True)
                    mask_image(oracle).save(frame_dir / f"{label}_golden_tags_bw.png")
                    mask_image(roi_mask).save(frame_dir / f"{label}_{visual_variant.name}_roi_bw.png")
                    draw_boxes(info.width, info.height, boxes).save(
                        frame_dir / f"{label}_{visual_variant.name}_boxes_bw.png"
                    )
                    Image.fromarray(gray, mode="L").save(frame_dir / f"{label}_original_gray.png")
                    triplet = make_triplet(gray, oracle, roi_mask, label, visual_variant.name, args.panel_width)
                    triplet.save(frame_dir / f"{label}_original_golden_roi.png")
                    visual_triplets.append(triplet)

    with summary_path.open("w", newline="") as f:
        fieldnames = [
            "variant",
            "frames",
            "tags_total",
            "tags_covered50",
            "tags_covered90",
            "tags_covered99",
            "tag_misses90",
            "precision",
            "recall",
            "iou",
            "f1",
            "avg_iou",
            "min_iou",
            "avg_fp_density",
            "max_fp_density",
            "avg_area_ratio",
            "max_area_ratio",
            "expected_box_precision",
            "expected_box_recall",
            "avg_outside_expected_box_ratio",
            "max_outside_expected_box_ratio",
            "sum_outside_expected_box_pixels",
            "sum_false_positive_pixels",
            "avg_roi_count",
            "max_roi_count",
            "min_tag_cover_min",
            "strict_score_avg",
            "strict_score_suite",
            "weighted_score_avg",
            "mask_ms_avg",
            "mask_ms_p95",
            "roi_ms_avg",
            "roi_ms_p95",
            "total_ms_avg",
            "total_ms_p95",
        ]
        writer = csv.DictWriter(f, fieldnames=fieldnames)
        writer.writeheader()

        def suite_strict_score(total: dict[str, object]) -> float:
            tags_total = int(total["tags_total"])
            tag90_rate = int(total["tags_covered90"]) / max(1, tags_total)
            roi_pixels = int(total["roi_pixels"])
            expected_box_pixels = int(total["expected_box_pixels"])
            expected_box_precision = int(total["expected_box_hit_pixels"]) / max(1, roi_pixels)
            outside_ratio = int(total["outside_expected_box_pixels"]) / max(1, expected_box_pixels)
            return (tag90_rate**32) * (expected_box_precision**2) / (1.0 + outside_ratio)

        for variant in sorted(
            variants,
            key=lambda item: (
                suite_strict_score(totals[item.name]),
                totals[item.name]["tags_covered90"] / max(1, totals[item.name]["tags_total"]),
                -totals[item.name]["outside_expected_box_pixels"],
            ),
            reverse=True,
        ):
            total = totals[variant.name]
            tp = total["true_positive_pixels"]
            roi_pixels = total["roi_pixels"]
            oracle_pixels = total["oracle_pixels"]
            fp = total["false_positive_pixels"]
            union = oracle_pixels + roi_pixels - tp
            writer.writerow(
                {
                    "variant": variant.name,
                    "frames": total["frames"],
                    "tags_total": total["tags_total"],
                    "tags_covered50": total["tags_covered50"],
                    "tags_covered90": total["tags_covered90"],
                    "tags_covered99": total["tags_covered99"],
                    "tag_misses90": total["tags_total"] - total["tags_covered90"],
                    "precision": tp / roi_pixels if roi_pixels else 0.0,
                    "recall": tp / oracle_pixels if oracle_pixels else 0.0,
                    "iou": tp / union if union else 0.0,
                    "f1": (2 * tp) / (oracle_pixels + roi_pixels) if oracle_pixels + roi_pixels else 0.0,
                    "avg_iou": float(np.mean(total["ious"])) if total["ious"] else 0.0,
                    "min_iou": float(np.min(total["ious"])) if total["ious"] else 0.0,
                    "avg_fp_density": float(np.mean(total["fp_densities"])) if total["fp_densities"] else 0.0,
                    "max_fp_density": float(np.max(total["fp_densities"])) if total["fp_densities"] else 0.0,
                    "avg_area_ratio": float(np.mean(total["area_ratios"])) if total["area_ratios"] else 0.0,
                    "max_area_ratio": float(np.max(total["area_ratios"])) if total["area_ratios"] else 0.0,
                    "expected_box_precision": (
                        total["expected_box_hit_pixels"] / roi_pixels if roi_pixels else 0.0
                    ),
                    "expected_box_recall": (
                        total["expected_box_hit_pixels"] / total["expected_box_pixels"]
                        if total["expected_box_pixels"]
                        else 0.0
                    ),
                    "avg_outside_expected_box_ratio": (
                        float(np.mean(total["outside_expected_box_ratios"]))
                        if total["outside_expected_box_ratios"]
                        else 0.0
                    ),
                    "max_outside_expected_box_ratio": (
                        float(np.max(total["outside_expected_box_ratios"]))
                        if total["outside_expected_box_ratios"]
                        else 0.0
                    ),
                    "sum_outside_expected_box_pixels": total["outside_expected_box_pixels"],
                    "sum_false_positive_pixels": fp,
                    "avg_roi_count": float(np.mean(total["roi_counts"])) if total["roi_counts"] else 0.0,
                    "max_roi_count": int(np.max(total["roi_counts"])) if total["roi_counts"] else 0,
                    "min_tag_cover_min": float(np.min(total["min_tag_covers"])) if total["min_tag_covers"] else 0.0,
                    "strict_score_avg": float(np.mean(total["strict_scores"])) if total["strict_scores"] else 0.0,
                    "strict_score_suite": suite_strict_score(total),
                    "weighted_score_avg": float(np.mean(total["weighted_scores"])) if total["weighted_scores"] else 0.0,
                    "mask_ms_avg": float(np.mean(total["mask_ms"])) if total["mask_ms"] else 0.0,
                    "mask_ms_p95": float(np.percentile(total["mask_ms"], 95)) if total["mask_ms"] else 0.0,
                    "roi_ms_avg": float(np.mean(total["roi_ms"])) if total["roi_ms"] else 0.0,
                    "roi_ms_p95": float(np.percentile(total["roi_ms"], 95)) if total["roi_ms"] else 0.0,
                    "total_ms_avg": float(np.mean(total["total_ms"])) if total["total_ms"] else 0.0,
                    "total_ms_p95": float(np.percentile(total["total_ms"], 95)) if total["total_ms"] else 0.0,
                }
            )

    write_contact_sheet(
        visual_triplets,
        args.out / "visuals" / f"{visual_variant.name}_all_dim_original_golden_roi.png",
    )
    print(summary_path)
    print(per_frame_path)
    print(args.out / "visuals" / visual_variant.name)


if __name__ == "__main__":
    main()
