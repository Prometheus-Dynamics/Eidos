from __future__ import annotations

import importlib.util
import pathlib
import sys
import tempfile
import unittest


SCRIPT = pathlib.Path(__file__).resolve().parents[1] / "backend-coverage.py"
SPEC = importlib.util.spec_from_file_location("backend_coverage", SCRIPT)
assert SPEC is not None and SPEC.loader is not None
coverage = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = coverage
SPEC.loader.exec_module(coverage)

CELL = ("mask", "threshold", "R8", "R8", "native")


def observation(backend: str = "scalar-specialized", parallelism: str = "serial", reported: bool = True):
    return {
        "metrics_status": "reported" if reported else "unreported",
        "selected_backend": backend,
        "selected_parallelism": parallelism,
    }


def observations(**per_axis):
    by_axis = {axis: {} for axis in coverage.AXES}
    for axis, rows in per_axis.items():
        by_axis[axis.replace("_", "-")] = {CELL: rows}
    return by_axis


def statuses(ledger):
    return {row["axis"]: row["status"] for row in ledger}


class BackendCoverageLedgerTests(unittest.TestCase):
    def test_each_axis_is_judged_from_its_own_profile(self) -> None:
        ledger = coverage.build_ledger(
            observations(
                portable_simd=[observation("portable-simd")],
                x86=[observation("scalar-specialized"), observation("x86-avx2")],
                neon=[observation("scalar-specialized")],
                rayon=[observation(parallelism="rayon")],
            ),
            [],
        )
        self.assertEqual(
            statuses(ledger),
            {"portable-simd": "covered", "x86": "covered", "neon": "missing", "rayon": "covered"},
        )

    def test_unreported_and_unrun_cells_are_not_covered(self) -> None:
        ledger = coverage.build_ledger(
            observations(
                portable_simd=[observation("portable-simd", reported=False)],
                x86=[observation("x86-sse2")],
                rayon=[observation()],
            ),
            [],
        )
        result = statuses(ledger)
        self.assertEqual(result["portable-simd"], "untelemetered")
        self.assertEqual(result["neon"], "missing")
        self.assertEqual(
            next(row["reason"] for row in ledger if row["axis"] == "neon"),
            "cell not run in this profile",
        )

    def test_policy_marks_inapplicable_with_reason(self) -> None:
        policy = [{"crate": "mask", "operation": "thresh*", "axis": "rayon", "reason": "tiny"}]
        ledger = coverage.build_ledger(
            observations(
                portable_simd=[observation()], x86=[observation()], neon=[observation()], rayon=[observation()]
            ),
            policy,
        )
        rayon = next(row for row in ledger if row["axis"] == "rayon")
        self.assertEqual((rayon["status"], rayon["reason"]), ("inapplicable", "tiny"))
        self.assertEqual(statuses(ledger)["x86"], "missing")

    def test_observed_coverage_wins_over_a_stale_policy_row(self) -> None:
        policy = [{"crate": "mask", "operation": "threshold", "axis": "*", "reason": "sequential"}]
        ledger = coverage.build_ledger(
            observations(
                portable_simd=[observation("portable-simd", reported=False)],
                x86=[observation("x86-avx2")],
                neon=[observation()],
                rayon=[observation()],
            ),
            policy,
        )
        result = statuses(ledger)
        # A covered axis is never hidden; unreported or uncovered axes keep the policy.
        self.assertEqual(result["x86"], "covered")
        self.assertEqual(result["portable-simd"], "inapplicable")
        self.assertEqual(result["neon"], "inapplicable")

    def test_policy_scope_columns_narrow_a_row_to_formats_and_paths(self) -> None:
        packed = ("color", "threshold", "RGBA", "R8", "derived-luma")
        by_axis = {axis: {CELL: [observation()], packed: [observation()]} for axis in coverage.AXES}
        policy = [
            {
                "crate": "*", "operation": "threshold", "input_format": "*A", "output_format": "",
                "path": "derived-*", "axis": "x86", "reason": "packed",
            },
        ]
        ledger = coverage.build_ledger(by_axis, policy)
        x86 = {
            (row["crate"], row["input_format"]): (row["status"], row["reason"])
            for row in ledger
            if row["axis"] == "x86"
        }
        self.assertEqual(x86[("color", "RGBA")], ("inapplicable", "packed"))
        self.assertEqual(x86[("mask", "R8")][0], "missing")

    def test_read_policy_treats_missing_or_empty_scope_columns_as_any(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            legacy = pathlib.Path(directory) / "legacy.csv"
            legacy.write_text("crate,operation,axis,reason\nmask,threshold,rayon,tiny\n")
            scoped = pathlib.Path(directory) / "scoped.csv"
            scoped.write_text(
                "crate,operation,input_format,output_format,path,axis,reason\n"
                "mask,threshold,R8,,*,rayon,tiny\n"
                "mask,threshold,GREY,,,x86,other\n"
            )
            for path in (legacy, scoped):
                policy = coverage.read_policy(path)
                self.assertEqual(coverage.policy_reason(policy, CELL, "rayon"), "tiny")
                self.assertIsNone(coverage.policy_reason(policy, CELL, "x86"))
                self.assertEqual(
                    {policy[0][field] for field in coverage.POLICY_SCOPE_FIELDS} - {"R8"}, {"*"}
                )

    def test_missing_axis_observations_are_rejected(self) -> None:
        with self.assertRaises(ValueError):
            coverage.build_ledger({"x86": {}}, [])

    def test_summary_lists_only_incomplete_operations(self) -> None:
        ledger = coverage.build_ledger(
            observations(
                portable_simd=[observation("portable-simd")],
                x86=[observation("x86-sse2")],
                neon=[observation("neon")],
                rayon=[observation()],
            ),
            [],
        )
        summary = coverage.summary_markdown(ledger)
        self.assertIn("| mask | threshold | yes | yes | yes | 0/1 |", summary)


if __name__ == "__main__":
    unittest.main()
