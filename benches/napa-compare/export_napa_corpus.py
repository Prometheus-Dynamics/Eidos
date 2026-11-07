#!/usr/bin/env python3
"""Render NAPA's synthetic benchmark corpus with NAPA's own renderer, to raw grey files.

    python3 -I export_napa_corpus.py NAPA_SRC OUT_DIR [--seed 2468] [--frames 50] [--range-cases 50]
        [--resolutions 640x480,1280x720,1920x1080] [--range-resolution 640x480]

NAPA_SRC is a NAPA checkout (github.com/zwatx/NAPA). Its renderer,
`benchmarks/performance_matrix.py`, is imported from there and called unmodified
(`render_frame`, `render_range_frame`): nothing of it is copied here. With the
defaults this is the corpus of NAPA's published table: 20 scenarios x 50 frames
at 640x480, 1280x720 and 1920x1080 (3,000 frames, seed 2468), and the range
sweep, 18 tag sizes x 50 at 640x480 (900 frames). The 4K groups are the same
renderer at another size, `--resolutions 3840x2160 --range-resolution 3840x2160`:
each frame's seed is (seed, scenario, width, height, index), NAPA's own scheme,
so they are new frames of the same distribution, not upscaled copies.

Writes one directory per group under OUT_DIR, `main-640x480`, `main-1280x720`,
`main-1920x1080` and `range-640x480`, each holding `frames.raw` (headerless
8-bit grey, frames back to back) and `truth.jsonl` (one line per frame: index,
NAPA's frame name, scenario, details, and the tags, black-square corners in
OpenCV order and pixel-centre coordinates, as NAPA's scorer uses them), plus
`SHA256SUMS` over all of them. The renderer depends on numpy and OpenCV
(cv2) builds; the versions used are written to `OUT_DIR/versions.json`.
"""

import argparse
import hashlib
import importlib.util
import json
import sys
from pathlib import Path


def load_renderer(napa_src: Path):
    # NAPA's renderer imports napa_vision (for its detector backend, unused here).
    sys.path.insert(0, str(napa_src / "src"))
    spec = importlib.util.spec_from_file_location(
        "napa_performance_matrix", napa_src / "benchmarks" / "performance_matrix.py"
    )
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


def write_group(out: Path, frames) -> None:
    out.mkdir(parents=True, exist_ok=True)
    with open(out / "frames.raw", "wb") as raw, open(out / "truth.jsonl", "w") as truth:
        for index, frame in enumerate(frames):
            raw.write(frame.image.tobytes())
            truth.write(
                json.dumps(
                    {
                        "frame": index,
                        "name": frame.name,
                        "scenario": frame.scenario,
                        "width": frame.resolution[0],
                        "height": frame.resolution[1],
                        "details": {k: v for k, v in frame.details.items()},
                        "tags": [
                            {"id": tag.tag_id, "corners": tag.corners.tolist(), "side_px": tag.side_px}
                            for tag in frame.tags
                        ],
                    }
                )
                + "\n"
            )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("napa_src", type=Path)
    parser.add_argument("out_dir", type=Path)
    parser.add_argument("--seed", type=int, default=2468)
    parser.add_argument("--frames", type=int, default=50, help="frames per scenario and resolution")
    parser.add_argument("--range-cases", type=int, default=50)
    parser.add_argument("--resolutions", default=None, help="WxH list [NAPA's three sizes]")
    parser.add_argument("--range-resolution", default="640x480")
    args = parser.parse_args()
    size = lambda text: tuple(int(v) for v in text.split("x"))
    pm = load_renderer(args.napa_src.resolve())
    import cv2
    import numpy

    args.out_dir.mkdir(parents=True, exist_ok=True)
    (args.out_dir / "versions.json").write_text(
        json.dumps({"numpy": numpy.__version__, "cv2": cv2.__version__, "seed": args.seed}) + "\n"
    )
    resolutions = [size(r) for r in args.resolutions.split(",")] if args.resolutions else pm.DEFAULT_RESOLUTIONS
    for width, height in resolutions:
        frames = pm.iter_frames(resolutions=((width, height),), frames_per_scenario=args.frames, seed=args.seed)
        write_group(args.out_dir / f"main-{width}x{height}", frames)
        print(f"main {width}x{height} done", flush=True)
    if args.range_cases:
        frames = pm.iter_range_frames(resolution=size(args.range_resolution), cases=args.range_cases, seed=args.seed)
        write_group(args.out_dir / f"range-{args.range_resolution}", frames)
        print("range done", flush=True)
    with open(args.out_dir / "SHA256SUMS", "w") as sums:
        for path in sorted(args.out_dir.glob("*/*")):
            digest = hashlib.sha256(path.read_bytes()).hexdigest()
            sums.write(f"{digest}  {path.relative_to(args.out_dir)}\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
