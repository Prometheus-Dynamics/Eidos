"""A partial green names what it leaves out (gate.py partial_note).

Run: python3 -m unittest scripts/tests/test_gate_partial.py (scripts/ci.sh checks).
"""

from __future__ import annotations

import importlib.util
import pathlib
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[2]

spec = importlib.util.spec_from_file_location("gate", ROOT / "scripts" / "gate.py")
gate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gate)


def passed_but(**others):
    status = {v: "passed" for v in gate.ALL}
    status.update({k.replace("_", ":", 1).replace("_", "-"): v for k, v in others.items()})
    return status


class PartialNote(unittest.TestCase):
    def test_all_passed_names_nothing(self):
        self.assertEqual(gate.partial_note(passed_but()), "")
        self.assertEqual(gate.partial_note(passed_but(armv7_neon0="passed(3-of-38-reused)")), "")

    def test_compile_only_bare_lanes_are_named_as_a_group(self):
        status = passed_but(**{f"bare_{v.replace('-', '_')}": gate.COMPILED for v in gate.LANES["bare"]})
        self.assertEqual(gate.partial_note(status), "bare:* compile-only, full run behind")

    def test_reasons_are_grouped_and_a_part_group_lists_its_lanes(self):
        status = passed_but()
        status["bare:thumbv7em"] = gate.COMPILED
        status["armv7:neon0"] = "not-run(behind)"
        status["rvv:v512"] = "not-run(behind)"
        self.assertEqual(gate.partial_note(status),
                         "bare:thumbv7em compile-only, full run behind; armv7:neon0, rvv:v512 behind")

    def test_a_missing_lane_counts_as_behind(self):
        status = passed_but()
        del status["aarch64:a76"]
        self.assertEqual(gate.partial_note(status), "aarch64:* behind")


if __name__ == "__main__":
    unittest.main()
