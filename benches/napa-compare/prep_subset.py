#!/usr/bin/env python3
"""A board-sized subset of a NAPA corpus group, keeping its scenario mix.

    python3 -I prep_subset.py SRC_DIR OUT_DIR PER_SCENARIO [--halve]

SRC_DIR holds `frames.raw` and `truth.jsonl` (`export_napa_corpus.py`). The subset takes the
first PER_SCENARIO frames of every scenario, in file order, and writes OUT_DIR/frames.raw,
OUT_DIR/truth.jsonl (frames renumbered from 0, each with its source frame as `src_frame`) and
OUT_DIR/SHA256SUMS. `--halve` also halves the frames (mean of each 2x2 block) and the truth
corners (pixel-centre coordinates: x' = (x + 0.5) / 2 - 0.5), for the 320x240 rows.
"""
import hashlib
import json
import sys
from collections import defaultdict
from pathlib import Path


def main(argv):
    if len(argv) < 3:
        sys.exit(__doc__)
    src, out, per = Path(argv[0]), Path(argv[1]), int(argv[2])
    halve = "--halve" in argv[3:]
    rows = [json.loads(line) for line in (src / "truth.jsonl").open()]
    taken, picks = defaultdict(int), []
    for row in rows:
        if taken[row["scenario"]] < per:
            taken[row["scenario"]] += 1
            picks.append(row)
    w, h = rows[0]["width"], rows[0]["height"]
    fb = w * h
    out.mkdir(parents=True, exist_ok=True)
    with (src / "frames.raw").open("rb") as raw, (out / "frames.raw").open("wb") as dst, (
        out / "truth.jsonl"
    ).open("w") as truth:
        for i, row in enumerate(picks):
            raw.seek(row["frame"] * fb)
            px = raw.read(fb)
            if len(px) != fb:
                sys.exit(f"short frame {row['frame']}")
            tags = row["tags"]
            if halve:
                hw, hh = w // 2, h // 2
                half = bytearray(hw * hh)
                for y in range(hh):
                    a, b = 2 * y * w, (2 * y + 1) * w
                    for x in range(hw):
                        s = px[a + 2 * x] + px[a + 2 * x + 1] + px[b + 2 * x] + px[b + 2 * x + 1]
                        half[y * hw + x] = (s + 2) // 4
                px = bytes(half)
                tags = [
                    dict(t, corners=[[(cx + 0.5) / 2 - 0.5, (cy + 0.5) / 2 - 0.5] for cx, cy in t["corners"]],
                         side_px=t["side_px"] / 2)
                    for t in tags
                ]
            dst.write(px)
            rec = dict(row, frame=i, src_frame=row["frame"], tags=tags)
            if halve:
                rec.update(width=w // 2, height=h // 2)
            truth.write(json.dumps(rec) + "\n")
    sums = [f"{hashlib.sha256((out / n).read_bytes()).hexdigest()}  {n}" for n in ("frames.raw", "truth.jsonl")]
    (out / "SHA256SUMS").write_text("\n".join(sums) + "\n")
    print(f"{len(picks)} frames, {sum(len(r['tags']) for r in picks)} tags -> {out}")


if __name__ == "__main__":
    main(sys.argv[1:])
