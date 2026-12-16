#!/usr/bin/env python3
"""Per-op work metrics (docs/op-metrics.md): runs `op_metrics` under the
host's hardware counters, callgrind and qemu, and writes the CSV and the
Markdown page.

  op-metrics.py perf  --bin BIN [--ops IDS] [--sizes S] --out CSV [--core N]
  op-metrics.py cg    --bin BIN --geometry a55|a76 [--ops IDS] [--sizes S] --out CSV [-j N]
  op-metrics.py qemu  --bin BIN --arch aarch64|riscv64 [--cpu CPU] [--label L]
                      [--ops IDS] [--sizes S] --out CSV --hot DIR [-j N]
  op-metrics.py mca   --hot DIR --out CSV
  op-metrics.py table --perf CSV... --cg CSV... --qemu CSV... --mca CSV... \
                      --csv-out CSV --md-out MD   (replaces the page's generated section)
  op-metrics.py check --backend aarch64|x86 --bin BIN [--icount QEMU_ICOUNT] \
                      --baseline CSV [--crates C,..] [--tol 0.02] [--update] [-j N]

IDS is `all` or a comma list of `crate.op`; S a comma list of WxH. `perf`
pins one core (`--core`, default 6). The deterministic tools (`cg`, `qemu`,
`check`) run each case in its own process; `-j` runs that many at once.
OPM_TMP (default: the output's directory) holds qemu_icount's FIFOs.
"""

import argparse
import hashlib
import concurrent.futures as cf
import csv
import os
import re
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
DEFAULT_SIZES = "1280x800,1920x1080,3840x2160"
DET_SIZES = "1280x800"
# Cache geometries for callgrind (--D1 / --LL; I1 = D1). Two levels only:
# LL stands for the last level the core has.
GEOMETRY = {
    # Cortex-A55 (RK3566 class): 32 KiB 4-way L1D, 512 KiB shared L3.
    "a55": ("32768,4,64", "524288,16,64"),
    # Cortex-A76 (CM5 / BCM2712): 64 KiB 4-way L1D, 2 MiB shared L3.
    "a76": ("65536,4,64", "2097152,16,64"),
}
CG_EVENTS = "Ir Dr Dw I1mr D1mr D1mw ILmr DLmr DLmw Bc Bcm Bi Bim".split()


# Per-case limit in seconds (OPM_TIMEOUT); a case over it is recorded as
# "error: timeout" and the sweep moves on.
CASE_TIMEOUT = float(os.environ.get("OPM_TIMEOUT", "900"))


def run(cmd, timeout=None, **kw):
    try:
        return subprocess.run(cmd, capture_output=True, text=True, timeout=timeout, **kw)
    except subprocess.TimeoutExpired:
        return subprocess.CompletedProcess(cmd, 124, "", "timeout")


def list_cases(binary, runner=()):
    out = run([*runner, binary, "list"], check=True).stdout
    return list(csv.DictReader(out.splitlines()))


def pick(cases, ops):
    if ops in (None, "all"):
        return cases
    want = {o.strip().removeprefix("eidos.") for o in ops.split(",") if o.strip()}
    got = [c for c in cases if c["id"] in want]
    missing = want - {c["id"] for c in got}
    if missing:
        sys.exit(f"no op case for: {', '.join(sorted(missing))}")
    return got


def opm_line(text):
    for line in text.splitlines():
        if line.startswith("OPM "):
            # Values may hold spaces (the custom cases' input labels):
            # a value runs to the next ` key=`.
            return dict(re.findall(r"(\w+)=(.*?)(?= \w+=|$)", line[4:]))
    return None


# ---------------------------------------------------------------- perf


def cmd_perf(a):
    cmd = ["taskset", "-c", str(a.core), a.bin, "perf", "--ops", a.ops, "--sizes", a.sizes, "--out", a.out]
    if a.min_ms:
        cmd += ["--min-ms", str(a.min_ms)]
    sys.exit(subprocess.call(cmd))


# ---------------------------------------------------------------- callgrind


