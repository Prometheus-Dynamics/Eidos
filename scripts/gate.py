#!/usr/bin/env python3
"""The landing gate: runs the lanes a change needs, records what ran.

Entry points (shell wrappers): scripts/gate.sh, scripts/lanes-behind.sh,
scripts/release-check.sh. Lanes and their variants:

  host:checks   formatting, file sizes, names, acceleration inventory (ci.sh checks)
  host:main     all of ci.sh, and check-nostd.sh host-scalar, host-x86-simd, smoke
  bare:thumbv7em, bare:aarch64-none, bare:riscv32imc   check-nostd.sh per target
  aarch64:a76   ci-backend-lanes.sh aarch64, and op-icount-check.sh
  armv7:neon1, armv7:neon0                 ci-backend-lanes.sh armv7 per CPU state
  rvv:v128, rvv:v256, rvv:v512, rvv:voff   ci-backend-lanes.sh rvv per CPU state

A lane name alone means all its variants; `all` means every variant.

Selection. The default comes from the change: every file changed since
`git merge-base origin/dev HEAD` (committed, staged, unstaged, untracked)
selects lanes by scripts/gate-lanes.map (first matching pattern), else, for
Rust files, by the architectures the file names (its cfgs, its path, and the
cfg of the `mod` declaration that includes it): host always, plus every arch
named; edits touching no_std code also select bare; a generic file (no arch)
selects host only and its edited lines select armv7 when they are width-,
float- or libm-sensitive (WIDTH_FLOAT). Other files: documentation no tracked
code or script names selects host:checks, the rest host:main. The default
also includes every variant that is more than DRIFT_COMMITS commits or
DRIFT_DAYS days behind on origin/dev, and every blocked variant (a red
catch-up). `--lanes` adds lanes; `--drop LANE:REASON` removes a default lane
and records it as not run with the reason (a blocked or drifted lane cannot be
dropped). Unknown lane names fail. `--only LANES` runs exactly those lanes
and nothing else: no drift catch-up, no compile-only cross check; every other
variant is recorded not-run(behind) and stays behind for its catch-up. A
manifest change that edits only `license` lines selects the text checks, as
the licence texts do.

Compile-only cross check. Every variant not selected (when crate code
changed) gets `cargo check --tests` with its lane's target, features and flags
on the touched crates and their reverse dependencies (ci-backend-lanes.sh
LANES_CHECK_ONLY; bare: check-nostd.sh NOSTD_CHECK_ONLY): a lane broken
through a caller or a dependent crate fails the gate. It runs nothing, so a
behaviour change that compiles is left to the lane's catch-up.

Same output. A commit of the gated range (merge-base..HEAD) whose `Output:` trailer says
`unchanged`, `--same-output`, or a toolchain change (rust-toolchain.toml, a manifest's
rust-version) runs step:same-detections (scripts/check-same-detections.sh): the digest tool of
this tree (crates/detectors/examples/detect_digest.rs) is built against the merge-base's crates
with the merge-base's toolchain and against this tree's with its own, portable and x86 SIMD, and
every frame's digest of the default tag detector's output must match. A toolchain change whose
output change a commit acknowledges (`Output: changed (toolchain)`; no commit claiming
`unchanged`) runs it as a report: reported(N-frames-differ,max-shift-Xpx). A base the tool cannot
build or run at is recorded not-run(WHY), never passed.

Record. A green run writes, per variant, one of the three values the deps
share in Gate-Lanes: passed (ran green), passed(N-of-M-reused) (N of its M
runs reused a green run of equal content key; M-of-M when all did), or
not-run(WHY) (behind, dropped:REASON, nothing-to-check, no-baseline-op-in-CRATES, compiled-only:
the cross check alone, still behind; release-check refuses every not-run).
A red run, which makes no commit, also records failed and check-failed. All
go to
the records dir (EIDOS_GATE_RECORDS, default ~/.local/state/eidos-gate) as one
line per gate in gates.tsv, keyed by the tested tree. `gate.sh --trailer`
prints the commit trailers for the current tree's green record:

  Gate-Lanes: host:checks=passed host:main=passed ... armv7:neon0=not-run(behind)
  Gate-Tree: <tree id>

A run is green only when every variant the change touches (the file-based
selection above) passed: one that failed to build, failed, or did not run
(dropped, left out by --only) makes it red, and a red run stamps nothing.

`gate.py verify-push` (scripts/hooks/pre-push, which scripts/setup-workarea.sh
installs as core.hooksPath, runs it on every push to dev or main) refuses a
push whose record leaves a touched variant unpassed, whose trailers differ from
a green record of their tree, or whose CODE tree differs from it other than by
upstream files (moved by the push's base) that no tested lane of the change
reads: neither in the crates it touched, their dependents, nor anything those
build from, nor a manifest, build script or file outside crates/
(`carried_inputs`). Docs and notes
(Markdown, licences: `is_notes`) are not code: commits above the gated commit
that change only those push without a gate run, after the text checks
(ci.sh checks). The trailers are read from the nearest first-parent commit
that has them.

Behind. `lanes-behind.sh [REV]` reads the trailers of REV's first-parent
history and the catch-up records: per variant, the last commit it passed at
and how far REV is past it. `gate.sh --catch-up` runs the behind variants on
origin/dev (a clean checkout of it) when no landing is running; a red variant
is bisected over its behind range and blocked (blocks/) until a gate passes it.

Release. `release-check.sh COMMIT` refuses unless every variant passed (or was
reused) at exactly COMMIT. It never runs a gate.
"""

import argparse
import datetime
import fnmatch
import json
import os
import re
import resource
import shlex
import signal
import subprocess
import sys
import tempfile
import threading
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
LANES = {
    "host": ["checks", "main"],
    "bare": ["thumbv7em", "aarch64-none", "riscv32imc"],
    "aarch64": ["a76"],
    "armv7": ["neon1", "neon0"],
    "rvv": ["v128", "v256", "v512", "voff"],
}
ALL = [f"{l}:{v}" for l, vs in LANES.items() for v in vs]
BARE_SECTION = {"thumbv7em": "thumbv7em-none-eabihf", "aarch64-none": "aarch64-unknown-none",
                "riscv32imc": "riscv32imc-unknown-none-elf"}
# The branch landings go to (EIDOS_GATE_UPSTREAM names another, e.g. for proofs).
DEFAULT_UPSTREAM = "origin/dev"
UPSTREAM = os.environ.get("EIDOS_GATE_UPSTREAM", DEFAULT_UPSTREAM)
DRIFT_COMMITS = 10
DRIFT_DAYS = 3
VK_ICD = "/usr/share/vulkan/icd.d/lvp_icd.x86_64.json"
# The working area (scripts/setup-workarea.sh): the warm build output, with the gate's
# checkout, cargo home and logs beside it.
AREA = os.environ.get("EIDOS_AREA", "/mnt/nvme-wd/agy/target/eidos")
# Every gate builds and runs in this one checkout (see run_in_checkout): the same path
# for every worktree, so the binaries (which hold their source path) and the emulated
# runs' keys match across worktrees, and a checkout touches only the files that changed.
GATE_CHECKOUT = os.environ.get("EIDOS_GATE_CHECKOUT") or os.path.join(AREA, "wt", "gate")
# The gate's own CARGO_HOME (scripts/cargo-home.sh), filled before every gate; never ~/.cargo.
CARGO_HOME = os.environ.get("EIDOS_CARGO_HOME") or os.path.join(AREA, "cache", "cargo-home")
# Homes of their own for the emulated runs side by side (the lanes' run slots, LANES_RUNS).
CARGO_RUN_HOMES = int(os.environ.get("LANES_RUNS", "6"))

# Arch markers in a Rust file's text and path.
ARCH_TEXT = [
    (re.compile(r'target_arch\s*=\s*"aarch64"'), ["aarch64"]),
    (re.compile(r'target_arch\s*=\s*"arm"'), ["armv7"]),
    (re.compile(r'target_arch\s*=\s*"riscv64"'), ["rvv"]),
    (re.compile(r'target_arch\s*=\s*"x86(_64)?"'), ["host"]),
    (re.compile(r'feature\s*=\s*"rvv"'), ["rvv"]),
    (re.compile(r'feature\s*=\s*"x86"'), ["host"]),
    (re.compile(r'feature\s*=\s*"simd"'), ["aarch64"]),
]
NEON_TEXT = re.compile(r'feature\s*=\s*"neon"')
ARCH_PATH = [
    ("aarch64", ["aarch64"]), ("armv7", ["armv7"]), ("arm32", ["armv7"]), ("rvv", ["rvv"]),
    ("riscv", ["rvv"]), ("riscv64", ["rvv"]), ("x86", ["host"]), ("x86_64", ["host"]),
    ("neon", ["aarch64", "armv7"]),
]
NOSTD_TEXT = re.compile(r'no_std|feature\s*=\s*"std"|\balloc::|critical_section|critical-section|'
                        r'target_os\s*=\s*"none"|panic_handler|global_allocator')
WIDTH_FLOAT = re.compile(r'\bunsafe\b|\bas\s+(usize|isize|u32|i32|u64|i64|u16|i16|f32|f64)\b|'
                         r'\b(usize|isize)::(MAX|MIN|BITS)|\bf(32|64)::|libm|'
                         r'\.(sqrt|powf|powi|exp|exp2|ln|log|log2|log10|sin|cos|tan|asin|acos|atan|'
                         r'atan2|sinh|cosh|tanh|hypot|cbrt|mul_add|round|floor|ceil|trunc)\(|'
                         r'\b(wrapping|overflowing|checked|saturating)_|size_of|align_of|\.add\(|\.offset\(')


def git(*args, check=True, env=None):
    r = subprocess.run(["git", "-C", ROOT, *args], capture_output=True, text=True, env=env)
    if check and r.returncode:
        sys.exit(f"gate: git {' '.join(args)}: {r.stderr.strip()}")
    return r.stdout


