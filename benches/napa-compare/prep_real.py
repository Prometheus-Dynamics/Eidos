#!/usr/bin/env python3
"""Convert the real-image set (Hugging Face `wt200999/apriltag-dataset`) to raw grey at fixed sizes.

    python3 -I prep_real.py DATASET_DIR OUT_DIR [--sizes 640x480,1280x720,1920x1080] [--every 10]

DATASET_DIR is a clone of the dataset (`train/*.png` and `train/metadata.jsonl`).
Images are taken in sorted file-name order. Each one is read with OpenCV, made grey
with `cvtColor(BGR2GRAY)` (BT.601, as NAPA's Python wrapper does), and fitted into
each target size with its aspect ratio kept: scaled by `min(W / w, H / h)`
(`INTER_AREA` when shrinking, `INTER_LINEAR` when enlarging), centred, and padded
with grey 128. The labels' corners and centres get the same scale and offset.

The labels are the dataset's own (`metadata.jsonl`: tag36h11 detections with
corners, centre, Hamming distance and decision margin, from a detector the dataset
does not name), not ground truth: they are a reference to agree with.

Writes `OUT_DIR/real-WxH/frames.raw` and `truth.jsonl` per size (the shape
`export_napa_corpus.py` writes, with each tag's `hamming` and the source file), and
with `--every N` also `OUT_DIR/real-sub-WxH/`, every N-th image, for board timing.
"""

import argparse
import json
from pathlib import Path

import cv2
import numpy as np


def fit(gray: np.ndarray, width: int, height: int):
    h, w = gray.shape
    scale = min(width / w, height / h)
    new_w, new_h = max(1, round(w * scale)), max(1, round(h * scale))
    interp = cv2.INTER_AREA if scale < 1 else cv2.INTER_LINEAR
    resized = cv2.resize(gray, (new_w, new_h), interpolation=interp)
    out = np.full((height, width), 128, np.uint8)
    ox, oy = (width - new_w) // 2, (height - new_h) // 2
    out[oy : oy + new_h, ox : ox + new_w] = resized
    # Pixel-centre coordinates: a source pixel centre x maps to (x + 0.5) * sx - 0.5 + ox.
    sx, sy = new_w / w, new_h / h
    return out, (sx, sy, ox, oy)


def map_point(p, t):
    sx, sy, ox, oy = t
    return [(p[0] + 0.5) * sx - 0.5 + ox, (p[1] + 0.5) * sy - 0.5 + oy]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("dataset", type=Path)
    parser.add_argument("out_dir", type=Path)
    parser.add_argument("--sizes", default="640x480,1280x720,1920x1080")
    parser.add_argument("--every", type=int, default=10)
    args = parser.parse_args()
    sizes = [tuple(int(v) for v in s.split("x")) for s in args.sizes.split(",")]
    labels = {}
    with open(args.dataset / "train" / "metadata.jsonl") as meta:
        for line in meta:
            row = json.loads(line)
            labels.setdefault(Path(row["file_name"]).name, row)
    files = sorted(p for p in (args.dataset / "train").glob("*.png"))
    groups = []
    for width, height in sizes:
        for sub in (False, True) if args.every > 1 else (False,):
            name = f"real-{'sub-' if sub else ''}{width}x{height}"
            out = args.out_dir / name
            out.mkdir(parents=True, exist_ok=True)
            groups.append(
                (width, height, sub, open(out / "frames.raw", "wb"), open(out / "truth.jsonl", "w"), [0])
            )
    skipped = 0
    for index, path in enumerate(files):
        row = labels.get(path.name)
        image = cv2.imread(str(path), cv2.IMREAD_COLOR)
        if row is None or image is None:
            skipped += 1
            continue
        gray = cv2.cvtColor(image, cv2.COLOR_BGR2GRAY)
        fitted = {}
        for width, height, sub, raw, truth, count in groups:
            if sub and index % args.every:
                continue
            if (width, height) not in fitted:
                fitted[(width, height)] = fit(gray, width, height)
            frame, t = fitted[(width, height)]
            raw.write(frame.tobytes())
            tags = []
            for det in row["detections"]:
                corners = [map_point(p, t) for p in det["corners"]]
                c = np.asarray(corners)
                side = float(np.mean(np.linalg.norm(c - np.roll(c, -1, axis=0), axis=1)))
                tags.append({"id": det["tag_id"], "corners": corners, "side_px": side, "hamming": det["hamming"]})
            truth.write(
                json.dumps(
                    {
                        "frame": count[0],
                        "name": path.name,
                        "scenario": "real",
                        "width": width,
                        "height": height,
                        "details": {"source_size": [gray.shape[1], gray.shape[0]], "scale": t[0]},
                        "tags": tags,
                    }
                )
                + "\n"
            )
            count[0] += 1
    for *_, raw, truth, count in groups:
        raw.close()
        truth.close()
    print(f"images {len(files)} skipped {skipped} frames per full group {groups[0][5][0]}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
