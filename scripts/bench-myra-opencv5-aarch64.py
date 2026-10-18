#!/usr/bin/env python3
"""Run the Eidos vs OpenCV 5.0.0 Myra matrix on the aarch64 board board.

The aarch64 board sibling of `bench-myra-opencv5-matrix.py --sizes ...`: the same passes
(sizes × thread modes, optional heap pass), the same runner CSVs and the same
summaries, but every runner process executes on the board over ssh.

    scripts/bench-myra-opencv5-aarch64.py --inputs-from HOST_RUN/inputs \\
        --sizes canonical,640x480,1280x720,1920x1080,3840x2160 \\
        --parallel-threads 4 --heap --output-dir OUT

Binaries, all cross-built on this host:

* Eidos timing runners: `aarch64-unknown-linux-musl`, `--features neon`
  (single) and `neon,rayon` (parallel), statically linked.
* Eidos heap runners: the same features for `aarch64-unknown-linux-gnu`,
  dynamically linked against glibc so the LD_PRELOAD heap counter can see
  malloc (a static musl binary cannot be interposed). Heap numbers therefore
  come from the glibc allocator; timings from the musl build.
* OpenCV runner: `tools/myra_ops_opencv5_matrix.cpp` against the static
  OpenCV from `scripts/build-opencv5-aarch64.sh`, static libstdc++, dynamic glibc.
* Heap counter shim: `tools/heap_counter/heap_counter.c` for aarch64 glibc,
  self-tested on the board before use.

Board rules: files move with `tar | ssh`, one process runs at a time with
`</dev/null`, everything lives under `--remote-dir`, and each size's inputs
are removed from the board's RAM-backed /tmp once its passes are done. Peak
RSS of every process comes from busybox `time -v` and lands in `runs.csv`.
"""

from __future__ import annotations

import argparse
import datetime as dt
import importlib.util
import io
import os
import pathlib
import re
import shlex
import shutil
import subprocess
import sys
import tarfile

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
import myra_matrix_multi as multi  # noqa: E402

_SPEC = importlib.util.spec_from_file_location(
    "bench_myra_opencv5_matrix", ROOT / "scripts/bench-myra-opencv5-matrix.py"
)
assert _SPEC is not None and _SPEC.loader is not None
matrix = importlib.util.module_from_spec(_SPEC)
sys.modules[_SPEC.name] = matrix
_SPEC.loader.exec_module(matrix)

