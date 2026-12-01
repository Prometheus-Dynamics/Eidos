"""The gate never records a pass for a failed or starved step.

Planted failures run through a lane exactly as the gate runs it: the real
scripts/ci-backend-lanes.sh (with a stand-in `cargo` first on PATH, so no
compiler or emulator runs), its result rows and log fed to gate.py's own
verdict code, and real steps through gate.py's Runner and gate_case.py. Each
case asserts the failure reaches the variant's status.

Run: python3 -m unittest scripts/tests/test_gate_false_pass.py (scripts/ci.sh checks).
"""

from __future__ import annotations

import importlib.util
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[2]

spec = importlib.util.spec_from_file_location("gate", ROOT / "scripts" / "gate.py")
gate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gate)

# A stand-in cargo: builds "succeed" with one test binary, and each planted
# subcommand exits with the status its FAKE_* variable gives (default 0).
FAKE_CARGO = r"""#!/bin/sh
case "$1 $2" in
    "nextest --version") echo "cargo-nextest 0.0.0-stand-in"; exit 0 ;;
    "nextest run")
        if [ -n "${FAKE_STARVE_SECS:-}" ]; then
            echo run >>"$FAKE_RUN_COUNT"
            exec python3 "$FAKE_SPINNER" "$FAKE_STARVE_SECS"
        fi
        exit "${FAKE_NEXTEST_RC:-0}" ;;
esac
case "$1" in
    clippy) exit "${FAKE_CLIPPY_RC:-0}" ;;
    test)
        for a in "$@"; do
            if [ "$a" = --no-run ]; then
                [ "${FAKE_BUILD_RC:-0}" = 0 ] || exit "$FAKE_BUILD_RC"
                echo '{"reason":"compiler-artifact","executable":"/bin/true","target":{"kind":["lib"]}}'
                echo '{"reason":"build-finished","success":true}'
                exit 0
            fi
        done
        exit "${FAKE_DOC_RC:-0}" ;;
esac
exit 0
"""


# A case held starved without the host's service manager: it keeps gaining CPU, far
# under any bound, at about a tenth of one core (20 ms of work every 220 ms), as a case
# runnable but not given the CPU looks to scripts/gate_case.py, then exits 0 after
# SECS. A short wall backstop (3 s) fires first; a rerun without one would pass.
SPINNER = r"""import sys, time
end = time.monotonic() + float(sys.argv[1])
while time.monotonic() < end:
    t = time.monotonic()
    while time.monotonic() - t < 0.02:
        pass
    time.sleep(0.2)
"""


class Lane(unittest.TestCase):
    """scripts/ci-backend-lanes.sh armv7 on one crate with NEON (two variants)."""

    def setUp(self):
        self.tmp = pathlib.Path(tempfile.mkdtemp(prefix="gate-false-pass."))
        bin_dir = self.tmp / "bin"
        bin_dir.mkdir()
        (bin_dir / "cargo").write_text(FAKE_CARGO)
        (bin_dir / "cargo").chmod(0o755)
        (self.tmp / "spinner.py").write_text(SPINNER)
        self.env = dict(os.environ, PATH=f"{bin_dir}:{os.environ['PATH']}", LANES_CRATES="eidos-mask",
                        FAKE_SPINNER=str(self.tmp / "spinner.py"), FAKE_RUN_COUNT=str(self.tmp / "runs"),
                        LANES_VARIANTS="neon1 neon0", LANES_RUNNER="nextest", LANES_REUSE="0",
                        LANES_RESULT_FILE=str(self.tmp / "rows.tsv"), EIDOS_GATE_RECORDS=str(self.tmp / "rec"),
                        CARGO_TARGET_DIR=str(self.tmp / "target"), TMPDIR=str(self.tmp))
        for k in ("EIDOS_QEMU_TOKENS", "LANES_CHECK_ONLY"):
            self.env.pop(k, None)

    def tearDown(self):
        shutil.rmtree(self.tmp, ignore_errors=True)

    def lane(self, **planted):
        (self.tmp / "rows.tsv").write_text("")
        env = dict(self.env, **{k: str(v) for k, v in planted.items()})
        p = subprocess.run(["bash", "scripts/ci-backend-lanes.sh", "armv7", "0", "1"], cwd=ROOT, env=env,
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=120)
        rows = [l.split("\t") for l in (self.tmp / "rows.tsv").read_text().splitlines() if l.strip()]
        return gate.variant_statuses(["neon1", "neon0"], rows, p.returncode, gate.lane_done(p.stdout)), p

    def test_green(self):
        st, p = self.lane()
        self.assertEqual(st, {"neon1": "passed", "neon0": "passed"}, p.stdout[-2000:])

    def test_failing_run_fails_its_variant(self):
        st, p = self.lane(FAKE_NEXTEST_RC=1)
        self.assertNotEqual(p.returncode, 0)
        self.assertEqual(st, {"neon1": "failed", "neon0": "failed"}, p.stdout[-2000:])

    def test_failing_first_step_green_later_steps(self):
        # clippy (the first step) red, the build and every run green.
        st, p = self.lane(FAKE_CLIPPY_RC=1)
        self.assertNotEqual(p.returncode, 0)
        self.assertEqual(st, {"neon1": "failed", "neon0": "failed"}, p.stdout[-2000:])

    def test_failing_build(self):
        st, p = self.lane(FAKE_BUILD_RC=101)
        self.assertNotEqual(p.returncode, 0)
        self.assertEqual(set(st.values()), {"failed"}, p.stdout[-2000:])

    def test_failing_doctest(self):
        st, p = self.lane(FAKE_DOC_RC=1)
        self.assertNotEqual(p.returncode, 0)
        self.assertEqual(set(st.values()), {"failed"}, p.stdout[-2000:])


    def test_starved_run_is_red_named_unrecorded_and_not_rerun(self):
        st, p = self.lane(FAKE_STARVE_SECS=8, EIDOS_GATE_RUN_WALL=3)
        self.assertNotEqual(p.returncode, 0)
        self.assertEqual(st, {"neon1": "failed", "neon0": "failed"}, p.stdout[-3000:])
        rows = [l.split("\t") for l in (self.tmp / "rows.tsv").read_text().splitlines() if l.strip()]
        runs = [r for r in rows if r[3] == "nextest"]
        self.assertEqual(sorted((r[1], r[5]) for r in runs), [("neon0", "fail"), ("neon1", "fail")], rows)
        # Named: the lane says starved, gate_case.py gives the CPU it got, its wall time and its bound.
        self.assertEqual(p.stdout.count("starved at the wall backstop"), 2, p.stdout[-3000:])
        self.assertRegex(p.stdout, r"cpu \d+s of bound \d+s in \d+s wall: runnable, not given the CPU")
        # Run once each: no second run, in the log or in the stand-in's own count.
        self.assertEqual((self.tmp / "runs").read_text().split(), ["run", "run"])
        self.assertNotIn("rerun", p.stdout)
        # Nothing recorded: no reuse record and no green case row for a starved run.
        recorded = "".join(f.read_text() for f in (self.tmp / "rec").rglob("*") if f.is_file())
        self.assertNotIn("nextest run", recorded)
        self.assertNotRegex(recorded, r"run:armv7:neon[01]:eidos-mask:nextest")