def cg_one(binary, geometry, case_id, size, tmp):
    d1, ll = GEOMETRY[geometry]
    out = Path(tmp) / f"cg.{geometry}.{case_id}.{size}"
    cmd = [
        "valgrind", "--tool=callgrind", f"--callgrind-out-file={out}",
        "--collect-atstart=no",
        "--toggle-collect=eidos_benches::op_metrics::region_?",
        "--dump-after=eidos_benches::op_metrics::region_a",
        "--cache-sim=yes", "--branch-sim=yes",
        f"--D1={d1}", f"--I1={d1}", f"--LL={ll}",
        binary, "marked", "--op", case_id, "--size", size,
    ]
    p = run(cmd, timeout=CASE_TIMEOUT)
    opm = opm_line(p.stdout)
    if p.returncode != 0 or opm is None:
        return {"id": case_id, "size": size, "status": "error: " + p.stderr.strip().splitlines()[-1][:200] if p.stderr.strip() else "error"}
    totals = []
    for f in (Path(f"{out}.1"), out):
        events, summary = None, None
        for line in f.read_text().splitlines():
            if line.startswith("events:"):
                events = line.split()[1:]
            elif line.startswith("summary:"):
                summary = [int(x) for x in line.split()[1:]]
        totals.append(dict(zip(events, summary)))
        f.unlink()
    a_, b_ = totals
    row = {"id": case_id, "size": size, "geometry": geometry, "status": "ok"}
    row.update({k: opm[k] for k in ("build", "input", "output", "floor_bytes", "allocs", "alloc_bytes")})
    for e in CG_EVENTS:
        row[e] = b_.get(e, 0) - a_.get(e, 0)
    return row


def parallel(fn, jobs, n, journal=None):
    """Runs `fn(*job)` for each job, `n` at once. With `journal`, each result
    is appended to it as one JSON line when it completes, and jobs already
    there (same id and size) are not run again: an interrupted sweep
    resumes."""
    import json
    import time

    rows, done = [], set()
    if journal and Path(journal).exists():
        for line in Path(journal).read_text().splitlines():
            r = json.loads(line)
            rows.append(r)
            done.add((r.get("id"), r.get("size")))
    todo = [j for j in jobs if (j[-3], j[-2]) not in done] if journal else jobs

    def timed(*job):
        t = time.time()
        r = fn(*job)
        r["secs"] = round(time.time() - t, 1)
        return r

    with cf.ThreadPoolExecutor(max_workers=n) as ex:
        futs = [ex.submit(timed, *j) for j in todo]
        for f in cf.as_completed(futs):
            r = f.result()
            rows.append(r)
            if journal:
                with open(journal, "a") as fh:
                    fh.write(json.dumps(r) + "\n")
            print(f"  {r.get('id')} {r.get('size')} {r.get('status')} {r.get('secs')}s", file=sys.stderr, flush=True)
    return rows


def write_rows(path, rows, cols):
    rows = sorted(rows, key=lambda r: (r.get("id", ""), r.get("size", "")))
    with open(path, "w", newline="") as f:
        w = csv.DictWriter(f, cols, extrasaction="ignore", lineterminator="\n")
        w.writeheader()
        w.writerows(rows)


def cmd_cg(a):
    cases = pick(list_cases(a.bin), a.ops)
    tmp = os.environ.get("OPM_TMP") or str(Path(a.out).resolve().parent)
    jobs = [(a.bin, a.geometry, c["id"], s, tmp) for c in cases for s in a.sizes.split(",")]
    rows = parallel(cg_one, jobs, a.j, a.out + ".jsonl")
    cols = ["id", "size", "geometry", "build", "input", "output", "floor_bytes", "allocs", "alloc_bytes", *CG_EVENTS, "secs", "status"]
    write_rows(a.out, rows, cols)


# ---------------------------------------------------------------- qemu


def qemu_cmd(arch, cpu):
    if arch == "aarch64":
        return ["qemu-aarch64-static", "-cpu", cpu or "cortex-a76"]
    return ["qemu-riscv64-static", "-cpu", cpu or "rv64,v=true,vlen=128"]


def gate_bounded(cmd, key, wall):
    """Under scripts/gate.sh (EIDOS_GATE_TREE set) a case runs under scripts/gate_case.py: a
    CPU bound and a stall detector instead of the wall-clock timeout, and a wide wall backstop
    that reports a starved case (exit 75) for one rerun alone (docs/gate.md#bounds)."""
    if not os.environ.get("EIDOS_GATE_TREE"):
        return cmd, CASE_TIMEOUT
    tool = Path(__file__).resolve().parent / "gate_case.py"
    return [sys.executable, str(tool), "run", "--key", key, "--stall", "120", "--wall", str(wall), "--", *cmd], None