def records_dir():
    d = os.environ.get("EIDOS_GATE_RECORDS") or os.path.expanduser("~/.local/state/eidos-gate")
    os.makedirs(os.path.join(d, "blocks"), exist_ok=True)
    return d


def expand(names):
    out = []
    for n in names:
        if n == "all":
            out += ALL
        elif n in LANES:
            out += [f"{n}:{v}" for v in LANES[n]]
        elif n in ALL:
            out.append(n)
        else:
            sys.exit(f"gate: unknown lane {n!r} (lanes: all, {', '.join(LANES)}, {', '.join(ALL)})")
    return out


def ordered(variants):
    return [v for v in ALL if v in set(variants)]


# --- selection ----------------------------------------------------------------

def read_map():
    rules = []
    with open(os.path.join(ROOT, "scripts", "gate-lanes.map")) as f:
        for line in f:
            line = line.split("#", 1)[0].strip()
            if line:
                pattern, *lanes = line.split()
                rules.append((pattern, lanes))
    return rules


def changed_files(base):
    files = set(git("diff", "--name-only", base, "--").split())
    files |= set(git("ls-files", "--others", "--exclude-standard").split())
    return sorted(files)


def diff_lines(base, path):
    if not os.path.exists(os.path.join(ROOT, path)):
        out = git("diff", base, "--", path)
    elif git("ls-files", "--", path).strip():
        out = git("diff", base, "--", path)
    else:  # untracked: every line is new
        with open(os.path.join(ROOT, path), errors="replace") as f:
            return f.read().splitlines()
    return [l[1:] for l in out.splitlines() if l[:1] in "+-" and not l.startswith(("+++", "---"))]


LICENCE_LINE = re.compile(r"\s*license(-file)?(\.workspace)?\s*=")


def licence_only(base, path):
    """A manifest whose only changed lines are `license` lines: no build, test or
    lane reads them, so the change is text, like the licence files themselves."""
    if os.path.basename(path) != "Cargo.toml":
        return False
    lines = [l for l in diff_lines(base, path) if l.strip()]
    return bool(lines) and all(LICENCE_LINE.match(l) for l in lines)


def text_of(path):
    try:
        with open(os.path.join(ROOT, path), errors="replace") as f:
            return f.read()
    except OSError:
        return ""


def arches_in_text(text):
    found = set()
    for pattern, lanes in ARCH_TEXT:
        if pattern.search(text):
            found.update(lanes)
    if NEON_TEXT.search(text) and not found & {"aarch64", "armv7"}:
        found.update(["aarch64", "armv7"])
    return found


def module_cfg_arches(path):
    """The arches named by the cfg lines of the `mod` declarations that include this file."""
    found = set()
    parts = path.split("/")
    for comp in parts[:-1] + [os.path.splitext(parts[-1])[0]]:
        for name, lanes in ARCH_PATH:
            if comp == name or comp.startswith(name + "_") or comp.endswith("_" + name):
                found.update(lanes)
    # A neon path is both ARM lanes unless a cfg names which one.
    neon_path = "aarch64" in found and "armv7" in found
    if neon_path:
        found -= {"aarch64", "armv7"}
    declared = set()
    cur = path
    for _ in range(12):
        d, base = os.path.split(cur)
        name = os.path.splitext(base)[0]
        if name in ("mod", "lib", "main") or not d:
            if name in ("lib", "main"):
                break
            cur = d  # a dir module: its declaration names the dir
            d, base = os.path.split(cur)
            name = base
        parents = [os.path.join(d, "mod.rs"), d + ".rs", os.path.join(d, "lib.rs")]
        decl = re.compile(r'((?:\s*#\[[^\]]*\]\s*)*)\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+' + re.escape(name) + r'\s*;')
        hit = None
        for parent in parents:
            m = decl.search(text_of(parent))
            if m:
                hit = parent
                declared |= arches_in_text(m.group(1))
                break
        if not hit:
            break
        cur = hit
    found |= declared
    if neon_path and not declared & {"aarch64", "armv7"}:
        found |= {"aarch64", "armv7"}
    return found


def select_default(base):
    rules = read_map()
    picks = {}  # variant -> reasons
    touched_crates = set()
    other_code = False

    def add(lanes, why):
        for v in expand(lanes):
            picks.setdefault(v, set()).add(why)

    for path in changed_files(base):
        if licence_only(base, path):
            add(["host:checks"], path + " (licence line)")
            continue
        m = re.match(r"crates/([^/]+)/", path)
        if m:
            touched_crates.add(m.group(1))
        else:
            other_code = True
        for pattern, lanes in rules:
            if fnmatch.fnmatchcase(path, pattern):
                add(["host:main" if l == "host" else l for l in lanes] if lanes != ["text"] else ["host:checks"], path)
                break
        else:
            if path.endswith(".rs"):
                # The file's own cfgs and its module's; a neon path alone means both ARM lanes.
                text = text_of(path)
                own = arches_in_text(text)
                mod = module_cfg_arches(path)
                arm = {"aarch64", "armv7"}
                if mod & arm:
                    # The including `mod`'s cfg names the ARM lane; the file's own
                    # `feature = "neon"` adds no other, its own target_arch cfgs do.
                    own = (own - arm) | {a for a in arm if re.search(
                        r'target_arch\s*=\s*"%s"' % ("aarch64" if a == "aarch64" else "arm"), text)}
                arches = own | mod
                edits = "\n".join(diff_lines(base, path))
                arches |= arches_in_text(edits)
                add(["host:main"], path)
                for a in arches - {"host"}:
                    add([a], path)
                if NOSTD_TEXT.search(edits) or path.startswith("crates/nostd-"):
                    add(["bare"], path)
                if not arches - {"host"} and WIDTH_FLOAT.search(edits):
                    add(["armv7"], path + " (width/float edit)")
            elif is_text(path, code_files()):
                add(["host:checks"], path)
            else:
                add(["host:main"], path)
    if "host:main" in picks:
        picks.setdefault("host:checks", set()).add("host:main runs them")
    crates = sorted(touched_crates)
    return picks, crates, other_code


_code = None


def code_files():
    global _code
    if _code is None:
        _code = [p for p in git("ls-files", "crates", "scripts", "tools", "benches", "examples").split()]
    return _code


def is_text(path, code):
    if is_notes(path):
        # Markdown and licences are text even when a script names them: no
        # build, test or lane reads them (the text checks do).
        return True
    if not path.startswith("docs/"):
        return False
    name = os.path.basename(path)
    for p in code:
        if p == path:
            continue
        if name in text_of(p):
            return False
    return True


# --- history: trailers, catch-ups, blocks ----------------------------------------

COMPILED = "not-run(compiled-only)"


def partial_note(status):
    """What a partial green leaves out, for the GATE line: each lane not passed, grouped by why,
    a whole group named `group:*` (`bare:* compile-only, full run behind; armv7:neon0 behind`).
    Empty when every lane passed. The trailer is unchanged; this only names the partial."""
    why = {}
    for v in ALL:
        value = status.get(v, "not-run(behind)")
        if lane_ok(value):
            continue
        if value == COMPILED:
            reason = "compile-only, full run behind"
        else:
            m = re.fullmatch(r"not-run\((.*)\)", value)
            reason = m.group(1) if m else value
        why.setdefault(reason, []).append(v)
    parts = []
    for reason, lanes in why.items():
        names = []
        for group, variants in LANES.items():
            mine = [v for v in lanes if v.split(":", 1)[0] == group]
            if mine and len(mine) == len(variants):
                names.append(f"{group}:*")
            else:
                names.extend(mine)
        parts.append(f"{', '.join(names)} {reason}")
    return "; ".join(parts)


def lane_ok(value):
    """A Gate-Lanes value that counts as passed: `passed` or `passed(N-of-M-reused)`
    (the shared grammar), or `reused`, which trailers written before it carry."""
    return value == "passed" or value.startswith("passed(") or value == "reused"


def parse_trailer(msg):
    lanes = {}
    for line in msg.splitlines():
        if line.startswith("Gate-Lanes:"):
            for tok in line.split(":", 1)[1].split():
                k, _, v = tok.partition("=")
                lanes[k] = v
    return lanes


def catchups():
    path = os.path.join(records_dir(), "catchup.tsv")
    out = []
    if os.path.exists(path):
        with open(path) as f:
            for line in f:
                c = line.rstrip("\n").split("\t")
                if len(c) >= 4:
                    out.append(c)  # commit, variant, status, date
    return out


def behind(rev=UPSTREAM):
    """Per variant: (last passing commit or None, commits behind, days behind of the oldest uncovered)."""
    log = git("log", "--first-parent", "--format=%H%x00%ct%x00%B%x1e", rev)
    commits = []
    for rec in log.split("\x1e"):
        rec = rec.strip("\n")
        if not rec:
            continue
        h, ct, body = rec.split("\x00", 2)
        commits.append((h, int(ct), parse_trailer(body)))
    caught = {}
    for commit, variant, status, _ in catchups():
        if lane_ok(status):
            caught.setdefault(commit, set()).add(variant)
    now = time.time()
    out = {}
    for v in ALL:
        last, n = None, 0
        for h, ct, lanes in commits:
            if lane_ok(lanes.get(v, "")) or v in caught.get(h, ()):
                last = h
                break
            n += 1
        oldest = commits[n - 1][1] if n and n <= len(commits) else now
        out[v] = (last, n, (now - oldest) / 86400 if n else 0.0)
    return out


def blocks():
    d = os.path.join(records_dir(), "blocks")
    out = {}
    for name in os.listdir(d):
        with open(os.path.join(d, name)) as f:
            out[name.replace("_", ":", 1)] = f.read().strip()
    return out


