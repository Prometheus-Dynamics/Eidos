#!/usr/bin/env python3
"""Companion apples-to-apples OpenCV benchmark runner for `vision_benchmark_catalog`.

Runs OpenCV (`cv2.aruco.ArucoDetector` DICT_APRILTAG_36h11, IPPE-Square pose,
`cv2.StereoSGBM`, and `cv2.StereoBM`) on the EXACT same PNG frames exported by:

    vision_benchmark_catalog --dump-frames DIR --json eidos.json

Measures identical metrics:
  - FPS (`1000.0 / avg_ms`)
  - Latency: AVG / P50 / P90 / P99 / MAX (ms) (never min)
  - Peak RSS (`VmHWM` MiB from `/proc/self/status`) and current `VmRSS` (MiB)
  - Process CPU utilization (%) (`resource.getrusage` user+sys / wall * 100)

And emits both JSON and side-by-side Eidos vs OpenCV Markdown comparison tables.
"""

from __future__ import annotations

import argparse
import json
import math
import os
import platform
import resource
import sys
import time
from pathlib import Path
from typing import Any

import cv2
import numpy as np


def read_proc_mem() -> tuple[float, float]:
    hwm_mib = 0.0
    rss_mib = 0.0
    try:
        with open("/proc/self/status", "r", encoding="utf-8") as fh:
            for line in fh:
                if line.startswith("VmHWM:"):
                    hwm_mib = int(line.split()[1]) / 1024.0
                elif line.startswith("VmRSS:"):
                    rss_mib = int(line.split()[1]) / 1024.0
    except OSError:
        pass
    return hwm_mib, rss_mib


def cpu_seconds() -> float:
    ru = resource.getrusage(resource.RUSAGE_SELF)
    return float(ru.ru_utime + ru.ru_stime)


def summarize(
    suite: str,
    variant: str,
    width: int,
    height: int,
    threads: int,
    tags: int,
    samples_ms: list[float],
    wall_s: float,
    cpu_s: float,
    note: str,
) -> dict[str, Any]:
    s = sorted(samples_ms)
    n = max(len(s), 1)
    avg_ms = sum(s) / n

    def pct(p: float) -> float:
        idx = min(max(int(math.ceil(p * n)) - 1, 0), n - 1)
        return s[idx]

    p50_ms = pct(0.50)
    p90_ms = pct(0.90)
    p99_ms = pct(0.99)
    max_ms = s[-1]
    fps = 1000.0 / avg_ms if avg_ms > 0.0 else 0.0
    cpu_pct = (cpu_s / wall_s) * 100.0 if wall_s > 1e-6 else 0.0
    peak_rss_mib, rss_mib = read_proc_mem()
    return {
        "engine": f"OpenCV {cv2.__version__}",
        "suite": suite,
        "variant": variant,
        "resolution": f"{width}x{height}",
        "width": width,
        "height": height,
        "threads": threads,
        "tags": tags,
        "frames": len(samples_ms),
        "fps": round(fps, 2),
        "avg_ms": round(avg_ms, 3),
        "p50_ms": round(p50_ms, 3),
        "p90_ms": round(p90_ms, 3),
        "p99_ms": round(p99_ms, 3),
        "max_ms": round(max_ms, 3),
        "cpu_pct": round(cpu_pct, 1),
        "rss_mib": round(rss_mib, 1),
        "peak_rss_mib": round(peak_rss_mib, 1),
        "note": note,
    }


def make_aruco_detector() -> cv2.aruco.ArucoDetector:
    dictionary = cv2.aruco.getPredefinedDictionary(cv2.aruco.DICT_APRILTAG_36h11)
    params = cv2.aruco.DetectorParameters()
    params.cornerRefinementMethod = cv2.aruco.CORNER_REFINE_SUBPIX
    return cv2.aruco.ArucoDetector(dictionary, params)


