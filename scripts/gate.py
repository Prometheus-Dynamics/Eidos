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
dropped). Unknown lane names fail.

Record. A run writes, per variant, passed (ran green), reused (every run of
it reused a green run of equal content key), failed, or not-run (and why), to
the records dir (EIDOS_GATE_RECORDS, default ~/.local/state/eidos-gate) as one
line per gate in gates.tsv, keyed by the tested tree. `gate.sh --trailer`
prints the commit trailers for the current tree's green record:

  Gate-Lanes: host:checks=passed host:main=passed ... armv7:neon0=not-run(behind)
  Gate-Tree: <tree id>

`gate.py verify-push` (safe_push.sh) refuses a push whose tip has no trailers,
whose trailers differ from a green record of their tree, or whose tree differs
from it other than by files the push's base moved and the change did not touch.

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
UPSTREAM = os.environ.get("EIDOS_GATE_UPSTREAM", "origin/dev")
DRIFT_COMMITS = 10
DRIFT_DAYS = 3
VK_ICD = "/usr/share/vulkan/icd.d/lvp_icd.x86_64.json"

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
    if not (path.startswith("docs/") or path.endswith(".md") or path.startswith("LICENSE")):
        return False
    name = os.path.basename(path)
    for p in code:
        if p == path:
            continue
        if name in text_of(p):
            return False
    return True


# --- history: trailers, catch-ups, blocks ----------------------------------------

STATUS_OK = ("passed", "reused")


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
        if status in STATUS_OK:
            caught.setdefault(commit, set()).add(variant)
    now = time.time()
    out = {}
    for v in ALL:
        last, n = None, 0
        for h, ct, lanes in commits:
            if lanes.get(v, "").split("(")[0] in STATUS_OK or v in caught.get(h, ()):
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


class Runner:
    def __init__(self, logdir):
        self.logdir = logdir
        self.rows = []

    def piece(self, name, cmd, env=None):
        """Run one gate step in its own process group; its output goes to the console and a log."""
        log = os.path.join(self.logdir, name.replace(":", "_").replace("/", "_") + ".log")
        print(f"==> gate: {name}: {shlex.join(cmd)}", flush=True)
        r0 = resource.getrusage(resource.RUSAGE_CHILDREN)
        t0 = time.monotonic()
        with open(log, "w") as out:
            p = subprocess.Popen(cmd, cwd=ROOT, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                 stdin=subprocess.DEVNULL, start_new_session=True)
            try:
                for line in iter(p.stdout.readline, b""):
                    out.write(line.decode(errors="replace"))
                    sys.stdout.write(line.decode(errors="replace"))
                rc = p.wait()
            except KeyboardInterrupt:
                os.killpg(p.pid, signal.SIGTERM)
                raise
        wall = time.monotonic() - t0
        r1 = resource.getrusage(resource.RUSAGE_CHILDREN)
        cpu = (r1.ru_utime - r0.ru_utime) + (r1.ru_stime - r0.ru_stime)
        self.rows.append((name, rc, wall, cpu))
        print(f"==> gate: {name}: {'ok' if rc == 0 else f'FAILED (exit {rc})'} wall {wall:.0f}s cpu {cpu:.0f}s",
              flush=True)
        return rc


def gate_env():
    env = dict(os.environ)
    env["VK_DRIVER_FILES"] = VK_ICD
    env["VK_ICD_FILENAMES"] = VK_ICD
    return env