def clear_block(variant):
    path = os.path.join(records_dir(), "blocks", variant.replace(":", "_", 1))
    if os.path.exists(path):
        os.unlink(path)
        print(f"gate: block on {variant} cleared (passed)")


def set_block(variant, text):
    with open(os.path.join(records_dir(), "blocks", variant.replace(":", "_", 1)), "w") as f:
        f.write(text + "\n")


# --- running ---------------------------------------------------------------------

def worktree_tree():
    with tempfile.TemporaryDirectory() as tmp:
        env = dict(os.environ, GIT_INDEX_FILE=os.path.join(tmp, "index"))
        git("read-tree", "HEAD", env=env)
        git("add", "-A", env=env)
        return git("write-tree", env=env).strip()


# --- the gate checkout ----------------------------------------------------------

def _start_time(pid):
    """The process's start time (clock ticks since boot), or None when it is gone."""
    try:
        with open(f"/proc/{pid}/stat") as f:
            return f.read().rsplit(")", 1)[1].split()[19]
    except (OSError, IndexError):
        return None


def lock_path():
    return GATE_CHECKOUT.rstrip("/") + ".lock"


def take_lock(what):
    """Holds the gate checkout for this process: one gate at a time. A lock whose holder
    lives, or one left by a holder that is gone, is reported and never broken here."""
    path = lock_path()
    os.makedirs(os.path.dirname(path), exist_ok=True)
    line = f"{os.getpid()} {_start_time(os.getpid())} {datetime.datetime.now().isoformat(timespec='seconds')} {what}\n"
    try:
        fd = os.open(path, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o644)
    except FileExistsError:
        try:
            held = open(path).read().strip()
        except OSError:
            held = "(unreadable)"
        parts = held.split()
        pid = parts[0] if parts else "?"
        alive = len(parts) > 1 and pid.isdigit() and _start_time(pid) == parts[1]
        if alive:
            sys.exit(f"gate: the gate checkout is busy: {path} is held by pid {pid} ({held})")
        sys.exit(f"gate: stale lock {path}: pid {pid} is gone ({held}); nothing ran. "
                 "Check what it was doing, then remove the file by hand.")
    with os.fdopen(fd, "w") as f:
        f.write(line)
    return line


def drop_lock(line):
    path = lock_path()
    try:
        if open(path).read() == line:
            os.unlink(path)
    except OSError:
        pass


def gate_commit():
    """A commit of this worktree's tree as the gate sees it (untracked files included),
    on top of HEAD: HEAD itself when nothing is uncommitted."""
    tree = worktree_tree()
    head = git("rev-parse", "HEAD").strip()
    if git("rev-parse", "HEAD^{tree}").strip() == tree:
        return head, tree
    commit = git("commit-tree", tree, "-p", head, "-m", f"gate: uncommitted tree of {ROOT}").strip()
    return commit, tree


def run_in_checkout(argv, child=None):
    """Runs the gate on this worktree's tree in GATE_CHECKOUT, under the lock: refuses when
    the checkout has local changes or untracked files (a checkout would carry them into
    the gated tree), checks the tree out there (only changed files are written) and
    runs the gate from it. Returns the gate's exit status."""
    commit, tree = gate_commit()
    line = take_lock(f"tree {tree} from {ROOT}")
    proc = None

    def forward(signum, _frame):
        if proc is not None and proc.poll() is None:
            proc.send_signal(signum)

    old = {s: signal.signal(s, forward) for s in (signal.SIGTERM, signal.SIGINT, signal.SIGHUP)}
    try:
        if not os.path.isdir(os.path.join(GATE_CHECKOUT, ".git")) and not os.path.isfile(
                os.path.join(GATE_CHECKOUT, ".git")):
            git("worktree", "add", "-q", "--detach", GATE_CHECKOUT, commit)
        else:
            dirty = subprocess.run(["git", "-C", GATE_CHECKOUT, "status", "--porcelain", "--untracked-files=all"],
                                   capture_output=True, text=True, check=True).stdout
            if dirty.strip():
                print(f"gate: the gate checkout {GATE_CHECKOUT} has local changes; nothing ran:\n{dirty}",
                      file=sys.stderr)
                return 2
            subprocess.run(["git", "-C", GATE_CHECKOUT, "checkout", "-q", "--detach", commit], check=True)
        print(f"gate: tree {tree} of {ROOT}, run in {GATE_CHECKOUT}", flush=True)
        runs = fill_cargo_home()
        if runs is None:
            return 2
        cmd = child or [sys.executable, os.path.join(GATE_CHECKOUT, "scripts", "gate.py"), "run", *argv]
        env = dict(os.environ, EIDOS_GATE_LOCKED=line.split()[0],
                   CARGO_HOME=os.path.join(CARGO_HOME, "build"), EIDOS_CARGO_RUN_HOMES=runs)
        env["CARGO_TARGET_DIR"] = checkout_target_dir(env.get("CARGO_TARGET_DIR"), GATE_CHECKOUT)
        proc = subprocess.Popen(cmd, cwd=GATE_CHECKOUT, env=env)
        return proc.wait()
    finally:
        for s, h in old.items():
            signal.signal(s, h)
        drop_lock(line)


def _lock_holder():
    try:
        return open(lock_path()).read().split()[0]
    except (OSError, IndexError):
        return None


def fill_cargo_home():
    """Fetches every committed lock file's crates into the gate's CARGO_HOME (the gated
    tree's scripts/cargo-home.sh, online), vendors their sources and makes the build
    home and the run homes; the gate then runs offline in them, every home reading the
    sources at one path. Prints the fetch record's summary; returns the run homes' directory,
    or None when the fetch failed (the log names why) and nothing may run."""
    logs = os.environ.get("EIDOS_GATE_LOGS") or os.path.join(AREA, "logs", "gate")
    os.makedirs(logs, exist_ok=True)
    log = os.path.join(logs, f"fetch-{datetime.datetime.now():%Y%m%d-%H%M%S}-{os.getpid()}.log")
    script = os.path.join(GATE_CHECKOUT, "scripts", "cargo-home.sh")
    with open(log, "w") as f:
        rc = subprocess.run([script, "fetch", CARGO_HOME], cwd=GATE_CHECKOUT, stdout=f,
                            stderr=subprocess.STDOUT).returncode
    text = open(log).read()
    for l in text.splitlines():
        if re.match(r"fetch: (\d+ registry|\d+ git|\d+ packages|sources|key|\S*Cargo.lock sha256)", l):
            print("gate:", l[:220], flush=True)
    if rc:
        print(f"gate: the gate's CARGO_HOME could not be filled; nothing ran (see {log}):", file=sys.stderr)
        print("\n".join(text.splitlines()[-8:]), file=sys.stderr)
        return None
    r = subprocess.run([script, "runs", CARGO_HOME, str(CARGO_RUN_HOMES)], cwd=GATE_CHECKOUT,
                       capture_output=True, text=True)
    if r.returncode:
        print(f"gate: the run homes of {CARGO_HOME} could not be made; nothing ran:\n{r.stderr}", file=sys.stderr)
        return None
    return r.stdout.strip()


def in_checkout():
    return os.path.realpath(ROOT) == os.path.realpath(GATE_CHECKOUT)


class Pool:
    """One budget of N job slots for both tracks: a GNU make jobserver FIFO that every cargo
    (MAKEFLAGS) and every emulated test run (EIDOS_QEMU_TOKENS, scripts/qemu-token.sh) takes
    slots from; the gate takes slots for a piece's own processes (op-icount's qemu jobs)."""

    def __init__(self, n, tmpdir):
        self.n = n
        self.path = os.path.join(tmpdir, "jobserver")
        os.mkfifo(self.path)
        self.fd = os.open(self.path, os.O_RDWR)
        os.write(self.fd, b"+" * n)

    def env(self, env):
        env = dict(env)
        env["MAKEFLAGS"] = f"-j{self.n} --jobserver-auth=fifo:{self.path}"
        env.pop("CARGO_MAKEFLAGS", None)
        env["EIDOS_QEMU_TOKENS"] = self.path
        return env

    def take(self, k):
        got = b""
        while len(got) < k:
            got += os.read(self.fd, k - len(got))
        return got

    def give(self, tokens):
        if tokens:
            os.write(self.fd, tokens)


def last_outcomes():
    """{step: (outcome, when)}: how each gate step ended the last time it ran (`steps.tsv`)."""
    path = os.path.join(records_dir(), "steps.tsv")
    out = {}
    if os.path.exists(path):
        for line in open(path):
            parts = line.rstrip("\n").split("\t")
            if len(parts) == 3:
                out[parts[0]] = (parts[1], parts[2])
    return out


def record_outcome(step, outcome):
    """Keeps STEP's latest OUTCOME (`ok`, `slow`, `stalled`, `starved`, `exit N`) in `steps.tsv`."""
    last = last_outcomes()
    last[step] = (outcome, time.strftime("%Y-%m-%d %H:%M"))
    path = os.path.join(records_dir(), "steps.tsv")
    with open(path + ".new", "w") as f:
        for name, (what, when) in sorted(last.items()):
            f.write(f"{name}\t{what}\t{when}\n")
    os.replace(path + ".new", path)


