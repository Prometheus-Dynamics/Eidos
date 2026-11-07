#!/usr/bin/env python3
"""Convert FlyingArUco v2's base set (zenodo.org/records/14053985, CC BY 4.0; MS COCO backgrounds) to raw grey.

    python3 -I prep_flyingaruco.py DATASET_DIR OUT_DIR [--corner-shift DX]

DATASET_DIR is the extracted `flyingarucov2/` directory (`<coco id>.jpg` plus `<coco id>.json`
with `markers: [{id, corners, rot}]`); it is read only, never copied, and nothing in it is run.
Images are taken in sorted name order, decoded with OpenCV and made grey with
`cvtColor(BGR2GRAY)`. Every image of one size goes to one group, `OUT_DIR/flyingaruco-WxH/`
(`frames.raw`, `truth.jsonl` in `export_napa_corpus.py`'s shape, scenario `flyingaruco`).

The markers are the ArUco library's ARUCO_MIP_36h12 dictionary (250 markers, 6x6 bits):
checked by decoding the truth quads, where no OpenCV DICT_* matched. The truth corners run
anticlockwise in image coordinates (`score.py` takes the best of the 8 corner orders).
`--corner-shift` is added to every truth corner. The default, -0.25 px, is measured: against
the raw truth, Eidos and OpenCV (both pixel-centre) sat at (-0.25, -0.25) px, on all 2500
frames (docs/napa-comparison.md, "FlyingArUco v2").
A tag with a corner outside the image goes to `partial`. The untagged squares in the images
are distractors, so a detection there is a real false positive.
"""

import argparse
import json
from pathlib import Path

import cv2
import numpy as np


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("dataset", type=Path)
    parser.add_argument("out_dir", type=Path)
    parser.add_argument("--corner-shift", type=float, default=-0.25)
    args = parser.parse_args()
    groups = {}
    skipped = 0
    for label in sorted(args.dataset.glob("*.json")):
        image = cv2.imread(str(label.with_suffix(".jpg")), cv2.IMREAD_COLOR)
        if image is None:
            skipped += 1
            continue
        grey = cv2.cvtColor(image, cv2.COLOR_BGR2GRAY)
        h, w = grey.shape
        if (w, h) not in groups:
            out = args.out_dir / f"flyingaruco-{w}x{h}"
            out.mkdir(parents=True, exist_ok=True)
            groups[(w, h)] = [open(out / "frames.raw", "wb"), open(out / "truth.jsonl", "w"), 0]
        raw, truth, count = groups[(w, h)]
        raw.write(grey.tobytes())
        tags, partial = [], []
        for m in json.load(open(label))["markers"]:
            corners = [[x + args.corner_shift, y + args.corner_shift] for x, y in m["corners"]]
            c = np.asarray(corners)
            side = float(np.mean(np.linalg.norm(c - np.roll(c, -1, axis=0), axis=1)))
            inside = all(-0.5 <= x <= w - 0.5 and -0.5 <= y <= h - 0.5 for x, y in corners)
            (tags if inside else partial).append({"id": m["id"], "corners": corners, "side_px": side})
        row = {"frame": count, "name": label.stem, "scenario": "flyingaruco", "width": w, "height": h,
               "details": {}, "tags": tags, "partial": partial}
        truth.write(json.dumps(row) + "\n")
        groups[(w, h)][2] += 1
    for (w, h), (raw, truth, count) in sorted(groups.items()):
        raw.close()
        truth.close()
        print(f"flyingaruco-{w}x{h}: {count} frames")
    print(f"skipped {skipped}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
