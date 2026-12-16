"""An emulated run's key covers what decides its result, and only that.

The real scripts/ci-backend-lanes.sh runs one crate on armv7 with NEON (one
variant) in a throwaway copy of the scripts and workspace files, with a
stand-in `cargo` first on PATH (no compiler or emulator runs). A first lane
records its green runs; each case then plants one change and runs the lane
again: a change to how a case is run or judged (its stall, its wall backstop,
the case runner) runs every case again; a change to the gate's selection or
reports (gate.py) or to the key code's plumbing reuses them.

Run: python3 -m unittest scripts/tests/test_gate_rekey.py (scripts/ci.sh checks).
"""

from __future__ import annotations

import os
import pathlib
import re
import shutil
import subprocess
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[2]

FAKE_CARGO = r"""#!/bin/sh
case "$1 $2" in
    "nextest --version") echo "cargo-nextest 0.0.0-stand-in"; exit 0 ;;
    "nextest run") echo run >>"$FAKE_RUN_COUNT"; exit 0 ;;
esac
case "$1" in
    test)
        for a in "$@"; do
            if [ "$a" = --no-run ]; then
                echo '{"reason":"compiler-artifact","executable":"/bin/true","target":{"kind":["lib"]}}'
                echo '{"reason":"build-finished","success":true}'
                exit 0
            fi
        done
        echo run >>"$FAKE_RUN_COUNT"; exit 0 ;;
esac
exit 0
"""

COPY = ["scripts", "Cargo.toml", "Cargo.lock", "rust-toolchain.toml", ".cargo", "crates/mask"]


class Rekey(unittest.TestCase):
    def setUp(self):
        self.tmp = pathlib.Path(tempfile.mkdtemp(prefix="gate-rekey."))
        self.repo = self.tmp / "repo"
        for rel in COPY:
            src, dst = ROOT / rel, self.repo / rel
            if src.is_dir():
                shutil.copytree(src, dst, ignore=shutil.ignore_patterns("__pycache__", "target"))
            elif src.exists():
                dst.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(src, dst)
        for args in (["init", "-q"], ["add", "-A"],
                     ["-c", "user.email=g@t", "-c", "user.name=g", "commit", "-q", "-m", "copy"]):
            subprocess.run(["git", "-C", str(self.repo), *args], check=True, capture_output=True)
        bin_dir = self.tmp / "bin"
        bin_dir.mkdir()
        (bin_dir / "cargo").write_text(FAKE_CARGO)
        (bin_dir / "cargo").chmod(0o755)
        self.env = dict(os.environ, PATH=f"{bin_dir}:{os.environ['PATH']}", LANES_CRATES="eidos-mask",
                        LANES_VARIANTS="neon1", LANES_RUNNER="nextest", LANES_REUSE="1",
                        FAKE_RUN_COUNT=str(self.tmp / "runs"), EIDOS_GATE_RECORDS=str(self.tmp / "rec"),
                        CARGO_TARGET_DIR=str(self.tmp / "target"), TMPDIR=str(self.tmp))
        for k in ("EIDOS_QEMU_TOKENS", "LANES_CHECK_ONLY", "EIDOS_GATE_RUN_WALL"):
            self.env.pop(k, None)
        reused, ran = self.lane()
        self.assertEqual((reused, ran), (0, 2), "the first lane runs the tests and the doctests")
        self.assertEqual(self.lane(), (2, 0), "an unchanged lane reuses both")

    def tearDown(self):
        shutil.rmtree(self.tmp, ignore_errors=True)

    def lane(self, **env):
        runs = self.tmp / "runs"
        runs.write_text("")
        p = subprocess.run(["bash", "scripts/ci-backend-lanes.sh", "armv7", "0", "1"], cwd=self.repo,
                           env=dict(self.env, **env), stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                           text=True, timeout=120)
        self.assertEqual(p.returncode, 0, p.stdout[-2000:])
        return p.stdout.count("REUSED:"), len(runs.read_text().split())

    def edit(self, rel, old, new):
        path = self.repo / rel
        text = path.read_text()
        self.assertIn(old, text, rel)
        path.write_text(text.replace(old, new, 1))

    def test_a_report_or_selection_change_reuses(self):
        self.edit("scripts/gate.py", 'print(f"Gate-Tree: {tree}")', 'print(f"Gate-Tree:  {tree}")')
        self.edit("scripts/gate.py", "DRIFT_COMMITS = 10", "DRIFT_COMMITS = 11")
        self.assertEqual(self.lane(), (2, 0))

    def test_lane_plumbing_reuses(self):
        self.edit("scripts/ci-backend-lanes.sh", "# Runs: with cargo-nextest installed",
                  "# Runs (reworded): with cargo-nextest installed")
        self.assertEqual(self.lane(), (2, 0))

    def test_a_tighter_stall_runs_again(self):
        self.edit("scripts/ci-backend-lanes.sh", "run_stall=300", "run_stall=200")
        self.assertEqual(self.lane(), (0, 2))

    def test_a_different_wall_backstop_runs_again(self):
        self.assertEqual(self.lane(EIDOS_GATE_RUN_WALL="3600"), (0, 2))

    def test_a_case_runner_bound_change_runs_again(self):
        self.edit("scripts/gate_case.py", '"run": (120, 32000)', '"run": (60, 32000)')
        self.assertEqual(self.lane(), (0, 2))

    def test_an_emulator_wrapper_change_runs_again(self):
        self.edit("scripts/qemu-arm.sh", "\n", "\n# changed\n")
        self.assertEqual(self.lane(), (0, 2))


if __name__ == "__main__":
    unittest.main()
