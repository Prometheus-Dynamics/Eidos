#!/usr/bin/env python3
import csv
from dataclasses import dataclass
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage

import fastedge_roi_countgrid_sweep as cg
import fastedge_roi_overlay_artifacts as fo
import fastedge_roi_region_experiment as exp
import roi_quality_experiment as rq


ROOT = Path("testing/detector_registry/mask_oracle_suite_20260605")
RAW = Path("testing/aruco16h5_webcam_cases")
OUT = ROOT / "fastedge_roi_multiscale_probe_20260607"
FRAME_DIR = OUT / "frames"
TILE = 8


@dataclass(frozen=True)
class Candidate:
    name: str
    density_min: float
    score_power: float
    pad: int
    local_size: int
    nms_iou: float
    nms_contain: float
    max_rois: int
    min_sum: int = 0
    min_active_frac: float = 0.0
    max_frame_ratio: float = 0.12
    max_peaks_per_shape: int = 80


BASE_SIZES = (3, 4, 5, 6, 8, 10, 12, 16, 20, 24, 28, 32, 40)
ASPECTS = ((1, 1), (3, 2), (2, 3), (2, 1), (1, 2))


CANDIDATES = [
    Candidate("ms_d06_a050_p6_l3_nms65", 6.0, 0.50, 6, 3, 0.35, 0.65, 120, min_active_frac=0.10),
    Candidate("ms_d08_a050_p6_l3_nms65", 8.0, 0.50, 6, 3, 0.35, 0.65, 120, min_active_frac=0.12),
    Candidate("ms_d10_a050_p6_l3_nms65", 10.0, 0.50, 6, 3, 0.35, 0.65, 120, min_active_frac=0.14),
    Candidate("ms_d08_a065_p6_l3_nms65", 8.0, 0.65, 6, 3, 0.35, 0.65, 120, min_active_frac=0.12),
    Candidate("ms_d10_a065_p6_l3_nms65", 10.0, 0.65, 6, 3, 0.35, 0.65, 120, min_active_frac=0.14),
    Candidate("ms_d08_a075_p6_l3_nms65", 8.0, 0.75, 6, 3, 0.35, 0.65, 120, min_active_frac=0.12),
    Candidate("ms_d08_a050_p8_l3_nms65", 8.0, 0.50, 8, 3, 0.35, 0.65, 120, min_active_frac=0.12),
    Candidate("ms_d08_a050_p6_l5_nms65", 8.0, 0.50, 6, 5, 0.35, 0.65, 120, min_active_frac=0.12),
    Candidate("ms_d08_a050_p6_l3_nms55", 8.0, 0.50, 6, 3, 0.30, 0.55, 140, min_active_frac=0.12),
]


def rect_sums(grid: np.ndarray, h: int, w: int) -> np.ndarray:
    integ = np.pad(grid.astype(np.uint32), ((1, 0), (1, 0)), mode="constant").cumsum(0).cumsum(1)
    return integ[h:, w:] - integ[:-h, w:] - integ[h:, :-w] + integ[:-h, :-w]


def box_area(box: tuple[int, int, int, int]) -> int:
    return max(0, box[2] - box[0]) * max(0, box[3] - box[1])


def intersection_area(a: tuple[int, int, int, int], b: tuple[int, int, int, int]) -> int:
    x0 = max(a[0], b[0])
    y0 = max(a[1], b[1])
    x1 = min(a[2], b[2])
    y1 = min(a[3], b[3])
    return max(0, x1 - x0) * max(0, y1 - y0)


def clamp_box(
    tx: int,
    ty: int,
    tw: int,
    th: int,
    width: int,
    height: int,
    pad: int,
) -> tuple[int, int, int, int] | None:
    x0 = max(0, tx * TILE - pad)
    y0 = max(0, ty * TILE - pad)
    x1 = min(width, (tx + tw) * TILE + pad)
    y1 = min(height, (ty + th) * TILE + pad)
    if x1 <= x0 or y1 <= y0:
        return None
    return x0, y0, x1, y1


