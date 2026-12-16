#!/usr/bin/env python3
"""Eidos acceleration inventory: every accelerated op on every backend.

Writes Eidos's tables in the shared acceleration inventory (daedalus-accel):
`crates/accel-registry/src/tables.rs`, one `Op` per op and one `Kernel` per
op and backend, from the families in `docs/accel/eidos-ops.toml` and a scan
of the code. Each backend's entry is implemented (with its kernel source and
the test that checks it against scalar), a gap, impossible or not
data-parallel. This script never decides `pass`: conformance tests record CI
evidence through `daedalus_accel::conform`, and Daedalus's `accel-matrix`
renders docs/backend-matrix.{md,csv} from the registry dump and that evidence
(`scripts/ci-accel.sh` runs every backend lane and then renders).

Kernels are found in the code, not written down. The script walks every
crate's module tree from `lib.rs`, carrying each `mod` declaration's `cfg`
down to the files below it, and evaluates every `cfg` under one build per
backend:

| Backend | Build | Baseline (same target, no backend feature) |
| --- | --- | --- |
| x86 | x86_64, feature `x86` | x86_64 |
| neon | aarch64, feature `neon` | aarch64 |
| armv7 | arm (Linux), feature `neon` | arm |
| rvv | riscv64, feature `rvv` | riscv64 |
| gpu | x86_64, feature `gpu` | x86_64 |

A file is a kernel file of a backend when it compiles in that build and not
in its baseline, or holds code that does (a `cfg` true in the build and
false in its baseline, the backend's intrinsics, or `vsetvli` assembly).
Kernels generic over `eidos_frame::vector`'s lane types run on the layer's
AVX2/SSE2, aarch64 NEON, armv7 NEON and RVV forms, so they count for those
four; the layer has no GPU form. GPU kernels are the WGSL shaders and the
host code that compiles only with `gpu`.

Which op of a family a backend serves comes from the route telemetry ledger
(docs/backend-coverage.csv: x86 and neon) where the op is observed there,
from the manifest's `<backend>_ops` lists otherwise, for armv7 from the
neon cell plus armv7 kernel files in the family, and for rvv from the
`rvv_ops` list plus, for the other ops, the neon cell and a vector-layer file
in the family (the layer's RVV lanes run what its NEON lanes run). An op with
no kernel of its own whose work runs on other families' RVV kernels names
those families in `rvv_via.<op>`; their RVV files are its sources. An op
whose neon64 kernel is the scalar code as LLVM vectorizes it (a hand form
lost) names that code in `neon_compiler.<op> = { symbol, source }`: the
cell's source is `source`, and its `symbol` goes to the asm check. An op
whose whole work on a backend is one slice copy names that backend in
`platform_ops.<op>` and the copy's call in `platform_calls.<op>`: the cell is
`platform` (no kernel of Eidos's own to write, the platform memcpy does the
work), counted apart from gaps; the registry has no such status, so its row
is a `Gap` whose reason says so.

Tests are found the same way, in the family's files and `tests` globs: a test
compiled only in a backend's build checks that backend; an ungated test whose
name says it compares against a reference (`COMPARISON`) checks every
backend the family has a kernel for, since the lanes run the crate's tests in
each backend build; `named_tests` adds tests elsewhere. A cell's test link
is only what `[op_tests]` pins for that op and backend (the tests that record
its conform evidence): a family's other tests do not stand in for an op they
never call, so a sibling op without its own test shows as kernel, no test.

`check` (CI) fails when a kernel file is claimed by no family, a claim
matches nothing, a family marks a backend impossible while its own files hold
a kernel for it, a listed or named test does not exist, or the tables are
stale. So a kernel on any backend needs a row before it lands.

It also fails when a hot per-frame file is claimed by no family. The hot
files are a measurement, not a guess: `docs/accel/hot-files.toml` lists the
self cost per frame of every Eidos source file in a reference pipeline
profile (`hot` regenerates it from two callgrind runs of different lengths,
so setup cost cancels out). A file at or above the list's `threshold` needs a
family that claims it, or an entry in `waived` that says why no op covers it
yet.

    scripts/accel_inventory.py write [--csv]  # the tables (and docs/accel/*.csv)
    scripts/accel_inventory.py check          # CI
    scripts/accel_inventory.py files          # kernel files and their backends
    scripts/accel_inventory.py totals         # planning totals and the gaps
    scripts/accel_inventory.py hot LONG SHORT FRAMES  # hot-files.toml from callgrind
"""

from __future__ import annotations

import argparse
import csv
import fnmatch
import io
import pathlib
import re
import sys
import tomllib
from collections import defaultdict
from dataclasses import dataclass, field

ROOT = pathlib.Path(__file__).resolve().parents[1]
CRATES = ROOT / "crates"
MANIFEST = ROOT / "docs/accel/eidos-ops.toml"
HOT_FILES = ROOT / "docs/accel/hot-files.toml"
HARNESS_CRATES = ("benches", "test-fixtures")
LEDGER = ROOT / "docs/backend-coverage.csv"
OUT_OPS = ROOT / "docs/accel/eidos-ops.csv"
OUT_KERNELS = ROOT / "docs/accel/eidos-kernels.csv"
# ISA-extension candidates and the V3D status per op, until the shared
# registry carries them (Kernel.extensions / Op.extension_candidates).
OUT_CANDIDATES = ROOT / "docs/accel/eidos-candidates.csv"
REPO = "eidos"

BACKENDS = ("scalar", "x86", "neon", "armv7", "rvv", "gpu")
VECTOR_BACKENDS = ("x86", "neon", "armv7", "rvv")
# Crates whose sources are tools, not library kernels.
SKIP_CRATES = {"benches", "nostd-smoke", "macros", "test-fixtures", "accel-registry"}

# Test names that say the test compares a path against a reference.
COMPARISON = re.compile(
    r"scalar|reference|portable|naive|backend|vector|lanes|simd|neon|x86|rvv|armv7|"
    r"avx|sse|kernel|fallback|exact|byte_for_byte|bit_for_bit|twin|identical|bitwise"
)


@dataclass(frozen=True)
class Lane:
    arch: str
    features: frozenset[str]
    os: str = "linux"
    test: bool = False

    def with_test(self) -> "Lane":
        return Lane(self.arch, self.features, self.os, True)


def lane(arch: str, *features: str) -> Lane:
    return Lane(arch, frozenset(("std",) + features))


LANES = {
    # aruco: eidos-draw's functional feature (the detection drawers), no kernel.
    "scalar": (lane("x86_64", "aruco"), lane("x86_64")),
    "x86": (lane("x86_64", "x86"), lane("x86_64")),
    "neon": (lane("aarch64", "neon"), lane("aarch64")),
    "armv7": (lane("arm", "neon"), lane("arm")),
    "rvv": (lane("riscv64", "rvv"), lane("riscv64")),
    "gpu": (lane("x86_64", "gpu"), lane("x86_64")),
}

INTRINSICS = {
    "x86": re.compile(r"core::arch::x86|std::arch::x86|\b_mm(256)?_\w+\("),
    "neon": re.compile(r"core::arch::aarch64|std::arch::aarch64|\bv(ld|st)1q?_[us]\d+\("),
    "armv7": re.compile(r"eidos_frame::armv7|crate::armv7|\bneon_ready\("),
    "rvv": re.compile(r"\bvsetvli\b"),
}
# Kernels written once over eidos_frame::vector's lane types.
VECTOR_LAYER = re.compile(
    r"\b(U8x|I16x|I32x|F32x|U16x)\b|vector::dispatch|\bdispatch_vector\b|eidos_frame::vector"
)


# ---------------------------------------------------------------- cfg


def _split_args(text: str) -> list[str]:
    out, depth, start, quote = [], 0, 0, False
    for i, ch in enumerate(text):
        if ch == '"':
            quote = not quote
        elif quote:
            continue
        elif ch == "(":
            depth += 1
        elif ch == ")":
            depth -= 1
        elif ch == "," and depth == 0:
            out.append(text[start:i])
            start = i + 1
    out.append(text[start:])
    return [part.strip() for part in out if part.strip()]


def cfg_eval(expr: str, lane: Lane) -> bool:
    """Evaluates one `cfg` predicate. Unknown keys are false."""
    expr = expr.strip()
    m = re.fullmatch(r"(all|any|not)\s*\((.*)\)", expr, re.S)
    if m:
        args = _split_args(m.group(2))
        if m.group(1) == "all":
            return all(cfg_eval(a, lane) for a in args)
        if m.group(1) == "any":
            return any(cfg_eval(a, lane) for a in args)
        return not cfg_eval(args[0], lane) if args else True
    m = re.fullmatch(r'(\w+)\s*=\s*"([^"]*)"', expr)
    if m:
        key, value = m.groups()
        if key == "feature":
            return value in lane.features
        if key == "target_arch":
            return value == lane.arch
        if key == "target_os":
            return value == lane.os
        if key == "target_pointer_width":
            return value == ("32" if lane.arch == "arm" else "64")
        if key == "target_feature":
            return {
                "x86_64": value in ("sse", "sse2"),
                "aarch64": value == "neon",
            }.get(lane.arch, False)
        if key == "target_endian":
            return value == "little"
        return False
    if expr == "test":
        return lane.test
    if expr in ("unix", "debug_assertions"):
        return True
    return False  # miri, windows, doc, unknown idents