def qemu_one(icount, binary, arch, cpu, label, case_id, size, hot_dir, wall=7200):
    cmd = [icount, "--isa", arch, "--", *qemu_cmd(arch, cpu), binary, "marked", "--op", case_id, "--size", size]
    cmd, timeout = gate_bounded(cmd, f"icount:{label}:{case_id}:{size}", wall)
    p = run(cmd, timeout=timeout)
    if p.returncode == 75:
        return {"id": case_id, "size": size, "label": label, "status": "starved"}
    opm = opm_line(p.stdout)
    if p.returncode != 0 or opm is None:
        err = (p.stderr.strip().splitlines() or ["error"])[-1][:200]
        return {"id": case_id, "size": size, "label": label, "status": "error: " + err}
    row = {"id": case_id, "size": size, "label": label, "status": "ok"}
    row.update({k: opm[k] for k in ("build", "input", "output", "floor_bytes", "allocs", "alloc_bytes")})
    hot = []
    for line in p.stdout.splitlines():
        if line.startswith("QIC diff "):
            kv = dict(x.split("=") for x in line.split()[2:])
            row["insns"], row["blocks"] = int(kv["insns"]), int(kv["blocks"])
        elif line.startswith("QIC hot "):
            hot.append(line[8:])
    if hot_dir:
        d = Path(hot_dir) / label
        d.mkdir(parents=True, exist_ok=True)
        (d / f"{case_id}.{size}.hot").write_text("\n".join(hot) + "\n")
    return row


def cmd_qemu(a):
    runner = qemu_cmd(a.arch, a.cpu)
    cases = pick(list_cases(a.bin, runner), a.ops)
    label = a.label or f"{a.arch}-{a.cpu or 'default'}"
    jobs = [(a.icount, a.bin, a.arch, a.cpu, label, c["id"], s, a.hot) for c in cases for s in a.sizes.split(",")]
    rows = parallel(qemu_one, jobs, a.j, a.out + ".jsonl")
    cols = ["id", "size", "label", "build", "input", "output", "floor_bytes", "allocs", "alloc_bytes", "insns", "blocks", "secs", "status"]
    write_rows(a.out, rows, cols)


# ---------------------------------------------------------------- llvm-mca


def disasm_block(hexs, mcpu):
    data = bytes.fromhex(hexs)
    text = " ".join(f"0x{b:02x}" for b in data)
    p = run(["llvm-mc", "--disassemble", "-triple=aarch64", f"-mcpu={mcpu}"], input=text)
    lines = [l for l in p.stdout.splitlines() if l.startswith("\t") and not l.strip().startswith(".")]
    return lines


def mca_cycles(blocks, mcpu):
    """Cycles per execution of each block on `mcpu` (llvm-mca steady state)."""
    src = []
    for i, lines in enumerate(blocks):
        if not lines:
            continue
        src.append(f"# LLVM-MCA-BEGIN b{i}")
        src.extend(lines)
        src.append(f"# LLVM-MCA-END b{i}")
    p = run(["llvm-mca", "-mtriple=aarch64", f"-mcpu={mcpu}", "-iterations=200", "-skip-unsupported-instructions=lack-sched"], input="\n".join(src) + "\n")
    out = {}
    cur = None
    for line in p.stdout.splitlines():
        m = re.match(r"\[\d+\] Code Region - b(\d+)", line)
        if m:
            cur = int(m.group(1))
            continue
        m = re.match(r"Iterations:\s+(\d+)", line)
        if m and cur is not None:
            iters = int(m.group(1))
        m = re.match(r"Total Cycles:\s+(\d+)", line)
        if m and cur is not None:
            out[cur] = int(m.group(1)) / max(iters, 1)
    return out


def cmd_mca(a):
    rows = []
    for label_dir in sorted(Path(a.hot).iterdir()):
        if not label_dir.is_dir() or not label_dir.name.startswith("aarch64"):
            continue
        for f in sorted(label_dir.glob("*.hot")):
            case_id, size = f.name[:-4].rsplit(".", 1)
            hot = []
            for line in f.read_text().splitlines():
                kv = dict(x.split("=", 1) for x in line.split())
                if "hex" in kv:
                    hot.append((int(kv["insns"]), int(kv["execs"]), float(kv["share"]), kv["hex"]))
            if not hot:
                continue
            row = {"id": case_id, "size": size, "label": label_dir.name}
            for core in ("cortex-a55", "cortex-a76"):
                blocks = [disasm_block(h[3], core) for h in hot]
                cyc = mca_cycles(blocks, core)
                covered = sum(h[2] for i, h in enumerate(hot) if i in cyc)
                total = sum(h[1] * cyc[i] for i, h in enumerate(hot) if i in cyc)
                key = core.split("-")[1]
                row[f"{key}_cycles"] = round(total / covered) if covered > 0 else ""
                row[f"{key}_hot_cycles"] = round(cyc.get(0, 0), 2)
            row["hot_insns"] = hot[0][0]
            row["hot_share"] = round(hot[0][2], 4)
            row["coverage"] = round(sum(h[2] for h in hot), 4)
            rows.append(row)
            print(f"  mca {row['label']} {case_id} {size}", file=sys.stderr, flush=True)
    write_rows(a.out, rows, ["id", "size", "label", "a55_cycles", "a76_cycles", "a55_hot_cycles", "a76_hot_cycles", "hot_insns", "hot_share", "coverage"])


