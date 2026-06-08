#!/usr/bin/env python3
import csv
import math
import sys
from dataclasses import dataclass
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage

sys.path.insert(0, str(Path(__file__).resolve().parent))
import fastedge_roi_overlay_artifacts as fo  # noqa: E402
import roi_quality_experiment as rq  # noqa: E402


ROOT = Path("testing/detector_registry/mask_oracle_suite_20260605")
RAW = Path("testing/aruco16h5_webcam_cases")
OUT = ROOT / "fastedge_roi_region_experiment_opt28_20260607"
FRAME_DIR = OUT / "frames"
FASTEDGE = rq.MaskVariant("fastedge_t32_r1_thr6_rng12", 32, 1, 6, 12)
TILE = 8


@dataclass(frozen=True)
class Variant:
    name: str
    kind: str
    pad: int = 0
    support_min: int = 0
    conn8: bool = False
    min_tiles: int = 1
    max_area_tiles: int = 0
    max_span_tiles: int = 0
    valley_frac: float = 0.0
    gap_tiles: int = 0
    window_sizes: tuple[int, ...] = ()
    density_min: float = 0.0
    score_min: float = 0.0
    nms_iou: float = 0.0
    max_rois: int = 0
    pixel_dilate: int = 0
    pixel_close: int = 0
    min_area_px: int = 0
    min_side_px: int = 0
    max_box_area_px: int = 0
    clear_border: bool = False
    min_fill: float = 0.0
    max_aspect: float = 0.0
    max_border_frame_ratio: float = 0.0
    contain_ratio: float = 0.0
    contain_parent_max_frame_ratio: float = 1.0
    contain_parent_child_area_ratio: float = 0.0
    merge_overlap_ratio: float = 0.0
    merge_max_frame_ratio: float = 1.0
    post_merge_gap: int = 0
    post_merge_max_frame_ratio: float = 1.0
    drop_large_frame_ratio: float = 0.0
    drop_large_min_children: int = 0
    post_expand: int = 0
    replace_large_frame_ratio: float = 0.0
    replace_large_min_children: int = 0
    replace_large_child_overlap: float = 0.85
    replace_source: str = ""
    replace_pixel_close: int = 0
    replace_pixel_dilate: int = 0
    replace_min_area_px: int = 0
    replace_min_side_px: int = 0
    replace_pad: int = 0
    replace_merge_gap: int = 0
    replace_merge_max_frame_ratio: float = 1.0
    prune_tiny_area_px: int = 0
    prune_tiny_side_px: int = 0
    prune_tiny_min_mask_pixels: int = 0
    dynamic_expand_frac: float = 0.0
    dynamic_expand_min: int = 0
    dynamic_expand_max: int = 0
    dynamic_expand_max_frame_ratio: float = 1.0
    dynamic_expand_result_max_frame_ratio: float = 1.0
    dynamic_expand_min_area_px: int = 0
    dynamic_expand_min_mask_pixels: int = 0
    dynamic_expand_min_fill: float = 0.0
    dynamic_expand_max_aspect: float = 0.0
    edge_snap_margin: int = 0


