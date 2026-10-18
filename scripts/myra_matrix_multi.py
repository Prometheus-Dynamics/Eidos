"""Multi-size and multi-thread-mode Myra/OpenCV 5 matrix passes.

Shared by `bench-myra-opencv5-matrix.py` (host, `--sizes`/`--parallel-threads`)
and `bench-myra-opencv5-aarch64.py` (the aarch64 board board). One *pass* is one (thread mode,
input size) pair: both runners measure the same selected cells on the same
precomputed PPM/PGM input, then the pass is validated and summarized with the
single-size orchestrator's functions. Passes never share a process, so a
failing or memory-starved size cannot take the others down: a runner that
fails is retried one category at a time and the categories that still fail
are recorded in `skipped_cells.csv` with the reason.

Output layout (both platforms):

    inputs/sizes.csv, inputs/WxH.ppm|pgm      derived inputs (host only)
    passes/<thread_mode>/<WxH>/               per-pass runner CSVs and summaries
    cell_summary.csv                          every pass' cells, one row each
    aggregate_summary.csv                     every pass' aggregates
    skipped_cells.csv                         cells that could not run
    runs.csv                                  every runner process: status, peak RSS
    platform.json                             provenance consumed by benchmark-bundle.py
"""

from __future__ import annotations

import csv
import datetime as dt
import json
import math
import os
import pathlib
import platform
import re
import shlex
import shutil
import subprocess
import sys
from dataclasses import dataclass, field
from types import ModuleType
from typing import Protocol

ROOT = pathlib.Path(__file__).resolve().parents[1]
SIZE_TOKEN = re.compile(r"^(canonical|[1-9][0-9]*x[1-9][0-9]*)$")
SIZE_MANIFEST_FIELDS = ["label", "width", "height", "canonical", "rgb", "luma"]
PASS_PREFIX_FIELDS = [
    "platform",
    "thread_mode",
    "threads",
    "size_label",
    "canonical_size",
    "eidos_implementation",
]
BACKEND_FIELDS = ["eidos_backend", "eidos_backend_noted_pixels"]
SKIPPED_FIELDS = [
    *PASS_PREFIX_FIELDS[:5],
    "category",
    "operation",
    "input_format",
    "output_format",
    "side",
    "pass_kind",
    "reason",
]
RUN_FIELDS = [
    *PASS_PREFIX_FIELDS[:5],
    "side",
    "pass_kind",
    "scope",
    "returncode",
    "max_rss_kb",
    "wall_s",
    "reason",
]
BACKEND_SIDECAR_HEADER = [
    "category",
    "operation",
    "input_format",
    "output_format",
    "eidos_backend",
    "noted_output_pixels",
]
Cell = tuple[str, str, str, str]


def parse_size_tokens(raw: str) -> list[str]:
    tokens = [token.strip() for token in raw.split(",") if token.strip()]
    if not tokens:
        raise ValueError("--sizes is empty")
    for token in tokens:
        if not SIZE_TOKEN.match(token):
            raise ValueError(f"invalid size {token!r}: expected canonical or WIDTHxHEIGHT")
        if token != "canonical":
            width, height = (int(part) for part in token.split("x"))
            if width % 4 or height % 4:
                raise ValueError(f"size {token} must have sides divisible by four")
    if len(set(tokens)) != len(tokens):
        raise ValueError(f"duplicate size in {raw!r}")
    return tokens


@dataclass(frozen=True)
class SizeInput:
    width: int
    height: int
    canonical: bool
    rgb: pathlib.Path
    luma: pathlib.Path

    @property
    def label(self) -> str:
        return f"{self.width}x{self.height}"


def read_size_manifest(directory: pathlib.Path) -> list[SizeInput]:
    path = directory / "sizes.csv"
    with path.open(newline="") as source:
        reader = csv.DictReader(source)
        if reader.fieldnames != SIZE_MANIFEST_FIELDS:
            raise SystemExit(f"unexpected size manifest schema in {path}: {reader.fieldnames}")
        sizes = [
            SizeInput(
                width=int(row["width"]),
                height=int(row["height"]),
                canonical=row["canonical"] == "true",
                rgb=directory / row["rgb"],
                luma=directory / row["luma"],
            )
            for row in reader
        ]
    for size in sizes:
        if not size.rgb.is_file() or not size.luma.is_file():
            raise SystemExit(f"derived input files missing for {size.label} in {directory}")
    return sizes


def derive_inputs(
    matrix: ModuleType,
    derive_binary: pathlib.Path,
    source: pathlib.Path,
    tokens: list[str],
    directory: pathlib.Path,
) -> list[SizeInput]:
    """Derives every size once with the host Eidos runner (`--derive-sizes`)."""
    directory.mkdir(parents=True, exist_ok=True)
    matrix.run(
        [
            str(derive_binary),
            "--input",
            str(source),
            "--derive-sizes",
            ",".join(tokens),
            "--derive-dir",
            str(directory),
            "--variants-out",
            str(directory / "operation_variants.csv"),
        ]
    )
    return read_size_manifest(directory)


