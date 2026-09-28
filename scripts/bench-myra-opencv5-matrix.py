#!/usr/bin/env python3
"""Build, run, validate, and summarize the expanded Eidos/OpenCV 5 matrix."""

from __future__ import annotations

import argparse
import csv
import datetime as dt
import hashlib
import math
import os
import pathlib
import platform
import shlex
import shutil
import statistics
import subprocess
import sys
from collections import Counter, defaultdict
from dataclasses import dataclass
from decimal import Decimal, InvalidOperation


ROOT = pathlib.Path(__file__).resolve().parents[1]
EXPECTED_FULL_CATEGORY_CELLS = {
    "channel_swap": 36,
    "channel_swap_in_place": 6,
    "color_adjust": 6,
    "color_apply_mask": 6,
    "color_mask": 12,
    "color_to_luma": 12,
    "colorspace": 216,
    "filter": 144,
    "geometry": 176,
    "luma": 480,
    "luma_adjust": 16,
    "luma_arithmetic": 100,
    "mask": 30,
    "mask_cleanup": 4,
    "mask_merge": 2,
    "mask_topology": 18,
    "morphology": 56,
    "motion": 124,
    "pyramid": 10,
    "sharpen": 4,
}
EXPECTED_FULL_CELLS = sum(EXPECTED_FULL_CATEGORY_CELLS.values())
EXPECTED_FULL_NAMED_OPERATION_VARIANTS = 127
IN_PLACE_RESET_BANK_CAPACITY = 4
IN_PLACE_BATCH_TIMING = (
    "logical batch split into reset-bank chunks; reset copies excluded and timed chunk durations summed"
)
IN_PLACE_CHECKSUM = "independent reset plus one apply plus hash"
RAW_FIELDS = [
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
]
# Per-cell memory columns appended by both runners (csv_schema_version=3). They
# are empty unless the runner was started with the tools/heap_counter shim in
# LD_PRELOAD, which only the separate --heap pass does.
HEAP_FIELDS = [
    "heap_allocs",
    "heap_alloc_bytes",
    "heap_peak_extra_bytes",
    "heap_retained_bytes",
    "heap_setup_bytes",
]
HARNESS_FIELDS = [*RAW_FIELDS, *HEAP_FIELDS]
CSV_SCHEMA_VERSION = "3"
HEAP_PROBE_DEFINITION = (
    "one untimed call after the timed samples;"
    "heap_allocs and heap_alloc_bytes count allocation calls and requested bytes during it;"
    "heap_peak_extra_bytes=peak live minus live before it;"
    "heap_retained_bytes=live after minus live before it;"
    "heap_setup_bytes=live after warmup minus the low-water live since the previous cell "
    "or source checkpoint;"
    "live bytes use malloc_usable_size"
)
HEAP_SHIM_DIR = ROOT / "tools/heap_counter"
HEAP_PASS_SAMPLES = 1
HEAP_PASS_MIN_SAMPLE_MS = 0.001
HEAP_PASS_MAX_BATCH = 1
HEAP_AGGREGATE_FIELDS = [
    "heap_eidos_fewer_allocs",
    "heap_opencv_fewer_allocs",
    "heap_equal_allocs",
    "heap_eidos_lower_peak",
    "heap_opencv_lower_peak",
    "heap_equal_peak",
    "heap_zero_peak_both",
    "heap_zero_peak_eidos_only",
    "heap_zero_peak_opencv_only",
    "heap_peak_ratio_cells",
    "heap_opencv_over_eidos_peak_geomean",
    "heap_eidos_allocs_per_call_total",
    "heap_opencv_allocs_per_call_total",
]
EXPECTED_CELL_FIELDS = [
    "category",
    "benchmark_operation",
    "input_format",
    "output_format",
]
KEY_FIELDS = ("category", "operation", "input_format", "output_format")
REFERENCE_KINDS = {
    "opencv_primitive",
    "opencv_primitive_pipeline",
    "opencv_conversion_plus_primitive",
    "opencv_conversion_plus_pipeline",
    "no_direct_equivalent",
}
REFERENCE_KIND_VOCABULARY = "|".join(
    (
        "opencv_primitive",
        "opencv_primitive_pipeline",
        "opencv_conversion_plus_primitive",
        "opencv_conversion_plus_pipeline",
        "no_direct_equivalent",
    )
)
REUSE_REQUIRED_ARTIFACTS = frozenset(
    {
        "provenance.txt",
        "opencv_samples.csv",
        "expected_cells.csv",
        "canonical_rgb.ppm",
        "canonical_luma.pgm",
        "bin/myra_ops_opencv5_matrix",
    }
)
OPENCV_REFERENCE_COMMIT = "40738fb16ceddb5fb3fea747585f7ce6abb0605b"
FRESH_OPENCV_INTENTS = (
    "compatibility-key-change",
    "method-correction",
    "subsection-final-verification",
    "full-matrix-seal",
)
CANONICAL_REUSE_INTENT = "canonical-reuse"
EIDOS_SCALAR_IMPLEMENTATION = "eidos-scalar"
OPENCV_IMPLEMENTATION = "opencv-5.0.0"
# Mirrors IMPLEMENTATION in crates/benches/src/bin/myra_ops_matrix.rs.
EIDOS_FEATURE_ORDER = ("x86", "simd", "neon", "rayon")


def parse_eidos_features(raw: str) -> tuple[str, ...]:
    """Canonical-order Eidos backend feature list from a comma-separated string."""
    requested = {part.strip() for part in raw.split(",") if part.strip()}
    unknown = sorted(requested - set(EIDOS_FEATURE_ORDER))
    if unknown:
        raise ValueError(f"unknown Eidos features: {unknown}; expected {EIDOS_FEATURE_ORDER}")
    return tuple(feature for feature in EIDOS_FEATURE_ORDER if feature in requested)


def eidos_implementation_label(features: tuple[str, ...]) -> str:
    return "eidos-" + ("+".join(features) if features else "scalar")


def eidos_profile_label(features: tuple[str, ...]) -> str:
    if not features:
        return "scalar_no_default_features"
    return "no_default_features+" + "+".join(features)


@dataclass(frozen=True)
class ReuseEvidence:
    root: pathlib.Path
    artifact_hashes: dict[str, str]
    artifact_manifest_sha256: str
    provenance: dict[str, str]
    reference_provenance: dict[str, str]
    opencv_metadata: dict[str, str]
    expected_cells: set[tuple[str, str, str, str]]
    opencv_rows: list[dict[str, str]]

    @property
    def source_cell_count(self) -> int:
        return len(self.expected_cells)


def bench_output_root() -> pathlib.Path:
    configured = os.environ.get("EIDOS_BENCH_OUTPUT_ROOT") or "/tmp"
    return pathlib.Path(configured).expanduser().resolve()


def opencv_execution_intent(args: argparse.Namespace) -> str:
    return args.fresh_opencv_intent or CANONICAL_REUSE_INTENT


def rust_build_environment(args: argparse.Namespace) -> dict[str, str]:
    env = os.environ.copy()
    if env.get("RUSTFLAGS") or env.get("CARGO_ENCODED_RUSTFLAGS"):
        raise SystemExit(
            "RUSTFLAGS and CARGO_ENCODED_RUSTFLAGS must be unset; use "
            "--rust-target-cpu so the code-generation profile is explicit"
        )
    env["CARGO_TARGET_DIR"] = str(args.cargo_target_dir)
    if args.rust_target_cpu != "default":
        env["CARGO_ENCODED_RUSTFLAGS"] = f"-C\x1ftarget-cpu={args.rust_target_cpu}"
    return env


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description=f"Run the {EXPECTED_FULL_CELLS}-cell scalar Eidos vs OpenCV 5.0.0 Myra matrix"
    )
    parser.add_argument("--input", type=pathlib.Path, default=ROOT / "Myra.jpg")
    parser.add_argument(
        "--output-dir",
        type=pathlib.Path,
        help=(
            "exact output directory (default: EIDOS_BENCH_OUTPUT_ROOT/eidos-bench/"
            "myra-opencv5-matrix, or /tmp/eidos-bench/... when unset)"
        ),
    )
    parser.add_argument("--samples", type=int, default=20)
    parser.add_argument("--warmup", type=int, default=3)
    parser.add_argument("--min-sample-ms", type=float, default=100.0)
    parser.add_argument("--max-batch", type=int, default=1_048_576)
    parser.add_argument("--categories")
    parser.add_argument("--operations")
    parser.add_argument("--formats")
    parser.add_argument(
        "--route-sidecar",
        action="store_true",
        help=(
            "capture the runner's strict post-sample route telemetry sidecar; "
            "all selected cells must have registered typed route contracts"
        ),
    )
    opencv_mode = parser.add_mutually_exclusive_group(required=True)
    opencv_mode.add_argument(
        "--reuse-opencv-from",
        type=pathlib.Path,
        help=(
            "Measure Eidos only and reuse canonical OpenCV samples from a prior "
            "validated matrix evidence directory. The source may be an exact "
            "matrix or a superset of the selected cells."
        ),
    )
    opencv_mode.add_argument(
        "--fresh-opencv-intent",
        choices=FRESH_OPENCV_INTENTS,
        help=(
            "Explicitly authorize one fresh OpenCV compile and measurement for a "
            "compatibility-key change, corrected method, completed subsection "
            "verification, or final whole-matrix seal."
        ),
    )
    parser.add_argument(
        "--reuse-opencv-manifest-sha256",
        help=(
            "required independent trust anchor for --reuse-opencv-from: the exact "
            "64-character lowercase SHA-256 of that directory's artifacts.sha256; "
            "illegal with fresh OpenCV measurement"
        ),
    )
    parser.add_argument(
        "--cargo-target-dir",
        type=pathlib.Path,
        default=os.environ.get("CARGO_TARGET_DIR"),
        help=(
            "Cargo build directory (default: CARGO_TARGET_DIR when set, otherwise "
            "the repository target directory)"
        ),
    )
    parser.add_argument(
        "--rust-target-cpu",
        choices=("default", "native"),
        default="default",
        help=(
            "Rust code-generation CPU target. 'default' preserves rustc's target "
            "baseline; 'native' enables host autovectorization while retaining the "
            "scalar/no-default-features backend profile."
        ),
    )
    parser.add_argument("--opencv-install", type=pathlib.Path, default=ROOT / "target/opencv-5.0.0-install")
    parser.add_argument("--cxx", default=os.environ.get("CXX", "c++"))
    parser.add_argument(
        "--cpu-affinity",
        "--cpu",
        dest="cpu_affinity",
        help="Linux taskset CPU list applied equally to both measurement processes",
    )
    parser.add_argument(
        "--smoke",
        action="store_true",
        help="Run every selected cell once with batch=1; validates coverage but is not performance evidence",
    )
    parser.add_argument(
        "--eidos-features",
        default="",
        help=(
            "comma-separated Eidos backend features for the measured runner "
            f"(any of {','.join(EIDOS_FEATURE_ORDER)}; default: none, the portable scalar build)"
        ),
    )
    parser.add_argument(
        "--sizes",
        help=(
            "multi-size mode: comma-separated input sizes, 'canonical' for the input's own "
            "size or WIDTHxHEIGHT (e.g. canonical,640x480,1920x1080,3840x2160). Each size is "
            "derived once (centered aspect crop plus triangle resample) and fed to both runners"
        ),
    )
    parser.add_argument(
        "--parallel-threads",
        type=int,
        help=(
            "also run a clearly labelled parallel pass: OpenCV with its thread pool at N threads "
            "and Eidos built with rayon at RAYON_NUM_THREADS=N (0 = CPUs in "
            "--parallel-cpu-affinity, else all CPUs). Implies multi-size mode"
        ),
    )
    parser.add_argument(
        "--parallel-cpu-affinity",
        help="taskset CPU list for the parallel pass (default: unpinned)",
    )
    parser.add_argument(
        "--heap",
        action="store_true",
        help=(
            "after the timing pass, build tools/heap_counter and run both runners again "
            "in a separate heap-only pass (LD_PRELOAD, one sample, batch=1) to record "
            "per-operation heap allocations; timing samples never run under the shim"
        ),
    )
    args = parser.parse_args()
    try:
        args.eidos_features = parse_eidos_features(args.eidos_features)
    except ValueError as error:
        parser.error(str(error))
    if "rayon" in args.eidos_features:
        parser.error("--eidos-features must not include rayon; use --parallel-threads")
    args.eidos_implementation = eidos_implementation_label(args.eidos_features)
    args.multi_pass = args.sizes is not None or args.parallel_threads is not None
    if args.multi_pass:
        if args.reuse_opencv_from is not None:
            parser.error("--sizes/--parallel-threads need fresh OpenCV measurements")
        if args.route_sidecar:
            parser.error("--route-sidecar is single-size only")
        if args.parallel_threads is not None and args.parallel_threads < 0:
            parser.error("--parallel-threads must be >= 0")
        if args.sizes is None:
            args.sizes = "canonical"
    elif args.parallel_cpu_affinity is not None:
        parser.error("--parallel-cpu-affinity requires --parallel-threads")
    if args.smoke:
        args.samples = 1
        args.warmup = 0
        args.min_sample_ms = 0.001
        args.max_batch = 1
    if args.samples < 1 or args.warmup < 0 or args.min_sample_ms <= 0 or args.max_batch < 1:
        parser.error("invalid sample/warmup/calibration values")
    if args.reuse_opencv_from is not None:
        if args.reuse_opencv_manifest_sha256 is None:
            parser.error(
                "--reuse-opencv-manifest-sha256 is required with --reuse-opencv-from"
            )
        if not is_sha256(args.reuse_opencv_manifest_sha256):
            parser.error(
                "--reuse-opencv-manifest-sha256 must be a 64-character lowercase SHA-256"
            )
    elif args.reuse_opencv_manifest_sha256 is not None:
        parser.error(
            "--reuse-opencv-manifest-sha256 is only valid with --reuse-opencv-from"
        )
    args.input = args.input.resolve()
    args.opencv_install = args.opencv_install.resolve()
    if args.reuse_opencv_from is not None:
        args.reuse_opencv_from = args.reuse_opencv_from.resolve()
    if args.cargo_target_dir is None:
        args.cargo_target_dir = ROOT / "target"
    elif not args.cargo_target_dir.is_absolute():
        args.cargo_target_dir = ROOT / args.cargo_target_dir
    args.cargo_target_dir = args.cargo_target_dir.resolve()
    if args.output_dir is None:
        stamp = dt.datetime.now(dt.timezone.utc).strftime("%Y%m%dT%H%M%SZ")
        suffix = "smoke" if args.smoke else "scalar-opencv5"
        args.output_dir = (
            bench_output_root()
            / "eidos-bench"
            / "myra-opencv5-matrix"
            / f"{stamp}-{suffix}"
        )
    else:
        args.output_dir = args.output_dir.resolve()
    if args.reuse_opencv_from is not None:
        source = args.reuse_opencv_from
        output = args.output_dir
        if source == output or source in output.parents or output in source.parents:
            parser.error("--output-dir and --reuse-opencv-from must be separate trees")
    return args


