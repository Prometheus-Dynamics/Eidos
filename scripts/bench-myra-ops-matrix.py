#!/usr/bin/env python3
"""Run the desktop Eidos backend matrix against one frozen OpenCV 5 corpus.

The canonical scalar orchestrator validates and subsets the retained OpenCV
evidence once. Every Eidos profile then runs the same `myra_ops_matrix` binary
shape and exact selected-cell manifest. This driver has no fresh-OpenCV mode.
"""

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


ROOT = pathlib.Path(__file__).resolve().parents[1]
CANONICAL_SCALAR_DRIVER = ROOT / "scripts/bench-myra-opencv5-matrix.py"
MATRIX_RUNNER_SOURCE = ROOT / "crates/benches/src/bin/myra_ops_matrix.rs"
DEFAULT_PROFILES = (
    "scalar,rayon,simd,simd+rayon,x86,x86+rayon,x86+simd,x86+simd+rayon"
)
NEON_PROFILES = ("neon", "neon+rayon", "simd+neon", "simd+neon+rayon")
FEATURE_ORDER = ("x86", "simd", "neon", "rayon")
KNOWN_FEATURES = frozenset(FEATURE_ORDER)
EXPECTED_FULL_NAMED_OPERATION_VARIANTS = 127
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
EXPECTED_CELL_FIELDS = (
    "category",
    "benchmark_operation",
    "input_format",
    "output_format",
)
CELL_FIELDS = ("category", "operation", "input_format", "output_format")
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


def bench_output_root() -> pathlib.Path:
    configured = os.environ.get("EIDOS_BENCH_OUTPUT_ROOT") or "/tmp"
    return pathlib.Path(configured).expanduser().resolve()


def is_sha256(value: str) -> bool:
    return len(value) == 64 and all(character in "0123456789abcdef" for character in value)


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