SSH_OPTIONS = ["-o", "BatchMode=yes", "-o", "ServerAliveInterval=15", "-o", "ServerAliveCountMax=4"]
MUSL = "aarch64-unknown-linux-musl"
GNU = "aarch64-unknown-linux-gnu"
PLATFORM = "aarch64"
RSS_LINE = re.compile(r"Maximum resident set size \(kbytes\): (\d+)")
SIGNAL_LINE = re.compile(r"Command terminated by signal (\d+)")


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "--host",
        default=os.environ.get("EIDOS_AARCH64_HOST"),
        help="ssh destination of the board (default: $EIDOS_AARCH64_HOST, required)",
    )
    parser.add_argument("--remote-dir", default="/tmp/eidos-dev/bench")
    parser.add_argument("--output-dir", type=pathlib.Path, required=True)
    parser.add_argument("--input", type=pathlib.Path, default=ROOT / "Myra.jpg")
    parser.add_argument(
        "--inputs-from",
        type=pathlib.Path,
        help="directory with sizes.csv and WxH.ppm/.pgm from a host run (its inputs/); "
        "reusing it guarantees byte-identical inputs on both platforms",
    )
    parser.add_argument("--sizes", default="canonical")
    parser.add_argument("--parallel-threads", type=int)
    parser.add_argument("--heap", action="store_true")
    parser.add_argument("--samples", type=int, default=20)
    parser.add_argument("--warmup", type=int, default=3)
    parser.add_argument("--min-sample-ms", type=float, default=100.0)
    parser.add_argument("--max-batch", type=int, default=1_048_576)
    parser.add_argument("--smoke", action="store_true")
    parser.add_argument("--categories")
    parser.add_argument("--operations")
    parser.add_argument("--formats")
    parser.add_argument(
        "--opencv-install",
        type=pathlib.Path,
        default=os.environ.get("EIDOS_OPENCV_AARCH64_INSTALL") or None,
        help="OpenCV aarch64 install prefix from build-opencv5-aarch64.sh "
        "(default: $EIDOS_OPENCV_AARCH64_INSTALL, required)",
    )
    parser.add_argument(
        "--cargo-target-dir",
        type=pathlib.Path,
        default=os.environ.get("CARGO_TARGET_DIR") or ROOT / "target",
    )
    args = parser.parse_args()
    if not args.host:
        parser.error("no board: pass --host root@<board> or set EIDOS_AARCH64_HOST")
    if args.opencv_install is None:
        parser.error("no OpenCV install: pass --opencv-install or set EIDOS_OPENCV_AARCH64_INSTALL")
    if args.smoke:
        args.samples, args.warmup, args.min_sample_ms, args.max_batch = 1, 0, 0.001, 1
    if args.samples < 1 or args.warmup < 0 or args.min_sample_ms <= 0 or args.max_batch < 1:
        parser.error("invalid sample/warmup/calibration values")
    if args.parallel_threads is not None and args.parallel_threads < 0:
        parser.error("--parallel-threads must be >= 0")
    try:
        args.size_tokens = multi.parse_size_tokens(args.sizes)
    except ValueError as error:
        parser.error(str(error))
    args.output_dir = args.output_dir.resolve()
    args.cargo_target_dir = args.cargo_target_dir.resolve()
    return args


def read_toolchain_env(install: pathlib.Path) -> dict[str, str]:
    path = install / "eidos-aarch64-toolchain.env"
    if not path.is_file():
        raise SystemExit(f"{path} is missing; run scripts/build-opencv5-aarch64.sh first")
    values = {}
    for line in path.read_text().splitlines():
        if "=" in line:
            key, value = line.split("=", 1)
            values[key] = value
    return values


def ssh(host: str, command: str, **kwargs) -> subprocess.CompletedProcess:
    return subprocess.run(["ssh", *SSH_OPTIONS, host, command], **kwargs)


def check_glibc(binary: pathlib.Path, max_version: str) -> None:
    """Fails when `binary` needs a glibc symbol version the board lacks."""
    symbols = subprocess.run(
        ["aarch64-linux-gnu-objdump", "-T", str(binary)],
        check=True,
        text=True,
        stdout=subprocess.PIPE,
    ).stdout
    limit = tuple(int(part) for part in max_version.split("."))
    too_new = sorted(
        {
            version
            for version in re.findall(r"GLIBC_([0-9.]+)", symbols)
            if tuple(int(part) for part in version.split(".")) > limit
        }
    )
    if too_new:
        raise SystemExit(f"{binary} needs glibc {too_new}, newer than the board's {max_version}")


