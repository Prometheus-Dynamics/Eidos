#!/usr/bin/env python3
"""Cross-build and run the reproducible Myra operation matrix on a aarch64 board.

The benchmark payload is published atomically only after local and remote
SHA-256 verification. The remote runner requires the performance governor,
restores the previous governors on exit, and emits one raw CSV per exact Cargo
feature profile. Only the Python standard library is required locally.
"""

from __future__ import annotations

import argparse
import csv
import datetime as dt
import hashlib
import math
import os
import platform
import re
import shlex
import shutil
import statistics
import subprocess
import sys
import tarfile
import textwrap
import time
from collections import defaultdict
from dataclasses import dataclass
from pathlib import Path, PurePosixPath
from typing import Iterable, Sequence


TARGET = "aarch64-unknown-linux-gnu"
TARGET_CPU = "cortex-a76"
RUSTFLAGS = f"-C target-cpu={TARGET_CPU}"
DEFAULT_REMOTE_ROOT = "/tmp/eidos-myra-ops-aarch64"
FULL_MATRIX_NAMED_OPERATION_VARIANTS = 130
FULL_MATRIX_CELL_COUNT = 1_482
IN_PLACE_RESET_BANK_CAPACITY = 4
RAW_FIELDS = (
    "implementation",
    "category",
    "operation",
    "input_format",
    "output_format",
    "reference_kind",
    "semantic_status",
    "semantic_note",
    "sample",
    "batch",
    "elapsed_ns",
    "ns_per_iter",
    "mpix_per_s",
    "input_width",
    "input_height",
    "output_width",
    "output_height",
    "checksum",
)
# Memory columns appended by the runners at csv_schema_version=3. They are
# only populated in bench-myra-opencv5-matrix.py's separate --heap pass, never
# in timing samples, so this script requires them empty and drops them.
HEAP_FIELDS = (
    "heap_allocs",
    "heap_alloc_bytes",
    "heap_peak_extra_bytes",
    "heap_retained_bytes",
    "heap_setup_bytes",
)
RUNNER_FIELDS = (*RAW_FIELDS, *HEAP_FIELDS)
ROUTE_SIDECAR_FIELDS = (
    "schema_version",
    "compiled_profile",
    "target_arch",
    "portable_simd_compiled",
    "x86_compiled",
    "neon_compiled",
    "rayon_compiled",
    "backend_precedence",
    "category",
    "public_crate",
    "public_operation",
    "configured_variant",
    "input_format",
    "output_format",
    "route_contract_variant",
    "operation_id",
    "selected_path",
    "selected_backend",
    "selected_backend_axis",
    "selected_executor",
    "worker_threads",
    "capture_phase",
    "capture_count",
    "timed",
    "coverage_evaluation",
)
REFERENCE_KINDS = frozenset(
    {
        "opencv_primitive",
        "opencv_primitive_pipeline",
        "opencv_conversion_plus_primitive",
        "opencv_conversion_plus_pipeline",
        "no_direct_equivalent",
    }
)
REFERENCE_KIND_VOCABULARY = "|".join(
    (
        "opencv_primitive",
        "opencv_primitive_pipeline",
        "opencv_conversion_plus_primitive",
        "opencv_conversion_plus_pipeline",
        "no_direct_equivalent",
    )
)
LUMA_OPERATIONS = (
    "threshold_fixed_64",
    "threshold_fixed_128",
    "threshold_fixed_192",
    "threshold_otsu",
    "threshold_triangle",
    "threshold_adaptive_mean_block7_c5",
    "threshold_adaptive_mean_radius8_c5",
    "threshold_adaptive_gaussian_block7_c5",
    "box_blur_3x3",
    "box_blur_5x5",
    "box_blur_7x7",
    "gaussian_binomial_3x3",
    "gaussian_binomial_5x5",
    "gaussian_binomial_7x7",
    "median_3x3_clamp",
    "median_5x5_clamp",
    "median_7x7_clamp",
    "sharpen_cross_3x3_clamp",
    "sobel_l1_div4",
    "prewitt_l1_div3",
    "scharr_l1_div16",
    "laplacian_cross_abs",
    "roberts_l1",
    "bilateral_disc_3x3_sigma_space1p5_color16",
)
LUMA_ARITHMETIC_OPERATIONS = (
    "grayscale_absdiff_shifted_replicate_1px",
    "grayscale_add_saturating_shifted_replicate_1px",
    "grayscale_subtract_saturating_shifted_replicate_1px",
    "grayscale_min_shifted_replicate_1px",
    "grayscale_max_shifted_replicate_1px",
)
LUMA_ADJUST_OPERATIONS = (
    "equalize_histogram",
    "lut_invert",
    "gamma_correction_0p5",
    "gamma_correction_2p0",
    "log_intensity_gain10",
    "log_intensity_gain100",
    "contrast_stretch_32_224",
    "minmax_normalize",
)
COLOR_ADJUST_OPERATION = "color_adjust_brightness8_contrast1p05"
COLORSPACE_OPERATIONS = (
    "rgb_to_hsv",
    "hsv_to_rgb",
    "rgb_to_ycbcr",
    "ycbcr_to_rgb",
    "rgb_to_lab",
    "lab_to_rgb",
)
PYRAMID_OPERATION = "build_pyramid"
SHARPEN_OPERATIONS = ("unsharp_mask", "high_boost_sharpen")
GEOMETRY_OPERATIONS = (
    "resize_nearest_half",
    "resize_area_half_2x2",
    "resize_linear_half",
    "resize_nearest_quarter",
    "resize_area_quarter_4x4",
    "resize_nearest_double",
    "resize_linear_double",
    "flip_horizontal",
    "flip_vertical",
    "flip_both",
    "rotate_90",
    "rotate_180",
    "rotate_270",
    "center_crop_half",
    "warp_affine_translate_nearest_replicate",
    "warp_affine_translate_linear_replicate",
    "warp_affine_shear_nearest_replicate",
    "warp_affine_shear_linear_replicate",
    "warp_perspective_keystone_nearest_replicate",
    "warp_perspective_keystone_linear_replicate",
    "remap_checker_offset_nearest_replicate",
    "remap_checker_offset_linear_replicate",
    "warp_affine_shear_linear_fixed_replicate",
    "warp_perspective_keystone_linear_fixed_replicate",
    "remap_checker_offset_linear_fixed_replicate",
)
MORPHOLOGY_OPERATIONS = (
    "morphology_erode_binary_3x3",
    "morphology_dilate_binary_3x3",
    "morphology_open_binary_3x3",
    "morphology_close_binary_3x3",
    "morphology_gradient_binary_3x3",
    "morphology_tophat_binary_3x3",
    "morphology_blackhat_binary_3x3",
    "morphology_erode_binary_5x5",
    "morphology_dilate_binary_5x5",
    "morphology_open_binary_5x5",
    "morphology_close_binary_5x5",
    "morphology_gradient_binary_5x5",
    "morphology_tophat_binary_5x5",
    "morphology_blackhat_binary_5x5",
)
MASK_COMBINE_OPERATIONS = (
    "mask_and_shifted",
    "mask_or_shifted",
    "mask_xor_shifted",
    "mask_subtract_shifted",
)
FILTER_OPERATIONS = (
    "convolve_luma_f32_emboss3x3_offset128_clamp",
    "local_min_radius2_clamp",
    "local_max_radius2_clamp",
    "local_range_radius2_clamp",
    "speckle_radius1_threshold16_clamp",
    "difference_of_gaussians_radius1_radius2_clamp",
    "laplacian_of_gaussian_radius1_clamp",
)
CLAHE_OPERATIONS = (
    "clahe_tile8x8_clip4",
    "clahe64_tile8x8_clip4_bitshift2",
)
GRAYSCALE_MORPHOLOGY_OPERATIONS = (
    "grayscale_morphology_erode_3x3",
    "grayscale_morphology_dilate_3x3",
    "grayscale_morphology_gradient_3x3",
)
MOTION_STATELESS_OPERATIONS = (
    "frame_difference_threshold16_absolute",
    "threshold_difference_low16_high32_hysteresis3x3",
    "motion_trail_add32_decay4",
    "heatmap_fade_decay8",
    "motion_highlight_replace_red",
    "motion_highlight_source_over_red",
    "motion_highlight_additive_red",
)
MOTION_BACKGROUND_OPERATIONS = (
    "running_average_background_alpha0p05_threshold16",
    "running_variance_background_alpha0p05_variance0p05_sigma3_threshold16",
)
MASK_TOPOLOGY_OPERATIONS = (
    "mask_copy",
    "distance_transform_l1",
    "distance_transform_cityblock",
    "distance_transform_chessboard",
    "distance_transform_l2",
    "hit_or_miss_vertical_line3x3",
    "flood_fill_seeded_center",
    "clear_border",
    "fill_holes",
)
EXPECTED_OPERATIONS = (
    *LUMA_OPERATIONS,
    *FILTER_OPERATIONS,
    *CLAHE_OPERATIONS,
    "color_to_luma_rec601",
    *LUMA_ARITHMETIC_OPERATIONS,
    *LUMA_ADJUST_OPERATIONS,
    COLOR_ADJUST_OPERATION,
    *COLORSPACE_OPERATIONS,
    PYRAMID_OPERATION,
    *SHARPEN_OPERATIONS,
    *GEOMETRY_OPERATIONS,
    *MORPHOLOGY_OPERATIONS,
    "mask_invert",
    *MASK_COMBINE_OPERATIONS,
    *GRAYSCALE_MORPHOLOGY_OPERATIONS,
    "absdiff_shifted_replicate_1px",
    *MOTION_STATELESS_OPERATIONS,
    *MOTION_BACKGROUND_OPERATIONS,
    "channel_swap",
    "in_place_channel_swap",
    "threshold_color_luma64_192",
    *MASK_TOPOLOGY_OPERATIONS,
    "merge_masks_shifted",
    "apply_mask_luma128",
    "mask_downscale_half_floor",
    "remove_small_noise_area16",
)
LUMA_FORMATS = (
    "R8",
    "GREY",
    "NV12",
    "YUYV",
    "RG24",
    "RGB3",
    "BGR3",
    "BG24",
    "RGBA",
    "BGRA",
)
LUMA_OUTPUT_FORMATS = ("R8", "GREY")
PACKED_FORMATS = ("RG24", "RGB3", "BGR3", "BG24", "RGBA", "BGRA")
DIRECT_FORMATS = (*LUMA_OUTPUT_FORMATS, *PACKED_FORMATS)
CELL_KEY_FIELDS = ("category", "operation", "input_format", "output_format")
CellKey = tuple[str, str, str, str]


@dataclass(frozen=True)
class Profile:
    name: str
    features: tuple[str, ...]
    rayon: bool

    @property
    def cargo_features(self) -> str:
        return ",".join(self.features)

    @property
    def expected_implementation(self) -> str:
        return f"eidos-{self.name}"

    def threads(self, rayon_threads: int) -> int:
        return rayon_threads if self.rayon else 1


PROFILES = (
    Profile("scalar", (), False),
    Profile("rayon", ("rayon",), True),
    Profile("simd", ("simd",), False),
    Profile("simd+rayon", ("simd", "rayon"), True),
    Profile("neon", ("neon",), False),
    Profile("neon+rayon", ("neon", "rayon"), True),
    Profile("simd+neon", ("simd", "neon"), False),
    Profile("simd+neon+rayon", ("simd", "neon", "rayon"), True),
)


