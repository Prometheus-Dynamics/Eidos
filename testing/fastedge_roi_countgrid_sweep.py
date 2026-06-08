#!/usr/bin/env python3
import csv
import math
from collections import deque
from dataclasses import dataclass
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage

import fastedge_roi_overlay_artifacts as fo
import fastedge_roi_region_experiment as exp
import roi_quality_experiment as rq


ROOT = Path("testing/detector_registry/mask_oracle_suite_20260605")
RAW = Path("testing/aruco16h5_webcam_cases")
OUT = ROOT / "fastedge_roi_countgrid_sweep_20260607"
FRAME_DIR = OUT / "frames"
TILE = 8


@dataclass(frozen=True)
class Candidate:
    name: str
    support_min: int
    max_span_tiles: int
    max_area_tiles: int
    valley_frac: float
    pad: int
    merge_gap_px: int
    merge_max_frame_ratio: float
    merge_max_aspect: float
    merge_max_growth: float
    contain_ratio: float = 0.85
    contain_parent_max_frame_ratio: float = 0.50
    min_tiles: int = 1
    force_split: bool = True
    grow_min: int = 0
    emit_active_bbox: bool = False
    axis_bridge_px: int = 0
    axis_bridge_overlap: float = 0.45
    axis_bridge_max_growth: float = 4.2
    min_count_density: float = 0.0
    min_active_frac: float = 0.0
    supported_merge_gap_px: int = 0
    supported_merge_density: float = 0.0
    supported_merge_active_frac: float = 0.0
    supported_merge_max_frame_ratio: float = 0.12
    supported_merge_max_growth: float = 4.2
    outline_merge_gap_px: int = 0
    outline_merge_density: float = 0.0
    outline_merge_active_frac: float = 0.0
    outline_merge_max_frame_ratio: float = 0.25
    small_merge_gap_px: int = 0
    small_merge_max_frame_ratio: float = 0.0
    box_mode: str = "projection"
    watershed_grow_radius_tiles: int = 0
    final_split_frame_ratio: float = 0.0
    final_split_min_aspect: float = 1.0
    final_split_pad: int = 0