class RemoteExecutor:
    """Runs runner processes on the board, one at a time."""

    platform = PLATFORM

    def __init__(self, host: str, root: str, output: pathlib.Path) -> None:
        self.host = host
        self.root = root.rstrip("/")
        self.output = output

    def shell(self, command: str, *, check: bool = True, **kwargs) -> subprocess.CompletedProcess:
        return ssh(self.host, command, check=check, stdin=subprocess.DEVNULL, **kwargs)

    def push(self, files: list[pathlib.Path], remote_dir: str) -> None:
        buffer = io.BytesIO()
        with tarfile.open(fileobj=buffer, mode="w") as archive:
            for path in files:
                archive.add(path, arcname=path.name)
        subprocess.run(
            [
                "ssh",
                *SSH_OPTIONS,
                self.host,
                f"mkdir -p {shlex.quote(remote_dir)} && tar -C {shlex.quote(remote_dir)} -xf -",
            ],
            input=buffer.getvalue(),
            check=True,
        )

    def stage_size(self, size: multi.SizeInput) -> tuple[str, str]:
        self.push([size.rgb, size.luma], f"{self.root}/inputs")
        return f"{self.root}/inputs/{size.rgb.name}", f"{self.root}/inputs/{size.luma.name}"

    def release_size(self, size: multi.SizeInput) -> None:
        self.shell(
            f"rm -f {shlex.quote(f'{self.root}/inputs/{size.rgb.name}')} "
            f"{shlex.quote(f'{self.root}/inputs/{size.luma.name}')}"
        )

    def pass_dir(self, local: pathlib.Path) -> str:
        local.mkdir(parents=True, exist_ok=True)
        remote = f"{self.root}/{local.relative_to(self.output).as_posix()}"
        self.shell(f"mkdir -p {shlex.quote(remote)}")
        return remote

    def put(self, local: pathlib.Path, remote_dir: str) -> None:
        self.push([local], remote_dir)

    def run(
        self,
        argv: list[str],
        env: dict[str, str],
        cpu_affinity: str | None,
        log: pathlib.Path,
    ) -> multi.RunOutcome:
        if cpu_affinity:
            raise SystemExit("the board has no taskset; CPU affinity is not supported there")
        assignments = " ".join(f"{key}={shlex.quote(value)}" for key, value in env.items())
        command = (
            f"cd {shlex.quote(self.root)} && env {assignments} /usr/bin/time -v "
            f"{shlex.join(argv)} </dev/null"
        )
        print(f"+ ssh {self.host} {command}", file=sys.stderr, flush=True)
        started = dt.datetime.now()
        with log.open("w") as target:
            completed = ssh(
                self.host, command, stdin=subprocess.DEVNULL, stdout=target, stderr=subprocess.STDOUT
            )
        wall = (dt.datetime.now() - started).total_seconds()
        text = log.read_text(errors="replace")
        rss = RSS_LINE.findall(text)
        max_rss = int(rss[-1]) if rss else None
        signal = SIGNAL_LINE.findall(text)
        returncode = completed.returncode
        if returncode == 255 and not rss:
            reason = "ssh failure (board unreachable or reset)"
        elif signal:
            number = int(signal[-1])
            hint = " (SIGKILL: likely out of memory)" if number == 9 else ""
            reason = f"killed by signal {number}{hint}"
            returncode = returncode or 128 + number
        else:
            reason = multi.failure_reason(returncode, log)
        return multi.RunOutcome(returncode, max_rss, wall, reason)

    def fetch(self, remote_dir: str, names: list[str], local: pathlib.Path) -> None:
        quoted = " ".join(shlex.quote(name) for name in names)
        command = (
            f"cd {shlex.quote(remote_dir)} && set -- && "
            f"for f in {quoted}; do [ -f \"$f\" ] && set -- \"$@\" \"$f\"; done; "
            f"[ $# -eq 0 ] || tar -cf - \"$@\""
        )
        data = ssh(self.host, command, check=True, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE).stdout
        if data:
            with tarfile.open(fileobj=io.BytesIO(data), mode="r") as archive:
                archive.extractall(local, filter="data")

    def finish_pass(self, remote_dir: str) -> None:
        self.shell(f"rm -rf {shlex.quote(remote_dir)}")


def cargo_build(args: argparse.Namespace, target: str, features: tuple[str, ...], env: dict[str, str]) -> tuple[pathlib.Path, str]:
    command = [
        "cargo",
        "build",
        "--release",
        "--no-default-features",
        "--features",
        ",".join(features),
        "--target",
        target,
        "-p",
        "eidos-benches",
        "--bin",
        "myra_ops_matrix",
    ]
    matrix.run(command, env=env)
    return args.cargo_target_dir / target / "release/myra_ops_matrix", shlex.join(command)