def full_expected_cells() -> frozenset[CellKey]:
    cells: set[CellKey] = set()
    for operation in LUMA_OPERATIONS:
        for input_format in LUMA_FORMATS:
            for output_format in LUMA_OUTPUT_FORMATS:
                cells.add(("luma", operation, input_format, output_format))
    for operation in FILTER_OPERATIONS:
        for input_format in LUMA_FORMATS:
            for output_format in LUMA_OUTPUT_FORMATS:
                cells.add(("filter", operation, input_format, output_format))
    for operation in CLAHE_OPERATIONS:
        for format_name in LUMA_OUTPUT_FORMATS:
            cells.add(("filter", operation, format_name, format_name))
    for operation in LUMA_ARITHMETIC_OPERATIONS:
        for input_format in LUMA_FORMATS:
            for output_format in LUMA_OUTPUT_FORMATS:
                cells.add(
                    (
                        "luma_arithmetic",
                        operation,
                        input_format,
                        output_format,
                    )
                )
    for operation in LUMA_ADJUST_OPERATIONS:
        for format_name in LUMA_OUTPUT_FORMATS:
            cells.add(("luma_adjust", operation, format_name, format_name))
    for format_name in PACKED_FORMATS:
        cells.add(
            (
                "color_adjust",
                COLOR_ADJUST_OPERATION,
                format_name,
                format_name,
            )
        )
    for input_format in PACKED_FORMATS:
        for output_format in LUMA_OUTPUT_FORMATS:
            cells.add(
                (
                    "color_to_luma",
                    "color_to_luma_rec601",
                    input_format,
                    output_format,
                )
            )
    for operation in COLORSPACE_OPERATIONS:
        for input_format in PACKED_FORMATS:
            for output_format in PACKED_FORMATS:
                cells.add(
                    ("colorspace", operation, input_format, output_format)
                )
    for input_format in LUMA_FORMATS:
        cells.add(("pyramid", PYRAMID_OPERATION, input_format, "R8"))
    for operation in SHARPEN_OPERATIONS:
        for format_name in LUMA_OUTPUT_FORMATS:
            cells.add(("sharpen", operation, format_name, format_name))
    for operation in GEOMETRY_OPERATIONS:
        for format_name in DIRECT_FORMATS:
            cells.add(("geometry", operation, format_name, format_name))
    for operation in MORPHOLOGY_OPERATIONS:
        for input_format in LUMA_OUTPUT_FORMATS:
            for output_format in LUMA_OUTPUT_FORMATS:
                cells.add(("morphology", operation, input_format, output_format))
    for format_name in LUMA_OUTPUT_FORMATS:
        cells.add(("mask", "mask_invert", format_name, format_name))
    for operation in MASK_COMBINE_OPERATIONS:
        for input_format in LUMA_OUTPUT_FORMATS:
            for output_format in LUMA_OUTPUT_FORMATS:
                cells.add(("mask", operation, input_format, output_format))
    for operation in GRAYSCALE_MORPHOLOGY_OPERATIONS:
        for input_format in LUMA_OUTPUT_FORMATS:
            for output_format in LUMA_OUTPUT_FORMATS:
                cells.add(("mask", operation, input_format, output_format))
    for input_format in LUMA_FORMATS:
        for output_format in LUMA_OUTPUT_FORMATS:
            cells.add(
                ("motion", "absdiff_shifted_replicate_1px", input_format, output_format)
            )
            cells.add(
                (
                    "motion",
                    "frame_difference_threshold16_absolute",
                    input_format,
                    output_format,
                )
            )
            cells.add(
                (
                    "motion",
                    "threshold_difference_low16_high32_hysteresis3x3",
                    input_format,
                    output_format,
                )
            )
            for operation in MOTION_BACKGROUND_OPERATIONS:
                cells.add(("motion", operation, input_format, output_format))
    for input_format in LUMA_OUTPUT_FORMATS:
        for output_format in LUMA_OUTPUT_FORMATS:
            cells.add(
                (
                    "motion",
                    "motion_trail_add32_decay4",
                    input_format,
                    output_format,
                )
            )
    for format_name in LUMA_OUTPUT_FORMATS:
        cells.add(
            ("motion", "heatmap_fade_decay8", format_name, format_name)
        )
    for operation in (
        "motion_highlight_replace_red",
        "motion_highlight_source_over_red",
        "motion_highlight_additive_red",
    ):
        for format_name in PACKED_FORMATS:
            cells.add(("motion", operation, format_name, format_name))
    for input_format in PACKED_FORMATS:
        for output_format in PACKED_FORMATS:
            cells.add(("channel_swap", "channel_swap", input_format, output_format))
    for format_name in PACKED_FORMATS:
        cells.add(
            ("channel_swap_in_place", "in_place_channel_swap", format_name, format_name)
        )
    for input_format in PACKED_FORMATS:
        for output_format in LUMA_OUTPUT_FORMATS:
            cells.add(
                ("color_mask", "threshold_color_luma64_192", input_format, output_format)
            )
    for operation in MASK_TOPOLOGY_OPERATIONS:
        for format_name in LUMA_OUTPUT_FORMATS:
            cells.add(("mask_topology", operation, format_name, format_name))
    for format_name in LUMA_OUTPUT_FORMATS:
        cells.add(("mask_merge", "merge_masks_shifted", format_name, format_name))
        for operation in ("mask_downscale_half_floor", "remove_small_noise_area16"):
            cells.add(("mask_cleanup", operation, format_name, format_name))
    for format_name in PACKED_FORMATS:
        cells.add(("color_apply_mask", "apply_mask_luma128", format_name, format_name))
    if len(EXPECTED_OPERATIONS) != FULL_MATRIX_NAMED_OPERATION_VARIANTS:
        raise AssertionError("aarch64 board operation manifest count is stale")
    if len(cells) != FULL_MATRIX_CELL_COUNT:
        raise AssertionError("aarch64 board operation/format manifest count is stale")
    return frozenset(cells)


EXPECTED_CELLS = full_expected_cells()


def selected_operations(raw: str) -> tuple[str, ...]:
    return (
        tuple(part.strip() for part in raw.split(",")) if raw else EXPECTED_OPERATIONS
    )


def selected_expected_cells(raw: str) -> frozenset[CellKey]:
    operations = frozenset(selected_operations(raw))
    return frozenset(cell for cell in EXPECTED_CELLS if cell[1] in operations)


@dataclass(frozen=True)
class SourceSnapshot:
    aggregate_sha256: str
    entries: tuple[tuple[str, str, int], ...]


@dataclass(frozen=True)
class BinaryRecord:
    profile: Profile
    path: Path
    sha256: str
    size: int
    threads: int
    command: tuple[str, ...]


def positive_int(raw: str) -> int:
    value = int(raw)
    if value <= 0:
        raise argparse.ArgumentTypeError("must be greater than zero")
    return value


def nonnegative_int(raw: str) -> int:
    value = int(raw)
    if value < 0:
        raise argparse.ArgumentTypeError("must be non-negative")
    return value


def positive_float(raw: str) -> float:
    value = float(raw)
    if not math.isfinite(value) or value <= 0.0:
        raise argparse.ArgumentTypeError("must be finite and greater than zero")
    return value


def bench_output_root() -> Path:
    configured = os.environ.get("EIDOS_BENCH_OUTPUT_ROOT") or "/tmp"
    return Path(configured).expanduser().resolve()


