#!/usr/bin/env python3
"""Bounds on one gate step, emulated test run or counted case: CPU time and progress,
never wall time alone (docs/gate.md#bounds).

  gate_case.py run --key KIND:NAME [--stall S] [--wall S] [--cpu-bound S] -- CMD...
  gate_case.py bound KIND:NAME            # the CPU bound the key gets now

CMD runs as this process's child in its own session. This process is a child
subreaper, so everything CMD starts stays its descendant, also what starts its own
session or loses its parent; the case's tree is that set of descendants. Its CPU time is
user+sys of the tree: the live processes' /proc/<pid>/stat utime+stime (with their reaped
children's cutime+cstime) while it runs, and wait4's rusage of everything reaped. No
systemd unit or cgroup per case: the gate's one outer scope holds them all. Every second:

- CPU bound: the tree's CPU over the key's bound -> SLOW, the tree killed, exit 124.
  Starvation cannot reach a CPU bound; a case that does more work can.
- Stall: no CPU gained for --stall seconds while no thread is runnable (R) or stopped
  (T, a pause) and none waits its turn (a read of the qemu token or jobserver FIFO, a
  file lock such as cargo's build directory) -> STALLED, killed, exit 125, naming what
  each process blocks in (state, wchan, syscall, the fd's target).
- Wall backstop (--wall, wide; 0 = none): SLOW when the CPU is near the bound, STALLED
  when it has been flat, else STARVED (runnable, not given the CPU it would need):
  killed, exit 75, naming the CPU it got, its wall time and its bound. Starved is red
  like slow and stalled; no caller reruns it (the gate runs in one CPUWeight=100 scope
  at nice 10, docs/gate.md#bounds).

Bounds: 3x the most CPU a green run of the key used on this machine (EIDOS_GATE_RECORDS/
cases.tsv, appended here after every green run), never below the kind's floor; a key
with no green run yet gets its kind's default. --cpu-bound overrides. Without
EIDOS_GATE_RECORDS nothing is recorded and only an explicit --cpu-bound applies.

When the case ends its tree must be gone: leftovers are killed and named (a warning; the
case's own result stands). Only processes of this tree are ever signalled. Output lines
(`==> bound: ...`, `==> case ...`) go to stderr, the verdict last.
"""
import argparse
import ctypes
import os
import resource
import signal
import subprocess
import sys
import time

SLOW, STALLED, STARVED = 124, 125, 75
# Per kind: (floor, default when no green run is recorded), CPU seconds. A run or case
# never legitimately uses more than its whole step did; the defaults are the slowest
# green step of that kind seen so far, until the key has its own record.
KINDS = {
    "step": (3000, 40000),  # a floor that covers a cold build (a step builds; runs and cases do not)
    "run": (120, 32000),
    "icount": (60, 1800),
}


def records_file():
    d = os.environ.get("EIDOS_GATE_RECORDS")
    return os.path.join(d, "cases.tsv") if d else None


def bound_of(key):
    kind = key.split(":", 1)[0]
    floor, default = KINDS.get(kind, (300, 40000))
    path = records_file()
    best = None
    if path and os.path.exists(path):
        with open(path) as f:
            for line in f:
                c = line.rstrip("\n").split("\t")
                if len(c) >= 2 and c[0] == key:
                    try:
                        best = max(best or 0.0, float(c[1]))
                    except ValueError:
                        pass
    return (max(floor, 3 * best), "3x slowest green") if best is not None else (default, "kind default")


def descendants(root):
    out, todo = [], [root]
    while todo:
        p = todo.pop()
        try:
            for t in os.listdir(f"/proc/{p}/task"):
                with open(f"/proc/{p}/task/{t}/children") as f:
                    for c in f.read().split():
                        c = int(c)
                        out.append(c)
                        todo.append(c)
        except (OSError, ValueError):
            pass
    return out


def proc_cpu(pids):
    hz = os.sysconf("SC_CLK_TCK")
    total = 0
    for p in pids:
        try:
            st = open(f"/proc/{p}/stat").read()
            f = st[st.rindex(")") + 2:].split()
            total += sum(int(x) for x in f[11:15])
        except (OSError, ValueError):
            pass
    return total / hz


def thread_states(pids):
    states = []
    for p in pids:
        try:
            for t in os.listdir(f"/proc/{p}/task"):
                st = open(f"/proc/{p}/task/{t}/stat").read()
                states.append(st[st.rindex(")") + 2])
        except OSError:
            pass
    return states


def blocked_in(pid):
    def rd(name):
        try:
            return open(f"/proc/{pid}/{name}").read().strip()
        except OSError:
            return "?"
    comm, wchan, sc, st = rd("comm"), rd("wchan"), rd("syscall"), rd("stat")
    state = st[st.rindex(")") + 2] if ")" in st else "?"
    what = ""
    parts = sc.split()
    # read, write, readv, writev, pread64, pwrite64, flock: the first argument is an fd.
    if len(parts) > 1 and parts[0] in ("0", "1", "17", "18", "19", "20", "73"):
        try:
            what = " fd->" + os.readlink(f"/proc/{pid}/fd/{int(parts[1], 16)}")
        except (OSError, ValueError):
            pass
    return f"{comm}[{pid}] {state} wchan={wchan} syscall={parts[0] if parts else '?'}{what}"


def shared_waits():
    out = set()
    if os.environ.get("EIDOS_QEMU_TOKENS"):
        out.add(os.path.realpath(os.environ["EIDOS_QEMU_TOKENS"]))
    for w in os.environ.get("MAKEFLAGS", "").split():
        if w.startswith("--jobserver-auth=fifo:"):
            out.add(os.path.realpath(w.split(":", 1)[1]))
    return out


