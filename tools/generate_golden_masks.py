#!/usr/bin/env python3
import argparse
import csv
import math
import re
from collections import Counter, defaultdict
from pathlib import Path

import cv2
import numpy as np


ORDER = (
    [f"j{i}" for i in range(1, 6)]
    + [f"c{i}" for i in range(1, 10)]
    + [f"n{i}" for i in range(1, 26)]
    + [f"m{i}" for i in range(1, 9)]
    + [f"g5-cap{i:03d}" for i in range(1, 10)]
    + [f"cap{i:03d}" for i in range(1, 23)]
)

BOARD_COLS = 5
BOARD_ROWS = 6
TAG_SIZE = 0.66
MARKER_MODULES = 6
PAYLOAD_MODULES = 4


def marker_model_corners(marker_id):
    row, col = divmod(marker_id, BOARD_COLS)
    h = TAG_SIZE * 0.5
    return np.array(
        [
            [col - h, row - h],
            [col + h, row - h],
            [col + h, row + h],
            [col - h, row + h],
        ],
        dtype=np.float32,
    )


def reorder_quad(points):
    pts = np.asarray(points, dtype=np.float32)
    center = pts.mean(axis=0)
    angles = np.arctan2(pts[:, 1] - center[1], pts[:, 0] - center[0])
    pts = pts[np.argsort(angles)]
    start = np.argmin(pts.sum(axis=1))
    pts = np.roll(pts, -start, axis=0)
    cross = (pts[1][0] - pts[0][0]) * (pts[2][1] - pts[1][1]) - (
        pts[1][1] - pts[0][1]
    ) * (pts[2][0] - pts[1][0])
    if cross < 0:
        pts = np.array([pts[0], pts[3], pts[2], pts[1]], dtype=np.float32)
    return pts


def parse_detections(path):
    by_label = defaultdict(list)
    with open(path, newline="") as f:
        for row in csv.DictReader(f):
            marker_id = int(row["id"])
            if marker_id < 0 or marker_id >= BOARD_COLS * BOARD_ROWS:
                continue
            pts = [(float(row[f"x{i}"]), float(row[f"y{i}"])) for i in range(4)]
            quad = reorder_quad(pts)
            area = abs(cv2.contourArea(quad))
            by_label[row["label"]].append(
                {
                    "id": marker_id,
                    "rotation": int(row.get("rotation", 0)),
                    "quad": quad,
                    "area": area,
                }
            )
    return by_label


def parse_dictionary(path):
    text = Path(path).read_text()
    markers = {}
    pat = re.compile(r"id:\s*(\d+),\s*rotations:\s*\[(.*?)\],\s*\}", re.S)
    for marker_id, body in pat.findall(text):
        rotations = []
        for nums in re.findall(r"\[([0-9,\s]+)\]", body):
            rotations.append([int(x) for x in nums.split(",") if x.strip()])
        if rotations:
            markers[int(marker_id)] = rotations
    return markers