def build_everything(args: argparse.Namespace, bin_dir: pathlib.Path, toolchain: dict[str, str]) -> dict[str, object]:
    base_env = os.environ.copy()
    for name in ("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS"):
        if base_env.get(name):
            raise SystemExit(f"{name} must be unset")
    base_env["CARGO_TARGET_DIR"] = str(args.cargo_target_dir)
    base_env["CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER"] = "rust-lld"
    base_env["CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER"] = toolchain["EIDOS_AARCH64_CC"]
    base_env["CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUSTFLAGS"] = " ".join(
        f"-C link-arg={arg}" for arg in shlex.split(toolchain["EIDOS_AARCH64_RUST_LINK_ARGS"])
    )
    max_glibc = toolchain["EIDOS_AARCH64_MAX_GLIBC"]
    variants = {"single": ("neon",)}
    if args.parallel_threads is not None:
        variants["parallel"] = ("neon", "rayon")
    commands: dict[str, str] = {}
    for mode, features in variants.items():
        built, command = cargo_build(args, MUSL, features, base_env)
        shutil.copy2(built, bin_dir / f"myra_ops_matrix.{mode}")
        commands[f"{mode}_timing"] = command
        if args.heap:
            built, command = cargo_build(args, GNU, features, base_env)
            target = bin_dir / f"myra_ops_matrix.{mode}.gnu"
            shutil.copy2(built, target)
            check_glibc(target, max_glibc)
            commands[f"{mode}_heap"] = command

    cxx = toolchain["EIDOS_AARCH64_CXX"]
    cpp = bin_dir / "myra_ops_opencv5_matrix"
    compile_cpp = [
        cxx,
        *shlex.split(toolchain["EIDOS_AARCH64_CXXFLAGS"]),
        "-std=c++17",
        "-O3",
        "-DNDEBUG",
        "-Wall",
        "-Wextra",
        "-Wpedantic",
        "-Wno-deprecated-declarations",
        str(ROOT / "tools/myra_ops_opencv5_matrix.cpp"),
        "-o",
        str(cpp),
        *shlex.split(toolchain["EIDOS_AARCH64_OPENCV_CFLAGS"]),
        *shlex.split(toolchain["EIDOS_AARCH64_OPENCV_LIBS"]),
        *shlex.split(toolchain["EIDOS_AARCH64_LDFLAGS"]),
    ]
    matrix.run(compile_cpp)
    check_glibc(cpp, max_glibc)
    commands["compile_cpp"] = shlex.join(compile_cpp)

    if args.heap:
        # The kernel-only cross gcc links -latomic_asneeded; the staged GCC
        # runtime directory (the -L entries of the C++ link flags) provides it.
        library_dirs = [
            flag for flag in shlex.split(toolchain["EIDOS_AARCH64_LDFLAGS"]) if flag.startswith("-L")
        ]
        cc = [
            toolchain["EIDOS_AARCH64_CC"],
            f"--sysroot={toolchain['EIDOS_AARCH64_SYSROOT']}",
            *library_dirs,
        ]
        shim_source = matrix.HEAP_SHIM_DIR / "heap_counter.c"
        shim = [
            *cc,
            "-std=c11",
            "-O2",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-fPIC",
            "-shared",
            "-fvisibility=hidden",
            "-o",
            str(bin_dir / "libheap_counter.so"),
            str(shim_source),
        ]
        selftest = [
            *cc,
            "-std=c11",
            "-O1",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-fno-builtin",
            "-o",
            str(bin_dir / "heap_counter_selftest"),
            str(matrix.HEAP_SHIM_DIR / "heap_counter_selftest.c"),
            "-ldl",
            "-lpthread",
        ]
        matrix.run(shim)
        matrix.run(selftest)
        check_glibc(bin_dir / "libheap_counter.so", max_glibc)
        commands["build_heap_counter"] = shlex.join(shim)
    return {"commands": commands, "variants": variants}


