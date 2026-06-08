#!/usr/bin/env python3
import csv
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage

sys.path.insert(0, str(Path(__file__).resolve().parent))
import roi_quality_experiment as rq  # noqa: E402


ROOT = Path("testing/detector_registry/mask_oracle_suite_20260605")
RAW = Path("testing/aruco16h5_webcam_cases")
OUT = ROOT / "current_mask_roi_pipeline_all78_20260606"
FRAME_DIR = OUT / "frames"

MASK_VARIANT = rq.MaskVariant("raw_tilemean_t32_r1_thr8_range12", 32, 1, 8, 12)

CHEAP_TREE_FEATURE = [
    4, 4, 2, 4, 2, -2, -2, -2, 4, 1, -2, -2, 2, -2, -2, 2,
    1, 2, -2, -2, 2, -2, -2, 1, 2, -2, -2, 3, -2, -2, 4, 0,
    2, 1, -2, -2, 3, -2, -2, 2, 0, -2, -2, 1, -2, -2, 2, 1,
    2, -2, -2, 0, -2, -2, 0, 4, -2, -2, 1, -2, -2,
]
CHEAP_TREE_THRESHOLD = [
    6.5, 1.5, 3.92969, 0.5, 1.0, -2.0, -2.0, -2.0, 0.5, 11.5,
    -2.0, -2.0, 20.0391, -2.0, -2.0, 17.9922, 1.5, 3.0, -2.0,
    -2.0, 15.9922, -2.0, -2.0, 63.5, 21.9922, -2.0, -2.0,
    0.5, -2.0, -2.0, 10.5, 2.5, 27.9922, 7.5, -2.0, -2.0,
    0.5, -2.0, -2.0, 23.9922, 63.5, -2.0, -2.0, 20.5, -2.0,
    -2.0, 144.07, 74.5, 74.0078, -2.0, -2.0, 7.5, -2.0, -2.0,
    38.5, 15.5, -2.0, -2.0, 74.5, -2.0, -2.0,
]
CHEAP_TREE_LEFT = [
    1, 2, 3, 4, 5, -1, -1, -1, 9, 10, -1, -1, 13, -1, -1, 16,
    17, 18, -1, -1, 21, -1, -1, 24, 25, -1, -1, 28, -1, -1,
    31, 32, 33, 34, -1, -1, 37, -1, -1, 40, 41, -1, -1, 44,
    -1, -1, 47, 48, 49, -1, -1, 52, -1, -1, 55, 56, -1, -1,
    59, -1, -1,
]
CHEAP_TREE_RIGHT = [
    30, 15, 8, 7, 6, -1, -1, -1, 12, 11, -1, -1, 14, -1, -1,
    23, 20, 19, -1, -1, 22, -1, -1, 27, 26, -1, -1, 29, -1,
    -1, 46, 39, 36, 35, -1, -1, 38, -1, -1, 43, 42, -1, -1,
    45, -1, -1, 54, 51, 50, -1, -1, 53, -1, -1, 58, 57, -1,
    -1, 60, -1, -1,
]
CHEAP_TREE_PROB_POS = [
    0.60219, 0.115795, 0.0345979, 0.296835, 0.258856, 0.0,
    0.27045, 0.911765, 0.0258581, 0.0191767, 0.0172185, 0.0749097,
    0.115533, 0.427673, 0.0685839, 0.277454, 0.749604, 0.605485,
    0.934638, 0.267322, 0.852701, 0.89165, 0.667823, 0.210086,
    0.179703, 0.428139, 0.167027, 0.679752, 0.0283286, 0.731001,
    0.826969, 0.622224, 0.442572, 0.677347, 0.568852, 0.807453,
    0.391095, 0.673768, 0.338309, 0.797223, 0.911008, 0.938935,
    0.834887, 0.761552, 0.355042, 0.812026, 0.877015, 0.884739,
    0.870173, 0.883689, 0.820054, 0.931158, 0.813953, 0.933111,
    0.777216, 0.810815, 0.776898, 0.886564, 0.58691, 0.447861,
    0.783989,
]


def eval_tree(features: list[float]) -> float:
    node = 0
    while True:
        feature = CHEAP_TREE_FEATURE[node]
        if feature < 0:
            return CHEAP_TREE_PROB_POS[node]
        if features[feature] <= CHEAP_TREE_THRESHOLD[node]:
            node = CHEAP_TREE_LEFT[node]
        else:
            node = CHEAP_TREE_RIGHT[node]


def expand_tile_mask(tile_mask: np.ndarray, height: int, width: int) -> np.ndarray:
    return np.repeat(np.repeat(tile_mask, 8, axis=0), 8, axis=1)[:height, :width]


