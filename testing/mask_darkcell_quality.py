#!/usr/bin/env python3
import argparse
import csv
import math
from dataclasses import dataclass
from pathlib import Path

import cv2
import numpy as np
from PIL import Image, ImageDraw

import mask_tilemean_quality as mtq
import roi_quality_experiment as rq


@dataclass(frozen=True)
class Variant:
    name: str
    kind: str
    a: int
    b: int
    c: int
    d: int = 0


DEFAULT_VARIANTS = [
    Variant("current_tilemean_t32_r1_thr8_rng12", "tilemean", 32, 1, 8, 12),
    Variant("tilemean_t32_r1_thr6_rng12", "tilemean", 32, 1, 6, 12),
    Variant("tilemean_t32_r1_thr10_rng12", "tilemean", 32, 1, 10, 12),
    Variant("tilemean_t32_r1_thr8_rng8", "tilemean", 32, 1, 8, 8),
    Variant("tilemean_t32_r1_thr8_rng16", "tilemean", 32, 1, 8, 16),
    Variant("interp_tilemean_t32_r1_thr6_rng12", "tilemean_interp", 32, 1, 6, 12),
    Variant("interp_tilemean_t32_r1_thr8_rng12", "tilemean_interp", 32, 1, 8, 12),
    Variant("sub8_tilemean_t32_r1_thr6_rng12", "tilemean_sub8", 32, 1, 6, 12),
    Variant("sub4_tilemean_t32_r1_thr6_rng12", "tilemean_sub4", 32, 1, 6, 12),
    Variant("tilemean_t32_r1_thr6_rng12_shift2_and", "tilemean_shift2_and", 32, 1, 6, 12),
    Variant("tilemean_t32_r1_thr6_rng12_shift2_fastedge", "tilemean_shift2_fastedge", 32, 1, 6, 12),
    Variant("tilemean_t32_r1_thr6_rng12_shift2_blockbits", "tilemean_shift2_blockbits", 32, 1, 6, 12),
    Variant("tilemean_t32_r1_thr8_rng8_shift2_blockbits", "tilemean_shift2_blockbits", 32, 1, 8, 8),
    Variant("tilemean_t32_r1_thr6_rng12_shift2_or", "tilemean_shift2_or", 32, 1, 6, 12),
    Variant("tilemean_t32_r1_thr6_rng12_shift4_maj2", "tilemean_shift4_maj2", 32, 1, 6, 12),
    Variant("tilemean_t24_r1_thr6_rng12", "tilemean", 24, 1, 6, 12),
    Variant("tilemean_t24_r1_thr8_rng12", "tilemean", 24, 1, 8, 12),
    Variant("interp_tilemean_t24_r1_thr6_rng12", "tilemean_interp", 24, 1, 6, 12),
    Variant("tilemean_t16_r2_thr6_rng12", "tilemean", 16, 2, 6, 12),
    Variant("tilemean_t16_r2_thr8_rng12", "tilemean", 16, 2, 8, 12),
    Variant("interp_tilemean_t16_r2_thr6_rng12", "tilemean_interp", 16, 2, 6, 12),
    Variant("blackhat_k31_thr8", "blackhat", 31, 8, 0),
    Variant("blackhat_k31_thr12", "blackhat", 31, 12, 0),
    Variant("blackhat_k41_thr8", "blackhat", 41, 8, 0),
    Variant("blackhat_k41_thr12", "blackhat", 41, 12, 0),
    Variant("blackhat_k41_thr16", "blackhat", 41, 16, 0),
    Variant("blackhat_k61_thr12", "blackhat", 61, 12, 0),
    Variant("boxdiff_k41_thr8", "boxdiff", 41, 8, 0),
    Variant("boxdiff_k61_thr8", "boxdiff", 61, 8, 0),
    Variant("boxdiff_k61_thr12", "boxdiff", 61, 12, 0),
    Variant("adapt_mean_b41_c6", "adaptive_mean", 41, 6, 0),
    Variant("adapt_mean_b61_c6", "adaptive_mean", 61, 6, 0),
    Variant("adapt_mean_b61_c9", "adaptive_mean", 61, 9, 0),
    Variant("clahe_tilemean_t32_thr8", "clahe_tilemean", 32, 1, 8, 12),
]