# ---------------------------------------------------------------- table


def read_csvs(paths):
    rows = []
    for p in paths or []:
        with open(p) as f:
            rows.extend(r for r in csv.DictReader(f) if not r.get("status") or r["status"] == "ok")
    return rows


def px(size):
    w, h = size.split("x")
    return int(w) * int(h)


def f(x, digits=2):
    if x in (None, ""):
        return "-"
    x = float(x)
    if abs(x) >= 100:
        return f"{x:.0f}"
    return f"{x:.{digits}f}"


def over(lines, floor):
    """Missed lines x 64 B over the floor. A region difference can come out
    a little below zero (cold misses fall in region A): clamp at 0."""
    if not floor:
        return None
    return max(0.0, float(lines)) * 64 / floor


def cmd_table(a):
    perf = read_csvs(a.perf)
    cg = read_csvs(a.cg)
    qemu = read_csvs(a.qemu)
    mca = read_csvs(a.mca)
    merged = {}

    def slot(case_id, size):
        return merged.setdefault((case_id, size), {"id": case_id, "size": size})

    for r in perf:
        size = f"{r['width']}x{r['height']}"
        s = slot(r["id"], size)
        p = px(size)
        b = r["build"].split("+", 1)[1] if "+" in r["build"] else r["build"]
        # Ops on lists (floor 0) have no per-pixel floor: no ratio.
        floor = float(r["floor_bytes"]) or None
        s["input"], s["output"], s["floor_bytes"] = r["input"], r["output"], r["floor_bytes"]
        s[f"host_{b}_ns_px"] = float(r["ns"]) / p
        s[f"host_{b}_ipx"] = float(r["instructions"]) / p
        s[f"host_{b}_ipc"] = float(r["instructions"]) / max(float(r["cycles"]), 1)
        s[f"host_{b}_l1_over_floor"] = over(float(r["l1d_fill_lines"]), floor)
        s[f"host_{b}_dram_over_floor"] = over(float(r["dram_read_lines"]), floor)
        s[f"host_{b}_l1d_misses"] = float(r["l1d_fill_lines"])
        s[f"host_{b}_llc_misses"] = max(0.0, float(r["dram_read_lines"]))
        s[f"host_{b}_branch_misses"] = float(r["branch_misses"])
        s[f"host_{b}_allocs"] = float(r["allocs"])
    for r in cg:
        s = slot(r["id"], r["size"])
        p = px(r["size"])
        # Ops on lists (floor 0) have no per-pixel floor: no ratio.
        floor = float(r["floor_bytes"]) or None
        g = r["geometry"]
        b = r["build"].split("+", 1)[1] if "+" in r["build"] else r["build"]
        s["input"], s["output"], s["floor_bytes"] = r["input"], r["output"], r["floor_bytes"]
        s[f"cg_{b}_ipx"] = int(r["Ir"]) / p
        s[f"cg_{b}_{g}_d1_misses"] = int(r["D1mr"]) + int(r["D1mw"])
        s[f"cg_{b}_{g}_ll_misses"] = int(r["DLmr"]) + int(r["DLmw"])
        s[f"cg_{b}_{g}_l1_over_floor"] = over(int(r["D1mr"]) + int(r["D1mw"]), floor)
        s[f"cg_{b}_{g}_ll_over_floor"] = over(int(r["DLmr"]) + int(r["DLmw"]), floor)
        s[f"cg_{b}_branch_misses"] = int(r["Bcm"]) + int(r["Bim"])
        s[f"cg_{b}_mem_refs_px"] = (int(r["Dr"]) + int(r["Dw"])) / p
        s["allocs"] = r["allocs"]
        s["alloc_bytes"] = r["alloc_bytes"]
    for r in qemu:
        s = slot(r["id"], r["size"])
        s["input"], s["output"], s["floor_bytes"] = r["input"], r["output"], r["floor_bytes"]
        s[f"q_{r['label']}_ipx"] = int(r["insns"]) / px(r["size"])
        s.setdefault("allocs", r["allocs"])
        s.setdefault("alloc_bytes", r["alloc_bytes"])
    for r in mca:
        s = slot(r["id"], r["size"])
        p = px(r["size"])
        for core in ("a55", "a76"):
            if r.get(f"{core}_cycles"):
                s[f"mca_{r['label']}_{core}_cpx"] = float(r[f"{core}_cycles"]) / p
                s[f"mca_{r['label']}_{core}_hot"] = r[f"{core}_hot_cycles"]
        s[f"mca_{r['label']}_hot_insns"] = r["hot_insns"]
        s[f"mca_{r['label']}_hot_share"] = r["hot_share"]
    cols = sorted({k for s in merged.values() for k in s} - {"id", "size", "input", "output", "floor_bytes", "allocs", "alloc_bytes"})
    head = ["id", "size", "input", "output", "floor_bytes", "allocs", "alloc_bytes", *cols]
    rows = sorted(merged.values(), key=lambda s: (s["id"], px(s["size"])))
    with open(a.csv_out, "w", newline="") as fh:
        w = csv.DictWriter(fh, head, lineterminator="\n")
        w.writeheader()
        for s in rows:
            w.writerow({k: (f"{v:.4g}" if isinstance(v, float) else v) for k, v in s.items()})
    if a.md_out:
        write_md(a, rows)