class Runner:
    def __init__(self, logdir, pool=None, parallel=False):
        self.logdir = logdir
        self.rows = []
        self.pool = pool
        self.parallel = parallel
        self.lock = threading.Lock()
        # Set when a step fails as it did the last time it ran: every step still to come is not
        # run and those running are stopped (docs/gate.md#a-known-red-stops-the-gate).
        self.stopped = None
        self.running = {}
        self.last = last_outcomes()

    def piece(self, name, cmd, env=None, slots=0, skips=None):
        """One gate step under scripts/gate_case.py (CPU bound, stall detector, wide wall backstop:
        docs/gate.md#bounds). Slow, stalled and starved steps are red alike; nothing reruns.
        SKIPS maps an exit status the step uses for "nothing to do" to the reason it prints."""
        return self._piece(name, cmd, env, slots, wall=float((env or os.environ).get("EIDOS_GATE_STEP_WALL", "86400")),
                           skips=skips)

    def _piece(self, name, cmd, env, slots, wall, skips=None):
        """Run one gate step in its own process group, its output in a log. Serial: the output also
        streams to the console; side by side: the log is printed when the step ends. SLOTS job
        slots are held from the pool while it runs (for work the pool does not see by itself)."""
        log = os.path.join(self.logdir, name.replace(":", "_").replace("/", "_") + ".log")
        with self.lock:
            if self.stopped:
                print(f"==> gate: {name}: NOT RUN (gate stopped: {self.stopped})", flush=True)
                self.rows.append((name, STOPPED, 0.0, 0.0))
                return STOPPED
            print(f"==> gate: {name}: {shlex.join(cmd)}", flush=True)
        held = self.pool.take(slots) if (self.pool and slots) else b""
        t0 = time.monotonic()
        try:
            with open(log, "w") as out:
                # time(1)'s CPU-s per piece: RUSAGE_CHILDREN mixes the two tracks' pieces.
                key = "step:" + name
                bounded = [sys.executable, os.path.join(ROOT, "scripts", "gate_case.py"), "run", "--key", key,
                           "--stall", "600", "--wall", f"{wall:.0f}", "--", *cmd]
                timed = ["/usr/bin/time", "-o", log + ".time", "-f", "%U %S", *bounded]
                p = subprocess.Popen(timed, cwd=ROOT, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                     stdin=subprocess.DEVNULL, start_new_session=True)
                with self.lock:
                    self.running[name] = p
                try:
                    for line in iter(p.stdout.readline, b""):
                        text = line.decode(errors="replace")
                        out.write(text)
                        if not self.parallel:
                            sys.stdout.write(text)
                    rc = p.wait()
                except KeyboardInterrupt:
                    os.killpg(p.pid, signal.SIGTERM)
                    raise
                finally:
                    with self.lock:
                        self.running.pop(name, None)
        finally:
            if self.pool:
                self.pool.give(held)
        wall = time.monotonic() - t0
        marker = end_marker(cmd)
        if rc == 0 and marker:
            with open(log, errors="replace") as f:
                if not re.search(marker, f.read(), re.M):
                    with self.lock:
                        print(f"==> gate: {name}: exit 0 without its end marker ({marker}): failed", flush=True)
                    rc = 1
        try:
            u, s_ = open(log + ".time").read().split()[-2:]
            cpu = float(u) + float(s_)
        except (OSError, ValueError):
            cpu = 0.0
        with self.lock:
            if self.parallel:
                print(f"==> gate: {name}: output", flush=True)
                with open(log) as f:
                    sys.stdout.write(f.read())
            self.rows.append((name, rc, wall, cpu))
            what = {124: "FAILED (slow: over its CPU bound)", 125: "FAILED (stalled)",
                    75: "FAILED (starved at the wall backstop)"}.get(rc, f"FAILED (exit {rc})")
            if rc in (skips or {}):
                what = f"SKIPPED ({skips[rc]})"
            print(f"==> gate: {name}: {'ok' if rc == 0 else what} wall {wall:.0f}s cpu {cpu:.0f}s", flush=True)
            if self.stopped and rc != 0:
                # Stopped by another step's known red: not this step's outcome.
                return STOPPED
            outcome = "ok" if rc == 0 or rc in (skips or {}) else what.removeprefix("FAILED (").rstrip(")")
            record_outcome(name, outcome)
            before = self.last.get(name)
            if outcome != "ok" and before and before[0] == outcome:
                self.stopped = f"{name} failed as on its last run ({outcome}, {before[1]})"
                print(f"==> gate: STOPPING: {self.stopped}. A known red is not run out again: "
                      f"every step still to come is not run, and those running are stopped.", flush=True)
                for other in self.running.values():
                    try:
                        os.killpg(other.pid, signal.SIGTERM)
                    except ProcessLookupError:
                        pass
        return rc


# The exit status of a step that did not run, or was stopped, because the gate stopped.
STOPPED = 126


def checkout_target_dir(target, checkout):
    """The target dir of a gate run in `checkout`: `target`, unless the checkout lies inside it
    (the working area doubles as run.sh's target dir); then `gate-target` beside the checkout's
    folder in it. A source tree under the target dir reads as build output to tools that strip
    paths by prefix: trybuild's compile-fail tests then print the sources' absolute paths."""
    if not target:
        return os.path.join(checkout, "target")
    t = os.path.realpath(target)
    c = os.path.realpath(checkout)
    if c == t or c.startswith(t.rstrip("/") + "/"):
        return os.path.join(target, "gate-target")
    return target


def gate_env():
    env = dict(os.environ)
    env["VK_DRIVER_FILES"] = VK_ICD
    env["VK_ICD_FILENAMES"] = VK_ICD
    return env


def budget(env):
    for k in ("LANES_JOBS", "CARGO_BUILD_JOBS"):
        if env.get(k, "").isdigit():
            return int(env[k])
    return len(os.sched_getaffinity(0))


def workspace_rdeps(crates):
    """The workspace packages of the touched crate dirs and every workspace package that depends
    on one of them (normal, dev or build dependencies, transitively)."""
    meta = json.loads(subprocess.run(["cargo", "metadata", "--format-version", "1", "--no-deps", "--offline"],
                                     cwd=ROOT, capture_output=True, text=True, check=True).stdout)
    pkgs = {p["name"]: p for p in meta["packages"]}
    by_dir = {os.path.basename(os.path.dirname(p["manifest_path"])): p["name"] for p in meta["packages"]}
    users = {n: set() for n in pkgs}
    for n, p in pkgs.items():
        for d in p["dependencies"]:
            if d["name"] in users:
                users[d["name"]].add(n)
    todo = [by_dir[c] for c in crates if c in by_dir]
    seen = set(todo)
    while todo:
        for u in users[todo.pop()]:
            if u not in seen:
                seen.add(u)
                todo.append(u)
    return sorted(seen)


def lane_inputs(crates):
    """The crate dirs the lanes' result on a change to CRATES (dirs under crates/) rests on:
    every package that contains the change (the crates and their dependents) and everything any
    of those builds from (dependencies of every kind, optional ones included), plus the crates
    whose files their sources name by path (`include!`). Only a package that builds from both
    the change and another commit can break between the two, and all of those are in here."""
    meta = json.loads(subprocess.run(["cargo", "metadata", "--format-version", "1", "--no-deps", "--offline"],
                                     cwd=ROOT, capture_output=True, text=True, check=True).stdout)
    dirs = {p["name"]: os.path.basename(os.path.dirname(p["manifest_path"])) for p in meta["packages"]}
    deps = {p["name"]: {d["name"] for d in p["dependencies"] if d["name"] in dirs} for p in meta["packages"]}
    named = re.compile(r"(?:\.\./|crates/)(" + "|".join(sorted(map(re.escape, dirs.values()))) + r")/")
    todo, seen = workspace_rdeps(crates), set()
    missing = set(crates) - {dirs[n] for n in todo}
    if missing:
        raise ValueError(f"no package in crates/{' crates/'.join(sorted(missing))}")
    by_dir = {d: n for n, d in dirs.items()}
    while todo:
        n = todo.pop()
        if n in seen:
            continue
        seen.add(n)
        todo += deps[n]
        for path in git("ls-files", f"crates/{dirs[n]}").split():
            if path.endswith(".rs"):
                todo += [by_dir[d] for d in named.findall(text_of(path))]
    return {dirs[n] for n in seen}


def carried_inputs(mine, upstream):
    """The files of UPSTREAM (code files that other landings changed under this one) that the
    tested lanes of the change MINE read: a pass on the old base does not stand for them. A
    change or an upstream file outside crates/, a manifest or a build script reaches every
    lane (root manifests, lock file, toolchain, gate scripts, fixtures)."""
    crate = re.compile(r"crates/([^/]+)/")

    def everywhere(path):
        return not crate.match(path) or os.path.basename(path) in ("Cargo.toml", "Cargo.lock", "build.rs")

    if any(everywhere(p) for p in mine):
        return sorted(upstream)
    hit = {p for p in upstream if everywhere(p)}
    rest = upstream - hit
    if rest and mine:
        try:
            inputs = lane_inputs(sorted({crate.match(p).group(1) for p in mine}))
        except (subprocess.CalledProcessError, OSError, ValueError) as e:
            print(f"gate: the lanes' inputs could not be read ({e}); every upstream file counts", file=sys.stderr)
            return sorted(upstream)
        hit |= {p for p in rest if crate.match(p).group(1) in inputs}
    return sorted(hit)


# step:shipped-paths (scripts/check-shipped-paths.sh): the release cdylib/staticlib hold no
# path of the build machine. It runs on a full run (every variant selected: which every
# change to the manifests, the lock file, .cargo, the toolchain or a build.rs makes, by
# gate-lanes.map) and when one of these files changes; not in every gate (a release build).
SHIPPED_PATHS_FILES = ("scripts/check-shipped-paths.sh", "scripts/cargo-home.sh")


def shipped_paths_reason(files, full):
    """Why step:shipped-paths runs for a change touching FILES (FULL: every variant runs), or None."""
    if full:
        return "full run"
    hit = sorted(f for f in files if f in SHIPPED_PATHS_FILES)
    return "; ".join(hit) or None


# step:dylib-load (scripts/check-dylib-load.sh): the loader plugin builds as a cdylib, loads and
# joins a registry (crates/daedalus/tests/dylib_load.rs, #[ignore]d in plain test runs). It runs on
# a full run, when its script changes, and when the change touches eidos-daedalus-plugin or a
# workspace crate it builds from (a dependency's change reaches it through workspace_rdeps).
DYLIB_LOAD_FILES = ("scripts/check-dylib-load.sh",)
DYLIB_PACKAGE = "eidos-daedalus-plugin"