def parse_ids(text: str) -> list[int]:
    if not text:
        return []
    return [int(item) for item in text.split(";") if item != ""]


def marker_image(dictionary, marker_id: int, side: int = 96) -> np.ndarray:
    if hasattr(cv2.aruco, "generateImageMarker"):
        return cv2.aruco.generateImageMarker(dictionary, marker_id, side)
    img = np.zeros((side, side), dtype=np.uint8)
    cv2.aruco.drawMarker(dictionary, marker_id, side, img, 1)
    return img


def warp_marker_mask(
    gray: np.ndarray,
    dictionary,
    marker_id: int,
    quad: list[tuple[int, int]],
    side: int = 96,
) -> np.ndarray:
    marker = marker_image(dictionary, marker_id, side)
    src_corners = np.float32([[0, 0], [side - 1, 0], [side - 1, side - 1], [0, side - 1]])
    dst = np.float32(quad)
    best_mask = None
    best_score = -1.0e9
    # The detector corner order/rotation is not guaranteed to match generated marker orientation.
    # Pick the rotation whose projected black-vs-white contrast best matches the actual image.
    for turns in range(4):
        rotated = np.rot90(marker, turns)
        black = (rotated < 128).astype(np.uint8) * 255
        white = (rotated >= 128).astype(np.uint8) * 255
        transform = cv2.getPerspectiveTransform(src_corners, dst)
        black_warp = cv2.warpPerspective(
            black,
            transform,
            (gray.shape[1], gray.shape[0]),
            flags=cv2.INTER_NEAREST,
            borderMode=cv2.BORDER_CONSTANT,
            borderValue=0,
        )
        white_warp = cv2.warpPerspective(
            white,
            transform,
            (gray.shape[1], gray.shape[0]),
            flags=cv2.INTER_NEAREST,
            borderMode=cv2.BORDER_CONSTANT,
            borderValue=0,
        )
        black_pixels = black_warp > 0
        white_pixels = white_warp > 0
        if not black_pixels.any() or not white_pixels.any():
            continue
        score = float(gray[white_pixels].mean()) - float(gray[black_pixels].mean())
        if score > best_score:
            best_score = score
            best_mask = black_pixels
    return best_mask if best_mask is not None else np.zeros_like(gray, dtype=bool)


def build_darkcell_oracle(
    gray: np.ndarray,
    detections_csv: Path,
) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    dictionary = cv2.aruco.getPredefinedDictionary(cv2.aruco.DICT_APRILTAG_16h5)
    with detections_csv.open(newline="") as f:
        rows = list(csv.DictReader(f))
    if not rows:
        return (
            np.zeros_like(gray, dtype=bool),
            np.zeros_like(gray, dtype=np.uint16),
            np.zeros((0,), dtype=np.int64),
        )
    ids = parse_ids(rows[0].get("ids", ""))
    quads = rq.parse_corners(rows[0].get("corners", ""))
    oracle = np.zeros_like(gray, dtype=bool)
    labels = np.zeros_like(gray, dtype=np.uint16)
    tag_pixels = np.zeros((len(quads),), dtype=np.int64)
    for index, (marker_id, quad) in enumerate(zip(ids, quads)):
        mask = warp_marker_mask(gray, dictionary, marker_id, quad)
        label = min(index + 1, np.iinfo(np.uint16).max)
        new_pixels = mask & ~oracle
        oracle |= new_pixels
        labels[new_pixels] = label
        tag_pixels[index] = int(new_pixels.sum())
    return oracle, labels, tag_pixels