CANDIDATES = [
    Candidate("cg_hyst_s24g16_noforce_span24_area360_v75_p6_support24_outline32_d04_a08_sm32_f03", 24, 24, 360, 0.75, 6, 0, 0.12, 3.2, 3.4, force_split=False, grow_min=16, supported_merge_gap_px=24, supported_merge_density=4.0, supported_merge_active_frac=0.04, supported_merge_max_frame_ratio=0.25, outline_merge_gap_px=32, outline_merge_density=4.0, outline_merge_active_frac=0.08, outline_merge_max_frame_ratio=0.25, small_merge_gap_px=32, small_merge_max_frame_ratio=0.03),
    Candidate("cg_hyst_s24g16_noforce_span24_area360_v75_p6_support24_outline48_d04_a06_sm32_f03", 24, 24, 360, 0.75, 6, 0, 0.12, 3.2, 3.4, force_split=False, grow_min=16, supported_merge_gap_px=24, supported_merge_density=4.0, supported_merge_active_frac=0.04, supported_merge_max_frame_ratio=0.25, outline_merge_gap_px=48, outline_merge_density=4.0, outline_merge_active_frac=0.06, outline_merge_max_frame_ratio=0.25, small_merge_gap_px=32, small_merge_max_frame_ratio=0.03),
    Candidate("cg_hyst_s24g16_noforce_span24_area360_v75_p6_support24_d04_a25_sm32_f03_fsplit20_pad16", 24, 24, 360, 0.75, 6, 0, 0.12, 3.2, 3.4, force_split=False, grow_min=16, supported_merge_gap_px=24, supported_merge_density=4.0, supported_merge_active_frac=0.04, supported_merge_max_frame_ratio=0.25, small_merge_gap_px=32, small_merge_max_frame_ratio=0.03, final_split_frame_ratio=0.20, final_split_pad=16),
    Candidate("cg_hyst_s24g16_noforce_span24_area360_v75_p6_support24_d04_a25_sm32_f03_fsplit20_a14_pad16", 24, 24, 360, 0.75, 6, 0, 0.12, 3.2, 3.4, force_split=False, grow_min=16, supported_merge_gap_px=24, supported_merge_density=4.0, supported_merge_active_frac=0.04, supported_merge_max_frame_ratio=0.25, small_merge_gap_px=32, small_merge_max_frame_ratio=0.03, final_split_frame_ratio=0.20, final_split_min_aspect=1.4, final_split_pad=16),
    Candidate("cg_hyst_s24g16_noforce_span24_area360_v75_p6_support24_d04_a25_sm32_f03_fsplit15_pad16", 24, 24, 360, 0.75, 6, 0, 0.12, 3.2, 3.4, force_split=False, grow_min=16, supported_merge_gap_px=24, supported_merge_density=4.0, supported_merge_active_frac=0.04, supported_merge_max_frame_ratio=0.25, small_merge_gap_px=32, small_merge_max_frame_ratio=0.03, final_split_frame_ratio=0.15, final_split_pad=16),
    Candidate("cg_hyst_s24g16_noforce_span24_area360_v75_p6_support24_d04_a25_sm32_f03_fsplit10_a14", 24, 24, 360, 0.75, 6, 0, 0.12, 3.2, 3.4, force_split=False, grow_min=16, supported_merge_gap_px=24, supported_merge_density=4.0, supported_merge_active_frac=0.04, supported_merge_max_frame_ratio=0.25, small_merge_gap_px=32, small_merge_max_frame_ratio=0.03, final_split_frame_ratio=0.10, final_split_min_aspect=1.4),
    Candidate("cg_hyst_s24g16_noforce_span24_area360_v75_p6_support24_d04_a25_sm32_f03_fsplit15_a14", 24, 24, 360, 0.75, 6, 0, 0.12, 3.2, 3.4, force_split=False, grow_min=16, supported_merge_gap_px=24, supported_merge_density=4.0, supported_merge_active_frac=0.04, supported_merge_max_frame_ratio=0.25, small_merge_gap_px=32, small_merge_max_frame_ratio=0.03, final_split_frame_ratio=0.15, final_split_min_aspect=1.4),
    Candidate("cg_hyst_s24g16_noforce_span24_area360_v75_p6_support24_d04_a25_sm32_f03_fsplit20_a14", 24, 24, 360, 0.75, 6, 0, 0.12, 3.2, 3.4, force_split=False, grow_min=16, supported_merge_gap_px=24, supported_merge_density=4.0, supported_merge_active_frac=0.04, supported_merge_max_frame_ratio=0.25, small_merge_gap_px=32, small_merge_max_frame_ratio=0.03, final_split_frame_ratio=0.20, final_split_min_aspect=1.4),
    Candidate("cg_hyst_s24g16_noforce_span24_area360_v75_p6_support24_d04_a25_sm32_f03_fsplit15_a18", 24, 24, 360, 0.75, 6, 0, 0.12, 3.2, 3.4, force_split=False, grow_min=16, supported_merge_gap_px=24, supported_merge_density=4.0, supported_merge_active_frac=0.04, supported_merge_max_frame_ratio=0.25, small_merge_gap_px=32, small_merge_max_frame_ratio=0.03, final_split_frame_ratio=0.15, final_split_min_aspect=1.8),
    Candidate("cg_hyst_s24g16_noforce_span24_area360_v75_p6_support24_d04_a25_sm32_f03_fsplit15", 24, 24, 360, 0.75, 6, 0, 0.12, 3.2, 3.4, force_split=False, grow_min=16, supported_merge_gap_px=24, supported_merge_density=4.0, supported_merge_active_frac=0.04, supported_merge_max_frame_ratio=0.25, small_merge_gap_px=32, small_merge_max_frame_ratio=0.03, final_split_frame_ratio=0.15),
    Candidate("cg_hyst_s24g16_noforce_span24_area360_v75_p6_support24_d04_a25_sm32_f03_fsplit20", 24, 24, 360, 0.75, 6, 0, 0.12, 3.2, 3.4, force_split=False, grow_min=16, supported_merge_gap_px=24, supported_merge_density=4.0, supported_merge_active_frac=0.04, supported_merge_max_frame_ratio=0.25, small_merge_gap_px=32, small_merge_max_frame_ratio=0.03, final_split_frame_ratio=0.20),
    Candidate("cg_hyst_s24g16_noforce_span24_area360_v75_p6_support24_d04_a25_sm32_f03_fsplit06", 24, 24, 360, 0.75, 6, 0, 0.12, 3.2, 3.4, force_split=False, grow_min=16, supported_merge_gap_px=24, supported_merge_density=4.0, supported_merge_active_frac=0.04, supported_merge_max_frame_ratio=0.25, small_merge_gap_px=32, small_merge_max_frame_ratio=0.03, final_split_frame_ratio=0.06),
    Candidate("cg_hyst_s24g16_noforce_span24_area360_v75_p6_support24_d04_a25_sm32_f03_fsplit10", 24, 24, 360, 0.75, 6, 0, 0.12, 3.2, 3.4, force_split=False, grow_min=16, supported_merge_gap_px=24, supported_merge_density=4.0, supported_merge_active_frac=0.04, supported_merge_max_frame_ratio=0.25, small_merge_gap_px=32, small_merge_max_frame_ratio=0.03, final_split_frame_ratio=0.10),
    Candidate("cg_hyst_s24g16_noforce_span20_area260_v65_p6_support24_d04_a25_sm32_f03_fsplit06", 24, 20, 260, 0.65, 6, 0, 0.12, 3.2, 3.4, force_split=False, grow_min=16, supported_merge_gap_px=24, supported_merge_density=4.0, supported_merge_active_frac=0.04, supported_merge_max_frame_ratio=0.25, small_merge_gap_px=32, small_merge_max_frame_ratio=0.03, final_split_frame_ratio=0.06),
    Candidate("cg_seedprojws_s24g16_span20_area260_v75_p6_support24_d04_a25_sm32_f03", 24, 20, 260, 0.75, 6, 0, 0.12, 3.2, 3.4, force_split=False, grow_min=16, supported_merge_gap_px=24, supported_merge_density=4.0, supported_merge_active_frac=0.04, supported_merge_max_frame_ratio=0.25, small_merge_gap_px=32, small_merge_max_frame_ratio=0.03, box_mode="seed_projection_watershed"),
    Candidate("cg_seedprojws_s24g16_span24_area360_v75_p6_support24_d04_a25_sm32_f03", 24, 24, 360, 0.75, 6, 0, 0.12, 3.2, 3.4, force_split=False, grow_min=16, supported_merge_gap_px=24, supported_merge_density=4.0, supported_merge_active_frac=0.04, supported_merge_max_frame_ratio=0.25, small_merge_gap_px=32, small_merge_max_frame_ratio=0.03, box_mode="seed_projection_watershed"),
    Candidate("cg_seedprojws_s24g16_span20_area260_v65_p6_support24_d04_a25_sm32_f03", 24, 20, 260, 0.65, 6, 0, 0.12, 3.2, 3.4, force_split=False, grow_min=16, supported_merge_gap_px=24, supported_merge_density=4.0, supported_merge_active_frac=0.04, supported_merge_max_frame_ratio=0.25, small_merge_gap_px=32, small_merge_max_frame_ratio=0.03, box_mode="seed_projection_watershed"),
    Candidate("cg_seedprojws_s22g14_span20_area260_v75_p6_support24_d04_a25_sm32_f03", 22, 20, 260, 0.75, 6, 0, 0.12, 3.2, 3.4, force_split=False, grow_min=14, supported_merge_gap_px=24, supported_merge_density=4.0, supported_merge_active_frac=0.04, supported_merge_max_frame_ratio=0.25, small_merge_gap_px=32, small_merge_max_frame_ratio=0.03, box_mode="seed_projection_watershed"),
    Candidate("cg_seedws_s24g16_r6_p6_support24_d04_a25_sm32_f03", 24, 20, 260, 0.75, 6, 0, 0.12, 3.2, 3.4, grow_min=16, supported_merge_gap_px=24, supported_merge_density=4.0, supported_merge_active_frac=0.04, supported_merge_max_frame_ratio=0.25, small_merge_gap_px=32, small_merge_max_frame_ratio=0.03, box_mode="seed_watershed", watershed_grow_radius_tiles=6),
    Candidate("cg_seedws_s24g16_r10_p6_support24_d04_a25_sm32_f03", 24, 20, 260, 0.75, 6, 0, 0.12, 3.2, 3.4, grow_min=16, supported_merge_gap_px=24, supported_merge_density=4.0, supported_merge_active_frac=0.04, supported_merge_max_frame_ratio=0.25, small_merge_gap_px=32, small_merge_max_frame_ratio=0.03, box_mode="seed_watershed", watershed_grow_radius_tiles=10),
    Candidate("cg_seedws_s24g16_r14_p6_support24_d04_a25_sm32_f03", 24, 20, 260, 0.75, 6, 0, 0.12, 3.2, 3.4, grow_min=16, supported_merge_gap_px=24, supported_merge_density=4.0, supported_merge_active_frac=0.04, supported_merge_max_frame_ratio=0.25, small_merge_gap_px=32, small_merge_max_frame_ratio=0.03, box_mode="seed_watershed", watershed_grow_radius_tiles=14),
    Candidate("cg_seedws_s22g14_r10_p6_support24_d04_a25_sm32_f03", 22, 20, 260, 0.75, 6, 0, 0.12, 3.2, 3.4, grow_min=14, supported_merge_gap_px=24, supported_merge_density=4.0, supported_merge_active_frac=0.04, supported_merge_max_frame_ratio=0.25, small_merge_gap_px=32, small_merge_max_frame_ratio=0.03, box_mode="seed_watershed", watershed_grow_radius_tiles=10),
    Candidate("cg_seedws_s24g16_p6_support24_d04_a25_sm32_f03", 24, 20, 260, 0.75, 6, 0, 0.12, 3.2, 3.4, grow_min=16, supported_merge_gap_px=24, supported_merge_density=4.0, supported_merge_active_frac=0.04, supported_merge_max_frame_ratio=0.25, small_merge_gap_px=32, small_merge_max_frame_ratio=0.03, box_mode="seed_watershed"),
    Candidate("cg_seedws_s22g14_p6_support24_d04_a25_sm32_f03", 22, 20, 260, 0.75, 6, 0, 0.12, 3.2, 3.4, grow_min=14, supported_merge_gap_px=24, supported_merge_density=4.0, supported_merge_active_frac=0.04, supported_merge_max_frame_ratio=0.25, small_merge_gap_px=32, small_merge_max_frame_ratio=0.03, box_mode="seed_watershed"),
    Candidate("cg_seedws_s20g14_p6_support24_d04_a25_sm32_f03", 20, 20, 260, 0.75, 6, 0, 0.12, 3.2, 3.4, grow_min=14, supported_merge_gap_px=24, supported_merge_density=4.0, supported_merge_active_frac=0.04, supported_merge_max_frame_ratio=0.25, small_merge_gap_px=32, small_merge_max_frame_ratio=0.03, box_mode="seed_watershed"),
    Candidate("cg_seedws_s20g12_p6_support24_d04_a25_sm32_f03", 20, 20, 260, 0.75, 6, 0, 0.12, 3.2, 3.4, grow_min=12, supported_merge_gap_px=24, supported_merge_density=4.0, supported_merge_active_frac=0.04, supported_merge_max_frame_ratio=0.25, small_merge_gap_px=32, small_merge_max_frame_ratio=0.03, box_mode="seed_watershed"),
    Candidate("cg_seedws_s24g16_p6_support32_d04_a25_sm40_f05", 24, 20, 260, 0.75, 6, 0, 0.12, 3.2, 3.4, grow_min=16, supported_merge_gap_px=32, supported_merge_density=4.0, supported_merge_active_frac=0.04, supported_merge_max_frame_ratio=0.25, small_merge_gap_px=40, small_merge_max_frame_ratio=0.05, box_mode="seed_watershed"),
    Candidate("cg_hyst_s24g16_noforce_span20_area260_v75_p6_support24_d04_a25_sm32_f03", 24, 20, 260, 0.75, 6, 0, 0.12, 3.2, 3.4, force_split=False, grow_min=16, supported_merge_gap_px=24, supported_merge_density=4.0, supported_merge_active_frac=0.04, supported_merge_max_frame_ratio=0.25, small_merge_gap_px=32, small_merge_max_frame_ratio=0.03),
    Candidate("cg_hyst_s24g16_noforce_span20_area260_v65_p6_support24_d04_a25_sm32_f03", 24, 20, 260, 0.65, 6, 0, 0.12, 3.2, 3.4, force_split=False, grow_min=16, supported_merge_gap_px=24, supported_merge_density=4.0, supported_merge_active_frac=0.04, supported_merge_max_frame_ratio=0.25, small_merge_gap_px=32, small_merge_max_frame_ratio=0.03),
    Candidate("cg_hyst_s24g16_noforce_span24_area360_v75_p6_support24_d04_a25_sm32_f03", 24, 24, 360, 0.75, 6, 0, 0.12, 3.2, 3.4, force_split=False, grow_min=16, supported_merge_gap_px=24, supported_merge_density=4.0, supported_merge_active_frac=0.04, supported_merge_max_frame_ratio=0.25, small_merge_gap_px=32, small_merge_max_frame_ratio=0.03),
    Candidate("cg_hyst_s24g16_noforce_span24_area360_v65_p6_support24_d04_a25_sm32_f03", 24, 24, 360, 0.65, 6, 0, 0.12, 3.2, 3.4, force_split=False, grow_min=16, supported_merge_gap_px=24, supported_merge_density=4.0, supported_merge_active_frac=0.04, supported_merge_max_frame_ratio=0.25, small_merge_gap_px=32, small_merge_max_frame_ratio=0.03),
    Candidate("cg_hyst_s24g16_span20_area260_v75_p6_support24_d04_a25_sm32_f03", 24, 20, 260, 0.75, 6, 0, 0.12, 3.2, 3.4, grow_min=16, supported_merge_gap_px=24, supported_merge_density=4.0, supported_merge_active_frac=0.04, supported_merge_max_frame_ratio=0.25, small_merge_gap_px=32, small_merge_max_frame_ratio=0.03),
    Candidate("cg_hyst_s24g16_span20_area260_v75_p6_support24_d04_a25_sm32_f05", 24, 20, 260, 0.75, 6, 0, 0.12, 3.2, 3.4, grow_min=16, supported_merge_gap_px=24, supported_merge_density=4.0, supported_merge_active_frac=0.04, supported_merge_max_frame_ratio=0.25, small_merge_gap_px=32, small_merge_max_frame_ratio=0.05),
    Candidate("cg_hyst_s24g16_span20_area260_v75_p6_support24_d04_f35", 24, 20, 260, 0.75, 6, 0, 0.12, 3.2, 3.4, grow_min=16, supported_merge_gap_px=24, supported_merge_density=4.0, supported_merge_active_frac=0.0, supported_merge_max_frame_ratio=0.35),
    Candidate("cg_hyst_s24g16_span20_area260_v75_p6_support32_d04_f35", 24, 20, 260, 0.75, 6, 0, 0.12, 3.2, 3.4, grow_min=16, supported_merge_gap_px=32, supported_merge_density=4.0, supported_merge_active_frac=0.0, supported_merge_max_frame_ratio=0.35),
    Candidate("cg_hyst_s24g16_span20_area260_v75_p6_support32_d02_f35", 24, 20, 260, 0.75, 6, 0, 0.12, 3.2, 3.4, grow_min=16, supported_merge_gap_px=32, supported_merge_density=2.0, supported_merge_active_frac=0.0, supported_merge_max_frame_ratio=0.35),
    Candidate("cg_hyst_s24g14_span20_area260_v75_p6_support32_d04_f35", 24, 20, 260, 0.75, 6, 0, 0.12, 3.2, 3.4, grow_min=14, supported_merge_gap_px=32, supported_merge_density=4.0, supported_merge_active_frac=0.0, supported_merge_max_frame_ratio=0.35),
    Candidate("cg_hyst_s24g16_span20_area260_v75_p6_support24_d04_a25", 24, 20, 260, 0.75, 6, 0, 0.12, 3.2, 3.4, grow_min=16, supported_merge_gap_px=24, supported_merge_density=4.0, supported_merge_active_frac=0.04, supported_merge_max_frame_ratio=0.25),
    Candidate("cg_hyst_s24g16_span20_area260_v75_p6_support24_d06_a25", 24, 20, 260, 0.75, 6, 0, 0.12, 3.2, 3.4, grow_min=16, supported_merge_gap_px=24, supported_merge_density=6.0, supported_merge_active_frac=0.07, supported_merge_max_frame_ratio=0.25),
    Candidate("cg_hyst_s24g16_span20_area260_v75_p6_support16_d08_a25", 24, 20, 260, 0.75, 6, 0, 0.12, 3.2, 3.4, grow_min=16, supported_merge_gap_px=16, supported_merge_density=8.0, supported_merge_active_frac=0.10, supported_merge_max_frame_ratio=0.25),
    Candidate("cg_hyst_s24g16_span20_area260_v75_p6_support16_d12_a25", 24, 20, 260, 0.75, 6, 0, 0.12, 3.2, 3.4, grow_min=16, supported_merge_gap_px=16, supported_merge_density=12.0, supported_merge_active_frac=0.16, supported_merge_max_frame_ratio=0.25),
    Candidate("cg_hyst_s24g16_span20_area260_v75_p6_support24_d08_a25", 24, 20, 260, 0.75, 6, 0, 0.12, 3.2, 3.4, grow_min=16, supported_merge_gap_px=24, supported_merge_density=8.0, supported_merge_active_frac=0.10, supported_merge_max_frame_ratio=0.25),
    Candidate("cg_hyst_s24g16_span20_area260_v75_p6_support24_d12_a25", 24, 20, 260, 0.75, 6, 0, 0.12, 3.2, 3.4, grow_min=16, supported_merge_gap_px=24, supported_merge_density=12.0, supported_merge_active_frac=0.16, supported_merge_max_frame_ratio=0.25),
    Candidate("cg_hyst_s24g16_span20_area260_v75_p6_g8_a12_axis24_o60_d5", 24, 20, 260, 0.75, 6, 8, 0.12, 3.2, 3.4, grow_min=16, axis_bridge_px=24, axis_bridge_overlap=0.60, min_count_density=5.0),
    Candidate("cg_hyst_s24g16_span20_area260_v75_p6_g8_a12_axis24_o60_d6", 24, 20, 260, 0.75, 6, 8, 0.12, 3.2, 3.4, grow_min=16, axis_bridge_px=24, axis_bridge_overlap=0.60, min_count_density=6.0),
    Candidate("cg_hyst_s24g16_span20_area260_v75_p6_g8_a12_axis24_o60_d7", 24, 20, 260, 0.75, 6, 8, 0.12, 3.2, 3.4, grow_min=16, axis_bridge_px=24, axis_bridge_overlap=0.60, min_count_density=7.0),
    Candidate("cg_hyst_s24g16_span20_area260_v75_p6_g8_a12_axis24_o60", 24, 20, 260, 0.75, 6, 8, 0.12, 3.2, 3.4, grow_min=16, axis_bridge_px=24, axis_bridge_overlap=0.60),
    Candidate("cg_hyst_s24g16_span20_area260_v75_p6_g8_a12_axis32_o60", 24, 20, 260, 0.75, 6, 8, 0.12, 3.2, 3.4, grow_min=16, axis_bridge_px=32, axis_bridge_overlap=0.60),
    Candidate("cg_hyst_s24g16_span20_area260_v75_p6_g8_a12_axis48_o60", 24, 20, 260, 0.75, 6, 8, 0.12, 3.2, 3.4, grow_min=16, axis_bridge_px=48, axis_bridge_overlap=0.60),
    Candidate("cg_hyst_s24g16_span20_area260_v75_p6_g8_a12_axis48_o70", 24, 20, 260, 0.75, 6, 8, 0.12, 3.2, 3.4, grow_min=16, axis_bridge_px=48, axis_bridge_overlap=0.70),
    Candidate("cg_hyst_s24g16_span20_area260_v75_p6_g8_a10_axis48_o60", 24, 20, 260, 0.75, 6, 8, 0.10, 3.2, 3.4, grow_min=16, axis_bridge_px=48, axis_bridge_overlap=0.60),
    Candidate("cg_hyst_s24g16_span20_area260_v75_p8_g8_a12_shrink", 24, 20, 260, 0.75, 8, 8, 0.12, 3.2, 3.4, grow_min=16, emit_active_bbox=True),
    Candidate("cg_hyst_s24g16_span20_area260_v75_p10_g8_a12_shrink", 24, 20, 260, 0.75, 10, 8, 0.12, 3.2, 3.4, grow_min=16, emit_active_bbox=True),
    Candidate("cg_hyst_s24g16_span20_area260_v75_p8_g8_a12_shrink_axis48", 24, 20, 260, 0.75, 8, 8, 0.12, 3.2, 3.4, grow_min=16, emit_active_bbox=True, axis_bridge_px=48),
    Candidate("cg_hyst_s24g16_span20_area260_v75_p8_g8_a12_axis48", 24, 20, 260, 0.75, 8, 8, 0.12, 3.2, 3.4, grow_min=16, axis_bridge_px=48),
    Candidate("cg_s20_span16_area180_v70_p6_g16_a10_shrink_axis48", 20, 16, 180, 0.70, 6, 16, 0.10, 2.8, 2.7, emit_active_bbox=True, axis_bridge_px=48),
    Candidate("cg_hyst_s24g16_span20_area260_v75_p6_bridge64_a04", 24, 20, 260, 0.75, 6, 64, 0.04, 3.2, 2.6, grow_min=16),
    Candidate("cg_hyst_s24g16_span20_area260_v75_p6_bridge96_a04", 24, 20, 260, 0.75, 6, 96, 0.04, 3.2, 2.6, grow_min=16),
    Candidate("cg_hyst_s24g16_span20_area260_v75_p6_bridge96_a06", 24, 20, 260, 0.75, 6, 96, 0.06, 3.2, 2.8, grow_min=16),
    Candidate("cg_hyst_s24g14_span20_area260_v75_p6_bridge96_a04", 24, 20, 260, 0.75, 6, 96, 0.04, 3.2, 2.6, grow_min=14),
    Candidate("cg_hyst_s20g12_span20_area260_v75_p6_g8_a12", 20, 20, 260, 0.75, 6, 8, 0.12, 3.2, 3.4, grow_min=12),
    Candidate("cg_hyst_s20g14_span20_area260_v75_p6_g8_a12", 20, 20, 260, 0.75, 6, 8, 0.12, 3.2, 3.4, grow_min=14),
    Candidate("cg_hyst_s22g14_span20_area260_v75_p6_g8_a12", 22, 20, 260, 0.75, 6, 8, 0.12, 3.2, 3.4, grow_min=14),
    Candidate("cg_hyst_s22g16_span20_area260_v75_p6_g8_a12", 22, 20, 260, 0.75, 6, 8, 0.12, 3.2, 3.4, grow_min=16),
    Candidate("cg_hyst_s24g14_span20_area260_v75_p6_g8_a12", 24, 20, 260, 0.75, 6, 8, 0.12, 3.2, 3.4, grow_min=14),
    Candidate("cg_hyst_s24g16_span20_area260_v75_p8_g8_a12", 24, 20, 260, 0.75, 8, 8, 0.12, 3.2, 3.4, grow_min=16),
    Candidate("cg_hyst_s24g18_span20_area260_v75_p8_g8_a12", 24, 20, 260, 0.75, 8, 8, 0.12, 3.2, 3.4, grow_min=18),
    Candidate("cg_hyst_s24g20_span20_area260_v75_p8_g8_a12", 24, 20, 260, 0.75, 8, 8, 0.12, 3.2, 3.4, grow_min=20),
    Candidate("cg_hyst_s28g16_span20_area260_v75_p8_g8_a12", 28, 20, 260, 0.75, 8, 8, 0.12, 3.2, 3.4, grow_min=16),
    Candidate("cg_hyst_s24g16_span18_area220_v75_p8_g8_a10", 24, 18, 220, 0.75, 8, 8, 0.10, 3.0, 3.2, grow_min=16),
    Candidate("cg_hyst_s24g16_span20_area260_v75_p6_g8_a12", 24, 20, 260, 0.75, 6, 8, 0.12, 3.2, 3.4, grow_min=16),
    Candidate("cg_s20_span16_area180_v70_p4_g16_a08", 20, 16, 180, 0.70, 4, 16, 0.08, 2.8, 2.7),
    Candidate("cg_s20_span16_area180_v70_p4_g16_a10", 20, 16, 180, 0.70, 4, 16, 0.10, 2.8, 2.7),
    Candidate("cg_s20_span14_area140_v70_p4_g12_a08", 20, 14, 140, 0.70, 4, 12, 0.08, 2.6, 2.6),
    Candidate("cg_s24_span16_area180_v75_p4_g16_a10", 24, 16, 180, 0.75, 4, 16, 0.10, 2.8, 2.7),
    Candidate("cg_s20_span16_area180_v70_p6_g16_a08", 20, 16, 180, 0.70, 6, 16, 0.08, 2.8, 2.7),
    Candidate("cg_s20_span16_area180_v70_p6_g16_a10", 20, 16, 180, 0.70, 6, 16, 0.10, 2.8, 2.7),
    Candidate("cg_s20_span14_area140_v70_p6_g12_a08", 20, 14, 140, 0.70, 6, 12, 0.08, 2.6, 2.6),
    Candidate("cg_s16_span14_area140_v65_g8_a08", 16, 14, 140, 0.65, 8, 8, 0.08, 2.6, 2.8),
    Candidate("cg_s16_span16_area180_v65_g8_a10", 16, 16, 180, 0.65, 8, 8, 0.10, 2.8, 3.0),
    Candidate("cg_s16_span18_area220_v65_g8_a12", 16, 18, 220, 0.65, 8, 8, 0.12, 3.0, 3.2),
    Candidate("cg_s20_span14_area140_v70_g8_a08", 20, 14, 140, 0.70, 8, 8, 0.08, 2.6, 2.8),
    Candidate("cg_s20_span16_area180_v70_g8_a10", 20, 16, 180, 0.70, 8, 8, 0.10, 2.8, 3.0),
    Candidate("cg_s20_span18_area220_v70_g8_a12", 20, 18, 220, 0.70, 8, 8, 0.12, 3.0, 3.2),
    Candidate("cg_s24_span16_area180_v75_g8_a10", 24, 16, 180, 0.75, 8, 8, 0.10, 2.8, 3.0),
    Candidate("cg_s24_span20_area260_v75_g8_a12", 24, 20, 260, 0.75, 8, 8, 0.12, 3.2, 3.4),
    Candidate("cg_s16_span14_area140_v65_g16_a08", 16, 14, 140, 0.65, 8, 16, 0.08, 2.6, 2.5),
    Candidate("cg_s20_span16_area180_v70_g16_a10", 20, 16, 180, 0.70, 8, 16, 0.10, 2.8, 2.7),
]


