"""verify-push compares CODE trees: docs and notes never cost a gate run.

Each case builds a throwaway repository holding a copy of scripts/gate.py, a
gates.tsv record for the gated tree, and the commits under test, then runs
`gate.py verify-push` against it.

    python3 -m unittest scripts/tests/test_gate_verify_push.py
"""

from __future__ import annotations

import os
import pathlib
import shutil
import subprocess
import tempfile
import unittest

GATE = pathlib.Path(__file__).resolve().parents[1] / "gate.py"
LANES = (
    "Gate-Lanes: host:checks=passed host:main=passed bare:thumbv7em=passed "
    "bare:aarch64-none=passed bare:riscv32imc=passed aarch64:a76=passed "
    "armv7:neon1=passed armv7:neon0=passed rvv:v128=passed rvv:v256=passed "
    "rvv:v512=passed rvv:voff=passed"
)


class VerifyPush(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.repo = pathlib.Path(self.tmp.name) / "repo"
        self.records = pathlib.Path(self.tmp.name) / "records"
        (self.records / "blocks").mkdir(parents=True)
        (self.repo / "scripts").mkdir(parents=True)
        shutil.copy(GATE, self.repo / "scripts" / "gate.py")
        self.git("init", "-q", "-b", "next")
        self.git("config", "user.email", "t@example.invalid")
        self.git("config", "user.name", "t")
        self.write("crates/a/src/lib.rs", "pub fn a() {}\n")
        self.write("docs/accel/ops.toml", "op = 1\n")
        self.write("TODO.md", "# todo\n")
        self.commit("base")
        self.base = self.rev("HEAD")
        self.write("crates/a/src/lib.rs", "pub fn a() -> u8 { 1 }\n")
        self.commit("change")
        tree = self.rev("HEAD^{tree}")
        # The gated commit carries the trailers of its green record.
        self.git("commit", "-q", "--amend", "-m", f"change\n\n{LANES}\nGate-Tree: {tree}")
        (self.records / "gates.tsv").write_text(f"{tree}\t{self.base}\t0\t0\t1\t{LANES}\n")

    def tearDown(self):
        self.tmp.cleanup()

    def git(self, *args):
        return subprocess.run(["git", "-C", str(self.repo), *args], check=True,
                              capture_output=True, text=True).stdout

    def rev(self, r):
        return self.git("rev-parse", r).strip()

    def write(self, path, text):
        p = self.repo / path
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text)

    def commit(self, msg):
        self.git("add", "-A")
        self.git("commit", "-q", "-m", msg)

    def verify(self):
        env = dict(os.environ, EIDOS_GATE_RECORDS=str(self.records),
                   EIDOS_VERIFY_PUSH_NO_TEXT_CHECKS="1")
        return subprocess.run(
            ["python3", str(self.repo / "scripts" / "gate.py"), "verify-push", "--onto", self.base, "HEAD"],
            capture_output=True, text=True, env=env)

    def assert_ok(self, r):
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertIn("record ok", r.stdout)

    def assert_refused(self, r, words):
        self.assertNotEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertIn("REFUSED", r.stderr)
        self.assertIn(words, r.stderr)

    def test_gated_tip_pushes(self):
        self.assert_ok(self.verify())

    def test_notes_only_commits_above_push_without_a_gate(self):
        self.write("TODO.md", "# todo\n- [x] done\n")
        self.commit("TODO: tick")
        self.write("crates/a/README.md", "notes\n")
        self.write("docs/guide.md", "guide\n")
        self.write("LICENSE-MIT", "mit\n")
        self.commit("Docs: guide")
        r = self.verify()
        self.assert_ok(r)
        self.assertIn("docs/notes-only", r.stdout)

    def test_code_above_the_gated_commit_is_refused(self):
        self.write("TODO.md", "# todo 2\n")
        self.write("crates/a/src/lib.rs", "pub fn a() -> u8 { 2 }\n")
        self.commit("TODO plus code")
        self.assert_refused(self.verify(), "crates/a/src/lib.rs")

    def test_data_under_docs_is_code(self):
        self.write("docs/accel/ops.toml", "op = 2\n")
        self.commit("Docs: ops table")
        self.assert_refused(self.verify(), "docs/accel/ops.toml")

    def test_a_notes_commit_after_a_code_commit_without_trailers_is_refused(self):
        self.write("crates/a/src/lib.rs", "pub fn a() -> u8 { 3 }\n")
        self.commit("ungated code")
        self.write("TODO.md", "# todo 3\n")
        self.commit("TODO")
        self.assert_refused(self.verify(), "crates/a/src/lib.rs")

    def test_no_trailers_anywhere_is_refused(self):
        self.git("checkout", "-q", "--orphan", "bare")
        self.commit("no trailers")
        self.assert_refused(self.verify(), "trailers")

    def test_trailers_not_matching_the_record_are_refused(self):
        (self.records / "gates.tsv").write_text(
            (self.records / "gates.tsv").read_text().replace("rvv:voff=passed", "rvv:voff=failed"))
        self.assert_refused(self.verify(), "differs from the record")


class LaneGrammar(unittest.TestCase):
    """Gate-Lanes values: the three shared forms, plus `reused` from older trailers."""

    def test_values(self):
        import importlib.util
        spec = importlib.util.spec_from_file_location(
            "gate", pathlib.Path(__file__).resolve().parents[1] / "gate.py")
        gate = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(gate)
        for value in ("passed", "passed(3-of-5-reused)", "passed(5-of-5-reused)", "reused"):
            self.assertTrue(gate.lane_ok(value), value)
        for value in (gate.COMPILED, "not-run(behind)", "failed", "check-failed", "compiled", ""):
            self.assertFalse(gate.lane_ok(value), value)
        self.assertTrue(gate.COMPILED.startswith("not-run("))


if __name__ == "__main__":
    unittest.main()