BEGIN = "<!-- op-metrics tables: generated by scripts/op-metrics.py table; do not edit -->"
END = "<!-- end of generated tables -->"


def write_md(a, rows):
    out = [BEGIN, ""]
    by_crate = {}
    for s in rows:
        by_crate.setdefault(s["id"].split(".")[0], []).append(s)

    def g(s, k):
        return s.get(k)

    # Table 1: deterministic counts at 1280x800 per backend.
    out.append("## Deterministic counts, 1280x800\n")
    out.append("Per pixel of the input, one steady-state call. `ipx` is instructions per pixel; A55/A76 `cpx` is the llvm-mca estimate of cycles per pixel from the executed blocks (no cache or branch-miss stalls). L1 and LL are callgrind's simulated misses x 64 B over the analytic floor, with the A55 geometry (32 KiB L1D, 512 KiB LL); allocs are per call.\n")
    for crate, items in sorted(by_crate.items()):
        out.append(f"### {crate}\n")
        out.append("| op | in -> out | floor B/px | scalar ipx | x86 ipx | neon A76 ipx | neon A55 ipx | rvv ipx | A55 cpx | A76 cpx | L1/floor (A55) | LL/floor (A55) | x86 br miss/kpx | allocs |")
        out.append("| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |")
        for s in items:
            if s["size"] != "1280x800":
                continue
            p = px(s["size"])
            fl = float(s.get("floor_bytes") or 0) / p
            brm = g(s, "cg_x86+simd_branch_misses")
            out.append(
                "| `{}` | {} -> {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |".format(
                    s["id"].split(".", 1)[1], s.get("input", "?"), s.get("output", "?"), f(fl),
                    f(g(s, "cg_scalar_ipx")), f(g(s, "cg_x86+simd_ipx")),
                    f(g(s, "q_aarch64-a76-neon_ipx")), f(g(s, "q_aarch64-a55-neon_ipx")),
                    f(g(s, "q_riscv64-vlen128-rvv_ipx")),
                    # A55 cpx: the A55 run's blocks where the op has in-order
                    # variants, else the A76 run's (the same code).
                    f(g(s, "mca_aarch64-a55-neon_a55_cpx") or g(s, "mca_aarch64-a76-neon_a55_cpx")),
                    f(g(s, "mca_aarch64-a76-neon_a76_cpx")),
                    f(g(s, "cg_x86+simd_a55_l1_over_floor")), f(g(s, "cg_x86+simd_a55_ll_over_floor")),
                    f(max(0.0, brm) * 1000 / p if brm is not None else None), s.get("allocs", "-"),
                )
            )
        out.append("")
    # Table 2: host hardware counters at the three sizes.
    out.append("## Host hardware counters, three sizes\n")
    out.append("This host (`x86,simd` build, one pinned core of a shared machine): ns and instructions per pixel, IPC, L1D fills and DRAM reads (Zen 3 events, as in [stage-metrics.md](stage-metrics.md)) over the floor, branch misses per 1000 px. Wall time is inflated by the load; the counts are the part to read.\n")
    for crate, items in sorted(by_crate.items()):
        out.append(f"### {crate}\n")
        out.append("| op | size | ns/px | ipx | IPC | L1 fill/floor | DRAM rd/floor | br miss/kpx |")
        out.append("| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |")
        for s in items:
            if g(s, "host_x86+simd_ipx") is None:
                continue
            p = px(s["size"])
            out.append(
                "| `{}` | {} | {} | {} | {} | {} | {} | {} |".format(
                    s["id"].split(".", 1)[1], s["size"], f(g(s, "host_x86+simd_ns_px"), 3),
                    f(g(s, "host_x86+simd_ipx")), f(g(s, "host_x86+simd_ipc")),
                    f(g(s, "host_x86+simd_l1_over_floor")), f(g(s, "host_x86+simd_dram_over_floor")),
                    f(max(0.0, g(s, "host_x86+simd_branch_misses")) * 1000 / p),
                )
            )
        out.append("")
    out.append(END)
    page = Path(a.md_out)
    text = page.read_text() if page.exists() else f"{BEGIN}\n{END}\n"
    if BEGIN not in text or END not in text:
        sys.exit(f"{page}: no generated-table markers")
    head, rest = text.split(BEGIN, 1)
    tail = rest.split(END, 1)[1]
    page.write_text(head + "\n".join(out) + tail)