@dataclass(frozen=True)
class ThreadMode:
    name: str
    threads: int
    cpu_affinity: str | None = None


@dataclass(frozen=True)
class RunnerSet:
    """Runner paths as the executor sees them."""

    eidos: str
    eidos_heap: str
    opencv: str
    shim: str | None
    eidos_implementation: str


@dataclass(frozen=True)
class Settings:
    samples: int
    warmup: int
    min_sample_ms: float
    max_batch: int
    filters: list[str]
    heap: bool
    heap_samples: int = 1
    heap_min_sample_ms: float = 0.001
    heap_max_batch: int = 1


@dataclass
class RunOutcome:
    returncode: int
    max_rss_kb: int | None
    wall_s: float
    reason: str = ""


class Executor(Protocol):
    """Where runner processes execute: this host or a remote board."""

    platform: str

    def stage_size(self, size: SizeInput) -> tuple[str, str]:
        """Makes one size's inputs available; returns their executor paths."""

    def release_size(self, size: SizeInput) -> None:
        """Frees one size's inputs once every pass using it is done."""

    def pass_dir(self, local: pathlib.Path) -> str:
        """Executor-side directory for a pass whose local directory is `local`."""

    def put(self, local: pathlib.Path, remote_dir: str) -> None:
        """Copies a local file into an executor-side directory."""

    def run(
        self,
        argv: list[str],
        env: dict[str, str],
        cpu_affinity: str | None,
        log: pathlib.Path,
    ) -> RunOutcome:
        """Runs one runner process to completion."""

    def fetch(self, remote_dir: str, names: list[str], local: pathlib.Path) -> None:
        """Copies the named files that exist from an executor-side directory."""

    def finish_pass(self, remote_dir: str) -> None:
        """Deletes executor-side pass files after they were fetched."""


class LocalExecutor:
    platform: str

    def __init__(self, platform_name: str) -> None:
        self.platform = platform_name

    def stage_size(self, size: SizeInput) -> tuple[str, str]:
        return str(size.rgb), str(size.luma)

    def release_size(self, size: SizeInput) -> None:
        pass

    def pass_dir(self, local: pathlib.Path) -> str:
        local.mkdir(parents=True, exist_ok=True)
        return str(local)

    def put(self, local: pathlib.Path, remote_dir: str) -> None:
        target = pathlib.Path(remote_dir) / local.name
        if target.resolve() != local.resolve():
            shutil.copy2(local, target)

    def run(
        self,
        argv: list[str],
        env: dict[str, str],
        cpu_affinity: str | None,
        log: pathlib.Path,
    ) -> RunOutcome:
        command = ["taskset", "-c", cpu_affinity, *argv] if cpu_affinity else argv
        # A child forked from Python inherits Python's resident set into its
        # ru_maxrss, so peak RSS comes from GNU time's own small fork.
        rss_file = log.with_suffix(".rss")
        timed = ["/usr/bin/time", "-f", "%M", "-o", str(rss_file), *command]
        print("+ " + shlex.join(command), file=sys.stderr, flush=True)
        started = dt.datetime.now()
        with log.open("w") as stderr:
            completed = subprocess.run(
                timed,
                cwd=ROOT,
                env={**os.environ, **env},
                stdin=subprocess.DEVNULL,
                stdout=stderr,
                stderr=stderr,
                check=False,
            )
        wall = (dt.datetime.now() - started).total_seconds()
        report = rss_file.read_text() if rss_file.is_file() else ""
        lines = report.split()
        max_rss = int(lines[-1]) if lines and lines[-1].isdecimal() else None
        returncode = completed.returncode
        signal = re.search(r"Command terminated by signal (\d+)", report)
        if signal:
            returncode = -int(signal.group(1))
        return RunOutcome(returncode, max_rss, wall, failure_reason(returncode, log))

    def fetch(self, remote_dir: str, names: list[str], local: pathlib.Path) -> None:
        pass

    def finish_pass(self, remote_dir: str) -> None:
        pass


def failure_reason(returncode: int, log: pathlib.Path) -> str:
    if returncode == 0:
        return ""
    if returncode < 0 or returncode in (137, 139):
        signal_number = -returncode if returncode < 0 else returncode - 128
        hint = " (SIGKILL: likely out of memory)" if signal_number == 9 else ""
        return f"killed by signal {signal_number}{hint}"
    lines = [
        line.strip()
        for line in log.read_text(errors="replace").splitlines()
        if line.strip() and not line.startswith(("benchmarking ", "\t", "+ "))
    ]
    tail = lines[-1] if lines else "no output"
    return f"exit {returncode}: {tail[:300]}"


