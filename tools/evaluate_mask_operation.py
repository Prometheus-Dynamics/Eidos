#!/usr/bin/env python3
import argparse
import csv
import importlib.util
import subprocess
from pathlib import Path

import cv2
import numpy as np


ROOT = Path(__file__).resolve().parents[1]
DEFAULT_MODE = "shadowclip_m08_tb20_hicellguard_r12+guard32b3+m8open5+finalopen3"


def load_module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


smc = load_module("score_mask_candidates", ROOT / "tools" / "score_mask_candidates.py")
probe = load_module("probe_current_best_mask", ROOT / "tools" / "probe_current_best_mask.py")


def csv_float(value):
    return f"{float(value):.6f}"


def mask_png(mask):
    return np.where(mask, 255, 0).astype(np.uint8)


def detector_weighted_score(metrics):
    """Pixel score plus strong penalties for work-amplifying masks.

    This is intentionally not a pure visual score. A useful detector mask must
    keep tag coverage, avoid dense unrelated regions, and avoid connecting
    multiple tags into one component.
    """
    score = float(metrics["score"])
    score -= float(metrics["merged_extra_tags"]) * 70.0
    score -= float(metrics["slab_component_count"]) * 140.0
    score -= float(metrics["large_noise_components"]) * 35.0
    score -= float(metrics["overlap_large_fp_components"]) * 40.0
    score -= max(0.0, float(metrics["pure_noise_area_ratio"]) - 0.20) * 220.0
    score -= max(0.0, float(metrics["row_run_ratio"]) - 2.00) * 90.0
    score -= max(0.0, float(metrics["max_component_excess"]) - 1.75) * 95.0
    score -= max(0.0, float(metrics["max_component_bbox_ratio"]) - 0.16) * 260.0
    score -= float(metrics["missed_components"]) * 140.0
    score -= float(metrics["weak_components"]) * 35.0
    return score


def load_existing_mask(mask_dir, label):
    candidates = [
        mask_dir / f"{label}_solid.png",
        mask_dir / f"{label}_expected_marker.png",
        mask_dir / f"{label}.png",
    ]
    for path in candidates:
        if path.exists():
            return smc.load_mask(path)
    raise FileNotFoundError(f"no mask for {label} in {mask_dir}")


def build_candidate(gray, args):
    if args.mask_dir is not None:
        raise RuntimeError("build_candidate should not be used for --mask-dir")
    if args.score_exact:
        for variant, candidate in smc.candidate_masks(gray, args.score_exact):
            if variant == args.score_exact:
                return variant, candidate
        raise RuntimeError(f"score_mask_candidates variant not found: {args.score_exact}")

    mode = args.mode or DEFAULT_MODE
    base_mode, options = probe.parse_mode(mode)
    if args.return_stage:
        options["return_stage"] = args.return_stage
    transform = probe.support_clip_wolf_box(base_mode)
    return mode, probe.build_current_best(gray, transform, options)


def summarize(rows):
    if not rows:
        return {}

    def vals(key):
        return [float(row[key]) for row in rows]

    def total(key):
        return sum(vals(key))

    def avg(key):
        values = vals(key)
        return sum(values) / len(values)

    summary = {
        "frames": len(rows),
        "weighted_score_avg": avg("weighted_score"),
        "pixel_score_avg": avg("score"),
        "solid_recall_avg": avg("solid_recall"),
        "solid_recall_p05": smc.percentile(vals("solid_recall"), 0.05),
        "solid_precision_avg": avg("solid_precision"),
        "marker_recall_avg": avg("marker_recall"),
        "row_run_ratio_p50": smc.percentile(vals("row_run_ratio"), 0.50),
        "row_run_ratio_p95": smc.percentile(vals("row_run_ratio"), 0.95),
        "pixel_ratio_p95": smc.percentile(vals("pixel_ratio"), 0.95),
        "far_fp_ratio_p95": smc.percentile(vals("far_fp_ratio"), 0.95),
        "pure_noise_area_ratio_p95": smc.percentile(vals("pure_noise_area_ratio"), 0.95),
        "max_component_excess_p95": smc.percentile(vals("max_component_excess"), 0.95),
        "max_component_bbox_ratio_p95": smc.percentile(vals("max_component_bbox_ratio"), 0.95),
        "missed_components_sum": total("missed_components"),
        "weak_components_sum": total("weak_components"),
        "merged_extra_tags_sum": total("merged_extra_tags"),
        "large_noise_components_sum": total("large_noise_components"),
        "overlap_large_fp_components_sum": total("overlap_large_fp_components"),
        "slab_component_count_sum": total("slab_component_count"),
        "pure_noise_area_sum": total("pure_noise_area"),
        "candidate_row_runs_sum": total("candidate_row_runs"),
        "candidate_pixels_sum": total("candidate_pixels"),
    }
    return summary


