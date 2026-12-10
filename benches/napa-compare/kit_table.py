#!/usr/bin/env python3
"""One markdown table from a run-kit.sh result directory.

    python3 -I kit_table.py OUT FRAMES [--board NAME]

Scores OUT against FRAMES with score.py's rules, then prints a row per (frame set, detector):
AVG and P99 per frame (ms, round 1; the other rounds' AVG beside it), frames per second at
that AVG, recall and false positives against truth, poses solved, and the run's CPU % and
peak RSS from the measure line. Frame sets and their SHA-256 come from FRAMES/<set>/SHA256SUMS.
"""
import re
import subprocess
import sys
import json
import tempfile
from pathlib import Path

LABEL = {
    "eidos_full": "Eidos (full search)", "eidos_tracked": "Eidos (tracked)",
    "eidos_full_pose": "Eidos + pose", "napa": "NAPA v0.6.2 (defaults)",
    "napa_m16": "NAPA v0.6.2 (min_tag_px 16)", "ocv": "OpenCV 5.0.0 ArUco",
    "ocv_pose": "OpenCV 5.0.0 ArUco + solvePnP IPPE_SQUARE", "at_d2": "AprilTag 3.4.5 (decimate 2)",
    "at_d2_pose": "AprilTag 3.4.5 + estimate_tag_pose",
}
ORDER = list(LABEL)


def measure(path):
    text = path.read_text() if path.exists() else ""
    m = re.search(r"measure .*cpu_pct=([0-9.]+) maxrss_kib=([0-9]+)", text)
    poses = re.search(r" poses ([0-9]+)", text)
    return (float(m.group(1)), int(m.group(2))) if m else (None, None), int(poses.group(1)) if poses else None


def main(argv):
    if len(argv) < 2:
        sys.exit(__doc__)
    out, frames = Path(argv[0]), Path(argv[1])
    board = argv[argv.index("--board") + 1] if "--board" in argv else out.name
    with tempfile.TemporaryDirectory() as tmp:
        js = Path(tmp) / "s.json"
        subprocess.run([sys.executable, "-I", str(Path(__file__).with_name("score.py")), str(out), str(frames),
                        "--out", str(js)], check=True, stdout=subprocess.DEVNULL)
        scores = json.loads(js.read_text())
    env = (out / "env.txt").read_text().splitlines() if (out / "env.txt").exists() else []
    print(f"### {board}\n")
    for line in env[:2] + [l for l in env if l.startswith(("governor", "loadavg"))]:
        print(f"    {line}")
    print("\n| frames | detector | AVG ms | P99 ms | fps @AVG | AVG other rounds | recall | FP | poses | CPU % | peak RSS MiB |")
    print("|---|---|---:|---:|---:|---|---:|---:|---:|---:|---:|")
    sets = [n for n in scores if re.fullmatch(r".*-[0-9]+x[0-9]+", n)]
    def pixels(n):
        w, h = n.rsplit("-", 1)[-1].split("x")
        return int(w) * int(h)

    for name in sorted(sets, key=pixels):
        sums = frames / name / "SHA256SUMS"
        sha = sums.read_text().split()[0][:12] if sums.exists() else "?"
        for det in sorted(scores[name], key=lambda d: ORDER.index(d) if d in ORDER else 99):
            e = scores[name][det]
            t = e.get("timing", {})
            avg, p99 = t.get("mean_ms"), t.get("p99_ms")
            others = ", ".join(f"{r} {v['mean_ms']:.3f}" for r, v in sorted(e.get("timing_rounds", {}).items()) if r != "r1")
            tr = e.get("truth", {})
            (cpu, rss), poses = measure(out / name / f"{det}_r1.txt")
            print(f"| {name} ({t.get('frames', '?')} fr, sha {sha}) | {LABEL.get(det, det)} | {avg:.3f} | {p99:.3f} | "
                  f"{1000 / avg:.0f} | {others} | {tr.get('recall', float('nan')):.3f} ({tr.get('found')}/{tr.get('tags')}) | "
                  f"{tr.get('false_positives')} | {poses if poses is not None else '—'} | "
                  f"{cpu if cpu is not None else '?'} | {rss / 1024 if rss else float('nan'):.1f} |")


if __name__ == "__main__":
    main(sys.argv[1:])