def pipeline_masks(gray: np.ndarray, raw_mask: np.ndarray):
    height, width = gray.shape
    rows = height // 8
    cols = width // 8
    gray_tiles = gray.reshape(rows, 8, cols, 8)
    mask_tiles = raw_mask.reshape(rows, 8, cols, 8)
    counts = mask_tiles.sum(axis=(1, 3)).astype(np.float32)
    means = gray_tiles.mean(axis=(1, 3)).astype(np.float32)
    ranges = (gray_tiles.max(axis=(1, 3)) - gray_tiles.min(axis=(1, 3))).astype(np.float32)
    active_base = (counts >= 22).astype(np.float32)
    n3 = ndimage.convolve(active_base, np.ones((3, 3), dtype=np.float32), mode="constant")
    n5 = ndimage.convolve(active_base, np.ones((5, 5), dtype=np.float32), mode="constant")

    seed = np.zeros((rows, cols), dtype=bool)
    for ty in range(rows):
        for tx in range(cols):
            features = [counts[ty, tx], ranges[ty, tx], means[ty, tx], n3[ty, tx], n5[ty, tx]]
            seed[ty, tx] = eval_tree(features) >= 0.4

    active = ndimage.binary_dilation(seed, structure=np.ones((3, 3), dtype=bool), iterations=1)
    boxes = []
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
            boxes.append((start * 8, ty * 8, tx * 8, (ty + 1) * 8))
    return seed, active, boxes


def parse_boxes(path: Path, width: int, height: int):
    with path.open(newline="") as f:
        rows = list(csv.DictReader(f))
    boxes = []
    if rows:
        for quad in rq.parse_corners(rows[0].get("corners", "")):
            min_x = max(0, min(x for x, _ in quad))
            max_x = min(width - 1, max(x for x, _ in quad))
            min_y = max(0, min(y for _, y in quad))
            max_y = min(height - 1, max(y for _, y in quad))
            boxes.append((min_x, min_y, max_x + 1, max_y + 1))
    return boxes


def score_mask(candidate, oracle, labels, tag_pixels):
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
        "tags_covered90": int((covers[nonzero] >= 900).sum()) if tags_total else 0,
        "tags_covered99": int((covers[nonzero] >= 990).sum()) if tags_total else 0,
        "tags_total": tags_total,
        "min_tag_cover": float(covers[nonzero].min() / 1000.0) if tags_total else 0.0,
    }


def mask_image(mask: np.ndarray) -> Image.Image:
    return Image.fromarray(np.where(mask, 255, 0).astype(np.uint8), mode="L").convert("RGB")


def draw_boxes(image: Image.Image, label: str, golden, roi, title: str) -> Image.Image:
    out = image.convert("RGB")
    draw = ImageDraw.Draw(out)
    draw.rectangle((0, 0, min(500, out.width), 24), fill=(0, 0, 0))
    draw.text((5, 5), f"{label} {title}", fill=(255, 255, 255))
    for x0, y0, x1, y1 in golden:
        draw.rectangle((x0, y0, x1 - 1, y1 - 1), outline=(255, 0, 0), width=3)
    for x0, y0, x1, y1 in roi:
        draw.rectangle((x0, y0, x1 - 1, y1 - 1), outline=(0, 255, 255), width=1)
    return out


def contact_sheet(images, columns: int, thumb_width: int, path: Path):
    thumbs = []
    for image in images:
        scale = thumb_width / image.width
        thumbs.append(image.resize((thumb_width, round(image.height * scale)), Image.Resampling.NEAREST))
    row_heights = [
        max(img.height for img in thumbs[index : index + columns])
        for index in range(0, len(thumbs), columns)
    ]
    sheet = Image.new("RGB", (columns * thumb_width, sum(row_heights)), (255, 255, 255))
    y = 0
    for row_index, row_height in enumerate(row_heights):
        row = thumbs[row_index * columns : (row_index + 1) * columns]
        for column, image in enumerate(row):
            sheet.paste(image, (column * thumb_width, y))
        y += row_height
    path.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(path)


def summarize(rows, fields):
    totals = {field: 0 for field in fields}
    for row in rows:
        for field in fields:
            totals[field] += int(row[field])
    tp = totals["true_positive_pixels"]
    pixels = totals["candidate_pixels"]
    oracle_pixels = totals["oracle_pixels"]
    union = oracle_pixels + pixels - tp
    out = {
        "frames": len(rows),
        **totals,
        "precision": tp / pixels if pixels else 0.0,
        "recall": tp / oracle_pixels if oracle_pixels else 0.0,
        "iou": tp / union if union else 0.0,
        "f1": (2 * tp) / (oracle_pixels + pixels) if oracle_pixels + pixels else 0.0,
        "tag_misses90": totals["tags_total"] - totals["tags_covered90"],
    }
    return out


