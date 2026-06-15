#!/usr/bin/env python3
from __future__ import annotations

import argparse
import csv
import math
from pathlib import Path


BASE_DETECTIONS = Path(
    "testing/detector_registry/false_positive_review_current/after_fast_fp_gate/detections.csv"
)
BASE_SUSPECTS = Path(
    "testing/detector_registry/false_positive_review_current/after_remaining_suspects.csv"
)
REVIEWED_MISSES = Path(
    "testing/detector_registry/false_positive_review_current/miss_review/missed_oracle_tags.csv"
)


def polygon_from_row(row: dict[str, str]) -> list[tuple[float, float]]:
    if row.get("points"):
        return [tuple(map(float, point.split(":"))) for point in row["points"].split("|")]
    return [(float(row[f"x{i}"]), float(row[f"y{i}"])) for i in range(4)]


def polygon_area(points: list[tuple[float, float]]) -> float:
    if len(points) < 3:
        return 0.0
    total = 0.0
    for index, (x0, y0) in enumerate(points):
        x1, y1 = points[(index + 1) % len(points)]
        total += x0 * y1 - x1 * y0
    return abs(total) * 0.5


def signed_area(points: list[tuple[float, float]]) -> float:
    total = 0.0
    for index, (x0, y0) in enumerate(points):
        x1, y1 = points[(index + 1) % len(points)]
        total += x0 * y1 - x1 * y0
    return total


def inside(
    point: tuple[float, float],
    edge0: tuple[float, float],
    edge1: tuple[float, float],
    ccw: bool,
) -> bool:
    cross = (edge1[0] - edge0[0]) * (point[1] - edge0[1]) - (
        edge1[1] - edge0[1]
    ) * (point[0] - edge0[0])
    return cross >= -1e-9 if ccw else cross <= 1e-9


def line_intersection(
    seg0: tuple[float, float],
    seg1: tuple[float, float],
    edge0: tuple[float, float],
    edge1: tuple[float, float],
) -> tuple[float, float]:
    x1, y1 = seg0
    x2, y2 = seg1
    x3, y3 = edge0
    x4, y4 = edge1
    denominator = (x1 - x2) * (y3 - y4) - (y1 - y2) * (x3 - x4)
    if abs(denominator) < 1e-9:
        return seg1
    a = x1 * y2 - y1 * x2
    b = x3 * y4 - y3 * x4
    return (
        (a * (x3 - x4) - (x1 - x2) * b) / denominator,
        (a * (y3 - y4) - (y1 - y2) * b) / denominator,
    )


def polygon_clip(
    subject: list[tuple[float, float]], clipper: list[tuple[float, float]]
) -> list[tuple[float, float]]:
    output = subject[:]
    ccw = signed_area(clipper) > 0.0
    for index, edge0 in enumerate(clipper):
        edge1 = clipper[(index + 1) % len(clipper)]
        input_points = output
        output = []
        if not input_points:
            break
        previous = input_points[-1]
        for current in input_points:
            current_inside = inside(current, edge0, edge1, ccw)
            previous_inside = inside(previous, edge0, edge1, ccw)
            if current_inside:
                if not previous_inside:
                    output.append(line_intersection(previous, current, edge0, edge1))
                output.append(current)
            elif previous_inside:
                output.append(line_intersection(previous, current, edge0, edge1))
            previous = current
    return output


def polygon_iou(
    left: list[tuple[float, float]], right: list[tuple[float, float]]
) -> float:
    left_area = polygon_area(left)
    right_area = polygon_area(right)
    if left_area <= 0.0 or right_area <= 0.0:
        return 0.0
    intersection = polygon_area(polygon_clip(left, right))
    if intersection <= 0.0:
        return 0.0
    return intersection / (left_area + right_area - intersection)


def polygon_center(points: list[tuple[float, float]]) -> tuple[float, float]:
    return (
        sum(x for x, _ in points) / len(points),
        sum(y for _, y in points) / len(points),
    )


def center_distance(
    left: list[tuple[float, float]], right: list[tuple[float, float]]
) -> float:
    lx, ly = polygon_center(left)
    rx, ry = polygon_center(right)
    return math.hypot(lx - rx, ly - ry)


def target_key(target: dict[str, object]) -> tuple[str, int, int]:
    return (str(target["label"]), int(target["index"]), int(target["id"]))


def load_rejected_target_keys(path: Path | None) -> set[tuple[str, int, int]]:
    if path is None:
        return set()
    rejected: set[tuple[str, int, int]] = set()
    with path.open(newline="") as file:
        for row in csv.DictReader(file):
            index = row.get("index") or row.get("oracle_index")
            if index is None:
                raise ValueError(f"Rejected target row is missing index/oracle_index: {row}")
            rejected.add((row["label"], int(index), int(row["id"])))
    return rejected