def nms(
    scored: list[tuple[float, tuple[int, int, int, int]]],
    candidate: Candidate,
) -> list[tuple[int, int, int, int]]:
    kept: list[tuple[int, int, int, int]] = []
    for _, box in sorted(scored, key=lambda item: item[0], reverse=True):
        area = box_area(box)
        if area <= 0:
            continue
        suppress = False
        for kept_box in kept:
            inter = intersection_area(box, kept_box)
            if inter == 0:
                continue
            union = area + box_area(kept_box) - inter
            if inter / max(1, union) >= candidate.nms_iou:
                suppress = True
                break
            if inter / max(1, min(area, box_area(kept_box))) >= candidate.nms_contain:
                suppress = True
                break
        if not suppress:
            kept.append(box)
            if len(kept) >= candidate.max_rois:
                break
    return kept


def multiscale_boxes(
    counts: np.ndarray,
    width: int,
    height: int,
    candidate: Candidate,
) -> list[tuple[int, int, int, int]]:
    rows, cols = counts.shape
    active = counts >= 16
    frame_area = width * height
    scored: list[tuple[float, tuple[int, int, int, int]]] = []
    for base in BASE_SIZES:
        for aw, ah in ASPECTS:
            tw = max(2, round(base * aw / max(aw, ah)))
            th = max(2, round(base * ah / max(aw, ah)))
            if tw > cols or th > rows:
                continue
            area_tiles = tw * th
            sums = rect_sums(counts, th, tw)
            active_sums = rect_sums(active.astype(np.uint8), th, tw)
            density = sums.astype(np.float32) / float(area_tiles)
            score = sums.astype(np.float32) / (float(area_tiles) ** candidate.score_power)
            local = ndimage.maximum_filter(score, size=candidate.local_size, mode="constant")
            peaks = (
                (density >= candidate.density_min)
                & (sums >= candidate.min_sum)
                & (active_sums.astype(np.float32) / float(area_tiles) >= candidate.min_active_frac)
                & (score >= local)
            )
            ys, xs = np.nonzero(peaks)
            if ys.size == 0:
                continue
            peak_scores = score[ys, xs]
            order = np.argsort(peak_scores)[::-1][: candidate.max_peaks_per_shape]
            for index in order:
                y = int(ys[index])
                x = int(xs[index])
                box = clamp_box(x, y, tw, th, width, height, candidate.pad)
                if box is None:
                    continue
                if box_area(box) / frame_area > candidate.max_frame_ratio:
                    continue
                scored.append((float(peak_scores[index]), box))
    return nms(scored, candidate)


def draw_colored(
    gray: np.ndarray,
    label: str,
    candidate: str,
    golden: list[tuple[int, int, int, int]],
    boxes: list[tuple[int, int, int, int]],
) -> Image.Image:
    image = Image.fromarray(gray, mode="L").convert("RGB")
    draw = ImageDraw.Draw(image, "RGBA")
    for index, box in enumerate(boxes):
        color = exp.PALETTE[index % len(exp.PALETTE)] if hasattr(exp, "PALETTE") else (0, 255, 255)
        draw.rectangle((box[0], box[1], box[2] - 1, box[3] - 1), fill=(*color, 26), outline=(*color, 255), width=3)
    for box in golden:
        draw.rectangle((box[0], box[1], box[2] - 1, box[3] - 1), outline=(255, 255, 255, 255), width=2)
        draw.rectangle((box[0] + 2, box[1] + 2, box[2] - 3, box[3] - 3), outline=(0, 0, 0, 255), width=1)
    draw.rectangle((0, 0, min(image.width, 980), 30), fill=(0, 0, 0, 220))
    draw.text((6, 7), f"{label} {candidate} roi={len(boxes)} colored=roi white=gold", fill=(255, 255, 255, 255))
    return image