VARIANTS = [
    Variant("rowrun_d1_current", "rowrun_d1"),
    Variant("rowrun_d0_seed", "rowrun_d0"),
    Variant("cc_seed_c4_pad8", "cc_seed", pad=8),
    Variant("cc_seed_c4_pad16", "cc_seed", pad=16),
    Variant("cc_seed_c4_pad24", "cc_seed", pad=24),
    Variant("cc_seed_c8_pad16", "cc_seed", pad=16, conn8=True),
    Variant("cc_cross1_c4_pad8", "cc_cross", pad=8),
    Variant("cc_cross1_c4_pad16", "cc_cross", pad=16),
    Variant("cc_cross1_c8_pad16", "cc_cross", pad=16, conn8=True),
    Variant("cc_square1_c4_pad0", "cc_square", pad=0),
    Variant("cc_square1_c4_pad8", "cc_square", pad=8),
    Variant("cc_square1_c8_pad8", "cc_square", pad=8, conn8=True),
    Variant("cc_cond_full_s1_c4_pad8", "cc_cond_full", pad=8, support_min=1),
    Variant("cc_cond_full_s2_c4_pad8", "cc_cond_full", pad=8, support_min=2),
    Variant("cc_cond_full_s4_c4_pad8", "cc_cond_full", pad=8, support_min=4),
    Variant("cc_cond_full_s8_c4_pad8", "cc_cond_full", pad=8, support_min=8),
    Variant("cc_cond_full_s12_c4_pad8", "cc_cond_full", pad=8, support_min=12),
    Variant("cc_cond_full_s4_c4_pad16", "cc_cond_full", pad=16, support_min=4),
    Variant("cc_cond_full_s8_c4_pad16", "cc_cond_full", pad=16, support_min=8),
    Variant("cc_cond_cross_s1_c4_pad8", "cc_cond_cross", pad=8, support_min=1),
    Variant("cc_cond_cross_s4_c4_pad8", "cc_cond_cross", pad=8, support_min=4),
    Variant("cc_cond_cross_s8_c4_pad8", "cc_cond_cross", pad=8, support_min=8),
    Variant("cc_count_ge1_c4_pad8", "cc_count", pad=8, support_min=1),
    Variant("cc_count_ge4_c4_pad8", "cc_count", pad=8, support_min=4),
    Variant("cc_count_ge8_c4_pad8", "cc_count", pad=8, support_min=8),
    Variant("cc_count_ge16_c4_pad8", "cc_count", pad=8, support_min=16),
    Variant("runmerge_d1_s12_a96_gap0_pad8", "runmerge_d1", pad=8, max_span_tiles=12, max_area_tiles=96),
    Variant("runmerge_d1_s16_a160_gap0_pad8", "runmerge_d1", pad=8, max_span_tiles=16, max_area_tiles=160),
    Variant("runmerge_seed_s12_a96_gap0_pad8", "runmerge_seed", pad=8, max_span_tiles=12, max_area_tiles=96),
    Variant("runmerge_count16_s12_a96_gap0_pad8", "runmerge_count", pad=8, support_min=16, max_span_tiles=12, max_area_tiles=96),
    Variant("runmerge_count16_s16_a160_gap0_pad8", "runmerge_count", pad=8, support_min=16, max_span_tiles=16, max_area_tiles=160),
    Variant("split_seed_s16_a144_v025_pad8", "split_seed", pad=8, max_span_tiles=16, max_area_tiles=144, valley_frac=0.25),
    Variant("split_seed_s20_a220_v030_pad8", "split_seed", pad=8, max_span_tiles=20, max_area_tiles=220, valley_frac=0.30),
    Variant("split_d1_s16_a144_v025_pad8", "split_d1", pad=8, max_span_tiles=16, max_area_tiles=144, valley_frac=0.25),
    Variant("split_count16_s16_a144_v025_pad8", "split_count", pad=8, support_min=16, max_span_tiles=16, max_area_tiles=144, valley_frac=0.25),
    Variant("split_count16_s20_a220_v030_pad8", "split_count", pad=8, support_min=16, max_span_tiles=20, max_area_tiles=220, valley_frac=0.30),
    Variant(
        "peak_counts_d18_s4-36_nms25_pad4_top260",
        "peak_counts",
        pad=4,
        window_sizes=(4, 5, 6, 8, 10, 12, 16, 22, 28, 36),
        density_min=18.0,
        score_min=320.0,
        nms_iou=0.25,
        max_rois=260,
    ),
    Variant(
        "peak_counts_d22_s4-36_nms25_pad4_top220",
        "peak_counts",
        pad=4,
        window_sizes=(4, 5, 6, 8, 10, 12, 16, 22, 28, 36),
        density_min=22.0,
        score_min=380.0,
        nms_iou=0.25,
        max_rois=220,
    ),
    Variant(
        "peak_counts_d18_s4-28_nms15_pad6_top320",
        "peak_counts",
        pad=6,
        window_sizes=(4, 5, 6, 8, 10, 12, 16, 22, 28),
        density_min=18.0,
        score_min=320.0,
        nms_iou=0.15,
        max_rois=320,
    ),
    Variant("pixel_raw_d3_pad6_a24_s4", "pixel_raw", pad=6, pixel_dilate=3, min_area_px=24, min_side_px=4),
    Variant("pixel_raw_d5_pad4_a48_s6", "pixel_raw", pad=4, pixel_dilate=5, min_area_px=48, min_side_px=6),
    Variant("pixel_raw_d7_pad2_a80_s8", "pixel_raw", pad=2, pixel_dilate=7, min_area_px=80, min_side_px=8),
    Variant("pixel_raw_close3_d3_pad4_a48_s6", "pixel_raw", pad=4, pixel_close=3, pixel_dilate=3, min_area_px=48, min_side_px=6),
    Variant(
        "pixel_raw_close3_d3_pad4_a48_s6_contain85_p20_expand2",
        "pixel_raw",
        pad=4,
        pixel_close=3,
        pixel_dilate=3,
        min_area_px=48,
        min_side_px=6,
        contain_ratio=0.85,
        contain_parent_max_frame_ratio=0.20,
        post_expand=2,
    ),
    Variant(
        "pixel_raw_close3_d3_pad4_a48_s6_contain85_p20_r6",
        "pixel_raw",
        pad=4,
        pixel_close=3,
        pixel_dilate=3,
        min_area_px=48,
        min_side_px=6,
        contain_ratio=0.85,
        contain_parent_max_frame_ratio=0.20,
        contain_parent_child_area_ratio=6.0,
    ),
    Variant(
        "pixel_raw_close3_d3_pad4_a48_s6_contain90_p35_r8",
        "pixel_raw",
        pad=4,
        pixel_close=3,
        pixel_dilate=3,
        min_area_px=48,
        min_side_px=6,
        contain_ratio=0.90,
        contain_parent_max_frame_ratio=0.35,
        contain_parent_child_area_ratio=8.0,
    ),
    Variant(
        "pixel_raw_close3_d3_pad4_a48_s6_contain92_p20_r4",
        "pixel_raw",
        pad=4,
        pixel_close=3,
        pixel_dilate=3,
        min_area_px=48,
        min_side_px=6,
        contain_ratio=0.92,
        contain_parent_max_frame_ratio=0.20,
        contain_parent_child_area_ratio=4.0,
    ),
    Variant(
        "pixel_raw_close3_d3_pad4_a48_s6_contain90_p35_expand2",
        "pixel_raw",
        pad=4,
        pixel_close=3,
        pixel_dilate=3,
        min_area_px=48,
        min_side_px=6,
        contain_ratio=0.90,
        contain_parent_max_frame_ratio=0.35,
        post_expand=2,
    ),
    Variant(
        "pixel_raw_close3_d3_pad4_a48_s6_merge70_contain85_p25_expand2",
        "pixel_raw",
        pad=4,
        pixel_close=3,
        pixel_dilate=3,
        min_area_px=48,
        min_side_px=6,
        merge_overlap_ratio=0.70,
        merge_max_frame_ratio=0.25,
        contain_ratio=0.85,
        contain_parent_max_frame_ratio=0.25,
        post_expand=2,
    ),
    Variant(
        "pixel_raw_close3_d3_pad4_a48_s6_drop40c4_contain85_p25_expand2",
        "pixel_raw",
        pad=4,
        pixel_close=3,
        pixel_dilate=3,
        min_area_px=48,
        min_side_px=6,
        drop_large_frame_ratio=0.40,
        drop_large_min_children=4,
        contain_ratio=0.85,
        contain_parent_max_frame_ratio=0.25,
        post_expand=2,
    ),
    Variant(
        "pixel_raw_close3_d3_pad4_a48_s6_drop60c6_contain85_p35_expand2",
        "pixel_raw",
        pad=4,
        pixel_close=3,
        pixel_dilate=3,
        min_area_px=48,
        min_side_px=6,
        drop_large_frame_ratio=0.60,
        drop_large_min_children=6,
        contain_ratio=0.85,
        contain_parent_max_frame_ratio=0.35,
        post_expand=2,
    ),
    Variant(
        "pixel_raw_close3_d3_pad4_a48_s6_drop40c4_merge70_contain85_p25_expand2",
        "pixel_raw",
        pad=4,
        pixel_close=3,
        pixel_dilate=3,
        min_area_px=48,
        min_side_px=6,
        drop_large_frame_ratio=0.40,
        drop_large_min_children=4,
        merge_overlap_ratio=0.70,
        merge_max_frame_ratio=0.25,
        contain_ratio=0.85,
        contain_parent_max_frame_ratio=0.25,
        post_expand=2,
    ),
    Variant(
        "hybrid_pixel_split16_drop40c4_contain85_p25_expand2",
        "pixel_split_count",
        pad=4,
        pixel_close=3,
        pixel_dilate=3,
        min_area_px=48,
        min_side_px=6,
        support_min=16,
        max_span_tiles=20,
        max_area_tiles=220,
        valley_frac=0.30,
        drop_large_frame_ratio=0.40,
        drop_large_min_children=4,
        contain_ratio=0.85,
        contain_parent_max_frame_ratio=0.25,
        post_expand=2,
    ),
    Variant(
        "hybrid_pixel_split16_drop22c4_gap8_prune512_contain85_p25_expand2",
        "pixel_split_count",
        pad=4,
        pixel_close=3,
        pixel_dilate=3,
        min_area_px=48,
        min_side_px=6,
        support_min=16,
        max_span_tiles=20,
        max_area_tiles=220,
        valley_frac=0.30,
        drop_large_frame_ratio=0.22,
        drop_large_min_children=4,
        contain_ratio=0.85,
        contain_parent_max_frame_ratio=0.25,
        prune_tiny_area_px=512,
        prune_tiny_min_mask_pixels=1_000_000_000,
        post_expand=2,
        post_merge_gap=8,
        post_merge_max_frame_ratio=0.12,
    ),
    Variant(
        "hybrid_pixel_split16_drop22c4_gap16_prune512_contain85_p25_expand2",
        "pixel_split_count",
        pad=4,
        pixel_close=3,
        pixel_dilate=3,
        min_area_px=48,
        min_side_px=6,
        support_min=16,
        max_span_tiles=20,
        max_area_tiles=220,
        valley_frac=0.30,
        drop_large_frame_ratio=0.22,
        drop_large_min_children=4,
        contain_ratio=0.85,
        contain_parent_max_frame_ratio=0.25,
        prune_tiny_area_px=512,
        prune_tiny_min_mask_pixels=1_000_000_000,
        post_expand=2,
        post_merge_gap=16,
        post_merge_max_frame_ratio=0.12,
    ),
    Variant(
        "hybrid_split16_drop40_dyn35-24-64_snap48",
        "pixel_split_count",
        pad=4,
        pixel_close=3,
        pixel_dilate=3,
        min_area_px=48,
        min_side_px=6,
        support_min=16,
        max_span_tiles=20,
        max_area_tiles=220,
        valley_frac=0.30,
        drop_large_frame_ratio=0.40,
        drop_large_min_children=4,
        contain_ratio=0.85,
        contain_parent_max_frame_ratio=0.25,
        dynamic_expand_frac=0.35,
        dynamic_expand_min=24,
        dynamic_expand_max=64,
        dynamic_expand_max_frame_ratio=0.18,
        edge_snap_margin=48,
        post_expand=2,
    ),
    Variant(
        "hybrid_split16_drop40_dyn35-24-64_snap48_cap30",
        "pixel_split_count",
        pad=4,
        pixel_close=3,
        pixel_dilate=3,
        min_area_px=48,
        min_side_px=6,
        support_min=16,
        max_span_tiles=20,
        max_area_tiles=220,
        valley_frac=0.30,
        drop_large_frame_ratio=0.40,
        drop_large_min_children=4,
        contain_ratio=0.85,
        contain_parent_max_frame_ratio=0.25,
        dynamic_expand_frac=0.35,
        dynamic_expand_min=24,
        dynamic_expand_max=64,
        dynamic_expand_max_frame_ratio=0.18,
        dynamic_expand_result_max_frame_ratio=0.30,
        edge_snap_margin=48,
        post_expand=2,
    ),
    Variant(
        "hybrid_split16_drop40_dyn50-32-96_snap64",
        "pixel_split_count",
        pad=4,
        pixel_close=3,
        pixel_dilate=3,
        min_area_px=48,
        min_side_px=6,
        support_min=16,
        max_span_tiles=20,
        max_area_tiles=220,
        valley_frac=0.30,
        drop_large_frame_ratio=0.40,
        drop_large_min_children=4,
        contain_ratio=0.85,
        contain_parent_max_frame_ratio=0.25,
        dynamic_expand_frac=0.50,
        dynamic_expand_min=32,
        dynamic_expand_max=96,
        dynamic_expand_max_frame_ratio=0.18,
        edge_snap_margin=64,
        post_expand=2,
    ),
    Variant(
        "hybrid_split16_drop40_dyn60-32-112_snap64_cap35",
        "pixel_split_count",
        pad=4,
        pixel_close=3,
        pixel_dilate=3,
        min_area_px=48,
        min_side_px=6,
        support_min=16,
        max_span_tiles=20,
        max_area_tiles=220,
        valley_frac=0.30,
        drop_large_frame_ratio=0.40,
        drop_large_min_children=4,
        contain_ratio=0.85,
        contain_parent_max_frame_ratio=0.25,
        dynamic_expand_frac=0.60,
        dynamic_expand_min=32,
        dynamic_expand_max=112,
        dynamic_expand_max_frame_ratio=0.18,
        dynamic_expand_result_max_frame_ratio=0.35,
        edge_snap_margin=64,
        post_expand=2,
    ),
    Variant(
        "hybrid_split16_drop40_tagdyn50_cap35",
        "pixel_split_count",
        pad=4,
        pixel_close=3,
        pixel_dilate=3,
        min_area_px=48,
        min_side_px=6,
        support_min=16,
        max_span_tiles=20,
        max_area_tiles=220,
        valley_frac=0.30,
        drop_large_frame_ratio=0.40,
        drop_large_min_children=4,
        contain_ratio=0.85,
        contain_parent_max_frame_ratio=0.25,
        dynamic_expand_frac=0.50,
        dynamic_expand_min=32,
        dynamic_expand_max=96,
        dynamic_expand_max_frame_ratio=0.18,
        dynamic_expand_result_max_frame_ratio=0.35,
        dynamic_expand_min_area_px=3000,
        dynamic_expand_min_mask_pixels=1000,
        dynamic_expand_min_fill=0.12,
        dynamic_expand_max_aspect=2.0,
        edge_snap_margin=64,
        post_expand=2,
    ),
    Variant(
        "hybrid_split16_drop40_tagdyn60_cap35",
        "pixel_split_count",
        pad=4,
        pixel_close=3,
        pixel_dilate=3,
        min_area_px=48,
        min_side_px=6,
        support_min=16,
        max_span_tiles=20,
        max_area_tiles=220,
        valley_frac=0.30,
        drop_large_frame_ratio=0.40,
        drop_large_min_children=4,
        contain_ratio=0.85,
        contain_parent_max_frame_ratio=0.25,
        dynamic_expand_frac=0.60,
        dynamic_expand_min=32,
        dynamic_expand_max=112,
        dynamic_expand_max_frame_ratio=0.18,
        dynamic_expand_result_max_frame_ratio=0.35,
        dynamic_expand_min_area_px=3000,
        dynamic_expand_min_mask_pixels=1000,
        dynamic_expand_min_fill=0.12,
        dynamic_expand_max_aspect=2.0,
        edge_snap_margin=64,
        post_expand=2,
    ),
    Variant(
        "hybrid_split16_drop40_tagdyn75_cap35",
        "pixel_split_count",
        pad=4,
        pixel_close=3,
        pixel_dilate=3,
        min_area_px=48,
        min_side_px=6,
        support_min=16,
        max_span_tiles=20,
        max_area_tiles=220,
        valley_frac=0.30,
        drop_large_frame_ratio=0.40,
        drop_large_min_children=4,
        contain_ratio=0.85,
        contain_parent_max_frame_ratio=0.25,
        dynamic_expand_frac=0.75,
        dynamic_expand_min=40,
        dynamic_expand_max=128,
        dynamic_expand_max_frame_ratio=0.18,
        dynamic_expand_result_max_frame_ratio=0.35,
        dynamic_expand_min_area_px=3000,
        dynamic_expand_min_mask_pixels=1000,
        dynamic_expand_min_fill=0.12,
        dynamic_expand_max_aspect=2.0,
        edge_snap_margin=80,
        post_expand=2,
    ),
    Variant(
        "hybrid_split16_drop40_dyn75-40-128_snap80",
        "pixel_split_count",
        pad=4,
        pixel_close=3,
        pixel_dilate=3,
        min_area_px=48,
        min_side_px=6,
        support_min=16,
        max_span_tiles=20,
        max_area_tiles=220,
        valley_frac=0.30,
        drop_large_frame_ratio=0.40,
        drop_large_min_children=4,
        contain_ratio=0.85,
        contain_parent_max_frame_ratio=0.25,
        dynamic_expand_frac=0.75,
        dynamic_expand_min=40,
        dynamic_expand_max=128,
        dynamic_expand_max_frame_ratio=0.16,
        edge_snap_margin=80,
        post_expand=2,
    ),
    Variant(
        "hybrid_pixel_split16_drop60c6_contain85_p35_expand2",
        "pixel_split_count",
        pad=4,
        pixel_close=3,
        pixel_dilate=3,
        min_area_px=48,
        min_side_px=6,
        support_min=16,
        max_span_tiles=20,
        max_area_tiles=220,
        valley_frac=0.30,
        drop_large_frame_ratio=0.60,
        drop_large_min_children=6,
        contain_ratio=0.85,
        contain_parent_max_frame_ratio=0.35,
        post_expand=2,
    ),
    Variant(
        "hybrid_pixel_split16_contain85_p25_expand2",
        "pixel_split_count",
        pad=4,
        pixel_close=3,
        pixel_dilate=3,
        min_area_px=48,
        min_side_px=6,
        support_min=16,
        max_span_tiles=20,
        max_area_tiles=220,
        valley_frac=0.30,
        contain_ratio=0.85,
        contain_parent_max_frame_ratio=0.25,
        post_expand=2,
    ),
    Variant(
        "replace_light_c1d1_g12_large35_contain85_prune96",
        "pixel_replace_large",
        pad=4,
        pixel_close=3,
        pixel_dilate=3,
        min_area_px=48,
        min_side_px=6,
        replace_large_frame_ratio=0.35,
        replace_large_min_children=3,
        replace_source="light_pixel",
        replace_pixel_close=1,
        replace_pixel_dilate=1,
        replace_min_area_px=20,
        replace_min_side_px=3,
        replace_pad=6,
        replace_merge_gap=12,
        replace_merge_max_frame_ratio=0.18,
        contain_ratio=0.85,
        contain_parent_max_frame_ratio=0.25,
        prune_tiny_area_px=96,
        prune_tiny_side_px=7,
        prune_tiny_min_mask_pixels=18,
        post_expand=2,
    ),
    Variant(
        "replace_light_c1d2_g16_large35_contain85_prune128",
        "pixel_replace_large",
        pad=4,
        pixel_close=3,
        pixel_dilate=3,
        min_area_px=48,
        min_side_px=6,
        replace_large_frame_ratio=0.35,
        replace_large_min_children=3,
        replace_source="light_pixel",
        replace_pixel_close=1,
        replace_pixel_dilate=2,
        replace_min_area_px=24,
        replace_min_side_px=4,
        replace_pad=6,
        replace_merge_gap=16,
        replace_merge_max_frame_ratio=0.20,
        contain_ratio=0.85,
        contain_parent_max_frame_ratio=0.28,
        prune_tiny_area_px=128,
        prune_tiny_side_px=8,
        prune_tiny_min_mask_pixels=22,
        post_expand=2,
    ),
    Variant(
        "replace_light_d2_g20_large40_contain85_prune160",
        "pixel_replace_large",
        pad=4,
        pixel_close=3,
        pixel_dilate=3,
        min_area_px=48,
        min_side_px=6,
        replace_large_frame_ratio=0.40,
        replace_large_min_children=3,
        replace_source="light_pixel",
        replace_pixel_dilate=2,
        replace_min_area_px=28,
        replace_min_side_px=4,
        replace_pad=8,
        replace_merge_gap=20,
        replace_merge_max_frame_ratio=0.24,
        contain_ratio=0.85,
        contain_parent_max_frame_ratio=0.30,
        prune_tiny_area_px=160,
        prune_tiny_side_px=8,
        prune_tiny_min_mask_pixels=24,
        post_expand=2,
    ),
    Variant(
        "replace_split8_large35_contain85_prune96",
        "pixel_replace_large",
        pad=4,
        pixel_close=3,
        pixel_dilate=3,
        min_area_px=48,
        min_side_px=6,
        replace_large_frame_ratio=0.35,
        replace_large_min_children=3,
        replace_source="split_count",
        support_min=8,
        max_span_tiles=18,
        max_area_tiles=180,
        valley_frac=0.25,
        contain_ratio=0.85,
        contain_parent_max_frame_ratio=0.25,
        prune_tiny_area_px=96,
        prune_tiny_side_px=7,
        prune_tiny_min_mask_pixels=18,
        post_expand=2,
    ),
    Variant(
        "replace_light_split8_large35_contain85_prune128",
        "pixel_replace_large",
        pad=4,
        pixel_close=3,
        pixel_dilate=3,
        min_area_px=48,
        min_side_px=6,
        replace_large_frame_ratio=0.35,
        replace_large_min_children=3,
        replace_source="light_plus_split",
        support_min=8,
        max_span_tiles=18,
        max_area_tiles=180,
        valley_frac=0.25,
        replace_pixel_close=1,
        replace_pixel_dilate=1,
        replace_min_area_px=20,
        replace_min_side_px=3,
        replace_pad=6,
        replace_merge_gap=12,
        replace_merge_max_frame_ratio=0.18,
        contain_ratio=0.85,
        contain_parent_max_frame_ratio=0.25,
        prune_tiny_area_px=128,
        prune_tiny_side_px=8,
        prune_tiny_min_mask_pixels=22,
        post_expand=2,
    ),
    Variant(
        "pixel_raw_close3_d3_pad4_a48_s6_border02",
        "pixel_raw",
        pad=4,
        pixel_close=3,
        pixel_dilate=3,
        min_area_px=48,
        min_side_px=6,
        max_border_frame_ratio=0.02,
    ),
    Variant(
        "pixel_raw_close3_d3_pad4_a48_s6_border05",
        "pixel_raw",
        pad=4,
        pixel_close=3,
        pixel_dilate=3,
        min_area_px=48,
        min_side_px=6,
        max_border_frame_ratio=0.05,
    ),
    Variant(
        "pixel_raw_close3_d3_pad4_a48_s6_clearborder",
        "pixel_raw",
        pad=4,
        pixel_close=3,
        pixel_dilate=3,
        min_area_px=48,
        min_side_px=6,
        clear_border=True,
    ),
    Variant(
        "pixel_raw_close3_d3_pad4_a48_s6_border02_fill20_aspect5",
        "pixel_raw",
        pad=4,
        pixel_close=3,
        pixel_dilate=3,
        min_area_px=48,
        min_side_px=6,
        max_border_frame_ratio=0.02,
        min_fill=0.20,
        max_aspect=5.0,
    ),
    Variant("pixel_raw_close5_d3_pad4_a64_s8", "pixel_raw", pad=4, pixel_close=5, pixel_dilate=3, min_area_px=64, min_side_px=8),
    Variant(
        "pixel_raw_close3_d5_pad2_a80_s8_max80k",
        "pixel_raw",
        pad=2,
        pixel_close=3,
        pixel_dilate=5,
        min_area_px=80,
        min_side_px=8,
        max_box_area_px=80_000,
    ),
]