def box_area(box: tuple[int, int, int, int]) -> int:
    return max(0, box[2] - box[0]) * max(0, box[3] - box[1])


def clamp_box(
    x0: int,
    y0: int,
    x1: int,
    y1: int,
    width: int,
    height: int,
    pad: int,
) -> tuple[int, int, int, int] | None:
    x0 = max(0, x0 * TILE - pad)
    y0 = max(0, y0 * TILE - pad)
    x1 = min(width, x1 * TILE + pad)
    y1 = min(height, y1 * TILE + pad)
    if x1 <= x0 or y1 <= y0:
        return None
    return x0, y0, x1, y1


def split_position(values: np.ndarray, min_part: int, max_span: int, valley_frac: float, force: bool) -> tuple[int, float] | None:
    if values.size < min_part * 2 + 1:
        return None
    inner = values[min_part:-min_part]
    if inner.size == 0:
        return None
    mean = float(values.mean())
    if mean <= 0.0:
        return None
    offset = int(np.argmin(inner)) + min_part
    ratio = float(values[offset]) / mean
    if ratio <= valley_frac:
        return offset, ratio
    if force and values.size > max_span:
        center = values.size // 2
        lo = max(min_part, center - max(2, max_span // 4))
        hi = min(values.size - min_part, center + max(2, max_span // 4) + 1)
        if lo < hi:
            offset = lo + int(np.argmin(values[lo:hi]))
            return offset, float(values[offset]) / mean
    return None


def forced_projection_boxes(
    active: np.ndarray,
    counts: np.ndarray,
    width: int,
    height: int,
    candidate: Candidate,
) -> list[tuple[int, int, int, int]]:
    structure = np.array([[0, 1, 0], [1, 1, 1], [0, 1, 0]], dtype=np.uint8)
    labels, label_count = ndimage.label(active, structure=structure)
    out: list[tuple[int, int, int, int]] = []

    def append_leaf_box(x0: int, y0: int, x1: int, y1: int) -> None:
        if candidate.emit_active_bbox:
            ys, xs = np.nonzero(active[y0:y1, x0:x1])
            if ys.size == 0:
                return
            x0 = x0 + int(xs.min())
            x1 = x0 + int(xs.max() - xs.min()) + 1
            y0 = y0 + int(ys.min())
            y1 = y0 + int(ys.max() - ys.min()) + 1
        box = clamp_box(x0, y0, x1, y1, width, height, candidate.pad)
        if box is not None:
            out.append(box)

    def emit_or_split(x0: int, y0: int, x1: int, y1: int, depth: int) -> None:
        sub_active = active[y0:y1, x0:x1]
        if int(sub_active.sum()) < candidate.min_tiles:
            return
        tw = x1 - x0
        th = y1 - y0
        too_big = (
            tw > candidate.max_span_tiles
            or th > candidate.max_span_tiles
            or tw * th > candidate.max_area_tiles
        )
        if not too_big or depth >= 10:
            append_leaf_box(x0, y0, x1, y1)
            return

        sub_counts = counts[y0:y1, x0:x1].astype(np.uint32)
        min_x = max(3, min(6, tw // 4))
        min_y = max(3, min(6, th // 4))
        col = split_position(
            sub_counts.sum(axis=0),
            min_x,
            candidate.max_span_tiles,
            candidate.valley_frac,
            candidate.force_split,
        )
        row = split_position(
            sub_counts.sum(axis=1),
            min_y,
            candidate.max_span_tiles,
            candidate.valley_frac,
            candidate.force_split,
        )

        split_axis = ""
        split_at = -1
        if col and row:
            long_x = tw / max(1, candidate.max_span_tiles)
            long_y = th / max(1, candidate.max_span_tiles)
            col_score = col[1] / max(1.0, long_x)
            row_score = row[1] / max(1.0, long_y)
            split_axis, split_at = ("x", col[0]) if col_score <= row_score else ("y", row[0])
        elif col:
            split_axis, split_at = "x", col[0]
        elif row:
            split_axis, split_at = "y", row[0]

        if split_axis == "x":
            emit_or_split(x0, y0, x0 + split_at, y1, depth + 1)
            emit_or_split(x0 + split_at, y0, x1, y1, depth + 1)
        elif split_axis == "y":
            emit_or_split(x0, y0, x1, y0 + split_at, depth + 1)
            emit_or_split(x0, y0 + split_at, x1, y1, depth + 1)
        else:
            append_leaf_box(x0, y0, x1, y1)

    for label in range(1, label_count + 1):
        ys, xs = np.nonzero(labels == label)
        if ys.size < candidate.min_tiles:
            continue
        emit_or_split(int(xs.min()), int(ys.min()), int(xs.max()) + 1, int(ys.max()) + 1, 0)

    return out


def seed_watershed_boxes(
    active: np.ndarray,
    counts: np.ndarray,
    width: int,
    height: int,
    candidate: Candidate,
) -> list[tuple[int, int, int, int]]:
    seed = counts >= candidate.support_min
    structure = np.array([[0, 1, 0], [1, 1, 1], [0, 1, 0]], dtype=np.uint8)
    seed_labels, label_count = ndimage.label(seed, structure=structure)
    if label_count == 0:
        return []

    assigned = np.zeros(seed_labels.shape, dtype=np.int32)
    distance = np.zeros(seed_labels.shape, dtype=np.uint16)
    queue: deque[tuple[int, int]] = deque()
    ys, xs = np.nonzero(seed_labels)
    for y, x in zip(ys.tolist(), xs.tolist()):
        assigned[y, x] = int(seed_labels[y, x])
        queue.append((y, x))

    rows, cols = active.shape
    while queue:
        y, x = queue.popleft()
        label = assigned[y, x]
        next_distance = int(distance[y, x]) + 1
        if candidate.watershed_grow_radius_tiles > 0 and next_distance > candidate.watershed_grow_radius_tiles:
            continue
        for ny, nx in ((y - 1, x), (y + 1, x), (y, x - 1), (y, x + 1)):
            if ny < 0 or ny >= rows or nx < 0 or nx >= cols:
                continue
            if not active[ny, nx] or assigned[ny, nx] != 0:
                continue
            assigned[ny, nx] = label
            distance[ny, nx] = next_distance
            queue.append((ny, nx))

    out: list[tuple[int, int, int, int]] = []
    for label in range(1, label_count + 1):
        ys, xs = np.nonzero(assigned == label)
        if ys.size < candidate.min_tiles:
            continue
        box = clamp_box(int(xs.min()), int(ys.min()), int(xs.max()) + 1, int(ys.max()) + 1, width, height, candidate.pad)
        if box is not None:
            out.append(box)
    return out


def projection_tile_leaves(
    active: np.ndarray,
    counts: np.ndarray,
    candidate: Candidate,
) -> list[tuple[int, int, int, int]]:
    structure = np.array([[0, 1, 0], [1, 1, 1], [0, 1, 0]], dtype=np.uint8)
    labels, label_count = ndimage.label(active, structure=structure)
    out: list[tuple[int, int, int, int]] = []

    def append_leaf(x0: int, y0: int, x1: int, y1: int) -> None:
        if int(active[y0:y1, x0:x1].sum()) >= candidate.min_tiles:
            out.append((x0, y0, x1, y1))

    def emit_or_split(x0: int, y0: int, x1: int, y1: int, depth: int) -> None:
        sub_active = active[y0:y1, x0:x1]
        if int(sub_active.sum()) < candidate.min_tiles:
            return
        tw = x1 - x0
        th = y1 - y0
        too_big = (
            tw > candidate.max_span_tiles
            or th > candidate.max_span_tiles
            or tw * th > candidate.max_area_tiles
        )
        if not too_big or depth >= 10:
            append_leaf(x0, y0, x1, y1)
            return

        sub_counts = counts[y0:y1, x0:x1].astype(np.uint32)
        min_x = max(3, min(6, tw // 4))
        min_y = max(3, min(6, th // 4))
        col = split_position(
            sub_counts.sum(axis=0),
            min_x,
            candidate.max_span_tiles,
            candidate.valley_frac,
            candidate.force_split,
        )
        row = split_position(
            sub_counts.sum(axis=1),
            min_y,
            candidate.max_span_tiles,
            candidate.valley_frac,
            candidate.force_split,
        )

        split_axis = ""
        split_at = -1
        if col and row:
            long_x = tw / max(1, candidate.max_span_tiles)
            long_y = th / max(1, candidate.max_span_tiles)
            col_score = col[1] / max(1.0, long_x)
            row_score = row[1] / max(1.0, long_y)
            split_axis, split_at = ("x", col[0]) if col_score <= row_score else ("y", row[0])
        elif col:
            split_axis, split_at = "x", col[0]
        elif row:
            split_axis, split_at = "y", row[0]

        if split_axis == "x":
            emit_or_split(x0, y0, x0 + split_at, y1, depth + 1)
            emit_or_split(x0 + split_at, y0, x1, y1, depth + 1)
        elif split_axis == "y":
            emit_or_split(x0, y0, x1, y0 + split_at, depth + 1)
            emit_or_split(x0, y0 + split_at, x1, y1, depth + 1)
        else:
            append_leaf(x0, y0, x1, y1)

    for label in range(1, label_count + 1):
        ys, xs = np.nonzero(labels == label)
        if ys.size < candidate.min_tiles:
            continue
        emit_or_split(int(xs.min()), int(ys.min()), int(xs.max()) + 1, int(ys.max()) + 1, 0)
    return out


def seed_projection_watershed_boxes(
    active: np.ndarray,
    counts: np.ndarray,
    width: int,
    height: int,
    candidate: Candidate,
) -> list[tuple[int, int, int, int]]:
    seed = counts >= candidate.support_min
    seed_leaves = projection_tile_leaves(seed, counts, candidate)
    if not seed_leaves:
        return []

    assigned = np.zeros(seed.shape, dtype=np.int32)
    queue: deque[tuple[int, int]] = deque()
    label = 0
    for x0, y0, x1, y1 in seed_leaves:
        ys, xs = np.nonzero(seed[y0:y1, x0:x1])
        if ys.size == 0:
            continue
        label += 1
        for y_rel, x_rel in zip(ys.tolist(), xs.tolist()):
            y = y0 + y_rel
            x = x0 + x_rel
            if assigned[y, x] != 0:
                continue
            assigned[y, x] = label
            queue.append((y, x))

    rows, cols = active.shape
    while queue:
        y, x = queue.popleft()
        label = assigned[y, x]
        for ny, nx in ((y - 1, x), (y + 1, x), (y, x - 1), (y, x + 1)):
            if ny < 0 or ny >= rows or nx < 0 or nx >= cols:
                continue
            if not active[ny, nx] or assigned[ny, nx] != 0:
                continue
            assigned[ny, nx] = label
            queue.append((ny, nx))

    out: list[tuple[int, int, int, int]] = []
    for label_id in range(1, label + 1):
        ys, xs = np.nonzero(assigned == label_id)
        if ys.size < candidate.min_tiles:
            continue
        box = clamp_box(int(xs.min()), int(ys.min()), int(xs.max()) + 1, int(ys.max()) + 1, width, height, candidate.pad)
        if box is not None:
            out.append(box)
    return out


def intersection_area(a: tuple[int, int, int, int], b: tuple[int, int, int, int]) -> int:
    x0 = max(a[0], b[0])
    y0 = max(a[1], b[1])
    x1 = min(a[2], b[2])
    y1 = min(a[3], b[3])
    return max(0, x1 - x0) * max(0, y1 - y0)


def union_box(a: tuple[int, int, int, int], b: tuple[int, int, int, int]) -> tuple[int, int, int, int]:
    return min(a[0], b[0]), min(a[1], b[1]), max(a[2], b[2]), max(a[3], b[3])


def close_enough(a: tuple[int, int, int, int], b: tuple[int, int, int, int], gap: int) -> bool:
    return not (
        a[2] + gap < b[0]
        or b[2] + gap < a[0]
        or a[3] + gap < b[1]
        or b[3] + gap < a[1]
    )


def interval_overlap(a0: int, a1: int, b0: int, b1: int) -> int:
    return max(0, min(a1, b1) - max(a0, b0))


def interval_gap(a0: int, a1: int, b0: int, b1: int) -> int:
    if a1 < b0:
        return b0 - a1
    if b1 < a0:
        return a0 - b1
    return 0


def strict_merge_boxes(
    boxes: list[tuple[int, int, int, int]],
    width: int,
    height: int,
    candidate: Candidate,
) -> list[tuple[int, int, int, int]]:
    if candidate.merge_gap_px <= 0 or len(boxes) <= 1:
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
                if not close_enough(current, other, candidate.merge_gap_px):
                    continue
                merged = union_box(current, other)
                merged_area = box_area(merged)
                if merged_area / max(1, frame_area) > candidate.merge_max_frame_ratio:
                    continue
                min_side = max(1, min(merged[2] - merged[0], merged[3] - merged[1]))
                max_side = max(1, max(merged[2] - merged[0], merged[3] - merged[1]))
                if max_side / min_side > candidate.merge_max_aspect:
                    continue
                before = box_area(current) + box_area(other) - intersection_area(current, other)
                if merged_area / max(1, before) > candidate.merge_max_growth:
                    continue
                current = merged
                used[j] = True
                changed = True
            out.append(current)
        pending = out
    return pending


def aligned_bridge_boxes(
    boxes: list[tuple[int, int, int, int]],
    width: int,
    height: int,
    candidate: Candidate,
) -> list[tuple[int, int, int, int]]:
    if candidate.axis_bridge_px <= 0 or len(boxes) <= 1:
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
                current_w = max(1, current[2] - current[0])
                current_h = max(1, current[3] - current[1])
                other_w = max(1, other[2] - other[0])
                other_h = max(1, other[3] - other[1])
                x_gap = interval_gap(current[0], current[2], other[0], other[2])
                y_gap = interval_gap(current[1], current[3], other[1], other[3])
                x_overlap = interval_overlap(current[0], current[2], other[0], other[2])
                y_overlap = interval_overlap(current[1], current[3], other[1], other[3])
                horizontal_bridge = (
                    x_gap <= candidate.axis_bridge_px
                    and y_overlap >= candidate.axis_bridge_overlap * min(current_h, other_h)
                )
                vertical_bridge = (
                    y_gap <= candidate.axis_bridge_px
                    and x_overlap >= candidate.axis_bridge_overlap * min(current_w, other_w)
                )
                if not horizontal_bridge and not vertical_bridge:
                    continue
                merged = union_box(current, other)
                merged_area = box_area(merged)
                if merged_area / max(1, frame_area) > candidate.merge_max_frame_ratio:
                    continue
                min_side = max(1, min(merged[2] - merged[0], merged[3] - merged[1]))
                max_side = max(1, max(merged[2] - merged[0], merged[3] - merged[1]))
                if max_side / min_side > candidate.merge_max_aspect:
                    continue
                before = box_area(current) + box_area(other) - intersection_area(current, other)
                if merged_area / max(1, before) > candidate.axis_bridge_max_growth:
                    continue
                current = merged
                used[j] = True
                changed = True
            out.append(current)
        pending = out
    return pending


def tile_rect_density(
    counts: np.ndarray,
    active: np.ndarray,
    x0: int,
    y0: int,
    x1: int,
    y1: int,
) -> tuple[float, float]:
    cols = counts.shape[1]
    rows = counts.shape[0]
    tx0 = max(0, min(cols, x0 // TILE))
    ty0 = max(0, min(rows, y0 // TILE))
    tx1 = max(0, min(cols, (x1 + TILE - 1) // TILE))
    ty1 = max(0, min(rows, (y1 + TILE - 1) // TILE))
    area = max(1, (tx1 - tx0) * (ty1 - ty0))
    density = float(counts[ty0:ty1, tx0:tx1].sum()) / area
    active_frac = float(active[ty0:ty1, tx0:tx1].sum()) / area
    return density, active_frac


def bridge_supported(
    a: tuple[int, int, int, int],
    b: tuple[int, int, int, int],
    counts: np.ndarray,
    active: np.ndarray,
    candidate: Candidate,
) -> bool:
    x_gap = interval_gap(a[0], a[2], b[0], b[2])
    y_gap = interval_gap(a[1], a[3], b[1], b[3])
    x_overlap = interval_overlap(a[0], a[2], b[0], b[2])
    y_overlap = interval_overlap(a[1], a[3], b[1], b[3])
    checks: list[tuple[int, int, int, int]] = []
    if x_gap <= candidate.supported_merge_gap_px and y_overlap > 0:
        if a[2] <= b[0]:
            x0, x1 = a[2], b[0]
        elif b[2] <= a[0]:
            x0, x1 = b[2], a[0]
        else:
            x0, x1 = max(a[0], b[0]), min(a[2], b[2])
        checks.append((x0, max(a[1], b[1]), x1, min(a[3], b[3])))
    if y_gap <= candidate.supported_merge_gap_px and x_overlap > 0:
        if a[3] <= b[1]:
            y0, y1 = a[3], b[1]
        elif b[3] <= a[1]:
            y0, y1 = b[3], a[1]
        else:
            y0, y1 = max(a[1], b[1]), min(a[3], b[3])
        checks.append((max(a[0], b[0]), y0, min(a[2], b[2]), y1))
    for x0, y0, x1, y1 in checks:
        if x1 <= x0 or y1 <= y0:
            continue
        density, active_frac = tile_rect_density(counts, active, x0, y0, x1, y1)
        if density >= candidate.supported_merge_density and active_frac >= candidate.supported_merge_active_frac:
            return True
    return False


def supported_merge_boxes(
    boxes: list[tuple[int, int, int, int]],
    width: int,
    height: int,
    counts: np.ndarray,
    active: np.ndarray,
    candidate: Candidate,
) -> list[tuple[int, int, int, int]]:
    if candidate.supported_merge_gap_px <= 0 or len(boxes) <= 1:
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
                merged_area = box_area(merged)
                if merged_area / max(1, frame_area) > candidate.supported_merge_max_frame_ratio:
                    continue
                min_side = max(1, min(merged[2] - merged[0], merged[3] - merged[1]))
                max_side = max(1, max(merged[2] - merged[0], merged[3] - merged[1]))
                if max_side / min_side > candidate.merge_max_aspect:
                    continue
                before = box_area(current) + box_area(other) - intersection_area(current, other)
                if merged_area / max(1, before) > candidate.supported_merge_max_growth:
                    continue
                if not bridge_supported(current, other, counts, active, candidate):
                    continue
                current = merged
                used[j] = True
                changed = True
            out.append(current)
        pending = out
    return pending


def small_union_merge_boxes(
    boxes: list[tuple[int, int, int, int]],
    width: int,
    height: int,
    candidate: Candidate,
) -> list[tuple[int, int, int, int]]:
    if candidate.small_merge_gap_px <= 0 or candidate.small_merge_max_frame_ratio <= 0.0 or len(boxes) <= 1:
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
                if not close_enough(current, other, candidate.small_merge_gap_px):
                    continue
                merged = union_box(current, other)
                merged_area = box_area(merged)
                if merged_area / max(1, frame_area) > candidate.small_merge_max_frame_ratio:
                    continue
                min_side = max(1, min(merged[2] - merged[0], merged[3] - merged[1]))
                max_side = max(1, max(merged[2] - merged[0], merged[3] - merged[1]))
                if max_side / min_side > candidate.merge_max_aspect:
                    continue
                before = box_area(current) + box_area(other) - intersection_area(current, other)
                if merged_area / max(1, before) > candidate.merge_max_growth:
                    continue
                current = merged
                used[j] = True
                changed = True
            out.append(current)
        pending = out
    return pending


def outline_supported(
    box: tuple[int, int, int, int],
    counts: np.ndarray,
    active: np.ndarray,
    candidate: Candidate,
) -> bool:
    cols = counts.shape[1]
    rows = counts.shape[0]
    tx0 = max(0, min(cols, box[0] // TILE))
    ty0 = max(0, min(rows, box[1] // TILE))
    tx1 = max(0, min(cols, (box[2] + TILE - 1) // TILE))
    ty1 = max(0, min(rows, (box[3] + TILE - 1) // TILE))
    if tx1 <= tx0 or ty1 <= ty0:
        return False
    band = 2
    yy, xx = np.mgrid[ty0:ty1, tx0:tx1]
    local_x = xx - tx0
    local_y = yy - ty0
    w = tx1 - tx0
    h = ty1 - ty0
    outline = (
        (local_x < band)
        | (local_y < band)
        | (local_x >= w - band)
        | (local_y >= h - band)
    )
    area = max(1, int(outline.sum()))
    count_sum = float(counts[ty0:ty1, tx0:tx1][outline].sum())
    active_sum = float(active[ty0:ty1, tx0:tx1][outline].sum())
    return (
        count_sum / area >= candidate.outline_merge_density
        and active_sum / area >= candidate.outline_merge_active_frac
    )


def outline_merge_boxes(
    boxes: list[tuple[int, int, int, int]],
    width: int,
    height: int,
    counts: np.ndarray,
    active: np.ndarray,
    candidate: Candidate,
) -> list[tuple[int, int, int, int]]:
    if candidate.outline_merge_gap_px <= 0 or len(boxes) <= 1:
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
                if not close_enough(current, other, candidate.outline_merge_gap_px):
                    continue
                merged = union_box(current, other)
                merged_area = box_area(merged)
                if merged_area / max(1, frame_area) > candidate.outline_merge_max_frame_ratio:
                    continue
                min_side = max(1, min(merged[2] - merged[0], merged[3] - merged[1]))
                max_side = max(1, max(merged[2] - merged[0], merged[3] - merged[1]))
                if max_side / min_side > candidate.merge_max_aspect:
                    continue
                before = box_area(current) + box_area(other) - intersection_area(current, other)
                if merged_area / max(1, before) > candidate.supported_merge_max_growth:
                    continue
                if not outline_supported(merged, counts, active, candidate):
                    continue
                current = merged
                used[j] = True
                changed = True
            out.append(current)
        pending = out
    return pending


def grid_filter_boxes(
    boxes: list[tuple[int, int, int, int]],
    counts: np.ndarray,
    active: np.ndarray,
    candidate: Candidate,
) -> list[tuple[int, int, int, int]]:
    if candidate.min_count_density <= 0.0 and candidate.min_active_frac <= 0.0:
        return boxes
    out: list[tuple[int, int, int, int]] = []
    cols = counts.shape[1]
    rows = counts.shape[0]
    for box in boxes:
        x0, y0, x1, y1 = box
        tx0 = max(0, min(cols, x0 // TILE))
        ty0 = max(0, min(rows, y0 // TILE))
        tx1 = max(0, min(cols, (x1 + TILE - 1) // TILE))
        ty1 = max(0, min(rows, (y1 + TILE - 1) // TILE))
        area = max(1, (tx1 - tx0) * (ty1 - ty0))
        density = float(counts[ty0:ty1, tx0:tx1].sum()) / area
        active_frac = float(active[ty0:ty1, tx0:tx1].sum()) / area
        if density < candidate.min_count_density:
            continue
        if active_frac < candidate.min_active_frac:
            continue
        out.append(box)
    return out


def final_split_large_boxes(
    boxes: list[tuple[int, int, int, int]],
    width: int,
    height: int,
    counts: np.ndarray,
    active: np.ndarray,
    candidate: Candidate,
) -> list[tuple[int, int, int, int]]:
    if candidate.final_split_frame_ratio <= 0.0:
        return boxes
    frame_area = width * height
    out: list[tuple[int, int, int, int]] = []
    split_candidate = Candidate(
        name=f"{candidate.name}_final",
        support_min=candidate.support_min,
        max_span_tiles=candidate.max_span_tiles,
        max_area_tiles=candidate.max_area_tiles,
        valley_frac=candidate.valley_frac,
        pad=candidate.pad,
        merge_gap_px=0,
        merge_max_frame_ratio=candidate.merge_max_frame_ratio,
        merge_max_aspect=candidate.merge_max_aspect,
        merge_max_growth=candidate.merge_max_growth,
        min_tiles=candidate.min_tiles,
        force_split=False,
    )
    for box in boxes:
        if box_area(box) / max(1, frame_area) <= candidate.final_split_frame_ratio:
            out.append(box)
            continue
        box_w = max(1, box[2] - box[0])
        box_h = max(1, box[3] - box[1])
        box_aspect = max(box_w, box_h) / max(1, min(box_w, box_h))
        if box_aspect < candidate.final_split_min_aspect:
            out.append(box)
            continue
        tx0 = max(0, min(counts.shape[1], box[0] // TILE))
        ty0 = max(0, min(counts.shape[0], box[1] // TILE))
        tx1 = max(0, min(counts.shape[1], (box[2] + TILE - 1) // TILE))
        ty1 = max(0, min(counts.shape[0], (box[3] + TILE - 1) // TILE))
        if tx1 <= tx0 or ty1 <= ty0:
            out.append(box)
            continue
        leaves = projection_tile_leaves(active[ty0:ty1, tx0:tx1], counts[ty0:ty1, tx0:tx1], split_candidate)
        if len(leaves) <= 1:
            out.append(box)
            continue
        replacement: list[tuple[int, int, int, int]] = []
        split_pad = candidate.final_split_pad if candidate.final_split_pad > 0 else candidate.pad
        for lx0, ly0, lx1, ly1 in leaves:
            leaf = clamp_box(tx0 + lx0, ty0 + ly0, tx0 + lx1, ty0 + ly1, width, height, split_pad)
            if leaf is not None:
                replacement.append(leaf)
        if len(replacement) <= 1:
            out.append(box)
        else:
            out.extend(replacement)
    return out


def clean_boxes(
    boxes: list[tuple[int, int, int, int]],
    width: int,
    height: int,
    candidate: Candidate,
    counts: np.ndarray | None = None,
    active: np.ndarray | None = None,
) -> list[tuple[int, int, int, int]]:
    boxes = exp.dedupe_boxes(boxes)
    boxes = exp.remove_contained_child_boxes(
        boxes,
        width,
        height,
        candidate.contain_ratio,
        candidate.contain_parent_max_frame_ratio,
        0.0,
    )
    if candidate.supported_merge_gap_px > 0:
        if counts is None or active is None:
            raise ValueError("supported merge needs counts and active")
        boxes = supported_merge_boxes(boxes, width, height, counts, active, candidate)
    else:
        boxes = strict_merge_boxes(boxes, width, height, candidate)
    if candidate.outline_merge_gap_px > 0:
        if counts is None or active is None:
            raise ValueError("outline merge needs counts and active")
        boxes = outline_merge_boxes(boxes, width, height, counts, active, candidate)
    boxes = small_union_merge_boxes(boxes, width, height, candidate)
    boxes = aligned_bridge_boxes(boxes, width, height, candidate)
    boxes = exp.remove_contained_child_boxes(
        boxes,
        width,
        height,
        candidate.contain_ratio,
        candidate.contain_parent_max_frame_ratio,
        0.0,
    )
    if candidate.final_split_frame_ratio > 0.0:
        if counts is None or active is None:
            raise ValueError("final split needs counts and active")
        boxes = final_split_large_boxes(boxes, width, height, counts, active, candidate)
        boxes = exp.remove_contained_child_boxes(
            boxes,
            width,
            height,
            candidate.contain_ratio,
            candidate.contain_parent_max_frame_ratio,
            0.0,
        )
        boxes = exp.dedupe_boxes(boxes)
    return boxes


def active_grid_for_candidate(counts: np.ndarray, candidate: Candidate) -> np.ndarray:
    if candidate.grow_min <= 0 or candidate.grow_min >= candidate.support_min:
        return counts >= candidate.support_min

    grow = counts >= candidate.grow_min
    seed = counts >= candidate.support_min
    structure = np.array([[0, 1, 0], [1, 1, 1], [0, 1, 0]], dtype=np.uint8)
    labels, label_count = ndimage.label(grow, structure=structure)
    if label_count == 0:
        return grow
    seed_labels = np.unique(labels[seed])
    keep = np.zeros((label_count + 1,), dtype=bool)
    keep[seed_labels[seed_labels > 0]] = True
    return keep[labels]


def score_boxes_against_oracle(
    boxes: list[tuple[int, int, int, int]],
    labels: np.ndarray,
    tag_pixels: np.ndarray,
) -> dict[str, int | float]:
    valid = tag_pixels > 0
    tags_total = int(valid.sum())
    if tags_total == 0:
        return {
            "oracle_tight_tags_total": 0,
            "oracle_single_roi90": 0,
            "oracle_single_roi99": 0,
            "oracle_best_cover_sum": 0.0,
            "oracle_tight_score_sum": 0.0,
            "oracle_area_ratio90_sum": 0.0,
            "oracle_area_ratio90_count": 0,
            "oracle_area_ratio90_max": 0.0,
        }

    best_cover = np.zeros(tag_pixels.shape[0], dtype=np.float64)
    best_tight_score = np.zeros(tag_pixels.shape[0], dtype=np.float64)
    best_area_ratio90 = np.full(tag_pixels.shape[0], np.inf, dtype=np.float64)

    for box in boxes:
        x0, y0, x1, y1 = box
        area = box_area(box)
        if area <= 0:
            continue
        roi_labels = labels[y0:y1, x0:x1]
        hit = roi_labels[roi_labels > 0].astype(np.int64) - 1
        if hit.size == 0:
            continue
        counts = np.bincount(hit, minlength=tag_pixels.shape[0])[: tag_pixels.shape[0]]
        for tag_index in np.nonzero(counts)[0]:
            tag_area = int(tag_pixels[tag_index])
            if tag_area <= 0:
                continue
            cover = float(counts[tag_index]) / tag_area
            area_ratio = float(area) / tag_area
            # A giant ROI that happens to cover a tag should score poorly even
            # when recall is high. The exponential term makes dead space hurt.
            tight_score = (cover**12) * math.exp(-0.12 * max(0.0, area_ratio - 1.0))
            best_cover[tag_index] = max(best_cover[tag_index], cover)
            best_tight_score[tag_index] = max(best_tight_score[tag_index], tight_score)
            if cover >= 0.90:
                best_area_ratio90[tag_index] = min(best_area_ratio90[tag_index], area_ratio)

    covered90 = valid & (best_cover >= 0.90)
    covered99 = valid & (best_cover >= 0.99)
    finite_area = valid & np.isfinite(best_area_ratio90)
    return {
        "oracle_tight_tags_total": tags_total,
        "oracle_single_roi90": int(covered90.sum()),
        "oracle_single_roi99": int(covered99.sum()),
        "oracle_best_cover_sum": float(best_cover[valid].sum()),
        "oracle_tight_score_sum": float(best_tight_score[valid].sum()),
        "oracle_area_ratio90_sum": float(best_area_ratio90[finite_area].sum()),
        "oracle_area_ratio90_count": int(finite_area.sum()),
        "oracle_area_ratio90_max": float(best_area_ratio90[finite_area].max()) if finite_area.any() else 0.0,
    }


def summarize_countgrid(rows: list[dict[str, str | int | float]]) -> dict[str, str | int | float]:
    summary = exp.summarize(rows)
    tags_total = max(1.0, sum(float(row["oracle_tight_tags_total"]) for row in rows))
    single90 = sum(float(row["oracle_single_roi90"]) for row in rows)
    area_count = max(1.0, sum(float(row["oracle_area_ratio90_count"]) for row in rows))
    summary.update(
        {
            "oracle_single_roi90_rate": single90 / tags_total,
            "oracle_single_roi_misses90": int(tags_total - single90),
            "oracle_single_roi99_rate": sum(float(row["oracle_single_roi99"]) for row in rows) / tags_total,
            "oracle_avg_best_cover": sum(float(row["oracle_best_cover_sum"]) for row in rows) / tags_total,
            "oracle_avg_tight_score": sum(float(row["oracle_tight_score_sum"]) for row in rows) / tags_total,
            "oracle_avg_area_ratio90": sum(float(row["oracle_area_ratio90_sum"]) for row in rows) / area_count,
            "oracle_max_area_ratio90": max(float(row["oracle_area_ratio90_max"]) for row in rows),
        }
    )
    return summary


def draw_colored(
    gray: np.ndarray,
    label: str,
    candidate: str,
    golden: list[tuple[int, int, int, int]],
    boxes: list[tuple[int, int, int, int]],
) -> Image.Image:
    image = Image.fromarray(gray, mode="L").convert("RGB")
    draw = ImageDraw.Draw(image, "RGBA")
    for index, box in enumerate(boxes):
        color = exp.PALETTE[index % len(exp.PALETTE)] if hasattr(exp, "PALETTE") else (0, 255, 255)
        draw.rectangle((box[0], box[1], box[2] - 1, box[3] - 1), fill=(*color, 32), outline=(*color, 255), width=3)
    for box in golden:
        draw.rectangle((box[0], box[1], box[2] - 1, box[3] - 1), outline=(255, 255, 255, 255), width=2)
        draw.rectangle((box[0] + 2, box[1] + 2, box[2] - 3, box[3] - 3), outline=(0, 0, 0, 255), width=1)
    draw.rectangle((0, 0, min(image.width, 960), 30), fill=(0, 0, 0, 220))
    draw.text((6, 7), f"{label} {candidate} roi={len(boxes)} colored=roi white=gold", fill=(255, 255, 255, 255))
    return image


def contact_sheet(images: list[Image.Image], columns: int, thumb_width: int, path: Path) -> None:
    thumbs = []
    for image in images:
        scale = thumb_width / image.width
        thumbs.append(image.resize((thumb_width, max(1, round(image.height * scale))), Image.Resampling.LANCZOS))
    row_heights = [max(img.height for img in thumbs[i : i + columns]) for i in range(0, len(thumbs), columns)]
    sheet = Image.new("RGB", (columns * thumb_width, sum(row_heights)), (20, 20, 20))
    y = 0
    for row_index, row_height in enumerate(row_heights):
        for column, image in enumerate(thumbs[row_index * columns : (row_index + 1) * columns]):
            sheet.paste(image, (column * thumb_width, y))
        y += row_height
    path.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(path)


def main() -> None:
    FRAME_DIR.mkdir(parents=True, exist_ok=True)
    frames = rq.load_frame_summary(ROOT / "frame_summary.csv")
    per_frame: list[dict[str, str | int | float]] = []
    boxes_cache: dict[str, dict[str, list[tuple[int, int, int, int]]]] = {candidate.name: {} for candidate in CANDIDATES}

    for label, info in frames.items():
        gray = np.fromfile(RAW / f"{label}.gray.raw", dtype=np.uint8).reshape(info.height, info.width)
        detections = ROOT / "frames" / label / "detections.csv"
        oracle, expected_boxes, oracle_labels, tag_pixels = rq.build_oracle(info.width, info.height, detections)
        golden = fo.parse_boxes(detections, info.width, info.height)
        raw_mask = rq.tilemean_mask(gray, exp.FASTEDGE)
        counts = fo.exact_counts_from_mask(raw_mask)

        for candidate in CANDIDATES:
            active = active_grid_for_candidate(counts, candidate)
            if candidate.box_mode == "seed_watershed":
                boxes = seed_watershed_boxes(active, counts, info.width, info.height, candidate)
            elif candidate.box_mode == "seed_projection_watershed":
                boxes = seed_projection_watershed_boxes(active, counts, info.width, info.height, candidate)
            else:
                boxes = forced_projection_boxes(active, counts, info.width, info.height, candidate)
            boxes = clean_boxes(boxes, info.width, info.height, candidate, counts, active)
            boxes = grid_filter_boxes(boxes, counts, active, candidate)
            roi_mask = rq.boxes_to_mask(info.width, info.height, boxes)
            score = rq.score_roi(roi_mask, oracle, expected_boxes, oracle_labels, tag_pixels, len(boxes))
            oracle_tight = score_boxes_against_oracle(boxes, oracle_labels, tag_pixels)
            shape = exp.region_shape_metrics(boxes, golden, info.width, info.height)
            per_frame.append(
                {
                    "label": label,
                    "variant": candidate.name,
                    "mask_evidence": int(counts.sum()),
                    "active_tiles": int(active.sum()),
                    **score,
                    **oracle_tight,
                    **shape,
                }
            )
            boxes_cache[candidate.name][label] = boxes

    summary = [
        summarize_countgrid([row for row in per_frame if row["variant"] == candidate.name])
        for candidate in CANDIDATES
    ]
    summary.sort(
        key=lambda row: (
            int(row["tag_misses90"]),
            int(row["oracle_single_roi_misses90"]),
            -float(row["oracle_avg_tight_score"]),
            float(row["max_roi_frame_ratio"]),
        )
    )

    OUT.mkdir(parents=True, exist_ok=True)
    with (OUT / "countgrid_roi_scores_per_frame.csv").open("w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(per_frame[0].keys()))
        writer.writeheader()
        writer.writerows(per_frame)
    with (OUT / "countgrid_roi_scores_summary.csv").open("w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(summary[0].keys()))
        writer.writeheader()
        writer.writerows(summary)

    top_names = [str(row["variant"]) for row in summary[:4]]
    for name in top_names:
        images = []
        for label, info in frames.items():
            gray = np.fromfile(RAW / f"{label}.gray.raw", dtype=np.uint8).reshape(info.height, info.width)
            detections = ROOT / "frames" / label / "detections.csv"
            golden = fo.parse_boxes(detections, info.width, info.height)
            image = draw_colored(gray, label, name, golden, boxes_cache[name][label])
            images.append(image)
            image.save(FRAME_DIR / f"{label}_{name}_colored_roi_overlay.png")
        contact_sheet(images, 4, 640, OUT / f"{name}_colored_roi_overlay_sheet.png")

    print(OUT)
    for row in summary[:10]:
        print(row)


if __name__ == "__main__":
    main()