def parse_args(repo_root: Path) -> argparse.Namespace:
    timestamp = dt.datetime.now(dt.timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    parser = argparse.ArgumentParser(
        description=(
            "Cross-build eight exact AArch64 profiles of the 130-variant/1482-cell "
            "Myra operation matrix, publish them atomically to a aarch64 board, run the "
            "calibrated suite, and archive all evidence."
        )
    )
    parser.add_argument("--input", type=Path, default=repo_root / "Myra.jpg")
    parser.add_argument(
        "--output-dir",
        type=Path,
        default=(
            bench_output_root()
            / "eidos-bench"
            / "myra-ops-bench"
            / f"aarch64-{timestamp}"
        ),
        help=(
            "exact output directory (default: EIDOS_BENCH_OUTPUT_ROOT/eidos-bench/"
            "myra-ops-bench, or /tmp/eidos-bench/... when unset)"
        ),
    )
    parser.add_argument(
        "--host",
        default=os.environ.get("EIDOS_AARCH64_HOST", ""),
        help="SSH target root@<board>, required (default: $EIDOS_AARCH64_HOST)",
    )
    parser.add_argument(
        "--remote-root",
        default=os.environ.get("EIDOS_AARCH64_MYRA_REMOTE_ROOT", DEFAULT_REMOTE_ROOT),
        help=f"remote staging root (default: {DEFAULT_REMOTE_ROOT})",
    )
    parser.add_argument("--rayon-threads", type=positive_int, default=4)
    parser.add_argument("--samples", type=positive_int, default=20)
    parser.add_argument("--warmup", type=nonnegative_int, default=3)
    parser.add_argument("--min-sample-ms", type=positive_float, default=100.0)
    parser.add_argument("--max-batch", type=positive_int, default=1_048_576)
    parser.add_argument(
        "--operations",
        default="",
        help="optional exact operation-ID CSV passed unchanged to every profile",
    )
    parser.add_argument(
        "--route-sidecar",
        action="store_true",
        help=(
            "capture strict post-sample route telemetry for every profile; all "
            "selected cells must have registered typed route contracts"
        ),
    )
    parser.add_argument(
        "--source-stability-seconds",
        type=nonnegative_int,
        default=10,
        help="quiet source interval required before cross-build starts (default: 10)",
    )
    parser.add_argument("--build-timeout", type=positive_int, default=7_200)
    parser.add_argument("--remote-timeout", type=positive_int, default=14_400)
    parser.add_argument("--transfer-timeout", type=positive_int, default=1_800)
    parser.add_argument("--connect-timeout", type=positive_int, default=10)
    parser.add_argument(
        "--build-cpus",
        default=os.environ.get("EIDOS_AARCH64_BUILD_CPUSET", ""),
        help=(
            "optional Linux CPU-list for the local Cross launcher and container "
            "(for example 0-9,11-23; default: EIDOS_AARCH64_BUILD_CPUSET or unrestricted)"
        ),
    )
    parser.add_argument(
        "--plain-ssh",
        action="store_true",
        help="ignore EIDOS_AARCH64_PASS and use plain SSH authentication",
    )
    parser.add_argument(
        "--keep-remote",
        action="store_true",
        help="retain the verified payload and result archive on the aarch64 board",
    )
    parser.add_argument(
        "--keep-build-dir",
        action="store_true",
        help="retain the isolated local Cargo target directory",
    )
    parser.add_argument(
        "--dry-run",
        action="store_true",
        help="validate and print the exact plan without building, connecting, or writing",
    )
    return parser.parse_args()


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as source:
        for block in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def require_input_hash(path: Path, expected: str, context: str) -> None:
    actual = sha256_file(path)
    if actual != expected:
        raise RuntimeError(
            f"benchmark input changed {context}; discard this run "
            f"(before={expected}, after={actual})"
        )


def source_candidates(repo_root: Path) -> list[Path]:
    candidates: set[Path] = set()
    for name in (
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain",
        "rust-toolchain.toml",
    ):
        path = repo_root / name
        if path.is_file():
            candidates.add(path)
    for directory in (
        repo_root / ".cargo",
        repo_root / "crates",
        repo_root / "tools" / "fastedge-env",
    ):
        if directory.is_dir():
            candidates.update(
                path
                for path in directory.rglob("*")
                if path.is_file()
                and "target" not in path.relative_to(directory).parts
                and "__pycache__" not in path.relative_to(directory).parts
            )
    for directory, patterns in (
        (repo_root / "scripts", ("*.py", "*.sh")),
        (repo_root / "tools", ("*.cpp", "*.cc", "*.c", "*.h", "*.hpp")),
    ):
        if directory.is_dir():
            for pattern in patterns:
                candidates.update(
                    path for path in directory.glob(pattern) if path.is_file()
                )
    return sorted(candidates)


def parse_cpu_set(value: str) -> frozenset[int]:
    if not value:
        return frozenset()
    if not re.fullmatch(r"[0-9]+(?:-[0-9]+)?(?:,[0-9]+(?:-[0-9]+)?)*", value):
        raise ValueError(
            "--build-cpus must be a canonical Linux CPU-list such as 0-9,11-23"
        )
    cpus: set[int] = set()
    for part in value.split(","):
        bounds = part.split("-", 1)
        first = int(bounds[0], 10)
        last = int(bounds[-1], 10)
        if first > last:
            raise ValueError(f"--build-cpus contains a descending range: {part}")
        cpus.update(range(first, last + 1))
    if not cpus:
        raise ValueError("--build-cpus must select at least one CPU")
    if hasattr(os, "sched_getaffinity"):
        unavailable = cpus - os.sched_getaffinity(0)
        if unavailable:
            raise ValueError(
                f"--build-cpus selects unavailable controller CPUs: {sorted(unavailable)}"
            )
    return frozenset(cpus)


def source_snapshot(repo_root: Path) -> SourceSnapshot:
    entries: list[tuple[str, str, int]] = []
    aggregate = hashlib.sha256()
    for path in source_candidates(repo_root):
        relative = path.relative_to(repo_root).as_posix()
        digest = sha256_file(path)
        size = path.stat().st_size
        entries.append((digest, relative, size))
        aggregate.update(relative.encode("utf-8"))
        aggregate.update(b"\0")
        aggregate.update(digest.encode("ascii"))
        aggregate.update(b"\0")
        aggregate.update(str(size).encode("ascii"))
        aggregate.update(b"\n")
    return SourceSnapshot(aggregate.hexdigest(), tuple(entries))


def write_source_manifest(path: Path, snapshot: SourceSnapshot) -> None:
    with path.open("w", encoding="utf-8") as output:
        output.write(f"# aggregate_sha256={snapshot.aggregate_sha256}\n")
        output.write("# fields=sha256,size,path\n")
        for digest, relative, size in snapshot.entries:
            output.write(f"{digest}  {size}  {relative}\n")


def require_stable_source(
    repo_root: Path, expected: SourceSnapshot, context: str
) -> SourceSnapshot:
    current = source_snapshot(repo_root)
    if current.aggregate_sha256 != expected.aggregate_sha256:
        raise RuntimeError(
            f"workspace source changed {context}; discard this run and retry from a "
            f"stable tree (before={expected.aggregate_sha256}, "
            f"after={current.aggregate_sha256})"
        )
    return current


def command_output(command: Sequence[str], cwd: Path | None = None) -> str:
    try:
        result = subprocess.run(
            command,
            cwd=cwd,
            text=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            check=False,
            timeout=30,
        )
    except (OSError, subprocess.TimeoutExpired):
        return "unknown"
    output = " ".join(result.stdout.split())
    return output if result.returncode == 0 and output else "unknown"


def git_output(repo_root: Path, *arguments: str) -> str:
    return command_output(("git", *arguments), cwd=repo_root)


def build_command(profile: Profile, build_cpus: str = "") -> tuple[str, ...]:
    command = [
        "cross",
        "build",
        "--locked",
        "--release",
        "--target",
        TARGET,
        "--no-default-features",
        "-p",
        "eidos-benches",
        "--bin",
        "myra_ops_matrix",
    ]
    if profile.features:
        command.extend(("--features", profile.cargo_features))
    if build_cpus:
        command[:0] = ["taskset", "-c", build_cpus]
    return tuple(command)


def validate_aarch64_elf(path: Path) -> None:
    header = path.read_bytes()[:20]
    if len(header) < 20 or header[:4] != b"\x7fELF":
        raise RuntimeError(f"cross-built output is not ELF: {path}")
    if header[4] != 2:
        raise RuntimeError(f"cross-built output is not ELF64: {path}")
    byteorder = "little" if header[5] == 1 else "big" if header[5] == 2 else ""
    if not byteorder:
        raise RuntimeError(f"cross-built output has invalid ELF byte order: {path}")
    machine = int.from_bytes(header[18:20], byteorder=byteorder)
    if machine != 183:
        raise RuntimeError(
            f"cross-built output is not AArch64 ELF (e_machine={machine}): {path}"
        )


def build_profiles(
    args: argparse.Namespace,
    repo_root: Path,
    output_dir: Path,
    payload_dir: Path,
    build_dir: Path,
    source: SourceSnapshot,
) -> list[BinaryRecord]:
    build_logs = output_dir / "build_logs"
    binary_dir = payload_dir / "bin"
    build_logs.mkdir(parents=True)
    binary_dir.mkdir(parents=True)
    source_date_epoch = git_output(repo_root, "show", "-s", "--format=%ct", "HEAD")
    if not source_date_epoch.isdigit():
        source_date_epoch = "0"

    environment = os.environ.copy()
    environment.pop("CARGO_ENCODED_RUSTFLAGS", None)
    environment.update(
        {
            "CARGO_INCREMENTAL": "0",
            "CARGO_PROFILE_RELEASE_CODEGEN_UNITS": "1",
            "CARGO_PROFILE_RELEASE_LTO": "fat",
            "CARGO_PROFILE_RELEASE_OPT_LEVEL": "3",
            "CARGO_TARGET_DIR": str(build_dir),
            "RUSTFLAGS": RUSTFLAGS,
            "SOURCE_DATE_EPOCH": source_date_epoch,
        }
    )
    if args.build_cpus:
        container_opts = environment.get("CROSS_CONTAINER_OPTS", "")
        if re.search(r"(?:^|\s)--cpuset-cpus(?:=|\s)", container_opts):
            raise RuntimeError(
                "CROSS_CONTAINER_OPTS already supplies --cpuset-cpus; use only "
                "--build-cpus/EIDOS_AARCH64_BUILD_CPUSET so the recorded build plan is unambiguous"
            )
        environment["CROSS_CONTAINER_OPTS"] = (
            f"{container_opts} --cpuset-cpus={args.build_cpus}"
        ).strip()
    records: list[BinaryRecord] = []
    for profile in PROFILES:
        command = build_command(profile, args.build_cpus)
        log_path = build_logs / f"{profile.name}.log"
        print(f"Building {profile.name}: {shlex.join(command)}", flush=True)
        with log_path.open("w", encoding="utf-8") as log:
            log.write(f"command={shlex.join(command)}\n")
            log.write(f"RUSTFLAGS={RUSTFLAGS}\n")
            log.write("CARGO_PROFILE_RELEASE_LTO=fat\n")
            log.write(f"controller_build_cpuset={args.build_cpus or 'unrestricted'}\n")
            log.write(
                f"CROSS_CONTAINER_OPTS={environment.get('CROSS_CONTAINER_OPTS', '')}\n"
            )
            log.flush()
            result = subprocess.run(
                command,
                cwd=repo_root,
                env=environment,
                text=True,
                stdout=log,
                stderr=subprocess.STDOUT,
                check=False,
                timeout=args.build_timeout,
            )
        if result.returncode != 0:
            raise RuntimeError(f"cross build failed for {profile.name}; see {log_path}")
        built = build_dir / TARGET / "release" / "myra_ops_matrix"
        if not built.is_file():
            raise RuntimeError(f"cross build did not produce {built}")
        validate_aarch64_elf(built)
        destination = binary_dir / f"myra_ops_matrix-{profile.name}"
        shutil.copyfile(built, destination)
        destination.chmod(0o755)
        validate_aarch64_elf(destination)
        records.append(
            BinaryRecord(
                profile=profile,
                path=destination,
                sha256=sha256_file(destination),
                size=destination.stat().st_size,
                threads=profile.threads(args.rayon_threads),
                command=command,
            )
        )
        require_stable_source(repo_root, source, f"while building {profile.name}")
    return records


def write_build_manifest(
    path: Path, records: Sequence[BinaryRecord], build_cpus: str
) -> None:
    fields = (
        "profile",
        "features",
        "threads",
        "target",
        "target_cpu",
        "rustflags",
        "controller_build_cpuset",
        "cross_container_cpuset",
        "release_lto",
        "binary",
        "binary_size",
        "binary_sha256",
        "command",
    )
    with path.open("w", newline="", encoding="utf-8") as output:
        writer = csv.DictWriter(output, fieldnames=fields)
        writer.writeheader()
        for record in records:
            writer.writerow(
                {
                    "profile": record.profile.name,
                    "features": record.profile.cargo_features or "none",
                    "threads": record.threads,
                    "target": TARGET,
                    "target_cpu": TARGET_CPU,
                    "rustflags": RUSTFLAGS,
                    "controller_build_cpuset": build_cpus or "unrestricted",
                    "cross_container_cpuset": build_cpus or "unrestricted",
                    "release_lto": "fat",
                    "binary": record.path.name,
                    "binary_size": record.size,
                    "binary_sha256": record.sha256,
                    "command": shlex.join(record.command),
                }
            )


def remote_runner_source() -> str:
    return textwrap.dedent(
        r"""
        #!/usr/bin/env bash
        set -euo pipefail

        run_dir="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
        samples="$1"
        warmup="$2"
        min_sample_ms="$3"
        max_batch="$4"
        rayon_threads="$5"
        operations="$6"
        route_sidecar="$7"

        mkdir -p "$run_dir/raw" "$run_dir/routes" "$run_dir/logs" "$run_dir/state"
        (cd "$run_dir" && sha256sum -c upload_manifest.sha256) \
          > "$run_dir/state/payload_before.txt"
        {
          echo "samples=$samples"
          echo "warmup=$warmup"
          echo "min_sample_ms=$min_sample_ms"
          echo "max_batch=$max_batch"
          echo "rayon_threads=$rayon_threads"
          echo "operations=${operations:-all}"
          echo "route_sidecar=$route_sidecar"
          echo "full_matrix_named_operation_variants=130"
          echo "full_matrix_cell_count=1482"
          echo "profile_order=scalar,rayon,simd,simd+rayon,neon,neon+rayon,simd+neon,simd+neon+rayon"
        } > "$run_dir/run_parameters.txt"

        if [[ -r /proc/device-tree/model ]]; then
          device_model="$(tr -d '\000' < /proc/device-tree/model)"
        else
          device_model="$(awk -F: '/^Model[[:space:]]*:/ {
            sub(/^[[:space:]]+/, "", $2); print $2; exit
          }' /proc/cpuinfo 2>/dev/null)"
        fi

        {
          echo "hostname=$(hostname 2>/dev/null || true)"
          uname -a 2>/dev/null || true
          echo "nproc=$(nproc 2>/dev/null || true)"
          echo "device_model=$device_model"
          lscpu 2>/dev/null || true
          echo "--- /proc/cpuinfo ---"
          cat /proc/cpuinfo 2>/dev/null || true
          echo "--- kernel command line ---"
          cat /proc/cmdline 2>/dev/null || true
          echo "--- firmware ---"
          vcgencmd version 2>/dev/null || true
        } > "$run_dir/device_info.txt"

        machine="$(uname -m)"
        if [[ "$machine" != aarch64 && "$machine" != arm64 ]]; then
          echo "expected an AArch64 aarch64 board, found machine=$machine" >&2
          exit 1
        fi
        if [[ -z "$device_model" ]]; then
          echo "cannot verify aarch64 board identity from device-tree or /proc/cpuinfo" >&2
          exit 1
        fi
        if [[ "$device_model" != *"Compute Module 5"* ]]; then
          echo "expected a Raspberry Pi Compute Module 5, found: $device_model" >&2
          exit 1
        fi
        available_cpus="$(nproc)"
        if ((available_cpus < rayon_threads)); then
          echo "rayon thread count $rayon_threads exceeds $available_cpus available CPUs" >&2
          exit 1
        fi

        shopt -s nullglob
        governor_files=(/sys/devices/system/cpu/cpufreq/policy*/scaling_governor)
        if ((${#governor_files[@]} == 0)); then
          echo "no cpufreq scaling_governor files found" >&2
          exit 1
        fi
        : > "$run_dir/state/governor_before.tsv"
        for governor_file in "${governor_files[@]}"; do
          printf '%s\t%s\n' "$governor_file" "$(cat "$governor_file")" \
            >> "$run_dir/state/governor_before.tsv"
        done

        restore_governors() {
          local suite_status=$?
          local restore_status=0
          set +e
          : > "$run_dir/state/governor_after_restore.tsv"
          while IFS=$'\t' read -r governor_file original; do
            [[ -n "$governor_file" ]] || continue
            if ! printf '%s' "$original" > "$governor_file"; then
              restore_status=1
            fi
            observed="$(cat "$governor_file" 2>/dev/null)"
            [[ "$observed" == "$original" ]] || restore_status=1
            printf '%s\t%s\n' "$governor_file" "$observed" \
              >> "$run_dir/state/governor_after_restore.tsv"
          done < "$run_dir/state/governor_before.tsv"
          trap - EXIT
          if ((suite_status != 0)); then
            exit "$suite_status"
          fi
          exit "$restore_status"
        }
        trap restore_governors EXIT

        for governor_file in "${governor_files[@]}"; do
          printf performance > "$governor_file"
        done

        check_governors() {
          local label="$1"
          local output="$run_dir/state/governor_${label}.tsv"
          : > "$output"
          for governor_file in "${governor_files[@]}"; do
            value="$(cat "$governor_file")"
            printf '%s\t%s\n' "$governor_file" "$value" >> "$output"
            if [[ "$value" != performance ]]; then
              echo "governor check failed for $governor_file: $value" >&2
              return 1
            fi
          done
        }
        check_governors active

        snapshot_state() {
          local label="$1"
          {
            echo "unix_timestamp=$(date +%s)"
            for path in /sys/class/thermal/thermal_zone*/temp; do
              [[ -r "$path" ]] && echo "$path=$(cat "$path")"
            done
            for path in /sys/devices/system/cpu/cpufreq/policy*/scaling_cur_freq; do
              [[ -r "$path" ]] && echo "$path=$(cat "$path")"
            done
            vcgencmd measure_temp 2>/dev/null || true
            vcgencmd measure_clock arm 2>/dev/null || true
            vcgencmd get_throttled 2>/dev/null || true
          } > "$run_dir/state/${label}.txt"
        }

        run_profile() {
          local profile="$1"
          local threads="$2"
          local binary="$run_dir/bin/myra_ops_matrix-$profile"
          local partial="$run_dir/raw/$profile.csv.partial"
          local final="$run_dir/raw/$profile.csv"
          local log="$run_dir/logs/$profile.log"
          local route_partial="$run_dir/routes/$profile.csv.partial"
          local route_final="$run_dir/routes/$profile.csv"
          [[ -x "$binary" ]] || { echo "missing binary: $binary" >&2; return 1; }
          check_governors "before_${profile//+/_}"
          snapshot_state "before_${profile//+/_}"
          rm -f "$partial" "$final" "$route_partial" "$route_final"
          command=(
            "$binary"
            --input "$run_dir/input/Myra.jpg"
            --csv-out "$partial"
            --samples "$samples"
            --warmup "$warmup"
            --min-sample-ms "$min_sample_ms"
            --max-batch "$max_batch"
          )
          if [[ -n "$operations" ]]; then
            command+=(--operations "$operations")
          fi
          if [[ "$route_sidecar" == true ]]; then
            command+=(--route-sidecar-out "$route_partial")
          fi
          {
            printf 'command='
            printf '%q ' "${command[@]}"
            printf '\nRAYON_NUM_THREADS=%q\n' "$threads"
          } > "$log"
          env RAYON_NUM_THREADS="$threads" OMP_NUM_THREADS=1 \
            OPENBLAS_NUM_THREADS=1 "${command[@]}" >> "$log" 2>&1
          [[ -s "$partial" ]] || { echo "empty CSV for $profile" >&2; return 1; }
          mv "$partial" "$final"
          if [[ "$route_sidecar" == true ]]; then
            [[ -s "$route_partial" ]] || {
              echo "empty route sidecar for $profile" >&2
              return 1
            }
            mv "$route_partial" "$route_final"
          fi
          snapshot_state "after_${profile//+/_}"
          check_governors "after_${profile//+/_}"
        }

        run_profile scalar 1
        run_profile rayon "$rayon_threads"
        run_profile simd 1
        run_profile simd+rayon "$rayon_threads"
        run_profile neon 1
        run_profile neon+rayon "$rayon_threads"
        run_profile simd+neon 1
        run_profile simd+neon+rayon "$rayon_threads"
        check_governors complete
        (cd "$run_dir" && sha256sum -c upload_manifest.sha256) \
          > "$run_dir/state/payload_after.txt"
        date -u +%Y-%m-%dT%H:%M:%SZ > "$run_dir/suite_complete"
        """
    ).lstrip()


def write_binary_hashes(path: Path, records: Sequence[BinaryRecord]) -> None:
    with path.open("w", encoding="utf-8") as output:
        for record in records:
            output.write(f"{record.sha256}  bin/{record.path.name}\n")


def write_payload_manifest(payload_dir: Path) -> Path:
    path = payload_dir / "upload_manifest.sha256"
    files = sorted(
        candidate
        for candidate in payload_dir.rglob("*")
        if candidate.is_file() and candidate != path
    )
    with path.open("w", encoding="utf-8") as output:
        for candidate in files:
            relative = candidate.relative_to(payload_dir).as_posix()
            output.write(f"{sha256_file(candidate)}  {relative}\n")
    return path


def create_deterministic_tar(source_dir: Path, destination: Path) -> None:
    with tarfile.open(destination, "w", format=tarfile.PAX_FORMAT) as archive:
        for path in sorted(
            candidate for candidate in source_dir.rglob("*") if candidate.is_file()
        ):
            relative = path.relative_to(source_dir).as_posix()
            info = archive.gettarinfo(str(path), arcname=relative)
            info.uid = 0
            info.gid = 0
            info.uname = "root"
            info.gname = "root"
            info.mtime = 0
            info.mode = 0o755 if os.access(path, os.X_OK) else 0o644
            with path.open("rb") as source:
                archive.addfile(info, source)


def validate_remote_value(value: str, label: str, pattern: str) -> None:
    if not re.fullmatch(pattern, value):
        raise ValueError(f"unsafe {label}: {value!r}")


def validate_remote_host(value: str) -> None:
    validate_remote_value(value, "host", r"[A-Za-z0-9_.@:\[\]-]+")
    if value.startswith("-"):
        raise ValueError(f"unsafe host: {value!r}")


def normalize_remote_root(value: str) -> str:
    validate_remote_value(value, "remote root", r"/[A-Za-z0-9_./-]+")
    normalized = value.rstrip("/")
    if not normalized or normalized == "/":
        raise ValueError("--remote-root must not resolve to /")
    components = normalized.split("/")[1:]
    if any(component in ("", ".", "..") for component in components):
        raise ValueError(
            "--remote-root must be a canonical absolute path without empty, . or .. "
            "components"
        )
    return normalized


class Remote:
    def __init__(self, args: argparse.Namespace) -> None:
        validate_remote_host(args.host)
        password = "" if args.plain_ssh else os.environ.get("EIDOS_AARCH64_PASS", "root")
        self.host = args.host
        self.remote_root = normalize_remote_root(args.remote_root)
        self.password = password
        self.environment = os.environ.copy()
        if password:
            self.environment["SSHPASS"] = password
        options = [
            "-o",
            "StrictHostKeyChecking=no",
            "-o",
            "UserKnownHostsFile=/dev/null",
            "-o",
            "LogLevel=ERROR",
            "-o",
            f"ConnectTimeout={args.connect_timeout}",
            "-o",
            "ServerAliveInterval=15",
            "-o",
            "ServerAliveCountMax=8",
        ]
        prefix = ["sshpass", "-e"] if password else []
        self.ssh_prefix = (*prefix, "ssh", *options, self.host)
        self.scp_prefix = (*prefix, "scp", "-O", *options)
        self.remote_timeout = args.remote_timeout
        self.transfer_timeout = args.transfer_timeout

    @property
    def auth_mode(self) -> str:
        return "sshpass-environment" if self.password else "plain-ssh"

    def run(
        self,
        command: str,
        *,
        check: bool = True,
        timeout: int | None = None,
    ) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            (*self.ssh_prefix, command),
            env=self.environment,
            text=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            check=check,
            timeout=timeout or self.remote_timeout,
        )

    def run_to_log(self, command: str, path: Path) -> int:
        with path.open("w", encoding="utf-8") as output:
            result = subprocess.run(
                (*self.ssh_prefix, command),
                env=self.environment,
                text=True,
                stdout=output,
                stderr=subprocess.STDOUT,
                check=False,
                timeout=self.remote_timeout,
            )
        return result.returncode

    def upload(self, source: Path, remote_path: str) -> None:
        subprocess.run(
            (*self.scp_prefix, str(source), f"{self.host}:{remote_path}"),
            env=self.environment,
            check=True,
            timeout=self.transfer_timeout,
        )

    def download(self, remote_path: str, destination: Path) -> None:
        subprocess.run(
            (*self.scp_prefix, f"{self.host}:{remote_path}", str(destination)),
            env=self.environment,
            check=True,
            timeout=self.transfer_timeout,
        )