def row_run_boxes(active: np.ndarray, width: int, height: int) -> list[tuple[int, int, int, int]]:
    rows, cols = active.shape
    boxes = []
    for ty in range(rows):
        tx = 0
        while tx < cols:
            while tx < cols and not active[ty, tx]:
                tx += 1
            if tx >= cols:
                break
            start = tx
            while tx < cols and active[ty, tx]:
                tx += 1
            boxes.append((start * TILE, ty * TILE, min(tx * TILE, width), min((ty + 1) * TILE, height)))
    return boxes


def clamp_box(
    box: tuple[int, int, int, int],
    width: int,
    height: int,
    pad: int,
) -> tuple[int, int, int, int] | None:
    x0, y0, x1, y1 = box
    x0 = max(0, x0 - pad)
    y0 = max(0, y0 - pad)
    x1 = min(width, x1 + pad)
    y1 = min(height, y1 + pad)
    if x1 <= x0 or y1 <= y0:
        return None
    return x0, y0, x1, y1


def split_long_run(
    start: int,
    end: int,
    row_counts: np.ndarray,
    max_span: int,
) -> list[tuple[int, int]]:
    if max_span <= 0 or end - start <= max_span:
        return [(start, end)]
    chunks = []
    left = start
    min_part = max(3, min(6, max_span // 2))
    while end - left > max_span:
        ideal = left + max_span
        lo = max(left + min_part, ideal - 4)
        hi = min(end - min_part, ideal + 4)
        if lo >= hi:
            cut = ideal
        else:
            cut = lo + int(np.argmin(row_counts[lo:hi]))
        chunks.append((left, cut))
        left = cut
    if end > left:
        chunks.append((left, end))
    return chunks


def capped_run_boxes(
    active: np.ndarray,
    counts: np.ndarray,
    width: int,
    height: int,
    pad: int,
    max_span_tiles: int,
    max_area_tiles: int,
    gap_tiles: int,
) -> list[tuple[int, int, int, int]]:
    rows, cols = active.shape
    open_boxes: list[list[int]] = []
    finished: list[list[int]] = []
    for ty in range(rows):
        runs: list[tuple[int, int]] = []
        tx = 0
        while tx < cols:
            while tx < cols and not active[ty, tx]:
                tx += 1
            if tx >= cols:
                break
            start = tx
            while tx < cols and active[ty, tx]:
                tx += 1
            runs.extend(split_long_run(start, tx, counts[ty], max_span_tiles))

        touched = [False] * len(open_boxes)
        next_open: list[list[int]] = []
        for run_start, run_end in runs:
            best_index = -1
            best_overlap = -1
            for index, box in enumerate(open_boxes):
                if touched[index] or box[3] != ty:
                    continue
                overlap = min(run_end, box[2] + gap_tiles) - max(run_start, box[0] - gap_tiles)
                if overlap <= 0:
                    continue
                nx0 = min(box[0], run_start)
                nx1 = max(box[2], run_end)
                ny0 = box[1]
                ny1 = ty + 1
                span_ok = (
                    max_span_tiles <= 0
                    or (nx1 - nx0 <= max_span_tiles and ny1 - ny0 <= max_span_tiles)
                )
                area_ok = max_area_tiles <= 0 or (nx1 - nx0) * (ny1 - ny0) <= max_area_tiles
                if span_ok and area_ok and overlap > best_overlap:
                    best_index = index
                    best_overlap = overlap
            if best_index >= 0:
                box = open_boxes[best_index]
                touched[best_index] = True
                box[0] = min(box[0], run_start)
                box[2] = max(box[2], run_end)
                box[3] = ty + 1
                next_open.append(box)
            else:
                next_open.append([run_start, ty, run_end, ty + 1])
        for index, box in enumerate(open_boxes):
            if not touched[index]:
                finished.append(box)
        open_boxes = next_open
    finished.extend(open_boxes)

    boxes = []
    for tx0, ty0, tx1, ty1 in finished:
        box = clamp_box((tx0 * TILE, ty0 * TILE, tx1 * TILE, ty1 * TILE), width, height, pad)
        if box is not None:
            boxes.append(box)
    return boxes


def dilate(seed: np.ndarray, mode: str, counts: np.ndarray | None = None, support_min: int = 0) -> np.ndarray:
    if mode == "none":
        return seed.copy()
    structure = (
        np.array([[0, 1, 0], [1, 1, 1], [0, 1, 0]], dtype=bool)
        if "cross" in mode
        else np.ones((3, 3), dtype=bool)
    )
    active = ndimage.binary_dilation(seed, structure=structure, iterations=1)
    if mode.startswith("cond"):
        if counts is None:
            raise ValueError("conditional dilation needs counts")
        active &= seed | (counts >= support_min)
    return active


def component_boxes(
    active: np.ndarray,
    width: int,
    height: int,
    pad: int,
    conn8: bool,
    min_tiles: int,
) -> list[tuple[int, int, int, int]]:
    structure = np.ones((3, 3), dtype=np.uint8) if conn8 else np.array(
        [[0, 1, 0], [1, 1, 1], [0, 1, 0]], dtype=np.uint8
    )
    labels, n = ndimage.label(active, structure=structure)
    boxes = []
    for label in range(1, n + 1):
        ys, xs = np.nonzero(labels == label)
        if ys.size < min_tiles:
            continue
        x0 = max(0, int(xs.min()) * TILE - pad)
        y0 = max(0, int(ys.min()) * TILE - pad)
        x1 = min(width, (int(xs.max()) + 1) * TILE + pad)
        y1 = min(height, (int(ys.max()) + 1) * TILE + pad)
        if x1 > x0 and y1 > y0:
            boxes.append((x0, y0, x1, y1))
    return boxes


def projection_split_boxes(
    active: np.ndarray,
    counts: np.ndarray,
    width: int,
    height: int,
    pad: int,
    support_conn8: bool,
    min_tiles: int,
    max_span_tiles: int,
    max_area_tiles: int,
    valley_frac: float,
) -> list[tuple[int, int, int, int]]:
    structure = np.ones((3, 3), dtype=np.uint8) if support_conn8 else np.array(
        [[0, 1, 0], [1, 1, 1], [0, 1, 0]], dtype=np.uint8
    )
    labels, n = ndimage.label(active, structure=structure)
    out: list[tuple[int, int, int, int]] = []

    def best_split(values: np.ndarray, min_part: int) -> tuple[int, float] | None:
        if values.size < min_part * 2 + 1:
            return None
        inner = values[min_part:-min_part]
        mean = float(values.mean())
        if mean <= 0.0 or inner.size == 0:
            return None
        offset = int(np.argmin(inner)) + min_part
        ratio = float(values[offset]) / mean
        if ratio <= valley_frac:
            return offset, ratio
        return None

    def recurse(x0: int, y0: int, x1: int, y1: int, depth: int = 0) -> None:
        sub_active = active[y0:y1, x0:x1]
        if int(sub_active.sum()) < min_tiles:
            return
        tw = x1 - x0
        th = y1 - y0
        too_big = (
            (max_span_tiles > 0 and (tw > max_span_tiles or th > max_span_tiles))
            or (max_area_tiles > 0 and tw * th > max_area_tiles)
        )
        if not too_big or depth >= 8:
            box = clamp_box((x0 * TILE, y0 * TILE, x1 * TILE, y1 * TILE), width, height, pad)
            if box is not None:
                out.append(box)
            return

        sub_counts = counts[y0:y1, x0:x1].astype(np.uint32)
        col_split = best_split(sub_counts.sum(axis=0), max(3, min(6, tw // 4)))
        row_split = best_split(sub_counts.sum(axis=1), max(3, min(6, th // 4)))
        split_axis = ""
        split_at = -1
        if col_split and row_split:
            split_axis, split_at = ("x", col_split[0]) if col_split[1] <= row_split[1] else ("y", row_split[0])
        elif col_split:
            split_axis, split_at = "x", col_split[0]
        elif row_split:
            split_axis, split_at = "y", row_split[0]

        if split_axis == "x":
            recurse(x0, y0, x0 + split_at, y1, depth + 1)
            recurse(x0 + split_at, y0, x1, y1, depth + 1)
        elif split_axis == "y":
            recurse(x0, y0, x1, y0 + split_at, depth + 1)
            recurse(x0, y0 + split_at, x1, y1, depth + 1)
        else:
            box = clamp_box((x0 * TILE, y0 * TILE, x1 * TILE, y1 * TILE), width, height, pad)
            if box is not None:
                out.append(box)

    for label in range(1, n + 1):
        ys, xs = np.nonzero(labels == label)
        if ys.size < min_tiles:
            continue
        recurse(int(xs.min()), int(ys.min()), int(xs.max()) + 1, int(ys.max()) + 1)
    return out


def integral_sum(grid: np.ndarray, size: int) -> np.ndarray:
    summed = np.pad(grid.astype(np.uint32), ((1, 0), (1, 0)), mode="constant").cumsum(0).cumsum(1)
    return summed[size:, size:] - summed[:-size, size:] - summed[size:, :-size] + summed[:-size, :-size]


def box_iou(a: tuple[int, int, int, int], b: tuple[int, int, int, int]) -> float:
    inter = intersection_area(a, b)
    if inter <= 0:
        return 0.0
    union = box_area(a) + box_area(b) - inter
    return inter / union if union else 0.0


def nms_boxes(
    candidates: list[tuple[float, tuple[int, int, int, int]]],
    nms_iou: float,
    max_rois: int,
) -> list[tuple[int, int, int, int]]:
    selected: list[tuple[int, int, int, int]] = []
    for _, box in sorted(candidates, key=lambda item: item[0], reverse=True):
        area = box_area(box)
        keep = True
        for chosen in selected:
            inter = intersection_area(box, chosen)
            if nms_iou > 0.0 and box_iou(box, chosen) >= nms_iou:
                keep = False
                break
            if inter >= int(0.90 * min(area, box_area(chosen))):
                keep = False
                break
        if keep:
            selected.append(box)
            if max_rois > 0 and len(selected) >= max_rois:
                break
    return selected


def union_box(a: tuple[int, int, int, int], b: tuple[int, int, int, int]) -> tuple[int, int, int, int]:
    return min(a[0], b[0]), min(a[1], b[1]), max(a[2], b[2]), max(a[3], b[3])


def box_intersection_over_min(a: tuple[int, int, int, int], b: tuple[int, int, int, int]) -> float:
    inter = intersection_area(a, b)
    if inter <= 0:
        return 0.0
    return inter / max(1, min(box_area(a), box_area(b)))


def drop_large_parent_boxes(
    boxes: list[tuple[int, int, int, int]],
    width: int,
    height: int,
    max_frame_ratio: float,
    min_children: int,
) -> list[tuple[int, int, int, int]]:
    if max_frame_ratio <= 0.0 or min_children <= 0:
        return boxes
    frame_area = width * height
    keep = [True] * len(boxes)
    for i, parent in enumerate(boxes):
        if box_area(parent) / max(1, frame_area) <= max_frame_ratio:
            continue
        children = 0
        for j, child in enumerate(boxes):
            if i == j or box_area(child) >= box_area(parent):
                continue
            if intersection_area(parent, child) / max(1, box_area(child)) >= 0.85:
                children += 1
                if children >= min_children:
                    keep[i] = False
                    break
    return [box for box, should_keep in zip(boxes, keep, strict=True) if should_keep]


def merge_overlapping_boxes(
    boxes: list[tuple[int, int, int, int]],
    width: int,
    height: int,
    overlap_ratio: float,
    max_frame_ratio: float,
) -> list[tuple[int, int, int, int]]:
    if overlap_ratio <= 0.0 or len(boxes) <= 1:
        return boxes
    frame_area = width * height
    pending = boxes[:]
    changed = True
    while changed:
        changed = False
        out: list[tuple[int, int, int, int]] = []
        used = [False] * len(pending)
        for i, box in enumerate(pending):
            if used[i]:
                continue
            current = box
            used[i] = True
            for j in range(i + 1, len(pending)):
                if used[j]:
                    continue
                other = pending[j]
                merged = union_box(current, other)
                if box_area(merged) / max(1, frame_area) > max_frame_ratio:
                    continue
                if box_intersection_over_min(current, other) >= overlap_ratio:
                    current = merged
                    used[j] = True
                    changed = True
            out.append(current)
        pending = out
    return pending


def merge_boxes_by_gap(
    boxes: list[tuple[int, int, int, int]],
    width: int,
    height: int,
    gap: int,
    max_frame_ratio: float,
) -> list[tuple[int, int, int, int]]:
    if gap <= 0 or len(boxes) <= 1:
        return boxes
    frame_area = width * height
    pending = boxes[:]
    changed = True
    while changed:
        changed = False
        out: list[tuple[int, int, int, int]] = []
        used = [False] * len(pending)
        for i, box in enumerate(pending):
            if used[i]:
                continue
            current = box
            used[i] = True
            for j in range(i + 1, len(pending)):
                if used[j]:
                    continue
                other = pending[j]
                close = not (
                    current[2] + gap < other[0]
                    or other[2] + gap < current[0]
                    or current[3] + gap < other[1]
                    or other[3] + gap < current[1]
                )
                if not close:
                    continue
                merged = union_box(current, other)
                if box_area(merged) / max(1, frame_area) > max_frame_ratio:
                    continue
                current = merged
                used[j] = True
                changed = True
            out.append(current)
        pending = out
    return pending


def dedupe_boxes(boxes: list[tuple[int, int, int, int]]) -> list[tuple[int, int, int, int]]:
    seen: set[tuple[int, int, int, int]] = set()
    out: list[tuple[int, int, int, int]] = []
    for box in boxes:
        if box in seen:
            continue
        seen.add(box)
        out.append(box)
    return out


def replace_large_parent_boxes(
    boxes: list[tuple[int, int, int, int]],
    child_boxes: list[tuple[int, int, int, int]],
    width: int,
    height: int,
    variant: Variant,
) -> list[tuple[int, int, int, int]]:
    if variant.replace_large_frame_ratio <= 0.0 or not child_boxes:
        return boxes
    frame_area = width * height
    out: list[tuple[int, int, int, int]] = []
    for parent in boxes:
        parent_area = box_area(parent)
        if parent_area / max(1, frame_area) <= variant.replace_large_frame_ratio:
            out.append(parent)
            continue
        children = [
            child
            for child in child_boxes
            if box_area(child) < parent_area
            and intersection_area(parent, child) / max(1, box_area(child)) >= variant.replace_large_child_overlap
        ]
        if len(children) >= variant.replace_large_min_children:
            out.extend(children)
        else:
            out.append(parent)
    return dedupe_boxes(out)


def remove_contained_child_boxes(
    boxes: list[tuple[int, int, int, int]],
    width: int,
    height: int,
    contain_ratio: float,
    parent_max_frame_ratio: float,
    parent_child_area_ratio: float,
) -> list[tuple[int, int, int, int]]:
    if contain_ratio <= 0.0 or len(boxes) <= 1:
        return boxes
    frame_area = width * height
    order = sorted(range(len(boxes)), key=lambda i: box_area(boxes[i]), reverse=True)
    removed = [False] * len(boxes)
    for child_index in reversed(order):
        child = boxes[child_index]
        child_area = box_area(child)
        if child_area <= 0:
            removed[child_index] = True
            continue
        for parent_index in order:
            if parent_index == child_index or removed[parent_index]:
                continue
            parent = boxes[parent_index]
            parent_area = box_area(parent)
            if parent_area <= child_area:
                continue
            if parent_area / max(1, frame_area) > parent_max_frame_ratio:
                continue
            if parent_child_area_ratio > 0.0 and parent_area / child_area > parent_child_area_ratio:
                continue
            if intersection_area(child, parent) / child_area >= contain_ratio:
                removed[child_index] = True
                break
    return [box for box, is_removed in zip(boxes, removed, strict=True) if not is_removed]


def prune_tiny_boxes(
    boxes: list[tuple[int, int, int, int]],
    raw_mask: np.ndarray | None,
    variant: Variant,
) -> list[tuple[int, int, int, int]]:
    if (
        raw_mask is None
        or variant.prune_tiny_area_px <= 0
        or variant.prune_tiny_min_mask_pixels <= 0
    ):
        return boxes
    out: list[tuple[int, int, int, int]] = []
    for box in boxes:
        area = box_area(box)
        min_side = min(box[2] - box[0], box[3] - box[1])
        if area >= variant.prune_tiny_area_px and min_side >= variant.prune_tiny_side_px:
            out.append(box)
            continue
        support = int(raw_mask[box[1] : box[3], box[0] : box[2]].sum())
        if support >= variant.prune_tiny_min_mask_pixels:
            out.append(box)
    return out


def dynamic_expand_boxes(
    boxes: list[tuple[int, int, int, int]],
    width: int,
    height: int,
    variant: Variant,
    raw_mask: np.ndarray | None = None,
) -> list[tuple[int, int, int, int]]:
    if variant.dynamic_expand_frac <= 0.0 or variant.dynamic_expand_max <= 0:
        return boxes
    frame_area = width * height
    out: list[tuple[int, int, int, int]] = []
    for x0, y0, x1, y1 in boxes:
        area = max(0, x1 - x0) * max(0, y1 - y0)
        if area / max(1, frame_area) > variant.dynamic_expand_max_frame_ratio:
            out.append((x0, y0, x1, y1))
            continue
        if variant.dynamic_expand_min_area_px > 0 and area < variant.dynamic_expand_min_area_px:
            out.append((x0, y0, x1, y1))
            continue
        min_side = max(1, min(x1 - x0, y1 - y0))
        max_side = max(1, max(x1 - x0, y1 - y0))
        aspect = max_side / min_side
        if variant.dynamic_expand_max_aspect > 0.0 and aspect > variant.dynamic_expand_max_aspect:
            out.append((x0, y0, x1, y1))
            continue
        if raw_mask is not None and (
            variant.dynamic_expand_min_mask_pixels > 0 or variant.dynamic_expand_min_fill > 0.0
        ):
            support = int(raw_mask[y0:y1, x0:x1].sum())
            fill = support / max(1, area)
            if support < variant.dynamic_expand_min_mask_pixels or fill < variant.dynamic_expand_min_fill:
                out.append((x0, y0, x1, y1))
                continue
        span = max(x1 - x0, y1 - y0)
        pad = int(round(span * variant.dynamic_expand_frac))
        pad = min(variant.dynamic_expand_max, max(variant.dynamic_expand_min, pad))
        nx0 = max(0, x0 - pad)
        ny0 = max(0, y0 - pad)
        nx1 = min(width, x1 + pad)
        ny1 = min(height, y1 + pad)
        if variant.edge_snap_margin > 0:
            if nx0 <= variant.edge_snap_margin:
                nx0 = 0
            if ny0 <= variant.edge_snap_margin:
                ny0 = 0
            if width - nx1 <= variant.edge_snap_margin:
                nx1 = width
            if height - ny1 <= variant.edge_snap_margin:
                ny1 = height
        expanded_area = max(0, nx1 - nx0) * max(0, ny1 - ny0)
        if expanded_area / max(1, frame_area) > variant.dynamic_expand_result_max_frame_ratio:
            out.append((x0, y0, x1, y1))
            continue
        if nx1 > nx0 and ny1 > ny0:
            out.append((nx0, ny0, nx1, ny1))
    return out


def expand_boxes(
    boxes: list[tuple[int, int, int, int]],
    width: int,
    height: int,
    pad: int,
) -> list[tuple[int, int, int, int]]:
    if pad <= 0:
        return boxes
    out = []
    for box in boxes:
        expanded = clamp_box(box, width, height, pad)
        if expanded is not None:
            out.append(expanded)
    return out


def post_filter_boxes(
    boxes: list[tuple[int, int, int, int]],
    width: int,
    height: int,
    variant: Variant,
    raw_mask: np.ndarray | None = None,
) -> list[tuple[int, int, int, int]]:
    filtered = drop_large_parent_boxes(
        boxes,
        width,
        height,
        variant.drop_large_frame_ratio,
        variant.drop_large_min_children,
    )
    filtered = merge_overlapping_boxes(
        filtered,
        width,
        height,
        variant.merge_overlap_ratio,
        variant.merge_max_frame_ratio,
    )
    filtered = remove_contained_child_boxes(
        filtered,
        width,
        height,
        variant.contain_ratio,
        variant.contain_parent_max_frame_ratio,
        variant.contain_parent_child_area_ratio,
    )
    filtered = prune_tiny_boxes(filtered, raw_mask, variant)
    filtered = dynamic_expand_boxes(filtered, width, height, variant, raw_mask)
    filtered = expand_boxes(filtered, width, height, variant.post_expand)
    filtered = merge_boxes_by_gap(
        filtered,
        width,
        height,
        variant.post_merge_gap,
        variant.post_merge_max_frame_ratio,
    )
    return remove_contained_child_boxes(
        filtered,
        width,
        height,
        variant.contain_ratio,
        variant.contain_parent_max_frame_ratio,
        variant.contain_parent_child_area_ratio,
    )


def peak_window_boxes(
    counts: np.ndarray,
    width: int,
    height: int,
    pad: int,
    sizes: tuple[int, ...],
    density_min: float,
    score_min: float,
    nms_iou: float,
    max_rois: int,
) -> tuple[np.ndarray, list[tuple[int, int, int, int]]]:
    rows, cols = counts.shape
    candidates: list[tuple[float, tuple[int, int, int, int]]] = []
    active = np.zeros_like(counts, dtype=bool)
    for size in sizes:
        if size > rows or size > cols:
            continue
        sums = integral_sum(counts, size)
        density = sums.astype(np.float32) / float(size * size)
        local = ndimage.maximum_filter(density, size=3, mode="constant")
        peaks = (density >= density_min) & (sums >= score_min) & (density >= local)
        ys, xs = np.nonzero(peaks)
        for y, x in zip(ys, xs, strict=True):
            score = float(density[y, x]) * math.sqrt(size)
            box = clamp_box((x * TILE, y * TILE, (x + size) * TILE, (y + size) * TILE), width, height, pad)
            if box is not None:
                candidates.append((score, box))
                active[y : y + size, x : x + size] = True
    return active, nms_boxes(candidates, nms_iou, max_rois)


def pixel_component_boxes(
    raw_mask: np.ndarray,
    width: int,
    height: int,
    pad: int,
    pixel_close: int,
    pixel_dilate: int,
    min_area_px: int,
    min_side_px: int,
    max_box_area_px: int,
    clear_border: bool,
    min_fill: float,
    max_aspect: float,
    max_border_frame_ratio: float,
) -> tuple[np.ndarray, list[tuple[int, int, int, int]]]:
    prepared = raw_mask.copy()
    structure = np.ones((3, 3), dtype=bool)
    if pixel_close > 0:
        prepared = ndimage.binary_closing(prepared, structure=structure, iterations=pixel_close)
    if pixel_dilate > 0:
        prepared = ndimage.binary_dilation(prepared, structure=structure, iterations=pixel_dilate)

    labels, n = ndimage.label(prepared, structure=np.ones((3, 3), dtype=np.uint8))
    boxes = []
    for label in range(1, n + 1):
        ys, xs = np.nonzero(labels == label)
        area = int(ys.size)
        if area < min_area_px:
            continue
        x0 = int(xs.min())
        x1 = int(xs.max()) + 1
        y0 = int(ys.min())
        y1 = int(ys.max()) + 1
        if x1 - x0 < min_side_px or y1 - y0 < min_side_px:
            continue
        box = clamp_box((x0, y0, x1, y1), width, height, pad)
        if box is None:
            continue
        frame_area = width * height
        border = box[0] == 0 or box[1] == 0 or box[2] == width or box[3] == height
        if clear_border and border:
            continue
        if (
            max_border_frame_ratio > 0.0
            and border
            and box_area(box) / max(1, frame_area) > max_border_frame_ratio
        ):
            continue
        fill = area / max(1, (x1 - x0) * (y1 - y0))
        aspect = max((x1 - x0) / max(1, y1 - y0), (y1 - y0) / max(1, x1 - x0))
        if min_fill > 0.0 and fill < min_fill:
            continue
        if max_aspect > 0.0 and aspect > max_aspect:
            continue
        if max_box_area_px > 0 and box_area(box) > max_box_area_px:
            continue
        boxes.append(box)

    tile_active = prepared.reshape(height // TILE, TILE, width // TILE, TILE).any(axis=(1, 3))
    return tile_active, boxes


def replacement_boxes_for_variant(
    variant: Variant,
    counts: np.ndarray,
    raw_mask: np.ndarray,
    width: int,
    height: int,
) -> list[tuple[int, int, int, int]]:
    child_boxes: list[tuple[int, int, int, int]] = []
    if variant.replace_source in {"light_pixel", "light_plus_split"}:
        _, light_boxes = pixel_component_boxes(
            raw_mask,
            width,
            height,
            variant.replace_pad,
            variant.replace_pixel_close,
            variant.replace_pixel_dilate,
            variant.replace_min_area_px,
            variant.replace_min_side_px,
            0,
            False,
            0.0,
            0.0,
            0.0,
        )
        child_boxes.extend(light_boxes)
    if variant.replace_source in {"split_count", "light_plus_split"}:
        split_active = counts >= variant.support_min
        child_boxes.extend(
            projection_split_boxes(
                split_active,
                counts,
                width,
                height,
                variant.pad,
                variant.conn8,
                variant.min_tiles,
                variant.max_span_tiles,
                variant.max_area_tiles,
                variant.valley_frac,
            )
        )
    child_boxes = dedupe_boxes(child_boxes)
    child_boxes = merge_boxes_by_gap(
        child_boxes,
        width,
        height,
        variant.replace_merge_gap,
        variant.replace_merge_max_frame_ratio,
    )
    return child_boxes


def boxes_for_variant(
    variant: Variant,
    seed: np.ndarray,
    active_d1: np.ndarray,
    counts: np.ndarray,
    raw_mask: np.ndarray,
    width: int,
    height: int,
) -> tuple[np.ndarray, list[tuple[int, int, int, int]]]:
    if variant.kind == "rowrun_d1":
        return active_d1, row_run_boxes(active_d1, width, height)
    if variant.kind == "rowrun_d0":
        return seed, row_run_boxes(seed, width, height)
    if variant.kind == "cc_seed":
        active = seed.copy()
    elif variant.kind == "cc_cross":
        active = dilate(seed, "cross")
    elif variant.kind == "cc_square":
        active = active_d1.copy()
    elif variant.kind == "cc_cond_full":
        active = dilate(seed, "cond_full", counts, variant.support_min)
    elif variant.kind == "cc_cond_cross":
        active = dilate(seed, "cond_cross", counts, variant.support_min)
    elif variant.kind == "cc_count":
        active = counts >= variant.support_min
    elif variant.kind == "runmerge_d1":
        active = active_d1.copy()
        return active, capped_run_boxes(
            active,
            counts,
            width,
            height,
            variant.pad,
            variant.max_span_tiles,
            variant.max_area_tiles,
            variant.gap_tiles,
        )
    elif variant.kind == "runmerge_seed":
        active = seed.copy()
        return active, capped_run_boxes(
            active,
            counts,
            width,
            height,
            variant.pad,
            variant.max_span_tiles,
            variant.max_area_tiles,
            variant.gap_tiles,
        )
    elif variant.kind == "runmerge_count":
        active = counts >= variant.support_min
        return active, capped_run_boxes(
            active,
            counts,
            width,
            height,
            variant.pad,
            variant.max_span_tiles,
            variant.max_area_tiles,
            variant.gap_tiles,
        )
    elif variant.kind == "split_seed":
        active = seed.copy()
        return active, projection_split_boxes(
            active,
            counts,
            width,
            height,
            variant.pad,
            variant.conn8,
            variant.min_tiles,
            variant.max_span_tiles,
            variant.max_area_tiles,
            variant.valley_frac,
        )
    elif variant.kind == "split_d1":
        active = active_d1.copy()
        return active, projection_split_boxes(
            active,
            counts,
            width,
            height,
            variant.pad,
            variant.conn8,
            variant.min_tiles,
            variant.max_span_tiles,
            variant.max_area_tiles,
            variant.valley_frac,
        )
    elif variant.kind == "split_count":
        active = counts >= variant.support_min
        return active, projection_split_boxes(
            active,
            counts,
            width,
            height,
            variant.pad,
            variant.conn8,
            variant.min_tiles,
            variant.max_span_tiles,
            variant.max_area_tiles,
            variant.valley_frac,
        )
    elif variant.kind == "peak_counts":
        return peak_window_boxes(
            counts,
            width,
            height,
            variant.pad,
            variant.window_sizes,
            variant.density_min,
            variant.score_min,
            variant.nms_iou,
            variant.max_rois,
        )
    elif variant.kind == "pixel_raw":
        active, boxes = pixel_component_boxes(
            raw_mask,
            width,
            height,
            variant.pad,
            variant.pixel_close,
            variant.pixel_dilate,
            variant.min_area_px,
            variant.min_side_px,
            variant.max_box_area_px,
            variant.clear_border,
            variant.min_fill,
            variant.max_aspect,
            variant.max_border_frame_ratio,
        )
        return active, post_filter_boxes(boxes, width, height, variant, raw_mask)
    elif variant.kind == "pixel_split_count":
        pixel_active, pixel_boxes = pixel_component_boxes(
            raw_mask,
            width,
            height,
            variant.pad,
            variant.pixel_close,
            variant.pixel_dilate,
            variant.min_area_px,
            variant.min_side_px,
            variant.max_box_area_px,
            variant.clear_border,
            variant.min_fill,
            variant.max_aspect,
            variant.max_border_frame_ratio,
        )
        split_active = counts >= variant.support_min
        split_boxes = projection_split_boxes(
            split_active,
            counts,
            width,
            height,
            variant.pad,
            variant.conn8,
            variant.min_tiles,
            variant.max_span_tiles,
            variant.max_area_tiles,
            variant.valley_frac,
        )
        return pixel_active | split_active, post_filter_boxes(
            pixel_boxes + split_boxes,
            width,
            height,
            variant,
            raw_mask,
        )
    elif variant.kind == "pixel_replace_large":
        pixel_active, pixel_boxes = pixel_component_boxes(
            raw_mask,
            width,
            height,
            variant.pad,
            variant.pixel_close,
            variant.pixel_dilate,
            variant.min_area_px,
            variant.min_side_px,
            variant.max_box_area_px,
            variant.clear_border,
            variant.min_fill,
            variant.max_aspect,
            variant.max_border_frame_ratio,
        )
        child_boxes = replacement_boxes_for_variant(variant, counts, raw_mask, width, height)
        replaced = replace_large_parent_boxes(
            pixel_boxes,
            child_boxes,
            width,
            height,
            variant,
        )
        return pixel_active, post_filter_boxes(
            replaced,
            width,
            height,
            variant,
            raw_mask,
        )
    else:
        raise ValueError(f"unknown variant kind {variant.kind}")
    return active, component_boxes(active, width, height, variant.pad, variant.conn8, variant.min_tiles)


def box_area(box: tuple[int, int, int, int]) -> int:
    return max(0, box[2] - box[0]) * max(0, box[3] - box[1])


def intersection_area(a: tuple[int, int, int, int], b: tuple[int, int, int, int]) -> int:
    x0 = max(a[0], b[0])
    y0 = max(a[1], b[1])
    x1 = min(a[2], b[2])
    y1 = min(a[3], b[3])
    return max(0, x1 - x0) * max(0, y1 - y0)


def contained_roi_count(boxes: list[tuple[int, int, int, int]]) -> int:
    count = 0
    for i, a in enumerate(boxes):
        area_a = box_area(a)
        for j, b in enumerate(boxes):
            if i == j or area_a >= box_area(b):
                continue
            if a[0] >= b[0] and a[1] >= b[1] and a[2] <= b[2] and a[3] <= b[3]:
                count += 1
                break
    return count


def region_shape_metrics(
    boxes: list[tuple[int, int, int, int]],
    golden: list[tuple[int, int, int, int]],
    width: int,
    height: int,
) -> dict[str, int | float]:
    frame_area = width * height
    empty_rois = 0
    border_rois = 0
    border_roi_pixels = 0
    multi_tag_rois = 0
    multi_tag_roi_pixels = 0
    merged_tag_extra = 0
    large_rois = 0
    large_roi_pixels = 0
    max_roi_area = 0
    tag_has_singleton = [False] * len(golden)
    tag_in_multi = [False] * len(golden)
    tag_roi_hits = [0] * len(golden)
    tag_best_cover = [0.0] * len(golden)
    tag_best_single_cover = [0.0] * len(golden)

    for roi in boxes:
        area = box_area(roi)
        max_roi_area = max(max_roi_area, area)
        if roi[0] == 0 or roi[1] == 0 or roi[2] == width or roi[3] == height:
            border_rois += 1
            border_roi_pixels += area
        overlaps = [
            idx
            for idx, gold in enumerate(golden)
            if intersection_area(roi, gold) > 0
        ]
        for idx in overlaps:
            cover = intersection_area(roi, golden[idx]) / max(1, box_area(golden[idx]))
            tag_roi_hits[idx] += 1
            tag_best_cover[idx] = max(tag_best_cover[idx], cover)
            if len(overlaps) == 1:
                tag_best_single_cover[idx] = max(tag_best_single_cover[idx], cover)
        if not overlaps:
            empty_rois += 1
            if area > frame_area // 20:
                large_rois += 1
                large_roi_pixels += area
            continue
        gold_area = sum(box_area(golden[idx]) for idx in overlaps)
        if len(overlaps) > 1:
            multi_tag_rois += 1
            multi_tag_roi_pixels += area
            merged_tag_extra += len(overlaps) - 1
            for idx in overlaps:
                tag_in_multi[idx] = True
        else:
            tag_has_singleton[overlaps[0]] = True
        if area > max(3 * gold_area, frame_area // 10):
            large_rois += 1
            large_roi_pixels += area

    contained = contained_roi_count(boxes)
    return {
        "empty_rois": empty_rois,
        "border_rois": border_rois,
        "border_roi_pixels": border_roi_pixels,
        "multi_tag_rois": multi_tag_rois,
        "multi_tag_roi_pixels": multi_tag_roi_pixels,
        "merged_tag_extra": merged_tag_extra,
        "tags_with_singleton_roi": int(sum(tag_has_singleton)),
        "tags_in_multi_tag_roi": int(sum(tag_in_multi)),
        "large_rois": large_rois,
        "large_roi_pixels": large_roi_pixels,
        "contained_rois": contained,
        "tags_with_roi90": int(sum(cover >= 0.90 for cover in tag_best_cover)),
        "tags_with_singleton_roi90": int(sum(cover >= 0.90 for cover in tag_best_single_cover)),
        "tags_fragmented": int(sum(hits > 1 for hits in tag_roi_hits)),
        "tag_roi_hit_sum": int(sum(tag_roi_hits)),
        "max_roi_area": max_roi_area,
        "max_roi_frame_ratio": max_roi_area / frame_area if frame_area else 0.0,
    }


def summarize(rows: list[dict[str, str | int | float]]) -> dict[str, str | int | float]:
    sum_keys = [
        "mask_evidence",
        "active_tiles",
        "oracle_pixels",
        "expected_box_pixels",
        "roi_pixels",
        "true_positive_pixels",
        "false_positive_pixels",
        "expected_box_hit_pixels",
        "outside_expected_box_pixels",
        "tags_total",
        "tags_covered50",
        "tags_covered90",
        "tags_covered99",
        "roi_count",
        "empty_rois",
        "border_rois",
        "border_roi_pixels",
        "multi_tag_rois",
        "multi_tag_roi_pixels",
        "merged_tag_extra",
        "tags_with_singleton_roi",
        "tags_in_multi_tag_roi",
        "large_rois",
        "large_roi_pixels",
        "contained_rois",
        "tags_with_roi90",
        "tags_with_singleton_roi90",
        "tags_fragmented",
        "tag_roi_hit_sum",
    ]
    total = {key: sum(float(row[key]) for row in rows) for key in sum_keys}
    tp = total["true_positive_pixels"]
    roi_pixels = total["roi_pixels"]
    oracle_pixels = total["oracle_pixels"]
    expected_pixels = total["expected_box_pixels"]
    expected_hit = total["expected_box_hit_pixels"]
    outside = total["outside_expected_box_pixels"]
    tags_total = max(1.0, total["tags_total"])
    tag90_rate = total["tags_covered90"] / tags_total
    singleton_rate = total["tags_with_singleton_roi"] / tags_total
    multi_tag_rate = total["tags_in_multi_tag_roi"] / tags_total
    single_cover90_rate = total["tags_with_singleton_roi90"] / tags_total
    fragmented_rate = total["tags_fragmented"] / tags_total
    expected_precision = expected_hit / max(1.0, roi_pixels)
    expected_recall = expected_hit / max(1.0, expected_pixels)
    outside_ratio = outside / max(1.0, expected_pixels)
    large_area_ratio = total["large_roi_pixels"] / max(1.0, roi_pixels)
    border_area_ratio = total["border_roi_pixels"] / max(1.0, roi_pixels)
    contained_rate = total["contained_rois"] / max(1.0, total["roi_count"])
    region_score = (
        (tag90_rate**40)
        * (expected_recall**4)
        * (expected_precision**2)
        * (singleton_rate**4)
        * (single_cover90_rate**8)
        / (
            1.0
            + outside_ratio
            + (2.0 * multi_tag_rate)
            + (2.0 * fragmented_rate)
            + large_area_ratio
            + border_area_ratio
            + contained_rate
        )
    )
    return {
        "variant": rows[0]["variant"],
        "frames": len(rows),
        **{key: int(value) for key, value in total.items()},
        "tag_misses90": int(total["tags_total"] - total["tags_covered90"]),
        "precision": tp / max(1.0, roi_pixels),
        "recall": tp / max(1.0, oracle_pixels),
        "expected_box_precision": expected_precision,
        "expected_box_recall": expected_recall,
        "outside_expected_box_ratio": outside_ratio,
        "tag90_rate": tag90_rate,
        "singleton_tag_rate": singleton_rate,
        "multi_tag_rate": multi_tag_rate,
        "single_cover90_rate": single_cover90_rate,
        "fragmented_tag_rate": fragmented_rate,
        "avg_roi_hits_per_tag": total["tag_roi_hit_sum"] / tags_total,
        "large_area_ratio": large_area_ratio,
        "border_area_ratio": border_area_ratio,
        "avg_roi_count": total["roi_count"] / max(1, len(rows)),
        "max_roi_count": int(max(float(row["roi_count"]) for row in rows)),
        "max_roi_frame_ratio": max(float(row["max_roi_frame_ratio"]) for row in rows),
        "region_score": region_score,
    }


def draw_overlay(
    image: Image.Image,
    label: str,
    title: str,
    golden: list[tuple[int, int, int, int]],
    rois: list[tuple[int, int, int, int]],
) -> Image.Image:
    out = image.convert("RGB")
    draw = ImageDraw.Draw(out)
    draw.rectangle((0, 0, min(out.width, 900), 24), fill=(0, 0, 0))
    draw.text((5, 5), f"{label} {title} red=gold cyan=roi", fill=(255, 255, 255))
    for x0, y0, x1, y1 in golden:
        draw.rectangle((x0, y0, x1 - 1, y1 - 1), outline=(255, 0, 0), width=3)
    for x0, y0, x1, y1 in rois:
        draw.rectangle((x0, y0, x1 - 1, y1 - 1), outline=(0, 255, 255), width=1)
    return out


def contact_sheet(images: list[Image.Image], columns: int, thumb_width: int, path: Path) -> None:
    thumbs = []
    for image in images:
        scale = thumb_width / image.width
        thumbs.append(image.resize((thumb_width, max(1, round(image.height * scale))), Image.Resampling.NEAREST))
    heights = [max(img.height for img in thumbs[i : i + columns]) for i in range(0, len(thumbs), columns)]
    sheet = Image.new("RGB", (columns * thumb_width, sum(heights)), (255, 255, 255))
    y = 0
    for row_index, row_height in enumerate(heights):
        for column, image in enumerate(thumbs[row_index * columns : (row_index + 1) * columns]):
            sheet.paste(image, (column * thumb_width, y))
        y += row_height
    path.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(path)


def main() -> None:
    FRAME_DIR.mkdir(parents=True, exist_ok=True)
    frames = rq.load_frame_summary(ROOT / "frame_summary.csv")
    per_frame: list[dict[str, str | int | float]] = []
    boxes_cache: dict[str, dict[str, list[tuple[int, int, int, int]]]] = {
        variant.name: {} for variant in VARIANTS
    }

    for label, info in frames.items():
        gray = np.fromfile(RAW / f"{label}.gray.raw", dtype=np.uint8).reshape(info.height, info.width)
        detections = ROOT / "frames" / label / "detections.csv"
        oracle, expected_boxes, oracle_labels, tag_pixels = rq.build_oracle(
            info.width, info.height, detections
        )
        golden = fo.parse_boxes(detections, info.width, info.height)
        raw_mask = rq.tilemean_mask(gray, FASTEDGE)
        counts = fo.exact_counts_from_mask(raw_mask)
        seed, active_d1, _ = fo.roi_from_counts(gray, counts)

        for variant in VARIANTS:
            active, boxes = boxes_for_variant(
                variant,
                seed,
                active_d1,
                counts,
                raw_mask,
                info.width,
                info.height,
            )
            roi_mask = rq.boxes_to_mask(info.width, info.height, boxes)
            score = rq.score_roi(
                roi_mask,
                oracle,
                expected_boxes,
                oracle_labels,
                tag_pixels,
                len(boxes),
            )
            shape = region_shape_metrics(boxes, golden, info.width, info.height)
            row = {
                "label": label,
                "variant": variant.name,
                "mask_evidence": int(counts.sum()),
                "active_tiles": int(active.sum()),
                **score,
                **shape,
            }
            per_frame.append(row)
            boxes_cache[variant.name][label] = boxes

    summary = [summarize([row for row in per_frame if row["variant"] == variant.name]) for variant in VARIANTS]
    summary.sort(key=lambda row: float(row["region_score"]), reverse=True)

    OUT.mkdir(parents=True, exist_ok=True)
    with (OUT / "roi_region_scores_per_frame.csv").open("w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(per_frame[0].keys()))
        writer.writeheader()
        writer.writerows(per_frame)
    with (OUT / "roi_region_scores_summary.csv").open("w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(summary[0].keys()))
        writer.writeheader()
        writer.writerows(summary)

    sheet_names = ["rowrun_d1_current", "rowrun_d0_seed"]
    for row in summary[:12]:
        name = str(row["variant"])
        if name not in sheet_names:
            sheet_names.append(name)
    for name in sheet_names:
        images = []
        for label, info in frames.items():
            gray = np.fromfile(RAW / f"{label}.gray.raw", dtype=np.uint8).reshape(info.height, info.width)
            original = Image.fromarray(gray, mode="L")
            detections = ROOT / "frames" / label / "detections.csv"
            golden = fo.parse_boxes(detections, info.width, info.height)
            images.append(draw_overlay(original, label, name, golden, boxes_cache[name][label]))
        contact_sheet(
            images,
            4,
            420,
            OUT / f"{name}_original_roi_overlay_sheet.png",
        )
        for label, image in zip(frames.keys(), images, strict=True):
            image.save(FRAME_DIR / f"{label}_{name}_original_roi_overlay.png")

    print(OUT)
    for row in summary[:12]:
        print(row)


if __name__ == "__main__":
    main()
