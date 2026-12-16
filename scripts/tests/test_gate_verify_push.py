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


class Fixture(unittest.TestCase):
    """A throwaway repository with a gated commit and its green record."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.repo = pathlib.Path(self.tmp.name) / "repo"
        self.records = pathlib.Path(self.tmp.name) / "records"
        (self.records / "blocks").mkdir(parents=True)
        (self.repo / "scripts").mkdir(parents=True)
        shutil.copy(GATE, self.repo / "scripts" / "gate.py")
        shutil.copy(GATE.parent / "gate-lanes.map", self.repo / "scripts" / "gate-lanes.map")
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

    def set_record(self, lanes):
        """The gated commit and its green record both carry LANES (as an older gate, or a
        hand-made record, could)."""
        tree = self.rev("HEAD^{tree}")
        self.git("commit", "-q", "--amend", "-m", f"change\n\n{lanes}\nGate-Tree: {tree}")
        (self.records / "gates.tsv").write_text(f"{tree}\t{self.base}\t0\t0\t1\t{lanes}\n")


class VerifyPush(Fixture):
    def test_gated_tip_pushes(self):
        self.assert_ok(self.verify())

    def test_notes_only_commits_above_push_without_a_gate(self):
        self.write("TODO.md", "# todo\n- [x] done\n")
        self.commit("TODO: tick")
        self.write("crates/a/README.md", "notes\n")
        self.write("docs/guide.md", "guide\n")
        self.write("LICENSE", "gpl\n")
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

    def test_a_touched_lane_that_failed_to_build_is_refused(self):
        # The planted compile error: host:main (ci.sh's clippy) failed, yet the record is green.
        self.set_record(LANES.replace("host:main=passed", "host:main=failed"))
        self.assert_refused(self.verify(), "host:main=failed")

    def test_a_touched_lane_that_did_not_run_is_refused(self):
        self.set_record(LANES.replace("host:main=passed", "host:main=not-run(dropped:slow)"))
        self.assert_refused(self.verify(), "host:main=not-run(dropped:slow)")

    def test_an_untouched_lane_behind_still_pushes(self):
        self.set_record(LANES.replace("rvv:voff=passed", "rvv:voff=not-run(behind)"))
        self.assert_ok(self.verify())

    def test_a_stale_record_copied_onto_newer_code_is_refused(self):
        # The planted stale lane: the trailers of the gated tree on a commit whose code moved on.
        old = self.rev("HEAD^{tree}")
        self.write("crates/a/src/lib.rs", "pub fn a() -> u8 { 4 }\n")
        self.git("add", "-A")
        self.git("commit", "-q", "-m", f"newer code\n\n{LANES}\nGate-Tree: {old}")
        self.assert_refused(self.verify(), "differs from the tested one")


class CarriedPass(Fixture):
    """A pass tested on an old base, rebased over upstream commits: it stands only when none of
    them changes an input of the lanes it covers. The change is in crates/mid, a real
    workspace: top -> mid -> low, top -> side, and far on its own."""

    def setUp(self):
        super().setUp()
        self.write("Cargo.toml", '[workspace]\nresolver = "2"\nmembers = ["crates/low", "crates/mid", '
                                 '"crates/top", "crates/side", "crates/far"]\n')
        for name, deps in (("low", []), ("mid", ["low"]), ("top", ["mid", "side"]), ("side", []), ("far", [])):
            self.write(f"crates/{name}/Cargo.toml",
                       f'[package]\nname = "x-{name}"\nversion = "0.0.0"\nedition = "2021"\n[dependencies]\n'
                       + "".join(f'x-{d} = {{ path = "../{d}" }}\n' for d in deps))
        self.write("crates/low/src/lib.rs", "pub fn low() -> u8 { 1 }\n")
        self.write("crates/low/src/extra.rs", "")
        self.write("crates/mid/src/lib.rs", "pub fn mid() -> u8 { 1 }\n")
        self.write("crates/side/src/lib.rs", "pub fn side() -> u8 { 1 }\n")
        self.write("crates/top/src/lib.rs", "pub fn top() -> u8 { x_mid::mid() + x_side::side() }\n")
        self.write("crates/far/src/lib.rs", "pub fn far() -> u8 { 1 }\n")
        self.write(".gitignore", "target/\n")
        subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=self.repo, check=True, capture_output=True)
        self.commit("workspace")
        self.base = self.rev("HEAD")

    def check(self):
        env = dict(os.environ, CARGO_TARGET_DIR=str(pathlib.Path(self.tmp.name) / "target"))
        return subprocess.run(["cargo", "check", "-q", "--offline", "--workspace"], cwd=self.repo,
                              capture_output=True, text=True, env=env)

    def land(self, change, upstream):
        """The gated CHANGE (path -> text) on the old base, rebased over UPSTREAM's commit."""
        old = self.base
        for path, text in change.items():
            self.write(path, text)
        self.commit("change")
        tree = self.rev("HEAD^{tree}")
        self.git("commit", "-q", "--amend", "-m", f"change\n\n{LANES}\nGate-Tree: {tree}")
        (self.records / "gates.tsv").write_text(f"{tree}\t{old}\t0\t0\t1\t{LANES}\n")
        mine = self.rev("HEAD")
        self.git("checkout", "-q", "--detach", old)
        for path, text in upstream.items():
            self.write(path, text)
        self.commit("upstream")
        self.base = self.rev("HEAD")  # what the push goes onto
        self.git("cherry-pick", mine)

    MID = {"crates/mid/src/lib.rs": "pub fn mid() -> u8 { x_low::low() }\n"}

    def test_an_upstream_break_of_a_dependency_is_refused(self):
        for path, text in self.MID.items():
            self.write(path, text)
        self.assertEqual(self.check().returncode, 0, "the change builds on its own base")
        self.git("checkout", "-q", "--", ".")
        # Upstream renames the function the change calls: no file in common, and the merge is clean.
        self.land(self.MID, {"crates/low/src/lib.rs": "pub fn renamed() -> u8 { 1 }\n"})
        self.assertNotEqual(self.check().returncode, 0, "the plant breaks the rebased tree")
        self.assert_refused(self.verify(), "inputs of the lanes")

    def test_an_upstream_change_of_a_dependent_is_refused(self):
        self.land(self.MID, {"crates/top/src/lib.rs": "pub fn top() -> u8 { x_mid::mid() }\n"})
        self.assert_refused(self.verify(), "crates/top/src/lib.rs")

    def test_an_upstream_change_of_what_a_dependent_builds_from_is_refused(self):
        self.land(self.MID, {"crates/side/src/lib.rs": "pub fn side() -> u8 { 2 }\n"})
        self.assert_refused(self.verify(), "crates/side/src/lib.rs")

    def test_a_crate_named_by_path_is_an_input(self):
        self.land({"crates/mid/src/lib.rs": 'include!("../../far/src/lib.rs");\npub fn mid() -> u8 { far() }\n'},
                  {"crates/far/src/lib.rs": "pub fn gone() -> u8 { 2 }\n"})
        self.assert_refused(self.verify(), "crates/far/src/lib.rs")

    def test_upstream_files_every_lane_reads_are_refused(self):
        for path in ("Cargo.lock", "rust-toolchain.toml", "scripts/ci.sh", "testing/x.pgm",
                     "crates/far/build.rs", "crates/far/extra/Cargo.toml"):
            with self.subTest(path):
                self.tearDown()
                self.setUp()
                self.land(self.MID, {path: "# moved\n"})
                self.assert_refused(self.verify(), path)

    def test_a_change_outside_the_crates_carries_nothing(self):
        self.land({"scripts/x.sh": "true\n"}, {"crates/far/src/lib.rs": "pub fn far() -> u8 { 2 }\n"})
        self.assert_refused(self.verify(), "crates/far/src/lib.rs")

    def test_unreadable_inputs_are_refused(self):
        self.land({"crates/ghost/src/lib.rs": "\n"}, {"crates/far/src/lib.rs": "pub fn far() -> u8 { 2 }\n"})
        self.assert_refused(self.verify(), "crates/far/src/lib.rs")

    def test_an_unrelated_crate_and_notes_carry_the_pass(self):
        self.land(self.MID, {"crates/far/src/lib.rs": "pub fn far() -> u8 { 2 }\n", "TODO.md": "# more\n"})
        self.assert_ok(self.verify())