@dataclass
class PassResult:
    mode: ThreadMode
    size: SizeInput
    local_dir: pathlib.Path
    implementation: str
    cells: list[dict[str, object]] = field(default_factory=list)
    aggregates: list[dict[str, object]] = field(default_factory=list)
    skipped: list[dict[str, object]] = field(default_factory=list)
    runs: list[dict[str, object]] = field(default_factory=list)
    heap_status: str = "not_requested"
    unexpected_mismatches: int = 0


def read_expected(path: pathlib.Path) -> list[Cell]:
    with path.open(newline="") as source:
        return [
            (row["category"], row["benchmark_operation"], row["input_format"], row["output_format"])
            for row in csv.DictReader(source)
        ]


def write_expected(path: pathlib.Path, cells: list[Cell]) -> None:
    with path.open("w", newline="") as target:
        writer = csv.writer(target, lineterminator="\n")
        writer.writerow(["category", "benchmark_operation", "input_format", "output_format"])
        writer.writerows(cells)


def without_categories(filters: list[str]) -> list[str]:
    result: list[str] = []
    index = 0
    while index < len(filters):
        if filters[index] == "--categories":
            index += 2
            continue
        result.append(filters[index])
        index += 1
    return result


def pass_prefix(platform_name: str, mode: ThreadMode, size: SizeInput) -> dict[str, object]:
    return {
        "platform": platform_name,
        "thread_mode": mode.name,
        "threads": mode.threads,
        "size_label": size.label,
        "canonical_size": str(size.canonical).lower(),
    }


