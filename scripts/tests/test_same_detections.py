"""step:same-detections (scripts/check-same-detections.sh): a commit trailer `Output: unchanged`,
--same-output or a toolchain change runs it, its result decides the verdict, an acknowledged
toolchain output change (`Output: changed (toolchain)`) makes it a report, and a base it cannot
measure is recorded not-run, never passed.

Run: python3 -m unittest scripts/tests/test_same_detections.py (scripts/ci.sh checks).
"""

import importlib.util
import os
import pathlib
import re
import subprocess
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[2]

spec = importlib.util.spec_from_file_location("gate_same", ROOT / "scripts" / "gate.py")
gate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gate)


def git(repo, *args, env=None):
    return subprocess.run(["git", "-C", repo, *args], capture_output=True, text=True, check=True,
                          env=env).stdout


class Claims(unittest.TestCase):
    def test_unchanged_claims_and_changed_acknowledges(self):
        log = ("a1\x00unchanged\n\x1e\n"
               "b2\x00changed (toolchain)\n\x1e\n"
               "c3\x00\n\x1e\n"
               "d4\x00 Unchanged \n\x1e\n"
               "e5\x00moved\n\x1e\n")
        self.assertEqual(gate.same_output_claims(log), (["a1", "d4"], ["b2"]))

    def test_the_range_is_read_from_git_trailers(self):
        # A real repository: the trailer counts, the same words in the body do not.
        with tempfile.TemporaryDirectory() as repo:
            env = dict(os.environ, GIT_AUTHOR_NAME="t", GIT_AUTHOR_EMAIL="t@e", GIT_COMMITTER_NAME="t",
                       GIT_COMMITTER_EMAIL="t@e")
            fmt = "--format=%H%x00%(trailers:key=Output,valueonly)%x1e"
            git(repo, "init", "-q")
            git(repo, "commit", "-q", "--allow-empty", "-m", "base", env=env)
            base = git(repo, "rev-parse", "HEAD").strip()
            git(repo, "commit", "-q", "--allow-empty", "-m",
                "speed: a body line\n\nOutput: unchanged is said here, not as a trailer", env=env)
            self.assertEqual(gate.same_output_claims(git(repo, "log", fmt, f"{base}..HEAD")), ([], []))
            git(repo, "commit", "-q", "--allow-empty", "-m",
                "speed: faster\n\nOutput: unchanged\nCo-Authored-By: x <x@e>", env=env)
            claim = git(repo, "rev-parse", "HEAD").strip()
            self.assertEqual(gate.same_output_claims(git(repo, "log", fmt, f"{base}..HEAD")), ([claim], []))


class Selection(unittest.TestCase):
    def test_forced_by_the_flag(self):
        self.assertEqual(gate.same_output_plan(True, [], [], []), ("--same-output", False))
        self.assertEqual(gate.same_output_reason("HEAD", True)[0], "--same-output")

    def test_not_in_every_gate(self):
        # An empty range claims nothing and changes no toolchain.
        self.assertIsNone(gate.same_output_reason("HEAD", False))
        self.assertIsNone(gate.same_output_plan(False, [], ["b2"], []))

    def test_a_toolchain_change_runs_it(self):
        lines = {"Cargo.toml": ['rust-version = "1.100"'], "crates/a/Cargo.toml": ['serde = "1"']}
        files = ["rust-toolchain.toml", "Cargo.toml", "crates/a/Cargo.toml", "crates/a/rust-toolchain.toml"]
        hit = gate.toolchain_changes(files, lambda f: lines.get(f, []))
        self.assertEqual(hit, ["rust-toolchain.toml", "Cargo.toml (rust-version)"])
        why, report = gate.same_output_plan(False, [], [], hit)
        self.assertIn("toolchain changed", why)
        self.assertFalse(report)  # not acknowledged: it must pass

    def test_an_acknowledged_toolchain_change_is_a_report(self):
        why, report = gate.same_output_plan(False, [], ["b2"], ["rust-toolchain.toml"])
        self.assertTrue(report)
        self.assertIn("a report", why)
        # A claim that the output is unchanged, or the flag, keeps it strict.
        self.assertFalse(gate.same_output_plan(False, ["a1"], ["b2"], ["rust-toolchain.toml"])[1])
        self.assertFalse(gate.same_output_plan(True, [], ["b2"], ["rust-toolchain.toml"])[1])


