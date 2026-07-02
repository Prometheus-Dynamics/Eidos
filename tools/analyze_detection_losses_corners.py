#!/usr/bin/env python3
import argparse
import csv
import math
from pathlib import Path

import cv2
import numpy as np


def parse_args():
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--manifest", type=Path, default=Path("testing/aruco16h5_webcam_cases/manifest.csv")
    )
    parser.add_argument("--input-dir", type=Path, default=Path("testing/aruco16h5_webcam_cases"))
    parser.add_argument("--golden-mask-dir", type=Path, required=True)
    parser.add_argument("--golden-detections", type=Path, required=True)
    parser.add_argument("--regular-detections", type=Path)
    parser.add_argument("--out-dir", type=Path, required=True)
    parser.add_argument("--sheet-labels", default="")
    parser.add_argument("--max-width", type=int, default=520)
    parser.add_argument("--bad-corner-threshold", type=float, default=0.080)
    return parser.parse_args()


def read_manifest(path):
    rows = []
    with path.open(newline="") as handle:
        for row in csv.DictReader(handle):
            label = row.get("id") or row.get("label")
            raw = row.get("raw_gray") or row.get("raw")
            if not label or not raw:
                raise KeyError(f"{path}: manifest row missing id/label or raw_gray/raw")
            if row.get("resolution"):
                width, height = row["resolution"].split("x")
            else:
                width, height = row["width"], row["height"]
            rows.append(
                {
                    "label": label,
                    "raw": raw,
                    "width": int(width),
                    "height": int(height),
                }
            )
    return rows


def read_detections(path):
    by_label = {}
    with path.open(newline="") as handle:
        for row in csv.DictReader(handle):
            label = row["label"]
            quad = np.array(
                [
                    [float(row["x0"]), float(row["y0"])],
                    [float(row["x1"]), float(row["y1"])],
                    [float(row["x2"]), float(row["y2"])],
                    [float(row["x3"]), float(row["y3"])],
                ],
                dtype=np.float32,
            )
            by_label.setdefault(label, []).append(
                {
                    "index": int(row["detection_index"]),
                    "id": int(row["id"]),
                    "rotation": int(row["rotation"]),
                    "hamming": int(row["hamming"]),
                    "quad": quad,
                    "bbox": bbox_of_quad(quad),
                    "center": quad.mean(axis=0),
                }
            )
    return by_label


def bbox_of_quad(quad):
    xs = quad[:, 0]
    ys = quad[:, 1]
    return float(xs.min()), float(ys.min()), float(xs.max()), float(ys.max())


def bbox_iou(a, b):
    ax0, ay0, ax1, ay1 = a
    bx0, by0, bx1, by1 = b
    ix0 = max(ax0, bx0)
    iy0 = max(ay0, by0)
    ix1 = min(ax1, bx1)
    iy1 = min(ay1, by1)
    iw = max(0.0, ix1 - ix0)
    ih = max(0.0, iy1 - iy0)
    inter = iw * ih
    if inter <= 0.0:
        return 0.0
    area_a = max(1.0, (ax1 - ax0) * (ay1 - ay0))
    area_b = max(1.0, (bx1 - bx0) * (by1 - by0))
    return inter / (area_a + area_b - inter)


def order_points(points):
    pts = np.array(points, dtype=np.float32).reshape((-1, 2))
    center = pts.mean(axis=0)
    angles = np.arctan2(pts[:, 1] - center[1], pts[:, 0] - center[0])
    ordered = pts[np.argsort(angles)]
    start = np.lexsort((ordered[:, 0], ordered[:, 1]))[0]
    return np.concatenate([ordered[start:], ordered[:start]], axis=0)


def best_corner_error(expected, actual):
    exp = order_points(expected)
    act = order_points(actual)
    variants = []
    for pts in (act, act[::-1]):
        for shift in range(4):
            rolled = np.roll(pts, shift, axis=0)
            d = np.linalg.norm(exp - rolled, axis=1)
            variants.append((float(d.mean()), float(d.max())))
    return min(variants, key=lambda item: item[0])


