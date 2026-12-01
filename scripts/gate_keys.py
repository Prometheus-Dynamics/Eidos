#!/usr/bin/env python3
"""Content keys and green-run records for the gate's test runs.

A key names everything a test run's result depends on, so a run whose key
equals the key of an earlier green run can reuse that result instead of
running again:

  * every artifact cargo built for the run (test binaries, and the rlibs and
    rmetas of every dependency: they are what the doctests link against),
    by content;
  * the run's runtime inputs: the git-tracked and untracked (not ignored) files of the crate's directory
    and of every top-level repo entry a test binary names as `../../ENTRY`
    (the fixtures `env!("CARGO_MANIFEST_DIR")/../../ENTRY` reaches), by
    content, read from the working tree;
  * the workspace files every build and doctest compile reads (Cargo.toml,
    Cargo.lock, rust-toolchain.toml, .cargo/), by content;
  * the environment a test can read: every variable whose name a tracked
    `.rs` file under crates/ passes to `env::var`/`var_os`, and every
    variable with a prefix in ENV_PREFIXES, except the gate's own
    bookkeeping (ENV_SKIP), by value;
  * the strings the caller passes (`--part`): the qemu CPU and the expected
    states, the runner and tool versions, the scripts' contents, the
    command's arguments.

A variable outside CARGO*/RUST* whose value is an existing file is keyed by the
file's content too; one naming a directory gives no key (the run always runs). Only a green run is recorded, and a lookup compares whole keys: nothing of an
old run is trusted unless every input is byte-identical.

  gate_keys.py key --build-json FILE --crate-dir DIR [--part TEXT]...
  gate_keys.py lookup --records DIR KEY          # prints "TREE COMMIT" of a green run, or nothing
  gate_keys.py record --records DIR KEY LANE VARIANT CRATE KIND
  gate_keys.py tree                              # the working tree's git tree id (untracked included)
"""

import argparse
import fcntl
import hashlib
import json
import os
import re
import subprocess
import sys
import tempfile
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
WORKSPACE_INPUTS = ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml", ".cargo"]
ENV_PREFIXES = ("EIDOS_", "ACCEL_", "ARM_", "RVV_", "QEMU_", "CARGO_", "RUST", "NEXTEST_",
                "VK_", "LD_", "RAYON_")
# The gate's bookkeeping: where tokens and records live, and how many jobs build
# (a build's output is keyed by content already).
# EIDOS_AREA: the working area (scripts/setup-workarea.sh), a directory no test reads.
# OPM_TMP: where qemu_icount puts its FIFOs (the working area sets it to a
# directory); where they live does not change what a run measures.
# CARGO_HOME, EIDOS_CARGO_HOME, EIDOS_CARGO_RUN_HOMES: which copy of the gate's cargo
# home a run resolves in (scripts/cargo-home.sh); the crates in it are the lock file's,
# and the binaries built from them are keyed by content.
ENV_SKIP = {"EIDOS_QEMU_TOKENS", "EIDOS_AREA", "OPM_TMP", "CARGO_BUILD_JOBS", "CARGO_MAKEFLAGS",
            "CARGO_HOME", "EIDOS_CARGO_HOME", "EIDOS_CARGO_RUN_HOMES"}
# The gate's and the lanes' own settings (records, logs, upstream, target dirs,
# selection): no test reads them.
ENV_SKIP_PREFIXES = ("EIDOS_GATE_", "EIDOS_LANES_")


def file_digest(path, cache):
    st = os.stat(path)
    tag = (path, st.st_size, st.st_mtime_ns, st.st_ino)
    if tag in cache:
        return cache[tag]
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    cache[tag] = h.hexdigest()
    return cache[tag]


def artifacts(build_json):
    """Every file cargo reported for the build, and the test executables."""
    files, executables = set(), set()
    with open(build_json) as f:
        for line in f:
            try:
                m = json.loads(line)
            except ValueError:
                continue
            if m.get("reason") != "compiler-artifact":
                continue
            for name in m.get("filenames") or []:
                files.add(name)
            if m.get("executable"):
                files.add(m["executable"])
                executables.add(m["executable"])
    return sorted(files), sorted(executables)


def tracked(paths):
    # Tracked and untracked (not ignored) files: a new fixture counts before it is added.
    out = subprocess.run(["git", "-C", ROOT, "ls-files", "-z", "--cached", "--others", "--exclude-standard",
                          "--", *paths],
                         check=True, capture_output=True).stdout
    return sorted(p for p in out.decode().split("\0") if p)


def named_entries(paths):
    """Top-level repo entries the files name as `../../ENTRY` (binaries, and the
    crate's sources, which the doctests compile at run time)."""
    tops = {p.split("/", 1)[0] for p in tracked(["."])}
    named = set()
    pattern = re.compile(rb"\.\./\.\./([A-Za-z0-9_.-]+)")
    for path in paths:
        with open(path, "rb") as f:
            for m in pattern.finditer(f.read()):
                entry = m.group(1).decode()
                if entry in tops:
                    named.add(entry)
    return sorted(named)