# ---------------------------------------------------------------- check


def crate_dependents(crates):
    """Op crates whose ops can change when `crates` change (themselves and
    every workspace crate depending on them, transitively; dev-dependencies
    do not count)."""
    meta = run(["cargo", "metadata", "--format-version", "1", "--no-deps"], cwd=ROOT, check=True).stdout
    import json

    pkgs = json.loads(meta)["packages"]
    deps = {p["name"]: {d["name"] for d in p["dependencies"] if d.get("kind") != "dev"} for p in pkgs}
    want = {c if c.startswith("eidos-") else f"eidos-{c}" for c in crates}
    changed = True
    while changed:
        changed = False
        for name, ds in deps.items():
            if name not in want and ds & want:
                want.add(name)
                changed = True
    return {w.removeprefix("eidos-") for w in want}


def cmd_crates(a):
    print("\n".join(sorted(crate_dependents(a.names))))


def icount_cache_dir():
    """Counted cases, by content key (OPM_NO_CACHE=1 turns it off)."""
    if os.environ.get("OPM_NO_CACHE") == "1":
        return None
    d = os.environ.get("EIDOS_GATE_RECORDS") or os.path.expanduser("~/.local/state/eidos-gate")
    return Path(d)


def icount_keys(icount, binary, cpu, size, case_ids):
    """A case's count is a deterministic function of the guest binary, the
    counter, the emulator and its CPU model, the case and its size, and the
    scripts that run and read it: the key hashes exactly those, so an equal key may reuse the count (the baseline
    comparison still runs on it)."""
    h = hashlib.sha256()
    for path in (binary, icount):
        with open(path, "rb") as fh:
            for chunk in iter(lambda: fh.read(1 << 20), b""):
                h.update(chunk)
        h.update(b"\0")
    # The scripts that run and read the count: editing any of them recounts every case.
    here = Path(__file__).resolve().parent
    for script in ("op-metrics.py", "op-icount-check.sh", "gate_case.py", "gate.py"):
        h.update((here / script).read_bytes())
        h.update(b"\0")
    q = run([qemu_cmd("aarch64", cpu)[0], "--version"]).stdout.strip()
    h.update(f"{q}\0{cpu}\0{size}\0".encode())
    common = h.hexdigest()
    return {c: hashlib.sha256(f"{common}\0{c}".encode()).hexdigest() for c in case_ids}


def icount_cache_read(d):
    out = {}
    path = d / "icount-cache.tsv"
    if path.exists():
        for line in path.read_text().splitlines():
            parts = line.split("\t")
            if len(parts) == 3:
                out[parts[0]] = (int(parts[1]), int(parts[2]))
    return out


def icount_cache_write(d, rows):
    d.mkdir(parents=True, exist_ok=True)
    with open(d / "icount-cache.tsv", "a") as fh:
        for key, insns, blocks in rows:
            fh.write(f"{key}\t{insns}\t{blocks}\n")