def component_quad(mask, component_id):
    component = (mask == component_id).astype(np.uint8)
    contours, _ = cv2.findContours(component, cv2.RETR_EXTERNAL, cv2.CHAIN_APPROX_SIMPLE)
    if not contours:
        return None
    contour = max(contours, key=cv2.contourArea)
    peri = cv2.arcLength(contour, True)
    hull = cv2.convexHull(contour)
    for eps in (0.015, 0.025, 0.04, 0.06):
        approx = cv2.approxPolyDP(hull, eps * peri, True)
        if len(approx) == 4:
            return order_points(approx.reshape((-1, 2)))
    rect = cv2.minAreaRect(contour)
    return order_points(cv2.boxPoints(rect))


def read_components(mask_path):
    img = cv2.imread(str(mask_path), cv2.IMREAD_GRAYSCALE)
    if img is None:
        return []
    n, labels, stats, centroids = cv2.connectedComponentsWithStats((img > 0).astype(np.uint8), 8)
    components = []
    for component_id in range(1, n):
        x, y, w, h, area = stats[component_id]
        if area < 16:
            continue
        quad = component_quad(labels, component_id)
        if quad is None:
            continue
        components.append(
            {
                "component_id": component_id,
                "area": int(area),
                "bbox": (float(x), float(y), float(x + w), float(y + h)),
                "center": np.array(centroids[component_id], dtype=np.float32),
                "quad": quad,
            }
        )
    return components


def match_detections(components, detections):
    candidates = []
    for ci, comp in enumerate(components):
        for di, det in enumerate(detections):
            iou = bbox_iou(comp["bbox"], det["bbox"])
            dist = float(np.linalg.norm(comp["center"] - det["center"]))
            diag = math.hypot(comp["bbox"][2] - comp["bbox"][0], comp["bbox"][3] - comp["bbox"][1])
            if iou > 0.05 or dist <= max(12.0, diag * 0.45):
                candidates.append((iou, -dist, ci, di))
    candidates.sort(reverse=True)
    comp_match = {}
    det_match = {}
    for _, _, ci, di in candidates:
        if ci in comp_match or di in det_match:
            continue
        comp_match[ci] = di
        det_match[di] = ci
    return comp_match


def load_gray(path, width, height):
    data = np.fromfile(path, dtype=np.uint8)
    if data.size != width * height:
        raise ValueError(f"{path} has {data.size} bytes, expected {width * height}")
    return data.reshape((height, width))


def draw_poly(image, points, color, thickness=2):
    pts = np.array(points, dtype=np.int32).reshape((-1, 1, 2))
    cv2.polylines(image, [pts], True, color, thickness, cv2.LINE_AA)


def draw_overlay(case, components, golden_dets, regular_dets, rows, args):
    gray = load_gray(args.input_dir / case["raw"], case["width"], case["height"])
    out = cv2.cvtColor(gray, cv2.COLOR_GRAY2BGR)
    by_component = {int(row["component_id"]): row for row in rows}
    for comp in components:
        row = by_component.get(comp["component_id"])
        if row and row["golden_matched"] == "0":
            draw_poly(out, comp["quad"], (0, 0, 255), 3)
            x, y = comp["center"]
            cv2.putText(
                out,
                f"slot c{comp['component_id']}",
                (int(x), int(y)),
                cv2.FONT_HERSHEY_SIMPLEX,
                0.45,
                (0, 0, 255),
                1,
                cv2.LINE_AA,
            )
        else:
            draw_poly(out, comp["quad"], (80, 80, 80), 1)
    for det in regular_dets:
        draw_poly(out, det["quad"], (255, 220, 0), 1)
    for det in golden_dets:
        draw_poly(out, det["quad"], (0, 255, 0), 2)
        x0, y0, _, _ = det["bbox"]
        cv2.putText(out, str(det["id"]), (int(x0), max(14, int(y0) - 4)), cv2.FONT_HERSHEY_SIMPLEX, 0.45, (0, 255, 0), 1, cv2.LINE_AA)
    for row in rows:
        if row["golden_matched"] == "1" and row["corner_score"]:
            score = float(row["corner_score"])
            if score >= args.bad_corner_threshold:
                x0 = int(float(row["det_bbox_x0"]))
                y0 = int(float(row["det_bbox_y0"]))
                cv2.putText(
                    out,
                    f"corner {score:.2f}",
                    (x0, y0 + 16),
                    cv2.FONT_HERSHEY_SIMPLEX,
                    0.45,
                    (0, 140, 255),
                    2,
                    cv2.LINE_AA,
                )
    cv2.rectangle(out, (0, 0), (out.shape[1], 28), (20, 20, 20), -1)
    cv2.putText(
        out,
        f"{case['label']}  red=mask slot no golden decode  green=golden-run decode  cyan=regular decode",
        (8, 20),
        cv2.FONT_HERSHEY_SIMPLEX,
        0.52,
        (245, 245, 245),
        1,
        cv2.LINE_AA,
    )
    scale = args.max_width / out.shape[1]
    return cv2.resize(out, (args.max_width, max(1, int(round(out.shape[0] * scale)))), interpolation=cv2.INTER_AREA)


