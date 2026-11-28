"""Every gate runs in one checkout, one at a time (scripts/gate.py run_in_checkout).

A throwaway repository stands in for the project: a source worktree with a
committed file, an uncommitted edit and an untracked file, and a gate checkout
beside it. A stand-in child records where it ran, what it saw and which lock
it ran under, in place of the gate itself.

Run: python3 -m unittest scripts/tests/test_gate_checkout.py (scripts/ci.sh checks).
"""

from __future__ import annotations

import importlib.util
import json
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[2]

# What the stand-in child saw: its directory, the files of the gated tree, the lock it ran under.
CHILD = r"""import json, os, sys
seen = {"cwd": os.getcwd(), "locked": os.environ.get("EIDOS_GATE_LOCKED"),
        "files": {n: open(n).read() for n in sorted(os.listdir(".")) if os.path.isfile(n) and n != ".git"}}
json.dump(seen, open(sys.argv[1], "w"))
"""


def git(cwd, *args):
    return subprocess.run(["git", "-C", str(cwd), *args], check=True, capture_output=True, text=True).stdout


class Checkout(unittest.TestCase):
    def setUp(self):
        self.tmp = pathlib.Path(tempfile.mkdtemp(prefix="gate-checkout."))
        self.src = self.tmp / "src"
        self.src.mkdir()
        git(self.src, "init", "-q", "-b", "main")
        git(self.src, "config", "user.email", "gate@test")
        git(self.src, "config", "user.name", "gate test")
        (self.src / "a.txt").write_text("a committed\n")
        (self.src / "b.txt").write_text("b committed\n")
        git(self.src, "add", "-A")
        git(self.src, "commit", "-q", "-m", "base")
        spec = importlib.util.spec_from_file_location("gate_under_test", ROOT / "scripts" / "gate.py")
        self.gate = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(self.gate)
        self.gate.ROOT = str(self.src)
        self.gate.GATE_CHECKOUT = str(self.tmp / "gate")
        self.seen = self.tmp / "seen.json"

    def tearDown(self):
        subprocess.run(["git", "-C", str(self.src), "worktree", "prune"], capture_output=True)
        shutil.rmtree(self.tmp, ignore_errors=True)

    def run_gate(self):
        if self.seen.exists():
            self.seen.unlink()
        return self.gate.run_in_checkout([], child=[sys.executable, "-c", CHILD, str(self.seen)])

    def test_the_worktree_tree_runs_in_the_checkout_under_the_lock(self):
        (self.src / "a.txt").write_text("a edited, not committed\n")
        (self.src / "c.txt").write_text("c untracked\n")
        tree = self.gate.worktree_tree()
        self.assertEqual(self.run_gate(), 0)
        seen = json.loads(self.seen.read_text())
        self.assertEqual(os.path.realpath(seen["cwd"]), os.path.realpath(self.tmp / "gate"))
        self.assertEqual(seen["files"], {"a.txt": "a edited, not committed\n", "b.txt": "b committed\n",
                                         "c.txt": "c untracked\n"})
        self.assertEqual(seen["locked"], str(os.getpid()))
        self.assertEqual(git(self.tmp / "gate", "rev-parse", "HEAD^{tree}").strip(), tree)
        self.assertFalse(os.path.exists(self.gate.lock_path()), "the lock is released")
        self.assertEqual(git(self.src, "status", "--porcelain"), " M a.txt\n?? c.txt\n",
                         "the source worktree is untouched")

    def test_a_second_tree_rewrites_only_the_files_that_changed(self):
        self.assertEqual(self.run_gate(), 0)
        old = 1_000_000_000
        for name in ("a.txt", "b.txt"):
            os.utime(self.tmp / "gate" / name, (old, old))
        (self.src / "a.txt").write_text("a changed\n")
        self.assertEqual(self.run_gate(), 0)
        self.assertEqual((self.tmp / "gate" / "a.txt").read_text(), "a changed\n")
        self.assertNotEqual(os.stat(self.tmp / "gate" / "a.txt").st_mtime, old)
        self.assertEqual(os.stat(self.tmp / "gate" / "b.txt").st_mtime, old, "an unchanged file keeps its mtime")

    def test_a_live_lock_is_refused_and_kept(self):
        lock = pathlib.Path(self.gate.lock_path())
        holder = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(30)"])
        try:
            text = f"{holder.pid} {self.gate._start_time(holder.pid)} 2026-11-27T00:00:00 tree t from elsewhere\n"
            lock.write_text(text)
            with self.assertRaises(SystemExit) as raised:
                self.run_gate()
            self.assertIn("busy", str(raised.exception))
            self.assertIn(str(holder.pid), str(raised.exception))
            self.assertEqual(lock.read_text(), text, "the lock is not touched")
            self.assertFalse(self.seen.exists(), "nothing ran")
        finally:
            holder.kill()
            holder.wait()

    def test_a_stale_lock_is_named_and_never_broken(self):
        lock = pathlib.Path(self.gate.lock_path())
        gone = subprocess.Popen(["true"])
        gone.wait()
        text = f"{gone.pid} 12345 2026-11-27T00:00:00 tree t from elsewhere\n"
        lock.write_text(text)
        with self.assertRaises(SystemExit) as raised:
            self.run_gate()
        self.assertIn("stale lock", str(raised.exception))
        self.assertIn(str(gone.pid), str(raised.exception))
        self.assertEqual(lock.read_text(), text, "a stale lock stays until removed by hand")
        self.assertFalse(self.seen.exists(), "nothing ran")

    def test_local_changes_in_the_checkout_are_refused(self):
        self.assertEqual(self.run_gate(), 0)
        for plant in ("untracked", "edited"):
            with self.subTest(plant):
                if plant == "untracked":
                    (self.tmp / "gate" / "stray.txt").write_text("left behind\n")
                else:
                    (self.tmp / "gate" / "b.txt").write_text("edited in the checkout\n")
                self.assertEqual(self.run_gate(), 2)
                self.assertFalse(self.seen.exists(), "nothing ran")
                self.assertFalse(os.path.exists(self.gate.lock_path()), "the lock is released")
                git(self.tmp / "gate", "checkout", "-q", "--", ".")
                git(self.tmp / "gate", "clean", "-qfd")


if __name__ == "__main__":
    unittest.main()