def waits_for_slot(pid, fifos):
    try:
        sc = open(f"/proc/{pid}/syscall").read().split()
        if sc[0] == "73":  # flock
            return True
        if sc[0] != "0" or not fifos:  # read
            return False
        return os.path.realpath(f"/proc/{pid}/fd/{int(sc[1], 16)}") in fifos
    except (OSError, ValueError, IndexError):
        return False


def say(msg):
    print(msg, file=sys.stderr, flush=True)


def run(a):
    me = os.getpid()
    # PR_SET_CHILD_SUBREAPER: orphaned descendants reparent here, so they stay in the tree.
    ctypes.CDLL(None, use_errno=True).prctl(36, 1, 0, 0, 0)
    if a.cpu_bound:
        bound, why = a.cpu_bound, "given"
    else:
        bound, why = bound_of(a.key)
    fifos = shared_waits()
    r0 = resource.getrusage(resource.RUSAGE_CHILDREN)
    t0 = time.monotonic()
    p = subprocess.Popen(a.cmd, start_new_session=True)
    leader_rc = None
    killed = {"why": None}

    def reap():
        nonlocal leader_rc
        while True:
            try:
                pid, status = os.waitpid(-1, os.WNOHANG)
            except ChildProcessError:
                return
            if pid == 0:
                return
            if pid == p.pid:
                leader_rc = os.waitstatus_to_exitcode(status)
                p.returncode = leader_rc

    def tree():
        return descendants(me)

    def cpu_now():
        r = resource.getrusage(resource.RUSAGE_CHILDREN)
        return (r.ru_utime - r0.ru_utime) + (r.ru_stime - r0.ru_stime) + proc_cpu(tree())

    def kill_tree():
        for _ in range(3):
            pids = tree()
            if not pids:
                return
            for q in pids:
                try:
                    os.kill(q, signal.SIGKILL)
                except ProcessLookupError:
                    pass
            time.sleep(0.1)
            reap()

    def on_term(signum, _frame):
        killed["why"] = signal.Signals(signum).name
        kill_tree()
        reap()
        sys.exit(128 + signum)

    signal.signal(signal.SIGTERM, on_term)
    signal.signal(signal.SIGINT, on_term)
    signal.signal(signal.SIGHUP, on_term)

    last_cpu, last_gain = 0.0, t0
    verdict, detail = None, ""
    while leader_rc is None:
        time.sleep(1.0)
        reap()
        if leader_rc is not None:
            break
        now = time.monotonic()
        cpu = cpu_now()
        if cpu > last_cpu + 0.01:
            last_cpu, last_gain = cpu, now
        if bound and cpu > bound:
            verdict, detail = "slow", f"cpu {cpu:.0f}s over its bound {bound:.0f}s ({why})"
        elif a.stall and now - last_gain >= a.stall:
            pids = tree()
            states = thread_states(pids)
            if not any(s in "RT" for s in states) and not any(waits_for_slot(q, fifos) for q in pids):
                verdict = "stalled"
                detail = f"no CPU for {now - last_gain:.0f}s; " + "; ".join(blocked_in(q) for q in pids[:6])
            else:
                last_gain = now  # runnable (starved), paused, or waiting its turn
        if not verdict and a.wall and now - t0 > a.wall:
            if bound and cpu >= 0.8 * bound:
                verdict, detail = "slow", f"cpu {cpu:.0f}s near its bound {bound:.0f}s at the wall backstop"
            elif now - last_gain >= min(a.stall or 60, 60):
                verdict, detail = "stalled", "cpu flat at the wall backstop; " + \
                    "; ".join(blocked_in(q) for q in tree()[:6])
            else:
                verdict, detail = "starved", (f"cpu {cpu:.0f}s of bound {bound:.0f}s in {now - t0:.0f}s wall:"
                                              " runnable, not given the CPU")
        if verdict:
            kill_tree()
            while leader_rc is None:
                time.sleep(0.1)
                reap()
            break
    wall = time.monotonic() - t0
    left = tree()
    cpu = max(cpu_now(), last_cpu)
    if left:
        kill_tree()
        say(f"==> bound: {a.key}: killed {len(left)} leftover processes after it ended")
    reap()
    rc = {"slow": SLOW, "stalled": STALLED, "starved": STARVED}[verdict] if verdict else leader_rc
    say(f"==> case {a.key}: rc {rc} cpu {cpu:.1f}s wall {wall:.1f}s (bound {bound:.0f}s, {why})")
    if verdict:
        say(f"==> bound: {a.key}: {verdict.upper()} ({detail}); wall {wall:.0f}s")
    path = records_file()
    if rc == 0 and path:
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "a") as f:
            f.write(f"{a.key}\t{cpu:.1f}\t{wall:.1f}\t{time.strftime('%Y-%m-%dT%H:%M:%S')}\n")
    return rc


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="sub", required=True)
    r = sub.add_parser("run")
    r.add_argument("--key", required=True)
    r.add_argument("--cpu-bound", type=float, default=0)
    r.add_argument("--stall", type=float, default=120)
    r.add_argument("--wall", type=float, default=0)
    r.add_argument("cmd", nargs=argparse.REMAINDER)
    b = sub.add_parser("bound")
    b.add_argument("key")
    a = ap.parse_args()
    if a.sub == "bound":
        os.environ.setdefault("EIDOS_GATE_RECORDS", os.path.expanduser("~/.local/state/eidos-gate"))
        bound, why = bound_of(a.key)
        print(f"{a.key}\t{bound:.0f}\t{why}")
        return
    if a.cmd and a.cmd[0] == "--":
        a.cmd = a.cmd[1:]
    if not a.cmd:
        ap.error("no command")
    sys.exit(run(a))


if __name__ == "__main__":
    main()