def pad_to(image, width):
    if image.shape[1] == width:
        return image
    out = np.full((image.shape[0], width, 3), 255, dtype=np.uint8)
    out[:, : image.shape[1]] = image
    return out


def write_csv(path, rows, fieldnames):
    with path.open("w", newline="") as handle:
        writer = csv.DictWriter(handle, fieldnames=fieldnames)
        writer.writeheader()
        writer.writerows(rows)


def detection_id_counts(by_label):
    counts = {}
    for label, detections in by_label.items():
        for det in detections:
            key = (label, det["id"])
            counts[key] = counts.get(key, 0) + 1
    return counts


def main():
    args = parse_args()
    args.out_dir.mkdir(parents=True, exist_ok=True)
    manifest = read_manifest(args.manifest)
    golden_by_label = read_detections(args.golden_detections)
    regular_by_label = read_detections(args.regular_detections) if args.regular_detections else {}
    all_rows = []
    label_rows = {}
    for case in manifest:
        label = case["label"]
        components = read_components(args.golden_mask_dir / f"{label}_solid.png")
        golden_dets = golden_by_label.get(label, [])
        regular_dets = regular_by_label.get(label, [])
        golden_match = match_detections(components, golden_dets)
        regular_match = match_detections(components, regular_dets)
        rows = []
        for ci, comp in enumerate(components):
            det = golden_dets[golden_match[ci]] if ci in golden_match else None
            reg = regular_dets[regular_match[ci]] if ci in regular_match else None
            mean_px = max_px = score = ""
            det_fields = {
                "det_index": "",
                "det_id": "",
                "det_bbox_x0": "",
                "det_bbox_y0": "",
                "det_bbox_x1": "",
                "det_bbox_y1": "",
            }
            if det is not None:
                mean_px, max_px = best_corner_error(comp["quad"], det["quad"])
                diag = max(
                    1.0,
                    math.hypot(
                        comp["bbox"][2] - comp["bbox"][0],
                        comp["bbox"][3] - comp["bbox"][1],
                    ),
                )
                score = max_px / diag
                det_fields = {
                    "det_index": det["index"],
                    "det_id": det["id"],
                    "det_bbox_x0": f"{det['bbox'][0]:.1f}",
                    "det_bbox_y0": f"{det['bbox'][1]:.1f}",
                    "det_bbox_x1": f"{det['bbox'][2]:.1f}",
                    "det_bbox_y1": f"{det['bbox'][3]:.1f}",
                }
            reason = "decoded"
            if det is None and reg is None:
                reason = "missed_by_golden_and_regular"
            elif det is None:
                reason = "missed_by_golden_only"
            elif reg is None:
                reason = "golden_only_regular_upstream_loss"
            elif score != "" and score >= args.bad_corner_threshold:
                reason = "decoded_corner_suspect"
            row = {
                "label": label,
                "component_id": comp["component_id"],
                "area": comp["area"],
                "bbox_x0": f"{comp['bbox'][0]:.1f}",
                "bbox_y0": f"{comp['bbox'][1]:.1f}",
                "bbox_x1": f"{comp['bbox'][2]:.1f}",
                "bbox_y1": f"{comp['bbox'][3]:.1f}",
                "golden_matched": "1" if det is not None else "0",
                "regular_matched": "1" if reg is not None else "0",
                "corner_mean_px": f"{mean_px:.2f}" if mean_px != "" else "",
                "corner_max_px": f"{max_px:.2f}" if max_px != "" else "",
                "corner_score": f"{score:.4f}" if score != "" else "",
                "reason": reason,
                **det_fields,
            }
            rows.append(row)
            all_rows.append(row)
        label_rows[label] = (case, components, golden_dets, regular_dets, rows)

    fields = [
        "label",
        "component_id",
        "area",
        "bbox_x0",
        "bbox_y0",
        "bbox_x1",
        "bbox_y1",
        "golden_matched",
        "regular_matched",
        "det_index",
        "det_id",
        "det_bbox_x0",
        "det_bbox_y0",
        "det_bbox_x1",
        "det_bbox_y1",
        "corner_mean_px",
        "corner_max_px",
        "corner_score",
        "reason",
    ]
    write_csv(args.out_dir / "component_corner_report.csv", all_rows, fields)
    lost = [row for row in all_rows if row["golden_matched"] == "0"]
    lost.sort(key=lambda row: (-int(row["area"]), row["label"], int(row["component_id"])))
    write_csv(args.out_dir / "lost_components.csv", lost, fields)
    bad = [
        row
        for row in all_rows
        if row["corner_score"] and float(row["corner_score"]) >= args.bad_corner_threshold
    ]
    bad.sort(key=lambda row: (-float(row["corner_score"]), row["label"], int(row["component_id"])))
    write_csv(args.out_dir / "bad_corner_candidates.csv", bad, fields)

    labels = [value for value in args.sheet_labels.split(",") if value]
    if labels == ["all"]:
        labels = [case["label"] for case in manifest]
    if not labels:
        focus = {row["label"] for row in lost[:18]}
        focus.update(row["label"] for row in bad[:18])
        labels = [case["label"] for case in manifest if case["label"] in focus]
    sheets = []
    overlay_dir = args.out_dir / "overlays"
    overlay_dir.mkdir(parents=True, exist_ok=True)
    for label in labels:
        if label not in label_rows:
            continue
        overlay = draw_overlay(*label_rows[label], args)
        cv2.imwrite(str(overlay_dir / f"{label}.png"), overlay)
        sheets.append(overlay)
    if sheets:
        width = max(sheet.shape[1] for sheet in sheets)
        sheet = np.concatenate([pad_to(item, width) for item in sheets], axis=0)
        cv2.imwrite(str(args.out_dir / "focus_loss_corner_sheet.png"), sheet)

    by_reason = {}
    by_label = {}
    for row in all_rows:
        by_reason[row["reason"]] = by_reason.get(row["reason"], 0) + 1
        entry = by_label.setdefault(
            row["label"], {"components": 0, "golden": 0, "regular": 0, "bad": 0, "lost": 0}
        )
        entry["components"] += 1
        entry["golden"] += int(row["golden_matched"])
        entry["regular"] += int(row["regular_matched"])
        entry["bad"] += int(
            row["corner_score"] != "" and float(row["corner_score"]) >= args.bad_corner_threshold
        )
        entry["lost"] += int(row["golden_matched"] == "0")
    summary_rows = []
    for label, entry in sorted(by_label.items()):
        summary_rows.append({"label": label, **entry})
    write_csv(
        args.out_dir / "label_summary.csv",
        summary_rows,
        ["label", "components", "golden", "regular", "bad", "lost"],
    )
    if args.regular_detections:
        golden_counts = detection_id_counts(golden_by_label)
        regular_counts = detection_id_counts(regular_by_label)
        delta_rows = []
        for key in sorted(set(golden_counts) | set(regular_counts)):
            golden_count = golden_counts.get(key, 0)
            regular_count = regular_counts.get(key, 0)
            if golden_count == regular_count:
                continue
            label, tag_id = key
            delta_rows.append(
                {
                    "label": label,
                    "id": tag_id,
                    "golden_count": golden_count,
                    "regular_count": regular_count,
                    "delta_regular_minus_golden": regular_count - golden_count,
                }
            )
        write_csv(
            args.out_dir / "golden_regular_id_deltas.csv",
            delta_rows,
            ["label", "id", "golden_count", "regular_count", "delta_regular_minus_golden"],
        )
    print(
        f"components={len(all_rows)} "
        f"golden_matched={sum(int(r['golden_matched']) for r in all_rows)} "
        f"regular_matched={sum(int(r['regular_matched']) for r in all_rows)}"
    )
    print("reasons=" + ",".join(f"{key}:{value}" for key, value in sorted(by_reason.items())))
    print(args.out_dir / "focus_loss_corner_sheet.png")


if __name__ == "__main__":
    main()
