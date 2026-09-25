from __future__ import annotations

import importlib.util
import pathlib
import sys
import unittest
from unittest import mock


SCRIPT = pathlib.Path(__file__).resolve().parents[1] / "bench-myra-ops-cm5.py"
SPEC = importlib.util.spec_from_file_location("bench_myra_ops_cm5", SCRIPT)
assert SPEC is not None and SPEC.loader is not None
cm5 = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = cm5
SPEC.loader.exec_module(cm5)


class Cm5RouteSidecarTests(unittest.TestCase):
    def test_route_sidecar_is_optional_and_explicit(self) -> None:
        with mock.patch.object(sys, "argv", [str(SCRIPT)]):
            default = cm5.parse_args(SCRIPT.parents[1])
        with mock.patch.object(
            sys,
            "argv",
            [str(SCRIPT), "--route-sidecar"],
        ):
            enabled = cm5.parse_args(SCRIPT.parents[1])
        self.assertFalse(default.route_sidecar)
        self.assertTrue(enabled.route_sidecar)

    def test_remote_runner_captures_one_separate_sidecar_per_profile(self) -> None:
        source = cm5.remote_runner_source()
        self.assertIn('route_sidecar="$7"', source)
        self.assertIn('--route-sidecar-out "$route_partial"', source)
        self.assertIn('mv "$route_partial" "$route_final"', source)
        self.assertIn('mkdir -p "$run_dir/raw" "$run_dir/routes"', source)

    def test_cm5_matrix_and_sidecar_schemas_are_locked(self) -> None:
        self.assertEqual(111, cm5.FULL_MATRIX_NAMED_OPERATION_VARIANTS)
        self.assertEqual(1_390, cm5.FULL_MATRIX_CELL_COUNT)
        self.assertEqual("compiled_profile", cm5.ROUTE_SIDECAR_FIELDS[1])
        self.assertEqual("coverage_evaluation", cm5.ROUTE_SIDECAR_FIELDS[-1])


if __name__ == "__main__":
    unittest.main()
