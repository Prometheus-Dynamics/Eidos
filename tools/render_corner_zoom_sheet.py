#!/usr/bin/env python3
import argparse
import csv
from pathlib import Path

import cv2
import numpy as np


COLORS = {
    "default": (0, 255, 0),
    "guarded": (255, 220, 0),
    "regular": (0, 210, 255),
    "base": (0, 255, 0),
    "closest": (255, 220, 0),
    "outer": (0, 210, 255),
    "large": (180, 80, 255),
    "local": (255, 180, 40),
    "side": (0, 210, 255),
    "grid": (255, 80, 255),
    "scale": (255, 255, 255),
    "medium": (255, 255, 255),
    "pre": (255, 220, 0),
    "final": (0, 255, 0),
    "gold_base": (0, 210, 255),
    "reg_base": (180, 80, 255),
    "gold_pre": (255, 220, 0),
    "reg_pre": (255, 180, 40),
    "gold_roi": (0, 210, 255),
    "reg_roi": (180, 80, 255),
    "current": (0, 255, 0),
    "no_corner": (255, 255, 255),
    "no_small": (255, 220, 0),
    "no_spike": (0, 210, 255),
    "no_both": (180, 80, 255),
    "base_g": (0, 255, 0),
    "edge_g": (255, 220, 0),
    "preg_g": (0, 210, 255),
    "base_r": (255, 180, 40),
    "edge_r": (180, 80, 255),
    "preg_r": (255, 255, 255),
    "no_boundary": (255, 220, 0),
    "compact_trace": (0, 210, 255),
    "regular_base": (0, 255, 0),
    "regular_compact": (180, 80, 255),
    "same_evidence": (255, 220, 0),
    "same_geom": (0, 210, 255),
    "regular_evidence": (180, 80, 255),
    "regular_geom": (255, 255, 255),
}

LABELS = {
    "default": "D",
    "guarded": "Gd",
    "regular": "R",
    "base": "B",
    "closest": "C",
    "outer": "O",
    "large": "Lg",
    "local": "L",
    "side": "S",
    "grid": "G",
    "scale": "Sc",
    "medium": "M",
    "pre": "P",
    "final": "F",
    "gold_base": "GB",
    "reg_base": "RB",
    "gold_pre": "GP",
    "reg_pre": "RP",
    "gold_roi": "GR",
    "reg_roi": "RR",
    "current": "C",
    "no_corner": "NC",
    "no_small": "NS",
    "no_spike": "NP",
    "no_both": "NB",
    "base_g": "BG",
    "edge_g": "EG",
    "preg_g": "PG",
    "base_r": "BR",
    "edge_r": "ER",
    "preg_r": "PR",
    "no_boundary": "NBd",
    "compact_trace": "CT",
    "regular_base": "RB",
    "regular_compact": "RC",
    "same_evidence": "SE",
    "same_geom": "SG",
    "regular_evidence": "RE",
    "regular_geom": "RG",
}


def parse_args():
    ap = argparse.ArgumentParser()
    ap.add_argument("--manifest", type=Path, required=True)
    ap.add_argument("--input-dir", type=Path, required=True)
    ap.add_argument(
        "--detections",
        action="append",
        default=[],
        help="name:path or name:path#debug_pass",
    )
    ap.add_argument("--focus", action="append", default=[], help="label:id or label:id:index")
    ap.add_argument("--out", type=Path, required=True)
    ap.add_argument("--crop-scale", type=int, default=4)
    ap.add_argument("--pad", type=int, default=24)
    return ap.parse_args()


def read_manifest(path):
    cases = {}
    with path.open(newline="") as f:
        for row in csv.DictReader(f):
            width, height = [int(part) for part in row["resolution"].split("x")]
            label = row.get("id") or row.get("label")
            if not label:
                raise ValueError(f"{path}: manifest row missing id/label")
            cases[label] = {
                "label": label,
                "raw": row["raw_gray"],
                "width": width,
                "height": height,
            }
    return cases


def parse_detection_entry(entry):
    name, rest = entry.split(":", 1)
    if "#" in rest:
        path, pass_filter = rest.rsplit("#", 1)
    else:
        path, pass_filter = rest, None
    return name, Path(path), pass_filter


def read_detections(path, pass_filter=None):
    by_key = {}
    with path.open(newline="") as f:
        for row in csv.DictReader(f):
            if pass_filter is not None and row.get("pass") != pass_filter:
                continue
            marker_id = row.get("id") or row.get("detection_id")
            if marker_id in (None, ""):
                continue
            quad = np.array(
                [
                    [int(row["x0"]), int(row["y0"])],
                    [int(row["x1"]), int(row["y1"])],
                    [int(row["x2"]), int(row["y2"])],
                    [int(row["x3"]), int(row["y3"])],
                ],
                dtype=np.int32,
            )
            key = (row["label"], str(marker_id))
            by_key.setdefault(key, []).append(
                {
                    "quad": quad,
                    "rotation": row.get("rotation", row.get("detection_rotation", "")),
                    "hamming": row.get("hamming", row.get("detection_hamming", "")),
                    "index": row.get("detection_index", ""),
                }
            )
    return by_key


def load_gray(case, input_dir):
    raw_path = input_dir / case["raw"]
    data = np.fromfile(raw_path, dtype=np.uint8)
    expected = case["width"] * case["height"]
    if data.size != expected:
        raise ValueError(f"{raw_path}: expected {expected} bytes, got {data.size}")
    return data.reshape((case["height"], case["width"]))


