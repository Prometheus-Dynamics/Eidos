#!/usr/bin/env python3
import argparse
import csv
import hashlib
import importlib.util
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
anchor_probe = load_module(
    "probe_mask_anchor_rebuild_variants",
    ROOT / "tools" / "probe_mask_anchor_rebuild_variants.py",
)


def csv_value(value):
    if isinstance(value, float):
        return f"{value:.6f}"
    return value


def mask_png(mask):
    return np.where(mask, 255, 0).astype(np.uint8)


def bgr_gray(gray):
    return cv2.cvtColor(gray, cv2.COLOR_GRAY2BGR)


def strict_quality_score(metrics):
    """Score mask usefulness for downstream detector work.

    The old score is useful, but it still tolerates masks that keep recall by
    making huge connected white regions. This score is intentionally harsher on
    dense noise, tag merges, and giant components while still making missed tag
    coverage the highest-priority failure.
    """
    solid_recall = float(metrics["solid_recall"])
    marker_recall = float(metrics["marker_recall"])
    solid_precision = float(metrics["solid_precision"])
    marker_precision = float(metrics["marker_precision"])
    pixel_ratio = float(metrics["pixel_ratio"])
    row_ratio = float(metrics["row_run_ratio"])
    far_fp_ratio = float(metrics["far_fp_ratio"])
    pure_noise = float(metrics["pure_noise_area_ratio"])
    max_excess = float(metrics["max_component_excess"])
    max_bbox = float(metrics["max_component_bbox_ratio"])
    marker_density = float(metrics["marker_density_ratio"])

    missed = float(metrics["missed_components"])
    weak = float(metrics["weak_components"])
    merged_extra = float(metrics["merged_extra_tags"])
    merged_components = float(metrics["merged_components"])
    slabs = float(metrics["slab_component_count"])
    large_noise = float(metrics["large_noise_components"])
    overlap_large_fp = float(metrics["overlap_large_fp_components"])
    overlap_noisy = float(metrics["overlap_noisy_components"])
    max_overlapped = float(metrics["max_component_overlapped_tags"])

    score = 0.0
    score += solid_recall * 900.0
    score += marker_recall * 260.0
    score += solid_precision * 140.0
    score += marker_precision * 35.0

    # Coverage failures are non-negotiable, but weak components should still be
    # visible in ranking without making white-blob masks look good.
    score -= missed * 950.0
    score -= weak * 260.0
    score -= max(0.0, 0.985 - solid_recall) ** 2 * 26000.0
    score -= max(0.0, 0.970 - marker_recall) ** 2 * 14000.0

    # Connected tags are poisonous for ROI/trace. Penalize extra joined tags
    # harder than ordinary false-positive pixels.
    score -= merged_extra * 260.0
    score -= merged_components * 80.0
    score -= slabs * 650.0
    score -= max(0.0, max_overlapped - 3.0) ** 2 * 55.0

    # Dense noise creates downstream work. Penalize both component count and
    # area, with a nonlinear ramp once the candidate exceeds the solid target.
    score -= large_noise * 95.0
    score -= overlap_large_fp * 160.0
    score -= overlap_noisy * 55.0
    score -= far_fp_ratio * 520.0
    score -= pure_noise * 420.0
    score -= max(0.0, pure_noise - 0.20) ** 2 * 900.0
    score -= max(0.0, pixel_ratio - 1.35) ** 2 * 240.0
    score -= max(0.0, row_ratio - 1.40) ** 2 * 120.0

    # One huge component is usually a board/slab failure even if pixel recall is high.
    score -= max(0.0, max_excess - 1.45) ** 2 * 160.0
    score -= max(0.0, max_bbox - 0.10) ** 2 * 1200.0
    score -= max(0.0, marker_density - 7.0) * 10.0
    return score


def load_existing_mask(mask_dir, label):
    for path in (
        mask_dir / f"{label}_solid.png",
        mask_dir / f"{label}_expected_marker.png",
        mask_dir / f"{label}.png",
    ):
        if path.exists():
            return smc.load_mask(path)
    raise FileNotFoundError(f"no mask found for {label} in {mask_dir}")


def build_current_mode(gray, mode):
    base_mode, options = probe.parse_mode(mode)
    transform = probe.support_clip_wolf_box(base_mode)
    return probe.build_current_best(gray, transform, options)


def build_score_exact(gray, variant):
    for name, candidate in smc.candidate_masks(gray, variant):
        if name == variant:
            return candidate
    raise RuntimeError(f"candidate variant not found: {variant}")