def marker_bit(marker_bytes, index):
    return (marker_bytes[index // 8] & (1 << (7 - (index % 8)))) != 0


def module_is_dark(markers, marker_id, rotation, mx, my):
    if mx == 0 or my == 0 or mx == MARKER_MODULES - 1 or my == MARKER_MODULES - 1:
        return True
    payload_x = mx - 1
    payload_y = my - 1
    index = payload_y * PAYLOAD_MODULES + payload_x
    # In this dictionary true means a white payload bit.
    return not marker_bit(markers[marker_id][rotation], index)


def project_points(H, pts):
    pts = np.asarray(pts, dtype=np.float32)
    ones = np.ones((len(pts), 1), dtype=np.float32)
    hp = np.hstack([pts, ones]) @ H.T
    hp[:, 0] /= hp[:, 2]
    hp[:, 1] /= hp[:, 2]
    return hp[:, :2].astype(np.float32)


def fit_board_homography(detections):
    src = []
    dst = []
    for det in detections:
        row, col = divmod(det["id"], BOARD_COLS)
        src.append([col, row])
        dst.append(det["quad"].mean(axis=0))
    if len(src) < 4:
        return None, 0
    src = np.asarray(src, dtype=np.float32)
    dst = np.asarray(dst, dtype=np.float32)
    H, mask = cv2.findHomography(src, dst, cv2.RANSAC, 10.0, maxIters=2000, confidence=0.995)
    if H is None:
        return None, 0
    return H, int(mask.sum()) if mask is not None else len(src)


def polygon_intersects_image(poly, width, height):
    xs = poly[:, 0]
    ys = poly[:, 1]
    return xs.max() >= 0 and ys.max() >= 0 and xs.min() < width and ys.min() < height


def sample_luma(gray, point):
    x = int(round(float(point[0])))
    y = int(round(float(point[1])))
    if x < 0 or y < 0 or x >= gray.shape[1] or y >= gray.shape[0]:
        return None
    return int(gray[y, x])


def score_rotation(gray, markers, marker_id, H, rotation):
    dark = []
    white = []
    row, col = divmod(marker_id, BOARD_COLS)
    tag_min_x = col - TAG_SIZE * 0.5
    tag_min_y = row - TAG_SIZE * 0.5
    step = TAG_SIZE / MARKER_MODULES
    for my in range(MARKER_MODULES):
        for mx in range(MARKER_MODULES):
            x = tag_min_x + (mx + 0.5) * step
            y = tag_min_y + (my + 0.5) * step
            p = project_points(H, [(x, y)])[0]
            v = sample_luma(gray, p)
            if v is None:
                continue
            if module_is_dark(markers, marker_id, rotation, mx, my):
                dark.append(v)
            else:
                white.append(v)
    if len(dark) < 4 or len(white) < 4:
        return None
    return float(np.median(white) - np.median(dark))


def choose_slot_rotation(gray, markers, marker_id, H, fallback):
    scores = []
    for rot in range(4):
        score = score_rotation(gray, markers, marker_id, H, rot)
        scores.append(score)
    finite = [(i, s) for i, s in enumerate(scores) if s is not None]
    if not finite:
        return fallback, scores
    best_rot, best_score = max(finite, key=lambda item: item[1])
    if best_score < 3.0:
        return fallback, scores
    return best_rot, scores


def choose_plane_rotation(gray, markers, marker_ids, H, fallback):
    totals = []
    for rot in range(4):
        scores = []
        for marker_id in marker_ids:
            score = score_rotation(gray, markers, marker_id, H, rot)
            if score is not None:
                scores.append(score)
        if not scores:
            totals.append(None)
        else:
            totals.append(float(np.median(scores)))
    finite = [(i, s) for i, s in enumerate(totals) if s is not None]
    if not finite:
        return fallback, totals
    best_rot, best_score = max(finite, key=lambda item: item[1])
    if best_score < 3.0:
        return fallback, totals
    return best_rot, totals


def fill_marker(img, markers, marker_id, H, rotation, solid):
    quad = project_points(H, marker_model_corners(marker_id)).round().astype(np.int32)
    if solid:
        cv2.fillConvexPoly(img, quad, 255)
        return
    row, col = divmod(marker_id, BOARD_COLS)
    tag_min_x = col - TAG_SIZE * 0.5
    tag_min_y = row - TAG_SIZE * 0.5
    step = TAG_SIZE / MARKER_MODULES
    for my in range(MARKER_MODULES):
        for mx in range(MARKER_MODULES):
            if not module_is_dark(markers, marker_id, rotation, mx, my):
                continue
            x0 = tag_min_x + mx * step
            y0 = tag_min_y + my * step
            x1 = x0 + step
            y1 = y0 + step
            cell = project_points(H, [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]).round().astype(
                np.int32
            )
            cv2.fillConvexPoly(img, cell, 255)


def reprojection_error(H, det):
    row, col = divmod(det["id"], BOARD_COLS)
    pred = project_points(H, [(col, row)])[0]
    center = det["quad"].mean(axis=0)
    return float(np.linalg.norm(pred - center))


def detection_homography(det):
    return cv2.getPerspectiveTransform(marker_model_corners(det["id"]), det["quad"])


def contrast_for_detection(gray, markers, det):
    H = detection_homography(det)
    score = score_rotation(gray, markers, det["id"], H, det["rotation"])
    return -999.0 if score is None else score


def render_label(label, image_path, detections, markers, old_solid_dir):
    image = cv2.imread(str(image_path), cv2.IMREAD_GRAYSCALE)
    if image is None:
        raise RuntimeError(f"failed to read {image_path}")
    height, width = image.shape
    solid = np.zeros((height, width), dtype=np.uint8)
    modules = np.zeros((height, width), dtype=np.uint8)
    H, inlier_points = fit_board_homography(detections)
    if H is None and detections:
        largest = max(detections, key=lambda d: d["area"])
        H = detection_homography(largest)
        inlier_points = 4
    emitted = []
    rotations = []
    frame_fallback = 0
    if detections:
        frame_fallback = Counter(d["rotation"] for d in detections).most_common(1)[0][0]
    if H is not None:
        for marker_id in range(BOARD_COLS * BOARD_ROWS):
            quad = project_points(H, marker_model_corners(marker_id))
            if not polygon_intersects_image(quad, width, height):
                continue
            emitted.append(marker_id)
        plane_rot, plane_scores = choose_plane_rotation(image, markers, emitted, H, frame_fallback)
        for marker_id in emitted:
            fill_marker(solid, markers, marker_id, H, plane_rot, True)
            fill_marker(modules, markers, marker_id, H, plane_rot, False)
            rotations.append(plane_rot)
    extras = 0
    if H is not None and len(detections) >= 6:
        for det in detections:
            err = reprojection_error(H, det)
            if err <= 28.0:
                continue
            if det["area"] < 500.0:
                continue
            if contrast_for_detection(image, markers, det) < 8.0:
                continue
            H_extra = detection_homography(det)
            fill_marker(solid, markers, det["id"], H_extra, det["rotation"], True)
            fill_marker(modules, markers, det["id"], H_extra, det["rotation"], False)
            extras += 1
    old_solid = None
    old_path = old_solid_dir / f"{label}_solid.png" if old_solid_dir else None
    if old_path and old_path.exists():
        old_solid = cv2.imread(str(old_path), cv2.IMREAD_GRAYSCALE)
    return {
        "label": label,
        "input": image,
        "old_solid": old_solid,
        "solid": solid,
        "modules": modules,
        "source": "homography" if H is not None else "none",
        "anchors": len(detections),
        "inlier_points": inlier_points,
        "emitted_slots": len(emitted),
        "extras": extras,
        "rotation_counts": dict(Counter(rotations)),
    }


def resize_for_sheet(img, width):
    if len(img.shape) == 2:
        img = cv2.cvtColor(img, cv2.COLOR_GRAY2BGR)
    scale = width / img.shape[1]
    height = max(1, int(round(img.shape[0] * scale)))
    return cv2.resize(img, (width, height), interpolation=cv2.INTER_AREA)


def label_bar(img, text):
    out = img.copy()
    cv2.rectangle(out, (0, 0), (out.shape[1], 18), (30, 30, 30), -1)
    cv2.putText(out, text, (4, 13), cv2.FONT_HERSHEY_SIMPLEX, 0.38, (230, 230, 230), 1)
    return out


def write_sheet(rows, path, col_width=320):
    rendered_rows = []
    for row in rows:
        cols = [
            label_bar(resize_for_sheet(row["input"], col_width), f"{row['label']} input"),
            label_bar(
                resize_for_sheet(
                    row["old_solid"]
                    if row["old_solid"] is not None
                    else np.zeros_like(row["solid"]),
                    col_width,
                ),
                "previous solid",
            ),
            label_bar(resize_for_sheet(row["solid"], col_width), "solid"),
            label_bar(
                resize_for_sheet(row["modules"], col_width),
                f"marker rot {row['rotation_counts']}",
            ),
        ]
        max_h = max(c.shape[0] for c in cols)
        padded = []
        for c in cols:
            if c.shape[0] < max_h:
                pad = np.zeros((max_h - c.shape[0], c.shape[1], 3), dtype=np.uint8)
                c = np.vstack([c, pad])
            padded.append(c)
        rendered_rows.append(np.hstack(padded))
    sheet = np.vstack(rendered_rows)
    cv2.imwrite(str(path), sheet)


def image_path_for_label(image_dir, label):
    for ext in (".pgm", ".jpg", ".png"):
        p = image_dir / f"{label}{ext}"
        if p.exists():
            return p
    return None


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--images", default="testing/aruco16h5_webcam_cases")
    ap.add_argument(
        "--detections",
        default="metrics/aarch64-fastedge-runs-codegen1/20260625T165410Z_17ce868f7e47_c8c738f8b109_80edff3db1e0/remote/results/current_r01/detections_all.csv",
    )
    ap.add_argument(
        "--dictionary",
        default="crates/aruco/src/dictionaries/dict_apriltag_16h5/mod.rs",
    )
    ap.add_argument("--previous-solid-dir", default="target/golden_masks_fullboard_20260625_232143/solid_masks")
    ap.add_argument("--out", required=True)
    args = ap.parse_args()

    image_dir = Path(args.images)
    out_dir = Path(args.out)
    solid_dir = out_dir / "solid_masks"
    module_dir = out_dir / "expected_marker_masks"
    sheet_dir = out_dir / "sheets"
    for d in (solid_dir, module_dir, sheet_dir):
        d.mkdir(parents=True, exist_ok=True)

    detections = parse_detections(args.detections)
    markers = parse_dictionary(args.dictionary)
    old_solid_dir = Path(args.previous_solid_dir) if args.previous_solid_dir else None
    rows = []
    for label in ORDER:
        path = image_path_for_label(image_dir, label)
        if path is None:
            continue
        row = render_label(label, path, detections.get(label, []), markers, old_solid_dir)
        rows.append(row)
        cv2.imwrite(str(solid_dir / f"{label}_solid.png"), row["solid"])
        cv2.imwrite(str(module_dir / f"{label}_expected_marker.png"), row["modules"])

    with open(out_dir / "summary.csv", "w", newline="") as f:
        writer = csv.DictWriter(
            f,
            fieldnames=[
                "label",
                "source",
                "anchors",
                "inlier_points",
                "emitted_slots",
                "extras",
                "rotation_counts",
            ],
        )
        writer.writeheader()
        for row in rows:
            writer.writerow(
                {
                    "label": row["label"],
                    "source": row["source"],
                    "anchors": row["anchors"],
                    "inlier_points": row["inlier_points"],
                    "emitted_slots": row["emitted_slots"],
                    "extras": row["extras"],
                    "rotation_counts": row["rotation_counts"],
                }
            )

    (out_dir / "README.txt").write_text(
        "Golden mask draft generated from board geometry, not detector pass/fail counts.\n"
        "solid_masks are the primary scoring target and include every projected board slot that intersects the frame.\n"
        "expected_marker_masks are diagnostic dark-module masks: black background, expected dark/border modules in white, with one image-scored rotation per fitted board plane.\n"
        "Standalone off-board detections are added only when enough board anchors exist and the detection is a geometric outlier with enough area and contrast.\n"
    )

    write_sheet(rows, sheet_dir / "golden_all78_input_previous_solid_expected.png", col_width=320)
    for i in range(0, len(rows), 26):
        write_sheet(rows[i : i + 26], sheet_dir / f"golden_part{i // 26 + 1:02d}.png", col_width=320)
    print(out_dir)
    print(sheet_dir / "golden_all78_input_previous_solid_expected.png")


if __name__ == "__main__":
    main()
