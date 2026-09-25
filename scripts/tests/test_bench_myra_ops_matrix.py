from __future__ import annotations

import argparse
import importlib.util
import io
import pathlib
import sys
import unittest
from unittest import mock


SCRIPT = pathlib.Path(__file__).resolve().parents[1] / "bench-myra-ops-matrix.py"
SPEC = importlib.util.spec_from_file_location("bench_myra_ops_matrix", SCRIPT)
assert SPEC is not None and SPEC.loader is not None
matrix = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = matrix
SPEC.loader.exec_module(matrix)
TRUST_ANCHOR = "a" * 64


class DesktopMatrixCliTests(unittest.TestCase):
    def parse(self, *arguments: str) -> argparse.Namespace:
        with mock.patch.object(sys, "argv", [str(SCRIPT), *arguments]):
            return matrix.parse_args()

    def assert_parse_error(self, *arguments: str) -> None:
        with (
            mock.patch.object(sys, "argv", [str(SCRIPT), *arguments]),
            mock.patch.object(sys, "stderr", io.StringIO()),
            self.assertRaises(SystemExit) as raised,
        ):
            matrix.parse_args()
        self.assertEqual(2, raised.exception.code)

    def test_frozen_reference_and_independent_trust_anchor_are_mandatory(self) -> None:
        self.assert_parse_error()
        self.assert_parse_error("--reuse-opencv-from", "/tmp/reference")
        self.assert_parse_error(
            "--reuse-opencv-from",
            "/tmp/reference",
            "--reuse-opencv-manifest-sha256",
            "not-a-digest",
        )
        args = self.parse(
            "--reuse-opencv-from",
            "/tmp/reference",
            "--reuse-opencv-manifest-sha256",
            TRUST_ANCHOR,
        )
        self.assertEqual(pathlib.Path("/tmp/reference"), args.reuse_opencv_from)
        self.assertEqual(TRUST_ANCHOR, args.reuse_opencv_manifest_sha256)

    def test_default_desktop_profiles_are_canonical_and_scalar_first(self) -> None:
        self.assertEqual(
            [
                "scalar",
                "rayon",
                "simd",
                "simd+rayon",
                "x86",
                "x86+rayon",
                "x86+simd",
                "x86+simd+rayon",
            ],
            matrix.parse_profiles(matrix.DEFAULT_PROFILES, False),
        )
        self.assertEqual(
            ["scalar", "x86+simd+rayon"],
            matrix.parse_profiles("x86+simd+rayon", False),
        )
        with self.assertRaises(ValueError):
            matrix.parse_profiles("simd+x86", False)
        with self.assertRaises(ValueError):
            matrix.parse_profiles("scalar,scalar", False)

    def test_matrix_cardinality_is_the_checked_in_127_by_1458_contract(self) -> None:
        self.assertEqual(127, matrix.EXPECTED_FULL_NAMED_OPERATION_VARIANTS)
        self.assertEqual(1_458, matrix.EXPECTED_FULL_CELLS)
        self.assertEqual(
            1_458,
            sum(matrix.EXPECTED_FULL_CATEGORY_CELLS.values()),
        )

    def test_every_feature_build_targets_only_the_matrix_runner(self) -> None:
        for profile in matrix.parse_profiles(matrix.DEFAULT_PROFILES, False):
            command = matrix.feature_build_command(profile)
            self.assertIn("myra_ops_matrix", command)
            self.assertNotIn("myra_ops_bench", command)
            self.assertEqual(1, command.count("--bin"))
            expected_features = matrix.profile_feature_csv(profile)
            if expected_features:
                self.assertEqual(expected_features, command[-1])
                self.assertEqual("--features", command[-2])
            else:
                self.assertNotIn("--features", command)

    def test_route_sidecar_schema_distinguishes_observation_from_coverage(self) -> None:
        self.assertEqual("compiled_profile", matrix.ROUTE_SIDECAR_FIELDS[1])
        self.assertIn("selected_backend", matrix.ROUTE_SIDECAR_FIELDS)
        self.assertIn("selected_executor", matrix.ROUTE_SIDECAR_FIELDS)
        self.assertIn("worker_threads", matrix.ROUTE_SIDECAR_FIELDS)
        self.assertEqual(
            "coverage_evaluation",
            matrix.ROUTE_SIDECAR_FIELDS[-1],
        )

    def test_legacy_runner_is_absent_from_the_desktop_driver(self) -> None:
        source = SCRIPT.read_text()
        self.assertNotIn("myra_ops_" + "bench", source)
        self.assertNotIn("bench-myra-ops.sh", source)
        self.assertIn("bench-myra-opencv5-matrix.py", source)


if __name__ == "__main__":
    unittest.main()