def load_reviewed_targets(
    accepted_extra_detections: Path | None = None,
    rejected_targets: Path | None = None,
) -> list[dict[str, object]]:
    rejected_keys = load_rejected_target_keys(rejected_targets)
    suspect_keys: set[tuple[str, int]] = set()
    with BASE_SUSPECTS.open(newline="") as file:
        for row in csv.DictReader(file):
            suspect_keys.add((row["label"], int(row["detection_index"])))

    targets: list[dict[str, object]] = []
    with BASE_DETECTIONS.open(newline="") as file:
        for row in csv.DictReader(file):
            target = {
                "label": row["label"],
                "index": int(row["detection_index"]),
                "id": int(row["id"]),
                "poly": polygon_from_row(row),
                "width": int(row["width"]) if row.get("width") else None,
                "height": int(row["height"]) if row.get("height") else None,
                "source": "accepted",
            }
            if (row["label"], int(row["detection_index"])) in suspect_keys:
                continue
            if target_key(target) in rejected_keys:
                continue
            targets.append(target)

    with REVIEWED_MISSES.open(newline="") as file:
        for row in csv.DictReader(file):
            target = {
                "label": row["label"],
                "index": int(row["oracle_index"]),
                "id": int(row["id"]),
                "poly": polygon_from_row(row),
                "width": int(row["width"]) if row.get("width") else None,
                "height": int(row["height"]) if row.get("height") else None,
                "source": "reviewed_miss",
            }
            if target_key(target) in rejected_keys:
                continue
            targets.append(target)

    if accepted_extra_detections is not None:
        with accepted_extra_detections.open(newline="") as file:
            for row in csv.DictReader(file):
                target = {
                    "label": row["label"],
                    "index": int(row["detection_index"]),
                    "id": int(row["id"]),
                    "poly": polygon_from_row(row),
                    "width": int(row["width"]) if row.get("width") else None,
                    "height": int(row["height"]) if row.get("height") else None,
                    "source": "accepted_extra",
                }
                key = target_key(target)
                if key in rejected_keys:
                    continue
                duplicate = False
                for existing in targets:
                    if str(existing["label"]) != str(target["label"]):
                        continue
                    if int(existing["id"]) != int(target["id"]):
                        continue
                    overlap = polygon_iou(
                        existing["poly"],  # type: ignore[arg-type]
                        target["poly"],  # type: ignore[arg-type]
                    )
                    if overlap >= 0.95:
                        duplicate = True
                        break
                if duplicate:
                    continue
                targets.append(target)
    return targets


def load_detections(path: Path) -> list[dict[str, object]]:
    detections: list[dict[str, object]] = []
    with path.open(newline="") as file:
        for row in csv.DictReader(file):
            detections.append(
                {
                    "label": row["label"],
                    "index": int(row["detection_index"]),
                    "id": int(row["id"]),
                    "hamming": int(row.get("hamming", "0")),
                    "poly": polygon_from_row(row),
                    "width": int(row["width"]) if row.get("width") else None,
                    "height": int(row["height"]) if row.get("height") else None,
                }
            )
    return detections


def frame_sizes_from_detections(
    detections: list[dict[str, object]],
) -> dict[str, tuple[int, int]]:
    sizes: dict[str, tuple[int, int]] = {}
    for detection in detections:
        width = detection.get("width")
        height = detection.get("height")
        if width is None or height is None:
            continue
        sizes.setdefault(str(detection["label"]), (int(width), int(height)))
    return sizes


def touches_frame_boundary(
    item: dict[str, object],
    frame_sizes: dict[str, tuple[int, int]],
    epsilon: float,
) -> bool:
    width = item.get("width")
    height = item.get("height")
    if width is None or height is None:
        size = frame_sizes.get(str(item["label"]))
        if size is None:
            return False
        width, height = size
    max_x = float(int(width) - 1)
    max_y = float(int(height) - 1)
    for x, y in item["poly"]:  # type: ignore[union-attr]
        if x <= epsilon or y <= epsilon or x >= max_x - epsilon or y >= max_y - epsilon:
            return True
    return False


def load_quads(path: Path | None) -> dict[str, list[dict[str, object]]]:
    if path is None:
        return {}
    by_label: dict[str, list[dict[str, object]]] = {}
    with path.open(newline="") as file:
        for row in csv.DictReader(file):
            by_label.setdefault(row["label"], []).append(
                {
                    "index": int(row["quad_index"]),
                    "poly": polygon_from_row(row),
                }
            )
    return by_label


def score(
    targets: list[dict[str, object]], detections: list[dict[str, object]], iou_threshold: float
) -> tuple[list[tuple[float, int, int]], list[int], list[int]]:
    target_by_label: dict[str, list[tuple[int, dict[str, object]]]] = {}
    for target_index, target in enumerate(targets):
        target_by_label.setdefault(str(target["label"]), []).append((target_index, target))

    candidates: list[tuple[float, int, int]] = []
    for detection_index, detection in enumerate(detections):
        for target_index, target in target_by_label.get(str(detection["label"]), []):
            if int(detection["id"]) != int(target["id"]):
                continue
            overlap = polygon_iou(
                detection["poly"],  # type: ignore[arg-type]
                target["poly"],  # type: ignore[arg-type]
            )
            if overlap >= iou_threshold:
                candidates.append((overlap, detection_index, target_index))

    candidates.sort(reverse=True)
    used_detections: set[int] = set()
    used_targets: set[int] = set()
    matches: list[tuple[float, int, int]] = []
    for overlap, detection_index, target_index in candidates:
        if detection_index in used_detections or target_index in used_targets:
            continue
        used_detections.add(detection_index)
        used_targets.add(target_index)
        matches.append((overlap, detection_index, target_index))

    misses = [index for index in range(len(targets)) if index not in used_targets]
    suspects = [index for index in range(len(detections)) if index not in used_detections]
    return matches, misses, suspects