def dylib_load_reason(files, full, touched):
    """Why step:dylib-load runs: FULL (every variant runs), a change to its script among FILES,
    or DYLIB_PACKAGE among TOUCHED (the touched workspace packages and their dependents,
    workspace_rdeps); None when none holds."""
    if full:
        return "full run"
    hit = sorted(f for f in files if f in DYLIB_LOAD_FILES)
    if DYLIB_PACKAGE in touched:
        hit.append(DYLIB_PACKAGE + " builds from the change")
    return "; ".join(hit) or None


# step:same-detections (scripts/check-same-detections.sh): the default tag detector's output on
# the digest corpus (crates/detectors/examples/detect_digest.rs) is bit-for-bit the base's, for the
# host's portable and x86 SIMD builds, each side built with its own toolchain. It runs when a
# commit of the gated range claims so with the trailer `Output: unchanged` (a speed change that
# says it moves no output), with --same-output, and when the toolchain changes (rust-toolchain.toml,
# or a manifest's rust-version): a compiler upgrade alone can move the output. A toolchain change
# must pass it, or acknowledge the change with a trailer `Output: changed (WHY)`, which makes the
# step a report (every differing frame and the largest corner shift, recorded as reported(...)).
SAME_OUTPUT_KEY = "Output"
SAME_OUTPUT_VALUE = "unchanged"
SAME_OUTPUT_CHANGED = "changed"
TOOLCHAIN_FILES = ("rust-toolchain.toml", "rust-toolchain")
RUST_VERSION_LINE = re.compile(r"\s*rust-version\s*=")
# check-same-detections.sh: nothing was compared (the digest tool cannot measure the base).
SAME_DETECTIONS_SKIPS = {3: "the digest tool does not build against the base's crates or toolchain",
                         4: "the digest tool fails at the base"}
SAME_DETECTIONS_NOT_RUN = {3: "not-run(tool-does-not-build-at-base)", 4: "not-run(tool-fails-at-base)"}


def same_output_claims(log):
    """The commits of LOG (`git log --format=%H%x00%(trailers:key=Output,valueonly)%x1e`) whose
    `Output:` trailer says `unchanged`, and those whose trailer starts with `changed` (an
    acknowledged output change, `Output: changed (toolchain)`); any case, blanks ignored."""
    same, changed = [], []
    for rec in log.split("\x1e"):
        rec = rec.strip("\n")
        if not rec:
            continue
        commit, _, values = rec.partition("\x00")
        values = [v.strip().lower() for v in values.splitlines()]
        if SAME_OUTPUT_VALUE in values:
            same.append(commit)
        elif any(v.startswith(SAME_OUTPUT_CHANGED) for v in values):
            changed.append(commit)
    return same, changed


def toolchain_changes(files, lines_of):
    """The changed FILES that change the compiler: a toolchain file, or a manifest whose changed
    lines (LINES_OF(path)) include a rust-version line."""
    hit = []
    for f in files:
        if os.path.basename(f) in TOOLCHAIN_FILES and "/" not in f:
            hit.append(f)
        elif os.path.basename(f) == "Cargo.toml" and any(RUST_VERSION_LINE.match(l) for l in lines_of(f)):
            hit.append(f + " (rust-version)")
    return hit


def same_output_plan(forced, claims, changed, toolchain):
    """(why step:same-detections runs, report) or None. FORCED: --same-output. CLAIMS / CHANGED:
    commits with `Output: unchanged` / `Output: changed (...)`. TOOLCHAIN: toolchain_changes.
    A difference fails the step unless the run is a report: only a toolchain change whose output
    change a commit acknowledges, and no commit or flag that claims the output is unchanged."""
    why = []
    if forced:
        why.append("--same-output")
    if claims:
        why.append(f"{SAME_OUTPUT_KEY}: {SAME_OUTPUT_VALUE} in " + " ".join(h[:12] for h in claims[:5])
                   + (" ..." if len(claims) > 5 else ""))
    if toolchain:
        why.append("toolchain changed: " + " ".join(toolchain))
    if not why:
        return None
    report = bool(toolchain and changed and not claims and not forced)
    if report:
        why.append(f"acknowledged by {SAME_OUTPUT_KEY}: {SAME_OUTPUT_CHANGED} in "
                   + " ".join(h[:12] for h in changed[:5]) + ": a report")
    return "; ".join(why), report


def same_output_reason(base, forced, files=()):
    """same_output_plan for the gated range BASE..HEAD and its changed FILES."""
    log = git("log", f"--format=%H%x00%(trailers:key={SAME_OUTPUT_KEY},valueonly)%x1e", f"{base}..HEAD")
    claims, changed = same_output_claims(log)
    return same_output_plan(forced, claims, changed, toolchain_changes(files, lambda f: diff_lines(base, f)))


def same_detections_status(rc, log_text=""):
    """The step's Gate-Lanes value: passed; reported(N-frames-differ,max-shift-Xpx) when a
    report run found differences (its SAME_DETECTIONS_DONE line, in LOG_TEXT); not-run(WHY)
    when the base could not be measured (nothing was compared, so never passed); failed
    otherwise."""
    if rc == 0:
        m = None
        for m in re.finditer(r"^SAME_DETECTIONS_DONE .*differ=(\d+) max_shift_px=(\S+)", log_text, re.M):
            pass
        if m and int(m.group(1)) > 0:
            return f"reported({m.group(1)}-frames-differ,max-shift-{m.group(2)}px)"
        return "passed"
    return SAME_DETECTIONS_NOT_RUN.get(rc, "failed")


def untested_touched(status, touched):
    """The variants the change touches (the file-based selection, `select_since`) that did
    not pass: failed, check-failed, or not run for any reason (dropped, left out by --only,
    behind). A gate with any of them is red and stamps nothing: a lane that fails to build or
    never runs is red, not absent."""
    return [v for v in ALL if v in touched and not lane_ok(status.get(v, ""))]


def verdict(status, selected):
    """Green: every selected variant passed, no compile-only check failed, and every step that
    ran passed (a step that did not run says not-run(WHY); an acknowledged output change that
    step:same-detections reported says reported(...))."""
    return (all(lane_ok(status[v]) for v in selected) and "check-failed" not in status.values()
            and all(v == "passed" or v.startswith("not-run")
                    or (k == "step:same-detections" and v.startswith("reported("))
                    for k, v in status.items() if k.startswith("step:")))


ICOUNT_NOTHING = 3  # scripts/op-icount-check.sh: no baseline op in the given crates


def icount_skips(icount):
    """What the op-icount step prints when it has nothing to count."""
    return {ICOUNT_NOTHING: "no baseline op in " + " ".join(icount)}


def record_icount(status, rc, icount):
    """The op-icount step's result, on the Gate-Lanes line like every step that ran: passed;
    nothing to count is a skip the record names; any other failure is failed and also fails the
    aarch64 a76 variant, which turns the verdict red."""
    if rc == 0:
        status["step:op-icount"] = "passed"
    elif rc == ICOUNT_NOTHING:
        status["step:op-icount"] = "not-run(no-baseline-op-in-" + "-".join(icount) + ")"
    else:
        status["step:op-icount"] = "failed"
        status["aarch64:a76"] = "failed"


def icount_crates(crates):
    """The crates scripts/op-icount-check.sh counts the ops of (each and its dependents). Every
    op (eidos-core and its dependents) when the counting tool, the case list or the shared code
    they use may have changed: a change in crates/benches (op_metrics, qemu_icount, every case)
    or outside the crates (scripts/op-metrics.py, op-icount-check.sh, the baseline CSV)."""
    if not crates or "benches" in crates:
        return ["eidos-core"]
    icount = [f"eidos-{c}" if not c.startswith("eidos") else c for c in crates]
    return [c for c in icount if os.path.isdir(os.path.join(ROOT, "crates", c.removeprefix("eidos-")))] \
        or ["eidos-core"]