def bench_tags(
    frames_dir: Path,
    seq: dict[str, Any],
    threads_list: list[int],
) -> list[dict[str, Any]]:
    w = int(seq["width"])
    h = int(seq["height"])
    tags = int(seq["tags"])
    warmup = int(seq.get("warmup", 4))
    tag_size = float(seq["tag_size_m"])
    half = tag_size * 0.5
    obj_pts = np.array(
        [
            [-half, half, 0.0],
            [half, half, 0.0],
            [half, -half, 0.0],
            [-half, -half, 0.0],
        ],
        dtype=np.float64,
    )
    cam_mat = np.array(
        [
            [float(seq["fx"]), 0.0, float(seq["cx"])],
            [0.0, float(seq["fy"]), float(seq["cy"])],
            [0.0, 0.0, 1.0],
        ],
        dtype=np.float64,
    )
    dist = np.zeros((4, 1), dtype=np.float64)

    imgs = [
        cv2.imread(str(frames_dir / rel), cv2.IMREAD_GRAYSCALE)
        for rel in seq["frames"]
    ]
    if any(im is None for im in imgs):
        raise RuntimeError(f"failed to load one or more frames in {frames_dir}")

    detector = make_aruco_detector()
    out: list[dict[str, Any]] = []

    for threads in threads_list:
        cv2.setNumThreads(threads)

        # 1. AprilTag 36h11 detection only
        for i in range(min(warmup, len(imgs))):
            detector.detectMarkers(imgs[i])
        samples_ms: list[float] = []
        total_det = 0
        c0 = cpu_seconds()
        w0 = time.perf_counter()
        for im in imgs:
            t0 = time.perf_counter()
            corners, ids, _ = detector.detectMarkers(im)
            samples_ms.append((time.perf_counter() - t0) * 1e3)
            if ids is not None:
                total_det += len(ids)
        wall_s = time.perf_counter() - w0
        cpu_s = max(cpu_seconds() - c0, 0.0)
        mean_det = total_det / max(len(imgs), 1)
        out.append(
            summarize(
                "apriltag_full",
                f"OpenCV ArUco 36h11 ({threads}T)",
                w,
                h,
                threads,
                tags,
                samples_ms,
                wall_s,
                cpu_s,
                f"{mean_det:.1f}/{tags} tags/f",
            )
        )

        # 2. AprilTag 36h11 + IPPE_SQUARE 6-DOF pose
        samples_pose_ms: list[float] = []
        solved_frames = 0
        c0 = cpu_seconds()
        w0 = time.perf_counter()
        for im in imgs:
            t0 = time.perf_counter()
            corners, ids, _ = detector.detectMarkers(im)
            solved_any = False
            if ids is not None:
                for c in corners:
                    ok, _, _ = cv2.solvePnP(
                        obj_pts,
                        c.reshape(4, 2).astype(np.float64),
                        cam_mat,
                        dist,
                        flags=cv2.SOLVEPNP_IPPE_SQUARE,
                    )
                    if ok:
                        solved_any = True
            samples_pose_ms.append((time.perf_counter() - t0) * 1e3)
            if solved_any:
                solved_frames += 1
        wall_s = time.perf_counter() - w0
        cpu_s = max(cpu_seconds() - c0, 0.0)
        lock_pct = (solved_frames / max(len(imgs), 1)) * 100.0
        out.append(
            summarize(
                "apriltag_pose",
                f"OpenCV ArUco + IPPE Pose ({threads}T)",
                w,
                h,
                threads,
                tags,
                samples_pose_ms,
                wall_s,
                cpu_s,
                f"{lock_pct:.0f}% pose lock",
            )
        )
    return out