def build_anchor_variant(gray, variant):
    for name, candidate in anchor_probe.variants(gray, direct_only=True, wanted=variant):
        if name == variant:
            return candidate
    raise RuntimeError(f"anchor candidate variant not found: {variant}")


def build_component_variant(gray, variant):
    component_probe = load_module(
        "probe_component_excess_cleanup_for_dual",
        ROOT / "tools" / "probe_component_excess_cleanup.py",
    )
    for name, candidate in component_probe.candidate_variants(gray, wanted=variant):
        if name == variant:
            return candidate
    raise RuntimeError(f"component candidate variant not found: {variant}")


def candidate_builder(spec):
    if spec == "current":
        return spec, lambda gray, label: build_current_mode(gray, DEFAULT_MODE)
    if spec.startswith("mode:"):
        mode = spec.removeprefix("mode:")
        return spec, lambda gray, label: build_current_mode(gray, mode)
    if spec.startswith("exact:"):
        exact = spec.removeprefix("exact:")
        return spec, lambda gray, label: build_score_exact(gray, exact)
    if spec.startswith("anchor:"):
        variant = spec.removeprefix("anchor:")
        return spec, lambda gray, label: build_anchor_variant(gray, variant)
    if spec.startswith("component:"):
        variant = spec.removeprefix("component:")
        return spec, lambda gray, label: build_component_variant(gray, variant)
    if spec.startswith("maskdir:"):
        mask_dir = Path(spec.removeprefix("maskdir:"))
        return spec, lambda gray, label: load_existing_mask(mask_dir, label)
    raise ValueError(f"unknown candidate spec: {spec}")


def summarize(rows):
    def vals(key):
        return [float(row[key]) for row in rows]

    def total(key):
        return sum(vals(key))

    def avg(key):
        values = vals(key)
        return sum(values) / len(values) if values else 0.0

    return {
        "frames": len(rows),
        "strict_score_avg": avg("strict_score"),
        "strict_score_p05": smc.percentile(vals("strict_score"), 0.05),
        "old_score_avg": avg("score"),
        "solid_recall_avg": avg("solid_recall"),
        "solid_recall_p05": smc.percentile(vals("solid_recall"), 0.05),
        "marker_recall_avg": avg("marker_recall"),
        "marker_recall_p05": smc.percentile(vals("marker_recall"), 0.05),
        "solid_precision_avg": avg("solid_precision"),
        "marker_precision_avg": avg("marker_precision"),
        "pixel_ratio_p95": smc.percentile(vals("pixel_ratio"), 0.95),
        "row_run_ratio_p95": smc.percentile(vals("row_run_ratio"), 0.95),
        "far_fp_ratio_p95": smc.percentile(vals("far_fp_ratio"), 0.95),
        "pure_noise_area_ratio_p95": smc.percentile(vals("pure_noise_area_ratio"), 0.95),
        "max_component_excess_p95": smc.percentile(vals("max_component_excess"), 0.95),
        "max_component_bbox_ratio_p95": smc.percentile(vals("max_component_bbox_ratio"), 0.95),
        "missed_components_sum": total("missed_components"),
        "weak_components_sum": total("weak_components"),
        "merged_extra_tags_sum": total("merged_extra_tags"),
        "slab_component_count_sum": total("slab_component_count"),
        "large_noise_components_sum": total("large_noise_components"),
        "overlap_large_fp_components_sum": total("overlap_large_fp_components"),
        "pure_noise_area_sum": total("pure_noise_area"),
        "candidate_pixels_sum": total("candidate_pixels"),
        "candidate_row_runs_sum": total("candidate_row_runs"),
    }