def run_selection(selected, crates, tree, logdir):
    """Run the selected variants; returns {variant: status}."""
    env = gate_env()
    env["EIDOS_GATE_TREE"] = tree
    env.setdefault("EIDOS_GATE_RECORDS", records_dir())
    host_target = env.get("CARGO_TARGET_DIR", os.path.join(ROOT, "target"))
    lanes_target = env.get("EIDOS_LANES_TARGET_DIR", host_target)
    runner = Runner(logdir)
    status = {}
    sel = set(selected)

    def mark(variants, rc):
        for v in variants:
            status[v] = "passed" if rc == 0 else "failed"

    if "host:main" in sel:
        rcs = [runner.piece("ci", ["scripts/ci.sh"], env)]
        for section in ("host-scalar", "host-x86-simd", "smoke"):
            rcs.append(runner.piece(f"nostd-{section}", ["scripts/check-nostd.sh", section], env))
        mark(["host:main"], max(rcs))
        mark(["host:checks"], rcs[0])  # ci.sh runs the checks first
    elif "host:checks" in sel:
        mark(["host:checks"], runner.piece("ci-checks", ["scripts/ci.sh", "checks"], env))
    for v in LANES["bare"]:
        if f"bare:{v}" in sel:
            mark([f"bare:{v}"], runner.piece(f"nostd-{BARE_SECTION[v]}",
                                             ["scripts/check-nostd.sh", BARE_SECTION[v]], env))
    for lane in ("aarch64", "armv7", "rvv"):
        variants = [v for v in LANES[lane] if f"{lane}:{v}" in sel]
        if not variants:
            continue
        results = os.path.join(logdir, f"lane-{lane}.tsv")
        lenv = dict(env, CARGO_TARGET_DIR=lanes_target, LANES_VARIANTS=" ".join(variants),
                    LANES_RESULT_FILE=results)
        open(results, "w").close()
        rc = runner.piece(f"lane-{lane}", ["scripts/ci-backend-lanes.sh", lane, "0", "1"], lenv)
        rows = [l.rstrip("\n").split("\t") for l in open(results) if l.strip()]
        any_fail = any(r[5] == "fail" for r in rows)
        nokey = sum(1 for r in rows if r[1] != "*" and r[6] == "-")
        if nokey:
            print(f"==> gate: lane-{lane}: {nokey} of {len(rows)} runs had no content key (not reusable; see the lane log)")
        for v in variants:
            mine = [r[5] for r in rows if r[1] in (v, "*")]
            if "fail" in mine or (rc != 0 and not any_fail):
                # A failed step outside the runs (`*`), or a failure the lane
                # did not attribute, fails every selected variant of the lane.
                st = "failed"
            elif mine and all(s == "reused" for s in mine):
                st = "reused"
            else:
                st = "passed"
            status[f"{lane}:{v}"] = st
        if lane == "aarch64":
            icount = [f"eidos-{c}" if not c.startswith("eidos") else c for c in crates] or ["eidos-core"]
            icount = [c for c in icount if os.path.isdir(os.path.join(ROOT, "crates", c.removeprefix("eidos-")))] \
                or ["eidos-core"]
            rc = runner.piece("op-icount", ["scripts/op-icount-check.sh", *icount], env)
            if rc != 0:
                status["aarch64:a76"] = "failed"
    with open(os.path.join(logdir, "pieces.tsv"), "w") as f:
        for name, rc, wall, cpu in runner.rows:
            f.write(f"{name}\t{rc}\t{wall:.0f}\t{cpu:.0f}\n")
    wall = sum(r[2] for r in runner.rows)
    cpu = sum(r[3] for r in runner.rows)
    print(f"==> gate: pieces wall {wall:.0f}s cpu {cpu:.0f}s")
    return status


def trailer_of(status):
    toks = []
    for v in ALL:
        toks.append(f"{v}={status.get(v, 'not-run')}")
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


def cmd_run(a):
    if UPSTREAM == "origin/dev":
        git("fetch", "-q", "origin", check=False)
    base = git("merge-base", UPSTREAM, "HEAD").strip()
    picks, crates, _ = select_default(base)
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
    print("gate: base", base[:12])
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
    if a.dry_run:
        return 0
    if not selected:
        sys.exit("gate: nothing selected")
    tree = worktree_tree()
    logdir = tempfile.mkdtemp(prefix="eidos-gate.", dir=os.environ.get("EIDOS_GATE_LOGS"))
    print("gate: logs in", logdir)
    status = run_selection(selected, crates, tree, logdir)
    for v, reason in dropped.items():
        status[v] = "not-run(dropped:" + re.sub(r"[^A-Za-z0-9_.,/-]+", "_", reason) + ")"
    for v in ALL:
        status.setdefault(v, "not-run(behind)")
    green = all(status[v] in STATUS_OK for v in selected)
    if a.catch_up:
        head = git("rev-parse", "HEAD").strip()
        with open(os.path.join(records_dir(), "catchup.tsv"), "a") as f:
            for v in selected:
                f.write(f"{head}\t{v}\t{status[v]}\t{datetime.datetime.now().isoformat(timespec='seconds')}\n")
        for v in selected:
            if status[v] in STATUS_OK:
                clear_block(v)
            else:
                bisect(v, behind_now[v][0], head, crates, logdir)
    else:
        for v in selected:
            if status[v] in STATUS_OK:
                clear_block(v)
    trailer = trailer_of(status)
    write_record(tree, base, trailer, green)
    summary = ", ".join(f"{v} {status[v]}" for v in ALL)
    print(f"GATE {'green' if green else 'RED'}{' (partial)' if partial and green else ''}: {summary}")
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
            if st in STATUS_OK:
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


