#!/usr/bin/env python3
import csv
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage

sys.path.insert(0, str(Path(__file__).resolve().parent))
import fastedge_roi_overlay_artifacts as fo  # noqa: E402
import roi_quality_experiment as rq  # noqa: E402


ROOT = Path("testing/detector_registry/mask_oracle_suite_20260605")
RAW = Path("testing/aruco16h5_webcam_cases")
OUT = ROOT / "fastedge_hybrid_seedrun_20260607"
FRAME_DIR = OUT / "frames"
FASTEDGE = rq.MaskVariant("fastedge_t32_r1_thr6_rng12", 32, 1, 6, 12)
TILE = 8
VARIANT = "hybrid_seedrun_s160_cap20_h56_g3_p16_w128p112c08"
COLORED_VARIANT = "hybrid_seedrun_s160_split2stripe_cap20_h56_g3_p16_w128p112c08"

PALETTE = [
    (230, 25, 75),
    (60, 180, 75),
    (255, 225, 25),
    (0, 130, 200),
    (245, 130, 48),
    (145, 30, 180),
    (70, 240, 240),
    (240, 50, 230),
    (210, 245, 60),
    (250, 190, 212),
    (0, 128, 128),
    (220, 190, 255),
    (170, 110, 40),
    (255, 250, 200),
    (128, 0, 0),
    (170, 255, 195),
    (128, 128, 0),
    (255, 215, 180),
    (0, 0, 128),
    (128, 128, 128),
]


def color_for(index: int) -> tuple[int, int, int]:
    base = PALETTE[index % len(PALETTE)]
    cycle = index // len(PALETTE)
    if cycle == 0:
        return base
    return tuple(max(0, min(255, channel + ((cycle * 37) % 91) - 45)) for channel in base)


def clamp_box(
    x0: int,
    y0: int,
    x1: int,
    y1: int,
    width: int,
    height: int,
    pad: int,
) -> tuple[int, int, int, int] | None:
    x0 = max(0, x0 * TILE - pad)
    y0 = max(0, y0 * TILE - pad)
    x1 = min(width, x1 * TILE + pad)
    y1 = min(height, y1 * TILE + pad)
    if x0 >= x1 or y0 >= y1:
        return None
    return x0, y0, x1, y1


def box_area(box: tuple[int, int, int, int]) -> int:
    x0, y0, x1, y1 = box
    return max(0, x1 - x0) * max(0, y1 - y0)


def intersection_area(a: tuple[int, int, int, int], b: tuple[int, int, int, int]) -> int:
    return max(0, min(a[2], b[2]) - max(a[0], b[0])) * max(0, min(a[3], b[3]) - max(a[1], b[1]))


def push_dedup(boxes: list[tuple[int, int, int, int]], box: tuple[int, int, int, int]) -> None:
    area = box_area(box)
    if area == 0:
        return
    for existing in boxes:
        min_area = max(1, min(area, box_area(existing)))
        if intersection_area(box, existing) * 100 >= min_area * 88:
            return
    boxes.append(box)


def seedrun_boxes(counts: np.ndarray, width: int, height: int, seed_support_min: int = 160):
    tile_threshold = 24
    support_min = 256
    max_aspect = 4
    base_pad = 8
    seed_threshold = 56
    seed_grow = 3
    seed_pad = 16
    weak_support_min = 128
    weak_pad = 112
    weak_cap_num = 2
    weak_cap_den = 25
    split_cap_num = 1
    split_cap_den = 5
    max_frame_area_num = 2
    max_frame_area_den = 5

    rows, cols = counts.shape
    frame_area = width * height
    active = counts >= tile_threshold
    labels, label_count = ndimage.label(active, structure=np.ones((3, 3), dtype=np.uint8))
    boxes: list[tuple[int, int, int, int]] = []

    for label in range(1, label_count + 1):
        ys, xs = np.nonzero(labels == label)
        if ys.size == 0:
            continue
        min_x = int(xs.min())
        max_x = int(xs.max()) + 1
        min_y = int(ys.min())
        max_y = int(ys.max()) + 1
        tile_w = max_x - min_x
        tile_h = max_y - min_y
        if tile_w > tile_h * max_aspect or tile_h > tile_w * max_aspect:
            continue
        comp_counts = counts[labels == label]
        support = int(comp_counts.sum())
        max_count = int(comp_counts.max(initial=0))

        if support < support_min:
            if support >= weak_support_min and max_count >= seed_threshold:
                box = clamp_box(min_x, min_y, max_x, max_y, width, height, weak_pad)
                if box is not None and box_area(box) * weak_cap_den <= frame_area * weak_cap_num:
                    boxes.append(box)
            continue

        base_box = clamp_box(min_x, min_y, max_x, max_y, width, height, base_pad)
        if base_box is None:
            continue
        base_area = box_area(base_box)
        if base_area * split_cap_den <= frame_area * split_cap_num:
            boxes.append(base_box)
            continue

        seed = (counts >= seed_threshold) & (labels == label)
        seed_labels, seed_label_count = ndimage.label(seed, structure=np.ones((3, 3), dtype=np.uint8))
        seed_boxes: list[tuple[int, int, int, int]] = []
        for seed_label in range(1, seed_label_count + 1):
            sys_, sxs = np.nonzero(seed_labels == seed_label)
            if sys_.size == 0:
                continue
            seed_support = int(counts[seed_labels == seed_label].sum())
            if seed_support < seed_support_min:
                continue
            sx0 = max(min_x, int(sxs.min()) - seed_grow)
            sy0 = max(min_y, int(sys_.min()) - seed_grow)
            sx1 = min(max_x, int(sxs.max()) + 1 + seed_grow)
            sy1 = min(max_y, int(sys_.max()) + 1 + seed_grow)
            box = clamp_box(sx0, sy0, sx1, sy1, width, height, seed_pad)
            if box is not None and box_area(box) * split_cap_den <= frame_area * split_cap_num:
                push_dedup(seed_boxes, box)

        if len(seed_boxes) >= 2:
            boxes.extend(seed_boxes)
        elif base_area * max_frame_area_den <= frame_area * max_frame_area_num:
            boxes.append(base_box)

    return boxes