class PassRunner:
    """Runs one pass: timing (and optionally heap) for both runners."""

    def __init__(
        self,
        matrix: ModuleType,
        executor: Executor,
        runners: RunnerSet,
        settings: Settings,
        mode: ThreadMode,
        size: SizeInput,
        local_dir: pathlib.Path,
        size_paths: tuple[str, str],
    ) -> None:
        self.matrix = matrix
        self.executor = executor
        self.runners = runners
        self.settings = settings
        self.mode = mode
        self.size = size
        self.local = local_dir
        self.remote = executor.pass_dir(local_dir)
        self.rgb, self.luma = size_paths
        self.result = PassResult(mode, size, local_dir, runners.eidos_implementation)
        self.prefix = pass_prefix(executor.platform, mode, size)

    def remote_path(self, name: str) -> str:
        return f"{self.remote}/{name}"

    def env(self, heap: bool) -> dict[str, str]:
        env = {"RAYON_NUM_THREADS": str(self.mode.threads), "OMP_NUM_THREADS": "1"}
        if heap and self.runners.shim is not None:
            env["LD_PRELOAD"] = self.runners.shim
        return env

    def common(self, heap: bool) -> list[str]:
        settings = self.settings
        if heap:
            return [
                "--samples",
                str(settings.heap_samples),
                "--warmup",
                str(max(1, settings.warmup)),
                "--min-sample-ms",
                str(settings.heap_min_sample_ms),
                "--max-batch",
                str(settings.heap_max_batch),
            ]
        return [
            "--samples",
            str(settings.samples),
            "--warmup",
            str(settings.warmup),
            "--min-sample-ms",
            str(settings.min_sample_ms),
            "--max-batch",
            str(settings.max_batch),
        ]

    def eidos_argv(self, tag: str, heap: bool, filters: list[str]) -> list[str]:
        binary = self.runners.eidos_heap if heap else self.runners.eidos
        argv = [
            binary,
            "--input",
            self.rgb,
            "--luma-input",
            self.luma,
            "--expect-size",
            self.size.label,
            "--csv-out",
            self.remote_path(f"eidos_{tag}.csv"),
            "--expected-cells-out",
            self.remote_path(f"expected_{tag}.csv"),
            *self.common(heap),
            *filters,
        ]
        if not heap:
            argv += ["--backend-sidecar-out", self.remote_path(f"backend_{tag}.csv")]
        return argv

    def opencv_argv(self, tag: str, heap: bool, filters: list[str], expected: str) -> list[str]:
        argv = [
            self.runners.opencv,
            "--input",
            self.rgb,
            "--rgb-input",
            self.rgb,
            "--luma-input",
            self.luma,
            "--expect-size",
            self.size.label,
            "--threads",
            str(self.mode.threads),
            "--csv-out",
            self.remote_path(f"opencv_{tag}.csv"),
            "--expected-cells",
            expected,
            *self.common(heap),
            *filters,
        ]
        if tag == "timing":
            argv += ["--build-info-out", self.remote_path("opencv_build_info.txt")]
        return argv

    def launch(self, side: str, kind: str, scope: str, argv: list[str], heap: bool) -> RunOutcome:
        log = self.local / f"{side}_{kind}_{scope}.log"
        outcome = self.executor.run(argv, self.env(heap), self.mode.cpu_affinity, log)
        self.result.runs.append(
            {
                **self.prefix,
                "side": side,
                "pass_kind": kind,
                "scope": scope,
                "returncode": outcome.returncode,
                "max_rss_kb": "" if outcome.max_rss_kb is None else outcome.max_rss_kb,
                "wall_s": f"{outcome.wall_s:.3f}",
                "reason": outcome.reason,
            }
        )
        return outcome

    def run_side(self, kind: str, heap: bool, expected: list[Cell]) -> dict[str, list[str]]:
        """Runs Eidos then OpenCV for `expected`; returns runner CSV tags per
        side. A failing side is retried per category; failures become skips."""
        filters = self.settings.filters
        tags: dict[str, list[str]] = {"eidos": [], "opencv": []}
        failed: dict[str, str] = {}
        eidos = self.launch("eidos", kind, "all", self.eidos_argv(kind, heap, filters), heap)
        self.executor.fetch(self.remote, [f"expected_{kind}.csv"], self.local)
        manifest = self.local / f"expected_{kind}.csv"
        if not manifest.is_file():
            raise SystemExit(f"Eidos runner wrote no expected-cell manifest: {eidos.reason}")
        selected = read_expected(manifest)
        if expected and sorted(selected) != sorted(expected):
            raise SystemExit(f"{kind} pass selected a different cell set than the timing pass")
        categories = sorted({cell[0] for cell in selected})
        if eidos.returncode == 0:
            tags["eidos"].append(kind)
            eidos_ok = set(categories)
        else:
            eidos_ok = set()
            for category in categories:
                tag = f"{kind}.{category}"
                category_filters = [*without_categories(filters), "--categories", category]
                outcome = self.launch(
                    "eidos", kind, category, self.eidos_argv(tag, heap, category_filters), heap
                )
                if outcome.returncode == 0:
                    tags["eidos"].append(tag)
                    eidos_ok.add(category)
                else:
                    failed[category] = f"eidos: {outcome.reason}"
        runnable = [cell for cell in selected if cell[0] in eidos_ok]
        if runnable:
            opencv_manifest = self.local / f"expected_{kind}.opencv.csv"
            write_expected(opencv_manifest, runnable)
            self.executor.put(opencv_manifest, self.remote)
            if eidos_ok == set(categories):
                outcome = self.launch(
                    "opencv",
                    kind,
                    "all",
                    self.opencv_argv(kind, heap, filters, self.remote_path(opencv_manifest.name)),
                    heap,
                )
                opencv_ok = set(categories) if outcome.returncode == 0 else set()
                if outcome.returncode == 0:
                    tags["opencv"].append(kind)
            else:
                opencv_ok = set()
            if not opencv_ok:
                for category in sorted(eidos_ok):
                    tag = f"{kind}.{category}"
                    category_manifest = self.local / f"expected_{tag}.opencv.csv"
                    write_expected(
                        category_manifest, [cell for cell in runnable if cell[0] == category]
                    )
                    self.executor.put(category_manifest, self.remote)
                    category_filters = [*without_categories(filters), "--categories", category]
                    outcome = self.launch(
                        "opencv",
                        kind,
                        category,
                        self.opencv_argv(
                            tag, heap, category_filters, self.remote_path(category_manifest.name)
                        ),
                        heap,
                    )
                    if outcome.returncode == 0:
                        tags["opencv"].append(tag)
                        opencv_ok.add(category)
                    else:
                        failed[category] = f"opencv: {outcome.reason}"
            good = eidos_ok & opencv_ok
        else:
            good = set()
        tags["eidos"] = [tag for tag in tags["eidos"] if tag == kind or tag.split(".", 1)[1] in good]
        tags["opencv"] = [tag for tag in tags["opencv"] if tag == kind or tag.split(".", 1)[1] in good]
        for cell in selected:
            if cell[0] not in good:
                reason = failed.get(cell[0], "not run: the other side failed")
                self.result.skipped.append(
                    {
                        **self.prefix,
                        "category": cell[0],
                        "operation": cell[1],
                        "input_format": cell[2],
                        "output_format": cell[3],
                        "side": reason.split(":", 1)[0],
                        "pass_kind": kind,
                        "reason": reason,
                    }
                )
        names = [
            f"{side}_{tag}.csv" for side in ("eidos", "opencv") for tag in tags[side]
        ] + [f"backend_{tag}.csv" for tag in tags["eidos"]] + ["opencv_build_info.txt"]
        self.executor.fetch(self.remote, names, self.local)
        tags["good_categories"] = sorted(good)
        return tags

    def read_rows(
        self, side: str, tags: list[str], heap: bool
    ) -> tuple[list[dict[str, str]], list[dict[str, str]]]:
        rows: list[dict[str, str]] = []
        metadata: list[dict[str, str]] = []
        for tag in tags:
            path = self.local / f"{side}_{tag}.csv"
            metadata.append(self.matrix.validate_runner_manifest(path, heap=heap))
            rows += self.matrix.read_raw(path, heap=heap)
        return rows, metadata

    def backend_rows(self, tags: list[str]) -> dict[Cell, tuple[str, str]]:
        result: dict[Cell, tuple[str, str]] = {}
        for tag in tags:
            path = self.local / f"backend_{tag}.csv"
            with path.open(newline="") as source:
                reader = csv.DictReader(source)
                if reader.fieldnames != BACKEND_SIDECAR_HEADER:
                    raise SystemExit(f"unexpected backend sidecar schema in {path}")
                for row in reader:
                    key = (
                        row["category"],
                        row["operation"],
                        row["input_format"],
                        row["output_format"],
                    )
                    result[key] = (row["eidos_backend"], row["noted_output_pixels"])
        return result

    def execute(self) -> PassResult:
        matrix = self.matrix
        implementation = self.runners.eidos_implementation
        timing = self.run_side("timing", False, [])
        eidos_rows, eidos_meta = self.read_rows("eidos", timing["eidos"], False)
        opencv_rows, opencv_meta = self.read_rows("opencv", timing["opencv"], False)
        for metadata in eidos_meta:
            if metadata.get("implementation") != implementation:
                raise SystemExit(
                    f"Eidos runner reports {metadata.get('implementation')!r}, "
                    f"expected {implementation!r}"
                )
            if metadata.get("input_dimensions") != self.size.label:
                raise SystemExit(f"Eidos runner measured {metadata.get('input_dimensions')}")
        for metadata in opencv_meta:
            if metadata.get("input_dimensions") != self.size.label:
                raise SystemExit(f"OpenCV runner measured {metadata.get('input_dimensions')}")
        for key in ("motion_mask_active_pixels", "motion_mask_fnv1a64", "motion_mask_predicate"):
            values = {meta.get(key) for meta in [*eidos_meta, *opencv_meta]}
            if len(values) > 1:
                raise SystemExit(f"runner motion-fixture mismatch for {key}: {sorted(map(str, values))}")
        good = {cell for cell in map(matrix.cell_key, eidos_rows)}
        if not good:
            self.write_pass_outputs()
            return self.result
        matrix.normalize_opencv_comparison_semantics(eidos_rows, opencv_rows, implementation)
        matrix.validate_exact_cell_sets(
            good, eidos_rows, opencv_rows, self.settings.samples, implementation
        )
        cells = matrix.summarize_cells(eidos_rows, opencv_rows, self.settings.samples, implementation)
        backends = self.backend_rows(timing["eidos"])
        for cell in cells:
            key = (
                str(cell["category"]),
                str(cell["operation"]),
                str(cell["input_format"]),
                str(cell["output_format"]),
            )
            backend, pixels = backends.get(key, ("missing", ""))
            cell["eidos_backend"] = backend
            cell["eidos_backend_noted_pixels"] = pixels
        if self.settings.heap:
            self.attach_heap(cells, eidos_rows, opencv_rows, sorted(good))
        self.result.cells = cells
        self.result.unexpected_mismatches = sum(
            cell["equivalence_status"] == "unexpected_checksum_mismatch" for cell in cells
        )
        self.result.aggregates = matrix.aggregate(cells)
        if self.settings.heap and self.result.heap_status == "measured":
            self.result.aggregates += matrix.heap_aggregate(cells)
        self.write_pass_outputs()
        return self.result

    def attach_heap(
        self,
        cells: list[dict[str, object]],
        eidos_rows: list[dict[str, str]],
        opencv_rows: list[dict[str, str]],
        good: list[Cell],
    ) -> None:
        matrix = self.matrix
        implementation = self.runners.eidos_implementation
        heap_filters_ok = sorted({cell[0] for cell in good})
        filters = self.settings.filters
        if heap_filters_ok != sorted({cell[0] for cell in read_expected(self.local / "expected_timing.csv")}):
            filters = [*without_categories(filters), "--categories", ",".join(heap_filters_ok)]
        saved = self.settings
        self.settings = Settings(**{**saved.__dict__, "filters": filters})
        try:
            heap = self.run_side("heap", True, [])
        finally:
            self.settings = saved
        try:
            eidos_heap_rows, _ = self.read_rows("eidos", heap["eidos"], True)
            opencv_heap_rows, _ = self.read_rows("opencv", heap["opencv"], True)
            eidos_checksums = {matrix.cell_key(row): row["checksum"] for row in eidos_rows}
            opencv_checksums = {matrix.cell_key(row): row["checksum"] for row in opencv_rows}
            heap_cells = {matrix.cell_key(row) for row in eidos_heap_rows}
            eidos_heap = matrix.heap_cells_by_key(
                eidos_heap_rows,
                implementation,
                {key: value for key, value in eidos_checksums.items() if key in heap_cells},
                context=f"{implementation} heap pass",
            )
            opencv_heap = matrix.heap_cells_by_key(
                opencv_heap_rows,
                matrix.OPENCV_IMPLEMENTATION,
                {key: value for key, value in opencv_checksums.items() if key in heap_cells},
                context="opencv heap pass",
            )
        except SystemExit as error:
            self.result.heap_status = f"invalid: {error}"
            return
        measured = [cell for cell in cells if matrix.cell_key(cell_as_row(cell)) in eidos_heap]
        matrix.attach_heap_columns(measured, eidos_heap, opencv_heap)
        for cell in cells:
            cell["heap_status"] = (
                "measured" if matrix.cell_key(cell_as_row(cell)) in eidos_heap else "skipped"
            )
        self.result.heap_status = "measured"

    def write_pass_outputs(self) -> None:
        matrix = self.matrix
        result = self.result
        if result.cells:
            fields = merged_fields([result.cells])
            matrix.write_csv(self.local / "cell_summary.csv", fields, result.cells)
        if result.aggregates:
            fields = merged_fields([result.aggregates])
            matrix.write_csv(self.local / "aggregate_summary.csv", fields, result.aggregates)
        self.executor.finish_pass(self.remote)


