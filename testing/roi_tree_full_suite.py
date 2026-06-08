#!/usr/bin/env python3
import argparse
import csv
import math
import sys
from dataclasses import dataclass
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage
from sklearn.tree import DecisionTreeClassifier

sys.path.insert(0, str(Path(__file__).resolve().parent))
import roi_quality_experiment as rq  # noqa: E402


@dataclass(frozen=True)
class MaskVariant:
    name: str
    tile: int
    radius: int
    threshold: int
    min_range: int


@dataclass(frozen=True)
class TreeConfig:
    name: str
    target: str
    active_min: int
    prob_threshold: float
    dilate: int
    feature_set: str = "base"
    post_filter: str = "none"
    max_depth: int = 5
    min_leaf: int = 60
    pos_weight: int = 5


@dataclass
class FrameData:
    label: str
    width: int
    height: int
    gray: np.ndarray
    oracle: np.ndarray
    expected_boxes: np.ndarray
    oracle_labels: np.ndarray
    tag_pixels: np.ndarray
    golden_boxes: list[tuple[int, int, int, int]]


MASK_VARIANTS = [
    MaskVariant("t32_r1_thr8_rng12", 32, 1, 8, 12),
    MaskVariant("t32_r1_thr8_rng16", 32, 1, 8, 16),
    MaskVariant("t32_r1_thr10_rng12", 32, 1, 10, 12),
    MaskVariant("t32_r1_thr10_rng16", 32, 1, 10, 16),
    MaskVariant("t32_r1_thr10_rng20", 32, 1, 10, 20),
    MaskVariant("t32_r1_thr12_rng12", 32, 1, 12, 12),
    MaskVariant("t32_r1_thr12_rng16", 32, 1, 12, 16),
    MaskVariant("t32_r1_thr12_rng20", 32, 1, 12, 20),
    MaskVariant("t24_r1_thr8_rng12", 24, 1, 8, 12),
    MaskVariant("t24_r1_thr10_rng12", 24, 1, 10, 12),
    MaskVariant("t16_r2_thr8_rng12", 16, 2, 8, 12),
    MaskVariant("t16_r2_thr10_rng12", 16, 2, 10, 12),
]


TREE_CONFIGS = [
    TreeConfig("oracle_a22_p040_d1", "oracle", 22, 0.40, 1),
    TreeConfig("oracle_a22_p050_d1", "oracle", 22, 0.50, 1),
    TreeConfig("oracle_a22_p060_d1", "oracle", 22, 0.60, 1),
    TreeConfig("oracle_a22_p040_d0", "oracle", 22, 0.40, 0),
    TreeConfig("oracle_a32_p040_d1", "oracle", 32, 0.40, 1),
    TreeConfig("oracle_a16_p050_d1", "oracle", 16, 0.50, 1),
    TreeConfig("box_a22_p040_d1", "box", 22, 0.40, 1),
    TreeConfig("box_a22_p050_d1", "box", 22, 0.50, 1),
    TreeConfig("box_a22_p060_d1", "box", 22, 0.60, 1),
    TreeConfig("box_a22_p040_d0", "box", 22, 0.40, 0),
    TreeConfig("box_a32_p040_d1", "box", 32, 0.40, 1),
    TreeConfig("box_a16_p050_d1", "box", 16, 0.50, 1),
    TreeConfig("edge_oracle_a22_p040_d1", "oracle", 22, 0.40, 1, "edge"),
    TreeConfig("edge_oracle_a22_p050_d1", "oracle", 22, 0.50, 1, "edge"),
    TreeConfig("edge_oracle_a22_p040_d0", "oracle", 22, 0.40, 0, "edge"),
    TreeConfig("edge_box_a22_p040_d1", "box", 22, 0.40, 1, "edge"),
    TreeConfig("edge_box_a22_p050_d1", "box", 22, 0.50, 1, "edge"),
    TreeConfig("edge_solid56_oracle_a22_p040_d1", "oracle", 22, 0.40, 1, "edge", "solid56"),
    TreeConfig("edge_solid52_oracle_a22_p040_d1", "oracle", 22, 0.40, 1, "edge", "solid52"),
]


def parse_mask_variant(spec: str) -> MaskVariant:
    parts = spec.split(":")
    if len(parts) != 5:
        raise ValueError("mask variant must be name:tile:radius:threshold:min_range")
    return MaskVariant(parts[0], int(parts[1]), int(parts[2]), int(parts[3]), int(parts[4]))