def cmd_verify_push(a):
    head = git("rev-parse", a.rev).strip()
    msg = git("log", "-1", "--format=%B", head)
    lanes_line = [l for l in msg.splitlines() if l.startswith("Gate-Lanes:")]
    tree_line = [l for l in msg.splitlines() if l.startswith("Gate-Tree:")]
    if not lanes_line or not tree_line:
        sys.exit("REFUSED: the tip commit has no Gate-Lanes/Gate-Tree trailers (scripts/gate.sh --trailer)")
    tested = tree_line[-1].split(":", 1)[1].strip()
    rec = green_record(tested)
    if not rec:
        sys.exit(f"REFUSED: no green gate record for tree {tested}")
    if rec[5] != lanes_line[-1]:
        sys.exit(f"REFUSED: the Gate-Lanes trailer differs from the record of tree {tested}:\n"
                 f"  commit: {lanes_line[-1]}\n  record: {rec[5]}")
    tree = git("rev-parse", f"{head}^{{tree}}").strip()
    if tree != tested:
        base = rec[1]
        moved = set(git("diff", "--name-only", base, a.onto).split())
        mine = set(git("diff", "--name-only", base, tested).split())
        differs = set(git("diff", "--name-only", tested, tree).split())
        if moved & mine:
            sys.exit(f"REFUSED: dev changed files the change also changes ({' '.join(sorted(moved & mine)[:5])}); rerun the gate")
        if not differs <= moved:
            sys.exit(f"REFUSED: the pushed tree differs from the tested one in files dev did not move "
                     f"({' '.join(sorted(differs - moved)[:5])}); rerun the gate")
        print(f"gate: tested tree {tested[:12]}, pushed after a rebase over {len(differs)} files dev moved")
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
    caught = {v for c, v, s, _ in catchups() if c == commit and s in STATUS_OK}
    missing = [v for v in ALL if lanes.get(v, "").split("(")[0] not in STATUS_OK and v not in caught]
    if missing:
        print(f"release-check: REFUSED for {commit[:12]}: not passed at this commit: {' '.join(missing)}")
        print("  (the user's tagging step runs `scripts/gate.sh --lanes all` on this exact commit first)")
        return 1
    print(f"release-check: every lane passed at {commit[:12]}")
    return 0


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="cmd", required=True)
    r = sub.add_parser("run")
    r.add_argument("--lanes", default="")
    r.add_argument("--drop", action="append", default=[])
    r.add_argument("--dry-run", action="store_true")
    r.add_argument("--catch-up", action="store_true")
    sub.add_parser("trailer")
    v = sub.add_parser("verify-push")
    v.add_argument("rev", nargs="?", default="HEAD")
    v.add_argument("--onto", default=UPSTREAM)
    b = sub.add_parser("behind")
    b.add_argument("rev", nargs="?", default=UPSTREAM)
    rc = sub.add_parser("release-check")
    rc.add_argument("commit")
    a = p.parse_args()
    fn = {"run": cmd_run, "trailer": cmd_trailer, "verify-push": cmd_verify_push, "behind": cmd_behind,
          "release-check": cmd_release_check}[a.cmd]
    sys.exit(fn(a) or 0)


if __name__ == "__main__":
    main()