def board_facts(host: str) -> dict[str, str]:
    script = (
        "echo \"kernel=$(uname -r)\"; "
        "echo \"machine=$(uname -m)\"; "
        "echo \"cpu_part=$(grep -m1 'CPU part' /proc/cpuinfo | cut -d: -f2 | tr -d ' ')\"; "
        "echo \"cpus=$(grep -c ^processor /proc/cpuinfo)\"; "
        "echo \"mem_total_kb=$(grep MemTotal /proc/meminfo | tr -s ' ' | cut -d' ' -f2)\"; "
        "echo \"mem_available_kb=$(grep MemAvailable /proc/meminfo | tr -s ' ' | cut -d' ' -f2)\"; "
        "echo \"governor=$(cat /sys/devices/system/cpu/cpu0/cpufreq/scaling_governor 2>/dev/null)\"; "
        "echo \"max_freq_khz=$(cat /sys/devices/system/cpu/cpu0/cpufreq/cpuinfo_max_freq 2>/dev/null)\"; "
        "echo \"glibc=$(ldd --version 2>&1 | head -n1)\"; "
        "echo \"model=$(tr -d '\\0' </proc/device-tree/model 2>/dev/null)\""
    )
    text = ssh(host, script, check=True, text=True, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE).stdout
    facts = {}
    for line in text.splitlines():
        if "=" in line:
            key, value = line.split("=", 1)
            facts[key] = value
    parts = {"0xd0b": "Cortex-A76", "0xd08": "Cortex-A72", "0xd03": "Cortex-A53"}
    facts["cpu_model"] = parts.get(facts.get("cpu_part", ""), facts.get("cpu_part", "unknown"))
    return facts