class Verdict(unittest.TestCase):
    sel = ["host:checks", "host:main"]
    ok = {"host:checks": "passed", "host:main": "passed"}

    def test_a_red_step_turns_the_gate_red(self):
        self.assertTrue(gate.verdict(dict(self.ok, **{"step:same-detections": gate.same_detections_status(0)}),
                                     self.sel))
        self.assertFalse(gate.verdict(dict(self.ok, **{"step:same-detections": gate.same_detections_status(1)}),
                                      self.sel))

    def test_a_report_with_differences_is_recorded_and_green(self):
        log = "REPORT portable: ...\nSAME_DETECTIONS_DONE frames=336 base=abc differ=165 max_shift_px=0.0123\n"
        value = gate.same_detections_status(0, log)
        self.assertEqual(value, "reported(165-frames-differ,max-shift-0.0123px)")
        self.assertTrue(gate.verdict(dict(self.ok, **{"step:same-detections": value}), self.sel))
        self.assertFalse(gate.verdict(dict(self.ok, **{"step:icount": value}), self.sel))
        same = "SAME_DETECTIONS_DONE frames=336 base=abc differ=0 max_shift_px=0\n"
        self.assertEqual(gate.same_detections_status(0, same), "passed")

    def test_an_unmeasured_base_is_not_run_never_passed(self):
        for rc in (3, 4):
            value = gate.same_detections_status(rc)
            self.assertTrue(value.startswith("not-run("), value)
            self.assertFalse(gate.lane_ok(value))
            self.assertIn(rc, gate.SAME_DETECTIONS_SKIPS)
        self.assertEqual(gate.same_detections_status(-9), "failed")
        self.assertEqual(gate.same_detections_status(gate.STOPPED), "failed")

    def test_the_step_is_on_the_trailer(self):
        line = gate.trailer_of(dict(self.ok, **{"step:same-detections": "passed"}))
        self.assertIn("step:same-detections=passed", line)

    def test_the_step_passes_only_on_its_end_marker(self):
        marker = gate.end_marker(["scripts/check-same-detections.sh", "abc"])
        self.assertIsNotNone(marker)
        script = (ROOT / "scripts" / "check-same-detections.sh").read_text()
        self.assertTrue(script.rstrip().splitlines()[-1].startswith('echo "SAME_DETECTIONS_DONE '))
        self.assertIn("differ=$differ max_shift_px=$shift", script)
        self.assertTrue(re.search(marker, "SAME_DETECTIONS_DONE frames=336 base=abc differ=0 max_shift_px=0", re.M))
        self.assertFalse(re.search(marker, "    portable: 168 frames identical", re.M))

    def test_the_script_compares_both_host_builds(self):
        script = (ROOT / "scripts" / "check-same-detections.sh").read_text()
        self.assertIn("for set in portable x86-simd", script)
        self.assertIn("features=x86,simd", script)
        self.assertIn("--example detect_digest", script)
        # Each side with its own toolchain.
        self.assertIn('build "$copy" "$base_tc"', script)
        self.assertIn('build "$here" "$head_tc"', script)
        self.assertIn("RUSTUP_TOOLCHAIN=$2", script)
        # A target dir per side: cargo keys a workspace crate's build by its path inside the
        # workspace, so a shared one would run one side's binary on both.
        self.assertIn("CARGO_TARGET_DIR=$target/$5", script)
        self.assertIn('"$out/base-$set" base', script)
        self.assertIn('"$out/head-$set" "$side"', script)
        for code in (3, 4):
            self.assertIn(f"exit {code}", script)


if __name__ == "__main__":
    unittest.main()
