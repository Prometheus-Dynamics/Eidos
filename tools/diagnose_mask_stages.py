#!/usr/bin/env python3
import argparse
import csv
import importlib.util
from pathlib import Path

import cv2
import numpy as np


ROOT = Path(__file__).resolve().parents[1]
SMC_PATH = ROOT / "tools" / "score_mask_candidates.py"
PROBE_PATH = ROOT / "tools" / "probe_current_best_mask.py"


def load_module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


smc = load_module("score_mask_candidates", SMC_PATH)
probe = load_module("probe_current_best_mask", PROBE_PATH)


DEFAULT_STAGES = [
    "strip_edge",
    "large_split",
    "small_nonedge",
    "m8_clean",
    "anchored",
    "touch_split_b10",
    "two_stage_border_split",
    "support_touch_split",
    "delta_hybrid_elongated",
    "edge_repaired",
    "dark_grad_refined",
    "dark_grad_mild",
    "final_touch_split",
    "low_dark_grad_fill",
    "edge_fill",
    "final",
]


def label_strip(text, width, height=26):
    out = np.full((height, width, 3), 255, np.uint8)
    cv2.putText(
        out,
        text[: max(1, width // 7)],
        (6, height - 8),
        cv2.FONT_HERSHEY_SIMPLEX,
        0.45,
        (0, 0, 0),
        1,
        cv2.LINE_AA,
    )
    return out


def mask_bgr(mask):
    return np.dstack([mask.astype(np.uint8) * 255] * 3)


def overlay_errors(gray, solid, candidate):
    base = cv2.cvtColor(gray, cv2.COLOR_GRAY2BGR)
    fp = candidate & ~solid
    fn = solid & ~candidate
    hit = candidate & solid
    base[hit] = (70, 180, 70)
    base[fp] = (255, 80, 40)
    base[fn] = (30, 30, 255)
    return cv2.addWeighted(cv2.cvtColor(gray, cv2.COLOR_GRAY2BGR), 0.45, base, 0.55, 0)


def weak_component_rows(label, stage, candidate, solid_labels, solid_stats, solid_count):
    rows = []
    for comp_id in range(1, solid_count):
        x = int(solid_stats[comp_id, cv2.CC_STAT_LEFT])
        y = int(solid_stats[comp_id, cv2.CC_STAT_TOP])
        w = int(solid_stats[comp_id, cv2.CC_STAT_WIDTH])
        h = int(solid_stats[comp_id, cv2.CC_STAT_HEIGHT])
        area = int(solid_stats[comp_id, cv2.CC_STAT_AREA])
        comp = solid_labels[y : y + h, x : x + w] == comp_id
        overlap = int((candidate[y : y + h, x : x + w] & comp).sum())
        recall = overlap / max(1, area)
        if recall < 0.85:
            rows.append(
                {
                    "label": label,
                    "stage": stage,
                    "solid_component": comp_id,
                    "x": x,
                    "y": y,
                    "w": w,
                    "h": h,
                    "area": area,
                    "overlap": overlap,
                    "component_recall": f"{recall:.6f}",
                }
            )
    return rows


def component_bboxes(mask):
    count, labels, stats = smc.cc(mask)
    boxes = []
    for comp_id in range(1, count):
        x = int(stats[comp_id, cv2.CC_STAT_LEFT])
        y = int(stats[comp_id, cv2.CC_STAT_TOP])
        w = int(stats[comp_id, cv2.CC_STAT_WIDTH])
        h = int(stats[comp_id, cv2.CC_STAT_HEIGHT])
        area = int(stats[comp_id, cv2.CC_STAT_AREA])
        boxes.append((x, y, w, h, area))
    return boxes


def draw_component_boxes(gray, candidate):
    out = cv2.cvtColor(gray, cv2.COLOR_GRAY2BGR)
    for x, y, w, h, area in component_bboxes(candidate):
        color = (0, 255, 255) if area >= 256 else (128, 128, 128)
        cv2.rectangle(out, (x, y), (x + w - 1, y + h - 1), color, 1, cv2.LINE_AA)
    return out


def resize_panel(name, image, width):
    h, w = image.shape[:2]
    height = max(1, int(round(h * width / w)))
    resized = cv2.resize(image, (width, height), interpolation=cv2.INTER_AREA)
    return np.vstack([label_strip(name, width), resized])


def write_sheet(items, path, cols, thumb_w):
    if not items:
        return
    panels = []
    for label, stage, image in items:
        panels.append(resize_panel(f"{label} {stage}", image, thumb_w))
    cell_w = max(panel.shape[1] for panel in panels)
    cell_h = max(panel.shape[0] for panel in panels)
    padded = []
    for panel in panels:
        canvas = np.full((cell_h, cell_w, 3), 255, np.uint8)
        canvas[: panel.shape[0], : panel.shape[1]] = panel
        padded.append(canvas)
    rows = []
    for i in range(0, len(padded), cols):
        row = padded[i : i + cols]
        while len(row) < cols:
            row.append(np.full((cell_h, cell_w, 3), 255, np.uint8))
        rows.append(np.hstack(row))
    path.parent.mkdir(parents=True, exist_ok=True)
    cv2.imwrite(str(path), np.vstack(rows))


def build_stage(gray, transform, options, stage):
    stage_options = dict(options)
    if stage != "final":
        stage_options["return_stage"] = stage
    return probe.build_current_best(gray, transform, stage_options)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--images", default="testing/aruco16h5_webcam_cases")
    parser.add_argument("--golden-root", default="target/golden_masks_geometry_darkmodules_20260625_234545")
    parser.add_argument("--out-dir", required=True)
    parser.add_argument("--labels", nargs="+", default=["j1", "c3", "c6", "m1", "cap001", "cap010"])
    parser.add_argument("--stages", nargs="+", default=DEFAULT_STAGES)
    parser.add_argument("--thumb-w", type=int, default=300)
    args = parser.parse_args()

    image_root = Path(args.images)
    golden_root = Path(args.golden_root)
    out_dir = Path(args.out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)

    mode = "shadowclip_m08_tb20_hicellguard_r12+guard32b3+m8open5+finalopen3"
    base_mode, options = probe.parse_mode(mode)
    transform = probe.support_clip_wolf_box(base_mode)

    rows_by_id = {row["id"]: row for row in smc.read_manifest(image_root)}
    detail_rows = []
    weak_rows = []
    stage_sheet_items = []
    error_sheet_items = []
    box_sheet_items = []

    for label in args.labels:
        if label not in rows_by_id:
            continue
        row = rows_by_id[label]
        gray = smc.load_gray(image_root, row)
        solid = smc.load_mask(golden_root / "solid_masks" / f"{label}_solid.png")
        marker = smc.load_mask(golden_root / "expected_marker_masks" / f"{label}_expected_marker.png")
        solid_count, solid_labels, solid_stats = smc.cc(solid)

        stage_sheet_items.append((label, "input", cv2.cvtColor(gray, cv2.COLOR_GRAY2BGR)))
        stage_sheet_items.append((label, "solid", mask_bgr(solid)))
        stage_sheet_items.append((label, "marker", mask_bgr(marker)))

        for stage in args.stages:
            candidate = build_stage(gray, transform, options, stage)
            metrics = smc.score_candidate(candidate, solid, marker, solid_labels, solid_stats, solid_count)
            detail_rows.append(
                {
                    "label": label,
                    "stage": stage,
                    **{
                        key: f"{value:.6f}" if isinstance(value, float) else value
                        for key, value in metrics.items()
                    },
                }
            )
            weak_rows.extend(weak_component_rows(label, stage, candidate, solid_labels, solid_stats, solid_count))
            stage_sheet_items.append((label, stage, mask_bgr(candidate)))
            error_sheet_items.append((label, stage, overlay_errors(gray, solid, candidate)))
            box_sheet_items.append((label, stage, draw_component_boxes(gray, candidate)))

    if detail_rows:
        with open(out_dir / "stage_metrics.csv", "w", newline="") as f:
            writer = csv.DictWriter(f, fieldnames=list(detail_rows[0].keys()))
            writer.writeheader()
            writer.writerows(detail_rows)
    if weak_rows:
        with open(out_dir / "weak_components.csv", "w", newline="") as f:
            writer = csv.DictWriter(f, fieldnames=list(weak_rows[0].keys()))
            writer.writeheader()
            writer.writerows(weak_rows)

    write_sheet(stage_sheet_items, out_dir / "stage_masks_sheet.png", cols=5, thumb_w=args.thumb_w)
    write_sheet(error_sheet_items, out_dir / "stage_error_overlay_sheet.png", cols=4, thumb_w=args.thumb_w)
    write_sheet(box_sheet_items, out_dir / "stage_component_boxes_sheet.png", cols=4, thumb_w=args.thumb_w)
    print(out_dir)


if __name__ == "__main__":
    main()