def cell_as_row(cell: dict[str, object]) -> dict[str, str]:
    return {name: str(cell[name]) for name in ("category", "operation", "input_format", "output_format")}


def merged_fields(groups: list[list[dict[str, object]]], prefix: list[str] | None = None) -> list[str]:
    fields: list[str] = list(prefix or [])
    for rows in groups:
        for row in rows:
            for name in row:
                if name not in fields:
                    fields.append(name)
    return fields


def run_passes(
    matrix: ModuleType,
    executor: Executor,
    runners_by_mode: dict[str, RunnerSet],
    settings: Settings,
    modes: list[ThreadMode],
    sizes: list[SizeInput],
    output: pathlib.Path,
) -> list[PassResult]:
    """Size-major, so each size's inputs are staged once for every mode."""
    results: list[PassResult] = []
    for size in sizes:
        size_paths = executor.stage_size(size)
        try:
            for mode in modes:
                local = output / "passes" / mode.name / size.label
                local.mkdir(parents=True, exist_ok=True)
                runner = PassRunner(
                    matrix,
                    executor,
                    runners_by_mode[mode.name],
                    settings,
                    mode,
                    size,
                    local,
                    size_paths,
                )
                results.append(runner.execute())
        finally:
            executor.release_size(size)
    return results


def write_merged_outputs(
    matrix: ModuleType,
    output: pathlib.Path,
    platform_name: str,
    results: list[PassResult],
) -> None:
    cells: list[dict[str, object]] = []
    aggregates: list[dict[str, object]] = []
    skipped: list[dict[str, object]] = []
    runs: list[dict[str, object]] = []
    for result in results:
        prefix = {
            **pass_prefix(platform_name, result.mode, result.size),
            "eidos_implementation": result.implementation,
        }
        cells += [{**prefix, **cell} for cell in result.cells]
        aggregates += [{**prefix, **row} for row in result.aggregates]
        skipped += result.skipped
        runs += result.runs
    matrix.write_csv(
        output / "cell_summary.csv", merged_fields([cells], PASS_PREFIX_FIELDS), cells
    )
    matrix.write_csv(
        output / "aggregate_summary.csv",
        merged_fields([aggregates], PASS_PREFIX_FIELDS),
        aggregates,
    )
    matrix.write_csv(output / "skipped_cells.csv", SKIPPED_FIELDS, skipped)
    matrix.write_csv(output / "runs.csv", RUN_FIELDS, runs)
    write_multi_report(output / "benchmark_report.md", platform_name, results)


