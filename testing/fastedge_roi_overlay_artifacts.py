#!/usr/bin/env python3
import csv
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage

sys.path.insert(0, str(Path(__file__).resolve().parent))
import current_mask_roi_pipeline_artifacts as cur  # noqa: E402
import roi_quality_experiment as rq  # noqa: E402


ROOT = Path("testing/detector_registry/mask_oracle_suite_20260605")
RAW = Path("testing/aruco16h5_webcam_cases")
OUT = ROOT / "fastedge_roi_overlay_opt7_opt8_20260607"
FRAME_DIR = OUT / "frames"
FASTEDGE = rq.MaskVariant("fastedge_t32_r1_thr6_rng12", 32, 1, 6, 12)


def parse_boxes(path: Path, width: int, height: int) -> list[tuple[int, int, int, int]]:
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


def eval_tree_int(features: tuple[int, int, int, int, int]) -> bool:
    node = 0
    while True:
        feature = cur.CHEAP_TREE_FEATURE[node]
        if feature < 0:
            return cur.CHEAP_TREE_PROB_POS[node] >= 0.4
        threshold = (
            int(cur.CHEAP_TREE_THRESHOLD[node] * 64)
            if feature == 2
            else int(cur.CHEAP_TREE_THRESHOLD[node])
        )
        if features[feature] <= threshold:
            node = cur.CHEAP_TREE_LEFT[node]
        else:
            node = cur.CHEAP_TREE_RIGHT[node]


