"""step:dylib-load (scripts/check-dylib-load.sh): the gate runs the #[ignore]d loader-plugin
test when the plugin can have changed, and its result decides the verdict.

Run: python3 -m unittest scripts/tests/test_dylib_load.py (scripts/ci.sh checks).
"""

import importlib.util
import pathlib
import re
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[2]

spec = importlib.util.spec_from_file_location("gate_dylib", ROOT / "scripts" / "gate.py")
gate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gate)


class Selection(unittest.TestCase):
    def test_runs_on_a_full_run(self):
        self.assertEqual(gate.dylib_load_reason(["CHANGELOG.md"], True, []), "full run")

    def test_runs_when_the_plugin_builds_from_the_change(self):
        # eidos-daedalus is touched; workspace_rdeps lists the plugin as a dependent.
        touched = ["eidos-daedalus", "eidos-daedalus-plugin", "eidos-benches"]
        self.assertEqual(gate.dylib_load_reason(["crates/daedalus/src/lib.rs"], False, touched),
                         "eidos-daedalus-plugin builds from the change")

    def test_runs_when_its_script_changes(self):
        self.assertEqual(gate.dylib_load_reason(["scripts/check-dylib-load.sh"], False, []),
                         "scripts/check-dylib-load.sh")

    def test_not_in_every_gate(self):
        # A crate the plugin does not build from (its dependents do not include the plugin).
        self.assertIsNone(gate.dylib_load_reason(["crates/benches/src/lib.rs"], False, ["eidos-benches"]))
        self.assertIsNone(gate.dylib_load_reason(["docs/gate.md"], False, []))


class Verdict(unittest.TestCase):
    def test_a_red_step_turns_the_gate_red(self):
        sel = ["host:checks", "host:main"]
        ok = {"host:checks": "passed", "host:main": "passed"}
        self.assertTrue(gate.verdict(dict(ok, **{"step:dylib-load": "passed"}), sel))
        self.assertFalse(gate.verdict(dict(ok, **{"step:dylib-load": "failed"}), sel))

    def test_the_step_passes_only_on_its_end_marker(self):
        marker = gate.end_marker(["scripts/check-dylib-load.sh"])
        self.assertIsNotNone(marker)
        script = (ROOT / "scripts" / "check-dylib-load.sh").read_text()
        self.assertEqual(script.rstrip().splitlines()[-1], 'echo "DYLIB_LOAD_DONE"')
        self.assertTrue(re.search(marker, "DYLIB_LOAD_DONE", re.M))
        self.assertFalse(re.search(marker, "test result: ok. 1 passed", re.M))

    def test_the_script_runs_the_ignored_test(self):
        script = (ROOT / "scripts" / "check-dylib-load.sh").read_text()
        self.assertIn("--features dylib --test dylib_load -- --ignored", script)


if __name__ == "__main__":
    unittest.main()