def tilemean(gray: np.ndarray, variant: Variant) -> np.ndarray:
    return mtq.tilemean_mask(gray, mtq.Variant(variant.name, variant.a, variant.b, variant.c, variant.d))


def tile_stats(gray: np.ndarray, tile: int, radius: int) -> tuple[np.ndarray, np.ndarray]:
    height, width = gray.shape
    tile = max(1, tile)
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

    return backgrounds, ranges


def tile_stats_with_min(gray: np.ndarray, tile: int, radius: int) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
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
                mins[ty, tx] = int(block.min())
                ranges[ty, tx] = int(block.max()) - int(mins[ty, tx])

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


def tilemean_interp(gray: np.ndarray, variant: Variant) -> np.ndarray:
    backgrounds, ranges = tile_stats(gray, variant.a, variant.b)
    height, width = gray.shape
    bg = cv2.resize(backgrounds.astype(np.float32), (width, height), interpolation=cv2.INTER_LINEAR)
    rg = cv2.resize(ranges.astype(np.float32), (width, height), interpolation=cv2.INTER_LINEAR)
    threshold = max(0, variant.c)
    return (rg >= float(variant.d)) & (gray.astype(np.float32) <= bg - float(threshold))


def interp_at(grid: np.ndarray, tile: int, x: int, y: int) -> float:
    tile_h, tile_w = grid.shape
    tx = min(x // tile, tile_w - 1)
    ty = min(y // tile, tile_h - 1)
    tx1 = min(tx + 1, tile_w - 1)
    ty1 = min(ty + 1, tile_h - 1)
    dx = (x - tx * tile) / float(tile)
    dy = (y - ty * tile) / float(tile)
    top = float(grid[ty, tx]) * (1.0 - dx) + float(grid[ty, tx1]) * dx
    bot = float(grid[ty1, tx]) * (1.0 - dx) + float(grid[ty1, tx1]) * dx
    return top * (1.0 - dy) + bot * dy


def tilemean_subtile(gray: np.ndarray, variant: Variant, step: int) -> np.ndarray:
    backgrounds, ranges = tile_stats(gray, variant.a, variant.b)
    height, width = gray.shape
    out = np.zeros((height, width), dtype=bool)
    threshold = max(0, variant.c)
    step = max(1, step)
    for y0 in range(0, height, step):
        y1 = min(y0 + step, height)
        cy = min(height - 1, y0 + step // 2)
        for x0 in range(0, width, step):
            x1 = min(x0 + step, width)
            cx = min(width - 1, x0 + step // 2)
            rg = interp_at(ranges, variant.a, cx, cy)
            if rg < float(variant.d):
                continue
            bg = interp_at(backgrounds, variant.a, cx, cy)
            cutoff = bg - float(threshold)
            out[y0:y1, x0:x1] = gray[y0:y1, x0:x1].astype(np.float32) <= cutoff
    return out


def shifted_tilemean(gray: np.ndarray, variant: Variant, shift_x: int, shift_y: int) -> np.ndarray:
    if shift_x == 0 and shift_y == 0:
        return tilemean(gray, variant)
    padded = cv2.copyMakeBorder(
        gray,
        shift_y,
        0,
        shift_x,
        0,
        cv2.BORDER_REPLICATE,
    )
    shifted = tilemean(padded, variant)
    return shifted[shift_y : shift_y + gray.shape[0], shift_x : shift_x + gray.shape[1]]


def shifted_tilemean_combo(gray: np.ndarray, variant: Variant, mode: str) -> np.ndarray:
    half = max(1, variant.a // 2)
    masks = [
        shifted_tilemean(gray, variant, 0, 0),
        shifted_tilemean(gray, variant, half, half),
    ]
    if mode == "and":
        return masks[0] & masks[1]
    if mode == "or":
        return masks[0] | masks[1]
    if mode == "maj2":
        masks.extend(
            [
                shifted_tilemean(gray, variant, half, 0),
                shifted_tilemean(gray, variant, 0, half),
            ]
        )
        votes = np.zeros_like(gray, dtype=np.uint8)
        for mask in masks:
            votes += mask.astype(np.uint8)
        return votes >= 2
    raise ValueError(f"unknown shifted tilemean mode {mode}")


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


def shifted_tilemean_fastedge(gray: np.ndarray, variant: Variant) -> np.ndarray:
    tile = max(1, variant.a)
    shift = max(1, tile // 2)
    height, width = gray.shape
    bg_a, range_a, min_a = tile_stats_with_min(gray, tile, variant.b)
    bg_b, range_b, min_b = shifted_fastedge_stats_with_min(gray, tile, variant.b, shift, shift)
    out = np.zeros_like(gray, dtype=bool)
    threshold = max(0, variant.c)
    min_range = max(0, variant.d)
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


def shifted_tilemean_blockbits(gray: np.ndarray, variant: Variant) -> np.ndarray:
    tile = max(1, variant.a)
    shift = max(1, tile // 2)
    height, width = gray.shape
    bg_a, range_a, min_a = tile_stats_with_min(gray, tile, variant.b)
    padded = cv2.copyMakeBorder(
        gray,
        shift,
        0,
        shift,
        0,
        cv2.BORDER_REPLICATE,
    )
    bg_b, range_b, min_b = tile_stats_with_min(padded, tile, variant.b)
    out = np.zeros_like(gray, dtype=bool)
    threshold = max(0, variant.c)
    min_range = max(0, variant.d)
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
            out[y0:y1, x0:x1] = True
    return out


def blackhat(gray: np.ndarray, kernel: int, threshold: int) -> np.ndarray:
    element = cv2.getStructuringElement(cv2.MORPH_RECT, (kernel, kernel))
    response = cv2.morphologyEx(gray, cv2.MORPH_BLACKHAT, element)
    return response >= threshold


def boxdiff(gray: np.ndarray, kernel: int, threshold: int) -> np.ndarray:
    mean = cv2.blur(gray, (kernel, kernel), borderType=cv2.BORDER_REPLICATE)
    response = mean.astype(np.int16) - gray.astype(np.int16)
    return response >= threshold


def adaptive_mean(gray: np.ndarray, block: int, c_value: int) -> np.ndarray:
    if block % 2 == 0:
        block += 1
    return cv2.adaptiveThreshold(
        gray,
        255,
        cv2.ADAPTIVE_THRESH_MEAN_C,
        cv2.THRESH_BINARY_INV,
        block,
        c_value,
    ) > 0


def clahe_tilemean(gray: np.ndarray, variant: Variant) -> np.ndarray:
    clahe = cv2.createCLAHE(clipLimit=2.0, tileGridSize=(8, 8))
    eq = clahe.apply(gray)
    return mtq.tilemean_mask(eq, mtq.Variant(variant.name, variant.a, variant.b, variant.c, variant.d))


def candidate_mask(gray: np.ndarray, variant: Variant) -> np.ndarray:
    if variant.kind == "tilemean":
        return tilemean(gray, variant)
    if variant.kind == "tilemean_interp":
        return tilemean_interp(gray, variant)
    if variant.kind == "tilemean_sub8":
        return tilemean_subtile(gray, variant, 8)
    if variant.kind == "tilemean_sub4":
        return tilemean_subtile(gray, variant, 4)
    if variant.kind == "tilemean_shift2_and":
        return shifted_tilemean_combo(gray, variant, "and")
    if variant.kind == "tilemean_shift2_fastedge":
        return shifted_tilemean_fastedge(gray, variant)
    if variant.kind == "tilemean_shift2_blockbits":
        return shifted_tilemean_blockbits(gray, variant)
    if variant.kind == "tilemean_shift2_or":
        return shifted_tilemean_combo(gray, variant, "or")
    if variant.kind == "tilemean_shift4_maj2":
        return shifted_tilemean_combo(gray, variant, "maj2")
    if variant.kind == "blackhat":
        return blackhat(gray, variant.a, variant.b)
    if variant.kind == "boxdiff":
        return boxdiff(gray, variant.a, variant.b)
    if variant.kind == "adaptive_mean":
        return adaptive_mean(gray, variant.a, variant.b)
    if variant.kind == "clahe_tilemean":
        return clahe_tilemean(gray, variant)
    raise ValueError(f"unknown variant kind {variant.kind}")


def score(candidate: np.ndarray, oracle: np.ndarray, labels: np.ndarray, tag_pixels: np.ndarray) -> dict[str, float]:
    candidate_pixels = int(candidate.sum())
    oracle_pixels = int(oracle.sum())
    tp = int(np.logical_and(candidate, oracle).sum())
    fp = candidate_pixels - tp
    union = oracle_pixels + candidate_pixels - tp
    tag_hits = np.zeros_like(tag_pixels)
    if tag_pixels.size:
        hit_labels = labels[np.logical_and(candidate, oracle)]
        hit_labels = hit_labels[hit_labels > 0].astype(np.int64) - 1
        if hit_labels.size:
            tag_hits += np.bincount(hit_labels, minlength=tag_pixels.size)[: tag_pixels.size]
    covers = np.zeros_like(tag_pixels)
    nonzero = tag_pixels > 0
    covers[nonzero] = (tag_hits[nonzero] * 1000) // tag_pixels[nonzero]
    tags_total = int(nonzero.sum())
    return {
        "oracle_pixels": oracle_pixels,
        "candidate_pixels": candidate_pixels,
        "true_positive_pixels": tp,
        "false_positive_pixels": fp,
        "precision": tp / candidate_pixels if candidate_pixels else 0.0,
        "recall": tp / oracle_pixels if oracle_pixels else 0.0,
        "iou": tp / union if union else 0.0,
        "f1": (2 * tp) / (oracle_pixels + candidate_pixels) if oracle_pixels + candidate_pixels else 0.0,
        "tags_covered50": int((covers[nonzero] >= 500).sum()) if tags_total else 0,
        "tags_covered70": int((covers[nonzero] >= 700).sum()) if tags_total else 0,
        "tags_covered90": int((covers[nonzero] >= 900).sum()) if tags_total else 0,
        "tags_total": tags_total,
        "avg_tag_cover": float(covers[nonzero].mean() / 1000.0) if tags_total else 0.0,
        "min_tag_cover": float(covers[nonzero].min() / 1000.0) if tags_total else 0.0,
    }


def mask_image(mask: np.ndarray) -> Image.Image:
    return Image.fromarray(np.where(mask, 255, 0).astype(np.uint8), mode="L").convert("RGB")


def contact_sheet(rows: list[list[Image.Image]], path: Path, panel_width: int) -> None:
    scaled_rows = []
    for row in rows:
        scaled = []
        for image in row:
            scale = panel_width / image.width
            scaled.append(image.resize((panel_width, max(1, round(image.height * scale))), Image.Resampling.NEAREST))
        scaled_rows.append(scaled)
    width = panel_width * max(len(row) for row in scaled_rows)
    heights = [max(image.height for image in row) for row in scaled_rows]
    sheet = Image.new("RGB", (width, sum(heights)), (255, 255, 255))
    y = 0
    for row, height in zip(scaled_rows, heights):
        x = 0
        for image in row:
            sheet.paste(image, (x, y))
            x += panel_width
        y += height
    path.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(path)


def label_image(image: Image.Image, label: str) -> Image.Image:
    out = image.convert("RGB")
    draw = ImageDraw.Draw(out)
    draw.rectangle((0, 0, min(out.width, 360), 24), fill=(0, 0, 0))
    draw.text((5, 5), label, fill=(255, 255, 255))
    return out


FOCUS_VISUAL_VARIANTS = [
    "current_tilemean_t32_r1_thr8_rng12",
    "tilemean_t32_r1_thr6_rng12",
    "interp_tilemean_t32_r1_thr6_rng12",
    "sub8_tilemean_t32_r1_thr6_rng12",
    "sub4_tilemean_t32_r1_thr6_rng12",
    "tilemean_t32_r1_thr6_rng12_shift2_and",
    "tilemean_t32_r1_thr6_rng12_shift2_fastedge",
    "tilemean_t32_r1_thr6_rng12_shift2_blockbits",
    "tilemean_t32_r1_thr8_rng8_shift2_blockbits",
    "tilemean_t32_r1_thr6_rng12_shift4_maj2",
    "tilemean_t24_r1_thr6_rng12",
    "interp_tilemean_t24_r1_thr6_rng12",
    "tilemean_t16_r2_thr6_rng12",
    "interp_tilemean_t16_r2_thr6_rng12",
]


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--suite", type=Path, default=Path("testing/detector_registry/mask_oracle_suite_20260605"))
    parser.add_argument("--raw-root", type=Path, default=Path("testing/aruco16h5_webcam_cases"))
    parser.add_argument("--out", type=Path, default=Path("testing/detector_registry/mask_oracle_suite_20260605/mask_darkcell_quality_20260606"))
    parser.add_argument("--panel-width", type=int, default=320)
    parser.add_argument("--visual-count", type=int, default=16)
    args = parser.parse_args()

    frames = rq.load_frame_summary(args.suite / "frame_summary.csv")
    labels = list(frames.keys())
    args.out.mkdir(parents=True, exist_ok=True)
    per_frame_rows = []
    totals = {
        variant.name: {
            "frames": 0,
            "oracle_pixels": 0,
            "candidate_pixels": 0,
            "true_positive_pixels": 0,
            "false_positive_pixels": 0,
            "tags_total": 0,
            "tags_covered50": 0,
            "tags_covered70": 0,
            "tags_covered90": 0,
            "ious": [],
            "f1s": [],
            "min_covers": [],
        }
        for variant in DEFAULT_VARIANTS
    }
    visual_cache = {}

    for label in labels:
        info = frames[label]
        gray = np.fromfile(args.raw_root / f"{label}.gray.raw", dtype=np.uint8).reshape((info.height, info.width))
        oracle, oracle_labels, tag_pixels = build_darkcell_oracle(gray, args.suite / "frames" / label / "detections.csv")
        visual_cache[label] = {
            "gray": gray,
            "golden_dark": oracle,
        }
        for variant in DEFAULT_VARIANTS:
            candidate = candidate_mask(gray, variant)
            row = {
                "label": label,
                "variant": variant.name,
                "width": info.width,
                "height": info.height,
                **score(candidate, oracle, oracle_labels, tag_pixels),
            }
            per_frame_rows.append(row)
            total = totals[variant.name]
            total["frames"] += 1
            for key in [
                "oracle_pixels",
                "candidate_pixels",
                "true_positive_pixels",
                "false_positive_pixels",
                "tags_total",
                "tags_covered50",
                "tags_covered70",
                "tags_covered90",
            ]:
                total[key] += int(row[key])
            total["ious"].append(float(row["iou"]))
            total["f1s"].append(float(row["f1"]))
            total["min_covers"].append(float(row["min_tag_cover"]))
            if variant.name in set(FOCUS_VISUAL_VARIANTS):
                visual_cache[label][variant.name] = candidate

    summary_rows = []
    for variant in DEFAULT_VARIANTS:
        total = totals[variant.name]
        tp = total["true_positive_pixels"]
        cand = total["candidate_pixels"]
        oracle_pixels = total["oracle_pixels"]
        union = oracle_pixels + cand - tp
        tag70_rate = total["tags_covered70"] / max(1, total["tags_total"])
        precision = tp / cand if cand else 0.0
        recall = tp / oracle_pixels if oracle_pixels else 0.0
        # Coverage first, then precision/noise. This is only a ranking helper.
        score_value = (tag70_rate**8) * ((2 * precision * recall) / max(1.0e-9, precision + recall))
        summary_rows.append(
            {
                "variant": variant.name,
                "frames": total["frames"],
                "tags_total": total["tags_total"],
                "tags_covered50": total["tags_covered50"],
                "tags_covered70": total["tags_covered70"],
                "tags_covered90": total["tags_covered90"],
                "tag_misses70": total["tags_total"] - total["tags_covered70"],
                "precision": precision,
                "recall": recall,
                "iou": tp / union if union else 0.0,
                "f1": (2 * tp) / (oracle_pixels + cand) if oracle_pixels + cand else 0.0,
                "avg_iou": float(np.mean(total["ious"])),
                "min_iou": float(np.min(total["ious"])),
                "avg_min_tag_cover": float(np.mean(total["min_covers"])),
                "min_tag_cover_min": float(np.min(total["min_covers"])),
                "false_positive_pixels": total["false_positive_pixels"],
                "rank_score": score_value,
            }
        )
    summary_rows.sort(
        key=lambda row: (
            float(row["rank_score"]),
            int(row["tags_covered70"]),
            float(row["f1"]),
            -int(row["false_positive_pixels"]),
        ),
        reverse=True,
    )

    with (args.out / "darkcell_mask_scores_per_frame.csv").open("w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(per_frame_rows[0].keys()))
        writer.writeheader()
        writer.writerows(per_frame_rows)
    with (args.out / "darkcell_mask_scores_summary.csv").open("w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(summary_rows[0].keys()))
        writer.writeheader()
        writer.writerows(summary_rows)

    current_rows = [row for row in per_frame_rows if row["variant"] == "current_tilemean_t32_r1_thr8_rng12"]
    shadow_labels = [
        row["label"]
        for row in sorted(
            current_rows,
            key=lambda row: (float(row["min_tag_cover"]), float(row["f1"])),
        )[: args.visual_count]
    ]
    visual_variants = [
        variant
        for variant in FOCUS_VISUAL_VARIANTS
        if variant in visual_cache[labels[0]]
    ]
    rows = []
    for label in shadow_labels:
        cache = visual_cache[label]
        row = [
            label_image(Image.fromarray(cache["gray"], mode="L"), f"{label} original"),
            label_image(mask_image(cache["golden_dark"]), f"{label} golden_dark"),
        ]
        for variant in visual_variants:
            row.append(label_image(mask_image(cache[variant]), f"{label} {variant}"))
        rows.append(row)
    contact_sheet(rows, args.out / "shadow_worst_mask_comparison_sheet.png", args.panel_width)

    all_rows = []
    for label in labels:
        cache = visual_cache[label]
        row = [
            label_image(Image.fromarray(cache["gray"], mode="L"), f"{label} original"),
            label_image(mask_image(cache["golden_dark"]), f"{label} golden_dark"),
        ]
        for variant in visual_variants:
            row.append(label_image(mask_image(cache[variant]), f"{label} {variant}"))
        all_rows.append(row)
    contact_sheet(all_rows, args.out / "all78_antistair_candidate_comparison_sheet.png", args.panel_width)

    for variant in visual_variants:
        variant_rows = [
            [
                label_image(Image.fromarray(visual_cache[label]["gray"], mode="L"), f"{label} original"),
                label_image(mask_image(visual_cache[label]["golden_dark"]), f"{label} golden_dark"),
                label_image(mask_image(visual_cache[label][variant]), f"{label} {variant}"),
            ]
            for label in labels
        ]
        contact_sheet(variant_rows, args.out / f"all78_{variant}_sheet.png", args.panel_width)
    print(args.out)
    print("visual_labels=" + ",".join(shadow_labels))
    print("visual_variants=" + ",".join(visual_variants))


if __name__ == "__main__":
    main()