def run_selection(selected, crates, tree, logdir, check=(), shipped=None, dylib=None, same=None):
    """CHECK: variants not selected that get the compile-only cross check (status `not-run(compiled-only)`).
    SHIPPED: why step:shipped-paths runs (shipped_paths_reason), or None.
    DYLIB: why step:dylib-load runs (dylib_load_reason), or None.
    SAME: (base, report) when step:same-detections runs (same_output_reason), or None."""
    """Run the selected variants; returns {variant: status}. Two tracks side by side under one
    budget of job slots when EIDOS_GATE_PARALLEL=1 (until its proofs land, the default runs every
    step one after another, as before):
    the emulated rvv and armv7 lanes, and everything else."""
    env = gate_env()
    env["EIDOS_GATE_TREE"] = tree
    env.setdefault("EIDOS_GATE_RECORDS", records_dir())
    host_target = env.get("CARGO_TARGET_DIR", os.path.join(ROOT, "target"))
    lanes_target = env.get("EIDOS_LANES_TARGET_DIR", host_target)
    serial = env.get("EIDOS_GATE_PARALLEL") != "1"
    pool = None
    if not serial:
        pool = Pool(budget(env), logdir)
        env = pool.env(env)
    runner = Runner(logdir, pool, parallel=not serial)
    status = {}
    sel = set(selected)
    t_start = time.monotonic()
    check = set(check)
    check_crates = workspace_rdeps(crates) if check else []

    def mark(variants, rc):
        for v in variants:
            status[v] = "passed" if rc == 0 else "failed"

    def host_track():
        if "host:main" in sel:
            rcs = [runner.piece("ci", ["scripts/ci.sh"], env)]
            for section in ("host-scalar", "host-x86-simd", "smoke"):
                rcs.append(runner.piece(f"nostd-{section}", ["scripts/check-nostd.sh", section], env))
            mark(["host:main"], steps_rc(rcs))
            mark(["host:checks"], rcs[0])  # ci.sh runs the checks first
        elif "host:checks" in sel:
            mark(["host:checks"], runner.piece("ci-checks", ["scripts/ci.sh", "checks"], env))
        if shipped:
            rc = runner.piece("shipped-paths", ["scripts/check-shipped-paths.sh"], env)
            status["step:shipped-paths"] = "passed" if rc == 0 else "failed"
        if dylib:
            rc = runner.piece("dylib-load", ["scripts/check-dylib-load.sh"], env)
            status["step:dylib-load"] = "passed" if rc == 0 else "failed"
        if same:
            base_rev, report = same
            rc = runner.piece("same-detections", ["scripts/check-same-detections.sh",
                                                  *(["--report"] if report else []), base_rev],
                              env, skips=SAME_DETECTIONS_SKIPS)
            log = os.path.join(logdir, "same-detections.log")
            status["step:same-detections"] = same_detections_status(
                rc, open(log, errors="replace").read() if os.path.exists(log) else "")
        for v in LANES["bare"]:
            if f"bare:{v}" in sel:
                mark([f"bare:{v}"], runner.piece(f"nostd-{BARE_SECTION[v]}",
                                                 ["scripts/check-nostd.sh", BARE_SECTION[v]], env))
        lane_piece("aarch64")
        check_piece("aarch64")
        for v in LANES["bare"]:
            if f"bare:{v}" in check:
                rc = runner.piece(f"check-nostd-{BARE_SECTION[v]}", ["scripts/check-nostd.sh", BARE_SECTION[v]],
                                  dict(env, NOSTD_CHECK_ONLY="1"))
                status[f"bare:{v}"] = COMPILED if rc == 0 else "check-failed"

    def check_piece(lane):
        """The compile-only cross check of a lane none of whose variants run (scripts/ci-backend-lanes.sh
        LANES_CHECK_ONLY: the lane's target, features and flags, on the touched crates and their
        reverse dependencies)."""
        variants = [v for v in LANES[lane] if f"{lane}:{v}" in check]
        if not variants or any(f"{lane}:{v}" in sel for v in LANES[lane]):
            return
        if not check_crates:
            return
        lenv = dict(env, CARGO_TARGET_DIR=lanes_target, LANES_CHECK_ONLY="1", LANES_CRATES=" ".join(check_crates))
        rc = runner.piece(f"check-{lane}", ["scripts/ci-backend-lanes.sh", lane, "0", "1"], lenv)
        for v in variants:
            # Exit 3: no crate of the list builds for this lane (nothing to check): not run, never compiled.
            status[f"{lane}:{v}"] = (COMPILED if rc == 0 else
                                     "not-run(nothing-to-check)" if rc == 3 else "check-failed")

    def lane_piece(lane):
        variants = [v for v in LANES[lane] if f"{lane}:{v}" in sel]
        if not variants:
            return
        results = os.path.join(logdir, f"lane-{lane}.tsv")
        lenv = dict(env, CARGO_TARGET_DIR=lanes_target, LANES_VARIANTS=" ".join(variants),
                    LANES_RESULT_FILE=results)
        open(results, "w").close()
        rc = runner.piece(f"lane-{lane}", ["scripts/ci-backend-lanes.sh", lane, "0", "1"], lenv)
        rows = [l.rstrip("\n").split("\t") for l in open(results) if l.strip()]
        nokey = sum(1 for r in rows if r[1] != "*" and r[6] == "-" and r[5] != "not-run")
        if nokey:
            print(f"==> gate: lane-{lane}: {nokey} of {len(rows)} runs had no content key (not reusable; see the lane log)")
        for v in LANES[lane]:
            if v not in variants and f"{lane}:{v}" in check:
                # The lane's build is the same for every variant: this one compiled, did not run.
                status[f"{lane}:{v}"] = COMPILED if rc == 0 else "check-failed"
        log = os.path.join(logdir, f"lane-{lane}.log")
        done = lane_done(open(log, errors="replace").read() if os.path.exists(log) else "")
        for v, st in variant_statuses(variants, rows, rc, done).items():
            status[f"{lane}:{v}"] = st
        if lane == "aarch64":
            icount = icount_crates(crates)
            # op-icount runs JOBS (4) qemu cases at once outside the pool: it holds that many slots.
            jobs = int(env.get("JOBS", "4"))
            rc = runner.piece("op-icount", ["scripts/op-icount-check.sh", *icount], env,
                              slots=min(jobs, pool.n) if pool else 0, skips=icount_skips(icount))
            record_icount(status, rc, icount)

    def emulated_track():
        lane_piece("rvv")
        lane_piece("armv7")
        check_piece("rvv")
        check_piece("armv7")

    if serial:
        host_track()
        emulated_track()
    else:
        errors = []

        def guarded(fn):
            try:
                fn()
            except BaseException as e:  # a crash in a track fails the gate, it is never lost
                errors.append(e)

        tracks = [threading.Thread(target=guarded, args=(fn,)) for fn in (emulated_track, host_track)]
        for t in tracks:
            t.start()
        for t in tracks:
            t.join()
        if errors:
            raise errors[0]
    with open(os.path.join(logdir, "pieces.tsv"), "w") as f:
        for name, rc, wall, cpu in runner.rows:
            f.write(f"{name}\t{rc}\t{wall:.0f}\t{cpu:.0f}\n")
    wall = time.monotonic() - t_start
    cpu = sum(r[3] for r in runner.rows)
    print(f"==> gate: {'serial' if serial else 'two tracks'}: wall {wall:.0f}s cpu {cpu:.0f}s"
          f" (pieces summed wall {sum(r[2] for r in runner.rows):.0f}s)")
    return status


# The line each gate script prints as its last, after every step it runs passed:
# a step whose log lacks it did not run to its end, whatever its exit status.
END_MARKERS = {
    "ci.sh": r"^CI_DONE ",
    "check-nostd.sh": r"^no_std checks passed",
    "ci-backend-lanes.sh": r"^LANE_DONE ",
    "op-icount-check.sh": r"^OP_ICOUNT_DONE fail=0 ",
    "check-shipped-paths.sh": r"^SHIPPED_PATHS_DONE hits=0 ",
    "check-dylib-load.sh": r"^DYLIB_LOAD_DONE$",
    "check-same-detections.sh": r"^SAME_DETECTIONS_DONE ",
}


def end_marker(cmd):
    return END_MARKERS.get(os.path.basename(cmd[0])) if cmd else None


def steps_rc(rcs):
    """The exit status of a lane made of several steps: 0 only when every step
    returned exactly 0. A step whose process was killed returns a negative
    status from subprocess, so max() would have passed it."""
    return 0 if rcs and all(rc == 0 for rc in rcs) else 1


def lane_done(text):
    """The `fail=N` of the lane script's last LANE_DONE line, or None when the
    script did not reach its end (scripts/ci-backend-lanes.sh prints it last)."""
    found = None
    for line in text.splitlines():
        m = re.match(r"LANE_DONE .* fail=(\d+)\s*$", line)
        if m:
            found = int(m.group(1))
    return found


def variant_statuses(variants, rows, rc, done):
    """Each selected variant's status from the lane's result rows (lane,
    variant, crate, kind, name, pass|fail|reused|not-run, key), the lane's exit
    status and its LANE_DONE fail count. A variant passes only when it has rows,
    none failed, and the lane proved it finished: LANE_DONE printed with a fail
    count equal to the fail rows (a run the rows do not show fails everything)."""
    fails = sum(1 for r in rows if r[5] == "fail")
    whole = done is not None and done == fails and (rc == 0) == (fails == 0)
    out = {}
    for v in variants:
        # not-run rows: crates with no tests of their own (built, not run).
        mine = [r[5] for r in rows if r[1] in (v, "*") and r[5] != "not-run"]
        if not whole or not mine or "fail" in mine:
            out[v] = "failed"
        elif any(s == "reused" for s in mine):
            # The shared grammar: N of the variant's M runs reused a green run's result.
            out[v] = f"passed({sum(s == 'reused' for s in mine)}-of-{len(mine)}-reused)"
        else:
            out[v] = "passed"
    return out


def trailer_of(status):
    toks = []
    for v in ALL:
        toks.append(f"{v}={status.get(v, 'not-run')}")
    # Steps: one that ran (step:shipped-paths=passed), or one of a variant that did not run
    # although the variant did (step:NAME=not-run(reason)).
    toks += [f"{k}={v}" for k, v in sorted(status.items()) if k.startswith("step:")]
    return "Gate-Lanes: " + " ".join(toks)


def write_record(tree, base, trailer, green):
    head = git("rev-parse", "HEAD").strip()
    with open(os.path.join(records_dir(), "gates.tsv"), "a") as f:
        f.write("\t".join([tree, base, head, datetime.datetime.now().isoformat(timespec="seconds"),
                           "1" if green else "0", trailer]) + "\n")


def gate_records():
    path = os.path.join(records_dir(), "gates.tsv")
    out = []
    if os.path.exists(path):
        with open(path) as f:
            for line in f:
                c = line.rstrip("\n").split("\t")
                if len(c) == 6:
                    out.append(c)
    return out


def green_record(tree):
    for c in reversed(gate_records()):
        if c[0] == tree and c[4] == "1":
            return c
    return None


