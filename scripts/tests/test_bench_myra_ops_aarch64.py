from __future__ import annotations

import importlib.util
import pathlib
import sys
import unittest
from unittest import mock


SCRIPT = pathlib.Path(__file__).resolve().parents[1] / "bench-myra-ops-aarch64.py"
SPEC = importlib.util.spec_from_file_location("bench_myra_ops_aarch64", SCRIPT)
assert SPEC is not None and SPEC.loader is not None
aarch64 = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = aarch64
SPEC.loader.exec_module(aarch64)


class Aarch64RouteSidecarTests(unittest.TestCase):
    def test_route_sidecar_is_optional_and_explicit(self) -> None:
        with mock.patch.object(sys, "argv", [str(SCRIPT)]):
            default = aarch64.parse_args(SCRIPT.parents[1])
        with mock.patch.object(
            sys,
            "argv",
            [str(SCRIPT), "--route-sidecar"],
        ):
            enabled = aarch64.parse_args(SCRIPT.parents[1])
        self.assertFalse(default.route_sidecar)
        self.assertTrue(enabled.route_sidecar)

    def test_remote_runner_captures_one_separate_sidecar_per_profile(self) -> None:
        source = aarch64.remote_runner_source()
        self.assertIn('route_sidecar="$7"', source)
        self.assertIn('--route-sidecar-out "$route_partial"', source)
        self.assertIn('mv "$route_partial" "$route_final"', source)
        self.assertIn('mkdir -p "$run_dir/raw" "$run_dir/routes"', source)

    def test_aarch64_matrix_and_sidecar_schemas_are_locked(self) -> None:
        self.assertEqual(130, aarch64.FULL_MATRIX_NAMED_OPERATION_VARIANTS)
        self.assertEqual(1_482, aarch64.FULL_MATRIX_CELL_COUNT)
        self.assertEqual("compiled_profile", aarch64.ROUTE_SIDECAR_FIELDS[1])
        self.assertEqual("coverage_evaluation", aarch64.ROUTE_SIDECAR_FIELDS[-1])


if __name__ == "__main__":
    unittest.main()