def draw_quad(image, quad, color, offset, scale, label):
    shifted = ((quad - offset) * scale).astype(np.int32)
    cv2.polylines(image, [shifted], True, color, 2, cv2.LINE_AA)
    for idx, point in enumerate(shifted):
        cv2.circle(image, tuple(point), 3, color, -1, cv2.LINE_AA)
        cv2.putText(
            image,
            str(idx),
            (int(point[0]) + 4, int(point[1]) - 4),
            cv2.FONT_HERSHEY_SIMPLEX,
            0.38,
            color,
            1,
            cv2.LINE_AA,
        )
    p = shifted[0]
    cv2.putText(
        image,
        label,
        (int(p[0]) + 6, max(14, int(p[1]) - 8)),
        cv2.FONT_HERSHEY_SIMPLEX,
        0.42,
        color,
        1,
        cv2.LINE_AA,
    )


def best_quad(records):
    return records[0]["quad"] if records else None


def select_records(records, detection_index):
    if detection_index is None:
        return records
    return [record for record in records if record["index"] == detection_index]


def make_crop(label, marker_id, detection_index, case, gray, detection_sets, args):
    key = (label, marker_id)
    records_by_set = [select_records(dets.get(key, []), detection_index) for _, dets in detection_sets]
    quads = [best_quad(records) for records in records_by_set]
    quads = [quad for quad in quads if quad is not None]
    if not quads:
        return None

    all_points = np.vstack(quads)
    x0 = max(0, int(all_points[:, 0].min()) - args.pad)
    y0 = max(0, int(all_points[:, 1].min()) - args.pad)
    x1 = min(case["width"], int(all_points[:, 0].max()) + args.pad + 1)
    y1 = min(case["height"], int(all_points[:, 1].max()) + args.pad + 1)
    crop = gray[y0:y1, x0:x1]
    if crop.size == 0:
        return None

    scale = args.crop_scale
    base = cv2.resize(
        cv2.cvtColor(crop, cv2.COLOR_GRAY2BGR),
        (crop.shape[1] * scale, crop.shape[0] * scale),
        interpolation=cv2.INTER_NEAREST,
    )
    overlay = base.copy()
    for (name, _), records in zip(detection_sets, records_by_set):
        if not records:
            continue
        record = records[0]
        draw_quad(
            overlay,
            record["quad"],
            COLORS.get(name, (255, 255, 255)),
            np.array([x0, y0], dtype=np.int32),
            scale,
            LABELS.get(name, name[:2].upper()),
        )

    header_h = 34
    footer_h = 24
    out = np.full((overlay.shape[0] + header_h + footer_h, overlay.shape[1], 3), 245, np.uint8)
    out[header_h : header_h + overlay.shape[0], :] = overlay
    legend = "  ".join(f"{LABELS.get(name, name[:2].upper())}={name}" for name, _ in detection_sets)
    cv2.putText(
        out,
        f"{label} id {marker_id}  {legend}",
        (8, 22),
        cv2.FONT_HERSHEY_SIMPLEX,
        0.55,
        (20, 20, 20),
        1,
        cv2.LINE_AA,
    )
    detail = []
    for (name, _), records in zip(detection_sets, records_by_set):
        if records:
            r = records[0]
            detail.append(f"{name}:rot{r['rotation']} h{r['hamming']}")
        else:
            detail.append(f"{name}:missing")
    cv2.putText(
        out,
        "  ".join(detail),
        (8, out.shape[0] - 7),
        cv2.FONT_HERSHEY_SIMPLEX,
        0.44,
        (40, 40, 40),
        1,
        cv2.LINE_AA,
    )
    return out


def stack_rows(images, gap=10, bg=250):
    if not images:
        return np.full((80, 400, 3), 255, np.uint8)
    width = max(img.shape[1] for img in images)
    rows = []
    for img in images:
        row = np.full((img.shape[0], width, 3), bg, np.uint8)
        row[:, : img.shape[1]] = img
        rows.append(row)
        rows.append(np.full((gap, width, 3), bg, np.uint8))
    return np.vstack(rows[:-1])


def main():
    args = parse_args()
    cases = read_manifest(args.manifest)
    detection_sets = []
    for entry in args.detections:
        name, path, pass_filter = parse_detection_entry(entry)
        detection_sets.append((name, read_detections(path, pass_filter)))
    focus = []
    for entry in args.focus:
        parts = entry.split(":")
        if len(parts) == 2:
            label, marker_id = parts
            detection_index = None
        elif len(parts) == 3:
            label, marker_id, detection_index = parts
        else:
            raise ValueError(f"bad focus: {entry}")
        focus.append((label, marker_id, detection_index))

    crops = []
    crop_dir = args.out.parent / f"{args.out.stem}_crops"
    crop_dir.mkdir(parents=True, exist_ok=True)
    for label, marker_id, detection_index in focus:
        if label not in cases:
            continue
        gray = load_gray(cases[label], args.input_dir)
        crop = make_crop(label, marker_id, detection_index, cases[label], gray, detection_sets, args)
        if crop is None:
            continue
        suffix = f"{label}_id{marker_id}"
        if detection_index is not None:
            suffix += f"_idx{detection_index}"
        cv2.imwrite(str(crop_dir / f"{suffix}.png"), crop)
        crops.append(crop)

    args.out.parent.mkdir(parents=True, exist_ok=True)
    cv2.imwrite(str(args.out), stack_rows(crops))
    print(args.out)
    print(crop_dir)


if __name__ == "__main__":
    main()
