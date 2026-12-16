#!/usr/bin/env python3
"""Corner error of tag detections on a `synth_scene` render against its ground truth.

usage: synth_score.py SCENE_DIR DETS.jsonl [DETS.jsonl ...] [--json OUT]

SCENE_DIR holds `scene.json` (tags' 3D corners, the equidistant fisheye camera) and
`gt_poses.json` (camera-to-world pose per frame), as `synth_scene` writes them. Each
DETS file is a `tag_compare_bench --jsonl` dump of `SCENE_DIR/frames.raw`, for example

    tag_compare_bench --raw SCENE/frames.raw --width 1280 --height 800 --mode tracked \
        --frames 0 --warmup 1 --jsonl DETS.jsonl --ms-csv /dev/null

The truth is each tag's corners projected through the frame's pose (integer pixel
centres, as the detector). A detection's error is its worst corner's distance after the
best of the four cyclic orders. Printed per file: detections scored, worst-corner median,
p95 and max, the mean corner offset, and medians by tag side (smallest projected side).
This is the corner gate next to `score.py`'s corpus numbers: no regression on either.

Found, wrong IDs and false positives are scored against the tags in full view: listed in
the frame's `tags_seen`, all four corners in front of the camera and at least 1 px inside
the image, and a smallest side of at least 8 px. A detection of such a tag's id with its
centre within one side of the truth centre is found; one whose centre lies within half a
side of another id's tag is a wrong ID; a detection of a tag that is only partly in view
is not scored; anything else is a false positive. Recall is also given by smallest side.
`--frames N` scores only the first N frames (for dumps of a cut).

Render the gate scene area-sampled (`synth_scene --scene room --frames 600
--supersample 3`). The default render traces one ray through each pixel centre, so its tag
edges alias by up to half a pixel: every refiner then reads about 0.45 px, worst on sides
within a degree of a pixel axis. At 3x3, dev's tracked detector reads 0.272 / 0.690 px median /
p95 (the rest, about 0.22 px even on slow frames, is not edge sampling: a turned grid gives
the same).
"""
import json
import math
import sys
from pathlib import Path


def load_scene(scene_dir):
    scene = json.loads((scene_dir / "scene.json").read_text())
    poses = json.loads((scene_dir / "gt_poses.json").read_text())
    tags = {t["id"]: t["corners"] for t in scene["tags"]["list"]}
    camera = dict(scene["camera"], width=scene["image"]["width"], height=scene["image"]["height"])
    return camera, tags, {p["frame"]: p for p in poses["poses"]}


def in_front(pose, point):
    rot, centre = pose["rotation"], pose["position"]
    d = [point[i] - centre[i] for i in range(3)]
    return sum(rot[i][2] * d[i] for i in range(3)) > 0.05


def in_view(camera, tags, pose):
    """{id: truth corners} of the frame's tags in full view (see the module doc)."""
    out = {}
    for tag_id in pose.get("tags_seen", []):
        world = tags.get(tag_id)
        if world is None or not all(in_front(pose, p) for p in world):
            continue
        truth = [project(camera, pose, p) for p in world]
        inside = all(1 <= x <= camera["width"] - 2 and 1 <= y <= camera["height"] - 2 for x, y in truth)
        side = min(math.dist(truth[i], truth[(i + 1) % 4]) for i in range(4))
        if inside and side >= 8:
            out[tag_id] = truth
    return out


def centre(points):
    return (sum(p[0] for p in points) / 4, sum(p[1] for p in points) / 4)


def recall(camera, tags, poses, dets_path, max_frames=None):
    present = found = wrong = false = 0
    by_side = {}
    for line in open(dets_path):
        record = json.loads(line)
        if max_frames is not None and record["frame"] >= max_frames:
            continue
        pose = poses.get(record["frame"])
        if pose is None:
            continue
        view = in_view(camera, tags, pose)
        seen = set(pose.get("tags_seen", []))
        matched = set()
        for marker in record.get("markers", []):
            c = centre(marker["corners"])
            truth = view.get(marker["id"])
            if truth is not None and marker["id"] not in matched:
                side = sum(math.dist(truth[i], truth[(i + 1) % 4]) for i in range(4)) / 4
                if math.dist(c, centre(truth)) <= side:
                    matched.add(marker["id"])
                    continue
            other = any(
                k != marker["id"]
                and math.dist(c, centre(t)) <= 0.5 * sum(math.dist(t[i], t[(i + 1) % 4]) for i in range(4)) / 4
                for k, t in view.items()
            )
            if other:
                wrong += 1
            elif marker["id"] in seen and marker["id"] not in view:
                pass
            else:
                false += 1
        present += len(view)
        found += len(matched)
        for k, t in view.items():
            side = min(math.dist(t[i], t[(i + 1) % 4]) for i in range(4))
            band = next(b for b in (8, 12, 16, 20, 24, 32, 48, 64, 96, 128, 192, 1e9) if side < b)
            n = by_side.setdefault(band, [0, 0])
            n[0] += 1
            n[1] += k in matched
    return {
        "in_view": present,
        "found": found,
        "recall": found / present if present else None,
        "wrong_ids": wrong,
        "false_positives": false,
        "recall_by_smallest_side_below_px": {str(int(b)) if b < 1e9 else "inf": v for b, v in sorted(by_side.items())},
    }