def parse_tree_config(spec: str) -> TreeConfig:
    parts = spec.split(":")
    if len(parts) not in (5, 6, 7):
        raise ValueError("tree config must be name:target:active_min:prob_threshold:dilate[:feature_set[:post_filter]]")
    feature_set = parts[5] if len(parts) >= 6 else "base"
    post_filter = parts[6] if len(parts) == 7 else "none"
    return TreeConfig(parts[0], parts[1], int(parts[2]), float(parts[3]), int(parts[4]), feature_set, post_filter)


def cap_g5_labels() -> list[str]:
    return [f"cap{i:03}" for i in range(1, 23)] + [f"g5-cap{i:03}" for i in range(1, 10)]


def parse_boxes(detections_csv: Path, width: int, height: int) -> list[tuple[int, int, int, int]]:
    with detections_csv.open(newline="") as f:
        rows = list(csv.DictReader(f))
    if not rows:
        return []
    boxes = []
    for quad in rq.parse_corners(rows[0].get("corners", "")):
        min_x = max(0, min(x for x, _ in quad))
        max_x = min(width - 1, max(x for x, _ in quad))
        min_y = max(0, min(y for _, y in quad))
        max_y = min(height - 1, max(y for _, y in quad))
        if min_x <= max_x and min_y <= max_y:
            boxes.append((min_x, min_y, max_x + 1, max_y + 1))
    return boxes


def build_oracle_fast(
    width: int,
    height: int,
    detections_csv: Path,
) -> tuple[np.ndarray, np.ndarray, np.ndarray, np.ndarray, list[tuple[int, int, int, int]]]:
    with detections_csv.open(newline="") as f:
        rows = list(csv.DictReader(f))
    labels_img = Image.new("I", (width, height), 0)
    labels_draw = ImageDraw.Draw(labels_img)
    expected_boxes = np.zeros((height, width), dtype=bool)
    boxes: list[tuple[int, int, int, int]] = []
    if rows:
        for index, quad in enumerate(rq.parse_corners(rows[0].get("corners", ""))):
            label = min(index + 1, np.iinfo(np.uint16).max)
            min_x = max(0, min(x for x, _ in quad))
            max_x = min(width - 1, max(x for x, _ in quad))
            min_y = max(0, min(y for _, y in quad))
            max_y = min(height - 1, max(y for _, y in quad))
            if min_x > max_x or min_y > max_y:
                continue
            boxes.append((min_x, min_y, max_x + 1, max_y + 1))
            expected_boxes[min_y : max_y + 1, min_x : max_x + 1] = True
            labels_draw.polygon([(int(x), int(y)) for x, y in quad], fill=label)
    labels = np.array(labels_img, dtype=np.uint16)
    oracle = labels > 0
    if boxes:
        counts = np.bincount(labels[oracle].astype(np.int64), minlength=len(boxes) + 1)
        tag_pixels = counts[1 : len(boxes) + 1].astype(np.int64)
    else:
        tag_pixels = np.zeros((0,), dtype=np.int64)
    return oracle, expected_boxes, labels, tag_pixels, boxes


def load_frames(suite: Path, raw_root: Path, labels: list[str], exact_oracle: bool) -> list[FrameData]:
    summaries = rq.load_frame_summary(suite / "frame_summary.csv")
    frames = []
    for label in labels:
        info = summaries[label]
        gray = np.fromfile(raw_root / f"{label}.gray.raw", dtype=np.uint8)
        expected = info.width * info.height
        if gray.size != expected:
            raise ValueError(f"{label} has {gray.size} bytes, expected {expected}")
        gray = gray.reshape((info.height, info.width))
        det_csv = suite / "frames" / label / "detections.csv"
        if exact_oracle:
            oracle, expected_boxes, oracle_labels, tag_pixels = rq.build_oracle(info.width, info.height, det_csv)
            golden_boxes = parse_boxes(det_csv, info.width, info.height)
        else:
            oracle, expected_boxes, oracle_labels, tag_pixels, golden_boxes = build_oracle_fast(
                info.width,
                info.height,
                det_csv,
            )
        frames.append(
            FrameData(
                label=label,
                width=info.width,
                height=info.height,
                gray=gray,
                oracle=oracle,
                expected_boxes=expected_boxes,
                oracle_labels=oracle_labels,
                tag_pixels=tag_pixels,
                golden_boxes=golden_boxes,
            )
        )
    return frames