def cmd_check(a):
    base = {}
    fail = 0
    if Path(a.baseline).exists():
        with open(a.baseline) as fh:
            for r in csv.DictReader(fh):
                base[(r["backend"], r["id"], r["size"])] = int(r["insns"])
    label = a.label or (f"aarch64-{a.cpu.removeprefix('cortex-')}" if a.backend == "aarch64" else "x86-callgrind")
    runner = qemu_cmd("aarch64", a.cpu) if a.backend == "aarch64" else []
    # The daedalus.* cases come from the binary with the graph linked; every
    # other case from the one without (op-icount-check.sh).
    binary = {}
    cases = []
    for path, graph in ((a.bin, False), (a.graph_bin, True)):
        if path is None:
            continue
        for c in list_cases(path, runner):
            if a.graph_bin is None or c["id"].startswith("daedalus.") == graph:
                binary[c["id"]] = path
                cases.append(c)
    if a.crates:
        crates = crate_dependents(a.crates.split(","))
        cases = [c for c in cases if c["id"].split(".")[0] in crates]
    if a.ops:
        cases = pick(cases, a.ops)
    if base and not a.update:
        # The baseline holds the cases cheap enough to count on every run;
        # the others (and ops added since) are counted by the full sweep.
        kept = [c for c in cases if (label, c["id"], a.size) in base]
        # A baseline op the binaries do not have counts nothing: a failure, never a skip.
        have = {c["id"] for c in cases}
        gone = [i for b, i, s in base if b == label and s == a.size and i not in have
                and (not a.crates or i.split(".")[0] in crates) and not a.ops]
        for i in sorted(gone):
            print(f"ERROR {i}: in the baseline, but no binary has the case")
        fail = len(gone)
        if len(kept) < len(cases):
            print(f"SKIP  {len(cases) - len(kept)} cases not in the baseline")
        cases = kept
    if not cases:
        # A filter that matches no case counts nothing: that is a failure, never a pass
        # (op-icount-check.sh says beforehand when a crate set has no baseline op).
        print(f"OP_ICOUNT_DONE fail=1 cases=0 (the selection matched no case: crates={a.crates} ops={a.ops})")
        sys.exit(1)
    tmp = os.environ.get("OPM_TMP") or str(Path(a.baseline).resolve().parent)
    if a.backend == "aarch64":
        cache = icount_cache_dir()
        keys = {}
        for path in sorted(set(binary.values())) if cache else ():
            keys |= icount_keys(a.icount, path, a.cpu, a.size, [c["id"] for c in cases if binary[c["id"]] == path])
        known = icount_cache_read(cache) if cache else {}
        rows = []
        todo = []
        for c in cases:
            hit = known.get(keys.get(c["id"], ""))
            if hit:
                rows.append({"id": c["id"], "size": a.size, "label": "check", "status": "ok",
                             "insns": hit[0], "blocks": hit[1], "reused": True})
            else:
                todo.append(c)
        if rows:
            print(f"REUSE {len(rows)} of {len(cases)} cases (equal content key: same binary, counter, emulator, case)")
        jobs = [(a.icount, binary[c["id"]], "aarch64", a.cpu, "check", c["id"], a.size, None) for c in todo]
        fresh = parallel(qemu_one, jobs, a.j) if jobs else []
        # Cases the gate's wall backstop found starved: once more each, alone, without it.
        for i, r in enumerate(fresh):
            if r["status"] == "starved":
                print(f"STARVED {r['id']}: rerun alone", flush=True)
                fresh[i] = qemu_one(a.icount, binary[r["id"]], "aarch64", a.cpu, "check", r["id"], a.size, None, wall=0)
                if fresh[i]["status"] == "starved":
                    fresh[i]["status"] = "error: starved twice"
        rows += fresh
        if cache:
            icount_cache_write(cache, [(keys[r["id"]], r["insns"], r["blocks"]) for r in fresh
                                       if r["status"] == "ok" and "insns" in r])
    else:
        jobs = [(binary[c["id"]], c["id"], a.size, tmp) for c in cases]
        rows = parallel(cg_ir_one, jobs, a.j)
    for r in sorted(rows, key=lambda r: r["id"]):
        key = (label, r["id"], a.size)
        if r["status"] != "ok":
            print(f"ERROR {r['id']}: {r['status']}")
            fail += 1
            continue
        now = int(r["insns"])
        if a.update:
            base[key] = now
            continue
        was = base.get(key)
        if was is None:
            print(f"NEW   {r['id']} {now}")
            continue
        rel = (now - was) / max(was, 1)
        tag = "OK   "
        if rel > a.tol:
            tag = "WORSE"
            fail += 1
        elif rel < -a.tol:
            tag = "BETTER"
        print(f"{tag} {r['id']} {was} -> {now} ({rel:+.2%})")
    if a.update:
        with open(a.baseline, "w", newline="") as fh:
            w = csv.writer(fh, lineterminator="\n")
            w.writerow(["backend", "id", "size", "insns"])
            for (b, i, s), n in sorted(base.items()):
                w.writerow([b, i, s, n])
        print(f"baseline updated: {len(rows)} cases")
    print(f"OP_ICOUNT_DONE fail={fail} cases={len(rows)}")
    sys.exit(1 if fail else 0)