def project(camera, pose, point):
    """Equidistant fisheye projection of a world point; camera x right, y down, z forward."""
    rot, centre = pose["rotation"], pose["position"]
    d = [point[i] - centre[i] for i in range(3)]
    x, y, z = (sum(rot[i][j] * d[i] for i in range(3)) for j in range(3))
    r = math.hypot(x, y)
    theta = math.atan2(r, z)
    t2 = theta * theta
    k = camera["k"]
    theta_d = theta * (1 + k[0] * t2 + k[1] * t2**2 + k[2] * t2**3 + k[3] * t2**4)
    s = theta_d / r if r > 1e-12 else 1.0
    return camera["fx"] * s * x + camera["cx"], camera["fy"] * s * y + camera["cy"]


def score(camera, tags, poses, dets_path, max_frames=None):
    rows = []
    for line in open(dets_path):
        record = json.loads(line)
        if max_frames is not None and record["frame"] >= max_frames:
            continue
        pose = poses.get(record["frame"])
        if pose is None:
            continue
        for marker in record.get("markers", []):
            world = tags.get(marker["id"])
            if world is None:
                continue
            truth = [project(camera, pose, p) for p in world]
            corners = marker["corners"]
            best = None
            for shift in range(4):
                offsets = [
                    (corners[i][0] - truth[(i + shift) % 4][0], corners[i][1] - truth[(i + shift) % 4][1])
                    for i in range(4)
                ]
                worst = max(math.hypot(*o) for o in offsets)
                if best is None or worst < best[0]:
                    best = (worst, offsets)
            side = min(math.dist(truth[i], truth[(i + 1) % 4]) for i in range(4))
            rows.append((best[0], side, best[1]))
    return rows


def quantile(values, q):
    """Sorted `values` interpolated at (n - 1) q, as `score.py` and `scripts/run_percentiles.py`."""
    position = (len(values) - 1) * q
    low = int(position)
    high = min(low + 1, len(values) - 1)
    return values[low] + (values[high] - values[low]) * (position - low)


def summary(rows):
    errors = sorted(r[0] for r in rows)
    n = len(errors)
    if n == 0:
        return {"scored": 0}
    out = {
        "scored": n,
        "worst_corner_median_px": quantile(errors, 0.5),
        "worst_corner_p95_px": quantile(errors, 0.95),
        "worst_corner_max_px": errors[-1],
        "offset_px": [
            sum(o[0] for r in rows for o in r[2]) / (4 * n),
            sum(o[1] for r in rows for o in r[2]) / (4 * n),
        ],
        "by_side": {},
    }
    for lo, hi in [(0, 30), (30, 60), (60, 120), (120, 240), (240, None)]:
        v = sorted(r[0] for r in rows if r[1] >= lo and (hi is None or r[1] < hi))
        if v:
            out["by_side"][f"{lo}-{hi or ''}"] = {
                "n": len(v),
                "median_px": quantile(v, 0.5),
                "p95_px": quantile(v, 0.95),
            }
    return out


def main(argv):
    json_out = None
    if "--json" in argv:
        i = argv.index("--json")
        json_out = argv[i + 1]
        argv = argv[:i] + argv[i + 2 :]
    max_frames = None
    if "--frames" in argv:
        i = argv.index("--frames")
        max_frames = int(argv[i + 1])
        argv = argv[:i] + argv[i + 2 :]
    if len(argv) < 2:
        sys.exit(__doc__)
    camera, tags, poses = load_scene(Path(argv[0]))
    results = {}
    for dets in argv[1:]:
        s = summary(score(camera, tags, poses, dets, max_frames))
        s["recall"] = recall(camera, tags, poses, dets, max_frames)
        results[dets] = s
        if s["scored"] == 0:
            print(f"{dets}: no detections scored")
            continue
        print(
            f"{dets}: {s['scored']} scored, worst corner median {s['worst_corner_median_px']:.4f} "
            f"p95 {s['worst_corner_p95_px']:.4f} max {s['worst_corner_max_px']:.2f} px, "
            f"mean offset {s['offset_px'][0]:+.4f} {s['offset_px'][1]:+.4f}"
        )
        r = s["recall"]
        print(
            f"  in view {r['in_view']}, found {r['found']} ({100 * (r['recall'] or 0):.2f}%), "
            f"wrong IDs {r['wrong_ids']}, false positives {r['false_positives']}"
        )
        print("  recall by smallest side (below px): " + ", ".join(
            f"{b}: {v[1]}/{v[0]}" for b, v in r["recall_by_smallest_side_below_px"].items()))
        for band, b in s["by_side"].items():
            print(f"  side {band} px: n {b['n']} median {b['median_px']:.4f} p95 {b['p95_px']:.4f}")
    if json_out:
        Path(json_out).write_text(json.dumps(results, indent=1))


if __name__ == "__main__":
    main(sys.argv[1:])