class Verdicts(unittest.TestCase):
    """gate.py's verdicts on what a lane or a step reports."""

    ROW = ["armv7", "neon1", "eidos-mask", "nextest", "run", "pass", "-"]

    def test_variant_without_rows_fails_beside_a_failed_one(self):
        rows = [["armv7", "neon0", "eidos-mask", "nextest", "run", "fail", "-"]]
        self.assertEqual(gate.variant_statuses(["neon1", "neon0"], rows, 1, 1)["neon1"], "failed")

    def test_lane_that_did_not_finish_fails(self):
        self.assertEqual(gate.variant_statuses(["neon1"], [self.ROW], 0, None), {"neon1": "failed"})

    def test_lane_red_with_no_fail_row_fails(self):
        self.assertEqual(gate.variant_statuses(["neon1"], [self.ROW], 1, 0), {"neon1": "failed"})

    def test_fail_count_must_match_rows(self):
        self.assertEqual(gate.variant_statuses(["neon1"], [self.ROW], 1, 2), {"neon1": "failed"})

    def test_lane_done_marker(self):
        self.assertEqual(gate.lane_done("x\nLANE_DONE armv7 shard 0/1 runs per variant: neon1=1 fail=0\n"), 0)
        self.assertIsNone(gate.lane_done("lane armv7 shard 0/1: eidos-mask\n"))

    def test_steps_rc(self):
        self.assertEqual(gate.steps_rc([0, 0]), 0)
        for rcs in ([0, 1], [1, 0], [0, -9], [-9], []):
            self.assertNotEqual(gate.steps_rc(rcs), 0, rcs)


PIECE_CHILD = """
import importlib.util, sys
spec = importlib.util.spec_from_file_location("gate", sys.argv[1])
gate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gate)
runner = gate.Runner(sys.argv[2], None, parallel=False)
icount = ["eidos-daedalus"]
runner.piece("op-icount", ["sh", "-c", "exit " + sys.argv[3]], skips=gate.icount_skips(icount))
"""