def variant_bases(fallback, limit=200):
    """Per variant, the nearest first-parent ancestor of HEAD whose gate
    trailers say it passed (or reused) there and whose tree has a green
    record: the change is everything since then. A variant with no such
    ancestor within LIMIT commits takes FALLBACK (the merge-base with
    UPSTREAM)."""
    bases = {}
    for c in git("rev-list", "--first-parent", f"--max-count={limit}", "HEAD").split():
        if len(bases) == len(ALL):
            break
        msg = git("log", "-1", "--format=%B", c)
        trees = [l for l in msg.splitlines() if l.startswith("Gate-Tree:")]
        if not trees:
            continue
        tree = trees[-1].split(":", 1)[1].strip()
        if tree != git("rev-parse", f"{c}^{{tree}}").strip() or not green_record(tree):
            continue
        lanes = parse_trailer(msg)
        for v in ALL:
            if v not in bases and lane_ok(lanes.get(v, "")):
                bases[v] = c
    if fallback:
        for v in ALL:
            bases.setdefault(v, fallback)
    return bases


def select_since(bases):
    """select_default per distinct base; each variant keeps its own base's verdict."""
    picks, crates, cache = {}, set(), {}
    for v in ALL:
        b = bases[v]
        if b not in cache:
            cache[b] = select_default(b)
        p, c, _ = cache[b]
        if v in p:
            picks[v] = p[v]
            crates |= set(c)
    return picks, sorted(crates)


def cmd_run(a):
    if UPSTREAM == DEFAULT_UPSTREAM:
        git("fetch", "-q", "origin", check=False)
    base = git("merge-base", UPSTREAM, "HEAD").strip()
    bases = variant_bases(base) if not a.catch_up else {v: base for v in ALL}
    picks, crates = select_since(bases)
    behind_now = behind(UPSTREAM)
    blocked = blocks()
    forced = {}
    for v, (last, n, days) in behind_now.items():
        if n > DRIFT_COMMITS or days > DRIFT_DAYS:
            forced[v] = f"drift: {n} commits, {days:.1f} days behind"
    for v, text in blocked.items():
        if v in picks:
            forced[v] = f"blocked: {text}"
    if a.catch_up:
        if git("status", "--porcelain").strip():
            sys.exit("gate: --catch-up needs a clean worktree")
        if git("rev-parse", "HEAD").strip() != git("rev-parse", UPSTREAM).strip():
            sys.exit(f"gate: --catch-up runs on {UPSTREAM}; check it out (detached) first")
        default = {v: {f"behind {n}"} for v, (last, n, days) in behind_now.items() if n > 0}
        forced = {}
    else:
        default = dict(picks)
    for v, why in forced.items():
        default.setdefault(v, set()).add(why)
    dropped = {}
    for d in a.drop:
        lane, _, reason = d.partition(":")
        # LANE:VARIANT:REASON or LANE:REASON
        names = [lane]
        if f"{lane}:{reason.split(':', 1)[0]}" in ALL:
            names = [f"{lane}:{reason.split(':', 1)[0]}"]
            reason = reason.split(":", 1)[1] if ":" in reason else ""
        if not reason:
            sys.exit(f"gate: --drop {d}: give a reason (LANE:REASON)")
        for v in expand(names):
            if v in forced:
                sys.exit(f"gate: --drop {v}: cannot drop ({forced[v]})")
            if v in default:
                dropped[v] = reason
    added = expand(a.lanes.replace(",", " ").split()) if a.lanes else []
    selected = ordered([v for v in default if v not in dropped] + added)
    if a.only:
        # Exactly these lanes: the rest stay behind for their catch-up, whatever drifted.
        if a.catch_up or a.lanes or a.drop:
            sys.exit("gate: --only goes alone (not with --lanes, --drop or --catch-up)")
        selected = ordered(expand(a.only.replace(",", " ").split()))
        default = {v: {"--only"} for v in selected}
    print("gate: base", base[:12], "| per-lane bases:",
          " ".join(sorted({f"{bases[v][:9]}" for v in ALL})))
    for v in ALL:
        if v in selected:
            why = "; ".join(sorted(default.get(v, {"--lanes"})))[:200]
            print(f"  {v:20} run      {why}")
        elif v in dropped:
            print(f"  {v:20} not run  (dropped: {dropped[v]})")
        else:
            last, n, days = behind_now[v]
            print(f"  {v:20} not run  ({n} commits behind)")
    partial = len(selected) < len(ALL)
    # Variants that do not run get the compile-only cross check when crate code changed
    # (a caller or a dependent can break a lane the files do not name).
    check = [] if a.catch_up or a.only or not crates else [
        v for v in ALL if v not in selected and v not in dropped]
    if check:
        print(f"  compile-only cross check (status `not-run(compiled-only)`): {' '.join(check)}")
    if "aarch64:a76" in selected:
        print(f"  op-icount counts the ops of: {' '.join(icount_crates(crates))}")
    changed = [f for f in changed_files(base) if not licence_only(base, f)]
    shipped = None if a.catch_up else shipped_paths_reason(changed, set(selected) >= set(ALL))
    if shipped and "host:main" not in selected:
        selected = ordered(selected + ["host:main"])
    print(f"  step:shipped-paths   {'run      ' + shipped if shipped else 'not run  (no shipped-build input changed)'}")
    full = set(selected) >= set(ALL)
    dylib = None if a.catch_up else dylib_load_reason(
        changed, full, [] if full or not crates else workspace_rdeps(crates))
    print(f"  step:dylib-load      {'run      ' + dylib if dylib else 'not run  (the loader plugin builds from nothing changed)'}")
    same = None if a.catch_up else same_output_reason(base, a.same_output, changed)
    print(f"  step:same-detections {'run      ' + same[0] + ' (against ' + base[:12] + ')' if same else 'not run  (no commit claims Output: unchanged; the toolchain did not change)'}")
    if a.dry_run:
        return 0
    if not selected and not check:
        sys.exit("gate: nothing selected")
    tree = worktree_tree()
    # Kept for re-checking a landed gate by its end markers: never a temporary dir.
    logs = os.environ.get("EIDOS_GATE_LOGS") or os.path.join(AREA, "logs", "gate")
    os.makedirs(logs, exist_ok=True)
    logdir = tempfile.mkdtemp(prefix="eidos-gate.", dir=logs)
    print("gate: logs in", logdir)
    status = run_selection(selected, crates, tree, logdir, check=check, shipped=shipped, dylib=dylib,
                           same=(base, same[1]) if same else None)
    for v, reason in dropped.items():
        status[v] = "not-run(dropped:" + re.sub(r"[^A-Za-z0-9_.,/-]+", "_", reason) + ")"
    for v in ALL:
        status.setdefault(v, "not-run(behind)")
    untested = [] if a.catch_up else untested_touched(status, picks)
    green = verdict(status, selected) and not untested
    if untested:
        print("gate: RED: the change touches lanes that did not pass: "
              + ", ".join(f"{v} {status.get(v, 'not-run')}" for v in untested))
    if a.catch_up:
        head = git("rev-parse", "HEAD").strip()
        with open(os.path.join(records_dir(), "catchup.tsv"), "a") as f:
            for v in selected:
                f.write(f"{head}\t{v}\t{status[v]}\t{datetime.datetime.now().isoformat(timespec='seconds')}\n")
        for v in selected:
            if lane_ok(status[v]):
                clear_block(v)
            else:
                bisect(v, behind_now[v][0], head, crates, logdir)
    else:
        for v in selected:
            if lane_ok(status[v]):
                clear_block(v)
    trailer = trailer_of(status)
    write_record(tree, base, trailer, green)
    summary = ", ".join(f"{v} {status[v]}" for v in [*ALL, *sorted(k for k in status if k.startswith("step:"))])
    note = partial_note(status) if partial and green else ""
    print(f"GATE {'green' if green else 'RED'}{f' (partial: {note})' if note else ''}: {summary}")
    if green and not a.catch_up:
        print("Commit with these trailers (scripts/gate.sh --trailer prints them again):")
        print(trailer)
        print(f"Gate-Tree: {tree}")
    print_behind(UPSTREAM)
    return 0 if green else 1


def bisect(variant, good, bad, crates, logdir):
    """Find the first first-parent commit in (good, bad] where VARIANT fails; block the variant."""
    if not good:
        set_block(variant, f"red at {bad[:12]} (no earlier pass to bisect from)")
        return
    revs = git("rev-list", "--first-parent", "--reverse", f"{good}..{bad}").split()
    lo, hi = 0, len(revs) - 1  # revs[hi] is red
    start = git("rev-parse", "HEAD").strip()
    try:
        while lo < hi:
            mid = (lo + hi) // 2
            git("checkout", "-q", "--detach", revs[mid])
            st = run_selection([variant], crates, worktree_tree(), logdir).get(variant)
            print(f"gate: bisect {variant}: {revs[mid][:12]} {st}", flush=True)
            if lane_ok(st):
                lo = mid + 1
            else:
                hi = mid
    finally:
        git("checkout", "-q", "--detach", start)
    set_block(variant, f"first red at {revs[hi][:12]} (bisected over {len(revs)} commits)")
    print(f"gate: {variant} blocked: first red at {revs[hi][:12]}")


def print_behind(rev):
    b = behind(rev)
    bl = blocks()
    print(f"lanes behind on {rev}:")
    for v in ALL:
        last, n, days = b[v]
        state = "current" if n == 0 else f"{n} commits, {days:.1f} days behind"
        print(f"  {v:20} {state:32} last pass {last[:12] if last else 'none'}"
              f"{'  BLOCKED ' + bl[v] if v in bl else ''}")


def cmd_trailer(a):
    tree = worktree_tree()
    rec = green_record(tree)
    if not rec:
        sys.exit(f"gate: no green gate record for this tree ({tree}); run scripts/gate.sh")
    print(rec[5])
    print(f"Gate-Tree: {tree}")


def is_notes(path):
    """Docs and notes: Markdown anywhere and the licence texts. No build, test
    or lane reads them (the text checks do, and verify-push runs those), so a
    commit that changes only these never costs a gate run. Data under docs/
    (eidos-ops.toml, the op-icount baseline, the matrix CSV) is code."""
    name = os.path.basename(path)
    return path.endswith(".md") or name.startswith("LICENSE")