def publish_payload(
    remote: Remote, run_id: str, payload_tar: Path, payload_sha256: str
) -> str:
    root = remote.remote_root
    final = f"{root}/{run_id}"
    partial = f"{root}/{run_id}.partial"
    uploading = f"{root}/{run_id}.payload.tar.uploading"
    uploaded = f"{root}/{run_id}.payload.tar"
    setup = (
        f"mkdir -p {shlex.quote(root)} && "
        f"rm -rf {shlex.quote(final)} {shlex.quote(partial)} && "
        f"rm -f {shlex.quote(uploading)} {shlex.quote(uploaded)}"
    )
    remote.run(setup)
    remote.upload(payload_tar, uploading)
    publish = textwrap.dedent(
        f"""\
        set -e
        actual=$(sha256sum {shlex.quote(uploading)} | awk '{{print $1}}')
        test "$actual" = {shlex.quote(payload_sha256)}
        mv {shlex.quote(uploading)} {shlex.quote(uploaded)}
        mkdir {shlex.quote(partial)}
        tar -xf {shlex.quote(uploaded)} -C {shlex.quote(partial)}
        (cd {shlex.quote(partial)} && sha256sum -c upload_manifest.sha256) \
          > {shlex.quote(partial)}/upload_verification.txt
        printf '%s  %s\n' "$actual" {shlex.quote(Path(uploaded).name)} \
          > {shlex.quote(partial)}/remote_payload_tar.sha256
        chmod +x {shlex.quote(partial)}/remote_run.sh {shlex.quote(partial)}/bin/*
        mv {shlex.quote(partial)} {shlex.quote(final)}
        rm -f {shlex.quote(uploaded)}
        """
    )
    remote.run(publish)
    return final