def contact_sheet(images: list[Image.Image], columns: int, thumb_width: int, path: Path) -> None:
    thumbs = []
    for image in images:
        scale = thumb_width / image.width
        thumbs.append(image.resize((thumb_width, max(1, round(image.height * scale))), Image.Resampling.LANCZOS))
    row_heights = [max(img.height for img in thumbs[i : i + columns]) for i in range(0, len(thumbs), columns)]
    sheet = Image.new("RGB", (columns * thumb_width, sum(row_heights)), (20, 20, 20))
    y = 0
    for row_index, row_height in enumerate(row_heights):
        for column, image in enumerate(thumbs[row_index * columns : (row_index + 1) * columns]):
            sheet.paste(image, (column * thumb_width, y))
        y += row_height
    path.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(path)


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    FRAME_DIR.mkdir(parents=True, exist_ok=True)
    frames = rq.load_frame_summary(ROOT / "frame_summary.csv")
    per_frame: list[dict[str, str | int | float]] = []
    boxes_cache: dict[str, dict[str, list[tuple[int, int, int, int]]]] = {candidate.name: {} for candidate in CANDIDATES}

    for label, info in frames.items():
        gray = np.fromfile(RAW / f"{label}.gray.raw", dtype=np.uint8).reshape(info.height, info.width)
        detections = ROOT / "frames" / label / "detections.csv"
        oracle, expected_boxes, oracle_labels, tag_pixels = rq.build_oracle(info.width, info.height, detections)
        raw_mask = rq.tilemean_mask(gray, exp.FASTEDGE)
        counts = fo.exact_counts_from_mask(raw_mask)
        active = counts >= 16
        for candidate in CANDIDATES:
            boxes = multiscale_boxes(counts, info.width, info.height, candidate)
            roi_mask = rq.boxes_to_mask(info.width, info.height, boxes)
            score = rq.score_roi(roi_mask, oracle, expected_boxes, oracle_labels, tag_pixels, len(boxes))
            oracle_tight = cg.score_boxes_against_oracle(boxes, oracle_labels, tag_pixels)
            shape = exp.region_shape_metrics(boxes, fo.parse_boxes(detections, info.width, info.height), info.width, info.height)
            per_frame.append(
                {
                    "label": label,
                    "variant": candidate.name,
                    "mask_evidence": int(counts.sum()),
                    "active_tiles": int(active.sum()),
                    **score,
                    **oracle_tight,
                    **shape,
                }
            )
            boxes_cache[candidate.name][label] = boxes

    summary = [
        cg.summarize_countgrid([row for row in per_frame if row["variant"] == candidate.name])
        for candidate in CANDIDATES
    ]
    summary.sort(
        key=lambda row: (
            int(row["tag_misses90"]),
            int(row["oracle_single_roi_misses90"]),
            -float(row["precision"]),
            -float(row["oracle_avg_tight_score"]),
        )
    )

    with (OUT / "multiscale_roi_scores_per_frame.csv").open("w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(per_frame[0].keys()))
        writer.writeheader()
        writer.writerows(per_frame)
    with (OUT / "multiscale_roi_scores_summary.csv").open("w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(summary[0].keys()))
        writer.writeheader()
        writer.writerows(summary)

    for name in [str(row["variant"]) for row in summary[:4]]:
        images = []
        for label, info in frames.items():
            gray = np.fromfile(RAW / f"{label}.gray.raw", dtype=np.uint8).reshape(info.height, info.width)
            detections = ROOT / "frames" / label / "detections.csv"
            golden = fo.parse_boxes(detections, info.width, info.height)
            image = draw_colored(gray, label, name, golden, boxes_cache[name][label])
            images.append(image)
            image.save(FRAME_DIR / f"{label}_{name}_colored_roi_overlay.png")
        contact_sheet(images, 4, 640, OUT / f"{name}_colored_roi_overlay_sheet.png")

    print(OUT)
    for row in summary:
        print(row)


if __name__ == "__main__":
    main()