def draw_overlay(
    image: Image.Image,
    label: str,
    golden: list[tuple[int, int, int, int]],
    boxes: list[tuple[int, int, int, int]],
) -> Image.Image:
    out = image.convert("RGB")
    draw = ImageDraw.Draw(out)
    draw.rectangle((0, 0, min(out.width, 760), 24), fill=(0, 0, 0))
    draw.text((5, 5), f"{label} {VARIANT} red=gold cyan=roi", fill=(255, 255, 255))
    for x0, y0, x1, y1 in golden:
        draw.rectangle((x0, y0, x1 - 1, y1 - 1), outline=(255, 0, 0), width=3)
    for x0, y0, x1, y1 in boxes:
        draw.rectangle((x0, y0, x1 - 1, y1 - 1), outline=(0, 255, 255), width=1)
    return out


def draw_colored_regions(
    gray: np.ndarray,
    label: str,
    golden: list[tuple[int, int, int, int]],
    boxes: list[tuple[int, int, int, int]],
) -> Image.Image:
    base = Image.fromarray(gray, mode="L").convert("RGBA")
    fill_layer = Image.new("RGBA", base.size, (0, 0, 0, 0))
    fill_draw = ImageDraw.Draw(fill_layer)

    for index, (x0, y0, x1, y1) in enumerate(boxes):
        color = color_for(index)
        fill_draw.rectangle((x0, y0, x1 - 1, y1 - 1), fill=(*color, 42))
    base.alpha_composite(fill_layer)

    draw = ImageDraw.Draw(base)
    for index, (x0, y0, x1, y1) in enumerate(boxes):
        color = color_for(index)
        draw.rectangle((x0, y0, x1 - 1, y1 - 1), outline=(*color, 255), width=3)

    for x0, y0, x1, y1 in golden:
        draw.rectangle((x0, y0, x1 - 1, y1 - 1), outline=(255, 255, 255, 255), width=2)
        draw.rectangle((x0 + 2, y0 + 2, x1 - 3, y1 - 3), outline=(0, 0, 0, 230), width=1)

    draw.rectangle((0, 0, min(base.width, 980), 30), fill=(0, 0, 0, 220))
    draw.text(
        (6, 7),
        f"{label} {COLORED_VARIANT} roi={len(boxes)} colored=roi white=gold",
        fill=(255, 255, 255, 255),
    )
    return base.convert("RGB")


def contact_sheet(images: list[Image.Image], columns: int, thumb_width: int, path: Path) -> None:
    thumbs = []
    for image in images:
        scale = thumb_width / image.width
        thumbs.append(image.resize((thumb_width, max(1, round(image.height * scale))), Image.Resampling.NEAREST))
    heights = [max(img.height for img in thumbs[i : i + columns]) for i in range(0, len(thumbs), columns)]
    sheet = Image.new("RGB", (columns * thumb_width, sum(heights)), (255, 255, 255))
    y = 0
    for row_index, row_height in enumerate(heights):
        for column, image in enumerate(thumbs[row_index * columns : (row_index + 1) * columns]):
            sheet.paste(image, (column * thumb_width, y))
        y += row_height
    path.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(path)