def tilemean_mask(gray: np.ndarray, variant: MaskVariant) -> np.ndarray:
    return rq.tilemean_mask(
        gray,
        rq.MaskVariant(
            variant.name,
            variant.tile,
            variant.radius,
            variant.threshold,
            variant.min_range,
        ),
    )


def tile_view(frame: np.ndarray, tile: int = 8) -> np.ndarray:
    h, w = frame.shape
    if h % tile or w % tile:
        raise ValueError(f"{w}x{h} is not divisible by {tile}")
    return frame.reshape(h // tile, tile, w // tile, tile)


def tree_features(gray: np.ndarray, mask: np.ndarray, active_min: int, feature_set: str) -> np.ndarray:
    gray_tiles = tile_view(gray, 8)
    mask_tiles = tile_view(mask, 8)
    counts = mask_tiles.sum(axis=(1, 3)).astype(np.float32)
    means = gray_tiles.mean(axis=(1, 3)).astype(np.float32)
    ranges = (gray_tiles.max(axis=(1, 3)) - gray_tiles.min(axis=(1, 3))).astype(np.float32)
    active = counts >= active_min
    n3 = ndimage.convolve(active.astype(np.float32), np.ones((3, 3), dtype=np.float32), mode="constant")
    n5 = ndimage.convolve(active.astype(np.float32), np.ones((5, 5), dtype=np.float32), mode="constant")
    features = [counts, ranges, means, n3, n5]
    if feature_set == "edge":
        mask_transitions = (
            np.logical_xor(mask_tiles[:, :, :, 1:], mask_tiles[:, :, :, :-1]).sum(axis=(1, 3))
            + np.logical_xor(mask_tiles[:, 1:, :, :], mask_tiles[:, :-1, :, :]).sum(axis=(1, 3))
        ).astype(np.float32)
        gray_h = np.abs(gray_tiles[:, :, :, 1:].astype(np.int16) - gray_tiles[:, :, :, :-1].astype(np.int16))
        gray_v = np.abs(gray_tiles[:, 1:, :, :].astype(np.int16) - gray_tiles[:, :-1, :, :].astype(np.int16))
        gray_edges = ((gray_h >= 12).sum(axis=(1, 3)) + (gray_v >= 12).sum(axis=(1, 3))).astype(np.float32)
        gray_edge_sum = (gray_h.sum(axis=(1, 3)) + gray_v.sum(axis=(1, 3))).astype(np.float32)
        features.extend([mask_transitions, gray_edges, gray_edge_sum])
    elif feature_set != "base":
        raise ValueError(f"unknown feature set {feature_set}")
    return np.stack(features, axis=-1).reshape((-1, len(features)))


def tile_targets(frame: FrameData, target: str) -> np.ndarray:
    source = frame.oracle if target == "oracle" else frame.expected_boxes
    return (tile_view(source, 8).sum(axis=(1, 3)) > 0).reshape(-1).astype(np.uint8)


def active_grid_from_classifier(
    classifier: DecisionTreeClassifier,
    features: np.ndarray,
    rows: int,
    cols: int,
    config: TreeConfig,
) -> np.ndarray:
    if hasattr(classifier, "classes_") and 1 in classifier.classes_:
        class_index = int(np.flatnonzero(classifier.classes_ == 1)[0])
        prob = classifier.predict_proba(features)[:, class_index]
    else:
        prob = np.zeros(features.shape[0], dtype=np.float32)
    active = (prob.reshape(rows, cols) >= config.prob_threshold)
    solid = None
    if config.post_filter != "none":
        if config.feature_set != "edge":
            raise ValueError("post_filter needs edge feature columns")
        counts = features[:, 0].reshape(rows, cols)
        mask_transitions = features[:, 5].reshape(rows, cols)
        gray_edges = features[:, 6].reshape(rows, cols)
        if config.post_filter == "solid56":
            solid = (counts >= 56) & (mask_transitions <= 6) & (gray_edges <= 10)
        elif config.post_filter == "solid52":
            solid = (counts >= 52) & (mask_transitions <= 8) & (gray_edges <= 14)
        elif config.post_filter == "solid48":
            solid = (counts >= 48) & (mask_transitions <= 10) & (gray_edges <= 18)
        elif config.post_filter == "solidfar56":
            edgey = (mask_transitions >= 8) | (gray_edges >= 18)
            support = ndimage.convolve(edgey.astype(np.uint8), np.ones((3, 3), dtype=np.uint8), mode="constant") > 0
            solid = (counts >= 56) & (mask_transitions <= 6) & (gray_edges <= 10) & ~support
        elif config.post_filter == "solidfar52":
            edgey = (mask_transitions >= 8) | (gray_edges >= 18)
            support = ndimage.convolve(edgey.astype(np.uint8), np.ones((3, 3), dtype=np.uint8), mode="constant") > 0
            solid = (counts >= 52) & (mask_transitions <= 8) & (gray_edges <= 14) & ~support
        else:
            raise ValueError(f"unknown post filter {config.post_filter}")
        active &= ~solid
    if config.dilate:
        active = ndimage.binary_dilation(active, structure=np.ones((3, 3), dtype=bool), iterations=config.dilate)
        if solid is not None:
            active &= ~solid
    return active


def row_run_boxes_from_active(active: np.ndarray, width: int, height: int) -> list[tuple[int, int, int, int]]:
    rows, cols = active.shape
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
            boxes.append((start * 8, ty * 8, min(tx * 8, width), min((ty + 1) * 8, height)))
    return boxes


def boxes_to_mask(width: int, height: int, boxes: list[tuple[int, int, int, int]]) -> np.ndarray:
    return rq.boxes_to_mask(width, height, boxes)


def aggregate_scores(rows: list[dict[str, float]]) -> dict[str, float]:
    totals: dict[str, float] = {}
    sum_keys = [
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
    list_keys = [
        "area_ratio",
        "expected_box_precision",
        "expected_box_recall",
        "outside_expected_box_ratio",
        "min_tag_cover",
        "roi_count",
        "strict_score",
        "mask_pixels",
        "active_tiles",
    ]
    for key in sum_keys:
        totals[key] = sum(float(row[key]) for row in rows)
    for key in list_keys:
        values = [float(row[key]) for row in rows]
        totals[f"avg_{key}"] = float(np.mean(values)) if values else 0.0
        totals[f"max_{key}"] = float(np.max(values)) if values else 0.0
        totals[f"min_{key}"] = float(np.min(values)) if values else 0.0
    tp = totals["true_positive_pixels"]
    roi_pixels = totals["roi_pixels"]
    oracle_pixels = totals["oracle_pixels"]
    expected_box_pixels = totals["expected_box_pixels"]
    expected_hit = totals["expected_box_hit_pixels"]
    outside = totals["outside_expected_box_pixels"]
    union = oracle_pixels + roi_pixels - tp
    tags_total = max(1.0, totals["tags_total"])
    tag90_rate = totals["tags_covered90"] / tags_total
    expected_precision = expected_hit / roi_pixels if roi_pixels else 0.0
    outside_ratio = outside / expected_box_pixels if expected_box_pixels else 0.0
    totals.update(
        {
            "frames": len(rows),
            "tag_misses90": totals["tags_total"] - totals["tags_covered90"],
            "precision": tp / roi_pixels if roi_pixels else 0.0,
            "recall": tp / oracle_pixels if oracle_pixels else 0.0,
            "iou": tp / union if union else 0.0,
            "f1": (2.0 * tp) / (oracle_pixels + roi_pixels) if oracle_pixels + roi_pixels else 0.0,
            "expected_box_precision": expected_precision,
            "expected_box_recall": expected_hit / expected_box_pixels if expected_box_pixels else 0.0,
            "outside_expected_box_ratio": outside_ratio,
            "strict_score_suite": (tag90_rate**32) * (expected_precision**2) / (1.0 + outside_ratio),
        }
    )
    return totals


def draw_overlay(
    base: Image.Image,
    roi_boxes: list[tuple[int, int, int, int]],
    golden_boxes: list[tuple[int, int, int, int]],
    label: str,
) -> Image.Image:
    image = base.convert("RGB")
    draw = ImageDraw.Draw(image)
    for x0, y0, x1, y1 in golden_boxes:
        draw.rectangle((x0, y0, x1 - 1, y1 - 1), outline=(255, 0, 0), width=3)
    for x0, y0, x1, y1 in roi_boxes:
        draw.rectangle((x0, y0, x1 - 1, y1 - 1), outline=(0, 255, 255), width=1)
    draw.rectangle((0, 0, min(image.width, 360), 22), fill=(0, 0, 0))
    draw.text((5, 4), f"{label} red=gold cyan=roi", fill=(255, 255, 255))
    return image


def bw_image(mask: np.ndarray) -> Image.Image:
    return Image.fromarray(np.where(mask, 255, 0).astype(np.uint8), mode="L")


def contact_sheet(images: list[Image.Image], columns: int, thumb_width: int, path: Path) -> None:
    if not images:
        return
    thumbs = []
    for image in images:
        scale = thumb_width / image.width
        thumbs.append(image.resize((thumb_width, max(1, round(image.height * scale))), Image.Resampling.NEAREST))
    thumb_h = max(img.height for img in thumbs)
    rows = math.ceil(len(thumbs) / columns)
    sheet = Image.new("RGB", (thumb_width * columns, thumb_h * rows), (255, 255, 255))
    for index, image in enumerate(thumbs):
        sheet.paste(image, ((index % columns) * thumb_width, (index // columns) * thumb_h))
    path.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(path)


def run_visuals(
    frames: list[FrameData],
    out_dir: Path,
    variant_name: str,
    cached: dict[str, tuple[np.ndarray, np.ndarray, list[tuple[int, int, int, int]]]],
    columns: int,
    thumb_width: int,
) -> None:
    original_images = []
    raw_mask_images = []
    active_mask_images = []
    frame_dir = out_dir / "visuals" / variant_name / "frames"
    frame_dir.mkdir(parents=True, exist_ok=True)
    for frame in frames:
        raw_mask, active, boxes = cached[frame.label]
        active_pixels = np.repeat(np.repeat(active, 8, axis=0), 8, axis=1)[: frame.height, : frame.width]
        original = draw_overlay(Image.fromarray(frame.gray, mode="L"), boxes, frame.golden_boxes, frame.label)
        raw_overlay = draw_overlay(bw_image(raw_mask), boxes, frame.golden_boxes, frame.label)
        active_overlay = draw_overlay(bw_image(active_pixels), boxes, frame.golden_boxes, frame.label)
        original.save(frame_dir / f"{frame.label}_original_roi_overlay.png")
        raw_overlay.save(frame_dir / f"{frame.label}_raw_mask_roi_overlay.png")
        active_overlay.save(frame_dir / f"{frame.label}_active_tile_roi_overlay.png")
        original_images.append(original)
        raw_mask_images.append(raw_overlay)
        active_mask_images.append(active_overlay)
    contact_sheet(original_images, columns, thumb_width, out_dir / "visuals" / variant_name / "original_roi_overlay_sheet.png")
    contact_sheet(raw_mask_images, columns, thumb_width, out_dir / "visuals" / variant_name / "raw_mask_roi_overlay_sheet.png")
    contact_sheet(active_mask_images, columns, thumb_width, out_dir / "visuals" / variant_name / "active_tile_roi_overlay_sheet.png")


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--suite", type=Path, default=Path("testing/detector_registry/mask_oracle_suite_20260605"))
    parser.add_argument("--raw-root", type=Path, default=Path("testing/aruco16h5_webcam_cases"))
    parser.add_argument("--out", type=Path, default=Path("testing/detector_registry/mask_oracle_suite_20260605/roi_tree_full_suite_20260606"))
    parser.add_argument("--group", choices=["all", "cap-g5"], default="all")
    parser.add_argument("--train-group", choices=["cap-g5", "all"], default="cap-g5")
    parser.add_argument("--mask", action="append", default=[])
    parser.add_argument("--tree", action="append", default=[])
    parser.add_argument("--visual-variant", action="append", default=[])
    parser.add_argument("--columns", type=int, default=3)
    parser.add_argument("--thumb-width", type=int, default=420)
    parser.add_argument("--exact-oracle", action="store_true")
    args = parser.parse_args()

    summaries = rq.load_frame_summary(args.suite / "frame_summary.csv")
    labels = list(summaries.keys()) if args.group == "all" else cap_g5_labels()
    train_labels = labels if args.train_group == "all" else cap_g5_labels()
    frames = load_frames(args.suite, args.raw_root, labels, args.exact_oracle)
    train_set = set(train_labels)
    train_frames = [frame for frame in frames if frame.label in train_set]
    if len(train_frames) != len(train_labels):
        raise ValueError("training labels are not all present in evaluation frame set")

    mask_variants = [parse_mask_variant(item) for item in args.mask] if args.mask else MASK_VARIANTS
    tree_configs = [parse_tree_config(item) for item in args.tree] if args.tree else TREE_CONFIGS
    args.out.mkdir(parents=True, exist_ok=True)
    per_frame_rows = []
    summary_rows = []
    visual_cache: dict[str, dict[str, tuple[np.ndarray, np.ndarray, list[tuple[int, int, int, int]]]]] = {}

    for mask_variant in mask_variants:
        raw_masks = {frame.label: tilemean_mask(frame.gray, mask_variant) for frame in frames}
        for config in tree_configs:
            x_train = []
            y_train = []
            for frame in train_frames:
                features = tree_features(frame.gray, raw_masks[frame.label], config.active_min, config.feature_set)
                x_train.append(features)
                y_train.append(tile_targets(frame, config.target))
            x_train_arr = np.vstack(x_train)
            y_train_arr = np.concatenate(y_train)
            classifier = DecisionTreeClassifier(
                max_depth=config.max_depth,
                min_samples_leaf=config.min_leaf,
                class_weight={0: 1, 1: config.pos_weight},
                random_state=3,
            )
            classifier.fit(x_train_arr, y_train_arr)

            variant_name = f"{mask_variant.name}_{config.name}"
            variant_rows = []
            candidate_visual_cache = {}
            for frame in frames:
                mask = raw_masks[frame.label]
                features = tree_features(frame.gray, mask, config.active_min, config.feature_set)
                active = active_grid_from_classifier(
                    classifier,
                    features,
                    frame.height // 8,
                    frame.width // 8,
                    config,
                )
                boxes = row_run_boxes_from_active(active, frame.width, frame.height)
                roi_mask = boxes_to_mask(frame.width, frame.height, boxes)
                score = rq.score_roi(
                    roi_mask,
                    frame.oracle,
                    frame.expected_boxes,
                    frame.oracle_labels,
                    frame.tag_pixels,
                    len(boxes),
                )
                row = {
                    "label": frame.label,
                    "variant": variant_name,
                    "mask_variant": mask_variant.name,
                    "tree_config": config.name,
                    "target": config.target,
                    "feature_set": config.feature_set,
                    "post_filter": config.post_filter,
                    "active_min": config.active_min,
                    "prob_threshold": config.prob_threshold,
                    "dilate": config.dilate,
                    "mask_pixels": int(mask.sum()),
                    "active_tiles": int(active.sum()),
                    **score,
                }
                per_frame_rows.append(row)
                variant_rows.append(row)
                candidate_visual_cache[frame.label] = (mask, active, boxes)
            summary = aggregate_scores(variant_rows)
            summary_rows.append(
                {
                    "variant": variant_name,
                    "mask_variant": mask_variant.name,
                    "tree_config": config.name,
                    "target": config.target,
                    "feature_set": config.feature_set,
                    "post_filter": config.post_filter,
                    "active_min": config.active_min,
                    "prob_threshold": config.prob_threshold,
                    "dilate": config.dilate,
                    **summary,
                }
            )
            if variant_name in args.visual_variant:
                visual_cache[variant_name] = candidate_visual_cache

    summary_rows.sort(
        key=lambda row: (
            float(row["strict_score_suite"]),
            float(row["tags_covered90"]) / max(1.0, float(row["tags_total"])),
            -float(row["outside_expected_box_pixels"]),
            -float(row["roi_pixels"]),
        ),
        reverse=True,
    )

    per_frame_path = args.out / "roi_tree_scores_per_frame.csv"
    summary_path = args.out / "roi_tree_scores_summary.csv"
    with per_frame_path.open("w", newline="") as f:
        fieldnames = list(per_frame_rows[0].keys()) if per_frame_rows else []
        writer = csv.DictWriter(f, fieldnames=fieldnames)
        writer.writeheader()
        writer.writerows(per_frame_rows)
    with summary_path.open("w", newline="") as f:
        fieldnames = list(summary_rows[0].keys()) if summary_rows else []
        writer = csv.DictWriter(f, fieldnames=fieldnames)
        writer.writeheader()
        writer.writerows(summary_rows)

    for variant_name, cache in visual_cache.items():
        run_visuals(frames, args.out, variant_name, cache, args.columns, args.thumb_width)

    print(summary_path)
    print(per_frame_path)
    for variant_name in visual_cache:
        print(args.out / "visuals" / variant_name)


if __name__ == "__main__":
    main()