def fastedge_coarse_counts(gray: np.ndarray) -> np.ndarray:
    height, width = gray.shape
    tile = FASTEDGE.tile
    shift = tile // 2
    tree_counts = np.zeros((height // 8, width // 8), dtype=np.uint16)
    bg_a, range_a, min_a = rq.tile_stats_with_min(gray, tile, FASTEDGE.radius)
    bg_b, range_b, min_b = rq.shifted_fastedge_stats_with_min(
        gray,
        tile,
        FASTEDGE.radius,
        shift,
        shift,
    )
    for y0 in range(0, height, shift):
        y1 = min(y0 + shift, height)
        if y1 - y0 != shift:
            continue
        tya = min(y0 // tile, bg_a.shape[0] - 1)
        tyb = min((y0 + shift) // tile, bg_b.shape[0] - 1)
        for x0 in range(0, width, shift):
            x1 = min(x0 + shift, width)
            if x1 - x0 != shift:
                continue
            txa = min(x0 // tile, bg_a.shape[1] - 1)
            txb = min((x0 + shift) // tile, bg_b.shape[1] - 1)
            a_bg = int(bg_a[tya, txa])
            b_bg = int(bg_b[tyb, txb])
            if (
                int(range_a[tya, txa]) < FASTEDGE.min_range
                or int(range_b[tyb, txb]) < FASTEDGE.min_range
                or a_bg < FASTEDGE.threshold
                or b_bg < FASTEDGE.threshold
            ):
                continue
            cutoff = min(a_bg - FASTEDGE.threshold, b_bg - FASTEDGE.threshold, 255)
            if int(min_a[tya, txa]) > cutoff or int(min_b[tyb, txb]) > cutoff:
                continue
            ty = y0 // 8
            tx = x0 // 8
            tree_counts[ty : ty + 2, tx : tx + 2] = 64
    return tree_counts


def exact_counts_from_mask(mask: np.ndarray) -> np.ndarray:
    height, width = mask.shape
    return mask.reshape(height // 8, 8, width // 8, 8).sum(axis=(1, 3)).astype(np.uint16)


def roi_from_counts(gray: np.ndarray, counts: np.ndarray):
    height, width = gray.shape
    rows, cols = counts.shape
    gray_tiles = gray.reshape(rows, 8, cols, 8)
    sums = gray_tiles.sum(axis=(1, 3)).astype(np.uint16)
    ranges = (gray_tiles.max(axis=(1, 3)) - gray_tiles.min(axis=(1, 3))).astype(np.uint8)
    active_base = counts >= 22
    n3 = ndimage.convolve(active_base.astype(np.uint8), np.ones((3, 3), dtype=np.uint8), mode="constant")
    n5 = ndimage.convolve(active_base.astype(np.uint8), np.ones((5, 5), dtype=np.uint8), mode="constant")

    seed = np.zeros((rows, cols), dtype=bool)
    for ty in range(rows):
        for tx in range(cols):
            seed[ty, tx] = eval_tree_int(
                (
                    int(counts[ty, tx]),
                    int(ranges[ty, tx]),
                    int(sums[ty, tx]),
                    int(n3[ty, tx]),
                    int(n5[ty, tx]),
                )
            )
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


def expand_tile_mask(mask: np.ndarray, height: int, width: int) -> np.ndarray:
    return np.repeat(np.repeat(mask, 8, axis=0), 8, axis=1)[:height, :width]


def bw(mask: np.ndarray) -> Image.Image:
    return Image.fromarray(np.where(mask, 255, 0).astype(np.uint8), mode="L").convert("RGB")


def draw_overlay(
    image: Image.Image,
    label: str,
    title: str,
    golden: list[tuple[int, int, int, int]],
    roi: list[tuple[int, int, int, int]],
) -> Image.Image:
    out = image.convert("RGB")
    draw = ImageDraw.Draw(out)
    draw.rectangle((0, 0, min(out.width, 620), 24), fill=(0, 0, 0))
    draw.text((5, 5), f"{label} {title} red=gold cyan=roi", fill=(255, 255, 255))
    for x0, y0, x1, y1 in golden:
        draw.rectangle((x0, y0, x1 - 1, y1 - 1), outline=(255, 0, 0), width=3)
    for x0, y0, x1, y1 in roi:
        draw.rectangle((x0, y0, x1 - 1, y1 - 1), outline=(0, 255, 255), width=1)
    return out


def contact_sheet(images: list[Image.Image], columns: int, thumb_width: int, path: Path) -> None:
    thumbs = []
    for image in images:
        scale = thumb_width / image.width
        thumbs.append(image.resize((thumb_width, max(1, round(image.height * scale))), Image.Resampling.NEAREST))
    row_heights = [
        max(img.height for img in thumbs[index : index + columns])
        for index in range(0, len(thumbs), columns)
    ]
    sheet = Image.new("RGB", (columns * thumb_width, sum(row_heights)), (255, 255, 255))
    y = 0
    for row_index, row_height in enumerate(row_heights):
        for column, image in enumerate(thumbs[row_index * columns : (row_index + 1) * columns]):
            sheet.paste(image, (column * thumb_width, y))
        y += row_height
    path.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(path)


def variant_row(label, variant, gray, oracle, expected_boxes, labels, tag_pixels, boxes, counts, active):
    roi_mask = rq.boxes_to_mask(gray.shape[1], gray.shape[0], boxes)
    return {
        "label": label,
        "variant": variant,
        "mask_evidence": int(counts.sum()),
        "active_tiles": int(active.sum()),
        **rq.score_roi(roi_mask, oracle, expected_boxes, labels, tag_pixels, len(boxes)),
    }


def summarize(rows):
    sum_keys = [
        "mask_evidence",
        "active_tiles",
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
    total = {key: sum(int(row[key]) for row in rows) for key in sum_keys}
    tp = total["true_positive_pixels"]
    roi_pixels = total["roi_pixels"]
    oracle_pixels = total["oracle_pixels"]
    expected_pixels = total["expected_box_pixels"]
    expected_hit = total["expected_box_hit_pixels"]
    outside = total["outside_expected_box_pixels"]
    tag90_rate = total["tags_covered90"] / max(1, total["tags_total"])
    expected_precision = expected_hit / max(1, roi_pixels)
    outside_ratio = outside / max(1, expected_pixels)
    return {
        "variant": rows[0]["variant"],
        "frames": len(rows),
        **total,
        "tag_misses90": total["tags_total"] - total["tags_covered90"],
        "precision": tp / max(1, roi_pixels),
        "recall": tp / max(1, oracle_pixels),
        "expected_box_precision": expected_precision,
        "expected_box_recall": expected_hit / max(1, expected_pixels),
        "outside_expected_box_ratio": outside_ratio,
        "avg_roi_count": float(np.mean([float(row["roi_count"]) for row in rows])),
        "max_roi_count": int(max(float(row["roi_count"]) for row in rows)),
        "strict_score_suite": (tag90_rate**32) * (expected_precision**2) / (1.0 + outside_ratio),
    }


def main() -> None:
    FRAME_DIR.mkdir(parents=True, exist_ok=True)
    frames = rq.load_frame_summary(ROOT / "frame_summary.csv")
    exact_rows = []
    coarse_rows = []
    exact_images = []
    coarse_images = []
    exact_active_images = []
    coarse_active_images = []
    compare_images = []

    for label, info in frames.items():
        gray = np.fromfile(RAW / f"{label}.gray.raw", dtype=np.uint8).reshape((info.height, info.width))
        detections = ROOT / "frames" / label / "detections.csv"
        oracle, expected_boxes, oracle_labels, tag_pixels = rq.build_oracle(info.width, info.height, detections)
        golden = parse_boxes(detections, info.width, info.height)
        raw = rq.tilemean_mask(gray, FASTEDGE)

        exact_counts = exact_counts_from_mask(raw)
        exact_seed, exact_active, exact_boxes = roi_from_counts(gray, exact_counts)
        coarse_counts = fastedge_coarse_counts(gray)
        coarse_seed, coarse_active, coarse_boxes = roi_from_counts(gray, coarse_counts)

        exact_rows.append(
            variant_row(label, "exact_counts", gray, oracle, expected_boxes, oracle_labels, tag_pixels, exact_boxes, exact_counts, exact_active)
        )
        coarse_rows.append(
            variant_row(label, "coarse_blocks", gray, oracle, expected_boxes, oracle_labels, tag_pixels, coarse_boxes, coarse_counts, coarse_active)
        )

        original = Image.fromarray(gray, mode="L")
        exact_original = draw_overlay(original, label, "exact_counts", golden, exact_boxes)
        coarse_original = draw_overlay(original, label, "coarse_blocks", golden, coarse_boxes)
        exact_active_img = draw_overlay(bw(expand_tile_mask(exact_active, info.height, info.width)), label, "exact_active", golden, exact_boxes)
        coarse_active_img = draw_overlay(bw(expand_tile_mask(coarse_active, info.height, info.width)), label, "coarse_active", golden, coarse_boxes)

        exact_original.save(FRAME_DIR / f"{label}_exact_counts_original_roi_overlay.png")
        coarse_original.save(FRAME_DIR / f"{label}_coarse_blocks_original_roi_overlay.png")
        exact_active_img.save(FRAME_DIR / f"{label}_exact_counts_active_roi_overlay.png")
        coarse_active_img.save(FRAME_DIR / f"{label}_coarse_blocks_active_roi_overlay.png")

        exact_images.append(exact_original)
        coarse_images.append(coarse_original)
        exact_active_images.append(exact_active_img)
        coarse_active_images.append(coarse_active_img)
        compare_images.extend([exact_original, coarse_original])

    summary_rows = [summarize(exact_rows), summarize(coarse_rows)]
    with (OUT / "roi_overlay_scores_per_frame.csv").open("w", newline="") as f:
        fieldnames = list(exact_rows[0].keys())
        writer = csv.DictWriter(f, fieldnames=fieldnames)
        writer.writeheader()
        writer.writerows(exact_rows)
        writer.writerows(coarse_rows)
    with (OUT / "roi_overlay_scores_summary.csv").open("w", newline="") as f:
        fieldnames = list(summary_rows[0].keys())
        writer = csv.DictWriter(f, fieldnames=fieldnames)
        writer.writeheader()
        writer.writerows(summary_rows)

    contact_sheet(exact_images, 4, 420, OUT / "exact_counts_original_roi_overlay_sheet.png")
    contact_sheet(coarse_images, 4, 420, OUT / "coarse_blocks_original_roi_overlay_sheet.png")
    contact_sheet(exact_active_images, 4, 420, OUT / "exact_counts_active_roi_overlay_sheet.png")
    contact_sheet(coarse_active_images, 4, 420, OUT / "coarse_blocks_active_roi_overlay_sheet.png")
    contact_sheet(compare_images, 2, 480, OUT / "exact_vs_coarse_original_roi_overlay_sheet.png")
    print(OUT)
    for row in summary_rows:
        print(row)


if __name__ == "__main__":
    main()