def cg_ir_one(binary, case_id, size, tmp):
    out = Path(tmp) / f"cgir.{case_id}.{size}.{os.getpid()}"
    cmd = [
        "valgrind", "--tool=callgrind", f"--callgrind-out-file={out}", "--collect-atstart=no",
        "--toggle-collect=eidos_benches::op_metrics::region_?",
        "--dump-after=eidos_benches::op_metrics::region_a",
        binary, "marked", "--op", case_id, "--size", size,
    ]
    p = run(cmd)
    if p.returncode != 0 or opm_line(p.stdout) is None:
        return {"id": case_id, "size": size, "status": "error"}
    ir = []
    for fp in (Path(f"{out}.1"), out):
        for line in fp.read_text().splitlines():
            if line.startswith("summary:"):
                ir.append(int(line.split()[1]))
        fp.unlink()
    return {"id": case_id, "size": size, "status": "ok", "insns": ir[1] - ir[0]}


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    p = sub.add_parser("perf")
    p.add_argument("--bin", required=True)
    p.add_argument("--ops", default="all")
    p.add_argument("--sizes", default=DEFAULT_SIZES)
    p.add_argument("--out", required=True)
    p.add_argument("--core", type=int, default=6)
    p.add_argument("--min-ms", type=float, default=None)
    p = sub.add_parser("cg")
    p.add_argument("--bin", required=True)
    p.add_argument("--geometry", choices=GEOMETRY, default="a55")
    p.add_argument("--ops", default="all")
    p.add_argument("--sizes", default=DET_SIZES)
    p.add_argument("--out", required=True)
    p.add_argument("-j", type=int, default=4)
    p = sub.add_parser("qemu")
    p.add_argument("--bin", required=True)
    p.add_argument("--icount", required=True)
    p.add_argument("--arch", choices=["aarch64", "riscv64"], default="aarch64")
    p.add_argument("--cpu", default=None)
    p.add_argument("--label", default=None)
    p.add_argument("--ops", default="all")
    p.add_argument("--sizes", default=DET_SIZES)
    p.add_argument("--out", required=True)
    p.add_argument("--hot", default=None)
    p.add_argument("-j", type=int, default=4)
    p = sub.add_parser("mca")
    p.add_argument("--hot", required=True)
    p.add_argument("--out", required=True)
    p = sub.add_parser("table")
    for k in ("perf", "cg", "qemu", "mca"):
        p.add_argument(f"--{k}", nargs="*")
    p.add_argument("--csv-out", required=True)
    p.add_argument("--md-out", help="page whose generated-table section is replaced")
    p = sub.add_parser("crates", help="op crate prefixes that changes to these crates can reach")
    p.add_argument("names", nargs="+")
    p = sub.add_parser("check")
    p.add_argument("--backend", choices=["aarch64", "x86"], default="aarch64")
    p.add_argument("--bin", required=True)
    p.add_argument("--icount")
    p.add_argument("--graph-bin", help="the binary of the daedalus.* cases (default: --bin has them)")
    p.add_argument("--cpu", default="cortex-a76")
    p.add_argument("--label", default=None, help="baseline key (default aarch64-<core> or x86-callgrind)")
    p.add_argument("--baseline", required=True)
    p.add_argument("--crates")
    p.add_argument("--ops")
    p.add_argument("--size", default=DET_SIZES)
    p.add_argument("--tol", type=float, default=0.02)
    p.add_argument("--update", action="store_true")
    p.add_argument("-j", type=int, default=4)
    a = ap.parse_args()
    globals()[f"cmd_{a.cmd}"](a)


if __name__ == "__main__":
    main()