def run_remote_suite(
    remote: Remote, remote_dir: str, args: argparse.Namespace, log_path: Path
) -> int:
    command = [
        "bash",
        f"{remote_dir}/remote_run.sh",
        str(args.samples),
        str(args.warmup),
        str(args.min_sample_ms),
        str(args.max_batch),
        str(args.rayon_threads),
        args.operations,
        str(args.route_sidecar).lower(),
    ]
    return remote.run_to_log(shlex.join(command), log_path)


def pull_remote_results(
    remote: Remote, remote_dir: str, run_id: str, output_dir: Path
) -> tuple[Path, str]:
    archive = f"{remote.remote_root}/{run_id}.results.tar"
    make_archive = textwrap.dedent(
        f"""\
        set -e
        cd {shlex.quote(remote_dir)}
        set --
        for item in raw routes logs state device_info.txt run_parameters.txt suite_complete \
          upload_verification.txt remote_payload_tar.sha256; do
          test ! -e "$item" || set -- "$@" "$item"
        done
        test "$#" -gt 0
        tar -cf {shlex.quote(archive)} "$@"
        sha256sum {shlex.quote(archive)} | awk '{{print $1}}'
        """
    )
    result = remote.run(make_archive)
    match = re.findall(r"\b[0-9a-f]{64}\b", result.stdout)
    if not match:
        raise RuntimeError("aarch64 board did not return a result-archive SHA-256")
    expected = match[-1]
    partial = output_dir / "aarch64_results.tar.partial"
    final = output_dir / "aarch64_results.tar"
    remote.download(archive, partial)
    actual = sha256_file(partial)
    if actual != expected:
        raise RuntimeError(
            f"aarch64 board result archive hash mismatch (remote={expected}, local={actual})"
        )
    partial.replace(final)
    return final, expected


def extract_tar_safely(archive_path: Path, destination: Path) -> None:
    destination.mkdir(parents=True, exist_ok=False)
    root = destination.resolve()
    with tarfile.open(archive_path, "r") as archive:
        for member in archive.getmembers():
            member_path = PurePosixPath(member.name)
            if member_path.is_absolute() or ".." in member_path.parts:
                raise RuntimeError(f"unsafe path in result archive: {member.name}")
            if member.issym() or member.islnk() or member.isdev():
                raise RuntimeError(f"unsafe member in result archive: {member.name}")
            target = (destination / member.name).resolve()
            if target != root and root not in target.parents:
                raise RuntimeError(f"result archive escapes destination: {member.name}")
        archive.extractall(destination)


def read_raw_csv(
    path: Path,
    args: argparse.Namespace,
    profile: Profile,
    input_sha256: str,
    expected_cells: frozenset[CellKey],
) -> list[dict[str, str]]:
    metadata: dict[str, str] = {}
    data_lines: list[str] = []
    with path.open(newline="", encoding="utf-8") as source:
        for line in source:
            if not line.strip():
                continue
            if line.startswith("#"):
                entry = line[1:].strip()
                if "=" in entry:
                    key, value = entry.split("=", 1)
                    metadata[key] = value
            else:
                data_lines.append(line)
    reader = csv.DictReader(data_lines)
    if tuple(reader.fieldnames or ()) != RUNNER_FIELDS:
        raise RuntimeError(f"unexpected CSV schema in {path}: {reader.fieldnames}")
    rows = list(reader)
    for row in rows:
        populated = [field for field in HEAP_FIELDS if row.get(field) != ""]
        if populated:
            raise RuntimeError(f"timing CSV {path} carries heap measurements: {populated}")
    rows = [{field: row.get(field) for field in RAW_FIELDS} for row in rows]
    if not rows:
        raise RuntimeError(f"benchmark CSV contains no rows: {path}")

    expected_metadata = {
        "format": "eidos-myra-opencv5-matrix-v2",
        "csv_schema_version": "3",
        "heap_counter": "absent",
        "reference_kind_vocabulary": REFERENCE_KIND_VOCABULARY,
        "implementation": profile.expected_implementation,
        "runner": "crates/benches/src/bin/myra_ops_matrix.rs",
        "input_sha256": input_sha256,
        "samples": str(args.samples),
        "warmup_iterations": str(args.warmup),
        "min_sample_time_ns": str(round(args.min_sample_ms * 1_000_000.0)),
        "max_batch": str(args.max_batch),
        "in_place_reset_bank_capacity": str(IN_PLACE_RESET_BANK_CAPACITY),
        "in_place_batch_timing": (
            "logical batch split into reset-bank chunks; reset copies excluded "
            "and timed chunk durations summed"
        ),
        "in_place_checksum": "independent reset plus one apply plus hash",
        "motion_mask_predicate": "absdiff(myra_luma,shifted_replicate_x1_y1)>8",
        "motion_highlighter_alpha": "preserved",
        "motion_background_config": (
            "one initialized Myra model plus one shifted-frame update;"
            "average_alpha0.05_threshold16;variance_alpha0.05_mean_alpha0.05_"
            "initial16_sigma3_threshold16;luma_prefer_native;"
            "update_adapt_always;shadow_disabled"
        ),
        "motion_background_reset": (
            "initial model construction excluded;shifted-frame conversion, model update, "
            "and output mask timed"
        ),
        "motion_background_checksum": (
            "output mask after one update;updated floating-point model state is not hashed"
        ),
        "full_matrix_named_operation_variants": str(
            FULL_MATRIX_NAMED_OPERATION_VARIANTS
        ),
        "full_matrix_cell_count": str(FULL_MATRIX_CELL_COUNT),
        "route_sidecar_enabled": str(args.route_sidecar).lower(),
        "route_sidecar_rows": str(len(expected_cells) if args.route_sidecar else 0),
        "route_telemetry_timed": "false",
        "result_rows": str(len(expected_cells) * args.samples),
    }
    for key, expected in expected_metadata.items():
        actual = metadata.get(key)
        if actual != expected:
            raise RuntimeError(
                f"{path} metadata {key!r} differs from the run plan: "
                f"expected={expected!r}, actual={actual!r}"
            )
    for key in ("motion_mask_active_pixels", "motion_mask_fnv1a64"):
        value = metadata.get(key, "")
        if not value.isdecimal() or int(value, 10) <= 0:
            raise RuntimeError(f"{path} metadata {key!r} is missing or invalid: {value!r}")
    return rows


def read_route_sidecar_csv(
    path: Path,
    profile: Profile,
    expected_cells: frozenset[CellKey],
) -> list[dict[str, str]]:
    with path.open(newline="", encoding="utf-8") as source:
        reader = csv.DictReader(source)
        if tuple(reader.fieldnames or ()) != ROUTE_SIDECAR_FIELDS:
            raise RuntimeError(
                f"unexpected route-sidecar schema in {path}: {reader.fieldnames}"
            )
        rows = list(reader)
    keys = {
        (
            row["category"],
            row["configured_variant"],
            row["input_format"],
            row["output_format"],
        )
        for row in rows
    }
    if len(rows) != len(keys) or keys != expected_cells:
        raise RuntimeError(
            f"{path} route cells differ from the selected matrix: "
            f"missing={sorted(expected_cells - keys)}, "
            f"unexpected={sorted(keys - expected_cells)}"
        )
    for row in rows:
        if (
            row["compiled_profile"] != profile.name
            or row["target_arch"] != "aarch64"
            or row["capture_phase"] != "post-samples-metrics-snapshot"
            or row["capture_count"] != "1"
            or row["timed"] != "false"
            or row["coverage_evaluation"] != "not-evaluated"
        ):
            raise RuntimeError(f"invalid route-sidecar provenance in {path}: {row}")
    return rows


def validate_raw_row(
    args: argparse.Namespace,
    profile: Profile,
    row: dict[str, str],
    row_number: int,
) -> None:
    context = f"{profile.name} CSV row {row_number}"
    if None in row or any(row.get(field) is None for field in RAW_FIELDS):
        raise RuntimeError(f"{context} has a missing or extra field")
    if row["implementation"] != profile.expected_implementation:
        raise RuntimeError(
            f"{context} reports implementation {row['implementation']!r}; "
            f"expected {profile.expected_implementation!r}"
        )
    if not re.fullmatch(r"[A-Za-z0-9_.-]+", row["operation"]):
        raise RuntimeError(f"{context} has an unsafe operation ID")
    for field in ("category", "input_format", "output_format"):
        if not re.fullmatch(r"[A-Za-z0-9_.-]+", row[field]):
            raise RuntimeError(f"{context} has an unsafe {field}")
    if "\0" in row["semantic_status"] or "\0" in row["semantic_note"]:
        raise RuntimeError(f"{context} has invalid semantic metadata")
    if row["reference_kind"] not in REFERENCE_KINDS:
        raise RuntimeError(
            f"{context} has invalid or unspecified reference_kind "
            f"{row['reference_kind']!r}"
        )

    integer_fields = (
        "sample",
        "batch",
        "elapsed_ns",
        "input_width",
        "input_height",
        "output_width",
        "output_height",
        "checksum",
    )
    integers: dict[str, int] = {}
    for field in integer_fields:
        try:
            integers[field] = int(row[field], 10)
        except ValueError as error:
            raise RuntimeError(f"{context} has a non-integer {field}") from error
    if integers["sample"] < 0 or integers["sample"] >= args.samples:
        raise RuntimeError(f"{context} has an out-of-range sample ID")
    if integers["batch"] <= 0 or integers["batch"] > args.max_batch:
        raise RuntimeError(f"{context} has an out-of-range batch")
    if integers["elapsed_ns"] <= 0:
        raise RuntimeError(f"{context} has a non-positive elapsed_ns")
    for field in ("input_width", "input_height", "output_width", "output_height"):
        if integers[field] <= 0:
            raise RuntimeError(f"{context} has a non-positive {field}")
    if integers["checksum"] < 0 or integers["checksum"] > (1 << 64) - 1:
        raise RuntimeError(f"{context} has a checksum outside the u64 range")

    floats: dict[str, float] = {}
    for field in ("ns_per_iter", "mpix_per_s"):
        try:
            floats[field] = float(row[field])
        except ValueError as error:
            raise RuntimeError(f"{context} has a non-numeric {field}") from error
        if not math.isfinite(floats[field]) or floats[field] <= 0.0:
            raise RuntimeError(f"{context} has a non-finite or non-positive {field}")

    expected_ns = integers["elapsed_ns"] / integers["batch"]
    if not math.isclose(floats["ns_per_iter"], expected_ns, rel_tol=0.0, abs_tol=0.001):
        raise RuntimeError(
            f"{context} has inconsistent elapsed_ns, batch, and ns_per_iter"
        )
    output_pixels = integers["output_width"] * integers["output_height"]
    expected_mpix = output_pixels * 1_000.0 / expected_ns
    if not math.isclose(
        floats["mpix_per_s"], expected_mpix, rel_tol=2e-9, abs_tol=0.000002
    ):
        raise RuntimeError(
            f"{context} has inconsistent dimensions, timing, and mpix_per_s"
        )


