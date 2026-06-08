#!/usr/bin/env python3
import argparse
import csv
import math
from dataclasses import dataclass
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw


@dataclass(frozen=True)
class FrameInfo:
    label: str
    width: int
    height: int


@dataclass(frozen=True)
class Variant:
    name: str
    tile: int
    radius: int
    threshold: int
    min_range: int = 0


DEFAULT_VARIANTS = [
    Variant("tilemean_t16_r2_thr6", 16, 2, 6),
    Variant("tilemean_t16_r2_thr8", 16, 2, 8),
    Variant("tilemean_t16_r2_thr10", 16, 2, 10),
    Variant("tilemean_t16_r2_thr12", 16, 2, 12),
    Variant("tilemean_t24_r1_thr8", 24, 1, 8),
    Variant("tilemean_t24_r1_thr10", 24, 1, 10),
    Variant("tilemean_t24_r1_thr12", 24, 1, 12),
    Variant("tilemean_t32_r1_thr6", 32, 1, 6),
    Variant("tilemean_t32_r1_thr8", 32, 1, 8),
    Variant("tilemean_t32_r1_thr8_range12", 32, 1, 8, 12),
    Variant("tilemean_t32_r1_thr10", 32, 1, 10),
    Variant("tilemean_t32_r1_thr12", 32, 1, 12),
    Variant("tilemean_t32_r1_thr14", 32, 1, 14),
    Variant("tilemean_t64_r1_thr8", 64, 1, 8),
    Variant("tilemean_t64_r1_thr10", 64, 1, 10),
]


def parse_variant(spec: str) -> Variant:
    parts = spec.split(":")
    if len(parts) not in (4, 5):
        raise ValueError(f"variant must be name:tile:radius:threshold[:min_range], got {spec}")
    name, tile, radius, threshold, *rest = parts
    min_range = int(rest[0]) if rest else 0
    return Variant(name, int(tile), int(radius), int(threshold), min_range)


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


def build_oracle(width: int, height: int, detections_csv: Path) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    with detections_csv.open(newline="") as f:
        rows = list(csv.DictReader(f))
    if not rows:
        return (
            np.zeros((height, width), dtype=bool),
            np.zeros((height, width), dtype=np.uint16),
            np.zeros((0,), dtype=np.int64),
        )
    quads = parse_corners(rows[0].get("corners", ""))
    oracle = np.zeros((height, width), dtype=bool)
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
        for y in range(min_y, max_y + 1):
            for x in range(min_x, max_x + 1):
                if oracle[y, x]:
                    continue
                if point_in_quad(x + 0.5, y + 0.5, quad):
                    oracle[y, x] = True
                    labels[y, x] = label
                    tag_pixels[index] += 1
    return oracle, labels, tag_pixels


def tilemean_mask(gray: np.ndarray, variant: Variant) -> np.ndarray:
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


def score_mask(candidate: np.ndarray, oracle: np.ndarray, labels: np.ndarray, tag_pixels: np.ndarray) -> dict[str, float]:
    candidate_pixels = int(candidate.sum())
    oracle_pixels = int(oracle.sum())
    true_positive_pixels = int(np.logical_and(candidate, oracle).sum())
    false_positive_pixels = candidate_pixels - true_positive_pixels
    union_pixels = oracle_pixels + candidate_pixels - true_positive_pixels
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
        "true_positive_pixels": true_positive_pixels,
        "false_positive_pixels": false_positive_pixels,
        "precision": true_positive_pixels / candidate_pixels if candidate_pixels else 0.0,
        "recall": true_positive_pixels / oracle_pixels if oracle_pixels else 0.0,
        "iou": true_positive_pixels / union_pixels if union_pixels else 0.0,
        "f1": (2 * true_positive_pixels) / (oracle_pixels + candidate_pixels)
        if oracle_pixels + candidate_pixels
        else 0.0,
        "fp_density": false_positive_pixels / candidate.size if candidate.size else 0.0,
        "tags_covered": int((covers >= 50).sum()),
        "tags_total": tags_total,
        "avg_tag_cover": float(covers[nonzero].mean() / 1000.0) if tags_total else 0.0,
        "min_tag_cover": float(covers[nonzero].min() / 1000.0) if tags_total else 0.0,
    }


def mask_image(mask: np.ndarray) -> Image.Image:
    return Image.fromarray(np.where(mask, 255, 0).astype(np.uint8), mode="L")


