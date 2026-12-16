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



class CheckoutTargetDir(unittest.TestCase):
    """The gate checkout never builds into a target dir that contains it (trybuild then
    prints the sources' absolute paths and its compile-fail tests fail)."""

    def test_a_checkout_inside_the_target_dir_builds_beside_it(self):
        t = gate.checkout_target_dir("/area/eidos", "/area/eidos/wt/gate")
        self.assertEqual(t, "/area/eidos/gate-target")
        self.assertFalse("/area/eidos/wt/gate/".startswith(t + "/"))

    def test_a_checkout_outside_keeps_the_target_dir(self):
        self.assertEqual(gate.checkout_target_dir("/t/eidos", "/area/wt/gate"), "/t/eidos")

    def test_a_sibling_with_the_same_prefix_is_not_inside(self):
        self.assertEqual(gate.checkout_target_dir("/area/eid", "/area/eidos/wt/gate"), "/area/eid")

    def test_no_target_dir_builds_in_the_checkout(self):
        self.assertEqual(gate.checkout_target_dir(None, "/c"), "/c/target")


class UntestedTouched(unittest.TestCase):
    """A gate is red when a lane the change touches did not pass, whatever the reason."""

    touched = {"host:main": {"crates/a/src/lib.rs"}, "host:checks": {"host:main runs them"},
               "aarch64:a76": {"crates/a/src/neon.rs"}}

    def test_all_touched_passed(self):
        self.assertEqual(gate.untested_touched(passed_but(), self.touched), [])

    def test_a_compile_error_is_red(self):
        self.assertEqual(gate.untested_touched(passed_but(host_main="failed"), self.touched), ["host:main"])

    def test_a_touched_lane_dropped_or_left_out_is_red(self):
        status = passed_but(aarch64_a76="not-run(dropped:slow)")
        self.assertEqual(gate.untested_touched(status, self.touched), ["aarch64:a76"])
        status = passed_but(aarch64_a76=gate.COMPILED)
        self.assertEqual(gate.untested_touched(status, self.touched), ["aarch64:a76"])
        status = passed_but()
        del status["aarch64:a76"]
        self.assertEqual(gate.untested_touched(status, self.touched), ["aarch64:a76"])

    def test_an_untouched_lane_behind_is_not(self):
        status = passed_but(rvv_voff="not-run(behind)", armv7_neon0=gate.COMPILED)
        self.assertEqual(gate.untested_touched(status, self.touched), [])


if __name__ == "__main__":
    unittest.main()