def write_multi_report(path: pathlib.Path, platform_name: str, results: list[PassResult]) -> None:
    lines = [
        f"# Eidos vs OpenCV 5.0.0 on {platform_name}: sizes × thread modes",
        "",
        "Speedup is `OpenCV median / Eidos median` (above 1.0: Eidos faster). "
        "`single` pins OpenCV to 1 thread against Eidos without rayon; `parallel` runs "
        "OpenCV's thread pool against Eidos with rayon at the same thread count.",
        "",
        "| Thread mode | Threads | Size | Cells | Skipped | Exact-semantic | Unexpected mismatches | "
        "Eidos wins | OpenCV wins | Geomean (all API work) | Heap |",
        "|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---|",
    ]
    for result in results:
        cells = result.cells
        ratios = [float(cell["opencv_over_eidos_speedup"]) for cell in cells]
        geomean = (
            f"{math.exp(sum(map(math.log, ratios)) / len(ratios)):.4f}×" if ratios else "n/a"
        )
        lines.append(
            f"| {result.mode.name} | {result.mode.threads} | {result.size.label}"
            f"{' (canonical)' if result.size.canonical else ''} | {len(cells)} | "
            f"{len(result.skipped)} | "
            f"{sum(cell['equivalence_status'] == 'exact_checksum' for cell in cells)} | "
            f"{result.unexpected_mismatches} | {sum(value > 1.0 for value in ratios)} | "
            f"{sum(value < 1.0 for value in ratios)} | {geomean} | {result.heap_status} |"
        )
    lines += [
        "",
        "Per-pass detail lives under `passes/<thread_mode>/<size>/`; merged rows in "
        "`cell_summary.csv`, `aggregate_summary.csv`, `skipped_cells.csv` and `runs.csv`.",
        "",
    ]
    path.write_text("\n".join(lines))