def make_triplet(gray: np.ndarray, oracle: np.ndarray, candidate: np.ndarray, label: str, variant: str, scale_width: int) -> Image.Image:
    h, w = gray.shape
    scale = scale_width / w
    panel_w = scale_width
    panel_h = max(1, round(h * scale))
    strip_h = 24
    panels = [
        Image.fromarray(gray, mode="L"),
        mask_image(oracle),
        mask_image(candidate),
    ]
    titles = [label, "golden", variant]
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


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--suite", type=Path, default=Path("testing/detector_registry/mask_oracle_suite_20260605"))
    parser.add_argument("--raw-root", type=Path, default=Path("testing/aruco16h5_webcam_cases"))
    parser.add_argument("--out", type=Path, default=Path("testing/detector_registry/mask_oracle_suite_20260605/tilemean_quality_20260605"))
    parser.add_argument("--labels", nargs="*", default=None)
    parser.add_argument("--group", choices=["cap-g5", "all"], default="cap-g5")
    parser.add_argument("--variant", action="append", default=[])
    parser.add_argument("--visual-variant", default=None)
    parser.add_argument("--panel-width", type=int, default=320)
    args = parser.parse_args()

    variants = [parse_variant(spec) for spec in args.variant] if args.variant else DEFAULT_VARIANTS
    frames = load_frame_summary(args.suite / "frame_summary.csv")
    labels = args.labels
    if labels is None:
        if args.group == "cap-g5":
            labels = [f"cap{i:03}" for i in range(1, 23)] + [f"g5-cap{i:03}" for i in range(1, 10)]
        else:
            labels = list(frames.keys())

    args.out.mkdir(parents=True, exist_ok=True)
    per_frame_path = args.out / "tilemean_mask_scores_per_frame.csv"
    summary_path = args.out / "tilemean_mask_scores_summary.csv"
    visual_variant = args.visual_variant or variants[0].name
    visual_triplets: list[Image.Image] = []

    totals = {
        variant.name: {
            "frames": 0,
            "oracle_pixels": 0,
            "candidate_pixels": 0,
            "true_positive_pixels": 0,
            "false_positive_pixels": 0,
            "ious": [],
            "fp_densities": [],
            "min_tag_covers": [],
        }
        for variant in variants
    }

    with per_frame_path.open("w", newline="") as f:
        fieldnames = [
            "label",
            "variant",
            "width",
            "height",
            "oracle_pixels",
            "candidate_pixels",
            "true_positive_pixels",
            "false_positive_pixels",
            "precision",
            "recall",
            "iou",
            "f1",
            "fp_density",
            "tags_covered",
            "tags_total",
            "avg_tag_cover",
            "min_tag_cover",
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
            oracle, oracle_labels, tag_pixels = build_oracle(
                info.width,
                info.height,
                args.suite / "frames" / label / "detections.csv",
            )
            for variant in variants:
                candidate = tilemean_mask(gray, variant)
                score = score_mask(candidate, oracle, oracle_labels, tag_pixels)
                row = {
                    "label": label,
                    "variant": variant.name,
                    "width": info.width,
                    "height": info.height,
                    **score,
                }
                writer.writerow(row)
                total = totals[variant.name]
                total["frames"] += 1
                for key in [
                    "oracle_pixels",
                    "candidate_pixels",
                    "true_positive_pixels",
                    "false_positive_pixels",
                ]:
                    total[key] += int(score[key])
                total["ious"].append(float(score["iou"]))
                total["fp_densities"].append(float(score["fp_density"]))
                total["min_tag_covers"].append(float(score["min_tag_cover"]))
                if variant.name == visual_variant:
                    frame_dir = args.out / "visuals" / visual_variant
                    frame_dir.mkdir(parents=True, exist_ok=True)
                    mask_image(oracle).save(frame_dir / f"{label}_golden_bw.png")
                    mask_image(candidate).save(frame_dir / f"{label}_{visual_variant}_bw.png")
                    Image.fromarray(gray, mode="L").save(frame_dir / f"{label}_original_gray.png")
                    triplet = make_triplet(gray, oracle, candidate, label, visual_variant, args.panel_width)
                    triplet.save(frame_dir / f"{label}_original_golden_proposed.png")
                    visual_triplets.append(triplet)

    with summary_path.open("w", newline="") as f:
        fieldnames = [
            "variant",
            "frames",
            "precision",
            "recall",
            "iou",
            "f1",
            "avg_iou",
            "min_iou",
            "avg_fp_density",
            "max_fp_density",
            "sum_false_positive_pixels",
            "min_tag_cover_min",
        ]
        writer = csv.DictWriter(f, fieldnames=fieldnames)
        writer.writeheader()
        for variant in variants:
            total = totals[variant.name]
            tp = total["true_positive_pixels"]
            cand = total["candidate_pixels"]
            oracle_pixels = total["oracle_pixels"]
            fp = total["false_positive_pixels"]
            union = oracle_pixels + cand - tp
            writer.writerow(
                {
                    "variant": variant.name,
                    "frames": total["frames"],
                    "precision": tp / cand if cand else 0.0,
                    "recall": tp / oracle_pixels if oracle_pixels else 0.0,
                    "iou": tp / union if union else 0.0,
                    "f1": (2 * tp) / (oracle_pixels + cand) if oracle_pixels + cand else 0.0,
                    "avg_iou": float(np.mean(total["ious"])) if total["ious"] else 0.0,
                    "min_iou": float(np.min(total["ious"])) if total["ious"] else 0.0,
                    "avg_fp_density": float(np.mean(total["fp_densities"]))
                    if total["fp_densities"]
                    else 0.0,
                    "max_fp_density": float(np.max(total["fp_densities"]))
                    if total["fp_densities"]
                    else 0.0,
                    "sum_false_positive_pixels": fp,
                    "min_tag_cover_min": float(np.min(total["min_tag_covers"]))
                    if total["min_tag_covers"]
                    else 0.0,
                }
            )

    write_contact_sheet(visual_triplets, args.out / "visuals" / f"{visual_variant}_all_dim_original_golden_proposed.png")
    print(summary_path)
    print(per_frame_path)
    print(args.out / "visuals" / visual_variant)


if __name__ == "__main__":
    main()