def main() -> int:
    args = parse_args()
    output = args.output_dir
    output.mkdir(parents=True, exist_ok=False)
    bin_dir = output / "bin"
    bin_dir.mkdir()
    toolchain = read_toolchain_env(args.opencv_install)
    built = build_everything(args, bin_dir, toolchain)
    commands: dict[str, str] = built["commands"]  # type: ignore[assignment]
    variants: dict[str, tuple[str, ...]] = built["variants"]  # type: ignore[assignment]

    inputs_dir = output / "inputs"
    if args.inputs_from is not None:
        source = multi.read_size_manifest(args.inputs_from.resolve())
        wanted = {token for token in args.size_tokens if token != "canonical"}
        want_canonical = "canonical" in args.size_tokens
        selected = [s for s in source if s.label in wanted or (want_canonical and s.canonical)]
        missing = wanted - {s.label for s in selected}
        if missing or (want_canonical and not any(s.canonical for s in selected)):
            raise SystemExit(f"--inputs-from lacks sizes {sorted(missing) or ['canonical']}")
        inputs_dir.mkdir()
        with (inputs_dir / "sizes.csv").open("w") as manifest:
            manifest.write(",".join(multi.SIZE_MANIFEST_FIELDS) + "\n")
            for size in selected:
                shutil.copy2(size.rgb, inputs_dir / size.rgb.name)
                shutil.copy2(size.luma, inputs_dir / size.luma.name)
                manifest.write(
                    f"{size.label},{size.width},{size.height},{str(size.canonical).lower()},"
                    f"{size.rgb.name},{size.luma.name}\n"
                )
        variants_csv = args.inputs_from.resolve() / "operation_variants.csv"
        if variants_csv.is_file():
            shutil.copy2(variants_csv, inputs_dir / variants_csv.name)
        sizes = multi.read_size_manifest(inputs_dir)
    else:
        env = os.environ.copy()
        env["CARGO_TARGET_DIR"] = str(args.cargo_target_dir)
        matrix.run(
            ["cargo", "build", "--release", "--no-default-features", "-p", "eidos-benches", "--bin", "myra_ops_matrix"],
            env=env,
        )
        sizes = multi.derive_inputs(
            matrix,
            args.cargo_target_dir / "release/myra_ops_matrix",
            args.input.resolve(),
            args.size_tokens,
            inputs_dir,
        )

    executor = RemoteExecutor(args.host, args.remote_dir, output)
    facts = board_facts(args.host)
    executor.shell(f"rm -rf {shlex.quote(executor.root)} && mkdir -p {shlex.quote(executor.root)}/bin")
    executor.push(sorted(path for path in bin_dir.iterdir() if path.is_file()), f"{executor.root}/bin")
    remote_bin = f"{executor.root}/bin"
    shim = None
    if args.heap:
        shim = f"{remote_bin}/libheap_counter.so"
        without = executor.shell(f"{remote_bin}/heap_counter_selftest </dev/null", check=False, capture_output=True)
        with_shim = executor.shell(
            f"LD_PRELOAD={shim} {remote_bin}/heap_counter_selftest </dev/null", check=False, capture_output=True
        )
        if without.returncode == 0 or with_shim.returncode != 0:
            raise SystemExit("heap counter selftest failed on the board")

    modes = [multi.ThreadMode("single", 1)]
    if args.parallel_threads is not None:
        threads = args.parallel_threads or int(facts.get("cpus", "4"))
        modes.append(multi.ThreadMode("parallel", threads))
    runners = {
        mode.name: multi.RunnerSet(
            eidos=f"{remote_bin}/myra_ops_matrix.{mode.name}",
            eidos_heap=f"{remote_bin}/myra_ops_matrix.{mode.name}.gnu",
            opencv=f"{remote_bin}/myra_ops_opencv5_matrix",
            shim=shim,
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
    settings = multi.Settings(
        samples=args.samples,
        warmup=args.warmup,
        min_sample_ms=args.min_sample_ms,
        max_batch=args.max_batch,
        filters=filters,
        heap=args.heap,
    )
    try:
        results = multi.run_passes(matrix, executor, runners, settings, modes, sizes, output)
    finally:
        executor.shell(f"rm -rf {shlex.quote(executor.root)}", check=False)
    multi.write_merged_outputs(matrix, output, PLATFORM, results)

    build_info = next(output.glob("passes/*/*/opencv_build_info.txt"), None)
    if build_info is not None:
        shutil.copy2(build_info, output / "opencv_build_info.txt")
    reference = args.opencv_install / "eidos-reference-provenance.txt"
    info = {
        **multi.common_provenance(),
        "platform": PLATFORM,
        "host": args.host,
        "cpu_model": facts.get("cpu_model", "unknown"),
        "board_model": facts.get("model", ""),
        "kernel": facts.get("kernel", ""),
        "machine": facts.get("machine", ""),
        "board": facts,
        "cxx": multi.tool_version([toolchain["EIDOS_AARCH64_CXX"], "--version"]),
        "opencv_install": str(args.opencv_install),
        "opencv_reference_provenance": reference.read_text() if reference.is_file() else "",
        "opencv_build_info_file": "opencv_build_info.txt" if build_info else "",
        "compile_cpp": commands["compile_cpp"],
        "build_rust": {key: value for key, value in commands.items() if key != "compile_cpp"},
        "eidos_implementations": {name: runner.eidos_implementation for name, runner in runners.items()},
        "eidos_heap_build": GNU if args.heap else "",
        "eidos_timing_build": MUSL,
        "thread_modes": [mode.__dict__ for mode in modes],
        "sizes": [
            {"label": size.label, "width": size.width, "height": size.height, "canonical": size.canonical}
            for size in sizes
        ],
        "samples": args.samples,
        "warmup": args.warmup,
        "min_sample_ms": args.min_sample_ms,
        "max_batch": args.max_batch,
        "smoke": args.smoke,
        "heap": args.heap,
        "filters": filters,
        "cpu_affinity": "unset (no taskset on the board)",
    }
    multi.write_platform_json(output / "platform.json", info)
    multi.write_artifact_manifest(matrix, output)
    print(f"Report: {output / 'benchmark_report.md'}")
    print(f"Cells:  {output / 'cell_summary.csv'}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