def main():
    FRAME_DIR.mkdir(parents=True, exist_ok=True)
    frames = rq.load_frame_summary(ROOT / "frame_summary.csv")
    labels = list(frames.keys())
    stage_rows = {name: [] for name in ["raw_tilemean", "tree_seed", "active_roi_input"]}
    roi_rows = []
    sheet_original = []
    sheet_pipeline = []

    for label in labels:
        info = frames[label]
        gray = np.fromfile(RAW / f"{label}.gray.raw", dtype=np.uint8).reshape((info.height, info.width))
        det_csv = ROOT / "frames" / label / "detections.csv"
        oracle, expected_boxes, oracle_labels, tag_pixels = rq.build_oracle(info.width, info.height, det_csv)
        golden = parse_boxes(det_csv, info.width, info.height)
        raw = rq.tilemean_mask(gray, MASK_VARIANT)
        seed_tiles, active_tiles, boxes = pipeline_masks(gray, raw)
        seed = expand_tile_mask(seed_tiles, info.height, info.width)
        active = expand_tile_mask(active_tiles, info.height, info.width)
        roi_mask = rq.boxes_to_mask(info.width, info.height, boxes)

        for name, candidate in [("raw_tilemean", raw), ("tree_seed", seed), ("active_roi_input", active)]:
            row = {
                "label": label,
                "width": info.width,
                "height": info.height,
                "stage": name,
                **score_mask(candidate, oracle, oracle_labels, tag_pixels),
            }
            stage_rows[name].append(row)
        roi_rows.append(
            {
                "label": label,
                "width": info.width,
                "height": info.height,
                **rq.score_roi(roi_mask, oracle, expected_boxes, oracle_labels, tag_pixels, len(boxes)),
            }
        )

        original = Image.fromarray(gray, mode="L")
        original_roi = draw_boxes(original, label, golden, boxes, "original red=gold cyan=roi")
        raw_img = draw_boxes(mask_image(raw), label, golden, [], "raw_tilemean")
        seed_img = draw_boxes(mask_image(seed), label, golden, [], "tree_seed")
        active_img = draw_boxes(mask_image(active), label, golden, boxes, "active_roi_input red=gold cyan=roi")
        original_roi.save(FRAME_DIR / f"{label}_original_roi_overlay.png")
        raw_img.save(FRAME_DIR / f"{label}_raw_tilemean_mask.png")
        seed_img.save(FRAME_DIR / f"{label}_tree_seed_mask.png")
        active_img.save(FRAME_DIR / f"{label}_active_roi_input_mask.png")

        sheet_original.append(original_roi)
        sheet_pipeline.extend([original_roi, raw_img, seed_img, active_img])

    OUT.mkdir(parents=True, exist_ok=True)
    stage_fields = [
        "oracle_pixels",
        "candidate_pixels",
        "true_positive_pixels",
        "false_positive_pixels",
        "tags_total",
        "tags_covered50",
        "tags_covered90",
        "tags_covered99",
    ]
    summary_rows = []
    for name, rows in stage_rows.items():
        with (OUT / f"{name}_scores_per_frame.csv").open("w", newline="") as f:
            writer = csv.DictWriter(f, fieldnames=list(rows[0].keys()))
            writer.writeheader()
            writer.writerows(rows)
        summary_rows.append({"score_type": name, **summarize(rows, stage_fields)})

    with (OUT / "roi_boxes_scores_per_frame.csv").open("w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(roi_rows[0].keys()))
        writer.writeheader()
        writer.writerows(roi_rows)

    roi_sum_fields = [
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
    ]
    roi_totals = {field: sum(int(row[field]) for row in roi_rows) for field in roi_sum_fields}
    tp = roi_totals["true_positive_pixels"]
    roi_pixels = roi_totals["roi_pixels"]
    oracle_pixels = roi_totals["oracle_pixels"]
    expected_hit = roi_totals["expected_box_hit_pixels"]
    expected_pixels = roi_totals["expected_box_pixels"]
    outside = roi_totals["outside_expected_box_pixels"]
    tag90_rate = roi_totals["tags_covered90"] / max(1, roi_totals["tags_total"])
    expected_precision = expected_hit / max(1, roi_pixels)
    outside_ratio = outside / max(1, expected_pixels)
    summary_rows.append(
        {
            "score_type": "roi_boxes",
            "frames": len(roi_rows),
            **roi_totals,
            "candidate_pixels": roi_pixels,
            "precision": tp / roi_pixels if roi_pixels else 0.0,
            "recall": tp / oracle_pixels if oracle_pixels else 0.0,
            "iou": tp / max(1, oracle_pixels + roi_pixels - tp),
            "f1": (2 * tp) / max(1, oracle_pixels + roi_pixels),
            "expected_box_precision": expected_precision,
            "expected_box_recall": expected_hit / max(1, expected_pixels),
            "outside_expected_box_ratio": outside_ratio,
            "strict_score_suite": (tag90_rate**32) * (expected_precision**2) / (1.0 + outside_ratio),
            "tag_misses90": roi_totals["tags_total"] - roi_totals["tags_covered90"],
            "avg_roi_count": float(np.mean([float(row["roi_count"]) for row in roi_rows])),
            "max_roi_count": int(max(float(row["roi_count"]) for row in roi_rows)),
        }
    )

    all_keys = []
    for row in summary_rows:
        for key in row:
            if key not in all_keys:
                all_keys.append(key)
    with (OUT / "pipeline_summary_scores.csv").open("w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=all_keys)
        writer.writeheader()
        writer.writerows(summary_rows)

    contact_sheet(sheet_original, 4, 420, OUT / "all78_original_roi_overlay_sheet.png")
    contact_sheet(sheet_pipeline, 4, 420, OUT / "all78_pipeline_original_raw_seed_active_sheet.png")
    print(OUT)
    for row in summary_rows:
        print(row)


if __name__ == "__main__":
    main()