def validate_rows(
    args: argparse.Namespace,
    raw_by_profile: dict[str, list[dict[str, str]]],
    validation_path: Path,
) -> tuple[bool, list[dict[str, str]]]:
    expected_profiles = {profile.name for profile in PROFILES}
    actual_profiles = set(raw_by_profile)
    if actual_profiles != expected_profiles:
        raise RuntimeError(
            "raw CSV profile set differs from the planned matrix: "
            f"expected={sorted(expected_profiles)}, actual={sorted(actual_profiles)}"
        )
    for profile in PROFILES:
        rows = raw_by_profile[profile.name]
        if not rows:
            raise RuntimeError(f"{profile.name} profile contains no rows")
        for row_number, row in enumerate(rows, start=2):
            validate_raw_row(args, profile, row, row_number)

    expected_cells = selected_expected_cells(args.operations)
    if not expected_cells:
        raise RuntimeError("planned aarch64 board operation selection contains no cells")
    planned_operations = sorted(selected_operations(args.operations))
    scalar_cells = {
        tuple(row[field] for field in CELL_KEY_FIELDS)
        for row in raw_by_profile["scalar"]
    }
    if scalar_cells != expected_cells:
        raise RuntimeError(
            "scalar aarch64 board output does not contain the exact planned operation/format cells: "
            f"missing={sorted(expected_cells - scalar_cells)}, "
            f"unexpected={sorted(scalar_cells - expected_cells)}"
        )
    scalar_operations = sorted({cell[1] for cell in scalar_cells})
    if scalar_operations != planned_operations:
        raise RuntimeError(
            "aarch64 board output does not contain the exact planned operation set: "
            f"planned={planned_operations}, actual={scalar_operations}"
        )
    expected_samples = {str(index) for index in range(args.samples)}
    reference_checksums: dict[CellKey, str] = {}
    reference_dimensions: dict[CellKey, tuple[str, str, str, str]] = {}
    reference_semantics: dict[CellKey, tuple[str, str, str]] = {}
    validation_rows: list[dict[str, str]] = []
    matrix_rows: list[dict[str, str]] = []
    valid = True

    for profile in PROFILES:
        rows = raw_by_profile[profile.name]
        cells = {tuple(row[field] for field in CELL_KEY_FIELDS) for row in rows}
        if cells != expected_cells:
            raise RuntimeError(
                f"operation/format cells differ for {profile.name}: "
                f"missing={sorted(expected_cells - cells)}, "
                f"unexpected={sorted(cells - expected_cells)}"
            )
        expected_implementation = profile.expected_implementation
        unexpected = sorted(
            {row["implementation"] for row in rows} - {expected_implementation}
        )
        if unexpected:
            raise RuntimeError(
                f"{profile.name} binary reported unexpected implementation(s): {unexpected}; "
                f"expected {expected_implementation}"
            )
        grouped: dict[CellKey, list[dict[str, str]]] = defaultdict(list)
        for row in rows:
            key = tuple(row[field] for field in CELL_KEY_FIELDS)
            grouped[key].append(row)
            matrix_rows.append(
                {
                    "profile": profile.name,
                    "features": profile.cargo_features or "none",
                    "threads": str(profile.threads(args.rayon_threads)),
                    **row,
                }
            )
        for key in sorted(expected_cells):
            category, operation, input_format, output_format = key
            cell_rows = grouped[key]
            samples = {row["sample"] for row in cell_rows}
            batches = {row["batch"] for row in cell_rows}
            checksums = {row["checksum"] for row in cell_rows}
            dimensions = {
                (
                    row["input_width"],
                    row["input_height"],
                    row["output_width"],
                    row["output_height"],
                )
                for row in cell_rows
            }
            semantics = {
                (
                    row["reference_kind"],
                    row["semantic_status"],
                    row["semantic_note"],
                )
                for row in cell_rows
            }
            deterministic = len(checksums) == 1
            batch_stable = len(batches) == 1
            complete = len(cell_rows) == args.samples and samples == expected_samples
            dimensions_stable = len(dimensions) == 1
            semantics_stable = len(semantics) == 1
            checksum = next(iter(checksums)) if deterministic else ""
            if profile.name == "scalar" and deterministic:
                reference_checksums[key] = checksum
            if profile.name == "scalar" and dimensions_stable:
                reference_dimensions[key] = next(iter(dimensions))
            if profile.name == "scalar" and semantics_stable:
                reference_semantics[key] = next(iter(semantics))
            reference = reference_checksums.get(key, "")
            cross_match = bool(reference) and deterministic and checksum == reference
            dimension_match = (
                dimensions_stable
                and key in reference_dimensions
                and next(iter(dimensions)) == reference_dimensions[key]
            )
            semantics_match = (
                semantics_stable
                and key in reference_semantics
                and next(iter(semantics)) == reference_semantics[key]
            )
            status = (
                "match"
                if deterministic
                and batch_stable
                and complete
                and dimensions_stable
                and cross_match
                and dimension_match
                and semantics_match
                else "failed"
            )
            valid &= status == "match"
            validation_rows.append(
                {
                    "category": category,
                    "operation": operation,
                    "input_format": input_format,
                    "output_format": output_format,
                    "profile": profile.name,
                    "rows": str(len(cell_rows)),
                    "sample_ids": str(len(samples)),
                    "checksum": checksum or "NONDETERMINISTIC",
                    "checksum_cardinality": str(len(checksums)),
                    "batch_stable": str(batch_stable).lower(),
                    "scalar_checksum": reference,
                    "deterministic": str(deterministic).lower(),
                    "complete_samples": str(complete).lower(),
                    "dimensions_match_scalar": str(dimension_match).lower(),
                    "semantics_match_scalar": str(semantics_match).lower(),
                    "cross_profile_match": str(cross_match).lower(),
                    "status": status,
                }
            )

    fields = (
        "category",
        "operation",
        "input_format",
        "output_format",
        "profile",
        "rows",
        "sample_ids",
        "checksum",
        "checksum_cardinality",
        "batch_stable",
        "scalar_checksum",
        "deterministic",
        "complete_samples",
        "dimensions_match_scalar",
        "semantics_match_scalar",
        "cross_profile_match",
        "status",
    )
    with validation_path.open("w", newline="", encoding="utf-8") as output:
        writer = csv.DictWriter(output, fieldnames=fields)
        writer.writeheader()
        writer.writerows(validation_rows)
    return valid, matrix_rows


def percentile_nearest_rank(values: Iterable[float], percentile: float) -> float:
    ordered = sorted(values)
    index = max(0, math.ceil(percentile * len(ordered)) - 1)
    return ordered[index]


def write_matrix_samples(path: Path, rows: Sequence[dict[str, str]]) -> None:
    fields = ("profile", "features", "threads", *RAW_FIELDS)
    with path.open("w", newline="", encoding="utf-8") as output:
        writer = csv.DictWriter(output, fieldnames=fields)
        writer.writeheader()
        writer.writerows(rows)


def write_timing_summary(
    path: Path,
    matrix_rows: Sequence[dict[str, str]],
    binary_hashes: dict[str, str],
) -> list[dict[str, str]]:
    groups: dict[tuple[str, str, str, str, str], list[dict[str, str]]] = defaultdict(
        list
    )
    for row in matrix_rows:
        cell = tuple(row[field] for field in CELL_KEY_FIELDS)
        groups[(row["profile"], *cell)].append(row)
    medians = {
        key: statistics.median(float(row["ns_per_iter"]) for row in rows)
        for key, rows in groups.items()
    }
    cells = sorted({key[1:] for key in groups})
    fastest = {
        cell: min(medians[(profile.name, *cell)] for profile in PROFILES)
        for cell in cells
    }
    summary_rows: list[dict[str, str]] = []
    for profile in PROFILES:
        for cell in cells:
            category, operation, input_format, output_format = cell
            rows = groups[(profile.name, *cell)]
            values = [float(row["ns_per_iter"]) for row in rows]
            mpix = [float(row["mpix_per_s"]) for row in rows]
            median_ns = medians[(profile.name, *cell)]
            scalar_ns = medians[("scalar", *cell)]
            mean_ns = statistics.fmean(values)
            cv = statistics.pstdev(values) * 100.0 / mean_ns if mean_ns else 0.0
            summary_rows.append(
                {
                    "profile": profile.name,
                    "features": profile.cargo_features or "none",
                    "threads": str(rows[0]["threads"]),
                    "category": category,
                    "operation": operation,
                    "input_format": input_format,
                    "output_format": output_format,
                    "reference_kind": rows[0]["reference_kind"],
                    "semantic_status": rows[0]["semantic_status"],
                    "semantic_note": rows[0]["semantic_note"],
                    "samples": str(len(rows)),
                    "median_ns": f"{median_ns:.3f}",
                    "mean_ns": f"{mean_ns:.3f}",
                    "p95_ns": f"{percentile_nearest_rank(values, 0.95):.3f}",
                    "min_ns": f"{min(values):.3f}",
                    "max_ns": f"{max(values):.3f}",
                    "cv_percent": f"{cv:.6f}",
                    "median_mpix_per_s": f"{statistics.median(mpix):.6f}",
                    "speedup_vs_scalar": f"{scalar_ns / median_ns:.6f}",
                    "fastest_profile": str(median_ns == fastest[cell]).lower(),
                    "checksum": rows[0]["checksum"],
                    "binary_sha256": binary_hashes[profile.name],
                }
            )
    fields = tuple(summary_rows[0])
    with path.open("w", newline="", encoding="utf-8") as output:
        writer = csv.DictWriter(output, fieldnames=fields)
        writer.writeheader()
        writer.writerows(summary_rows)
    return summary_rows


def read_optional_text(path: Path) -> str:
    return path.read_text(encoding="utf-8").strip() if path.is_file() else "missing"