def code_paths(paths):
    return {p for p in paths if not is_notes(p)}


def gated_ancestor(head, limit=64):
    """The nearest first-parent commit with gate trailers, and the commits
    above it (newest first)."""
    above = []
    for c in git("rev-list", "--first-parent", f"--max-count={limit}", head).split():
        msg = git("log", "-1", "--format=%B", c)
        lanes = [l for l in msg.splitlines() if l.startswith("Gate-Lanes:")]
        trees = [l for l in msg.splitlines() if l.startswith("Gate-Tree:")]
        if lanes and trees:
            return c, lanes[-1], trees[-1].split(":", 1)[1].strip(), above
        above.append(c)
    return None, None, None, above


def run_text_checks():
    """The text checks a notes-only change needs (ci.sh checks: formatting,
    file sizes, names, inventory, gate settings). Seconds, not a gate."""
    if os.environ.get("EIDOS_VERIFY_PUSH_NO_TEXT_CHECKS") == "1":  # unit tests only
        return
    r = subprocess.run([os.path.join(ROOT, "scripts", "ci.sh"), "checks"], cwd=ROOT)
    if r.returncode:
        sys.exit("REFUSED: the text checks failed on the notes-only commits (scripts/ci.sh checks)")


def cmd_verify_push(a):
    head = git("rev-parse", a.rev).strip()
    gated, lanes_trailer, tested_trailer, above = gated_ancestor(head)
    if gated is None:
        sys.exit("REFUSED: no commit in the tip's first-parent history has Gate-Lanes/Gate-Tree trailers (scripts/gate.sh --trailer)")
    lanes_line = [lanes_trailer]
    tree_line = [f"Gate-Tree: {tested_trailer}"]
    notes_only = False
    if above:
        changed = set(git("diff", "--name-only", gated, head).split())
        code = code_paths(changed)
        if code:
            sys.exit(f"REFUSED: the commits above the gated commit {gated[:12]} change code, not only docs and notes "
                     f"({' '.join(sorted(code)[:5])}); gate the tip (scripts/gate.sh --trailer)")
        run_text_checks()
        notes_only = True
        print(f"gate: {len(above)} docs/notes-only commit(s) above gated {gated[:12]}; text checks passed, no gate run needed")
    tested = tree_line[-1].split(":", 1)[1].strip()
    rec = green_record(tested)
    if not rec:
        sys.exit(f"REFUSED: no green gate record for tree {tested}")
    if rec[5] != lanes_line[-1]:
        sys.exit(f"REFUSED: the Gate-Lanes trailer differs from the record of tree {tested}:\n"
                 f"  commit: {lanes_line[-1]}\n  record: {rec[5]}")
    tree = git("rev-parse", f"{head}^{{tree}}").strip()
    if tree != tested:
        # Compare the CODE trees: docs and notes never need a gate.
        base = rec[1]
        moved = code_paths(git("diff", "--name-only", base, a.onto).split())
        mine = code_paths(git("diff", "--name-only", base, tested).split())
        differs = code_paths(git("diff", "--name-only", tested, tree).split())
        if not differs:
            if not notes_only:
                run_text_checks()
            print(f"gate: tested tree {tested[:12]}; the pushed tree differs only in docs and notes")
        else:
            if moved & mine:
                sys.exit(f"REFUSED: the upstream branch changed files the change also changes ({' '.join(sorted(moved & mine)[:5])}); rerun the gate")
            if not differs <= moved:
                sys.exit(f"REFUSED: the pushed tree differs from the tested one in files the upstream branch did not move "
                         f"({' '.join(sorted(differs - moved)[:5])}); rerun the gate")
            read = carried_inputs(mine, differs)
            if read:
                sys.exit(f"REFUSED: the upstream branch changed inputs of the lanes tree {tested[:12]} passed "
                         f"({' '.join(read[:5])}{' ...' if len(read) > 5 else ''}); rerun the gate on the rebased tree")
            run_text_checks()  # these read every file
            print(f"gate: tested tree {tested[:12]}, pushed after a rebase over {len(differs)} files the upstream branch moved, none an input of its lanes")
    # A record made before every touched lane had to pass, or by hand: refuse it as well.
    picks, _ = select_since(variant_bases(rec[1]))
    untested = untested_touched(parse_trailer(rec[5]), picks)
    if untested:
        sys.exit(f"REFUSED: the change touches lanes the record of tree {tested[:12]} did not pass: "
                 + ", ".join(f"{v}={parse_trailer(rec[5]).get(v, 'absent')}" for v in untested))
    bl = blocks()
    for v in bl:
        if rec[5].find(f"{v}=passed") < 0 and rec[5].find(f"{v}=reused") < 0:
            picks, _, _ = select_default(rec[1])
            if v in picks:
                sys.exit(f"REFUSED: {v} is blocked ({bl[v]}) and this change touches it without passing it")
    print("gate: record ok:", lanes_line[-1])


def cmd_behind(a):
    print_behind(a.rev)


def cmd_release_check(a):
    commit = git("rev-parse", a.commit).strip()
    lanes = parse_trailer(git("log", "-1", "--format=%B", commit))
    caught = {v for c, v, s, _ in catchups() if c == commit and lane_ok(s)}
    missing = [v for v in ALL if not lane_ok(lanes.get(v, "")) and v not in caught]
    if missing:
        print(f"release-check: REFUSED for {commit[:12]}: not passed at this commit: {' '.join(missing)}")
        print("  (the user's tagging step runs `scripts/gate.sh --lanes all` on this exact commit first)")
        return 1
    print(f"release-check: every lane passed at {commit[:12]}")
    return 0


BACKEND_LANES = ("aarch64", "armv7", "rvv")


def cmd_check_only(a):
    """Cheap pre-gate check: run each chosen backend lane's `clippy --all-targets
    -D warnings` and test-binary build (`cargo test --no-run`) without qemu and
    without writing a gate record."""
    spec_tokens = []
    if a.check_only:
        spec_tokens += a.check_only.replace(",", " ").split()
    if a.lanes:
        spec_tokens += a.lanes.replace(",", " ").split()
    base = git("merge-base", UPSTREAM, "HEAD", check=False).strip() or git("rev-parse", "HEAD").strip()
    bases = variant_bases(base)
    picks, crates = select_since(bases)
    if spec_tokens:
        variants = expand(spec_tokens)
        lanes = [l for l in BACKEND_LANES if any(v.startswith(f"{l}:") for v in variants)]
        non_backend = [v for v in variants if v.split(":", 1)[0] not in BACKEND_LANES]
        if non_backend:
            print(f"gate --check-only: ignoring non-backend lanes: {' '.join(non_backend)}")
    else:
        lanes = [l for l in BACKEND_LANES if any(v.startswith(f"{l}:") for v in picks)]
        if not lanes:
            lanes = list(BACKEND_LANES)
    if not lanes:
        sys.exit("gate --check-only: no backend lanes selected (choose from: aarch64, armv7, rvv, all)")
    env = gate_env()
    env["LANES_CHECK_ONLY"] = "clippy"
    check_crates = []
    if env.get("LANES_CRATES"):
        check_crates = env["LANES_CRATES"].split()
    elif crates:
        check_crates = workspace_rdeps(crates)
        env["LANES_CRATES"] = " ".join(check_crates)
    print(f"gate --check-only: lanes={' '.join(lanes)} crates={' '.join(check_crates) if check_crates else '(all lane crates)'}")
    if a.dry_run:
        return 0
    failed = []
    for lane in lanes:
        print(f"==> check-only: {lane} (clippy --all-targets -D warnings + test build)", flush=True)
        rc = subprocess.run(["scripts/ci-backend-lanes.sh", lane, "0", "1"], cwd=ROOT, env=env).returncode
        if rc not in (0, 3):
            failed.append(lane)
    if failed:
        print(f"CHECK-ONLY RED: failed lanes: {' '.join(failed)}")
        return 1
    print(f"CHECK-ONLY green: {' '.join(lanes)}")
    return 0


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="cmd", required=True)
    r = sub.add_parser("run")
    r.add_argument("--lanes", default="")
    r.add_argument("--drop", action="append", default=[])
    r.add_argument("--only", default="", metavar="LANES",
                   help="Run exactly these lanes; every other variant is recorded not-run(behind)")
    r.add_argument("--dry-run", action="store_true")
    r.add_argument("--same-output", action="store_true",
                   help="Run step:same-detections as a commit trailer `Output: unchanged` does")
    r.add_argument("--catch-up", action="store_true")
    r.add_argument("--check-only", nargs="?", const="", default=None, metavar="LANES",
                   help="Pre-gate check: clippy --all-targets -D warnings + test build (no qemu, no gate record)")
    sub.add_parser("trailer")
    v = sub.add_parser("verify-push")
    v.add_argument("rev", nargs="?", default="HEAD")
    v.add_argument("--onto", default=UPSTREAM)
    b = sub.add_parser("behind")
    b.add_argument("rev", nargs="?", default=UPSTREAM)
    rc = sub.add_parser("release-check")
    rc.add_argument("commit")
    a = p.parse_args()
    if a.cmd == "run" and a.check_only is not None:
        sys.exit(cmd_check_only(a) or 0)
    if a.cmd == "run" and not a.dry_run:
        if not in_checkout():
            sys.exit(run_in_checkout(sys.argv[2:]))
        if os.environ.get("EIDOS_GATE_LOCKED") != _lock_holder():
            line = take_lock(f"run in place in {ROOT}")
            try:
                sys.exit(cmd_run(a) or 0)
            finally:
                drop_lock(line)
    fn = {"run": cmd_run, "trailer": cmd_trailer, "verify-push": cmd_verify_push, "behind": cmd_behind,
          "release-check": cmd_release_check}[a.cmd]
    sys.exit(fn(a) or 0)


if __name__ == "__main__":
    main()