def bench_stereo(frames_dir: Path, pair: dict[str, Any]) -> list[dict[str, Any]]:
    w = int(pair["width"])
    h = int(pair["height"])
    num_disp = int(pair.get("num_disparities", 64))
    sgbm_bs = int(pair.get("sgbm_block_size", 5))
    bm_bs = int(pair.get("bm_block_size", 9))
    frames = int(pair.get("frames", 32))
    warmup = int(pair.get("warmup", 4))

    left = cv2.imread(str(frames_dir / pair["left"]), cv2.IMREAD_GRAYSCALE)
    right = cv2.imread(str(frames_dir / pair["right"]), cv2.IMREAD_GRAYSCALE)
    if left is None or right is None:
        raise RuntimeError(f"failed to load stereo pair {pair}")

    cv2.setNumThreads(1)
    out: list[dict[str, Any]] = []

    # StereoSGBM
    sgbm = cv2.StereoSGBM_create(
        minDisparity=0,
        numDisparities=num_disp,
        blockSize=sgbm_bs,
        P1=8 * sgbm_bs * sgbm_bs,
        P2=32 * sgbm_bs * sgbm_bs,
    )
    for _ in range(warmup):
        sgbm.compute(left, right)
    samples_ms: list[float] = []
    last_disp = None
    c0 = cpu_seconds()
    w0 = time.perf_counter()
    for _ in range(frames):
        t0 = time.perf_counter()
        last_disp = sgbm.compute(left, right)
        samples_ms.append((time.perf_counter() - t0) * 1e3)
    wall_s = time.perf_counter() - w0
    cpu_s = max(cpu_seconds() - c0, 0.0)
    valid_pct = float(np.count_nonzero(last_disp > 0)) / max(last_disp.size, 1) * 100.0
    out.append(
        summarize(
            "stereo",
            f"OpenCV StereoSGBM ({num_disp} disp, b={sgbm_bs})",
            w,
            h,
            1,
            0,
            samples_ms,
            wall_s,
            cpu_s,
            f"{valid_pct:.0f}% valid disp",
        )
    )

    # StereoBM
    bm = cv2.StereoBM_create(numDisparities=num_disp, blockSize=bm_bs)
    for _ in range(warmup):
        bm.compute(left, right)
    samples_ms = []
    c0 = cpu_seconds()
    w0 = time.perf_counter()
    for _ in range(frames):
        t0 = time.perf_counter()
        last_disp = bm.compute(left, right)
        samples_ms.append((time.perf_counter() - t0) * 1e3)
    wall_s = time.perf_counter() - w0
    cpu_s = max(cpu_seconds() - c0, 0.0)
    valid_pct = float(np.count_nonzero(last_disp > 0)) / max(last_disp.size, 1) * 100.0
    out.append(
        summarize(
            "stereo",
            f"OpenCV StereoBM ({num_disp} disp, b={bm_bs})",
            w,
            h,
            1,
            0,
            samples_ms,
            wall_s,
            cpu_s,
            f"{valid_pct:.0f}% valid disp",
        )
    )
    return out