def write_report(
    path: Path,
    args: argparse.Namespace,
    source_sha256: str,
    input_sha256: str,
    checksums_valid: bool,
    summary_rows: Sequence[dict[str, str]],
    remote_dir: str,
    remote_artifacts: Path,
) -> None:
    expected_cells = selected_expected_cells(args.operations)
    operation_count = len(selected_operations(args.operations))
    by_profile: dict[str, list[dict[str, str]]] = defaultdict(list)
    by_category: dict[str, set[CellKey]] = defaultdict(set)
    for row in summary_rows:
        by_profile[row["profile"]].append(row)
        by_category[row["category"]].add(tuple(row[field] for field in CELL_KEY_FIELDS))
    governor_active = read_optional_text(
        remote_artifacts / "state" / "governor_active.tsv"
    )
    governor_restored = read_optional_text(
        remote_artifacts / "state" / "governor_after_restore.tsv"
    )
    with path.open("w", encoding="utf-8") as output:
        output.write("# Myra operations aarch64 board feature matrix\n\n")
        output.write(f"- Result: {'PASS' if checksums_valid else 'FAIL'}\n")
        output.write(f"- Input SHA-256: `{input_sha256}`\n")
        output.write(f"- Source aggregate SHA-256: `{source_sha256}`\n")
        output.write(f"- Target: `{TARGET}` / `{TARGET_CPU}`\n")
        output.write(
            "- Release optimization: `opt-level=3`, fat LTO, one codegen unit\n"
        )
        output.write(f"- aarch64 board host: `{args.host}`\n")
        output.write(
            "- Device identity: remotely verified Compute Module 5 / AArch64\n"
        )
        output.write(f"- Remote run directory: `{remote_dir}`\n")
        output.write(
            f"- Sampling: {args.samples} samples, {args.warmup} warmups, "
            f"{args.min_sample_ms:g} ms minimum window\n"
        )
        output.write(f"- Named operation variants validated: {operation_count}\n")
        output.write(
            f"- Applicable operation/format cells validated: {len(expected_cells)}\n"
        )
        output.write(
            f"- Timed sample rows validated: "
            f"{len(expected_cells) * len(PROFILES) * args.samples}\n"
        )
        output.write(f"- Rayon threads: {args.rayon_threads}; all other profiles: 1\n")
        output.write("\n## Coverage\n\n")
        output.write("| Category | Operation/format cells |\n")
        output.write("|---|---:|\n")
        for category, cells in sorted(by_category.items()):
            output.write(f"| {category} | {len(cells)} |\n")
        output.write(
            "\nThe matrix includes every format accepted by each named operation. "
            "Non-applicable combinations are intentionally absent: binary mask and "
            "morphology cells use R8/GREY, direct geometry uses host-readable native "
            "and packed formats, luma operations use native, NV12, YUYV, and packed "
            "inputs, and channel swap uses packed-color pairs.\n"
        )
        output.write(
            "Cross-profile checksum validation proves deterministic output bytes that "
            "match the scalar profile for this workload; it does not prove hidden-state "
            "identity. Running-background cells hash the emitted mask after one update, "
            "not the updated floating-point model.\n"
        )
        output.write("\n## Governor evidence\n\n")
        output.write("Active during suite:\n\n```text\n")
        output.write(governor_active + "\n```\n\n")
        output.write("After restoration:\n\n```text\n")
        output.write(governor_restored + "\n```\n")
        output.write("\n## Profile aggregates\n\n")
        output.write(
            "| Profile | Features | Threads | Cells | Geomean speedup vs scalar | "
            "Median speedup | Faster than scalar | Fastest cells |\n"
        )
        output.write("|---|---|---:|---:|---:|---:|---:|---:|\n")
        for profile in PROFILES:
            rows = by_profile[profile.name]
            speedups = [float(row["speedup_vs_scalar"]) for row in rows]
            geomean = math.exp(statistics.fmean(math.log(value) for value in speedups))
            output.write(
                f"| {profile.name} | {profile.cargo_features or 'none'} | "
                f"{profile.threads(args.rayon_threads)} | {len(rows)} | "
                f"{geomean:.3f}x | {statistics.median(speedups):.3f}x | "
                f"{sum(value > 1.0 for value in speedups)} | "
                f"{sum(row['fastest_profile'] == 'true' for row in rows)} |\n"
            )
        output.write(
            "\nPer-cell medians, dispersion, throughput, output checksums, and scalar "
            "speedups are in `timing_summary.csv`.\n"
        )
        output.write("\n## Artifacts\n\n")
        output.write(
            "Raw CSVs, the combined sample matrix, timing summary, checksum "
            "validation, exact binaries, source manifest, build logs, remote logs, "
            "provenance, and SHA-256 manifests are stored beside this report.\n"
        )


def write_provenance(
    path: Path,
    args: argparse.Namespace,
    repo_root: Path,
    source: SourceSnapshot,
    input_sha256: str,
    records: Sequence[BinaryRecord],
    remote: Remote,
    remote_dir: str,
    result_archive_sha256: str,
    payload_sha256: str,
    checksums_valid: bool,
    output_dir: Path,
) -> None:
    git_status = git_output(repo_root, "status", "--porcelain")
    with path.open("w", encoding="utf-8") as output:
        output.write("# format=eidos-myra-ops-aarch64-v2\n")
        output.write("# raw_csv_schema_version=2\n")
        output.write(
            f"# reference_kind_vocabulary={REFERENCE_KIND_VOCABULARY}\n"
        )
        output.write(
            f"# generated_utc={dt.datetime.now(dt.timezone.utc).isoformat()}\n"
        )
        output.write(f"# script={Path(__file__).resolve().relative_to(repo_root)}\n")
        output.write(f"# input={args.input}\n")
        output.write(f"# input_sha256={input_sha256}\n")
        output.write(f"# output_dir={output_dir}\n")
        output.write(f"# host={args.host}\n")
        output.write(f"# auth_mode={remote.auth_mode}\n")
        output.write("# password_value_recorded=false\n")
        output.write(f"# remote_dir={remote_dir}\n")
        output.write(f"# remote_cleaned={str(not args.keep_remote).lower()}\n")
        output.write(f"# target={TARGET}\n")
        output.write(f"# target_cpu={TARGET_CPU}\n")
        output.write(f"# rustflags={RUSTFLAGS}\n")
        output.write(f"# controller_build_cpuset={args.build_cpus or 'unrestricted'}\n")
        output.write("# release_opt_level=3\n")
        output.write("# release_lto=fat\n")
        output.write("# release_codegen_units=1\n")
        output.write("# cargo_locked=true\n")
        output.write(f"# profiles={','.join(profile.name for profile in PROFILES)}\n")
        output.write(f"# rayon_threads={args.rayon_threads}\n")
        output.write("# non_rayon_threads=1\n")
        output.write(f"# samples={args.samples}\n")
        output.write(f"# warmup={args.warmup}\n")
        output.write(f"# min_sample_ms={args.min_sample_ms}\n")
        output.write(f"# max_batch={args.max_batch}\n")
        output.write(f"# operations={args.operations or 'all'}\n")
        output.write(f"# route_sidecar={str(args.route_sidecar).lower()}\n")
        output.write(
            f"# route_sidecar_rows="
            f"{len(selected_expected_cells(args.operations)) * len(PROFILES) if args.route_sidecar else 0}\n"
        )
        output.write("# route_sidecar_coverage_evaluation=not-evaluated\n")
        planned_operations = selected_operations(args.operations)
        planned_cells = selected_expected_cells(args.operations)
        output.write(f"# operation_count={len(planned_operations)}\n")
        output.write(f"# operation_ids={','.join(planned_operations)}\n")
        output.write(f"# applicable_cell_count={len(planned_cells)}\n")
        output.write(
            f"# expected_rows_per_profile={len(planned_cells) * args.samples}\n"
        )
        output.write(
            f"# expected_rows_all_profiles="
            f"{len(planned_cells) * args.samples * len(PROFILES)}\n"
        )
        output.write("# governor_required=performance\n")
        output.write("# governor_restored_after_suite=true\n")
        output.write("# remote_device_gate=aarch64-compute-module-5\n")
        output.write("# remote_publication=sha256-verified-atomic-directory-rename\n")
        output.write("# remote_payload_verified_before_and_after=true\n")
        output.write(f"# source_manifest_sha256={source.aggregate_sha256}\n")
        output.write("# source_manifest=source_manifest.sha256\n")
        output.write(f"# aarch64_result_archive_sha256={result_archive_sha256}\n")
        output.write(f"# aarch64_payload_archive_sha256={payload_sha256}\n")
        output.write(f"# checksums_valid={str(checksums_valid).lower()}\n")
        output.write(f"# git_commit={git_output(repo_root, 'rev-parse', 'HEAD')}\n")
        output.write(f"# git_dirty={str(git_status not in ('', 'unknown')).lower()}\n")
        output.write(f"# rustc={command_output(('rustc', '-Vv'))}\n")
        output.write(f"# cargo={command_output(('cargo', '--version'))}\n")
        output.write(f"# cross={command_output(('cross', '--version'))}\n")
        output.write(f"# python={' '.join(sys.version.split())}\n")
        output.write(f"# platform={platform.platform()}\n")
        for record in records:
            output.write(f"# binary.{record.profile.name}.sha256={record.sha256}\n")
            output.write(f"# binary.{record.profile.name}.size={record.size}\n")
            output.write(f"# binary.{record.profile.name}.threads={record.threads}\n")


def write_git_evidence(output_dir: Path, repo_root: Path) -> None:
    commands = {
        "git_status.txt": ("git", "status", "--short", "--untracked-files=all"),
        "git_diff.patch": ("git", "diff", "--binary"),
        "git_diff_cached.patch": ("git", "diff", "--cached", "--binary"),
    }
    for name, command in commands.items():
        result = subprocess.run(
            command,
            cwd=repo_root,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            check=False,
        )
        (output_dir / name).write_bytes(result.stdout)


def write_hash_manifest(output_dir: Path) -> Path:
    path = output_dir / "hashes.sha256"
    files = sorted(
        candidate
        for candidate in output_dir.rglob("*")
        if candidate.is_file() and candidate != path
    )
    with path.open("w", encoding="utf-8") as output:
        for candidate in files:
            output.write(
                f"{sha256_file(candidate)}  {candidate.relative_to(output_dir).as_posix()}\n"
            )
    return path


def cleanup_remote(remote: Remote, remote_dir: str, run_id: str) -> None:
    expected_remote_dir = f"{remote.remote_root}/{run_id}"
    if remote_dir != expected_remote_dir:
        raise RuntimeError(
            "refusing remote cleanup because the run directory does not match the "
            f"planned path ({remote_dir!r} != {expected_remote_dir!r})"
        )
    paths = (
        remote_dir,
        f"{remote.remote_root}/{run_id}.partial",
        f"{remote.remote_root}/{run_id}.payload.tar.uploading",
        f"{remote.remote_root}/{run_id}.payload.tar",
        f"{remote.remote_root}/{run_id}.results.tar",
    )
    quoted = " ".join(shlex.quote(path) for path in paths)
    checks = " && ".join(f"test ! -e {shlex.quote(path)}" for path in paths)
    remote.run(f"rm -rf {quoted} && {checks}", timeout=120)