def parse_args() -> argparse.Namespace:
    stamp = dt.datetime.now(dt.timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    parser = argparse.ArgumentParser(
        description=(
            "Run the 127-variant/1,458-cell desktop backend matrix while reusing "
            "one independently pinned OpenCV 5 evidence corpus"
        )
    )
    parser.add_argument("--input", type=pathlib.Path, default=ROOT / "Myra.jpg")
    parser.add_argument(
        "--output-dir",
        type=pathlib.Path,
        default=(
            bench_output_root()
            / "eidos-bench"
            / "myra-ops-matrix"
            / f"{stamp}-desktop"
        ),
    )
    parser.add_argument(
        "--reuse-opencv-from",
        type=pathlib.Path,
        required=True,
        help="validated canonical OpenCV 5 matrix evidence directory",
    )
    parser.add_argument(
        "--reuse-opencv-manifest-sha256",
        required=True,
        help="independent SHA-256 trust anchor for the frozen artifacts.sha256",
    )
    parser.add_argument("--profiles", default=DEFAULT_PROFILES)
    parser.add_argument("--include-neon", action="store_true")
    parser.add_argument("--rayon-threads", type=positive_int, default=4)
    parser.add_argument("--samples", type=positive_int, default=20)
    parser.add_argument("--warmup", type=nonnegative_int, default=3)
    parser.add_argument("--min-sample-ms", type=positive_float, default=100.0)
    parser.add_argument("--max-batch", type=positive_int, default=1_048_576)
    parser.add_argument("--categories")
    parser.add_argument("--operations")
    parser.add_argument("--formats")
    parser.add_argument(
        "--route-sidecar",
        action="store_true",
        help=(
            "capture strict route telemetry for every profile; all selected "
            "cells must already be present in the typed route registry"
        ),
    )
    parser.add_argument(
        "--rust-target-cpu",
        choices=("default", "native"),
        default="default",
    )
    parser.add_argument(
        "--cargo-target-root",
        type=pathlib.Path,
        help="isolated per-profile Cargo target root (default: OUTPUT/build)",
    )
    parser.add_argument(
        "--keep-build-dirs",
        action="store_true",
        help="retain per-profile Cargo target directories after copying binaries",
    )
    parser.add_argument(
        "--cpu-affinity",
        "--cpu",
        dest="cpu_affinity",
        help="Linux taskset CPU list used for every Eidos profile",
    )
    parser.add_argument(
        "--smoke",
        action="store_true",
        help="coverage-only samples=1/warmup=0/batch=1 run; not performance evidence",
    )
    args = parser.parse_args()
    if not is_sha256(args.reuse_opencv_manifest_sha256):
        parser.error(
            "--reuse-opencv-manifest-sha256 must be a 64-character lowercase SHA-256"
        )
    if args.smoke:
        args.samples = 1
        args.warmup = 0
        args.min_sample_ms = 0.001
        args.max_batch = 1
    args.input = args.input.resolve()
    args.output_dir = args.output_dir.resolve()
    args.reuse_opencv_from = args.reuse_opencv_from.resolve()
    if args.cargo_target_root is None:
        args.cargo_target_root = args.output_dir / "build"
    else:
        args.cargo_target_root = args.cargo_target_root.resolve()
    source = args.reuse_opencv_from
    output = args.output_dir
    if source == output or source in output.parents or output in source.parents:
        parser.error("--output-dir and --reuse-opencv-from must be separate trees")
    return args


def profile_features(profile: str) -> set[str]:
    if profile == "scalar":
        return set()
    return {part for part in profile.split("+") if part}


def canonical_profile_name(features: set[str]) -> str:
    return "+".join(feature for feature in FEATURE_ORDER if feature in features)


def parse_profiles(raw: str, include_neon: bool) -> list[str]:
    profiles = [part.strip() for part in raw.split(",") if part.strip()]
    if include_neon:
        profiles.extend(profile for profile in NEON_PROFILES if profile not in profiles)
    if not profiles:
        raise ValueError("--profiles must contain at least one profile")
    if len(set(profiles)) != len(profiles):
        raise ValueError("--profiles contains a duplicate profile")
    profiles = ["scalar", *(profile for profile in profiles if profile != "scalar")]
    for profile in profiles:
        features = profile_features(profile)
        unknown = features - KNOWN_FEATURES
        if unknown:
            raise ValueError(
                f"unknown feature(s) in {profile!r}: {','.join(sorted(unknown))}"
            )
        canonical = "scalar" if not features else canonical_profile_name(features)
        if profile != canonical:
            raise ValueError(
                f"noncanonical profile {profile!r}; use {canonical!r} "
                "(feature order: x86,simd,neon,rayon)"
            )
    return profiles


def profile_feature_csv(profile: str) -> str:
    features = profile_features(profile)
    return ",".join(feature for feature in FEATURE_ORDER if feature in features)


def profile_threads(profile: str, rayon_threads: int) -> int:
    return rayon_threads if "rayon" in profile_features(profile) else 1


def run(
    command: list[str],
    *,
    env: dict[str, str] | None = None,
    capture: bool = False,
) -> str:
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


def pinned(command: list[str], cpu_affinity: str | None) -> list[str]:
    if cpu_affinity is None:
        return command
    if platform.system() != "Linux" or shutil.which("taskset") is None:
        raise RuntimeError("--cpu-affinity requires Linux taskset")
    return ["taskset", "-c", cpu_affinity, *command]


def sha256(path: pathlib.Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def source_manifest() -> tuple[str, list[tuple[str, str]]]:
    candidates: set[pathlib.Path] = set()
    for name in ("Cargo.toml", "Cargo.lock", "rust-toolchain", "rust-toolchain.toml"):
        path = ROOT / name
        if path.is_file():
            candidates.add(path)
    cargo_config = ROOT / ".cargo"
    if cargo_config.is_dir():
        candidates.update(path for path in cargo_config.rglob("*") if path.is_file())
    for pattern in ("*.rs", "Cargo.toml", "build.rs"):
        candidates.update(path for path in (ROOT / "crates").rglob(pattern) if path.is_file())
    for pattern in ("*.py", "*.sh"):
        candidates.update(path for path in (ROOT / "scripts").glob(pattern) if path.is_file())
    candidates.add(MATRIX_RUNNER_SOURCE)
    candidates.add(CANONICAL_SCALAR_DRIVER)
    candidates.add(pathlib.Path(__file__).resolve())

    aggregate = hashlib.sha256()
    entries = []
    for path in sorted(candidates):
        relative = path.relative_to(ROOT).as_posix()
        digest = sha256(path)
        entries.append((digest, relative))
        aggregate.update(relative.encode())
        aggregate.update(b"\0")
        aggregate.update(digest.encode())
        aggregate.update(b"\n")
    return aggregate.hexdigest(), entries


def read_csv(path: pathlib.Path, fields: tuple[str, ...]) -> list[dict[str, str]]:
    with path.open(newline="", encoding="utf-8") as source:
        lines = (line for line in source if line.strip() and not line.startswith("#"))
        reader = csv.DictReader(lines)
        if tuple(reader.fieldnames or ()) != fields:
            raise RuntimeError(f"unexpected CSV schema in {path}: {reader.fieldnames}")
        return list(reader)


def read_runner_samples(path: pathlib.Path) -> list[dict[str, str]]:
    rows = read_csv(path, RUNNER_FIELDS)
    for row in rows:
        populated = [field for field in HEAP_FIELDS if row[field] != ""]
        if populated:
            raise RuntimeError(f"timing CSV {path} carries heap measurements: {populated}")
    return [{field: row[field] for field in RAW_FIELDS} for row in rows]


def read_metadata(path: pathlib.Path) -> dict[str, str]:
    metadata: dict[str, str] = {}
    for line_number, line in enumerate(path.read_text().splitlines(), 1):
        if line.startswith("#") and "=" in line:
            key, value = line[1:].strip().split("=", 1)
            if not key or key in metadata:
                raise RuntimeError(
                    f"empty or duplicate metadata key at {path}:{line_number}"
                )
            metadata[key] = value
    return metadata


def expected_cell_key(row: dict[str, str]) -> tuple[str, str, str, str]:
    return (
        row["category"],
        row["benchmark_operation"],
        row["input_format"],
        row["output_format"],
    )


def raw_cell_key(row: dict[str, str]) -> tuple[str, str, str, str]:
    return tuple(row[field] for field in CELL_FIELDS)  # type: ignore[return-value]


def read_expected_cells(
    path: pathlib.Path,
) -> tuple[list[dict[str, str]], set[tuple[str, str, str, str]]]:
    rows = read_csv(path, EXPECTED_CELL_FIELDS)
    keys = {expected_cell_key(row) for row in rows}
    if len(keys) != len(rows) or any(not value for key in keys for value in key):
        raise RuntimeError(f"invalid or duplicate expected cells in {path}")
    return rows, keys


def validate_expected_manifest(
    rows: list[dict[str, str]],
    keys: set[tuple[str, str, str, str]],
    *,
    full_matrix: bool,
) -> None:
    if not full_matrix:
        return
    categories = Counter(row["category"] for row in rows)
    variants = {(row["category"], row["benchmark_operation"]) for row in rows}
    if len(rows) != EXPECTED_FULL_CELLS or len(keys) != EXPECTED_FULL_CELLS:
        raise RuntimeError(
            f"full matrix has {len(keys)} cells; expected {EXPECTED_FULL_CELLS}"
        )
    if len(variants) != EXPECTED_FULL_NAMED_OPERATION_VARIANTS:
        raise RuntimeError(
            f"full matrix has {len(variants)} configured variants; "
            f"expected {EXPECTED_FULL_NAMED_OPERATION_VARIANTS}"
        )
    if categories != Counter(EXPECTED_FULL_CATEGORY_CELLS):
        raise RuntimeError(
            f"full matrix category counts differ: {dict(sorted(categories.items()))}"
        )


def validate_profile_rows(
    path: pathlib.Path,
    rows: list[dict[str, str]],
    expected: set[tuple[str, str, str, str]],
    profile: str,
    samples: int,
) -> None:
    implementation = f"eidos-{profile}"
    if {row["implementation"] for row in rows} != {implementation}:
        raise RuntimeError(f"{path} does not identify exactly {implementation}")
    grouped: dict[tuple[str, str, str, str], list[dict[str, str]]] = defaultdict(list)
    for row in rows:
        grouped[raw_cell_key(row)].append(row)
    if set(grouped) != expected:
        missing = sorted(expected - set(grouped))
        unexpected = sorted(set(grouped) - expected)
        raise RuntimeError(
            f"{path} cell drift: missing={missing[:8]}, unexpected={unexpected[:8]}"
        )
    sample_set = set(range(samples))
    for key, cell_rows in grouped.items():
        indices = [row["sample"] for row in cell_rows]
        if (
            len(cell_rows) != samples
            or any(not value.isdecimal() for value in indices)
            or {int(value) for value in indices} != sample_set
            or len(indices) != len(set(indices))
        ):
            raise RuntimeError(f"{path} invalid sample cardinality for {key}")


def validate_runner_metadata(
    path: pathlib.Path,
    expected_path: pathlib.Path,
    expected_count: int,
    profile: str,
    rows: int,
    route_sidecar: bool,
) -> None:
    metadata = read_metadata(path)
    required = {
        "format": "eidos-myra-opencv5-matrix-v2",
        "csv_schema_version": "3",
        "heap_counter": "absent",
        "implementation": f"eidos-{profile}",
        "runner": "crates/benches/src/bin/myra_ops_matrix.rs",
        "full_matrix_named_operation_variants": str(
            EXPECTED_FULL_NAMED_OPERATION_VARIANTS
        ),
        "full_matrix_cell_count": str(EXPECTED_FULL_CELLS),
        "selected_expected_cell_count": str(expected_count),
        "selected_expected_cells_sha256": sha256(expected_path),
        "exact_expected_cell_set_validated": "true",
        "route_sidecar_enabled": str(route_sidecar).lower(),
        "route_sidecar_rows": str(expected_count if route_sidecar else 0),
        "route_telemetry_timed": "false",
        "result_rows": str(rows),
    }
    for key, expected in required.items():
        if metadata.get(key) != expected:
            raise RuntimeError(
                f"runner metadata mismatch in {path}: "
                f"{key}={metadata.get(key)!r}, expected={expected!r}"
            )


def rust_build_environment(target: pathlib.Path, rust_target_cpu: str) -> dict[str, str]:
    env = os.environ.copy()
    if env.get("RUSTFLAGS") or env.get("CARGO_ENCODED_RUSTFLAGS"):
        raise RuntimeError(
            "RUSTFLAGS and CARGO_ENCODED_RUSTFLAGS must be unset; "
            "use --rust-target-cpu"
        )
    env["CARGO_TARGET_DIR"] = str(target)
    if rust_target_cpu != "default":
        env["CARGO_ENCODED_RUSTFLAGS"] = f"-C\x1ftarget-cpu={rust_target_cpu}"
    return env


def filter_args(args: argparse.Namespace) -> list[str]:
    result: list[str] = []
    for flag, value in (
        ("--categories", args.categories),
        ("--operations", args.operations),
        ("--formats", args.formats),
    ):
        if value:
            result.extend([flag, value])
    return result


def common_runner_args(args: argparse.Namespace) -> list[str]:
    return [
        "--samples",
        str(args.samples),
        "--warmup",
        str(args.warmup),
        "--min-sample-ms",
        str(args.min_sample_ms),
        "--max-batch",
        str(args.max_batch),
        *filter_args(args),
    ]


def run_scalar_profile(args: argparse.Namespace, profile_dir: pathlib.Path) -> list[str]:
    command = [
        sys.executable,
        str(CANONICAL_SCALAR_DRIVER),
        "--input",
        str(args.input),
        "--output-dir",
        str(profile_dir),
        "--reuse-opencv-from",
        str(args.reuse_opencv_from),
        "--reuse-opencv-manifest-sha256",
        args.reuse_opencv_manifest_sha256,
        "--cargo-target-dir",
        str(args.cargo_target_root / "scalar"),
        "--rust-target-cpu",
        args.rust_target_cpu,
        *common_runner_args(args),
    ]
    if args.cpu_affinity:
        command.extend(["--cpu-affinity", args.cpu_affinity])
    if args.route_sidecar:
        command.append("--route-sidecar")
    if args.smoke:
        command.append("--smoke")
    run(command)
    return command


def feature_build_command(profile: str) -> list[str]:
    command = [
        "cargo",
        "build",
        "--release",
        "--no-default-features",
        "-p",
        "eidos-benches",
        "--bin",
        "myra_ops_matrix",
    ]
    feature_csv = profile_feature_csv(profile)
    if feature_csv:
        command.extend(["--features", feature_csv])
    return command


def run_feature_profile(
    args: argparse.Namespace,
    profile: str,
    profile_dir: pathlib.Path,
    binary_dir: pathlib.Path,
) -> tuple[list[str], list[str], pathlib.Path]:
    profile_dir.mkdir(parents=True)
    target = args.cargo_target_root / profile
    env = rust_build_environment(target, args.rust_target_cpu)
    build = feature_build_command(profile)
    run(build, env=env)
    built = target / "release/myra_ops_matrix"
    if not built.is_file():
        raise RuntimeError(f"built matrix runner is missing: {built}")
    retained = binary_dir / f"myra_ops_matrix-{profile}"
    shutil.copy2(built, retained)

    samples = profile_dir / "eidos_samples.csv"
    expected = profile_dir / "expected_cells.csv"
    route = profile_dir / "route_sidecar.csv"
    command = [
        str(retained),
        "--input",
        str(args.input),
        "--csv-out",
        str(samples),
        "--expected-cells-out",
        str(expected),
        *common_runner_args(args),
    ]
    if args.route_sidecar:
        command.extend(["--route-sidecar-out", str(route)])
    measurement_env = os.environ.copy()
    measurement_env.update(
        {
            "RAYON_NUM_THREADS": str(profile_threads(profile, args.rayon_threads)),
            "OMP_NUM_THREADS": "1",
        }
    )
    run(pinned(command, args.cpu_affinity), env=measurement_env)
    return build, command, retained


def read_route_sidecar(
    path: pathlib.Path,
    profile: str,
    expected: set[tuple[str, str, str, str]],
) -> list[dict[str, str]]:
    rows = read_csv(path, ROUTE_SIDECAR_FIELDS)
    keys = {
        (
            row["category"],
            row["configured_variant"],
            row["input_format"],
            row["output_format"],
        )
        for row in rows
    }
    if keys != expected or len(rows) != len(keys):
        raise RuntimeError(f"route sidecar cell drift or duplicates in {path}")
    for row in rows:
        if (
            row["compiled_profile"] != profile
            or row["capture_phase"] != "post-samples-metrics-snapshot"
            or row["capture_count"] != "1"
            or row["timed"] != "false"
            or row["coverage_evaluation"] != "not-evaluated"
        ):
            raise RuntimeError(f"invalid route-sidecar provenance row in {path}: {row}")
    return rows


def write_csv(
    path: pathlib.Path,
    fields: tuple[str, ...],
    rows: list[dict[str, str]],
) -> None:
    with path.open("w", newline="", encoding="utf-8") as destination:
        writer = csv.DictWriter(destination, fieldnames=fields)
        writer.writeheader()
        writer.writerows(rows)


def write_profile_cell_summary(
    path: pathlib.Path,
    rows: list[dict[str, str]],
) -> None:
    grouped: dict[
        tuple[str, str, str, str, str], list[dict[str, str]]
    ] = defaultdict(list)
    for row in rows:
        grouped[
            (
                row["matrix_profile"],
                row["category"],
                row["operation"],
                row["input_format"],
                row["output_format"],
            )
        ].append(row)
    medians = {
        key: statistics.median(float(row["ns_per_iter"]) for row in cell_rows)
        for key, cell_rows in grouped.items()
    }
    output = []
    for key, cell_rows in sorted(grouped.items()):
        profile, category, operation, input_format, output_format = key
        median_ns = medians[key]
        scalar = medians.get(
            ("scalar", category, operation, input_format, output_format)
        )
        opencv = medians.get(
            ("opencv-reference", category, operation, input_format, output_format)
        )
        output.append(
            {
                "profile": profile,
                "threads": cell_rows[0]["matrix_threads"],
                "category": category,
                "operation": operation,
                "input_format": input_format,
                "output_format": output_format,
                "samples": str(len(cell_rows)),
                "median_ns": f"{median_ns:.3f}",
                "speedup_vs_scalar": (
                    f"{scalar / median_ns:.9f}" if scalar is not None else ""
                ),
                "opencv_over_profile": (
                    f"{opencv / median_ns:.9f}" if opencv is not None else ""
                ),
                "checksum_cardinality": str(
                    len({row["checksum"] for row in cell_rows})
                ),
            }
        )
    fields = (
        "profile",
        "threads",
        "category",
        "operation",
        "input_format",
        "output_format",
        "samples",
        "median_ns",
        "speedup_vs_scalar",
        "opencv_over_profile",
        "checksum_cardinality",
    )
    write_csv(path, fields, output)


def main() -> int:
    args = parse_args()
    if not args.input.is_file():
        raise RuntimeError(f"input image does not exist: {args.input}")
    if not args.reuse_opencv_from.is_dir():
        raise RuntimeError(
            f"frozen OpenCV evidence directory does not exist: {args.reuse_opencv_from}"
        )
    profiles = parse_profiles(args.profiles, args.include_neon)
    args.output_dir.mkdir(parents=True, exist_ok=False)
    runs_dir = args.output_dir / "runs"
    binary_dir = args.output_dir / "bin"
    runs_dir.mkdir()
    binary_dir.mkdir()

    initial_source_sha256, source_entries = source_manifest()
    source_manifest_path = args.output_dir / "source_manifest.sha256"
    source_manifest_path.write_text(
        f"# aggregate_sha256={initial_source_sha256}\n"
        + "".join(f"{digest}  {name}\n" for digest, name in source_entries)
    )

    commands: list[tuple[str, str]] = []
    scalar_dir = runs_dir / "scalar"
    scalar_command = run_scalar_profile(args, scalar_dir)
    commands.append(("scalar", shlex.join(scalar_command)))
    current_source_sha256, _ = source_manifest()
    if current_source_sha256 != initial_source_sha256:
        raise RuntimeError("workspace source changed during the scalar profile")

    scalar_expected_path = scalar_dir / "expected_cells.csv"
    expected_rows, expected = read_expected_cells(scalar_expected_path)
    full_matrix = not (args.categories or args.operations or args.formats)
    validate_expected_manifest(expected_rows, expected, full_matrix=full_matrix)
    scalar_rows = read_runner_samples(scalar_dir / "eidos_samples.csv")
    validate_profile_rows(
        scalar_dir / "eidos_samples.csv",
        scalar_rows,
        expected,
        "scalar",
        args.samples,
    )
    validate_runner_metadata(
        scalar_dir / "eidos_samples.csv",
        scalar_expected_path,
        len(expected),
        "scalar",
        len(scalar_rows),
        args.route_sidecar,
    )

    profile_rows: dict[str, list[dict[str, str]]] = {"scalar": scalar_rows}
    retained_binaries = [scalar_dir / "bin/myra_ops_matrix"]
    route_rows: list[dict[str, str]] = []
    if args.route_sidecar:
        route_rows.extend(
            read_route_sidecar(scalar_dir / "route_sidecar.csv", "scalar", expected)
        )

    for profile in profiles[1:]:
        profile_dir = runs_dir / profile
        build, command, retained = run_feature_profile(
            args, profile, profile_dir, binary_dir
        )
        commands.append((f"build.{profile}", shlex.join(build)))
        commands.append((f"run.{profile}", shlex.join(command)))
        current_source_sha256, _ = source_manifest()
        if current_source_sha256 != initial_source_sha256:
            raise RuntimeError(f"workspace source changed during profile {profile}")
        expected_path = profile_dir / "expected_cells.csv"
        if expected_path.read_bytes() != scalar_expected_path.read_bytes():
            raise RuntimeError(f"profile {profile} emitted a different cell manifest")
        rows = read_runner_samples(profile_dir / "eidos_samples.csv")
        validate_profile_rows(
            profile_dir / "eidos_samples.csv",
            rows,
            expected,
            profile,
            args.samples,
        )
        validate_runner_metadata(
            profile_dir / "eidos_samples.csv",
            expected_path,
            len(expected),
            profile,
            len(rows),
            args.route_sidecar,
        )
        profile_rows[profile] = rows
        retained_binaries.append(retained)
        if args.route_sidecar:
            route_rows.extend(
                read_route_sidecar(
                    profile_dir / "route_sidecar.csv", profile, expected
                )
            )

    opencv_rows = read_runner_samples(scalar_dir / "opencv_samples.csv")
    grouped_opencv = defaultdict(list)
    for row in opencv_rows:
        grouped_opencv[raw_cell_key(row)].append(row)
    if set(grouped_opencv) != expected:
        raise RuntimeError("frozen OpenCV selected-cell set differs from Eidos")

    matrix_rows: list[dict[str, str]] = []
    for profile in profiles:
        threads = str(profile_threads(profile, args.rayon_threads))
        matrix_rows.extend(
            {
                "matrix_profile": profile,
                "matrix_threads": threads,
                **row,
            }
            for row in profile_rows[profile]
        )
    matrix_rows.extend(
        {
            "matrix_profile": "opencv-reference",
            "matrix_threads": "1",
            **row,
        }
        for row in opencv_rows
    )
    matrix_fields = ("matrix_profile", "matrix_threads", *RAW_FIELDS)
    matrix_path = args.output_dir / "matrix_samples.csv"
    write_csv(matrix_path, matrix_fields, matrix_rows)
    summary_path = args.output_dir / "profile_cell_summary.csv"
    write_profile_cell_summary(summary_path, matrix_rows)
    route_path = args.output_dir / "route_sidecar.csv"
    if args.route_sidecar:
        write_csv(route_path, ROUTE_SIDECAR_FIELDS, route_rows)

    final_source_sha256, _ = source_manifest()
    if final_source_sha256 != initial_source_sha256:
        raise RuntimeError("workspace source changed before matrix seal")

    provenance = [
        "format=eidos-myra-desktop-backend-matrix-v2",
        f"generated_utc={dt.datetime.now(dt.timezone.utc).isoformat()}",
        "runner=crates/benches/src/bin/myra_ops_matrix.rs",
        "legacy_runner_invoked=false",
        "opencv_measurement_mode=reused",
        "opencv_execution_count=0",
        f"opencv_reuse_source={args.reuse_opencv_from}",
        (
            "opencv_reuse_manifest_trust_anchor_sha256="
            f"{args.reuse_opencv_manifest_sha256}"
        ),
        f"input={args.input}",
        f"input_sha256={sha256(args.input)}",
        f"profiles={','.join(profiles)}",
        f"rayon_threads={args.rayon_threads}",
        "non_rayon_threads=1",
        f"samples={args.samples}",
        f"warmup={args.warmup}",
        f"min_sample_ms={args.min_sample_ms}",
        f"max_batch={args.max_batch}",
        f"rust_target_cpu={args.rust_target_cpu}",
        f"cpu_affinity={args.cpu_affinity or 'unset'}",
        f"categories={args.categories or 'all'}",
        f"operations={args.operations or 'all'}",
        f"formats={args.formats or 'all'}",
        f"matrix_cells={len(expected)}",
        (
            "matrix_named_operation_variants="
            f"{len({(row['category'], row['benchmark_operation']) for row in expected_rows})}"
        ),
        f"full_matrix_cell_count={EXPECTED_FULL_CELLS}",
        (
            "full_matrix_named_operation_variants="
            f"{EXPECTED_FULL_NAMED_OPERATION_VARIANTS}"
        ),
        f"route_sidecar={str(args.route_sidecar).lower()}",
        (
            f"route_sidecar_rows={len(route_rows)}"
            if args.route_sidecar
            else "route_sidecar_rows=0"
        ),
        "route_sidecar_coverage_evaluation=not-evaluated",
        f"source_manifest_sha256={initial_source_sha256}",
        f"source_manifest={source_manifest_path}",
        f"python={sys.version.replace(chr(10), ' ')}",
        f"platform={platform.platform()}",
    ]
    provenance.extend(f"command.{label}={command}" for label, command in commands)
    provenance_path = args.output_dir / "provenance.txt"
    provenance_path.write_text("\n".join(provenance) + "\n")

    if not args.keep_build_dirs:
        for profile in profiles:
            target = args.cargo_target_root / profile
            if target.is_dir():
                shutil.rmtree(target)
        try:
            args.cargo_target_root.rmdir()
        except OSError:
            pass

    artifacts = [
        source_manifest_path,
        matrix_path,
        summary_path,
        provenance_path,
        scalar_expected_path,
        scalar_dir / "eidos_samples.csv",
        scalar_dir / "opencv_samples.csv",
        scalar_dir / "provenance.txt",
        scalar_dir / "artifacts.sha256",
        *retained_binaries,
    ]
    for profile in profiles[1:]:
        artifacts.extend(
            [
                runs_dir / profile / "eidos_samples.csv",
                runs_dir / profile / "expected_cells.csv",
            ]
        )
    if args.route_sidecar:
        artifacts.append(route_path)
        artifacts.extend(runs_dir / profile / "route_sidecar.csv" for profile in profiles)
    unique_artifacts = sorted(set(artifacts))
    artifact_manifest = args.output_dir / "artifacts.sha256"
    artifact_manifest.write_text(
        "".join(
            f"{sha256(path)}  {path.relative_to(args.output_dir).as_posix()}\n"
            for path in unique_artifacts
        )
    )
    print(f"Samples:    {matrix_path}")
    print(f"Summary:    {summary_path}")
    if args.route_sidecar:
        print(f"Routes:     {route_path}")
    print(f"Provenance: {provenance_path}")
    print(f"Artifacts:  {artifact_manifest}")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, RuntimeError, ValueError, subprocess.CalledProcessError) as error:
        print(f"error: {error}", file=sys.stderr)
        raise SystemExit(1) from error