def write_csv(path, rows):
    if not rows:
        return
    path.parent.mkdir(parents=True, exist_ok=True)
    with open(path, "w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(rows[0].keys()))
        writer.writeheader()
        writer.writerows(rows)


def label_strip(text, width, height=30):
    out = np.full((height, width, 3), 255, np.uint8)
    cv2.putText(out, text[:160], (8, 21), cv2.FONT_HERSHEY_SIMPLEX, 0.55, (0, 0, 0), 1, cv2.LINE_AA)
    return out


def bgr_gray(gray):
    return cv2.cvtColor(gray, cv2.COLOR_GRAY2BGR)


def make_sheet(items, out_path, thumb_w=300, cols=2):
    cells = []
    for item in items:
        label = item["label"]
        gray = item["gray"]
        solid = item["solid"]
        marker = item["marker"]
        candidate = item["candidate"]
        metrics = item["metrics"]
        scale = thumb_w / gray.shape[1]
        thumb_h = max(1, int(round(gray.shape[0] * scale)))
        panels = [
            ("input", bgr_gray(gray)),
            ("gold solid", bgr_gray(mask_png(solid))),
            ("gold marker", bgr_gray(mask_png(marker))),
            ("candidate", bgr_gray(mask_png(candidate))),
        ]
        resized = []
        for name, image in panels:
            image = cv2.resize(image, (thumb_w, thumb_h), interpolation=cv2.INTER_AREA)
            resized.append(np.vstack([label_strip(name, thumb_w), image]))
        row = np.hstack(resized)
        title = (
            f"{label} w={metrics['weighted_score']:.1f} sr={metrics['solid_recall']:.3f} "
            f"sp={metrics['solid_precision']:.3f} mr={metrics['marker_recall']:.3f} "
            f"runx={metrics['row_run_ratio']:.2f} miss={metrics['missed_components']} "
            f"merge={metrics['merged_extra_tags']} noise={metrics['large_noise_components']}"
        )
        cells.append(np.vstack([label_strip(title, row.shape[1], 34), row]))
    if not cells:
        return
    cell_w = max(cell.shape[1] for cell in cells)
    cell_h = max(cell.shape[0] for cell in cells)
    padded = []
    for cell in cells:
        canvas = np.full((cell_h, cell_w, 3), 255, np.uint8)
        canvas[: cell.shape[0], : cell.shape[1]] = cell
        padded.append(canvas)
    rows = []
    for idx in range(0, len(padded), cols):
        row = padded[idx : idx + cols]
        while len(row) < cols:
            row.append(np.full((cell_h, cell_w, 3), 255, np.uint8))
        rows.append(np.hstack(row))
    out_path.parent.mkdir(parents=True, exist_ok=True)
    cv2.imwrite(str(out_path), np.vstack(rows))


def read_downstream_detection_total(path):
    summary_path = path / "detection_summary.csv"
    if not summary_path.exists():
        return None
    total = 0
    with open(summary_path, newline="") as f:
        for row in csv.DictReader(f):
            total += int(float(row["total_detections"]))
    return total


def run_downstream(args, mask_out_dir):
    downstream_dir = args.out_dir / "downstream"
    cmd = [
        "cargo",
        "run",
        "-p",
        "eidos-benches",
        "--bin",
        "golden_mask_full_timing",
        "--release",
        "--",
        "--manifest",
        str(args.images / "manifest.csv"),
        "--input-dir",
        str(args.images),
        "--mask-dir",
        str(mask_out_dir),
        "--output-dir",
        str(downstream_dir),
        "--warmup",
        str(args.downstream_warmup),
        "--repeats",
        str(args.downstream_repeats),
    ]
    if args.precompute_external_cc:
        cmd.append("--precompute-external-cc")
    result = subprocess.run(
        cmd,
        cwd=ROOT,
        text=True,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        check=False,
    )
    (args.out_dir / "downstream_command.txt").write_text(" ".join(cmd) + "\n")
    (args.out_dir / "downstream_stdout.txt").write_text(result.stdout)
    if result.returncode != 0:
        raise RuntimeError(
            f"downstream harness failed with {result.returncode}; see {args.out_dir / 'downstream_stdout.txt'}"
        )
    return downstream_dir


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--images", type=Path, default=ROOT / "testing/aruco16h5_webcam_cases")
    parser.add_argument(
        "--golden-root",
        type=Path,
        default=ROOT / "target/golden_masks_geometry_darkmodules_20260625_234545",
    )
    parser.add_argument("--out-dir", type=Path, required=True)
    parser.add_argument("--mode", default=DEFAULT_MODE)
    parser.add_argument("--return-stage", default=None)
    parser.add_argument("--score-exact", default=None)
    parser.add_argument("--mask-dir", type=Path, default=None)
    parser.add_argument("--write-masks", action="store_true")
    parser.add_argument("--sheet", action="store_true")
    parser.add_argument("--run-downstream", action="store_true")
    parser.add_argument("--downstream-warmup", type=int, default=1)
    parser.add_argument("--downstream-repeats", type=int, default=1)
    parser.add_argument("--precompute-external-cc", action="store_true")
    args = parser.parse_args()

    args.out_dir.mkdir(parents=True, exist_ok=True)
    mask_out_dir = args.out_dir / "masks"
    if args.write_masks or args.run_downstream:
        mask_out_dir.mkdir(parents=True, exist_ok=True)

    rows = []
    sheet_items = []
    variant_name = None
    for manifest_row in smc.read_manifest(args.images):
        label = manifest_row["id"]
        solid_path = args.golden_root / "solid_masks" / f"{label}_solid.png"
        marker_path = args.golden_root / "expected_marker_masks" / f"{label}_expected_marker.png"
        if not solid_path.exists() or not marker_path.exists():
            continue
        gray = smc.load_gray(args.images, manifest_row)
        solid = smc.load_mask(solid_path)
        marker = smc.load_mask(marker_path)
        if args.mask_dir is not None:
            variant_name = args.mask_dir.name
            candidate = load_existing_mask(args.mask_dir, label)
        else:
            variant_name, candidate = build_candidate(gray, args)
        solid_count, solid_labels, solid_stats = smc.cc(solid)
        metrics = smc.score_candidate(candidate, solid, marker, solid_labels, solid_stats, solid_count)
        metrics["weighted_score"] = detector_weighted_score(metrics)
        row = {
            "label": label,
            "variant": variant_name,
            **{
                key: csv_float(value) if isinstance(value, float) else value
                for key, value in metrics.items()
            },
        }
        rows.append(row)
        if args.write_masks or args.run_downstream:
            cv2.imwrite(str(mask_out_dir / f"{label}_solid.png"), mask_png(candidate))
        if args.sheet:
            sheet_items.append(
                {
                    "label": label,
                    "gray": gray,
                    "solid": solid,
                    "marker": marker,
                    "candidate": candidate,
                    "metrics": metrics,
                }
            )

    write_csv(args.out_dir / "mask_quality_detail.csv", rows)
    summary = summarize(rows)
    summary_rows = [
        {
            "variant": variant_name or "",
            **{
                key: csv_float(value) if isinstance(value, float) else value
                for key, value in summary.items()
            },
        }
    ]

    downstream_dir = None
    if args.run_downstream:
        downstream_dir = run_downstream(args, mask_out_dir)
        summary_rows[0]["downstream_total_detections"] = read_downstream_detection_total(
            downstream_dir
        )
        summary_rows[0]["downstream_dir"] = str(downstream_dir)

    write_csv(args.out_dir / "mask_quality_summary.csv", summary_rows)
    if args.sheet:
        make_sheet(sheet_items, args.out_dir / "mask_quality_all78_sheet.png")

    print(args.out_dir)
    print(summary_rows[0])


if __name__ == "__main__":
    main()