def dry_run_plan(
    args: argparse.Namespace, repo_root: Path, input_sha256: str, source: SourceSnapshot
) -> None:
    run_id = planned_run_id(repo_root)
    remote_dir = f"{args.remote_root.rstrip('/')}/{run_id}"
    print("DRY RUN: no files will be written; no build, SSH, or benchmark will run.")
    print(f"input={args.input}")
    print(f"input_sha256={input_sha256}")
    print(f"source_manifest_sha256={source.aggregate_sha256}")
    print(f"output_dir={args.output_dir}")
    print(f"host={args.host}")
    print(f"remote_dir={remote_dir}")
    print(f"target={TARGET}")
    print(f"rustflags={RUSTFLAGS}")
    print(f"controller_build_cpuset={args.build_cpus or 'unrestricted'}")
    print("release_lto=fat")
    print(f"source_stability_seconds={args.source_stability_seconds}")
    print(
        f"sampling={args.samples} samples, {args.warmup} warmups, "
        f"{args.min_sample_ms:g} ms minimum"
    )
    print(
        f"operations={args.operations or 'all'} "
        f"(named variants={len(selected_operations(args.operations))}, "
        f"applicable cells={len(selected_expected_cells(args.operations))})"
    )
    print(
        f"route_sidecar={str(args.route_sidecar).lower()} "
        f"(rows={len(selected_expected_cells(args.operations)) * len(PROFILES) if args.route_sidecar else 0})"
    )
    print(
        f"expected_sample_rows_per_profile="
        f"{len(selected_expected_cells(args.operations)) * args.samples}"
    )
    print(
        f"expected_sample_rows_all_profiles="
        f"{len(selected_expected_cells(args.operations)) * args.samples * len(PROFILES)}"
    )
    print(
        "governor=performance (required, verified before/after every profile, restored)"
    )
    for profile in PROFILES:
        print(
            f"profile={profile.name} features={profile.cargo_features or 'none'} "
            f"threads={profile.threads(args.rayon_threads)} "
            f"build={shlex.join(build_command(profile, args.build_cpus))}"
        )


def planned_run_id(repo_root: Path) -> str:
    timestamp = dt.datetime.now(dt.timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    commit = git_output(repo_root, "rev-parse", "--short=12", "HEAD")
    if not re.fullmatch(r"[0-9a-fA-F]{4,40}", commit):
        commit = "nogit"
    return f"{timestamp}-{commit}-{os.getpid()}"


def validate_operations(raw: str) -> None:
    if not raw:
        return
    operations = [part.strip() for part in raw.split(",")]
    if any(not operation for operation in operations):
        raise ValueError(
            "--operations must be a comma-separated list without empty IDs"
        )
    if any(not re.fullmatch(r"[A-Za-z0-9_.-]+", operation) for operation in operations):
        raise ValueError("--operations contains an unsafe operation ID")
    if len(operations) != len(set(operations)):
        raise ValueError("--operations contains a duplicate operation ID")
    unknown = sorted(set(operations) - set(EXPECTED_OPERATIONS))
    if unknown:
        raise ValueError(
            f"--operations contains IDs outside the 130-variant matrix: {unknown}"
        )


def real_main(args: argparse.Namespace, repo_root: Path) -> int:
    if not args.host:
        raise ValueError("no board: pass --host user@host or set EIDOS_AARCH64_HOST")
    if not args.input.is_file():
        raise FileNotFoundError(f"input image does not exist: {args.input}")
    validate_operations(args.operations)
    validate_remote_host(args.host)
    args.remote_root = normalize_remote_root(args.remote_root)
    parse_cpu_set(args.build_cpus)
    input_sha256 = sha256_file(args.input)
    initial_source = source_snapshot(repo_root)
    if args.dry_run:
        dry_run_plan(args, repo_root, input_sha256, initial_source)
        return 0

    required = ("cross", "ssh", "scp", "tar", "sha256sum")
    if args.build_cpus:
        required += ("taskset",)
    missing = [name for name in required if shutil.which(name) is None]
    password = "" if args.plain_ssh else os.environ.get("EIDOS_AARCH64_PASS", "root")
    if password and shutil.which("sshpass") is None:
        missing.append("sshpass")
    if missing:
        raise RuntimeError(
            f"missing required command(s): {', '.join(sorted(set(missing)))}"
        )

    if args.output_dir.exists():
        raise FileExistsError(f"output directory already exists: {args.output_dir}")
    args.output_dir.mkdir(parents=True)
    payload_dir = args.output_dir / "payload"
    (payload_dir / "input").mkdir(parents=True)
    write_source_manifest(args.output_dir / "source_manifest.sha256", initial_source)
    write_git_evidence(args.output_dir, repo_root)
    payload_input = payload_dir / "input" / "Myra.jpg"
    shutil.copyfile(args.input, payload_input)
    require_input_hash(payload_input, input_sha256, "while copying it into the payload")

    print(
        f"Waiting {args.source_stability_seconds}s for a stable source tree before build...",
        flush=True,
    )
    if args.source_stability_seconds:
        time.sleep(args.source_stability_seconds)
    require_stable_source(
        repo_root, initial_source, "during the pre-build quiet interval"
    )
    require_input_hash(args.input, input_sha256, "during the pre-build quiet interval")

    run_id = planned_run_id(repo_root)
    build_dir = repo_root / "target" / "myra-ops-aarch64-build" / run_id
    records: list[BinaryRecord] = []
    remote: Remote | None = None
    remote_dir = f"{args.remote_root.rstrip('/')}/{run_id}"
    result_archive_sha256 = ""
    try:
        records = build_profiles(
            args,
            repo_root,
            args.output_dir,
            payload_dir,
            build_dir,
            initial_source,
        )
        write_build_manifest(args.output_dir / "builds.csv", records, args.build_cpus)
        shutil.copyfile(args.output_dir / "builds.csv", payload_dir / "builds.csv")
        shutil.copyfile(
            args.output_dir / "source_manifest.sha256",
            payload_dir / "source_manifest.sha256",
        )
        write_binary_hashes(payload_dir / "binary_hashes.sha256", records)
        runner = payload_dir / "remote_run.sh"
        runner.write_text(remote_runner_source(), encoding="utf-8")
        runner.chmod(0o755)
        write_payload_manifest(payload_dir)
        payload_tar = args.output_dir / "aarch64_payload.tar"
        create_deterministic_tar(payload_dir, payload_tar)
        payload_sha256 = sha256_file(payload_tar)

        remote = Remote(args)
        print(f"Publishing verified payload atomically to {args.host}:{remote_dir}")
        remote_dir = publish_payload(remote, run_id, payload_tar, payload_sha256)
        remote_log = args.output_dir / "aarch64_remote_stdout.log"
        print("Running aarch64 board profile matrix...", flush=True)
        return_code = run_remote_suite(remote, remote_dir, args, remote_log)
        try:
            result_archive, result_archive_sha256 = pull_remote_results(
                remote, remote_dir, run_id, args.output_dir
            )
        except (OSError, RuntimeError, subprocess.SubprocessError):
            if return_code == 0:
                raise
            raise RuntimeError(
                f"aarch64 board suite failed with exit code {return_code}; result retrieval also failed; "
                f"see {remote_log}"
            )
        remote_artifacts = args.output_dir / "remote"
        extract_tar_safely(result_archive, remote_artifacts)
        if return_code != 0:
            raise RuntimeError(
                f"aarch64 board suite failed with exit code {return_code}; partial evidence was archived"
            )
        if not (remote_artifacts / "suite_complete").is_file():
            raise RuntimeError("aarch64 board suite did not emit its completion marker")
        require_stable_source(repo_root, initial_source, "during the aarch64 board benchmark run")
        require_input_hash(args.input, input_sha256, "during the aarch64 board benchmark run")

        raw_dir = args.output_dir / "raw"
        raw_dir.mkdir()
        raw_by_profile: dict[str, list[dict[str, str]]] = {}
        expected_cells = selected_expected_cells(args.operations)
        for profile in PROFILES:
            source_csv = remote_artifacts / "raw" / f"{profile.name}.csv"
            destination_csv = raw_dir / f"{profile.name}.csv"
            shutil.copyfile(source_csv, destination_csv)
            raw_by_profile[profile.name] = read_raw_csv(
                destination_csv,
                args,
                profile,
                input_sha256,
                expected_cells,
            )

        if args.route_sidecar:
            routes_dir = args.output_dir / "routes"
            routes_dir.mkdir()
            combined_routes: list[dict[str, str]] = []
            for profile in PROFILES:
                source_csv = remote_artifacts / "routes" / f"{profile.name}.csv"
                destination_csv = routes_dir / f"{profile.name}.csv"
                shutil.copyfile(source_csv, destination_csv)
                combined_routes.extend(
                    read_route_sidecar_csv(
                        destination_csv,
                        profile,
                        expected_cells,
                    )
                )
            with (args.output_dir / "route_sidecar.csv").open(
                "w", newline="", encoding="utf-8"
            ) as output:
                writer = csv.DictWriter(
                    output,
                    fieldnames=ROUTE_SIDECAR_FIELDS,
                )
                writer.writeheader()
                writer.writerows(combined_routes)

        validation_path = args.output_dir / "checksum_validation.csv"
        checksums_valid, matrix_rows = validate_rows(
            args, raw_by_profile, validation_path
        )
        matrix_path = args.output_dir / "matrix_samples.csv"
        write_matrix_samples(matrix_path, matrix_rows)
        summary_path = args.output_dir / "timing_summary.csv"
        binary_hashes = {record.profile.name: record.sha256 for record in records}
        summary_rows = write_timing_summary(summary_path, matrix_rows, binary_hashes)
        report_path = args.output_dir / "report.md"
        write_report(
            report_path,
            args,
            initial_source.aggregate_sha256,
            input_sha256,
            checksums_valid,
            summary_rows,
            remote_dir,
            remote_artifacts,
        )
        write_provenance(
            args.output_dir / "provenance.txt",
            args,
            repo_root,
            initial_source,
            input_sha256,
            records,
            remote,
            remote_dir,
            result_archive_sha256,
            payload_sha256,
            checksums_valid,
            args.output_dir,
        )
        require_stable_source(
            repo_root, initial_source, "while finalizing the aarch64 board evidence"
        )
        require_input_hash(
            args.input, input_sha256, "while finalizing the aarch64 board evidence"
        )
        hashes_path = write_hash_manifest(args.output_dir)
        print(f"Raw CSVs:            {raw_dir}")
        print(f"Timing summary:       {summary_path}")
        print(f"Checksum validation:  {validation_path}")
        if args.route_sidecar:
            print(f"Route telemetry:       {args.output_dir / 'route_sidecar.csv'}")
        print(f"Report:               {report_path}")
        print(f"Provenance:           {args.output_dir / 'provenance.txt'}")
        print(f"Artifact hashes:      {hashes_path}")
        if not checksums_valid:
            raise RuntimeError(
                "deterministic or cross-profile checksum validation failed"
            )
        return 0
    finally:
        exception_in_flight = sys.exc_info()[0] is not None
        cleanup_error: Exception | None = None
        try:
            if remote is not None and not args.keep_remote:
                cleanup_remote(remote, remote_dir, run_id)
        except Exception as error:
            cleanup_error = error
        finally:
            if not args.keep_build_dir:
                shutil.rmtree(build_dir, ignore_errors=True)
        if cleanup_error is not None:
            if exception_in_flight:
                print(
                    f"warning: remote cleanup also failed: {cleanup_error}",
                    file=sys.stderr,
                )
            else:
                raise cleanup_error


def main() -> int:
    repo_root = Path(__file__).resolve().parent.parent
    args = parse_args(repo_root)
    args.input = args.input.expanduser().resolve()
    args.output_dir = args.output_dir.expanduser().resolve()
    return real_main(args, repo_root)


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (
        OSError,
        RuntimeError,
        ValueError,
        subprocess.SubprocessError,
    ) as error:
        print(f"error: {error}", file=sys.stderr)
        raise SystemExit(1) from error