def write_csv(path, rows):
    if not rows:
        return
    path.parent.mkdir(parents=True, exist_ok=True)
    with open(path, "w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(rows[0].keys()))
        writer.writeheader()
        writer.writerows(rows)


def safe_variant_filename(variant):
    safe = variant.replace("/", "_").replace(":", "_").replace("+", "_")
    if len(safe) <= 120:
        return safe
    digest = hashlib.sha1(safe.encode("utf-8")).hexdigest()[:12]
    return f"{safe[:96]}__{digest}"


def label_strip(text, width, height=30):
    out = np.full((height, width, 3), 255, np.uint8)
    cv2.putText(out, text[:180], (8, 21), cv2.FONT_HERSHEY_SIMPLEX, 0.55, (0, 0, 0), 1, cv2.LINE_AA)
    return out


def make_sheet(items, out_path, thumb_w=300, cols=2):
    cells = []
    for item in items:
        gray = item["gray"]
        solid = item["solid"]
        marker = item["marker"]
        candidate = item["candidate"]
        metrics = item["metrics"]
        label = item["label"]
        thumb_h = max(1, int(round(gray.shape[0] * thumb_w / gray.shape[1])))
        panels = [
            ("input", bgr_gray(gray)),
            ("gold solid", bgr_gray(mask_png(solid))),
            ("gold marker", bgr_gray(mask_png(marker))),
            ("candidate", bgr_gray(mask_png(candidate))),
        ]
        row_panels = []
        for name, image in panels:
            resized = cv2.resize(image, (thumb_w, thumb_h), interpolation=cv2.INTER_AREA)
            row_panels.append(np.vstack([label_strip(name, thumb_w), resized]))
        row = np.hstack(row_panels)
        title = (
            f"{label} strict={metrics['strict_score']:.1f} sr={metrics['solid_recall']:.3f} "
            f"mr={metrics['marker_recall']:.3f} sp={metrics['solid_precision']:.3f} "
            f"merge={metrics['merged_extra_tags']} slab={metrics['slab_component_count']} "
            f"noise={metrics['large_noise_components']} pix={metrics['pixel_ratio']:.2f}"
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
    for i in range(0, len(padded), cols):
        row = padded[i : i + cols]
        while len(row) < cols:
            row.append(np.full((cell_h, cell_w, 3), 255, np.uint8))
        rows.append(np.hstack(row))
    out_path.parent.mkdir(parents=True, exist_ok=True)
    cv2.imwrite(str(out_path), np.vstack(rows))


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--images", type=Path, default=ROOT / "testing/aruco16h5_webcam_cases")
    parser.add_argument(
        "--golden-root",
        type=Path,
        default=ROOT / "target/golden_masks_geometry_darkmodules_20260625_234545",
    )
    parser.add_argument("--out-dir", type=Path, required=True)
    parser.add_argument("--candidate", action="append", default=None)
    parser.add_argument("--sheet", action="store_true")
    parser.add_argument("--worst", type=int, default=16)
    args = parser.parse_args()

    args.out_dir.mkdir(parents=True, exist_ok=True)
    summary_rows = []
    candidates = args.candidate or ["current"]
    for spec in candidates:
        variant, build = candidate_builder(spec)
        rows = []
        sheet_items = []
        for manifest_row in smc.read_manifest(args.images):
            label = manifest_row["id"]
            solid_path = args.golden_root / "solid_masks" / f"{label}_solid.png"
            marker_path = args.golden_root / "expected_marker_masks" / f"{label}_expected_marker.png"
            if not solid_path.exists() or not marker_path.exists():
                continue
            gray = smc.load_gray(args.images, manifest_row)
            solid = smc.load_mask(solid_path)
            marker = smc.load_mask(marker_path)
            solid_count, solid_labels, solid_stats = smc.cc(solid)
            candidate = build(gray, label)
            metrics = smc.score_candidate(candidate, solid, marker, solid_labels, solid_stats, solid_count)
            metrics["strict_score"] = strict_quality_score(metrics)
            row = {
                "label": label,
                "variant": variant,
                **{key: csv_value(value) for key, value in metrics.items()},
            }
            rows.append(row)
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

        safe = safe_variant_filename(variant)
        write_csv(args.out_dir / f"{safe}_detail.csv", rows)
        summary = summarize(rows)
        summary_rows.append({"variant": variant, **{key: csv_value(value) for key, value in summary.items()}})
        if args.sheet:
            ordered = sorted(sheet_items, key=lambda item: item["metrics"]["strict_score"])
            make_sheet(ordered, args.out_dir / f"{safe}_all78_sheet.png", cols=3, thumb_w=300)
            make_sheet(ordered[: args.worst], args.out_dir / f"{safe}_worst{args.worst}_sheet.png", cols=2, thumb_w=380)

    summary_rows.sort(key=lambda row: float(row["strict_score_avg"]), reverse=True)
    write_csv(args.out_dir / "summary.csv", summary_rows)
    for row in summary_rows:
        print(
            "{variant} strict {strict_score_avg} p05 {strict_score_p05} "
            "sr {solid_recall_avg} sp {solid_precision_avg} mr {marker_recall_avg} "
            "miss {missed_components_sum} weak {weak_components_sum} merge {merged_extra_tags_sum} "
            "slab {slab_component_count_sum} noise {large_noise_components_sum} "
            "pix95 {pixel_ratio_p95} row95 {row_run_ratio_p95}".format(**row)
        )
    print(args.out_dir)


if __name__ == "__main__":
    main()