def git_output(*args: str) -> str:
    completed = subprocess.run(
        ["git", *args], cwd=ROOT, check=True, text=True, stdout=subprocess.PIPE
    )
    return completed.stdout.strip()


def styx_revision() -> str:
    lock = (ROOT / "Cargo.lock").read_text()
    # The frame types come from styx-core-rs; older locks only name `styx`.
    match = re.search(r'name = "styx-core-rs"\nversion = "([^"]+)"\nsource = "([^"]+)"', lock) or re.search(
        r'name = "styx"\nversion = "([^"]+)"\nsource = "([^"]+)"', lock
    )
    return f"{match.group(1)} {match.group(2)}" if match else "unknown"


def tool_version(command: list[str]) -> str:
    try:
        completed = subprocess.run(command, check=True, text=True, stdout=subprocess.PIPE)
    except (OSError, subprocess.CalledProcessError):
        return "unavailable"
    return completed.stdout.strip().splitlines()[0]


def host_cpu_model() -> str:
    try:
        for line in pathlib.Path("/proc/cpuinfo").read_text().splitlines():
            if line.startswith("model name"):
                return line.split(":", 1)[1].strip()
    except OSError:
        pass
    return platform.processor() or "unknown"


def write_platform_json(path: pathlib.Path, info: dict[str, object]) -> None:
    path.write_text(json.dumps(info, indent=2, sort_keys=True) + "\n")


def common_provenance() -> dict[str, object]:
    return {
        "date_utc": dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "eidos_commit": git_output("rev-parse", "HEAD"),
        "eidos_dirty": bool(git_output("status", "--porcelain")),
        "styx_revision": styx_revision(),
        "rustc": tool_version(["rustc", "-V"]),
    }


def resolve_parallel_threads(requested: int, cpu_affinity: str | None) -> int:
    if requested > 0:
        return requested
    if cpu_affinity:
        count = 0
        for part in cpu_affinity.split(","):
            if "-" in part:
                low, high = part.split("-", 1)
                count += int(high) - int(low) + 1
            else:
                count += 1
        return count
    return os.cpu_count() or 1


