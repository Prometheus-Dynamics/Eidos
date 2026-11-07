#!/usr/bin/env python3
"""Convert locus-tag-bench subsets (Hugging Face `NoeFontana/locus-tag-bench`, MIT) to raw grey.

    python3 -I prep_locus.py DATASET_DIR OUT_DIR SUBSET [SUBSET...]

DATASET_DIR is a download of the dataset (one directory per subset with `train-*.parquet`
and `rich_truth.json`); it is read only, never copied, and nothing in it is run. Images
are the PNGs in the parquet column `image.bytes` (read with `parquet_min.py`, standard
library only), decoded with OpenCV and made grey with `cvtColor(BGR2GRAY)`.

Truth is `rich_truth.json`'s TAG records. Its corners are in pixel-corner coordinates
(checked: every detector sat at (-0.50, -0.50) px against them on every subset), so
0.5 px is subtracted to give the pixel-centre coordinates `score.py` uses. Tags with
`eval_complete` false (a corner outside the image or its margin) go to `partial`. On the
AprilGrid subsets the truth also leaves out visible tags (only 29 of 50 Brown-Conrady
frames and 2 of 50 Kannala-Brandt frames list all 36), so every board id a frame's truth
does not list goes to `ignore_ids` (`score.py` counts detections of either separately).

Writes `OUT_DIR/SUBSET/frames.raw` and `truth.jsonl` (the shape `export_napa_corpus.py`
writes; scenario = subset).
"""

import argparse
import json
import sys
from pathlib import Path

import cv2
import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import parquet_min  # noqa: E402


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("dataset", type=Path)
    parser.add_argument("out_dir", type=Path)
    parser.add_argument("subsets", nargs="+")
    args = parser.parse_args()
    for subset in args.subsets:
        src = args.dataset / subset
        records = json.load(open(src / "rich_truth.json"))["records"]
        by_image = {}
        for r in records:
            if r["record_type"] == "TAG":
                by_image.setdefault(r["image_id"], []).append(r)
        board_ids = sorted({r["tag_id"] for v in by_image.values() for r in v}) if subset.startswith("aprilgrid") else []
        out = args.out_dir / subset
        out.mkdir(parents=True, exist_ok=True)
        count = 0
        with open(out / "frames.raw", "wb") as raw, open(out / "truth.jsonl", "w") as truth:
            for part in sorted(src.glob("train-*.parquet")):
                table = parquet_min.File(part)
                for image_id, png in zip(table.read("image_id"), table.read("image.bytes")):
                    image_id = image_id.decode()
                    image = cv2.imdecode(np.frombuffer(png, np.uint8), cv2.IMREAD_UNCHANGED)
                    if image.ndim == 3:
                        code = cv2.COLOR_BGRA2GRAY if image.shape[2] == 4 else cv2.COLOR_BGR2GRAY
                        image = cv2.cvtColor(image, code)
                    assert image.dtype == np.uint8, (image_id, image.dtype)
                    raw.write(np.ascontiguousarray(image).tobytes())
                    tags, partial = [], []
                    for r in by_image.get(image_id, []):
                        corners = [[x - 0.5, y - 0.5] for x, y in r["corners"]]
                        c = np.asarray(corners)
                        side = float(np.mean(np.linalg.norm(c - np.roll(c, -1, axis=0), axis=1)))
                        tag = {"id": r["tag_id"], "corners": corners, "side_px": side,
                               "angle_deg": r["angle_of_incidence"], "distance_m": r["distance"]}
                        (tags if r["eval_complete"] else partial).append(tag)
                    listed = {t["id"] for t in tags + partial}
                    row = {"frame": count, "name": image_id, "scenario": subset,
                           "width": image.shape[1], "height": image.shape[0], "details": {},
                           "tags": tags, "partial": partial,
                           "ignore_ids": [i for i in board_ids if i not in listed]}
                    truth.write(json.dumps(row) + "\n")
                    count += 1
        print(f"{subset}: {count} frames, {sum(len(v) for v in by_image.values())} tags")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
