#!/usr/bin/env python3
import argparse
import csv
from pathlib import Path

import cv2
import numpy as np


FOCUS_LABELS = [
    "j3",
    "c4",
    "c5",
    "g5-cap001",
    "cap001",
    "cap002",
    "cap006",
    "cap020",
]


def parse_args():
    parser = argparse.ArgumentParser()
    parser.add_argument("--manifest", required=True, type=Path)
    parser.add_argument("--input-dir", required=True, type=Path)
    parser.add_argument("--mask-dir", required=True, type=Path)
    parser.add_argument("--detections-csv", required=True, type=Path)
    parser.add_argument("--rois-csv", type=Path)
    parser.add_argument("--quads-csv", type=Path)
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--labels", default="")
    parser.add_argument("--max-width", type=int, default=360)
    parser.add_argument("--mask-title", default="mask")
    return parser.parse_args()


def read_manifest(path):
    rows = []
    with path.open(newline="") as handle:
        for row in csv.DictReader(handle):
            width, height = row["resolution"].split("x")
            rows.append(
                {
                    "label": row["id"],
                    "raw": row["raw_gray"],
                    "width": int(width),
                    "height": int(height),
                }
            )
    return rows


def parse_corner_group(value):
    corners = []
    if not value:
        return corners
    for point in value.split("|"):
        if not point:
            continue
        x, y = point.split(":")
        corners.append((int(round(float(x))), int(round(float(y)))))
    return corners if len(corners) == 4 else []


def read_detections(path):
    by_label = {}
    with path.open(newline="") as handle:
        reader = csv.DictReader(handle)
        if reader.fieldnames and "detection_index" in reader.fieldnames:
            for row in reader:
                label = row["label"]
                corners = [
                    (int(row["x0"]), int(row["y0"])),
                    (int(row["x1"]), int(row["y1"])),
                    (int(row["x2"]), int(row["y2"])),
                    (int(row["x3"]), int(row["y3"])),
                ]
                by_label.setdefault(label, []).append((int(row["id"]), corners))
        else:
            for row in reader:
                if row["repeat_index"] != "0":
                    continue
                corners = [
                    parse_corner_group(group)
                    for group in row["corners"].split(";")
                    if group
                ]
                ids = [int(value) for value in row["detected_ids"].split(";") if value]
                by_label[row["label"]] = list(zip(ids, corners))
    return by_label


def read_quads(path):
    by_label = {}
    if path is None:
        return by_label
    with path.open(newline="") as handle:
        for row in csv.DictReader(handle):
            if row["repeat_index"] != "0":
                continue
            by_label.setdefault(row["label"], []).append(parse_corner_group(row["corners"]))
    return by_label


def read_rois(path):
    by_label = {}
    if path is None:
        return by_label
    with path.open(newline="") as handle:
        for row in csv.DictReader(handle):
            if row["repeat_index"] != "0":
                continue
            by_label.setdefault(row["label"], []).append(
                (
                    int(row["x"]),
                    int(row["y"]),
                    int(row["w"]),
                    int(row["h"]),
                )
            )
    return by_label


def load_raw_luma(path, width, height):
    data = np.fromfile(path, dtype=np.uint8)
    if data.size != width * height:
        raise ValueError(f"{path} has {data.size} bytes, expected {width * height}")
    return data.reshape((height, width))


def to_bgr(gray):
    return cv2.cvtColor(gray, cv2.COLOR_GRAY2BGR)


def label_panel(image, text):
    out = image.copy()
    cv2.rectangle(out, (0, 0), (out.shape[1], 24), (24, 24, 24), -1)
    cv2.putText(
        out,
        text,
        (6, 17),
        cv2.FONT_HERSHEY_SIMPLEX,
        0.48,
        (245, 245, 245),
        1,
        cv2.LINE_AA,
    )
    return out


def draw_quad(image, quad, color, thickness=2):
    if len(quad) != 4:
        return
    points = np.array(quad, dtype=np.int32).reshape((-1, 1, 2))
    cv2.polylines(image, [points], True, color, thickness, cv2.LINE_AA)
    for i, (x, y) in enumerate(quad):
        cv2.circle(image, (x, y), max(2, thickness), color, -1, cv2.LINE_AA)
        cv2.putText(
            image,
            str(i),
            (x + 3, y - 3),
            cv2.FONT_HERSHEY_SIMPLEX,
            0.35,
            color,
            1,
            cv2.LINE_AA,
        )