def run_host(args, matrix: ModuleType) -> int:
    """Host multi-pass mode of bench-myra-opencv5-matrix.py."""
    try:
        tokens = parse_size_tokens(args.sizes)
    except ValueError as error:
        raise SystemExit(str(error)) from error
    output: pathlib.Path = args.output_dir
    output.mkdir(parents=True, exist_ok=False)
    bin_dir = output / "bin"
    bin_dir.mkdir()

    env = os.environ.copy()
    pc_dir = matrix.locate_pkgconfig(args.opencv_install)
    env["PKG_CONFIG_PATH"] = str(pc_dir)
    version = matrix.run(["pkg-config", "--modversion", "opencv5"], env=env, capture=True)
    if version != "5.0.0":
        raise SystemExit(f"isolated package is OpenCV {version}; expected 5.0.0")
    cflags = shlex.split(matrix.run(["pkg-config", "--cflags", "opencv5"], env=env, capture=True))
    libs = shlex.split(matrix.run(["pkg-config", "--libs", "opencv5"], env=env, capture=True))
    cpp_binary = bin_dir / "myra_ops_opencv5_matrix"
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
        str(ROOT / "tools/myra_ops_opencv5_matrix.cpp"),
        "-o",
        str(cpp_binary),
        *cflags,
        *libs,
        f"-Wl,-rpath,{args.opencv_install / 'lib'}",
        f"-Wl,-rpath,{args.opencv_install / 'lib64'}",
    ]
    matrix.run(compile_cpp, env=env)

    rust_env = matrix.rust_build_environment(args)
    variants: dict[str, tuple[str, ...]] = {"single": args.eidos_features}
    if args.parallel_threads is not None:
        variants["parallel"] = (*args.eidos_features, "rayon")
    runner_binaries: dict[str, pathlib.Path] = {}
    build_commands: dict[str, str] = {}
    for mode_name, features in variants.items():
        command = [
            "cargo",
            "build",
            "--release",
            "--no-default-features",
            *(["--features", ",".join(features)] if features else []),
            "-p",
            "eidos-benches",
            "--bin",
            "myra_ops_matrix",
        ]
        matrix.run(command, env=rust_env)
        binary = bin_dir / f"myra_ops_matrix.{mode_name}"
        shutil.copy2(args.cargo_target_dir / "release/myra_ops_matrix", binary)
        runner_binaries[mode_name] = binary
        build_commands[mode_name] = shlex.join(command)

    sizes = derive_inputs(matrix, runner_binaries["single"], args.input, tokens, output / "inputs")

    shim: pathlib.Path | None = None
    if args.heap:
        build_dir = output / "heap_counter"
        matrix.run(["bash", str(matrix.HEAP_SHIM_DIR / "build.sh"), "--test", str(build_dir)])
        shim = bin_dir / "libheap_counter.so"
        shutil.copy2(build_dir / "libheap_counter.so", shim)

    modes = [ThreadMode("single", 1, args.cpu_affinity)]
    if args.parallel_threads is not None:
        threads = resolve_parallel_threads(args.parallel_threads, args.parallel_cpu_affinity)
        modes.append(ThreadMode("parallel", threads, args.parallel_cpu_affinity))
    runners = {
        mode.name: RunnerSet(
            eidos=str(runner_binaries[mode.name]),
            eidos_heap=str(runner_binaries[mode.name]),
            opencv=str(cpp_binary),
            shim=str(shim) if shim else None,
            eidos_implementation=matrix.eidos_implementation_label(variants[mode.name]),
        )
        for mode in modes
    }
    filters: list[str] = []
    for flag, value in (
        ("--categories", args.categories),
        ("--operations", args.operations),
        ("--formats", args.formats),
    ):
        if value:
            filters += [flag, value]
    settings = Settings(
        samples=args.samples,
        warmup=args.warmup,
        min_sample_ms=args.min_sample_ms,
        max_batch=args.max_batch,
        filters=filters,
        heap=args.heap,
    )
    executor = LocalExecutor("x86_64-host")
    results = run_passes(matrix, executor, runners, settings, modes, sizes, output)
    write_merged_outputs(matrix, output, executor.platform, results)

    build_info = next(output.glob("passes/*/*/opencv_build_info.txt"), None)
    if build_info is not None:
        shutil.copy2(build_info, output / "opencv_build_info.txt")
    reference = args.opencv_install / "eidos-reference-provenance.txt"
    info = {
        **common_provenance(),
        "platform": executor.platform,
        "cpu_model": host_cpu_model(),
        "kernel": platform.release(),
        "machine": platform.machine(),
        "cxx": tool_version([args.cxx, "--version"]),
        "opencv_install": str(args.opencv_install),
        "opencv_reference_provenance": reference.read_text() if reference.is_file() else "",
        "opencv_build_info_file": "opencv_build_info.txt" if build_info else "",
        "compile_cpp": shlex.join(compile_cpp),
        "build_rust": build_commands,
        "eidos_implementations": {name: runner.eidos_implementation for name, runner in runners.items()},
        "thread_modes": [mode.__dict__ for mode in modes],
        "sizes": [
            {"label": size.label, "width": size.width, "height": size.height, "canonical": size.canonical}
            for size in sizes
        ],
        "input": str(args.input),
        "input_sha256": matrix.sha256(args.input),
        "samples": args.samples,
        "warmup": args.warmup,
        "min_sample_ms": args.min_sample_ms,
        "max_batch": args.max_batch,
        "smoke": args.smoke,
        "heap": args.heap,
        "filters": filters,
        "cpu_affinity": args.cpu_affinity or "unset",
        "rust_target_cpu": args.rust_target_cpu,
    }
    write_platform_json(output / "platform.json", info)
    write_artifact_manifest(matrix, output)
    print(f"Report: {output / 'benchmark_report.md'}")
    print(f"Cells:  {output / 'cell_summary.csv'}")
    return 0


def write_artifact_manifest(matrix: ModuleType, output: pathlib.Path) -> None:
    names = sorted(
        str(path.relative_to(output))
        for path in output.rglob("*")
        if path.is_file() and path.name != "artifacts.sha256" and "heap_counter" not in path.parts
    )
    (output / "artifacts.sha256").write_text(
        "".join(f"{matrix.sha256(output / name)}  {name}\n" for name in names)
    )