def render_comparison_markdown(
    cv_records: list[dict[str, Any]],
    eidos_records: list[dict[str, Any]] | None,
) -> str:
    lines: list[str] = []
    lines.append(f"# OpenCV {cv2.__version__} Companion Vision Benchmark\n")
    lines.append(f"- **Platform**: `{platform.machine()}` / `{platform.system()}`")
    lines.append("- **Latency**: AVG / P50 / P90 / P99 / MAX (ms)\n")
    lines.append(
        "| Suite | Benchmark | Resolution | Threads | Tags | FPS | AVG ms | P50 ms | P90 ms | P99 ms | MAX ms | CPU % | Peak RSS MiB | Note |"
    )
    lines.append(
        "|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|"
    )
    for r in cv_records:
        lines.append(
            f"| `{r['suite']}` | {r['variant']} | `{r['resolution']}` | {r['threads']} | {r['tags']} "
            f"| {r['fps']:.1f} | {r['avg_ms']:.2f} | {r['p50_ms']:.2f} | {r['p90_ms']:.2f} "
            f"| {r['p99_ms']:.2f} | {r['max_ms']:.2f} | {r['cpu_pct']:.0f}% | {r['peak_rss_mib']:.1f} | {r['note']} |"
        )

    if eidos_records:
        lines.append("\n## Side-by-Side Eidos vs OpenCV (Same Frames & Hardware)\n")
        lines.append(
            "| Suite | Resolution | Threads | Eidos AVG ms (FPS) | Eidos Tracked AVG ms (FPS) | OpenCV AVG ms (FPS) | Eidos Full vs OpenCV | Eidos Tracked vs OpenCV |"
        )
        lines.append("|---|---|---:|---:|---:|---:|---:|---:|")

        def find_rec(
            recs: list[dict[str, Any]],
            suite: str,
            res: str,
            threads: int,
            variant_sub: str = "",
        ) -> dict[str, Any] | None:
            for r in recs:
                if (
                    r["suite"] == suite
                    and r["resolution"] == res
                    and int(r["threads"]) == threads
                    and variant_sub in r["variant"]
                ):
                    return r
            return None

        seen_tag_keys: list[tuple[str, int]] = []
        for r in cv_records:
            if r["suite"] == "apriltag_full":
                key = (r["resolution"], int(r["threads"]))
                if key not in seen_tag_keys:
                    seen_tag_keys.append(key)

        for res, thr in seen_tag_keys:
            cv_r = find_rec(cv_records, "apriltag_full", res, thr)
            ei_full = find_rec(eidos_records, "apriltag_full", res, thr)
            ei_trk = find_rec(eidos_records, "apriltag_tracked", res, thr)
            if cv_r and ei_full:
                sp_full = cv_r["avg_ms"] / max(ei_full["avg_ms"], 1e-6)
                trk_cell = (
                    f"{ei_trk['avg_ms']:.2f} ms ({ei_trk['fps']:.1f})"
                    if ei_trk
                    else "—"
                )
                sp_trk = (
                    f"**{cv_r['avg_ms'] / max(ei_trk['avg_ms'], 1e-6):.2f}x**"
                    if ei_trk
                    else "—"
                )
                lines.append(
                    f"| AprilTag 36h11 | `{res}` | {thr} "
                    f"| {ei_full['avg_ms']:.2f} ms ({ei_full['fps']:.1f}) "
                    f"| {trk_cell} "
                    f"| {cv_r['avg_ms']:.2f} ms ({cv_r['fps']:.1f}) "
                    f"| **{sp_full:.2f}x** | {sp_trk} |"
                )

        # Stereo SGBM & BM comparison
        for algo_label, ei_sub, cv_sub in [
            ("Stereo SGBM", "SGBM", "SGBM"),
            ("Stereo BM", "Stereo BM", "StereoBM"),
        ]:
            for cv_r in cv_records:
                if cv_r["suite"] == "stereo" and cv_sub in cv_r["variant"]:
                    ei_r = find_rec(
                        eidos_records, "stereo", cv_r["resolution"], 1, ei_sub
                    )
                    if ei_r:
                        sp = cv_r["avg_ms"] / max(ei_r["avg_ms"], 1e-6)
                        lines.append(
                            f"| {algo_label} | `{cv_r['resolution']}` | 1 "
                            f"| {ei_r['avg_ms']:.2f} ms ({ei_r['fps']:.1f}) "
                            f"| — "
                            f"| {cv_r['avg_ms']:.2f} ms ({cv_r['fps']:.1f}) "
                            f"| **{sp:.2f}x** | — |"
                        )

    return "\n".join(lines) + "\n"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--frames-dir",
        required=True,
        help="Directory created by `vision_benchmark_catalog --dump-frames`",
    )
    parser.add_argument(
        "--eidos-json",
        default=None,
        help="Optional Eidos JSON report to build side-by-side comparison tables",
    )
    parser.add_argument(
        "--threads",
        default="1,4",
        help="Comma-separated OpenCV thread counts (default: 1,4)",
    )
    parser.add_argument("--json", default=None, help="Optional output JSON path")
    parser.add_argument(
        "--markdown", default=None, help="Optional output Markdown path"
    )
    args = parser.parse_args()

    frames_dir = Path(args.frames_dir)
    manifest = json.loads((frames_dir / "manifest.json").read_text(encoding="utf-8"))
    threads_list = [int(t) for t in args.threads.split(",") if t.strip()]

    cv_records: list[dict[str, Any]] = []
    for seq in manifest.get("tag_sequences", []):
        print(
            f"[opencv] tags={seq['tags']} {seq['width']}x{seq['height']}...",
            file=sys.stderr,
        )
        cv_records.extend(bench_tags(frames_dir, seq, threads_list))

    for pair in manifest.get("stereo_pairs", []):
        print(
            f"[opencv] stereo {pair['width']}x{pair['height']}...",
            file=sys.stderr,
        )
        cv_records.extend(bench_stereo(frames_dir, pair))

    eidos_records = None
    if args.eidos_json:
        eidos_doc = json.loads(Path(args.eidos_json).read_text(encoding="utf-8"))
        eidos_records = eidos_doc.get("records", [])

    md = render_comparison_markdown(cv_records, eidos_records)
    print(md)

    if args.markdown:
        Path(args.markdown).write_text(md, encoding="utf-8")
    if args.json:
        doc = {
            "schema": "eidos-vision-benchmark-opencv/1",
            "opencv_version": cv2.__version__,
            "arch": platform.machine(),
            "os": platform.system(),
            "records": cv_records,
        }
        Path(args.json).write_text(json.dumps(doc, indent=2), encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