def cfgs_hold(cfgs: tuple[str, ...], lane: Lane) -> bool:
    return all(cfg_eval(c, lane) for c in cfgs)


ATTR = r"#!?\[(?:[^\[\]\"]|\"[^\"]*\"|\[[^\]]*\])*\]"
MOD_DECL = re.compile(
    rf"((?:{ATTR}\s*)*)(?:pub(?:\s*\([^)]*\))?\s+)?mod\s+(r#)?(\w+)\s*(;|\{{)"
)
INCLUDE = re.compile(rf"((?:{ATTR}\s*)*)include!\(\s*\"([^\"]+)\"\s*\)")
CFG_ATTR = re.compile(r"#\[cfg\((.*)\)\]\s*$", re.S)
PATH_ATTR = re.compile(r'#\[path\s*=\s*"([^"]+)"\]')
ANY_CFG = re.compile(r"(?:#\[cfg|cfg!|#\[cfg_attr)\s*\(")
TEST_FN = re.compile(
    rf"((?:{ATTR}\s*)*)(?:pub(?:\s*\([^)]*\))?\s+)?(?:async\s+)?fn\s+(\w+)"
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", lambda m: "\n" * m.group(0).count("\n"), text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def attrs_cfgs(attrs: str) -> tuple[str, ...]:
    out = []
    for a in re.findall(ATTR, attrs):
        m = CFG_ATTR.match(a)
        if m and not a.startswith("#!"):
            out.append(m.group(1))
    return tuple(out)


def balanced(text: str, start: int) -> int:
    """Index after the `)` closing the `(` at `start`."""
    depth = 0
    for i in range(start, len(text)):
        if text[i] == "(":
            depth += 1
        elif text[i] == ")":
            depth -= 1
            if depth == 0:
                return i + 1
    return len(text)


def brace_end(text: str, start: int) -> int:
    """Index after the `}` closing the `{` at `start` (strings ignored)."""
    depth, i, n = 0, start, len(text)
    while i < n:
        ch = text[i]
        if ch == '"':
            i += 1
            while i < n and text[i] != '"':
                i += 2 if text[i] == "\\" else 1
        elif ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
            if depth == 0:
                return i + 1
        i += 1
    return n


@dataclass
class Test:
    name: str
    path: str  # file, relative to crates/
    cfgs: tuple[str, ...]


@dataclass
class SourceFile:
    path: str  # relative to crates/
    cfgs: tuple[str, ...]
    lines: int = 0
    kernels: set[str] = field(default_factory=set)
    vector_layer: bool = False
    tests: list[Test] = field(default_factory=list)

    @property
    def is_test(self) -> bool:
        return not cfgs_hold(self.cfgs, LANES["scalar"][0]) and cfgs_hold(
            self.cfgs, LANES["scalar"][0].with_test()
        )


def compiled_in(cfgs: tuple[str, ...], backend: str, *, test: bool = True) -> bool:
    """Whether code under `cfgs` builds in the backend's lane and not in its baseline."""
    on, off = LANES[backend]
    if test:
        on, off = on.with_test(), off.with_test()
    return cfgs_hold(cfgs, on) and not cfgs_hold(cfgs, off)


def builds_in(cfgs: tuple[str, ...], backend: str) -> bool:
    return cfgs_hold(cfgs, LANES[backend][0].with_test())


def inline_mod_spans(text: str) -> list[tuple[int, int, tuple[str, ...]]]:
    spans = []
    for m in MOD_DECL.finditer(text):
        if m.group(4) == "{":
            open_at = m.end() - 1
            spans.append((open_at, brace_end(text, open_at), attrs_cfgs(m.group(1))))
    return spans


def scan_file(sf: SourceFile, text: str) -> None:
    sf.lines = text.count("\n") + 1
    code = strip_comments(text)
    spans = inline_mod_spans(code)

    def enclosing(pos: int) -> tuple[str, ...]:
        out: tuple[str, ...] = ()
        for start, end, cfgs in spans:
            if start <= pos < end:
                out += cfgs
        return out

    for backend in BACKENDS[1:]:
        if not builds_in(sf.cfgs, backend):
            continue
        if compiled_in(sf.cfgs, backend):
            sf.kernels.add(backend)
            continue
        for m in ANY_CFG.finditer(code):
            open_at = m.end() - 1
            expr = code[open_at + 1 : balanced(code, open_at) - 1]
            if m.group(0).startswith("#[cfg_attr"):
                expr = _split_args(expr)[0] if _split_args(expr) else ""
            cfgs = sf.cfgs + enclosing(m.start()) + (expr,)
            if compiled_in(cfgs, backend):
                sf.kernels.add(backend)
                break
        if backend in INTRINSICS and INTRINSICS[backend].search(code):
            sf.kernels.add(backend)
    if VECTOR_LAYER.search(code) and not sf.path.startswith("frame/src/vector/"):
        sf.vector_layer = True
    for m in TEST_FN.finditer(code):
        attrs = m.group(1)
        if not re.search(r"#\[(tokio::)?test\]", attrs):
            continue
        cfgs = sf.cfgs + enclosing(m.start()) + attrs_cfgs(attrs)
        sf.tests.append(Test(m.group(2), sf.path, cfgs))


def child_path(parent: pathlib.Path, name: str, path_attr: str | None) -> pathlib.Path | None:
    if parent.name in ("lib.rs", "mod.rs", "main.rs"):
        base = parent.parent
    else:
        base = parent.parent / parent.stem
    if path_attr:
        p = (parent.parent / path_attr) if parent.name in ("lib.rs", "mod.rs") else (base / path_attr)
        return p if p.exists() else None
    for cand in (base / f"{name}.rs", base / name / "mod.rs"):
        if cand.exists():
            return cand
    return None


def walk(root_file: pathlib.Path, cfgs: tuple[str, ...], files: dict[str, SourceFile]) -> None:
    rel = str(root_file.relative_to(CRATES))
    if rel in files:
        return
    sf = SourceFile(rel, cfgs)
    files[rel] = sf
    text = root_file.read_text(errors="ignore")
    scan_file(sf, text)
    code = strip_comments(text)
    spans = inline_mod_spans(code)

    def enclosing(pos: int) -> tuple[str, ...]:
        return tuple(c for start, end, cs in spans if start <= pos < end for c in cs)

    def mod_dir(pos: int) -> pathlib.Path:
        # `mod a { mod b; }` resolves b under a/.
        base = root_file if root_file.name in ("lib.rs", "mod.rs") else root_file.parent / root_file.stem / "x.rs"
        names = []
        for m in MOD_DECL.finditer(code):
            if m.group(4) == "{":
                open_at = m.end() - 1
                if open_at < pos < brace_end(code, open_at):
                    names.append(m.group(3))
        p = base.parent
        for n in names:
            p = p / n
        return p / "mod.rs"

    for m in MOD_DECL.finditer(code):
        if m.group(4) != ";":
            continue
        attrs = m.group(1)
        pa = PATH_ATTR.search(attrs)
        parent = root_file
        if enclosing(m.start()) or any(s < m.start() < e for s, e, _ in spans):
            parent = mod_dir(m.start())
        child = child_path(parent, m.group(3), pa.group(1) if pa else None)
        if child is None:
            continue
        walk(child, cfgs + enclosing(m.start()) + attrs_cfgs(attrs), files)
    for m in INCLUDE.finditer(code):
        target = root_file.parent / m.group(2)
        if target.exists() and target.suffix == ".rs":
            walk(target, cfgs + enclosing(m.start()) + attrs_cfgs(m.group(1)), files)


def scan_crates() -> dict[str, SourceFile]:
    files: dict[str, SourceFile] = {}
    for crate in sorted(p for p in CRATES.iterdir() if p.is_dir()):
        if crate.name in SKIP_CRATES:
            continue
        lib = crate / "src/lib.rs"
        if lib.exists():
            walk(lib, (), files)
        for tests_dir in ("tests",):
            for t in sorted((crate / tests_dir).glob("*.rs")):
                walk(t, ("test",), files)
    for wgsl in sorted(CRATES.rglob("*.wgsl")):
        rel = str(wgsl.relative_to(CRATES))
        sf = SourceFile(rel, ('feature = "gpu"',), wgsl.read_text().count("\n") + 1, {"gpu"})
        files[rel] = sf
    return files


def kernel_backends(sf: SourceFile) -> set[str]:
    out = set(sf.kernels)
    if sf.vector_layer and not sf.is_test:
        out |= set(VECTOR_BACKENDS)
    return out



# ---------------------------------------------------------------- inventory

# The shared registry's backend names (daedalus-accel).
REGISTRY_BACKEND = {
    "scalar": "Scalar",
    "x86": "X86Avx2",
    "neon": "Neon64",
    "armv7": "Neon32",
    "rvv": "Rvv",
    "gpu": "Gpu",
}
LEDGER_AXIS = {"x86": "x86", "neon": "neon"}
CPU_SIMD = ("x86", "neon", "armv7", "rvv")


def glob_match(path: str, pattern: str) -> bool:
    if pattern.endswith("/**"):
        return path.startswith(pattern[:-2])
    return fnmatch.fnmatchcase(path, pattern)


def load_manifest() -> dict:
    with MANIFEST.open("rb") as f:
        return tomllib.load(f)


def resolve_reason(manifest: dict, reason: str) -> str:
    if reason.startswith("@"):
        return manifest["plans"][reason[1:]]
    return reason


def load_ledger() -> dict[tuple[str, str], dict[str, set[str]]]:
    """(crate, op) -> axis -> statuses seen."""
    out: dict[tuple[str, str], dict[str, set[str]]] = defaultdict(lambda: defaultdict(set))
    if LEDGER.exists():
        for row in csv.DictReader(LEDGER.open()):
            out[(row["crate"], row["operation"])][row["axis"]].add(row["status"])
    return out


@dataclass
class Cell:
    op: str
    crate: str
    family: str
    backend: str
    cell: str
    reason: str = ""
    evidence: str = ""
    sources: list[str] = field(default_factory=list)
    tests: list[str] = field(default_factory=list)
    # Ungated comparison tests (they run in every build, portable SIMD too).
    generic: list[str] = field(default_factory=list)
    lines: int = 0


def family_files(fam: dict, files: dict[str, SourceFile], key: str) -> list[SourceFile]:
    pats = fam.get(key, [])
    return [sf for sf in files.values() if any(glob_match(sf.path, p) for p in pats)]


def tests_for(fam_files: list[SourceFile], backend: str, kernel: bool) -> list[Test]:
    out = []
    for sf in fam_files:
        for t in sf.tests:
            if not builds_in(t.cfgs, backend if backend != "scalar" else "scalar"):
                continue
            if backend == "scalar":
                out.append(t)
            elif compiled_in(t.cfgs, backend):
                out.append(t)
            elif kernel and cfgs_hold(t.cfgs, LANES["scalar"][0].with_test()) and COMPARISON.search(t.name):
                out.append(t)
    return out


def op_tokens(op: str, fam: dict) -> list[str]:
    hint = fam.get("op_dirs", {}).get(op)
    words = [w for w in op.split("_") if len(w) > 2 and w not in ("the", "and", "luma", "rgb")]
    return ([hint] if hint else []) + words


def rank_sources(srcs: list[SourceFile], op: str, fam: dict, backend: str | None = None) -> list[SourceFile]:
    toks = op_tokens(op, fam)

    def score(sf: SourceFile) -> tuple:
        path = "/" + sf.path
        dedicated = bool(backend and re.search(
            rf"/({backend}|{backend}_impl|{'x86_impl' if backend == 'x86' else 'neon_impl' if backend in ('neon', 'armv7') else backend})[./]", path))
        # A backend directory's files are often `include!`d into one module,
        # so only some of them hold the entry points dispatch code calls; the
        # rest are kernels those call. Rank a file with entry points (`pub
        # fn`) ahead of a larger one without, or the op's wiring is lost when
        # an inner kernel file outgrows the entry file.
        entry = dedicated and backend in CPU_SIMD and bool(FN_DEF.search(code_of(sf.path)))
        return (-sum(t in path for t in toks), -dedicated, -entry, -sf.lines)

    return sorted(srcs, key=score)


def rank_tests(tests: list[Test], backend: str, op: str, fam: dict, sources: list[str]) -> list[Test]:
    toks = op_tokens(op, fam)
    dirs = {s.rsplit("/", 1)[0].removeprefix("crates/") for s in sources[:1]}

    def score(t: Test) -> tuple:
        gated = backend != "scalar" and compiled_in(t.cfgs, backend)
        near = any(t.path.startswith(d) for d in dirs)
        named = sum(w in t.name or w in t.path for w in toks)
        return (-gated, -named, -near, -bool(COMPARISON.search(t.name)), t.path, t.name)

    return sorted(tests, key=score)


def named_test_exists(spec: str, files: dict[str, SourceFile]) -> bool:
    path, _, name = spec.rpartition("::")
    sf = files.get(path)
    return sf is not None and any(t.name == name for t in sf.tests)


def scalar_lane_tests(manifest: dict, op_id: str, files: dict[str, SourceFile]) -> list[str]:
    """The op's `[op_tests]` pins (every backend's) that build in the scalar lane."""
    out: list[str] = []
    for specs in manifest.get("op_tests", {}).get(op_id, {}).values():
        for spec in specs:
            path, _, name = spec.rpartition("::")
            sf = files.get(path)
            test = next((t for t in sf.tests if t.name == name), None) if sf else None
            if test and cfgs_hold(test.cfgs, LANES["scalar"][0].with_test()) and spec not in out:
                out.append(spec)
    return sorted(out)


# ---------------------------------------------------------------- wired

# Function names too generic to stand for a kernel entry.
GENERIC_FNS = {
    "new", "run", "has", "get", "set", "len", "from", "into", "load", "store", "available",
    "default", "fmt", "next", "apply", "call", "main", "with", "map", "is_empty", "clone",
    "width", "height", "reset", "clear", "push", "finish", "begin", "end", "row", "rows",
}
FN_DEF = re.compile(
    r"^\s*pub(?:\([^)]*\))?\s+(?:const\s+)?(?:unsafe\s+)?(?:extern\s+\"C\"\s+)?fn\s+(\w+)", re.M
)
# Backend kernel files (a dispatch call site is outside them).
BACKEND_FILE = re.compile(r"/(x86|neon|armv7|rvv|gpu|x86_impl|neon_impl|armv7_impl|rvv_impl|avx2|sse2)[./]")
_CODE: dict[str, str] = {}


def code_of(rel: str) -> str:
    """A source file without its test module (the text after the first `#[cfg(test)]`)."""
    if rel not in _CODE:
        text = (CRATES / rel).read_text(errors="ignore")
        cut = text.find("#[cfg(test)]")
        _CODE[rel] = text if cut < 0 else text[:cut]
    return _CODE[rel]


def kernel_primary(c: Cell, files: dict[str, SourceFile]) -> str | None:
    """The cell's kernel file as `registry_rows` names it: the dedicated backend file, else the largest."""
    srcs = [s.removeprefix("crates/") for s in c.sources if s.removeprefix("crates/") in files]
    ded = [s for s in srcs if re.search(rf"/({c.backend}|{c.backend}_impl|x86_impl|neon_impl|armv7|rvv)[./]", "/" + s)]
    return (ded or sorted(srcs, key=lambda s: -files[s].lines) or [None])[0]


def call_site(defs: list[str], exclude: str, scope: list[str], op: str, prefer: str) -> tuple[str, str] | None:
    """The best call of one of `defs` (a kernel file's public functions) in the
    `scope` files outside `exclude` and the backend kernel files: `(path, call
    text)`. A call counts when it is qualified by a module (`rvv::f(`) or the
    function's name shares a word with the op; method calls do not count."""
    toks = [t for t in op_tokens(op, {}) if len(t) > 3]
    names = [n for n in set(defs) if len(n) > 3 and n not in GENERIC_FNS and not n.startswith("test")]
    if not names:
        return None
    pat = re.compile(r"(?<![.\w])((?:\w+::)*)(" + "|".join(map(re.escape, sorted(names))) + r")\s*(?:::<[^>()]*>)?\s*\(")
    best = None
    for rel in scope:
        if rel == exclude or BACKEND_FILE.search("/" + rel) or re.search(r"/tests?(/|\.rs$)|_tests?\.rs$", rel):
            continue
        text = code_of(rel)
        for m in pat.finditer(text):
            if re.search(r"\bfn\s+$", text[max(0, m.start() - 8):m.start()]):
                continue
            qual = m.group(1).rstrip(":").split("::")[-1] if m.group(1) else ""
            if qual and not qual.islower():
                continue  # a type's associated function, not a kernel module's
            named = sum(t in m.group(2) for t in toks)
            if not qual and not named:
                continue
            call = f"{qual}::{m.group(2)}" if qual else f"{m.group(2)}("
            score = 3 * named + sum(t in rel for t in toks) + (2 if qual else 0) + (3 if f"crates/{rel}" == prefer else 0)
            key = (-score, rel, call)
            if best is None or key < best:
                best = key
    return (f"crates/{best[1]}", best[2]) if best else None


def wired_sites(cells: list[Cell], ops: list[dict], files: dict[str, SourceFile], manifest: dict) -> dict[str, list[tuple[str, str]]]:
    """Each op's call sites for the `wired` column, derived from the code.

    For every CPU SIMD backend with a kernel, the call of one of its kernel
    file's functions from the dispatch code (the family's files first, then
    the crate's); an op lists its sites only when every such backend has
    one (a kernel of another crate that its dispatch reaches without a
    call of the kernel file is left out). An op with no SIMD kernel lists the call of its public scalar entry
    (`fn <op>`) from outside its own file, anywhere in the workspace. The
    manifest's `wired_ops.<op>` (a family key, `[[path, call], ...]`)
    overrides the derivation."""
    fams = {f["id"]: f for f in manifest["family"]}
    by_op: dict[str, list[Cell]] = defaultdict(list)
    for c in cells:
        by_op[c.op].append(c)
    code_files = [rel for rel, sf in files.items() if not sf.is_test and rel.endswith(".rs")]
    out: dict[str, list[tuple[str, str]]] = {}
    for o in ops:
        fam = fams[o["family"]]
        name = o["id"].split(".", 2)[2]
        given = fam.get("wired_ops", {}).get(name)
        if given:
            out[o["id"]] = [(p, c) for p, c in given]
            continue
        crate = o["crate"].removeprefix("eidos-")
        family = [sf.path for sf in family_files(fam, files, "claims") if sf.path in code_files]
        in_crate = [rel for rel in code_files if rel.startswith(f"{crate}/src/")]
        sites: list[tuple[str, str]] = []
        complete = True
        for c in by_op[o["id"]]:
            if c.backend not in CPU_SIMD or c.cell in ("gap", "impossible", "platform") or not c.sources:
                continue
            primary = kernel_primary(c, files)
            if primary is None:
                continue
            defs = FN_DEF.findall(code_of(primary))
            site = (call_site(defs, primary, family, name, o["scalar"])
                    or call_site(defs, primary, in_crate, name, o["scalar"]))
            if site is None and not primary.startswith(f"{crate}/"):
                # A kernel of another crate (`rvv_via`) reached through that
                # crate's own dispatch, not a call of its kernel file: the
                # op's other backends' sites stand for it.
                continue
            if site is None:
                complete = False
                break
            if site not in sites:
                sites.append(site)
        if not complete:
            continue
        if not sites:
            home = [rel for rel in in_crate if len(name) > 5 and re.search(rf"\bfn\s+{re.escape(name)}\b", code_of(rel))]
            for rel in home:
                site = call_site([name], rel, code_files, name, "")
                if site:
                    sites.append(site)
                    break
        if sites:
            out[o["id"]] = sites
    return out


def build() -> tuple[list[Cell], list[dict], list[str], dict[str, SourceFile]]:
    manifest = load_manifest()
    files = scan_crates()
    ledger = load_ledger()
    errors: list[str] = []
    cells: list[Cell] = []
    ops: list[dict] = []

    claimed: set[str] = set()
    for fam in manifest["family"]:
        for pat in fam.get("claims", []) + fam.get("tests", []) + fam.get("gpu_claims", []):
            hits = [p for p in files if glob_match(p, pat)]
            if not hits:
                errors.append(f"{fam['id']}: claim {pat!r} matches no source file")
            claimed.update(hits)
    for sf in files.values():
        if not sf.is_test and kernel_backends(sf) and sf.path not in claimed:
            errors.append(
                f"{sf.path}: kernel file ({','.join(sorted(kernel_backends(sf)))}) claimed by no family in {MANIFEST.relative_to(ROOT)}"
            )

    errors += hot_file_errors(manifest, files)

    for fam in manifest["family"]:
        if fam.get("infrastructure"):
            continue
        crate = fam["crate"]
        src = [sf for sf in family_files(fam, files, "claims") if not sf.is_test]
        test_files = family_files(fam, files, "claims") + family_files(fam, files, "tests")
        evidence = {b: [sf for sf in src if b in kernel_backends(sf)] for b in BACKENDS[1:]}
        evidence["gpu"] += [sf for sf in family_files(fam, files, "gpu_claims") if "gpu" in sf.kernels]
        impossible = fam.get("impossible", {})
        plan = fam.get("plan", {})
        plan_skip = fam.get("plan_skip", {})
        for b, reason in impossible.items():
            if evidence.get(b):
                errors.append(f"{fam['id']}: {b} marked impossible but {evidence[b][0].path} has a {b} kernel")
        for b, specs in fam.get("named_tests", {}).items():
            for spec in specs:
                if not named_test_exists(spec, files):
                    errors.append(f"{fam['id']}: named test {spec} not found")
        fam_evidence = evidence
        for op in fam["ops"]:
            # Per op: an `rvv_via` / `neon_via` op adds other families' files to its own
            # evidence only, not to the ops after it.
            evidence = dict(fam_evidence)
            op_id = f"{REPO}.{crate}.{op}"
            ops.append({"id": op_id, "crate": f"eidos-{crate}", "family": fam["id"], "summary": fam["summary"],
                        "scalar": f"crates/{src[0].path}" if src else ""})
            led = ledger.get((crate, op), {})
            impl: dict[str, bool] = {}
            for b in BACKENDS[1:]:
                listed = fam.get(f"{b}_ops")
                via = fam.get(f"{b}_via", {}).get(op) if b in ("rvv", "neon") else None
                if via:
                    # An op with no kernel of its own whose work runs on other
                    # families' kernels (`rvv_via.<op>` / `neon_via.<op>`: their ids).
                    fams = {f["id"]: f for f in manifest["family"]}
                    via_files = []
                    for fid in via:
                        if fid not in fams:
                            errors.append(f"{op_id}: {b}_via names unknown family {fid}")
                            continue
                        via_src = [sf for sf in family_files(fams[fid], files, "claims") if not sf.is_test]
                        found = [sf for sf in via_src if b in kernel_backends(sf)]
                        if not found:
                            errors.append(f"{op_id}: {b}_via family {fid} has no {b} kernel file")
                        via_files += found
                    evidence[b] = evidence[b] + [sf for sf in via_files if sf not in evidence[b]]
                    impl[b] = bool(via_files)
                elif b == "rvv":
                    dedicated = listed is not None and op in listed
                    if dedicated and not evidence[b]:
                        errors.append(f"{op_id}: listed in {b}_ops but the family has no {b} kernel file")
                    # `neon_own_ops`: ops whose NEON cell is a NEON-only kernel, not the
                    # vector layer, so it implies no RVV (or armv7) form.
                    vector = (
                        impl.get("neon", False)
                        and op not in fam.get("neon_own_ops", [])
                        and any(sf.vector_layer for sf in evidence[b])
                    )
                    # `rvv_wide_ops`: ops whose vector form in an rvv build is
                    # `wide` (eidos_frame::row_kernels::simd), not the RVV lanes.
                    if op in fam.get("rvv_wide_ops", {}):
                        vector = False
                    impl[b] = (dedicated and bool(evidence[b])) or vector
                elif listed is not None:
                    impl[b] = op in listed and bool(evidence[b])
                    if op in listed and not evidence[b]:
                        errors.append(f"{op_id}: listed in {b}_ops but the family has no {b} kernel file")
                elif b in LEDGER_AXIS and led.get(LEDGER_AXIS[b]):
                    impl[b] = "covered" in led[LEDGER_AXIS[b]] and bool(evidence[b])
                elif b == "armv7":
                    impl[b] = (
                        impl.get("neon", False)
                        and op not in fam.get("neon_own_ops", [])
                        and bool(evidence["armv7"])
                    )
                elif b in ("rvv", "gpu"):
                    impl[b] = False
                else:
                    impl[b] = bool(evidence[b])
            for b in BACKENDS:
                reason = fam.get("impossible_ops", {}).get(op, {}).get(b) or impossible.get(b)
                if b == "rvv" and op in fam.get("rvv_wide_ops", {}) and not impl[b]:
                    planned = fam["rvv_wide_ops"][op]
                else:
                    planned = None
                planned = planned or fam.get("plan_ops", {}).get(op, {}).get(b) or (
                    plan.get(b) if b not in plan_skip.get(op, []) else None
                )
                c = Cell(op_id, crate, fam["id"], b, "")
                if b == "scalar":
                    has_kernel = True
                    plain = [sf for sf in src if not kernel_backends(sf)] or src
                    c.sources = [f"crates/{sf.path}" for sf in rank_sources(plain, op, fam)[:1]]
                else:
                    has_kernel = impl[b]
                    c.sources = [f"crates/{sf.path}" for sf in rank_sources(evidence[b], op, fam, b)] if has_kernel else []
                    c.lines = sum(sf.lines for sf in evidence[b]) if has_kernel else 0
                if reason and not has_kernel:
                    c.cell, c.reason = "impossible", resolve_reason(manifest, reason)
                    cells.append(c)
                    continue
                platform = fam.get("platform_ops", {}).get(op, {}).get(b)
                if platform:
                    if has_kernel:
                        errors.append(f"{op_id}: {b} marked platform but has a kernel")
                    calls = fam.get("platform_calls", {}).get(op, [])
                    if not calls:
                        errors.append(f"{op_id}: platform_ops without platform_calls")
                    for path, call in calls:
                        if call not in code_of(path.removeprefix("crates/")):
                            errors.append(f"{op_id}: platform_calls: {call!r} not in {path}")
                    if not has_kernel:
                        c.cell, c.reason = "platform", resolve_reason(manifest, platform)
                        cells.append(c)
                        continue
                if not has_kernel:
                    c.cell = "gap"
                    gpu_reason = "per-pixel or per-element work: possible on the GPU, no kernel yet"
                    c.reason = (resolve_reason(manifest, planned) if planned
                                else gpu_reason if b == "gpu" else "no kernel on this backend yet")
                    cells.append(c)
                    continue
                found = rank_tests(tests_for(test_files, b, has_kernel), b, op, fam, c.sources)
                named = fam.get("named_tests", {}).get(b, [])
                # The tests that record this op's evidence (`[op_tests]`): a family's
                # other tests do not stand in for an op they never call.
                pinned = manifest.get("op_tests", {}).get(op_id, {}).get(b, [])
                for spec in pinned:
                    if not named_test_exists(spec, files):
                        errors.append(f"{op_id} on {b}: op_tests test {spec} not found")
                c.tests = [f"crates/{n}" for n in named] + [f"crates/{n}" for n in pinned]
                if b == "scalar" and not c.tests:
                    # The scalar lane runs the op's conform tests in the portable
                    # build, where every kernel route is scalar: each pinned test
                    # that builds there records the scalar route against its oracle.
                    c.tests = [f"crates/{spec}" for spec in scalar_lane_tests(manifest, op_id, files)][:1]
                c.generic = [f"crates/{t.path}::{t.name}" for t in found
                             if cfgs_hold(t.cfgs, LANES["scalar"][0].with_test()) and COMPARISON.search(t.name)][:1]
                # Pass needs CI evidence (daedalus_accel::conform records,
                # rendered by accel-matrix); here a kernel is only tested or not.
                if c.tests:
                    c.cell, c.evidence = "untested", "test: " + c.tests[0]
                else:
                    c.cell, c.evidence = "untested", "no test compares this backend against scalar"
                cells.append(c)
    return cells, ops, errors, files


def render(cells: list[Cell], ops: list[dict]) -> tuple[str, str]:
    a = io.StringIO()
    w = csv.writer(a, lineterminator="\n")
    w.writerow(["id", "crate", "family", "summary", "scalar"])
    for o in ops:
        w.writerow([o["id"], o["crate"], o["family"], o["summary"], o["scalar"]])
    b = io.StringIO()
    w = csv.writer(b, lineterminator="\n")
    w.writerow(["repo", "op", "backend", "registry_backend", "cell", "reason", "evidence", "source", "test", "lines"])
    for c in cells:
        w.writerow([REPO, c.op, c.backend, REGISTRY_BACKEND[c.backend], c.cell, c.reason, c.evidence,
                    " ".join(c.sources), " ".join(c.tests), c.lines or ""])
    return a.getvalue(), b.getvalue()


# The target hardware that has each extension (Gaia's CPU profiles).
EXTENSION_HARDWARE = {
    "dotprod": "CM5, RK3588S (A76); RK3566 (A55)",
    "fp16": "CM5, RK3588S (A76); RK3566 (A55)",
    "crc32": "CM5, RK3588S (A76); RK3566 (A55); RK3576 (A72+A53); RK3562 (A53)",
    "i8mm": "none of the targets (newer Arm cores only)",
    "sve2": "none of the targets (newer Arm cores only)",
    "zbb": "K230D (C908)",
    "zba": "K230D (C908)",
    "zbs": "K230D (C908)",
}


def extension_hardware(backend: str, ext: str) -> str:
    key = ext.split()[0].split("/")[0]
    if backend == "x86":
        return "desktop and server x86 (runtime-detected)"
    return EXTENSION_HARDWARE.get(key, "")


def render_candidates(cells: list[Cell], manifest: dict) -> str:
    fams = {f["id"]: f for f in manifest["family"]}
    gpu = {c.op: c for c in cells if c.backend == "gpu"}
    out = io.StringIO()
    w = csv.writer(out, lineterminator="\n")
    w.writerow(["op", "kind", "backend", "candidate", "gain_rank", "hardware", "detail"])
    for c in cells:
        if c.backend != "scalar":
            continue
        fam = fams[c.family]
        name = c.op.split(".", 2)[2]
        for b, exts in fam.get("extensions", {}).items():
            for e in exts:
                ext, _, why = e.partition(": ")
                w.writerow([c.op, "extension", b, ext, fam.get("extension_gain", ""), extension_hardware(b, ext), why])
        g = gpu[c.op]
        if g.cell == "impossible":
            v3d, detail = "impossible", g.reason
        elif name in fam.get("v3d_today", []):
            v3d, detail = "runs today", "GPU kernel runs on V3D"
        elif g.cell != "gap":
            v3d, detail = "possible", "GPU kernel exists; not run on V3D yet"
        else:
            v3d, detail = "possible", "no GPU kernel yet; a V3D form would be a fragment pass"
        w.writerow([c.op, "v3d", "gpu", v3d, "", "CM5 (Broadcom V3D, Mesa v3dv)", detail])
    return out.getvalue()


def cmd_write(args: argparse.Namespace) -> int:
    cells, ops, errors, files = build()
    for e in errors:
        print(f"error: {e}", file=sys.stderr)
    a, b = render(cells, ops)
    if args.csv:
        OUT_OPS.write_text(a)
        OUT_KERNELS.write_text(b)
    TABLES.write_text(render_tables(cells, ops, files, load_manifest()))
    OUT_CANDIDATES.write_text(render_candidates(cells, load_manifest()))
    print(f"wrote {TABLES.relative_to(ROOT)} ({len(ops)} ops, {len(cells)} cells)")
    return 1 if errors else 0


def cmd_check(args: argparse.Namespace) -> int:
    cells, ops, errors, files = build()
    tables = render_tables(cells, ops, files, load_manifest())
    if not OUT_CANDIDATES.exists() or OUT_CANDIDATES.read_text() != render_candidates(cells, load_manifest()):
        errors.append(f"{OUT_CANDIDATES.relative_to(ROOT)} is stale: run scripts/accel_inventory.py write")
    if not TABLES.exists() or TABLES.read_text() != tables:
        errors.append(f"{TABLES.relative_to(ROOT)} is stale: run scripts/accel_inventory.py write")
    for e in errors:
        print(f"error: {e}", file=sys.stderr)
    if not errors:
        print(f"accel inventory up to date: {len(ops)} ops, {len(cells)} cells")
    return 1 if errors else 0


def cmd_totals(args: argparse.Namespace) -> int:
    cells, ops, _, _ = build()
    a, b = render(cells, ops)
    rows = list(csv.DictReader(io.StringIO(b)))
    for r in rows:
        if r["cell"] == "untested":
            r["cell"] = "kernel+test" if r["evidence"].startswith("test:") else "kernel, no test"
    kinds = ("kernel+test", "kernel, no test", "gap", "platform", "impossible")
    print("| Backend | cells | " + " | ".join(kinds) + " |")
    print("| --- | ---: | " + " | ".join("---:" for _ in kinds) + " |")
    for b in BACKENDS:
        rs = [r for r in rows if r["backend"] == b]
        print(f"| {b} | {len(rs)} | " + " | ".join(str(sum(r['cell'] == k for r in rs)) for k in kinds) + " |")
    rs = rows
    print(f"| all | {len(rs)} | " + " | ".join(str(sum(r['cell'] == k for r in rs)) for k in kinds) + " |")
    # The in-order core class column (neon64[inorder]) over the ops with a NEON kernel.
    families = {f["id"]: f for f in load_manifest()["family"]}
    neon_ops = sorted(r["op"] for r in rows if r["backend"] == "neon" and r["cell"] in ("kernel+test", "pass"))
    classes = {op: in_order_class(op, families) for op in neon_ops}
    print("\n| Core class | NEON ops | own variant | default kernel (assessed) | gap |")
    print("| --- | ---: | ---: | ---: | ---: |")
    print(f"| neon[inorder] | {len(neon_ops)} | " + " | ".join(
        str(sum(k == want for k in classes.values())) for want in ("variant", "shared", "gap")) + " |")
    # Gaps by crate, with the size of the NEON (else x86) reference.
    manifest = load_manifest()
    files = scan_crates()
    fam_of = {}
    for r in csv.DictReader(io.StringIO(a)):
        fam_of[r["id"]] = r["family"]
    ref_lines = {}
    for fam in manifest["family"]:
        src = [sf for sf in family_files(fam, files, "claims") if not sf.is_test]
        for b in ("neon", "x86"):
            n = sum(sf.lines for sf in src if b in sf.kernels)
            if n:
                ref_lines[fam["id"]] = (b, n)
                break
    for b in BACKENDS[1:]:
        gaps = defaultdict(list)
        for r in rows:
            if r["backend"] == b and r["cell"] == "gap":
                gaps[fam_of[r["op"]]].append(r["op"].split(".", 2)[2])
        if not gaps:
            continue
        print(f"\n## {b} gaps ({sum(len(v) for v in gaps.values())})")
        for fam, opl in sorted(gaps.items()):
            ref = ref_lines.get(fam)
            ref_s = f"{ref[0]} ref {ref[1]} lines" if ref else "no SIMD reference"
            print(f"- {fam} ({len(opl)} ops; {ref_s}): {', '.join(opl)}")
    gaps = defaultdict(list)
    for op, kind in classes.items():
        if kind == "gap":
            gaps[fam_of[op]].append(op.split(".", 2)[2])
    if gaps:
        print(f"\n## neon[inorder] gaps ({sum(len(v) for v in gaps.values())})")
        for fam, opl in sorted(gaps.items()):
            print(f"- {fam} ({len(opl)} ops): {', '.join(opl)}")
    return 0


# ---------------------------------------------------------------- registry

REGISTRY_DIR = ROOT / "crates/accel-registry"
TABLES = REGISTRY_DIR / "src/tables.rs"
# The shared gate's marker scan (daedalus-accel matrix.rs): a file holding one
# of these is a kernel's source or an exemption.
MARKERS = ("core::arch::", "std::arch::", "#[target_feature", "asm!(", "multiversion!",
           "create_compute_pipeline", "create_render_pipeline", "FragmentPass::new(", "@compute")
# CPU core classes whose variants have their own matrix column
# (`Kernel::with_core`): `inorder`, the in-order Cortex-A53/A55 class of
# `eidos_frame::arm_core::CoreClass` (the base neon64 column is the default
# kernels, which the out-of-order class and unknown cores run).
CORE_VARIANTS = ("inorder",)
IN_ORDER_GAP = ("no in-order class assessment yet: the default kernel's hot loop is not yet "
                "modelled on cortex-a55/a53 against cortex-a76 (docs/accel/core-classes.md)")

# GPU variants the conformance harness checks, per op.
GPU_VARIANTS = {
    "eidos.depth.plane_sweep": ("fragment", "compute", "fragment-lines"),
    "eidos.depth.census_transform": ("fragment", "compute", "fragment-lines"),
    "eidos.depth.sgm_aggregate": ("fragment", "compute", "fragment-lines"),
    "eidos.reconstruction.tsdf_integrate": ("fragment", "compute", "fragment-pages", "compute-pages"),
}
NOT_PER_ELEMENT = {
    "vector_layer", "bitset_row_scan", "sparse_lucas_kanade", "corner_subpix",
    "flood_fill_seeded", "flood_fill_luma_tolerance", "approximate_douglas_peucker",
    "contour_perimeter", "contour_area_and_hull",
    "suzuki_abe_external_border_following", "suzuki_abe_ccomp_border_following",
    "suzuki_abe_ccomp_border_following_release_scratch", "link_runs_external_boundaries",
    "link_runs_ccomp_boundaries", "connected_component_boundaries",
    "connected_component_external_boundaries",
}
# The fixed-function column (`fixed_function`): one verdict per op from the
# manifest's `[[fixed_function.class]]` tables (docs/accel/eidos-ops.toml,
# docs/accel/fixed-function-audit.md). `gap` (a unit computes it; the reason
# names the unit and the owner), `npu` (only the K230D KPU could compute it:
# `Status::Deferred`, "NPU, deferred"), `impossible` (no fixed-function unit on
# any target has the operation). `[fixed_function.nodes]` maps a gap op onto
# the Daedalus fixed-function node it lowers onto (`daedalus.image.*`, whose
# kernels are listed per unit in `[fixed_function.node_units]`); the reason
# then names the node and its units.
FIXED_FUNCTION_OWNERS = {"daedalus-rga", "styx-pisp", "styx-isp", "daedalus-k230"}


def fixed_function_table() -> dict[str, tuple[str, str]]:
    """op id (eidos.<crate>.<op>) -> (verdict, reason), from the manifest."""
    table: dict[str, tuple[str, str]] = {}
    ff = load_manifest().get("fixed_function", {})
    units = ff.get("node_units", {})
    nodes = ff.get("nodes", {})
    for node in {n for spec in nodes.values() for n in spec["nodes"]}:
        if node not in units:
            raise SystemExit(f"fixed_function: node {node} has no [fixed_function.node_units] entry")
    for cls in ff.get("class", []):
        verdict = cls["verdict"]
        if verdict not in ("gap", "npu", "impossible"):
            raise SystemExit(f"fixed_function: unknown verdict {verdict!r}")
        owners = cls.get("owners", [])
        unknown = [o for o in owners if o not in FIXED_FUNCTION_OWNERS]
        if unknown:
            raise SystemExit(f"fixed_function: unknown owner {unknown}")
        reason = cls["reason"]
        if verdict == "gap":
            reason = f"{reason}; owner: {', '.join(owners)}"
        elif verdict == "npu":
            reason = f"NPU, deferred: {reason}"
        for op in cls["ops"]:
            op_id = f"{REPO}.{op}"
            if op_id in table:
                raise SystemExit(f"fixed_function: {op} in two classes")
            op_reason = reason
            if op in nodes:
                if verdict != "gap":
                    raise SystemExit(f"fixed_function: {op} maps onto a node but is {verdict}")
                spec = nodes[op]
                named = "; ".join(f"{n} ({', '.join(units[n])})" for n in spec["nodes"])
                note = f", {spec['note']}" if spec.get("note") else ""
                op_reason = f"{reason}; lowers onto {named}{note}: {ff['node_rev']}, written, untested on board"
            table[op_id] = (verdict, op_reason)
    unknown = [op for op in nodes if f"{REPO}.{op}" not in table]
    if unknown:
        raise SystemExit(f"fixed_function: nodes for ops in no class: {unknown}")
    return table


def rust_str(text: str) -> str:
    return '"' + text.replace("\\", "\\\\").replace('"', '\\"') + '"'


def test_path(spec: str) -> str:
    """crates/<c>/src/a/b.rs::name -> eidos_<c>::a::b::name (libtest's path)."""
    path, _, name = spec.rpartition("::")
    parts = path.split("/")
    crate = "eidos_" + parts[1].replace("-", "_")
    rest = parts[2:]
    if rest and rest[0] == "tests":
        return f"{crate}::tests/{rest[-1]}::{name}"
    rest = rest[1:]  # src
    mods = [r[:-3] if r.endswith(".rs") else r for r in rest]
    if mods and mods[-1] in ("mod", "lib"):
        mods = mods[:-1]
    return "::".join([crate, *mods, name])


def x86_flavours(sources: list[SourceFile]) -> set[str]:
    out = set()
    for sf in sources:
        text = (CRATES / sf.path).read_text(errors="ignore")
        if sf.vector_layer or re.search(r"avx2|_mm256_", text):
            out.add("X86Avx2")
        if sf.vector_layer or re.search(r"sse2|ssse3|sse4|\b_mm_\w+\(", text):
            out.add("X86Sse2")
    return out or {"X86Avx2", "X86Sse2"}


def registry_rows(cells: list[Cell], files: dict[str, SourceFile]) -> tuple[list[str], list[str]]:
    """Rust `Kernel` expressions and the marker files they name."""
    kernels, used = [], set()
    FF = fixed_function_table()
    # `neon_compiler.<op> = { symbol, source }` (a family key): the neon64
    # kernel is the scalar code as the compiler vectorizes it in a `neon`
    # build, so the cell names that code and the symbol the asm check reads.
    compiler = {
        f"{REPO}.{fam['crate']}.{op}": spec
        for fam in load_manifest()["family"]
        for op, spec in fam.get("neon_compiler", {}).items()
    }
    by_path = {f"crates/{p}": sf for p, sf in files.items()}
    # op -> (family, source, test) of each implemented default NEON kernel.
    neon_default: dict[str, tuple[str, str, str]] = {}
    ledger = load_ledger()
    families = {f["id"]: f for f in load_manifest()["family"]}
    for c in cells:
        op = c.op
        status_missing = None
        if c.cell == "impossible":
            status_missing = f"Status::Impossible({rust_str(c.reason)})"
        elif c.cell in ("gap", "platform"):
            status_missing = f"Status::Gap({rust_str(c.reason)})"
        names = {"scalar": ["Scalar"], "neon": ["Neon64"], "armv7": ["Neon32"], "rvv": ["Rvv"], "gpu": ["Gpu"]}.get(c.backend)
        if c.backend == "x86":
            names = ["X86Avx2", "X86Sse2"]
        for name in names:
            backend = f"Backend::{name}"
            if status_missing:
                kernels.append(f"    Kernel::missing({rust_str(op)}, {backend}, {status_missing}),")
                continue
            srcs = [by_path[s] for s in c.sources if s in by_path]
            if c.backend == "x86" and name not in x86_flavours(srcs):
                kernels.append(f"    Kernel::missing({rust_str(op)}, {backend}, Status::Gap(\"no {name} form of the x86 kernel\")),")
                continue
            # The op's own file where the family names it (`op_dirs`, ranked
            # first), else the dedicated backend file, else the largest
            # kernel file.
            ded = [sf for sf in srcs if re.search(rf"/({c.backend}|{c.backend}_impl|x86_impl|neon_impl|armv7|rvv)[./]", "/" + sf.path)]
            hint = families.get(c.family, {}).get("op_dirs", {}).get(op.rsplit(".", 1)[-1])
            own = [sf for sf in srcs[:1] if hint and hint in sf.path]
            primary = (own or ded or sorted(srcs, key=lambda sf: -sf.lines) or [None])[0]
            source = f"crates/{primary.path}" if primary else (c.sources[0] if c.sources else "")
            used.update(c.sources)
            test = test_path(c.tests[0]) if c.tests else ""
            if not test and c.backend == "scalar":
                kernels.append(f"    Kernel::missing({rust_str(op)}, {backend}, Status::Gap(\"no conform test of this op ([op_tests]) builds in the scalar lane\")),")
                continue
            if not test:
                kernels.append(f"    Kernel::missing({rust_str(op)}, {backend}, Status::Gap(\"kernel exists ({source}) but no test checks it against scalar\")),")
                continue
            variants = GPU_VARIANTS.get(op, (None,)) if c.backend == "gpu" else (None,)
            spec = compiler.get(op) if c.backend == "neon" else None
            if spec:
                source = spec["source"]
            if c.backend == "neon":
                neon_default[op] = (c.family, source, test)
            for v in variants:
                k = f"Kernel::implemented({rust_str(op)}, {backend}, {rust_str(source)}, {rust_str(test)})"
                if v:
                    k += f".with_variant({rust_str(v)})"
                if spec:
                    k += f".with_symbol({rust_str(spec['symbol'])})"
                kernels.append(f"    {k},")
        if c.backend == "scalar":
            if op not in FF:
                raise SystemExit(f"fixed_function: no verdict for {op} in the manifest")
            verdict, ff_reason = FF[op]
            kind = {"impossible": "Impossible", "npu": "Deferred"}.get(verdict, "Gap")
            kernels.append(f"    Kernel::missing({rust_str(op)}, Backend::FixedFunction, Status::{kind}({rust_str(ff_reason)})),")
        if c.backend == "x86":
            # Portable SIMD (`simd`, the `wide` lanes) from the telemetry ledger.
            crate, opname = op.split(".", 2)[1:]
            led = ledger.get((crate, opname), {}).get("portable-simd", set())
            vec = [s for s in c.sources if s in by_path and by_path[s].vector_layer]
            if "covered" in led and c.generic and vec:
                kernels.append(f"    Kernel::implemented({rust_str(op)}, Backend::PortableSimd, {rust_str(vec[0])}, {rust_str(test_path(c.generic[0]))}),")
            elif c.cell == "impossible":
                kernels.append(f"    Kernel::missing({rust_str(op)}, Backend::PortableSimd, Status::Impossible({rust_str(c.reason)})),")
            else:
                kernels.append(f"    Kernel::missing({rust_str(op)}, Backend::PortableSimd, Status::Gap(\"no portable-SIMD kernel\")),")
    # Runtime-picked variants (the manifest's [[family.variants]]).
    for fam in load_manifest()["family"]:
        for v in fam.get("variants", []):
            spec = f"{v['source']}"
            if spec not in files:
                raise SystemExit(f"{fam['id']}: variant source {spec} not found")
            if not named_test_exists(v["test"], files):
                raise SystemExit(f"{fam['id']}: variant test {v['test']} not found")
            for opname in v["ops"]:
                op = f"{REPO}.{fam['crate']}.{opname}"
                k = (f"Kernel::implemented({rust_str(op)}, Backend::{REGISTRY_BACKEND[v['backend']]}, "
                     f"{rust_str('crates/' + spec)}, {rust_str(test_path('crates/' + v['test']))})"
                     + (f".with_core({rust_str(v['variant'])})" if v["variant"] in CORE_VARIANTS
                        else f".with_variant({rust_str(v['variant'])})"))
                if v.get("extensions"):
                    k += ".with_extensions(&[" + ", ".join("Ext::" + e for e in v["extensions"]) + "])"
                kernels.append(f"    {k},")
                used.add("crates/" + spec)
    kernels.extend(in_order_rows(neon_default, families))
    # Extension candidates no kernel can use (`impossible_ext` /
    # `impossible_ext_ops`): an impossible entry in that extension column.
    for fam in load_manifest()["family"]:
        for backend, exts in fam.get("impossible_ext", {}).items():
            for ext, reason in exts.items():
                for opname in fam["ops"]:
                    if fam.get("impossible_ext_ops", {}).get(opname, {}).get(backend, {}).get(ext):
                        continue
                    # An op with a variant kernel in the column is not impossible there.
                    if any(v["backend"] == backend and opname in v["ops"]
                           and EXT_SETS[ext] == v.get("extensions", [])
                           for v in fam.get("variants", [])):
                        continue
                    kernels.append(impossible_ext_row(fam, opname, backend, ext, reason))
        for opname, backends in fam.get("impossible_ext_ops", {}).items():
            if opname not in fam["ops"]:
                raise SystemExit(f"{fam['id']}: impossible_ext_ops names unknown op {opname}")
            for backend, exts in backends.items():
                for ext, reason in exts.items():
                    kernels.append(impossible_ext_row(fam, opname, backend, ext, reason))
    return kernels, sorted(used)


def in_order_class(op: str, families: dict) -> str:
    """The op's `neon64[inorder]` cell kind: `variant` (an in-order kernel of
    its own, `[[family.variants]]`), `shared` (`inorder_shared`: the default
    kernel is the in-order class's too, the models found no variant that
    pays) or `gap` (not assessed)."""
    opname = op.split(".", 2)[2]
    for fam in families.values():
        if f"{REPO}.{fam['crate']}.{opname}" == op:
            if any(v["backend"] == "neon" and v["variant"] == "inorder" and opname in v["ops"]
                   for v in fam.get("variants", [])):
                return "variant"
            if opname in fam.get("inorder_shared", []):
                return "shared"
    return "gap"


def in_order_rows(neon_default: dict[str, tuple[str, str, str]], families: dict) -> list[str]:
    """The `neon64[inorder]` column for every op with a default NEON kernel
    and no in-order variant: the default kernel again (`inorder_shared`;
    its evidence comes from the in-order lanes of scripts/ci-accel.sh) or a
    gap."""
    for fam in families.values():
        for opname in fam.get("inorder_shared", []):
            if opname not in fam["ops"]:
                raise SystemExit(f"{fam['id']}: inorder_shared names unknown op {opname}")
            if f"{REPO}.{fam['crate']}.{opname}" not in neon_default:
                raise SystemExit(f"{fam['id']}: inorder_shared op {opname} has no NEON kernel")
    rows = []
    for op, (_, source, test) in sorted(neon_default.items()):
        kind = in_order_class(op, families)
        if kind == "variant":
            continue
        if kind == "shared":
            # `in_order(..)` rather than a `.with_core` chain: a chain with
            # a long test path stops rustfmt formatting the whole table.
            rows.append(f"    in_order(Kernel::implemented({rust_str(op)}, Backend::Neon64, {rust_str(source)}, "
                        f"{rust_str(test)})),")
        else:
            rows.append(f"    Kernel::missing({rust_str(op)}, Backend::Neon64, Status::Gap(IN_ORDER_GAP))"
                        ".with_core(\"inorder\"),")
    return rows


# The reasons of impossible extension cells, as constants: a chained call
# with a string longer than a line would stop rustfmt formatting the table.
EXT_REASONS: list[str] = []


def impossible_ext_row(fam: dict, opname: str, backend: str, ext: str, reason: str) -> str:
    """An impossible `Kernel` row for `op` in the `backend`+`ext` column."""
    if ext not in EXT_SETS:
        raise SystemExit(f"{fam['id']}: impossible_ext names unknown extension {ext}")
    op = f"{REPO}.{fam['crate']}.{opname}"
    exts = ", ".join("Ext::" + e for e in EXT_SETS[ext])
    if reason not in EXT_REASONS:
        EXT_REASONS.append(reason)
    name = f"EXT_REASON_{EXT_REASONS.index(reason)}"
    return (f"    Kernel::missing({rust_str(op)}, Backend::{EXT_BACKEND[backend]}, "
            f"Status::Impossible({name})).with_extensions(&[{exts}]),")


def marker_files() -> list[str]:
    out = []
    for p in sorted(CRATES.rglob("*")):
        if p.suffix not in (".rs", ".wgsl") or not p.is_file():
            continue
        rel = "crates/" + str(p.relative_to(CRATES))
        if any(x in rel for x in ("/tests/", "/benches/", "/examples/", "/target/")) or rel.endswith(("_tests.rs", "/tests.rs")):
            continue
        if p.suffix == ".wgsl" or any(m in p.read_text(errors="ignore") for m in MARKERS):
            out.append(rel)
    return out


def rustfmt(text: str) -> str:
    """The text as `cargo fmt` leaves it (the tables are checked by fmt too)."""
    import subprocess

    done = subprocess.run(["rustfmt", "--edition", "2024", "--emit", "stdout"], input=text,
                          capture_output=True, text=True, check=True, cwd=ROOT)
    return done.stdout


# Manifest extension names (the first word of each `extensions` entry) as the
# shared registry's `Ext` sets. Entries with no `Ext` (SSE4.2 CRC32) stay in
# docs/accel/eidos-candidates.csv only.
EXT_SETS = {
    "dotprod": ["Dotprod"], "fp16": ["Fp16"], "i8mm": ["I8mm"], "crc32": ["Crc32"],
    "sve2": ["Sve2"], "zba": ["Zba"], "zbb": ["Zbb"], "zbs": ["Zbs"],
    "popcnt": ["Popcnt"], "bmi2": ["Bmi2"], "bmi1": ["Bmi2"], "bmi1/bmi2": ["Bmi2"],
    "avx512": ["Avx512f"], "avx512bw": ["Avx512bw"], "avx512bw/vnni": ["Avx512bw", "Avx512vnni"],
    "avx512vbmi": ["Avx512bw"],
}
EXT_BACKEND = {"neon": "Neon64", "x86": "X86Avx2", "rvv": "Rvv"}


def candidate_sets(fam: dict) -> list[tuple[str, list[str]]]:
    out: list[tuple[str, list[str]]] = []
    for b, exts in fam.get("extensions", {}).items():
        for e in exts:
            key = e.split(":")[0].split()[0]
            ext = EXT_SETS.get(key)
            if ext and (EXT_BACKEND[b], ext) not in out:
                out.append((EXT_BACKEND[b], ext))
    return out


def render_tables(cells: list[Cell], ops: list[dict], files: dict[str, SourceFile], manifest: dict) -> str:
    kernels, _ = registry_rows(cells, files)
    sources = set()
    for k in kernels:
        m = re.search(r'Kernel::implemented\("[^"]*", Backend::\w+, "([^"]+)"', k)
        if m:
            sources.add(m.group(1))
    exempt = []
    for rel in marker_files():
        if rel in sources:
            continue
        fam = next((f for f in manifest["family"]
                    if any(glob_match(rel[7:], g) for g in f.get("claims", []) + f.get("gpu_claims", []))), None)
        if fam is None:
            reason = "unclaimed: add it to a family in docs/accel/eidos-ops.toml"
        elif fam.get("infrastructure"):
            reason = f"backend plumbing ({fam['summary']})"
        else:
            reason = f"dispatch or helper code of {fam['id']}; its kernels are registered under the family's ops"
        exempt.append(f"    Exempt {{ path: {rust_str(rel)}, reason: {rust_str(reason)} }},")
    fams = {f["id"]: f for f in manifest["family"]}
    wired = wired_sites(cells, ops, files, manifest)
    op_lines = []
    for o in ops:
        name = o["id"].split(".", 2)[2]
        expr = f"Op::new({rust_str(o['id'])}, {rust_str(o['summary'])}, {rust_str(o['scalar'])})"
        if name in NOT_PER_ELEMENT:
            expr += ".not_per_element()"
        sites = wired.get(o["id"])
        if sites:
            expr += ".wired_at(&[" + ", ".join(
                f"CallSite::new({rust_str(p)}, {rust_str(call)})" for p, call in sites) + "])"
        sets = candidate_sets(fams[o["family"]])
        if sets:
            expr += ".could_use(&[" + ", ".join(
                f"(Backend::{b}, &[{', '.join('Ext::' + e for e in exts)}])" for b, exts in sets) + "])"
        op_lines.append(f"    {expr},")
    return rustfmt(
        "// @generated by scripts/accel_inventory.py from docs/accel/eidos-ops.toml and the\n"
        "// code; do not edit. Regenerate with `scripts/accel_inventory.py write`.\n\n"
        "use daedalus_accel::{Backend, CallSite, Exempt, Ext, Kernel, Op, Status};\n\n"
        f"pub(crate) static OPS: &[Op] = &[\n" + "\n".join(op_lines) + "\n];\n\n"
        + "".join(f"const EXT_REASON_{i}: &str = {rust_str(r)};\n\n" for i, r in enumerate(EXT_REASONS))
        + (f"const IN_ORDER_GAP: &str = {rust_str(IN_ORDER_GAP)};\n\n"
           if any("IN_ORDER_GAP" in k for k in kernels) else "")
        + ("/// The default kernel again, as the in-order core class's (`inorder_shared`).\n"
           "const fn in_order(kernel: Kernel) -> Kernel {\n    kernel.with_core(\"inorder\")\n}\n\n"
           if any("in_order(Kernel::" in k for k in kernels) else "")
        + f"pub(crate) static KERNELS: &[Kernel] = &[\n" + "\n".join(kernels) + "\n];\n\n"
        f"pub(crate) static EXEMPT: &[Exempt] = &[\n" + "\n".join(exempt) + "\n];\n"
    )


def hot_file_errors(manifest: dict, files: dict[str, SourceFile]) -> list[str]:
    """Hot per-frame files (docs/accel/hot-files.toml) that no family claims."""
    if not HOT_FILES.exists():
        return []
    hot = tomllib.loads(HOT_FILES.read_text())
    threshold = float(hot["threshold"])
    waived = hot.get("waived", {})
    claims = [g for f in manifest["family"] for g in f.get("claims", []) + f.get("gpu_claims", [])]
    errors = []
    for path, cost in hot.get("files", {}).items():
        if path not in files:
            errors.append(f"{HOT_FILES.relative_to(ROOT)}: {path} is not a source file: rerun `hot`")
            continue
        claimed = any(glob_match(path, g) for g in claims)
        if path in waived and claimed:
            errors.append(f"{HOT_FILES.relative_to(ROOT)}: {path} is claimed now; drop its waiver")
        elif cost >= threshold and not claimed and path not in waived:
            errors.append(
                f"{path}: hot per-frame code ({cost} M instructions per frame) claimed by no family in "
                f"{MANIFEST.relative_to(ROOT)} (or waive it in {HOT_FILES.relative_to(ROOT)})"
            )
    return errors


def callgrind_self_costs(out: str) -> dict[str, int]:
    """Self instructions per Eidos source file (`crates/` relative) in a callgrind output."""
    import subprocess

    text = subprocess.run(
        ["callgrind_annotate", "--auto=no", "--inclusive=no", "--threshold=100", out],
        check=True, capture_output=True, text=True,
    ).stdout
    costs: dict[str, int] = defaultdict(int)
    for line in text.splitlines():
        m = re.match(r"^\s*([\d,]+)\s+\([^)]*\)\s+(\S[^:]*):", line)
        if not m:
            continue
        path = "/" + m.group(2)  # absolute, or relative to the cwd
        at = path.rfind("/crates/")
        if at < 0:
            continue
        rel = path[at + len("/crates/"):]
        # The profiled pipeline, not the harness that feeds it.
        if rel.split("/")[0] not in HARNESS_CRATES and (CRATES / rel).exists():
            costs[rel] += int(m.group(1).replace(",", ""))
    return costs


def cmd_hot(args: argparse.Namespace) -> int:
    """Print hot-files.toml's `files` table: self cost per frame of each file.

    LONG and SHORT are callgrind outputs of the same pipeline over FRAMES and
    one frame; their difference over FRAMES - 1 is the per-frame cost with
    setup and one-off work removed."""
    long, short = callgrind_self_costs(args.long), callgrind_self_costs(args.short)
    per = {f: (long[f] - short.get(f, 0)) / (args.frames - 1) / 1e6 for f in long}
    print("[files]")
    for f, v in sorted(per.items(), key=lambda kv: -kv[1]):
        if v >= args.floor:
            print(f'"{f}" = {v:.2f}')
    return 0


def cmd_files(args: argparse.Namespace) -> int:
    files = scan_crates()
    for sf in files.values():
        if sf.is_test:
            continue
        ks = kernel_backends(sf)
        if ks:
            vec = "\tvector" if sf.vector_layer else ""
            print(f"{sf.path}\t{sf.lines}\t{','.join(b for b in BACKENDS if b in ks)}{vec}")
    return 0


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sub = parser.add_subparsers(dest="command", required=True)
    w = sub.add_parser("write")
    w.add_argument("--csv", action="store_true", help="also write the inventory CSVs under docs/accel/ (planning view)")
    w.set_defaults(func=cmd_write)
    sub.add_parser("check").set_defaults(func=cmd_check)
    sub.add_parser("files").set_defaults(func=cmd_files)
    sub.add_parser("totals").set_defaults(func=cmd_totals)
    h = sub.add_parser("hot", help="per-frame self cost per file from two callgrind runs")
    h.add_argument("long", help="callgrind output over FRAMES frames")
    h.add_argument("short", help="callgrind output over one frame")
    h.add_argument("frames", type=int)
    h.add_argument("--floor", type=float, default=0.1, help="smallest cost listed, M instructions per frame")
    h.set_defaults(func=cmd_hot)
    args = parser.parse_args(argv)
    return args.func(args)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