def draw_quads(image, quads):
    out = image.copy()
    for quad in quads:
        draw_quad(out, quad, (0, 220, 255), 2)
    return out


def draw_rois(image, rois):
    out = image.copy()
    palette = [
        (255, 80, 80),
        (80, 180, 255),
        (255, 170, 40),
        (170, 90, 255),
        (60, 210, 130),
        (255, 80, 200),
    ]
    for index, (x, y, w, h) in enumerate(rois):
        color = palette[index % len(palette)]
        cv2.rectangle(out, (x, y), (x + w, y + h), color, 2, cv2.LINE_AA)
        cv2.putText(
            out,
            str(index),
            (x + 3, max(14, y + 15)),
            cv2.FONT_HERSHEY_SIMPLEX,
            0.42,
            color,
            1,
            cv2.LINE_AA,
        )
    return out


def draw_detections(image, detections):
    out = image.copy()
    for tag_id, quad in detections:
        draw_quad(out, quad, (0, 255, 0), 2)
        if quad:
            x = min(p[0] for p in quad)
            y = min(p[1] for p in quad)
            cv2.putText(
                out,
                str(tag_id),
                (x, max(14, y - 5)),
                cv2.FONT_HERSHEY_SIMPLEX,
                0.55,
                (0, 255, 0),
                2,
                cv2.LINE_AA,
            )
    return out


def fit_panel(image, max_width):
    scale = max_width / image.shape[1]
    width = max(1, int(round(image.shape[1] * scale)))
    height = max(1, int(round(image.shape[0] * scale)))
    return cv2.resize(image, (width, height), interpolation=cv2.INTER_AREA)


def pad_to(image, width, height):
    out = np.full((height, width, 3), 255, dtype=np.uint8)
    out[: image.shape[0], : image.shape[1]] = image
    return out


def make_row(case, input_dir, mask_dir, mask_title, detections, rois, quads, max_width):
    gray = load_raw_luma(input_dir / case["raw"], case["width"], case["height"])
    base = to_bgr(gray)
    mask_path = mask_dir / f"{case['label']}_solid.png"
    if not mask_path.exists():
        mask_path = mask_dir / f"{case['label']}.png"
    mask = cv2.imread(str(mask_path), cv2.IMREAD_GRAYSCALE)
    if mask is None:
        mask_bgr = np.zeros_like(base)
    else:
        mask_bgr = to_bgr(mask)
    label = case["label"]
    panels = [
        label_panel(base, f"{label} input"),
        label_panel(mask_bgr, mask_title),
        label_panel(
            draw_rois(base, rois.get(label, [])),
            f"rois {len(rois.get(label, []))}",
        ),
        label_panel(
            draw_detections(base, detections.get(label, [])),
            f"decoded detections {len(detections.get(label, []))}",
        ),
    ]
    if quads.get(label):
        panels.insert(
            2,
            label_panel(
                draw_quads(base, quads.get(label, [])),
                f"candidate quads {len(quads.get(label, []))}",
            ),
        )
    panels = [fit_panel(panel, max_width) for panel in panels]
    height = max(panel.shape[0] for panel in panels)
    panels = [pad_to(panel, panel.shape[1], height) for panel in panels]
    return np.concatenate(panels, axis=1)


def main():
    args = parse_args()
    args.out.parent.mkdir(parents=True, exist_ok=True)
    manifest = read_manifest(args.manifest)
    labels = [label for label in args.labels.split(",") if label]
    if labels == ["focus"] or not labels:
        labels = FOCUS_LABELS
    selected = [case for case in manifest if case["label"] in set(labels)]
    if labels == ["all"]:
        selected = manifest
    detections = read_detections(args.detections_csv)
    rois = read_rois(args.rois_csv)
    quads = read_quads(args.quads_csv)
    rows = [
        make_row(
            case,
            args.input_dir,
            args.mask_dir,
            args.mask_title,
            detections,
            rois,
            quads,
            args.max_width,
        )
        for case in selected
    ]
    width = max(row.shape[1] for row in rows)
    rows = [pad_to(row, width, row.shape[0]) for row in rows]
    sheet = np.concatenate(rows, axis=0)
    cv2.imwrite(str(args.out), sheet)


if __name__ == "__main__":
    main()