def env_names():
    pattern = re.compile(rb"var(?:_os)?\(\s*\"([A-Za-z0-9_]+)\"")
    names = set()
    for rel in tracked(["crates"]):
        if rel.endswith(".rs"):
            with open(os.path.join(ROOT, rel), "rb") as f:
                names.update(m.group(1).decode() for m in pattern.finditer(f.read()))
    names.update(k for k in os.environ if k.startswith(ENV_PREFIXES))
    return sorted(n for n in names - ENV_SKIP if not n.startswith(ENV_SKIP_PREFIXES))


def cmd_key(a):
    cache = {}
    files, executables = artifacts(a.build_json)
    if not executables:
        sys.exit("gate_keys: no test executables in " + a.build_json)
    h = hashlib.sha256()
    # The key format: bump it with any change to what a key covers or how it hashes it
    # (the lanes no longer hash this file, so old records must not match a new format).
    h.update(b"eidos-gate-key-v2\0")
    for path in files:
        h.update(b"artifact\0" + os.path.basename(path).encode() + b"\0")
        h.update(file_digest(path, cache).encode())
    crate_dir = os.path.relpath(os.path.abspath(a.crate_dir), ROOT)
    crate_files = [os.path.join(ROOT, p) for p in tracked([crate_dir])]
    inputs = [crate_dir] + WORKSPACE_INPUTS + named_entries(executables + crate_files)
    for rel in tracked(inputs):
        full = os.path.join(ROOT, rel)
        h.update(b"input\0" + rel.encode() + b"\0")
        h.update(file_digest(full, cache).encode() if os.path.isfile(full) else b"missing")
    for name in env_names():
        value = os.environ.get(name)
        if value and not name.startswith(("CARGO", "RUST")) and os.path.exists(value):
            if not os.path.isfile(value):
                # A directory a test may read: its content is not keyed, so the run gets no key.
                sys.exit(f"gate_keys: {name} names a directory ({value}); no key, the run is not reused")
            # A file (the gate's VK_ICD_FILENAMES, say): keyed by content as well.
            h.update(b"envfile\0" + file_digest(value, cache).encode())
        h.update(b"env\0" + name.encode() + b"\0")
        h.update(b"unset" if value is None else b"=" + value.encode() + b"\0")
    for part in a.part:
        h.update(b"part\0" + part.encode() + b"\0")
    print(h.hexdigest())


def records_file(d):
    os.makedirs(d, exist_ok=True)
    return os.path.join(d, "keys.tsv")


def cmd_lookup(a):
    path = records_file(a.records)
    if not os.path.exists(path):
        return
    with open(path) as f:
        for line in f:
            cols = line.rstrip("\n").split("\t")
            if cols and cols[0] == a.key:
                print(cols[6], cols[7])
                return


def working_tree():
    """The tree id the working tree would commit as (tracked edits and untracked files, .gitignore applied)."""
    with tempfile.TemporaryDirectory() as tmp:
        env = dict(os.environ, GIT_INDEX_FILE=os.path.join(tmp, "index"))
        subprocess.run(["git", "-C", ROOT, "read-tree", "HEAD"], env=env, check=True)
        subprocess.run(["git", "-C", ROOT, "add", "-A"], env=env, check=True)
        return subprocess.run(["git", "-C", ROOT, "write-tree"], env=env, check=True,
                              capture_output=True, text=True).stdout.strip()


def cmd_record(a):
    tree = os.environ.get("EIDOS_GATE_TREE") or working_tree()
    commit = subprocess.run(["git", "-C", ROOT, "rev-parse", "HEAD"], capture_output=True,
                            text=True).stdout.strip()
    head_tree = subprocess.run(["git", "-C", ROOT, "rev-parse", "HEAD^{tree}"], capture_output=True,
                               text=True).stdout.strip()
    # The commit only when the run tested exactly its tree; else the tree alone names it.
    commit = commit if head_tree == tree else "-"
    line = "\t".join([a.key, a.lane, a.variant, a.crate, a.kind,
                      time.strftime("%Y-%m-%dT%H:%M:%S"), tree, commit]) + "\n"
    with open(records_file(a.records), "a") as f:
        fcntl.flock(f, fcntl.LOCK_EX)
        f.write(line)


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="cmd", required=True)
    k = sub.add_parser("key")
    k.add_argument("--build-json", required=True)
    k.add_argument("--crate-dir", required=True)
    k.add_argument("--part", action="append", default=[])
    l = sub.add_parser("lookup")
    l.add_argument("--records", required=True)
    l.add_argument("key")
    r = sub.add_parser("record")
    r.add_argument("--records", required=True)
    for name in ("key", "lane", "variant", "crate", "kind"):
        r.add_argument(name)
    sub.add_parser("tree")
    a = p.parse_args()
    if a.cmd == "key":
        cmd_key(a)
    elif a.cmd == "lookup":
        cmd_lookup(a)
    elif a.cmd == "record":
        cmd_record(a)
    else:
        print(working_tree())


if __name__ == "__main__":
    main()