class PrePushHook(Fixture):
    """scripts/hooks/pre-push, installed as core.hooksPath, refuses a push to dev or main
    that verify-push refuses: the real `git push` path, not a call a pusher can skip by
    forgetting it."""

    def setUp(self):
        super().setUp()
        (self.repo / "scripts" / "hooks").mkdir()
        shutil.copy(GATE.parent / "hooks" / "pre-push", self.repo / "scripts" / "hooks" / "pre-push")
        self.remote = pathlib.Path(self.tmp.name) / "remote.git"
        subprocess.run(["git", "init", "-q", "--bare", str(self.remote)], check=True)
        self.git("config", "core.hooksPath", "scripts/hooks")
        self.git("remote", "add", "origin", str(self.remote))

    def push(self, refspec):
        env = dict(os.environ, EIDOS_GATE_RECORDS=str(self.records),
                   EIDOS_VERIFY_PUSH_NO_TEXT_CHECKS="1")
        return subprocess.run(["git", "-C", str(self.repo), "push", "-q", "origin", refspec],
                              capture_output=True, text=True, env=env)

    def remote_dev(self):
        r = subprocess.run(["git", "-C", str(self.remote), "rev-parse", "-q", "--verify", "refs/heads/dev"],
                           capture_output=True, text=True)
        return r.stdout.strip() or None

    def test_a_stamped_tip_pushes_to_dev(self):
        r = self.push("HEAD:refs/heads/dev")
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertEqual(self.remote_dev(), self.rev("HEAD"))

    def test_an_unstamped_code_commit_is_refused_and_dev_does_not_move(self):
        self.assertEqual(self.push("HEAD:refs/heads/dev").returncode, 0)
        stamped = self.remote_dev()
        self.write("crates/a/src/lib.rs", "pub fn a() -> u8 { 5 }\n")
        self.commit("ungated code")
        r = self.push("HEAD:refs/heads/dev")
        self.assertNotEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertIn("pre-push: REFUSED", r.stderr)
        self.assertEqual(self.remote_dev(), stamped)

    def test_a_red_record_is_refused(self):
        self.set_record(LANES.replace("host:main=passed", "host:main=failed"))
        r = self.push("HEAD:refs/heads/dev")
        self.assertNotEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertIsNone(self.remote_dev())

    def test_deleting_dev_is_refused(self):
        self.assertEqual(self.push("HEAD:refs/heads/dev").returncode, 0)
        r = self.push(":refs/heads/dev")
        self.assertNotEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertIsNotNone(self.remote_dev())

    def test_other_branches_push_unchecked(self):
        self.write("crates/a/src/lib.rs", "pub fn a() -> u8 { 6 }\n")
        self.commit("work in progress")
        r = self.push("HEAD:refs/heads/scratch")
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)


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