def write_misses(
    path: Path,
    targets: list[dict[str, object]],
    misses: list[int],
    quads_by_label: dict[str, list[dict[str, object]]],
) -> None:
    rows: list[dict[str, object]] = []
    for target_index in misses:
        target = targets[target_index]
        best_iou = 0.0
        best_iou_quad = ""
        best_distance = float("inf")
        best_distance_quad = ""
        for quad in quads_by_label.get(str(target["label"]), []):
            overlap = polygon_iou(
                target["poly"],  # type: ignore[arg-type]
                quad["poly"],  # type: ignore[arg-type]
            )
            if overlap > best_iou:
                best_iou = overlap
                best_iou_quad = quad["index"]
            distance = center_distance(
                target["poly"],  # type: ignore[arg-type]
                quad["poly"],  # type: ignore[arg-type]
            )
            if distance < best_distance:
                best_distance = distance
                best_distance_quad = quad["index"]
        points = "|".join(
            f"{x:.1f}:{y:.1f}" for x, y in target["poly"]  # type: ignore[union-attr]
        )
        rows.append(
            {
                "label": target["label"],
                "oracle_index": target["index"],
                "id": target["id"],
                "source": target["source"],
                "best_quad_iou": f"{best_iou:.4f}",
                "best_quad_index": best_iou_quad,
                "nearest_quad_center_dist": f"{best_distance:.2f}",
                "nearest_quad_index": best_distance_quad,
                "points": points,
            }
        )

    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("w", newline="") as file:
        writer = csv.DictWriter(file, fieldnames=list(rows[0].keys()) if rows else [])
        if rows:
            writer.writeheader()
            writer.writerows(rows)


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--detections", type=Path, required=True)
    parser.add_argument("--quads", type=Path)
    parser.add_argument("--misses-out", type=Path)
    parser.add_argument("--iou-threshold", type=float, default=0.2)
    parser.add_argument("--accepted-extra-detections", type=Path)
    parser.add_argument("--rejected-targets", type=Path)
    parser.add_argument(
        "--ignore-frame-clipped",
        action="store_true",
        help="Exclude exact frame-boundary-clipped targets and detections from benchmark counts.",
    )
    parser.add_argument("--frame-boundary-epsilon", type=float, default=0.5)
    args = parser.parse_args()

    targets = load_reviewed_targets(
        accepted_extra_detections=args.accepted_extra_detections,
        rejected_targets=args.rejected_targets,
    )
    detections = load_detections(args.detections)
    ignored_targets = 0
    ignored_detections = 0
    if args.ignore_frame_clipped:
        frame_sizes = frame_sizes_from_detections(detections)
        original_target_count = len(targets)
        original_detection_count = len(detections)
        ignored_target_rows = [
            target
            for target in targets
            if touches_frame_boundary(target, frame_sizes, args.frame_boundary_epsilon)
        ]
        targets = [target for target in targets if target not in ignored_target_rows]
        detections = [
            detection
            for detection in detections
            if not touches_frame_boundary(detection, frame_sizes, args.frame_boundary_epsilon)
            and not any(
                str(detection["label"]) == str(target["label"])
                and int(detection["id"]) == int(target["id"])
                and polygon_iou(
                    detection["poly"],  # type: ignore[arg-type]
                    target["poly"],  # type: ignore[arg-type]
                )
                >= args.iou_threshold
                for target in ignored_target_rows
            )
        ]
        ignored_targets = original_target_count - len(targets)
        ignored_detections = original_detection_count - len(detections)
    matches, misses, suspects = score(targets, detections, args.iou_threshold)
    hamming_counts: dict[int, int] = {}
    for detection in detections:
        hamming = int(detection["hamming"])
        hamming_counts[hamming] = hamming_counts.get(hamming, 0) + 1
    print(
        "det={det} matched={matched} missed={missed} suspects={suspects} "
        "targets={targets} hams={hams}{ignored}".format(
            det=len(detections),
            matched=len(matches),
            missed=len(misses),
            suspects=len(suspects),
            targets=len(targets),
            hams=dict(sorted(hamming_counts.items())),
            ignored=(
                f" ignored_frame_clipped_targets={ignored_targets} "
                f"ignored_frame_clipped_detections={ignored_detections}"
                if args.ignore_frame_clipped
                else ""
            ),
        )
    )

    if args.misses_out is not None:
        write_misses(args.misses_out, targets, misses, load_quads(args.quads))


if __name__ == "__main__":
    main()