class Steps(unittest.TestCase):
    """Real steps through gate.py's Runner (gate_case.py, /usr/bin/time), as host:main runs them."""

    def run_steps(self, *cmds):
        with tempfile.TemporaryDirectory() as logdir:
            env = dict(os.environ, EIDOS_GATE_RECORDS=logdir)
            runner = gate.Runner(logdir, None, parallel=False)
            return [runner.piece(f"s{i}", c, env) for i, c in enumerate(cmds)]

    def test_failing_first_step(self):
        rcs = self.run_steps(["false"], ["true"])
        self.assertNotEqual(gate.steps_rc(rcs), 0, rcs)

    def test_op_icount_nothing_to_count_is_a_skip_and_a_failure_is_red(self):
        # op-icount-check.sh exits 0 when every count is in bounds, 3 when no baseline op is in
        # the crates, 1 when a count fails; each is on the Gate-Lanes line.
        icount = ["eidos-daedalus"]
        for code, printed, green, record in (
                (0, "ok", True, "passed"),
                (3, "SKIPPED (no baseline op in eidos-daedalus)", True, "not-run(no-baseline-op-in-eidos-daedalus)"),
                (1, "FAILED (exit 1)", False, "failed")):
            with tempfile.TemporaryDirectory() as logdir:
                env = dict(os.environ, EIDOS_GATE_RECORDS=logdir)
                out = subprocess.run(
                    [sys.executable, "-c", PIECE_CHILD, str(ROOT / "scripts" / "gate.py"), logdir, str(code)],
                    env=env, capture_output=True, text=True, check=True).stdout
            self.assertIn(f"==> gate: op-icount: {printed} ", out, (code, out))
            for other in {"SKIPPED", "FAILED"} - {printed.split()[0]}:
                self.assertNotIn(other, out, (code, out))
            status = {"aarch64:a76": "passed"}
            gate.record_icount(status, code, icount)
            self.assertEqual(gate.verdict(status, ["aarch64:a76"]), green, (code, status))
            self.assertIn(f" step:op-icount={record}", gate.trailer_of(status), (code, status))

    def test_exit_0_without_end_marker(self):
        # A gate script that exits 0 before its last line (an echo, a trap, a missing errexit).
        with tempfile.TemporaryDirectory() as d:
            for body, want_ok in (("echo half-way; exit 0", False), ("echo CI_DONE all", True)):
                script = pathlib.Path(d) / "ci.sh"
                script.write_text(f"#!/bin/sh\n{body}\n")
                script.chmod(0o755)
                (rc,) = self.run_steps([str(script)])
                self.assertEqual(rc == 0, want_ok, (body, rc))

    def test_starved_step_is_red_and_not_rerun(self):
        with tempfile.TemporaryDirectory() as d:
            spinner = pathlib.Path(d) / "spinner.py"
            spinner.write_text(SPINNER)
            count = pathlib.Path(d) / "runs"
            step = ["sh", "-c", f'echo run >>"{count}"; exec python3 "{spinner}" 8']
            with tempfile.TemporaryDirectory() as logdir:
                env = dict(os.environ, EIDOS_GATE_RECORDS=logdir, EIDOS_GATE_STEP_WALL="3")
                runner = gate.Runner(logdir, None, parallel=False)
                rc = runner.piece("starve", step, env)
                logs = sorted(os.listdir(logdir))
                text = open(os.path.join(logdir, "starve.log")).read()
                recorded = "".join(open(os.path.join(logdir, f)).read() for f in logs if f.endswith(".tsv"))
            self.assertEqual(rc, 75)
            self.assertNotEqual(gate.steps_rc([rc]), 0)
            self.assertEqual(count.read_text().split(), ["run"])
            self.assertFalse([f for f in logs if "rerun" in f], logs)
            self.assertRegex(text, r"cpu \d+s of bound \d+s in \d+s wall: runnable, not given the CPU")
            self.assertNotIn("step:starve", recorded)
            self.assertEqual([r[1] for r in runner.rows], [75])

    def test_step_whose_timer_is_killed(self):
        # The step kills the /usr/bin/time at the top of its own tree (an OOM kill does
        # this): subprocess reports -9, which max() over the steps would have passed.
        kill_timer = ["python3", "-c",
                      "import os,signal;p=os.getppid();"
                      "pp=int(open(f'/proc/{p}/stat').read().rsplit(')',1)[1].split()[1]);"
                      "os.kill(pp,signal.SIGKILL)"]
        rcs = self.run_steps(["true"], kill_timer)
        self.assertLess(rcs[1], 0, rcs)
        self.assertNotEqual(gate.steps_rc(rcs), 0, rcs)


class Keys(unittest.TestCase):
    """The working area's own variables never stop a run from getting a content key."""

    def test_area_variables_are_not_test_inputs(self):
        # Every variable the working area's env.sh exports (each names a directory),
        # read from scripts/setup-workarea.sh, so a new one is covered too: none may
        # be a keyed directory variable, or every run loses its key (EIDOS_AREA in
        # batch 1, then OPM_TMP, which EIDOS_AREA had hidden).
        spec = importlib.util.spec_from_file_location("gate_keys", ROOT / "scripts" / "gate_keys.py")
        keys = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(keys)
        text = (ROOT / "scripts" / "setup-workarea.sh").read_text()
        exported = re.findall(r"^export ([A-Z0-9_]+)=", text, re.M)
        self.assertIn("OPM_TMP", exported)
        saved = {n: os.environ.get(n) for n in exported}
        os.environ.update({n: str(ROOT) for n in exported})  # a directory, as env.sh sets them
        try:
            keyed = [n for n in keys.env_names() if n in exported and not n.startswith(("CARGO", "RUST"))]
            self.assertEqual(keyed, [])
        finally:
            for n, v in saved.items():
                if v is None:
                    os.environ.pop(n)
                else:
                    os.environ[n] = v


if __name__ == "__main__":
    unittest.main()