def run(command: list[str], *, env: dict[str, str] | None = None, capture: bool = False) -> str:
    print("+ " + shlex.join(command), file=sys.stderr, flush=True)
    completed = subprocess.run(
        command,
        cwd=ROOT,
        env=env,
        check=True,
        text=True,
        stdout=subprocess.PIPE if capture else None,
    )
    return completed.stdout.strip() if capture else ""


def sha256(path: pathlib.Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def is_sha256(value: str) -> bool:
    return len(value) == 64 and all(character in "0123456789abcdef" for character in value)


def read_artifact_manifest(
    root: pathlib.Path,
    manifest_path: pathlib.Path,
    required_sha256: str,
) -> tuple[dict[str, str], str]:
    if not is_sha256(required_sha256):
        raise SystemExit(
            "reuse artifact manifest trust anchor must be a "
            "64-character lowercase SHA-256"
        )
    if not manifest_path.is_file() or manifest_path.is_symlink():
        raise SystemExit(f"reuse artifact manifest is missing or is a symlink: {manifest_path}")
    manifest_bytes = manifest_path.read_bytes()
    manifest_sha256 = hashlib.sha256(manifest_bytes).hexdigest()
    if manifest_sha256 != required_sha256:
        raise SystemExit(
            "reuse artifact manifest trust-anchor mismatch: "
            f"{manifest_sha256} != {required_sha256}"
        )
    try:
        manifest_text = manifest_bytes.decode("utf-8")
    except UnicodeDecodeError as error:
        raise SystemExit(
            f"reuse artifact manifest is not valid UTF-8: {manifest_path}"
        ) from error
    artifact_hashes: dict[str, str] = {}
    root = root.resolve()
    for line_number, raw_line in enumerate(manifest_text.splitlines(), 1):
        if not raw_line:
            continue
        if "  " not in raw_line:
            raise SystemExit(
                f"malformed reuse artifact manifest line {line_number}: {raw_line!r}"
            )
        digest, name = raw_line.split("  ", 1)
        relative = pathlib.PurePosixPath(name)
        if (
            not is_sha256(digest)
            or not name
            or relative.is_absolute()
            or any(part in ("", ".", "..") for part in relative.parts)
            or name in artifact_hashes
        ):
            raise SystemExit(
                f"invalid reuse artifact manifest line {line_number}: {raw_line!r}"
            )
        artifact = root.joinpath(*relative.parts)
        try:
            artifact.resolve().relative_to(root)
        except ValueError as error:
            raise SystemExit(f"reuse artifact escapes evidence directory: {name}") from error
        if not artifact.is_file() or artifact.is_symlink():
            raise SystemExit(f"reuse artifact is missing or is a symlink: {artifact}")
        actual = sha256(artifact)
        if actual != digest:
            raise SystemExit(
                f"reuse artifact checksum mismatch for {name}: {actual} != {digest}"
            )
        artifact_hashes[name] = digest
    missing = sorted(REUSE_REQUIRED_ARTIFACTS - artifact_hashes.keys())
    if missing:
        raise SystemExit(f"reuse artifact manifest is missing required entries: {missing}")
    return artifact_hashes, manifest_sha256


def read_provenance_sections(path: pathlib.Path) -> dict[str, dict[str, str]]:
    sections: dict[str, dict[str, str]] = {"provenance": {}}
    section = "provenance"
    for line_number, raw_line in enumerate(path.read_text().splitlines(), 1):
        line = raw_line.strip()
        if not line:
            continue
        if line.startswith("[") and line.endswith("]"):
            section = line[1:-1]
            if not section or section in sections:
                raise SystemExit(
                    f"invalid or duplicate provenance section at {path}:{line_number}"
                )
            sections[section] = {}
            continue
        if line.startswith("#"):
            line = line[1:].strip()
        if "=" not in line:
            raise SystemExit(f"malformed provenance line at {path}:{line_number}")
        key, value = line.split("=", 1)
        key = key.strip()
        if not key or key in sections[section]:
            raise SystemExit(
                f"empty or duplicate provenance key at {path}:{line_number}: {key!r}"
            )
        sections[section][key] = value
    return sections


def require_values(
    actual: dict[str, str], expected: dict[str, str], *, context: str
) -> None:
    for key, value in expected.items():
        if actual.get(key) != value:
            raise SystemExit(
                f"{context} mismatch: {key}={actual.get(key)!r}, expected={value!r}"
            )


def decimal_value(raw: str, *, context: str) -> Decimal:
    try:
        value = Decimal(raw)
    except InvalidOperation as error:
        raise SystemExit(f"invalid decimal {context}: {raw!r}") from error
    if not value.is_finite():
        raise SystemExit(f"invalid decimal {context}: {raw!r}")
    return value


def locate_pkgconfig(install: pathlib.Path) -> pathlib.Path:
    candidates = [install / "lib/pkgconfig", install / "lib64/pkgconfig"]
    for candidate in candidates:
        if (candidate / "opencv5.pc").is_file():
            return candidate
    raise SystemExit(f"isolated opencv5.pc not found under {install}")


def pinned(command: list[str], cpu_affinity: str | None) -> list[str]:
    if cpu_affinity is None:
        return command
    if platform.system() != "Linux" or shutil.which("taskset") is None:
        raise SystemExit("--cpu-affinity requires Linux taskset")
    return ["taskset", "-c", cpu_affinity, *command]


def is_integer_text(value: str, *, signed: bool = False) -> bool:
    digits = value[1:] if signed and value.startswith("-") else value
    return digits.isdecimal()


def read_raw(path: pathlib.Path, *, heap: bool = False) -> list[dict[str, str]]:
    """Reads one runner CSV. Memory columns must be integers in a heap pass
    and empty otherwise, so a timing pass can never carry shim measurements."""
    lines = [line for line in path.read_text().splitlines() if line and not line.startswith("#")]
    reader = csv.DictReader(lines)
    if reader.fieldnames != HARNESS_FIELDS:
        raise SystemExit(f"unexpected schema in {path}: {reader.fieldnames}")
    rows = list(reader)
    for row in rows:
        for field in HEAP_FIELDS:
            value = row[field]
            if heap:
                if not is_integer_text(value, signed=field == "heap_retained_bytes"):
                    raise SystemExit(f"invalid {field} in heap pass {path}: {value!r}")
            elif value != "":
                raise SystemExit(f"timing CSV {path} carries heap measurement {field}={value!r}")
    invalid_reference_kinds = sorted(
        {row["reference_kind"] for row in rows} - REFERENCE_KINDS
    )
    if invalid_reference_kinds or any(not row["reference_kind"] for row in rows):
        raise SystemExit(
            f"invalid or unspecified reference_kind in {path}: {invalid_reference_kinds}"
        )
    return rows


def read_expected_cells(path: pathlib.Path) -> set[tuple[str, str, str, str]]:
    with path.open(newline="") as source:
        reader = csv.DictReader(source)
        if reader.fieldnames != EXPECTED_CELL_FIELDS:
            raise SystemExit(f"unexpected expected-cell schema in {path}: {reader.fieldnames}")
        rows = list(reader)
    keys = {
        (
            row["category"],
            row["benchmark_operation"],
            row["input_format"],
            row["output_format"],
        )
        for row in rows
    }
    if len(keys) != len(rows):
        raise SystemExit(f"duplicate cells in expected-cell manifest {path}")
    if any(not field for key in keys for field in key):
        raise SystemExit(f"empty field in expected-cell manifest {path}")
    return keys


def read_metadata(path: pathlib.Path) -> dict[str, str]:
    metadata: dict[str, str] = {}
    for line_number, line in enumerate(path.read_text().splitlines(), 1):
        if line.startswith("#") and "=" in line:
            key, value = line[1:].strip().split("=", 1)
            if not key or key in metadata:
                raise SystemExit(
                    f"empty or duplicate metadata key at {path}:{line_number}: {key!r}"
                )
            metadata[key] = value
    return metadata


def validate_runner_manifest(path: pathlib.Path, *, heap: bool = False) -> dict[str, str]:
    metadata = read_metadata(path)
    expected = {
        "format": "eidos-myra-opencv5-matrix-v2",
        "csv_schema_version": CSV_SCHEMA_VERSION,
        "heap_counter": "preloaded" if heap else "absent",
        "heap_probe": HEAP_PROBE_DEFINITION,
        "reference_kind_vocabulary": REFERENCE_KIND_VOCABULARY,
        "full_matrix_named_operation_variants": str(
            EXPECTED_FULL_NAMED_OPERATION_VARIANTS
        ),
        "full_matrix_cell_count": str(EXPECTED_FULL_CELLS),
        "in_place_reset_bank_capacity": str(IN_PLACE_RESET_BANK_CAPACITY),
        "in_place_batch_timing": IN_PLACE_BATCH_TIMING,
        "in_place_checksum": IN_PLACE_CHECKSUM,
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
    }
    for key, value in expected.items():
        if metadata.get(key) != value:
            raise SystemExit(
                f"runner manifest mismatch in {path}: {key}={metadata.get(key)!r}, expected={value!r}"
            )
    for key in ("motion_mask_active_pixels", "motion_mask_fnv1a64"):
        value = metadata.get(key, "")
        if not value.isdecimal() or int(value, 10) <= 0:
            raise SystemExit(f"invalid runner manifest value in {path}: {key}={value!r}")
    return metadata


def validate_implementation_cell_set(
    expected: set[tuple[str, str, str, str]],
    rows: list[dict[str, str]],
    samples: int,
    implementation: str,
    *,
    context: str,
) -> None:
    implementations = {row["implementation"] for row in rows}
    if implementations != {implementation}:
        raise SystemExit(
            f"{context} implementation mismatch: {sorted(implementations)}, "
            f"expected={[implementation]}"
        )
    grouped: dict[tuple[str, str, str, str], list[dict[str, str]]] = defaultdict(list)
    for row in rows:
        grouped[cell_key(row)].append(row)
    actual = set(grouped)
    if actual != expected:
        missing = sorted(expected - actual)
        unexpected = sorted(actual - expected)
        raise SystemExit(
            f"{context} emitted-cell set mismatch: "
            f"missing={missing[:8]} ({len(missing)} total), "
            f"unexpected={unexpected[:8]} ({len(unexpected)} total)"
        )
    expected_samples = set(range(samples))
    invalid_counts: list[tuple[tuple[str, str, str, str], int]] = []
    invalid_sample_indices: list[tuple[tuple[str, str, str, str], list[str]]] = []
    for key, cell_rows in grouped.items():
        if len(cell_rows) != samples:
            invalid_counts.append((key, len(cell_rows)))
        sample_values = [row["sample"] for row in cell_rows]
        if (
            any(not value.isdecimal() for value in sample_values)
            or {int(value, 10) for value in sample_values} != expected_samples
            or len(set(sample_values)) != len(sample_values)
        ):
            invalid_sample_indices.append((key, sample_values))
        for row in cell_rows:
            integer_fields = {
                "batch": False,
                "elapsed_ns": True,
                "input_width": False,
                "input_height": False,
                "output_width": False,
                "output_height": False,
                "checksum": True,
            }
            for field, allow_zero in integer_fields.items():
                value = row[field]
                if not value.isdecimal() or (int(value, 10) == 0 and not allow_zero):
                    raise SystemExit(
                        f"{context} has invalid {field} for cell {key}: {value!r}"
                    )
            for field in ("ns_per_iter", "mpix_per_s"):
                value = decimal_value(row[field], context=f"{context} {field}")
                if value < 0:
                    raise SystemExit(
                        f"{context} has negative {field} for cell {key}: {row[field]!r}"
                    )
    if invalid_counts:
        raise SystemExit(
            f"{context} sample cardinality differs from {samples}: {invalid_counts[:8]}"
        )
    if invalid_sample_indices:
        raise SystemExit(
            f"{context} sample indices differ from 0..{samples - 1}: "
            f"{invalid_sample_indices[:8]}"
        )


def load_reuse_evidence(
    root: pathlib.Path,
    args: argparse.Namespace,
    opencv_runner_source: pathlib.Path,
) -> ReuseEvidence:
    manifest_trust_anchor = getattr(args, "reuse_opencv_manifest_sha256", None)
    if not isinstance(manifest_trust_anchor, str) or not is_sha256(
        manifest_trust_anchor
    ):
        raise SystemExit(
            "reuse evidence requires a valid --reuse-opencv-manifest-sha256 trust anchor"
        )
    root = root.resolve()
    if not root.is_dir():
        raise SystemExit(f"reuse evidence directory does not exist: {root}")
    artifact_manifest = root / "artifacts.sha256"
    artifact_hashes, artifact_manifest_sha256 = read_artifact_manifest(
        root,
        artifact_manifest,
        manifest_trust_anchor,
    )
    provenance_path = root / "provenance.txt"
    sections = read_provenance_sections(provenance_path)
    provenance = sections.get("provenance", {})
    reference = sections.get("opencv_reference")
    runtime = sections.get("opencv_runtime")
    if reference is None or runtime is None:
        raise SystemExit(
            "reuse provenance must contain [opencv_reference] and [opencv_runtime] sections"
        )
    require_values(
        provenance,
        {
            "format": "eidos-myra-opencv5-matrix-provenance-v2",
            "csv_schema_version": CSV_SCHEMA_VERSION,
            "reference_kind_vocabulary": REFERENCE_KIND_VOCABULARY,
            "smoke": str(args.smoke).lower(),
            "input_sha256": sha256(args.input),
            "samples": str(args.samples),
            "warmup": str(args.warmup),
            "max_batch": str(args.max_batch),
            "in_place_reset_bank_capacity": str(IN_PLACE_RESET_BANK_CAPACITY),
            "in_place_batch_timing": IN_PLACE_BATCH_TIMING,
            "in_place_checksum": IN_PLACE_CHECKSUM,
            "cpu_affinity": args.cpu_affinity or "unset",
            "eidos_profile": "scalar_no_default_features",
            "opencv_version": "5.0.0",
            "opencv_threads": "1",
            "opencv_optimized": "true",
            "opencv_opencl": "false",
            "opencv_with_ipp": "true",
            "opencv_ipp_version": "2026.0.0",
            "exact_expected_cell_set_validated": "true",
            "uname": str(platform.uname()),
        },
        context="reuse provenance",
    )
    source_min_sample_ms = decimal_value(
        provenance.get("min_sample_ms", ""), context="reuse provenance min_sample_ms"
    )
    if source_min_sample_ms != Decimal(str(args.min_sample_ms)):
        raise SystemExit(
            "reuse provenance mismatch: "
            f"min_sample_ms={source_min_sample_ms}, expected={args.min_sample_ms}"
        )
    if not provenance.get("cxx"):
        raise SystemExit("reuse provenance is missing the source C++ compiler identity")
    require_values(
        reference,
        {
            "format": "eidos-opencv-reference-v1",
            "opencv_version": "5.0.0",
            "opencv_git_commit": OPENCV_REFERENCE_COMMIT,
            "opencv_git_tag": "5.0.0",
            "pkg_config_name": "opencv5",
            "build_type": "Release",
            "build_list": "core,imgproc,imgcodecs",
            "parallel_framework": "OpenMP",
            "with_ipp": "true",
            "ipp_version": "2026.0.0",
            "with_opencl": "false",
        },
        context="reuse OpenCV reference provenance",
    )

    expected_path = root / "expected_cells.csv"
    binary_path = root / "bin/myra_ops_opencv5_matrix"
    samples_path = root / "opencv_samples.csv"
    expected_hash = sha256(expected_path)
    binary_hash = sha256(binary_path)
    if provenance.get("expected_cell_manifest_sha256") != expected_hash:
        raise SystemExit(
            "reuse expected-cell manifest hash disagrees with provenance: "
            f"{expected_hash} != {provenance.get('expected_cell_manifest_sha256')!r}"
        )
    if artifact_hashes["expected_cells.csv"] != expected_hash:
        raise SystemExit("reuse expected-cell manifest hash disagrees with artifacts.sha256")
    if provenance.get("opencv_runner_binary_sha256") != binary_hash:
        raise SystemExit(
            "reuse OpenCV binary hash disagrees with provenance: "
            f"{binary_hash} != {provenance.get('opencv_runner_binary_sha256')!r}"
        )
    if artifact_hashes["bin/myra_ops_opencv5_matrix"] != binary_hash:
        raise SystemExit("reuse OpenCV binary hash disagrees with artifacts.sha256")
    current_source_hash = sha256(opencv_runner_source)
    if provenance.get("opencv_runner_source_sha256") != current_source_hash:
        raise SystemExit(
            "reuse OpenCV runner source is incompatible with the current reference contract: "
            f"{provenance.get('opencv_runner_source_sha256')!r} != {current_source_hash}"
        )
    for key in (
        "cell_manifest_source_sha256",
        "opencv_runner_source_sha256",
        "opencv_runner_binary_sha256",
    ):
        if not is_sha256(provenance.get(key, "")):
            raise SystemExit(f"reuse provenance has invalid {key}: {provenance.get(key)!r}")
    try:
        compile_command = shlex.split(provenance["compile_cpp"])
    except (KeyError, ValueError) as error:
        raise SystemExit("reuse provenance has an invalid compile_cpp command") from error
    required_compile_flags = {"-std=c++17", "-O3", "-DNDEBUG", "-march=native"}
    if not required_compile_flags.issubset(compile_command):
        raise SystemExit("reuse OpenCV compile command is missing required release/native flags")
    if not any(token.endswith("/tools/myra_ops_opencv5_matrix.cpp") for token in compile_command):
        raise SystemExit("reuse OpenCV compile command does not name the canonical runner source")
    if not any(token.endswith("/bin/myra_ops_opencv5_matrix") for token in compile_command):
        raise SystemExit("reuse OpenCV compile command does not name the retained runner binary")

    expected_cells = read_expected_cells(expected_path)
    if provenance.get("expected_cell_manifest_cells") != str(len(expected_cells)):
        raise SystemExit("reuse provenance expected-cell count disagrees with its manifest")
    if provenance.get("matrix_cells") != str(len(expected_cells)):
        raise SystemExit("reuse provenance matrix cell count disagrees with its manifest")
    named_variants = len({(key[0], key[1]) for key in expected_cells})
    if provenance.get("matrix_named_operation_variants") != str(named_variants):
        raise SystemExit("reuse provenance named-operation count disagrees with its manifest")

    opencv_metadata = validate_runner_manifest(samples_path)
    expected_min_ns = Decimal(str(args.min_sample_ms)) * Decimal(1_000_000)
    if expected_min_ns != expected_min_ns.to_integral_value():
        raise SystemExit("--min-sample-ms must convert to an integral nanosecond value")
    require_values(
        opencv_metadata,
        {
            "implementation": "opencv-5.0.0",
            "runner": "tools/myra_ops_opencv5_matrix.cpp",
            "opencv_version": "5.0.0",
            "opencv_optimized": "true",
            "opencv_threads_requested": "1",
            "opencv_threads_effective": "1",
            "opencl": "false",
            "with_ipp": "true",
            "opencv_ipp": "2026.0.0 [2026.0.0]",
            "samples": str(args.samples),
            "warmup_iterations": str(args.warmup),
            "min_sample_time_ns": str(int(expected_min_ns)),
            "max_batch": str(args.max_batch),
            "executed_matrix_cell_count": str(len(expected_cells)),
            "selected_expected_cell_count": str(len(expected_cells)),
            "exact_expected_cell_set_validated": "true",
        },
        context="reuse OpenCV runner metadata",
    )
    if runtime != opencv_metadata:
        missing = sorted(opencv_metadata.keys() - runtime.keys())
        extra = sorted(runtime.keys() - opencv_metadata.keys())
        differing = sorted(
            key
            for key in opencv_metadata.keys() & runtime.keys()
            if opencv_metadata[key] != runtime[key]
        )
        raise SystemExit(
            "reuse provenance [opencv_runtime] does not exactly mirror opencv_samples.csv: "
            f"missing={missing}, extra={extra}, differing={differing}"
        )
    opencv_rows = read_raw(samples_path)
    validate_implementation_cell_set(
        expected_cells,
        opencv_rows,
        args.samples,
        "opencv-5.0.0",
        context="reuse source OpenCV",
    )
    return ReuseEvidence(
        root=root,
        artifact_hashes=artifact_hashes,
        artifact_manifest_sha256=artifact_manifest_sha256,
        provenance=provenance,
        reference_provenance=reference,
        opencv_metadata=opencv_metadata,
        expected_cells=expected_cells,
        opencv_rows=opencv_rows,
    )


def copy_verified_reuse_artifact(
    source: pathlib.Path,
    destination: pathlib.Path,
    expected_sha256: str,
) -> None:
    shutil.copy2(source, destination)
    actual = sha256(destination)
    if actual != expected_sha256:
        raise SystemExit(
            f"reuse artifact changed while being copied: {source} "
            f"({actual} != {expected_sha256})"
        )


def select_reused_opencv_rows(
    evidence: ReuseEvidence,
    selected_cells: set[tuple[str, str, str, str]],
) -> tuple[list[dict[str, str]], str]:
    missing = selected_cells - evidence.expected_cells
    if missing:
        raise SystemExit(
            "reuse OpenCV evidence does not cover the selected Eidos cells: "
            f"{sorted(missing)[:8]} ({len(missing)} total)"
        )
    selection = "exact" if selected_cells == evidence.expected_cells else "subset"
    rows = [row for row in evidence.opencv_rows if cell_key(row) in selected_cells]
    return rows, selection


def validate_reused_canonical_inputs(
    evidence: ReuseEvidence,
    canonical_rgb: pathlib.Path,
    canonical_luma: pathlib.Path,
) -> None:
    for name, current in (
        ("canonical_rgb.ppm", canonical_rgb),
        ("canonical_luma.pgm", canonical_luma),
    ):
        current_hash = sha256(current)
        expected_hash = evidence.artifact_hashes[name]
        if current_hash != expected_hash:
            raise SystemExit(
                f"reuse canonical input mismatch for {name}: "
                f"current={current_hash}, source={expected_hash}"
            )


def write_reused_opencv_samples(
    path: pathlib.Path,
    evidence: ReuseEvidence,
    rows: list[dict[str, str]],
    *,
    selection: str,
    selected_cell_count: int,
    selected_expected_sha256: str,
    normalized_semantic_cells: int,
) -> None:
    metadata = dict(evidence.opencv_metadata)
    source_executed = metadata["executed_matrix_cell_count"]
    source_selected = metadata["selected_expected_cell_count"]
    source_exact = metadata["exact_expected_cell_set_validated"]
    metadata.update(
        {
            "executed_matrix_cell_count": "0",
            "selected_expected_cell_count": str(selected_cell_count),
            "selected_expected_cells_sha256": selected_expected_sha256,
            "exact_expected_cell_set_validated": "true",
            "result_rows": str(len(rows)),
            "sample_origin": "canonical_opencv_reuse",
            "opencv_execution_this_invocation": "false",
            "reuse_selection": selection,
            "reuse_source_opencv_samples_sha256": evidence.artifact_hashes[
                "opencv_samples.csv"
            ],
            "reuse_source_expected_cells_sha256": evidence.artifact_hashes[
                "expected_cells.csv"
            ],
            "source_executed_matrix_cell_count": source_executed,
            "source_selected_expected_cell_count": source_selected,
            "source_exact_expected_cell_set_validated": source_exact,
            "comparison_semantics_origin": "eidos-scalar comparison contract",
            "semantic_declarations_normalized_cells": str(normalized_semantic_cells),
        }
    )
    write_runner_samples(path, metadata, rows)


def write_runner_samples(
    path: pathlib.Path, metadata: dict[str, str], rows: list[dict[str, str]]
) -> None:
    with path.open("w", newline="") as target:
        for key, value in metadata.items():
            target.write(f"# {key}={value}\n")
        writer = csv.DictWriter(target, fieldnames=HARNESS_FIELDS)
        writer.writeheader()
        writer.writerows(rows)


def write_csv(
    path: pathlib.Path,
    fieldnames: list[str],
    rows: list[dict[str, object]],
    *,
    ignore_extra: bool = False,
) -> None:
    with path.open("w", newline="") as target:
        writer = csv.DictWriter(
            target,
            fieldnames=fieldnames,
            restval="",
            extrasaction="ignore" if ignore_extra else "raise",
        )
        writer.writeheader()
        writer.writerows(rows)


def cell_key(row: dict[str, str]) -> tuple[str, str, str, str]:
    return tuple(row[field] for field in KEY_FIELDS)  # type: ignore[return-value]


def normalize_opencv_comparison_semantics(
    eidos_rows: list[dict[str, str]],
    opencv_rows: list[dict[str, str]],
    eidos_implementation: str = EIDOS_SCALAR_IMPLEMENTATION,
) -> int:
    """Use one comparison-semantic authority without changing measurements.

    Semantic status and notes describe the Eidos/OpenCV comparison contract;
    they are not properties of OpenCV timing. The Rust runner owns that
    contract because it also emits the selected expected-cell set. OpenCV
    retains an independent reference-kind declaration, which must agree
    before its duplicated semantic fields are normalized.
    """

    grouped: dict[
        tuple[str, str, str, str], dict[str, list[dict[str, str]]]
    ] = defaultdict(lambda: defaultdict(list))
    for row in [*eidos_rows, *opencv_rows]:
        grouped[cell_key(row)][row["implementation"]].append(row)

    normalized_cells = 0
    for key, implementations in grouped.items():
        if set(implementations) != {eidos_implementation, OPENCV_IMPLEMENTATION}:
            raise SystemExit(
                f"cannot normalize comparison semantics for {key}: "
                f"{sorted(implementations)}"
            )
        eidos = implementations[eidos_implementation]
        opencv = implementations[OPENCV_IMPLEMENTATION]
        eidos_declarations = {
            (row["semantic_status"], row["semantic_note"]) for row in eidos
        }
        opencv_declarations = {
            (row["semantic_status"], row["semantic_note"]) for row in opencv
        }
        eidos_reference_kinds = {row["reference_kind"] for row in eidos}
        opencv_reference_kinds = {row["reference_kind"] for row in opencv}
        if len(eidos_declarations) != 1 or len(opencv_declarations) != 1:
            raise SystemExit(f"nondeterministic semantic declaration for {key}")
        if (
            len(eidos_reference_kinds) != 1
            or eidos_reference_kinds != opencv_reference_kinds
        ):
            raise SystemExit(f"reference-kind declaration mismatch for {key}")
        target_status, target_note = next(iter(eidos_declarations))
        if opencv_declarations != eidos_declarations:
            normalized_cells += 1
        for row in opencv:
            row["semantic_status"] = target_status
            row["semantic_note"] = target_note
    return normalized_cells


def validate_exact_cell_sets(
    expected: set[tuple[str, str, str, str]],
    eidos_rows: list[dict[str, str]],
    opencv_rows: list[dict[str, str]],
    samples: int,
    eidos_implementation: str = EIDOS_SCALAR_IMPLEMENTATION,
) -> None:
    validate_implementation_cell_set(
        expected,
        eidos_rows,
        samples,
        eidos_implementation,
        context=eidos_implementation,
    )
    validate_implementation_cell_set(
        expected,
        opencv_rows,
        samples,
        "opencv-5.0.0",
        context="opencv-5.0.0",
    )


def summarize_cells(
    eidos_rows: list[dict[str, str]],
    opencv_rows: list[dict[str, str]],
    samples: int,
    eidos_implementation: str = EIDOS_SCALAR_IMPLEMENTATION,
) -> list[dict[str, object]]:
    grouped: dict[tuple[str, str, str, str], dict[str, list[dict[str, str]]]] = defaultdict(
        lambda: defaultdict(list)
    )
    for row in [*eidos_rows, *opencv_rows]:
        grouped[cell_key(row)][row["implementation"]].append(row)
    summary: list[dict[str, object]] = []
    for key in sorted(grouped):
        implementations = grouped[key]
        if set(implementations) != {eidos_implementation, OPENCV_IMPLEMENTATION}:
            raise SystemExit(f"missing implementation for cell {key}: {sorted(implementations)}")
        eidos = implementations[eidos_implementation]
        opencv = implementations[OPENCV_IMPLEMENTATION]
        if len(eidos) != samples or len(opencv) != samples:
            raise SystemExit(f"sample cardinality mismatch for {key}: {len(eidos)}/{len(opencv)}")
        eidos_statuses = {row["semantic_status"] for row in eidos}
        opencv_statuses = {row["semantic_status"] for row in opencv}
        eidos_reference_kinds = {row["reference_kind"] for row in eidos}
        opencv_reference_kinds = {row["reference_kind"] for row in opencv}
        eidos_notes = {row["semantic_note"] for row in eidos}
        opencv_notes = {row["semantic_note"] for row in opencv}
        if (
            len(eidos_statuses) != 1
            or eidos_statuses != opencv_statuses
            or len(eidos_reference_kinds) != 1
            or eidos_reference_kinds != opencv_reference_kinds
            or len(eidos_notes) != 1
            or eidos_notes != opencv_notes
        ):
            raise SystemExit(f"semantic declaration mismatch for {key}")
        eidos_checksums = {row["checksum"] for row in eidos}
        opencv_checksums = {row["checksum"] for row in opencv}
        if len(eidos_checksums) != 1 or len(opencv_checksums) != 1:
            raise SystemExit(f"nondeterministic checksum for {key}")
        input_sizes = {(row["input_width"], row["input_height"]) for row in [*eidos, *opencv]}
        if len(input_sizes) != 1:
            raise SystemExit(f"input dimensions differ within cell {key}: {sorted(input_sizes)}")
        input_width, input_height = next(iter(input_sizes))
        eidos_ns = statistics.median(float(row["ns_per_iter"]) for row in eidos)
        opencv_ns = statistics.median(float(row["ns_per_iter"]) for row in opencv)
        # A batch=1 smoke sample can quantize to zero on coarse/virtualized
        # clocks. Smoke timing is not performance evidence, so keep reporting
        # total and deterministic without allowing a zero-duration division.
        ratio = max(opencv_ns, 1.0) / max(eidos_ns, 1.0)
        exact = eidos_checksums == opencv_checksums
        declared_status = eidos[0]["semantic_status"]
        if declared_status == "exact_candidate":
            equivalence = "exact_checksum" if exact else "unexpected_checksum_mismatch"
        elif declared_status == "conversion_semantics_may_differ":
            equivalence = "conversion_semantics_differ"
        elif declared_status == "algorithm_semantics_may_differ":
            equivalence = "algorithm_semantics_differ"
        elif declared_status == "conversion_and_algorithm_semantics_may_differ":
            equivalence = "conversion_and_algorithm_semantics_differ"
        else:
            raise SystemExit(f"unknown semantic_status for {key}: {declared_status!r}")
        summary.append(
            {
                "category": key[0],
                "operation": key[1],
                "input_format": key[2],
                "output_format": key[3],
                "reference_kind": eidos[0]["reference_kind"],
                "semantic_status": declared_status,
                "semantic_note": eidos[0]["semantic_note"],
                "equivalence_status": equivalence,
                "output_checksum_match": str(exact).lower(),
                "exact_equivalent": str(equivalence == "exact_checksum").lower(),
                "eidos_median_ns": f"{eidos_ns:.3f}",
                "opencv_median_ns": f"{opencv_ns:.3f}",
                "opencv_over_eidos_speedup": f"{ratio:.6f}",
                "performance_winner": "eidos" if ratio > 1.0 else "opencv" if ratio < 1.0 else "tie",
                "eidos_checksum": next(iter(eidos_checksums)),
                "opencv_checksum": next(iter(opencv_checksums)),
                "input_width": input_width,
                "input_height": input_height,
            }
        )
    return summary


def heap_cells_by_key(
    rows: list[dict[str, str]],
    implementation: str,
    timing_checksums: dict[tuple[str, str, str, str], str],
    *,
    context: str,
) -> dict[tuple[str, str, str, str], dict[str, int]]:
    """One heap row per cell; its checksum must equal the timing pass's, so the
    heap pass provably ran the same operation on the same input."""
    result: dict[tuple[str, str, str, str], dict[str, int]] = {}
    for row in rows:
        key = cell_key(row)
        if row["implementation"] != implementation or key in result:
            raise SystemExit(f"{context} has an unexpected or duplicate row for {key}")
        if timing_checksums.get(key) != row["checksum"]:
            raise SystemExit(
                f"{context} checksum differs from the timing pass for {key}: "
                f"{row['checksum']} != {timing_checksums.get(key)}"
            )
        result[key] = {field: int(row[field], 10) for field in HEAP_FIELDS}
    if set(result) != set(timing_checksums):
        raise SystemExit(f"{context} cell set differs from the timing pass")
    return result


def compare_lower(eidos: int, opencv: int) -> str:
    return "eidos" if eidos < opencv else "opencv" if opencv < eidos else "tie"


def attach_heap_columns(
    cells: list[dict[str, object]],
    eidos_heap: dict[tuple[str, str, str, str], dict[str, int]],
    opencv_heap: dict[tuple[str, str, str, str], dict[str, int]],
) -> None:
    for cell in cells:
        key = (
            str(cell["category"]),
            str(cell["operation"]),
            str(cell["input_format"]),
            str(cell["output_format"]),
        )
        eidos = eidos_heap[key]
        opencv = opencv_heap[key]
        for prefix, values in (("eidos", eidos), ("opencv", opencv)):
            for field in HEAP_FIELDS:
                cell[f"{prefix}_{field}"] = values[field]
        eidos_peak = eidos["heap_peak_extra_bytes"]
        opencv_peak = opencv["heap_peak_extra_bytes"]
        cell["heap_fewer_allocs"] = compare_lower(eidos["heap_allocs"], opencv["heap_allocs"])
        cell["heap_lower_peak_extra"] = compare_lower(eidos_peak, opencv_peak)
        cell["heap_opencv_over_eidos_peak_extra"] = (
            f"{opencv_peak / eidos_peak:.6f}" if eidos_peak > 0 and opencv_peak > 0 else "n/a"
        )


def heap_group_summary(members: list[dict[str, object]]) -> dict[str, object]:
    """Zero-peak cells are counted, never divided: a geomean needs both sides
    to have allocated during the probe call."""
    eidos_allocs = [int(cell["eidos_heap_allocs"]) for cell in members]  # type: ignore[arg-type]
    opencv_allocs = [int(cell["opencv_heap_allocs"]) for cell in members]  # type: ignore[arg-type]
    eidos_peaks = [int(cell["eidos_heap_peak_extra_bytes"]) for cell in members]  # type: ignore[arg-type]
    opencv_peaks = [int(cell["opencv_heap_peak_extra_bytes"]) for cell in members]  # type: ignore[arg-type]
    ratios = [
        opencv_peak / eidos_peak
        for eidos_peak, opencv_peak in zip(eidos_peaks, opencv_peaks)
        if eidos_peak > 0 and opencv_peak > 0
    ]
    return {
        "heap_eidos_fewer_allocs": sum(e < o for e, o in zip(eidos_allocs, opencv_allocs)),
        "heap_opencv_fewer_allocs": sum(o < e for e, o in zip(eidos_allocs, opencv_allocs)),
        "heap_equal_allocs": sum(e == o for e, o in zip(eidos_allocs, opencv_allocs)),
        "heap_eidos_lower_peak": sum(e < o for e, o in zip(eidos_peaks, opencv_peaks)),
        "heap_opencv_lower_peak": sum(o < e for e, o in zip(eidos_peaks, opencv_peaks)),
        "heap_equal_peak": sum(e == o for e, o in zip(eidos_peaks, opencv_peaks)),
        "heap_zero_peak_both": sum(e == 0 and o == 0 for e, o in zip(eidos_peaks, opencv_peaks)),
        "heap_zero_peak_eidos_only": sum(
            e == 0 and o > 0 for e, o in zip(eidos_peaks, opencv_peaks)
        ),
        "heap_zero_peak_opencv_only": sum(
            o == 0 and e > 0 for e, o in zip(eidos_peaks, opencv_peaks)
        ),
        "heap_peak_ratio_cells": len(ratios),
        "heap_opencv_over_eidos_peak_geomean": f"{geomean(ratios):.6f}" if ratios else "n/a",
        "heap_eidos_allocs_per_call_total": sum(eidos_allocs),
        "heap_opencv_allocs_per_call_total": sum(opencv_allocs),
    }


def heap_aggregate(cells: list[dict[str, object]]) -> list[dict[str, object]]:
    """Memory section of aggregate_summary.csv: overall and per category over
    every declared-FourCC cell (memory has no semantic-parity partition)."""
    groups: dict[str, list[dict[str, object]]] = defaultdict(list)
    for cell in cells:
        groups[str(cell["category"])].append(cell)
    output: list[dict[str, object]] = []
    for group_type, category, members in [
        ("overall", "ALL", list(cells)),
        *[("category", name, groups[name]) for name in sorted(groups)],
    ]:
        output.append(
            {
                "weighting": "declared_fourcc",
                "scope": "heap_memory",
                "group_type": group_type,
                "category": category,
                "input_format": "ALL",
                "cells": len(members),
                **heap_group_summary(members),
            }
        )
    return output


def heap_report_lines(heap_rows: list[dict[str, object]], heap_warmup: int) -> list[str]:
    lines = [
        "## Heap memory (separate untimed pass)",
        "",
        (
            "Measured by a second run of both runners under the same `tools/heap_counter` "
            f"LD_PRELOAD shim ({HEAP_PASS_SAMPLES} sample, batch={HEAP_PASS_MAX_BATCH}, "
            f"warmup={heap_warmup}); timings above come from the shim-free pass. Per cell, "
            "one extra untimed call is bracketed by counter snapshots: allocations and "
            "requested bytes during it, and its peak live heap above the live heap before it. "
            "Peak ratios are `OpenCV / Eidos` (above 1.0 means Eidos peaks lower) over cells "
            "where both sides allocate; zero-allocation cells are counted separately."
        ),
        "",
        "| Group | Cells | Eidos fewer allocs | OpenCV fewer allocs | Equal allocs | "
        "Eidos lower peak | OpenCV lower peak | Equal peak | Zero peak (both / Eidos only / OpenCV only) | "
        "OpenCV/Eidos peak geomean (cells) | Eidos allocs/call total | OpenCV allocs/call total |",
        "|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|",
    ]
    for row in heap_rows:
        label = "overall" if row["group_type"] == "overall" else str(row["category"])
        geomean_value = str(row["heap_opencv_over_eidos_peak_geomean"])
        geomean_display = geomean_value if geomean_value == "n/a" else f"{geomean_value}×"
        lines.append(
            f"| {label} | {row['cells']} | {row['heap_eidos_fewer_allocs']} | "
            f"{row['heap_opencv_fewer_allocs']} | {row['heap_equal_allocs']} | "
            f"{row['heap_eidos_lower_peak']} | {row['heap_opencv_lower_peak']} | "
            f"{row['heap_equal_peak']} | {row['heap_zero_peak_both']} / "
            f"{row['heap_zero_peak_eidos_only']} / {row['heap_zero_peak_opencv_only']} | "
            f"{geomean_display} ({row['heap_peak_ratio_cells']}) | "
            f"{row['heap_eidos_allocs_per_call_total']} | "
            f"{row['heap_opencv_allocs_per_call_total']} |"
        )
    lines += [
        "",
        (
            "Per-cell values (`*_heap_allocs`, `*_heap_alloc_bytes`, `*_heap_peak_extra_bytes`, "
            "`*_heap_retained_bytes`, `*_heap_setup_bytes`) are in `cell_summary.csv`. "
            "`heap_setup_bytes` is informational: it includes destination and scratch "
            "buffers each runner allocates before warmup, which differ by runner design."
        ),
        "",
    ]
    return lines


def physical_format(name: str) -> str:
    return {
        "R8": "LUMA8",
        "GREY": "LUMA8",
        "RG24": "RGB3_LAYOUT",
        "RGB3": "RGB3_LAYOUT",
        "BGR3": "BGR3_LAYOUT",
        "BG24": "BGR3_LAYOUT",
        "RGBA": "RGBA4_LAYOUT",
        "BGRA": "BGRA4_LAYOUT",
    }.get(name, name)


def geomean(values: list[float]) -> float:
    return math.exp(sum(math.log(value) for value in values) / len(values))


def physical_cells(cells: list[dict[str, object]]) -> list[dict[str, object]]:
    grouped: dict[tuple[str, str, str, str], list[dict[str, object]]] = defaultdict(list)
    for cell in cells:
        key = (
            str(cell["category"]),
            str(cell["operation"]),
            physical_format(str(cell["input_format"])),
            physical_format(str(cell["output_format"])),
        )
        grouped[key].append(cell)
    collapsed: list[dict[str, object]] = []
    for key, aliases in sorted(grouped.items()):
        ratios = [float(cell["opencv_over_eidos_speedup"]) for cell in aliases]
        equivalences = {str(cell["equivalence_status"]) for cell in aliases}
        if equivalences == {"exact_checksum"}:
            equivalence = "exact_checksum"
        elif "unexpected_checksum_mismatch" in equivalences:
            equivalence = "unexpected_checksum_mismatch"
        elif "conversion_and_algorithm_semantics_differ" in equivalences or (
            "conversion_semantics_differ" in equivalences
            and "algorithm_semantics_differ" in equivalences
        ):
            equivalence = "conversion_and_algorithm_semantics_differ"
        elif "algorithm_semantics_differ" in equivalences:
            equivalence = "algorithm_semantics_differ"
        else:
            equivalence = "conversion_semantics_differ"
        collapsed.append(
            {
                "category": key[0],
                "operation": key[1],
                "input_format": key[2],
                "output_format": key[3],
                "equivalence_status": equivalence,
                "opencv_over_eidos_speedup": geomean(ratios),
                "alias_cells": len(aliases),
            }
        )
    return collapsed


def scope_cells(cells: list[dict[str, object]], scope: str) -> list[dict[str, object]]:
    if scope == "exact_semantic":
        return [cell for cell in cells if cell["equivalence_status"] == "exact_checksum"]
    if scope == "packed_conversion_nonparity":
        return [cell for cell in cells if cell["equivalence_status"] == "conversion_semantics_differ"]
    if scope == "algorithm_nonparity":
        return [cell for cell in cells if cell["equivalence_status"] == "algorithm_semantics_differ"]
    if scope == "conversion_algorithm_nonparity":
        return [
            cell
            for cell in cells
            if cell["equivalence_status"] == "conversion_and_algorithm_semantics_differ"
        ]
    if scope == "declared_nonparity":
        return [
            cell
            for cell in cells
            if cell["equivalence_status"]
            in {
                "conversion_semantics_differ",
                "algorithm_semantics_differ",
                "conversion_and_algorithm_semantics_differ",
            }
        ]
    if scope == "all_api_work":
        return list(cells)
    raise AssertionError(scope)


def aggregate(cells: list[dict[str, object]]) -> list[dict[str, object]]:
    output: list[dict[str, object]] = []
    for weighting, weighted_cells in (
        ("declared_fourcc", cells),
        ("physical_layout_dealiased", physical_cells(cells)),
    ):
        for scope in (
            "exact_semantic",
            "all_api_work",
            "packed_conversion_nonparity",
            "algorithm_nonparity",
            "conversion_algorithm_nonparity",
            "declared_nonparity",
        ):
            scoped = scope_cells(weighted_cells, scope)
            group_specs = [("overall", lambda cell: ("ALL", "ALL"))]
            group_specs += [("category", lambda cell: (str(cell["category"]), "ALL"))]
            group_specs += [("input_format", lambda cell: ("ALL", str(cell["input_format"])))]
            group_specs += [
                (
                    "category_input_format",
                    lambda cell: (str(cell["category"]), str(cell["input_format"])),
                )
            ]
            for group_type, key_fn in group_specs:
                groups: dict[tuple[str, str], list[dict[str, object]]] = defaultdict(list)
                for cell in scoped:
                    groups[key_fn(cell)].append(cell)
                if group_type == "overall" and not groups:
                    output.append(
                        {
                            "weighting": weighting,
                            "scope": scope,
                            "group_type": group_type,
                            "category": "ALL",
                            "input_format": "ALL",
                            "cells": 0,
                            "eidos_wins": 0,
                            "opencv_wins": 0,
                            "ties": 0,
                            "opencv_over_eidos_geomean": "n/a",
                        }
                    )
                for (category, input_format), members in sorted(groups.items()):
                    ratios = [float(cell["opencv_over_eidos_speedup"]) for cell in members]
                    wins = sum(value > 1.0 for value in ratios)
                    losses = sum(value < 1.0 for value in ratios)
                    output.append(
                        {
                            "weighting": weighting,
                            "scope": scope,
                            "group_type": group_type,
                            "category": category,
                            "input_format": input_format,
                            "cells": len(members),
                            "eidos_wins": wins,
                            "opencv_wins": losses,
                            "ties": len(ratios) - wins - losses,
                            "opencv_over_eidos_geomean": f"{geomean(ratios):.6f}",
                        }
                    )
    return output


def overall_row(aggregates: list[dict[str, object]], weighting: str, scope: str) -> dict[str, object]:
    return next(
        row
        for row in aggregates
        if row["weighting"] == weighting
        and row["scope"] == scope
        and row["group_type"] == "overall"
    )


def report_eidos_label(implementation: str) -> str:
    return "Eidos " + implementation.removeprefix("eidos-")


def write_report(
    path: pathlib.Path,
    cells: list[dict[str, object]],
    aggregates: list[dict[str, object]],
    smoke: bool,
    rust_target_cpu: str,
    reuse_selection: str | None = None,
    reuse_source_cells: int | None = None,
    heap_section: list[str] | None = None,
    eidos_profile: str = "scalar_no_default_features",
    eidos_label: str = "Eidos scalar",
) -> None:
    unexpected = sum(cell["equivalence_status"] == "unexpected_checksum_mismatch" for cell in cells)
    lines = [
        f"# {eidos_label} vs OpenCV 5.0.0 operation × format matrix",
        "",
        "> Smoke validation only; timings are not performance evidence."
        if smoke
        else "> Performance run. Exact-semantic and non-parity API-work aggregates are intentionally separate.",
        "",
        (
            f"> Eidos compile profile: `{eidos_profile}`; "
            f"Rust target CPU: `{rust_target_cpu}`."
        ),
        "",
    ]
    if reuse_selection is not None:
        lines += [
            (
                "> OpenCV timings are canonical reused evidence, not measurements from "
                f"this invocation (`{reuse_selection}` selection: {len(cells)} of "
                f"{reuse_source_cells} source cells)."
            ),
            "",
        ]
    lines += [
        f"Cells: **{len(cells)}** across **{len({str(cell['operation']) for cell in cells})}** named operation variants; "
        f"output-checksum matches: **{sum(cell['output_checksum_match'] == 'true' for cell in cells)}**; "
        f"exact-semantic cells: **{sum(cell['equivalence_status'] == 'exact_checksum' for cell in cells)}**; "
        f"declared conversion-semantic non-parity: **{sum(cell['equivalence_status'] == 'conversion_semantics_differ' for cell in cells)}**; "
        f"declared algorithm-semantic non-parity: **{sum(cell['equivalence_status'] == 'algorithm_semantics_differ' for cell in cells)}**; "
        f"declared conversion+algorithm non-parity: **{sum(cell['equivalence_status'] == 'conversion_and_algorithm_semantics_differ' for cell in cells)}**; "
        f"unexpected mismatches: **{unexpected}**.",
        "",
        "Reference kinds: "
        + ", ".join(
            f"`{kind}`={count}"
            for kind, count in sorted(
                Counter(str(cell["reference_kind"]) for cell in cells).items()
            )
        )
        + ".",
        "",
        "An output-checksum match is observational for this Myra workload; it does not promote a cell with declared conversion or algorithm non-parity into the exact-semantic partition. This is especially important for stateful background models, whose output mask is hashed but whose updated floating-point model state is not.",
        "The all-API-work and declared-nonparity aggregates compare end-to-end runtime only. The conversion-only, algorithm-only, and combined partitions are disjoint; declared-nonparity is their union and counts each cell once.",
        "A speedup above 1.0 means Eidos is faster (`OpenCV median / Eidos median`).",
        "Physical-layout weighting collapses R8/GREY, RG24/RGB3, and BGR3/BG24 aliases before computing win counts and geomeans.",
        "",
        "| Weighting | Scope | Cells | Eidos wins | OpenCV wins | Ties | OpenCV/Eidos geomean |",
        "|---|---:|---:|---:|---:|---:|---:|",
    ]
    for weighting in ("declared_fourcc", "physical_layout_dealiased"):
        for scope in (
            "exact_semantic",
            "all_api_work",
            "packed_conversion_nonparity",
            "algorithm_nonparity",
            "conversion_algorithm_nonparity",
            "declared_nonparity",
        ):
            row = overall_row(aggregates, weighting, scope)
            geomean_value = str(row["opencv_over_eidos_geomean"])
            geomean_display = geomean_value if geomean_value == "n/a" else f"{geomean_value}×"
            lines.append(
                f"| {weighting} | {scope} | {row['cells']} | {row['eidos_wins']} | "
                f"{row['opencv_wins']} | {row['ties']} | {geomean_display} |"
            )
    lines += [
        "",
        "## Declared-FourCC category aggregates",
        "",
        "| Scope | Category | Cells | Eidos wins | OpenCV wins | Geomean |",
        "|---|---|---:|---:|---:|---:|",
    ]
    for scope in (
        "exact_semantic",
        "all_api_work",
        "packed_conversion_nonparity",
        "algorithm_nonparity",
        "conversion_algorithm_nonparity",
        "declared_nonparity",
    ):
        category_rows = [
            row
            for row in aggregates
            if row["weighting"] == "declared_fourcc"
            and row["scope"] == scope
            and row["group_type"] == "category"
        ]
        for row in category_rows:
            lines.append(
                f"| {scope} | {row['category']} | {row['cells']} | {row['eidos_wins']} | "
                f"{row['opencv_wins']} | {row['opencv_over_eidos_geomean']}× |"
            )
    if heap_section is not None:
        lines += ["", *heap_section[:-1]]
    lines += [
        "",
        (
            "Detailed evidence: `expected_cells.csv`, `cell_summary.csv`, "
            "`aggregate_summary.csv`, `combined_samples.csv`, and `provenance.txt`. "
            "`opencv_samples.csv` and `combined_samples.csv` contain the exact selected "
            "comparison view; the byte-identical canonical OpenCV source is retained as "
            "`reuse/source-opencv_samples.csv`."
            if reuse_selection is not None
            else "Detailed evidence: `expected_cells.csv`, `cell_summary.csv`, "
            "`aggregate_summary.csv`, `combined_samples.csv`, and `provenance.txt`."
        ),
        "The exact measured Rust and OpenCV runner binaries are retained under `bin/` and covered by `artifacts.sha256`.",
        "",
    ]
    path.write_text("\n".join(lines))


@dataclass(frozen=True)
class HeapPass:
    eidos: dict[tuple[str, str, str, str], dict[str, int]]
    opencv: dict[tuple[str, str, str, str], dict[str, int]]
    warmup: int
    shim: pathlib.Path
    build_command: list[str]
    eidos_command: list[str]
    opencv_command: list[str]

    def provenance_lines(self) -> list[str]:
        return [
            "heap_pass=true",
            "heap_pass_mode=separate_untimed_pass_after_timing",
            f"heap_pass_samples={HEAP_PASS_SAMPLES}",
            f"heap_pass_warmup={self.warmup}",
            f"heap_pass_min_sample_ms={HEAP_PASS_MIN_SAMPLE_MS}",
            f"heap_pass_max_batch={HEAP_PASS_MAX_BATCH}",
            f"heap_probe={HEAP_PROBE_DEFINITION}",
            f"heap_counter_source_sha256={sha256(HEAP_SHIM_DIR / 'heap_counter.c')}",
            f"heap_counter_header_sha256={sha256(HEAP_SHIM_DIR / 'heap_counter.h')}",
            f"heap_counter_binary_sha256={sha256(self.shim)}",
            f"build_heap_counter={shlex.join(self.build_command)}",
            f"heap_run_eidos={shlex.join(self.eidos_command)}",
            f"heap_run_opencv={shlex.join(self.opencv_command)}",
        ]


def run_heap_pass(
    args: argparse.Namespace,
    output: pathlib.Path,
    *,
    rust_binary: pathlib.Path,
    cpp_binary: pathlib.Path,
    canonical_rgb: pathlib.Path,
    canonical_luma: pathlib.Path,
    expected_cells_csv: pathlib.Path,
    filters: list[str],
    measurement_env: dict[str, str],
    eidos_rows: list[dict[str, str]],
    opencv_rows: list[dict[str, str]],
) -> HeapPass:
    """Runs both runners once more under the heap-counter shim.

    This is a separate process per runner after the timing pass, so the shim's
    per-allocation atomics can never touch a timed sample. One sample with
    batch=1 keeps it cheap; warmup is at least one call so lazily allocated
    operation state lands in heap_setup_bytes rather than in the probe call.
    """
    build_dir = output / "heap_counter"
    build_command = ["bash", str(HEAP_SHIM_DIR / "build.sh"), "--test", str(build_dir)]
    run(build_command)
    shim = output / "bin/libheap_counter.so"
    shutil.copy2(build_dir / "libheap_counter.so", shim)
    warmup = max(1, args.warmup)
    common = [
        "--samples",
        str(HEAP_PASS_SAMPLES),
        "--warmup",
        str(warmup),
        "--min-sample-ms",
        str(HEAP_PASS_MIN_SAMPLE_MS),
        "--max-batch",
        str(HEAP_PASS_MAX_BATCH),
    ]
    eidos_csv = output / "eidos_heap_samples.csv"
    opencv_csv = output / "opencv_heap_samples.csv"
    heap_expected_cells = build_dir / "expected_cells.csv"
    eidos_command = [
        str(rust_binary),
        "--input",
        str(args.input),
        "--csv-out",
        str(eidos_csv),
        "--expected-cells-out",
        str(heap_expected_cells),
        *common,
        *filters,
    ]
    opencv_command = [
        str(cpp_binary),
        "--input",
        str(args.input),
        "--rgb-input",
        str(canonical_rgb),
        "--luma-input",
        str(canonical_luma),
        "--csv-out",
        str(opencv_csv),
        "--expected-cells",
        str(expected_cells_csv),
        *common,
        *filters,
    ]
    heap_env = measurement_env.copy()
    heap_env["LD_PRELOAD"] = str(shim)
    pinned_eidos = pinned(eidos_command, args.cpu_affinity)
    pinned_opencv = pinned(opencv_command, args.cpu_affinity)
    run(pinned_eidos, env=heap_env)
    if sha256(heap_expected_cells) != sha256(expected_cells_csv):
        raise SystemExit("heap pass selected a different expected-cell manifest")
    run(pinned_opencv, env=heap_env)
    expected_cells = read_expected_cells(expected_cells_csv)
    results: dict[str, dict[tuple[str, str, str, str], dict[str, int]]] = {}
    for implementation, path, timing_rows in (
        (args.eidos_implementation, eidos_csv, eidos_rows),
        (OPENCV_IMPLEMENTATION, opencv_csv, opencv_rows),
    ):
        validate_runner_manifest(path, heap=True)
        rows = read_raw(path, heap=True)
        validate_implementation_cell_set(
            expected_cells,
            rows,
            HEAP_PASS_SAMPLES,
            implementation,
            context=f"{implementation} heap pass",
        )
        timing_checksums = {cell_key(row): row["checksum"] for row in timing_rows}
        results[implementation] = heap_cells_by_key(
            rows, implementation, timing_checksums, context=f"{implementation} heap pass"
        )
    return HeapPass(
        eidos=results[args.eidos_implementation],
        opencv=results[OPENCV_IMPLEMENTATION],
        warmup=warmup,
        shim=shim,
        build_command=build_command,
        eidos_command=pinned_eidos,
        opencv_command=pinned_opencv,
    )


def main() -> int:
    args = parse_args()
    if not args.input.is_file():
        raise SystemExit(f"input does not exist: {args.input}")
    if args.multi_pass:
        sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
        import myra_matrix_multi

        return myra_matrix_multi.run_host(args, sys.modules[__name__])
    rust_build_env = rust_build_environment(args)
    rust_runner_source = ROOT / "crates/benches/src/bin/myra_ops_matrix.rs"
    cell_manifest_source = ROOT / "crates/benches/src/support/myra_matrix.rs"
    opencv_runner_source = ROOT / "tools/myra_ops_opencv5_matrix.cpp"
    orchestrator_source = pathlib.Path(__file__).resolve()
    reuse_evidence = (
        load_reuse_evidence(args.reuse_opencv_from, args, opencv_runner_source)
        if args.reuse_opencv_from is not None
        else None
    )

    output = args.output_dir
    output.mkdir(parents=True, exist_ok=False)
    (output / "bin").mkdir()
    cpp_binary = output / "bin/myra_ops_opencv5_matrix"
    opencv_csv = output / "opencv_samples.csv"
    env = os.environ.copy()
    pc_dir: pathlib.Path | None = None
    compile_cpp: list[str] | None = None
    if reuse_evidence is None:
        pc_dir = locate_pkgconfig(args.opencv_install)
        env["PKG_CONFIG_PATH"] = str(pc_dir)
        version = run(["pkg-config", "--modversion", "opencv5"], env=env, capture=True)
        if version != "5.0.0":
            raise SystemExit(f"isolated package is OpenCV {version}; expected 5.0.0")
        cflags = shlex.split(run(["pkg-config", "--cflags", "opencv5"], env=env, capture=True))
        libs = shlex.split(run(["pkg-config", "--libs", "opencv5"], env=env, capture=True))
        compile_cpp = [
            args.cxx,
            "-std=c++17",
            "-O3",
            "-DNDEBUG",
            "-march=native",
            "-Wall",
            "-Wextra",
            "-Wpedantic",
            "-Wno-deprecated-declarations",
            str(opencv_runner_source),
            "-o",
            str(cpp_binary),
            *cflags,
            *libs,
            f"-Wl,-rpath,{args.opencv_install / 'lib'}",
            f"-Wl,-rpath,{args.opencv_install / 'lib64'}",
        ]
        run(compile_cpp, env=env)
    else:
        copy_verified_reuse_artifact(
            reuse_evidence.root / "bin/myra_ops_opencv5_matrix",
            cpp_binary,
            reuse_evidence.artifact_hashes["bin/myra_ops_opencv5_matrix"],
        )
        reuse_dir = output / "reuse"
        reuse_dir.mkdir()
        for source_name, output_name, expected_hash in (
            (
                "opencv_samples.csv",
                "source-opencv_samples.csv",
                reuse_evidence.artifact_hashes["opencv_samples.csv"],
            ),
            (
                "expected_cells.csv",
                "source_expected_cells.csv",
                reuse_evidence.artifact_hashes["expected_cells.csv"],
            ),
            (
                "provenance.txt",
                "source_provenance.txt",
                reuse_evidence.artifact_hashes["provenance.txt"],
            ),
            (
                "artifacts.sha256",
                "source_artifacts.sha256",
                reuse_evidence.artifact_manifest_sha256,
            ),
        ):
            copy_verified_reuse_artifact(
                reuse_evidence.root / source_name,
                reuse_dir / output_name,
                expected_hash,
            )

    build_rust = [
        "cargo",
        "build",
        "--release",
        "--no-default-features",
        *(["--features", ",".join(args.eidos_features)] if args.eidos_features else []),
        "-p",
        "eidos-benches",
        "--bin",
        "myra_ops_matrix",
    ]
    run(build_rust, env=rust_build_env)
    built_rust_binary = args.cargo_target_dir / "release/myra_ops_matrix"
    rust_binary = output / "bin/myra_ops_matrix"
    if not built_rust_binary.is_file():
        raise SystemExit(f"built Rust matrix runner not found: {built_rust_binary}")
    shutil.copy2(built_rust_binary, rust_binary)

    canonical_rgb = output / "canonical_rgb.ppm"
    canonical_luma = output / "canonical_luma.pgm"
    expected_cells_csv = output / "expected_cells.csv"
    eidos_csv = output / "eidos_samples.csv"
    route_sidecar_csv = output / "route_sidecar.csv"
    common = [
        "--samples",
        str(args.samples),
        "--warmup",
        str(args.warmup),
        "--min-sample-ms",
        str(args.min_sample_ms),
        "--max-batch",
        str(args.max_batch),
    ]
    filters: list[str] = []
    for flag, value in (
        ("--categories", args.categories),
        ("--operations", args.operations),
        ("--formats", args.formats),
    ):
        if value:
            filters.extend([flag, value])
    rust_command = [
        str(rust_binary),
        "--input",
        str(args.input),
        "--csv-out",
        str(eidos_csv),
        "--expected-cells-out",
        str(expected_cells_csv),
        "--canonical-rgb-out",
        str(canonical_rgb),
        "--canonical-luma-out",
        str(canonical_luma),
        *common,
        *filters,
    ]
    if args.route_sidecar:
        rust_command.extend(["--route-sidecar-out", str(route_sidecar_csv)])
    opencv_command = (
        [
            str(cpp_binary),
            "--input",
            str(args.input),
            "--rgb-input",
            str(canonical_rgb),
            "--luma-input",
            str(canonical_luma),
            "--csv-out",
            str(opencv_csv),
            "--expected-cells",
            str(expected_cells_csv),
            *common,
            *filters,
        ]
        if reuse_evidence is None
        else None
    )
    measurement_env = env.copy()
    measurement_env.update({"RAYON_NUM_THREADS": "1", "OMP_NUM_THREADS": "1"})
    run(pinned(rust_command, args.cpu_affinity), env=measurement_env)
    eidos_metadata = validate_runner_manifest(eidos_csv)
    eidos_rows = read_raw(eidos_csv)
    expected_cells = read_expected_cells(expected_cells_csv)
    expected_cell_count = len(expected_cells)
    expected_cell_sha256 = sha256(expected_cells_csv)
    if eidos_metadata.get("selected_expected_cell_count") != str(expected_cell_count):
        raise SystemExit(
            f"selected expected-cell count mismatch in {eidos_csv}: "
            f"{eidos_metadata.get('selected_expected_cell_count')!r} != {expected_cell_count}"
        )
    if eidos_metadata.get("exact_expected_cell_set_validated") != "true":
        raise SystemExit(f"runner did not validate the exact expected-cell set: {eidos_csv}")
    if eidos_metadata.get("selected_expected_cells_sha256") != expected_cell_sha256:
        raise SystemExit(
            "Rust expected-cell manifest hash mismatch: "
            f"metadata={eidos_metadata.get('selected_expected_cells_sha256')!r}, "
            f"artifact={expected_cell_sha256}"
        )
    if eidos_metadata.get("result_rows") != str(len(eidos_rows)):
        raise SystemExit(
            "Rust result-row count mismatch: "
            f"{eidos_metadata.get('result_rows')!r} != {len(eidos_rows)}"
        )
    expected_route_rows = expected_cell_count if args.route_sidecar else 0
    if eidos_metadata.get("route_sidecar_enabled") != str(args.route_sidecar).lower():
        raise SystemExit(
            "Rust route-sidecar enablement mismatch: "
            f"{eidos_metadata.get('route_sidecar_enabled')!r}"
        )
    if eidos_metadata.get("route_sidecar_rows") != str(expected_route_rows):
        raise SystemExit(
            "Rust route-sidecar row count mismatch: "
            f"{eidos_metadata.get('route_sidecar_rows')!r} != {expected_route_rows}"
        )
    if args.route_sidecar and not route_sidecar_csv.is_file():
        raise SystemExit(f"Rust route sidecar was not written: {route_sidecar_csv}")

    reuse_selection: str | None = None
    if reuse_evidence is None:
        assert opencv_command is not None
        run(pinned(opencv_command, args.cpu_affinity), env=measurement_env)
        opencv_metadata = validate_runner_manifest(opencv_csv)
        opencv_rows = read_raw(opencv_csv)
        if opencv_metadata.get("selected_expected_cell_count") != str(expected_cell_count):
            raise SystemExit(
                f"selected expected-cell count mismatch in {opencv_csv}: "
                f"{opencv_metadata.get('selected_expected_cell_count')!r} != "
                f"{expected_cell_count}"
            )
        if opencv_metadata.get("exact_expected_cell_set_validated") != "true":
            raise SystemExit(f"runner did not validate the exact expected-cell set: {opencv_csv}")
        if opencv_metadata.get("executed_matrix_cell_count") != str(expected_cell_count):
            raise SystemExit(
                "OpenCV executed-cell count mismatch: "
                f"{opencv_metadata.get('executed_matrix_cell_count')!r} != "
                f"{expected_cell_count}"
            )
    else:
        validate_reused_canonical_inputs(reuse_evidence, canonical_rgb, canonical_luma)
        opencv_rows, reuse_selection = select_reused_opencv_rows(
            reuse_evidence, expected_cells
        )
        opencv_metadata = reuse_evidence.opencv_metadata

    normalized_semantic_cells = normalize_opencv_comparison_semantics(
        eidos_rows, opencv_rows, args.eidos_implementation
    )
    if reuse_evidence is None:
        opencv_metadata = dict(opencv_metadata)
        opencv_metadata.update(
            {
                "comparison_semantics_origin": "eidos-scalar comparison contract",
                "semantic_declarations_normalized_cells": str(
                    normalized_semantic_cells
                ),
            }
        )
        write_runner_samples(opencv_csv, opencv_metadata, opencv_rows)
    else:
        assert reuse_selection is not None
        write_reused_opencv_samples(
            opencv_csv,
            reuse_evidence,
            opencv_rows,
            selection=reuse_selection,
            selected_cell_count=expected_cell_count,
            selected_expected_sha256=expected_cell_sha256,
            normalized_semantic_cells=normalized_semantic_cells,
        )

    for key in (
        "motion_mask_predicate",
        "motion_mask_active_pixels",
        "motion_mask_fnv1a64",
        "motion_highlighter_alpha",
        "motion_background_config",
        "motion_background_reset",
        "motion_background_checksum",
    ):
        if not eidos_metadata.get(key) or eidos_metadata[key] != opencv_metadata.get(key):
            raise SystemExit(
                f"runner motion-fixture provenance mismatch for {key}: "
                f"eidos={eidos_metadata.get(key)!r}, opencv={opencv_metadata.get(key)!r}"
            )
    validate_exact_cell_sets(
        expected_cells, eidos_rows, opencv_rows, args.samples, args.eidos_implementation
    )
    cells = summarize_cells(eidos_rows, opencv_rows, args.samples, args.eidos_implementation)
    if not (args.categories or args.operations or args.formats):
        actual_categories = Counter(key[0] for key in expected_cells)
        if actual_categories != Counter(EXPECTED_FULL_CATEGORY_CELLS):
            raise SystemExit(
                "full matrix category cardinality mismatch: "
                f"actual={dict(sorted(actual_categories.items()))}, "
                f"expected={EXPECTED_FULL_CATEGORY_CELLS}"
            )
        actual_variants = len({(key[0], key[1]) for key in expected_cells})
        if actual_variants != EXPECTED_FULL_NAMED_OPERATION_VARIANTS:
            raise SystemExit(
                "full matrix named-operation cardinality mismatch: "
                f"actual={actual_variants}, expected={EXPECTED_FULL_NAMED_OPERATION_VARIANTS}"
            )
    unexpected = [cell for cell in cells if cell["equivalence_status"] == "unexpected_checksum_mismatch"]
    if unexpected:
        raise SystemExit(f"unexpected checksum mismatches: {len(unexpected)} (see raw CSVs)")

    heap_pass: HeapPass | None = None
    if args.heap:
        heap_pass = run_heap_pass(
            args,
            output,
            rust_binary=rust_binary,
            cpp_binary=cpp_binary,
            canonical_rgb=canonical_rgb,
            canonical_luma=canonical_luma,
            expected_cells_csv=expected_cells_csv,
            filters=filters,
            measurement_env=measurement_env,
            eidos_rows=eidos_rows,
            opencv_rows=opencv_rows,
        )
        attach_heap_columns(cells, heap_pass.eidos, heap_pass.opencv)

    combined = output / "combined_samples.csv"
    write_csv(combined, RAW_FIELDS, [*eidos_rows, *opencv_rows], ignore_extra=True)
    cell_fields = list(cells[0]) if cells else []
    write_csv(output / "cell_summary.csv", cell_fields, cells)
    aggregates = aggregate(cells)
    aggregate_fields = list(aggregates[0]) if aggregates else []
    heap_rows = heap_aggregate(cells) if heap_pass is not None else []
    if heap_rows:
        aggregate_fields += [field for field in HEAP_AGGREGATE_FIELDS if field not in aggregate_fields]
    write_csv(output / "aggregate_summary.csv", aggregate_fields, [*aggregates, *heap_rows])
    write_report(
        output / "benchmark_report.md",
        cells,
        aggregates,
        args.smoke,
        args.rust_target_cpu,
        reuse_selection,
        reuse_evidence.source_cell_count if reuse_evidence is not None else None,
        heap_report_lines(heap_rows, heap_pass.warmup) if heap_pass is not None else None,
        eidos_profile_label(args.eidos_features),
        report_eidos_label(args.eidos_implementation),
    )

    git_commit = run(["git", "rev-parse", "HEAD"], capture=True)
    git_dirty = bool(run(["git", "status", "--porcelain"], capture=True))
    cxx_version = (
        run([args.cxx, "--version"], capture=True).splitlines()[0]
        if reuse_evidence is None
        else reuse_evidence.provenance["cxx"]
    )
    rustc_version = run(["rustc", "-Vv"], capture=True).replace("\n", ";")
    reference_provenance = args.opencv_install / "eidos-reference-provenance.txt"
    compile_cpp_provenance = (
        shlex.join(compile_cpp)
        if compile_cpp is not None
        else "not_run; exact retained OpenCV runner binary reused"
    )
    run_opencv_provenance = (
        shlex.join(pinned(opencv_command, args.cpu_affinity))
        if opencv_command is not None
        else "not_run; canonical OpenCV samples reused"
    )
    provenance_lines = [
        "format=eidos-myra-opencv5-matrix-provenance-v2",
        f"csv_schema_version={CSV_SCHEMA_VERSION}",
        f"reference_kind_vocabulary={REFERENCE_KIND_VOCABULARY}",
        f"smoke={str(args.smoke).lower()}",
        f"input={args.input}",
        f"input_sha256={sha256(args.input)}",
        f"output_dir={output}",
        f"samples={args.samples}",
        f"warmup={args.warmup}",
        f"min_sample_ms={args.min_sample_ms}",
        f"max_batch={args.max_batch}",
        f"in_place_reset_bank_capacity={IN_PLACE_RESET_BANK_CAPACITY}",
        f"in_place_batch_timing={IN_PLACE_BATCH_TIMING}",
        f"in_place_checksum={IN_PLACE_CHECKSUM}",
        f"cpu_affinity={args.cpu_affinity or 'unset'}",
        f"eidos_profile={eidos_profile_label(args.eidos_features)}",
        f"rust_target_cpu={args.rust_target_cpu}",
        f"rustflags={rust_build_env.get('RUSTFLAGS') or 'unset'}",
        "cargo_encoded_rustflags="
        + (
            rust_build_env["CARGO_ENCODED_RUSTFLAGS"].replace("\x1f", "<unit-separator>")
            if rust_build_env.get("CARGO_ENCODED_RUSTFLAGS")
            else "unset"
        ),
        "opencv_version=5.0.0",
        "opencv_threads=1",
        "opencv_optimized=true",
        "opencv_opencl=false",
        "opencv_with_ipp=true",
        "opencv_ipp_version=2026.0.0",
        f"opencv_measurement_mode={'fresh' if reuse_evidence is None else 'reused'}",
        f"opencv_execution_intent={opencv_execution_intent(args)}",
        f"opencv_install={args.opencv_install if reuse_evidence is None else 'not_required_for_reuse'}",
        f"opencv_pkgconfig={pc_dir if pc_dir is not None else 'not_required_for_reuse'}",
        f"cargo_target_dir={args.cargo_target_dir}",
        f"categories={args.categories or 'all'}",
        f"operations={args.operations or 'all'}",
        f"formats={args.formats or 'all'}",
        f"route_sidecar={str(args.route_sidecar).lower()}",
        (
            f"route_sidecar_path={route_sidecar_csv}"
            if args.route_sidecar
            else "route_sidecar_path=not_requested"
        ),
        f"matrix_cells={len(cells)}",
        f"matrix_named_operation_variants={len({(str(cell['category']), str(cell['operation'])) for cell in cells})}",
        f"expected_cell_manifest={expected_cells_csv}",
        f"expected_cell_manifest_sha256={expected_cell_sha256}",
        f"expected_cell_manifest_cells={expected_cell_count}",
        "exact_expected_cell_set_validated=true",
        f"output_checksum_match_cells={sum(cell['output_checksum_match'] == 'true' for cell in cells)}",
        f"exact_checksum_cells={sum(cell['output_checksum_match'] == 'true' for cell in cells)}",
        "exact_checksum_cells_definition=compatibility_alias_for_output_checksum_match_cells",
        f"exact_semantic_cells={sum(cell['equivalence_status'] == 'exact_checksum' for cell in cells)}",
        f"conversion_semantics_differ_cells={sum(cell['equivalence_status'] == 'conversion_semantics_differ' for cell in cells)}",
        f"algorithm_semantics_differ_cells={sum(cell['equivalence_status'] == 'algorithm_semantics_differ' for cell in cells)}",
        f"conversion_and_algorithm_semantics_differ_cells={sum(cell['equivalence_status'] == 'conversion_and_algorithm_semantics_differ' for cell in cells)}",
        f"git_commit={git_commit}",
        f"git_dirty={str(git_dirty).lower()}",
        f"rustc={rustc_version}",
        f"cxx={cxx_version}",
        f"cxx_invoked={str(reuse_evidence is None).lower()}",
        f"uname={platform.uname()}",
        f"eidos_runner_source_sha256={sha256(rust_runner_source)}",
        f"cell_manifest_source_sha256={sha256(cell_manifest_source)}",
        f"opencv_runner_source_sha256={sha256(opencv_runner_source)}",
        f"orchestrator_source_sha256={sha256(orchestrator_source)}",
        f"eidos_runner_binary_sha256={sha256(rust_binary)}",
        f"opencv_runner_binary_sha256={sha256(cpp_binary)}",
        f"compile_cpp={compile_cpp_provenance}",
        f"build_rust={shlex.join(build_rust)}",
        f"run_eidos={shlex.join(pinned(rust_command, args.cpu_affinity))}",
        f"run_opencv={run_opencv_provenance}",
    ]
    if heap_pass is not None:
        provenance_lines += heap_pass.provenance_lines()
    if reuse_evidence is not None:
        provenance_lines += [
            f"opencv_reuse_source={reuse_evidence.root}",
            f"opencv_reuse_selection={reuse_selection}",
            "opencv_reuse_validation=passed",
            f"opencv_reuse_source_cells={reuse_evidence.source_cell_count}",
            f"opencv_reuse_selected_cells={expected_cell_count}",
            f"opencv_reuse_selected_rows={len(opencv_rows)}",
            f"opencv_reuse_manifest_trust_anchor_sha256={args.reuse_opencv_manifest_sha256}",
            f"opencv_reuse_source_artifacts_sha256={reuse_evidence.artifact_manifest_sha256}",
            f"opencv_reuse_source_provenance_sha256={reuse_evidence.artifact_hashes['provenance.txt']}",
            f"opencv_reuse_source_samples_sha256={reuse_evidence.artifact_hashes['opencv_samples.csv']}",
            f"opencv_reuse_source_expected_cells_sha256={reuse_evidence.artifact_hashes['expected_cells.csv']}",
            f"opencv_reuse_source_canonical_rgb_sha256={reuse_evidence.artifact_hashes['canonical_rgb.ppm']}",
            f"opencv_reuse_source_canonical_luma_sha256={reuse_evidence.artifact_hashes['canonical_luma.pgm']}",
            f"opencv_reuse_source_binary_sha256={reuse_evidence.artifact_hashes['bin/myra_ops_opencv5_matrix']}",
        ]
        provenance_lines += ["", "[opencv_reference]"]
        provenance_lines += [
            f"{key}={value}"
            for key, value in reuse_evidence.reference_provenance.items()
        ]
    elif reference_provenance.is_file():
        provenance_lines += ["", "[opencv_reference]", reference_provenance.read_text().rstrip()]
    provenance_lines += ["", "[opencv_runtime]", *[
        line for line in opencv_csv.read_text().splitlines() if line.startswith("#")
    ]]
    (output / "provenance.txt").write_text("\n".join(provenance_lines) + "\n")

    artifact_names = [
        "eidos_samples.csv",
        "opencv_samples.csv",
        "combined_samples.csv",
        "cell_summary.csv",
        "aggregate_summary.csv",
        "benchmark_report.md",
        "provenance.txt",
        "canonical_rgb.ppm",
        "canonical_luma.pgm",
        "expected_cells.csv",
        "bin/myra_ops_matrix",
        "bin/myra_ops_opencv5_matrix",
    ]
    if args.route_sidecar:
        artifact_names.append("route_sidecar.csv")
    if heap_pass is not None:
        artifact_names += [
            "eidos_heap_samples.csv",
            "opencv_heap_samples.csv",
            "bin/libheap_counter.so",
        ]
    if reuse_evidence is not None:
        artifact_names += [
            "reuse/source-opencv_samples.csv",
            "reuse/source_expected_cells.csv",
            "reuse/source_provenance.txt",
            "reuse/source_artifacts.sha256",
        ]
    (output / "artifacts.sha256").write_text(
        "".join(f"{sha256(output / name)}  {name}\n" for name in artifact_names)
    )
    print(f"Report: {output / 'benchmark_report.md'}")
    print(f"Cells:  {output / 'cell_summary.csv'}")
    print(f"Raw:    {combined}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