def summarize(rows: list[dict[str, float | int | str]]) -> dict[str, float | int | str]:
    int_fields = [
        "oracle_pixels",
        "expected_box_pixels",
        "roi_pixels",
        "true_positive_pixels",
        "false_positive_pixels",
        "expected_box_hit_pixels",
        "outside_expected_box_pixels",
        "tags_covered50",
        "tags_covered90",
        "tags_covered99",
        "tags_total",
        "roi_count",
    ]
    total = {field: int(sum(int(row[field]) for row in rows)) for field in int_fields}
    tp = total["true_positive_pixels"]
    roi_pixels = total["roi_pixels"]
    oracle_pixels = total["oracle_pixels"]
    expected_hit = total["expected_box_hit_pixels"]
    expected_pixels = total["expected_box_pixels"]
    union = oracle_pixels + roi_pixels - tp
    return {
        "variant": VARIANT,
        "frames": len(rows),
        **total,
        "tag_misses90": total["tags_total"] - total["tags_covered90"],
        "oracle_single_roi_misses90": sum(int(row["oracle_single_roi_miss90"]) for row in rows),
        "precision": tp / max(1, roi_pixels),
        "recall": tp / max(1, oracle_pixels),
        "iou": tp / max(1, union),
        "f1": (2 * tp) / max(1, oracle_pixels + roi_pixels),
        "expected_box_precision": expected_hit / max(1, roi_pixels),
        "expected_box_recall": expected_hit / max(1, expected_pixels),
        "outside_expected_box_ratio": total["outside_expected_box_pixels"] / max(1, expected_pixels),
        "avg_roi_count": total["roi_count"] / max(1, len(rows)),
        "max_roi_count": max(int(row["roi_count"]) for row in rows),
        "max_roi_frame_ratio": max(float(row["max_roi_frame_ratio"]) for row in rows),
    }


def main() -> None:
    FRAME_DIR.mkdir(parents=True, exist_ok=True)
    frames = rq.load_frame_summary(ROOT / "frame_summary.csv")
    rows: list[dict[str, float | int | str]] = []
    images: list[Image.Image] = []
    colored_images: list[Image.Image] = []

    for label, info in frames.items():
        gray = np.fromfile(RAW / f"{label}.gray.raw", dtype=np.uint8).reshape(info.height, info.width)
        detections = ROOT / "frames" / label / "detections.csv"
        oracle, expected_boxes, oracle_labels, tag_pixels = rq.build_oracle(
            info.width,
            info.height,
            detections,
        )
        raw_mask = rq.tilemean_mask(gray, FASTEDGE)
        counts = fo.exact_counts_from_mask(raw_mask)
        boxes = seedrun_boxes(counts, info.width, info.height)
        roi_mask = rq.boxes_to_mask(info.width, info.height, boxes)
        score = rq.score_roi(roi_mask, oracle, expected_boxes, oracle_labels, tag_pixels, len(boxes))
        golden = fo.parse_boxes(detections, info.width, info.height)
        oracle_single_miss = 0
        if tag_pixels.size:
            for tag_index in range(1, tag_pixels.size + 1):
                tag = oracle_labels == tag_index
                tag_size = int(tag.sum())
                if tag_size == 0:
                    continue
                covered_by_one = False
                for box in boxes:
                    box_mask = np.zeros_like(tag, dtype=bool)
                    x0, y0, x1, y1 = box
                    box_mask[y0:y1, x0:x1] = True
                    if int(np.logical_and(box_mask, tag).sum()) * 100 >= tag_size * 90:
                        covered_by_one = True
                        break
                if not covered_by_one:
                    oracle_single_miss += 1
        max_roi_area = max((box_area(box) for box in boxes), default=0)
        row = {
            "label": label,
            "variant": VARIANT,
            "mask_evidence": int(counts.sum()),
            **score,
            "oracle_single_roi_miss90": oracle_single_miss,
            "max_roi_frame_ratio": max_roi_area / max(1, info.width * info.height),
        }
        rows.append(row)
        original = Image.fromarray(gray, mode="L")
        overlay = draw_overlay(original, label, golden, boxes)
        overlay.save(FRAME_DIR / f"{label}_{VARIANT}_original_roi_overlay.png")
        images.append(overlay)
        colored = draw_colored_regions(gray, label, golden, boxes)
        colored.save(FRAME_DIR / f"{label}_{COLORED_VARIANT}_colored_roi_regions.png")
        colored_images.append(colored)

    summary = summarize(rows)
    OUT.mkdir(parents=True, exist_ok=True)
    with (OUT / "hybrid_seedrun_scores_per_frame.csv").open("w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(rows[0].keys()))
        writer.writeheader()
        writer.writerows(rows)
    with (OUT / "hybrid_seedrun_scores_summary.csv").open("w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(summary.keys()))
        writer.writeheader()
        writer.writerow(summary)
    contact_sheet(images, 4, 420, OUT / f"{VARIANT}_original_roi_overlay_sheet.png")
    contact_sheet(colored_images, 4, 640, OUT / f"{COLORED_VARIANT}_colored_roi_regions_sheet.png")

    print(OUT)
    print(summary)


if __name__ == "__main__":
    main()
